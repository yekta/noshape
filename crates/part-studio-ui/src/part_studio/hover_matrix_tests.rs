//! The hover × selection look matrix (user 11-21, DECISIONS "hover and selection looks"): each target in each state is
//! drawn as live's crop of the same cell (live/psui/hover-matrix-1121: a 40 × 30 × 20 mm block, default iso,
//! 0.2845 mm/px, device pixel ratio 1, 80 px crops centred on the target).

use super::feel::{Pointer, gpu_pointer};
use super::*;
use glam::DVec3;
use noshape_model::ParamValue;
use noshape_model::sketch_feature::SketchData;

/// Live's camera for the matrix: orthographic, looking along (-0.433, 0.75, -0.5), 0.2845 mm per px.
fn live_camera(height_px: f64) -> noshape_render::Camera {
    let mut cam = noshape_render::Camera::default();
    let forward = DVec3::new(-0.433, 0.75, -0.5).normalize();
    let up = (DVec3::Z - forward * DVec3::Z.dot(forward)).normalize();
    cam.rotation = noshape_render::Camera::look_rotation(forward, up);
    cam.target = DVec3::new(0.02, 0.015, 0.01);
    cam.projection = noshape_render::Projection::Orthographic;
    // world_per_pixel = 2 · distance · tan(fov / 2) / height.
    cam.distance = 0.2845e-3 * height_px / (2.0 * (cam.fov_y * 0.5).tan());
    cam
}

/// Live's Isometric then f (hover-combined-1125: view direction (-0.577, 0.577, -0.577), 0.290 mm/px).
fn live_iso_camera(height_px: f64, target_mm: [f64; 3]) -> noshape_render::Camera {
    let mut cam = live_camera(height_px);
    let forward = DVec3::new(-1., 1., -1.).normalize();
    let up = (DVec3::Z - forward * DVec3::Z.dot(forward)).normalize();
    cam.rotation = noshape_render::Camera::look_rotation(forward, up);
    cam.target = DVec3::from(target_mm) * 1e-3;
    cam.distance = 0.290e-3 * height_px / (2.0 * (cam.fov_y * 0.5).tan());
    cam
}

pub(super) struct Matrix {
    pub window: AnyWindowHandle,
    pub view: Entity<PartStudioView>,
    pub pointer: Pointer,
}

/// Live's matrix document in a rendering test window at a device pixel ratio of 1, with live's camera.
pub(super) fn matrix_studio(cx: &mut TestAppContext, name: &str) -> Matrix {
    matrix_studio_with(cx, name, false)
}

/// [`matrix_studio`], with batch 3's Mate connector 1 on the block's top back right corner when `connector`.
pub(super) fn matrix_studio_with(cx: &mut TestAppContext, name: &str, connector: bool) -> Matrix {
    matrix_studio_from(cx, name, matrix_start(connector))
}

/// [`matrix_studio_with`]'s features.
fn matrix_start(connector: bool) -> serde_json::Value {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "20 mm", "operationType": "NEW" } },
        // Batch 2's: a point, a line, an arc from 0.3 to 2.8 rad and a circle.
        { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [
            { "point": [[60, 25]] },
            { "line": [[60, 5], [90, 5]] },
            { "center_point_arc": [[75, 15], [75. + 8. * 0.3f64.cos(), 15. + 8. * 0.3f64.sin()], [75. + 8. * 2.8f64.cos(), 15. + 8. * 2.8f64.sin()]] },
            { "circle": [[100, 20], [106, 20]] }
        ] }
    ] });
    let mut start = start;
    if connector {
        let mc = serde_json::json!({ "type": "mateConnector", "name": "Mate connector 1", "params": { "originQuery": ["vertex through [40, 30, 20]"] } });
        start["features"].as_array_mut().expect("features").push(mc);
    }
    start
}

/// A rendering test window on `start` at a device pixel ratio of 1, with the matrix's live camera.
pub(super) fn matrix_studio_from(cx: &mut TestAppContext, name: &str, start: serde_json::Value) -> Matrix {
    RENDERING.set(true);
    let (window, view) = part_studio_from(cx, name, Some(start));
    matrix_window(cx, window, view)
}

/// A rendering test window at a device pixel ratio of 1 with the matrix's live camera, once its solid shows.
fn matrix_window(cx: &mut TestAppContext, window: AnyWindowHandle, view: Entity<PartStudioView>) -> Matrix {
    cx.update_window(window, |_, w, _| w.set_scale_factor(1.0)).unwrap();
    draw(cx, window);
    wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid));
    cx.update(|cx| {
        let vp = view.read(cx).viewport.clone();
        vp.update(cx, |vp, cx| {
            vp.camera = live_camera(vp.size().y);
            vp.request_frame(cx);
        });
    });
    let pointer = Pointer::new(cx, window, &view);
    pointer.frames(cx, &view);
    Matrix { window, view, pointer }
}

impl Matrix {
    pub fn screen(&self, cx: &mut TestAppContext, mm: [f64; 3]) -> DVec2 {
        self.exact(cx, mm).round()
    }

    /// Where a model point shows, unrounded (where the ui-parity runner puts the pointer).
    pub fn exact(&self, cx: &mut TestAppContext, mm: [f64; 3]) -> DVec2 {
        cx.update(|cx| self.view.read(cx).viewport.read(cx).project(DVec3::from(mm) * 1e-3).expect("on screen"))
    }

    /// Nothing selected, the pointer parked over the background.
    pub fn reset(&self, cx: &mut TestAppContext) {
        self.view.update(cx, |v, cx| {
            v.selection.clear();
            if let Some(ed) = v.sketch.as_mut() {
                ed.selection.clear();
                ed.selected_regions.clear();
                ed.selected_constraints.clear();
                ed.model_selection.clear();
            }
            v.refresh_scene(false, cx);
        });
        self.park(cx);
    }

    /// Sketch 2 opened for editing (live: its row double-clicked), live's camera kept.
    pub fn edit_sketch(&self, cx: &mut TestAppContext) {
        let id = cx.update(|cx| self.view.read(cx).display.sketches.iter().find(|s| s.name == "Sketch 2").map(|s| s.feature).expect("Sketch 2"));
        cx.update_window(self.window, |_, w, cx| self.view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
        wait_until(cx, self.window, |cx| self.view.read(cx).sketch.is_some() && !self.view.read(cx).ui_busy());
        cx.update(|cx| {
            let vp = self.view.read(cx).viewport.clone();
            vp.update(cx, |vp, cx| {
                vp.camera = live_camera(vp.size().y);
                vp.request_frame(cx);
            });
        });
        self.pointer.frames(cx, &self.view);
    }

    pub fn park(&self, cx: &mut TestAppContext) {
        self.pointer.move_to(cx, &self.view, DVec2::new(30.0, 30.0));
    }

    /// Its crop there for [`dump`], drawn only where a folder is named: no check reads it, and each one took a renderer and
    /// a whole frame (137 s of the two crop tests' time on a software GPU).
    fn dump(&self, cx: &mut TestAppContext, name: &str, at: DVec2) {
        if std::env::var_os("NOSHAPE_HOVER_MATRIX_DUMP").is_some() {
            return dump(name, &self.crop(cx, at));
        }
        self.pointer.frames(cx, &self.view);
    }

    /// The frame as drawn now, 80 × 80 px centred on `at` (row-major RGB).
    pub fn crop(&self, cx: &mut TestAppContext, at: DVec2) -> Vec<[u8; 3]> {
        let (w, h, px) = self.frame(cx);
        let (x0, y0) = (at.x as i32 - 40, at.y as i32 - 40);
        let mut out = Vec::with_capacity(6400);
        for y in y0..y0 + 80 {
            for x in x0..x0 + 80 {
                let (cx_, cy_) = (x.clamp(0, w as i32 - 1), y.clamp(0, h as i32 - 1));
                out.push(px[(cy_ * w as i32 + cx_) as usize]);
            }
        }
        out
    }

    /// The whole frame as drawn now: width, height and its pixels (row-major RGB).
    pub fn frame(&self, cx: &mut TestAppContext) -> (u32, u32, Vec<[u8; 3]>) {
        self.pointer.frames(cx, &self.view);
        let (scene, camera, style, size, geometry) = cx.update(|cx| {
            let vp = self.view.read(cx).viewport.read(cx);
            let (_, scene, camera, style) = vp.print_source();
            (scene, camera, style, vp.size(), vp.camera_geometry())
        });
        let (w, h) = (size.x as u32, size.y as u32);
        let mut r = noshape_render::Renderer::new().expect("a renderer");
        // Mate connector glyphs and manipulators are built per frame from the camera.
        r.set_camera_geometry(noshape_render::renderer::SYNC_TARGET, geometry);
        let f = r.render(noshape_render::RenderParams { scene: &scene, camera: &camera, width: w, height: h, device_pixel_ratio: 1.0, style: &style, pick: false }).expect("a frame");
        (f.width, f.height, f.bgra.as_chunks::<4>().0.iter().map(|p| [p[2], p[1], p[0]]).collect())
    }
}

/// Writes a crop as a binary PPM (scratch comparisons against live's crops; NOSHAPE_HOVER_MATRIX_DUMP names the folder).
fn dump(name: &str, crop: &[[u8; 3]]) {
    let Ok(dir) = std::env::var("NOSHAPE_HOVER_MATRIX_DUMP") else { return };
    let mut bytes = b"P6\n80 80\n255\n".to_vec();
    bytes.extend(crop.iter().flatten());
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(std::path::Path::new(&dir).join(format!("{name}.ppm")), bytes);
}

/// Batch 1, Part Studio: vertex, edge, edge midpoint, face and the Top plane in each state, crops for live's.
#[gpui::test]
fn part_studio_hover_matrix_crops(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "hover-matrix-ps");
    let targets: [(&str, [f64; 3]); 5] = [("vertex", [40., 0., 20.]), ("edge", [10., 0., 20.]), ("mid", [20., 0., 20.]), ("face", [12., 12., 20.]), ("plane", [-45., -45., 0.])];
    let other = m.screen(cx, [40., 15., 10.]);
    for (name, at) in targets {
        let p = m.screen(cx, at);
        m.reset(cx);
        m.dump(cx, &format!("{name}-none"), p);
        m.pointer.move_to(cx, &m.view, p);
        if name == "mid" {
            std::thread::sleep(std::time::Duration::from_millis(120));
            m.pointer.move_to(cx, &m.view, p);
        }
        m.dump(cx, &format!("{name}-hovered"), p);
        m.pointer.click(cx, &m.view, p);
        m.park(cx);
        m.dump(cx, &format!("{name}-selected"), p);
        m.pointer.move_to(cx, &m.view, p);
        m.dump(cx, &format!("{name}-selected-hovered"), p);
        m.reset(cx);
        m.pointer.move_to(cx, &m.view, other);
        m.pointer.click(cx, &m.view, other);
        m.park(cx);
        m.pointer.move_to(cx, &m.view, p);
        m.dump(cx, &format!("{name}-hovered-other-selected"), p);
    }
    // The midpoint arrived at along the edge, plain and selected.
    let (mid, along) = (m.screen(cx, [20., 0., 20.]), m.screen(cx, [14., 0., 20.]));
    for selected in [false, true] {
        m.reset(cx);
        if selected {
            m.pointer.move_to(cx, &m.view, along);
            m.pointer.click(cx, &m.view, along);
        }
        m.pointer.move_to(cx, &m.view, along);
        for k in 1..=6 {
            m.pointer.move_to(cx, &m.view, along + (mid - along) * (k as f64 / 6.0));
        }
        m.dump(cx, if selected { "mid-arrived-on-selected-edge" } else { "mid-arrived-along-edge" }, mid);
    }
    // Batch 2: Sketch 2's entities in the Part Studio (ps/sketch-*) and in sketch edit (sk/*); the other selection is
    // the circle's edge.
    let other = m.screen(cx, SKETCH_OTHER);
    for edit in [false, true] {
        if edit {
            m.reset(cx);
            m.edit_sketch(cx);
        }
        for (name, at) in SKETCH_TARGETS {
            let name = if edit { format!("sk-{name}") } else { format!("sketch-{name}") };
            let p = m.screen(cx, at);
            m.reset(cx);
            m.dump(cx, &format!("{name}-none"), p);
            approach(cx, &m, p);
            m.dump(cx, &format!("{name}-hovered"), p);
            m.pointer.click(cx, &m.view, p);
            m.park(cx);
            m.dump(cx, &format!("{name}-selected"), p);
            approach(cx, &m, p);
            m.dump(cx, &format!("{name}-selected-hovered"), p);
            m.reset(cx);
            m.pointer.move_to(cx, &m.view, other);
            m.pointer.click(cx, &m.view, other);
            m.park(cx);
            approach(cx, &m, p);
            m.dump(cx, &format!("{name}-hovered-other-selected"), p);
        }
    }
    // The Line tool from (45, -10) along x: its length written in the sketch plane (live sk/inference-*-at).
    m.reset(cx);
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.activate_tool(Tool::Line, w, cx))).unwrap();
    let (from, to) = (m.screen(cx, [45., -10., 0.]), m.screen(cx, [60., -10., 0.]));
    m.pointer.move_to(cx, &m.view, from);
    m.pointer.click(cx, &m.view, from);
    for k in 1..=10 {
        m.pointer.move_to(cx, &m.view, from + (to - from) * (k as f64 / 10.0));
    }
    m.dump(cx, "sk-line-tool-length", (from + to) * 0.5);
}

/// Batch 3 (live b3/): the origin at the block's corner, Mate connector 1, and Fillet 1's selection field (radius 1.3 mm,
/// as live's), each in its states; crops for live's.
#[gpui::test]
fn part_studio_hover_matrix_b3_crops(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio_with(cx, "hover-matrix-b3", true);
    wait_until(cx, m.window, |cx| !m.view.read(cx).display.connectors.is_empty());
    let other = m.screen(cx, [40., 15., 10.]);
    let hovered = |cx: &mut TestAppContext, m: &Matrix| cx.update(|cx| format!("{:?}", m.view.read(cx).hover));
    for (name, at) in [("ps-origin", [0., 0., 0.]), ("ps-mc", [40., 30., 20.])] {
        let p = m.screen(cx, at);
        m.reset(cx);
        m.dump(cx, &format!("{name}-none"), p);
        approach(cx, &m, p);
        eprintln!("b3 {name} hovered: {}", hovered(cx, &m));
        m.dump(cx, &format!("{name}-hovered"), p);
        m.pointer.click(cx, &m.view, p);
        m.park(cx);
        m.dump(cx, &format!("{name}-selected"), p);
        approach(cx, &m, p);
        m.dump(cx, &format!("{name}-selected-hovered"), p);
        m.reset(cx);
        m.pointer.move_to(cx, &m.view, other);
        m.pointer.click(cx, &m.view, other);
        m.park(cx);
        approach(cx, &m, p);
        m.dump(cx, &format!("{name}-hovered-other-selected"), p);
    }
    let open_fillet = |cx: &mut TestAppContext, m: &Matrix| {
        m.reset(cx);
        cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
        draw(cx, m.window);
        let dialog = cx.update(|cx| m.view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).expect("the Fillet dialog");
        cx.update_window(m.window, |_, w, cx| dialog.update(cx, |d, cx| d.set_expr_text("radius", "1.3 mm", w, cx))).unwrap();
        m.park(cx);
    };
    let close = |cx: &mut TestAppContext, m: &Matrix| {
        cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
        wait_until(cx, m.window, |cx| m.view.read(cx).edit.is_none() && !m.view.read(cx).ui_busy());
    };
    let edge = m.screen(cx, [10., 0., 20.]);
    for (name, at) in [("dlg-edge", [10., 0., 20.]), ("dlg-mid", [20., 0., 20.]), ("dlg-vertex", [40., 0., 20.]), ("dlg-face", [12., 12., 20.])] {
        let p = m.screen(cx, at);
        open_fillet(cx, &m);
        m.dump(cx, &format!("{name}-none"), p);
        approach(cx, &m, p);
        eprintln!("b3 {name} hovered: {}", hovered(cx, &m));
        m.dump(cx, &format!("{name}-hovered"), p);
        close(cx, &m);
    }
    open_fillet(cx, &m);
    m.pointer.move_to(cx, &m.view, edge);
    m.pointer.click(cx, &m.view, edge);
    m.park(cx);
    m.dump(cx, "dlg-edge-selected", edge);
    approach(cx, &m, edge);
    m.dump(cx, "dlg-edge-selected-hovered", edge);
    let face = m.screen(cx, [12., 12., 20.]);
    approach(cx, &m, face);
    m.dump(cx, "dlg-face-hovered-other-selected", face);
    close(cx, &m);
}

/// Sketch 2's targets (live index.md batch 2): its point, the line off its middle, the line's midpoint, the arc at 1.5 rad
/// (1.4 px from its midpoint) and the circle's region.
const SKETCH_TARGETS: [(&str, [f64; 3]); 5] = [("point", [60., 25., 0.]), ("line", [66., 5., 0.]), ("linemid", [75., 5., 0.]), ("arc", [75.5659, 22.9800, 0.]), ("region", [100., 20., 0.])];
/// The circle's edge, the other selection of batch 2.
const SKETCH_OTHER: [f64; 3] = [100., 26., 0.];

/// The pointer comes onto `p` in 2 px steps from 20 px straight below, as a hand does, and rests there.
fn approach(cx: &mut TestAppContext, m: &Matrix, p: DVec2) {
    for k in 0..=10 {
        m.pointer.move_to(cx, &m.view, p + DVec2::new(0.0, 20.0 - 2.0 * k as f64));
    }
    std::thread::sleep(std::time::Duration::from_millis(120));
    m.pointer.move_to(cx, &m.view, p);
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    /// Nothing hovered or selected.
    Rest,
    Hovered,
    Selected,
    SelectedHovered,
    HoveredOtherSelected,
    /// Hovered with this point's entity selected (live ps-owner-matrix-1124: its owner or a part of it).
    HoveredWith([f64; 3]),
    /// The pointer comes along the edge from 6 mm away onto its midpoint.
    Arrived,
    ArrivedOnSelectedEdge,
    /// The pointer comes from 40 px away in 2 px steps, at this angle (degrees) to the edge's screen direction (live
    /// "Midpoint approach paths": 0 is along the edge from its far end's side).
    Path(f64),
}

/// A matrix cell drawn: the crop round the target in that state, in the Part Studio.
fn cell(cx: &mut TestAppContext, target: [f64; 3], state: State) -> Vec<[u8; 3]> {
    cell_in(cx, false, target, state)
}

/// [`cell`] with Sketch 2 being edited.
fn sketch_cell(cx: &mut TestAppContext, target: [f64; 3], state: State) -> Vec<[u8; 3]> {
    cell_in(cx, true, target, state)
}

fn cell_in(cx: &mut TestAppContext, edit: bool, target: [f64; 3], state: State) -> Vec<[u8; 3]> {
    let m = matrix_studio(cx, "hover-matrix-cell");
    if edit {
        m.edit_sketch(cx);
    }
    drive(cx, &m, target, state, if target[0] > 50. { SKETCH_OTHER } else { [40., 15., 10.] })
}

/// `target` brought into `state` (`other` the other selection) and its crop.
fn drive(cx: &mut TestAppContext, m: &Matrix, target: [f64; 3], state: State, other: [f64; 3]) -> Vec<[u8; 3]> {
    let p = m.screen(cx, target);
    let rest = |cx: &mut TestAppContext| {
        // The pointer rests on the target.
        std::thread::sleep(std::time::Duration::from_millis(120));
        m.pointer.move_to(cx, &m.view, p);
    };
    // An edge's midpoint is come onto as a hand does: a jump there lights the whole edge first (feel_tests
    // a_jump_to_an_edges_middle_lights_the_edge_until_the_next_move).
    let onto = |cx: &mut TestAppContext| if target == MID { approach(cx, m, p) } else { m.pointer.move_to(cx, &m.view, p) };
    match state {
        State::Rest => m.park(cx),
        State::Hovered => {
            onto(cx);
            rest(cx);
        }
        State::Selected | State::SelectedHovered => {
            onto(cx);
            rest(cx);
            m.pointer.click(cx, &m.view, p);
            m.park(cx);
            if state == State::SelectedHovered {
                onto(cx);
            }
        }
        State::HoveredOtherSelected => {
            let other = m.screen(cx, other);
            m.pointer.move_to(cx, &m.view, other);
            m.pointer.click(cx, &m.view, other);
            m.park(cx);
            onto(cx);
            rest(cx);
        }
        State::HoveredWith(at) => {
            let q = m.screen(cx, at);
            m.pointer.move_to(cx, &m.view, q);
            rest(cx);
            m.pointer.move_to(cx, &m.view, q);
            m.pointer.click(cx, &m.view, q);
            m.park(cx);
            m.pointer.move_to(cx, &m.view, p);
            rest(cx);
        }
        State::Arrived | State::ArrivedOnSelectedEdge => {
            let along = m.screen(cx, [target[0] - 6., target[1], target[2]]);
            m.pointer.move_to(cx, &m.view, along);
            if state == State::ArrivedOnSelectedEdge {
                m.pointer.click(cx, &m.view, along);
            }
            for k in 1..=6 {
                m.pointer.move_to(cx, &m.view, along + (p - along) * (k as f64 / 6.0));
            }
        }
        State::Path(deg) => {
            let d = (m.screen(cx, [target[0] + 10., target[1], target[2]]) - p).normalize();
            let r = deg.to_radians();
            let from = DVec2::new(d.x * r.cos() - d.y * r.sin(), d.x * r.sin() + d.y * r.cos()) * 40.0;
            for k in 0..=20 {
                m.pointer.move_to(cx, &m.view, (p + from * (1.0 - k as f64 / 20.0)).round());
            }
            rest(cx);
        }
    }
    m.crop(cx, p)
}

const VERTEX: [f64; 3] = [40., 0., 20.];
const EDGE: [f64; 3] = [10., 0., 20.];
const MID: [f64; 3] = [20., 0., 20.];
const FACE: [f64; 3] = [12., 12., 20.];
const SK_POINT: [f64; 3] = [60., 25., 0.];
const SK_CENTRE: [f64; 3] = [100., 20., 0.];
const SK_LINE: [f64; 3] = [66., 5., 0.];
const SK_LINEMID: [f64; 3] = [75., 5., 0.];
const SK_LINEEND: [f64; 3] = [90., 5., 0.];
const SK_ARC: [f64; 3] = [75.5659, 22.98, 0.];

/// Pixels of the crop within `r` px of its centre (the pointer's hotspot).
fn near_centre(crop: &[[u8; 3]], r: f64) -> impl Iterator<Item = [u8; 3]> + '_ {
    crop.iter().enumerate().filter(move |(i, _)| DVec2::new((i % 80) as f64 - 40.0, (i / 80) as f64 - 40.0).length() <= r).map(|(_, c)| *c)
}

// All of the matrix again, in a process of its own, in the look this one doesn't show.
#[test]
fn the_matrix_in_the_other_look() {
    noshape_ui_test_support::run_module_in_the_other_look(module_path!(), "the_matrix_in_the_other_look");
}

/// Whether the new look is on the screen: every test here runs in both ([`the_matrix_in_the_other_look`]).
fn new() -> bool {
    noshape_scene::view_look::new_look()
}

/// Through a lit mark Classic shows what is under it (`classic`); the new look's is solid, all of its own colour (`lit`).
fn through(classic: u32, lit: u32) -> u32 {
    by_look(classic, lit)
}

/// A plain part's top in the new look: its colour under the view's light.
const LIT_TOP: u32 = 0xdee2e6;
/// A sketch circle's centre at rest in the Part Studio, in the new look.
const REST_DOT: u32 = 0x8a8a8a;

/// `c`, as see-through as it is, over `under`.
fn over(under: u32, c: noshape_theme::Color) -> u32 {
    c.over(noshape_theme::Color::rgb(under)).hex()
}

/// Live's colour as the look on the screen has it: live's own in Classic, the theme's in the new look. None there for a
/// blend that only a see-through mark makes.
fn themed(rgb: u32) -> Option<u32> {
    if !new() {
        return Some(rgb);
    }
    let v = noshape_scene::palette::view();
    let (lit, sketch) = (&v.highlight, &v.sketch);
    let page = v.background.hex();
    // The planes cross, so most places have two over each other.
    let (plane, planes) = (over(page, v.plane.fill), over(over(page, v.plane.fill), v.plane.fill));
    Some(match rgb {
        0xe4aa38 | 0xf0bb58 | 0xda961b | 0xd9a235 => lit.selected_fill.hex(),
        0xf5f8fa => plane,
        0xedf2f6 => planes,
        0xfdd385 | 0xf9d183 => over(plane, v.plane.selected),
        0xfacf7d => over(planes, v.plane.selected),
        0xf0e3c6 => over(plane, v.plane.picked),
        0xe0e0e8 => over(page, v.region.fill),
        0x275eb5 => v.plane.text.hex(),
        0x999a9b => REST_DOT,
        0x99c0d7 => LIT_TOP,
        0xf4df99 => over(LIT_TOP, lit.hover_fill.with_alpha(0.4)),
        0xccc173 | 0xc2c187 => over(LIT_TOP, lit.selected_fill.with_alpha(0.5)),
        0xd2e3ed => over(LIT_TOP, v.mate.paper.with_alpha(0.55)),
        0xffc685 | 0xf6c285 | 0xf2c694 | 0xc89c96 | 0xc79b95 | 0xc79a95 | 0xe1b69a | 0xfcc484 | 0xfec788 | 0xfec889 | 0xad869d | 0xe6bd8d | 0xf4c287 | 0xe0b088 | 0xffc06a | 0xe9b68e | 0xffd8ad | 0xd1a36e => lit.hover.hex(),
        0xffa90a | 0xf6a612 | 0xf2b034 | 0xc88536 | 0xe19f36 | 0xc78435 | 0xf4a719 | 0xe89818 | 0xffab14 | 0xfca808 | 0xf8a820 | 0xf8a818 | 0xc88030 | 0xffaf25 | 0xfeac13 | 0xfdab20 | 0xad734a | 0xffc458 | 0xffc558
        | 0xffc559 | 0xd18c0b | 0xe99d21 | 0xf6be15 | 0xf7c01d => lit.selected.hex(),
        0xffd8ac => v.point.hover.center.hex(),
        0xffd65b => v.point.selected.center.hex(),
        0xffb32e => v.point.hover_on_selected.center.hex(),
        0xe1ec87 | 0xe1ec86 | 0xf1fe81 | 0xf2ff80 => lit.chip.hex(),
        0x0000d0 | 0x0404d1 | 0x0810c8 => sketch.under_defined.hex(),
        0x101112 | 0x000000 => sketch.defined.hex(),
        0xcd0000 | 0xcc0c0c | 0xcb0809 | 0xbd3039 => sketch.conflict.hex(),
        0x449ccd => v.sketch_tool.preview.hex(),
        0xffc20e => v.sketch_tool.inference.hex(),
        0xd3b4ba => over(over(page, v.region.fill), v.error.part),
        0x9c7611 => v.dimension.hover.hex(),
        0x6f5610 => v.dimension.selected.hex(),
        0xffc04c => v.edge.removed.hex(),
        0xffffff => 0xffffff,
        0xd2a674 | 0xd29015 | 0xca9f6d | 0xca890d | 0xc49867 | 0xc4960b | 0xb28a5d | 0xdd9f26 | 0xecb78a | 0xd6bd95 | 0xc3b89c | 0x002847 | 0xbed5a8 | 0x8a7581 => return None,
        _ => panic!("#{rgb:06x} has no colour of the theme's"),
    })
}

/// Whether `c` is live's colour `rgb` (within `tol` per channel), as the look on the screen has it.
fn close(c: [u8; 3], rgb: u32, tol: i32) -> bool {
    themed(rgb).is_some_and(|rgb| near_rgb(c, rgb, tol))
}

fn near_rgb(c: [u8; 3], rgb: u32, tol: i32) -> bool {
    let w = [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8];
    c.iter().zip(w).all(|(a, b)| (*a as i32 - b as i32).abs() <= tol)
}

/// A black line's pixel: every channel below `below`, or the new look's softer grey line.
fn is_line(c: [u8; 3], below: u8) -> bool {
    if !new() {
        return c.iter().all(|&v| v < below);
    }
    let (min, max) = (c.iter().min().unwrap(), c.iter().max().unwrap());
    *max < 125 && max - min < 30
}

/// Whether a colour of live's (within 24 per channel) is drawn within `r` px of the target.
fn shows(crop: &[[u8; 3]], rgb: u32, r: f64) -> bool {
    near_centre(crop, r).any(|c| close(c, rgb, 24))
}

/// Whether none of a colour of live's is drawn within `r` px of the target. In the new look a selected mark's soft side
/// passes near the hover's orange on its way to the part, so there only the hover's own colour counts: a lit mark is solid.
fn lacks(crop: &[[u8; 3]], rgb: u32, r: f64) -> bool {
    !near_centre(crop, r).any(|c| close(c, rgb, by_look(24, 3)))
}

/// A selected part's outline: live's band in Classic, the selection's colour in the new look (there the hover's orange
/// is within 40 of it).
fn part_band(c: [u8; 3], tol: i32) -> bool {
    close(c, by_look(0xffc04c, 0xffa90a), by_look(tol, 12))
}

/// The share of the crop's pixels from `r0` to `r1` px off its centre close to `rgb` (a disc's size: all of its rim).
fn ring_of(crop: &[[u8; 3]], rgb: u32, r0: f64, r1: f64) -> f64 {
    let off = |i: usize| DVec2::new((i % 80) as f64 - 40.0, (i / 80) as f64 - 40.0).length();
    let ring: Vec<[u8; 3]> = crop.iter().enumerate().filter(|(i, _)| (r0..=r1).contains(&off(*i))).map(|(_, c)| *c).collect();
    ring.iter().filter(|c| close(**c, rgb, 24)).count() as f64 / ring.len().max(1) as f64
}

/// The edge's #ffc685 hover band past an 11 px point marker (7 to 12 px out; the marker's own disc is near its colour).
fn band_beside(crop: &[[u8; 3]]) -> bool {
    band_beside_of(crop, 0xffc685)
}

/// A band of `rgb` past an 11 px point marker.
fn band_beside_of(crop: &[[u8; 3]], rgb: u32) -> bool {
    crop.iter().enumerate().any(|(i, c)| (7.0..=12.0).contains(&DVec2::new((i % 80) as f64 - 40.0, (i / 80) as f64 - 40.0).length()) && close(*c, rgb, 16))
}

/// Near-black pixels within `r` px: a dark ring or edge line (the black edge runs on past an 11 px point marker).
fn dark(crop: &[[u8; 3]], r: f64) -> usize {
    near_centre(crop, r).filter(|c| is_line(*c, 60)).count()
}

/// One test per cell of live's batches (live/psui/hover-matrix-1121 index.md, ps/*.png, sk/*.png): the colours live draws at
/// the target in that state, and those it doesn't.
macro_rules! cells {
    () => {};
    ($name:ident: $target:expr, $state:expr => edit |$crop:ident| $check:block $($rest:tt)*) => {
        #[gpui::test]
        fn $name(cx: &mut TestAppContext) {
            let Some(_gpu) = gpu_pointer() else { return };
            let $crop = sketch_cell(cx, $target, $state);
            dump(concat!("cell-", stringify!($name)), &$crop);
            $check
        }
        cells! { $($rest)* }
    };
    ($name:ident: $target:expr, $state:expr => round |$crop:ident| $check:block $($rest:tt)*) => {
        #[gpui::test]
        fn $name(cx: &mut TestAppContext) {
            let Some(_gpu) = gpu_pointer() else { return };
            let $crop = round_cell(cx, $target, $state);
            dump(concat!("cell-", stringify!($name)), &$crop);
            $check
        }
        cells! { $($rest)* }
    };
    ($name:ident: $target:expr, $state:expr => |$crop:ident| $check:block $($rest:tt)*) => {
        #[gpui::test]
        fn $name(cx: &mut TestAppContext) {
            let Some(_gpu) = gpu_pointer() else { return };
            let $crop = cell(cx, $target, $state);
            dump(concat!("cell-", stringify!($name)), &$crop);
            $check
        }
        cells! { $($rest)* }
    };
}

cells! {
    // A vertex: an 11 px see-through disc, light orange hovered (#f6c285), #f6a612 selected; hovered once selected
    // it stays the selected disc.
    vertex_hovered: VERTEX, State::Hovered => |c| {
        assert!(shows(&c, 0xf6c285, 6.0) && !shows(&c, 0xf6a612, 6.0));
    }
    vertex_selected: VERTEX, State::Selected => |c| {
        assert!(shows(&c, 0xf6a612, 6.0) && !shows(&c, 0xf6c285, 6.0));
    }
    vertex_selected_hovered: VERTEX, State::SelectedHovered => |c| {
        assert!(shows(&c, 0xf6a612, 6.0) && !shows(&c, 0xf6c285, 6.0));
    }
    // (The selected right face's #ffa90a boundary runs through the vertex.)
    vertex_hovered_other_selected: VERTEX, State::HoveredOtherSelected => |c| {
        assert!(shows(&c, 0xf6c285, 6.0));
    }
    // An edge: a 5 px band, #ffc685 hovered with the midpoint's dark marker, #ffa90a selected.
    edge_hovered: EDGE, State::Hovered => |c| {
        assert!(!lacks(&c, 0xffc685, 3.0) && !shows(&c, 0xffa90a, 3.0));
    }
    edge_selected: EDGE, State::Selected => |c| {
        assert!(shows(&c, 0xffa90a, 3.0) && lacks(&c, 0xffc685, 3.0));
    }
    edge_selected_hovered: EDGE, State::SelectedHovered => |c| {
        assert!(shows(&c, 0xffa90a, 3.0) && lacks(&c, 0xffc685, 3.0));
    }
    edge_hovered_other_selected: EDGE, State::HoveredOtherSelected => |c| {
        assert!(shows(&c, 0xffc685, 3.0) && !shows(&c, 0xffa90a, 3.0));
    }
    // The midpoint landed on, whatever the approach: only the point (light-orange ring, centre #ffd8ac), the edge black
    // (live mid-paths, the user's shot hover-point-onshape.png; a single-event jump isn't a hand's).
    mid_hovered: MID, State::Hovered => |c| {
        assert!(shows(&c, 0xf6c285, 7.0) && shows(&c, 0xffd8ac, 2.0) && !band_beside(&c) && dark(&c, 4.5) == 0, "{:?}", near_centre(&c, 2.0).collect::<Vec<_>>());
    }
    mid_hovered_other_selected: MID, State::HoveredOtherSelected => |c| {
        assert!(shows(&c, 0xf6c285, 7.0) && shows(&c, 0xffd8ac, 2.0) && !band_beside(&c) && dark(&c, 4.5) == 0);
    }
    // Selected: the yellow ring (rim #f6be15, centre #ffd65b), the edge plain.
    mid_selected: MID, State::Selected => |c| {
        assert!(shows(&c, 0xf6be15, 7.0) && shows(&c, 0xffd65b, 2.0) && lacks(&c, 0xffc685, 9.0));
    }
    // Selected and hovered: the hovered point's light-orange ring (rim #f6c285, centre #ffd8ac), the edge plain, no dark ring.
    mid_selected_hovered: MID, State::SelectedHovered => |c| {
        assert!(shows(&c, 0xf6c285, 7.0) && shows(&c, 0xffd8ac, 2.0) && dark(&c, 4.5) == 0, "{:?}", near_centre(&c, 2.0).collect::<Vec<_>>());
    }
    // Arrived along the edge: the point alone (light-orange ring), no band, no dark ring.
    mid_arrived_along_edge: MID, State::Arrived => |c| {
        assert!(shows(&c, 0xf6c285, 7.0) && shows(&c, 0xffd8ac, 2.0) && dark(&c, 4.5) == 0);
    }
    // Any path onto it, whatever the angle, lights only the point, the edge black (live mid-paths).
    mid_path_along_edge: MID, State::Path(0.0) => |c| {
        assert!(shows(&c, 0xf6c285, 7.0) && shows(&c, 0xffd8ac, 2.0) && !band_beside(&c) && dark(&c, 4.5) == 0);
    }
    mid_path_along_edge_far_side: MID, State::Path(180.0) => |c| {
        assert!(shows(&c, 0xf6c285, 7.0) && shows(&c, 0xffd8ac, 2.0) && !band_beside(&c) && dark(&c, 4.5) == 0);
    }
    mid_path_90: MID, State::Path(90.0) => |c| {
        assert!(shows(&c, 0xf6c285, 7.0) && shows(&c, 0xffd8ac, 2.0) && !band_beside(&c) && dark(&c, 4.5) == 0);
    }
    mid_path_minus_90: MID, State::Path(-90.0) => |c| {
        assert!(shows(&c, 0xf6c285, 7.0) && shows(&c, 0xffd8ac, 2.0) && !band_beside(&c) && dark(&c, 4.5) == 0);
    }
    mid_path_45: MID, State::Path(45.0) => |c| {
        assert!(shows(&c, 0xf6c285, 7.0) && shows(&c, 0xffd8ac, 2.0) && !band_beside(&c) && dark(&c, 4.5) == 0);
    }
    mid_path_135: MID, State::Path(135.0) => |c| {
        assert!(shows(&c, 0xf6c285, 7.0) && shows(&c, 0xffd8ac, 2.0) && !band_beside(&c) && dark(&c, 4.5) == 0);
    }
    // On a selected edge: a solid orange centre (#ffb32e) over the #ffa90a band, no dark outline.
    mid_arrived_on_selected_edge: MID, State::ArrivedOnSelectedEdge => |c| {
        assert!(shows(&c, 0xffb32e, 2.0) && shows(&c, 0xffa90a, 9.0) && dark(&c, 4.5) == 0);
    }
    // A face: hovered, only its 2 px boundary (#ffc685), the fill as it was; selected, fill #e4aa38.
    face_hovered: FACE, State::Hovered => |c| {
        assert!(!shows(&c, 0xffc685, 20.0) && !shows(&c, 0xe4aa38, 20.0));
        assert!(c.iter().any(|&p| close(p, 0xffc685, 24)), "its boundary in the crop");
    }
    face_selected: FACE, State::Selected => |c| {
        assert!(near_centre(&c, 20.0).all(|p| close(p, 0xe4aa38, 24)));
    }
    face_selected_hovered: FACE, State::SelectedHovered => |c| {
        assert!(near_centre(&c, 20.0).all(|p| close(p, 0xe4aa38, 24)));
    }
    face_hovered_other_selected: FACE, State::HoveredOtherSelected => |c| {
        assert!(!shows(&c, 0xffc685, 20.0) && c.iter().any(|&p| close(p, 0xffc685, 24)));
    }
    // Batch 2, a shown sketch's line in the Part Studio: the part edge's band, its grey line showing through the middle
    // (#f2c694 hovered, #f2b034 selected), not a dark one.
    sketch_line_hovered: SK_LINE, State::Hovered => |c| {
        assert!(shows(&c, 0xffc685, 3.0) && shows(&c, 0xf2c694, 1.5) && !shows(&c, 0xd2a674, 1.5) && !shows(&c, 0xffa90a, 3.0), "{:?}", near_centre(&c, 1.5).collect::<Vec<_>>());
    }
    sketch_line_selected: SK_LINE, State::Selected => |c| {
        assert!(shows(&c, 0xffa90a, 3.0) && shows(&c, 0xf2b034, 1.5) && !shows(&c, 0xd29015, 1.5), "{:?}", near_centre(&c, 1.5).collect::<Vec<_>>());
    }
    sketch_line_selected_hovered: SK_LINE, State::SelectedHovered => |c| {
        assert!(shows(&c, 0xffa90a, 3.0) && shows(&c, 0xf2b034, 1.5));
    }
    sketch_line_hovered_other_selected: SK_LINE, State::HoveredOtherSelected => |c| {
        assert!(shows(&c, 0xffc685, 3.0) && shows(&c, 0xf2c694, 1.5) && !shows(&c, 0xffa90a, 3.0));
    }
    // Its midpoint, and the arc's middle, as a part edge's: hovered only the point's light-orange ring; a click selects
    // the midpoint (yellow ring #f7c01d, centre #ffd65b), hovered then the light-orange ring.
    sketch_linemid_hovered: SK_LINEMID, State::Hovered => |c| {
        assert!(shows(&c, 0xf6c285, 7.0) && shows(&c, 0xffd8ac, 2.0) && !band_beside(&c) && dark(&c, 4.5) == 0);
    }
    sketch_linemid_selected: SK_LINEMID, State::Selected => |c| {
        assert!(shows(&c, 0xf7c01d, 7.0) && shows(&c, 0xffd65b, 2.0) && !band_beside_of(&c, 0xffa90a) && !band_beside(&c));
    }
    sketch_linemid_selected_hovered: SK_LINEMID, State::SelectedHovered => |c| {
        assert!(shows(&c, 0xf6c285, 7.0) && shows(&c, 0xffd8ac, 2.0) && !band_beside_of(&c, 0xffa90a) && dark(&c, 4.5) == 0);
    }
    sketch_linemid_hovered_other_selected: SK_LINEMID, State::HoveredOtherSelected => |c| {
        assert!(shows(&c, 0xf6c285, 7.0) && shows(&c, 0xffd8ac, 2.0) && !band_beside(&c) && dark(&c, 4.5) == 0);
    }
    sketch_linemid_path_along: SK_LINEMID, State::Path(0.0) => |c| {
        assert!(shows(&c, 0xf6c285, 7.0) && shows(&c, 0xffd8ac, 2.0) && !band_beside(&c) && dark(&c, 4.5) == 0);
    }
    sketch_arc_hovered: SK_ARC, State::Hovered => |c| {
        assert!(shows(&c, 0xf6c285, 7.0) && shows(&c, 0xffd8ac, 3.0) && dark(&c, 4.5) == 0);
    }
    sketch_arc_selected: SK_ARC, State::Selected => |c| {
        assert!(shows(&c, 0xf7c01d, 7.0) && shows(&c, 0xffd65b, 3.0) && !band_beside_of(&c, 0xffa90a));
    }
    // A sketch point (standalone, a grey ring with a white middle at rest): lit, an 11 px disc of the state colour with
    // the ring and middle showing through (centre #ffd8ac hovered, #ffc458 selected); hovered once selected it stays
    // selected. In sketch edit the same over its blue ring.
    sketch_point_hovered: SK_POINT, State::Hovered => |c| {
        assert!(shows(&c, through(0xffd8ac, 0xffc685), 1.5) && shows(&c, 0xffc685, 5.5) && shows(&c, 0xe6bd8d, 4.0) && !shows(&c, 0xffffff, 2.0), "{:?}", near_centre(&c, 5.5).collect::<Vec<_>>());
    }
    sketch_point_selected: SK_POINT, State::Selected => |c| {
        assert!(shows(&c, 0xffc458, 1.5) && shows(&c, 0xffab14, 5.5) && !shows(&c, through(0xffd8ac, 0xffc685), 3.0), "{:?}", near_centre(&c, 5.5).collect::<Vec<_>>());
    }
    sketch_point_selected_hovered: SK_POINT, State::SelectedHovered => |c| {
        assert!(shows(&c, 0xffc458, 1.5) && shows(&c, 0xffab14, 5.5) && !shows(&c, through(0xffd8ac, 0xffc685), 3.0));
    }
    sketch_point_hovered_other_selected: SK_POINT, State::HoveredOtherSelected => |c| {
        assert!(shows(&c, through(0xffd8ac, 0xffc685), 1.5) && shows(&c, 0xffc685, 5.5) && !shows(&c, 0xffffff, 2.0));
    }
    sk_point_hovered: SK_POINT, State::Hovered => edit |c| {
        assert!(shows(&c, through(0xffd8ac, 0xffc685), 1.5) && shows(&c, 0xffc685, 5.5) && !shows(&c, 0xffffff, 2.0), "{:?}", near_centre(&c, 5.5).collect::<Vec<_>>());
    }
    sk_point_selected: SK_POINT, State::Selected => edit |c| {
        assert!(shows(&c, 0xffc558, 1.5) && shows(&c, 0xffab14, 5.5) && !shows(&c, 0xffffff, 2.0), "{:?}", near_centre(&c, 5.5).collect::<Vec<_>>());
    }
    sk_point_selected_hovered: SK_POINT, State::SelectedHovered => edit |c| {
        assert!(shows(&c, 0xffc558, 1.5) && !shows(&c, through(0xffd8ac, 0xffc685), 3.0));
    }
    // A circle's centre in the Part Studio: a ~4 px grey dot at rest; lit an 11 px disc, the dot faintly through it.
    sketch_region_none: SK_CENTRE, State::Rest => |c| {
        assert!(shows(&c, 0x999a9b, 1.5), "{:?}", near_centre(&c, 3.0).collect::<Vec<_>>());
    }
    sketch_region_hovered: SK_CENTRE, State::Hovered => |c| {
        assert!(shows(&c, 0xffc685, 5.0) && shows(&c, 0xf4c287, 1.5) && !shows(&c, 0xffa90a, 5.0), "{:?}", near_centre(&c, 5.0).collect::<Vec<_>>());
    }
    sketch_region_selected: SK_CENTRE, State::Selected => |c| {
        assert!(shows(&c, 0xffa90a, 5.0) && shows(&c, 0xf4a719, 1.5) && !shows(&c, 0xffc685, 5.0), "{:?}", near_centre(&c, 5.0).collect::<Vec<_>>());
    }
    sketch_region_selected_hovered: SK_CENTRE, State::SelectedHovered => |c| {
        assert!(shows(&c, 0xffa90a, 5.0) && !shows(&c, 0xffc685, 5.0));
    }
    // A line's free end in the Part Studio (a 4 px grey dot at rest): lit an 11 px disc as a centre's (live workflow 12:
    // another sketch's end selected under the pointer ~12 px across).
    sketch_lineend_hovered: SK_LINEEND, State::Hovered => |c| {
        let (r0, r1) = by_look((4.0, 5.0), (3.0, 4.0));
        assert!(ring_of(&c, 0xffc685, r0, r1) >= 0.75, "{:?}", near_centre(&c, 5.0).collect::<Vec<_>>());
    }
    // Its size, ~12 px: orange to 5 px out (live's shot is in a sketch, its colour there not yet compared).
    sketch_lineend_selected_hovered: SK_LINEEND, State::SelectedHovered => |c| {
        let off = |i: usize| DVec2::new((i % 80) as f64 - 40.0, (i / 80) as f64 - 40.0).length();
        let ring: Vec<[u8; 3]> = c.iter().enumerate().filter(|(i, _)| by_look(4.0..=5.0, 3.0..=4.0).contains(&off(*i))).map(|(_, p)| *p).collect();
        let orange = ring.iter().filter(|p| if new() { close(**p, 0xffa90a, 24) } else { p[0] >= 240 && (160..=215).contains(&p[1]) && p[2] <= 170 }).count();
        assert!(orange * 5 >= ring.len() * 4, "{:?}", near_centre(&c, 5.0).collect::<Vec<_>>());
    }
    // Sketch edit: the band over the blue line, which shows through its middle (#c89c96 hovered, #c88536 selected) and
    // its antialiased sides (live hms1215: #e1b69a, #e19f36); no midpoint marker; a click on the line's middle takes
    // the line.
    sk_line_hovered: SK_LINE, State::Hovered => edit |c| {
        assert!(shows(&c, 0xffc685, 3.0) && shows(&c, 0xc89c96, 1.5) && shows(&c, 0xe1b69a, 1.5) && !shows(&c, 0xca9f6d, 1.5), "{:?}", near_centre(&c, 1.5).collect::<Vec<_>>());
    }
    sk_line_selected: SK_LINE, State::Selected => edit |c| {
        assert!(shows(&c, 0xffa90a, 3.0) && shows(&c, 0xc88536, 1.5) && shows(&c, 0xe19f36, 1.5) && !shows(&c, 0xca890d, 1.5), "{:?}", near_centre(&c, 1.5).collect::<Vec<_>>());
    }
    sk_line_selected_hovered: SK_LINE, State::SelectedHovered => edit |c| {
        assert!(shows(&c, 0xffa90a, 3.0) && shows(&c, 0xc88536, 1.5));
    }
    sk_line_hovered_other_selected: SK_LINE, State::HoveredOtherSelected => edit |c| {
        assert!(shows(&c, 0xffc685, 3.0) && shows(&c, 0xc89c96, 1.5) && !shows(&c, 0xffa90a, 3.0));
    }
    sk_linemid_hovered: SK_LINEMID, State::Hovered => edit |c| {
        assert!(shows(&c, 0xffc685, 3.0) && shows(&c, 0xc89c96, 1.5) && dark(&c, 6.0) == 0 && !shows(&c, 0xc49867, 6.0));
    }
    sk_linemid_selected: SK_LINEMID, State::Selected => edit |c| {
        assert!(shows(&c, 0xffa90a, 3.0) && shows(&c, 0xc88536, 1.5) && !shows(&c, 0xc4960b, 6.0));
    }
    sk_arc_hovered: SK_ARC, State::Hovered => edit |c| {
        assert!(shows(&c, 0xffc685, 3.0) && shows(&c, 0xc89c96, 2.0) && dark(&c, 6.0) == 0);
    }
    sk_arc_selected: SK_ARC, State::Selected => edit |c| {
        assert!(shows(&c, 0xffa90a, 3.0) && shows(&c, 0xc88536, 2.0));
    }
    // The matrix's other cells in sketch edit (live sk/*, measured by script): at rest the geometry is the under-defined
    // blue #0000d0, the circle's centre a blue dot over the region's #e0e0e8 fill; hovered once selected stays selected;
    // hovered with the circle selected keeps the hover look, the circle's band #ffa90a with the blue through (#c88030).
    // (The selected disc's rim over the region's fill blends to near #ffc685, live's too: compared by share, not any pixel.)
    // (Its ring 8 px across, white only inside ~1.7 px: live hms1215 none-point.)
    sk_point_none: SK_POINT, State::Rest => edit |c| {
        assert!(shows(&c, 0x0000d0, 3.5) && !shows(&c, 0xffc685, 6.0) && (new() || ring_of(&c, 0xffffff, 1.3, 1.5) < 0.5), "{:?}", near_centre(&c, 3.5).collect::<Vec<_>>());
    }
    sk_point_hovered_other_selected: SK_POINT, State::HoveredOtherSelected => edit |c| {
        assert!(shows(&c, through(0xffd8ac, 0xffc685), 1.5) && shows(&c, 0xffc685, 5.5) && !shows(&c, 0xffa90a, 6.0));
    }
    sk_line_none: SK_LINE, State::Rest => edit |c| {
        assert!(shows(&c, 0x0000d0, 1.5) && !shows(&c, 0xffc685, 6.0), "{:?}", near_centre(&c, 1.5).collect::<Vec<_>>());
    }
    sk_arc_none: SK_ARC, State::Rest => edit |c| {
        assert!(shows(&c, 0x0000d0, 2.0) && !shows(&c, 0xffc685, 6.0), "{:?}", near_centre(&c, 2.0).collect::<Vec<_>>());
    }
    sk_arc_selected_hovered: SK_ARC, State::SelectedHovered => edit |c| {
        assert!(shows(&c, 0xffa90a, 3.0) && shows(&c, 0xc88536, 2.0) && !shows(&c, 0xc89c96, 2.0));
    }
    sk_arc_hovered_other_selected: SK_ARC, State::HoveredOtherSelected => edit |c| {
        assert!(shows(&c, 0xffc685, 3.0) && shows(&c, 0xc89c96, 2.0) && !shows(&c, 0xffa90a, 6.0));
    }
    sk_circle_hovered: SKETCH_OTHER, State::Hovered => edit |c| {
        assert!(shows(&c, 0xffc685, 3.0) && shows(&c, 0xc89c96, 2.0), "{:?}", near_centre(&c, 2.0).collect::<Vec<_>>());
    }
    sk_circle_selected: SKETCH_OTHER, State::Selected => edit |c| {
        assert!(shows(&c, 0xffa90a, 3.0) && shows(&c, 0xc88536, 2.0), "{:?}", near_centre(&c, 2.0).collect::<Vec<_>>());
    }
    // Live batch 12 sketch-hover-circle-states: selected and hovered as selected.
    sk_circle_selected_hovered: SKETCH_OTHER, State::SelectedHovered => edit |c| {
        assert!(shows(&c, 0xffa90a, 3.0) && shows(&c, 0xc88536, 2.0) && !shows(&c, 0xc89c96, 2.0), "{:?}", near_centre(&c, 2.0).collect::<Vec<_>>());
    }
    sk_region_none: SK_CENTRE, State::Rest => edit |c| {
        assert!(shows(&c, 0x0810c8, 1.5) && ring_of(&c, 0xe0e0e8, 6.0, 10.0) >= 0.8, "{:?}", near_centre(&c, 8.0).collect::<Vec<_>>());
    }
    sk_region_hovered: SK_CENTRE, State::Hovered => edit |c| {
        assert!(shows(&c, 0xe0b088, 1.5) && ring_of(&c, 0xffc685, 3.5, 5.0) >= 0.6 && !shows(&c, 0xffa90a, 6.0), "{:?}", near_centre(&c, 5.0).collect::<Vec<_>>());
    }
    sk_region_selected: SK_CENTRE, State::Selected => edit |c| {
        assert!(shows(&c, 0xe89818, 1.5) && ring_of(&c, 0xffa90a, 3.5, 5.0) >= 0.6 && ring_of(&c, 0xffc685, 3.5, 5.0) < 0.2, "{:?}", near_centre(&c, 5.0).collect::<Vec<_>>());
    }
    sk_region_selected_hovered: SK_CENTRE, State::SelectedHovered => edit |c| {
        assert!(shows(&c, 0xe89818, 1.5) && ring_of(&c, 0xffa90a, 3.5, 5.0) >= 0.6 && ring_of(&c, 0xffc685, 3.5, 5.0) < 0.2);
    }
    sk_region_hovered_other_selected: SK_CENTRE, State::HoveredOtherSelected => edit |c| {
        assert!(shows(&c, 0xe0b088, 1.5) && ring_of(&c, 0xffc685, 3.5, 5.0) >= 0.6 && shows(&c, 0xffa90a, 20.0) && shows(&c, 0xc88030, 20.0));
    }
}

/// A batch 3 cell (live b3/): the matrix with Mate connector 1, Fillet 1 open at live's 1.3 mm when `dialog`, `target` in
/// `state` (the other selection: the right face, in the Fillet field the top front edge); the matrix and its crop.
fn b3_cell(cx: &mut TestAppContext, dialog: bool, target: [f64; 3], state: State) -> (Matrix, Vec<[u8; 3]>) {
    b3_cell_in(cx, dialog.then_some("fillet"), target, state)
}

/// [`b3_cell`] with `feature`'s dialog open (Fillet at 1.3 mm).
fn b3_cell_in(cx: &mut TestAppContext, feature: Option<&str>, target: [f64; 3], state: State) -> (Matrix, Vec<[u8; 3]>) {
    b3_cell_with(cx, feature, false, target, state)
}

/// [`b3_cell_in`], `rolled` with a sketch after Mate connector 1 rolled back (the bar just above the connector, as live
/// hover-matrix-1129 §2).
fn b3_cell_with(cx: &mut TestAppContext, feature: Option<&str>, rolled: bool, target: [f64; 3], state: State) -> (Matrix, Vec<[u8; 3]>) {
    let dialog = feature.is_some();
    let mut start = matrix_start(true);
    if rolled {
        let after = serde_json::json!({ "type": "newSketch", "name": "Sketch 3", "plane": "Top", "shapes": [{ "circle": [[-40, 60], [-35, 60]] }] });
        start["features"].as_array_mut().expect("features").push(after);
    }
    let m = matrix_studio_from(cx, "hover-matrix-b3-cell", start);
    wait_until(cx, m.window, |cx| !m.view.read(cx).display.connectors.is_empty());
    if rolled {
        cx.update(|cx| m.view.update(cx, |v, cx| v.set_rollback(Some(4), cx)));
        m.pointer.frames(cx, &m.view);
        m.park(cx);
    }
    if let Some(feature) = feature {
        cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_feature(feature, w, cx))).unwrap();
        draw(cx, m.window);
        let d = cx.update(|cx| m.view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).expect("the dialog");
        if feature == "fillet" {
            cx.update_window(m.window, |_, w, cx| d.update(cx, |d, cx| d.set_expr_text("radius", "1.3 mm", w, cx))).unwrap();
        }
        m.pointer.frames(cx, &m.view);
        m.park(cx);
    }
    let p = m.exact(cx, target);
    match state {
        State::Hovered => approach(cx, &m, p),
        State::Selected | State::SelectedHovered => {
            approach(cx, &m, p);
            m.pointer.click(cx, &m.view, p);
            m.park(cx);
            if state == State::SelectedHovered {
                approach(cx, &m, p);
            }
        }
        State::HoveredOtherSelected => {
            let other = m.screen(cx, if dialog { EDGE } else { [40., 15., 10.] });
            m.pointer.move_to(cx, &m.view, other);
            m.pointer.click(cx, &m.view, other);
            m.park(cx);
            approach(cx, &m, p);
        }
        _ => m.park(cx),
    }
    let crop = m.crop(cx, p);
    (m, crop)
}

/// Whether `rgb` (within 24, 2 px either way: a selected band's pure rows are 1 px) runs along the crop from its centre in
/// direction `d` (screen px), 6 to 20 px out.
fn runs_along(crop: &[[u8; 3]], d: DVec2, rgb: u32) -> bool {
    let d = d.normalize();
    (6..=20).filter(|&k| {
        let q = DVec2::new(40.0, 40.0) + d * k as f64;
        (-2..=2).flat_map(|dy| (-2..=2).map(move |dx| (dx, dy))).any(|(dx, dy)| {
            let (x, y) = (q.x.round() as i32 + dx, q.y.round() as i32 + dy);
            (0..80).contains(&x) && (0..80).contains(&y) && close(crop[(y * 80 + x) as usize], rgb, 24)
        })
    })
    .count()
        >= 10
}

/// The screen direction of a world step `d` (mm) at `at`.
fn screen_dir(cx: &mut TestAppContext, m: &Matrix, at: [f64; 3], d: [f64; 3]) -> DVec2 {
    m.screen(cx, [at[0] + d[0], at[1] + d[1], at[2] + d[2]]) - m.screen(cx, at)
}

const ORIGIN: [f64; 3] = [0., 0., 0.];
const CONNECTOR: [f64; 3] = [40., 30., 20.];

// The origin at the block's corner (live b3/ps-origin-*): the +x edge through it lights and takes the click (5 px
// #ffc685 band, #ffa90a selected); the vertical edge stays black.
#[gpui::test]
fn b3_origin_hovered(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (m, c) = b3_cell(cx, false, ORIGIN, State::Hovered);
    dump("cell-b3_origin_hovered", &c);
    let (x, z) = (screen_dir(cx, &m, ORIGIN, [5., 0., 0.]), screen_dir(cx, &m, ORIGIN, [0., 0., 5.]));
    assert!(runs_along(&c, x, 0xffc685) && !runs_along(&c, z, 0xffc685));
}

#[gpui::test]
fn b3_origin_selected(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (m, c) = b3_cell(cx, false, ORIGIN, State::Selected);
    dump("cell-b3_origin_selected", &c);
    let (x, z) = (screen_dir(cx, &m, ORIGIN, [5., 0., 0.]), screen_dir(cx, &m, ORIGIN, [0., 0., 5.]));
    assert!(runs_along(&c, x, 0xffa90a) && !runs_along(&c, z, 0xffa90a));
}

/// A selected entity hovered changes no pixel of its crop, while an unselected neighbour still lights (the
/// `*_hovered_other_selected` cells): live2 c181 ev1214-sketch-hover-state-matrix, the same rule in the Part Studio
/// (lead 12-14, P0 feel).
#[gpui::test]
fn a_selected_entity_hovered_changes_no_pixel(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    // (An edge or a sketch line hovered shows its midpoint marker, selected too: live hover-matrix-1121
        // ps/edge-selected-hovered, sketch-line-selected-hovered; the marker's own cells compare it.)
        let targets = [("vertex", VERTEX), ("face", FACE), ("sketch point", SK_POINT), ("line end", SK_LINEEND), ("region", SK_CENTRE)];
    let mut changed = Vec::new();
    for (name, target) in targets {
        let selected = cell(cx, target, State::Selected);
        let hovered = cell(cx, target, State::SelectedHovered);
        let n = selected.iter().zip(&hovered).filter(|(a, b)| a.iter().zip(b.iter()).any(|(x, y)| x.abs_diff(*y) > 6)).count();
        if n > 0 {
            dump(&format!("cell-selhov-{}-selected", name.replace(' ', "-")), &selected);
            dump(&format!("cell-selhov-{}-hovered", name.replace(' ', "-")), &hovered);
            changed.push((name, n));
        }
    }
    assert!(changed.is_empty(), "px the hover changed of the selected look: {changed:?}");
}

#[gpui::test]
fn b3_origin_selected_hovered(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (m, c) = b3_cell(cx, false, ORIGIN, State::SelectedHovered);
    dump("cell-b3_origin_selected_hovered", &c);
    let (x, z) = (screen_dir(cx, &m, ORIGIN, [5., 0., 0.]), screen_dir(cx, &m, ORIGIN, [0., 0., 5.]));
    assert!(runs_along(&c, x, 0xffa90a) && !runs_along(&c, z, 0xffa90a) && !runs_along(&c, z, 0xffc685));
}

#[gpui::test]
fn b3_origin_hovered_other_selected(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (m, c) = b3_cell(cx, false, ORIGIN, State::HoveredOtherSelected);
    dump("cell-b3_origin_hovered_other_selected", &c);
    let (x, z) = (screen_dir(cx, &m, ORIGIN, [5., 0., 0.]), screen_dir(cx, &m, ORIGIN, [0., 0., 5.]));
    assert!(runs_along(&c, x, 0xffc685) && !runs_along(&c, z, 0xffc685));
}

/// Crisp navy rim pixels (#002847 within 12): live's rim is soft, its darkest #1e4461..#26465b.
fn crisp_navy(crop: &[[u8; 3]]) -> usize {
    crop.iter().filter(|c| close(**c, 0x002847, 12)).count()
}

/// Dark navy pixels as qa's hover-matrix score classes them (hue 185..240, saturation >= 0.45, value 0.12..0.45): live's
/// soft connector rim has 41 (b3/ps-mc-hover), ours had 77 at 1.3 px.
fn navy_class(crop: &[[u8; 3]]) -> usize {
    crop.iter().filter(|&&[r, g, b]| {
        let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
        let (v, d) = (f32::from(mx) / 255.0, f32::from(mx - mn));
        if mx == 0 || d == 0.0 || mx != b { return false; }
        let h = 60.0 * ((f32::from(r) - f32::from(g)) / d + 4.0);
        (185.0..=240.0).contains(&h) && d / f32::from(mx) >= 0.45 && (0.12..0.45).contains(&v)
    }).count()
}

// Mate connector 1 (live b3/ps-mc-*): hovered, the disc's wedge #f4df99 over the background and its ring #c2c187 over
// the face, a soft navy rim, the owner's edges yellow-green #e1ec87; selected #f6da83 / #ccc173 and the owner's faces
// as they are.
#[gpui::test]
fn b3_connector_hovered(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (_m, c) = b3_cell(cx, false, CONNECTOR, State::Hovered);
    dump("cell-b3_connector_hovered", &c);
    assert!(shows(&c, 0xf4df99, 16.0) && shows(&c, 0xe1ec87, 30.0) && crisp_navy(&c) == 0, "{} crisp navy px", crisp_navy(&c));
    // Its origin vertex lit under the glyph: a ~10 px #f1fe81 disc round the corner (live ps-mc-hover: 39 px of it
    // within 5 px of the centre; the owner's three edges meeting there alone gave ours 18).
    let lit = near_centre(&c, 5.0).filter(|p| close(*p, 0xf1fe81, 16)).count();
    assert!(lit >= 30, "{lit} lit origin px");
    // The blue z-axis drawn over that disc down to the centre (qa FEEL-MC-AXIS-UNDER-DISC: live 17 px of it show, ours
    // 11 under the disc).
    let blue: Vec<usize> = (0..=42).filter(|y| (34..=46).any(|x| near_rgb(c[y * 80 + x], by_look(0x0000d0, noshape_scene::palette::view().axis.z.hex()), 60))).collect();
    assert!(blue.len() >= 15 && blue.last().is_some_and(|&y| y >= 38), "z-axis rows {blue:?} (live 17, down to the centre)");
    // Its top 20 px above the centre (live; ours 16 at 18 px long), the rim soft (live 41 navy px).
    assert!(blue.first().is_some_and(|&y| y <= 21), "z-axis rows {blue:?} (live from row 20)");
    let navy = navy_class(&c);
    assert!(new() || (25..=60).contains(&navy), "{navy} navy rim px (live 41; the new look's rim is grey)");
}

// All twelve edges of the owner show, the three hidden ones too (live2 hm1227-rowmenu-ps, two takes: the block's far lower
// corner drawn through it).
#[gpui::test]
fn b3_connector_hovered_shows_its_owners_hidden_edges(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (m, _) = b3_cell(cx, false, CONNECTOR, State::Hovered);
    let green = |c: &[[u8; 3]]| near_centre(c, 8.0).filter(|p| if new() { close(*p, 0xe1ec87, 40) } else { p[1] >= p[0] && p[0] > 190 && i32::from(p[1]) - i32::from(p[2]) > 50 }).count();
    let mut missing = Vec::new();
    for at in [[20., 30., 0.], [0., 15., 0.], [0., 30., 10.]] {
        let p = m.screen(cx, at);
        let lit = green(&m.crop(cx, p));
        if lit < 20 {
            missing.push((at, lit));
        }
    }
    assert!(missing.is_empty(), "hidden edges with too few lit px: {missing:?}");
}

#[gpui::test]
fn b3_connector_selected(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (_m, c) = b3_cell(cx, false, CONNECTOR, State::Selected);
    dump("cell-b3_connector_selected", &c);
    // (Our old owner tint: the whole top face #bed5a8, ~1000 px; the owner edges' blend with the face gives a few.)
    assert!(shows(&c, 0xccc173, 16.0) && count(&c, 0xbed5a8) < 300 && shows(&c, 0x99c0d7, 40.0) && crisp_navy(&c) == 0);
    let lit = near_centre(&c, 5.0).filter(|p| close(*p, 0xf1fe81, 16)).count();
    assert!(lit >= 30, "{lit} lit origin px (live ps-mc-selected 39)");
}

#[gpui::test]
fn b3_connector_selected_hovered(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (_m, c) = b3_cell(cx, false, CONNECTOR, State::SelectedHovered);
    dump("cell-b3_connector_selected_hovered", &c);
    assert!(shows(&c, 0xccc173, 16.0) && count(&c, 0xbed5a8) < 300);
}

#[gpui::test]
fn b3_connector_hovered_other_selected(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (_m, c) = b3_cell(cx, false, CONNECTOR, State::HoveredOtherSelected);
    dump("cell-b3_connector_hovered_other_selected", &c);
    // The selected right face is one of the owner's: its fill plain while the connector is hovered (live
    // ps-mc-otherhover-r, #d9a235 before and after, #8db0c5 on the connector).
    assert!(shows(&c, 0xf4df99, 16.0) && crisp_navy(&c) == 0 && count(&c, 0xd9a235) < 30, "{} selected fill px", count(&c, 0xd9a235));
}

/// Pixels of `rgb` (within 24) anywhere in the crop.
fn count(crop: &[[u8; 3]], rgb: u32) -> usize {
    crop.iter().filter(|c| close(**c, rgb, 24)).count()
}

// Fillet 1's field (live b3/dlg-*): the plain hover look over the dialog's preview (the 5 px #ffc685 band, its middle
// rows darker where the edge shows through, no midpoint marker; a face's #ffc685 boundary, never the muted #b28a5d);
// a corner lights the edge whose far end is nearest the eye, here the upright (hm1216-vtx3; b3 lit the top front edge,
// a sub-pixel off).
#[gpui::test]
fn b3_field_edge_hovered(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (_m, c) = b3_cell(cx, true, EDGE, State::Hovered);
    dump("cell-b3_field_edge_hovered", &c);
    assert!(shows(&c, 0xffc685, 3.0) && dark(&c, 6.0) < 4);
}

#[gpui::test]
fn b3_field_midpoint_hovered(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (_m, c) = b3_cell(cx, true, MID, State::Hovered);
    dump("cell-b3_field_midpoint_hovered", &c);
    assert!(shows(&c, 0xffc685, 3.0) && dark(&c, 6.0) < 4);
}

#[gpui::test]
fn b3_field_vertex_hovered(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (m, c) = b3_cell(cx, true, VERTEX, State::Hovered);
    dump("cell-b3_field_vertex_hovered", &c);
    let (x, z) = (screen_dir(cx, &m, VERTEX, [-5., 0., 0.]), screen_dir(cx, &m, VERTEX, [0., 0., -5.]));
    assert!(runs_along(&c, z, 0xffc685) && !runs_along(&c, x, 0xffc685));
}

#[gpui::test]
fn b3_field_face_hovered(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (_m, c) = b3_cell(cx, true, FACE, State::Hovered);
    dump("cell-b3_field_face_hovered", &c);
    assert!(count(&c, 0xffc685) > 200 && count(&c, 0xb28a5d) < 20, "{} #ffc685, {} #b28a5d", count(&c, 0xffc685), count(&c, 0xb28a5d));
}

/// White pixels of the radius arrow down-right of the edge's midpoint (live b3w: it points into the material from the
/// band), and above the band where ours stood upright.
fn arrow_px(cx: &mut TestAppContext, m: &Matrix, crop: &[[u8; 3]]) -> (usize, usize) {
    let mid = m.screen(cx, MID) - m.screen(cx, EDGE) + DVec2::new(40.0, 40.0);
    let into = screen_dir(cx, m, MID, [0., 0.707, -0.707]).normalize();
    let (mut ahead, mut behind) = (0, 0);
    for (i, c) in crop.iter().enumerate() {
        let t = (DVec2::new((i % 80) as f64, (i / 80) as f64) - mid).dot(into);
        if c.iter().all(|&v| v > 235) && (DVec2::new((i % 80) as f64, (i / 80) as f64) - mid).length() < 26.0 {
            if t > 2.0 { ahead += 1 } else if t < -3.0 { behind += 1 }
        }
    }
    (ahead, behind)
}

#[gpui::test]
fn b3_field_edge_picked(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (m, c) = b3_cell(cx, true, EDGE, State::Selected);
    dump("cell-b3_field_edge_picked", &c);
    let (ahead, behind) = arrow_px(cx, &m, &c);
    assert!(shows(&c, 0xffa90a, 3.0) && ahead >= 8 && behind == 0, "arrow px ahead {ahead}, behind {behind}");
    // The selected edge's 5 px band over the round (live dlg-edge-selected: #FFA90A at both tangent lines, #DDA027..
    // #FFAF25 between); ours was a 3 px line with the face between it and the tangent lines.
    let along = screen_dir(cx, &m, EDGE, [5., 0., 0.]);
    let run = amber_across(&c, along);
    assert!((4..=6).contains(&run), "{run} amber px across the picked edge (live 4, ours was 3)");
}

/// Amber pixels (#FFA90A over anything: r ≥ #D0, g #98..#B8, b ≤ #40) on the line through the crop's centre across
/// `along`, within 6 px.
fn amber_across(crop: &[[u8; 3]], along: DVec2) -> usize {
    let n = DVec2::new(-along.y, along.x).normalize();
    (-6..=6)
        .filter(|k| {
            let q = DVec2::new(40.0, 40.0) + n * f64::from(*k);
            let c @ [r, g, b] = crop[q.y.round() as usize * 80 + q.x.round() as usize];
            if new() {
                return close(c, 0xffa90a, 24);
            }
            r >= 0xd0 && (0x98..=0xb8).contains(&g) && b <= 0x40
        })
        .count()
}

#[gpui::test]
fn b3_field_edge_picked_hovered(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (m, c) = b3_cell(cx, true, EDGE, State::SelectedHovered);
    dump("cell-b3_field_edge_picked_hovered", &c);
    let (ahead, behind) = arrow_px(cx, &m, &c);
    assert!(shows(&c, 0xffa90a, 3.0) && !shows(&c, 0xffc685, 3.0) && ahead >= 8 && behind == 0, "arrow px ahead {ahead}, behind {behind}");
}

#[gpui::test]
fn b3_field_face_hovered_edge_picked(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (m, c) = b3_cell(cx, true, FACE, State::HoveredOtherSelected);
    dump("cell-b3_field_face_hovered_edge_picked", &c);
    let edge = m.screen(cx, EDGE) - m.screen(cx, FACE) + DVec2::new(40.0, 40.0);
    let picked = (edge.y as usize - 2..=edge.y as usize + 2).any(|y| close(c[y * 80 + edge.x as usize], 0xffa90a, 24));
    // (#b28a5d: the muted boundary gave ~80; the preview's tangent line beside the band blends to a few, live 9.
    // #ffc685: the face's own boundary only, 125 since the preview-made edges stay plain.)
    assert!(picked && count(&c, 0xffc685) > 100 && count(&c, 0xb28a5d) < 50, "{} #ffc685, {} #b28a5d", count(&c, 0xffc685), count(&c, 0xb28a5d));
    // The band over the hovered face's boundary line beside it: its core #ffaf25, 78 % over #ffc685 (qa
    // FEEL-FILLET-FACE-OVER-PICKED: ours the core #dd9f26 over the face with the 1 px line over the band).
    let column: Vec<[u8; 3]> = (edge.y as usize - 4..=edge.y as usize + 4).map(|y| c[y * 80 + edge.x as usize]).collect();
    assert!(column.iter().any(|p| close(*p, 0xffaf25, 10)) && !column.iter().any(|p| close(*p, 0xdd9f26, 10)), "across the band {column:02x?}");
    // No #ffc685 along the picked edge: the preview's tangent line 3 px over the band stays dark (live
    // hover-matrix-recheck-1123 cell 4: 0 changed px within ±7 px; the face's other edges lit).
    let near: Vec<[u8; 3]> = (edge.y as usize - 7..=edge.y as usize + 7).flat_map(|y| (edge.x as usize - 6..=edge.x as usize + 6).map(move |x| (x, y))).map(|(x, y)| c[y * 80 + x]).collect();
    assert_eq!(near.iter().filter(|p| close(**p, 0xffc685, 12)).count(), 0, "#ffc685 within 7 px of the picked edge");
}

// Select other on the top face (live uip/select-other-row-click-1..4, qa FEEL-SELECT-OTHER-LOOK): no point is drawn where
// it was asked, also once the pointer has left the click zone.
#[gpui::test]
fn select_other_draws_no_point_where_it_was_asked(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "select-other-no-point");
    let p = m.screen(cx, FACE);
    approach(cx, &m, p);
    m.view.update(cx, |v, cx| v.select_other(false, cx));
    draw(cx, m.window);
    assert!(cx.update(|cx| m.view.read(cx).ui.select_other.is_some()), "the Select other list is open");
    m.pointer.move_to(cx, &m.view, p + DVec2::new(60.0, 60.0));
    let c = m.crop(cx, p);
    dump("cell-select_other_no_point", &c);
    assert_eq!(count(&c, 0xffc20e), 0, "#ffc20e px at the asked point");
}

// A shown sketch's line right-clicked on its lit midpoint in the Part Studio: the line's menu at its midpoint, not a
// model point's (live ctx-menus-1117 sketch2-line-graphics, Add comment left out; qa MENU-SKETCH-IN-PS).
#[gpui::test]
fn a_sketch_lines_lit_midpoint_right_clicked_gives_the_lines_menu(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "sketch-linemid-menu");
    let p = m.screen(cx, SK_LINEMID);
    approach(cx, &m, p);
    assert!(cx.update(|cx| matches!(m.view.read(cx).hover, Some(Reference::Implicit { .. }))), "the midpoint lit");
    m.pointer.right_click(cx, &m.view, p);
    let rows = cx.update(|cx| m.view.read(cx).context_menu.as_ref().map(|(_, menu, _)| menu.read(cx).labels()).unwrap_or_default());
    let live = ["Edit Sketch 2…", "Show dimensions", "Show dependencies of Sketch 2…", "———", "Hide", "Hide other sketches", "Hide all sketches", "———", "Create Drawing of Sketch 2…", "———", "Select", "Select other…", "———", "Zoom to fit", "———", "Delete Sketch 2", "———", "Edit sketch appearance…"];
    assert_eq!(rows, live);
}

// Sketch 2 (on Top) edited, the block's top face right-clicked (live's on its own 10 mm block): Section view… and View normal to, no Curve/surface
// analysis… (live ctx-menus-1117 sk-model-face, Add comment left out; qa MENU-SK-MODEL-ENTITY).
#[gpui::test]
fn a_model_face_right_clicked_in_a_sketch_has_lives_menu(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "sk-model-face-menu");
    m.edit_sketch(cx);
    let p = m.screen(cx, FACE);
    approach(cx, &m, p);
    let lit = cx.update(|cx| m.view.read(cx).hover.clone());
    assert!(matches!(lit, Some(Reference::Face(_))), "the face lit: {lit:?} at {p:?}, the midpoint at {:?}", m.screen(cx, MID));
    m.pointer.right_click(cx, &m.view, p);
    let rows: Vec<String> = cx.update(|cx| m.view.read(cx).context_menu.as_ref().map(|(_, menu, _)| menu.read(cx).labels()).unwrap_or_default());
    let rows: Vec<&str> = rows.iter().map(String::as_str).filter(|l| *l != "———").collect();
    let live = ["Confirm Sketch 2", "Use", "Hide Part 1", "Isolate…", "Make transparent…", "Section view…", "Clear selection", "Select", "Select other…", "Zoom to fit", "Zoom to selection", "View normal to", "View normal to sketch plane"];
    assert_eq!(rows, live);
}

// Sketch 2 (on Top) edited, no tool: a part edge's midpoint lights as in the Part Studio, its menu the part's items
// only; off it the edge's adds Use, Curve/surface analysis…, Zoom to selection and Align view (live psui walk 5 p1a / p1b,
// Add comment left out).
#[gpui::test]
fn a_model_edges_midpoint_in_a_sketch_lights_and_has_lives_menu(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "sk-model-mid-menu");
    m.edit_sketch(cx);
    let menu = |cx: &mut TestAppContext, at: [f64; 3]| -> (Option<Reference>, Vec<String>) {
        let p = m.screen(cx, at);
        approach(cx, &m, p);
        let lit = cx.update(|cx| m.view.read(cx).hover.clone());
        m.pointer.right_click(cx, &m.view, p);
        let rows = cx.update(|cx| m.view.read(cx).context_menu.as_ref().map(|(_, menu, _)| menu.read(cx).labels()).unwrap_or_default());
        m.view.update(cx, |v, cx| v.close_context_menu(cx));
        (lit, rows.into_iter().filter(|l| l != "———").collect())
    };
    let (lit, rows) = menu(cx, MID);
    assert!(matches!(lit, Some(Reference::Implicit { .. })), "the midpoint lit: {lit:?}");
    assert_eq!(rows, ["Confirm Sketch 2", "Hide Part 1", "Isolate…", "Make transparent…", "Clear selection", "Select", "Select other…", "Zoom to fit", "View normal to sketch plane"]);
    let (lit, rows) = menu(cx, EDGE);
    assert!(matches!(lit, Some(Reference::Edge(_))), "the edge lit: {lit:?}");
    assert_eq!(rows, ["Confirm Sketch 2", "Use", "Hide Part 1", "Curve/surface analysis…", "Isolate…", "Make transparent…", "Clear selection", "Select", "Select other…", "Zoom to fit", "Zoom to selection", "View normal to sketch plane", "Align view with vertical axis"]);
}

// Live workflow 05 step 4 (qa FEEL-MENU-EDGE-STAYS-LIT): in a sketch a part edge right-clicked stays lit while its menu is
// open, the pointer gone onto the menu (ours dropped it); "Hide Part 1" has the eye-slash (MENU-HIDE-PART-ICON).
#[gpui::test]
fn a_model_edge_right_clicked_in_a_sketch_stays_lit_under_its_menu(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "sk-model-edge-menu-lit");
    m.edit_sketch(cx);
    let p = m.screen(cx, EDGE);
    approach(cx, &m, p);
    let edge = cx.update(|cx| m.view.read(cx).hover.clone()).filter(|r| matches!(r, Reference::Edge(_))).expect("the edge lit");
    m.pointer.right_click(cx, &m.view, p);
    m.pointer.move_to(cx, &m.view, p + DVec2::new(60.0, 40.0));
    draw(cx, m.window);
    let (lit, icon) = cx.update(|cx| {
        let v = m.view.read(cx);
        let icon = v.context_menu.as_ref().and_then(|(_, menu, _)| menu.read(cx).named_icon("Hide Part 1").map(|n| n.to_string()));
        (v.highlighted_hover(cx), icon)
    });
    assert_eq!((lit, icon.as_deref()), (vec![edge], Some("eye-off")), "(lit with the menu open, Hide Part 1's icon)");
}

// The Part Studio, the top face selected: the hand path to an edge's midpoint lights it, the click adds it to the face,
// and the right-click gives the part's menu ending in "Add appearance to face…" (live psui walk 5 p2a-p2d).
#[gpui::test]
fn a_midpoint_clicked_with_a_face_selected_joins_it(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "ps-mid-with-face");
    let f = m.screen(cx, FACE);
    approach(cx, &m, f);
    m.pointer.click(cx, &m.view, f);
    let p = m.screen(cx, MID);
    approach(cx, &m, p);
    m.pointer.click(cx, &m.view, p);
    let sel = cx.update(|cx| m.view.read(cx).selection.clone());
    assert!(sel.len() == 2 && matches!(sel[0], Reference::Face(_)) && matches!(sel[1], Reference::Implicit { .. }), "the face and the midpoint: {sel:?}");
    m.pointer.right_click(cx, &m.view, p);
    let rows: Vec<String> = cx.update(|cx| m.view.read(cx).context_menu.as_ref().map(|(_, menu, _)| menu.read(cx).labels()).unwrap_or_default());
    let rows: Vec<&str> = rows.iter().map(String::as_str).filter(|l| *l != "———").collect();
    assert_eq!(rows.first().copied(), Some("Edit Extrude 1…"), "{rows:?}");
    assert_eq!(rows.last().copied(), Some("Add appearance to face…"), "{rows:?}");
}

// Live hm1228-appsel s48: Extrude 1 selected in the list, a face right-clicked: "Add appearance to 2 selections…"; with a
// sketch selected too (-appsel3 s15-18) its own row comes before.
#[gpui::test]
fn a_faces_appearance_row_counts_the_selected_features(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "ps-face-with-features");
    let p = m.screen(cx, FACE);
    let id = |cx: &mut TestAppContext, name: &str| cx.update(|cx| m.view.read(cx).studio(cx).and_then(|s| s.features.iter().find(|f| f.name == name).map(|f| f.id))).unwrap();
    let (sketch, extrude) = (id(cx, "Sketch 2"), id(cx, "Extrude 1"));
    let mut seen = Vec::new();
    for features in [vec![], vec![extrude], vec![sketch, extrude]] {
        m.view.update(cx, |v, _| v.selected_features = features);
        approach(cx, &m, p);
        m.pointer.right_click(cx, &m.view, p);
        let rows = cx.update(|cx| m.view.read(cx).context_menu.as_ref().map(|(_, menu, _)| menu.read(cx).labels()).unwrap_or_default());
        seen.push(rows.into_iter().filter(|r| r.contains("appearance")).collect::<Vec<_>>());
        m.view.update(cx, |v, cx| v.close_context_menu(cx));
    }
    assert_eq!(seen, [
        vec!["Edit appearance for Part 1…", "Add appearance to face…"],
        vec!["Edit appearance for Part 1…", "Add appearance to 2 selections…"],
        vec!["Edit appearance for Part 1…", "Edit sketch appearance…", "Add appearance to 2 selections…"],
    ]);
}

// Sketch 2 (on Top) edited, a right-click on Top's square where nothing else is (live qa walk 5 b-rclick-75-40,
// ctx-menus-1117 sk-empty and sk-tool-line-active, Add comment left out; qa MENU-SK-SKETCH-PLANE): unlit at rest, it
// gives the Top plane's menu and is lit while that is open; with the Line tool, Escape line first.
#[gpui::test]
fn the_sketchs_own_plane_right_clicked_gives_its_menu(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "sk-own-plane-menu");
    m.edit_sketch(cx);
    let p = m.screen(cx, [75., 40., 0.]);
    let plane = ["Confirm Sketch 2", "Hide Top plane", "Hide other planes", "Hide all planes", "Section view…", "Clear selection", "Select", "Select other…", "Zoom to fit", "Zoom to selection", "View normal to", "View normal to sketch plane"];
    let mut wrong = Vec::new();
    for (tool, first) in [(Tool::Select, None), (Tool::Line, Some("Escape line"))] {
        cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.activate_tool(tool, w, cx))).unwrap();
        approach(cx, &m, p);
        if let Some(h) = cx.update(|cx| m.view.read(cx).hover.clone()) {
            wrong.push(format!("{tool:?}: {h:?} lit at rest"));
        }
        m.pointer.right_click(cx, &m.view, p);
        let rows: Vec<String> = cx.update(|cx| m.view.read(cx).context_menu.as_ref().map(|(_, menu, _)| menu.read(cx).labels()).unwrap_or_default());
        let rows: Vec<&str> = rows.iter().map(String::as_str).filter(|l| *l != "———").collect();
        let want: Vec<&str> = first.into_iter().chain(plane).collect();
        if rows != want {
            wrong.push(format!("{tool:?}: {rows:?}"));
        }
        let lit = cx.update(|cx| m.view.read(cx).ui.menu_target.clone());
        if lit != Some(Reference::Plane(DatumPlane::Top)) {
            wrong.push(format!("{tool:?}: {lit:?} lit under the menu"));
        }
        // Drawn lit (live workflow 40, qa FEEL-SKETCH-RCLICK-PLANE-LIT: the plane's outline orange under the menu).
        let edge = cx.update(|cx| {
            let v = m.view.read(cx);
            let vp = v.viewport.read(cx);
            let pl = v.display.planes.iter().find(|q| q.reference == Reference::Plane(DatumPlane::Top))?;
            [(0.0, -1.0), (0.0, 1.0), (-1.0, 0.0), (1.0, 0.0)].into_iter().filter_map(|(u, w)| vp.project(pl.corner(u, w))).find(|s| s.x > 60.0 && s.y > 60.0 && s.x < vp.size().x - 60.0 && s.y < vp.size().y - 60.0)
        });
        let Some(edge) = edge else {
            wrong.push(format!("{tool:?}: no edge of the Top plane on screen"));
            continue;
        };
        // (The new look's line is thinner, most of it soft: its warm pixels.)
        let lit_px_of = |c: &[[u8; 3]]| if new() { c.iter().filter(|p| i32::from(p[0]) - i32::from(p[2]) >= 60).count() } else { count(c, 0xffc685) };
        let open = m.crop(cx, edge);
        dump(&format!("cell-plane_menu_{tool:?}"), &open);
        let lit_px = lit_px_of(&open);
        m.view.update(cx, |v, cx| v.close_context_menu(cx));
        m.park(cx);
        let rest_px = lit_px_of(&m.crop(cx, edge));
        if lit_px < 40 || rest_px > 0 {
            wrong.push(format!("{tool:?}: the plane's border not drawn lit under the menu ({lit_px} #ffc685 px open, {rest_px} closed)"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

// A new Extrude on the block's top face, its 25 mm preview over the block (live walk6-2 preview-hover, qa
// FEEL-PREVIEW-HOVER-LIT): the preview's front face lights nothing where the block wasn't; the block's own front face
// below lights.
#[gpui::test]
fn an_extrudes_preview_face_lights_nothing(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "preview-hover");
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    let p = m.screen(cx, FACE);
    approach(cx, &m, p);
    m.pointer.click(cx, &m.view, p);
    wait_until(cx, m.window, |cx| m.view.read(cx).ui.preview_before.is_some() && !m.view.read(cx).ui_busy());
    let hover_at = |cx: &mut TestAppContext, mm: [f64; 3]| {
        m.park(cx);
        let q = m.screen(cx, mm);
        approach(cx, &m, q);
        cx.update(|cx| m.view.read(cx).hover.clone())
    };
    let on_preview = hover_at(cx, [20., 0., 32.]);
    assert_eq!(on_preview, None, "on the preview's front face");
    let on_block = hover_at(cx, [20., 0., 8.]);
    assert!(matches!(on_block, Some(Reference::Face(_))), "on the block's front face: {on_block:?}");
}

// A Fillet's own preview isn't pickable (live 10-27 PREVIEW-SELF-PICK, behaviours "qa (2026-10-27, P2)"): with the
// top-front edge at 5 mm, the rounded band's upper half hovers the original top face, its lower half the original front
// face, and a click adds "Face of Extrude 1": no "deleted feature" chip, the field and title not red, ✓ enabled.
#[gpui::test]
fn a_fillets_preview_band_picks_the_faces_it_was_built_on(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "preview-self-pick");
    draw(cx, m.window);
    let hover_at = |cx: &mut TestAppContext, mm: [f64; 3]| {
        m.park(cx);
        let q = m.screen(cx, mm);
        approach(cx, &m, q);
        cx.update(|cx| m.view.read(cx).hover.clone())
    };
    let top = hover_at(cx, FACE).expect("the top face");
    let front = hover_at(cx, [20., 0., 8.]).expect("the front face");
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
    draw(cx, m.window);
    let p = m.exact(cx, EDGE);
    approach(cx, &m, p);
    m.pointer.click(cx, &m.view, p);
    let d = cx.update(|cx| m.view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).expect("the Fillet dialog");
    cx.update(|cx| d.update(cx, |d, cx| d.set_value("radius", noshape_model::ParamValue::Expr(noshape_units::ExprValue::new("5 mm")), cx)));
    wait_until(cx, m.window, |cx| m.view.read(cx).ui.preview_before.is_some() && !m.view.read(cx).ui_busy());
    // The band: centre (y 5, z 15), radius 5; 5° and 80° down from its top tangent line (clear of the picked edge drawn
    // through its middle) and of the radius arrow at the edge's midpoint (x 20).
    let (a, b) = (5f64.to_radians(), 80f64.to_radians());
    let upper = [32., 5. - 5. * a.sin(), 15. + 5. * a.cos()];
    let lower = [32., 5. - 5. * b.sin(), 15. + 5. * b.cos()];
    assert_eq!(hover_at(cx, upper).as_ref(), Some(&top), "the band's upper half");
    assert_eq!(hover_at(cx, lower).as_ref(), Some(&front), "the band's lower half");
    let q = m.screen(cx, upper);
    approach(cx, &m, q);
    m.pointer.click(cx, &m.view, q);
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
    draw(cx, m.window);
    let s = cx.update_window(m.window, |_, w, cx| m.view.read(cx).ui_state(w, cx)).unwrap();
    let field = &s["dialog"]["fields"].as_array().expect("fields")[0];
    let items: Vec<&str> = field["items"].as_array().expect("chips").iter().filter_map(|i| i.as_str()).collect();
    assert_eq!(items.len(), 2, "{items:?}");
    assert_eq!(items[1], "Face of Extrude 1", "{items:?}");
    assert_eq!((field["state"].as_str(), s["dialog"]["titleState"].as_str(), s["dialog"]["ok"].as_str()), (Some("ok"), Some("ok"), Some("enabled")));
}

// Live hd579-extrude s23: a New Extrude 1 mm off the block's top face; a click just past the face's back edge lands on
// the preview's side there, and takes the held face out of Faces and sketch regions to extrude, as a click on the face
// does.
#[gpui::test]
fn a_click_past_a_held_faces_edge_on_the_preview_takes_the_face_out(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "preview-cap-click");
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    let p = m.screen(cx, FACE);
    approach(cx, &m, p);
    m.pointer.click(cx, &m.view, p);
    let d = cx.update(|cx| m.view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).expect("the Extrude dialog");
    cx.update(|cx| d.update(cx, |d, cx| {
        d.set_value("operationType", noshape_model::ParamValue::Enum("NEW".into()), cx);
        d.set_value("depth", noshape_model::ParamValue::Expr(noshape_units::ExprValue::new("1 mm")), cx);
    }));
    wait_until(cx, m.window, |cx| m.view.read(cx).ui.preview_before.is_some() && !m.view.read(cx).ui_busy());
    let held = |cx: &mut TestAppContext| cx.update(|cx| d.read(cx).selected_refs().len());
    assert_eq!(held(cx), 1, "the top face held");
    m.park(cx);
    // (Two pixels past the edge: off the face, on the preview, where the ui-parity runner's rounded click landed.)
    let (edge, past) = (m.exact(cx, [20., 30., 20.]), m.exact(cx, [20., 31., 20.]));
    let q = edge + (past - edge).normalize() * 2.0;
    approach(cx, &m, q);
    m.pointer.click(cx, &m.view, q);
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
    assert_eq!(held(cx), 0, "the top face taken out");
}

// Live hd579-extrude-field-measure s25 (two-blocks, fit): Extrude opened on Part 1's top, at 1 mm, New once Part 2's top is
// added; a click on Part 2's back top edge, under the preview's end cap, takes that face out and the op back to Add.
#[gpui::test]
fn an_edge_click_on_a_held_face_under_the_preview_takes_the_face_out(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let m = matrix_studio_from(cx, "preview-edge-held", starts["two-blocks"].clone());
    gpui_kit::VisualTestContext::from_window(m.window, cx).simulate_keystrokes("f");
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
    draw(cx, m.window);
    // (The take's set-up: Part 1's top, an edge and a vertex selected, Extrude opened on them: Add, 1 mm, then Part 2's
    // top added turns it New.)
    for at in [[15., 30., 20.], [40., 0., 6.], [0., 0., 20.]] {
        let p = m.screen(cx, at);
        approach(cx, &m, p);
        m.pointer.click(cx, &m.view, p);
        wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
    }
    assert_eq!(cx.update(|cx| m.view.read(cx).selection.len()), 3, "face, edge and vertex selected");
    gpui_kit::VisualTestContext::from_window(m.window, cx).simulate_keystrokes("[");
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    let d = cx.update(|cx| m.view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).expect("the Extrude dialog");
    cx.update(|cx| d.update(cx, |d, cx| d.set_value("depth", noshape_model::ParamValue::Expr(noshape_units::ExprValue::new("1 mm")), cx)));
    wait_until(cx, m.window, |cx| m.view.read(cx).ui.preview_before.is_some() && !m.view.read(cx).ui_busy());
    let held = |cx: &mut TestAppContext| cx.update(|cx| d.read(cx).selected_refs().iter().filter(|r| matches!(r, Reference::Face(_))).count());
    let op = |cx: &mut TestAppContext| cx.update(|cx| format!("{:?}", d.read(cx).feature.params.0.get("operationType")));
    assert_eq!(held(cx), 1, "Part 1's top taken from the selection");
    let p = m.screen(cx, [72., 12., 10.]);
    approach(cx, &m, p);
    m.pointer.click(cx, &m.view, p);
    wait_until(cx, m.window, |cx| m.view.read(cx).ui.preview_before.is_some() && !m.view.read(cx).ui_busy());
    assert_eq!((held(cx), op(cx).as_str()), (2, r#"Some(Enum("NEW"))"#), "Part 2's top added: New");
    m.park(cx);
    // (Just past the edge, on the preview's end cap: the face isn't under the pointer, but within the pick's reach.)
    let p = m.screen(cx, [66., 20., 10.]) - DVec2::new(0.0, 2.0);
    let (cap, under) = cx.update(|cx| (m.view.read(cx).over_preview_end_cap(p, cx), m.view.read(cx).before_held_face_under(p, cx).is_some()));
    assert!(cap && !under, "the pointer on the end cap past the face's edge (cap {cap}, face under {under})");
    approach(cx, &m, p);
    // (Lit there, as the click takes it: live s25 lights Part 2's top.)
    let (lit, near) = cx.update(|cx| (m.view.read(cx).hover.clone(), m.view.read(cx).before_held_face_near(p, cx).map(|t| t.reference)));
    assert!(near.is_some() && lit == near, "the held face past its edge lit: {lit:?}, near {near:?}");
    m.pointer.click(cx, &m.view, p);
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
    assert_eq!(held(cx), 1, "the small block's face taken out ({})", op(cx));
    assert_eq!(op(cx), r#"Some(Enum("ADD"))"#, "back to Add");
}

// Delete part's preview (live 10-27 delete-preview, behaviours "psui (10-27) Delete part preview"): at the slider's
// rest, 0 and 1 the only orange (255,192,76) is the part's silhouette; its inner edges never are. The fill is a pale
// ghost at rest (top (198,208,230)), the normal part at 0. At 1 the part stays about a quarter opaque (live
// dp59-reclick-deselect "two"), seen on its front face, which differs from what is behind it in both looks.
#[gpui::test]
fn delete_parts_preview_outlines_only_the_silhouette(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "delete-preview-look");
    draw(cx, m.window);
    m.park(cx);
    let (outline, inner, top) = (m.exact(cx, [20., 0., 0.]).round(), m.exact(cx, [20., 0., 20.]).round(), m.exact(cx, [20., 15., 20.]).round());
    let at = |f: &(u32, u32, Vec<[u8; 3]>), p: DVec2| f.2[(p.y as u32 * f.0 + p.x as u32) as usize];
    let orange = |f: &(u32, u32, Vec<[u8; 3]>), p: DVec2, r: i32| {
        (-r..=r).flat_map(|y| (-r..=r).map(move |x| p + DVec2::new(f64::from(x), f64::from(y)))).filter(|&q| close(at(f, q), 0xffc04c, 24)).count()
    };
    let front = m.exact(cx, [20., 0., 10.]).round();
    let faces = |f: &(u32, u32, Vec<[u8; 3]>)| (at(f, top), at(f, front));
    let (part_top, part_front) = faces(&m.frame(cx));
    let body = cx.update(|cx| m.view.read(cx).display.bodies.iter().find(|b| b.name == "Part 1").map(|b| b.id.clone()).expect("Part 1"));
    let show = |cx: &mut TestAppContext, hidden: bool| {
        m.view.update(cx, |v, cx| v.set_visibility(&[Reference::Body(body.clone())], hidden, cx));
        wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy() && m.view.read(cx).display.bodies.iter().any(|b| b.name == "Part 1" && b.hidden == hidden));
        faces(&m.frame(cx))
    };
    let ((_, behind), again) = (show(cx, true), show(cx, false));
    let sum = |c: [u8; 3]| c.iter().map(|v| f64::from(*v)).sum::<f64>();
    let left = |c: [u8; 3]| (sum(behind) - sum(c)) / (sum(behind) - sum(part_front));
    assert!(sum(behind) - sum(part_front) > 60.0 && again == (part_top, part_front), "Part 1 hidden: {behind:?}, shown again: {again:?} (before {part_top:?}, {part_front:?})");
    m.view.update(cx, |v, _| v.selection = vec![Reference::Body(body.clone())]);
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_feature("deleteBodies", w, cx))).unwrap();
    wait_until(cx, m.window, |cx| {
        let v = m.view.read(cx);
        !v.ui_busy() && v.ui.preview_before.is_some() && v.ui.removed_outline.as_ref().is_some_and(|(_, o)| o.is_some())
    });
    let mut wrong = Vec::new();
    for (name, t) in [("rest", None), ("0", Some(0.0)), ("1", Some(1.0))] {
        if let Some(t) = t {
            m.view.update(cx, |v, cx| {
                v.ui.preview_opacity = t;
                v.refresh_scene(false, cx);
            });
        }
        let f = m.frame(cx);
        let (o, i, fill) = (orange(&f, outline, 4), orange(&f, inner, 3), at(&f, top));
        if o < 3 || i > 0 {
            wrong.push(format!("{name}: {o} orange px on the silhouette (want ≥ 3), {i} on the front top edge (want 0)"));
        }
        let want = match name {
            "rest" => near_rgb(fill, 0xc6d0e6, 24),
            "0" => fill.iter().zip(part_top).all(|(a, b)| a.abs_diff(b) <= 12),
            _ => (0.15..=0.4).contains(&left(at(&f, front))) && (new() || fill.iter().zip(part_top).any(|(a, b)| a.abs_diff(b) > 40)),
        };
        m.dump(cx, &format!("cell-delete_parts-{name}"), top);
        if !want {
            wrong.push(format!("{name}: the top reads {fill:?} (the part's own {part_top:?}), its front {:?} ({part_front:?}, nothing there {behind:?})", at(&f, front)));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

// Shell 1 with the block's top face in Faces to remove, its centre clicked again (live walk6-3 shell-reclick, qa
// FEEL-SHELL-RECLICK-REMOVED-FACE): resting there lights nothing new, the click takes the face out of the field.
#[gpui::test]
fn a_shells_removed_face_clicked_again_leaves_the_field(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "shell-reclick");
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_feature("shell", w, cx))).unwrap();
    let p = m.screen(cx, FACE);
    approach(cx, &m, p);
    m.pointer.click(cx, &m.view, p);
    let faces = |cx: &mut TestAppContext| cx.update(|cx| m.view.read(cx).edit.as_ref().map(|e| e.dialog.read(cx).feature.params.query("entities").len()));
    assert_eq!(faces(cx), Some(1), "the top face in the field");
    wait_until(cx, m.window, |cx| m.view.read(cx).ui.preview_before.is_some() && !m.view.read(cx).ui_busy());
    m.park(cx);
    let parked = m.crop(cx, p);
    approach(cx, &m, p);
    let rest = m.crop(cx, p);
    let changed = parked.iter().zip(&rest).filter(|(a, b)| !near_rgb(**a, u32::from_be_bytes([0, b[0], b[1], b[2]]), 8)).count();
    assert!(changed < 20, "{changed} px changed resting on the removed face");
    m.pointer.click(cx, &m.view, p);
    assert_eq!(faces(cx), Some(0), "the field after the click");
}

// Delete face with the block's filleted corner in Delete faces, the corner clicked again (live df144-pick-twice s11):
// the healed preview's side face there is one it changed, so the click takes the fillet face out, not the side face in.
#[gpui::test]
fn a_deleted_fillet_face_clicked_again_leaves_the_field(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let mut start = matrix_start(false);
    let fillet = serde_json::json!({ "type": "fillet", "name": "Fillet 1", "params": { "entities": ["edge through [40, 0, 10]"], "radius": "8 mm" } });
    start["features"].as_array_mut().expect("features").push(fillet);
    let m = matrix_studio_from(cx, "delete-face-reclick", start);
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_feature("deleteFace", w, cx))).unwrap();
    let p = m.screen(cx, [32. + 8. * std::f64::consts::FRAC_1_SQRT_2, 8. - 8. * std::f64::consts::FRAC_1_SQRT_2, 10.]);
    approach(cx, &m, p);
    m.pointer.click(cx, &m.view, p);
    let faces = |cx: &mut TestAppContext| cx.update(|cx| m.view.read(cx).edit.as_ref().map(|e| e.dialog.read(cx).feature.params.query("deleteFaces").len()));
    assert_eq!(faces(cx), Some(1), "the fillet face in the field");
    wait_until(cx, m.window, |cx| m.view.read(cx).ui.preview_before.is_some() && !m.view.read(cx).ui_busy());
    m.park(cx);
    approach(cx, &m, p);
    m.pointer.click(cx, &m.view, p);
    assert_eq!(faces(cx), Some(0), "the field after the click on the healed corner");
}

// The line the Line tool's snap lands on (live sk/inference-on-line-at, qa FEEL-SKETCH-BAND-MIDDLE inf-on-line): lit as
// hovered, the blue line through the band's middle (live #c79a95), not an opaque #ecb78a / #ffc685 line.
#[gpui::test]
fn the_line_a_snap_lands_on_is_lit_as_hovered(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "inference-on-line");
    m.edit_sketch(cx);
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.activate_tool(Tool::Line, w, cx))).unwrap();
    let start = m.screen(cx, [45., -10., 0.]);
    m.pointer.move_to(cx, &m.view, start);
    m.pointer.click(cx, &m.view, start);
    let p = m.screen(cx, SK_LINE);
    approach(cx, &m, p);
    let lit = cx.update(|cx| m.view.read(cx).sketch.as_ref().is_some_and(|ed| !ed.inference_lit(&m.view.read(cx).sketch_data(cx).expect("sketch data").sketch).is_empty()));
    assert!(lit, "the snap lands on the line");
    let c = m.crop(cx, p);
    dump("cell-inference_on_line", &c);
    // Along the line 8 to 14 mm on from the pointer, clear of the rubber band and the cursor's glyphs.
    let (mut through, mut opaque) = (0, 0);
    for k in 0..=12 {
        let q = m.screen(cx, [SK_LINE[0] + 8.0 + 0.5 * k as f64, 5., 0.]) - p + DVec2::new(40.0, 40.0);
        let col = (q.y as usize - 1..=q.y as usize + 1).map(|y| c[y * 80 + q.x as usize]);
        through += col.clone().any(|c| close(c, 0xc79a95, 20)) as usize;
        opaque += col.filter(|c| close(*c, 0xecb78a, 12)).count();
    }
    assert!(through >= 8 && opaque == 0, "{through} of 13 samples blue through, {opaque} px #ecb78a");
}

// Live hover-matrix-recheck-1123 cells 1-3: the Line tool's end snapped onto a point, a midpoint or a line lies under the
// lit target (the point's disc #C3B89C, the band #D6BD95 at the pointer); no solid #449CCD dot on top.
#[gpui::test]
fn the_line_end_dot_lies_under_the_lit_target(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    for (name, target) in [("point", SK_POINT), ("midpoint", SK_LINEMID), ("line", SK_LINE)] {
        let m = matrix_studio(cx, &format!("inference-end-dot-{name}"));
        m.edit_sketch(cx);
        cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.activate_tool(Tool::Line, w, cx))).unwrap();
        let start = m.screen(cx, [45., -10., 0.]);
        m.pointer.move_to(cx, &m.view, start);
        m.pointer.click(cx, &m.view, start);
        let p = m.screen(cx, target);
        approach(cx, &m, p);
        let c = m.crop(cx, p);
        dump(&format!("cell-inference_end_dot_{name}"), &c);
        let blue = near_centre(&c, 2.0).filter(|q| close(*q, 0x449ccd, 30)).count();
        let under = near_centre(&c, 1.0).filter(|q| close(*q, if name == "point" { 0xc3b89c } else { 0xd6bd95 }, 30)).count();
        // (In the new look the disc and the band have one colour, a third of the dot through it.)
        let v = noshape_scene::palette::view();
        let through = over(v.sketch_tool.preview.hex(), v.highlight.hover.with_alpha(0.68));
        let under = if new() { near_centre(&c, 1.0).filter(|q| near_rgb(*q, through, 12)).count() } else { under };
        assert!(blue == 0 && under >= 1, "{name}: {blue} #449ccd px on top, {under} px of the dot under the lit target");
        close_windows(cx);
    }
}

const SK_LINESTART: [f64; 3] = [60., 5., 0.];

fn sketch_blue(c: [u8; 3]) -> bool {
    if new() {
        return close(c, 0x0000d0, 40);
    }
    c[2] >= 180 && c[0] <= 90 && c[1] <= 90
}

// Combined states in sketch edit (live skasm/hm-sk-1122 c1a): a selected line's band covers its own unlit end point (the
// blue line through its middle, #c78436, no blue dot on top); the end hovered, its light-orange disc (rim #fec788) lies
// over the band.
#[gpui::test]
fn sk_a_selected_lines_band_covers_its_end_and_the_hovered_end_lies_over_it(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "linesel-hover-end");
    m.edit_sketch(cx);
    let line = m.screen(cx, SK_LINE);
    m.pointer.move_to(cx, &m.view, line);
    m.pointer.click(cx, &m.view, line);
    m.park(cx);
    let end = m.screen(cx, SK_LINESTART);
    let c = m.crop(cx, end);
    dump("cell-sk_c1a_before", &c);
    assert!(shows(&c, 0xc88536, 1.0) && !near_centre(&c, 1.0).any(sketch_blue), "{:?}", near_centre(&c, 2.0).collect::<Vec<_>>());
    approach(cx, &m, end);
    let c = m.crop(cx, end);
    dump("cell-sk_c1a", &c);
    assert!(shows(&c, 0xfec788, 5.5) && !shows(&c, 0xc88536, 1.0) && band_beside_of(&c, 0xffa90a), "{:?}", near_centre(&c, 5.5).collect::<Vec<_>>());
}

// Line or Circle on, before the first click, over a line (live skasm/hm-sk-1122 c4a, c4d): the line's band with the blue
// through it and the coincident glyph; no preview dot at the pointer.
#[gpui::test]
fn sk_a_drawing_tool_over_a_line_lights_it_without_a_preview_dot(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "tool-hover-line");
    m.edit_sketch(cx);
    let p = m.screen(cx, SK_LINE);
    for tool in [Tool::Line, Tool::Circle] {
        cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.activate_tool(tool, w, cx))).unwrap();
        approach(cx, &m, p);
        let c = m.crop(cx, p);
        dump("cell-sk_c4", &c);
        assert!(shows(&c, 0xffc685, 3.0) && shows(&c, 0xc89c96, 1.5) && !shows(&c, 0x449ccd, 4.0), "{:?}: {:?}", tool, near_centre(&c, 4.0).collect::<Vec<_>>());
        m.park(cx);
    }
}


// Fillet's radius arrow stays at the edge's midpoint wherever the edge was picked (live qa walk 6 (5), walk6-m5: picks at
// (40, 5, 10) and (40, 20, 10) give pixel-identical frames; std edgeBlendCommon.fs places it at the edge's parameter 0.5).
#[gpui::test]
fn the_fillet_arrow_stays_at_the_edges_midpoint_wherever_it_was_picked(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "fillet-arrow-anchor");
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
    draw(cx, m.window);
    m.park(cx);
    let pick = |cx: &mut TestAppContext, at: [f64; 3]| {
        let p = m.exact(cx, at);
        approach(cx, &m, p);
        m.pointer.click(cx, &m.view, p);
        m.park(cx);
        cx.update(|cx| m.view.read(cx).param_arrow(cx).map(|a| a.base))
    };
    let near = pick(cx, [40., 5., 20.]).expect("the radius arrow, picked near the front end");
    let d = cx.update(|cx| m.view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).expect("the Fillet dialog");
    cx.update(|cx| d.update(cx, |d, cx| d.set_value("entities", noshape_model::ParamValue::Query(Vec::new()), cx)));
    draw(cx, m.window);
    let far = pick(cx, [40., 25., 20.]).expect("the radius arrow, picked near the back end");
    let mid = DVec3::new(0.04, 0.015, 0.02);
    assert!(near.distance(mid) < 1e-9 && far.distance(mid) < 1e-9, "{near:?} / {far:?}, the midpoint {mid:?}");
}

// Live workflow 07 (qa FEEL-PATTERN-FAIL-EDGE-RED, PATTERN-FAIL-PREVIEW): a Feature pattern of the boss whose instance
// lands off the block fails; its picked Direction edge keeps the selection orange and the instance it couldn't make is
// drawn as a red see-through body at its place (ours drew the edge #842228 and no instance).
#[gpui::test]
fn a_failing_feature_patterns_direction_stays_orange_and_its_instance_shows_red(cx: &mut TestAppContext) {
    use noshape_model::params::ParamValue;
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[-20, -15], [20, 15]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "circle": [[10, 0], [14, 0]] }] },
        { "type": "extrude", "name": "Extrude 2", "params": { "entities": ["Sketch 2 region 0"], "endBound": "BLIND", "depth": "20 mm", "operationType": "ADD", "defaultScope": true } },
    ] });
    let (window, view) = part_studio_from(cx, "pattern-fail-look", Some(start));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    let (boss, edge) = cx.update(|cx| {
        let v = view.read(cx);
        let boss = v.studio(cx).and_then(|st| st.features.iter().find(|f| f.name == "Extrude 2").map(|f| f.id)).expect("Extrude 2");
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part");
        let front_top = |a: &[f32; 3]| (a[1] + 0.015).abs() < 1e-6 && (a[2] - 0.010).abs() < 1e-6;
        let edge = b.edge_refs.iter().zip(&b.mesh.edges).find(|(_, pl)| matches!((pl.first(), pl.last()), (Some(a), Some(z)) if front_top(a) && front_top(z) && (a[0] - z[0]).abs() > 0.039));
        (boss, edge.expect("the block's front top edge").0.clone())
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("linearPattern", w, cx))).unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Linear pattern dialog").dialog.clone());
    cx.update(|cx| dialog.update(cx, |d, cx| {
        d.set_value("patternType", ParamValue::Enum("FEATURE".into()), cx);
        d.set_value("instanceFunction", ParamValue::Query(vec![Reference::Feature(boss)]), cx);
        d.user_focus_query("directionOne");
        d.add_pick(edge.clone(), cx);
    }));
    wait_until(cx, window, |cx| {
        let v = view.read(cx);
        let d = dialog.read(cx);
        !v.ui_busy() && d.feature.params.query("directionOne").len() == 1 && matches!(d.status, Some((noshape_model::display::FeatureStatus::Error, _)))
    });
    let state = cx.update(|cx| {
        let v = view.read(cx);
        let id = dialog.read(cx).feature.id;
        v.display.feature_state(id).map(|s| (s.message.clone(), s.faulty.clone(), s.error_mesh.is_some()))
    });
    let (px, w) = super::sketch_hover::settled_frame(cx, window, &view);
    let scale = w as f64 / cx.update(|cx| view.read(cx).viewport.read(cx).size().x).round();
    let rgb = |x: i32, y: i32| -> Option<[i32; 3]> {
        let o = (y.max(0) as usize * w + x.max(0) as usize) * 4;
        px.get(o..o + 3).map(|b| [b[2] as i32, b[1] as i32, b[0] as i32])
    };
    let screen = |cx: &mut TestAppContext, p: DVec3| cx.update(|cx| view.read(cx).viewport.read(cx).project(p)).map(|s| ((s.x * scale).round() as i32, (s.y * scale).round() as i32));
    let select = themed(0xffa90a).expect("one colour").to_be_bytes();
    let mut off = Vec::new();
    for k in 1..10 {
        let Some((x, y)) = screen(cx, DVec3::new(-0.020 + 0.004 * k as f64, -0.015, 0.010)) else { continue };
        let r = (2.0 * scale).ceil() as i32;
        let near = (-r..=r).flat_map(|dy| (-r..=r).map(move |dx| (dx, dy))).filter_map(|(dx, dy)| rgb(x + dx, y + dy)).any(|c| (0..3).all(|i| (c[i] - i32::from(select[i + 1])).abs() <= 24));
        if !near {
            off.push(format!("x {} mm: {:?}", -20 + 4 * k, rgb(x, y)));
        }
    }
    // The instance 25 mm on: a disc of 8 mm at (35, 0), 0..20 mm high. Red where it's seen over the white background.
    let red = (0..=8)
        .filter_map(|k| screen(cx, DVec3::new(0.035, 0.0, 0.0025 * k as f64)))
        .filter(|&(x, y)| rgb(x, y).is_some_and(|c| c[0] > c[1] + 50 && c[0] > c[2] + 40))
        .count();
    assert!(off.is_empty() && red >= 5, "the Direction edge not orange at {off:?}; {red} of 9 samples red up the instance's axis; the pattern's state {state:?}");
}

// Section view through Right (live workflow 28, qa FEEL-SECTION-PLANE-LABEL-LOOK): the planes' names stay their solid
// blue (live (39, 94, 181)), never the pale mauve ours drew (138, 117, 129).
#[gpui::test]
fn plane_names_keep_their_blue_in_a_section_view(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "section-plane-names");
    let at = cx.update(|cx| {
        let v = m.view.read(cx);
        let pl = v.display.planes.iter().find(|q| q.reference == Reference::Plane(DatumPlane::Top))?;
        // The name is 18.4 px to its ascender at any zoom (builder PLANE_NAME_ASC_PX): about its middle.
        let vp = v.viewport.read(cx);
        let px = noshape_scene::camera_ops::pixel_size_at(&vp.camera, pl.corner(-1.0, 1.0), vp.size());
        vp.project(pl.corner(-1.0, 1.0) + pl.frame.x * (22.0 * px) - pl.frame.y * (9.0 * px))
    });
    let at = at.expect("Top's name on screen").round();
    let blue = |c: &[[u8; 3]]| c.iter().filter(|p| close(**p, 0x275eb5, 48)).count();
    let plain = blue(&m.crop(cx, at));
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| {
        v.selection.clear();
        v.section_through(Reference::Plane(DatumPlane::Right), w, cx);
        v.end_section_dialog(true, w, cx);
    })).unwrap();
    m.park(cx);
    let crop = m.crop(cx, at);
    let sectioned = blue(&crop);
    let mauve = crop.iter().filter(|p| close(**p, 0x8a7581, 20)).count();
    assert!(plain > 20 && sectioned * 10 >= plain * 8 && mauve < 5, "Top's name: {plain} blue px plain, {sectioned} in the section view, {mauve} mauve");
}

// A plane's name keeps its size on screen whatever the zoom (live client: PLANE_TEXT_HEIGHT_PX 20; nav-feel-1122 cube Top,
// qa FEEL-PLANE-LABEL-NORMAL-VIEW: ours grew with the plane). Live circmid-1698 0-top-view: "Top" inks 18 rows, T's top to
// p's tail.
#[gpui::test]
fn a_plane_name_keeps_its_screen_size_at_any_zoom(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "plane-name-size");
    let mut rows = Vec::new();
    for wpp in [0.2845e-3, 0.1e-3] {
        let at = cx.update(|cx| {
            let pl = m.view.read(cx).display.planes.iter().find(|q| q.reference == Reference::Plane(DatumPlane::Top)).cloned().expect("Top");
            let vp = m.view.read(cx).viewport.clone();
            vp.update(cx, |vp, cx| {
                let size = vp.size();
                let corner = pl.corner(-1.0, 1.0);
                vp.camera.rotation = noshape_render::Camera::look_rotation(-DVec3::Z, DVec3::Y);
                vp.camera.distance = wpp * size.y / (2.0 * (vp.camera.fov_y * 0.5).tan());
                // The corner at (200, 150) from the top left.
                vp.camera.target = corner + DVec3::X * ((size.x / 2.0 - 200.0) * wpp) - DVec3::Y * ((size.y / 2.0 - 150.0) * wpp);
                vp.request_frame(cx);
                vp.project(corner).expect("the corner on screen")
            })
        });
        m.pointer.frames(cx, &m.view);
        let crop = m.crop(cx, at.round() + DVec2::new(30.0, 30.0));
        let ink: Vec<usize> = (0..80).filter(|y| (0..80).any(|x| close(crop[y * 80 + x], 0x275eb5, 48))).collect();
        let (Some(lo), Some(hi)) = (ink.first(), ink.last()) else { panic!("no name at {wpp} m/px") };
        rows.push(hi - lo + 1);
    }
    assert!(rows.iter().all(|r| (16..=20).contains(r)) && rows[0].abs_diff(rows[1]) <= 1, "Top's name {rows:?} px tall at 0.28 and 0.1 mm/px; live 18 at any zoom");
}

// Section view through Right on the bracket (live workflow 28, qa FEEL-SECTION-PLANE-LABEL-LOOK): the cut part's edges
// stay 1 px; ours outlined the opened wall and the part in ~3 px dark bands (the back faces' silhouette, which the cut
// leaves nothing in front of).
#[gpui::test]
fn a_cut_parts_edges_stay_thin_in_a_section_view(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let m = matrix_studio_from(cx, "section-thin-edges", starts["bracket"].clone());
    // The wall's front face purple (workflow 28 steps 18-21: Add appearance to face, C890FF).
    let p = m.exact(cx, [-10., 25., 20.]).round();
    approach(cx, &m, p);
    let face = cx.update(|cx| m.view.read(cx).hover.clone()).expect("the wall's face");
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| {
        v.edit_appearance(crate::part_studio::appearance::EditTarget::Faces(vec![face], None), w, cx);
        v.set_edit_color([200, 144, 255], w, cx);
    })).unwrap();
    cx.update(|cx| m.view.update(cx, |v, cx| v.accept_appearance(cx)));
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| {
        v.selection.clear();
        v.section_through(Reference::Plane(DatumPlane::Right), w, cx);
        v.end_section_dialog(true, w, cx);
    })).unwrap();
    m.park(cx);
    // Each dark pixel's thickness (its shorter run across or down), the 75th percentile: the purple face's top edge and
    // the cap's edge.
    let p75 = |crop: &[[u8; 3]]| {
        let dark = |x: i32, y: i32| (0..80).contains(&x) && (0..80).contains(&y) && crop[(y * 80 + x) as usize].iter().all(|c| *c < 80);
        let run = |x: i32, y: i32, dx: i32, dy: i32| (1..).take_while(|k| dark(x + k * dx, y + k * dy)).count() + (1..).take_while(|k| dark(x - k * dx, y - k * dy)).count() + 1;
        let mut thick: Vec<usize> = (0..80).flat_map(|y| (0..80).map(move |x| (x, y))).filter(|&(x, y)| dark(x, y)).map(|(x, y)| run(x, y, 1, 0).min(run(x, y, 0, 1))).collect();
        thick.sort_unstable();
        (thick.len(), thick.get(thick.len() * 3 / 4).copied().unwrap_or(0))
    };
    let mut wrong = Vec::new();
    for (name, at) in [("the purple face's top edge", [-10., 25., 30.]), ("the cap's edge", [0., 25., 30.])] {
        let p = m.exact(cx, at).round();
        let (n, t) = p75(&m.crop(cx, p));
        if n <= 20 || t > 2 {
            wrong.push(format!("{name}: {n} dark px, thickness p75 {t}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

// The bracket (ui-parity start), Sketch 3's rib line in front of the base's top face (live workflow 36 steps 1 / 27, qa
// FEEL-PICK-SKETCH-LINE-THROUGH-FACE): a click 8 px beside the line takes the face (live's Area 1000 mm²), 6 px the line
// (live reach-px-1119: over a face an edge takes 6 px in, the face 8).
#[gpui::test]
fn a_click_8_px_beside_a_sketch_line_over_a_face_takes_the_face(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let m = matrix_studio_from(cx, "bracket-rib-pick", starts["bracket"].clone());
    let (a, b, f) = (m.exact(cx, [0., 5., 5.]), m.exact(cx, [0., 25., 25.]), m.exact(cx, [0., 12., 5.]));
    let along = (b - a).normalize();
    let foot = a + along * (f - a).dot(along);
    let out = (f - foot).normalize();
    let mut wrong = Vec::new();
    for (px, line) in [(8.0, false), (9.0, false), (6.0, true)] {
        let p = (foot + out * px).round();
        approach(cx, &m, p);
        m.pointer.click(cx, &m.view, p);
        let sel = cx.update(|cx| m.view.read(cx).selection.clone());
        let took_line = matches!(sel.as_slice(), [Reference::SketchEntity { .. }]);
        let took_face = matches!(sel.as_slice(), [Reference::Face(_)]);
        if (line && !took_line) || (!line && !took_face) {
            wrong.push(format!("{px} px beside the line: {sel:?}"));
        }
        m.reset(cx);
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

// Live hover-list-1122 p01 (list × viewport matrix): Extrude 1's row hovered lights Part 1 as its part row does: the
// #ffc685 outline round its image, its inner edges plain dark.
#[gpui::test]
fn a_feature_rows_hover_outlines_the_part_it_made(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let m = matrix_studio_from(cx, "row-hover-outline", starts["overlap"].clone());
    let f = cx.update(|cx| m.view.read(cx).display.bodies.iter().find(|b| b.name == "Part 1").map(|b| b.id.feature).expect("Part 1"));
    m.park(cx);
    m.view.update(cx, |v, cx| {
        v.ui.list_hover = Some(f);
        v.refresh_scene(false, cx);
    });
    let lit = |p: &[u8; 3]| close(*p, 0xffc685, 40);
    let mut got = Vec::new();
    // The front bottom edge is its outline, the front top edge between two of its faces.
    for (name, at) in [("outline", [20., 0., 0.]), ("inner edge", [20., 0., 10.])] {
        let p = m.exact(cx, at).round();
        let crop = m.crop(cx, p);
        got.push((name, (36..45).flat_map(|y| (36..45).map(move |x| (x, y))).filter(|&(x, y)| lit(&crop[y * 80 + x])).count()));
    }
    assert!(got[0].1 >= 3 && got[1].1 == 0, "lit px near (outline, inner edge): {got:?}");
}

// Live hm1227-rowmenu-one (two takes): Fillet 1's row outlines the whole rounded face, both long edges and both ends, and
// the same with its menu open.
#[gpui::test]
fn a_fillet_rows_hover_outlines_its_whole_face(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let m = matrix_studio_from(cx, "fillet-row-outline", starts["block-fillet"].clone());
    let f = cx.update(|cx| {
        let faces = m.view.read(cx).display.bodies.iter().flat_map(|b| b.face_refs.iter().filter(move |r| r.depends_on() != Some(b.id.feature)).filter_map(|r| r.depends_on())).collect::<Vec<_>>();
        *faces.first().expect("the Fillet's face")
    });
    m.park(cx);
    let lit = |p: &[u8; 3]| close(*p, 0xffc685, 40);
    let arc = 2. - 2. * std::f64::consts::FRAC_1_SQRT_2;
    let places = [("top edge", [20., 2., 10.]), ("front edge", [20., 0., 8.]), ("right end", [40., arc, 10. - arc]), ("the block's back edge", [20., 30., 10.])];
    let mut looks = Vec::new();
    for menu in [false, true] {
        if menu {
            let name = cx.update(|cx| m.view.read(cx).studio(cx).unwrap().features.iter().find(|x| x.id == f).unwrap().name.clone());
            let mut v = gpui_kit::VisualTestContext::from_window(m.window, cx);
            let at = v.debug_bounds(Box::leak(format!("feature:{name}").into_boxed_str())).expect("the Fillet's row").center();
            v.simulate_mouse_down(at, gpui_kit::MouseButton::Right, Default::default());
            v.simulate_mouse_up(at, gpui_kit::MouseButton::Right, Default::default());
            assert!(cx.update(|cx| crate::os_menu::is_open(cx)), "its menu");
        } else {
            m.view.update(cx, |v, cx| {
                v.ui.list_hover = Some(f);
                v.refresh_scene(false, cx);
            });
        }
        let mut got = Vec::new();
        for (name, at) in places {
            let p = m.exact(cx, at).round();
            let crop = m.crop(cx, p);
            dump(&format!("cell-fillet_row-{menu}-{}", name.replace(' ', "_")), &crop);
            got.push((name, (36..45).flat_map(|y| (36..45).map(move |x| (x, y))).filter(|&(x, y)| lit(&crop[y * 80 + x])).count()));
        }
        assert!(got[..3].iter().all(|g| g.1 >= 3) && got[3].1 == 0, "menu open {menu}, lit px near each place: {got:?}");
        looks.push(got);
    }
    // (The new look's lines have soft sides, where a pixel more or less passes for lit.)
    let spare = if new() { 2 } else { 0 };
    let same = looks[0].iter().zip(&looks[1]).all(|(a, b)| a.1.abs_diff(b.1) <= spare);
    assert!(same, "the open menu keeps the hover's look: {looks:?}");
}

// Live workflow 19 (overlap; qa FEEL-QUERY-PART-PICK-FILL): a part in a dialog's field carries live's orange band round
// its whole image, through the part in front: Mirror's Part 2 (step 2; ours drew none under the preview), Subtract's
// Tools Part 2 (step 10; ours stopped at Part 1) and its Targets Part 1 (step 12; ours none).
#[gpui::test]
fn a_part_in_a_field_is_banded_through_the_part_in_front(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let m = matrix_studio_from(cx, "field-part-band", starts["overlap"].clone());
    let parts: Vec<Reference> = cx.update(|cx| m.view.read(cx).display.bodies.iter().map(|b| Reference::Body(b.id.clone())).collect());
    assert_eq!(parts.len(), 2, "Part 1 and Part 2");
    let band = |p: &[u8; 3]| part_band(*p, 40);
    // Part 2's corner (30, 10, 0) lies inside Part 1.
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_feature("mirror", w, cx))).unwrap();
    let d = cx.update(|cx| m.view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    cx.update(|cx| d.update(cx, |d, cx| d.set_value("entities", noshape_model::ParamValue::Query(vec![parts[1].clone()]), cx)));
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
    m.park(cx);
    let at = m.exact(cx, [30., 10., 0.]).round();
    let crop = m.crop(cx, at);
    let near = (36..45).flat_map(|y| (36..45).map(move |x| (x, y))).filter(|&(x, y)| band(&crop[y * 80 + x])).count();
    let mut wrong = Vec::new();
    if near < 3 {
        wrong.push(format!("Mirror's Part 2: {near} band px at its corner, {} in the crop", crop.iter().filter(|p| band(p)).count()));
    }
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| {
        v.cancel_edit(w, cx);
        v.start_feature("booleanBodies", w, cx);
    }))
    .unwrap();
    let d = cx.update(|cx| m.view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    cx.update(|cx| d.update(cx, |d, cx| d.set_value("operationType", noshape_model::ParamValue::Enum("SUBTRACTION".into()), cx)));
    // Part 1's corner (40, 0, 0) at the front.
    for (step, field, part, corner) in [("10 Tools Part 2", "tools", 1, [30., 10., 0.]), ("12 Targets Part 1", "targets", 0, [40., 0., 0.])] {
        // The field clicked first (its list takes the keyboard, as a click does), then the part.
        cx.update_window(m.window, |_, w, cx| d.update(cx, |d, cx| {
            d.user_focus_query(field);
            if let Some(h) = d.tab_stop_handle(&format!("q:{field}")) {
                w.focus(&h, cx);
            }
            d.set_value(field, noshape_model::ParamValue::Query(vec![parts[part].clone()]), cx);
        }))
        .unwrap();
        wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
        m.park(cx);
        let at = m.exact(cx, corner).round();
        let crop = m.crop(cx, at);
        let near = (36..45).flat_map(|y| (36..45).map(move |x| (x, y))).filter(|&(x, y)| band(&crop[y * 80 + x])).count();
        if near < 3 {
            let why = cx.update(|cx| {
                let v = m.view.read(cx);
                let s = v.viewport.read(cx).scene();
                let banded = s.states.iter().filter(|st| *st & noshape_render::state::BAND != 0).count();
                (v.display.bodies.iter().map(|b| b.id.clone()).collect::<Vec<_>>(), s.body_outline, banded, v.ui.removed_outline.as_ref().map(|(_, o)| o.is_some()), d.read(cx).active_query.clone(), d.read(cx).status.clone())
            });
            wrong.push(format!("step {step}: {near} band px at its corner, {} in the crop; (bodies, body_outline, BAND states, removed outline, active field, status) {why:?}", crop.iter().filter(|p| band(p)).count()));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

// Live's list × viewport matrix, Part Studio (hover-list-1122, user P0): its document (Part 1 block, Part 2 cylinder,
// Part 3 plate), rows hovered and selected, what the viewport shows. The list's own look is list_feel_tests'.
#[gpui::test]
fn the_list_viewport_matrix_matches_live(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "20 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "circle": [[60, 15], [68, 15]] }] },
        { "type": "extrude", "name": "Extrude 2", "params": { "entities": ["Sketch 2 region 0"], "endBound": "BLIND", "depth": "15 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch 3", "plane": "Top", "shapes": [{ "corner_rectangle": [[80, 0], [100, 20]] }] },
        { "type": "extrude", "name": "Extrude 3", "params": { "entities": ["Sketch 3 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } }
    ] });
    let m = matrix_studio_from(cx, "list-viewport", start);
    let solids = |cx: &gpui_kit::App| m.view.read(cx).display.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).count();
    wait_until(cx, m.window, |cx| solids(cx) == 3 && !m.view.read(cx).ui_busy());
    cx.update(|cx| {
        let vp = m.view.read(cx).viewport.clone();
        vp.update(cx, |vp, cx| {
            vp.camera.target = DVec3::new(0.05, 0.015, 0.01);
            vp.request_frame(cx);
        });
    });
    m.park(cx);
    let feature = |cx: &mut TestAppContext, name: &str| cx.update(|cx| m.view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == name).map(|f| f.id).expect(name));
    let part = |cx: &mut TestAppContext, name: &str| cx.update(|cx| m.view.read(cx).display.bodies.iter().find(|b| b.name == name).map(|b| Reference::Body(b.id.clone())).expect(name));
    let set = |cx: &mut TestAppContext, f: &dyn Fn(&mut PartStudioView)| {
        m.view.update(cx, |v, cx| {
            f(v);
            v.refresh_scene(false, cx);
        });
    };
    // Pixels near `at` (a square of radius r) within `tol` of a colour; pixels two frames differ in.
    let near = |frame: &(u32, u32, Vec<[u8; 3]>), at: DVec2, r: i32, rgb: u32, tol: i32| -> usize {
        let (w, h, px) = frame;
        let (x0, y0) = (at.x as i32, at.y as i32);
        (y0 - r..=y0 + r).flat_map(|y| (x0 - r..=x0 + r).map(move |x| (x, y))).filter(|&(x, y)| x >= 0 && y >= 0 && x < *w as i32 && y < *h as i32 && close(px[(y * *w as i32 + x) as usize], rgb, tol)).count()
    };
    let changed = |a: &(u32, u32, Vec<[u8; 3]>), b: &(u32, u32, Vec<[u8; 3]>)| a.2.iter().zip(&b.2).filter(|(p, q)| p.iter().zip(q.iter()).any(|(x, y)| x.abs_diff(*y) > 8)).count();
    // Part 1's front bottom edge is on its silhouette, its front top edge between two of its faces.
    let p1_outline = m.exact(cx, [20., 0., 0.]).round();
    let p1_inner = m.exact(cx, [20., 0., 20.]).round();
    let p1_top = m.exact(cx, [20., 15., 20.]).round();
    let p2_outline = m.exact(cx, [60., 7., 0.]).round();
    let p2_top_outline = m.exact(cx, [60., 7., 15.]).round();
    let p3_top = m.exact(cx, [90., 10., 10.]).round();
    let (e1, e2, e3, s2, s3) = (feature(cx, "Extrude 1"), feature(cx, "Extrude 2"), feature(cx, "Extrude 3"), feature(cx, "Sketch 2"), feature(cx, "Sketch 3"));
    let (part1, part2, part3) = (part(cx, "Part 1"), part(cx, "Part 2"), part(cx, "Part 3"));
    let top_face = cx.update(|cx| {
        let v = m.view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.name == "Part 1").expect("Part 1");
        let on_top = |&(first, count): &(u32, u32)| b.mesh.indices[first as usize..(first + count) as usize].iter().all(|&k| (b.mesh.positions[k as usize][2] - 0.02).abs() < 1e-6);
        b.face_refs.iter().zip(&b.mesh.face_ranges).find(|(_, r)| on_top(r)).map(|(r, _)| r.clone()).expect("Part 1's top face")
    });
    let mut wrong = Vec::new();

    // p01: Extrude 1's row: Part 1's silhouette #ffc685, its inner edges plain.
    set(cx, &|v| v.ui.list_hover = Some(e1));
    let f = m.frame(cx);
    let (out, inner) = (near(&f, p1_outline, 4, 0xffc685, 40), near(&f, p1_inner, 3, 0xffc685, 40));
    if out < 3 || inner > 0 {
        wrong.push(format!("p01 Extrude 1's row: {out} hover px at Part 1's outline (want ≥ 3), {inner} at its inner edge (want 0)"));
    }
    set(cx, &|v| v.ui.list_hover = None);
    // p03: Part 2's row: its silhouette.
    let p2 = part2.clone();
    set(cx, &move |v| v.hover = Some(p2.clone()));
    let n = near(&m.frame(cx), p2_outline, 4, 0xffc685, 40);
    if n < 3 {
        wrong.push(format!("p03 Part 2's row: {n} hover px at its outline"));
    }
    set(cx, &|v| v.hover = None);
    // p02: Sketch 2's row (consumed, hidden): its circle lights, Part 2 doesn't.
    set(cx, &|v| v.ui.list_hover = Some(s2));
    let f02 = m.frame(cx);
    let (circle, top) = (near(&f02, p2_outline, 4, 0xffc685, 40), near(&f02, p2_top_outline, 3, 0xffc685, 40));
    if circle < 3 || top > 0 {
        let c = f02.2[(p2_outline.y as u32 * f02.0 + p2_outline.x as u32) as usize];
        let wide = near(&f02, p2_outline, 6, 0xffc685, 60);
        wrong.push(format!("p02 hidden Sketch 2's row: {circle} hover px on its circle (want ≥ 3; {wide} within 6 px / 60, at it {c:02x?}), {top} on Part 2's top outline (want 0)"));
    }
    set(cx, &|v| v.ui.list_hover = None);
    // p04: the Top plane's row: its outline. The pointer off the graphics, on the list's empty space, as over the row
    // (left in the graphics, the viewport's own hover pick took the row's hover back: dx's land 11-23 02:13).
    let below = cx.update_window(m.window, |_, w, _| w.viewport_size()).unwrap();
    gpui_kit::VisualTestContext::from_window(m.window, cx).simulate_mouse_move(gpui_kit::point(px(60.), below.height - px(60.)), None, gpui_kit::Modifiers::default());
    m.pointer.frames(cx, &m.view);
    set(cx, &|v| v.hover = Some(Reference::Plane(DatumPlane::Top)));
    // Points along its four edges on screen: the viewport's size (and so which edges parts hide) differs by platform.
    let (size, edge) = cx.update(|cx| {
        let v = m.view.read(cx);
        let vp = v.viewport.read(cx);
        let Some(pl) = v.display.planes.iter().find(|q| q.reference == Reference::Plane(DatumPlane::Top)) else { return (vp.size(), Vec::new()) };
        let along = [-0.75, -0.5, -0.25, 0.0, 0.25, 0.5, 0.75];
        let uw = along.iter().flat_map(|&t| [(t, -1.0), (t, 1.0), (-1.0, t), (1.0, t)]);
        (vp.size(), uw.filter_map(|(u, w)| vp.project(pl.corner(u, w))).filter(|s| s.x > 10.0 && s.y > 10.0 && s.x < vp.size().x - 10.0 && s.y < vp.size().y - 10.0).collect::<Vec<_>>())
    });
    let f04 = m.frame(cx);
    let lit = edge.iter().map(|e| near(&f04, e.round(), 4, 0xffc685, 40)).collect::<Vec<_>>();
    if !lit.iter().any(|&n| n >= 3) {
        let hover = cx.update(|cx| m.view.read(cx).hover.clone());
        wrong.push(format!("p04 the Top plane's row: its outline not lit (viewport {size:?}, hover {hover:?}; hover px at {} points along its edges: {lit:?})", edge.len()));
    }
    set(cx, &|v| v.hover = None);

    // p05: Part 1's top face selected; p06-p09: either part's rows hovered draw the part's silhouette, the face stays.
    let tf = top_face.clone();
    set(cx, &move |v| v.selection = vec![tf.clone()]);
    let n = near(&m.frame(cx), p1_top, 2, 0xe4aa38, 30);
    if n < 20 {
        wrong.push(format!("p05 Part 1's top face selected: {n} #e4aa38 px"));
    }
    for (cell, row, feature, outline) in [("p06 Extrude 2", None, Some(e2), p2_outline), ("p07 Extrude 1", None, Some(e1), p1_outline), ("p08 Part 1", Some(part1.clone()), None, p1_outline), ("p09 Part 2", Some(part2.clone()), None, p2_outline)] {
        set(cx, &move |v| (v.hover, v.ui.list_hover) = (row.clone(), feature));
        let f = m.frame(cx);
        let (out, face) = (near(&f, outline, 4, 0xffc685, 40), near(&f, p1_top, 2, 0xe4aa38, 30));
        if out < 3 || face < 20 {
            wrong.push(format!("{cell}'s row with the face selected: {out} hover px at its part's outline (want ≥ 3), {face} selected px on the face (want ≥ 20)"));
        }
    }
    set(cx, &|v| (v.hover, v.ui.list_hover) = (None, None));
    set(cx, &|v| v.selection.clear());
    // p10-p12: geometry hovered lights no row.
    for (cell, at) in [("p10 a face of Part 2", m.exact(cx, [60., 15., 15.]).round()), ("p11 an edge of Part 1", p1_inner), ("p12 a face of Part 3", p3_top)] {
        m.pointer.move_to(cx, &m.view, at);
        let (lit, row) = cx.update(|cx| (m.view.read(cx).hover.clone(), m.view.read(cx).row_hovered_feature(cx)));
        if lit.is_none() || row.is_some() {
            wrong.push(format!("{cell} hovered: lit {lit:?}, row lit {row:?} (live: no row)"));
        }
    }
    m.park(cx);

    // p13: Extrude 1's row selected: Part 1 in a selected face's amber, one #ffa90a silhouette, inner edges plain.
    set(cx, &|v| v.selected_features = vec![e1]);
    m.frame(cx);
    let f13 = m.frame(cx);
    let top = near(&f13, p1_top, 2, 0xe4aa38, 30);
    let (out, inner) = (near(&f13, p1_outline, 4, 0xffa90a, 30), near(&f13, p1_inner, 3, 0xffa90a, by_look(30, 3)));
    if top < 20 || out < 3 || inner > 0 {
        let c = f13.2[(p1_top.y as u32 * f13.0 + p1_top.x as u32) as usize];
        wrong.push(format!("p13 Extrude 1 selected: top face {c:02x?} (live #e4aa38), {out} #ffa90a px at the outline (want ≥ 3), {inner} at the inner edge (want 0)"));
    }
    // p14: hovering the selected row changes nothing.
    set(cx, &|v| v.ui.list_hover = Some(e1));
    let f14 = m.frame(cx);
    let n = changed(&f13, &f14);
    if n > 0 {
        let accent = cx.update(|cx| m.view.read(cx).highlighted_hover(cx));
        set(cx, &|v| v.ui.list_hover = None);
        let back = changed(&f13, &m.frame(cx));
        wrong.push(format!("p14 Extrude 1 selected, its row hovered: {n} px changed (live none); hovered refs {accent:?}, {back} px changed with the hover gone"));
    }
    // p15: another row hovered: its part's silhouette.
    set(cx, &|v| v.ui.list_hover = Some(e2));
    let n = near(&m.frame(cx), p2_outline, 4, 0xffc685, 40);
    if n < 3 {
        wrong.push(format!("p15 Extrude 1 selected, Extrude 2's row hovered: {n} hover px at Part 2's outline"));
    }
    set(cx, &|v| v.ui.list_hover = None);
    // p16: nor a face of the part it made.
    m.pointer.move_to(cx, &m.view, p1_top);
    let n = changed(&f13, &m.frame(cx));
    if n > 0 {
        wrong.push(format!("p16 Extrude 1 selected, Part 1's top face hovered: {n} px changed (live none)"));
    }
    m.park(cx);

    // p17: Part 1's row selected: the lighter part amber, the #ffc04c band.
    let p1 = part1.clone();
    set(cx, &move |v| {
        v.selected_features.clear();
        v.selection = vec![p1.clone()];
    });
    let f17 = m.frame(cx);
    let (top, out) = (near(&f17, p1_top, 2, 0xf0bb58, 24), near(&f17, p1_outline, 4, by_look(0xffc04c, 0xffa90a), by_look(30, 12)));
    if top < 20 || out < 3 {
        let c = f17.2[(p1_top.y as u32 * f17.0 + p1_top.x as u32) as usize];
        wrong.push(format!("p17 Part 1 selected: top face {c:02x?} (live #f0bb58), {out} #ffc04c px at the outline (want ≥ 3)"));
    }
    // p18, p19: its row hovered, its face hovered: no change.
    let p1 = part1.clone();
    set(cx, &move |v| v.hover = Some(p1.clone()));
    let n = changed(&f17, &m.frame(cx));
    if n > 0 {
        wrong.push(format!("p18 Part 1 selected, its row hovered: {n} px changed (live none)"));
    }
    set(cx, &|v| v.hover = None);
    m.pointer.move_to(cx, &m.view, p1_top);
    let n = changed(&f17, &m.frame(cx));
    if n > 0 {
        wrong.push(format!("p19 Part 1 selected, its top face hovered: {n} px changed (live none)"));
    }
    m.park(cx);
    // p19b: Part 2's row: its silhouette.
    let p2 = part2.clone();
    set(cx, &move |v| v.hover = Some(p2.clone()));
    let n = near(&m.frame(cx), p2_outline, 4, 0xffc685, 40);
    if n < 3 {
        wrong.push(format!("p19b Part 1 selected, Part 2's row hovered: {n} hover px at its outline"));
    }
    set(cx, &|v| v.hover = None);
    set(cx, &|v| v.selection.clear());

    // p20-p22: Extrude 1 and Extrude 3 selected: both parts amber; Extrude 2's row its silhouette, Extrude 3's nothing.
    set(cx, &|v| v.selected_features = vec![e1, e3]);
    m.frame(cx);
    let f20 = m.frame(cx);
    let (one, three) = (near(&f20, p1_top, 2, 0xe4aa38, 30), near(&f20, p3_top, 2, 0xda961b, 32));
    if one < 20 || three < 20 {
        wrong.push(format!("p20 Extrude 1 + 3 selected: {one} #e4aa38 px on Part 1's top, {three} #da961b px on Part 3's (want ≥ 20)"));
    }
    set(cx, &|v| v.ui.list_hover = Some(e2));
    let n = near(&m.frame(cx), p2_outline, 4, 0xffc685, 40);
    if n < 3 {
        wrong.push(format!("p21 Extrude 2's row: {n} hover px at Part 2's outline"));
    }
    set(cx, &|v| v.ui.list_hover = Some(e3));
    let n = changed(&f20, &m.frame(cx));
    if n > 0 {
        wrong.push(format!("p22 Extrude 3 selected, its row hovered: {n} px changed (live none)"));
    }
    set(cx, &|v| v.ui.list_hover = None);
    // p23, p24: Part 1 and Part 3 selected: both the lighter amber; Part 2's row its silhouette.
    let (p1, p3) = (part1.clone(), part3.clone());
    set(cx, &move |v| {
        v.selected_features.clear();
        v.selection = vec![p1.clone(), p3.clone()];
    });
    let f23 = m.frame(cx);
    let (one, three) = (near(&f23, p1_top, 2, 0xf0bb58, 24), near(&f23, p3_top, 2, 0xf0bb58, 32));
    if one < 20 || three < 20 {
        wrong.push(format!("p23 Part 1 + 3 selected: {one} / {three} #f0bb58 px on their tops (want ≥ 20)"));
    }
    let p2 = part2.clone();
    set(cx, &move |v| v.hover = Some(p2.clone()));
    let n = near(&m.frame(cx), p2_outline, 4, 0xffc685, 40);
    if n < 3 {
        wrong.push(format!("p24 Part 2's row: {n} hover px at its outline"));
    }
    set(cx, &|v| v.hover = None);
    set(cx, &|v| v.selection.clear());

    // p25-p27: Extrude 2 suppressed: its row lights nothing; Sketch 2, shown again, lights its circle.
    m.view.update(cx, |v, cx| v.set_suppressed(vec![e2], true, cx));
    wait_until(cx, m.window, |cx| solids(cx) == 2 && !m.view.read(cx).ui_busy());
    m.park(cx);
    let f25 = m.frame(cx);
    set(cx, &|v| v.ui.list_hover = Some(e2));
    let n = changed(&f25, &m.frame(cx));
    if n > 0 {
        wrong.push(format!("p26 suppressed Extrude 2's row hovered: {n} px changed (live none)"));
    }
    set(cx, &|v| v.ui.list_hover = Some(s2));
    let n = near(&m.frame(cx), p2_outline, 4, 0xffc685, 40);
    if n < 3 {
        wrong.push(format!("p27 Sketch 2's row (its Extrude suppressed): {n} hover px on its circle"));
    }
    set(cx, &|v| v.ui.list_hover = None);
    m.view.update(cx, |v, cx| v.set_suppressed(vec![e2], false, cx));
    wait_until(cx, m.window, |cx| solids(cx) == 3 && !m.view.read(cx).ui_busy());

    // p28-p31: rolled back to after Extrude 2: the rows below the bar light nothing, Extrude 1's still its part.
    let at = cx.update(|cx| m.view.read(cx).studio(cx).unwrap().features.iter().position(|f| f.id == e2).expect("Extrude 2"));
    m.view.update(cx, |v, cx| v.set_rollback(Some(at + 1), cx));
    wait_until(cx, m.window, |cx| solids(cx) == 2 && !m.view.read(cx).ui_busy());
    m.park(cx);
    let f28 = m.frame(cx);
    for (cell, row) in [("p29 Extrude 3", e3), ("p30 Sketch 3", s3)] {
        set(cx, &move |v| v.ui.list_hover = Some(row));
        let n = changed(&f28, &m.frame(cx));
        if n > 0 {
            wrong.push(format!("{cell}'s row below the rollback bar hovered: {n} px changed (live none)"));
        }
    }
    set(cx, &|v| v.ui.list_hover = Some(e1));
    let n = near(&m.frame(cx), p1_outline, 4, 0xffc685, 40);
    if n < 3 {
        wrong.push(format!("p31 Extrude 1's row above the bar: {n} hover px at Part 1's outline"));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// Live mc-infer-1122 reach-ps-corner d=6..0 (qa FEEL-MC-VERTEX-FROM-FACE): in the Mate connector feature a block's corner
// reached across its top face keeps the connector glyph on the vertex; hovered straight from empty space it has none.
#[gpui::test]
fn a_vertex_reached_from_its_face_keeps_the_connector_glyph(cx: &mut TestAppContext) {
    use noshape_scene::builder::{PickKind as K, PickTarget as T};
    let Some(_gpu) = gpu_pointer() else { return };
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "20 mm", "operationType": "NEW" } }
    ] });
    let m = matrix_studio_from(cx, "mc-vertex-glyph", start);
    wait_until(cx, m.window, |cx| !m.view.read(cx).display.bodies.is_empty() && !m.view.read(cx).ui_busy());
    let (top, corner) = cx.update(|cx| {
        let b = &m.view.read(cx).display.bodies[0];
        let on = |&(first, count): &(u32, u32)| b.mesh.indices[first as usize..(first + count) as usize].iter().all(|&k| (b.mesh.positions[k as usize][2] - 0.02).abs() < 1e-6);
        let top = b.face_refs.iter().zip(&b.mesh.face_ranges).find(|(_, r)| on(r)).map(|(r, _)| r.clone()).expect("the top face");
        let k = b.mesh.vertices.iter().position(|p| (p[0] - 0.04).abs() < 1e-6 && (p[1] - 0.03).abs() < 1e-6 && (p[2] - 0.02).abs() < 1e-6).expect("the corner");
        (top, b.vertex_refs[k].clone())
    });
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_feature("mateConnector", w, cx))).unwrap();
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
    let at = m.exact(cx, [40., 30., 20.]);
    let hover = |cx: &mut TestAppContext, on: Option<(&Reference, K)>| {
        cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| {
            v.ui.pointer = Some(at);
            v.ui.hover_raw = on.map(|(r, kind)| T { reference: r.clone(), kind, anchor: None });
            v.rehover(cx);
            v.update_inference(false, w, cx);
        }))
        .unwrap();
        if on.is_some() {
            wait_until(cx, m.window, |cx| m.view.read(cx).inference_marks().is_some());
        }
        cx.update(|cx| m.view.read(cx).inference_glyph_shown())
    };
    assert!(!hover(cx, Some((&corner, K::Vertex))), "straight from empty space: no glyph");
    hover(cx, None);
    assert!(hover(cx, Some((&top, K::Face))), "on the face");
    assert!(hover(cx, Some((&corner, K::Vertex))), "reached across the face: the glyph kept on the vertex");
    // Live mc-infer-1122 r6 ps-frontc (qa FEEL-MC-PS-ORIGIN-CORNER-MARKER): the front face's corner mark on the Origin
    // covers the Origin's glyph; the top face's marks don't reach it.
    let front = cx.update(|cx| {
        let b = &m.view.read(cx).display.bodies[0];
        let on = |&(first, count): &(u32, u32)| b.mesh.indices[first as usize..(first + count) as usize].iter().all(|&k| b.mesh.positions[k as usize][1].abs() < 1e-6);
        b.face_refs.iter().zip(&b.mesh.face_ranges).find(|(_, r)| on(r)).map(|(r, _)| r.clone()).expect("the front face")
    });
    hover(cx, Some((&top, K::Face)));
    assert!(!cx.update(|cx| m.view.read(cx).origin_marked(cx)), "the top face: the Origin shown");
    hover(cx, Some((&front, K::Face)));
    assert!(cx.update(|cx| m.view.read(cx).origin_marked(cx)), "the front face: its corner mark on the Origin");
    assert_eq!(cx.update(|cx| m.view.read(cx).built.as_ref().map(|b| b.origin_glyphs.len())), Some(2), "the Origin's two glyph instances");
}

// Live mc-infer-1122, the Part Studio Mate connector feature (Part 1 block, Part 2 cylinder): Shift keeps the hovered face
// (the glyph moves among its points; off it, its centroid; released over the cylinder, the cylinder's top); after its one
// pick the feature infers no more, the placed connector's disc pale #d2e3ed, Part 1 outlined #ffc04c, and Part 2
// hovered outlined whole #ffc685 with no glyph.
#[gpui::test]
fn the_mate_connector_feature_infers_as_live(cx: &mut TestAppContext) {
    use noshape_scene::builder::{PickKind as K, PickTarget as T};
    let Some(_gpu) = gpu_pointer() else { return };
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "20 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "circle": [[60, 15], [68, 15]] }] },
        { "type": "extrude", "name": "Extrude 2", "params": { "entities": ["Sketch 2 region 0"], "endBound": "BLIND", "depth": "15 mm", "operationType": "NEW" } }
    ] });
    let m = matrix_studio_from(cx, "mc-infer", start);
    let solids = |cx: &gpui_kit::App| m.view.read(cx).display.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).count();
    wait_until(cx, m.window, |cx| solids(cx) == 2 && !m.view.read(cx).ui_busy());
    cx.update(|cx| {
        let vp = m.view.read(cx).viewport.clone();
        vp.update(cx, |vp, cx| {
            vp.camera.target = DVec3::new(0.035, 0.015, 0.01);
            vp.request_frame(cx);
        });
    });
    m.park(cx);
    let top_of = |cx: &mut TestAppContext, part: &str, z: f32| cx.update(|cx| {
        let v = m.view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.name == part).expect(part);
        let on = |&(first, count): &(u32, u32)| b.mesh.indices[first as usize..(first + count) as usize].iter().all(|&k| (b.mesh.positions[k as usize][2] - z).abs() < 1e-6);
        b.face_refs.iter().zip(&b.mesh.face_ranges).find(|(_, r)| on(r)).map(|(r, _)| r.clone()).expect("its top face")
    });
    let (top, cyl_top) = (top_of(cx, "Part 1", 0.02), top_of(cx, "Part 2", 0.015));
    let part2 = cx.update(|cx| m.view.read(cx).display.bodies.iter().find(|b| b.name == "Part 2").map(|b| Reference::Body(b.id.clone())).unwrap());
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_feature("mateConnector", w, cx))).unwrap();
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
    let near_corner = m.exact(cx, [37., 3., 20.]);
    let (at_top, at_cyl) = (m.exact(cx, [20., 15., 20.]), m.exact(cx, [60., 15., 15.]));
    let centroid = DVec3::new(0.02, 0.015, 0.02);
    let mut wrong = Vec::new();
    // Hover (pointer, the pick under it, Shift) and what the inference chose, once its points came.
    let hover = |cx: &mut TestAppContext, at: DVec2, face: &Reference, shift: bool| {
        // (Moved on the face: a pointer still where it came onto it takes the centroid.)
        for p in [at + DVec2::new(1.0, 0.0), at] {
            cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| {
                v.ui.hover_raw = Some(T { reference: face.clone(), kind: K::Face, anchor: None });
                v.ui.pointer = Some(p);
                v.rehover(cx);
                v.update_inference(shift, w, cx);
                v.refresh_scene(false, cx);
            }))
            .unwrap();
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        wait_until(cx, m.window, |cx| m.view.read(cx).inference_choice().is_some());
        cx.update(|cx| {
            let v = m.view.read(cx);
            (v.inference_choice().map(|p| p.frame.origin * 1e3), v.hover.clone())
        })
    };
    let (corner, _) = hover(cx, near_corner, &top, false);
    if corner.is_none_or(|c| c.distance(DVec3::new(40., 0., 20.)) > 1e-3) {
        wrong.push(format!("near the corner: {corner:?} (live the corner)"));
    }
    let (at_centre, _) = hover(cx, at_top, &top, true);
    if at_centre.is_none_or(|c| c.distance(centroid * 1e3) > 1e-3) {
        wrong.push(format!("Shift, at the centroid: {at_centre:?}"));
    }
    let (on_cyl, lit) = hover(cx, at_cyl, &cyl_top, true);
    if on_cyl.is_none_or(|c| c.distance(centroid * 1e3) > 1e-3) || lit.as_ref() != Some(&top) {
        wrong.push(format!("Shift held over the cylinder: glyph {on_cyl:?} (live the block top's centroid), lit {lit:?} (live the block's top)"));
    }
    let (released, lit) = hover(cx, at_cyl, &cyl_top, false);
    if released.is_none_or(|c| c.distance(DVec3::new(60., 15., 15.)) > 1e-3) || lit.as_ref() != Some(&cyl_top) {
        wrong.push(format!("Shift released over the cylinder: glyph {released:?} (live its top's centre), lit {lit:?}"));
    }
    // The pick at the block top's centroid.
    hover(cx, at_top, &top, false);
    m.view.update(cx, |v, cx| v.pick(T { reference: top.clone(), kind: K::Face, anchor: None }, cx));
    let dialog = cx.update(|cx| m.view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy() && !dialog.read(cx).feature.params.query("ownerPart").is_empty());
    m.park(cx);
    let f = m.frame(cx);
    let near = |frame: &(u32, u32, Vec<[u8; 3]>), at: DVec2, r: i32, rgb: u32, tol: i32| -> usize {
        let (w, h, px) = frame;
        let (x0, y0) = (at.x as i32, at.y as i32);
        (y0 - r..=y0 + r).flat_map(|y| (x0 - r..=x0 + r).map(move |x| (x, y))).filter(|&(x, y)| x >= 0 && y >= 0 && x < *w as i32 && y < *h as i32 && close(px[(y * *w as i32 + x) as usize], rgb, tol)).count()
    };
    let p1_outline = m.exact(cx, [20., 0., 0.]).round();
    let outline = near(&f, p1_outline, 4, by_look(0xffc04c, 0xffa90a), by_look(30, 12));
    if outline < 3 {
        wrong.push(format!("after the pick: {outline} #ffc04c px at Part 1's outline (live its owner outline)"));
    }
    let centre = m.exact(cx, [20., 15., 20.]);
    let wedge = ((m.exact(cx, [21., 15., 20.]) - centre).normalize() + (m.exact(cx, [20., 16., 20.]) - centre).normalize()).normalize();
    let disc_at = (centre + wedge * 15.0).round();
    let (pale, tan) = (near(&f, disc_at, 3, 0xd2e3ed, 14), near(&f, disc_at, 3, 0xc2c187, 20));
    if pale < 10 || tan > 0 {
        let c = f.2[(disc_at.y as u32 * f.0 + disc_at.x as u32) as usize];
        wrong.push(format!("the placed connector's disc: {pale} #d2e3ed px, {tan} #c2c187 (at its middle {c:02x?})"));
    }
    // Part 1's corner again: no inference; Part 2 hovered: the whole part outlined, no glyph.
    m.pointer.move_to(cx, &m.view, near_corner.round());
    let marks = cx.update(|cx| m.view.read(cx).inference_marks().is_some());
    if marks {
        wrong.push("after the pick, Part 1's corner hovered: inference marks drawn (live none)".into());
    }
    m.pointer.move_to(cx, &m.view, at_cyl.round());
    let (lit, marks) = cx.update(|cx| (m.view.read(cx).highlighted_hover(cx), m.view.read(cx).inference_marks().is_some()));
    let filter = cx.update(|cx| dialog.read(cx).active_filter().map(|(q, f, _)| (q.to_string(), f)));
    let f = m.frame(cx);
    let (bottom, rim) = (m.exact(cx, [60., 7., 0.]).round(), m.exact(cx, [52., 15., 15.]).round());
    let (side, cap) = (near(&f, bottom, 4, 0xffc685, 40), near(&f, rim, 4, 0xffc685, 40));
    if lit != vec![part2.clone()] || marks || side < 3 || cap < 3 {
        wrong.push(format!("after the pick, Part 2's top hovered: lit {lit:?} (live Part 2), marks {marks}, {side} #ffc685 px at its bottom outline, {cap} at its top; field {filter:?}"));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live mc-infer-1122 (3.9 px/mm, iso), the Mate connector feature open. ps-cyl2 to -cyl18, -cylL10: a cylinder's
/// side lights with the connector at the axis midpoint on the first move, 7 px below the top rim too; its rim, the connector at that
/// circle's centre, only near it. ps-corner: a vertex's core is white. ps-ctop: a round cap's middle has a white mark
/// under the connector (its rim's centre). After the pick (picked-ps) an edge midpoint, a corner and a face show nothing.
#[gpui::test]
fn the_mate_connector_feature_marks_a_cylinder_a_vertex_and_a_cap_as_live(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "20 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "circle": [[70, 15], [80, 15]] }] },
        { "type": "extrude", "name": "Extrude 2", "params": { "entities": ["Sketch 2 region 0"], "endBound": "BLIND", "depth": "20 mm", "operationType": "NEW" } }
    ] });
    let m = matrix_studio_from(cx, "mc-cyl-side", start);
    wait_until(cx, m.window, |cx| m.view.read(cx).display.bodies.len() == 2 && !m.view.read(cx).ui_busy());
    cx.update(|cx| m.view.read(cx).viewport.clone()).update(cx, |vp, cx| {
        vp.camera.target = DVec3::new(0.045, 0.015, 0.01);
        vp.camera.distance = 0.255e-3 * vp.size().y / (2.0 * (vp.camera.fov_y * 0.5).tan());
        vp.request_frame(cx);
    });
    m.park(cx);
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_feature("mateConnector", w, cx))).unwrap();
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
    let mut wrong = Vec::new();
    // Real moves (live2 12-23 MC-CYL-AXIS-ENDS, both takes): the first onto the side gives the axis's middle, the next
    // one the nearest of its bottom, middle and top on screen, hidden or not; off it and on again starts over.
    let ends = [0., 10., 20.].map(|z| (z, m.exact(cx, [70., 15., z])));
    let nearest = |at: DVec2| ends.iter().min_by(|a, b| a.1.distance(at).total_cmp(&b.1.distance(at))).unwrap().0;
    let chosen = |cx: &mut TestAppContext| {
        wait_until(cx, m.window, |cx| m.view.read(cx).inference_choice().is_some());
        cx.update(|cx| {
            let v = m.view.read(cx);
            (v.inference_choice().map(|p| p.frame.origin * 1e3), matches!(v.hover, Some(Reference::Face(_))))
        })
    };
    let mut met = Vec::new();
    for (name, on, rim) in [
        ("cyl2", [70., 5., 2.], Some(0.)),
        ("cyl6", [70., 5., 6.], None),
        ("cyl10", [70., 5., 10.], None),
        ("cyl14", [70., 5., 14.], None),
        ("cyl18", [70., 5., 18.], None),
        ("cylL10", [60.5, 15., 10.], None),
        ("cylL10 again", [60.5, 15., 10.], None),
    ] {
        m.park(cx);
        let at = m.exact(cx, on);
        for (step, p) in [("first", at), ("next", at + DVec2::new(1.0, 0.0)), ("back", at)] {
            m.pointer.move_to(cx, &m.view, p);
            let z = rim.unwrap_or(if step == "first" { 10. } else { nearest(p) });
            let (choice, side) = chosen(cx);
            if rim.is_none() && step != "first" && !met.contains(&(z as i32)) {
                met.push(z as i32);
            }
            if choice.is_none_or(|c| c.distance(DVec3::new(70., 15., z)) > 1e-3) || side != rim.is_none() {
                wrong.push(format!("{name}, {step} move: connector {choice:?} (live z {z}), the side lit: {side}"));
            }
        }
    }
    if met.len() < 2 {
        wrong.push(format!("the later moves only met z {met:?}"));
    }
    // A second move in the same frame still belongs to the first; the next one counts.
    m.park(cx);
    let low = m.exact(cx, [70., 5., 6.]);
    for x in [0.0, 1.0] {
        let win = m.pointer.window_point(cx, low + DVec2::new(x, 0.0));
        gpui_kit::VisualTestContext::from_window(m.window, cx).simulate_mouse_move(win, None, Modifiers::default());
    }
    m.pointer.hover_back(cx, &m.view);
    let quick = chosen(cx).0.map(|c| c.z.round());
    m.pointer.move_to(cx, &m.view, low);
    let later = chosen(cx).0.map(|c| c.z.round());
    if (quick, later) != (Some(10.), Some(nearest(low))) {
        wrong.push(format!("two moves at once {quick:?} (live 10), a later one {later:?} (live {})", nearest(low)));
    }
    // The hover's answer only after both moves (a busy machine): the second still counts.
    m.park(cx);
    cx.update(|cx| m.pointer.vp.update(cx, |vp, _| vp.hold_picks()));
    for x in [1.0, 0.0] {
        let position = m.pointer.window_point(cx, low + DVec2::new(x, 0.0));
        cx.update_window(m.window, |_, w, cx| w.dispatch_event(gpui_kit::PlatformInput::MouseMove(gpui_kit::MouseMoveEvent { position, pressed_button: None, modifiers: Modifiers::default() }), cx)).unwrap();
        assert_eq!(cx.update(|cx| m.view.read(cx).viewport.read(cx).pick_under_pointer()), None, "no answer yet");
        cx.update_window(m.window, |_, w, _| w.refresh()).unwrap();
        draw(cx, m.window);
    }
    cx.update(|cx| m.pointer.vp.update(cx, |vp, cx| vp.release_picks(cx)));
    m.pointer.settle(cx, &m.view);
    let late = chosen(cx).0.map(|c| c.z.round());
    if late != Some(nearest(low)) {
        wrong.push(format!("both moves before the answer {late:?} (live {})", nearest(low)));
    }
    // The model regenerated under the resting pointer (a preview, an undo): the point it is on stays, before and after
    // the new model's points come (it jumped to the middle, and a click took that).
    let (now, went) = cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| {
        v.context = v.context.as_ref().map(|c| std::sync::Arc::new((**c).clone()));
        v.update_inference(false, w, cx);
        (v.inference_choice().map(|p| (p.frame.origin.z * 1e3).round()), v.inference_marks().is_none())
    })).unwrap();
    m.pointer.settle(cx, &m.view);
    let after = chosen(cx).0.map(|c| c.z.round());
    if (now, after, went) != (Some(nearest(low)), Some(nearest(low)), false) {
        wrong.push(format!("regenerated under the resting pointer: {now:?}, then {after:?} (was {}), its marks gone: {went}", nearest(low)));
    }
    let to = |cx: &mut TestAppContext, on: [f64; 3]| {
        m.park(cx);
        let at = m.exact(cx, on);
        m.pointer.move_to(cx, &m.view, at + DVec2::new(3.0, 0.0));
        m.pointer.move_to(cx, &m.view, at);
        at.round()
    };
    let white = |f: &(u32, u32, Vec<[u8; 3]>), at: DVec2| {
        let px = |x: i32, y: i32| f.2[((at.y as i32 + y) as u32 * f.0 + (at.x as i32 + x) as u32) as usize];
        (-4..=4).flat_map(|y| (-7..=7).map(move |x| (x, y))).map(|(x, y)| px(x, y)).filter(|c| *c.iter().min().unwrap() >= by_look(0xe0, 0xd8) && c.iter().max().unwrap() - c.iter().min().unwrap() <= 8).count()
    };
    for (name, on, least) in [("ps-corner", [40., 0., 20.], 24), ("ps-ctop", [70., 15., 20.], 8)] {
        let at = to(cx, on);
        wait_until(cx, m.window, |cx| m.view.read(cx).inference_marks().is_some());
        m.dump(cx, &format!("cell-{name}"), at);
        let n = white(&m.frame(cx), at);
        if n < least {
            wrong.push(format!("{name}: {n} white px in its middle, at least {least} as live"));
        }
    }
    // An edge midpoint's square, seen from a face (white px).
    for (name, on, least) in [("ps-fc", [20., 15., 20.], 18), ("ps-frontc", [20., 0., 10.], 33)] {
        to(cx, on);
        wait_until(cx, m.window, |cx| m.view.read(cx).inference_choice().is_some());
        let mid = m.exact(cx, [20., 0., 20.]).round();
        let n = white(&m.frame(cx), mid);
        if n < least {
            wrong.push(format!("{name}: {n} white px in the edge midpoint's square, at least {least} as live"));
        }
    }
    // The pick, at the block top's centroid.
    let at = to(cx, [20., 15., 20.]);
    wait_until(cx, m.window, |cx| m.view.read(cx).inference_choice().is_some());
    m.pointer.click(cx, &m.view, at);
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
    m.park(cx);
    let rest = m.frame(cx);
    for (name, on) in [("an edge midpoint", [20., 0., 20.]), ("a corner", [40., 0., 20.]), ("the front face", [20., 0., 10.])] {
        to(cx, on);
        let changed = m.frame(cx).2.iter().zip(&rest.2).filter(|(p, q)| p.iter().zip(*q).any(|(a, b)| a.abs_diff(*b) > 8)).count();
        if changed > 10 {
            wrong.push(format!("after the pick, {name} hovered: {changed} px changed (live none)"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live sel-see-through-1122: the block's bottom face alone selected (hidden in the iso view): the fills stay as they
/// were (no see-through amber), its boundary drawn orange over the part, so its back edge shows through the top.
#[gpui::test]
fn a_hidden_selected_faces_outline_shows_through_the_part(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "selected-see-through");
    let bottom = cx.update(|cx| {
        let v = m.view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the block");
        b.face_refs
            .iter()
            .enumerate()
            .find(|(fi, _)| b.mesh.face_ranges.get(*fi).is_some_and(|&(first, count)| b.mesh.indices[first as usize..(first + count) as usize].iter().all(|&k| b.mesh.positions[k as usize][2].abs() < 1e-6)))
            .map(|(_, r)| r.clone())
            .expect("the bottom face")
    });
    m.park(cx);
    let orange = |c: [u8; 3]| if new() { close(c, 0xffa90a, 24) } else { c[0] > 225 && (130..=200).contains(&c[1]) && c[2] < 100 };
    let back = m.screen(cx, [20., 30., 0.]);
    let top = m.screen(cx, [30., 8., 20.]);
    let (w, _, before) = m.frame(cx);
    let at = |px: &[[u8; 3]], p: DVec2| px[(p.y as u32 * w + p.x as u32) as usize];
    let crop_before = m.crop(cx, back);
    m.view.update(cx, |v, cx| {
        v.selection = vec![bottom.clone()];
        v.refresh_scene(false, cx);
    });
    let (_, _, after) = m.frame(cx);
    let crop_after = m.crop(cx, back);
    let (n0, n1) = (crop_before.iter().filter(|c| orange(**c)).count(), crop_after.iter().filter(|c| orange(**c)).count());
    let (t0, t1) = (at(&before, top), at(&after, top));
    let same = t0.iter().zip(t1).all(|(&a, b)| (i32::from(a) - i32::from(b)).abs() <= 3);
    assert!(n0 == 0 && n1 >= 40 && same, "orange px round the hidden back edge: {n0} before, {n1} selected (live: its line through the top); the top's fill {t0:?} → {t1:?} (live: unchanged)");
}

/// Nothing lit until the pointer moves, as live (workflows-1123 03 steps 12-14, qa FEEL-HOVER-DISC-AFTER-COMMIT): Enter
/// commits the dialog with the pointer still on an edge's midpoint, or 6 px off the part below one (qa sm-hem-edge 06:
/// v0.4.113 lit that midpoint).
#[gpui::test]
fn nothing_lights_under_the_still_pointer_after_enter(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    for (name, middle, below) in [("hover-held-after-enter", MID, 0.0), ("hover-held-off-part", OUTLINE, 6.0)] {
        let m = matrix_studio(cx, name);
        cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
        draw(cx, m.window);
        let p = m.exact(cx, EDGE);
        approach(cx, &m, p);
        m.pointer.click(cx, &m.view, p);
        let mid = m.exact(cx, middle);
        approach(cx, &m, mid + DVec2::new(0.0, below));
        let before = cx.update(|cx| m.view.read(cx).hover.clone());
        assert!(before.is_some() || below > 0.0, "the midpoint lit before Enter");
        gpui_kit::VisualTestContext::from_window(m.window, cx).simulate_keystrokes("enter");
        wait_until(cx, m.window, |cx| m.view.read(cx).edit.is_none() && !m.view.read(cx).ui_busy());
        for _ in 0..4 {
            m.pointer.frames(cx, &m.view);
        }
        let after = cx.update(|cx| m.view.read(cx).hover.clone());
        assert!(after.is_none(), "{name}: lit under the still pointer after Enter: {after:?}");
        approach(cx, &m, mid + DVec2::new(0.0, -3.0));
        assert!(cx.update(|cx| m.view.read(cx).hover.is_some()), "{name}: nothing lit once the pointer moved");
    }
}

// Extrude 1 edited (live manip-feel-1122 edit-body-shade, qa FEEL-EDIT-BODY-SHADE): the top under the end cap reads live's
// flat (132,147,155) within 9 (the cap's blue grey once over the preview mix; #595959 read (131,140,147) and
// (138,148,154); drawn with the frame too, (118,127,133)).
#[gpui::test]
fn an_edited_extrudes_end_cap_greys_its_top_once(cx: &mut TestAppContext) {
    if new() {
        return; // Live's own shades, to a few levels: the new look has its own light.
    }
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "edit-body-shade");
    let id = cx.update(|cx| m.view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Extrude 1").map(|f| f.id)).expect("Extrude 1");
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    wait_until(cx, m.window, |cx| m.view.read(cx).ui.preview_before.is_some() && !m.view.read(cx).ui_busy());
    m.park(cx);
    let tops: Vec<DVec2> = [[20., 15., 20.], [30., 8., 20.]].iter().map(|p| m.screen(cx, *p)).collect();
    let (w, _, px) = m.frame(cx);
    let at: Vec<[u8; 3]> = tops.iter().map(|p| px[(p.y as u32 * w + p.x as u32) as usize]).collect();
    assert!(at.iter().all(|c| close(*c, 0x84929b, 9)), "the top under the end cap {at:?}, live (132,146,155)");
}

/// Extrude 1 edited, no drag (live psui/edit-body-slider-1124, 5x5 medians, qa FEEL-EDIT-BODY-SHADE): the preview's sides
/// where the sight line misses the picked region, the region seen through them and the top under the end cap. Live's preview is 0.7 x the block
/// in its own color at its rest shade (the region's tint over it) + 0.3 x the model before (edit-body-slider-1124).
#[gpui::test]
fn an_edited_extrudes_region_shows_through_its_sides_as_live(cx: &mut TestAppContext) {
    if new() {
        return; // Live's own shades, to a few levels: the new look has its own light.
    }
    let Some(_gpu) = gpu_pointer() else { return };
    // Live's document: the block alone.
    let block = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "20 mm", "operationType": "NEW" } }
    ] });
    let m = matrix_studio_from(cx, "edit-body-region", block);
    let id = cx.update(|cx| m.view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Extrude 1").map(|f| f.id)).expect("Extrude 1");
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    wait_until(cx, m.window, |cx| m.view.read(cx).ui.preview_before.is_some() && !m.view.read(cx).ui_busy());
    m.park(cx);
    // (Not the right face's y = 5 column, over the datum planes, darker in ours at slider 0: FEEL-EDIT-BODY-SHADE. The
    // region through the right face: live's 9-point median, off its outline.)
    let live: [([f64; 3], u32); 12] = [
        ([5., 0., 10.], 0x8da0ab),
        ([5., 0., 18.], 0x8da0ab),
        ([20., 0., 3.], 0xa3a085),
        ([35., 0., 10.], 0xa3a085),
        ([40., 12., 4.], 0xb9baa3),
        ([40., 20., 5.], 0xb9baa3),
        ([40., 15., 18.], 0xabc5d5),
        ([40., 25., 10.], 0xabc5d5),
        ([40., 5., 18.], 0xa1bed0),
        ([30., 8., 20.], 0x84939c),
        ([5., 5., 20.], 0x84939c),
        ([35., 25., 20.], 0x84939c),
    ];
    let (w, _, px) = m.frame(cx);
    let mut wrong = Vec::new();
    for (p, rgb) in live {
        let s = m.screen(cx, p);
        let c = px[(s.y as u32 * w + s.x as u32) as usize];
        if !close(c, rgb, 6) {
            wrong.push(format!("{p:?}: ours {c:?}, live #{rgb:06x}"));
        }
    }
    // The region's outline through the body, its hidden far edges included: live #ffa90a about 3 px wide.
    let hidden = (1..10).map(|k| [4. * k as f64, 30., 0.]).chain((1..8).map(|k| [0., 4. * k as f64, 0.]));
    for p in hidden {
        let s = m.screen(cx, p);
        let near = (-1..=1).flat_map(|i| (-1..=1).map(move |j| (i, j))).any(|(i, j)| close(px[((s.y as i32 + j) as u32 * w + (s.x as i32 + i) as u32) as usize], 0xffa90a, 6));
        if !near {
            wrong.push(format!("{p:?}: no #ffa90a outline within 1 px"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("; "));
}

/// The circle's region picked in a new Extrude's field, iso (live psui/region-tint-1129, the circle c(100,20) r6 beside
/// the block): the preview is the new Part 2 in its own gray, lit as a part, mixed at 0.7 over the region's tint; the
/// region seen through it (the median of the r <= 6 px disc #a99775) and the side over the background #949494 (ours was
/// the blue-gray preview tone: (112,131,141), the side #94a8b3); from Top and Bottom as well.
#[gpui::test]
fn a_new_extrudes_picked_region_shows_through_its_gray_preview_in_iso_as_live(cx: &mut TestAppContext) {
    if new() {
        return; // Live's own shades, to a few levels: the new look has its own light.
    }
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "region-picked-iso");
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    draw(cx, m.window);
    m.pointer.frames(cx, &m.view);
    m.park(cx);
    let p = m.exact(cx, SK_CENTRE);
    approach(cx, &m, p);
    m.pointer.click(cx, &m.view, p);
    wait_until(cx, m.window, |cx| m.view.read(cx).ui.preview_before.is_some() && !m.view.read(cx).ui_busy());
    m.park(cx);
    let c = m.crop(cx, p);
    dump("cell-region_field_picked_iso", &c);
    let disc: Vec<[u8; 3]> = near_centre(&c, 6.0).collect();
    let median = [0, 1, 2].map(|i| {
        let mut v: Vec<u8> = disc.iter().map(|q| q[i]).collect();
        v.sort_unstable();
        v[v.len() / 2]
    });
    let side = m.screen(cx, [100., 20., 12.5]);
    let (w, _, px) = m.frame(cx);
    let at = px[(side.y as u32 * w + side.x as u32) as usize];
    assert!(close(median, 0xa99775, 12) && close(at, 0x949494, 10), "the region's disc median {median:?} (live #a99775), the side {at:?} (live #949494)");
    // Face-on the tint is fainter, and darker from below (live preview-shade-1129, r <= 10 px disc means: Top #9d9584,
    // Bottom #8b8271; ours were #a29578 and #9f9376 with one flat alpha).
    let mut wrong = Vec::new();
    for (name, v, want) in [("Top", noshape_render::StandardView::Top, 0x9d9584), ("Bottom", noshape_render::StandardView::Bottom, 0x8b8271)] {
        cx.update(|cx| m.view.read(cx).viewport.clone()).update(cx, |vp, cx| {
            vp.camera.set_view(v);
            vp.request_frame(cx);
        });
        m.pointer.frames(cx, &m.view);
        let q = m.exact(cx, [100., 20., 0.]);
        let c = m.crop(cx, q);
        let disc: Vec<[u8; 3]> = near_centre(&c, 10.0).collect();
        let mean = [0, 1, 2].map(|i| (disc.iter().map(|q| u32::from(q[i])).sum::<u32>() / disc.len() as u32) as u8);
        if !close(mean, want, 8) {
            wrong.push(format!("{name}: {mean:?} (live #{want:06x})"));
        }
    }
    assert!(wrong.is_empty(), "the picked region's disc mean {}", wrong.join("; "));
}

/// An idle depth arrow's shaft is antialiased across, as live's (workflow 03 s16, the Corner break arrow: two pixels at
/// #d5d7d9 / #c5c9cc across the shaft and its dark halo a pixel each side; ours drew a hard white core, qa
/// FEEL-CORNER-BREAK-VERTEX-PICK: 74-90 white px round the vertex vs live's 11).
#[gpui::test]
fn an_idle_arrows_shaft_is_antialiased_as_live(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "arrow-shaft");
    let id = cx.update(|cx| m.view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Extrude 1").map(|f| f.id)).expect("Extrude 1");
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    wait_until(cx, m.window, |cx| m.view.read(cx).ui.preview_before.is_some() && !m.view.read(cx).ui_busy());
    m.park(cx);
    let tip = m.exact(cx, [20., 15., 20.]);
    let up = (m.exact(cx, [20., 15., 21.]) - tip).normalize();
    let across = DVec2::new(-up.y, up.x);
    let (w, _, px) = m.frame(cx);
    let at = |p: DVec2| px[(p.y.round() as u32 * w + p.x.round() as u32) as usize];
    let lum = |c: [u8; 3]| (i32::from(c[0]) + i32::from(c[1]) + i32::from(c[2])) / 3;
    let (mut sums, mut first) = ([0usize; 4], Vec::new());
    for k in 8..22 {
        let mid = tip + up * f64::from(k);
        let profile: Vec<[u8; 3]> = (-6..=6).map(|j| at(mid + across * f64::from(j))).collect();
        let white = profile.iter().filter(|c| c.iter().all(|v| *v > 235)).count();
        let light = profile.iter().filter(|c| (150..=235).contains(&lum(**c))).count();
        let ends = lum(profile[0]).min(lum(profile[12]));
        let dark = profile.iter().filter(|c| lum(**c) < ends - 15).count();
        // The brightest pixel's share of the way from the halo to white (live (213 - 136) / (255 - 136) = 0.65 and 0.53 for
        // its two core pixels), in percent.
        let (lo, hi) = (profile.iter().map(|c| lum(*c)).min().unwrap_or(0), profile.iter().map(|c| lum(*c)).max().unwrap_or(0));
        let peak = (100 * (hi - lo) / (255 - lo).max(1)) as usize;
        for (s, v) in sums.iter_mut().zip([white, light, dark, peak]) {
            *s += v;
        }
        if first.len() < 3 {
            first.push(profile);
        }
    }
    let [white, light, dark, peak] = sums.map(|s| s as f64 / 14.0);
    assert!(
        white <= 1.0 && light >= 1.0 && dark >= 1.5 && (55.0..=75.0).contains(&peak),
        "per row: white {white:.2} (live ≤ 1), light {light:.2}, dark {dark:.2}, core {peak:.0} % from halo to white (live 53-65); rows {:?}",
        first
    );
}

/// A selected edge of a selected face is one solid #ffa90a band (live sel-gestures-1122 ps-box-crossing-result: the
/// face's boundary covers the band's core); alone it keeps its darker core (live hover-matrix-1121 edge-selected
/// (207,141,18)).
#[gpui::test]
fn a_selected_edge_of_a_selected_face_is_solid(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "hover-matrix-solid-band");
    let (edge, face) = (m.screen(cx, EDGE), m.screen(cx, FACE));
    let core = |c: &[[u8; 3]]| near_centre(c, 1.0).map(|p| p[0]).min().unwrap_or(0);
    m.pointer.move_to(cx, &m.view, edge);
    m.pointer.click(cx, &m.view, edge);
    m.park(cx);
    let alone = m.crop(cx, edge);
    assert!(core(&alone) < 225, "alone: its darker core ({:?})", near_centre(&alone, 1.0).collect::<Vec<_>>());
    m.pointer.move_to(cx, &m.view, face);
    m.pointer.click(cx, &m.view, face);
    m.park(cx);
    assert_eq!(cx.update(|cx| m.view.read(cx).selection.len()), 2, "the edge and its face selected");
    let both = m.crop(cx, edge);
    dump("edge-of-selected-face", &both);
    assert!(near_centre(&both, 1.5).all(|p| close(p, 0xffa90a, 16)), "one solid band ({:?})", near_centre(&both, 1.5).collect::<Vec<_>>());
}

/// Selected faces keep one hue on every side (live sel-gestures-1122 ps-box-crossing-result): the front (184,136,45),
/// the top (228,170,56).
#[gpui::test]
fn a_selected_front_face_is_the_tops_hue_darker(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "hover-matrix-front-fill");
    let (front, top) = (m.screen(cx, [20., 0., 10.]), m.screen(cx, FACE));
    for p in [front, top] {
        m.pointer.move_to(cx, &m.view, p);
        m.pointer.click(cx, &m.view, p);
    }
    m.park(cx);
    let (w, _, px) = m.frame(cx);
    let at = |p: DVec2| px[(p.y as u32 * w + p.x as u32) as usize];
    let (f, t) = (at(front), at(top));
    let hue = if new() { amber(f) && amber(t) && f[0] < t[0] && f[1] < t[1] && f[2] <= t[2] } else { near_rgb(f, 0xb8882d, 6) && near_rgb(t, 0xe4aa38, 6) };
    assert!(hue, "front {f:?} (live (184,136,45)), top {t:?} (live (228,170,56))");
}

/// qa ERR-SM-BAD-SELECTION-RED (live errors-1123 sheet-metal fl-joint2): with a Flange on a joint edge of Flange 1's
/// bend open, the joint edge is drawn red on the part (#bd3039), not only flagged.
#[gpui::test]
fn a_flange_on_a_joint_edge_draws_red_pixels(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [60, 40]] }] },
        { "type": "sheetMetalStart", "name": "Sheet metal model 1", "params": { "process": "THICKEN", "regions": ["Sketch 1 region 0"], "thickness": "2 mm", "radius": "2 mm" } },
        { "type": "sheetMetalFlange", "name": "Flange 1", "params": { "edges": ["edge through [20, 0, 2]"] } },
        { "type": "sheetMetalFlange", "name": "Flange 2", "params": { "edges": ["edge through [60, 25, 2]"] } },
        { "type": "sheetMetalFlange", "name": "Flange 3", "params": { "edges": ["edge through [29, 2, 2]"] } },
    ] });
    let m = matrix_studio_from(cx, "sm-flange-joint-red-px", start);
    // From above: from the matrix's front view Flange 1's wall hides the joint edge.
    cx.update(|cx| {
        let vp = m.view.read(cx).viewport.clone();
        vp.update(cx, |vp, cx| {
            vp.camera.rotation = noshape_render::Camera::look_rotation(DVec3::new(0., 0., -1.), DVec3::Y);
            vp.camera.target = DVec3::new(0.03, 0.02, 0.0);
            vp.request_frame(cx);
        });
    });
    m.park(cx);
    let red = |cx: &mut TestAppContext| m.frame(cx).2.iter().filter(|c| close(**c, 0xbd3039, 40)).count();
    let before = red(cx);
    let flange = cx.update(|cx| m.view.read(cx).studio(cx).and_then(|st| st.features.iter().find(|f| f.name == "Flange 3").map(|f| f.id))).expect("Flange 3");
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.edit_feature(flange, w, cx))).unwrap();
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy() && m.view.read(cx).edit.as_ref().is_some_and(|e| e.dialog.read(cx).status.is_some()));
    m.park(cx);
    let after = red(cx);
    assert!(after >= before + 20, "red px: {before} closed, {after} with the dialog open");
}

/// FEEL-EDIT-BODY-SHADE study: Extrude 1 edited, the frame's main colours (live manip-feel-1122 extrude-released: top
/// (132,144,156), front (168,196,212), the region through the front (184,184,164), through the left (164,160,132))
/// (cargo test -p noshape-part-studio-ui --lib print_edit_body_shade -- --ignored --nocapture).
#[gpui::test]
#[ignore = "T2: prints an edited Extrude's colours"]
fn print_edit_body_shade(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "edit-body-shade-study");
    let id = cx.update(|cx| m.view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Extrude 1").map(|f| f.id)).expect("Extrude 1");
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    wait_until(cx, m.window, |cx| m.view.read(cx).ui.preview_before.is_some() && !m.view.read(cx).ui_busy());
    m.park(cx);
    let (w, _, px) = m.frame(cx);
    for (name, p) in [("top", [20., 15., 20.]), ("front", [20., 0., 10.]), ("front low", [20., 0., 2.]), ("right low", [40., 15., 2.]), ("bottom centre", [20., 15., 0.])] {
        let q = m.screen(cx, p);
        println!("== {name} {:?}", px[(q.y as u32 * w + q.x as u32) as usize]);
    }
    let mut count: std::collections::HashMap<[u8; 3], usize> = std::collections::HashMap::new();
    for p in px.iter().filter(|p| !(p[0] > 225 && p[1] > 225 && p[2] > 225)) {
        *count.entry([p[0] / 4 * 4, p[1] / 4 * 4, p[2] / 4 * 4]).or_default() += 1;
    }
    let mut top: Vec<_> = count.into_iter().collect();
    top.sort_by_key(|t| std::cmp::Reverse(t.1));
    for (c, n) in top.into_iter().take(12) {
        println!("  [{c:?}] {n}");
    }
}

/// ERR-TOOL-BODY-COLOUR: a failing tool body is matte dark red, no grey highlight (live errors-1123: an extrude
/// missing the parts, its sides (130,62,67); a revolve's ring (135,63,69)); its main colour within 10.
#[gpui::test]
fn a_failing_tool_body_is_lives_matte_dark_red(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let base = serde_json::json!([
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } }
    ]);
    let cases = [
        ("extrude add-miss", 0x823e43, serde_json::json!([
            { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "circle": [[70, 15], [78, 15]] }] },
            { "type": "extrude", "name": "Tool", "params": { "entities": ["Sketch 2 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "ADD", "defaultScope": false, "booleanScope": [] } }
        ])),
        ("revolve remove-miss", 0x873f45, serde_json::json!([
            { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "corner_rectangle": [[60, 5], [70, 15]] }] },
            { "type": "newSketch", "name": "Sketch 4", "plane": "Top", "shapes": [{ "line": [[50, -5], [50, 25]] }] },
            { "type": "revolve", "name": "Tool", "params": { "entities": ["Sketch 2 region 0"], "axis": ["Sketch 4 edges"], "operationType": "REMOVE", "defaultScope": false, "booleanScope": [] } }
        ])),
    ];
    for (name, live, extra) in cases {
        let mut features = base.as_array().unwrap().clone();
        features.extend(extra.as_array().unwrap().iter().cloned());
        let m = matrix_studio_from(cx, "failed-tool-study", serde_json::json!({ "units": "mm", "features": features }));
        let id = cx.update(|cx| m.view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Tool").map(|f| f.id)).expect("the tool feature");
        cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
        wait_until(cx, m.window, |cx| m.view.read(cx).ui.preview_before.is_some() && !m.view.read(cx).ui_busy());
        m.park(cx);
        let failed = cx.update(|cx| m.view.read(cx).tool_failed());
        let (w, _, px) = m.frame(cx);
        let red = |p: &[u8; 3]| p[0] as i32 - p[1] as i32 > 12 && p[0] < 215 && p[0] as i32 - p[2] as i32 > 8;
        if name == "extrude add-miss" {
            // Its round sides have no dark line, as its edges have none (live ticket-hole-miss-14).
            let at = m.screen(cx, [70.0, 15.0, 5.0]);
            let row = |x: i32| px[at.y as usize * w as usize + x as usize];
            for step in [-1, 1] {
                // From the middle outwards, past what stands before it (the depth's arrow).
                let out: Vec<[u8; 3]> = (0..200).map(|i| row(at.x as i32 + step * i)).collect();
                let runs = |from: usize| out[from..].iter().take_while(|p| red(p)).count();
                let from = (0..out.len()).find(|i| runs(*i) > 12).unwrap_or_else(|| panic!("{name}: no side of the tool in {out:?}"));
                let end = from + runs(from);
                let inner = out[end - 6][0] as i32;
                assert!(out[end - 5..(end + 3).min(out.len())].iter().all(|p| p[0] as i32 > inner - 20), "{name}: a dark line at the tool's side {:?}", &out[end - 8..(end + 5).min(out.len())]);
            }
        }
        let mut count: std::collections::HashMap<[u8; 3], usize> = std::collections::HashMap::new();
        for p in px.iter().filter(|p| red(p)) {
            *count.entry([p[0] / 3 * 3, p[1] / 3 * 3, p[2] / 3 * 3]).or_default() += 1;
        }
        let mut top: Vec<_> = count.into_iter().collect();
        top.sort_by_key(|t| std::cmp::Reverse(t.1));
        let main = top.first().map(|t| t.0).unwrap_or_default();
        let own = if new() { top.first().is_some_and(|t| t.0[0] >= 140 && t.0[1] <= 80 && t.0[2] <= 80) } else { near_rgb(main, live, 10) };
        assert!(failed && own, "{name}: failed {failed}, its main colour {main:?}, live #{live:06x} ({:?})", &top[..top.len().min(6)]);
    }
}

/// FEEL-TRANSFORM-TRIAD-LOOK (qa manipnav r6): Translate by XYZ's hovered X arrow is one solid blue stroke over the part
/// (live), not broken every ~3 px by the part's edges.
#[gpui::test]
fn a_hovered_triad_arrow_is_solid_blue_over_the_part(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "triad-solid");
    let part = cx.update(|cx| m.view.read(cx).display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).map(|b| Reference::Body(b.id.clone()))).expect("the block");
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_feature("transform", w, cx))).unwrap();
    draw(cx, m.window);
    cx.update(|cx| m.view.update(cx, |v, cx| {
        if let Some(e) = &v.edit {
            e.dialog.update(cx, |d, _| {
                d.feature.params.set("transformType", noshape_model::params::ParamValue::Enum("TRANSLATION_3D".into()));
                d.feature.params.set("entities", noshape_model::params::ParamValue::Query(vec![part.clone()]));
            });
        }
    }));
    draw(cx, m.window);
    // The default view (the shaft slanted, as qa's manipnav m10), then from the top-front edge's side at the block's
    // centre: the X shaft (from the centre) along that edge on screen, the edge in front of it (qa manipnav r6).
    for edge_view in [false, true] {
        if edge_view {
            cx.update(|cx| {
                let vp = m.view.read(cx).viewport.clone();
                vp.update(cx, |vp, cx| {
                    vp.camera.rotation = noshape_render::Camera::look_rotation(DVec3::new(0., 15., -10.).normalize(), DVec3::Z);
                    vp.camera.target = DVec3::new(0.02, 0.015, 0.01);
                    vp.request_frame(cx);
                });
            });
            draw(cx, m.window);
        }
        let (a, b) = cx.update(|cx| {
            let v = m.view.read(cx);
            let t = v.current_triad(cx).expect("the triad");
            let s = v.triad_hit_segments(&t, cx)[0];
            (s.0, s.1)
        });
        let at = |cx: &mut TestAppContext, p: DVec3| m.exact(cx, [p.x * 1000.0, p.y * 1000.0, p.z * 1000.0]);
        let (sa, sb) = (at(cx, a), at(cx, b));
        m.pointer.move_to(cx, &m.view, sa.lerp(sb, 0.4).round());
        assert_eq!(cx.update(|cx| m.view.read(cx).ui.triad_hover), Some(0), "the X arrow hovered (edge view {edge_view})");
        let (w, _, px) = m.frame(cx);
        m.dump(cx, &format!("cell-triad_arrow-{edge_view}"), sa.lerp(sb, 0.3).round());
        // At every step along the stroke, across it a pixel mostly the light core #97B1D9 over the #3F6FAC outline (live's
        // shaft is antialiased across its width); qa r6-r10 saw the core in steps, the outline between them, 13 gaps
        // in 56 px.
        let own = &noshape_scene::palette::view().handle.triad_hovered;
        let [outline, core] = [(0x3f6fac, own.outline), (0x97b1d9, own.middle)].map(|(classic, own)| by_look(classic, own.hex())).map(|c| DVec3::new((c >> 16) as f64, (c >> 8 & 0xff) as f64, (c & 0xff) as f64));
        let n = (sb - sa).length().floor() as usize;
        let across = (sb - sa).normalize().perp();
        let rgb = |p: DVec2| {
            let c = px[(p.y as u32 * w + p.x as u32) as usize];
            DVec3::new(c[0] as f64, c[1] as f64, c[2] as f64)
        };
        let share: Vec<(DVec2, f64)> = (n / 10..n / 2).map(|k| sa.lerp(sb, k as f64 / n as f64)).map(|q| {
            // Only pixels on the outline-core blend (not the light part or background beside the stroke).
            let best = (-2..=2).map(|k| {
                let c = rgb(q + across * (k as f64 * 0.5)) - outline;
                let t = c.dot(core - outline) / (core - outline).length_squared();
                if (c - (core - outline) * t).length() < 20.0 { t } else { 0.0 }
            }).fold(0.0, f64::max);
            (q, best)
        }).collect();
        let gaps = share.iter().filter(|s| s.1 < 0.6).count();
        assert!(gaps == 0, "edge view {edge_view}: {gaps} of {} centre-line pixels not the core: {share:?}", share.len());
        // At every step along the shaft, beside the core a pixel of the full outline (live's rims ~1.3 px; qa 8641c8b2a:
        // ours were 0.75 px, never a full outline pixel and lighter every ~7 columns).
        let rim: Vec<(f64, f64)> = share.iter().map(|&(q, _)| {
            let side = |sign: f64| (3..=9).map(|k| rgb(q + across * sign * (k as f64 * 0.25)).distance(outline)).fold(f64::MAX, f64::min);
            (side(1.0), side(-1.0))
        }).collect();
        // The new look's rim is 1 px: at some steps no pixel has all of it, but one has most of it over what's beside.
        let most = |q: DVec2| [1.0, -1.0].into_iter().any(|sign| {
            let full = outline - rgb(q + across * sign * 4.0);
            (3..=9).any(|k| {
                let c = outline - rgb(q + across * sign * (k as f64 * 0.25));
                let gone = c.dot(full) / full.length_squared();
                gone <= 0.3 && (c - full * gone).length() < 20.0
            })
        });
        let faint = rim.iter().zip(&share).filter(|(r, s)| r.0.min(r.1) > 24.0 && !(new() && most(s.0))).count();
        assert!(faint == 0, "edge view {edge_view}: {faint} of {} steps without a full outline pixel: {rim:?}", rim.len());
    }
}

/// FEEL-TRANSFORM-TRIAD-LOOK (qa manipnav r6, live manip-feel-1122): while Translate by XYZ's X arrow is dragged, live
/// keeps the part's orange outline at its first place (the light grey ghost, #C2CDD5) and draws the moved part opaque,
/// its top #99C0D7 (live transform-x-drag: 7821 top px, 2418 ghost, 1384 orange); ours drew no outline (the outline mask
/// skipped see-through parts).
#[gpui::test]
fn a_dragged_triad_keeps_the_outline_and_an_opaque_part(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "triad-drag-look");
    let part = cx.update(|cx| m.view.read(cx).display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).map(|b| Reference::Body(b.id.clone()))).expect("the block");
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_feature("transform", w, cx))).unwrap();
    draw(cx, m.window);
    cx.update(|cx| m.view.update(cx, |v, cx| {
        if let Some(e) = &v.edit {
            e.dialog.update(cx, |d, _| {
                d.feature.params.set("transformType", noshape_model::params::ParamValue::Enum("TRANSLATION_3D".into()));
                d.feature.params.set("entities", noshape_model::params::ParamValue::Query(vec![part.clone()]));
            });
        }
    }));
    draw(cx, m.window);
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
    let (a, b) = cx.update(|cx| {
        let v = m.view.read(cx);
        let t = v.current_triad(cx).expect("the triad");
        let s = v.triad_hit_segments(&t, cx)[0];
        (s.0, s.1)
    });
    let at = |cx: &mut TestAppContext, p: DVec3| m.exact(cx, [p.x * 1000.0, p.y * 1000.0, p.z * 1000.0]);
    let (sa, sb) = (at(cx, a), at(cx, b));
    let grab = sa.lerp(sb, 0.4).round();
    m.pointer.move_to(cx, &m.view, grab);
    let count = |px: &[[u8; 3]]| {
        let near = |c: u32, t: i32| px.iter().filter(|p| close(**p, c, t)).count();
        let orange = px.iter().filter(|p| if new() { close(**p, 0xffa90a, 24) } else { p[0] > 220 && (120..200).contains(&p[1]) && p[2] < 90 }).count();
        (near(0x99c0d7, by_look(12, 4)), px.iter().filter(|p| near_rgb(**p, 0xc2cdd5, 8)).count(), orange)
    };
    let rest = count(&m.frame(cx).2);
    let mut vcx = gpui_kit::VisualTestContext::from_window(m.window, cx);
    let dir = (sb - sa).normalize();
    let p0 = m.pointer.window_point(&mut vcx, grab);
    vcx.simulate_mouse_down(p0, gpui_kit::MouseButton::Left, gpui_kit::Modifiers::default());
    for k in 1..=6 {
        let p = m.pointer.window_point(&mut vcx, grab + dir * (10.0 * k as f64));
        vcx.simulate_mouse_move(p, gpui_kit::MouseButton::Left, gpui_kit::Modifiers::default());
        m.pointer.frames(cx, &m.view);
    }
    for _ in 0..20 {
        m.pointer.frames(cx, &m.view);
    }
    let (w, _, px) = m.frame(cx);
    let dragged = count(&px);
    // The part's top where it stood, beside the moved part: the new look's ghost is a grey darker than the page and the
    // planes, and no longer the top's.
    let stood = m.screen(cx, [3., 15., 20.]);
    m.dump(cx, "cell-triad_stood", stood);
    let stood = px[(stood.y as u32 * w + stood.x as u32) as usize];
    let ghost = if new() { !near_rgb(stood, LIT_TOP, 12) && stood.iter().all(|v| (0xb0..=0xd8).contains(v)) && stood.iter().max().zip(stood.iter().min()).is_some_and(|(a, b)| a - b <= 16) } else { dragged.1 > 300 && near_rgb(stood, 0xc2cdd5, 8) };
    println!("triad drag (live top #99C0D7 px, ghost #C2CDD5 px, orange px): at rest {rest:?}, dragged {dragged:?}");
    assert!(dragged.0 > 3000 && ghost && dragged.2 * 2 > rest.2, "dragged: the moved top opaque, the ghost, its outline kept (live (7821, 2418, 1384)): {dragged:?} (at rest {rest:?}), where it stood {stood:?}");
    let mut vcx = gpui_kit::VisualTestContext::from_window(m.window, cx);
    let end = m.pointer.window_point(&mut vcx, grab + dir * 60.0);
    vcx.simulate_mouse_up(end, gpui_kit::MouseButton::Left, gpui_kit::Modifiers::default());
}

/// The pixels across a lit edge's band: the column through `at` (crop px), 4 px each way.
fn across(crop: &[[u8; 3]], at: DVec2) -> Vec<[u8; 3]> {
    (at.y as usize - 4..=at.y as usize + 4).map(|y| crop[y * 80 + at.x as usize]).collect()
}

// Live ps-owner-matrix-1124: an edge hovered while its own face is selected draws its hover band with the face's
// selected line under its core, #FFC06A all through (no dark edge line: the plain hover's core reads #D8B080..#C8A070).
#[gpui::test]
fn an_edge_hovered_on_its_selected_face_has_no_dark_core(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let c = cell(cx, EDGE, State::HoveredWith(FACE));
    let col = across(&c, DVec2::new(40.0, 40.0));
    assert!(col.iter().any(|p| close(*p, 0xffc06a, 8)) && !col.iter().any(|p| close(*p, 0xffa90a, 12) || (!new() && p[0] < 0xd8 && p[2] < 0x80) || is_line(*p, 0)), "across the band {col:02x?}");
}

// A face hovered with one of its edges selected: that edge's band flat #F8A820, the face's hover line under its core
// (at rest #D09018..#C88810 with the darker line through).
#[gpui::test]
fn a_selected_edge_on_its_hovered_face_is_a_flat_band(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let c = cell(cx, FACE, State::HoveredWith(EDGE));
    let m = matrix_studio(cx, "hover-matrix-owner");
    let col = across(&c, m.screen(cx, EDGE) - m.screen(cx, FACE) + DVec2::new(40.0, 40.0));
    assert!(col.iter().any(|p| close(*p, 0xf8a820, 8)) && !col.iter().any(|p| (!new() && p[0] < 0xe8 && p[2] < 0x30) || is_line(*p, 0)), "across the band {col:02x?}");
}

/// qa ERR-SM-BAD-SELECTION-RED (live errors-1123 sheet-metal fl-joint2 vp): from the default view, where Flange 1's
/// wall hides the joint edge, live draws it red over the wall (its red line inside the wall's face, a few px above the
/// wall's bottom outline), as a picked edge is drawn through the part.
#[gpui::test]
fn a_failing_flanges_joint_edge_is_red_through_the_wall(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [60, 40]] }] },
        { "type": "sheetMetalStart", "name": "Sheet metal model 1", "params": { "process": "THICKEN", "regions": ["Sketch 1 region 0"], "thickness": "2 mm", "radius": "2 mm" } },
        { "type": "sheetMetalFlange", "name": "Flange 1", "params": { "edges": ["edge through [20, 0, 2]"] } },
        { "type": "sheetMetalFlange", "name": "Flange 2", "params": { "edges": ["edge through [60, 25, 2]"] } },
        { "type": "sheetMetalFlange", "name": "Flange 3", "params": { "edges": ["edge through [29, 2, 2]"] } },
    ] });
    let m = matrix_studio_from(cx, "sm-flange-joint-red-wall", start);
    m.park(cx);
    let red = |cx: &mut TestAppContext| m.frame(cx).2.iter().filter(|c| close(**c, 0xbd3039, 40)).count();
    let before = red(cx);
    let flange = cx.update(|cx| m.view.read(cx).studio(cx).and_then(|st| st.features.iter().find(|f| f.name == "Flange 3").map(|f| f.id))).expect("Flange 3");
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.edit_feature(flange, w, cx))).unwrap();
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy() && m.view.read(cx).edit.as_ref().is_some_and(|e| e.dialog.read(cx).status.is_some()));
    m.park(cx);
    let after = red(cx);
    assert!(after >= before + 40, "red px: {before} closed, {after} with the dialog open");
}

/// Qa SKETCH-MIRROR-LINE-LOOK (live sketch-tools-1123 mirror-pattern.md): Mirror's picked line is pale yellow-green
/// (242,255,128) with (215,226,150) edges, 2 px, under the parked pointer; qa measured ours darker (189,199,100).
#[gpui::test]
fn the_picked_mirror_line_is_live_pale_yellow_green(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "hover-matrix-mirror-line");
    m.edit_sketch(cx);
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.activate_tool(Tool::Mirror, w, cx))).unwrap();
    let p = m.screen(cx, SK_LINE);
    m.pointer.move_to(cx, &m.view, p);
    m.pointer.click(cx, &m.view, p);
    m.park(cx);
    assert!(cx.update(|cx| m.view.read(cx).sketch.as_ref().and_then(|ed| ed.shown_mirror_line()).is_some()), "the line picked as the mirror line");
    let c = m.crop(cx, p);
    let column: Vec<[u8; 3]> = (30..51).map(|y| c[y * 80 + 40]).collect();
    let lit = column.iter().filter(|px| if new() { close(**px, 0xf2ff80, 24) } else { px[1] > 180 && px[1] >= px[0] && (px[1] as i32 - px[2] as i32) > 60 }).count();
    assert!(column.iter().any(|px| close(*px, 0xf2ff80, 16)) && (1..=3).contains(&lit), "rows 30..50 across the line: {column:?}");
}

/// Live mc-reach-1124 (FEEL-MC-PS-MARKER-REACH (2)): the pointer on the block's top-front edge, from its midpoint toward
/// the corner: the Mate connector stays at the midpoint to 26 px of the 56 px half, then goes to the corner end (Z along
/// the edge) from 27 px.
#[gpui::test]
fn a_mate_connector_along_an_edge_goes_to_its_nearer_end_past_half_way(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "20 mm", "operationType": "NEW" } }
    ] });
    let m = matrix_studio_from(cx, "mc-edge-half", start);
    wait_until(cx, m.window, |cx| !m.view.read(cx).display.bodies.is_empty() && !m.view.read(cx).ui_busy());
    m.park(cx);
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_feature("mateConnector", w, cx))).unwrap();
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
    let (mid, corner) = (m.exact(cx, [20., 0., 20.]), m.exact(cx, [40., 0., 20.]));
    let mut got = Vec::new();
    for f in [0.2, 0.4, 0.6, 0.8] {
        m.pointer.move_to(cx, &m.view, (mid + (corner - mid) * f).round());
        wait_until(cx, m.window, |cx| m.view.read(cx).inference_choice().is_some());
        let at = cx.update(|cx| m.view.read(cx).inference_choice().map(|p| (p.frame.origin * 1e3).round()));
        got.push((f, at));
    }
    let want = |f: f64| if f < 0.5 { DVec3::new(20., 0., 20.) } else { DVec3::new(40., 0., 20.) };
    assert!(got.iter().all(|(f, at)| *at == Some(want(*f))), "fraction of the half, glyph at (mm): {got:?}; {:.1} px half", mid.distance(corner));
}

/// Along the line through the crop's centre in direction `d`, 34 px either way: the steps with `rgb` within 2 px across
/// it, and the bare steps (no orange and no blue within 2 px: a dash's gap).
fn dashes(crop: &[[u8; 3]], d: DVec2, rgb: u32) -> (usize, usize) {
    let d = d.normalize();
    let n = DVec2::new(-d.y, d.x);
    let across = |k: i32| {
        (-2..=2).filter_map(move |j| {
            let q = DVec2::new(40.0, 40.0) + d * k as f64 + n * j as f64;
            let (x, y) = (q.x.round() as i32, q.y.round() as i32);
            ((0..80).contains(&x) && (0..80).contains(&y)).then(|| crop[(y * 80 + x) as usize])
        })
    };
    let lit = (-34..=34).filter(|&k| across(k).any(|c| close(c, rgb, 24))).count();
    let bare = (-34..=34).filter(|&k| across(k).all(|c| !(c[0] >= 0xd0 && c[2] <= 0xb0) && !sketch_blue(c))).count();
    (lit, bare)
}

// A construction line in sketch edit (live sk-hover-matrix-1123 CL-N / CL-SS, raw/mx): hovered, its dashes take the
// #ffc685 band and its gaps stay bare; selected, the dashes are #ffa90a and stay so under the pointer (no hover tint).
#[gpui::test]
fn sk_a_construction_lines_dashes_take_the_hover_and_selected_bands(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "construction-hover");
    m.edit_sketch(cx);
    let p = m.screen(cx, SK_LINE);
    m.pointer.move_to(cx, &m.view, p);
    m.pointer.click(cx, &m.view, p);
    cx.update_window(m.window, |_, w, cx| {
        m.view.update(cx, |v, cx| {
            v.toggle_construction(w, cx);
            if let Some(ed) = &mut v.sketch {
                ed.selection.clear();
            }
            v.refresh_scene(false, cx);
        })
    })
    .unwrap();
    m.park(cx);
    let d = screen_dir(cx, &m, SK_LINE, [1., 0., 0.]);
    approach(cx, &m, p);
    let (lit, bare) = dashes(&m.crop(cx, p), d, 0xffc685);
    assert!(lit >= 20 && bare >= 3, "hovered: {lit} lit, {bare} bare steps of 69");
    m.pointer.click(cx, &m.view, p);
    m.park(cx);
    let selected = m.crop(cx, p);
    let (lit, bare) = dashes(&selected, d, 0xffa90a);
    assert!(lit >= 20 && bare >= 3, "selected: {lit} lit, {bare} bare steps of 69");
    approach(cx, &m, p);
    let both = m.crop(cx, p);
    // Within 3 px of the line, 34 px either way: no pixel changes under the pointer.
    let n = DVec2::new(-d.y, d.x).normalize();
    let changed: Vec<(i32, [u8; 3], [u8; 3])> = (-34..=34)
        .flat_map(|k| (-3..=3).map(move |j| (k, j)))
        .filter_map(|(k, j)| {
            let q = DVec2::new(40.0, 40.0) + d.normalize() * k as f64 + n * j as f64;
            let i = (q.y.round() as usize) * 80 + q.x.round() as usize;
            selected[i].iter().zip(both[i]).any(|(a, b)| a.abs_diff(b) > 8).then_some((k, selected[i], both[i]))
        })
        .collect();
    assert!(changed.is_empty(), "selected, then hovered too: {} px changed, {:02x?}", changed.len(), &changed[..changed.len().min(4)]);
}

// A feature-list row hovered while a sketch is open (live sk-hover-matrix-1123, "Sketch 2" / "Block" rows): nothing is
// drawn in the graphics area (outside the sketch, Extrude 1's row outlines its part).
#[gpui::test]
fn sk_a_feature_rows_hover_draws_nothing_while_a_sketch_is_open(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "row-hover-in-sketch");
    m.edit_sketch(cx);
    m.park(cx);
    let ids: Vec<(String, noshape_model::reference::FeatureId)> = cx.update(|cx| m.view.read(cx).studio(cx).map(|st| st.features.iter().filter(|f| f.name != "Sketch 2").map(|f| (f.name.clone(), f.id)).collect()).unwrap_or_default());
    assert!(!ids.is_empty(), "Sketch 1 and Extrude 1");
    m.pointer.frames(cx, &m.view);
    let still = m.frame(cx);
    for (name, f) in ids {
        m.view.update(cx, |v, cx| {
            v.ui.list_hover = Some(f);
            v.refresh_scene(false, cx);
        });
        m.pointer.frames(cx, &m.view);
        let now = m.frame(cx);
        let changed = still.2.iter().zip(&now.2).filter(|(p, q)| p.iter().zip(q.iter()).any(|(x, y)| x.abs_diff(*y) > 8)).count();
        assert_eq!(changed, 0, "{name}'s row hovered changed {changed} px");
        m.view.update(cx, |v, cx| {
            v.ui.list_hover = None;
            v.refresh_scene(false, cx);
        });
        m.pointer.frames(cx, &m.view);
    }
}

// Select other (`) on a sketch line between two regions (live sk-leftovers-1124): Edge, then a Face row for the region on
// each side of it.
#[gpui::test]
fn sk_select_other_on_a_line_between_two_regions_lists_both(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "20 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [
            { "corner_rectangle": [[60, 0], [100, 20]] },
            { "line": [[80, 0], [80, 20]] }
        ] }
    ] });
    let m = matrix_studio_from(cx, "select-other-two-regions", start);
    m.edit_sketch(cx);
    let p = m.screen(cx, [80., 10., 0.]);
    approach(cx, &m, p);
    cx.update_window(m.window, |_, _, cx| m.view.update(cx, |v, cx| v.select_other(false, cx))).unwrap();
    let rows: Vec<String> = cx.update(|cx| {
        let v = m.view.read(cx);
        let label = v.labeler(cx);
        v.ui.select_other.as_ref().map(|s| s.hits.iter().map(|r| label(r)).collect()).unwrap_or_default()
    });
    assert_eq!(rows.first().map(String::as_str), Some("Edge of Sketch 2"), "{rows:?}");
    assert_eq!(rows.iter().filter(|r| *r == "Face of Sketch 2").count(), 2, "a region each side: {rows:?}");
}


/// The darkest pixel within `r` px of the crop's centre (a 1 px line's core).
fn darkest(crop: &[[u8; 3]], r: f64) -> [u8; 3] {
    near_centre(crop, r).min_by_key(|c| c.iter().map(|&v| v as u32).sum::<u32>()).unwrap_or([255; 3])
}

// A dimension's line in sketch edit (live sk-hover-matrix-1123 DL-N / DL-SS, raw/mx; workflow 32 step 42): black, hovered
// #9c7611, selected #705610, the same under the pointer (no hover tint); each at 83 % at its core (#272829 / #aa8b38 /
// #857037 over #edf2f6), so a slanted selected leader is soft gold with no pixel at the full colour.
#[gpui::test]
fn sk_a_dimension_line_is_lives_gold_hovered_and_selected(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "dimension-line-hover");
    m.edit_sketch(cx);
    dimension_line_cell(cx, &m, SK_LINE, glam::DVec2::new(0.075, -0.012));
}

/// Live sketch-hover-face: a dimension in a sketch on a face looks as on a plane (the face doesn't light round it).
#[gpui::test]
fn sk_a_dimension_on_a_face_is_gold_as_on_a_plane(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = b12_studio(cx, "dimension-on-a-face", true, |call| {
        b12_draw(call, serde_json::json!([{ "tool": "line", "points": [[5, 8], [35, 8]] }]));
    });
    dimension_line_cell(cx, &m, [20., 8., 20.], glam::DVec2::new(0.02, 0.016));
}

/// The line under `line_at` given a length dimension placed at `place` (sketch metres), its dimension line's core read
/// at rest, hovered, selected and both (live #000 / #9c7611 / #6f5610 / #6f5610), and an extension line hovered.
fn dimension_line_cell(cx: &mut TestAppContext, m: &Matrix, line_at: [f64; 3], place: glam::DVec2) {
    let z = line_at[2];
    let p = m.screen(cx, line_at);
    m.pointer.move_to(cx, &m.view, p);
    let line = cx.update(|cx| m.view.read(cx).sketch.as_ref().and_then(|ed| ed.hover)).expect("the line under the pointer");
    m.park(cx);
    cx.update_window(m.window, |_, w, cx| {
        m.view.update(cx, |v, cx| {
            v.with_sketch(cx, |_, data| {
                crate::sketch_mode::add_dimension(data, noshape_sketch::ConstraintKind::Length { curve: line, value: 0.03 }, Some(place), None)
            });
            v.regen_sync(w, cx);
        })
    })
    .unwrap();
    m.pointer.frames(cx, &m.view);
    // Between the dimension line's arrowhead (16 px from its end) and the text's gap in its middle (the extension lines
    // run along y), in mm on the Top plane.
    let segs = cx.update(|cx| {
        let v = m.view.read(cx);
        let (Some(ed), Some(data)) = (v.sketch.as_ref(), v.sketch_data(cx)) else { return Vec::new() };
        ed.dimension_graphics(&data, &Default::default()).into_iter().flat_map(|g| g.segments).collect::<Vec<_>>()
    });
    let seg = segs.iter().filter(|s| (s[1] - s[0]).x.abs() > 4.0 * (s[1] - s[0]).y.abs()).max_by(|a, b| (a[1] - a[0]).length().total_cmp(&(b[1] - b[0]).length())).copied().unwrap_or_else(|| panic!("the dimension line: {segs:?}"));
    let mid = (seg[0] + (seg[1] - seg[0]) * 0.28) * 1000.0;
    let at = m.screen(cx, [mid.x, mid.y, z]);
    let before = darkest(&m.crop(cx, at), 3.0);
    approach(cx, m, at);
    let hovered = darkest(&m.crop(cx, at), 3.0);
    assert!(cx.update(|cx| m.view.read(cx).sketch.as_ref().is_some_and(|ed| ed.hover_constraint.is_some())), "the dimension hovered");
    m.pointer.click(cx, &m.view, at);
    m.park(cx);
    let selected_crop = m.crop(cx, at);
    let selected = darkest(&selected_crop, 3.0);
    // Slanted in iso, the selected line is mostly soft gold, as live's leader (qa flow 32 step 42: 93 px near #836f35).
    let lightest = |crop: &[[u8; 3]]| near_centre(crop, 6.0).max_by_key(|c| c.iter().map(|&v| v as u32).sum::<u32>()).unwrap_or([255; 3]);
    let ground = lightest(&selected_crop);
    // (The new look's dimension lines are solid.)
    let at_83 = |rgb: u32| {
        let rgb = themed(rgb).expect("one colour");
        if new() {
            return rgb;
        }
        let c = [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8];
        c.iter().zip(ground).fold(0u32, |acc, (&v, g)| acc << 8 | (v as f32 * 0.83 + g as f32 * 0.17).round() as u32)
    };
    // Within 6 px of the point: the arrowhead (overlapping strokes, full colour in live too) stays out.
    let soft = near_centre(&selected_crop, 6.0).filter(|c| near_rgb(*c, at_83(0x6f5610), 12)).count();
    let full = near_centre(&selected_crop, 6.0).filter(|c| close(*c, 0x6f5610, 8)).count();
    approach(cx, m, at);
    let both = darkest(&m.crop(cx, at), 3.0);
    // An extension line lights it too (live DE-N #aa8b38).
    cx.update_window(m.window, |_, _, cx| {
        m.view.update(cx, |v, cx| {
            if let Some(ed) = &mut v.sketch {
                ed.selected_constraints.clear();
            }
            v.refresh_scene(false, cx);
        })
    })
    .unwrap();
    m.park(cx);
    let ext = segs.iter().filter(|s| (s[1] - s[0]).y.abs() > 4.0 * (s[1] - s[0]).x.abs()).max_by(|a, b| (a[1] - a[0]).length().total_cmp(&(b[1] - b[0]).length())).copied().expect("an extension line");
    let e = (ext[0] + (ext[1] - ext[0]) * 0.6) * 1000.0;
    let at_ext = m.screen(cx, [e.x, e.y, z]);
    approach(cx, m, at_ext);
    let ext_lit = darkest(&m.crop(cx, at_ext), 3.0);
    let ext_hovered = cx.update(|cx| m.view.read(cx).sketch.as_ref().and_then(|ed| ed.hover_constraint));
    let got = [before, hovered, selected, both];
    let want = [0x000000, 0x9c7611, 0x6f5610, 0x6f5610].map(at_83);
    assert!(got.iter().zip(want).all(|(c, w)| near_rgb(*c, w, 8)), "line core before, hovered, selected, both: {got:02x?}, want {want:06x?} over {ground:02x?} at {mid:?} mm, {segs:?}");
    assert!(ext_hovered.is_some() && ext_lit[0] > 0x80 && ext_lit[0] > ext_lit[1] && ext_lit[1] > ext_lit[2], "the extension line hovered: {ext_hovered:?} {ext_lit:02x?}");
    assert!(if new() { full >= 8 } else { soft >= 8 && full == 0 }, "the selected slanted line's soft gold px {soft}, full-colour px {full} (live: soft, none full)");
}

/// Sketch 2's targets of live sk-hover-matrix-1124: its point, line end, line, arc, circle, circle region, circle centre
/// and arc centre.
const SK_1124: [(&str, [f64; 3]); 8] = [
    ("P", [60., 25., 0.]),
    ("LE", [90., 5., 0.]),
    ("LN", [68., 5., 0.]),
    ("AR", [75.5659, 22.98, 0.]),
    ("CI", [100., 14., 0.]),
    ("RG", [103., 22., 0.]),
    ("CC", [100., 20., 0.]),
    ("AC", [75., 15., 0.]),
];

fn sk_1124(name: &str) -> [f64; 3] {
    SK_1124.iter().find(|t| t.0 == name).map(|t| t.1).expect("a target")
}

/// Pixels of two crops more than 8 apart in a channel.
fn changed(a: &[[u8; 3]], b: &[[u8; 3]]) -> usize {
    a.iter().zip(b).filter(|(x, y)| x.iter().zip(y.iter()).any(|(p, q)| (*p as i32 - *q as i32).abs() > 8)).count()
}

/// The crop round `target`, the pointer parked, then come onto it (after `select` was clicked, when given).
fn rest_and_lit(cx: &mut TestAppContext, m: &Matrix, select: Option<[f64; 3]>, target: [f64; 3]) -> (Vec<[u8; 3]>, Vec<[u8; 3]>) {
    m.reset(cx);
    if let Some(s) = select {
        let q = m.screen(cx, s);
        approach(cx, m, q);
        m.pointer.click(cx, &m.view, q);
        m.park(cx);
    }
    let p = m.screen(cx, target);
    let rest = m.crop(cx, p);
    approach(cx, m, p);
    (rest, m.crop(cx, p))
}

// Live sk-hover-matrix-1124: what is selected doesn't change when the pointer comes onto it (P, LE, CI, RG, CC: 0 px
// changed; LN, AC, AR: nothing on the target), in sketch edit and on the committed sketch in the Part Studio.
#[gpui::test]
fn sk_hovering_whats_selected_changes_nothing(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "selected-then-hovered");
    let mut bad = Vec::new();
    for edit in [false, true] {
        if edit {
            m.edit_sketch(cx);
        }
        for (name, t) in SK_1124 {
            // (In the Part Studio a sketch's line, arc and arc centre aren't in live's cells.)
            if !edit && matches!(name, "LN" | "AR" | "AC" | "LE") {
                continue;
            }
            let (sel, lit) = rest_and_lit(cx, &m, Some(t), t);
            let n = changed(&sel, &lit);
            if n > 4 {
                bad.push(format!("{}{name}: {n} px", if edit { "sketch edit " } else { "Part Studio " }));
            }
        }
    }
    assert!(bad.is_empty(), "selected then hovered changed: {bad:?}");
}

// Live sk-hover-matrix-1124: a centre point lights as it does with nothing selected when its circle or arc is (CC-CS 108
// = CC-N, AC-AS 286 = AC-N); a region lights as unselected with a line selected (RG-LS 422 = RG-N).
#[gpui::test]
fn sk_centres_and_regions_light_alike_whatever_else_is_selected(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "centre-with-curve-selected");
    m.edit_sketch(cx);
    let mut bad = Vec::new();
    for (sel, target, r) in [("CI", "CC", 8.0), ("AR", "AC", 8.0), ("LN", "RG", 40.0)] {
        let (_, alone) = rest_and_lit(cx, &m, None, sk_1124(target));
        let (_, with) = rest_and_lit(cx, &m, Some(sk_1124(sel)), sk_1124(target));
        let near = |c: &[[u8; 3]]| near_centre(c, r).collect::<Vec<_>>();
        let n = changed(&near(&alone), &near(&with));
        if n > 4 {
            bad.push(format!("{target} with {sel} selected: {n} px differ"));
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

// Live line-linger-1124: with the Line tool a hovered line end or circle centre stays lit (acquired) while the pointer
// leaves along its horizontal or vertical, and goes when it leaves another way. A free point too (live hms1215-line-h:
// kept 8 mm down and 22 mm level, gone at 6 mm diagonal; 1124's "never stays" didn't reproduce).
#[gpui::test]
fn sk_the_line_tool_keeps_an_acquired_point_lit_along_its_levels(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "acquired-point");
    m.edit_sketch(cx);
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.activate_tool(Tool::Line, w, cx))).unwrap();
    let disc = |a: &[[u8; 3]], b: &[[u8; 3]]| near_centre(a, 5.0).zip(near_centre(b, 5.0)).filter(|(x, y)| x.iter().zip(y.iter()).any(|(p, q)| (*p as i32 - *q as i32).abs() > 8)).count();
    let mut got = Vec::new();
    for (name, away, kept) in [("CC", [0., -15.], true), ("CC", [15., 0.], true), ("CC", [6., 6.], false), ("LE", [0., -8.], true), ("LE", [6., -6.], false), ("P", [0., -8.], true), ("P", [-12., 0.], true), ("P", [-6., -6.], false)] {
        // (Off every target's levels: P's vertical would keep it.)
        let empty = m.screen(cx, [47., -13., 0.]);
        m.pointer.move_to(cx, &m.view, empty);
        m.park(cx);
        assert!(cx.update(|cx| m.view.read(cx).sketch.as_ref().and_then(|ed| ed.acquired)).is_none(), "parked, {got:#?}");
        let t = sk_1124(name);
        let p = m.screen(cx, t);
        let rest = m.crop(cx, p);
        approach(cx, &m, p);
        let on = cx.update(|cx| m.view.read(cx).sketch.as_ref().and_then(|ed| ed.acquired)).is_some();
        for k in 1..=8 {
            let f = k as f64 / 8.0;
            let q = m.screen(cx, [t[0] + away[0] * f, t[1] + away[1] * f, 0.]);
            m.pointer.move_to(cx, &m.view, q);
        }
        m.pointer.frames(cx, &m.view);
        let held = cx.update(|cx| m.view.read(cx).sketch.as_ref().and_then(|ed| ed.acquired)).is_some();
        let hovers = cx.update(|cx| {
            let v = m.view.read(cx);
            format!("{:?} / {:?}", v.hover, v.sketch.as_ref().map(|ed| (ed.hover, ed.hover_region.clone())))
        });
        let lit = disc(&rest, &m.crop(cx, p));
        let ok = held == kept && (lit >= 20) == kept && on;
        got.push(format!("{name} {away:?}: acquired {on}, held {held}, {lit} px lit, hover {hovers}{}", if ok { "" } else { " ✗" }));
    }
    assert!(got.iter().all(|g| !g.ends_with('✗')), "{got:#?}");
}

/// Live hms1215-none-g / none-f dragged-over: with no tool, a point held in a drag over a curve lights the curve as
/// hovered (the circle's rim lit away from the pointer); held off it, nothing lights.
#[gpui::test]
fn sk_a_point_dragged_over_a_circle_lights_it(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "drag-over");
    m.edit_sketch(cx);
    let (from, c, rim) = (m.screen(cx, sk_1124("P")), m.screen(cx, sk_1124("CC")), m.screen(cx, sk_1124("CI")));
    let side = m.screen(cx, [106., 20., 0.]);
    let off = rim + (rim - c).normalize() * 30.0;
    // (The hover band's warm colour: the drag itself changes the region's fill round the rim.)
    let lit = |crop: &[[u8; 3]]| near_centre(crop, 5.0).filter(|p| p[0] > 180 && p[0] as i32 - p[2] as i32 > by_look(50, 100)).count();
    m.pointer.move_to(cx, &m.view, from);
    let rest = lit(&m.crop(cx, side));
    let mut vcx = gpui_kit::VisualTestContext::from_window(m.window, cx);
    vcx.simulate_mouse_down(m.pointer.window_point(cx, from), gpui_kit::MouseButton::Left, gpui_kit::Modifiers::default());
    draw(cx, m.window);
    let mut at = from;
    let mut got = Vec::new();
    for to in [off, rim] {
        for i in 1..=12 {
            let q = at + (to - at) * (i as f64 / 12.0);
            let mut vcx = gpui_kit::VisualTestContext::from_window(m.window, cx);
            vcx.simulate_mouse_move(m.pointer.window_point(cx, q), Some(gpui_kit::MouseButton::Left), gpui_kit::Modifiers::default());
            m.pointer.frames(cx, &m.view);
        }
        at = to;
        m.pointer.settle(cx, &m.view);
        got.push(lit(&m.crop(cx, side)));
    }
    let mut vcx = gpui_kit::VisualTestContext::from_window(m.window, cx);
    vcx.simulate_mouse_up(m.pointer.window_point(cx, at), gpui_kit::MouseButton::Left, gpui_kit::Modifiers::default());
    draw(cx, m.window);
    println!("warm rim px: at rest {rest}, the point held off it {}, on it {}", got[0], got[1]);
    assert!(rest <= 2 && got[0] <= 2 && got[1] >= 8, "warm rim px: at rest {rest}, the point held off it {}, held on it {} (live: lit on it)", got[0], got[1]);
}

// A vertex hovered with its edge selected: the 11 px hover disc, the selected band orange (#F8A818) over a quarter of
// it (28 px), from the centre towards the edge; ours drew the disc over every line.
#[gpui::test]
fn a_hovered_vertex_on_its_selected_edge_keeps_the_band_over_its_disc(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let in_disc = |c: &[[u8; 3]]| (34..=46usize).flat_map(|y| (34..=46usize).map(move |x| (x, y))).filter(|&(x, y)| (x as f64 - 40.0).hypot(y as f64 - 40.0) <= 5.5 && close(c[y * 80 + x], 0xf8a818, 14)).count();
    let (with, plain) = (in_disc(&cell(cx, VERTEX, State::HoveredWith(EDGE))), in_disc(&cell(cx, VERTEX, State::Hovered)));
    println!("band orange in the disc: edge selected {with}, plain hover {plain} (live 28, 0)");
    assert!((15..=45).contains(&with) && plain <= 3, "band orange in the hover disc: with its edge selected {with} (live 28), plain {plain}");
}

/// Live errors-1123: an Extrude of depth 0 draws its circle region pale red with a whole red (189, 48, 57) outline,
/// edited or created; no grey corner dot along the circle (a tessellated circle has no corners).
#[gpui::test]
fn a_depth_0_extrudes_circle_region_has_a_red_outline(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    for creating in [false, true] {
        let mut feats = vec![
            serde_json::json!({ "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] }),
            serde_json::json!({ "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } }),
            serde_json::json!({ "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "circle": [[70, 15], [78, 15]] }] }),
        ];
        if !creating {
            feats.push(serde_json::json!({ "type": "extrude", "name": "Extrude 2", "params": { "entities": ["Sketch 2 region 0"], "endBound": "BLIND", "depth": "0 mm", "operationType": "NEW" } }));
        }
        let m = matrix_studio_from(cx, if creating { "depth0-new" } else { "depth0-edit" }, serde_json::json!({ "units": "mm", "features": feats }));
        if creating {
            cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
            let c = m.screen(cx, [70., 15., 0.]);
            m.pointer.move_to(cx, &m.view, c);
            m.pointer.click(cx, &m.view, c);
            wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
            cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| {
                if let Some(e) = &v.edit {
                    e.dialog.update(cx, |d, cx| d.set_expr_text("depth", "0 mm", w, cx));
                }
            })).unwrap();
        } else {
            let id = cx.update(|cx| m.view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Extrude 2").map(|f| f.id)).expect("Extrude 2");
            cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
        }
        wait_until(cx, m.window, |cx| m.view.read(cx).edit.is_some() && !m.view.read(cx).ui_busy());
        m.park(cx);
        let (w, _, px) = m.frame(cx);
        let (a, b) = (m.screen(cx, [76., 15., 0.]), m.screen(cx, [80., 15., 0.]));
        let row: Vec<[u8; 3]> = (a.x as u32..=b.x as u32).map(|x| px[(a.y as u32 * w + x) as usize]).collect();
        let pale = px.iter().filter(|c| close(**c, 0xd3b4ba, 16)).count();
        assert!(pale > 100 && row.iter().any(|p| close(*p, 0xbd3039, 16)) && !row.iter().any(|p| p[0] == p[1] && p[1] == p[2] && p[0] < 0xc0), "creating {creating}: pale {pale}, across the outline {row:02x?}");
    }
}

// A construction circle is dashed like a construction line (live construction-dash-1124: 4 / 6 / 30 / 6 screen px, laid
// out from the curve's start), not solid where each of its short segments started the pattern again.
#[gpui::test]
fn sk_a_construction_circle_is_dashed(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "construction-circle");
    m.edit_sketch(cx);
    let rim = m.screen(cx, [106., 20., 0.]);
    m.pointer.move_to(cx, &m.view, rim);
    m.pointer.click(cx, &m.view, rim);
    cx.update_window(m.window, |_, w, cx| {
        m.view.update(cx, |v, cx| {
            v.toggle_construction(w, cx);
            if let Some(ed) = &mut v.sketch {
                ed.selection.clear();
            }
            v.refresh_scene(false, cx);
        })
    })
    .unwrap();
    // Off the circle through an empty spot of the sketch, so nothing stays hovered.
    let empty = m.screen(cx, [60., -20., 0.]);
    m.pointer.move_to(cx, &m.view, empty);
    m.park(cx);
    m.pointer.frames(cx, &m.view);
    let centre = m.screen(cx, SK_CENTRE);
    let c = m.crop(cx, centre);
    dump("cell-construction_circle", &c);
    let steps = 120;
    let bare: Vec<bool> = (0..steps)
        .map(|i| {
            let a = i as f64 / steps as f64 * std::f64::consts::TAU;
            let q = m.screen(cx, [100. + 6. * a.cos(), 20. + 6. * a.sin(), 0.]) - centre + DVec2::new(40.0, 40.0);
            // (The new look's wider line leaves less of a gap bare: without the corners.)
            (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (dx, dy))).filter(|(dx, dy)| !new() || dx * dy == 0).all(|(dx, dy)| {
                let (x, y) = (q.x.round() as i32 + dx, q.y.round() as i32 + dy);
                !(0..80).contains(&x) || !(0..80).contains(&y) || !sketch_blue(c[(y * 80 + x) as usize])
            })
        })
        .collect();
    // The gaps: runs of bare samples round the rim (2 per 46 px period, ~5.5 on its ~126 px).
    let gaps = (0..steps).filter(|i| bare[*i] && !bare[(i + steps - 1) % steps]).count();
    assert!((4..=7).contains(&gaps), "{gaps} gaps round the rim, {} of {steps} samples bare, r {:.0} px", bare.iter().filter(|b| **b).count(), (rim - centre).length());
}

/// Display modes study (live display-modes-1125 (1)): live's block (40×30×20, a Ø10 hole through, 3 mm fillets on the
/// vertical edges) seen Isometric at 0.290 mm/px; prints each state's pixels at live's sample points
/// (cargo test -p noshape-part-studio-ui --lib print_display_mode_pixels -- --ignored --nocapture).
#[gpui::test]
#[ignore = "T2: prints the display modes' pixels"]
fn print_display_mode_pixels(cx: &mut TestAppContext) {
    use crate::scene_builder::{DisplayMode as D, TangentEdges as T};
    let Some(_gpu) = gpu_pointer() else { return };
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Block", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "20 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "circle": [[20, 15], [25, 15]] }] },
        { "type": "extrude", "name": "Extrude 2", "params": { "entities": ["Sketch 2 region 0"], "endBound": "BLIND", "depth": "40 mm", "symmetric": true, "operationType": "REMOVE" } },
        { "type": "fillet", "name": "Fillet 1", "params": { "entities": ["edge through [0, 0, 10]", "edge through [40, 0, 10]", "edge through [40, 30, 10]", "edge through [0, 30, 10]"], "radius": "3 mm" } },
    ] });
    let m = matrix_studio_from(cx, "display-mode-pixels", start);
    let failed = cx.update(|cx| m.view.read(cx).display.features.iter().filter_map(|f| f.message.clone()).collect::<Vec<_>>());
    assert!(failed.is_empty(), "the block regenerates: {failed:?}");
    cx.update(|cx| {
        let vp = m.view.read(cx).viewport.clone();
        vp.update(cx, |vp, cx| {
            let forward = DVec3::new(-1., 1., -1.).normalize();
            let up = (DVec3::Z - forward * DVec3::Z.dot(forward)).normalize();
            vp.camera.rotation = noshape_render::Camera::look_rotation(forward, up);
            vp.camera.target = DVec3::new(0.02, 0.015, 0.01);
            vp.camera.distance = 0.290e-3 * vp.size().y / (2.0 * (vp.camera.fov_y * 0.5).tan());
            vp.request_frame(cx);
        });
    });
    let states = [
        ("s1 shaded+edges", D::ShadedWithEdges, false, T::Visible),
        ("s2 shaded", D::Shaded, false, T::Visible),
        ("s3 unshaded", D::HiddenLine, false, T::Visible),
        ("s4 translucent", D::Translucent, false, T::Visible),
        ("s5 s1+hidden", D::ShadedWithEdges, true, T::Visible),
        ("s6 s3+hidden", D::HiddenLine, true, T::Visible),
        ("s7 s1+phantom", D::ShadedWithEdges, false, T::Phantom),
        ("s8 s1+removed", D::ShadedWithEdges, false, T::Removed),
    ];
    let hex = |p: [u8; 3]| format!("{:02x}{:02x}{:02x}", p[0], p[1], p[2]);
    for (name, mode, hidden, tangent) in states {
        cx.update_window(m.window, |_, w, cx| {
            m.view.update(cx, |v, cx| {
                v.opts.hidden_edges_visible = hidden;
                v.opts.tangent_edges = tangent;
                v.set_display_mode(mode, w, cx);
            })
        })
        .unwrap();
        m.park(cx);
        let (w, h, px) = m.frame(cx);
        let at = |x: i64, y: i64| px[(y.clamp(0, h as i64 - 1) * w as i64 + x.clamp(0, w as i64 - 1)) as usize];
        let mut row = Vec::new();
        for (n, p) in [("a", [31., 23., 20.]), ("b", [20., 0., 10.]), ("c", [40., 15., 10.]), ("f", [37., 0., 10.]), ("e1", [20., 10., 0.]), ("e2", [0., 27., 10.]), ("rim", [20., 10., 20.])] {
            let q = m.screen(cx, p);
            let (x, y) = (q.x as i64, q.y as i64);
            let dark = (-3..=3).flat_map(|i| (-3..=3).map(move |j| (i, j))).map(|(i, j)| at(x + i, y + j)).min_by_key(|c| c.iter().map(|&v| v as u32).sum::<u32>()).unwrap_or_default();
            row.push(format!("{n}=#{}/{}", hex(at(x, y)), hex(dark)));
        }
        row.push(format!("g=#{}", hex(at(40, h as i64 / 2))));
        let q = m.screen(cx, [20., 0., 0.]);
        let col: Vec<String> = (-6..=6).map(|j| hex(at(q.x as i64, q.y as i64 + j))).collect();
        let q = m.screen(cx, [37., 0., 10.]);
        let tan: Vec<String> = (-4..=4).map(|i| hex(at(q.x as i64 + i, q.y as i64))).collect();
        println!("== {name}: {} | sil {} | tangent row {}", row.join(" "), col.join(","), tan.join(","));
        // Live edge-ink-1125's edges: 9 px across each, along the screen normal (nearest px), and its column.
        for (n, p, d) in [("a", [20., 0., 20.], [1., 0., 0.]), ("b", [20., 0., 0.], [1., 0., 0.]), ("p30", [40., 15., 20.], [0., 1., 0.]), ("c1", [0.88, 0.88, 10.], [0., 0., 1.]), ("c2", [39.12, 29.12, 10.], [0., 0., 1.]), ("d1", [37., 0., 10.], [0., 0., 1.]), ("d2", [40., 3., 10.], [0., 0., 1.])] {
            let q = m.screen(cx, p);
            let e = m.screen(cx, [p[0] + d[0], p[1] + d[1], p[2] + d[2]]) - q;
            let e = e / e.length();
            let nrm = glam::DVec2::new(-e.y, e.x);
            let perp: Vec<String> = (-4..=4).map(|i| { let s = q + nrm * i as f64; hex(at(s.x.round() as i64, s.y.round() as i64)) }).collect();
            let colm: Vec<String> = (-4..=4).map(|j| hex(at(q.x.round() as i64, q.y.round() as i64 + j))).collect();
            println!("ink {name} {n} ({:.1},{:.1}) {:.0}deg perp {} col {}", q.x, q.y, e.y.atan2(e.x).to_degrees(), perp.join(","), colm.join(","));
        }
    }
}

/// Live manip-ring-1125 (isometric at 0.3234 mm/px, three setups and two zooms): Move face's Rotate head is a stem
/// 24.5 px up from the radius line and a hollow head to 40 px, 17 px across, white in grey as the arrows; the radius
/// line runs 15.5 px past the stem; hovered, the line lights with the head.
#[gpui::test]
fn move_faces_ring_head_is_drawn_as_live(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "20 mm", "operationType": "NEW" } },
        { "type": "moveFace", "name": "Move face 1", "params": { "moveFaces": ["face through [15, 15, 20]"], "moveFaceType": "ROTATE", "axis": ["edge through [20, 0, 20]"], "angle": "0 deg" } }
    ] });
    let m = matrix_studio_from(cx, "hm-moveface-ring", start);
    cx.update(|cx| {
        let vp = m.view.read(cx).viewport.clone();
        vp.update(cx, |vp, cx| {
            let forward = DVec3::new(-1.0, 1.0, -1.0).normalize();
            vp.camera.rotation = noshape_render::Camera::look_rotation(forward, (DVec3::Z - forward * DVec3::Z.dot(forward)).normalize());
            vp.camera.distance = 0.3234e-3 * vp.size().y / (2.0 * (vp.camera.fov_y * 0.5).tan());
            vp.request_frame(cx);
        });
    });
    let id = cx.update(|cx| m.view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Move face 1").unwrap().id);
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
    m.park(cx);
    let (axis, foot) = {
        let foot = cx.update(|cx| m.view.read(cx).viewport.read(cx).manipulators[0].0) * 1e3;
        (m.exact(cx, [foot.x, 0.0, 20.0]), m.exact(cx, foot.to_array()))
    };
    let (w, h, px) = m.frame(cx);
    // The glyph's white core (the background, faces and edges around it are not white).
    let white = |p: DVec2| {
        (-1..=1).flat_map(|dx| (-1..=1).map(move |dy| (p.x.round() as i64 + dx, p.y.round() as i64 + dy))).any(|(x, y)| {
            (0..w as i64).contains(&x) && (0..h as i64).contains(&y) && px[(y * w as i64 + x) as usize].iter().all(|&c| c >= 0xf0)
        })
    };
    let reach = |from: DVec2, dir: DVec2| (1..80).take_while(|&k| white(from + dir * k as f64)).last().unwrap_or(0) as f64;
    let radial = (foot - axis).normalize();
    let past = reach(foot, radial);
    // (The head is hollow: its tip is the last white up the stem's line.)
    let tip = (1..60).rfind(|&k| white(foot - DVec2::Y * k as f64)).unwrap_or(0) as f64;
    let base = foot.y - 24.5;
    let across = reach(DVec2::new(foot.x, base), DVec2::X) + reach(DVec2::new(foot.x, base), -DVec2::X);
    assert!((past - 15.5).abs() <= 2.0, "the radius line {past} px past the stem (live 15.5)");
    assert!((tip - 40.0).abs() <= 2.0, "the head's tip {tip} px up from the line (live 40)");
    assert!((across - 17.0).abs() <= 2.5, "the head's base {across} px across (live 17)");
    // Hovered, the head and the radius line light blue together.
    let lit = |(w, _, px): (u32, u32, Vec<[u8; 3]>)| {
        [foot - DVec2::Y * 10.0, axis.lerp(foot, 0.5)].map(|p| {
            let c = px[(p.y.round() as i64 * w as i64 + p.x.round() as i64) as usize];
            i32::from(c[2]) - i32::from(c[0]) > 40
        })
    };
    assert_eq!(lit((w, h, px)), [false, false], "idle, the stem and the line white in grey");
    m.pointer.move_to(cx, &m.view, foot - DVec2::Y * 20.0);
    assert_eq!(lit(m.frame(cx)), [true, true], "hovered, the stem and the line light");
}

/// Live hover-combined-1125 (P0, a selection field's or a sketch's picks hovered): what a dialog's field holds or a
/// sketch has selected changes nothing when hovered (Fillet's picked face, Plane's picked vertex, a model vertex
/// selected in a sketch: 0 px); a model edge selected in a sketch changes a little (52 px against 415 unselected); a
/// part selected before Fillet opens is let go, its field empty.
#[gpui::test]
fn combined_hover_picked_or_selected_changes_nothing(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "combined-1125");
    let mut bad = Vec::new();
    let open = |cx: &mut TestAppContext, ty: &str| {
        cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_feature(ty, w, cx))).unwrap();
        wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
    };
    let close_dialog = |cx: &mut TestAppContext| {
        cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
        wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
    };
    for (ty, name, target) in [("fillet", "1-fillet-TF-picked", FACE), ("cPlane", "2-plane-V-picked", VERTEX)] {
        open(cx, ty);
        let p = m.screen(cx, target);
        approach(cx, &m, p);
        m.pointer.click(cx, &m.view, p);
        wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
        m.park(cx);
        let rest = m.crop(cx, p);
        approach(cx, &m, p);
        let n = changed(&rest, &m.crop(cx, p));
        if n > 4 {
            bad.push(format!("{name}: {n} px"));
        }
        close_dialog(cx);
    }
    // 4-partsel-fillet-TF: Part 1 selected, then Fillet.
    let part = cx.update(|cx| m.view.read(cx).display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).map(|b| Reference::Body(b.id.clone()))).expect("the block");
    m.view.update(cx, |v, _| v.selection = vec![part]);
    open(cx, "fillet");
    let (sel, field) = cx.update(|cx| {
        let v = m.view.read(cx);
        (v.selection.len(), v.edit.as_ref().map_or(0, |e| e.dialog.read(cx).feature.params.query("entities").len()))
    });
    if (sel, field) != (0, 0) {
        bad.push(format!("4-partsel-fillet: selection {sel}, field {field}"));
    }
    close_dialog(cx);
    // 5-sk: in a sketch, a model vertex / edge selected then hovered.
    m.edit_sketch(cx);
    for (name, target, most) in [("5-sk-V2-sel", [0., 0., 20.], 4), ("5-sk-E1-sel", EDGE, 120)] {
        let (plain, unselected) = rest_and_lit(cx, &m, None, target);
        let (sel, lit) = rest_and_lit(cx, &m, Some(target), target);
        let picked = cx.update(|cx| m.view.read(cx).sketch.as_ref().map(|ed| ed.model_selection.clone()).unwrap_or_default());
        let hovered = cx.update(|cx| m.view.read(cx).hover.clone());
        if picked.len() != 1 || hovered.as_ref() != picked.first() {
            bad.push(format!("{name}: selected {picked:?}, lit {hovered:?}"));
        }
        let n = changed(&sel, &lit);
        if n > most {
            bad.push(format!("{name}: {n} px (unselected {} px)", changed(&plain, &unselected)));
        }
    }
    assert!(bad.is_empty(), "picked or selected then hovered: {bad:?}");
}

/// Live hover-combined-1125 cells 7 (P0, hovering in a Shell's or a Fillet's preview): with Shell's top face removed, the
/// top front edge lights the front face (Shell takes faces), and the shelled wall's inner top edge the removed top face,
/// changing nothing; Fillet's tangent edge on top lights the top face, never an edge of the preview.
#[gpui::test]
fn combined_hover_in_shell_and_fillet_previews_takes_the_model_before_them(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "combined-1125-7");
    let mut bad = Vec::new();
    let hovered = |cx: &mut TestAppContext, at: [f64; 3]| {
        let p = m.screen(cx, at);
        approach(cx, &m, p);
        cx.update(|cx| m.view.read(cx).hover.clone())
    };
    let top = hovered(cx, FACE);
    assert!(matches!(top, Some(Reference::Face(_))), "the top face: {top:?}");
    m.park(cx);
    for ty in ["shell", "fillet"] {
        cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_feature(ty, w, cx))).unwrap();
        wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
        let pick = m.screen(cx, if ty == "shell" { FACE } else { EDGE });
        approach(cx, &m, pick);
        m.pointer.click(cx, &m.view, pick);
        wait_until(cx, m.window, |cx| m.view.read(cx).ui.preview_before.is_some() && !m.view.read(cx).ui_busy());
        m.park(cx);
        if ty == "shell" {
            let lit = hovered(cx, EDGE);
            if !matches!(lit, Some(Reference::Face(_))) || lit == top {
                bad.push(format!("7-shell-E1: {lit:?}"));
            }
            m.park(cx);
            let inner = [12., 2., 20.];
            let p = m.screen(cx, inner);
            let rest = m.crop(cx, p);
            let lit = hovered(cx, inner);
            let n = changed(&rest, &m.crop(cx, p));
            // (Live's hover is the removed face; ours lights nothing new on a face the field holds: the same pixels.)
            if (lit.is_some() && lit != top) || n > 4 {
                bad.push(format!("7-shell-EI: {lit:?}, {n} px"));
            }
        } else {
            let r = cx.update(|cx| m.view.read(cx).edit.as_ref().and_then(|e| e.dialog.read(cx).feature.params.expr("radius").and_then(|x| x.cached.map(|q| q.value)))).expect("the radius") * 1000.0;
            let lit = hovered(cx, [12., r, 20.]);
            if lit != top {
                bad.push(format!("7-fillet-FT (r {r} mm): {lit:?}"));
            }
        }
        m.park(cx);
        cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
        wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
    }
    assert!(bad.is_empty(), "hovered in a preview: {bad:?}");
}

/// Live hover-combined-1125 cells 3 and 5-sk-LN-facesel (P0): an Extrude's picked region hovered changes nothing; in a
/// sketch a line hovers alike with a model face selected (404 vs 409 px).
#[gpui::test]
fn combined_hover_in_extrude_previews_as_live(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let mut bad = Vec::new();
    // 3: the circle's region picked into a new Extrude, then hovered.
    let m = matrix_studio(cx, "combined-1125-3");
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
    let p = m.screen(cx, SK_CENTRE);
    approach(cx, &m, p);
    m.pointer.click(cx, &m.view, p);
    wait_until(cx, m.window, |cx| m.view.read(cx).ui.preview_before.is_some() && !m.view.read(cx).ui_busy());
    m.park(cx);
    let rest = m.crop(cx, p);
    approach(cx, &m, p);
    let n = changed(&rest, &m.crop(cx, p));
    if n > 4 {
        bad.push(format!("3-extrude-RG-picked: {n} px"));
    }
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
    // 5-sk-LN-facesel: Sketch 2's line, the top face selected or not.
    m.edit_sketch(cx);
    let (a, b) = rest_and_lit(cx, &m, None, SK_LINE);
    let plain = changed(&a, &b);
    let (a, b) = rest_and_lit(cx, &m, Some(FACE), SK_LINE);
    let with_face = changed(&a, &b);
    if plain < 50 || with_face.abs_diff(plain) * 5 > plain {
        bad.push(format!("5-sk-LN-facesel: {with_face} px against {plain} with nothing selected"));
    }
    // 6: a 10 mm square sketched on the top face extruded New 10 mm, then Remove 5 mm, each reopened.
    for op in ["NEW", "REMOVE"] {
        let start = serde_json::json!({ "units": "mm", "features": [
            { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
            { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "20 mm", "operationType": "NEW" } },
            { "type": "newSketch", "name": "Sq", "plane": "face through [5, 5, 20]", "shapes": [{ "corner_rectangle": [[15, 10], [25, 20]] }] },
            { "type": "extrude", "name": "Ex", "params": { "entities": ["Sq region 0"], "endBound": "BLIND", "depth": if op == "NEW" { "10 mm" } else { "5 mm" }, "operationType": op, "oppositeDirection": op == "REMOVE" } }
        ] });
        let m = matrix_studio_from(cx, &format!("combined-1125-6-{op}"), start);
        // (Live's view for this cell: from the matrix camera the pocket floor hides behind the top face's edge.)
        let fit = if op == "NEW" { [20., 15., 15.] } else { [20., 15., 10.] };
        cx.update(|cx| {
            let vp = m.view.read(cx).viewport.clone();
            vp.update(cx, |vp, cx| {
                vp.camera = live_iso_camera(vp.size().y, fit);
                vp.request_frame(cx);
            });
        });
        draw(cx, m.window);
        m.pointer.frames(cx, &m.view);
        let targets: Vec<(&str, [f64; 3])> = match op {
            "NEW" => vec![("TFn", [30., 18., 20.]), ("TFb", [18., 25., 20.]), ("PF", [20., 15., 30.])],
            _ => vec![("CF", [18., 17., 15.]), ("CW", [20., 20., 17.5])],
        };
        let lit = |cx: &mut TestAppContext, at: [f64; 3]| {
            m.park(cx);
            let (rest, lit) = rest_and_lit(cx, &m, None, at);
            (changed(&rest, &lit), cx.update(|cx| m.view.read(cx).hover.clone()))
        };
        let committed: Vec<(usize, Option<Reference>)> = targets.iter().map(|(_, at)| lit(cx, *at)).collect();
        let id = cx.update(|cx| m.view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Ex").unwrap().id);
        cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
        wait_until(cx, m.window, |cx| m.view.read(cx).ui.preview_before.is_some() && !m.view.read(cx).ui_busy());
        for ((name, at), (was, _)) in targets.iter().zip(&committed) {
            let (n, hover) = lit(cx, *at);
            let ok = match *name {
                "TFn" => *was > 50 && n.abs_diff(*was) * 4 <= *was,
                // Behind the see-through preview the face lights as without the body: live 249 px to TFn's 365.
                "TFb" => n * 100 * 4 >= committed[0].0 * 68 * 3 && n * 100 * 4 <= committed[0].0 * 68 * 5,
                // Only the depth arrow lights (live 308 px, 299 of them #648bbe), nothing preselected.
                "PF" => n * 4 >= 308 * 3 && n * 4 <= 308 * 5 && !matches!(hover, Some(Reference::Face(_) | Reference::Edge(_) | Reference::Vertex(_) | Reference::Body(_))),
                _ => n <= 4,
            };
            if !ok {
                bad.push(format!("6-{op}-{name}: {n} px (committed {was} px), hover {hover:?}"));
            }
        }
    }
    assert!(bad.is_empty(), "hovered in Extrude's dialog: {bad:?}");
}

/// Live hover-combined-1125 5-sk-V (P0): in a sketch, its point drawn on a model vertex takes the hover, not the vertex
/// (live JKI at 240 ms), and clicked it is the sketch point selected, unchanged when hovered again (5-sk-V-sel: 0 px).
#[gpui::test]
fn combined_hover_a_sketch_point_on_a_model_vertex_takes_the_hover(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "20 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "point": [[60, 25]] }, { "point": [[40, 0]] }] }
    ] });
    let m = matrix_studio_from(cx, "combined-1125-5v", start);
    m.edit_sketch(cx);
    let v = [40., 0., 0.];
    let (rest, lit) = rest_and_lit(cx, &m, None, v);
    let (point, model) = cx.update(|cx| {
        let view = m.view.read(cx);
        (view.sketch.as_ref().and_then(|ed| ed.hover), view.hover.clone())
    });
    assert!(point.is_some() && !matches!(model, Some(Reference::Vertex(_))), "the sketch point lit, not the vertex: {point:?} {model:?}");
    assert!(changed(&rest, &lit) > 20, "the point lights");
    let (sel, again) = rest_and_lit(cx, &m, Some(v), v);
    let selected = cx.update(|cx| m.view.read(cx).sketch.as_ref().map(|ed| (ed.selection.clone(), ed.model_selection.len())));
    assert!(selected.as_ref().is_some_and(|(s, n)| s.len() == 1 && *n == 0), "the sketch point selected: {selected:?}");
    assert!(changed(&sel, &again) <= 4, "selected then hovered: {} px", changed(&sel, &again));
}

/// Live ctx-menus-1117 sk-line (Sketch 2 edited, Sketch 1 under Extrude 1): a sketch line's menu has Hide other sketches
/// and Hide all sketches when the Part Studio has another sketch, shown or not (qa MENU-SK-HIDE-SKETCHES).
#[gpui::test]
fn sk_a_lines_menu_hides_other_sketches(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "sk-line-menu-hides");
    m.edit_sketch(cx);
    let p = m.screen(cx, SK_LINE);
    approach(cx, &m, p);
    m.pointer.right_click(cx, &m.view, p);
    let rows = cx.update(|cx| m.view.read(cx).context_menu.as_ref().map(|(_, menu, _)| menu.read(cx).labels()).unwrap_or_default());
    assert!(rows.iter().any(|r| r == "Hide other sketches") && rows.iter().any(|r| r == "Hide all sketches"), "{rows:?}");
}

// The Part Studio hover × state matrix's cells live's general rules decide (lead P0 11-28,
// docs/parity/part-studio-hover-matrix.md): a face lights only its boundary hovered, takes the amber selected; an edge
// a 5 px band; selected and hovered looks as selected; hovered with another entity selected looks as hovered.

/// The round kinds' start: live's matrix block, a cylinder r 10 at (70, 15) and a block closed by a fit spline through
/// (130, 0), (140, 8), (141, 22), (130, 30), all 20 mm high, the camera on the cylinder.
fn round_studio(cx: &mut TestAppContext) -> Matrix {
    round_studio_then(cx, None)
}

/// The round studio with `then` after its three parts (a feature to roll back with the parts still above the bar).
fn round_studio_then(cx: &mut TestAppContext, then: Option<serde_json::Value>) -> Matrix {
    let mut start = round_features();
    if let Some(f) = then {
        start["features"].as_array_mut().expect("features").push(f);
    }
    round_studio_of(cx, start, 3)
}

fn round_features() -> serde_json::Value {
    serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "20 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "circle": [[70, 15], [80, 15]] }] },
        { "type": "extrude", "name": "Extrude 2", "params": { "entities": ["Sketch 2 region 0"], "endBound": "BLIND", "depth": "20 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch 3", "plane": "Top", "shapes": [
            { "line": [[110, 0], [130, 0]] }, { "spline": [[130, 0], [140, 8], [141, 22], [130, 30]] }, { "line": [[130, 30], [110, 30]] }, { "line": [[110, 30], [110, 0]] }
        ] },
        { "type": "extrude", "name": "Extrude 3", "params": { "entities": ["Sketch 3 region 0"], "endBound": "BLIND", "depth": "20 mm", "operationType": "NEW" } }
    ] })
}

fn round_studio_of(cx: &mut TestAppContext, start: serde_json::Value, solids: usize) -> Matrix {
    let mut m = matrix_studio_from(cx, "hover-matrix-round", start);
    wait_until(cx, m.window, |cx| m.view.read(cx).display.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).count() == solids);
    // (The block stands at the view's left, where the new look's dialogs lie over it.)
    widen_past_the_cards(cx, m.window);
    m.pointer = Pointer::new(cx, m.window, &m.view);
    cx.update(|cx| {
        let vp = m.view.read(cx).viewport.clone();
        vp.update(cx, |vp, cx| {
            vp.camera = live_camera(vp.size().y);
            vp.camera.target = DVec3::new(0.075, 0.015, 0.01);
            vp.request_frame(cx);
        });
    });
    m.pointer.frames(cx, &m.view);
    m
}

/// A round kind's cell: the other selection is the block's right face.
fn round_cell(cx: &mut TestAppContext, target: [f64; 3], state: State) -> Vec<[u8; 3]> {
    let m = round_studio(cx);
    drive(cx, &m, target, state, [40., 15., 10.])
}

/// The cylinder facing the viewer, where its seam would run (the circle's start, 4 px inside the right silhouette here),
/// and 1 px inside that silhouette (at 30° the side runs along the view).
const CYL: [f64; 3] = [75., 6.3397, 10.];
const CYL_SEAM: [f64; 3] = [80., 15., 10.];
const CYL_SILHOUETTE: [f64; 3] = [79.8481, 16.7365, 10.];
/// The cylinder's top circle facing the viewer.
const ARC: [f64; 3] = [75., 6.3397, 20.];
/// The spline's fit point (140, 8), a quarter of the way from its midpoint: on its face and its top edge.
const SPLINE_FACE: [f64; 3] = [140., 8., 10.];
const SPLINE_EDGE: [f64; 3] = [140., 8., 20.];
const PLANE: [f64; 3] = [-45., -45., 0.];
const OUTLINE: [f64; 3] = [20., 0., 0.];

/// Live's steel-blue part shading (top #99c0d7, sides #687f8d / #4e6876): blue well over red.
fn steel(p: [u8; 3]) -> bool {
    i32::from(p[2]) >= i32::from(p[0]) + by_look(20, 0)
}

/// Smooth shading within `r` px: no line across it (the cylinder is Part 2, live's grey #a5a5a5 of the colour rotation).
fn plain_within(crop: &[[u8; 3]], r: f64) -> bool {
    let c = crop[40 * 80 + 40];
    near_centre(crop, r).all(|p| near_rgb(p, u32::from(c[0]) << 16 | u32::from(c[1]) << 8 | u32::from(c[2]), 10))
}

/// A silhouette at rest within `r` px: a pixel 24 darker than the shading at the target (live perf silhouettes: a 1 px
/// #343434 line over two pixels, #394a55 + #8a8a8a on the right side; ours #636363 + #7b7c7d on the grey Part 2).
/// The new look's is a soft grey: darker than the pixel on either side of it, as the shading alone never is.
fn silhouette_near(crop: &[[u8; 3]], r: f64) -> bool {
    if new() {
        let light = |i: usize| i32::from(*crop[i].iter().max().unwrap());
        let near = |i: &usize| DVec2::new((i % 80) as f64 - 40.0, (i / 80) as f64 - 40.0).length() <= r;
        return (0..crop.len()).filter(near).any(|i| light(i) <= light(i - 1).min(light(i + 1)) - 12);
    }
    let at = i32::from(*crop[40 * 80 + 40].iter().max().unwrap());
    near_centre(crop, r).any(|p| p.iter().all(|&v| i32::from(v) <= at - 24))
}

/// A selected face's amber, whatever its shading (#e4aa38 on top, #d9a235 on the right).
fn amber(p: [u8; 3]) -> bool {
    if new() {
        return p[0] >= 0xa0 && p[0] > p[1] && i32::from(p[0]) - i32::from(p[2]) >= 60;
    }
    p[0] >= 0xc0 && (0x80..=0xc8).contains(&p[1]) && p[2] <= 0x70
}

/// Dark line pixels within `r` px (an edge or silhouette at rest: #161b1e..#343434, antialiased).
fn line_near(crop: &[[u8; 3]], r: f64) -> usize {
    near_centre(crop, r).filter(|c| is_line(*c, 90)).count()
}

/// An edge's line at rest at the target: a dark one in Classic; the new look's, grey and soft, is darker than the faces on
/// both of its sides.
fn edge_line_near(crop: &[[u8; 3]]) -> bool {
    if !new() {
        return line_near(crop, 1.5) > 0;
    }
    let light = |c: &[u8; 3]| i32::from(*c.iter().max().unwrap());
    let beside = light(&crop[34 * 80 + 40]).min(light(&crop[46 * 80 + 40]));
    near_centre(crop, 1.5).any(|c| light(&c) <= beside - 40)
}

/// The share of the crop within `tol` of any of `rgbs`.
fn share(crop: &[[u8; 3]], rgbs: &[u32], tol: i32) -> f64 {
    crop.iter().filter(|p| rgbs.iter().any(|&c| close(**p, c, tol))).count() as f64 / crop.len() as f64
}

/// The share of two crops' pixels within 12 per channel of each other.
fn alike(a: &[[u8; 3]], b: &[[u8; 3]]) -> f64 {
    a.iter().zip(b).filter(|(p, q)| p.iter().zip(q.iter()).all(|(x, y)| (i32::from(*x) - i32::from(*y)).abs() <= 12)).count() as f64 / a.len() as f64
}

cells! {
    // At rest: the part's shading, its edges 1 px dark lines, no vertex drawn, no seam on a cylinder or iso line on a
    // spline face (live ps/*-none: face #99c0d7, edge centre #161b1e, vertex #3c4b55; behaviours "seam none").
    part_rest: FACE, State::Rest => |c| {
        assert!(near_centre(&c, 15.0).all(|p| close(p, 0x99c0d7, 24)), "{:?}", near_centre(&c, 2.0).collect::<Vec<_>>());
    }
    edge_line_rest: EDGE, State::Rest => |c| {
        assert!(edge_line_near(&c) && !shows(&c, 0xffc685, 6.0) && !shows(&c, 0xffa90a, 6.0));
    }
    vertex_rest: VERTEX, State::Rest => |c| {
        assert!(line_near(&c, 2.0) > 0 && !shows(&c, 0xf6c285, 6.0) && !shows(&c, 0xf6a612, 6.0));
    }
    face_curved_rest: CYL_SEAM, State::Rest => round |c| {
        assert!(plain_within(&c, 3.0), "{:?}", near_centre(&c, 3.0).collect::<Vec<_>>());
    }
    face_spline_rest: SPLINE_FACE, State::Rest => round |c| {
        assert!(near_centre(&c, 4.0).all(steel) && line_near(&c, 4.0) == 0, "{:?}", near_centre(&c, 2.0).collect::<Vec<_>>());
    }
    // A spline-swept face as a plane's: hovered its 2 px #ffc685 boundary only, selected the amber fill.
    face_spline_hovered: SPLINE_FACE, State::Hovered => round |c| {
        assert!(!shows(&c, 0xffc685, 15.0) && near_centre(&c, 15.0).all(steel) && c.iter().any(|&p| close(p, 0xffc685, 24)));
    }
    face_spline_selected: SPLINE_FACE, State::Selected => round |c| {
        assert!(near_centre(&c, 8.0).all(amber), "{:?}", near_centre(&c, 2.0).collect::<Vec<_>>());
    }
    // A circle's and a spline's edge as a line's: the 5 px band, #ffc685 hovered, #ffa90a selected, selected once
    // hovered too; another selection leaves the hover look.
    edge_arc_rest: ARC, State::Rest => round |c| {
        assert!(line_near(&c, 1.5) > 0 && !shows(&c, 0xffc685, 6.0) && !shows(&c, 0xffa90a, 6.0));
    }
    edge_arc_hovered: ARC, State::Hovered => round |c| {
        assert!(!lacks(&c, 0xffc685, 3.0) && !shows(&c, 0xffa90a, 3.0));
    }
    edge_arc_selected: ARC, State::Selected => round |c| {
        assert!(shows(&c, 0xffa90a, 3.0) && lacks(&c, 0xffc685, 3.0));
    }
    edge_arc_selected_hovered: ARC, State::SelectedHovered => round |c| {
        assert!(shows(&c, 0xffa90a, 3.0) && lacks(&c, 0xffc685, 3.0));
    }
    edge_arc_hovered_other_selected: ARC, State::HoveredOtherSelected => round |c| {
        assert!(shows(&c, 0xffc685, 3.0) && !shows(&c, 0xffa90a, 3.0));
    }
    edge_spline_rest: SPLINE_EDGE, State::Rest => round |c| {
        assert!(edge_line_near(&c) && !shows(&c, 0xffc685, 6.0) && !shows(&c, 0xffa90a, 6.0));
    }
    edge_spline_hovered: SPLINE_EDGE, State::Hovered => round |c| {
        assert!(!lacks(&c, 0xffc685, 3.0) && !shows(&c, 0xffa90a, 3.0));
    }
    edge_spline_selected: SPLINE_EDGE, State::Selected => round |c| {
        assert!(shows(&c, 0xffa90a, 3.0) && lacks(&c, 0xffc685, 3.0));
    }
    edge_spline_selected_hovered: SPLINE_EDGE, State::SelectedHovered => round |c| {
        assert!(shows(&c, 0xffa90a, 3.0) && lacks(&c, 0xffc685, 3.0));
    }
    edge_spline_hovered_other_selected: SPLINE_EDGE, State::HoveredOtherSelected => round |c| {
        assert!(shows(&c, 0xffc685, 3.0) && !shows(&c, 0xffa90a, 3.0));
    }
    // A cylinder's silhouette: a 1 px dark line at rest (behaviours "perf silhouettes"); its face hovered or selected
    // lights it as the face's boundary.
    silhouette_rest: CYL_SILHOUETTE, State::Rest => round |c| {
        assert!(silhouette_near(&c, 4.0) && !shows(&c, 0xffc685, 6.0), "{:?}", near_centre(&c, 4.0).collect::<Vec<_>>());
    }
    silhouette_hovered: CYL_SILHOUETTE, State::Hovered => round |c| {
        assert!(shows(&c, 0xffc685, 4.0) && !shows(&c, 0xffa90a, 4.0), "{:?}", near_centre(&c, 4.0).collect::<Vec<_>>());
    }
    silhouette_selected: CYL_SILHOUETTE, State::Selected => round |c| {
        assert!(shows(&c, 0xffa90a, 4.0) && lacks(&c, 0xffc685, 4.0), "{:?}", near_centre(&c, 4.0).collect::<Vec<_>>());
    }
    silhouette_selected_hovered: CYL_SILHOUETTE, State::SelectedHovered => round |c| {
        assert!(shows(&c, 0xffa90a, 4.0) && lacks(&c, 0xffc685, 4.0), "{:?}", near_centre(&c, 4.0).collect::<Vec<_>>());
    }
    // The Top plane's interior (live ps/plane-*): #edf2f6 / #f5f8fa at rest and hovered (no change in the crop),
    // #fdd385..#facf7d selected, also hovered (no 2 px #ffc685 boundary: that fill is within 24 of it, so within 6).
    plane_rest: PLANE, State::Rest => |c| {
        assert!(share(&c, &[0xedf2f6, 0xf5f8fa], 8) >= 0.85, "{:?}", near_centre(&c, 1.0).collect::<Vec<_>>());
    }
    plane_hovered: PLANE, State::Hovered => |c| {
        assert!(share(&c, &[0xedf2f6, 0xf5f8fa], 8) >= 0.85 && count(&c, 0xffc685) < 10, "{:?}", near_centre(&c, 1.0).collect::<Vec<_>>());
    }
    plane_hovered_other_selected: PLANE, State::HoveredOtherSelected => |c| {
        assert!(share(&c, &[0xedf2f6, 0xf5f8fa], 8) >= 0.85 && count(&c, 0xffc685) < 10);
    }
    plane_selected_hovered: PLANE, State::SelectedHovered => |c| {
        assert!(share(&c, &[0xfdd385, 0xfacf7d], 12) >= 0.6 && share(&c, &[0xffc685], 6) < 0.002, "{:?}", near_centre(&c, 1.0).collect::<Vec<_>>());
    }
}

/// `a` and `b` of a round kind draw alike (live: selected + hovered = selected, another selected + hovered = hovered).
macro_rules! round_alike {
    ($($name:ident: $target:expr, $state:expr, $like:expr;)*) => {$(
        #[gpui::test]
        fn $name(cx: &mut TestAppContext) {
            let Some(_gpu) = gpu_pointer() else { return };
            let (a, b) = (round_cell(cx, $target, $state), round_cell(cx, $target, $like));
            dump(concat!("cell-", stringify!($name)), &a);
            dump(concat!("cell-", stringify!($name), "-like"), &b);
            let same = alike(&a, &b);
            assert!(same >= 0.97, "{same} of the crop alike");
        }
    )*};
}

round_alike! {
    face_curved_selected_hovered: CYL, State::SelectedHovered, State::Selected;
    face_curved_hovered_other_selected: CYL, State::HoveredOtherSelected, State::Hovered;
    face_spline_selected_hovered: SPLINE_FACE, State::SelectedHovered, State::Selected;
    face_spline_hovered_other_selected: SPLINE_FACE, State::HoveredOtherSelected, State::Hovered;
    silhouette_hovered_other_selected: CYL_SILHOUETTE, State::HoveredOtherSelected, State::Hovered;
}

// The origin and Mate connector 1 at rest (live b3/ps-origin-hover_b, ps-mc-hover_b): nothing lit.
#[gpui::test]
fn b3_origin_rest(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (_m, c) = b3_cell(cx, false, ORIGIN, State::Rest);
    dump("cell-b3_origin_rest", &c);
    assert!(line_near(&c, 3.0) > 0 && count(&c, 0xffc685) == 0 && count(&c, 0xffa90a) == 0);
}

#[gpui::test]
fn b3_connector_rest(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (_m, c) = b3_cell(cx, false, CONNECTOR, State::Rest);
    dump("cell-b3_connector_rest", &c);
    let lit: Vec<usize> = [0xf4df99, 0xccc173, 0xe1ec87, 0xf1fe81, 0xffc685].iter().map(|&rgb| count(&c, rgb)).collect();
    assert!(lit.iter().all(|&n| n < 5) && by_look(navy_class(&c), dark(&c, 30.0)) > 0, "lit {lit:?}, navy {}", navy_class(&c));
}

/// Mirror's Entities field (parts): a face hovered lights its part's outline in #ffc685, not the face's boundary nor
/// a fill (live part hover: the silhouette only, no tint).
#[gpui::test]
fn part_field_hovered(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "hover-matrix-part-field");
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_feature("mirror", w, cx))).unwrap();
    draw(cx, m.window);
    m.park(cx);
    let (p, outline, inner) = (m.exact(cx, FACE), m.screen(cx, OUTLINE), m.screen(cx, EDGE));
    approach(cx, &m, p);
    let (o, i, f) = (m.crop(cx, outline), m.crop(cx, inner), m.crop(cx, p));
    dump("cell-part_field_hovered", &o);
    assert!(shows(&o, 0xffc685, 3.0), "the outline lit");
    assert!(!shows(&i, 0xffc685, 3.0) && near_centre(&f, 15.0).all(|p| close(p, 0x99c0d7, 24)), "the face's boundary and fill as they were");
}

/// Extrude's region field (live b5/b5-extrude-region): the circle's region hovered at its centre lights its ~2 px
/// boundary #ffc685; its centre dot (#999a9b) and fill stay as they were.
#[gpui::test]
fn region_field_hovered(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "hover-matrix-region-field");
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    draw(cx, m.window);
    m.park(cx);
    let p = m.exact(cx, SK_CENTRE);
    approach(cx, &m, p);
    let c = m.crop(cx, p);
    dump("cell-region_field_hovered", &c);
    assert!(count(&c, 0xffc685) >= 120 && shows(&c, 0x999a9b, 1.5) && !shows(&c, 0xffa90a, 20.0), "{} #ffc685, centre {:?}", count(&c, 0xffc685), near_centre(&c, 1.5).collect::<Vec<_>>());
}

/// A round kind's cell with `feature`'s dialog open, its first field active.
fn round_field_cell(cx: &mut TestAppContext, feature: &str, target: [f64; 3], state: State) -> Vec<[u8; 3]> {
    round_field_cell_lit(cx, feature, target, state).0
}

/// [`round_field_cell`] and what is lit after: (hover, selection, the dialog's picks).
fn round_field_cell_lit(cx: &mut TestAppContext, feature: &str, target: [f64; 3], state: State) -> (Vec<[u8; 3]>, String) {
    let m = round_studio(cx);
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_feature(feature, w, cx))).unwrap();
    draw(cx, m.window);
    m.pointer.frames(cx, &m.view);
    m.park(cx);
    let c = drive(cx, &m, target, state, [40., 15., 10.]);
    let lit = cx.update(|cx| {
        let v = m.view.read(cx);
        format!("hover {:?}, selection {:?}, picks {:?}", v.hover, v.selection, v.edit.as_ref().map(|e| format!("{:?}", e.dialog.read(cx).feature.params)))
    });
    (c, lit)
}

/// How alike a field's hover is to the plain one. A field's lit line is drawn once more over the preview, which hardens
/// its soft sides: in the new look, whose line is wider, those don't count, but every pixel lit without the field must be.
fn hovered_alike(field: &[[u8; 3]], plain: &[[u8; 3]]) -> f64 {
    if !new() {
        return alike(field, plain);
    }
    let at = |i: usize| DVec2::new((i % 80) as f64, (i / 80) as f64);
    let is_lit = |c: [u8; 3]| close(c, 0xffc685, 12);
    let lit: Vec<usize> = (0..plain.len()).filter(|i| is_lit(plain[*i])).collect();
    if lit.iter().any(|i| !is_lit(field[*i])) {
        return 0.0;
    }
    let same = |i: &usize| near_rgb(field[*i], u32::from_be_bytes([0, plain[*i][0], plain[*i][1], plain[*i][2]]), 12);
    (0..plain.len()).filter(|i| same(i) || lit.iter().any(|j| at(*i).distance(at(*j)) <= 4.0)).count() as f64 / plain.len() as f64
}

// In a dialog's field the looks are the plain ones (live hover-matrix-1128 §2, Fillet's Entities and Plane's field):
// hovered as without a dialog.
macro_rules! field_hovered {
    ($($name:ident: $feature:expr, $target:expr;)*) => {$(
        #[gpui::test]
        fn $name(cx: &mut TestAppContext) {
            let Some(_gpu) = gpu_pointer() else { return };
            let (a, b) = (round_field_cell(cx, $feature, $target, State::Hovered), round_cell(cx, $target, State::Hovered));
            dump(concat!("cell-", stringify!($name)), &a);
            dump(concat!("cell-", stringify!($name), "-like"), &b);
            let same = hovered_alike(&a, &b);
            assert!(same >= 0.97, "{same} of the crop alike");
        }
    )*};
}

field_hovered! {
    field_face_curved_hovered: "fillet", CYL;
    field_face_spline_hovered: "fillet", SPLINE_FACE;
    field_edge_arc_hovered: "fillet", ARC;
    field_edge_spline_hovered: "fillet", SPLINE_EDGE;
    field_vertex_hovered: "cPlane", VERTEX;
    field_silhouette_hovered: "fillet", CYL_SILHOUETTE;
}

// Picked = selected (live hover-matrix-1128 §2: cylinder 295 -> 295 px, B-spline face 337 -> 315, off-mid spline edge
// band 148 -> #ffa90a 118, vertex disc 31 -> 28): the selected amber where the selection's is, no more of the hover
// colour round the target than the selected look has (Fillet's preview reshapes the crop's other pixels). An
// erroring Plane keeps its picked vertex amber (live plane-vertex).
macro_rules! field_picked {
    ($($name:ident: $feature:expr, $target:expr;)*) => {$(
        #[gpui::test]
        fn $name(cx: &mut TestAppContext) {
            let Some(_gpu) = gpu_pointer() else { return };
            let ((a, what), b) = (round_field_cell_lit(cx, $feature, $target, State::Selected), round_cell(cx, $target, State::Selected));
            dump(concat!("cell-", stringify!($name)), &a);
            dump(concat!("cell-", stringify!($name), "-like"), &b);
            let lit = |c: &[[u8; 3]]| count(c, 0xffa90a);
            // (Not the white edge of Fillet's antialiased arrow over the amber: on the line from #ffa90a to white, which
            // #ffc685 is 40 off in blue.)
            let over_amber = |p: [u8; 3]| !new() && (p[2] as f64 - (10.0 + 245.0 * (p[1] as f64 - 169.0) / 86.0)).abs() <= 12.0;
            let warm = |c: &[[u8; 3]]| near_centre(c, 10.0).filter(|p| close(*p, 0xffc685, 24) && !over_amber(*p)).count();
            assert!(lit(&a) as f64 >= 0.6 * lit(&b) as f64 && lit(&b) > 0 && warm(&a) <= warm(&b) + 5, "picked #ffa90a {}, selected {}, #ffc685-ish within 10 px (the selected fill's tint too) picked {} selected {}; centre picked {:?} selected {:?}; {what}", lit(&a), lit(&b), warm(&a), warm(&b), near_centre(&a, 2.0).collect::<Vec<_>>(), near_centre(&b, 2.0).collect::<Vec<_>>());
        }
    )*};
}

field_picked! {
    field_face_curved_picked: "fillet", CYL;
    field_face_spline_picked: "fillet", SPLINE_FACE;
    field_edge_arc_picked: "fillet", ARC;
    field_edge_spline_picked: "fillet", SPLINE_EDGE;
    field_silhouette_picked: "fillet", CYL_SILHOUETTE;
    field_face_planar_picked: "fillet", FACE;
    field_vertex_picked: "cPlane", VERTEX;
}

// Plane's field (live hover-matrix-1128 §2): the origin hovered as without a dialog; Mate connector 1 lit in its own
// yellows (#e3cb83 / #e0ea84 hovered, #eacd6c / #e1ec86 picked), never the #ffc685 / #ffa90a of other entities.
#[gpui::test]
fn field_origin_hovered(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (m, c) = b3_cell_in(cx, Some("cPlane"), ORIGIN, State::Hovered);
    dump("cell-field_origin_hovered", &c);
    let (x, z) = (screen_dir(cx, &m, ORIGIN, [5., 0., 0.]), screen_dir(cx, &m, ORIGIN, [0., 0., 5.]));
    assert!(runs_along(&c, x, 0xffc685) && !runs_along(&c, z, 0xffc685));
}

#[gpui::test]
fn field_connector_hovered(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (_m, c) = b3_cell_in(cx, Some("cPlane"), CONNECTOR, State::Hovered);
    dump("cell-field_connector_hovered", &c);
    assert!(shows(&c, 0xf4df99, 16.0) && shows(&c, 0xe1ec87, 30.0) && crisp_navy(&c) == 0, "{} crisp navy px", crisp_navy(&c));
}

#[gpui::test]
fn field_connector_picked(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (m, c) = b3_cell_in(cx, Some("cPlane"), CONNECTOR, State::Selected);
    dump("cell-field_connector_picked", &c);
    let picks = cx.update(|cx| m.view.read(cx).edit.as_ref().map(|e| format!("{:?}", e.dialog.read(cx).feature.params)));
    let n = |rgb: u32| near_centre(&c, 20.0).filter(|p| close(*p, rgb, 12)).count();
    assert!(n(0xe1ec86) >= 20 && n(0xffc685) == 0 && n(0xffa90a) == 0, "#e1ec86 {}, #ffc685 {}, #ffa90a {}, picks {picks:?}", n(0xe1ec86), n(0xffc685), n(0xffa90a));
}

/// A round kind's cell with the rollback bar after Extrude 2 (Extrude 3 rolled back).
fn round_rolled_cell(cx: &mut TestAppContext, target: [f64; 3], state: State) -> Vec<[u8; 3]> {
    let m = round_studio(cx);
    cx.update(|cx| m.view.update(cx, |v, cx| v.set_rollback(Some(4), cx)));
    wait_until(cx, m.window, |cx| m.view.read(cx).display.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).count() == 2);
    m.pointer.frames(cx, &m.view);
    drive(cx, &m, target, state, [40., 15., 10.])
}

/// What [`round_rolled_cell`] looks like: the end of the list, and in the new look, where a part throws a shadow on the
/// ground, a list that ends at the bar.
fn round_like_rolled_cell(cx: &mut TestAppContext, target: [f64; 3], state: State) -> Vec<[u8; 3]> {
    if !new() {
        return round_cell(cx, target, state);
    }
    let mut start = round_features();
    start["features"].as_array_mut().expect("features").truncate(4);
    let m = round_studio_of(cx, start, 2);
    drive(cx, &m, target, state, [40., 15., 10.])
}

/// A round kind's cell with a sketch after Extrude 3 rolled back (the spline part above the bar).
fn round_rolled_spline_cell(cx: &mut TestAppContext, target: [f64; 3], state: State) -> Vec<[u8; 3]> {
    let sketch = serde_json::json!({ "type": "newSketch", "name": "Sketch 4", "plane": "Top", "shapes": [{ "circle": [[-40, -40], [-35, -40]] }] });
    let m = round_studio_then(cx, Some(sketch));
    cx.update(|cx| m.view.update(cx, |v, cx| v.set_rollback(Some(6), cx)));
    m.pointer.frames(cx, &m.view);
    drive(cx, &m, target, state, [40., 15., 10.])
}

// Rolled back (live hover-matrix-1128 §4, the bar above Fillet 2): the parts above the bar drawn as usual, not dimmed,
// and their hover and selected looks as at the end of the list.
macro_rules! rolled_alike {
    ($($name:ident: $target:expr, $state:expr;)*) => {$(
        #[gpui::test]
        fn $name(cx: &mut TestAppContext) {
            let Some(_gpu) = gpu_pointer() else { return };
            let (a, b) = (round_rolled_cell(cx, $target, $state), round_like_rolled_cell(cx, $target, $state));
            dump(concat!("cell-", stringify!($name)), &a);
            dump(concat!("cell-", stringify!($name), "-like"), &b);
            let same = alike(&a, &b);
            assert!(same >= 0.97, "{same} of the crop alike");
        }
    )*};
}

rolled_alike! {
    rolled_face_planar_rest: FACE, State::Rest;
    rolled_face_planar_hovered: FACE, State::Hovered;
    rolled_face_planar_selected: FACE, State::Selected;
    rolled_face_curved_hovered: CYL, State::Hovered;
    rolled_face_curved_selected: CYL, State::Selected;
    rolled_edge_line_hovered: EDGE, State::Hovered;
    rolled_edge_arc_hovered: ARC, State::Hovered;
    rolled_edge_arc_selected: ARC, State::Selected;
    rolled_vertex_hovered: VERTEX, State::Hovered;
    // Live hover-matrix-1129 §2: the silhouette's band (71 px), its midpoint ring selected (103 px), the ring hovered.
    rolled_silhouette_hovered: CYL_SILHOUETTE, State::Hovered;
    rolled_silhouette_selected: CYL_SILHOUETTE, State::Selected;
    rolled_silhouette_selected_hovered: CYL_SILHOUETTE, State::SelectedHovered;
}

// Rolled back with the origin, the Top plane, Mate connector 1 and Sketch 2 above the bar (live hover-matrix-1129 §2): each
// hovered and selected as at the end of the list, but for the region, which doesn't preselect (0 px) and is still
// selected by a click.
macro_rules! b3_rolled_alike {
    ($($name:ident: $target:expr, $state:expr;)*) => {$(
        #[gpui::test]
        fn $name(cx: &mut TestAppContext) {
            let Some(_gpu) = gpu_pointer() else { return };
            let (a, b) = (b3_cell_with(cx, None, true, $target, $state).1, b3_cell(cx, false, $target, $state).1);
            dump(concat!("cell-", stringify!($name)), &a);
            dump(concat!("cell-", stringify!($name), "-like"), &b);
            let same = alike(&a, &b);
            assert!(same >= 0.97, "{same} of the crop alike");
        }
    )*};
}

b3_rolled_alike! {
    rolled_origin_hovered: ORIGIN, State::Hovered;
    rolled_origin_selected: ORIGIN, State::Selected;
    rolled_origin_selected_hovered: ORIGIN, State::SelectedHovered;
    rolled_connector_hovered: CONNECTOR, State::Hovered;
    rolled_connector_selected: CONNECTOR, State::Selected;
    rolled_plane_hovered: PLANE, State::Hovered;
    rolled_plane_selected: PLANE, State::Selected;
}

/// The matrix start with Sketch 3, a circle r 12 at (-30, -20) on Top, then Sketch 4 (a small circle); rolled back,
/// the bar between them. A spot in Sketch 3's region, 6 mm off its centre, in `state`.
fn rolled_region_cell(cx: &mut TestAppContext, rolled: bool, state: State) -> (Matrix, Vec<[u8; 3]>) {
    let mut start = matrix_start(true);
    let features = start["features"].as_array_mut().expect("features");
    features.push(serde_json::json!({ "type": "newSketch", "name": "Sketch 3", "plane": "Top", "shapes": [{ "circle": [[-30, -20], [-18, -20]] }] }));
    features.push(serde_json::json!({ "type": "newSketch", "name": "Sketch 4", "plane": "Top", "shapes": [{ "circle": [[-60, 40], [-55, 40]] }] }));
    let m = matrix_studio_from(cx, "hover-matrix-rolled-region", start);
    wait_until(cx, m.window, |cx| !m.view.read(cx).display.connectors.is_empty());
    if rolled {
        cx.update(|cx| m.view.update(cx, |v, cx| v.set_rollback(Some(5), cx)));
        m.pointer.frames(cx, &m.view);
    }
    m.park(cx);
    let p = m.exact(cx, [-24., -20., 0.]);
    if state != State::Rest {
        approach(cx, &m, p);
    }
    if state == State::Selected {
        m.pointer.click(cx, &m.view, p);
        m.park(cx);
    }
    let crop = m.crop(cx, p);
    (m, crop)
}

// Rolled back, a region (live: Sketch 1's, from Bottom) doesn't preselect (0 px), and a click still selects it as at
// the end of the list.
#[gpui::test]
fn rolled_region_hovered_lights_nothing_and_its_click_selects(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (m, end_hovered) = rolled_region_cell(cx, false, State::Hovered);
    let end_kind = cx.update(|cx| m.view.read(cx).ui.hover_pick.as_ref().map(|t| t.kind));
    assert_eq!(end_kind, Some(noshape_scene::builder::PickKind::SketchRegion), "the spot is the region's at the end of the list");
    let rest = rolled_region_cell(cx, true, State::Rest).1;
    let (m, a) = rolled_region_cell(cx, true, State::Hovered);
    let hover = cx.update(|cx| format!("{:?}", m.view.read(cx).hover));
    dump("cell-rolled_region_hovered", &a);
    assert!(count(&end_hovered, 0xffc685) > 5, "lit at the end of the list");
    assert!(count(&a, 0xffc685) <= 5 && alike(&a, &rest) >= 0.99, "{} #ffc685, {} alike the rest; hover {hover}", count(&a, 0xffc685), alike(&a, &rest));
    let (sel, end_sel) = (rolled_region_cell(cx, true, State::Selected).1, rolled_region_cell(cx, false, State::Selected).1);
    assert!(alike(&sel, &end_sel) >= 0.97 && count(&sel, 0xffa90a) > 5, "selected: {} of the crop alike, {} #ffa90a", alike(&sel, &end_sel), count(&sel, 0xffa90a));
}

// The Top plane in Plane's Entities field (live hover-matrix-1129 §3): hovered as without a dialog (its outline only);
// picked it fills #f0e3c6, paler than selected outside a dialog (#f9d183).
#[gpui::test]
fn field_plane_hovered(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (a, b) = (b3_cell_in(cx, Some("cPlane"), PLANE, State::Hovered).1, b3_cell(cx, false, PLANE, State::Hovered).1);
    dump("cell-field_plane_hovered", &a);
    assert!(alike(&a, &b) >= 0.97, "{} of the crop alike", alike(&a, &b));
}

#[gpui::test]
fn field_plane_picked(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (_m, c) = b3_cell_in(cx, Some("cPlane"), PLANE, State::Selected);
    let rest = b3_cell_in(cx, Some("cPlane"), PLANE, State::Rest).1;
    dump("cell-field_plane_picked", &c);
    let (pale, selected) = (share(&c, &[0xf0e3c6], 8), share(&c, &[0xf9d183, 0xfdd385, 0xfacf7d], 8));
    assert!(pale >= 0.6 && selected < 0.05, "#f0e3c6 {pale}, selected fill {selected}, centre {:?}, at rest {:?}", near_centre(&c, 1.0).next(), near_centre(&rest, 1.0).next());
}

// The spline part above the bar (live hover-matrix-1128 §4: rolled back nothing dims): as at the end of the list.
#[gpui::test]
fn rolled_spline_face_and_edge(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let mut got = Vec::new();
    for (name, target, state) in [("face hovered", SPLINE_FACE, State::Hovered), ("face selected", SPLINE_FACE, State::Selected), ("edge hovered", SPLINE_EDGE, State::Hovered), ("edge selected", SPLINE_EDGE, State::Selected)] {
        let (a, b) = (round_rolled_spline_cell(cx, target, state), round_cell(cx, target, state));
        got.push((name, alike(&a, &b)));
    }
    assert!(got.iter().all(|(_, same)| *same >= 0.97), "crop alike: {got:?}");
}

/// The three parts made transparent (Make transparent…), `select` its Select transparent geometry box, then `target`
/// hovered.
fn transparent_cell(cx: &mut TestAppContext, select: bool, target: [f64; 3]) -> (Vec<[u8; 3]>, String) {
    let m = round_studio(cx);
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| {
        v.selection = v.display.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).map(|b| Reference::Body(b.id.clone())).collect();
        v.isolate(crate::part_studio::behaviors::IsolateMode::Transparent, w, cx);
        if let Some(iso) = v.ui.isolate.as_mut() {
            iso.select_transparent = select;
        }
        v.refresh_scene(false, cx);
    })).unwrap();
    m.pointer.frames(cx, &m.view);
    m.park(cx);
    let c = drive(cx, &m, target, State::Hovered, [40., 15., 10.]);
    let hover = cx.update(|cx| format!("{:?}", m.view.read(cx).hover));
    (c, hover)
}

// Make transparent… (live hover-matrix-1128 §3): with Select transparent geometry unticked hover passes through the
// part (0 px change on its top, edge, vertex); ticked, its entities light as on an opaque part (top boundary 400 px).
// 1129 §1 the same for a spline edge (ticked 161 px #ffc685, unticked the plane behind) and a silhouette (80 / 0 px).
#[gpui::test]
fn transparent_hover_passes_through(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    for target in [FACE, EDGE, VERTEX, CYL, ARC, SPLINE_FACE, SPLINE_EDGE, CYL_SILHOUETTE] {
        let (c, hover) = transparent_cell(cx, false, target);
        dump("cell-transparent_hovered", &c);
        assert!(count(&c, 0xffc685) <= 5, "{target:?}: {} #ffc685, hover {hover}", count(&c, 0xffc685));
    }
}

#[gpui::test]
fn transparent_selectable_hover_lights(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    for target in [FACE, EDGE, VERTEX, CYL, ARC, SPLINE_FACE, SPLINE_EDGE, CYL_SILHOUETTE] {
        let (a, b) = (transparent_cell(cx, true, target).0, round_cell(cx, target, State::Hovered));
        dump("cell-transparent_selectable_hovered", &a);
        let lit = |c: &[[u8; 3]]| count(c, 0xffc685);
        assert!(lit(&b) > 0 && lit(&a) as f64 >= 0.6 * lit(&b) as f64, "{target:?}: transparent {} #ffc685, opaque {}", lit(&a), lit(&b));
    }
}

/// A selected part hovered changes nothing (live part-sel-hover-1128: 0 px on its top face, its tint kept).
#[gpui::test]
fn part_selected_hovered(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = round_studio(cx);
    cx.update(|cx| m.view.update(cx, |v, cx| {
        let block = v.display.bodies.iter().find(|b| b.name == "Part 1").expect("the block").id.clone();
        v.selection = vec![Reference::Body(block)];
        v.refresh_scene(false, cx);
    }));
    m.pointer.frames(cx, &m.view);
    m.park(cx);
    let p = m.screen(cx, FACE);
    let selected = m.crop(cx, p);
    let at = m.exact(cx, FACE);
    approach(cx, &m, at);
    let hovered = m.crop(cx, p);
    dump("cell-part_selected_hovered", &hovered);
    dump("cell-part_selected_hovered-like", &selected);
    let same = alike(&hovered, &selected);
    assert!(same >= 0.99 && count(&hovered, 0xffc685) <= count(&selected, 0xffc685) + 3, "{same} of the crop alike");
}

// Live batch 12 (the sketch-hover-* takes; REQUESTS "skasm 11-28 09:2x" answer, colours by script): the matrix's L cells.
// A curve's band as the line's: hovered #ffc685 with the curve's colour through its middle, selected #ffa90a, selected
// and hovered as selected, two selected (one hovered) both selected; on a face the same.

/// The block, then Sketch 2 on Top (or on the block's top face) with what `build` adds through the ops, opened for editing.
fn b12_studio(cx: &mut TestAppContext, name: &str, on_face: bool, build: impl FnOnce(&mut dyn FnMut(&str, serde_json::Value) -> serde_json::Value)) -> Matrix {
    RENDERING.set(true);
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "20 mm", "operationType": "NEW" } }
    ] });
    let (window, view) = part_studio_with(cx, name, |path| {
        let mut ctx = noshape_ops::Ctx::new();
        noshape_ops::ui_parity::build_start(&mut ctx, path, &start).unwrap();
        let mut call = |tool: &str, args: serde_json::Value| {
            let op = noshape_ops::registry::by_tool_name(tool).unwrap();
            noshape_ops::registry::run(&mut ctx, op, &args).unwrap_or_else(|e| panic!("{tool}: {}", e.to_json())).value
        };
        let plane = if on_face { serde_json::json!({ "query": { "kind": "faces", "normal": [0, 0, 1] } }) } else { serde_json::json!("plane:top") };
        call("sketch_create", serde_json::json!({ "plane": plane, "name": "Sketch 2" }));
        build(&mut call);
        crate::session::Session::open(path).unwrap()
    });
    let m = matrix_window(cx, window, view);
    m.edit_sketch(cx);
    m.park(cx);
    m
}

/// Sketch 2's shapes drawn (`sketch_draw`'s `shapes`), the ids made.
fn b12_draw(call: &mut dyn FnMut(&str, serde_json::Value) -> serde_json::Value, shapes: serde_json::Value) -> Vec<serde_json::Value> {
    let r = call("sketch_draw", serde_json::json!({ "sketch": "Sketch 2", "shapes": shapes }));
    r["created"].as_array().into_iter().flatten().filter(|e| e["type"] != "point").map(|e| e["id"].clone()).collect()
}

/// The pixel within 12 px of `approx` nearest it whose colour is within 40 of `rgb` (a thin stroke's ink), as drawn now.
fn seek(cx: &mut TestAppContext, m: &Matrix, approx: DVec2, rgb: u32) -> DVec2 {
    seek_by(cx, m, approx, |p| close(p, rgb, 40))
}

/// The pixel nearest `approx` (within 12 px) that `pick` takes.
fn seek_by(cx: &mut TestAppContext, m: &Matrix, approx: DVec2, pick: impl Fn([u8; 3]) -> bool) -> DVec2 {
    let crop = m.crop(cx, approx);
    let off = |i: usize| DVec2::new((i % 80) as f64 - 40.0, (i / 80) as f64 - 40.0);
    (0..crop.len())
        .filter(|&i| pick(crop[i]) && off(i).length() <= 12.0)
        .map(off)
        .min_by(|a, b| a.length().total_cmp(&b.length()))
        .map(|d| approx + d)
        .unwrap_or_else(|| panic!("nothing picked within 12 px of {approx}"))
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum B12 {
    Rest,
    Hovered,
    Selected,
    SelectedHovered,
    /// The other one clicked, then this one, then this one hovered.
    Multi,
}

/// `p` brought into `state` (`q` the other entity) and the crops at `p` and `q`.
fn b12_drive(cx: &mut TestAppContext, m: &Matrix, p: DVec2, q: DVec2, state: B12) -> (Vec<[u8; 3]>, Vec<[u8; 3]>) {
    let click = |cx: &mut TestAppContext, at: DVec2| {
        m.pointer.move_to(cx, &m.view, at);
        m.pointer.click(cx, &m.view, at);
        m.park(cx);
    };
    match state {
        B12::Rest => m.park(cx),
        B12::Hovered => approach(cx, m, p),
        B12::Selected => click(cx, p),
        B12::SelectedHovered => {
            click(cx, p);
            approach(cx, m, p);
        }
        B12::Multi => {
            click(cx, q);
            click(cx, p);
            approach(cx, m, p);
        }
    }
    (m.crop(cx, p), m.crop(cx, q))
}

/// A band cell: at rest the curve's `plain` colour; hovered the `hover` band round its core; selected (hovered too, or
/// with the other) the `sel` band round its core and no hover core.
fn band_cell(state: B12, (p, q): &(Vec<[u8; 3]>, Vec<[u8; 3]>), plain: u32, hover: (u32, u32), sel: (u32, u32)) {
    let near = |c: &[[u8; 3]]| near_centre(c, 2.0).collect::<Vec<_>>();
    match state {
        B12::Rest => assert!(shows(p, plain, 1.5) && !shows(p, hover.0, 6.0) && !shows(p, sel.0, 6.0), "rest: {:02x?}", near(p)),
        B12::Hovered => assert!(shows(p, hover.0, 3.0) && !lacks(p, hover.1, 1.5) && !shows(p, sel.1, 1.5), "hovered: {:02x?}", near(p)),
        B12::Selected | B12::SelectedHovered => assert!(shows(p, sel.0, 3.0) && shows(p, sel.1, 1.5) && lacks(p, hover.1, 1.5), "{state:?}: {:02x?}", near(p)),
        B12::Multi => assert!(shows(p, sel.0, 3.0) && shows(p, sel.1, 1.5) && lacks(p, hover.1, 1.5) && shows(q, sel.0, 3.0), "both: {:02x?} / {:02x?}", near(p), near(q)),
    }
}

const BAND: ((u32, u32), (u32, u32)) = ((0xffc685, 0xc79b95), (0xffa90a, 0xc78435));

/// Live sketch-hover-spline-states: two splines through (0,0),(10,8),(20,8),(30,0), the second 12 mm up (here 60 mm right).
fn b12_splines(cx: &mut TestAppContext, name: &str, on_face: bool) -> (Matrix, DVec2, DVec2) {
    let (x, y, z) = if on_face { (5., 4., 20.) } else { (60., 5., 0.) };
    let m = b12_studio(cx, name, on_face, |call| {
        let s = |dy: f64| serde_json::json!({ "tool": "spline", "points": [[x, y + dy, z], [x + 10., y + dy + 8., z], [x + 20., y + dy + 8., z], [x + 30., y + dy, z]] });
        b12_draw(call, serde_json::json!([s(0.), s(12.)]));
    });
    let a = m.screen(cx, [x + 15., y + 8.6, z]);
    let b = m.screen(cx, [x + 15., y + 20.6, z]);
    let (a, b) = (seek(cx, &m, a, 0x0000d0), seek(cx, &m, b, 0x0000d0));
    (m, a, b)
}

macro_rules! b12_cells {
    ($($name:ident: $make:ident, $face:expr, $state:expr => |$c:ident| $check:block)*) => {$(
        #[gpui::test]
        fn $name(cx: &mut TestAppContext) {
            let Some(_gpu) = gpu_pointer() else { return };
            let (m, p, q) = $make(cx, stringify!($name), $face);
            let $c = b12_drive(cx, &m, p, q, $state);
            dump(concat!("cell-", stringify!($name), "-p"), &$c.0);
            $check
        }
    )*};
}

/// Live hms1215 none-handle (spline selected): the spline's band draws over its handle tips (the tip mostly orange, bits
/// of its ring beside it), not the tip's white middle over the band.
#[gpui::test]
fn a_selected_splines_band_covers_its_handle_tips(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (m, p, q) = b12_splines(cx, "spline-tip-band", false);
    b12_drive(cx, &m, p, q, B12::Selected);
    let start = m.screen(cx, [60., 5., 0.]);
    let c = m.crop(cx, start);
    let white = near_centre(&c, 25.0).filter(|x| x.iter().all(|&v| v >= 0xfc)).count();
    let orange = near_centre(&c, 25.0).filter(|x| close(*x, 0xffa90a, 24)).count();
    println!("spline start, selected: {white} white px, {orange} band px");
    assert!(orange >= 20 && white <= 4, "{white} white px (the tip's middle over the band), {orange} band px");
}

/// Live sketch-hover-text-states: "HH" in two boxes 8 mm high.
fn b12_texts(cx: &mut TestAppContext, name: &str, on_face: bool) -> (Matrix, DVec2, DVec2) {
    let (x, y, z) = if on_face { (5., 4., 20.) } else { (60., 2., 0.) };
    let m = b12_studio(cx, name, on_face, |call| {
        for dy in [0., 13.] {
            // A sketch on the block's top face keeps the Top plane's x and y.
            call("sketch_text", serde_json::json!({ "sketch": "Sketch 2", "text": "HH", "corner": [x, y + dy], "height": "8 mm" }));
        }
    });
    // The first H's crossbar (its left stroke lies by the text's box line).
    let a = m.screen(cx, [x + 2.6, y + 3.9, z]);
    let b = m.screen(cx, [x + 2.6, y + 16.9, z]);
    let (a, b) = (seek(cx, &m, a, 0x0000d0), seek(cx, &m, b, 0x0000d0));
    (m, a, b)
}

/// Live sketch-hover-text-states: the strokes are thin, the band is the stroke (#fcc484 hovered, #fca808 selected).
fn text_cell(state: B12, (p, q): &(Vec<[u8; 3]>, Vec<[u8; 3]>)) {
    let near = |c: &[[u8; 3]]| near_centre(c, 2.0).collect::<Vec<_>>();
    match state {
        B12::Rest => assert!(shows(p, 0x0404d1, 1.5) && !shows(p, 0xfcc484, 6.0), "rest: {:02x?}", near(p)),
        B12::Hovered => assert!(shows(p, 0xfcc484, 2.0) && !shows(p, 0xfca808, 2.0), "hovered: {:02x?}", near(p)),
        B12::Selected | B12::SelectedHovered => assert!(shows(p, 0xfca808, 2.0), "{state:?}: {:02x?}", near(p)),
        B12::Multi => assert!(shows(p, 0xfca808, 2.0) && shows(q, 0xfca808, 2.0), "both: {:02x?} / {:02x?}", near(p), near(q)),
    }
}

/// Live sketch-hover-construction-states: construction lines 10 mm apart.
fn b12_construction(cx: &mut TestAppContext, name: &str, on_face: bool) -> (Matrix, DVec2, DVec2) {
    let (x, y, z) = if on_face { (5., 8., 20.) } else { (60., 5., 0.) };
    let m = b12_studio(cx, name, on_face, |call| {
        let l = |dy: f64| serde_json::json!({ "tool": "line", "points": [[x, y + dy, z], [x + 30., y + dy, z]], "construction": true });
        b12_draw(call, serde_json::json!([l(0.), l(10.)]));
    });
    let a = m.screen(cx, [x + 10., y, z]);
    let b = m.screen(cx, [x + 10., y + 10., z]);
    // Construction lines are drawn translucent: any blue dash pixel.
    let blue = |p: [u8; 3]| p[2] as i32 > p[0] as i32 + 80;
    let (a, b) = (seek_by(cx, &m, a, blue), seek_by(cx, &m, b, blue));
    (m, a, b)
}

/// Live sketch-hover-used-states: the block's front and right top edges Used in a sketch on its top face.
fn b12_used(cx: &mut TestAppContext, name: &str, over: bool) -> (Matrix, DVec2, DVec2) {
    let m = b12_studio(cx, name, true, |call| {
        let edge = |call: &mut dyn FnMut(&str, serde_json::Value) -> serde_json::Value, at: [f64; 3]| call("query_entities", serde_json::json!({ "kind": "edges", "near": at, "limit": 1 }))["edges"][0]["id"].clone();
        let (front, right) = (edge(call, [20., 0., 20.]), edge(call, [40., 15., 20.]));
        let r = call("sketch_use", serde_json::json!({ "sketch": "Sketch 2", "references": [front, right] }));
        if over {
            let line = r["created"].as_array().into_iter().flatten().find(|e| e["type"] == "line").map(|e| e["id"].clone()).expect("a used line");
            call("sketch_dimension", serde_json::json!({ "sketch": "Sketch 2", "entities": [line], "value": "30 mm" }));
        }
    });
    let (a, b) = (m.screen(cx, [20., 0., 20.]), m.screen(cx, [40., 15., 20.]));
    (m, a, b)
}

fn b12_used_over(cx: &mut TestAppContext, name: &str, _: bool) -> (Matrix, DVec2, DVec2) {
    b12_used(cx, name, true)
}

/// Live sketch-hover-face: a line, an arc, a point and a circle on the block's top face.
fn b12_face(cx: &mut TestAppContext, name: &str, _: bool) -> (Matrix, DVec2, DVec2) {
    // Each target 8 mm or more from any point: nearer, the point's dot takes the hover (an arc's end, a circle's centre).
    let m = b12_studio(cx, name, true, |call| {
        let (a0, a1) = ([13. + 9. * 0.5f64.cos(), 16. + 9. * 0.5f64.sin(), 20.], [13. + 9. * 2.8f64.cos(), 16. + 9. * 2.8f64.sin(), 20.]);
        b12_draw(call, serde_json::json!([
            { "tool": "line", "points": [[5, 4, 20], [35, 4, 20]] },
            { "tool": "center_point_arc", "points": [[13, 16, 20], a0, a1] },
            { "tool": "point", "points": [[4, 27, 20]] },
            { "tool": "circle", "points": [[30, 18, 20], [38, 18, 20]] }
        ]));
    });
    (m, DVec2::ZERO, DVec2::ZERO)
}

const FACE_LINE: [f64; 3] = [12., 4., 20.];
const FACE_ARC: [f64; 3] = [13. + 9. * -0.0792, 16. + 9. * 0.9969, 20.];
const FACE_POINT: [f64; 3] = [4., 27., 20.];
const FACE_CIRCLE: [f64; 3] = [30., 26., 20.];
const FACE_CIRCLE_CENTRE: [f64; 3] = [30., 18., 20.];

/// A face cell: `at` hovered, then selected, banded as on the Top plane; the face round it unchanged by the hover.
fn face_cell(cx: &mut TestAppContext, at: [f64; 3], point: bool) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (m, _, _) = b12_face(cx, "b12-face", true);
    let p = m.screen(cx, at);
    let rest = m.crop(cx, p);
    approach(cx, &m, p);
    let hovered = m.crop(cx, p);
    let (hb, hc) = if point { (0xffc685, through(0xffd8ac, 0xffc685)) } else { BAND.0 };
    assert!(shows(&hovered, hb, 5.5) && shows(&hovered, hc, 1.5), "hovered: {:02x?}", near_centre(&hovered, 2.0).collect::<Vec<_>>());
    // 12 to 20 px off the target, the face as it was (away from the curve itself, which runs on through the ring).
    let off = |i: usize| DVec2::new((i % 80) as f64 - 40.0, (i / 80) as f64 - 40.0).length();
    let blue = |i: usize| rest[i][2] as i32 > rest[i][0] as i32 + 60;
    let by_curve = |i: usize| {
        let (x, y) = ((i % 80) as i32, (i / 80) as i32);
        (-4..=4).any(|dy| (-4..=4).any(|dx| (0..80).contains(&(x + dx)) && (0..80).contains(&(y + dy)) && blue(((y + dy) * 80 + x + dx) as usize)))
    };
    let changed = (0..rest.len()).filter(|&i| (12.0..=20.0).contains(&off(i)) && !by_curve(i) && rest[i].iter().zip(hovered[i]).any(|(a, b)| a.abs_diff(b) > 12)).count();
    assert!(changed <= 40, "{changed} px of the face changed under the hover");
    m.pointer.click(cx, &m.view, p);
    m.park(cx);
    let selected = m.crop(cx, p);
    let (sb, sc) = if point { (0xffab14, 0xffc558) } else { BAND.1 };
    assert!(shows(&selected, sb, 5.5) && shows(&selected, sc, 1.5), "selected: {:02x?}", near_centre(&selected, 2.0).collect::<Vec<_>>());
}

#[gpui::test]
fn sk_line_on_a_face(cx: &mut TestAppContext) {
    face_cell(cx, FACE_LINE, false);
}

#[gpui::test]
fn sk_arc_on_a_face(cx: &mut TestAppContext) {
    face_cell(cx, FACE_ARC, false);
}

#[gpui::test]
fn sk_point_on_a_face(cx: &mut TestAppContext) {
    face_cell(cx, FACE_POINT, true);
}

#[gpui::test]
fn sk_circle_on_a_face(cx: &mut TestAppContext) {
    face_cell(cx, FACE_CIRCLE, false);
}

/// Live sketch-hover-face: the circle's region lights its centre as on the plane (#e9b68e hovered, #e99d21 selected).
#[gpui::test]
fn sk_region_on_a_face(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (m, _, _) = b12_face(cx, "b12-face-region", true);
    let p = m.screen(cx, FACE_CIRCLE_CENTRE);
    approach(cx, &m, p);
    let hovered = m.crop(cx, p);
    assert!(shows(&hovered, 0xe9b68e, 1.5) && !shows(&hovered, 0xffa90a, 6.0), "hovered: {:02x?}", near_centre(&hovered, 2.0).collect::<Vec<_>>());
    m.pointer.click(cx, &m.view, p);
    m.park(cx);
    let selected = m.crop(cx, p);
    assert!(shows(&selected, 0xe99d21, 1.5), "selected: {:02x?}", near_centre(&selected, 2.0).collect::<Vec<_>>());
}

/// Live sketch-hover-over-d: a line made over-defined (two lengths) turns red #cf0909; a construction line stays black.
/// Live sketch-hover-defined / over-a: a Fixed circle's outline black, over-defined red, its region's fill alike.
fn b12_over(cx: &mut TestAppContext, name: &str, construction: bool, fixed: bool, over: bool) -> (Matrix, DVec2) {
    let m = b12_studio(cx, name, false, |call| {
        if construction {
            let l = b12_draw(call, serde_json::json!([{ "tool": "line", "points": [[60, 5], [90, 5]], "construction": true }]));
            for v in ["30 mm", "20 mm"] {
                call("sketch_dimension", serde_json::json!({ "sketch": "Sketch 2", "entities": [l[0].clone()], "value": v }));
            }
            return;
        }
        let c = b12_draw(call, serde_json::json!([{ "tool": "circle", "points": [[75, 15], [81, 15]] }]));
        if fixed {
            call("sketch_constrain", serde_json::json!({ "sketch": "Sketch 2", "constraint": "fix", "entities": [c[0].clone()] }));
        }
        if over {
            call("sketch_dimension", serde_json::json!({ "sketch": "Sketch 2", "entities": [c[0].clone()], "kind": "diameter", "value": "20 mm" }));
        }
    });
    let at = if construction { [70., 5., 0.] } else { [81., 15., 0.] };
    let p = m.screen(cx, at);
    (m, p)
}

#[gpui::test]
fn sk_construction_over_defined(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (m, p) = b12_over(cx, "b12-construction-over", true, false, true);
    let c = m.crop(cx, p);
    assert!(near_centre(&c, 12.0).any(|c| is_line(c, 90)) && !shows(&c, 0xcd0000, 12.0), "{:02x?}", near_centre(&c, 2.0).collect::<Vec<_>>());
}

/// Live sketch-hover-over-c: a Fixed text dimensioned 80 to the Origin is over-defined, its strokes red #cc0c0c.
#[gpui::test]
fn sk_text_over_defined(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = b12_studio(cx, "b12-text-over", false, |call| {
        let r = call("sketch_text", serde_json::json!({ "sketch": "Sketch 2", "text": "HH", "corner": [60, 2], "height": "8 mm" }));
        let made = r["created"].as_array().cloned().unwrap_or_default();
        let id = |point: bool| made.iter().filter(|e| (e["type"] == "point") == point).map(|e| e["id"].clone()).collect::<Vec<_>>();
        call("sketch_constrain", serde_json::json!({ "sketch": "Sketch 2", "constraint": "fix", "entities": id(false) }));
        call("sketch_dimension", serde_json::json!({ "sketch": "Sketch 2", "entities": [id(true)[0].clone(), "origin"], "value": "80 mm" }));
    });
    let near = m.screen(cx, [62.6, 5.9, 0.]);
    let p = seek_by(cx, &m, near, |c| c[0] > 0xa0 && c[1] < 0x50 && c[2] < 0x50);
    let c = m.crop(cx, p);
    assert!(shows(&c, 0xcc0c0c, 1.5) && !shows(&c, 0x0404d1, 4.0), "{:02x?}", near_centre(&c, 2.0).collect::<Vec<_>>());
}

#[gpui::test]
fn sk_region_defined(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (m, p) = b12_over(cx, "b12-region-under", false, false, false);
    let centre = m.screen(cx, [75., 15., 0.]);
    let (under, under_fill) = (m.crop(cx, p), m.crop(cx, centre));
    let (m, p) = b12_over(cx, "b12-region-full", false, true, false);
    let (full, full_fill) = (m.crop(cx, p), m.crop(cx, centre));
    assert!(shows(&under, 0x0000d0, 1.5) && dark(&full, 1.5) > 0, "outlines {:02x?} / {:02x?}", near_centre(&under, 1.5).collect::<Vec<_>>(), near_centre(&full, 1.5).collect::<Vec<_>>());
    assert!((ring_of(&under_fill, 0xe0e0e8, 6.0, 10.0) - ring_of(&full_fill, 0xe0e0e8, 6.0, 10.0)).abs() < 0.1, "the fill alike");
}

#[gpui::test]
fn sk_region_over_defined(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (m, p) = b12_over(cx, "b12-region-over", false, true, true);
    let c = m.crop(cx, p);
    assert!(shows(&c, 0xcb0809, 1.5), "{:02x?}", near_centre(&c, 1.5).collect::<Vec<_>>());
}

/// Live sketch-hover-used-states: a used curve plain black (#101112); hovered a #ffd8ac band round a #d1a36e core,
/// selected #ffc559 round #d18c0b; given a conflicting dimension still black.
const USED: ((u32, u32), (u32, u32)) = ((0xffd8ad, 0xd1a36e), (0xffc559, 0xd18c0b));

b12_cells! {
    sk_spline_none: b12_splines, false, B12::Rest => |c| { band_cell(B12::Rest, &c, 0x0404d1, BAND.0, BAND.1); }
    sk_spline_hovered: b12_splines, false, B12::Hovered => |c| { band_cell(B12::Hovered, &c, 0x0404d1, BAND.0, BAND.1); }
    sk_spline_selected: b12_splines, false, B12::Selected => |c| { band_cell(B12::Selected, &c, 0x0404d1, BAND.0, BAND.1); }
    sk_spline_selected_hovered: b12_splines, false, B12::SelectedHovered => |c| { band_cell(B12::SelectedHovered, &c, 0x0404d1, BAND.0, BAND.1); }
    sk_spline_multi: b12_splines, false, B12::Multi => |c| { band_cell(B12::Multi, &c, 0x0404d1, BAND.0, BAND.1); }
    sk_spline_on_a_face: b12_splines, true, B12::Hovered => |c| { band_cell(B12::Hovered, &c, 0x0404d1, BAND.0, BAND.1); }
    sk_text_none: b12_texts, false, B12::Rest => |c| { text_cell(B12::Rest, &c); }
    sk_text_hovered: b12_texts, false, B12::Hovered => |c| { text_cell(B12::Hovered, &c); }
    sk_text_selected: b12_texts, false, B12::Selected => |c| { text_cell(B12::Selected, &c); }
    sk_text_selected_hovered: b12_texts, false, B12::SelectedHovered => |c| { text_cell(B12::SelectedHovered, &c); }
    sk_text_multi: b12_texts, false, B12::Multi => |c| { text_cell(B12::Multi, &c); }
    sk_text_on_a_face: b12_texts, true, B12::Hovered => |c| { text_cell(B12::Hovered, &c); }
    sk_construction_selected_hovered: b12_construction, false, B12::SelectedHovered => |c| { band_cell(B12::SelectedHovered, &c, 0x0000d0, BAND.0, BAND.1); }
    sk_construction_multi: b12_construction, false, B12::Multi => |c| { band_cell(B12::Multi, &c, 0x0000d0, BAND.0, BAND.1); }
    sk_construction_on_a_face: b12_construction, true, B12::Hovered => |c| { band_cell(B12::Hovered, &c, 0x0000d0, BAND.0, BAND.1); }
    sk_used_hovered: b12_used, false, B12::Hovered => |c| { band_cell(B12::Hovered, &c, 0x101112, USED.0, USED.1); }
    sk_used_selected: b12_used, false, B12::Selected => |c| { band_cell(B12::Selected, &c, 0x101112, USED.0, USED.1); }
    sk_used_selected_hovered: b12_used, false, B12::SelectedHovered => |c| { band_cell(B12::SelectedHovered, &c, 0x101112, USED.0, USED.1); }
    sk_used_multi: b12_used, false, B12::Multi => |c| { band_cell(B12::Multi, &c, 0x101112, USED.0, USED.1); }
    sk_used_over_defined: b12_used_over, false, B12::Rest => |c| { band_cell(B12::Rest, &c, 0x101112, USED.0, USED.1); assert!(!shows(&c.0, 0xcd0000, 3.0)); }
}

// Live part-sel-hover-1128 (c): with Part 2 selected, Part 1's Parts row hovered lights Part 1 in the viewport (~1300 px
// of #ffc685 round it) while its faces keep their fill and Part 2 keeps its selected tint.
#[gpui::test]
fn part_row_hovered_other_selected(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = round_studio(cx);
    let part = |cx: &mut TestAppContext, name: &str| cx.update(|cx| m.view.read(cx).display.bodies.iter().find(|b| b.name == name).map(|b| Reference::Body(b.id.clone())).expect(name));
    let (block, cylinder) = (part(cx, "Part 1"), part(cx, "Part 2"));
    m.view.update(cx, |v, cx| {
        v.selection = vec![cylinder];
        v.refresh_scene(false, cx);
    });
    m.park(cx);
    let (top, face) = (m.screen(cx, [75., 15., 20.]), m.screen(cx, FACE));
    let (tinted, fill) = (m.crop(cx, top), m.crop(cx, face));
    let before = m.frame(cx).2;
    m.view.update(cx, |v, cx| {
        v.hover = Some(block);
        v.refresh_scene(false, cx);
    });
    let after = m.frame(cx).2;
    let lit = count(&after, 0xffc685) - count(&before, 0xffc685).min(count(&after, 0xffc685));
    let (tint, face_fill) = (alike(&m.crop(cx, top), &tinted), alike(&near_centre(&m.crop(cx, face), 10.).collect::<Vec<_>>(), &near_centre(&fill, 10.).collect::<Vec<_>>()));
    assert!(lit >= 300 && tint >= 0.99 && face_fill >= 0.99, "lit {lit} px, Part 2's tint {tint} alike, Part 1's fill {face_fill} alike");
}

/// The measure-matrix start round Sketch 10 at live's fit scale (hover-tool-state-1203: the line's x 25 and x 30 are
/// 12 px apart), iso.
fn sketch10_matrix(cx: &mut TestAppContext, name: &str) -> Matrix {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let m = matrix_studio_from(cx, name, starts["measure-matrix"].clone());
    cx.update(|cx| m.view.read(cx).viewport.clone()).update(cx, |vp, cx| {
        let h = vp.size().y;
        vp.camera = live_iso_camera(h, [60., -65., 0.]);
        vp.camera.distance = 0.42e-3 * h / (2.0 * (vp.camera.fov_y * 0.5).tan());
        vp.request_frame(cx);
    });
    m.pointer.frames(cx, &m.view);
    m
}

/// Pixels changed by more than 24 in a channel (live's `chg`).
fn chg(a: &[[u8; 3]], b: &[[u8; 3]]) -> usize {
    a.iter().zip(b).filter(|(x, y)| x.iter().zip(y.iter()).any(|(p, q)| (*p as i32 - *q as i32).abs() > 24)).count()
}

/// The crop at `at` with the pointer parked, then after it comes on.
fn parked_and_on(cx: &mut TestAppContext, m: &Matrix, at: DVec2) -> (Vec<[u8; 3]>, Vec<[u8; 3]>) {
    m.park(cx);
    let rest = m.crop(cx, at);
    approach(cx, m, at);
    (rest, m.crop(cx, at))
}

/// Live hover-tool-state-1203 §1 (hts-sweep): with Sweep path active, hovering Sketch 10's line lights it in hover
/// colour (75 px #ffc685); picked, it draws in select colour and hovering it changes nothing (chg 0).
#[gpui::test]
fn sweep_paths_picked_line_shows_no_hover_as_live(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = sketch10_matrix(cx, "hts-sweep");
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_feature("sweep", w, cx))).unwrap();
    draw(cx, m.window);
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
    let dialog = cx.update(|cx| m.view.read(cx).edit.as_ref().expect("the Sweep dialog").dialog.clone());
    let field = gpui_kit::VisualTestContext::from_window(m.window, cx).debug_bounds("q-path").expect("Sweep path");
    gpui_kit::VisualTestContext::from_window(m.window, cx).simulate_click(field.center(), gpui_kit::Modifiers::default());
    draw(cx, m.window);
    let p = m.exact(cx, [25., -60., 0.]);
    let (_, lit) = parked_and_on(cx, &m, p);
    let active = cx.update(|cx| dialog.read(cx).active_query.clone());
    assert_eq!(active.as_deref(), Some("path"), "Sweep path is the active field");
    m.pointer.click(cx, &m.view, p);
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
    let (picked, again) = parked_and_on(cx, &m, p);
    let got = (count(&lit, 0xffc685), count(&picked, 0xffa90a), chg(&picked, &again));
    assert!(got.0 >= 40 && got.1 >= 20 && got.2 <= 4, "(hover px before the pick, select px picked, chg hovering it) {got:?}: live (75, 54, 0)");
}

/// Live hover-tool-state-1203 §2 (hts-extrude): with the ring region picked in a new Extrude's field, hovering the ring,
/// the inner disk beside it, or Sketch 10's line (no preselection while a region field is active) changes nothing.
#[gpui::test]
fn extrudes_picked_ring_and_its_neighbours_show_no_hover_as_live(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = sketch10_matrix(cx, "hts-extrude");
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    draw(cx, m.window);
    m.park(cx);
    let ring = m.exact(cx, [93.182, -63.818, 0.]);
    approach(cx, &m, ring);
    m.pointer.click(cx, &m.view, ring);
    wait_until(cx, m.window, |cx| m.view.read(cx).ui.preview_before.is_some() && !m.view.read(cx).ui_busy());
    let mut wrong = Vec::new();
    for (name, at) in [("ring", [93.182, -63.818, 0.]), ("disk", [91.061, -65.939, 0.]), ("line x 25", [25., -60., 0.]), ("line x 30", [30., -60., 0.])] {
        let p = m.exact(cx, at);
        let (rest, on) = parked_and_on(cx, &m, p);
        if chg(&rest, &on) > 4 {
            wrong.push(format!("{name}: chg {}", chg(&rest, &on)));
        }
    }
    assert!(wrong.is_empty(), "live chg 0 each: {}", wrong.join("; "));
}

/// Live hover-tool-state-1203 §4 (hts-sk-edge): in Sketch 10, Part 1's edge selected with the Select tool, `l` (Line)
/// drops the selection (no select colour) and hovering the edge then lights it in hover colour (38 px #ffc685).
#[gpui::test]
fn line_tool_drops_a_selected_model_edge_and_hovers_it_as_live(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = sketch10_matrix(cx, "hts-sk-edge");
    let id = cx.update(|cx| m.view.read(cx).display.sketches.iter().find(|s| s.name == "Sketch 10").map(|s| s.feature).expect("Sketch 10"));
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    wait_until(cx, m.window, |cx| m.view.read(cx).sketch.is_some() && !m.view.read(cx).ui_busy());
    m.pointer.frames(cx, &m.view);
    let e = m.exact(cx, [28., -30., 20.]);
    approach(cx, &m, e);
    m.pointer.click(cx, &m.view, e);
    m.park(cx);
    let selected = count(&m.crop(cx, e), 0xffa90a);
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.activate_tool(Tool::Line, w, cx))).unwrap();
    draw(cx, m.window);
    let (rest, on) = parked_and_on(cx, &m, e);
    let got = (selected, count(&rest, 0xffa90a), count(&on, 0xffc685));
    assert!(got.0 >= 20 && got.1 <= 3 && got.2 >= 15, "(select px selected, select px after l, hover px on it) {got:?}: live (72, 0, 38)");
}

/// Live2 hm1216-lkind/lmid/lmid2 (and bs146-presel s3, s5): a click at a shown sketch line's middle picks its midpoint,
/// jumped onto or not, and reads as an edge no part owns. On a selected line, the middle reached along the line from its
/// click keeps the line (the click removes it); reached from elsewhere it takes the midpoint.
#[gpui::test]
fn a_sketch_lines_middle_picks_its_midpoint_unless_reached_along_it_selected(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "sketch-linemid-jump");
    let is_mid = |r: &Reference| matches!(r, Reference::Implicit { inference: noshape_model::reference::Inference::Midpoint, .. });
    let p = m.screen(cx, SK_LINEMID);
    m.park(cx);
    m.pointer.move_to(cx, &m.view, p);
    let hover = cx.update(|cx| m.view.read(cx).hover.clone());
    assert!(hover.as_ref().is_some_and(is_mid), "a jump onto the middle takes the midpoint, got {hover:?}");
    m.pointer.click(cx, &m.view, p);
    let selection = cx.update(|cx| m.view.read(cx).selection.clone());
    assert!(matches!(selection.as_slice(), [r] if is_mid(r)), "the midpoint selected, got {selection:?}");
    let item = cx.update_window(m.window, |_, w, cx| m.view.read(cx).ui_state(w, cx)).unwrap()["selection"]["items"][0].clone();
    assert_eq!((item["kind"].as_str(), item["owner"].is_null()), (Some("EDGE"), true), "read as live's getType 9: {item}");

    // The line selected, then the middle reached along it: the line stays lit and the click there removes it.
    m.reset(cx);
    let q = m.screen(cx, SK_LINE);
    m.pointer.move_to(cx, &m.view, q);
    m.pointer.click(cx, &m.view, q);
    let line = cx.update(|cx| m.view.read(cx).selection.clone());
    assert!(matches!(line.as_slice(), [Reference::SketchEntity { .. }]), "the line selected, got {line:?}");
    for k in 1..=12 {
        m.pointer.move_to(cx, &m.view, (q + (p - q) * (k as f64 / 12.0)).round());
    }
    let hover = cx.update(|cx| m.view.read(cx).hover.clone());
    assert_eq!(hover.as_ref(), line.first(), "along the selected line its middle keeps the line");
    m.pointer.click(cx, &m.view, p);
    let selection = cx.update(|cx| m.view.read(cx).selection.clone());
    assert!(selection.is_empty(), "the click removes the line, got {selection:?}");

    // Reached from elsewhere (live2 hm1216-lmid s49: from another line 100 px off), the selected line's middle takes the
    // midpoint.
    m.pointer.click(cx, &m.view, q);
    m.park(cx);
    m.pointer.move_to(cx, &m.view, p);
    let hover = cx.update(|cx| m.view.read(cx).hover.clone());
    assert!(hover.as_ref().is_some_and(is_mid), "from elsewhere the midpoint, got {hover:?}");
    m.pointer.click(cx, &m.view, p);
    assert_eq!(cx.update(|cx| m.view.read(cx).selection.len()), 2, "the line and its midpoint");

    // Lit again away from its click and walked to its middle (live2 hm1216-lmid s49, lmid2 s52: from the line's end,
    // the line lit on the way), the selected line's middle still takes the midpoint.
    m.reset(cx);
    m.pointer.move_to(cx, &m.view, q);
    m.pointer.click(cx, &m.view, q);
    m.park(cx);
    m.pointer.move_to(cx, &m.view, q);
    let lit = cx.update(|cx| m.view.read(cx).hover.clone());
    for k in 1..=12 {
        m.pointer.move_to(cx, &m.view, (q + (p - q) * (k as f64 / 12.0)).round());
    }
    let hover = cx.update(|cx| m.view.read(cx).hover.clone());
    assert!(hover.as_ref().is_some_and(is_mid), "the midpoint after the line was lit again ({lit:?}), got {hover:?}");
}

/// Live2 hover-gaps-1211 (Measure open with `[`): an edge's midpoint hovers as a point (its look: the
/// `measure_midpoint_from_*` tests), off it the edge; the same with an edge picked.
#[gpui::test]
fn measure_open_hovers_an_edges_midpoint_as_a_point(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "hx-measure-mid");
    let focus = cx.update(|cx| m.view.read(cx).focus.clone());
    cx.update_window(m.window, |_, w, cx| w.focus(&focus, cx)).unwrap();
    gpui_kit::VisualTestContext::from_window(m.window, cx).simulate_keystrokes("[");
    draw(cx, m.window);
    assert!(cx.update(|cx| m.view.read(cx).ui.measure_pinned), "Measure open");
    let hover = |cx: &mut TestAppContext, at: [f64; 3]| {
        let p = m.screen(cx, at);
        m.park(cx);
        approach(cx, &m, p);
        match cx.update(|cx| m.view.read(cx).hover.clone()) {
            Some(Reference::Implicit { inference: noshape_model::reference::Inference::Midpoint, .. }) => "midpoint",
            Some(Reference::Edge(_)) => "edge",
            Some(Reference::Face(_)) => "face",
            Some(Reference::Vertex(_)) => "vertex",
            _ => "other",
        }
    };
    let empty = [hover(cx, [20., 0., 20.]), hover(cx, [12., 0., 20.])];
    let edge = cx.update(|cx| {
        let v = m.view.read(cx);
        let b = v.built.as_ref().expect("the scene");
        (1..20_000).filter_map(|i| b.picks.get(i)).find(|t| matches!(t.reference, Reference::Edge(_))).map(|t| t.reference.clone())
    });
    m.view.update(cx, |v, cx| {
        v.selection = edge.into_iter().collect();
        v.refresh_scene(false, cx);
    });
    let picked = [hover(cx, [20., 0., 20.]), hover(cx, [12., 0., 20.])];
    assert_eq!((empty, picked), (["midpoint", "edge"], ["midpoint", "edge"]), "(nothing picked, an edge picked): (midpoint, off it)");
}

/// Measure open with `[`, the pointer parked: (the matrix, the midpoint's screen point).
pub(super) fn measure_open_at_mid(cx: &mut TestAppContext, name: &str) -> (Matrix, DVec2) {
    let m = matrix_studio(cx, name);
    let focus = cx.update(|cx| m.view.read(cx).focus.clone());
    cx.update_window(m.window, |_, w, cx| w.focus(&focus, cx)).unwrap();
    gpui_kit::VisualTestContext::from_window(m.window, cx).simulate_keystrokes("[");
    draw(cx, m.window);
    assert!(cx.update(|cx| m.view.read(cx).ui.measure_pinned), "Measure open");
    let mid = m.exact(cx, MID);
    m.park(cx);
    (m, mid)
}

fn midpoint_hovered(cx: &mut TestAppContext, m: &Matrix) -> bool {
    matches!(cx.update(|cx| m.view.read(cx).hover.clone()), Some(Reference::Implicit { inference: noshape_model::reference::Inference::Midpoint, .. }))
}

/// Live2 hover-matrix-1211 (Measure, c-edge-jump, 4/4): the edge hovered first, then the pointer on its midpoint: the
/// midpoint's disc alone, no edge band.
#[gpui::test]
fn measure_midpoint_from_its_edge_is_the_disc(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (m, mid) = measure_open_at_mid(cx, "hx-measure-mid-disc");
    let at = m.exact(cx, EDGE);
    m.pointer.move_to(cx, &m.view, at);
    assert!(matches!(cx.update(|cx| m.view.read(cx).hover.clone()), Some(Reference::Edge(_))), "the edge hovered first");
    m.pointer.move_to(cx, &m.view, mid);
    assert!(midpoint_hovered(cx, &m), "the midpoint hovered");
    let c = m.crop(cx, mid);
    assert!(shows(&c, 0xffd8ac, 3.0) && !band_beside(&c), "the disc alone, no band");
}

/// Live2 hover-matrix-1211 (Measure, c-park-jump, c-face-jump, 2/2): the hover reaching the midpoint straight from
/// nothing or a face: the edge's band and the dark marker.
#[gpui::test]
fn measure_midpoint_from_nothing_or_a_face_is_the_band(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (m, mid) = measure_open_at_mid(cx, "hx-measure-mid-band");
    m.pointer.move_to(cx, &m.view, mid);
    assert!(midpoint_hovered(cx, &m), "the midpoint hovered from nothing");
    let parked = m.crop(cx, mid);
    m.park(cx);
    let at = m.exact(cx, FACE);
    m.pointer.move_to(cx, &m.view, at);
    assert!(matches!(cx.update(|cx| m.view.read(cx).hover.clone()), Some(Reference::Face(_))), "a face hovered first");
    m.pointer.move_to(cx, &m.view, mid);
    assert!(midpoint_hovered(cx, &m), "the midpoint hovered from a face");
    let faced = m.crop(cx, mid);
    assert_eq!((band_beside(&parked), band_beside(&faced)), (true, true), "the edge's band (from nothing, from a face)");
}

/// Live2 hover-gaps-1211 (Extrude's faces field): an edge hovered lights a face of it (its boundary), a vertex a face of
/// it; never the edge's band.
#[gpui::test]
fn extrudes_field_hovers_an_edges_face_not_the_edge(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "hx-extrude-edge");
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy() && m.view.read(cx).edit.is_some());
    m.pointer.frames(cx, &m.view);
    let hover = |cx: &mut TestAppContext, at: [f64; 3]| {
        let p = m.screen(cx, at);
        m.park(cx);
        approach(cx, &m, p);
        match cx.update(|cx| m.view.read(cx).hover.clone()) {
            Some(Reference::Face(_)) => "face",
            Some(Reference::Edge(_)) => "edge",
            Some(Reference::Vertex(_)) => "vertex",
            None => "none",
            _ => "other",
        }
    };
    let got = [hover(cx, [12., 0., 20.]), hover(cx, [40., 0., 20.])];
    assert_eq!(got, ["face", "face"], "(edge, vertex) hovered in Extrude's field");
}

/// Live hover-gaps-1211 (Measure open with `[`): a face hovers as its #ffc685 boundary with no fill, a vertex as the
/// light-orange disc, a picked edge hovered keeps its picked look, its midpoint marker added.
#[gpui::test]
fn measure_open_hovers_faces_vertices_and_its_pick_as_live(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "hx-measure-look");
    let focus = cx.update(|cx| m.view.read(cx).focus.clone());
    cx.update_window(m.window, |_, w, cx| w.focus(&focus, cx)).unwrap();
    gpui_kit::VisualTestContext::from_window(m.window, cx).simulate_keystrokes("[");
    draw(cx, m.window);
    assert!(cx.update(|cx| m.view.read(cx).ui.measure_pinned), "Measure open");
    let on = |cx: &mut TestAppContext, at: [f64; 3]| {
        let p = m.exact(cx, at);
        m.park(cx);
        approach(cx, &m, p);
        m.crop(cx, p)
    };
    let face = on(cx, FACE);
    assert!(!shows(&face, 0xffc685, 20.0) && face.iter().any(|&p| close(p, 0xffc685, 24)), "a face: its boundary, no fill");
    let vertex = on(cx, VERTEX);
    assert!(shows(&vertex, 0xf6c285, 6.0), "a vertex: the light-orange disc");
    let p = m.exact(cx, EDGE);
    approach(cx, &m, p);
    m.pointer.click(cx, &m.view, p);
    m.park(cx);
    let picked = m.crop(cx, p);
    approach(cx, &m, p);
    let over = m.crop(cx, p);
    // Only the midpoint marker comes (live hover-gaps-1211: 50 px, the 9 px ring under the band).
    let mid = m.exact(cx, MID) - p + DVec2::new(40.0, 40.0);
    let off: Vec<_> = (0..6400usize).filter(|&i| changed(&picked[i..=i], &over[i..=i]) > 0).map(|i| DVec2::new((i % 80) as f64, (i / 80) as f64)).filter(|q| q.distance(mid) > 8.0).collect();
    assert!(off.is_empty(), "the picked edge hovered keeps its look but for the midpoint marker: changed at {off:?}");
}

/// Live hover-gaps-1211 (Extrude's faces field): the picked top face hovered keeps its picked look; another face hovered
/// lights its #ffc685 boundary while the pick stays as it was.
#[gpui::test]
fn extrudes_field_hovers_over_and_beside_its_pick_as_live(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (m, picked) = b3_cell_in(cx, Some("extrude"), FACE, State::Selected);
    let p = m.exact(cx, FACE);
    approach(cx, &m, p);
    let over = m.crop(cx, p);
    let n = changed(&picked, &over);
    assert!(n < 40, "the picked face hovered keeps its look: {n} px changed");
    let front = m.exact(cx, [12., 0., 10.]);
    m.park(cx);
    approach(cx, &m, front);
    let lit = m.crop(cx, front);
    assert!(lit.iter().filter(|&&q| close(q, 0xffc685, 24)).count() > 60, "the front face's boundary lit");
    let kept = m.crop(cx, p);
    let n = picked.iter().zip(&kept).filter(|(a, b)| changed(&[**a], &[**b]) > 0 && !close(**b, 0xffc685, 24)).count();
    assert!(n < 40, "the pick stays while another face is lit: {n} px changed");
}

/// How long after a fast walk (6 px steps 8 ms apart, live2's hover-gaps-1211 walk) arrives at `p` its hover lights, ms on
/// the test clock (`None`: not within 800 ms), and the most a fast move's pause may take there: five average picks (at most
/// 250 ms, as live), plus two ticks. The GPU's readbacks are waited for in wall time off the test clock, so a loaded host
/// (side-by-side test binaries) neither shortens nor stretches the answer.
fn lit_after_walk(cx: &mut TestAppContext, m: &Matrix, p: DVec2) -> (Option<u64>, u64) {
    m.park(cx);
    m.view.update(cx, |v, cx| v.push_tool_cursor(cx));
    let from = DVec2::new(30.0, 30.0);
    let steps = ((p - from).length() / 6.0).ceil().max(1.0) as usize;
    let points: Vec<_> = (1..=steps).map(|k| m.pointer.window_point(cx, from + (p - from) * (k as f64 / steps as f64))).collect();
    let mut vcx = gpui_kit::VisualTestContext::from_window(m.window, cx);
    for at in points {
        vcx.executor().advance_clock(std::time::Duration::from_millis(8));
        vcx.simulate_event(gpui_kit::MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() });
    }
    let avg = cx.update(|cx| m.pointer.vp.read(cx).average_pick_ms());
    // As the viewport's pause: 5 × the average pick within 50–250 ms (DECISIONS 058d5a867a), at once before any pick.
    let bound = if avg < 0.0 { 0.0 } else { (avg * 5.0).clamp(50.0, 250.0) }.ceil() as u64 + 20;
    for t in (0..=800).step_by(10) {
        cx.update(|cx| m.pointer.vp.update(cx, |v, cx| v.request_frame(cx)));
        if lit_once_answered(cx, m) {
            return (Some(t), bound);
        }
        cx.executor().advance_clock(std::time::Duration::from_millis(10));
    }
    (None, bound)
}

/// Whether anything is lit once the renderer has answered all it was asked. The test clock stands still meanwhile, however
/// long that takes: a wait given up after 2 s counted as 10 ms of the app's (Windows CI 01-02, a software GPU).
fn lit_once_answered(cx: &mut TestAppContext, m: &Matrix) -> bool {
    let started = std::time::Instant::now();
    loop {
        cx.update(|cx| m.view.read(cx).gpu.deliver_frames());
        draw(cx, m.window);
        if cx.update(|cx| m.view.read(cx).hover.is_some() || m.view.read(cx).sketch.as_ref().is_some_and(|ed| ed.hover.is_some())) {
            return true;
        }
        let vp = m.pointer.vp.clone();
        if !cx.update(|cx| vp.read(cx).hover_pending() || vp.read(cx).pick_pending() || vp.read(cx).frame_pending()) || !waiting(started) {
            return false;
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
}

/// Live2 psui-q-1211: after a fast walk Measure with an edge picked lights a hover as soon as an empty Measure and the
/// Part Studio do (55-113 ms vs 51-62 ms on live's page clock; the earlier ~290 ms was CDP polling).
#[gpui::test]
fn a_picked_measures_hover_lights_as_quick_as_an_empty_ones(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "hx-pause-measure");
    let edge = m.screen(cx, [12., 0., 20.]);
    let plain = lit_after_walk(cx, &m, edge);
    let focus = cx.update(|cx| m.view.read(cx).focus.clone());
    cx.update_window(m.window, |_, w, cx| w.focus(&focus, cx)).unwrap();
    gpui_kit::VisualTestContext::from_window(m.window, cx).simulate_keystrokes("[");
    draw(cx, m.window);
    let measure = lit_after_walk(cx, &m, edge);
    let picked = cx.update(|cx| {
        let b = m.view.read(cx).built.as_ref().expect("the scene");
        (1..20_000).filter_map(|i| b.picks.get(i)).find(|t| matches!(t.reference, Reference::Edge(_))).map(|t| t.reference.clone())
    });
    m.view.update(cx, |v, cx| {
        v.selection = picked.into_iter().collect();
        v.refresh_scene(false, cx);
    });
    let other = m.screen(cx, [40., 12., 20.]);
    let measure_picked = lit_after_walk(cx, &m, other);
    let quick = |(t, bound): (Option<u64>, u64)| t.is_some_and(|t| t <= bound);
    assert!(quick(plain) && quick(measure) && quick(measure_picked), "(ms lit after arriving, most a pause takes) in the Part Studio, Measure, Measure with an edge picked: {:?}", [plain, measure, measure_picked]);
}

/// Live sketch-feel-1211 (a sketch, no tool; shots cpoint-*): a constrained point (a rectangle's Coincident corner) hovers as
/// any point, its translucent disc over the blue corner: centre #AD869D, rim #FEC889; selected and hovered the selected
/// disc (#AD734A, #FEAC13); hovered with a line through it selected the hover disc, that line's band kept beside it.
#[gpui::test]
fn a_coincident_corner_hovers_as_any_point(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let (corner, top) = ([90., 30., 0.], [85., 30., 0.]);
    let cell = |cx: &mut TestAppContext, state: State| {
        let mut start = matrix_start(false);
        start["features"][2]["shapes"].as_array_mut().expect("shapes").push(serde_json::json!({ "corner_rectangle": [[80, 24], [90, 30]] }));
        let m = matrix_studio_from(cx, "hx-coincident-corner", start);
        m.edit_sketch(cx);
        let c = drive(cx, &m, corner, state, SKETCH_OTHER);
        (m, c)
    };
    let (_, hovered) = cell(cx, State::Hovered);
    assert!(shows(&hovered, 0xad869d, 1.5) && shows(&hovered, 0xfec889, 5.5), "hovered: {:?}", near_centre(&hovered, 5.5).collect::<Vec<_>>());
    let (_, selected) = cell(cx, State::SelectedHovered);
    assert!(shows(&selected, 0xad734a, 1.5) && shows(&selected, 0xfeac13, 5.5) && !shows(&selected, 0xad869d, 1.5), "selected, hovered: {:?}", near_centre(&selected, 5.5).collect::<Vec<_>>());
    let (m, with_line) = cell(cx, State::HoveredWith(top));
    let along = screen_dir(cx, &m, corner, [-5., 0., 0.]);
    assert!(shows(&with_line, 0xfec889, 5.5) && runs_along(&with_line, along, 0xfdab20), "a line selected: {:?}", near_centre(&with_line, 5.5).collect::<Vec<_>>());
}

/// Live extrude-field-timing-1211: in Extrude's field a hover lights 48-111 ms after the last move once warm, the field
/// empty or a face picked (page clock): as soon as the pause a fast move takes, an edge lighting its face.
#[gpui::test]
fn extrudes_field_lights_a_hover_as_quick_as_the_part_studio(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "hx-pause-extrude");
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy() && m.view.read(cx).edit.is_some());
    m.pointer.frames(cx, &m.view);
    let (top, front, edge) = (m.screen(cx, [12., 12., 20.]), m.screen(cx, [12., 0., 10.]), m.screen(cx, [40., 12., 20.]));
    let warm = lit_after_walk(cx, &m, top);
    let empty = lit_after_walk(cx, &m, front);
    approach(cx, &m, top);
    m.pointer.click(cx, &m.view, top);
    let picked = lit_after_walk(cx, &m, front);
    let edge = lit_after_walk(cx, &m, edge);
    let lit = cx.update(|cx| m.view.read(cx).hover.clone());
    let quick = |(t, bound): (Option<u64>, u64)| t.is_some_and(|t| t <= bound);
    assert!([warm, empty, picked, edge].into_iter().all(quick), "(ms lit after arriving, most a pause takes): warm, empty, a face picked, an edge: {:?}", [warm, empty, picked, edge]);
    assert!(matches!(lit, Some(Reference::Face(_))), "an edge lights its face, got {lit:?}");
}

/// Live2 psui-q-1211: with no tool a hover lights 65-157 ms after a fast move on live's page clock (the 270-300 ms of
/// hover-time-1118 was CDP polling): a sketch with no tool lights as soon as the Part Studio does.
#[gpui::test]
fn a_sketch_with_no_tool_lights_a_hover_as_quick_as_the_part_studio(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "hx-sketch-no-tool");
    let edge = m.screen(cx, [12., 0., 20.]);
    let plain = lit_after_walk(cx, &m, edge);
    m.edit_sketch(cx);
    let line = m.screen(cx, [72., 5., 0.]);
    let sketch = lit_after_walk(cx, &m, line);
    let quick = |(t, bound): (Option<u64>, u64)| t.is_some_and(|t| t <= bound);
    assert!(quick(plain) && quick(sketch), "(ms lit after arriving, most a pause takes) in the Part Studio, a sketch with no tool: {:?}", [plain, sketch]);
}

/// User P0 12-17 (strong-hook, rebuilt by hand): a slot's width dimensioned "#inner_width", the variable changed from 50 to
/// 48 mm after the sketch was saved. Opened and edited once, the draft keeps the evaluated 48 (it kept the stored 50 and
/// solved the wall back 2 mm from the one shown): the wall's top corner lights under the pointer where it is drawn, and
/// the "48" ends at the wall, not 2 mm beside it.
#[gpui_kit::test]
fn a_dimension_whose_variable_changed_keeps_the_draft_on_the_shown_geometry(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "assignVariable", "params": { "mode": "ASSIGNED", "variableType": "LENGTH", "name": "inner_width", "lengthValue": "50 mm" } },
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "line": [[4, 40], [4, -10]] }, { "line": [[54, 17], [54, 33]] }] }
    ] });
    RENDERING.set(true);
    let (window, view) = part_studio_with(cx, "var-changed-dim", |path| {
        let mut ctx = noshape_ops::Ctx::new();
        noshape_ops::ui_parity::build_start(&mut ctx, path, &start).unwrap();
        let mut call = |tool: &str, args: serde_json::Value| {
            let op = noshape_ops::registry::by_tool_name(tool).unwrap();
            noshape_ops::registry::run(&mut ctx, op, &args).unwrap_or_else(|e| panic!("{tool}: {}", e.to_json())).value
        };
        let g = call("sketch_get", serde_json::json!({ "sketch": "Sketch 1" }));
        let lines: Vec<serde_json::Value> = g["entities"].as_array().unwrap().iter().filter(|e| e["type"] == "line").map(|e| e["id"].clone()).collect();
        for l in &lines {
            call("sketch_constrain", serde_json::json!({ "sketch": "Sketch 1", "constraint": "vertical", "entities": [l] }));
        }
        call("sketch_constrain", serde_json::json!({ "sketch": "Sketch 1", "constraint": "fix", "entities": [lines[0]] }));
        call("sketch_dimension", serde_json::json!({ "sketch": "Sketch 1", "entities": lines, "value": "#inner_width", "label": [42.5, 27.4] }));
        call("feature_edit", serde_json::json!({ "feature": "Variable 1", "params": { "lengthValue": "48 mm" } }));
        crate::session::Session::open(path).unwrap()
    });
    let m = matrix_window_flat(cx, window, view);
    let id = cx.update(|cx| m.view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Sketch 1").unwrap().id);
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy() && m.view.read(cx).sketch.as_ref().is_some_and(|ed| ed.draft_solved));
    cx.update_window(m.window, |_, w, _| w.activate_window()).unwrap();
    draw(cx, m.window);
    // The right wall and its top corner, in the draft and as the regeneration solved and shows them.
    let wall = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = m.view.read(cx);
            let top = |sk: &noshape_sketch::Sketch| {
                sk.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Point).filter_map(|e| sk.point(e.id).map(|q| (e.id, q))).max_by(|a, b| (a.1.x + a.1.y * 1e-3).total_cmp(&(b.1.x + b.1.y * 1e-3))).unwrap()
            };
            let shown = v.context.as_ref().and_then(|c| c.sketches.iter().find(|s| s.feature == id)).map(|s| top(&s.sketch)).unwrap();
            (top(&v.sketch_data(cx).unwrap().sketch), shown)
        })
    };
    let ((_, draft), (_, shown)) = wall(cx);
    assert!((shown.x - 0.052).abs() < 1e-9, "the solve puts the wall 48 mm over: {shown:?}");
    assert!(draft.distance(shown) < 1e-9, "opened, the draft is the solve: {draft:?} vs {shown:?}");
    let values = cx.update(|cx| m.view.read(cx).sketch_data(cx).unwrap().sketch.constraints().filter_map(|c| c.kind.value()).collect::<Vec<_>>());
    assert_eq!(values, [0.048], "the draft's dimension is the variable's 48, not the stored 50");
    // An edit joined to the slot (a line from the left wall's top, as the user's) solves the draft with its own values.
    sketch_in_tool(cx, m.window, m.view.clone(), Tool::Line);
    let (from, to) = (m.exact(cx, [4.0, 40.0, 0.0]), m.exact(cx, [30.0, 45.0, 0.0]));
    m.pointer.move_to(cx, &m.view, from);
    m.pointer.click(cx, &m.view, from);
    m.pointer.move_to(cx, &m.view, to);
    m.pointer.click(cx, &m.view, to);
    keys(cx, m.window, &["escape", "escape"]);
    m.pointer.frames(cx, &m.view);
    let ((corner, draft), (_, shown)) = wall(cx);
    assert!(draft.distance(shown) < 1e-9, "edited, the draft stays on the shown wall: {draft:?} vs {shown:?}");
    // The dimension's extension line stands on the wall.
    let ext = cx.update(|cx| {
        let v = m.view.read(cx);
        let (ed, data) = (v.sketch.as_ref().unwrap(), v.sketch_data(cx).unwrap());
        ed.dimension_graphics(&data, &Default::default()).into_iter().flat_map(|g| g.segments).filter(|s| (s[0].x - s[1].x).abs() < 1e-12).map(|s| s[0].x).fold(f64::MIN, f64::max)
    });
    assert!((ext - shown.x).abs() < 1e-9, "the 48's extension line at the wall: {ext} vs {}", shown.x);
    // The corner lights under the pointer resting where it is drawn.
    let at = m.exact(cx, [shown.x * 1e3, shown.y * 1e3, 0.0]);
    let mut lit = Vec::new();
    for k in 0..4 {
        m.pointer.move_to(cx, &m.view, at + DVec2::new(k as f64 * 0.3, 0.0));
        m.pointer.frames(cx, &m.view);
        lit.push(cx.update(|cx| m.view.read(cx).sketch.as_ref().and_then(|ed| ed.hover)));
    }
    assert_eq!(lit, vec![Some(corner); 4], "the corner stays lit as the pointer rests on it");
}

/// A regeneration started before a typed dimension edit, its result in after it (in flight, or with regeneration
/// paused), doesn't take the typed value back: the draft keeps 30 (qa on dd950bcf64, which adopts the solved values).
#[gpui_kit::test]
fn a_late_regeneration_from_before_a_typed_dimension_keeps_the_typed_value(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "line": [[4, 40], [4, -10]] }, { "line": [[24, 17], [24, 33]] }] }
    ] });
    RENDERING.set(true);
    let (window, view) = part_studio_with(cx, "late-regen-typed-dim", |path| {
        let mut ctx = noshape_ops::Ctx::new();
        noshape_ops::ui_parity::build_start(&mut ctx, path, &start).unwrap();
        let mut call = |tool: &str, args: serde_json::Value| {
            let op = noshape_ops::registry::by_tool_name(tool).unwrap();
            noshape_ops::registry::run(&mut ctx, op, &args).unwrap_or_else(|e| panic!("{tool}: {}", e.to_json())).value
        };
        let g = call("sketch_get", serde_json::json!({ "sketch": "Sketch 1" }));
        let lines: Vec<serde_json::Value> = g["entities"].as_array().unwrap().iter().filter(|e| e["type"] == "line").map(|e| e["id"].clone()).collect();
        for l in &lines {
            call("sketch_constrain", serde_json::json!({ "sketch": "Sketch 1", "constraint": "vertical", "entities": [l] }));
        }
        call("sketch_constrain", serde_json::json!({ "sketch": "Sketch 1", "constraint": "fix", "entities": [lines[0]] }));
        call("sketch_dimension", serde_json::json!({ "sketch": "Sketch 1", "entities": lines, "value": "20 mm", "label": [14, 27.4] }));
        crate::session::Session::open(path).unwrap()
    });
    let m = matrix_window_flat(cx, window, view);
    let id = cx.update(|cx| m.view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Sketch 1").unwrap().id);
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy() && m.view.read(cx).sketch.as_ref().is_some_and(|ed| ed.draft_solved));
    // The run from before the edit: the studio it took and its solve (20 mm).
    let (old_studio, old_context) = cx.update(|cx| {
        let v = m.view.read(cx);
        (v.studio(cx).unwrap().clone(), v.context.clone().unwrap())
    });
    let value = |cx: &mut TestAppContext| cx.update(|cx| m.view.read(cx).sketch_data(cx).unwrap().sketch.constraints().find_map(|c| c.kind.value().map(|v| (c.id, v))).unwrap());
    let (cid, before) = value(cx);
    assert!((before - 0.020).abs() < 1e-12, "opened at 20 mm: {before}");
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.commit_dimension(cid, "30 mm", w, cx))).unwrap();
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
    assert!((value(cx).1 - 0.030).abs() < 1e-12, "typed 30 mm: {:?}", value(cx));
    // Its result comes in late.
    cx.update(|cx| m.view.update(cx, |v, cx| {
        v.context = Some(old_context.clone());
        v.take_solved_draft(Some(&old_studio), cx);
    }));
    assert!((value(cx).1 - 0.030).abs() < 1e-12, "the late run doesn't take the typed 30 back: {:?}", value(cx));
}

/// A test window seen from straight above Top, 0.11 mm a pixel, its pointer ready.
fn matrix_window_flat(cx: &mut TestAppContext, window: AnyWindowHandle, view: Entity<PartStudioView>) -> Matrix {
    cx.update_window(window, |_, w, _| w.set_scale_factor(1.0)).unwrap();
    draw(cx, window);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update(|cx| {
        let vp = view.read(cx).viewport.clone();
        vp.update(cx, |vp, cx| {
            let mut cam = noshape_render::Camera::default();
            cam.rotation = noshape_render::Camera::look_rotation(-DVec3::Z, DVec3::Y);
            cam.target = DVec3::new(0.030, 0.015, 0.0);
            cam.projection = noshape_render::Projection::Orthographic;
            cam.distance = 0.11e-3 * vp.size().y / (2.0 * (cam.fov_y * 0.5).tan());
            vp.camera = cam;
            vp.request_frame(cx);
        });
    });
    let pointer = Pointer::new(cx, window, &view);
    pointer.frames(cx, &view);
    Matrix { window, view, pointer }
}

/// The user's clip (12-29): a large arc about the Origin, a small one standing on its end, its centre on a spoke turned
/// by `#angle`, and a flap line from that centre to its end at `#flap_angle`; a placed dimension of every kind on them.
struct Clip {
    origin: noshape_sketch::EntityId,
    far: noshape_sketch::EntityId,
    centre: noshape_sketch::EntityId,
    foot: noshape_sketch::EntityId,
    end: noshape_sketch::EntityId,
    tip: noshape_sketch::EntityId,
    spoke: noshape_sketch::EntityId,
    large: noshape_sketch::EntityId,
    small: noshape_sketch::EntityId,
    flap: noshape_sketch::EntityId,
    tick: noshape_sketch::EntityId,
    flap_angle: noshape_sketch::ConstraintId,
    tick_length: noshape_sketch::ConstraintId,
    outer: noshape_sketch::ConstraintId,
    sweep: noshape_sketch::ConstraintId,
    across: noshape_sketch::ConstraintId,
    up: noshape_sketch::ConstraintId,
    apart: noshape_sketch::ConstraintId,
    turned: noshape_sketch::ConstraintId,
    reach: noshape_sketch::ConstraintId,
}

impl Clip {
    fn build() -> (Self, SketchData) {
        use noshape_sketch::{ConstraintKind as K, DistanceMode};
        let mm = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
        let turn = |deg: f64, r: f64| DVec2::from_angle(deg.to_radians()) * r * 1e-3;
        let mut data = SketchData::default();
        let sk = &mut data.sketch;
        let c = turn(150.0, 27.5);
        let points = [DVec2::ZERO, mm(20.0, 0.0), mm(17.5, 0.0), c, turn(150.0, 17.5), c + turn(15.0, 10.0), c + mm(0.0, 5.0)].map(|p| sk.add_point(p));
        let [origin, far, start, centre, foot, end, tip] = points;
        let base = sk.add_line_between(far, origin).unwrap();
        let spoke = sk.add_line_between(centre, origin).unwrap();
        let large = sk.add_arc_between(origin, start, foot).unwrap();
        let small = sk.add_arc_between(centre, foot, end).unwrap();
        let flap = sk.add_line_between(centre, end).unwrap();
        let tick = sk.add_line_between(centre, tip).unwrap();
        for k in [
            K::Fix { entity: origin },
            K::Horizontal { a: base, b: None },
            K::Length { curve: base, value: 0.020 },
            K::Coincident { a: start, b: base },
            K::Coincident { a: foot, b: spoke },
            K::Vertical { a: tick, b: None },
        ] {
            sk.add_constraint(k).unwrap();
        }
        let named = [
            (K::Angle { a: base, b: spoke, value: 150f64.to_radians() }, "#angle"),
            (K::Length { curve: spoke, value: 0.0275 }, "#outer_diameter / 2 + 10 mm"),
            (K::Diameter { curve: large, value: 0.035 }, "#outer_diameter"),
            (K::Angle { a: spoke, b: flap, value: 45f64.to_radians() }, "#flap_angle"),
        ]
        .map(|(k, text)| (sk.add_constraint(k).unwrap(), text));
        let tick_length = sk.add_constraint(K::Length { curve: tick, value: 0.005 }).unwrap();
        let [sweep, across, up, apart] = [
            K::ArcAngle { arc: small, value: 45f64.to_radians() },
            K::HorizontalDistance { a: origin, b: end, value: 0.0142 },
            K::VerticalDistance { a: origin, b: centre, value: 0.01375 },
            K::Distance { a: origin, b: tip, value: 0.03, mode: DistanceMode::Center },
        ]
        .map(|k| sk.add_reference(k).unwrap());
        assert!(sk.solve().is_solved());
        let [(turned, _), (reach, _), (outer, _), (flap_angle, _)] = named;
        for (id, text) in named {
            data.dimension_exprs.insert(id.0, noshape_units::ExprValue::new(text));
        }
        let at = [
            (turned, turn(75.0, 8.0)),
            (reach, turn(150.0, 12.0) + turn(240.0, 5.0)),
            (flap_angle, c + turn(-7.0, 14.0)),
            (tick_length, c + mm(-6.0, 2.0)),
            (outer, turn(60.0, 24.0)),
            (sweep, c + turn(5.0, 18.0)),
            (across, mm(-5.0, -12.0)),
            (up, mm(-34.0, 6.0)),
            (apart, mm(-16.0, 2.0)),
        ];
        data.dimension_labels = at.into_iter().map(|(id, p)| (id.0, p.to_array())).collect();
        (Self { origin, far, centre, foot, end, tip, spoke, large, small, flap, tick, flap_angle, tick_length, outer, sweep, across, up, apart, turned, reach }, data)
    }

    /// Each label by its own two numbers in its dimension, which live keeps (live2 hm1222-dimfollow, -dimfollow3).
    fn own(&self, d: &SketchData) -> Vec<(&'static str, [f64; 2])> {
        let p = |e| d.sketch.point(e).unwrap();
        let l = |c: noshape_sketch::ConstraintId| DVec2::from_array(d.dimension_labels[&c.0]);
        let (o, far, c, end, tip) = (p(self.origin), p(self.far), p(self.centre), p(self.end), p(self.tip));
        let round = |at: DVec2, ray: DVec2, l: DVec2| [ray.angle_to(l - at), l.distance(at)];
        let along = |a: DVec2, b: DVec2, l: DVec2| [(l - a).dot(b - a) / (b - a).length_squared(), (b - a).normalize().perp_dot(l - a)];
        let flap = round(c, o - c, l(self.flap_angle));
        let outer = round(o, DVec2::X, l(self.outer));
        let turned = round(o, far - o, l(self.turned));
        vec![
            ("angle", [flap[0], flap[1] - (o.distance(c) + end.distance(c)) / 4.0]),
            ("length", along(c, tip, l(self.tick_length))),
            ("diameter", [outer[0], outer[1] / o.distance(p(self.foot))]),
            ("arc angle", round(c, p(self.foot) - c, l(self.sweep))),
            ("horizontal distance", [(l(self.across).x - o.x) / (end.x - o.x), l(self.across).y - o.y]),
            ("vertical distance", [(l(self.up).y - o.y) / (c.y - o.y), l(self.up).x - o.x]),
            ("distance", along(o, tip, l(self.apart))),
            ("spoke's angle", [turned[0], turned[1] - (o.distance(far) + o.distance(c)) / 4.0]),
            ("spoke's length", along(c, o, l(self.reach))),
        ]
    }

    /// Where the pointer goes for each curve (mm), off its ends and its middle.
    fn curves(&self, sk: &noshape_sketch::Sketch) -> Vec<(&'static str, noshape_sketch::EntityId, [f64; 3])> {
        let on = |e| {
            let c = sk.curve(e).unwrap();
            let (t0, t1) = c.domain();
            // (The spoke's clear of its own value, however wide the look writes it.)
            let p = c.point(t0 + (t1 - t0) * if e == self.spoke { 0.85 } else { 0.63 }) * 1e3;
            [p.x, p.y, 0.0]
        };
        [("small arc", self.small), ("large arc", self.large), ("flap line", self.flap), ("spoke", self.spoke), ("tick", self.tick)].into_iter().map(|(n, e)| (n, e, on(e))).collect()
    }
}

/// The clip's Part Studio seen from above; its Sketch 1 not open.
fn clip_studio(cx: &mut TestAppContext, name: &str) -> (Matrix, Clip, noshape_model::FeatureId) {
    let (clip, data) = Clip::build();
    let (m, id) = studio_of_clip(cx, name, data);
    (m, clip, id)
}

fn studio_of_clip(cx: &mut TestAppContext, name: &str, data: SketchData) -> (Matrix, noshape_model::FeatureId) {
    let angle = |name: &str, value: &str| serde_json::json!({ "type": "assignVariable", "params": { "mode": "ASSIGNED", "variableType": "ANGLE", "name": name, "angleValue": value } });
    let start = serde_json::json!({ "units": "mm", "features": [
        angle("angle", "150 deg"),
        { "type": "assignVariable", "params": { "mode": "ASSIGNED", "variableType": "LENGTH", "name": "outer_diameter", "lengthValue": "35 mm" } },
        angle("flap_angle", "45 deg"),
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "line": [[4, 40], [4, -10]] }] }
    ] });
    let (window, view) = part_studio_from(cx, name, Some(start));
    let id = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let id = v.studio(cx).unwrap().features.iter().find(|f| f.name == "Sketch 1").unwrap().id;
            v.edit_config("Sketch 1", cx, |ps| {
                let f = ps.features.iter_mut().find(|f| f.id == id).unwrap();
                f.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(data)));
            });
            id
        })
    });
    let m = matrix_window_flat(cx, window, view);
    // The whole clip clear of the sketch's dialog, at every size the tests give it.
    m.view.update(cx, |v, cx| {
        v.viewport.update(cx, |vp, cx| {
            vp.camera.target = DVec3::new(-0.015, 0.012, 0.0);
            vp.request_frame(cx);
        })
    });
    m.pointer.frames(cx, &m.view);
    (m, id)
}

fn open_clip(cx: &mut TestAppContext, m: &Matrix, id: noshape_model::FeatureId) {
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy() && m.view.read(cx).sketch.as_ref().is_some_and(|ed| ed.draft_solved));
    cx.update_window(m.window, |_, w, _| w.activate_window()).unwrap();
    m.pointer.frames(cx, &m.view);
}

/// `#name`'s value committed in the Variable table.
fn set_in_variable_table(cx: &mut TestAppContext, m: &Matrix, name: &str, value: &str) {
    cx.update(|cx| {
        m.view.update(cx, |v, cx| {
            let units = v.doc.read(cx).session.doc.settings.units;
            let config = v.config_values.clone();
            let id = v.studio(cx).unwrap().features.iter().find(|f| f.params.text("name") == name).unwrap().id;
            v.edit_variables("Edit variable", cx, |ps| noshape_model::variable_table::set_value_in(ps, id, value, &units, &config));
        })
    });
    draw(cx, m.window);
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
    m.pointer.frames(cx, &m.view);
}

fn line_ends(sk: &noshape_sketch::Sketch, line: noshape_sketch::EntityId) -> [DVec2; 2] {
    let c = sk.curve(line).unwrap();
    let (a, b) = c.domain();
    [c.point(a), c.point(b)]
}

fn clip_draft(cx: &mut TestAppContext, m: &Matrix) -> std::sync::Arc<SketchData> {
    cx.update(|cx| m.view.read(cx).sketch_data(cx).unwrap())
}

/// The regeneration's Sketch 1, every point of the draft on its own.
#[track_caller]
fn draft_as_drawn(cx: &mut TestAppContext, m: &Matrix, when: &str) -> noshape_sketch::Sketch {
    let data = clip_draft(cx, m);
    let shown = cx.update(|cx| {
        let v = m.view.read(cx);
        let id = v.sketch.as_ref().unwrap().feature;
        v.context.as_ref().unwrap().sketches.iter().find(|s| s.feature == id).unwrap().sketch.clone()
    });
    for e in data.sketch.entities() {
        let (Some(d), Some(s)) = (data.sketch.point(e.id), shown.point(e.id)) else { continue };
        assert!(d.distance(s) < 1e-8, "{when}: the draft's point {d:?} where it is drawn, {s:?}");
    }
    shown
}

/// The open sketch is one with what is drawn: the draft stands where the regeneration put it, each dimension keeps its
/// own numbers, the flap's angle is drawn round the small arc's centre, every curve lights and is picked where it is
/// drawn, and the small arc's old place (`gone`) gives nothing.
#[track_caller]
fn clip_is_whole(cx: &mut TestAppContext, m: &Matrix, clip: &Clip, own: &[(&'static str, [f64; 2])], gone: Option<[f64; 3]>, when: &str) {
    let data = clip_draft(cx, m);
    let shown = draft_as_drawn(cx, m, when);
    for ((name, now), (_, was)) in clip.own(&data).iter().zip(own) {
        assert!(now.iter().zip(was).all(|(a, b)| (a - b).abs() < 1e-7), "{when}: the {name}'s label keeps {was:?} in its dimension: {now:?}");
    }
    let texts = |s: &noshape_sketch::Sketch| s.constraints().filter(|c| !c.driving).map(|c| c.kind.value().map(|v| (v * 1e9).round())).collect::<Vec<_>>();
    let mut measured = data.sketch.clone();
    measured.update_driven_dimensions();
    assert_eq!(texts(&data.sketch), texts(&measured), "{when}: the driven dimensions say what they measure");
    assert!(!texts(&measured).is_empty());
    let c = shown.point(clip.centre).unwrap();
    let far = cx.update(|cx| {
        let v = m.view.read(cx);
        let drawn = v.sketch.as_ref().unwrap().dimension_graphics(&data, &Default::default());
        let angle = drawn.into_iter().find(|g| g.constraint == clip.flap_angle).unwrap();
        angle.segments.into_iter().flatten().map(|p| p.distance(c)).fold(0.0, f64::max)
    });
    assert!(far < 0.030, "{when}: the flap's angle is drawn round the small arc's centre, not {} mm off", far * 1e3);
    let hover = |cx: &mut TestAppContext| cx.update(|cx| m.view.read(cx).sketch.as_ref().and_then(|ed| ed.hover));
    for (name, e, at) in clip.curves(&shown) {
        m.reset(cx);
        let p = m.exact(cx, at);
        m.pointer.move_to(cx, &m.view, p);
        let on = cx.update(|cx| m.view.read(cx).sketch.as_ref().and_then(|ed| ed.hover_constraint));
        m.dump(cx, &format!("cell-clip-{}-{}", when.replace(|c: char| !c.is_alphanumeric(), "_"), name.replace(' ', "_")), p);
        assert_eq!(hover(cx), Some(e), "{when}: the {name} lights where it is drawn, {p:?} (dimension under the pointer: {on:?})");
        m.pointer.click(cx, &m.view, p);
        let picked = cx.update(|cx| m.view.read(cx).sketch.as_ref().unwrap().selection.to_vec());
        assert_eq!(picked, [e], "{when}: a click on the {name} takes it");
    }
    m.reset(cx);
    if let Some(at) = gone {
        let p = m.exact(cx, at);
        m.pointer.move_to(cx, &m.view, p);
        assert_eq!(hover(cx), None, "{when}: nothing lights at the small arc's old place");
        m.reset(cx);
    }
}

/// User P0 12-29: variables changed from the Variable table with the sketch open. The curves moved, the angle's drawing
/// stayed at the small arc's old place, and the arc didn't light under the pointer.
#[gpui_kit::test]
fn a_variable_changed_with_the_sketch_open_takes_its_dimensions_and_the_pointer_along(cx: &mut TestAppContext) {
    RENDERING.set(true);
    let (m, clip, id) = clip_studio(cx, "clip-var-open");
    open_clip(cx, &m, id);
    let start = clip_draft(cx, &m);
    let (own, old) = (clip.own(&start), clip.curves(&start.sketch)[0].2);
    clip_is_whole(cx, &m, &clip, &own, None, "opened");
    set_in_variable_table(cx, &m, "angle", "90 deg");
    clip_is_whole(cx, &m, &clip, &own, Some(old), "#angle 150 -> 90 deg");
    let old = clip.curves(&clip_draft(cx, &m).sketch)[0].2;
    set_in_variable_table(cx, &m, "outer_diameter", "60 mm");
    clip_is_whole(cx, &m, &clip, &own, Some(old), "#outer_diameter 35 -> 60 mm");
    // The variable's own Undo, the sketch still open.
    keys(cx, m.window, &["secondary-z"]);
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
    if cx.update(|cx| m.view.read(cx).sketch.is_some()) {
        clip_is_whole(cx, &m, &clip, &own, None, "after Undo");
    }
}

/// The user's own steps (P0s 12-29): two variables made in the table with the sketch open, a value changed there, then the
/// small arc picked. The 45° stands round that arc's centre and the new variables right above the sketch.
#[gpui_kit::test]
fn variables_made_and_changed_with_the_sketch_open_leave_the_flaps_angle_on_its_arc(cx: &mut TestAppContext) {
    use super::table_in_edit::{add_row, list, set_value, value};
    RENDERING.set(true);
    let (m, clip, id) = clip_studio(cx, "clip-user-steps");
    m.view.update(cx, |v, cx| {
        v.right_panel = Some(crate::part_studio::config_panel::RightPanel::Variables);
        cx.notify();
    });
    open_clip(cx, &m, id);
    let start = clip_draft(cx, &m);
    let (own, old) = (clip.own(&start), clip.curves(&start.sketch)[0].2);
    for (name, text) in [("circle_gap", "0.4 mm"), ("circle_gap_calculated", "#circle_gap*2")] {
        add_row(cx, m.window, &m.view, name);
        set_value(cx, m.window, &m.view, name, text);
    }
    assert_eq!(list(cx, &m.view), "#angle, #outer_diameter, #flap_angle, #circle_gap, #circle_gap_calculated, Sketch 1");
    assert_eq!(cx.update(|cx| value(m.view.read(cx), "circle_gap_calculated")), Some(0.8), "computed with the sketch open");
    clip_is_whole(cx, &m, &clip, &own, None, "two variables made");
    set_value(cx, m.window, &m.view, "angle", "90 deg");
    m.pointer.frames(cx, &m.view);
    clip_is_whole(cx, &m, &clip, &own, Some(old), "#angle 150 -> 90 deg");
    let sk = draft_as_drawn(cx, &m, "changed");
    let at = m.exact(cx, clip.curves(&sk)[0].2);
    m.pointer.move_to(cx, &m.view, at);
    m.pointer.click(cx, &m.view, at);
    let c = sk.point(clip.centre).unwrap();
    assert!(c.distance(DVec2::new(0.0, 0.0275)) < 1e-6, "the small arc's centre is turned to 90 deg: {c:?}");
    let (picked, far) = cx.update(|cx| {
        let v = m.view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        let drawn = ed.dimension_graphics(&v.sketch_data(cx).unwrap(), &Default::default());
        let angle = drawn.into_iter().find(|g| g.constraint == clip.flap_angle).unwrap();
        (ed.selection.to_vec(), angle.segments.into_iter().flatten().map(|p| p.distance(c)).fold(0.0, f64::max))
    });
    assert_eq!(picked, [clip.small], "the small arc is picked");
    assert!(far < 0.030, "the 45 deg stands round the picked arc's centre, not {} mm off", far * 1e3);
}

/// The user's own steps (12-29): two variables made in the table over the open sketch, one used in a dimension and
/// changed, then ✗, Undo back to the start and Redo. The dimension follows, and each arc is picked where it is drawn.
#[gpui_kit::test]
fn two_variables_made_over_the_open_sketch_one_in_a_dimension_then_cancel_undo_and_redo(cx: &mut TestAppContext) {
    use super::table_in_edit::{add_row, cancel, doc_undo, failed, list, set_value, value};
    RENDERING.set(true);
    let (m, clip, id) = clip_studio(cx, "clip-var-walk");
    let table = |cx: &mut TestAppContext, open: bool| {
        m.view.update(cx, |v, cx| {
            v.right_panel = open.then_some(crate::part_studio::config_panel::RightPanel::Variables);
            cx.notify();
        });
        draw(cx, m.window);
        m.pointer.frames(cx, &m.view);
    };
    let state = |cx: &mut TestAppContext| (list(cx, &m.view), cx.update(|cx| ["outer_diameter", "gap", "wide"].map(|n| value(m.view.read(cx), n))));
    let diameter = |cx: &mut TestAppContext| (clip_draft(cx, &m).sketch.point(clip.foot).unwrap().length() * 2e6).round() / 1e3;
    let start = state(cx);
    open_clip(cx, &m, id);
    let opened = clip_draft(cx, &m);
    let own = clip.own(&opened);
    clip_is_whole(cx, &m, &clip, &own, None, "opened");
    let mut rows = vec![start.clone()];
    table(cx, true);
    for (name, text) in [("gap", "4 mm"), ("wide", "#gap*8")] {
        add_row(cx, m.window, &m.view, name);
        rows.push(state(cx));
        set_value(cx, m.window, &m.view, name, text);
        rows.push(state(cx));
    }
    table(cx, false);
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.open_dim_edit(clip.outer, w, cx))).unwrap();
    draw(cx, m.window);
    keys(cx, m.window, &["secondary-a", "#", "w", "i", "d", "e", "enter"]);
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
    assert_eq!(diameter(cx), 32., "the diameter takes #wide");
    clip_is_whole(cx, &m, &clip, &own, None, "#wide in the diameter");
    let old = clip.curves(&clip_draft(cx, &m).sketch)[0].2;
    table(cx, true);
    set_value(cx, m.window, &m.view, "gap", "5 mm");
    rows.push(state(cx));
    table(cx, false);
    assert_eq!(state(cx), ("#angle, #outer_diameter, #flap_angle, #gap, #wide, Sketch 1".into(), [Some(35.), Some(5.), Some(40.)]));
    assert_eq!(diameter(cx), 40., "the diameter follows #gap through #wide");
    clip_is_whole(cx, &m, &clip, &own, Some(old), "#gap 4 -> 5 mm");
    cancel(cx, m.window, &m.view);
    assert_eq!(Some(&state(cx)), rows.last(), "✗ keeps the variables");
    let again = |cx: &mut TestAppContext, when: &str| {
        open_clip(cx, &m, id);
        assert_eq!(diameter(cx), 35., "{when}: the diameter went back with the ✗");
        clip_is_whole(cx, &m, &clip, &own, None, when);
        cancel(cx, m.window, &m.view);
    };
    let mut undone: Vec<_> = (1..rows.len()).map(|_| { doc_undo(cx, m.window, &m.view, false); state(cx) }).collect();
    undone.reverse();
    assert_eq!(undone, rows[..rows.len() - 1]);
    let redone: Vec<_> = (1..rows.len()).map(|_| { doc_undo(cx, m.window, &m.view, true); state(cx) }).collect();
    assert_eq!(redone, rows[1..]);
    again(cx, "after ✗, Undo and Redo");
    assert_eq!(failed(cx, &m.view), Vec::<String>::new());
}

/// The same with the sketch closed, then opened.
#[gpui_kit::test]
fn a_variable_changed_with_the_sketch_closed_takes_its_dimensions_and_the_pointer_along(cx: &mut TestAppContext) {
    RENDERING.set(true);
    let (m, clip, id) = clip_studio(cx, "clip-var-closed");
    let (_, built) = Clip::build();
    let (own, old) = (clip.own(&built), clip.curves(&built.sketch)[0].2);
    set_in_variable_table(cx, &m, "angle", "90 deg");
    set_in_variable_table(cx, &m, "outer_diameter", "60 mm");
    open_clip(cx, &m, id);
    clip_is_whole(cx, &m, &clip, &own, Some(old), "changed, then opened");
}

/// Opened after a variable changed and closed again: nothing to undo, nothing to restore, the document as it was.
#[gpui_kit::test]
fn a_sketch_opened_after_a_variable_changed_and_closed_again_leaves_the_document_alone(cx: &mut TestAppContext) {
    let (m, _, id) = clip_studio(cx, "clip-open-close");
    set_in_variable_table(cx, &m, "angle", "90 deg");
    let state = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = m.view.read(cx);
            (v.doc.read(cx).session.undo_tops(), serde_json::to_string(v.studio(cx).unwrap()).unwrap())
        })
    };
    let before = state(cx);
    open_clip(cx, &m, id);
    assert_eq!(cx.update(|cx| m.view.read(cx).draft_history_state()), (false, false), "nothing to undo as it opens");
    assert!(state(cx) == before, "opened, the document is as it was");
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
    assert!(cx.update(|cx| m.view.read(cx).sketch.is_none() && m.view.read(cx).canceled_edit.is_none()), "closed, with nothing to restore");
    assert!(state(cx) == before, "closed, the document is as it was");
}

/// A size typed in the sketch, and its Undo.
#[gpui_kit::test]
fn a_typed_size_takes_the_other_dimensions_along(cx: &mut TestAppContext) {
    RENDERING.set(true);
    let (m, clip, id) = clip_studio(cx, "clip-typed");
    open_clip(cx, &m, id);
    let start = clip_draft(cx, &m);
    let (own, old) = (clip.own(&start), clip.curves(&start.sketch)[0].2);
    let turn = noshape_sketch::ConstraintId(*start.dimension_exprs.iter().find(|(_, e)| e.text == "#angle").unwrap().0);
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.commit_dimension(turn, "95 deg", w, cx))).unwrap();
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
    clip_is_whole(cx, &m, &clip, &own, Some(old), "typed 95 deg");
    let old = clip.curves(&clip_draft(cx, &m).sketch)[0].2;
    keys(cx, m.window, &["secondary-z"]);
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
    clip_is_whole(cx, &m, &clip, &own, Some(old), "undone to 150 deg");
}

/// What is unsaved in the open sketch stays when a variable changes: a line drawn, one half drawn, the selection, an open
/// size field. Undo and Redo then go through the user's steps one by one, a variable's change being one too.
#[gpui_kit::test]
fn a_variable_changed_with_the_sketch_open_keeps_what_is_unsaved(cx: &mut TestAppContext) {
    RENDERING.set(true);
    let (m, clip, id) = clip_studio(cx, "clip-unsaved");
    open_clip(cx, &m, id);
    let own = clip.own(&clip_draft(cx, &m));
    let steps = |cx: &mut TestAppContext| cx.update(|cx| m.view.read(cx).draft_history_state());
    let click = |cx: &mut TestAppContext, at: [f64; 3]| {
        let p = m.exact(cx, at);
        m.pointer.move_to(cx, &m.view, p);
        m.pointer.click(cx, &m.view, p);
        wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
    };
    // The line of the user's own: its ends in mm, or none.
    let known: Vec<_> = clip_draft(cx, &m).sketch.entities().map(|e| e.id).collect();
    let line = |cx: &mut TestAppContext| {
        let d = clip_draft(cx, &m);
        let new = d.sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line && !known.contains(&e.id))?;
        Some(line_ends(&d.sketch, new.id).map(|p| p * 1e3))
    };
    let (from, to) = ([26.0, -14.0, 0.0], [37.0, -21.0, 0.0]);
    let there = |l: Option<[DVec2; 2]>| l.is_some_and(|[a, b]| a.distance(DVec2::new(from[0], from[1])) < 0.12 && b.distance(DVec2::new(to[0], to[1])) < 0.12);
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.activate_tool(Tool::Line, w, cx))).unwrap();
    click(cx, from);
    set_in_variable_table(cx, &m, "angle", "120 deg");
    draft_as_drawn(cx, &m, "a line half drawn");
    click(cx, to);
    keys(cx, m.window, &["escape", "escape"]);
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
    let drawn = line(cx);
    assert!(there(drawn), "the half drawn line goes on from its first click: {drawn:?}");
    assert_eq!(steps(cx), (true, false), "the line is a step");

    let small = clip.curves(&clip_draft(cx, &m).sketch)[0].2;
    click(cx, small);
    let selected = |cx: &mut TestAppContext| cx.update(|cx| m.view.read(cx).sketch.as_ref().unwrap().selection.to_vec());
    assert_eq!(selected(cx), [clip.small]);
    set_in_variable_table(cx, &m, "angle", "90 deg");
    draft_as_drawn(cx, &m, "a line unsaved");
    assert_eq!((selected(cx), there(line(cx)), steps(cx)), (vec![clip.small], true, (true, false)), "the selected arc, the line and its step stay");

    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.open_dim_edit(clip.tick_length, w, cx))).unwrap();
    draw(cx, m.window);
    let field = |cx: &mut TestAppContext| cx.update(|cx| m.view.read(cx).dim_input.as_ref().map(|(_, st, _)| st.read(cx).value().to_string()));
    let text = field(cx);
    assert!(text.is_some(), "the size field is open");
    set_in_variable_table(cx, &m, "outer_diameter", "60 mm");
    assert_eq!(field(cx), text, "the size field stays open");
    keys(cx, m.window, &["escape"]);
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());

    let undo = |cx: &mut TestAppContext, redo: bool| {
        cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.draft_undo(redo, w, cx))).unwrap();
        wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
        m.pointer.frames(cx, &m.view);
    };
    // Each variable's change is a step of the sketch, in its place among the user's own.
    let variables = |cx: &mut TestAppContext| ["angle", "outer_diameter"].map(|n| cx.update(|cx| super::table_in_edit::value(m.view.read(cx), n)));
    let [first, turned, second] = [150f64, 120.0, 90.0].map(|a| Some((a.to_radians() * 1e6).round() / 1e3));
    let (whole, last) = (variables(cx), line(cx));
    assert_eq!((steps(cx), whole), ((true, false), [second, Some(60.0)]));
    for (what, angle, has_line, can) in [("the diameter", second, true, (true, true)), ("the second angle", turned, true, (true, true)), ("the line", turned, false, (true, true)), ("the first angle", first, false, (false, true))] {
        undo(cx, false);
        draft_as_drawn(cx, &m, what);
        let l = line(cx);
        assert_eq!((variables(cx)[0], if has_line { there(l) } else { l.is_none() }, steps(cx)), (angle, true, can), "Undo takes back {what}: {l:?}");
        assert_ne!(variables(cx)[1], whole[1], "{what}");
    }
    for _ in 0..4 {
        undo(cx, true);
        draft_as_drawn(cx, &m, "redone");
    }
    assert_eq!((variables(cx), line(cx), steps(cx)), (whole, last, (true, false)), "Redo brings all four back");
    clip_is_whole(cx, &m, &clip, &own, None, "redone");
}

/// A value the sketch can't be solved with: the curves, the clicks and the dimensions all stay with the shape shown, and
/// come right with the next value.
#[gpui_kit::test]
fn a_variable_the_open_sketch_cant_be_solved_with_leaves_it_whole(cx: &mut TestAppContext) {
    use noshape_sketch::ConstraintKind as K;
    RENDERING.set(true);
    let (clip, mut data) = Clip::build();
    let sk = &mut data.sketch;
    // A triangle of sides 20, 25 and #outer_diameter: none at 60 mm.
    let [a, b, c] = [[0.05, 0.0], [0.085, 0.0], [0.0643, 0.0140]].map(|p| sk.add_point(DVec2::from_array(p)));
    let sides = [(a, b), (a, c), (c, b)].map(|(p, q)| sk.add_line_between(p, q).unwrap());
    sk.add_constraint(K::Fix { entity: a }).unwrap();
    sk.add_constraint(K::Horizontal { a: sides[0], b: None }).unwrap();
    let base = sk.add_constraint(K::Length { curve: sides[0], value: 0.035 }).unwrap();
    sk.add_constraint(K::Length { curve: sides[1], value: 0.020 }).unwrap();
    sk.add_constraint(K::Length { curve: sides[2], value: 0.025 }).unwrap();
    assert!(sk.solve().is_solved());
    data.dimension_exprs.insert(base.0, noshape_units::ExprValue::new("#outer_diameter"));
    let (m, id) = studio_of_clip(cx, "clip-unsolvable", data);
    open_clip(cx, &m, id);
    let own = clip.own(&clip_draft(cx, &m));
    let failed = |cx: &mut TestAppContext| cx.update(|cx| m.view.read(cx).display.feature_state(id).is_some_and(|s| s.status == noshape_model::display::FeatureStatus::Error));
    assert!(!failed(cx));
    set_in_variable_table(cx, &m, "outer_diameter", "60 mm");
    assert!(failed(cx), "no such triangle");
    clip_is_whole(cx, &m, &clip, &own, None, "unsolvable");
    set_in_variable_table(cx, &m, "outer_diameter", "40 mm");
    assert!(!failed(cx));
    clip_is_whole(cx, &m, &clip, &own, None, "solvable again");
}

/// The same change from a Variable Studio, from a configuration, and by the document's Undo and Redo.
#[gpui_kit::test]
fn a_value_changed_from_elsewhere_takes_the_open_sketch_along(cx: &mut TestAppContext) {
    RENDERING.set(true);
    let (m, clip, id) = clip_studio(cx, "clip-elsewhere");
    let model = cx.update(|cx| m.view.read(cx).doc.clone());
    let mut studio = None;
    cx.update(|cx| {
        model.update(cx, |d, cx| {
            d.edit_document_not_undoable("Insert tab", cx, |doc| {
                let turn = noshape_model::variables::VariableDef {
                    name: "turn".into(),
                    expr: noshape_units::ExprValue::new("150 deg"),
                    kind: Some(noshape_model::variables::VarKind::Angle),
                    description: String::new(),
                    description_expr: false,
                    import: None,
                    other_values: Default::default(),
                };
                let vs = noshape_model::variables::VariableStudio { variables: vec![turn], insert_into_all: true, ..Default::default() };
                studio = Some(doc.add_tab("Variable Studio 1", noshape_model::document::TabContent::VariableStudio(vs)));
            })
        })
    });
    let studio = studio.unwrap();
    set_in_variable_table(cx, &m, "angle", "#turn");
    let (input, second) = cx.update(|cx| {
        m.view.update(cx, |v, cx| {
            let var = v.studio(cx).unwrap().features.iter().find(|f| f.params.text("name") == "outer_diameter").unwrap().id;
            let (mut input, mut second) = (String::new(), None);
            v.edit_config("Configure", cx, |ps| {
                input = noshape_ops::config::add_input(ps, "List");
                second = noshape_ops::config::add_option(ps, &input, "B".into());
                noshape_ops::config::configure_parameter(ps, var, "lengthValue", &input);
                noshape_ops::config::set_configured_text(ps, 0, second.as_ref().unwrap(), "50 mm".into());
            });
            (input, second.unwrap())
        })
    });
    wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
    open_clip(cx, &m, id);
    let own = clip.own(&clip_draft(cx, &m));
    let settled = |cx: &mut TestAppContext| {
        draw(cx, m.window);
        wait_until(cx, m.window, |cx| !m.view.read(cx).ui_busy());
        m.pointer.frames(cx, &m.view);
    };
    let centre = |cx: &mut TestAppContext| {
        let c = clip_draft(cx, &m).sketch.point(clip.centre).unwrap();
        [c.y.atan2(c.x).to_degrees(), c.length() * 1e3].map(|x| (x * 1e6).round() / 1e6)
    };
    cx.update(|cx| {
        model.update(cx, |d, cx| {
            d.edit_tab(studio, "Variable Studio 1 :: Edit #turn", cx, |t| {
                if let noshape_model::document::TabContent::VariableStudio(s) = t {
                    s.variables[0].expr = noshape_units::ExprValue::new("100 deg");
                }
            })
        })
    });
    settled(cx);
    assert_eq!(centre(cx), [100.0, 27.5], "the Variable Studio's value");
    clip_is_whole(cx, &m, &clip, &own, None, "a Variable Studio's");
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.set_config_value(&input, second.clone(), w, cx))).unwrap();
    settled(cx);
    assert_eq!(centre(cx), [100.0, 35.0], "the configuration's value");
    clip_is_whole(cx, &m, &clip, &own, None, "a configuration's");
    set_in_variable_table(cx, &m, "angle", "70 deg");
    assert_eq!(centre(cx), [70.0, 35.0]);
    for (redo, turn) in [(false, 100.0), (true, 70.0)] {
        cx.update(|cx| model.update(cx, |d, cx| if redo { d.redo(cx) } else { d.undo(cx) }));
        settled(cx);
        if cx.update(|cx| m.view.read(cx).sketch.is_none()) {
            open_clip(cx, &m, id);
        }
        assert_eq!(centre(cx), [turn, 35.0], "the document's {}", if redo { "Redo" } else { "Undo" });
        clip_is_whole(cx, &m, &clip, &own, None, if redo { "a variable's Redo" } else { "a variable's Undo" });
    }
}

/// An edge used from an earlier sketch, that sketch's size changed with this one open: the line used, and what is
/// constrained to its end, light where they are drawn.
#[gpui_kit::test]
fn an_edge_used_in_the_open_sketch_moves_with_its_source(cx: &mut TestAppContext) {
    RENDERING.set(true);
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "assignVariable", "params": { "mode": "ASSIGNED", "variableType": "LENGTH", "name": "w", "lengthValue": "40 mm" } },
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "#w", "operationType": "NEW" } }
    ] });
    let (window, view) = part_studio_with(cx, "clip-used", |path| {
        let mut ctx = noshape_ops::Ctx::new();
        noshape_ops::ui_parity::build_start(&mut ctx, path, &start).unwrap();
        let mut call = |tool: &str, args: serde_json::Value| {
            let op = noshape_ops::registry::by_tool_name(tool).unwrap();
            noshape_ops::registry::run(&mut ctx, op, &args).unwrap_or_else(|e| panic!("{tool}: {}", e.to_json())).value
        };
        call("sketch_create", serde_json::json!({ "plane": "plane:front", "name": "Sketch 2" }));
        let top = call("query_entities", serde_json::json!({ "kind": "edges", "near": [20., 0., 40.], "limit": 1 }))["edges"][0]["id"].clone();
        call("sketch_use", serde_json::json!({ "sketch": "Sketch 2", "references": [top] }));
        crate::session::Session::open(path).unwrap()
    });
    let m = matrix_window(cx, window, view);
    let id = cx.update(|cx| m.view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Sketch 2").unwrap().id);
    open_clip(cx, &m, id);
    let height = |cx: &mut TestAppContext| {
        let sk = draft_as_drawn(cx, &m, "the used edge");
        let line = sk.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line).unwrap().id;
        (line_ends(&sk, line).map(|p| (p.y * 1e6).round() / 1e3), line)
    };
    assert_eq!(height(cx).0, [40.0, 40.0]);
    set_in_variable_table(cx, &m, "w", "25 mm");
    let (at, line) = height(cx);
    assert_eq!(at, [25.0, 25.0]);
    let p = m.screen(cx, [14.0, 0.0, 25.0]);
    m.pointer.move_to(cx, &m.view, p);
    let draft = clip_draft(cx, &m);
    assert_eq!(line_ends(&draft.sketch, line).map(|p| (p.y * 1e6).round() / 1e3), [25.0, 25.0], "the draft's own line");
    assert_eq!(cx.update(|cx| m.view.read(cx).sketch.as_ref().and_then(|ed| ed.hover)), Some(line), "the used line lights at its new place");
}
