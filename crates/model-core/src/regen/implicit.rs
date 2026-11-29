//! Implicit mate connectors (Onshape's hover inference points).

use super::context::Connector;
use super::eval::EvalCtx;
use crate::reference::{Inference, Reference};
use glam::DVec3;
use noshape_kernel as k;
use noshape_kernel::ShapeType;

pub fn implicit_connector(ev: &EvalCtx, on: &Reference, inference: Inference) -> Option<Connector> {
    let mkx = |origin: DVec3, z: DVec3, x: Option<DVec3>| {
        let z = z.normalize();
        let mut x = x.map(|x| x - z * z.dot(x)).filter(|x| x.length_squared() > 1e-12).unwrap_or(DVec3::X - z * z.x);
        if x.length_squared() < 1e-12 {
            x = DVec3::Y - z * z.y;
        }
        Connector { reference: Reference::Implicit { on: Box::new(on.clone()), inference }, name: "Mate connector".into(), origin, x: x.normalize(), z }
    };
    let mk = |origin: DVec3, z: DVec3| mkx(origin, z, None);
    match on {
        Reference::Origin => Some(mk(DVec3::ZERO, DVec3::Z)),
        Reference::Plane(_) | Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. } => {
            let f = ev.raw_plane(on)?;
            Some(Connector { reference: Reference::Implicit { on: Box::new(on.clone()), inference }, name: "Mate connector".into(), origin: f.origin, x: f.x, z: f.normal })
        }
        Reference::Face(_) => {
            let (bi, fi) = *ev.resolve_faces(std::slice::from_ref(on)).first()?;
            let face = ev.face_shape(bi, fi).ok()?;
            let surface = face.face_surface().ok()?;
            // (A torus's or other revolved face's axis points too: asm-infento-subs' tyre, Fastened 24, not the normal at
            // its centroid.)
            let axis_point = matches!(inference, Inference::TopAxis | Inference::MidAxis | Inference::BottomAxis);
            let revolved = match surface {
                k::Surface::Cylinder { origin, axis, .. } | k::Surface::Cone { origin, axis, .. } => Some((origin, axis)),
                k::Surface::Torus { center, axis, .. } | k::Surface::Sphere { center, axis, .. } if axis_point => Some((center, axis)),
                k::Surface::Revolution { axis_origin, axis_dir } if axis_point => Some((axis_origin, axis_dir)),
                _ => None,
            };
            match revolved {
                Some((origin, axis)) => {
                    let axis = match revolve_axis(ev, bi, fi) {
                        Some(drawn) if drawn.normalize().dot(axis.normalize()).abs() > 1.0 - 1e-9 => -drawn.normalize(),
                        _ => axis,
                    };
                    let bb = face.bounding_box(true).ok()?;
                    let c = bb.center();
                    let t = (c - origin).dot(axis);
                    let half = (bb.size().dot(axis.abs())) * 0.5;
                    let along = match inference {
                        Inference::TopAxis => t + half,
                        Inference::BottomAxis => t - half,
                        _ => t,
                    };
                    // Along x, X is the axis × y (live slider-fillet-1128: a fillet along -x takes X -z; along y or z, +x).
                    let across = (axis.normalize().x.abs() > 1.0 - 1e-9).then(|| axis.cross(DVec3::Y));
                    Some(mkx(origin + axis * along, axis, across))
                }
                None => {
                    let c = face.centroid().ok()?;
                    let n = face.normal_at_point(c).ok()?;
                    Some(mk(c, n))
                }
            }
        }
        Reference::Edge(_) => {
            let (bi, ei) = *ev.resolve_edges(std::slice::from_ref(on)).first()?;
            let e = ev.edge_shape(bi, ei).ok()?;
            let info = e.edge_info().ok()?;
            match info.curve {
                // Arcs and circles: the center, except an arc's midpoint
                // (Onshape offers center, midpoint and ends on an arc).
                k::Curve::Circle { center, axis, .. } if !matches!(inference, Inference::Midpoint | Inference::Vertex | Inference::VertexEnd) => {
                    let outward = match inference {
                        Inference::CenterRim => rim_z(ev, bi, ei, info.start),
                        Inference::CenterOutward => rim_normal(ev, bi, ei, info.start, axis.normalize()),
                        _ => None,
                    };
                    Some(mk(center, outward.unwrap_or(axis)))
                }
                _ => {
                    let um = (info.first_param + info.last_param) * 0.5;
                    let mid = e.point_at(um).ok()?;
                    let t = e.tangent_at(um).ok().unwrap_or(DVec3::X);
                    let x_at = |u: f64| edge_x(&e, &info, u);
                    let at = |u: f64| e.tangent_at(u).ok().unwrap_or(t);
                    match inference {
                        Inference::Vertex => Some(mkx(info.start, at(info.first_param), x_at(info.first_param))),
                        Inference::VertexEnd => Some(mkx(info.end, -at(info.last_param), x_at(info.last_param))),
                        _ => Some(mkx(mid, t, x_at(um))),
                    }
                }
            }
        }
        // A sketch curve's midpoint (picked outside the sketch, like an edge's).
        Reference::SketchEntity { sketch, entity } if ev.ctx.sketch_holding(*sketch, *entity).is_some_and(|s| s.sketch.curve(noshape_sketch::EntityId(*entity)).is_some()) => {
            let s = ev.ctx.sketch_holding(*sketch, *entity)?;
            let c = s.sketch.curve(noshape_sketch::EntityId(*entity))?;
            let seg = super::features::extrude::curve_to_segment(&c)?;
            let e = k::make_edge_2d(&super::eval::kernel_plane(&s.frame), &seg).ok()?;
            let info = e.edge_info().ok()?;
            let u = (info.first_param + info.last_param) * 0.5;
            let mid = e.point_at(u).ok()?;
            let t = e.tangent_at(u).ok().unwrap_or(DVec3::X);
            Some(mk(mid, t))
        }
        Reference::Vertex(_) | Reference::SketchEntity { .. } => {
            let p = ev.raw_vertex_point(on)?;
            Some(mk(p, DVec3::Z))
        }
        // A sketch region: its area centroid, Z along the sketch normal
        // (live assembly/601: hovering inside a sketch instance's loop).
        Reference::SketchRegion { sketch, key } => {
            let (s, region) = ev.resolve_region(*sketch, key)?;
            let profile = super::eval::region_profile(&s, &region, crate::reference::Source::Region { sketch: *sketch, key: key.clone() }).ok()?;
            let c = profile.shape.centroid().ok()?;
            Some(Connector { reference: Reference::Implicit { on: Box::new(on.clone()), inference }, name: "Mate connector".into(), origin: c, x: s.frame.x, z: s.frame.normal })
        }
        _ => {
            let _ = ShapeType::Face;
            None
        }
    }
}

/// A Revolve's face: the revolve's axis as drawn. Live (behaviours "core (2026-10-26) evSurfaceDefinition coordSystem
/// of cylinder faces" (5) and (f), asm-infento-subs' tyre, Fastened 24): its frame's Z points against it, whichever way
/// the kernel's surface runs (ours: a torus along it, a cylinder against it).
fn revolve_axis(ev: &EvalCtx, bi: usize, fi: usize) -> Option<DVec3> {
    use crate::reference::{Role, TopoName};
    if ev.ctx.legacy_revolve_axes {
        return None;
    }
    let mut n = ev.ctx.bodies[bi].faces.get(fi)?.as_ref();
    loop {
        match n {
            TopoName::Split { parent, .. } => n = parent,
            TopoName::Face { role: Role::Generated(inner), .. } => n = inner,
            TopoName::Face { feature, role: Role::Side(_) } => return ev.ctx.revolve_axes.iter().find(|(f, _)| f == feature).map(|(_, a)| *a),
            _ => return None,
        }
    }
}

/// v0.4.45's rule (`Inference::CenterOutward`, kept for what it saved): out through the planar face it
/// bounds (that face's outward normal: +z on top rims, −z on bottom rims, pins and holes alike); on a rim between a
/// cone and a cylinder against the cone's outward normal (asm-robotic-arm: an M3 screw's head-to-shank rim points to
/// the head, its countersunk hole's rim to the bore). None for other rims (the circle's own axis then).
fn rim_normal(ev: &EvalCtx, bi: usize, ei: usize, at: DVec3, axis: DVec3) -> Option<DVec3> {
    let shape = &ev.ctx.bodies[bi].shape;
    let faces: Vec<k::Shape> = shape.edge_faces().ok()?.get(ei).cloned().unwrap_or_default().iter().filter_map(|&fi| shape.sub_shape(ShapeType::Face, fi as usize).ok()).collect();
    let along = |f: &k::Shape| f.normal_at_point(at).ok().map(|n| n.dot(axis)).filter(|d| d.abs() > 1e-6);
    if let Some(d) = faces.iter().filter(|f| f.is_planar()).find_map(along) {
        return Some(axis * d.signum());
    }
    let cone = faces.iter().find(|f| matches!(f.face_surface(), Ok(k::Surface::Cone { .. })))?;
    along(cone).map(|d| axis * -d.signum())
}

/// Live 1708 / 2519: a circular edge's CENTER connector points out through the planar face it bounds (that face's
/// outward normal); between two curved faces along the rim circle's own normal, as the feature that made it runs it:
/// a revolve's rims (two side faces of one feature) against its axis, ours along it; others as ours (a chamfer's or a
/// boolean's countersink rims +z on a +z hole).
fn rim_z(ev: &EvalCtx, bi: usize, ei: usize, at: DVec3) -> Option<DVec3> {
    let body = &ev.ctx.bodies[bi];
    let shape = &body.shape;
    let indices = shape.edge_faces().ok()?.get(ei).cloned().unwrap_or_default();
    let faces: Vec<(usize, k::Shape)> = indices.iter().filter_map(|&fi| Some((fi as usize, shape.sub_shape(ShapeType::Face, fi as usize).ok()?))).collect();
    if let Some((_, f)) = faces.iter().find(|(_, f)| f.is_planar()) {
        return f.normal_at_point(at).ok();
    }
    let k::Curve::Circle { axis, .. } = shape.sub_shape(ShapeType::Edge, ei).ok()?.edge_info().ok()?.curve else { return None };
    // (A face's own name through the splits later features made and a custom feature's wrapping of its operations'
    // faces, `Generated`: robotic-arm's screws are a custom feature's opRevolve.)
    let side_of = |fi: usize| {
        use crate::reference::{Role, TopoName};
        let mut n = body.faces.get(fi)?.as_ref();
        loop {
            match n {
                TopoName::Split { parent, .. } => n = parent,
                TopoName::Face { role: Role::Generated(inner), .. } => n = inner,
                TopoName::Face { feature, role: Role::Side(_) } => return Some(*feature),
                _ => return None,
            }
        }
    };
    let swept = faces.len() == 2 && side_of(faces[0].0).is_some() && side_of(faces[0].0) == side_of(faces[1].0);
    Some(if swept { -axis.normalize() } else { axis.normalize() })
}

/// The X of a connector on a curved edge's point at parameter `u`: away from the centre of curvature (live
/// asm-spline-fastened-block-to-spline-edge-ok and -fillet-edge-ok: +x at the spline's tip, whichever way the edge runs),
/// the binormal (its plane's normal) at its ends and where it doesn't bend (fastened-top-to-spline-face: the imported
/// spline's end +z, though it bends a little there). None on a line, which keeps the world X.
pub fn edge_x(e: &k::Shape, info: &k::EdgeInfo, u: f64) -> Option<DVec3> {
    let bend = |u: f64| {
        let [_, d1, d2, _] = e.derivatives_at(u).ok()?;
        (d1.cross(d2).length() > 1e-6 * d1.length().powi(3)).then_some((d1, d2))
    };
    let tol = 1e-6 * (info.last_param - info.first_param).abs();
    let at_end = (u - info.first_param).abs() <= tol || (info.last_param - u).abs() <= tol;
    if !at_end && let Some((d1, d2)) = bend(u) {
        return Some(d1 * (d1.dot(d2) / d1.length_squared()) - d2);
    }
    [0.5, 0.25, 0.75].iter().find_map(|f| {
        let u = info.first_param + f * (info.last_param - info.first_param);
        let (d1, d2) = bend(u)?;
        Some(d1.cross(d2) * d1.dot(e.tangent_at(u).ok()?).signum())
    })
}

/// The parameter of the edge's point nearest to `p`.
pub fn nearest_param(e: &k::Shape, info: &k::EdgeInfo, p: DVec3) -> f64 {
    let d = |u: f64| e.point_at(u).map(|q| q.distance_squared(p)).unwrap_or(f64::MAX);
    let (a, b) = (info.first_param, info.last_param);
    let n = 64;
    let step = (b - a) / n as f64;
    let i = (0..=n).min_by(|i, j| d(a + *i as f64 * step).total_cmp(&d(a + *j as f64 * step))).unwrap_or(0);
    let (mut lo, mut hi) = ((a + (i as f64 - 1.0) * step).max(a), (a + (i as f64 + 1.0) * step).min(b));
    for _ in 0..60 {
        let (m1, m2) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
        if d(m1) < d(m2) { hi = m2 } else { lo = m1 }
    }
    (lo + hi) * 0.5
}
