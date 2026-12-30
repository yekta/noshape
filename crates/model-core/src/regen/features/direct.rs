//! Direct editing: Delete face (heal / cap / leave open), Move face (offset,
//! translate, rotate, up to entity, create surfaces), Replace face.

use super::helpers_a::*;
use crate::display::BodyKind;
use crate::naming::{Name, ShapeNames};
use crate::reference::{FeatureId, Reference, Role, TopoName};
use crate::regen::context::{Bodies, Body, LookupKind};
use crate::regen::eval::{EvalCtx, FResult, err};
use glam::{DMat4, DVec2, DVec3};
use noshape_kernel as k;
use noshape_kernel::{Shape, ShapeType};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::RangeInclusive;
use std::sync::Arc;

// ------------------------------------------------------------------ delete face

/// Fillet faces next to the selection, recognised from the geometry (live
/// L11: also on imported parts): a cylinder, torus, sphere or B-spline
/// (rolling-ball) face that is tangent to a deleted face along one of its rails
/// (not across its curve) and to another face along another. Fillets tangent to
/// fillets found this way follow (a fillet chain). Faces our Fillet feature made
/// count too.
fn adjacent_fillets(body: &Body, faces: &BTreeSet<usize>) -> Vec<usize> {
    let all = body.shape.faces();
    let Ok(ef) = body.shape.edge_faces() else { return Vec::new() };
    let edges = body.shape.edges();
    let blend_like = |f: usize| {
        let named = matches!(body.faces[f].root(), TopoName::Face { role: Role::Blend(_), .. });
        let shape = all[f].face_surface().ok();
        named || matches!(shape, Some(k::Surface::Cylinder { .. } | k::Surface::Torus { .. } | k::Surface::Sphere { .. } | k::Surface::BSpline { .. }))
    };
    // Whether faces a and b meet tangentially along edge e.
    let tangent = |e: usize, a: usize, b: usize| -> bool {
        let Some(m) = edges.get(e).and_then(|x| x.edge_info().ok().and_then(|i| x.point_at((i.first_param + i.last_param) * 0.5).ok())) else { return false };
        match (face_normal_near(&all[a], m), face_normal_near(&all[b], m)) {
            (Some((_, na)), Some((_, nb))) => na.normalize().dot(nb.normalize()) > 1.0 - 1e-6,
            _ => false,
        }
    };
    // Whether edge e runs along face f's flatter way (a fillet's rail), not across its curve: a pipe's pieces meet across
    // their sections (c2-surf-workshop-britatap's Delete face 2: live deletes the one face, not the bends next to it).
    // A face curved alike both ways (a sphere, a plane) has no such way: any edge.
    let rail = |e: usize, f: usize| -> bool {
        let Some((m, d)) = edges.get(e).and_then(|x| {
            let i = x.edge_info().ok()?;
            let t = (i.first_param + i.last_param) * 0.5;
            Some((x.point_at(t).ok()?, x.tangent_at(t).ok()?.normalize_or_zero()))
        }) else {
            return true;
        };
        let Some([su, sv, suu, suv, svv, n]) = all[f].project_point(m).ok().and_then(|pr| all[f].d2_at_uvs(&[DVec2::new(pr.u, pr.v)]).ok()).map(|v| v[0]) else {
            return true;
        };
        let n = n.normalize_or_zero();
        let (e1, f1, g1) = (su.dot(su), su.dot(sv), sv.dot(sv));
        let (l, mm, nn) = (suu.dot(n), suv.dot(n), svv.dot(n));
        let det = e1 * g1 - f1 * f1;
        if det <= 0.0 {
            return true;
        }
        // Principal curvatures: k^2 det - k (E N + G L - 2 F M) + (L N - M^2) = 0.
        let (h, k) = ((e1 * nn + g1 * l - 2.0 * f1 * mm) / (2.0 * det), (l * nn - mm * mm) / det);
        let disc = (h * h - k).max(0.0).sqrt();
        let (k1, k2) = (h + disc, h - disc);
        let kmax = if k1.abs() >= k2.abs() { k1 } else { k2 };
        if (k1 - k2).abs() <= 1e-3 * k1.abs().max(k2.abs()) {
            return true;
        }
        // The most curved way: (L - k E) du + (M - k F) dv = 0 (else the other row).
        let (a, b) = if (l - kmax * e1).abs() + (mm - kmax * f1).abs() >= (mm - kmax * f1).abs() + (nn - kmax * g1).abs() { (-(mm - kmax * f1), l - kmax * e1) } else { (nn - kmax * g1, -(mm - kmax * f1)) };
        let across = (su * a + sv * b).normalize_or_zero();
        d.dot(across).abs() < 0.5
    };
    // (neighbour, edge) pairs of a face.
    let neighbours = |f: usize| -> Vec<(usize, usize)> {
        ef.iter()
            .enumerate()
            .filter_map(|(e, fs)| match fs[..] {
                [a, b] if a as usize == f && b as usize != f => Some((b as usize, e)),
                [a, b] if b as usize == f && a as usize != f => Some((a as usize, e)),
                _ => None,
            })
            .collect()
    };
    let mut seeds: BTreeSet<usize> = faces.clone();
    let mut out: Vec<usize> = Vec::new();
    loop {
        let mut found = Vec::new();
        for &s in &seeds {
            for (f, e) in neighbours(s) {
                if seeds.contains(&f) || out.contains(&f) || found.contains(&f) || !blend_like(f) || !tangent(e, s, f) {
                    continue;
                }
                // (From a picked face along a rail; from a fillet either way: a chain's next fillet meets it across.)
                if faces.contains(&s) && !rail(e, f) {
                    continue;
                }
                // Tangent to something else too, along a rail (a fillet joins two faces).
                if neighbours(f).into_iter().any(|(g, e2)| g != s && e2 != e && tangent(e2, f, g) && rail(e2, f)) {
                    found.push(f);
                }
            }
        }
        if found.is_empty() {
            break;
        }
        out.extend(found.iter().copied());
        seeds.extend(found);
    }
    out
}

/// Onshape's DIRECT_EDIT_DELETE_FAILED (live, behaviours "Delete face").
const DELETE_FAILED: &str = "Could not delete selected faces.";

/// The kernel's reason isn't shown (opDeleteFace).
fn failed<E>(_: E) -> crate::regen::eval::FeatureError {
    fe(DELETE_FAILED)
}

pub fn delete_face(ev: &mut EvalCtx) -> FResult<()> {
    let groups = by_body(ev.resolve_faces(ev.query("deleteFaces")));
    if groups.is_empty() {
        return crate::regen::eval::err_at(&["deleteFaces"], "Select faces to delete.");
    }
    let heal = ev.enum_("healType").to_string();
    for (bi, faces) in groups.into_iter().rev() {
        let body = ev.ctx.bodies[bi].clone();
        let mut set: BTreeSet<usize> = faces.into_iter().collect();
        let fillets = adjacent_fillets(&body, &set);
        if ev.bool("includeFillet") {
            set.extend(fillets);
        } else if heal == "HEAL" && !fillets.is_empty() {
            // Live L11: a fillet left around the deleted faces can't be
            // healed (Parasolid); OCCT would stretch it to close the gap.
            return err(DELETE_FAILED);
        }
        let all = body.shape.faces();
        // Live: deleting every face removes the part, with no message.
        if set.len() >= all.len() {
            let id = body.id.clone();
            ev.ctx.bodies.retain(|b| b.id != id);
            continue;
        }
        match heal.as_str() {
            "HEAL" => {
                let del: Vec<Shape> = set.iter().map(|f| all[*f].clone()).collect();
                let res = k::delete_faces(&body.shape, &del).map_err(failed)?;
                // Live 1668 (d): the top and bottom of a block can't be
                // healed; OCCT hands the block back unchanged. A face left in place (OCCT out of its work bound:
                // c2-impeller-loft's Delete face 2) fails too, never a part with it as if deleted.
                let left = set.iter().any(|&f| !res.history.modified(0, ShapeType::Face, f as u32).is_empty());
                if left || res.shape.faces().len() >= all.len() || !res.shape.is_valid() {
                    return err(DELETE_FAILED);
                }
                let names = ev.name_result(&[&body.shape_names()], &res.history, &res.shape, &BTreeMap::new(), None);
                ev.replace_body(bi, res.shape, names);
            }
            "CAP" | "VOID" => {
                if heal == "CAP" {
                    set = cap_groups(&body.shape, &set)?;
                    if set.is_empty() {
                        continue;
                    }
                }
                let keep: Vec<usize> = (0..all.len()).filter(|f| !set.contains(f)).collect();
                let mut inputs: Vec<Shape> = keep.iter().map(|f| all[*f].clone()).collect();
                let mut arg_names: Vec<ShapeNames> = keep.iter().map(|f| ShapeNames { faces: vec![body.faces[*f].clone()], ..Default::default() }).collect();
                let cap = heal == "CAP";
                if cap {
                    let ef = body.shape.edge_faces()?;
                    let sel: BTreeSet<u32> = set.iter().map(|f| *f as u32).collect();
                    let boundary: Vec<Shape> = ef
                        .iter()
                        .enumerate()
                        .filter(|(_, fs)| fs.iter().any(|f| sel.contains(f)) && fs.iter().any(|f| !sel.contains(f)))
                        .filter_map(|(ei, _)| body.shape.sub_shape(ShapeType::Edge, ei).ok())
                        .collect();
                    let wires = k::edges_to_wires(&Shape::compound(&boundary), 1e-6).map_err(failed)?;
                    for (c, face) in cap_faces(&wires)?.into_iter().enumerate() {
                        inputs.push(face);
                        arg_names.push(ShapeNames { faces: vec![Arc::new(TopoName::face(ev.feature, Role::New(c as u32)))], ..Default::default() });
                    }
                }
                let res = k::sew(&inputs, 1e-6, cap).map_err(failed)?;
                let (shape, kind) = if cap {
                    match res.shape.solids().into_iter().next() {
                        Some(s) => (s, body.kind),
                        None => return err(DELETE_FAILED),
                    }
                } else {
                    (res.shape.clone(), BodyKind::Surface)
                };
                let refs: Vec<&ShapeNames> = arg_names.iter().collect();
                let raw = ev.name_result(&refs, &res.history, &res.shape, &BTreeMap::new(), None);
                let names: Vec<Name> = shape.faces().iter().map(|f| res.shape.index_of(f, ShapeType::Face).and_then(|i| raw.get(i).cloned()).unwrap_or_else(|| Arc::new(TopoName::face(ev.feature, Role::New(999))))).collect();
                let names = dedup_names(ev, names);
                let nb = Body::new(body.id.clone(), body.name.clone(), kind, shape, names, body.color, ev.feature);
                ev.ctx.bodies[bi] = Arc::new(nb);
            }
            other => return err(format!("Unknown delete face type {other}")),
        }
    }
    Ok(())
}

/// The faces Cap deletes (live core delete-face-cap-1201): a face deleted alone comes back as it was (a block's top or
/// side, a hole's wall), and faces deleted together are capped by one plane, so their boundary loops must lie in one
/// (a boss's side and top, a blind hole's wall and floor); the top with a through hole's wall fails.
fn cap_groups(shape: &Shape, set: &BTreeSet<usize>) -> FResult<BTreeSet<usize>> {
    let ef = shape.edge_faces()?;
    let mut root: BTreeMap<usize, usize> = set.iter().map(|&f| (f, f)).collect();
    fn find(root: &mut BTreeMap<usize, usize>, f: usize) -> usize {
        let up = root[&f];
        if up == f {
            return f;
        }
        let top = find(root, up);
        root.insert(f, top);
        top
    }
    for fs in &ef {
        let picked: Vec<usize> = fs.iter().map(|&f| f as usize).filter(|f| set.contains(f)).collect();
        for w in picked.windows(2) {
            let (a, b) = (find(&mut root, w[0]), find(&mut root, w[1]));
            root.insert(a, b);
        }
    }
    let mut groups: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
    for &f in set {
        let r = find(&mut root, f);
        groups.entry(r).or_default().insert(f);
    }
    let mut out = BTreeSet::new();
    for group in groups.into_values().filter(|g| g.len() > 1) {
        let boundary: Vec<Shape> = ef
            .iter()
            .enumerate()
            .filter(|(_, fs)| fs.iter().any(|f| group.contains(&(*f as usize))) && fs.iter().any(|f| !group.contains(&(*f as usize))))
            .filter_map(|(ei, _)| shape.sub_shape(ShapeType::Edge, ei).ok())
            .collect();
        let wires = k::edges_to_wires(&Shape::compound(&boundary), 1e-6).map_err(failed)?;
        let mut planes = Vec::new();
        for w in &wires {
            let face = k::make_face_from_wire(w, false).map_err(failed)?;
            let Some(pl) = face.face_plane()? else { return err(DELETE_FAILED) };
            planes.push(pl);
        }
        let one = planes.first().is_some_and(|p| planes.iter().all(|q| q.unit_normal().dot(p.unit_normal()).abs() > 1.0 - 1e-9 && p.signed_distance(q.origin).abs() < 1e-7));
        if !one {
            return err(DELETE_FAILED);
        }
        out.extend(group);
    }
    Ok(out)
}

/// Faces closing boundary loops: coplanar nested loops become one face with
/// holes; non-planar loops get a filling face.
fn cap_faces(wires: &[Shape]) -> FResult<Vec<Shape>> {
    let mut planar: Vec<(k::Plane, f64, Shape)> = Vec::new();
    let mut out = Vec::new();
    for w in wires {
        let f = k::make_face_from_wire(w, false).map_err(|_| fe(DELETE_FAILED))?;
        match f.face_plane()? {
            Some(pl) => planar.push((pl, f.area().unwrap_or(0.0), w.clone())),
            None => out.push(f),
        }
    }
    planar.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut used = vec![false; planar.len()];
    for i in 0..planar.len() {
        if used[i] {
            continue;
        }
        used[i] = true;
        let (pl, _, outer) = &planar[i];
        let n = pl.unit_normal();
        let mut holes = Vec::new();
        for j in (i + 1)..planar.len() {
            let (pj, _, wj) = &planar[j];
            if !used[j] && pj.unit_normal().dot(n).abs() > 1.0 - 1e-9 && pl.signed_distance(pj.origin).abs() < 1e-7 {
                used[j] = true;
                holes.push(wj.clone());
            }
        }
        out.push(k::make_face(pl, outer, &holes).map_err(|_| fe(DELETE_FAILED))?);
    }
    Ok(out)
}

// ------------------------------------------------------------------ move face

/// Point of a limit entity and, for planar entities, its normal.
/// Onshape marks `limitEntity` for both limit fields (moveFace.fs).
fn limit_point(ev: &EvalCtx, id: &str) -> FResult<(DVec3, Option<DVec3>)> {
    let unresolved = || crate::regen::eval::err_at(&["limitEntity"], "Cannot resolve entities.");
    let Some(r) = ev.query(id).first() else { return unresolved() };
    if let Some(f) = ev.resolve_plane(r)
        && matches!(r, Reference::Plane(_) | Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. } | Reference::Face(_))
    {
        return Ok((f.origin, Some(f.normal)));
    }
    if let Some(p) = ev.resolve_vertex_point(r) {
        return Ok((p, None));
    }
    if let Some(&(bi, ei)) = ev.resolve_edges(std::slice::from_ref(r)).first() {
        let (a, b) = ev.edge_shape(bi, ei)?.endpoints()?;
        return Ok(((a + b) * 0.5, None));
    }
    if let Some(&(bi, fi)) = ev.resolve_faces(std::slice::from_ref(r)).first() {
        return Ok((ev.face_shape(bi, fi)?.centroid()?, None));
    }
    unresolved()
}

/// Move faces by a rigid transform: remove them (healing the gap with the
/// neighbours), then re-apply the region they bounded at the new place.
pub fn move_rigid(ev: &mut EvalCtx, bi: usize, faces: &[usize], m: &DMat4) -> FResult<()> {
    let body = ev.ctx.bodies[bi].clone();
    let shapes: Vec<Shape> = faces.iter().filter_map(|f| body.shape.sub_shape(ShapeType::Face, *f).ok()).collect();
    let healed = k::delete_faces(&body.shape, &shapes).map_err(kerr("Could not transform selected faces as requested."))?;
    let h_names = ev.name_result(&[&body.shape_names()], &healed.history, &healed.shape, &BTreeMap::new(), None);
    let healed_n = crate::regen::eval::names_for(&healed.shape, h_names);
    let (v0, v1) = (body.shape.volume()?, healed.shape.volume()?);
    let pocket = v1 > v0;
    // The region the faces bound (material removed by a pocket, or a boss).
    let region = if pocket { k::cut(&healed.shape, &body.shape)? } else { k::cut(&body.shape, &healed.shape)? };
    if region.shape.count(ShapeType::Solid) == 0 {
        return err("Could not transform selected faces as requested.");
    }
    let r_names = ev.name_result(&[&ShapeNames::default(), &body.shape_names()], &region.history, &region.shape, &BTreeMap::new(), None);
    let r_named = crate::regen::eval::names_for(&region.shape, r_names);
    let moved = k::transform(&region.shape, &k::Transform::Matrix(*m), true)?;
    let m_names = ev.name_result(&[&r_named], &moved.history, &moved.shape, &BTreeMap::new(), None);
    let m_named = crate::regen::eval::names_for(&moved.shape, m_names);
    let op = if pocket { k::BooleanOp::Cut } else { k::BooleanOp::Fuse };
    let res = k::boolean(op, std::slice::from_ref(&healed.shape), std::slice::from_ref(&moved.shape), &k::BooleanOptions::default())?;
    let names = ev.name_result(&[&healed_n, &m_named], &res.history, &res.shape, &BTreeMap::new(), None);
    let un = k::unify_same_domain(&res.shape)?;
    let rn = crate::regen::eval::names_for(&res.shape, names);
    let names = ev.name_result(&[&rn], &un.history, &un.shape, &BTreeMap::new(), None);
    ev.replace_body(bi, un.shape, names);
    Ok(())
}

/// How far the volume a Move face changes may be from what its planes sweep, between their areas before and after: a tenth.
const SWEEP_SLACK: f64 = 0.1;

/// How a Move face finds where its tweaks' corners go, and what the kernel is asked and told on the way.
struct Tweaks {
    /// From where each corner was (the second try, [`move_face`]); else over the edges' whole curves.
    near: bool,
    /// Whether anything but tweaks is tried (not again what the first try came to after its tweaks).
    others: bool,
    made: Cell<bool>,
    tried: Cell<bool>,
    /// The volume the moved planes sweep (None: a face that isn't plane, or a rotation).
    swept: Cell<Option<f64>>,
    /// The planes the faces are moved onto (a point, the outward normal), each with its faces' area and their move along it.
    onto: RefCell<Vec<(DVec3, DVec3, f64, f64)>>,
    healed: super::detail_a::Healed,
}

impl Tweaks {
    fn new(near: bool, others: bool) -> Self {
        Self { near, others, made: Cell::new(false), tried: Cell::new(false), swept: Cell::new(Some(0.0)), onto: RefCell::default(), healed: super::detail_a::Healed::default() }
    }
    fn tweak(&self, shape: &Shape, faces: &[Shape], m: &DMat4) -> k::Result<k::OpResult> {
        self.tried.set(true);
        let t = k::Transform::Matrix(*m);
        if self.near { k::tweak_faces(shape, faces, &t) } else { k::tweak_faces_anywhere(shape, faces, &t) }
    }
    /// Adds what `faces` sweep, moved by `dist` along `d` (`None`: along their normals).
    fn sweep(&self, faces: &[Shape], dist: f64, d: Option<DVec3>) {
        for f in faces {
            let Some((p, a)) = f.face_plane().ok().flatten().zip(f.area().ok()) else { return self.swept.set(None) };
            let n = p.unit_normal();
            let by = dist * d.map_or(1.0, |d| n.dot(d));
            self.swept.set(self.swept.get().map(|v| v + a * by));
            let q = p.origin + n * by;
            let mut onto = self.onto.borrow_mut();
            match onto.iter_mut().find(|(o, m, _, b)| on_plane(*o, *m, q, n) && (by - *b).abs() < 1e-9) {
                Some(g) => g.2 += a,
                None => onto.push((q, n, a, by)),
            }
        }
    }
    /// Whether `change` is what the planes sweep, their areas going from the ones they had to the ones they have in `is`
    /// (sloping neighbours), within [`SWEEP_SLACK`].
    fn right_change(&self, is: &[Shape], change: f64) -> bool {
        let faces: Vec<(DVec3, DVec3, f64)> = is
            .iter()
            .flat_map(|s| s.faces())
            .filter_map(|f| {
                let p = f.face_plane().ok()??;
                Some((p.origin, p.unit_normal(), f.area().ok()?))
            })
            .collect();
        let (mut least, mut most) = (0.0, 0.0);
        for &(o, n, was, by) in self.onto.borrow().iter() {
            let now: f64 = faces.iter().filter(|(p, m, _)| on_plane(o, n, *p, *m)).map(|f| f.2).sum();
            let (a, b) = ((1.0 - SWEEP_SLACK) * was.min(now) * by, (1.0 + SWEEP_SLACK) * was.max(now) * by);
            least += a.min(b);
            most += a.max(b);
        }
        (least..=most).contains(&change)
    }
}

/// Whether the plane through `p` facing `m` is the one through `o` facing `n`.
fn on_plane(o: DVec3, n: DVec3, p: DVec3, m: DVec3) -> bool {
    n.dot(m) > 1.0 - 1e-9 && (p - o).dot(n).abs() < 1e-7
}

/// What a Move face left of its bodies.
#[derive(Clone, Copy, PartialEq)]
enum Left {
    Good,
    /// Valid, but its volume changed by more or less than the faces sweep, or the wrong way (or fillets beside them moved along).
    WrongVolume,
    /// No part, or an invalid one.
    Broken,
}

/// Move faces by a rigid transform in place, their neighbours re-trimmed to them (no new topology): false where that
/// can't be done (the caller then cuts and adds the region, [`move_rigid`]).
fn tweak(ev: &mut EvalCtx, bi: usize, faces: &[usize], m: &DMat4, by: &Tweaks) -> bool {
    let body = ev.ctx.bodies[bi].clone();
    let shapes: Vec<Shape> = faces.iter().filter_map(|f| body.shape.sub_shape(ShapeType::Face, *f).ok()).collect();
    let res = match by.tweak(&body.shape, &shapes, m) {
        Ok(r) if r.shape.count(ShapeType::Solid) == 1 && r.shape.is_valid() => r,
        other => {
            log::debug!("move face: tweak declined ({}), cutting and adding the region", other.map_or_else(|e| e.to_string(), |_| "invalid".into()));
            return false;
        }
    };
    let names = ev.name_result(&[&body.shape_names()], &res.history, &res.shape, &BTreeMap::new(), None);
    ev.replace_body(bi, res.shape, names);
    by.made.set(true);
    true
}

/// Planes offset as translations along their outward normals, the planes facing one way at a time, their neighbours
/// re-trimmed in place: each step's way, points on its faces, and result. None unless every face is a
/// plane, they face a number of `ways`, and every step makes one valid solid (asm-scissor-lift Studio b58244's Move
/// face 6: two notches' floors tilted apart; OCCT's offset was invalid and the booleans' slabs fell short of the tilted
/// walls).
fn tweak_planes_in_turn(shape: &Shape, faces: &[usize], dist: f64, ways: RangeInclusive<usize>, by: &Tweaks) -> Option<TweakSteps> {
    let all = shape.faces();
    // Each face's outward normal and a point inside it (to find it again after the steps before its own).
    let mut groups: Vec<(DVec3, Vec<DVec3>)> = Vec::new();
    for &fi in faces {
        let f = all.get(fi)?;
        f.face_plane().ok()??;
        let p = inner_point(f)?;
        let n = f.normal_at_point(p).ok()?;
        match groups.iter_mut().find(|(m, _)| m.dot(n) > 1.0 - 1e-12) {
            Some(g) => g.1.push(p),
            None => groups.push((n, vec![p])),
        }
    }
    if !ways.contains(&groups.len()) {
        return None;
    }
    // Planes facing several ways only among planes (a curved neighbour's crossings left to OCCT's offset).
    if groups.len() > 1 {
        let ef = shape.edge_faces().ok()?;
        let beside = ef.iter().filter(|fs| fs.iter().any(|f| faces.contains(&(*f as usize)))).flatten();
        if beside.clone().any(|&f| !all.get(f as usize).is_some_and(|x| x.is_planar())) {
            return None;
        }
    }
    let mut cur = shape.clone();
    let mut steps = Vec::new();
    for (n, points) in groups {
        let now = cur.faces();
        let moved = planes_at(&cur, n, &points)?;
        let shapes: Vec<Shape> = moved.iter().map(|&i| now[i].clone()).collect();
        let r = by.tweak(&cur, &shapes, &DMat4::from_translation(n * dist)).ok().filter(|r| r.shape.count(ShapeType::Solid) == 1 && r.shape.is_valid())?;
        cur = r.shape.clone();
        steps.push((n, points, r));
    }
    Some(steps)
}

/// The bodies [`tweak_planes_in_turn`]'s steps make, named: a moved face the Offset of the one it was, the others
/// keeping their names.
fn name_tweaks(ev: &mut EvalCtx, bi: usize, steps: TweakSteps, failed_msg: &str) -> FResult<()> {
    for (n, points, r) in steps {
        let body = ev.ctx.bodies[bi].clone();
        let fs = planes_at(&body.shape, n, &points).ok_or_else(|| fe(failed_msg))?;
        // A moved face the Offset of the one it was, the others keeping their names, as the booleans named them
        // (v0.4.58's c2-impeller-loft Flansch (vorne) verbreitern, OCCT's offset invalid: a fillet's edges); the
        // booleans' piece of the moved face (Move face 2's faces) and OCCT's offset names (every face the Offset of
        // the one it was) still find them.
        let kept = ev.name_result(&[&body.shape_names()], &r.history, &r.shape, &BTreeMap::new(), None);
        let moved: BTreeSet<&Name> = fs.iter().map(|&fi| &body.faces[fi]).collect();
        let feature = ev.feature;
        let offset = |k: &Name| -> Name { Arc::new(TopoName::face(feature, Role::Offset(k.clone()))) };
        let names: Vec<Name> = kept.iter().map(|k| if moved.contains(k) { offset(k) } else { k.clone() }).collect();
        let old = kept.iter().zip(&names).map(|(k, n)| if moved.contains(k) { (Arc::new(TopoName::Split { parent: n.clone(), by: feature, ordinal: 0 }), n.clone()) } else { (offset(k), n.clone()) });
        ev.ctx.bodies.add_aliases(old.collect::<Vec<_>>());
        ev.replace_body(bi, r.shape, names);
    }
    Ok(())
}

/// [`tweak_planes_in_turn`]'s steps: each one's way, points on its faces, and result.
type TweakSteps = Vec<(DVec3, Vec<DVec3>, k::OpResult)>;

/// The planes `faces` offset where that swallows a neighbour whole (a chamfer beside a top moved further in than it is
/// deep): the swallowed faces deleted, the ones behind them going on to the moved face (live hm1226-mfoff-cham: 6 faces,
/// never a wall round the chamfer's place). The part without them, and [`tweak_planes_in_turn`]'s steps on it.
fn without_swallowed(shape: &Shape, faces: &[usize], dist: f64, by: &Tweaks) -> Option<(k::OpResult, TweakSteps)> {
    let (healed, moved) = swallowed_healed(shape, faces, dist)?;
    let steps = tweak_planes_in_turn(&healed.shape, &moved, dist, 1..=usize::MAX, by)?;
    Some((healed, steps))
}

/// The part without the neighbours the planes `faces` swallow ([`swallowed`]), and `faces` on it.
fn swallowed_healed(shape: &Shape, faces: &[usize], dist: f64) -> Option<(k::OpResult, Vec<usize>)> {
    let gone = swallowed(shape, faces, dist)?;
    let all = shape.faces();
    let healed = k::delete_faces(shape, &gone.iter().map(|&i| all[i].clone()).collect::<Vec<_>>()).ok()?;
    if healed.shape.count(ShapeType::Solid) != 1 || !healed.shape.is_valid() {
        return None;
    }
    let moved: Vec<usize> = faces.iter().flat_map(|&f| healed.history.modified(0, ShapeType::Face, f as u32)).map(|f| f as usize).collect();
    (moved.len() == faces.len()).then_some((healed, moved))
}

/// The part without a boss or pocket whose end `faces` is moved to its rim or past it: end and walls gone, what stood round
/// the rim closed over it (live 12-28: a 5 mm boss, its top 5, 10 and 20 mm in, and a 5 mm pocket, its floor 5, 8 and 20 mm
/// out, are the plain plate of 6 faces, no pocket and no pillar). None where a wall beside the end goes on past where the
/// end would come, or nothing closes over the place.
fn boss_or_pocket_gone(shape: &Shape, faces: &[usize], dist: f64) -> Option<k::OpResult> {
    let mut gone = swallowed(shape, faces, dist)?;
    let ef = shape.edge_faces().ok()?;
    let mut beside = ef.iter().filter(|fs| fs.iter().any(|&f| faces.contains(&(f as usize)))).flatten().map(|&f| f as usize);
    if beside.any(|f| !faces.contains(&f) && !gone.contains(&f)) {
        return None;
    }
    gone.extend(faces);
    let all = shape.faces();
    if gone.len() == all.len() {
        return None;
    }
    let left = k::delete_faces(shape, &gone.iter().map(|&i| all[i].clone()).collect::<Vec<_>>()).ok()?;
    (left.shape.count(ShapeType::Solid) == 1 && left.shape.is_valid() && left.shape.faces().len() + gone.len() <= all.len()).then_some(left)
}

/// The part without a step on its rim whose top `faces` is moved in to the step's foot or past it, with the ledge round the
/// foot (its place in the new part) and how much further it is to go. The step's walls are gone, and past the foot the ledge
/// goes on with the top (live 12-29: a 5 mm step on a plate's corner, its top 5 mm in, is the plain plate; 8 mm in, the
/// plate 3 mm thinner; 20 mm in, through the plate, the plain plate again). None where the walls don't all stand on one
/// ledge parallel to the top.
fn step_gone(shape: &Shape, faces: &[usize], dist: f64) -> Option<(k::OpResult, usize, f64)> {
    let &[top] = faces else { return None };
    if dist >= 0.0 {
        return None;
    }
    let walls = swallowed(shape, faces, dist)?;
    let all = shape.faces();
    let ef = shape.edge_faces().ok()?;
    let plane = all[top].face_plane().ok()??;
    let touch = |a: usize, b: usize| ef.iter().any(|fs| fs.contains(&(a as u32)) && fs.contains(&(b as u32)));
    // (The part's own sides run on past the ledge: through the part they are swallowed too, and stay.)
    let above = |f: &Shape, ledge: DVec3, n: DVec3| f.vertices().iter().all(|v| v.vertex_point().is_ok_and(|p| (p - ledge).dot(n) > -1e-7));
    let (ledge, deep, walls) = (0..all.len()).filter(|f| *f != top && !walls.contains(f)).find_map(|f| {
        let pl = all[f].face_plane().ok()??;
        let n = plane.unit_normal();
        let deep = (plane.origin - pl.origin).dot(n);
        let walls: Vec<usize> = walls.iter().copied().filter(|&w| above(&all[w], pl.origin, n)).collect();
        (pl.unit_normal().dot(n) > 1.0 - 1e-9 && deep > 1e-7 && !walls.is_empty() && walls.iter().all(|&w| touch(w, f))).then_some((f, deep, walls))
    })?;
    let left = k::delete_faces(shape, &walls.iter().chain([&top]).map(|&i| all[i].clone()).collect::<Vec<_>>()).ok()?;
    let &[ledge] = &left.history.modified(0, ShapeType::Face, ledge as u32)[..] else { return None };
    let whole = left.shape.count(ShapeType::Solid) == 1 && left.shape.is_valid() && left.shape.faces().len() + walls.len() < all.len();
    whole.then_some((left, ledge as usize, (-dist - deep).max(0.0)))
}

/// The planes `faces` of body `bi`, all facing one way, moved `dist` along their normal as Move face does. An error, the
/// bodies as they were, where that leaves anything but the part less or more what they sweep (a cap moved out through the
/// part's far side: OCCT's offset turned it inside out).
pub(super) fn move_caps(ev: &mut EvalCtx, bi: usize, faces: &[usize], dist: f64) -> FResult<()> {
    let failed = || fe("Could not offset selected faces as requested.");
    let before = ev.ctx.bodies.clone();
    let body = ev.ctx.bodies[bi].clone();
    let caps = faces.iter().map(|&i| body.shape.sub_shape(ShapeType::Face, i)).collect::<Result<Vec<_>, _>>()?;
    let by = Tweaks::new(false, true);
    by.sweep(&caps, dist, None);
    if let Some((healed, steps)) = without_swallowed(&body.shape, faces, dist, &by) {
        let names = ev.name_result(&[&body.shape_names()], &healed.history, &healed.shape, &BTreeMap::new(), None);
        ev.replace_body(bi, healed.shape, names);
        name_tweaks(ev, bi, steps, "Could not offset selected faces as requested.")?;
    } else {
        let res = k::offset_faces(&body.shape, &caps, dist).map_err(|_| failed())?;
        let names = ev.name_result(&[&body.shape_names()], &res.history, &res.shape, &BTreeMap::new(), Some(&|n: &Name| Role::Offset(n.clone())));
        ev.replace_body(bi, res.shape, names);
    }
    if left_by(ev, &before, &by) != Left::Good {
        ev.ctx.bodies = before;
        return Err(failed());
    }
    Ok(())
}

/// The faces beside the planes `faces` that lie whole between where a plane is and where it goes, `dist` along its normal.
/// None where there are none or a moved face isn't a plane.
fn swallowed(shape: &Shape, faces: &[usize], dist: f64) -> Option<BTreeSet<usize>> {
    let all = shape.faces();
    let ef = shape.edge_faces().ok()?;
    let mut gone = BTreeSet::new();
    for &m in faces {
        let pl = all.get(m)?.face_plane().ok()??;
        let n = pl.unit_normal() * dist.signum();
        let within = |f: &Shape| {
            let inside = |p: DVec3| (-1e-7..=dist.abs() + 1e-7).contains(&(p - pl.origin).dot(n));
            f.edges().iter().all(|e| e.edge_info().is_ok_and(|i| (0..=8).all(|k| e.point_at(i.first_param + (i.last_param - i.first_param) * k as f64 / 8.0).is_ok_and(inside))))
        };
        for fs in ef.iter().filter(|fs| fs.contains(&(m as u32))) {
            gone.extend(fs.iter().map(|&f| f as usize).filter(|&f| !faces.contains(&f) && within(&all[f])));
        }
    }
    (!gone.is_empty()).then_some(gone)
}

/// [`tweak_planes_in_turn`] as one operation, its steps' histories followed through.
fn tweak_planes(shape: &Shape, faces: &[Shape], dist: f64, by: &Tweaks) -> Option<k::OpResult> {
    let idx: Vec<usize> = faces.iter().map(|f| shape.index_of(f, ShapeType::Face)).collect::<Option<_>>()?;
    let mut steps = tweak_planes_in_turn(shape, &idx, dist, 1..=usize::MAX, by)?.into_iter().map(|(_, _, r)| r);
    let first = steps.next()?;
    Some(steps.fold(first, |acc, r| k::OpResult { history: acc.history.then(&r.history), shape: r.shape }))
}

/// The planar faces of `shape` through `points`, facing `n`.
fn planes_at(shape: &Shape, n: DVec3, points: &[DVec3]) -> Option<Vec<usize>> {
    let all = shape.faces();
    points.iter().map(|p| all.iter().position(|f| f.is_planar() && f.normal_at_point(*p).is_ok_and(|m| m.dot(n) > 1.0 - 1e-12) && f.contains_point(*p, 1e-9).unwrap_or(false))).collect()
}

/// Whether a face in `faces` of `shape` or one sharing an edge with them is a freeform surface (not a plane, cylinder,
/// cone, sphere or torus).
fn touches_freeform(shape: &Shape, faces: &[usize]) -> bool {
    let all = shape.faces();
    let Ok(ef) = shape.edge_faces() else { return false };
    let mut near: std::collections::BTreeSet<usize> = faces.iter().copied().collect();
    for fs in &ef {
        if fs.iter().any(|f| faces.contains(&(*f as usize))) {
            near.extend(fs.iter().map(|f| *f as usize));
        }
    }
    near.iter().any(|&f| all.get(f).is_some_and(freeform))
}

/// Whether a face's surface is anything but a plane, cylinder, cone, sphere or torus.
fn freeform(f: &Shape) -> bool {
    !matches!(f.face_surface(), Ok(k::Surface::Plane(_) | k::Surface::Cylinder { .. } | k::Surface::Cone { .. } | k::Surface::Sphere { .. } | k::Surface::Torus { .. }))
}

/// A moved face beside an unmoved one on its own surface (std's thread undercut: the 3 mm end of a split shaft):
/// OCCT's offset moves both, live steps between them.
fn beside_its_own_surface(shape: &Shape, faces: &[usize]) -> bool {
    let all = shape.faces();
    let Ok(ef) = shape.edge_faces() else { return false };
    let same = |a: usize, b: usize| match (all.get(a).map(|f| f.face_surface()), all.get(b).map(|f| f.face_surface())) {
        (Some(Ok(k::Surface::Cylinder { origin: o1, axis: a1, radius: r1, .. })), Some(Ok(k::Surface::Cylinder { origin: o2, axis: a2, radius: r2, .. }))) => {
            let a1 = a1.normalize();
            (r1 - r2).abs() < 1e-9 && a1.cross(a2.normalize()).length() < 1e-9 && (o2 - o1).reject_from_normalized(a1).length() < 1e-9
        }
        _ => false,
    };
    ef.iter().any(|fs| match fs.as_slice() {
        &[a, b] => faces.contains(&(a as usize)) != faces.contains(&(b as usize)) && same(a as usize, b as usize),
        _ => false,
    })
}

/// Whether each of `faces` shares an edge with a face that isn't moved on the same surface (pieces a Split cut).
fn pieces_of_neighbours(shape: &Shape, faces: &[usize]) -> bool {
    let all = shape.faces();
    let Ok(ef) = shape.edge_faces() else { return false };
    let surface = |f: usize| all.get(f).and_then(|x| x.face_surface().ok());
    faces.iter().all(|&f| {
        ef.iter().any(|fs| match fs.as_slice() {
            &[a, b] if a != b && (a as usize == f || b as usize == f) => {
                let o = if a as usize == f { b as usize } else { a as usize };
                !faces.contains(&o) && surface(f).is_some_and(|s| surface(o).is_some_and(|t| s == t))
            }
            _ => false,
        })
    })
}

/// Move face: the tweaks' corners searched over whole curves first; where that fails, takes too long, or leaves no part, an
/// invalid one or one of the wrong volume, looked for from where they were. A valid part stays where that is no better; no part
/// or an invalid one is an error.
pub fn move_face(ev: &mut EvalCtx) -> FResult<()> {
    let before = ev.ctx.bodies.clone();
    let said = (ev.warnings.clone(), ev.warning_faulty.clone(), ev.refused.clone(), ev.infos.clone());
    let pending = ev.aliases.lock().clone();
    let first = Tweaks::new(false, true);
    let done = move_face_by(ev, &first).map(|()| left_by(ev, &before, &first));
    if matches!(done, Ok(Left::Good)) || ev.cancelled() {
        return done.map(|_| ());
    }
    let failed_msg = if ev.is("moveFaceType", "OFFSET") { "Could not offset selected faces as requested." } else { "Could not transform selected faces as requested." };
    let result = |left: FResult<Left>| if left? == Left::Broken { err(failed_msg) } else { Ok(()) };
    if !first.tried.get() {
        return result(done);
    }
    let kept = std::mem::replace(&mut ev.ctx.bodies, before.clone());
    let kept_aliases = std::mem::replace(&mut *ev.aliases.lock(), pending);
    let kept_said = (std::mem::replace(&mut ev.warnings, said.0), std::mem::replace(&mut ev.warning_faulty, said.1), std::mem::replace(&mut ev.refused, said.2), std::mem::replace(&mut ev.infos, said.3));
    let others = first.made.get();
    let second = Tweaks { healed: first.healed, ..Tweaks::new(true, others) };
    if move_face_by(ev, &second).is_ok() && left_by(ev, &before, &second) == Left::Good {
        return Ok(());
    }
    ev.ctx.bodies = kept;
    *ev.aliases.lock() = kept_aliases;
    (ev.warnings, ev.warning_faulty, ev.refused, ev.infos) = kept_said;
    result(done)
}

/// The bodies a Move face changed, against those `before`.
fn left_by(ev: &EvalCtx, before: &Bodies, by: &Tweaks) -> Left {
    let solids = |a: &Bodies, b: &Bodies| -> Vec<Shape> {
        let same = |x: &Arc<Body>| b.iter().any(|y| Arc::ptr_eq(x, y));
        a.iter().filter(|x| x.kind == BodyKind::Solid && !x.shape.is_mesh() && !same(x)).map(|x| x.shape.clone()).collect()
    };
    let (was, is) = (solids(before, &ev.ctx.bodies), solids(&ev.ctx.bodies, before));
    if was.is_empty() {
        return Left::Good;
    }
    if is.is_empty() || (!is.iter().all(Shape::is_valid) && was.iter().all(Shape::is_valid)) {
        return Left::Broken;
    }
    if by.swept.get().is_none_or(|v| v == 0.0) {
        return Left::Good;
    }
    let one = |v: &[Shape]| if let [s] = v { s.clone() } else { Shape::compound(v) };
    let (a, b) = (one(&was), one(&is));
    let right = |v: k::Result<f64>| v.is_ok_and(|v| by.right_change(&is, v));
    // (By the plain estimate first: exact volumes of B-spline faces are slow.)
    if right(k::volume_change_estimate(&a, &b)) || right(k::volume_change(&a, &b)) { Left::Good } else { Left::WrongVolume }
}

fn move_face_by(ev: &mut EvalCtx, by: &Tweaks) -> FResult<()> {
    let ty = ev.enum_("moveFaceType").to_string();
    // moveFace.fs: the faces are checked before the direction or axis.
    let create = ev.is("outputType", "CREATE");
    let groups = by_body(ev.resolve_faces(ev.query("moveFaces")));
    if !create && groups.is_empty() {
        return crate::regen::eval::err_at(&["moveFaces"], "Select faces to move.");
    }
    let sign = if ev.bool("oppositeDirection") { -1.0 } else { 1.0 };
    let up_to = ev.is("limitType", "UP_TO_ENTITY") && ty != "ROTATE";
    let extra = if up_to && ev.bool("hasOffset") { ev.length("offset")? * if ev.bool("oppositeOffsetDirection") { -1.0 } else { 1.0 } } else { 0.0 };
    let translate_dir = if ty == "TRANSLATE" {
        let no_direction = || crate::regen::eval::err_at(&["direction"], "Cannot determine translation direction.");
        let Some(r) = ev.query("direction").first() else { return no_direction() };
        let Some(d) = ev.resolve_direction(r) else { return no_direction() };
        Some(d.normalize())
    } else {
        None
    };
    let rotation = if ty == "ROTATE" {
        // Live L5: "Cannot determine rotation axis." on Axis.
        let no_axis = || crate::regen::eval::err_at(&["axis"], "Cannot determine rotation axis.");
        let Some(r) = ev.query("axis").first() else { return no_axis() };
        let Some((o, a)) = ev.resolve_axis(r) else { return no_axis() };
        Some((o, a.normalize(), ev.angle("angle")? * sign))
    } else {
        None
    };
    if create {
        return move_face_create(ev, &ty, translate_dir, rotation, sign);
    }
    // Onshape's texts: the kernel's reason isn't shown.
    let failed_msg = if ty == "OFFSET" { "Could not offset selected faces as requested." } else { "Could not transform selected faces as requested." };
    let moved: Vec<usize> = groups.keys().copied().collect();
    for (bi, faces) in groups.into_iter().rev() {
        let body = ev.ctx.bodies[bi].clone();
        let shapes: Vec<Shape> = faces.iter().filter_map(|f| body.shape.sub_shape(ShapeType::Face, *f).ok()).collect();
        if let Some((o, a, ang)) = rotation {
            if ang.abs() < 1e-12 {
                continue;
            }
            by.swept.set(None);
            let m = DMat4::from_translation(o) * DMat4::from_axis_angle(a, ang) * DMat4::from_translation(-o);
            if by.near && !by.others {
                if !tweak(ev, bi, &faces, &m, by) {
                    return err(failed_msg);
                }
            } else if shapes.iter().all(|f| f.is_planar()) {
                // Tilt planar faces: replace each with its rotated plane.
                let extent = ev.model_extent();
                let mut tilted = Vec::new();
                for (f, &fi) in shapes.iter().zip(&faces) {
                    let Some(pl) = f.face_plane()? else { continue };
                    let rp = k::Plane::new(m.transform_point3(pl.origin), m.transform_vector3(pl.unit_normal()), m.transform_vector3(pl.unit_x()));
                    let template = k::make_plane_face(&rp, -extent, extent, -extent, extent)?;
                    let name = body.faces[fi].clone();
                    replace_with(ev, bi, &name, &template, 1.0).map_err(|_| fe(failed_msg))?;
                    tilted.push(rp);
                }
                // Turned past a neighbour (a side 100° about its top edge), the face would have the part on its other side:
                // an error, as live (mf132-rotate-100).
                let faces_against = |shape: &k::Shape, t: &k::Plane| {
                    let n = t.unit_normal();
                    let planes = shape.faces().into_iter().filter_map(|f| f.face_plane().ok()?);
                    planes.filter(|p| p.unit_normal().dot(n) < -1.0 + 1e-9 && (p.origin - t.origin).dot(n).abs() < 1e-7).count()
                };
                if tilted.iter().any(|t| faces_against(&ev.ctx.bodies[bi].shape, t) > faces_against(&body.shape, t)) {
                    return err(failed_msg);
                }
                keep_edge_senses(ev, bi, &body)?;
            } else if !tweak(ev, bi, &faces, &m, by) {
                move_rigid(ev, bi, &faces, &m).map_err(|_| fe(failed_msg))?;
            }
            continue;
        }
        // Live dl-bracket-1125: a mesh part is one face, which Offset offsets whole (its convex edges rounded) and
        // Translate moves whole (mesh-offset-1125).
        if body.shape.is_mesh() && !up_to {
            let dist = ev.length(if translate_dir.is_some() { "translationDistance" } else { "offsetDistance" })? * sign;
            if dist.abs() < 1e-12 {
                continue;
            }
            let shape = match translate_dir {
                Some(d) => body.shape.translated(d * dist),
                None => body.shape.offset_mesh(dist),
            }
            .map_err(|_| fe(failed_msg))?;
            let feature = ev.feature;
            let names = shape.faces().iter().map(|_| Arc::new(TopoName::face(feature, Role::Offset(body.faces[faces[0]].clone())))).collect();
            ev.replace_body(bi, shape, names);
            continue;
        }
        // Distance (blind or up to an entity).
        let c0 = shapes.first().ok_or_else(|| fe("Select faces to move."))?.centroid()?;
        let dist = if up_to {
            let id = if ty == "TRANSLATE" { "limitEntity" } else { "limitQuery" };
            let (p, pn) = limit_point(ev, id)?;
            let face_n = shapes[0].face_plane()?.map(|pl| pl.unit_normal());
            let parallel = |n: DVec3, m: DVec3| (n.dot(m).abs() - 1.0).abs() < 1e-9;
            let d = match (translate_dir, pn) {
                // Translate up to a plane: the first face must be planar and
                // parallel to it (getTranslationTransformToEntity).
                (Some(along), Some(n)) => {
                    let Some(fnorm) = face_n else { return crate::regen::eval::err_at(&["moveFaces"], "When moving up to a plane, first selected face must be planar.") };
                    if !parallel(fnorm, n) {
                        return err("Limit face must be parallel to face being moved.");
                    }
                    if along.dot(n).abs() < 1e-9 {
                        return crate::regen::eval::err_at(&["moveFaces"], "First face cannot be moved to limit entity.");
                    }
                    (p - c0).dot(n) / along.dot(n)
                }
                (Some(along), None) => (p - c0).dot(along),
                // Offset up to an entity: along the face normal; a plane that
                // isn't parallel meets the extended face, so the distance is 0.
                (None, Some(n)) => {
                    let along = face_n.map_or_else(|| shapes[0].normal_at_point(c0), Ok)?;
                    if parallel(along, n) { (p - c0).dot(along) } else { 0.0 }
                }
                (None, None) => (p - c0).dot(shapes[0].normal_at_point(c0)?),
            };
            d + extra
        } else if ty == "TRANSLATE" {
            ev.length("translationDistance")? * sign
        } else {
            ev.length("offsetDistance")? * sign
        };
        // A 0 distance succeeds and changes nothing (V484_MOVE_FACE_0_DISTANCE).
        if dist.abs() < 1e-12 {
            continue;
        }
        by.sweep(&shapes, dist, translate_dir);
        if translate_dir.is_none() && let Some(left) = boss_or_pocket_gone(&body.shape, &faces, dist) {
            let names = ev.name_result(&[&body.shape_names()], &left.history, &left.shape, &BTreeMap::new(), None);
            ev.replace_body(bi, left.shape, names);
            continue;
        }
        if translate_dir.is_none() && let Some((left, ledge, further)) = step_gone(&body.shape, &faces, dist) {
            let names = ev.name_result(&[&body.shape_names()], &left.history, &left.shape, &BTreeMap::new(), None);
            ev.replace_body(bi, left.shape, names);
            if further > 1e-7 {
                // (Through the part, which `move_caps` refuses, live leaves the ledge where it was.)
                let _ = move_caps(ev, bi, &[ledge], -further);
            }
            continue;
        }
        // moveFace.fs "Reapply fillet" (default on): the fillets beside the
        // moved faces are removed and rolled again at their radii.
        // (A translation moves only planes along their normals there: curved faces would stay put, c2-config-parts-
        // screws' Move face 3.)
        let along_normals = translate_dir.is_none_or(|d| shapes.iter().all(|s| s.face_plane().ok().flatten().is_some_and(|pl| (pl.unit_normal().dot(d).abs() - 1.0).abs() < 1e-6)));
        if along_normals && ev.params.get("reFillet").is_none_or(|_| ev.bool("reFillet")) {
            let blends = super::detail_a::blends_to_reapply(&body.shape, &body.faces, &faces, false)?;
            // Fillets that only end on the moved planes stay in place, longer or shorter (a rail's end: the 12 rounds that
            // touch each other along it weren't rolled again, a tenth of the end's area too much).
            let in_place = !blends.is_empty() && translate_dir.is_none() && !super::detail_a::smooth_beside(&body.shape, &faces, &blends)?;
            by.tried.set(by.tried.get() || in_place);
            if by.near
                && in_place
                && let Some(steps) = tweak_planes_in_turn(&body.shape, &faces, dist, 1..=usize::MAX, by)
            {
                by.made.set(true);
                name_tweaks(ev, bi, steps, failed_msg)?;
                continue;
            }
            if !blends.is_empty() {
                let td = translate_dir;
                super::detail_a::reblend_healed(ev, bi, &faces, (&blends, &by.healed), failed_msg, |shape, fs| match td {
                    _ if by.near => {
                        let moved = if td.is_none() { tweak_planes(shape, fs, dist, by) } else { None };
                        moved.ok_or_else(|| k::KernelError::OperationFailed(failed_msg.into()))
                    }
                    // OCCT's offset, else (invalid: b58244's Move face 6, two notches' floors tilted apart, their rounds
                    // removed) the planes moved one way at a time.
                    None => match k::offset_faces(shape, fs, dist) {
                        Ok(r) if r.shape.is_valid() && r.shape.count(ShapeType::Solid) == 1 => Ok(r),
                        other => tweak_planes(shape, fs, dist, by).map_or(other, Ok),
                    },
                    Some(d) => {
                        let each: Vec<f64> = fs.iter().map(|s| s.face_plane().ok().flatten().map_or(0.0, |pl| dist * pl.unit_normal().dot(d))).collect();
                        k::offset_faces_each(shape, fs, &each)
                    }
                })?;
                continue;
            }
        }
        // Planes facing one way: their offset is a translation along that way, the neighbours re-trimmed in place
        // (c2-impeller-loft's Flansch (vorne) verbreitern: OCCT's offset 0.8 s and invalid, then the booleans).
        // (Several ways only where OCCT's offset fails: its names are the ones c2-sm-hem-plus's derived Move face 1
        // gave the vertices Transform 1 picks.)
        let ways = if by.near { 1..=usize::MAX } else { 1..=1 };
        let tweaked = if translate_dir.is_none() { tweak_planes_in_turn(&body.shape, &faces, dist, ways, by) } else { None };
        if let Some(steps) = tweaked {
            by.made.set(true);
            name_tweaks(ev, bi, steps, failed_msg)?;
            continue;
        }
        if translate_dir.is_none() && let Some((healed, steps)) = without_swallowed(&body.shape, &faces, dist, by) {
            by.made.set(true);
            let names = ev.name_result(&[&body.shape_names()], &healed.history, &healed.shape, &BTreeMap::new(), None);
            ev.replace_body(bi, healed.shape, names);
            name_tweaks(ev, bi, steps, failed_msg)?;
            continue;
        }
        if !by.others {
            return err(failed_msg);
        }
        // Else, faces on or beside the moved ones that aren't planes, cylinders, cones, spheres or tori (a flange's walls
        // extruded from a loft's): OCCT's offset worked on them for ~0.6 s and left an invalid solid the booleans
        // then made (c2-impeller-loft's Flansch verbreitern): the booleans first, OCCT's offset if they fail.
        let booleans_first = translate_dir.is_none() && (touches_freeform(&body.shape, &faces) || beside_its_own_surface(&body.shape, &faces));
        if booleans_first && offset_by_booleans(ev, bi, &faces, dist, None).is_ok() {
            continue;
        }
        // A cylinder offset to its axis goes whole: OCCT's offset turns it inside out (live mf-cyl-neg: no r 2 boss).
        if translate_dir.is_none() && shapes.iter().any(|f| offset_past_axis(f, dist).unwrap_or(false)) {
            offset_by_booleans(ev, bi, &faces, dist, None).map_err(|_| fe(failed_msg))?;
            continue;
        }
        let res = match translate_dir {
            None => match k::offset_faces(&body.shape, &shapes, dist) {
                Ok(r) if r.shape.is_valid() && r.shape.count(ShapeType::Solid) > 0 => r,
                // OCCT can't rebuild the topology (the face passes through a hole,
                // a hole closes or splits the part): booleans.
                other => {
                    if let Err(e) = &other {
                        log::debug!("move face: offset failed ({e}), trying booleans");
                    }
                    if let Some(steps) = tweak_planes_in_turn(&body.shape, &faces, dist, 2..=usize::MAX, by) {
                        name_tweaks(ev, bi, steps, failed_msg)?;
                        continue;
                    }
                    // (Not the booleans again where they failed above: ~0.3 s each on c2-impeller-loft's Move face 1.)
                    if booleans_first {
                        return err(failed_msg);
                    }
                    // A slab as wide as the face leaves what lay under a chamfer beside it (a block's top moved through its
                    // bottom: a 1 mm strip): the slab of the face without the chamfer.
                    let healed = swallowed_healed(&body.shape, &faces, dist).map(|(h, moved)| {
                        let names = ev.name_result(&[&body.shape_names()], &h.history, &h.shape, &BTreeMap::new(), None);
                        ev.replace_body(bi, h.shape, names);
                        moved
                    });
                    offset_by_booleans(ev, bi, healed.as_ref().unwrap_or(&faces), dist, None).map_err(|e| {
                        log::debug!("move face: booleans failed ({})", e.message);
                        fe(failed_msg)
                    })?;
                    continue;
                }
            },
            Some(d) => {
                // Planar faces moved along their normal: offset (neighbours follow).
                let mut each = Vec::new();
                let mut rigid = false;
                for s in &shapes {
                    match s.face_plane()? {
                        Some(pl) if (pl.unit_normal().dot(d).abs() - 1.0).abs() < 1e-6 => each.push(dist * pl.unit_normal().dot(d)),
                        _ => rigid = true,
                    }
                }
                if rigid {
                    // Split pieces of an unmoved face's surface: removing them heals nothing away (OCCT's try took 6 s
                    // on c2-config-parts-screws' Move face 3).
                    if pieces_of_neighbours(&body.shape, &faces) || move_rigid(ev, bi, &faces, &DMat4::from_translation(d * dist)).is_err() {
                        translate_by_booleans(ev, bi, &faces, d * dist).map_err(|_| fe(failed_msg))?;
                    }
                    continue;
                }
                translate_planes(ev, bi, &faces, &shapes, &each, failed_msg)?;
                continue;
            }
        };
        let offset_role = |n: &Name| Role::Offset(n.clone());
        let names = ev.name_result(&[&body.shape_names()], &res.history, &res.shape, &BTreeMap::new(), Some(&offset_role));
        ev.replace_body(bi, res.shape, names);
    }
    // A part moved to nothing (live mf-side-through: a side offset the part's length in) fails. (Its volume by the
    // plain estimate first: the exact one took 135 ms of a threaded screw's Move face.)
    let nothing = |s: &Shape| k::volume_estimate(s).is_ok_and(|v| v <= 1e-12) && s.volume().is_ok_and(|v| v <= 1e-15);
    if moved.iter().any(|&bi| ev.ctx.bodies.get(bi).is_some_and(|b| b.kind == BodyKind::Solid && nothing(&b.shape))) {
        return err(failed_msg);
    }
    if ty == "OFFSET" {
        for &bi in &moved {
            cylinder_circles(ev, bi)?;
        }
    }
    alias_offset_faces(ev, &moved);
    Ok(())
}

/// A body's B-spline edges that are circles round one of its cylinders rebuilt as circles (OCCT's offset leaves them
/// B-splines: c2-cov-external-thread's undercut, live's 4 circles).
fn cylinder_circles(ev: &mut EvalCtx, bi: usize) -> FResult<()> {
    let Some(body) = ev.ctx.bodies.get(bi).cloned() else { return Ok(()) };
    let (faces, ef) = (body.shape.faces(), body.shape.edge_faces()?);
    let tol = (body.shape.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0) * 2e-6).clamp(1e-9, 1e-4);
    let mut mids = Vec::new();
    let mut conics = Vec::new();
    for (e, fs) in body.shape.edges().iter().zip(&ef) {
        let Ok(i) = e.edge_info() else { continue };
        if !matches!(i.curve, k::Curve::BSpline { .. }) {
            continue;
        }
        let at = |t: f64| e.point_at(i.first_param + (i.last_param - i.first_param) * t).ok();
        let ts = if i.closed { [0.0, 1.0 / 3.0, 2.0 / 3.0] } else { [0.0, 0.5, 1.0] };
        let (Some(a), Some(b), Some(c), Some(mid)) = (at(ts[0]), at(ts[1]), at(ts[2]), at(0.5)) else { continue };
        let Some((centre, normal)) = super::solid_a::circumcentre(a, b, c) else { continue };
        let r = (a - centre).length();
        let round = fs.iter().any(|&f| match faces.get(f as usize).and_then(|f| f.face_surface().ok()) {
            Some(k::Surface::Cylinder { origin, axis, radius, .. }) => {
                let axis = axis.normalize();
                let off = centre - origin;
                (radius - r).abs() < tol && normal.cross(axis).length() < 1e-6 && (off - axis * off.dot(axis)).length() < tol
            }
            _ => false,
        });
        if round {
            mids.push(mid);
            conics.push(k::Conic { centre, normal, major_dir: (a - centre).normalize(), major: r, minor: r });
        }
    }
    if conics.is_empty() {
        return Ok(());
    }
    let res = k::canonical_edges(&body.shape, &mids, &conics, tol)?;
    let names = ev.name_result(&[&body.shape_names()], &res.history, &res.shape, &BTreeMap::new(), None);
    ev.replace_body(bi, res.shape, names);
    Ok(())
}

/// A face this Move face changed (moved, or a neighbour OCCT's offset re-trimmed and named the Offset of the one it
/// was) still found by the name it had: a reference saved where the Move face failed (c2-impeller-loft saved by
/// v0.4.72: Sketch Bohrung Flansch on Extrude 6's end, Move face 1 then Error).
fn alias_offset_faces(ev: &mut EvalCtx, bodies: &[usize]) {
    let feature = ev.feature;
    let mut was: Vec<Name> = Vec::new();
    for &bi in bodies {
        let Some(b) = ev.ctx.bodies.get(bi) else { continue };
        for f in &b.faces {
            let mut cur: &TopoName = f;
            while let TopoName::Split { parent, .. } = cur {
                cur = parent;
            }
            if let TopoName::Face { feature: by, role: Role::Offset(k) } = cur
                && *by == feature
                && !was.contains(k)
            {
                was.push(k.clone());
            }
        }
    }
    let lost: Vec<(Name, Name)> = was
        .into_iter()
        .filter(|k| ev.ctx.bodies.find_untracked(LookupKind::Face, k).is_empty())
        .map(|k| {
            let now = Arc::new(TopoName::face(feature, Role::Offset(k.clone())));
            (k, now)
        })
        .collect();
    ev.ctx.bodies.add_aliases(lost);
}

/// Whether a round cylinder face offset by `d` along its outward normal reaches its axis: a hole closing, a boss going
/// (live mf-cyl-r0 / mf-cyl-neg: the r 4 boss offset 4 or 6 mm in is removed).
fn offset_past_axis(f: &Shape, d: f64) -> FResult<bool> {
    let k::Surface::Cylinder { origin, axis, radius, .. } = f.face_surface()? else { return Ok(false) };
    // A point on the face (a full cylinder's centroid is on its axis).
    let c = f.project_point(f.centroid()? + axis.any_orthonormal_vector() * radius)?.point;
    let toward_axis = f.normal_at_point(c)?.dot((origin + axis * (c - origin).dot(axis)) - c) > 0.0;
    let inward = if toward_axis { d } else { -d };
    Ok(inward >= radius * (1.0 - 1e-9) && f.edges().iter().any(|e| e.is_closed().unwrap_or(false)))
}

/// The region a face sweeps when offset by `d` along its outward normal (d < 0:
/// into the part). A cylinder face offset past its axis (a hole closing)
/// sweeps the whole cylinder.
fn face_slab(f: &Shape, d: f64) -> FResult<Shape> {
    if let k::Surface::Cylinder { origin, axis, radius, .. } = f.face_surface()?
        && offset_past_axis(f, d)?
    {
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for v in f.vertices() {
            let t = (v.vertex_point()? - origin).dot(axis);
            lo = lo.min(t);
            hi = hi.max(t);
        }
        return Ok(k::make_cylinder(&k::Plane::from_normal(origin + axis * lo, axis), radius, hi - lo, std::f64::consts::TAU)?);
    }
    // A free-form face turned over by its own offset has no slab: thickened all the same, its Boolean ran for over a minute
    // (rust-zero-solid-f197, a 0.7 mm² face moved 3 mm).
    if freeform(f) && k::offset_folds(f, d)? > 0.05 {
        return err("Could not offset selected faces as requested.");
    }
    // Thicken, then make sure the slab is on the requested side: probed off a point on the face (a flange's face has
    // its centroid in its bore: asm-scissor-lift 404ddb's Move face 1).
    let p = match inner_point(f) {
        Some(p) => p,
        None => f.project_point(f.centroid()?)?.point,
    };
    let n = f.normal_at_point(p)?;
    let probe = p + n * (d * 0.5);
    // A plane's slab is its prism: walls on the surfaces of the walls it extends (exact cylinders for its holes), so
    // they merge with them (404ddb's Move face 1: live's 14 faces, not 22).
    if f.is_planar()
        && let Ok(r) = k::extrude(f, n * d)
        && r.shape.is_valid()
        && r.shape.classify_point(probe, d.abs() * 1e-6)? == k::PointClass::Inside
    {
        return Ok(r.shape);
    }
    for (t1, t2) in [(d.max(0.0), (-d).max(0.0)), ((-d).max(0.0), d.max(0.0))] {
        let Ok(r) = k::thicken(f, t1, t2) else { continue };
        if !r.shape.is_valid() {
            continue;
        }
        if r.shape.classify_point(probe, d.abs() * 1e-6)? == k::PointClass::Inside {
            return Ok(r.shape);
        }
    }
    err("Could not offset selected faces as requested.")
}

/// Planes moved out of the part where its own material passes through them (c2-impeller-loft's Move face 2: the loft
/// rises into a plate's end face, lower further out): live's extension is the part's whole section just behind the
/// planes within their extent, where OCCT's offset carries the notched outline along. The prisms to add, if any.
fn notch_fills(body: &Shape, shapes: &[Shape], each: &[f64]) -> Vec<Shape> {
    const EPS: f64 = 1e-6;
    let mut fills = Vec::new();
    let mut done = vec![false; shapes.len()];
    for i in 0..shapes.len() {
        if done[i] || each[i].abs() < 1e-12 {
            continue;
        }
        let Some(pl) = shapes[i].face_plane().ok().flatten() else { continue };
        let n = pl.unit_normal();
        let v = n * each[i];
        let u = v.normalize();
        let coplanar = |s: &Shape| s.face_plane().ok().flatten().is_some_and(|q| q.unit_normal().dot(n).abs() > 1.0 - 1e-9 && (q.origin - pl.origin).dot(n).abs() < 1e-9);
        let group: Vec<usize> = (i..shapes.len()).filter(|&j| !done[j] && (each[j] * shapes[j].face_plane().ok().flatten().map_or(0.0, |q| q.unit_normal().dot(n)) - each[i]).abs() < 1e-12 && coplanar(&shapes[j])).collect();
        // The planes' extent in the frame of the box clipping the fill (Y = u × X).
        let (x, y) = (pl.unit_x(), u.cross(pl.unit_x()));
        let (mut lo, mut hi) = (DVec2::splat(f64::MAX), DVec2::splat(f64::MIN));
        let mut area = 0.0;
        let mut corners = Vec::new();
        for &j in &group {
            done[j] = true;
            let Ok(bb) = shapes[j].bounding_box(true) else { return Vec::new() };
            for c in 0..8 {
                let p = DVec3::new([bb.min.x, bb.max.x][c & 1], [bb.min.y, bb.max.y][(c >> 1) & 1], [bb.min.z, bb.max.z][c >> 2]) - pl.origin;
                let q = DVec2::new(p.dot(x), p.dot(y));
                (lo, hi) = (lo.min(q), hi.max(q));
            }
            for c in shapes[j].vertices().iter().filter_map(|v| v.vertex_point().ok()) {
                corners.push(DVec2::new((c - pl.origin).dot(x), (c - pl.origin).dot(y)));
            }
            area += shapes[j].area().unwrap_or(0.0);
        }
        // (Each side on the planes' corner within 1 µm of it, not on the box's margin: c2-impeller-loft's fill floor 5 µm
        // under the plate's underside stayed a strip of its own, live's underside is one face.)
        let snap = |b: f64, k: usize| corners.iter().map(|c| c[k]).filter(|c| (c - b).abs() < 1e-6).min_by(|c, d| (c - b).abs().total_cmp(&(d - b).abs())).unwrap_or(b);
        let (lo, hi) = (DVec2::new(snap(lo.x, 0), snap(lo.y, 1)), DVec2::new(snap(hi.x, 0), snap(hi.y, 1)));
        // Moved out of the part only.
        let Some(p) = inner_point(&shapes[i]) else { continue };
        if !matches!(body.classify_point(p + u * EPS, EPS * 1e-3), Ok(k::PointClass::Outside)) {
            continue;
        }
        let origin = pl.origin - u * EPS;
        // (The section comes as the faces of each region the part's faces bound: each one's prism clipped alone.)
        let fill = || -> k::Result<Vec<Shape>> {
            let caps = k::section_caps(body, &k::Plane::new(origin, u, x))?;
            // (Past the prisms' ends: OCCT's common of a prism inside the box with both ends on its faces was empty.)
            let bx = k::make_box(&k::Plane::new(origin - u * 1e-3 + x * lo.x + y * lo.y, u, x), hi.x - lo.x, hi.y - lo.y, v.length() + 2e-3)?;
            let mut pieces = Vec::new();
            let mut vol = 0.0;
            for prism in k::extrude(&caps, v + u * EPS)?.shape.solids() {
                let r = k::common(&prism, &bx)?.shape;
                let m = k::volume_properties(&r)?.mass;
                if m > 0.0 {
                    vol += m;
                    pieces.push(r);
                }
            }
            let slab = area * (v.length() + EPS) * (1.0 + 1e-4);
            if vol <= slab {
                return Ok(Vec::new());
            }
            // (Not material the part has: live2 6d's plate under a loft's cap moved out along it.)
            let mut had = 0.0;
            for p in &pieces {
                had += k::volume_properties(&k::common(p, body)?.shape)?.mass;
            }
            Ok(if vol - had > slab { pieces } else { Vec::new() })
        };
        fills.extend(fill().unwrap_or_default());
    }
    fills
}

/// Planes translated along their normals, each by its distance: OCCT's offset (their neighbours follow), else booleans
/// when every plane moves the same way (a face moved through the far side came out invalid); [`notch_fills`] added.
pub fn translate_planes(ev: &mut EvalCtx, bi: usize, faces: &[usize], shapes: &[Shape], each: &[f64], failed_msg: &str) -> FResult<()> {
    let body = ev.ctx.bodies[bi].clone();
    let fills = notch_fills(&body.shape, shapes, each);
    // (Valid, but in pieces: a lofted part's cap moved along its normal left two scraps, live2 6d.)
    match k::offset_faces_each(&body.shape, shapes, each) {
        Ok(r) if r.shape.is_valid() && r.shape.count(ShapeType::Solid) == body.shape.count(ShapeType::Solid) => {
            let offset_role = |n: &Name| Role::Offset(n.clone());
            let names = ev.name_result(&[&body.shape_names()], &r.history, &r.shape, &BTreeMap::new(), Some(&offset_role));
            ev.replace_body(bi, r.shape, names);
        }
        _ if each.iter().all(|e| (e - each[0]).abs() < 1e-12) => {
            let normal = |s: &Shape| s.face_plane().ok().flatten().map(|p| p.unit_normal());
            let mv = normal(&shapes[0]).map(|n| n * each[0]);
            let mv = mv.filter(|&mv| shapes.iter().all(|s| normal(s).is_some_and(|n| (n * each[0] - mv).length() < 1e-9)));
            offset_by_booleans(ev, bi, faces, each[0], mv).map_err(|_| fe(failed_msg))?;
        }
        _ => return err(failed_msg),
    }
    if !fills.is_empty() {
        fuse_fills(ev, bi, &body.faces[faces[0]], fills).map_err(|_| fe(failed_msg))?;
    }
    Ok(())
}

/// The booleans' result `shape` with the B-spline faces beside its prisms' sides (`names` of the feature's
/// `Role::Offset`) run on over them along the move `mv`, as live's (live2 6d: a loft's cap moved along its normal, the
/// loft's faces 12 as before, not 17). None where none runs on.
fn extend_neighbours(feature: FeatureId, shape: &Shape, names: &[Name], mv: DVec3) -> Option<Shape> {
    let side = |n: &Name| matches!(n.root(), TopoName::Face { feature: f, role: Role::Offset(_) } if *f == feature);
    let sides: Vec<Shape> = (names.iter().enumerate()).filter(|(_, n)| side(n)).filter_map(|(i, _)| shape.sub_shape(ShapeType::Face, i).ok()).collect();
    let ext = k::extend_neighbours_over(shape, &sides, mv).ok()?;
    let volume = |s: &Shape| k::volume_properties(s).map(|m| m.mass).unwrap_or(f64::NAN);
    let v = volume(shape);
    (ext.is_valid() && (volume(&ext) - v).abs() <= v.abs() * 1e-7).then_some(ext)
}

/// The prisms of [`notch_fills`] added to the moved part.
fn fuse_fills(ev: &mut EvalCtx, bi: usize, parent: &Name, fills: Vec<Shape>) -> FResult<()> {
    use super::sheetmetal_util::{bool_named, body_named, tool_named};
    let feature = ev.feature;
    let body = ev.ctx.bodies[bi].clone();
    let tools: Vec<_> = fills.into_iter().map(|f| tool_named(f, |_| Arc::new(TopoName::face(feature, Role::Offset(parent.clone()))))).collect();
    let (shape, names) = bool_named(ev, k::BooleanOp::Fuse, &body_named(&body), &tools)?;
    let un = k::unify_same_domain(&shape)?;
    let names = ev.name_result(&[&crate::regen::eval::names_for(&shape, names)], &un.history, &un.shape, &BTreeMap::new(), None);
    ev.replace_body(bi, un.shape, names);
    Ok(())
}

/// The part of `body` between the plane `f` and where it goes, `d` along its normal into the body, where a wall beside it
/// leans: `f`'s own prism leaves slivers standing along such a wall (core-segv-1226's slanted plane 1 mm in: 33 faces, live
/// 29). None where the body reaches past `f` there (a pocket's floor), every wall is square to it, or a round runs on from it.
fn cut_back(body: &Shape, f: &Shape, d: f64) -> Option<Shape> {
    let pl = f.face_plane().ok()??;
    if d >= 0.0 {
        return None;
    }
    let n = pl.unit_normal();
    let (all, edges, beside) = (body.faces(), body.edges(), body.edge_faces().ok()?);
    let me = all.iter().position(|w| w.is_same(f))? as u32;
    // How far each wall leans: 0 square to `f`, 1 smooth with it.
    let lean = |(e, fs): (&Shape, &Vec<u32>)| -> Option<f64> {
        let i = e.edge_info().ok()?;
        let p = e.point_at((i.first_param + i.last_param) / 2.0).ok()?;
        fs.iter().filter(|&&w| w != me).filter_map(|&w| all[w as usize].normal_at_point(p).ok()).map(|m| m.dot(n).abs()).reduce(f64::max)
    };
    let leans: Vec<f64> = edges.iter().zip(&beside).filter(|(_, fs)| fs.contains(&me)).filter_map(lean).collect();
    if leans.iter().any(|&l| l > 1.0 - 1e-6) || leans.iter().all(|&l| l <= 1e-6) {
        return None;
    }
    let size = body.bounding_box(false).ok()?.diagonal() * 2.0;
    let mut frame = k::Plane::from_normal(f.centroid().ok()? + n * d, n);
    frame.origin -= (frame.x_dir + frame.normal.cross(frame.x_dir)) * (size / 2.0);
    let layer = k::make_box(&frame, size, size, -d).ok()?;
    let inside = k::common(body, &layer).ok()?.shape.solids();
    let p = inner_point(f)?;
    let on_plane = |g: &&Shape| g.face_plane().ok().flatten().is_some_and(|q| q.unit_normal().dot(n) > 1.0 - 1e-9 && (q.origin - p).dot(n).abs() < 1e-8);
    let piece = inside.iter().find(|s| s.faces().iter().filter(on_plane).any(|g| g.contains_point(p, 1e-8).unwrap_or(false)))?;
    let area: f64 = piece.faces().iter().filter(on_plane).map(|g| g.area().unwrap_or(f64::NAN)).sum();
    let own = f.area().ok()?;
    if (area - own).abs() > own * 1e-6 || area.is_nan() {
        return None;
    }
    Some(if inside.len() == 1 { layer } else { piece.clone() })
}

/// Move face (offset) by booleans, where OCCT's offset fails: each face's slab
/// is added (outward) or cut (inward), the faces on the far side of the slabs
/// are the moved faces. A part that falls apart keeps its largest piece
/// (Onshape keeps one part: a hole grown to touch both sides leaves one half).
fn offset_by_booleans(ev: &mut EvalCtx, bi: usize, faces: &[usize], dist: f64, extend: Option<DVec3>) -> FResult<()> {
    let op = if dist > 0.0 { k::BooleanOp::Fuse } else { k::BooleanOp::Cut };
    slab_booleans(ev, bi, faces, op, extend, |body, f| {
        let back = if extend.is_none() { cut_back(body, f, dist) } else { None };
        back.map_or_else(|| face_slab(f, dist), Ok)
    })
}

/// Move face (translate) of faces their neighbours can't follow (split pieces of one surface: c2-config-parts-screws'
/// Move face 3 slides a socket's cone pieces up its bore, live's hex walls between): the prism each face sweeps is added
/// (it moves out of the part) or cut (into it), the prisms' far faces are the moved faces.
fn translate_by_booleans(ev: &mut EvalCtx, bi: usize, faces: &[usize], v: DVec3) -> FResult<()> {
    let body = ev.ctx.bodies[bi].clone();
    let failed = || fe("Could not transform selected faces as requested.");
    let mut outward = None;
    for &fi in faces {
        let f = body.shape.sub_shape(ShapeType::Face, fi)?;
        let p = inner_point(&f).ok_or_else(failed)?;
        let out = body.shape.classify_point(p + v * 0.5, v.length() * 1e-6)? == k::PointClass::Outside;
        if outward.is_some_and(|o| o != out) {
            return Err(failed());
        }
        outward = Some(out);
    }
    let op = if outward == Some(true) { k::BooleanOp::Fuse } else { k::BooleanOp::Cut };
    slab_booleans(ev, bi, faces, op, None, |_, f| {
        let r = k::extrude(f, v)?;
        if !r.shape.is_valid() {
            return err("Could not transform selected faces as requested.");
        }
        Ok(r.shape)
    })
}

/// Each face's slab added to or cut from the part (see [`offset_by_booleans`]); `extend`: the move along which
/// [`extend_neighbours`] runs.
fn slab_booleans(ev: &mut EvalCtx, bi: usize, faces: &[usize], op: k::BooleanOp, extend: Option<DVec3>, slab: impl Fn(&Shape, &Shape) -> FResult<Shape>) -> FResult<()> {
    use super::sheetmetal_util::{bool_named, body_named, tool_named};
    let body = ev.ctx.bodies[bi].clone();
    let feature = ev.feature;
    let mut tools = Vec::new();
    for &fi in faces {
        let f = body.shape.sub_shape(ShapeType::Face, fi)?;
        let parent = body.faces[fi].clone();
        tools.push(tool_named(slab(&body.shape, &f)?, |_| Arc::new(TopoName::face(feature, Role::Offset(parent.clone())))));
    }
    let (shape, names) = bool_named(ev, op, &body_named(&body), &tools)?;
    // (Before the sides merge: a side across three loft faces runs on none of them.)
    let extended = extend.and_then(|mv| extend_neighbours(feature, &shape, &names, mv));
    let extended = extended.and_then(|e| k::unify_same_domain(&e).ok().filter(|u| u.shape.is_valid()).map(|u| (e, u)));
    let (shape, un) = match extended {
        Some(x) => x,
        None => {
            let un = k::unify_same_domain(&shape)?;
            (shape, un)
        }
    };
    let names = ev.name_result(&[&crate::regen::eval::names_for(&shape, names)], &un.history, &un.shape, &BTreeMap::new(), None);
    let volume = |s: &Shape| k::volume_properties(s).map(|m| m.mass).unwrap_or(0.0);
    // The face moved through the far side: the cut leaves an empty solid. (One piece: its volume isn't needed, a big
    // part's took 0.8 s.)
    let mut pieces: Vec<_> = crate::regen::eval::split_solids(&un.shape, &names, Some(ev.feature)).into_iter().filter(|p| !p.shape.faces().is_empty()).collect();
    if pieces.len() > 1 {
        pieces.retain(|p| volume(&p.shape) > 0.0);
    }
    if pieces.is_empty() {
        return err("Could not offset selected faces as requested.");
    }
    if pieces.len() == 1 {
        let piece = pieces.swap_remove(0);
        ev.replace_body(bi, piece.shape, piece.names.faces);
        return Ok(());
    }
    let key = |p: &crate::regen::eval::NamedShape| -> (f64, [f64; 3]) {
        let v = volume(&p.shape);
        let c = p.shape.bounding_box(false).map(|b| b.center()).unwrap_or_default();
        (v, [c.x, c.y, c.z])
    };
    // Largest; equal volumes: the one nearest the origin corner (lowest x, y, z).
    let best = (0..pieces.len())
        .max_by(|&a, &b| {
            let (ka, kb) = (key(&pieces[a]), key(&pieces[b]));
            let tol = 1e-9 * ka.0.abs().max(kb.0.abs());
            if (ka.0 - kb.0).abs() > tol { ka.0.total_cmp(&kb.0) } else { kb.1.partial_cmp(&ka.1).unwrap_or(std::cmp::Ordering::Equal) }
        })
        .unwrap_or(0);
    let piece = pieces.swap_remove(best);
    ev.replace_body(bi, piece.shape, piece.names.faces);
    Ok(())
}

/// Move face "Create": new surfaces from moved copies of faces / regions.
fn move_face_create(ev: &mut EvalCtx, ty: &str, dir: Option<DVec3>, rotation: Option<(DVec3, DVec3, f64)>, sign: f64) -> FResult<()> {
    let refs = ev.query("surfacesAndFaces").to_vec();
    let mut sources: Vec<(Shape, Name)> = Vec::new();
    for r in &refs {
        match r {
            Reference::Face(n) => {
                for (bi, fi) in ev.resolve_faces(std::slice::from_ref(r)) {
                    sources.push((ev.face_shape(bi, fi)?, Arc::new(n.clone())));
                }
            }
            Reference::Body(_) => {
                for bi in ev.resolve_bodies(std::slice::from_ref(r)) {
                    let b = &ev.ctx.bodies[bi];
                    for (fi, f) in b.shape.faces().into_iter().enumerate() {
                        sources.push((f, b.faces[fi].clone()));
                    }
                }
            }
            _ => {
                for p in ev.profiles(std::slice::from_ref(r))? {
                    let key = Arc::new(TopoName::face(ev.feature, Role::Profile(p.key.clone())));
                    sources.push((p.shape, key));
                }
            }
        }
    }
    if sources.is_empty() {
        return crate::regen::eval::err_at(&["surfacesAndFaces"], "Select faces, surfaces, or sketch regions to offset from.");
    }
    let mut faces = Vec::new();
    let mut names = Vec::new();
    for (f, n) in &sources {
        let out = match (ty, dir, rotation) {
            ("ROTATE", _, Some((o, a, ang))) => f.transformed(&k::Transform::Rotate { origin: o, axis: a, angle: ang })?,
            ("TRANSLATE", Some(d), _) => f.translated(d * ev.length("translationDistance")? * sign)?,
            _ => {
                let d = ev.length("offsetDistance")? * sign;
                if d.abs() < 1e-12 { f.clone() } else { k::offset_shape(f, d, k::JoinType::Arc).map_err(kerr("Could not offset selected faces as requested."))?.shape }
            }
        };
        for g in out.faces() {
            faces.push(g);
            names.push(Arc::new(TopoName::face(ev.feature, Role::Offset(n.clone()))));
        }
    }
    let names = dedup_names(ev, names);
    let shape = if faces.len() == 1 { faces[0].clone() } else { Shape::compound(&faces) };
    ev.apply_operation(vec![crate::regen::eval::NamedShape::new(shape, names)], "NEW", None, BodyKind::Surface)
}

// ------------------------------------------------------------------ replace face

/// Replace faces with the surface of a template face (or plane): the region
/// between each face and the template is added (template outside the part)
/// or removed (inside), so the neighbours run up to the template.
/// Onshape's DIRECT_EDIT_REPLACE_FACE_FAILED (opReplaceFace).
const REPLACE_FAILED: &str = "Could not replace faces as requested.";

pub fn replace_face(ev: &mut EvalCtx) -> FResult<()> {
    let groups = by_body(ev.resolve_faces(ev.query("replaceFaces")));
    if groups.is_empty() {
        return crate::regen::eval::err_at(&["replaceFaces"], "Select faces to replace.");
    }
    // Live L9: an empty or unresolvable Faces to replace with.
    let unresolved = || crate::regen::eval::err_at(&["templateFace"], "Cannot resolve entities.");
    let Some(tr) = ev.query("templateFace").first().cloned() else { return unresolved() };
    let extent = ev.model_extent();
    let mut template = match &tr {
        Reference::Face(_) => {
            // Several faces make one template (opReplaceFace): they must
            // join into one sheet.
            let picked = ev.query("templateFace").to_vec();
            let found = ev.resolve_faces(&picked);
            if found.is_empty() {
                return unresolved();
            }
            let faces: Vec<Shape> = found.iter().map(|&(tb, tf)| ev.face_shape(tb, tf)).collect::<FResult<_>>()?;
            if faces.len() == 1 {
                // A plane beside the faces runs on over them (live rc56-rf-top-s1: a box's top onto a sheet beside it).
                let face = faces.into_iter().next().unwrap_or_else(Shape::null);
                if face.is_planar() { k::extend_face(&face, extent).unwrap_or(face) } else { face }
            } else {
                let sewn = k::sew(&faces, 1e-6, false).map_err(|_| fe(REPLACE_FAILED))?.shape;
                if sewn.count(ShapeType::Shell) != 1 || sewn.count(ShapeType::Face) != faces.len() {
                    return err(REPLACE_FAILED);
                }
                sewn
            }
        }
        _ => {
            let Some(p) = ev.resolve_plane(&tr) else { return unresolved() };
            k::make_plane_face(&crate::regen::eval::kernel_plane(&p), -extent, extent, -extent, extent)?
        }
    };
    // Flip alignment reverses the template's sense (live L7/L8): the replaced faces must then face the same way as the
    // template, else it fails, and a face square to it fails too (live rc56-rf-two-faces). The offset goes along the
    // template's own normal either way (live rc56-rf-offset-past).
    let sense = if ev.params.get("oppositeSense").is_some() && ev.bool("oppositeSense") { -1.0 } else { 1.0 };
    let template_normal = |p: DVec3| -> Option<DVec3> { nearest_on(&template, p).map(|(_, n)| n) };
    for (bi, faces) in &groups {
        for &f in faces {
            let face = ev.ctx.bodies[*bi].shape.sub_shape(ShapeType::Face, f)?;
            // (A template built over the face's own parameters: its normal where the face's points map, no projection
            // onto it.)
            if let Some(along) = k::mapped_template_sense(&face, &template) {
                if along != (sense > 0.0) {
                    return err(REPLACE_FAILED);
                }
                continue;
            }
            // (A point on the face: a whole cylinder's centroid is on its axis.)
            let c = point_on_face(&face).ok_or_else(|| fe(REPLACE_FAILED))?;
            if let (Ok(n), Some(t)) = (face.normal_at_point(c), template_normal(c))
                && n.dot(t * sense) < 1e-6
            {
                return err(REPLACE_FAILED);
            }
        }
    }
    let off = ev.length("offset")? * if ev.bool("oppositeDirection") { -1.0 } else { 1.0 };
    if off.abs() > 1e-12 {
        template = match template.face_plane()? {
            Some(pl) => template.translated(pl.unit_normal() * off)?,
            None => k::offset_shape(&template, off, k::JoinType::Arc).map_err(|_| fe(REPLACE_FAILED))?.shape,
        };
    }
    // (Within a deadline: a dense template's Booleans can run for minutes. Live's own error then.)
    let (r, late) = k::with_deadline(REPLACE_DEADLINE_S, || -> FResult<()> {
        for (bi, faces) in groups.into_iter().rev() {
            let names: Vec<Name> = faces.iter().map(|&f| ev.ctx.bodies[bi].faces[f].clone()).collect();
            for n in names {
                let before = ev.ctx.bodies[bi].clone();
                replace_with(ev, bi, &n, &template, sense)?;
                keep_face_colour(ev, bi, &before, &n, &template);
            }
        }
        Ok(())
    });
    r.map_err(|e| {
        log::debug!("replace face: {}{}", e.message, if late { " (past its deadline)" } else { "" });
        fe(REPLACE_FAILED)
    })
}

/// A face coloured by a feature keeps its colour where its replacement has a new name: the new faces on the template.
fn keep_face_colour(ev: &mut EvalCtx, bi: usize, before: &Body, replaced: &Name, template: &Shape) {
    let Some(colour) = ev.ctx.face_appearance.iter().rev().find(|(_, f, _)| replaced.descends_from(f)).map(|(_, _, c)| *c) else { return };
    let body = ev.ctx.bodies[bi].clone();
    for (face, name) in body.shape.faces().iter().zip(&body.faces) {
        let on_template = || point_on_face(face).and_then(|p| nearest_on(template, p).map(|(q, _)| q.distance(p) < 1e-7)).unwrap_or(false);
        if !name.descends_from(replaced) && !before.faces.contains(name) && on_template() {
            ev.ctx.face_appearance.push((body.id.clone(), name.clone(), colour));
        }
    }
}

/// How long a Replace face may take (the user's 512 x 512 displacement map: live 11 s).
const REPLACE_DEADLINE_S: f64 = 90.0;

/// Replace face by the face's own slab: the face thickened past the template's offsets both ways, split by the
/// template (carried past the face's edges), the part less the slab, and the slab's pieces on its side of the template
/// put back. So a curved face (live: a cylinder's side by a bumpy periodic B-spline) and a template crossing the face
/// (a displacement map's black below, white above) are replaced; the neighbours run on along the face's normals.
fn replace_by_slabs(ev: &mut EvalCtx, bi: usize, fi_name: &Name, face: &Shape, template: &Shape, sense: f64, (lo, hi): (f64, f64)) -> FResult<()> {
    let feature = ev.feature;
    let body = ev.ctx.bodies[bi].clone();
    let size = face.bounding_box(false)?.diagonal().max(1e-9);
    let margin = 0.25 * (hi - lo).abs() + 1e-3 * size;
    let (out, inward) = (hi.max(0.0) + margin, (-lo).max(0.0) + margin);
    let ext = if template.shape_type() == ShapeType::Face { k::extend_face(template, 0.25 * size + margin)? } else { template.clone() };
    // The slab: the face thickened both ways (checked: the kernel's sense is the face's orientation).
    let c = super::helpers_a::point_on_face(face).ok_or_else(|| fe(REPLACE_FAILED))?;
    let n = face.normal_at_point(c)?;
    let mut slab = k::thicken(face, out, inward)?.shape;
    if slab.classify_point(c + n * (0.5 * out), 1e-9)? != k::PointClass::Inside {
        slab = k::thicken(face, inward, out)?.shape;
    }
    // Its pieces on the part's side of the template: their face on the template faces along its outward normal.
    // (A dense template in patches: OCCT's edge-face checks project onto a whole face, 7 s each on the user's 512 x 512
    // displacement map; the patches' pieces on one surface are joined by the unify below.)
    let tools = if ext.shape_type() == ShapeType::Face { k::face_patches(&ext, 64)? } else { ext.clone() };
    let pieces = k::split(&[slab.clone()], std::slice::from_ref(&tools), &k::BooleanOptions::default())?.shape.solids();
    let kept: Vec<Shape> = pieces
        .into_iter()
        .filter(|piece| {
            !piece.faces().iter().any(|g| {
                let Some(p) = super::helpers_a::point_on_face(g) else { return false };
                let Some((q, t)) = nearest_on(&ext, p) else { return false };
                q.distance(p) < 1e-7 * size && g.normal_at_point(p).is_ok_and(|m| m.dot(t * sense) < 0.0)
            })
        })
        .collect();
    let tool_names = |s: &Shape, from: u16| -> crate::regen::eval::NamedShape {
        let names = (0..s.count(ShapeType::Face) as u16).map(|i| Arc::new(TopoName::face(feature, Role::Generated(Arc::new(TopoName::Split { parent: fi_name.clone(), by: feature, ordinal: from + i }))))).collect();
        crate::regen::eval::NamedShape::new(s.clone(), names)
    };
    // The part less the slab (no template in it), then the kept pieces on it: they share the slab's inner face only,
    // so glued (a Boolean against the dense template again took 15 GB on the user's 512 x 512 displacement map).
    let slab_names = tool_names(&slab, 0);
    let inner = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&body.shape), std::slice::from_ref(&slab), &k::BooleanOptions::default())?;
    let names = ev.name_result(&[&body.shape_names(), &slab_names.names], &inner.history, &inner.shape, &BTreeMap::new(), None);
    let (shape, names) = if kept.is_empty() {
        (inner.shape, names)
    } else {
        let adds = Shape::compound(&kept);
        let glued = k::BooleanOptions { glue: k::Glue::ShiftChecked, ..Default::default() };
        let fused = k::boolean(k::BooleanOp::Fuse, std::slice::from_ref(&inner.shape), std::slice::from_ref(&adds), &glued)?;
        let inner_names = crate::regen::eval::names_for(&inner.shape, names);
        let add_names = tool_names(&adds, slab.count(ShapeType::Face) as u16);
        let names = ev.name_result(&[&inner_names, &add_names.names], &fused.history, &fused.shape, &BTreeMap::new(), None);
        (fused.shape, names)
    };
    let un = k::unify_same_domain(&shape)?;
    let rn = crate::regen::eval::names_for(&shape, names);
    let names = ev.name_result(&[&rn], &un.history, &un.shape, &BTreeMap::new(), None);
    if un.shape.count(ShapeType::Solid) != 1 {
        return err(REPLACE_FAILED);
    }
    // (The slab's seam can stay inside a cap as a slit edge: a face the display mesher won't take. Faces in place.)
    let result = k::drop_open_wires(&un.shape)?;
    // The template's pieces (a piece on each patch) merged into one face, as live's: faces left alone keep their
    // names, a merged one takes its first piece's.
    let (result, names) = match ext.shape_type() {
        ShapeType::Face => {
            let merged = k::merge_faces_on(&result, &ext)?;
            if merged.is_same(&result) {
                (result, names)
            } else {
                let old = result.faces();
                let gone: Vec<usize> = (0..old.len()).filter(|&i| merged.index_of(&old[i], ShapeType::Face).is_none()).collect();
                let mut fresh = gone.iter();
                let renamed: Vec<Name> = merged
                    .faces()
                    .iter()
                    .map(|f| match result.index_of(f, ShapeType::Face) {
                        Some(i) => names[i].clone(),
                        None => fresh.next().map_or_else(|| Arc::new(TopoName::face(feature, Role::New(0))), |&i| names[i].clone()),
                    })
                    .collect();
                (merged, renamed)
            }
        }
        _ => (result, names),
    };
    ev.replace_body(bi, result, names);
    Ok(())
}

/// Replace one face (by name) of body `bi` with the template's surface.
/// The template point nearest `p` and the template's normal there (a face,
/// or a sheet of several).
fn nearest_on(template: &Shape, p: DVec3) -> Option<(DVec3, DVec3)> {
    nearest_on_faces(&template_faces(template), p)
}

/// The template's faces with their boxes, for [`nearest_on_faces`].
fn template_faces(template: &Shape) -> Vec<(Shape, Option<k::BoundingBox>)> {
    let faces = if template.shape_type() == ShapeType::Face { vec![template.clone()] } else { template.faces() };
    faces.into_iter().map(|f| { let b = f.bounding_box(false).ok(); (f, b) }).collect()
}

/// [`nearest_on`] over the template's faces and boxes.
fn nearest_on_faces(faces: &[(Shape, Option<k::BoundingBox>)], p: DVec3) -> Option<(DVec3, DVec3)> {
    // (Nearest box first, none past a box farther than the nearest face found: projecting onto each of
    // c2-curve-pattern-composite's 15 template faces was 4 of its pattern's 5 s. The first nearest in the faces' order.)
    let mut order: Vec<(f64, usize)> = faces
        .iter()
        .enumerate()
        .map(|(i, (_, b))| (b.as_ref().map_or(0.0, |b| (b.min - p).max(p - b.max).max(DVec3::ZERO).length() - 1e-3 * b.diagonal()), i))
        .collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut found = Vec::new();
    let mut best = f64::INFINITY;
    for (bound, i) in order {
        if bound > best {
            break;
        }
        if let Ok(q) = faces[i].0.project_point(p) {
            best = best.min(q.distance);
            found.push((i, q));
        }
    }
    found.sort_by_key(|x| x.0);
    let (i, q) = found.into_iter().min_by(|a, b| a.1.distance.total_cmp(&b.1.distance))?;
    let f = &faces[i].0;
    Some((q.point, f.normal_at_uv(q.u, q.v).or_else(|_| f.normal_at_point(q.point)).ok()?))
}

/// Planar faces of `shape` replaced by the template one at a time: the prism from each up to the template added or
/// cut. The history records only where each face went (its pieces on the template); the other faces are found again
/// by place.
fn replace_by_prism(shape: &Shape, faces: &[Shape], template: &Shape) -> k::Result<k::OpResult> {
    let failed = || k::KernelError::OperationFailed(REPLACE_FAILED.into());
    let mut cur = shape.clone();
    // Each face's images so far (the walls the prism shortens: their old points may lie in what it filled).
    let mut images: Vec<Vec<u32>> = (0..shape.count(ShapeType::Face) as u32).map(|i| vec![i]).collect();
    for face in faces {
        let c = face.centroid()?;
        let n = face.normal_at_point(c)?;
        let (q, _) = nearest_on(template, c).ok_or_else(failed)?;
        let s = (q - c).dot(n);
        if s.abs() < 1e-9 {
            continue;
        }
        // Onto a plane: the face moved there, its neighbours cut again where they meet it (a drafted pocket's walls; a
        // prism square to the face left wedges between them: c2-replace-face-exercise).
        let now = shape.index_of(face, ShapeType::Face).and_then(|fi| match images[fi][..] { [i] => cur.sub_shape(ShapeType::Face, i as usize).ok(), _ => None });
        let tweaked = now.clone().zip(onto_plane(face, c, n, template)).and_then(|(f, m)| k::tweak_faces_anywhere(&cur, &[f], &k::Transform::Matrix(m)).ok()).filter(|r| r.shape.count(ShapeType::Solid) == 1 && r.shape.is_valid());
        if let Some(r) = tweaked {
            faces_through(&mut images, &r.history, &cur, &r.shape);
            cur = r.shape;
            continue;
        }
        let onto = now.as_ref().and_then(|f| onto_cylinder(&cur, f, c, s, template));
        if let Some([r, u]) = onto {
            faces_through(&mut images, &r.history, &cur, &r.shape);
            faces_through(&mut images, &u.history, &r.shape, &u.shape);
            cur = u.shape;
            continue;
        }
        let prism = k::extrude_up_to(face, if s > 0.0 { n } else { -n }, template, 0.0)?;
        let op = if s > 0.0 { k::BooleanOp::Fuse } else { k::BooleanOp::Cut };
        let res = k::boolean(op, std::slice::from_ref(&cur), std::slice::from_ref(&prism.shape), &k::BooleanOptions::default())?;
        let uni = k::unify_same_domain(&res.shape)?;
        faces_through(&mut images, &res.history, &cur, &res.shape);
        faces_through(&mut images, &uni.history, &res.shape, &uni.shape);
        cur = uni.shape;
    }
    if cur.count(ShapeType::Solid) != 1 {
        return Err(failed());
    }
    let size = cur.bounding_box(false)?.diagonal().max(1e-9);
    let on_template: Vec<u32> = cur
        .faces()
        .iter()
        .enumerate()
        .filter(|(_, g)| point_on_face(g).and_then(|p| nearest_on(template, p).map(|(q, _)| q.distance(p) < 1e-7 * size)).unwrap_or(false))
        .map(|(i, _)| i as u32)
        .collect();
    let replaced: Vec<usize> = faces.iter().filter_map(|f| shape.index_of(f, ShapeType::Face)).collect();
    let record = |fi: usize, o: u32| k::HistoryRecord { arg: 0, input_kind: ShapeType::Face, input_index: fi as u32, relation: k::Relation::Modified, output_kind: ShapeType::Face, output_index: o };
    let records = images
        .iter()
        .enumerate()
        .flat_map(|(fi, imgs)| if replaced.contains(&fi) { on_template.iter().map(|&o| record(fi, o)).collect::<Vec<_>>() } else { imgs.iter().map(|&o| record(fi, o)).collect() })
        .collect();
    Ok(k::OpResult { shape: cur, history: k::History { records } })
}

/// A face of `cur` moved `s` along its normal onto a cylinder template, its walls cut again where they meet it: of the
/// pocket (boss) it ends, the part on the face's side of the cylinder filled (taken off). The Boolean and the unify
/// after it; `None` where the template is no one cylinder or a step fails.
fn onto_cylinder(cur: &Shape, face: &Shape, c: DVec3, s: f64, template: &Shape) -> Option<[k::OpResult; 2]> {
    let t = if template.shape_type() == ShapeType::Face { template.clone() } else { template.faces().into_iter().next().filter(|_| template.count(ShapeType::Face) == 1)? };
    let k::Surface::Cylinder { origin, axis, radius, .. } = t.face_surface().ok()? else { return None };
    let fi = cur.index_of(face, ShapeType::Face)? as u32;
    let ef = cur.edge_faces().ok()?;
    let mut walls: BTreeSet<u32> = ef.iter().filter(|fs| fs.contains(&fi)).flatten().copied().collect();
    walls.insert(fi);
    // The pocket (boss) as a solid of its own: the face, its walls and a cap across their free edges (Delete face's
    // filled part came out as the part's voids: c2-replace-face-exercise's tray, recessed under its floor).
    let free: Vec<Shape> = ef.iter().enumerate().filter(|(_, fs)| fs.iter().filter(|f| walls.contains(f)).count() == 1).map(|(ei, _)| cur.sub_shape(ShapeType::Edge, ei).ok()).collect::<Option<_>>()?;
    let cap = k::make_face_from_wire(&k::make_wire(&free).ok()?, true).ok()?;
    let mut pieces: Vec<Shape> = walls.iter().map(|&i| cur.sub_shape(ShapeType::Face, i as usize).ok()).collect::<Option<_>>()?;
    pieces.push(cap);
    let mut region = k::sew(&pieces, 1e-6, true).ok()?.shape;
    if region.shape_type() != ShapeType::Solid || !region.is_valid() {
        return None;
    }
    if region.volume().ok()? < 0.0 {
        region = region.reversed().ok()?;
    }
    let bb = cur.bounding_box(false).ok()?;
    let size = bb.diagonal().max(1e-9);
    let axis = axis.normalize();
    let mid = origin + axis * ((bb.min + bb.max) * 0.5 - origin).dot(axis);
    let cyl = k::make_cylinder(&k::Plane::from_normal(mid - axis * 4.0 * size, axis), radius, 8.0 * size, std::f64::consts::TAU).ok()?;
    let opts = k::BooleanOptions::default();
    let off = c - origin;
    let side = if (off - axis * off.dot(axis)).length() < radius {
        cyl
    } else {
        let world = k::make_box_corners(bb.min - DVec3::splat(size), bb.max + DVec3::splat(size)).ok()?;
        k::boolean(k::BooleanOp::Cut, &[world], &[cyl], &opts).ok()?.shape
    };
    let piece = k::boolean(k::BooleanOp::Common, &[region], &[side], &opts).ok()?.shape;
    if piece.count(ShapeType::Solid) == 0 || piece.volume().ok()? <= 0.0 {
        return None;
    }
    let op = if s > 0.0 { k::BooleanOp::Fuse } else { k::BooleanOp::Cut };
    let r = k::boolean(op, std::slice::from_ref(cur), &[piece], &opts).ok()?;
    let u = k::unify_same_domain(&r.shape).ok()?;
    (u.shape.count(ShapeType::Solid) == 1 && u.shape.is_valid()).then_some([r, u])
}

/// The rigid motion taking a planar face (centroid `c`, normal `n`) onto the template where the template is one plane
/// over it; `None` otherwise.
fn onto_plane(face: &Shape, c: DVec3, n: DVec3, template: &Shape) -> Option<DMat4> {
    let (q, nt) = nearest_on(template, c)?;
    let m = if nt.dot(n) < 0.0 { -nt } else { nt }.normalize();
    let size = face.bounding_box(false).ok()?.diagonal().max(1e-9);
    let [u0, u1, v0, v1] = face.uv_bounds().ok()?;
    for i in 0..=2 {
        for j in 0..=2 {
            let p = face.point_at_uv(u0 + (u1 - u0) * i as f64 / 2.0, v0 + (v1 - v0) * j as f64 / 2.0).ok()?;
            let (qq, nn) = nearest_on(template, p)?;
            if ((qq - q).dot(m)).abs() > 1e-7 * size || nn.cross(m).length() > 1e-9 {
                return None;
            }
        }
    }
    let r = glam::DQuat::from_rotation_arc(n.normalize(), m);
    Some(DMat4::from_translation(c + m * (q - c).dot(m)) * DMat4::from_quat(r) * DMat4::from_translation(-c))
}

/// Each face's images carried through one step `from` → `to`: its Modified / Kept records, else (no record) the same
/// face in `to`.
fn faces_through(images: &mut [Vec<u32>], h: &k::History, from: &Shape, to: &Shape) {
    for imgs in images.iter_mut() {
        *imgs = imgs
            .iter()
            .flat_map(|&c| {
                let m = h.modified(0, ShapeType::Face, c);
                if !m.is_empty() || h.is_deleted(0, ShapeType::Face, c) {
                    return m;
                }
                from.sub_shape(ShapeType::Face, c as usize).ok().and_then(|f| to.index_of(&f, ShapeType::Face)).map(|i| i as u32).into_iter().collect()
            })
            .collect();
    }
}

/// A planar face's prism along `dir` to the template where a planar wall of the face leans off `dir`: the wall carried
/// on in its own plane to the template, not walled square (Parasolid extends a replaced face's neighbours; live:
/// c2-curve-pattern-composite's bars on the arc reach their leaning end caps' planes). The face grown across its leaning
/// edges, swept past the plain prism's depth, cut by the leaning planes and split by the template: the cell under the
/// face. None where every wall is square to `dir`, a wall isn't a plane, or the cell doesn't close under the template.
fn prism_in_walls(shape: &Shape, fi: usize, face: &Shape, dir: DVec3, plain: &Shape, template: &Shape) -> Option<Shape> {
    let ef = shape.edge_faces().ok()?;
    let walls: BTreeSet<u32> = ef.iter().filter(|fs| fs.contains(&(fi as u32))).flatten().copied().filter(|&g| g != fi as u32).collect();
    let mut planes = Vec::new();
    for &w in &walls {
        let f = shape.sub_shape(ShapeType::Face, w as usize).ok()?;
        let k::Surface::Plane(_) = f.face_surface().ok()? else { return None };
        let p = super::helpers_a::point_on_face(&f)?;
        planes.push((p, f.normal_at_point(p).ok()?));
    }
    let (leaning, square): (Vec<_>, Vec<_>) = planes.into_iter().partition(|(_, w)| w.dot(dir).abs() >= 1e-9);
    if leaning.is_empty() {
        return None;
    }
    let p0 = super::helpers_a::point_on_face(face)?;
    let reach = |s: &Shape| s.bounding_box(false).ok().map(|b| (0..8).map(|i| (DVec3::new([b.min.x, b.max.x][i & 1], [b.min.y, b.max.y][i >> 1 & 1], [b.min.z, b.max.z][i >> 2]) - p0).dot(dir)).fold(0.0, f64::max));
    let depth = reach(plain)?;
    let lean = leaning.iter().map(|(_, w)| { let c = w.dot(dir).abs().min(0.99); c / (1.0 - c * c).sqrt() }).fold(0.0, f64::max);
    let margin = 1.5 * depth * lean + 1e-4;
    let area = face.area().ok()?;
    let mut big = [margin, -margin].into_iter().find_map(|d| {
        let w = k::offset_wire_2d(face, d, k::JoinType::Intersection, false).ok()?;
        k::make_face_from_wire(&w, true).ok().filter(|f| f.area().is_ok_and(|a| a > area))
    })?;
    let behind = |s: &Shape, p: DVec3, w: DVec3, faces: bool| -> Option<Shape> {
        let plane = k::Plane { origin: p, x_dir: w.any_orthonormal_vector(), normal: w };
        let r = k::split_by_plane(s, &plane).ok()?.shape;
        let parts = if faces { r.faces() } else { r.solids() };
        parts.into_iter().find(|t| t.centroid().is_ok_and(|q| (q - p).dot(w) < 0.0))
    };
    for &(p, w) in &square {
        big = behind(&big, p, w, true)?;
    }
    let len = 1.5 * depth + 1e-4;
    let mut col = k::extrude(&big, dir * len).ok()?.shape;
    for &(p, w) in &leaning {
        col = behind(&col, p, w, false)?;
    }
    let cells = k::split(std::slice::from_ref(&col), std::slice::from_ref(template), &k::BooleanOptions::default()).ok()?.shape.solids();
    let probe = p0 + dir * 1e-6;
    let tool = cells.into_iter().find(|c| matches!(c.classify_point(probe, 1e-9), Ok(k::PointClass::Inside)))?;
    let v = tool.volume().ok()?;
    let plain_v = plain.volume().ok()?;
    if reach(&tool)? > len - 1e-6 || !tool.is_valid() || v < 0.5 * plain_v || v > 2.0 * plain_v {
        return None;
    }
    Some(tool)
}

/// Parasolid tilts a face keeping its edges: an edge between faces that met before (or the faces this feature made of
/// them) runs as it ran (live c2-genesis-trunk-hanger: Move face 2's top edge runs +y as Extrude 4's did, which a
/// rotation about it follows). `old`: the body before.
fn keep_edge_senses(ev: &mut EvalCtx, bi: usize, old: &Body) -> FResult<()> {
    let feature = ev.feature;
    let new = ev.ctx.bodies[bi].clone();
    let from = |n: &Name, o: &Name| {
        n == o
            || matches!(&**n, TopoName::Face { feature: g, role: Role::Generated(t) }
                if *g == feature && matches!(&**t, TopoName::Split { parent, by, .. } if parent == o && *by == feature))
    };
    let (old_edges, old_ef) = (old.shape.edges(), old.shape.edge_faces()?);
    let new_edges = new.shape.edges();
    let mut flip = Vec::new();
    for (e, fs) in new.shape.edge_faces()?.iter().enumerate() {
        let (&[a, b], Ok((s, t))) = (fs.as_slice(), new_edges[e].endpoints()) else { continue };
        let (Some(na), Some(nb)) = (new.faces.get(a as usize), new.faces.get(b as usize)) else { continue };
        if (t - s).length() < 1e-9 {
            continue;
        }
        let mid = (s + t) / 2.0;
        let was = old_ef
            .iter()
            .enumerate()
            .filter(|(_, g)| {
                let &[c, d] = g.as_slice() else { return false };
                let (Some(oc), Some(od)) = (old.faces.get(c as usize), old.faces.get(d as usize)) else { return false };
                (from(na, oc) && from(nb, od)) || (from(na, od) && from(nb, oc))
            })
            .filter_map(|(i, _)| old_edges[i].endpoints().ok())
            .min_by(|x, y| ((x.0 + x.1) / 2.0).distance(mid).total_cmp(&((y.0 + y.1) / 2.0).distance(mid)));
        if was.is_some_and(|(p, q)| (q - p).dot(t - s) < 0.0) {
            flip.push(new_edges[e].clone());
        }
    }
    if flip.is_empty() {
        return Ok(());
    }
    let Ok(shape) = k::reverse_edge_curves(&new.shape, &flip) else { return Ok(()) };
    if shape.is_valid() && shape.count(ShapeType::Face) == new.shape.count(ShapeType::Face) {
        ev.replace_body(bi, shape, new.faces.clone());
    }
    Ok(())
}

fn replace_with(ev: &mut EvalCtx, bi: usize, fi_name: &Name, template: &Shape, sense: f64) -> FResult<()> {
    let feature = ev.feature;
    let body = ev.ctx.bodies[bi].clone();
    let Some(&fi) = body.find_faces(fi_name).first() else { return Ok(()) };
    let face = body.shape.sub_shape(ShapeType::Face, fi)?;
    // A template built over the face's own parameters (a displacement map's): the face's edges carried onto it, no
    // intersection with it (the user's 512 x 512 map); its faces in place, so their names stay.
    let one = if template.shape_type() == ShapeType::Face { Some(template.clone()) } else { template.faces().into_iter().next().filter(|_| template.count(ShapeType::Face) == 1) };
    let mapped = one.filter(|t| matches!(t.face_surface(), Ok(k::Surface::BSpline { .. }))).map(|t| k::replace_face_mapped(&body.shape, &face, &t));
    if let Some(Ok(shape)) = mapped
        && shape.count(ShapeType::Solid) == 1
        && shape.count(ShapeType::Face) == body.shape.count(ShapeType::Face)
    {
        let names = body.faces.clone();
        ev.replace_body(bi, shape, names);
        return Ok(());
    }
    // (Stopped, by a cancel or the deadline: not tried again by slabs.)
    if k::thread_cancelled() {
        return err("cancelled");
    }
    // The template's offsets from the face along its normal, over the face.
    let [u0, u1, v0, v1] = face.uv_bounds()?;
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    let tf = template_faces(template);
    for i in 0..=8 {
        for j in 0..=8 {
            let (u, v) = (u0 + (u1 - u0) * i as f64 / 8.0, v0 + (v1 - v0) * j as f64 / 8.0);
            let p = face.point_at_uv(u, v)?;
            let (Ok(n), Some((q, _))) = (face.normal_at_uv(u, v).or_else(|_| face.normal_at_point(p)), nearest_on_faces(&tf, p)) else { continue };
            let d = (q - p).dot(n);
            lo = lo.min(d);
            hi = hi.max(d);
        }
    }
    // A curved face, a template on both sides of it (a displacement map's black and white) or a dense one (its prism
    // up to it ran for minutes): by slabs.
    let dense = template.faces().iter().any(|f| matches!(f.face_surface(), Ok(k::Surface::BSpline { nb_u_poles, nb_v_poles, .. }) if nb_u_poles * nb_v_poles >= 4096));
    if !face.is_planar() || (lo < -1e-9 && hi > 1e-9) || dense {
        return replace_by_slabs(ev, bi, fi_name, &face, template, sense, (lo, hi));
    }
    let c = face.centroid()?;
    let n = face.normal_at_point(c)?;
    let Some((q, _)) = nearest_on(template, c) else { return err(REPLACE_FAILED) };
    let s = (q - c).dot(n);
    if s.abs() < 1e-9 {
        return Ok(());
    }
    // The fillets round the face rolled again against the template (live: c2-replace-face-exercise's pocket floor,
    // its r 12.7 mm fillets to the walls and corners rolled at the new floor).
    let blends = super::detail_a::blends_to_reapply(&body.shape, &body.faces, &[fi], false)?;
    if !blends.is_empty() {
        return super::detail_a::reblend(ev, bi, &[fi], &blends, REPLACE_FAILED, |shape, fs| replace_by_prism(shape, fs, template));
    }
    let dir = if s > 0.0 { n } else { -n };
    let plain = k::extrude_up_to(&face, dir, template, 0.0).map_err(kerr("Surface to replace with needs to extend size of faces."))?.shape;
    let prism = prism_in_walls(&body.shape, fi, &face, dir, &plain, template).unwrap_or(plain);
    let tool_names: Vec<Name> = (0..prism.count(ShapeType::Face) as u32).map(|i| Arc::new(TopoName::face(feature, Role::Generated(Arc::new(TopoName::Split { parent: fi_name.clone(), by: feature, ordinal: i as u16 }))))).collect();
    let tool = crate::regen::eval::NamedShape::new(prism, tool_names);
    let op = if s > 0.0 { k::BooleanOp::Fuse } else { k::BooleanOp::Cut };
    let res = k::boolean(op, std::slice::from_ref(&body.shape), std::slice::from_ref(&tool.shape), &k::BooleanOptions::default())?;
    let names = ev.name_result(&[&body.shape_names(), &tool.names], &res.history, &res.shape, &BTreeMap::new(), None);
    let un = k::unify_same_domain(&res.shape)?;
    let rn = crate::regen::eval::names_for(&res.shape, names);
    let names = ev.name_result(&[&rn], &un.history, &un.shape, &BTreeMap::new(), None);
    if un.shape.count(ShapeType::Solid) == 0 {
        return err("Could not replace faces as requested.");
    }
    ev.replace_body(bi, un.shape, names);
    Ok(())
}
