//! Revolve (solid and thin), full or partial, one or two directions,
//! symmetric, with blind and "up to" end types.
//!
//! Up-to end types (method):
//! * Up to vertex / mate connector: the angle from the profile to the point
//!   around the axis is computed directly (angle between the radial
//!   directions of the profile centroid and the point, in the revolve
//!   sense), then the profile is revolved by that angle (plus the angular
//!   offset).
//! * Up to face / plane / part / next: the profile is revolved by almost a
//!   full turn (an open "C"), the C is split by the bounding entity (a plane
//!   becomes a large planar face; a part or "next" uses the solids), and the
//!   piece that contains the start of the sweep (a point of the profile
//!   rotated by a tiny angle) is kept. Angular offsets rotate the bounding
//!   entity back towards the profile. The cut face is named `CapEnd`.
//! * A second end position ("hasStartBound") is built the same way around
//!   the reversed axis and fused with the first side; two blind sides are a
//!   single revolve.

use crate::display::BodyKind;
use crate::naming::ShapeNames;
use crate::reference::{Reference, Role};
use crate::regen::eval::{EvalCtx, FResult, FeatureError, NamedShape, Profile, err, kernel_plane, names_for, sweep_names};
use glam::DVec3;
use noshape_kernel as k;
use noshape_kernel::{Shape, ShapeType};
use std::collections::BTreeMap;
use std::f64::consts::TAU;

pub const PERPENDICULAR: &str = "Revolved face is perpendicular to axis.";

/// A planar profile whose plane is normal to the axis: live's kernel refuses to revolve it (REVOLVE_PERPENDICULAR).
pub fn perpendicular_to(profiles: &[Profile], axis: DVec3) -> bool {
    profiles.iter().any(|p| p.frame.normal.cross(axis).length() < 1e-9 && p.shape.faces().iter().all(|f| f.is_planar()))
}

pub fn eval(ev: &mut EvalCtx) -> FResult<()> {
    let thin = match ev.enum_("bodyType") {
        "SOLID" => false,
        "THIN" => true,
        _ => return surface(ev),
    };
    let refs = ev.query(if thin { "wallShape" } else { "entities" });
    if refs.is_empty() {
        // std revolve.fs: REVOLVE_SELECT_FACES, else (Thin too) REVOLVE_SURF_NO_CURVE.
        return crate::regen::eval::err_at(if thin { &["surfaceEntities"] } else { &["entities"] }, if thin { "Select sketch curves to revolve." } else { "Select face or sketch region to revolve." });
    }
    let Some(axis_ref) = ev.query("axis").first() else { return crate::regen::eval::err_at(&["axis"], "Select the axis to revolve around.") };
    let Some((origin, axis)) = ev.resolve_axis(axis_ref) else { return crate::regen::eval::err_at(&["axis"], "Select the axis to revolve around.") };
    ev.ctx.revolve_axes.push((ev.feature, axis));
    // Live "psb (10-24 e)": an open wall's Thickness 1 follows the axis as
    // its edge is directed, not Opposite direction.
    let turning = |f: &crate::display::PlaneFrame, m: DVec3| {
        let r = m - origin - axis * (m - origin).dot(axis);
        let d = axis.cross(r).normalize_or_zero();
        if d == DVec3::ZERO { f.normal } else { d }
    };
    let axis = if ev.bool("oppositeDirection") { -axis } else { axis };
    let profiles = if thin { super::thin::thin_profiles_sided(ev, refs, super::thin::WallSide::Along(&turning), true)? } else { ev.profiles(&ev.sketches_as_regions(refs))? };
    if !thin && profiles.is_empty() {
        // (A whole sketch without a region: std's query is empty.)
        return crate::regen::eval::err_at(&["entities"], "Select face or sketch region to revolve.");
    }
    // (Live's kernel: REVOLVE_PERPENDICULAR, no field marked; rv131-axis-normal.)
    if !thin && perpendicular_to(&profiles, axis) {
        return err(PERPENDICULAR);
    }
    let full = full_revolve(ev);
    let mut tools = Vec::new();
    for p in &profiles {
        let tool = if full {
            let res = k::revolve_turned(&p.shape, origin, axis).map_err(revolve_failed)?;
            let names = sweep_names(ev, p, &res, false, false);
            NamedShape::new(res.shape, names)
        } else {
            partial(ev, p, origin, axis)?
        };
        if thin {
            tools.push(tool);
            continue;
        }
        let ways: Vec<_> = p.shape.edges().iter().enumerate().filter_map(|(i, e)| drawn_way(ev, e, p.edge_sources.get(i))).collect();
        tools.push(live_edge_directions(ev, tool, &ways, origin, axis, true)?);
    }
    let op = ev.enum_("operationType").to_string();
    let scope = super::extrude::scope(ev);
    ev.apply_operation(tools, &op, scope, BodyKind::Solid)
}

/// Surface revolve: edges and sketch curves revolved into surfaces (each
/// connected chain one surface body), with the same end types as solids.
fn surface(ev: &mut EvalCtx) -> FResult<()> {
    use super::helpers_a::{resolve_curves, wires_from};
    let refs = ev.query("surfaceEntities").to_vec();
    if refs.is_empty() {
        return crate::regen::eval::err_at(&["surfaceEntities"], "Select sketch curves to revolve.");
    }
    let Some(axis_ref) = ev.query("axis").first() else { return crate::regen::eval::err_at(&["axis"], "Select the axis to revolve around.") };
    let Some((origin, axis)) = ev.resolve_axis(axis_ref) else { return crate::regen::eval::err_at(&["axis"], "Select the axis to revolve around.") };
    ev.ctx.revolve_axes.push((ev.feature, axis));
    let axis = if ev.bool("oppositeDirection") { -axis } else { axis };
    let edges = resolve_curves(ev, &refs)?;
    if edges.is_empty() {
        return crate::regen::eval::err_at(&["surfaceEntities"], "Select sketch curves to revolve.");
    }
    let x = axis.any_orthonormal_vector();
    let frame = crate::display::PlaneFrame { origin, x, y: axis.cross(x), normal: axis };
    let picks: Vec<_> = edges.iter().map(|e| e.source.clone()).collect();
    let mut tools = Vec::new();
    for (i, w) in wires_from(&edges)?.into_iter().enumerate() {
        let edge_sources: Vec<crate::reference::Source> = w
            .edges()
            .iter()
            .map(|e| {
                let mid = |s: &Shape| s.edge_info().ok().map(|inf| s.point_at((inf.first_param + inf.last_param) / 2.0).unwrap_or(inf.start));
                edges.iter().find(|x| x.shape.is_same(e) || matches!((mid(&x.shape), mid(e)), (Some(a), Some(b)) if a.distance(b) < 1e-9)).map(|x| x.source.clone()).unwrap_or(crate::reference::Source::Index(i as u32))
            })
            .collect();
        let key = edge_sources.first().cloned().unwrap_or(crate::reference::Source::Index(i as u32));
        let p = Profile { shape: w, frame, edge_sources, key, from_face: false, was: Default::default() };
        let tool = if full_revolve(ev) {
            let res = k::revolve(&p.shape, origin, axis, TAU).map_err(revolve_failed)?;
            let names = sweep_names(ev, &p, &res, false, false);
            NamedShape::new(res.shape, names)
        } else {
            partial(ev, &p, origin, axis)?
        };
        let ways = chain_ways(ev, &p, &picks);
        tools.push(live_edge_directions(ev, tool, &ways, origin, axis, false)?);
    }
    // Add sews each to the sheets it meets (live c2-opt-revolve-surface-add-mirror-reapply's Revolve 2: one sheet).
    // Nothing to join: live's INFO BOOLEAN_UNION_NO_OP (its Revolve 3), a sheet of its own.
    if ev.is("surfaceOperationType", "ADD") {
        let (before, n) = (ev.ctx.bodies.len(), tools.len());
        for t in tools {
            super::bshared::surface_result(ev, t)?;
        }
        if ev.ctx.bodies.len() == before + n {
            ev.infos.push(crate::regen::eval::NO_GEOMETRY_CHANGE.into());
        }
        return Ok(());
    }
    ev.apply_operation(tools, "NEW", None, BodyKind::Surface)
}

/// End of one revolve side.
enum Side {
    Angle(f64),
    /// Split the sweep by this shape.
    Tool(Shape),
}

/// Onshape's REVOLVE_FAILED for a revolve the kernel can't make (live err18: the axis across the profile); the kernel's
/// reason isn't shown.
fn revolve_failed(e: k::KernelError) -> FeatureError {
    if e.to_string().contains("cancelled") {
        return e.into();
    }
    log::debug!("revolve: {e}");
    fe("Revolve would create self-intersecting part.")
}

fn fe(m: &str) -> FeatureError {
    FeatureError::new(m)
}

/// Point inside the profile face (projection of its centroid).
fn profile_point(p: &Profile) -> FResult<DVec3> {
    let c = p.shape.centroid()?;
    Ok(p.shape.project_point(c).map(|x| x.point).unwrap_or(c))
}

/// Revolve angle (0, 2π] from `from` to `to` around the axis.
fn angle_to(origin: DVec3, axis: DVec3, from: DVec3, to: DVec3) -> Option<f64> {
    let radial = |q: DVec3| {
        let v = q - origin;
        v - axis * v.dot(axis)
    };
    let (a, b) = (radial(from), radial(to));
    if a.length() < 1e-12 || b.length() < 1e-12 {
        return None;
    }
    let mut ang = a.cross(b).dot(axis).atan2(a.dot(b));
    if ang <= 1e-12 {
        ang += TAU;
    }
    Some(ang)
}

/// std adjustAngle: a typed angle within one turn, -30 deg being 330 (live feat19-revolve-angle-typed); a full turn stays.
fn blind_angle(ev: &EvalCtx, id: &str) -> FResult<f64> {
    let a = ev.angle(id)?;
    Ok(if (a - TAU).abs() < 1e-11 { TAU } else { a.rem_euclid(TAU) })
}

/// One side's end (`prefix` "end" or "start" selects the parameter ids).
fn side_end(ev: &EvalCtx, p: &Profile, origin: DVec3, axis: DVec3, first: bool) -> FResult<Side> {
    let (bound_id, face_id, body_id, vertex_id, has_off, off_id, off_flip) = if first {
        ("endBound", "endBoundEntityFace", "endBoundEntityBody", "endBoundEntityVertex", "endBoundHasOffset", "endBoundOffset", "endBoundOffsetFlip")
    } else {
        ("startBound", "startBoundEntityFace", "startBoundEntityBody", "startBoundEntityVertex", "startBoundHasOffset", "startBoundOffset", "startBoundOffsetFlip")
    };
    let bound = ev.enum_(bound_id).to_string();
    if bound == "BLIND" {
        // std revolve.fs: a blind second end position is a start angle in
        // the revolve's own sense (the sweep runs from it to the end); its
        // flip only applies to the up-to types (live oracle_p1 R4/R4b).
        return Ok(Side::Angle(blind_angle(ev, if first { "angle" } else { "angleBack" })?));
    }
    // An offset turns the bound on the revolve's own way: the end past the entity, the start (whose `axis` here is
    // the revolve's reversed) short of it (live c2-opt-revolve-thin-up-to: end up to Right + 10 deg, 100 deg;
    // c2-opt-revolve-start-bound: start up to Right + 15 deg, from 105 deg).
    let off = if ev.bool(has_off) {
        let o = ev.angle(off_id)?;
        let o = if ev.bool(off_flip) { -o } else { o };
        if first { -o } else { o }
    } else {
        0.0
    };
    let rot_back = |s: Shape| -> FResult<Shape> {
        if off == 0.0 {
            return Ok(s);
        }
        Ok(s.transformed(&k::Transform::Rotate { origin, axis, angle: -off })?)
    };
    match bound.as_str() {
        "UP_TO_VERTEX" => {
            let Some(r) = ev.query(vertex_id).first() else { return crate::regen::eval::err_at(&[vertex_id], "Select a vertex or mate connector to terminate the revolve.") };
            let q = ev.resolve_vertex_point(r).ok_or_else(|| FeatureError::at(&[vertex_id], "Select a vertex or mate connector to terminate the revolve."))?;
            let a = angle_to(origin, axis, profile_point(p)?, q).ok_or_else(|| fe("Could not create revolve with provided bounds. Check input."))?;
            let a = a - off;
            if a <= 1e-9 {
                return err("Could not create revolve with provided bounds. Check input.");
            }
            Ok(Side::Angle(a))
        }
        "UP_TO_SURFACE" => {
            let Some(r) = ev.query(face_id).first() else { return crate::regen::eval::err_at(&[face_id], "Select a face to terminate the revolve.") };
            let target = match r {
                Reference::Face(_) => {
                    let (bi, fi) = *ev.resolve_faces(std::slice::from_ref(r)).first().ok_or_else(|| FeatureError::at(&[face_id], "Select a face to terminate the revolve."))?;
                    let f = ev.face_shape(bi, fi)?;
                    match f.face_plane()? {
                        // Planar faces bound like their (large) plane.
                        Some(pl) => big_face(ev, &pl)?,
                        None => f,
                    }
                }
                _ => {
                    let f = ev.resolve_plane(r).ok_or_else(|| FeatureError::at(&[face_id], "Select a face to terminate the revolve."))?;
                    big_face(ev, &kernel_plane(&f))?
                }
            };
            Ok(Side::Tool(rot_back(target)?))
        }
        "UP_TO_BODY" => {
            let Some(r) = ev.query(body_id).first() else { return crate::regen::eval::err_at(&[body_id], "Select a part to terminate the revolve.") };
            let bi = *ev.resolve_bodies(std::slice::from_ref(r)).first().ok_or_else(|| FeatureError::at(&[body_id], "Select a part to terminate the revolve."))?;
            Ok(Side::Tool(rot_back(ev.ctx.bodies[bi].shape.clone())?))
        }
        "UP_TO_NEXT" => {
            let solids: Vec<Shape> = ev.ctx.bodies.iter().filter(|b| b.kind == BodyKind::Solid).map(|b| b.shape.clone()).collect();
            if solids.is_empty() {
                return err("No available up to next targets.");
            }
            Ok(Side::Tool(rot_back(Shape::compound(&solids))?))
        }
        other => err(format!("Unsupported end type {other}")),
    }
}

fn big_face(ev: &EvalCtx, pl: &k::Plane) -> FResult<Shape> {
    let ext = ev.model_extent() * 4.0;
    let c = ev.ctx.bounds().map(|(a, b)| (a + b) * 0.5).unwrap_or(DVec3::ZERO);
    let l = pl.to_local(c);
    Ok(k::make_plane_face(pl, l.x - ext, l.x + ext, l.y - ext, l.y + ext)?)
}

/// Named revolve of one side up to its end, around `axis` (already
/// oriented). `cap_end` names the far cap. `past` (an up-to start bound): the turn after the first hit instead, from it
/// round to the profile (live c2-opt-revolve-start-bound: start up to Right + 15 deg, end 45: 300 deg).
fn revolve_side(ev: &EvalCtx, p: &Profile, origin: DVec3, axis: DVec3, side: Side, cap_end: bool, past: bool) -> FResult<NamedShape> {
    let far_role = |p: &Profile| if cap_end { Role::CapEnd(Some(p.key.clone())) } else { Role::CapStart(Some(p.key.clone())) };
    match side {
        Side::Angle(a) => {
            let (axis, a) = if a < 0.0 { (-axis, -a) } else { (axis, a) };
            let res = k::revolve(&p.shape, origin, axis, a.min(TAU)).map_err(revolve_failed)?;
            Ok(NamedShape::new(res.shape.clone(), side_names(ev, p, &res, &far_role(p))))
        }
        Side::Tool(tool) => {
            // Almost a full turn, split by the bounding entity.
            // (Past the hit: the sliver left out at the start, so the last piece ends on the profile, where the other side
            // starts.)
            let res = if past { k::revolve_between(&p.shape, origin, axis, TAU * 1e-4, TAU) } else { k::revolve(&p.shape, origin, axis, TAU * (1.0 - 1e-4)) };
            let res = res.map_err(|_| fe("Could not create revolve with provided bounds. Check input."))?;
            let names = names_for(&res.shape, side_names(ev, p, &res, &far_role(p)));
            let split = k::split(std::slice::from_ref(&res.shape), std::slice::from_ref(&tool), &k::BooleanOptions::default()).map_err(|_| fe("Could not create revolve with provided bounds. Check input."))?;
            // Faces coming from the tool are the new end cap.
            let mut roles = BTreeMap::new();
            for r in &split.history.records {
                if r.arg >= 1 && r.input_kind == ShapeType::Face && r.output_kind == ShapeType::Face && matches!(r.relation, k::Relation::Modified | k::Relation::Kept | k::Relation::Generated) {
                    roles.insert(r.output_index, far_role(p));
                }
            }
            let empty = ShapeNames::default();
            let all = ev.name_result(&[&names, &empty], &split.history, &split.shape, &roles, None);
            // The piece containing the start of the sweep.
            let start = profile_point(p)?;
            let probe = k::Transform::Rotate { origin, axis, angle: 1e-3 }.matrix().transform_point3(start);
            let solids = split.shape.solids();
            let first = solids
                .iter()
                .position(|s| matches!(s.classify_point(probe, 1e-9), Ok(k::PointClass::Inside)))
                .ok_or_else(|| fe("Could not create revolve with provided bounds. Check input."))?;
            if solids[first].volume().unwrap_or(0.0) >= res.shape.volume().unwrap_or(0.0) * (1.0 - 1e-6) {
                return err("Could not create revolve with provided bounds. Check input.");
            }
            let piece = if past {
                Shape::compound(&solids.iter().enumerate().filter(|(i, _)| *i != first).map(|(_, s)| s.clone()).collect::<Vec<_>>())
            } else {
                solids[first].clone()
            };
            let faces = piece
                .faces()
                .iter()
                .map(|f| split.shape.index_of(f, ShapeType::Face).and_then(|i| all.get(i).cloned()).unwrap_or_else(|| std::sync::Arc::new(crate::reference::TopoName::face(ev.feature, Role::New(0)))))
                .collect();
            Ok(NamedShape::new(piece, faces))
        }
    }
}

/// A half turn of a region with an edge on its axis: its caps lie in one plane and meet there, one face as live's
/// (revolve-copy-dirs-axis-1211: no edge on the axis); the edges ending on the axis stay apart.
fn half_turn_caps_joined(ev: &EvalCtx, shape: Shape, names: Vec<crate::naming::Name>, origin: DVec3, axis: DVec3, angle: f64) -> FResult<NamedShape> {
    if (angle.abs() - TAU / 2.0).abs() > 1e-9 {
        return Ok(NamedShape::new(shape, names));
    }
    let on_axis = |p: DVec3| (p - origin).cross(axis).length() < 1e-9 * axis.length().max(1e-12);
    let axial = |e: &Shape| e.endpoints().is_ok_and(|(a, b)| a.distance(b) > 1e-9 && on_axis(a) && on_axis(b)) && super::helpers_a::edge_mid(e).is_some_and(on_axis);
    let edges = shape.edges();
    let on: Vec<DVec3> = edges.iter().filter(|e| axial(e)).filter_map(|e| e.endpoints().ok()).flat_map(|(a, b)| [a, b]).collect();
    if on.is_empty() || shape.solids().is_empty() {
        return Ok(NamedShape::new(shape, names));
    }
    let at_axis = |p: DVec3| on.iter().any(|q| q.distance(p) < 1e-9);
    let meets: Vec<Shape> = edges.into_iter().filter(|e| !axial(e) && e.endpoints().is_ok_and(|(a, b)| at_axis(a) || at_axis(b))).collect();
    k::mark_kept_ends(&shape, &meets)?;
    let unified = k::unify_same_domain(&shape)?;
    let un = names_for(&shape, names);
    let names = ev.name_result(&[&un], &unified.history, &unified.shape, &BTreeMap::new(), None);
    Ok(NamedShape::new(unified.shape, names))
}

/// Start cap, far cap (`far` role) and side names of one revolved side.
fn side_names(ev: &EvalCtx, p: &Profile, res: &k::OpResult, far: &Role) -> Vec<crate::naming::Name> {
    let mut roles = BTreeMap::new();
    for f in res.history.first_faces() {
        roles.insert(f, Role::CapStart(Some(p.key.clone())));
    }
    for f in res.history.last_faces() {
        roles.insert(f, far.clone());
    }
    for r in &res.history.records {
        if r.arg == 0
            && r.input_kind == ShapeType::Edge
            && r.relation == k::Relation::Generated
            && r.output_kind == ShapeType::Face
            && let Some(src) = p.edge_sources.get(r.input_index as usize)
        {
            roles.entry(r.output_index).or_insert_with(|| Role::Side(src.clone()));
        }
    }
    let empty = ShapeNames::default();
    ev.name_result(&[&empty], &res.history, &res.shape, &roles, None)
}

/// Full revolve on, or a Blind revolve of 0° on one side (live errors-1123 revolve angle0: a full ring, no error).
fn full_revolve(ev: &EvalCtx) -> bool {
    ev.bool("fullRevolve") || (ev.is("endBound", "BLIND") && !ev.bool("symmetric") && !ev.bool("hasStartBound") && blind_angle(ev, "angle").is_ok_and(|a| a.abs() < 1e-12))
}

fn partial(ev: &EvalCtx, p: &Profile, origin: DVec3, axis: DVec3) -> FResult<NamedShape> {
    let blind = ev.is("endBound", "BLIND");
    if blind && ev.bool("symmetric") {
        let a = blind_angle(ev, "angle")?;
        let res = k::revolve_between(&p.shape, origin, axis, -a * 0.5, a * 0.5).map_err(revolve_failed)?;
        let names = sweep_names(ev, p, &res, true, true);
        return half_turn_caps_joined(ev, res.shape, names, origin, axis, a);
    }
    let first = side_end(ev, p, origin, axis, true)?;
    let second = if ev.bool("hasStartBound") { Some(side_end(ev, p, origin, -axis, false)?) } else { None };
    match (first, second) {
        (Side::Angle(a), None) => {
            let res = k::revolve(&p.shape, origin, axis, a).map_err(revolve_failed)?;
            let names = sweep_names(ev, p, &res, true, true);
            half_turn_caps_joined(ev, res.shape, names, origin, axis, a)
        }
        // Two blind angles: one revolve from the start angle to the end
        // (start 45°, end 90°: 45° to 90°; start 330°, end 30°: −30° to 30°).
        (Side::Angle(a), Some(Side::Angle(_))) if ev.is("startBound", "BLIND") => {
            let start = blind_angle(ev, "angleBack")?;
            let from = if start < a { start } else { start - TAU };
            let res = k::revolve_between(&p.shape, origin, axis, from, a).map_err(revolve_failed)?;
            let names = sweep_names(ev, p, &res, true, true);
            half_turn_caps_joined(ev, res.shape, names, origin, axis, a - from)
        }
        (first, None) => revolve_side(ev, p, origin, axis, first, true, false),
        // Up to an entity from a blind start angle: the profile turned to
        // the start first.
        (first, Some(Side::Angle(start))) if ev.is("startBound", "BLIND") => {
            if start.abs() < 1e-12 {
                return revolve_side(ev, p, origin, axis, first, true, false);
            }
            let turned = Profile {
                shape: p.shape.transformed(&k::Transform::Rotate { origin, axis, angle: start })?,
                frame: p.frame,
                edge_sources: p.edge_sources.clone(),
                key: p.key.clone(),
                from_face: p.from_face,
                was: p.was.clone(),
            };
            revolve_side(ev, &turned, origin, axis, first, true, false)
        }
        (first, Some(second)) => {
            let a = revolve_side(ev, p, origin, axis, first, true, false)?;
            // An up-to start is met turning the revolve's own way (opRevolve's start sense: its flag against the
            // end's); turned the other way with Start opposite direction.
            let own_way = matches!(second, Side::Tool(_)) && ev.bool("startOppositeDirection") == ev.bool("oppositeDirection");
            let b = if own_way { revolve_side(ev, p, origin, axis, second, false, true)? } else { revolve_side(ev, p, origin, -axis, second, false, false)? };
            let fused = k::boolean(k::BooleanOp::Fuse, std::slice::from_ref(&a.shape), std::slice::from_ref(&b.shape), &k::BooleanOptions::default())?;
            let names = ev.name_result(&[&a.names, &b.names], &fused.history, &fused.shape, &BTreeMap::new(), None);
            let unified = k::unify_same_domain(&fused.shape)?;
            let un = names_for(&fused.shape, names);
            let names = ev.name_result(&[&un], &unified.history, &unified.shape, &BTreeMap::new(), None);
            Ok(NamedShape::new(unified.shape, names))
        }
    }
}

/// Profile edge `e`'s ends the way it was drawn: a sketch curve's piece along the curve's own parameter (an arc drawn
/// clockwise against it), any other edge along its curve.
fn drawn_way(ev: &EvalCtx, e: &Shape, src: Option<&crate::reference::Source>) -> Option<(DVec3, DVec3)> {
    let i = e.edge_info().ok()?;
    let (a, b) = (e.point_at(i.first_param).ok()?, e.point_at(i.last_param).ok()?);
    if a.distance(b) < 1e-9 {
        return None;
    }
    let Some(crate::reference::Source::Sketch { sketch, entity, .. }) = src else { return Some((a, b)) };
    let Some(s) = ev.ctx.sketch(*sketch) else { return Some((a, b)) };
    let id = noshape_sketch::EntityId(*entity);
    let Some(curve) = s.sketch.curve(id) else { return Some((a, b)) };
    let (ta, tb) = (curve.closest(s.frame.to_local(a)).0, curve.closest(s.frame.to_local(b)).0);
    let clockwise = s.sketch.entity(id).is_some_and(|x| x.clockwise);
    Some(if (tb > ta) != clockwise { (a, b) } else { (b, a) })
}

/// A surface Revolve's chain of curves the way its first picked curve was drawn, the others following it (live
/// c2-surf-workshop-pipe: a curve drawn top to bottom, third in a chain whose first runs the other way, revolved into
/// edges running bottom to top).
fn chain_ways(ev: &EvalCtx, p: &Profile, picks: &[crate::reference::Source]) -> Vec<(DVec3, DVec3)> {
    let edges = p.shape.edges();
    let ends: Vec<Option<(DVec3, DVec3)>> = edges.iter().map(|e| e.endpoints().ok()).collect();
    let rank = |i: usize| p.edge_sources.get(i).and_then(|s| picks.iter().position(|x| x == s)).unwrap_or(usize::MAX);
    let Some(first) = (0..edges.len()).filter(|&i| ends[i].is_some()).min_by_key(|&i| rank(i)) else { return Vec::new() };
    let mut ways: Vec<Option<(DVec3, DVec3)>> = vec![None; edges.len()];
    ways[first] = drawn_way(ev, &edges[first], p.edge_sources.get(first));
    let mut todo = vec![first];
    while let Some(i) = todo.pop() {
        let Some((from, to)) = ways[i] else { continue };
        for j in 0..edges.len() {
            let Some((a, b)) = ends[j].filter(|_| ways[j].is_none()) else { continue };
            // Starting where it ends or ending where it starts.
            let w = if a.distance(to) < 1e-7 || b.distance(from) < 1e-7 {
                (a, b)
            } else if b.distance(to) < 1e-7 || a.distance(from) < 1e-7 {
                (b, a)
            } else {
                continue;
            };
            ways[j] = Some(w);
            todo.push(j);
        }
    }
    ways.into_iter().flatten().collect()
}

/// The revolve's edges running as live's (core revolve-copy-dirs-1210, read from Bridging edge parameters): each copy
/// of a profile edge along `ways` (its ends as drawn), a solid's arcs about the axis back from the end copy to the start
/// (a sheet's run with the revolve, as built). Studios saved before keep the kernel's.
fn live_edge_directions(ev: &EvalCtx, t: NamedShape, ways: &[(DVec3, DVec3)], origin: DVec3, axis: DVec3, solid: bool) -> FResult<NamedShape> {
    if ev.ctx.legacy_revolve_edge_directions {
        return Ok(t);
    }
    // A point's height along the axis and distance from it, the same on every copy.
    let hr = |q: DVec3| {
        let d = q - origin;
        let h = d.dot(axis);
        (h, (d - axis * h).length())
    };
    let same = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() < 1e-7 && (a.1 - b.1).abs() < 1e-7;
    let ways: Vec<_> = ways.iter().map(|(a, b)| (hr(*a), hr(*b))).filter(|(a, b)| !same(*a, *b)).collect();
    let mut flip = Vec::new();
    for e in t.shape.edges() {
        let (Ok(i), Ok((e0, e1))) = (e.edge_info(), e.endpoints()) else { continue };
        let Ok(c0) = e.point_at(i.first_param) else { continue };
        if let k::Curve::Circle { center, axis: n, .. } = i.curve
            && hr(center).1 < 1e-7
            && n.cross(axis).length() < 1e-7
        {
            let Ok(c1) = e.point_at(i.first_param + (i.last_param - i.first_param) * 1e-3) else { continue };
            if solid && e0.distance(e1) > 1e-7 && axis.dot((c0 - center).cross(c1 - c0)) > 0.0 {
                flip.push(e.clone());
            }
            continue;
        }
        let (h0, h1) = (hr(e0), hr(e1));
        let Some((from, _)) = ways.iter().find(|(a, b)| (same(*a, h0) && same(*b, h1)) || (same(*a, h1) && same(*b, h0))) else { continue };
        if !same(hr(c0), *from) {
            flip.push(e.clone());
        }
    }
    if flip.is_empty() {
        return Ok(t);
    }
    Ok(NamedShape { shape: k::reverse_edge_curves(&t.shape, &flip)?, names: t.names })
}
