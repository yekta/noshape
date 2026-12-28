//! A face standing on steps lower than its round is wide (a key under a blind hole's ceiling): live's round takes the steps
//! whole and runs along the walls beside them alone (core/step-under-radius-1227).

use super::helpers_a::inner_point;
use super::sheetmetal_util::{body_named, bool_named};
use crate::naming::Name;
use crate::reference::{Role, TopoName};
use crate::regen::eval::{EvalCtx, FResult, NamedShape, names_for};
use glam::DVec3;
use noshape_kernel as k;
use noshape_kernel::{Shape, ShapeType};
use std::collections::BTreeMap;
use std::sync::Arc;

struct Steps {
    /// The face rounded, its plane's normal and a point inside it.
    top: Shape,
    normal: DVec3,
    inside: DVec3,
    /// Its edges over the steps, and the floors beside those, with their depths.
    edges: Vec<Shape>,
    floors: Vec<(usize, f64)>,
}

/// Rounds a planar face whose edges `picked` are, where its outside edges stand on steps lower than `radius` with floors
/// that end at the walls round the face: the floors filled up to the face, then its rim rounded. False, and the part as
/// it was, where it isn't one, or where the round doesn't reach over every step.
pub fn round_over_steps(ev: &mut EvalCtx, bi: usize, picked: &[usize], radius: f64) -> FResult<bool> {
    let body = ev.ctx.bodies[bi].clone();
    let Some(steps) = steps_under(&body.shape, picked, radius)? else { return Ok(false) };
    let faces = body.shape.faces();
    let mut fill = Vec::new();
    for &(f, depth) in &steps.floors {
        let prism = k::extrude(&faces[f], steps.normal * depth)?.shape;
        let names = prism.faces().iter().map(|_| Arc::new(TopoName::face(ev.feature, Role::Generated(body.faces[f].clone())))).collect();
        fill.push(NamedShape::new(prism, names));
    }
    let (shape, names) = bool_named(ev, k::BooleanOp::Fuse, &body_named(&body), &fill)?;
    let filled = k::unify_same_domain(&shape)?;
    let names = ev.name_result(&[&names_for(&shape, names)], &filled.history, &filled.shape, &BTreeMap::new(), None);
    let filled = filled.shape;
    let tol = 1e-4 * radius;
    let Some(top) = filled.faces().into_iter().find(|f| f.is_planar() && f.contains_point(steps.inside, tol).unwrap_or(false)) else { return Ok(false) };
    let rim: Vec<Shape> = top.edges();
    let round = k::fillet_checked(&filled, &rim, &vec![radius; rim.len()])?;
    if round.shape.count(ShapeType::Solid) != body.shape.count(ShapeType::Solid) || !round.shape.is_valid() {
        return Ok(false);
    }
    // What is left of the face lies within it as it was, clear of every step.
    let mut left = 0;
    for f in round.shape.faces().iter().filter(|f| f.is_planar()) {
        let Some(p) = inner_point(f) else { continue };
        if (p - steps.inside).dot(steps.normal).abs() > tol || f.normal_at_point(p)?.normalize_or_zero().dot(steps.normal) < 0.9999 {
            continue;
        }
        if !steps.top.contains_point(p, tol)? {
            if k::distance(f, &top)?.distance < tol {
                return Ok(false);
            }
            continue;
        }
        for e in &steps.edges {
            if k::distance(f, e)?.distance < tol {
                return Ok(false);
            }
        }
        left += 1;
    }
    if left != 1 {
        return Ok(false);
    }
    let blend = |n: &Name| Role::Blend(n.clone());
    let names = ev.name_result(&[&names_for(&filled, names)], &round.history, &round.shape, &BTreeMap::new(), Some(&blend));
    ev.replace_body(bi, round.shape, names);
    Ok(true)
}

fn steps_under(shape: &Shape, picked: &[usize], radius: f64) -> FResult<Option<Steps>> {
    let (edges, faces, edge_faces) = (shape.edges(), shape.faces(), shape.edge_faces()?);
    let face_edges = |f: usize| edge_faces.iter().enumerate().filter(|(_, fs)| fs.contains(&(f as u32))).map(|(e, _)| e).collect::<Vec<_>>();
    let other = |e: usize, f: usize| edge_faces[e].iter().map(|&x| x as usize).find(|&x| x != f);
    let Some(&first) = picked.first() else { return Ok(None) };
    let whole = |f: usize| {
        let own = face_edges(f);
        own.len() == picked.len() && own.iter().all(|e| picked.contains(e))
    };
    let Some(top) = edge_faces.get(first).into_iter().flatten().map(|&f| f as usize).find(|&f| faces[f].is_planar() && whole(f)) else { return Ok(None) };
    let Some(inside) = inner_point(&faces[top]) else { return Ok(None) };
    let normal = faces[top].normal_at_point(inside)?.normalize_or_zero();
    // The sides below the face's outside edges, and the walls its inside ones run along.
    let (mut sides, mut walls) = (Vec::new(), Vec::new());
    for &e in picked {
        let Some(side) = other(e, top) else { return Ok(None) };
        let info = edges[e].edge_info()?;
        let p = edges[e].point_at(0.5 * (info.first_param + info.last_param))?;
        let out = faces[side].normal_at_point(p)?.normalize_or_zero();
        let near = 1e-3 * radius;
        let (behind, before) = (faces[top].contains_point(p - out * near, 0.1 * near)?, faces[top].contains_point(p + out * near, 0.1 * near)?);
        match (behind, before) {
            (true, false) if faces[side].is_planar() && out.dot(normal).abs() < 1e-6 => sides.push((e, side)),
            (false, true) => walls.push(side),
            _ => return Ok(None),
        }
    }
    if sides.is_empty() || walls.is_empty() {
        return Ok(None);
    }
    let mut floors: Vec<(usize, f64)> = Vec::new();
    for &(e, side) in &sides {
        let mut found = false;
        for f in face_edges(side).into_iter().filter(|&x| x != e).filter_map(|x| other(x, side)) {
            if !faces[f].is_planar() || walls.contains(&f) {
                continue;
            }
            let Some(p) = inner_point(&faces[f]) else { return Ok(None) };
            let depth = (inside - p).dot(normal);
            if faces[f].normal_at_point(p)?.normalize_or_zero().dot(normal) < 1.0 - 1e-9 || depth <= 0.0 || depth >= radius {
                return Ok(None);
            }
            found = true;
            if !floors.iter().any(|x| x.0 == f) {
                floors.push((f, depth));
            }
        }
        if !found {
            return Ok(None);
        }
    }
    // (A floor running on past the walls, a plate under a low pad, isn't the round's to take.)
    let enclosed = |f: usize| face_edges(f).into_iter().all(|e| other(e, f).is_some_and(|s| walls.contains(&s) || sides.iter().any(|x| x.1 == s)));
    if !floors.iter().all(|x| enclosed(x.0)) {
        return Ok(None);
    }
    let over = sides.iter().map(|x| edges[x.0].clone()).collect();
    Ok(Some(Steps { top: faces[top].clone(), normal, inside, edges: over, floors }))
}
