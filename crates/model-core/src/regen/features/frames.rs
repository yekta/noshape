//! Frames (03b FR-01, FR-03..07): Frame, Frame trim, Gusset, End cap, Cut
//! list and Tag.
//!
//! Frame sweeps a profile (built-in library, see `frames_profiles`, or a
//! sketch of the Part Studio named in `profileSketch`) along chained path
//! edges / sketch curves; each path edge becomes its own part. Corners at
//! shared vertices are mitered, butted, coped or left alone. Every frame
//! part (segments, gussets, end caps) is recorded in
//! [`Context::frame_members`] so [`cut_list`] can compute the cut list rows
//! (profile, length, end angles) from the current geometry.

use serde::{Deserialize, Serialize};
use super::frames_profiles::{self, FrameProfile};
use super::sheetmetal_util::{bool_named, oriented_box, piece_source, plane_of, tool_named};
use crate::display::BodyKind;
use crate::naming::Name;
use crate::reference::{BodyId, FeatureId, Reference, Role, Source, TopoName};
use crate::regen::context::{Body, Context};
use crate::regen::eval::{EvalCtx, FResult, FeatureError, NamedShape, Profile, err, err_at, region_profile, sweep_names};
use glam::{DQuat, DVec2, DVec3};
use noshape_kernel as k;
use noshape_kernel::{Shape, ShapeType};
use std::collections::BTreeMap;
use std::sync::Arc;

/// What a frame part is (cut list grouping and description).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MemberKind {
    Segment,
    Gusset,
    EndCap,
}

/// Frame metadata of a part.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FrameMember {
    pub feature: FeatureId,
    pub kind: MemberKind,
    pub standard: String,
    pub description: String,
    /// Straight segment axis (point, unit direction).
    pub axis: Option<(DVec3, DVec3)>,
    /// Length of the swept path (approximate length for curved members).
    pub path_length: f64,
}

/// One row of a cut list.
#[derive(Clone, Debug, PartialEq)]
pub struct CutListRow {
    pub item: usize,
    pub qty: usize,
    pub standard: String,
    pub description: String,
    /// Overall (long point) length of straight members.
    pub length: Option<f64>,
    /// End cut angles relative to a square cut (radians).
    pub angle1: Option<f64>,
    pub angle2: Option<f64>,
    pub bodies: Vec<BodyId>,
}

fn fe(m: impl Into<String>) -> FeatureError {
    FeatureError::new(m)
}

fn face(feature: FeatureId, role: Role) -> Name {
    Arc::new(TopoName::face(feature, role))
}

/// Measured length and end angles of a straight member.
fn measure_member(body: &Body, axis: (DVec3, DVec3)) -> (f64, Option<f64>, Option<f64>) {
    let (o, a) = axis;
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for v in body.shape.vertices() {
        if let Ok(p) = v.vertex_point() {
            let s = (p - o).dot(a);
            lo = lo.min(s);
            hi = hi.max(s);
        }
    }
    if lo > hi {
        return (0.0, None, None);
    }
    let mid = (lo + hi) * 0.5;
    // End faces: planar faces not parallel to the axis, largest per end.
    let mut ends: [(f64, Option<f64>); 2] = [(0.0, None), (0.0, None)];
    let mut curved_end = [false, false];
    for f in body.shape.faces() {
        let Ok(c) = f.centroid() else { continue };
        let end = usize::from((c - o).dot(a) > mid);
        match plane_of(&f) {
            Some((_, n)) => {
                let cosv = n.dot(a).abs();
                if cosv < 1e-6 {
                    continue;
                }
                let area = f.area().unwrap_or(0.0);
                if area > ends[end].0 {
                    ends[end] = (area, Some(cosv.clamp(0.0, 1.0).acos()));
                }
            }
            None => {
                // A cylindrical side face of a round tube is parallel to the axis.
                if let Ok(k::Surface::Cylinder { axis: ca, .. }) = f.face_surface()
                    && ca.normalize().dot(a).abs() > 1.0 - 1e-6
                {
                    continue;
                }
                curved_end[end] = true;
            }
        }
    }
    let ang = |i: usize| if curved_end[i] { None } else { ends[i].1 };
    (hi - lo, ang(0), ang(1))
}

/// Cut list rows for the frame parts among `bodies` (all frame parts when
/// `None`), grouped by profile, length and end angles.
pub fn cut_list(ctx: &Context, bodies: Option<&[BodyId]>) -> Vec<CutListRow> {
    struct Item {
        key: (String, String, i64, i64, i64),
        row: CutListRow,
    }
    let mut items: Vec<Item> = Vec::new();
    for b in &ctx.bodies {
        if bodies.is_some_and(|ids| !ids.contains(&b.id)) {
            continue;
        }
        let Some(m) = ctx.frame_members.get(&b.id) else { continue };
        let (length, a1, a2) = match (m.kind, m.axis) {
            (MemberKind::Segment, Some(axis)) => {
                let (l, a1, a2) = measure_member(b, axis);
                (Some(l), a1, a2)
            }
            (MemberKind::Segment, None) => (Some(m.path_length), None, None),
            _ => (None, None, None),
        };
        // Angles are unordered for grouping.
        let q = |v: Option<f64>| v.map(|x| (x.to_degrees() * 100.0).round() as i64).unwrap_or(-1);
        let (qa, qb) = (q(a1).min(q(a2)), q(a1).max(q(a2)));
        let ql = length.map(|l| (l * 1e5).round() as i64).unwrap_or(-1);
        let key = (m.standard.clone(), m.description.clone(), ql, qa, qb);
        if let Some(it) = items.iter_mut().find(|it| it.key == key) {
            it.row.qty += 1;
            it.row.bodies.push(b.id.clone());
            continue;
        }
        let row = CutListRow { item: 0, qty: 1, standard: m.standard.clone(), description: m.description.clone(), length, angle1: a1, angle2: a2, bodies: vec![b.id.clone()] };
        items.push(Item { key, row });
    }
    items
        .into_iter()
        .enumerate()
        .map(|(i, mut it)| {
            it.row.item = i + 1;
            it.row
        })
        .collect()
}

// ------------------------------------------------------------------ paths

#[derive(Clone)]
struct PathSeg {
    edge: Shape,
    name: Name,
    start: DVec3,
    end: DVec3,
    t0: DVec3,
    t1: DVec3,
    line: bool,
    length: f64,
}

struct FramePath {
    segs: Vec<PathSeg>,
    closed: bool,
    /// The first selected edge's segment (std frame.fs's stable edge): std sweeps from it to the path's end, then
    /// back from it to the start, and its parts are numbered in that order.
    stable: usize,
}

impl FramePath {
    /// Segment `i`'s place in std's sweep order ([`Self::stable`]).
    fn sweep_rank(&self, i: usize) -> usize {
        let n = self.segs.len();
        match (self.closed, i >= self.stable) {
            (true, _) => (i + n - self.stable) % n,
            (false, true) => i - self.stable,
            (false, false) => n - 1 - i,
        }
    }
}

fn source_name(src: &Source, feature: FeatureId) -> Name {
    match src {
        Source::Topo(n) => n.clone(),
        Source::Sketch { sketch, .. } => Arc::new(TopoName::Wire { feature: *sketch, source: src.clone() }),
        other => Arc::new(TopoName::Wire { feature, source: other.clone() }),
    }
}

fn oriented_seg(edge: &Shape, name: Name, reversed: bool) -> FResult<PathSeg> {
    let info = edge.edge_info()?;
    let ta = edge.tangent_at(info.first_param)?.normalize();
    let tb = edge.tangent_at(info.last_param)?.normalize();
    let line = matches!(info.curve, k::Curve::Line { .. });
    let (start, end, t0, t1, e) = if reversed { (info.end, info.start, -tb, -ta, edge.reversed()?) } else { (info.start, info.end, ta, tb, edge.clone()) };
    Ok(PathSeg { edge: e, name, start, end, t0, t1, line, length: info.length })
}

/// Chain path edges into paths (keeping the first edge's direction).
fn chain_paths(mut edges: Vec<(Shape, Name)>) -> FResult<Vec<FramePath>> {
    let tol = 1e-7;
    let mut paths = Vec::new();
    // Branch check: no point may be shared by more than two edges.
    let mut pts: Vec<DVec3> = Vec::new();
    for (e, _) in &edges {
        let (a, b) = e.endpoints()?;
        pts.push(a);
        pts.push(b);
    }
    for p in &pts {
        if pts.iter().filter(|q| (**q - *p).length() < tol).count() > 2 {
            return err("A path cannot contain branches.");
        }
    }
    while !edges.is_empty() {
        let (e0, n0) = edges.remove(0);
        let mut segs = vec![oriented_seg(&e0, n0, false)?];
        let mut stable = 0;
        loop {
            let end = segs.last().map(|s| s.end).unwrap_or_default();
            let start = segs[0].start;
            let mut progressed = false;
            let mut i = 0;
            while i < edges.len() {
                let (a, b) = edges[i].0.endpoints()?;
                if (a - end).length() < tol || (b - end).length() < tol {
                    let (e, n) = edges.remove(i);
                    let rev = (b - end).length() < tol && (a - end).length() >= tol;
                    segs.push(oriented_seg(&e, n, rev)?);
                    progressed = true;
                    break;
                }
                if (a - start).length() < tol || (b - start).length() < tol {
                    let (e, n) = edges.remove(i);
                    let rev = (a - start).length() < tol;
                    segs.insert(0, oriented_seg(&e, n, rev)?);
                    stable += 1;
                    progressed = true;
                    break;
                }
                i += 1;
            }
            if !progressed {
                break;
            }
        }
        let closed = segs.len() > 1 && (segs[0].start - segs[segs.len() - 1].end).length() < tol;
        paths.push(FramePath { segs, closed, stable });
    }
    Ok(paths)
}

/// Path edges from the selections: edges, sketch curves, wire bodies, face
/// boundaries and straight lines between consecutive selected vertices.
fn path_edges(ev: &EvalCtx) -> FResult<Vec<(Shape, Name)>> {
    let refs = ev.query("selections");
    let mut out: Vec<(Shape, Name)> = Vec::new();
    let mut verts: Vec<DVec3> = Vec::new();
    for r in refs {
        let one = std::slice::from_ref(r);
        match r {
            Reference::Face(_) => {
                for (bi, fi) in ev.resolve_faces(one) {
                    let b = &ev.ctx.bodies[bi];
                    let f = b.shape.sub_shape(ShapeType::Face, fi)?;
                    let ef = b.shape.edge_faces()?;
                    for e in f.edges() {
                        if let Some(ei) = b.shape.index_of(&e, ShapeType::Edge)
                            && ef.get(ei).is_some_and(|v| v.contains(&(fi as u32)))
                        {
                            out.push((e, b.edges[ei].clone()));
                        }
                    }
                }
            }
            Reference::Vertex(_) => {
                if let Some(p) = ev.resolve_vertex_point(r) {
                    verts.push(p);
                }
            }
            Reference::SketchEntity { sketch, entity } => {
                let is_point = ev.ctx.sketch_holding(*sketch, *entity).is_some_and(|s| s.sketch.curve(noshape_sketch::EntityId(*entity)).is_none());
                if is_point {
                    if let Some(p) = ev.resolve_vertex_point(r) {
                        verts.push(p);
                    }
                    continue;
                }
                for se in super::helpers_a::resolve_curves(ev, one)? {
                    out.push((se.shape, source_name(&se.source, ev.feature)));
                }
            }
            _ => {
                for se in super::helpers_a::resolve_curves(ev, one)? {
                    out.push((se.shape, source_name(&se.source, ev.feature)));
                }
            }
        }
    }
    for (i, w) in verts.windows(2).enumerate() {
        if (w[1] - w[0]).length() > 1e-9 {
            out.push((k::make_line(w[0], w[1])?, Arc::new(TopoName::Wire { feature: ev.feature, source: Source::Index(i as u32) })));
        }
    }
    let mut uniq: Vec<(Shape, Name)> = Vec::new();
    for e in out {
        if !uniq.iter().any(|u| u.0.is_same(&e.0)) {
            uniq.push(e);
        }
    }
    Ok(uniq)
}

/// Profile from the `profileSketch` text: a sketch of another Part Studio (Select sketch › Current document), a
/// sketch of this Part Studio with that name, else the built-in library.
fn resolve_profile(ev: &EvalCtx, text: &str) -> FResult<(FrameProfile, Shape)> {
    let text = text.trim();
    if text.is_empty() {
        return crate::regen::eval::err_at(&["profileSketch"], "Select profile.");
    }
    if let Some((tab, sketch, values)) = crate::features::frames::studio_sketch(text) {
        let source = ev.derived.as_ref().and_then(|p| if values.0.is_empty() { p.context(tab) } else { p.context_configured(tab, &values) });
        let Some(s) = source.and_then(|c| c.sketches.iter().find(|s| s.feature == sketch).cloned()) else {
            return crate::regen::eval::err_at(&["profileSketch"], "Select profile.");
        };
        return sketch_profile(&s);
    }
    if let Some(s) = ev.ctx.sketches.iter().find(|s| s.name == text).cloned() {
        return sketch_profile(&s);
    }
    // A Libraries pick (Noshape frame profiles), else a profile named by its kind and dimensions.
    let p = match super::frame_library::profile_of(text) {
        Some(p) => p.map_err(fe)?,
        None => frames_profiles::parse(text).map_err(fe)?,
    };
    let f = p.face()?;
    Ok((p, f))
}

/// A sketch's profile: its largest region that doesn't fill a hole of another, moved from the sketch plane to XY.
fn sketch_profile(s: &crate::regen::context::SketchResult) -> FResult<(FrameProfile, Shape)> {
    // Regions that are not holes of other regions; use the largest.
    let mut faces: Vec<Shape> = Vec::new();
    for reg in &s.regions {
        let key = crate::regen::eval::encode_region_key(&reg.id);
        if let Ok(p) = region_profile(s, reg, Source::Region { sketch: s.feature, key }) {
            faces.push(p.shape);
        }
    }
    let outers: Vec<Option<Shape>> = faces.iter().map(|f| outer_wire(f).and_then(|w| k::make_face_from_wire(&w, true).ok())).collect();
    let on = |s: &Shape, p: DVec3| k::make_vertex(p).ok().and_then(|v| k::distance(s, &v).ok()).is_some_and(|d| d.distance < 1e-9);
    let mut keep: Vec<Shape> = Vec::new();
    for (j, f) in faces.iter().enumerate() {
        let Ok(c) = f.centroid() else { continue };
        // A region filling a hole of another region is not material.
        let fills_hole = faces.iter().enumerate().any(|(i, g)| i != j && outers[i].as_ref().is_some_and(|o| on(o, c)) && !on(g, c));
        if !fills_hole {
            keep.push(f.clone());
        }
    }
    let face = keep.into_iter().max_by(|a, b| a.area().unwrap_or(0.0).total_cmp(&b.area().unwrap_or(0.0))).ok_or_else(|| fe("Profile should have at least one region."))?;
    let plane = crate::regen::eval::kernel_plane(&s.frame);
    let to_xy = k::Transform::frame_to_frame(&plane, &k::Plane::xy());
    let face = face.transformed(&to_xy)?;
    let mut lo = DVec2::splat(f64::INFINITY);
    let mut hi = DVec2::splat(f64::NEG_INFINITY);
    for v in face.vertices() {
        let p = v.vertex_point()?;
        lo = lo.min(p.truncate());
        hi = hi.max(p.truncate());
    }
    if let Ok(bb) = face.bounding_box(true) {
        lo = lo.min(bb.min.truncate());
        hi = hi.max(bb.max.truncate());
    }
    let prof = FrameProfile { standard: String::new(), description: s.name.clone(), outer: Vec::new(), holes: Vec::new(), min: lo, max: hi };
    Ok((prof, face))
}

/// A planar face's outer loop of lines and arcs grown by `d` with sharp corners (End cap's Offset: live keeps the
/// lines' and arcs' own carriers, the slots' walls and grooves overgrown); `None` for other curves.
fn grown_sharp(f: &Shape, plane: &k::Plane, d: f64) -> Option<Shape> {
    use super::loop_offset::{Seg, offset_outward};
    let mut segs: Vec<Seg> = Vec::new();
    for e in outer_wire(f)?.edges() {
        let info = e.edge_info().ok()?;
        let (a, b) = (plane.to_local(info.start), plane.to_local(info.end));
        segs.push(match info.curve {
            k::Curve::Line { .. } => Seg::line(a, b),
            k::Curve::Circle { center, radius, .. } => {
                let c = plane.to_local(center);
                let m = plane.to_local(e.point_at((info.first_param + info.last_param) * 0.5).ok()?);
                let a0 = (a - c).to_angle();
                let sweep = if info.closed {
                    std::f64::consts::TAU
                } else if (m - a).perp_dot(b - m) > 0.0 {
                    ((b - c).to_angle() - a0).rem_euclid(std::f64::consts::TAU)
                } else {
                    ((b - c).to_angle() - a0).rem_euclid(std::f64::consts::TAU) - std::f64::consts::TAU
                };
                Seg::Arc { c, r: radius, a0, sweep }
            }
            _ => return None,
        });
    }
    // The wire's edges chained end to start.
    let mut lp: Vec<Seg> = vec![*segs.first()?];
    let mut rest: Vec<Seg> = segs[1..].to_vec();
    let close = |p: glam::DVec2, q: glam::DVec2| (p - q).length() < 1e-7;
    while !rest.is_empty() {
        let end = lp.last()?.end();
        let i = rest.iter().position(|s| close(s.start(), end) || close(s.end(), end))?;
        let s = rest.remove(i);
        lp.push(if close(s.start(), end) { s } else { s.reversed() });
    }
    let segs = offset_outward(&lp, d)?;
    let out: Vec<k::Segment2d> = segs
        .iter()
        .map(|s| match *s {
            Seg::Line { a, b, .. } => k::Segment2d::Line { a, b },
            Seg::Arc { c, r, .. } if segs.len() == 1 => k::Segment2d::Circle { center: c, radius: r },
            Seg::Arc { .. } => k::Segment2d::Arc3 { a: s.start(), mid: s.mid(), b: s.end() },
        })
        .collect();
    k::make_face_2d(plane, &out, &[]).ok()
}

fn outer_wire(f: &Shape) -> Option<Shape> {
    f.wires().into_iter().max_by(|a, b| {
        let d = |w: &Shape| w.bounding_box(false).map(|bb| bb.diagonal()).unwrap_or(0.0);
        d(a).total_cmp(&d(b))
    })
}

/// Rotation-minimizing frame transport along a segment.
fn transport(x: DVec3, seg: &PathSeg) -> DVec3 {
    if seg.line {
        return x;
    }
    let Ok(info) = seg.edge.edge_info() else { return x };
    let n = 32;
    let mut cur = x;
    let mut prev_t = seg.t0;
    for i in 1..=n {
        let p = info.first_param + (info.last_param - info.first_param) * i as f64 / n as f64;
        let Ok(t) = seg.edge.tangent_at(p) else { continue };
        let mut t = t.normalize();
        if seg.edge.orientation() == k::Orientation::Reversed {
            t = -t;
        }
        cur = DQuat::from_rotation_arc(prev_t, t) * cur;
        prev_t = t;
    }
    cur
}

/// Live's FRAME_SWEEP_FAILED and FRAME_CANDIDATE_FACES (behaviours "Frame error texts").
const SWEEP_FAILED: &str = "Failed to sweep along specified path.";
const NO_CAPS: &str = "Cannot identify frame segment start and end faces.";

/// std frame.fs sweepOneEdge: a profile reaching past the path's centre of curvature fails the sweep
/// (FRAME_SWEEP_FAILED); a closed edge leaves no start or end cap (FRAME_CANDIDATE_FACES), checked first on a
/// circle, which live sweeps whatever its radius. True when the profile just reaches the centre (it sweeps: live
/// fr121-top-loop-merge-off's 20 mm tube round an r 10 fillet).
fn sweepable(seg: &PathSeg, profile: &Shape, x0: DVec3) -> FResult<bool> {
    let Ok(info) = seg.edge.edge_info() else { return Ok(false) };
    if info.closed && matches!(info.curve, k::Curve::Circle { .. }) {
        return err_at(&["selections"], NO_CAPS);
    }
    let y0 = seg.t0.cross(x0);
    let mut offsets: Vec<(f64, f64)> = Vec::new();
    for e in profile.edges() {
        let Ok(ei) = e.edge_info() else { continue };
        for j in 0..8 {
            let Ok(p) = e.point_at(ei.first_param + (ei.last_param - ei.first_param) * j as f64 / 8.0) else { continue };
            offsets.push(((p - seg.start).dot(x0), (p - seg.start).dot(y0)));
        }
    }
    let n = 64;
    let reversed = seg.edge.orientation() == k::Orientation::Reversed;
    let mut samples: Vec<(DVec3, DVec3)> = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let p = info.first_param + (info.last_param - info.first_param) * i as f64 / n as f64;
        let (Ok(at), Ok(t)) = (seg.edge.point_at(p), seg.edge.tangent_at(p)) else { continue };
        let t = if reversed { -t.normalize() } else { t.normalize() };
        samples.push((at, t));
    }
    if reversed {
        samples.reverse();
    }
    let mut x = x0;
    let mut prev_t = seg.t0;
    let mut touches = false;
    for i in 0..samples.len() {
        let t = samples[i].1;
        x = DQuat::from_rotation_arc(prev_t, t) * x;
        prev_t = t;
        if i == 0 || i + 1 == samples.len() {
            continue;
        }
        let (pa, ta) = samples[i - 1];
        let (pb, tb) = samples[i + 1];
        let ds = pa.distance(pb);
        if ds < 1e-12 {
            continue;
        }
        let curvature = (tb - ta) / ds;
        let y = t.cross(x);
        let reach = offsets.iter().map(|&(a, b)| (x * a + y * b).dot(curvature)).fold(f64::NEG_INFINITY, f64::max);
        if reach > 1.0 + 1e-9 {
            return err_at(&["selections"], SWEEP_FAILED);
        }
        touches |= reach > 1.0 - 1e-9;
    }
    if info.closed {
        return err_at(&["selections"], NO_CAPS);
    }
    Ok(touches)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Corner {
    Miter,
    Butt,
    Coped,
    None,
}

fn corner_of(id: &str) -> Corner {
    match id {
        "BUTT" => Corner::Butt,
        "COPED_BUTT" => Corner::Coped,
        "NONE" => Corner::None,
        _ => Corner::Miter,
    }
}

#[derive(Default, Clone)]
struct Plan {
    ext0: f64,
    ext1: f64,
    /// (point, normal of the removed half-space, at start).
    cuts: Vec<(DVec3, DVec3, bool)>,
    /// (through segment, at start) to subtract (coped butt).
    copes: Vec<(usize, bool)>,
}

/// std's createFrameManipulators: on the first segment (its middle when straight) the nine alignment points of the
/// profile's box around the chosen one (a click picks another), and the angle arc about the path, its radius the
/// profile's width.
fn frame_manipulators(ev: &mut EvalCtx, profile: &FrameProfile, seg: &PathSeg, (x0, x): (DVec3, DVec3), angle: f64) {
    use crate::display::FeatureManipulator as M;
    let index = ev.integer("index").unwrap_or(4).clamp(0, 8);
    let mirror = if ev.bool("mirrorProfile") { -1.0 } else { 1.0 };
    let origin = if seg.line { (seg.start + seg.end) * 0.5 } else { seg.start };
    let (t, align) = (seg.t0, profile.alignment_point(index));
    let points = (0..9).map(|i| profile.alignment_point(i) - align).map(|d| origin + x * d.x * mirror + t.cross(x) * d.y).collect();
    ev.manipulators.push(("points".into(), M::Points { points, index: Some(index as usize) }));
    let width = profile.max.x - profile.min.x;
    ev.manipulators.push(("angleManipulator".into(), M::Angular { axis_origin: origin, axis_direction: t * mirror, rotation_origin: origin + x0 * mirror * width, angle, min: 0.0, max: std::f64::consts::TAU, secondary: false, primary: Some("angle".into()) }));
}

pub fn frame(ev: &mut EvalCtx) -> FResult<()> {
    let text = ev.params.text("profileSketch").to_string();
    let (profile, canon) = resolve_profile(ev, &text)?;
    let edges = path_edges(ev)?;
    if edges.is_empty() {
        return crate::regen::eval::err_at(&["selections"], "Select sweep paths.");
    }
    let paths = chain_paths(edges)?;
    let feature = ev.feature;
    let align = profile.alignment_point(ev.integer("index").unwrap_or(4));
    let rp = profile.radius_about(align).max(1e-6);
    let big = ev.model_extent() + rp * 10.0;
    // Canonical profile with the alignment point at the origin.
    let mut canon = canon.translated(DVec3::new(-align.x, -align.y, 0.0))?;
    if ev.bool("mirrorProfile") {
        canon = canon.transformed(&k::Transform::Mirror(k::Plane::yz()))?;
    }
    let corners: Vec<(DVec2, f64)> = [profile.min, profile.max, DVec2::new(profile.min.x, profile.max.y), DVec2::new(profile.max.x, profile.min.y)].iter().map(|c| (*c - align, 0.0)).collect();
    let angle = ev.angle("angle").unwrap_or(0.0);
    let reference = ev.query("angleReference").first().and_then(|r| ev.resolve_direction(r));
    let default_corner = corner_of(ev.enum_("defaultCornerType"));
    let default_flip = ev.bool("defaultButtFlip");
    let mut overrides: Vec<(DVec3, Corner, bool)> = Vec::new();
    for item in ev.params.array("cornerOverrides") {
        if let Some(r) = item.query("vertex").first()
            && let Some(p) = ev.resolve_vertex_point(r)
        {
            overrides.push((p, corner_of(item.enum_("cornerType")), item.bool("cornerButtFlip")));
        }
    }
    let trim_planes: Vec<(DVec3, DVec3)> = if ev.bool("trim") { ev.query("trimPlanes").iter().filter_map(|r| ev.resolve_plane(r)).map(|p| (p.origin, p.normal)).collect() } else { Vec::new() };
    let trim_bodies: Vec<Shape> = if ev.bool("trim") { ev.resolve_bodies(ev.query("trimBodies")).into_iter().map(|i| ev.ctx.bodies[i].shape.clone()).collect() } else { Vec::new() };
    let merge_tangent = ev.bool("mergeTangentSegments");

    for (pi, path) in paths.iter().enumerate() {
        let n = path.segs.len();
        // Profile frames at segment starts / ends (x axis; y = t × x).
        let t0 = path.segs[0].t0;
        // std's getPlaneAtLineStart: x = Z × t for a path with no z component, else Y × t; with a reference, its part
        // across the path.
        let x0 = match reference {
            Some(r) => t0.cross(r).cross(t0),
            None => (if t0.z.abs() > 1e-13 { DVec3::Y } else { DVec3::Z }).cross(t0),
        };
        let x0 = if x0.length() < 1e-9 { t0.any_orthonormal_vector() } else { x0.normalize() };
        // A mirrored profile turns the other way (std's getMirrorAndAngleTransform).
        let mut x = DQuat::from_axis_angle(t0, if ev.bool("mirrorProfile") { -angle } else { angle }) * x0;
        if pi == 0 {
            frame_manipulators(ev, &profile, &path.segs[0], (x0, x), angle);
        }
        let mut x_start = Vec::with_capacity(n);
        let mut x_end = Vec::with_capacity(n);
        for (i, s) in path.segs.iter().enumerate() {
            if i > 0 {
                x = DQuat::from_rotation_arc(path.segs[i - 1].t1, s.t0) * x;
            }
            x = (x - s.t0 * x.dot(s.t0)).normalize();
            x_start.push(x);
            x = transport(x, s);
            x_end.push(x);
        }
        let offsets = |xa: DVec3, t: DVec3| -> Vec<DVec3> {
            let ya = t.cross(xa);
            corners.iter().map(|(c, _)| xa * c.x + ya * c.y).collect()
        };
        let mut plans = vec![Plan::default(); n];
        let mut tangent_join = vec![false; n];
        let junctions: Vec<usize> = if path.closed { (0..n).collect() } else { (0..n.saturating_sub(1)).collect() };
        for i in junctions {
            let j = (i + 1) % n;
            let (si, sj) = (&path.segs[i], &path.segs[j]);
            let v = si.end;
            let (t1, t2) = (si.t1, sj.t0);
            if t1.dot(t2) > 1.0 - 1e-9 {
                tangent_join[i] = true;
                continue;
            }
            let (ctype, flip) = overrides.iter().find(|o| (o.0 - v).length() < 1e-7).map(|o| (o.1, o.2)).unwrap_or((default_corner, default_flip));
            let phi = t1.dot(t2).clamp(-1.0, 1.0).acos();
            match ctype {
                Corner::None => {}
                Corner::Miter => {
                    let nm = (t1 + t2).normalize_or_zero();
                    if nm.length() < 0.5 || phi > 175f64.to_radians() {
                        return err("Segments fold back on themselves; a miter is not possible");
                    }
                    let ext = rp * (phi * 0.5).tan() * 1.1 + 1e-5;
                    if si.line {
                        plans[i].ext1 += ext;
                    }
                    if sj.line {
                        plans[j].ext0 += ext;
                    }
                    plans[i].cuts.push((v, nm, false));
                    plans[j].cuts.push((v, -nm, true));
                }
                Corner::Butt | Corner::Coped => {
                    // Through member continues past the vertex along `a`;
                    // the butting member leaves the vertex along `b`.
                    let (th, bt, a, b, xb, xt) = if !flip { (i, j, t1, t2, x_start[j], x_end[i]) } else { (j, i, -t2, -t1, x_end[i], x_start[j]) };
                    let pb = offsets(xb, if !flip { t2 } else { t1 });
                    let pt = offsets(xt, if !flip { t1 } else { t2 });
                    let e_t = pb.iter().map(|p| p.dot(a)).fold(0.0, f64::max) + rp * a.dot(b).abs();
                    let through_at_start = flip;
                    if path.segs[th].line {
                        if through_at_start { plans[th].ext0 += e_t } else { plans[th].ext1 += e_t }
                    }
                    let nn = (b - a * a.dot(b)).normalize_or_zero();
                    let h = pt.iter().map(|p| p.dot(nn)).fold(0.0, f64::max);
                    let butt_at_start = !flip;
                    if path.segs[bt].line {
                        let ext = if ctype == Corner::Coped { e_t + rp } else { rp };
                        if butt_at_start { plans[bt].ext0 += ext } else { plans[bt].ext1 += ext }
                    }
                    if ctype == Corner::Butt {
                        plans[bt].cuts.push((v + nn * h, -nn, butt_at_start));
                    } else {
                        plans[bt].copes.push((th, butt_at_start));
                    }
                }
            }
        }
        // Limit frame ends to planes: each plane trims the free end nearest to it.
        if !path.closed && !trim_planes.is_empty() {
            let ends = [(0usize, true), (n - 1, false)];
            let end_geom = |e: (usize, bool)| {
                let s = &path.segs[e.0];
                if e.1 { (s.start, -s.t0) } else { (s.end, s.t1) }
            };
            let mut best: [Option<(f64, DVec3, DVec3)>; 2] = [None, None];
            for &(q, m) in &trim_planes {
                let mut cand: Option<(usize, f64)> = None;
                for (k2, e) in ends.iter().enumerate() {
                    let (p, out) = end_geom(*e);
                    let den = out.dot(m);
                    if den.abs() < 1e-9 {
                        continue;
                    }
                    let lam = (q - p).dot(m) / den;
                    if cand.is_none_or(|c| lam.abs() < c.1.abs()) {
                        cand = Some((k2, lam));
                    }
                }
                if let Some((k2, lam)) = cand {
                    if best[k2].is_some() {
                        ev.warnings.push("Several trim planes apply to one frame end; the nearest is used".into());
                    }
                    if best[k2].is_none_or(|b| lam.abs() < b.0.abs()) {
                        best[k2] = Some((lam, q, m));
                    }
                }
            }
            for (k2, &(si, at_start)) in ends.iter().enumerate() {
                let Some((lam, q, m)) = best[k2] else { continue };
                let s = &path.segs[si];
                let (_, out) = end_geom((si, at_start));
                let c = out.dot(m).abs();
                let ext = lam + rp * (1.0 - c * c).max(0.0).sqrt() / c.max(1e-6) + 1e-5;
                if s.line {
                    if at_start { plans[si].ext0 += ext } else { plans[si].ext1 += ext }
                }
                let removed = if out.dot(m) > 0.0 { m } else { -m };
                plans[si].cuts.push((q, removed, at_start));
            }
        }
        // Build the segments.
        let mut built: Vec<NamedShape> = Vec::with_capacity(n);
        for (i, s) in path.segs.iter().enumerate() {
            let plan = &plans[i];
            let xs = x_start[i];
            let start = if s.line { s.start - s.t0 * plan.ext0 } else { s.start };
            let to = k::Plane::new(start, s.t0, xs);
            let place = k::Transform::frame_to_frame(&k::Plane::xy(), &to);
            let pf = canon.transformed(&place)?;
            let n_edges = pf.count(ShapeType::Edge);
            let edge_sources = (0..n_edges).map(|k| piece_source(&s.name, feature, k as u16)).collect();
            let frame = crate::display::PlaneFrame { origin: start, x: xs, y: s.t0.cross(xs), normal: s.t0 };
            let prof = Profile { shape: pf, frame, edge_sources, key: Source::Topo(s.name.clone()), from_face: false };
            let on_axis = !s.line && sweepable(s, &prof.shape, xs)?;
            let res = if s.line {
                k::extrude(&prof.shape, s.t0 * (s.length + plan.ext0 + plan.ext1))?
            } else if let (true, Ok(k::Curve::Circle { center, axis: normal, radius, .. })) = (on_axis, s.edge.edge_info().map(|i| i.curve)) {
                // A profile reaching the arc's axis: OCCT's pipe degenerates there, a revolve about the axis doesn't.
                let axis = if normal.cross(s.start - center).dot(s.t0) > 0.0 { normal } else { -normal };
                k::revolve(&prof.shape, center, axis, s.length / radius).map_err(|_| fe(SWEEP_FAILED))?
            } else {
                let wire = k::make_wire(std::slice::from_ref(&s.edge))?;
                match k::sweep(&prof.shape, &wire, &k::SweepOptions::default()) {
                    Ok(r) => r,
                    Err(_) => return err_at(&["selections"], SWEEP_FAILED),
                }
            };
            let names = sweep_names(ev, &prof, &res, true, true);
            let mut cur = NamedShape::new(res.shape, names);
            if s.line {
                cur.shape = along_path(&cur.shape, s.t0)?;
            }
            if !plan.cuts.is_empty() {
                let mut tools = Vec::new();
                for &(p, nrm, at_start) in &plan.cuts {
                    let ex = nrm.any_orthonormal_vector();
                    let ey = nrm.cross(ex);
                    let bx = oriented_box(p, ex, ey, [-big, big], [-big, big], [0.0, big])?;
                    let role = if at_start { Role::CapStart(Some(Source::Topo(s.name.clone()))) } else { Role::CapEnd(Some(Source::Topo(s.name.clone()))) };
                    tools.push(tool_named(bx, |_| face(feature, role.clone())));
                }
                let (sh, nm) = bool_named(ev, k::BooleanOp::Cut, &cur, &tools)?;
                if sh.count(ShapeType::Solid) == 0 {
                    return err("Failed to trim some segments.");
                }
                cur = NamedShape::new(sh, nm);
            }
            built.push(cur);
        }
        // Coped butts: subtract the through member.
        for i in 0..n {
            for &(th, at_start) in &plans[i].copes.clone() {
                let tool_shape = built[th].shape.clone();
                let role = if at_start { Role::CapStart(Some(Source::Topo(path.segs[i].name.clone()))) } else { Role::CapEnd(Some(Source::Topo(path.segs[i].name.clone()))) };
                let tool = tool_named(tool_shape, |_| face(feature, role.clone()));
                let (sh, nm) = bool_named(ev, k::BooleanOp::Cut, &built[i], &[tool])?;
                built[i] = largest_piece(&sh, &nm).ok_or_else(|| fe("Failed to trim some segments."))?;
            }
        }
        // Trim to parts.
        if !path.closed && !trim_bodies.is_empty() {
            for si in [0usize, n - 1] {
                let tools: Vec<NamedShape> = trim_bodies.iter().map(|s| tool_named(s.clone(), |_| face(feature, Role::CapEnd(Some(Source::Topo(path.segs[si].name.clone())))))).collect();
                let (sh, nm) = bool_named(ev, k::BooleanOp::Cut, &built[si], &tools)?;
                built[si] = largest_piece(&sh, &nm).ok_or_else(|| fe("Failed to trim some segments."))?;
            }
        }
        // Parts: one per segment, tangent runs merged if requested.
        let mut groups: Vec<Vec<usize>> = Vec::new();
        for i in 0..n {
            let join_prev = i > 0 && merge_tangent && tangent_join[i - 1];
            if join_prev {
                groups.last_mut().unwrap().push(i);
            } else {
                groups.push(vec![i]);
            }
        }
        if path.closed && merge_tangent && tangent_join[n - 1] && groups.len() > 1 {
            let first = groups.remove(0);
            groups.last_mut().unwrap().extend(first);
        }
        // Numbered as std sweeps them (live frame-l: the first selected line is Part 1, the one before it Part 2).
        groups.sort_by_key(|g| g.iter().map(|i| path.sweep_rank(*i)).min());
        for g in groups {
            let id = BodyId { feature, index: (pi * 1000 + g[0]) as u32 };
            if g.len() == 1 {
                super::helpers_a::push_body(ev, id.clone(), BodyKind::Solid, built[g[0]].shape.clone(), built[g[0]].names.faces.clone());
            } else {
                // Std createComposites: a tangent run's segments stay bodies of their own in a closed composite part
                // (live fr121-top-loop: "Composite parts (1)" for the front line, the fillet's arc and the left line;
                // they take no part name, the next member is Part 10).
                for &i in &g {
                    let seg = BodyId { feature, index: (1_000_000 + pi * 1000 + i) as u32 };
                    ev.ctx.bodies.push(Arc::new(Body::new(seg, String::new(), BodyKind::Solid, built[i].shape.clone(), built[i].names.faces.clone(), 0, feature)));
                }
                let first = ev.ctx.bodies.len() - g.len();
                let idx: Vec<usize> = (first..ev.ctx.bodies.len()).collect();
                super::refgeom::make_composite(ev, &idx, true, id.index)?;
            }
            let s0 = &path.segs[g[0]];
            let straight = g.len() == 1 && s0.line;
            let member = FrameMember {
                feature,
                kind: MemberKind::Segment,
                standard: profile.standard.clone(),
                description: profile.description.clone(),
                axis: straight.then_some((s0.start, s0.t0)),
                path_length: g.iter().map(|i| path.segs[*i].length).sum(),
            };
            ev.ctx.frame_members.insert(id, Arc::new(member));
        }
    }
    Ok(())
}

/// A straight member's side edges running along its path, as std's sweep makes them (an extrude's run back toward the
/// sketch): c2-hgr-riser-weldment's Linear pattern 1 steps up a post swept down, opposite its long edge.
fn along_path(shape: &Shape, t0: DVec3) -> FResult<Shape> {
    let flip: Vec<Shape> = shape
        .edges()
        .into_iter()
        .filter(|e| e.edge_info().is_ok_and(|i| matches!(i.curve, k::Curve::Line { .. }) && (i.end - i.start).normalize_or_zero().dot(t0) < -1.0 + 1e-9))
        .collect();
    if flip.is_empty() {
        return Ok(shape.clone());
    }
    Ok(k::reverse_edge_curves(shape, &flip)?)
}

/// Largest solid of a result (with its face names).
fn largest_piece(shape: &Shape, names: &[Name]) -> Option<NamedShape> {
    let pieces = crate::regen::eval::split_solids(shape, names, None);
    pieces.into_iter().filter(|p| p.shape.count(ShapeType::Solid) > 0).max_by(|a, b| a.shape.volume().unwrap_or(0.0).total_cmp(&b.shape.volume().unwrap_or(0.0)))
}

/// Replace a body's shape keeping its id, name and color.
fn set_body(ev: &mut EvalCtx, bi: usize, p: NamedShape) {
    let old = ev.ctx.bodies[bi].clone();
    ev.ctx.bodies[bi] = Arc::new(Body::new(old.id.clone(), old.name.clone(), old.kind, p.shape, p.names.faces, old.color, ev.feature));
}

// ------------------------------------------------------------------ frame trim

/// std's FRAME_TRIM_FAILED.
const TRIM_FAILED: &str = "Failed to trim some segments.";

fn push_trim_failed(ev: &mut EvalCtx) {
    if !ev.infos.iter().any(|i| i == TRIM_FAILED) {
        ev.infos.push(TRIM_FAILED.into());
    }
}

const LENGTHWISE_TRIM: &str = "Trim produces start face adjacent to an end face.";

pub fn frame_trim(ev: &mut EvalCtx) -> FResult<()> {
    let feature = ev.feature;
    if ev.is("trimType", "FACE") {
        let targets = ev.resolve_bodies(ev.query("targets"));
        if targets.is_empty() {
            return crate::regen::eval::err_at(&["targets"], "Select frame segments to trim.");
        }
        let Some(r) = ev.query("tool").first().cloned() else { return crate::regen::eval::err_at(&["tool"], "Select face, plane, or mate connector to trim to.") };
        // A surface body trims by its face, and goes (std's opSplitPart, keepTools off; c2-cov2-frame-corners-trim-endcap-gusset's
        // Trim face tool extents).
        let sheet = matches!(r, Reference::Body(_)).then(|| ev.resolve_bodies(std::slice::from_ref(&r))).into_iter().flatten().find(|&b| ev.ctx.bodies[b].kind == BodyKind::Surface);
        let faces: Vec<Shape> = match sheet {
            Some(b) => ev.ctx.bodies[b].shape.faces(),
            None => ev.resolve_faces(std::slice::from_ref(&r)).into_iter().filter_map(|(b, f)| ev.face_shape(b, f).ok()).collect(),
        };
        let plane = ev.resolve_plane(&r).map(|p| (p.origin, p.normal)).or_else(|| match faces.as_slice() {
            [f] => f.face_plane().ok().flatten().and_then(|p| Some((p.origin, f.normal_at_point(f.centroid().ok()?).ok()?))),
            _ => None,
        });
        let Some((origin, normal)) = plane else { return err("Only planar faces, planes and mate connectors can be used to trim") };
        // std faceTrim: opSplitPart keeps the front (the tool's normal side; Flip: the back); Use tool extents splits
        // only inside the face's boundary (a construction plane is whole).
        let removed = if ev.bool("flipTrim") { normal } else { -normal };
        let big = ev.model_extent();
        let within = match faces.as_slice() {
            [f] if ev.bool("useToolExtents") => Some(k::extrude(f, removed * big)?.shape),
            _ => None,
        };
        for bi in targets {
            let body = ev.ctx.bodies[bi].clone();
            let ex = removed.any_orthonormal_vector();
            let bx = match &within {
                Some(prism) => prism.clone(),
                None => oriented_box(origin, ex, removed.cross(ex), [-big, big], [-big, big], [0.0, big])?,
            };
            let tool = tool_named(bx, |i| face(feature, Role::New(i)));
            let (sh, nm) = bool_named(ev, k::BooleanOp::Cut, &super::sheetmetal_util::body_named(&body), &[tool])?;
            let piece = largest_piece(&sh, &nm).ok_or_else(|| fe(TRIM_FAILED))?;
            if cut_lengthwise(&piece)? {
                return err(LENGTHWISE_TRIM);
            }
            // Nothing cut (live ft63-face-bounds: the face's boundary misses the part): OK with std's info.
            if (piece.shape.volume().unwrap_or(0.0) - body.shape.volume().unwrap_or(0.0)).abs() < 1e-15 {
                push_trim_failed(ev);
            }
            set_body(ev, bi, piece);
        }
        if let Some(b) = sheet {
            let id = ev.ctx.bodies[b].id.clone();
            super::helpers_a::remove_bodies(ev, &[id]);
        }
        return Ok(());
    }
    let groups: Vec<Vec<usize>> = ev.params.array("frameGroups").iter().map(|g| ev.resolve_bodies(g.query("frames"))).collect();
    if groups.iter().filter(|g| !g.is_empty()).count() < 2 {
        return err("Select at least two frame groups.");
    }
    let originals: Vec<Shape> = ev.ctx.bodies.iter().map(|b| b.shape.clone()).collect();
    for gi in 1..groups.len() {
        let tools_idx: Vec<usize> = groups[..gi].iter().flatten().copied().collect();
        for &bi in &groups[gi] {
            if tools_idx.contains(&bi) {
                continue;
            }
            let body = ev.ctx.bodies[bi].clone();
            let tools: Vec<NamedShape> = tools_idx
                .iter()
                .map(|&t| {
                    let tb = &ev.ctx.bodies[t];
                    let names: Vec<Name> = tb.faces.iter().map(|n| face(feature, Role::Generated(n.clone()))).collect();
                    NamedShape::new(originals[t].clone(), names)
                })
                .collect();
            let (sh, nm) = bool_named(ev, k::BooleanOp::Cut, &super::sheetmetal_util::body_named(&body), &tools)?;
            let piece = largest_piece(&sh, &nm).ok_or_else(|| fe(format!("{} was fully trimmed away", body.name)))?;
            // Live ft63-groups-overlap: a member on the other's edge, cut along its length.
            if cut_lengthwise(&piece)? {
                return err(LENGTHWISE_TRIM);
            }
            if (piece.shape.volume().unwrap_or(0.0) - body.shape.volume().unwrap_or(0.0)).abs() < 1e-15 {
                // std doOneBoolean's FRAME_TRIM_FAILED, as an info (live ft63-groups-two: OK, nothing trimmed).
                push_trim_failed(ev);
            }
            // No vertex left where a tool only touched an edge (live c2-cov2-frame-corners-trim-endcap-gusset's Part 12:
            // 64 edges, not 66).
            let joined = k::unify_edges(&piece.shape)?;
            let names = ev.name_result(&[&piece.names], &joined.history, &joined.shape, &BTreeMap::new(), None);
            set_body(ev, bi, NamedShape::new(joined.shape, names));
        }
    }
    Ok(())
}

/// std validateBeamAttributes' FRAME_LENGTHWISE_TRIM: a cut along the member leaves a new face between its start and
/// end faces (live ft103-face-top: Part 1 trimmed to the Top plane through its axis).
fn cut_lengthwise(piece: &NamedShape) -> FResult<bool> {
    for (i, n) in piece.names.faces.iter().enumerate() {
        if !matches!(root_role(n), Some(Role::New(_) | Role::Generated(_))) {
            continue;
        }
        let around: Vec<Option<&Role>> = piece.shape.adjacent_faces(i)?.into_iter().map(|a| piece.names.faces.get(a).and_then(|m| root_role(m))).collect();
        if around.iter().any(|r| matches!(r, Some(Role::CapStart(_)))) && around.iter().any(|r| matches!(r, Some(Role::CapEnd(_)))) {
            return Ok(true);
        }
    }
    Ok(false)
}

// ------------------------------------------------------------------ gusset

/// A face's role before any splits.
fn root_role(n: &TopoName) -> Option<&Role> {
    let mut cur = n;
    while let TopoName::Split { parent, .. } = cur {
        cur = parent;
    }
    match cur {
        TopoName::Face { role, .. } => Some(role),
        _ => None,
    }
}

fn is_cap(n: &TopoName) -> bool {
    matches!(root_role(n), Some(Role::CapStart(_) | Role::CapEnd(_)))
}

pub fn gusset(ev: &mut EvalCtx) -> FResult<()> {
    let refs = ev.query("edges").to_vec();
    if refs.is_empty() {
        return crate::regen::eval::err_at(&["edges"], "Select linear edge on the frame segment cut face to create gusset.");
    }
    let len = ev.length("length")?;
    let th = ev.length("thickness")?;
    if len <= 0.0 || th <= 0.0 {
        return crate::regen::eval::err_at(&["length", "thickness"], "Error regenerating: a parameter is out of range.");
    }
    // std getAlignedOffset (live ui-parity gusset-rectangle-aligned: Aligned with no entity fails, its field red).
    if ev.is("gussetPosition", "ALIGNED") && ev.query("alignedReference").is_empty() {
        return crate::regen::eval::err_at(&["alignedReference"], "Select a linear edge to align to.");
    }
    let feature = ev.feature;
    let mut count = 0u32;
    // std getOffsetDirection: every gusset moves along the last edge picked (c2-cov2-frame-corners' Gusset offset flipped).
    let mut along: Option<DVec3> = None;
    let line = |ev: &EvalCtx, r: &Reference| -> Option<(DVec3, DVec3)> {
        let &(b, i) = ev.resolve_edges(std::slice::from_ref(r)).first()?;
        super::sheetmetal_util::line_of(&ev.ctx.bodies[b].shape.sub_shape(ShapeType::Edge, i).ok()?)
    };
    let aligned = match (ev.is("gussetPosition", "ALIGNED"), refs.first(), ev.query("alignedReference").first()) {
        (true, Some(r), Some(ar)) => match line(ev, r).zip(line(ev, ar)) {
            Some(((p, q), (a0, a1))) => {
                let (m, e, d) = ((p + q) * 0.5, (q - p).normalize(), (a1 - a0).normalize());
                // std's intersection(Line, Line): parallel or skew lines have no point (live gu78-aligned-flip: the
                // first edge and the alignment edge red).
                if e.cross(d).length() < 1e-8 || (a0 - m).dot(e.cross(d)).abs() > 1e-8 {
                    return crate::regen::eval::err_at(&["edges", "alignedReference"], crate::regen::custom_features::error_text("GUSSET_ALIGNMENT_NO_INTERSECTION"));
                }
                let n = e.cross(d).cross(d);
                Some(e * ((a0 - m).dot(n) / e.dot(n)))
            }
            None => None,
        },
        _ => None,
    };
    for r in refs.iter().rev() {
        let Some(&(bi, ei)) = ev.resolve_edges(std::slice::from_ref(r)).first() else { return crate::regen::eval::err_at(&["edges"], "Select linear edge on the frame segment cut face to create gusset.") };
        let body = ev.ctx.bodies[bi].clone();
        let edge = body.shape.sub_shape(ShapeType::Edge, ei)?;
        // An edge along a tube, off its end faces (live gu126-not-corner).
        let on_end = body.shape.edge_faces()?.get(ei).is_some_and(|fs| fs.iter().any(|&fi| body.faces.get(fi as usize).is_some_and(|n| is_cap(n))));
        if !on_end {
            return crate::regen::eval::err_at(&["edges"], crate::regen::custom_features::error_text("SWEPT_EDGE_SELECTED"));
        }
        let Some((p, q)) = super::sheetmetal_util::line_of(&edge) else { return err("Cannot fit a gusset for the highlighted edge(s).") };
        let e = (q - p).normalize();
        let m = (p + q) * 0.5;
        let ename = body.edges[ei].clone();
        // Candidate base faces: planar, containing the edge line, not caps.
        let mut cands: Vec<(usize, DVec3, DVec3)> = Vec::new();
        for (bj, b) in ev.ctx.bodies.iter().enumerate() {
            if b.kind != BodyKind::Solid {
                continue;
            }
            for (fi, f) in b.shape.faces().iter().enumerate() {
                if is_cap(&b.faces[fi]) {
                    continue;
                }
                let Some((c, n)) = plane_of(f) else { continue };
                if n.dot(e).abs() > 1e-6 || (p - c).dot(n).abs() > 1e-7 || (q - c).dot(n).abs() > 1e-7 {
                    continue;
                }
                // The face must touch the edge line.
                let Ok(d) = k::distance(f, &edge) else { continue };
                if d.distance > 1e-7 {
                    continue;
                }
                let mut dir = e.cross(n).normalize();
                if (c - m).dot(dir) < 0.0 {
                    dir = -dir;
                }
                if !cands.iter().any(|x| x.1.dot(n) > 1.0 - 1e-9) {
                    cands.push((bj, n, dir));
                }
            }
        }
        let mut pair = None;
        'search: for a in 0..cands.len() {
            for b in 0..cands.len() {
                let (na, da) = (cands[a].1, cands[a].2);
                let (nb, db) = (cands[b].1, cands[b].2);
                if a != b && na.cross(nb).length() > 1e-6 && na.dot(db) > 1e-6 && nb.dot(da) > 1e-6 {
                    pair = Some((da, db));
                    break 'search;
                }
            }
        }
        let Some((d1, d2)) = pair else { return err("Cannot fit a gusset for the highlighted edge(s).") };
        let (d1, d2) = if ev.bool("shouldFlipBaseSides") { (d2, d1) } else { (d1, d2) };
        let pts: Vec<DVec3> = if ev.is("gussetType", "RECTANGLE") {
            let far = m + d1 * len + d2 * len;
            if ev.bool("chamfer") {
                let c = ev.length("chamferSize")?;
                if c >= len {
                    return err("Chamfer size cannot exceed the gusset size.");
                }
                vec![m, m + d1 * len, far - d2 * c, far - d1 * c, m + d2 * len]
            } else {
                vec![m, m + d1 * len, far, m + d2 * len]
            }
        } else {
            vec![m, m + d1 * len, m + d2 * len]
        };
        // Position along the edge.
        let off = ev.length("offset").unwrap_or(0.0) * if ev.bool("shouldFlipOffset") { -1.0 } else { 1.0 };
        let mut s0 = -th * 0.5;
        // std getAlignedOffset: from the first edge's middle to where its line meets the alignment edge's; the plate
        // goes from there back towards the middle (Flip: away from it).
        if let Some(aligned) = aligned {
            let s_al = aligned.dot(e);
            let away = (s_al >= 0.0) == ev.bool("shouldFlipAlignment");
            s0 = if away { s_al } else { s_al - th };
        }
        let along = *along.get_or_insert(e);
        let base: Vec<DVec3> = pts.iter().map(|x| *x + e * s0 + along * off).collect();
        // std's createMidpointManipulator / createLengthManipulator, on the last edge picked: the offset along the
        // edge from the gusset's place before it, and the size from the plate's middle across to its far side.
        if count == 0 {
            use crate::display::FeatureManipulator as M;
            let flip = ev.bool("shouldFlipOffset");
            let mid = e * (th * 0.5);
            ev.manipulators.push(("Offset manipulator".into(), M::Linear { base: m + e * (s0 + th * 0.5), direction: -e, offset: if flip { off.abs() } else { -off.abs() }, min: f64::NEG_INFINITY, max: f64::INFINITY, secondary: false, tangential: false, primary: Some("offset".into()) }));
            let (from, dir) = if ev.is("gussetType", "RECTANGLE") {
                let c = if ev.bool("chamfer") { ev.length("chamferSize").unwrap_or(0.0) } else { 0.0 };
                (base[0] + d1 * (len - c) * 0.5, d2)
            } else {
                (base[0], d1)
            };
            ev.manipulators.push(("Length manipulator".into(), M::Linear { base: from + mid, direction: dir, offset: len, min: 0.0, max: f64::INFINITY, secondary: false, tangential: false, primary: Some("length".into()) }));
        }
        let wire = k::make_polyline(&base, true)?;
        let fshape = k::make_face_from_wire(&wire, true)?;
        let n_edges = fshape.count(ShapeType::Edge);
        let frame = crate::display::PlaneFrame { origin: base[0], x: d1, y: e.cross(d1), normal: e };
        let prof = Profile { shape: fshape, frame, edge_sources: (0..n_edges).map(|i| piece_source(&ename, feature, i as u16)).collect(), key: Source::Topo(ename.clone()), from_face: false };
        let res = k::extrude(&prof.shape, e * th)?;
        let names = sweep_names(ev, &prof, &res, true, true);
        let id = BodyId { feature, index: count };
        count += 1;
        super::helpers_a::push_body(ev, id.clone(), BodyKind::Solid, res.shape, names);
        let desc = format!("Gusset {}", noshape_units::format_quantity(noshape_units::Quantity::meters(th), ev.units));
        ev.ctx.frame_members.insert(id, Arc::new(FrameMember { feature, kind: MemberKind::Gusset, standard: String::new(), description: desc, axis: None, path_length: 0.0 }));
    }
    Ok(())
}

// ------------------------------------------------------------------ end cap

const INVALID_CAP_FACE: &str = "Invalid selection. Select either end or start face of frame segment to build a cap.";

pub fn end_cap(ev: &mut EvalCtx) -> FResult<()> {
    let refs = ev.query("faces").to_vec();
    if refs.is_empty() {
        return crate::regen::eval::err_at(&["faces"], "Select frame segment start or end face to create endcap.");
    }
    let feature = ev.feature;
    let t = ev.length("thickness")?;
    let ptype = ev.enum_("profileType").to_string();
    for (count, r) in refs.iter().enumerate() {
        let Some(&(bi, fi)) = ev.resolve_faces(std::slice::from_ref(r)).first() else { return crate::regen::eval::err_at(&["faces"], "Select frame segment start or end face to create endcap.") };
        let body = ev.ctx.bodies[bi].clone();
        let f = body.shape.sub_shape(ShapeType::Face, fi)?;
        let Some(pl) = f.face_plane()? else { return crate::regen::eval::err_at(&["faces"], INVALID_CAP_FACE) };
        let n = pl.unit_normal();
        let fname = body.faces[fi].clone();
        // std's isCapFace: a member's swept wall is no end (live ec123-perp, ec73-side-face).
        if matches!(root_role(&fname), Some(Role::Side(_))) {
            return crate::regen::eval::err_at(&["faces"], INVALID_CAP_FACE);
        }
        let frame_plane = k::Plane::new(f.centroid()?, n, pl.unit_x());
        let wires = f.wires();
        let outer = outer_wire(&f).ok_or_else(|| fe("The face has no boundary"))?;
        // Where the cap's side starts before its offset: a boundary edge's middle and the way out of the profile.
        let mut side: Option<(DVec3, DVec3)> = None;
        let (profile_face, start_shift, dir) = match ptype.as_str() {
            "INTERNAL" => {
                if wires.len() != 2 {
                    return crate::regen::eval::err_at(&["faces"], "Only frame segments with one internal profile can be capped.");
                }
                let inner = wires.into_iter().find(|w| !w.is_same(&outer)).ok_or_else(|| fe("The face has no inner boundary"))?;
                let mut fc = k::make_face_from_wire(&inner, true)?;
                let off = ev.length("internalOffsetDistance").unwrap_or(0.0);
                if off > 1e-12 {
                    let w = k::offset_wire_2d(&fc, -off, k::JoinType::Intersection, false)?;
                    fc = k::make_face_from_wire(&w, true)?;
                }
                let inset = ev.length("internalShiftDistance").unwrap_or(0.0);
                (fc, -n * inset, -n)
            }
            _ => {
                let off = ev.length("offsetDistance").unwrap_or(0.0);
                let grow = if off <= 1e-12 { 0.0 } else if ev.bool("offsetDirection") { -off } else { off };
                let mut circled = false;
                let mut fc = match ptype.as_str() {
                    "RECTANGLE" | "CIRCLE" => {
                        let mut lo = DVec2::splat(f64::INFINITY);
                        let mut hi = DVec2::splat(f64::NEG_INFINITY);
                        let mut samples: Vec<DVec3> = Vec::new();
                        for e in outer.edges() {
                            if let Ok(info) = e.edge_info() {
                                for i in 0..=16 {
                                    if let Ok(p) = e.point_at(info.first_param + (info.last_param - info.first_param) * i as f64 / 16.0) {
                                        samples.push(p);
                                    }
                                }
                            }
                        }
                        for p in &samples {
                            let q = frame_plane.to_local(*p);
                            lo = lo.min(q);
                            hi = hi.max(q);
                        }
                        if ptype == "RECTANGLE" {
                            k::make_plane_face(&frame_plane, lo.x, hi.x, lo.y, hi.y)?
                        } else {
                            let c = (lo + hi) * 0.5;
                            // std generateProfileCircle: the farthest point of its "inner face", the second largest loop (by
                            // its box's diagonal) when there are more (a tube's inside), else the outside.
                            let diagonal = |w: &Shape| w.bounding_box(false).map_or(0.0, |b| (b.max - b.min).length());
                            let mut loops = wires.clone();
                            loops.sort_by(|a, b| diagonal(b).total_cmp(&diagonal(a)));
                            let reach = loops.get(1).unwrap_or(&outer);
                            let mut far: Vec<DVec3> = Vec::new();
                            for e in reach.edges() {
                                if let Ok(info) = e.edge_info() {
                                    far.extend((0..=16).filter_map(|i| e.point_at(info.first_param + (info.last_param - info.first_param) * i as f64 / 16.0).ok()));
                                }
                            }
                            let rad = far.iter().map(|p| (frame_plane.to_local(*p) - c).length()).fold(0.0, f64::max);
                            // Its offset is the circle's own radius (OCCT's wire offset of a lone circle crashed: c2-cov2-frame-corners'
                            // End cap circle offset flipped).
                            if rad + grow <= 1e-9 {
                                return err_at(&["offsetDistance"], "The offset is larger than the profile.");
                            }
                            circled = true;
                            k::make_face_2d(&frame_plane, &[k::Segment2d::Circle { center: c, radius: rad + grow }], &[])?
                        }
                    }
                    _ => k::make_face_from_wire(&outer, true)?,
                };
                if let Some(e) = fc.edges().first()
                    && let Ok(info) = e.edge_info()
                {
                    let mid = (info.first_param + info.last_param) * 0.5;
                    if let (Ok(q), Ok(tq)) = (e.point_at(mid), e.tangent_at(mid)) {
                        let out = tq.cross(n).normalize_or_zero();
                        let out = if (q - frame_plane.origin).dot(out) < 0.0 { -out } else { out };
                        // (The manipulator starts on the side before its offset.)
                        side = Some((if circled { q - out * grow } else { q }, out));
                    }
                }
                if grow > 0.0 && !circled && let Some(grown) = grown_sharp(&fc, &frame_plane, grow) {
                    fc = grown;
                } else if grow != 0.0 && !circled {
                    let w = k::offset_wire_2d(&fc, grow, k::JoinType::Intersection, false)?;
                    fc = k::make_face_from_wire(&w, true)?;
                }
                // std: unless Opposite direction, the member's end moves in by the thickness and the cap fills it.
                if ev.bool("thicknessDirection") { (fc, DVec3::ZERO, n) } else { (fc, -n * t, n) }
            }
        };
        if ptype != "INTERNAL" && !ev.bool("thicknessDirection") {
            let fb = f.bounding_box(false)?;
            let r = (fb.max - fb.min).length() + 1e-4;
            let (ex, ey) = (frame_plane.unit_x(), frame_plane.unit_y());
            let bx = oriented_box(frame_plane.origin - n * t, ex, ey, [-r, r], [-r, r], [0.0, t + r])?;
            let tool = tool_named(bx, |i| face(feature, Role::New(i)));
            let (sh, nm) = bool_named(ev, k::BooleanOp::Cut, &super::sheetmetal_util::body_named(&body), &[tool])?;
            let piece = largest_piece(&sh, &nm).ok_or_else(|| fe("The frame segment is shorter than the end cap"))?;
            set_body(ev, bi, piece);
        }
        // std's manipulators, on the first face: the thickness from the end face (positive: Opposite direction's
        // side), the side's offset (positive: inward), or an internal cap's inset.
        if count == 0 {
            use crate::display::FeatureManipulator as M;
            let lin = |base: DVec3, direction: DVec3, offset: f64, min: f64, primary: &str| M::Linear { base, direction, offset, min, max: f64::INFINITY, secondary: false, tangential: false, primary: Some(primary.into()) };
            let origin = frame_plane.origin;
            if ptype == "INTERNAL" {
                ev.manipulators.push(("Inset manipulator".into(), lin(origin, -n, -start_shift.dot(n), 0.0, "internalShiftDistance")));
            } else {
                let flip = ev.bool("thicknessDirection");
                ev.manipulators.push(("Thickness manipulator".into(), lin(origin, n, if flip { t } else { -t }, f64::NEG_INFINITY, "thickness")));
                if let Some((q, out)) = side {
                    let off = ev.length("offsetDistance").unwrap_or(0.0);
                    ev.manipulators.push(("Offset manipulator".into(), lin(q + start_shift + dir * t * 0.5, -out, if ev.bool("offsetDirection") { off } else { -off }, f64::NEG_INFINITY, "offsetDistance")));
                }
            }
        }
        let pf = if start_shift.length() > 0.0 { profile_face.translated(start_shift)? } else { profile_face };
        let n_edges = pf.count(ShapeType::Edge);
        let frame = crate::display::PlaneFrame { origin: frame_plane.origin, x: frame_plane.unit_x(), y: frame_plane.unit_y(), normal: n };
        let prof = Profile { shape: pf, frame, edge_sources: (0..n_edges).map(|i| piece_source(&fname, feature, i as u16)).collect(), key: Source::Topo(fname.clone()), from_face: false };
        let res = k::extrude(&prof.shape, dir * t)?;
        let mut names = sweep_names(ev, &prof, &res, true, true);
        let mut shape = res.shape;
        if ptype == "RECTANGLE" && !ev.is("cornersType", "NONE") {
            let lateral: Vec<Shape> = shape.edges().into_iter().filter(|e| super::sheetmetal_util::line_of(e).is_some_and(|(a, b)| (b - a).normalize().cross(dir).length() < 1e-6)).collect();
            let r2 = if ev.is("cornersType", "FILLET") {
                k::fillet(&shape, &lateral, ev.length("cornerRadius")?)
            } else {
                k::chamfer(&shape, &lateral, k::ChamferSpec::Equal(ev.length("cornerDistance")?), &[])
            }
            .map_err(|e| fe(format!("End cap corner treatment failed: {e}")))?;
            let sn = crate::regen::eval::names_for(&shape, names);
            names = ev.name_result(&[&sn], &r2.history, &r2.shape, &BTreeMap::new(), Some(&|n: &Name| Role::Blend(n.clone())));
            shape = r2.shape;
        }
        let id = BodyId { feature, index: count as u32 };
        super::helpers_a::push_body(ev, id.clone(), BodyKind::Solid, shape, names);
        let desc = format!("End cap {}", noshape_units::format_quantity(noshape_units::Quantity::meters(t), ev.units));
        ev.ctx.frame_members.insert(id, Arc::new(FrameMember { feature, kind: MemberKind::EndCap, standard: String::new(), description: desc, axis: None, path_length: 0.0 }));
    }
    Ok(())
}

// ------------------------------------------------------------------ cut list / tag

/// Cut list: validates the selection (the table is computed on demand by
/// [`cut_list`]); stores nothing.
pub fn cutlist(ev: &mut EvalCtx) -> FResult<()> {
    let ids: Option<Vec<BodyId>> = if ev.bool("selectAllFrames") { None } else { Some(ev.resolve_bodies(ev.query("frames")).into_iter().map(|i| ev.ctx.bodies[i].id.clone()).collect()) };
    if ids.as_ref().is_some_and(|v| v.is_empty()) {
        return crate::regen::eval::err_at(&["frames"], "Select frames to create a cutlist");
    }
    if ids.is_none() && cut_list(&ev.ctx, None).is_empty() {
        return err("The selection contains no frame parts");
    }
    // Std cutlist.fs: an override row with no Column fails on that row's Column (live cl100-empty-column).
    if let Some(i) = ev.params.array("columnOverrides").iter().position(|o| o.text("column").is_empty()) {
        return Err(FeatureError {
            faulty_items: vec![format!("columnOverrides.{i}.column")],
            ..FeatureError::new(crate::regen::custom_features::error_text("FRAME_CUTLIST_COLUMN_EMPTY"))
        });
    }
    // Std createOpenComposite: an open composite part of the frames, its table's, named as any new composite part
    // ("Composite part 1", live 2299; a drawing's Cut list table inserts it). Selected parts that aren't frames go in
    // too, as std's rows with no data (cutlist.fs buildUngroupedRows; c2-hgr-riser-weldment's Cut list 2 takes the Foot).
    let frames: Vec<usize> = ev
        .ctx
        .bodies
        .iter()
        .enumerate()
        .filter(|(_, b)| b.composite.is_none() && ids.as_ref().map_or(ev.ctx.frame_members.contains_key(&b.id), |ids| ids.contains(&b.id)))
        .map(|(i, _)| i)
        .collect();
    super::refgeom::make_composite(ev, &frames, false, 0)
}

/// Tag's error with the empty fields live marks (hm1228-ps-tag-emptyred), which std doesn't name: a Frame's Sketch
/// profile, both parts of a Form.
pub fn blame_empty_tag_fields(ev: &EvalCtx, mut e: FeatureError) -> FeatureError {
    let fields: &[_] = if ev.is("tagPurpose", "FRAME") { &["sketch"] } else { &["positivePart", "negativePart"] };
    if fields.iter().all(|f| ev.query(f).is_empty()) {
        e.faulty.extend(fields);
    }
    e
}

/// Tag: metadata only (profile tags are read by name from the sketch). Form
/// tags record the form tool in the context for sheet metal Form.
pub fn tag(ev: &mut EvalCtx) -> FResult<()> {
    tag_as_std(ev).map_err(|e| blame_empty_tag_fields(ev, e))
}

fn tag_as_std(ev: &mut EvalCtx) -> FResult<()> {
    let sketch_of = |r: &Reference| match r {
        Reference::Sketch(f) | Reference::Feature(f) => Some(*f),
        Reference::SketchEntity { sketch, .. } | Reference::SketchRegion { sketch, .. } => Some(*sketch),
        _ => None,
    };
    if ev.is("tagPurpose", "FRAME") {
        // Std doTagProfile: one sketch feature that makes regions (faulty field as std's).
        let mut sketches: Vec<FeatureId> = ev.query("sketch").iter().filter_map(sketch_of).collect();
        sketches.dedup();
        if sketches.len() != 1 || !ev.ctx.sketches.iter().any(|s| s.feature == sketches[0] && !s.regions.is_empty()) {
            return err_at(&["instanceFunction"], "Select a single sketch feature. The selected feature must create sketch regions.");
        }
        return Ok(());
    }
    if !ev.is("tagPurpose", "FORM") {
        return Ok(());
    }
    let body = |ev: &EvalCtx, id: &str| ev.resolve_bodies(ev.query(id)).first().map(|&i| ev.ctx.bodies[i].id.clone());
    let add = body(ev, "positivePart");
    let remove = body(ev, "negativePart");
    if add.is_some() && add == remove {
        return err_at(&["positivePart", "negativePart"], "Select different parts to add and remove.");
    }
    if add.is_none() && remove.is_none() {
        return err("Form must be tagged with at least one part to add or remove.");
    }
    let sketch = ev.query("flatFormSketch").iter().find_map(sketch_of);
    let origin = ev.query("cSysMateConnector").first().and_then(|r| ev.resolve_connector(r)).map(|c| (c.origin, c.x, c.z));
    let feature = ev.feature;
    ev.ctx.form_tools.push(crate::sheetmetal::FormTool { feature, add, remove, sketch, origin });
    Ok(())
}
