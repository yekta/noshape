//! Interaction feel through the real pointer and the GPU's own pick (docs/parity/interaction-feel.md): what lights
//! and what a click takes, at a device pixel ratio of 1 and 2. They run on every build under the GPU lock, and skip
//! (saying so) where there is no adapter or its pick doesn't come back.

use super::*;

/// The GPU lock, once a GPU's pick is known to come back: a point drawn at the frame's centre picks there. None (and
/// why) where it doesn't: CI's Linux runner has no adapter, macOS CI's readback came out white (run 42333748082).
pub(super) fn gpu_pointer() -> Option<parking_lot::MutexGuard<'static, ()>> {
    let lock = noshape_ops::doc::gpu_lock();
    noshape_ui_test_support::show_the_other_look(crate::theme::set_dark);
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

/// The pointer in a test window's viewport, by viewport-local CSS px.
pub(super) struct Pointer {
    window: AnyWindowHandle,
    pub(super) vp: Entity<crate::viewport::Viewport>,
}

impl Pointer {
    pub(super) fn new(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>) -> Self {
        let vp = cx.update(|cx| view.read(cx).viewport.clone());
        Self { window, vp }
    }

    pub(super) fn window_point(&self, cx: &mut TestAppContext, at: DVec2) -> Point<gpui_kit::Pixels> {
        let origin = cx.update(|cx| self.vp.read(cx).origin());
        gpui_kit::point(origin.x + px(at.x as f32), origin.y + px(at.y as f32))
    }

    /// Moves there and waits for the GPU's hover pick of it to show (frames delivered meanwhile).
    #[track_caller]
    pub(super) fn move_to(&self, cx: &mut TestAppContext, view: &Entity<PartStudioView>, at: DVec2) {
        let win = self.window_point(cx, at);
        gpui_kit::VisualTestContext::from_window(self.window, cx).simulate_mouse_move(win, None, Modifiers::default());
        self.hover_back(cx, view);
    }

    /// Moves of at most 10 px at whole pixels, a frame each, as live's runner goes from place to place.
    fn walk(&self, cx: &mut TestAppContext, view: &Entity<PartStudioView>, from: DVec2, to: DVec2) {
        let moves = (from.distance(to) / 10.0).ceil().max(3.0) as usize;
        for k in 1..moves {
            let win = self.window_point(cx, (from + (to - from) * (k as f64 / moves as f64)).floor());
            gpui_kit::VisualTestContext::from_window(self.window, cx).simulate_mouse_move(win, None, Modifiers::default());
            self.frame(cx, view);
        }
        self.move_to(cx, view, to);
    }

    /// After a move: waits for the GPU's pick of the pointer's place and the hover it gives (a jump is a fast move: the
    /// hover waits for the pointer to pause, as live's pre-highlight), then until the scene shows it and the pick is
    /// drawn again with it, so the next pick holds a lit line (a loaded machine builds the scene slowly). Ends at once
    /// when no pick is asked for (the pointer where nothing is picked).
    #[track_caller]
    pub(super) fn hover_back(&self, cx: &mut TestAppContext, view: &Entity<PartStudioView>) {
        let t = std::time::Instant::now();
        self.frame(cx, view);
        while cx.update(|cx| self.vp.read(cx).pick_pending() || self.vp.read(cx).hover_pending() || !self.vp.read(cx).hover_settled() || self.vp.read(cx).hover_refresh_pending() || self.vp.read(cx).frame_behind()) && waiting(t) {
            self.frame(cx, view);
        }
        self.settle(cx, view);
    }

    #[track_caller]
    pub(super) fn settle(&self, cx: &mut TestAppContext, view: &Entity<PartStudioView>) {
        let t = std::time::Instant::now();
        self.frames(cx, view);
        while cx.update(|cx| view.read(cx).ui.scene_task.is_some() || self.vp.read(cx).pick_pending() || !self.vp.read(cx).hover_settled() || self.vp.read(cx).hover_refresh_pending() || self.vp.read(cx).frame_behind()) && waiting(t) {
            self.frames(cx, view);
        }
    }

    pub(super) fn frames(&self, cx: &mut TestAppContext, view: &Entity<PartStudioView>) {
        for _ in 0..5 {
            self.frame(cx, view);
        }
    }

    /// One frame of the window drawn, the viewport's finished ones delivered, 20 ms on the test clock. The viewport asks
    /// for its own frames, as in the app: one asked for here each time drew the same 2400 x 1600 picture over and over
    /// (llvmpipe: most of this crate's test time).
    fn frame(&self, cx: &mut TestAppContext, view: &Entity<PartStudioView>) {
        cx.update(|cx| view.read(cx).gpu.deliver_frames());
        draw(cx, self.window);
        cx.executor().advance_clock(std::time::Duration::from_millis(20));
        // Real time only while the GPU works or the viewport waits for a quiet moment: a scene at rest has nothing to wait for.
        let waits = cx.update(|cx| {
            let vp = self.vp.read(cx);
            vp.frame_pending() || vp.pick_pending() || vp.hover_pending() || !vp.hover_settled() || vp.hover_refresh_pending()
        });
        if waits {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }

    /// Clicks there and lets the click's pick come back (a hover just changed is picked again first; a loaded
    /// software GPU can take a while). The press and release go in one update, as a quick click's: `simulate_click`
    /// runs the background work between them, which on a slow runner held the press past the long press that selects
    /// nothing (Windows release CI v0.4.73 lost one of three clicks).
    #[track_caller]
    pub(super) fn click(&self, cx: &mut TestAppContext, view: &Entity<PartStudioView>, at: DVec2) {
        self.click_with(cx, view, at, Modifiers::default());
    }

    /// [`Self::click`] with keys held (a Shift click adds to the selection).
    #[track_caller]
    pub(super) fn click_with(&self, cx: &mut TestAppContext, view: &Entity<PartStudioView>, at: DVec2, modifiers: Modifiers) {
        let position = self.window_point(cx, at);
        let button = gpui_kit::MouseButton::Left;
        cx.update_window(self.window, |_, w, cx| {
            w.dispatch_event(gpui_kit::PlatformInput::MouseDown(gpui_kit::MouseDownEvent { button, position, modifiers, click_count: 1, first_mouse: false }), cx);
            w.dispatch_event(gpui_kit::PlatformInput::MouseUp(gpui_kit::MouseUpEvent { button, position, modifiers, click_count: 1 }), cx);
        })
        .unwrap();
        cx.run_until_parked();
        self.settle(cx, view);
    }

    /// Right-clicks there and lets the menu's pick come back. The press and release go in one update, as [`Self::click`]'s:
    /// a press held long opens no menu (Windows CI par-test: rows [] on a loaded runner).
    pub(super) fn right_click(&self, cx: &mut TestAppContext, view: &Entity<PartStudioView>, at: DVec2) {
        let (position, button, modifiers) = (self.window_point(cx, at), gpui_kit::MouseButton::Right, Modifiers::default());
        cx.update_window(self.window, |_, w, cx| {
            w.dispatch_event(gpui_kit::PlatformInput::MouseDown(gpui_kit::MouseDownEvent { button, position, modifiers, click_count: 1, first_mouse: false }), cx);
            w.dispatch_event(gpui_kit::PlatformInput::MouseUp(gpui_kit::MouseUpEvent { button, position, modifiers, click_count: 1 }), cx);
        })
        .unwrap();
        cx.run_until_parked();
        self.settle(cx, view);
    }
}

/// The test window at a device pixel ratio, redrawn.
fn at_scale(cx: &mut TestAppContext, window: AnyWindowHandle, scale: f32) {
    cx.update_window(window, |_, w, _| w.set_scale_factor(scale)).unwrap();
    draw(cx, window);
}

/// Live vw395-translucent s12: in Translucent mode an edge behind the part is picked through it (a click on the top
/// face where the far bottom edge lies behind it selects that edge); with edges shaded the face in front is.
#[gpui::test]
fn translucent_picks_an_edge_behind_a_face(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, _top, _) = block_part(cx, "translucent-edge-behind");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let pointer = Pointer::new(cx, window, &view);
    let bottom: Vec<(Reference, DVec2)> = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        let vp = v.viewport.read(cx);
        let s = |p: &[f32; 3]| vp.project(glam::DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64));
        let low_z = b.mesh.positions.iter().map(|p| p[2]).fold(f32::MAX, f32::min);
        b.edge_refs
            .iter()
            .zip(&b.mesh.edges)
            .filter(|(_, pl)| pl.iter().all(|p| (p[2] - low_z).abs() < 1e-7))
            .filter_map(|(r, pl)| {
                let (a, z) = (s(pl.first()?)?, s(pl.last()?)?);
                Some((r.clone(), a + (z - a) * 0.25))
            })
            .collect()
    });
    let mode = |cx: &mut TestAppContext, m: crate::scene_builder::DisplayMode| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.set_display_mode(m, w, cx))).unwrap();
        pointer.settle(cx, &view);
    };
    let hover_at = |cx: &mut TestAppContext, at: DVec2| {
        pointer.move_to(cx, &view, DVec2::new(5.0, 5.0));
        pointer.move_to(cx, &view, at);
        cx.update(|cx| view.read(cx).hover.clone())
    };
    let hidden: Vec<(Reference, DVec2)> = bottom.into_iter().filter(|(_, at)| matches!(hover_at(cx, *at), Some(Reference::Face(_)))).collect();
    assert!(!hidden.is_empty(), "a bottom edge behind a face");
    mode(cx, crate::scene_builder::DisplayMode::Translucent);
    for (edge, at) in hidden {
        assert_eq!(hover_at(cx, at), Some(edge.clone()), "Translucent: the edge behind lit at {at}");
    }
}

/// Outside sketch mode a click acts on exactly what is lit (lead 11-12, after the sketch reach fix), and an edge lights
/// as live's (live/feel/3d.json "hover_reach_px", a level edge: lights at 6–7 px) on either side, over the background
/// and over its own face, and lets go past its hold. The pointer moves across a part edge a quarter along it, toward
/// it and back out on each side, and the click selects what lights there. (The hold to 9–10 px: offscreen
/// `our_3d_pick_reach_for_edges_and_vertices`.)
#[gpui::test]
fn a_click_beside_an_edge_selects_what_is_lit(cx: &mut TestAppContext) {
    if !in_classics_view_in_both_looks(module_path!(), "a_click_beside_an_edge_selects_what_is_lit") {
        return;
    }
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    for scale in [1.0, 2.0] {
        let (window, view, _top, _) = block_part(cx, &format!("click-is-hover-{scale}"));
        at_scale(cx, window, scale);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        let pointer = Pointer::new(cx, window, &view);
        // The top face's longest edge on screen (all four are seen from the iso view), a point on it and the direction
        // across it.
        let (edge, on, across) = cx.update(|cx| {
            let v = view.read(cx);
            let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
            let vp = v.viewport.read(cx);
            let s = |p: &[f32; 3]| vp.project(glam::DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64));
            let top_z = b.mesh.positions.iter().map(|p| p[2]).fold(f32::MIN, f32::max);
            b.edge_refs
                .iter()
                .zip(&b.mesh.edges)
                .filter(|(_, pl)| pl.iter().all(|p| (p[2] - top_z).abs() < 1e-7))
                .filter_map(|(r, pl)| {
                    let (a, z) = (s(pl.first()?)?, s(pl.last()?)?);
                    // (A quarter along: by its middle a rest lights the edge's midpoint target, live 1954.)
                    Some((r.clone(), a + (z - a) * 0.25, (z - a).perp().normalize(), (z - a).length()))
                })
                .max_by(|a, b| a.3.total_cmp(&b.3))
                .map(|(r, m, n, _)| (r, m, n))
                .unwrap()
        });
        // Live reach-px-1119 (full-page shots): an edge lights from 5 px over the background, slanted or not, with no
        // hold (lit on the way back to the same distance); over a face 6 px straight across, not 7 (mc-reach-1122 R4).
        // Which side is which: a face lit far off (a plane behind counts as the background).
        let side_reach = |cx: &mut TestAppContext, side: f64| {
            pointer.move_to(cx, &view, on + across * (side * 14.0));
            if cx.update(|cx| matches!(view.read(cx).hover, Some(Reference::Face(_)))) { 6.5 } else { 5.0 }
        };
        let reaches = [(-1.0, side_reach(cx, -1.0)), (1.0, side_reach(cx, 1.0))];
        let steps = reaches.into_iter().flat_map(|(side, reach)| {
            [(14.0, false), (reach + 1.0, false), (reach - 0.5, true), (reach + 1.0, false)].map(|(d, lit)| (side * d, lit))
        });
        for (off, lights) in steps {
            cx.update_window(window, |_, _, cx| {
                view.update(cx, |v, cx| {
                    // (Each click on its own: not the second of a double-click on the plane behind.)
                    v.selection.clear();
                    v.ui.last_click = None;
                    v.rebuild_scene(cx);
                })
            })
            .unwrap();
            pointer.frames(cx, &view);
            let at = on + across * off;
            pointer.move_to(cx, &view, at);
            let lit = cx.update(|cx| view.read(cx).hover.clone());
            pointer.click(cx, &view, at);
            let selected = cx.update(|cx| view.read(cx).selection.clone());
            assert_eq!(selected, lit.clone().into_iter().collect::<Vec<_>>(), "scale {scale}, {off} px off the edge: the click selects what was lit");
            assert_eq!(lit.as_ref() == Some(&edge), lights, "scale {scale}, {off} px off the edge: lit {lit:?}");
        }
    }
}

/// User P0 11-12 (hat15b, 7th report): the Dimension tool's hover lit a line but the click started nothing. With the
/// GPU's own hover pick, what lights is what the click takes, within live's Dimension reach (live2 hm1217-dimreach: 6 px
/// above a line, 5 below; hm1217-dimslope2 at 15°: 6 px below, not 7): on the line's drawn centre and 4 px below it the
/// line is lit and a click starts its dimension; 8.5 and 10 px below it nothing is lit or taken.
#[gpui::test]
fn the_dimension_tool_takes_the_hovered_line(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    for scale in [1.0, 2.0] {
        for (off, lit) in [(0.0, true), (4.0, true), (8.5, false), (10.0, false)] {
            let (window, view) = line_then_dimension_tool(cx, &format!("dim-hover-{scale}-{off}"));
            at_scale(cx, window, scale);
            let pointer = Pointer::new(cx, window, &view);
            let (line, centre) = cx.update(|cx| {
                let v = view.read(cx);
                let data = v.sketch_data(cx).unwrap();
                let ed = v.sketch.as_ref().unwrap();
                let line = data.sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line).unwrap().id;
                let Some(noshape_sketch::Curve2::Line { a, b }) = data.sketch.curve(line) else { panic!("a line") };
                (line, v.viewport.read(cx).project(ed.frame.to_world((a + b) * 0.5)).unwrap())
            });
            // Off the line across it (it runs from (500, 400) to (640, 360) on screen).
            let at = centre + DVec2::new(40., 140.).normalize() * off;
            pointer.move_to(cx, &view, at);
            assert_eq!(cx.update(|cx| view.read(cx).sketch.as_ref().is_some_and(|ed| ed.hover == Some(line))), lit, "scale {scale}: the line lit {off} px off it");
            cx.update_window(window, |_, w, cx| {
                view.update(cx, |v, cx| {
                    let vp = v.viewport.clone();
                    v.on_viewport_event(&vp, &ViewportEvent::ToolDown { position: at, modifiers: Modifiers::default(), click_count: 1 }, w, cx);
                    v.on_viewport_event(&vp, &ViewportEvent::ToolUp { position: at, modifiers: Modifiers::default() }, w, cx);
                });
            })
            .unwrap();
            draw(cx, window);
            let picks = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().tool_picks());
            assert_eq!(picks.contains(&line), lit, "scale {scale}: the click {off} px off takes the line: {picks:?}");
            close_windows(cx);
        }
    }
}

/// Live/feel/3d.json "drag_thresholds" through the real pointer: a right drag orbits from its first pixel and its
/// release still opens the context menu within 4 device px (not from 5); a left press moved 6 px within its first 50 ms is
/// a click, moved 3 px later a box. The press rules read a clock the test sets (T1: no wall-clock time).
#[gpui::test]
fn presses_orbit_box_and_open_the_menu_as_live(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    for scale in [1.0, 2.0] {
        let (window, view, _top, _) = block_part(cx, &format!("presses-{scale}"));
        at_scale(cx, window, scale);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        let pointer = Pointer::new(cx, window, &view);
        // The part's middle on screen.
        let at = cx.update(|cx| {
            let v = view.read(cx);
            let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
            let c = b.mesh.positions.iter().fold(glam::DVec3::ZERO, |c, p| c + glam::DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64)) / b.mesh.positions.len() as f64;
            v.viewport.read(cx).project(c).unwrap()
        });
        pointer.move_to(cx, &view, at);
        let clock = std::rc::Rc::new(std::cell::Cell::new(std::time::Instant::now()));
        let c = clock.clone();
        cx.update(|cx| pointer.vp.update(cx, |vp, _| vp.set_clock(move || c.get())));
        let tick = |ms: u64| clock.set(clock.get() + std::time::Duration::from_millis(ms));
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        // A right press moved `dx` px and released 100 ms later.
        let right = |vcx: &mut gpui_kit::VisualTestContext, dx: f64| {
            let (from, to) = (pointer.window_point(vcx, at), pointer.window_point(vcx, at + DVec2::new(dx, 0.0)));
            vcx.simulate_mouse_down(from, gpui_kit::MouseButton::Right, Modifiers::default());
            tick(50);
            vcx.simulate_mouse_move(to, gpui_kit::MouseButton::Right, Modifiers::default());
            tick(50);
            vcx.simulate_mouse_up(to, gpui_kit::MouseButton::Right, Modifiers::default());
        };
        // Device px (live's CONTEXT_MENU_DISTANCE_THRESHOLD has no `_PX`: 2 CSS px at a ratio of 2).
        for (dx, menu) in [(3.0, true), (4.0, true), (6.0, false)] {
            cx.update_window(window, |_, _, cx| view.update(cx, |v, cx| v.close_context_menu(cx))).unwrap();
            pointer.frames(cx, &view);
            let before = cx.update(|cx| pointer.vp.read(cx).camera);
            right(&mut vcx, dx / f64::from(scale));
            pointer.settle(cx, &view);
            assert_ne!(cx.update(|cx| pointer.vp.read(cx).camera), before, "scale {scale}: a {dx} device px right drag orbits");
            assert_eq!(cx.update(|cx| view.read(cx).context_menu.is_some()), menu, "scale {scale}: the menu after a {dx} device px right drag");
        }
        cx.update_window(window, |_, _, cx| view.update(cx, |v, cx| v.close_context_menu(cx))).unwrap();
        pointer.frames(cx, &view);
        // Left: 6 px at once is still a click (it selects what is under the pointer); 3 px after 60 ms is a box.
        let left = |vcx: &mut gpui_kit::VisualTestContext, dx: f64, wait: u64| {
            let (from, to) = (pointer.window_point(vcx, at), pointer.window_point(vcx, at + DVec2::new(dx, 0.0)));
            vcx.simulate_mouse_down(from, gpui_kit::MouseButton::Left, Modifiers::default());
            tick(wait);
            vcx.simulate_mouse_move(to, gpui_kit::MouseButton::Left, Modifiers::default());
            let boxed = vcx.update(|_, cx| pointer.vp.read(cx).box_drag());
            vcx.simulate_mouse_up(to, gpui_kit::MouseButton::Left, Modifiers::default());
            boxed
        };
        pointer.move_to(cx, &view, at);
        assert!(!left(&mut vcx, 6.0, 0), "scale {scale}: 6 px within 50 ms stays a click");
        pointer.frames(cx, &view);
        assert!(cx.update(|cx| !view.read(cx).selection.is_empty()), "scale {scale}: the click selected what is under the pointer");
        assert!(left(&mut vcx, 3.0, 60), "scale {scale}: 3 px after 60 ms is a box");
    }
}

/// Box select as live's counts on a block (live/feel/3d.json "box_select"), from above: a window round the whole block
/// takes its 6 faces and 12 edges (18: the hidden ones too, no vertices, no part); round its right half (the right
/// end face, edge-on) 5; a crossing box over that half 13 (the 5 faces and 8 edges it touches). No GPU: what the box
/// takes comes from the shown geometry.
#[gpui::test]
fn box_select_takes_what_live_takes(cx: &mut TestAppContext) {
    let (window, view, _top, _) = block_part(cx, "box-counts");
    for scale in [1.0f32, 2.0] {
        at_scale(cx, window, scale);
        let (lo, hi) = cx.update_window(window, |_, _, cx| {
            view.update(cx, |v, cx| {
                let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
                let p = |q: &[f32; 3]| glam::DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64);
                let lo = b.mesh.positions.iter().fold(glam::DVec3::splat(f64::MAX), |a, q| a.min(p(q)));
                let hi = b.mesh.positions.iter().fold(glam::DVec3::splat(f64::MIN), |a, q| a.max(p(q)));
                v.viewport.update(cx, |vp, cx| {
                    let size = vp.size();
                    vp.camera.set_view(noshape_render::StandardView::Top);
                    vp.camera.fit_sphere((lo + hi) * 0.5, (hi - lo).length() * 0.6, size.x / size.y);
                    vp.request_frame(cx);
                });
                (lo, hi)
            })
        })
        .unwrap();
        draw(cx, window);
        let (a, b) = cx.update(|cx| {
            let vp = view.read(cx).viewport.read(cx);
            let (a, b) = (vp.project(lo).unwrap(), vp.project(hi).unwrap());
            (a.min(b), a.max(b))
        });
        let mid_x = (a.x + b.x) * 0.5;
        let m = DVec2::splat(15.0);
        // (Row, the box's corners, crossing, live's count.)
        let rows = [
            ("window round the block", (a - m, b + m), false, 18),
            ("window round its right half", (DVec2::new(mid_x + 20.0, a.y - 15.0), b + m), false, 5),
            ("crossing over its right half", (DVec2::new(mid_x + 20.0, a.y - 15.0), b + m), true, 13),
            // (Live pl230-drag-from-face, sh225-drag-escape: a straight up-and-down drag takes nothing.)
            ("crossing straight down across it", (DVec2::new(mid_x, a.y - 15.0), DVec2::new(mid_x + 1e-7, b.y + 15.0)), true, 0),
        ];
        for (name, corners, crossing, live) in rows {
            let n = cx.update(|cx| view.read(cx).box_ids(corners, crossing, cx).len());
            assert_eq!(n, live, "scale {scale}: {name}");
        }
        // Live sel-gestures-1122: a plain box and a Shift box add, the same box again changes nothing (no toggle), a Ctrl
        // box removes.
        let rect = (a - m, b + m);
        let boxed = |cx: &mut TestAppContext, modifiers: Modifiers| {
            cx.update_window(window, |_, w, cx| {
                view.update(cx, |v, cx| {
                    let vp = v.viewport.clone();
                    v.on_viewport_event(&vp, &ViewportEvent::BoxSelect { ids: Vec::new(), modifiers, crossing: false, rect }, w, cx);
                })
            })
            .unwrap();
            draw(cx, window);
            cx.update(|cx| view.read(cx).selection.len())
        };
        view.update(cx, |v, _| v.selection.clear());
        let got = [
            boxed(cx, Modifiers::default()),
            boxed(cx, Modifiers::default()),
            boxed(cx, Modifiers { control: true, ..Default::default() }),
            boxed(cx, Modifiers { shift: true, ..Default::default() }),
        ];
        assert_eq!(got, [18, 18, 0, 18], "scale {scale}: selected after a box, the same box, a Ctrl box, a Shift box");
    }
}

/// Live hm1222-boxhidden (live/psui/box-hidden-1222.json, alike in "Hidden edges visible"): over a block in Isometric a
/// box counts a hidden edge exactly as a visible one: left to right what lies wholly inside, right to left what it
/// touches.
#[gpui::test]
fn a_box_counts_a_hidden_edge_as_a_visible_one(cx: &mut TestAppContext) {
    let doc = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0.0, 0.0], [40.0, 30.0]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } },
    ] });
    let (window, view) = part_studio_from(cx, "box-hidden-edges", Some(doc));
    wait_until(cx, window, |cx| {
        let v = view.read(cx);
        !v.ui_busy() && v.display.bodies.len() == 1 && v.display.sketches.iter().all(|s| s.hidden)
    });
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            v.viewport.update(cx, |vp, cx| {
                let size = vp.size();
                vp.camera.set_view(noshape_render::StandardView::Isometric);
                vp.camera.fit_sphere(glam::DVec3::new(0.02, 0.015, 0.005), 0.04, size.x / size.y);
                vp.request_frame(cx);
            })
        })
    });
    draw(cx, window);
    // Live's canvas px onto ours, by the bottom's left and right corners.
    let live = [DVec2::new(1082.5, 519.0), DVec2::new(1253.0, 533.1)];
    let (a, b) = cx.update(|cx| {
        let vp = view.read(cx).viewport.read(cx);
        (vp.project(glam::DVec3::ZERO).unwrap(), vp.project(glam::DVec3::new(0.04, 0.03, 0.0)).unwrap())
    });
    let scale = (b.x - a.x) / (live[1].x - live[0].x);
    assert!((a + (live[1] - live[0]) * scale - b).length() < 1.0, "the view is live's: {a} {b}");
    // (The drag's start and end in live's px, the edges and faces live took.)
    let rows = [
        ((907.8, 337.9), (1199.4, 502.1), (3, 0)), // The third edge leaves through the very corner.
        ((1075.6, 441.5), (1261.5, 582.7), (12, 6)),
        ((1119.9, 515.3), (1239.9, 635.3), (1, 0)), // Its own upright edge.
        ((1199.4, 502.1), (907.8, 337.9), (7, 5)),
        ((1143.6, 464.8), (1167.6, 488.8), (0, 0)),
        ((1070.5, 507.0), (1094.5, 531.0), (0, 0)),
        ((1241.0, 521.1), (1265.0, 545.1), (0, 0)),
        ((1194.3, 494.9), (1214.3, 514.9), (0, 0)),
        ((1109.0, 487.9), (1129.0, 507.9), (0, 0)),
        ((907.8, 337.9), (1199.0, 525.1), (4, 1)),
        ((907.8, 337.9), (1167.6, 501.8), (2, 0)),
        ((1143.6, 464.8), (1265.0, 545.1), (2, 0)),
        ((1070.5, 465.0), (1167.6, 530.8), (2, 0)),
        ((1143.6, 436.7), (1167.6, 488.8), (1, 0)),
        ((1167.9, 563.3), (1191.9, 587.3), (0, 0)),
    ];
    for (from, to, live_took) in rows {
        let at = |p: (f64, f64)| a + (DVec2::new(p.0, p.1) - live[0]) * scale;
        let took = cx.update(|cx| {
            let v = view.read(cx);
            let ids = v.box_ids((at(from), at(to)), to.0 < from.0, cx);
            let body = &v.display.bodies[0];
            let refs: Vec<Reference> = ids.iter().filter_map(|id| Some(v.built.as_ref()?.picks.get(*id)?.reference.clone())).collect();
            let of = |list: &[Reference]| refs.iter().filter(|r| list.contains(r)).count();
            (of(&body.edge_refs), of(&body.face_refs))
        });
        assert_eq!(took, live_took, "the edges and faces of the box {from:?} to {to:?}");
    }
}

/// Live sel27-box-escape-held: Esc while a box round the block is held takes the box away, and the release selects
/// nothing.
#[gpui::test]
fn esc_while_a_box_is_held_cancels_it(cx: &mut TestAppContext) {
    let (window, view, _top, _) = block_part(cx, "box-escape-held");
    cx.update_window(window, |_, w, cx| {
        let focus = view.read(cx).focus.clone();
        w.focus(&focus, cx);
    })
    .unwrap();
    let (a, b) = cx.update(|cx| {
        let v = view.read(cx);
        let body = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        let vp = v.viewport.read(cx);
        let s: Vec<DVec2> = body.mesh.positions.iter().filter_map(|q| vp.project(glam::DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64))).collect();
        (s.iter().fold(DVec2::splat(f64::MAX), |m, p| m.min(*p)) - DVec2::splat(30.0), s.iter().fold(DVec2::splat(f64::MIN), |m, p| m.max(*p)) + DVec2::splat(30.0))
    });
    let pointer = Pointer::new(cx, window, &view);
    let (button, modifiers) = (gpui_kit::MouseButton::Left, Modifiers::default());
    let position = pointer.window_point(cx, a);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseDownEvent { button, position, modifiers, click_count: 1, first_mouse: false });
    // (Past the 50 ms a left press needs to become a drag.)
    std::thread::sleep(std::time::Duration::from_millis(100));
    for i in 1..=4 {
        let win = pointer.window_point(cx, a + (b - a) * (i as f64 / 4.0));
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(win, Some(button), modifiers);
        draw(cx, window);
    }
    let boxing = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).viewport.read(cx).box_drag());
    assert!(boxing(cx), "the box is held");
    cx.update_window(window, |_, w, cx| w.dispatch_action(Box::new(crate::actions::Cancel), cx)).unwrap();
    draw(cx, window);
    assert!(!boxing(cx), "Esc takes the box away");
    let position = pointer.window_point(cx, b);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseUpEvent { button, position, modifiers, click_count: 1 });
    draw(cx, window);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(cx.update(|cx| view.read(cx).selection.len()), 0, "the release selects nothing");
}

/// Live pl230-drag-from-face: a drag straight up from the top face's middle takes nothing on release (a box with no
/// leftward run is a window box, and one with no width holds nothing; it was a crossing box taking the far edges).
#[gpui::test]
fn a_straight_up_drag_takes_nothing(cx: &mut TestAppContext) {
    let (window, view, _top, _) = block_part(cx, "box-straight-up");
    cx.update_window(window, |_, w, cx| {
        let focus = view.read(cx).focus.clone();
        w.focus(&focus, cx);
    })
    .unwrap();
    let a = cx.update(|cx| {
        let v = view.read(cx);
        let body = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        let top = body.mesh.positions.iter().fold(f32::MIN, |m, q| m.max(q[2]));
        let ps: Vec<&[f32; 3]> = body.mesh.positions.iter().filter(|q| (q[2] - top).abs() < 1e-6).collect();
        let (lo, hi) = ps.iter().fold(([f32::MAX; 2], [f32::MIN; 2]), |(lo, hi), q| ([lo[0].min(q[0]), lo[1].min(q[1])], [hi[0].max(q[0]), hi[1].max(q[1])]));
        v.viewport.read(cx).project(glam::DVec3::new(0.5 * (lo[0] + hi[0]) as f64, 0.5 * (lo[1] + hi[1]) as f64, top as f64)).unwrap()
    });
    let pointer = Pointer::new(cx, window, &view);
    let (button, modifiers) = (gpui_kit::MouseButton::Left, Modifiers::default());
    let position = pointer.window_point(cx, a);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseDownEvent { button, position, modifiers, click_count: 1, first_mouse: false });
    std::thread::sleep(std::time::Duration::from_millis(100));
    let b = a - DVec2::new(0.0, 120.0);
    for i in 1..=4 {
        let win = pointer.window_point(cx, a + (b - a) * (i as f64 / 4.0));
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(win, Some(button), modifiers);
        draw(cx, window);
    }
    let position = pointer.window_point(cx, b);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseUpEvent { button, position, modifiers, click_count: 1 });
    draw(cx, window);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(cx.update(|cx| view.read(cx).selection.clone()), Vec::<Reference>::new(), "the release selects nothing");
}

/// User P0 11-17, out of sketch mode: a part in the default iso view with the default planes behind and through it.
/// Under the real pointer every face's middle lights the part (never a plane behind it), a top corner 5 px
/// out to the side lights its vertex (live/feel/3d.json: a vertex lights at 7 px level), and beside the part a plane
/// lights.
#[gpui::test]
fn part_faces_and_vertices_light_over_the_planes_behind(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, _top, _) = block_part(cx, "3d-over-planes");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    // Each face's middle and the part's corners on screen.
    let (faces, corners) = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        let vp = v.viewport.read(cx);
        let p = |q: &[f32; 3]| glam::DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64);
        let faces: Vec<(Reference, DVec2)> = b
            .face_refs
            .iter()
            .zip(&b.mesh.face_ranges)
            .filter_map(|(r, (first, count))| {
                let idx = &b.mesh.indices[*first as usize..(*first + *count) as usize];
                let c = idx.iter().map(|&k| p(&b.mesh.positions[k as usize])).sum::<glam::DVec3>() / idx.len() as f64;
                Some((r.clone(), vp.project(c)?))
            })
            .collect();
        let top_z = b.mesh.positions.iter().map(|q| q[2]).fold(f32::MIN, f32::max);
        let mut corners: Vec<DVec2> = b.mesh.positions.iter().filter(|q| (q[2] - top_z).abs() < 1e-7).filter_map(|q| vp.project(p(q))).collect();
        corners.dedup_by(|a, b| (*a - *b).length() < 0.5);
        (faces, corners)
    });
    assert_eq!(faces.len(), 6, "the block's six faces");
    let pointer = Pointer::new(cx, window, &view);
    let lit = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).hover.clone());
    let mut wrong = Vec::new();
    for (face, at) in &faces {
        pointer.move_to(cx, &view, *at);
        let got = lit(cx);
        // (A hidden face's middle may fall by a seen edge, which lights: the part, never a plane behind it.)
        if !matches!(got, Some(Reference::Face(_) | Reference::Edge(_) | Reference::Vertex(_))) {
            wrong.push(format!("the middle of {face:?} ({:.0}, {:.0}): lit {got:?}, not the part", at.x, at.y));
        }
    }
    // The leftmost and rightmost top corners, 5 px further out.
    let centre = corners.iter().sum::<DVec2>() / corners.len() as f64;
    for corner in [corners.iter().min_by(|a, b| a.x.total_cmp(&b.x)), corners.iter().max_by(|a, b| a.x.total_cmp(&b.x))].into_iter().flatten() {
        let at = *corner + DVec2::new(5.0 * (corner.x - centre.x).signum(), 0.0);
        pointer.move_to(cx, &view, at);
        let got = lit(cx);
        if !matches!(got, Some(Reference::Vertex(_))) {
            wrong.push(format!("5 px beside the corner ({:.0}, {:.0}): lit {got:?}, not its vertex", corner.x, corner.y));
        }
    }
    // Beside the part: some spot lights a plane.
    let (lo, hi) = corners.iter().fold((DVec2::splat(f64::MAX), DVec2::splat(f64::MIN)), |(l, h), c| (l.min(*c), h.max(*c)));
    let spots = [DVec2::new(lo.x - 50.0, hi.y + 60.0), DVec2::new(hi.x + 50.0, hi.y + 60.0), DVec2::new(lo.x - 80.0, lo.y), DVec2::new(hi.x + 80.0, lo.y), DVec2::new((lo.x + hi.x) * 0.5, hi.y + 120.0)];
    let plane = spots.iter().any(|s| {
        pointer.move_to(cx, &view, *s);
        matches!(lit(cx), Some(Reference::Plane(_)))
    });
    if !plane {
        wrong.push("no plane lit beside the part".into());
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// live psui/hover-pick-1120 (lead 20:28, P0): a block wholly behind the Front plane in the default iso view. Through
/// the transparent plane the block lights under the real pointer, never the plane: every face's middle; its
/// top-left edge (a silhouette with only the plane beyond) 4 px out and 3 px in (live 5–6 / 4); 14 px out the plane,
/// which lights only where nothing is behind it, and 14 px in the face.
#[gpui::test]
fn a_block_behind_the_front_plane_lights_through_it(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let doc = serde_json::json!({"units": "mm", "features": [
        {"type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{"corner_rectangle": [[10, 10], [50, 40]]}]},
        {"type": "extrude", "name": "Extrude 1", "params": {"entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW"}}
    ]});
    let (window, view) = part_studio_from(cx, "behind-front-plane", Some(doc));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid));
    draw(cx, window);
    let (faces, edge) = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        let vp = v.viewport.read(cx);
        let p = |q: &[f32; 3]| glam::DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64);
        let faces: Vec<DVec2> = b
            .mesh
            .face_ranges
            .iter()
            .map(|(first, count)| &b.mesh.indices[*first as usize..(*first + *count) as usize])
            .filter_map(|idx| vp.project(idx.iter().map(|&k| p(&b.mesh.positions[k as usize])).sum::<glam::DVec3>() / idx.len() as f64))
            .collect();
        // The top face's left edge (x 10, z 10 mm, along y; a silhouette with only the plane beyond it in iso): a spot on
        // screen a third along it and the screen direction away from the block.
        let (r, pl) = b.edge_refs.iter().zip(&b.mesh.edges).find(|(_, pl)| pl.iter().all(|q| (q[0] - 0.01).abs() < 1e-6 && (q[2] - 0.01).abs() < 1e-6)).expect("the edge at x 10, z 10");
        let (a, z) = (vp.project(p(&pl[0])).unwrap(), vp.project(p(pl.last().unwrap())).unwrap());
        // (Not its middle: a rest there lights the edge's midpoint target, live 1954.)
        let mid = a + (z - a) / 3.0;
        let centre = vp.project(glam::DVec3::new(0.03, 0.025, 0.005)).unwrap();
        let mut out = (z - a).perp().normalize();
        if out.dot(mid - centre) < 0.0 {
            out = -out;
        }
        (faces, (r.clone(), mid, out))
    });
    let pointer = Pointer::new(cx, window, &view);
    let lit = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).hover.clone());
    let mut wrong = Vec::new();
    for at in &faces {
        pointer.move_to(cx, &view, *at);
        let got = lit(cx);
        if !matches!(got, Some(Reference::Face(_) | Reference::Edge(_) | Reference::Vertex(_))) {
            wrong.push(format!("a face's middle ({:.0}, {:.0}): lit {got:?}, not the block", at.x, at.y));
        }
    }
    let (edge_ref, mid, out) = edge;
    for (d, want) in [(14.0, "plane"), (4.0, "edge"), (-3.0, "edge"), (-14.0, "face")] {
        // (Each from afar, as a fresh approach: a lit edge holds further.)
        pointer.move_to(cx, &view, mid + out * 60.0);
        pointer.move_to(cx, &view, mid + out * d);
        let got = lit(cx);
        let ok = match want {
            "plane" => matches!(got, Some(Reference::Plane(_))),
            "edge" => got.as_ref() == Some(&edge_ref),
            _ => matches!(got, Some(Reference::Face(_))),
        };
        if !ok {
            wrong.push(format!("{d:+} px off the top-left edge: lit {got:?}, want the {want}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// qa SELFEEL-PART-ROW (11-17, green 592b0fc9; live2 sel-feel row 5): through the Parts list with real pointer
/// events, Part 1's row hovered, then Part 2's, then a click on it: Part 2 is selected and lit as hovered, Part 1's
/// hover outline doesn't stay.
#[gpui::test]
fn a_part_row_clicked_after_passing_another_leaves_no_stale_hover(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "part-row-hover", Some(starts["two-blocks"].clone()));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).count() == 2 && !view.read(cx).ui_busy());
    draw(cx, window);
    let ids: Vec<_> = cx.update(|cx| view.read(cx).display.bodies.iter().map(|b| b.id.clone()).collect());
    let row = |cx: &mut TestAppContext, id: &noshape_model::reference::BodyId| {
        let sel: &'static str = Box::leak(format!("part-row-{id}").into_boxed_str());
        gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(sel).expect("the part's row").center()
    };
    let (r1, r2) = (row(cx, &ids[0]), row(cx, &ids[1]));
    let mv = |cx: &mut TestAppContext, at: Point<gpui_kit::Pixels>| {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(at, None, Modifiers::default());
        draw(cx, window);
    };
    let hover = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).hover.clone());
    let (p1, p2) = (Reference::Body(ids[0].clone()), Reference::Body(ids[1].clone()));
    mv(cx, r1);
    assert_eq!(hover(cx), Some(p1.clone()), "Part 1's row lights Part 1");
    for k in 1..=4 {
        mv(cx, gpui_kit::point(r1.x, r1.y + (r2.y - r1.y) * (k as f32 / 4.0)));
    }
    assert_eq!(hover(cx), Some(p2.clone()), "on Part 2's row, Part 2 lit and Part 1 not");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(r2, Modifiers::default());
    draw(cx, window);
    let selection = cx.update(|cx| view.read(cx).selection.clone());
    assert_eq!(selection, vec![p2.clone()], "the click selects Part 2");
    assert_ne!(hover(cx), Some(p1), "Part 1's outline doesn't stay");
}

/// live hm1218-hovcomb-ps P3: a right drag from a lit face orbits and the face goes dark at its first move; nothing
/// lights while the button is held, even with the pointer resting over the part.
#[gpui::test]
fn an_orbit_lights_nothing_while_held(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, _top, _) = block_part(cx, "orbit-hover");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let at = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        let c = b.mesh.positions.iter().fold(glam::DVec3::ZERO, |c, p| c + glam::DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64)) / b.mesh.positions.len() as f64;
        v.viewport.read(cx).project(c).unwrap()
    });
    let pointer = Pointer::new(cx, window, &view);
    let lit = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).hover.clone());
    pointer.move_to(cx, &view, at);
    assert!(lit(cx).is_some(), "the part's middle lights before the orbit");
    let path: Vec<_> = (0..=8).map(|k| pointer.window_point(cx, at + DVec2::new(5.0 * f64::from(k), 0.0))).collect();
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_mouse_down(path[0], gpui_kit::MouseButton::Right, Modifiers::default());
    for &to in &path[1..] {
        vcx.simulate_mouse_move(to, gpui_kit::MouseButton::Right, Modifiers::default());
    }
    pointer.settle(cx, &view);
    assert_eq!(lit(cx), None, "lit while the orbit is held");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_up(path[8], gpui_kit::MouseButton::Right, Modifiers::default());
}

/// live psui/feature-dialogs-1117 (lead 11-17 ~22:40, P0): while a dialog's first box is active, hover is filtered by
/// what the box takes, under the real pointer in iso with the planes shown. Extrude: an edge lights the face beside it
/// (never the edge); Fillet / Chamfer: a vertex lights an edge at it; Boolean: a face lights the whole part; a plane's
/// empty spot lights nothing in any of them.
#[gpui::test]
fn a_dialogs_active_box_filters_what_lights(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, _top, _) = block_part(cx, "dialog-hover-filter");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    // The top face's longest edge a third along, a top corner, the top face's middle and an empty spot over a plane.
    let (edge_at, corner, face_at) = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        let vp = v.viewport.read(cx);
        let p = |q: &[f32; 3]| glam::DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64);
        let top_z = b.mesh.positions.iter().map(|q| q[2]).fold(f32::MIN, f32::max);
        let (a, z) = b
            .mesh
            .edges
            .iter()
            .filter(|pl| pl.iter().all(|q| (q[2] - top_z).abs() < 1e-7))
            .filter_map(|pl| Some((vp.project(p(pl.first()?))?, vp.project(p(pl.last()?))?)))
            .max_by(|x, y| (x.1 - x.0).length().total_cmp(&(y.1 - y.0).length()))
            .unwrap();
        let tops: Vec<DVec2> = b.mesh.positions.iter().filter(|q| (q[2] - top_z).abs() < 1e-7).filter_map(|q| vp.project(p(q))).collect();
        let centre = tops.iter().sum::<DVec2>() / tops.len() as f64;
        (a + (z - a) / 3.0, a, centre)
    });
    let pointer = Pointer::new(cx, window, &view);
    let lit = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).hover.clone());
    let plane_spot = [DVec2::new(face_at.x - 220.0, face_at.y + 120.0), DVec2::new(face_at.x + 220.0, face_at.y + 120.0), DVec2::new(face_at.x, face_at.y + 200.0)]
        .into_iter()
        .find(|s| {
            pointer.move_to(cx, &view, *s);
            matches!(lit(cx), Some(Reference::Plane(_)))
        })
        .expect("a plane beside the part, no dialog");
    let mut wrong = Vec::new();
    for (ty, at, want) in [
        ("extrude", edge_at, "face"),
        ("fillet", corner, "edge"),
        ("chamfer", corner, "edge"),
        ("booleanBodies", face_at, "part"),
    ] {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature(ty, w, cx))).unwrap();
        wait_until(cx, window, |cx| view.read(cx).edit.is_some() && !view.read(cx).ui_busy());
        pointer.move_to(cx, &view, at);
        // (What is drawn lit: a face under a parts box stands for its part.)
        let got = cx.update(|cx| view.read(cx).highlighted_hover(cx));
        let ok = match want {
            "face" => matches!(got.as_slice(), [Reference::Face(_)]),
            "edge" => matches!(got.as_slice(), [Reference::Edge(_)]),
            _ => matches!(got.as_slice(), [Reference::Body(_)]),
        };
        if !ok {
            wrong.push(format!("{ty}: lit {got:?}, want a {want}"));
        }
        pointer.move_to(cx, &view, plane_spot);
        if let Some(got) = lit(cx) {
            wrong.push(format!("{ty}: a plane's spot lit {got:?}, want nothing"));
        }
        keys(cx, window, &["escape", "escape"]);
        wait_until(cx, window, |cx| view.read(cx).edit.is_none());
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live2 hover matrix 12-15 row 2: in Extrude's planar "Faces and sketch regions", a face the field refuses gives way to
/// the nearest it takes: the pointer on a hole's wall 3 px under its rim lights the top face, and a click there takes it.
#[gpui::test]
fn a_refused_face_gives_way_to_the_nearest_face_the_field_takes(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let doc = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "face through [20, 15, 10]", "shapes": [{ "circle": [[20, 15], [25, 15]] }] },
        { "type": "extrude", "name": "Extrude 2", "params": { "entities": ["Sketch 2 region 0"], "endBound": "THROUGH_ALL", "operationType": "REMOVE" } },
    ] });
    let (window, view) = part_studio_from(cx, "refused-face-gives-way", Some(doc));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.iter().any(|b| b.face_refs.len() == 7));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).edit.is_some() && !view.read(cx).ui_busy());
    // The rim's far side on screen (its highest point), the wall below it.
    let rim = cx.update(|cx| {
        let vp = view.read(cx).viewport.read(cx);
        (0..360).filter_map(|d| vp.project(glam::DVec3::new(0.020 + 0.005 * (d as f64).to_radians().cos(), 0.015 + 0.005 * (d as f64).to_radians().sin(), 0.010))).min_by(|a, b| a.y.total_cmp(&b.y)).unwrap()
    });
    let pointer = Pointer::new(cx, window, &view);
    pointer.move_to(cx, &view, rim + DVec2::new(0.0, 3.0));
    let planar = |cx: &mut TestAppContext, r: &Reference| cx.update(|cx| view.read(cx).face_fits(r, noshape_model::params::QueryFilter::PLANAR_FACE) && matches!(r, Reference::Face(_)));
    let got = cx.update(|cx| view.read(cx).highlighted_hover(cx));
    assert!(got.len() == 1 && planar(cx, &got[0]), "the top face lit, not nothing: {got:?}");
    pointer.click(cx, &view, rim + DVec2::new(0.0, 3.0));
    let picked = cx.update(|cx| view.read(cx).edit.as_ref().unwrap().dialog.read(cx).feature.params.query("entities").to_vec());
    assert_eq!(picked, got, "the click takes what lit");
}

/// Live rh439-helix-circle-edge s4: under Helix's "Conical or cylindrical face" a click on the pin's top circle takes the
/// pin's side face (the pick held faces only there, so the click met the top face, which the field doesn't take).
#[gpui::test]
fn helix_takes_the_cylinder_of_a_clicked_circle(cx: &mut TestAppContext) {
    use noshape_model::params::QueryFilter;
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "helix-circle-click", Some(starts["pin"].clone()));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("helix", w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).edit.is_some() && !view.read(cx).ui_busy());
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Helix dialog").dialog.clone());
    let at = cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(0.005, 0.0, 0.03))).expect("the top circle on screen");
    let pointer = Pointer::new(cx, window, &view);
    pointer.move_to(cx, &view, at);
    pointer.click(cx, &view, at);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let got = cx.update(|cx| dialog.read(cx).feature.params.query("entities").to_vec());
    assert!(got.len() == 1 && cx.update(|cx| view.read(cx).face_fits(&got[0], QueryFilter::CYLINDRICAL_FACE)), "took {got:?}, want the pin's side face");
}

/// Live cp227-axis-twice, clicked through the GPU pick: the axis edge clicked again under the pattern's preview leaves
/// Axis of pattern.
#[gpui::test]
fn an_axis_edge_clicked_again_on_screen_leaves_its_field(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "axis-twice-gpu", Some(starts["block"].clone()));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("circularPattern", w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).edit.is_some() && !view.read(cx).ui_busy());
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    let at = |cx: &mut TestAppContext, p: [f64; 3]| cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::from(p) * 1e-3)).expect("on screen");
    let pointer = Pointer::new(cx, window, &view);
    let face = at(cx, [20., 15., 10.]);
    pointer.move_to(cx, &view, face);
    pointer.click(cx, &view, face);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update(|cx| dialog.update(cx, |d, _| d.user_focus_query("axis")));
    let edge = at(cx, [40., 15., 10.]);
    let mut axis = Vec::new();
    for _ in 0..2 {
        pointer.move_to(cx, &view, edge);
        pointer.click(cx, &view, edge);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        draw(cx, window);
        axis.push(cx.update(|cx| dialog.read(cx).feature.params.query("axis").len()));
    }
    assert_eq!(axis, vec![1, 0], "Axis of pattern after the first and second click");
}

/// Live cs62-reclick s15, clicked through the GPU pick: a top corner clicked again under Constrained surface's preview
/// leaves the Vertices (three entries).
#[gpui::test]
fn a_vertex_clicked_again_under_the_preview_leaves_the_vertices(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "cs-reclick-gpu", Some(starts["block"].clone()));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("constrainedSurface", w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).edit.is_some() && !view.read(cx).ui_busy());
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    let at = |cx: &mut TestAppContext, p: [f64; 3]| cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::from(p) * 1e-3)).expect("on screen");
    let pointer = Pointer::new(cx, window, &view);
    let mut counts = Vec::new();
    for p in [[0., 0., 10.], [40., 0., 10.], [40., 30., 10.], [0., 30., 10.], [0., 0., 10.]] {
        let q = at(cx, p);
        pointer.move_to(cx, &view, q);
        pointer.click(cx, &view, q);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        draw(cx, window);
        counts.push(cx.update(|cx| dialog.read(cx).feature.params.array("vertices").len()));
    }
    assert_eq!(counts, vec![1, 2, 3, 4, 3], "Vertices after each click");
}

/// Live2 sel-feel (11-17 22:12): while a box is dragged across a part nothing lights under the pointer, its faces and
/// edges included; on release what the box takes is selected at once (live's window box round a block: 18).
#[gpui::test]
fn a_box_drag_lights_nothing_and_selects_at_release(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, _top, _) = block_part(cx, "box-drag-hover");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let (lo, hi) = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        let vp = v.viewport.read(cx);
        let s: Vec<DVec2> = b.mesh.positions.iter().filter_map(|q| vp.project(glam::DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64))).collect();
        (s.iter().fold(DVec2::splat(f64::MAX), |m, p| m.min(*p)), s.iter().fold(DVec2::splat(f64::MIN), |m, p| m.max(*p)))
    });
    let pointer = Pointer::new(cx, window, &view);
    let lit = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).hover.clone());
    // The part lights at rest under the pointer first (the test can see a hover).
    pointer.move_to(cx, &view, (lo + hi) * 0.5);
    assert!(lit(cx).is_some(), "the part's middle lights at rest");
    // A start beside the part where nothing lights.
    let start = [DVec2::new(lo.x - 40.0, lo.y - 40.0), DVec2::new(hi.x + 40.0, lo.y - 40.0), DVec2::new(lo.x - 40.0, hi.y + 40.0), DVec2::new(hi.x + 40.0, hi.y + 40.0)]
        .into_iter()
        .find(|s| {
            pointer.move_to(cx, &view, *s);
            lit(cx).is_none()
        })
        .expect("a spot beside the part where nothing lights");
    let end = DVec2::new(if start.x < lo.x { hi.x + 40.0 } else { lo.x - 40.0 }, if start.y < lo.y { hi.y + 40.0 } else { lo.y - 40.0 });
    let at = pointer.window_point(cx, start);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: 1, first_mouse: false });
    // A person's press lasts past the 50 ms a left press needs to become a drag (the viewport's clock: the wall's): the
    // first move is the drag's (it moved straight on, so the drag began at the second move, which may light by the
    // first-move rule: main red 18:4x).
    std::thread::sleep(std::time::Duration::from_millis(100));
    let mut wrong = Vec::new();
    for i in 1..=12 {
        let p = start + (end - start) * (i as f64 / 12.0);
        let win = pointer.window_point(cx, p);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(win, Some(gpui_kit::MouseButton::Left), Modifiers::default());
        // (A person's slow drag: frames and picks come back between moves.)
        pointer.frames(cx, &view);
        // (The first move may light what it ends over, the box waiting a move: live's first-move rule, the test above.)
        let got = lit(cx);
        if got.is_some() && i > 1 {
            wrong.push(format!("box drag step {i} at {p:?}: lit {got:?}"));
        }
    }
    let win = pointer.window_point(cx, end);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position: win, modifiers: Modifiers::default(), click_count: 1 });
    // At the release itself, no GPU readback first (live recheck 11-18: ours showed it 4–5 frames after the box went).
    let n = cx.update(|cx| view.read(cx).selection.len());
    if n != 18 {
        wrong.push(format!("released: {n} selected at once, want live's 18 (6 faces, 12 edges)"));
    }
    // The box stays until the frame with the selection is up, then goes (live recheck 5c922906: ours showed frames
    // with neither).
    let shown = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).viewport.read(cx).box_shown());
    if !shown(cx) {
        wrong.push("released: the box went before a frame with the selection".into());
    }
    let t = std::time::Instant::now();
    while shown(cx) && waiting(t) {
        pointer.frames(cx, &view);
    }
    if shown(cx) {
        wrong.push("the box stayed after frames with the selection".into());
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live2 hm1225-boxout-ps (two takes alike), outside a sketch with a face selected: a box begun as a long press adds what
/// it takes and the next click does nothing, the second clears; after a quick box the first clears, as after a slow one
/// that takes nothing.
#[gpui::test]
fn a_part_studio_box_begun_as_a_long_press_takes_the_next_click(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, _top, _) = block_part(cx, "box-long-press");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let (lo, hi) = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        let vp = v.viewport.read(cx);
        let s: Vec<DVec2> = b.mesh.positions.iter().filter_map(|q| vp.project(glam::DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64))).collect();
        (s.iter().fold(DVec2::splat(f64::MAX), |m, p| m.min(*p)), s.iter().fold(DVec2::splat(f64::MIN), |m, p| m.max(*p)))
    });
    let pointer = Pointer::new(cx, window, &view);
    let clock = std::rc::Rc::new(std::cell::Cell::new(cx.update(|cx| pointer.vp.read(cx).now())));
    let c = clock.clone();
    cx.update(|cx| pointer.vp.update(cx, |vp, _| vp.set_clock(move || c.get())));
    let later = |ms: u64| clock.set(clock.get() + std::time::Duration::from_millis(ms));
    let lit = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).hover.clone());
    let picked = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).selection.len());
    pointer.move_to(cx, &view, (lo + hi) * 0.5);
    let face = lit(cx).expect("the part's middle lights");
    // Three places to begin a box: on the part's face, on a plane's square beside the part, on nothing.
    let on_plane = |cx: &mut TestAppContext, s: DVec2| {
        cx.update(|cx| {
            let v = view.read(cx);
            let (o, d) = v.viewport.read(cx).ray(s);
            !noshape_model::interaction::planes_along_ray(&v.display, o, d, 0.0).is_empty()
        })
    };
    let mid = (lo + hi) * 0.5;
    let beside: Vec<DVec2> = [25.0, 45.0, 70.0, 100.0, 140.0, 190.0]
        .into_iter()
        .flat_map(|e| [DVec2::new(lo.x - e, lo.y - e), DVec2::new(hi.x + e, lo.y - e), DVec2::new(lo.x - e, hi.y + e), DVec2::new(hi.x + e, hi.y + e)])
        .collect();
    let plane = beside.iter().copied().find(|s| on_plane(cx, *s)).expect("a spot beside the part on a plane's square");
    let mut off = None;
    for s in &beside {
        pointer.move_to(cx, &view, *s);
        if off.is_none() && !on_plane(cx, *s) && lit(cx).is_none() {
            off = Some(*s);
        }
    }
    let off = off.expect("a spot beside the part on nothing");
    // From a start over the part and beyond it, or away from it.
    let over = |s: DVec2| mid + (mid - s).normalize_or(DVec2::NEG_ONE) * ((hi - lo).length() * 0.5 + 30.0);
    let away = |s: DVec2| s + (s - mid).normalize() * 30.0;
    let mut wrong = Vec::new();
    // (Where it begins, how far it is 450 ms after the press, where it is let go; whether the box takes something, whether
    // the planes are hidden, whether the next click is lost: live2 hm1225-longclick.)
    let cases = [
        (plane, 8.0, over(plane), true, false, true),
        (plane, 0.0, over(plane), true, false, true),
        (plane, 16.0, over(plane), true, false, false),
        (plane, 8.0, away(plane), false, false, false),
        (plane, 0.0, over(plane), true, true, false),
        (off, 0.0, over(off), true, false, false),
        (mid, 0.0, over(mid), true, false, true),
        (mid, 16.0, over(mid), true, false, false),
    ];
    for (start, gone, to, takes, hidden, long) in cases {
        cx.update(|cx| view.update(cx, |v, _| std::sync::Arc::make_mut(&mut v.display).planes.iter_mut().for_each(|p| p.hidden = hidden)));
        cx.update(|cx| view.update(cx, |v, _| v.selection = vec![face.clone()]));
        later(2000);
        pointer.move_to(cx, &view, start);
        let dir = (to - start).normalize();
        let down = pointer.window_point(cx, start);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_down(down, gpui_kit::MouseButton::Left, Modifiers::default());
        for (ms, at) in [(200, start + dir * gone * 0.5), (250, start + dir * gone), (300, (start + to) * 0.5), (100, to)] {
            later(ms);
            let at = pointer.window_point(cx, at);
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(at, Some(gpui_kit::MouseButton::Left), Modifiers::default());
            pointer.frames(cx, &view);
        }
        let up = pointer.window_point(cx, to);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_up(up, gpui_kit::MouseButton::Left, Modifiers::default());
        pointer.settle(cx, &view);
        let boxed = picked(cx);
        if (boxed > 1) != takes {
            wrong.push(format!("{start} {gone} px to {to}: {boxed} selected by the box"));
        }
        later(2000);
        pointer.click(cx, &view, off);
        let first = picked(cx);
        if first != if long { boxed } else { 0 } {
            wrong.push(format!("{start} {gone} px to {to}: {boxed} selected, {first} after the first click"));
        }
        later(2000);
        pointer.click(cx, &view, off);
        if picked(cx) != 0 {
            wrong.push(format!("{start} {gone} px to {to}: {} after the second click", picked(cx)));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live feel-box-drag-over-front-plane (B472): a box dragged from empty space (lower right) to over the Front plane, held,
/// lights and selects nothing; released, it still selects nothing.
#[gpui::test]
fn a_box_drag_ending_over_a_plane_selects_nothing(cx: &mut TestAppContext) {
    if !in_classics_view_in_both_looks(module_path!(), "a_box_drag_ending_over_a_plane_selects_nothing") {
        return;
    }
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = part_studio(cx, "box-drag-plane");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.planes.is_empty());
    let (start, end) = cx.update(|cx| {
        let v = view.read(cx);
        let vp = v.viewport.read(cx);
        let front = v.display.planes.iter().find(|p| p.reference == Reference::Plane(DatumPlane::Front)).expect("the Front plane");
        (vp.size() * DVec2::new(0.92, 0.85), vp.project(front.corner(-0.7, 0.7)).expect("on screen"))
    });
    let pointer = Pointer::new(cx, window, &view);
    let lit = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).hover.clone());
    pointer.move_to(cx, &view, end);
    assert_eq!(lit(cx), Some(Reference::Plane(DatumPlane::Front)), "the Front plane lights at rest there");
    pointer.move_to(cx, &view, start);
    assert_eq!(lit(cx), None, "nothing under the start");
    let at = pointer.window_point(cx, start);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: 1, first_mouse: false });
    std::thread::sleep(std::time::Duration::from_millis(100));
    for i in 1..=12 {
        let win = pointer.window_point(cx, start + (end - start) * (i as f64 / 12.0));
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(win, Some(gpui_kit::MouseButton::Left), Modifiers::default());
        pointer.frames(cx, &view);
    }
    let state = |cx: &mut TestAppContext| cx.update(|cx| (view.read(cx).hover.clone(), view.read(cx).selection.len()));
    assert_eq!(state(cx), (None, 0), "(lit, selected) held over the Front plane");
    let win = pointer.window_point(cx, end);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position: win, modifiers: Modifiers::default(), click_count: 1 });
    pointer.frames(cx, &view);
    assert_eq!(cx.update(|cx| view.read(cx).selection.len()), 0, "selected after the release");
}

/// Live2 hover-p0 (11-17 12:35) and reach-px-1119: a plane lights over its whole inside and up to 6 px out past a
/// vertical edge, 7.2 past iso's slanted one. Checked on each outer edge of each default plane in the iso view where no
/// other plane is near, coming in from outside.
#[gpui::test]
fn a_plane_lights_6_px_past_its_edge(cx: &mut TestAppContext) {
    if !in_classics_view_in_both_looks(module_path!(), "a_plane_lights_6_px_past_its_edge") {
        return;
    }
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = part_studio(cx, "plane-edge-reach");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let quads: Vec<(Reference, [DVec2; 4])> = cx.update(|cx| {
        let v = view.read(cx);
        let vp = v.viewport.read(cx);
        v.display.planes.iter().filter(|p| !p.hidden).filter_map(|p| Some((p.reference.clone(), [vp.project(p.corner(-1., -1.))?, vp.project(p.corner(1., -1.))?, vp.project(p.corner(1., 1.))?, vp.project(p.corner(-1., 1.))?]))).collect()
    });
    assert_eq!(quads.len(), 3, "the three default planes shown");
    let inside = |q: &[DVec2; 4], p: DVec2| {
        let s: Vec<f64> = (0..4).map(|k| (q[(k + 1) % 4] - q[k]).perp_dot(p - q[k])).collect();
        s.iter().all(|x| *x >= 0.0) || s.iter().all(|x| *x <= 0.0)
    };
    let seg_dist = |a: DVec2, b: DVec2, p: DVec2| {
        let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
        (a + (b - a) * t - p).length()
    };
    let pointer = Pointer::new(cx, window, &view);
    let mut wrong = Vec::new();
    for (plane, q) in &quads {
        let centre = q.iter().sum::<DVec2>() / 4.0;
        // A spot on an outer edge whose 20 px outside touches no other plane and is in the viewport.
        let size = cx.update(|cx| pointer.vp.read(cx).size());
        let spots: Vec<(DVec2, DVec2)> = (0..4).filter_map(|k| [0.3, 0.5, 0.7].into_iter().find_map(|t| {
            let (a, b) = (q[k], q[(k + 1) % 4]);
            let on = a + (b - a) * t;
            let mut n = (b - a).perp().normalize();
            if n.dot(on - centre) < 0.0 {
                n = -n;
            }
            let far = on + n * 20.0;
            let clear = quads.iter().all(|(r, o)| {
                let edges = (0..4).map(|j| seg_dist(o[j], o[(j + 1) % 4], far)).fold(f64::MAX, f64::min);
                (r == plane || (!inside(o, on + n * 4.0) && !inside(o, on - n * 20.0))) && !inside(o, far) && edges > 15.0
            });
            (clear && far.x > 20.0 && far.y > 20.0 && far.x < size.x - 20.0 && far.y < size.y - 20.0).then_some((on, n))
        })).collect();
        if spots.is_empty() {
            wrong.push(format!("{plane:?}: no outer edge clear of the other planes"));
        }
        for (on, n) in spots {
            // Live reach-px-1119: lit at 6 px off a vertical edge (7: not), at 7.2 off iso's slanted one (8.05: not);
            // the steeper edges not measured there, 6 in and 9 out.
            let level = n.x.abs() > 0.99;
            let slanted = (n.x.abs() - n.y.abs()).abs() < 0.2;
            let (lit_at, out_at) = if level { (6.0, 7.0) } else if slanted { (7.0, 8.05) } else { (6.0, 9.0) };
            for (d, want) in [(20.0, false), (out_at, false), (lit_at, true), (-20.0, true)] {
                pointer.move_to(cx, &view, on + n * 30.0);
                pointer.move_to(cx, &view, on + n * d);
                let lit = cx.update(|cx| view.read(cx).hover.clone());
                if (lit.as_ref() == Some(plane)) != want {
                    let at = n.y.atan2(n.x).to_degrees();
                    wrong.push(format!("{plane:?}: {d} px out across an edge at {at:.0}° lit {lit:?}, want {}", if want { "the plane" } else { "nothing" }));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live2 sel-feel (11-17, box-e/ltr-from-plane; qa FEEL-PLANE-FIRST-MOVE): a press on empty space whose first move ends
/// over a default plane lights the plane and draws no box, nor does a 1 px nudge; the next move draws it.
#[gpui::test]
fn a_box_whose_first_move_ends_on_a_plane_waits_a_move(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = part_studio(cx, "box-first-move-plane");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    // Spots near each shown plane's corners (where no other plane is over them: the one lit at rest).
    let spots: Vec<(Reference, DVec2)> = cx.update(|cx| {
        let v = view.read(cx);
        let vp = v.viewport.read(cx);
        v.display.planes.iter().filter(|p| !p.hidden).flat_map(|p| [(-0.8, -0.8), (0.8, -0.8), (0.8, 0.8), (-0.8, 0.8)].map(|(u, v)| (p.reference.clone(), p.corner(u, v)))).filter_map(|(r, w)| Some((r, vp.project(w)?))).collect()
    });
    let pointer = Pointer::new(cx, window, &view);
    let lit = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).hover.clone());
    let (plane, centre) = spots
        .into_iter()
        .find(|(plane, at)| {
            pointer.move_to(cx, &view, *at);
            lit(cx).as_ref() == Some(plane)
        })
        .expect("a plane's corner that lights it at rest");
    let empty = DVec2::new(15.0, 15.0);
    pointer.move_to(cx, &view, empty);
    assert!(lit(cx).is_none(), "nothing lights at the viewport's corner");
    let press = pointer.window_point(cx, empty);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: press, modifiers: Modifiers::default(), click_count: 1, first_mouse: false });
    // (Past the press's hold time, as a person's drag.)
    std::thread::sleep(std::time::Duration::from_millis(250));
    let drag_to = |cx: &mut TestAppContext, at: DVec2| {
        let win = pointer.window_point(cx, at);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(win, Some(gpui_kit::MouseButton::Left), Modifiers::default());
        pointer.frames(cx, &view);
        (lit(cx), cx.update(|cx| pointer.vp.read(cx).box_drag()))
    };
    let first = {
        let at = drag_to(cx, centre);
        // (The first move's pick comes back from the GPU's thread: wait for what it decides, a light or a box.)
        let t = std::time::Instant::now();
        let mut at = at;
        while at == (None, false) && waiting(t) {
            pointer.frames(cx, &view);
            at = (lit(cx), cx.update(|cx| pointer.vp.read(cx).box_drag()));
        }
        at
    };
    let nudged = drag_to(cx, centre + DVec2::new(1.0, 0.0));
    let next = drag_to(cx, centre + DVec2::new(20.0, 10.0));
    let up = pointer.window_point(cx, centre + DVec2::new(20.0, 10.0));
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position: up, modifiers: Modifiers::default(), click_count: 1 });
    assert_eq!(
        (first, nudged.1, next.1),
        ((Some(plane), false), false, true),
        "((lit, box) at the first move onto the plane, box after a 1 px nudge, box after the next move)"
    );
}

/// Live box-hover-1122 (qa FEEL-PS-BOX-DRAG-HOVER): a press on a lit plane starts a box; that plane stays lit through the
/// whole drag, nothing else lights (the other planes crossed included), and it goes out at the release, unselected.
#[gpui::test]
fn a_box_from_a_plane_keeps_that_plane_lit_to_the_release(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = part_studio(cx, "box-from-plane");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let spots: Vec<(Reference, DVec2)> = cx.update(|cx| {
        let v = view.read(cx);
        let vp = v.viewport.read(cx);
        v.display.planes.iter().filter(|p| !p.hidden).flat_map(|p| [(-0.8, -0.8), (0.8, -0.8), (0.8, 0.8), (-0.8, 0.8)].map(|(u, v)| (p.reference.clone(), p.corner(u, v)))).filter_map(|(r, w)| Some((r, vp.project(w)?))).collect()
    });
    let pointer = Pointer::new(cx, window, &view);
    let lit = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).hover.clone());
    let (plane, start) = spots
        .into_iter()
        .find(|(plane, at)| {
            pointer.move_to(cx, &view, *at);
            lit(cx).as_ref() == Some(plane)
        })
        .expect("a plane's corner that lights it at rest");
    // Across the view's middle, over the other planes.
    let size = cx.update(|cx| pointer.vp.read(cx).size());
    let end = DVec2::new(size.x - start.x, size.y - start.y);
    let press = pointer.window_point(cx, start);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: press, modifiers: Modifiers::default(), click_count: 1, first_mouse: false });
    std::thread::sleep(std::time::Duration::from_millis(250));
    let mut wrong = Vec::new();
    let mut boxed = false;
    for i in 1..=12 {
        let p = start + (end - start) * (i as f64 / 12.0);
        let win = pointer.window_point(cx, p);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(win, Some(gpui_kit::MouseButton::Left), Modifiers::default());
        pointer.frames(cx, &view);
        boxed |= cx.update(|cx| pointer.vp.read(cx).box_drag());
        let got = lit(cx);
        if got.as_ref() != Some(&plane) {
            wrong.push(format!("box drag step {i} at {p:?}: lit {got:?}, live the pressed plane {plane:?}"));
        }
    }
    if !boxed {
        wrong.push("a press on a plane drew no box".into());
    }
    let up = pointer.window_point(cx, end);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position: up, modifiers: Modifiers::default(), click_count: 1 });
    pointer.frames(cx, &view);
    if let Some(got) = lit(cx) {
        wrong.push(format!("released: {got:?} still lit"));
    }
    if cx.update(|cx| view.read(cx).selection.contains(&plane)) {
        wrong.push("released: the plane selected".into());
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live hover-pick-1120 (11-17 20:41): a mate connector on a face wins over the face across its drawn disc and triad:
/// lit 22 px out to either side, 13 px up or down, in the iso view.
#[gpui::test]
fn a_mate_connector_wins_over_its_face_across_its_disc(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, top, _) = block_part(cx, "connector-reach");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("mateConnector", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update(|cx| {
        let dialog = view.read(cx).edit.as_ref().map(|e| e.dialog.clone()).expect("the dialog");
        dialog.update(cx, |d, cx| d.add_pick(top.clone(), cx));
    });
    draw(cx, window);
    wait_until(cx, window, |cx| view.read(cx).edit.as_ref().is_some_and(|e| e.dialog.read(cx).can_submit()));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none() && !view.read(cx).display.connectors.is_empty());
    draw(cx, window);
    let o = cx.update(|cx| {
        let v = view.read(cx);
        v.viewport.read(cx).project(v.display.connectors[0].origin).unwrap()
    });
    let pointer = Pointer::new(cx, window, &view);
    let lit = |cx: &mut TestAppContext, at: DVec2| {
        pointer.move_to(cx, &view, o + DVec2::new(0.0, 60.0));
        pointer.move_to(cx, &view, at);
        cx.update(|cx| view.read(cx).hover.clone())
    };
    let mut wrong = Vec::new();
    for (d, want) in [(DVec2::new(22.0, 0.0), true), (DVec2::new(-22.0, 0.0), true), (DVec2::new(0.0, 13.0), true), (DVec2::new(0.0, -13.0), true), (DVec2::new(27.0, 0.0), false), (DVec2::new(0.0, 18.0), false)] {
        let got = lit(cx, o + d);
        if matches!(got, Some(Reference::MateConnector { .. })) != want {
            wrong.push(format!("{d:?} from the connector: lit {got:?}, want {}", if want { "the connector" } else { "the face" }));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live mc232-face-twice: a Mate connector's face clicked again where its own preview glyph sits goes to the face, which
/// takes Part 1 out of Select owner entity (active after the first pick): the owner field empties and Attachment turns None.
#[gpui::test]
fn a_mate_connectors_face_clicked_twice_takes_its_owner_out(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, top, _) = block_part(cx, "connector-face-twice");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("mateConnector", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone()).expect("the dialog"));
    cx.update(|cx| dialog.update(cx, |d, cx| d.add_pick(top.clone(), cx)));
    draw(cx, window);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.connectors.is_empty());
    let fields = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let p = &dialog.read(cx).feature.params;
            (p.query("originQuery").len(), p.query("ownerPart").len(), p.enum_("attachmentOption").to_string())
        })
    };
    assert_eq!(fields(cx), (1, 1, "TO_SELECTION".to_string()), "(origin, owner, attachment) after the first pick");
    let o = cx.update(|cx| {
        let v = view.read(cx);
        v.viewport.read(cx).project(v.display.connectors[0].origin).unwrap()
    });
    let pointer = Pointer::new(cx, window, &view);
    pointer.move_to(cx, &view, o);
    pointer.click(cx, &view, o);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(fields(cx), (1, 0, "NONE".to_string()), "(origin, owner, attachment) after the second click");
}

/// Live ue470 s78 (live2 ue470-s132-1208 camera trace): N in a sketch whose plane the view already looks normal to turns
/// to its other side: Sketch 1's N looks down Top, Sketch 2 on the part's top face then looks up from below.
#[gpui::test]
fn n_in_a_sketch_already_viewed_normal_turns_to_its_other_side(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "n-other-side", Some(starts["maker-plate"].clone()));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    let n_settled = |cx: &mut TestAppContext| {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("n");
        for _ in 0..300 {
            draw(cx, window);
            if !cx.update(|cx| view.read(cx).viewport.read(cx).camera_moving()) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        cx.update(|cx| view.read(cx).viewport.read(cx).camera.forward())
    };
    let sketch_on = |cx: &mut TestAppContext, plane: Reference| {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                v.selection = vec![plane];
                v.start_feature("sketch", w, cx);
            })
        })
        .unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).sketch.is_some());
    };
    sketch_on(cx, Reference::Plane(DatumPlane::Top));
    let fwd = n_settled(cx);
    assert!(fwd.distance(glam::DVec3::NEG_Z) < 1e-6, "Sketch 1 looks down Top: {fwd:?}");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).sketch.is_none());
    let top = cx.update(|cx| {
        let v = view.read(cx);
        let at = v.vp().read(cx).project(glam::DVec3::new(0.03, 0.02, 0.01)).unwrap();
        v.model_face_at(at, cx).unwrap()
    });
    sketch_on(cx, top);
    let fwd = n_settled(cx);
    assert!(fwd.distance(glam::DVec3::Z) < 1e-6, "Sketch 2 on the top face looks up from below: {fwd:?}");
}

/// Live B558 (ms558-arc-pick-*, maker-plate's bottom-left R8 arc, centre (8, 8, 10), at live's iso camera): at 0.2754 mm
/// a pixel a click 20 or 27 deg off the arc's middle (6.3, 8.8 px; inside the 9 px square) picks its midpoint, 31 deg
/// (6.0 px from the end) and the end pick the end vertex; at 0.1545 mm 20 deg off (7.6, -8.1 px) is still the midpoint;
/// 30 notches in (0.0487 mm) it is the arc.
#[gpui::test]
fn a_small_arc_picks_its_midpoint_or_end_until_zoomed_in(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "arc-pick", Some(starts["maker-plate"].clone()));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    let pointer = Pointer::new(cx, window, &view);
    let centre = glam::DVec3::new(0.008, 0.008, 0.01);
    let on_arc = |deg: f64| centre + 0.008 * glam::DVec3::new(deg.to_radians().cos(), deg.to_radians().sin(), 0.0);
    // Live's end vertex at fit is at (1107.66, 494.81) px: ours put at the same place in its pixel, a click of live's at its
    // pixel (252: (1101, 492), 256: (1102, 493)).
    let end = glam::DVec3::new(0.008, 0.0, 0.01);
    let live_end = glam::DVec2::new(1107.66, 494.81);
    let pick = |cx: &mut TestAppContext, mm_per_px: f64, deg: f64| {
        let at = view.update(cx, |v, cx| {
            v.viewport.update(cx, |vp, cx| {
                let size = vp.size();
                vp.camera.rotation = noshape_render::Camera::look_rotation(glam::DVec3::new(-0.433013, 0.75, -0.5), glam::DVec3::new(-0.25, 0.433013, 0.866025));
                vp.camera.distance = mm_per_px * 1e-3 * size.y / (2.0 * (vp.camera.fov_y * 0.5).tan());
                vp.camera.target = centre;
                if mm_per_px == 0.2754 {
                    let v = vp.project(end).expect("on screen");
                    let want = v.floor() + live_end.fract() - v;
                    let step = |w: glam::DVec3| vp.project(end + w * 1e-4).expect("on screen") - v;
                    let (a, b) = (step(glam::DVec3::X), step(glam::DVec3::Z));
                    let det = a.x * b.y - a.y * b.x;
                    let (s, t) = ((want.x * b.y - want.y * b.x) / det, (a.x * want.y - a.y * want.x) / det);
                    vp.camera.target -= (glam::DVec3::X * s + glam::DVec3::Z * t) * 1e-4;
                }
                vp.request_frame(cx);
                let live_click = match deg {
                    252.0 => Some(glam::DVec2::new(1101.0, 492.0)),
                    256.0 => Some(glam::DVec2::new(1102.0, 493.0)),
                    _ => None,
                };
                let v = vp.project(end).expect("on screen");
                match live_click.filter(|_| mm_per_px == 0.2754) {
                    Some(c) => v + (c - live_end) + glam::DVec2::splat(0.5),
                    None => vp.project(on_arc(deg)).expect("on screen"),
                }
            })
        });
        draw(cx, window);
        pointer.move_to(cx, &view, at + glam::DVec2::new(30.0, 30.0));
        pointer.move_to(cx, &view, at);
        draw(cx, window);
        match cx.update(|cx| view.read(cx).hover.clone()) {
            Some(Reference::Implicit { inference: noshape_model::reference::Inference::Midpoint, .. }) => "midpoint",
            Some(Reference::Vertex(_)) => "vertex",
            Some(Reference::Edge(_)) => "edge",
            other => panic!("{mm_per_px} mm/px at {deg} deg: {other:?}"),
        }
    };
    let got: Vec<_> = [(0.2754, 225.0), (0.2754, 245.0), (0.2754, 252.0), (0.2754, 256.0), (0.2754, 269.0), (0.1545, 245.0), (0.0487, 245.0)]
        .into_iter()
        .map(|(k, deg)| pick(cx, k, deg))
        .collect();
    assert_eq!(got, ["midpoint", "midpoint", "midpoint", "vertex", "vertex", "midpoint", "edge"], "live ms558: mid, 20off, 252, 256, end, 245-zoom, 245-zoom30");
}

/// Live vertex-reach-1209 (block's top corner (40, 0, 10) and maker-plate's R8 arc end (8, 0, 10), live's iso camera at
/// fit, 0.2754 mm/px, and 6 notches in, 0.1947): a vertex hovers exactly while the pointer's pixel is -7 to +6 px from
/// its rounded place on both axes, a 14 px square (its corners 9.9 px off), jumped to from the background in 8
/// directions or moved in along its lit edges; on the plate's arc its lit midpoint holds 2 px into the square.
fn a_vertex_hovers_in_its_square(cx: &mut TestAppContext, start: &str, mm_per_px: f64) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let mut misses = Vec::new();
    let (vertex, edges) = match start {
        "block" => (glam::DVec3::new(0.04, 0.0, 0.01), [glam::DVec3::NEG_X, glam::DVec3::Y, glam::DVec3::NEG_Z]),
        _ => (glam::DVec3::new(0.008, 0.0, 0.01), [glam::DVec3::NEG_X, glam::DVec3::X, glam::DVec3::NEG_Z]),
    };
    let (window, view) = part_studio_from(cx, &format!("vertex-reach-{start}-{mm_per_px}"), Some(starts[start].clone()));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    let pointer = Pointer::new(cx, window, &view);
    let (v, ends, size) = view.update(cx, |v, cx| {
        v.viewport.update(cx, |vp, cx| {
            let size = vp.size();
            vp.camera.rotation = noshape_render::Camera::look_rotation(glam::DVec3::new(-0.433013, 0.75, -0.5), glam::DVec3::new(-0.25, 0.433013, 0.866025));
            vp.camera.distance = mm_per_px * 1e-3 * size.y / (2.0 * (vp.camera.fov_y * 0.5).tan());
            vp.camera.target = vertex;
            vp.request_frame(cx);
            let v = vp.project(vertex).expect("on screen");
            (v, edges.map(|e| (vp.project(vertex + e * 1e-3).expect("on screen") - v).normalize()), size)
        })
    });
    draw(cx, window);
    let r = v.round();
    let mut check = |cx: &mut TestAppContext, how: &str, p: DVec2| {
        let d = p.floor() - r;
        let inside = (-7.0..=6.0).contains(&d.x) && (-7.0..=6.0).contains(&d.y);
        // Along the lit arc into its end the arc's midpoint holds to there (live's "0:JIJ" rows).
        let arc_mid = start == "maker-plate" && mm_per_px == 0.2754 && how == "along an edge" && d.y == -2.0 && (d.x == -7.0 || d.x == -6.0);
        let lit = match cx.update(|cx| view.read(cx).hover.clone()) {
            Some(Reference::Vertex(_)) => "vertex",
            Some(Reference::Implicit { inference: noshape_model::reference::Inference::Midpoint, .. }) => "midpoint",
            _ => "other",
        };
        let ok = match (inside, arc_mid) {
            (_, true) => lit == "midpoint",
            (true, false) => lit == "vertex",
            (false, false) => lit != "vertex",
        };
        if !ok {
            misses.push(format!("{start} {mm_per_px} mm/px {how} at {d}: {lit}"));
        }
    };
    let dirs = [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)].map(|(x, y)| DVec2::new(x, y).normalize());
    for dir in dirs {
        let mut last = None;
        for k in 0..=10 {
            let p = (v + dir * (9.5 - 0.5 * f64::from(k))).floor() + DVec2::splat(0.5);
            if last.replace(p) == Some(p) {
                continue;
            }
            pointer.move_to(cx, &view, DVec2::new(20.0, size.y - 20.0));
            pointer.move_to(cx, &view, p);
            check(cx, "jumped", p);
        }
    }
    for u in ends {
        pointer.move_to(cx, &view, DVec2::new(20.0, size.y - 20.0));
        for k in 0..=24 {
            let p = (v + u * (12.0 - 0.5 * f64::from(k))).floor() + DVec2::splat(0.5);
            pointer.move_to(cx, &view, p);
            check(cx, "along an edge", p);
        }
    }
    assert!(misses.is_empty(), "live: a vertex lights only in its 14 px square: {misses:#?}");
}

#[gpui::test]
fn a_vertex_hovers_in_a_14_px_square_round_it(cx: &mut TestAppContext) {
    a_vertex_hovers_in_its_square(cx, "block", 0.2754);
}

#[gpui::test]
fn a_vertex_hovers_in_a_14_px_square_round_it_zoomed_in(cx: &mut TestAppContext) {
    a_vertex_hovers_in_its_square(cx, "block", 0.1947);
}

#[gpui::test]
fn a_vertex_hovers_in_a_14_px_square_round_it_at_an_arcs_end(cx: &mut TestAppContext) {
    a_vertex_hovers_in_its_square(cx, "maker-plate", 0.2754);
}

#[gpui::test]
fn a_vertex_hovers_in_a_14_px_square_round_it_at_an_arcs_end_zoomed_in(cx: &mut TestAppContext) {
    a_vertex_hovers_in_its_square(cx, "maker-plate", 0.1947);
}

/// Live wr212-presel (wrap-cylinder at fit): a click inside Sketch 2's square, in front of the cylinder's side, selects
/// the square's region (FACE), not one of its lines 2 mm away.
#[gpui::test]
fn a_click_inside_a_region_in_front_of_a_cylinder_selects_the_region(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "wrap-presel", Some(starts["wrap-cylinder"].clone()));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    let pointer = Pointer::new(cx, window, &view);
    let at = view.update(cx, |v, cx| {
        let (lo, hi) = v.fit_bounds().expect("something to fit");
        v.viewport.update(cx, |vp, cx| {
            let size = vp.size();
            noshape_scene::camera_ops::fit_camera_to_box(&mut vp.camera, lo, hi, size, 0.0);
            vp.request_frame(cx);
            vp.project(glam::DVec3::new(-0.003, -0.010, 0.015)).expect("on screen")
        })
    });
    draw(cx, window);
    pointer.move_to(cx, &view, at + glam::DVec2::new(30.0, 30.0));
    pointer.move_to(cx, &view, at);
    let hover = cx.update(|cx| view.read(cx).hover.clone());
    pointer.click(cx, &view, at);
    let got = cx.update(|cx| view.read(cx).selection.clone());
    let mm_per_px = cx.update(|cx| {
        let vp = view.read(cx).viewport.read(cx);
        vp.camera.world_per_pixel(vp.size().y) * 1e3
    });
    assert!(matches!(got.as_slice(), [Reference::SketchRegion { .. }]), "at {at:?} ({mm_per_px:.4} mm/px): hover {hover:?}, selected {got:?}");
}

/// Live msr400-sphere-revolve: a sphere revolved from a half-disc, right-clicked: the menu of a curved face (Hide Part 1
/// after Show dependencies…), no New sketch…, Offset plane…, Extrude… or View normal to.
#[gpui::test]
fn a_revolved_spheres_menu_has_no_plane_items(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let start = serde_json::json!({"units": "mm", "features": [
        {"type": "newSketch", "name": "Sketch 1", "plane": "Front", "shapes": [{"circle": [[30, 0], [38, 0]]}, {"line": [[30, -12], [30, 12]]}]},
        {"type": "revolve", "name": "Revolve 1", "params": {"entities": ["Sketch 1 region 0"], "axis": ["Sketch 1 edge through [30, 0, 11]"], "operationType": "NEW"}}]});
    let (window, view) = part_studio_from(cx, "sphere-menu", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    let p = glam::DVec3::new(0.034619, -0.004619, 0.004619);
    let at = view.update(cx, |v, cx| {
        let (lo, hi) = v.fit_bounds().expect("something to fit");
        v.viewport.update(cx, |vp, cx| {
            let size = vp.size();
            noshape_scene::camera_ops::fit_camera_to_box(&mut vp.camera, lo, hi, size, 0.0);
            vp.request_frame(cx);
            vp.project(p).expect("on screen")
        })
    });
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    pointer.move_to(cx, &view, at);
    let hover = cx.update(|cx| view.read(cx).hover.clone());
    pointer.right_click(cx, &view, at);
    let rows: Vec<String> = cx.update(|cx| view.read(cx).context_menu.as_ref().map(|(_, m, _)| m.read(cx).labels()).unwrap_or_default()).into_iter().filter(|l| l != "———").collect();
    let planar = ["New sketch…", "Offset plane…", "Extrude…", "View normal to"];
    assert!(rows.iter().any(|r| r == "Hide Part 1") && !rows.iter().any(|r| planar.contains(&r.as_str())), "hover {hover:?}: {rows:?}");
}

/// Live cp227-axis-twice: Circular pattern's axis edge clicked a second time, under the pattern's preview, leaves Axis of
/// pattern (empty, the dialog in error); the first click puts it in.
#[gpui::test]
fn an_axis_edge_clicked_again_under_the_preview_leaves_its_field(cx: &mut TestAppContext) {
    let (window, view, _top, _) = block_part(cx, "axis-twice");
    let (body, at) = cx.update(|cx| {
        let v = view.read(cx);
        let b = &v.display.bodies[0];
        let top = b.bounds.expect("bounds").1.z;
        let pl = b.mesh.edges.iter().find(|pl| pl.iter().all(|p| (f64::from(p[2]) - top).abs() < 1e-6)).expect("a top edge");
        let (a, c) = (pl[0], pl[pl.len() - 1]);
        let mid = glam::DVec3::new(f64::from(a[0] + c[0]), f64::from(a[1] + c[1]), f64::from(a[2] + c[2])) * 0.5;
        (Reference::Body(b.id.clone()), v.viewport.read(cx).project(mid).expect("on screen"))
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("circularPattern", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone()).expect("the dialog"));
    cx.update(|cx| dialog.update(cx, |d, cx| { d.add_pick(body.clone(), cx); }));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).ui.preview_before.is_some());
    cx.update(|cx| dialog.update(cx, |d, _| d.user_focus_query("axis")));
    let mut axis = Vec::new();
    for _ in 0..2 {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::Click { pick: None, position: at, modifiers: Modifiers::default() }, w, cx);
        }))
        .unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        draw(cx, window);
        axis.push(cx.update(|cx| dialog.read(cx).feature.params.query("axis").len()));
    }
    assert_eq!(axis, vec![1, 0], "Axis of pattern after the first and second click");
}

/// Live fe459-click-again s10: Fillet's edge, picked and rounded away by the preview, clicked again at the same place
/// leaves Entities to fillet (empty, the dialog in error).
#[gpui::test]
fn a_fillet_edge_clicked_again_under_its_preview_leaves_the_field(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_with(cx, "fillet-twice", |path| {
        noshape_ops::ui_parity::build_start(&mut noshape_ops::Ctx::new(), path, &starts["block-fillet"]).unwrap();
        crate::session::Session::open(path).unwrap()
    });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let at = cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(0.020, 0.030, 0.010)).expect("on screen"));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone()).expect("the dialog"));
    let pointer = Pointer::new(cx, window, &view);
    let mut picked = Vec::new();
    for _ in 0..2 {
        pointer.move_to(cx, &view, at);
        pointer.click(cx, &view, at);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        pointer.frames(cx, &view);
        picked.push(cx.update(|cx| dialog.read(cx).feature.params.query("entities").len()));
    }
    assert_eq!(picked, vec![1, 0], "Entities to fillet after the first and second click");
}

/// Live feat19-fillet-pick-flow s5-s17: Fillet's edge, then the top face, the edge again (out), then the face again
/// (out, though the preview's rounds left it where it was): Entities to fillet empties.
#[gpui::test]
fn a_fillet_face_clicked_again_under_its_preview_leaves_the_field(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_with(cx, "fillet-face-twice", |path| {
        noshape_ops::ui_parity::build_start(&mut noshape_ops::Ctx::new(), path, &starts["block"]).unwrap();
        crate::session::Session::open(path).unwrap()
    });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let on = |cx: &mut TestAppContext, p: glam::DVec3| cx.update(|cx| view.read(cx).viewport.read(cx).project(p).expect("on screen"));
    // At the take's scale (0.275 mm/px): the face's middle ~7.2 px from the 12 mm rounds' edges, inside an edge's reach.
    let mid = on(cx, glam::DVec3::new(0.020, 0.015, 0.010));
    let near = mid.distance(on(cx, glam::DVec3::new(0.020, 0.012, 0.010)));
    cx.update(|cx| view.read(cx).viewport.clone().update(cx, |vp, cx| {
        let size = vp.size();
        vp.camera.zoom_at(near / 7.2, mid, size);
        cx.notify();
    }));
    cx.update(|cx| view.update(cx, |_, cx| cx.notify()));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let (edge, face) = (on(cx, glam::DVec3::new(0.010, 0.0, 0.010)), on(cx, glam::DVec3::new(0.020, 0.015, 0.010)));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone()).expect("the dialog"));
    // The take's remembered radius, more than the block is tall.
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("radius", w, cx))).unwrap();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_input("12 mm");
    keys(cx, window, &["enter"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let pointer = Pointer::new(cx, window, &view);
    let mut picked = Vec::new();
    for at in [edge, face, edge, face] {
        pointer.move_to(cx, &view, at);
        pointer.click(cx, &view, at);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        pointer.frames(cx, &view);
        picked.push(cx.update(|cx| dialog.read(cx).feature.params.query("entities").len()));
    }
    assert_eq!(picked, vec![1, 2, 1, 0], "Entities to fillet after the edge, the face, the edge, the face");
}

/// Live2 hm1218-parx (t1 = t2): with the pointer resting, `n`'s view animation brought Sketch 1's lines under it and they
/// lit one after another (~230 ms each) while the view still moved. A pan step sliding the part under the resting pointer
/// lights it (an edge or a face of it) before the step ends.
#[gpui::test]
fn a_view_animation_lights_what_passes_under_the_resting_pointer(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, _, _) = block_part(cx, "anim-hover");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let pointer = Pointer::new(cx, window, &view);
    // The part small in the view, its middle on screen; the pointer 150 px right of it, where the step right brings it.
    let mid = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        let (lo, hi) = b.bounds.unwrap();
        let (centre, size) = ((lo + hi) * 0.5, (hi - lo).length());
        v.viewport.clone().update(cx, |vp, cx| {
            let s = vp.size();
            vp.camera.fit_sphere(centre, size * 3.0, s.x / s.y);
            vp.request_frame(cx);
            vp.project(centre).unwrap()
        })
    });
    draw(cx, window);
    let at = mid + DVec2::new(150.0, 0.0);
    pointer.move_to(cx, &view, at);
    let before = cx.update(|cx| view.read(cx).hover.clone());
    assert!(!matches!(before, Some(Reference::Face(_) | Reference::Edge(_))), "off the part before the step: {before:?}");
    // The animation on a test clock, 10 ms a step once a hover's pick has come back: however slow the GPU, it can't end
    // before the picks do (Windows CI 12-23).
    let clock = std::rc::Rc::new(std::cell::Cell::new(cx.update(|cx| pointer.vp.read(cx).now())));
    let c = clock.clone();
    cx.update(|cx| pointer.vp.update(cx, |vp, _| vp.set_clock(move || c.get())));
    cx.update(|cx| pointer.vp.update(cx, |vp, cx| vp.pan_step(1.0, 0.0, cx)));
    let mut lit_moving = None;
    loop {
        let answers = cx.update(|cx| pointer.vp.read(cx).hover_answers());
        clock.set(clock.get() + std::time::Duration::from_millis(10));
        let t = std::time::Instant::now();
        while cx.update(|cx| pointer.vp.read(cx).animating() && pointer.vp.read(cx).hover_answers() == answers) && waiting(t) {
            pointer.frame(cx, &view);
        }
        let (moving, lit) = cx.update(|cx| (pointer.vp.read(cx).animating(), view.read(cx).hover.clone()));
        if moving && matches!(lit, Some(Reference::Face(_) | Reference::Edge(_))) {
            lit_moving = lit;
            break;
        }
        if !moving {
            break;
        }
    }
    assert!(lit_moving.is_some(), "the part lit under the resting pointer while the view moved");
}

/// Live shortcuts-ps-1118: after a view key (Shift+1 Front) whatever comes under the resting pointer lights once the
/// view has moved; the pointer doesn't need to move.
#[gpui::test]
fn a_view_key_lights_what_comes_under_the_resting_pointer(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, _, _) = block_part(cx, "view-key-hover");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let pointer = Pointer::new(cx, window, &view);
    // The part's middle on screen, in the iso view and (fit again) in Front.
    let mid = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        let (lo, hi) = b.bounds.unwrap();
        v.viewport.read(cx).project((lo + hi) * 0.5).unwrap()
    });
    pointer.move_to(cx, &view, mid);
    assert!(cx.update(|cx| view.read(cx).hover.is_some()), "the part lights under the pointer before the key");
    // A key (GPUI drops the hover at any key by default), then the view change it asks for.
    keys(cx, window, &["shift"]);
    cx.update(|cx| view.update(cx, |v, cx| v.view(noshape_render::StandardView::Front, cx)));
    // The view moves (its animation), then what is under the pointer is picked again.
    let t = std::time::Instant::now();
    let mut lit_after = None;
    while waiting(t) {
        pointer.frames(cx, &view);
        let (moving, settled, lit) = cx.update(|cx| (pointer.vp.read(cx).animating(), pointer.vp.read(cx).hover_settled(), view.read(cx).hover.clone()));
        if !moving && settled && lit.is_some() {
            lit_after = lit;
            break;
        }
    }
    assert!(lit_after.is_some(), "nothing lit under the resting pointer after the view key");
}

/// Live workflows 16 and 17 (qa FEEL-HOVER-AFTER-MODAL): a modal closed over the graphics leaves nothing lit under the
/// still pointer; the first move lights what is under it.
#[gpui::test]
fn a_modal_closed_over_the_graphics_lights_nothing_until_the_pointer_moves(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, _, _) = block_part(cx, "hover-after-modal");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let pointer = Pointer::new(cx, window, &view);
    let mid = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        let (lo, hi) = b.bounds.unwrap();
        v.viewport.read(cx).project((lo + hi) * 0.5).unwrap()
    });
    pointer.move_to(cx, &view, mid);
    assert!(cx.update(|cx| view.read(cx).hover.is_some()), "the part lights under the pointer before the modal");
    let run: crate::part_studio::export::RunExport = std::rc::Rc::new(|_, _, _, _| {});
    cx.update_window(window, |_, w, cx| crate::part_studio::export::open_export_modal("Part Studio 1".into(), false, run, w, cx)).unwrap();
    pointer.frames(cx, &view);
    assert!(cx.update(|cx| view.read(cx).hover.is_none()), "the modal covers the graphics");
    keys(cx, window, &["escape"]);
    let shown = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| gpui_kit::component::WindowExt::has_active_dialog(w, cx)).unwrap();
    assert!(!shown(cx), "Esc closes Export");
    for _ in 0..20 {
        pointer.frames(cx, &view);
    }
    assert!(cx.update(|cx| view.read(cx).hover.is_none()), "nothing lit under the still pointer after the modal closed");
    pointer.move_to(cx, &view, mid + DVec2::new(1.0, 0.0));
    assert!(cx.update(|cx| view.read(cx).hover.is_some()), "the first move lights the part");
}

/// Qa REST-POINTER-AFTER-LOAD: the pointer comes to rest on the view while the loading veil covers it (a big document's
/// first open, 40 s); once the model stands, what is under the pointer lights without a move.
#[gpui::test]
fn the_pointer_resting_under_the_loading_veil_lights_the_part_once_it_goes(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, _, _) = block_part(cx, "hover-after-loading");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let pointer = Pointer::new(cx, window, &view);
    let mid = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        let (lo, hi) = b.bounds.unwrap();
        v.viewport.read(cx).project((lo + hi) * 0.5).unwrap()
    });
    let list = pointer.window_point(cx, DVec2::new(-60.0, mid.y));
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(list, None, Modifiers::default());
    let loaded = |cx: &mut TestAppContext, loaded: bool| {
        view.update(cx, |v, cx| {
            v.ui.loaded = loaded;
            v.ui.opened_at = std::time::Instant::now() - std::time::Duration::from_secs(1);
            cx.notify();
        });
        pointer.frames(cx, &view);
    };
    loaded(cx, false);
    assert!(cx.update(|cx| view.read(cx).loading_message().is_some()), "the veil is over the view");
    let over = pointer.window_point(cx, mid);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(over, None, Modifiers::default());
    pointer.frames(cx, &view);
    assert!(cx.update(|cx| view.read(cx).hover.is_none()), "nothing lights under the veil");
    loaded(cx, true);
    pointer.settle(cx, &view);
    assert!(cx.update(|cx| view.read(cx).hover.is_some()), "the part lights under the resting pointer once the veil went");
}

/// Live workflow 29 step 7 (qa FEEL-PLANE-LIT-AFTER-MENU): the pointer went from the feature list onto a cover over the
/// graphics (Top row's menu) without crossing them; the cover closed by a click or key leaves nothing lit under it.
#[gpui::test]
fn a_cover_reached_from_the_list_lights_nothing_after_it_closes(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, _, _) = block_part(cx, "hover-after-list-cover");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let pointer = Pointer::new(cx, window, &view);
    let mid = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        let (lo, hi) = b.bounds.unwrap();
        v.viewport.read(cx).project((lo + hi) * 0.5).unwrap()
    });
    pointer.move_to(cx, &view, mid);
    assert!(cx.update(|cx| view.read(cx).hover.is_some()), "the part lights under the pointer");
    let list = pointer.window_point(cx, DVec2::new(-60.0, mid.y));
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(list, None, Modifiers::default());
    pointer.frames(cx, &view);
    assert!(cx.update(|cx| view.read(cx).hover.is_none()), "nothing lit with the pointer over the list");
    let run: crate::part_studio::export::RunExport = std::rc::Rc::new(|_, _, _, _| {});
    cx.update_window(window, |_, w, cx| crate::part_studio::export::open_export_modal("Part Studio 1".into(), false, run, w, cx)).unwrap();
    pointer.frames(cx, &view);
    let over = pointer.window_point(cx, mid);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(over, None, Modifiers::default());
    pointer.frames(cx, &view);
    keys(cx, window, &["escape"]);
    for _ in 0..20 {
        pointer.frames(cx, &view);
    }
    assert!(cx.update(|cx| view.read(cx).hover.is_none()), "nothing lit under the still pointer after the cover closed");
    pointer.move_to(cx, &view, mid + DVec2::new(1.0, 0.0));
    assert!(cx.update(|cx| view.read(cx).hover.is_some()), "the first move lights the part");
}

/// A drag's moves handled late are timed by when they were made: 16 px out half a second after the press is no long press
/// though the UI thread handled the first move at 700 ms, and one still at rest then is (live2 hm1225-holdstart s124, s138).
#[gpui::test]
fn a_slow_frame_makes_no_long_press_of_a_drag(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, _top, _) = block_part(cx, "late-moves");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let pointer = Pointer::new(cx, window, &view);
    let ms = std::time::Duration::from_millis;
    let late = std::rc::Rc::new(std::cell::Cell::new(ms(0)));
    let l = late.clone();
    cx.update(|cx| pointer.vp.update(cx, |vp, _| vp.set_clock(move || std::time::Instant::now() + l.get())));
    for (lead, long) in [(400, false), (650, true)] {
        let from = DVec2::new(40.0, 60.0);
        pointer.move_to(cx, &view, from);
        let at = |cx: &mut TestAppContext, k: u32| pointer.window_point(cx, from + DVec2::new(0.0, 3.5 * f64::from(k)));
        let points: Vec<_> = (0..=16).map(|k| at(cx, k)).collect();
        let (button, modifiers) = (gpui_kit::MouseButton::Left, Modifiers::default());
        cx.update_window(window, |_, w, cx| {
            gpui_kit::note_mouse_button_time(button, true, 1_000);
            w.dispatch_event(gpui_kit::PlatformInput::MouseDown(gpui_kit::MouseDownEvent { button, position: points[0], modifiers, click_count: 1, first_mouse: false }), cx);
            late.set(late.get() + ms(700));
            for k in 1..=16_u32 {
                gpui_kit::note_mouse_move_time(1_000 + lead + 19 * k);
                w.dispatch_event(gpui_kit::PlatformInput::MouseMove(gpui_kit::MouseMoveEvent { position: points[k as usize], pressed_button: Some(button), modifiers }), cx);
            }
            assert_eq!(pointer.vp.read(cx).long_press_at().is_some(), long, "the first move {lead} ms after the press");
            gpui_kit::note_mouse_button_time(button, false, 2_050);
            w.dispatch_event(gpui_kit::PlatformInput::MouseUp(gpui_kit::MouseUpEvent { button, position: points[16], modifiers, click_count: 1 }), cx);
        })
        .unwrap();
        cx.run_until_parked();
    }
}

/// LATE-RELEASE-LONG-PRESS: a quick click (press and release 100 ms apart by the OS's event times) whose release a busy
/// UI thread handles 2 s after its press still selects the face; held 2 s by the OS's times it selects nothing (live
/// longpress-1122: ≥533 ms).
#[gpui::test]
fn a_quick_click_handled_late_still_selects(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, _top, _) = block_part(cx, "late-release");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let face_at = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        let vp = v.viewport.read(cx);
        let top_z = b.mesh.positions.iter().map(|q| q[2]).fold(f32::MIN, f32::max);
        let tops: Vec<DVec2> = b.mesh.positions.iter().filter(|q| (q[2] - top_z).abs() < 1e-7).filter_map(|q| vp.project(glam::DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64))).collect();
        tops.iter().sum::<DVec2>() / tops.len() as f64
    });
    let pointer = Pointer::new(cx, window, &view);
    let clock = std::rc::Rc::new(std::cell::Cell::new(cx.update(|cx| pointer.vp.read(cx).now())));
    let c = clock.clone();
    cx.update(|cx| pointer.vp.update(cx, |vp, _| vp.set_clock(move || c.get())));
    let click = |cx: &mut TestAppContext, os_held_ms: u32| {
        view.update(cx, |v, cx| {
            v.selection.clear();
            cx.notify();
        });
        pointer.move_to(cx, &view, face_at);
        let (position, button, modifiers) = (pointer.window_point(cx, face_at), gpui_kit::MouseButton::Left, Modifiers::default());
        cx.update_window(window, |_, w, cx| {
            gpui_kit::note_mouse_button_time(button, true, 1_000);
            w.dispatch_event(gpui_kit::PlatformInput::MouseDown(gpui_kit::MouseDownEvent { button, position, modifiers, click_count: 1, first_mouse: false }), cx);
            clock.set(clock.get() + std::time::Duration::from_secs(2));
            gpui_kit::note_mouse_button_time(button, false, 1_000 + os_held_ms);
            w.dispatch_event(gpui_kit::PlatformInput::MouseUp(gpui_kit::MouseUpEvent { button, position, modifiers, click_count: 1 }), cx);
        })
        .unwrap();
        cx.run_until_parked();
        pointer.settle(cx, &view);
        cx.update(|cx| view.read(cx).selection.len())
    };
    assert_eq!(click(cx, 100), 1, "a 100 ms click handled 2 s late selects the face");
    assert_eq!(click(cx, 2_000), 0, "held 2 s by the OS's times: nothing selected");
}

/// Live2 submenu-diag-1119 (qa face-rclick-select-fillet-faces): a click beside an open context menu only closes it:
/// the plane under it isn't selected (live: selection 0); the next click there selects the plane. A Ctrl+click there
/// first moves the menu there.
#[gpui::test]
fn a_click_beside_an_open_context_menu_only_closes_it(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, _top, _) = block_part(cx, "menu-click-closes");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let face_at = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        let vp = v.viewport.read(cx);
        let top_z = b.mesh.positions.iter().map(|q| q[2]).fold(f32::MIN, f32::max);
        let tops: Vec<DVec2> = b.mesh.positions.iter().filter(|q| (q[2] - top_z).abs() < 1e-7).filter_map(|q| vp.project(glam::DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64))).collect();
        tops.iter().sum::<DVec2>() / tops.len() as f64
    });
    let pointer = Pointer::new(cx, window, &view);
    let lit = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).hover.clone());
    let plane_spot = [DVec2::new(face_at.x - 220.0, face_at.y + 120.0), DVec2::new(face_at.x + 220.0, face_at.y + 120.0), DVec2::new(face_at.x, face_at.y + 200.0)]
        .into_iter()
        .find(|s| {
            pointer.move_to(cx, &view, *s);
            matches!(lit(cx), Some(Reference::Plane(_)))
        })
        .expect("a plane beside the part");
    pointer.move_to(cx, &view, face_at);
    let at = pointer.window_point(cx, face_at);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_mouse_down(at, gpui_kit::MouseButton::Right, Modifiers::default());
    vcx.simulate_mouse_up(at, gpui_kit::MouseButton::Right, Modifiers::default());
    pointer.settle(cx, &view);
    let opened = cx.update(|cx| view.read(cx).context_menu.as_ref().map(|m| m.0));
    // Live sv382-ctrl-toggle s15: on the model a Ctrl+click beside it only closes it, selecting nothing (in a sketch it
    // opens the menu there: sketch-used-ctrl-multiselect s81-s84).
    let at_plane = pointer.window_point(cx, plane_spot);
    let ctrl = Modifiers { control: true, ..Default::default() };
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_mouse_down(at_plane, gpui_kit::MouseButton::Left, ctrl);
    vcx.simulate_mouse_up(at_plane, gpui_kit::MouseButton::Left, ctrl);
    pointer.settle(cx, &view);
    let (moved, selected) = cx.update(|cx| (view.read(cx).context_menu.as_ref().map(|m| m.0), view.read(cx).selection.clone()));
    assert!(opened.is_some() && moved.is_none() && selected.is_empty(), "a Ctrl+click beside the face's menu ({opened:?}): menu at {moved:?}, selection {selected:?}");
    cx.update(|cx| view.update(cx, |v, cx| v.close_context_menu(cx)));
    pointer.move_to(cx, &view, face_at);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_mouse_down(at, gpui_kit::MouseButton::Right, Modifiers::default());
    vcx.simulate_mouse_up(at, gpui_kit::MouseButton::Right, Modifiers::default());
    pointer.settle(cx, &view);
    let opened = cx.update(|cx| view.read(cx).context_menu.is_some());
    pointer.click(cx, &view, plane_spot);
    let after = cx.update(|cx| (view.read(cx).context_menu.is_some(), view.read(cx).selection.clone()));
    pointer.click(cx, &view, plane_spot);
    let second = cx.update(|cx| view.read(cx).selection.clone());
    assert!(opened && after == (false, Vec::new()), "the face's menu opened ({opened}); after a click beside it (open, selected): {after:?}");
    assert!(matches!(second.as_slice(), [Reference::Plane(_)]), "the next click selects the plane: {second:?}");
}

/// qa HOVER-LEAVES-WINDOW (11-18): a face lit as the pointer leaves the window goes dark, also when its pick was still
/// on its way, and nothing lights again while the pointer is out.
#[gpui::test]
fn a_lit_face_goes_dark_when_the_pointer_leaves_the_window(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, top, _) = block_part(cx, "hover-leaves-window");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let centre = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        let i = b.face_refs.iter().position(|r| *r == top).expect("the top face");
        let (first, count) = b.mesh.face_ranges[i];
        let idx = &b.mesh.indices[first as usize..(first + count) as usize];
        let c = idx.iter().map(|&k| { let q = b.mesh.positions[k as usize]; glam::DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64) }).sum::<glam::DVec3>() / idx.len() as f64;
        v.viewport.read(cx).project(c).expect("the top face on screen")
    });
    let pointer = Pointer::new(cx, window, &view);
    let lit = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).hover.clone());
    let leave = |cx: &mut TestAppContext| {
        let y = pointer.window_point(cx, centre).y;
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseExitEvent { position: gpui_kit::point(px(-2.), y), pressed_button: None, modifiers: Modifiers::default() });
        // 400 ms of frames: a pick still on its way comes back meanwhile.
        for _ in 0..4 {
            pointer.frames(cx, &view);
        }
    };
    pointer.move_to(cx, &view, centre);
    assert_eq!(lit(cx), Some(top.clone()), "the top face lit under the pointer");
    leave(cx);
    assert_eq!(lit(cx), None, "the pointer out of the window: nothing lit");
    // Onto the face and straight out: its pick still on its way as the pointer leaves.
    pointer.move_to(cx, &view, centre);
    let win = pointer.window_point(cx, centre + DVec2::new(12.0, 0.0));
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(win, None, Modifiers::default());
    leave(cx);
    assert_eq!(lit(cx), None, "out of the window with a pick on its way: nothing lit");
}

/// Live drift-1120: a fast move off a lit face clears it on that move (redrawn 5–7 ms after it), not after the pause
/// the next pick waits for.
#[gpui::test]
fn a_fast_move_off_a_lit_face_clears_it_on_that_move(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, top, _) = block_part(cx, "hover-fast-off");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let centre = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        let i = b.face_refs.iter().position(|r| *r == top).expect("the top face");
        let (first, count) = b.mesh.face_ranges[i];
        let idx = &b.mesh.indices[first as usize..(first + count) as usize];
        let c = idx.iter().map(|&k| { let q = b.mesh.positions[k as usize]; glam::DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64) }).sum::<glam::DVec3>() / idx.len() as f64;
        v.viewport.read(cx).project(c).expect("the top face on screen")
    });
    let pointer = Pointer::new(cx, window, &view);
    pointer.move_to(cx, &view, centre);
    assert_eq!(cx.update(|cx| view.read(cx).hover.clone()), Some(top.clone()), "the top face lit under the pointer");
    // A 1 px move on the face, then at once 200 px up off the part: one fast move.
    let move_to = |cx: &mut TestAppContext, at: DVec2| {
        let win = pointer.window_point(cx, at);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(win, None, Modifiers::default());
    };
    move_to(cx, centre + DVec2::new(1.0, 0.0));
    move_to(cx, DVec2::new(centre.x, (centre.y - 200.0).max(4.0)));
    let after = cx.update(|cx| (view.read(cx).hover.clone(), view.read(cx).viewport.read(cx).hover_settled()));
    assert_eq!(after.0, None, "the face dark on the move off, before any pause or frame (settled: {})", after.1);
}

/// A fast move's hover waits 5 × the average pick (live's `averagePickDuration`): the pick's own time, not a pick's
/// wait behind a frame the render thread draws first (a heavy model's software frame held the wait at its 250 ms cap).
#[gpui::test]
fn a_pick_held_up_behind_a_frame_leaves_the_hover_wait(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, _, _) = block_part(cx, "hover-wait-own-pick");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let pointer = Pointer::new(cx, window, &view);
    let size = cx.update(|cx| view.read(cx).viewport.read(cx).size());
    let at = DVec2::new(size.x * 0.2, size.y * 0.2);
    pointer.move_to(cx, &view, at);
    let avg = |cx: &mut TestAppContext| cx.update(|cx| pointer.vp.read(cx).average_pick_ms());
    // Frames and picks delivered as they finish, none asked: the next frame is drawn at once, a pick asked alone.
    let drain = |cx: &mut TestAppContext| {
        let t = std::time::Instant::now();
        while cx.update(|cx| pointer.vp.read(cx).frame_in_flight() || pointer.vp.read(cx).pick_pending()) && waiting(t) {
            cx.update(|cx| view.read(cx).gpu.deliver_frames());
            draw(cx, window);
        }
    };
    drain(cx);
    // A slow move away (past the pixels picked round the pointer): its pick, asked with no frame in flight, is timed.
    cx.executor().advance_clock(std::time::Duration::from_secs(5));
    let win = pointer.window_point(cx, DVec2::new(size.x * 0.6, size.y * 0.6));
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(win, None, Modifiers::default());
    drain(cx);
    assert!(avg(cx) >= 0.0, "a pick asked alone timed");
    cx.executor().advance_clock(std::time::Duration::from_secs(5));
    let win = pointer.window_point(cx, at);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(win, None, Modifiers::default());
    drain(cx);
    let before = avg(cx);
    // A frame on its way (the camera turned; headless frames wait for `deliver_frames`), then a slow 3 px move (5 s after
    // the last) whose pick waits for that frame 10 s.
    cx.executor().advance_clock(std::time::Duration::from_secs(5));
    cx.update(|cx| {
        pointer.vp.update(cx, |v, cx| {
            v.camera.orbit(DVec2::new(20.0, 0.0), size.y);
            v.request_frame(cx);
        })
    });
    draw(cx, window);
    assert!(cx.update(|cx| pointer.vp.read(cx).frame_in_flight()), "the turned view's frame on its way");
    let win = pointer.window_point(cx, at + DVec2::new(3.0, 0.0));
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(win, None, Modifiers::default());
    assert!(cx.update(|cx| pointer.vp.read(cx).pick_pending()), "the move's pick asked behind the frame");
    cx.executor().advance_clock(std::time::Duration::from_secs(10));
    pointer.frames(cx, &view);
    let t = std::time::Instant::now();
    while cx.update(|cx| pointer.vp.read(cx).pick_pending()) && waiting(t) {
        pointer.frames(cx, &view);
    }
    // One 10 s pick in the average would put it past 2 s (0.8 old + 0.2 new).
    assert!(avg(cx) < before + 1000.0, "the 10 s behind the frame isn't the pick's: average {before} -> {} ms", avg(cx));
}

/// A hover after the window rested (no frame drawn for seconds) sends its frame to the render thread when its pick
/// comes back, not through a redraw of the whole window first (on a software adapter that redraw took the CPU the
/// frame needed: 100-180 ms of each heavy-document hover, trace diag1 11-20).
#[gpui::test]
fn a_hover_after_a_rest_submits_its_frame_without_a_window_redraw(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, _, _) = block_part(cx, "hover-after-rest");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let pointer = Pointer::new(cx, window, &view);
    let size = cx.update(|cx| view.read(cx).viewport.read(cx).size());
    let part = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        let c = b.mesh.positions.iter().fold(glam::DVec3::ZERO, |c, p| c + glam::DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64)) / b.mesh.positions.len() as f64;
        v.viewport.read(cx).project(c).unwrap()
    });
    pointer.move_to(cx, &view, DVec2::new(size.x * 0.05, size.y * 0.95));
    let busy = |cx: &mut TestAppContext| cx.update(|cx| pointer.vp.read(cx).frame_in_flight() || pointer.vp.read(cx).pick_pending());
    let t = std::time::Instant::now();
    while busy(cx) && waiting(t) {
        cx.update(|cx| view.read(cx).gpu.deliver_frames());
        draw(cx, window);
    }
    let lit_before = cx.update(|cx| view.read(cx).hover.clone());
    // Twenty seconds with no window frame, on the viewport's clock and the executor's (a slow move, under 0.15 px/ms:
    // picked at once).
    let clock = std::rc::Rc::new(std::cell::Cell::new(cx.update(|cx| pointer.vp.read(cx).now()) + std::time::Duration::from_secs(20)));
    let c = clock.clone();
    cx.update(|cx| pointer.vp.update(cx, |vp, _| vp.set_clock(move || c.get())));
    cx.executor().advance_clock(std::time::Duration::from_secs(20));
    let laid_out = cx.update(|cx| pointer.vp.read(cx).layout_count());
    let win = pointer.window_point(cx, part);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(win, None, Modifiers::default());
    // Picks answered with no window drawn meanwhile; frames stay held (one presented would redraw the window, a slow
    // runner's earlier frame finishing then).
    let t = std::time::Instant::now();
    while cx.update(|cx| pointer.vp.read(cx).pick_pending()) && waiting(t) {
        cx.update(|cx| view.read(cx).gpu.deliver_picks());
        cx.run_until_parked();
    }
    let lit = cx.update(|cx| view.read(cx).hover.clone());
    assert!(lit.is_some() && lit != lit_before, "the part lit under the pointer: {lit_before:?} -> {lit:?}");
    assert!(cx.update(|cx| pointer.vp.read(cx).frame_in_flight()), "the lit part's frame on its way");
    assert_eq!(cx.update(|cx| pointer.vp.read(cx).layout_count()), laid_out, "no window redraw before the frame");
}

/// Live 3d.json (interaction-feel "Click", "Ctrl+click") and sel-gestures-1122: in 3D with no tool a click adds what is
/// lit, a click on a selected face removes it, a click on empty space clears, Shift+click there keeps the selection,
/// Ctrl+click opens the menu of what is under the pointer without selecting it, Shift+click on a face toggles it,
/// Escape keeps the selection and Space clears it, a press held 0.5 s or more selects nothing (longpress-1122); through
/// the real pointer.
#[gpui::test]
fn clicks_in_3d_add_remove_clear_and_ctrl_opens_the_menu(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, top, _) = block_part(cx, "click-mods-3d");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let centres: Vec<(Reference, DVec2)> = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        let vp = v.viewport.read(cx);
        b.face_refs
            .iter()
            .zip(&b.mesh.face_ranges)
            .filter_map(|(r, &(first, count))| {
                let idx = &b.mesh.indices[first as usize..(first + count) as usize];
                let c = idx.iter().map(|&k| { let q = b.mesh.positions[k as usize]; glam::DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64) }).sum::<glam::DVec3>() / idx.len() as f64;
                Some((r.clone(), vp.project(c)?))
            })
            .collect()
    });
    let pointer = Pointer::new(cx, window, &view);
    let lit_at = |cx: &mut TestAppContext, at: DVec2| {
        pointer.move_to(cx, &view, at);
        cx.update(|cx| view.read(cx).hover.clone())
    };
    let on_top = centres.iter().find(|(r, _)| *r == top).expect("the top face on screen").1;
    let (side, on_side) = centres.iter().filter(|(r, _)| *r != top).find(|(r, at)| lit_at(cx, *at).as_ref() == Some(r)).cloned().expect("a side face lit at its centre");
    let empty = DVec2::new(15.0, 15.0);
    assert_eq!(lit_at(cx, empty), None, "nothing lights at the viewport's corner");
    let clock = std::rc::Rc::new(std::cell::Cell::new(cx.update(|cx| pointer.vp.read(cx).now())));
    let c = clock.clone();
    cx.update(|cx| pointer.vp.update(cx, |vp, _| vp.set_clock(move || c.get())));
    let press = |cx: &mut TestAppContext, at: DVec2, modifiers: Modifiers| {
        // Each a click of its own, as live's (never a double-click's second).
        clock.set(clock.get() + std::time::Duration::from_secs(1));
        pointer.move_to(cx, &view, at);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(pointer.window_point(cx, at), modifiers);
        // A click the pick cache doesn't cover waits for the GPU's pick.
        pointer.settle(cx, &view);
        cx.update(|cx| view.read(cx).selection.clone())
    };
    let shift = Modifiers { shift: true, ..Default::default() };
    let ctrl = Modifiers { control: true, ..Default::default() };
    let mut wrong = Vec::new();
    let mut row = |what: &str, got: Vec<Reference>, want: &[&Reference]| {
        if got.len() != want.len() || !want.iter().all(|w| got.contains(w)) {
            wrong.push(format!("{what}: {got:?}, want {want:?}"));
        }
    };
    row("click the top", press(cx, on_top, Modifiers::default()), &[&top]);
    row("then click a side", press(cx, on_side, Modifiers::default()), &[&top, &side]);
    row("click the top again", press(cx, on_top, Modifiers::default()), &[&side]);
    row("click empty space", press(cx, empty, Modifiers::default()), &[]);
    row("click the top", press(cx, on_top, Modifiers::default()), &[&top]);
    row("Shift+click empty space", press(cx, empty, shift), &[&top]);
    row("Ctrl+click the side", press(cx, on_side, ctrl), &[&top]);
    assert!(cx.update(|cx| view.read(cx).context_menu.is_some()), "Ctrl+click opened the context menu");
    // Live sel-gestures-1122: Escape closes the menu and keeps the selection, also with two; Shift+click toggles; Space
    // clears.
    keys(cx, window, &["escape"]);
    pointer.settle(cx, &view);
    let selected = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).selection.clone());
    row("Escape over the menu", selected(cx), &[&top]);
    row("click the side", press(cx, on_side, Modifiers::default()), &[&top, &side]);
    keys(cx, window, &["escape"]);
    row("Escape with two selected", selected(cx), &[&top, &side]);
    row("Shift+click the top", press(cx, on_top, shift), &[&side]);
    row("Shift+click the top again", press(cx, on_top, shift), &[&top, &side]);
    keys(cx, window, &["space"]);
    row("Space", selected(cx), &[]);
    // Live longpress-1122: a release selects only when held under ~0.5 s (≤504 ms selects, ≥533 ms doesn't).
    let hold = |cx: &mut TestAppContext, at: DVec2, ms: u64| {
        pointer.move_to(cx, &view, at);
        let win = pointer.window_point(cx, at);
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        vcx.simulate_mouse_down(win, gpui_kit::MouseButton::Left, Modifiers::default());
        clock.set(clock.get() + std::time::Duration::from_millis(ms));
        vcx.simulate_mouse_up(win, gpui_kit::MouseButton::Left, Modifiers::default());
        pointer.settle(cx, &view);
        cx.update(|cx| view.read(cx).selection.clone())
    };
    row("hold the top 460 ms", hold(cx, on_top, 460), &[&top]);
    row("hold the side 600 ms", hold(cx, on_side, 600), &[&top]);
    row("hold the top 3 s", hold(cx, on_top, 3000), &[&top]);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// live depth batch 1 extrude-remove-through-all-boss-ok step 1: at the scenario's 0.275 mm a px a click on the middle of
/// a Ø8 boss's top (7.26 px from its rim) picks that face (live: Area 50.265 mm²), not its rim; 6 px in from the rim
/// the rim lights (mc-reach-1122 R4).
#[gpui::test]
fn a_click_on_a_boss_tops_middle_picks_the_face(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "boss-top-pick", Some(starts["boss-block"].clone()));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid) && !view.read(cx).ui_busy());
    cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, cx| {
        let h = vp.size().y;
        vp.camera.distance = 0.275365e-3 * h * 0.5 / (vp.camera.fov_y * 0.5).tan();
        vp.request_frame(cx);
    });
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    // The top's middle and its rim's point nearest the viewer (the ellipse's short axis).
    let (middle, front) = cx.update(|cx| {
        let vp = view.read(cx).viewport.read(cx);
        (vp.project(glam::DVec3::new(0.010, 0.0, 0.020)).unwrap(), vp.project(glam::DVec3::new(0.012, -0.002 * 3f64.sqrt(), 0.020)).unwrap())
    });
    pointer.move_to(cx, &view, front + (middle - front).normalize() * 6.0);
    assert!(cx.update(|cx| matches!(view.read(cx).hover, Some(Reference::Edge(_)))), "6 px in from the rim, the rim lights");
    pointer.move_to(cx, &view, middle);
    pointer.click(cx, &view, middle);
    let selection = cx.update(|cx| view.read(cx).selection.clone());
    assert!(matches!(selection.as_slice(), [Reference::Face(_)]), "the boss's top face, got {selection:?}");
}

/// qa FACE-MENU-LAST-FEATURE, live2 hm1218-edit s157 and hm1218-thinreach (iso at 0.290 mm a px): the block 50 × 30 × 15
/// with a Ø12 hole, its top rim chamfered 1 mm. Over the top face, 7.42 px from the chamfer's outer rim along the
/// diagonal, live lights the rim and its right-click menu is the rim's (Edit Chamfer 1…, Fillet…, Chamfer…): an edge
/// reaches over its face to its line's 0.43 px past the 11 × 11 px pick square. A pixel further left (0.91 px past it)
/// the top face lights.
#[gpui::test]
fn an_edge_reaches_over_its_face_to_the_pick_squares_corner(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let start = serde_json::json!({"units": "mm", "features": [
        {"type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{"corner_rectangle": [[0, 0], [50, 30]]}]},
        {"type": "extrude", "name": "Extrude 1", "params": {"entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "15 mm", "operationType": "NEW"}},
        {"type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{"circle": [[25, 15], [31, 15]]}]},
        {"type": "extrude", "name": "Extrude 2", "params": {"entities": ["Sketch 2 region 0"], "endBound": "BLIND", "depth": "15 mm", "operationType": "REMOVE", "oppositeDirection": false}},
        {"type": "chamfer", "name": "Chamfer 1", "params": {"entities": ["edge through [31, 15, 15]"], "width": "1 mm"}}]});
    let (window, view) = part_studio_from(cx, "thin-reach", Some(start));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid) && !view.read(cx).ui_busy());
    // (Live's take at a device pixel ratio of 1: at 2 its line reaches half as far past the square, in px.)
    at_scale(cx, window, 1.0);
    cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, cx| {
        let h = vp.size().y;
        vp.camera.set_view(noshape_render::StandardView::Isometric);
        vp.camera.target = glam::DVec3::new(0.025, 0.015, 0.015);
        vp.camera.distance = 0.290289e-3 * h * 0.5 / (vp.camera.fov_y * 0.5).tan();
        vp.request_frame(cx);
    });
    view.update(cx, |v, cx| v.hide_planes(None, cx));
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    // Live's pointer: (25, 5, 15) on the top face, rounded half a pixel right.
    let s157 = cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(0.025, 0.005, 0.015)).unwrap()) + DVec2::new(0.5, 0.0);
    let mut wrong = Vec::new();
    pointer.move_to(cx, &view, s157);
    let lit = cx.update(|cx| view.read(cx).hover.clone());
    if !matches!(lit, Some(Reference::Edge(_))) {
        wrong.push(format!("s157: the chamfer's rim lights, lit {lit:?}"));
    }
    pointer.right_click(cx, &view, s157);
    let rows = cx.update(|cx| view.read(cx).context_menu.as_ref().map(|(_, m, _)| m.read(cx).labels()).unwrap_or_default());
    let rows: Vec<String> = rows.into_iter().filter(|l| l != "———").take(4).collect();
    if rows != ["Edit Chamfer 1…", "Show dependencies of Chamfer 1…", "Fillet…", "Chamfer…"] {
        wrong.push(format!("s157's menu: the rim's, got {rows:?}"));
    }
    view.update(cx, |v, cx| v.close_context_menu(cx));
    draw(cx, window);
    let left = s157 - DVec2::new(1.0, 0.0);
    pointer.move_to(cx, &view, left);
    let lit = cx.update(|cx| view.read(cx).hover.clone());
    if !matches!(lit, Some(Reference::Face(_))) {
        wrong.push(format!("a pixel left (thinreach ch1-front-8px): the top face lights, lit {lit:?}"));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live2 hm1220-edgepick none-tilt / none13-tilt (lead EDGE-PIXEL-PICK): the 40 × 30 × 10 block in Top view turned 5° up
/// (Ctrl+Up) at 5.625 px a mm, the front face a 4.9 px strip under the top face. The pointer's pixel 6 px above the
/// front-top edge (its line 6.097 px off, 0.597 px past the pick square) lights the top face, 4 px above it the edge; 7 px
/// below the front-bottom edge's midpoint, over the Top plane, the midpoint where it's selected (the click took it off
/// again in both takes), else the plane (hm1225-edgemid-face t1); 7 px below that edge at x 13, the plane.
#[gpui::test]
fn a_tilted_level_edge_and_its_midpoint_reach_as_live(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "edgepick-tilt", Some(starts["block"].clone()));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid));
    at_scale(cx, window, 1.0);
    let mm = |x: f64, y: f64, z: f64| glam::DVec3::new(x, y, z) * 1e-3;
    let (t, wpp) = (5f64.to_radians(), 1e-3 / 5.625);
    cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, cx| {
        let h = vp.size().y;
        vp.camera.rotation = noshape_render::Camera::look_rotation(glam::DVec3::new(0.0, t.sin(), -t.cos()), glam::DVec3::new(0.0, t.cos(), t.sin()));
        vp.camera.target = mm(20.0, 15.0, 5.0);
        vp.camera.distance = wpp * h * 0.5 / (vp.camera.fov_y * 0.5).tan();
        // Live's front-top edge midpoint at (+0.008, +0.097) px into its pixel.
        let q = vp.project(mm(20.0, 0.0, 10.0)).unwrap();
        let (up, right) = (vp.camera.up(), vp.camera.right());
        vp.camera.target += up * ((q.y.floor() + 0.097) - q.y) * wpp - right * ((q.x.floor() + 0.008) - q.x) * wpp;
        vp.request_frame(cx);
    });
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    let (top_edge, bottom_edge, q) = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        let along_front = |z: f32| b.edge_refs.iter().zip(&b.mesh.edges).find(|(_, pl)| pl.iter().all(|p| p[1].abs() < 1e-7 && (p[2] - z).abs() < 1e-7)).map(|(r, _)| r.clone()).unwrap();
        (along_front(0.01), along_front(0.0), v.viewport.read(cx).project(mm(20.0, 0.0, 10.0)).unwrap())
    });
    let mut wrong = Vec::new();
    let cells = [(20.0, -6.0, "top face"), (20.0, -4.0, "top edge"), (13.0, -6.0, "top face"), (13.0, -4.0, "top edge"), (13.0, 12.0, "Top plane"), (20.0, 12.0, "Top plane"), (20.0, 12.0, "bottom midpoint")];
    for (i, (x, k, want)) in cells.into_iter().enumerate() {
        if i + 1 == cells.len() {
            let midpoint = Reference::Implicit { on: Box::new(bottom_edge.clone()), inference: noshape_model::reference::Inference::Midpoint };
            cx.update(|cx| view.update(cx, |v, _| v.selection = vec![midpoint]));
        }
        let at = DVec2::new(q.x.floor() - (20.0 - x) * 5.625, q.y.floor() + k).floor();
        pointer.move_to(cx, &view, DVec2::new(1500.0, 900.0).min(at + DVec2::new(300.0, 300.0)));
        pointer.move_to(cx, &view, at);
        let lit = cx.update(|cx| view.read(cx).hover.clone());
        let got = match &lit {
            Some(Reference::Face(_)) => "top face",
            Some(e @ Reference::Edge(_)) if *e == top_edge => "top edge",
            Some(Reference::Implicit { on, .. }) if **on == top_edge => "top edge",
            Some(Reference::Implicit { on, .. }) if **on == bottom_edge => "bottom midpoint",
            Some(Reference::Plane(_)) => "Top plane",
            _ => "other",
        };
        if got != want {
            wrong.push(format!("x {x} {k:+} px: {want}, lit {lit:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A 30 × 24 × 10 box on a 70 × 60 × 5 plate from Top at 5.5 px a mm: (the window, the view, the pointer).
fn box_on_plate_from_top(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<PartStudioView>, Pointer) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[-40, -30], [30, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "5 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "corner_rectangle": [[-20, -10], [10, 14]] }] },
        { "type": "extrude", "name": "Extrude 2", "params": { "entities": ["Sketch 2 region 0"], "endBound": "BLIND", "depth": "15 mm", "operationType": "NEW" } }
    ] });
    let (window, view) = part_studio_from(cx, name, Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).count() == 2);
    at_scale(cx, window, 1.0);
    let mm = |x: f64, y: f64, z: f64| glam::DVec3::new(x, y, z) * 1e-3;
    cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, cx| {
        let h = vp.size().y;
        vp.camera.set_view(noshape_render::StandardView::Top);
        vp.camera.target = mm(5.0, 1.0, 5.0);
        vp.camera.distance = 1e-3 / 5.5 * h * 0.5 / (vp.camera.fov_y * 0.5).tan();
        vp.request_frame(cx);
    });
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    (window, view, pointer)
}

/// Live2 hm1225-edgemid-face t1 (Top view, a box on a plate): beside the middle of the box's right edge over the plate, and
/// of the plate's own over the background, a click coming from far takes the midpoint up to 4 px out, at 6 and 8 px what
/// lies there; after resting on the middle the midpoint is taken out to 8 px.
#[gpui::test]
fn an_edges_midpoint_is_reached_by_way_of_its_edge(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (_window, view, pointer) = box_on_plate_from_top(cx, "edgemid-face");
    let mm = |x: f64, y: f64, z: f64| glam::DVec3::new(x, y, z) * 1e-3;
    let mut wrong = Vec::new();
    for (middle, outside) in [(mm(10.0, 2.0, 15.0), "face"), (mm(30.0, 0.0, 5.0), "no edge")] {
        let q = cx.update(|cx| view.read(cx).viewport.read(cx).project(middle).unwrap()).floor();
        for rested in [false, true] {
            for out in [0.0, 2.0, 4.0, 6.0, 8.0] {
                let want = if rested || out < 5.0 { "midpoint" } else { outside };
                cx.update(|cx| view.update(cx, |v, _| {
                    v.selection.clear();
                    v.ui.last_click = None;
                }));
                pointer.move_to(cx, &view, q + DVec2::new(50.0, -70.0));
                if rested {
                    pointer.move_to(cx, &view, q);
                }
                let at = q + DVec2::new(out, 0.0);
                pointer.move_to(cx, &view, at);
                pointer.click(cx, &view, at);
                let taken = cx.update(|cx| view.read(cx).selection.clone());
                let got = match taken.as_slice() {
                    [Reference::Implicit { .. }] => "midpoint",
                    [Reference::Edge(_)] => "edge",
                    [Reference::Face(_)] => "face",
                    _ => "no edge",
                };
                if got != want {
                    wrong.push(format!("{out} px out of {middle:?}, rested {rested}: {want}, took {taken:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live2 hm1225-edgemid-move (two takes alike), beside the same two middles: a jump from far to 2 or 4 px out lights the
/// whole edge with its middle marked, at rest too; one more move of 1 px leaves the midpoint's mark alone. Coming in a
/// pixel at a time nothing of the edge lights to 6 px, from 5 px on the mark alone; going away the mark stays to 8 px and is
/// gone at 9.
#[gpui::test]
fn a_jump_to_an_edges_middle_lights_the_edge_until_the_next_move(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, pointer) = box_on_plate_from_top(cx, "edgemid-move");
    let middle_of = |cx: &mut TestAppContext, at: glam::DVec3| cx.update(|cx| view.read(cx).viewport.read(cx).project(at).unwrap());
    let look = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            match &v.hover {
                Some(Reference::Implicit { on, .. }) if v.highlighted_hover(cx).contains(on) => "edge and mark",
                Some(Reference::Implicit { .. }) => "mark",
                Some(Reference::Edge(_)) => "edge",
                _ => "neither",
            }
        })
    };
    let mut wrong = Vec::new();
    for middle in [glam::DVec3::new(10e-3, 2e-3, 15e-3), glam::DVec3::new(30e-3, 0.0, 5e-3)] {
        // The middle on a pixel's centre, as the corners live2 clicked.
        let off = middle_of(cx, middle).x.fract() - 0.5;
        cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, cx| {
            vp.camera.target.x += off * 1e-3 / 5.5;
            vp.request_frame(cx);
        });
        draw(cx, window);
        let q = middle_of(cx, middle).floor();
        let far = q + DVec2::new(50.0, -70.0);
        let mut check = |cx: &mut TestAppContext, what: &str, out: f64, want: &str| {
            pointer.move_to(cx, &view, q + DVec2::new(out, 0.0));
            let got = look(cx);
            if got != want {
                wrong.push(format!("{what}, {out} px out of {middle:?}: {want}, lit {got}"));
            }
        };
        for out in [2.0, 4.0] {
            pointer.move_to(cx, &view, far);
            check(cx, "from far", out, "edge and mark");
            check(cx, "at rest", out, "edge and mark");
            check(cx, "1 px on", out - 1.0, "mark");
        }
        pointer.move_to(cx, &view, far);
        for out in (0..=12).rev() {
            check(cx, "coming in", f64::from(out), if out <= 5 { "mark" } else { "neither" });
        }
        for out in 1..=10 {
            check(cx, "going away", f64::from(out), if out <= 8 { "mark" } else { "neither" });
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live dov357 (block, Top view): the origin's glyph, drawn over everything, covers the block's corner over it: the
/// pointer there lights an edge, not the vertex (dov357-origin-plain-click, -near-inside 4.8 px off); the far corner
/// lights its vertex (dov357-far-first).
#[gpui::test]
fn a_vertex_under_the_origin_yields_to_its_edge(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "origin-cover", Some(starts["block"].clone()));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid) && !view.read(cx).ui_busy());
    cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, cx| {
        let size = vp.size();
        vp.camera.set_view(noshape_render::StandardView::Top);
        vp.camera.fit_sphere(glam::DVec3::new(0.020, 0.015, 0.005), 0.040, size.x / size.y);
        vp.request_frame(cx);
    });
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    let at = |cx: &mut TestAppContext, p: glam::DVec3| cx.update(|cx| view.read(cx).viewport.read(cx).project(p).unwrap());
    let corner = at(cx, glam::DVec3::new(0.0, 0.0, 0.010));
    for off in [DVec2::ZERO, DVec2::new(3.4, -3.4)] {
        pointer.move_to(cx, &view, corner + off);
        let hover = cx.update(|cx| view.read(cx).hover.clone());
        assert!(matches!(hover, Some(Reference::Edge(_))), "{off} px from the corner on the origin: an edge, got {hover:?}");
    }
    let far = at(cx, glam::DVec3::new(0.040, 0.030, 0.010));
    pointer.move_to(cx, &view, far);
    let hover = cx.update(|cx| view.read(cx).hover.clone());
    assert!(matches!(hover, Some(Reference::Vertex(_))), "the far corner: its vertex, got {hover:?}");
}

/// Live2 hm1221-userflow3 s42-43 (Top view): Right, edge-on, is a line through the origin; the pointer 1 px off it,
/// over Top's fill, lights and takes Right, 8 px off it Top. Over the block, on its edge along Right's trace, the
/// part's, never a plane.
#[gpui::test]
fn in_the_top_view_rights_trace_wins_over_tops_fill(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "edge-on-trace", Some(starts["block"].clone()));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid) && !view.read(cx).ui_busy());
    cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, cx| {
        let size = vp.size();
        vp.camera.set_view(noshape_render::StandardView::Top);
        vp.camera.fit_sphere(glam::DVec3::ZERO, 0.080, size.x / size.y);
        vp.request_frame(cx);
    });
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    let at = |cx: &mut TestAppContext, p: glam::DVec3| cx.update(|cx| view.read(cx).viewport.read(cx).project(p).unwrap());
    let trace = at(cx, glam::DVec3::new(0.0, -0.040, 0.0));
    let (right, top) = (Reference::Plane(DatumPlane::Right), Reference::Plane(DatumPlane::Top));
    let lit = |cx: &mut TestAppContext, p: DVec2| {
        pointer.move_to(cx, &view, p + DVec2::new(0.0, 30.0));
        pointer.move_to(cx, &view, p);
        cx.update(|cx| view.read(cx).hover.clone())
    };
    assert_eq!(lit(cx, trace + DVec2::new(1.0, 0.0)), Some(right.clone()), "1 px off Right's trace");
    assert_eq!(lit(cx, trace + DVec2::new(-8.0, 0.0)), Some(top.clone()), "8 px off it, Top's fill");
    let block = at(cx, glam::DVec3::new(0.0, 0.015, 0.010));
    let over = lit(cx, block + DVec2::new(1.0, 0.0));
    assert!(over.is_some() && over != Some(right.clone()) && over != Some(top), "over the block, the part's: {over:?}");
    assert_eq!(lit(cx, trace + DVec2::new(1.0, 0.0)), Some(right.clone()), "back on Right's trace");
    pointer.click(cx, &view, trace + DVec2::new(1.0, 0.0));
    assert_eq!(cx.update(|cx| view.read(cx).selection.clone()), vec![right], "the click takes Right");
}

/// Live2 hm1221-userflow3 s222 (iso): Plane 1, Top offset 1 mm, lies over Top; the pointer between their +x edges
/// (outside Plane 1, inside Top) lights and takes Top, not Plane 1 a pixel or two away, nearer and over more of the
/// pick square.
#[gpui::test]
fn between_an_offset_planes_edge_and_tops_the_pointer_takes_top(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let start = serde_json::json!({"units": "mm", "features": [{"type": "cPlane", "name": "Plane 1", "params": {"entities": ["plane:top"], "cplaneType": "OFFSET", "offset": "1 mm"}}]});
    let (window, view) = part_studio_from(cx, "offset-plane-edge", Some(start));
    wait_until(cx, window, |cx| view.read(cx).display.planes.len() == 4 && !view.read(cx).ui_busy());
    cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, cx| {
        let size = vp.size();
        vp.camera.set_view(noshape_render::StandardView::Isometric);
        vp.camera.fit_sphere(glam::DVec3::ZERO, 0.080, size.x / size.y);
        vp.request_frame(cx);
    });
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    let at = |cx: &mut TestAppContext, p: glam::DVec3| cx.update(|cx| view.read(cx).viewport.read(cx).project(p).unwrap());
    let (top_edge, plane1_edge) = (at(cx, glam::DVec3::new(0.075, 0.040, 0.0)), at(cx, glam::DVec3::new(0.075, 0.040, 0.001)));
    assert!(top_edge.distance(plane1_edge) > 2.0, "the edges {:.1} px apart", top_edge.distance(plane1_edge));
    let between = (top_edge + plane1_edge) / 2.0;
    let top = Reference::Plane(DatumPlane::Top);
    pointer.move_to(cx, &view, between + DVec2::new(0.0, 30.0));
    pointer.move_to(cx, &view, between);
    assert_eq!(cx.update(|cx| view.read(cx).hover.clone()), Some(top.clone()), "between the edges, Top");
    pointer.click(cx, &view, between);
    assert_eq!(cx.update(|cx| view.read(cx).selection.clone()), vec![top], "the click takes Top");
}

/// Live2 hm1219-pointpick-model s393-s411 (block, Top view): a click off the block takes Top plane; with an edge picked
/// after it, the pointer back there lights Top again and the same click takes Top out, the edge kept.
#[gpui::test]
fn a_selected_plane_clicked_again_goes_out_of_the_selection(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "plane-again", Some(starts["block"].clone()));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid) && !view.read(cx).ui_busy());
    cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, cx| {
        let size = vp.size();
        vp.camera.set_view(noshape_render::StandardView::Top);
        vp.camera.fit_sphere(glam::DVec3::ZERO, 0.080, size.x / size.y);
        vp.request_frame(cx);
    });
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    let at = |cx: &mut TestAppContext, p: glam::DVec3| cx.update(|cx| view.read(cx).viewport.read(cx).project(p).unwrap());
    let off = at(cx, glam::DVec3::new(-0.014, -0.012, 0.010));
    let edge = at(cx, glam::DVec3::new(0.012, 0.0, 0.010));
    let top = Reference::Plane(DatumPlane::Top);
    pointer.move_to(cx, &view, off);
    pointer.click(cx, &view, off);
    assert_eq!(cx.update(|cx| view.read(cx).selection.clone()), vec![top.clone()], "the first click takes Top");
    pointer.move_to(cx, &view, edge);
    pointer.click(cx, &view, edge);
    let sel = cx.update(|cx| view.read(cx).selection.clone());
    assert!(sel.len() == 2 && matches!(sel[1], Reference::Edge(_)), "the edge added: {sel:?}");
    pointer.move_to(cx, &view, off);
    assert_eq!(cx.update(|cx| view.read(cx).hover.clone()), Some(top.clone()), "the selected Top lights under the pointer");
    pointer.click(cx, &view, off);
    assert_eq!(cx.update(|cx| view.read(cx).selection.clone()), vec![sel[1].clone()], "the second click takes Top out, the edge kept");
}

/// live2 ev1214-probe-ue470-bottom-corner (Fillet open, Bottom view): the pointer on a block's corner, where the upright
/// is seen end-on, takes an edge through the corner on screen, never the upright (a dot there).
#[gpui::test]
fn an_edge_seen_end_on_gives_way_at_its_corner(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "end-on-edge", Some(starts["block"].clone()));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid) && !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
    cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, cx| {
        let size = vp.size();
        vp.camera.set_view(noshape_render::StandardView::Bottom);
        vp.camera.fit_sphere(glam::DVec3::new(0.020, 0.015, 0.005), 0.040, size.x / size.y);
        vp.request_frame(cx);
    });
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    let corner = cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(0.040, 0.030, 0.0)).unwrap());
    pointer.move_to(cx, &view, corner);
    let hover = cx.update(|cx| view.read(cx).hover.clone()).expect("a hover at the corner");
    let along = cx.update(|cx| view.read(cx).edge_midpoint_along(&hover)).map(|(_, d)| d);
    assert!(along.is_some_and(|d| d.z.abs() < 0.01), "an edge across the screen, not the upright: got {hover:?} along {along:?}");
}

/// live2 hm1220-userflow1 s115-s120 (Fillet open, Bottom view): a click on each of three block corners, the first on the
/// Origin, adds the edge the hover lit there (three items), none taken back out by the one before.
#[gpui::test]
fn fillet_clicks_on_three_corners_in_bottom_view_add_the_lit_edges(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "bottom-corners", Some(starts["block"].clone()));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid) && !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone()).expect("the dialog"));
    cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, cx| {
        let size = vp.size();
        vp.camera.set_view(noshape_render::StandardView::Bottom);
        vp.camera.fit_sphere(glam::DVec3::new(0.020, 0.015, 0.005), 0.040, size.x / size.y);
        vp.request_frame(cx);
    });
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    let mut lit = Vec::new();
    for at in [[0., 0., 10.], [40., 0., 10.], [40., 30., 10.]] {
        let corner = cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::from_array(at) / 1000.0).unwrap());
        pointer.move_to(cx, &view, corner);
        lit.push(cx.update(|cx| view.read(cx).hover.clone()).expect("an edge lit at the corner"));
        pointer.click(cx, &view, corner);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        pointer.frames(cx, &view);
    }
    assert_eq!(cx.update(|cx| dialog.read(cx).feature.params.query("entities").to_vec()), lit, "Entities to fillet: each corner's lit edge");
}

/// live2 hm1216-vtx3/vtx4 (Fillet open, Trimetric and Isometric): the pointer in a corner's own pixel lights the edge
/// through it whose far end is nearest the eye: in Trimetric the left top corner its y edge, in Isometric its x edge.
#[gpui::test]
fn a_refused_corner_gives_the_edge_whose_far_end_is_nearest(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "a_refused_corner_gives_the_edge_whose_far_end_is_nearest", crate::theme::set_dark) {
        return;
    }
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "corner-far-end", Some(starts["block"].clone()));
    widen_past_the_cards(cx, window);
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid) && !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
    let pointer = Pointer::new(cx, window, &view);
    let views = [
        (noshape_render::StandardView::Trimetric, [([40., 0., 10.], 2), ([0., 0., 10.], 0), ([0., 30., 10.], 1), ([40., 30., 10.], 1), ([0., 0., 0.], 0), ([40., 0., 0.], 2), ([40., 30., 0.], 1)]),
        (noshape_render::StandardView::Isometric, [([40., 0., 10.], 2), ([0., 0., 10.], 0), ([0., 30., 10.], 0), ([40., 30., 10.], 1), ([0., 0., 0.], 0), ([40., 0., 0.], 2), ([40., 30., 0.], 1)]),
    ];
    for (standard, corners) in views {
        cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, cx| {
            let size = vp.size();
            vp.camera.set_view(standard);
            vp.camera.fit_sphere(glam::DVec3::new(0.020, 0.015, 0.005), 0.040, size.x / size.y);
            vp.request_frame(cx);
        });
        draw(cx, window);
        for (at, axis) in corners {
            let corner = cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::from_array(at) / 1000.0).unwrap());
            pointer.move_to(cx, &view, corner);
            let hover = cx.update(|cx| view.read(cx).hover.clone()).expect("a hover at the corner");
            let along = cx.update(|cx| view.read(cx).edge_midpoint_along(&hover)).map(|(_, d)| d.to_array()[axis].abs());
            assert!(along.is_some_and(|d| d > 0.99), "{standard:?} corner {at:?}: the edge along axis {axis}, got {hover:?}");
        }
    }
}

/// Live2 hm1223-edgemid s208 to s283: a part edge whose middle lies on the sketch's Origin: the tools take the edge's
/// middle there, not the Origin (the readout is the distance in space, the edge's feature lights).
#[gpui::test]
fn a_part_edges_midpoint_over_the_origin_is_taken_before_the_origin(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[-20, 0], [20, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } },
    ] });
    let (window, view) = part_studio_from(cx, "edge-midpoint-origin", Some(start));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid) && !view.read(cx).ui_busy());
    let vp = cx.update(|cx| view.read(cx).viewport.clone());
    vp.update(cx, |vp, cx| {
        let size = vp.size();
        vp.camera.set_view(noshape_render::StandardView::Top);
        vp.camera.fit_sphere(glam::DVec3::new(0.0, 0.015, 0.005), 0.030, size.x / size.y);
        vp.request_frame(cx);
    });
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    let at = |cx: &mut TestAppContext, x: f64, y: f64| cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(x, y, 0.010)).unwrap());
    let middle = at(cx, 0.0, 0.015);
    pointer.move_to(cx, &view, middle);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.selection = v.hover.clone().into_iter().collect();
        v.start_feature("sketch", w, cx);
    })).unwrap();
    draw(cx, window);
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some() && !view.read(cx).ui_busy());
    use crate::sketch_mode::{ConstraintTool, Tool};
    let px = cx.update(|cx| view.read(cx).viewport.read(cx).camera.world_per_pixel(view.read(cx).viewport.read(cx).size().y));
    let mut wrong = Vec::new();
    // Off the middle first (the edge's unseen copy is there from then on), then up to 9 px left and 8 px right of it.
    for tool in [Tool::Dimension, Tool::Constraint(ConstraintTool::Coincident), Tool::Constraint(ConstraintTool::Midpoint)] {
        for (x, middle) in [(0.0, true), (0.010, false), (0.0, true), (3.0 * px, true), (5.0 * px, true), (8.0 * px, true), (9.0 * px, false), (-9.0 * px, true), (-11.0 * px, false)] {
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(tool, w, cx))).unwrap();
            draw(cx, window);
            let p = at(cx, x, 0.0);
            pointer.move_to(cx, &view, p);
            pointer.click(cx, &view, p);
            let (picks, lit) = cx.update(|cx| {
                let v = view.read(cx);
                let d = v.sketch_data(cx).unwrap();
                let picks: Vec<_> = v.sketch.as_ref().unwrap().tool_picks().iter().map(|e| d.external_refs.get(&e.0).map(|r| matches!(r, Reference::Implicit { .. }))).collect();
                (picks, v.related_features(cx).len())
            });
            if (picks.as_slice(), lit) != (&[Some(middle)], 1) {
                wrong.push(format!("{tool:?} {:.0} px off: {picks:?}, {lit} lit", x / px));
            }
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
            draw(cx, window);
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A 40 x 30 x 5 block, its long edge on y = 0, with a sketch on its top face seen from `side`, a point of the sketch at
/// each of `points` (mm).
fn sketch_on_blocks_top(cx: &mut TestAppContext, name: &str, side: noshape_render::StandardView, points: &[(f64, f64)]) -> (AnyWindowHandle, Entity<PartStudioView>, Pointer) {
    sketch_at_block(cx, name, None, side, points)
}

/// The same block with the sketch on `plane` (`None`: on the block's top face).
fn sketch_at_block(cx: &mut TestAppContext, name: &str, plane: Option<Reference>, side: noshape_render::StandardView, points: &[(f64, f64)]) -> (AnyWindowHandle, Entity<PartStudioView>, Pointer) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[-20, 0], [20, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "5 mm", "operationType": "NEW" } },
    ] });
    let (window, view) = part_studio_from(cx, name, Some(start));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid) && !view.read(cx).ui_busy());
    let look = |cx: &mut TestAppContext, side| {
        cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, cx| {
            let size = vp.size();
            vp.camera.set_view(side);
            vp.camera.fit_sphere(glam::DVec3::new(0.0, 0.010, 0.0025), 0.060, size.x / size.y);
            vp.request_frame(cx);
        });
        draw(cx, window);
    };
    look(cx, noshape_render::StandardView::Top);
    let pointer = Pointer::new(cx, window, &view);
    let face = cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(0.003, 0.006, 0.005)).unwrap());
    pointer.move_to(cx, &view, face);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.selection = plane.or_else(|| v.hover.clone()).into_iter().collect();
        v.start_feature("sketch", w, cx);
    })).unwrap();
    draw(cx, window);
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some() && !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.with_sketch(cx, |_, data| points.iter().for_each(|&(x, y)| { data.sketch.add_point(DVec2::new(x, y) * 1e-3); }));
        v.regen_sync(w, cx);
    })).unwrap();
    look(cx, side);
    pointer.frames(cx, &view);
    (window, view, pointer)
}

/// Live2 hm1226-edgeback s709 (t1 = t2): Coincident on a sketch point, then a click on the Right plane's trace, over the
/// part's face or beside the part: the point goes onto the plane.
#[gpui::test]
fn coincident_takes_a_plane_seen_edge_on(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    use crate::sketch_mode::{ConstraintTool, Tool};
    use noshape_render::StandardView;
    let mut wrong = Vec::new();
    for (case, (side, y, hovered)) in [(StandardView::Top, 20.0, true), (StandardView::Bottom, 20.0, true), (StandardView::Top, -12.0, true), (StandardView::Bottom, -12.0, true), (StandardView::Top, 20.0, false), (StandardView::Bottom, -12.0, false)].into_iter().enumerate() {
        let (window, view, pointer) = sketch_on_blocks_top(cx, &format!("plane-edge-on-{case}"), side, &[(9.0, -9.0)]);
        let at = |cx: &mut TestAppContext, x: f64, y: f64| cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(x * 1e-3, y * 1e-3, 0.005)).unwrap());
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Constraint(ConstraintTool::Coincident), w, cx))).unwrap();
        draw(cx, window);
        let (own, trace) = (at(cx, 9.0, -9.0), at(cx, 0.0, y));
        pointer.move_to(cx, &view, own);
        pointer.click(cx, &view, own);
        let picked = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().tool_picks().len());
        if hovered {
            pointer.move_to(cx, &view, trace);
        } else {
            let win = pointer.window_point(cx, trace);
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(win, None, Modifiers::default());
        }
        let lit = cx.update(|cx| view.read(cx).hover.clone());
        pointer.click(cx, &view, trace);
        let x = cx.update(|cx| {
            let d = view.read(cx).sketch_data(cx).unwrap();
            d.sketch.entities().filter(|e| !e.external).find_map(|e| d.sketch.point(e.id)).unwrap().x
        });
        if picked != 1 || x.abs() > 1e-9 {
            wrong.push(format!("{side:?}, y = {y}, hovered {hovered}: {picked} picked, lit {lit:?}, the point at x = {:.3}", x * 1e3));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Live2 hm1226-edgeback s438 (t1 = t2): Midpoint on a sketch point, then a click on the Right plane's trace over the part's
/// face: nothing is constrained, the point stays and is let go.
#[gpui::test]
fn midpoint_takes_no_plane_seen_edge_on(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    use crate::sketch_mode::{ConstraintTool, Tool};
    let (window, view, pointer) = sketch_on_blocks_top(cx, "plane-edge-on-midpoint", noshape_render::StandardView::Top, &[(9.0, -9.0)]);
    let at = |cx: &mut TestAppContext, x: f64, y: f64| cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(x * 1e-3, y * 1e-3, 0.005)).unwrap());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Constraint(ConstraintTool::Midpoint), w, cx))).unwrap();
    draw(cx, window);
    for to in [at(cx, 9.0, -9.0), at(cx, 0.0, 20.0)] {
        pointer.move_to(cx, &view, to);
        pointer.click(cx, &view, to);
    }
    cx.update(|cx| {
        let v = view.read(cx);
        let d = v.sketch_data(cx).unwrap();
        let point = d.sketch.entities().filter(|e| !e.external).find_map(|e| d.sketch.point(e.id)).unwrap();
        assert!(point.distance(DVec2::new(9.0, -9.0) * 1e-3) < 1e-9, "the point stays: {point}");
        assert_eq!((d.sketch.constraints().count(), d.external_refs.len(), v.sketch.as_ref().unwrap().tool_picks().len()), (0, 0, 0), "constraints, used geometry, picks left");
    });
}

/// Live hm1227-sk-planeedge, -planeedge2 (a sketch on Top, a block standing on it): over a part's face the Dimension and Coincident tools light a plane seen edge on
/// up to 6.5 px left and 4.5 px right of its line, not at 7.5 and 5.5, after a point and (Dimension) with nothing picked; the click
/// takes what is lit, with no hover before it too. Past the reach the click clears the picked point.
#[gpui::test]
fn a_plane_seen_edge_on_over_a_face_is_taken_a_pixel_farther_left(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    use crate::sketch_mode::{ConstraintTool, Tool};
    let plane = |r: &Option<Reference>| matches!(r, Some(Reference::Plane(_) | Reference::FeaturePlane(_)));
    let mut wrong = Vec::new();
    for (tool, name, point_first) in [(Tool::Constraint(ConstraintTool::Coincident), "coin", true), (Tool::Dimension, "dim", true), (Tool::Dimension, "dim-first", false)] {
        for (px, hovered) in [(0.0, true), (4.5, true), (-5.5, true), (5.5, true), (-6.5, true), (-7.5, true), (4.5, false), (5.5, false), (-6.5, false), (-7.5, false)] {
            let on = (-6.5..=4.5).contains(&px);
            let (window, view, pointer) = sketch_at_block(cx, &format!("plane-reach-{name}-{px}-{hovered}"), Some(Reference::Plane(DatumPlane::Top)), noshape_render::StandardView::Top, &[(9.0, -9.0)]);
            let at = |cx: &mut TestAppContext, x: f64, y: f64| cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(x * 1e-3, y * 1e-3, 0.005)).unwrap());
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(tool, w, cx))).unwrap();
            draw(cx, window);
            let (own, to) = (at(cx, 9.0, -9.0), at(cx, 0.0, 20.0) + DVec2::new(px, 0.0));
            if point_first {
                pointer.move_to(cx, &view, own);
                pointer.click(cx, &view, own);
            }
            if hovered {
                pointer.move_to(cx, &view, to);
                let lit = cx.update(|cx| view.read(cx).hover.clone());
                if plane(&lit) != on {
                    wrong.push(format!("{name} {px} px: lit {lit:?}"));
                }
            } else {
                let win = pointer.window_point(cx, to);
                gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(win, None, Modifiers::default());
            }
            pointer.click(cx, &view, to);
            let taken = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().external_refs.values().any(|r| plane(&Some(r.clone()))));
            if taken != on {
                wrong.push(format!("{name} {px} px, hovered {hovered}: plane taken {taken}"));
            }
            let left = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().tool_picks().len());
            if point_first && !taken && left != 0 {
                wrong.push(format!("{name} {px} px, hovered {hovered}: {left} still picked"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Live hm1227-sk-planeedge2 s88, s148: with a point tied to that plane already, the next point takes it no farther off:
/// the line the sketch keeps for the plane isn't picked by itself.
#[gpui::test]
fn a_plane_tied_before_is_taken_no_farther_off(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    use crate::sketch_mode::{ConstraintTool, Tool};
    let mut wrong = Vec::new();
    for (tool, name) in [(Tool::Constraint(ConstraintTool::Coincident), "coin"), (Tool::Dimension, "dim")] {
        for (px, hovered) in [(4.5, true), (5.5, true), (-6.5, true), (-7.5, true), (4.5, false), (5.5, false), (-6.5, false), (-7.5, false)] {
            let on = (-6.5..=4.5).contains(&px);
            let (window, view, pointer) = sketch_at_block(cx, &format!("plane-kept-{name}-{px}-{hovered}"), Some(Reference::Plane(DatumPlane::Top)), noshape_render::StandardView::Top, &[(9.0, -9.0), (12.0, -5.0)]);
            let at = |cx: &mut TestAppContext, x: f64, y: f64| cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(x * 1e-3, y * 1e-3, 0.005)).unwrap());
            let ties = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.constraints().count());
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Constraint(ConstraintTool::Coincident), w, cx))).unwrap();
            draw(cx, window);
            let (first, second, trace) = (at(cx, 9.0, -9.0), at(cx, 12.0, -5.0), at(cx, 0.0, 20.0));
            for to in [first, trace] {
                pointer.move_to(cx, &view, to);
                pointer.click(cx, &view, to);
            }
            assert_eq!(ties(cx), 1, "{name} {px} px: the first point's tie");
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| if v.sketch.as_ref().unwrap().tool != tool { v.activate_tool(tool, w, cx) })).unwrap();
            draw(cx, window);
            pointer.move_to(cx, &view, second);
            pointer.click(cx, &view, second);
            let to = trace + DVec2::new(px, 0.0);
            if hovered {
                pointer.move_to(cx, &view, to);
            } else {
                let win = pointer.window_point(cx, to);
                gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(win, None, Modifiers::default());
            }
            pointer.click(cx, &view, to);
            let picks = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().tool_picks().len());
            let taken = if tool == Tool::Dimension { picks == 2 } else { ties(cx) == 2 };
            let kept = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().external_refs.len());
            if taken != on || kept != 1 {
                wrong.push(format!("{name} {px} px, hovered {hovered}: taken {taken}, {picks} picked, {kept} kept lines"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Live2 hm1224-edgemid2 s487: a sketch on a block's top face seen from below, a constraint tool over the long edge's
/// middle: the edge in front, the bottom one, gives it, never the top one behind it.
#[gpui::test]
fn a_part_edges_middle_is_the_front_edges_seen_from_below(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    use crate::sketch_mode::{ConstraintTool, Tool};
    use noshape_model::reference::Inference;
    let mut wrong = Vec::new();
    for (tool, name) in [(Tool::Constraint(ConstraintTool::Midpoint), "mid"), (Tool::Constraint(ConstraintTool::Coincident), "coin"), (Tool::Dimension, "dim")] {
        for (hovered, px) in [(true, 0.0), (true, 8.0), (true, -5.0), (false, 0.0), (false, 8.0)] {
            let (window, view, pointer) = sketch_on_blocks_top(cx, &format!("edge-below-{name}-{hovered}-{px}"), noshape_render::StandardView::Bottom, &[]);
            let at = |cx: &mut TestAppContext, x: f64, y: f64| cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(x * 1e-3, y * 1e-3, 0.0)).unwrap());
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(tool, w, cx))).unwrap();
            draw(cx, window);
            let (space, to) = (at(cx, 7.0, 9.0), at(cx, 0.0, 0.0) + DVec2::new(px, 0.0));
            pointer.move_to(cx, &view, space);
            pointer.click(cx, &view, space);
            if hovered {
                pointer.move_to(cx, &view, to);
            } else {
                let win = pointer.window_point(cx, to);
                gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(win, None, Modifiers::default());
            }
            let z = |v: &PartStudioView, r: &Reference| match r {
                Reference::Implicit { on, inference: Inference::Midpoint } => v.edge_midpoint(on).map(|m| m.z * 1e3),
                _ => None,
            };
            let lit = cx.update(|cx| { let v = view.read(cx); v.hover.as_ref().and_then(|r| z(v, r)) });
            pointer.click(cx, &view, to);
            let (selected, used) = cx.update(|cx| {
                let v = view.read(cx);
                let used: Vec<_> = v.sketch_data(cx).unwrap().external_refs.values().cloned().collect();
                (v.selection.iter().filter_map(|r| z(v, r)).collect::<Vec<_>>(), used.iter().filter_map(|r| z(v, r)).collect::<Vec<_>>())
            });
            let taken: Vec<f64> = selected.iter().chain(&used).copied().collect();
            if lit.is_some_and(|z| z.abs() > 1e-6) || taken.is_empty() || taken.iter().any(|z| z.abs() > 1e-6) {
                wrong.push(format!("{name}, hovered {hovered}, {px} px: lit z {lit:?}, selected {selected:?}, used {used:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The same where the pick itself gives the edge behind (live2 em2-mini s88: the first edge middle picked in the sketch).
#[gpui::test]
fn a_pick_of_the_edge_behind_lights_the_front_edges_middle(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    use crate::sketch_mode::{ConstraintTool, Tool};
    use noshape_model::reference::Inference;
    let (window, view, pointer) = sketch_on_blocks_top(cx, "edge-behind", noshape_render::StandardView::Bottom, &[]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Constraint(ConstraintTool::Midpoint), w, cx))).unwrap();
    draw(cx, window);
    let to = cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::ZERO).unwrap());
    pointer.move_to(cx, &view, to);
    view.update(cx, |v, cx| {
        let middle = |v: &PartStudioView, z: f64| {
            let edges = v.display.bodies.iter().flat_map(|b| b.edge_refs.clone());
            edges.into_iter().find(|e| v.edge_midpoint(e).is_some_and(|m| m.distance(glam::DVec3::new(0.0, 0.0, z)) < 1e-6)).unwrap()
        };
        let (front, behind) = (middle(v, 0.0), middle(v, 5e-3));
        for given in [&behind, &front] {
            v.ui.hover_pick.as_mut().expect("the edge under the pointer").reference = given.clone();
            v.update_hover(cx);
            assert_eq!(v.hover, Some(Reference::Implicit { on: Box::new(front.clone()), inference: Inference::Midpoint }));
        }
    });
}

/// Live2 hm1223-edgemid s392: Coincident on a sketch point, then a click 6 px along a part edge from its middle, which lies on
/// the Origin: the point goes on the middle, whether or not the hover came back before the press, in a fresh sketch and
/// after the same pick was made and undone.
#[gpui::test]
fn coincident_takes_a_part_edges_middle_by_where_the_click_is(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[-20, 0], [20, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "5 mm", "operationType": "NEW" } },
    ] });
    use crate::sketch_mode::{ConstraintTool, Tool};
    let mut wrong = Vec::new();
    // (After the undo or not, the hover back or not, the edge itself lit before the jump or not, px below the edge.)
    let cases = [(false, true, false, 0.0), (false, true, false, 0.5), (false, false, false, 0.0), (false, false, false, 0.5), (true, true, false, 0.5), (true, false, false, 0.5), (false, false, true, 0.5)];
    for (case, (after_undo, hovered, edge_lit, below)) in cases.into_iter().enumerate() {
        let (window, view) = part_studio_from(cx, &format!("edge-middle-click-{case}"), Some(start.clone()));
        wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid) && !view.read(cx).ui_busy());
        let vp = cx.update(|cx| view.read(cx).viewport.clone());
        vp.update(cx, |vp, cx| {
            let size = vp.size();
            vp.camera.set_view(noshape_render::StandardView::Top);
            vp.camera.fit_sphere(glam::DVec3::new(0.0, 0.015, 0.005), 0.060, size.x / size.y);
            vp.request_frame(cx);
        });
        draw(cx, window);
        let pointer = Pointer::new(cx, window, &view);
        let at = |cx: &mut TestAppContext, x: f64, y: f64| cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(x, y, 0.005)).unwrap());
        let face = at(cx, 0.003, 0.006);
        pointer.move_to(cx, &view, face);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            v.selection = v.hover.clone().into_iter().collect();
            v.start_feature("sketch", w, cx);
        })).unwrap();
        draw(cx, window);
        wait_until(cx, window, |cx| view.read(cx).sketch.is_some() && !view.read(cx).ui_busy());
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            v.with_sketch(cx, |_, data| data.sketch.add_point(DVec2::new(0.007, 0.009)));
            v.regen_sync(w, cx);
        })).unwrap();
        pointer.frames(cx, &view);
        let (own, middle, along) = (at(cx, 0.007, 0.009), at(cx, 0.0, 0.0), at(cx, 0.012, 0.0));
        let near = middle + DVec2::new(-6.0, below);
        let coincident = |cx: &mut TestAppContext, to: DVec2, hovered: bool| {
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Constraint(ConstraintTool::Coincident), w, cx))).unwrap();
            draw(cx, window);
            pointer.move_to(cx, &view, own);
            pointer.click(cx, &view, own);
            if edge_lit {
                pointer.move_to(cx, &view, along);
                assert!(cx.update(|cx| matches!(view.read(cx).hover, Some(Reference::Edge(_)))), "the edge lit");
            }
            if hovered {
                pointer.move_to(cx, &view, to);
            } else {
                let win = pointer.window_point(cx, to);
                gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(win, None, Modifiers::default());
            }
            let lit = cx.update(|cx| view.read(cx).hover.clone());
            pointer.click(cx, &view, to);
            lit
        };
        let keys = |cx: &mut TestAppContext, k: &str| {
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes(k);
            draw(cx, window);
        };
        if after_undo {
            coincident(cx, middle, true);
            keys(cx, "escape");
            keys(cx, "secondary-z");
        }
        let lit = coincident(cx, near, hovered);
        if hovered && !matches!(lit, Some(Reference::Implicit { .. })) {
            wrong.push(format!("after undo {after_undo}, edge lit {edge_lit}, {below} px below: {lit:?} lit"));
        }
        let (joined, took): (usize, Vec<Reference>) = cx.update(|cx| {
            let d = view.read(cx).sketch_data(cx).unwrap();
            (d.sketch.constraints().count(), d.external_refs.values().cloned().collect())
        });
        if joined != 1 || !took.iter().any(|r| matches!(r, Reference::Implicit { .. })) {
            wrong.push(format!("after undo {after_undo}, hovered {hovered}, edge lit {edge_lit}, {below} px below: {joined} constraints with {took:?}, lit {lit:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Live2 hm1225-nohover-a and -b (28 cells, two takes): a press right after a jump takes what a hovered click there takes,
/// by where the pointer is, never the other edge lit until then. Each pick once hovered and once at once after the jump.
#[gpui::test]
fn a_press_right_after_a_jump_takes_what_lies_there(cx: &mut TestAppContext) {
    use crate::sketch_mode::{ConstraintTool, Tool};
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[-20, 5], [20, 35]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "5 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "line": [[-30, -10], [-10, -10]] }] },
    ] });
    // (On the block's right edge, upright on screen, its level upper edge, its lower right corner, its top face, the lower
    // edge's middle, the other sketch's line, its end, the Origin; mm.)
    let (edge, level, corner, face, middle) = ((20.0, 26.0), (10.0, 35.0), (20.0, 5.0), (8.0, 20.0), (0.0, 5.0));
    let (line, line_middle, end, origin) = ((-24.0, -10.0), (-20.0, -10.0), (-10.0, -10.0), (0.0, 0.0));
    let coincident = Tool::Constraint(ConstraintTool::Coincident);
    let cases = [
        (Tool::Use, edge),
        (Tool::Use, level),
        (Tool::Use, face),
        (Tool::Use, line),
        (Tool::Offset, edge),
        (Tool::Offset, level),
        (Tool::Offset, face),
        (Tool::Dimension, edge),
        (Tool::Dimension, level),
        (Tool::Dimension, corner),
        (Tool::Dimension, middle),
        (Tool::Dimension, line),
        (Tool::Dimension, origin),
        (coincident, corner),
        (coincident, end),
        (Tool::Select, edge),
        (Tool::Select, level),
        (Tool::Select, middle),
        (Tool::Select, line_middle),
        (Tool::Select, corner),
        (Tool::Select, end),
        (Tool::Select, line),
        (Tool::Select, origin),
    ];
    let (window, view) = part_studio_from(cx, "press-after-a-jump", Some(start));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid) && !view.read(cx).ui_busy());
    let vp = cx.update(|cx| view.read(cx).viewport.clone());
    vp.update(cx, |vp, cx| {
        let size = vp.size();
        vp.camera.set_view(noshape_render::StandardView::Top);
        vp.camera.fit_sphere(glam::DVec3::new(0.0, 0.010, 0.005), 0.060, size.x / size.y);
        vp.request_frame(cx);
    });
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    let at = |cx: &mut TestAppContext, (x, y): (f64, f64)| {
        let z = if y >= 5.0 { 5.0 } else { 0.0 };
        cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(x, y, z) * 1e-3).unwrap())
    };
    let top = at(cx, face);
    pointer.move_to(cx, &view, top);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.selection = v.hover.clone().into_iter().collect();
        v.start_feature("sketch", w, cx);
    })).unwrap();
    draw(cx, window);
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some() && !view.read(cx).ui_busy());
    pointer.settle(cx, &view);
    let mut wrong = Vec::new();
    for (tool, place) in cases {
        let took: Vec<(Vec<String>, Vec<Reference>, usize)> = [true, false].map(|hovered| {
            let steps = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.entities().count());
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(tool, w, cx))).unwrap();
            draw(cx, window);
            let (left, to) = (at(cx, (-20.0, 14.0)), at(cx, place));
            pointer.move_to(cx, &view, left);
            assert!(cx.update(|cx| matches!(view.read(cx).hover, Some(Reference::Edge(_)))), "{tool:?}: the left edge lit");
            if hovered {
                pointer.move_to(cx, &view, to);
            } else {
                let win = pointer.window_point(cx, to);
                gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(win, None, Modifiers::default());
                assert!(!cx.update(|cx| view.read(cx).viewport.read(cx).hover_settled()), "{tool:?} {place:?}: pressed before the hover is back");
            }
            pointer.click(cx, &view, to);
            let got = cx.update(|cx| {
                let v = view.read(cx);
                let (d, ed) = (v.sketch_data(cx).unwrap(), v.sketch.as_ref().unwrap());
                let mut refs: Vec<String> = d.external_refs.values().map(|r| format!("{r:?}")).collect();
                refs.sort();
                (refs, ed.model_selection.clone(), d.sketch.entities().count())
            });
            for _ in 0..3 {
                gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
                draw(cx, window);
            }
            for _ in 0..4 {
                if cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.entities().count()) != steps {
                    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("secondary-z");
                    draw(cx, window);
                }
            }
            let left_behind = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.entities().count()) as i64 - steps as i64;
            if left_behind != 0 {
                wrong.push(format!("{tool:?} at {place:?}, hovered {hovered}: {left_behind} entities more after the Escapes"));
            }
            cx.update_window(window, |_, _, cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().model_selection.clear())).unwrap();
            pointer.frames(cx, &view);
            got
        }).into();
        let nothing = took[0].0.is_empty() && took[0].1.is_empty();
        if took[0] != took[1] || nothing {
            let short = |t: &(Vec<String>, Vec<Reference>, usize)| (t.0.iter().map(|r| r.chars().rev().take(60).collect::<String>().chars().rev().collect()).collect::<Vec<String>>(), t.1.len(), t.2);
            wrong.push(format!("{tool:?} at {place:?}: hovered {:?}, after a jump {:?}, alike {}", short(&took[0]), short(&took[1]), took[0].0 == took[1].0));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live2 hm1224-ses-editlate s140 (two takes): in a sketch on Top a click on Front's or Right's line takes that plane, also
/// at the line's end and also before the hover's pick is back.
#[gpui::test]
fn a_press_before_the_pick_is_back_takes_a_plane_seen_edge_on(cx: &mut TestAppContext) {
    use noshape_model::reference::DatumPlane;
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = part_studio_from(cx, "press-on-a-trace", None);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.selection = vec![Reference::Plane(DatumPlane::Top)];
        v.start_feature("sketch", w, cx);
    })).unwrap();
    draw(cx, window);
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some() && !view.read(cx).ui_busy());
    let vp = cx.update(|cx| view.read(cx).viewport.clone());
    vp.update(cx, |vp, cx| {
        let size = vp.size();
        vp.camera.set_view(noshape_render::StandardView::Top);
        vp.camera.fit_sphere(glam::DVec3::ZERO, 0.120, size.x / size.y);
        vp.request_frame(cx);
    });
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    pointer.settle(cx, &view);
    let (front, right) = (Reference::Plane(DatumPlane::Front), Reference::Plane(DatumPlane::Right));
    // (mm in the sketch, then px off it.)
    let cases = [
        ((75.0, 0.0), (0.0, 0.0), Some(&front)),
        ((75.0, 0.0), (3.0, 0.0), Some(&front)),
        ((40.0, 0.0), (0.0, 0.0), Some(&front)),
        ((40.0, 0.0), (0.0, 4.0), Some(&front)),
        ((0.0, -60.0), (-3.0, 0.0), Some(&right)),
        ((40.0, 0.0), (0.0, 12.0), None),
        ((75.0, 0.0), (12.0, 0.0), None),
    ];
    let mut wrong = Vec::new();
    for ((x, y), (dx, dy), plane) in cases {
        for hovered in [true, false] {
            let (away, to) = cx.update(|cx| {
                let vp = view.read(cx).viewport.read(cx);
                let at = |x: f64, y: f64| vp.project(glam::DVec3::new(x, y, 0.0) * 1e-3).unwrap();
                (at(-40.0, 40.0), at(x, y) + DVec2::new(dx, dy))
            });
            pointer.move_to(cx, &view, away);
            if hovered {
                pointer.move_to(cx, &view, to);
            } else {
                let win = pointer.window_point(cx, to);
                gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(win, None, Modifiers::default());
                assert!(!cx.update(|cx| view.read(cx).viewport.read(cx).hover_settled()), "{x}, {y}: pressed before the hover is back");
            }
            pointer.click(cx, &view, to);
            let took = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().model_selection.clone());
            if took.iter().collect::<Vec<_>>() != plane.into_iter().collect::<Vec<_>>() {
                wrong.push(format!("({x}, {y}) mm and ({dx}, {dy}) px, hovered {hovered}: {took:?}, not {plane:?}"));
            }
            cx.update_window(window, |_, _, cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().model_selection.clear())).unwrap();
            pointer.frames(cx, &view);
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Qa's plays of hm1223-edgemid t2 s392 in the app: the hover of a short jump comes before its move, or the pointer goes
/// along the edge with the pick the same all the way: the middle lights in its window and the edge out of it, under each
/// tool that takes middles.
#[gpui::test]
fn a_part_edges_middle_lights_as_the_pointer_slides_along_the_edge(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[-20, 0], [20, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "5 mm", "operationType": "NEW" } },
    ] });
    use crate::sketch_mode::{ConstraintTool, Tool};
    let (window, view) = part_studio_from(cx, "edge-middle-slide", Some(start));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid) && !view.read(cx).ui_busy());
    let vp = cx.update(|cx| view.read(cx).viewport.clone());
    vp.update(cx, |vp, cx| {
        let size = vp.size();
        vp.camera.set_view(noshape_render::StandardView::Top);
        vp.camera.fit_sphere(glam::DVec3::new(0.0, 0.015, 0.005), 0.060, size.x / size.y);
        vp.request_frame(cx);
    });
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    let at = |cx: &mut TestAppContext, x: f64, y: f64| cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(x, y, 0.005)).unwrap());
    let face = at(cx, 0.003, 0.006);
    pointer.move_to(cx, &view, face);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.selection = v.hover.clone().into_iter().collect();
        v.start_feature("sketch", w, cx);
    })).unwrap();
    draw(cx, window);
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some() && !view.read(cx).ui_busy());
    let middle = at(cx, 0.0, 0.0);
    let mut wrong = Vec::new();
    for tool in [Tool::Constraint(ConstraintTool::Coincident), Tool::Constraint(ConstraintTool::Midpoint), Tool::Dimension] {
        pointer.move_to(cx, &view, face);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(tool, w, cx))).unwrap();
        draw(cx, window);
        for (px, lights) in [(-24.0, false), (-13.0, false), (-6.0, true), (0.0, true), (8.0, true), (13.0, false), (6.0, true)] {
            pointer.move_to(cx, &view, middle + DVec2::new(px, 0.0));
            let hover = cx.update(|cx| view.read(cx).hover.clone());
            let right = if lights { matches!(hover, Some(Reference::Implicit { .. })) } else { matches!(hover, Some(Reference::Edge(_))) };
            if !right {
                wrong.push(format!("{tool:?}, {px} px along: {hover:?}"));
            }
        }
        // A jump within the 40 px the last pick read: the viewport says its hover before the move itself.
        pointer.move_to(cx, &view, middle + DVec2::new(13.0, 0.0));
        let edge = cx.update(|cx| view.read(cx).hover.clone()).unwrap();
        let id = cx.update(|cx| view.read(cx).built.as_ref().unwrap().picks.ids_for(&edge).first().copied());
        pointer.move_to(cx, &view, middle + DVec2::new(-25.0, -30.0));
        vp.update(cx, |_, cx| {
            cx.emit(ViewportEvent::Hover(id));
            cx.emit(ViewportEvent::PointerMove { position: middle + DVec2::new(-6.0, 0.0), modifiers: Modifiers::default() });
        });
        cx.run_until_parked();
        let hover = cx.update(|cx| view.read(cx).hover.clone());
        if !matches!(hover, Some(Reference::Implicit { .. })) {
            wrong.push(format!("{tool:?}, the hover before its move: {hover:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Live2 hm1223-edgemid s322 to s392: the edge picked whole or at its middle and undone before, Coincident 6 px from the
/// middle with the hover back takes the middle.
#[gpui::test]
fn coincident_takes_a_part_edges_middle_after_undone_picks_of_the_edge(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[-20, 0], [20, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "5 mm", "operationType": "NEW" } },
    ] });
    use crate::sketch_mode::{ConstraintTool, Tool};
    let join = Tool::Constraint(ConstraintTool::Coincident);
    let mut wrong = Vec::new();
    let befores: [&[(Tool, f64)]; 5] = [&[(join, 15.0)], &[(join, 0.0)], &[(Tool::Dimension, 14.0)], &[(Tool::Dimension, 14.0), (join, 0.0)], &[(join, 15.0), (join, 0.0)]];
    for (case, before) in befores.into_iter().enumerate() {
        let (window, view) = part_studio_from(cx, &format!("edge-middle-undone-{case}"), Some(start.clone()));
        wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid) && !view.read(cx).ui_busy());
        let vp = cx.update(|cx| view.read(cx).viewport.clone());
        vp.update(cx, |vp, cx| {
            let size = vp.size();
            vp.camera.set_view(noshape_render::StandardView::Top);
            vp.camera.fit_sphere(glam::DVec3::new(0.0, 0.015, 0.005), 0.060, size.x / size.y);
            vp.request_frame(cx);
        });
        draw(cx, window);
        let pointer = Pointer::new(cx, window, &view);
        let at = |cx: &mut TestAppContext, x: f64, y: f64| cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(x, y, 0.005)).unwrap());
        let face = at(cx, 0.003, 0.006);
        pointer.move_to(cx, &view, face);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            v.selection = v.hover.clone().into_iter().collect();
            v.start_feature("sketch", w, cx);
        })).unwrap();
        draw(cx, window);
        wait_until(cx, window, |cx| view.read(cx).sketch.is_some() && !view.read(cx).ui_busy());
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            v.with_sketch(cx, |_, data| data.sketch.add_point(DVec2::new(0.007, 0.009)));
            v.regen_sync(w, cx);
        })).unwrap();
        pointer.frames(cx, &view);
        let (own, middle, clear) = (at(cx, 0.007, 0.009), at(cx, 0.0, 0.0), at(cx, 0.024, -0.006));
        let state = |cx: &mut TestAppContext, what: &str| {
            cx.update(|cx| {
                let v = view.read(cx);
                let d = v.sketch_data(cx).unwrap();
                let hidden: Vec<_> = d.sketch.entities().filter(|e| e.reference_only).map(|e| (e.id.0, e.kind(), d.external_refs.get(&e.id.0).is_some_and(|r| matches!(r, Reference::Implicit { .. })))).collect();
                format!("{what}: hidden {hidden:?}, {} constraints, hover {:?}, sketch hover {:?}", d.sketch.constraints().count(), v.hover, v.sketch.as_ref().and_then(|e| e.hover))
            })
        };
        let pick = |cx: &mut TestAppContext, tool: Tool, off: f64| {
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(tool, w, cx))).unwrap();
            draw(cx, window);
            pointer.move_to(cx, &view, own);
            pointer.click(cx, &view, own);
            let to = middle + DVec2::new(-off, 0.5);
            pointer.move_to(cx, &view, to);
            let s = state(cx, &format!("{tool:?} {off} px"));
            pointer.click(cx, &view, to);
            s
        };
        let keys = |cx: &mut TestAppContext, k: &str| {
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes(k);
            draw(cx, window);
            pointer.frames(cx, &view);
        };
        for &(tool, off) in before {
            pick(cx, tool, off);
            if tool == Tool::Dimension {
                pointer.move_to(cx, &view, clear);
                pointer.click(cx, &view, clear);
                keys(cx, "enter");
            }
            keys(cx, "escape");
            keys(cx, "secondary-z");
            let left = state(cx, "undone");
            if !left.contains("hidden []") {
                wrong.push(left);
            }
        }
        let lit = pick(cx, join, 6.0);
        let (joined, on_middle) = cx.update(|cx| {
            let d = view.read(cx).sketch_data(cx).unwrap();
            let uses = |r: &Reference| matches!(r, Reference::Implicit { .. });
            (d.sketch.constraints().count(), d.sketch.constraints().any(|c| c.kind.entities().iter().any(|e| d.external_refs.get(&e.0).is_some_and(uses))))
        });
        if joined != 1 || !on_middle {
            wrong.push(format!("after {before:?}: {joined} constraints, on the middle {on_middle}; {lit}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Live hm1223-userflow6 s189, live2 hm1223-edgemid: in a sketch the Dimension, Coincident and Midpoint tools on a part
/// edge, straight or an arc, take its midpoint as a point up to 8 px from it (9.5 px to the left or up), the edge itself elsewhere.
#[gpui::test]
fn sketch_tools_take_a_part_edges_midpoint_as_a_point(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "dim-edge-midpoint", Some(starts["maker-plate"].clone()));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid) && !view.read(cx).ui_busy());
    let vp = cx.update(|cx| view.read(cx).viewport.clone());
    vp.update(cx, |vp, cx| {
        let size = vp.size();
        vp.camera.set_view(noshape_render::StandardView::Top);
        vp.camera.fit_sphere(glam::DVec3::new(0.030, 0.020, 0.005), 0.040, size.x / size.y);
        vp.request_frame(cx);
    });
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    let at = |cx: &mut TestAppContext, x: f64, y: f64| cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(x, y, 0.010)).unwrap());
    let middle = at(cx, 0.030, 0.020);
    pointer.move_to(cx, &view, middle);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.selection = v.hover.clone().into_iter().collect();
        v.start_feature("sketch", w, cx);
    })).unwrap();
    draw(cx, window);
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some() && !view.read(cx).ui_busy());
    use crate::sketch_mode::{ConstraintTool, Tool};
    let r = 0.008;
    let arc = |px: f64, cx: &mut TestAppContext| {
        let per_px = cx.update(|cx| view.read(cx).viewport.read(cx).camera.world_per_pixel(view.read(cx).viewport.read(cx).size().y));
        let a = 225f64.to_radians() + px * per_px / r;
        DVec2::new(r + r * a.cos(), r + r * a.sin())
    };
    let (arc_mid, arc_near, arc_far) = (arc(0.0, cx), arc(6.0, cx), arc(16.0, cx));
    let line_mid = DVec2::new(0.030, 0.0);
    let per_px = cx.update(|cx| view.read(cx).viewport.read(cx).camera.world_per_pixel(view.read(cx).viewport.read(cx).size().y));
    let (line_near, line_far) = (line_mid + DVec2::X * 6.0 * per_px, DVec2::new(0.036, 0.0));
    // The middle's reach along the edge (live2 hm1223-edgemid, hm1224-edgemidp).
    let (line_last, line_past) = (line_mid + DVec2::X * 8.0 * per_px, line_mid + DVec2::X * 10.5 * per_px);
    let tools = [Tool::Dimension, Tool::Constraint(ConstraintTool::Coincident), Tool::Constraint(ConstraintTool::Midpoint)];
    // The edge first: picked once, it leaves its middle to the next tool (live2 hm1223-edgemid s392: 6 px from it).
    let edge_first = tools.map(|t| [(t, line_far, None), (t, line_near, Some(line_mid))]);
    let each = tools.map(|t| [(t, line_mid, Some(line_mid)), (t, line_last, Some(line_mid)), (t, line_past, None), (t, line_far, None), (t, arc_mid, Some(arc_mid)), (t, arc_near, Some(arc_mid)), (t, arc_far, None)]);
    for (tool, q, point) in edge_first.into_iter().flatten().chain(each.into_iter().flatten()) {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(tool, w, cx))).unwrap();
        draw(cx, window);
        let p = at(cx, q.x, q.y);
        pointer.move_to(cx, &view, p);
        pointer.click(cx, &view, p);
        let picks: Vec<Option<DVec2>> = cx.update(|cx| {
            let v = view.read(cx);
            let d = v.sketch_data(cx).unwrap();
            v.sketch.as_ref().unwrap().tool_picks().iter().map(|e| d.sketch.point(*e)).collect()
        });
        let same = match (picks.as_slice(), point) {
            ([Some(p)], Some(m)) => p.distance(m) < 1e-5,
            ([None], None) => true,
            _ => false,
        };
        assert!(same, "{tool:?} at {q:?}: {picks:?}, not {point:?}");
        // Its feature's row lights, by the midpoint as by the edge (live hm1223-userflow6 s189).
        let lit = cx.update(|cx| view.read(cx).related_features(cx).into_iter().collect::<Vec<_>>());
        let edge_of = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().position(|f| lit == [f.id]));
        assert!(edge_of.is_some_and(|i| i > 0), "{tool:?} at {q:?} lights {lit:?}");
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
    }
    // Midpoint with the sketch's own point first (live2 hm1223-edgemid2): the edge's middle 6 px off is a second point,
    // no constraint; the arc 16 px off its middle takes the point to its middle and stays where it is.
    let own = DVec2::new(0.030, 0.015);
    let click = |cx: &mut TestAppContext, q: DVec2| {
        let p = at(cx, q.x, q.y);
        pointer.move_to(cx, &view, p);
        pointer.click(cx, &view, p);
    };
    let tool = |cx: &mut TestAppContext, t: Tool| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(t, w, cx))).unwrap();
        draw(cx, window);
    };
    let point = |cx: &mut TestAppContext| cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        let p = d.sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Point && !e.external).unwrap().id;
        (d.sketch.point(p).unwrap(), d.sketch.constraints().filter(|c| matches!(c.kind, noshape_sketch::ConstraintKind::Midpoint { .. })).count())
    });
    tool(cx, Tool::Point);
    click(cx, own);
    let (own, _) = point(cx);
    tool(cx, Tool::Constraint(ConstraintTool::Midpoint));
    click(cx, own);
    click(cx, arc_near);
    let picks = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().tool_picks().len());
    let (p, made) = point(cx);
    assert!(picks == 2 && made == 0 && p.distance(own) < 1e-5, "beside the middle: {picks} picks, {made} constraints, the point at {p:?}");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
    tool(cx, Tool::Constraint(ConstraintTool::Midpoint));
    click(cx, own);
    click(cx, arc_far);
    let (p, made) = point(cx);
    assert!(made == 1 && p.distance(arc_mid) < 1e-5, "on the arc: {made} constraints, the point at {p:?}, the middle {arc_mid:?}");
    // Taken back, then beside the middle again (live2 hm1223-edgemid2 s98): two picks as before.
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("secondary-z");
    draw(cx, window);
    let (p, made) = point(cx);
    assert!(made == 0 && p.distance(own) < 1e-5, "undone: {made} constraints, the point at {p:?}");
    tool(cx, Tool::Constraint(ConstraintTool::Midpoint));
    click(cx, own);
    click(cx, arc_near);
    let picks = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().tool_picks().len());
    let (p, made) = point(cx);
    assert!(picks == 2 && made == 0 && p.distance(own) < 1e-5, "beside the middle after an undo: {picks} picks, {made} constraints, the point at {p:?}");
}

/// A 60 x 40 x 10 mm plate, `under` the Top plane or on it, with its corner on the Origin rounded by `radius` mm, and
/// Sketch 2 on Top open with a circle about (40, -20): live2 hm1229-dim-origincorner*'s case turned half round.
fn plate_with_a_round_corner_on_the_origin(cx: &mut TestAppContext, radius: f64, under: bool) -> (AnyWindowHandle, Entity<PartStudioView>, Pointer) {
    plate_by_the_origin(cx, 0.0, Some(radius), under)
}

/// The same plate with its corner `left` mm left of the Origin, sharp without a `radius`.
fn plate_by_the_origin(cx: &mut TestAppContext, left: f64, radius: Option<f64>, under: bool) -> (AnyWindowHandle, Entity<PartStudioView>, Pointer) {
    let mut features = vec![
        serde_json::json!({ "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[-left, 0], [60.0 - left, 40]] }] }),
        serde_json::json!({ "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "oppositeDirection": under, "operationType": "NEW" } }),
    ];
    if let Some(radius) = radius {
        let edge = format!("edge through [{}, 0, {}]", -left, if under { -5 } else { 5 });
        features.push(serde_json::json!({ "type": "fillet", "name": "Fillet 1", "params": { "entities": [edge], "radius": format!("{radius} mm") } }));
    }
    features.push(serde_json::json!({ "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "circle": [[40, -20], [46, -20]] }] }));
    let start = serde_json::json!({ "units": "mm", "features": features });
    let (window, view) = part_studio_from(cx, &format!("plate-by-the-origin-{left}-{radius:?}-{under}"), Some(start));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid) && !view.read(cx).ui_busy());
    let sketch = cx.update(|cx| view.read(cx).display.sketches.iter().find(|s| s.name == "Sketch 2").map(|s| s.feature)).expect("Sketch 2");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(sketch, w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some() && !view.read(cx).ui_busy());
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    (window, view, pointer)
}

/// The plate from above at `px_per_mm`, or `turned` out of it, the Origin `part` of a pixel right of and below a whole one.
fn look_at_the_round_corner(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>, pointer: &Pointer, px_per_mm: f64, turned: bool, part: DVec2) {
    let vp = cx.update(|cx| view.read(cx).viewport.clone());
    vp.update(cx, |vp, cx| {
        let size = vp.size();
        let middle = glam::DVec3::new(0.020, 0.020, 0.005);
        vp.camera.set_view(noshape_render::StandardView::Top);
        vp.camera.fit_sphere(middle, 0.100, size.x / size.y);
        let scale = vp.camera.world_per_pixel(size.y) * 1e3 * px_per_mm;
        vp.camera.fit_sphere(middle, 0.100 / scale, size.x / size.y);
        if turned {
            vp.camera.orbit(DVec2::new(60.0, -50.0), size.y);
        }
        let at = vp.project(glam::DVec3::ZERO).unwrap();
        vp.camera.pan(at.floor() + part - at, size.y);
        vp.request_frame(cx);
    });
    draw(cx, window);
    pointer.frames(cx, view);
}

/// What one Dimension click at `to` takes, in mm in the sketch, and what is lit there: after a quick move from `from`, a
/// `slow` one over the last 24 px, a `walk` all the way, or before the hover is back.
fn dimension_click(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>, pointer: &Pointer, from: DVec2, to: DVec2, way: &str) -> (Vec<Option<DVec2>>, Option<Reference>, String) {
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(crate::sketch_mode::Tool::Dimension, w, cx))).unwrap();
    draw(cx, window);
    pointer.move_to(cx, view, from);
    if way == "no hover yet" {
        let win = pointer.window_point(cx, to);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(win, None, Modifiers::default());
    } else if way == "walk" {
        pointer.walk(cx, view, from, to);
    } else {
        let back = (from - to).normalize();
        for step in (0..=if way == "slow" { 8 } else { 0 }).rev() {
            pointer.move_to(cx, view, to + back * 3.0 * f64::from(step));
        }
    }
    let (lit, state) = cx.update(|cx| {
        let v = view.read(cx);
        (v.hover.clone(), format!("pointer {:?} in {to:?}, pick {:?}, armed {}", v.ui.pointer, v.ui.hover_pick.as_ref().map(|t| t.kind), v.ui.midpoint_armed.is_some()))
    });
    pointer.click(cx, view, to);
    let picks = cx.update(|cx| {
        let v = view.read(cx);
        let d = v.sketch_data(cx).unwrap();
        v.sketch.as_ref().unwrap().tool_picks().iter().map(|e| d.sketch.point(*e).map(|q| q * 1e3)).collect()
    });
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
    draw(cx, window);
    (picks, lit, state)
}

/// DECISIONS DIM-ORIGIN-WINS-UNDER-POINTER: with the middle or an end of a round edge beside the Origin, Dimension takes the
/// one the pointer is nearest to, whichever way it came, at any zoom, turned, and anywhere in a pixel; what is lit is what
/// the click takes. 8 mm at 3.255 px a mm is hm1223-userflow6 s418: the middle 10.8 px from the Origin; at 9.05, 30 px.
#[gpui::test]
fn dimension_beside_the_origin_takes_the_point_nearest_the_pointer(cx: &mut TestAppContext) {
    if !in_classics_view_in_both_looks(module_path!(), "dimension_beside_the_origin_takes_the_point_nearest_the_pointer") {
        return;
    }
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (mut wrong, mut clicks) = (Vec::new(), 0);
    for (radius, turned, zooms) in [(2.0, false, vec![1.5, 2.9]), (3.0, false, vec![2.5, 3.43, 5.15]), (4.0, true, vec![2.6, 3.43]), (8.0, false, vec![1.71, 3.255, 3.612, 9.05])] {
        let (window, view, pointer) = plate_with_a_round_corner_on_the_origin(cx, radius, turned);
        let middle = DVec2::splat(radius - radius / 2f64.sqrt());
        let end = DVec2::new(radius, 0.0);
        for px_per_mm in zooms {
            for (n, part) in [DVec2::ZERO, DVec2::new(0.5, 0.25), DVec2::new(0.25, 0.97), DVec2::new(0.97, 0.5)].into_iter().enumerate() {
                look_at_the_round_corner(cx, window, &view, &pointer, px_per_mm, turned, part);
                let px_at = |mm: DVec2| cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(mm.x * 1e-3, mm.y * 1e-3, 0.0)).unwrap());
                let near = (5.15 / px_per_mm).min(1.0);
                let (origin, across, outside) = (px_at(DVec2::ZERO), px_at(DVec2::new(20.0, 60.0) * near), px_at(DVec2::splat(-20.0) * near));
                let circle = px_at(DVec2::new(40.0, -20.0) * near);
                let other = if radius < 3.0 { end } else { middle };
                let other_px = px_at(other);
                let apart = other_px.distance(origin);
                let mut cases = Vec::new();
                assert!(apart > 2.9, "R{radius} at {px_per_mm}: {apart} px apart");
                cases.push((across, origin.floor(), "quick", DVec2::ZERO));
                cases.push((outside, origin.floor(), "no hover yet", DVec2::ZERO));
                cases.push((across, other_px, "quick", other));
                if n == 0 {
                    cases.push((other_px, origin, "quick", DVec2::ZERO));
                    cases.push((origin, other_px, "quick", other));
                    for (from, way) in [(circle, "walk"), (across, "walk"), (across, "slow"), (across, "no hover yet"), (outside, "slow"), (outside, "quick"), (outside, "no hover yet")] {
                        cases.push((from, origin, way, DVec2::ZERO));
                        cases.push((from, other_px, way, other));
                    }
                }
                for (from, to, way, want) in cases {
                    clicks += 1;
                    let (picks, lit, state) = dimension_click(cx, window, &view, &pointer, from, to, way);
                    let taken = matches!(picks.as_slice(), [Some(q)] if q.distance(want) < 0.01);
                    let lit_right = match &lit {
                        Some(Reference::Origin) => want == DVec2::ZERO,
                        Some(Reference::Vertex(_)) => want == end,
                        Some(Reference::Implicit { .. }) => want == middle,
                        _ => false,
                    };
                    if !taken || (way != "no hover yet" && !lit_right) {
                        wrong.push(format!("R{radius} at {px_per_mm}, {part}, {way} from {from:.0}, {apart:.1} px apart: {picks:?}, not {want:?}, {state}, lit {lit:?}"));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} of {clicks}: {wrong:#?}", wrong.len());
}

/// The Origin on a straight part edge, from the plate and from the empty side: the edge's middle 8 px along it, the Origin
/// or that middle, the one pointed at; the middle far away, the edge itself is lit and taken there.
#[gpui::test]
fn dimension_beside_the_origin_takes_it_on_a_straight_edge(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let mut wrong = Vec::new();
    for middle in [2.4, 20.0] {
        let (window, view, pointer) = plate_by_the_origin(cx, 30.0 - middle, None, false);
        look_at_the_round_corner(cx, window, &view, &pointer, 3.43, false, DVec2::new(0.5, 0.25));
        let px_at = |mm: DVec2| cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(mm.x * 1e-3, mm.y * 1e-3, 0.0)).unwrap());
        let far = middle > 10.0;
        let middle = DVec2::new(middle, 0.0);
        let (origin, middle_px, across, outside) = (px_at(DVec2::ZERO), px_at(middle), px_at(DVec2::new(8.0, 30.0)), px_at(DVec2::splat(-20.0)));
        for from in [across, outside, middle_px] {
            for way in ["slow", "quick", "walk", "no hover yet"] {
                for (to, want) in [(origin, DVec2::ZERO), (middle_px, middle)] {
                    if from == to {
                        continue;
                    }
                    let (picks, lit, state) = dimension_click(cx, window, &view, &pointer, from, to, way);
                    if far && to == origin {
                        let lit_right = way == "no hover yet" || matches!(lit, Some(Reference::Edge(_)));
                        if !lit_right || !matches!(picks.as_slice(), [None]) {
                            wrong.push(format!("{way} from {from:.0}: {picks:?}, not the edge, {state}, lit {lit:?}"));
                        }
                        continue;
                    }
                    let lit_right = way == "no hover yet" || matches!(lit, Some(Reference::Origin)) == (want == DVec2::ZERO);
                    if !lit_right || !matches!(picks.as_slice(), [Some(q)] if q.distance(want) < 0.01) {
                        wrong.push(format!("{way} from {from:.0}: {picks:?}, not {want:?}, {state}, lit {lit:?}"));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A point of the sketch lying on the Origin, an 8 mm round edge's middle 10.8 px away: the same is lit and taken whichever
/// way the pointer came, as from the empty side, where no edge is on the way.
#[gpui::test]
fn dimension_beside_the_origin_keeps_a_sketch_point_lying_on_it(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, pointer) = plate_with_a_round_corner_on_the_origin(cx, 8.0, false);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.with_sketch(cx, |_, data| { data.sketch.add_point(DVec2::ZERO); });
        v.regen_sync(w, cx);
    })).unwrap();
    look_at_the_round_corner(cx, window, &view, &pointer, 3.255, false, DVec2::new(0.5, 0.25));
    let px_at = |mm: DVec2| cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(mm.x * 1e-3, mm.y * 1e-3, 0.0)).unwrap());
    let (origin, across, outside, middle) = (px_at(DVec2::ZERO), px_at(DVec2::new(20.0, 60.0)), px_at(DVec2::splat(-20.0)), px_at(DVec2::splat(8.0 - 8.0 / 2f64.sqrt())));
    let taken: Vec<_> = [(outside, "slow"), (outside, "quick"), (across, "slow"), (across, "quick"), (middle, "slow"), (middle, "quick")]
        .map(|(from, way)| {
            // What Escape let go of stays dark until something else is under the pointer.
            pointer.move_to(cx, &view, outside);
            dimension_click(cx, window, &view, &pointer, from, origin, way)
        })
        .into_iter()
        .map(|(picks, lit, _)| (picks, lit))
        .collect();
    assert!(matches!(taken[0].0.as_slice(), [Some(q)] if q.length() < 0.01), "{:?}", taken[0]);
    assert!(taken.iter().all(|t| *t == taken[0]), "{taken:#?}");
}

/// qa's case of the same ticket: a circle about (40, -20) dimensioned to the Origin, the text below them. It was 40.879 mm
/// at R3, to the round edge's middle, and 42 at R2, to its end; with the pointer on an R3 or R4 edge's middle it goes there.
/// Walked there from the circle it was 42.343 mm at R8, the middle 12 px away; jumped there it was right.
#[gpui::test]
fn a_dimension_to_the_origin_is_right_with_a_round_edges_middle_beside_it(cx: &mut TestAppContext) {
    use crate::sketch_mode::Tool;
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let mut values = Vec::new();
    let jumped = [(2.0, false), (3.0, false), (3.0, true), (4.0, false), (4.0, true)].map(|(r, on)| (r, on, false));
    for (radius, on_middle, walked) in jumped.into_iter().chain([5.0, 8.0, 12.0, 20.0].map(|r| (r, false, true))) {
        let off = radius - radius / 2f64.sqrt();
        let (target, want) = if on_middle { (DVec2::splat(off), 40.0 - off) } else { (DVec2::ZERO, 40.0) };
        let (window, view, pointer) = plate_with_a_round_corner_on_the_origin(cx, radius, false);
        look_at_the_round_corner(cx, window, &view, &pointer, if walked { 3.612 } else { 3.43 }, false, DVec2::splat(0.5));
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Dimension, w, cx))).unwrap();
        draw(cx, window);
        let mut from = None;
        for at in [DVec2::new(40.0, -20.0), target, DVec2::new(20.0, -34.0)] {
            let p = cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(at.x * 1e-3, at.y * 1e-3, 0.0)).unwrap());
            match from.replace(p).filter(|_| walked) {
                Some(from) => pointer.walk(cx, &view, from, p),
                None => pointer.move_to(cx, &view, p),
            }
            pointer.click(cx, &view, p);
        }
        let made: Vec<f64> = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.constraints().filter_map(|c| c.kind.value()).map(|v| (v * 1e6).round() / 1e3).collect());
        values.push((radius, walked, want, made));
    }
    assert!(values.iter().all(|(_, _, want, made)| matches!(made.as_slice(), [v] if (v - want).abs() < 0.0015)), "{values:?}");
}

/// Live2 hm1224-edgemidp s73 (two takes), hm1223-edgemid2 s108: Midpoint, the sketch's own point first, then a straight part
/// edge whose middle lies on the Origin: on the middle and up to 6 px beside it a second point, no constraint.
#[gpui::test]
fn midpoint_on_an_edges_middle_over_the_origin_waits_for_a_third_point(cx: &mut TestAppContext) {
    midpoint_over_the_origin(cx, "midpoint-over-origin", serde_json::json!([{ "corner_rectangle": [[-19.9, 0.14], [20.18, 20.0]] }]));
}

/// The takes' own part: a half disc, its straight edge over the Origin.
#[gpui::test]
fn midpoint_on_a_half_discs_edge_over_the_origin_waits_for_a_third_point(cx: &mut TestAppContext) {
    midpoint_over_the_origin(cx, "midpoint-half-disc", serde_json::json!([{ "line": [[-19.9, 0.14], [20.18, 0.14]] }, { "three_point_arc": [[-19.9, 0.14], [20.18, 0.14], [0.2, 20.1]] }]));
}

fn midpoint_over_the_origin(cx: &mut TestAppContext, name: &str, shapes: serde_json::Value) {
    use crate::sketch_mode::{ConstraintTool, Tool};
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": shapes },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "5 mm", "operationType": "NEW" } },
    ] });
    let (window, view) = part_studio_from(cx, name, Some(start));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid) && !view.read(cx).ui_busy());
    let vp = cx.update(|cx| view.read(cx).viewport.clone());
    vp.update(cx, |vp, cx| {
        let size = vp.size();
        vp.camera.set_view(noshape_render::StandardView::Top);
        vp.camera.fit_sphere(glam::DVec3::new(0.0, 0.010, 0.005), 0.040, size.x / size.y);
        vp.request_frame(cx);
    });
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    let at = |cx: &mut TestAppContext, q: DVec2| cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(q.x, q.y, 0.005)).unwrap());
    let face = at(cx, DVec2::new(0.010, 0.012));
    pointer.move_to(cx, &view, face);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.selection = v.hover.clone().into_iter().collect();
        v.start_feature("sketch", w, cx);
    })).unwrap();
    draw(cx, window);
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some() && !view.read(cx).ui_busy());
    let click = |cx: &mut TestAppContext, q: DVec2| {
        let p = at(cx, q);
        pointer.move_to(cx, &view, p);
        pointer.click(cx, &view, p);
    };
    let tool = |cx: &mut TestAppContext, t: Tool| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(t, w, cx))).unwrap();
        draw(cx, window);
    };
    let own = DVec2::new(-0.012, 0.006);
    tool(cx, Tool::Point);
    click(cx, own);
    let state = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        let d = v.sketch_data(cx).unwrap();
        let p = d.sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Point && !e.external).unwrap().id;
        (v.sketch.as_ref().unwrap().tool_picks().len(), d.sketch.constraints().count(), d.sketch.point(p).unwrap())
    });
    let own = state(cx).2;
    let per_px = cx.update(|cx| view.read(cx).viewport.read(cx).camera.world_per_pixel(view.read(cx).viewport.read(cx).size().y));
    let mut wrong = Vec::new();
    for (off, steps) in [(0.0, 1), (0.0, 5), (2.0, 5), (6.0, 1), (6.0, 5), (8.0, 1)] {
        tool(cx, Tool::Constraint(ConstraintTool::Midpoint));
        click(cx, own);
        let end = DVec2::new(0.00014 + off * per_px, 0.00014);
        for k in 1..=steps {
            let p = at(cx, own.lerp(end, k as f64 / steps as f64)).floor();
            pointer.move_to(cx, &view, p);
        }
        let rest = at(cx, end).floor();
        cx.executor().advance_clock(std::time::Duration::from_millis(600));
        cx.run_until_parked();
        pointer.move_to(cx, &view, rest);
        let hover = cx.update(|cx| view.read(cx).hover.clone());
        pointer.click(cx, &view, rest);
        let got = state(cx);
        if (got.0, got.1) != (2, 0) || got.2.distance(own) > 1e-6 {
            wrong.push(format!("{off} px in {steps}: {got:?}, hover {hover:?}"));
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("secondary-z");
        }
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
        draw(cx, window);
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Live hm1223-edgemid s162/s178, hm1224-edgemidp and hm1224-edgemid2 (two takes each): with Dimension a click along a part
/// edge takes its middle up to 9.5 px to the left or up of it and 8 px to the right or down, the edge from 10 and 8.5 px on, on
/// a straight edge and on an arc.
#[gpui::test]
fn the_dimension_tool_takes_an_edges_middle_from_close_by(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "dim-edge-midpoint-reach", Some(starts["maker-plate"].clone()));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid) && !view.read(cx).ui_busy());
    let vp = cx.update(|cx| view.read(cx).viewport.clone());
    vp.update(cx, |vp, cx| {
        let size = vp.size();
        vp.camera.set_view(noshape_render::StandardView::Top);
        vp.camera.fit_sphere(glam::DVec3::new(0.030, 0.020, 0.005), 0.040, size.x / size.y);
        vp.request_frame(cx);
    });
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    let at = |cx: &mut TestAppContext, x: f64, y: f64| cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(x, y, 0.010)).unwrap());
    let middle = at(cx, 0.030, 0.020);
    pointer.move_to(cx, &view, middle);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.selection = v.hover.clone().into_iter().collect();
        v.start_feature("sketch", w, cx);
    })).unwrap();
    draw(cx, window);
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some() && !view.read(cx).ui_busy());
    use crate::sketch_mode::Tool;
    let tool = |cx: &mut TestAppContext, t: Tool| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(t, w, cx))).unwrap();
        draw(cx, window);
    };
    let click = |cx: &mut TestAppContext, p: DVec2| {
        pointer.move_to(cx, &view, p);
        pointer.click(cx, &view, p);
    };
    let keys = |cx: &mut TestAppContext, k: &str| {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes(k);
        draw(cx, window);
    };
    tool(cx, Tool::Point);
    let own = at(cx, 0.036, 0.012);
    click(cx, own);
    keys(cx, "escape");
    // The plate's front edge, and its R8 corner at the front right.
    let line = |t: f64| DVec2::new(0.030 + 0.020 * t, 0.0);
    let arc = |t: f64| DVec2::new(0.052, 0.008) + DVec2::from_angle((t - 1.0) * std::f64::consts::FRAC_PI_4) * 0.008;
    let edges: [(&str, &dyn Fn(f64) -> DVec2); 2] = [("line", &line), ("arc", &arc)];
    let mut wrong = Vec::new();
    for (name, along) in edges {
        let middle = along(0.0);
        let mid = at(cx, middle.x, middle.y);
        for px in [0.0, 6.0, 8.0, 8.5, 9.0, 9.5, 10.5, 14.0, -6.0, -8.0, -8.5, -9.0, -9.5, -10.0, -10.5] {
            // The place on the edge that far from the middle, across or down, whichever is more.
            let (mut near, mut far) = (0.0, 0.95_f64.copysign(px));
            for _ in 0..40 {
                let t = (near + far) / 2.0;
                let q = along(t);
                if (at(cx, q.x, q.y) - mid).abs().max_element() < px.abs() { near = t } else { far = t }
            }
            let q = along(near);
            let p = at(cx, q.x, q.y);
            tool(cx, Tool::Dimension);
            click(cx, own);
            click(cx, p);
            let (picks, took) = cx.update(|cx| {
                let v = view.read(cx);
                let d = v.sketch_data(cx).unwrap();
                let picks = v.sketch.as_ref().unwrap().tool_picks();
                (picks.len(), picks.last().is_some_and(|e| d.sketch.point(*e).is_some_and(|q| q.distance(middle) < 1e-5)))
            });
            let off = p - mid;
            let near = off.min_element() > -9.75 && off.max_element() < 8.25;
            if picks != 2 || took != near {
                wrong.push((name, px, picks, took));
            }
            click(cx, own + DVec2::new(60.0, -40.0));
            keys(cx, "enter");
            keys(cx, "escape");
            keys(cx, "secondary-z");
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// Live2 hm1224-edgecoin (two takes): in a sketch on a half-round plate's face with no tool on, a click along the straight edge
/// or the round one selects its middle up to 9.5 px to the left of it, the edge from 10 px on: in a fresh sketch, after
/// the edges were picked with a tool that was left with Escape, and once the sketch's plane was undone and picked again.
#[gpui::test]
fn a_click_with_no_tool_takes_a_part_edges_middle_or_the_edge(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "line": [[-20, 0], [20, 0]] }, { "three_point_arc": [[-20, 0], [20, 0], [0, 20]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "5 mm", "operationType": "NEW" } },
    ] });
    let (window, view) = part_studio_from(cx, "no-tool-edge-middle", Some(start));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid) && !view.read(cx).ui_busy());
    let vp = cx.update(|cx| view.read(cx).viewport.clone());
    vp.update(cx, |vp, cx| {
        let size = vp.size();
        vp.camera.set_view(noshape_render::StandardView::Top);
        vp.camera.fit_sphere(glam::DVec3::new(0.0, 0.010, 0.005), 0.040, size.x / size.y);
        vp.request_frame(cx);
    });
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    let at = |cx: &mut TestAppContext, x: f64, y: f64| cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(x, y, 0.005)).unwrap());
    let face = at(cx, 0.007, 0.009);
    pointer.move_to(cx, &view, face);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.selection = v.hover.clone().into_iter().collect();
        v.start_feature("sketch", w, cx);
    })).unwrap();
    draw(cx, window);
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some() && !view.read(cx).ui_busy());
    let mut wrong = Vec::new();
    let keys = |cx: &mut TestAppContext, k: &str| {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes(k);
        draw(cx, window);
    };
    for case in ["fresh", "picked before", "plane again"] {
        if case == "picked before" {
            for p in [at(cx, -0.002, 0.0), at(cx, -0.012, 0.0), at(cx, -0.002, 0.0199), at(cx, -0.012, 0.016)] {
                use crate::sketch_mode::{ConstraintTool, Tool};
                cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Constraint(ConstraintTool::Midpoint), w, cx))).unwrap();
                draw(cx, window);
                pointer.move_to(cx, &view, p);
                pointer.click(cx, &view, p);
                keys(cx, "escape");
            }
        }
        if case == "plane again" {
            keys(cx, "secondary-z");
            pointer.move_to(cx, &view, face);
            pointer.click(cx, &view, face);
            wait_until(cx, window, |cx| view.read(cx).sketch.is_some() && !view.read(cx).ui_busy());
        }
        for (name, y) in [("line", 0.0), ("arc", 0.020)] {
            for px in [-8.0, -9.0, -9.5, -10.5, -11.5] {
                let x = 0.020 * px / (at(cx, 0.020, 0.0) - at(cx, 0.0, 0.0)).x;
                let p = at(cx, x, if y > 0.0 { (0.020_f64.powi(2) - x * x).sqrt() } else { 0.0 });
                pointer.move_to(cx, &view, p);
                let lit = cx.update(|cx| view.read(cx).hover.clone());
                pointer.click(cx, &view, p);
                let (took, own) = cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| (ed.model_selection.clone(), ed.selection.clone())).unwrap());
                let right = match took.as_slice() {
                    [Reference::Implicit { .. }] => px > -9.75,
                    [Reference::Edge(_)] => px < -9.75,
                    _ => false,
                };
                if !right {
                    wrong.push(format!("{case}, {name} {px}: {own:?} and {took:?} taken, {lit:?} lit").chars().take(260).collect::<String>());
                }
                cx.update(|cx| view.update(cx, |v, _| {
                    let ed = v.sketch.as_mut().unwrap();
                    ed.model_selection.clear();
                    ed.selection.clear();
                }));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Live B357 dov357-origin-first (psui REQUESTS DIM-ORIGIN-VERTEX): in a sketch on the block's top face, the Dimension
/// tool on the corner that sits on the sketch origin takes the x edge (readout Length 40), not the y edge or the vertex.
#[gpui::test]
fn the_dimension_tool_on_the_origin_corner_takes_the_x_edge(cx: &mut TestAppContext) {
    if !in_classics_view_in_both_looks(module_path!(), "the_dimension_tool_on_the_origin_corner_takes_the_x_edge") {
        return;
    }
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "origin-corner-dim", Some(starts["block"].clone()));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid) && !view.read(cx).ui_busy());
    let vp = cx.update(|cx| view.read(cx).viewport.clone());
    vp.update(cx, |vp, cx| {
        let size = vp.size();
        vp.camera.set_view(noshape_render::StandardView::Top);
        vp.camera.fit_sphere(glam::DVec3::new(0.020, 0.015, 0.005), 0.040, size.x / size.y);
        vp.request_frame(cx);
    });
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    let at = |cx: &mut TestAppContext, p: glam::DVec3| cx.update(|cx| view.read(cx).viewport.read(cx).project(p).unwrap());
    let middle = at(cx, glam::DVec3::new(0.020, 0.015, 0.010));
    pointer.move_to(cx, &view, middle);
    let top = cx.update(|cx| view.read(cx).hover.clone());
    assert!(matches!(top, Some(Reference::Face(_))), "the top face under the middle, got {top:?}");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.selection = vec![top.clone().unwrap()];
        v.start_feature("sketch", w, cx);
    })).unwrap();
    draw(cx, window);
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some() && !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(crate::sketch_mode::Tool::Dimension, w, cx))).unwrap();
    draw(cx, window);
    let along = |cx: &mut TestAppContext, r: &Reference| cx.update(|cx| {
        let v = view.read(cx);
        let body = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        body.edge_refs.iter().zip(&body.mesh.edges).find(|(e, _)| *e == r).map(|(_, pl)| glam::Vec3::from(*pl.last().unwrap()) - glam::Vec3::from(pl[0]))
    });
    let corner = at(cx, glam::DVec3::new(0.0, 0.0, 0.010));
    let mut wrong = Vec::new();
    for off in [DVec2::ZERO, DVec2::new(1.0, -1.0)] {
        pointer.move_to(cx, &view, corner + off);
        let hover = cx.update(|cx| view.read(cx).hover.clone());
        let dir = match &hover {
            Some(r @ Reference::Edge(_)) => along(cx, r),
            _ => None,
        };
        if !dir.is_some_and(|d| d.y.abs() < 1e-6 && (d.x.abs() - 0.040).abs() < 1e-5) {
            wrong.push(format!("{off} px from the origin corner: {hover:?} along {dir:?}"));
        }
    }
    assert!(wrong.is_empty(), "the x edge, as live's Length 40:\n{}", wrong.join("\n"));
}


/// Live B363 hs363-*-field (the block, f): what lights under the top face, the top front edge's middle and the vertex
/// (40, 0, 10) with each dialog's first field active. Fillet: the vertex lights the vertical edge under it; Plane: the
/// vertex as a point; Shell's Faces to remove: a face for each; Transform's parts: Part 1 for each, the edge's middle
/// too; Extrude on Surface (Sketch curves to extrude): nothing.
#[gpui::test]
fn what_lights_under_each_dialogs_first_field_as_live(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let kind = |r: &Reference| match r {
        Reference::Face(_) => "face",
        Reference::Edge(e) if !format!("{e:?}").contains("Cap") => "vertical edge",
        Reference::Edge(_) => "edge",
        Reference::Vertex(_) => "vertex",
        Reference::Implicit { .. } => "point",
        Reference::Body(_) => "part",
        _ => "other",
    };
    let mut got = Vec::new();
    for feature in ["fillet", "cPlane", "shell", "transform", "extrude"] {
        let (window, view) = part_studio_from(cx, &format!("hs363-{feature}"), Some(starts["block"].clone()));
        wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid) && !view.read(cx).ui_busy());
        cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, cx| {
            let size = vp.size();
            vp.camera.set_view(noshape_render::StandardView::Isometric);
            vp.camera.fit_sphere(glam::DVec3::new(0.020, 0.015, 0.005), 0.026, size.x / size.y);
            vp.request_frame(cx);
        });
        draw(cx, window);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature(feature, w, cx))).unwrap();
        draw(cx, window);
        wait_until(cx, window, |cx| view.read(cx).edit.is_some() && !view.read(cx).ui_busy());
        if feature == "extrude" {
            let dialog = cx.update(|cx| view.read(cx).edit.as_ref().unwrap().dialog.clone());
            cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| { let fh = gpui::Focusable::focus_handle(d, cx); w.focus(&fh, cx); d.set_value("bodyType", noshape_model::ParamValue::Enum("SURFACE".into()), cx); })).unwrap();
            draw(cx, window);
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        }
        let pointer = Pointer::new(cx, window, &view);
        let mut lit = Vec::new();
        for p in [[20., 15., 10.], [20., 0., 10.], [40., 0., 10.]] {
            let q = cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::from(p) * 1e-3).unwrap());
            pointer.move_to(cx, &view, q + DVec2::new(30.0, 30.0));
            pointer.move_to(cx, &view, q);
            lit.push(cx.update(|cx| view.read(cx).highlighted_hover(cx)).iter().map(kind).collect::<Vec<_>>().join("+"));
        }
        got.push(format!("{feature}: {}", lit.join(", ")));
    }
    assert_eq!(got, [
        "fillet: face, edge, vertical edge",
        "cPlane: face, point, vertex",
        "shell: face, face, face",
        "transform: part, part, part",
        "extrude: , , ",
    ], "(top face, the top front edge's middle, the vertex (40, 0, 10)) lit");
}


/// Live B375 cm375-*: a right-click never changes the selection, and its menu's subject is the selection plus what was
/// clicked: the top face right-clicked with nothing selected stays unselected; with the top face selected the front
/// face right-clicked leaves the one face selected and its menu reads "Add appearance to 2 faces…" without the planar
/// face's creation rows; empty space right-clicked with the face selected opens the face's menu (Clear selection), not
/// the empty one; an edge right-clicked with it, the face-and-edge menu.
#[gpui::test]
fn a_right_click_keeps_the_selection_and_its_menu_takes_it_in(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "rc375", Some(starts["block"].clone()));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid) && !view.read(cx).ui_busy());
    cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, cx| {
        let size = vp.size();
        vp.camera.set_view(noshape_render::StandardView::Isometric);
        vp.camera.fit_sphere(glam::DVec3::new(0.020, 0.015, 0.005), 0.026, size.x / size.y);
        vp.request_frame(cx);
    });
    // (The planes hidden: live's view has empty space round the block.)
    view.update(cx, |v, cx| v.hide_planes(None, cx));
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    let at = |cx: &mut TestAppContext, p: [f64; 3]| cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::from(p) * 1e-3).unwrap());
    let (top, front) = (at(cx, [20., 15., 10.]), at(cx, [20., 0., 5.]));
    let empty = { let size = cx.update(|cx| view.read(cx).viewport.read(cx).size()); DVec2::new(size.x * 0.5, size.y - 25.0) };
    let menu = |cx: &mut TestAppContext, p: DVec2| {
        pointer.move_to(cx, &view, p);
        pointer.right_click(cx, &view, p);
        let rows = cx.update(|cx| view.read(cx).context_menu.as_ref().map(|(_, m, _)| m.read(cx).labels()).unwrap_or_default());
        let sel = cx.update(|cx| view.read(cx).selection.len());
        view.update(cx, |v, cx| v.close_context_menu(cx));
        draw(cx, window);
        (sel, rows.into_iter().filter(|l| l != "———").collect::<Vec<_>>())
    };
    let mut wrong = Vec::new();
    let (sel, rows) = menu(cx, top);
    if sel != 0 || rows.first().map(String::as_str) != Some("Edit Extrude 1…") || rows.iter().any(|r| r == "Clear selection") {
        wrong.push(format!("the top face, nothing selected: selection {sel}, {rows:?}"));
    }
    pointer.move_to(cx, &view, top);
    pointer.click(cx, &view, top);
    let (sel, rows) = menu(cx, front);
    if sel != 1 || !rows.iter().any(|r| r == "Add appearance to 2 faces…") || rows.iter().any(|r| r == "New sketch…" || r == "Export as DXF/DWG…") || !rows.iter().any(|r| r == "Clear selection") {
        wrong.push(format!("the front face, the top face selected: selection {sel}, {rows:?}"));
    }
    let (sel, rows) = menu(cx, empty);
    if sel != 1 || !rows.iter().any(|r| r == "Clear selection") || !rows.iter().any(|r| r == "Add appearance to face…") || rows.iter().any(|r| r == "Show all") {
        wrong.push(format!("empty space, the top face selected: selection {sel}, {rows:?}"));
    }
    // An edge right-clicked with the face selected: the face-and-edge menu (live cm375-edge-face-sel).
    let edge = at(cx, [20., 0., 10.]);
    let (sel, rows) = menu(cx, edge);
    if sel != 1 || !["Section view…", "Zoom to selection", "Add appearance to face…"].iter().all(|x| rows.iter().any(|r| r == x)) {
        wrong.push(format!("the front top edge, the top face selected: selection {sel}, {rows:?}"));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
/// qa FEEL-PICK-FACE-OVER-HIDDEN-EDGE (live pick-matrix-1203 pk-occ-ps-ellipse-back, 0.357 mm a px): a click at (330, -4,
/// 0), the extruded ellipse's bottom edge hidden behind its side face, takes that face; the top ellipse's line is 6.31 px
/// off, out of an edge's reach over its face.
#[gpui::test]
fn a_click_6_3_px_below_an_ellipses_top_edge_takes_its_side_face(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "ellipse-back-pick", Some(starts["measure-matrix"].clone()));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.name == "Part 9") && !view.read(cx).ui_busy());
    cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, cx| {
        let h = vp.size().y;
        vp.camera.target = glam::DVec3::new(0.330, -0.010, 0.005);
        vp.camera.distance = 0.357036e-3 * h * 0.5 / (vp.camera.fov_y * 0.5).tan();
        vp.request_frame(cx);
    });
    draw(cx, window);
    let (at, top) = cx.update(|cx| {
        let vp = view.read(cx).viewport.read(cx);
        let at = vp.project(glam::DVec3::new(0.330, -0.004, 0.0)).unwrap();
        let top = (0..3600).filter_map(|k| {
            let t = f64::from(k).to_radians() / 10.0;
            vp.project(glam::DVec3::new(0.330 + 0.012 * t.cos(), -0.010 + 0.006 * t.sin(), 0.010))
        });
        (at, top.map(|p| p.distance(at)).fold(f64::MAX, f64::min))
    });
    assert!((top - 6.31).abs() < 0.2, "live's view: the top ellipse {top:.2} px from the click");
    let pointer = Pointer::new(cx, window, &view);
    pointer.move_to(cx, &view, at);
    pointer.click(cx, &view, at);
    let picked = cx.update(|cx| {
        let v = view.read(cx);
        v.selection.iter().map(|r| (format!("{r:?}").chars().take(5).collect::<String>(), v.display.bodies.iter().find(|b| Some(&b.id) == v.body_of(r).as_ref()).map(|b| b.name.clone()))).collect::<Vec<_>>()
    });
    assert_eq!(picked, vec![("Face(".to_string(), Some("Part 9".to_string()))], "Part 9's side face");
}

/// Live arc-reach-1203 (Sketch 10 shown, iso at about 8 px/mm; distances from the clicked pixel's centre): a shown sketch
/// line is taken 6.62 px off and missed 6.85 px off, either side; an arc's outside to 6.18 / from 6.59, its inside to 6.89 /
/// from 7.38: the reach runs to the drawn polyline, whose chords lie inside the arc.
#[gpui::test]
fn a_shown_sketch_curve_reaches_6_75_px_to_its_polyline_as_live(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "sketch-curve-reach", Some(starts["measure-matrix"].clone()));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.name == "Part 9") && !view.read(cx).ui_busy());
    let pointer = Pointer::new(cx, window, &view);
    let arc = |t: f64| glam::DVec3::new(0.065 + 0.012 * t.cos(), -0.070 + 0.012 * t.sin(), 0.0);
    let line = |t: f64| glam::DVec3::new(0.020 + 0.020 * t, -0.060, 0.0);
    // (curve, the point clicked beside, side (+1 away from the arc's centre / toward +y), px from the pixel's centre, live takes it)
    let cases: [(&str, glam::DVec3, f64, f64, bool); 8] = [
        ("line", line(0.25), 1.0, 6.45, true),
        ("line", line(0.25), 1.0, 7.05, false),
        ("line", line(0.25), -1.0, 6.45, true),
        ("line", line(0.25), -1.0, 7.05, false),
        ("arc", arc(25f64.to_radians()), 1.0, 5.9, true),
        ("arc", arc(25f64.to_radians()), 1.0, 6.8, false),
        ("arc", arc(25f64.to_radians()), -1.0, 6.85, true),
        ("arc", arc(25f64.to_radians()), -1.0, 7.6, false),
    ];
    let mut wrong = vec![];
    for (curve, base, side, want, takes) in cases {
        cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, cx| {
            let h = vp.size().y;
            vp.camera.target = base;
            vp.camera.distance = 0.125e-3 * h * 0.5 / (vp.camera.fov_y * 0.5).tan();
            vp.request_frame(cx);
        });
        draw(cx, window);
        // The integer pixel whose centre is `want` px off the curve on `side`, nearest the normal through `base`.
        let (at, got) = cx.update(|cx| {
            let vp = view.read(cx).viewport.read(cx);
            let pts: Vec<DVec2> = (0..=4000).filter_map(|k| vp.project(if curve == "arc" { arc(f64::from(k) / 4000.0 * std::f64::consts::FRAC_PI_2) } else { line(f64::from(k) / 4000.0) })).collect();
            let b = vp.project(base).unwrap();
            let out = if curve == "arc" { vp.project(base + (base - glam::DVec3::new(0.065, -0.070, 0.0)) * 0.1).unwrap() - b } else { vp.project(base + glam::DVec3::Y * 1e-3).unwrap() - b };
            let n = out.normalize() * side;
            let dist = |p: DVec2| pts.iter().map(|q| q.distance(p)).fold(f64::MAX, f64::min);
            let aim = b + n * want;
            let (mut best, mut err) = (aim.floor(), f64::MAX);
            for dy in -3..=3 {
                for dx in -3..=3 {
                    let p = aim.floor() + DVec2::new(f64::from(dx), f64::from(dy));
                    let c = p + DVec2::splat(0.5);
                    let e = (dist(c) - want).abs() + 0.05 * (c - b).perp_dot(n).abs();
                    if (c - b).dot(n) > 0.0 && e < err {
                        (best, err) = (p, e);
                    }
                }
            }
            (best, dist(best + DVec2::splat(0.5)))
        });
        assert!((got - want).abs() < 0.25, "{curve} {side}: no pixel {want} px off ({got:.2})");
        view.update(cx, |v, cx| {
            v.selection.clear();
            v.refresh_scene(false, cx);
        });
        // (Live: an empty click between, the pointer moving in and clicking with nothing lit before the press.)
        pointer.move_to(cx, &view, DVec2::new(8.0, 8.0));
        pointer.move_to(cx, &view, at);
        pointer.click(cx, &view, at);
        let (taken, sel) = cx.update(|cx| {
            let v = view.read(cx);
            (v.selection.iter().any(|r| matches!(r, Reference::SketchEntity { .. })), format!("{:?}", v.selection).chars().take(80).collect::<String>())
        });
        if taken != takes {
            wrong.push(format!("{curve} side {side} {got:.2} px at {at}: ours {sel}, live {takes}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A click right after the camera moves, the new view's frame still waiting for a GPU slot (a software GPU's one, its
/// last frame not back: Windows CI 12-05 took the plane the old view showed there): it picks in the new view.
#[gpui::test]
fn a_click_after_a_camera_move_picks_in_the_new_view(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "click-after-camera-move", Some(starts["measure-matrix"].clone()));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.name == "Part 9") && !view.read(cx).ui_busy());
    let pointer = Pointer::new(cx, window, &view);
    let arc = glam::DVec3::new(0.065 + 0.012 * 25f64.to_radians().cos(), -0.070 + 0.012 * 25f64.to_radians().sin(), 0.0);
    let line = glam::DVec3::new(0.025, -0.060, 0.0);
    let aim = |cx: &mut TestAppContext, base: glam::DVec3, draw_it: bool| {
        let vp = cx.update(|cx| view.read(cx).viewport.clone());
        vp.update(cx, |vp, cx| {
            let h = vp.size().y;
            vp.camera.target = base;
            vp.camera.distance = 0.125e-3 * h * 0.5 / (vp.camera.fov_y * 0.5).tan();
            vp.request_frame(cx);
        });
        if draw_it {
            draw(cx, window);
        }
        cx.update(|cx| vp.read(cx).project(base)).expect("on screen")
    };
    let selected = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).selection.clone());
    let clear = |cx: &mut TestAppContext| {
        view.update(cx, |v, cx| {
            v.selection.clear();
            v.refresh_scene(false, cx);
        });
    };
    // The arc as a click with its view drawn takes it.
    let at = aim(cx, arc, true);
    pointer.move_to(cx, &view, at);
    pointer.click(cx, &view, at);
    let the_arc = selected(cx);
    assert!(matches!(the_arc.as_slice(), [Reference::SketchEntity { .. }]), "the arc: {the_arc:?}");
    clear(cx);
    // The line's view drawn and hovered, then the camera on the arc with its frame waiting for a slot.
    let on_line = aim(cx, line, true);
    pointer.move_to(cx, &view, on_line);
    pointer.vp.update(cx, |vp, cx| vp.hold_frame_slots(true, cx));
    let at = aim(cx, arc, false);
    let position = pointer.window_point(cx, at);
    let button = gpui_kit::MouseButton::Left;
    cx.update_window(window, |_, w, cx| {
        w.dispatch_event(gpui_kit::PlatformInput::MouseDown(gpui_kit::MouseDownEvent { button, position, modifiers: Modifiers::default(), click_count: 1, first_mouse: false }), cx);
        w.dispatch_event(gpui_kit::PlatformInput::MouseUp(gpui_kit::MouseUpEvent { button, position, modifiers: Modifiers::default(), click_count: 1 }), cx);
    })
    .unwrap();
    cx.run_until_parked();
    pointer.vp.update(cx, |vp, cx| vp.hold_frame_slots(false, cx));
    pointer.settle(cx, &view);
    assert_eq!(selected(cx), the_arc, "the click, in the new view (the old one showed the plane there)");
}

/// live depth batch 3 split-face-ok step 7 (start overlap, 0.275 mm a px): at (40, 10, 12) on Part 2's front face, Part
/// 1's top edge x 40 ends where it goes into Part 2, 6.3 px off: out of reach, the face lights.
#[gpui::test]
fn an_edge_ending_in_another_part_does_not_reach_past_its_end(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "edge-end-reach", Some(starts["overlap"].clone()));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).count() == 2 && !view.read(cx).ui_busy());
    cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, cx| {
        let h = vp.size().y;
        vp.camera.distance = 0.275365e-3 * h * 0.5 / (vp.camera.fov_y * 0.5).tan();
        vp.request_frame(cx);
    });
    draw(cx, window);
    let forward = cx.update(|cx| view.read(cx).viewport.read(cx).camera.forward());
    assert!(forward.distance(glam::DVec3::new(-0.433013, 0.75, -0.5)) < 1e-3, "live's camera, got {forward:?}");
    let pointer = Pointer::new(cx, window, &view);
    let (at, end) = cx.update(|cx| {
        let vp = view.read(cx).viewport.read(cx);
        (vp.project(glam::DVec3::new(0.040, 0.010, 0.012)).unwrap(), vp.project(glam::DVec3::new(0.040, 0.010, 0.010)).unwrap())
    });
    println!("edge end {:.2} px off", at.distance(end));
    pointer.move_to(cx, &view, at);
    let hover = cx.update(|cx| view.read(cx).hover.clone());
    assert!(matches!(hover, Some(Reference::Face(_))), "Part 2's face, got {hover:?}");
}

/// The same in live split-face-ok's Split dialog: Face tab, Part 1's face at x 40 to split, the tool field focused: the
/// click at (40, 10, 12) takes Part 2's face.
#[gpui::test]
fn an_edge_ending_in_another_part_stays_out_of_reach_in_a_split_dialog(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "edge-end-reach-split", Some(starts["overlap"].clone()));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).count() == 2 && !view.read(cx).ui_busy());
    cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, cx| {
        let h = vp.size().y;
        vp.camera.distance = 0.275365e-3 * h * 0.5 / (vp.camera.fov_y * 0.5).tan();
        vp.request_frame(cx);
    });
    let side = cx.update(|cx| {
        let v = view.read(cx);
        v.display.bodies.iter().find_map(|b| {
            let at_x = |i: usize| {
                let Some(&(first, count)) = b.mesh.face_ranges.get(i) else { return false };
                b.mesh.indices[first as usize..(first + count) as usize].iter().all(|&k| (b.mesh.positions[k as usize][0] - 0.04).abs() < 1e-6)
            };
            b.face_refs.iter().enumerate().find(|(i, _)| at_x(*i)).map(|(_, r)| r.clone())
        }).expect("Part 1's face at x = 40 mm")
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("splitPart", w, cx))).unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Split dialog").dialog.clone());
    cx.update(|cx| dialog.update(cx, |d, cx| d.set_value("splitType", noshape_model::ParamValue::Enum("FACE".into()), cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update(|cx| dialog.update(cx, |d, cx| {
        d.user_focus_query("faceTargets");
        d.add_pick(side, cx);
        d.user_focus_query("faceTools");
    }));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    let at = cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(0.040, 0.010, 0.012)).unwrap());
    pointer.move_to(cx, &view, at);
    let hover = cx.update(|cx| view.read(cx).hover.clone());
    assert!(matches!(hover, Some(Reference::Face(_))), "Part 2's face, got {hover:?}");
}

/// A click whose GPU pick fails (the render thread has no frame for the target yet, a lost readback: Windows CI under
/// load, bcfccbca94 "ours []") is picked again after the next frame: it selects what is under the pointer, never nothing.
#[gpui::test]
fn a_click_whose_pick_fails_is_picked_again(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, _, _) = block_part(cx, "click-pick-fails");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let pointer = Pointer::new(cx, window, &view);
    pointer.settle(cx, &view);
    // The middle of the block's top face.
    let at = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        let top_z = b.mesh.positions.iter().map(|p| p[2]).fold(f32::MIN, f32::max);
        let top: Vec<glam::DVec3> = b.mesh.positions.iter().filter(|p| (p[2] - top_z).abs() < 1e-7).map(|p| glam::DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64)).collect();
        v.viewport.read(cx).project(top.iter().sum::<glam::DVec3>() / top.len() as f64).unwrap()
    });
    // The view turned a little: the click waits for that frame and asks the GPU (not the cached pick), which fails.
    let height = cx.update(|cx| pointer.vp.read(cx).size().y);
    cx.update(|cx| {
        pointer.vp.update(cx, |v, cx| {
            v.camera.orbit(DVec2::new(1.0, 0.0), height);
            v.request_frame(cx);
        })
    });
    let position = pointer.window_point(cx, at);
    let (button, modifiers) = (gpui_kit::MouseButton::Left, Modifiers::default());
    cx.update_window(window, |_, w, cx| {
        w.dispatch_event(gpui_kit::PlatformInput::MouseDown(gpui_kit::MouseDownEvent { button, position, modifiers, click_count: 1, first_mouse: false }), cx);
        w.dispatch_event(gpui_kit::PlatformInput::MouseUp(gpui_kit::MouseUpEvent { button, position, modifiers, click_count: 1 }), cx);
    })
    .unwrap();
    let t = std::time::Instant::now();
    let mut failed = 0;
    while failed == 0 && waiting(t) {
        cx.run_until_parked();
        draw(cx, window);
        failed += cx.update(|cx| view.read(cx).gpu.fail_picks());
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(failed > 0, "the click's pick answered as failed");
    pointer.settle(cx, &view);
    let selection = cx.update(|cx| view.read(cx).selection.clone());
    assert!(matches!(selection.as_slice(), [Reference::Face(_)]), "the top face selected, got {selection:?}");
}

/// Live2 B574 dc574-dbl-selected-unselected (b): a selected face double-clicked (both clicks sent at once, as the OS
/// does) ends with nothing selected: the first click takes it out, the second never brings it back (a selected edge's
/// does: B574 (d)).
#[gpui::test]
fn a_selected_face_double_clicked_ends_deselected(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, top, _) = block_part(cx, "dbl-selected-face");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let on_top = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        let (_, &(first, count)) = b.face_refs.iter().zip(&b.mesh.face_ranges).find(|(r, _)| **r == top).unwrap();
        let idx = &b.mesh.indices[first as usize..(first + count) as usize];
        let c = idx.iter().map(|&k| { let q = b.mesh.positions[k as usize]; glam::DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64) }).sum::<glam::DVec3>() / idx.len() as f64;
        v.viewport.read(cx).project(c).unwrap()
    });
    let pointer = Pointer::new(cx, window, &view);
    let clock = std::rc::Rc::new(std::cell::Cell::new(cx.update(|cx| pointer.vp.read(cx).now())));
    let c = clock.clone();
    cx.update(|cx| pointer.vp.update(cx, |vp, _| vp.set_clock(move || c.get())));
    pointer.move_to(cx, &view, on_top);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(pointer.window_point(cx, on_top), Modifiers::default());
    pointer.settle(cx, &view);
    assert_eq!(cx.update(|cx| view.read(cx).selection.clone()), vec![top.clone()], "the top face clicked");
    clock.set(clock.get() + std::time::Duration::from_secs(30));
    pointer.move_to(cx, &view, on_top);
    let at = pointer.window_point(cx, on_top);
    double_click(cx, window, at);
    pointer.settle(cx, &view);
    assert_eq!(cx.update(|cx| view.read(cx).selection.clone()), Vec::<Reference>::new(), "double-clicked: nothing selected");
}

/// Live2 hms1215-line-h-iso s97 / s108 / s109: in the iso view of a sketch on Top, a click where the Right plane shows
/// takes it, also after the Line tool stopped on it (unlit: a drawing tool lights no plane) and two Escapes.
#[gpui::test]
fn after_the_line_tool_stops_over_the_right_plane_a_click_takes_it(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "line-stop-plane", Tool::Line);
    let pointer = Pointer::new(cx, window, &view);
    let at = |cx: &mut TestAppContext, x: f64, y: f64| on_screen(cx, &view, DVec2::new(x * 1e-3, y * 1e-3));
    let click_at = |cx: &mut TestAppContext, q: DVec2| {
        pointer.move_to(cx, &view, q);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(pointer.window_point(cx, q), Modifiers::default());
        pointer.settle(cx, &view);
    };
    for (x, y) in [(-60., 20.), (-20., 20.)] {
        let q = at(cx, x, y);
        click_at(cx, q);
    }
    keys(cx, window, &["escape", "escape"]);
    let plane = at(cx, -5., -45.);
    let selected = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["selection"]["count"].clone()).unwrap();
    let mut got = Vec::new();
    for hovers in [None, Some(0), Some(1), Some(3)] {
        if let Some(n) = hovers {
            keys(cx, window, &["l"]);
            for (x, y) in [(-27., 27.), (-20., 20.), (-20., 12.)].into_iter().take(n) {
                let q = at(cx, x, y);
                pointer.move_to(cx, &view, q);
                pointer.settle(cx, &view);
            }
            for _ in 0..12 {
                pointer.frames(cx, &view);
            }
            keys(cx, window, &["escape", "escape"]);
            pointer.settle(cx, &view);
        }
        click_at(cx, plane);
        got.push((hovers, selected(cx)));
        keys(cx, window, &["escape"]);
    }
    assert!(got.iter().all(|(_, n)| *n == serde_json::json!(1)), "Right plane taken: {got:?}");
}

/// Both presses of a double click sent at once, as the OS does (a press held long selects nothing).
/// Live2 hms1215-offset-c s64: in a sketch with Select, another sketch's line clicked at its middle takes its midpoint (a
/// Point readout), 10 mm off it the line.
#[gpui::test]
fn another_sketchs_line_clicked_at_its_middle_takes_its_midpoint(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "line": [[-10, -20], [-10, 20]] }] },
    ] });
    let (window, view) = part_studio_from(cx, "other-sketch-linemid", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.sketches.is_empty());
    let line = cx.update(|cx| {
        let s = &view.read(cx).display.sketches[0];
        Reference::SketchEntity { sketch: s.feature, entity: s.curves[0].entity }
    });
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
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    let on = |cx: &mut TestAppContext, y: f64| cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(-0.010, y, 0.0))).expect("on screen");
    let mut lit = Vec::new();
    for y in [0.0, 0.010] {
        let at = on(cx, y);
        pointer.move_to(cx, &view, at + DVec2::new(30.0, 30.0));
        pointer.settle(cx, &view);
        pointer.move_to(cx, &view, at);
        pointer.settle(cx, &view);
        lit.push(cx.update(|cx| view.read(cx).hover.clone()));
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(pointer.window_point(cx, at), Modifiers::default());
        pointer.settle(cx, &view);
    }
    let picked = cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| ed.model_selection.clone()).unwrap_or_default());
    let midpoint = Reference::Implicit { on: Box::new(line.clone()), inference: noshape_model::reference::Inference::Midpoint };
    assert_eq!(picked, vec![midpoint.clone(), line.clone()], "the middle, then 10 mm off it (lit: {lit:?})");
    // Both read as edges no part owns (live's getType 9 for the midpoint, s65).
    let items = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["selection"]["items"].clone()).unwrap();
    assert_eq!(items, serde_json::json!([{ "kind": "EDGE", "owner": null }, { "kind": "EDGE", "owner": null }]));
    // Its end too (s94: JFE, Sketch 1's vertex).
    let end = on(cx, 0.020);
    pointer.move_to(cx, &view, end + DVec2::new(30.0, 30.0));
    pointer.settle(cx, &view);
    pointer.move_to(cx, &view, end);
    pointer.settle(cx, &view);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(pointer.window_point(cx, end), Modifiers::default());
    pointer.settle(cx, &view);
    let picked = cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| ed.model_selection.clone()).unwrap_or_default());
    assert!(matches!(picked.get(2), Some(Reference::SketchEntity { entity, .. }) if !matches!(&line, Reference::SketchEntity { entity: l, .. } if l == entity)), "the end taken: {picked:?}");
    // Offset can't take the midpoint or the end: they go, the line stays (s66: the midpoint alone, nothing left; s95: the
    // vertex alone, nothing left).
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Offset, w, cx))).unwrap();
    let left = cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| ed.model_selection.clone()).unwrap_or_default());
    assert_eq!(left, vec![line], "left by Offset (the midpoint was {midpoint:?}, the end {:?})", picked[2]);
}

pub(super) fn double_click(cx: &mut TestAppContext, window: AnyWindowHandle, at: Point<gpui_kit::Pixels>) {
    let (button, modifiers) = (gpui_kit::MouseButton::Left, Modifiers::default());
    cx.update_window(window, |_, w, cx| {
        for n in 1..=2 {
            w.dispatch_event(gpui_kit::PlatformInput::MouseDown(gpui_kit::MouseDownEvent { button, position: at, modifiers, click_count: n, first_mouse: false }), cx);
            w.dispatch_event(gpui_kit::PlatformInput::MouseUp(gpui_kit::MouseUpEvent { button, position: at, modifiers, click_count: n }), cx);
        }
    })
    .unwrap();
}

/// Live dc574-dbl-selected-unselected s4-s15: the top face double-clicked shows Sketch 1 through the part; after Escape a
/// click where one of its lines shows through the face takes the line; then the face is what lights there again (s13:
/// JHK), and double-clicked it ends with nothing selected, the line too.
#[gpui::test]
fn a_face_double_clicked_over_its_selected_sketch_line_clears_both(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, top, _) = block_part(cx, "dbl-face-over-line");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    // Isometric, the block filling half the view (the take's fit).
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            let ps: Vec<glam::DVec3> = v.display.bodies.iter().flat_map(|b| b.mesh.positions.iter().map(|q| glam::DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64))).collect();
            let (lo, hi) = (ps.iter().copied().reduce(glam::DVec3::min).unwrap(), ps.iter().copied().reduce(glam::DVec3::max).unwrap());
            v.viewport.update(cx, |vp, cx| {
                let size = vp.size();
                vp.camera.set_view(noshape_render::StandardView::Isometric);
                vp.camera.fit_sphere((lo + hi) * 0.5, (hi - lo).length() * 0.6, size.x / size.y);
                vp.request_frame(cx);
            });
        })
    })
    .unwrap();
    draw(cx, window);
    // The sketch's lines are the block's bottom edges: a point 28% along each, on screen (live's pointer, over the top
    // face's middle, shows the back line 11.3 of its 40 mm along; at a middle the midpoint would take the click).
    let mids = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        let p: Vec<glam::DVec3> = b.mesh.positions.iter().map(|q| glam::DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64)).collect();
        let (lo, hi) = (p.iter().copied().reduce(glam::DVec3::min).unwrap(), p.iter().copied().reduce(glam::DVec3::max).unwrap());
        let m = lo + (hi - lo) * 0.28;
        [glam::DVec3::new(m.x, lo.y, lo.z), glam::DVec3::new(m.x, hi.y, lo.z), glam::DVec3::new(lo.x, m.y, lo.z), glam::DVec3::new(hi.x, m.y, lo.z)].map(|q| v.viewport.read(cx).project(q).unwrap())
    });
    let pointer = Pointer::new(cx, window, &view);
    let clock = std::rc::Rc::new(std::cell::Cell::new(cx.update(|cx| pointer.vp.read(cx).now())));
    let c = clock.clone();
    cx.update(|cx| pointer.vp.update(cx, |vp, _| vp.set_clock(move || c.get())));
    let sel = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).selection.clone());
    let hovered = |cx: &mut TestAppContext, view: &Entity<PartStudioView>| cx.update(|cx| view.read(cx).hover.clone());
    let mut on_top = None;
    for m in mids {
        pointer.move_to(cx, &view, m);
        pointer.settle(cx, &view);
        if hovered(cx, &view) == Some(top.clone()) {
            on_top = Some(m);
            break;
        }
    }
    let on_top = on_top.expect("a sketch line behind the top face");
    let at = pointer.window_point(cx, on_top);
    double_click(cx, window, at);
    pointer.settle(cx, &view);
    assert_eq!(sel(cx), Vec::<Reference>::new(), "s5: double-clicked, nothing selected");
    keys(cx, window, &["escape"]);
    clock.set(clock.get() + std::time::Duration::from_secs(30));
    pointer.move_to(cx, &view, on_top + DVec2::new(0.0, 30.0));
    pointer.settle(cx, &view);
    pointer.move_to(cx, &view, on_top);
    let t = std::time::Instant::now();
    while !matches!(hovered(cx, &view), Some(Reference::SketchEntity { .. })) && t.elapsed() < std::time::Duration::from_secs(20) {
        pointer.frames(cx, &view);
    }
    assert!(matches!(hovered(cx, &view), Some(Reference::SketchEntity { .. })), "s10: the line lit through the face, got {:?}", hovered(cx, &view));
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(pointer.window_point(cx, on_top), Modifiers::default());
    pointer.settle(cx, &view);
    let s = sel(cx);
    assert!(matches!(s.as_slice(), [Reference::SketchEntity { .. }]), "s11: Sketch 1's line taken, got {s:?}");
    clock.set(clock.get() + std::time::Duration::from_secs(30));
    pointer.move_to(cx, &view, on_top + DVec2::new(0.0, 30.0));
    pointer.settle(cx, &view);
    pointer.move_to(cx, &view, on_top);
    pointer.settle(cx, &view);
    assert_eq!(hovered(cx, &view), Some(top.clone()), "s13: the top face lit over the selected line");
    let at = pointer.window_point(cx, on_top);
    double_click(cx, window, at);
    pointer.settle(cx, &view);
    assert_eq!(sel(cx), Vec::<Reference>::new(), "s15: the face double-clicked, nothing selected");
}

/// Live2 dc574-dblmid-sel/unsel: Sketch 1's line behind the top face lights through it, its middle too (the midpoint is
/// hidden); a double-click there leaves nothing selected and doesn't open the sketch, the line selected first (the
/// pointer then jumping along it) or not.
#[gpui::test]
fn a_double_click_at_a_sketch_lines_middle_through_a_face_selects_nothing(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, top, _) = block_part(cx, "dbl-face-over-linemid");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            let ps: Vec<glam::DVec3> = v.display.bodies.iter().flat_map(|b| b.mesh.positions.iter().map(|q| glam::DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64))).collect();
            let (lo, hi) = (ps.iter().copied().reduce(glam::DVec3::min).unwrap(), ps.iter().copied().reduce(glam::DVec3::max).unwrap());
            v.viewport.update(cx, |vp, cx| {
                let size = vp.size();
                vp.camera.set_view(noshape_render::StandardView::Isometric);
                vp.camera.fit_sphere((lo + hi) * 0.5, (hi - lo).length() * 0.6, size.x / size.y);
                vp.request_frame(cx);
            });
        })
    })
    .unwrap();
    draw(cx, window);
    // Each bottom line (Sketch 1's): a point 28% along it and its middle, on screen.
    let lines = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
        let p: Vec<glam::DVec3> = b.mesh.positions.iter().map(|q| glam::DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64)).collect();
        let (lo, hi) = (p.iter().copied().reduce(glam::DVec3::min).unwrap(), p.iter().copied().reduce(glam::DVec3::max).unwrap());
        let at = |f: f64| {
            let m = lo + (hi - lo) * f;
            [glam::DVec3::new(m.x, lo.y, lo.z), glam::DVec3::new(m.x, hi.y, lo.z), glam::DVec3::new(lo.x, m.y, lo.z), glam::DVec3::new(hi.x, m.y, lo.z)]
        };
        let project = |q: glam::DVec3| v.viewport.read(cx).project(q).unwrap();
        at(0.28).into_iter().zip(at(0.5)).map(|(a, m)| (project(a), project(m))).collect::<Vec<_>>()
    });
    let pointer = Pointer::new(cx, window, &view);
    let clock = std::rc::Rc::new(std::cell::Cell::new(cx.update(|cx| pointer.vp.read(cx).now())));
    let c = clock.clone();
    cx.update(|cx| pointer.vp.update(cx, |vp, _| vp.set_clock(move || c.get())));
    let sel = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).selection.clone());
    let editing = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch.is_some() || view.read(cx).edit.is_some());
    let mut found = None;
    for (q, m) in lines {
        pointer.move_to(cx, &view, q);
        pointer.settle(cx, &view);
        if cx.update(|cx| view.read(cx).hover.clone()) == Some(top.clone()) {
            found = Some((q, m));
            break;
        }
    }
    let (q, mid) = found.expect("a sketch line behind the top face");
    for selected in [false, true] {
        // Sketch 1 shown (each take's seed: its list row's Show).
        view.update(cx, |v, cx| v.show_all_sketches(cx));
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        draw(cx, window);
        clock.set(clock.get() + std::time::Duration::from_secs(30));
        if selected {
            pointer.move_to(cx, &view, q + DVec2::new(0.0, 30.0));
            pointer.settle(cx, &view);
            pointer.move_to(cx, &view, q);
            let t = std::time::Instant::now();
            while !matches!(cx.update(|cx| view.read(cx).hover.clone()), Some(Reference::SketchEntity { .. })) && t.elapsed() < std::time::Duration::from_secs(20) {
                pointer.frames(cx, &view);
            }
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(pointer.window_point(cx, q), Modifiers::default());
            pointer.settle(cx, &view);
            let taken = sel(cx);
            assert!(matches!(taken.as_slice(), [Reference::SketchEntity { .. }]), "the line taken at 28%, got {taken:?}");
            // One jump along it to the middle (the take's single move).
            pointer.move_to(cx, &view, mid);
        } else {
            pointer.move_to(cx, &view, mid + DVec2::new(0.0, 30.0));
            pointer.settle(cx, &view);
            pointer.move_to(cx, &view, mid);
        }
        pointer.settle(cx, &view);
        // The take's waits (1.2 s after the click, 0.6 s on the middle): the double-click isn't the selecting click's.
        clock.set(clock.get() + std::time::Duration::from_millis(1800));
        // The line lights through the face at its middle, not its midpoint (hidden: live's pre r0_l2).
        let lit = cx.update(|cx| view.read(cx).hover.clone());
        assert!(matches!(lit, Some(Reference::SketchEntity { .. })), "lit at the middle, line selected first: {selected}: {lit:?}");
        let at = pointer.window_point(cx, mid);
        double_click(cx, window, at);
        pointer.settle(cx, &view);
        let (after, opened) = (sel(cx), editing(cx));
        assert_eq!((after, opened), (Vec::<Reference>::new(), false), "(selected, sketch opened) after the double-click, line selected first: {selected}, lit before it: {lit:?}");
        // Its row stays related when the line was selected first (s28-s33), not otherwise.
        let Some(Reference::SketchEntity { sketch, .. }) = lit else { unreachable!() };
        let related = cx.update(|cx| view.read(cx).related_features(cx).contains(&sketch));
        assert_eq!(related, selected, "Sketch 1's row related after the double-click, line selected first: {selected}");
    }
}

/// Live2 (lead 12-12): in Plane's Point normal and Line angle a click at an edge's midpoint takes the midpoint ("Edge
/// point"), a click on the edge 10 mm from it the edge.
#[gpui::test]
fn a_planes_click_at_an_edge_midpoint_takes_the_edge_point(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let mut got = Vec::new();
    for ty in ["LINE_POINT", "LINE_ANGLE"] {
        let (window, view) = part_studio_from(cx, &format!("plane-mid-{ty}"), Some(starts["block"].clone()));
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("cPlane", w, cx))).unwrap();
        wait_until(cx, window, |cx| view.read(cx).edit.is_some() && !view.read(cx).ui_busy());
        let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Plane dialog").dialog.clone());
        dialog.update(cx, |d, cx| d.set_value("cplaneType", noshape_model::ParamValue::Enum(ty.into()), cx));
        let at = |cx: &mut TestAppContext, p: [f64; 3]| cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::from(p) * 1e-3)).expect("on screen");
        let pointer = Pointer::new(cx, window, &view);
        for p in [[20., 0., 10.], [30., 0., 10.]] {
            let q = at(cx, p);
            pointer.move_to(cx, &view, q + DVec2::new(0.0, 40.0));
            pointer.move_to(cx, &view, q);
            pointer.click(cx, &view, q);
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            draw(cx, window);
        }
        let picks = cx.update(|cx| dialog.read(cx).feature.params.query("entities").iter().map(|r| match r {
            Reference::Implicit { inference: noshape_model::reference::Inference::Midpoint, .. } => "midpoint",
            Reference::Edge(_) => "edge",
            _ => "other",
        }).collect::<Vec<_>>());
        let first = cx.update(|cx| dialog.read(cx).chip_labels("entities").first().cloned());
        got.push((ty, picks, first));
    }
    let want = |ty| (ty, vec!["midpoint", "edge"], Some("Edge point".to_string()));
    assert_eq!(got, vec![want("LINE_POINT"), want("LINE_ANGLE")], "(type, Entities after a click at the midpoint then 10 mm along, the first chip)");
}

/// The block in live's Isometric fit (live2 hm1217-selhov-ps / -sktface-sk: shift+7, f), drawn.
fn block_isometric(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>) {
    cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, cx| {
        let size = vp.size();
        vp.camera.set_view(noshape_render::StandardView::Isometric);
        vp.camera.fit_sphere(glam::DVec3::new(0.020, 0.015, 0.005), 0.040, size.x / size.y);
        vp.request_frame(cx);
    });
    draw(cx, window);
}

/// live2 hm1217-selhov-ps (t1 = t2): with the block's top front edge selected, the top, front and right faces, the front
/// top right corner and the selected edge itself each preselect as hovered, the selection kept; at the top right edge's
/// midpoint live draws its midpoint mark (a ~10 px ringed disc, 0 px of it in Fillet). In Fillet, the edge in its field,
/// the same, but the edge's midpoint gives the plain edge and the corner its upright edge.
#[gpui::test]
fn a_selected_edge_keeps_its_selection_while_its_neighbours_preselect(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "selhov-ps", Some(starts["block"].clone()));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid) && !view.read(cx).ui_busy());
    block_isometric(cx, window, &view);
    let pointer = Pointer::new(cx, window, &view);
    let at = |cx: &mut TestAppContext, p: [f64; 3]| cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::from_array(p) / 1000.0).unwrap());
    let empty = DVec2::new(12.0, 12.0);
    let p = at(cx, [30., 0., 10.]);
    pointer.click(cx, &view, p);
    let sel = cx.update(|cx| view.read(cx).selection.clone());
    assert!(matches!(sel.as_slice(), [Reference::Edge(_)]), "the top front edge selected, got {sel:?}");
    let edge = sel[0].clone();
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Pre {
        Face,
        Vertex,
        /// The plain edge along axis n.
        Edge(usize),
        /// The midpoint of the edge along axis n.
        Mid(usize),
        Selected,
    }
    let hover_all = |cx: &mut TestAppContext, cells: &[([f64; 3], Pre)], fillet: bool| {
        let mut wrong = Vec::new();
        for (target, want) in cells {
            pointer.move_to(cx, &view, empty);
            let p = at(cx, *target);
            pointer.move_to(cx, &view, p);
            let (hover, kept) = cx.update(|cx| {
                let v = view.read(cx);
                let kept = match &v.edit {
                    Some(e) if fillet => e.dialog.read(cx).selected_refs() == [edge.clone()],
                    _ => v.selection == [edge.clone()],
                };
                (v.hover.clone(), kept)
            });
            let along = |r: &Reference, axis: usize| cx.update(|cx| view.read(cx).edge_midpoint_along(r)).is_some_and(|(_, d)| d.to_array()[axis].abs() > 0.99);
            let ok = match (want, &hover) {
                (Pre::Face, Some(Reference::Face(_))) | (Pre::Vertex, Some(Reference::Vertex(_))) => true,
                (Pre::Edge(axis), Some(r @ Reference::Edge(_))) => along(r, *axis),
                (Pre::Mid(axis), Some(Reference::Implicit { on, inference: noshape_model::reference::Inference::Midpoint })) => matches!(**on, Reference::Edge(_)) && along(on, *axis),
                (Pre::Selected, Some(h)) => *h == edge,
                _ => false,
            };
            if !ok || !kept {
                let near = cx.update(|cx| {
                    let v = view.read(cx);
                    let built = v.built.as_ref().unwrap();
                    v.viewport.read(cx).ids_near_pointer(3.0).into_iter().filter_map(|i| built.picks.get(i)).map(|t| format!("{:?} {:?}", t.kind, t.reference)).collect::<Vec<_>>()
                });
                wrong.push(format!("{} {target:?}: want {want:?}, hover {hover:?}, selection kept {kept}; near: {near:#?}", if fillet { "Fillet" } else { "no tool" }));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    };
    let cells = [([20., 15., 10.], Pre::Face), ([20., 0., 5.], Pre::Face), ([40., 0., 10.], Pre::Vertex), ([40., 15., 10.], Pre::Mid(1)), ([40., 15., 5.], Pre::Face), ([10., 0., 10.], Pre::Selected)];
    hover_all(cx, &cells, false);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
    draw(cx, window);
    let cells = [([10., 0., 10.], Pre::Selected), ([20., 15., 10.], Pre::Face), ([40., 15., 10.], Pre::Edge(1)), ([40., 0., 10.], Pre::Edge(2))];
    hover_all(cx, &cells, true);
}

/// A renderer still busy with earlier frames when a tool changes the scene: a hover picked meanwhile reads the old
/// scene's picks, which lit another edge than the one under the pointer. Nothing wrong lights, and the edge does once
/// the frame is sent.
#[gpui::test]
fn a_hover_while_the_new_scenes_frame_waits_lights_no_other_edge(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "hover-behind", Some(starts["block"].clone()));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid) && !view.read(cx).ui_busy());
    block_isometric(cx, window, &view);
    let pointer = Pointer::new(cx, window, &view);
    let p = cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(0.03, 0.0, 0.01)).unwrap());
    pointer.click(cx, &view, p);
    let sel = cx.update(|cx| view.read(cx).selection.clone());
    assert!(matches!(sel.as_slice(), [Reference::Edge(_)]), "the top front edge selected, got {sel:?}");
    pointer.move_to(cx, &view, DVec2::new(12.0, 12.0));
    // The frame slots taken: the next scene's has to wait.
    let t = std::time::Instant::now();
    while cx.update(|cx| pointer.vp.read(cx).frame_pending()) && waiting(t) {
        cx.update(|cx| view.read(cx).gpu.deliver_frames());
        draw(cx, window);
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    cx.update(|cx| pointer.vp.update(cx, |v, cx| v.hold_frame_slots(true, cx)));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
    draw(cx, window);
    assert!(cx.update(|cx| pointer.vp.read(cx).frame_behind()), "the new scene's frame waits");
    let win = pointer.window_point(cx, p);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(win, None, Modifiers::default());
    let t = std::time::Instant::now();
    loop {
        cx.update(|cx| view.read(cx).gpu.deliver_frames());
        cx.executor().advance_clock(std::time::Duration::from_millis(20));
        cx.run_until_parked();
        let hover = cx.update(|cx| view.read(cx).hover.clone());
        assert!(hover.is_none() || hover.as_ref() == Some(&sel[0]), "another edge lit: {hover:?}");
        if cx.update(|cx| pointer.vp.read(cx).hover_settled()) || !waiting(t) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(cx.update(|cx| pointer.vp.read(cx).frame_behind()), "the new scene's frame still waits");
    cx.update(|cx| pointer.vp.update(cx, |v, cx| v.hold_frame_slots(false, cx)));
    pointer.hover_back(cx, &view);
    assert_eq!(cx.update(|cx| view.read(cx).hover.clone()).as_ref(), Some(&sel[0]), "the edge under the pointer lit");
}

/// live2 hm1217-sktface-sk, hm1218-facelit (t1 = t2 each): in a sketch on the block's top face, with no tool the front
/// and right faces preselect; with Line, Corner rectangle or Center point circle (and in the middle of the first line)
/// no face does. A line drawn, Escape ends the tool and the top, front and right faces light; live2 hm1218-linelit: mid-chain
/// and with `l` pressed again they don't.
#[gpui::test]
fn a_drawing_tool_preselects_no_face(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "sktface-sk", Some(starts["block"].clone()));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid) && !view.read(cx).ui_busy());
    block_isometric(cx, window, &view);
    let pointer = Pointer::new(cx, window, &view);
    let at = |cx: &mut TestAppContext, p: [f64; 3]| cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::from_array(p) / 1000.0).unwrap());
    let p = at(cx, [20., 15., 10.]);
    pointer.move_to(cx, &view, p);
    let top = cx.update(|cx| view.read(cx).hover.clone());
    assert!(matches!(top, Some(Reference::Face(_))), "the top face, got {top:?}");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.selection = vec![top.clone().unwrap()];
        v.start_feature("sketch", w, cx);
    })).unwrap();
    draw(cx, window);
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some() && !view.read(cx).ui_busy());
    block_isometric(cx, window, &view);
    let empty = DVec2::new(12.0, 12.0);
    let faces = [[20., 0., 5.], [40., 15., 5.]];
    let hovered = |cx: &mut TestAppContext, target: [f64; 3]| {
        pointer.move_to(cx, &view, empty);
        let p = at(cx, target);
        pointer.move_to(cx, &view, p);
        cx.update(|cx| view.read(cx).hover.clone())
    };
    let mut wrong = Vec::new();
    for f in faces {
        let h = hovered(cx, f);
        if !matches!(h, Some(Reference::Face(_))) {
            wrong.push(format!("no tool {f:?}: want the face, got {h:?}"));
        }
    }
    use crate::sketch_mode::Tool;
    for tool in [Tool::Line, Tool::CornerRect, Tool::Circle] {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(tool, w, cx))).unwrap();
        draw(cx, window);
        for f in [[20., 15., 10.], [20., 0., 5.], [40., 15., 5.]] {
            let h = hovered(cx, f);
            if matches!(h, Some(Reference::Face(_))) {
                wrong.push(format!("{tool:?} {f:?}: no face, got {h:?}"));
            }
        }
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(tool, w, cx))).unwrap();
        draw(cx, window);
    }
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Line, w, cx))).unwrap();
    draw(cx, window);
    let p = at(cx, [5., 5., 10.]);
    pointer.click(cx, &view, p);
    for f in [[20., 0., 5.], [20., 15., 10.]] {
        let h = hovered(cx, f);
        if matches!(h, Some(Reference::Face(_))) {
            wrong.push(format!("mid-line {f:?}: no face, got {h:?}"));
        }
    }
    let p = at(cx, [30., 25., 10.]);
    pointer.click(cx, &view, p);
    let lines = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch_data(cx).map(|d| d.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line).count()));
    let drawn = lines(cx);
    // Live2 hm1218-linelit: mid-chain, a line drawn, still no face.
    for f in [[20., 0., 5.], [40., 15., 5.], [10., 20., 10.]] {
        let h = hovered(cx, f);
        if matches!(h, Some(Reference::Face(_))) {
            wrong.push(format!("mid-chain {f:?}: no face, got {h:?}"));
        }
    }
    keys(cx, window, &["escape"]);
    assert_eq!((drawn, cx.update(|cx| view.read(cx).sketch.as_ref().map(|s| s.tool))), (Some(1), Some(Tool::Select)), "a line, and Escape ends the tool");
    for f in [[20., 0., 5.], [40., 15., 5.], [10., 20., 10.]] {
        let h = hovered(cx, f);
        // The top face lights as the sketch's piece of it (live of468-use-face).
        if !matches!(h, Some(Reference::Face(_) | Reference::SketchRegion { .. })) {
            wrong.push(format!("after a line {f:?}: want the face, got {h:?}"));
        }
    }
    // Live2 hm1218-linelit: `l` again with the line drawn: the tool lights no face.
    keys(cx, window, &["l"]);
    assert_eq!(cx.update(|cx| view.read(cx).sketch.as_ref().map(|s| s.tool)), Some(Tool::Line), "l starts the Line tool");
    for f in [[20., 0., 5.], [40., 15., 5.], [10., 20., 10.]] {
        let h = hovered(cx, f);
        if matches!(h, Some(Reference::Face(_) | Reference::SketchRegion { .. })) {
            wrong.push(format!("Line again {f:?}: no face, got {h:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Every pane of the strip at the right: opened over a lit part it darkens the part. Closed by its button, which then
/// lay over the graphics, it leaves nothing lit under the still pointer; the first move lights the part (as a closed
/// modal or menu; live hm1225-asm-bomclose).
#[gpui::test]
fn a_pane_of_the_strip_darkens_the_part_and_closed_lights_it_at_the_first_move(cx: &mut TestAppContext) {
    use crate::part_studio::config_panel::RightPanel;
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, _, _) = block_part(cx, "pane-hover");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_resize(gpui_kit::size(px(1920.), px(1080.)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let pointer = Pointer::new(cx, window, &view);
    // So near that the block fills the graphics, with a pane and without one.
    cx.update(|cx| {
        let (lo, hi) = view.read(cx).display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).and_then(|b| b.bounds).unwrap();
        pointer.vp.update(cx, |vp, cx| {
            let s = vp.size();
            vp.camera.set_view(noshape_render::StandardView::Top);
            vp.camera.fit_sphere((lo + hi) * 0.5, (hi - lo).min_element() * 0.05, s.x / s.y);
            vp.request_frame(cx);
        });
    });
    pointer.settle(cx, &view);
    let lit = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).hover.is_some());
    let button = |cx: &mut TestAppContext, id: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} drawn")).center();
    for (id, panel) in [
        ("panel-appearance", RightPanel::Appearance),
        ("panel-config", RightPanel::Configurations),
        ("panel-custom", RightPanel::CustomTables),
        ("panel-inspection", RightPanel::Inspection),
        ("panel-vars", RightPanel::Variables),
    ] {
        let size = cx.update(|cx| pointer.vp.read(cx).size());
        pointer.move_to(cx, &view, DVec2::new(size.x - 120.0, size.y * 0.3));
        assert!(lit(cx), "{id}: the part lit where the pane will open");
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.toggle_panel(panel, w, cx))).unwrap();
        pointer.settle(cx, &view);
        assert!(!lit(cx), "{id}: dark under the opened pane");

        let close = button(cx, id);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(close, None, Modifiers::default());
        pointer.settle(cx, &view);
        assert!(!lit(cx), "{id}: the strip keeps the pointer from the model");
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(close, Modifiers::default());
        pointer.settle(cx, &view);
        assert!(cx.update(|cx| view.read(cx).right_panel.is_none()) && button(cx, id).x > close.x, "{id}: its button closed the pane, the strip went to the edge");
        assert!(!lit(cx), "{id}: nothing lit under the still pointer");
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(close + gpui_kit::point(px(1.), px(0.)), None, Modifiers::default());
        pointer.hover_back(cx, &view);
        assert!(lit(cx), "{id}: the first move lights the part");
    }
}

/// Live2 hm1225-nohover-a and -b: a press right after a jump of the pointer takes what lies there, as a hovered click
/// does, never the edge lit until then: selected without a dialog, picked into Fillet's and Mate connector's fields.
#[gpui::test]
fn a_press_right_after_a_jump_takes_what_lies_there_outside_a_sketch(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[-20, 5], [20, 35]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "5 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "line": [[-30, -10], [-10, -10]] }] },
    ] });
    // (On the block's right edge, upright on screen, its level upper edge, its lower right corner, its top face, the lower
    // edge's middle, the sketch's line, its end, the Origin; mm.)
    let (edge, level, corner, face, middle) = ((20.0, 26.0), (10.0, 35.0), (20.0, 5.0), (8.0, 20.0), (0.0, 5.0));
    let (line, end, origin) = ((-24.0, -10.0), (-10.0, -10.0), (0.0, 0.0));
    let cases = [
        (None, vec![edge, level, corner, face, middle, line, end, origin]),
        (Some("fillet"), vec![edge, level, middle, face]),
        (Some("mateConnector"), vec![edge, level, corner, middle, face, end]),
    ];
    let (window, view) = part_studio_from(cx, "press-after-a-jump-plain", Some(start));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid) && !view.read(cx).ui_busy());
    let vp = cx.update(|cx| view.read(cx).viewport.clone());
    vp.update(cx, |vp, cx| {
        let size = vp.size();
        vp.camera.set_view(noshape_render::StandardView::Top);
        vp.camera.fit_sphere(glam::DVec3::new(0.0, 0.010, 0.005), 0.060, size.x / size.y);
        vp.request_frame(cx);
    });
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    let at = |cx: &mut TestAppContext, (x, y): (f64, f64)| {
        let z = if y >= 5.0 { 5.0 } else { 0.0 };
        cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(x, y, z) * 1e-3).unwrap())
    };
    let taken = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        v.edit.as_ref().map_or_else(|| format!("{:?}", v.selection), |e| format!("{:?}", e.dialog.read(cx).feature.params))
    });
    let mut wrong = Vec::new();
    for (feature, places) in cases {
        for place in places {
            let [hovered, jumped] = [true, false].map(|hovered| {
                if let Some(f) = feature {
                    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature(f, w, cx))).unwrap();
                    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
                }
                let (left, to) = (at(cx, (-20.0, 14.0)), at(cx, place));
                pointer.move_to(cx, &view, left);
                assert!(cx.update(|cx| matches!(view.read(cx).hover, Some(Reference::Edge(_)))), "{feature:?}: the left edge lit");
                if hovered {
                    pointer.move_to(cx, &view, to);
                } else {
                    let win = pointer.window_point(cx, to);
                    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(win, None, Modifiers::default());
                    assert!(!cx.update(|cx| view.read(cx).viewport.read(cx).hover_settled()), "{feature:?} {place:?}: pressed before the hover is back");
                }
                let before = taken(cx);
                pointer.click(cx, &view, to);
                let got = taken(cx);
                if feature.is_some() {
                    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
                    draw(cx, window);
                    wait_until(cx, window, |cx| view.read(cx).edit.is_none() && !view.read(cx).ui_busy());
                }
                cx.update_window(window, |_, _, cx| view.update(cx, |v, _| {
                    v.selection.clear();
                    v.ui.last_click = None;
                })).unwrap();
                pointer.frames(cx, &view);
                (got != before).then_some(got)
            });
            if hovered.is_none() || hovered != jumped {
                let short = |t: &Option<String>| t.as_ref().map(|t| t.chars().take(700).collect::<String>());
                wrong.push(format!("{feature:?} at {place:?}: hovered {:?}, after a jump {:?}", short(&hovered), short(&jumped)));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live ev1214-session-flange-edit-history s101 to s126: 70 typed over Sketch 1's only dimension (60) makes its hole
/// larger too (10 to 11.67 mm), and the hole's top edge is taken all the way round where it then is, seen from above
/// with Chamfer open.
#[gpui::test]
fn a_round_edge_is_taken_all_round_after_its_sketch_is_edited(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "circle": [[0, 0], [30, 0]] }, { "circle": [[0, 0], [10, 0]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "8 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "face through [20, 5, 8]", "shapes": [{ "circle": [[20, 0], [23, 0]] }] },
        { "type": "extrude", "name": "Extrude 2", "params": { "entities": ["Sketch 2 region 0"], "endBound": "THROUGH_ALL", "operationType": "REMOVE" } },
        { "type": "circularPattern", "name": "Circular pattern 1", "params": { "patternType": "FEATURE", "instanceFunction": ["Extrude 2"], "axis": ["face through [15, -25.98076, 4]"], "angle": "360 deg", "instanceCount": "4" } },
        { "type": "fillet", "name": "Fillet 1", "params": { "entities": ["edge through [15, -25.98076, 8]"], "radius": "1 mm" } }
    ] });
    let (window, view) = part_studio_from(cx, "flange-round-edge", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    let pointer = Pointer::new(cx, window, &view);
    let above = |cx: &mut TestAppContext| {
        pointer.vp.update(cx, |vp, cx| {
            let size = vp.size();
            vp.camera.set_view(noshape_render::StandardView::Top);
            // The app's scale in the take: 0.275 mm a pixel.
            vp.camera.fit_sphere(glam::DVec3::ZERO, 0.12, size.x / size.y);
            let r = 0.12 * 0.275365e-3 / vp.camera.world_per_pixel(size.y);
            vp.camera.fit_sphere(glam::DVec3::ZERO, r, size.x / size.y);
            vp.request_frame(cx);
        });
        draw(cx, window);
    };
    let at = |cx: &mut TestAppContext, p: glam::DVec3| cx.update(|cx| pointer.vp.read(cx).project(p * 1e-3).unwrap());
    let missed = |cx: &mut TestAppContext, r: f64| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("chamfer", w, cx))).unwrap();
        wait_until(cx, window, |cx| view.read(cx).edit.is_some() && !view.read(cx).ui_busy());
        above(cx);
        let mut missed = Vec::new();
        for k in 0..72 {
            let a = f64::from(k) * 5f64.to_radians();
            let p = at(cx, glam::DVec3::new(r * a.cos(), r * a.sin(), 8.0));
            pointer.move_to(cx, &view, DVec2::new(5.0, 5.0));
            pointer.move_to(cx, &view, p);
            let got = cx.update(|cx| view.read(cx).hover.clone());
            if !matches!(got, Some(Reference::Edge(_))) {
                missed.push((k * 5, got.map_or("nothing", |r| if matches!(r, Reference::Face(_)) { "a face" } else { "another" })));
            }
        }
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
        wait_until(cx, window, |cx| view.read(cx).edit.is_none() && !view.read(cx).ui_busy());
        missed
    };
    let before = missed(cx, 10.0);
    let id = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Sketch 1").unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some() && !view.read(cx).ui_busy());
    above(cx);
    let keys = |cx: &mut TestAppContext, k: &str| {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes(k);
        draw(cx, window);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    };
    let rim = at(cx, glam::DVec3::new(21.2132, 21.2132, 0.0));
    let value = at(cx, glam::DVec3::new(35.0, 35.0, 0.0));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(crate::sketch_mode::Tool::Dimension, w, cx))).unwrap();
    draw(cx, window);
    for p in [rim, value] {
        pointer.move_to(cx, &view, p);
        pointer.click(cx, &view, p);
    }
    keys(cx, "7 0 enter");
    keys(cx, "escape");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.finish_sketch(w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_none() && !view.read(cx).ui_busy());
    let widest = cx.update(|cx| view.read(cx).display.bodies[0].mesh.positions.iter().map(|p| p[0].hypot(p[1])).fold(0f32, f32::max));
    assert!((widest - 0.035).abs() < 1e-3, "the ring is {widest} m to its rim");
    let after = missed(cx, 35.0 / 3.0);
    assert!(before.is_empty() && after.is_empty(), "missed before {before:?}, after {after:?}");
    // The take's click where the rim was before the edit, about 6 px inside the hole.
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("chamfer", w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).edit.is_some() && !view.read(cx).ui_busy());
    above(cx);
    let p = at(cx, glam::DVec3::new(-5.0, 8.66, 8.0)) + DVec2::new(-0.34, 0.45);
    pointer.move_to(cx, &view, DVec2::new(5.0, 5.0));
    pointer.move_to(cx, &view, p);
    assert!(matches!(cx.update(|cx| view.read(cx).hover.clone()), Some(Reference::Edge(_))), "the rim lights");
    pointer.click(cx, &view, p);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().unwrap().dialog.clone());
    let picked = cx.update(|cx| dialog.read(cx).feature.params.query("entities").to_vec());
    assert!(matches!(picked[..], [Reference::Edge(_)]), "{picked:?}");
}
