//! Linear / circular / curve pattern, Mirror, Transform and Copy part.
//!
//! * Part pattern: transformed copies of the selected bodies (and mate
//!   connectors). New: every copy is a separate new part; Add / Remove /
//!   Intersect: copies are merged with `apply_operation`.
//! * Face pattern: the selected faces of a body are closed into a tool
//!   solid (planar boundary loops are capped), which is classified as a boss
//!   (adds material) or a pocket (removes material) from the body's face
//!   orientation; each instance of the tool is fused into / cut from the
//!   parts it touches. Faces with non-planar boundaries give a clear error.
//! * Feature pattern, "Reapply features" on (default for Mirror): for every
//!   instance (in instance order), the selected features (in feature-list
//!   order, sketches skipped) are re-evaluated against the current context
//!   with the instance transform pushed on the `EvalCtx`: their sketches are
//!   transformed in a scratch context, and the `resolve_*` helpers map
//!   points, planes, axes, directions, mate connectors and face profiles,
//!   while topology lookups (up-to faces, merge scopes, Up to next) see the
//!   real geometry, so end conditions re-evaluate per instance. Faces an
//!   instance creates are renamed `Copy { instance, of: <name the seed
//!   feature gives> }` (the same names the geometric path produces), bodies
//!   it creates get ids of the pattern feature. Instances that fail are
//!   skipped with a warning; if the features can't be re-applied at all
//!   (unknown or later features) or every instance fails, the geometric
//!   path below is used instead.
//! * Feature pattern, "Reapply features" off: features are patterned through
//!   their geometry: bodies created by the feature are copied as new parts,
//!   and the faces the feature left on other bodies are face-patterned as
//!   above (falls back to re-applying when that fails, e.g. non-planar
//!   boundaries). Features are processed in feature-list order.
//!
//! Naming: every face of an instance is `Copy { instance, of }` where
//! `instance` encodes the instance's grid index relative to the seed (zig-zag
//! encoded, second direction in the high 16 bits), so references to an
//! instance survive upstream edits and count changes.

use super::helpers_a::*;
use crate::display::BodyKind;
use crate::naming::Name;
use crate::reference::{BodyId, FeatureId, Reference, Role, Source, TopoName};
use crate::regen::context::{Body, Connector, SketchResult};
use crate::regen::eval::{EffectiveFeature, EvalCtx, FResult, FeatureError, NamedShape, err, err_at, kernel_plane, transform_frame};
use glam::{DMat4, DQuat, DVec3, DVec4};
use noshape_kernel as k;
use noshape_kernel::{Shape, ShapeType};
use std::collections::BTreeSet;
use std::sync::Arc;

/// One pattern instance (the seed is never an instance).
#[derive(Clone)]
pub struct Instance {
    /// Stable instance identity used in `Role::Copy`.
    pub code: u32,
    pub t: k::Transform,
}

fn skipped(ev: &EvalCtx, two: bool) -> FResult<BTreeSet<(i64, i64)>> {
    let mut out = BTreeSet::new();
    if !ev.bool("skipInstances") {
        return Ok(out);
    }
    for item in ev.params.array("skippedInstances") {
        if two {
            let a = ev.eval_num_in(item, "index1", crate::params::NumKind::Integer)?.round() as i64;
            let b = ev.eval_num_in(item, "index2", crate::params::NumKind::Integer)?.round() as i64;
            out.insert((a, b));
        } else {
            let a = ev.eval_num_in(item, "index", crate::params::NumKind::Integer)?.round() as i64;
            out.insert((a, 0));
        }
    }
    Ok(out)
}

/// linearPattern.fs / circularPattern.fs / curvePattern.fs: the info for a
/// skipped seed (index 0) or an index outside `(count, centered)` per
/// direction, the seed's first.
fn skip_info(ev: &mut EvalCtx, skip: &BTreeSet<(i64, i64)>, one: (i64, bool), two: (i64, bool)) {
    let outside = |i: i64, (n, centered): (i64, bool)| i >= n || i < if centered { -n + 1 } else { 0 };
    if skip.contains(&(0, 0)) {
        ev.infos.push("Original pattern instance will not be skipped.".into());
    } else if skip.iter().any(|&(a, b)| outside(a, one) || outside(b, two)) {
        ev.infos.push("Index is outside patterned instance count.".into());
    }
}

fn index_range(n: i64, centered: bool) -> std::ops::RangeInclusive<i64> {
    if centered { -(n - 1)..=(n - 1) } else { 0..=(n - 1) }
}

fn code2(i: i64, j: i64) -> u32 {
    zigzag(i) | (zigzag(j) << 16)
}

/// Instances with their indices along the two directions.
type Indexed = Vec<((i64, i64), Instance)>;

/// Every instance but the seed, with its index (skipped ones included).
fn linear_instances(ev: &EvalCtx) -> FResult<Indexed> {
    let Some(r1) = ev.query("directionOne").first() else { return crate::regen::eval::err_at(&["directionOne"], "Select a pattern direction.") };
    let Some(d1) = ev.resolve_direction(r1) else { return crate::regen::eval::err_at(&["directionOne"], "Select a pattern direction.") };
    let mut d1 = d1.normalize();
    if ev.bool("oppositeDirection") {
        d1 = -d1;
    }
    let s1 = ev.length("distance")?;
    let n1 = ev.integer("instanceCount")?.max(1);
    // linearPattern.fs: an empty second direction only matters when its
    // count is above 1.
    let n2_set = ev.integer("instanceCountTwo")?.max(1);
    let second = if ev.bool("hasSecondDir") { ev.query("directionTwo").first().and_then(|r| ev.resolve_direction(r)) } else { None };
    let (d2, s2, n2, c2) = match second {
        Some(d) => {
            let d = d.normalize() * if ev.bool("oppositeDirectionTwo") { -1.0 } else { 1.0 };
            (d, ev.length("distanceTwo")?, n2_set, ev.bool("isCenteredTwo"))
        }
        None if ev.bool("hasSecondDir") && n2_set > 1 => return crate::regen::eval::err_at(&["directionTwo"], "Select a pattern direction."),
        None => (DVec3::ZERO, 0.0, 1, false),
    };
    if n1 * n2 > 2500 {
        return err("Cannot have more than 2500 instances in a pattern.");
    }
    let mut out = Vec::new();
    for j in index_range(n2, c2) {
        for i in index_range(n1, ev.bool("isCentered")) {
            if i == 0 && j == 0 {
                continue;
            }
            out.push(((i, j), Instance { code: code2(i, j), t: k::Transform::Translate(d1 * s1 * i as f64 + d2 * s2 * j as f64) }));
        }
    }
    Ok(out)
}

fn circular_instances(ev: &EvalCtx) -> FResult<Indexed> {
    let Some(r) = ev.query("axis").first() else { return crate::regen::eval::err_at(&["axis"], "Select a pattern axis.") };
    let Some((origin, mut axis)) = ev.resolve_axis(r) else { return crate::regen::eval::err_at(&["axis"], "Select a pattern axis.") };
    if ev.bool("oppositeDirection") {
        axis = -axis;
    }
    let angle = ev.angle("angle")?;
    let n = ev.integer("instanceCount")?.max(1);
    let step = if ev.bool("equalSpace") {
        if (angle.abs() - std::f64::consts::TAU).abs() < 1e-9 {
            angle / n as f64
        } else if n > 1 {
            angle / (n - 1) as f64
        } else {
            0.0
        }
    } else {
        angle
    };
    let mut out = Vec::new();
    for i in index_range(n, ev.bool("isCentered")) {
        if i == 0 {
            continue;
        }
        out.push(((i, 0), Instance { code: code2(i, 0), t: k::Transform::Rotate { origin, axis, angle: step * i as f64 } }));
    }
    Ok(out)
}

/// A point of a path's edge with the curve's unit tangent and its curvature vector's direction (zero where straight),
/// the edge's own, and where it is on which edge.
#[derive(Clone, Copy)]
struct Sample {
    p: DVec3,
    t: DVec3,
    k: DVec3,
    edge: usize,
    u: f64,
}

impl Sample {
    fn reversed(self) -> Self {
        Sample { t: -self.t, ..self }
    }
}

/// Densely sampled chained path, with its edges for exact points along it.
struct Path {
    pts: Vec<DVec3>,
    /// The samples' tangents and curvature directions.
    tk: Vec<(DVec3, DVec3)>,
    /// Each sample's edge and parameter on it.
    at_edge: Vec<(usize, f64)>,
    edges: Vec<Shape>,
    /// Exact arc length to each sample.
    cum: Vec<f64>,
}

/// Arc length of `e` between parameters `a` and `b` (4-point Gauss-Legendre: the spans are a sample apart).
fn arc_length(e: &Shape, a: f64, b: f64) -> f64 {
    const X: [f64; 2] = [0.3399810435848563, 0.8611363115940526];
    const W: [f64; 2] = [0.6521451548625461, 0.3478548451374538];
    let (m, h) = ((a + b) / 2.0, (b - a) / 2.0);
    let speed = |t: f64| e.derivatives_at(t).map_or(0.0, |d| d[1].length());
    h.abs() * X.iter().zip(W).map(|(&x, w)| w * (speed(m - h * x) + speed(m + h * x))).sum::<f64>()
}

impl Path {
    fn new(samples: Vec<Sample>, edges: Vec<Shape>) -> Self {
        let pts: Vec<DVec3> = samples.iter().map(|s| s.p).collect();
        let at_edge: Vec<(usize, f64)> = samples.iter().map(|s| (s.edge, s.u)).collect();
        let mut path = Path { pts, tk: samples.iter().map(|s| (s.t, s.k)).collect(), at_edge, edges, cum: vec![0.0] };
        for i in 0..path.pts.len().saturating_sub(1) {
            let (e, a, b) = path.span(i);
            let l = path.cum[i] + if path.edges.is_empty() { path.pts[i].distance(path.pts[i + 1]) } else { arc_length(&path.edges[e], a, b) };
            path.cum.push(l);
        }
        path
    }
    /// The edge between samples `i` and `i + 1` and its parameters there: both on one edge, or one of them at the end
    /// of the other's edge (where edges join).
    fn span(&self, i: usize) -> (usize, f64, f64) {
        let ((e0, u0), (e1, u1)) = (self.at_edge[i], self.at_edge[i + 1]);
        if e0 == e1 || self.edges.is_empty() {
            return (e1, u0, u1);
        }
        let end_near = |e: usize, p: DVec3| {
            let (f, l) = self.edges[e].edge_info().map_or((0.0, 0.0), |i| (i.first_param, i.last_param));
            let at = |t: f64| self.edges[e].derivatives_at(t).map_or(f64::MAX, |d| d[0].distance(p));
            if at(f) <= at(l) { (f, at(f)) } else { (l, at(l)) }
        };
        let (a, d0) = end_near(e1, self.pts[i]);
        let (b, d1) = end_near(e0, self.pts[i + 1]);
        if d0 <= d1 { (e1, a, u1) } else { (e0, u0, b) }
    }
    fn samples(&self) -> Vec<Sample> {
        self.pts.iter().zip(&self.tk).zip(&self.at_edge).map(|((&p, &(t, k)), &(edge, u))| Sample { p, t, k, edge, u }).collect()
    }
    fn length(&self) -> f64 {
        *self.cum.last().unwrap_or(&0.0)
    }
    /// The span holding arc length `s` and how far along it `s` lies (0-1 of its length).
    fn locate(&self, s: f64) -> (usize, f64, f64) {
        let n = self.pts.len();
        let s = s.clamp(0.0, self.length());
        let i = match self.cum.binary_search_by(|c| c.total_cmp(&s)) {
            Ok(i) => i.min(n - 2),
            Err(i) => i.saturating_sub(1).min(n - 2),
        };
        let seg = self.cum[i + 1] - self.cum[i];
        (i, if seg > 0.0 { (s - self.cum[i]) / seg } else { 0.0 }, s - self.cum[i])
    }
    /// The point at arc length `s` on the path's edges and the unit tangent there, along the path.
    fn at(&self, s: f64) -> (DVec3, DVec3) {
        let (i, f, into) = self.locate(s);
        let chord = (self.pts[i + 1] - self.pts[i]).normalize_or_zero();
        if self.edges.is_empty() {
            return (self.pts[i].lerp(self.pts[i + 1], f), chord);
        }
        let (e, a, b) = self.span(i);
        let edge = &self.edges[e];
        // Newton on the arc length from a, from where the chord's fraction puts it.
        let mut u = a + (b - a) * f;
        for _ in 0..8 {
            let Ok(d) = edge.derivatives_at(u) else { break };
            let speed = d[1].length();
            if speed <= 0.0 {
                break;
            }
            let step = (arc_length(edge, a, u) - into) / speed * (b - a).signum();
            u = (u - step).clamp(a.min(b), a.max(b));
            if step.abs() < 1e-15 * (1.0 + u.abs()) {
                break;
            }
        }
        match edge.derivatives_at(u) {
            Ok(d) => (d[0], d[1].normalize_or_zero() * (b - a).signum()),
            Err(_) => (self.pts[i].lerp(self.pts[i + 1], f), chord),
        }
    }
    /// The path's corrected Frenet frame (tangent, normal, binormal as columns) at arc length `s`, as a sweep along it
    /// carries its profile (curvePattern.fs sweeps a line along the path): the normal towards the curvature, carried
    /// over straight runs and kept from flipping, so along a helix it points at the axis.
    fn frame_at(&self, frames: &[DQuat], s: f64) -> DQuat {
        let (i, f, _) = self.locate(s);
        frames[i].slerp(frames[i + 1], f)
    }
    /// Corrected Frenet frames at the samples ([`Path::frame_at`]), from the edges' own derivatives.
    fn frames(&self) -> Vec<DQuat> {
        let mut out = Vec::with_capacity(self.pts.len());
        let mut prev: Option<(DVec3, DVec3)> = None;
        for &(t, k) in &self.tk {
            let bend = (k - t * k.dot(t)).try_normalize();
            let carried = prev.map(|(pt, pn)| DQuat::from_rotation_arc(pt, t) * pn);
            let normal = match (bend, carried) {
                (Some(b), Some(c)) if b.dot(c) < 0.0 => -b,
                (Some(b), _) => b,
                (None, Some(c)) => c,
                (None, None) => t.any_orthonormal_vector(),
            };
            let normal = (normal - t * normal.dot(t)).try_normalize().unwrap_or_else(|| t.any_orthonormal_vector());
            out.push(DQuat::from_mat3(&glam::DMat3::from_cols(t, normal, t.cross(normal))));
            prev = Some((t, normal));
        }
        out
    }
    /// Unit normal of the path plane if planar.
    fn plane_normal(&self) -> Option<DVec3> {
        let c = self.pts.iter().copied().sum::<DVec3>() / self.pts.len() as f64;
        let mut n = DVec3::ZERO;
        for w in self.pts.windows(2) {
            n += (w[0] - c).cross(w[1] - c);
        }
        let n = n.try_normalize()?;
        let scale = self.length().max(1e-9);
        self.pts.iter().all(|p| (*p - c).dot(n).abs() < 1e-7 * scale.max(1.0)).then_some(n)
    }
}

fn sample_edge(e: &Shape, edge: usize) -> FResult<Vec<Sample>> {
    let info = e.edge_info()?;
    // Along a helix, its axis gives the bend: Onshape's helix is planar 9° arcs whose own curvature turns ±0.29° about
    // the tangent at each joint, where a curve pattern's instances sit (driven-pattern's Curve pattern 1 rolled 0-0.57°).
    let helix = e.helix_fit().ok().flatten();
    let at = |u: f64| -> FResult<Sample> {
        let [p, d1, d2, _] = e.derivatives_at(u)?;
        let t = d1.normalize_or_zero();
        let k = match helix {
            Some(h) => h.origin + h.axis * (p - h.origin).dot(h.axis) - p,
            None => d2,
        };
        Ok(Sample { p, t, k: k - t * k.dot(t), edge, u })
    };
    if matches!(info.curve, k::Curve::Line { .. }) {
        return Ok(vec![at(info.first_param)?, at(info.last_param)?]);
    }
    let along = |n: usize| -> FResult<Vec<Sample>> { (0..=n).map(|i| at(info.first_param + (info.last_param - info.first_param) * i as f64 / n as f64)).collect() };
    // At least 96 points, and one every degree the edge turns (a helix of several turns).
    let pts = along(96)?;
    let turn: f64 = pts.windows(2).map(|w| w[0].t.angle_between(w[1].t)).filter(|a| a.is_finite()).sum();
    let n = (turn.to_degrees().ceil() as usize).clamp(96, 20_000);
    if n > 96 { along(n) } else { Ok(pts) }
}

fn chain_path(edges: &[SourcedEdge]) -> FResult<Path> {
    let mut rest: Vec<Vec<Sample>> = edges.iter().enumerate().map(|(i, e)| sample_edge(&e.shape, i)).collect::<FResult<_>>()?;
    if rest.is_empty() {
        return err("Select a path to pattern along.");
    }
    let mut chain = rest.remove(0);
    let tol = 1e-6;
    // Orient the first edge towards the next one when possible.
    if let Some(next) = rest.first()
        && let (Some(s), Some(n0), Some(n1)) = (chain.first().map(|s| s.p), next.first().map(|s| s.p), next.last().map(|s| s.p))
        && (s.distance(n0) < tol || s.distance(n1) < tol)
    {
        chain = chain.into_iter().rev().map(Sample::reversed).collect();
    }
    while !rest.is_empty() {
        let end = chain.last().map_or(DVec3::ZERO, |s| s.p);
        let start = chain.first().map_or(DVec3::ZERO, |s| s.p);
        let Some((i, how)) = rest.iter().enumerate().find_map(|(i, s)| {
            let (a, b) = (s.first()?.p, s.last()?.p);
            if a.distance(end) < tol {
                Some((i, 0))
            } else if b.distance(end) < tol {
                Some((i, 1))
            } else if b.distance(start) < tol {
                Some((i, 2))
            } else if a.distance(start) < tol {
                Some((i, 3))
            } else {
                None
            }
        }) else {
            return crate::regen::eval::err_at(&["edges"], "Edges do not form a continuous path.");
        };
        let s = rest.remove(i);
        let mut s = if how % 2 == 1 { s.into_iter().rev().map(Sample::reversed).collect() } else { s };
        match how {
            0 => chain.extend(s.into_iter().skip(1)),
            1 => chain.extend(s.into_iter().skip(1)),
            2 => {
                s.pop();
                s.extend(chain);
                chain = s;
            }
            _ => {
                s.pop();
                s.extend(chain);
                chain = s;
            }
        }
    }
    if chain.len() < 2 {
        return crate::regen::eval::err_at(&["edges"], "Edges do not form a continuous path.");
    }
    Ok(Path::new(chain, edges.iter().map(|e| e.shape.clone()).collect()))
}

/// Tight box of what a pattern copies (parts, faces, or the selected
/// features' bodies and faces).
fn seed_box(ev: &EvalCtx) -> Option<(DVec3, DVec3)> {
    let mut shapes: Vec<Shape> = Vec::new();
    match ev.enum_("patternType") {
        "FACE" => shapes.extend(ev.resolve_faces(ev.query("faces")).into_iter().filter_map(|(bi, fi)| ev.ctx.bodies[bi].shape.sub_shape(ShapeType::Face, fi).ok())),
        "FEATURE" => {
            let feats: Vec<FeatureId> = ev.query("instanceFunction").iter().filter_map(|r| if let Reference::Feature(f) = r { Some(*f) } else { None }).collect();
            for b in &ev.ctx.bodies {
                if feats.contains(&b.id.feature) {
                    shapes.push(b.shape.clone());
                } else {
                    shapes.extend(b.faces.iter().enumerate().filter(|(_, n)| n.creator().is_some_and(|c| feats.contains(&c))).filter_map(|(i, _)| b.shape.sub_shape(ShapeType::Face, i).ok()));
                }
            }
        }
        _ => shapes.extend(ev.resolve_bodies(ev.query("entities")).into_iter().map(|i| ev.ctx.bodies[i].shape.clone())),
    }
    let boxes: Vec<k::BoundingBox> = shapes.iter().filter_map(|s| s.bounding_box(true).ok()).collect();
    let first = boxes.first()?;
    Some(boxes.iter().fold((first.min, first.max), |(lo, hi), b| (lo.min(b.min), hi.max(b.max))))
}

/// `TOLERANCE.zeroLength` (meters).
const ZERO_LENGTH: f64 = 1e-8;

fn curve_instances(ev: &EvalCtx) -> FResult<(Indexed, Option<&'static str>)> {
    let edges = resolve_curves(ev, ev.query("edges"))?;
    if edges.is_empty() {
        return crate::regen::eval::err_at(&["edges"], "Select a path to pattern along.");
    }
    let orient = ev.enum_("orientationType").to_string();
    // curvePattern.fs checks the faces before building the path.
    if orient == "LOCK_FACES" && ev.query("lockedFaces").is_empty() {
        return crate::regen::eval::err_at(&["lockedFaces"], "Select face to be normal to.");
    }
    let mut path = chain_path(&edges).or_else(|_| crate::regen::eval::err_at(&["edges"], "Edges do not form a continuous path."))?;
    let len = path.length();
    let n = ev.integer("instanceCount")?.max(1);
    let closed = path.pts.first().zip(path.pts.last()).is_some_and(|(a, b)| a.distance(*b) < 1e-6);
    // path.fs: the path starts at the end nearer the seed (a closed one at
    // its point nearest the seed); curvePattern.fs's info when that start
    // isn't in the seed's box.
    let mut info = None;
    if let Some((lo, hi)) = seed_box(ev) {
        let c = (lo + hi) * 0.5;
        if closed {
            let i = path.pts.iter().enumerate().min_by(|a, b| a.1.distance(c).total_cmp(&b.1.distance(c))).map_or(0, |(i, _)| i);
            if i > 0 && i + 1 < path.pts.len() {
                let all = path.samples();
                let mut pts = all[i..all.len() - 1].to_vec();
                pts.extend_from_slice(&all[..=i]);
                path = Path::new(pts, path.edges.clone());
            }
        } else if path.pts.last().is_some_and(|e| e.distance(c) < path.pts[0].distance(c)) {
            path = Path::new(path.samples().into_iter().rev().map(Sample::reversed).collect(), path.edges.clone());
        }
        let tol = 1e-9 + (hi - lo).length() * 1e-9;
        let start = path.pts[0];
        let inside = start.cmpge(lo - DVec3::splat(tol)).all() && start.cmple(hi + DVec3::splat(tol)).all();
        if !inside && n > 1 {
            info = Some(if closed { "For best results ensure that the path and pattern seed are touching." } else { "For best results ensure that the path start point and pattern seed are touching." });
        }
    }
    let spacing = if ev.is("spacingType", "DISTANCE") {
        let d = ev.length("distance")?;
        // curvePattern.fs: evPathLength. A closed path keeps a gap of d back
        // to the start, and instance i sits at path parameter d·i / (L − d)
        // of the whole path (L for an open one), so 25 mm × 3 on a 100 mm
        // circle lands at 120° / 240° (live L45) but 10 mm × 3 at 40° / 80°.
        let room = if closed { len - d } else { len };
        let need = d * if closed { n as f64 } else { (n - 1) as f64 };
        if n > 1 && room - need < -ZERO_LENGTH {
            return crate::regen::eval::err_at(&["distance"], "Cannot create a curve pattern when the entered distance is larger than the path length.");
        }
        if room > 0.0 { d / room * len } else { 0.0 }
    } else if closed {
        len / n as f64
    } else if n > 1 {
        len / (n - 1) as f64
    } else {
        0.0
    };
    // Normal to face: each instance's frame is (curve tangent, the faces' normal
    // made perpendicular to it), mapped from the frame at the seed.
    let faces: Vec<k::Shape> = if orient == "LOCK_FACES" {
        let f: Vec<k::Shape> = ev.resolve_faces(ev.query("lockedFaces")).into_iter().filter_map(|(bi, fi)| ev.ctx.bodies[bi].shape.sub_shape(ShapeType::Face, fi).ok()).collect();
        if f.is_empty() {
            return crate::regen::eval::err_at(&["lockedFaces"], "Select face to be normal to.");
        }
        f
    } else {
        Vec::new()
    };
    let frame = |p: DVec3, t: DVec3| -> FResult<glam::DMat3> {
        let n = faces
            .iter()
            .filter_map(|f| f.project_point(p).ok().map(|pr| (f, pr)))
            .min_by(|a, b| a.1.distance.total_cmp(&b.1.distance))
            .and_then(|(f, pr)| f.normal_at_uv(pr.u, pr.v).ok())
            .ok_or_else(|| fe("Could not find the faces' normal along the path"))?;
        let x = t.normalize();
        let z = (n - x * n.dot(x)).try_normalize().ok_or_else(|| fe("The faces' normal is along the path"))?;
        Ok(glam::DMat3::from_cols(x, z.cross(x), z))
    };
    let (p0, t0) = path.at(0.0);
    let f0 = if faces.is_empty() { None } else { Some(frame(p0, t0)?) };
    let pn = path.plane_normal();
    let frames = if pn.is_none() { path.frames() } else { Vec::new() };
    let mut out = Vec::new();
    for i in 1..n {
        let (p, t) = path.at(spacing * i as f64);
        let m = if orient == "KEEP_ORIENTATION" {
            DMat4::from_translation(p - p0)
        } else if let Some(f0) = f0 {
            let r = frame(p, t)? * f0.transpose();
            DMat4::from_translation(p) * DMat4::from_mat3(r) * DMat4::from_translation(-p0)
        } else {
            let rot = match pn {
                Some(nrm) => {
                    let a = t0.cross(t).dot(nrm).atan2(t0.dot(t));
                    DQuat::from_axis_angle(nrm, a)
                }
                None => path.frame_at(&frames, spacing * i as f64) * path.frame_at(&frames, 0.0).inverse(),
            };
            DMat4::from_translation(p) * DMat4::from_quat(rot) * DMat4::from_translation(-p0)
        };
        out.push(((i, 0), Instance { code: code2(i, 0), t: k::Transform::Matrix(m) }));
    }
    Ok((out, info))
}

// ------------------------------------------------------------------ entry points

/// The instances left after skipping. With Skip instances on, also the
/// points to toggle them (linearPattern.fs `TOGGLE_POINTS` manipulator):
/// the seed's bounding-box centre (patternUtils.fs `getStartPoint`) moved by
/// each instance, the seed's own point first and not toggleable.
fn toggle_points(ev: &mut EvalCtx, all: &[((i64, i64), Instance)], skip: &BTreeSet<(i64, i64)>) -> Vec<Instance> {
    if ev.bool("skipInstances")
        && let Some((lo, hi)) = seed_box(ev)
    {
        let c = (lo + hi) / 2.0;
        ev.toggle_points.push(crate::display::TogglePoint { pos: c.to_array(), index: (0, 0), seed: true, selected: false });
        for (index, inst) in all {
            let pos = inst.t.matrix().transform_point3(c).to_array();
            ev.toggle_points.push(crate::display::TogglePoint { pos, index: *index, seed: false, selected: skip.contains(index) });
        }
    }
    all.iter().filter(|(i, _)| !skip.contains(i)).map(|(_, inst)| inst.clone()).collect()
}

/// Both linear directions set and parallel (linearPattern.fs reports it).
fn parallel_directions(ev: &EvalCtx) -> bool {
    if !ev.bool("hasSecondDir") {
        return false;
    }
    let dir = |id: &str| ev.query(id).first().and_then(|r| ev.resolve_direction(r));
    dir("directionOne").zip(dir("directionTwo")).is_some_and(|(a, b)| a.normalize().cross(b.normalize()).length() < 1e-9)
}

pub fn linear_pattern(ev: &mut EvalCtx) -> FResult<()> {
    check_seeds(ev, "pattern")?;
    let all = linear_instances(ev)?;
    let two = ev.bool("hasSecondDir");
    let (n1, n2) = (ev.integer("instanceCount")?.max(1), if two { ev.integer("instanceCountTwo")?.max(1) } else { 1 });
    let (c1, c2) = (ev.bool("isCentered"), two && ev.bool("isCenteredTwo"));
    let skip = skipped(ev, true)?;
    skip_info(ev, &skip, (n1, c1), (n2, c2));
    if parallel_directions(ev) {
        ev.infos.push("Parallel directions selected for first and second direction.".into());
    }
    let inst = toggle_points(ev, &all, &skip);
    run_pattern(ev, inst)
}

pub fn circular_pattern(ev: &mut EvalCtx) -> FResult<()> {
    check_seeds(ev, "pattern")?;
    let all = circular_instances(ev)?;
    let (n, centered) = (ev.integer("instanceCount")?.max(1), ev.bool("isCentered"));
    let skip = skipped(ev, false)?;
    skip_info(ev, &skip, (n, centered), (1, false));
    let inst = toggle_points(ev, &all, &skip);
    run_pattern(ev, inst)
}

pub fn curve_pattern(ev: &mut EvalCtx) -> FResult<()> {
    check_seeds(ev, "pattern")?;
    let (all, info) = curve_instances(ev)?;
    ev.infos.extend(info.map(String::from));
    let n = ev.integer("instanceCount")?.max(1);
    let skip = skipped(ev, false)?;
    skip_info(ev, &skip, (n, false), (1, false));
    let inst = toggle_points(ev, &all, &skip);
    run_pattern(ev, inst)
}

pub fn mirror(ev: &mut EvalCtx) -> FResult<()> {
    check_seeds(ev, "mirror")?;
    let Some(r) = ev.query("mirrorPlane").first() else { return crate::regen::eval::err_at(&["mirrorPlane"], "Select a mirror plane.") };
    let Some(frame) = ev.resolve_plane(r) else { return crate::regen::eval::err_at(&["mirrorPlane"], "Select a mirror plane.") };
    run_pattern(ev, vec![Instance { code: 1, t: k::Transform::Mirror(kernel_plane(&frame)) }])
}

/// Onshape checks what is patterned before the direction / axis / plane:
/// an empty dialog says "Select parts to pattern." (or mirror).
fn check_seeds(ev: &EvalCtx, verb: &str) -> FResult<()> {
    match ev.enum_("patternType") {
        "FEATURE" if ev.query("instanceFunction").is_empty() => crate::regen::eval::err_at(&["instanceFunction"], format!("Select features to {verb}.")),
        "FEATURE" => Ok(()),
        "FACE" if ev.query("faces").is_empty() => crate::regen::eval::err_at(&["faces"], format!("Select faces to {verb}.")),
        "FACE" => Ok(()),
        _ if ev.query("entities").is_empty() => crate::regen::eval::err_at(&["entities"], format!("Select parts to {verb}.")),
        _ => Ok(()),
    }
}

/// "mirror" for Mirror, else "pattern" (Onshape's error texts).
fn verb(ev: &EvalCtx) -> &'static str {
    if ev.features.iter().any(|f| f.id == ev.feature && f.type_id == "mirror") { "mirror" } else { "pattern" }
}

fn run_pattern(ev: &mut EvalCtx, instances: Vec<Instance>) -> FResult<()> {
    let before = tracing().then(|| solid_volumes(ev));
    trace(ev, format!("{} instances, {} pattern", instances.len(), ev.enum_("patternType")));
    let r = run_pattern_paths(ev, instances);
    if let Some(before) = before {
        for (id, name, after) in solid_volumes(ev) {
            let was = before.iter().find(|(b, ..)| *b == id).map(|(.., v)| *v);
            trace(ev, format!("part {name:?}: {} -> {:.6} mm³ ({})", was.map_or("new".into(), |v| format!("{:.6}", v * 1e9)), after * 1e9, was.map_or(String::new(), |v| format!("{:+.6}", (after - v) * 1e9))));
        }
        if let Err(e) = &r {
            trace(ev, format!("failed: {}", e.message));
        }
    }
    r
}

fn run_pattern_paths(ev: &mut EvalCtx, instances: Vec<Instance>) -> FResult<()> {
    match ev.enum_("patternType") {
        "FEATURE" => feature_pattern(ev, &instances),
        "FACE" => {
            let groups = by_body(ev.resolve_faces(ev.query("faces")));
            if groups.is_empty() {
                let verb = verb(ev);
                return crate::regen::eval::err_at(&["faces"], format!("Select faces to {verb}."));
            }
            if instances.is_empty() {
                return Ok(());
            }
            // Live L43: faces from two parts.
            if groups.len() > 1 {
                return err("Failed to create pattern, check input.");
            }
            let groups: Vec<(BodyId, Vec<usize>)> = groups.into_iter().map(|(bi, fs)| (ev.ctx.bodies[bi].id.clone(), fs)).collect();
            // Onshape's PATTERN_FACE_FAILED / MIRROR_FACE_FAILED: the reason isn't shown.
            let failed = if verb(ev) == "mirror" { "Failed to create face mirror, check input." } else { "Failed to create pattern, check input." };
            for (id, fs) in groups {
                let Err(e) = pattern_faces(ev, &id, &fs, &instances, true, None) else {
                    if copies_touch(ev, &id)? {
                        trace(ev, "face pattern: copies touch the part where no edge joins them");
                        return err(failed);
                    }
                    continue;
                };
                if e.message == "Cancelled" {
                    return Err(e);
                }
                // The copies it couldn't make, drawn dark red (live cv-face-off: the face instance off the block).
                if ev.error_shapes.is_empty()
                    && let Some(bi) = index_of_body(ev, &id)
                {
                    let body = ev.ctx.bodies[bi].clone();
                    ev.error_shapes = failed_instances(&[], &body, &fs, &instances);
                }
                if e.message == NOT_ON_BODY {
                    return Err(e);
                }
                log::debug!("face pattern: {}", e.message);
                trace(ev, format!("face pattern failed: {}", e.message));
                return err(failed);
            }
            Ok(())
        }
        _ => part_pattern(ev, &instances),
    }
}

/// A face pattern's copies touching the part's faces where no edge joins them (live mistake-linear-pattern-face-boss:
/// a boss copied its diameter along, the two cylinders touching along a line between the vertices their ends' circles
/// share): a non-manifold part, which live refuses. Faces with no vertex in common closer than the tolerance, or two
/// vertices in common and no edge, the point half way between them on both.
fn copies_touch(ev: &EvalCtx, body_id: &BodyId) -> FResult<bool> {
    use rayon::prelude::*;
    const TOL: f64 = 1e-7;
    let Some(bi) = index_of_body(ev, body_id) else { return Ok(false) };
    let b = &ev.ctx.bodies[bi];
    let faces = b.shape.faces();
    let copies: Vec<usize> = (0..faces.len()).filter(|&i| b.faces.get(i).and_then(|n| n.creator()) == Some(ev.feature)).collect();
    if copies.is_empty() {
        return Ok(false);
    }
    let edged: BTreeSet<(usize, usize)> = b.shape.ancestor_map(ShapeType::Edge, ShapeType::Face)?.to_vecs().iter().flat_map(|fs| fs.iter().flat_map(|&x| fs.iter().map(move |&y| (x as usize, y as usize)))).collect();
    let mut face_vertices = vec![BTreeSet::new(); faces.len()];
    for (v, fs) in b.shape.ancestor_map(ShapeType::Vertex, ShapeType::Face)?.to_vecs().iter().enumerate() {
        for &f in fs {
            if let Some(set) = face_vertices.get_mut(f as usize) {
                set.insert(v);
            }
        }
    }
    let point = |v: usize| b.shape.sub_shape(ShapeType::Vertex, v).and_then(|s| s.vertex_point()).ok();
    let boxes: Vec<Option<k::BoundingBox>> = faces.iter().map(|f| f.bounding_box(false).ok()).collect();
    let apart = |a: &k::BoundingBox, c: &k::BoundingBox| (a.min - TOL).cmpgt(c.max + TOL).any() || (c.min - TOL).cmpgt(a.max + TOL).any();
    let mut unshared = Vec::new();
    for &i in &copies {
        for j in 0..faces.len() {
            if i == j || (j < i && copies.contains(&j)) || edged.contains(&(i, j)) {
                continue;
            }
            let (Some(a), Some(c)) = (&boxes[i], &boxes[j]) else { continue };
            if apart(a, c) {
                continue;
            }
            let common: Vec<usize> = face_vertices[i].intersection(&face_vertices[j]).copied().collect();
            let touch = match common.as_slice() {
                [] => {
                    unshared.push((i, j));
                    false
                }
                [_] => false,
                vs => vs.iter().enumerate().any(|(n, &v)| {
                    vs[n + 1..].iter().any(|&w| {
                        let (Some(p), Some(q)) = (point(v), point(w)) else { return false };
                        let m = (p + q) / 2.0;
                        faces[i].contains_point(m, TOL).unwrap_or(false) && faces[j].contains_point(m, TOL).unwrap_or(false)
                    })
                }),
            };
            if touch {
                return Ok(true);
            }
        }
    }
    // Faces with no vertex in common take an exact distance each (~2 ms), so in parallel (c2-config-parts-pulleys'
    // Circular pattern: 46 pairs, 90 ms one by one).
    let legacy = k::kernel_legacy();
    Ok(unshared.par_iter().any(|&(i, j)| k::with_kernel_legacy(legacy.clone(), || k::distance(&faces[i], &faces[j]).is_ok_and(|d| d.distance < TOL))))
}

// ------------------------------------------------------------------ part pattern

fn transform_connector(c: &Connector, t: &k::Transform) -> (DVec3, DVec3, DVec3) {
    let m = t.matrix();
    (m.transform_point3(c.origin), m.transform_vector3(c.x).normalize(), m.transform_vector3(c.z).normalize())
}

/// Copy bodies (and connectors) for each instance; returns the copies.
/// Each copy is the body moved (located, sharing its geometry and mesh;
/// a mirror shares one mirrored copy), also for instances that go into a
/// boolean: OCCT intersects congruent pairs of instances once (patch 0001),
/// and the fins ×1000 regenerate faster than with deep copies (9.3 s against
/// 10.5 for the pattern, same 4004 faces).
fn copy_bodies(ev: &EvalCtx, bodies: &[usize], instances: &[Instance]) -> FResult<Vec<(usize, usize, BodyKind, NamedShape)>> {
    let mut out = Vec::new();
    for (ii, inst) in instances.iter().enumerate() {
        if ev.cancelled() {
            return err("Cancelled");
        }
        for (bj, &bi) in bodies.iter().enumerate() {
            let b = &ev.ctx.bodies[bi];
            let res = k::transform(&b.shape, &inst.t, false).map_err(kerr("Failed to create pattern, check input."))?;
            let names = copy_names(ev, &b.faces, &res, inst.code);
            if tracing() {
                trace(ev, format!("instance {ii}: copy of {:?}, {:.6} mm³, {} faces", b.id, res.shape.volume().unwrap_or(f64::NAN) * 1e9, res.shape.faces().len()));
            }
            out.push((ii, bj, b.kind, NamedShape::new(res.shape, names)));
        }
    }
    Ok(out)
}

fn pattern_connectors(ev: &mut EvalCtx, refs: &[Reference], instances: &[Instance]) {
    let conns: Vec<Connector> = refs.iter().filter(|r| matches!(r, Reference::MateConnector { .. })).filter_map(|r| ev.resolve_connector(r)).collect();
    let nc = conns.len() as u32;
    for (ii, inst) in instances.iter().enumerate() {
        for (cj, c) in conns.iter().enumerate() {
            let (origin, x, z) = transform_connector(c, &inst.t);
            ev.ctx.connectors.push(Connector { reference: Reference::MateConnector { feature: ev.feature, index: ii as u32 * nc + cj as u32 }, name: c.name.clone(), origin, x, z });
        }
    }
}

fn part_pattern(ev: &mut EvalCtx, instances: &[Instance]) -> FResult<()> {
    let refs = ev.query("entities");
    let bodies: Vec<usize> = ev.resolve_bodies(refs);
    let has_conn = refs.iter().any(|r| matches!(r, Reference::MateConnector { .. }));
    if bodies.is_empty() && !has_conn {
        return crate::regen::eval::err_at(&["entities"], "Select parts to pattern.");
    }
    if instances.is_empty() {
        return seeds_into_scope(ev, &bodies);
    }
    let op = ev.enum_("operationType").to_string();
    let copies = copy_bodies(ev, &bodies, instances)?;
    pattern_connectors(ev, refs, instances);
    if op == "NEW" || copies.iter().all(|c| c.2 != BodyKind::Solid) {
        // An Add joins a surface's copies to the surfaces they touch of its merge scope and the seeds (live
        // c2-surf-workshop-singularities' Mirror 3: the mirrored sheet and its seed one 2-face sheet, behaviours 11-18).
        let join_to: Vec<BodyId> = if op == "ADD" {
            let scope = if ev.bool("defaultScope") { (0..ev.ctx.bodies.len()).collect() } else { ev.resolve_bodies(ev.query("booleanScope")) };
            scope.into_iter().chain(bodies.iter().copied()).filter(|&i| ev.ctx.bodies[i].kind == BodyKind::Surface).map(|i| ev.ctx.bodies[i].id.clone()).collect()
        } else {
            Vec::new()
        };
        // Live (qa5 P1-13): the instances keep the seed's colour.
        let nb = bodies.len().max(1);
        for (ii, bj, kind, ns) in copies {
            if kind == BodyKind::Surface && !join_to.is_empty() {
                let scope: Vec<usize> = (0..ev.ctx.bodies.len()).filter(|&i| ev.ctx.bodies[i].kind == BodyKind::Surface && (join_to.contains(&ev.ctx.bodies[i].id) || ev.ctx.bodies[i].id.feature == ev.feature)).collect();
                if scope.iter().any(|&i| k::distance(&ev.ctx.bodies[i].shape, &ns.shape).is_ok_and(|d| d.distance < 1e-6)) {
                    super::bshared::join_surface(ev, ns, scope)?;
                    continue;
                }
            }
            let color = ev.ctx.bodies[bodies[bj]].color;
            let id = BodyId { feature: ev.feature, index: (ii * nb + bj) as u32 };
            ev.ctx.part_source.insert(id.clone(), (ev.ctx.bodies[bodies[bj]].id.clone(), false));
            push_body_colored(ev, id, kind, ns.shape, ns.names.faces, color);
        }
        return Ok(());
    }
    let mut tools: Vec<NamedShape> = copies.into_iter().filter(|c| c.2 == BodyKind::Solid).map(|c| c.3).collect();
    let scope = super::extrude::scope(ev);
    // std subfeatureToolsTargets: the seeds are tools too, so an Add merges the seeds that meet the merge scope into it
    // with the copies (asm-scissor-lift's Mirror 6: two blocks and their mirrors into the base); studios saved before
    // keep their seeds apart (ScopeRule 16).
    let scope = match scope {
        Some(sc) if op == "ADD" && !ev.ctx.legacy_pattern_seeds => {
            // A seed in the scope too (Merge with all): a tool, so it joins the parts it stands on even where no copy
            // meets them (pattern_perf's Part ×200: the seed rib on the block).
            let seeds: Vec<usize> = bodies.iter().copied().filter(|&i| ev.ctx.bodies[i].kind == BodyKind::Solid).collect();
            let targets: Vec<BodyId> = sc.iter().map(|&i| ev.ctx.bodies[i].id.clone()).collect();
            let target_bodies: Vec<Arc<Body>> = sc.iter().filter(|i| !seeds.contains(i)).map(|&i| ev.ctx.bodies[i].clone()).collect();
            let joining: Vec<Arc<Body>> = seeds.iter().map(|&i| ev.ctx.bodies[i].clone()).filter(|s| !crate::regen::eval::touching(&target_bodies, std::slice::from_ref(&s.shape), true).is_empty()).collect();
            remove_bodies(ev, &joining.iter().map(|b| b.id.clone()).collect::<Vec<_>>());
            tools.extend(joining.iter().map(|b| body_named(b)));
            Some(targets.iter().filter_map(|id| index_of_body(ev, id)).collect())
        }
        s => s,
    };
    // A Remove's or an Intersect's seeds too, used up with the copies (dx's 1dc32b Circular pattern 6: live's pocket
    // where the seed was, Sketch 10 on its floor); not a Mirror's (std patternUtils: its seed only joins an Add); kept
    // in studios saved before (ScopeRule 17).
    // The merge scope less the seeds (Merge with all on a pattern of the only part: live mistake-linear-pattern-remove-own-part
    // "No merge scope selected.").
    let scope = if (op == "REMOVE" || op == "INTERSECT") && !ev.ctx.legacy_remove_seeds && verb(ev) == "pattern" {
        let seeds: Vec<Arc<Body>> = bodies.iter().copied().filter(|&i| ev.ctx.bodies[i].kind == BodyKind::Solid).map(|i| ev.ctx.bodies[i].clone()).collect();
        let targets: Option<Vec<BodyId>> = scope.as_ref().map(|sc| sc.iter().filter(|i| !bodies.contains(i)).map(|&i| ev.ctx.bodies[i].id.clone()).collect());
        remove_bodies(ev, &seeds.iter().map(|b| b.id.clone()).collect::<Vec<_>>());
        tools.extend(seeds.iter().map(|b| body_named(b)));
        targets.map(|ts| ts.iter().filter_map(|id| index_of_body(ev, id)).collect())
    } else {
        scope
    };
    // std (subfeatureToolsTargets): an Add with nothing in its merge scope unions the instances with the seed.
    let scope = if op == "ADD" && scope.is_none() { Some(bodies.iter().copied().filter(|&i| ev.ctx.bodies[i].kind == BodyKind::Solid).collect()) } else { scope };
    // Live lp-dist0 / cp-angle0: an Add that changes nothing draws its instances dark red.
    let shapes: Vec<Shape> = if op == "ADD" { tools.iter().map(|t| t.shape.clone()).collect() } else { Vec::new() };
    let n = ev.infos.len();
    ev.apply_operation(tools, &op, scope, BodyKind::Solid)?;
    if ev.infos[n..].iter().any(|i| i == crate::regen::eval::NO_GEOMETRY_CHANGE) {
        ev.error_shapes = shapes;
    }
    Ok(())
}

/// A pattern of one: std's booleans still take the seeds as tools into the merge scope's other parts
/// (subfeatureToolsTargets), so an Add joins a seed to the parts it meets (c2-extension-spring's Linear pattern 2).
fn seeds_into_scope(ev: &mut EvalCtx, bodies: &[usize]) -> FResult<()> {
    let op = ev.enum_("operationType").to_string();
    let seeds: Vec<usize> = bodies.iter().copied().filter(|&i| ev.ctx.bodies[i].kind == BodyKind::Solid).collect();
    if op == "NEW" || seeds.is_empty() {
        return Ok(());
    }
    let targets: Vec<BodyId> = super::extrude::scope(ev).unwrap_or_default().into_iter().filter(|i| !seeds.contains(i)).map(|i| ev.ctx.bodies[i].id.clone()).collect();
    let mut seeds: Vec<Arc<Body>> = seeds.iter().map(|&i| ev.ctx.bodies[i].clone()).collect();
    // An Add leaves a seed apart from the scope as it is.
    if op == "ADD" {
        let target_bodies: Vec<Arc<Body>> = targets.iter().filter_map(|id| index_of_body(ev, id)).map(|i| ev.ctx.bodies[i].clone()).collect();
        seeds.retain(|s| !crate::regen::eval::touching(&target_bodies, std::slice::from_ref(&s.shape), true).is_empty());
        if seeds.is_empty() {
            return Ok(());
        }
    }
    let seed_ids: Vec<BodyId> = seeds.iter().map(|b| b.id.clone()).collect();
    remove_bodies(ev, &seed_ids);
    let scope: Vec<usize> = targets.iter().filter_map(|id| index_of_body(ev, id)).collect();
    ev.apply_operation(seeds.iter().map(|b| body_named(b)).collect(), &op, Some(scope), BodyKind::Solid)
}

// ------------------------------------------------------------------ face / feature pattern

/// A tool solid built from faces of a body.
struct FaceTool {
    shape: Shape,
    names: Vec<Name>,
    add: bool,
    caps: usize,
}

fn faces_tool(ev: &EvalCtx, body: &Body, faces: &[usize], face_pattern: bool) -> FResult<FaceTool> {
    let sel: BTreeSet<u32> = faces.iter().map(|f| *f as u32).collect();
    let face_shapes: Vec<Shape> = faces.iter().map(|f| body.shape.sub_shape(ShapeType::Face, *f)).collect::<Result<_, _>>()?;
    let ef = body.shape.edge_faces()?;
    let boundary: Vec<Shape> = ef
        .iter()
        .enumerate()
        .filter(|(_, fs)| fs.iter().any(|f| sel.contains(f)) && fs.iter().any(|f| !sel.contains(f)))
        .filter_map(|(ei, _)| body.shape.sub_shape(ShapeType::Edge, ei).ok())
        .collect();
    let mut caps: Vec<Shape> = Vec::new();
    if !boundary.is_empty() {
        for w in k::edges_to_wires(&Shape::compound(&boundary), 1e-6)? {
            // Where the loop lies on a curved face beside it (a slot through a tube's wall; a pulley's tooth groove,
            // its rim's cylinder and the chamfers at its ends), the cap lies on that face's surface: the faces beside
            // the loop, most edges first, the first that takes it.
            let beside = || {
                let mut count: Vec<(u32, usize)> = Vec::new();
                let mut lone = false;
                for e in w.edges() {
                    let Some(f) = body.shape.index_of(&e, ShapeType::Edge).and_then(|ei| ef.get(ei)?.iter().find(|f| !sel.contains(f)).copied()) else {
                        lone = true;
                        continue;
                    };
                    match count.iter_mut().find(|(g, _)| *g == f) {
                        Some((_, n)) => *n += 1,
                        None => count.push((f, 1)),
                    }
                }
                // (One face all round: its cap as the wire gives it. Several only for a Face pattern: a Feature pattern
                // whose faces can't be capped so is made instance by instance, and the sketches on those instances'
                // faces keep their names (qa's faces-pattern-slots, Ok in 0.4.57).)
                if let ([(f, _)], false) = (count.as_slice(), lone) {
                    return body.shape.sub_shape(ShapeType::Face, *f as usize).ok().and_then(|on| k::make_face_on(&on, &w).ok());
                }
                if !face_pattern {
                    return None;
                }
                count.sort_by_key(|&(f, n)| (std::cmp::Reverse(n), f));
                count.into_iter().find_map(|(f, _)| {
                    let on = body.shape.sub_shape(ShapeType::Face, f as usize).ok()?;
                    // (A rim running clockwise on a periodic surface gives the face everything but the pocket: the wire the
                    // other way round.)
                    [Some(w.clone()), w.reversed().ok()].into_iter().flatten().find_map(|w| k::make_face_on(&on, &w).ok().filter(|c| c.is_valid()))
                })
            };
            let cap = k::make_face_from_wire(&w, true).or_else(|e| beside().ok_or(e)).map_err(|e| {
                trace(ev, format!("face tool: no cap on a boundary loop of {} edges ({e})", w.edges().len()));
                fe("Failed to create pattern, check input.")
            })?;
            caps.push(cap);
        }
    }
    let mut inputs = face_shapes.clone();
    inputs.extend(caps.iter().cloned());
    let sewn = k::sew(&inputs, 1e-6, true).map_err(kerr("Failed to create pattern, check input."))?;
    // Separate closed pieces (a Hole at several points) make one tool.
    let solid = match sewn.shape.count(ShapeType::Solid) {
        0 => {
            trace(ev, format!("face tool: {} faces and {} caps sew into no solid ({} shells)", face_shapes.len(), caps.len(), sewn.shape.count(ShapeType::Shell)));
            return err("Failed to create pattern, check input.");
        }
        1 => sewn.shape.solids().into_iter().next().ok_or_else(|| fe("Failed to create pattern, check input."))?,
        _ => Shape::compound(&sewn.shape.solids()),
    };
    // Faces that close round no volume (two coincident faces): nothing to add or cut, and a cut by such tools spent
    // seconds in OCCT for an empty part (FACE-PATTERN-30-CUT-SLOW).
    let extent = solid.bounding_box(false).map(|b| b.diagonal()).unwrap_or(0.0);
    if solid.volume().map_or(true, |v| v.abs() <= 1e-9 * extent.powi(3)) {
        trace(ev, "face tool: no volume");
        return err("Failed to create pattern, check input.");
    }
    // Names: selected faces keep their names, caps are new.
    let mut names: Vec<Option<Name>> = vec![None; solid.count(ShapeType::Face)];
    for r in &sewn.history.records {
        if r.input_kind == ShapeType::Face && r.output_kind == ShapeType::Face && matches!(r.relation, k::Relation::Modified | k::Relation::Kept) {
            let Some(out_face) = sewn.shape.sub_shape(ShapeType::Face, r.output_index as usize).ok() else { continue };
            let Some(j) = solid.index_of(&out_face, ShapeType::Face) else { continue };
            let n = match faces.get(r.arg as usize) {
                Some(fi) => body.faces[*fi].clone(),
                None => Arc::new(TopoName::face(ev.feature, Role::New(r.arg - faces.len() as u32))),
            };
            names[j].get_or_insert(n);
        }
    }
    // Geometric fallback for faces without history.
    let all_inputs: Vec<(Shape, Name)> = face_shapes
        .iter()
        .zip(faces)
        .map(|(s, fi)| (s.clone(), body.faces[*fi].clone()))
        .chain(caps.iter().enumerate().map(|(c, s)| (s.clone(), Arc::new(TopoName::face(ev.feature, Role::New(c as u32))))))
        .collect();
    let names: Vec<Name> = solid
        .faces()
        .iter()
        .enumerate()
        .map(|(j, f)| {
            names[j].clone().unwrap_or_else(|| {
                let c = f.centroid().unwrap_or(DVec3::ZERO);
                all_inputs.iter().min_by(|a, b| a.0.centroid().unwrap_or(DVec3::ZERO).distance(c).total_cmp(&b.0.centroid().unwrap_or(DVec3::ZERO).distance(c))).map(|x| x.1.clone()).unwrap_or_else(|| Arc::new(TopoName::face(ev.feature, Role::New(999))))
            })
        })
        .collect();
    // Boss or pocket: probe just outside the body at the first face.
    let f0 = &face_shapes[0];
    let p = point_on_face(f0).ok_or_else(|| fe("Failed to create pattern, check input."))?;
    let (_, n) = face_normal_near(f0, p).ok_or_else(|| fe("Failed to create pattern, check input."))?;
    let size = solid.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0);
    let q = p + n.normalize() * (size * 1e-4).max(1e-7);
    let add = match solid.classify_point(q, 1e-9)? {
        k::PointClass::Inside => false,
        k::PointClass::Outside => true,
        _ => return err("Failed to create pattern, check input."),
    };
    Ok(FaceTool { shape: solid, names, add, caps: caps.len() })
}

/// `strict` (Face pattern / mirror): an instance off the part fails (live
/// L42/L43); a Feature pattern leaves such instances out. (FeatureScript's
/// opPattern of a solid's faces too.) `adds`: whether the features that made the faces add (or remove), where known.
pub fn pattern_faces(ev: &mut EvalCtx, body_id: &BodyId, faces: &[usize], instances: &[Instance], strict: bool, adds: Option<bool>) -> FResult<()> {
    let Some(bi) = index_of_body(ev, body_id) else { return Ok(()) };
    let body = ev.ctx.bodies[bi].clone();
    let t0 = std::time::Instant::now();
    // The copies stitched in where they land inside faces the pattern keeps (Parasolid's face pattern copies the faces:
    // motor-mount-jack's slots through a tube 5 ms in live; tools and a cut took 158 ms).
    if stitch_copies(ev, bi, &body, faces, instances) {
        trace(ev, format!("{} faces of {body_id:?} copied and stitched in (no Boolean)", faces.len()));
        if crate::regen::display::perf_enabled() {
            log::info!(target: "perf", "pattern_faces × {}: stitched {:.1} ms", instances.len(), t0.elapsed().as_secs_f64() * 1e3);
        }
        return Ok(());
    }
    let tool = faces_tool(ev, &body, faces, strict)?;
    // A groove all round a part (or a rib all round a bore): its two loops' caps close the slice inside the faces, not
    // what the features took (or added), and its copies would change nothing.
    if tool.caps > 1 && adds.is_some_and(|a| a != tool.add) {
        trace(ev, "face tool: on the far side of the faces");
        return err("Failed to create pattern, check input.");
    }
    let t_tool = t0.elapsed();
    let mut tools: Vec<NamedShape> = Vec::new();
    for inst in instances {
        if ev.cancelled() {
            return err("Cancelled");
        }
        // Moved, not copied (see copy_bodies).
        let res = k::transform(&tool.shape, &inst.t, false).map_err(kerr("Failed to create pattern, check input."))?;
        let names = copy_names(ev, &tool.names, &res, inst.code);
        tools.push(NamedShape::new(res.shape, names));
    }
    let t_copies = t0.elapsed();
    if tracing() {
        trace(ev, format!("face tool of {} faces of {body_id:?}: {:.6} mm³, {} faces, {}", faces.len(), tool.shape.volume().unwrap_or(f64::NAN) * 1e9, tool.shape.faces().len(), if tool.add { "added" } else { "removed" }));
        trace_tools(ev, &body.shape, &tools.iter().map(|t| t.shape.clone()).collect::<Vec<_>>(), tool.add);
    }
    let r = apply_tools(ev, body_id, tools, tool.add, strict);
    if crate::regen::display::perf_enabled() {
        log::info!(target: "perf", "pattern_faces × {}: tool {:.1} ms, copies + names {:.1} ms, apply {:.1} ms", instances.len(), t_tool.as_secs_f64() * 1e3, (t_copies - t_tool).as_secs_f64() * 1e3, (t0.elapsed() - t_copies).as_secs_f64() * 1e3);
    }
    r
}

/// A face pattern without a Boolean ([`k::stitch_face_copies`]): the part's faces keep their names, each copy of a
/// face its tool copy's (`Role::Copy`, as the cut's or fuse's). False where it doesn't apply.
fn stitch_copies(ev: &mut EvalCtx, bi: usize, body: &Body, faces: &[usize], instances: &[Instance]) -> bool {
    let walls: Vec<Shape> = faces.iter().filter_map(|&f| body.shape.sub_shape(ShapeType::Face, f).ok()).collect();
    if walls.len() != faces.len() || instances.is_empty() {
        return false;
    }
    let ts: Vec<k::Transform> = instances.iter().map(|i| i.t).collect();
    let (shape, codes) = match k::stitch_face_copies(&body.shape, &walls, &ts) {
        Ok(r) => r,
        Err(e) => {
            log::debug!("face pattern: the cut ({e})");
            return false;
        }
    };
    let names: Option<Vec<Name>> = codes
        .iter()
        .map(|&c| {
            if c >= 0 {
                return body.faces.get(c as usize).cloned();
            }
            let c = (-c - 1) as usize;
            let (i, j) = (c / faces.len(), c % faces.len());
            Some(Arc::new(TopoName::face(ev.feature, Role::Copy { instance: instances.get(i)?.code, of: body.faces.get(faces[j])?.clone() })))
        })
        .collect();
    let Some(names) = names else { return false };
    ev.replace_body(bi, shape, names);
    true
}

/// Fuse (boss) or cut (pocket) instance tools into the parts they touch.
fn apply_tools(ev: &mut EvalCtx, seed: &BodyId, tools: Vec<NamedShape>, add: bool, strict: bool) -> FResult<()> {
    if let Some(bi) = index_of_body(ev, seed) {
        let seed_box = ev.ctx.bodies[bi].shape.bounding_box(false).ok();
        let off = |t: &NamedShape| match (&seed_box, t.shape.bounding_box(false)) {
            (Some(a), Ok(b)) => !boxes_meet(a, &b, 1e-7),
            _ => false,
        };
        // Live L42: a face pattern fails on any instance off the part; L40:
        // a Feature pattern skips one and fails when all are off, asking for
        // Reapply features (live "qa5 bracket" †; std patternUtils).
        if strict && tools.iter().any(off) {
            // Live mi-face-off: the copies off the part drawn dark red where they'd be.
            ev.error_shapes = tools.iter().filter(|t| off(t)).map(|t| t.shape.clone()).collect();
            return err(NOT_ON_BODY);
        }
        if !tools.is_empty() && tools.iter().all(off) {
            // The copies it couldn't make, drawn red where they'd be (live workflow 07: a see-through red boss).
            ev.error_shapes = tools.iter().map(|t| t.shape.clone()).collect();
            return crate::regen::eval::err_at(&["fullFeaturePattern"], SWITCH_TO_PER_INSTANCE);
        }
    }
    if add {
        let Some(bi) = index_of_body(ev, seed) else { return Ok(()) };
        let seed_shape = ev.ctx.bodies[bi].shape.clone();
        // Instances whose boxes meet the part go into one fuse (one that
        // turns out not to touch comes out of it as a separate solid, i.e. a
        // new part, as below); an exact distance per instance cost 11 s for
        // ×1000.
        let seed_box = seed_shape.bounding_box(false).ok();
        let near = |t: &NamedShape| match (&seed_box, t.shape.bounding_box(false)) {
            (Some(a), Ok(b)) => boxes_meet(a, &b, 1e-7),
            _ => true,
        };
        // Copies off the part are skipped (live oracle_p1 CV1: 3 of 4 bosses,
        // one part; CP2); all off failed above.
        let mut touch: Vec<NamedShape> = tools.into_iter().filter(near).collect();
        // Parasolid's face pattern grows a copy whose footprint hangs over
        // the part's edge down to the part (live oracle_p1 LP2, CP2).
        let grown: Vec<NamedShape> = touch.iter().filter_map(|t| overhang_growth(&seed_shape, t)).collect();
        touch.extend(grown);
        if !touch.is_empty() {
            ev.boolean_into_with(&[bi], touch, k::BooleanOp::Fuse, &EvalCtx::many_tools_options())?;
        }
        return Ok(());
    }
    // Onshape's face pattern only changes the body the faces are on: the
    // copies of a hole on Part 1 never cut a part overlapping it (qa4 F12).
    let Some(bi) = index_of_body(ev, seed) else { return Ok(()) };
    // (Its copies' faces lie on the part's own faces: the glued cut, checked.)
    let opts = k::BooleanOptions { glue: k::Glue::InsideChecked, ..EvalCtx::many_tools_options() };
    ev.boolean_into_with(&[bi], tools, k::BooleanOp::Cut, &opts)
}

/// The growth of a face pattern copy `tool` (a boss) whose footprint on the
/// part hangs over its edge: Parasolid extends the copy's faces down to the
/// part, so the overhanging part of the footprint runs down until it meets
/// the part (live oracle_p1 LP2: three Ø6 bosses straddling the front face
/// of a 60 × 40 × 20 block grow their outer halves down to its bottom, +3 ×
/// 14.14 mm² × 20; CP2). The footprint swept down to the part's far side,
/// less the part, the pieces touching the footprint (none when it rests on
/// the part); faces named after the copy's nearest.
fn overhang_growth(body: &Shape, tool: &NamedShape) -> Option<NamedShape> {
    // The exact box: one padded by the tolerance put the column's bottom
    // 0.05 µm under the part's, too far to merge with it (LP2 24 faces).
    let bb = body.bounding_box(true).ok()?;
    let reach = (bb.max - bb.min).length() * 2.0;
    let tol = reach * 1e-9;
    let contains = |a: &k::BoundingBox, b: &k::BoundingBox| a.min.x <= b.min.x + tol && a.min.y <= b.min.y + tol && a.min.z <= b.min.z + tol && b.max.x <= a.max.x + tol && b.max.y <= a.max.y + tol && b.max.z <= a.max.z + tol;
    // Planar faces with their outward normals: the face's orientation, not
    // the plane's frame (a mirrored copy's frames are left-handed: its top
    // face read as facing down onto the original boss's top, and grew a
    // column the part's depth, qa FEATURE-MIRROR-COPY-FULL-DEPTH).
    let outward = |f: &Shape| -> Option<(k::Plane, DVec3)> {
        let p = f.face_plane().ok().flatten()?;
        let n = f.normal_at_point(f.centroid().ok()?).ok()?.normalize();
        Some((p, n))
    };
    // The part's planar faces; each one's outward normal only once a tool face lies in its plane (a centroid and a
    // projection per face of the part were most of a feature mirror's time, clamp-hms).
    let supports: Vec<(Shape, k::Plane, std::cell::OnceCell<Option<DVec3>>)> = body.faces().into_iter().filter_map(|f| Some((f.clone(), f.face_plane().ok().flatten()?, std::cell::OnceCell::new()))).collect();
    let mut grown: Vec<Shape> = Vec::new();
    for f in tool.shape.faces() {
        let Some((tp, d)) = outward(&f) else { continue };
        // A footprint: lying on a planar face of the part, facing it.
        let on: Vec<&Shape> = supports
            .iter()
            .filter(|(s, bp, bn)| {
                bp.normal.normalize_or_zero().dot(d).abs() > 1.0 - 1e-9
                    && (tp.origin - bp.origin).dot(d).abs() <= tol
                    && bn.get_or_init(|| outward(s).map(|x| x.1)).is_some_and(|n| n.dot(d) < -1.0 + 1e-9)
            })
            .map(|(s, _, _)| s)
            .collect();
        if on.is_empty() {
            continue;
        }
        let Ok(fb) = f.bounding_box(false) else { continue };
        if on.iter().any(|s| s.bounding_box(false).is_ok_and(|b| contains(&b, &fb))) {
            continue;
        }
        // Down to the part's far side along `d` (its bottom), no further.
        let corners = [bb.min.x, bb.max.x].into_iter().flat_map(|x| [bb.min.y, bb.max.y].into_iter().flat_map(move |y| [bb.min.z, bb.max.z].into_iter().map(move |z| DVec3::new(x, y, z))));
        let depth = corners.map(|c| (c - tp.origin).dot(d)).fold(0.0, f64::max);
        if depth <= tol {
            continue;
        }
        // Swept up from the far side, as the boss is, so its side lies on the
        // boss's surface with the same axis and merges with it (unify).
        let Ok(prism) = k::extrude_between(&f, d * depth, DVec3::ZERO, 0.0) else { continue };
        let Ok(column) = k::cut(&prism.shape, body) else { continue };
        let column = column.shape;
        for piece in column.solids() {
            let touches = piece.vertices().iter().filter_map(|v| v.vertex_point().ok()).any(|p| (p - tp.origin).dot(d).abs() <= tol * 1e3);
            if touches {
                grown.push(piece);
            }
        }
    }
    if grown.is_empty() {
        return None;
    }
    let shape = if grown.len() == 1 { grown.remove(0) } else { Shape::compound(&grown) };
    let faces = tool.shape.faces();
    let names = shape
        .faces()
        .iter()
        .map(|g| {
            let c = g.centroid().unwrap_or(DVec3::ZERO);
            faces.iter().zip(&tool.names.faces).min_by(|a, b| a.0.centroid().unwrap_or(DVec3::ZERO).distance(c).total_cmp(&b.0.centroid().unwrap_or(DVec3::ZERO).distance(c))).map(|x| x.1.clone()).unwrap_or_else(|| tool.names.faces[0].clone())
        })
        .collect();
    Some(NamedShape::new(shape, names))
}

/// Whether two boxes meet (within `tol`).
fn boxes_meet(a: &k::BoundingBox, b: &k::BoundingBox, tol: f64) -> bool {
    a.min.x <= b.max.x + tol && b.min.x <= a.max.x + tol && a.min.y <= b.max.y + tol && b.min.y <= a.max.y + tol && a.min.z <= b.max.z + tol && b.min.z <= a.max.z + tol
}

fn feature_pattern(ev: &mut EvalCtx, instances: &[Instance]) -> FResult<()> {
    let mut feats: Vec<FeatureId> = ev.query("instanceFunction").iter().filter_map(|r| if let Reference::Feature(f) = r { Some(*f) } else { None }).collect();
    if feats.is_empty() {
        let verb = verb(ev);
        return crate::regen::eval::err_at(&["instanceFunction"], format!("Select features to {verb}."));
    }
    // Feature-list order (not selection order).
    let order = |f: &FeatureId| ev.features.iter().position(|x| x.id == *f).unwrap_or(usize::MAX);
    feats.sort_by_key(order);
    feats.dedup();
    if instances.is_empty() {
        return Ok(());
    }
    let before = ev.ctx.clone();
    let warnings_before = ev.warnings.len();
    let (sketches, feats): (Vec<FeatureId>, Vec<FeatureId>) = feats.into_iter().partition(|f| ev.features.iter().any(|x| x.id == *f && x.type_id == "sketch"));
    if ev.bool("fullFeaturePattern") && !sketches.is_empty() {
        ev.infos.push(SKETCH_REAPPLY_INFO.into());
    }
    // Live L41: a patterned sketch is copied to every instance (its wire /
    // sheet bodies), with or without Reapply; no part is made.
    copy_sketches(ev, &sketches, instances);
    if feats.is_empty() {
        return Ok(());
    }
    // With Reapply, patternUtils.fs re-runs the features and reports their
    // failure as is (no fallback to the geometry).
    if ev.bool("fullFeaturePattern") {
        trace(ev, "re-applying the features (Reapply features)");
        // A copy's Boolean refusing a non-manifold part is the pattern's failure (live mistake-linear-pattern-feature-boss-reapply).
        if let Err(e) = reapply_features(ev, &feats, instances) {
            // patternUtils.fs counts each feature that ran at an instance, a sketch too: with one, none of the others running is
            // no error (live ue470-width-30: a cut of the face it takes away, that face gone at the copy).
            if e.message == NONE_RAN && !sketches.is_empty() {
                return Ok(());
            }
            return if e.message.contains("non-manifold") { err_at(&["instanceFunction"], NONE_RAN) } else { Err(e) };
        }
        return manifold_kept(ev, &feats, &before);
    }
    trace(ev, "geometry of the features (face / part patterns)");
    // A copy on the seed (360° apart, Equal spacing off) is no pattern (live circular-pattern-feature-boss-reapply-ok s10).
    if instances.iter().any(|i| i.t.matrix().abs_diff_eq(DMat4::IDENTITY, 1e-9)) {
        return err(NONE_RAN);
    }
    let made = match geometric_feature_pattern(ev, &feats, instances) {
        Ok(()) => Ok(()),
        // Onshape's own failure (live G45): no re-apply.
        // Live L40: every instance off the part fails too.
        Err(e) if e.message == SWITCH_TO_PER_INSTANCE || e.message == NO_GEOMETRY_FROM_FEATURES || e.message == NOT_ON_BODY || ev.cancelled() => Err(e),
        // Faces our face pattern can't make a tool of (Parasolid's can):
        // the same instances by re-applying the features.
        Err(e) => {
            trace(ev, format!("geometry failed ({}): re-applying the features", e.message));
            ev.ctx = before.clone();
            ev.warnings.truncate(warnings_before);
            match reapply_features(ev, &feats, instances) {
                Ok(()) => Ok(()),
                Err(_) => Err(e),
            }
        }
    };
    made.and_then(|()| manifold_kept(ev, &feats, &before))
}

/// Live (ps79 mistake-linear-pattern-feature-boss-reapply): bosses patterned to touch each other along a line, with
/// or without Reapply, fail rather than leave a part non-manifold.
fn manifold_kept(ev: &EvalCtx, feats: &[FeatureId], before: &crate::regen::context::Context) -> FResult<()> {
    let add = |f: &FeatureId| matches!(ev.features.iter().find(|x| x.id == *f).and_then(|x| x.params.get("operationType")), Some(crate::params::ParamValue::Enum(o)) if o == "ADD");
    if !feats.iter().any(add) {
        return Ok(());
    }
    let changed = ev.ctx.bodies.untracked().iter().filter(|b| b.kind == BodyKind::Solid && !before.bodies.untracked().iter().any(|x| Arc::ptr_eq(x, b)));
    for b in changed {
        let old: BTreeSet<&Name> = before.bodies.untracked().iter().find(|x| x.id == b.id).map(|x| x.faces.iter().collect()).unwrap_or_default();
        // Reapply reds Features to pattern; the geometry's failure reds no field and asks for Reapply (live
        // mistake-linear-pattern-feature-boss-no-reapply s10, s14).
        if pinched(b, &old) {
            return if ev.bool("fullFeaturePattern") { err_at(&["instanceFunction"], NONE_RAN) } else { err(SWITCH_TO_PER_INSTANCE) };
        }
    }
    Ok(())
}

/// Whether a face of `body` not among `old` touches another along a line with no edge there: two faces sharing
/// vertices but no edge, the point between two of those vertices on both (OCCT's fuse of bosses touching along a line).
fn pinched(body: &Body, old: &BTreeSet<&Name>) -> bool {
    let (Ok(vf), Ok(ef)) = (body.shape.vertex_faces(), body.shape.edge_faces()) else { return false };
    let new = |f: u32| body.faces.get(f as usize).is_none_or(|n| !old.contains(n));
    let edged: BTreeSet<(u32, u32)> = ef.iter().filter_map(|fs| match fs[..] {
        [a, b] => Some((a.min(b), a.max(b))),
        _ => None,
    }).collect();
    let mut shared: std::collections::BTreeMap<(u32, u32), Vec<usize>> = std::collections::BTreeMap::new();
    for (v, fs) in vf.iter().enumerate() {
        for (i, &a) in fs.iter().enumerate() {
            for &b in &fs[i + 1..] {
                let pair = (a.min(b), a.max(b));
                if a != b && (new(a) || new(b)) && !edged.contains(&pair) {
                    shared.entry(pair).or_default().push(v);
                }
            }
        }
    }
    let point = |v: usize| body.shape.sub_shape(ShapeType::Vertex, v).ok().and_then(|x| x.vertex_point().ok());
    let on = |f: u32, p: DVec3| body.shape.sub_shape(ShapeType::Face, f as usize).ok().and_then(|x| x.project_point(p).ok()).is_some_and(|x| x.distance < 1e-7);
    shared.iter().filter(|(_, vs)| vs.len() >= 2).any(|(&(a, b), vs)| {
        let (Some(p), Some(q)) = (point(vs[0]), point(vs[1])) else { return false };
        let mid = (p + q) * 0.5;
        on(a, mid) && on(b, mid)
    })
}

/// Copies of `sketches` moved to each instance, under ids of their own.
fn copy_sketches(ev: &mut EvalCtx, sketches: &[FeatureId], instances: &[Instance]) {
    for inst in instances {
        let m = inst.t.matrix();
        for f in sketches {
            let Some(src) = ev.ctx.sketches.iter().find(|s| s.feature == *f).cloned() else { continue };
            let id = FeatureId(mix(&[ev.feature.0, f.0, inst.code as u64]) | (1 << 62));
            ev.ctx.sketches.push(Arc::new(SketchResult { feature: id, ..transformed_sketch(&src, &m) }));
            ev.ctx.sketch_copies.push((ev.feature, id));
        }
    }
}

/// Feature pattern through geometry (face / part patterns of what each
/// feature created).
fn geometric_feature_pattern(ev: &mut EvalCtx, feats: &[FeatureId], instances: &[Instance]) -> FResult<()> {
    // Re-applied by an outer pattern (its instance in `xform`): the seeds' geometry is where they made it, so each copy
    // goes on by the outer instance too (asm-pattern-std 36b90f's Linear pattern 6 re-applies Linear pattern 5).
    let moved: Vec<Instance> = ev.xform.map(|x| instances.iter().map(|i| Instance { code: i.code, t: k::Transform::Matrix(i.t.matrix() * x) }).collect()).unwrap_or_default();
    let instances = if ev.xform.is_some() { &moved[..] } else { instances };
    let touching = touching_features(ev, feats);
    let mut patterned: Vec<FeatureId> = Vec::new();
    for &f in feats {
        let mut found = false;
        // Bodies created by the feature: copied as new parts.
        let created: Vec<usize> = (0..ev.ctx.bodies.len()).filter(|i| ev.ctx.bodies[*i].id.feature == f).collect();
        if !created.is_empty() {
            found = true;
            let copies = copy_bodies(ev, &created, instances)?;
            let nb = created.len();
            for (ii, bj, kind, ns) in copies {
                let index = (f.0 as u32 & 0xFFF).wrapping_mul(1 << 20).wrapping_add((ii * nb + bj) as u32);
                let color = ev.ctx.bodies[created[bj]].color;
                ev.ctx.part_source.insert(BodyId { feature: ev.feature, index }, (ev.ctx.bodies[created[bj]].id.clone(), false));
                push_body_colored(ev, BodyId { feature: ev.feature, index }, kind, ns.shape, ns.names.faces, color);
            }
        }
        // Faces the feature left on other bodies, with those of the features
        // whose faces touch them (patternUtils.fs: one face pattern of every
        // face the features created; a boss raised by a second Extrude).
        if patterned.contains(&f) {
            continue;
        }
        let group: Vec<FeatureId> = touching.iter().find(|g| g.contains(&f)).cloned().unwrap_or_else(|| vec![f]);
        patterned.extend(&group);
        let (tools, from_tools) = boolean_tool_faces(ev, &group);
        // Faces on a part a picked feature made went with its copy (live mi54-feature-fillet: Extrude 1 and its
        // Fillet 1 mirror as one Part 2, the fillet not mirrored again onto Part 1).
        let on_copied = |b: &crate::regen::context::Body| b.faces.iter().any(|n| n.creator().is_some_and(|c| group.contains(&c)));
        found |= ev.ctx.bodies.iter().any(|b| feats.contains(&b.id.feature) && on_copied(b));
        let groups: Vec<(BodyId, Vec<usize>)> = ev
            .ctx
            .bodies
            .iter()
            .filter(|b| !feats.contains(&b.id.feature) && b.id.feature != ev.feature && !tools.contains(&b.id))
            .filter_map(|b| {
                let fs: Vec<usize> = b.faces.iter().enumerate().filter(|(_, n)| n.creator().is_some_and(|c| group.contains(&c)) || from_tools.contains(n.root())).map(|(i, _)| i).collect();
                (!fs.is_empty()).then(|| (b.id.clone(), fs))
            })
            .collect();
        // (A seed tool keeps only new bodies: c2-sm-rocker's Mirror 3 of two mirrors re-ran their face patterns, 230 ms.)
        if ev.tool_only {
            continue;
        }
        if let [inst] = instances
            && !groups.is_empty()
            && groups.iter().all(|(id, fs)| index_of_body(ev, id).is_some_and(|bi| cap_stays_in_its_plane(&ev.ctx.bodies[bi], fs, inst)))
        {
            found = true;
            continue;
        }
        let targets: Vec<usize> = groups.iter().filter_map(|(id, _)| index_of_body(ev, id)).collect();
        // Each seed re-run once (a mirror of mirrors re-runs the inner ones, each its own seeds).
        let seeds: Vec<(FeatureId, Shape)> = if groups.is_empty() { Vec::new() } else { group.iter().filter_map(|&g| seed_tool(ev, g).map(|t| (g, t))).collect() };
        let tools: Vec<Shape> = seeds.iter().map(|(_, t)| t.clone()).collect();
        if let Some((id, fs)) = groups.first()
            && let Some(bi) = index_of_body(ev, id)
            && seeds.iter().any(|(g, t)| copies_fail(ev, *g, t, &targets, instances))
        {
            let body = ev.ctx.bodies[bi].clone();
            ev.error_shapes = failed_instances(&tools, &body, fs, instances);
            return crate::regen::eval::err_at(&["fullFeaturePattern"], SWITCH_TO_PER_INSTANCE);
        }
        // Whether the features only add, or only remove.
        let ops: BTreeSet<&str> = group.iter().filter_map(|g| match ev.features.iter().find(|x| x.id == *g)?.params.get("operationType") {
            Some(crate::params::ParamValue::Enum(o)) => Some(o.as_str()),
            _ => None,
        }).collect();
        let adds = [("ADD", true), ("REMOVE", false)].into_iter().find(|(o, _)| ops.len() == 1 && ops.contains(o)).map(|x| x.1);
        for (id, fs) in groups {
            found = true;
            // Live "psb flush wall" W1: a wall flush with the part (the
            // feature owns only its caps across the pattern direction) fails
            // from 3 instances; with 2 the copy moves the cap (Parasolid).
            if let Some(bi) = index_of_body(ev, &id)
                && let Some(step) = flush_caps_step(&ev.ctx.bodies[bi], &fs, instances)
            {
                let body = ev.ctx.bodies[bi].clone();
                if instances.len() > 1 {
                    ev.error_shapes = failed_instances(&tools, &body, &fs, instances);
                    return crate::regen::eval::err_at(&["fullFeaturePattern"], SWITCH_TO_PER_INSTANCE);
                }
                if super::direct::move_caps(ev, bi, &fs, step).is_err() {
                    ev.error_shapes = failed_instances(&tools, &body, &fs, instances);
                    return crate::regen::eval::err_at(&["fullFeaturePattern"], SWITCH_TO_PER_INSTANCE);
                }
                continue;
            }
            let merged = index_of_body(ev, &id).and_then(|bi| (!tools.is_empty()).then(|| tools.iter().flat_map(|t| merged_faces(t, &ev.ctx.bodies[bi], &fs)).collect::<BTreeSet<usize>>().into_iter().collect::<Vec<usize>>()));
            if let Some(bi) = index_of_body(ev, &id)
                && face_pattern_fails(&ev.ctx.bodies[bi], &fs, instances, merged.as_deref())
            {
                let body = ev.ctx.bodies[bi].clone();
                ev.error_shapes = failed_instances(&tools, &body, &fs, instances);
                return crate::regen::eval::err_at(&["fullFeaturePattern"], SWITCH_TO_PER_INSTANCE);
            }
            pattern_faces(ev, &id, &fs, instances, false, adds)?;
        }
        if !found {
            return crate::regen::eval::err_at(&["instanceFunction"], NO_GEOMETRY_FROM_FEATURES);
        }
    }
    // The patterned Hole features' holes at each instance, still theirs (live: the ×4 pattern's callout "4X Ø6 THRU").
    let seeds: Vec<crate::regen::context::HoleRecord> = ev.ctx.holes.iter().filter(|h| feats.contains(&h.feature)).cloned().collect();
    for inst in instances {
        let m = inst.t.matrix();
        for h in &seeds {
            ev.ctx.holes.push(crate::regen::context::HoleRecord { start: m.transform_point3(h.start), dir: m.transform_vector3(h.dir).normalize_or_zero(), pattern: Some(ev.feature), ..h.clone() });
        }
    }
    Ok(())
}

/// What Onshape shows for a face pattern it can't make (live "lp wall over"
/// 2256–2262, the user's shot of 2026-10-23): a ghost of every instance, the
/// seed's whole tool body moved there, plus the part's faces the seed merged
/// into (a coplanar face of the part running on into the tool is the
/// feature's face too in Parasolid: the user's flush side) moved likewise.
fn failed_instances(tools: &[Shape], body: &Body, fs: &[usize], instances: &[Instance]) -> Vec<Shape> {
    let mut ghost: Vec<Shape> = Vec::new();
    if tools.is_empty() {
        ghost.extend(fs.iter().filter_map(|&i| body.shape.sub_shape(ShapeType::Face, i).ok()));
    }
    for tool in tools {
        ghost.extend(merged_faces(tool, body, fs).into_iter().filter_map(|i| body.shape.sub_shape(ShapeType::Face, i).ok()));
        ghost.push(tool.clone());
    }
    let seed = Shape::compound(&ghost);
    // Moved, not copied: the ghosts share the seed's geometry and mesh.
    instances.iter().filter_map(|inst| k::transform(&seed, &inst.t, false).ok().map(|r| r.shape)).collect()
}

/// `feats` in groups whose faces on a part share an edge (each feature alone
/// when nothing touches).
fn touching_features(ev: &EvalCtx, feats: &[FeatureId]) -> Vec<Vec<FeatureId>> {
    let mut root: Vec<usize> = (0..feats.len()).collect();
    fn find(root: &mut [usize], mut i: usize) -> usize {
        while root[i] != i {
            root[i] = root[root[i]];
            i = root[i];
        }
        i
    }
    for b in ev.ctx.bodies.iter().filter(|b| !feats.contains(&b.id.feature) && b.id.feature != ev.feature) {
        let owner: Vec<Option<usize>> = b.faces.iter().map(|n| n.creator().and_then(|c| feats.iter().position(|&f| f == c))).collect();
        let first = owner.iter().flatten().next();
        if !owner.iter().flatten().any(|o| Some(o) != first) {
            continue;
        }
        let Ok(ef) = b.shape.edge_faces() else { continue };
        for faces in ef {
            let os: Vec<usize> = faces.iter().filter_map(|&fi| owner.get(fi as usize).copied().flatten()).collect();
            for w in os.windows(2) {
                let (a, c) = (find(&mut root, w[0]), find(&mut root, w[1]));
                root[a] = c;
            }
        }
    }
    let mut groups: Vec<(usize, Vec<FeatureId>)> = Vec::new();
    for (i, &f) in feats.iter().enumerate() {
        let r = find(&mut root, i);
        match groups.iter_mut().find(|g| g.0 == r) {
            Some(g) => g.1.push(f),
            None => groups.push((r, vec![f])),
        }
    }
    groups.into_iter().map(|g| g.1).collect()
}

/// The body's faces (not the feature's own `fs`) that carry on a face of the
/// seed's tool: in the same plane, facing the same way, reaching past it and
/// sharing part of its outline (Parasolid merges them; the merged face is
/// the feature's too). A tool face wholly inside a face of the part (a rib
/// sketched on the block's bottom plane) leaves that face as it was.
fn merged_faces(tool: &Shape, body: &Body, fs: &[usize]) -> Vec<usize> {
    let tol = 1e-7_f64.max(body.shape.bounding_box(false).map(|b| b.diagonal() * 1e-9).unwrap_or(0.0));
    let tool_planes: Vec<(DVec3, DVec3, DVec3, f64, Vec<DVec3>)> = tool
        .faces()
        .iter()
        .filter_map(|t| {
            let k::Surface::Plane(pl) = t.face_surface().ok()? else { return None };
            let c = t.centroid().ok()?;
            // Points along its outline: line midpoints, other edges' ends.
            let outline = t
                .edges()
                .iter()
                .filter_map(|e| e.edge_info().ok())
                .flat_map(|i| match i.curve {
                    k::Curve::Line { .. } => vec![(i.start + i.end) * 0.5],
                    _ => vec![i.start, i.end],
                })
                .collect();
            Some((pl.origin, t.normal_at_point(c).ok()?.normalize_or_zero(), c, t.area().ok()?, outline))
        })
        .collect();
    (0..body.faces.len())
        .filter(|i| !fs.contains(i))
        .filter(|&i| {
            let Ok(face) = body.shape.sub_shape(ShapeType::Face, i) else { return false };
            let Ok(k::Surface::Plane(pl)) = face.face_surface() else { return false };
            // In a tool face's plane at all (its centroid and area only then: most faces aren't).
            let pn = pl.normal.normalize_or_zero();
            if !tool_planes.iter().any(|(o, tn, ..)| tn.dot(pn).abs() > 1.0 - 1e-9 && (*o - pl.origin).dot(pn).abs() < tol) {
                return false;
            }
            let (Ok(c), Ok(area)) = (face.centroid(), face.area()) else { return false };
            let Ok(n) = face.normal_at_point(c) else { return false };
            let n = n.normalize_or_zero();
            let on_edge = |p: &DVec3| k::make_vertex(*p).is_ok_and(|v| face.edges().iter().any(|e| k::distance(e, &v).is_ok_and(|d| d.distance < tol)));
            tool_planes.iter().any(|(o, tn, tc, ta, outline)| {
                tn.dot(n) > 1.0 - 1e-9
                    && (*o - c).dot(n).abs() < tol
                    && area > ta * (1.0 + 1e-6)
                    && k::make_vertex(*tc).and_then(|v| k::distance(&face, &v)).is_ok_and(|d| d.distance < tol)
                    && outline.iter().any(on_edge)
            })
        })
        .collect()
}

/// The solid a feature adds or removes, evaluated as New where it stands.
/// A Boolean subtraction's faces on its targets are its tools' faces there, named after the tools' own: made by the
/// Boolean for a feature pattern (asm-pattern-std 36b90f's Linear pattern 1 repeats Boolean 1's pocket, live). Its kept
/// tools' bodies, and their face names.
fn boolean_tool_faces(ev: &EvalCtx, group: &[FeatureId]) -> (Vec<BodyId>, BTreeSet<TopoName>) {
    let mut bodies = Vec::new();
    let mut names = BTreeSet::new();
    for seed in ev.features.iter().filter(|x| group.contains(&x.id) && x.type_id == "booleanBodies" && x.params.enum_("operationType") == "SUBTRACTION") {
        for i in ev.resolve_bodies(seed.params.query("tools")) {
            let b = &ev.ctx.bodies[i];
            bodies.push(b.id.clone());
            names.extend(b.faces.iter().map(|n| n.root().clone()));
        }
    }
    (bodies, names)
}

fn seed_tool(ev: &EvalCtx, f: FeatureId) -> Option<Shape> {
    let seed = ev.features.iter().find(|x| x.id == f)?;
    if crate::custom::is_custom(&seed.type_id) {
        return None;
    }
    let eval_fn = super::evaluator(&seed.type_id)?;
    let tmp = FeatureId(mix(&[ev.feature.0, f.0, u64::from(u32::MAX)]) | (1 << 62));
    let mut params = crate::regen::eval::expand_query_variables(&seed.params, &ev.ctx).unwrap_or_else(|| seed.params.clone());
    let seed_op = Some(params.enum_("operationType").to_string());
    params.set("operationType", crate::params::ParamValue::Enum("NEW".into()));
    let mut sub = EvalCtx::new(tmp, &seed.name, &params, ev.units, ev.ctx.clone(), ev.outer_vars);
    sub.features = ev.features;
    sub.scratch = true;
    sub.tool_only = true;
    sub.seed_op = seed_op;
    sub.cancel = ev.cancel.clone();
    eval_fn(&mut sub).ok()?;
    let made: Vec<Shape> = sub.ctx.bodies.iter().filter(|b| b.id.feature == tmp).map(|b| b.shape.clone()).collect();
    (!made.is_empty()).then(|| Shape::compound(&made))
}

/// When a feature's faces on a part are only planar caps across a straight
/// pattern direction (its sides merged into the part's faces: a wall flush
/// with the part), the offset that moves those caps by one step (negative:
/// into the part). None otherwise.
fn flush_caps_step(body: &Body, faces: &[usize], instances: &[Instance]) -> Option<f64> {
    // A pure translation (a curve pattern along a straight edge is one too,
    // live "psb (10-24) flush wall follow-up").
    let m = instances.first()?.t.matrix();
    let rigid = glam::DMat3::from_mat4(m);
    if !rigid.abs_diff_eq(glam::DMat3::IDENTITY, 1e-9) {
        return None;
    }
    let v = m.w_axis.truncate();
    let d = v.try_normalize()?;
    let mut step = None;
    for &i in faces {
        let f = body.shape.sub_shape(ShapeType::Face, i).ok()?;
        let k::Surface::Plane(_) = f.face_surface().ok()? else { return None };
        let n = f.normal_at_point(f.centroid().ok()?).ok()?.normalize_or_zero();
        if n.dot(d).abs() < 1.0 - 1e-9 {
            return None;
        }
        // The cap's outward normal: an offset along it by v·n moves it by v
        // (live: a curve pattern into the part moves the end cap in).
        let s = v.dot(n);
        if step.is_some_and(|x: f64| (x - s).abs() > 1e-12) {
            return None;
        }
        step = Some(s);
    }
    step
}

/// Whether a feature left one planar face alone on a part (a cut of a whole side) and the copy moves it within its plane:
/// Ok, with nothing to change (live ue470-split-front: along an edge beside the face, 25 and 10 mm).
fn cap_stays_in_its_plane(body: &Body, faces: &[usize], inst: &Instance) -> bool {
    let m = inst.t.matrix();
    let v = m.w_axis.truncate();
    let ([face], true) = (faces, glam::DMat3::from_mat4(m).abs_diff_eq(glam::DMat3::IDENTITY, 1e-9)) else { return false };
    let Ok(f) = body.shape.sub_shape(ShapeType::Face, *face) else { return false };
    let normal = || f.normal_at_point(f.centroid().ok()?).ok()?.try_normalize();
    f.is_planar() && v.length() > 0.0 && normal().is_some_and(|n| n.dot(v).abs() <= 1e-9 * v.length())
}

/// Onshape's PATTERN_SWITCH_TO_PER_INSTANCE: a feature pattern whose face
/// pattern can't make the instances (patternUtils.fs).
const SWITCH_TO_PER_INSTANCE: &str = "Could not create all instances as entered. Try selecting \"Reapply features\" option.";
/// Onshape's PATTERN_FEATURE_FAILED: no feature ran at any instance.
const NONE_RAN: &str = "Could not pattern selected features.";
/// Onshape's PATTERN_NOT_ON_BODY (live L42/L43).
const NOT_ON_BODY: &str = "Pattern could not be created on the same part.";
/// Onshape's info when a Feature pattern reapplies a sketch (live L40/L41).
const SKETCH_REAPPLY_INFO: &str = "Sketch dimensions and constraints using the Origin or the default planes as reference will not be reapplied. Learn more";
/// Onshape's PATTERN_NO_GEOM_FROM_FEATURES.
const NO_GEOMETRY_FROM_FEATURES: &str = "Selected features do not create any geometry that may be patterned.";

/// Whether Onshape's face pattern (Parasolid's) can't place the feature's
/// faces at the instances, so the Feature pattern fails asking for Reapply
/// features (patternUtils.fs: any failure of the face-based pattern):
/// - the faces merged with faces of the body around them (live G45 and
///   "Pattern face merging": a rib as wide as the block, its sides one face
///   with the block's): they then meet the rest of the body along concave
///   edges (where they stand on it) and convex ones (where the merged faces
///   carry on); a boss meets its part along concave edges only, a pocket
///   along convex ones;
/// - an instance's boundary leaves the surfaces it has to attach to (a hole
///   on the block's corner, its edges on the side planes, patterned along
///   them: qa4 F12).
fn face_pattern_fails(body: &Body, faces: &[usize], instances: &[Instance], merged: Option<&[usize]>) -> bool {
    let sel: BTreeSet<u32> = faces.iter().map(|f| *f as u32).collect();
    let Ok(ef) = body.shape.edge_faces() else { return false };
    let probes: Vec<DMat4> = [instances.first(), instances.last()].into_iter().flatten().map(|i| i.t.matrix()).collect();
    let tol = 1e-7_f64.max(body.shape.bounding_box(false).map(|b| b.diagonal() * 1e-9).unwrap_or(0.0));
    // A face the seed merged into is the feature's too, so the copies carry
    // it along: each must land in the plane of another face of the part,
    // facing the same way, to merge into it (qa5 ADV9: a gusset on the
    // bracket's end mirrored to the other end). Onto its own plane (G45's
    // full-width rib patterned along the block, "lp wall over"'s floor,
    // the fins' sides) or into empty space (the fins' front wall moved
    // back) it can't be placed.
    let merged = merged.filter(|m| !m.is_empty());
    let planes: Vec<(usize, DVec3, DVec3)> = match merged {
        Some(_) => (0..body.faces.len())
            .filter_map(|i| {
                let face = body.shape.sub_shape(ShapeType::Face, i).ok()?;
                let k::Surface::Plane(_) = face.face_surface().ok()? else { return None };
                let c = face.centroid().ok()?;
                Some((i, c, face.normal_at_point(c).ok()?.normalize_or_zero()))
            })
            .collect(),
        None => Vec::new(),
    };
    for &m in merged.unwrap_or_default() {
        let Some(&(_, c, n)) = planes.iter().find(|p| p.0 == m) else { continue };
        let lands = |t: &DMat4| {
            let (c2, n2) = (t.transform_point3(c), t.transform_vector3(n).normalize_or_zero());
            planes.iter().any(|&(i, o, nf)| i != m && nf.dot(n2) > 1.0 - 1e-9 && (o - c2).dot(n2).abs() < tol)
        };
        if !probes.iter().all(lands) {
            return true;
        }
    }
    let (mut convex, mut concave) = (false, false);
    // The part's other faces with their boxes, once (for copies landing on another face).
    let faces_with_boxes: std::cell::OnceCell<Vec<(k::BoundingBox, Shape)>> = std::cell::OnceCell::new();
    for (e, fs) in ef.iter().enumerate() {
        let [a, b] = fs[..] else { continue };
        let (s, o) = match (sel.contains(&a), sel.contains(&b)) {
            (true, false) => (a, b),
            (false, true) => (b, a),
            _ => continue,
        };
        // Merged faces are judged above.
        if merged.is_some_and(|m| m.contains(&(o as usize))) {
            continue;
        }
        // Without the seed's tool, merged faces show as a boss meeting the
        // part along concave edges and its continuations along convex ones.
        if merged.is_none() {
            match edge_convexity(body, e, s as usize, o as usize) {
                1 => convex = true,
                -1 => concave = true,
                _ => {}
            }
            if convex && concave {
                return true;
            }
        }
        // The edge, moved by the instances, still on the other face's surface, or on another face of the part (a hole
        // in a side wall mirrored onto the opposite wall: asm-tvc-mount's Mirror 4).
        let (Ok(edge), Ok(other)) = (body.shape.sub_shape(ShapeType::Edge, e), body.shape.sub_shape(ShapeType::Face, o as usize)) else { continue };
        let Ok(info) = edge.edge_info() else { continue };
        let Ok(mid) = edge.point_at((info.first_param + info.last_param) * 0.5) else { continue };
        // A boss's foot (a concave edge) clear of the other face's own edges must not land just touching them, inside
        // the face: such a copy can't be placed (live's Ø8 boss patterned 6 mm along the block, its copy's foot tangent
        // to the block's side: ev1211-linear-pattern-feature-undo-redo s10, red until Reapply). Clear of them (20° round
        // about the corner, 0.27 mm: circular-pattern-feature-boss-reapply-ok) or hanging over (oracle_p1 LP2) it is.
        // Inside counts the seed's own foot too, under the part: the copy overlapping its seed (the boss 10 mm right of
        // the block's middle, its copy 6 mm on at the side) lands partly where the seed stands.
        if edge_convexity(body, e, s as usize, o as usize) == -1 {
            let rims: Vec<Shape> = ef
                .iter()
                .enumerate()
                .filter(|(i, gs)| *i != e && gs.contains(&o) && !gs.iter().any(|g| sel.contains(g)))
                .filter_map(|(i, _)| body.shape.sub_shape(ShapeType::Edge, i).ok())
                .collect();
            let near = |a: &Shape| rims.iter().any(|r| k::distance(a, r).is_ok_and(|d| d.distance < tol));
            let inside = |a: &Shape| {
                a.edge_info().is_ok_and(|i| {
                    (0..=16).all(|j| {
                        a.point_at(i.first_param + (i.last_param - i.first_param) * j as f64 / 16.0).is_ok_and(|p| {
                            k::make_vertex(p).and_then(|v| k::distance(&other, &v)).is_ok_and(|d| d.distance < tol)
                                || (on_surface(&other, p, tol) && body.shape.classify_point(p, tol).is_ok_and(|c| c == k::PointClass::Inside))
                        })
                    })
                })
            };
            if !near(&edge) && [instances.first(), instances.last()].into_iter().flatten().any(|inst| k::transform(&edge, &inst.t, false).is_ok_and(|m| near(&m.shape) && inside(&m.shape))) {
                return true;
            }
        }
        let on_part = |p: DVec3| {
            let others = faces_with_boxes.get_or_init(|| {
                (0..body.faces.len()).filter(|i| !sel.contains(&(*i as u32))).filter_map(|i| body.shape.sub_shape(ShapeType::Face, i).ok()).filter_map(|f| Some((f.bounding_box(false).ok()?, f))).collect()
            });
            let near = |b: &k::BoundingBox| (b.min - DVec3::splat(tol)).cmple(p).all() && p.cmple(b.max + DVec3::splat(tol)).all();
            others.iter().any(|(b, f)| near(b) && k::make_vertex(p).and_then(|v| k::distance(f, &v)).is_ok_and(|d| d.distance < tol))
        };
        // (A convex edge, a cut's rim, may land in empty space: there the cut removes nothing (qa
        // PATTERN-AFTER-INSERTED-CHAMFER: a hole whose rim a chamfer took, patterned into a shelled tray's cavity: live
        // cuts the floor). A boss's foot there would float.)
        let convex_edge = std::cell::OnceCell::new();
        // Only a sharp edge (a rim) may land on another face: a round's tangent edge there would need the corner it
        // took (live kern M1: a corner fillet mirrored to the far corner, "Could not create all instances as entered").
        let sharp = || edge_convexity(body, e, s as usize, o as usize) != 0;
        let outside = |p: DVec3| {
            *convex_edge.get_or_init(|| edge_convexity(body, e, s as usize, o as usize) == 1) && body.shape.classify_point(p, tol).is_ok_and(|c| c == k::PointClass::Outside)
        };
        if probes.iter().any(|m| {
            let p = m.transform_point3(mid);
            !on_surface(&other, p, tol) && !(sharp() && on_part(p)) && !outside(p)
        }) {
            return true;
        }
    }
    false
}

/// Copies Onshape's face pattern (no Reapply) can't place (live "kern
/// (10-23 22:00) patterns"): cut copies overlapping each other or the seed
/// (R2: radial holes meeting at the cylinder's axis), and added or mirrored copies
/// all off the part (O3's one copy, M2). Some copies off the part are skipped,
/// added (oracle_p1 CV1, CP2) or removed (O1). The seed's tool is the feature
/// evaluated as New where it stands.
fn copies_fail(ev: &EvalCtx, f: FeatureId, tool: &Shape, targets: &[usize], instances: &[Instance]) -> bool {
    let add = matches!(ev.features.iter().find(|x| x.id == f).and_then(|x| x.params.get("operationType")), Some(crate::params::ParamValue::Enum(o)) if o == "ADD");
    let mirror = verb(ev) == "mirror";
    let mut tools = vec![tool.clone()];
    // Moved, not copied: only their boxes are compared.
    tools.extend(instances.iter().filter_map(|inst| k::transform(tool, &inst.t, false).ok().map(|r| r.shape)));
    let size = tool.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0);
    let boxes: Vec<Option<k::BoundingBox>> = tools.iter().map(|t| t.bounding_box(false).ok()).collect();
    // Added copies overlapping the seed are made (ps79 circular-pattern-feature-boss-reapply-ok: bosses 20° apart, live
    // ok before Reapply; ev1211-linear-pattern-feature-undo-redo's 6 mm copy fails for its foot, face_pattern_fails).
    for i in 0..if add { 0 } else { tools.len() } {
        for j in i + 1..tools.len() {
            let (Some(a), Some(b)) = (&boxes[i], &boxes[j]) else { continue };
            // Copies side by side (boxes sharing a face) don't overlap.
            if !boxes_meet(a, b, -size * 1e-6) {
                continue;
            }
            let common = k::boolean(k::BooleanOp::Common, std::slice::from_ref(&tools[i]), std::slice::from_ref(&tools[j]), &k::BooleanOptions::default());
            if common.is_ok_and(|r| r.shape.volume().is_ok_and(|v| v > (size * 1e-4).powi(3))) {
                return true;
            }
        }
    }
    // Off the part: boxes apart (an exact distance per copy costs seconds
    // for ×1000, see apply_tools). Not where the seed's faces merged into the
    // part's (psb's flush wall, live "psb (10-23) flush wall pattern": a wall
    // covering the block's end face, its sides one face with the block's,
    // patterned ×2 is OK).
    let target_boxes: Vec<k::BoundingBox> = targets.iter().filter_map(|&bi| ev.ctx.bodies[bi].shape.bounding_box(false).ok()).collect();
    let copies: Vec<&k::BoundingBox> = boxes[1..].iter().flatten().collect();
    (mirror || (add && !merged_into(ev, f, tool, targets))) && !copies.is_empty() && copies.iter().all(|b| !target_boxes.iter().any(|a| boxes_meet(a, b, 1e-7)))
}

/// Whether a planar face of `tool` lies on a face of the target parts facing
/// the same way and touching it (the two merged into one face; a face resting
/// on the part faces the other way). The feature `f`'s own faces on the part
/// (the seed itself) don't count.
fn merged_into(ev: &EvalCtx, f: FeatureId, tool: &Shape, targets: &[usize]) -> bool {
    let tol = 1e-9;
    tool.faces().iter().any(|tf| {
        let Ok(Some(tp)) = tf.face_plane() else { return false };
        let Some(c) = point_on_face(tf) else { return false };
        let Some((_, tn)) = face_normal_near(tf, c) else { return false };
        targets.iter().any(|&bi| {
            let body = &ev.ctx.bodies[bi];
            body.shape.faces().iter().enumerate().filter(|(i, _)| body.faces.get(*i).is_none_or(|n| n.creator() != Some(f))).any(|(_, bf)| {
                let Ok(Some(bp)) = bf.face_plane() else { return false };
                if tp.normal.normalize().cross(bp.normal.normalize()).length() > 1e-9 || (tp.origin - bp.origin).dot(bp.normal.normalize()).abs() > tol {
                    return false;
                }
                let Some(bc) = point_on_face(bf) else { return false };
                let Some((_, bn)) = face_normal_near(bf, bc) else { return false };
                tn.dot(bn) > 0.0 && k::distance(tf, bf).is_ok_and(|d| d.distance < tol)
            })
        })
    })
}

/// Whether `p` lies on the (unbounded) surface of `face`.
fn on_surface(face: &Shape, p: DVec3, tol: f64) -> bool {
    let off_axis = |o: DVec3, a: DVec3| {
        let a = a.normalize_or_zero();
        let q = p - o;
        (q.dot(a), (q - a * q.dot(a)).length())
    };
    match face.face_surface() {
        Ok(k::Surface::Plane(pl)) => (p - pl.origin).dot(pl.normal.normalize_or_zero()).abs() < tol,
        Ok(k::Surface::Cylinder { origin, axis, radius, .. }) => (off_axis(origin, axis).1 - radius).abs() < tol,
        Ok(k::Surface::Sphere { center, radius, .. }) => ((p - center).length() - radius).abs() < tol,
        Ok(k::Surface::Cone { axis, half_angle, apex, .. }) => {
            let (h, r) = off_axis(apex, axis);
            (r - h.abs() * half_angle.tan()).abs() < tol
        }
        Ok(k::Surface::Torus { center, axis, major_radius, minor_radius }) => {
            let (h, r) = off_axis(center, axis);
            (((r - major_radius).powi(2) + h * h).sqrt() - minor_radius).abs() < tol
        }
        // Other surfaces: on the face itself.
        _ => face.project_point(p).map(|x| x.distance < tol).unwrap_or(false),
    }
}

/// How faces `fa` and `fb` meet along edge `e`: +1 convex, -1 concave, 0
/// tangent: the sign of (n_a × n_b) · t, t the edge's tangent as face `fa`
/// runs it, n the outward normals.
fn edge_convexity(body: &Body, e: usize, fa: usize, fb: usize) -> i32 {
    let (Ok(edge), Ok(a), Ok(b)) = (body.shape.sub_shape(ShapeType::Edge, e), body.shape.sub_shape(ShapeType::Face, fa), body.shape.sub_shape(ShapeType::Face, fb)) else { return 0 };
    // The edge as face `fa` uses it (its orientation in that face: edges are handed out FORWARD since 4e9b054e, which
    // made a through hole's far rim read concave, qa PATTERN-HOLE-NOREAPPLY).
    let Ok(ea) = a.edge_orientation_in(&edge).and_then(|o| edge.oriented(o)) else { return 0 };
    let Ok(info) = ea.edge_info() else { return 0 };
    let t = (info.first_param + info.last_param) * 0.5;
    let (Ok(p), Ok(tan)) = (ea.point_at(t), ea.tangent_at(t)) else { return 0 };
    let (Ok(na), Ok(nb)) = (a.normal_at_point(p), b.normal_at_point(p)) else { return 0 };
    let c = na.normalize_or_zero().cross(nb.normalize_or_zero()).dot(tan);
    if c > 1e-6 {
        1
    } else if c < -1e-6 {
        -1
    } else {
        0
    }
}

// ------------------------------------------------------------------ reapply

/// Stable 32-bit mix (FNV-1a) for derived ids.
fn mix(parts: &[u64]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for p in parts {
        for b in p.to_le_bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    }
    h
}

/// Renames the entities a feature created while being re-applied for one
/// instance: the scratch feature id `tmp` becomes the pattern feature.
struct Renamer {
    tmp: FeatureId,
    seed: FeatureId,
    pattern: FeatureId,
    code: u32,
}

impl Renamer {
    fn contains(&self, n: &TopoName) -> bool {
        match n {
            TopoName::Face { feature, role } => *feature == self.tmp || self.role_contains(role),
            TopoName::Split { parent, by, .. } => *by == self.tmp || self.contains(parent),
            TopoName::Edge { faces, .. } => faces.iter().any(|f| self.contains(f)),
            TopoName::Vertex { faces, .. } => faces.iter().any(|f| self.contains(f)),
            TopoName::Wire { feature, source } => *feature == self.tmp || self.source_contains(source),
            TopoName::Boundary { face, .. } => self.contains(face),
        }
    }
    fn role_contains(&self, r: &Role) -> bool {
        match r {
            Role::Side(s) | Role::Profile(s) => self.source_contains(s),
            Role::CapStart(s) | Role::CapEnd(s) => s.as_ref().is_some_and(|s| self.source_contains(s)),
            Role::Blend(n) | Role::Generated(n) | Role::Offset(n) | Role::Copy { of: n, .. } => self.contains(n),
            Role::New(_) | Role::Datum(_) => false,
        }
    }
    fn source_contains(&self, s: &Source) -> bool {
        matches!(s, Source::Topo(n) if self.contains(n))
    }

    /// The name the seed feature would give: `tmp` replaced by the seed id.
    fn to_seed(&self, n: &Name) -> Name {
        if !self.contains(n) {
            return n.clone();
        }
        Arc::new(match &**n {
            TopoName::Face { feature, role } => TopoName::Face { feature: if *feature == self.tmp { self.seed } else { *feature }, role: self.map_role(role, true) },
            TopoName::Split { parent, by, ordinal } => TopoName::Split { parent: self.to_seed(parent), by: if *by == self.tmp { self.seed } else { *by }, ordinal: *ordinal },
            TopoName::Edge { faces: [a, b], ordinal } => TopoName::edge(self.to_seed(a), self.to_seed(b), *ordinal),
            TopoName::Vertex { faces, ordinal } => TopoName::vertex(faces.iter().map(|f| self.to_seed(f)).collect(), *ordinal),
            TopoName::Wire { feature, source } => TopoName::Wire { feature: if *feature == self.tmp { self.seed } else { *feature }, source: self.map_source(source, true) },
            TopoName::Boundary { face, ordinal } => TopoName::Boundary { face: self.to_seed(face), ordinal: *ordinal },
        })
    }

    /// Final instance name: faces created by `tmp` become
    /// `Copy { instance, of: <seed name> }` of the pattern feature.
    fn rename(&self, n: &Name) -> Name {
        if !self.contains(n) {
            return n.clone();
        }
        Arc::new(match &**n {
            TopoName::Face { feature, role } if *feature == self.tmp => {
                let of = Arc::new(TopoName::Face { feature: self.seed, role: self.map_role(role, true) });
                TopoName::Face { feature: self.pattern, role: Role::Copy { instance: self.code, of } }
            }
            TopoName::Face { feature, role } => TopoName::Face { feature: *feature, role: self.map_role(role, false) },
            TopoName::Split { parent, by, ordinal } => TopoName::Split { parent: self.rename(parent), by: if *by == self.tmp { self.pattern } else { *by }, ordinal: *ordinal },
            TopoName::Edge { faces: [a, b], ordinal } => TopoName::edge(self.rename(a), self.rename(b), *ordinal),
            TopoName::Vertex { faces, ordinal } => TopoName::vertex(faces.iter().map(|f| self.rename(f)).collect(), *ordinal),
            TopoName::Wire { feature, source } => TopoName::Wire { feature: if *feature == self.tmp { self.pattern } else { *feature }, source: self.map_source(source, false) },
            TopoName::Boundary { face, ordinal } => TopoName::Boundary { face: self.rename(face), ordinal: *ordinal },
        })
    }

    fn map_name(&self, n: &Name, seed: bool) -> Name {
        if seed { self.to_seed(n) } else { self.rename(n) }
    }
    fn map_source(&self, s: &Source, seed: bool) -> Source {
        match s {
            Source::Topo(n) => Source::Topo(self.map_name(n, seed)),
            other => other.clone(),
        }
    }
    fn map_role(&self, r: &Role, seed: bool) -> Role {
        match r {
            Role::Side(s) => Role::Side(self.map_source(s, seed)),
            Role::Profile(s) => Role::Profile(self.map_source(s, seed)),
            Role::CapStart(s) => Role::CapStart(s.as_ref().map(|s| self.map_source(s, seed))),
            Role::CapEnd(s) => Role::CapEnd(s.as_ref().map(|s| self.map_source(s, seed))),
            Role::Blend(n) => Role::Blend(self.map_name(n, seed)),
            Role::Generated(n) => Role::Generated(self.map_name(n, seed)),
            Role::Offset(n) => Role::Offset(self.map_name(n, seed)),
            Role::Copy { instance, of } => Role::Copy { instance: *instance, of: self.map_name(of, seed) },
            other => other.clone(),
        }
    }

    fn body_id(&self, id: &BodyId) -> BodyId {
        if id.feature != self.tmp {
            return id.clone();
        }
        let index = (mix(&[self.seed.0, self.code as u64, id.index as u64]) & 0x7FFF_FFFF) as u32 | 0x8000_0000;
        BodyId { feature: self.pattern, index }
    }
}

/// Sketches referenced (directly or through implicit connectors) by a
/// feature's parameters.
fn referenced_sketches(p: &crate::params::ParamValues, out: &mut BTreeSet<FeatureId>) {
    fn of_ref(r: &Reference, out: &mut BTreeSet<FeatureId>) {
        match r {
            Reference::SketchEntity { sketch, .. } | Reference::SketchRegion { sketch, .. } | Reference::Sketch(sketch) => {
                out.insert(*sketch);
            }
            Reference::Implicit { on, .. } => of_ref(on, out),
            _ => {}
        }
    }
    for v in p.0.values() {
        match v {
            crate::params::ParamValue::Query(q) => q.iter().for_each(|r| of_ref(r, out)),
            crate::params::ParamValue::Array(items) => items.iter().for_each(|i| referenced_sketches(i, out)),
            _ => {}
        }
    }
}

/// Sketch moved by an instance transform (frame mapped; 2D data unchanged).
fn transformed_sketch(s: &SketchResult, m: &DMat4) -> SketchResult {
    SketchResult { frame: transform_frame(&s.frame, m), ..s.clone() }
}

/// `params` with each face, edge and vertex reference that `map` names otherwise and the context has, taken by that
/// name: what a feature picked before made, as this pattern instance's copy (std's applyPattern runs an instance's
/// features under its id, so a Draft re-run after its Extrude drafts the instance's boss: live
/// cf-linear-pattern-with-seed-location). None when nothing moves.
pub fn instance_references(ctx: &crate::regen::context::Context, params: &crate::params::ParamValues, map: &dyn Fn(&Name) -> Name) -> Option<crate::params::ParamValues> {
    use crate::params::{ParamValue, ParamValues};
    fn walk(ctx: &crate::regen::context::Context, p: &mut ParamValues, map: &dyn Fn(&Name) -> Name) -> bool {
        let mut moved = false;
        for v in p.0.values_mut() {
            match v {
                ParamValue::Query(q) => {
                    for r in q.iter_mut() {
                        let (n, of): (&TopoName, fn(&Body) -> &Vec<Name>) = match r {
                            Reference::Face(n) => (n, |b| &b.faces),
                            Reference::Edge(n) => (n, |b| &b.edges),
                            Reference::Vertex(n) => (n, |b| &b.vertices),
                            _ => continue,
                        };
                        let m = map(&Arc::new(n.clone()));
                        if *m == *n {
                            continue;
                        }
                        // (Or a face an operation since made of it: the instance's tool merged by the pattern.)
                        fn made_of(x: &TopoName, m: &TopoName) -> bool {
                            x == m || matches!(x, TopoName::Face { role: Role::Generated(inner), .. } if made_of(inner, m))
                        }
                        // (Else the one edge where a face the instance made meets the same face of the part, which each
                        // instance splits anew: a rib's foot.)
                        let foot = || {
                            let (TopoName::Edge { faces: m, .. }, TopoName::Edge { faces: n, .. }) = (&*m, n) else { return None };
                            let at = (0..2).find(|&i| m[i].root() != n[i].root())?;
                            let meets = |x: &TopoName| {
                                matches!(x, TopoName::Edge { faces: x, .. }
                                    if (0..2).any(|i| made_of(&x[i], &m[at]) && x[1 - i].root() == m[1 - at].root()))
                            };
                            let mut found = ctx.bodies.iter().flat_map(|b| of(b)).filter(|x| meets(x));
                            found.next().filter(|_| found.next().is_none())
                        };
                        let Some(x) = ctx.bodies.iter().find_map(|b| of(b).iter().find(|x| made_of(x, &m))).or_else(foot) else { continue };
                        *r = match r {
                            Reference::Face(_) => Reference::Face((**x).clone()),
                            Reference::Edge(_) => Reference::Edge((**x).clone()),
                            _ => Reference::Vertex((**x).clone()),
                        };
                        moved = true;
                    }
                }
                ParamValue::Array(items) => {
                    for i in items.iter_mut() {
                        moved |= walk(ctx, i, map);
                    }
                }
                _ => {}
            }
        }
        moved
    }
    let mut out = params.clone();
    walk(ctx, &mut out, map).then_some(out)
}

/// `n` with what feature `from` made named as made by `to` (a picked feature re-run under a pattern instance's id).
pub fn rebased_name(n: &Name, from: FeatureId, to: FeatureId) -> Name {
    Renamer { tmp: from, seed: to, pattern: to, code: 0 }.to_seed(n)
}

/// A feature re-run as one instance of a feature pattern, transformed by `m` (FeatureScript's FeatureList functions,
/// std applyPattern's per-instance call): `ev` holds its parameters; the sketches it reads are moved while it runs.
/// A sketch is solved again (the variables may have changed) and stands in for the original `id`'s, which is
/// returned for the caller to put back after the instance.
pub fn rerun_instance(ev: &mut EvalCtx, id: FeatureId, type_id: &str, m: Option<DMat4>) -> FResult<Option<Arc<SketchResult>>> {
    let Some(eval_fn) = super::evaluator(type_id) else { return err("A picked feature cannot be re-run") };
    if type_id == "sketch" {
        eval_fn(ev)?;
        let Some(k) = ev.ctx.sketches.iter().rposition(|s| s.feature == ev.feature) else { return err("A picked feature cannot be re-run") };
        let solved = ev.ctx.sketches.remove(k);
        let mut s = (*solved).clone();
        s.feature = id;
        let Some(old) = ev.ctx.sketches.iter_mut().find(|x| x.feature == id) else { return err("A picked feature cannot be re-run") };
        return Ok(Some(std::mem::replace(old, Arc::new(s))));
    }
    let mut moved: Vec<(usize, Arc<SketchResult>)> = Vec::new();
    if let Some(m) = m {
        let mut sk = BTreeSet::new();
        referenced_sketches(ev.params, &mut sk);
        for (k, s) in ev.ctx.sketches.iter_mut().enumerate() {
            if sk.contains(&s.feature) {
                moved.push((k, s.clone()));
                *s = Arc::new(transformed_sketch(s, &m));
            }
        }
        ev.xform = Some(match ev.xform {
            Some(outer) => m * outer,
            None => m,
        });
    }
    let r = eval_fn(ev);
    for (k, s) in moved {
        if let Some(slot) = ev.ctx.sketches.get_mut(k) {
            *slot = s;
        }
    }
    r.map(|()| None)
}

/// Re-run the selected features for every instance (see the module docs).
fn reapply_features(ev: &mut EvalCtx, feats: &[FeatureId], instances: &[Instance]) -> FResult<()> {
    if ev.features.is_empty() {
        return err("The feature list is not available");
    }
    let me = ev.features.iter().position(|f| f.id == ev.feature);
    let mut seeds: Vec<&EffectiveFeature> = Vec::new();
    for f in feats {
        let Some(i) = ev.features.iter().position(|x| x.id == *f) else { return err_at(&["instanceFunction"], "Select features to pattern.") };
        if me.is_some_and(|m| i >= m) {
            return err("Only features before the pattern can be patterned");
        }
        let fd = &ev.features.list()[i];
        if fd.suppressed || fd.type_id == "sketch" {
            continue;
        }
        if super::evaluator(&fd.type_id).is_none() {
            return err(format!("{} can't be re-applied", fd.name));
        }
        seeds.push(fd);
    }
    if seeds.is_empty() {
        return crate::regen::eval::err_at(&["instanceFunction"], "Select features to pattern.");
    }
    // Add / Remove features: each instance's tool is made against the model
    // before the pattern (as New), then all go into one boolean. Linear in
    // the instance count; re-applying into the growing part was quadratic
    // (a ×200 rib pattern took 167 s).
    // (A fillet or chamfer of what an Add before it made, every reference on that: run on each instance's New body before
    // it's added, as live's: c2-rings-loft's copies of Extrude 4 + Chamfer 2, whose chamfered bosses overlap at their
    // tips, each tip chamfered as if alone (live 2513). `None` in `ops`.)
    let mut ops: Option<Vec<Option<String>>> = Some(Vec::new());
    for (i, s) in seeds.iter().enumerate() {
        let Some(list) = ops.as_mut() else { break };
        match s.params.get("operationType") {
            Some(crate::params::ParamValue::Enum(o)) if o == "ADD" || o == "REMOVE" => list.push(Some(o.clone())),
            _ if (s.type_id == "fillet" || s.type_id == "chamfer")
                && seeds[..i].iter().zip(list.iter()).rev().find(|(_, o)| o.is_some()).is_some_and(|(add, o)| o.as_deref() == Some("ADD") && references_only_of(&s.params, add.id)) =>
            {
                list.push(None)
            }
            _ => ops = None,
        }
    }
    if let Some(ops) = ops.filter(|o| o.iter().any(Option::is_some)) {
        return reapply_as_tools(ev, &seeds, &ops, instances);
    }
    let features = ev.features;
    let mut ok = 0usize;
    let mut failures: Vec<String> = Vec::new();
    // The first copy built, the others copies of it where the part is the same round them.
    let copied = instances.len() > 2 && seeds_stay_local(&seeds);
    let bare = copied.then(|| ev.ctx.clone());
    let mut first: Option<FinishedCopy> = None;
    for (at, inst) in instances.iter().enumerate() {
        if ev.cancelled() {
            return err("Cancelled");
        }
        if let (1, Some(bare)) = (at, &bare) {
            first = if ok == seeds.len() { finished_copy(ev, bare, &instances[0]) } else { None };
        }
        if first.as_ref().is_some_and(|f| copy_finished(ev, f, inst)) {
            ok += seeds.len();
            trace(ev, format!("instance {}: the first instance's change copied", inst.code));
            continue;
        }
        let m = inst.t.matrix();
        let total = match &ev.xform {
            Some(outer) => m * *outer,
            None => m,
        };
        let mut done: Vec<FeatureId> = Vec::new();
        let total_before = tracing().then(|| solid_volumes(ev).iter().map(|(.., v)| v).sum::<f64>());
        for seed in &seeds {
            let tmp = FeatureId(mix(&[ev.feature.0, seed.id.0, inst.code as u64]) | (1 << 62));
            let expanded = crate::regen::eval::expand_query_variables(&seed.params, &ev.ctx);
            let params = expanded.as_ref().unwrap_or(&seed.params);
            // (What the features before it made in this instance: their copies.)
            let (pattern, code) = (ev.feature, inst.code);
            let copy = |n: &Name| done.iter().fold(n.clone(), |n, &s| Renamer { tmp: s, seed: s, pattern, code }.rename(&n));
            let moved = if done.is_empty() { None } else { instance_references(&ev.ctx, params, &copy) };
            let params = moved.as_ref().unwrap_or(params);
            // Scratch context: the seed's sketches moved to the instance.
            let mut scratch = ev.ctx.clone();
            let mut sk = BTreeSet::new();
            referenced_sketches(params, &mut sk);
            for s in scratch.sketches.iter_mut() {
                if sk.contains(&s.feature) {
                    *s = Arc::new(transformed_sketch(s, &m));
                }
            }
            let mut sub = EvalCtx::new(tmp, &seed.name, params, ev.units, scratch, ev.outer_vars);
            sub.features = features;
            sub.scratch = true;
            sub.cancel = ev.cancel.clone();
            sub.xform = Some(total);
            sub.custom = ev.custom.clone();
            sub.custom_type = crate::custom::is_custom(&seed.type_id).then(|| seed.type_id.clone());
            let eval_fn = super::evaluator(&seed.type_id).expect("checked above");
            match eval_fn(&mut sub) {
                Ok(()) => {
                    ok += 1;
                    for w in sub.warnings {
                        if !ev.warnings.contains(&w) {
                            ev.warnings.push(w);
                        }
                    }
                    let rn = Renamer { tmp, seed: seed.id, pattern: ev.feature, code: inst.code };
                    merge_instance(ev, sub.ctx, &rn);
                    done.push(seed.id);
                }
                Err(e) => failures.push(e.message),
            }
        }
        if let Some(b) = total_before {
            let a: f64 = solid_volumes(ev).iter().map(|(.., v)| v).sum();
            trace(ev, format!("instance {}: re-applied, parts {:+.6} mm³", inst.code, (a - b) * 1e9));
        }
    }
    // patternUtils.fs: instances that fail are skipped silently; only when
    // none works the feature fails.
    if ok == 0 {
        if let Some(first) = failures.first() {
            log::debug!("feature pattern: every instance failed ({first})");
        }
        return crate::regen::eval::err_at(&["instanceFunction"], NONE_RAN);
    }
    Ok(())
}

/// Whether what the seeds do depends only on the part right beside them: Blind extrudes of sketches, and rounds and
/// chamfers of what those made.
fn seeds_stay_local(seeds: &[&EffectiveFeature]) -> bool {
    use crate::params::{ParamValue, ParamValues};
    fn of_seeds(p: &ParamValues, seeds: &[FeatureId], blend: bool) -> bool {
        p.0.values().all(|v| match v {
            ParamValue::Query(q) => q.iter().all(|r| match r {
                Reference::Face(n) | Reference::Edge(n) => blend && seeds.iter().any(|&s| Renamer { tmp: s, seed: s, pattern: s, code: 0 }.contains(n)),
                Reference::SketchRegion { .. } | Reference::Sketch(_) | Reference::SketchEntity { .. } | Reference::Body(_) => !blend,
                _ => false,
            }),
            ParamValue::Array(items) => items.iter().all(|i| of_seeds(i, seeds, blend)),
            _ => true,
        })
    }
    seeds.iter().enumerate().all(|(i, s)| {
        let ids: Vec<FeatureId> = seeds[..i].iter().map(|s| s.id).collect();
        let is = |k: &str, want: &str| matches!(s.params.get(k), Some(ParamValue::Enum(o)) if o == want);
        let on = |k: &str| matches!(s.params.get(k), Some(ParamValue::Bool(true)));
        match s.type_id.as_str() {
            "extrude" => is("endBound", "BLIND") && !is("operationType", "INTERSECT") && (!on("hasSecondDirection") || is("secondDirectionBound", "BLIND")) && of_seeds(&s.params, &ids, false),
            "fillet" | "chamfer" => !ids.is_empty() && of_seeds(&s.params, &ids, true),
            _ => false,
        }
    })
}

/// What a pattern's first instance added to (or took from) the one part it changed.
struct FinishedCopy {
    /// The part before the pattern, and which it is now.
    bare: Shape,
    body: BodyId,
    tool: NamedShape,
    add: bool,
    volume: f64,
    faces: usize,
    at: Instance,
    /// Round the change, with room for what its rounds touch.
    around: k::BoundingBox,
}

fn finished_copy(ev: &EvalCtx, bare: &crate::regen::context::Context, at: &Instance) -> Option<FinishedCopy> {
    if ev.ctx.bodies.len() != bare.bodies.len() {
        return None;
    }
    let mut changed = ev.ctx.bodies.iter().zip(bare.bodies.iter()).filter(|(a, b)| !Arc::ptr_eq(a, b));
    let (now, was) = changed.next()?;
    if changed.next().is_some() || now.id != was.id || now.kind != BodyKind::Solid {
        return None;
    }
    let grown = k::volume_change(&was.shape, &now.shape).ok()?;
    let add = grown > 0.0;
    let (whole, part) = if add { (&now.shape, &was.shape) } else { (&was.shape, &now.shape) };
    let made = k::cut(whole, part).ok()?;
    // (Its volume the whole change: nothing added where the rest is taken off.)
    let volume = made.shape.volume().ok()?;
    if made.shape.count(ShapeType::Solid) != 1 || (volume - grown.abs()).abs() > 1e-6 * volume || !made.shape.is_valid() {
        return None;
    }
    let walls = u32::from(!add);
    let mut names: Vec<Name> = (0..made.shape.count(ShapeType::Face)).map(|j| Arc::new(TopoName::face(ev.feature, Role::New(j as u32)))).collect();
    for r in made.history.records.iter().filter(|r| r.arg == walls && r.input_kind == ShapeType::Face && r.output_kind == ShapeType::Face) {
        if let (Some(n), Some(name)) = (names.get_mut(r.output_index as usize), now.faces.get(r.input_index as usize)) {
            *n = name.clone();
        }
    }
    let b = made.shape.bounding_box(false).ok()?;
    let room = DVec3::splat(0.05 * b.diagonal());
    let around = k::BoundingBox { min: b.min - room, max: b.max + room };
    let faces = now.faces.len().checked_sub(was.faces.len())?;
    Some(FinishedCopy { bare: was.shape.clone(), body: now.id.clone(), tool: NamedShape::new(made.shape, names), add, volume, faces, at: at.clone(), around })
}

/// The first instance's change made again at `inst`: false (nothing changed) where the part isn't the same there, or
/// where it comes out as anything but the same change.
fn copy_finished(ev: &mut EvalCtx, first: &FinishedCopy, inst: &Instance) -> bool {
    let m = inst.t.matrix() * first.at.t.matrix().inverse();
    if m.determinant() < 0.0 || !same_edges_round(&first.bare, &first.around, &m) {
        return false;
    }
    let Some(bi) = index_of_body(ev, &first.body) else { return false };
    let Ok(moved) = k::transform(&first.tool.shape, &k::Transform::Matrix(m), false) else { return false };
    if !clear_of_others(ev, bi, &moved.shape) {
        return false;
    }
    let names = first.tool.names.faces.iter().map(|n| recoded(n, ev.feature, first.at.code, inst.code)).collect();
    let was = ev.ctx.clone();
    let infos = ev.infos.len();
    let old = was.bodies[bi].clone();
    let op = if first.add { k::BooleanOp::Fuse } else { k::BooleanOp::Cut };
    let done = ev.boolean_into_with(&[bi], vec![NamedShape::new(moved.shape, names)], op, &EvalCtx::many_tools_options()).is_ok();
    let same = |ev: &EvalCtx| {
        let Some(new) = index_of_body(ev, &first.body).map(|i| &ev.ctx.bodies[i]) else { return false };
        let want = if first.add { first.volume } else { -first.volume };
        ev.ctx.bodies.len() == was.bodies.len()
            && new.faces.len() == old.faces.len() + first.faces
            && k::volume_change(&old.shape, &new.shape).is_ok_and(|v| (v - want).abs() <= 1e-6 * first.volume)
            && new.shape.is_valid()
    };
    if done && same(ev) {
        return true;
    }
    ev.ctx = was;
    ev.infos.truncate(infos);
    false
}

/// Whether `tool` stays off every part but the one at `body`: the seeds would join or cut another one too.
fn clear_of_others(ev: &EvalCtx, body: usize, tool: &Shape) -> bool {
    let Ok(t) = tool.bounding_box(false) else { return false };
    ev.ctx.bodies.iter().enumerate().filter(|(i, b)| *i != body && b.kind == BodyKind::Solid).all(|(_, b)| {
        let Ok(o) = b.shape.bounding_box(false) else { return false };
        let apart = (o.min - t.max).max(t.min - o.max).max_element();
        apart > 1e-6 || k::part_distance(tool, &b.shape).is_ok_and(|d| d.distance > 1e-6)
    })
}

/// Whether the edges of `part` inside `around` lie on its edges once moved by `m`, and those round the moved place on
/// its edges moved back: the same part beside both.
fn same_edges_round(part: &Shape, around: &k::BoundingBox, m: &DMat4) -> bool {
    let Ok(sides) = part.edge_faces() else { return false };
    // (Not a face's seam: where it runs is no matter.)
    let edges: Vec<Shape> = part.edges().into_iter().zip(sides).filter(|(_, f)| f.iter().any(|x| *x != f[0])).map(|(e, _)| e).collect();
    let back = m.inverse();
    let inside = |p: DVec3| p.cmpge(around.min).all() && p.cmple(around.max).all();
    let size = (around.max - around.min).min_element().max(1e-6);
    // The points of the edges within the place `to_first` brings onto `around`.
    let points = |to_first: &DMat4| -> Option<Vec<DVec3>> {
        let mut out = Vec::new();
        for e in &edges {
            let i = e.edge_info().ok()?;
            let steps = ((i.length / size * 8.0).ceil() as usize).clamp(16, 512);
            for s in 0..=steps {
                let p = e.point_at(i.first_param + (i.last_param - i.first_param) * s as f64 / steps as f64).ok()?;
                if inside(to_first.transform_point3(p)) {
                    out.push(p);
                }
            }
        }
        Some(out)
    };
    let all = Shape::compound(&edges);
    let on_edges = |p: Vec<DVec3>, m: &DMat4| {
        let p: Vec<DVec3> = p.into_iter().map(|p| m.transform_point3(p)).collect();
        p.is_empty() || k::point_distances(&p, &all).is_ok_and(|d| d.iter().all(|d| *d < 1e-6))
    };
    let (Some(here), Some(there)) = (points(&DMat4::IDENTITY), points(&back)) else { return false };
    on_edges(here, m) && on_edges(there, &back)
}

/// `n` with the copies `pattern` made at `from` named as those it makes at `to`.
fn recoded(n: &Name, pattern: FeatureId, from: u32, to: u32) -> Name {
    let again = |n: &Name| recoded(n, pattern, from, to);
    let source = |s: &Source| if let Source::Topo(n) = s { Source::Topo(again(n)) } else { s.clone() };
    let role = |r: &Role| match r {
        Role::Side(s) => Role::Side(source(s)),
        Role::Profile(s) => Role::Profile(source(s)),
        Role::CapStart(s) => Role::CapStart(s.as_ref().map(&source)),
        Role::CapEnd(s) => Role::CapEnd(s.as_ref().map(&source)),
        Role::Blend(n) => Role::Blend(again(n)),
        Role::Generated(n) => Role::Generated(again(n)),
        Role::Offset(n) => Role::Offset(again(n)),
        Role::Copy { instance, of } => Role::Copy { instance: *instance, of: again(of) },
        other => other.clone(),
    };
    Arc::new(match &**n {
        TopoName::Face { feature, role: Role::Copy { instance, of } } if *feature == pattern && *instance == from => {
            TopoName::Face { feature: pattern, role: Role::Copy { instance: to, of: again(of) } }
        }
        TopoName::Face { feature, role: r } => TopoName::Face { feature: *feature, role: role(r) },
        TopoName::Split { parent, by, ordinal } => TopoName::Split { parent: again(parent), by: *by, ordinal: *ordinal },
        TopoName::Edge { faces: [a, b], ordinal } => TopoName::edge(again(a), again(b), *ordinal),
        TopoName::Vertex { faces, ordinal } => TopoName::vertex(faces.iter().map(again).collect(), *ordinal),
        TopoName::Wire { feature, source: s } => TopoName::Wire { feature: *feature, source: source(s) },
        TopoName::Boundary { face, ordinal } => TopoName::Boundary { face: again(face), ordinal: *ordinal },
    })
}

/// Whether every face, edge and vertex referenced in `params` lies only on what `feature` made (an Add's boss).
fn references_only_of(params: &crate::params::ParamValues, feature: FeatureId) -> bool {
    let rn = Renamer { tmp: feature, seed: feature, pattern: feature, code: 0 };
    let mut any = false;
    // (Not a face the feature only split: a rib's foot edge lies on the part's side too.)
    fn made(rn: &Renamer, n: &TopoName) -> bool {
        rn.contains(n.root())
    }
    fn walk(p: &crate::params::ParamValues, rn: &Renamer, any: &mut bool) -> bool {
        p.0.values().all(|v| match v {
            crate::params::ParamValue::Query(q) => q.iter().all(|r| match r {
                Reference::Face(n) | Reference::Edge(n) | Reference::Vertex(n) => {
                    *any = true;
                    match n {
                        TopoName::Edge { faces, .. } => faces.iter().all(|f| made(rn, f)),
                        TopoName::Vertex { faces, .. } => faces.iter().all(|f| made(rn, f)),
                        _ => made(rn, n),
                    }
                }
                _ => true,
            }),
            crate::params::ParamValue::Array(items) => items.iter().all(|i| walk(i, rn, any)),
            _ => true,
        })
    }
    walk(params, &rn, &mut any) && any
}

/// [`reapply_features`] for Add / Remove seeds: every instance evaluated as
/// New against the model before the pattern; their solids, renamed like
/// re-applied instances, are then added or removed in one boolean per seed
/// (in the seed's merge scope).
fn reapply_as_tools(ev: &mut EvalCtx, seeds: &[&EffectiveFeature], ops: &[Option<String>], instances: &[Instance]) -> FResult<()> {
    let features = ev.features;
    let base = ev.ctx.clone();
    let (feature, units, outer_vars, xform, custom) = (ev.feature, ev.units, ev.outer_vars, ev.xform, ev.custom.clone());
    let cancel = ev.cancel.clone();
    // Every seed evaluated as New for one instance: per seed, its warnings
    // and the bodies it made (renamed), or its error.
    type Made = Vec<(BodyId, BodyKind, Shape, Vec<Name>)>;
    type PerSeed = Vec<Result<(Vec<String>, Made), String>>;
    let instance_body = |inst: &Instance| -> Option<PerSeed> {
        let m = inst.t.matrix();
        let total = match &xform {
            Some(outer) => m * *outer,
            None => m,
        };
        let mut out: PerSeed = Vec::with_capacity(seeds.len());
        // The last Add's instance: its seed's index, its scratch id, its context after it.
        let mut last_add: Option<(usize, FeatureId, crate::regen::context::Context)> = None;
        for (si, seed) in seeds.iter().enumerate() {
            let tmp = FeatureId(mix(&[feature.0, seed.id.0, inst.code as u64]) | (1 << 62));
            if ops[si].is_none() {
                // A blend of the Add's New body: its references moved onto that body, run there, the body then the Add's.
                let Some((ai, atmp, actx)) = last_add.take() else {
                    out.push(Err("the Add before it failed".into()));
                    continue;
                };
                let to_instance = Renamer { tmp: seeds[ai].id, seed: atmp, pattern: feature, code: inst.code };
                let params = crate::regen::eval::expand_query_variables(&seed.params, &base).unwrap_or_else(|| seed.params.clone());
                let params = instance_references(&actx, &params, &|n| to_instance.to_seed(n)).unwrap_or(params);
                let mut sub = EvalCtx::new(tmp, &seed.name, &params, units, actx, outer_vars);
                sub.features = features;
                sub.scratch = true;
                sub.cancel = cancel.clone();
                sub.xform = Some(total);
                sub.custom = custom.clone();
                let eval_fn = super::evaluator(&seed.type_id).expect("checked by the caller");
                match eval_fn(&mut sub) {
                    Ok(()) => {
                        let (ra, rm) = (Renamer { tmp: atmp, seed: seeds[ai].id, pattern: feature, code: inst.code }, Renamer { tmp, seed: seed.id, pattern: feature, code: inst.code });
                        let made: Made = sub.ctx.bodies.iter().filter(|b| b.id.feature == atmp).map(|b| (ra.body_id(&b.id), b.kind, b.shape.clone(), b.faces.iter().map(|n| ra.rename(&rm.rename(n))).collect())).collect();
                        if let Some(Ok((_, add_made))) = out.get_mut(ai) {
                            *add_made = made;
                        }
                        last_add = Some((ai, atmp, sub.ctx));
                        out.push(Ok((sub.warnings, Vec::new())));
                    }
                    Err(e) => out.push(Err(e.message)),
                }
                continue;
            }
            let mut params = crate::regen::eval::expand_query_variables(&seed.params, &base).unwrap_or_else(|| seed.params.clone());
            params.set("operationType", crate::params::ParamValue::Enum("NEW".into()));
            let mut scratch = base.clone();
            let mut sk = BTreeSet::new();
            referenced_sketches(&params, &mut sk);
            for s in scratch.sketches.iter_mut() {
                if sk.contains(&s.feature) {
                    *s = Arc::new(transformed_sketch(s, &m));
                }
            }
            let mut sub = EvalCtx::new(tmp, &seed.name, &params, units, scratch, outer_vars);
            sub.features = features;
            sub.scratch = true;
            sub.seed_op = ops[si].clone();
            sub.cancel = cancel.clone();
            sub.xform = Some(total);
            sub.custom = custom.clone();
            sub.custom_type = crate::custom::is_custom(&seed.type_id).then(|| seed.type_id.clone());
            let eval_fn = super::evaluator(&seed.type_id).expect("checked by the caller");
            out.push(match eval_fn(&mut sub) {
                Ok(()) => {
                    let rn = Renamer { tmp, seed: seed.id, pattern: feature, code: inst.code };
                    let made = sub.ctx.bodies.iter().filter(|b| b.id.feature == tmp).map(|b| (rn.body_id(&b.id), b.kind, b.shape.clone(), b.faces.iter().map(|n| rn.rename(n)).collect())).collect();
                    if ops[si].as_deref() == Some("ADD") {
                        last_add = Some((si, tmp, sub.ctx));
                    }
                    Ok((sub.warnings, made))
                }
                Err(e) => Err(e.message),
            });
        }
        Some(out)
    };
    let instance = |inst: &Instance| -> Option<PerSeed> {
        if cancel.as_ref().is_some_and(crate::regen::RegenCancel::aborted) {
            return None;
        }
        // On a pool thread: its booleans see the abort too.
        if let Some(c) = &cancel {
            return c.scope(|| instance_body(inst));
        }
        instance_body(inst)
    };
    // In parallel (each instance is independent; built-in features only:
    // FeatureScript evaluation stays on this thread), in instance order.
    let outs: Vec<Option<_>> = if seeds.iter().any(|s| crate::custom::is_custom(&s.type_id)) {
        instances.iter().map(instance).collect()
    } else {
        use rayon::prelude::*;
        let legacy = noshape_kernel::kernel_legacy();
        instances.par_iter().map(|i| noshape_kernel::with_kernel_legacy(legacy.clone(), || instance(i))).collect()
    };
    let mut tools: Vec<Vec<NamedShape>> = vec![Vec::new(); seeds.len()];
    let mut ok = 0usize;
    let mut failures: Vec<String> = Vec::new();
    for out in outs {
        let Some(out) = out else { return err("Cancelled") };
        for (si, r) in out.into_iter().enumerate() {
            match r {
                Ok((warnings, made)) => {
                    ok += 1;
                    for w in warnings {
                        if !ev.warnings.contains(&w) {
                            ev.warnings.push(w);
                        }
                    }
                    for (id, kind, shape, faces) in made {
                        if kind == BodyKind::Solid {
                            tools[si].push(NamedShape::new(shape, faces));
                        } else {
                            push_body(ev, id, kind, shape, faces);
                        }
                    }
                }
                Err(e) => failures.push(e),
            }
        }
    }
    if ok == 0 {
        if let Some(first) = failures.first() {
            log::debug!("feature pattern: every instance failed ({first})");
        }
        return crate::regen::eval::err_at(&["instanceFunction"], NONE_RAN);
    }
    for (si, t) in tools.into_iter().enumerate() {
        if t.is_empty() {
            continue;
        }
        let Some(op) = ops[si].as_deref() else { continue };
        let scope = {
            let sc = EvalCtx::new(ev.feature, &seeds[si].name, &seeds[si].params, ev.units, ev.ctx.clone(), ev.outer_vars);
            super::extrude::scope(&sc)
        };
        if tracing() {
            trace(ev, format!("{}: {} instance tools made as New, then one {op}", seeds[si].name, t.len()));
            let solids: Vec<Shape> = ev.ctx.bodies.iter().filter(|b| b.kind == BodyKind::Solid).map(|b| b.shape.clone()).collect();
            trace_tools(ev, &Shape::compound(&solids), &t.iter().map(|x| x.shape.clone()).collect::<Vec<_>>(), op == "ADD");
        }
        // Instances that miss the part leave the pattern OK, without the
        // Add / Remove infos (live "kern (10-23 22:00) patterns": O3, M2).
        let n = ev.infos.len();
        ev.apply_operation(t, op, scope, BodyKind::Solid)?;
        let mut i = n;
        while i < ev.infos.len() {
            if ev.infos[i] == crate::regen::eval::NO_GEOMETRY_CHANGE || ev.infos[i] == crate::regen::eval::TOOLS_MISS_TARGETS {
                ev.infos.remove(i);
            } else {
                i += 1;
            }
        }
    }
    // Instances that failed are skipped silently (patternUtils.fs).
    if !failures.is_empty() {
        log::debug!("feature pattern: {} instance(s) failed", failures.len());
    }
    Ok(())
}

/// Take the bodies (and new mate connectors) of an instance evaluation,
/// renaming what the scratch feature created.
fn merge_instance(ev: &mut EvalCtx, sub: crate::regen::context::Context, rn: &Renamer) {
    let mut bodies = Vec::with_capacity(sub.bodies.len());
    for b in sub.bodies {
        let unchanged = ev.ctx.bodies.iter().any(|o| Arc::ptr_eq(o, &b));
        if unchanged || (b.id.feature != rn.tmp && !b.faces.iter().any(|n| rn.contains(n))) {
            bodies.push(b);
            continue;
        }
        let faces: Vec<Name> = b.faces.iter().map(|n| rn.rename(n)).collect();
        let faces = if faces.is_empty() { faces } else { dedup_names(ev, faces) };
        let nb = Body::new(rn.body_id(&b.id), b.name.clone(), b.kind, b.shape.clone(), faces, b.color, ev.feature);
        bodies.push(Arc::new(nb));
    }
    ev.ctx.bodies.set_all(bodies);
    ev.ctx.next_part = sub.next_part;
    ev.ctx.next_surface = sub.next_surface;
    ev.ctx.next_curve = sub.next_curve;
    ev.ctx.next_color = sub.next_color;
    for c in sub.connectors {
        if let Reference::MateConnector { feature, index } = &c.reference
            && *feature == rn.tmp
        {
            let idx = (mix(&[rn.seed.0, rn.code as u64, *index as u64]) & 0x7FFF_FFFF) as u32 | 0x8000_0000;
            ev.ctx.connectors.push(Connector { reference: Reference::MateConnector { feature: ev.feature, index: idx }, ..c });
        }
    }
}

// ------------------------------------------------------------------ transform / copy

fn mc_frame(c: &Connector) -> DMat4 {
    let z = c.z.normalize();
    let x = (c.x - z * c.x.dot(z)).normalize();
    let y = z.cross(x);
    DMat4::from_cols(x.extend(0.0), y.extend(0.0), z.extend(0.0), DVec4::new(c.origin.x, c.origin.y, c.origin.z, 1.0))
}

fn transform_of(ev: &EvalCtx) -> FResult<Option<k::Transform>> {
    let ty = ev.enum_("transformType").to_string();
    Ok(Some(match ty.as_str() {
        // std transformCopy.fs: two vertices, else one edge (start to end),
        // else (by distance) a face's or mate connector's direction.
        "TRANSLATION_ENTITY" | "TRANSLATION_DISTANCE" => {
            let by_distance = ty == "TRANSLATION_DISTANCE";
            let field: &'static str = if by_distance { "transformDirection" } else { "transformLine" };
            let refs = ev.query(field);
            // (The origin is a point too: asm-infento-subs' studio 74d3d6, Transform 19 from the origin to a sketch point.)
            let is_vertex = |r: &&Reference| matches!(r, Reference::Vertex(_) | Reference::Origin | Reference::SketchCurveEnd { .. }) || matches!(r, Reference::SketchEntity { .. } if ev.resolve_vertex_point(r).is_some());
            let pts: Vec<DVec3> = refs.iter().filter(is_vertex).filter_map(|r| ev.resolve_vertex_point(r)).collect();
            let edges: Vec<&Reference> = refs.iter().filter(|r| !is_vertex(r) && matches!(r, Reference::Edge(_) | Reference::SketchEntity { .. })).collect();
            let coincident = |v: DVec3| if v.length() <= 1e-8 { err("Two or more points are coincident.") } else { Ok(v) };
            let mut v = if pts.len() >= 2 {
                coincident(pts[1] - pts[0])?
            } else if edges.len() > 1 {
                return err_at(&[field], "Too many entities are selected.");
            } else if let Some(e) = edges.first() {
                // A construction sketch line too, start to end (asm-infento-subs' studio 74d3d6, Transform 8: 20 mm
                // along Sketch 1's construction line).
                let construction_line = || {
                    let Reference::SketchEntity { sketch, entity } = e else { return None };
                    let s = ev.ctx.sketch_holding(*sketch, *entity)?;
                    match s.sketch.curve(noshape_sketch::EntityId(*entity))? {
                        noshape_sketch::Curve2::Line { a, b } => Some(s.frame.to_world(b) - s.frame.to_world(a)),
                        _ => None,
                    }
                };
                match resolve_curves(ev, std::slice::from_ref(*e))?.into_iter().next() {
                    Some(c) => {
                        let (a, b) = c.shape.endpoints()?;
                        coincident(b - a)?
                    }
                    None => match construction_line() {
                        Some(v) => coincident(v)?,
                        None => return err_at(&[field], "Cannot resolve entities."),
                    },
                }
            } else if by_distance && let Some(d) = refs.iter().find(|r| matches!(r, Reference::Face(_) | Reference::Plane(_) | Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. } | Reference::MateConnector { .. } | Reference::Implicit { .. })).map(|r| ev.resolve_direction(r)) {
                d.ok_or_else(|| FeatureError { faulty: vec![field], ..fe("Translation by distance requires two vertices, an edge, a plane, or a cylindrical face.") })?
            } else if by_distance {
                return err_at(&[field], "Translation by distance requires two vertices, an edge, a plane, or a cylindrical face.");
            } else {
                return err_at(&[field], "Translation requires two vertices or an edge.");
            };
            if by_distance {
                let Some(d) = v.try_normalize() else { return err_at(&[field], "Cannot determine translation direction.") };
                let dist = ev.length("distance")?;
                k::Transform::Translate(if ev.bool("oppositeDirection") { -d * dist } else { d * dist })
            } else {
                if ev.bool("oppositeDirectionEntity") {
                    v = -v;
                }
                k::Transform::Translate(v)
            }
        }
        "TRANSLATION_3D" => k::Transform::Translate(DVec3::new(ev.length("dx")?, ev.length("dy")?, ev.length("dz")?)),
        "TRANSFORM_MATE_CONNECTORS" => {
            const NEEDS_TWO: &str = "Transform by mate connectors requires two mate connectors.";
            let base = ev.query("baseConnector").first().and_then(|r| ev.resolve_connector(r)).ok_or_else(|| fe(NEEDS_TWO))?;
            let dest = ev.query("destinationConnector").first().and_then(|r| ev.resolve_connector(r)).ok_or_else(|| fe(NEEDS_TWO))?;
            let mut to = mc_frame(&dest);
            if ev.bool("oppositeDirectionMateAxis") {
                to *= DMat4::from_rotation_x(std::f64::consts::PI);
            }
            let quarter = match ev.enum_("secondaryAxisType") {
                "PLUS_Y" => 1.0,
                "MINUS_X" => 2.0,
                "MINUS_Y" => 3.0,
                _ => 0.0,
            };
            to *= DMat4::from_rotation_z(quarter * std::f64::consts::FRAC_PI_2);
            k::Transform::Matrix(to * mc_frame(&base).inverse())
        }
        "ROTATION" => {
            // std: evAxis's own errors, naming its field "axis", not the feature's: no field is marked, and the
            // entries don't turn red as for an error naming none (live fields-list-1122 fields-rotate: the Entities
            // chip stays grey; qa FEEL-TRANSFORM-CHIP-RED).
            let Some(r) = ev.query("transformAxis").first() else { return err_at(&["axis"], "Cannot resolve entities.") };
            let (origin, axis) = ev.resolve_axis(r).ok_or_else(|| FeatureError { faulty: vec!["axis"], ..fe("Cannot determine rotation axis.") })?;
            let a = ev.angle("angle")?;
            k::Transform::Rotate { origin, axis, angle: if ev.bool("oppositeDirection") { -a } else { a } }
        }
        "COPY" => return Ok(None),
        "SCALE_UNIFORMLY" => {
            let Some(r) = ev.query("scalePoint").first() else { return err_at(&["scalePoint"], "Scale requires a vertex or a mate connector.") };
            let conn = Some(r).filter(|r| matches!(r, Reference::MateConnector { .. } | Reference::Implicit { .. })).and_then(|r| ev.resolve_connector(r));
            let center = ev.resolve_vertex_point(r).ok_or_else(|| FeatureError { faulty: vec!["scalePoint"], ..fe("Scale requires a vertex or a mate connector.") })?;
            if ev.bool("uniform") {
                let s = ev.real("scale")?;
                if s <= 0.0 {
                    return err_at(&["scale"], "Error regenerating: a parameter is out of range.");
                }
                k::Transform::Scale { center, factor: s }
            } else {
                let f = DVec3::new(ev.real("scaleX")?, ev.real("scaleY")?, ev.real("scaleZ")?);
                if f.min_element() <= 0.0 {
                    return err_at(&["scaleX", "scaleY", "scaleZ"], "Error regenerating: a parameter is out of range.");
                }
                let frame = conn.as_ref().map(mc_frame).unwrap_or_else(|| DMat4::from_translation(center));
                k::Transform::Matrix(frame * DMat4::from_scale(f) * frame.inverse())
            }
        }
        other => return err(format!("Unknown transform type {other}")),
    }))
}

pub fn transform(ev: &mut EvalCtx) -> FResult<()> {
    let refs = ev.query("entities");
    let bodies = ev.resolve_bodies(refs);
    let conn_refs: Vec<Reference> = refs.iter().filter(|r| matches!(r, Reference::MateConnector { .. })).cloned().collect();
    if bodies.is_empty() && conn_refs.is_empty() {
        return crate::regen::eval::err_at(&["entities"], "Cannot resolve entities.");
    }
    // A point clicked on an edge resolves to nothing in Line or points: "Missing Edge point" (live tr96-line).
    if ev.is("transformType", "TRANSLATION_ENTITY") {
        let implicit: Vec<Reference> = ev.query("transformLine").iter().filter(|r| matches!(r, Reference::Implicit { .. })).cloned().collect();
        ev.refused.extend(implicit);
    }
    let t = transform_of(ev)?;
    let copy = t.is_none() || ev.bool("makeCopy");
    let t = t.unwrap_or(k::Transform::Translate(DVec3::ZERO));
    let inst = [Instance { code: 1, t }];
    // The faces' frames move with the parts (not a stretch: its surfaces are new). Not a part from outside the studio
    // (a Derived's, an import's): its faces' frames are its source's (live c2-fan-blade-sweep's Sketch 2 on a Derived
    // part turned -90° has the x of the face where it is).
    let m = (!matches!(t, k::Transform::ScaleXyz { .. })).then(|| t.matrix());
    let placed = |ctx: &crate::regen::context::Context, from: &BodyId, m: DMat4| (!ctx.own_names.contains(from)).then(|| ctx.placements.get(from).map_or(m, |p| m * *p));
    if copy {
        let copies = copy_bodies(ev, &bodies, &inst)?;
        pattern_connectors(ev, refs, &inst);
        // Live ("qa5 booleans", Copy here…): a copy keeps its source's
        // colour (a Part pattern's copies take the next colours instead).
        for (_, bj, kind, ns) in copies {
            let color = ev.ctx.bodies[bodies[bj]].color;
            let name = ev.ctx.alloc_part_name(kind);
            let f = ev.feature;
            let id = BodyId { feature: f, index: bj as u32 };
            ev.ctx.part_source.insert(id.clone(), (ev.ctx.bodies[bodies[bj]].id.clone(), false));
            if let Some(p) = m.and_then(|m| placed(&ev.ctx, &ev.ctx.bodies[bodies[bj]].id, m)) {
                ev.ctx.placements.insert(id.clone(), p);
            }
            ev.ctx.bodies.push(Arc::new(Body::new(id, name, kind, ns.shape, ns.names.faces, color, f)));
        }
        return Ok(());
    }
    // Mate connectors owned by a moved part move with it.
    let moved: Vec<BodyId> = bodies.iter().map(|&bi| ev.ctx.bodies[bi].id.clone()).collect();
    let mut conn_refs = conn_refs;
    for (c, owner) in &ev.ctx.connector_owners {
        if moved.contains(owner) && !conn_refs.contains(c) {
            conn_refs.push(c.clone());
        }
    }
    // Move in place: bodies keep their ids, names and face names.
    for bi in bodies {
        let b = ev.ctx.bodies[bi].clone();
        // Moved, not copied: the body keeps its geometry at a new location.
        let res = k::transform(&b.shape, &t, false).map_err(kerr("Could not transform part."))?;
        let mut faces: Vec<Option<Name>> = vec![None; res.shape.count(ShapeType::Face)];
        for r in &res.history.records {
            if r.arg == 0 && r.input_kind == ShapeType::Face && r.output_kind == ShapeType::Face
                && let (Some(slot), Some(n)) = (faces.get_mut(r.output_index as usize), b.faces.get(r.input_index as usize))
            {
                slot.get_or_insert(n.clone());
            }
        }
        let faces: Vec<Name> = faces.into_iter().enumerate().map(|(j, n)| n.or_else(|| b.faces.get(j).cloned()).unwrap_or_else(|| Arc::new(TopoName::face(ev.feature, Role::New(j as u32))))).collect();
        let nb = Body::new(b.id.clone(), b.name.clone(), b.kind, res.shape, faces, b.color, ev.feature);
        ev.ctx.bodies[bi] = Arc::new(nb);
        if let Some(p) = m.and_then(|m| placed(&ev.ctx, &b.id, m)) {
            ev.ctx.placements.insert(b.id.clone(), p);
        }
    }
    for r in conn_refs {
        if let Some(c) = ev.ctx.connectors.iter_mut().find(|c| c.reference == r) {
            let (o, x, z) = transform_connector(c, &t);
            c.origin = o;
            c.x = x;
            c.z = z;
        }
    }
    Ok(())
}

pub fn copy_part(ev: &mut EvalCtx) -> FResult<()> {
    let bodies = ev.resolve_bodies(ev.query("entities"));
    if bodies.is_empty() {
        // std transformCopy.fs: COPY_SELECT_PARTS.
        return err_at(&["entities"], "Select parts to copy.");
    }
    let inst = [Instance { code: 1, t: k::Transform::Translate(DVec3::ZERO) }];
    for (_, bj, kind, ns) in copy_bodies(ev, &bodies, &inst)? {
        let color = ev.ctx.bodies[bodies[bj]].color;
        let id = BodyId { feature: ev.feature, index: bj as u32 };
        ev.ctx.part_source.insert(id.clone(), (ev.ctx.bodies[bodies[bj]].id.clone(), false));
        push_body_colored(ev, id, kind, ns.shape, ns.names.faces, color);
    }
    Ok(())
}

// ------------------------------------------------------------------ tracing

/// NOSHAPE_PATTERN_TRACE=1: each pattern's path, each instance's tool and the volume it alone adds to (or takes from)
/// its parts, and the parts' volumes before and after, as `PATTERN <feature>:` lines on stderr (the parity harness
/// adds live's change: docs/handoff/core.md).
fn tracing() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("NOSHAPE_PATTERN_TRACE").is_some())
}

fn trace(ev: &EvalCtx, line: impl std::fmt::Display) {
    if tracing() {
        eprintln!("PATTERN {}: {line}", ev.name);
    }
}

fn solid_volumes(ev: &EvalCtx) -> Vec<(BodyId, String, f64)> {
    ev.ctx.bodies.iter().filter(|b| b.kind == BodyKind::Solid).map(|b| (b.id.clone(), b.name.clone(), b.shape.volume().unwrap_or(f64::NAN))).collect()
}

/// Each instance tool's volume and faces, and what it alone does to `target`.
fn trace_tools(ev: &EvalCtx, target: &Shape, tools: &[Shape], add: bool) {
    let before = target.volume().unwrap_or(f64::NAN);
    let op = if add { k::BooleanOp::Fuse } else { k::BooleanOp::Cut };
    for (i, t) in tools.iter().enumerate() {
        let after = k::boolean(op, std::slice::from_ref(target), std::slice::from_ref(t), &k::BooleanOptions::default()).ok().and_then(|r| r.shape.volume().ok()).unwrap_or(f64::NAN);
        let c = t.centroid().unwrap_or(DVec3::NAN) * 1e3;
        trace(ev, format!("instance {i}: tool {:.6} mm³, {} faces, at ({:.3}, {:.3}, {:.3}) mm; alone it {} {:.6} mm³", t.volume().unwrap_or(f64::NAN) * 1e9, t.faces().len(), c.x, c.y, c.z, if add { "adds" } else { "removes" }, (after - before).abs() * 1e9));
    }
}
