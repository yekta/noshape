//! What a dimension holds where a view has no vertex or circle of the model: a place on a straight line of the view
//! (an edge, a circle from its side, the outline or axis of a round face, a section's cut) and the corners a cut makes.

use super::views::{EdgeGeom, ModelEdge, Sources, ViewCache, ViewFrame, ViewGeometry, compute_sheet_views, sample_edge, view_bodies, view_rotation, view_source};
use super::{Annotation, AnnotationKind, AnnotationRef, DimOrientation, Drawing, PointRef, ViewId, ViewLine, rotate2};
use crate::reference::{BodyId, TopoName};
use crate::regen::context::{Body, Context};
use glam::{DQuat, DVec3};
use noshape_kernel::{Curve, Shape, ShapeType, Surface};
use std::collections::HashMap;
use std::sync::Arc;

/// How far (m) two points of an exact view lie apart at most and are one.
const SAME: f64 = 1e-6;
/// Model points this near are one.
const TINY: f64 = 1e-9;
/// Directions this near are square to each other.
const SQUARE: f64 = 1e-6;

type P2 = [f64; 2];

fn sub(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}

fn dot(a: P2, b: P2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

fn cross(a: P2, b: P2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

fn len(a: P2) -> f64 {
    a[0].hypot(a[1])
}

fn same(a: P2, b: P2) -> bool {
    len(sub(a, b)) < SAME
}

fn unit(a: P2) -> Option<P2> {
    let l = len(a);
    (l > TINY).then(|| [a[0] / l, a[1] / l])
}

/// Of a direction and its opposite always the same one, however the last digits fall.
fn one_way(v: DVec3) -> DVec3 {
    let lead = v.to_array().into_iter().find(|c| c.abs() > 0.4);
    if lead.is_some_and(|c| c < 0.0) { -v } else { v }
}

/// A straight line of the model: a point, its direction, and for a round face's the way from the axis to it.
#[derive(Clone, Copy)]
struct Ray {
    o: DVec3,
    d: DVec3,
    out: DVec3,
}

/// Where edge `e` passes through the plane at `o` with normal `n`, numbered; an edge in the plane gives its ends.
fn crossings(e: &Shape, o: DVec3, n: DVec3) -> Vec<(u8, DVec3)> {
    let Ok(info) = e.edge_info() else { return Vec::new() };
    if info.degenerated {
        return Vec::new();
    }
    let off = |p: DVec3| (p - o).dot(n);
    match info.curve {
        Curve::Line { .. } => {
            let (s, t) = (off(info.start), off(info.end));
            if s.abs() < TINY && t.abs() < TINY {
                return vec![(0, info.start), (1, info.end)];
            }
            if s.abs() < TINY {
                return vec![(0, info.start)];
            }
            if t.abs() < TINY {
                return vec![(0, info.end)];
            }
            if s * t > 0.0 { Vec::new() } else { vec![(0, info.start + (info.end - info.start) * (s / (s - t)))] }
        }
        Curve::Circle { center, axis, radius, .. } => {
            let axis = axis.normalize_or_zero();
            let across = n - axis * n.dot(axis);
            let k = across.length();
            if k < SQUARE {
                return Vec::new();
            }
            let across = across / k;
            let from = -off(center) / k;
            if from.abs() > radius + TINY {
                return Vec::new();
            }
            let half = (radius * radius - from * from).max(0.0).sqrt();
            let along = one_way(axis.cross(across));
            [(0, half), (1, -half)].into_iter().map(|(i, h)| (i, center + across * from + along * h)).filter(|(_, p)| info.closed || on_arc(e, center, axis, *p)).collect()
        }
        _ => {
            const STEPS: usize = 48;
            let at = |t: f64| e.point_at(t).ok();
            let ts: Vec<f64> = (0..=STEPS).map(|i| info.first_param + (info.last_param - info.first_param) * i as f64 / STEPS as f64).collect();
            let mut out: Vec<DVec3> = Vec::new();
            let mut add = |p: DVec3| {
                if !out.iter().any(|q| q.distance(p) < TINY) {
                    out.push(p);
                }
            };
            for w in ts.windows(2) {
                let (Some(p), Some(q)) = (at(w[0]), at(w[1])) else { continue };
                let (s, t) = (off(p), off(q));
                if s.abs() < TINY {
                    add(p);
                }
                if t.abs() < TINY {
                    add(q);
                }
                if s.abs() < TINY || t.abs() < TINY || s * t > 0.0 {
                    continue;
                }
                let (mut lo, mut hi, mut mid) = (w[0], w[1], p);
                for _ in 0..60 {
                    let m = (lo + hi) * 0.5;
                    let Some(x) = at(m) else { break };
                    mid = x;
                    if off(x) * s > 0.0 { lo = m } else { hi = m }
                }
                add(mid);
            }
            out.into_iter().enumerate().map(|(i, p)| (i.min(255) as u8, p)).collect()
        }
    }
}

/// Whether `p`, a point of the circle an arc is a piece of, is on the arc.
fn on_arc(arc: &Shape, center: DVec3, axis: DVec3, p: DVec3) -> bool {
    let pts = sample_edge(arc, 2);
    let [start, mid, end] = pts[..] else { return false };
    if p.distance(start) < TINY || p.distance(end) < TINY {
        return true;
    }
    let x = (start - center).normalize_or_zero();
    let y = axis.cross(x);
    let turn = |q: DVec3| (q - center).dot(y).atan2((q - center).dot(x)).rem_euclid(std::f64::consts::TAU);
    (turn(mid) < turn(end)) == (turn(p) < turn(end))
}

/// A cut plane of the view.
fn cut_plane(g: &ViewGeometry, plane: u8) -> Option<(DVec3, DVec3)> {
    g.cut_planes.get(plane as usize).copied().filter(|(_, n)| n.length() > 0.5)
}

/// The ray on `face` that is its outline seen along `sight` (`plane`: its line in that plane), on `side` of its axis.
fn ray_of(face: &Shape, sight: DVec3, plane: Option<(DVec3, DVec3)>, side: i8) -> Option<Ray> {
    let s = f64::from(side);
    match (face.face_surface().ok()?, plane) {
        (Surface::Plane(p), Some((q, n))) => {
            let d = p.normal.cross(n);
            if side != 0 || d.length() < SQUARE {
                return None;
            }
            // (A point of both planes, the nearest to the cut's own.)
            let down = p.normal - n * p.normal.dot(n);
            let o = q + down * ((p.origin - q).dot(p.normal) / down.dot(p.normal));
            Some(Ray { o, d: one_way(d.normalize()), out: DVec3::ZERO })
        }
        _ if side == 0 => None,
        (Surface::Cylinder { origin, axis, radius, .. }, None) => {
            let d = one_way(axis.normalize_or_zero());
            let out = d.cross(sight);
            (out.length() > SQUARE).then(|| out.normalize() * s).map(|out| Ray { o: origin + out * radius, d, out })
        }
        (Surface::Cylinder { origin, axis, radius, .. }, Some((q, n))) => {
            let d = one_way(axis.normalize_or_zero());
            let c = (q - origin).dot(n) / radius;
            if d.dot(n).abs() > SQUARE || c.abs() > 1.0 {
                return None;
            }
            let out = n * c + d.cross(n) * (s * (1.0 - c * c).sqrt());
            Some(Ray { o: origin + out * radius, d, out })
        }
        (Surface::Cone { axis, half_angle, apex, .. }, _) => {
            let p = face.edges().iter().flat_map(|e| sample_edge(e, 2)).max_by(|a, b| a.distance(apex).total_cmp(&b.distance(apex)))?;
            let axis = axis.normalize_or_zero();
            let d = if (p - apex).dot(axis) < 0.0 { -axis } else { axis };
            let (sin, cos) = half_angle.abs().sin_cos();
            let out = match plane {
                Some((q, n)) => {
                    if d.dot(n).abs() > SQUARE || (apex - q).dot(n).abs() > TINY {
                        return None;
                    }
                    d.cross(n) * s
                }
                None => {
                    let across = sight - d * sight.dot(d);
                    let l = across.length();
                    let c = sin / cos * d.dot(sight) / l;
                    if l < SQUARE || c.abs() > 1.0 {
                        return None;
                    }
                    let e = across / l;
                    e * c + d.cross(e) * (s * (1.0 - c * c).sqrt())
                }
            };
            Some(Ray { o: apex, d: d * cos + out * sin, out })
        }
        _ => None,
    }
}

/// The axis of a round face.
fn axis_of(face: &Shape) -> Option<Ray> {
    match face.face_surface().ok()? {
        Surface::Cylinder { origin, axis, .. } => Some(Ray { o: origin, d: one_way(axis.normalize_or_zero()), out: DVec3::ZERO }),
        Surface::Cone { axis, apex, .. } => Some(Ray { o: apex, d: one_way(axis.normalize_or_zero()), out: DVec3::ZERO }),
        _ => None,
    }
}

/// Whether the part is around a round face, not inside it.
fn is_hole(face: &Shape) -> bool {
    let Some(axis) = axis_of(face) else { return false };
    let Some(p) = face.edges().iter().find_map(|e| sample_edge(e, 2).get(1).copied()) else { return false };
    let out = (p - axis.o) - axis.d * (p - axis.o).dot(axis.d);
    face.normal_at_point(p).is_ok_and(|n| n.dot(out) < 0.0)
}

/// How far along `ray` the faces reach.
fn reach(faces: &[Shape], ray: &Ray, line: &ViewLine, plane: Option<(DVec3, DVec3)>) -> Option<[DVec3; 2]> {
    let mut ends = (f64::INFINITY, f64::NEG_INFINITY);
    let mut take = |p: DVec3| {
        let t = (p - ray.o).dot(ray.d);
        ends = (ends.0.min(t), ends.1.max(t));
    };
    for e in faces.iter().flat_map(|f| f.edges()) {
        if matches!(line, ViewLine::Axis(_)) {
            sample_edge(&e, 8).into_iter().for_each(&mut take);
            continue;
        }
        let n = plane.filter(|_| ray.out == DVec3::ZERO).map_or_else(|| ray.d.cross(ray.out), |(_, n)| n);
        for (_, p) in crossings(&e, ray.o, n) {
            if (p - ray.o - ray.d * (p - ray.o).dot(ray.d)).length() < SAME {
                take(p);
            }
        }
    }
    (ends.1 - ends.0 > TINY).then(|| [ray.o + ray.d * ends.0, ray.o + ray.d * ends.1])
}

/// One way the view looks at the parts: as it is, or (an aligned section) at the leg turned into it.
#[derive(Clone, Copy)]
struct Look<'a> {
    g: &'a ViewGeometry,
    frame: ViewFrame,
    sight: DVec3,
    turned: bool,
}

impl<'a> Look<'a> {
    fn all(g: &'a ViewGeometry) -> Vec<Look<'a>> {
        let Some(frame) = g.frame else { return Vec::new() };
        let straight = Look { g, frame, sight: frame.dir, turned: false };
        match &g.aligned {
            Some(m) => vec![straight, Look { sight: DQuat::from_axis_angle(m.axis, -m.angle) * frame.dir, turned: true, ..straight }],
            None => vec![straight],
        }
    }

    /// Whether the view shows `p` this way.
    fn shows(&self, p: DVec3) -> bool {
        self.g.aligned.as_ref().is_none_or(|m| m.revolved(p) == self.turned)
    }

    /// Whether cut plane `i` is this way's.
    fn cuts(&self, i: u8) -> bool {
        self.g.aligned.is_none() || (i == 1) == self.turned
    }

    fn project(&self, p: DVec3) -> P2 {
        match &self.g.aligned {
            Some(m) if self.turned => self.frame.project(m.rotate(p)),
            _ => self.frame.project(p),
        }
    }

    /// The ends of `line` of `body`.
    fn line(&self, body: &Body, line: &ViewLine) -> Option<[P2; 2]> {
        let (ends, cut) = match line {
            ViewLine::Edge(name) => {
                let e = edge_named(body, name)?;
                let info = e.edge_info().ok()?;
                if !matches!(info.curve, Curve::Line { .. }) {
                    return None;
                }
                ([info.start, info.end], None)
            }
            ViewLine::Rim(name) => (rim(&edge_named(body, name)?, self.sight)?, None),
            ViewLine::Side { face, .. } | ViewLine::Cut { face, .. } | ViewLine::Axis(face) => {
                let faces: Vec<Shape> = body.find_faces(face).into_iter().filter_map(|i| body.shape.sub_shape(ShapeType::Face, i).ok()).collect();
                let plane = match line {
                    ViewLine::Cut { plane, .. } => Some(cut_plane(self.g, *plane).filter(|_| self.cuts(*plane))?),
                    _ => None,
                };
                let ray = match line {
                    ViewLine::Side { side, .. } | ViewLine::Cut { side, .. } => ray_of(faces.first()?, self.sight, plane, *side)?,
                    _ => axis_of(faces.first()?)?,
                };
                (reach(&faces, &ray, line, plane)?, plane)
            }
        };
        if cut.is_none() && !self.shows((ends[0] + ends[1]) * 0.5) {
            return None;
        }
        Some([self.project(ends[0]), self.project(ends[1])])
    }

    /// Where cut plane `plane` passes through an edge.
    fn corner(&self, body: &Body, name: &TopoName, plane: u8, k: u8) -> Option<P2> {
        let (o, n) = cut_plane(self.g, plane).filter(|_| self.cuts(plane))?;
        let found = crossings(&edge_named(body, name)?, o, n);
        found.iter().find(|(i, _)| *i == k).map(|(_, p)| self.project(*p))
    }
}

fn edge_named(body: &Body, name: &TopoName) -> Option<Shape> {
    body.shape.sub_shape(ShapeType::Edge, *body.find_edges(name).first()?).ok()
}

/// The ends of a circle's widest line in the view, from its side the line it is seen as; an arc's is its whole circle's.
fn rim(e: &Shape, sight: DVec3) -> Option<[DVec3; 2]> {
    let Curve::Circle { center, axis, radius, .. } = e.edge_info().ok()?.curve else { return None };
    let u = axis.normalize_or_zero().cross(sight);
    (u.length() > SQUARE).then(|| one_way(u.normalize()) * radius).map(|half| [center - half, center + half])
}

/// The ends of a line of the view; None where the view no longer draws it.
fn line_in_view(ctx: &Context, g: &ViewGeometry, body: &BodyId, line: &ViewLine) -> Option<[P2; 2]> {
    let b = ctx.body(body)?;
    Look::all(g).iter().find_map(|l| l.line(b, line)).filter(|l| matches!(line, ViewLine::Axis(_) | ViewLine::Rim(_)) || drawn(g, *l, false))
}

/// Whether the view draws some of the line `a`-`b`, `seen`: not behind anything (a crop or a detail shows a piece only,
/// a draft none exactly).
fn drawn(g: &ViewGeometry, [a, b]: [P2; 2], seen: bool) -> bool {
    if !g.exact || g.clip.is_some() || g.crop.is_some() {
        return true;
    }
    let Some(u) = unit(sub(b, a)) else { return false };
    let l = len(sub(b, a));
    g.edges.iter().filter(|e| e.visible || !seen).flat_map(|e| e.points.windows(2)).any(|w| {
        let (p, q) = (sub(w[0], a), sub(w[1], a));
        let (s, t) = (dot(p, u), dot(q, u));
        cross(u, p).abs() < SAME && cross(u, q).abs() < SAME && s.max(t).min(l) - s.min(t).max(0.0) > SAME
    })
}

/// Where the view shows `r`, one of this file's references; `at` None: see [`foot`].
pub fn resolve(ctx: &Context, g: &ViewGeometry, r: &PointRef) -> Option<P2> {
    match r {
        PointRef::Cut { body, name, plane, k } => {
            let b = ctx.body(body)?;
            Look::all(g).iter().find_map(|l| l.corner(b, name, *plane, *k))
        }
        PointRef::OnLine { body, line, at } => {
            let [a, b] = line_in_view(ctx, g, body, line)?;
            let t = (*at)?;
            Some([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t])
        }
        _ => None,
    }
}

/// Where the square from `p` to the line `r` is on meets it.
pub fn foot(ctx: &Context, g: &ViewGeometry, r: &PointRef, p: P2) -> Option<P2> {
    let PointRef::OnLine { body, line, .. } = r else { return None };
    let [a, b] = line_in_view(ctx, g, body, line)?;
    Some(super::build::foot_on_line(p, a, b))
}

/// What holds point `p` of an exact view when a dimension measures along `dir` there (None: in any direction): a line
/// square to it, else (not for a `leg`) the point itself. `reach`: how far off it may lie.
fn holder(ctx: &Context, g: &ViewGeometry, part: Option<&BodyId>, n: &Needed, reach: f64) -> Option<PointRef> {
    let (p, dir) = (n.p, n.dir);
    let held = |r: &PointRef| super::views::resolve_in_view(ctx, g, r).is_some_and(|(q, _)| len(sub(p, q)) < reach);
    let lines = lines_at(ctx, g, part, p, reach);
    let on = |square: bool| {
        lines.iter().find_map(|(body, line, [a, b])| {
            let d = sub(*b, *a);
            let t = dot(sub(p, *a), d) / dot(d, d);
            let end = [0.0, 1.0].into_iter().find(|e| (t - e).abs() * len(d) < reach);
            let seen = || !matches!(line, ViewLine::Rim(_)) || drawn(g, [*a, *b], false);
            let fits = if square { dir.is_some_and(|u| unit(d).is_some_and(|d| dot(d, u).abs() < SQUARE)) && seen() } else { end.is_some() && !matches!(line, ViewLine::Axis(_)) };
            let r = PointRef::OnLine { body: body.clone(), line: line.clone(), at: Some(end.unwrap_or(t)) };
            (fits && held(&r)).then_some(r)
        })
    };
    if let Some(r) = on(true) {
        return Some(r);
    }
    if n.leg {
        return None;
    }
    let snap = || g.snaps.iter().filter(|s| same(s.p, p)).filter_map(|s| s.point.clone()).find(held);
    let end = || g.model_edges.iter().flat_map(|m| m.ends.iter().flatten()).filter(|(_, q)| same(*q, p)).map(|(r, _)| r.clone()).find(held);
    corner_at(ctx, g, part, p).filter(held).or_else(snap).or_else(end).or_else(|| on(false))
}

/// The nearest drawn line square to what `n` measures that runs towards its point, which lies beyond the line's end.
fn beyond(ctx: &Context, g: &ViewGeometry, part: Option<&BodyId>, n: &Needed) -> Option<PointRef> {
    let dir = n.dir?;
    let mut best: Option<(f64, PointRef)> = None;
    each_line(ctx, g, part, None, &mut |rank, (body, line, [a, b])| {
        let Some(u) = unit(sub(b, a)) else { return };
        let (p, l) = (sub(n.p, a), len(sub(b, a)));
        let t = dot(p, u);
        let gap = (-t).max(t - l);
        if rank < AXES && cross(u, p).abs() < SAME && dot(u, dir).abs() < SQUARE && best.as_ref().is_none_or(|x| gap < x.0) && drawn(g, [a, b], true) {
            best = Some((gap, PointRef::OnLine { body, line, at: Some(t / l) }));
        }
    });
    best.map(|x| x.1)
}

/// The two sides of the one round face a linear dimension `p`-`q` measured square across before the part changed: the
/// face whose axis still runs midway between them at their place. None: no such face, or more than one size of them.
fn sides_around(ctx: &Context, g: &ViewGeometry, part: Option<&BodyId>, p: P2, q: P2) -> Option<[PointRef; 2]> {
    let u = unit(sub(q, p))?;
    let mid = [(p[0] + q[0]) * 0.5, (p[1] + q[1]) * 0.5];
    let mut found: Option<(f64, [PointRef; 2])> = None;
    for (body, line, [a, b]) in lines_about(ctx, g, part, mid) {
        let Some(d) = unit(sub(b, a)) else { continue };
        let (off, t) = (dot(sub(a, mid), u), dot(sub(mid, a), d));
        if dot(d, u).abs() > SQUARE || off.abs() < SAME || t < -SAME || t > len(sub(b, a)) + SAME {
            continue;
        }
        let other = match &line {
            ViewLine::Side { face, side } => ViewLine::Side { face: face.clone(), side: -side },
            ViewLine::Cut { face, plane, side } if *side != 0 => ViewLine::Cut { face: face.clone(), plane: *plane, side: -side },
            _ => continue,
        };
        if !line_in_view(ctx, g, &body, &other).is_some_and(|[c, _]| (dot(sub(c, mid), u) + off).abs() < SAME) {
            continue;
        }
        match &found {
            Some((size, _)) if (size - off.abs()).abs() < SAME => continue,
            Some(_) => return None,
            None => {}
        }
        let at = Some(t / len(sub(b, a)));
        let [near, far] = [line, other].map(|line| PointRef::OnLine { body: body.clone(), line, at });
        found = Some((off.abs(), if off < 0.0 { [near, far] } else { [far, near] }));
    }
    found.map(|f| f.1)
}

/// The corner a cut makes at `p`.
fn corner_at(ctx: &Context, g: &ViewGeometry, part: Option<&BodyId>, p: P2) -> Option<PointRef> {
    if g.cut_planes.is_empty() {
        return None;
    }
    let looks = Look::all(g);
    for b in view_bodies(ctx, part).into_iter().filter(|b| about(b, &looks, p)) {
        for (i, e) in b.shape.edges().iter().enumerate() {
            for (plane, l) in (0..g.cut_planes.len().min(255) as u8).flat_map(|plane| looks.iter().map(move |l| (plane, l))) {
                let Some((o, n)) = cut_plane(g, plane).filter(|_| l.cuts(plane)) else { continue };
                if let Some((k, _)) = crossings(e, o, n).into_iter().find(|(_, q)| same(l.project(*q), p)) {
                    return Some(PointRef::Cut { body: b.id.clone(), name: (**b.edges.get(i)?).clone(), plane, k });
                }
            }
        }
    }
    None
}

/// Whether `p` can be on the body.
fn about(b: &Body, looks: &[Look], p: P2) -> bool {
    let Ok(bb) = b.shape.bounding_box(false) else { return true };
    let (c, r) = ((bb.min + bb.max) * 0.5, (bb.max - bb.min).length() * 0.5 + SAME);
    looks.iter().any(|l| len(sub(l.project(c), p)) <= r)
}

type Found = (BodyId, ViewLine, [P2; 2]);

/// The straight lines of the view through `p`, the seen ones first; of those edges first, then outlines (a part's
/// outside before its holes), a cut's lines and axes.
fn lines_at(ctx: &Context, g: &ViewGeometry, part: Option<&BodyId>, p: P2, reach: f64) -> Vec<Found> {
    let mut out: Vec<(f64, bool, u8, Found)> = Vec::new();
    each_line(ctx, g, part, Some(p), &mut |rank, line| {
        let [a, b] = line.2;
        let Some(u) = unit(sub(b, a)) else { return };
        let (off, t) = (cross(u, sub(p, a)).abs(), dot(sub(p, a), u));
        if off < reach && t > -reach && t < len(sub(b, a)) + reach && (rank == AXES || matches!(line.1, ViewLine::Rim(_)) || drawn(g, line.2, false)) {
            out.push((if off < SAME { 0.0 } else { off }, rank != AXES && !drawn(g, line.2, true), rank, line));
        }
    });
    out.sort_by(|a, b| a.0.total_cmp(&b.0).then((a.1, a.2).cmp(&(b.1, b.2))));
    out.into_iter().map(|(_, _, _, l)| l).collect()
}

/// The seen outlines and cut lines of round faces on the parts about `p`.
fn lines_about(ctx: &Context, g: &ViewGeometry, part: Option<&BodyId>, p: P2) -> Vec<Found> {
    let mut out = Vec::new();
    each_line(ctx, g, part, Some(p), &mut |rank, line| {
        if (1..AXES).contains(&rank) && drawn(g, line.2, true) {
            out.push(line);
        }
    });
    out
}

const AXES: u8 = 4;

/// The straight lines of the parts about `p` (None: of all), each with its rank.
fn each_line(ctx: &Context, g: &ViewGeometry, part: Option<&BodyId>, p: Option<P2>, f: &mut dyn FnMut(u8, Found)) {
    let looks = Look::all(g);
    for b in view_bodies(ctx, part).into_iter().filter(|b| p.is_none_or(|p| about(b, &looks, p))) {
        let mut add = |rank: u8, line: ViewLine| {
            if let Some(l) = looks.iter().find_map(|l| l.line(b, &line)) {
                f(rank, (b.id.clone(), line, l));
            }
        };
        for m in g.model_edges.iter().filter(|m| m.body == b.id && !m.seam) {
            match m.geom {
                EdgeGeom::Line { .. } => add(0, ViewLine::Edge((*m.name).clone())),
                EdgeGeom::Circle { face_on: false, .. } => add(0, ViewLine::Rim((*m.name).clone())),
                _ => {}
            }
        }
        for (i, f) in b.shape.faces().iter().enumerate() {
            let Some(name) = b.faces.get(i) else { continue };
            let face = || (**name).clone();
            let round = matches!(f.face_surface(), Ok(Surface::Cylinder { .. } | Surface::Cone { .. }));
            let outside = if round && is_hole(f) { 2 } else { 1 };
            let sides: &[i8] = if round { &[1, -1] } else { &[0] };
            for side in sides {
                if round {
                    add(outside, ViewLine::Side { face: face(), side: *side });
                }
                for plane in 0..g.cut_planes.len().min(255) as u8 {
                    add(3, ViewLine::Cut { face: face(), plane, side: *side });
                }
            }
            if round {
                add(AXES, ViewLine::Axis(face()));
            }
        }
    }
}

/// A point of an annotation that its number depends on.
struct Needed {
    slot: u8,
    p: P2,
    /// The direction measured there (None: the point itself).
    dir: Option<P2>,
    /// The slot of the point it lies square from.
    from: Option<u8>,
    /// A leg of an angle: the line through it counts.
    leg: bool,
}

impl Needed {
    fn point(slot: u8, p: P2, dir: Option<P2>) -> Needed {
        Needed { slot, p, dir, from: None, leg: false }
    }
}

/// The points of `a` no reference holds and its number depends on (`rotation`: the view's).
fn unheld(a: &Annotation, rotation: f64) -> Vec<Needed> {
    let has = |s: u8| a.refs.iter().any(|r| r.slot == s);
    let points = match &a.kind {
        AnnotationKind::LinearDimension { a: p, b: q, orientation, .. } => {
            let dir = match orientation {
                DimOrientation::Aligned => unit(sub(*q, *p)),
                DimOrientation::Horizontal => Some(rotate2([1.0, 0.0], -rotation)),
                _ => Some(rotate2([0.0, 1.0], -rotation)),
            };
            let square = |slot, p, from| Needed { from: (*orientation == DimOrientation::Aligned).then_some(from), ..Needed::point(slot, p, dir) };
            [(0, 10, square(0, *p, 1)), (1, 11, square(1, *q, 0))].into_iter().filter(|(_, circle, _)| !has(*circle)).map(|(_, _, n)| n).collect()
        }
        AnnotationKind::AngularDimension { vertex, a: p, b: q, three_point: true, .. } => vec![Needed::point(0, *vertex, None), Needed::point(1, *p, None), Needed::point(2, *q, None)],
        AnnotationKind::AngularDimension { vertex, a: p, b: q, .. } if !has(0) => {
            let leg = |slot, p: P2| Needed { leg: true, ..Needed::point(slot, p, unit(sub(p, *vertex)).map(|d| [-d[1], d[0]])) };
            vec![leg(1, *p), leg(2, *q)]
        }
        AnnotationKind::ArcLengthDimension { a: p, b: q, .. } => vec![Needed::point(1, *p, None), Needed::point(2, *q, None)],
        AnnotationKind::OrdinateDimension { origin, point, horizontal, .. } => {
            let dir = Some(if *horizontal { [1.0, 0.0] } else { [0.0, 1.0] });
            vec![Needed::point(0, *origin, dir), Needed::point(1, *point, dir)]
        }
        AnnotationKind::OrdinateGroup { origin, points, horizontal, .. } => {
            let dir = Some(if *horizontal { [1.0, 0.0] } else { [0.0, 1.0] });
            std::iter::once(origin).chain(points).take(100).enumerate().map(|(i, p)| Needed::point(i as u8, *p, dir)).collect()
        }
        AnnotationKind::ChamferDimension { a: p, b: q, c, d, .. } => [p, q, c, d].into_iter().enumerate().map(|(i, p)| Needed::point(i as u8, *p, None)).collect(),
        AnnotationKind::MaxMinDimension { a: p, ra, b: q, rb, .. } => {
            let mut v = Vec::new();
            if *ra <= 0.0 {
                v.push(Needed::point(0, *p, None));
            }
            if *rb <= 0.0 && !has(2) {
                v.push(Needed::point(1, *q, None));
            }
            v
        }
        AnnotationKind::ForeshortenedDiameter { axis, edge, .. } => {
            let dir = unit(sub(axis[1], axis[0])).map(|d| [-d[1], d[0]]);
            vec![Needed::point(0, axis[0], dir), Needed::point(1, axis[1], dir), Needed::point(2, *edge, dir)]
        }
        AnnotationKind::VirtualSharp { a1, b1, a2, b2, .. } => [a1, b1, a2, b2].into_iter().enumerate().map(|(i, p)| Needed::point(i as u8, *p, None)).collect(),
        _ => Vec::new(),
    };
    points.into_iter().filter(|n| !has(n.slot)).collect()
}

/// The circle a radius, a diameter or an arc's length is of, where no reference holds it.
fn unheld_circle(a: &Annotation) -> Option<(P2, f64)> {
    let circle = match &a.kind {
        AnnotationKind::RadialDimension { center, radius, .. } | AnnotationKind::ArcLengthDimension { center, radius, .. } | AnnotationKind::ForeshortenedRadial { center, radius, .. } => (*center, *radius),
        _ => return None,
    };
    (!a.refs.iter().any(|r| r.slot == 0)).then_some(circle)
}

/// The point as far from `p` along `dir` as `q` is.
fn across(p: P2, q: P2, dir: P2) -> P2 {
    let t = dot(sub(q, p), dir);
    [p[0] + dir[0] * t, p[1] + dir[1] * t]
}

/// Whether [`hold_annotation`] may find something to hold `a` by.
pub fn is_unheld(a: &Annotation) -> bool {
    !a.loose && a.kind.view().is_some() && (unheld_circle(a).is_some() || !unheld(a, 0.0).is_empty())
}

/// Ties `a` to what it was placed on in `g`, the exact view it was measured in, wherever no reference does. `draft`: it
/// was placed while the view was a draft, whose outlines lie a little off. `others`: the sheet's annotations.
pub fn hold_annotation(ctx: &Context, g: &ViewGeometry, part: Option<&BodyId>, rotation: f64, draft: bool, others: &[Annotation], a: &mut Annotation) -> bool {
    if a.loose || !g.exact || g.frame.is_none() {
        return false;
    }
    let before = a.refs.len();
    let reach = if draft { (len(sub(g.max, g.min)) / 500.0).max(SAME) } else { SAME };
    if let Some((c, r)) = unheld_circle(a)
        && let Some(point) = g.circles().into_iter().find(|(d, s, _)| same(c, *d) && (r - s).abs() < SAME).and_then(|x| x.2)
    {
        a.refs.push(AnnotationRef { slot: 0, point });
    }
    if let AnnotationKind::LinearDimension { a: p, b: q, .. } = &a.kind
        && !draft
        && !a.unheld
        && adrift(g, rotation, a, others) == [0, 1]
        && let Some(dir) = unheld(a, rotation)[0].dir
        && let Some([near, far]) = sides_around(ctx, g, part, *p, across(*p, *q, dir))
    {
        a.refs.extend([AnnotationRef { slot: 0, point: near }, AnnotationRef { slot: 1, point: far }]);
        return true;
    }
    let needed = unheld(a, rotation);
    let mut found: Vec<(&Needed, PointRef)> = needed.iter().filter_map(|n| holder(ctx, g, part, n, reach).map(|r| (n, r))).collect();
    let held = a.refs.iter().filter(|r| r.slot < 2).count() + found.len();
    if let (AnnotationKind::LinearDimension { .. }, 1, false) = (&a.kind, held, a.unheld) {
        let free = needed.iter().find(|n| found.iter().all(|(m, _)| m.slot != n.slot));
        found.extend(free.and_then(|n| beyond(ctx, g, part, n).map(|r| (n, r))));
    }
    for (n, mut point) in found {
        let held = |s: u8| a.refs.iter().any(|r| r.slot == s);
        if let PointRef::OnLine { line, at, .. } = &mut point {
            let inside = at.is_some_and(|t| t != 0.0 && t != 1.0);
            if n.leg {
                let other = if at.is_some_and(|t| t > 0.5) { 0.0 } else { 1.0 };
                let end = if other == 0.0 { 1.0 } else { 0.0 };
                let PointRef::OnLine { body, line, .. } = point else { continue };
                a.refs.push(AnnotationRef { slot: n.slot, point: PointRef::OnLine { body: body.clone(), line: line.clone(), at: Some(end) } });
                a.refs.push(AnnotationRef { slot: n.slot + 2, point: PointRef::OnLine { body, line, at: Some(other) } });
                continue;
            }
            if inside && !matches!(line, ViewLine::Axis(_)) && n.from.is_some_and(held) {
                *at = None;
            }
        }
        a.refs.push(AnnotationRef { slot: n.slot, point });
    }
    a.refs.sort_by_key(|r| r.slot);
    let was = a.unheld;
    a.unheld |= !draft && is_unheld(a) && adrift(g, rotation, a, others).is_empty();
    a.refs.len() > before || a.unheld != was
}

/// The slots of `a` whose points nothing holds and that lie on nothing the view draws any more, so its number can't be
/// right (`others`: the sheet's annotations).
pub fn adrift(g: &ViewGeometry, rotation: f64, a: &Annotation, others: &[Annotation]) -> Vec<u8> {
    if a.loose || !g.exact || g.edges.is_empty() {
        return Vec::new();
    }
    let bolts = || others.iter().filter(|o| o.kind.view() == a.kind.view()).filter_map(|o| if let AnnotationKind::CircleCenterline { points, .. } = &o.kind { AnnotationKind::circle_centerline(points) } else { None });
    if let Some((c, r)) = unheld_circle(a) {
        let there = g.circles().into_iter().map(|(d, s, _)| (d, s)).chain(bolts()).any(|(d, s)| same(c, d) && (r - s).abs() < SAME);
        return if there { Vec::new() } else { vec![0] };
    }
    let marks: Vec<P2> = others
        .iter()
        .filter(|o| o.kind.view() == a.kind.view())
        .flat_map(|o| match &o.kind {
            AnnotationKind::VirtualSharp { a1, b1, a2, b2, .. } => AnnotationKind::line_intersection(*a1, *b1, *a2, *b2).into_iter().collect(),
            AnnotationKind::Centerline { a, b, .. } => vec![*a, *b],
            AnnotationKind::Centermark { center, .. } => vec![*center],
            _ => Vec::new(),
        })
        .chain(bolts().map(|(c, _)| c))
        .chain(g.snaps.iter().map(|s| s.p))
        .chain(g.sketch_points.iter().copied())
        .chain(g.ends.iter().map(|e| e.0))
        .collect();
    // (An ordinate's origin may be put anywhere.)
    let free = matches!(a.kind, AnnotationKind::OrdinateDimension { .. } | AnnotationKind::OrdinateGroup { .. });
    let off: Vec<Needed> = unheld(a, rotation).into_iter().filter(|n| !(free && n.slot == 0) && !is_on(g, &marks, n)).collect();
    if let (AnnotationKind::LinearDimension { .. }, [n]) = (&a.kind, &off[..])
        && is_beyond(g, n)
    {
        return Vec::new();
    }
    off.iter().map(|n| n.slot).collect()
}

/// The ends of the widest line of a circle the view doesn't look at squarely ([`rim`]).
fn wide(m: &ModelEdge) -> Option<[P2; 2]> {
    let (EdgeGeom::Circle { face_on: false, .. }, Some([c, u, v])) = (&m.geom, m.conic) else { return None };
    let half = if len(u) >= len(v) { u } else { v };
    Some([sub(c, half), [c[0] + half[0], c[1] + half[1]]])
}

/// Whether a line of the view square to what `n` measures runs towards its point.
fn is_beyond(g: &ViewGeometry, n: &Needed) -> bool {
    let Some(dir) = n.dir else { return false };
    g.edges.iter().filter(|e| e.visible).flat_map(|e| e.points.windows(2)).any(|w| unit(sub(w[1], w[0])).is_some_and(|u| dot(u, dir).abs() < 1e-3 && cross(u, sub(n.p, w[0])).abs() < SAME))
}

/// Whether the view draws what `n` was placed on.
fn is_on(g: &ViewGeometry, marks: &[P2], n: &Needed) -> bool {
    if !n.leg && marks.iter().any(|q| same(*q, n.p)) {
        return true;
    }
    let square = |a: P2, b: P2| n.dir.is_some_and(|u| unit(sub(b, a)).is_some_and(|d| dot(d, u).abs() < 1e-3)) && super::views::dist_to_segment(n.p, a, b) < SAME;
    g.edges.iter().any(|e| (!n.leg && [e.points.first(), e.points.last()].into_iter().flatten().any(|q| same(*q, n.p))) || e.points.windows(2).any(|w| square(w[0], w[1])))
        || (!n.leg && g.model_edges.iter().filter_map(wide).flatten().any(|q| same(q, n.p)))
        || g.axes.iter().any(|[a, b]| square(*a, *b))
        || g.side_threads.iter().any(|(pts, _)| pts.windows(2).any(|w| square(w[0], w[1])))
        || g.bends.iter().any(|b| square(b.a, b.b) || same(b.a, n.p) || same(b.b, n.p))
}

/// An annotation with what it was found to hold.
#[derive(Clone, Debug)]
pub struct Held {
    sheet: usize,
    was: Annotation,
    refs: Vec<AnnotationRef>,
    unheld: bool,
}

/// The sheets with numbers on points that nothing holds.
pub fn sheets_to_hold(drawing: &Drawing) -> Vec<usize> {
    drawing.sheets.iter().enumerate().filter(|(_, s)| s.annotations.iter().any(is_unheld)).map(|(i, _)| i).collect()
}

/// What the numbers of sheet `si` hold in its views as `sources` make them, where nothing did ([`hold_annotation`]).
/// `drafts`: those placed on a draft.
pub fn find_held(drawing: &Drawing, si: usize, sources: &Sources, views: &HashMap<ViewId, Arc<ViewGeometry>>, drafts: &[u64]) -> Vec<Held> {
    let Some(sheet) = drawing.sheets.get(si) else { return Vec::new() };
    let one = |a: &Annotation| {
        let view = a.kind.view()?;
        let g = views.get(&view)?;
        let (key, part) = view_source(sheet, view)?;
        let mut b = a.clone();
        let held = hold_annotation(&sources.get(&key)?.context, g, part.as_ref(), view_rotation(sheet, view), drafts.contains(&a.id), &sheet.annotations, &mut b);
        held.then(|| Held { sheet: si, was: a.clone(), refs: b.refs, unheld: b.unheld })
    };
    sheet.annotations.iter().filter(|a| is_unheld(a)).filter_map(one).collect()
}

/// [`find_held`] of each of `sheets`, whose views are made where `cache` lacks them.
pub fn find_held_in(drawing: &Drawing, sheets: &[usize], sources: &Sources, cache: &ViewCache) -> Vec<Held> {
    sheets.iter().filter_map(|si| Some((*si, drawing.sheets.get(*si)?))).flat_map(|(si, sheet)| find_held(drawing, si, sources, &compute_sheet_views(drawing, sheet, sources, cache, true), &[])).collect()
}

/// Gives `drawing` what was found, but for annotations changed meanwhile.
pub fn hold(drawing: &mut Drawing, found: Vec<Held>) -> bool {
    let mut any = false;
    for h in found {
        let a = drawing.sheets.get_mut(h.sheet).and_then(|s| s.annotations.iter_mut().find(|a| a.id == h.was.id));
        if let Some(a) = a.filter(|a| a.kind == h.was.kind && a.refs == h.was.refs) {
            a.refs = h.refs;
            a.unheld = h.unheld;
            any = true;
        }
    }
    any
}
