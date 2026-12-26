//! The flat view of the Sheet metal table and flat view panel (live "qa5 sm"
//! (8), qa5/sm-091, sm-104; dark/dk-973): its own graphics area under the
//! tables. The flat pattern is a shaded solid in the world's XY plane (the
//! reference side up at z 0, as REST's isFlattenedBody), seen from Top; the
//! bend lines are dark centre lines; a View cube without the camera menu;
//! Measure and Analysis tools at the bottom right.

use super::view_cube::{CubeCell, CubeHooks, view_cube};
use crate::gpu::Gpu;
use crate::viewport::{Viewport, ViewportEvent};
use gpui_kit::*;
use noshape_model::display::StudioDisplay;
use noshape_model::reference::Reference;
use noshape_model::sheetmetal::FlatPattern;
use noshape_render::{Drawable, Instance, LineData, LineSegment, Scene, StandardView};
use glam::DVec3;
use std::sync::Arc;

/// What the flat view shows: the pattern, the selected and hovered bends, the hovered joint, the sketches' hash.
type ShownKey = (usize, Option<usize>, Option<usize>, Option<usize>, u64);

/// The bends and joint marked on the flat: the selected bend (`highlight`), the hovered one, and the hovered joint row
/// with its rip's faces.
#[derive(Default)]
pub struct FlatMarks {
    pub highlight: Option<usize>,
    pub hovered: Option<usize>,
    pub joint: Option<(usize, Vec<noshape_kernel::Shape>)>,
}

pub struct FlatView {
    gpu: Gpu,
    pub viewport: Entity<Viewport>,
    cube_hover: Option<CubeCell>,
    cube_origin: Option<Point<Pixels>>,
    /// The pattern shown (by identity) and its highlighted bend: a change
    /// rebuilds the scene.
    shown: Option<ShownKey>,
    /// The hovered joint row's rip: its edges on the flat (live 11-17 sm-feel-1117).
    joint_edges: Vec<(DVec3, DVec3)>,
    /// The pattern shown and its highlighted (table-selected) bend.
    flat: Option<(Arc<FlatPattern>, Option<usize>)>,
    /// The flat's display, its built scene and the overlays (bend lines,
    /// highlights), and the face under the pointer.
    parts: Option<(StudioDisplay, crate::scene_builder::BuiltScene, Vec<Instance>)>,
    hover: Option<Reference>,
    /// The bend line whose zone is under the pointer (live sheetmetal-gaps2: it lights the bend in both views).
    bend_hover: Option<usize>,
    /// Each flat face's side: the reference side (the top, z 0), the back,
    /// or `None` (an edge face); and the side selected.
    sides: Vec<Option<bool>>,
    selected: Option<bool>,
    /// The flat face last clicked or right-clicked (index in the flat's solid, as [`flat_face_name`]): the one
    /// selected and the one New sketch… takes (live 2468).
    picked: Option<usize>,
    /// The bend line selected (index into the pattern's bend lines).
    selected_bend: Option<usize>,
    /// The open sketch's frame on the flat, its name's top-left and in-plane
    /// x / y directions, and the name.
    sketch_frame: Option<SketchFrame>,
    /// While a sketch on the flat is open: the Part Studio's scene to show (the flat, the sketch, its overlays).
    sketch_scene: Option<Arc<Scene>>,
    /// Keep the Top view fitted while the view's size settles (until the
    /// user moves the camera), and the size it was last fitted at.
    pending_fit: bool,
    fit_size: glam::DVec2,
    /// The camera our last fit set (a change from it is the user's).
    fitted: Option<noshape_render::Camera>,
    _sub: Subscription,
}

/// What the flat view asks of its Part Studio.
pub enum FlatViewEvent {
    /// Right-click at this window position: on the flat's face, on a bend
    /// line (or anywhere while one is selected: live request 1605), or not.
    ContextMenu(Point<Pixels>, FlatPick),
    /// The flat's face selected (live request 1605: picking it selects the
    /// model face): its reference side (`true`), its back, or nothing.
    Selected(Option<bool>),
    /// A bend line selected (the model's bend index), or none.
    BendSelected(Option<usize>),
    /// A click inside bend line `n`'s zone, off its centre line (live feel/sheetmetal.json "flatView.select": the bend
    /// selected in both views, its Bends row too).
    BendZone(usize),
    /// The bend (the model's index) whose zone is under the pointer, or none.
    BendHover(Option<usize>),
    /// While a sketch on the flat is open here (live 2468: you sketch inside the flat view): the view's events, for
    /// sketch mode.
    Sketching(ViewportEvent),
}

/// An open sketch's box on the flat (live request 1605: New sketch… on the
/// flat's face shows the plane's frame, named, in the flat view).
#[derive(Clone, Debug, PartialEq)]
pub struct SketchFrame {
    pub corners: [DVec3; 4],
    pub name_at: DVec3,
    pub x: DVec3,
    pub y: DVec3,
    pub name: String,
}

/// What a right-click in the flat view is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlatPick {
    Empty,
    Face,
    Bend(usize),
}

impl EventEmitter<FlatViewEvent> for FlatView {}

impl FlatView {
    pub fn new(gpu: Gpu, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let viewport = cx.new(|cx| Viewport::new(gpu.clone(), window, cx));
        let sub = cx.subscribe(&viewport, |this: &mut Self, _, ev: &ViewportEvent, cx| match ev {
            _ if this.sketch_scene.is_some() && !matches!(ev, ViewportEvent::CameraChanged) => cx.emit(FlatViewEvent::Sketching(ev.clone())),
            // Live (4a): the face under the pointer outlined in the
            // pre-select colour.
            ViewportEvent::Hover(id) => {
                let r = id.and_then(|id| this.parts.as_ref()?.1.picks.get(id).map(|t| t.reference.clone())).filter(|r| matches!(r, Reference::Face(_)));
                if id.is_none() {
                    this.set_bend_hover(None, cx);
                }
                if r != this.hover {
                    this.hover = r;
                    this.compose(false, cx);
                }
            }
            // Live sheetmetal-gaps2: a bend zone (or its tangent line) under the pointer lights that bend in both
            // views, not its table row; the dashed centre line itself lights nothing.
            ViewportEvent::PointerMove { position, .. } => {
                let line = this.bend_zone_at(*position, cx).filter(|_| this.bend_within(*position, 2.0, cx).is_none());
                this.set_bend_hover(line, cx);
            }
            ViewportEvent::ContextMenu { position, pick } => {
                if let Some(i) = pick.and_then(|id| this.face_index(id)) {
                    this.picked = Some(i);
                }
                let o = this.viewport.read(cx).origin();
                let local = glam::DVec2::new(f64::from(f32::from(position.x - o.x)), f64::from(f32::from(position.y - o.y)));
                let what = match (this.bend_at(local, cx).or(this.selected_bend), pick) {
                    (Some(b), _) => FlatPick::Bend(b),
                    (None, Some(_)) => FlatPick::Face,
                    (None, None) => FlatPick::Empty,
                };
                cx.emit(FlatViewEvent::ContextMenu(*position, what));
            }
            ViewportEvent::Click { pick, position, .. } => {
                // A bend line (live: it highlights, the face doesn't), else the face.
                if let Some(b) = this.bend_at(*position, cx) {
                    this.selected_bend = if this.selected_bend == Some(b) { None } else { Some(b) };
                    this.selected = None;
                    this.compose(false, cx);
                    cx.emit(FlatViewEvent::Selected(None));
                    cx.emit(FlatViewEvent::BendSelected(this.selected_bend.and_then(|l| this.bend_of_line(l))));
                    return;
                }
                if this.selected_bend.take().is_some() {
                    cx.emit(FlatViewEvent::BendSelected(None));
                }
                if let Some(line) = this.bend_zone_at(*position, cx) {
                    this.selected = None;
                    this.compose(false, cx);
                    cx.emit(FlatViewEvent::BendZone(line));
                    return;
                }
                let side = pick.and_then(|id| this.face_side(id));
                this.picked = pick.and_then(|id| this.face_index(id)).filter(|_| side.is_some());
                this.select(if side.is_some() && side == this.selected { None } else { side }, cx);
                this.compose(false, cx);
                cx.emit(FlatViewEvent::Selected(this.selected));
            }
            // The user zoomed, panned or turned the flat: keep their view (a
            // resize changes the camera too: the panel settling isn't the user).
            ViewportEvent::CameraChanged if this.fitted.is_some_and(|c| c != this.viewport.read(cx).camera) && this.viewport.read(cx).size() == this.fit_size => this.pending_fit = false,
            _ => {}
        });
        Self { gpu, viewport, cube_hover: None, cube_origin: None, shown: None, joint_edges: Vec::new(), flat: None, parts: None, hover: None, bend_hover: None, sides: Vec::new(), selected: None, picked: None, sketch_scene: None, selected_bend: None, sketch_frame: None, pending_fit: false, fit_size: glam::DVec2::ZERO, fitted: None, _sub: sub }
    }

    /// Show `flat` in `color` (linear RGBA, the part's). The first pattern
    /// fits the Top view; later ones keep the camera (live: editing the
    /// model keeps the flat view's zoom).
    /// `sketches`: the sketches on the flat (live 2468: shown here, not in the main view). `marks`' joint: the hovered
    /// joint row and its rip's faces, outlined where they lie on the flat.
    pub fn show(&mut self, flat: Option<&Arc<FlatPattern>>, color: [f32; 4], marks: FlatMarks, sketches: Vec<noshape_model::display::SketchDisplay>, cx: &mut Context<Self>) {
        let drawn = {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            for s in &sketches {
                (s.feature, s.curves.len(), s.points.len(), s.frame.origin.to_array().map(f64::to_bits)).hash(&mut h);
                for c in &s.curves {
                    c.points.len().hash(&mut h);
                    c.points.first().map(|p| p.map(f32::to_bits)).hash(&mut h);
                }
            }
            h.finish()
        };
        let FlatMarks { highlight, hovered, joint } = marks;
        let key = flat.map(|f| (Arc::as_ptr(f) as usize, highlight, hovered, joint.as_ref().map(|j| j.0), drawn));
        if key == self.shown {
            return;
        }
        self.pending_fit |= self.shown.is_none();
        self.shown = key;
        self.flat = flat.map(|f| (f.clone(), highlight));
        self.joint_edges = flat.zip(joint).map(|(f, (_, faces))| faces.iter().filter_map(|s| f.flat_view_side_edge(s)).collect()).unwrap_or_default();
        self.parts = flat.and_then(|f| flat_parts(f, color, highlight, hovered, &self.joint_edges, sketches, &self.gpu));
        self.sides = flat.and_then(|f| f.flat_view_solid()).map(|s| s.faces().iter().map(|f| f.face_plane().ok().flatten().map(|p| p.unit_normal().z)).map(|z| z.filter(|z| z.abs() > 0.5).map(|z| z > 0.0)).collect()).unwrap_or_default();
        self.hover = None;
        self.compose(true, cx);
        cx.notify();
    }

    /// A sketch on the flat open here: the scene to show instead of the flat's own (`None`: back to it).
    pub fn show_sketch_scene(&mut self, scene: Option<Arc<Scene>>, cx: &mut Context<Self>) {
        let entering = self.sketch_scene.is_none() && scene.is_some();
        let leaving = self.sketch_scene.is_some() && scene.is_none();
        self.sketch_scene = scene;
        match &self.sketch_scene {
            Some(s) => {
                let s = s.clone();
                self.viewport.update(cx, |vp, cx| vp.set_scene(s, entering, cx));
            }
            None if leaving => self.compose(true, cx),
            None => {}
        }
    }

    /// Whether a sketch on the flat is open here.
    pub fn sketching(&self) -> bool {
        self.sketch_scene.is_some()
    }

    /// The open sketch's frame on the flat, or none.
    pub fn show_sketch_frame(&mut self, frame: Option<SketchFrame>, cx: &mut Context<Self>) {
        if frame != self.sketch_frame {
            self.sketch_frame = frame;
            self.compose(false, cx);
        }
    }

    /// The bend line within 5 px of a viewport-local point.
    fn bend_at(&self, p: glam::DVec2, cx: &App) -> Option<usize> {
        self.bend_within(p, 5.0, cx)
    }

    /// The bend line within `tol` px of viewport point `p`, the nearest.
    fn bend_within(&self, p: glam::DVec2, tol: f64, cx: &App) -> Option<usize> {
        let (f, _) = self.flat.as_ref()?;
        let vp = self.viewport.read(cx);
        f.flat_view_bend_lines()
            .iter()
            .enumerate()
            .filter_map(|(i, (a, b))| {
                let (a, b) = (vp.project(*a)?, vp.project(*b)?);
                let t = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-12)).clamp(0.0, 1.0);
                Some((i, (a + (b - a) * t).distance(p)))
            })
            .filter(|x| x.1 <= tol)
            .min_by(|x, y| x.1.total_cmp(&y.1))
            .map(|x| x.0)
    }

    fn set_bend_hover(&mut self, line: Option<usize>, cx: &mut Context<Self>) {
        if line == self.bend_hover {
            return;
        }
        self.bend_hover = line;
        self.compose(false, cx);
        cx.emit(FlatViewEvent::BendHover(line.and_then(|l| self.bend_of_line(l))));
    }

    /// The model's bend (index into its bends) of bend line `line`.
    /// Bend line `line`'s zone on the flat (its developed width across the line), as four points in order.
    fn bend_zone(&self, line: usize) -> Option<[glam::DVec3; 4]> {
        let (f, _) = self.flat.as_ref()?;
        let l = f.bend_lines.get(line)?;
        let n = (l.b - l.a).try_normalize()?.perp() * (l.allowance * 0.5);
        Some([l.a - n, l.b - n, l.b + n, l.a + n].map(|p| f.flat_view_point(p)))
    }

    /// The bend line whose zone holds viewport point `p`.
    fn bend_zone_at(&self, p: glam::DVec2, cx: &App) -> Option<usize> {
        let vp = self.viewport.read(cx);
        let lines = self.flat.as_ref()?.0.bend_lines.len();
        (0..lines).find(|&i| {
            let Some(q) = self.bend_zone(i).and_then(|z| z.iter().map(|c| vp.project(*c)).collect::<Option<Vec<_>>>()) else { return false };
            // Inside the convex quad: on the same side of all four edges.
            let sides: Vec<f64> = (0..4).map(|k| (q[(k + 1) % 4] - q[k]).perp_dot(p - q[k])).collect();
            sides.iter().all(|s| *s >= 0.0) || sides.iter().all(|s| *s <= 0.0)
        })
    }

    /// The viewport point `frac` of the way from bend line `line`'s middle to its zone's edge.
    pub(crate) fn bend_zone_point(&self, line: usize, frac: f64, cx: &App) -> Option<glam::DVec2> {
        let z = self.bend_zone(line)?;
        let mid = (z[0] + z[1] + z[2] + z[3]) * 0.25;
        let edge = (z[2] + z[3]) * 0.5;
        self.viewport.read(cx).project(mid + (edge - mid) * frac)
    }

    /// The bend drawn as hovered (a table row's, or one under the pointer in the flat view).
    #[cfg(test)]
    pub(crate) fn hovered_bend(&self) -> Option<usize> {
        self.shown.and_then(|k| k.2)
    }

    /// The hovered joint's edges on the flat (flat view coordinates).
    #[cfg(test)]
    pub(crate) fn joint_edges(&self) -> &[(DVec3, DVec3)] {
        &self.joint_edges
    }

    pub fn bend_of_line(&self, line: usize) -> Option<usize> {
        self.flat.as_ref()?.0.bend_lines.get(line).map(|l| l.bend)
    }

    /// Bend `bend`'s (first) line.
    pub fn line_of_bend(&self, bend: usize) -> Option<usize> {
        self.flat.as_ref()?.0.bend_lines.iter().position(|l| l.bend == bend)
    }

    /// The selected bend line.
    pub fn selected_bend(&self) -> Option<usize> {
        self.selected_bend
    }

    /// Select bend line `line` (or none), the face unselected.
    pub fn select_bend(&mut self, line: Option<usize>, cx: &mut Context<Self>) {
        self.selected_bend = line;
        self.selected = None;
        self.compose(false, cx);
    }

    /// Align view with vertical axis: the selected bend line upright.
    pub fn align_bend_vertical(&mut self, bend: usize, cx: &mut Context<Self>) {
        let Some((a, b)) = self.flat.as_ref().and_then(|(f, _)| f.flat_view_bend_lines().get(bend).copied()) else { return };
        let Some((fwd, up)) = noshape_scene::camera_ops::align_vertical(&self.viewport.read(cx).camera, (b - a).normalize_or_zero()) else { return };
        self.viewport.update(cx, |vp, cx| vp.animate_to_direction(fwd, up, cx));
    }

    /// The flat face (index in the flat's solid) of a pick id.
    fn face_index(&self, id: u32) -> Option<usize> {
        let r = self.parts.as_ref()?.1.picks.get(id)?.reference.clone();
        let Reference::Face(noshape_model::reference::TopoName::Face { role: noshape_model::reference::Role::New(i), .. }) = r else { return None };
        Some(i as usize)
    }

    /// The side of the flat face a pick id is on (`None`: not a top / back face).
    fn face_side(&self, id: u32) -> Option<bool> {
        self.sides.get(self.face_index(id)?).copied().flatten()
    }

    /// The side of flat face `i` (see `sides`).
    pub fn side_of(&self, i: usize) -> Option<bool> {
        self.sides.get(i).copied().flatten()
    }

    /// The flat face last picked (see `picked`), while one is selected or for the menu just opened.
    pub fn picked_face(&self) -> Option<usize> {
        self.picked
    }

    /// Select the flat's reference-side (`true`) or back face, or nothing.
    pub fn select(&mut self, side: Option<bool>, cx: &mut Context<Self>) {
        if side != self.selected {
            self.selected = side;
            self.compose(false, cx);
        }
    }

    /// The scene: the flat with the hovered face outlined, and the overlays.
    fn compose(&mut self, geometry_changed: bool, cx: &mut Context<Self>) {
        if self.sketch_scene.is_some() {
            return;
        }
        let face = |side: bool| self.picked.filter(|i| self.sides.get(*i).copied().flatten() == Some(side)).or_else(|| self.sides.iter().position(|s| *s == Some(side)));
        let selected: Vec<Reference> = self.selected.and_then(face).map(|i| Reference::Face(noshape_model::reference::TopoName::face(noshape_model::reference::FeatureId(0), noshape_model::reference::Role::New(i as u32)))).into_iter().collect();
        let mut extra_now = self.parts.as_ref().map(|p| p.2.clone()).unwrap_or_default();
        // The selected bend as live draws a clicked flat bend (its zone filled and edged).
        if let Some((f, l)) = self.selected_bend.and_then(|i| self.flat.as_ref().and_then(|(f, _)| Some((f, f.bend_lines.get(i)?)))) {
            extra_now.extend(selected_zone(f, l, &self.gpu));
        }
        // The open sketch's frame and name, in the 3D view's sketch box colour.
        let mut fills = Vec::new();
        if let Some(sf) = &self.sketch_frame {
            let mut lines = LineData::default();
            let mut ring: Vec<[f32; 3]> = sf.corners.iter().map(|c| c.as_vec3().to_array()).collect();
            ring.push(ring[0]);
            lines.push_polyline(&ring, crate::theme::view().sketch.frame.rgb8(), 0, 1.0, LineSegment::ON_TOP);
            extra_now.push(Instance::new(Drawable::Lines(self.gpu.uploader().upload_lines(&lines))).per_primitive_color().unpickable().layer(14));
            // The name at its top-left, its height a twentieth of the frame's.
            let asc = 0.045 * sf.corners[0].distance(sf.corners[3]);
            let mut contours = Vec::new();
            super::in_plane_contours(&sf.name, sf.name_at, sf.x, sf.y, asc, &mut contours);
            let c = crate::theme::rgba(crate::theme::view().sketch.name);
            fills.push(noshape_render::overlay::WorldFill { contours: Arc::new(contours), color: [c.r, c.g, c.b, c.a] });
        }
        self.viewport.update(cx, |vp, cx| vp.set_plane_labels(fills, cx));
        let scene = match &self.parts {
            Some((display, built, _)) => crate::scene_builder::with_highlights(built, display, &selected, self.hover.as_ref().filter(|_| self.bend_hover.is_none()), &[], extra_now, Default::default(), self.gpu.uploader()),
            None => Scene::default(),
        };
        self.viewport.update(cx, |vp, cx| vp.set_scene(Arc::new(scene), geometry_changed, cx));
    }

    pub fn top(&mut self, cx: &mut Context<Self>) {
        self.viewport.update(cx, |vp, cx| vp.animate_to_view(StandardView::Top, cx));
    }

    pub fn isometric(&mut self, cx: &mut Context<Self>) {
        self.viewport.update(cx, |vp, cx| vp.animate_to_view(StandardView::Isometric, cx));
    }

    pub fn zoom_to_fit(&mut self, cx: &mut Context<Self>) {
        self.viewport.update(cx, |vp, cx| vp.zoom_to_fit(true, cx));
    }

    /// Zoom to selection: the bend selected in the table (its strip), else
    /// the whole flat.
    pub fn zoom_to_selection(&mut self, cx: &mut Context<Self>) {
        let strip = self.flat.as_ref().and_then(|(f, bend)| {
            let l = match self.selected_bend {
                Some(i) => f.bend_lines.get(i)?,
                None => f.bend_lines.iter().find(|l| Some(l.bend) == *bend)?,
            };
            let d = (l.b - l.a).normalize_or_zero();
            let n = glam::DVec2::new(-d.y, d.x) * (l.allowance / 2.0);
            let pts = [l.a - n, l.a + n, l.b - n, l.b + n].map(|p| f.flat_view_point(p));
            let (lo, hi) = pts.iter().fold((glam::DVec3::splat(f64::INFINITY), glam::DVec3::splat(f64::NEG_INFINITY)), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
            Some((lo - glam::DVec3::Z * f.thickness, hi))
        });
        match strip {
            Some((lo, hi)) => self.viewport.update(cx, |vp, cx| vp.zoom_to_bounds(lo, hi, cx)),
            None => self.zoom_to_fit(cx),
        }
    }

    fn cube_click(&mut self, cell: CubeCell, cx: &mut Context<Self>) {
        let rot = cell.rotation();
        self.viewport.update(cx, |vp, cx| vp.animate_to_rotation_fit(rot, cx));
    }
}

/// The flat's display and scene, and its overlays: the bend lines, the
/// selected bend's strip and the hovered row's outline.
fn flat_parts(flat: &FlatPattern, color: [f32; 4], highlight: Option<usize>, hovered: Option<usize>, joint_edges: &[(DVec3, DVec3)], sketches: Vec<noshape_model::display::SketchDisplay>, gpu: &Gpu) -> Option<(StudioDisplay, crate::scene_builder::BuiltScene, Vec<Instance>)> {
    let mut display = noshape_model::regen::flat_view_display(flat, color)?;
    // (They lie on the flat: shown here as the main view would, were it showing the flat.)
    display.sketches = sketches.into_iter().map(|s| noshape_model::display::SketchDisplay { on_flat: false, ..s }).collect();
    let opts = crate::scene_builder::SceneOptions { show_planes: false, show_sketches: !display.sketches.is_empty(), show_origin: false, ..Default::default() };
    let built = crate::scene_builder::build(&display, &opts, &mut Default::default(), gpu.uploader());
    let mut extra: Vec<Instance> = Vec::new();
    // Live (sm-105, 4x): dark centre lines through the bend zones, over the flat's top (the reference side, z 0),
    // dashed 10 / 10 / 5 / 10 px at every zoom (live sheetmetal-gaps2).
    let mut lines = LineData::default();
    for (a, b) in flat.flat_view_bend_lines() {
        // (Lifted over a selected bend's fill.)
        let lift = |q: glam::DVec3| (q + glam::DVec3::Z * 3e-5).as_vec3().to_array();
        lines.push_polyline(&[lift(a), lift(b)], noshape_scene::view_look::mark([0x33, 0x33, 0x33, 0xff], crate::theme::view().edge.shaded), 0, 1.0, LineSegment::CENTER_LINE);
    }
    if !lines.segments.is_empty() {
        extra.push(Instance::new(Drawable::Lines(gpu.uploader().upload_lines(&lines))).per_primitive_color().unpickable().layer(12));
    }
    // The hovered row's bend zone outlined in the pre-select colour
    // #FFC685 (live ui-sm4b-2: about 3 px).
    let mut outline = LineData::default();
    let lit = noshape_scene::palette::view().highlight.hover.rgb8();
    for l in flat.bend_lines.iter().filter(|l| Some(l.bend) == hovered) {
        let d = (l.b - l.a).normalize_or_zero();
        let n = glam::DVec2::new(-d.y, d.x) * (l.allowance / 2.0);
        let p = |q: glam::DVec2| (flat.flat_view_point(q) + glam::DVec3::Z * 2e-5).as_vec3().to_array();
        outline.push_polyline(&[p(l.a - n), p(l.b - n), p(l.b + n), p(l.a + n), p(l.a - n)], lit, 0, 3.0, LineSegment::ON_TOP);
    }
    for (a, b) in joint_edges {
        let p = |q: DVec3| (q + DVec3::Z * 2e-5).as_vec3().to_array();
        outline.push_polyline(&[p(*a), p(*b)], lit, 0, 3.0, LineSegment::ON_TOP);
    }
    if !outline.segments.is_empty() {
        extra.push(Instance::new(Drawable::Lines(gpu.uploader().upload_lines(&outline))).per_primitive_color().unpickable().layer(13));
    }
    // The selected bend's zone (its developed length wide) over the top.
    for l in flat.bend_lines.iter().filter(|l| Some(l.bend) == highlight) {
        extra.extend(selected_zone(flat, l, gpu));
    }
    Some((display, built, extra))
}

/// A selected bend's zone on the flat (live sheetmetal-gaps2, a flat bend clicked): filled rgb(214, 151, 30) flat, its
/// edge 1 px in the selection colour; the dashed centre line stays over it.
fn selected_zone(flat: &FlatPattern, l: &noshape_model::sheetmetal::FlatBendLine, gpu: &Gpu) -> Vec<Instance> {
    let d = (l.b - l.a).normalize_or_zero();
    let n = glam::DVec2::new(-d.y, d.x) * (l.allowance / 2.0);
    let p = |q: glam::DVec2, lift: f64| (flat.flat_view_point(q) + glam::DVec3::Z * lift).as_vec3().to_array();
    let positions = [p(l.a - n, 1e-5), p(l.b - n, 1e-5), p(l.b + n, 1e-5), p(l.a + n, 1e-5)];
    let mesh = gpu.uploader().upload_mesh_parts(&positions, &[[0.0, 0.0, 1.0]; 4], &[0; 4], &[0, 1, 2, 0, 2, 3]);
    let fill = Instance::new(Drawable::Mesh(mesh)).with_color(noshape_scene::view_look::mark_line(noshape_scene::palette::lin(FLAT_BEND_SELECTED_FILL), crate::theme::view().highlight.selected_fill)).unlit().unpickable().layer(11);
    let mut edge = LineData::default();
    edge.push_polyline(&[p(l.a - n, 2e-5), p(l.b - n, 2e-5), p(l.b + n, 2e-5), p(l.a + n, 2e-5), p(l.a - n, 2e-5)], noshape_scene::palette::view().highlight.selected.rgb8(), 0, 1.0, LineSegment::ON_TOP);
    vec![fill, Instance::new(Drawable::Lines(gpu.uploader().upload_lines(&edge))).per_primitive_color().unpickable().layer(13)]
}

/// How much of the pane's limiting side the fitted flat fills (live: 678 / 712, 583 / 612, 501 / 525 px).
const FLAT_FIT_FILL: f64 = 0.953;

/// A selected flat bend's fill (live sheetmetal-gaps2: rgb(214, 151, 30)).
const FLAT_BEND_SELECTED_FILL: u32 = 0xd6971e;

impl Render for FlatView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let hover = self.cube_hover;
        self.viewport.update(cx, |vp, cx| vp.set_view_cube(Some(hover), cx));
        let hooks = CubeHooks {
            state: |this: &mut Self| (&mut this.cube_hover, &mut this.cube_origin),
            rotation: |this: &Self, cx| this.viewport.read(cx).camera.rotation,
            click: Self::cube_click,
            rotate: |this, dx, dy, cx| {
                let (dir, deg) = crate::navigation::step_from_degrees(dx, dy);
                this.viewport.update(cx, |vp, cx| vp.rotate_step(dir, deg, cx));
            },
            roll: |this, deg, cx| {
                let dir = if deg > 0.0 { crate::navigation::RotateDir::CounterClockwise } else { crate::navigation::RotateDir::Clockwise };
                this.viewport.update(cx, |vp, cx| vp.rotate_step(dir, deg.abs(), cx));
            },
            placed: |this, at, cx| this.viewport.update(cx, |vp, cx| vp.set_view_cube_origin(at, cx)),
        };
        let size = self.viewport.read(cx).size();
        let can_fit = self.viewport.read(cx).can_fit();
        if self.pending_fit && size.x > 0.0 && size.y > 0.0 && size != self.fit_size && can_fit {
            self.fit_size = size;
            self.fitted = Some(self.viewport.update(cx, |vp, cx| {
                vp.camera.rotation = noshape_render::Camera::rotation_for(StandardView::Top);
                vp.zoom_to_fit(false, cx);
                // Live (behaviours "skasm flat view fit", "skasm flat orientation"): the flat fills 95.3 % of the pane's
                // side that limits it, centred on the other.
                vp.zoom_to_fill(FLAT_FIT_FILL, cx);
                vp.camera
            }));
        } else if self.pending_fit && self.parts.is_some() && (size.x <= 0.0 || !can_fit) {
            // Not laid out, or the flat not uploaded, yet: look again next
            // frame (a wide panel settled its size before the flat's bounds
            // came, and the flat was never fitted).
            cx.on_next_frame(window, |_, _, cx| cx.notify());
        }
        // No camera menu under this cube (live sm-104).
        let cube = view_cube(div().into_any_element(), hooks, size, cx);
        div()
            .size_full()
            .relative()
            .child(self.viewport.clone())
            .child(div().absolute().top(noshape_ui::spaced(15.)).right(noshape_ui::spaced(15.)).child(cube))
    }
}
