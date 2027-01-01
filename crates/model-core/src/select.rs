//! Selection helpers behind Onshape's "Select ▸" context submenu and the
//! Create selection dialog: grow a seed face or edge into related entities
//! (tangent-connected faces, the edge loop of a face, tangent chains,
//! parallel edges, equal radius, all faces of the part).

use crate::reference::{Reference, Role, TopoName};
use std::sync::Arc;
use crate::regen::context::{Body, Context};
use glam::DVec3;
use noshape_kernel::{Curve, Shape, ShapeType, Surface};
use std::collections::{BTreeSet, VecDeque};

/// What to select relative to the seed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Criterion {
    /// Faces connected to the seed face through tangent (smooth) edges.
    TangentFaces,
    /// The edges bounding the seed face.
    FaceLoop,
    /// Edges connected to the seed edge with tangent continuity.
    TangentEdges,
    /// Linear edges parallel to the seed edge.
    ParallelEdges,
    /// Circular edges / cylindrical faces with the seed's radius.
    EqualRadius,
    /// Every face of the seed's part.
    PartFaces,
    /// Faces reached from the seed across convex (or tangent) edges.
    Protrusion,
    /// Faces reached from the seed across concave (or tangent) edges.
    Pocket,
    /// The faces of the round hole the seed face belongs to.
    Hole,
    /// The constant-radius fillet faces the seed belongs to.
    Fillets,
    /// The edges of the seed edge's loop on its face.
    EdgeLoop,
    /// Faces between the seed face and the other selected faces / edges
    /// (see [`select_bounded`]).
    BoundedFaces,
}

impl Criterion {
    /// Onshape's Create selection face criteria (Help: Create selection).
    /// The face set of Select ▸ (live: the sketch region menu's).
    pub const FACE: [Criterion; 7] = [Criterion::Protrusion, Criterion::Pocket, Criterion::Hole, Criterion::Fillets, Criterion::TangentFaces, Criterion::BoundedFaces, Criterion::FaceLoop];
    /// The Create selection dialog's Edges list (live dom/dialog-create-selection.txt).
    pub const EDGE: [Criterion; 4] = [Criterion::TangentEdges, Criterion::EdgeLoop, Criterion::EqualRadius, Criterion::ParallelEdges];
    /// Select ▸ on a part edge or a sketch line / circle (live).
    pub const SKETCH_EDGE: [Criterion; 3] = [Criterion::TangentEdges, Criterion::EqualRadius, Criterion::ParallelEdges];

    pub fn label(self) -> &'static str {
        match self {
            Criterion::TangentFaces => "Tangent connected faces",
            Criterion::FaceLoop => "Loop/chain connected edges",
            Criterion::TangentEdges => "Tangent connected edges",
            Criterion::ParallelEdges => "Parallel edges",
            Criterion::EqualRadius => "Equal length/radius edges",
            Criterion::PartFaces => "All faces of part",
            Criterion::Protrusion => "Protrusion faces",
            Criterion::Pocket => "Pocket faces",
            Criterion::Hole => "Hole faces",
            Criterion::Fillets => "Fillet faces",
            Criterion::EdgeLoop => "Loop/chain connected edges",
            Criterion::BoundedFaces => "Bounded faces",
        }
    }
}

const TANGENT_COS: f64 = 0.9998; // ~1.1°

fn body_of<'a>(ctx: &'a Context, r: &Reference) -> Option<(&'a Body, ShapeType, usize)> {
    ctx.bodies.iter().find_map(|b| match r {
        Reference::Face(n) => b.find_faces(n).first().map(|i| (&**b, ShapeType::Face, *i)),
        Reference::Edge(n) => b.find_edges(n).first().map(|i| (&**b, ShapeType::Edge, *i)),
        _ => None,
    })
}

fn face_ref(b: &Body, i: usize) -> Option<Reference> {
    b.faces.get(i).map(|n| Reference::Face((**n).clone()))
}

fn edge_ref(b: &Body, i: usize) -> Option<Reference> {
    b.edges.get(i).map(|n| Reference::Edge((**n).clone()))
}

fn degenerated(b: &Body, e: usize) -> bool {
    b.shape.sub_shape(ShapeType::Edge, e).and_then(|s| s.edge_info()).is_ok_and(|i| i.degenerated)
}

fn edge_mid(b: &Body, e: usize) -> Option<DVec3> {
    let s = b.shape.sub_shape(ShapeType::Edge, e).ok()?;
    let info = s.edge_info().ok()?;
    s.point_at((info.first_param + info.last_param) * 0.5).ok()
}

/// Radius of a circular edge or cylindrical face.
fn radius(b: &Body, kind: ShapeType, i: usize) -> Option<f64> {
    let s = b.shape.sub_shape(kind, i).ok()?;
    match kind {
        ShapeType::Edge => match s.edge_curve().ok()? {
            Curve::Circle { radius, .. } => Some(radius),
            _ => None,
        },
        _ => match s.face_surface().ok()? {
            Surface::Cylinder { radius, .. } | Surface::Sphere { radius, .. } => Some(radius),
            _ => None,
        },
    }
}

fn line_dir(b: &Body, e: usize) -> Option<DVec3> {
    match b.shape.sub_shape(ShapeType::Edge, e).ok()?.edge_curve().ok()? {
        Curve::Line { direction, .. } => Some(direction.normalize_or_zero()),
        _ => None,
    }
}

/// Whether the two faces of an edge meet smoothly.
fn smooth_edge(b: &Body, e: usize, fa: usize, fb: usize) -> bool {
    let Some(m) = edge_mid(b, e) else { return false };
    let n = |f: usize| b.shape.sub_shape(ShapeType::Face, f).ok().and_then(|s| s.normal_at_point(m).ok());
    match (n(fa), n(fb)) {
        (Some(a), Some(c)) => a.normalize_or_zero().dot(c.normalize_or_zero()).abs() > TANGENT_COS,
        _ => false,
    }
}

/// A point of face `f` a little away from `m` (the middle of its edge `e`) into the face: across the edge, else toward
/// the face's centroid.
fn point_into(b: &Body, f: usize, e: usize, m: DVec3) -> Option<DVec3> {
    let s = b.shape.sub_shape(ShapeType::Face, f).ok()?;
    if let Some(q) = across_edge(b, &s, e, m) {
        return Some(q);
    }
    let c = s.centroid().ok()?;
    Some(s.project_point(m + (c - m) * 0.1).map(|x| x.point).unwrap_or(c))
}

/// The point of face `s` a step across its edge `e` from `m`, on the side the face lies on. (Toward the centroid
/// crosses a notch cut into the face: the scissor's Studio 9cbb0e Fillet 23, a V notch through a rounded end.)
fn across_edge(b: &Body, s: &Shape, e: usize, m: DVec3) -> Option<DVec3> {
    let edge = b.shape.sub_shape(ShapeType::Edge, e).ok()?;
    let info = edge.edge_info().ok()?;
    let tangent = edge.tangent_at((info.first_param + info.last_param) * 0.5).ok()?.normalize_or_zero();
    let dir = s.normal_at_point(m).ok()?.normalize_or_zero().cross(tangent).normalize_or_zero();
    if dir == DVec3::ZERO {
        return None;
    }
    // Largest first: a step within the face's tolerance of its edge lands on it on both sides; one past a narrow face
    // off it on both. The side off the face projects back near the edge, the one on it within its sag.
    for step in [info.length * 0.05, info.length * 5e-3, info.length * 5e-4] {
        let on = |v: DVec3| s.project_point(m + v * step).ok().map(|x| (x.distance, x.point));
        let (Some((a, pa)), Some((c, pc))) = (on(dir), on(-dir)) else { return None };
        if a < step * 0.2 && c > step * 0.8 {
            return Some(pa);
        }
        if c < step * 0.2 && a > step * 0.8 {
            return Some(pc);
        }
    }
    None
}

/// Curvature of face `f` near `m` across the edge: +1 convex (normals
/// spread apart, an exterior fillet), -1 concave (an interior fillet, a
/// hole wall), 0 flat.
fn curvature_sign(b: &Body, f: usize, e: usize, m: DVec3) -> i32 {
    let Ok(s) = b.shape.sub_shape(ShapeType::Face, f) else { return 0 };
    let Some(q) = point_into(b, f, e, m) else { return 0 };
    let (Ok(nm), Ok(nq)) = (s.normal_at_point(m), s.normal_at_point(q)) else { return 0 };
    let k = (nq.normalize_or_zero() - nm.normalize_or_zero()).dot(q - m);
    let eps = 1e-6 * (q - m).length();
    if k > eps {
        1
    } else if k < -eps {
        -1
    } else {
        0
    }
}

/// How faces `fa` and `fb` meet along edge `e`: +1 convex, -1 concave,
/// 0 neither. Like Onshape (query.fs, qConvexConnectedFaces): a tangent
/// edge is convex when one face curves convexly and the other is flat or
/// convex (an exterior fillet's edges), concave in the opposite case.
pub(crate) fn edge_convexity(b: &Body, e: usize, fa: usize, fb: usize) -> i32 {
    let Some(m) = edge_mid(b, e) else { return 0 };
    if smooth_edge(b, e, fa, fb) {
        let (ka, kb) = (curvature_sign(b, fa, e, m), curvature_sign(b, fb, e, m));
        return if (ka > 0 || kb > 0) && ka >= 0 && kb >= 0 {
            1
        } else if (ka < 0 || kb < 0) && ka <= 0 && kb <= 0 {
            -1
        } else {
            0
        };
    }
    let Ok(sa) = b.shape.sub_shape(ShapeType::Face, fa) else { return 0 };
    let (Ok(na), Some(q)) = (sa.normal_at_point(m), point_into(b, fb, e, m)) else { return 0 };
    let d = na.normalize_or_zero().dot(q - m);
    let eps = 1e-9_f64.max(q.distance(m) * 1e-4);
    if d < -eps {
        1
    } else if d > eps {
        -1
    } else {
        0
    }
}

/// Flood fill over faces from `seed` across edges accepted by `cross`.
fn grow_faces(edge_faces: &[Vec<u32>], seed: usize, cross: impl Fn(usize, usize, usize) -> bool) -> BTreeSet<usize> {
    let mut out = BTreeSet::from([seed]);
    let mut queue = VecDeque::from([seed]);
    while let Some(f) = queue.pop_front() {
        for (e, fs) in edge_faces.iter().enumerate() {
            if fs.len() != 2 || !fs.contains(&(f as u32)) {
                continue;
            }
            let other = if fs[0] as usize == f { fs[1] as usize } else { fs[0] as usize };
            if !out.contains(&other) && cross(e, f, other) {
                out.insert(other);
                queue.push_back(other);
            }
        }
    }
    out
}

/// Axis (point, direction) of a cylindrical/conical/toroidal face.
fn face_axis(b: &Body, f: usize) -> Option<(DVec3, DVec3, f64)> {
    match b.shape.sub_shape(ShapeType::Face, f).ok()?.face_surface().ok()? {
        Surface::Cylinder { origin, axis, radius, .. } => Some((origin, axis.normalize_or_zero(), radius)),
        Surface::Cone { origin, axis, ref_radius, .. } => Some((origin, axis.normalize_or_zero(), ref_radius)),
        Surface::Torus { center, axis, minor_radius, .. } => Some((center, axis.normalize_or_zero(), minor_radius)),
        _ => None,
    }
}

fn on_axis(p: DVec3, o: DVec3, a: DVec3, tol: f64) -> bool {
    (p - o).cross(a).length() <= tol
}

/// Entities related to `seed` by `criterion` (including the seed).
/// Bounded faces (Help: Create selection): the faces reached from the seed
/// face without crossing the boundary (the other selected edges, or into
/// the other selected faces). When the boundary doesn't close, the seed
/// and the faces next to it.
/// The edges of `body` by convexity (std query.fs qEdgeConvexityTypeFilter,
/// Query variable's Edge convexity): "CONVEX" / "CONCAVE" sharp edges, "SMOOTH"
/// tangent ones, "VARIABLE" the rest (changing along the edge).
pub fn edges_by_convexity(body: &Body, kind: &str) -> Vec<Reference> {
    let edge_faces = body.shape.edge_faces().unwrap_or_default();
    edge_faces
        .iter()
        .enumerate()
        .filter(|(e, fs)| {
            let [fa, fb] = fs.as_slice() else { return false };
            let (fa, fb) = (*fa as usize, *fb as usize);
            let smooth = smooth_edge(body, *e, fa, fb);
            let c = edge_convexity(body, *e, fa, fb);
            match kind {
                "SMOOTH" => smooth,
                "CONVEX" => !smooth && c > 0,
                "CONCAVE" => !smooth && c < 0,
                _ => !smooth && c == 0,
            }
        })
        .filter_map(|(e, _)| edge_ref(body, e))
        .collect()
}

pub fn select_bounded(ctx: &Context, seed: &Reference, boundary: &[Reference]) -> Vec<Reference> {
    let Some((b, ShapeType::Face, i)) = body_of(ctx, seed) else { return Vec::new() };
    let edge_faces = b.shape.edge_faces().unwrap_or_default();
    let stop_edges: BTreeSet<usize> = boundary.iter().filter_map(|r| if let Reference::Edge(n) = r { b.find_edges(n).first().copied() } else { None }).collect();
    let stop_faces: BTreeSet<usize> = boundary.iter().filter_map(|r| if let Reference::Face(n) = r { b.find_faces(n).first().copied() } else { None }).collect();
    let mut seen: BTreeSet<usize> = BTreeSet::from([i]);
    let mut queue = VecDeque::from([i]);
    while let Some(f) = queue.pop_front() {
        for (e, fs) in edge_faces.iter().enumerate() {
            if stop_edges.contains(&e) || !fs.contains(&(f as u32)) {
                continue;
            }
            for &g in fs {
                let g = g as usize;
                if !stop_faces.contains(&g) && seen.insert(g) {
                    queue.push_back(g);
                }
            }
        }
    }
    if boundary.is_empty() || seen.len() == b.faces.len() {
        // No closed boundary: only the seed (live part-studio/388 and
        // menus/part-bounded-faces-*: nothing is added).
        seen = BTreeSet::from([i]);
    }
    seen.into_iter().filter_map(|f| face_ref(b, f)).collect()
}

pub fn select_related(ctx: &Context, seed: &Reference, criterion: Criterion) -> Vec<Reference> {
    let Some((b, kind, i)) = body_of(ctx, seed) else { return Vec::new() };
    let edge_faces = b.shape.edge_faces().unwrap_or_default();
    let mut out: BTreeSet<usize> = BTreeSet::new();
    let faces = |set: BTreeSet<usize>| set.into_iter().filter_map(|f| face_ref(b, f)).collect::<Vec<_>>();
    // (Not a degenerated edge: an imported B-spline's collapsed side has no curve, isn't drawn and isn't an edge in
    // live, whose kernel has none.)
    let edges = |set: BTreeSet<usize>| set.into_iter().filter(|e| !degenerated(b, *e)).filter_map(|e| edge_ref(b, e)).collect::<Vec<_>>();
    match (criterion, kind) {
        (Criterion::TangentFaces, ShapeType::Face) => {
            let mut queue = VecDeque::from([i]);
            out.insert(i);
            while let Some(f) = queue.pop_front() {
                for (e, fs) in edge_faces.iter().enumerate() {
                    if fs.len() != 2 || !fs.contains(&(f as u32)) {
                        continue;
                    }
                    let other = if fs[0] as usize == f { fs[1] as usize } else { fs[0] as usize };
                    if !out.contains(&other) && smooth_edge(b, e, f, other) {
                        out.insert(other);
                        queue.push_back(other);
                    }
                }
            }
            faces(out)
        }
        (Criterion::Protrusion | Criterion::Pocket, ShapeType::Face) => {
            // Live (part-studio/388, block with a hole and fillets, seed =
            // front face): Protrusion 10 faces, Pocket 1. Tangent edges
            // don't count, or Pocket would reach the fillets.
            let want = if criterion == Criterion::Protrusion { 1 } else { -1 };
            faces(grow_faces(&edge_faces, i, |e, f, o| edge_convexity(b, e, f, o) == want))
        }
        (Criterion::Hole, ShapeType::Face) => {
            // Faces around the seed's axis: cylinders/cones on it, and flat
            // rings (counterbore floors) whose edges are circles on it.
            // Live: a planar seed is in no hole (0 faces).
            let Some((o, a, _)) = face_axis(b, i) else { return Vec::new() };
            let tol = 1e-6_f64.max(b.shape.bounding_box(false).map(|x| x.diagonal() * 1e-6).unwrap_or(1e-6));
            let round = |f: usize| -> bool {
                if let Some((o2, a2, _)) = face_axis(b, f) {
                    return a2.cross(a).length() < 1e-4 && on_axis(o2, o, a, tol);
                }
                let es: Vec<usize> = edge_faces.iter().enumerate().filter(|(_, fs)| fs.contains(&(f as u32))).map(|(e, _)| e).collect();
                !es.is_empty()
                    && es.iter().all(|e| matches!(b.shape.sub_shape(ShapeType::Edge, *e).ok().and_then(|s| s.edge_curve().ok()), Some(Curve::Circle { center, axis, .. }) if axis.cross(a).length() < 1e-4 && on_axis(center, o, a, tol)))
            };
            faces(grow_faces(&edge_faces, i, |_, _, other| round(other)))
        }
        (Criterion::Fillets, ShapeType::Face) => select_fillets(ctx, seed, std::cmp::Ordering::Equal),
        (Criterion::EdgeLoop, ShapeType::Edge) => {
            // Edges of the seed's first face chained to the seed through shared vertices.
            let Some(face) = edge_faces.get(i).and_then(|fs| fs.first()).copied() else { return vec![seed.clone()] };
            let on_face: BTreeSet<usize> = edge_faces.iter().enumerate().filter(|(_, fs)| fs.contains(&face)).map(|(e, _)| e).collect();
            let vertex_edges = b.shape.vertex_edges().unwrap_or_default();
            let mut out = BTreeSet::from([i]);
            let mut queue = VecDeque::from([i]);
            while let Some(e) = queue.pop_front() {
                for es in vertex_edges.iter().filter(|es| es.contains(&(e as u32))) {
                    for &o in es {
                        let o = o as usize;
                        if on_face.contains(&o) && out.insert(o) {
                            queue.push_back(o);
                        }
                    }
                }
            }
            edges(out)
        }
        (Criterion::FaceLoop, ShapeType::Face) => edges(edge_faces.iter().enumerate().filter(|(_, fs)| fs.contains(&(i as u32))).map(|(e, _)| e).collect()),
        (Criterion::PartFaces, _) => faces((0..b.faces.len()).collect()),
        // Straight edges: the ones of equal length.
        (Criterion::EqualRadius, ShapeType::Edge) if line_dir(b, i).is_some() => {
            let len = |e: usize| b.shape.sub_shape(ShapeType::Edge, e).ok().and_then(|s| s.edge_info().ok()).map(|i| i.length);
            let Some(l) = len(i) else { return vec![seed.clone()] };
            edges((0..b.edges.len()).filter(|j| line_dir(b, *j).is_some() && len(*j).is_some_and(|q| (q - l).abs() <= 1e-7_f64.max(l * 1e-6))).collect())
        }
        (Criterion::EqualRadius, k) => {
            let Some(r) = radius(b, k, i) else { return vec![seed.clone()] };
            let n = if k == ShapeType::Edge { b.edges.len() } else { b.faces.len() };
            let same: BTreeSet<usize> = (0..n).filter(|j| radius(b, k, *j).is_some_and(|q| (q - r).abs() <= 1e-7_f64.max(r * 1e-6))).collect();
            if k == ShapeType::Edge { edges(same) } else { faces(same) }
        }
        (Criterion::ParallelEdges, ShapeType::Edge) => {
            let Some(d) = line_dir(b, i) else { return vec![seed.clone()] };
            edges((0..b.edges.len()).filter(|j| line_dir(b, *j).is_some_and(|q| q.dot(d).abs() > TANGENT_COS)).collect())
        }
        (Criterion::TangentEdges, ShapeType::Edge) => {
            let vertex_edges = b.shape.vertex_edges().unwrap_or_default();
            let ends = |e: usize| -> Vec<(usize, DVec3)> {
                let Ok(s) = b.shape.sub_shape(ShapeType::Edge, e) else { return Vec::new() };
                let Ok(info) = s.edge_info() else { return Vec::new() };
                let t0 = s.tangent_at(info.first_param).unwrap_or(DVec3::ZERO);
                let t1 = s.tangent_at(info.last_param).unwrap_or(DVec3::ZERO);
                let mut v = Vec::new();
                for (vi, es) in vertex_edges.iter().enumerate() {
                    if !es.contains(&(e as u32)) {
                        continue;
                    }
                    let Ok(p) = b.shape.sub_shape(ShapeType::Vertex, vi).and_then(|x| x.vertex_point()) else { continue };
                    let t = if p.distance(info.start) < p.distance(info.end) { t0 } else { t1 };
                    v.push((vi, t.normalize_or_zero()));
                }
                v
            };
            let mut queue = VecDeque::from([i]);
            out.insert(i);
            while let Some(e) = queue.pop_front() {
                for (vi, t) in ends(e) {
                    for &other in vertex_edges.get(vi).map(|v| v.as_slice()).unwrap_or(&[]) {
                        let other = other as usize;
                        if out.contains(&other) {
                            continue;
                        }
                        if ends(other).iter().any(|(v2, t2)| *v2 == vi && t2.dot(t).abs() > TANGENT_COS) {
                            out.insert(other);
                            queue.push_back(other);
                        }
                    }
                }
            }
            edges(out)
        }
        (Criterion::BoundedFaces, ShapeType::Face) => select_bounded(ctx, seed, &[]),
        _ => vec![seed.clone()],
    }
}

/// Loop/chain connected edges of the Create selection dialog (Help: Create
/// selection): a face gives the edges of its loops; a face and an edge on
/// it give the loop of that face through the edge; an edge alone gives
/// nothing (live part-studio/391: 0 edges).
pub fn select_loops(ctx: &Context, seeds: &[Reference]) -> Vec<Reference> {
    let faces: Vec<&Reference> = seeds.iter().filter(|r| matches!(r, Reference::Face(_))).collect();
    let mut out: Vec<Reference> = Vec::new();
    let mut push = |v: Vec<Reference>| {
        for r in v {
            if !out.contains(&r) {
                out.push(r);
            }
        }
    };
    for f in &faces {
        let Some((b, ShapeType::Face, fi)) = body_of(ctx, f) else { continue };
        let edge_faces = b.shape.edge_faces().unwrap_or_default();
        // Edges picked on this face pick their own loop; otherwise every loop.
        let picked: Vec<usize> = seeds
            .iter()
            .filter_map(|r| if let Reference::Edge(n) = r { b.find_edges(n).first().copied() } else { None })
            .filter(|e| edge_faces.get(*e).is_some_and(|fs| fs.contains(&(fi as u32))))
            .collect();
        if picked.is_empty() {
            push(select_related(ctx, f, Criterion::FaceLoop));
            continue;
        }
        let on_face: BTreeSet<usize> = edge_faces.iter().enumerate().filter(|(_, fs)| fs.contains(&(fi as u32))).map(|(e, _)| e).collect();
        let vertex_edges = b.shape.vertex_edges().unwrap_or_default();
        for e0 in picked {
            let mut set = BTreeSet::from([e0]);
            let mut queue = VecDeque::from([e0]);
            while let Some(e) = queue.pop_front() {
                for es in vertex_edges.iter().filter(|es| es.contains(&(e as u32))) {
                    for &o in es {
                        let o = o as usize;
                        if on_face.contains(&o) && set.insert(o) {
                            queue.push_back(o);
                        }
                    }
                }
            }
            push(set.into_iter().filter_map(|e| edge_ref(b, e)).collect());
        }
    }
    out
}

/// std's `qAdjacent` (Query variable's Adjacent): the entities of the seeds' bodies that share an edge (`by_vertex`
/// false) or a vertex with a seed, of the kinds `want` allows; a seed is never its own neighbour. As live's probe (dx
/// 11-04): a face's edge-adjacent edges are its own edges, a vertex's vertex-adjacent edges the edges ending there, an
/// edge's edge-adjacent faces the two it bounds. OCCT seams and the vertices Onshape has no topology for are left out.
pub fn select_adjacent(ctx: &Context, seeds: &[Reference], by_vertex: bool, want: &[ShapeType]) -> Vec<Reference> {
    let mut out: Vec<Reference> = Vec::new();
    for seed in seeds {
        let found = ctx.bodies.iter().find_map(|b| match seed {
            Reference::Face(n) => b.find_faces(n).first().map(|i| (&**b, ShapeType::Face, *i)),
            Reference::Edge(n) => b.find_edges(n).first().map(|i| (&**b, ShapeType::Edge, *i)),
            Reference::Vertex(n) => b.find_vertices(n).first().map(|i| (&**b, ShapeType::Vertex, *i)),
            _ => None,
        });
        let Some((b, kind, i)) = found else { continue };
        let (Ok(edge_faces), Ok(vertex_edges), Ok(vertex_faces)) = (b.shape.edge_faces(), b.shape.vertex_edges(), b.shape.vertex_faces()) else { continue };
        let shown = b.shape.shown_topology().ok();
        let edge_shown = |e: usize| shown.as_ref().is_none_or(|t| t.edges.get(e).copied().unwrap_or(true));
        let vertex_shown = |v: usize| shown.as_ref().is_none_or(|t| t.vertices.get(v).copied().unwrap_or(true));
        let has = |list: &Vec<u32>, x: usize| list.contains(&(x as u32));
        // The seed's own edges and vertices.
        let seed_edges: BTreeSet<usize> = match kind {
            ShapeType::Face => edge_faces.iter().enumerate().filter(|(e, fs)| has(fs, i) && edge_shown(*e)).map(|(e, _)| e).collect(),
            ShapeType::Edge => BTreeSet::from([i]),
            _ => BTreeSet::new(),
        };
        let seed_vertices: BTreeSet<usize> = match kind {
            ShapeType::Vertex => BTreeSet::from([i]),
            // (A cylinder's ring edges have no vertex in Onshape: OCCT's seam ends aren't shared.)
            _ => vertex_edges.iter().enumerate().filter(|(v, es)| vertex_shown(*v) && seed_edges.iter().any(|e| has(es, *e))).map(|(v, _)| v).collect(),
        };
        let not_seed = |k: ShapeType, x: usize| !(k == kind && x == i);
        let mut found: Vec<Reference> = Vec::new();
        if want.contains(&ShapeType::Face) {
            let faces: BTreeSet<usize> = if by_vertex {
                seed_vertices.iter().flat_map(|v| vertex_faces[*v].iter().map(|f| *f as usize)).collect()
            } else {
                seed_edges.iter().flat_map(|e| edge_faces[*e].iter().map(|f| *f as usize)).collect()
            };
            found.extend(faces.into_iter().filter(|f| not_seed(ShapeType::Face, *f)).filter_map(|f| face_ref(b, f)));
        }
        if want.contains(&ShapeType::Edge) {
            let edges: BTreeSet<usize> = if by_vertex { seed_vertices.iter().flat_map(|v| vertex_edges[*v].iter().map(|e| *e as usize)).collect() } else { seed_edges.clone() };
            found.extend(edges.into_iter().filter(|e| edge_shown(*e) && not_seed(ShapeType::Edge, *e)).filter_map(|e| edge_ref(b, e)));
        }
        if by_vertex && want.contains(&ShapeType::Vertex) {
            found.extend(seed_vertices.iter().filter(|v| not_seed(ShapeType::Vertex, **v)).filter_map(|v| b.vertices.get(*v).map(|n| Reference::Vertex((**n).clone()))));
        }
        for r in found {
            if !out.contains(&r) {
                out.push(r);
            }
        }
    }
    out
}

/// std's `qFilletFaces` (Query variable's Fillets, Select ▸ Fillet faces): the fillet faces of the seed's body (a
/// cylinder or torus meeting a neighbour smoothly) whose radius is equal to the seed's, at most it (`Less`) or at
/// least it (`Greater`). Live (psui 11-17 12:21): r3 seed on a block with r2 / r3 / r5 fillets: Equal r3 alone, Less or
/// equal r3 and every r2 face, Greater or equal r3 and r5; another part's fillets never.
pub fn select_fillets(ctx: &Context, seed: &Reference, compare: std::cmp::Ordering) -> Vec<Reference> {
    let Some((b, ShapeType::Face, i)) = body_of(ctx, seed) else { return Vec::new() };
    let Some(r) = fillet_radius(b, i) else { return Vec::new() };
    let tol = 1e-7_f64.max(r * 1e-6);
    (0..b.faces.len())
        .filter(|&f| {
            fillet_radius(b, f).is_some_and(|q| match compare {
                std::cmp::Ordering::Equal => (q - r).abs() <= tol,
                std::cmp::Ordering::Less => q <= r + tol,
                std::cmp::Ordering::Greater => q >= r - tol,
            })
        })
        .filter_map(|f| face_ref(b, f))
        .collect()
}

/// A face's fillet radius: a cylinder's or torus' (its tube) when it meets a neighbour smoothly.
fn fillet_radius(b: &Body, f: usize) -> Option<f64> {
    let r = match b.shape.sub_shape(ShapeType::Face, f).ok()?.face_surface().ok()? {
        Surface::Cylinder { radius, .. } => radius,
        Surface::Torus { minor_radius, .. } => minor_radius,
        _ => return None,
    };
    let edge_faces = b.shape.edge_faces().ok()?;
    let smooth = edge_faces.iter().enumerate().any(|(e, fs)| {
        fs.len() == 2 && fs.contains(&(f as u32)) && fs[0] != fs[1] && {
            let other = if fs[0] as usize == f { fs[1] } else { fs[0] } as usize;
            smooth_edge(b, e, f, other)
        }
    });
    smooth.then_some(r)
}

/// std's `qMatching` (Query variable's Matching): the faces or edges of the seed's body with its size and shape, in
/// any place or direction (live psui 11-17 12:21): the same surface or curve kind and radii, area or length, and
/// number of edges.
pub fn select_matching(ctx: &Context, seed: &Reference) -> Vec<Reference> {
    let Some((b, kind, i)) = body_of(ctx, seed) else { return Vec::new() };
    let edge_faces = b.shape.edge_faces().unwrap_or_default();
    let signature = |k: ShapeType, x: usize| -> Option<(String, Vec<f64>)> {
        let s = b.shape.sub_shape(k, x).ok()?;
        if k == ShapeType::Face {
            let (name, mut v) = match s.face_surface().ok()? {
                Surface::Plane { .. } => ("plane", vec![]),
                Surface::Cylinder { radius, .. } => ("cylinder", vec![radius]),
                Surface::Cone { ref_radius, half_angle, .. } => ("cone", vec![ref_radius, half_angle]),
                Surface::Sphere { radius, .. } => ("sphere", vec![radius]),
                Surface::Torus { major_radius, minor_radius, .. } => ("torus", vec![major_radius, minor_radius]),
                other => return Some((kind_name(&format!("{other:?}")), vec![s.area().ok()?, edge_faces.iter().filter(|fs| fs.contains(&(x as u32))).count() as f64])),
            };
            v.push(s.area().ok()?);
            v.push(edge_faces.iter().filter(|fs| fs.contains(&(x as u32))).count() as f64);
            Some((name.to_string(), v))
        } else {
            let (name, mut v) = match s.edge_curve().ok()? {
                Curve::Line { .. } => ("line", vec![]),
                Curve::Circle { radius, .. } => ("circle", vec![radius]),
                Curve::Ellipse { major_radius, minor_radius, .. } => ("ellipse", vec![major_radius, minor_radius]),
                other => return Some((kind_name(&format!("{other:?}")), vec![s.length().ok()?])),
            };
            v.push(s.length().ok()?);
            Some((name.to_string(), v))
        }
    };
    let Some(want) = signature(kind, i) else { return Vec::new() };
    let close = |a: &[f64], c: &[f64]| a.len() == c.len() && a.iter().zip(c).all(|(x, y)| (x - y).abs() <= 1e-9_f64.max(x.abs().max(y.abs()) * 1e-6));
    let n = if kind == ShapeType::Face { b.faces.len() } else { b.edges.len() };
    (0..n)
        .filter(|&x| signature(kind, x).is_some_and(|(name, v)| name == want.0 && close(&v, &want.1)))
        .filter_map(|x| if kind == ShapeType::Face { face_ref(b, x) } else { edge_ref(b, x) })
        .collect()
}

/// A geometry enum's variant name from its Debug text ("BSpline { … }" → "BSpline").
fn kind_name(debug: &str) -> String {
    debug.split([' ', '{', '(']).next().unwrap_or_default().to_string()
}

/// A face or edge name with pattern copies traced back to the patterned
/// original (`Role::Copy`), so all instances share it.
fn pattern_root(n: &TopoName) -> TopoName {
    fn original(mut n: &TopoName) -> &TopoName {
        while let TopoName::Face { role: Role::Copy { of, .. }, .. } = n {
            n = of;
        }
        n
    }
    match original(n) {
        TopoName::Edge { faces: [a, b], ordinal } => TopoName::edge(Arc::new(original(a).clone()), Arc::new(original(b).clone()), *ordinal),
        other => other.clone(),
    }
}

/// "Select patterns" (Help: Create selection): add the pattern instances of
/// the found faces and edges.
pub fn with_pattern_instances(ctx: &Context, found: &[Reference]) -> Vec<Reference> {
    let mut out = found.to_vec();
    let roots: Vec<(bool, TopoName)> = found
        .iter()
        .filter_map(|r| match r {
            Reference::Face(n) => Some((true, pattern_root(n))),
            Reference::Edge(n) => Some((false, pattern_root(n))),
            _ => None,
        })
        .collect();
    if roots.is_empty() {
        return out;
    }
    for b in &ctx.bodies {
        for n in b.faces.iter() {
            let r = Reference::Face((**n).clone());
            if !out.contains(&r) && roots.iter().any(|(f, root)| *f && pattern_root(n) == *root) {
                out.push(r);
            }
        }
        for n in b.edges.iter() {
            let r = Reference::Edge((**n).clone());
            if !out.contains(&r) && roots.iter().any(|(f, root)| !*f && pattern_root(n) == *root) {
                out.push(r);
            }
        }
    }
    out
}

/// Midpoint of an edge and the direction into the material (minus the
/// average of its two faces' normals), for fillet/chamfer drag handles.
/// A fillet's drag handle on an edge (std edgeBlendCommon.fs addFilletControlManipulator): the edge's midpoint, the
/// direction a positive offset runs (its faces' outward normals' sum, into the material at a convex edge), the offset
/// per unit of radius where the round crosses that line (1 / cos(φ/2) - 1, φ between the normals) and |n₀ - n₁| (a
/// width's chord per radius).
pub fn fillet_handle(ctx: &Context, edge: &Reference) -> Option<(DVec3, DVec3, f64, f64)> {
    let (b, kind, e) = body_of(ctx, edge)?;
    // A picked face: on one of its edges between two faces (live errors-1123: a round of a block's top face).
    let e = match kind {
        ShapeType::Edge => e,
        ShapeType::Face => b.shape.edge_faces().ok()?.iter().position(|f| f.len() == 2 && f.contains(&(e as u32)))?,
        _ => return None,
    };
    let m = edge_mid(b, e)?;
    let &[fa, fb] = b.shape.edge_faces().ok()?.get(e)?.as_slice() else { return None };
    let normal = |f: u32| b.shape.sub_shape(ShapeType::Face, f as usize).ok()?.normal_at_point(m).ok().map(|v| v.normalize_or_zero());
    let (n0, n1) = (normal(fa)?, normal(fb)?);
    let sum = (n0 + n1).normalize_or_zero();
    if sum.length() < 0.5 {
        return None;
    }
    let convex = edge_convexity(b, e, fa as usize, fb as usize) > 0;
    let ratio = 1.0 / (0.5 * n0.dot(n1).clamp(-1.0, 1.0).acos()).cos() - 1.0;
    Some((m, if convex { -sum } else { sum }, ratio, (n0 - n1).length()))
}

pub fn edge_inward(ctx: &Context, edge: &Reference) -> Option<(DVec3, DVec3)> {
    let (b, kind, e) = body_of(ctx, edge)?;
    if kind != ShapeType::Edge {
        return None;
    }
    let m = edge_mid(b, e)?;
    let faces = b.shape.edge_faces().ok()?.get(e)?.clone();
    let mut n = DVec3::ZERO;
    for f in faces {
        if let Ok(s) = b.shape.sub_shape(ShapeType::Face, f as usize)
            && let Ok(v) = s.normal_at_point(m)
        {
            n += v.normalize_or_zero();
        }
    }
    let dir = -n.normalize_or_zero();
    (dir.length() > 0.5).then_some((m, dir))
}

/// Midpoint of a laminar edge and the direction out of its face, in the
/// face's tangent plane (std extend.fs getExtendDirection: the edge's
/// tangent across the face normal), for Move boundary's drag handle.
pub fn edge_extend(ctx: &Context, edge: &Reference) -> Option<(DVec3, DVec3)> {
    let (b, kind, e) = body_of(ctx, edge)?;
    if kind != ShapeType::Edge {
        return None;
    }
    let s = b.shape.sub_shape(ShapeType::Edge, e).ok()?;
    let info = s.edge_info().ok()?;
    let t = (info.first_param + info.last_param) * 0.5;
    let (m, tangent) = (s.point_at(t).ok()?, s.tangent_at(t).ok()?);
    let faces = b.shape.edge_faces().ok()?.get(e)?.clone();
    let [f] = faces.as_slice() else { return None };
    let face = b.shape.sub_shape(ShapeType::Face, *f as usize).ok()?;
    let n = face.normal_at_point(m).ok()?;
    let dir = tangent.cross(n).normalize_or_zero();
    // Out of the face: away from its centre.
    let c = face.centroid().ok()?;
    let dir = if dir.dot(m - c) < 0.0 { -dir } else { dir };
    (dir.length() > 0.5).then_some((m, dir))
}

/// Centroid of a face and its outward normal there.
pub fn face_anchor(ctx: &Context, face: &Reference) -> Option<(DVec3, DVec3)> {
    let (b, kind, f) = body_of(ctx, face)?;
    if kind != ShapeType::Face {
        return None;
    }
    let s = b.shape.sub_shape(ShapeType::Face, f).ok()?;
    let c = s.centroid().ok()?;
    let p = s.project_point(c).map(|x| x.point).unwrap_or(c);
    let n = s.normal_at_point(p).ok()?.normalize_or_zero();
    Some((p, n))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::regen::{RegenOptions, Regenerator};

    fn plate() -> std::sync::Arc<Context> {
        let ps = crate::demo::plate_studio();
        let mut r = Regenerator::new();
        let res = r.regenerate(&ps, &Default::default(), &noshape_units::UnitPrefs::default(), &RegenOptions::default());
        res.context
    }

    #[test]
    fn grows_seeds_into_related_entities() {
        let ctx = plate();
        let b = &ctx.bodies[0];
        // The planar top face: its loop has several edges; part faces = all.
        let top = (0..b.faces.len())
            .find(|i| b.shape.sub_shape(ShapeType::Face, *i).ok().and_then(|f| f.face_plane().ok().flatten()).is_some_and(|p| p.unit_normal().z > 0.99))
            .expect("top face");
        let seed = face_ref(b, top).unwrap();
        let lp = select_related(&ctx, &seed, Criterion::FaceLoop);
        assert!(lp.len() >= 4, "{}", lp.len());
        assert_eq!(select_related(&ctx, &seed, Criterion::PartFaces).len(), b.faces.len());
        // A straight edge of the plate has parallel siblings.
        let line = (0..b.edges.len()).find(|e| line_dir(b, *e).is_some()).expect("linear edge");
        let par = select_related(&ctx, &edge_ref(b, line).unwrap(), Criterion::ParallelEdges);
        assert!(par.len() >= 2, "{}", par.len());
        // The plate's top face is a protrusion region: growing across convex
        // edges reaches the sides; a hole wall's Hole set stays small.
        let prot = select_related(&ctx, &seed, Criterion::Protrusion);
        assert!(prot.len() > 1 && prot.len() <= b.faces.len(), "{}", prot.len());
        if let Some(cyl) = (0..b.faces.len()).find(|f| matches!(b.shape.sub_shape(ShapeType::Face, *f).ok().and_then(|s| s.face_surface().ok()), Some(Surface::Cylinder { .. }))) {
            let hole = select_related(&ctx, &face_ref(b, cyl).unwrap(), Criterion::Hole);
            assert!(!hole.is_empty() && hole.len() < b.faces.len(), "{}", hole.len());
        }
        // A straight edge's loop is the closed chain around its face.
        let lp = select_related(&ctx, &edge_ref(b, line).unwrap(), Criterion::EdgeLoop);
        assert!(lp.len() >= 4, "{}", lp.len());
        // A circular hole edge: equal-radius siblings include it.
        if let Some(c) = (0..b.edges.len()).find(|e| radius(b, ShapeType::Edge, *e).is_some()) {
            let eq = select_related(&ctx, &edge_ref(b, c).unwrap(), Criterion::EqualRadius);
            assert!(eq.contains(&edge_ref(b, c).unwrap()));
        }
    }

    #[test]
    fn bounded_faces_stop_at_the_boundary() {
        let ctx = plate();
        let b = &ctx.bodies[0];
        // The top face: the biggest planar face facing +Z.
        let top = (0..b.faces.len())
            .filter_map(|f| {
                let s = b.shape.sub_shape(ShapeType::Face, f).ok()?;
                let pl = s.face_plane().ok()??;
                (pl.unit_normal().z > 0.99).then(|| (f, s.area().unwrap_or(0.0)))
            })
            .max_by(|a, c| a.1.total_cmp(&c.1))
            .map(|(f, _)| f)
            .unwrap();
        let seed = face_ref(b, top).unwrap();
        let loop_edges = select_related(&ctx, &seed, Criterion::FaceLoop);
        // Its own loop as the boundary: nothing else is reached.
        assert_eq!(select_bounded(&ctx, &seed, &loop_edges), vec![seed.clone()]);
        // No closed boundary: only the seed (live part-studio/388).
        let open = select_bounded(&ctx, &seed, &[]);
        assert_eq!(open, vec![seed.clone()]);
        assert_eq!(select_related(&ctx, &seed, Criterion::BoundedFaces), open);
        // Protrusion from the top face crosses the convex edges (and the
        // exterior fillets' tangent edges) to the rest of the plate.
        assert!(select_related(&ctx, &seed, Criterion::Protrusion).len() > 2);
    }

    #[test]
    fn edges_of_a_notched_face_take_their_convexity_across_the_edge() {
        // A block with a notch from its front: the top face is a U whose centroid lies in the notch.
        use noshape_kernel as k;
        let block = k::make_box_corners(DVec3::ZERO, DVec3::splat(10.0)).unwrap();
        let notch = k::make_box_corners(DVec3::new(4.0, -1.0, 5.0), DVec3::new(6.0, 9.0, 11.0)).unwrap();
        let shape = k::cut(&block, &notch).unwrap().shape;
        let f = crate::reference::FeatureId(1);
        let faces = (0..shape.count(ShapeType::Face)).map(|i| Arc::new(TopoName::Face { feature: f, role: Role::New(i as u32) })).collect();
        let b = Body::new(crate::reference::BodyId { feature: f, index: 0 }, "Part 1".into(), crate::display::BodyKind::Solid, shape, faces, 0, f);
        let ef = b.shape.edge_faces().unwrap();
        let near = |a: f64, lo: f64, hi: f64| a > lo - 1e-6 && a < hi + 1e-6;
        for (e, fs) in ef.iter().enumerate() {
            let [fa, fb] = fs[..] else { continue };
            let m = edge_mid(&b, e).unwrap();
            let want = if near(m.x, 4.0, 6.0) && m.y > 1e-6 && near(m.y, 0.0, 9.0) && near(m.z, 5.0, 10.0) && m.z < 10.0 - 1e-6 { -1 } else { 1 };
            assert_eq!(edge_convexity(&b, e, fa as usize, fb as usize), want, "edge at {m}");
            assert_eq!(edge_convexity(&b, e, fb as usize, fa as usize), want, "edge at {m}, faces swapped");
        }
    }
}
