//! A round or a chamfer deeper than the wall it lies on: it takes the corner of the hollow behind that wall too and opens
//! the hollow. OCCT's leaves the hollow as it was, its corner standing out through the new face, with an Ok.

use crate::regen::eval::FResult;
use glam::DVec3;
use noshape_kernel as k;
use noshape_kernel::{Shape, ShapeType};
use std::collections::BTreeSet;

/// Whether an edge `made` still has lies in what the blend of `edges` of `before` took off: behind both faces that met at
/// the blended edge, and out in front of the blend's own face; or `made` lost a closed hollow of it (OCCT leaves out a
/// shell that isn't all inside the outer one). `size`: the round's radius or the chamfer's distance.
pub fn reaches_through(before: &Shape, made: &k::OpResult, edges: &[usize], size: f64) -> FResult<bool> {
    if made.shape.count(ShapeType::Shell) < before.count(ShapeType::Shell) {
        return Ok(true);
    }
    let tol = (1e-3 * size).max(1e-6);
    let (old_edges, old_faces, edge_faces) = (before.edges(), before.faces(), before.edge_faces()?);
    let (faces, made_edges, made_faces_of) = (made.shape.faces(), made.shape.edges(), made.shape.edge_faces()?);
    let boxes: Vec<_> = made_edges.iter().map(|e| e.bounding_box(false).ok()).collect();
    for &e in edges {
        let (Some(edge), Some(&[a, b])) = (old_edges.get(e), edge_faces.get(e).map(|f| &f[..])) else { continue };
        let supports = [&old_faces[a as usize], &old_faces[b as usize]];
        let blend: BTreeSet<u32> = made.history.generated(0, ShapeType::Edge, e as u32).into_iter().filter(|(kind, _)| *kind == ShapeType::Face).map(|(_, f)| f).collect();
        let mut reach = edge.bounding_box(false)?;
        for f in blend.iter().filter_map(|&f| faces.get(f as usize)) {
            let b = f.bounding_box(false)?;
            (reach.min, reach.max) = (reach.min.min(b.min), reach.max.max(b.max));
        }
        for (i, other) in made_edges.iter().enumerate() {
            let near = boxes[i].as_ref().is_some_and(|b| b.min.cmple(reach.max).all() && b.max.cmpge(reach.min).all());
            if !near || made_faces_of[i].iter().any(|f| blend.contains(f)) {
                continue;
            }
            let info = other.edge_info()?;
            // (A sphere's pole: where a round is as wide as the corner it runs round.)
            if info.degenerated {
                continue;
            }
            for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
                let p = other.point_at(info.first_param + (info.last_param - info.first_param) * t)?;
                let inside = p.cmpge(reach.min).all() && p.cmple(reach.max).all();
                if inside && blend.iter().any(|&f| in_front(&faces[f as usize], p, tol)) && supports.iter().all(|s| height(s, p).is_some_and(|h| h < -tol)) {
                    return Ok(true);
                }
            }
        }
    }
    Ok(false)
}

/// How far `p` lies out from `face`, negative on the material's side.
fn height(face: &Shape, p: DVec3) -> Option<f64> {
    let foot = face.project_point(p).ok()?;
    let n = face.normal_at_uv(foot.u, foot.v).ok()?.normalize_or_zero();
    Some((p - foot.point).dot(n))
}

/// Whether `p` lies more than `tol` out in front of the middle of `face`, not beside it.
fn in_front(face: &Shape, p: DVec3, tol: f64) -> bool {
    let Ok(foot) = face.project_point(p) else { return false };
    height(face, p).is_some_and(|h| h > tol && foot.distance - h < 1e-3 * h)
}
