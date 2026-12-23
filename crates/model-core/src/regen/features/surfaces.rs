//! Surface features: Offset surface, Fill, Move boundary, Boundary surface,
//! Ruled surface, Mutual trim; Constrained surface reports a clear error.

use super::bshared::{chain_wires, curve_edges, face_name, names_from_sources, new_face_names, order_chain, sample_chain, surface_result};
use crate::display::BodyKind;
use crate::naming::{Name, ShapeNames};
use crate::reference::{BodyId, Reference, Role, Source, TopoName};
use crate::regen::context::Body;
use crate::regen::eval::{EvalCtx, FResult, FeatureError, NamedShape, err, names_for};
use std::collections::BTreeMap;
use glam::{DQuat, DVec3};
use noshape_kernel as k;
use noshape_kernel::{Shape, ShapeType};
use std::sync::Arc;

// ------------------------------------------------------------------ offset surface

pub fn offset_surface(ev: &mut EvalCtx) -> FResult<()> {
    let refs = ev.query("surfacesAndFaces");
    if refs.is_empty() {
        return crate::regen::eval::err_at(&["surfacesAndFaces"], "Select faces, surfaces, or sketch regions to offset from.");
    }
    // (face, source name) per group: picked faces of one body sharing edges are one surface, sharp edges' offsets
    // extended to meet (live 2034: a block's top and back 2 / 7 / 6, a hem's end 9 faces), faces apart each their own
    // (L26); each region is its own surface, a picked surface stays one.
    // Faces that no longer resolve are left out (offsetSurface.fs).
    let picked: Vec<(usize, usize)> = refs.iter().filter(|r| matches!(r, Reference::Face(_))).flat_map(|r| ev.resolve_faces(std::slice::from_ref(r))).collect();
    let root = connected_groups(ev, &picked);
    let mut group_of: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
    let mut groups: Vec<Vec<(Shape, Name)>> = Vec::new();
    let mut group_body: Vec<Option<usize>> = Vec::new();
    for r in refs {
        let one = std::slice::from_ref(r);
        match r {
            Reference::Face(_) => {
                for (bi, fi) in ev.resolve_faces(one) {
                    let Some(k) = picked.iter().position(|&p| p == (bi, fi)) else { continue };
                    let face = (ev.face_shape(bi, fi)?, ev.ctx.bodies[bi].faces[fi].clone());
                    match group_of.get(&root[k]) {
                        Some(&g) if !groups[g].iter().any(|(f, _)| f.is_same(&face.0)) => groups[g].push(face),
                        Some(_) => {}
                        None => {
                            group_of.insert(root[k], groups.len());
                            groups.push(vec![face]);
                            group_body.push(Some(bi));
                        }
                    }
                }
            }
            Reference::Body(_) => {
                for bi in ev.resolve_bodies(one) {
                    let b = &ev.ctx.bodies[bi];
                    groups.push(b.shape.faces().into_iter().enumerate().map(|(fi, f)| (f, b.faces[fi].clone())).collect());
                    group_body.push(None);
                }
            }
            Reference::SketchRegion { .. } => {
                for p in ev.profiles(one)? {
                    let name = face_name(ev, Role::Profile(p.key));
                    groups.push(vec![(p.shape, name)]);
                    group_body.push(None);
                }
            }
            _ => {}
        }
    }
    let (groups, group_body): (Vec<_>, Vec<_>) = groups.into_iter().zip(group_body).filter(|(g, _)| !g.is_empty()).unzip();
    if groups.is_empty() {
        return crate::regen::eval::err_at(&["surfacesAndFaces"], "Select faces, surfaces, or sketch regions to offset from.");
    }
    let d = ev.length("offset")? * if ev.bool("oppositeDirection") { -1.0 } else { 1.0 };
    let mut tools = Vec::new();
    for faces in groups {
        let shapes: Vec<Shape> = faces.iter().map(|f| f.0.clone()).collect();
        let sources: Vec<Name> = faces.iter().map(|f| f.1.clone()).collect();
        let base = if shapes.len() > 1 { k::sew(&shapes, 1e-6, false).map(|r| r.shape).unwrap_or_else(|_| Shape::compound(&shapes)) } else { shapes[0].clone() };
        // Source name of each face of `base` (by geometric identity with the inputs).
        let base_sources: Vec<Name> = base
            .faces()
            .iter()
            .enumerate()
            .map(|(i, f)| {
                shapes
                    .iter()
                    .position(|s| s.is_same(f))
                    .or_else(|| {
                        let c = f.centroid().ok()?;
                        shapes.iter().position(|s| s.centroid().map(|d| (d - c).length() < 1e-7).unwrap_or(false))
                    })
                    .and_then(|j| sources.get(j).cloned())
                    .unwrap_or_else(|| face_name(ev, Role::New(i as u32)))
            })
            .collect();
        let (shape, names) = if d.abs() < 1e-12 {
            let copy = base.transformed(&k::Transform::Translate(DVec3::ZERO))?;
            let names: Vec<Name> = base_sources.iter().map(|s| face_name(ev, Role::Offset(s.clone()))).collect();
            (copy, names)
        } else {
            // Live 1668 (e): a cylinder or sphere offset toward its axis /
            // centre by its radius or more fails (OCCT would turn it inside
            // out at the remaining distance).
            if shapes.iter().any(|f| offset_past_centre(f, d)) {
                return err("Could not offset selected faces as requested.");
            }
            // Live L25: e.g. a concave fillet offset by more than its radius.
            let join = if shapes.len() > 1 { k::JoinType::Intersection } else { k::JoinType::Arc };
            let res = k::offset_shape(&base, d, join).map_err(|_| FeatureError::new("Could not offset selected faces as requested."))?;
            let mut names = names_from_sources(ev, &res.history, &res.shape, 0, &base_sources, |s| Role::Offset(s.clone()));
            // Without usable history, faces correspond in order when counts match.
            if res.history.records.is_empty() && res.shape.count(ShapeType::Face) == base_sources.len() {
                names = base_sources.iter().map(|s| face_name(ev, Role::Offset(s.clone()))).collect();
            }
            (res.shape, names)
        };
        tools.push(NamedShape::new(shape, names));
    }
    let tools = join_touching(ev, tools, &group_body)?;
    ev.apply_operation(tools, "NEW", None, BodyKind::Surface)
}

/// Offset sheets of one part's faces that touch at a corner are one surface, their vertices there shared (live
/// c2-sm-hem-plus Offset surface 1: a hem's three pieces meeting at two corners, one sheet 7 / 24 / 18).
fn join_touching(ev: &EvalCtx, tools: Vec<NamedShape>, body: &[Option<usize>]) -> FResult<Vec<NamedShape>> {
    if tools.len() < 2 {
        return Ok(tools);
    }
    let points: Vec<Vec<DVec3>> = tools.iter().map(|t| t.shape.vertices().iter().filter_map(|v| v.vertex_point().ok()).collect()).collect();
    let mut root: Vec<usize> = (0..tools.len()).collect();
    fn find(root: &mut [usize], mut i: usize) -> usize {
        while root[i] != i {
            root[i] = root[root[i]];
            i = root[i];
        }
        i
    }
    for i in 0..tools.len() {
        for j in (i + 1)..tools.len() {
            if body[i].is_some() && body[i] == body[j] && points[i].iter().any(|p| points[j].iter().any(|q| (*p - *q).length() < 1e-7)) {
                let (a, b) = (find(&mut root, i), find(&mut root, j));
                root[a.max(b)] = a.min(b);
            }
        }
    }
    let mut clusters: BTreeMap<usize, Vec<NamedShape>> = BTreeMap::new();
    for (i, t) in tools.into_iter().enumerate() {
        clusters.entry(find(&mut root, i)).or_default().push(t);
    }
    let mut out = Vec::new();
    for (_, mut group) in clusters {
        if group.len() == 1 {
            out.extend(group);
            continue;
        }
        let first = group.remove(0);
        let rest: Vec<Shape> = group.iter().map(|t| t.shape.clone()).collect();
        let Ok(res) = k::boolean(k::BooleanOp::Fuse, std::slice::from_ref(&first.shape), &rest, &k::BooleanOptions::default()) else {
            out.push(first);
            out.extend(group);
            continue;
        };
        let mut inputs: Vec<&ShapeNames> = vec![&first.names];
        inputs.extend(group.iter().map(|t| &t.names));
        let names = ev.name_result(&inputs, &res.history, &res.shape, &BTreeMap::new(), None);
        out.push(NamedShape { names: names_for(&res.shape, names), shape: res.shape });
    }
    Ok(out)
}

/// For each picked (body, face): the first picked face it is joined to through picked faces of its body sharing edges.
fn connected_groups(ev: &EvalCtx, picked: &[(usize, usize)]) -> Vec<usize> {
    let mut root: Vec<usize> = (0..picked.len()).collect();
    fn find(root: &mut [usize], mut i: usize) -> usize {
        while root[i] != i {
            root[i] = root[root[i]];
            i = root[i];
        }
        i
    }
    let mut bodies: Vec<usize> = picked.iter().map(|p| p.0).collect();
    bodies.sort_unstable();
    bodies.dedup();
    for bi in bodies {
        let Ok(edge_faces) = ev.ctx.bodies[bi].shape.edge_faces() else { continue };
        for fs in &edge_faces {
            let [fa, fb] = fs[..] else { continue };
            let (Some(a), Some(b)) = (picked.iter().position(|&p| p == (bi, fa as usize)), picked.iter().position(|&p| p == (bi, fb as usize))) else { continue };
            let (ra, rb) = (find(&mut root, a), find(&mut root, b));
            root[ra.max(rb)] = ra.min(rb);
        }
    }
    (0..picked.len()).map(|i| find(&mut root, i)).collect()
}

/// Whether offsetting `f` by `d` along its normal passes its cylinder's axis, its sphere's centre or its torus's tube
/// centre, or swells a torus's tube to its axis (live os119: a R 10 r 4 torus 4 mm in or 12 mm out fails).
pub(crate) fn offset_past_centre(f: &Shape, d: f64) -> bool {
    let mut swell = f64::INFINITY;
    let (centre_of, radius): (Box<dyn Fn(DVec3) -> DVec3>, f64) = match f.face_surface() {
        Ok(k::Surface::Cylinder { origin, axis, radius, .. }) => (Box::new(move |p: DVec3| origin + axis * (p - origin).dot(axis)), radius),
        Ok(k::Surface::Sphere { center, radius, .. }) => (Box::new(move |_| center), radius),
        Ok(k::Surface::Torus { center, axis, major_radius, minor_radius }) => {
            swell = major_radius - minor_radius;
            let ring = move |p: DVec3| {
                let q = p - center;
                center + (q - axis * q.dot(axis)).normalize_or_zero() * major_radius
            };
            (Box::new(ring), minor_radius)
        }
        _ => return false,
    };
    let Ok([u0, u1, v0, v1]) = f.uv_bounds() else { return false };
    let Ok(p) = f.point_at_uv((u0 + u1) * 0.5, (v0 + v1) * 0.5) else { return false };
    let Ok(n) = f.normal_at_point(p) else { return false };
    let toward = if n.dot(centre_of(p) - p) > 0.0 { d } else { -d };
    toward >= radius * (1.0 - 1e-9) || -toward >= swell * (1.0 - 1e-9)
}

// ------------------------------------------------------------------ fill

/// The face adjacent to `edge` in the body that owns it (for G1/G2 boundaries).
/// How many faces of its body an edge borders (0 for a sketch curve).
fn edge_face_count(ev: &EvalCtx, edge: &Shape) -> usize {
    ev.ctx.bodies.iter().filter(|b| b.kind != BodyKind::Wire).find_map(|b| {
        let ei = b.shape.index_of(edge, ShapeType::Edge)?;
        Some(b.shape.edge_faces().ok()?.get(ei)?.len())
    }).unwrap_or(0)
}

fn adjacent_face(ev: &EvalCtx, edge: &Shape) -> Option<Shape> {
    for b in &ev.ctx.bodies {
        if b.kind == BodyKind::Wire {
            continue;
        }
        if let Some(ei) = b.shape.index_of(edge, ShapeType::Edge) {
            let ef = b.shape.edge_faces().ok()?;
            let fi = *ef.get(ei)?.first()?;
            return b.shape.sub_shape(ShapeType::Face, fi as usize).ok();
        }
    }
    None
}

/// Live L27: a tangency row on a sketch curve.
const FILL_TANGENCY: &str = "Could not meet tangency constraints at highlighted points.";

/// Live's text when the profiles cross (request 1668 (j)).
const BSURF_SPLINE_FAILED: &str = "A B-spline surface could not be created with the given definition.";

/// Onshape's BSURF_FAILED.
const BSURF_FAILED: &str = "Could not create boundary surface with given information. Check profile order, intersections or end conditions.";

/// Whether guide `g` runs along or outside the loop `ring`, seen along the loop's mean normal: an inner sample on the
/// loop's outline or beyond it (live fl91-skew-guide: a block's corner edge as guide fails, FILL_SURFACE_FAIL; OCCT's
/// plate spent a minute folding the surface over it).
fn guide_leaves_loop(ring: &[DVec3], g: &Shape) -> FResult<bool> {
    let n = ring.iter().zip(ring.iter().cycle().skip(1)).fold(DVec3::ZERO, |n, (a, b)| n + a.cross(*b));
    if n.length() < 1e-12 {
        return Ok(false);
    }
    let u = n.normalize().any_orthonormal_vector();
    let v = n.normalize().cross(u);
    let flat = |p: DVec3| glam::DVec2::new(p.dot(u), p.dot(v));
    let poly: Vec<glam::DVec2> = ring.iter().map(|&p| flat(p)).collect();
    for e in g.edges() {
        let s = super::bshared::sample_edge(&e, 8)?;
        for q in s[1..s.len() - 1].iter().map(|&p| flat(p)) {
            let (mut inside, mut near) = (false, f64::MAX);
            for (a, b) in poly.iter().zip(poly.iter().cycle().skip(1)) {
                let ab = *b - *a;
                let t = ((q - *a).dot(ab) / ab.length_squared().max(1e-300)).clamp(0.0, 1.0);
                near = near.min((*a + ab * t - q).length());
                if (a.y > q.y) != (b.y > q.y) && q.x < a.x + (q.y - a.y) / (b.y - a.y) * (b.x - a.x) {
                    inside = !inside;
                }
            }
            if !inside || near < 1e-6 {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// Fill's edges less those hanging off its loop, chains with a free end (live fl91-two-loops: the top loop with the
/// front right vertical edge, or that and the bottom front edge, fills the top); a corner three edges meet at is two
/// loops sharing an edge (live: FILL_SURFACE_OPEN_LOOP). An open chain alone is left to the closed-loop check.
fn loop_edges(mut boundary: Vec<k::FillEdge>) -> FResult<Vec<k::FillEdge>> {
    let ends: Vec<(DVec3, DVec3)> = boundary.iter().map(|b| b.edge.endpoints()).collect::<Result<_, _>>()?;
    let mut keep = vec![true; ends.len()];
    let degree = |p: DVec3, keep: &[bool]| ends.iter().zip(keep).filter(|(_, k)| **k).map(|((a, b), _)| usize::from(a.distance(p) < 1e-6) + usize::from(b.distance(p) < 1e-6)).sum::<usize>();
    while let Some(i) = (0..ends.len()).find(|&i| keep[i] && (degree(ends[i].0, &keep) == 1 || degree(ends[i].1, &keep) == 1)) {
        keep[i] = false;
    }
    if !keep.contains(&true) {
        return Ok(boundary);
    }
    if (0..ends.len()).any(|i| keep[i] && (degree(ends[i].0, &keep) > 2 || degree(ends[i].1, &keep) > 2)) {
        return err(crate::regen::custom_features::error_text("FILL_SURFACE_OPEN_LOOP"));
    }
    let mut kept = keep.into_iter();
    boundary.retain(|_| kept.next().unwrap_or(true));
    Ok(boundary)
}

pub fn fill(ev: &mut EvalCtx) -> FResult<()> {
    let rows = ev.params.array("edges");
    let mut boundary = Vec::new();
    let mut rows_refs: Vec<&[Reference]> = rows.iter().map(|r| r.query("entities")).collect();
    let pre = ev.query("preselectedEntities");
    if rows.is_empty() && !pre.is_empty() {
        rows_refs.push(pre);
    }
    if rows_refs.iter().all(|r| r.is_empty()) {
        return crate::regen::eval::err_at(&["edges"], "Select laminar edges or curves as fill surface boundary.");
    }
    for (i, refs) in rows_refs.iter().enumerate() {
        let row = rows.get(i);
        let continuity = match row.map(|r| r.enum_("continuity")) {
            Some("G1") => k::Continuity::Tangent,
            Some("G2") => k::Continuity::Curvature,
            _ => k::Continuity::Position,
        };
        // Each edge's own face among the row's adjacent faces (a row around a box's top: one side face per edge).
        let adjs: Vec<Shape> = match row {
            Some(r) if continuity != k::Continuity::Position => ev.resolve_faces(r.query("adjacentFaces")).iter().map(|&(bi, fi)| ev.face_shape(bi, fi)).collect::<FResult<_>>()?,
            _ => Vec::new(),
        };
        for e in curve_edges(ev, refs)? {
            let adj = adjs.iter().find(|f| f.index_of(&e, ShapeType::Edge).is_some()).or(adjs.first()).cloned();
            // A part's edge on none of the row's Adjacent faces (live fl91-curvature-front: a box's top edges, the front
            // wall alone).
            if adj.as_ref().is_some_and(|f| f.index_of(&e, ShapeType::Edge).is_none()) && edge_face_count(ev, &e) > 0 {
                return err(crate::regen::custom_features::error_text("FILL_SURFACE_FAIL"));
            }
            if boundary.iter().any(|b: &k::FillEdge| b.edge.is_same(&e)) {
                return err("A boundary edge can have only one type of continuity constraint.");
            }
            // Live L27: an internal edge (two faces) can't take tangency; a
            // sketch curve has nothing to be tangent to, so the fill is built
            // at position with a warning.
            if continuity != k::Continuity::Position && adj.is_none() && edge_face_count(ev, &e) >= 2 {
                return err("Cannot create tangency or curvature constraint for an internal edge.");
            }
            let support = if continuity == k::Continuity::Position { None } else { adj.clone().or_else(|| adjacent_face(ev, &e)) };
            let continuity = if continuity != k::Continuity::Position && support.is_none() {
                if !ev.warnings.iter().any(|w| w == FILL_TANGENCY) {
                    ev.warnings.push(FILL_TANGENCY.into());
                }
                k::Continuity::Position
            } else {
                continuity
            };
            boundary.push(k::FillEdge { edge: e, support, continuity });
        }
    }
    let mut boundary = loop_edges(boundary)?;
    // The boundary must be one closed loop.
    let edges: Vec<Shape> = boundary.iter().map(|b| b.edge.clone()).collect();
    let wires = chain_wires(&edges)?;
    if wires.len() > 1 {
        return err("Cannot create fill surface between multiple loops.");
    }
    if let Some(w) = wires.first()
        && !w.is_closed().unwrap_or(true)
    {
        let pts = sample_chain(&order_chain(&edges, 1e-6)?, 1)?;
        if pts.len() < 2 || (pts[0] - pts[pts.len() - 1]).length() > 1e-6 {
            return err("Boundary edges selected do not form a closed loop.");
        }
    }
    let mut points = Vec::new();
    let mut curves = Vec::new();
    if ev.bool("addGuides") {
        // Live "psb (10-24 d)": Guides on with nothing picked is a plain fill.
        let refs = ev.query("guideEntities");
        let (mut verts, mut guides) = (Vec::new(), Vec::new());
        for r in refs {
            if let (Reference::Vertex(_) | Reference::SketchEntity { .. }, Some(p)) = (r, ev.resolve_vertex_point(r)) {
                verts.push(p);
                continue;
            }
            guides.extend(curve_edges(ev, std::slice::from_ref(r))?);
        }
        if ev.is("constraintMode", "SAMPLED") {
            let n = ev.integer("sampleSize")?.max(1) as usize;
            points = verts;
            for e in &guides {
                let pts = super::bshared::sample_edge(e, n + 1)?;
                // Interior samples (end points touch the boundary).
                points.extend(pts[1..pts.len() - 1].iter().copied());
            }
        } else if guides.is_empty() {
            points = verts;
        } else {
            // Precise: the surface passes through the guide curves, each
            // reaching the boundary at an end at least (live "psb (10-24 d)":
            // one end is enough, neither fails, no field marked); points
            // can't be mixed in.
            if !verts.is_empty() {
                ev.warnings.push(crate::regen::custom_features::error_text("FILL_CURVE_OR_POINT_CONSTRAINTS"));
            }
            let loop_ = Shape::compound(&edges);
            let ring = sample_chain(&order_chain(&edges, 1e-6)?, 8)?;
            for w in chain_wires(&guides)? {
                let touches = w.vertices().iter().any(|v| k::distance(v, &loop_).is_ok_and(|d| d.distance < 1e-6));
                if !touches {
                    return err(crate::regen::custom_features::error_text("FILL_SURFACE_BAD_SUPPORT"));
                }
                if guide_leaves_loop(&ring, &w)? {
                    return err(crate::regen::custom_features::error_text("FILL_SURFACE_FAIL"));
                }
            }
            curves = guides;
        }
    }
    // Live 1762: a planar boundary held at position fills with a plane (exact; OCCT's plate took ~150 ms in qa's
    // documents and gave a B-spline).
    if points.is_empty()
        && curves.is_empty()
        && boundary.iter().all(|b| b.continuity == k::Continuity::Position)
        && let [w] = wires.as_slice()
    {
        // A plane, or the analytic surface the edges already lie on (live 1762 FP3: a block's cylindrical top's loop
        // fills with that cylinder).
        let analytic = |f: &Shape| matches!(f.faces().first().map(|x| x.face_surface()), Some(Ok(k::Surface::Cylinder { .. } | k::Surface::Cone { .. } | k::Surface::Sphere { .. } | k::Surface::Torus { .. })));
        let face = k::make_face_from_wire(w, true).ok().or_else(|| k::make_face_from_wire(w, false).ok().filter(|f| analytic(f) && f.is_valid() && f.area().is_ok_and(|a| a > 0.0)));
        if let Some(face) = face {
            let names = new_face_names(ev, &face);
            return fill_result(ev, NamedShape::new(face, names));
        }
    }
    if tangency_breaks_at_a_corner(&boundary)? && !ev.warnings.iter().any(|w| w == FILL_TANGENCY) {
        ev.warnings.push(FILL_TANGENCY.into());
    }
    // Onshape's FILL_SURFACE_FAIL text, not the kernel's (qa5 SF5). Tangency the corners can't all meet (live 1739
    // FI2: G1 to a box's four walls) builds tangent as far as they allow, with live's warning.
    let fail = || FeatureError::new(crate::regen::custom_features::error_text("FILL_SURFACE_FAIL"));
    // Curvature OCCT's plate can't hold (c2-surf-intro-fill's Fill 1: G2 to an extrude's cap edge, live OK): tangent.
    let first = k::fill_surface_guided(&boundary, &points, &curves).or_else(|e| {
        if !boundary.iter().any(|b| b.continuity == k::Continuity::Curvature) {
            return Err(e);
        }
        boundary.iter_mut().filter(|b| b.continuity == k::Continuity::Curvature).for_each(|b| b.continuity = k::Continuity::Tangent);
        k::fill_surface_guided(&boundary, &points, &curves)
    });
    let res = match first {
        Ok(r) => r,
        Err(_) if points.is_empty() && curves.is_empty() && boundary.iter().all(|b| b.continuity == k::Continuity::Tangent && b.support.is_some()) => {
            let loose: Vec<k::FillEdge> = boundary.iter().map(|b| k::FillEdge { continuity: k::Continuity::TangentLoose, ..b.clone() }).collect();
            let r = k::fill_surface_guided(&loose, &points, &curves).map_err(|_| fail())?;
            if !ev.warnings.iter().any(|w| w == FILL_TANGENCY) {
                ev.warnings.push(FILL_TANGENCY.into());
            }
            r
        }
        Err(_) => return Err(fail()),
    };
    let names = new_face_names(ev, &res.shape);
    fill_result(ev, NamedShape::new(res.shape, names))
}

/// The fill's sheet, New or Add; an Add that joins no surface is a sheet of its own with live's INFO (BOOLEAN_UNION_NO_OP;
/// live fill5-info-1207: c2-surfaces-lofts-projected's Fill 5, no message shown).
fn fill_result(ev: &mut EvalCtx, tool: NamedShape) -> FResult<()> {
    let before = ev.ctx.bodies.clone();
    surface_result(ev, tool)?;
    let kept = before.iter().all(|b| ev.ctx.bodies.iter().any(|a| std::sync::Arc::ptr_eq(a, b)));
    if ev.is("surfaceOperationType", "ADD") && kept && ev.ctx.bodies.len() == before.len() + 1 && ev.infos.is_empty() {
        ev.infos.push(crate::regen::eval::NO_GEOMETRY_CHANGE.into());
    }
    Ok(())
}

/// Whether a tangent or curvature edge meets a boundary edge leaving its face's tangent plane: the fill's tangent plane
/// there holds both edges, so it can't be the face's (live fl91-tangent-front: a box's top loop, the front edge tangent
/// to the front wall, FILL_SURFACE_G1_FAIL).
fn tangency_breaks_at_a_corner(boundary: &[k::FillEdge]) -> FResult<bool> {
    const ENDS: usize = 256;
    let mut ends: Vec<[(DVec3, DVec3); 2]> = Vec::with_capacity(boundary.len());
    for b in boundary {
        let s = super::bshared::sample_edge(&b.edge, ENDS)?;
        let m = s.len();
        if m < 2 {
            return Ok(false);
        }
        ends.push([(s[0], (s[1] - s[0]).normalize_or_zero()), (s[m - 1], (s[m - 2] - s[m - 1]).normalize_or_zero())]);
    }
    let tol = 1f64.to_radians().sin();
    for (i, b) in boundary.iter().enumerate() {
        let Some(face) = b.support.as_ref().filter(|_| b.continuity != k::Continuity::Position) else { continue };
        for &(v, _) in &ends[i] {
            let n = face.normal_at_point(v)?;
            for (j, e) in ends.iter().enumerate() {
                if j != i && e.iter().any(|&(w, t)| w.distance(v) < 1e-7 && t.dot(n).abs() > tol) {
                    return Ok(true);
                }
            }
        }
    }
    Ok(false)
}

// ------------------------------------------------------------------ move boundary

pub fn extend_surface(ev: &mut EvalCtx) -> FResult<()> {
    let refs = ev.query("entities");
    let mut bodies: Vec<usize> = Vec::new();
    // Edges picked per body (a whole body picked: all its boundary edges).
    let mut picked: std::collections::BTreeMap<usize, Vec<usize>> = std::collections::BTreeMap::new();
    let mut whole: Vec<usize> = Vec::new();
    for r in refs {
        let one = std::slice::from_ref(r);
        match r {
            Reference::Body(_) => {
                let bs = ev.resolve_bodies(one);
                whole.extend(bs.iter().copied());
                bodies.extend(bs);
            }
            Reference::Edge(_) => {
                for (bi, ei) in ev.resolve_edges(one) {
                    bodies.push(bi);
                    picked.entry(bi).or_default().push(ei);
                }
            }
            _ => {}
        }
    }
    bodies.sort_unstable();
    bodies.dedup();
    // (The selection first, whatever the end condition: live marks the empty field with Up to part/surface too.)
    if bodies.is_empty() {
        return crate::regen::eval::err_at(&["entities"], "Select a surface or boundary edges to move.");
    }
    if !ev.is("endCondition", "BLIND") {
        // std's extend.fs: the Target first (live mb79-up-to-part: Up to part/surface's empty Target red).
        let target = if ev.is("endCondition", "UP_TO_FACE") {
            "targetFace"
        } else if ev.is("endCondition", "UP_TO_VERTEX") {
            "targetVertex"
        } else {
            "targetPart"
        };
        if ev.query(target).is_empty() {
            return crate::regen::eval::err_at(&[target], crate::regen::custom_features::error_text("EXTEND_SHEET_BODY_NO_TARGET"));
        }
    }
    // Up to a vertex or a plane: std's target plane (through the vertex, normal to the first edge's move direction; a
    // face's own plane), moved by the offset along its normal.
    let offset = if ev.bool("hasOffset") { ev.length("offset")? * if ev.bool("offsetOppositeDirection") { -1.0 } else { 1.0 } } else { 0.0 };
    let target: Option<UpTo> = if ev.is("endCondition", "UP_TO_VERTEX") {
        let r = ev.query("targetVertex")[0].clone();
        let p = ev.resolve_vertex_point(&r).ok_or_else(|| FeatureError::at(&["targetVertex"], crate::regen::custom_features::error_text("EXTEND_TO_VERTEX_FAILED")))?;
        Some(UpTo { point: p, normal: None, offset, body: None, face: None, failed: "EXTEND_TO_VERTEX_FAILED" })
    } else if ev.is("endCondition", "UP_TO_FACE") {
        let r = ev.query("targetFace")[0].clone();
        match ev.resolve_plane(&r) {
            Some(pl) => Some(UpTo { point: pl.origin, normal: Some(pl.normal.normalize()), offset, body: None, face: None, failed: "EXTEND_TO_FACE_FAILED" }),
            // A curved face: curved surfaces only, no offset (c2-surf-intro-moveboundary's Move boundary 1).
            None => {
                let (fb, fi) = ev.resolve_faces(std::slice::from_ref(&r)).first().copied().ok_or_else(|| FeatureError::at(&["targetFace"], crate::regen::custom_features::error_text("EXTEND_SHEET_BODY_NO_TARGET")))?;
                if offset != 0.0 {
                    return err("Move boundary currently supports an offset from planar target faces only");
                }
                let face = ev.ctx.bodies[fb].shape.sub_shape(ShapeType::Face, fi)?;
                Some(UpTo { point: DVec3::ZERO, normal: None, offset, body: None, face: Some(face), failed: "EXTEND_TO_FACE_FAILED" })
            }
        }
    } else if ev.is("endCondition", "UP_TO_BODY") {
        // std's extend.fs: the part, its faces offset by the offset (getOffsetBody); the edges move until they reach it.
        let no_target = || FeatureError::new(crate::regen::custom_features::error_text("EXTEND_SHEET_BODY_NO_TARGET"));
        let bi = ev.resolve_bodies(ev.query("targetPart")).first().copied().ok_or_else(no_target)?;
        let part = ev.ctx.bodies[bi].shape.clone();
        if ev.ctx.bodies[bi].kind != BodyKind::Solid {
            return err("Move boundary currently supports Up to part with a solid target only");
        }
        let body = if offset == 0.0 {
            part
        } else {
            let faces = part.faces();
            k::offset_faces(&part, &faces, offset).map_err(|_| FeatureError::at(&["targetPart"], crate::regen::custom_features::error_text("EXTEND_OFFSET_FAILED")))?.shape
        };
        Some(UpTo { point: DVec3::ZERO, normal: None, offset: 0.0, body: Some(body), face: None, failed: "EXTEND_FAILED" })
    } else if !ev.is("endCondition", "BLIND") {
        return err("Move boundary currently supports Blind, Up to face and Up to vertex only");
    } else {
        None
    };
    let d = if target.is_some() { 0.0 } else { ev.length("extendDistance")? * if ev.bool("oppositeDirection") { -1.0 } else { 1.0 } };
    for bi in bodies {
        let b = ev.ctx.bodies[bi].clone();
        if b.kind != BodyKind::Surface {
            return crate::regen::eval::err_at(&["entities"], "No boundary edges found to move.");
        }
        let faces = b.shape.faces();
        if faces.len() != 1 {
            return err("Move boundary currently supports single-face surfaces only");
        }
        let face = &faces[0];
        // A kernel failure reads as Onshape's EXTEND_FAILED ("Unable to move
        // selected entities."), not the kernel's own text (qa5 SF5).
        let failed = |_| FeatureError::new(crate::regen::custom_features::error_text("EXTEND_FAILED"));
        // A curved surface: carried on along itself past the picked edges' sides (c2-surf-workshop-manualblend's Move
        // boundary 1 and 2: a swept tube 25 mm longer at each end, +879.5 mm² as live).
        if face.face_plane()?.is_none() {
            let chosen: Vec<Shape> = if whole.contains(&bi) { Vec::new() } else { picked[&bi].iter().filter_map(|&ei| b.shape.sub_shape(ShapeType::Edge, ei).ok()).collect() };
            if let Some(t) = target.as_ref().filter(|t| t.body.is_none()) {
                let new_face = curved_up_to(face, &chosen, t)?.ok_or_else(|| FeatureError::new(crate::regen::custom_features::error_text(t.failed)))?;
                ev.ctx.bodies[bi] = Arc::new(Body::new(b.id.clone(), b.name.clone(), b.kind, new_face, vec![b.faces[0].clone()], b.color, ev.feature));
                continue;
            }
            if target.is_some() || d == 0.0 {
                return err("Move boundary currently supports Blind moves of curved surfaces only");
            }
            let new_face = if d < 0.0 {
                trim_curved(face, &chosen, -d)?.ok_or_else(|| FeatureError::new("Move boundary currently supports inward moves of straight edges of curved surfaces only"))?
            } else {
                k::extend_face_at(face, &chosen, d).map_err(failed)?
            };
            ev.ctx.bodies[bi] = Arc::new(Body::new(b.id.clone(), b.name.clone(), b.kind, new_face, vec![b.faces[0].clone()], b.color, ev.feature));
            continue;
        }
        let outer = face.wires().into_iter().next().ok_or_else(|| crate::regen::eval::FeatureError::at(&["entities"], "No boundary edges found to move."))?;
        // Only some edges picked (qa5 SF5: one edge of a 40 × 20 fill, 10 mm:
        // only that edge moves, 1000 mm²): the picked straight edges move out
        // in the plane, their neighbours run on to meet them.
        let some = !whole.contains(&bi) && picked.get(&bi).is_some_and(|es| es.len() < outer.edges().len());
        if target.is_some() && !some {
            return err("Move boundary currently supports Up to face and Up to vertex on picked straight edges only");
        }
        let (new_face, from) = if some {
            let chosen: Vec<Shape> = picked[&bi].iter().filter_map(|&ei| b.shape.sub_shape(ShapeType::Edge, ei).ok()).collect();
            let d = match &target {
                Some(t) => t.distance(face, &outer, &chosen)?.ok_or_else(|| FeatureError::new(crate::regen::custom_features::error_text(t.failed)))?,
                None => d,
            };
            let (f, from) = move_polygon_edges(face, &outer, &chosen, d, ev.bool("maintainCurvature"))?.ok_or_else(|| FeatureError::new("Move boundary currently supports straight edges of planar surfaces only"))?;
            (f, Some(from))
        } else {
            let moved = k::offset_wire_2d(&outer, d, k::JoinType::Intersection, false).map_err(failed)?;
            let wire = moved.wires().into_iter().next().unwrap_or(moved);
            (k::make_face_from_wire(&wire, true).map_err(failed)?, None)
        };
        let names = vec![b.faces[0].clone()];
        let mut body = Body::new(b.id.clone(), b.name.clone(), b.kind, new_face, names, b.color, ev.feature);
        if let Some(from) = from {
            keep_edge_names(&mut body, &b, &from)?;
        }
        ev.ctx.bodies[bi] = Arc::new(body);
    }
    Ok(())
}

/// Move boundary's target for Up to vertex / face: a plane through `point`, normal to `normal` (None: the first picked
/// edge's move direction, std's for a vertex), moved `offset` along it. Up to part: `body`, the part grown by the offset.
struct UpTo {
    point: DVec3,
    normal: Option<DVec3>,
    offset: f64,
    body: Option<Shape>,
    /// A curved target face (curved surfaces only).
    face: Option<Shape>,
    failed: &'static str,
}

impl UpTo {
    /// How far the picked straight edges of a planar face move out in its plane to lie on the target plane: one
    /// distance for all, each parallel to the plane. None where an edge isn't straight, crosses the plane at an angle,
    /// or the edges would move by different distances.
    fn distance(&self, face: &Shape, outer: &Shape, chosen: &[Shape]) -> FResult<Option<f64>> {
        let Some(pl) = face.face_plane()? else { return Ok(None) };
        if self.face.is_some() {
            return Ok(None);
        }
        let n = pl.normal.normalize();
        let ends: Vec<(DVec3, DVec3)> = outer.edges().iter().map(|e| e.endpoints()).collect::<Result<_, _>>()?;
        if ends.is_empty() {
            return Ok(None);
        }
        let centre = ends.iter().map(|(a, b)| *a + *b).sum::<DVec3>() / (2.0 * ends.len() as f64);
        // (A surface already in the part: std trims it to the part's face instead.)
        if let Some(body) = &self.body
            && !k::common(face, body)?.shape.edges().is_empty()
        {
            return Err(FeatureError::new("Move boundary currently supports Up to part from outside the part only"));
        }
        let mut found: Option<f64> = None;
        let mut normal = self.normal;
        for e in chosen {
            if !matches!(e.edge_info()?.curve, k::Curve::Line { .. }) {
                return Ok(None);
            }
            let (a, b) = e.endpoints()?;
            let t = (b - a).normalize();
            let mut out = t.cross(n).normalize();
            if (a - centre).dot(out) < 0.0 {
                out = -out;
            }
            if let Some(body) = &self.body {
                let Some(d) = reach(a, b, out, body)? else { return Ok(None) };
                found = Some(found.map_or(d, |f: f64| f.min(d)));
                continue;
            }
            let m = *normal.get_or_insert(out);
            let along = out.dot(m);
            if t.dot(m).abs() > 1e-9 || along.abs() < 1e-9 {
                return Ok(None);
            }
            let d = (self.point + m * self.offset - a).dot(m) / along;
            match found {
                Some(f) if (f - d).abs() > 1e-9 => return Ok(None),
                _ => found = Some(d),
            }
        }
        Ok(found)
    }
}

/// A curved face moved in by `d` at its straight `chosen` edges: cut off by the plane `d` in from each, normal to its
/// outward move direction (live c2-cov2-surface-extend-ruled-enclose-thicken's Extend blind curvature opposite: a quarter
/// cylinder 10 mm in from its end line keeps 60°, its end at x + 10 mm). None where an edge isn't straight or the cut
/// leaves other than one face.
fn trim_curved(face: &Shape, chosen: &[Shape], d: f64) -> FResult<Option<Shape>> {
    if chosen.is_empty() {
        return Ok(None);
    }
    let [u0, u1, v0, v1] = face.uv_bounds()?;
    let inner = face.point_at_uv(0.5 * (u0 + u1), 0.5 * (v0 + v1))?;
    let mut out = face.clone();
    for e in chosen {
        if !matches!(e.edge_info()?.curve, k::Curve::Line { .. }) {
            return Ok(None);
        }
        let (a, b) = e.endpoints()?;
        let mid = 0.5 * (a + b);
        let mut m = (b - a).normalize().cross(face.normal_at_point(mid)?).normalize();
        if (inner - mid).dot(m) > 0.0 {
            m = -m;
        }
        let cut = mid - m * d;
        let pieces = k::split_by_plane(&out, &k::Plane::from_normal(cut, m))?.shape.faces();
        let mut kept = pieces.into_iter().filter(|f| f.centroid().is_ok_and(|c| (c - cut).dot(m) < 0.0));
        let (Some(f), None) = (kept.next(), kept.next()) else { return Ok(None) };
        out = f;
    }
    Ok(Some(out))
}

/// A curved face's `chosen` edges moved along it up to the target plane (live c2-surf-intro-moveboundary's Move boundary
/// 1: a tube's end circle up to a face across it, the tube cut back there): carried on past them, then cut by the plane,
/// what lies beyond it in their move direction dropped. None where the cut leaves other than one face.
fn curved_up_to(face: &Shape, chosen: &[Shape], t: &UpTo) -> FResult<Option<Shape>> {
    let Some(first) = chosen.first() else { return Ok(None) };
    let i = first.edge_info()?;
    let mid_t = i.first_param + 0.37 * (i.last_param - i.first_param);
    let mid = first.point_at(mid_t)?;
    let [u0, u1, v0, v1] = face.uv_bounds()?;
    let inner = face.point_at_uv(0.5 * (u0 + u1), 0.5 * (v0 + v1))?;
    let mut m = first.tangent_at(mid_t)?.cross(face.normal_at_point(mid)?).normalize();
    if (inner - mid).dot(m) > 0.0 {
        m = -m;
    }
    let failed = |_| FeatureError::new(crate::regen::custom_features::error_text(t.failed));
    let bb = face.bounding_box(false)?;
    if let Some(target) = &t.face {
        // The piece the face's other edges lie on (a seam the cut crosses on none), of the face carried on past the picked
        // edges and cut by the target.
        let others: Vec<Vec<DVec3>> = face
            .edges()
            .iter()
            .filter(|e| !chosen.iter().any(|c| c.is_same(e)))
            .filter_map(|e| e.edge_info().ok().and_then(|i| (1..6).map(|j| e.point_at(i.first_param + j as f64 / 6.0 * (i.last_param - i.first_param)).ok()).collect()))
            .collect();
        let reach = k::distance(face, target)?.distance;
        let grown = k::extend_face_at(face, chosen, 2.0 * reach + bb.diagonal()).map_err(failed)?;
        let pieces = k::split(std::slice::from_ref(&grown), std::slice::from_ref(target), &k::BooleanOptions::default())?.shape.faces();
        if pieces.len() < 2 {
            return Ok(None);
        }
        let tol = 1e-7 * bb.diagonal().max(1e-3);
        let whole = |f: &Shape| others.iter().filter(|ps| ps.iter().all(|&p| k::make_vertex(p).and_then(|v| k::distance(&v, f)).is_ok_and(|d| d.distance < tol))).count();
        let counts: Vec<usize> = pieces.iter().map(whole).collect();
        let most = counts.iter().copied().max().unwrap_or(0);
        if most == 0 || counts.iter().filter(|&&c| c == most).count() != 1 {
            return Ok(None);
        }
        return Ok(pieces.into_iter().zip(counts).find(|(_, c)| *c == most).map(|(f, _)| f));
    }
    let mut n = t.normal.unwrap_or(m);
    if n.dot(m) < 0.0 {
        n = -n;
    }
    let at = t.point + n * t.offset;
    let past = (at - mid).dot(n);
    let grown = if past > 0.0 { k::extend_face_at(face, chosen, 2.0 * past + bb.diagonal()).map_err(failed)? } else { face.clone() };
    let pieces = k::split_by_plane(&grown, &k::Plane::from_normal(at, n))?.shape.faces();
    let mut kept = pieces.into_iter().filter(|f| f.centroid().is_ok_and(|c| (c - at).dot(n) < 0.0));
    let (Some(f), None) = (kept.next(), kept.next()) else { return Ok(None) };
    Ok(Some(f))
}

/// How far the straight edge `a`–`b` moves along `m` (in its face's plane) to first touch `body`: the nearest point along
/// `m` of the strip it sweeps out that lies in the body (its common with the strip, its edges sampled). None: it misses.
fn reach(a: DVec3, b: DVec3, m: DVec3, body: &Shape) -> FResult<Option<f64>> {
    let bb = body.bounding_box(false)?;
    let far = 2.0 * ((a - bb.center()).length() + bb.size().length());
    let (c, d) = (b + m * far, a + m * far);
    let strip = k::make_face_from_wire(&k::make_wire(&[k::make_line(a, b)?, k::make_line(b, c)?, k::make_line(c, d)?, k::make_line(d, a)?])?, true)?;
    let common = k::common(&strip, body)?.shape;
    let mut near: Option<f64> = None;
    for e in common.edges() {
        let i = e.edge_info()?;
        for j in 0..=16 {
            let t = (e.point_at(i.first_param + (i.last_param - i.first_param) * j as f64 / 16.0)? - a).dot(m);
            near = Some(near.map_or(t, |n: f64| n.min(t)));
        }
    }
    Ok(near.filter(|d| *d > 1e-9))
}

/// A boundary edge of a planar face, in the boundary's direction.
enum Side {
    /// Through the point, along the unit direction.
    Line(DVec3, DVec3),
    /// On the circle (centre, radius), turning by `turn` (+1 / -1) about the
    /// plane normal from its start to its end.
    Arc { c: DVec3, r: f64, turn: f64 },
}

/// A planar face bounded by straight edges and circular arcs with `chosen`
/// straight edges moved out by `d` in its plane; their neighbours run on (or
/// back) to meet them: lines along themselves, arcs along their tangent
/// (along their circle with `curvature`, and when trimmed) (qa5 SF5, SF6: a
/// boundary surface's straight B-spline edge between two arcs). None when the face
/// has another kind of boundary edge or a chosen edge isn't straight.
/// The new face, and per new edge its middle and the boundary edge it comes
/// from (None for an arc's tangent extension).
type MovedFace = (Shape, Vec<(DVec3, Option<Shape>)>);

fn move_polygon_edges(face: &Shape, outer: &Shape, chosen: &[Shape], d: f64, curvature: bool) -> FResult<Option<MovedFace>> {
    let Some(pl) = face.face_plane()? else { return Ok(None) };
    let n = pl.normal.normalize();
    let chain = order_chain(&outer.edges(), 1e-7)?;
    let mut sides: Vec<Side> = Vec::new();
    let mut pts: Vec<DVec3> = Vec::new();
    let mut moved: Vec<bool> = Vec::new();
    for (e, reversed) in &chain {
        let info = e.edge_info()?;
        // In the chain's direction (order_chain walks endpoints()).
        let (s, t) = e.endpoints()?;
        let (a, b) = if *reversed { (t, s) } else { (s, t) };
        // Straight: a line, or any curve on its chord within 0.1 µm (a
        // boundary surface's straight B-spline edge).
        let chord = info.end - info.start;
        let straight = matches!(info.curve, k::Curve::Line { .. })
            || chord.length() > 1e-12 && {
                let off = |i: u32| -> FResult<f64> { Ok((e.point_at(info.first_param + (info.last_param - info.first_param) * i as f64 / 8.0)? - info.start).cross(chord.normalize()).length()) };
                (1..8).map(off).collect::<FResult<Vec<f64>>>()?.iter().all(|&o| o < 1e-7)
            };
        let is_chosen = chosen.iter().any(|c| c.is_same(e));
        let side = match info.curve {
            _ if straight => Side::Line(a, (b - a).normalize()),
            k::Curve::Circle { center, radius, .. } if !is_chosen && !info.closed => {
                let mid = e.point_at((info.first_param + info.last_param) * 0.5)?;
                let turn = if (a - center).cross(mid - center).dot(n) >= 0.0 { 1.0 } else { -1.0 };
                Side::Arc { c: center, r: radius, turn }
            }
            _ => return Ok(None),
        };
        pts.push(a);
        sides.push(side);
        moved.push(is_chosen);
    }
    let centre = pts.iter().copied().sum::<DVec3>() / pts.len() as f64;
    for (i, side) in sides.iter_mut().enumerate() {
        if let (true, Side::Line(a, t)) = (moved[i], &*side) {
            let mut out = t.cross(n).normalize();
            if (*a - centre).dot(out) < 0.0 {
                out = -out;
            }
            *side = Side::Line(*a + out * d, *t);
        }
    }
    // Corner i, where side i-1 meets side i (in the plane): the end of side
    // i-1, the start of side i, and a straight piece between them where an
    // arc is extended along its tangent (live's default, "Maintain
    // curvature" off) to a line moved out.
    let m = sides.len();
    let (mut ends, mut starts, mut bridges) = (vec![DVec3::ZERO; m], vec![DVec3::ZERO; m], vec![None; m]);
    let line_meets_circle = |p: DVec3, u: DVec3, c: DVec3, r: f64, near: DVec3| -> Option<DVec3> {
        let f = p - c;
        let (bq, cq) = (f.dot(u), f.length_squared() - r * r);
        let disc = bq * bq - cq;
        (disc >= 0.0).then(|| {
            let [x, y] = [-bq - disc.sqrt(), -bq + disc.sqrt()].map(|s| p + u * s);
            if x.distance(near) <= y.distance(near) { x } else { y }
        })
    };
    let line_meets_line = |p: DVec3, u: DVec3, q: DVec3, v: DVec3| -> Option<DVec3> {
        let w = u.cross(v);
        (w.length() >= 1e-12).then(|| p + u * ((q - p).cross(v).dot(w) / w.length_squared()))
    };
    for i in 0..m {
        let j = (i + m - 1) % m;
        let v = pts[i];
        let (end, start, bridge) = if !moved[i] && !moved[j] {
            (v, v, None)
        } else {
            match (&sides[j], &sides[i]) {
                // Collinear neighbours: the corner stays on the moved line.
                (Side::Line(p, u), Side::Line(q, w)) => {
                    let x = line_meets_line(*p, *u, *q, *w).unwrap_or(if moved[i] { *q } else { *p });
                    (x, x, None)
                }
                (Side::Arc { c, r, turn }, Side::Line(q, w)) | (Side::Line(q, w), Side::Arc { c, r, turn }) => {
                    let arc_first = matches!(sides[j], Side::Arc { .. });
                    // Out: past the arc's end, along its tangent there (or on
                    // round its circle with Maintain curvature). In: back
                    // along the circle.
                    let tangent = n.cross(v - *c).normalize() * *turn;
                    let along = line_meets_line(v, tangent, *q, *w);
                    let outward = d > 0.0;
                    if outward && !curvature {
                        let Some(t) = along else { return Ok(None) };
                        if arc_first { (v, t, Some((v, t))) } else { (t, v, Some((t, v))) }
                    } else {
                        let Some(x) = line_meets_circle(*q, *w, *c, *r, v) else { return Ok(None) };
                        (x, x, None)
                    }
                }
                _ => (v, v, None),
            }
        };
        ends[j] = end;
        starts[i] = start;
        bridges[i] = bridge;
    }
    // In the face's plane, so that consecutive pieces share their vertices.
    let at = |p: DVec3| pl.to_local(p);
    let mut segs = Vec::with_capacity(2 * m);
    let mut from = Vec::with_capacity(2 * m);
    for i in 0..m {
        if let Some((a, b)) = bridges[i] {
            segs.push(k::Segment2d::Line { a: at(a), b: at(b) });
            from.push(((a + b) * 0.5, None));
        }
        let (a, b) = (starts[i], ends[i]);
        segs.push(match &sides[i] {
            Side::Line(..) => {
                from.push(((a + b) * 0.5, Some(chain[i].0.clone())));
                k::Segment2d::Line { a: at(a), b: at(b) }
            }
            Side::Arc { c, turn, .. } => {
                // The arc's middle, turning the same way as the original.
                let (x, y) = ((a - *c).normalize(), n.cross((a - *c).normalize()) * *turn);
                let mut sweep = ((b - *c).dot(y)).atan2((b - *c).dot(x));
                if sweep <= 0.0 {
                    sweep += std::f64::consts::TAU;
                }
                let h = sweep * 0.5;
                let mid = *c + (x * h.cos() + y * h.sin()) * (a - *c).length();
                from.push((mid, Some(chain[i].0.clone())));
                k::Segment2d::Arc3 { a: at(a), mid: at(mid), b: at(b) }
            }
        });
    }
    let wire = k::make_wire_2d(&pl, &segs)?;
    Ok(Some((k::make_face(&pl, &wire, &[])?, from)))
}

/// The moved surface's edges keep the names of the edges they come from (a
/// later Move boundary of the same edge still finds it, qa5 SF6); an arc's
/// tangent extension is named after them.
fn keep_edge_names(body: &mut Body, old: &Body, from: &[(DVec3, Option<Shape>)]) -> FResult<()> {
    let old_edges = old.shape.edges();
    let mut extra = old.edges.len() as u16;
    for (k, e) in body.shape.edges().iter().enumerate() {
        let info = e.edge_info()?;
        let mid = e.point_at((info.first_param + info.last_param) * 0.5)?;
        let Some((_, src)) = from.iter().min_by(|a, b| a.0.distance(mid).total_cmp(&b.0.distance(mid))) else { continue };
        match src.as_ref().and_then(|s| old_edges.iter().position(|o| o.is_same(s))) {
            Some(i) => body.edges[k] = old.edges[i].clone(),
            None => {
                body.edges[k] = Arc::new(TopoName::Boundary { face: old.faces[0].clone(), ordinal: extra });
                extra += 1;
            }
        }
    }
    Ok(())
}

// ------------------------------------------------------------------ boundary surface

/// Onshape's BSURF_PROFILE_ENDS_MISMATCH (live L28).
const BSURF_ENDS: &str = "Could not extract boundary profiles matching at end points.";

/// Whether two edges are one: the same shape, or the same ends and middle (a sketch entity's edge is made anew each time
/// it is read).
pub(super) fn same_edge(a: &Shape, b: &Shape) -> bool {
    if a.is_same(b) {
        return true;
    }
    let (Ok((a0, a1)), Ok((b0, b1)), Some(am), Some(bm)) = (a.endpoints(), b.endpoints(), edge_mid(a), edge_mid(b)) else { return false };
    let tol = 1e-9;
    am.distance(bm) < tol && ((a0.distance(b0) < tol && a1.distance(b1) < tol) || (a0.distance(b1) < tol && a1.distance(b0) < tol))
}

/// An edge's midpoint (by parameter).
fn edge_mid(e: &Shape) -> Option<DVec3> {
    let i = e.edge_info().ok()?;
    e.point_at(0.5 * (i.first_param + i.last_param)).ok()
}

/// The normal of a profile's sketch plane, else of the plane its edges lie in (none for a straight or non-planar one).
fn profile_normal(ev: &EvalCtx, refs: &[Reference], edges: &[Shape]) -> Option<DVec3> {
    let sketch = refs.iter().find_map(|r| match r {
        Reference::SketchEntity { sketch, .. } | Reference::Sketch(sketch) => ev.ctx.sketch(*sketch).map(|s| s.frame.normal),
        _ => None,
    });
    if sketch.is_some() {
        return sketch;
    }
    let mut pts = Vec::new();
    for e in edges {
        let Ok(i) = e.edge_info() else { continue };
        pts.extend((0..=8).filter_map(|j| e.point_at(i.first_param + (i.last_param - i.first_param) * j as f64 / 8.0).ok()));
    }
    let o = *pts.first()?;
    let size = pts.iter().map(|p| p.distance(o)).fold(0.0, f64::max);
    let n = pts.iter().flat_map(|a| pts.iter().map(move |b| (*a - o).cross(*b - o))).max_by(|x, y| x.length_squared().total_cmp(&y.length_squared()))?;
    if n.length() < 1e-6 * size * size {
        return None;
    }
    let n = n.normalize();
    pts.iter().all(|p| (*p - o).dot(n).abs() < 1e-6 * size.max(1e-3)).then_some(n)
}

/// The face an edge sweeps along `d` on the side away from `centre` (a patch held tangent to it leaves the edge along
/// `d`, towards `centre`).
/// Live's INFO where a boundary surface's conditions can't all hold (c2-surf-workshop-pipe).
const BSURF_RELAXED: &str = "Boundary condition tolerances had to be relaxed to construct a surface.";

/// Whether two held sides of a boundary surface meet at a corner where their supports' normals are more than 2e-5 rad
/// (~0.0011°) apart (a support without a normal there, as on a cone's apex, holds nothing to disagree with).
fn held_corners_disagree(held: &[k::FillEdge]) -> bool {
    held.iter().enumerate().any(|(i, a)| {
        held[i + 1..].iter().any(|b| {
            let (Some(fa), Some(fb)) = (&a.support, &b.support) else { return false };
            let (Ok((a0, a1)), Ok((b0, b1))) = (a.edge.endpoints(), b.edge.endpoints()) else { return false };
            [a0, a1].into_iter().filter(|p| [b0, b1].iter().any(|q| q.distance(*p) < 1e-6)).any(|p| match (fa.normal_at_point(p), fb.normal_at_point(p)) {
                (Ok(na), Ok(nb)) => na.dot(nb).abs().min(1.0).acos() > 2e-5,
                _ => false,
            })
        })
    })
}

fn swept_behind(e: &Shape, d: DVec3, centre: DVec3) -> FResult<Shape> {
    let mid = edge_mid(e).unwrap_or(centre);
    let away = if d.dot(centre - mid) > 0.0 { -d } else { d };
    let length = e.edge_info().map_or(1e-3, |i| i.length.max(1e-6));
    k::extrude(e, away * length)?.shape.faces().into_iter().next().ok_or_else(|| FeatureError::new(BSURF_FAILED))
}

/// The two free ends of a chain of edges.
fn chain_ends(edges: &[Shape]) -> Option<(DVec3, DVec3)> {
    let pts: Vec<DVec3> = edges.iter().filter_map(|e| e.endpoints().ok()).flat_map(|(a, b)| [a, b]).collect();
    let free: Vec<DVec3> = pts.iter().copied().filter(|p| pts.iter().filter(|q| q.distance(*p) < 1e-7).count() == 1).collect();
    match free.as_slice() {
        [a, b] => Some((*a, *b)),
        _ => None,
    }
}

/// The line joining the ends of `a` and `b` that `across` doesn't, when `across` runs from an end of one to an end of
/// the other.
fn across_ends(a: &[Shape], b: &[Shape], across: &[Shape]) -> Option<Shape> {
    let ((a0, a1), (b0, b1), (c0, c1)) = (chain_ends(a)?, chain_ends(b)?, chain_ends(across)?);
    let on = |p: DVec3| p.distance(c0) < 1e-7 || p.distance(c1) < 1e-7;
    let far = |p: DVec3, q: DVec3| match (on(p), on(q)) {
        (true, false) => Some(q),
        (false, true) => Some(p),
        _ => None,
    };
    let (fa, fb) = (far(a0, a1)?, far(b0, b1)?);
    (fa.distance(fb) > 1e-7).then(|| k::make_line(fa, fb).ok()).flatten()
}

/// The Coons patch of two profiles and the straight lines joining their nearer ends: the surface ruled between them.
fn ruled_coons(a: &[Shape], b: &[Shape]) -> Option<Shape> {
    let ((a0, a1), (b0, b1)) = (chain_ends(a)?, chain_ends(b)?);
    let (b0, b1) = if a0.distance(b0) + a1.distance(b1) <= a0.distance(b1) + a1.distance(b0) { (b0, b1) } else { (b1, b0) };
    let sides = [a.to_vec(), b.to_vec(), vec![k::make_line(a0, b0).ok()?], vec![k::make_line(a1, b1).ok()?]];
    k::coons_surface(&sides).ok().map(|r| r.shape)
}

/// Each profile cut where the other direction's profiles meet it inside, and kept between those meetings: live trims
/// a profile that runs past the one it meets (c2-surf-workshop-britatap's Bridge patch - Top: its blend curve starts
/// half way along the pipe's edge, its sketch curve runs past the head's edge). Each piece with the edge it's from.
fn trim_profiles(own: &[Vec<Shape>], other: &[Vec<Shape>]) -> FResult<Vec<Vec<(Shape, Shape)>>> {
    let tools: Vec<&Shape> = other.iter().flatten().collect();
    own.iter().map(|chain| {
        let whole: Vec<(Shape, Shape)> = chain.iter().map(|e| (e.clone(), e.clone())).collect();
        let Some(ends) = chain_ends(chain) else { return Ok(whole) };
        let touches: Vec<DVec3> = chain.iter().flat_map(|e| tools.iter().filter_map(|t| k::distance(e, t).ok().filter(|d| d.distance < 1e-7).map(|d| d.point_a))).collect();
        let inner: Vec<DVec3> = touches.iter().copied().filter(|p| p.distance(ends.0) > 1e-6 && p.distance(ends.1) > 1e-6).collect();
        if inner.is_empty() {
            return Ok(whole);
        }
        let cuts: Vec<Shape> = inner.iter().map(|p| k::make_vertex(*p)).collect::<Result<_, _>>()?;
        let mut pieces: Vec<(Shape, Shape)> = Vec::new();
        for e in chain {
            let (a, b) = e.endpoints()?;
            let at: Vec<Shape> = inner.iter().zip(&cuts).filter(|(p, c)| p.distance(a) > 1e-6 && p.distance(b) > 1e-6 && k::distance(e, c).is_ok_and(|d| d.distance < 1e-7)).map(|(_, c)| c.clone()).collect();
            let parts = if at.is_empty() { vec![e.clone()] } else { k::split(std::slice::from_ref(e), &at, &Default::default())?.shape.edges() };
            pieces.extend(parts.into_iter().map(|p| (p, e.clone())));
        }
        // The overhangs: a piece with an end that no other piece and no meeting holds, until none is left.
        let held = |q: DVec3, p: &Shape, pieces: &[(Shape, Shape)]| {
            touches.iter().any(|t| t.distance(q) < 1e-6) || pieces.iter().any(|(o, _)| !o.is_same(p) && o.endpoints().is_ok_and(|(c, d)| c.distance(q) < 1e-6 || d.distance(q) < 1e-6))
        };
        while let Some(i) = pieces.iter().position(|(p, _)| p.endpoints().is_ok_and(|(a, b)| !held(a, p, &pieces) || !held(b, p, &pieces))) {
            pieces.remove(i);
        }
        Ok(if pieces.is_empty() { whole } else { pieces })
    }).collect()
}

/// Onshape's BSURF_OPEN_CHAIN (live BD2).
const BSURF_OPEN_CHAIN: &str = "Boundary surface profiles should form G1-continuous open chains.";

/// The face a sheet's free edge bounds (getAdjacentFacesOfWireProfiles: a solid's edge, between two faces, has none).
fn laminar_face(ev: &EvalCtx, edge: &Shape) -> Option<Shape> {
    (edge_face_count(ev, edge) == 1).then(|| adjacent_face(ev, edge)).flatten()
}

/// bsurf.fs createProfileConditions: each row's condition must find what it needs (live bsurf-g1 b1/b2, ui-parity
/// fb55-bnd-block-edges): Match tangent / curvature the faces picked or a sheet's face along the profile, a direction
/// condition its direction. The first row's errors name the start, the others the end (live
/// bsurf-condition-texts-1201).
fn profile_conditions(ev: &EvalCtx) -> FResult<()> {
    for (array, ents, cond, reference, direction) in [("uProfilesArray", "uProfileEntities", "uCondition", "uReference", "uDirection"), ("vProfilesArray", "vProfileEntities", "vCondition", "vReference", "vDirection")] {
        for (i, item) in ev.params.array(array).iter().enumerate() {
            let which = if i == 0 { "Start" } else { "End" };
            let edges = curve_edges(ev, item.query(ents))?;
            if edges.is_empty() {
                continue;
            }
            match item.enum_(cond) {
                "MATCH_TANGENT" | "MATCH_CURVATURE" if ev.resolve_faces(item.query(reference)).is_empty() && !edges.iter().any(|e| laminar_face(ev, e).is_some()) => {
                    return crate::regen::eval::err_at(&[array], format!("{which} profile has no adjacent faces to match tangent or curvature to."));
                }
                "TANGENT_DIRECTION" | "NORMAL_DIRECTION" if item.query(direction).first().and_then(|r| ev.resolve_direction(r)).is_none() => {
                    return crate::regen::eval::err_at(&[array], format!("Select direction for {} profile tangency.", which.to_lowercase()));
                }
                _ => {}
            }
        }
    }
    Ok(())
}

pub fn boundary_surface(ev: &mut EvalCtx) -> FResult<()> {
    let collect = |ev: &EvalCtx, array: &str, ents: &str, cond: &str, mag: &str| -> FResult<(Vec<Vec<Shape>>, bool, Vec<f64>)> {
        let mut out = Vec::new();
        let mut conditions = false;
        let mut magnitudes = Vec::new();
        for item in ev.params.array(array) {
            let edges = curve_edges(ev, item.query(ents))?;
            if !edges.is_empty() {
                out.push(edges);
                magnitudes.push(ev.eval_num_in(item, mag, crate::params::NumKind::Real).unwrap_or(1.0));
            }
            conditions |= !matches!(item.enum_(cond), "" | "DEFAULT");
        }
        Ok((out, conditions, magnitudes))
    };
    let (u, cu, mu) = collect(ev, "uProfilesArray", "uProfileEntities", "uCondition", "uMagnitude")?;
    let (v, cv, mv) = collect(ev, "vProfilesArray", "vProfileEntities", "vCondition", "vMagnitude")?;
    // bsurf.fs: at least two profiles in all.
    if u.len() + v.len() < 2 {
        return crate::regen::eval::err_at(&["uProfilesArray", "vProfilesArray"], "Select edges to specify at least two profiles.");
    }
    profile_conditions(ev)?;
    // Live (audit BD2): closed profiles (a square, a circle) are refused.
    let closed = |es: &[Shape]| -> bool {
        let pts: Vec<DVec3> = es.iter().filter_map(|e| e.endpoints().ok()).flat_map(|(a, b)| [a, b]).collect();
        !pts.is_empty() && pts.iter().all(|p| pts.iter().filter(|q| q.distance(*p) < 1e-7).count() >= 2)
    };
    if u.iter().chain(&v).any(|es| closed(es)) {
        return err(BSURF_OPEN_CHAIN);
    }
    // Live (ui-parity ahc68-bnd-u): a profile of edges that don't join marks the profiles, its own list and its edges.
    for (array, ents) in [("uProfilesArray", "uProfileEntities"), ("vProfilesArray", "vProfileEntities")] {
        for (i, item) in ev.params.array(array).iter().enumerate() {
            let edges = curve_edges(ev, item.query(ents))?;
            if !edges.is_empty() && order_chain(&edges, 1e-6).is_err() {
                return Err(FeatureError { faulty_items: vec![format!("{array}.{i}.{ents}")], ..FeatureError::at(&[array], BSURF_OPEN_CHAIN) });
            }
        }
    }
    // Live L28: a third profile in a direction is accepted by the list but
    // can't make the network.
    if u.len() > 2 || v.len() > 2 {
        return err("Could not create valid profiles from selections.");
    }
    // Live L28: a V profile must meet the U profiles at their ends (one
    // crossing a U profile in its middle fails), and the other way round.
    let meets_mid = |a: &[Shape], b: &[Shape]| -> bool {
        a.iter().any(|ea| {
            let ends: Vec<DVec3> = ea.endpoints().map(|(p, q)| vec![p, q]).unwrap_or_default();
            b.iter().any(|eb| match k::distance(ea, eb) {
                Ok(d) if d.distance < 1e-7 => ends.iter().all(|e| e.distance(d.point_a) > 1e-6),
                _ => false,
            })
        })
    };
    if !u.is_empty() && !v.is_empty() && u.iter().any(|pu| v.iter().any(|pv| meets_mid(pu, pv) && meets_mid(pv, pu))) {
        return err(BSURF_ENDS);
    }
    let (u, v, pieces) = if u.len() == 2 && v.len() == 2 {
        let (tu, tv) = (trim_profiles(&u, &v)?, trim_profiles(&v, &u)?);
        let only = |t: &[Vec<(Shape, Shape)>]| t.iter().map(|c| c.iter().map(|(p, _)| p.clone()).collect()).collect::<Vec<Vec<Shape>>>();
        (only(&tu), only(&tv), tu.into_iter().chain(tv).flatten().collect::<Vec<_>>())
    } else {
        let pieces = u.iter().chain(&v).flatten().map(|e| (e.clone(), e.clone())).collect::<Vec<_>>();
        (u, v, pieces)
    };
    // Matched rows' edges held tangent (or in curvature) to their reference faces, else to the faces they bound.
    let mut held: Vec<k::FillEdge> = Vec::new();
    let mut unheld = false;
    let mids: Vec<DVec3> = pieces.iter().filter_map(|(p, _)| edge_mid(p)).collect();
    let centre = mids.iter().sum::<DVec3>() / mids.len().max(1) as f64;
    for (array, ents, cond, reference, direction) in [("uProfilesArray", "uProfileEntities", "uCondition", "uReference", "uDirection"), ("vProfilesArray", "vProfileEntities", "vCondition", "vReference", "vDirection")] {
        for item in ev.params.array(array) {
            let continuity = match item.enum_(cond) {
                "" | "DEFAULT" => continue,
                "MATCH_TANGENT" => k::Continuity::Tangent,
                "MATCH_CURVATURE" => k::Continuity::Curvature,
                // bsurf.fs createProfileConditions: the patch leaves the profile along its sketch plane's normal, or
                // along the picked direction: held tangent to the profile swept that way, behind it.
                c @ ("NORMAL_TO_PROFILE" | "TANGENT_DIRECTION") => {
                    let edges = curve_edges(ev, item.query(ents))?;
                    let along = if c == "NORMAL_TO_PROFILE" { profile_normal(ev, item.query(ents), &edges) } else { item.query(direction).first().and_then(|r| ev.resolve_direction(r)) };
                    let Some(d) = along.and_then(|d| d.try_normalize()) else {
                        unheld = true;
                        continue;
                    };
                    for e in &edges {
                        for (p, _) in pieces.iter().filter(|(_, from)| same_edge(from, e)) {
                            held.push(k::FillEdge { edge: p.clone(), support: Some(swept_behind(p, d, centre)?), continuity: k::Continuity::Tangent });
                        }
                    }
                    continue;
                }
                _ => {
                    unheld = true;
                    continue;
                }
            };
            let faces: Vec<Shape> = ev.resolve_faces(item.query(reference)).iter().map(|&(bi, fi)| ev.face_shape(bi, fi)).collect::<FResult<_>>()?;
            for e in curve_edges(ev, item.query(ents))? {
                match faces.iter().find(|f| f.index_of(&e, ShapeType::Edge).is_some()).cloned().or_else(|| laminar_face(ev, &e)) {
                    Some(support) => held.extend(pieces.iter().filter(|(_, from)| same_edge(from, &e)).map(|(p, _)| k::FillEdge { edge: p.clone(), support: Some(support.clone()), continuity })),
                    None => unheld = true,
                }
            }
        }
    }
    if (cu || cv) && !u.is_empty() && !v.is_empty() && unheld {
        ev.warnings.push("Boundary conditions are not applied yet; profiles are matched by position".into());
    }
    // Live (c2-surf-workshop-pipe's Boundary surfaces - Top / - Bottom, INFO): two held sides meeting at a corner where
    // their supports' tangent planes differ can't both hold there; live relaxes its tolerances and says so. Those
    // corners are 0.0013-0.021° apart, the held corners of every OK boundary surface in the corpus within 0.00025°
    // (britatap's Bridge patches, singularities').
    if held_corners_disagree(&held) {
        ev.infos.push(BSURF_RELAXED.into());
    }
    let shape = if !u.is_empty() && !v.is_empty() {
        // Four-sided (or three-sided) patch through all boundary curves. Live
        // L28: one U and one V meeting at an end give the patch the U profile
        // sweeps along the V one; its other two sides are the profiles moved
        // to each other's far end.
        let mut all: Vec<Shape> = u.iter().chain(v.iter()).flatten().cloned().collect();
        let meet_at_end = |a: &[Shape], b: &[Shape]| match (chain_ends(a), chain_ends(b)) {
            (Some(ea), Some(eb)) => [ea.0, ea.1].iter().any(|p| [eb.0, eb.1].iter().any(|q| p.distance(*q) < 1e-7)),
            _ => false,
        };
        let mut sides: Option<[Vec<Shape>; 4]> = match (u.as_slice(), v.as_slice()) {
            ([u0, u1], [v0, v1]) => Some([u0.clone(), u1.clone(), v0.clone(), v1.clone()]),
            // Two profiles meeting at an end and one across their other ends: a three-sided patch, its fourth side the
            // point where the two meet (c2-surfaces-lofts-projected's Boundary surface 1: live 1/3/3, 259.97 mm2).
            ([u0, u1], [v0]) if meet_at_end(u0, u1) => Some([u0.clone(), u1.clone(), v0.clone(), Vec::new()]),
            ([u0], [v0, v1]) if meet_at_end(v0, v1) => Some([u0.clone(), Vec::new(), v0.clone(), v1.clone()]),
            // Two profiles apart and one across their ends on one side (live ui-parity fb55-bnd-uv: OK mid-pick): the
            // fourth side is the straight line joining their other ends.
            ([u0, u1], [v0]) => across_ends(u0, u1, v0).map(|l| [u0.clone(), u1.clone(), v0.clone(), vec![l]]),
            ([u0], [v0, v1]) => across_ends(v0, v1, u0).map(|l| [u0.clone(), vec![l], v0.clone(), v1.clone()]),
            _ => None,
        };
        for e in sides.iter().flatten().flatten() {
            if !all.iter().any(|a| a.is_same(e)) {
                all.push(e.clone());
            }
        }
        if let ([pu], [pv]) = (u.as_slice(), v.as_slice()) {
            let (Some(eu), Some(ev_)) = (chain_ends(pu), chain_ends(pv)) else { return err(BSURF_ENDS) };
            // Live bs146-u-v-one-each: one U and one V profile that don't meet fail BSURF_PROFILE_MISMATCH, both fields ok.
            let Some((cu, cv)) = [eu.0, eu.1].into_iter().flat_map(|a| [(a, ev_.0), (a, ev_.1)]).find(|(a, b)| a.distance(*b) < 1e-7) else { return err(BSURF_ENDS) };
            let far = |ends: (DVec3, DVec3), c: DVec3| if ends.0.distance(c) < 1e-7 { ends.1 } else { ends.0 };
            let moved = |edges: &[Shape], by: DVec3| -> FResult<Vec<Shape>> { edges.iter().map(|e| Ok(k::transform(e, &k::Transform::Translate(by), true)?.shape)).collect() };
            let (pu1, pv1) = (moved(pu, far(ev_, cv) - cv)?, moved(pv, far(eu, cu) - cu)?);
            all.extend(pu1.iter().chain(&pv1).cloned());
            sides = Some([pu.clone(), pu1, pv.clone(), pv1]);
        }
        // Live: the bilinearly blended Coons patch of the four sides (c2-surf-workshop-boundary's Boundary surface 1).
        let at = |e: &Shape| held.iter().find(|h| h.edge.is_same(e)).cloned().unwrap_or(k::FillEdge { edge: e.clone(), support: None, continuity: k::Continuity::Position });
        // Sides held to faces: the Coons patch blended by cubic Hermite across them (britatap's Bridge patch - Top).
        let magnitudes = [mu.first(), mu.get(1).or(mu.first()), mv.first(), mv.get(1).or(mv.first())].map(|m| m.copied().unwrap_or(1.0));
        let coons = if ev.ctx.legacy_revolve_edge_directions { k::coons_surface_held_old } else { k::coons_surface_held };
        let held_coons = sides.as_ref().filter(|s| !held.is_empty() && s.iter().all(|x| !x.is_empty())).and_then(|s| coons(&s.clone().map(|side| side.iter().map(at).collect()), magnitudes).ok());
        match (sides.as_ref().filter(|_| !cu && !cv).map(k::coons_surface), held_coons) {
            (Some(Ok(r)), _) | (_, Some(r)) => r.shape,
            _ => {
                let boundary: Vec<k::FillEdge> = all.iter().map(at).collect();
                let free: Vec<k::FillEdge> = all.into_iter().map(|e| k::FillEdge { edge: e, support: None, continuity: k::Continuity::Position }).collect();
                // (Profiles that don't close a boundary (two parallel U and one V) fill to an invalid sheet: refused.)
                let valid = |b: &[k::FillEdge]| k::fill_surface(b, &[]).ok().map(|r| r.shape).filter(|r| r.is_valid());
                match valid(&boundary) {
                    Some(r) => r,
                    None if !held.is_empty() => {
                        let r = valid(&free).ok_or_else(|| FeatureError::new(BSURF_FAILED))?;
                        if !ev.warnings.iter().any(|w| w.starts_with("Boundary conditions are not applied")) {
                            ev.warnings.push("Boundary conditions are not applied yet; profiles are matched by position".into());
                        }
                        r
                    }
                    None => return err(BSURF_FAILED),
                }
            }
        }
    } else {
        let profiles = if u.is_empty() { &v } else { &u };
        let sections: Vec<Shape> = profiles.iter().map(|es| k::make_wire(&order_chain(es, 1e-6)?.into_iter().map(|(e, _)| e).collect::<Vec<_>>()).map_err(|_| FeatureError::new(BSURF_FAILED))).collect::<FResult<_>>()?;
        // The first and last rows' conditions are the loft's end conditions
        // (loft.fs createProfileConditions; live L28's planar-profile text).
        let (array, ents, ids, faces) = if u.is_empty() {
            ("vProfilesArray", "vProfileEntities", ["vCondition", "vMagnitude", "vDirection"], "vReference")
        } else {
            ("uProfilesArray", "uProfileEntities", ["uCondition", "uMagnitude", "uDirection"], "uReference")
        };
        let items: Vec<crate::params::ParamValues> = ev.params.array(array).iter().filter(|i| !i.query(ents).is_empty()).cloned().collect();
        let sketch_normal = |ev: &EvalCtx, item: &crate::params::ParamValues| {
            item.query(ents).iter().find_map(|r| match r {
                Reference::SketchEntity { sketch, .. } | Reference::Sketch(sketch) => ev.ctx.sketch(*sketch).map(|s| s.frame.normal),
                _ => None,
            })
        };
        // Live 1668 (j): profiles that cross each other (away from their
        // ends) give no surface.
        let ends_of = |w: &Shape| w.vertices().iter().filter_map(|v| v.vertex_point().ok()).collect::<Vec<_>>();
        for (i, a) in sections.iter().enumerate() {
            for b in &sections[i + 1..] {
                let Ok(d) = k::distance(a, b) else { continue };
                if d.distance < 1e-9 && !ends_of(a).iter().chain(&ends_of(b)).any(|p| p.distance(d.point_a) < 1e-7) {
                    return err(BSURF_SPLINE_FAILED);
                }
            }
        }
        // Live: two profiles without conditions are ruled to each other, point for point along their curves
        // (c2-surf-workshop-bezier: straight across, 5516.59 mm2): the Coons patch with straight sides.
        if let ([a, b], false) = (profiles.as_slice(), cu || cv)
            && let Some(r) = ruled_coons(a, b)
        {
            let names = new_face_names(ev, &r);
            return surface_result(ev, NamedShape::new(r, names));
        }
        let mut opts = k::LoftOptions::default();
        if let ([first, last], [s0, s1]) = (items.as_slice(), sections.as_slice()) {
            opts.start = super::solid_a::loft_end(ev, first, ids, Some(faces), s0, sketch_normal(ev, first), "start")?;
            opts.end = super::solid_a::loft_end(ev, last, ids, Some(faces), s1, sketch_normal(ev, last), "end")?;
            // Match tangent / curvature meets the row's Faces, or else the faces next to its edges (as Loft's).
            opts.start_faces = super::solid_a::match_faces(ev, &mut opts.start, first.query(faces), first.query(ents))?;
            opts.end_faces = super::solid_a::match_faces(ev, &mut opts.end, last.query(faces), last.query(ents))?;
        }
        k::loft(&sections, &opts).map_err(|_| FeatureError::new(BSURF_FAILED))?.shape
    };
    let names = new_face_names(ev, &shape);
    surface_result(ev, NamedShape::new(shape, names))
}

// ------------------------------------------------------------------ ruled surface

/// The first FeatureScript version whose Normal / Tangent ruled surface takes a sketch edge's reference faces
/// (V2923_RULED_SURFACE_PROJECTED_EDGES).
/// The cubic B-spline through `pts` at the parameters `t` (n >= 3), its knots there and its derivatives `d0`, `d1` at
/// the ends (The NURBS Book 9.2.2).
fn spline_through_at(t: &[f64], pts: &[DVec3], d0: DVec3, d1: DVec3) -> FResult<Option<Shape>> {
    let n = pts.len();
    if n < 4 {
        return Ok(None);
    }
    let p = 3;
    let mut knots = vec![t[0]; p + 1];
    knots.extend_from_slice(&t[1..n - 1]);
    knots.extend(std::iter::repeat_n(t[n - 1], p + 1));
    let poles_n = n + 2;
    let mut a = nalgebra::DMatrix::<f64>::zeros(poles_n, poles_n);
    let mut b = nalgebra::DMatrix::<f64>::zeros(poles_n, 3);
    for (r, (&u, q)) in t.iter().zip(pts).enumerate() {
        for (c, v) in basis_at(&knots, p, u).into_iter().enumerate() {
            a[(r, c)] = v;
        }
        for k in 0..3 {
            b[(r, k)] = q[k];
        }
    }
    let (s0, s1) = (p as f64 / (t[1] - t[0]), p as f64 / (t[n - 1] - t[n - 2]));
    (a[(n, 0)], a[(n, 1)]) = (-s0, s0);
    (a[(n + 1, poles_n - 2)], a[(n + 1, poles_n - 1)]) = (-s1, s1);
    for k in 0..3 {
        (b[(n, k)], b[(n + 1, k)]) = (d0[k], d1[k]);
    }
    let Some(x) = a.lu().solve(&b) else { return Ok(None) };
    let poles: Vec<DVec3> = (0..poles_n).map(|r| DVec3::new(x[(r, 0)], x[(r, 1)], x[(r, 2)])).collect();
    let mut distinct: Vec<f64> = Vec::new();
    let mut mults: Vec<u32> = Vec::new();
    for &u in &knots {
        if distinct.last() == Some(&u) {
            *mults.last_mut().unwrap() += 1;
        } else {
            distinct.push(u);
            mults.push(1);
        }
    }
    Ok(Some(k::make_bspline(&poles, None, &distinct, &mults, p as u32, false)?))
}

/// Every degree-`p` basis function of the clamped `knots` at `u` (Cox-de Boor; the last span holds the end).
fn basis_at(knots: &[f64], p: usize, u: f64) -> Vec<f64> {
    let m = knots.len() - 1;
    let end = knots[m];
    let last = knots.iter().rposition(|&x| x < end).unwrap_or(0);
    let mut nb: Vec<f64> = (0..m).map(|i| if (knots[i] <= u && u < knots[i + 1]) || (i == last && u >= end) { 1.0 } else { 0.0 }).collect();
    for d in 1..=p {
        for i in 0..m - d {
            let a = if knots[i + d] > knots[i] { (u - knots[i]) / (knots[i + d] - knots[i]) * nb[i] } else { 0.0 };
            let b = if knots[i + d + 1] > knots[i + 1] { (knots[i + d + 1] - u) / (knots[i + d + 1] - knots[i + 1]) * nb[i + 1] } else { 0.0 };
            nb[i] = a + b;
        }
    }
    nb.truncate(m - p);
    nb
}

const RULED_PROJECTED_EDGES_VERSION: u32 = 2923;

pub fn ruled_surface(ev: &mut EvalCtx) -> FResult<()> {
    let refs = ev.query("edges");
    if refs.is_empty() {
        return crate::regen::eval::err_at(&["edges"], "Select edges and curves to create a ruled surface.");
    }
    // Vertex overrides: (vertex position, item) - applied at matching edge ends.
    let mut overrides: Vec<(DVec3, crate::params::ParamValues)> = Vec::new();
    for item in ev.params.array("vertexOverrides") {
        let Some(r) = item.query("vertex").first() else { continue };
        let Some(p) = ev.resolve_vertex_point(r) else { return err("Cannot resolve entities.") };
        overrides.push((p, item.clone()));
    }
    let edge_refs: Vec<(Shape, Source)> = {
        let mut v = Vec::new();
        for (i, r) in refs.iter().enumerate() {
            for (j, e) in curve_edges(ev, std::slice::from_ref(r))?.into_iter().enumerate() {
                let src = match r {
                    Reference::Edge(n) => Source::Topo(Arc::new(n.clone())),
                    Reference::SketchEntity { sketch, entity } => Source::Sketch { sketch: *sketch, entity: *entity, segment: j as u16 },
                    _ => Source::Index((i * 1000 + j) as u32),
                };
                v.push((e, src));
            }
        }
        v
    };
    let ty = ev.enum_("ruledType").to_string();
    let dist = ev.length("distance")? * if ev.bool("oppositeDirection") { -1.0 } else { 1.0 };
    let vector = match ty.as_str() {
        "ALIGNED_WITH_VECTOR" | "ANGLE_FROM_VECTOR" => {
            let Some(r) = ev.query("axis").first() else { return crate::regen::eval::err_at(&["axis"], "Select a direction to create a ruled surface.") };
            Some(ev.resolve_direction(r).ok_or_else(|| crate::regen::eval::FeatureError::at(&["axis"], "Select a direction to create a ruled surface."))?.normalize())
        }
        _ => None,
    };
    let angle = match ty.as_str() {
        "ANGLE_FROM_VECTOR" => ev.angle("angleFromVector")? * if ev.bool("oppositeAngleFromVector") { -1.0 } else { 1.0 },
        "NORMAL" | "TANGENT" => ev.angle("angle")? * if ev.bool("oppositeAngle") { -1.0 } else { 1.0 },
        _ => 0.0,
    };
    let ref_faces: Vec<Shape> = ev.resolve_faces(ev.query("referenceFaces")).into_iter().map(|(bi, fi)| ev.face_shape(bi, fi)).collect::<FResult<_>>()?;
    let mut pieces = Vec::new();
    let mut piece_names = Vec::new();
    // Before V2923 a sketch edge isn't ruled from the reference faces it lies on but from its sketch's normal (std's
    // RULED_SURFACE_PROJECTED_EDGES; live: c2-surf-intro-ruled's Ruled surface 1, 20 deg from the Right plane's normal).
    let projected = super::solid_a::feature_version(ev.params.text("asVersion")).is_none_or(|v| v >= RULED_PROJECTED_EDGES_VERSION);
    for (e, src) in &edge_refs {
        let sketch_normal = match src {
            Source::Sketch { sketch, .. } => ev.ctx.sketch(*sketch).map(|s| s.frame.normal),
            _ => None,
        };
        let face = if matches!(ty.as_str(), "NORMAL" | "TANGENT") && (projected || sketch_normal.is_none()) {
            ref_faces.iter().find(|f| k::distance(f, e).map(|d| d.distance < 1e-6).unwrap_or(false)).cloned().or_else(|| super::surfaces::adjacent_face(ev, e))
        } else {
            None
        };
        if matches!(ty.as_str(), "NORMAL" | "TANGENT") && face.is_none() && sketch_normal.is_none() {
            return err("Only sketch and face edges can be used for normal and tangent ruled surface.");
        }
        let centroid = face.as_ref().and_then(|f| f.centroid().ok());
        // The ruling at a point and the direction its angle turns from (std's ruledDirection / baseDirection).
        let dir_at = |p: DVec3, t: DVec3| -> FResult<(DVec3, DVec3)> {
            let t = t.normalize_or(DVec3::X);
            let (d, base) = match ty.as_str() {
                "ALIGNED_WITH_VECTOR" => (vector.unwrap_or(DVec3::Z), vector.unwrap_or(DVec3::Z)),
                "ANGLE_FROM_VECTOR" => {
                    let v = vector.unwrap_or(DVec3::Z);
                    let b = (v - t * t.dot(v)).normalize_or(t.any_orthonormal_vector());
                    // Rotate the base direction away from the vector by the angle.
                    let side = t.cross(b);
                    (b * angle.cos() + side * angle.sin(), b)
                }
                _ => {
                    let Some(f) = face.as_ref() else {
                        let n = sketch_normal.unwrap_or(DVec3::Z);
                        let base = if ty == "NORMAL" { n } else { t.cross(n).normalize_or(n) };
                        return Ok(((if angle != 0.0 { DQuat::from_axis_angle(t, angle) * base } else { base }).normalize(), base.normalize()));
                    };
                    let n = f.normal_at_point(p)?;
                    let base = if ty == "NORMAL" {
                        n
                    } else {
                        let mut s = n.cross(t).normalize_or(n);
                        if let Some(c) = centroid
                            && (c - p).dot(s) > 0.0
                        {
                            s = -s;
                        }
                        s
                    };
                    (if angle != 0.0 { DQuat::from_axis_angle(t, angle) * base } else { base }, base)
                }
            };
            Ok((d.normalize(), base.normalize()))
        };
        let info = e.edge_info()?;
        let n = 24;
        let mut dirs = Vec::with_capacity(n + 1);
        let mut pts = Vec::with_capacity(n + 1);
        for i in 0..=n {
            let prm = info.first_param + (info.last_param - info.first_param) * i as f64 / n as f64;
            let p = e.point_at(prm)?;
            dirs.push(dir_at(p, e.tangent_at(prm)?)?.0);
            pts.push(p);
        }
        // std's top-level manipulators (addTopLevelManipulator): on the first edge's first end without a vertex
        // override (a closed edge: its start), the distance along the ruling and, but for Aligned with vector, the
        // angle about the edge's tangent.
        if pieces.is_empty() {
            let closed = (pts[0] - pts[n]).length() < 1e-9;
            let free = [0, n].into_iter().take(if closed { 1 } else { 2 }).find(|&i| !overrides.iter().any(|(q, _)| (*q - pts[i]).length() < 1e-7));
            if let Some(i) = free {
                let t = e.tangent_at(if i == 0 { info.first_param } else { info.last_param })?.normalize_or(DVec3::X);
                let (ruled, base) = dir_at(pts[i], t)?;
                use crate::display::FeatureManipulator as M;
                ev.manipulators.push(("depthManipulator.T.-1".into(), M::Linear { base: pts[i], direction: ruled, offset: dist, min: f64::NEG_INFINITY, max: f64::INFINITY, secondary: false, tangential: false, primary: Some("distance".into()) }));
                if ty != "ALIGNED_WITH_VECTOR" {
                    let tau = std::f64::consts::TAU;
                    // std keeps the sign: the angle modulo a turn, less a turn when negative.
                    let a = angle.rem_euclid(tau) - if angle < 0.0 { tau } else { 0.0 };
                    let primary = if ty == "ANGLE_FROM_VECTOR" { "angleFromVector" } else { "angle" };
                    ev.manipulators.push(("angleManipulator.T.-1".into(), M::Angular { axis_origin: pts[i], axis_direction: t, rotation_origin: pts[i] + base * dist, angle: a, min: -tau, max: tau, secondary: false, primary: Some(primary.into()) }));
                }
            }
        }
        // Ruling vectors, with vertex overrides blended in from the edge ends.
        let mut vecs: Vec<DVec3> = dirs.iter().map(|d| *d * dist).collect();
        let tangents = [e.tangent_at(info.first_param)?, e.tangent_at(info.last_param)?];
        let mut blend_slope = DVec3::ZERO;
        for (end, idx) in [0usize, n].into_iter().enumerate() {
            let p = pts[idx];
            let Some((_, item)) = overrides.iter().find(|(q, _)| (*q - p).length() < 1e-7) else { continue };
            let t = tangents[end].normalize_or(DVec3::X);
            let ovr = item.enum_("overrideType").to_string();
            let target = if ovr == "UP_TO_VERTEX" {
                let Some(b) = item.query("boundaryOverride").first().and_then(|r| ev.resolve_vertex_point(r)) else { return crate::regen::eval::err_at(&["vertexOverrides"], "Select vertex to create ruled surface to.") };
                b - p
            } else {
                let d_len = ev.eval_num_in(item, "distanceOverride", crate::params::NumKind::Length)? * if item.bool("oppositeDirectionOverride") { -1.0 } else { 1.0 };
                let dir = match ovr.as_str() {
                    "ALIGNED_WITH_VECTOR" => {
                        let Some(r) = item.query("axisOverride").first() else { return crate::regen::eval::err_at(&["vertexOverrides"], "Select a direction to create a ruled surface.") };
                        ev.resolve_direction(r).ok_or_else(|| crate::regen::eval::FeatureError::at(&["vertexOverrides"], "Select a direction to create a ruled surface."))?.normalize()
                    }
                    _ => {
                        let f = face.as_ref().cloned().or_else(|| super::surfaces::adjacent_face(ev, e)).ok_or_else(|| crate::regen::eval::FeatureError::at(&["vertexOverrides"], "Normal and tangent overrides not supported when top level is aligned with vector."))?;
                        let nrm = f.normal_at_point(p)?;
                        let base = if ovr == "NORMAL" { nrm } else { nrm.cross(t).normalize_or(nrm) };
                        let a = ev.eval_num_in(item, "angleOverride", crate::params::NumKind::Angle)? * if item.bool("oppositeAngleOverride") { -1.0 } else { 1.0 };
                        (DQuat::from_axis_angle(t, a) * base).normalize()
                    }
                };
                dir * d_len
            };
            let delta = target - vecs[idx];
            blend_slope += delta * if idx == 0 { -1.0 } else { 1.0 } / (info.last_param - info.first_param);
            for (i, v) in vecs.iter_mut().enumerate() {
                let s = i as f64 / n as f64;
                let w = if idx == 0 { 1.0 - s } else { s };
                *v += delta * w;
            }
        }
        let constant = vecs.iter().all(|d| (*d - vecs[0]).length() < 1e-12);
        let res = if constant {
            k::extrude(e, vecs[0])?
        } else {
            let far: Vec<DVec3> = pts.iter().zip(&vecs).map(|(p, d)| *p + *d).collect();
            // On the base edge's own parameters, so the loft rules each base point to its own far point, and with the
            // far curve's own end derivatives, so the surface's normal along its end rulings is the exact one (a
            // Tangent ruled surface off an end ruling: mutualtrim's Ruled surface 3, live's flat square).
            let at: Vec<f64> = (0..=n).map(|i| info.first_param + (info.last_param - info.first_param) * i as f64 / n as f64).collect();
            let ruled_at = |u: f64| -> FResult<DVec3> {
                let p = e.point_at(u)?;
                Ok(p + dir_at(p, e.tangent_at(u)?)?.0 * dist)
            };
            let h = (info.last_param - info.first_param) * 1e-4;
            let (u0, u1) = (info.first_param, info.last_param);
            let d0 = (ruled_at(u0 + h)? * 4.0 - ruled_at(u0)? * 3.0 - ruled_at(u0 + 2.0 * h)?) / (2.0 * h) + blend_slope;
            let d1 = (ruled_at(u1)? * 3.0 - ruled_at(u1 - h)? * 4.0 + ruled_at(u1 - 2.0 * h)?) / (2.0 * h) + blend_slope;
            let far_edge = match spline_through_at(&at, &far, d0, d1)? {
                Some(e) => e,
                None => k::make_interpolated_spline(&far, &[], false)?,
            };
            k::loft(&[k::make_wire(std::slice::from_ref(e))?, k::make_wire(&[far_edge])?], &k::LoftOptions { solid: false, ruled: true, closed: false, ..Default::default() })?
        };
        let nf = res.shape.count(ShapeType::Face);
        for i in 0..nf {
            let role = Role::Side(src.clone());
            piece_names.push(Arc::new(if nf == 1 { TopoName::face(ev.feature, role) } else { TopoName::Split { parent: Arc::new(TopoName::face(ev.feature, role)), by: ev.feature, ordinal: i as u16 } }));
        }
        pieces.push(res.shape);
    }
    let (shape, names) = if pieces.len() == 1 {
        (pieces.remove(0), piece_names)
    } else {
        let c = Shape::compound(&pieces);
        match k::sew(&pieces, 1e-6, false) {
            Ok(r) if r.shape.count(ShapeType::Face) == piece_names.len() => {
                let all: Vec<Shape> = c.faces();
                let names: Vec<Name> = r
                    .shape
                    .faces()
                    .iter()
                    .enumerate()
                    .map(|(i, f)| {
                        let cf = f.centroid().ok();
                        all.iter().position(|g| cf.is_some_and(|cf| g.centroid().map(|gc| (gc - cf).length() < 1e-7).unwrap_or(false))).and_then(|j| piece_names.get(j).cloned()).unwrap_or_else(|| face_name(ev, Role::New(i as u32)))
                    })
                    .collect();
                (r.shape, names)
            }
            _ => (c, piece_names),
        }
    };
    surface_result(ev, NamedShape { names: names_for(&shape, names), shape })
}

// ------------------------------------------------------------------ mutual trim

/// The other set's planar faces that meet `target` as whole planes (a cut ending inside the target runs on to its edges),
/// or None if none meets it.
fn extended_tools(ev: &EvalCtx, target: &Shape, tools: &Shape) -> FResult<Option<Shape>> {
    let mut planes = Vec::new();
    for f in tools.faces() {
        let Some(pl) = f.face_plane().ok().flatten() else { continue };
        if k::section(target, &f).is_ok_and(|r| !r.shape.edges().is_empty()) {
            planes.push(super::helpers_a::big_plane_face(ev, &pl)?);
        }
    }
    Ok(match planes.len() {
        0 => None,
        1 => planes.pop(),
        _ => Some(Shape::compound(&planes)),
    })
}

pub fn mutual_trim(ev: &mut EvalCtx) -> FResult<()> {
    // std mutualTrim.fs: a set of surfaces trimmed against another set (each
    // side's surfaces split by the other side's, one side of the cut kept),
    // then merged into one surface when Merge is on.
    let set = |ev: &EvalCtx, id: &str| -> Vec<usize> {
        let mut v = ev.resolve_bodies(ev.query(id));
        v.dedup();
        v
    };
    let (s1, s2) = (set(ev, "body1"), set(ev, "body2"));
    let msg = crate::regen::custom_features::error_text;
    if s1.is_empty() {
        return crate::regen::eval::err_at(&["body1"], msg("MUTUAL_TRIM_SURFACE_NOT_SELECTED"));
    }
    if s2.is_empty() {
        return crate::regen::eval::err_at(&["body2"], msg("MUTUAL_TRIM_SURFACE_NOT_SELECTED"));
    }
    if s1.iter().any(|b| s2.contains(b)) {
        return crate::regen::eval::err_at(&["body1", "body2"], msg("MUTUAL_TRIM_SAME_SURFACE_USED"));
    }
    if s1.iter().chain(&s2).any(|&bi| ev.ctx.bodies[bi].kind != BodyKind::Surface) {
        return err("Mutual trim works on surfaces only");
    }
    let tool_of = |ev: &EvalCtx, set: &[usize]| -> Shape {
        let shapes: Vec<Shape> = set.iter().map(|&i| ev.ctx.bodies[i].shape.clone()).collect();
        if shapes.len() == 1 { shapes[0].clone() } else { Shape::compound(&shapes) }
    };
    // Each surface split by the other set: its faces, their names and its connected sides.
    let mut splits = Vec::new();
    for (side, (mine, other, flip)) in [(&s1, &s2, ev.bool("keepOtherSide1")), (&s2, &s1, ev.bool("keepOtherSide2"))].into_iter().enumerate() {
        let whole = tool_of(ev, other);
        for &me in mine.iter() {
            let body = ev.ctx.bodies[me].clone();
            let mut tool = whole.clone();
            let mut res = k::split(std::slice::from_ref(&body.shape), std::slice::from_ref(&tool), &k::BooleanOptions::default())?;
            // std's opSplitFace "extendToCompletion": a cut that ends inside the face runs on to its edges (live
            // c2-surf-intro-mutualtrim: a 25.4 mm square crossing part of a flat strip cuts the strip in two).
            if res.shape.faces().len() < 2 && let Some(ext) = extended_tools(ev, &body.shape, &whole)? {
                tool = ext;
                res = k::split(std::slice::from_ref(&body.shape), std::slice::from_ref(&tool), &k::BooleanOptions::default())?;
            }
            let names = ev.name_result(&[&body.shape_names()], &res.history, &res.shape, &Default::default(), None);
            let faces = res.shape.faces();
            let groups = if faces.len() < 2 { Vec::new() } else { side_groups(&faces, &tool) };
            splits.push((side, me, flip, tool.clone(), res.shape, names, faces, groups));
        }
    }
    let cut = |side: usize| splits.iter().any(|s| s.0 == side && s.7.len() >= 2);
    if !cut(0) && !cut(1) {
        // std: the split changes nothing, an info rather than an error.
        ev.infos.push(crate::regen::eval::NO_GEOMETRY_CHANGE.into());
        return Ok(());
    }
    // std deletes faces only where both sets are cut: one whose edges lie on the other is left whole, the other only split
    // where they meet (live c2-projected-curve-enclose's Mutual trim 1: Fill 1 bounded on the extruded wall, the wall in
    // three faces, nothing removed).
    let trim = cut(0) && cut(1);
    let mut kept: Vec<(usize, Shape, Vec<Name>)> = Vec::new();
    for (_, me, flip, tool, shape, names, faces, groups) in splits {
        if groups.len() < 2 {
            let body = &ev.ctx.bodies[me];
            kept.push((me, body.shape.clone(), body.faces.clone()));
            continue;
        }
        if !trim {
            kept.push((me, shape, names));
            continue;
        }
        // std: the pieces behind the other set (qSplitBy's back body), in front with Keep opposite side
        // (c2-surf-workshop-knifehandle's cap inside the handle, not the larger frame round it); else the larger side.
        let behind: Vec<Option<bool>> = groups.iter().map(|g| behind_of(&faces, g, &tool)).collect();
        let chosen: Vec<usize> = if behind.iter().all(Option::is_some) && behind.contains(&Some(!flip)) && behind.contains(&Some(flip)) {
            groups.iter().zip(&behind).filter(|(_, b)| **b == Some(!flip)).flat_map(|(g, _)| g.clone()).collect()
        } else {
            let area = |g: &Vec<usize>| g.iter().map(|&i| faces[i].area().unwrap_or(0.0)).sum::<f64>();
            let big = (0..groups.len()).max_by(|a, b| area(&groups[*a]).total_cmp(&area(&groups[*b]))).unwrap_or(0);
            if flip { groups.iter().enumerate().filter(|(i, _)| *i != big).flat_map(|(_, g)| g.clone()).collect() } else { groups[big].clone() }
        };
        let fs: Vec<Shape> = chosen.iter().map(|&i| faces[i].clone()).collect();
        let ns: Vec<Name> = chosen.iter().map(|&i| names[i].clone()).collect();
        kept.push((me, if fs.len() == 1 { fs[0].clone() } else { Shape::compound(&fs) }, ns));
    }
    let b1 = s1[0];
    let first = ev.ctx.bodies[b1].clone();
    let ids: Vec<BodyId> = s1.iter().chain(&s2).map(|&i| ev.ctx.bodies[i].id.clone()).collect();
    let mut new_bodies = Vec::new();
    if ev.bool("merge") {
        let shapes: Vec<Shape> = kept.iter().map(|k| k.1.clone()).collect();
        let all_faces: Vec<Shape> = shapes.iter().flat_map(|s| s.faces()).collect();
        let all_names: Vec<Name> = kept.iter().flat_map(|k| k.2.clone()).collect();
        let sewn = k::sew_closing(&shapes, 1e-6).or_else(|_| k::sew(&shapes, 1e-6, false))?;
        let names: Vec<Name> = sewn
            .shape
            .faces()
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let c = f.centroid().ok();
                all_faces.iter().position(|g| c.is_some_and(|c| g.centroid().map(|gc| (gc - c).length() < 1e-7).unwrap_or(false))).and_then(|j| all_names.get(j).cloned()).unwrap_or_else(|| face_name(ev, Role::New(i as u32)))
            })
            .collect();
        let kind = if sewn.shape.count(ShapeType::Solid) > 0 { BodyKind::Solid } else { BodyKind::Surface };
        new_bodies.push(Body::new(first.id.clone(), first.name.clone(), kind, sewn.shape, names, first.color, ev.feature));
    } else {
        for (me, shape, names) in kept {
            let b = ev.ctx.bodies[me].clone();
            new_bodies.push(Body::new(b.id.clone(), b.name.clone(), b.kind, shape, names, b.color, ev.feature));
        }
    }
    let pos = s1.iter().chain(&s2).copied().min().unwrap_or(0);
    ev.ctx.bodies.retain(|b| !ids.contains(&b.id));
    for (j, b) in new_bodies.into_iter().enumerate() {
        let at = (pos + j).min(ev.ctx.bodies.len());
        ev.ctx.bodies.insert(at, Arc::new(b));
    }
    Ok(())
}

/// Whether the faces `group` of `faces` lie behind `tool`'s faces: against the normal at the foot of the sample point of
/// theirs nearest the tool whose foot is inside a tool face (a foot on a tool face's border says nothing of the side;
/// knifehandle's long Handle piece far past Surface 2). None when no such point is clearly off the tool. Only the samples
/// nearest a grid of points on the tool are projected (a projection on a B-spline face takes ~1 ms), the rest only when
/// none of those says.
fn behind_of(faces: &[Shape], group: &[usize], tool: &Shape) -> Option<bool> {
    const NEAREST: usize = 8;
    let tool_faces = tool.faces();
    let grid: Vec<DVec3> = tool_faces.iter().flat_map(face_samples).collect();
    let coarse = |p: DVec3| grid.iter().map(|q| q.distance_squared(p)).fold(f64::INFINITY, f64::min);
    let mut samples: Vec<(f64, DVec3)> = group.iter().flat_map(|&i| face_samples(&faces[i])).map(|p| (coarse(p), p)).collect();
    samples.sort_by(|a, b| a.0.total_cmp(&b.0));
    let side = |p: DVec3| -> Option<(f64, bool)> {
        let (f, q) = tool_faces.iter().filter_map(|f| f.project_point(p).ok().map(|q| (f, q))).min_by(|a, b| a.1.distance.total_cmp(&b.1.distance))?;
        let n = f.normal_at_uv(q.u, q.v).ok()?;
        let d = p - q.point;
        let along = d.dot(n);
        (d.length() >= 1e-9 && along.abs() >= 0.99 * d.length()).then_some((d.length(), along < 0.0))
    };
    let nearest = |s: &[(f64, DVec3)]| s.iter().filter_map(|&(_, p)| side(p)).min_by(|a, b| a.0.total_cmp(&b.0));
    let (near, far) = samples.split_at(samples.len().min(NEAREST));
    nearest(near).or_else(|| nearest(far)).map(|b| b.1)
}

/// A 6 x 6 grid of points on a face (only those on the face itself: a trimmed face's box reaches past its boundary).
fn face_samples(f: &Shape) -> Vec<DVec3> {
    const N: usize = 6;
    let [u0, u1, v0, v1] = f.uv_bounds().unwrap_or([0.0; 4]);
    (0..N * N)
        .filter_map(|k| {
            let (a, b) = ((k / N) as f64 + 0.5, (k % N) as f64 + 0.5);
            let (u, v) = (u0 + (u1 - u0) * a / N as f64, v0 + (v1 - v0) * b / N as f64);
            if !f.contains_uv(u, v, 1e-7).ok()? { return None; }
            f.point_at_uv(u, v).ok()
        })
        .collect()
}

/// Connected groups of faces (sharing an edge that does not lie on `cut`).
fn side_groups(faces: &[Shape], cut: &Shape) -> Vec<Vec<usize>> {
    let n = faces.len();
    let on_cut = |e: &Shape| -> bool {
        let Ok(i) = e.edge_info() else { return false };
        let Ok(m) = e.point_at((i.first_param + i.last_param) * 0.5) else { return false };
        k::make_vertex(m).and_then(|v| k::distance(cut, &v)).map(|d| d.distance < 1e-6).unwrap_or(false)
    };
    let edges: Vec<Vec<Shape>> = faces.iter().map(|f| f.edges().into_iter().filter(|e| !on_cut(e)).collect()).collect();
    let mut group = vec![usize::MAX; n];
    let mut out: Vec<Vec<usize>> = Vec::new();
    for s in 0..n {
        if group[s] != usize::MAX {
            continue;
        }
        let gi = out.len();
        let mut stack = vec![s];
        group[s] = gi;
        let mut members = Vec::new();
        while let Some(i) = stack.pop() {
            members.push(i);
            for j in 0..n {
                if group[j] == usize::MAX && edges[i].iter().any(|a| edges[j].iter().any(|b| a.is_same(b))) {
                    group[j] = gi;
                    stack.push(j);
                }
            }
        }
        out.push(members);
    }
    out
}


#[cfg(test)]
mod tests {
    use super::*;

    /// Held sides meeting where their supports' planes differ disagree (live's INFO); on one support they don't.
    #[test]
    fn held_corners_disagree_where_their_supports_tilt_apart() {
        let cube = k::make_box_corners(DVec3::ZERO, DVec3::ONE).unwrap();
        let face = |n: DVec3, at: DVec3| cube.faces().into_iter().find(|f| f.project_point(at).is_ok_and(|p| p.distance < 1e-9) && f.normal_at_point(at).is_ok_and(|m| m.dot(n) > 0.99)).unwrap();
        let (top, front) = (face(DVec3::Z, DVec3::new(0.5, 0.5, 1.0)), face(-DVec3::Y, DVec3::new(0.5, 0.0, 0.5)));
        let side = |a: DVec3, b: DVec3, support: &Shape| k::FillEdge { edge: k::make_line(a, b).unwrap(), support: Some(support.clone()), continuity: k::Continuity::Curvature };
        let corner = DVec3::new(0.0, 0.0, 1.0);
        let along_x = side(corner, DVec3::new(1.0, 0.0, 1.0), &top);
        assert!(held_corners_disagree(&[along_x.clone(), side(corner, DVec3::new(0.0, 1.0, 1.0), &front)]));
        assert!(!held_corners_disagree(&[along_x.clone(), side(corner, DVec3::new(0.0, 1.0, 1.0), &top)]));
        // Sides apart (no shared corner): nothing to disagree.
        assert!(!held_corners_disagree(&[along_x, side(DVec3::new(0.0, 1.0, 1.0), DVec3::ONE, &front)]));
    }
}
