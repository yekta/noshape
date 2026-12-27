//! Sheet metal operations on existing walls: Make joint / Modify joint
//! (03c SM-10, SM-11), Tab (SM-04), Bend (SM-07), Bend relief (SM-14) and
//! Corner break (SM-13).
//!
//! Bends at sharp wall corners are made by filleting the corner's convex
//! edge with `R + T` and its concave edge with `R` (concentric, so the
//! region between is a true bend); modifying a bend removes its faces with
//! the kernel's defeaturing (restoring the virtual sharp) and re-bends.
//! Rips are thin slabs cut through the corner.

use super::helpers_a::index_of_body;
use super::sheetmetal_util::*;
use crate::naming::Name;
use crate::reference::{BodyId, Reference, Role, TopoName};
use crate::regen::context::Body;
use crate::regen::eval::{EvalCtx, FResult, FeatureError, NamedShape, err, sweep_names};
use crate::sheetmetal::{Bend, BendKind, BendReliefStyle, Rip, SheetMetalData, Wall};
use glam::{DMat4, DVec3};
use noshape_kernel as k;
use noshape_kernel::{Shape, ShapeType};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Walls owning the two faces adjacent to an edge (distinct walls only).
pub fn walls_at_edge(body: &Body, data: &SheetMetalData, ei: usize) -> Option<(usize, usize)> {
    let ef = body.shape.edge_faces().ok()?;
    let faces = ef.get(ei)?;
    if faces.len() != 2 {
        return None;
    }
    let (wa, _) = data.wall_of_face(&body.faces[faces[0] as usize])?;
    let (wb, _) = data.wall_of_face(&body.faces[faces[1] as usize])?;
    (wa != wb).then_some((wa, wb))
}

/// Linear edges between faces of walls `wa` and `wb`: (edge, convex).
pub fn corner_edges(body: &Body, data: &SheetMetalData, wa: usize, wb: usize) -> Vec<(usize, bool)> {
    let Ok(ef) = body.shape.edge_faces() else { return Vec::new() };
    let mut out = Vec::new();
    for (ei, faces) in ef.iter().enumerate() {
        if faces.len() != 2 {
            continue;
        }
        let w1 = data.wall_of_face(&body.faces[faces[0] as usize]).map(|x| x.0);
        let w2 = data.wall_of_face(&body.faces[faces[1] as usize]).map(|x| x.0);
        if !((w1 == Some(wa) && w2 == Some(wb)) || (w1 == Some(wb) && w2 == Some(wa))) {
            continue;
        }
        let Ok(e) = body.shape.sub_shape(ShapeType::Edge, ei) else { continue };
        let Some((a, b)) = line_of(&e) else { continue };
        let (Ok(f1), Ok(f2)) = (body.shape.sub_shape(ShapeType::Face, faces[0] as usize), body.shape.sub_shape(ShapeType::Face, faces[1] as usize)) else { continue };
        let (Some((_, n1)), Some((_, n2))) = (plane_of(&f1), plane_of(&f2)) else { continue };
        if n1.cross(n2).length() < 1e-6 {
            continue;
        }
        let convex = is_convex(&body.shape, (a + b) * 0.5, n1, n2, data.thickness * 0.25);
        out.push((ei, convex));
    }
    out
}

/// First resolved reference-side face of a wall: (centroid, outward normal).
fn wall_plane(body: &Body, w: &Wall) -> Option<(DVec3, DVec3)> {
    let fi = *faces_named(body, &w.faces).first()?;
    plane_of(&body.shape.sub_shape(ShapeType::Face, fi).ok()?)
}

/// Onshape keeps a bend's side faces apart from its walls' (live G34d: 12
/// planes and 2 cylinders for two walls and a bend): the side faces are
/// split where the bend meets the walls, by the radial segments joining the
/// inner and outer cylinders' corners.
fn split_bend_sides(ev: &mut EvalCtx, bi: usize, inner: &Name, outer: &Name) -> FResult<()> {
    let body = ev.ctx.bodies[bi].clone();
    let (Some(&fi), Some(&fo)) = (faces_named(&body, std::slice::from_ref(inner)).first(), faces_named(&body, std::slice::from_ref(outer)).first()) else {
        return Ok(());
    };
    let (fin, fout) = (body.shape.sub_shape(ShapeType::Face, fi)?, body.shape.sub_shape(ShapeType::Face, fo)?);
    let k::Surface::Cylinder { origin, axis, .. } = fin.face_surface()? else { return Ok(()) };
    let axis = axis.normalize();
    let corners = |f: &Shape| -> Vec<DVec3> { f.vertices().iter().filter_map(|v| v.vertex_point().ok()).collect() };
    let outs = corners(&fout);
    let mut segments = Vec::new();
    for vi in corners(&fin) {
        let radial = (vi - origin) - axis * (vi - origin).dot(axis);
        if radial.length() < 1e-12 {
            continue;
        }
        let radial = radial.normalize();
        if let Some(vo) = outs.iter().find(|&&vo| {
            let d = vo - vi;
            d.dot(radial) > 0.0 && (d - radial * d.dot(radial)).length() < 1e-9
        }) {
            segments.push(k::make_line(vi, *vo)?);
        }
    }
    if segments.is_empty() {
        return Ok(());
    }
    let res = k::imprint(&body.shape, &segments).map_err(|e| fe(format!("The bend could not be made: {e}")))?;
    if res.shape.count(ShapeType::Face) <= body.shape.count(ShapeType::Face) {
        return Ok(());
    }
    let names = ev.name_result(&[&body.shape_names()], &res.history, &res.shape, &BTreeMap::new(), None);
    ev.replace_body(bi, res.shape, names);
    Ok(())
}

/// Turn the sharp corner between walls `parent` and `child` into a bend.
pub fn bend_corner(ev: &mut EvalCtx, bi: usize, data: &mut SheetMetalData, parent: usize, child: usize, r: f64, kf: f64) -> FResult<()> {
    let t = data.thickness;
    if r <= 0.0 {
        return crate::regen::eval::err_at(&["radius"], "Error regenerating: a parameter is out of range.");
    }
    let body = ev.ctx.bodies[bi].clone();
    let edges = corner_edges(&body, data, parent, child);
    let convex: Vec<usize> = edges.iter().filter(|e| e.1).map(|e| e.0).collect();
    let concave: Vec<usize> = edges.iter().filter(|e| !e.1).map(|e| e.0).collect();
    if convex.len() != 1 || concave.len() != 1 {
        return crate::regen::eval::err_at(&["entities"], "Cannot add joint joining selected entities.");
    }
    let (eo, ei) = (convex[0], concave[0]);
    let shapes = [body.shape.sub_shape(ShapeType::Edge, eo)?, body.shape.sub_shape(ShapeType::Edge, ei)?];
    let res = k::fillet_radii(&body.shape, &shapes, &[r + t, r]).map_err(|e| fe(format!("The bend could not be made (radius too large?): {e}")))?;
    let names = ev.name_result(&[&body.shape_names()], &res.history, &res.shape, &BTreeMap::new(), Some(&|n: &Name| Role::Blend(n.clone())));
    ev.replace_body(bi, res.shape, names);
    let inner_name: Name = Arc::new(TopoName::face(ev.feature, Role::Blend(body.edges[ei].clone())));
    let outer_name: Name = Arc::new(TopoName::face(ev.feature, Role::Blend(body.edges[eo].clone())));
    split_bend_sides(ev, bi, &inner_name, &outer_name)?;
    let nb = ev.ctx.bodies[bi].clone();
    let inner = faces_named(&nb, std::slice::from_ref(&inner_name));
    let Some(&fi) = inner.first() else { return crate::regen::eval::err_at(&["entities"], "Cannot add joint joining selected entities.") };
    let face = nb.shape.sub_shape(ShapeType::Face, fi)?;
    let k::Surface::Cylinder { origin, axis, .. } = face.face_surface()? else { return crate::regen::eval::err_at(&["entities"], "Cannot add joint joining selected entities.") };
    let (Some((pa, na)), Some((cb, nbn))) = (wall_plane(&nb, &data.walls[parent]), wall_plane(&nb, &data.walls[child])) else {
        return crate::regen::eval::err_at(&["entities"], "Cannot add joint joining selected entities.");
    };
    let axis = axis.normalize();
    let ext = extent_along(&face, origin, axis);
    let m = measure_bend(origin, axis, r, t, pa, na, pa, nbn, cb, ext);
    data.bends.push(Bend {
        feature: ev.feature,
        kind: BendKind::Bend,
        parent,
        child: Some(child),
        origin,
        axis: m.axis,
        angle: m.angle,
        radius: r,
        k_factor: kf,
        dir_a: m.dir_a,
        radial_a: m.radial_a,
        s0: m.s0,
        s1: m.s1,
        ref_inner: m.ref_inner,
        inner_faces: current_names(&nb, &[inner_name]),
        outer_faces: current_names(&nb, &[outer_name]),
        flat: false,
        birth: 0, joint: None,
    });
    data.rips.retain(|x| !((x.a == parent && x.b == child) || (x.a == child && x.b == parent)));
    Ok(())
}

/// One rip to cut: the corner between walls `a` and `b`, EDGE / BUTT (wall
/// `a` runs through) / BUTT2 (wall `b` runs through).
pub struct RipCut {
    pub a: usize,
    pub b: usize,
    pub style: String,
}

/// A wall's frame at a corner: `u` along its reference-side ("definition")
/// face towards the corner line, `v` through the thickness.
struct WallFrame {
    u: DVec3,
    v: DVec3,
}

fn wall_frame(body: &Body, w: &Wall) -> Option<(DVec3, DVec3)> {
    faces_named(body, &w.faces).into_iter().find_map(|fi| plane_of(&body.shape.sub_shape(ShapeType::Face, fi).ok()?))
}

/// Rip sharp corners between walls the way Onshape's joints do (live G34d).
/// Each wall is its definition face thickened; the two definition planes
/// meet in a line E. In a wall's frame, wall A keeps `u <= hi_A`: an edge
/// joint stops both walls the minimal gap short of E (the outer corner stays
/// open); a butt joint lets one wall run through, over the other's
/// thickness, and stops the other the gap short of it. All corners are cut
/// at once; walls the rips separate become separate parts, each with the
/// model data of its walls (`data` becomes the first part's).
pub fn rip_corners(ev: &mut EvalCtx, bi: usize, data: &mut SheetMetalData, cuts: &[RipCut]) -> FResult<()> {
    if cuts.is_empty() {
        return Ok(());
    }
    let t = data.thickness;
    let gap = data.minimal_clearance.max(1e-6);
    let body = ev.ctx.bodies[bi].clone();
    let feature = ev.feature;
    let mut tools: Vec<NamedShape> = Vec::new();
    for (ci, cut) in cuts.iter().enumerate() {
        let edges = corner_edges(&body, data, cut.a, cut.b);
        let Some(&(key_edge, _)) = edges.first() else {
            return crate::regen::eval::err_at(&["entities"], "Cannot add joint joining selected entities.");
        };
        let (Some((pa, na)), Some((pb, nb))) = (wall_frame(&body, &data.walls[cut.a]), wall_frame(&body, &data.walls[cut.b])) else {
            return crate::regen::eval::err_at(&["entities"], "Cannot create joint between non planar walls.");
        };
        let ec = na.cross(nb);
        if ec.length() < 1e-9 {
            return crate::regen::eval::err_at(&["entities"], "Cannot add joint joining selected entities.");
        }
        let e = ec.normalize();
        // The definition planes' common line: a point on both.
        let (da, db) = (na.dot(pa), nb.dot(pb));
        let p0 = (nb.cross(ec) * da + ec.cross(na) * db) / na.dot(nb.cross(ec));
        let frame = |p: DVec3, n: DVec3| {
            let mut u = e.cross(n).normalize();
            if (p0 - p).dot(u) < 0.0 {
                u = -u;
            }
            WallFrame { u, v: -n }
        };
        let (fa, fb) = (frame(pa, na), frame(pb, nb));
        // Butt joint Direction 1 lets the wall that comes first in Onshape's
        // entity order run through (live G34d: the block's top over its +X
        // face); Direction 2 the other.
        let a_first = match (data.walls[cut.a].faces.first(), data.walls[cut.b].faces.first()) {
            (Some(x), Some(y)) => super::detail::face_order(ev, &body, x) <= super::detail::face_order(ev, &body, y),
            _ => true,
        };
        let through_a = (cut.style == "BUTT") == a_first;
        // Extent along the line: the corner's edges, past each end by T + gap.
        let (mut s0, mut s1) = (f64::INFINITY, f64::NEG_INFINITY);
        for &(ei, _) in &edges {
            let Some((a, b)) = line_of(&body.shape.sub_shape(ShapeType::Edge, ei)?) else { continue };
            for q in [a, b] {
                s0 = s0.min((q - p0).dot(e));
                s1 = s1.max((q - p0).dot(e));
            }
        }
        if s0 > s1 {
            return err("Rip edges must be linear");
        }
        let (s0, s1) = (s0 - t - gap, s1 + t + gap);
        // How far each wall keeps: hi_A, hi_B.
        let reach = |over: &WallFrame, of: &WallFrame| t * of.v.dot(over.u).max(0.0);
        let (hi_a, hi_b) = match cut.style.as_str() {
            "BUTT" | "BUTT2" if through_a => {
                let hi_a = reach(&fa, &fb);
                (hi_a, -gap + t * fa.v.dot(fb.u).min(0.0) + hi_a * fa.u.dot(fb.u).min(0.0))
            }
            "BUTT" | "BUTT2" => {
                let hi_b = reach(&fb, &fa);
                (-gap + t * fb.v.dot(fa.u).min(0.0) + hi_b * fb.u.dot(fa.u).min(0.0), hi_b)
            }
            _ => (-gap, -gap),
        };
        let h = 4.0 * (t + gap) + hi_a.abs().max(hi_b.abs());
        // A slab of a wall's thickness over u (oriented_box spans u × v, ±e).
        let slab = |f: &WallFrame, u: [f64; 2]| {
            let z = if f.u.cross(f.v).dot(e) > 0.0 { [s0, s1] } else { [-s1, -s0] };
            oriented_box(p0, f.u, f.v, u, [0.0, t], z)
        };
        let key = body.edges[key_edge].clone();
        for (k, (cut_of, keep_other)) in [((&fa, hi_a), (&fb, hi_b)), ((&fb, hi_b), (&fa, hi_a))].into_iter().enumerate() {
            let (f, hi) = cut_of;
            if hi >= h - 1e-12 {
                continue;
            }
            let remove = slab(f, [hi, h])?;
            let keep = slab(keep_other.0, [-h, keep_other.1])?;
            let tool = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&remove), std::slice::from_ref(&keep), &k::BooleanOptions::default())?.shape;
            if tool.count(ShapeType::Solid) == 0 {
                continue;
            }
            let base = 80 + (ci * 4 + k * 2) as u16;
            tools.push(tool_named(tool, |i| side_name(feature, &key, base * 16 + i as u16)));
        }
    }
    if tools.is_empty() {
        return crate::regen::eval::err_at(&["entities"], "Cannot add joint joining selected entities.");
    }
    let tool_names: Vec<Name> = tools.iter().flat_map(|t| t.names.faces.iter().cloned()).collect();
    let (shape, names) = bool_named(ev, k::BooleanOp::Cut, &body_named(&body), &tools)?;
    for cut in cuts {
        data.rips.retain(|x| !((x.a == cut.a && x.b == cut.b) || (x.a == cut.b && x.b == cut.a)));
        data.rips.push(Rip {
            feature,
            a: cut.a,
            b: cut.b,
            style: if cut.style.is_empty() { "EDGE".into() } else { cut.style.clone() },
            gap,
            other: None,
            faces: tool_names.clone(),
            birth: 0, joint: None,
        });
    }
    let pieces = solid_count(&shape).max(1);
    ev.replace_body(bi, shape, names);
    let whole = data.clone();
    for k in 0..pieces {
        let piece = piece_data(&whole, &ev.ctx.bodies[bi + k]);
        if k == 0 {
            *data = piece;
        } else {
            put_data(ev, bi + k, piece);
        }
    }
    Ok(())
}

/// A thin slot (the minimal gap wide) cut diagonally through the corner
/// between two walls: the seam of a closed sheet metal loft.
pub fn slot_rip(ev: &mut EvalCtx, bi: usize, data: &mut SheetMetalData, wa: usize, wb: usize, style: &str) -> FResult<()> {
    let t = data.thickness;
    let gap = data.minimal_clearance.max(1e-6);
    let body = ev.ctx.bodies[bi].clone();
    let edges = corner_edges(&body, data, wa, wb);
    let (Some(eo), Some(ei)) = (edges.iter().find(|e| e.1).map(|e| e.0), edges.iter().find(|e| !e.1).map(|e| e.0)) else {
        return err("The walls must meet in a sharp corner to rip");
    };
    let (Some((po0, po1)), Some((pi0, _))) = (line_of(&body.shape.sub_shape(ShapeType::Edge, eo)?), line_of(&body.shape.sub_shape(ShapeType::Edge, ei)?)) else {
        return err("Rip edges must be linear");
    };
    let e = (po1 - po0).normalize();
    let (sa, sb) = ((po0 - pi0).dot(e), (po1 - pi0).dot(e));
    let (smin, smax) = (sa.min(sb) - t, sa.max(sb) + t);
    let cross = (po0 - pi0) - e * (po0 - pi0).dot(e);
    let tool = if style == "BUTT" || style == "BUTT2" {
        let through = if style == "BUTT" { wa } else { wb };
        let ef = body.shape.edge_faces()?;
        let faces = &ef[ei];
        let fthrough = faces.iter().map(|f| *f as usize).find(|f| data.wall_of_face(&body.faces[*f]).map(|x| x.0) == Some(through));
        let Some(ft) = fthrough else { return err("The rip walls could not be found") };
        let Some((_, ni)) = plane_of(&body.shape.sub_shape(ShapeType::Face, ft)?) else { return err("Rip walls must be planar") };
        let across = cross - ni * cross.dot(ni);
        let x = across.normalize_or_zero();
        if x.length() < 0.5 {
            return err("The rip corner is degenerate");
        }
        let dz = e.dot(x.cross(ni));
        oriented_box(pi0, x, ni, [-t * 0.5, across.length() + t * 0.5], [0.0, gap], [smin * dz, smax * dz])?
    } else {
        let dist = cross.length();
        if dist < 1e-12 {
            return err("The rip corner is degenerate");
        }
        let x = cross / dist;
        let y = e.cross(x);
        oriented_box(pi0, x, y, [-t * 0.5, dist + t * 0.5], [-gap * 0.5, gap * 0.5], [smin, smax])?
    };
    let feature = ev.feature;
    let key = body.edges[eo].clone();
    let tool = tool_named(tool, |i| side_name(feature, &key, 80 + i as u16));
    let (shape, names) = bool_named(ev, k::BooleanOp::Cut, &body_named(&body), &[tool])?;
    if solid_count(&shape) > 1 {
        ev.warnings.push("The rip separated the part into several parts".into());
    }
    ev.replace_body(bi, shape, names);
    data.rips.push(Rip { birth: 0, joint: None, feature, a: wa, b: wb, style: if style.is_empty() { "EDGE".into() } else { style.to_string() }, gap, other: None, faces: Vec::new() });
    Ok(())
}

/// The model data of one part of a model that rips split: its walls (and
/// the bends, rips and flat marks on them, renumbered); a rip to a wall now
/// in another part names that wall.
pub fn piece_data(data: &SheetMetalData, body: &Body) -> SheetMetalData {
    let present = |names: &[Name]| !faces_named(body, names).is_empty();
    let mut map: Vec<Option<usize>> = Vec::with_capacity(data.walls.len());
    let mut walls = Vec::new();
    for w in &data.walls {
        let keep = present(&w.faces) || present(&w.back);
        map.push(keep.then_some(walls.len()));
        if keep {
            walls.push(w.clone());
        }
    }
    let mut out = data.clone();
    out.walls = walls;
    out.bends = data
        .bends
        .iter()
        .filter(|b| present(&b.inner_faces) || present(&b.outer_faces))
        .filter_map(|b| {
            let mut b = b.clone();
            b.parent = map.get(b.parent).copied().flatten()?;
            b.child = match b.child {
                Some(c) => Some(map.get(c).copied().flatten()?),
                None => None,
            };
            Some(b)
        })
        .collect();
    let first_face = |w: usize| data.walls.get(w).and_then(|w| w.faces.first().cloned());
    out.rips = data
        .rips
        .iter()
        .filter_map(|r| {
            let a = map.get(r.a).copied().flatten();
            let b = map.get(r.b).copied().flatten();
            let mut r2 = r.clone();
            match (a, b) {
                (Some(a), Some(b)) => {
                    r2.a = a;
                    r2.b = b;
                }
                (Some(a), None) => {
                    r2.a = a;
                    r2.b = usize::MAX;
                    r2.other = r.other.clone().or_else(|| first_face(r.b));
                }
                (None, Some(b)) => {
                    r2.a = b;
                    r2.b = usize::MAX;
                    r2.other = first_face(r.a);
                }
                (None, None) => return None,
            }
            Some(r2)
        })
        .collect();
    out.marks = data
        .marks
        .iter()
        .filter_map(|m| {
            let mut m = m.clone();
            m.wall = map.get(m.wall).copied().flatten()?;
            Some(m)
        })
        .collect();
    out
}

/// Remove a bend's faces, restoring the sharp corner between its walls.
fn unbend(ev: &mut EvalCtx, bi: usize, bend: &Bend) -> FResult<()> {
    let body = ev.ctx.bodies[bi].clone();
    let mut names = bend.inner_faces.clone();
    names.extend(bend.outer_faces.iter().cloned());
    let mut idx = faces_named(&body, &names);
    if idx.is_empty() {
        return crate::regen::eval::err_at(&["entity"], "Select a joint from an active sheet metal model.");
    }
    // The bend's own pieces of the side faces (split_bend_sides): the planar
    // faces touching both its inner and outer cylinders.
    let ef = body.shape.edge_faces()?;
    let (inner, outer) = (faces_named(&body, &bend.inner_faces), faces_named(&body, &bend.outer_faces));
    let touches = |f: usize, set: &[usize]| ef.iter().any(|fs| fs.contains(&(f as u32)) && fs.iter().any(|g| set.contains(&(*g as usize))));
    for f in 0..body.faces.len() {
        if !idx.contains(&f) && touches(f, &inner) && touches(f, &outer) && body.shape.sub_shape(ShapeType::Face, f).is_ok_and(|s| s.is_planar()) {
            idx.push(f);
        }
    }
    let faces: Vec<Shape> = idx.into_iter().filter_map(|i| body.shape.sub_shape(ShapeType::Face, i).ok()).collect();
    let res = k::delete_faces(&body.shape, &faces).map_err(|e| fe(format!("The bend could not be removed: {e}")))?;
    if solid_count(&res.shape) != 1 {
        return err("The bend could not be removed");
    }
    let names = ev.name_result(&[&body.shape_names()], &res.history, &res.shape, &BTreeMap::new(), None);
    ev.replace_body(bi, res.shape, names);
    Ok(())
}

/// First resolved (body, sub-shape) of a face or edge reference.
fn resolve_one(ev: &EvalCtx, r: &Reference) -> Option<(usize, usize, bool)> {
    match r {
        Reference::Face(_) => ev.resolve_faces(std::slice::from_ref(r)).first().map(|&(b, f)| (b, f, true)),
        Reference::Edge(_) => ev.resolve_edges(std::slice::from_ref(r)).first().map(|&(b, e)| (b, e, false)),
        _ => None,
    }
}

pub fn make_joint(ev: &mut EvalCtx) -> FResult<()> {
    let refs = ev.query("entities").to_vec();
    if refs.is_empty() {
        return crate::regen::eval::err_at(&["entities"], "Selected edges should be from the same active sheet metal model.");
    }
    // Onshape (live G34c, G34d): picks at an existing joint (a rip's cut
    // faces or their edges, a bend) fail first; then picks on more than one
    // part.
    let mut parts: Vec<usize> = Vec::new();
    for r in &refs {
        let Some((bi, si, is_face)) = resolve_one(ev, r) else { return crate::regen::eval::err_at(&["entities"], "Selected edges should be from the same active sheet metal model.") };
        let body = &ev.ctx.bodies[bi];
        if let Some(data) = ev.ctx.sheet_metal.get(&body.id) {
            let faces: Vec<usize> = if is_face { vec![si] } else { body.shape.edge_faces()?.get(si).map(|f| f.iter().map(|&x| x as usize).collect()).unwrap_or_default() };
            if faces.iter().any(|&f| data.rips.iter().any(|rp| rp.has_face(&body.faces[f])) || data.bend_of_face(&body.faces[f]).is_some()) {
                return err("An internal edge cannot be used to create a joint.");
            }
        }
        if !parts.contains(&bi) {
            parts.push(bi);
        }
    }
    if parts.len() > 1 {
        return err("Cannot connect multiple parts to create a joint.");
    }
    let mut corner: Option<(usize, usize, usize)> = None;
    for r in &refs {
        let Some((bi, si, is_face)) = resolve_one(ev, r) else { return crate::regen::eval::err_at(&["entities"], "Selected edges should be from the same active sheet metal model.") };
        if is_face {
            return err("Joining walls by side faces is not supported; select the sharp edge where the walls meet");
        }
        let data = active_data(ev, bi)?;
        let Some((wa, wb)) = walls_at_edge(&ev.ctx.bodies[bi], &data, si) else {
            return crate::regen::eval::err_at(&["entities"], "Cannot add joint joining selected entities.");
        };
        let key = (bi, wa.min(wb), wa.max(wb));
        if corner.is_some_and(|c| c != key) {
            return crate::regen::eval::err_at(&["entities"], "Cannot add joint joining selected entities.");
        }
        corner = Some(key);
    }
    let Some((bi, wa, wb)) = corner else { return crate::regen::eval::err_at(&["entities"], "Selected edges should be from the same active sheet metal model.") };
    let mut data = (*active_data(ev, bi)?).clone();
    if ev.is("joint", "BEND") {
        let r = if ev.bool("useDefaultRadius") { data.radius } else { ev.length("radius")? };
        let kf = data.k_factor;
        bend_corner(ev, bi, &mut data, wa, wb, r, kf)?;
    } else {
        let style = ev.enum_("jointType").to_string();
        rip_corners(ev, bi, &mut data, &[RipCut { a: wa, b: wb, style }])?;
    }
    put_data(ev, bi, data);
    Ok(())
}

pub fn modify_joint(ev: &mut EvalCtx) -> FResult<()> {
    let Some(r) = ev.query("entity").first().cloned() else { return crate::regen::eval::err_at(&["entity"], "Select a joint from an active sheet metal model.") };
    let Some((bi, si, is_face)) = resolve_one(ev, &r) else { return crate::regen::eval::err_at(&["entity"], "Select a joint from an active sheet metal model.") };
    let mut data = (*active_data(ev, bi)?).clone();
    let looped = data.bends_close_a_loop();
    let body = ev.ctx.bodies[bi].clone();
    let bend = if is_face {
        data.bend_of_face(&body.faces[si])
    } else {
        let ef = body.shape.edge_faces()?;
        ef.get(si).and_then(|fs| fs.iter().find_map(|f| data.bend_of_face(&body.faces[*f as usize])))
    };
    let ty = ev.enum_("jointType").to_string();
    let r_new = if ev.bool("useDefaultRadius") { data.radius } else { ev.length("radius")? };
    let k_new = if ev.bool("useDefaultKFactor") { data.k_factor } else { ev.real("kFactor")? };
    match bend {
        Some(b) => {
            let old = data.bends[b].clone();
            let Some(child) = old.child else { return err("Hems and rolled walls cannot be modified") };
            if old.kind != BendKind::Bend {
                return err("Hems and rolled walls cannot be modified");
            }
            match ty.as_str() {
                "TANGENT" => return err("Tangent joints are only possible between rolled walls"),
                "RIP" => {
                    unbend(ev, bi, &old)?;
                    data.bends.remove(b);
                    let style = ev.enum_("jointStyle").to_string();
                    rip_corners(ev, bi, &mut data, &[RipCut { a: old.parent, b: child, style }])?;
                }
                _ => {
                    if (r_new - old.radius).abs() < 1e-12 {
                        data.bends[b].k_factor = k_new;
                    } else {
                        unbend(ev, bi, &old)?;
                        data.bends.remove(b);
                        bend_corner(ev, bi, &mut data, old.parent, child, r_new, k_new)?;
                    }
                }
            }
        }
        None => {
            if is_face {
                return crate::regen::eval::err_at(&["entity"], "Select a joint from an active sheet metal model.");
            }
            let Some((wa, wb)) = walls_at_edge(&body, &data, si) else { return crate::regen::eval::err_at(&["entity"], "Select a joint from an active sheet metal model.") };
            match ty.as_str() {
                "BEND" => bend_corner(ev, bi, &mut data, wa.min(wb), wa.max(wb), r_new, k_new)?,
                "RIP" => {
                    if data.rips.iter().any(|x| (x.a == wa && x.b == wb) || (x.a == wb && x.b == wa)) {
                        return err("The joint is already a rip");
                    }
                    let style = ev.enum_("jointStyle").to_string();
                    rip_corners(ev, bi, &mut data, &[RipCut { a: wa, b: wb, style }])?
                }
                _ => return err("Tangent joints are only possible between rolled walls"),
            }
        }
    }
    // Live 11-17 sm-feel-1117 (a box's corner rip made a bend): a warning, the bend kept.
    // (A closed profile's loop of bends was there before: not this joint's.)
    data.cannot_unfold = data.bends_close_a_loop() && (data.cannot_unfold || !looped);
    if data.cannot_unfold {
        ev.warnings.push(CANNOT_UNFOLD.into());
    }
    put_data(ev, bi, data);
    Ok(())
}

/// Live's message for a sheet metal model whose flat can't be made.
pub const CANNOT_UNFOLD: &str = "Sheet metal model cannot be unfolded.";

// ------------------------------------------------------------------ tab

pub fn tab(ev: &mut EvalCtx) -> FResult<()> {
    let refs = ev.query("tabFaces");
    if refs.is_empty() {
        return crate::regen::eval::err_at(&["tabFaces"], "Select a face for the tab.");
    }
    let profiles = ev.profiles(refs)?;
    if profiles.is_empty() {
        return crate::regen::eval::err_at(&["tabFaces"], "Select a face for the tab.");
    }
    // (Bodies by id throughout: one a cut splits in two moves those after it on by one.)
    let scope: Vec<(BodyId, usize)> = ev.resolve_faces(ev.query("booleanUnionScope")).into_iter().map(|(b, f)| (ev.ctx.bodies[b].id.clone(), f)).collect();
    let offset = ev.length("booleanOffset").unwrap_or(0.0);
    let subtract = ev.query("booleanSubtractScope").to_vec();
    for p in &profiles {
        // Wall face coplanar with the tab.
        let mut found: Option<(usize, usize, bool, DVec3)> = None;
        'outer: for bi in 0..ev.ctx.bodies.len() {
            let body = ev.ctx.bodies[bi].clone();
            let Some(data) = ev.ctx.sheet_metal.get(&body.id).filter(|d| d.active) else { continue };
            for (wi, w) in data.walls.iter().enumerate() {
                for (names, on_ref) in [(&w.faces, true), (&w.back, false)] {
                    for fi in faces_named(&body, names) {
                        if !scope.is_empty() && !scope.iter().any(|(b, f)| *b == body.id && *f == fi) {
                            continue;
                        }
                        let Some((c, n)) = plane_of(&body.shape.sub_shape(ShapeType::Face, fi)?) else { continue };
                        if n.dot(p.frame.normal).abs() > 1.0 - 1e-9 && (p.frame.origin - c).dot(n).abs() < 1e-7 {
                            found = Some((bi, wi, on_ref, n));
                            break 'outer;
                        }
                    }
                }
            }
        }
        let Some((bi, wi, on_ref, n)) = found else { return crate::regen::eval::err_at(&["tabFaces"], "Highlighted tabs have no parallel wall to join.") };
        let wall_body = ev.ctx.bodies[bi].id.clone();
        let mut data = (*active_data(ev, bi)?).clone();
        let t = data.thickness;
        let res = k::extrude(&p.shape, -n * t)?;
        let names = sweep_names(ev, p, &res, true, true);
        let prism = NamedShape::new(res.shape, names);
        let feature = ev.feature;
        let key: Name = match &p.key {
            crate::reference::Source::Topo(n) => n.clone(),
            other => Arc::new(TopoName::face(feature, Role::Profile(other.clone()))),
        };
        // Subtraction scope: walls (faces) or other parts crossing the tab.
        let grown = if offset > 1e-12 { k::offset_shape(&prism.shape, offset, k::JoinType::Intersection).map(|r| r.shape)? } else { prism.shape.clone() };
        for r in &subtract {
            let one = std::slice::from_ref(r);
            let targets: Vec<(usize, Option<Shape>)> = match r {
                Reference::Face(_) => ev
                    .resolve_faces(one)
                    .into_iter()
                    .filter_map(|(b2, f2)| {
                        let body = &ev.ctx.bodies[b2];
                        let face = body.shape.sub_shape(ShapeType::Face, f2).ok()?;
                        let (_, n2) = plane_of(&face)?;
                        let t2 = ev.ctx.sheet_metal.get(&body.id).map(|d| d.thickness).unwrap_or(t);
                        let slab = k::extrude(&face, -n2 * t2).ok()?.shape;
                        Some((b2, Some(slab)))
                    })
                    .collect(),
                _ => ev.resolve_bodies(one).into_iter().map(|b2| (b2, None)).collect(),
            };
            let targets: Vec<(BodyId, Option<Shape>)> = targets.into_iter().map(|(b2, slab)| (ev.ctx.bodies[b2].id.clone(), slab)).collect();
            for (id, slab) in targets {
                let region = match slab {
                    Some(s) => k::common(&grown, &s)?.shape,
                    None => grown.clone(),
                };
                if region.count(ShapeType::Solid) == 0 {
                    continue;
                }
                let Some(b2) = index_of_body(ev, &id) else { continue };
                let body = ev.ctx.bodies[b2].clone();
                let tool = tool_named(region, |i| side_name(feature, &key, 200 + i as u16));
                let (s, names) = bool_named(ev, k::BooleanOp::Cut, &body_named(&body), &[tool])?;
                ev.replace_body(b2, s, names);
            }
        }
        let Some(bi) = index_of_body(ev, &wall_body) else { continue };
        let body = ev.ctx.bodies[bi].clone();
        let (shape, names) = bool_named(ev, k::BooleanOp::Fuse, &body_named(&body), &[prism])?;
        if solid_count(&shape) != 1 {
            return crate::regen::eval::err_at(&["tabFaces"], "No tabs meet the selected sheet metal.");
        }
        ev.replace_body(bi, shape, names);
        let nb = ev.ctx.bodies[bi].clone();
        let start: Name = Arc::new(TopoName::face(feature, Role::CapStart(Some(p.key.clone()))));
        let end: Name = Arc::new(TopoName::face(feature, Role::CapEnd(Some(p.key.clone()))));
        let (rf, bk) = if on_ref { (start, end) } else { (end, start) };
        let w = &mut data.walls[wi];
        w.faces.extend(current_names(&nb, &[rf]));
        w.back.extend(current_names(&nb, &[bk]));
        put_data(ev, bi, data);
    }
    Ok(())
}

// ------------------------------------------------------------------ bend

/// Inputs of a Bend / Jog shared by both features: the face and its wall,
/// the bend line on the face plane, held direction and bend side.
pub struct BendInputs {
    pub bi: usize,
    pub fi: usize,
    pub data: SheetMetalData,
    /// Point on the bend line in the plane of the selected face.
    pub lp: DVec3,
    /// Unit direction across the bend line, away from the held side.
    pub wdir: DVec3,
    /// Bend toward this side (± the face normal).
    pub up: DVec3,
    /// Outward normal of the selected face.
    pub n: DVec3,
    pub theta: f64,
    pub r: f64,
    pub kf: f64,
}

/// Resolve the face, bend line, angle, radius and K factor of a Bend or Jog.
pub fn bend_inputs(ev: &EvalCtx) -> FResult<BendInputs> {
    let Some(fr) = ev.query("face").first().cloned() else { return crate::regen::eval::err_at(&["face"], "Select a planar sheet metal face.") };
    let Some(&(bi, fi)) = ev.resolve_faces(std::slice::from_ref(&fr)).first() else { return crate::regen::eval::err_at(&["face"], "Select a planar sheet metal face.") };
    let data = (*active_data(ev, bi)?).clone();
    let body = ev.ctx.bodies[bi].clone();
    if data.wall_of_face(&body.faces[fi]).is_none() {
        return crate::regen::eval::err_at(&["face"], "Select a planar sheet metal face.");
    }
    let face = body.shape.sub_shape(ShapeType::Face, fi)?;
    let Some((fc, n)) = plane_of(&face) else { return crate::regen::eval::err_at(&["face"], "Select a planar sheet metal face.") };
    let Some(lr) = ev.query("bendReference").first() else { return crate::regen::eval::err_at(&["bendReference"], "Select a line.") };
    let Some((lp, ld)) = ev.resolve_axis(lr) else { return crate::regen::eval::err_at(&["bendReference"], "Select a line.") };
    let ld = ld - n * ld.dot(n);
    if ld.length() < 1e-9 {
        return crate::regen::eval::err_at(&["bendReference"], "The bend line is perpendicular to the sheet metal face.");
    }
    let d = ld.normalize();
    let lp = lp - n * (lp - fc).dot(n);
    // The side that moves: along line direction × face normal, wherever the
    // face's middle is (std generateFlatAlignedBoundarySheets; live: a line
    // (30,0)→(30,40) on a 60 × 40 plate's top raises the x > 30 side).
    let mut wdir = d.cross(n);
    if ev.bool("holdOtherSide") {
        wdir = -wdir;
    }
    let up = if ev.bool("oppositeAngle") { -n } else { n };
    let theta = match ev.enum_("angleControlType") {
        "ALIGN_GEOMETRY" | "ANGLE_FROM_DIRECTION" => {
            let id = if ev.is("angleControlType", "ALIGN_GEOMETRY") { "parallelEntity" } else { "directionEntity" };
            let missing = || if id == "parallelEntity" { FeatureError::at(&["parallelEntity"], "Select a parallel entity.") } else { FeatureError::at(&["directionEntity"], "Select a direction.") };
            let r = ev.query(id).first().ok_or_else(missing)?;
            let e = ev.resolve_direction(r).ok_or_else(missing)?;
            let (x, y) = (e.dot(wdir), e.dot(up));
            if (x * x + y * y).sqrt() < 1e-9 {
                return crate::regen::eval::err_at(&[id], "Angle control entity is not acceptable.");
            }
            let mut th = y.atan2(x);
            if ev.is("angleControlType", "ANGLE_FROM_DIRECTION") {
                let a = ev.angle("angleFromDirection")?;
                th += if ev.bool("oppositeAngleFromDirection") { -a } else { a };
                th = th.rem_euclid(2.0 * std::f64::consts::PI);
            } else if th <= 0.0 {
                th += std::f64::consts::PI;
            }
            th
        }
        _ => ev.angle("bendAngle")?,
    };
    if theta <= 1e-6 || theta >= 2.0 * std::f64::consts::PI - 1e-6 {
        return match ev.enum_("angleControlType") {
            "ALIGN_GEOMETRY" => crate::regen::eval::err_at(&["parallelEntity"], "Angle control entity is not acceptable."),
            "ANGLE_FROM_DIRECTION" => crate::regen::eval::err_at(&["directionEntity", "angleFromDirection"], "Angle control entity is not acceptable."),
            _ => crate::regen::eval::err_at(&["bendAngle"], "Error regenerating: a parameter is out of range."),
        };
    }
    let r = if ev.bool("useDefaultRadius") { data.radius } else { ev.length("bendRadius")? };
    let kf = if ev.bool("useDefaultKFactor") { data.k_factor } else { ev.real("kFactor")? };
    if r <= 0.0 {
        return crate::regen::eval::err_at(&["bendRadius"], "Error regenerating: a parameter is out of range.");
    }
    Ok(BendInputs { bi, fi, data, lp, wdir, up, n, theta, r, kf })
}

/// Start of the bend region across the bend line for a Bend alignment.
pub fn alignment_start(alignment: &str, theta: f64, r: f64, t: f64, ba: f64) -> f64 {
    let th = (theta.min(std::f64::consts::FRAC_PI_2) * 0.5).tan();
    match alignment {
        "HELD_EDGE" => 0.0,
        "BENT_EDGE" => -ba,
        "BENT_INSIDE" => -r * th,
        "BENT_OUTSIDE" => -(r + t) * th,
        "BENT_MIDPLANE" => -(r + t * 0.5) * th,
        _ => -ba * 0.5,
    }
}

/// One bend of a face along a line (geometry in folded coordinates).
#[derive(Clone, Copy, Debug)]
pub struct BendSpec {
    /// Point on the bend line in the plane of the face being bent.
    pub lp: DVec3,
    /// Outward normal of the face being bent.
    pub n: DVec3,
    /// Unit direction across the line toward the moving side.
    pub wdir: DVec3,
    /// Side the moving part bends toward (± `n`).
    pub up: DVec3,
    pub theta: f64,
    pub r: f64,
    pub kf: f64,
    /// Start of the bend region along `wdir` from `lp`.
    pub w0: f64,
    /// Offset of the naming slots (distinct per bend of one feature).
    pub kbase: u16,
}

impl BendSpec {
    pub fn allowance(&self, t: f64) -> f64 {
        self.theta * (self.r + self.kf * t)
    }

    /// (bend axis point, axis direction, folding transform of the moving
    /// side: flat position -> folded position).
    pub fn fold(&self, t: f64) -> (DVec3, DVec3, DMat4) {
        let ba = self.allowance(t);
        let ip = if self.up.dot(self.n) > 0.0 { self.lp } else { self.lp - self.n * t };
        let axis_pt = ip + self.wdir * self.w0 + self.up * self.r;
        let a = self.wdir.cross(self.up);
        let m = DMat4::from_translation(axis_pt) * DMat4::from_axis_angle(a, self.theta) * DMat4::from_translation(-axis_pt) * DMat4::from_translation(-self.wdir * ba);
        (axis_pt, a, m)
    }
}

/// Bend face `fi` of body `bi` (a wall face) per `spec`, updating the sheet
/// metal model. Returns the new (moving) wall and the folding transform.
pub fn bend_core(ev: &mut EvalCtx, bi: usize, fi: usize, data: &mut SheetMetalData, spec: &BendSpec) -> FResult<(usize, DMat4)> {
    let body = ev.ctx.bodies[bi].clone();
    let Some((w, on_ref)) = data.wall_of_face(&body.faces[fi]) else { return crate::regen::eval::err_at(&["face"], "Select a planar sheet metal face.") };
    let face = body.shape.sub_shape(ShapeType::Face, fi)?;
    let Some((fc, n)) = plane_of(&face) else { return crate::regen::eval::err_at(&["face"], "Select a planar sheet metal face.") };
    let BendSpec { lp, wdir, up, theta, r, kf, w0, kbase, .. } = *spec;
    let t = data.thickness;
    let ba = spec.allowance(t);
    let big = ev.model_extent();
    let feature = ev.feature;
    let fname = body.faces[fi].clone();
    let side = |p: DVec3| (p - lp).dot(wdir);
    // The strip that becomes the bend must be part of this wall only.
    let strip = k::common(&body.shape, &oriented_box(lp, wdir, n, [w0, w0 + ba], [-big, big], [-big, big])?)?.shape;
    if strip.count(ShapeType::Solid) == 0 {
        return crate::regen::eval::err_at(&["bendReference"], "The bend line did not divide the sheet metal into at least two parts.");
    }
    for v in strip.vertices() {
        let h = (v.vertex_point()? - fc).dot(n);
        if h > 1e-7 || h < -t - 1e-7 {
            return err("Cannot bend in that region.");
        }
    }
    let named = body_named(&body);
    let cut_h = tool_named(oriented_box(lp, wdir, n, [w0, big], [-big, big], [-big, big])?, |i| side_name(feature, &fname, kbase + 60 + i as u16));
    let cut_m = tool_named(oriented_box(lp, wdir, n, [-big, w0 + ba], [-big, big], [-big, big])?, |i| side_name(feature, &fname, kbase + 70 + i as u16));
    let (hs, hn) = bool_named(ev, k::BooleanOp::Cut, &named, &[cut_h])?;
    let (ms, mn) = bool_named(ev, k::BooleanOp::Cut, &named, &[cut_m])?;
    if hs.count(ShapeType::Solid) == 0 || ms.count(ShapeType::Solid) == 0 {
        return crate::regen::eval::err_at(&["bendReference"], "The bend line did not divide the sheet metal into at least two parts.");
    }
    // Bend region: revolve the held part's end faces.
    let (axis_pt, a, m) = spec.fold(t);
    let ends: Vec<Shape> = hs
        .faces()
        .into_iter()
        .filter(|f| plane_of(f).is_some_and(|(c, nn)| nn.cross(wdir).length() < 1e-9 && (side(c) - w0).abs() < 1e-7))
        .collect();
    if ends.is_empty() {
        return crate::regen::eval::err_at(&["bendReference"], "The bend line did not divide the sheet metal into at least two parts.");
    }
    let mut tools = Vec::new();
    for e in &ends {
        let res = k::revolve(e, axis_pt, a, theta)?;
        let mut roles = BTreeMap::new();
        for (j, f) in res.shape.faces().iter().enumerate() {
            let kk = match f.face_surface() {
                Ok(k::Surface::Cylinder { radius, .. }) if (radius - r).abs() < 1e-7 => 0,
                Ok(k::Surface::Cylinder { .. }) => 1,
                _ => 2,
            };
            roles.insert(j as u32, Role::Side(piece_source(&fname, feature, kbase + kk)));
        }
        let names = ev.name_result(&[&Default::default()], &res.history, &res.shape, &roles, None);
        tools.push(NamedShape::new(res.shape, names));
    }
    let mv = k::transform(&ms, &k::Transform::Matrix(m), true)?;
    let m_names = crate::regen::eval::names_for(&ms, mn);
    let mv_faces = ev.name_result(&[&m_names], &mv.history, &mv.shape, &BTreeMap::new(), None);
    tools.push(NamedShape::new(mv.shape, mv_faces));
    let held = NamedShape::new(hs, hn);
    let (shape, names) = bool_named(ev, k::BooleanOp::Fuse, &held, &tools)?;
    if solid_count(&shape) != 1 {
        return err("Cannot bend the face, most likely because it introduces a collision.");
    }
    ev.replace_body(bi, shape, names);
    // Update the sheet metal model.
    let nb = ev.ctx.bodies[bi].clone();
    let moving_wall = |wi: usize| -> bool {
        let Some(&f) = faces_named(&body, &data.walls[wi].faces).first() else { return false };
        body.shape.sub_shape(ShapeType::Face, f).ok().and_then(|f| f.centroid().ok()).is_some_and(|c| side(c) > w0 + ba * 0.5)
    };
    let moving: Vec<bool> = (0..data.walls.len()).map(|i| i != w && moving_wall(i)).collect();
    let split_faces = |names: &[Name], plane_h: f64| -> (Vec<Name>, Vec<Name>) {
        let (mut hold, mut moved) = (Vec::new(), Vec::new());
        for fi in faces_named(&nb, names) {
            let Ok(f) = nb.shape.sub_shape(ShapeType::Face, fi) else { continue };
            let Ok(c) = f.centroid() else { continue };
            if ((c - fc).dot(n) - plane_h).abs() < 1e-7 && side(c) < w0 + 1e-9 {
                hold.push(nb.faces[fi].clone());
            } else {
                moved.push(nb.faces[fi].clone());
            }
        }
        (hold, moved)
    };
    let (ref_h, back_h) = if on_ref { (0.0, -t) } else { (-t, 0.0) };
    let (rh, rm) = split_faces(&data.walls[w].faces, ref_h);
    let (bh, bm) = split_faces(&data.walls[w].back, back_h);
    data.walls[w].faces = rh;
    data.walls[w].back = bh;
    data.walls.push(Wall { feature, faces: rm, back: bm });
    let w2 = data.walls.len() - 1;
    for b in data.bends.iter_mut() {
        let mid = b.origin + b.axis * (b.s0 + b.s1) * 0.5;
        let on_moving_side = side(mid) > w0 + ba * 0.5;
        let touches_w = b.parent == w || b.child == Some(w);
        let all_moving = moving.get(b.parent).copied().unwrap_or(false) && b.child.is_none_or(|c| moving.get(c).copied().unwrap_or(false));
        if touches_w && on_moving_side {
            if b.parent == w {
                b.parent = w2;
            }
            if b.child == Some(w) {
                b.child = Some(w2);
            }
            b.transform(&m);
        } else if !touches_w && all_moving {
            b.transform(&m);
        }
    }
    for mk in data.marks.iter_mut() {
        if mk.wall == w && mk.center().is_some_and(|c| side(c) > w0 + ba * 0.5) {
            mk.wall = w2;
            mk.transform(&m);
        } else if moving.get(mk.wall).copied().unwrap_or(false) {
            mk.transform(&m);
        }
    }
    let mut all_ends = ends[0].clone();
    if ends.len() > 1 {
        all_ends = Shape::compound(&ends);
    }
    let (s0, s1) = extent_along(&all_ends, axis_pt, a);
    let ref_inner = on_ref == (up.dot(n) > 0.0);
    data.bends.push(Bend {
        feature,
        kind: BendKind::Bend,
        parent: w,
        child: Some(w2),
        origin: axis_pt,
        axis: a,
        angle: theta,
        radius: r,
        k_factor: kf,
        dir_a: -wdir,
        radial_a: -up,
        s0,
        s1,
        ref_inner,
        inner_faces: current_names(&nb, &[side_name(feature, &fname, kbase)]),
        outer_faces: current_names(&nb, &[side_name(feature, &fname, kbase + 1)]),
        flat: false,
        birth: 0, joint: None,
    });
    Ok((w2, m))
}

pub fn bend(ev: &mut EvalCtx) -> FResult<()> {
    let BendInputs { bi, fi, mut data, lp, wdir, up, n, theta, r, kf } = bend_inputs(ev)?;
    let t = data.thickness;
    let ba = theta * (r + kf * t);
    let w0 = alignment_start(ev.enum_("bendAlignment"), theta, r, t, ba);
    let spec = BendSpec { lp, n, wdir, up, theta, r, kf, w0, kbase: 0 };
    bend_core(ev, bi, fi, &mut data, &spec)?;
    put_data(ev, bi, data);
    Ok(())
}

// ------------------------------------------------------------------ reliefs

/// Point and body of a vertex or edge reference.
pub fn point_of(ev: &EvalCtx, r: &Reference) -> Option<(usize, DVec3)> {
    match r {
        Reference::Vertex(n) => {
            for (bi, b) in ev.ctx.bodies.iter().enumerate() {
                if let Some(vi) = b.find_vertices(n).first() {
                    return Some((bi, b.shape.sub_shape(ShapeType::Vertex, *vi).ok()?.vertex_point().ok()?));
                }
            }
            None
        }
        Reference::Edge(_) => {
            let (bi, ei) = *ev.resolve_edges(std::slice::from_ref(r)).first()?;
            let (a, b) = ev.ctx.bodies[bi].shape.sub_shape(ShapeType::Edge, ei).ok()?.endpoints().ok()?;
            Some((bi, (a + b) * 0.5))
        }
        _ => None,
    }
}

/// Cut a bend relief at end `s_end` (outside toward `sign`) of a bend.
#[allow(clippy::too_many_arguments)]
pub fn cut_relief(ev: &mut EvalCtx, bi: usize, b: &Bend, t: f64, s_end: f64, sign: f64, style: BendReliefStyle, depth: f64, width: f64, key: &Name) -> FResult<()> {
    let u = -b.dir_a;
    let v = -b.radial_a;
    // Local frame: u = 0 at the bend start on the inner face plane.
    let o = b.origin - v * b.radius;
    let top = (b.radius + t) * 1.5 + t;
    let segs = relief_segments(style, -depth, top, s_end, sign * width);
    let face = local_face(o - v * t, u, b.axis, &segs)?;
    let prism = k::extrude(&face.shape, v * t)?.shape;
    let feature = ev.feature;
    let tool = tool_named(prism, |i| side_name(feature, key, 300 + i as u16));
    let body = ev.ctx.bodies[bi].clone();
    let (shape, names) = bool_named(ev, k::BooleanOp::Cut, &body_named(&body), &[tool])?;
    if solid_count(&shape) != 1 {
        return err("The relief would split the part");
    }
    ev.replace_body(bi, shape, names);
    Ok(())
}

pub fn bend_relief(ev: &mut EvalCtx) -> FResult<()> {
    let Some(r) = ev.query("bendRelief").first().cloned() else { return crate::regen::eval::err_at(&["bendRelief"], "Select a bend relief to modify.") };
    let Some((bi, p)) = point_of(ev, &r) else { return crate::regen::eval::err_at(&["bendRelief"], "Select a bend relief to modify.") };
    let data = (*active_data(ev, bi)?).clone();
    let t = data.thickness;
    let mut best: Option<(usize, f64, f64, f64)> = None;
    for (i, b) in data.bends.iter().enumerate() {
        for (s, sign) in [(b.s0, -1.0), (b.s1, 1.0)] {
            let c = b.origin + b.axis * s;
            let dist = (p - c).length();
            if dist < (b.radius + t) * 2.0 + t && best.is_none_or(|x| dist < x.1) {
                best = Some((i, dist, s, sign));
            }
        }
    }
    let Some((i, _, s_end, sign)) = best else { return crate::regen::eval::err_at(&["bendRelief"], "Selection is not a bend relief.") };
    let b = data.bends[i].clone();
    let style_id = ev.enum_("bendReliefStyle").to_string();
    let style = BendReliefStyle::from_id(&style_id);
    let (style, depth, width) = match style_id.as_str() {
        "TEAR" => (BendReliefStyle::Rectangle, 0.0, data.minimal_clearance.max(1e-5)),
        "SIZED_RECTANGLE" => {
            let dd = ev.length("bendReliefDepth")?;
            (style, dd, dd)
        }
        "SIZED_OBROUND" => (style, ev.length("bendReliefDepth")?, t * 1.0625),
        _ => (style, ((ev.real("bendReliefDepthScale")? - 1.0) * b.radius).max(t), t * ev.real("bendReliefWidthScale")?),
    };
    if ev.bool("extendBendRelief") {
        ev.warnings.push("Extend bend relief is not applied".into());
    }
    let key = b.inner_faces.first().cloned().unwrap_or_else(|| Arc::new(TopoName::face(ev.feature, Role::New(i as u32))));
    cut_relief(ev, bi, &b, t, s_end, sign, style, depth, width, &key)?;
    put_data(ev, bi, data);
    Ok(())
}

// ------------------------------------------------------------------ corner break

pub fn corner_break(ev: &mut EvalCtx) -> FResult<()> {
    let refs = ev.query("entities").to_vec();
    if refs.is_empty() {
        return crate::regen::eval::err_at(&["entities"], "Select sheet metal edges or vertices to fillet or chamfer.");
    }
    let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for r in &refs {
        match r {
            Reference::Edge(_) => {
                for (bi, ei) in ev.resolve_edges(std::slice::from_ref(r)) {
                    groups.entry(bi).or_default().push(ei);
                }
            }
            Reference::Vertex(n) => {
                let mut hit = false;
                for (bi, b) in ev.ctx.bodies.iter().enumerate() {
                    let Some(&vi) = b.find_vertices(n).first() else { continue };
                    let Some(data) = ev.ctx.sheet_metal.get(&b.id) else { continue };
                    let t = data.thickness;
                    let ve = b.shape.vertex_edges()?;
                    for &ei in ve.get(vi).map(|v| v.as_slice()).unwrap_or(&[]) {
                        let e = b.shape.sub_shape(ShapeType::Edge, ei as usize)?;
                        if let Some((p, q)) = line_of(&e)
                            && ((p - q).length() - t).abs() < t * 1e-3
                        {
                            groups.entry(bi).or_default().push(ei as usize);
                            hit = true;
                        }
                    }
                }
                if !hit {
                    return err("Selected sheet metal entities do not specify a corner.");
                }
            }
            _ => {}
        }
    }
    if groups.is_empty() {
        return crate::regen::eval::err_at(&["entities"], "Select sheet metal edges or vertices to fillet or chamfer.");
    }
    let fillet = !ev.is("blendType", "CHAMFER");
    for (bi, mut edges) in groups.into_iter().rev() {
        active_data(ev, bi)?;
        edges.sort_unstable();
        edges.dedup();
        let body = ev.ctx.bodies[bi].clone();
        let shapes: Vec<Shape> = edges.iter().filter_map(|e| body.shape.sub_shape(ShapeType::Edge, *e).ok()).collect();
        let res = if fillet {
            let radius = if ev.is("blendControlType", "WIDTH") { ev.length("filletWidth")? / std::f64::consts::SQRT_2 } else { ev.length("radius")? };
            k::fillet(&body.shape, &shapes, radius).map_err(|e| fe(format!("Corner break failed (radius too large?): {e}")))?
        } else {
            let spec = match ev.enum_("chamferType") {
                "TWO_OFFSETS" => k::ChamferSpec::TwoDistances(ev.length("width1")?, ev.length("width2")?),
                "OFFSET_ANGLE" => k::ChamferSpec::DistanceAngle(ev.length("width")?, ev.angle("angle")?),
                _ => k::ChamferSpec::Equal(ev.length("width")?),
            };
            k::chamfer(&body.shape, &shapes, spec, &[]).map_err(|e| fe(format!("Corner break failed: {e}")))?
        };
        let names = ev.name_result(&[&body.shape_names()], &res.history, &res.shape, &BTreeMap::new(), Some(&|n: &Name| Role::Blend(n.clone())));
        ev.replace_body(bi, res.shape, names);
    }
    Ok(())
}
