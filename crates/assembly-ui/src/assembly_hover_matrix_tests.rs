//! The hover × selection look matrix in an assembly (user 11-21, qa batch 4; live/psui/hover-matrix-1121 as2): one
//! instance of the 40 × 30 × 20 mm block with its Part Studio's Mate connector 1 on the corner (40, 30, 20), seen along
//! (-0.433, 0.75, -0.5) at 0.0506 mm/px (live after `f`), device pixel ratio 1, 80 px crops centred on the target.

use super::AssemblyView;
use super::feel_tests::{at_window, draw, frames, gpu_pointer, move_to, settle, wait_until};
use crate::assembly_scene::OverlayPick;
use crate::doc_model::DocModel;
use crate::gpu::Gpu;
use crate::scene_builder::PickKind;
use glam::{DVec2, DVec3};
use gpui_kit::{AnyWindowHandle, AppContext as _, Bounds, Entity, Modifiers, Point, TestAppContext, WindowBounds, WindowOptions, px, size};

const VERTEX: [f64; 3] = [40., 0., 20.];
const EDGE: [f64; 3] = [10., 0., 20.];
const MID: [f64; 3] = [20., 0., 20.];
const FACE: [f64; 3] = [12., 12., 20.];
const MC: [f64; 3] = [40., 30., 20.];
/// "Another selected": the right face.
const OTHER: [f64; 3] = [40., 15., 10.];

// All of the matrix again, in a process of its own, in the look this one doesn't show.
#[test]
fn the_matrix_in_the_other_look() {
    noshape_ui_test_support::run_module_in_the_other_look(module_path!(), "the_matrix_in_the_other_look");
}

/// Whether the new look is on the screen: every test here runs in both ([`the_matrix_in_the_other_look`]).
fn new() -> bool {
    noshape_scene::view_look::new_look()
}

fn by_look<T>(classic: T, new_look: T) -> T {
    if new() { new_look } else { classic }
}

struct Matrix {
    window: AnyWindowHandle,
    view: Entity<AssemblyView>,
}

/// Live's camera: orthographic, looking along (-0.433, 0.75, -0.5), 0.0506 mm per px.
fn live_camera(height_px: f64) -> noshape_render::Camera {
    take_camera([20., 15., 10.], 0.0506, height_px)
}

/// A take's camera (live's iso direction): its target (mm) and mm per px.
fn take_camera(target_mm: [f64; 3], mm_per_px: f64, height_px: f64) -> noshape_render::Camera {
    let mut cam = noshape_render::Camera::default();
    let forward = DVec3::new(-0.433, 0.75, -0.5).normalize();
    let up = (DVec3::Z - forward * DVec3::Z.dot(forward)).normalize();
    cam.rotation = noshape_render::Camera::look_rotation(forward, up);
    cam.target = DVec3::from(target_mm) * 1e-3;
    cam.projection = noshape_render::Projection::Orthographic;
    cam.distance = mm_per_px * 1e-3 * height_px / (2.0 * (cam.fov_y * 0.5).tan());
    cam
}

/// A ui-parity start by name (tests/ui-parity/starts.json).
fn named_start(name: &str) -> serde_json::Value {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../tests/ui-parity/starts.json")).unwrap();
    starts[name].clone()
}

/// qa's hm-asm start (the block, Sketch 2, Mate connector 1 on its corner, the part in the assembly) in a test window.
fn matrix(cx: &mut TestAppContext, name: &str) -> Matrix {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "20 mm", "operationType": "NEW" } },
        { "type": "mateConnector", "name": "Mate connector 1", "params": { "originQuery": ["vertex through [40, 30, 20]"] } }
    ], "assembly": { "instances": [{ "part": "Part 1" }] } });
    matrix_of(cx, name, &start, live_camera)
}

/// A start in a test window, seen through `camera` (given the viewport's height in px).
fn matrix_of(cx: &mut TestAppContext, name: &str, start: &serde_json::Value, camera: impl Fn(f64) -> noshape_render::Camera) -> Matrix {
    cx.update(gpui_kit::init);
    // A dialog stands in its place at once. (It slides in by the real clock: a slow host clicked it on its way.)
    cx.update(|cx| cx.set_reduce_motion(true));
    crate::assembly_hooks::register_for_tests();
    let dir = noshape_ui_test_support::test_dir(&format!("noshape-asm-matrix-{name}"));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("hm.noshape");
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
    noshape_ops::ui_parity::build_start(&mut noshape_ops::Ctx::new(), &path, start).unwrap();
    matrix_at(cx, &path, start, camera)
}

/// The start built at `path` in a test window, seen through `camera`, once it has the start's instance count of
/// occurrences.
fn matrix_at(cx: &mut TestAppContext, path: &std::path::Path, start: &serde_json::Value, camera: impl Fn(f64) -> noshape_render::Camera) -> Matrix {
    noshape_ui_test_support::show_the_other_look(crate::theme::set_dark);
    let session = crate::session::Session::open(path).unwrap();
    let tab = session.doc.tabs.iter().find(|t| t.name.ends_with(" asm")).expect("the start's assembly").id;
    let gpu = Gpu::headless_rendering().unwrap();
    let (window, view) = cx.update(|cx| {
        let doc = cx.new(|_| DocModel::new(session));
        // (The new look's list takes more of the window: its view as wide as Classic's.)
        let bounds = Bounds { origin: Point::default(), size: size(px(by_look(1200., 1400.)), px(800.)) };
        let mut view = None;
        let (w, _) = gpui_kit::open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, cx, |window, cx| {
            let v = cx.new(|cx| super::ui_tests::test_view(doc, tab, gpu, window, cx));
            view = Some(v.clone());
            let front: gpui_kit::AnyView = cx.new(|_| gpui_kit::EmptyView).into();
            cx.new(|_| super::ui_tests::FrontHost { view: v, front })
        })
        .unwrap();
        (w, view.unwrap())
    });
    cx.update_window(window, |_, w, _| w.set_scale_factor(1.0)).unwrap();
    draw(cx, window);
    let instances = start["assembly"]["instances"].as_array().map_or(1, |a| a.len());
    wait_until(cx, window, &view, |v, _| v.built.is_some() && v.result.occurrences.len() == instances);
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            v.viewport.update(cx, |vp, cx| {
                vp.camera = camera(vp.size().y);
                vp.request_frame(cx);
            });
            v.refresh_scene(false, cx);
        })
    })
    .unwrap();
    frames(cx, window, &view);
    Matrix { window, view }
}

impl Matrix {
    fn screen(&self, cx: &mut TestAppContext, mm: [f64; 3]) -> DVec2 {
        cx.update(|cx| self.view.read(cx).viewport.read(cx).project(DVec3::from(mm) * 1e-3).expect("on screen")).round()
    }

    fn park(&self, cx: &mut TestAppContext) {
        move_to(cx, self.window, &self.view, DVec2::new(30.0, 30.0));
    }

    /// The pointer on `p`, resting there as live's 1.2 s.
    fn hover(&self, cx: &mut TestAppContext, p: DVec2) {
        move_to(cx, self.window, &self.view, p + DVec2::new(0.0, 6.0));
        move_to(cx, self.window, &self.view, p);
        std::thread::sleep(std::time::Duration::from_millis(120));
        settle(cx, self.window, &self.view);
    }

    fn click(&self, cx: &mut TestAppContext, p: DVec2) {
        self.hover(cx, p);
        let w = at_window(cx, &self.view, p);
        gpui_kit::VisualTestContext::from_window(self.window, cx).simulate_click(w, Modifiers::default());
        wait_until(cx, self.window, &self.view, |v, _| !v.ui.entity_sel.is_empty() || !v.selected.is_empty());
        settle(cx, self.window, &self.view);
    }

    /// A plain click at `p`, the pointer already there.
    fn click_at(&self, cx: &mut TestAppContext, p: DVec2) {
        let w = at_window(cx, &self.view, p);
        gpui_kit::VisualTestContext::from_window(self.window, cx).simulate_click(w, Modifiers::default());
        settle(cx, self.window, &self.view);
    }

    /// The frame as drawn now, 80 × 80 px centred on `at` (row-major RGB).
    fn crop(&self, cx: &mut TestAppContext, at: DVec2) -> Vec<[u8; 3]> {
        let (w, h, f) = self.frame(cx);
        let (x0, y0) = (at.x as i32 - 40, at.y as i32 - 40);
        let mut out = Vec::with_capacity(6400);
        for y in y0..y0 + 80 {
            for x in x0..x0 + 80 {
                out.push(f[(y.clamp(0, h - 1) * w + x.clamp(0, w - 1)) as usize]);
            }
        }
        out
    }

    /// The whole frame as drawn now (the scene and its screen-size glyphs): width, height and its row-major RGB.
    fn frame(&self, cx: &mut TestAppContext) -> (i32, i32, Vec<[u8; 3]>) {
        frames(cx, self.window, &self.view);
        let (scene, camera, style, size, geometry) = cx.update(|cx| {
            let v = self.view.read(cx);
            let vp = v.viewport.read(cx);
            let (_, scene, camera, style) = vp.print_source();
            (scene, camera, style, vp.size(), v.ui.camera_geometry.clone())
        });
        let (w, h) = (size.x as u32, size.y as u32);
        let mut r = noshape_render::Renderer::new().expect("a renderer");
        let view = noshape_render::camera_geometry::View { camera, size };
        let mut scene = (*scene).clone();
        let up = r.uploader();
        scene.instances.extend(geometry.iter().flat_map(|g| g.build(&view, &up)));
        let f = r.render(noshape_render::RenderParams { scene: &scene, camera: &camera, width: w, height: h, device_pixel_ratio: 1.0, style: &style, pick: false }).expect("a frame");
        (f.width as i32, f.height as i32, f.bgra.as_chunks::<4>().0.iter().map(|p| [p[2], p[1], p[0]]).collect())
    }
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    Hovered,
    Selected,
    SelectedHovered,
    HoveredOtherSelected,
}

/// A cell drawn: the crop round `target` in `state` (qa's gen-as.py steps).
fn cell(cx: &mut TestAppContext, name: &str, target: [f64; 3], state: State) -> Vec<[u8; 3]> {
    let m = matrix(cx, name);
    let p = m.screen(cx, target);
    match state {
        State::Hovered => {
            m.park(cx);
            m.hover(cx, p);
        }
        State::Selected | State::SelectedHovered => {
            m.click(cx, p);
            m.park(cx);
            if state == State::SelectedHovered {
                m.hover(cx, p);
            }
        }
        State::HoveredOtherSelected => {
            let other = m.screen(cx, OTHER);
            m.click(cx, other);
            m.park(cx);
            m.hover(cx, p);
        }
    }
    let crop = m.crop(cx, p);
    dump(name, &crop);
    crop
}

/// A fixed instance has no move manipulator, so its face selected and hovered only preselects: no ring, white or blue
/// (live hover-matrix-1211, 3 takes).
#[gpui::test]
fn fixed_face_selected_hovered(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "20 mm", "operationType": "NEW" } }
    ], "assembly": { "instances": [{ "part": "Part 1", "fixed": true }] } });
    let m = matrix_of(cx, "fixed-face-selected-hovered", &start, live_camera);
    let p = m.screen(cx, FACE);
    m.click(cx, p);
    m.park(cx);
    m.hover(cx, p);
    let c = m.crop(cx, p);
    dump("fixed_face_selected_hovered", &c);
    assert!(shows(&c, 0xe5a222, 3.0) && !white_ring(&c) && !blue_ring(&c), "the face selected, no ring");
}

/// Writes a crop as a binary PPM (comparisons against live's crops; NOSHAPE_HOVER_MATRIX_DUMP names the folder).
fn dump(name: &str, crop: &[[u8; 3]]) {
    let Ok(dir) = std::env::var("NOSHAPE_HOVER_MATRIX_DUMP") else { return };
    let mut bytes = b"P6\n80 80\n255\n".to_vec();
    bytes.extend(crop.iter().flatten());
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(std::path::Path::new(&dir).join(format!("as-{name}.ppm")), bytes);
}

/// The crop's pixels from `r0` to `r1` px off its centre (the pointer's hotspot).
fn between(crop: &[[u8; 3]], r0: f64, r1: f64) -> impl Iterator<Item = [u8; 3]> + '_ {
    crop.iter().enumerate().filter(move |(i, _)| (r0..=r1).contains(&DVec2::new((i % 80) as f64 - 40.0, (i / 80) as f64 - 40.0).length())).map(|(_, c)| *c)
}

/// Live's colour as the look on the screen has it: live's own in Classic, the theme's in the new look.
fn themed(rgb: u32) -> u32 {
    if !new() {
        return rgb;
    }
    let v = noshape_scene::palette::view();
    let (lit, mate) = (&v.highlight, &v.mate);
    let color = match rgb {
        0xffc685 | 0xf6c285 | 0xf8c58a => lit.hover,
        0xffa90a | 0xf6a612 | 0xffc04c | 0xffc20e => lit.selected,
        0xe5a222 | 0xe5b826 => lit.selected_fill,
        0xffa033 => lit.part_of_selected,
        0xe2ba70 | 0xefc77d | 0xf0d090 => lit.part_of_connector,
        0xfbc116 => lit.mate_pick,
        0xffdfa5 => lit.ghost,
        0xffd8ac => v.point.hover.center,
        // The move manipulator's centre: its see-through white, and lit its middle and its rims.
        0xf5f5f6 => v.handle.idle.middle.with_alpha(0.88).over(v.handle.idle.outline),
        0x99b2da | 0x85a3d0 | 0x6087bd => v.handle.hovered.middle,
        0x3a6ba8 => v.handle.hovered.outline,
        // A mate connector's disc past its part, over the page.
        0xffe79f => lit.hover_fill.with_alpha(0.4).over(v.background),
        0xffe187 => lit.selected_fill.with_alpha(0.5).over(v.background),
        0x0101d0 => v.axis.z,
        0xffffff => mate.point_paper,
        0xd8d7c1 => mate.selected,
        0xe2ce8a => mate.hover_on_selected,
        0xffac12 => mate.origin,
        0xffc417 => mate.origin_picked,
        _ => panic!("#{rgb:06x} has no colour of the theme's"),
    };
    color.hex()
}

/// Whether `c` is live's colour `rgb` (within `tol` per channel), as the look on the screen has it.
fn close(c: [u8; 3], rgb: u32, tol: i32) -> bool {
    near_rgb(c, themed(rgb), tol)
}

fn near_rgb(c: [u8; 3], rgb: u32, tol: i32) -> bool {
    let w = [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8];
    c.iter().zip(w).all(|(a, b)| (*a as i32 - b as i32).abs() <= tol)
}

/// Whether a colour of live's (within 24 per channel) is drawn within `r` px of the target.
fn shows(crop: &[[u8; 3]], rgb: u32, r: f64) -> bool {
    between(crop, 0.0, r).any(|c| close(c, rgb, 24))
}

/// Whether none of a colour of live's is drawn within `r` px of the target. In the new look a mark's soft side passes near
/// the other marks' colours on its way to the part, so there only the colour itself counts: a lit mark is solid.
fn lacks(crop: &[[u8; 3]], rgb: u32, r: f64) -> bool {
    !between(crop, 0.0, r).any(|c| close(c, rgb, by_look(24, 3)))
}

/// A dark line's pixel: near black, or the new look's softer grey.
fn is_line(c: [u8; 3]) -> bool {
    let (min, max) = (c.iter().min().unwrap(), c.iter().max().unwrap());
    if new() { *max < 150 && max - min < 30 } else { *max < 60 }
}

/// A pixel of the origin's lit disc or its ring (dark in the new look): far more red than blue.
fn warm(c: [u8; 3]) -> bool {
    c[0] > by_look(140, 100) && i32::from(c[0]) - i32::from(c[2]) > 60
}

/// The move manipulator's centre as live's: a ring (~12 to ~18 px across) whose middle shows `rgb` near white (its
/// core), and nothing near white or the hover blue inside it (the pick shows through; the part's light blue #8cb9d4
/// is no hover blue).
fn white_ring(crop: &[[u8; 3]]) -> bool {
    // (The new look's part is a light grey, 4 to 17 off the ring's white.)
    between(crop, 6.0, 8.0).any(|c| close(c, 0xf5f5f6, by_look(16, 3))) && !between(crop, 0.0, 4.0).any(|c| close(c, 0xf5f5f6, by_look(30, 3)) || close(c, 0x6087bd, 12))
}

/// The centre hovered: the same ring blue (#6087bd..#85a3d0), its middle still showing the pick.
fn blue_ring(crop: &[[u8; 3]]) -> bool {
    between(crop, 6.0, 8.0).any(|c| close(c, 0x85a3d0, 24))
        && !between(crop, 5.5, 9.0).any(|c| near_rgb(c, 0x3e94ff, 30) || close(c, 0xf5f5f6, by_look(16, 3)))
        && !between(crop, 0.0, 4.0).any(|c| close(c, 0xf5f5f6, by_look(30, 3)) || close(c, 0x6087bd, 12))
}

macro_rules! cells {
    () => {};
    ($name:ident: $target:expr, $state:expr => |$crop:ident| $check:block $($rest:tt)*) => {
        #[gpui::test]
        fn $name(cx: &mut TestAppContext) {
            let Some(_gpu) = gpu_pointer() else { return };
            let $crop = cell(cx, stringify!($name), $target, $state);
            $check
        }
        cells! { $($rest)* }
    };
}

cells! {
    // A vertex: the Part Studio's ~11 px see-through disc (#f0c28c..#f8c58a); selected #f9a912 inside the move
    // manipulator's hollow ring, which turns blue under the pointer.
    vertex_hovered: VERTEX, State::Hovered => |c| {
        assert!(shows(&c, 0xf6c285, 5.0) && between(&c, 3.5, 5.5).any(|p| close(p, 0xf6c285, 24)), "an 11 px disc");
    }
    vertex_selected: VERTEX, State::Selected => |c| {
        assert!(shows(&c, 0xf6a612, 4.0) && white_ring(&c));
    }
    vertex_selected_hovered: VERTEX, State::SelectedHovered => |c| {
        assert!(shows(&c, 0xf6a612, 4.0) && blue_ring(&c));
    }
    vertex_hovered_other_selected: VERTEX, State::HoveredOtherSelected => |c| {
        assert!(shows(&c, 0xf6c285, 5.0));
    }
    // An edge: the 5 px #ffc685 band; selected #ffa90a through the ring.
    edge_hovered: EDGE, State::Hovered => |c| {
        assert!(shows(&c, 0xffc685, 3.0) && lacks(&c, 0xffa90a, 3.0));
    }
    edge_selected: EDGE, State::Selected => |c| {
        assert!(shows(&c, 0xffa90a, 3.0) && white_ring(&c));
    }
    edge_selected_hovered: EDGE, State::SelectedHovered => |c| {
        assert!(shows(&c, 0xffa90a, 3.0) && blue_ring(&c));
    }
    edge_hovered_other_selected: EDGE, State::HoveredOtherSelected => |c| {
        assert!(shows(&c, 0xffc685, 3.0));
    }
    // The edge's midpoint: the edge band only, no midpoint marker in an assembly.
    mid_hovered: MID, State::Hovered => |c| {
        assert!(shows(&c, 0xffc685, 3.0) && lacks(&c, 0xffd8ac, 2.0));
    }
    mid_selected: MID, State::Selected => |c| {
        assert!(shows(&c, 0xffa90a, 3.0) && white_ring(&c));
    }
    mid_selected_hovered: MID, State::SelectedHovered => |c| {
        assert!(shows(&c, 0xffa90a, 3.0) && blue_ring(&c));
    }
    mid_hovered_other_selected: MID, State::HoveredOtherSelected => |c| {
        assert!(shows(&c, 0xffc685, 3.0) && lacks(&c, 0xffd8ac, 2.0));
    }
    // A face: no change inside it hovered; selected #e5a222 through the ring.
    face_hovered: FACE, State::Hovered => |c| {
        assert!(lacks(&c, 0xffc685, 12.0) && lacks(&c, 0xe5a222, 12.0));
    }
    face_selected: FACE, State::Selected => |c| {
        assert!(shows(&c, 0xe5a222, 3.0) && white_ring(&c));
    }
    face_selected_hovered: FACE, State::SelectedHovered => |c| {
        assert!(shows(&c, 0xe5a222, 3.0) && blue_ring(&c));
    }
    face_hovered_other_selected: FACE, State::HoveredOtherSelected => |c| {
        assert!(lacks(&c, 0xffc685, 12.0) && lacks(&c, 0xe5a222, 12.0));
    }
    // The part's own Mate connector 1: drawn at rest, hovered its disc #ffe79f, selected #ffe187 with the ring; either
    // way its part outlined in tan (#dab46b..#e9c177), not the hover's #ffc20e (qa FEEL-ASM-MC-LOOK).
    mc_hovered: MC, State::Hovered => |c| {
        assert!(shows(&c, 0xffe79f, 14.0) && shows(&c, 0xe2ba70, 40.0) && lacks(&c, by_look(0xffc20e, 0xffc685), 40.0));
    }
    mc_selected: MC, State::Selected => |c| {
        assert!(shows(&c, 0xffe187, 14.0) && between(&c, 6.0, 8.0).any(|p| close(p, 0xf5f5f6, by_look(16, 3))) && shows(&c, 0xe2ba70, 40.0));
    }
    // Hovered, the move ring over it stays one #6087bd with the connector's own blue in its middle (live
    // as-mc-selhover: 144 px of #0101d0; qa 7e58aaae8: the edge's #3a6ba8 rims had covered it, 245 px).
    mc_selected_hovered: MC, State::SelectedHovered => |c| {
        let ring = between(&c, 6.0, 8.0).filter(|p| close(*p, 0x6087bd, 16)).count();
        let (rims, connector) = (c.iter().filter(|p| close(**p, 0x3a6ba8, 8)).count(), c.iter().filter(|p| close(**p, 0x0101d0, 30)).count());
        assert!(shows(&c, 0xffe187, 14.0), "the selected connector's disc");
        // Ours 60 ring px, 0 rim px, 58 connector px; with the edge's ring 0 ring px.
        assert!(ring >= 30 && rims < 10 && connector >= 40, "{ring} ring px, {rims} rim px, {connector} connector px");
    }
    mc_hovered_other_selected: MC, State::HoveredOtherSelected => |c| {
        // No selected instance's #ffa033 band (as the silhouette test measures it: a blended pixel where the
        // other's #ffa90a meets the disc is no band; the new look's disc lets more of them through, its band is solid).
        let band = between(&c, 0.0, 40.0).filter(|p| close(*p, 0xffa033, by_look(12, 3))).count();
        assert!(shows(&c, 0xffe79f, 14.0) && band < 2, "{band} band px");
    }
}

/// Live triad-depth-1122 e1 (qa FEEL-ASM-MANIPULATOR-RING): a selected edge's #ffa90a band draws over the move
/// manipulator, hiding the X shaft that lies along the edge (no shaft core on the edge's line past the centre ring:
/// before, the shaft's white and grey strokes ran over the band).
#[gpui::test]
fn edge_band_over_triad(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix(cx, "edge_band_over_triad");
    let p = m.screen(cx, EDGE);
    m.click(cx, p);
    m.park(cx);
    let along = (m.screen(cx, [EDGE[0] + 5.0, EDGE[1], EDGE[2]]) - p).normalize();
    let crop = m.crop(cx, p);
    dump("edge_band_over_triad", &crop);
    let at = |d: f64| crop[((40.0 + along.y * d).round() as usize) * 80 + (40.0 + along.x * d).round() as usize];
    let line: Vec<[u8; 3]> = (11..36).flat_map(|d| [at(d as f64), at(-(d as f64))]).collect();
    // The band's 78 % core lets the shaft's white tint it, as live's (246,179,54); the shaft's own white never shows.
    // (The new look's band is solid.)
    let band = |c: [u8; 3]| if new() { close(c, 0xffa90a, 24) } else { c[0] >= 190 && c[2] <= 70 && !near_rgb(c, 0xf7f7f8, 40) };
    assert!(line.iter().all(|c| band(*c)), "the band along the edge, over the shaft: {line:?}");
}

/// Live as2-edge-selhover_f (qa FEEL-ASM-RING-OVER-BAND): the hovered centre ring lies over the selected edge's band,
/// its blue where it crosses the edge (before, the band ran over it in orange).
#[gpui::test]
fn hovered_centre_ring_over_band(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix(cx, "hovered_centre_ring_over_band");
    let p = m.screen(cx, EDGE);
    m.click(cx, p);
    m.hover(cx, p);
    let along = (m.screen(cx, [EDGE[0] + 5.0, EDGE[1], EDGE[2]]) - p).normalize();
    let crop = m.crop(cx, p);
    dump("hovered_centre_ring_over_band", &crop);
    let at = |d: f64| crop[((40.0 + along.y * d).round() as usize) * 80 + (40.0 + along.x * d).round() as usize];
    let ring: Vec<[u8; 3]> = [-8.0, -7.0, -6.0, 6.0, 7.0, 8.0].into_iter().map(at).collect();
    let blue = |cs: &[[u8; 3]]| cs.iter().any(|c| c[2] > c[0] + 40);
    assert!(blue(&ring[..3]) && blue(&ring[3..]), "the blue ring over the band on both sides: {ring:?}");
    // A hollow blue stroke as live's (qa FEEL-ASM-MOVE-RING-RIMS): #3a6ba8 rims round a #99b2da core (live 17 / 16 px
    // within 8 in this crop, ours 120 / 16: our rims less blended at their edges; before, one flat #6087bd).
    let (rims, core) = (crop.iter().filter(|c| close(**c, 0x3a6ba8, 8)).count(), crop.iter().filter(|c| close(**c, 0x99b2da, 8)).count());
    assert!(rims >= 10 && core >= 10, "{rims} rim px, {core} core px (live 17 / 16)");
}

/// Live triad-depth-1122 t1 (hover matrix batch 4: "#ffa033 once selected"): a face selected selects its instance too,
/// the part keeping its own colour inside a 2 px #ffa033 band over its dark silhouette line (here along the right
/// face's back edge); where it runs along the selected face, the face's own #ffa90a boundary (live (255,169,10) ×3 on
/// the top's back edge). Before, no outline and no boundary.
#[gpui::test]
fn entity_selected_instance_outlined(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix(cx, "entity_selected_instance_outlined");
    let side = m.screen(cx, [40., 30., 10.]);
    let back = m.screen(cx, [20., 30., 20.]);
    let before = m.crop(cx, side);
    dump("entity_selected_instance_outlined_before", &before);
    assert!(lacks(&before, 0xffa033, 3.0) && between(&before, 0.0, 3.0).any(is_line), "no outline at rest, the dark silhouette line");
    let p = m.screen(cx, FACE);
    m.click(cx, p);
    m.park(cx);
    let crop = m.crop(cx, side);
    dump("entity_selected_instance_outlined", &crop);
    assert!(between(&crop, 0.0, 3.0).filter(|c| close(*c, 0xffa033, 12)).count() >= 2, "the silhouette #ffa033");
    // Over the silhouette line, as live's (255,160,51) ×2 where the dark line was.
    assert!(!between(&crop, 0.0, 3.0).any(is_line), "the dark line under the band");
    assert!(lacks(&crop, 0xffc04c, 3.0), "not a whole part's #ffc04c");
    let crop = m.crop(cx, back);
    dump("entity_selected_instance_outlined_face", &crop);
    assert!(between(&crop, 0.0, 3.0).filter(|c| close(*c, 0xffa90a, 12)).count() >= 2, "the face's boundary over it");
}

/// Live b5-fastened-vertex (qa FEEL-ASM-MATE-VERTEX): Fastened's first field active, the pointer on the corner
/// (40, 0, 20): the vertex's ~11 px light orange disc (#f8c58a) with the white corner mark of the inferred connector
/// over it, no connector glyph (no triad's blue Z, no ring).
#[gpui::test]
fn fastened_vertex_hovered(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix(cx, "fastened-vertex");
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_mate(noshape_model::assembly::MateType::Fastened, w, cx))).unwrap();
    settle(cx, m.window, &m.view);
    let p = m.screen(cx, VERTEX);
    m.park(cx);
    m.hover(cx, p);
    let c = m.crop(cx, p);
    dump("fastened_vertex_hovered", &c);
    let hovered = cx.update(|cx| m.view.read(cx).hover.as_ref().map(|h| (h.kind, h.reference.clone())));
    assert!(matches!(hovered, Some((PickKind::Vertex, _))), "the vertex hovered, from its edge 6 px below (the inference dots never hide a pick): {hovered:?}");
    assert!(cx.update(|cx| m.view.read(cx).infer_choice.is_some()), "the vertex's point chosen");
    assert!(between(&c, 0.0, 1.5).all(|p| close(p, 0xffffff, 16)), "the white corner mark at the vertex");
    assert!([-4, 4].iter().all(|dx| close(c[40 * 80 + (40 + dx) as usize], 0xffffff, 16)), "the mark ~9 px wide, over the disc");
    assert!(between(&c, 4.5, 6.5).any(|p| close(p, 0xf8c58a, 20)), "inside the vertex's light orange disc");
    assert!(!between(&c, 0.0, 30.0).any(|p| if new() { close(p, 0x0101d0, 30) } else { p[2] > 180 && p[0] < 60 && p[1] < 60 }), "no connector triad (its blue Z)");
}

/// Interaction-feel "Combined states in an assembly" (live REQUESTS 07:02 (3) to confirm): with Fastened open, Mate
/// connector 1 takes the hover from its corner's inference dot (its glyph lit, no inferred point); a plain corner infers.
#[gpui::test]
fn combined_hover_mate_connector_in_a_mate_dialog(cx: &mut TestAppContext) {
    let m = matrix(cx, "mc-in-mate");
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_mate(noshape_model::assembly::MateType::Fastened, w, cx))).unwrap();
    let (mc, corner) = (m.screen(cx, MC), m.screen(cx, VERTEX));
    m.park(cx);
    m.hover(cx, mc);
    assert!(cx.update(|cx| m.view.read(cx).hover_overlay.is_some() && m.view.read(cx).infer.is_none()), "the connector's glyph lit, no inference");
    m.hover(cx, corner);
    assert!(cx.update(|cx| m.view.read(cx).infer.is_some()), "a plain corner infers");
}

/// Live depth batch 7 (asm-hover-spline-face, -fillet-face, -spline-fillet-face, -spline-edge, -spline-fillet-edge, each
/// matched by ps125): in an assembly the spline face, Fillet 1's cylinder, Fillet 2's B-spline face, the spline's bottom
/// edge and Fillet 2's tangent edge each preselect alone, the face's boundary (in the frame) or the edge's 5 px band (by the pointer) lit #ffc685.
#[gpui::test]
fn curved_and_spline_entities_hover_alone(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    // Live's view (0.074902 mm/px) zoomed out, so Fillet 1 at x 0 fits the test's smaller viewport.
    let m = matrix_of(cx, "spline-hovers", &named_start("spline-fillet-asm"), |h| take_camera([41.001, 28.927, 7.882], 0.15, h));
    let targets: [(&str, [f64; 3], PickKind); 5] = [
        ("spline face", [52., 15., 10.], PickKind::Face),
        ("Fillet 1's cylinder", [2., 0.536, 10.], PickKind::Face),
        ("Fillet 2's face", [51.414, 15., 19.414], PickKind::Face),
        ("the spline's bottom edge", [52., 15., 0.], PickKind::Edge),
        ("Fillet 2's tangent edge", [52., 15., 18.], PickKind::Edge),
    ];
    let mut seen = Vec::new();
    for (what, at, kind) in targets {
        let p = m.screen(cx, at);
        m.park(cx);
        m.hover(cx, p);
        let hovered = cx.update(|cx| m.view.read(cx).hover.as_ref().map(|h| (h.kind, h.occ, h.reference.clone())));
        let Some((k, occ, r)) = hovered else {
            let size = cx.update(|cx| m.view.read(cx).viewport.read(cx).size());
            panic!("{what}: nothing hovered at {p:?} in a {size:?} viewport")
        };
        assert!(k == kind && occ == 0, "{what}: {k:?} of occurrence {occ} hovered");
        assert!(!seen.contains(&r), "{what}: {r:?} hovered already, by another target");
        // A face's boundary lies outside the crop: count the whole frame's.
        let (lit, place) = if kind == PickKind::Face {
            (m.frame(cx).2.iter().filter(|q| close(**q, 0xffc685, 24)).count(), "frame")
        } else {
            let c = m.crop(cx, p);
            dump(&format!("spline-{}", seen.len()), &c);
            (c.iter().filter(|q| close(**q, 0xffc685, 24)).count(), "crop")
        };
        let others = if kind == PickKind::Face { [0xffc20e, 0xffc368, 0xf0d090].map(|rgb| m.frame(cx).2.iter().filter(|q| near_rgb(**q, rgb, 16)).count()) } else { [0; 3] };
        assert!(lit >= 20, "{what}: {lit} px of #ffc685 in the {place} (#ffc20e / #ffc368 / #f0d090 in the frame: {others:?})");
        seen.push(r);
    }
}

/// Live asm-hover-combined-1126 (2): Fastened, the first pick on a face: its centre dark amber #bf9f2f with the pointer
/// away; the second pick on Part 1's top: that face filled amber #e5b826 beside the moved part.
#[gpui::test]
fn face_picked_in_a_mate_field(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_of(cx, "face-picked", &named_start("two-blocks"), |h| take_camera([36.83, 25.49, 6.34], 0.064755, h));
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_mate(noshape_model::assembly::MateType::Fastened, w, cx))).unwrap();
    settle(cx, m.window, &m.view);
    let first = m.screen(cx, [70., 10., 10.]);
    m.hover(cx, first);
    let w = at_window(cx, &m.view, first);
    gpui_kit::VisualTestContext::from_window(m.window, cx).simulate_click(w, Modifiers::default());
    settle(cx, m.window, &m.view);
    m.park(cx);
    let c = m.crop(cx, first);
    dump("face-picked-1", &c);
    let centre = mean(between(&c, 0.0, 3.0));
    // (In the new look the connector's paper disc lies over the centre: the face beside it.)
    let beside = between(&c, 25.0, 39.0).filter(|q| close(*q, 0xe5b826, 24)).count();
    assert!(if new() { beside >= 1500 } else { near_rgb(centre, 0xbf9f2f, 24) }, "the first pick's centre {centre:?}, live #bf9f2f; {beside} px of the picked fill beside its connector");
    let second = m.screen(cx, [20., 20., 20.]);
    m.hover(cx, second);
    let w = at_window(cx, &m.view, second);
    gpui_kit::VisualTestContext::from_window(m.window, cx).simulate_click(w, Modifiers::default());
    settle(cx, m.window, &m.view);
    m.park(cx);
    let beside = m.screen(cx, [4., 4., 20.]);
    let c = m.crop(cx, beside);
    dump("face-picked-2", &c);
    let fill = mean(between(&c, 0.0, 3.0));
    assert!(close(fill, 0xe5b826, 24), "Part 1's top beside the moved part {fill:?}, live #e5b826");
}

/// Live asm-hover-combined-1126 (3): Fastened open, Mate connector 1 hovered: its part's outline lights (#d0b070 /
/// #f0d090 as the connector's owner edges, ours' #dab46b..#e9c177 tan), as the plain hover's (mc_hovered).
#[gpui::test]
fn mate_connector_hovered_in_a_mate_field(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix(cx, "mc-field-hovered");
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_mate(noshape_model::assembly::MateType::Fastened, w, cx))).unwrap();
    settle(cx, m.window, &m.view);
    let p = m.screen(cx, MC);
    m.park(cx);
    m.hover(cx, p);
    let c = m.crop(cx, p);
    dump("mc_field_hovered", &c);
    let tan = between(&c, 0.0, 40.0).filter(|q| close(*q, 0xe2ba70, 24) || close(*q, 0xf0d090, 16)).count();
    assert!(shows(&c, 0xffe79f, 14.0) || !new() && shows(&c, 0xf0f090, 14.0), "the connector lit");
    assert!(tan >= 10, "{tan} px of its part's lit outline");
}

/// The origin hovered in the view, no dialog open: a 14 px light orange disc under its ring (live asm-hover-matrix-1128
/// s6a: 153 warm px, median #efbf85), none at rest; the same with Part 1 selected (s6e: 157 warm px).
#[gpui::test]
fn origin_hovered_in_the_view_lights_a_disc(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = live_1128(cx, "origin-hovered");
    let p = m.screen(cx, [0., 0., 0.]);
    // (Warm as live counted it: its disc with the ring over it.)
    let disc = |c: &[[u8; 3]]| between(c, 0.0, 10.0).filter(|q| warm(*q)).count();
    m.park(cx);
    let rest = disc(&m.crop(cx, p));
    m.hover(cx, p);
    let lit = disc(&m.crop(cx, p));
    assert!(rest == 0 && (90..=220).contains(&lit), "disc px at rest {rest}, hovered {lit} (live 0, 153)");
    cx.update(|cx| m.view.update(cx, |v, cx| {
        v.selected = v.assembly(cx).and_then(|a| a.instances.iter().find(|i| i.name == "Part 1 <1>").map(|i| vec![i.id])).unwrap_or_default();
        v.refresh_scene(false, cx);
    }));
    // (Part 1's corner is the origin: its selected tint is warm too, so the px the hover changes, as live counted.)
    m.park(cx);
    let parked = m.crop(cx, p);
    m.hover(cx, p);
    let hovered = m.crop(cx, p);
    let other = between(&hovered, 0.0, 10.0).zip(between(&parked, 0.0, 10.0)).filter(|(h, r)| h != r && warm(*h)).count();
    assert!((90..=220).contains(&other), "hovered with Part 1 selected: {other} disc px changed (live 157)");
}

/// The origin clicked in the view, no dialog open: selected, a 14 px orange disc under its ring (live asm-hover-matrix-1128
/// s6c: 163 warm px, the disc #ffac12, centre #b2780c); hovered again it stays as it is (s6d: 0 px); a click on empty
/// space clears it.
#[gpui::test]
fn origin_clicked_in_the_view_is_selected(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = live_1128(cx, "origin-selected");
    let p = m.screen(cx, [0., 0., 0.]);
    let lit_px = |c: &[[u8; 3]]| between(c, 0.0, 10.0).filter(|q| warm(*q)).count();
    let orange = |c: &[[u8; 3]]| between(c, 0.0, 10.0).filter(|q| close(*q, 0xffac12, 16)).count();
    m.park(cx);
    m.hover(cx, p);
    m.click_at(cx, p);
    assert!(cx.update(|cx| m.view.read(cx).ui.origin_selected), "the click selects the origin");
    m.park(cx);
    let selected = m.crop(cx, p);
    dump("origin-selected", &selected);
    let (lit, pure) = (lit_px(&selected), orange(&selected));
    assert!((90..=220).contains(&lit) && pure >= 40, "selected: {lit} warm px, {pure} of #ffac12 (live 163)");
    m.hover(cx, p);
    let again = m.crop(cx, p);
    let moved = between(&selected, 0.0, 12.0).zip(between(&again, 0.0, 12.0)).filter(|(a, b)| a != b).count();
    assert_eq!(moved, 0, "hovered again it is as selected (live s6d)");
    m.click_at(cx, DVec2::new(30.0, 30.0));
    m.park(cx);
    let cleared = lit_px(&m.crop(cx, p));
    assert!(!cx.update(|cx| m.view.read(cx).ui.origin_selected) && cleared == 0, "an empty click clears it ({cleared} warm px)");
}

/// Fastened open, nothing picked, the pointer on the origin (Part 1's corner on it): nothing lit and nothing preselected
/// (live asm-rehover-pick-1129: only the pointer's mark changes, the preselection stays empty, Part 1 doesn't lighten).
#[gpui::test]
fn origin_hovered_in_a_mate_field_lights_nothing(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = live_1128(cx, "origin-field-hovered");
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_mate(noshape_model::assembly::MateType::Fastened, w, cx))).unwrap();
    settle(cx, m.window, &m.view);
    let p = m.screen(cx, [0., 0., 0.]);
    m.park(cx);
    let parked = m.crop(cx, p);
    m.hover(cx, p);
    let hovered = m.crop(cx, p);
    dump("origin-field-hovered", &hovered);
    let changed = parked.iter().zip(&hovered).filter(|(a, b)| (0..3).any(|k| (i32::from(a[k]) - i32::from(b[k])).abs() > 8)).count();
    assert!(changed <= 10, "{changed} px changed round the origin (live: none but the pointer's mark)");
}

/// Fastened open, the origin clicked: "Mate connector of Origin", its disc amber #ffc417 (live asm-hover-matrix-1128
/// s6f: 161 warm px, median #efbc1b, centre #b2890e), the pointer parked away.
#[gpui::test]
fn origin_picked_in_a_mate_field(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = live_1128(cx, "origin-picked");
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_mate(noshape_model::assembly::MateType::Fastened, w, cx))).unwrap();
    settle(cx, m.window, &m.view);
    let p = m.screen(cx, [0., 0., 0.]);
    m.park(cx);
    m.hover(cx, p);
    m.click_at(cx, p);
    let picked = cx.update(|cx| m.view.read(cx).mate.as_ref().is_some_and(|s| s.dialog.read(cx).connectors().iter().any(|c| c.is_origin())));
    assert!(picked, "the click takes the origin");
    m.park(cx);
    let c = m.crop(cx, p);
    dump("origin-picked", &c);
    let amber = between(&c, 0.0, 10.0).filter(|q| close(*q, 0xffc417, 16)).count();
    assert!(amber >= 40, "{amber} px of the picked disc #ffc417 (live 161 warm)");
}

/// Part 2 hidden, then selected (its row clicked): drawn again as a flat pale amber ghost (live asm-hover-matrix-1128
/// s8a: the cylinder #ffdfa5 with #ffc04c edges; s8a0 hidden alone: gone).
#[gpui::test]
fn a_hidden_instance_selected_shows_as_a_ghost(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = live_1128(cx, "hidden-ghost");
    let p2 = cx.update(|cx| {
        let v = m.view.read(cx);
        v.assembly(cx).and_then(|a| a.instances.iter().find(|i| i.name == "Part 2 <1>").map(|i| i.id)).expect("Part 2 <1>")
    });
    cx.update(|cx| m.view.update(cx, |v, cx| v.set_hidden(vec![p2], true, cx)));
    settle(cx, m.window, &m.view);
    m.park(cx);
    let p = m.screen(cx, [70., 15., 20.]);
    let ghost = |c: &[[u8; 3]]| between(c, 0.0, 30.0).filter(|q| close(*q, 0xffdfa5, 10)).count();
    let hidden = ghost(&m.crop(cx, p));
    cx.update(|cx| m.view.update(cx, |v, cx| {
        v.selected = vec![p2];
        v.refresh_scene(false, cx);
    }));
    settle(cx, m.window, &m.view);
    let c = m.crop(cx, p);
    dump("hidden-ghost", &c);
    let shown = ghost(&c);
    assert!(hidden == 0 && shown >= 2000, "#ffdfa5 px hidden {hidden}, selected {shown} (live 0, the whole top)");
}

/// Fastened open, one pick on Part 1, the pointer parked away (live asm-hover-matrix-1128 s3, the crops' pure colours):
/// its top-front edge lit #ffc20e (s3a: 427 warm px, 52 of them pure), its corner #fbc116 (s3b: 102 warm), Mate
/// connector 1 #efc77d (s3c: 208 warm, median #e1be7a).
#[gpui::test]
fn picks_in_a_mate_field_look_as_live(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let mut report = Vec::new();
    for (name, at, rgb, least) in [("edge", [33., 0., 10.], 0xffc20e, 40), ("corner", [40., 0., 10.], 0xfbc116, 20), ("mc", [40., 30., 10.], 0xefc77d, 20)] {
        let m = live_1128(cx, &format!("pick-look-{name}"));
        cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_mate(noshape_model::assembly::MateType::Fastened, w, cx))).unwrap();
        settle(cx, m.window, &m.view);
        let p = m.screen(cx, at);
        m.park(cx);
        m.hover(cx, p);
        m.click_at(cx, p);
        let (picks, what) = cx.update(|cx| m.view.read(cx).mate.as_ref().map_or((0, String::new()), |s| {
            let d = s.dialog.read(cx);
            (d.connectors().len(), format!("{:?}", d.connectors().first().map(|c| &c.reference)))
        }));
        m.park(cx);
        let c = m.crop(cx, p);
        dump(&format!("pick-look-{name}"), &c);
        let pure = between(&c, 0.0, 40.0).filter(|q| close(*q, rgb, 16)).count();
        let mut tones: Vec<([u8; 3], usize)> = Vec::new();
        for q in between(&c, 0.0, 40.0).filter(|q| warm(*q)) {
            let q = q.map(|v| v & 0xf0);
            match tones.iter_mut().find(|(k, _)| *k == q) {
                Some((_, n)) => *n += 1,
                None => tones.push((q, 1)),
            }
        }
        tones.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        tones.truncate(5);
        if picks != 1 || pure < least {
            report.push(format!("{name}: {picks} picks ({what}), {pure} px of #{rgb:06x} (want >= {least}); warm {tones:?}"));
        }
    }
    assert!(report.is_empty(), "{report:#?}");
}

/// Fastened 1 selected: its mated faces filled as a mate dialog's picks (live asm-hover-matrix-1128 s4a: Part 1's top
/// (229,184,38), its boundary #ffc20e), not the selected amber.
#[gpui::test]
fn a_selected_mates_faces_fill_as_picks(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = live_1128(cx, "mate-selected");
    cx.update(|cx| m.view.update(cx, |v, cx| {
        v.selected_mate = v.assembly(cx).and_then(|a| a.mates.iter().find(|x| x.name == "Fastened 1").map(|x| x.id));
        v.refresh_scene(false, cx);
    }));
    settle(cx, m.window, &m.view);
    m.park(cx);
    let p = m.screen(cx, [36., 27., 10.]);
    let c = m.crop(cx, p);
    dump("mate-selected", &c);
    let fill = mean(between(&c, 0.0, 3.0));
    assert!(close(fill, 0xe5b826, 12), "Part 1's top {fill:?}, live (229,184,38)");
}

/// Fastened 1 selected from its row, then its glyph hovered (live asm-matrix-recheck-1128 (2), s4c): the square behind
/// the glyph keeps its size, its colour turning from light grey #d8d7c1 (92 px, no warm) to light warm #e2ce8a (102 px,
/// no grey). Counted between the glyph and the square's edge only: 13 to 15.5 px from the glyph's centre in its plane.
#[gpui::test]
fn a_selected_mates_glyph_hovered_warms_its_square(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let m = live_1128(cx, "mate-glyph-square");
    let at = gpui_kit::VisualTestContext::from_window(m.window, cx).debug_bounds("mate-row Fastened 1").expect("the mate's row").center();
    gpui_kit::VisualTestContext::from_window(m.window, cx).simulate_click(at, Modifiers::default());
    settle(cx, m.window, &m.view);
    m.park(cx);
    settle(cx, m.window, &m.view);
    let (glyph, outer, inner) = cx.update(|cx| {
        let v = m.view.read(cx);
        let id = v.assembly(cx).and_then(|a| a.mates.iter().find(|x| x.name == "Fastened 1").map(|x| x.id)).expect("Fastened 1");
        let ms = v.result.mates.iter().find(|x| x.id == id).expect("Fastened 1 solved");
        let f = ms.frame_b.or(ms.frame_a).expect("the mate's frame");
        let vp = v.viewport.read(cx);
        let o = vp.project(f.origin).expect("on screen");
        let px = 1e-3 / (vp.project(f.origin + vp.camera.right() * 1e-3).expect("on screen") - o).length();
        let quad = |s: f64| [(-s, -s), (s, -s), (s, s), (-s, s)].map(|(a, b)| vp.project(f.origin + f.x() * (a * px) + f.y() * (b * px)).expect("on screen"));
        (o.round(), quad(15.5), quad(13.0))
    });
    let inside = |q: &[DVec2; 4], p: DVec2| {
        let side = |k: usize| (q[(k + 1) % 4] - q[k]).perp_dot(p - q[k]);
        (0..4).all(|k| side(k) >= 0.0) || (0..4).all(|k| side(k) <= 0.0)
    };
    let ring: Vec<usize> = (0..6400)
        .filter(|i| {
            let p = glyph + DVec2::new((i % 80) as f64 - 39.5, (i / 80) as f64 - 39.5);
            inside(&outer, p) && !inside(&inner, p)
        })
        .collect();
    let near = |c: &[[u8; 3]], rgb: u32| ring.iter().filter(|&&i| close(c[i], rgb, 13)).count();
    let parked = m.crop(cx, glyph);
    m.hover(cx, glyph);
    let hovered = m.crop(cx, glyph);
    dump("mate-glyph-square", &hovered);
    assert!(cx.update(|cx| matches!(m.view.read(cx).hover_overlay, Some(OverlayPick::Mate(_)))), "the glyph takes the hover");
    let counts = [near(&parked, 0xd8d7c1), near(&parked, 0xe2ce8a), near(&hovered, 0xd8d7c1), near(&hovered, 0xe2ce8a)];
    assert!(counts[0] >= 40 && counts[1] <= 3 && counts[2] <= 3 && counts[3] >= 40, "(parked grey, parked warm, hovered grey, hovered warm) between the glyph and the square's edge ({} px) {counts:?}; live 92, 0, 0, 102", ring.len());
}

fn mean(px: impl Iterator<Item = [u8; 3]>) -> [u8; 3] {
    let (mut sum, mut n) = ([0u32; 3], 0u32);
    for c in px {
        (0..3).for_each(|i| sum[i] += c[i] as u32);
        n += 1;
    }
    sum.map(|v| (v / n.max(1)) as u8)
}

/// live/psui/asm-hover-matrix-1128's start: Part 1 40 × 30 × 10, Part 2 a Ø16 × 20 cylinder at (70, 15), Part 3
/// 20 × 20 × 5 at (−30, 15), Mate connector 1 on Part 1's corner (40, 30, 10); the assembly: the three, Sub <1> (Part 3
/// and Part 2) moved +60 mm in y, Fastened 1 from Part 3's top to Part 1's.
fn live_1128(cx: &mut TestAppContext, name: &str) -> Matrix {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "circle": [[70, 15], [78, 15]] }] },
        { "type": "extrude", "name": "Extrude 2", "params": { "entities": ["Sketch 2 region 0"], "endBound": "BLIND", "depth": "20 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch 3", "plane": "Top", "shapes": [{ "corner_rectangle": [[-40, 5], [-20, 25]] }] },
        { "type": "extrude", "name": "Extrude 3", "params": { "entities": ["Sketch 3 region 0"], "endBound": "BLIND", "depth": "5 mm", "operationType": "NEW" } },
        { "type": "mateConnector", "name": "Mate connector 1", "params": { "originQuery": ["vertex through [40, 30, 10]"] } }
    ], "assembly": { "instances": [{ "part": "Part 1" }, { "part": "Part 2" }, { "part": "Part 3" }],
        "mates": [{ "type": "Fastened", "name": "Fastened 1", "a": { "instance": "Part 3 <1>", "face": [-30, 15, 5] }, "b": { "instance": "Part 1 <1>", "face": [20, 15, 10] } }] } });
    cx.update(gpui_kit::init);
    crate::assembly_hooks::register_for_tests();
    let dir = noshape_ui_test_support::test_dir(&format!("noshape-asm-matrix-{name}"));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("hm.noshape");
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
    let mut ctx = noshape_ops::Ctx::new();
    noshape_ops::ui_parity::build_start(&mut ctx, &path, &start).unwrap();
    let asm = crate::session::Session::open(&path).unwrap().doc.tabs.iter().find(|t| t.name.ends_with(" asm")).unwrap().name.clone();
    let call = |ctx: &mut noshape_ops::Ctx, tool: &str, args: serde_json::Value| {
        let op = noshape_ops::registry::by_tool_name(tool).unwrap_or_else(|| panic!("no tool {tool}"));
        noshape_ops::registry::run(ctx, op, &args).unwrap_or_else(|e| panic!("{tool}: {e:?}"))
    };
    call(&mut ctx, "tab_create", serde_json::json!({ "kind": "assembly", "name": "Sub" }));
    call(&mut ctx, "assembly_insert", serde_json::json!({ "tab": "Sub", "source": "Part Studio 1", "part": "Part 3" }));
    call(&mut ctx, "assembly_insert", serde_json::json!({ "tab": "Sub", "source": "Part Studio 1", "part": "Part 2" }));
    call(&mut ctx, "assembly_insert", serde_json::json!({ "tab": asm, "source": "Sub" }));
    call(&mut ctx, "assembly_transform", serde_json::json!({ "tab": asm, "instance": "Sub <1>", "translation": [0, 60, 0] }));
    drop(ctx);
    let mut opened = start.clone();
    opened["assembly"]["instances"] = serde_json::json!([1, 2, 3, 4, 5]);
    matrix_at(cx, &path, &opened, |h| take_camera([20., 40., 5.], 0.11, h))
}


/// Live msa436-circle-edges s3: in pin-block-apart, Part 2's top circle clicked, then Part 1's hole rim at (5, 0, 20):
/// the rim's edge is picked (Measure lists "Edge of Part 1 <1>"), not the top face or the hole's wall beside it; also
/// when the click comes as the pointer gets there, its pick not back (the runner's clicks).
/// (Live's 0.0697 mm/px, centred between the parts: its 1673 px view is wider than the 1200 px window.)
#[gpui::test]
fn a_holes_rim_clicked_picks_its_edge(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    for rest in [true, false] {
        let m = matrix_of(cx, &format!("hole-rim-{rest}"), &named_start("pin-block-apart"), |h| take_camera([35., 0., 22.], 0.06966, h));
        for (n, at) in [[65., 0., 30.], [5., 0., 20.]].into_iter().enumerate() {
            let p = m.screen(cx, at);
            if rest {
                m.hover(cx, p);
            } else {
                let w = at_window(cx, &m.view, p);
                gpui_kit::VisualTestContext::from_window(m.window, cx).simulate_mouse_move(w, None, Modifiers::default());
            }
            m.click_at(cx, p);
            let picked = cx.update(|cx| m.view.read(cx).ui.entity_sel.iter().map(|(_, r)| matches!(r, noshape_model::reference::Reference::Edge(_))).collect::<Vec<_>>());
            assert_eq!(picked, vec![true; n + 1], "pick {n} at {at:?} (resting first: {rest}) takes its edge");
        }
    }
}

/// Auto-size fastener on the block with a Ø10 hole (live sc17-auto-size-hole, sc17-auto-size-edge): its top face is
/// refused, stays selected and leaves the size; the hole's rim makes the bolt M8 and selects nothing.
#[gpui::test]
fn auto_size_takes_a_holes_rim_and_refuses_a_flat_face(cx: &mut TestAppContext) {
    use noshape_model::assembly::standard::{CATALOGUE, StandardSpec};
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_of(cx, "auto-size", &named_start("pin-block-apart"), |h| take_camera([35., 0., 22.], 0.06966, h));
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| {
        v.toggle_insert(w, cx);
        let mut spec = StandardSpec::new(CATALOGUE.iter().find(|c| c.name == "Hex head bolt grade A & B ISO 4014").unwrap());
        spec.set_size("M12");
        v.ui.std.spec = Some(spec);
        v.ui.std.auto_size = true;
    })).unwrap();
    settle(cx, m.window, &m.view);
    let click = |cx: &mut TestAppContext, at: [f64; 3]| {
        let p = m.screen(cx, at);
        m.hover(cx, p);
        m.click_at(cx, p);
        cx.update(|cx| {
            let v = m.view.read(cx);
            (v.ui.std.spec.as_ref().unwrap().size.clone(), v.ui.entity_sel.len(), v.message.as_ref().map(|(_, t)| t.clone()).unwrap_or_default())
        })
    };
    let (size, selected, message) = click(cx, [15., -10., 20.]);
    assert!(size == "M12" && selected == 1 && message.starts_with("Selection is not valid for auto-sizing."), "the top face: {size}, {selected} selected, {message}");
    m.view.update(cx, |v, _| v.ui.entity_sel.clear());
    let (size, selected, message) = click(cx, [5., 0., 20.]);
    assert_eq!((size.as_str(), selected, message.as_str()), ("M8", 0, "Component has been sized to M8."), "the hole's rim");
}

/// Live sc17-edge-preselect-insert, -face-preselect-insert: the hole's rim or the face round it selected, then Insert
/// puts the bolt in the hole and leaves nothing selected.
#[gpui::test]
fn a_fastener_inserted_on_a_selected_hole_leaves_nothing_selected(cx: &mut TestAppContext) {
    use noshape_model::assembly::standard::{CATALOGUE, StandardSpec};
    let Some(_gpu) = gpu_pointer() else { return };
    for (what, at) in [("rim", [5., 0., 20.]), ("face", [15., -10., 20.])] {
        let m = matrix_of(cx, &format!("preselect-{what}"), &named_start("pin-block-apart"), |h| take_camera([35., 0., 22.], 0.06966, h));
        let p = m.screen(cx, at);
        m.hover(cx, p);
        m.click_at(cx, p);
        let state = |cx: &mut TestAppContext| cx.update(|cx| {
            let v = m.view.read(cx);
            (v.ui.entity_sel.len(), v.selected.len(), v.assembly(cx).unwrap().instances.len())
        });
        // (Its instance goes along in `selected`.)
        assert_eq!(state(cx), (1, 1, 2), "{what} selected");
        cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| {
            v.toggle_insert(w, cx);
            let mut spec = StandardSpec::new(CATALOGUE.iter().find(|c| c.name == "Hex head bolt grade A & B ISO 4014").unwrap());
            spec.set_size("M10");
            v.ui.std.spec = Some(spec);
            v.std_insert(noshape_ops::assembly::Stack::Plain, cx);
        })).unwrap();
        settle(cx, m.window, &m.view);
        assert_eq!(state(cx), (0, 0, 3), "{what}: inserted, nothing selected");
        // Undo is on at once, before ✓ (sc17-edge-preselect-insert-ok s10), and ✕ takes the bolt and its mate away.
        assert!(cx.update(|cx| m.view.read(cx).history_state(cx).0), "{what}: Undo on");
        cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.cancel_insert(w, cx))).unwrap();
        settle(cx, m.window, &m.view);
        let left = cx.update(|cx| m.view.read(cx).assembly(cx).map(|a| (a.instances.len(), a.mates.len())));
        assert_eq!(left, Some((2, 0)), "{what}: cancelled");
    }
}

/// Live asm-hover-combined-1126 (4) d4b / d4e (live's three parts): Fastened with both picks in and the preview shown
/// (Part 3 moved onto Part 1's top), Part 1's front face hovered: Part 1's edges light (#f0d010 > #f0d070) beside the
/// face's outline and its connector; Part 2's side hovered: its outline lights tan (#505050 > #d0b070).
#[gpui::test]
fn a_mate_previews_other_faces_hover_as_live(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    let block = |name: &str, lo: [i32; 2], hi: [i32; 2], depth: &str, n: usize| {
        [
            serde_json::json!({ "type": "newSketch", "name": format!("Sketch {n}"), "plane": "Top", "shapes": [{ "corner_rectangle": [lo, hi] }] }),
            serde_json::json!({ "type": "extrude", "name": name, "params": { "entities": [format!("Sketch {n} region 0")], "endBound": "BLIND", "depth": depth, "operationType": "NEW" } }),
        ]
    };
    let mut features: Vec<serde_json::Value> = block("Extrude 1", [0, 0], [40, 30], "10 mm", 1).into();
    features.push(serde_json::json!({ "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "circle": [[70, 15], [78, 15]] }] }));
    features.push(serde_json::json!({ "type": "extrude", "name": "Extrude 2", "params": { "entities": ["Sketch 2 region 0"], "endBound": "BLIND", "depth": "20 mm", "operationType": "NEW" } }));
    features.extend(block("Extrude 3", [-40, 5], [-20, 25], "5 mm", 3));
    let start = serde_json::json!({ "units": "mm", "features": features,
        "assembly": { "instances": [{ "part": "Part 1" }, { "part": "Part 2" }, { "part": "Part 3" }] } });
    let m = matrix_of(cx, "preview-hovers", &start, |h| take_camera([19., 15., 8.], 0.13, h));
    cx.update_window(m.window, |_, w, cx| m.view.update(cx, |v, cx| v.start_mate(noshape_model::assembly::MateType::Fastened, w, cx))).unwrap();
    settle(cx, m.window, &m.view);
    for mm in [[-30., 15., 5.], [4., 4., 10.]] {
        let p = m.screen(cx, mm);
        m.hover(cx, p);
        wait_until(cx, m.window, &m.view, |v, _| v.infer.is_some());
        m.click_at(cx, p);
    }
    assert!(cx.update(|cx| m.view.read(cx).mate.as_ref().is_some_and(|mt| mt.dialog.read(cx).connectors_complete())), "both connectors picked");
    // Ours 12-13: d4b 234 px #d0b070 > #f0d090 (live 293) among ~700 lit; d4e ~1100 lit, the triad's blue at its centroid.
    for (cell, mm, occ, least) in [("d4b Part 1 front", [20., 0., 5.], 0, 300), ("d4e Part 2 side", [74., 8.07, 10.], 1, 600)] {
        m.park(cx);
        let (_, _, parked) = m.frame(cx);
        let p = m.screen(cx, mm);
        m.hover(cx, p);
        let hovered = cx.update(|cx| m.view.read(cx).hover.as_ref().map(|h| (h.kind, h.occ)));
        assert_eq!(hovered, Some((PickKind::Face, occ)), "{cell}: its face hovered");
        let (_, _, on) = m.frame(cx);
        // (Live's hover orange is within 40 of the tan.)
        let outline = |c: [u8; 3]| if new() { close(c, 0xffc685, 40) } else { close(c, 0xf0d090, 40) };
        let lit = parked.iter().zip(&on).filter(|(a, b)| !outline(**a) && outline(**b)).count();
        assert!(lit >= least, "{cell}: {lit} px turned tan #f0d090 (its outline lit as live's)");
    }
}
