//! Draft (neutral plane), Face blend (rolling-ball blend of adjacent face
//! sets), Modify fillet (change radius / remove) and Body draft
//! (unsupported).

use super::helpers_a::*;
use crate::naming::Name;
use crate::reference::{Role, TopoName};
use crate::regen::context::Body;
use crate::regen::eval::{EvalCtx, FResult, err};
use glam::DVec3;
use noshape_kernel as k;
use noshape_kernel::{Shape, ShapeType};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

fn blend_role(n: &Name) -> Role {
    Role::Blend(n.clone())
}

/// Unit normals of the two faces of an edge at its midpoint.
pub(super) fn edge_normals(shape: &Shape, faces: &[Shape], edge_faces: &[Vec<u32>], ei: usize) -> Option<(DVec3, DVec3)> {
    let e = shape.sub_shape(ShapeType::Edge, ei).ok()?;
    let m = edge_mid(&e)?;
    let fs = edge_faces.get(ei)?;
    if fs.len() != 2 {
        return None;
    }
    let a = face_normal_near(faces.get(fs[0] as usize)?, m)?.1;
    let b = face_normal_near(faces.get(fs[1] as usize)?, m)?.1;
    Some((a.normalize(), b.normalize()))
}

/// Whether edge `ei`'s two faces meet tangentially all along it, not only at its middle: their normals at its middle
/// and at 8 more points along it.
pub(super) fn smooth_all_along(shape: &Shape, faces: &[Shape], edge_faces: &[Vec<u32>], ei: usize) -> bool {
    if !edge_normals(shape, faces, edge_faces, ei).is_some_and(|(a, b)| a.dot(b) > 1.0 - 1e-9) {
        return false;
    }
    let (Ok(e), Some([fa, fb])) = (shape.sub_shape(ShapeType::Edge, ei), edge_faces.get(ei).map(|fs| fs.as_slice())) else { return false };
    let (Ok(i), Some(fa), Some(fb)) = (e.edge_info(), faces.get(*fa as usize), faces.get(*fb as usize)) else { return false };
    [1, 2, 3, 4, 6, 7, 8, 9].iter().all(|&k| {
        let Ok(p) = e.point_at(i.first_param + (i.last_param - i.first_param) * k as f64 / 10.0) else { return false };
        let (Some((_, a)), Some((_, b))) = (face_normal_near(fa, p), face_normal_near(fb, p)) else { return false };
        a.normalize().dot(b.normalize()) > 1.0 - 1e-6
    })
}

// ------------------------------------------------------------------ draft

/// Onshape's DRAFT_FAILED (draft.fs).
const DRAFT_FAILED: &str = "Selected faces could not be drafted.";

pub fn draft(ev: &mut EvalCtx) -> FResult<()> {
    if ev.is("draftFeatureType", "PARTING_LINE") {
        return parting_line_draft(ev);
    }
    let Some(np) = ev.query("neutralPlane").first() else { return crate::regen::eval::err_at(&["neutralPlane"], "Select a neutral plane.") };
    let Some(frame) = ev.resolve_plane(np) else { return crate::regen::eval::err_at(&["neutralPlane"], "Select a neutral plane.") };
    let refs = ev.query("draftFaces");
    if refs.is_empty() {
        return crate::regen::eval::err_at(&["draftFaces"], "Select faces to draft.");
    }
    let angle = ev.angle("angle")?;
    // Live L3: a 0° draft succeeds and changes nothing.
    if angle.abs() < 1e-12 {
        return Ok(());
    }
    let pull = if ev.bool("pullDirection") { -frame.normal } else { frame.normal };
    let neutral = k::Plane::new(frame.origin, pull, frame.x);
    let groups = by_body(ev.resolve_faces(refs));
    if groups.is_empty() {
        return crate::regen::eval::err_at(&["draftFaces"], "Select faces to draft.");
    }
    let (refillet, tangent) = (ev.bool("reFillet"), ev.bool("tangentPropagation"));
    draft_faces(ev, groups, pull, &neutral, angle, refillet, tangent)
}

/// A neutral plane draft of each body's `faces` (by body, as [`by_body`] groups them): the Draft feature's and
/// FeatureScript's opDraft (Parasolid's draft under both in live).
pub fn draft_faces(ev: &mut EvalCtx, groups: BTreeMap<usize, Vec<usize>>, pull: DVec3, neutral: &k::Plane, angle: f64, refillet: bool, tangent: bool) -> FResult<()> {
    for (bi, faces) in groups.into_iter().rev() {
        let body = ev.ctx.bodies[bi].clone();
        let faces = if tangent {
            propagate_tangent_faces(&body.shape, &faces, pull, angle)
        } else if !refillet {
            // Without Reapply, steep fillets beside the drafted faces are
            // drafted with them, into cones (live N4: R5 vertical fillets,
            // the 4 sides drafted 5° without propagation, 50984.27 mm³).
            let all = propagate_tangent_faces(&body.shape, &faces, pull, angle);
            let shapes = body.shape.faces();
            let ef = body.shape.edge_faces()?;
            all.into_iter().filter(|f| faces.contains(f) || fillet_radius(&body.shape, &shapes, &body.faces, &ef, *f).is_some()).collect()
        } else {
            faces
        };
        // A plane square to the pull (parallel to the neutral plane) has no hinge: OCCT's draft fails on it and so
        // does the wedge fallback. Known before the fillets around it are taken off (draft-hang's Draft 7: 2 s of
        // Defeaturing, then the same error).
        let shapes_all = body.shape.faces();
        if faces.iter().any(|&f| shapes_all.get(f).and_then(|s| s.face_plane().ok().flatten()).is_some_and(|p| p.normal.normalize().dot(pull.normalize()).abs() >= 1.0 - 1e-12)) {
            return Err(fe(DRAFT_FAILED));
        }
        // Fillets touching the drafted faces are rolled again afterwards, like
        // Parasolid: with Reapply fillet, also the drafted fillets themselves
        // (removed, their neighbours drafted, then re-filleted); without, the
        // drafted fillets become cones and only the fillets beside them are
        // rebuilt (Onshape D3: 7335.59 / 7353.62 mm³).
        // Where they can't be rolled again (a fillet that only ends on a drafted face of a shelled box: the std
        // harness), the faces are drafted with the fillets as they are.
        let blends = blends_to_reapply(&body.shape, &body.faces, &faces, refillet)?;
        if !blends.is_empty() && draft_reblend(ev, bi, &faces, &blends, pull, neutral, angle).is_ok() {
            continue;
        }
        let shapes: Vec<Shape> = faces.iter().filter_map(|f| body.shape.sub_shape(ShapeType::Face, *f).ok()).collect();
        let res = draft_robust(&body.shape, &shapes, pull, neutral, angle).map_err(|_| fe(DRAFT_FAILED))?;
        let names = body.shape_names();
        let face_names = ev.name_result(&[&names], &res.history, &res.shape, &BTreeMap::new(), None);
        ev.replace_body(bi, res.shape, face_names);
    }
    Ok(())
}

/// OCCT's draft, or the boolean construction where it fails or builds an
/// invalid solid (drafted fillets that vanish, e.g. R3 at 30° over 10 mm).
pub(super) fn draft_robust(shape: &Shape, faces: &[Shape], pull: DVec3, neutral: &k::Plane, angle: f64) -> k::Result<k::OpResult> {
    match k::draft(shape, faces, pull, neutral, angle) {
        Ok(r) if valid_where_drafted(shape, faces, &r) => Ok(r),
        first => k::draft_wedges(shape, faces, pull, neutral, angle).map_err(|e| match first {
            Ok(_) => e,
            Err(f) => f,
        }),
    }
}

/// Whether a draft's result is valid where the draft changed it: the drafted faces and their neighbours (OCCT's draft
/// keeps the topology; the whole part checked again took 7.5 ms a draft in cf-circular-pattern's 14 patterned drafts).
fn valid_where_drafted(shape: &Shape, faces: &[Shape], r: &k::OpResult) -> bool {
    let drafted: Vec<u32> = faces.iter().filter_map(|f| shape.index_of(f, ShapeType::Face)).flat_map(|i| r.history.modified(0, ShapeType::Face, i as u32)).collect();
    if drafted.is_empty() {
        return r.shape.is_valid();
    }
    r.shape.faces_valid(&drafted)
}

/// A fillet face of `shape`: a blend (by name) on a cylinder, torus or sphere
/// that is tangent to a neighbour. Returns its radius.
fn fillet_radius(shape: &Shape, faces: &[Shape], names: &[Name], ef: &[Vec<u32>], f: usize) -> Option<f64> {
    if !matches!(&*names[f], TopoName::Face { role: Role::Blend(_), .. }) {
        return None;
    }
    let r = match faces[f].face_surface().ok()? {
        k::Surface::Cylinder { radius, .. } => radius,
        k::Surface::Torus { minor_radius, .. } => minor_radius,
        k::Surface::Sphere { radius, .. } => radius,
        _ => return None,
    };
    let tangent = ef.iter().enumerate().any(|(ei, fs)| fs.len() == 2 && fs.contains(&(f as u32)) && edge_normals(shape, faces, ef, ei).is_some_and(|(a, b)| a.dot(b) > 0.999));
    tangent.then_some(r)
}

/// A blend for Reapply fillet (Parasolid recognises them from the
/// geometry, so an imported part's fillets count too): a fillet by name, or
/// a cylinder, torus or sphere tangent to two faces of other surfaces.
/// Returns its radius.
fn blend_radius(shape: &Shape, faces: &[Shape], names: &[Name], ef: &[Vec<u32>], f: usize) -> Option<f64> {
    if let Some(r) = fillet_radius(shape, faces, names, ef, f) {
        return Some(r);
    }
    let surf = faces[f].face_surface().ok()?;
    let (r, axis) = match surf {
        k::Surface::Cylinder { radius, axis, .. } => (radius, Some(axis)),
        k::Surface::Torus { minor_radius, .. } => (minor_radius, None),
        k::Surface::Sphere { radius, .. } => (radius, None),
        _ => return None,
    };
    // A cylinder rolls along its supports: it touches them along lines down its axis, not round it (c2-impeller-loft's
    // Stevenrohr tube, meeting the housing smoothly round its ends, was taken for a 29.5 mm fillet: Move face 1's
    // Reapply fillet spent 6.6 s deleting it and failed).
    let along = |ei: usize| axis.is_none_or(|a| shape.sub_shape(ShapeType::Edge, ei).ok().and_then(|e| e.edge_curve().ok()).is_some_and(|c| matches!(c, k::Curve::Line { direction, .. } if direction.normalize().cross(a.normalize()).length() < 1e-6)));
    let mut tangent: Vec<u32> = Vec::new();
    for (ei, fs) in ef.iter().enumerate() {
        if fs.len() != 2 || !fs.contains(&(f as u32)) {
            continue;
        }
        let other = if fs[0] as usize == f { fs[1] } else { fs[0] };
        if tangent.contains(&other) || faces[other as usize].face_surface().is_ok_and(|o| o == surf) || !along(ei) {
            continue;
        }
        if edge_normals(shape, faces, ef, ei).is_some_and(|(a, b)| a.dot(b) > 0.999) {
            tangent.push(other);
        }
    }
    (tangent.len() >= 2).then_some(r)
}

/// A corner patch between fillets (a vertex blend): a curved face smooth
/// along every edge it shares (its degenerate and seam edges aside).
fn corner_patch(shape: &Shape, faces: &[Shape], ef: &[Vec<u32>], f: usize) -> bool {
    if faces[f].is_planar() {
        return false;
    }
    let shared: Vec<usize> = ef.iter().enumerate().filter(|(_, fs)| fs.len() == 2 && fs[0] != fs[1] && fs.contains(&(f as u32))).map(|(ei, _)| ei).collect();
    shared.len() >= 3 && shared.iter().all(|&ei| edge_normals(shape, faces, ef, ei).is_some_and(|(a, b)| a.dot(b) > 0.999))
}

/// Fillets to remove and roll again around a draft (see `draft`): blends
/// beside the drafted faces (and, with Reapply fillet, those among them),
/// plus blends touching those (corner patches).
pub(super) fn blends_to_reapply(shape: &Shape, names: &[Name], drafted: &[usize], refillet: bool) -> FResult<Vec<usize>> {
    let faces = shape.faces();
    let ef = shape.edge_faces()?;
    // Corner patches go with the fillets they join (rolled again with them). Worked out only for the faces asked
    // about (every face of an involute gear's half: 0.24 s).
    let mut known: Vec<Option<bool>> = vec![None; faces.len()];
    let mut is_blend = |f: usize| *known[f].get_or_insert_with(|| blend_radius(shape, &faces, names, &ef, f).is_some() || corner_patch(shape, &faces, &ef, f));
    let drafted: BTreeSet<usize> = drafted.iter().copied().collect();
    let may_join = |f: usize| refillet || !drafted.contains(&f);
    let mut set: BTreeSet<usize> = BTreeSet::new();
    for fs in &ef {
        if fs.len() != 2 {
            continue;
        }
        let (a, b) = (fs[0] as usize, fs[1] as usize);
        for (x, y) in [(a, b), (b, a)] {
            if !drafted.contains(&x) {
                continue;
            }
            let x_blend = refillet && is_blend(x);
            if !x_blend && may_join(y) && is_blend(y) {
                set.insert(y);
            }
            if x_blend {
                set.insert(x);
            }
        }
    }
    // A larger cylinder a removed one rolls along (touching it down their axes) is its support, not another blend
    // (asm-scissor-lift Studio 9cbb0e's Move face 2: an r 5 round's r 76.77 arc wall went too, the round had no
    // supports left and the Move face failed).
    let radius = |f: usize| match faces[f].face_surface() {
        Ok(k::Surface::Cylinder { radius, .. }) => Some(radius),
        _ => None,
    };
    let support = |ei: usize, from: usize, to: usize| {
        let line = shape.sub_shape(ShapeType::Edge, ei).ok().and_then(|e| e.edge_curve().ok()).is_some_and(|c| matches!(c, k::Curve::Line { .. }));
        line && radius(from).zip(radius(to)).is_some_and(|(r0, r1)| r1 > r0 * (1.0 + 1e-6))
    };
    // Blends touching removed blends (corner patches between two fillets).
    loop {
        let before = set.len();
        for (ei, fs) in ef.iter().enumerate() {
            if fs.len() == 2 {
                let (a, b) = (fs[0] as usize, fs[1] as usize);
                if set.contains(&a) && !set.contains(&b) && may_join(b) && !support(ei, a, b) && is_blend(b) {
                    set.insert(b);
                }
                if set.contains(&b) && !set.contains(&a) && may_join(a) && !support(ei, b, a) && is_blend(a) {
                    set.insert(a);
                }
            }
        }
        if set.len() == before {
            break;
        }
    }
    Ok(set.into_iter().collect())
}

/// Whether one of `faces` runs smoothly into one of `blends`.
pub(super) fn smooth_beside(shape: &Shape, faces: &[usize], blends: &[usize]) -> FResult<bool> {
    let ef = shape.edge_faces()?;
    let all = shape.faces();
    let between = |fs: &[u32], x: &[usize], y: &[usize]| x.contains(&(fs[0] as usize)) && y.contains(&(fs[1] as usize));
    Ok((0..ef.len()).any(|ei| {
        let fs = &ef[ei];
        fs.len() == 2 && (between(fs, faces, blends) || between(fs, blends, faces)) && edge_normals(shape, &all, &ef, ei).is_none_or(|(a, b)| a.dot(b) > 0.999)
    }))
}

/// Draft with fillets rolled again (see [`reblend`]).
fn draft_reblend(ev: &mut EvalCtx, bi: usize, drafted: &[usize], blends: &[usize], pull: DVec3, neutral: &k::Plane, angle: f64) -> FResult<()> {
    reblend(ev, bi, drafted, blends, DRAFT_FAILED, &Removals::default(), |shape, faces| draft_robust(shape, faces, pull, neutral, angle))
}

/// The faces each of `blends` rolls on (its smooth neighbours that stay), its radius and its name.
fn supports(body: &Body, faces: &[Shape], ef: &[Vec<u32>], blends: &[usize]) -> Vec<(usize, usize, f64, Name)> {
    let mut supports: Vec<(usize, usize, f64, Name)> = Vec::new();
    for &bf in blends {
        let Some(r) = blend_radius(&body.shape, faces, &body.faces, ef, bf) else { continue };
        let mut tangent: Vec<usize> = Vec::new();
        for (ei, fs) in ef.iter().enumerate() {
            if fs.len() != 2 || !fs.contains(&(bf as u32)) {
                continue;
            }
            let other = if fs[0] as usize == bf { fs[1] as usize } else { fs[0] as usize };
            if blends.contains(&other) || tangent.contains(&other) {
                continue;
            }
            if edge_normals(&body.shape, faces, ef, ei).is_some_and(|(a, b)| a.dot(b) > 0.999) {
                tangent.push(other);
            }
        }
        if let [a, b] = tangent[..] {
            supports.push((a, b, r, body.faces[bf].clone()));
        }
    }
    supports
}

/// Whether [`reblend`] removes `blends` of `body`: one of them can be rolled again.
pub(super) fn rolls_again(body: &Body, blends: &[usize]) -> bool {
    body.shape.edge_faces().is_ok_and(|ef| !supports(body, &body.shape.faces(), &ef, blends).is_empty())
}

/// Fillets removed so far from bodies' shapes (their face numbers): a feature that tries twice removes each once
/// (asm-scissor-lift Studio 404ddb's Move face 2: 10 s a removal).
#[derive(Default)]
pub(super) struct Removals(RefCell<Vec<Removal>>);

type Removal = (Shape, Vec<usize>, k::Result<k::OpResult>);

impl Removals {
    fn remove(&self, shape: &Shape, faces: &[usize]) -> k::Result<k::OpResult> {
        if let Some((_, _, done)) = self.0.borrow().iter().find(|(s, f, _)| f == faces && s.is_equal(shape)) {
            return done.clone();
        }
        let done = Self::run(shape, faces);
        self.0.borrow_mut().push((shape.clone(), faces.to_vec(), done.clone()));
        done
    }

    /// Several bodies' removals ahead of their [`reblend`], at once, each on its own thread.
    pub(super) fn remove_ahead(&self, of: Vec<(Shape, Vec<usize>)>) {
        use rayon::prelude::*;
        if of.len() < 2 {
            return;
        }
        let (legacy, stop) = (k::kernel_legacy(), k::stop_state());
        let one = |(shape, faces): (Shape, Vec<usize>)| {
            let done = k::with_stop_state(stop, || k::with_kernel_legacy(legacy.clone(), || Self::run(&shape, &faces)));
            (shape, faces, done)
        };
        let done: Vec<Removal> = of.into_par_iter().map(one).collect();
        self.0.borrow_mut().extend(done);
    }

    fn run(shape: &Shape, faces: &[usize]) -> k::Result<k::OpResult> {
        let all = shape.faces();
        k::delete_faces(shape, &faces.iter().map(|f| all[*f].clone()).collect::<Vec<_>>())
    }
}

/// An operation on some faces with fillets rolled again (Parasolid's
/// re-fillet): remove `blends`, apply `op` to the remaining `modified`
/// faces, fillet the edges between each removed fillet's two support faces
/// again (one operation, original radii); the new fillet faces keep the old
/// names. Failures read `failed`.
pub(super) fn reblend(ev: &mut EvalCtx, bi: usize, modified: &[usize], blends: &[usize], failed: &str, removals: &Removals, op: impl Fn(&Shape, &[Shape]) -> k::Result<k::OpResult>) -> FResult<()> {
    let drafted = modified;
    let body = ev.ctx.bodies[bi].clone();
    let faces = body.shape.faces();
    let ef = body.shape.edge_faces()?;
    let removed: BTreeSet<usize> = blends.iter().copied().collect();
    let supports = supports(&body, &faces, &ef, blends);
    // (None to roll again (a threaded screw's head cone beside the moved faces, tangent to neither neighbour): the
    // operation alone, nothing deleted (OCCT's defeaturing of it took 0.3-0.5 s).)
    if supports.is_empty() {
        let shapes: Vec<Shape> = drafted.iter().filter(|f| !removed.contains(f)).map(|&f| faces[f].clone()).collect();
        let res = op(&body.shape, &shapes).map_err(|_| fe(failed))?;
        let names = ev.name_result(&[&body.shape_names()], &res.history, &res.shape, &BTreeMap::new(), None);
        ev.replace_body(bi, res.shape, names);
        return Ok(());
    }
    let res = removals.remove(&body.shape, blends).map_err(|_| fe(failed))?;
    let n1 = crate::regen::eval::names_for(&res.shape, ev.name_result(&[&body.shape_names()], &res.history, &res.shape, &BTreeMap::new(), None));
    // A face's images through an operation: its history, else (a face the
    // operation left alone has no record) the face of the result through a
    // point of it, facing the same way.
    fn image(hist: &k::History, from: &Shape, to: &Shape, f: u32) -> Vec<u32> {
        let m = hist.modified(0, ShapeType::Face, f);
        if !m.is_empty() {
            return m;
        }
        // Some operations (a face offset) record a moved face as generated.
        let g: Vec<u32> = hist.generated(0, ShapeType::Face, f).into_iter().filter(|(k, _)| *k == ShapeType::Face).map(|(_, i)| i).collect();
        if !g.is_empty() {
            return g;
        }
        let Ok(face) = from.sub_shape(ShapeType::Face, f as usize) else { return Vec::new() };
        let Some(p) = point_on_face(&face) else { return Vec::new() };
        let Ok(n) = face.normal_at_point(p) else { return Vec::new() };
        to.faces()
            .iter()
            .enumerate()
            .filter(|(_, g)| g.project_point(p).is_ok_and(|q| q.distance < 1e-7) && g.normal_at_point(p).is_ok_and(|m| m.dot(n) > 1.0 - 1e-6))
            .map(|(i, _)| i as u32)
            .collect()
    }
    let img1 = |f: usize| -> Vec<u32> { image(&res.history, &body.shape, &res.shape, f as u32) };
    let to_draft: Vec<u32> = drafted.iter().filter(|f| !removed.contains(f)).flat_map(|&f| img1(f)).collect();
    let shapes: Vec<Shape> = to_draft.iter().filter_map(|&f| res.shape.sub_shape(ShapeType::Face, f as usize).ok()).collect();
    let res2 = op(&res.shape, &shapes).map_err(|_| fe(failed))?;
    let n2 = crate::regen::eval::names_for(&res2.shape, ev.name_result(&[&n1], &res2.history, &res2.shape, &BTreeMap::new(), None));
    let img = |f: usize| -> Vec<u32> { img1(f).into_iter().flat_map(|g| image(&res2.history, &res.shape, &res2.shape, g)).collect() };
    let ef2 = res2.shape.edge_faces()?;
    let mut edges: Vec<usize> = Vec::new();
    let mut radii: Vec<f64> = Vec::new();
    let mut keep_name: Vec<(usize, Name)> = Vec::new();
    for (a, b, r, old) in &supports {
        let (ia, ib) = (img(*a), img(*b));
        for (ei, fs) in ef2.iter().enumerate() {
            if fs.len() == 2 && ((ia.contains(&fs[0]) && ib.contains(&fs[1])) || (ia.contains(&fs[1]) && ib.contains(&fs[0]))) && !edges.contains(&ei) {
                edges.push(ei);
                radii.push(*r);
                keep_name.push((ei, old.clone()));
            }
        }
    }
    if edges.is_empty() {
        let names = ev.name_result(&[&n1], &res2.history, &res2.shape, &BTreeMap::new(), None);
        ev.replace_body(bi, res2.shape, names);
        return Ok(());
    }
    // Curved edges first: OCCT's corner of three equal fillets came out a patch, not live's sphere, where the free-form
    // fillet (a drafted wall's along a cylinder floor) was the second of the three added (c2-replace-face-exercise's
    // Replace face 1: one or two of its pocket's four corners, +19 mm³).
    let mut edges: Vec<(Shape, f64)> = edges.iter().zip(&radii).filter_map(|(e, r)| res2.shape.sub_shape(ShapeType::Edge, *e).ok().map(|s| (s, *r))).collect();
    edges.sort_by_key(|(e, _)| matches!(e.edge_curve(), Ok(k::Curve::Line { .. })));
    let (shapes, radii): (Vec<Shape>, Vec<f64>) = edges.into_iter().unzip();
    let res3 = k::fillet_checked(&res2.shape, &shapes, &radii).map_err(|_| fe(failed))?;
    let mut names3 = ev.name_result(&[&n2], &res3.history, &res3.shape, &BTreeMap::new(), Some(&blend_role));
    let map: BTreeMap<Name, Name> = keep_name.into_iter().filter_map(|(ei, old)| n2.edges.get(ei).map(|en| (Arc::new(TopoName::face(ev.feature, Role::Blend(en.clone()))), old))).collect();
    for n in names3.iter_mut() {
        if let Some(old) = map.get(n) {
            *n = old.clone();
        }
    }
    let names3 = dedup_names(ev, names3);
    ev.replace_body(bi, res3.shape, names3);
    Ok(())
}

/// Parting line draft: the faces next to the parting edges on the drafted
/// side(s) are tapered about the parting line (draft.fs, each part on its
/// own). Edges in one plane perpendicular to the pull hinge about that
/// plane; a straight edge elsewhere (a stepped or sloped parting line)
/// hinges its faces about the plane through it closest to perpendicular to
/// the pull.
fn parting_line_draft(ev: &mut EvalCtx) -> FResult<()> {
    let no_pull = || crate::regen::eval::err_at(&["pullDirectionEntity"], "Select pull direction.");
    let Some(pr) = ev.query("pullDirectionEntity").first() else { return no_pull() };
    let Some(pull) = ev.resolve_direction(pr) else { return no_pull() };
    // Live L1/L2: the sides are taken from the pull direction as picked;
    // each side's Opposite direction only flips that side's taper.
    let pull = pull.normalize();
    let edges = ev.resolve_edges(ev.query("partingEdges"));
    if edges.is_empty() {
        return crate::regen::eval::err_at(&["partingEdges"], "Select parting edges.");
    }
    // draft.fs: an edge running along the pull can't part the faces.
    for &(bi, ei) in &edges {
        let e = ev.ctx.bodies[bi].shape.sub_shape(ShapeType::Edge, ei)?;
        let info = e.edge_info()?;
        let t = e.tangent_at((info.first_param + info.last_param) * 0.5)?.normalize_or_zero();
        if t.cross(pull).length() < 1e-9 {
            return crate::regen::eval::err_at(&["partingEdges"], "Parting edge cannot be parallel to pull direction.");
        }
    }
    let mut bodies: Vec<usize> = edges.iter().map(|e| e.0).collect();
    bodies.sort_unstable();
    bodies.dedup();
    let mut drafted = false;
    for bi in bodies {
        let mine: Vec<usize> = edges.iter().filter(|e| e.0 == bi).map(|e| e.1).collect();
        drafted |= parting_line_draft_body(ev, bi, &mine, pull)?;
    }
    if !drafted {
        return err(DRAFT_FAILED);
    }
    Ok(())
}

/// [`parting_line_draft`] on one part. False when nothing was drafted.
fn parting_line_draft_body(ev: &mut EvalCtx, bi: usize, edges: &[usize], pull: DVec3) -> FResult<bool> {
    let body = ev.ctx.bodies[bi].clone();
    // Hinge planes (origin, normal), each with its edges; curved edges off
    // such a plane are drafted about the curve itself.
    let mut planes: Vec<(DVec3, DVec3, Vec<usize>)> = Vec::new();
    let mut curved: Vec<usize> = Vec::new();
    for &ei in edges {
        let e = body.shape.sub_shape(ShapeType::Edge, ei)?;
        let info = e.edge_info()?;
        let pts: Vec<DVec3> = (0..=4).map(|t| e.point_at(info.first_param + (info.last_param - info.first_param) * t as f64 / 4.0)).collect::<k::Result<_>>()?;
        let level = pts.iter().all(|p| (p - pts[0]).dot(pull).abs() < 1e-7);
        let (origin, normal) = if level {
            (pts[0], pull)
        } else if let Ok(k::Curve::Line { direction, .. }) = e.edge_curve() {
            let d = direction.normalize();
            (pts[0], (pull - d * pull.dot(d)).normalize())
        } else {
            curved.push(ei);
            continue;
        };
        match planes.iter_mut().find(|(o, n, _)| n.dot(normal) > 1.0 - 1e-9 && (origin - *o).dot(*n).abs() < 1e-7) {
            Some(pl) => pl.2.push(ei),
            None => planes.push((origin, normal, vec![ei])),
        }
    }
    let ef = body.shape.edge_faces()?;
    let faces = body.shape.faces();
    // A positive angle narrows the part along the pull. One sided: the pull
    // side narrows away from the parting line. Two sided (live L1): the
    // first angle is the side opposite the pull, the second the pull side,
    // and by default both narrow toward the parting line.
    let s1 = if ev.bool("pullDirection") { -1.0 } else { 1.0 };
    let angle = ev.angle("angle")? * s1;
    let second = if ev.is("partingLineSides", "TWO_SIDED") { ev.angle("secondAngle")? * if ev.bool("secondPullDirection") { -1.0 } else { 1.0 } } else { 0.0 };
    let sides = ev.enum_("partingLineSides").to_string();
    let along = ev.bool("alongPull");
    let orig = body.faces.clone();
    let mut drafted = false;
    let mut done: Vec<usize> = Vec::new();
    for (origin, normal, group) in planes {
        let (mut above, mut below): (Vec<usize>, Vec<usize>) = (Vec::new(), Vec::new());
        for &ei in &group {
            for &f in ef.get(ei).map(|v| v.as_slice()).unwrap_or(&[]) {
                let f = f as usize;
                if done.contains(&f) {
                    continue;
                }
                let Some(p) = point_on_face(&faces[f]) else { continue };
                let Some((_, n)) = face_normal_near(&faces[f], p) else { continue };
                if n.normalize().dot(pull).abs() > 1.0 - 1e-9 {
                    continue; // faces perpendicular to the pull are not drafted
                }
                let list = if (p - origin).dot(normal) >= 0.0 { &mut above } else { &mut below };
                if !list.contains(&f) {
                    list.push(f);
                }
            }
        }
        done.extend(above.iter().chain(&below).copied());
        let sets: Vec<(Vec<usize>, f64)> = match sides.as_str() {
            "SYMMETRIC" => vec![(below, angle), (above, -angle)],
            "TWO_SIDED" => vec![(below, angle), (above, second)],
            _ => {
                if along { vec![(above, angle)] } else { vec![(below, angle)] }
            }
        };
        for (set, ang) in sets {
            if set.is_empty() || ang.abs() < 1e-12 {
                continue;
            }
            let body = ev.ctx.bodies[bi].clone();
            // Faces by name (indices change after the first draft).
            let names: Vec<Name> = set.iter().filter_map(|&f| orig.get(f).cloned()).collect();
            let idx: Vec<usize> = names.iter().flat_map(|n| body.find_faces(n)).collect();
            let shapes: Vec<Shape> = idx.iter().filter_map(|f| body.shape.sub_shape(ShapeType::Face, *f).ok()).collect();
            let neutral = k::Plane::new(origin, normal, if normal.cross(DVec3::X).length() > 0.1 { DVec3::X } else { DVec3::Y });
            let res = k::draft(&body.shape, &shapes, pull, &neutral, ang).map_err(|_| fe(DRAFT_FAILED))?;
            let face_names = ev.name_result(&[&body.shape_names()], &res.history, &res.shape, &BTreeMap::new(), None);
            drafted = true;
            ev.replace_body(bi, res.shape, face_names);
        }
    }
    if !curved.is_empty() {
        drafted |= curved_parting_draft(ev, bi, &curved, &done, &orig, pull, (angle, second, sides.as_str(), along))?;
    }
    Ok(drafted)
}

/// Parting-line draft about curved parting edges (a sloped ellipse, a
/// saddle): each face beside them is replaced by the ruled surface leaving
/// the curve at the draft angle to the pull (`k::draft_parting_curve`).
/// Sides and angles as for a hinge plane, the faces above the curve along
/// the pull being "above".
fn curved_parting_draft(ev: &mut EvalCtx, bi: usize, edges: &[usize], done: &[usize], orig: &[Name], pull: DVec3, (angle, second, sides, along): (f64, f64, &str, bool)) -> FResult<bool> {
    let body = ev.ctx.bodies[bi].clone();
    let ef = body.shape.edge_faces()?;
    let faces = body.shape.faces();
    let edge_names: Vec<Name> = edges.iter().filter_map(|&e| body.edges.get(e).cloned()).collect();
    let (mut above, mut below): (Vec<usize>, Vec<usize>) = (Vec::new(), Vec::new());
    for &ei in edges {
        let e = body.shape.sub_shape(ShapeType::Edge, ei)?;
        let info = e.edge_info()?;
        let mid = e.point_at((info.first_param + info.last_param) * 0.5)?;
        for &f in ef.get(ei).map(|v| v.as_slice()).unwrap_or(&[]) {
            let f = f as usize;
            if done.contains(&f) || above.contains(&f) || below.contains(&f) {
                continue;
            }
            let Some(p) = point_on_face(&faces[f]) else { continue };
            let Some((_, n)) = face_normal_near(&faces[f], p) else { continue };
            if n.normalize().dot(pull).abs() > 1.0 - 1e-9 {
                continue;
            }
            if (p - mid).dot(pull) >= 0.0 { above.push(f) } else { below.push(f) }
        }
    }
    // (faces, OCCT-convention angle, above): as `parting_line_draft_body`.
    let sets: Vec<(Vec<usize>, f64, bool)> = match sides {
        "SYMMETRIC" => vec![(below, angle, false), (above, -angle, true)],
        "TWO_SIDED" => vec![(below, angle, false), (above, second, true)],
        _ => {
            if along { vec![(above, angle, true)] } else { vec![(below, angle, false)] }
        }
    };
    // All sides at once (a drafted side renames the edges the other needs).
    // OCCT's angle leans the faces above the hinge into the material when
    // positive, those below when negative; ours always into it.
    let body = ev.ctx.bodies[bi].clone();
    let (mut shapes, mut angles) = (Vec::new(), Vec::new());
    for (set, ang, is_above) in sets {
        if ang.abs() < 1e-12 {
            continue;
        }
        for name in set.iter().filter_map(|&f| orig.get(f)) {
            for f in body.find_faces(name) {
                shapes.push(body.shape.sub_shape(ShapeType::Face, f)?);
                angles.push(if is_above { ang } else { -ang });
            }
        }
    }
    if shapes.is_empty() {
        return Ok(false);
    }
    let parting: Vec<Shape> = edge_names.iter().flat_map(|n| body.find_edges(n)).filter_map(|e| body.shape.sub_shape(ShapeType::Edge, e).ok()).collect();
    let res = k::draft_parting_curve(&body.shape, &shapes, &parting, pull, &angles).map_err(|_| fe(DRAFT_FAILED))?;
    let face_names = ev.name_result(&[&body.shape_names()], &res.history, &res.shape, &BTreeMap::new(), None);
    ev.replace_body(bi, res.shape, face_names);
    Ok(true)
}

/// Add faces tangent-connected to the selection that are steeper than the
/// draft angle (Onshape tangent propagation).
fn propagate_tangent_faces(shape: &Shape, seed: &[usize], pull: DVec3, angle: f64) -> Vec<usize> {
    let faces = shape.faces();
    let Ok(ef) = shape.edge_faces() else { return seed.to_vec() };
    let mut set: BTreeSet<usize> = seed.iter().copied().collect();
    let mut stack: Vec<usize> = seed.to_vec();
    let mut steep_known: Vec<Option<bool>> = vec![None; faces.len()];
    while let Some(f) = stack.pop() {
        for (ei, fs) in ef.iter().enumerate() {
            if fs.len() != 2 || !fs.contains(&(f as u32)) {
                continue;
            }
            let other = if fs[0] as usize == f { fs[1] as usize } else { fs[0] as usize };
            if set.contains(&other) {
                continue;
            }
            // Steep: the face normal is within `angle` of perpendicular to pull (asked once per face, before the
            // edge: a gear's caps meet its 150 drafted faces). A plane's normal is its surface's (no centroid to
            // integrate: cf-circular-pattern's 14 patterned drafts spent 90 ms on them).
            let steep = *steep_known[other].get_or_insert_with(|| {
                let normal = match faces[other].face_surface() {
                    Ok(k::Surface::Plane(p)) => Some(p.normal),
                    _ => point_on_face(&faces[other]).and_then(|p| face_normal_near(&faces[other], p)).map(|(_, n)| n),
                };
                normal.is_some_and(|n| n.normalize().dot(pull).abs() < angle.sin().max(1e-6) + 1e-9)
            });
            if !steep {
                continue;
            }
            let Some((a, b)) = edge_normals(shape, &faces, &ef, ei) else { continue };
            if a.dot(b) >= 0.9998 {
                set.insert(other);
                stack.push(other);
            }
        }
    }
    set.into_iter().collect()
}

// ------------------------------------------------------------------ face blend

/// A rolling ball of `radius` along a straight edge between two planar faces touches each face `radius / tan(θ/2)`
/// from the edge (θ the angle between them): past the far side of either face it touches no wall.
fn ball_overruns_walls(shape: &Shape, edges: &[usize], radius: f64) -> FResult<bool> {
    let edge_faces = shape.edge_faces()?;
    for &ei in edges {
        let Ok(k::Curve::Line { origin, direction }) = shape.sub_shape(ShapeType::Edge, ei)?.edge_curve() else { continue };
        let dir = direction.normalize();
        let Some([f1, f2]) = edge_faces.get(ei).and_then(|fs| <[u32; 2]>::try_from(fs.as_slice()).ok()) else { continue };
        let mut walls = Vec::new();
        for f in [f1, f2] {
            let face = shape.sub_shape(ShapeType::Face, f as usize)?;
            if face.face_plane()?.is_none() {
                return Ok(false);
            }
            let across = |p: DVec3| (p - origin) - dir * (p - origin).dot(dir);
            let far = face.vertices().iter().filter_map(|v| v.vertex_point().ok()).map(across).max_by(|a, b| a.length().total_cmp(&b.length()));
            let Some(far) = far.filter(|v| v.length() > 1e-9) else { return Ok(false) };
            walls.push(far);
        }
        let theta = walls[0].angle_between(walls[1]);
        if theta < 1e-6 {
            continue;
        }
        let touch = radius / (theta / 2.0).tan();
        if walls.iter().any(|w| touch > w.length() + 1e-7) {
            return Ok(true);
        }
    }
    Ok(false)
}

pub fn face_blend(ev: &mut EvalCtx) -> FResult<()> {
    use crate::regen::eval::err_at;
    // std's checkParameters, in its order (live 2333's texts and fields).
    let mut side1 = ev.resolve_faces(ev.query("side1"));
    let mut side2 = ev.resolve_faces(ev.query("side2"));
    let bodies_of = |faces: &[(usize, usize)]| faces.iter().map(|f| f.0).collect::<BTreeSet<usize>>();
    if side1.is_empty() {
        return err_at(&["side1"], "Select faces to blend.");
    }
    if bodies_of(&side1).len() > 1 {
        return err_at(&["side1"], "Side 1 faces are from different bodies.");
    }
    if side2.is_empty() {
        return err_at(&["side2"], "Select faces to blend.");
    }
    if bodies_of(&side2).len() > 1 {
        return err_at(&["side2"], "Side 2 faces are from different bodies.");
    }
    let detach = ev.bool("detach");
    let solids = bodies_of(&side1).union(&bodies_of(&side2)).any(|&b| ev.ctx.bodies[b].shape.count(ShapeType::Solid) > 0);
    if matches!(ev.enum_("trim"), "LONG" | "NO_TRIM") && !detach && solids {
        // (Both sides' fields marked, as live's: psui's face-blend-trim-no-trim.)
        return err_at(&["side1", "side2"], "Cannot attach long and no-trim blends to solid parts.");
    }
    // Sides on two solid parts that meet: joined, then blended (c2-surfaces-lofts-projected's Face blend 1 on Thicken 1's
    // overlapping slabs); parts apart stay apart and can't attach (live FB6).
    if let (Some(&b1), Some(&b2)) = (bodies_of(&side1).first(), bodies_of(&side2).first())
        && b1 != b2
        && !detach
        && [b1, b2].iter().all(|&b| ev.ctx.bodies[b].kind == crate::display::BodyKind::Solid)
    {
        ev.fuse_targets(&[b1, b2], Vec::new(), &k::BooleanOptions::default())?;
        side1 = ev.resolve_faces(ev.query("side1"));
        side2 = ev.resolve_faces(ev.query("side2"));
    }
    let swept = ev.is("crossSection", "SWEPT_PROFILE");
    if swept {
        if ev.query("spine").is_empty() {
            return err_at(&["spine"], "Select spine of blend.");
        }
        if ev.bool("propagation") && ev.is("propagationType", "TANGENT") {
            return err_at(&["propagationAngle"], "Spine face blends are incompatible with tangent propagation.");
        }
        if ev.bool("propagation") && ev.is("propagationType", "CUSTOM") && ev.angle("propagationAngle")? < 1e-9 {
            return err_at(&["propagationAngle"], "Spine face blends with propagation require a non-zero propagation angle.");
        }
    }
    let mut hold_ids: Vec<&str> = Vec::new();
    if ev.bool("tangentHoldLines") {
        hold_ids.extend(["tangentEdges", "inverseTangentEdges"]);
    }
    if ev.bool("conicHoldLines") {
        hold_ids.extend(["conicEdges", "inverseConicEdges"]);
    }
    if ev.bool("hasCliffEdges") {
        hold_ids.push("cliffEdges");
    }
    let hold_lines: Vec<(usize, usize)> = hold_ids.iter().flat_map(|id| ev.resolve_edges(ev.query(id))).collect();
    if ev.is("blendControlType", "WIDTH") && !hold_lines.is_empty() {
        return err_at(&["tangentEdges"], "Face blend with width control type cannot have hold lines or cliff edges.");
    }
    for &(b, e) in &hold_lines {
        let ef = ev.ctx.bodies[b].shape.edge_faces()?;
        let on_wall = ef.get(e).is_some_and(|fs| fs.iter().any(|&f| side1.contains(&(b, f as usize)) || side2.contains(&(b, f as usize))));
        if !on_wall {
            return err_at(&["tangentEdges"], "Hold lines and cliff edges must belong to a wall.");
        }
    }
    let spine_dir = match swept {
        true => {
            let r = ev.query("spine")[0].clone();
            Some(ev.resolve_axis(&r).ok_or_else(|| fe("The spine must be a straight edge"))?.1)
        }
        false => None,
    };
    let shape_kind = ev.enum_("crossSectionShape").to_string();
    // A ticked option with nothing picked blends as without it (as std).
    let picked = |ids: &[&str]| ids.iter().any(|id| !ev.query(id).is_empty());
    let items = |id: &str, field: &str| ev.params.array(id).iter().any(|item| !item.query(field).is_empty());
    let used = [
        ("Inverse tangent hold lines", ev.bool("tangentHoldLines") && picked(&["inverseTangentEdges"])),
        ("Conic hold lines", ev.bool("conicHoldLines") && picked(&["conicEdges", "inverseConicEdges"])),
        ("Cliff edges", ev.bool("hasCliffEdges") && picked(&["cliffEdges"])),
        ("Caps", ev.bool("hasCaps") && items("caps", "entity")),
        ("Limits", ev.bool("hasLimits") && (picked(&["limitPlane1", "limitPlane2", "faceLimits"]) || items("edgeLimits", "edge"))),
        ("Help point", ev.bool("hasHelpPoint") && picked(&["helpPoint"])),
    ];
    if let Some((what, _)) = used.iter().find(|(_, on)| *on) {
        return err(format!("{what} are not supported yet"));
    }
    let width = ev.is("blendControlType", "WIDTH");
    let asym = ev.bool("asymmetric");
    let radius = if width { ev.length("width")? } else { ev.length("radius")? };
    if radius <= 0.0 {
        return err("Provided dimension is too small.");
    }
    // Live (psb 10-26 b): radius is side 1's offset, second radius side 2's;
    // a width ratio is side 1 : side 2.
    let (mut r1, mut r2) = (radius, if asym && !width { ev.length("secondRadius")? } else { radius });
    let mut ratio = if asym && width { ev.real("widthRatio")? } else { 1.0 };
    if asym && ev.bool("switchAsymmetric") {
        std::mem::swap(&mut r1, &mut r2);
        ratio = 1.0 / ratio;
    }
    if r2 <= 0.0 || ratio <= 0.0 {
        return err("Provided dimension is too small.");
    }
    let section = match shape_kind.as_str() {
        "CONIC" => super::blend_section::Section::Conic(ev.real("rho")?),
        "CURVATURE" => super::blend_section::Section::Curvature(ev.real("magnitude")?),
        "CHAMFER" => super::blend_section::Section::Chamfer,
        _ => super::blend_section::Section::Circular,
    };
    // OCCT's rolling ball is exact for a symmetric circular radius; every
    // other section is swept and added or cut (blend_section).
    let rolling_ball = section == super::blend_section::Section::Circular && !width && !asym && spine_dir.is_none();
    let (picked1, picked2) = (side1.clone(), side2.clone());
    let s1 = by_body(side1);
    let s2 = by_body(side2);
    let mut done = false;
    // Detached (live 2306 B): the parts stay as they are and each blend is a new surface.
    let before = detach.then(|| ev.ctx.bodies.clone());
    let bodies: BTreeSet<usize> = s1.keys().chain(s2.keys()).copied().collect();
    for bi in bodies.into_iter().rev() {
        let (Some(a0), Some(b0)) = (s1.get(&bi), s2.get(&bi)) else { continue };
        let (mut a, mut b) = (a0.clone(), b0.clone());
        let mut body = ev.ctx.bodies[bi].clone();
        if ev.bool("propagation") && !ev.is("propagationType", "TANGENT") {
            let max = if ev.is("propagationType", "CUSTOM") { ev.angle("propagationAngle")? } else { std::f64::consts::PI };
            grow_side(&body.shape, &mut b, &a, max)?;
        }
        let between = |shape: &Shape, a: &[usize], b: &[usize]| -> FResult<Vec<usize>> {
            Ok(shape
                .edge_faces()?
                .iter()
                .enumerate()
                .filter(|(_, fs)| fs.len() == 2 && ((a.contains(&(fs[0] as usize)) && b.contains(&(fs[1] as usize))) || (a.contains(&(fs[1] as usize)) && b.contains(&(fs[0] as usize)))))
                .map(|(i, _)| i)
                .collect())
        };
        let mut edges = between(&body.shape, &a, &b)?;
        // Sides meeting at an edge: their senses are the faces' own; one side flipped points that wall the wrong way
        // (live fb90-r2-flip: FACE_BLEND_WRONG_LEFT_WALL_SENSE, Side 1 red, the part as it was).
        match (edges.is_empty(), ev.bool("flipSide1"), ev.bool("flipSide2")) {
            (false, true, false) => return crate::regen::eval::err_at(&["side1"], "Side 1 direction is invalid."),
            (false, false, true) => return crate::regen::eval::err_at(&["side2"], "Side 2 direction is invalid."),
            _ => {}
        }
        let spec = super::blend_section::BlendSpec {
            section,
            r1,
            r2,
            width: width.then_some(radius),
            partial: None,
            run_on: !ev.bool("propagation"),
            cliff: false,
            sides: Some(super::blend_section::Sides { side1: a.clone(), ratio, hold: Vec::new() }),
            overflow: false,
            reference: None,
            over_rounds: false,
        };
        let blend_failed = |e: crate::regen::eval::FeatureError| if e.message == "Failed to fillet selections." { fe("Failed to blend faces.") } else { e };
        if edges.is_empty() {
            // Faces without a common edge (live GA/GC/NP2).
            if spine_dir.is_some() {
                continue;
            }
            let planar = |f: usize| body.shape.sub_shape(ShapeType::Face, f).ok().and_then(|s| s.face_plane().ok().flatten()).is_some();
            if planar(a[0]) && planar(b[0]) {
                super::blend_section::apart_blend(ev, bi, a[0], b[0], &spec, [ev.bool("flipSide1"), ev.bool("flipSide2")]).map_err(blend_failed)?;
                done = true;
                continue;
            }
            // Curved sides: the faces between them go (healed by extending
            // the sides, as live: NP2's chamfer), then the sides' new common
            // edge is blended.
            super::blend_section::apart_senses(&body.shape, a[0], b[0], &spec, [ev.bool("flipSide1"), ev.bool("flipSide2")]).map_err(blend_failed)?;
            let Some(gap) = super::blend_section::gap_faces(&body.shape, a[0], b[0])? else { return err("Failed to blend faces.") };
            let all = body.shape.faces();
            let del: Vec<Shape> = gap.iter().map(|f| all[*f].clone()).collect();
            let healed = k::delete_faces(&body.shape, &del).map_err(kerr("Failed to blend faces."))?;
            let names = body.shape_names();
            let face_names = ev.name_result(&[&names], &healed.history, &healed.shape, &BTreeMap::new(), None);
            ev.replace_body(bi, healed.shape, face_names);
            body = ev.ctx.bodies[bi].clone();
            let mine = |q: &str| ev.resolve_faces(ev.query(q)).into_iter().filter(|(x, _)| *x == bi).map(|(_, f)| f).collect::<Vec<usize>>();
            (a, b) = (mine("side1"), mine("side2"));
            edges = between(&body.shape, &a, &b)?;
            if edges.is_empty() {
                return err("Failed to blend faces.");
            }
        }
        let hold_edges: Vec<usize> = match ev.bool("tangentHoldLines") {
            true => ev.resolve_edges(ev.query("tangentEdges")).into_iter().filter(|(x, _)| *x == bi).map(|(_, e)| e).collect(),
            false => Vec::new(),
        };
        let hold: Vec<Shape> = hold_edges.iter().filter_map(|&e| body.shape.sub_shape(ShapeType::Edge, e).ok()).collect();
        let hold_lines = hold.iter().map(|e| super::blend_section::HoldLine::new(e.clone())).collect::<FResult<Vec<_>>>()?;
        let spec = super::blend_section::BlendSpec { sides: Some(super::blend_section::Sides { side1: a.clone(), ratio, hold: hold_lines }), ..spec };
        if ev.bool("propagation") && ev.is("propagationType", "TANGENT") {
            edges = super::detail::propagate_tangent(&body.shape, &edges);
        }
        // A circular profile swept along a spine parallel to the blended
        // (straight) edges is the rolling-ball blend.
        if let Some(d) = spine_dir {
            for &ei in &edges {
                let e = body.shape.sub_shape(ShapeType::Edge, ei)?;
                let parallel = match e.edge_curve()? {
                    k::Curve::Line { direction, .. } => direction.normalize().cross(d.normalize()).length() < 1e-6,
                    _ => false,
                };
                if !parallel {
                    return err("Swept profile blends are supported when the spine is parallel to straight blended edges");
                }
            }
        }
        // OCCT's rolling ball splits a blend along other curves into patches
        // (live NE: one spline face): those go through the section sweep too.
        let other_curves = edges.iter().any(|&e| body.shape.sub_shape(ShapeType::Edge, e).and_then(|e| e.edge_info()).is_ok_and(|i| !matches!(i.curve, k::Curve::Line { .. } | k::Curve::Circle { .. })));
        if !rolling_ball || other_curves || !hold.is_empty() {
            super::blend_section::section_blend(ev, bi, &edges, &spec).map_err(blend_failed)?;
            done = true;
            continue;
        }
        // The ball has to touch both walls (live fb90-r20: Radius 20 on a 10 mm high front face).
        if ball_overruns_walls(&body.shape, &edges, radius)? {
            return crate::regen::eval::err_at(&["side1", "side2"], crate::regen::custom_features::error_text("FACE_BLEND_DIMENSION_TOO_LARGE"));
        }
        let shapes: Vec<Shape> = edges.iter().filter_map(|e| body.shape.sub_shape(ShapeType::Edge, *e).ok()).collect();
        let res = k::fillet_checked(&body.shape, &shapes, &[radius]).map_err(kerr("Failed to blend faces."))?;
        let names = body.shape_names();
        let face_names = ev.name_result(&[&names], &res.history, &res.shape, &BTreeMap::new(), Some(&blend_role));
        ev.replace_body(bi, res.shape, face_names);
        done = true;
    }
    if let Some(before) = before
        && done
    {
        let feature = ev.feature;
        let mut sheets = Vec::new();
        for body in ev.ctx.bodies.iter() {
            let all = body.shape.faces();
            let picked: Vec<(Shape, Name)> = body.faces.iter().enumerate().filter(|(_, n)| matches!(n.root(), TopoName::Face { feature: f, role: Role::Blend(_) } if *f == feature)).map(|(i, n)| (all[i].clone(), n.clone())).collect();
            if !picked.is_empty() {
                sheets.push(picked);
            }
        }
        ev.ctx.bodies = before;
        let no_trim = ev.is("trim", "NO_TRIM");
        for (i, mut picked) in sheets.into_iter().enumerate() {
            if no_trim {
                for (f, _) in picked.iter_mut() {
                    *f = run_on_round(f, radius)?;
                }
            }
            let shapes: Vec<Shape> = picked.iter().map(|(f, _)| f.clone()).collect();
            let sheet = if shapes.len() == 1 { shapes[0].clone() } else { k::sew(&shapes, 1e-7, false).map_err(kerr("Failed to blend faces."))?.shape };
            let names: Vec<Name> = sheet.faces().iter().map(|f| picked.iter().find(|(p, _)| p.is_same(f)).map_or_else(|| picked[0].1.clone(), |(_, n)| n.clone())).collect();
            push_body(ev, crate::reference::BodyId { feature, index: i as u32 }, crate::display::BodyKind::Surface, sheet, names);
        }
        return Ok(());
    }
    if !done
        && let ([w1], [w2]) = (picked1.as_slice(), picked2.as_slice())
        && w1.0 != w2.0
        && [w1.0, w2.0].iter().all(|&b| ev.ctx.bodies[b].kind == crate::display::BodyKind::Surface && ev.ctx.bodies[b].faces.len() == 1)
        && section == super::blend_section::Section::Circular
        && !width
        && !asym
        && !detach
    {
        return sheet_blend(ev, *w1, *w2, radius);
    }
    if !done {
        // Live (psb 10-26 b FB6): sides on different parts can't attach; both sides marked (rv565-restore-block s77).
        if s1.keys().all(|b| !s2.contains_key(b)) {
            return err_at(&["side1", "side2"], "Cannot attach blended face. Select \"Detach\" to create a separate surface.");
        }
        return err("Face blend between faces that don't share an edge is not supported yet");
    }
    Ok(())
}

/// Live 2306 C: a detached No trim blend runs on past its ends by `by` (a straight round's cylinder; other faces as
/// they are).
fn run_on_round(face: &Shape, by: f64) -> FResult<Shape> {
    let Ok(k::Surface::Cylinder { axis, .. }) = face.face_surface() else { return Ok(face.clone()) };
    let a = axis.normalize();
    let arcs: Vec<Shape> = face.edges().into_iter().filter(|e| matches!(e.edge_curve(), Ok(k::Curve::Circle { .. }))).collect();
    let [first, second] = arcs.as_slice() else { return Ok(face.clone()) };
    let at = |e: &Shape| e.edge_info().map(|i| i.start.dot(a));
    let (lo, hi) = if at(first)? <= at(second)? { (first, second) } else { (second, first) };
    let len = at(hi)? - at(lo)?;
    let info = lo.edge_info()?;
    let mid = lo.point_at(0.5 * (info.first_param + info.last_param))?;
    let back = -a * by;
    let arc = k::make_arc_3pts(info.start + back, mid + back, info.end + back)?;
    Ok(k::extrude(&arc, a * (len + 2.0 * by))?.shape)
}

/// Live 2306 D / 2321: a face blend between two planar walls, each a surface body of one face, makes one sheet: the
/// ball centred along each side's direction (std's wallsNormalAlignment: Flip toggles an automatic alignment; walls
/// apart align toward each other, touching ones keep their normals), each wall trimmed at its touch line, the
/// cylinder sewn between. A side's direction is invalid where it puts the touch on the other wall off that wall.
fn sheet_blend(ev: &mut EvalCtx, (b1, f1): (usize, usize), (b2, f2): (usize, usize), r: f64) -> FResult<()> {
    const FAILED: &str = "Failed to blend faces.";
    let (body1, body2) = (ev.ctx.bodies[b1].clone(), ev.ctx.bodies[b2].clone());
    let (w1, w2) = (body1.shape.sub_shape(ShapeType::Face, f1)?, body2.shape.sub_shape(ShapeType::Face, f2)?);
    let (Some(pl1), Some(pl2)) = (w1.face_plane()?, w2.face_plane()?) else { return err(FAILED) };
    let (n1, n2) = (pl1.normal.normalize(), pl2.normal.normalize());
    let Some(a) = n1.cross(n2).try_normalize() else { return err(FAILED) };
    let gap = k::distance(&w1, &w2)?;
    let (aligned1, aligned2) = match gap.distance > r * 1e-9 {
        true => {
            let v = gap.point_b - gap.point_a;
            (n1.dot(v) >= 0.0, n2.dot(v) <= 0.0)
        }
        false => (true, true),
    };
    let side = |n: DVec3, aligned: bool, flip: bool| if aligned == flip { -n } else { n };
    let (d1, d2) = (side(n1, aligned1, ev.bool("flipSide1")), side(n2, aligned2, ev.bool("flipSide2")));
    // Along the corner: where both walls are.
    let span = |w: &Shape| -> (f64, f64) { w.vertices().iter().filter_map(|v| v.vertex_point().ok()).map(|p| p.dot(a)).fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), t| (lo.min(t), hi.max(t))) };
    let ((lo1, hi1), (lo2, hi2)) = (span(&w1), span(&w2));
    let (lo, hi) = (lo1.max(lo2), hi1.min(hi2));
    if hi - lo <= r * 1e-9 {
        return err(FAILED);
    }
    let mid = 0.5 * (lo + hi);
    let solve = |rows: [(DVec3, f64); 3]| -> Option<DVec3> {
        let m = glam::DMat3::from_cols(rows[0].0, rows[1].0, rows[2].0).transpose();
        (m.determinant().abs() > 1e-12).then(|| m.inverse() * DVec3::new(rows[0].1, rows[1].1, rows[2].1))
    };
    let (Some(c), Some(corner)) = (
        solve([(d1, d1.dot(pl1.origin) + r), (d2, d2.dot(pl2.origin) + r), (a, mid)]),
        solve([(n1, n1.dot(pl1.origin)), (n2, n2.dot(pl2.origin)), (a, mid)]),
    ) else {
        return err(FAILED);
    };
    let (t1, t2) = (c - d1 * r, c - d2 * r);
    let on = |w: &Shape, t: DVec3| -> FResult<bool> { Ok(k::distance(w, &k::make_vertex(t)?)?.distance <= r * 1e-7) };
    // (Walls apart: live names both sides whichever touch misses, 2321's flip 1 and both flipped.)
    let apart = gap.distance > r * 1e-9;
    match (on(&w2, t2)?, on(&w1, t1)?) {
        (true, true) => {}
        (false, false) => return err("Both side 1 and side 2 directions are invalid."),
        _ if apart => return err("Both side 1 and side 2 directions are invalid."),
        (false, true) => return err("Side 1 direction is invalid."),
        (true, false) => return err("Side 2 direction is invalid."),
    }
    // Each wall keeps what lies past its touch line, away from the corner.
    let keep = |w: &Shape, t: DVec3| -> FResult<Vec<Shape>> {
        let Some(u) = (t - corner).try_normalize() else { return Ok(vec![w.clone()]) };
        let pieces = k::split_by_plane(w, &k::Plane::new(t, u, a))?.shape;
        Ok(pieces.faces().into_iter().filter(|f| f.centroid().is_ok_and(|q| (q - t).dot(u) > r * 1e-9)).collect())
    };
    let (keep1, keep2) = (keep(&w1, t1)?, keep(&w2, t2)?);
    let at = |p: DVec3| p + a * (lo - p.dot(a));
    let bulge = c + ((t1 - c) + (t2 - c)).try_normalize().ok_or_else(|| fe(FAILED))? * r;
    let arc = k::make_arc_3pts(at(t1), at(bulge), at(t2))?;
    let round = k::extrude(&arc, a * (hi - lo))?.shape;
    let mut all: Vec<Shape> = keep1.iter().chain(keep2.iter()).cloned().collect();
    all.push(round);
    let sheet = k::sew(&all, r * 1e-7, false)?.shape;
    let blend = Arc::new(TopoName::face(ev.feature, Role::Blend(body1.faces[f1].clone())));
    let names: Vec<Name> = sheet
        .faces()
        .iter()
        .map(|f| match f.face_plane().ok().flatten() {
            Some(p) if p.normal.normalize().cross(n1).length() < 1e-9 && (p.origin - pl1.origin).dot(n1).abs() < r * 1e-7 => body1.faces[f1].clone(),
            Some(_) => body2.faces[f2].clone(),
            None => blend.clone(),
        })
        .collect();
    ev.replace_body(b1, sheet, names);
    super::helpers_a::remove_bodies(ev, std::slice::from_ref(&body2.id));
    Ok(())
}

/// Live 2306 A: Adjacent and Custom propagation carry side 2 on round side 1 through the faces beside it that meet it
/// within the maximum angle (a block's 90° walls: all four top edges with Adjacent or 95°, only the picked one at 45°),
/// along edges with side 1 as convex or concave as the picked ones' (an L's inner corner stays one: c2-cov2-face-blend-
/// partial-fillet's Face blend 3, not round the top and bottom edges).
fn grow_side(shape: &Shape, side: &mut Vec<usize>, other: &[usize], max: f64) -> FResult<()> {
    let faces = shape.faces();
    let ef = shape.edge_faces()?;
    let probe = shape.bounding_box(true).map_or(1e-6, |b| (b.max - b.min).length() * 1e-5);
    let convex = |ei: usize| -> Option<bool> {
        let m = edge_mid(&shape.sub_shape(ShapeType::Edge, ei).ok()?)?;
        let (n1, n2) = edge_normals(shape, &faces, &ef, ei)?;
        Some(super::sheetmetal_util::is_convex(shape, m, n1, n2, probe))
    };
    let with_other = |f: usize| ef.iter().enumerate().filter(move |(_, fs)| fs.len() == 2 && fs.contains(&(f as u32)) && fs.iter().any(|g| other.contains(&(*g as usize)))).map(|(ei, _)| ei);
    let picked: BTreeSet<Option<bool>> = side.iter().flat_map(|&f| with_other(f)).map(convex).collect();
    let want = match picked.len() {
        1 => picked.into_iter().next().flatten(),
        _ => None,
    };
    let touches_other = |f: usize| with_other(f).any(|ei| want.is_none() || convex(ei) == want);
    loop {
        let mut grew = false;
        for (ei, fs) in ef.iter().enumerate() {
            let &[f, g] = fs.as_slice() else { continue };
            let next = match (side.contains(&(f as usize)), side.contains(&(g as usize))) {
                (true, false) => g as usize,
                (false, true) => f as usize,
                _ => continue,
            };
            if other.contains(&next) || !touches_other(next) {
                continue;
            }
            let Some((n1, n2)) = edge_normals(shape, &faces, &ef, ei) else { continue };
            if n1.dot(n2).clamp(-1.0, 1.0).acos() <= max + 1e-9 {
                side.push(next);
                grew = true;
            }
        }
        if !grew {
            return Ok(());
        }
    }
}

// ------------------------------------------------------------------ modify fillet

pub fn modify_fillet(ev: &mut EvalCtx) -> FResult<()> {
    let refs = ev.query("faces");
    if refs.is_empty() {
        return crate::regen::eval::err_at(&["faces"], "Select fillet faces to modify.");
    }
    let change = ev.is("modifyFilletType", "CHANGE_RADIUS");
    let radius = if change { ev.length("radius")? } else { 0.0 };
    if change && radius <= 0.0 {
        return crate::regen::eval::err_at(&["radius"], "Error regenerating: a parameter is out of range.");
    }
    let groups = by_body(ev.resolve_faces(refs));
    if groups.is_empty() {
        return crate::regen::eval::err_at(&["faces"], "Select fillet faces to modify.");
    }
    for (bi, fillet_faces) in groups.into_iter().rev() {
        let body = ev.ctx.bodies[bi].clone();
        let faces = body.shape.faces();
        let ef = body.shape.edge_faces()?;
        // Tangent support faces of each fillet face (pairs to re-fillet).
        let mut supports: Vec<(usize, usize, Name)> = Vec::new();
        for &ff in &fillet_faces {
            let surf = faces[ff].face_surface()?;
            if matches!(surf, k::Surface::Plane(_)) {
                return err("Could not identify filleted faces.");
            }
            let mut tangent: Vec<usize> = Vec::new();
            for (ei, fs) in ef.iter().enumerate() {
                if fs.len() != 2 || !fs.contains(&(ff as u32)) {
                    continue;
                }
                let other = if fs[0] as usize == ff { fs[1] as usize } else { fs[0] as usize };
                if fillet_faces.contains(&other) || tangent.contains(&other) {
                    continue;
                }
                if let Some((a, b)) = edge_normals(&body.shape, &faces, &ef, ei)
                    && a.dot(b) > 0.999
                {
                    tangent.push(other);
                }
            }
            if change {
                if tangent.len() != 2 {
                    return err("Could not modify selected fillets.");
                }
                supports.push((tangent[0], tangent[1], body.faces[ff].clone()));
            }
        }
        // Fillets already as round as asked, within the modelling tolerance (std's 1e-5 m: cf-lighten's Lighten rounds
        // its tools 1e-5 m, offsets them by the tool radius and then asks for that radius): kept as they are where they
        // can't be rolled again (two faces nearly tangent heal into a slanted edge no fillet fits).
        let as_asked = change
            && fillet_faces.iter().all(|&f| {
                let r = match faces[f].face_surface() {
                    Ok(k::Surface::Cylinder { radius, .. } | k::Surface::Sphere { radius, .. }) => radius,
                    Ok(k::Surface::Torus { minor_radius, .. }) => minor_radius,
                    _ => return false,
                };
                (r - radius).abs() <= 1e-5 + 1e-9
            });
        let del: Vec<Shape> = fillet_faces.iter().map(|f| faces[*f].clone()).collect();
        let res = match k::delete_faces_filling_rounds(&body.shape, &del) {
            Ok(r) => r,
            Err(_) if as_asked => continue,
            Err(e) => return Err(kerr("Could not modify selected fillets.")(e)),
        };
        let names = body.shape_names();
        let face_names = ev.name_result(&[&names], &res.history, &res.shape, &BTreeMap::new(), None);
        if !change {
            ev.replace_body(bi, res.shape, face_names);
            continue;
        }
        // Re-fillet the edges between the healed support faces, keeping the
        // original fillet face names.
        let img = |f: usize| -> Vec<u32> { res.history.modified(0, ShapeType::Face, f as u32) };
        let ef2 = res.shape.edge_faces()?;
        let mut edges: Vec<usize> = Vec::new();
        let mut keep_name: Vec<(usize, Name)> = Vec::new();
        for (a, b, old) in &supports {
            let (ia, ib) = (img(*a), img(*b));
            for (ei, fs) in ef2.iter().enumerate() {
                if fs.len() == 2 && ((ia.contains(&fs[0]) && ib.contains(&fs[1])) || (ia.contains(&fs[1]) && ib.contains(&fs[0]))) && !edges.contains(&ei) {
                    edges.push(ei);
                    keep_name.push((ei, old.clone()));
                }
            }
        }
        if edges.is_empty() {
            return err("Could not modify selected fillets.");
        }
        let healed = crate::regen::eval::names_for(&res.shape, face_names);
        let shapes: Vec<Shape> = edges.iter().filter_map(|e| res.shape.sub_shape(ShapeType::Edge, *e).ok()).collect();
        let res2 = match k::fillet_checked(&res.shape, &shapes, &vec![radius; shapes.len()]) {
            Ok(r) => r,
            Err(_) if as_asked => continue,
            Err(e) => return Err(kerr("Failed to fillet selections.")(e)),
        };
        let mut names2 = ev.name_result(&[&healed], &res2.history, &res2.shape, &BTreeMap::new(), Some(&blend_role));
        // Blend(edge) -> original fillet face name.
        let map: BTreeMap<Name, Name> = keep_name.into_iter().filter_map(|(ei, old)| healed.edges.get(ei).map(|en| (Arc::new(TopoName::face(ev.feature, Role::Blend(en.clone()))), old))).collect();
        for n in names2.iter_mut() {
            if let Some(old) = map.get(n) {
                *n = old.clone();
            }
        }
        let names2 = dedup_names(ev, names2);
        ev.replace_body(bi, res2.shape, names2);
    }
    Ok(())
}

// ------------------------------------------------------------------ body draft

/// bodyDraft.fs (live "psb (10-24 g) body draft"): each drafted face turns
/// about its edge away from the parting entity, so the part narrows along
/// the pull and gains material toward the parting entity (a block's top stays
/// 40 × 20, its bottom grows by 10·tan 5° each side). Symmetric drafts the
/// two sides of the parting plane each toward it. Corner type Plane bevels
/// the corners between drafted faces from the held edge's end.
pub fn body_draft(ev: &mut EvalCtx) -> FResult<()> {
    let scope = ev.enum_("selectionType").to_string();
    let (field, empty) = match scope.as_str() {
        "FACES" => ("faces", "Select faces to draft."),
        "EDGES" => ("topEdges", "Select edges to draft."),
        _ => ("bodies", "Select parts to draft."),
    };
    if ev.query(field).is_empty() {
        return crate::regen::eval::err_at(&[field], empty);
    }
    let Some(pull) = ev.query("pullDirection").first().and_then(|r| ev.resolve_direction(r)) else {
        return crate::regen::eval::err_at(&["pullDirection"], "Body draft pull direction is invalid.");
    };
    let pull = if ev.bool("flipPullDirection") { -pull } else { pull }.normalize();
    // Live 2 and 1664 (d): parts drafted on themselves fail on the selection; faces drafted on themselves leave the part
    // as it was, OK (c2-body-draft-naming's Body draft 1: a side wall, pull up).
    if ev.bool("draftOnSelf") {
        if field == "bodies" {
            return crate::regen::eval::err_at(&[field], "Selected parts could not be drafted.");
        }
        return Ok(());
    }
    let Some(parting) = ev.query("partingObject").first().and_then(|r| ev.resolve_plane(r)) else {
        return crate::regen::eval::err_at(&["partingObject"], "Parting entity is invalid.");
    };
    let angle = ev.angle("angle")?;
    let height = |p: DVec3| (p - parting.origin).dot(pull);
    // The faces to draft, per part.
    let mut per_body: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    let mut held: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    match scope.as_str() {
        "FACES" => {
            for (bi, fi) in ev.resolve_faces(ev.query("faces")) {
                per_body.entry(bi).or_default().push(fi);
            }
        }
        "EDGES" => {
            for (bi, ei) in ev.resolve_edges(ev.query("topEdges")) {
                held.entry(bi).or_default().push(ei);
                let ef = ev.ctx.bodies[bi].shape.edge_faces()?;
                per_body.entry(bi).or_default().extend(ef.get(ei).map(|v| v.iter().map(|f| *f as usize).collect::<Vec<_>>()).unwrap_or_default());
            }
        }
        _ => {
            let excluded = ev.resolve_faces(ev.query("excludeFaces"));
            for bi in ev.resolve_bodies(ev.query("bodies")) {
                let n = ev.ctx.bodies[bi].shape.faces().len();
                per_body.entry(bi).or_default().extend((0..n).filter(|fi| !excluded.contains(&(bi, *fi))));
            }
        }
    }
    let both = ev.bool("bothSides");
    let plane_corners = ev.is("cornerType", "PLANE");
    for (bi, mut faces) in per_body {
        faces.sort_unstable();
        faces.dedup();
        let body = ev.ctx.bodies[bi].clone();
        let all = body.shape.faces();
        // Faces square to the pull (caps) aren't drafted.
        faces.retain(|&f| all.get(f).and_then(|face| point_on_face(face).and_then(|p| face_normal_near(face, p))).is_some_and(|(_, n)| n.normalize().dot(pull).abs() < 1.0 - 1e-9));
        if faces.is_empty() {
            continue;
        }
        // Each side of the parting plane narrows away from it, turning about
        // its far end (or the held edges).
        let heights: Vec<f64> = body.shape.vertices().iter().filter_map(|v| v.vertex_point().ok()).map(height).collect();
        // Live bd77-symmetric: matching faces at the parting needs the part on both of its sides.
        if both && ev.bool("matchFacesAtParting") && (heights.iter().all(|h| *h < 1e-9) || heights.iter().all(|h| *h > -1e-9)) {
            return err(crate::regen::custom_features::error_text("BODY_DRAFT_MITER_NEED_BOTH_SIDES"));
        }
        let sides: Vec<(Shape, f64)> = if both {
            let cut = k::split_by_plane(&body.shape, &k::Plane::new(parting.origin, pull, parting.x)).map_err(|_| fe(BODY_DRAFT_FAILED))?;
            cut.shape.solids().into_iter().map(|s| { let up = s.centroid().map(|c| height(c) >= 0.0).unwrap_or(true); (s, if up { 1.0 } else { -1.0 }) }).collect()
        } else if heights.iter().all(|h| *h < 1e-9) {
            // Live (request 1664 (c)): nothing on the pull side of the
            // parting (the top face with the pull up) is left as it is.
            ev.infos.push(BODY_DRAFT_NO_EFFECT.into());
            continue;
        } else if heights.iter().any(|h| *h < -1e-9) {
            // Live 1672: parted across the body, only the pull side is
            // drafted (about its far end); the other side stays as it was,
            // a ledge between them at the parting plane.
            let cut = k::split_by_plane(&body.shape, &k::Plane::new(parting.origin, pull, parting.x)).map_err(|_| fe(BODY_DRAFT_FAILED))?;
            cut.shape.solids().into_iter().map(|s| { let up = s.centroid().map(|c| height(c) >= 0.0).unwrap_or(true); (s, if up { 1.0 } else { 0.0 }) }).collect()
        } else {
            vec![(body.shape.clone(), 1.0)]
        };
        let mut drafted: Vec<Shape> = Vec::new();
        let mut history = None;
        let split = sides.len() > 1;
        for (piece, sign) in sides {
            if sign == 0.0 {
                drafted.push(piece);
                continue;
            }
            let dir = pull * sign;
            let pf = piece.faces();
            // This piece's faces from the selection: same surface, overlapping.
            let mine: Vec<Shape> = pf
                .iter()
                .filter(|f| {
                    let Some(p) = point_on_face(f) else { return false };
                    faces.iter().any(|&o| all[o].contains_point(p, 1e-7).unwrap_or(false))
                        && face_normal_near(f, p).is_some_and(|(_, n)| n.normalize().dot(pull).abs() < 1.0 - 1e-9)
                })
                .cloned()
                .collect();
            if mine.is_empty() {
                drafted.push(piece);
                continue;
            }
            // The far end: the held edges, else the piece's extreme along the
            // draft direction.
            let far = match held.get(&bi) {
                Some(edges) => edges.iter().filter_map(|&e| body.shape.sub_shape(ShapeType::Edge, e).ok()).filter_map(|e| e.endpoints().ok()).map(|(a, _)| (a - parting.origin).dot(dir)).fold(f64::MIN, f64::max),
                None => piece.vertices().iter().filter_map(|v| v.vertex_point().ok()).map(|p| (p - parting.origin).dot(dir)).fold(f64::MIN, f64::max),
            };
            let neutral = k::Plane::new(parting.origin + dir * far, dir, parting.x);
            let res = draft_robust(&piece, &mine, dir, &neutral, angle).map_err(|_| fe(BODY_DRAFT_FAILED))?;
            if !both && !plane_corners && !split {
                history = Some(res.history.clone());
            }
            let mut shape = res.shape;
            if plane_corners {
                shape = bevel_corners(&piece, &mine, shape, dir, parting.origin + dir * far, angle)?;
            }
            drafted.push(shape);
        }
        let shape = match drafted.as_slice() {
            [one] => one.clone(),
            many => k::boolean(k::BooleanOp::Fuse, &many[..1], &many[1..], &k::BooleanOptions::default()).map_err(|_| fe(BODY_DRAFT_FAILED))?.shape,
        };
        // The faces keep their names through a plain draft.
        let names = match &history {
            Some(h) => ev.name_result(&[&body.shape_names()], h, &shape, &BTreeMap::new(), None),
            None => name_new(ev, &shape),
        };
        ev.replace_body(bi, shape, names);
    }
    Ok(())
}

/// Onshape's text when a body draft can't be built.
const BODY_DRAFT_FAILED: &str = "Selected parts could not be drafted.";

/// Onshape's info when the part lies wholly behind the parting entity.
const BODY_DRAFT_NO_EFFECT: &str = "The draft has no effect for the given angle.";

/// Corner type Plane: each straight corner edge along the pull between two
/// drafted planes gets a planar bevel from its far end to the two drafted
/// faces' feet (live 1c: 8530.0348 = the extended corners less four
/// tetrahedra of tan²α/2 · h³/3).
fn bevel_corners(original: &Shape, faces: &[Shape], drafted: Shape, dir: DVec3, far: DVec3, angle: f64) -> FResult<Shape> {
    let normal_of = |f: &Shape| point_on_face(f).and_then(|p| face_normal_near(f, p)).map(|(_, n)| n.normalize());
    let mut body = drafted;
    let tn = angle.tan();
    for e in original.edges() {
        let Ok(k::Curve::Line { direction, .. }) = e.edge_curve() else { continue };
        if direction.normalize().cross(dir).length() > 1e-9 {
            continue;
        }
        let touching: Vec<&Shape> = faces.iter().filter(|f| k::distance(&e, f).is_ok_and(|d| d.distance < 1e-9) && f.face_plane().ok().flatten().is_some()).collect();
        let [f1, f2] = touching.as_slice() else { continue };
        let (Some(n1), Some(n2)) = (normal_of(f1), normal_of(f2)) else { continue };
        let Ok((a, b)) = e.endpoints() else { continue };
        let (top, foot) = if (a - far).dot(dir).abs() < (b - far).dot(dir).abs() { (a, b) } else { (b, a) };
        let h = (top - foot).length();
        let (p1, p2) = (foot + n1 * h * tn, foot + n2 * h * tn);
        let Some(n) = (p1 - top).cross(p2 - top).try_normalize() else { continue };
        let tip = foot + (n1 + n2) * h * tn;
        let n = if (tip - top).dot(n) > 0.0 { n } else { -n };
        let x = if n.cross(DVec3::X).length() > 0.1 { DVec3::X } else { DVec3::Y };
        let Ok(cut) = k::split_by_plane(&body, &k::Plane::new(top, n, n.cross(x).normalize())) else { continue };
        let keep: Vec<Shape> = cut.shape.solids().into_iter().filter(|s| s.centroid().is_ok_and(|c| (c - top).dot(n) < 0.0)).collect();
        if let [one] = keep.as_slice() {
            body = one.clone();
        }
    }
    Ok(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A box with one vertical edge rounded, and the round's face number.
    fn rounded_box(size: f64) -> (Shape, Vec<usize>) {
        let block = k::make_box_corners(DVec3::ZERO, DVec3::splat(size)).unwrap();
        let upright = block.edges().into_iter().find(|e| edge_mid(e).is_some_and(|m| m.x < 1e-9 && m.y < 1e-9)).unwrap();
        let shape = k::fillet_checked(&block, &[upright], &[size / 10.0]).unwrap().shape;
        let round = shape.faces().iter().position(|f| !f.is_planar()).unwrap();
        (shape, vec![round])
    }

    #[test]
    fn a_fillet_is_removed_once_for_both_tries() {
        let (shape, round) = rounded_box(0.01);
        let removals = Removals::default();
        let first = removals.remove(&shape, &round).unwrap();
        assert_eq!(first.shape.faces().len(), 6);
        assert!(removals.remove(&shape, &round).unwrap().shape.is_same(&first.shape));
        let (other, round) = rounded_box(0.02);
        assert!(!removals.remove(&other, &round).unwrap().shape.is_same(&first.shape));
    }

    #[test]
    fn fillets_of_several_bodies_are_removed_ahead() {
        let bodies = vec![rounded_box(0.01), rounded_box(0.02)];
        let removals = Removals::default();
        removals.remove_ahead(bodies.clone());
        assert_eq!(removals.0.borrow().len(), 2);
        for ((shape, round), size) in bodies.iter().zip([0.01f64, 0.02]) {
            let volume = removals.remove(shape, round).unwrap().shape.volume().unwrap();
            assert!((volume / size.powi(3) - 1.0).abs() < 1e-9);
        }
        assert_eq!(removals.0.borrow().len(), 2);
    }
}
