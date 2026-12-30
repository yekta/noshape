//! Edges turned by less than 5.7 degrees chamfered beside others: OCCT's chamfer takes them for tangent and leaves them
//! sharp. Live chamfers them as any other (hm1228-chamfer-shallow: a block's corner of 2 and 5 degrees).

use super::blend_section::{left_sharp, within_tools};
use super::detail::{all_convex, shallow_convex_edges};
use super::sheetmetal_util::{body_named, bool_named};
use crate::reference::{Role, TopoName};
use crate::regen::context::Body;
use crate::regen::eval::{EvalCtx, FResult, NamedShape};
use glam::DVec3;
use noshape_kernel as k;
use noshape_kernel::{Shape, ShapeType};
use std::collections::BTreeMap;
use std::sync::Arc;

/// A line between two planar faces: its ends, and each face with its outward normal.
type Line = ([DVec3; 2], [(u32, DVec3); 2]);

/// Three convex lines between three planes at a vertex, all picked: the corner their equal chamfers leave.
struct Corner {
    vertex: usize,
    /// Where the chamfers' offset lines cross in each of the three faces: the corner's own face goes through them.
    crossings: [DVec3; 3],
}

/// The convex `shallow` lines among the `picked` edges of `before`, chamfered by `d` with the others but left sharp in the
/// body `bi`: all of the picked edges cut off `before` instead where they can be, OCCT's corners at a shallow edge being
/// so loose that a cut along it finds nothing; else the shallow ones off `bi`. False, the body as it was, where neither
/// can be done.
pub fn cut_shallow(ev: &mut EvalCtx, bi: usize, before: &Arc<Body>, picked: &[usize], shallow: &[usize], d: f64) -> FResult<bool> {
    if ends_plainly(&before.shape, picked)? {
        let was = std::mem::replace(&mut ev.ctx.bodies[bi], before.clone());
        if cut(ev, bi, before, picked, picked, d, true).unwrap_or(false) {
            return Ok(true);
        }
        ev.ctx.bodies[bi] = was;
    }
    cut(ev, bi, before, picked, shallow, d, false)
}

/// Whether the `picked` edges end only where three convex edges meet, two of the three picked only where none is shallow.
fn ends_plainly(shape: &Shape, picked: &[usize]) -> FResult<bool> {
    for at in shape.vertex_edges()? {
        let at: Vec<usize> = at.into_iter().map(|e| e as usize).collect();
        let n = at.iter().filter(|e| picked.contains(e)).count();
        if n > 0 && (at.len() != 3 || !all_convex(shape, &at) || n == 2 && !shallow_convex_edges(shape, &at).is_empty()) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// The convex lines `edges` among the `picked` cut off along their own chamfers, and each corner of three chamfers by the
/// plane through where their offset lines cross. False, the body as it was, where one isn't such a line or an end has only
/// one of its other two edges picked, unless the chamfers' planes just `meet` there.
fn cut(ev: &mut EvalCtx, bi: usize, before: &Body, picked: &[usize], shallow: &[usize], d: f64, meet: bool) -> FResult<bool> {
    let shape = &before.shape;
    let (edges, faces, vertices, edge_faces, vertex_edges) = (shape.edges(), shape.faces(), shape.vertices(), shape.edge_faces()?, shape.vertex_edges()?);
    let shallow: Vec<usize> = shallow.iter().copied().filter(|&e| left_sharp(shape, &ev.ctx.bodies[bi].shape, std::slice::from_ref(&edges[e]))).collect();
    if shallow.is_empty() {
        return Ok(true);
    }
    let sharp: Vec<Shape> = shallow.iter().map(|&e| edges[e].clone()).collect();
    let scale = shape.bounding_box(false)?.diagonal().max(1e-9);
    let line = |e: usize| -> Option<Line> {
        let info = edges[e].edge_info().ok()?;
        let (&k::Curve::Line { .. }, &[a, b]) = (&info.curve, edge_faces.get(e)?.as_slice()) else { return None };
        let middle = (info.start + info.end) * 0.5;
        let normal = |f: u32| faces[f as usize].is_planar().then(|| faces[f as usize].normal_at_point(middle).ok()?.try_normalize()).flatten();
        Some(([info.start, info.end], [(a, normal(a)?), (b, normal(b)?)]))
    };
    let (mut tools, mut corners): (Vec<NamedShape>, Vec<Corner>) = (Vec::new(), Vec::new());
    for &e in &shallow {
        let Some(([start, end], [(_, na), (_, nb)])) = line(e) else { return Ok(false) };
        let along = (end - start).normalize();
        let into = |n: DVec3, other: DVec3| -(other - n * other.dot(n)).normalize_or_zero() * d;
        let (pa, pb) = (into(na, nb), into(nb, na));
        let section = [pa, pa + na * d, (na + nb) * d, pb + nb * d, pb].map(|p| start - along * scale + p);
        let tool = k::extrude(&k::make_face_from_wire(&k::make_polyline(&section, true)?, true)?, along * ((end - start).length() + 2.0 * scale))?.shape;
        tools.push(named(ev, tool, &[start + pa, start + pb], &before.edges[e], scale)?);
        for (vertex, at) in vertex_edges.iter().enumerate().filter(|(_, at)| at.contains(&(e as u32))) {
            let others: Vec<usize> = at.iter().map(|&o| o as usize).filter(|&o| o != e).collect();
            match others.iter().filter(|o| picked.contains(o)).count() {
                0 => continue,
                1 if meet => continue,
                2 if others.len() == 2 => {}
                _ => return Ok(false),
            }
            if corners.iter().any(|c| c.vertex == vertex) {
                continue;
            }
            let p = vertices[vertex].vertex_point()?;
            let Some(crossings) = crossings([e, others[0], others[1]].map(&line), p, d) else { return Ok(false) };
            corners.push(Corner { vertex, crossings });
        }
    }
    for c in &corners {
        let [a, b, x] = c.crossings;
        let p = vertices[c.vertex].vertex_point()?;
        let out = (b - a).cross(x - a).normalize_or_zero();
        let height = (p - a).dot(out);
        let middle = (a + b + x) / 3.0;
        let outline = c.crossings.map(|q| middle + (q - middle) * 1.5);
        let tool = k::extrude(&k::make_face_from_wire(&k::make_polyline(&outline, true)?, true)?, out * (2.0 * height))?.shape;
        tools.push(named(ev, tool, &c.crossings, &before.vertices[c.vertex], scale)?);
    }
    let body = ev.ctx.bodies[bi].clone();
    // Each takes off only what lies at its own edge or corner.
    let places = sharp.iter().chain(corners.iter().map(|c| &vertices[c.vertex]));
    let reach = corners.iter().flat_map(|c| c.crossings.map(|q| q.distance(vertices[c.vertex].vertex_point().unwrap_or(q)))).fold(0.0, f64::max);
    for (i, (tool, place)) in tools.iter().zip(places).enumerate() {
        let near = if i < sharp.len() { scale * 1e-7 } else { reach };
        let taken = k::common(&body.shape, &tool.shape)?.shape;
        if taken.solids().iter().any(|piece| k::distance(piece, place).map_or(true, |x| x.distance > near)) {
            return Ok(false);
        }
    }
    let (cut, names) = bool_named(ev, k::BooleanOp::Cut, &body_named(&body), &tools)?;
    let one = k::unify_same_domain(&cut)?;
    let count = |s: &Shape| (s.count(ShapeType::Solid), s.count(ShapeType::Face));
    let (solids, had) = count(&body.shape);
    if !one.shape.is_valid()
        || count(&one.shape) != (solids, had + tools.len())
        || left_sharp(shape, &one.shape, &sharp)
        || !within_tools(&body.shape, &one.shape, k::BooleanOp::Cut, &tools)
    {
        return Ok(false);
    }
    let names = ev.name_result(&[&NamedShape::new(cut, names).names], &one.history, &one.shape, &BTreeMap::new(), None);
    ev.replace_body(bi, one.shape, names);
    Ok(true)
}

/// `tool` with the face through all of `on` named the blend of `from`, the others generated from it.
fn named(ev: &EvalCtx, tool: Shape, on: &[DVec3], from: &Arc<TopoName>, scale: f64) -> FResult<NamedShape> {
    let role = |f: &Shape| match on.iter().all(|p| k::make_vertex(*p).and_then(|v| k::distance(&v, f)).is_ok_and(|x| x.distance < scale * 1e-9)) {
        true => Role::Blend(from.clone()),
        false => Role::Generated(from.clone()),
    };
    let names = tool.faces().iter().map(|f| Arc::new(TopoName::face(ev.feature, role(f)))).collect();
    Ok(NamedShape::new(tool, names))
}

/// Where the lines `d` inside the three `lines` meeting at `p` cross in each of the three faces between them. None unless
/// all three are convex lines between three planes.
fn crossings(lines: [Option<Line>; 3], p: DVec3, d: f64) -> Option<[DVec3; 3]> {
    let [Some(a), Some(b), Some(c)] = lines else { return None };
    let away = |l: &Line| (l.0[0] + l.0[1] - 2.0 * p).normalize_or_zero();
    let crossing = |l: &Line, m: &Line, third: &Line| {
        let &(face, normal) = l.1.iter().find(|(f, _)| m.1.iter().any(|(g, _)| f == g))?;
        // (Convex there: the third edge leaves on the inside of the face the other two share.)
        let (u, v) = (away(l), away(m));
        let sine = u.cross(v).length();
        (third.1.iter().all(|(f, _)| *f != face) && away(third).dot(normal) < -1e-9 && sine > 1e-9).then(|| p + (u + v) * (d / sine))
    };
    Some([crossing(&a, &b, &c)?, crossing(&a, &c, &b)?, crossing(&b, &c, &a)?])
}
