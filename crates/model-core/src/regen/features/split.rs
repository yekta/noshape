//! Split: parts/surfaces/curves by a plane, face, surface or mate connector
//! (keep both sides or one side, keep tools), and faces by curves, faces or
//! planes (projected along a direction or the target normal).
//!
//! Pieces of a split body are ordered front (positive side of the tool
//! normal) to back; the first kept piece keeps the original part id and
//! name, the others become new parts with ids derived from the feature, the
//! target's position in the selection and the piece order.

use super::helpers_a::*;
use crate::display::BodyKind;
use crate::naming::{Name, ShapeNames};
use crate::reference::{BodyId, Reference, Role, TopoName};
use crate::regen::context::Body;
use crate::regen::eval::{EvalCtx, FResult, NamedShape, err, kernel_plane, names_for};
use glam::DVec3;
use noshape_kernel as k;
use noshape_kernel::{Shape, ShapeType};
use std::collections::BTreeMap;
use std::sync::Arc;

struct Tool {
    shape: Shape,
    names: ShapeNames,
    plane: Option<k::Plane>,
    /// Sheet body used as the tool (deleted unless Keep tools).
    body: Option<BodyId>,
}

fn resolve_tool(ev: &EvalCtx, r: &Reference, trimmed: bool) -> FResult<Tool> {
    let plane_tool = |pl: k::Plane| -> FResult<Tool> {
        let shape = big_plane_face(ev, &pl)?;
        let names = names_for(&shape, vec![Arc::new(TopoName::face(ev.feature, Role::Datum(0)))]);
        Ok(Tool { shape, names, plane: Some(pl), body: None })
    };
    match r {
        Reference::Body(id) => {
            let b = ev.ctx.body(id).ok_or_else(|| crate::regen::eval::FeatureError::at(&["tool"], "Select entity to split with."))?;
            if b.kind != BodyKind::Surface {
                return err("Incorrect input for tool type.");
            }
            let faces = rebrand(ev, b.faces.clone());
            let endless = if trimmed { None } else { endless_tool(ev, &b.shape)? };
            if let (Some(_), Some(pl)) = (&endless, b.shape.faces().first().map(|f| f.face_plane()).transpose()?.flatten()) {
                return Ok(Tool { body: Some(b.id.clone()), ..plane_tool(pl)? });
            }
            let shape = endless.unwrap_or_else(|| b.shape.clone());
            Ok(Tool { names: names_for(&shape, faces), shape, plane: None, body: Some(b.id.clone()) })
        }
        Reference::Face(_) => {
            let (bi, fi) = *ev.resolve_faces(std::slice::from_ref(r)).first().ok_or_else(|| crate::regen::eval::FeatureError::at(&["tool"], "Select entity to split with."))?;
            let b = &ev.ctx.bodies[bi];
            let f = b.shape.sub_shape(ShapeType::Face, fi)?;
            if !trimmed && let Some(pl) = f.face_plane()? {
                return plane_tool(pl);
            }
            let faces = rebrand(ev, vec![b.faces[fi].clone()]);
            // Untrimmed, a cylinder splits as its whole surface (c2-rib-wrap's Split 1 by the part's own round lobe:
            // live cuts the disc it closes off out of the part).
            let f = match f.face_surface() {
                Ok(k::Surface::Cylinder { origin, axis, x_dir, radius }) if !trimmed => whole_cylinder(ev, &f, origin, axis, x_dir, radius)?,
                _ => f,
            };
            Ok(Tool { names: names_for(&f, faces), shape: f, plane: None, body: None })
        }
        _ => {
            let frame = ev.resolve_plane(r).ok_or_else(|| crate::regen::eval::FeatureError::at(&["tool"], "Select entity to split with."))?;
            plane_tool(kernel_plane(&frame))
        }
    }
}

/// The endless surface a tool of one flat or round face cuts with (live2 12-27, two runs: a picked face as a sheet of one
/// face); none for a spline, flat or not, and a sheet of several faces: those end where they end.
pub fn endless_tool(ev: &EvalCtx, tool: &Shape) -> FResult<Option<Shape>> {
    let faces = tool.faces();
    let [face] = faces.as_slice() else { return Ok(None) };
    Ok(match face.face_surface() {
        Ok(k::Surface::Plane(_)) => face.face_plane()?.map(|pl| big_plane_face(ev, &pl)).transpose()?,
        Ok(k::Surface::Cylinder { origin, axis, x_dir, radius }) => Some(whole_cylinder(ev, face, origin, axis, x_dir, radius)?),
        _ => None,
    })
}

/// The whole cylinder of `face`'s surface across the model, facing as `face` does.
fn whole_cylinder(ev: &EvalCtx, face: &Shape, origin: DVec3, axis: DVec3, x_dir: DVec3, radius: f64) -> FResult<Shape> {
    let (axis, ext) = (axis.normalize(), ev.model_extent() * 2.0);
    let c = ev.ctx.bounds().map(|(a, b)| (a + b) * 0.5).unwrap_or(origin);
    let base = origin + axis * ((c - origin).dot(axis) - ext);
    let solid = k::make_cylinder(&k::Plane::new(base, axis, x_dir), radius, 2.0 * ext, std::f64::consts::TAU)?;
    let Some(side) = solid.faces().into_iter().find(|s| matches!(s.face_surface(), Ok(k::Surface::Cylinder { .. }))) else { return Ok(face.clone()) };
    let p = face.centroid()?;
    let same = match (face_normal_near(face, p), face_normal_near(&side, p)) {
        (Some((_, a)), Some((_, b))) => a.dot(b) >= 0.0,
        _ => true,
    };
    Ok(if same { side } else { side.reversed()? })
}

/// Centroid of a piece (volume, area or length weighted).
fn piece_center(s: &Shape) -> DVec3 {
    // (A solid's by the quick estimate: the exact integral took 0.9 s of c2-parting-line-draft-parting-line's Split 3,
    // a piece cut by a free-form surface; only its side and order are wanted.)
    if s.count(ShapeType::Solid) > 0
        && let Ok(c) = k::volume_centre_estimate(s)
    {
        return c;
    }
    let props = if s.count(ShapeType::Solid) > 0 {
        k::volume_properties(s)
    } else if s.count(ShapeType::Face) > 0 {
        k::surface_properties(s)
    } else {
        k::linear_properties(s)
    };
    props.map(|p| p.center).unwrap_or_else(|_| s.bounding_box(false).map(|b| b.center()).unwrap_or(DVec3::ZERO))
}

/// A point of a sheet piece away from the tool, to tell its side by: of the point nearest its centre, its vertices and
/// its edges' middles the one farthest from the tool. (A sheet's centre may lie off it: c2-surf-workshop-split's Split 2
/// cuts a disc out of Surface 1, the holed piece's centre over the hole, inside the tool's tube like the disc's.)
fn sheet_point(piece: &Shape, centre: DVec3, tool: &Shape) -> DVec3 {
    let on = k::make_vertex(centre).ok().and_then(|v| k::distance(&v, piece).ok()).map(|d| d.point_b);
    let ends = piece.vertices().iter().filter_map(|v| v.vertex_point().ok()).collect::<Vec<_>>();
    let mids = piece.edges().iter().filter_map(edge_mid).collect::<Vec<_>>();
    let pts: Vec<DVec3> = on.into_iter().chain(ends).chain(mids).collect();
    let away = k::point_distances(&pts, tool).unwrap_or_else(|_| vec![0.0; pts.len()]);
    pts.into_iter().zip(away).map(|(p, d)| (d, p)).max_by(|a, b| a.0.total_cmp(&b.0)).map_or(centre, |(_, p)| p)
}

/// Signed side of a sheet piece relative to the tool (positive = front): its [`sheet_point`]'s, unless that point lies
/// past the tool's edge (its nearest tool point on the boundary), then the way the piece leaves the tool from a cut
/// edge (c2-surf-workshop-britatap's Split 3: a 43 mm extruded sheet notches the head, both pieces' far points beyond
/// its ends).
fn sheet_side(tool: &Tool, piece: &Shape, centre: DVec3) -> f64 {
    let p = sheet_point(piece, centre, &tool.shape);
    if tool.plane.is_some() {
        return side_of(tool, p);
    }
    let square = tool.shape.faces().iter().filter_map(|f| face_normal_near(f, p)).min_by(|a, b| p.distance(a.0).total_cmp(&p.distance(b.0))).is_none_or(|(q, n)| (p - q).dot(n).abs() >= 0.9 * p.distance(q));
    if square {
        return side_of(tool, p);
    }
    cut_side(tool, piece).unwrap_or_else(|| side_of(tool, p))
}

/// The side a sheet piece leaves the tool to, from the middle of an edge it has on the tool: the tool's normal there
/// against the way into the piece's face.
fn cut_side(tool: &Tool, piece: &Shape) -> Option<f64> {
    let on_tool = |m: DVec3| k::make_vertex(m).ok().and_then(|v| k::distance(&v, &tool.shape).ok()).is_some_and(|d| d.distance < 1e-7);
    for f in piece.faces() {
        for e in f.edges() {
            let Some(m) = edge_mid(&e).filter(|m| on_tool(*m)) else { continue };
            let i = e.edge_info().ok()?;
            let t = e.tangent_at((i.first_param + i.last_param) * 0.5).ok()?.normalize_or_zero();
            let w = f.normal_at_point(m).ok()?.cross(t).normalize_or_zero();
            let (_, n) = tool.shape.faces().iter().filter_map(|g| face_normal_near(g, m)).min_by(|a, b| m.distance(a.0).total_cmp(&m.distance(b.0)))?;
            let step = 1e-5;
            let inward = f.project_point(m + w * step).is_ok_and(|pr| pr.distance < 0.1 * step);
            let side = n.dot(if inward { w } else { -w });
            if side.abs() > 0.1 {
                return Some(side);
            }
        }
    }
    None
}

/// Signed side of a point relative to the tool (positive = front).
fn side_of(tool: &Tool, p: DVec3) -> f64 {
    if let Some(pl) = &tool.plane {
        return pl.signed_distance(p);
    }
    let mut best: Option<(f64, f64)> = None;
    for f in tool.shape.faces() {
        if let Some((q, n)) = face_normal_near(&f, p) {
            let d = p.distance(q);
            if best.is_none_or(|b| d < b.0) {
                best = Some((d, (p - q).dot(n)));
            }
        }
    }
    best.map(|b| b.1).unwrap_or(0.0)
}

/// Connected pieces of a split result with their face names.
/// A shell's faces in pieces joined only across edges off `tool`: OCCT keeps a sheet split by a sheet in one shell, its
/// halves joined along the cut (c2-surf-workshop-manualblend's Split 1: live 2 pieces of each sheet).
fn apart_at(shell: &Shape, tool: &Shape) -> Vec<Shape> {
    let faces = shell.faces();
    let Ok(edge_faces) = shell.edge_faces() else { return vec![shell.clone()] };
    if faces.len() < 2 {
        return vec![shell.clone()];
    }
    let mut root: Vec<usize> = (0..faces.len()).collect();
    fn find(root: &mut [usize], mut i: usize) -> usize {
        while root[i] != i {
            root[i] = root[root[i]];
            i = root[i];
        }
        i
    }
    let edges = shell.edges();
    let mids: Vec<Option<DVec3>> = edges.iter().zip(&edge_faces).map(|(e, fs)| if fs.len() == 2 { edge_mid(e) } else { None }).collect();
    let at: Vec<DVec3> = mids.iter().flatten().copied().collect();
    let mut near = k::point_distances(&at, tool).unwrap_or_else(|_| vec![f64::INFINITY; at.len()]).into_iter();
    let on: Vec<bool> = mids.iter().map(|m| m.is_some() && near.next().is_some_and(|d| d < 1e-6)).collect();
    for ((_, fs), on_tool) in edges.iter().zip(&edge_faces).zip(on) {
        let [a, b] = fs[..] else { continue };
        if !on_tool {
            let (a, b) = (find(&mut root, a as usize), find(&mut root, b as usize));
            root[a] = b;
        }
    }
    let mut groups: BTreeMap<usize, Vec<Shape>> = BTreeMap::new();
    for (i, f) in faces.into_iter().enumerate() {
        groups.entry(find(&mut root, i)).or_default().push(f);
    }
    if groups.len() < 2 {
        return vec![shell.clone()];
    }
    groups.values().map(|g| Shape::shell(g)).collect::<Result<Vec<Shape>, _>>().unwrap_or_else(|_| vec![shell.clone()])
}

fn pieces_of(shape: &Shape, names: &[Name], kind: BodyKind, tool: &Shape, by: crate::reference::FeatureId) -> Vec<NamedShape> {
    match kind {
        BodyKind::Solid => crate::regen::eval::split_solids(shape, names, Some(by)),
        BodyKind::Surface => {
            let mut parts: Vec<Shape> = shape.shells().iter().flat_map(|s| apart_at(s, tool)).collect();
            let in_shell: Vec<Shape> = parts.iter().flat_map(|s| s.faces()).collect();
            for f in shape.faces() {
                if !in_shell.iter().any(|g| g.is_same(&f)) {
                    parts.push(f);
                }
            }
            let mut pieces: Vec<NamedShape> = parts
                .into_iter()
                .map(|p| {
                    let n = p.faces().iter().map(|f| shape.index_of(f, ShapeType::Face).and_then(|i| names.get(i).cloned()).unwrap_or_else(|| Arc::new(TopoName::face(crate::reference::FeatureId(0), Role::New(0))))).collect();
                    NamedShape::new(p, n)
                })
                .collect();
            crate::regen::eval::name_pieces_apart(&mut pieces, by);
            pieces
        }
        _ => {
            let edges = shape.edges();
            let wires = k::edges_to_wires(&Shape::compound(&edges), 1e-7).unwrap_or_default();
            wires.into_iter().map(|w| NamedShape::new(w, Vec::new())).collect()
        }
    }
}

/// Project a curve onto a face along `dir` (or the face normal). Curves
/// parallel to a planar face are translated onto it exactly.
fn project_onto(curve: &Shape, face: &Shape, dir: Option<DVec3>) -> FResult<Vec<Shape>> {
    if let Some(pl) = face.face_plane()? {
        let n = pl.unit_normal();
        let d = dir.unwrap_or(n);
        let pts: Vec<DVec3> = curve.vertices().iter().filter_map(|v| v.vertex_point().ok()).chain(edge_mid(curve)).collect();
        let h: Vec<f64> = pts.iter().map(|p| pl.signed_distance(*p)).collect();
        if d.dot(n).abs() > 1e-9 && h.iter().all(|x| (x - h[0]).abs() < 1e-9) {
            // Only the part over the face (c2-cov2-transform-curvepattern-split-moveface-draft-loft's Split face normal
            // to target on face: a line across both halves of a split top face splits only the picked half).
            let moved = curve.translated(-d * (h[0] / d.dot(n)))?;
            return Ok(match k::common(&moved, face) {
                Ok(r) if !r.shape.edges().is_empty() => r.shape.edges(),
                _ => moved.edges(),
            });
        }
    }
    let proj = k::project_curves(curve, face, dir).map_err(kerr("Tool entity cannot split the selected part/face."))?;
    Ok(proj.edges())
}

/// Split Face's error when the tools change nothing (std's
/// SPLIT_FACE_NO_CHANGE; std Jog's `ownExistingImprints` split expects it).
pub const NO_SPLIT: &str = "Selected entities do not split selected faces.";

/// Live core sheet-split-piece-order-1130: a sheet's pieces that the face order doesn't tell apart (one face cut up) list
/// first the piece holding the face's start, its parameters' lowest corner (a strip's sketch line start), whatever its
/// size; the rest keep their order.
fn sheet_start_first(target: &Body, pieces: &[(f64, DVec3, NamedShape)], order: Vec<usize>) -> Vec<usize> {
    if target.kind != BodyKind::Surface || target.shape.faces().len() != 1 {
        return order;
    }
    let face = &target.shape.faces()[0];
    let Some(start) = face.uv_bounds().ok().and_then(|[u, _, v, _]| face.point_at_uv(u, v).ok()) else { return order };
    let Ok(at) = k::make_vertex(start) else { return order };
    let holds = |k: usize| k::distance(&at, &pieces[k].2.shape).is_ok_and(|d| d.distance < 1e-7);
    let mut order = order;
    if let Some(i) = order.iter().position(|&k| holds(k)) {
        let k = order.remove(i);
        order.insert(0, k);
    }
    order
}

/// The pieces of `target`, in live's order: the piece keeping the part's first face (in creation order, a single
/// Extrude's sides round its profile) that not every piece keeps first; one keeping none after, in the kernel's order. A
/// block's slot, wherever it is, leaves the piece with its +x end Part 1, the origin's Part 2, a middle piece last (live
/// split-names-1208).
pub(crate) fn first_kept_face_order(ev: &EvalCtx, target: &Body, pieces: &[NamedShape]) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..pieces.len()).collect();
    let Some(order) = face_creation_order(ev, &target.faces).map(|o| sides_round_the_profile(target, o)) else { return idx };
    let faces = &target.faces;
    let holds = |p: &NamedShape, i: usize| p.names.faces.iter().any(|f| f.descends_from(&faces[i]));
    let keys: Vec<usize> = pieces.iter().map(|p| order.iter().position(|&i| holds(p, i) && !pieces.iter().all(|o| holds(o, i))).unwrap_or(usize::MAX)).collect();
    idx.sort_by_key(|&j| keys[j]);
    idx
}

/// A single Extrude's face order (first side, start cap, end cap, other sides) with the other sides going round the
/// profile loop counter-clockwise about the extrude direction from the first side, as live lists them (a corner
/// rectangle's sides bottom, right, top, left; split-names-1208), not in the sketch's entity order. Others as given.
fn sides_round_the_profile(target: &Body, order: Vec<usize>) -> Vec<usize> {
    let faces = target.shape.faces();
    if order.len() < 5 || faces.len() != order.len() || crate::naming::extrude_face_order(&target.faces).is_none() {
        return order;
    }
    let (first, end_cap) = (order[0], order[2]);
    let at = |i: usize| faces[i].centroid().ok().and_then(|c| faces[i].normal_at_point(c).ok().map(|n| (c, n)));
    let (Some((_, up)), Some((c0, out0))) = (at(end_cap), at(first)) else { return order };
    let ccw = up.cross(out0);
    let edges: Vec<Vec<k::Shape>> = faces.iter().map(|f| f.edges()).collect();
    let touch = |a: usize, b: usize| edges[a].iter().any(|e| edges[b].iter().any(|g| g.is_same(e)));
    let sides: Vec<usize> = order[3..].to_vec();
    let along = |i: usize| faces[i].centroid().map(|c| (c - c0).dot(ccw)).unwrap_or(f64::MIN);
    let mut walked = vec![first];
    let mut cur = sides.iter().copied().filter(|&s| touch(first, s)).max_by(|&a, &b| along(a).total_cmp(&along(b)));
    while let Some(c) = cur {
        walked.push(c);
        cur = sides.iter().copied().find(|&s| !walked.contains(&s) && touch(c, s));
    }
    let mut out = vec![first, order[1], end_cap];
    out.extend(walked[1..].iter().copied());
    out.extend(sides.iter().copied().filter(|s| !walked.contains(s)));
    out
}

/// A body's faces in creation order: by the feature that made each (its place in the list), then in that Extrude's own
/// order. `None` when no face's maker is known.
fn face_creation_order(ev: &EvalCtx, faces: &[Name]) -> Option<Vec<usize>> {
    if let Some(order) = crate::naming::extrude_face_order(faces) {
        return Some(order);
    }
    let made: Vec<Option<usize>> = faces.iter().map(|f| f.creator().and_then(|c| ev.features.order_of(c))).collect();
    if made.iter().all(Option::is_none) {
        return None;
    }
    let mut rank = vec![usize::MAX; faces.len()];
    let mut makers: Vec<usize> = made.iter().flatten().copied().collect();
    makers.sort_unstable();
    makers.dedup();
    for m in makers {
        let mine: Vec<usize> = (0..faces.len()).filter(|&i| made[i] == Some(m)).collect();
        let mut roots: Vec<Name> = Vec::new();
        for &i in &mine {
            let r = Arc::new(faces[i].root().clone());
            if !roots.contains(&r) {
                roots.push(r);
            }
        }
        let within = crate::naming::extrude_face_order(&roots).unwrap_or_else(|| (0..roots.len()).collect());
        for &i in &mine {
            let r = roots.iter().position(|x| **x == *faces[i].root()).unwrap_or(0);
            rank[i] = within.iter().position(|&w| w == r).unwrap_or(r);
        }
    }
    let mut order: Vec<usize> = (0..faces.len()).collect();
    order.sort_by_key(|&i| (made[i].unwrap_or(usize::MAX), rank[i], i));
    Some(order)
}

/// The Split feature: a face split that splits nothing (the tool misses the faces or crosses them only part way) is
/// live's INFO, the part unchanged (depth batch 209); opSplitFace keeps the error.
pub fn split_feature(ev: &mut EvalCtx) -> FResult<()> {
    match split_part(ev) {
        Err(e) if ev.is("splitType", "FACE") && e.message == NO_SPLIT => {
            ev.infos.push(NO_SPLIT.into());
            Ok(())
        }
        r => r,
    }
}

pub fn split_part(ev: &mut EvalCtx) -> FResult<()> {
    if ev.is("splitType", "FACE") {
        return split_faces(ev);
    }
    let target_ids: Vec<BodyId> = ev.resolve_bodies(ev.query("targets")).into_iter().map(|i| ev.ctx.bodies[i].id.clone()).collect();
    if target_ids.is_empty() {
        return crate::regen::eval::err_at(&["targets"], "Select parts, surfaces, or curves to split.");
    }
    // std splitpart.fs / Onshape's opSplitPart texts.
    let Some(tool_ref) = ev.query("tool").first() else { return crate::regen::eval::err_at(&["tool"], "Select entity to split with.") };
    // A single face, plane or mate connector stays (std reports which).
    if !ev.bool("keepTools") {
        match tool_ref {
            Reference::Plane(_) | Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. } | Reference::MateConnector { .. } | Reference::Implicit { .. } => ev.infos.push("Planes and mate connectors will be kept.".into()),
            Reference::Face(_) => ev.infos.push("Faces selected as split tools must be kept.".into()),
            _ => {}
        }
    }
    let tool = resolve_tool(ev, tool_ref, ev.bool("useTrimmed"))?;
    // A whole cylinder's pieces: the faces left on one surface are one face, as Parasolid's (c2-rib-wrap's disc: its
    // lobe and the cut are one cylinder, 3 faces).
    let whole_cylinder = !ev.bool("useTrimmed") && matches!(tool_ref, Reference::Face(_)) && matches!(tool.shape.face_surface(), Ok(k::Surface::Cylinder { .. }));
    // A plane through the part's own face (that face's, a plane's, a mate connector's): the cut and the face one face, as
    // Parasolid's (c2-body-draft-naming's Split 2 at Extrude 1's cap, c2-genesis-trunk-hanger's Split 2 by a mate
    // connector: live's boxes 6/12/8). Only faces on the plane merge (the boss's Split 1 imprint stays).
    let face_plane = tool.plane;
    let on_plane = |f: &Shape, pl: &k::Plane| f.face_plane().ok().flatten().is_some_and(|q| q.normal.cross(pl.normal).length() < 1e-9 && (q.origin - pl.origin).dot(pl.normal).abs() < 1e-7);
    let both = ev.bool("keepBothSides");
    let front = ev.bool("keepFront");
    let mut changed = false;
    // Every target's kept pieces, named apart across the targets before they become parts (below).
    let mut kept: Vec<(BodyId, BodyKind, usize, NamedShape)> = Vec::new();
    // A part named from outside (an import's "Blend block") names each of its pieces so (live import24-step-split-plane).
    let mut own: Vec<(BodyId, String)> = Vec::new();
    // The targets split at once, each on its own thread (c2-surf-workshop-manualblend's Split 1: two sheets by a tube,
    // OCCT's 55 ms each); a target's error is met in its turn below.
    let shapes: Vec<Option<Shape>> = target_ids.iter().map(|id| if tool.body.as_ref() == Some(id) { None } else { index_of_body(ev, id).map(|i| ev.ctx.bodies[i].shape.clone()) }).collect();
    let split_one = |s: &Shape| k::split(std::slice::from_ref(s), std::slice::from_ref(&tool.shape), &k::BooleanOptions::default());
    let mut splits: Vec<Option<k::Result<k::OpResult>>> = if shapes.iter().flatten().count() >= 2 {
        use rayon::prelude::*;
        let (legacy, stop) = (k::kernel_legacy(), k::stop_state());
        shapes.par_iter().map(|s| s.as_ref().map(|s| k::with_stop_state(stop, || k::with_kernel_legacy(legacy.clone(), || split_one(s))))).collect()
    } else {
        shapes.iter().map(|s| s.as_ref().map(split_one)).collect()
    };
    for (tord, id) in target_ids.iter().enumerate() {
        if tool.body.as_ref() == Some(id) {
            continue;
        }
        let Some(ti) = index_of_body(ev, id) else { continue };
        let target = ev.ctx.bodies[ti].clone();
        let Some(res) = splits[tord].take() else { continue };
        let res = res.map_err(kerr("Tool entity cannot split the selected part/face."))?;
        let face_names = if target.kind == BodyKind::Wire { Vec::new() } else { ev.name_result(&[&target.shape_names(), &tool.names], &res.history, &res.shape, &BTreeMap::new(), None) };
        let mut pieces: Vec<(f64, DVec3, NamedShape)> = pieces_of(&res.shape, &face_names, target.kind, &tool.shape, ev.feature)
            .into_iter()
            .filter(|p| !p.shape.is_null())
            .map(|p| {
                // A sheet's cut is one edge per tool face, as Parasolid's: OCCT's stops where a periodic tool's seam
                // crosses it (c2-surf-workshop-manualblend's Split 1 by a tube: the loft's piece 4 edges, as live's).
                let p = match target.kind {
                    BodyKind::Surface => {
                        let j = k::join_target_seam_splits(&p.shape, &tool.shape)?;
                        if j.shape.count(ShapeType::Edge) >= p.shape.count(ShapeType::Edge) {
                            p
                        } else {
                            let names = ev.name_result(&[&p.names], &j.history, &j.shape, &BTreeMap::new(), None);
                            NamedShape { names: names_for(&j.shape, names), shape: j.shape }
                        }
                    }
                    _ => p,
                };
                if let Some(pl) = &face_plane {
                    let off = |s: &Shape| s.faces().iter().filter(|f| !on_plane(f, pl)).count();
                    if p.shape.faces().iter().filter(|f| on_plane(f, pl)).count() < 2 {
                        return Ok(p);
                    }
                    // (Merged only into a valid solid: an invalid one breaks the features after it.)
                    let un = k::unify_same_domain(&p.shape)?;
                    if un.shape.count(ShapeType::Face) >= p.shape.count(ShapeType::Face) || off(&un.shape) != off(&p.shape) || !un.shape.is_valid() {
                        return Ok(p);
                    }
                    let names = ev.name_result(&[&p.names], &un.history, &un.shape, &BTreeMap::new(), None);
                    return Ok(NamedShape { names: names_for(&un.shape, names), shape: un.shape });
                }
                if !whole_cylinder {
                    return Ok(p);
                }
                let un = k::unify_same_domain(&p.shape)?;
                let names = ev.name_result(&[&p.names], &un.history, &un.shape, &BTreeMap::new(), None);
                Ok(NamedShape { names: names_for(&un.shape, names), shape: un.shape })
            })
            .collect::<FResult<Vec<NamedShape>>>()?
            .into_iter()
            .map(|p| {
                let c = piece_center(&p.shape);
                let side = if target.kind == BodyKind::Surface { sheet_side(&tool, &p.shape, c) } else { side_of(&tool, c) };
                (side, c, p)
            })
            .collect();
        if pieces.len() < 2 {
            // A tool that reaches part way in only cuts a slit (left inside as an internal face or edge): live's error.
            if res.shape.faces().iter().chain(&res.shape.edges()).any(|s| s.orientation() == k::Orientation::Internal) {
                return err("Tool entity cannot split the selected part/face.");
            }
            // One side kept: a part the tool doesn't cut stays or goes by the side it lies on (live ui-parity
            // split-new-edit-reedit: Part 1 wholly behind Part 2's top face is gone once Keep both sides is off).
            if !both {
                changed = true;
                let side = side_of(&tool, piece_center(&target.shape));
                if (front && side < 0.0) || (!front && side > 0.0) {
                    remove_bodies(ev, std::slice::from_ref(id));
                }
            }
            continue;
        }
        changed = true;
        let q = |x: f64| (x * 1e9).round() as i64;
        pieces.sort_by(|a, b| q(b.0).cmp(&q(a.0)).then(q(a.1.x).cmp(&q(b.1.x))).then(q(a.1.y).cmp(&q(b.1.y))).then(q(a.1.z).cmp(&q(b.1.z))));
        // Live split-order-1123: the piece keeping the target's first face (in its creation order) that not every
        // piece keeps comes first, whichever way the tool faces and however big the pieces. A body several features
        // made: the earlier feature's faces first (c2-body-draft-naming's Split 2: Extrude 1's box is Part 1, the boss
        // Part 2).
        let holds = |p: &NamedShape, i: usize| p.names.faces.iter().any(|f| f.descends_from(&target.faces[i]));
        let first_held = |pieces: &[(f64, DVec3, NamedShape)], order: &[usize]| -> Vec<usize> {
            pieces.iter().map(|p| order.iter().position(|&i| holds(&p.2, i) && !pieces.iter().all(|o| holds(&o.2, i))).unwrap_or(usize::MAX)).collect()
        };
        let by_keys = |keys: Vec<usize>| {
            let mut idx: Vec<usize> = (0..keys.len()).collect();
            idx.sort_by_key(|&j| keys[j]);
            idx
        };
        // Piece ids as v0.4.71 gave them (a saved document's Body references name them): only a body one Extrude made
        // ordered by its faces.
        let ids = match crate::naming::extrude_face_order(&target.faces) {
            Some(order) => by_keys(first_held(&pieces, &order)),
            None => (0..pieces.len()).collect(),
        };
        let kept_side = |p: &(f64, DVec3, NamedShape)| both || if front { p.0 > 0.0 } else { p.0 < 0.0 };
        let mut id_of = vec![0; pieces.len()];
        for (j, &k) in ids.iter().filter(|&&k| kept_side(&pieces[k])).enumerate() {
            id_of[k] = j;
        }
        let names = match face_creation_order(ev, &target.faces).map(|o| sides_round_the_profile(&target, o)) {
            Some(order) => by_keys(first_held(&pieces, &order)),
            None => (0..pieces.len()).collect(),
        };
        let names = sheet_start_first(&target, &pieces, names);
        let names: Vec<usize> = names.into_iter().filter(|&k| kept_side(&pieces[k])).collect();
        let mut slots: Vec<Option<(f64, DVec3, NamedShape)>> = pieces.into_iter().map(Some).collect();
        let pieces: Vec<(usize, (f64, DVec3, NamedShape))> = names.into_iter().filter_map(|k| slots[k].take().map(|p| (id_of[k], p))).collect();
        // Live ("qa5 booleans"): every piece is a new part (new id) in the
        // source's colour, at the end of the parts list.
        ev.ctx.bodies.remove(ti);
        for (j, (_, _, p)) in pieces.into_iter() {
            let bid = BodyId { feature: ev.feature, index: (tord * 64 + j) as u32 };
            ev.ctx.piece_of(&bid, id);
            if ev.ctx.own_names.contains(id) {
                own.push((bid.clone(), target.name.clone()));
            }
            let p = match &face_plane {
                Some(pl) => loft_rims_run(p, pl, |f| f.creator().is_some_and(|c| ev.features.is_type(c, "loft"))),
                None => p,
            };
            kept.push((bid, target.kind, target.color, p));
        }
    }
    // One tool through several bodies names each body's cut face alike (it comes from the tool): apart per part, as
    // Parasolid's, so a face picked on one ring is that ring's only (user P0 11-04, the Gyro: a Chamfer of one ring's
    // cut face chamfered all three). A reference made before still finds every one (`descends_from`), as it did.
    if kept.len() > 1 {
        let mut named: Vec<NamedShape> = kept.iter().map(|k| k.3.clone()).collect();
        crate::regen::eval::name_pieces_apart(&mut named, ev.feature);
        for (k, n) in kept.iter_mut().zip(named) {
            k.3 = n;
        }
    }
    for (bid, kind, color, p) in kept {
        let name = match own.iter().find(|o| o.0 == bid) {
            Some((_, n)) => {
                ev.ctx.own_names.insert(bid.clone());
                n.clone()
            }
            None => ev.ctx.alloc_part_name(kind),
        };
        ev.ctx.bodies.push(Arc::new(Body::new(bid, name, kind, p.shape, p.names.faces, color, ev.feature)));
    }
    if !changed {
        // Live "fs (10-25 06:15)": an info (the feature's only one), the
        // part and the tool unchanged.
        ev.infos.clear();
        ev.infos.push("Selected entity does not split selected parts.".into());
        return Ok(());
    }
    if !ev.bool("keepTools")
        && let Some(id) = &tool.body
    {
        remove_bodies(ev, std::slice::from_ref(id));
    }
    Ok(())
}

/// A loft's sides cut by a plane: live runs the edges between them and the cut clockwise about the plane's normal, the
/// sides on the lower half's left (USER-FLOW-3's Split 1; ASYM-FILLET-SIDE's lofts, where a block's run the other way):
/// an asymmetric fillet's first radius lies on the left. Ours run as the intersection came out.
fn loft_rims_run(p: NamedShape, plane: &k::Plane, loft: impl Fn(&Name) -> bool) -> NamedShape {
    if !p.names.faces.iter().any(&loft) {
        return p;
    }
    let faces = p.shape.faces();
    let against = |i: usize, e: &Shape, ef: &[Vec<u32>]| -> Option<bool> {
        let [a, b] = ef.get(i)?[..] else { return None };
        let of_loft = |f: u32| loft(&p.names.faces[f as usize]);
        let (cut, side) = if of_loft(a) { (b, a) } else { (a, b) };
        let on_cut = faces[cut as usize].face_plane().ok()??;
        if of_loft(cut) || !of_loft(side) || on_cut.normal.cross(plane.normal).length() > 1e-9 || (on_cut.origin - plane.origin).dot(plane.normal).abs() > 1e-7 {
            return None;
        }
        let info = e.edge_info().ok()?;
        let mid = 0.5 * (info.first_param + info.last_param);
        let out = faces[side as usize].normal_at_point(e.point_at(mid).ok()?).ok()?;
        Some(e.tangent_at(mid).ok()?.dot(out.cross(plane.normal)) < 0.0)
    };
    let Ok(ef) = p.shape.edge_faces() else { return p };
    let flip: Vec<Shape> = p.shape.edges().into_iter().enumerate().filter(|(i, e)| against(*i, e, &ef) == Some(true)).map(|(_, e)| e).collect();
    if flip.is_empty() {
        return p;
    }
    match k::reverse_edge_curves(&p.shape, &flip) {
        Ok(shape) if shape.is_valid() && shape.count(ShapeType::Face) == faces.len() => NamedShape { shape, names: p.names },
        _ => p,
    }
}

/// Parasolid runs the straight edges a planar tool makes along the + side of their largest component (live
/// c2-genesis-trunk-hanger Split 4: its edges along y run +y on faces tilted either way, the one up a face runs up).
fn new_lines_run_up(old: &Shape, new: Shape, planes: &[k::Plane]) -> Shape {
    let tol = new.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0) * 1e-9;
    let old_lines: Vec<(DVec3, DVec3)> = old.edges().iter().filter(|e| e.edge_info().is_ok_and(|i| matches!(i.curve, k::Curve::Line { .. }))).filter_map(|e| e.endpoints().ok()).collect();
    let on_old = |p: DVec3| old_lines.iter().any(|&(a, b)| (p - a).cross(b - a).length() <= tol * (b - a).length() && (p - a).dot(p - b) <= 0.0);
    let flip: Vec<Shape> = new
        .edges()
        .into_iter()
        .filter(|e| {
            let (Ok(info), Ok((s, t))) = (e.edge_info(), e.endpoints()) else { return false };
            let on_tool = |p: DVec3| planes.iter().any(|pl| (p - pl.origin).dot(pl.normal).abs() <= tol);
            let d = t - s;
            let big = if d.x.abs() >= d.y.abs().max(d.z.abs()) { d.x } else if d.y.abs() >= d.z.abs() { d.y } else { d.z };
            matches!(info.curve, k::Curve::Line { .. }) && on_tool(s) && on_tool(t) && !on_old((s + t) / 2.0) && big < 0.0
        })
        .collect();
    if flip.is_empty() {
        return new;
    }
    match k::reverse_edge_curves(&new, &flip) {
        Ok(shape) if shape.is_valid() && shape.count(ShapeType::Face) == new.count(ShapeType::Face) => shape,
        _ => new,
    }
}

fn split_faces(ev: &mut EvalCtx) -> FResult<()> {
    let targets = by_body(ev.resolve_faces(ev.query("faceTargets")));
    if targets.is_empty() {
        return crate::regen::eval::err_at(&["faceTargets"], "Select faces to split.");
    }
    let tool_refs = ev.query("faceTools");
    if tool_refs.is_empty() {
        return crate::regen::eval::err_at(&["faceTools"], "Select entities to split with.");
    }
    let curves = resolve_curves(ev, tool_refs)?;
    let direction = if ev.is("projectionType", "NORMAL_TO_TARGET") {
        None
    } else if ev.bool("useSketchPlaneDirection") {
        tool_refs
            .iter()
            .find_map(|r| match r {
                Reference::SketchEntity { sketch, .. } | Reference::Sketch(sketch) => ev.ctx.sketch(*sketch).map(|s| s.frame.normal),
                _ => None,
            })
            .or_else(|| (!curves.is_empty()).then_some(DVec3::Z))
    } else {
        match ev.query("directionQuery").first() {
            Some(r) => Some(ev.resolve_direction(r).ok_or_else(|| crate::regen::eval::FeatureError::at(&["directionQuery"], "Select edge projection direction for split."))?),
            None if curves.is_empty() => None,
            None => return crate::regen::eval::err_at(&["directionQuery"], "Select edge projection direction for split."),
        }
    };
    // Surface-like tools (faces, planes, sheet bodies).
    let mut surf_tools: Vec<Shape> = Vec::new();
    let mut tool_planes: Vec<k::Plane> = Vec::new();
    let mut tool_bodies: Vec<BodyId> = Vec::new();
    for r in tool_refs {
        match r {
            Reference::Face(_) => {
                for (bi, fi) in ev.resolve_faces(std::slice::from_ref(r)) {
                    let face = ev.face_shape(bi, fi)?;
                    // FeatureScript opSplitFace "extendToCompletion": planar tools split as whole planes.
                    let plane = face.face_plane().ok().flatten();
                    match &plane {
                        Some(pl) if ev.bool("extendToCompletion") => surf_tools.push(big_plane_face(ev, pl)?),
                        _ => surf_tools.push(face),
                    }
                    tool_planes.extend(plane);
                }
            }
            Reference::Body(id) => {
                if let Some(b) = ev.ctx.body(id) {
                    if b.kind == BodyKind::Surface {
                        surf_tools.push(b.shape.clone());
                    }
                    if matches!(b.kind, BodyKind::Surface | BodyKind::Wire) {
                        tool_bodies.push(b.id.clone());
                    }
                }
            }
            Reference::Plane(_) | Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. } | Reference::MateConnector { .. } | Reference::Implicit { .. } => {
                if let Some(f) = ev.resolve_plane(r) {
                    let pl = kernel_plane(&f);
                    surf_tools.push(big_plane_face(ev, &pl)?);
                    tool_planes.push(pl);
                }
            }
            _ => {}
        }
    }
    let target_ids: Vec<(BodyId, Vec<usize>)> = targets.into_iter().map(|(bi, fs)| (ev.ctx.bodies[bi].id.clone(), fs)).collect();
    let mut changed = false;
    for (id, fs) in target_ids {
        let Some(bi) = index_of_body(ev, &id) else { continue };
        let body = ev.ctx.bodies[bi].clone();
        let faces: Vec<Shape> = fs.iter().filter_map(|f| body.shape.sub_shape(ShapeType::Face, *f).ok()).collect();
        let target = Shape::compound(&faces);
        // A curve that misses a face projects onto the others (c2-hunting-knife's Split 3: the edge's arc lies over
        // one of the two spine faces); the error only when none projects anywhere.
        let mut imprint: Vec<Shape> = Vec::new();
        let mut missed = None;
        for face in &faces {
            for c in &curves {
                match project_onto(&c.shape, face, direction) {
                    Ok(edges) => imprint.extend(edges),
                    Err(e) => missed = Some(e),
                }
            }
        }
        if let Some(e) = missed.filter(|_| imprint.is_empty() && surf_tools.is_empty()) {
            return Err(e);
        }
        for t in &surf_tools {
            if let Ok(sec) = k::section(&target, t) {
                imprint.extend(sec.shape.edges());
            }
        }
        if imprint.is_empty() {
            continue;
        }
        let res = k::imprint_kept(&body.shape, &imprint).map_err(kerr("Tool entity cannot split the selected part/face."))?;
        let res_solid = if body.kind == BodyKind::Solid { res.shape.solids().into_iter().next().unwrap_or(res.shape.clone()) } else { res.shape.clone() };
        if res_solid.count(ShapeType::Face) <= body.shape.count(ShapeType::Face) {
            continue;
        }
        let empty = ShapeNames::default();
        let names = ev.name_result(&[&body.shape_names(), &empty], &res.history, &res.shape, &BTreeMap::new(), None);
        // Keep only the target body's pieces (drop imprinted tool remnants).
        let names: Vec<Name> = res_solid.faces().iter().map(|f| res.shape.index_of(f, ShapeType::Face).and_then(|i| names.get(i).cloned()).unwrap_or_else(|| Arc::new(TopoName::face(ev.feature, Role::New(0))))).collect();
        let names = dedup_names(ev, names);
        let res_solid = new_lines_run_up(&body.shape, res_solid, &tool_planes);
        ev.replace_body(bi, res_solid, names);
        changed = true;
    }
    if !changed {
        return err(NO_SPLIT);
    }
    if !ev.bool("keepToolSurfaces") {
        remove_bodies(ev, &tool_bodies);
    }
    Ok(())
}
