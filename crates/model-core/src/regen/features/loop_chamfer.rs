//! An equal chamfer round a flat face whose sides run straight up or down from it, where the walls are lower than the
//! chamfer or its strips meet (a narrow notch, a rounded corner it runs into): the tool is what the face's own prism
//! holds of the strips, each ending at its wall's far end, strips that meet in a ridge.

use super::cusp_blend::convexity;
use super::sheetmetal_util::{body_named, bool_named};
use crate::naming::Name;
use crate::reference::{Role, TopoName};
use crate::regen::eval::{names_for, EvalCtx, FResult, NamedShape};
use glam::DVec3;
use noshape_kernel as k;
use noshape_kernel::{Shape, ShapeType};
use std::collections::BTreeMap;
use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::sync::Arc;

/// Which faces [`loop_chamfer`] takes.
#[derive(Clone, Copy, PartialEq)]
pub enum Where {
    Any,
    /// Only where a wall lower than the chamfer ends at a floor.
    AtFloors,
}

enum Path {
    Line { along: DVec3, into: DVec3 },
    /// `axis` turns from the start to the end; `inward`: the face is on the centre's side.
    Arc { center: DVec3, axis: DVec3, radius: f64, inward: bool },
}

/// One picked edge's chamfer before its corners: `length` along the edge, `height` at the wall.
struct Strip {
    path: Path,
    start: DVec3,
    end: DVec3,
    length: f64,
    closed: bool,
    height: f64,
}

/// The chamfer's distance, its side of the face, and how far the strips reach over the face and past their width.
struct Cut {
    d: f64,
    up: DVec3,
    over: f64,
}

impl Strip {
    fn inset(&self, p: DVec3) -> f64 {
        match self.path {
            Path::Line { into, .. } => (p - self.start).dot(into),
            Path::Arc { center, axis, radius, inward } => {
                let out = (p - center).reject_from(axis).length() - radius;
                if inward { -out } else { out }
            }
        }
    }

    fn into(&self, p: DVec3) -> DVec3 {
        match self.path {
            Path::Line { into, .. } => into,
            Path::Arc { center, axis, inward, .. } => {
                let out = (p - center).reject_from(axis).normalize_or_zero();
                if inward { -out } else { out }
            }
        }
    }

    fn at(&self, t: f64) -> DVec3 {
        match self.path {
            Path::Line { along, .. } => self.start + along * t,
            Path::Arc { center, axis, radius, .. } => center + glam::DQuat::from_axis_angle(axis, t / radius) * (self.start - center),
        }
    }

    /// The way on past the end at `t`.
    fn onward(&self, t: f64) -> DVec3 {
        let forward = match self.path {
            Path::Line { along, .. } => along,
            Path::Arc { center, axis, .. } => axis.cross(self.at(t) - center).normalize_or_zero(),
        };
        if t > 0.0 { forward } else { -forward }
    }

    fn wedge(&self, cut: &Cut, from: f64, to: f64) -> k::Result<Shape> {
        let (d, over) = (cut.d, cut.over);
        let reach = match self.path {
            Path::Arc { radius, inward: true, .. } => (d + over).min(radius),
            _ => d + over,
        };
        let mut section = vec![(0.0, -over), (0.0, self.height)];
        if d - self.height > 1e-9 * d && d - self.height < reach {
            section.push((d - self.height, self.height));
        }
        let far = self.height.min(d - reach);
        if far > -over + 1e-9 * d {
            section.push((reach, far));
        }
        section.push((reach, -over));
        let into = self.into(self.start);
        let points: Vec<DVec3> = section.iter().map(|&(s, h)| self.start + into * s + cut.up * h).collect();
        let edges = (0..points.len()).map(|i| k::make_line(points[i], points[(i + 1) % points.len()])).collect::<k::Result<Vec<_>>>()?;
        let face = k::make_face_from_wire(&k::make_wire(&edges)?, true)?;
        Ok(match self.path {
            Path::Line { along, .. } => k::extrude_between(&face, along * from, along * to, 0.0)?.shape,
            Path::Arc { center, axis, .. } if self.closed => k::revolve(&face, center, axis, TAU)?.shape,
            Path::Arc { center, axis, radius, .. } => k::revolve_between(&face, center, axis, from / radius, to / radius)?.shape,
        })
    }

    /// The strip carried on past one of its ends by `by`.
    fn carried_on(&self, cut: &Cut, at_end: bool, by: f64) -> k::Result<Shape> {
        let by = match self.path {
            Path::Arc { radius, .. } => by.min(radius * FRAC_PI_2),
            Path::Line { .. } => by,
        };
        if at_end { self.wedge(cut, self.length, self.length + by) } else { self.wedge(cut, -by, 0.0) }
    }
}

/// Which way an edge leaves its vertex at `v`.
fn leaving(e: &Shape, v: DVec3, tol: f64) -> Option<DVec3> {
    let i = e.edge_info().ok()?;
    [(i.first_param, 1.0), (i.last_param, -1.0)].into_iter().find_map(|(t, way)| (e.point_at(t).ok()?.distance(v) <= tol).then_some(way * e.derivatives_at(t).ok()?[1].normalize_or_zero()))
}

/// The wall runs straight along `up`.
fn straight_wall(wall: &Shape, at: DVec3, up: DVec3) -> bool {
    match wall.face_surface() {
        Ok(k::Surface::Plane(_)) => wall.normal_at_point(at).is_ok_and(|n| n.normalize().dot(up).abs() < 1e-9),
        Ok(k::Surface::Cylinder { axis, .. }) => axis.normalize().cross(up).length() < 1e-9,
        _ => false,
    }
}

/// A straight piece of an edge; of a curved one also which (its edge, from, to) and how far off it is at most.
struct Piece {
    ends: [DVec3; 2],
    bow: Option<(usize, f64, f64)>,
    off: f64,
}

impl Piece {
    fn distance(&self, p: DVec3) -> f64 {
        let [a, b] = self.ends;
        let t = (p - a).dot(b - a) / (b - a).length_squared().max(f64::MIN_POSITIVE);
        (a + (b - a) * t.clamp(0.0, 1.0)).distance(p)
    }
}

/// A flat face's edges. The kernel's own test of a point on a face is wrong at some points (KERNEL-POINT-ON-FACE-WRONG).
struct Outline {
    edges: Vec<Shape>,
    pieces: Vec<Piece>,
    origin: DVec3,
    normal: DVec3,
}

impl Outline {
    const STEPS: usize = 64;

    /// `None`: not a flat face.
    fn of(face: &Shape) -> k::Result<Option<Outline>> {
        let Ok(k::Surface::Plane(plane)) = face.face_surface() else { return Ok(None) };
        let edges = face.edges();
        let mut pieces = Vec::new();
        for (i, e) in edges.iter().enumerate() {
            let info = e.edge_info()?;
            if matches!(info.curve, k::Curve::Line { .. }) {
                pieces.push(Piece { ends: [e.point_at(info.first_param)?, e.point_at(info.last_param)?], bow: None, off: 0.0 });
            } else {
                pieces.extend(Self::chords(e, i, info.first_param, info.last_param)?);
            }
        }
        Ok(Some(Outline { edges, pieces, origin: plane.origin, normal: plane.normal.normalize() }))
    }

    fn chords(edge: &Shape, index: usize, from: f64, to: f64) -> k::Result<Vec<Piece>> {
        let at = |s: usize| if s == 2 * Self::STEPS { to } else { from + (to - from) * s as f64 / (2 * Self::STEPS) as f64 };
        (0..Self::STEPS).map(|s| {
            let (t0, t1) = (at(2 * s), at(2 * s + 2));
            let ends = [edge.point_at(t0)?, edge.point_at(t1)?];
            let off = 2.0 * edge.point_at(at(2 * s + 1))?.distance(0.5 * (ends[0] + ends[1]));
            Ok(Piece { ends, bow: Some((index, t0, t1)), off })
        }).collect()
    }

    /// How far from `p` along `way` the pieces are crossed, in order.
    fn crossings<'a>(&self, pieces: impl Iterator<Item = &'a Piece>, p: DVec3, way: DVec3) -> Vec<f64> {
        let across = self.normal.cross(way);
        let mut out: Vec<f64> = pieces.filter_map(|piece| {
            let [a, b] = piece.ends.map(|end| end - p);
            let (u, v) = (a.dot(across), b.dot(across));
            ((u > 0.0) != (v > 0.0)).then(|| a.dot(way) + (b - a).dot(way) * u / (u - v))
        }).collect();
        out.sort_by(f64::total_cmp);
        out
    }

    /// Whether `p` is on the face: inside its edges, or at most `tol` from one on either side.
    fn holds(&self, p: DVec3, tol: f64) -> k::Result<bool> {
        if (p - self.origin).dot(self.normal).abs() > tol {
            return Ok(false);
        }
        let (near, far): (Vec<&Piece>, Vec<&Piece>) = self.pieces.iter().partition(|x| x.distance(p) <= x.off + tol);
        let mut fine = Vec::new();
        for piece in near {
            let Some((edge, from, to)) = piece.bow else { return Ok(true) };
            fine.extend(Self::chords(&self.edges[edge], edge, from, to)?);
        }
        if fine.iter().any(|x| x.distance(p) <= tol) {
            return Ok(true);
        }
        let crossed = self.crossings(far.into_iter().chain(&fine), p, self.normal.any_orthonormal_vector());
        Ok(crossed.iter().filter(|x| **x > 0.0).count() % 2 == 1)
    }
}

/// Whether `p` is on the face, whose `outline` is known where it is flat.
fn on_face(face: &Shape, outline: Option<&Outline>, p: DVec3, tol: f64) -> bool {
    outline.map_or_else(|| face.contains_point(p, tol), |o| o.holds(p, tol)).unwrap_or(false)
}

struct Part<'a> {
    shape: &'a Shape,
    faces: Vec<Shape>,
    all: Vec<Shape>,
    ef: Vec<Vec<u32>>,
    tol: f64,
}

impl Part<'_> {
    /// How high the wall is for the chamfer: at most `d`. `None`: not the same height all along, or no flat face at its
    /// far end. The flag: a floor there.
    fn wall_height(&self, wall: &Shape, path: &dyn Fn(f64) -> DVec3, cut: &Cut) -> FResult<Option<(f64, bool)>> {
        let samples: Vec<DVec3> = [0.03, 0.2, 0.5, 0.8, 0.97].iter().map(|&t| path(t)).collect();
        let outline = Outline::of(wall)?;
        let holds = |h: f64| samples.iter().all(|p| on_face(wall, outline.as_ref(), *p + cut.up * h, self.tol));
        if [0.3, 0.7, 1.0].iter().all(|x| holds(cut.d * x)) {
            return Ok(Some((cut.d, false)));
        }
        let mut high = 0.0f64;
        for v in wall.vertices() {
            high = high.max((v.vertex_point()? - samples[0]).dot(cut.up));
        }
        if high <= self.tol || high >= cut.d || ![0.3, 0.7, 1.0].iter().all(|x| holds(high * x)) {
            return Ok(None);
        }
        let end = samples[2] + cut.up * high;
        let level = |f: &Shape| f.vertices().first().is_some_and(|v| v.vertex_point().is_ok_and(|v| (v - end).dot(cut.up).abs() <= self.tol));
        let across = |f: &Shape| f.normal_at_point(end).is_ok_and(|n| n.normalize().dot(cut.up).abs() > 1.0 - 1e-9);
        let holds_end = |f: &Shape| on_face(f, Outline::of(f).ok().flatten().as_ref(), end, self.tol);
        let Some(foot) = self.faces.iter().find(|f| level(f) && f.is_planar() && across(f) && holds_end(f)) else { return Ok(None) };
        Ok(Some((high, foot.normal_at_point(end)?.dot(cut.up) < 0.0)))
    }

    /// The strips of `edges` round `faces[flat]`, and whether one of the walls ends at a floor the chamfer would pass.
    fn strips(&self, edges: &[usize], flat: usize, cut: &Cut) -> FResult<Option<(Vec<Strip>, bool)>> {
        let mut out = Vec::new();
        let mut floor = false;
        for &e in edges {
            let Some(&wall) = self.ef[e].iter().find(|&&f| f as usize != flat) else { return Ok(None) };
            let (edge, wall) = (&self.all[e], &self.faces[wall as usize]);
            let i = edge.edge_info()?;
            let middle = edge.point_at(0.5 * (i.first_param + i.last_param))?;
            if !straight_wall(wall, middle, cut.up) {
                return Ok(None);
            }
            // Away from the wall's material for a round that adds, into it for one that cuts.
            let out_of_wall = wall.normal_at_point(middle)?.normalize();
            let into = if out_of_wall.cross(cut.up).length() < 0.5 { return Ok(None) } else { out_of_wall * self.side(cut, flat, middle)? };
            let (path, length) = match i.curve {
                k::Curve::Line { .. } => (Path::Line { along: (i.end - i.start).normalize(), into }, i.length),
                k::Curve::Circle { center, axis, radius, .. } => {
                    let axis = axis.normalize();
                    let turn = |p: DVec3| {
                        let (a, b) = (i.start - center, p - center);
                        a.cross(b).dot(axis).atan2(a.dot(b)).rem_euclid(TAU)
                    };
                    let axis = if i.closed || turn(middle) < turn(i.end) { axis } else { -axis };
                    (Path::Arc { center, axis, radius, inward: into.dot(center - middle) > 0.0 }, i.length)
                }
                _ => return Ok(None),
            };
            let mut strip = Strip { path, start: i.start, end: i.end, length, closed: i.closed, height: cut.d };
            let Some((height, at_floor)) = self.wall_height(wall, &|t| strip.at(t * length), cut)? else { return Ok(None) };
            strip.height = height;
            floor |= at_floor;
            out.push(strip);
        }
        Ok(Some((out, floor)))
    }

    /// 1 where the face is on the side the wall looks to, -1 where it is behind it.
    fn side(&self, cut: &Cut, flat: usize, at: DVec3) -> FResult<f64> {
        Ok(if self.faces[flat].normal_at_point(at)?.dot(cut.up) > 0.0 { 1.0 } else { -1.0 })
    }

    /// Nothing but straight walls in the strips' reach, and no strip comes back onto the face past another's wall.
    fn clear(&self, strips: &[Strip], edges: &[usize], flat: usize, cut: &Cut) -> FResult<bool> {
        let face = &self.faces[flat];
        let Some(outline) = Outline::of(face)? else { return Ok(false) };
        for e in face.edges() {
            let Some(index) = self.shape.index_of(&e, ShapeType::Edge) else { return Ok(false) };
            if edges.contains(&index) {
                continue;
            }
            let Some(&other) = self.ef[index].iter().find(|&&f| f as usize != flat) else { return Ok(false) };
            let i = e.edge_info()?;
            for s in 0..=8 {
                let p = e.point_at(i.first_param + (i.last_param - i.first_param) * s as f64 / 8.0)?;
                let reached = strips.iter().any(|t| (-self.tol..cut.d).contains(&t.inset(p)));
                if reached && !straight_wall(&self.faces[other as usize], p, cut.up) {
                    return Ok(false);
                }
            }
        }
        for s in strips {
            let reach = match s.path {
                Path::Arc { radius, inward: true, .. } => cut.d.min(radius),
                _ => cut.d,
            };
            for t in [0.02, 0.15, 0.3, 0.5, 0.7, 0.85, 0.98] {
                let p = s.at(t * s.length);
                let mut out = outline.crossings(outline.pieces.iter(), p, s.into(p));
                out.retain(|x| (0.01 * reach..0.97 * reach).contains(x));
                if out.last().zip(out.first()).is_some_and(|(last, first)| last - first > 0.01 * reach) {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    /// The strips with their corners: a mitre where the face turns round a corner, run on to the next side where the
    /// picked edges end at one.
    fn solids(&self, strips: &[Strip], edges: &[usize], flat: usize, cut: &Cut) -> FResult<Option<Vec<Shape>>> {
        let face = &self.faces[flat];
        let rim: Vec<(usize, Shape)> = face.edges().into_iter().filter_map(|e| Some((self.shape.index_of(&e, ShapeType::Edge)?, e))).collect();
        let mut out = Vec::new();
        for (i, s) in strips.iter().enumerate() {
            let mut run = (0.0, s.length);
            for at_end in [false, true] {
                if s.closed {
                    continue;
                }
                let v = if at_end { s.end } else { s.start };
                let onward = s.onward(if at_end { s.length } else { 0.0 });
                let next: Vec<(usize, DVec3)> = rim.iter().filter(|(e, _)| *e != edges[i]).filter_map(|(e, x)| Some((*e, leaving(x, v, self.tol)?))).collect();
                let &[(next, away)] = next.as_slice() else { return Ok(None) };
                let mut angle = away.dot(s.into(v)).atan2(away.dot(-onward)).rem_euclid(TAU);
                if !(1e-3..TAU - 1e-3).contains(&angle) {
                    angle = if on_face(face, Outline::of(face)?.as_ref(), v + onward * (20.0 * self.tol), self.tol) { TAU } else { 0.0 };
                }
                let Some(other) = edges.iter().position(|e| *e == next) else {
                    // Past the end of the picked edges, to the next side (straight across the end at a hollow's square corner).
                    if (angle - 1.5 * PI).abs() < 1e-3 {
                        continue;
                    }
                    if angle > 170f64.to_radians() {
                        return Ok(None);
                    }
                    let more = if angle > FRAC_PI_2 { 1.1 * cut.d * (angle - FRAC_PI_2).tan() } else { 0.0 };
                    if at_end { run.1 += more } else { run.0 -= more }
                    continue;
                };
                let turn = angle - PI;
                if turn <= 1e-6 || other < i {
                    continue;
                }
                if turn < 1e-3 || turn > 160f64.to_radians() {
                    return Ok(None);
                }
                let by = 2.0 * cut.d * (0.5 * turn).tan();
                let o = &strips[other];
                let other_end = o.end.distance(v) <= self.tol;
                out.push(k::common(&s.carried_on(cut, at_end, by)?, &o.carried_on(cut, other_end, by)?)?.shape);
            }
            out.push(s.wedge(cut, run.0, run.1)?);
        }
        Ok(Some(out))
    }
}

/// What `flat`'s prism holds of the strips. `None`: no valid solid, or a strip's own part isn't in it.
fn joined(solids: &[Shape], strips: &[Strip], flat: &Shape, cut: &Cut, tol: f64) -> k::Result<Option<Shape>> {
    let whole = k::fuse_all(solids, &k::BooleanOptions::default())?.shape;
    let prism = k::extrude(flat, cut.up * (1.1 * cut.d))?.shape;
    let tool = k::unify_same_domain(&k::common(&prism, &whole)?.shape)?.shape;
    let (count, valid) = (tool.count(ShapeType::Solid), tool.is_valid());
    let outline = Outline::of(flat)?;
    let mut missing = 0;
    for s in strips {
        for t in [0.07, 0.31, 0.5, 0.69, 0.93] {
            let on = s.at(t * s.length);
            for (inset, high) in [(0.05, 0.5), (0.45, 0.45), (0.9, 0.05)] {
                let p = on + s.into(on) * (inset * cut.d);
                let held = high * cut.d < s.height && on_face(flat, outline.as_ref(), p, tol);
                missing += usize::from(held && tool.classify_point(p + cut.up * (high * cut.d), tol)? == k::PointClass::Outside);
            }
        }
    }
    if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
        eprintln!("loop chamfer: over {:.3}, {} pieces, {count} solids, valid {valid}, {missing} points missing", cut.over / cut.d, solids.len());
    }
    Ok((count > 0 && valid && missing == 0).then_some(tool))
}

/// The flat faces all of `edges` lie round, and whether the edges stand out. `None`: no such face, or edges of both kinds.
fn round_a_flat<'a>(shape: &'a Shape, edges: &[usize]) -> FResult<Option<(Part<'a>, Vec<usize>, bool)>> {
    let (&[first, ..], 1) = (edges, shape.count(ShapeType::Solid)) else { return Ok(None) };
    let scale = shape.bounding_box(false)?.diagonal().max(1e-9);
    let part = Part { shape, faces: shape.faces(), all: shape.edges(), ef: shape.edge_faces()?, tol: scale * 1e-7 };
    let flats: Vec<usize> = part.ef[first].iter().map(|&f| f as usize).filter(|&f| part.faces[f].is_planar() && edges.iter().all(|&e| part.ef[e].len() == 2 && part.ef[e].contains(&(f as u32)))).collect();
    let bends = |e: usize| convexity(shape, &part.faces, &part.ef[e], &part.all[e], scale * 1e-5);
    let convex = bends(first).filter(|c| edges.iter().all(|&e| bends(e) == Some(*c)));
    Ok(convex.map(|c| (part, flats, c)))
}

/// Whether a chamfer `d` wide would pass the floor one of its walls ends at.
pub fn passes_a_floor(shape: &Shape, edges: &[usize], d: f64) -> FResult<bool> {
    let Some((part, flats, convex)) = round_a_flat(shape, edges)? else { return Ok(false) };
    for flat in flats {
        let normal = part.faces[flat].normal_at_point(part.all[edges[0]].edge_info()?.start)?.normalize();
        let cut = Cut { d, up: if convex { -normal } else { normal }, over: 0.0 };
        if part.strips(edges, flat, &cut)?.is_some_and(|(_, floor)| floor) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Chamfers `edges` `d` on both sides. False, nothing done: another shape, or not one valid solid with just the strips gone (or added).
pub fn loop_chamfer(ev: &mut EvalCtx, bi: usize, edges: &[usize], d: f64, at: Where) -> FResult<bool> {
    let body = ev.ctx.bodies[bi].clone();
    let shape = &body.shape;
    let Some((part, flats, convex)) = round_a_flat(shape, edges)? else { return Ok(false) };
    let first = edges[0];
    for flat in flats {
        let normal = part.faces[flat].normal_at_point(part.all[first].edge_info()?.start)?.normalize();
        let cut = Cut { d, up: if convex { -normal } else { normal }, over: 0.05 * d };
        let Some((strips, floor)) = part.strips(edges, flat, &cut)? else { continue };
        if (at == Where::AtFloors && !floor) || !part.clear(&strips, edges, flat, &cut)? {
            continue;
        }
        let mut tool = None;
        for over in [0.05, 0.083, 0.137] {
            let cut = Cut { over: over * d, ..cut };
            let Some(solids) = part.solids(&strips, edges, flat, &cut)? else { break };
            tool = joined(&solids, &strips, &part.faces[flat], &cut, part.tol).unwrap_or_else(|e| {
                if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
                    eprintln!("loop chamfer: over {over}: {e}");
                }
                None
            });
            if tool.is_some() {
                break;
            }
        }
        let Some(tool) = tool else { continue };
        let chamfered = |f: &Shape| {
            let outline: Vec<DVec3> = f.edges().iter().filter_map(|e| e.edge_info().ok().map(|i| (e, i))).flat_map(|(e, i)| [0.0, 0.5, 1.0].map(|t| e.point_at(i.first_param + (i.last_param - i.first_param) * t))).filter_map(Result::ok).collect();
            strips.iter().position(|s| outline.iter().all(|p| (s.inset(*p) + (*p - s.start).dot(cut.up) - d).abs() <= 10.0 * part.tol))
        };
        let side: Name = Arc::new(TopoName::face(ev.feature, Role::Generated(body.edges[first].clone())));
        let names = tool.faces().iter().map(|f| chamfered(f).map_or(side.clone(), |i| Arc::new(TopoName::face(ev.feature, Role::Blend(body.edges[edges[i]].clone()))))).collect();
        let op = if convex { k::BooleanOp::Cut } else { k::BooleanOp::Fuse };
        if apply_tools(ev, bi, op, &[NamedShape::new(tool, names)])? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The part with `tools` (apart from each other, and wholly inside or outside it) cut away or added. False, nothing done:
/// not one valid solid with just their volume gone or added.
pub(super) fn apply_tools(ev: &mut EvalCtx, bi: usize, op: k::BooleanOp, tools: &[NamedShape]) -> FResult<bool> {
    let body = ev.ctx.bodies[bi].clone();
    let (shape, names) = bool_named(ev, op, &body_named(&body), tools)?;
    let un = k::unify_same_domain(&shape)?;
    let own = tools.iter().map(|t| t.shape.volume().map(f64::abs)).sum::<k::Result<f64>>()?;
    let changed = (un.shape.volume()? - body.shape.volume()?).abs();
    let (solids, valid) = (un.shape.count(ShapeType::Solid), un.shape.is_valid());
    if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
        eprintln!("blend tools: {op:?} {} of {:.6} mm3, the part changed {:.6}, {solids} solids, valid {valid}", tools.len(), own * 1e9, changed * 1e9);
    }
    if solids != 1 || !valid || (changed - own).abs() > 1e-5 * own {
        return Ok(false);
    }
    let names = ev.name_result(&[&names_for(&shape, names)], &un.history, &un.shape, &BTreeMap::new(), None);
    ev.replace_body(bi, un.shape, names);
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOL: f64 = 5e-9;

    /// The top of a 40×30×10 mm block with a 20×14 mm pocket in its middle and a round hole r 2.5 mm beside it.
    fn top() -> Shape {
        let mm = |x: f64, y: f64, z: f64| DVec3::new(x, y, z) * 1e-3;
        let block = k::make_box_corners(mm(-20.0, -15.0, 0.0), mm(20.0, 15.0, 10.0)).unwrap();
        let pocket = k::make_box_corners(mm(-10.0, -7.0, 9.5), mm(10.0, 7.0, 11.0)).unwrap();
        let hole = k::make_cylinder(&k::Plane { origin: mm(-15.0, 0.0, -1.0), x_dir: DVec3::X, normal: DVec3::Z }, 2.5e-3, 12e-3, TAU).unwrap();
        let part = k::boolean(k::BooleanOp::Cut, &[block], &[pocket, hole], &k::BooleanOptions::default()).unwrap().shape;
        let level = |f: &Shape| f.vertices().iter().all(|v| (v.vertex_point().unwrap().z - 0.01).abs() < 1e-9);
        part.faces().into_iter().find(level).unwrap()
    }

    /// A point on an edge, or within the tolerance on either side of it, is on the face; further out it isn't.
    #[test]
    fn a_point_at_a_faces_edge_is_on_it_within_the_tolerance() {
        let face = top();
        let outline = Outline::of(&face).unwrap().unwrap();
        let holds = |x: f64, y: f64| outline.holds(DVec3::new(x, y, 0.01), TOL).unwrap();
        // (x, y) in mm on an edge, and the way off the face there.
        let straight = [(20.0, 3.0, 1.0, 0.0), (-20.0, -11.3, -1.0, 0.0), (6.1, 15.0, 0.0, 1.0), (10.0, 2.0, -1.0, 0.0), (-3.3, -7.0, 0.0, 1.0)];
        let round = [0.0, 0.31, FRAC_PI_2, 2.0, PI, 4.4, 6.27].map(|t: f64| (-15.0 + 2.5 * t.cos(), 2.5 * t.sin(), -t.cos(), -t.sin()));
        for (x, y, dx, dy) in straight.into_iter().chain(round) {
            for (by, on) in [(-1e5, true), (-2.0, true), (-0.5, true), (0.0, true), (0.5, true), (2.0, false), (1e5, false)] {
                assert_eq!(holds(x * 1e-3 + dx * by * TOL, y * 1e-3 + dy * by * TOL), on, "({x}, {y}) mm, {by} tolerances off the face");
            }
        }
        for (by, on) in [(0.0, true), (0.5, true), (2.0, false)] {
            assert_eq!(holds(0.02 + by * TOL, 0.015 + by * TOL), on, "{by} tolerances past the corner");
            assert_eq!(outline.holds(DVec3::new(0.015, 0.0, 0.01 + by * TOL), TOL).unwrap(), on, "{by} tolerances above");
        }
    }

    /// Points in line with corners, and one the kernel's own test calls outside.
    #[test]
    fn a_point_in_line_with_a_faces_corners_is_told_right() {
        let face = top();
        let outline = Outline::of(&face).unwrap().unwrap();
        let on = [(12.0, 6.72), (14.0, 7.0), (14.0, -7.0), (-14.0, 7.0), (10.0, 12.0), (-10.0, -12.0), (-19.0, 0.0), (-11.0, 0.0), (-15.0, 2.6)];
        let off = [(25.0, 7.0), (-25.0, 7.0), (10.0, 20.0), (25.0, 15.0), (20.0, 20.0), (-20.0, -20.0), (0.0, 0.0), (9.0, 6.9), (-15.0, 0.0), (-16.0, -1.0)];
        for (points, want) in [(&on[..], true), (&off[..], false)] {
            for &(x, y) in points {
                assert_eq!(outline.holds(DVec3::new(x, y, 10.0) * 1e-3, TOL).unwrap(), want, "({x}, {y}) mm");
            }
        }
    }
}
