//! Display meshes of analytic faces (lead 10-28: our own mesher, BRepMesh only for the faces it declines).
//!
//! A body is given as its edges (each sampled once here, so the two faces on an edge share its nodes and the
//! mesh stays watertight) and faces bounded by loops of those edges. Each face is meshed on its own and either
//! gets a triangulation or is declined (`None`): the kernel meshes the declined ones with BRepMesh. Meshes are in
//! the surface's own orientation (its normal; the kernel turns them for reversed faces), every boundary node a
//! mesh node.
//!
//! Faces taken so far: planes (constrained Delaunay of their boundary nodes, as the kernel's planar
//! triangulation), cylinders, cones, spheres and tori between two rims at constant v (rows of nodes zipped, as
//! the kernel's strips: a torus's or sphere's rows where its sides' nodes are; an apex or pole one node). Edges: lines and circles (arcs split as BRepMesh splits them, so a face it meshes next to
//! one meshed here shares the nodes). A declined face's edges keep the nodes they have here.

pub mod cdt;

use crate::fxhash::{HashMap, HashSet};
use crate::nurbs::{FirstDerivs, NurbsCurve, NurbsSurface, Samples};
use crate::{Curve, Use};
use glam::{DVec2, DVec3};
use std::f64::consts::{FRAC_PI_2, TAU};

/// A face's surface (the kernel reads it from OCCT's geometry).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MeshSurface {
    /// The plane through `origin` with unit `normal` (the surface's own, `xdir` × `ydir`) and unit `xdir` in it.
    Plane { origin: DVec3, normal: DVec3, xdir: DVec3 },
    /// OCCT's cylinder `origin + radius (cos u x + sin u y) + v axis` (`y` = `axis` × `xdir`, or minus that
    /// when the frame isn't `direct`): its normal is ∂u × ∂v.
    Cylinder { origin: DVec3, axis: DVec3, xdir: DVec3, direct: bool, radius: f64 },
    /// OCCT's cone `origin + (radius + v sin a) (cos u x + sin u y) + v cos a axis` (`a` the half-angle).
    Cone { origin: DVec3, axis: DVec3, xdir: DVec3, direct: bool, radius: f64, angle: f64 },
    /// OCCT's torus `origin + (radius + minor cos v) (cos u x + sin u y) + minor sin v axis`.
    Torus { origin: DVec3, axis: DVec3, xdir: DVec3, direct: bool, radius: f64, minor: f64 },
    /// OCCT's sphere `origin + radius cos v (cos u x + sin u y) + radius sin v axis` (a torus with no hole).
    Sphere { origin: DVec3, axis: DVec3, xdir: DVec3, direct: bool, radius: f64 },
    /// A B-spline (made non-periodic): [`MeshNurbs::surfaces`]`[index]`.
    Nurbs { index: u32 },
    /// OCCT's offset of a B-spline (a Shell's inner wall): [`MeshNurbs::surfaces`]`[index]` moved `by` along its unit
    /// normal ∂u × ∂v, with its parameters.
    Offset { index: u32, by: f64 },
    /// OCCT's surface of revolution: [`MeshNurbs::curves`]`[curve]` (in a plane through the axis) turned by u
    /// round the line through `origin` along unit `axis`; v is the curve's parameter. Or what lies `by` along its unit
    /// normal ∂u × ∂v from it (a revolved Shell's inner wall).
    Revolution { curve: u32, origin: DVec3, axis: DVec3, by: f64 },
    /// Any other surface: the face is declined (BRepMesh meshes it), its loops tell which edges it is on.
    Other,
}

/// The B-spline curves (edges' [`Curve::Nurbs`]) and surfaces ([`MeshSurface::Nurbs`]) of a body.
#[derive(Clone, Copy, Debug, Default)]
pub struct MeshNurbs<'a> {
    pub curves: &'a [NurbsCurve],
    pub surfaces: &'a [NurbsSurface],
    /// Per face, per loop, per use: its edge's curve on a B-spline face (in `curves`, (u, v, 0) at the edge's own
    /// parameters), where the kernel gave one.
    pub face_pcurves: &'a [Vec<Vec<Option<u32>>>],
    /// Per edge the first of its copies (a pattern's: one face's mesh serves them all, so their steps are the same); empty:
    /// each its own.
    pub copies: &'a [u32],
    /// How far its free-form edges and faces may be off (0: as the others).
    pub linear: f64,
    /// Faces the mesh is no use without: meshed first, and no face at all once one of them isn't meshed here.
    pub must: &'a [u32],
}

/// An edge: its curve (`None`: one not meshed here) between vertices `v[0]` (at parameter `t0`) and `v[1]`
/// (at `t1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeshEdge {
    pub curve: Option<Curve>,
    pub v: [u32; 2],
    pub t0: f64,
    pub t1: f64,
}

/// A face: its surface and boundary loops, each a cycle of edge uses (an outer loop first or not: the
/// triangulation tells them apart).
#[derive(Clone, Debug, PartialEq)]
pub struct MeshFace {
    pub surface: MeshSurface,
    pub loops: Vec<Vec<Use>>,
}

/// The display's deflections: `linear` the largest chord to surface distance, `angular` the largest turn
/// between a segment and the tangent (radians), as BRepMesh takes them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Deflection {
    pub linear: f64,
    pub angular: f64,
}

/// An edge's nodes: points and their curve parameters, from `v[0]` to `v[1]`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EdgeNodes {
    pub points: Vec<DVec3>,
    pub params: Vec<f64>,
}

/// A face's triangulation.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FaceMesh {
    pub points: Vec<DVec3>,
    pub normals: Vec<DVec3>,
    /// Counter-clockwise about the surface normal.
    pub triangles: Vec<[u32; 3]>,
    /// Per loop, per use: the mesh nodes of the edge's nodes, from `v[0]` to `v[1]` (whatever the use's
    /// direction).
    pub edge_nodes: Vec<Vec<Vec<u32>>>,
}

/// The meshed body: nodes of the edges the meshed faces use, a mesh or `None` (declined) per face.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BodyMesh {
    pub edges: Vec<Option<EdgeNodes>>,
    pub faces: Vec<Option<FaceMesh>>,
    /// How long its edges' nodes and its faces took (the kernel's profile shows them).
    pub took: [std::time::Duration; 2],
}

/// The nodes of `edge` under `defl`, if it is a curve meshed here.
pub fn edge_nodes(vertices: &[DVec3], edge: &MeshEdge, defl: Deflection) -> Option<EdgeNodes> {
    edge_nodes_with(vertices, edge, defl, MeshNurbs::default())
}

/// [`edge_nodes`] with the body's B-spline curves.
pub fn edge_nodes_with(vertices: &[DVec3], edge: &MeshEdge, defl: Deflection, nurbs: MeshNurbs) -> Option<EdgeNodes> {
    let (a, b) = (*vertices.get(edge.v[0] as usize)?, *vertices.get(edge.v[1] as usize)?);
    match edge.curve {
        Some(Curve::Nurbs { index, t0, t1 }) => nurbs_edge_nodes(nurbs.curves.get(index as usize)?, a, b, t0, t1, defl),
        Some(Curve::Line) => Some(EdgeNodes { points: vec![a, b], params: vec![edge.t0, edge.t1] }),
        // A cone's apex or a sphere's pole: its point at both ends (its parameters are the surface's u there).
        Some(Curve::Degenerate) if edge.v[0] == edge.v[1] => Some(EdgeNodes { points: vec![a, a], params: vec![edge.t0, edge.t1] }),
        Some(Curve::Circle { radius, .. }) => {
            // BRepMesh's split, equal steps; the ends are the vertices.
            let arc = edge.t1 - edge.t0;
            // (A chamfer's corner on a round of its own size ends in an arc of 1e-10 m: one step, no one sees its sag. Not
            // a whole circle: that would leave nothing of it.)
            let tiny = radius <= 1e-7;
            if !(arc > 0.0 && arc <= std::f64::consts::TAU + 1e-9 && radius > 0.0) || tiny && edge.v[0] == edge.v[1] {
                return None;
            }
            let n = if tiny { 1 } else { arc_steps(arc, radius, defl) };
            circle_nodes(vertices, edge, &(0..=n).map(|k| k as f64 * ((edge.t1 - edge.t0) / n as f64)).collect::<Vec<_>>())
        }
        Some(conic @ (Curve::Ellipse { .. } | Curve::Hyperbola { .. } | Curve::Parabola { .. })) => {
            // Steps of its parameter by its bending where they are (half the deflections, as a circle's): a chord's
            // sag under `|P''| h² / 8`, a step's turn (`|P' × P''| / |P'|²` per unit of t) under the angle; spread by their
            // density over the range, as a B-spline face's grid steps.
            let arc = edge.t1 - edge.t0;
            let good = match conic {
                Curve::Ellipse { major, minor, .. } => arc <= std::f64::consts::TAU + 1e-9 && minor > 1e-7 && major >= minor,
                // (An arc of an open curve; its point far out is past an f64.)
                Curve::Hyperbola { major, minor, .. } => edge.v[0] != edge.v[1] && major > 1e-7 && minor > 1e-7 && edge.t0.abs().max(edge.t1.abs()) < 50.0,
                Curve::Parabola { focal, .. } => edge.v[0] != edge.v[1] && focal > 1e-7 && edge.t1.is_finite(),
                _ => false,
            };
            if !(arc > 0.0 && good) {
                return None;
            }
            let (lin, ang) = (0.5 * defl.linear, 0.5 * defl.angular);
            let density = |t: f64| {
                let [_, first, second] = conic_at(&conic, t).unwrap_or_default();
                let turn = first.cross(second).length() / first.length_squared();
                1.0 / (8.0 * lin / second.length()).sqrt().min(ang / turn).max(1e-7 / first.length())
            };
            const SAMPLES: usize = 256;
            let dt = arc / SAMPLES as f64;
            let mut at = Vec::with_capacity(SAMPLES + 1);
            at.push(0.0);
            for k in 0..SAMPLES {
                // (The denser end of each sample: the bending peaks at the axes' ends.)
                let d = density(edge.t0 + k as f64 * dt).max(density(edge.t0 + (k + 1) as f64 * dt));
                at.push(at[k] + d * dt);
            }
            let total = at[SAMPLES];
            let n = (total.ceil().min(1e6) as usize).max(3);
            let mut points = Vec::with_capacity(n + 1);
            let mut params = Vec::with_capacity(n + 1);
            let mut k = 0;
            for i in 0..=n {
                let t = if i == n {
                    edge.t1
                } else {
                    let c = total * i as f64 / n as f64;
                    while k + 1 < SAMPLES && at[k + 1] < c {
                        k += 1;
                    }
                    edge.t0 + (k as f64 + ((c - at[k]) / (at[k + 1] - at[k]).max(1e-300)).clamp(0.0, 1.0)) * dt
                };
                params.push(t);
                points.push(match i {
                    0 => a,
                    _ if i == n => b,
                    _ => conic_at(&conic, t)?[0],
                });
            }
            Some(EdgeNodes { points, params })
        }
        _ => None,
    }
}

/// A B-spline edge's piece shorter than this part of the linear deflection, and than this (metres), is one step however
/// much it turns (an intersection's end may curl through a right angle within micrometres: a node every 0.1 µm).
const CURL: f64 = 0.05;
const CURL_MOST: f64 = 5e-6;

/// A B-spline edge's nodes from `t0` (vertex `a`) to `t1` (vertex `b`): each knot span split in halves until a
/// piece's chord is within half the linear deflection of the curve at its middle and its ends' tangents turn less
/// than half the angular one (BRepMesh's tangential deflection takes half of each too).
fn nurbs_edge_nodes(c: &NurbsCurve, a: DVec3, b: DVec3, t0: f64, t1: f64, defl: Deflection) -> Option<EdgeNodes> {
    let (lo, hi) = c.range();
    // (An edge may end a hair past its curve's end, a STEP file's by 1.5e-7: the end itself then.)
    let past = 1e-6 * (hi - lo).abs().max(1.0);
    if !(t0.is_finite() && t1.is_finite()) || t0.min(t1) < lo - past || t0.max(t1) > hi + past {
        return None;
    }
    let (t0, t1) = (t0.clamp(lo, hi), t1.clamp(lo, hi));
    if t0 == t1 {
        return None;
    }
    // BRepMesh's split (BRepMesh_CurveTessellator, GCPnts_TangentialDeflection): half the deflections, a step turning
    // at most that angle and its middle within that of the chord.
    let (lin, ang, curl) = (0.5 * defl.linear, 0.5 * defl.angular, (CURL * defl.linear).min(CURL_MOST));
    let (s0, s1) = (t0.min(t1), t0.max(t1));
    let span = s1 - s0;
    // Breaks: the ends and the knots where the curve may kink (as often as the degree).
    let mut breaks = vec![t0];
    let mut kinks: Vec<f64> = c.knots.chunk_by(|x, y| x == y).filter(|k| k.len() >= c.degree.max(1)).map(|k| k[0]).filter(|&k| k > s0 + 1e-12 * span && k < s1 - 1e-12 * span).collect();
    if t1 < t0 {
        kinks.reverse();
    }
    breaks.extend(kinks);
    breaks.push(t1);
    // Marched from each node: the step its turn rate (|C' × C''| / |C'|², radians a parameter) and its sag
    // (curvature |C' × C''| / |C'|³, chord L sags L² κ / 8) allow, checked by the tangents' turn, the middle's offset
    // from the chord and the middle's tangent against it; shortened until it passes.
    // (At a kink the tangent on the step's own side: the other side's halves the step before it without end.)
    let kinked = breaks.len() > 2;
    let ends = breaks.clone();
    let from_inside = |x: f64, y: f64| if kinked && ends.iter().any(|e| (e - x).abs() <= 1e-12 * span) { c.derivs(x + 1e-6 * (y - x)) } else { c.derivs(x) };
    let fits = |x: f64, y: f64| -> bool {
        let (px, py, pm) = (from_inside(x, y), from_inside(y, x), c.derivs(0.5 * (x + y)));
        let chord = py[0] - px[0];
        let turn = px[1].angle_between(py[1]);
        let off = (pm[0] - 0.5 * (px[0] + py[0])).length();
        let skew = pm[1].angle_between(chord);
        // (A whole closed edge ends where it starts, its tangents alike: not one step.)
        let whole = (pm[0] - px[0]).length() <= chord.length().max(1e-7);
        whole && chord.length() <= curl || whole && off <= lin && (turn.is_nan() || turn <= ang) && (skew.is_nan() || skew.min(std::f64::consts::PI - skew) <= 0.5 * ang)
    };
    let mut params = vec![t0];
    let mut points = vec![a];
    for w in breaks.windows(2) {
        let (from, to) = (w[0], w[1]);
        let dir = (to - from).signum();
        let mut u = from;
        let most = (to - from).abs();
        while (to - u) * dir > 1e-12 * span {
            let d = from_inside(u, to);
            let speed = d[1].length();
            let bend = d[1].cross(d[2]).length();
            let mut h = most;
            if speed > 0.0 && bend > 0.0 {
                h = h.min(ang * speed * speed / bend);
                h = h.min((8.0 * lin * speed / bend).sqrt()).max(curl / speed);
            }
            let left = (to - u).abs();
            // No sliver at the end: the rest in one step, or two equal ones.
            if h >= left {
                h = left;
            } else if h > 0.5 * left {
                h = 0.5 * left;
            }
            h = h.max(span * 1e-9);
            let mut tries = 0;
            let mut too_long = None;
            while !fits(u, u + dir * h) && tries < 40 {
                too_long = Some(h);
                h *= 0.7;
                tries += 1;
            }
            // Back up towards the step that failed: the longest that fits, within a few percent (cut by 0.7 alone,
            // steps were up to 30 % short: a thread's helical edges 18 % finer than BRepMesh's, and its faces as
            // many triangles more).
            if let Some(mut long) = too_long {
                for _ in 0..4 {
                    let mid = 0.5 * (h + long);
                    if fits(u, u + dir * mid) {
                        h = mid;
                    } else {
                        long = mid;
                    }
                }
                // No sliver left at the end of the span: the rest in two equal steps.
                let left = (to - u).abs();
                if left - h < 0.3 * h && left > h {
                    h = 0.5 * left;
                }
            }
            u = if (to - (u + dir * h)) * dir <= 1e-12 * span { to } else { u + dir * h };
            params.push(u);
            points.push(c.at(u));
            // (A million: a displacement map's rim at 1024² wiggles past 100 000 nodes; an edge's grow with the map's
            // side, not its area.)
            if params.len() > 1_000_000 || (params.len() % 4096 == 0 && crate::cancelled()) {
                return None;
            }
        }
    }
    // The ends are the vertices (within the edge's tolerance of the curve's).
    *points.last_mut()? = b;
    Some(EdgeNodes { points, params })
}

/// A round face's edge all along a circle round an axis (the face's, or its tube's): a circle, or a spline within
/// [`RIM_OFF`] of one.
struct Rim {
    edge: u32,
    /// How far it turns.
    span: f64,
    radius: f64,
    center: DVec3,
    axis: DVec3,
    /// Where it starts, the way round the axis: how far from `zero`.
    from: f64,
    /// Whether its own way is against the axis's.
    turned: bool,
    /// A spline's nodes: how far it has turned at each, from its own start.
    spline: Option<Vec<f64>>,
}

impl Rim {
    fn new(vertices: &[DVec3], edges: &[MeshEdge], nodes: &[Option<EdgeNodes>], edge: u32, origin: DVec3, axis: DVec3, zero: DVec3) -> Option<Rim> {
        let e = &edges[edge as usize];
        match e.curve {
            Some(Curve::Circle { center, normal, radius, .. }) => {
                if normal.cross(axis).length() >= 1e-9 || (center - origin).reject_from_normalized(axis).length() >= 1e-9 * radius.max(1e-3) {
                    return None;
                }
                let ends = e.v.map(|v| vertices[v as usize] - center);
                let turned = normal.dot(axis) < 0.0;
                let from = turn_between(zero, if turned { ends[1] } else { ends[0] }, axis);
                Some(Rim { edge, span: e.t1 - e.t0, radius, center, axis, from, turned, spline: None })
            }
            Some(Curve::Nurbs { .. }) => {
                let points = &nodes.get(edge as usize)?.as_ref()?.points;
                let center = origin + axis * (points[0] - origin).dot(axis);
                let radius = points[0].distance(center);
                let on = |p: &DVec3| ((p - center).dot(axis)).abs() <= RIM_OFF && ((p - center).length() - radius).abs() <= RIM_OFF;
                if radius <= 10.0 * RIM_OFF || !points.iter().all(on) {
                    return None;
                }
                let mut at = 0.0;
                let mut along = vec![0.0];
                for w in points.windows(2) {
                    at += turn_between(w[0] - center, w[1] - center, axis);
                    along.push(at);
                }
                let turned = at < 0.0;
                along.iter_mut().for_each(|t| *t = t.abs());
                let from = turn_between(zero, if turned { points[points.len() - 1] } else { points[0] } - center, axis);
                along.windows(2).all(|w| w[1] > w[0]).then_some(Rim { edge, span: at.abs(), radius, center, axis, from, turned, spline: Some(along) })
            }
            _ => None,
        }
    }

    /// Whether the other is another part of the same circle.
    fn beside(&self, o: &Rim) -> bool {
        (self.radius - o.radius).abs() <= 2.0 * RIM_OFF && self.center.distance(o.center) <= 2.0 * RIM_OFF
    }

    /// How far apart (a turn) one place on both may read.
    fn near(&self, o: &Rim) -> f64 {
        if self.spline.is_none() && o.spline.is_none() { 1e-9 } else { (10.0 * RIM_OFF / self.radius.min(o.radius)).min(1e-3) }
    }

    /// Its nodes' turns the axis's way, as parts of a rim that turns by `span`.
    fn along(&self, edges: &[MeshEdge], nodes: &[Option<EdgeNodes>], span: f64) -> Vec<f64> {
        let ts: Vec<f64> = match &self.spline {
            Some(ts) => ts.iter().map(|t| t * (span / self.span)).collect(),
            None => nodes[self.edge as usize].iter().flat_map(|n| &n.params).map(|t| t - edges[self.edge as usize].t0).collect(),
        };
        if self.turned { ts.iter().rev().map(|t| span - t).collect() } else { ts }
    }

    /// Its nodes at these turns instead.
    fn split(&self, vertices: &[DVec3], edges: &[MeshEdge], nodes: &[Option<EdgeNodes>], nurbs: MeshNurbs, along: &[f64], span: f64) -> Option<EdgeNodes> {
        let along: Vec<f64> = if self.turned { along.iter().rev().map(|t| span - t).collect() } else { along.to_vec() };
        let edge = &edges[self.edge as usize];
        let Some(own) = &self.spline else { return circle_nodes(vertices, edge, &along) };
        let old = nodes[self.edge as usize].as_ref()?;
        let mut new = EdgeNodes { points: vec![old.points[0]], params: vec![old.params[0]] };
        let mut k = 0;
        for want in along[1..along.len() - 1].iter().map(|t| t * (self.span / span)) {
            while k + 2 < own.len() && own[k + 1] <= want {
                k += 1;
            }
            // (Between two nodes a spline's turn is nearly even: false position, the kept end's weight halved.)
            let ((mut t0, mut off0), (mut t1, mut off1)) = ((old.params[k], own[k] - want), (old.params[k + 1], own[k + 1] - want));
            let (mut t, mut p) = (t0, old.points[k]);
            if off0.abs() > SAME_TURN {
                for _ in 0..40 {
                    t = t0 - off0 * (t1 - t0) / (off1 - off0);
                    p = on_curve(edge, nurbs, t)?;
                    let off = own[k] + turn_between(old.points[k] - self.center, p - self.center, self.axis).abs() - want;
                    if off.abs() <= SAME_TURN {
                        break;
                    }
                    if off < 0.0 {
                        (t0, off0, off1) = (t, off, 0.5 * off1);
                    } else {
                        (t1, off1, off0) = (t, off, 0.5 * off0);
                    }
                }
            }
            new.params.push(t);
            new.points.push(p);
        }
        new.params.push(*old.params.last()?);
        new.points.push(*old.points.last()?);
        // (The way the spline runs is its parameters' way.)
        let up = new.params[new.params.len() - 1] > new.params[0];
        new.params.windows(2).all(|w| w[0] != w[1] && (w[1] > w[0]) == up).then_some(new)
    }
}

/// Two rims that turn the same from the same place: the nodes of those that are to have others, for
/// both to have them at the same turns.
fn alike(vertices: &[DVec3], edges: &[MeshEdge], nodes: &[Option<EdgeNodes>], nurbs: MeshNurbs, [a, b]: [&Rim; 2]) -> Vec<(u32, EdgeNodes)> {
    let near = a.near(b);
    let apart = a.from - b.from;
    if a.edge == b.edge || (a.span - b.span).abs() > near || (apart - (apart / TAU).round() * TAU).abs() > near {
        return Vec::new();
    }
    let span = if a.spline.is_none() { a.span } else { b.span };
    let (of_a, of_b) = (a.along(edges, nodes, span), b.along(edges, nodes, span));
    if of_a.len().min(of_b.len()) < 2 || of_a.len() == of_b.len() && of_a.iter().zip(&of_b).all(|(s, t)| (s - t).abs() <= 1e-9) {
        return Vec::new();
    }
    let both = finer_steps(&of_a, &of_b);
    let own = [of_a, of_b];
    [a, b].into_iter().zip(&own).filter(|(_, ts)| **ts != both).filter_map(|(r, _)| Some((r.edge, r.split(vertices, edges, nodes, nurbs, &both, span)?))).collect()
}

/// The parts of one circle end to end: each with where it starts, from the first's start on.
struct Chain<'a> {
    parts: Vec<(&'a Rim, f64)>,
    lo: f64,
    hi: f64,
}

impl<'a> Chain<'a> {
    fn of(mut rims: Vec<&'a Rim>, near: f64) -> Option<Chain<'a>> {
        let first = rims.pop()?;
        let mut c = Chain { parts: vec![(first, first.from)], lo: first.from, hi: first.from + first.span };
        let same = |a: f64, b: f64| (a - b - ((a - b) / TAU).round() * TAU).abs() <= near;
        while !rims.is_empty() {
            if let Some(k) = rims.iter().position(|r| same(r.from, c.hi)) {
                let r = rims.swap_remove(k);
                c.parts.push((r, c.hi));
                c.hi += r.span;
            } else {
                let r = rims.swap_remove(rims.iter().position(|r| same(r.from + r.span, c.lo))?);
                c.lo -= r.span;
                c.parts.insert(0, (r, c.lo));
            }
        }
        (c.hi - c.lo <= TAU + near).then_some(c)
    }

    /// Its nodes, and the places in between that are its parts' ends.
    fn nodes(&self, edges: &[MeshEdge], nodes: &[Option<EdgeNodes>]) -> (Vec<f64>, Vec<f64>) {
        let mut all = vec![self.lo];
        for (r, from) in &self.parts {
            all.extend(r.along(edges, nodes, r.span).iter().skip(1).map(|t| from + t));
        }
        (all, self.parts[1..].iter().map(|p| p.1).collect())
    }
}

/// Two rims of one or more edges each (a round whose one side is cut where another face begins, or whose ends are
/// mitred): where both run, their nodes at the same turns, each one's ends too. `sides`: the turns of its ends' nodes;
/// `apart`: its rows.
fn alike_chains(vertices: &[DVec3], edges: &[MeshEdge], nodes: &[Option<EdgeNodes>], nurbs: MeshNurbs, rims: &[Rim], sides: &[f64], apart: f64) -> Vec<(u32, EdgeNodes)> {
    let near = rims.iter().map(|r| r.near(&rims[0])).fold(1e-9, f64::max);
    let (a, b): (Vec<&Rim>, Vec<&Rim>) = rims.iter().partition(|r| r.beside(&rims[0]));
    let mut seen = HashSet::default();
    if !b.iter().all(|r| r.beside(b[0])) || !rims.iter().all(|r| seen.insert(r.edge) && nodes[r.edge as usize].as_ref().is_some_and(|n| n.params.len() > 1)) {
        return Vec::new();
    }
    let (Some(a), Some(mut b)) = (Chain::of(a, near), Chain::of(b, near)) else { return Vec::new() };
    let turns = (0.5 * (a.lo + a.hi - b.lo - b.hi) / TAU).round() * TAU;
    b.parts.iter_mut().for_each(|p| p.1 += turns);
    (b.lo, b.hi) = (b.lo + turns, b.hi + turns);
    let (lo, hi) = (a.lo.max(b.lo), a.hi.min(b.hi));
    if hi - lo <= near {
        return Vec::new();
    }
    let ((of_a, ends_a), (of_b, ends_b)) = (a.nodes(edges, nodes), b.nodes(edges, nodes));
    let within = |ts: &[f64]| [&[lo], &ts.iter().copied().filter(|t| *t > lo + near && *t < hi - near).collect::<Vec<_>>()[..], &[hi]].concat();
    let mut both = finer_steps(&within(&of_a), &within(&of_b));
    let fixed = within(&[ends_a, ends_b].concat());
    for &f in &fixed[1..fixed.len() - 1] {
        let k = both.partition_point(|t| *t < f).clamp(1, both.len() - 1);
        let close = CLOSE * (both[k] - both[k - 1]);
        both.retain(|&t| (t - f).abs() > near.max(close) || t == lo || t == hi || fixed.iter().any(|o| (o - t).abs() <= near && (t - f).abs() > near));
        both.insert(both.partition_point(|t| *t < f), f);
    }
    let step = both.windows(2).map(|w| w[1] - w[0]).fold(0.0, f64::max);
    // (From an end that isn't straight across, chords of a whole step sag by more or less than the row: they start
    // from nodes across from each other, close to it.)
    for (end, out, way) in [(lo, a.lo.min(b.lo), 1.0), (hi, a.hi.max(b.hi), -1.0)] {
        let turns = sides.iter().map(|t| t - ((t - end) / TAU).round() * TAU).filter(|t| (t - end).abs() < 0.5 * step).chain([end, out]).map(|t| way * (t - end));
        let (least, most) = turns.fold((0.0, 0.0), |(l, m): (f64, f64), t| (l.min(t), m.max(t)));
        let first = if end == lo { both[1] - lo } else { hi - both[both.len() - 2] };
        let at = most + (most - least).max(apart / rims[0].radius);
        if rims[0].radius * first * (most - least) / 4.0 > NARROW * apart && at < 0.5 * first {
            let at = end + way * at;
            both.insert(both.partition_point(|t| *t < at), at);
        }
    }
    let mut split = Vec::new();
    for (chain, own) in [(&a, &of_a), (&b, &of_b)] {
        for (r, from) in &chain.parts {
            let to = from + r.span;
            let outside = own.iter().copied().filter(|t| *t < lo - CLOSE * step || *t > hi + CLOSE * step);
            let across = both.iter().copied().filter(|&t| (t > lo || lo - chain.lo > CLOSE * step) && (t < hi || chain.hi - hi > CLOSE * step));
            let mut want: Vec<f64> = outside.chain(across).filter(|t| *t > from + near && *t < to - near).map(|t| t - from).collect();
            want.sort_by(f64::total_cmp);
            let want = [&[0.0], &want[..], &[r.span]].concat();
            let had = r.along(edges, nodes, r.span);
            if want.len() != had.len() || want.iter().zip(&had).any(|(s, t)| (s - t).abs() > near) {
                split.extend(r.split(vertices, edges, nodes, nurbs, &want, r.span).map(|n| (r.edge, n)));
            }
        }
    }
    split
}

/// How far `b` is turned from `a` round `axis`, half a turn at most.
fn turn_between(a: DVec3, b: DVec3, axis: DVec3) -> f64 {
    axis.dot(a.cross(b)).atan2(a.reject_from_normalized(axis).dot(b.reject_from_normalized(axis)))
}

/// The middle of a flat face's longest arc, where another of its edges is an arc of another size round it.
fn ring_center(edges: &[MeshEdge], face: &MeshFace) -> Option<DVec3> {
    let arcs = || face.loops.iter().flatten().filter_map(|u| match edges[u.edge as usize] {
        MeshEdge { curve: Some(Curve::Circle { center, radius, .. }), t0, t1, .. } => Some((center, radius, radius * (t1 - t0))),
        _ => None,
    });
    let (center, radius, _) = arcs().max_by(|a, b| a.2.total_cmp(&b.2))?;
    arcs().any(|(c, r, _)| (r - radius).abs() > 2.0 * RIM_OFF && c.distance(center) <= 1e-9 * radius.max(1e-3)).then_some(center)
}

/// The two rims of a narrow round, cone, cylinder or flat ring in as many steps, one's nodes across from the other's: a
/// step more on the larger, and the triangles between them stood up all the way round.
fn rims_alike(vertices: &[DVec3], edges: &[MeshEdge], faces: &[MeshFace], nurbs: MeshNurbs, nodes: &mut [Option<EdgeNodes>], mut cut: Option<&mut std::collections::BTreeSet<u32>>) {
    let steps = |nodes: &[Option<EdgeNodes>], e: u32| nodes.get(e as usize).and_then(|n| n.as_ref()).map_or(0, |n| n.params.len().saturating_sub(1));
    // (Again while a finer rim is the next narrow face's coarser one.)
    for round in 0..ALIKE_ROUNDS {
        let mut changed = false;
        // (There and back: a stack's faces may be listed either way.)
        for k in 0..faces.len() {
            let f = &faces[if round % 2 == 0 { k } else { faces.len() - 1 - k }];
            let (origin, axis) = match f.surface {
                MeshSurface::Torus { origin, axis, .. } | MeshSurface::Cone { origin, axis, .. } | MeshSurface::Cylinder { origin, axis, .. } => (origin, axis),
                // (A flat ring, or a part of one, between two circles round one place.)
                MeshSurface::Plane { normal, .. } => match ring_center(edges, f) {
                    Some(center) => (center, normal),
                    None => continue,
                },
                _ => continue,
            };
            if cut.as_ref().is_some_and(|c| !f.loops.iter().flatten().any(|u| c.contains(&u.edge))) {
                continue;
            }
            let mut rims: Vec<Rim> = Vec::new();
            let mut sides: Vec<u32> = Vec::new();
            let zero = axis.any_orthonormal_vector();
            for u in f.loops.iter().flatten() {
                match Rim::new(vertices, edges, nodes, u.edge, origin, axis, zero) {
                    Some(r) => rims.push(r),
                    None => sides.push(u.edge),
                }
            }
            if rims.len() < 2 {
                continue;
            }
            let (a, b) = (&rims[0], rims[1..].iter().find(|r| !r.beside(&rims[0])).unwrap_or(&rims[1]));
            let across = sides.iter().map(|&e| steps(nodes, e)).fold(1, usize::max);
            let longest = |r: &Rim| {
                let ts = r.along(edges, nodes, r.span);
                ts.windows(2).map(|w| w[1] - w[0]).fold(0.0, f64::max)
            };
            let sag = rims.iter().map(|r| r.radius * (1.0 - (0.5 * longest(r)).cos())).fold(0.0, f64::max);
            let apart = (a.radius - b.radius).hypot(a.center.distance(b.center)) / across as f64;
            if sag <= NARROW * apart {
                continue;
            }
            let mut split = if let [a, b] = &rims[..] && (a.span - b.span).abs() <= a.near(b) { alike(vertices, edges, nodes, nurbs, [a, b]) } else {
                let turn = |p: &DVec3| (p - origin).dot(axis.cross(zero)).atan2((p - origin).dot(zero));
                let turns: Vec<f64> = sides.iter().filter_map(|&e| nodes[e as usize].as_ref()).flat_map(|n| n.points.iter().map(turn)).collect();
                alike_chains(vertices, edges, nodes, nurbs, &rims, &turns, apart)
            };
            // (A fillet's two ends as well, where one is a spline: its rows run from one's nodes to the other's.)
            if let (&[c, d], MeshSurface::Torus { radius, .. }) = (&sides[..], &f.surface) && [c, d].iter().any(|&e| matches!(edges[e as usize].curve, Some(Curve::Nurbs { .. }))) {
                let end = |e: u32| {
                    let out = (nodes.get(e as usize)?.as_ref()?.points[0] - origin).reject_from_normalized(axis).try_normalize()?;
                    Rim::new(vertices, edges, nodes, e, origin + *radius * out, out.cross(axis), out)
                };
                if let (Some(c), Some(d)) = (end(c), end(d)) {
                    split.extend(alike(vertices, edges, nodes, nurbs, [&c, &d]));
                }
            }
            for (e, n) in split {
                nodes[e as usize] = Some(n);
                if let Some(cut) = &mut cut {
                    cut.insert(e);
                }
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
}

/// An edge's copies split as the one with the most steps (one face's mesh serves a pattern's: its rims made alike are theirs).
/// The edges changed go to `cut`.
fn copies_alike(edges: &[MeshEdge], nurbs: MeshNurbs, nodes: &mut [Option<EdgeNodes>], mut cut: Option<&mut std::collections::BTreeSet<u32>>) {
    if nurbs.copies.len() != edges.len() {
        return;
    }
    let count = |n: &Option<EdgeNodes>| n.as_ref().map_or(0, |n| n.points.len());
    let mut most: std::collections::BTreeMap<u32, usize> = Default::default();
    for (e, &first) in nurbs.copies.iter().enumerate().filter(|(e, first)| *e != **first as usize) {
        let m = most.entry(first).or_insert(first as usize);
        if count(&nodes[e]) > count(&nodes[*m]) {
            *m = e;
        }
    }
    for (e, first) in nurbs.copies.iter().enumerate() {
        let Some(from) = most.get(first).and_then(|&m| nodes[m].clone()) else { continue };
        let Some(n) = nodes[e].as_mut().filter(|n| n.params != from.params) else { continue };
        let inner = from.params.iter().skip(1).take(from.params.len().saturating_sub(2));
        let Some(points) = inner.map(|&t| on_curve(&edges[e], nurbs, t)).collect::<Option<Vec<_>>>() else { continue };
        let ends = [n.points.first().copied(), n.points.last().copied()];
        *n = EdgeNodes { params: from.params, points: ends[0].into_iter().chain(points).chain(ends[1]).collect() };
        if let Some(cut) = &mut cut {
            cut.insert(e as u32);
        }
    }
}

/// The steps of the rim whose own are shorter, and the other's where those are clearly shorter still.
fn finer_steps(a: &[f64], b: &[f64]) -> Vec<f64> {
    // (By the usual step, not the count: a few nodes by one's ends would let two next faces choose in turns.)
    let usual = |ts: &[f64]| {
        let mut gaps: Vec<f64> = ts.windows(2).map(|w| w[1] - w[0]).collect();
        gaps.sort_by(f64::total_cmp);
        gaps.get(gaps.len() / 2).copied().unwrap_or(0.0)
    };
    let (of_a, of_b) = (usual(a), usual(b));
    let first = if (of_a - of_b).abs() <= 1e-9 { a.len() >= b.len() } else { of_a < of_b };
    let (fine, other) = if first { (a, b) } else { (b, a) };
    let mut out = Vec::with_capacity(fine.len());
    let mut j = 1;
    for w in fine.windows(2) {
        out.push(w[0]);
        while j + 1 < other.len() && other[j] < w[1] {
            let own = (other[j] - other[j - 1]).min(other[j + 1] - other[j]);
            if own < 0.75 * (w[1] - w[0]) && (other[j] - w[0]).min(w[1] - other[j]) > 0.25 * own {
                out.push(other[j]);
            }
            j += 1;
        }
    }
    out.extend(fine.last());
    out
}

/// A circle's or arc's edge split `along` its turn (from 0), its ends the vertices.
fn circle_nodes(vertices: &[DVec3], edge: &MeshEdge, along: &[f64]) -> Option<EdgeNodes> {
    let Some(Curve::Circle { center, normal, xdir, radius }) = edge.curve else { return None };
    let (a, b) = (*vertices.get(edge.v[0] as usize)?, *vertices.get(edge.v[1] as usize)?);
    let n = along.len() - 1;
    let ydir = normal.cross(xdir);
    let params: Vec<f64> = along.iter().enumerate().map(|(k, t)| if k == n { edge.t1 } else { edge.t0 + t }).collect();
    let on = |(k, t): (usize, &f64)| match k {
        0 => a,
        _ if k == n => b,
        _ => center + radius * (t.cos() * xdir + t.sin() * ydir),
    };
    Some(EdgeNodes { points: params.iter().enumerate().map(on).collect(), params })
}

/// How many equal steps an arc of `arc` radians on a circle of `radius` takes under `defl`: BRepMesh's split
/// (BRepMesh_CurveTessellator, GCPnts_TangentialDeflection's circle): half the deflections, at least 3.
fn arc_steps(arc: f64, radius: f64, defl: Deflection) -> usize {
    let (lin, ang) = (0.5 * defl.linear, 0.5 * defl.angular);
    let chord = 2.0 * (1.0 - lin / radius).max(0.0).acos();
    let step = chord.min(ang).max((1e-7 / radius).min(std::f64::consts::FRAC_PI_2));
    ((arc / step).ceil().min(1e6) as usize).max(3)
}

/// Meshes the faces of a body (`vertices`, `edges`, `faces`) that are meshed here.
pub fn mesh_body(vertices: &[DVec3], edges: &[MeshEdge], faces: &[MeshFace], defl: Deflection) -> BodyMesh {
    mesh_body_with(vertices, edges, faces, defl, MeshNurbs::default())
}

/// [`mesh_body`] with the body's B-spline curves and surfaces.
pub fn mesh_body_with(vertices: &[DVec3], edges: &[MeshEdge], faces: &[MeshFace], defl: Deflection, nurbs: MeshNurbs) -> BodyMesh {
    let turned = with_loops_turned(edges, faces);
    let faces = turned.as_deref().unwrap_or(faces);
    let moved = at_curves(vertices, edges, faces, defl, nurbs);
    let (vertices, edges) = moved.as_ref().map_or((vertices, edges), |m| (&m.vertices[..], &m.edges[..]));
    // A face with no loop, or a loop with no edge (a part a mirror left inverted, CLI fuzz seed 355), is BRepMesh's
    // (MESH-EMPTY-LOOP-PANIC).
    let mut ok: Vec<bool> = faces.iter().map(|f| !matches!(f.surface, MeshSurface::Other) && !f.loops.is_empty() && f.loops.iter().all(|l| !l.is_empty())).collect();
    if std::env::var_os("NOSHAPE_MESH_DEBUG").is_some() {
        let other = faces.iter().filter(|f| matches!(f.surface, MeshSurface::Other)).count();
        let nurbs_faces = faces.iter().filter(|f| matches!(f.surface, MeshSurface::Nurbs { .. } | MeshSurface::Offset { .. })).count();
        let no_curve = edges.iter().filter(|e| e.curve.is_none()).count();
        eprintln!("mesh: {} faces ({other} other, {nurbs_faces} B-spline), {} meshable; {no_curve} of {} edges without a curve here", faces.len(), ok.iter().filter(|o| **o).count(), edges.len());
    }
    // Each edge's nodes once, shared by the faces on it.
    let mut out = BodyMesh { edges: vec![None; edges.len()], faces: vec![None; faces.len()], took: Default::default() };
    let t = std::time::Instant::now();
    let mut used = vec![false; edges.len()];
    for (f, _) in faces.iter().zip(&ok).filter(|(_, ok)| **ok) {
        for u in f.loops.iter().flatten() {
            if let Some(x) = used.get_mut(u.edge as usize) {
                *x = true;
            }
        }
    }
    let used: Vec<usize> = (0..edges.len()).filter(|&e| used[e]).collect();
    // A face closed both ways (an o-ring's torus: every edge a seam of its own, used twice by it and never drawn
    // as an edge) has its seams split as its rows, by the deflections themselves, not half of them as an edge: it
    // took 144 × 144 rows, four times BRepMesh's triangles. (A fillet's band keeps BRepMesh's split of its seam:
    // its rims are its neighbours' too.)
    let mut owner: Vec<Option<(usize, bool)>> = vec![None; edges.len()];
    for (i, f) in faces.iter().enumerate() {
        for u in f.loops.iter().flatten() {
            if let Some(o) = owner.get_mut(u.edge as usize) {
                *o = match *o {
                    None => Some((i, false)),
                    Some((j, _)) if j == i => Some((i, true)),
                    _ => Some((usize::MAX, false)),
                };
            }
        }
    }
    let own_seam = |e: usize| owner[e].is_some_and(|(i, twice)| twice && i != usize::MAX);
    let closed: Vec<bool> = faces.iter().map(|f| f.loops.iter().flatten().all(|u| own_seam(u.edge as usize))).collect();
    let seam = |e: usize| own_seam(e) && owner[e].is_some_and(|(i, _)| closed[i]);
    let free = Deflection { linear: if nurbs.linear > 0.0 { nurbs.linear } else { defl.linear }, ..defl };
    let edge_defl = |e: usize| {
        let d = if matches!(edges[e].curve, Some(Curve::Nurbs { .. })) { free } else { defl };
        if seam(e) { Deflection { linear: 2.0 * d.linear, angular: 2.0 * d.angular } } else { d }
    };
    // In parallel only for many (a small part's edges sample in microseconds, less than starting threads).
    let run = if used.len() < 512 { used.len().max(1) } else { 64 };
    for (e, n) in in_parallel(used.len(), run, |k| edge_nodes_with(vertices, &edges[used[k]], edge_defl(used[k]), nurbs)) {
        out.edges[used[e]] = n;
    }
    for (e, n) in moved.iter().flat_map(|m| &m.arcs) {
        out.edges[*e] = Some(n.clone());
    }
    // Per edge what the faces on it tell apart, twice over: a small part of the largest's size.
    let mut near = vec![0.0f64; edges.len()];
    for f in faces {
        let on = || f.loops.iter().flatten().map(|u| u.edge as usize);
        let (lo, hi) = on().filter_map(|e| out.edges.get(e)?.as_ref()).flat_map(|n| &n.points).fold((DVec3::splat(f64::MAX), DVec3::splat(f64::MIN)), |(a, b), q| (a.min(*q), b.max(*q)));
        for e in on().filter(|&e| e < edges.len()) {
            near[e] = near[e].max(2.0 * NEAR * (hi - lo).length());
        }
    }
    for (n, near) in out.edges.iter_mut().zip(&near) {
        if let Some(n) = n {
            thin(n, *near);
        }
    }
    rims_alike(vertices, edges, faces, nurbs, &mut out.edges, None);
    copies_alike(edges, nurbs, &mut out.edges, None);
    out.took[0] = t.elapsed();
    // A face on an edge not split here (a curve it doesn't take) is BRepMesh's.
    for (f, ok) in faces.iter().zip(ok.iter_mut()) {
        if *ok && f.loops.iter().flatten().any(|u| out.edges.get(u.edge as usize).is_none_or(|n| n.is_none())) {
            *ok = false;
        }
    }
    let mut must = vec![false; faces.len()];
    for &i in nurbs.must {
        if let Some(m) = must.get_mut(i as usize) {
            *m = true;
        }
    }
    let given_up = |ok: &[bool]| must.iter().zip(ok).any(|(must, ok)| *must && !ok);
    if given_up(&ok) {
        return out;
    }
    let t = std::time::Instant::now();
    // The faces on their own, in parallel (as BRepMesh meshes them), the costliest first, one at a time: a
    // part's few tori and its plate's face round many holes can be most of the time, and started last they
    // kept the others' threads waiting. Cost by the boundary's nodes: a plane's triangulation ~1 µs a node,
    // a strip's ~0.15 µs a node of its rims (its longest use) by its sides (its shortest).
    let counts: Vec<usize> = out.edges.iter().map(|n| n.as_ref().map_or(0, |n| n.points.len())).collect();
    let count = |u: &Use| counts.get(u.edge as usize).copied().unwrap_or(0);
    let kept: Vec<std::sync::Mutex<Kept>> = faces.iter().map(|_| Default::default()).collect();
    // (The others' rasters are small.)
    let splines = faces.iter().filter(|f| matches!(f.surface, MeshSurface::Nurbs { .. } | MeshSurface::Offset { .. })).count();
    let bends = Bends { edges, nurbs, kept: edges.iter().map(|_| Default::default()).collect() };
    let mesh = |i: usize, nodes: &[Option<EdgeNodes>], last: bool| {
        let taken = || kept[i].lock().unwrap_or_else(|e| e.into_inner());
        let was = std::mem::take(&mut *taken());
        let (now, vain) = (std::cell::Cell::new(was.asked), std::cell::Cell::new(was.vain));
        let all: usize = faces[i].loops.iter().flatten().filter_map(|u| nodes[u.edge as usize].as_ref()).map(|n| n.points.len() - 1).sum();
        // (Finer steps asked for the times before that brought its area no nearer: the miss isn't theirs.)
        let gains = |k: usize, missed: f64, steps: Vec<Step>| {
            let more = if vain.get() { None } else { AskedFor::more(was.asked[k], missed, steps.len(), all) };
            vain.set(more.is_none());
            let mut asked = now.get();
            asked[k] = more.or(asked[k]);
            now.set(asked);
            if more.is_some() { steps } else { Vec::new() }
        };
        let asks = |m: &FaceMesh, before: bool, missed: f64| if vain.get() { Vec::new() } else { gains(0, missed, coarse_steps(&bends, &faces[i], m, nodes, defl, before).0) };
        let mut outline = Outline { last, steps: was.steps, asks: (!last).then_some(&asks), ..Default::default() };
        let one = |outline: &mut Outline| mesh_face(edges, &faces[i], nodes, (defl, free), nurbs, nurbs.face_pcurves.get(i).map(|v| v.as_slice()), outline);
        let mut m = one(&mut outline);
        // (Edges that cross themselves, not their steps alone: finer ones cross as well, and only cost.)
        if m.is_none() && !last && !outline.crossed.is_empty() {
            outline.crossed.retain(|c| !curves_cross(edges, nodes, nurbs, c));
            if outline.crossed.is_empty() {
                outline = Outline { last: true, steps: outline.steps.take(), ..Default::default() };
                m = one(&mut outline);
                outline.tangled = false;
                outline.crossed.clear();
            }
        }
        let rough = !outline.asked.is_empty();
        let coarse = match &m {
            Some(_) if rough => std::mem::take(&mut outline.asked),
            Some(m) if !vain.get() => {
                let (steps, off) = coarse_steps(&bends, &faces[i], m, nodes, defl, false);
                gains(1, off, steps)
            }
            _ => Vec::new(),
        };
        *taken() = Kept { steps: outline.steps.take().filter(|k| k.field.len() * splines <= KEPT_CELLS), asked: now.get(), vain: vain.get() };
        (m, Asked { crossed: outline.crossed, tangled: outline.tangled, rough }, coarse)
    };
    let mut crossed: Vec<Crossing> = Vec::new();
    let cost = |f: &MeshFace| -> f64 {
        let n = f.loops.iter().flatten().map(count);
        match f.surface {
            MeshSurface::Plane { .. } => n.sum::<usize>() as f64,
            _ => {
                let (lo, hi) = n.fold((usize::MAX, 0), |(lo, hi), c| (lo.min(c), hi.max(c)));
                0.15 * (lo.max(1) * hi) as f64
            }
        }
    };
    // (A few cheap faces on this thread: starting the others takes longer.)
    let at_once = |of: &[usize]| {
        let long = of.iter().any(|&i| matches!(faces[i].surface, MeshSurface::Nurbs { .. } | MeshSurface::Offset { .. })) || of.iter().map(|&i| cost(&faces[i])).sum::<f64>() > THREADS_FROM;
        if long { 1 } else { of.len().max(1) }
    };
    // B-spline faces after the others. First the narrow planar ones, whose edges may take finer steps: the
    // large faces beside them are meshed once.
    let stage: Vec<usize> = faces.iter().map(|f| match f.surface {
        MeshSurface::Nurbs { .. } | MeshSurface::Offset { .. } => 2,
        MeshSurface::Plane { .. } if may_lose(edges, f, &out.edges, defl) => 0,
        _ => 1,
    }).collect();
    let mut order: Vec<(f64, usize)> = Vec::new();
    for now in 0..3 {
        let run: Vec<(f64, usize)> = {
            let mut run: Vec<(f64, usize)> = (0..faces.len()).filter(|&i| ok[i] && stage[i] == now).map(|i| (cost(&faces[i]), i)).collect();
            run.sort_by(|a, b| b.0.total_cmp(&a.0));
            run
        };
        let (first, rest): (Vec<_>, Vec<_>) = run.into_iter().partition(|r| must[r.1]);
        let mut coarse: Vec<Step> = Vec::new();
        let (mut tangled, mut asked, mut behind) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new(), std::collections::BTreeSet::new());
        let mut rough = std::collections::BTreeSet::new();
        // (A face that failed is BRepMesh's, on the nodes its edges have here: it asks for nothing.)
        let fell = |ok: &mut Vec<bool>, of: &[usize], faces: &[Option<FaceMesh>], tangled: &std::collections::BTreeSet<usize>| {
            for &i in of.iter().filter(|i| faces[**i].is_none() && !tangled.contains(i)) {
                ok[i] = false;
            }
        };
        for run in [first, rest] {
            for (k, (m, o, l)) in in_parallel(run.len(), at_once(&run.iter().map(|r| r.1).collect::<Vec<_>>()), |k| mesh(run[k].1, &out.edges, false)) {
                out.faces[run[k].1] = m;
                if !(o.crossed.is_empty() && l.is_empty()) {
                    asked.insert(run[k].1);
                }
                crossed.extend(o.crossed);
                coarse.extend(l);
                if o.tangled {
                    tangled.insert(run[k].1);
                }
                if o.rough {
                    rough.insert(run[k].1);
                }
            }
            order.extend(run);
            fell(&mut ok, &order.iter().map(|o| o.1).collect::<Vec<_>>(), &out.faces, &tangled);
            if given_up(&ok) {
                out.faces.fill(None);
                return out;
            }
        }
        // A face whose outline crosses itself between its nodes (a slit narrower than its edges' steps sag), or whose
        // edges' steps cut off more of it than the quality allows (a fillet's narrow end): those steps in halves and
        // it again, until it asks no more; then the other faces on those edges, once (a narrow face's neighbours may be the
        // part's largest), and what they ask. At last the outlines that cross however fine their steps.
        let (mut round, mut sagged, mut turn, mut apart) = (0, 0, 0, CROSSED_ROUNDS);
        loop {
            let (mut crossing, mut sag) = (std::mem::take(&mut crossed), std::mem::take(&mut coarse));
            if !(crossing.is_empty() && sag.is_empty()) && ok.contains(&false) {
                let live: HashSet<u32> = faces.iter().zip(&ok).filter(|(_, ok)| **ok).flat_map(|(f, _)| f.loops.iter().flatten().map(|u| u.edge)).collect();
                crossing.retain(|(a, b)| live.contains(&a.0) || live.contains(&b.0));
                sag.retain(|s| live.contains(&s.0));
            }
            let sag = if sagged < COARSE_ROUNDS { &sag[..] } else { &[] };
            // (Steps cut in halves for the area alone can cross the other side of a narrow ring.)
            let crossing = if round < apart { &crossing[..] } else { &[] };
            if !sag.is_empty() {
                sagged += 1;
                apart = apart.max(round + CROSSED_AGAIN);
            }
            let parts = if round >= QUARTERED && sag.is_empty() { 4 } else { 2 };
            let mut cut = split_steps(edges, &mut out.edges, crossing, sag, parts, nurbs, &near);
            if !cut.is_empty() {
                rims_alike(vertices, edges, faces, nurbs, &mut out.edges, Some(&mut cut));
                copies_alike(edges, nurbs, &mut out.edges, Some(&mut cut));
            }
            if std::env::var_os("NOSHAPE_MESH_DEBUG").is_some() && !cut.is_empty() {
                eprintln!("mesh: edges {cut:?} split again");
            }
            if crate::cancelled() {
                break;
            }
            round += 1;
            behind.extend(order.iter().map(|&(_, i)| i).filter(|&i| ok[i] && faces[i].loops.iter().flatten().any(|u| cut.contains(&u.edge))));
            behind.retain(|&i| ok[i]);
            let last = behind.is_empty();
            let wait = behind.iter().any(|i| asked.contains(i));
            if !wait && !last && turn < NEIGHBOUR_TURNS {
                (round, sagged, turn, apart) = (0, 0, turn + 1, CROSSED_ROUNDS);
            }
            let again: Vec<usize> = order.iter().map(|&(_, i)| i).filter(|i| if last { ok[*i] && (tangled.contains(i) || rough.contains(i)) } else { behind.contains(i) && (!wait || asked.contains(i)) }).collect();
            behind.retain(|i| !again.contains(i));
            for (k, (m, o, l)) in in_parallel(again.len(), at_once(&again), |k| mesh(again[k], &out.edges, last)) {
                out.faces[again[k]] = m;
                if o.crossed.is_empty() && l.is_empty() {
                    asked.remove(&again[k]);
                } else {
                    asked.insert(again[k]);
                }
                crossed.extend(o.crossed);
                coarse.extend(l);
                for (set, is) in [(&mut tangled, o.tangled), (&mut rough, o.rough)] {
                    if is {
                        set.insert(again[k]);
                    } else {
                        set.remove(&again[k]);
                    }
                }
            }
            fell(&mut ok, &again, &out.faces, &tangled);
            if given_up(&ok) {
                out.faces.fill(None);
                return out;
            }
            if last {
                break;
            }
        }
    }
    out.took[1] = t.elapsed();
    if std::env::var_os("NOSHAPE_MESH_DEBUG").is_some() {
        let mut failed = std::collections::BTreeMap::<&str, usize>::new();
        for &(_, i) in &order {
            if out.faces[i].is_none() {
                let kind = match faces[i].surface {
                    MeshSurface::Plane { .. } => "plane",
                    MeshSurface::Cylinder { .. } => "cylinder",
                    MeshSurface::Nurbs { .. } => "B-spline",
                    MeshSurface::Offset { .. } => "offset",
                    _ => "other",
                };
                *failed.entry(kind).or_default() += 1;
            }
        }
        eprintln!("mesh: failed here: {failed:?}");
    }
    out
}

/// An edge's nodes nearer each other than a face's triangulation tells apart (steps of nanometres up to a slight crease),
/// one of them for every face on it: its ends, and the first of the rest.
fn thin(n: &mut EdgeNodes, near: f64) {
    let last = n.points.len() - 1;
    if last < 2 || n.points.windows(2).all(|w| w[0].distance(w[1]) >= near) {
        return;
    }
    let mut kept = vec![0];
    for k in 1..last {
        if n.points[k].distance(n.points[kept[kept.len() - 1]]) >= near && n.points[k].distance(n.points[last]) >= near {
            kept.push(k);
        }
    }
    kept.push(last);
    n.params = kept.iter().map(|&k| n.params[k]).collect();
    n.points = kept.iter().map(|&k| n.points[k]).collect();
}

/// An edge's step (the edge, its node the step goes on from), and two of a face's outline that cross.
type Step = (u32, usize);

/// What a face's outline asked for once it is meshed ([`Outline`]); `rough`: its triangles still wait for finer steps.
struct Asked {
    crossed: Vec<Crossing>,
    tangled: bool,
    rough: bool,
}
type Crossing = (Step, Step);
/// Which of its steps a face's triangles want finer; `f64`: the area they miss before any is cut.
type Asks<'a> = &'a dyn Fn(&FaceMesh, bool, f64) -> Vec<Step>;
/// An edge's steps to cut, and the nodes (first and last) of a tiny loop to drop.
type Cuts = (std::collections::BTreeSet<usize>, Option<(usize, usize)>);

/// What a face's next round knows of the one before.
#[derive(Default)]
struct Kept {
    steps: Option<Steps>,
    /// Before its triangles are cut for its area, and after.
    asked: [Option<AskedFor>; 2],
    /// Finer steps bring that no nearer: it asks for none.
    vain: bool,
}

/// The area a face missed when it began to ask for finer steps, and how many it has asked for since: a good part of its
/// outline, and it's looked at whether they brought it nearer.
#[derive(Clone, Copy)]
struct AskedFor {
    missed: f64,
    steps: usize,
    /// What it missed the last time, and how often that went from as much too large to as much too small.
    last: f64,
    swung: usize,
}

impl AskedFor {
    /// With `steps` more of its outline's `all`, now that it misses `missed`; `None` where all it asked for brought it no nearer.
    fn more(was: Option<Self>, missed: f64, steps: usize, all: usize) -> Option<Self> {
        let Some(a) = was else { return Some(AskedFor { missed, steps, last: missed, swung: 0 }) };
        let most = missed.abs().max(a.missed.abs());
        let no_nearer = missed.abs().min(a.missed.abs()) > OFF_FALLS * most;
        let swung = a.swung + usize::from(no_nearer && missed * a.last < 0.0);
        let few = a.steps * ASKED_MANY < all;
        match (few, no_nearer) {
            (true, true) if swung == ASKED_SWINGS => None,
            (false, true) if missed * a.missed > 0.0 => None,
            (true, _) => Some(AskedFor { steps: a.steps + steps, last: missed, swung, ..a }),
            _ => Self::more(None, missed, steps, all),
        }
    }
}

/// One of this many of an outline's steps is a good part of them.
const ASKED_MANY: usize = 4;
/// So often a small part of its steps may take a face from too large to too small, or back.
const ASKED_SWINGS: usize = 2;

/// Rasters are kept for the faces' next round up to about this many cells (64 MB) in all.
const KEPT_CELLS: usize = 1 << 22;

/// Faces that cost less (µs) in all are meshed one after another.
const THREADS_FROM: f64 = 200.0;

/// What a face's outline asks for: its steps that cross; `last` once finer steps no longer set them apart (its lobes
/// past the crossings are then cut off, [`cdt::triangulate_lobes`]).
#[derive(Default)]
struct Outline<'a> {
    crossed: Vec<Crossing>,
    last: bool,
    /// Its triangulation failed.
    tangled: bool,
    /// Its grid's steps, for the next time.
    steps: Option<Steps>,
    /// Which of its steps the face's triangles, before any is cut for its area, want finer.
    asks: Option<Asks<'a>>,
    /// Those it wanted: its triangles are left as they are, to be meshed again.
    asked: Vec<Step>,
}

/// An edge's node this far (m) off its face's surface may be an imported edge's or an intersection curve's own; further,
/// the search for its parameters ended in another place (a coarse edge's nodes are far apart).
const OFF_SURFACE: f64 = 2e-5;
/// Boundary nodes nearer than this (of the diagonal) stand for one.
const NEAR: f64 = 1e-6;
/// How often a crossing outline's steps are split before the face is given up: only those that cross are each time, so a
/// flat ring 20 to 170 µm across takes 9 to 11 halvings from the coarsest steps, a face 4 µm across 15.
const CROSSED_ROUNDS: usize = 12;
/// The rounds after which they are split in quarters, not halves.
const QUARTERED: usize = 6;
/// How much of the way across a narrow face its rims' steps may sag before their nodes are laid across from each other.
const NARROW: f64 = 0.05;
/// How far (m) a strip's rim may run from its circle.
const RIM_OFF: f64 = 1e-7;
/// How near a spline rim's node is put to the turn it is to have.
const SAME_TURN: f64 = 1e-11;
/// How often [`rims_alike`] goes over the faces.
const ALIKE_ROUNDS: usize = 8;
/// A node this part of a step beside one that stays (an edge's end) goes.
const CLOSE: f64 = 0.3;
/// How often steps that cut off too much of a face are: one whose outline crossed has its area only once it doesn't.
const COARSE_ROUNDS: usize = 8;
/// The part of a face's budget its edges' steps are cut to when they go over it.
const SAG_LEFT: f64 = 0.6;
/// How many more rounds after each of those may set apart the steps it made cross.
const CROSSED_AGAIN: usize = 4;
/// How often the neighbours of faces that asked for finer steps may ask for as many rounds of their own.
const NEIGHBOUR_TURNS: usize = 2;
/// More crossings than this: two sides of the outline on each other all along, which no finer step sets apart.
const CROSSED_MOST: usize = 4096;
/// A loop an edge makes over itself no bigger than this (m) is its curve's own fault, whatever its steps: left out.
const TINY_LOOP: f64 = 1e-5;

/// Two curves this near each other touch: their nodes fall together in the triangulation however many they are.
const CURVES_TOUCH: f64 = 1e-9;
/// How many pairs of parts of two steps `curves_cross` follows at most, and one in how many of more (two curves side by
/// side all along).
const PARTS_MOST: usize = 512;
const PARTS_EVERY: usize = 16;

/// Whether two steps cross because their curves do, or touch: their halves' halves, on the curves, still meet
/// after `split_steps`' last round.
fn curves_cross(edges: &[MeshEdge], nodes: &[Option<EdgeNodes>], nurbs: MeshNurbs, crossing: &Crossing) -> bool {
    let step = |(e, k): Step| {
        let (edge, n) = (edges.get(e as usize)?, nodes.get(e as usize)?.as_ref()?);
        let (a, b, p, q) = (*n.params.get(k)?, *n.params.get(k + 1)?, *n.points.get(k)?, *n.points.get(k + 1)?);
        // (A line has no curve to ask.)
        Some(move |x: f64| if x <= 0.0 { p } else if x >= 1.0 { q } else { on_curve(edge, nurbs, a + (b - a) * x).unwrap_or_else(|| p.lerp(q, x)) })
    };
    let (Some(one), Some(other)) = (step(crossing.0), step(crossing.1)) else { return false };
    // (A step whose curve ends away from its vertex: its halves only bring its other end to where the curve stops.)
    let (early, late) = (1e-9, 1.0 - 1e-9);
    let gap = |at: &dyn Fn(f64) -> DVec3| at(0.0).distance(at(early)).max(at(1.0).distance(at(late)));
    if [&one as &dyn Fn(f64) -> DVec3, &other].into_iter().any(|at| gap(at) > CURVES_TOUCH && gap(at) > 0.5 * at(0.0).distance(at(1.0))) {
        return true;
    }
    // (Two steps of one corner, or of two, meet there: of what lies next to it nothing is said.)
    let corners: Vec<(f64, f64)> = [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)].into_iter().filter(|&(x, y)| one(x).distance(other(y)) < CURVES_TOUCH).collect();
    let mut pairs = vec![(0.0, 0.0)];
    let mut long = 1.0;
    for round in 0..=CROSSED_ROUNDS {
        if round > 0 {
            long *= 0.5;
            pairs = pairs.iter().flat_map(|&(x, y)| [(x, y), (x + long, y), (x, y + long), (x + long, y + long)]).collect();
        }
        pairs.retain(|&(x, y)| {
            let by_corner = |&(cx, cy): &(f64, f64)| (x + 0.5 * long - cx).abs() < 0.125 && (y + 0.5 * long - cy).abs() < 0.125;
            if corners.iter().any(by_corner) {
                return false;
            }
            let (a, b, c, d) = (one(x), one(x + long), other(y), other(y + long));
            let sag = one(x + 0.5 * long).distance(a.midpoint(b)) + other(y + 0.5 * long).distance(c.midpoint(d));
            let far = if round == CROSSED_ROUNDS { CURVES_TOUCH } else { CURVES_TOUCH + 1.5 * sag };
            crate::blend::segment_distance(a, b, c, d) <= far
        });
        if pairs.is_empty() {
            return false;
        }
        if pairs.len() > PARTS_MOST {
            pairs = pairs.into_iter().step_by(PARTS_EVERY).collect();
        }
    }
    true
}

/// The edges' steps that cross in `parts`, on their curves; an edge's tiny loop over itself dropped. The edges changed.
/// (A line's nodes stay its ends: BRepMesh splits it the same for the faces it meshes.)
fn split_steps(edges: &[MeshEdge], nodes: &mut [Option<EdgeNodes>], crossed: &[Crossing], coarse: &[Step], parts: usize, nurbs: MeshNurbs, near: &[f64]) -> std::collections::BTreeSet<u32> {
    let mut steps: std::collections::BTreeMap<u32, Cuts> = Default::default();
    for &((e, j), (f, k)) in crossed {
        let (first, last) = (j.min(k) + 1, j.max(k));
        let points = nodes.get(e as usize).and_then(|n| n.as_ref()).and_then(|n| n.points.get(first - 1..=last + 1));
        // (Two steps that follow each other: one turning back over the other, its point no loop unless a step is as short.)
        let tiny = |p: &[DVec3]| match p {
            [a, tip, b] => a.distance(*tip).min(b.distance(*tip)) <= TINY_LOOP,
            _ => p[1..p.len() - 1].iter().all(|q| q.distance(p[1]) <= TINY_LOOP),
        };
        if e == f && points.is_some_and(tiny) {
            let looped = &mut steps.entry(e).or_default().1;
            // (The widest one: the others an edge has go the next time.)
            if looped.is_none_or(|(a, b)| b - a < last - first) {
                *looped = Some((first, last));
            }
            continue;
        }
        steps.entry(e).or_default().0.insert(j);
        steps.entry(f).or_default().0.insert(k);
    }
    for &(e, k) in coarse {
        steps.entry(e).or_default().0.insert(k);
    }
    if nurbs.copies.len() == edges.len() {
        let count = |e: u32| nodes.get(e as usize).and_then(|n| n.as_ref()).map_or(0, |n| n.points.len());
        let mut of_all: std::collections::BTreeMap<(u32, usize), Cuts> = Default::default();
        for (&e, (halves, looped)) in &steps {
            let all = of_all.entry((nurbs.copies[e as usize], count(e))).or_default();
            all.0.extend(halves);
            all.1 = all.1.or(*looped);
        }
        for (e, &first) in (0u32..).zip(nurbs.copies) {
            if let Some(all) = of_all.get(&(first, count(e))) {
                steps.insert(e, all.clone());
            }
        }
    }
    let mut changed = std::collections::BTreeSet::new();
    for (e, (halves, looped)) in steps {
        let (Some(edge), Some(Some(n))) = (edges.get(e as usize), nodes.get_mut(e as usize)) else { continue };
        // (A closed edge too coarse to go round anything, a tiny hole's, is no loop over itself: all its steps in halves.)
        let round = n.points.first() == n.points.last();
        let halves = match looped {
            Some((a, b)) if !round || n.points.len() > b - a + 4 => {
                n.params.drain(a..=b);
                n.points.drain(a..=b);
                changed.insert(e);
                continue;
            }
            Some(_) => (0..n.points.len() - 1).collect(),
            None => halves,
        };
        // (From its last step to its first: the ones before keep their numbers.)
        for k in halves.into_iter().rev() {
            let (Some(&a), Some(&b)) = (n.params.get(k), n.params.get(k + 1)) else { continue };
            for i in (1..parts).rev() {
                let part = i as f64 / parts as f64;
                let t = a * (1.0 - part) + b * part;
                if let Some(p) = on_curve(edge, nurbs, t).filter(|p| p.distance(n.points[k]).min(p.distance(n.points[k + 1])) >= near[e as usize]) {
                    n.params.insert(k + 1, t);
                    n.points.insert(k + 1, p);
                    changed.insert(e);
                }
            }
        }
    }
    changed
}

/// The faces with each part of a loop that runs the wrong way run back: a few edges that leave the loop at a vertex and come
/// back to it (a sliver beside a fillet's end), each of them used the same way by the face beyond it, where a solid's two
/// faces use an edge once each way. `None` where there is none.
fn with_loops_turned(edges: &[MeshEdge], faces: &[MeshFace]) -> Option<Vec<MeshFace>> {
    let mut used: Vec<(u32, bool, usize)> = faces.iter().enumerate().flat_map(|(i, f)| f.loops.iter().flatten().map(move |u| (u.edge, u.reversed, i))).collect();
    used.sort_unstable();
    let same: Vec<u32> = used.chunk_by(|a, b| a.0 == b.0).filter(|c| matches!(c, [a, b] if a.1 == b.1 && a.2 != b.2)).map(|c| c[0].0).collect();
    if same.is_empty() {
        return None;
    }
    let mut out: Option<Vec<MeshFace>> = None;
    for (i, f) in faces.iter().enumerate() {
        for (l, uses) in f.loops.iter().enumerate() {
            let wrong: Vec<usize> = (0..uses.len()).filter(|&k| same.binary_search(&uses[k].edge).is_ok()).collect();
            let (mut from, mut to): (Vec<u32>, Vec<u32>) = wrong.iter().filter_map(|&k| edges.get(uses[k].edge as usize).map(|e| (e.v[0], e.v[1]))).unzip();
            for (k, &w) in wrong.iter().enumerate().take(from.len()) {
                if uses[w].reversed {
                    std::mem::swap(&mut from[k], &mut to[k]);
                }
            }
            from.sort_unstable();
            to.sort_unstable();
            // (It ends where it starts, and the rest of the loop is as it should be.)
            if wrong.is_empty() || wrong.len() == uses.len() || from != to {
                continue;
            }
            let uses = &mut out.get_or_insert_with(|| faces.to_vec())[i].loops[l];
            for k in wrong {
                uses[k].reversed = !uses[k].reversed;
            }
        }
    }
    out
}

/// A body whose vertices lie off the curves of their edges, with each put where those curves end.
struct AtCurves {
    vertices: Vec<DVec3>,
    edges: Vec<MeshEdge>,
    /// The nodes of the edges said to be points that are arcs.
    arcs: Vec<(usize, EdgeNodes)>,
    /// The vertices put elsewhere.
    moved: Vec<u32>,
}

/// The vertices that lie off the curves of all their edges (a vertex whose tolerance spans the gap between surfaces that
/// don't quite meet) put where those curves end: a node at the vertex itself would be off every face at it. Where they
/// end in two places (a fillet pinched by a corner: its last section is said to be one point), one vertex at each and
/// the edges between them, points until now, along their faces.
fn at_curves(vertices: &[DVec3], edges: &[MeshEdge], faces: &[MeshFace], defl: Deflection, nurbs: MeshNurbs) -> Option<AtCurves> {
    let end = |e: usize, k: usize| on_curve(&edges[e], nurbs, if k == 0 { edges[e].t0 } else { edges[e].t1 });
    let ends = || (0..edges.len()).flat_map(|e| [(e, 0), (e, 1)]);
    let off = |&(e, k): &(usize, usize)| vertices.get(edges[e].v[k] as usize).zip(end(e, k)).is_some_and(|(q, p)| q.distance(p) > OFF_SURFACE);
    let mut at: Vec<u32> = ends().filter(off).map(|(e, k)| edges[e].v[k]).collect();
    if at.is_empty() {
        return None;
    }
    at.sort_unstable();
    at.dedup();
    let mut out = AtCurves { vertices: vertices.to_vec(), edges: edges.to_vec(), arcs: Vec::new(), moved: Vec::new() };
    for v in at {
        let here: Vec<(usize, usize)> = ends().filter(|&(e, k)| edges[e].v[k] == v).collect();
        if let Some(places) = curve_ends(vertices[v as usize], &here, edges, end) {
            let points: Vec<usize> = here.iter().filter(|&&(e, k)| k == 0 && edges[e].curve == Some(Curve::Degenerate)).map(|&(e, _)| e).collect();
            let Some(arcs) = arcs_between(&places, vertices[v as usize], &points, edges, faces, defl, nurbs) else { continue };
            let first = out.vertices.len() as u32;
            let id = |place: usize| if place == 0 { v } else { first + place as u32 - 1 };
            out.vertices[v as usize] = places[0].0;
            out.vertices.extend(places[1..].iter().map(|p| p.0));
            for (place, (_, ends)) in places.iter().enumerate() {
                for &(e, k) in ends {
                    out.edges[e].v[k] = id(place);
                }
            }
            for (e, [a, b], nodes) in arcs {
                out.edges[e].v = [id(a), id(b)];
                if let Some(nodes) = nodes {
                    out.edges[e].curve = Some(Curve::Line);
                    out.arcs.push((e, nodes));
                }
            }
            out.moved.push(v);
        }
    }
    (!out.moved.is_empty()).then_some(out)
}

/// Edges' ends (0 the first, 1 the last).
type Ends = Vec<(usize, usize)>;
type Places = Vec<(DVec3, Ends)>;

/// The places the curves at a vertex (at `q`) end in, each with the edges' ends there. `None` when one ends at the vertex.
fn curve_ends(q: DVec3, here: &[(usize, usize)], edges: &[MeshEdge], end: impl Fn(usize, usize) -> Option<DVec3>) -> Option<Places> {
    let mut places: Vec<(DVec3, DVec3, Ends)> = Vec::new();
    for &(e, k) in here {
        if edges[e].curve == Some(Curve::Degenerate) {
            continue;
        }
        let p = end(e, k).filter(|p| p.distance(q) > OFF_SURFACE)?;
        match places.iter_mut().find(|(first, ..)| first.distance(p) <= SAME_PLACE * p.distance(q)) {
            Some((_, sum, ends)) => {
                *sum += p;
                ends.push((e, k));
            }
            None => places.push((p, p, vec![(e, k)])),
        }
    }
    Some(places.into_iter().map(|(_, sum, ends)| (sum / ends.len() as f64, ends)).collect())
}

/// How far apart ends of curves in one place are, of their distance from their vertex.
const SAME_PLACE: f64 = 0.1;

/// Edges said to be points: the two places each runs between and, where they differ, its nodes.
type Arcs = Vec<(usize, [usize; 2], Option<EdgeNodes>)>;

/// The edges said to be points (`points`) at a vertex whose curves end in `places`: which two each runs between on its
/// face, and its nodes there, the same for the ones between the same two. `None` when one runs elsewhere.
fn arcs_between(places: &Places, q: DVec3, points: &[usize], edges: &[MeshEdge], faces: &[MeshFace], defl: Deflection, nurbs: MeshNurbs) -> Option<Arcs> {
    if places.len() == 1 {
        return Some(points.iter().map(|&e| (e, [0, 0], None)).collect());
    }
    const SAMPLES: usize = 64;
    let mut out: Arcs = Vec::new();
    let mut arcs = Vec::new();
    for &e in points {
        let (i, l, k) = faces.iter().enumerate().find_map(|(i, f)| f.loops.iter().enumerate().find_map(|(l, uses)| uses.iter().position(|u| u.edge as usize == e).map(|k| (i, l, k))))?;
        let MeshSurface::Nurbs { index } = faces[i].surface else { return None };
        let s = nurbs.surfaces.get(index as usize)?;
        let c = nurbs.curves.get((*nurbs.face_pcurves.get(i)?.get(l)?.get(k)?)? as usize)?;
        let (t0, t1) = (edges[e].t0, edges[e].t1);
        let at = move |x: f64| {
            let uv = c.at(t0 + x * (t1 - t0));
            s.at(uv.x, uv.y)
        };
        let place = |p: DVec3| places.iter().position(|(a, _)| a.distance(p) <= SAME_PLACE * p.distance(q));
        let between = [place(at(0.0))?, place(at(1.0))?];
        out.push((e, between, None));
        if between[0] != between[1] {
            arcs.push((out.len() - 1, at));
        }
    }
    let mut done = vec![false; arcs.len()];
    for first in 0..arcs.len() {
        if done[first] {
            continue;
        }
        let [a, b] = out[arcs[first].0].1;
        let same: Vec<usize> = (first..arcs.len()).filter(|&j| matches!(out[arcs[j].0].1, [x, y] if (x, y) == (a, b) || (x, y) == (b, a))).collect();
        // As many equal steps as its turn and its sag ask for (half the deflections, as an edge's).
        let line: Vec<DVec3> = (0..=SAMPLES).map(|k| (arcs[first].1)(k as f64 / SAMPLES as f64)).collect();
        let turn: f64 = line.windows(3).map(|w| (w[1] - w[0]).angle_between(w[2] - w[1])).filter(|t| t.is_finite()).sum();
        let long: f64 = line.windows(2).map(|w| w[0].distance(w[1])).sum();
        let n = (turn / (0.5 * defl.angular)).max((long * turn / (4.0 * defl.linear)).sqrt()).ceil().clamp(1.0, 1e5) as usize;
        let mut nodes: Vec<DVec3> = (0..=n).map(|k| (arcs[first].1)(k as f64 / n as f64)).collect();
        let mut params: Vec<Vec<f64>> = Vec::new();
        for &j in &same {
            let at = arcs[j].1;
            let line: Vec<DVec3> = (0..=SAMPLES).map(|k| at(k as f64 / SAMPLES as f64)).collect();
            let forth = out[arcs[j].0].1 == [a, b];
            let mut x: Vec<f64> = nodes.iter().map(|p| nearest_on(&line, at, *p)).collect();
            (x[0], x[n]) = if forth { (0.0, 1.0) } else { (1.0, 0.0) };
            if nodes.iter().zip(&x).any(|(p, &x)| at(x).distance(*p) > SAME_PLACE * places[a].0.distance(places[b].0)) {
                return None;
            }
            params.push(x);
        }
        for k in 1..n {
            nodes[k] = same.iter().zip(&params).map(|(&j, x)| (arcs[j].1)(x[k])).sum::<DVec3>() / same.len() as f64;
        }
        (nodes[0], nodes[n]) = (places[a].0, places[b].0);
        for (&j, mut x) in same.iter().zip(params) {
            done[j] = true;
            let mut points = nodes.clone();
            let (e, between, own) = &mut out[arcs[j].0];
            if *between != [a, b] {
                points.reverse();
                x.reverse();
            }
            *own = Some(EdgeNodes { points, params: x.into_iter().map(|x| edges[*e].t0 + x * (edges[*e].t1 - edges[*e].t0)).collect() });
        }
    }
    Some(out)
}

/// Where along `at` (0 to 1, `line` its points at equal steps) it is nearest to `p`.
fn nearest_on(line: &[DVec3], at: impl Fn(f64) -> DVec3, p: DVec3) -> f64 {
    let step = 1.0 / (line.len() - 1) as f64;
    let k = (0..line.len()).min_by(|&i, &j| line[i].distance_squared(p).total_cmp(&line[j].distance_squared(p))).unwrap_or(0) as f64;
    let (mut lo, mut hi) = (((k - 1.0) * step).max(0.0), ((k + 1.0) * step).min(1.0));
    for _ in 0..60 {
        let (a, b) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
        if at(a).distance_squared(p) <= at(b).distance_squared(p) {
            hi = b;
        } else {
            lo = a;
        }
    }
    0.5 * (lo + hi)
}

/// A point of an edge's curve (none on a line: its steps are its ends).
fn on_curve(edge: &MeshEdge, nurbs: MeshNurbs, t: f64) -> Option<DVec3> {
    match edge.curve {
        Some(Curve::Nurbs { index, .. }) => nurbs.curves.get(index as usize).map(|c| c.at(t)),
        Some(Curve::Circle { center, normal, xdir, radius }) => Some(center + radius * (t.cos() * xdir + t.sin() * normal.cross(xdir))),
        Some(conic) => conic_at(&conic, t).map(|d| d[0]),
        None => None,
    }
}

/// An ellipse's, hyperbola's or parabola's point at `t` and its first two derivatives (OCCT's parameters).
fn conic_at(curve: &Curve, t: f64) -> Option<[DVec3; 3]> {
    let (center, x, y, [a, b, c]) = match *curve {
        Curve::Ellipse { center, normal, xdir, major, minor, .. } => {
            let (sin, cos) = t.sin_cos();
            (center, major * xdir, minor * normal.cross(xdir), [(cos, sin), (-sin, cos), (-cos, -sin)])
        }
        Curve::Hyperbola { center, normal, xdir, major, minor, .. } => {
            let (sinh, cosh) = (t.sinh(), t.cosh());
            (center, major * xdir, minor * normal.cross(xdir), [(cosh, sinh), (sinh, cosh), (cosh, sinh)])
        }
        Curve::Parabola { center, normal, xdir, focal, .. } => (center, xdir / (4.0 * focal), normal.cross(xdir), [(t * t, t), (2.0 * t, 1.0), (2.0, 0.0)]),
        _ => return None,
    };
    Some([center + a.0 * x + a.1 * y, b.0 * x + b.1 * y, c.0 * x + c.1 * y])
}

/// How much of a face its edges' steps, or the triangles inside it, may cut off or add: what a ball loses at the
/// quality's angle, or this.
const AREA_OFF: f64 = 0.005;

/// The curls left as they are, narrower than two chords' sag.
fn curls(defl: Deflection) -> f64 {
    2.0 * defl.linear
}

/// Of a face's outline and the sides inside it, how short they stay as they are: the curls, or this part of the face.
const CURLS_OF: f64 = 1.0 / 64.0;

fn face_curls(points: &[DVec3], defl: Deflection) -> f64 {
    let (lo, hi) = points.iter().fold((DVec3::MAX, DVec3::MIN), |(lo, hi), &p| (lo.min(p), hi.max(p)));
    curls(defl).min(CURLS_OF * (hi - lo).length())
}

fn area_off(defl: Deflection) -> f64 {
    let turn = (0.5 * defl.angular).min(std::f64::consts::FRAC_PI_2);
    (2.0 * (1.0 - turn.sin() / turn)).max(AREA_OFF)
}

/// What a step of a round edge, a chord `long2` (squared) turning by `turn`, sags off a face at most: a corner in its
/// middle, a quarter of the turn times its chord, half of it on average (a spline may bend in one place; an arc loses two
/// thirds of that).
fn most_sag(long2: f64, turn: f64) -> f64 {
    long2 * turn / 8.0
}

fn is_curved(edge: &MeshEdge) -> bool {
    matches!(edge.curve, Some(Curve::Nurbs { .. } | Curve::Circle { .. } | Curve::Ellipse { .. } | Curve::Hyperbola { .. } | Curve::Parabola { .. }))
}

/// Whether a planar face's edges' steps could cut off too much of it ([`coarse_steps`]), from its outline alone.
fn may_lose(edges: &[MeshEdge], face: &MeshFace, nodes: &[Option<EdgeNodes>], defl: Deflection) -> bool {
    let turn = (0.5 * defl.angular).min(std::f64::consts::FRAC_PI_2);
    let (mut twice, mut most) = (DVec3::ZERO, 0.0);
    for u in face.loops.iter().flatten() {
        let Some(Some(n)) = nodes.get(u.edge as usize) else { return false };
        let from = n.points[0];
        let swept: DVec3 = n.points.windows(2).map(|w| (w[0] - from).cross(w[1] - from)).sum::<DVec3>() + from.cross(n.points[n.points.len() - 1] - from);
        twice += if u.reversed { -swept } else { swept };
        if is_curved(&edges[u.edge as usize]) {
            most += n.points.windows(2).map(|w| most_sag(w[0].distance_squared(w[1]), turn)).sum::<f64>();
        }
    }
    most > twice.length() / 2.0 * area_off(defl) * 1.05
}

/// The area of a part of a cylinder, cone or torus between two circles round its axis, all the way round or from side to
/// side.
fn strip_area(edges: &[MeshEdge], face: &MeshFace, m: &FaceMesh, bends: &Bends, nodes: &[Option<EdgeNodes>]) -> Option<f64> {
    let s = match face.surface {
        MeshSurface::Cylinder { origin, axis, xdir, direct, radius } => Revolved::new(origin, axis, xdir, direct, radius, 0.0, 0.0),
        MeshSurface::Cone { origin, axis, xdir, direct, radius, angle } => Revolved::new(origin, axis, xdir, direct, radius, angle, 0.0),
        MeshSurface::Torus { origin, axis, xdir, direct, radius, minor } => Revolved::new(origin, axis, xdir, direct, radius, 0.0, minor),
        _ => return None,
    };
    let wrap = |d: f64| d - (d / TAU).round() * TAU;
    let (mut spans, mut side): (Vec<f64>, Option<(f64, f64)>) = (Vec::new(), None);
    for (u, ids) in face.loops.iter().flatten().zip(m.edge_nodes.iter().flatten()) {
        let e = &edges[u.edge as usize];
        let uv: Vec<DVec2> = ids.iter().map(|&i| s.uv(m.points[i as usize])).collect();
        let (first, rest) = uv.split_first()?;
        let v_off = |q: &DVec2| if s.torus() { wrap(q.y - first.y) * s.minor } else { q.y - first.y };
        if rest.iter().all(|q| v_off(q).abs() <= OFF_SURFACE * s.radius) && matches!(e.curve, Some(Curve::Circle { .. })) {
            spans.push(e.t1 - e.t0);
        } else if rest.iter().all(|q| wrap(q.x - first.x).abs() <= OFF_SURFACE) {
            let along = uv.windows(2).map(|w| if s.torus() { wrap(w[1].y - w[0].y) } else { w[1].y - w[0].y }).sum::<f64>();
            side = side.or(Some((first.y, along)));
        } else {
            return band_area(face, m, &s, bends, nodes);
        }
    }
    let (Ok([a, b]), Some((v, along))) = (<[f64; 2]>::try_from(&spans[..]), side) else { return band_area(face, m, &s, bends, nodes) };
    let width = if s.torus() { s.minor * (s.radius * along + s.minor * ((v + along).sin() - v.sin())) } else { s.radius * along + s.angle.0 * along * (v + 0.5 * along) };
    if f64::abs(a - b) > 1e-9 {
        return band_area(face, m, &s, bends, nodes);
    }
    Some((a * width).abs())
}

/// The area of a narrow [`Band`], along its edges' curves.
fn band_area(face: &MeshFace, m: &FaceMesh, s: &Revolved, bends: &Bends, nodes: &[Option<EdgeNodes>]) -> Option<f64> {
    let ([uses], [ids]) = (&face.loops[..], &m.edge_nodes[..]) else { return None };
    let wrap = |d: f64| d - (d / TAU).round() * TAU;
    let after = |q: DVec2, p: DVec3| {
        let r = s.uv(p);
        DVec2::new(q.x + wrap(r.x - q.x), if s.torus() { q.y + wrap(r.y - q.y) } else { r.y })
    };
    // What lies between v and 0, for each turn round the axis.
    let below = |v: f64| if s.torus() { s.minor * (s.radius * v + s.minor * v.sin()) } else { s.radius * v + 0.5 * s.angle.0 * v * v };
    let (first, last) = (|u: &Use, ids: &[u32]| if u.reversed { ids[ids.len() - 1] } else { ids[0] }, |u: &Use, ids: &[u32]| if u.reversed { ids[0] } else { ids[ids.len() - 1] });
    let mut order: Vec<(&Use, &[u32])> = uses.iter().zip(ids.iter().map(|ids| &ids[..])).collect();
    // (A loop may list its edges against the way they run.)
    if let [(u, a), (w, b), ..] = order[..] && last(u, a) != first(w, b) {
        order.reverse();
    }
    let (u, ids) = order.first()?;
    let mut at = s.uv(m.points[first(u, ids) as usize]);
    let (mut ring, mut area) = (vec![at], 0.0);
    for (u, ids) in order {
        let steps = ids.len() - 1;
        for k in 0..steps {
            let k = if u.reversed { steps - 1 - k } else { k };
            let halfway = || {
                let n = nodes[u.edge as usize].as_ref().filter(|n| n.params.len() == ids.len())?;
                on_curve(&bends.edges[u.edge as usize], bends.nurbs, 0.5 * (n.params[k] + n.params[k + 1]))
            };
            let mid = halfway().unwrap_or_else(|| 0.5 * (m.points[ids[k] as usize] + m.points[ids[k + 1] as usize]));
            let end = m.points[ids[if u.reversed { k } else { k + 1 }] as usize];
            let mid = after(at, mid);
            let end = after(mid, end);
            // (Simpson's rule in the step's own parameter.)
            area += (below(at.y) * (4.0 * mid.x - 3.0 * at.x - end.x) + 4.0 * below(mid.y) * (end.x - at.x) + below(end.y) * (at.x + 3.0 * end.x - 4.0 * mid.x)) / 6.0;
            at = end;
            ring.push(at);
        }
    }
    if ring.pop()?.distance(ring[0]) > 1e-6 {
        return None;
    }
    Band::of(&ring, s)?.narrow(s).then_some(area.abs())
}

/// A round (or cone, or cylinder) between two rims, its ends of any shape: its outline's places on it.
struct Band {
    /// The v of each rim, and the u's of its nodes.
    rims: [(f64, Vec<f64>); 2],
    /// Each end's nodes between them, up: where u is least, and where it is most.
    ends: [Vec<DVec2>; 2],
}

impl Band {
    fn of(ring: &[DVec2], s: &Revolved) -> Option<Band> {
        let (lo, hi) = ring.iter().fold((f64::MAX, f64::MIN), |(a, b), q| (a.min(q.y), b.max(q.y)));
        let tol = (RIM_OFF / if s.torus() { s.minor } else { 1.0 }).min(1e-3);
        if hi - lo <= 10.0 * tol {
            return None;
        }
        // The first node of the lower rim.
        let n = ring.len();
        let on = |k: usize, v: f64| (ring[k % n].y - v).abs() <= tol;
        let start = (0..n).find(|&k| on(k, lo) && !on(k + n - 1, lo))?;
        let mut k = start;
        let mut run = |is: &dyn Fn(usize) -> bool| {
            let from = k;
            while k < start + n && is(k) {
                k += 1;
            }
            (from..k).map(|k| ring[k % n]).collect::<Vec<DVec2>>()
        };
        let low = run(&|k| on(k, lo));
        let up = run(&|k| !on(k, lo) && !on(k, hi));
        let high = run(&|k| on(k, hi));
        let mut down = run(&|k| !on(k, lo) && !on(k, hi));
        down.reverse();
        if k != start + n || low.len() < 2 || high.len() < 2 || ![&up, &down].iter().all(|r| r.windows(2).all(|w| w[1].y > w[0].y)) {
            return None;
        }
        let forth = low[low.len() - 1].x > low[0].x;
        let rim = |r: &[DVec2]| {
            let mut us: Vec<f64> = r.iter().map(|q| q.x).collect();
            if us[us.len() - 1] < us[0] {
                us.reverse();
            }
            us.windows(2).all(|w| w[1] > w[0]).then_some(us)
        };
        let (low, high) = (rim(&low)?, rim(&high)?);
        // (Two that slant toward each other over most of its length aren't its ends, nor two that run on along it: a
        // thread's strip, several turns round.)
        let [a, b] = [&low, &high].map(|us| us[us.len() - 1] - us[0]);
        let slant = (low[0] - high[0]).abs().max((low[low.len() - 1] - high[high.len() - 1]).abs());
        (a.min(b) > 0.5 * a.max(b).max(slant)).then_some(Band { rims: [(lo, low), (hi, high)], ends: if forth { [down, up] } else { [up, down] } })
    }

    /// Whether its rims' steps sag a good part of the way from one of its ends' nodes to the next.
    fn narrow(&self, s: &Revolved) -> bool {
        let steps = self.ends.iter().map(|e| e.len() + 1).max().unwrap_or(1) as f64;
        let apart = (self.rims[1].0 - self.rims[0].0) * if s.torus() { s.minor } else { 1.0 } / steps;
        let sag = |(v, us): &(f64, Vec<f64>)| s.ring(*v).abs() * (1.0 - (0.5 * us.windows(2).map(|w| w[1] - w[0]).fold(0.0, f64::max)).cos());
        self.rims.iter().map(sag).fold(0.0, f64::max) > NARROW * apart
    }

    /// The v's between its rims to have a row of nodes, `most` apart: of the end's of more nodes.
    fn rows(&self, s: &Revolved, most: f64) -> Vec<f64> {
        let [a, b] = &self.ends;
        let end = if a.len() >= b.len() { a } else { b };
        let mut rows: Vec<f64> = Vec::new();
        if !s.torus() {
            return rows;
        }
        let mut last = self.rims[0].0;
        for (k, q) in end.iter().enumerate() {
            if end.get(k + 1).map_or(self.rims[1].0, |q| q.y) - last > most {
                last = q.y;
                rows.push(last);
            }
        }
        rows
    }

    /// The u's of its rows' nodes, across from its rims'.
    fn along(&self) -> Vec<f64> {
        let mut us = self.rims.iter().flat_map(|r| r.1[1..r.1.len() - 1].iter().copied()).collect::<Vec<f64>>();
        us.sort_by(f64::total_cmp);
        let gaps = self.rims.iter().flat_map(|r| r.1.windows(2).map(|w| w[1] - w[0]));
        let least = gaps.fold(f64::MAX, f64::min);
        us.dedup_by(|b, a| *b - *a <= 0.1 * least);
        us
    }

    /// Its rows' nodes, and how far each is from the next and from its outline (`size`: how long a step of u and of v is).
    fn nodes(&self, rows: &[f64], size: DVec2) -> Vec<(DVec2, f64)> {
        let us = self.along();
        let vs = [&[self.rims[0].0], rows, &[self.rims[1].0]].concat();
        let column = |u: f64, wide: f64, vs: &[f64]| {
            let side = move |w: &[f64]| (wide * size.x).min((w[1] - w[0]).min(w[2] - w[1]) * size.y);
            vs.windows(3).map(|w| (DVec2::new(u, w[1]), side(w))).collect::<Vec<_>>()
        };
        let mut all = Vec::with_capacity(us.len() * rows.len());
        for (k, &u) in us.iter().enumerate() {
            let gap = |o: Option<&f64>| o.map(|o| (o - u).abs());
            let (before, after) = (gap(k.checked_sub(1).and_then(|k| us.get(k))), gap(us.get(k + 1)));
            let wide = before.unwrap_or(f64::MAX).min(after.unwrap_or(f64::MAX));
            // (Close to an end, across from each of its nodes: one between two rows would be joined past this column, over
            // the round's bend.)
            let end = [after, before].into_iter().zip(&self.ends).find_map(|(next, end)| {
                let off = end.iter().map(|q| (q.x - u).abs()).fold(f64::MAX, f64::min);
                next.is_some_and(|n| off < CLOSE * n).then_some((end, off))
            });
            match end {
                Some((end, off)) => all.extend(column(u, off, &[&[vs[0]], &end.iter().map(|q| q.y).collect::<Vec<_>>()[..], &[vs[vs.len() - 1]]].concat())),
                None => all.extend(column(u, wide, &vs)),
            }
        }
        all
    }
}

/// What lies between a step's chord and its curve.
#[derive(Clone, Copy)]
struct Bend {
    /// Its area, as a vector.
    cut: DVec3,
    /// The curve's point halfway.
    mid: DVec3,
}

/// The bends of the edges' steps: a spline's are measured once, for both its faces and every round.
struct Bends<'a> {
    edges: &'a [MeshEdge],
    nurbs: MeshNurbs<'a>,
    kept: Vec<std::sync::Mutex<HashMap<[u64; 2], Option<Bend>>>>,
}

impl Bends<'_> {
    /// Edge `e`'s between two of its nodes, each a parameter and its point.
    fn of(&self, e: u32, (t0, a): (f64, DVec3), (t1, b): (f64, DVec3)) -> Option<Bend> {
        let edge = &self.edges[e as usize];
        let at = |part: f64| on_curve(edge, self.nurbs, t0 + part * (t1 - t0));
        let turn = (t1 - t0) - (t1 - t0).sin();
        match edge.curve {
            Some(Curve::Circle { normal, radius, .. }) => return Some(Bend { cut: normal * (0.5 * radius * radius * turn), mid: at(0.5)? }),
            Some(Curve::Ellipse { normal, major, minor, .. }) => return Some(Bend { cut: normal * (0.5 * major * minor * turn), mid: at(0.5)? }),
            // (Their arcs bend round the other side: each cut is the part of the sector the chord leaves, below nought.)
            Some(Curve::Hyperbola { normal, major, minor, .. }) => return Some(Bend { cut: normal * (0.5 * major * minor * ((t1 - t0) - (t1 - t0).sinh())), mid: at(0.5)? }),
            Some(Curve::Parabola { normal, focal, .. }) => return Some(Bend { cut: normal * (-(t1 - t0).powi(3) / (24.0 * focal)), mid: at(0.5)? }),
            _ => {}
        }
        *self.kept[e as usize].lock().unwrap_or_else(|e| e.into_inner()).entry([t0.to_bits(), t1.to_bits()]).or_insert_with(|| {
            // (The first is `a`, which the sum starts from.)
            let mut eighths = [b; 9];
            for (part, p) in eighths.iter_mut().enumerate().take(8).skip(1) {
                *p = at(part as f64 / 8.0)?;
            }
            // (A curve that ends away from its vertex: what the step cuts off there is no sag of its own, however short.)
            let run: f64 = eighths[1..8].windows(2).map(|w| w[0].distance(w[1])).sum();
            if eighths[1].distance(a).max(eighths[7].distance(b)) > 0.5 * run {
                return None;
            }
            // (In eighths against quarters: a spline may bend to one side of its middle, and a sliver keeps only the
            // difference of what its two sides lose.)
            let swept = |by: usize| (1..8 / by).map(|k| (eighths[k * by] - a).cross(eighths[(k + 1) * by] - a)).sum::<DVec3>() / 2.0;
            Some(Bend { cut: (4.0 * swept(1) - swept(2)) / 3.0, mid: eighths[4] })
        })
    }
}

/// The steps of a face's edges that cut off (or add) more of its area than [`AREA_OFF`] says, the longest arcs first: a
/// narrow face's, whose width a step's sag is much of. `before`: of its triangles before any is cut for the face's area,
/// what the steps alone lose.
fn coarse_steps(bends: &Bends, face: &MeshFace, m: &FaceMesh, nodes: &[Option<EdgeNodes>], defl: Deflection, before: bool) -> (Vec<Step>, f64) {
    let edges = bends.edges;
    let turn = (0.5 * defl.angular).min(std::f64::consts::FRAC_PI_2);
    let point = |i: u32| m.points[i as usize];
    let area: f64 = m.triangles.iter().map(|t| (point(t[1]) - point(t[0])).cross(point(t[2]) - point(t[0])).length() / 2.0).sum();
    let budget = area * area_off(defl) * 1.05;
    let mut steps: Vec<(Step, u32, u32)> = Vec::new();
    let mut most = 0.0;
    for (uses, ids) in face.loops.iter().zip(&m.edge_nodes) {
        for (u, ids) in uses.iter().zip(ids) {
            if is_curved(&edges[u.edge as usize]) {
                most += ids.windows(2).map(|w| most_sag(point(w[0]).distance_squared(point(w[1])), turn)).sum::<f64>();
                steps.extend(ids.windows(2).enumerate().map(|(k, w)| ((u.edge, k), w[0], w[1])));
            }
        }
    }
    if most <= budget || steps.is_empty() {
        return (Vec::new(), 0.0);
    }
    // (Its rows sag together: what one rim loses along the face the next row gives back.)
    let strip = strip_area(edges, face, m, bends, nodes);
    if strip.is_some_and(|own| before || (area - own).abs() <= own * area_off(defl)) {
        return (Vec::new(), 0.0);
    }
    // How much more a triangle covers than the surface under it: a narrow face's stands up from it, or lies turned over.
    let normal = |i: u32| m.normals[i as usize];
    let doubled = |t: &[u32; 3]| (point(t[1]) - point(t[0])).cross(point(t[2]) - point(t[0]));
    let under = |t: &[u32; 3]| doubled(t).dot((normal(t[0]) + normal(t[1]) + normal(t[2])).normalize_or_zero()) / 2.0;
    let way = 1f64.copysign(m.triangles.iter().map(under).sum());
    // Each step's triangle, as wound, and the longest step at each node.
    let key = |a: u32, b: u32| (a.min(b), a.max(b));
    let mut on: HashMap<(u32, u32), Option<[u32; 3]>> = steps.iter().map(|&(_, a, b)| (key(a, b), None)).collect();
    let long = |k: usize| point(steps[k].1).distance_squared(point(steps[k].2));
    let mut longest: HashMap<u32, usize> = Default::default();
    for (k, &(_, a, b)) in steps.iter().enumerate() {
        for i in [a, b] {
            let at = longest.entry(i).or_insert(k);
            if long(k) > long(*at) {
                *at = k;
            }
        }
    }
    // (What a triangle covers too much is its longest step's, or the one's it reaches to: how far along the bend it runs.)
    let mut more = vec![0.0; steps.len()];
    for t in &m.triangles {
        for s in [0, 1, 2].map(|k| [t[k], t[(k + 1) % 3], t[(k + 2) % 3]]) {
            if let Some(o) = on.get_mut(&key(s[0], s[1])) {
                *o = Some(s);
            }
        }
        if let Some(k) = t.iter().filter_map(|i| longest.get(i).copied()).max_by(|&a, &b| long(a).total_cmp(&long(b))) {
            let normals = t.map(normal);
            let mean = (normals[0] + normals[1] + normals[2]).normalize_or_zero();
            // (A smooth bend's triangle leans from its corners' normals too, a third of this at most on a round.)
            let bend: f64 = normals.iter().map(|n| n.reject_from_normalized(mean).length_squared()).sum::<f64>() / 16.0;
            let flat = doubled(t).length() / 2.0;
            more[k] += (flat - way * under(t) - bend * flat).max(0.0);
        }
    }
    // (A flat ring's two rims bend the same way: a chord past the other's curve isn't past its chord.)
    let ring = matches!(face.surface, MeshSurface::Plane { .. }) && ring_center(edges, face).is_some();
    let mut over: Vec<Step> = Vec::new();
    let lost: Vec<(Step, f64)> = steps
        .iter()
        .zip(more)
        .filter_map(|(&((e, k), a, b), more)| {
            let (n, first) = (nodes[e as usize].as_ref()?, a);
            let [a, b, c] = on[&key(a, b)]?;
            let (t0, t1) = (*n.params.get(k)?, *n.params.get(k + 1)?);
            let forth = if a == first { 1.0 } else { -1.0 };
            let up = way * forth * (normal(a) + normal(b)).normalize_or_zero();
            let Bend { cut, mid } = bends.of(e, (t0, n.points[k]), (t1, n.points[k + 1]))?;
            let (a, b) = (point(a), point(b));
            let along = (b - a).normalize_or_zero();
            let inward = (point(c) - a).reject_from_normalized(along);
            let (high, long, off) = (inward.length(), a.distance(b), 0.5 * (a + b) - mid);
            let sag = off.dot(inward.normalize_or_zero());
            // (Its curve comes that near to the other side of a narrow face: a chord past it turns triangles over.)
            if !ring && -sag > OVER * high && -sag * long * 2.0 / 3.0 > OVER_AREA * area {
                over.push((e, k));
            }
            Some(((e, k), cut.dot(up) - if before { 0.0 } else { more }))
        })
        .collect();
    let guess: f64 = lost.iter().map(|l| l.1).sum();
    let off = strip.map_or(guess, |own| own - area);
    // (Of the face's own area: a narrow ring's triangles cover more.)
    let budget = budget * ((area + off) / area).clamp(0.0, 1.0);
    let of = |l: &(Step, f64)| l.1 * off.signum();
    if off.is_nan() || off.abs() <= budget && strip.is_none() {
        return (over, off);
    }
    // The largest first: each with more than twice its share, or a quarter of the worst, and as many as bring the rest
    // within the budget (a step in halves is off by a quarter of it), with those just like the last.
    // (Those as short as the curls left alone inside the face stay, if shorter than it is wide.)
    let round: f64 = steps.iter().map(|s| point(s.1).distance(point(s.2))).sum();
    let least = face_curls(&m.points, defl).min(2.0 * area / round);
    let short: HashSet<Step> = steps.iter().filter(|s| point(s.1).distance(point(s.2)) <= least).map(|s| s.0).collect();
    let mut most: Vec<(Step, f64)> = lost.iter().map(|l| (l.0, of(l))).filter(|l| l.1 > 0.0 && !short.contains(&l.0)).collect();
    most.sort_by(|a, b| b.1.total_cmp(&a.1));
    let share = (2.0 * budget / lost.len() as f64).min(0.25 * most.first().map_or(0.0, |l| l.1));
    let (mut need, mut last) = ((off.abs() - SAG_LEFT * budget) / 0.75, f64::INFINITY);
    for (step, by) in most {
        if need <= 0.0 && by < share.min(0.9 * last) {
            break;
        }
        need -= by;
        last = by;
        over.push(step);
    }
    (over, off)
}

/// The steps of a face's outline (its nodes `at` on a plane) that cross or touch another they don't meet at a node, on
/// the grid the triangulation works on.
fn crossed_steps(at: &[cdt::Pt], face: &MeshFace, edge_nodes: &[Vec<Vec<u32>>]) -> Vec<Crossing> {
    let (lo, hi) = edge_nodes.iter().flatten().flatten().fold((DVec2::splat(f64::MAX), DVec2::splat(f64::MIN)), |(a, b), &i| {
        let q = DVec2::new(at[i as usize].x, at[i as usize].y);
        (a.min(q), b.max(q))
    });
    let size = (hi - lo).max_element();
    if !(size > 0.0 && size.is_finite()) {
        return Vec::new();
    }
    let on_grid = |i: u32| {
        let f = |x: f64, lo: f64| ((x - lo) * (cdt::GRID / size)).round() as i64;
        (f(at[i as usize].x, lo.x), f(at[i as usize].y, lo.y))
    };
    let (mut sides, mut steps) = (Vec::new(), Vec::new());
    for (uses, ids) in face.loops.iter().zip(edge_nodes) {
        for (u, ids) in uses.iter().zip(ids) {
            sides.extend(ids.windows(2).map(|w| (on_grid(w[0]), on_grid(w[1]))));
            steps.extend((0..ids.len().saturating_sub(1)).map(|k| (u.edge, k)));
        }
    }
    // (An edge used twice by the face lies on itself.)
    cdt::crossings(&sides, CROSSED_MOST).unwrap_or_default().into_iter().map(|(a, b)| (steps[a], steps[b])).filter(|(a, b)| a != b).collect()
}

/// `f` of each of 0..n, in runs of `run` on scoped threads (not a shared pool, whose idle callers would take up
/// other jobs: another body's mesh, waiting on the kernel's mesh lock this one holds); (index, value) in no
/// particular order.
fn in_parallel<T: Send>(n: usize, run: usize, f: impl Fn(usize) -> T + Sync) -> Vec<(usize, T)> {
    // (Asked once: the system's answer reads files, longer than a small face's mesh.)
    static CPUS: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    let threads = CPUS.get_or_init(|| std::thread::available_parallelism().map_or(1, |n| n.get())).min(&8).min(&n.div_ceil(run)).to_owned();
    if threads <= 1 {
        return (0..n).map(|i| (i, f(i))).collect();
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let work = || {
        let mut got = Vec::new();
        loop {
            let a = next.fetch_add(run, std::sync::atomic::Ordering::Relaxed);
            if a >= n || crate::cancelled() {
                return got;
            }
            got.extend((a..(a + run).min(n)).map(|i| (i, f(i))));
        }
    };
    // (Each worker with the caller's cancel flag and the kernel's state, as the Boolean's.)
    let (flag, state) = (crate::thread_cancel(), crate::thread_state());
    let worker = || {
        crate::set_thread_cancel(flag);
        let back = state.map(|(h, s)| (h, (h.enter)(s)));
        let got = work();
        if let Some((h, b)) = back {
            (h.leave)(b);
        }
        got
    };
    std::thread::scope(|sc| {
        let others: Vec<_> = (1..threads).map(|_| sc.spawn(worker)).collect();
        let mut all = work();
        for h in others {
            all.extend(h.join().unwrap_or_default());
        }
        all
    })
}

/// A face's triangles are looked at this many at a time, each run on a thread of its own.
const TRIANGLES: usize = 16384;

/// `f` of each run of 0..n, in order.
fn by_runs<T: Send>(n: usize, f: impl Fn(std::ops::Range<usize>) -> T + Sync) -> Vec<T> {
    let mut runs = in_parallel(n.div_ceil(TRIANGLES), 1, |k| f(k * TRIANGLES..((k + 1) * TRIANGLES).min(n)));
    runs.sort_unstable_by_key(|run| run.0);
    runs.into_iter().map(|run| run.1).collect()
}

/// Each of `out_w` × `out_h` cells' least of `grid` (`w` × `h`, row by row) over its window of 4 × 4 (one back, two
/// on, cut at the grid's ends): along the rows, then down the columns.
fn window_min(grid: &[(f64, f64)], w: usize, h: usize, out_w: usize, out_h: usize) -> Vec<(f64, f64)> {
    let least = |a: (f64, f64), b: &(f64, f64)| (a.0.min(b.0), a.1.min(b.1));
    let window = |k: usize, n: usize| k.saturating_sub(1)..=(k + 2).min(n - 1);
    let along: Vec<(f64, f64)> = (0..h).flat_map(|j| (0..out_w).map(move |i| grid[j * w..][window(i, w)].iter().fold((f64::MAX, f64::MAX), least))).collect();
    let mut out = vec![(f64::MAX, f64::MAX); out_w * out_h];
    for (j, row) in out.chunks_mut(out_w).enumerate() {
        for jj in window(j, h) {
            for (o, a) in row.iter_mut().zip(&along[jj * out_w..]) {
                *o = least(*o, a);
            }
        }
    }
    out
}

/// One face, its edges' nodes from `nodes`.
/// `defl` and, for a free-form face's steps, `free` ([`MeshNurbs::linear`]).
fn mesh_face(edges: &[MeshEdge], face: &MeshFace, nodes: &[Option<EdgeNodes>], (defl, free): (Deflection, Deflection), nurbs: MeshNurbs, pcurves: Option<&[Vec<Option<u32>>]>, outline: &mut Outline) -> Option<FaceMesh> {
    match face.surface {
        MeshSurface::Nurbs { index } => {
            let s = nurbs.surfaces.get(index as usize)?;
            let pc = pcurves.map(|p| (p, nurbs.curves));
            mesh_ruled(edges, face, s, nodes, pc).or_else(|| mesh_grid(edges, face, &GridNurbs::new(s, s.closed_in_u()), nodes, (defl, free), pc, outline))
        }
        MeshSurface::Offset { index, by } => {
            let s = nurbs.surfaces.get(index as usize)?;
            let base = GridNurbs::new(s, s.closed_in_u());
            mesh_grid(edges, face, &GridOffset { base, by }, nodes, (defl, free), pcurves.map(|p| (p, nurbs.curves)), outline)
        }
        MeshSurface::Plane { origin, normal, xdir } => mesh_plane(edges, face, origin, normal, xdir, nodes, outline),
        // A strip's rows, else (a piece bounded by other curves: a knurl's lands) a grid as a B-spline's.
        MeshSurface::Cylinder { origin, axis, xdir, direct, radius } => mesh_revolved(edges, face, &Revolved::new(origin, axis, xdir, direct, radius, 0.0, 0.0), nodes, defl, outline),
        MeshSurface::Cone { origin, axis, xdir, direct, radius, angle } => mesh_revolved(edges, face, &Revolved::new(origin, axis, xdir, direct, radius, angle, 0.0), nodes, defl, outline),
        MeshSurface::Torus { origin, axis, xdir, direct, radius, minor } if minor > 0.0 && radius > 0.0 && (radius > minor || beside_the_axis(edges, face, origin, axis, nodes)) => mesh_revolved(edges, face, &Revolved::new(origin, axis, xdir, direct, radius, 0.0, minor), nodes, defl, outline),
        // Its tube crosses its axis, and the face too, or it has a whole turn round it for an outline.
        MeshSurface::Torus { .. } => None,
        MeshSurface::Sphere { origin, .. } if cut_by_a_chord(edges, face, origin, nodes, defl.angular) => None,
        MeshSurface::Sphere { origin, axis, xdir, direct, radius } if radius > 0.0 => mesh_revolved(edges, face, &Revolved::new(origin, axis, xdir, direct, 0.0, 0.0, radius), nodes, defl, outline),
        MeshSurface::Sphere { .. } => None,
        MeshSurface::Revolution { curve, origin, axis, by } => {
            let s = Revolution::new(nurbs.curves.get(curve as usize)?, origin, axis, by)?;
            mesh_grid(edges, face, &s, nodes, (defl, free), pcurves.map(|p| (p, nurbs.curves)), outline)
        }
        MeshSurface::Other => None,
    }
}

/// Whether a straight edge cuts a ball's face short, over more of its turn than a curved edge's step: no line lies on a ball,
/// and the grid's nodes would go on past it, as far as the ball bulges there, and fold back.
fn cut_by_a_chord(edges: &[MeshEdge], face: &MeshFace, origin: DVec3, nodes: &[Option<EdgeNodes>], step: f64) -> bool {
    face.loops.iter().flatten().filter(|u| edges[u.edge as usize].curve == Some(Curve::Line)).any(|u| {
        let Some([a, b]) = nodes.get(u.edge as usize).and_then(|n| n.as_ref()).map(|n| n.points.as_slice()) else { return false };
        (*a - origin).angle_between(*b - origin) > step
    })
}

/// Whether a face stays beside `axis`: none of its loops ends there or goes round it. (On a torus whose tube is thicker
/// than its ring is wide; a node of the part inside the axis is off the surface as [`Revolved::uv`] has it.)
fn beside_the_axis(edges: &[MeshEdge], face: &MeshFace, origin: DVec3, axis: DVec3, nodes: &[Option<EdgeNodes>]) -> bool {
    face.loops.iter().all(|l| {
        let turned: Option<f64> = l
            .iter()
            .map(|u| {
                let n = nodes.get(u.edge as usize)?.as_ref().filter(|_| edges[u.edge as usize].curve != Some(Curve::Degenerate))?;
                let turn: f64 = n.points.windows(2).map(|w| turn_between(w[0] - origin, w[1] - origin, axis)).sum();
                Some(if u.reversed { -turn } else { turn })
            })
            .sum();
        turned.is_some_and(|t| t.abs() < 1.0)
    })
}

/// A curve in a plane through an axis turned round it (OCCT's surface of revolution): `origin + R(u) (C(v) - origin)`,
/// or the line `by` beside that curve in its plane.
struct Revolution<'a> {
    c: &'a NurbsCurve,
    origin: DVec3,
    axis: DVec3,
    /// The curve's plane's direction away from the axis (u 0's).
    e0: DVec3,
    by: f64,
    closed: bool,
    vknots: Vec<f64>,
}

impl<'a> Revolution<'a> {
    fn new(c: &'a NurbsCurve, origin: DVec3, axis: DVec3, by: f64) -> Option<Revolution<'a>> {
        let axis = axis.try_normalize()?;
        let off = |p: DVec3| (p - origin) - axis * (p - origin).dot(axis);
        let e0 = c.poles.iter().map(|&p| off(p)).max_by(|a, b| a.length().total_cmp(&b.length()))?.try_normalize()?;
        let mut vknots = c.knots.clone();
        vknots.dedup();
        let (v0, v1) = c.range();
        let closed = c.at(v0).distance(c.at(v1)) <= 1e-9 * c.poles.iter().map(|p| p.distance(origin)).fold(0.0, f64::max);
        Some(Revolution { c, origin, axis, e0, by, closed, vknots })
    }
    /// The turned line's point and derivatives at `v` (the second one exact across the line only).
    fn line(&self, v: f64) -> [DVec3; 3] {
        let [c, c1, c2] = self.c.derivs(v);
        let speed = c1.length();
        if self.by == 0.0 || speed < 1e-300 {
            return [c, c1, c2];
        }
        let across = self.axis.cross(self.e0).cross(c1) / speed;
        let shrunk = 1.0 - self.by * c2.dot(across) / (speed * speed);
        [c + self.by * across, c1 * shrunk, c2 * shrunk]
    }
    /// The curve's nearest point to `p` from the one at `v` on, by Newton's steps.
    fn foot(&self, p: DVec3, mut v: f64) -> f64 {
        let (v0, v1) = self.c.range();
        for _ in 0..20 {
            let [c, c1, c2] = self.c.derivs(v);
            let step = (p - c).dot(c1) / (c1.length_squared() - (p - c).dot(c2));
            if !step.is_finite() {
                break;
            }
            v = (v + step).clamp(v0, v1);
            if step.abs() <= 1e-14 * (v1 - v0) {
                break;
            }
        }
        v
    }
    /// The parameter of a point `p` of the curve's plane on the line, and how far off it lies.
    fn on_line(&self, p: DVec3) -> (f64, f64) {
        let ((v0, v1), (mut v, mut far)) = (self.c.range(), self.c.param_of(p));
        // (Just short of a closed curve's end its start is as near: from the end too.)
        if self.closed && v == v0 {
            let last = self.foot(p, v1);
            let d = self.c.at(last).distance(p);
            if d < far {
                (v, far) = (last, d);
            }
        }
        if self.by == 0.0 {
            return (v, far);
        }
        // (The curve's nearest point is the foot of the line's too, unless another stretch of the curve comes nearer.)
        let off = |v: f64| (self.line(v)[0] - p).length();
        let near = (v, off(v));
        if near.1 <= 1e-9 * (1.0 + p.abs().max_element()) {
            return near;
        }
        let n = 16 * self.vknots.len();
        let sample = |k: usize| v0 + (v1 - v0) * k as f64 / n as f64;
        let v = self.foot(p, (0..=n).map(sample).min_by(|&a, &b| off(a).total_cmp(&off(b))).unwrap_or(v));
        let other = (v, off(v));
        if other.1 < near.1 { other } else { near }
    }
    /// `x` (a vector from the axis' origin) turned by `u` round the axis.
    fn turn(&self, x: DVec3, (s, c): (f64, f64)) -> DVec3 {
        x * c + self.axis.cross(x) * s + self.axis * (self.axis.dot(x) * (1.0 - c))
    }
}

impl GridSurface for Revolution<'_> {
    fn degenerate_edges_run_along_u(&self) -> bool {
        true
    }
    fn name(&self) -> &'static str {
        "revolution"
    }
    fn closed(&self) -> bool {
        true
    }
    fn range(&self) -> ((f64, f64), (f64, f64)) {
        ((f64::NEG_INFINITY, f64::INFINITY), self.c.range())
    }
    fn breaks(&self, along_u: bool) -> &[f64] {
        if along_u { &[] } else { &self.vknots }
    }
    fn derivs(&self, u: f64, v: f64) -> [DVec3; 6] {
        let t = u.sin_cos();
        let [c, c1, c2] = self.line(v);
        let p = self.origin + self.turn(c - self.origin, t);
        let su = self.axis.cross(p - self.origin);
        let sv = self.turn(c1, t);
        [p, su, sv, self.axis.cross(su), self.axis.cross(sv), self.turn(c2, t)]
    }
    fn at(&self, u: f64, v: f64) -> DVec3 {
        let c = if self.by == 0.0 { self.c.at(v) } else { self.line(v)[0] };
        self.origin + self.turn(c - self.origin, u.sin_cos())
    }
    fn param_of(&self, p: DVec3, seed: Option<DVec2>) -> (DVec2, f64) {
        let wrap = |d: f64| d - (d / TAU).round() * TAU;
        // u: the point's angle round the axis from the curve's plane; v: its place turned back into that plane.
        let x = p - self.origin;
        let r = x - self.axis * x.dot(self.axis);
        let mut u = if r.length() > 0.0 { self.e0.cross(r).dot(self.axis).atan2(self.e0.dot(r)) } else { seed.map_or(0.0, |s| s.x) };
        if let Some(s) = seed {
            u = s.x + wrap(u - s.x);
        }
        let back = self.origin + self.turn(x, (-u).sin_cos());
        let (v, _) = self.on_line(back);
        // A closed curve's seam (an oval ring's) is at either end of it: the end nearer the last node.
        let (v0, v1) = self.c.range();
        let v = match seed {
            Some(s) if self.closed && v - v0 <= 1e-7 * (v1 - v0) && s.y > 0.5 * (v0 + v1) => v1,
            Some(s) if self.closed && v1 - v <= 1e-7 * (v1 - v0) && s.y < 0.5 * (v0 + v1) => v0,
            _ => v,
        };
        (DVec2::new(u, v), (GridSurface::at(self, u, v) - p).length())
    }
}

/// A B-spline straight across v (degree 1, one span: an extruded curve, a gear's tooth flank) in one loop of two rims
/// (constant v) and two straight sides (constant u, a node at each end): the rims' nodes zipped by u, no grid. The
/// grid put ~1000 rows along the straight way of cf-drive-train-generator's flanks (590,000 triangles each; core 11-06).
fn mesh_ruled(edges: &[MeshEdge], face: &MeshFace, s: &NurbsSurface, nodes: &[Option<EdgeNodes>], pcurves: Option<FaceCurves>) -> Option<FaceMesh> {
    if s.vdegree != 1 || s.nv != 2 || face.loops.len() != 1 || face.loops[0].len() != 4 || s.nu == 0 {
        return None;
    }
    // Its rims each other's translates (an extrusion): the straight lines between them are the surface's, so the
    // rims' own nodes are fine enough across it.
    let along = s.poles[1] - s.poles[0];
    let size = s.poles.iter().fold(0.0f64, |m, p| m.max(p.abs().max_element())).max(along.length());
    if (0..s.nu).any(|i| (s.poles[i * 2 + 1] - s.poles[i * 2] - along).length() > 1e-9 * size) {
        return None;
    }
    let (points, per_use) = loop_nodes(edges, &face.loops[0], nodes)?;
    let edge_nodes: Vec<Vec<Vec<u32>>> = vec![per_use.iter().map(|idx| idx.iter().map(|&i| i as u32).collect()).collect()];
    let grid = GridNurbs::new(s, s.closed_in_u());
    let uv = uv_from_curves(face, &edge_nodes, nodes, pcurves?, &grid, &points).filter(|c| c.1)?.0;
    let ((u0, u1), (v0, v1)) = s.range();
    let (tu, tv) = (1e-9 * (u1 - u0).abs().max(1.0), 1e-9 * (v1 - v0).abs().max(1.0));
    // Rims by their v, each its nodes by u; the sides straight (their two ends only).
    let mut rims: Vec<(f64, Vec<usize>)> = Vec::new();
    let mut sides = 0;
    for idx in &per_use {
        let (lo, hi) = idx.iter().fold((DVec2::splat(f64::MAX), DVec2::splat(f64::MIN)), |(lo, hi), &i| (lo.min(uv[i]), hi.max(uv[i])));
        if hi.y - lo.y <= tv {
            rims.push((lo.y, idx.clone()));
        } else if hi.x - lo.x <= tu && idx.len() == 2 {
            sides += 1;
        } else {
            return None;
        }
    }
    if rims.len() != 2 || sides != 2 {
        return None;
    }
    rims.sort_by(|a, b| a.0.total_cmp(&b.0));
    for r in &mut rims {
        r.1.sort_by(|&a, &b| uv[a].x.total_cmp(&uv[b].x));
    }
    let (a, b) = (&rims[0].1, &rims[1].1);
    if (uv[a[0]].x - uv[b[0]].x).abs() > tu || (uv[a[a.len() - 1]].x - uv[b[b.len() - 1]].x).abs() > tu {
        return None;
    }
    // Zipped by u, counter-clockwise on (u, v) (about Su × Sv).
    let mut triangles = Vec::with_capacity(a.len() + b.len());
    let (mut i, mut j) = (0, 0);
    while i + 1 < a.len() || j + 1 < b.len() {
        let next_a = i + 1 < a.len() && (j + 1 >= b.len() || uv[a[i + 1]].x <= uv[b[j + 1]].x);
        if next_a {
            triangles.push([a[i] as u32, a[i + 1] as u32, b[j] as u32]);
            i += 1;
        } else {
            triangles.push([a[i] as u32, b[j + 1] as u32, b[j] as u32]);
            j += 1;
        }
    }
    let normals: Vec<DVec3> = uv.iter().map(|q| normal_of(&grid.d1(q.x, q.y))).collect();
    if normals.contains(&DVec3::ZERO) {
        return None;
    }
    Some(FaceMesh { points, normals, triangles, edge_nodes })
}

fn mesh_revolved(edges: &[MeshEdge], face: &MeshFace, s: &Revolved, nodes: &[Option<EdgeNodes>], defl: Deflection, outline: &mut Outline) -> Option<FaceMesh> {
    mesh_strip(edges, face, s, nodes, defl).or_else(|| mesh_grid(edges, face, s, nodes, (defl, defl), None, outline))
}

/// A cylinder (`angle` 0), cone or torus (`minor` > 0, `radius` the major one; a sphere's 0) in OCCT's
/// parameters.
struct Revolved {
    origin: DVec3,
    axis: DVec3,
    xdir: DVec3,
    /// `axis` × `xdir`, or minus that when the frame isn't direct.
    ydir: DVec3,
    radius: f64,
    /// A cone's half-angle: its sine and cosine.
    angle: (f64, f64),
    minor: f64,
    /// 1 when (`xdir`, `ydir`, `axis`) is right-handed, else −1.
    hand: f64,
}

impl Revolved {
    fn new(origin: DVec3, axis: DVec3, xdir: DVec3, direct: bool, radius: f64, angle: f64, minor: f64) -> Revolved {
        let y = axis.cross(xdir);
        Revolved { origin, axis, xdir, ydir: if direct { y } else { -y }, radius, angle: angle.sin_cos(), minor, hand: if direct { 1.0 } else { -1.0 } }
    }
    fn torus(&self) -> bool {
        self.minor > 0.0
    }
    /// (u in (−π, π], v) of a point on the surface (a torus's v in (−π, π] too).
    fn uv(&self, p: DVec3) -> DVec2 {
        let d = p - self.origin;
        let (x, y, z) = (d.dot(self.xdir), d.dot(self.ydir), d.dot(self.axis));
        let v = if self.torus() { z.atan2(x.hypot(y) - self.radius) } else { z / self.angle.1 };
        DVec2::new(y.atan2(x), v)
    }
    /// The radius of the circle at constant v.
    fn ring(&self, v: f64) -> f64 {
        if self.torus() { self.radius + self.minor * v.cos() } else { self.radius + v * self.angle.0 }
    }
    /// The sine and cosine of v that [`Revolved::at`] wants (a torus's; a cone's aren't used).
    fn v_trig(&self, v: f64) -> (f64, f64) {
        if self.torus() { v.sin_cos() } else { (0.0, 1.0) }
    }
    /// The normal of the side line through u at v (u's sine and cosine, v's [`Revolved::v_trig`]) leaving the
    /// apex or pole there: ∂u × ∂v without ∂u's length (none there), `sign` that length's sign beside it.
    fn side_normal(&self, (su, cu): (f64, f64), (sv, cv): (f64, f64), sign: f64) -> Option<DVec3> {
        let radial = cu * self.xdir + su * self.ydir;
        let tangent = -su * self.xdir + cu * self.ydir;
        let dv = if self.torus() { self.minor * (-sv * radial + cv * self.axis) } else { self.angle.0 * radial + self.angle.1 * self.axis };
        (sign * tangent.cross(dv)).try_normalize()
    }
    /// The point and the surface's own normal (∂u × ∂v, unit; none at an apex) at u (its sine and cosine) and
    /// v (and its, [`Revolved::v_trig`]): the trigonometry once per row and column, not per node.
    fn at(&self, (su, cu): (f64, f64), v: f64, (sv, cv): (f64, f64)) -> (DVec3, Option<DVec3>) {
        let radial = cu * self.xdir + su * self.ydir;
        let tangent = -su * self.xdir + cu * self.ydir;
        let (ring, dv, z) = if self.torus() {
            (self.radius + self.minor * cv, self.minor * (-sv * radial + cv * self.axis), self.minor * sv)
        } else {
            let (s, c) = self.angle;
            (self.radius + v * s, s * radial + c * self.axis, v * c)
        };
        let p = self.origin + ring * radial + z * self.axis;
        if self.torus() {
            // ∂u × ∂v is ring · minor · (cos v · radial + sin v · axis), handed as the frame: unit as it is.
            let ok = ring.abs() * self.minor > 1e-12 * self.radius.max(1e-9) * self.minor.max(1.0);
            return (p, ok.then(|| (self.hand * ring.signum()) * (cv * radial + sv * self.axis)));
        }
        let n = (ring * tangent).cross(dv);
        (p, (n.length() > 1e-12 * self.radius.max(1e-9) * self.minor.max(1.0)).then(|| n.normalize()))
    }
}

/// A cylinder, cone or torus between two rims at constant v (circles round the axis) and at most two sides at
/// constant u (seams; a cylinder's or cone's straight, a torus's arcs round its tube): rows of nodes at the
/// rims and at the sides' nodes in between, each zipped to the next by u, as the kernel's strips.
fn mesh_strip(edges: &[MeshEdge], face: &MeshFace, s: &Revolved, nodes: &[Option<EdgeNodes>], defl: Deflection) -> Option<FaceMesh> {
    if face.loops.len() > 2 {
        return None;
    }
    let wrap = |d: f64| d - (d / TAU).round() * TAU;
    // Every use's nodes in (u, v), unwrapped along each loop (a seam's two uses at u and u + 2π).
    struct Side {
        uv: Vec<DVec2>,
        points: Vec<DVec3>,
    }
    let mut sides: Vec<(usize, usize, Side)> = Vec::new();
    for (l, uses) in face.loops.iter().enumerate() {
        let (pts, per_use) = loop_nodes(edges, uses, nodes)?;
        let mut uv: Vec<DVec2> = pts.iter().map(|&p| s.uv(p)).collect();
        // An apex or pole (a degenerate edge) has no u of its own: its use runs from its start parameter to its
        // end one (the surface's u), a whole turn kept as it is.
        let mut turn: Vec<Option<f64>> = vec![None; uv.len()];
        for (k, idx) in per_use.iter().enumerate() {
            let e = edges.get(uses[k].edge as usize)?;
            if e.curve == Some(Curve::Degenerate) {
                let (a, b, ta, tb) = if uses[k].reversed { (idx[1], idx[0], e.t1, e.t0) } else { (idx[0], idx[1], e.t0, e.t1) };
                if b != a + 1 {
                    return None;
                }
                uv[a].x = ta;
                turn[b] = Some(tb - ta);
            }
        }
        for k in 1..uv.len() {
            uv[k].x = uv[k - 1].x + turn[k].unwrap_or_else(|| wrap(uv[k].x - uv[k - 1].x));
            if s.torus() {
                uv[k].y = uv[k - 1].y + wrap(uv[k].y - uv[k - 1].y);
            }
        }
        // The closing node (the loop's first again) at its unwrapped place after the last.
        let last = uv[uv.len() - 1];
        let close = DVec2::new(last.x + wrap(uv[0].x - last.x), if s.torus() { last.y + wrap(uv[0].y - last.y) } else { uv[0].y });
        for (k, idx) in per_use.iter().enumerate() {
            // Along the use: from v[0] to v[1] reversed when the use runs backwards.
            let along: Vec<usize> = if uses[k].reversed { idx.iter().rev().copied().collect() } else { idx.clone() };
            let n = along.len();
            let side_uv: Vec<DVec2> = along
                .iter()
                .enumerate()
                .map(|(j, &i)| {
                    // The last node of the loop's last use is the loop's first, one turn on.
                    if j + 1 == n && i == 0 { close } else { uv[i] }
                })
                .collect();
            sides.push((l, k, Side { uv: side_uv, points: along.iter().map(|&i| pts[i]).collect() }));
        }
    }
    let (umin, umax) = sides.iter().flat_map(|(_, _, sd)| sd.uv.iter()).fold((f64::MAX, f64::MIN), |(a, b), q| (a.min(q.x), b.max(q.x)));
    let span = sides.iter().flat_map(|(_, _, sd)| sd.uv.iter()).fold(0.0f64, |m, q| m.max(q.y.abs())).max(umax - umin).max(1.0);
    let tol = 1e-9 * span.max(s.radius);
    // (A rim that is a B-spline runs within the kernel's own tolerance of its circle.)
    let tol_v = tol.max((RIM_OFF / if s.torus() { s.minor } else { 1.0 }).min(1e-3));
    // Rims (v constant) and sides (u constant).
    let mut rims: Vec<(f64, Vec<(f64, DVec3)>)> = Vec::new();
    let mut cols: Vec<(f64, Vec<(f64, DVec3)>)> = Vec::new();
    for (_, _, sd) in &sides {
        let (v0, v1) = sd.uv.iter().fold((f64::MAX, f64::MIN), |(a, b), q| (a.min(q.y), b.max(q.y)));
        let (u0, u1) = sd.uv.iter().fold((f64::MAX, f64::MIN), |(a, b), q| (a.min(q.x), b.max(q.x)));
        let (list, key, by_u) = if v1 - v0 <= tol_v {
            (&mut rims, v0, true)
        } else if u1 - u0 <= tol {
            (&mut cols, u0, false)
        } else {
            return None;
        };
        let at = match list.iter().position(|r| (r.0 - key).abs() <= if by_u { tol_v } else { tol }) {
            Some(i) => i,
            None => {
                list.push((key, Vec::new()));
                list.len() - 1
            }
        };
        list[at].1.extend(sd.uv.iter().zip(&sd.points).map(|(q, p)| (if by_u { q.x } else { q.y }, *p)));
    }
    if rims.len() != 2 || cols.len() > 2 || cols.iter().any(|c| (c.0 - umin).abs() > tol && (c.0 - umax).abs() > tol) || (s.torus() && cols.is_empty()) {
        return None;
    }
    rims.sort_by(|a, b| a.0.total_cmp(&b.0));
    cols.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (vlo, vhi) = (rims[0].0, rims[1].0);
    // Each rim and side by u or v, shared ends once.
    for r in rims.iter_mut().chain(cols.iter_mut()) {
        r.1.sort_by(|a, b| a.0.total_cmp(&b.0));
        r.1.dedup_by(|b, a| b.0 - a.0 <= tol);
    }
    for r in &rims {
        if r.1.len() < 2 || (r.1[0].0 - umin).abs() > tol || (r.1[r.1.len() - 1].0 - umax).abs() > tol {
            return None;
        }
    }
    // The sides run from rim to rim, through the same v's (a cylinder's or cone's none between), or nearly: a B-spline's
    // steps and its mirror's differ a little.
    let side_step = cols.first().map_or(0.0, |c| c.1.windows(2).map(|w| w[1].0 - w[0].0).fold(f64::MAX, f64::min));
    for c in &cols {
        if (c.1[0].0 - vlo).abs() > tol_v || (c.1[c.1.len() - 1].0 - vhi).abs() > tol_v || c.1.len() != cols[0].1.len() || c.1.iter().zip(&cols[0].1).any(|(a, b)| (a.0 - b.0).abs() > tol_v.max(0.1 * side_step)) {
            return None;
        }
    }
    if !s.torus() && cols.iter().any(|c| c.1.len() > 2) {
        return None;
    }
    // Rows from vlo to vhi: the rims, and between them a row at each side node's v (its ends the sides' nodes,
    // split round the axis as a circle there would be).
    // Per row its v and nodes: u, point, normal.
    type Row = (f64, Vec<(f64, DVec3, DVec3)>);
    let mut rows: Vec<Row> = Vec::new();
    let apex = |v: f64| s.ring(v).abs() <= 1e-9 * (s.radius + s.minor);
    let rim = |r: &(f64, Vec<(f64, DVec3)>)| -> Option<Row> {
        if apex(r.0) {
            // Its point for now (its nodes once the next row's are known, below).
            return Some((r.0, vec![(f64::NAN, r.1[0].1, DVec3::ZERO)]));
        }
        let vt = s.v_trig(r.0);
        Some((r.0, r.1.iter().map(|&(u, p)| Some((u, p, s.at(u.sin_cos(), r.0, vt).1?))).collect::<Option<_>>()?))
    };
    rows.push(rim(&rims[0])?);
    if let Some(c0) = cols.first() {
        let ends = [cols.iter().find(|c| (c.0 - umin).abs() <= tol), cols.iter().find(|c| (c.0 - umax).abs() <= tol)];
        let mut trig: Vec<(f64, (f64, f64))> = Vec::new();
        // A round so thin that its rims' steps, or its rows' own, sag a good part of the way from row to row.
        let apart = c0.1.windows(2).map(|w| s.minor * (w[1].0 - w[0].0)).fold(f64::MAX, f64::min);
        let longest = rims.iter().flat_map(|r| r.1.windows(2)).map(|w| w[1].0 - w[0].0).fold(0.0, f64::max);
        let own = |v: f64| (umax - umin) / arc_steps(umax - umin, s.ring(v), defl) as f64;
        let sags = |v: f64, step: f64| s.ring(v).abs() * (1.0 - (0.5 * step).cos()) > NARROW * apart;
        let narrow = c0.1.len() > 2 && !rims.iter().any(|r| apex(r.0)) && (sags(vlo, longest) || sags(vhi, longest) || c0.1[1..c0.1.len() - 1].iter().any(|q| sags(q.0, own(q.0))));
        let across = if narrow { both_rims(&rims[0].1, &rims[1].1) } else { Vec::new() };
        for k in 1..c0.1.len().saturating_sub(1) {
            let v = c0.1[k].0;
            let vt = s.v_trig(v);
            // The u's and their sines and cosines, the same for each row of as many nodes.
            if narrow {
                // (Its nodes across from the rims': of steps of its own, triangles to the rims' stood up.)
                let most = 2.0 * (1.0 - (NARROW * apart / s.ring(v).abs()).min(1.0)).acos();
                let own = own(v);
                let mut last = umin;
                trig = vec![(umin, umin.sin_cos())];
                for (i, &u) in across.iter().enumerate().skip(1) {
                    let next = across.get(i + 1).copied().unwrap_or(umax);
                    if u >= umax - tol {
                        break;
                    }
                    if next - last > most.min(1.0001 * own) {
                        trig.push((u, u.sin_cos()));
                        last = u;
                    }
                }
                trig.push((umax, umax.sin_cos()));
            } else if trig.len() != arc_steps(umax - umin, s.ring(v), defl) + 1 {
                let n = arc_steps(umax - umin, s.ring(v), defl);
                trig = (0..=n)
                    .map(|j| {
                        let u = if j == n { umax } else { umin + (umax - umin) * j as f64 / n as f64 };
                        (u, u.sin_cos())
                    })
                    .collect();
            }
            let n = trig.len() - 1;
            let mut row = Vec::with_capacity(n + 1);
            for (j, &(u, su)) in trig.iter().enumerate() {
                let (p, normal) = s.at(su, v, vt);
                let end = if j == 0 { ends[0] } else if j == n { ends[1] } else { None };
                row.push((u, end.map_or(p, |c| c.1[k].1), normal?));
            }
            rows.push((v, row));
        }
    }
    rows.push(rim(&rims[1])?);
    // An apex or pole: a node per triangle of the fan to it, at the middle u of the triangle's side, with the
    // normal of the side line there (a cone's is the same all along it; a sphere's pole's the axis), not one node
    // with one normal, which shaded a cone's tip as a round blob (PSUI-CONE-SHADING).
    let is_apex: Vec<bool> = rows.iter().map(|r| r.1.len() == 1 && r.1[0].0.is_nan()).collect();
    let last = rows.len() - 1;
    for (w, next) in [(0, 1), (last, last - 1)] {
        if !is_apex[w] {
            continue;
        }
        if is_apex[next] || rows[next].1.len() < 2 {
            return None;
        }
        let (v, p) = (rows[w].0, rows[w].1[0].1);
        let (vt, sign) = (s.v_trig(v), s.ring(rows[next].0).signum());
        let fan = rows[next].1.windows(2).map(|q| {
            let u = 0.5 * (q[0].0 + q[1].0);
            Some((u, p, s.side_normal(u.sin_cos(), vt, sign)?))
        });
        rows[w].1 = fan.collect::<Option<_>>()?;
    }
    let mut points = Vec::new();
    let mut normals = Vec::new();
    let mut base = Vec::with_capacity(rows.len());
    for (_, r) in &rows {
        base.push(points.len());
        points.extend(r.iter().map(|x| x.1));
        normals.extend(r.iter().map(|x| x.2));
    }
    // Each row zipped to the next (counter-clockwise in (u, v)), advancing on the row whose next node comes
    // first.
    let mut triangles = Vec::with_capacity(2 * points.len());
    for w in 0..rows.len() - 1 {
        let (lo, hi) = (&rows[w].1, &rows[w + 1].1);
        let (blo, bhi) = (base[w] as u32, base[w + 1] as u32);
        let (nlo, nhi) = (lo.len(), hi.len());
        // A fan to an apex: its k-th node in the k-th triangle.
        if is_apex[w + 1] {
            triangles.extend((0..nlo - 1).map(|k| [blo + k as u32, blo + k as u32 + 1, bhi + k as u32]));
            continue;
        }
        if is_apex[w] {
            triangles.extend((0..nhi - 1).map(|k| [blo + k as u32, bhi + k as u32 + 1, bhi + k as u32]));
            continue;
        }
        let (mut i, mut j) = (0, 0);
        while i + 1 < nlo || j + 1 < nhi {
            let on_lo = j + 1 == nhi || (i + 1 < nlo && lo[i + 1].0 <= hi[j + 1].0);
            if on_lo {
                triangles.push([blo + i as u32, blo + (i + 1) as u32, bhi + j as u32]);
                i += 1;
            } else {
                triangles.push([blo + i as u32, bhi + (j + 1) as u32, bhi + j as u32]);
                j += 1;
            }
        }
    }
    // Each use's nodes: found by (u, v), listed from the edge's start.
    let near_v = tol_v.max(0.1 * side_step);
    let node_of = |q: DVec2| -> Option<u32> {
        let w = rows.partition_point(|r| r.0 < q.y - near_v);
        let r = &rows.get(w).filter(|r| (r.0 - q.y).abs() <= near_v)?.1;
        if is_apex[w] {
            // Every node of an apex is its point: the nearest by u.
            return Some((base[w] + r.partition_point(|x| x.0 < q.x).min(r.len() - 1)) as u32);
        }
        let k = r.partition_point(|x| x.0 < q.x - tol);
        (k < r.len() && (r[k].0 - q.x).abs() <= tol).then_some((base[w] + k) as u32)
    };
    let mut edge_nodes: Vec<Vec<Vec<u32>>> = face.loops.iter().map(|l| vec![Vec::new(); l.len()]).collect();
    for (l, k, sd) in &sides {
        let mut ids: Vec<u32> = sd.uv.iter().map(|&q| node_of(q)).collect::<Option<_>>()?;
        if face.loops[*l][*k].reversed {
            ids.reverse();
        }
        edge_nodes[*l][*k] = ids;
    }
    Some(FaceMesh { points, normals, triangles, edge_nodes })
}

/// The u's of two rims' nodes together, but the coarser rim's that lie close beside one of the finer's.
fn both_rims(a: &[(f64, DVec3)], b: &[(f64, DVec3)]) -> Vec<f64> {
    let (fine, other) = if a.len() >= b.len() { (a, b) } else { (b, a) };
    let mut out = Vec::with_capacity(fine.len() + other.len());
    let mut j = 0;
    for w in fine.windows(2) {
        let (from, to) = (w[0].0, w[1].0);
        out.push(from);
        while j < other.len() && other[j].0 < to {
            let (u, close) = (other[j].0, 0.3 * (to - from));
            if u - out[out.len() - 1] > close && to - u > close {
                out.push(u);
            }
            j += 1;
        }
    }
    out.extend(fine.last().map(|q| q.0));
    out
}

/// A loop's nodes in order round it (each shared vertex once), and per use the indices of its edge's nodes
/// (from `v[0]` to `v[1]`) into that list. `None` when the uses don't join end to start.
fn loop_nodes(edges: &[MeshEdge], uses: &[Use], nodes: &[Option<EdgeNodes>]) -> Option<(Vec<DVec3>, Vec<Vec<usize>>)> {
    // A wire with no edges (MESH-EMPTY-LOOP-PANIC): nothing to go round.
    if uses.is_empty() {
        return None;
    }
    let ends = |u: &Use| -> Option<(u32, u32)> {
        let e = edges.get(u.edge as usize)?;
        Some(if u.reversed { (e.v[1], e.v[0]) } else { (e.v[0], e.v[1]) })
    };
    // In order round the loop (wires needn't list their edges so): each use's end the next one's start. At a
    // vertex several uses start from (a seam's: the rim on and the seam back), not back along the edge just
    // walked, then the next one in the given order; a turn that can't go round every use is taken back (a rim cut in
    // two at the seam's vertex: its other piece first leads back to a dead end, a Replace face's displaced tube).
    let mut from: Vec<(u32, usize)> = uses.iter().enumerate().map(|(k, u)| Some((ends(u)?.0, k))).collect::<Option<_>>()?;
    from.sort_unstable();
    let n = uses.len();
    let mut used = vec![false; n];
    used[0] = true;
    let mut order = vec![0usize];
    // The other choices left at each step after the first (the last one tried next).
    let mut alts: Vec<Vec<usize>> = Vec::new();
    let mut budget = 4 * n * n + 64;
    loop {
        budget = budget.checked_sub(1)?;
        let i = *order.last()?;
        let end = ends(&uses[i])?.1;
        if order.len() == n {
            if end == ends(&uses[order[0]])?.0 {
                break;
            }
        } else {
            let at = from.partition_point(|&(v, _)| v < end);
            let mut next: Vec<usize> = from[at..].iter().take_while(|&&(v, _)| v == end).map(|&(_, k)| k).filter(|&k| !used[k]).collect();
            next.sort_by_key(|&k| std::cmp::Reverse((uses[k].edge == uses[i].edge, (k + n - i) % n)));
            if let Some(k) = next.pop() {
                alts.push(next);
                used[k] = true;
                order.push(k);
                continue;
            }
        }
        // Back to the last step with another choice.
        loop {
            let mut a = alts.pop()?;
            let k = order.pop()?;
            used[k] = false;
            if let Some(k) = a.pop() {
                alts.push(a);
                used[k] = true;
                order.push(k);
                break;
            }
        }
    }
    if ends(&uses[*order.last()?])?.1 != ends(&uses[order[0]])?.0 {
        return None;
    }
    let mut pts: Vec<DVec3> = Vec::new();
    // Per use (in `uses`' order): its first node's place round the loop, its node count, direction.
    let mut spans: Vec<(usize, usize, bool)> = vec![(0, 0, false); uses.len()];
    for &k in &order {
        let u = &uses[k];
        let n = nodes.get(u.edge as usize)?.as_ref()?;
        let count = n.points.len();
        if count < 2 {
            return None;
        }
        spans[k] = (pts.len(), count, u.reversed);
        // Along the use; its last node is the next use's first.
        if u.reversed {
            pts.extend(n.points.iter().rev().take(count - 1));
        } else {
            pts.extend(n.points.iter().take(count - 1));
        }
    }
    let total = pts.len();
    let per_use = spans
        .into_iter()
        .map(|(first, count, reversed)| {
            // Node j along the use sits at first + j round the loop; listed from v[0] to v[1].
            let along: Vec<usize> = (0..count).map(|j| (first + j) % total).collect();
            if reversed { along.into_iter().rev().collect() } else { along }
        })
        .collect();
    Some((pts, per_use))
}

fn mesh_plane(edges: &[MeshEdge], face: &MeshFace, origin: DVec3, normal: DVec3, xdir: DVec3, nodes: &[Option<EdgeNodes>], outline: &mut Outline) -> Option<FaceMesh> {
    let ydir = normal.cross(xdir);
    let mut points: Vec<DVec3> = Vec::new();
    let mut rings: Vec<Vec<usize>> = Vec::with_capacity(face.loops.len());
    let mut edge_nodes = Vec::with_capacity(face.loops.len());
    for l in &face.loops {
        let (pts, per_use) = loop_nodes(edges, l, nodes)?;
        let base = points.len();
        rings.push((base..base + pts.len()).collect());
        edge_nodes.push(per_use.into_iter().map(|idx| idx.into_iter().map(|i| (base + i) as u32).collect()).collect());
        points.extend(pts);
    }
    let uv: Vec<cdt::Pt> = points
        .iter()
        .map(|p| {
            let d = *p - origin;
            let q = DVec2::new(d.dot(xdir), d.dot(ydir));
            cdt::Pt { x: q.x, y: q.y }
        })
        .collect();
    let lobes = || outline.last.then(|| cdt::triangulate_lobes(&uv, &rings, &[], &|a, b| points[a] == points[b])).flatten();
    let Some(triangles) = cdt::triangulate(&uv, &rings).or_else(lobes) else {
        outline.tangled = true;
        outline.crossed.extend(crossed_steps(&uv, face, &edge_nodes));
        return None;
    };
    Some(FaceMesh { normals: vec![normal; points.len()], points, triangles, edge_nodes })
}

/// How many times longer than wide the chart of a face may be that couldn't be triangulated on its own one.
const FLATTEST_CHART: f64 = 16.0;

/// How often a grid's too bent sides are cut in halves, and how far (metres) one is off the surface to be cut.
const BENT_ROUNDS: usize = 3;
const BENT_SAG: f64 = 1e-6;

/// The part of the quality's angle a triangle may lean off its corners' normals: a long low one under a bend stands up
/// from the face however little its corners turn.
const LEAN: f64 = 0.75;

/// How a triangle lies on the face: the cosine of its angle to its corners' normals (a triangle without area lies flat).
fn lies(d1: &[[DVec3; 3]], normals: &[DVec3], t: &[u32; 3]) -> f64 {
    let [a, b, c] = t.map(|k| d1[k as usize][0]);
    let (flat, face) = ((b - a).cross(c - a), t.iter().map(|&k| normals[k as usize]).sum::<DVec3>());
    let long = flat.length() * face.length();
    if long > 0.0 { flat.dot(face) / long } else { 1.0 }
}

fn leans(d1: &[[DVec3; 3]], normals: &[DVec3], t: &[u32; 3], angular: f64) -> bool {
    lies(d1, normals, t) < (LEAN * angular).cos()
}

/// A triangle's longest side, as it goes round.
fn longest(d1: &[[DVec3; 3]], &[a, b, c]: &[u32; 3]) -> (u32, u32) {
    let long = |&(a, b): &(u32, u32)| d1[a as usize][0].distance_squared(d1[b as usize][0]);
    let first = if long(&(b, c)) > long(&(a, b)) { (b, c) } else { (a, b) };
    if long(&(c, a)) > long(&first) { (c, a) } else { first }
}

/// How often a face's nodes too near its outline go, and its triangles are cut again.
const NEAR_ROUNDS: usize = 3;

/// How often the triangles of a face that still lean are cut.
const LEAN_ROUNDS: usize = 8;

/// The longest sides of the triangles `low`, those that lean, inside the face and off the surface.
fn low_sides(s: &impl GridSurface, nodes: &[DVec2], d1: &[[DVec3; 3]], triangles: &[[u32; 3]], on: &mut Option<Directed>, low: &[usize]) -> Vec<(u32, u32)> {
    let mut sides: Vec<(u32, u32)> = low.iter().map(|&i| longest(d1, &triangles[i])).collect();
    if sides.is_empty() {
        return sides;
    }
    let on = on.get_or_insert_with(|| Directed::of(triangles, nodes.len()));
    sides.retain(|&(a, b)| on.triangle(b, a).is_some() && sags(s, nodes, d1, (a, b)));
    sides.iter_mut().for_each(|side| *side = (side.0.min(side.1), side.0.max(side.1)));
    sides
}

/// Whether the surface runs off the straight side between two nodes.
fn sags(s: &impl GridSurface, nodes: &[DVec2], d1: &[[DVec3; 3]], (a, b): (u32, u32)) -> bool {
    let (p, q) = (d1[a as usize][0], d1[b as usize][0]);
    let mid = 0.5 * (nodes[a as usize] + nodes[b as usize]);
    let along = (q - p).normalize_or_zero();
    along != DVec3::ZERO && (s.at(mid.x, mid.y) - 0.5 * (p + q)).reject_from_normalized(along).length() > BENT_SAG
}

/// A side that runs along its face this part of the height of a triangle on it away from the surface's own line between
/// its ends turns the triangles of a narrow face over each other, if that is more than this part of the face's area.
const OVER: f64 = 0.5;
const OVER_AREA: f64 = 0.002;

/// The sides inside a triangulated face that span more of the surface's bend than the quality's angle (a
/// narrow face, too narrow for the cells' corners, spanned from edge to edge) or run further from it than its distance, or
/// that cut across a narrow face's own turn. Only those of the triangles `look`, and for their turn only those longer than
/// `short`; `area`: the triangles'.
fn too_bent(s: &impl GridSurface, (nodes, d1, normals): (&[DVec2], &[[DVec3; 3]], &[DVec3]), triangles: &[[u32; 3]], on: &mut Option<Directed>, look: &[usize], (defl, short, area): (Deflection, f64, f64)) -> Vec<(u32, u32)> {
    let most = (1.25 * defl.angular).min(std::f64::consts::PI).cos();
    let at = |k: u32| d1[k as usize][0];
    let doubled = |t: &[u32; 3]| (at(t[1]) - at(t[0])).cross(at(t[2]) - at(t[0])).length();
    let least = OVER_AREA * area;
    // How far the surface's line between two nodes runs from the side, by its ends' derivatives, and that along the face.
    let bow = |a: u32, b: u32| {
        let by = nodes[b as usize] - nodes[a as usize];
        let way = |k: u32| d1[k as usize][1] * by.x + d1[k as usize][2] * by.y;
        (way(a) - way(b)) / 8.0
    };
    let aside = |bow: DVec3, a: u32, along: DVec3| {
        let off = bow.reject_from_normalized(along);
        (off - off.dot(normals[a as usize]) * normals[a as usize]).length()
    };
    let of = |t: &[u32; 3]| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])];
    let of_run = |run: std::ops::Range<usize>| {
        let mut sides: Vec<(u32, u32)> = Vec::new();
        for t in look[run].iter().map(|&i| &triangles[i]) {
            for (a, b) in of(t) {
                let bent = normals[a as usize].dot(normals[b as usize]) < most && at(a).distance(at(b)) > short;
                // (An arc's sag, by how far its ends' normals lean apart along it.)
                let sagged = (normals[b as usize] - normals[a as usize]).dot(at(b) - at(a)).abs() > 1.5 * 8.0 * defl.linear;
                let over = || {
                    let (bow, long) = (bow(a, b), at(a).distance(at(b)));
                    if long <= 0.0 || bow.length() * long * 2.0 / 3.0 <= least {
                        return false;
                    }
                    let off = aside(bow, a, (at(b) - at(a)) / long);
                    off * long > OVER * doubled(t) && off * long * 2.0 / 3.0 > least
                };
                if bent || sagged || over() {
                    sides.push((a.min(b), a.max(b)));
                }
            }
        }
        sides
    };
    let mut sides = by_runs(look.len(), of_run).concat();
    if sides.is_empty() {
        return Vec::new();
    }
    sides.sort_unstable();
    sides.dedup();
    // (A side of the outline has one triangle on it.)
    let on = on.get_or_insert_with(|| Directed::of(triangles, nodes.len()));
    sides.retain(|&(a, b)| on.triangle(a, b).is_some() && on.triangle(b, a).is_some() && sags(s, nodes, d1, (a, b)));
    sides
}

/// How much of a face its bend may cost, of what a round loses at the quality's angle, and the part of that angle a side
/// of one that loses more may span.
const BEND_OFF: f64 = 1.6;
const SMALL_TURN: f64 = 0.6;

/// Whether a face's triangles lose more of its area to its bend than [`BEND_OFF`] says (a wide fillet spanned from edge
/// to edge), from how far their corners' normals (`d1`) are apart; and how large they are.
fn too_flat(d1: &[[DVec3; 3]], normals: &[DVec3], triangles: &[[u32; 3]], angular: f64) -> (bool, f64) {
    let half = (0.5 * angular).min(std::f64::consts::FRAC_PI_2);
    let of = |t: &[u32; 3]| {
        let [a, b, c] = t.map(|k| &d1[k as usize]);
        let plane = (b[0] - a[0]).cross(c[0] - a[0]);
        let area = plane.length();
        let normals = t.map(|k| normals[k as usize]);
        let mean = (normals[0] + normals[1] + normals[2]).normalize_or_zero();
        // (A bend's slopes from the triangle's plane, squared, over it: its corners' about their mean, and the mean's own,
        // which on a cylinder is half as much; more is a triangle that stands up from its face.)
        let apart: f64 = normals.iter().map(|n| n.reject_from_normalized(mean).length_squared()).sum();
        let own = if area > 0.0 { 12.0 * (plane / area).reject_from_normalized(mean).length_squared() } else { 0.0 };
        (area, area * (apart + own.min(0.5 * apart)) / 24.0)
    };
    let sum = |all: (f64, f64), one: (f64, f64)| (all.0 + one.0, all.1 + one.1);
    let (flat, lost) = by_runs(triangles.len(), |run| triangles[run].iter().map(of).fold((0.0, 0.0), sum)).into_iter().fold((0.0, 0.0), sum);
    (lost > BEND_OFF * flat * (1.0 - half.sin() / half), 0.5 * flat)
}

/// Triangles' sides as they run round them, by the node each starts at: a node's first (three to a triangle, `NONE` past the
/// last), and for each the next from its node and the node it ends at.
struct Directed {
    first: Vec<u32>,
    next: Vec<u32>,
    to: Vec<u32>,
}

const NONE: u32 = u32::MAX;

impl Directed {
    fn of(triangles: &[[u32; 3]], nodes: usize) -> Directed {
        let mut d = Directed { first: vec![NONE; nodes], next: vec![NONE; 3 * triangles.len()], to: vec![NONE; 3 * triangles.len()] };
        for (i, t) in triangles.iter().enumerate() {
            d.add(i, *t);
        }
        d
    }

    /// The triangle with the side from `a` to `b`.
    fn triangle(&self, a: u32, b: u32) -> Option<usize> {
        let mut side = self.first[a as usize];
        while side != NONE {
            if self.to[side as usize] == b {
                return Some(side as usize / 3);
            }
            side = self.next[side as usize];
        }
        None
    }

    fn add(&mut self, i: usize, t: [u32; 3]) {
        for k in 0..3 {
            let (side, from) = (3 * i + k, t[k] as usize);
            self.to[side] = t[(k + 1) % 3];
            self.next[side] = std::mem::replace(&mut self.first[from], side as u32);
        }
    }

    /// The two triangles on the side between `a` and `b`, and their other corners.
    fn across(&self, triangles: &[[u32; 3]], a: u32, b: u32) -> Option<(usize, usize, u32, u32)> {
        let (i, j) = (self.triangle(a, b)?, self.triangle(b, a)?);
        let third = |t: [u32; 3]| t.into_iter().find(|&k| k != a && k != b);
        let (c, d) = (third(triangles[i])?, third(triangles[j])?);
        (c != d).then_some((i, j, c, d))
    }

    /// Triangles `i` and `j` laid on the side `c`-`d` instead of `a`-`b`: whether they can be without one turning over.
    fn swap(&mut self, nodes: &[DVec2], triangles: &mut [[u32; 3]], (a, b): (u32, u32), (i, j): (usize, usize), (c, d): (u32, u32)) -> bool {
        if self.triangle(c, d).is_some() || self.triangle(d, c).is_some() {
            return false;
        }
        let turn = |a: u32, b: u32, c: u32| (nodes[b as usize] - nodes[a as usize]).perp_dot(nodes[c as usize] - nodes[a as usize]);
        let (way, one, two) = (turn(a, b, c), turn(a, d, c), turn(d, b, c));
        if one * way <= 0.0 || two * way <= 0.0 || one.abs().min(two.abs()) < 1e-6 * way.abs() {
            return false;
        }
        self.drop(i, triangles[i]);
        self.drop(j, triangles[j]);
        (triangles[i], triangles[j]) = ([a, d, c], [d, b, c]);
        self.add(i, triangles[i]);
        self.add(j, triangles[j]);
        true
    }

    /// Takes triangle `i` (`t`, as it was added) out.
    fn drop(&mut self, i: usize, t: [u32; 3]) {
        for (k, from) in t.into_iter().enumerate() {
            let side = (3 * i + k) as u32;
            let after = self.next[side as usize];
            let mut at = self.first[from as usize];
            if at == side {
                self.first[from as usize] = after;
                continue;
            }
            while at != NONE {
                let next = self.next[at as usize];
                if next == side {
                    self.next[at as usize] = after;
                    break;
                }
                at = next;
            }
        }
    }
}

/// Triangles' sides, each once with its lower node first, in order; each triangle's; on how many triangles each is.
struct Sides {
    all: Vec<(u32, u32)>,
    of: Vec<[u32; 3]>,
    on: Vec<u32>,
}

impl Sides {
    fn of(triangles: &[[u32; 3]], nodes: usize) -> Sides {
        // The triangles' sides in runs by their lower node, each run (a few) by its other.
        let ends = |t: &[u32; 3], k: usize| (t[k].min(t[(k + 1) % 3]), t[k].max(t[(k + 1) % 3]));
        let mut start = vec![0u32; nodes + 1];
        for t in triangles {
            for k in 0..3 {
                start[ends(t, k).0 as usize + 1] += 1;
            }
        }
        for n in 0..nodes {
            start[n + 1] += start[n];
        }
        let mut run = vec![(0u32, 0u32); 3 * triangles.len()];
        let mut free = start.clone();
        for (i, t) in triangles.iter().enumerate() {
            for k in 0..3 {
                let (a, b) = ends(t, k);
                run[free[a as usize] as usize] = (b, (3 * i + k) as u32);
                free[a as usize] += 1;
            }
        }
        let mut sides = Sides { all: Vec::with_capacity(run.len() / 2 + 1), of: vec![[0; 3]; triangles.len()], on: Vec::with_capacity(run.len() / 2 + 1) };
        for a in 0..nodes {
            let run = &mut run[start[a] as usize..start[a + 1] as usize];
            run.sort_unstable();
            for &(b, slot) in &*run {
                if sides.all.last() != Some(&(a as u32, b)) {
                    sides.all.push((a as u32, b));
                    sides.on.push(0);
                }
                let id = sides.all.len() - 1;
                sides.on[id] += 1;
                sides.of[slot as usize / 3][slot as usize % 3] = id as u32;
            }
        }
        sides
    }
}

/// Two triangles' common side swapped for the one between their other corners where the angles opposite it, as they are on
/// the surface, are more than half a turn: the triangulation's plane is stretched or sheared against the surface, and long
/// triangles across a bend stand up from it however fine they are (Schwarz's lantern). `at`: where a node is; only the
/// sides of the triangles with a node `from` or later, and what their swaps reach. The triangles laid otherwise.
fn swap_sides(nodes: &[DVec2], at: impl Fn(u32) -> DVec3, from: u32, triangles: &mut [[u32; 3]]) -> Vec<usize> {
    // (One of the two angles is blunt then.)
    let blunt = |&[a, b, c]: &[u32; 3]| {
        let [p, q, r] = [a, b, c].map(&at);
        let (ab, bc, ca) = (q - p, r - q, p - r);
        [(ab.dot(ca) > 0.0).then_some((b, c)), (bc.dot(ab) > 0.0).then_some((c, a)), (ca.dot(bc) > 0.0).then_some((a, b))].into_iter().flatten()
    };
    let mut todo: Vec<(u32, u32)> = triangles.iter().filter(|t| t.iter().any(|&k| k >= from)).flat_map(blunt).collect();
    let mut laid = Vec::new();
    if todo.is_empty() {
        return laid;
    }
    let mut on = Directed::of(triangles, nodes.len());
    // Whether the angles over a side, at `c` and `d`, are at most half a turn together: at once where both are sharp, as most
    // are, or by their cotangents' sum.
    let narrow = |a: u32, b: u32, c: u32, d: u32| {
        let [(p, q), (r, s)] = [c, d].map(|k| (at(a) - at(k), at(b) - at(k)));
        let (one, two) = (p.dot(q), r.dot(s));
        (one > 0.0 && two > 0.0) || one / p.cross(q).length() + two / r.cross(s).length() >= -1e-6
    };
    // (On chords, not along the surface, two swaps can undo each other: a few each.)
    let mut left = 12 * triangles.len();
    while let Some((a, b)) = todo.pop() {
        let Some((i, j, c, d)) = on.across(triangles, a, b) else { continue };
        if left == 0 || narrow(a, b, c, d) || !on.swap(nodes, triangles, (a, b), (i, j), (c, d)) {
            continue;
        }
        left -= 1;
        laid.extend([i, j]);
        todo.extend([(a, d), (d, b), (b, c), (c, a)].map(|(p, q)| (p.min(q), p.max(q))));
    }
    laid
}

/// Two triangles' common side that turns more than the quality's angle (`most`, its cosine) swapped for the one between
/// their other corners, where that turns less: shorter through the air, a side across a thin fillet's bend cuts into it.
/// Only the sides of the triangles `look`, and what their swaps reach: those are added to it.
fn lay_along(nodes: &[DVec2], normals: &[DVec3], most: f64, triangles: &mut [[u32; 3]], on: &mut Option<Directed>, look: &mut Vec<usize>) {
    let along = |a: u32, b: u32| normals[a as usize].dot(normals[b as usize]);
    let of = |&[a, b, c]: &[u32; 3]| [(a, b), (b, c), (c, a)];
    let every = look.len() == triangles.len();
    let mut todo: Vec<(u32, u32)> = look.iter().flat_map(|&i| of(&triangles[i])).filter(|&(a, b)| (a < b || !every) && along(a, b) < most).collect();
    if todo.is_empty() {
        return;
    }
    let on = on.get_or_insert_with(|| Directed::of(triangles, nodes.len()));
    while let Some((a, b)) = todo.pop() {
        let Some((i, j, c, d)) = on.across(triangles, a, b) else { continue };
        if along(c, d) <= along(a, b) + 1e-6 || !on.swap(nodes, triangles, (a, b), (i, j), (c, d)) {
            continue;
        }
        look.extend([i, j]);
        todo.extend([(a, d), (d, b), (b, c), (c, a), (c, d)].into_iter().filter(|&(p, q)| along(p, q) < most));
    }
}

/// A leaning triangle's longest side swapped for the one between the other corners of its two triangles, where that
/// turns no more than the quality's angle (`most`, its cosine) and neither leans as much as the worse one did. Of the
/// triangles `low`, those that leaned before, and `look`, those laid otherwise since (the swapped are added): the ones
/// that still lean, in order.
fn lay_low((nodes, d1, normals): (&[DVec2], &[[DVec3; 3]], &[DVec3]), (angular, most): (f64, f64), triangles: &mut [[u32; 3]], on: &mut Option<Directed>, look: &mut Vec<usize>, mut low: Vec<usize>) -> Vec<usize> {
    low.extend(look.iter());
    low.sort_unstable();
    low.dedup();
    low = by_runs(low.len(), |run| low[run].iter().copied().filter(|&i| leans(d1, normals, &triangles[i], angular)).collect::<Vec<_>>()).concat();
    if low.is_empty() {
        return low;
    }
    let mut todo = low.clone();
    let on = on.get_or_insert_with(|| Directed::of(triangles, nodes.len()));
    let lie = |t: &[u32; 3]| lies(d1, normals, t);
    while let Some(i) = todo.pop() {
        let (a, b) = longest(d1, &triangles[i]);
        let Some((i, j, c, d)) = on.across(triangles, a, b) else { continue };
        let worse = lie(&triangles[i]).min(lie(&triangles[j]));
        let turns = normals[c as usize].dot(normals[d as usize]) < most;
        if turns || lie(&[a, d, c]).min(lie(&[d, b, c])) < worse + 1e-6 || !on.swap(nodes, triangles, (a, b), (i, j), (c, d)) {
            continue;
        }
        look.extend([i, j]);
        let still = [i, j].into_iter().filter(|&k| leans(d1, normals, &triangles[k], angular));
        low.extend(still.clone());
        todo.extend(still);
    }
    low.sort_unstable();
    low.dedup();
    low.retain(|&i| leans(d1, normals, &triangles[i], angular));
    low
}

/// How often a grid's triangles that miss its area are cut.
const OFF_ROUNDS: usize = 5;

/// How many times its first triangles a face is cut to before its outline is asked about again.
const OFF_MANY: usize = 4;

/// The surface is asked for this many places at a time, each lot on a thread of its own.
const PLACES: usize = 512;

/// A missed area that this many rounds leave above this part of it each stays, however fine the face is cut.
const STAYS_ROUNDS: usize = 2;
const OFF_STAYS: f64 = 0.95;

/// Whether an area missed by `was` is still.
fn stays_off(by: f64, was: f64) -> bool {
    by * was > 0.0 && by.abs() >= OFF_STAYS * was.abs()
}

/// What a round has to bring a face's missed area down to for another.
const OFF_FALLS: f64 = 0.7;

/// Whether an area missed by `was` is by about as much: halved sides miss a quarter of it.
fn hardly_falls(by: f64, was: f64) -> bool {
    by * was > 0.0 && by.abs() > OFF_FALLS * was.abs()
}

/// The surface at the middles of sides, by their nodes (the lower first), in order; and how large it is at the middles of
/// the triangles last asked for, by their place.
#[derive(Default)]
struct Middles(Vec<((u32, u32), [DVec3; 3])>, Vec<([u32; 3], f64)>);

impl Middles {
    fn get(&self, side: &(u32, u32)) -> Option<[DVec3; 3]> {
        self.0.binary_search_by_key(side, |m| m.0).ok().map(|k| self.0[k].1)
    }

    /// Those of `sides` (in order): the ones it has, the others made.
    fn take(&mut self, s: &impl GridSurface, nodes: &[DVec2], sides: &[(u32, u32)]) {
        let mut had = std::mem::take(&mut self.0).into_iter().peekable();
        let mut new: Vec<usize> = Vec::new();
        self.0 = Vec::with_capacity(sides.len());
        for (k, side) in sides.iter().enumerate() {
            while had.next_if(|m| m.0 < *side).is_some() {}
            self.0.push(had.next_if(|m| m.0 == *side).unwrap_or_else(|| {
                new.push(k);
                (*side, [DVec3::ZERO; 3])
            }));
        }
        for (k, d) in in_parallel(new.len(), PLACES, |k| middle(s, nodes, sides[new[k]])) {
            self.0[new[k]].1 = d;
        }
    }
}

fn middle(s: &impl GridSurface, nodes: &[DVec2], (a, b): (u32, u32)) -> [DVec3; 3] {
    let q = 0.5 * (nodes[a as usize] + nodes[b as usize]);
    s.d1(q.x, q.y)
}

fn normal_of(d1: &[DVec3; 3]) -> DVec3 {
    d1[1].cross(d1[2]).normalize_or_zero()
}

fn flat(d1: &[[DVec3; 3]], t: &[u32; 3]) -> f64 {
    let [a, b, c] = t.map(|k| d1[k as usize][0]);
    (b - a).cross(c - a).length() / 2.0
}

fn flat_area(d1: &[[DVec3; 3]], triangles: &[[u32; 3]]) -> f64 {
    by_runs(triangles.len(), |run| triangles[run].iter().map(|t| flat(d1, t)).sum::<f64>()).into_iter().sum()
}

/// How large the surface is under a triangle of the parameter plane, a third by each of its corners.
fn wide(nodes: &[DVec2], t: &[u32; 3]) -> f64 {
    let [a, b, c] = t.map(|k| nodes[k as usize]);
    (b - a).perp_dot(c - a).abs() / 6.0
}

fn scale(d1: &[DVec3; 3]) -> f64 {
    d1[1].cross(d1[2]).length()
}

/// A face's area by its nodes' derivatives.
fn area_by_corners(nodes: &[DVec2], d1: &[[DVec3; 3]], triangles: &[[u32; 3]]) -> f64 {
    let scales: Vec<f64> = d1.iter().map(scale).collect();
    let under = |t: &[u32; 3]| wide(nodes, t) * t.iter().map(|&k| scales[k as usize]).sum::<f64>();
    by_runs(triangles.len(), |run| triangles[run].iter().map(under).sum::<f64>()).into_iter().sum()
}

/// How much too large a face's triangles are, and the sides to cut: the longest (inside the face) of those that make it so;
/// `everywhere`: of a face whose triangles stand up, every side that sags as far too. (Rows cut finer stand up against the
/// coarser ones beside them in their turn, so a narrow face's cut row by row stay as wrong.)
struct Off {
    by: f64,
    sides: Vec<(u32, u32)>,
    everywhere: Vec<(u32, u32)>,
}

/// Whether a face's triangles make its area wrong by more than the part `most`: they stand up from it, or pass over a bend
/// their corners don't show. Its area from its nodes' derivatives, and where that comes near `most`, from its sides'
/// middles', its triangles' middles agreeing (else the surface's parameters bunch up more than these show).
fn off_area(s: &impl GridSurface, nodes: &[DVec2], d1: &[[DVec3; 3]], triangles: &[[u32; 3]], (most, least): (f64, f64), middles: &mut Middles) -> Option<Off> {
    let area = flat_area(d1, triangles);
    let rough = area_by_corners(nodes, d1, triangles);
    // (The corners alone miss about half as much of a dome as its triangles do.)
    if (area - rough).abs() <= 0.5 * most * area {
        return None;
    }
    let sides = Sides::of(triangles, nodes.len());
    middles.take(s, nodes, &sides.all);
    let Middles(mids, inners) = middles;
    let mid = |side: u32| &mids[side as usize].1;
    let more: Vec<f64> = triangles.iter().zip(&sides.of).map(|(t, of)| flat(d1, t) - wide(nodes, t) * of.iter().map(|&side| scale(mid(side))).sum::<f64>()).collect();
    let off: f64 = more.iter().sum();
    if off.is_nan() || off.abs() <= most * area {
        return None;
    }
    // (The rule exact for cubics: a 20th from the corners, 2/15 from the sides' middles, 9/20 from the triangle's.)
    let inner = |t: &[u32; 3]| {
        let q = t.iter().map(|&k| nodes[k as usize]).sum::<DVec2>() / 3.0;
        scale(&s.d1(q.x, q.y))
    };
    // (Most triangles are the last call's: a swap leaves them in their places.)
    let new: Vec<usize> = (0..triangles.len()).filter(|&i| inners.get(i).is_none_or(|h| h.0 != triangles[i])).collect();
    inners.resize(triangles.len(), ([0; 3], 0.0));
    for (k, size) in in_parallel(new.len(), PLACES, |k| inner(&triangles[new[k]])) {
        inners[new[k]] = (triangles[new[k]], size);
    }
    let cubic = 0.15 * rough + 0.4 * (area - off) + 1.35 * triangles.iter().zip(&*inners).map(|(t, h)| wide(nodes, t) * h.1).sum::<f64>();
    // (Far apart, but both that far off the same way: a few triangles over a whole dome.)
    let other = area - cubic;
    if (off - other).abs() > 0.25 * off.abs() && (other * off <= 0.0 || other.abs() <= 1.5 * most * area) {
        return None;
    }
    let worst = more.iter().map(|m| m * off.signum()).fold(0.0, f64::max);
    let share = (0.5 * most * area / more.len() as f64).min(0.25 * worst);
    let long = |side: u32| {
        let (a, b) = sides.all[side as usize];
        d1[a as usize][0].distance_squared(d1[b as usize][0])
    };
    // (Of a curl smaller than a cell gets, no more.)
    let inside = |side: &u32| sides.on[*side as usize] == 2 && long(*side) >= least * least;
    let mut cut: Vec<u32> = Vec::new();
    for (of, m) in sides.of.iter().zip(&more) {
        if m * off.signum() >= share {
            cut.extend(of.iter().copied().filter(inside).max_by(|a, b| long(*a).total_cmp(&long(*b))));
        }
    }
    if cut.is_empty() {
        return None;
    }
    let named = |mut of: Vec<u32>| -> Vec<(u32, u32)> {
        of.sort_unstable();
        of.dedup();
        of.into_iter().map(|side| sides.all[side as usize]).collect()
    };
    let mut every = cut.clone();
    if off > 0.0 {
        let sag = |side: &u32| {
            let (a, b) = sides.all[*side as usize];
            mid(*side)[0].distance_squared(0.5 * (d1[a as usize][0] + d1[b as usize][0]))
        };
        let most = cut.iter().map(sag).fold(0.0, f64::max);
        every.extend((0..sides.all.len() as u32).filter(|side| inside(side) && sag(side) >= 0.25 * most));
    }
    Some(Off { by: off, sides: named(cut), everywhere: named(every) })
}

/// Outline nodes that fell together in the parameter plane (past the surface's end, all on its corner) are one node of the
/// triangulation: the triangles between the others and the open side that passes them by. (Where the outline meets itself
/// the node it met stands for them, and nothing is missing.)
fn between_merged(rings: &[Vec<usize>], triangles: &[[u32; 3]]) -> Vec<[u32; 3]> {
    let used: HashSet<u32> = triangles.iter().flatten().copied().collect();
    if rings.iter().flatten().all(|&k| used.contains(&(k as u32))) {
        return Vec::new();
    }
    let sides: HashSet<(u32, u32)> = triangles.iter().flat_map(|t| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])]).collect();
    let mut out = Vec::new();
    for ring in rings {
        let Some(start) = ring.iter().position(|&k| used.contains(&(k as u32))) else { continue };
        let mut passed: Vec<u32> = Vec::new();
        for k in ring[start..].iter().chain(&ring[..=start]).map(|&k| k as u32) {
            passed.push(k);
            if !used.contains(&k) {
                continue;
            }
            if sides.contains(&(passed[0], k)) && !sides.contains(&(k, passed[0])) {
                out.extend(passed.windows(2).take(passed.len().saturating_sub(2)).map(|s| [s[0], s[1], k]));
            }
            passed = vec![k];
        }
    }
    out
}

/// The triangles with `sides` (each its lower node first, in order) cut at their middles, nodes `first` and on.
fn cut_sides(triangles: &[[u32; 3]], sides: &[(u32, u32)], first: u32) -> Vec<[u32; 3]> {
    let middle = |a: u32, b: u32| sides.binary_search(&(a.min(b), a.max(b))).ok().map(|k| first + k as u32);
    let mut out = Vec::with_capacity(triangles.len() + 2 * sides.len());
    for &[a, b, c] in triangles {
        match [middle(a, b), middle(b, c), middle(c, a)] {
            [None, None, None] => out.push([a, b, c]),
            [Some(m), Some(n), Some(o)] => out.extend([[a, m, o], [m, b, n], [o, n, c], [m, n, o]]),
            cuts => {
                // (Turned so that its first side is cut and its last isn't.)
                let k = (0..3).find(|&k| cuts[k].is_some() && cuts[(k + 2) % 3].is_none()).unwrap_or(0);
                let (t, m) = ([a, b, c], cuts[k].unwrap_or(first));
                let [a, b, c] = [t[k], t[(k + 1) % 3], t[(k + 2) % 3]];
                match cuts[(k + 1) % 3] {
                    None => out.extend([[a, m, c], [m, b, c]]),
                    Some(n) => out.extend([[m, b, n], [a, m, n], [a, n, c]]),
                }
            }
        }
    }
    out
}

/// As [`cut_sides`] where only a few are cut: a cut triangle's first part stands in its place, its others past the last.
/// Those triangles.
fn cut_few(triangles: &mut Vec<[u32; 3]>, on: &mut Directed, sides: &[(u32, u32)], first: u32) -> Vec<usize> {
    let mut cut: Vec<usize> = sides.iter().flat_map(|&(a, b)| [on.triangle(a, b), on.triangle(b, a)]).flatten().collect();
    cut.sort_unstable();
    cut.dedup();
    on.first.resize(first as usize + sides.len(), NONE);
    for k in 0..cut.len() {
        let i = cut[k];
        on.drop(i, triangles[i]);
        for (part, t) in cut_sides(&[triangles[i]], sides, first).into_iter().enumerate() {
            let at = if part == 0 { i } else { triangles.len() };
            if part == 0 {
                triangles[i] = t;
            } else {
                triangles.push(t);
                on.next.resize(3 * triangles.len(), NONE);
                on.to.resize(3 * triangles.len(), NONE);
                cut.push(at);
            }
            on.add(at, t);
        }
    }
    cut
}

/// How often the nodes inside a grid that fold it are taken out.
const FOLD_ROUNDS: usize = 8;

/// How often a grid's area is looked at again without them.
const FOLD_AGAIN: usize = 4;

/// The cosine a triangle's normal has at least with its corners'.
const STANDS: f64 = 0.5;

/// The nodes inside a grid (past the boundary's `points`) that turn a triangle over: beyond the outline's chord, nearer to
/// it than the edge's step sags, though inside on the parameter plane. Of each triangle turned, the one that stands
/// furthest over its other side.
fn folded(points: &[DVec3], d1: &[[DVec3; 3]], normals: &[DVec3], triangles: &[[u32; 3]], stands: f64) -> Vec<u32> {
    let at = |k: u32| points.get(k as usize).copied().unwrap_or(d1[k as usize][0]);
    let over = |&[i, j, k]: &[u32; 3]| {
        let (a, b, c) = (at(i), at(j), at(k));
        let (n, up) = ((b - a).cross(c - a), normals[i as usize] + normals[j as usize] + normals[k as usize]);
        let along = n.dot(up);
        along < 0.0 || along * along < stands * stands * n.length_squared() * up.length_squared()
    };
    let furthest = |&[a, b, c]: &[u32; 3]| {
        let inner = [(a, b, c), (b, c, a), (c, a, b)].into_iter().filter(|t| t.0 as usize >= points.len());
        inner.max_by(|x, y| at(x.1).distance_squared(at(x.2)).total_cmp(&at(y.1).distance_squared(at(y.2)))).map(|t| t.0)
    };
    let mut out = by_runs(triangles.len(), |run| triangles[run].iter().filter(|t| over(t)).filter_map(furthest).collect::<Vec<u32>>()).concat();
    out.sort_unstable();
    out.dedup();
    out
}

/// The nodes inside a grid (from `inner` on) so near a step of the outline that the triangle between leans (one of `low`):
/// the step's own sag stands it up, and no cut of the step may help.
fn near_rim(inner: usize, d1: &[[DVec3; 3]], triangles: &[[u32; 3]], on: &mut Option<Directed>, low: &[usize]) -> Vec<u32> {
    let ends = |t: &[u32; 3]| {
        let (a, b) = longest(d1, t);
        t.iter().find(|&&k| k != a && k != b).map(|&c| (a, b, c))
    };
    let is_rim = |&(a, b, c): &(u32, u32, u32)| (a.max(b) as usize) < inner && c as usize >= inner;
    let near: Vec<_> = low.iter().filter_map(|&i| ends(&triangles[i])).filter(is_rim).collect();
    if near.is_empty() {
        return Vec::new();
    }
    let on = on.get_or_insert_with(|| Directed::of(triangles, d1.len()));
    let mut out: Vec<u32> = near.into_iter().filter(|&(a, b, _)| on.triangle(b, a).is_none()).map(|t| t.2).collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// The triangles without the nodes `gone` (inside them, in order): the hole each leaves is triangulated on its own, and
/// the nodes after it move up. With them the first of the new ones, which stand last. `None` where a hole runs over itself.
fn without(triangles: &[[u32; 3]], gone: &[u32], at: &dyn Fn(usize) -> cdt::Pt) -> Option<(Vec<[u32; 3]>, usize)> {
    // Each node's place once they are out, and of those out among `gone`.
    let many = triangles.iter().flatten().chain(gone).max().map_or(0, |&k| k as usize + 1);
    let (mut place, mut out) = (Vec::with_capacity(many), vec![false; many]);
    gone.iter().for_each(|&k| out[k as usize] = true);
    let (mut stays, mut goes) = (0, 0);
    for &out in &out {
        let count = if out { &mut goes } else { &mut stays };
        place.push(*count);
        *count += 1;
    }
    let mut all = triangles.to_vec();
    let mut live = vec![true; all.len()];
    let mut on: Vec<Vec<usize>> = vec![Vec::new(); gone.len()];
    let note = |t: &[u32; 3], i: usize, on: &mut Vec<Vec<usize>>| {
        for &k in t {
            if out[k as usize] {
                on[place[k as usize] as usize].push(i);
            }
        }
    };
    for (i, t) in all.iter().enumerate() {
        note(t, i, &mut on);
    }
    for (g, &node) in gone.iter().enumerate() {
        let star: Vec<usize> = std::mem::take(&mut on[g]).into_iter().filter(|&i| live[i]).collect();
        // Each triangle's side across from the node, end to end.
        let sides: Vec<(u32, u32)> = star.iter().filter_map(|&i| (0..3).find(|&k| all[i][k] == node).map(|k| (all[i][(k + 1) % 3], all[i][(k + 2) % 3]))).collect();
        let mut ring = vec![sides.first()?.0];
        while ring.len() < sides.len() {
            ring.push(sides.iter().find(|s| s.0 == ring[ring.len() - 1])?.1);
        }
        let round: Vec<cdt::Pt> = ring.iter().map(|&k| at(k as usize)).collect();
        let filled = cdt::triangulate(&round, &[(0..ring.len()).collect()]).filter(|t| t.len() + 2 == ring.len())?;
        star.iter().for_each(|&i| live[i] = false);
        for t in filled {
            let t = t.map(|k| ring[k as usize]);
            note(&t, all.len(), &mut on);
            all.push(t);
            live.push(true);
        }
    }
    let new = live[..triangles.len()].iter().filter(|live| **live).count();
    Some((all.into_iter().zip(live).filter(|(_, live)| *live).map(|([a, b, c], _)| [place[a as usize], place[b as usize], place[c as usize]]).collect(), new))
}

/// A B-spline face: its boundary nodes (its edges', shared with its neighbours) put on the surface's parameter
/// plane, nodes inside it at the corners of cells cut as fine as the surface's bending there asks (chord `|S''·N| h²
/// / 8` within the linear deflection, turn within the angular: by the region, not the face's tightest spot), then all
/// triangulated by [`cdt::triangulate_with`] on the plane scaled by the surface's mean first derivatives and stretched
/// so a typical cell is square. Declined: a seam (an edge twice in the face), a boundary node off the surface, a
/// degenerate parameterisation.
/// A face's edges' curves on it (per loop, per use) and the curves they index.
type FaceCurves<'a> = (&'a [Vec<Option<u32>>], &'a [NurbsCurve]);

fn mesh_grid(edges: &[MeshEdge], face: &MeshFace, s: &impl GridSurface, nodes: &[Option<EdgeNodes>], (defl, steps): (Deflection, Deflection), pcurves: Option<FaceCurves>, outline: &mut Outline) -> Option<FaceMesh> {
    let r = mesh_grid_why(edges, face, s, nodes, (defl, steps), pcurves, outline);
    if let Err(why) = &r
        && std::env::var_os("NOSHAPE_MESH_DEBUG").is_some()
    {
        eprintln!("mesh: {} face declined: {why}", s.name());
    }
    r.ok()
}

/// A surface [`mesh_grid`] meshes: its parameters' box, its derivatives, a point's parameters.
trait GridSurface: Sync {
    fn name(&self) -> &'static str;
    /// Closed round u (a seam's two uses at u and a period on, from [`GridSurface::param_of`]'s seed).
    fn closed(&self) -> bool;
    fn range(&self) -> ((f64, f64), (f64, f64));
    /// The parameters along u (v) where the second derivatives may jump (a B-spline's knots).
    fn breaks(&self, along_u: bool) -> &[f64];
    /// [S, Su, Sv, Suu, Suv, Svv] at (u, v).
    fn derivs(&self, u: f64, v: f64) -> [DVec3; 6];
    /// [`GridSurface::derivs`] at each (u, v) of a grid, row by row (`us` along each of `vs`).
    fn derivs_grid(&self, us: &[f64], vs: &[f64]) -> Vec<[DVec3; 6]> {
        vs.iter().flat_map(|&v| us.iter().map(move |&u| self.derivs(u, v))).collect()
    }
    fn at(&self, u: f64, v: f64) -> DVec3;
    /// A node's point and first derivatives: [S, Su, Sv].
    fn d1(&self, u: f64, v: f64) -> [DVec3; 3] {
        let d = self.derivs(u, v);
        [self.at(u, v), d[1], d[2]]
    }
    /// The parameters of a point near the surface (the nearest to `seed`'s where the surface closes) and its
    /// distance from there.
    fn param_of(&self, p: DVec3, seed: Option<DVec2>) -> (DVec2, f64);
    /// Only the iteration from `seed` (a second try from a node's predicted parameters: no searches of the surface
    /// when it ends a hair off it, as an imported edge's nodes are).
    fn param_from(&self, p: DVec3, seed: DVec2) -> (DVec2, f64) {
        self.param_of(p, Some(seed))
    }
    /// Whether the surface runs backwards there: an offset further in than its surface bends.
    fn runs_back(&self, _u: f64, _v: f64) -> bool {
        false
    }
    /// Whether an apex's or pole's degenerate edge runs along its u by its own parameters (a cone's, sphere's or
    /// torus's, as the bridge reads them).
    fn degenerate_edges_run_along_u(&self) -> bool {
        false
    }
    /// The surface as one turned round an axis, if it is.
    fn revolved(&self) -> Option<&Revolved> {
        None
    }
}

/// A B-spline surface for [`mesh_grid`], whether it closes round u read once (18 points; it was read for every
/// boundary node and Newton step: 8.5 M points for hat8's Mac mini).
struct GridNurbs<'a> {
    s: &'a NurbsSurface,
    first: FirstDerivs<'a>,
    closed: bool,
    /// Where the searches for a node's parameters start (an imported edge's nodes, a hair off the surface, each take one).
    samples: Samples,
}

impl<'a> GridNurbs<'a> {
    fn new(s: &'a NurbsSurface, closed: bool) -> GridNurbs<'a> {
        GridNurbs { s, first: FirstDerivs::new(s), closed, samples: Samples::default() }
    }

    /// Closed round u: u past the seam, on the next turn, is the same place on the surface's own.
    fn on_surface(&self, u: f64) -> f64 {
        let ((u0, u1), _) = self.s.range();
        if self.closed && u > u1 + 1e-9 * (u1 - u0) { u0 + (u - u1).min(u1 - u0) } else { u }
    }

    /// The point `by` along the normal from the surface's at (u, v).
    fn moved(&self, by: f64, u: f64, v: f64) -> DVec3 {
        if by == 0.0 {
            return self.s.at(u, v);
        }
        let [_, su, sv] = self.first.at(u, v);
        self.s.at(u, v) + by * su.cross(sv).normalize_or_zero()
    }

    /// [`NurbsSurface::param_of`] for a point `by` along the normal from the surface: the surface's nearest to it has its
    /// parameters, except past a bend tighter than that, whose own nearest sample starts the iteration then.
    fn moved_param(&self, by: f64, p: DVec3, seed: Option<DVec2>) -> (DVec2, f64) {
        let r = match seed {
            Some(_) => self.s.param_of(p, seed),
            None => self.s.param_among(p, &self.samples),
        };
        if by == 0.0 {
            return r;
        }
        let far = |uv: DVec2| (self.moved(by, uv.x, uv.y) - p).length();
        let r = (r.0, far(r.0));
        if seed.is_some() || r.1 <= OFF_SURFACE {
            return r;
        }
        let ((u0, u1), (v0, v1)) = self.s.range();
        let at = |i: usize, j: usize| DVec2::new(u0 + (u1 - u0) * i as f64 / 64.0, v0 + (v1 - v0) * j as f64 / 64.0);
        let near = (0..=64).flat_map(|i| (0..=64).map(move |j| at(i, j))).min_by(|a, b| far(*a).total_cmp(&far(*b)));
        let again = near.map_or(r, |uv| self.s.param_of(p, Some(uv)));
        let again = (again.0, far(again.0));
        if again.1 < r.1 { again } else { r }
    }
}

impl GridSurface for GridNurbs<'_> {
    fn name(&self) -> &'static str {
        "B-spline"
    }
    fn closed(&self) -> bool {
        self.closed
    }
    fn range(&self) -> ((f64, f64), (f64, f64)) {
        self.s.range()
    }
    fn breaks(&self, along_u: bool) -> &[f64] {
        if along_u { &self.s.uknots } else { &self.s.vknots }
    }
    fn derivs(&self, u: f64, v: f64) -> [DVec3; 6] {
        self.s.derivs(self.on_surface(u), v)
    }
    fn derivs_grid(&self, us: &[f64], vs: &[f64]) -> Vec<[DVec3; 6]> {
        if us.iter().all(|&u| self.on_surface(u) == u) {
            return self.s.derivs_rows(us, vs);
        }
        let us: Vec<f64> = us.iter().map(|&u| self.on_surface(u)).collect();
        self.s.derivs_rows(&us, vs)
    }
    fn at(&self, u: f64, v: f64) -> DVec3 {
        self.s.at(self.on_surface(u), v)
    }
    fn d1(&self, u: f64, v: f64) -> [DVec3; 3] {
        self.first.at(self.on_surface(u), v)
    }
    fn param_from(&self, p: DVec3, seed: DVec2) -> (DVec2, f64) {
        self.s.param_of(p, Some(seed))
    }
    fn param_of(&self, p: DVec3, seed: Option<DVec2>) -> (DVec2, f64) {
        self.param_moved(0.0, p, seed)
    }
}

impl GridNurbs<'_> {
    /// [`GridSurface::param_of`] for the surface moved `by` along its normal.
    /// Closed round u: a node the iteration from `seed` can't reach across the seam (it stops short, as far off as
    /// the step from the seed's point) is found afresh, and one on the seam is at u0 or u1, the one nearer `seed`.
    /// (Not every node a little off the surface: an intersection curve's are, and each searched afresh took 12-54 ms
    /// on a displacement map's tube.)
    fn param_moved(&self, by: f64, p: DVec3, seed: Option<DVec2>) -> (DVec2, f64) {
        let seed = seed.map(|q| DVec2::new(self.on_surface(q.x), q.y));
        let mut r = self.moved_param(by, p, seed);
        let Some(s) = seed else { return r };
        // (Open too: on a bumpy surface the iteration from the last node can settle in a dip beside it, a displaced
        // top's rim.)
        let step = (p - self.moved(by, s.x, s.y)).length();
        let off = (1e-9 * (1.0 + p.abs().max_element())).max((0.25 * step).min(OFF_SURFACE));
        if r.1 > off {
            // Near the seed first (a dip beside it: a few spans' samples, not the whole surface's, 14 ms a node on a
            // million-pole displacement map), then the whole surface if that's off too.
            let mut near = self.s.param_near(p, s, 2.0);
            if by != 0.0 {
                near.1 = (self.moved(by, near.0.x, near.0.y) - p).length();
            }
            if near.1 < r.1 {
                r = near;
            }
            if r.1 > off {
                let fresh = self.moved_param(by, p, None);
                if fresh.1 < r.1 {
                    r = fresh;
                }
            }
        }
        if !self.closed {
            return r;
        }
        let ((u0, u1), _) = self.s.range();
        let eps = 1e-9 * (u1 - u0);
        // Stopped on the seam but not on the surface there: the clamped iteration from a node on the seam can't
        // step inside (a swept hose's rim, its first nodes from the seam's corner all at u1): from just inside
        // either side.
        if r.1 > 1e-9 * (1.0 + p.abs().max_element()) && ((r.0.x - u0).abs() <= eps || (r.0.x - u1).abs() <= eps) {
            let h = 1e-3 * (u1 - u0);
            for inside in [u1 - h, u0 + h] {
                let t = self.moved_param(by, p, Some(DVec2::new(inside, r.0.y)));
                if t.1 < r.1 {
                    r = t;
                }
            }
        }
        let nearer_u1 = (s.x - u1).abs() < (s.x - u0).abs();
        if (r.0.x - u0).abs() <= eps && nearer_u1 {
            r.0.x = u1;
        } else if (r.0.x - u1).abs() <= eps && !nearer_u1 {
            r.0.x = u0;
        }
        r
    }
}

/// A B-spline surface moved `by` along its unit normal.
struct GridOffset<'a> {
    base: GridNurbs<'a>,
    by: f64,
}

/// The derivatives of a surface moved `by` along its unit normal, from its own: exact, but for what the second ones have
/// along the surface (that takes the third derivatives; how it bends is across it).
fn moved_derivs([s, su, sv, suu, suv, svv]: [DVec3; 6], by: f64) -> [DVec3; 6] {
    let across = su.cross(sv);
    let long = across.length();
    if long < 1e-300 {
        return [s, su, sv, suu, suv, svv];
    }
    let n = across / long;
    let along = |d: DVec3| (d - n * n.dot(d)) / long;
    let (nu, nv) = (along(suu.cross(sv) + su.cross(suv)), along(suv.cross(sv) + su.cross(svv)));
    [s + by * n, su + by * nu, sv + by * nv, suu - by * nu.length_squared() * n, suv - by * nu.dot(nv) * n, svv - by * nv.length_squared() * n]
}

impl GridSurface for GridOffset<'_> {
    fn name(&self) -> &'static str {
        "offset"
    }
    fn closed(&self) -> bool {
        self.base.closed
    }
    fn range(&self) -> ((f64, f64), (f64, f64)) {
        self.base.range()
    }
    fn breaks(&self, along_u: bool) -> &[f64] {
        self.base.breaks(along_u)
    }
    fn derivs(&self, u: f64, v: f64) -> [DVec3; 6] {
        moved_derivs(self.base.derivs(u, v), self.by)
    }
    fn derivs_grid(&self, us: &[f64], vs: &[f64]) -> Vec<[DVec3; 6]> {
        let mut d = self.base.derivs_grid(us, vs);
        for d in &mut d {
            *d = moved_derivs(*d, self.by);
        }
        d
    }
    fn at(&self, u: f64, v: f64) -> DVec3 {
        self.base.moved(self.by, self.base.on_surface(u), v)
    }
    fn runs_back(&self, u: f64, v: f64) -> bool {
        let own = self.base.derivs(u, v);
        let moved = moved_derivs(own, self.by);
        moved[1].cross(moved[2]).dot(own[1].cross(own[2])) < 0.0
    }
    fn param_from(&self, p: DVec3, seed: DVec2) -> (DVec2, f64) {
        self.base.moved_param(self.by, p, Some(seed))
    }
    fn param_of(&self, p: DVec3, seed: Option<DVec2>) -> (DVec2, f64) {
        self.base.param_moved(self.by, p, seed)
    }
}

impl GridSurface for Revolved {
    fn revolved(&self) -> Option<&Revolved> {
        Some(self)
    }
    fn degenerate_edges_run_along_u(&self) -> bool {
        true
    }
    fn name(&self) -> &'static str {
        "revolved"
    }
    fn closed(&self) -> bool {
        true
    }
    fn range(&self) -> ((f64, f64), (f64, f64)) {
        let v = if self.torus() && self.radius == 0.0 { (-FRAC_PI_2, FRAC_PI_2) } else { (f64::NEG_INFINITY, f64::INFINITY) };
        ((f64::NEG_INFINITY, f64::INFINITY), v)
    }
    fn breaks(&self, _: bool) -> &[f64] {
        &[]
    }
    fn derivs(&self, u: f64, v: f64) -> [DVec3; 6] {
        let (su, cu) = u.sin_cos();
        let radial = cu * self.xdir + su * self.ydir;
        let tangent = -su * self.xdir + cu * self.ydir;
        if self.torus() {
            let (sv, cv) = v.sin_cos();
            let ring = self.radius + self.minor * cv;
            let m = self.minor;
            [
                self.origin + ring * radial + m * sv * self.axis,
                ring * tangent,
                m * (-sv * radial + cv * self.axis),
                -ring * radial,
                -m * sv * tangent,
                -m * (cv * radial + sv * self.axis),
            ]
        } else {
            let (s, c) = self.angle;
            let ring = self.radius + v * s;
            [self.origin + ring * radial + v * c * self.axis, ring * tangent, s * radial + c * self.axis, -ring * radial, s * tangent, DVec3::ZERO]
        }
    }
    fn at(&self, u: f64, v: f64) -> DVec3 {
        self.at(u.sin_cos(), v, self.v_trig(v)).0
    }
    fn param_of(&self, p: DVec3, seed: Option<DVec2>) -> (DVec2, f64) {
        let wrap = |d: f64| d - (d / TAU).round() * TAU;
        let mut q = self.uv(p);
        if let Some(s) = seed {
            q.x = s.x + wrap(q.x - s.x);
            if self.torus() && self.radius > 0.0 {
                q.y = s.y + wrap(q.y - s.y);
            }
        }
        (q, (GridSurface::at(self, q.x, q.y) - p).length())
    }
}

/// [`mesh_grid`], or why it declines.
/// The boundary nodes' parameters from their edges' curves on the face, each use's at its nodes' edge parameters: exact
/// and without a search (a million-pole displacement map's 100 000 rim nodes took seconds to project, some into a dip
/// of its bumps), and whether the ones checked are on it (near enough to search from else: an imported face's curves).
/// None unless every use has one and every node lands in the surface's range.
fn uv_from_curves(face: &MeshFace, edge_nodes: &[Vec<Vec<u32>>], nodes: &[Option<EdgeNodes>], (pc, curves): FaceCurves, s: &impl GridSurface, points: &[DVec3]) -> Option<(Vec<DVec2>, bool)> {
    let mut uv = vec![DVec2::NAN; points.len()];
    for (l, uses) in face.loops.iter().enumerate() {
        for (k, u) in uses.iter().enumerate() {
            let c = curves.get((*pc.get(l)?.get(k)?)? as usize)?;
            let n = nodes.get(u.edge as usize)?.as_ref()?;
            let ids = edge_nodes.get(l)?.get(k)?;
            if ids.len() != n.params.len() || ids.is_empty() {
                return None;
            }
            // Each use's own nodes (its last along it is the next use's first).
            let last = ids.len() - 1;
            for (j, (&id, &t)) in ids.iter().zip(&n.params).enumerate() {
                if if u.reversed { j > 0 } else { j < last } {
                    let q = c.at(t);
                    *uv.get_mut(id as usize)? = DVec2::new(q.x, q.y);
                }
            }
        }
    }
    let ((u0, u1), (v0, v1)) = s.range();
    let (eu, ev) = (1e-9 * (u1 - u0).abs().max(1.0), 1e-9 * (v1 - v0).abs().max(1.0));
    if uv.iter().any(|q| !q.is_finite() || q.x < u0.min(u1) - eu || q.x > u0.max(u1) + eu || q.y < v0.min(v1) - ev || q.y > v0.max(v1) + ev) {
        return None;
    }
    let every = (points.len() / 64).max(1);
    let off = |i: usize| 1e-5 * (1.0 + points[i].abs().max_element());
    let on = |i: usize| (s.at(uv[i].x, uv[i].y) - points[i]).length() <= off(i);
    let all_on = (0..points.len()).step_by(every).all(on);
    // (A vertex two loops touch at, their curves' ends a hair apart: in one place, or their steps cross beside it, the finer
    // the nearer.)
    let mut corners: Vec<usize> = edge_nodes.iter().flatten().flat_map(|n| [n[0] as usize, n[n.len() - 1] as usize]).collect();
    corners.sort_unstable_by_key(|&i| (points[i].to_array().map(f64::to_bits), i));
    corners.dedup();
    let ((u0, u1), (v0, v1)) = s.range();
    let wide = DVec2::new(u1 - u0, v1 - v0);
    for same in corners.chunk_by(|&a, &b| points[a] == points[b]).filter(|c| c.len() > 1) {
        for (k, &i) in same.iter().enumerate().skip(1) {
            let d = s.derivs(uv[i].x, uv[i].y);
            // (Across a pole all lies in one place: there the ends of the seam are a whole turn apart.)
            let beside = |j: usize| {
                let by = uv[j] - uv[i];
                (by.abs() / wide).max_element() < 1e-3 && (d[1] * by.x + d[2] * by.y).length() <= 2.0 * off(i)
            };
            if let Some(&j) = same[..k].iter().find(|&&j| beside(j)) {
                uv[i] = uv[j];
            }
        }
    }
    Some((uv, all_on))
}

/// Nodes in a row on one parameter where the surface is all but a point (a fillet running out to nothing: the ends of its
/// last arc, nanometres apart, both projected to its middle): each at the side of the node beside it.
fn apart_on_a_tip(s: &impl GridSurface, rings: &[Vec<usize>], points: &[DVec3], uv: &mut [DVec2], near: f64) {
    for r in rings {
        let n = r.len();
        for k in 0..n {
            let (a, b) = (r[k], r[(k + 1) % n]);
            if n < 4 || (uv[a] - uv[b]).length() > 1e-9 * (1.0 + uv[a].length()) || points[a] == points[b] {
                continue;
            }
            for (i, beside) in [(a, r[(k + n - 1) % n]), (b, r[(k + 2) % n])] {
                let (q, side) = (uv[i], uv[beside]);
                let there = [DVec2::new(side.x, q.y), DVec2::new(q.x, side.y)];
                if let Some(q) = there.into_iter().filter(|c| *c != q).find(|c| s.at(c.x, c.y).distance(points[i]) <= near) {
                    uv[i] = q;
                }
            }
        }
    }
}

/// The most cells of a grid.
const MAX_CELLS: usize = 400_000;

/// The steps a surface allows over a box of its parameters: `field`, a raster of `nu` × `nv` cells (scaled by `su`, `sv`),
/// and how much longer than wide its typical cell is.
struct Steps {
    lo: DVec2,
    hi: DVec2,
    su: f64,
    sv: f64,
    nu: usize,
    nv: usize,
    stretch: f64,
    field: Vec<(f64, f64)>,
    /// How many times longer than the deflections ask, for a grid within [`MAX_CELLS`].
    longer: f64,
}

impl Steps {
    /// A box that differs from this one by less than half a cell, or a small part of it (a face again, its outline's steps
    /// finer): what lies past this one is as the cells at its side.
    fn serves(&self, lo: DVec2, hi: DVec2) -> bool {
        let part = |n: usize| (0.5 / n as f64).max(1.0 / 32.0);
        let most = (self.hi - self.lo) * DVec2::new(part(self.nu), part(self.nv));
        (lo - self.lo).abs().cmple(most).all() && (hi - self.hi).abs().cmple(most).all()
    }
}

// Steps that ask for more cells than this are read again, over the face alone and on finer rasters, of up to
// `FINER_RASTER` cells.
const MANY_CELLS: f64 = 20_000.0;
const FINER_RASTER: usize = 1 << 17;

fn steps_over(s: &impl GridSurface, lo: DVec2, hi: DVec2, defl: Deflection, rings: &[Vec<DVec2>]) -> Result<Steps, &'static str> {
    let (mut steps, mut need) = steps_on(s, lo, hi, defl, 1, None)?;
    // (A sharp spot's steps hold for the whole raster cells round it: a blade's edge, 8 µm for a millimetre each way. And
    // a narrow face running askew over its surface isn't cut for how that bends beside it.)
    let mut finer = 1;
    // (Not a face bumpy all over, on a raster as fine as that already: a grid has its most cells, the rounds that would cut
    // it instead have no such end.)
    if need > MAX_CELLS as f64 && steps.nu * steps.nv > FINER_RASTER {
        return Ok(steps);
    }
    while need > MANY_CELLS && (finer == 1 || steps.nu * steps.nv * 16 <= FINER_RASTER) {
        let (s2, n2) = steps_on(s, lo, hi, defl, finer, Some(rings))?;
        if finer > 1 && n2 >= need {
            break;
        }
        if n2 < need {
            (steps, need) = (s2, n2);
        }
        finer *= 4;
    }
    Ok(steps)
}

// The raster cells over [`lo`, `hi`] a face with these loops lies in, and those beside them.
fn cells_of(rings: &[Vec<DVec2>], lo: DVec2, hi: DVec2, nu: usize, nv: usize) -> Vec<bool> {
    let at = |q: DVec2| DVec2::new((q.x - lo.x) / (hi.x - lo.x) * nu as f64, (q.y - lo.y) / (hi.y - lo.y) * nv as f64);
    let mut on = vec![false; nu * nv];
    let mut crossings: Vec<Vec<f64>> = vec![Vec::new(); nv];
    for r in rings {
        for (k, &q) in r.iter().enumerate() {
            let (a, b) = (at(q), at(r[(k + 1) % r.len()]));
            let steps = ((b - a).abs().max_element().min(1e6) * 2.0).ceil().max(1.0) as usize;
            for i in 0..=steps {
                let p = a.lerp(b, i as f64 / steps as f64);
                on[(p.y.max(0.0) as usize).min(nv - 1) * nu + (p.x.max(0.0) as usize).min(nu - 1)] = true;
            }
            let (y0, y1) = (a.y.min(b.y), a.y.max(b.y));
            for (j, xs) in crossings.iter_mut().enumerate().skip((y0 - 0.5).ceil().max(0.0) as usize) {
                let y = j as f64 + 0.5;
                if y >= y1 {
                    break;
                }
                xs.push(a.x + (b.x - a.x) * (y - a.y) / (b.y - a.y));
            }
        }
    }
    for (j, xs) in crossings.iter_mut().enumerate() {
        xs.sort_by(f64::total_cmp);
        for c in xs.as_chunks::<2>().0 {
            for i in (c[0] - 0.5).ceil().max(0.0) as usize..nu {
                if i as f64 + 0.5 > c[1] {
                    break;
                }
                on[j * nu + i] = true;
            }
        }
    }
    (0..nu * nv)
        .map(|c| {
            let (i, j) = (c % nu, c / nu);
            (j.saturating_sub(1)..=(j + 1).min(nv - 1)).any(|j| (i.saturating_sub(1)..=(i + 1).min(nu - 1)).any(|i| on[j * nu + i]))
        })
        .collect()
}

// The steps on a raster `finer` times finer than the surface's knots ask, over the whole box or a face with these loops
// alone, and how many cells they make.
fn steps_on(s: &impl GridSurface, lo: DVec2, hi: DVec2, defl: Deflection, finer: usize, rings: Option<&[Vec<DVec2>]>) -> Result<(Steps, f64), &'static str> {
    // Scale: the mean first derivatives over the box.
    let samples = 5;
    let (mut su, mut sv, mut n) = (0.0, 0.0, 0.0);
    for i in 0..samples {
        for j in 0..samples {
            let d = s.derivs(lo.x + (hi.x - lo.x) * i as f64 / (samples - 1) as f64, lo.y + (hi.y - lo.y) * j as f64 / (samples - 1) as f64);
            su += d[1].length();
            sv += d[2].length();
            n += 1.0;
        }
    }
    let (su, sv) = (su / n, sv / n);
    if su.is_nan() || sv.is_nan() || su <= 0.0 || sv <= 0.0 {
        return Err("no derivatives");
    }
    // The steps the surface allows (scaled) along u and v, on a raster over the box (four cells a knot span, up to
    // 512 a way and 262144 in all): each cell's from the bending at its and its neighbours' corners, then graded, each
    // growing at most half the distance from a tighter one. Steps by the region, not the face's tightest spot for all
    // of it (a blade's edge set a tensor grid's step across the whole face: cf-setback-fillet 454k triangles against
    // BRepMesh's 549).
    let (w, h) = ((hi.x - lo.x) * su, (hi.y - lo.y) * sv);
    let cells_along = |along_u: bool| {
        let (a, b) = if along_u { (lo.x, hi.x) } else { (lo.y, hi.y) };
        let knots = s.breaks(along_u).iter().filter(|&&k| k > a && k < b).count();
        (4 * (knots + 1)).clamp(8, 512) * finer
    };
    let (mut nu, mut nv) = (cells_along(true), cells_along(false));
    const MAX_RASTER: usize = 1 << 18;
    if nu * nv > MAX_RASTER {
        let f = ((nu * nv) as f64 / MAX_RASTER as f64).sqrt();
        (nu, nv) = (((nu as f64 / f) as usize).max(8), ((nv as f64 / f) as usize).max(8));
    }
    let us: Vec<f64> = (0..=nu).map(|i| lo.x + (hi.x - lo.x) * i as f64 / nu as f64).collect();
    let vs: Vec<f64> = (0..=nv).map(|j| lo.y + (hi.y - lo.y) * j as f64 / nv as f64).collect();
    // The corners' derivatives as a grid (a B-spline's basis functions once a row and column), in runs of rows of
    // about 4096 corners (a big raster on several threads; a face's few thousand on its own: the faces are).
    let rows = (4096 / (nu + 1)).max(1);
    let mut grid = vec![[DVec3::ZERO; 6]; (nu + 1) * (nv + 1)];
    for (r, d) in in_parallel((nv + 1).div_ceil(rows), 1, |r| s.derivs_grid(&us, &vs[r * rows..((r + 1) * rows).min(nv + 1)])) {
        grid[r * rows * (nu + 1)..][..d.len()].copy_from_slice(&d);
    }
    // (Only where the steps ask for many cells: a finer outline beside a few long ones turned triangles over.)
    let curl = if rings.is_some() { curls(defl).min(CURLS_OF * w.hypot(h)) } else { 0.0 };
    let mut allowed = vec![(f64::MAX, f64::MAX); (nu + 1) * (nv + 1)];
    let mut floors = vec![(0.0, 0.0); (nu + 1) * (nv + 1)];
    let mut normal = vec![DVec3::ZERO; (nu + 1) * (nv + 1)];
    for (k, d) in grid.into_iter().enumerate() {
        let step = |first: f64, second: f64| {
            if second.is_nan() || second <= 0.0 {
                return f64::MAX;
            }
            let mut h = (8.0 * defl.linear / second).sqrt();
            // (Not at an apex or pole, where the rows meet whatever the step.)
            // (Nor for the smallest curls: triangles between rows that near stood up on their sides.)
            if first > 1e-9 * (1.0 + d[0].abs().max_element()) {
                h = h.min((defl.angular * first / second).max(curl / first));
            }
            h
        };
        // The surface's bending: the second derivatives across it (along it they only speed the parameters up: a
        // draft's B-spline wall, flat, took 3,792 triangles against BRepMesh's 32); at a pole, all of them.
        // (None where the parameters all but collapse, a tip or pole: its direction there is noise.)
        // (Nor where a derivative all but vanishes: at a cone's apex the ring's radius rounds to ±1e-18 and its normal
        // flipped there, a half turn across the first row of cells that asked for rows µm apart: 25k triangles on a
        // 1 mm drill point, lead 11-18.)
        let cross = d[1].cross(d[2]);
        let collapsed = d[1].length().min(d[2].length()) <= 1e-9 * (1.0 + d[0].abs().max_element());
        let n = if !collapsed && cross.length() > 1e-6 * d[1].length() * d[2].length() { cross.normalize() } else { DVec3::ZERO };
        normal[k] = n;
        let across = |x: DVec3| if n == DVec3::ZERO { x.length() } else { x.dot(n).abs() };
        let (mut hu, mut hv) = (step(d[1].length(), across(d[3])), step(d[2].length(), across(d[5])));
        // A twist (a saddle, flat both ways): cells square on the surface, their sides' product within it. (Not at an
        // apex or pole: there the whole mixed derivative counted, and over a side that collapses to nothing it asked
        // for rows µm apart.)
        let twist = across(d[4]);
        if n != DVec3::ZERO && twist > 0.0 && d[1].length() > 0.0 && d[2].length() > 0.0 {
            let c = 4.0 * defl.linear / twist;
            hu = hu.min((c * d[2].length() / d[1].length()).sqrt());
            hv = hv.min((c * d[1].length() / d[2].length()).sqrt());
        }
        allowed[k] = (hu * su, hv * sv);
        floors[k] = (curl * su / d[1].length().max(1e-3 * su), curl * sv / d[2].length().max(1e-3 * sv));
    }
    let least = (w.max(h) * 1e-4).max(1e-12);
    let (cw, ch) = (w / nu as f64, h / nv as f64);
    // How far the normal turns across each raster cell, each way (a twist turns it too, where the second derivatives
    // along the rows don't see it): the steps that turn it by the angular deflection.
    // (Each raster side's turn once: two cells share it.)
    // (Each raster side's once, as the cosine: two cells share it. Its angle only where that could be the step.)
    let turn = |a: DVec3, b: DVec3| if a == DVec3::ZERO || b == DVec3::ZERO { 1.0 } else { a.dot(b) };
    let mut turned = vec![(1.0f64, 1.0f64); nu * nv];
    for j in 0..=nv {
        for i in 0..=nu {
            let n = normal[j * (nu + 1) + i];
            if i < nu {
                let t = turn(n, normal[j * (nu + 1) + i + 1]);
                for jj in j.saturating_sub(1)..(j + 1).min(nv) {
                    let c = &mut turned[jj * nu + i].0;
                    *c = c.min(t);
                }
            }
            if j < nv {
                let t = turn(n, normal[(j + 1) * (nu + 1) + i]);
                for ii in i.saturating_sub(1)..(i + 1).min(nu) {
                    let c = &mut turned[j * nu + ii].1;
                    *c = c.min(t);
                }
            }
        }
    }
    let within = |most: f64, size: f64, cos: f64, floor: f64| {
        // (An angle is at most its chord's quarter turn, π / 2 of it.)
        let chord = (2.0 * (1.0 - cos)).max(0.0).sqrt();
        if size * defl.angular >= most * chord * std::f64::consts::FRAC_PI_2 { most } else { most.min((size * defl.angular / cos.clamp(-1.0, 1.0).acos()).max(floor)) }
    };
    // (Its own corners and cells and its neighbours': a peak between samples.)
    let (near_allowed, near_turned) = (window_min(&allowed, nu + 1, nv + 1, nu, nv), window_min(&turned, nu, nv, nu, nv));
    let floor = |c: usize| {
        let k = c / nu * (nu + 1) + c % nu;
        [k, k + 1, k + nu + 1, k + nu + 2].iter().fold((f64::MAX, f64::MAX), |f: (f64, f64), &k| (f.0.min(floors[k].0), f.1.min(floors[k].1)))
    };
    let mut field: Vec<(f64, f64)> = near_allowed.iter().zip(&near_turned).enumerate().map(|(c, (a, t))| {
        let f = floor(c);
        (within(w.min(a.0), cw, t.0, f.0).max(least), within(h.min(a.1), ch, t.1, f.1).max(least))
    }).collect();
    let on = rings.map(|r| cells_of(r, lo, hi, nu, nv));
    let is_on = |c: usize| on.as_ref().is_none_or(|on| on[c]);
    for (_, f) in field.iter_mut().enumerate().filter(|(c, _)| !is_on(*c)) {
        *f = (w, h);
    }
    // The face's typical cell shape (a long bend's: a sliver along its flat length, as BRepMesh's), the plane it is
    // triangulated on stretched so that one is square; a cell no more than ten times longer either way than that (a
    // boundary node amid cells far longer fanned triangles across several: a wavy tube's seam, 11° of turn).
    let middle = |mut shapes: Vec<f64>| {
        let mid = shapes.len() / 2;
        *shapes.select_nth_unstable_by(mid, f64::total_cmp).1
    };
    let typical = middle(field.iter().enumerate().filter(|(c, _)| is_on(*c)).map(|(_, f)| f.1 / f.0).collect());
    // (Where the whole face is narrower than a cell could be, its width is no measure of how it bends: a triangle in a
    // narrow band round a bend, as long as a cell along it, stood up on its side.)
    let stretch = middle(field.iter().enumerate().filter(|(c, _)| is_on(*c)).map(|(_, f)| match (f.0 >= w, f.1 >= h) {
        (false, true) => (h / f.0).max(1.0),
        (true, false) => (f.1 / w).min(1.0),
        _ => f.1 / f.0,
    }).collect());
    for f in &mut field {
        *f = (f.0.min(10.0 * f.1 / typical), f.1.min(10.0 * typical * f.0));
    }
    // (Along the rows and back, then up the columns and back: a way round is no shorter.)
    let grown = |f: (f64, f64), g: (f64, f64), d: f64| (f.0.min(g.0 + 0.5 * d), f.1.min(g.1 + 0.5 * d));
    for row in field.chunks_mut(nu) {
        for i in 1..nu {
            row[i] = grown(row[i], row[i - 1], cw);
        }
        for i in (1..nu).rev() {
            row[i - 1] = grown(row[i - 1], row[i], cw);
        }
    }
    for c in nu..nu * nv {
        field[c] = grown(field[c], field[c - nu], ch);
    }
    for c in (nu..nu * nv).rev() {
        field[c - nu] = grown(field[c - nu], field[c], ch);
    }
    // The cells: the box cut into as many as each part's steps ask (its raster cells' least), until none asks more.
    // Past the limit, no more cuts: a mesh coarser than the deflections ask rather than BRepMesh's (half an hour on a
    // 512 × 512 pole displacement map).
    // (Over the limit, every step longer by the same factor: coarser evenly, not cut short somewhere.)
    let need: f64 = field.iter().enumerate().filter(|(c, _)| is_on(*c)).map(|(_, f)| (cw / f.0) * (ch / f.1)).sum();
    let longer = (need / (0.4 * MAX_CELLS as f64)).sqrt().max(1.0);
    if longer > 1.0 {
        for f in &mut field {
            *f = (f.0 * longer, f.1 * longer);
        }
    }
    Ok((Steps { lo, hi, su, sv, nu, nv, stretch, field, longer }, need))
}

fn mesh_grid_why(edges: &[MeshEdge], face: &MeshFace, s: &impl GridSurface, nodes: &[Option<EdgeNodes>], (defl, steps): (Deflection, Deflection), pcurves: Option<FaceCurves>, outline: &mut Outline) -> Result<FaceMesh, &'static str> {
    let mut seen = HashSet::default();
    if !s.closed() && !face.loops.iter().flatten().all(|u| seen.insert(u.edge)) {
        return Err("a seam");
    }
    if face.loops.iter().flatten().any(|u| edges.get(u.edge as usize).is_none()) {
        return Err("an edge not meshed here");
    }
    let degenerate = |u: &Use| edges[u.edge as usize].curve == Some(Curve::Degenerate);
    // An apex or pole has no parameters of its own: its edge's (along u) where the surface reads them so, else its
    // curve's on the face (below).
    let has_pole = face.loops.iter().flatten().any(degenerate);
    if has_pole && !s.degenerate_edges_run_along_u() && pcurves.is_none() {
        return Err("a degenerate edge");
    }
    let mut points: Vec<DVec3> = Vec::new();
    let mut rings: Vec<Vec<usize>> = Vec::with_capacity(face.loops.len());
    let mut edge_nodes: Vec<Vec<Vec<u32>>> = Vec::with_capacity(face.loops.len());
    for l in &face.loops {
        let (pts, per_use) = loop_nodes(edges, l, nodes).ok_or("an edge not meshed here")?;
        let base = points.len();
        rings.push((base..base + pts.len()).collect());
        edge_nodes.push(per_use.into_iter().map(|idx| idx.into_iter().map(|i| (base + i) as u32).collect()).collect());
        points.extend(pts);
    }
    // A pole's nodes: their u (the edge's parameters), one point but kept apart below.
    let mut pole_u: Vec<Option<f64>> = vec![None; points.len()];
    for (l, uses) in face.loops.iter().enumerate() {
        for (k, u) in uses.iter().enumerate() {
            if !degenerate(u) {
                continue;
            }
            let n = nodes.get(u.edge as usize).and_then(|n| n.as_ref()).ok_or("an edge not meshed here")?;
            let ids = &edge_nodes[l][k];
            if ids.len() != n.params.len() {
                return Err("a degenerate edge");
            }
            for (&id, &t) in ids.iter().zip(&n.params) {
                pole_u[id as usize] = Some(t);
            }
        }
    }
    // The boundary on the parameter plane, each node from the last's parameters.
    let dbg_t = std::time::Instant::now();
    let dbg = std::env::var_os("NOSHAPE_MESH_DEBUG").is_some();
    let ((u0, u1), (v0, v1)) = s.range();
    let off = (defl.linear * 0.25).max(1e-7);
    let from_curves = pcurves.and_then(|pc| uv_from_curves(face, &edge_nodes, nodes, pc, s, &points));
    let from_curves_used = from_curves.as_ref().is_some_and(|c| c.1);
    let mut uv: Vec<DVec2> = Vec::with_capacity(points.len());
    if let Some((u, true)) = from_curves {
        uv = u;
    } else {
        let curves = from_curves.map(|c| c.0);
        let mut seed = None;
        for (k, p) in points.iter().enumerate() {
            if k % 1024 == 1023 && crate::cancelled() {
                return Err("cancelled");
            }
            let strict = (1e-9 * (1.0 + p.abs().max_element())).max((0.003 * defl.linear).min(OFF_SURFACE));
            // (From its curve on the face first: where a fillet pinches, the last node's parameters lead to its other side.)
            let at = curves.as_ref().map(|c| s.param_from(*p, c[k])).filter(|a| a.1 <= strict);
            let (mut q, mut d) = at.unwrap_or_else(|| s.param_of(*p, seed));
            // Also from the last step repeated (a rim's coarse nodes, a display preview's, are far apart: from the last
            // node's parameters alone the iteration settled in a dip of a displacement map's bumps).
            // (Not for a node a hair off it, as an imported edge's are: 3/1000 of the deflection.)
            if k >= 2 && d > strict {
                let ahead = uv[k - 1] * 2.0 - uv[k - 2];
                let (q2, d2) = s.param_from(*p, ahead);
                if d2 < d {
                    (q, d) = (q2, d2);
                }
            }
            if d.is_nan() || d > off || !q.is_finite() {
                return Err("a boundary node off the surface");
            }
            if let Some(u) = pole_u[k].filter(|_| s.degenerate_edges_run_along_u()) {
                q.x = u;
            }
            // A closed surface's first node on its seam: on the side its next node goes on from (a rim running towards
            // smaller u from u0 crossed the whole period: a Replace face's displaced tube).
            if k == 0 && s.closed() && points.len() > 1 {
                let ((a, b), _) = s.range();
                let eps = 1e-9 * (b - a).abs().max(1.0);
                if (q.x - a).abs() <= eps || (q.x - b).abs() <= eps {
                    let other = DVec2::new(if (q.x - a).abs() <= eps { b } else { a }, q.y);
                    let step = |c: DVec2| (s.param_of(points[1], Some(c)).0 - c).length();
                    if step(other) < step(q) {
                        q = other;
                    }
                }
            }
            // On a closed surface a node on its seam is at either end of the period: the end nearest the last node (the
            // projection gave a seam node u 0 where the rim before ran up to u 1 at a displacement map's coarse preview,
            // and the loop didn't close: BRepMesh took the face, 650 s at 512²).
            if k > 0 && s.closed() {
                let ((a, b), _) = s.range();
                let (period, eps) = (b - a, 1e-9 * (b - a).abs().max(1.0));
                let last = uv[k - 1].x;
                for c in [q.x - period, q.x + period] {
                    if c >= a - eps && c <= b + eps && (c - last).abs() < (q.x - last).abs() {
                        q.x = c;
                    }
                }
            }
            uv.push(q);
            seed = Some(q);
        }
        // A run of nodes on a closed surface's seam (up a seam edge) on the side of the node after it (or before): the side
        // the loop goes on from.
        if s.closed() {
            let ((a, b), _) = s.range();
            let eps = 1e-9 * (b - a).abs().max(1.0);
            let on_seam = |u: f64| (u - a).abs() <= eps || (u - b).abs() <= eps;
            for r in &rings {
                let mut k = 0;
                while k < r.len() {
                    if !on_seam(uv[r[k]].x) {
                        k += 1;
                        continue;
                    }
                    let start = k;
                    while k < r.len() && on_seam(uv[r[k]].x) {
                        k += 1;
                    }
                    let next = if k < r.len() { Some(uv[r[k]].x) } else { None };
                    let before = if start > 0 { Some(uv[r[start - 1]].x) } else { r.iter().rev().map(|&i| uv[i].x).find(|&u| !on_seam(u)) };
                    if let Some(u) = next.or(before) {
                        let side = if (u - b).abs() < (u - a).abs() { b } else { a };
                        for &i in &r[start..k] {
                            uv[i].x = side;
                        }
                    }
                }
            }
        }
    }
    // A closed surface: each loop by continuity across the seam (a step over half a period is one across it: a
    // swept hose's wall walked its seam at u0 and then its rim towards smaller u, so the rim came out on the other
    // side), then shifted by whole periods into the surface's range.
    let periodic = s.closed() && u0.is_finite() && u1.is_finite() && u1 > u0;
    if periodic {
        let period = u1 - u0;
        for r in &rings {
            let mut turned = 0.0;
            for k in 1..r.len() {
                // (From its curve on the face a pole's edge runs a whole turn from node to node: no step across the seam.)
                let along_a_pole = from_curves_used && pole_u[r[k - 1]].is_some() && pole_u[r[k]].is_some();
                if !along_a_pole {
                    turned = ((uv[r[k - 1]].x - uv[r[k]].x) / period).round() * period;
                }
                uv[r[k]].x += turned;
            }
            // (A seam's nodes are a little either side of it: the nearest whole period; one that starts well before
            // the seam and runs on past it goes on into the next turn.)
            let min = r.iter().fold(f64::MAX, |m, &k| m.min(uv[k].x));
            let turns = ((min - u0) / period).round();
            let turns = if min - turns * period < u0 - 1e-4 * period { turns - 1.0 } else { turns };
            for &k in r {
                uv[k].x -= turns * period;
            }
        }
        // A hole before its face's outer loop, that starts past it: on the next turn too.
        let span = |r: &[usize], uv: &[DVec2]| r.iter().fold((f64::MAX, f64::MIN), |(a, b), &i| (a.min(uv[i].x), b.max(uv[i].x)));
        let spans: Vec<(f64, f64)> = rings.iter().map(|r| span(r, &uv)).collect();
        let outer = spans.iter().copied().max_by(|a, b| (a.1 - a.0).total_cmp(&(b.1 - b.0))).unwrap_or((u0, u1));
        for (r, &(a, b)) in rings.iter().zip(&spans) {
            if a < outer.0 - 1e-4 * period && b + period <= outer.1 + 1e-4 * period {
                for &k in r {
                    uv[k].x += period;
                }
            }
        }
    }
    // A pole's run of nodes (a dome's apex, its degenerate edge along u) from the u of the node before it to the u of
    // the node after it, the two uses of the seam it joins, by its edge's parameters: those are another period's
    // where the loop read on by continuity round an unbounded revolution (hat8's Mac mini domes: the ring crossed
    // itself, and the faces beside them went to BRepMesh, 13 s).
    if !from_curves_used && s.degenerate_edges_run_along_u() {
        for r in &rings {
            let n = r.len();
            let Some(first) = (0..n).find(|&j| pole_u[r[j]].is_none()) else { continue };
            let at = |j: usize| r[(first + j) % n];
            let mut j = 0;
            while j < n {
                if pole_u[at(j)].is_none() {
                    j += 1;
                    continue;
                }
                let start = j;
                while j < n && pole_u[at(j)].is_some() {
                    j += 1;
                }
                let run: Vec<usize> = (start..j).map(at).collect();
                let (before, after) = (uv[at(start + n - 1)].x, uv[at(j)].x);
                let (Some(t0), Some(t1)) = (pole_u[run[0]], pole_u[run[run.len() - 1]]) else { continue };
                let off = (uv[run[0]].x - before).abs() > 1e-9 || (uv[run[run.len() - 1]].x - after).abs() > 1e-9;
                if run.len() >= 2 && t1 != t0 && off {
                    for &i in &run {
                        let f = (pole_u[i].unwrap_or(t0) - t0) / (t1 - t0);
                        uv[i].x = before + (after - before) * f;
                    }
                }
            }
        }
    }
    // A closed surface without a bounded u (a revolution): each hole by whole turns into its outer loop's span (each
    // loop reads on from its own first node: 88 of 107 holes of hat8's Mac mini vent band came out a turn before it,
    // and the triangulation refused the face).
    if !from_curves_used && s.closed() && !periodic && rings.len() > 1 {
        let span = |r: &Vec<usize>, uv: &[DVec2]| r.iter().fold((f64::MAX, f64::MIN), |(a, b), &i| (a.min(uv[i].x), b.max(uv[i].x)));
        if let Some(outer) = (0..rings.len()).max_by(|&a, &b| {
            let (sa, sb) = (span(&rings[a], &uv), span(&rings[b], &uv));
            (sa.1 - sa.0).total_cmp(&(sb.1 - sb.0))
        }) {
            let (o0, o1) = span(&rings[outer], &uv);
            for r in rings.iter().enumerate().filter(|(k, _)| *k != outer).map(|(_, r)| r) {
                let (a, b) = span(r, &uv);
                let turns = if b < o0 { ((o0 - a) / TAU).ceil() } else if a > o1 { -((b - o1) / TAU).ceil() } else { 0.0 };
                if turns != 0.0 && b - a < TAU {
                    for &i in r {
                        uv[i].x += turns * TAU;
                    }
                }
            }
        }
    }
    apart_on_a_tip(s, &rings, &points, &mut uv, (1e-3 * defl.linear).clamp(1e-7, 1e-6));
    // Each loop closes on the parameter plane (none round a closed surface's period).
    for r in &rings {
        // (A pole's u is its edge's, not its point's.)
        if pole_u[r[0]].is_some() {
            continue;
        }
        let last = uv[r[r.len() - 1]];
        let (mut q, _) = s.param_of(points[r[0]], Some(last));
        if periodic {
            q.x -= ((q.x - last.x) / (u1 - u0)).round() * (u1 - u0);
        }
        // (Two parameters of one point that the surface between them stays at, where it is all but a point; or as near as
        // an imported edge is to its surface.)
        let between = (q + uv[r[0]]) * 0.5;
        let closes = periodic || s.closed() || !from_curves_used;
        if closes && (q - uv[r[0]]).length() > 1e-6 * (1.0 + q.length()) && s.at(between.x, between.y).distance(points[r[0]]) > (0.003 * defl.linear).clamp(1e-6, OFF_SURFACE) {
            return Err("a loop round the surface");
        }
        if periodic && r.iter().any(|&k| uv[k].x > u1 + (1.0 + 1e-4) * (u1 - u0) || uv[k].x < u0 - 1e-4 * (u1 - u0)) {
            return Err("a loop across the seam");
        }
    }
    // Boundary nodes closer than the triangulation tells apart (an edge split up to a slight crease in steps of
    // nanometres: a swept hose's seam) stand for one: the one at the least point, so a seam's two uses keep the
    // same.
    let diag = points.iter().fold((DVec3::splat(f64::MAX), DVec3::splat(f64::MIN)), |(a, b), q| (a.min(*q), b.max(*q)));
    let near = NEAR * (diag.1 - diag.0).length();
    let least = |a: DVec3, b: DVec3| a.to_array().partial_cmp(&b.to_array()) == Some(std::cmp::Ordering::Less);
    for r in rings.iter_mut() {
        let n = r.len();
        // Start after a gap, so no cluster wraps round the ring's start.
        let Some(start) = (0..n).find(|&k| (points[r[k]] - points[r[(k + n - 1) % n]]).length() >= near) else { continue };
        let walk: Vec<usize> = (0..n).map(|k| r[(start + k) % n]).collect();
        let mut kept: Vec<usize> = Vec::with_capacity(n);
        let mut cluster: Vec<usize> = Vec::new();
        for (k, &i) in walk.iter().enumerate() {
            cluster.push(i);
            let next = walk.get(k + 1).copied();
            if next.is_none_or(|j| (points[j] - points[i]).length() >= near || pole_u[i].is_some() || pole_u[j].is_some()) {
                kept.push(*cluster.iter().reduce(|a, b| if least(points[*b], points[*a]) { b } else { a }).expect("one"));
                cluster.clear();
            }
        }
        if kept.len() >= 3 {
            *r = kept;
        }
    }
    let (mut lo, mut hi) = uv.iter().fold((DVec2::splat(f64::MAX), DVec2::splat(f64::MIN)), |(a, b), q| (a.min(*q), b.max(*q)));
    // A seam's nodes a little past it don't widen the grid: a step of 1e-7 between them and the first knot made the
    // other way's ten times that (a hose wall's 30000 rows).
    if periodic {
        lo.x = lo.x.max(u0);
        if hi.x <= u1 + 1e-4 * (u1 - u0) {
            hi.x = hi.x.min(u1);
        }
    }
    if !(hi.x > lo.x && hi.y > lo.y) {
        return Err("a flat parameter box");
    }
    // (Where it turns back over itself its area counts twice: the outline would be asked for finer steps again and again.)
    let back = s.runs_back(uv[0].x, uv[0].y);
    if uv.iter().any(|q| s.runs_back(q.x, q.y) != back) {
        return Err("an offset past its surface's bends");
    }
    let nb_points = points.len();
    if !outline.steps.as_ref().is_some_and(|k| k.serves(lo, hi)) {
        let loops: Vec<Vec<DVec2>> = rings.iter().map(|r| r.iter().map(|&k| uv[k]).collect()).collect();
        outline.steps = Some(steps_over(s, lo, hi, steps, &loops)?);
    }
    let Some(&Steps { lo: from, hi: to, su, sv, nu, nv, stretch, ref field, longer }) = outline.steps.as_ref() else { return Err("no steps") };
    // (A grid coarser than the deflections ask is cut after it no finer than its own steps.)
    let coarser = |d: Deflection| Deflection { linear: d.linear * longer * longer, angular: d.angular.max((d.angular * longer).min(std::f64::consts::FRAC_PI_2)) };
    let (defl, steps) = (coarser(defl), coarser(steps));
    // (A narrow round's rows sag as its rims do only with their nodes across from the rims'.)
    let band = s.revolved().filter(|_| rings.len() == 1 && !has_pole).and_then(|r| {
        let band = Band::of(&rings[0].iter().map(|&k| uv[k]).collect::<Vec<_>>(), r)?;
        // (An edge's steps are half as long as the surface allows: those of its ends stay, finer ones don't.)
        let most = 0.75 * field.iter().map(|f| f.1).fold(defl.angular * sv, f64::min) / sv;
        band.narrow(r).then(|| (band.rows(r, most), band))
    });
    let stretch = band.as_ref().map_or(stretch, |(rows, band)| ((hi.y - lo.y) / (rows.len() + 1) as f64 * sv) / ((hi.x - lo.x) / (band.along().len() + 1) as f64 * su));
    let (w, h) = ((hi.x - lo.x) * su, (hi.y - lo.y) * sv);
    let flat = |q: DVec2| DVec2::new(q.x * su, q.y * sv / stretch);
    let raster = |a: f64, b: f64, lo: f64, hi: f64, n: usize| {
        let t = |x: f64| (x - lo) / (hi - lo) * n as f64;
        let first = (t(a).floor().max(0.0) as usize).min(n - 1);
        let last = ((t(b).ceil() as usize).saturating_sub(1)).clamp(first, n - 1);
        first..=last
    };
    let asks = |c: &[f64; 4]| {
        let mut f = (f64::MAX, f64::MAX);
        for j in raster(c[2], c[3], from.y, to.y, nv) {
            for i in raster(c[0], c[1], from.x, to.x, nu) {
                let g = field[j * nu + i];
                f = (f.0.min(g.0), f.1.min(g.1));
            }
        }
        f
    };
    let mut leaves: Vec<[f64; 4]> = Vec::new();
    let mut queue = std::collections::VecDeque::from([[lo.x, hi.x, lo.y, hi.y]]);
    while let Some(c) = queue.pop_front().filter(|_| band.is_none()) {
        if leaves.len() % 4096 == 4095 && crate::cancelled() {
            return Err("cancelled");
        }
        let (fx, fy) = asks(&c);
        let cuts = |size: f64, step: f64| if size > step * 1.0001 { (size / step).ceil().min(16.0) as usize } else { 1 };
        let (cu, cv) = (cuts((c[1] - c[0]) * su, fx), cuts((c[3] - c[2]) * sv, fy));
        if (cu == 1 && cv == 1) || leaves.len() + queue.len() + cu * cv > MAX_CELLS {
            leaves.push(c);
            continue;
        }
        let at = |a: f64, b: f64, n: usize, k: usize| if k == n { b } else { a + (b - a) * k as f64 / n as f64 };
        for j in 0..cv {
            for i in 0..cu {
                queue.push_back([at(c[0], c[1], cu, i), at(c[0], c[1], cu, i + 1), at(c[2], c[3], cv, j), at(c[2], c[3], cv, j + 1)]);
            }
        }
    }
    // The cells' corners inside the box, each with its least cell's smaller side (on that plane). One corner reached by two
    // cells' cuts differs in its last digits: snapped to a grid four times the triangulation's (2^22 across), so it
    // is one node (two that close fail the triangulation).
    let snap = w.max(h / stretch) / f64::from(1u32 << 20);
    let mut corners: HashMap<(i64, i64), f64> = Default::default();
    for c in &leaves {
        let side = ((c[1] - c[0]) * su).min((c[3] - c[2]) * sv / stretch);
        for (u, v) in [(c[0], c[2]), (c[1], c[2]), (c[0], c[3]), (c[1], c[3])] {
            if u <= lo.x || u >= hi.x || v <= lo.y || v >= hi.y || u <= u0 || u >= u1 || v <= v0 || v >= v1 {
                continue;
            }
            let q = flat(DVec2::new(u, v));
            let e = corners.entry(((q.x / snap).round() as i64, (q.y / snap).round() as i64)).or_insert(side);
            *e = e.min(side);
        }
    }
    let mut candidates: Vec<(DVec2, f64)> = corners.into_iter().map(|((x, y), side)| (DVec2::new(x as f64 * snap / su, y as f64 * snap * stretch / sv), side)).collect();
    if let Some((rows, band)) = &band {
        candidates.extend(band.nodes(rows, DVec2::new(su, sv / stretch)));
    }
    // By rows (each row's boundary crossings once), in a fixed order whatever the hashing.
    candidates.sort_by(|a, b| a.0.y.total_cmp(&b.0.y).then(a.0.x.total_cmp(&b.0.x)));
    // Interior nodes: inside the boundary (even-odd), at least a third of their cells' side from it. The boundary's
    // segments in cells (a typical node's side) to look for one close by: not every segment for every node.
    let segs: Vec<(DVec2, DVec2)> = rings.iter().flat_map(|r| (0..r.len()).map(|k| (flat(uv[r[k]]), flat(uv[r[(k + 1) % r.len()]])))).collect();
    let mut sides: Vec<f64> = candidates.iter().map(|c| c.1).collect();
    let cell = if sides.is_empty() {
        0.0
    } else {
        let mid = sides.len() / 2;
        *sides.select_nth_unstable_by(mid, f64::total_cmp).1 / 3.0
    };
    let mut cells: HashMap<(i64, i64), Vec<u32>> = Default::default();
    if cell > 0.0 {
        let key = |q: DVec2| ((q.x / cell).floor() as i64, (q.y / cell).floor() as i64);
        for (k, &(a, b)) in segs.iter().enumerate() {
            // Samples half a cell apart: a node within a cell of the segment is within two cells of one.
            let n = ((b - a).length() / (0.5 * cell)).ceil().min(1e6) as usize;
            let mut last = None;
            for i in 0..=n {
                let c = key(a + (b - a) * (i as f64 / n.max(1) as f64));
                if last != Some(c) {
                    cells.entry(c).or_default().push(k as u32);
                    last = Some(c);
                }
            }
        }
        for l in cells.values_mut() {
            l.dedup();
        }
    }
    // (Most nodes are far from it: blocks of 8 x 8 cells first.)
    let blocks: HashSet<(i64, i64)> = cells.keys().map(|&(x, y)| (x >> 3, y >> 3)).collect();
    let close = |q: DVec2, r: f64| -> bool {
        let (cx, cy) = ((q.x / cell).floor() as i64, (q.y / cell).floor() as i64);
        let reach = 2 + (r / cell).ceil().min(64.0) as i64;
        if !((cx - reach) >> 3..=(cx + reach) >> 3).any(|x| ((cy - reach) >> 3..=(cy + reach) >> 3).any(|y| blocks.contains(&(x, y)))) {
            return false;
        }
        (cx - reach..=cx + reach).any(|x| {
            (cy - reach..=cy + reach).any(|y| {
                cells.get(&(x, y)).is_some_and(|l| {
                    l.iter().any(|&k| {
                        let (a, b) = segs[k as usize];
                        let d = b - a;
                        let t = ((q - a).dot(d) / d.length_squared().max(1e-300)).clamp(0.0, 1.0);
                        (a + d * t - q).length() < r
                    })
                })
            })
        })
    };
    if dbg {
        eprintln!("mesh grid: {} boundary nodes ({}), {} cells ({} x {} raster), {} corners, {} boundary segments {:?}", nb_points, if from_curves_used { "their curves on the face" } else { "projected" }, leaves.len(), nu, nv, candidates.len(), segs.len(), dbg_t.elapsed());
    }
    let mut interior = Vec::new();
    let mut crossings: Vec<f64> = Vec::new();
    let mut row = f64::NAN;
    for (k, &(q, side)) in candidates.iter().enumerate() {
        if k % 65536 == 65535 && crate::cancelled() {
            return Err("cancelled");
        }
        let sq = flat(q);
        if sq.y != row {
            row = sq.y;
            crossings.clear();
            crossings.extend(segs.iter().filter(|(a, b)| (a.y > row) != (b.y > row)).map(|(a, b)| a.x + (row - a.y) * (b.x - a.x) / (b.y - a.y)));
            crossings.sort_by(f64::total_cmp);
        }
        // Inside: an odd number of crossings past it.
        let past = crossings.len() - crossings.partition_point(|&x| x <= sq.x);
        if past % 2 == 1 && !close(sq, side / 3.0) {
            interior.push(q);
        }
    }
    let nb = uv.len();
    if dbg {
        eprintln!("mesh grid: {} interior nodes {:?}", interior.len(), dbg_t.elapsed());
    }
    let chart = |stretch: f64| uv.iter().chain(&interior).map(|q| cdt::Pt { x: q.x * su, y: q.y * sv / stretch }).collect::<Vec<_>>();
    let mut all = chart(stretch);
    let inner: Vec<usize> = (nb..nb + interior.len()).collect();
    let mut whole = cdt::triangulate_with(&all, &rings, &inner);
    // (A long thread's height is a few thousand steps of the triangulation's grid there: two edges at a small angle fall
    // on one row of it, however fine their own steps.)
    let roomy = stretch.clamp(h / w / FLATTEST_CHART, h / w * FLATTEST_CHART);
    if whole.is_none() && roomy != stretch {
        all = chart(roomy);
        whole = cdt::triangulate_with(&all, &rings, &inner);
    }
    let lobes = || outline.last.then(|| cdt::triangulate_lobes(&all, &rings, &inner, &|a, b| points[a] == points[b])).flatten();
    let whole_face = whole.is_some();
    let refine = whole_face && !has_pole;
    let Some(mut triangles) = whole.or_else(lobes) else {
        // (Where a node's parameters are another turn round from the last one's, finer steps don't help.)
        let folded = rings.iter().any(|r| {
            (0..r.len()).any(|k| {
                let (a, b) = (r[k], r[(k + 1) % r.len()]);
                let (between, long) = ((uv[a] + uv[b]) * 0.5, points[a].distance(points[b]));
                let from = |i: usize| s.at(uv[i].x, uv[i].y).distance(points[i]);
                s.at(between.x, between.y).distance((points[a] + points[b]) * 0.5) > long + from(a) + from(b) + near
            })
        });
        if folded {
            return Err("an outline folded over itself");
        }
        outline.tangled = true;
        outline.crossed.extend(crossed_steps(&all, face, &edge_nodes));
        return Err("the triangulation failed");
    };
    // (A triangle with two of a pole's nodes is a point and a segment: none. The area rounds need it: it stands for a
    // part of the face the triangles beside it miss.)
    let real = |t: &[u32; 3]| !has_pole || t.iter().filter(|&&k| pole_u.get(k as usize).is_some_and(|u| u.is_some())).count() < 2;
    if dbg {
        eprintln!("mesh grid: triangulated {:?}", dbg_t.elapsed());
    }
    // Each node's point and derivatives once (a big face's on several threads); normals ∂u × ∂v (at a degenerate
    // point, its triangles').
    let mut nodes: Vec<DVec2> = uv.iter().chain(&interior).copied().collect();
    let mut d1 = vec![[DVec3::ZERO; 3]; nodes.len()];
    for (k, d) in in_parallel(nodes.len(), 8192, |k| s.d1(nodes[k].x, nodes[k].y)) {
        d1[k] = d;
    }
    let mut normals: Vec<DVec3> = d1.iter().map(normal_of).collect();
    let halve = |nodes: &mut Vec<DVec2>, d1: &mut Vec<[DVec3; 3]>, normals: &mut Vec<DVec3>, sides: &[(u32, u32)], middles: &Middles| {
        let first = nodes.len() as u32;
        nodes.extend(sides.iter().map(|&(a, b)| 0.5 * (nodes[a as usize] + nodes[b as usize])).collect::<Vec<_>>());
        d1.extend(sides.iter().map(|side| middles.get(side).unwrap_or_else(|| middle(s, nodes, *side))));
        normals.extend(d1[first as usize..].iter().map(normal_of));
        first
    };
    let cut = |nodes: &mut Vec<DVec2>, d1: &mut Vec<[DVec3; 3]>, normals: &mut Vec<DVec3>, triangles: &mut Vec<[u32; 3]>, sides: &[(u32, u32)], middles: &Middles| {
        let first = halve(nodes, d1, normals, sides, middles);
        *triangles = cut_sides(triangles, sides, first);
        first
    };
    let every = |many: usize| (0..many).collect::<Vec<usize>>();
    // (A narrow round's nodes stand across from its rims' and near enough already: one between two of them stands up.)
    // (After the first round only what the one before cut or laid otherwise, as long as the angle stays.)
    let (mut look, mut asked) = (Vec::new(), 0.0);
    let least = face_curls(&points, defl);
    for _ in 0..if refine && band.is_none() { BENT_ROUNDS } else { 0 } {
        let (loses, area) = too_flat(&d1, &normals, &triangles, defl.angular);
        let angular = if loses { SMALL_TURN * defl.angular } else { defl.angular };
        if std::mem::replace(&mut asked, angular) != angular {
            look = every(triangles.len());
        }
        let more = too_bent(s, (&nodes, &d1, &normals), &triangles, &mut None, &look, (Deflection { angular, ..steps }, least, area));
        if more.is_empty() {
            break;
        }
        let first = cut(&mut nodes, &mut d1, &mut normals, &mut triangles, &more, &Middles::default());
        look = swap_sides(&nodes, |k| flat(nodes[k as usize]).extend(0.0), first, &mut triangles);
        look.extend((0..triangles.len()).filter(|&i| triangles[i].iter().any(|&k| k >= first)));
        look.sort_unstable();
        look.dedup();
    }
    // The nodes that turn triangles over or stand them up taken out: whether there were any. `nearer`: only as long as the
    // face's area comes nearer (on a mesh too coarse for its bends, what is left stands up more).
    let unfold = |nodes: &mut Vec<DVec2>, d1: &mut Vec<[DVec3; 3]>, normals: &mut Vec<DVec3>, triangles: &mut Vec<[u32; 3]>, nearer: bool| {
        // (After the first round only the triangles that fill its holes.)
        let mut from = 0;
        for round in 0..FOLD_ROUNDS {
            let over = folded(&points, d1, normals, &triangles[from..], if nearer { STANDS } else { 0.0 });
            if over.is_empty() {
                return round > 0;
            }
            let kept: Vec<usize> = (0..nodes.len()).filter(|&k| k < nb || over.binary_search(&(k as u32)).is_err()).collect();
            let at = |k: usize| {
                let q = flat(nodes[k]);
                cdt::Pt { x: q.x, y: q.y }
            };
            let whole = || cdt::triangulate_with(&kept.iter().map(|&k| at(k)).collect::<Vec<_>>(), &rings, &(nb..kept.len()).collect::<Vec<_>>()).map(|all| (all, 0));
            let Some((fewer, new)) = without(triangles, &over, &at).or_else(whole) else { return round > 0 };
            let less: Vec<_> = kept.iter().map(|&k| d1[k]).collect();
            if nearer {
                let area = area_by_corners(nodes, d1, triangles);
                if (flat_area(&less, &fewer) - area).abs() >= (flat_area(d1, triangles) - area).abs() {
                    return round > 0;
                }
            }
            (*triangles, from) = (fewer, new);
            *nodes = kept.iter().map(|&k| nodes[k]).collect();
            *d1 = less;
            *normals = kept.iter().map(|&k| normals[k]).collect();
        }
        true
    };
    if refine {
        unfold(&mut nodes, &mut d1, &mut normals, &mut triangles, true);
    }
    let (mut missed, mut all, mut middles) = (f64::INFINITY, false, Middles::default());
    let mut first = if whole_face { off_area(s, &nodes, &d1, &triangles, (area_off(defl), least), &mut middles) } else { None };
    let turned_over = |d1: &[[DVec3; 3]], normals: &[DVec3], triangles: &[[u32; 3]]| folded(&points, d1, normals, triangles, 0.0).len();
    // (What is turned over makes the area too large, and no cut lays it flat: out first, if the area comes nearer.)
    if let Some(off) = first.as_ref().filter(|off| refine && off.by > 0.0).map(|off| off.by)
        && turned_over(&d1, &normals, &triangles) > 0
    {
        let all = (nodes.clone(), d1.clone(), normals.clone(), triangles.clone());
        unfold(&mut nodes, &mut d1, &mut normals, &mut triangles, false);
        let mut anew = Middles::default();
        let left = off_area(s, &nodes, &d1, &triangles, (area_off(defl), least), &mut anew);
        if left.as_ref().map_or(0.0, |left| left.by.abs()) < off {
            (first, middles) = (left, anew);
        } else {
            (nodes, d1, normals, triangles) = all;
        }
    }
    // The steps of the outline that lose more than the face's area allows, if finer ones can still be had.
    let start = first.as_ref().map_or(0.0, |off| off.by);
    let finer = |d1: &[[DVec3; 3]], normals: &[DVec3], triangles: &[[u32; 3]], before: bool| {
        let points = || points.iter().copied().chain(d1[nb..].iter().map(|d| d[0])).collect();
        let mesh = || FaceMesh { points: points(), normals: normals.to_vec(), triangles: triangles.iter().copied().filter(real).collect(), edge_nodes: edge_nodes.clone() };
        outline.asks.map(|asks| asks(&mesh(), before, start)).unwrap_or_default()
    };
    if first.is_some() {
        outline.asked = finer(&d1, &normals, &triangles, true);
        if !outline.asked.is_empty() {
            first = None;
        }
    }
    let rounds = if first.is_some() { OFF_ROUNDS } else { 0 };
    let bent = (1.25 * defl.angular).min(std::f64::consts::PI).cos();
    // (Cut to this many, a face whose outline is too coarse for it is asked about: a finer one costs less than going on.)
    let mut many = OFF_MANY * triangles.len();
    // (What cuts inside the face don't bring nearer is lost at its outline: those are taken back.)
    let (mut stays, mut stuck, mut over) = (None, false, false);
    let mut large = None;
    // (What a cut turns over goes too, and with it the area that made up for what other triangles miss: looked at again.)
    for again in 0..if refine && first.is_some() { FOLD_AGAIN } else { 0 } {
        for _ in 0..OFF_ROUNDS {
            let Some(mut off) = first.take().or_else(|| off_area(s, &nodes, &d1, &triangles, (area_off(defl), least), &mut middles)) else { break };
            let mut swapped = triangles.clone();
            swap_sides(&nodes, |k| d1[k as usize][0], 0, &mut swapped);
            if (off.by + flat_area(&d1, &swapped) - flat_area(&d1, &triangles)).abs() < off.by.abs() {
                triangles = swapped;
                let mut look = every(triangles.len());
                lay_along(&nodes, &normals, bent, &mut triangles, &mut None, &mut look);
                let Some(left) = off_area(s, &nodes, &d1, &triangles, (area_off(defl), least), &mut middles) else { break };
                off = left;
            }
            if triangles.len() > many {
                many = usize::MAX;
                outline.asked = finer(&d1, &normals, &triangles, false);
                if !outline.asked.is_empty() {
                    break;
                }
            }
            // (From too large to too small: what stood up is gone, and with it what hid the rest.)
            let was = std::mem::replace(&mut missed, off.by);
            stays = stays.take().filter(|_| off.by < 0.0 && stays_off(off.by, was));
            if let Some((_, coarser)) = stays.take_if(|(rounds, _)| *rounds == STAYS_ROUNDS) {
                (nodes, d1, normals, triangles) = coarser;
                outline.asked = finer(&d1, &normals, &triangles, false);
                stuck = true;
                break;
            }
            // (Too large by as much as before the cuts: a surface folded over itself, which no finer one lays flat.)
            if let Some((_, _, coarser)) = large.take_if(|(rounds, before, _)| if *rounds >= STAYS_ROUNDS { hardly_falls(off.by, *before) } else { off.by >= *before }) {
                (nodes, d1, normals, triangles) = coarser;
                (stuck, over) = (true, true);
                break;
            }
            let now = || (nodes.clone(), d1.clone(), normals.clone(), triangles.clone());
            if off.by < 0.0 {
                stays.get_or_insert_with(|| (0, now())).0 += 1;
            } else {
                large.get_or_insert_with(|| (0, off.by, now())).0 += 1;
            }
            if hardly_falls(off.by, was) {
                // (Cut as fine as it may be, a triangle beside too long a step stands up.)
                if all {
                    outline.asked = finer(&d1, &normals, &triangles, false);
                    break;
                }
                all = off.by > 0.0;
                // (What is lost at its outline no cut inside it brings back.)
                outline.asked = if all { Vec::new() } else { finer(&d1, &normals, &triangles, false) };
                if !outline.asked.is_empty() {
                    break;
                }
            }
            let sides = if all { off.everywhere } else { off.sides };
            cut(&mut nodes, &mut d1, &mut normals, &mut triangles, &sides, &middles);
        }
        if stuck {
            break;
        }
        let turned = unfold(&mut nodes, &mut d1, &mut normals, &mut triangles, false);
        if !(unfold(&mut nodes, &mut d1, &mut normals, &mut triangles, true) || turned) || again + 1 == FOLD_AGAIN || !outline.asked.is_empty() {
            break;
        }
        (missed, all, middles) = (f64::INFINITY, false, Middles::default());
        first = off_area(s, &nodes, &d1, &triangles, (area_off(defl), least), &mut middles);
        if first.is_none() {
            break;
        }
    }
    // (Too large by as much as before the cuts: those too.)
    if let Some((_, was, coarser)) = large.filter(|_| !stuck && outline.asked.is_empty())
        && off_area(s, &nodes, &d1, &triangles, (area_off(defl), least), &mut middles).is_some_and(|off| stays_off(off.by, was))
    {
        (nodes, d1, normals, triangles) = coarser;
    }
    // (The area's rounds look at no side's turn and no triangle's lean: those they left across or under the bend.)
    let lowest = |d1: &[[DVec3; 3]], normals: &[DVec3], triangles: &[[u32; 3]], low: &[usize]| low.iter().map(|&i| lies(d1, normals, &triangles[i])).fold(1.0, f64::min);
    let mut fuller = None;
    // (After the first round only what the one before laid otherwise.)
    let (mut low, mut look) = (Vec::new(), every(triangles.len()));
    for left in (0..NEAR_ROUNDS).rev() {
        if !refine || over || band.is_some() && rounds == 0 || !outline.asked.is_empty() {
            break;
        }
        let (mut on, mut held, mut late) = (None, None, Vec::new());
        for round in 0..=LEAN_ROUNDS {
            lay_along(&nodes, &normals, bent, &mut triangles, &mut on, &mut look);
            let along = look.len();
            low = lay_low((&nodes, &d1, &normals), (steps.angular, bent), &mut triangles, &mut on, &mut look, low);
            late.extend(&look[if round < BENT_ROUNDS { along } else { 0 }..]);
            // (Cut sides that only leave it lower are taken back.)
            if let Some((was, many, before)) = held.take()
                && lowest(&d1, &normals, &triangles, &low) <= was
            {
                (triangles, low) = before;
                nodes.truncate(many);
                d1.truncate(many);
                normals.truncate(many);
                on = None;
                break;
            }
            if round == LEAN_ROUNDS {
                break;
            }
            let mut more = low_sides(s, &nodes, &d1, &triangles, &mut on, &low);
            if round < BENT_ROUNDS {
                more.extend(too_bent(s, (&nodes, &d1, &normals), &triangles, &mut on, &look, (steps, least, flat_area(&d1, &triangles))));
            }
            if more.is_empty() {
                break;
            }
            more.sort_unstable();
            more.dedup();
            if round >= BENT_ROUNDS {
                held = Some((lowest(&d1, &normals, &triangles, &low), nodes.len(), (triangles.clone(), low.clone())));
            }
            let first = halve(&mut nodes, &mut d1, &mut normals, &more, &Middles::default());
            look.drain(..along);
            let sides = on.get_or_insert_with(|| Directed::of(&triangles, first as usize));
            look.extend(cut_few(&mut triangles, sides, &more, first));
            look.sort_unstable();
            look.dedup();
        }
        if let Some((was, all)) = fuller.take()
            && lowest(&d1, &normals, &triangles, &low) < was
        {
            (nodes, d1, normals, triangles) = all;
            break;
        }
        let near = if left > 0 { near_rim(nb, &d1, &triangles, &mut on, &low) } else { Vec::new() };
        let at = |k: usize| {
            let q = flat(nodes[k]);
            cdt::Pt { x: q.x, y: q.y }
        };
        let Some((fewer, _)) = Some(&near).filter(|n| !n.is_empty()).and_then(|near| without(&triangles, near, &at)) else { break };
        let kept: Vec<usize> = (0..nodes.len()).filter(|&k| near.binary_search(&(k as u32)).is_err()).collect();
        let fewer = (kept.iter().map(|&k| nodes[k]).collect(), kept.iter().map(|&k| d1[k]).collect(), kept.iter().map(|&k| normals[k]).collect(), fewer);
        let was = lowest(&d1, &normals, &triangles, &low);
        // (The triangles without such a node stand before the new ones, in their order.)
        let mut stay = 0;
        let moved: Vec<Option<usize>> = triangles.iter().map(|t| t.iter().all(|k| near.binary_search(k).is_err()).then(|| (stay, stay += 1).0)).collect();
        let to = |old: Vec<usize>| old.into_iter().filter_map(|i| *moved.get(i)?).collect::<Vec<_>>();
        (low, look) = (to(low), to(late));
        let full = (nodes, d1, normals, triangles);
        (nodes, d1, normals, triangles) = fewer;
        look.extend(stay..triangles.len());
        look.sort_unstable();
        look.dedup();
        fuller = Some((was, full));
    }
    // (Turned over all the same, nearer to the outline's chord than it sags: out, unless the face's area gets worse.)
    let turned = if refine && outline.asked.is_empty() { turned_over(&d1, &normals, &triangles) } else { 0 };
    if turned > 0 {
        let off = |nodes: &[DVec2], d1: &[[DVec3; 3]], triangles: &[[u32; 3]]| off_area(s, nodes, d1, triangles, (area_off(defl), least), &mut Middles::default()).map_or(0.0, |off| off.by.abs());
        let all = (nodes.clone(), d1.clone(), normals.clone(), triangles.clone());
        unfold(&mut nodes, &mut d1, &mut normals, &mut triangles, false);
        let left = off(&nodes, &d1, &triangles);
        if turned_over(&d1, &normals, &triangles) >= turned || left > 0.0 && left > off(&all.0, &all.1, &all.3) {
            (nodes, d1, normals, triangles) = all;
        }
    }
    // (With a pole, whose nodes are one point: only a dome too flat is cut, and only as long as it comes nearer.)
    let mut before = None;
    for _ in 0..if has_pole { rounds } else { 0 } {
        let Some(off) = first.take().or_else(|| off_area(s, &nodes, &d1, &triangles, (area_off(defl), least), &mut middles)) else { break };
        if off.by > 0.0 || off.by.abs() > OFF_FALLS * std::mem::replace(&mut missed, off.by.abs()) {
            if let Some(coarser) = before {
                (nodes, d1, normals, triangles) = coarser;
            }
            break;
        }
        before = Some((nodes.clone(), d1.clone(), normals.clone(), triangles.clone()));
        cut(&mut nodes, &mut d1, &mut normals, &mut triangles, &off.sides, &middles);
    }
    if whole_face {
        triangles.extend(between_merged(&rings, &triangles));
    }
    triangles.retain(real);
    points.extend(d1[nb..].iter().map(|d| d[0]));
    // (A pole's ∂u is all but nothing there, ∂u × ∂v turned any way: the surface's normal a hair inside the face
    // from it, which tends to the pole's.)
    let vmid = 0.5 * (lo.y + hi.y);
    for (k, u) in pole_u.iter().enumerate() {
        if u.is_some() {
            let q = nodes[k];
            let d = s.d1(q.x, q.y + (vmid - q.y).signum() * 1e-6 * (hi.y - lo.y));
            normals[k] = d[1].cross(d[2]).normalize_or_zero();
        }
    }
    if normals.contains(&DVec3::ZERO) {
        let mut acc = vec![DVec3::ZERO; normals.len()];
        for t in &triangles {
            let (a, b, c) = (points[t[0] as usize], points[t[1] as usize], points[t[2] as usize]);
            let n = (b - a).cross(c - a);
            for &k in t {
                acc[k as usize] += n;
            }
        }
        for (n, a) in normals.iter_mut().zip(acc) {
            if *n == DVec3::ZERO {
                *n = a.normalize_or_zero();
            }
        }
    }
    Ok(FaceMesh { points, normals, triangles, edge_nodes })
}

#[cfg(test)]
mod tests;
