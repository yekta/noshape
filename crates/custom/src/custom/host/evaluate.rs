//! `@ev*` natives: geometric evaluation of queried entities.

use super::query::{EType, Ent, QueryCx, entity_axis, entity_type_of, with_ents};
use super::{FsContext, context_arg, convert::*, raise_error, raise_faulty, std_enum, std_tag};
use glam::{DMat3, DVec2, DVec3};
use noshape_featurescript::interp::{Interp, NativeFn, R};
use noshape_featurescript::value::{Map, Value};
use noshape_kernel as k;
use noshape_kernel::ShapeType;

pub const NATIVES: &[(&str, NativeFn)] = &[
    ("clusterBodies", cluster_bodies),
    ("constructPaths", construct_paths),
    ("evEdgeCurvatureDerivatives", ev_edge_curvature_derivatives),
    ("evPointsDeviation", ev_points_deviation),
    ("evMeshPoints", ev_mesh_points),
    ("evMaxPathDeviation", ev_max_path_deviation),
    ("approximateSpline", approximate_spline),
    ("evApproximateBSplineCurve", ev_approximate_bspline_curve),
    ("evVertexPoint", ev_vertex_point),
    ("evLine", ev_line),
    ("evAxis", ev_axis),
    ("evPlane", ev_plane),
    ("evOwnerSketchPlane", ev_owner_sketch_plane),
    ("evEdgeTangentLines", ev_edge_tangent_lines),
    ("evFaceTangentPlanes", ev_face_tangent_planes),
    ("evFaceTangentPlanesAtEdge", ev_face_tangent_planes_at_edge),
    ("evLength", ev_length),
    ("evArea", ev_area),
    ("evVolume", ev_volume),
    ("evBox", ev_box),
    ("evApproximateCentroid", ev_centroid),
    ("evApproximateMassProperties", ev_mass_properties),
    ("evDistance", ev_distance),
    ("evMateConnector", ev_mate_connector),
    ("evMateConnectorCoordSystem", ev_mate_connector),
    ("evCurveDefinition", ev_curve_definition),
    ("evSurfaceDefinition", ev_surface_definition),
    ("evEdgeConvexity", ev_edge_convexity),
    ("evPlanarEdge", ev_planar_edge),
    ("evPlanarEdges", ev_planar_edges),
    ("evFilletRadius", ev_fillet_radius),
    ("evEdgeCurvatures", ev_edge_curvatures),
    ("evFaceCurvatures", ev_face_curvatures),
    ("evFaceCurvatureDerivatives", ev_face_curvature_derivatives),
    ("evRaycast", ev_raycast),
    ("evCollisionDetection", ev_collision_detection),
    ("evFacePeriodicity", ev_face_periodicity),
];

/// The query field of an evaluation argument map.
fn field(a: &[Value], key: &str) -> Value {
    a.get(1).map(|d| d.get(key).clone()).unwrap_or_default()
}

/// Run `f` on the first entity of the definition's query field `key`. An
/// empty query raises CANNOT_RESOLVE_ENTITIES with the field as faulty
/// parameter (live: evPlane of qNothing); `f` returning `None` raises `err`.
fn on_first<T>(i: &mut Interp, cx: &FsContext, a: &[Value], key: &str, err: &str, f: impl FnOnce(&QueryCx, &Ent) -> Option<T>) -> R<T> {
    let q = field(a, key);
    let r = with_ents(i, cx, &q, |_, qc, ents| Ok(ents.first().map(|e| f(qc, e))))?;
    match r {
        Some(Some(v)) => Ok(v),
        Some(None) => Err(raise_error(i, err, None)),
        None => Err(raise_faulty(i, "CANNOT_RESOLVE_ENTITIES", &[key])),
    }
}

fn ev_vertex_point(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let cx = context_arg(i, &a)?;
    let p = on_first(i, &cx, &a, "vertex", "CANNOT_EVALUATE_VERTEX", |q, e| (entity_type_of(e) == EType::Vertex).then(|| q.point(e)).flatten())?;
    Ok(point_value(p))
}

fn ev_line(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let cx = context_arg(i, &a)?;
    let (o, d) = on_first(i, &cx, &a, "edge", "INVALID_INPUT", |q, e| {
        let s = q.shape(e)?;
        let info = s.edge_info().ok()?;
        match info.curve {
            k::Curve::Line { .. } => super::query::edge_line(&s),
            // A degree-1 B-spline through two poles is a straight segment
            // (what some operations leave instead of a line).
            k::Curve::BSpline { degree: 1, nb_poles: 2, .. } => Some((info.start, (info.end - info.start).normalize_or_zero())),
            _ => None,
        }
    })?;
    Ok(line_value(o, d))
}

fn ev_axis(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let cx = context_arg(i, &a)?;
    // `allowSketchPoints` (std hole.fs computeAxes): a sketch point's axis
    // runs along its sketch's normal.
    let points = field(&a, "allowSketchPoints").as_bool() == Some(true);
    let (o, d) = on_first(i, &cx, &a, "axis", "NO_ROTATION_AXIS", |q, e| match e {
        Ent::Connector(c) => {
            let c = &q.st.ctx.connectors[*c];
            Some((c.origin, c.z))
        }
        Ent::SketchVertex(s, id) if points => {
            let sk = &q.st.ctx.sketches[*s];
            Some((sk.frame.to_world(sk.sketch.point(noshape_sketch::EntityId(*id))?), sk.frame.normal))
        }
        Ent::Datum(_) | Ent::Plane(_) => q.plane(e).map(|p| (p.origin, p.normal)),
        // A cylinder face's: through the middle of the face's extent along its axis, as it is now (live 1992: a
        // chamfer, fillet or split moves it; the surface's frame stays).
        Ent::Face(..) => {
            let (o, d) = entity_axis(q, e)?;
            let s = q.shape(e)?;
            if !matches!(s.face_surface().ok()?, k::Surface::Cylinder { .. }) {
                return Some((o, d));
            }
            let ts: Vec<f64> = s.edges().iter().filter_map(|x| x.edge_info().ok().map(|i| (x.clone(), i))).flat_map(|(x, i)| (0..=16).filter_map(move |k| x.point_at(i.first_param + (i.last_param - i.first_param) * k as f64 / 16.0).ok())).map(|p| (p - o).dot(d)).collect();
            let (lo, hi) = ts.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &t| (a.min(t), b.max(t)));
            Some(if lo.is_finite() { (o + d * (0.5 * (lo + hi)), d) } else { (o, d) })
        }
        _ => entity_axis(q, e),
    })?;
    Ok(line_value(o, d))
}

fn ev_plane(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let cx = context_arg(i, &a)?;
    let p = on_first(i, &cx, &a, "face", "CANNOT_RESOLVE_PLANE", |q, e| q.plane(e))?;
    Ok(plane_value(&p))
}

fn ev_owner_sketch_plane(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let cx = context_arg(i, &a)?;
    let frame = |q: &QueryCx, e: &Ent| match e {
        Ent::SketchSheet(s) | Ent::SketchWire(s, _) | Ent::SketchPointBody(s, _) | Ent::SketchRegion(s, _) | Ent::SketchEdge(s, _) | Ent::SketchVertex(s, _) | Ent::SketchRegionEdge(s, _) | Ent::SketchRegionVertex(s, _) | Ent::SketchCurveEnd(s, ..) => Some(q.st.ctx.sketches[*s].frame),
        _ => None,
    };
    // `checkAllEntities`: a plane only when every entity's sketch plane is
    // coplanar with the first's (std Sweep and Loft profiles), else the
    // first entity's.
    if field(&a, "checkAllEntities").as_bool() == Some(true) {
        let frames = with_ents(i, &cx, &field(&a, "entity"), |_, q, ents| Ok(ents.iter().map(|e| frame(q, e)).collect::<Option<Vec<_>>>().map(|f| (ents.is_empty(), f))))?;
        return match frames {
            Some((true, _)) => Err(raise_faulty(i, "CANNOT_RESOLVE_ENTITIES", &["entity"])),
            Some((false, f)) if f.iter().all(|g| coplanar(&f[0], g)) => Ok(plane_value(&f[0])),
            _ => Err(raise_error(i, "CANNOT_RESOLVE_PLANE", None)),
        };
    }
    let p = on_first(i, &cx, &a, "entity", "CANNOT_RESOLVE_PLANE", frame)?;
    Ok(plane_value(&p))
}

/// Two sketch planes on one plane (either facing).
fn coplanar(a: &crate::display::PlaneFrame, b: &crate::display::PlaneFrame) -> bool {
    a.normal.cross(b.normal).length() < 1e-9 && (b.origin - a.origin).dot(a.normal).abs() < 1e-8
}

/// Edge parameter (0..1) to curve parameter, by arc length when asked.
pub(super) fn edge_param(s: &k::Shape, info: &k::EdgeInfo, t: f64, arc_length: bool) -> f64 {
    // Parameters run along the edge's direction (its tangent is flipped for a
    // reversed edge, so its points must be too: std's flange relies on it).
    let t = if s.orientation() == k::Orientation::Reversed { 1.0 - t } else { t };
    // A whole circle from its frame's x (live: an extruded circle's cap edge at the sketch circle's x, its vertex on
    // the cylinder's seam elsewhere).
    let tau = std::f64::consts::TAU;
    if matches!(info.curve, k::Curve::Circle { .. }) && (info.last_param - info.first_param - tau).abs() < 1e-9 {
        return info.first_param - info.first_param.rem_euclid(tau) + tau * t;
    }
    let lin = info.first_param + (info.last_param - info.first_param) * t;
    if !arc_length || matches!(info.curve, k::Curve::Line { .. } | k::Curve::Circle { .. }) {
        return lin;
    }
    // Invert arc length by sampling.
    let n = 64;
    let mut acc = vec![0.0];
    let mut prev = s.point_at(info.first_param).unwrap_or(info.start);
    for j in 1..=n {
        let u = info.first_param + (info.last_param - info.first_param) * j as f64 / n as f64;
        let p = s.point_at(u).unwrap_or(prev);
        acc.push(acc[j - 1] + (p - prev).length());
        prev = p;
    }
    let total = acc[n];
    if total <= 0.0 {
        return lin;
    }
    let target = t * total;
    let j = acc.iter().position(|x| *x >= target).unwrap_or(n).max(1);
    let f = (target - acc[j - 1]) / (acc[j] - acc[j - 1]).max(1e-300);
    info.first_param + (info.last_param - info.first_param) * ((j - 1) as f64 + f) / n as f64
}

fn ev_edge_tangent_lines(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let cx = context_arg(i, &a)?;
    let params: Vec<f64> = field(&a, "parameters").as_array().map(|v| v.iter().filter_map(|x| x.as_number()).collect()).unwrap_or_default();
    let arc = field(&a, "arcLengthParameterization").as_bool().unwrap_or(true);
    // With a face: parameters and directions as the edge runs around that
    // face (Parasolid's coedge), the face on the left of the direction seen
    // against its normal (std flange relies on it: `cross(direction, face
    // normal)` points out of the wall, and parameter 0 is the end its
    // vertices are ordered by).
    let face_query = field(&a, "face");
    let face: Option<k::Shape> = if face_query.is_undefined() { None } else { with_ents(i, &cx, &face_query, |_, q, ents| Ok(ents.first().and_then(|e| q.shape(e))))? };
    let lines = on_first(i, &cx, &a, "edge", "NO_TANGENT_LINE", |q, e| {
        let s = q.shape(e)?;
        let info = s.edge_info().ok()?;
        let at = |t: f64| -> Option<(DVec3, DVec3)> {
            let u = edge_param(&s, &info, t, arc);
            Some((s.point_at(u).ok()?, s.tangent_at(u).ok()?.normalize_or_zero()))
        };
        // The edge runs backwards around the face: from its other end.
        let backwards = face.as_ref().is_some_and(|f| {
            at(0.5).is_some_and(|(p, d)| f.normal_at_point(p).is_ok_and(|n| !face_on_left(f, &info, p, n, d)))
        });
        let mut out = Vec::new();
        for t in &params {
            let (p, d) = at(if backwards { 1.0 - *t } else { *t })?;
            out.push(line_value(p, if backwards { -d } else { d }));
        }
        Some(out)
    })?;
    Ok(Value::array(lines))
}

/// Whether `face` lies on the left of direction `d` at edge point `p` (up = `n`).
fn face_on_left(face: &k::Shape, info: &k::EdgeInfo, p: DVec3, n: DVec3, d: DVec3) -> bool {
    let eps = (info.length * 1e-4).clamp(1e-9, 1e-5);
    let left = p + n.cross(d).normalize_or_zero() * eps;
    face.contains_point(left, eps * 1e-3).unwrap_or(false)
}

/// The tangent planes at parameters in [0, 1]² of the face's uv bounds: x along u, one kernel call for all.
fn face_tangent_planes(s: &k::Shape, uvs: &[DVec2]) -> Option<Vec<crate::display::PlaneFrame>> {
    let b = s.uv_bounds().ok()?;
    let at: Vec<DVec2> = uvs.iter().map(|uv| DVec2::new(b[0] + (b[1] - b[0]) * uv.x, b[2] + (b[3] - b[2]) * uv.y)).collect();
    let frames = s.frames_at_uvs(&at).ok()?;
    Some(
        frames
            .into_iter()
            .map(|[p, du, n]| {
                let n = n.normalize_or_zero();
                let x = (du - n * du.dot(n)).try_normalize().unwrap_or_else(|| any_perpendicular(n));
                crate::display::PlaneFrame { origin: p, x, y: n.cross(x), normal: n }
            })
            .collect(),
    )
}

fn ev_face_tangent_planes(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let cx = context_arg(i, &a)?;
    let params: Vec<DVec2> = field(&a, "parameters").as_array().map(|v| v.iter().filter_map(vec2_of).collect()).unwrap_or_default();
    let frames = on_first(i, &cx, &a, "face", "NO_TANGENT_PLANE", |q, e| {
        if let Some(p) = matches!(e, Ent::Datum(_) | Ent::Plane(_) | Ent::SketchRegion(..)).then(|| q.plane(e)).flatten() {
            return Some(vec![p; params.len()]);
        }
        face_tangent_planes(&q.shape(e)?, &params)
    })?;
    // (A displacement map's million: made in slices on the machine's threads, stopped by a cancel or the deadline
    // between slices.)
    const SLICE: usize = 1 << 17;
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).clamp(1, 8);
    let mut planes = Vec::with_capacity(frames.len());
    for slice in frames.chunks(SLICE) {
        if let Err(e) = i.check_deadline() {
            // (Freed off this thread: 0.2-0.4 s for a million.)
            std::thread::spawn(move || drop(planes));
            return Err(e);
        }
        if threads == 1 || slice.len() < 4096 {
            planes.extend(slice.iter().map(plane_value));
            continue;
        }
        let parts: Vec<Vec<Value>> = std::thread::scope(|sc| {
            let made: Vec<_> = slice.chunks(slice.len().div_ceil(threads)).map(|c| sc.spawn(move || c.iter().map(plane_value).collect::<Vec<_>>())).collect();
            made.into_iter().map(|h| h.join().unwrap_or_default()).collect()
        });
        planes.extend(parts.into_iter().flatten());
    }
    if planes.len() != frames.len() {
        return Err(i.error("@evFaceTangentPlanes: a plane could not be made"));
    }
    Ok(Value::array(planes))
}

fn ev_face_tangent_planes_at_edge(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let cx = context_arg(i, &a)?;
    let params: Vec<f64> = field(&a, "parameters").as_array().map(|v| v.iter().filter_map(|x| x.as_number()).collect()).unwrap_or_default();
    let face_q = field(&a, "face");
    let face = with_ents(i, &cx, &face_q, |_, q, e| Ok(e.first().and_then(|f| q.shape(f))))?;
    let Some(face) = face else { return Err(raise_error(i, "NO_TANGENT_PLANE", None)) };
    // std: x is the edge's direction; with `usingFaceOrientation` the one
    // that keeps the face on the left (up being the face normal).
    let face_oriented = field(&a, "usingFaceOrientation").as_bool().unwrap_or(false);
    let arc = field(&a, "arcLengthParameterization").as_bool().unwrap_or(true);
    let planes = on_first(i, &cx, &a, "edge", "NO_TANGENT_PLANE", |q, e| {
        let s = q.shape(e)?;
        let info = s.edge_info().ok()?;
        params
            .iter()
            .map(|t| {
                let u = edge_param(&s, &info, *t, arc);
                let p = s.point_at(u).ok()?;
                let n = face.normal_at_point(p).ok()?.normalize_or_zero();
                let mut x = s.tangent_at(u).ok().map(|d| (d - n * d.dot(n)).normalize_or_zero()).filter(|d| *d != DVec3::ZERO).unwrap_or_else(|| any_perpendicular(n));
                if face_oriented && !face_on_left(&face, &info, p, n, x) {
                    x = -x;
                }
                Some(plane_value(&crate::display::PlaneFrame { origin: p, x, y: n.cross(x), normal: n }))
            })
            .collect()
    })?;
    Ok(Value::array(planes))
}

fn sum_measure(i: &mut Interp, a: &[Value], key: &str, want: EType) -> R<f64> {
    let cx = context_arg(i, a)?;
    with_ents(i, &cx, &field(a, key), |_, q, ents| {
        Ok(ents.iter().filter(|e| entity_type_of(e) == want && !k::thread_cancelled()).filter_map(|e| q.measure(e)).sum())
    })
}

fn ev_length(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    Ok(length_value(sum_measure(i, &a, "edges", EType::Edge)?))
}

fn ev_area(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    Ok(area_value(sum_measure(i, &a, "faces", EType::Face)?))
}

// A solid's volume by the precise integral, as the Mass properties panel shows it (the plain one can read a cylinder
// wall 1.35 ppm off by where its seam lies: shell sweep seed 2729); sheets and wires as measured.
fn ev_volume(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let cx = context_arg(i, &a)?;
    let v = with_ents(i, &cx, &field(&a, "bodies"), |_, q, ents| {
        Ok(ents
            .iter()
            .filter(|e| entity_type_of(e) == EType::Body && !k::thread_cancelled())
            .filter_map(|e| if q.body_type(e) == "SOLID" { q.shape(e).and_then(|s| k::mass_properties(&s).ok()).map(|p| p.mass) } else { q.measure(e) })
            .sum::<f64>())
    })?;
    Ok(volume_value(v))
}

fn ev_box(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let cx = context_arg(i, &a)?;
    let tight = field(&a, "tight").as_bool().unwrap_or(true);
    let frame = coord_system_of(&field(&a, "cSys"));
    let r = with_ents(i, &cx, &field(&a, "topology"), |_, q, ents| {
        let mut lo = DVec3::splat(f64::INFINITY);
        let mut hi = DVec3::splat(f64::NEG_INFINITY);
        for e in &ents {
            let pts: Vec<DVec3> = match q.shape(e) {
                Some(s) => {
                    let s = match frame {
                        Some((o, x, z)) => {
                            let y = z.cross(x);
                            let m = glam::DMat4::from_cols(x.extend(0.0), y.extend(0.0), z.extend(0.0), o.extend(1.0)).inverse();
                            match k::transform(&s, &k::Transform::Matrix(m), true) {
                                Ok(r) => r.shape,
                                Err(_) => continue,
                            }
                        }
                        None => s,
                    };
                    // (A tight box is the kernel's: OCCT's margin past curved edges pulled in.)
                    match s.bounding_box(tight) {
                        Ok(b) => vec![b.min, b.max],
                        Err(_) => continue,
                    }
                }
                None => q.point(e).into_iter().collect(),
            };
            for p in pts {
                lo = lo.min(p);
                hi = hi.max(p);
            }
        }
        Ok((lo.is_finite() && hi.is_finite()).then_some((lo, hi)))
    })?;
    let Some((lo, hi)) = r else { return Err(raise_error(i, "CANNOT_COMPUTE_BBOX", None)) };
    Ok(Value::map_from([("minCorner", point_value(lo)), ("maxCorner", point_value(hi))]))
}

/// (dimension, measure, centroid, inertia about the centroid) of entities.
fn mass_props(q: &QueryCx, ents: &[Ent]) -> (u32, f64, DVec3, glam::DMat3, usize) {
    let dim = |e: &Ent| match entity_type_of(e) {
        EType::Body => match q.body_type(e) {
            "SOLID" => 3,
            "SHEET" => 2,
            "WIRE" => 1,
            _ => 0,
        },
        EType::Face => 2,
        EType::Edge => 1,
        EType::Vertex => 0,
    };
    let top = ents.iter().map(dim).max().unwrap_or(0);
    let mut total = 0.0;
    let mut moment = DVec3::ZERO;
    let mut inertia = glam::DMat3::ZERO;
    let mut parts = Vec::new();
    let mut count = 0;
    for e in ents.iter().filter(|e| dim(e) == top) {
        count += 1;
        let props = match (top, q.shape(e)) {
            (3, Some(s)) => k::mass_properties(&s).ok(),
            (2, Some(s)) => k::surface_properties(&s).ok(),
            (1, Some(s)) => k::linear_properties(&s).ok(),
            _ => q.point(e).map(|p| k::MassProperties { mass: 1.0, center: p, inertia: glam::DMat3::ZERO }),
        };
        if let Some(p) = props {
            total += p.mass;
            moment += p.center * p.mass;
            parts.push(p);
        }
    }
    let c = if total > 0.0 { moment / total } else { DVec3::ZERO };
    // Parallel axis theorem to the common centroid.
    for p in &parts {
        let d = p.center - c;
        let dd = d.dot(d);
        let shift = glam::DMat3::from_diagonal(DVec3::splat(dd)) - glam::DMat3::from_cols(d * d.x, d * d.y, d * d.z);
        inertia += p.inertia + shift * p.mass;
    }
    (top, total, c, inertia, count)
}

fn ev_centroid(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let cx = context_arg(i, &a)?;
    let c = with_ents(i, &cx, &field(&a, "entities"), |_, q, ents| Ok((!ents.is_empty()).then(|| mass_props(q, &ents).2)))?;
    match c {
        Some(c) => Ok(point_value(c)),
        None => Err(raise_error(i, "CANNOT_RESOLVE_ENTITIES", None)),
    }
}

fn ev_mass_properties(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let cx = context_arg(i, &a)?;
    let frame = coord_system_of(&field(&a, "referenceFrame"));
    let (dim, total, c, inertia, count) = with_ents(i, &cx, &field(&a, "entities"), |_, q, ents| Ok(mass_props(q, &ents)))?;
    let (centroid, inertia) = match frame {
        Some((o, x, z)) => {
            let y = z.cross(x);
            let r = glam::DMat3::from_cols(x, y, z).transpose();
            let d = c - o;
            let dd = d.dot(d);
            let shift = glam::DMat3::from_diagonal(DVec3::splat(dd)) - glam::DMat3::from_cols(d * d.x, d * d.y, d * d.z);
            (r * d, r * (inertia + shift * total) * r.transpose())
        }
        None => (c, inertia),
    };
    let row = |r: usize| Value::array((0..3).map(|col| Value::num(inertia.col(col)[r])).collect());
    let mut m = Map::new();
    m.insert(Value::str("highestDimension"), Value::num(dim as f64));
    let key = match dim {
        3 => "volume",
        2 => "area",
        1 => "length",
        _ => "count",
    };
    m.insert(Value::str(key), Value::num(if dim == 0 { count as f64 } else { total }));
    m.insert(Value::str("centroid"), Value::array(vec![Value::num(centroid.x), Value::num(centroid.y), Value::num(centroid.z)]));
    m.insert(Value::str("inertia"), Value::array(vec![row(0), row(1), row(2)]));
    Ok(Value::map(m))
}

/// One side of an evDistance: a query, a point, a Line or a Plane.
enum Side {
    Shapes(Vec<(usize, k::Shape)>),
    Point(DVec3),
}

fn side_of(i: &mut Interp, cx: &FsContext, v: &Value) -> R<Side> {
    if let Some(p) = vec3_of(v) {
        return Ok(Side::Point(p));
    }
    if let Some((o, d)) = line_of(v)
        && v.get("queryType").is_undefined()
    {
        let l = k::make_line(o - d * 1e3, o + d * 1e3).map_err(|e| i.error(e.to_string()))?;
        return Ok(Side::Shapes(vec![(0, l)]));
    }
    if let Some(p) = plane_of(v)
        && v.get("queryType").is_undefined()
    {
        let f = super::query::plane_face(&p).map_err(|e| i.error(e.to_string()))?;
        return Ok(Side::Shapes(vec![(0, f)]));
    }
    with_ents(i, cx, v, |_, q, ents| {
        let mut out = Vec::new();
        for (k_, e) in ents.iter().enumerate() {
            if let Some(s) = q.shape(e) {
                out.push((k_, s));
            } else if let Some(p) = q.plane(e) {
                if let Ok(f) = super::query::plane_face(&p) {
                    out.push((k_, f));
                }
            } else if let Some(p) = q.point(e)
                && let Ok(vx) = k::make_vertex(p)
            {
                out.push((k_, vx));
            }
        }
        Ok(Side::Shapes(out))
    })
}

fn param_on(s: &k::Shape, p: DVec3) -> Value {
    match s.shape_type() {
        ShapeType::Edge => {
            let Ok(info) = s.edge_info() else { return Value::num(0.0) };
            // Nearest sampled parameter, refined.
            let n = 200;
            let mut best = (0.0, f64::MAX);
            for j in 0..=n {
                let t = j as f64 / n as f64;
                if let Ok(x) = s.point_at(edge_param(s, &info, t, true)) {
                    let d = (x - p).length();
                    if d < best.1 {
                        best = (t, d);
                    }
                }
            }
            Value::num(best.0)
        }
        ShapeType::Face => match (s.project_point(p), s.uv_bounds()) {
            (Ok(pr), Ok(b)) => Value::array(vec![Value::num((pr.u - b[0]) / (b[1] - b[0]).max(1e-300)), Value::num((pr.v - b[2]) / (b[3] - b[2]).max(1e-300))]).with_tag(std_tag("vector.fs", "Vector")),
            _ => Value::Undefined,
        },
        _ => Value::num(0.0),
    }
}

fn ev_distance(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let cx = context_arg(i, &a)?;
    let s0 = side_of(i, &cx, &field(&a, "side0"))?;
    let s1 = side_of(i, &cx, &field(&a, "side1"))?;
    let maximum = field(&a, "maximum").as_bool().unwrap_or(false);
    let to_shapes = |s: &Side| -> Vec<(usize, k::Shape)> {
        match s {
            Side::Shapes(v) => v.clone(),
            Side::Point(p) => k::make_vertex(*p).map(|v| vec![(0, v)]).unwrap_or_default(),
        }
    };
    let (a0, a1) = (to_shapes(&s0), to_shapes(&s1));
    // extendSide0 / extendSide1: a side's faces as their whole surfaces (a plane's, or carried far past the edges), so
    // the closest point may lie off a face (std moveFace's offset up to a vertex beyond the face).
    let reach = 10.0 * a0.iter().chain(&a1).filter_map(|(_, s)| s.bounding_box(false).ok()).map(|b| b.diagonal()).fold(1e-3, f64::max);
    let extended = |shapes: &[(usize, k::Shape)], on: bool| -> Vec<(usize, k::Shape)> {
        if !on {
            return shapes.to_vec();
        }
        shapes
            .iter()
            .map(|(j, s)| {
                let whole = match s.face_plane() {
                    _ if s.shape_type() != ShapeType::Face => None,
                    Ok(Some(pl)) => k::make_plane_face(&pl, -1e3, 1e3, -1e3, 1e3).ok(),
                    _ => k::extend_face(s, reach).ok(),
                };
                (*j, whole.unwrap_or_else(|| s.clone()))
            })
            .collect()
    };
    let (e0, e1) = (extended(&a0, field(&a, "extendSide0").as_bool() == Some(true)), extended(&a1, field(&a, "extendSide1").as_bool() == Some(true)));
    let mut best: Option<(f64, usize, DVec3, usize, DVec3)> = None;
    for (i0, x) in &e0 {
        for (i1, y) in &e1 {
            if maximum {
                // Maximum over vertices (exact for polyhedral input).
                for vx in x.vertices().iter().chain(std::iter::once(x)).filter_map(|v| v.vertex_point().ok()) {
                    for vy in y.vertices().iter().chain(std::iter::once(y)).filter_map(|v| v.vertex_point().ok()) {
                        let d = (vx - vy).length();
                        if best.is_none_or(|b| d > b.0) {
                            best = Some((d, *i0, vx, *i1, vy));
                        }
                    }
                }
                continue;
            }
            if let Ok(d) = k::distance(x, y)
                && best.is_none_or(|b| d.distance < b.0)
            {
                best = Some((d.distance, *i0, d.point_a, *i1, d.point_b));
            }
        }
    }
    let Some((d, i0, p0, i1, p1)) = best else { return Err(raise_error(i, "CANNOT_RESOLVE_ENTITIES", None)) };
    let side = |idx: usize, p: DVec3, shapes: &[(usize, k::Shape)], is_point: bool| -> Value {
        let s = shapes.iter().find(|x| x.0 == idx).map(|x| &x.1);
        let mut entries = vec![("point", point_value(p)), ("index", Value::num(idx as f64))];
        if !is_point && let Some(s) = s {
            entries.push(("parameter", param_on(s, p)));
        }
        Value::map_from(entries)
    };
    let sides = vec![side(i0, p0, &a0, matches!(s0, Side::Point(_))), side(i1, p1, &a1, matches!(s1, Side::Point(_)))];
    Ok(Value::map_from([("distance", length_value(d)), ("sides", Value::array(sides))]).with_tag(std_tag("evaluate.fs", "DistanceResult")))
}

fn ev_mate_connector(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let cx = context_arg(i, &a)?;
    // Only mate connectors: std tells faces from mate connectors by it
    // (extrude's "Up to face" takes either).
    let (o, x, z) = on_first(i, &cx, &a, "mateConnector", "CANNOT_RESOLVE_ENTITIES", |q, e| match e {
        Ent::Connector(c) => {
            let c = &q.st.ctx.connectors[*c];
            Some((c.origin, c.x, c.z))
        }
        _ => None,
    })?;
    Ok(coord_system_value(o, x, z))
}

fn ev_curve_definition(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let cx = context_arg(i, &a)?;
    // Live: `{ curveType : OTHER }` alone (no type tag) instead of a B-spline; so too by default from a library
    // older than the option (std 1691; live 2059: the Spur Gear at 1301 gets OTHER for its involute spline).
    let other = field(&a, "returnBSplinesAsOther").as_bool().unwrap_or_else(|| i.module_version().is_some_and(|v| v < 1691));
    let v = on_first(i, &cx, &a, "edge", "INVALID_INPUT", |q, e| {
        let s = q.shape(e)?;
        let info = s.edge_info().ok()?;
        Some(match info.curve {
            k::Curve::Line { direction, .. } => line_value(info.start, direction.normalize_or_zero()),
            k::Curve::Circle { center, axis, x_dir, radius } => Value::map_from([("coordSystem", coord_system_value(center, x_dir.normalize_or_zero(), axis.normalize_or_zero())), ("radius", length_value(radius))]).with_tag(std_tag("curveGeometry.fs", "Circle")),
            k::Curve::Ellipse { center, axis, x_dir, major_radius, minor_radius } => Value::map_from([
                ("coordSystem", coord_system_value(center, x_dir.normalize_or_zero(), axis.normalize_or_zero())),
                ("majorRadius", length_value(major_radius)),
                ("minorRadius", length_value(minor_radius)),
            ])
            .with_tag(std_tag("curveGeometry.fs", "Ellipse")),
            _ if other => Value::map_from([("curveType", std_enum("curvetype.gen.fs", "CurveType", "OTHER").unwrap_or_else(|| Value::str("OTHER")))]),
            _ => bspline_value(&s.edge_bspline().ok()?),
        })
    })?;
    Ok(v)
}

/// A std `BSplineSurface` (live "fs (10-25 b)" (2): controlPoints rows
/// along u, full knot vectors, weights only when rational).
fn bspline_surface_value(b: &k::BSplineSurfaceData) -> Value {
    let rows = |f: &dyn Fn(usize) -> Value| Value::array((0..b.nu).map(|i| Value::array((0..b.nv).map(|j| f(i * b.nv + j)).collect())).collect());
    let knots = |k: &[f64]| Value::array(k.iter().map(|x| Value::num(*x)).collect()).with_tag(std_tag("curveGeometry.fs", "KnotArray"));
    let mut entries = vec![
        ("surfaceType", surface_type("SPLINE")),
        ("uDegree", Value::num(b.u_degree as f64)),
        ("vDegree", Value::num(b.v_degree as f64)),
        ("isRational", Value::bool(b.weights.is_some())),
        ("isUPeriodic", Value::bool(b.u_periodic)),
        ("isVPeriodic", Value::bool(b.v_periodic)),
        ("controlPoints", rows(&|q| point_value(b.poles[q])).with_tag(std_tag("surfaceGeometry.fs", "ControlPointMatrix"))),
        ("uKnots", knots(&b.u_knots)),
        ("vKnots", knots(&b.v_knots)),
    ];
    if let Some(w) = &b.weights {
        entries.push(("weights", rows(&|q| Value::num(w[q])).with_tag(std_tag("matrix.fs", "Matrix"))));
    }
    Value::map_from(entries).with_tag(std_tag("surfaceGeometry.fs", "BSplineSurface"))
}

/// A std `BSplineCurve` (knots expanded by multiplicity).
fn bspline_value(b: &k::BSplineCurveData) -> Value {
    let poles: Vec<Value> = b.poles.iter().map(|p| point_value(*p)).collect();
    let mut knots = Vec::new();
    for (kv, m) in b.knots.iter().zip(&b.mults) {
        for _ in 0..*m {
            knots.push(Value::num(*kv));
        }
    }
    let spline = std_enum("curvetype.gen.fs", "CurveType", "SPLINE").unwrap_or_else(|| Value::str("SPLINE"));
    let mut entries = vec![("curveType", spline), ("degree", Value::num(b.degree as f64)), ("dimension", Value::num(3.0)), ("isRational", Value::bool(b.weights.is_some())), ("isPeriodic", Value::bool(b.periodic)), ("controlPoints", Value::array(poles)), ("knots", Value::array(knots).with_tag(std_tag("splineUtils.fs", "KnotArray")))];
    if let Some(w) = &b.weights {
        entries.push(("weights", Value::array(w.iter().map(|x| Value::num(*x)).collect())));
    }
    Value::map_from(entries).with_tag(std_tag("curveGeometry.fs", "BSplineCurve"))
}

/// The edge as a B-spline: exact when possible; with `forceCubic` /
/// `forceNonRational` that the exact form doesn't meet, a cubic
/// non-rational interpolation through samples of the edge.
/// Live's B-spline of a circle or an ellipse (or their arcs): the exact rational cubic, spans of at most 180° (a
/// closed one two halves, periodic), from the edge's start in its direction.
fn conic_cubic(s: &k::Shape) -> Option<k::BSplineCurveData> {
    let info = s.edge_info().ok()?;
    let (center, axis, x_dir, a, b) = match info.curve {
        k::Curve::Circle { center, axis, x_dir, radius } => (center, axis, x_dir, radius, radius),
        k::Curve::Ellipse { center, axis, x_dir, major_radius, minor_radius } => (center, axis, x_dir, major_radius, minor_radius),
        _ => return None,
    };
    let u = x_dir * a;
    let mut v = axis.cross(x_dir).normalize() * b;
    let (mut t0, mut t1) = (info.first_param, info.last_param);
    if s.orientation() == k::Orientation::Reversed {
        v = -v;
        (t0, t1) = (-t1, -t0);
    }
    let sweep = t1 - t0;
    if sweep <= 1e-12 {
        return None;
    }
    let at = |t: f64| center + u * t.cos() + v * t.sin();
    let spans = (sweep / std::f64::consts::PI - 1e-9).ceil().max(1.0) as usize;
    let psi = sweep / spans as f64;
    let w = (psi / 2.0).cos();
    let (mut poles, mut weights) = (vec![at(t0)], vec![1.0]);
    for k in 0..spans {
        let (ta, tb) = (t0 + psi * k as f64, t0 + psi * (k + 1) as f64);
        let tm = (ta + tb) / 2.0;
        // The quadratic's middle pole times its weight, finite at 180°.
        let wp1 = center * w + u * tm.cos() + v * tm.sin();
        poles.push((at(ta) + wp1 * 2.0) / (1.0 + 2.0 * w));
        poles.push((at(tb) + wp1 * 2.0) / (1.0 + 2.0 * w));
        poles.push(at(tb));
        weights.extend([(1.0 + 2.0 * w) / 3.0, (1.0 + 2.0 * w) / 3.0, 1.0]);
    }
    let knots = (0..=spans).map(|k| k as f64 / spans as f64).collect();
    let mults = (0..=spans).map(|k| if k == 0 || k == spans { 4 } else { 3 }).collect();
    Some(k::BSplineCurveData { poles, weights: Some(weights), knots, mults, degree: 3, periodic: info.closed })
}

fn ev_approximate_bspline_curve(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let cx = context_arg(i, &a)?;
    let cubic = field(&a, "forceCubic").as_bool().unwrap_or(false);
    let non_rational = field(&a, "forceNonRational").as_bool().unwrap_or(false);
    on_first(i, &cx, &a, "edge", "INVALID_INPUT", |q, e| {
        let s = q.shape(e)?;
        if !non_rational && let Some(conic) = conic_cubic(&s) {
            return Some(bspline_value(&conic));
        }
        let exact = s.edge_bspline().ok()?;
        if (!cubic || exact.degree == 3) && (!non_rational || exact.weights.is_none()) {
            return Some(bspline_value(&exact));
        }
        let info = s.edge_info().ok()?;
        let n = (exact.poles.len() * 4).clamp(16, 200);
        let pts: Vec<DVec3> = (0..=n).filter_map(|j| s.point_at(info.first_param + (info.last_param - info.first_param) * j as f64 / n as f64).ok()).collect();
        let fit = k::make_interpolated_spline(&pts, &[], false).ok()?;
        Some(bspline_value(&fit.edges().first()?.edge_bspline().ok()?))
    })
}

fn surface_type(name: &str) -> Value {
    std_enum("surfacetype.gen.fs", "SurfaceType", name).unwrap_or_else(|| Value::str(name))
}

/// Add `surfaceType` (what the standard library reads) to a definition map.
fn with_surface_type(v: Value, name: &str) -> Value {
    let tag = v.tag();
    match v {
        Value::Map(m, _) => {
            let mut m = (*m).clone();
            m.insert(Value::str("surfaceType"), surface_type(name));
            Value::Map(std::sync::Arc::new(m), tag)
        }
        other => other,
    }
}

fn ev_surface_definition(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let cx = context_arg(i, &a)?;
    // Live: `{ surfaceType : OTHER }` alone instead of a B-spline surface.
    let other = field(&a, "returnBSplinesAsOther").as_bool() == Some(true);
    let v = on_first(i, &cx, &a, "face", "CANNOT_RESOLVE_PLANE", |q, e| {
        if let Some(p) = matches!(e, Ent::Datum(_) | Ent::Plane(_) | Ent::SketchRegion(..)).then(|| q.plane(e)).flatten() {
            return Some(with_surface_type(plane_value(&p), "PLANE"));
        }
        let s = q.shape(e)?;
        let cs = |o: DVec3, x: DVec3, z: DVec3| coord_system_value(o, x.normalize_or_zero(), z.normalize_or_zero());
        Some(match s.face_surface().ok()? {
            k::Surface::Plane(_) => with_surface_type(plane_value(&q.plane(e)?), "PLANE"),
            k::Surface::Cylinder { origin, axis, x_dir, radius } => with_surface_type(Value::map_from([("coordSystem", cs(origin, x_dir, axis)), ("radius", length_value(radius))]).with_tag(std_tag("surfaceGeometry.fs", "Cylinder")), "CYLINDER"),
            k::Surface::Cone { apex, axis, x_dir, half_angle, .. } => with_surface_type(Value::map_from([("coordSystem", cs(apex, x_dir, axis)), ("halfAngle", angle_value(half_angle))]).with_tag(std_tag("surfaceGeometry.fs", "Cone")), "CONE"),
            k::Surface::Sphere { center, axis, radius } => with_surface_type(Value::map_from([("coordSystem", cs(center, any_perpendicular(axis.normalize_or_zero()), axis)), ("radius", length_value(radius))]).with_tag(std_tag("surfaceGeometry.fs", "Sphere")), "SPHERE"),
            k::Surface::Torus { center, axis, major_radius, minor_radius } => with_surface_type(
                Value::map_from([("coordSystem", cs(center, any_perpendicular(axis.normalize_or_zero()), axis)), ("radius", length_value(major_radius)), ("minorRadius", length_value(minor_radius))]).with_tag(std_tag("surfaceGeometry.fs", "Torus")),
                "TORUS",
            ),
            k::Surface::Revolution { .. } => Value::map_from([("surfaceType", surface_type("REVOLVED"))]),
            k::Surface::Extrusion { .. } => Value::map_from([("surfaceType", surface_type("EXTRUDED"))]),
            k::Surface::BSpline { .. } | k::Surface::Bezier { .. } if other => Value::map_from([("surfaceType", surface_type("OTHER"))]),
            k::Surface::BSpline { .. } | k::Surface::Bezier { .. } => bspline_surface_value(&s.face_bspline().ok()?),
            _ => Value::map_from([("surfaceType", surface_type("OTHER"))]),
        })
    })?;
    Ok(v)
}

/// Convexity of an edge between two faces.
pub(super) fn convexity(q: &QueryCx, e: &Ent) -> Option<&'static str> {
    let Ent::Edge(b, x) = e else { return None };
    let shape = &q.st.ctx.bodies[*b].shape;
    let ef = shape.edge_faces().ok()?;
    let faces = ef.get(*x)?;
    if faces.len() != 2 {
        return None;
    }
    let edge = q.shape(e)?;
    let info = edge.edge_info().ok()?;
    let fa = shape.sub_shape(ShapeType::Face, faces[0] as usize).ok()?;
    let fb = shape.sub_shape(ShapeType::Face, faces[1] as usize).ok()?;
    // A line or circle between two planes, cylinders, cones, spheres or tori meets them alike all along: one sample
    // (each costs two projections and two classifications; cf-lighten asks ~140 edges a rebuild).
    let elementary = |f: &k::Shape| matches!(f.face_surface(), Ok(k::Surface::Plane(_) | k::Surface::Cylinder { .. } | k::Surface::Cone { .. } | k::Surface::Sphere { .. } | k::Surface::Torus { .. }));
    let steady = matches!(edge.edge_curve(), Ok(k::Curve::Line { .. } | k::Curve::Circle { .. })) && elementary(&fa) && elementary(&fb);
    let samples: &[f64] = if steady { &[0.5] } else { &[0.2, 0.5, 0.8] };
    let use_in_b = fb.edge_orientation_in(&edge).ok();
    let mut kinds = Vec::new();
    for &t in samples {
        let p = edge.point_at(info.first_param + (info.last_param - info.first_param) * t).ok()?;
        let (na, nb) = (fa.normal_at_point(p).ok()?.normalize_or_zero(), fb.normal_at_point(p).ok()?.normalize_or_zero());
        if na.dot(nb) > 1.0 - 1e-6 {
            kinds.push("SMOOTH");
            continue;
        }
        // Direction into face b from the edge, tangent to b: a face's material lies left of its edges as it uses
        // them, seen from outside (its normal × the curve's direction as b uses it; no classifier: cf-lighten's 140
        // edges); else the side a small step stays on b (projecting a point off a rolled wall takes ~2.5 ms); else
        // towards b's middle.
        let tangent = edge.derivatives_at(info.first_param + (info.last_param - info.first_param) * t).ok().map(|d| d[1]);
        let across = tangent.map(|d| nb.cross(d).normalize_or_zero()).filter(|a| a.length() > 0.5);
        let stays = |v: DVec3| fb.contains_point(p + v * 1e-5, 1e-6).ok();
        let into_b = match (across, use_in_b) {
            (Some(a), Some(k::Orientation::Forward)) => a,
            (Some(a), Some(k::Orientation::Reversed)) => -a,
            _ => match across.map(|a| (a, stays(a), stays(-a))) {
                Some((a, Some(true), Some(false))) => a,
                Some((a, Some(false), Some(true))) => -a,
                _ => (fb.project_point(p + (fb.centroid().ok()? - p) * 1e-3).ok()?.point - p).normalize_or_zero(),
            },
        };
        kinds.push(if into_b.dot(na) < 0.0 { "CONVEX" } else { "CONCAVE" });
    }
    kinds.dedup();
    Some(if kinds.len() == 1 { kinds[0] } else { "VARIABLE" })
}

fn ev_edge_convexity(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let cx = context_arg(i, &a)?;
    let c = on_first(i, &cx, &a, "edge", "INVALID_INPUT", convexity)?;
    Ok(std_enum("edgeconvexitytype.gen.fs", "EdgeConvexityType", c).unwrap_or_else(|| Value::str(c)))
}

fn edge_plane(q: &QueryCx, e: &Ent) -> Option<crate::display::PlaneFrame> {
    if let Ent::SketchEdge(s, _) | Ent::SketchRegionEdge(s, _) = e {
        return Some(q.st.ctx.sketches[*s].frame);
    }
    let s = q.shape(e)?;
    let info = s.edge_info().ok()?;
    match info.curve {
        k::Curve::Circle { center, axis, x_dir, .. } | k::Curve::Ellipse { center, axis, x_dir, .. } => {
            let n = axis.normalize_or_zero();
            let x = x_dir.normalize_or_zero();
            Some(crate::display::PlaneFrame { origin: center, x, y: n.cross(x), normal: n })
        }
        _ => {
            // Fit a plane through samples.
            let pts: Vec<DVec3> = (0..=8).filter_map(|j| s.point_at(info.first_param + (info.last_param - info.first_param) * j as f64 / 8.0).ok()).collect();
            let o = pts[0];
            let mut n = DVec3::ZERO;
            for w in pts.windows(2) {
                n += (w[0] - o).cross(w[1] - o);
            }
            let n = n.normalize_or_zero();
            if n == DVec3::ZERO || pts.iter().any(|p| (*p - o).dot(n).abs() > 1e-8) {
                return None;
            }
            let x = (pts[pts.len() - 1] - o).normalize_or_zero();
            Some(crate::display::PlaneFrame { origin: o, x, y: n.cross(x), normal: n })
        }
    }
}

fn ev_planar_edge(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let cx = context_arg(i, &a)?;
    let p = on_first(i, &cx, &a, "edge", "CANNOT_RESOLVE_PLANE", edge_plane)?;
    Ok(plane_value(&p))
}

fn ev_planar_edges(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let cx = context_arg(i, &a)?;
    let p = on_first(i, &cx, &a, "edges", "CANNOT_RESOLVE_PLANE", edge_plane)?;
    Ok(plane_value(&p))
}

fn ev_fillet_radius(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let cx = context_arg(i, &a)?;
    let r = on_first(i, &cx, &a, "face", "INVALID_INPUT", |q, e| {
        let s = q.shape(e)?;
        match s.face_surface().ok()? {
            k::Surface::Cylinder { radius, .. } | k::Surface::Sphere { radius, .. } => Some(radius),
            k::Surface::Torus { minor_radius, .. } => Some(minor_radius),
            // A rolling ball's B-spline (a fillet along a spline, live mf109-sp-spline-r1's 2 mm): the same curvature
            // across it everywhere.
            k::Surface::BSpline { .. } => rolled_radius(&s),
            _ => None,
        }
    })?;
    Ok(length_value(r))
}

/// The radius of a face curving the same everywhere one way across it (its larger principal curvature within a
/// hundredth on a 5 × 5 grid of its parameters).
fn rolled_radius(s: &k::Shape) -> Option<f64> {
    let grid: Vec<DVec2> = (0..25).map(|k| DVec2::new(0.1 + 0.2 * (k / 5) as f64, 0.1 + 0.2 * (k % 5) as f64)).collect();
    let ks: Vec<f64> = s.d2_at_uvs(&face_uvs(s, &grid)?).ok()?.iter().map(|d| principal_curvatures(d).map(|(a, b, ..)| a.abs().max(b.abs()))).collect::<Option<_>>()?;
    let (lo, hi) = ks.iter().fold((f64::INFINITY, 0.0f64), |(lo, hi), k| (lo.min(*k), hi.max(*k)));
    // (To 10 nm: the sampled curvature reads a 2 mm ball 1.999999 mm.)
    (lo > 0.0 && hi - lo <= 0.01 * hi).then(|| (2.0 / (lo + hi) * 1e8).round() / 1e8)
}

fn ev_edge_curvatures(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let cx = context_arg(i, &a)?;
    let params: Vec<f64> = field(&a, "parameters").as_array().map(|v| v.iter().filter_map(|x| x.as_number()).collect()).unwrap_or_default();
    let arc = field(&a, "arcLengthParameterization").as_bool().unwrap_or(true);
    let out = on_first(i, &cx, &a, "edge", "INVALID_INPUT", |q, e| {
        let s = q.shape(e)?;
        let info = s.edge_info().ok()?;
        let mut out = Vec::new();
        for t in &params {
            let (p, tangent, kappa, _) = curve_frame(&s, edge_param(&s, &info, *t, arc))?;
            let curv = kappa.length();
            let nrm = if curv > 1e-12 { kappa / curv } else { any_perpendicular(tangent) };
            // std's EdgeCurvatureResult: Z the tangent, X the normal, Y the binormal; the curvature per meter.
            let frame = coord_system_value(p, nrm, tangent);
            out.push(Value::map_from([("frame", frame), ("curvature", meter_power_value(curv, -1.0))]).with_tag(std_tag("evaluate.fs", "EdgeCurvatureResult")));
        }
        Some(out)
    })?;
    Ok(Value::array(out))
}

/// At curve parameter `u` of edge `s`, along the edge's direction: the point, the unit tangent, the curvature vector
/// and its derivative along the arc, from the curve's exact derivatives.
fn curve_frame(s: &k::Shape, u: f64) -> Option<(DVec3, DVec3, DVec3, DVec3)> {
    let [p, mut a, b, mut c] = s.derivatives_at(u).ok()?;
    if s.orientation() == k::Orientation::Reversed {
        a = -a;
        c = -c;
    }
    let l = a.length_squared();
    if l < 1e-300 {
        return None;
    }
    let m = a.dot(b);
    // kappa = (b |a|^2 - a (a . b)) / |a|^4; d kappa / ds = (d kappa / du) / |a|.
    let n = b * l - a * m;
    let dn = c * l + b * m - a * (b.dot(b) + a.dot(c));
    let kappa = n / (l * l);
    let dk = (dn / (l * l) - n * (4.0 * m) / (l * l * l)) / l.sqrt();
    Some((p, a / l.sqrt(), kappa, dk))
}
/// Parameters in [0, 1]² of a face's uv bounds, as the surface's.
fn face_uvs(s: &k::Shape, params: &[DVec2]) -> Option<Vec<DVec2>> {
    let b = s.uv_bounds().ok()?;
    Some(params.iter().map(|uv| DVec2::new(b[0] + (b[1] - b[0]) * uv.x, b[2] + (b[3] - b[2]) * uv.y)).collect())
}

/// std's second fundamental form at a point ([Su, Sv, Suu, Suv, Svv, N] there) as a world matrix: `t·M·t` is the
/// normal curvature ⟨S″, N⟩ along a unit tangent t, minus std's curvature (convex towards the outside positive:
/// `secondFF = -minCurvature · d dᵀ - maxCurvature · d dᵀ`). Also the shape operator's 2 × 2 matrix in (u, v).
fn second_form(d: &[DVec3; 6]) -> Option<(DMat3, [[f64; 2]; 2])> {
    let [su, sv, suu, suv, svv, n] = *d;
    let (e, f, g) = (su.dot(su), su.dot(sv), sv.dot(sv));
    let det = e * g - f * f;
    if det.abs() < 1e-300 {
        return None;
    }
    let (l, m, nn) = (suu.dot(n), suv.dot(n), svv.dot(n));
    // P = J G⁻¹: M = P B Pᵀ.
    let (p1, p2) = ((su * g - sv * f) / det, (sv * e - su * f) / det);
    let outer = |a: DVec3, b: DVec3| DMat3::from_cols(a * b.x, a * b.y, a * b.z);
    let mat = outer(p1, p1) * l + (outer(p1, p2) + outer(p2, p1)) * m + outer(p2, p2) * nn;
    // G⁻¹ B.
    let shape = [[(g * l - f * m) / det, (g * m - f * nn) / det], [(e * m - f * l) / det, (e * nn - f * m) / det]];
    Some((mat, shape))
}

/// std's curvatures at a point: (min, max, min direction, max direction), convex towards the outside positive.
fn principal_curvatures(d: &[DVec3; 6]) -> Option<(f64, f64, DVec3, DVec3)> {
    let (_, s) = second_form(d)?;
    let (tr, det) = (s[0][0] + s[1][1], s[0][0] * s[1][1] - s[0][1] * s[1][0]);
    let disc = (tr * tr * 0.25 - det).max(0.0).sqrt();
    // ⟨S″, N⟩ along each principal direction; std's curvature is its negative.
    let (l1, l2) = (tr * 0.5 + disc, tr * 0.5 - disc);
    let [su, sv, .., n] = *d;
    let dir = |lam: f64| {
        let (a, b) = ((s[0][1], lam - s[0][0]), (lam - s[1][1], s[1][0]));
        let (x, y) = if a.0.abs() + a.1.abs() >= b.0.abs() + b.1.abs() { a } else { b };
        (su * x + sv * y).try_normalize()
    };
    let (d1, d2) = match (dir(l1), dir(l2)) {
        (Some(a), Some(b)) if disc > 1e-12 * (1.0 + tr.abs()) => (a, b),
        _ => {
            let a = su.try_normalize().unwrap_or_else(|| any_perpendicular(n));
            (a, n.cross(a))
        }
    };
    // -l1 <= -l2: the max curvature goes with l2's direction.
    Some((-l1, -l2, d1, d2))
}

fn ev_face_curvatures(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let cx = context_arg(i, &a)?;
    let params: Vec<DVec2> = field(&a, "parameters").as_array().map(|v| v.iter().filter_map(vec2_of).collect()).unwrap_or_default();
    let out = on_first(i, &cx, &a, "face", "INVALID_INPUT", |q, e| {
        let s = q.shape(e)?;
        let surf = s.face_surface().ok()?;
        let analytic = match &surf {
            k::Surface::Plane(_) => Some((0.0, 0.0)),
            k::Surface::Cylinder { radius, .. } => Some((1.0 / radius, 0.0)),
            k::Surface::Sphere { radius, .. } => Some((1.0 / radius, 1.0 / radius)),
            _ => None,
        };
        // std's FaceCurvatureResult (an older std's evaluate.fs gets them raw: legacy.rs).
        let result = |kmin: f64, kmax: f64, dmin: DVec3, dmax: DVec3| {
            Value::map_from([("minCurvature", meter_power_value(kmin, -1.0)), ("maxCurvature", meter_power_value(kmax, -1.0)), ("minDirection", dir_value(dmin)), ("maxDirection", dir_value(dmax))])
                .with_tag(std_tag("evaluate.fs", "FaceCurvatureResult"))
        };
        let Some((k1, k2)) = analytic else {
            return s.d2_at_uvs(&face_uvs(&s, &params)?).ok()?.iter().map(|d| principal_curvatures(d).map(|(a, b, c, e)| result(a, b, c, e))).collect();
        };
        Some(face_tangent_planes(&s, &params)?.iter().map(|pl| result(k2.min(k1), k1.max(k2), pl.y, pl.x)).collect())
    })?;
    Ok(Value::array(out))
}

/// The second fundamental form's derivative along each unit tangent `directions[k]` at `parameters[k]` (per length:
/// 1 / m², std multiplies by meter ^ -2): the form across a 10 µm step each way on the surface.
fn ev_face_curvature_derivatives(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let cx = context_arg(i, &a)?;
    let params: Vec<DVec2> = field(&a, "parameters").as_array().map(|v| v.iter().filter_map(vec2_of).collect()).unwrap_or_default();
    let dirs: Vec<DVec3> = field(&a, "directions").as_array().map(|v| v.iter().filter_map(vec3_of).collect()).unwrap_or_default();
    if dirs.len() != params.len() {
        return Err(raise_error(i, "INVALID_INPUT", None));
    }
    const H: f64 = 1e-5;
    let out = on_first(i, &cx, &a, "face", "INVALID_INPUT", |q, e| {
        let s = q.shape(e)?;
        let uvs = face_uvs(&s, &params)?;
        let at = s.d2_at_uvs(&uvs).ok()?;
        let mut steps = Vec::with_capacity(2 * uvs.len());
        for ((uv, d), t) in uvs.iter().zip(&at).zip(&dirs) {
            let [su, sv, ..] = *d;
            let (e, f, g) = (su.dot(su), su.dot(sv), sv.dot(sv));
            let det = e * g - f * f;
            let (bu, bv) = (su.dot(*t), sv.dot(*t));
            let w = DVec2::new(g * bu - f * bv, e * bv - f * bu) / det;
            let len = (su * w.x + sv * w.y).length();
            if !(len > 0.0 && len.is_finite()) {
                return None;
            }
            let step = w * (H / len);
            steps.extend([*uv + step, *uv - step]);
        }
        let around = s.d2_at_uvs(&steps).ok()?;
        around
            .as_chunks::<2>()
            .0
            .iter()
            .map(|[plus, minus]| {
                let ((m1, _), (m0, _)) = (second_form(plus)?, second_form(minus)?);
                let dm = (m1 - m0) * (0.5 / H);
                Some(Value::array((0..3).map(|r| Value::array((0..3).map(|c| Value::num(dm.col(c)[r])).collect())).collect()))
            })
            .collect()
    })?;
    Ok(Value::array(out))
}

fn ev_raycast(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let cx = context_arg(i, &a)?;
    let Some((o, d)) = line_of(&field(&a, "ray")) else { return Err(i.error("evRaycast: ray should be a Line")) };
    let include_intersections = field(&a, "closest").as_bool().map(|c| !c).unwrap_or(false);
    // Hits behind the origin too (negative distances) when asked.
    let behind = field(&a, "includeIntersectionsBehind").as_bool() == Some(true);
    let hits = with_ents(i, &cx, &field(&a, "entities"), |_, q, ents| {
        let ray = k::make_line(if behind { o - d * 1e4 } else { o }, o + d * 1e4).ok();
        let mut hits = Vec::new();
        for e in &ents {
            let (Some(s), Some(r)) = (q.shape(e), &ray) else { continue };
            for f in if s.shape_type() == ShapeType::Face { vec![s.clone()] } else { s.faces() } {
                if let Ok(dist) = k::distance(&f, r)
                    && dist.distance < 1e-8
                {
                    let t = (dist.point_b - o).dot(d);
                    hits.push((t, q.to_ref(e), dist.point_b, param_on(&f, dist.point_b)));
                }
            }
        }
        hits.sort_by(|a, b| a.0.total_cmp(&b.0));
        Ok(hits)
    })?;
    let take = if include_intersections { hits.len() } else { hits.len().min(1) };
    let mut out = Vec::new();
    // Live hit keys: distance, entity, entityType, intersection, parameter.
    let face = std_enum("query.fs", "EntityType", "FACE").unwrap_or_else(|| Value::str("FACE"));
    for (t, r, p, uv) in hits.into_iter().take(take) {
        // One entity: qTransient(id), as std's RaycastResult has it (and the bare id for a std before 2473: legacy.rs).
        let q = super::query::transient_query(cx.state.lock().transient(&r));
        out.push(Value::map_from([("entity", q), ("entityType", face.clone()), ("intersection", point_value(p)), ("distance", length_value(t)), ("parameter", uv)]));
    }
    Ok(Value::array(out))
}

fn face_pair(a: &k::Shape, b: &k::Shape) -> bool {
    a.shape_type() == k::ShapeType::Face && b.shape_type() == k::ShapeType::Face
}

/// Two touching faces cross (interfere) when they meet along a curve inside
/// both; touching along a boundary or lying on each other is abutting
/// (std Tab: a tab on its wall, live sm8). Faces of two solids lying on each
/// other interfere: from opposite sides (a boss sketched on a part's face)
/// std's boolean heuristics then pick Add, as live (qa5 EXT1); from the same
/// side the solids overlap there (a Part mirror's copy of a block with a boss
/// off its plane: live's Mirror picks Add, psui's mirror-part-entities).
///
/// Only faces on one surface can lie on each other, so only those get the
/// faces' common; the section runs under a bound of work and one that takes
/// more counts as crossing (on a fuzz body's curved faces a pair's common
/// and section took up to 28 s, and a Part mirror's editing logic over 11
/// such parts never finished: qa MIRROR-HANG-402). Work, not time: the same
/// answer on a fast or a busy machine (core's DRAFT-NONDETERMINISTIC sweep).
fn faces_cross(a: &k::Shape, b: &k::Shape, solids: bool) -> bool {
    faces_cross_within(a, b, solids, SECTION_WORK)
}

fn faces_cross_within(a: &k::Shape, b: &k::Shape, solids: bool, work: u64) -> bool {
    if one_surface(a, b) && let Some(c) = k::common(a, b).ok().filter(|c| c.shape.area().is_ok_and(|x| x > 1e-12)) {
        let facing = || {
            let p = c.shape.faces().first()?.bounding_box(false).ok()?.center();
            Some(a.normal_at_point(p).ok()?.dot(b.normal_at_point(p).ok()?) < 0.0)
        };
        return solids && facing().is_some();
    }
    let sec = match k::with_section_work(work, || k::section(a, b)) {
        Ok(sec) => sec,
        Err(e) => return e.to_string().contains("took too much work"),
    };
    sec.shape.edges().iter().any(|e| {
        let Ok(info) = e.edge_info() else { return false };
        let Ok(m) = e.point_at(0.5 * (info.first_param + info.last_param)) else { return false };
        off_edges(a, m) && off_edges(b, m)
    })
}

/// The steps of work (OCCT's checks of its break hook and progress, run
/// serially) a section of two touching faces may take in [`faces_cross`]:
/// about 0.5 s of CPU on vibe5 (a section of a plate with 36 holes, 37k steps
/// in 37 ms).
const SECTION_WORK: u64 = 500_000;

/// Whether two faces lie on one plane, cylinder, cone, sphere or torus.
fn one_surface(a: &k::Shape, b: &k::Shape) -> bool {
    const TOL: f64 = 1e-7;
    let (Ok(sa), Ok(sb)) = (a.face_surface(), b.face_surface()) else { return false };
    let parallel = |u: DVec3, v: DVec3| u.normalize_or_zero().cross(v.normalize_or_zero()).length() < 1e-9;
    // The distance from `p` to the line through `o` along `d`.
    let off = |p: DVec3, o: DVec3, d: DVec3| (p - o).reject_from(d.normalize_or_zero()).length();
    match (sa, sb) {
        (k::Surface::Plane(p), k::Surface::Plane(q)) => parallel(p.normal, q.normal) && (q.origin - p.origin).dot(p.unit_normal()).abs() < TOL,
        (k::Surface::Cylinder { origin: o1, axis: a1, radius: r1, .. }, k::Surface::Cylinder { origin: o2, axis: a2, radius: r2, .. }) => parallel(a1, a2) && (r1 - r2).abs() < TOL && off(o2, o1, a1) < TOL,
        (k::Surface::Cone { axis: a1, half_angle: h1, apex: p1, .. }, k::Surface::Cone { axis: a2, half_angle: h2, apex: p2, .. }) => parallel(a1, a2) && (h1.abs() - h2.abs()).abs() < 1e-9 && p1.distance(p2) < TOL,
        (k::Surface::Sphere { center: c1, radius: r1, .. }, k::Surface::Sphere { center: c2, radius: r2, .. }) => c1.distance(c2) < TOL && (r1 - r2).abs() < TOL,
        (k::Surface::Torus { center: c1, axis: a1, major_radius: m1, minor_radius: n1 }, k::Surface::Torus { center: c2, axis: a2, major_radius: m2, minor_radius: n2 }) => {
            c1.distance(c2) < TOL && parallel(a1, a2) && (m1 - m2).abs() < TOL && (n1 - n2).abs() < TOL
        }
        _ => false,
    }
}

/// How far apart two boxes may be and their shapes still touch (the
/// collision tolerance, with room for the boxes' own rounding).
const BOX_GAP: f64 = 1e-7;
/// How far a solid inside another may stick out of the other's tight box
/// (the tight boxes' own error).
const HOLD_GAP: f64 = 1e-6;

/// Whether a face lies on a plane, cylinder, cone, sphere or torus (their sections are quick).
fn analytic(f: &k::Shape) -> bool {
    matches!(f.face_surface(), Ok(k::Surface::Plane(_) | k::Surface::Cylinder { .. } | k::Surface::Cone { .. } | k::Surface::Sphere { .. } | k::Surface::Torus { .. }))
}

/// Whether `p` lies off every edge of face `f`.
fn off_edges(f: &k::Shape, p: DVec3) -> bool {
    let Ok(v) = k::make_vertex(p) else { return false };
    f.edges().iter().all(|e| k::distance(&v, e).is_ok_and(|d| d.distance > 1e-7))
}

/// Two solids' common as [`crossing_in_common`] reads it: its volume, per face the faces of the first and of the
/// second solid it comes from, and its edges with their faces.
struct CommonOf {
    volume: Option<f64>,
    from: Vec<(Vec<u32>, Vec<u32>)>,
    edges: Vec<(k::Shape, Vec<u32>)>,
}

/// Two solids and their common.
type CommonEntry = (k::Shape, k::Shape, std::rc::Rc<Option<CommonOf>>);

thread_local! {
    /// The last few solid pairs' commons: an editing logic asks evCollision of the same bodies again (std's
    /// faceToFaceCollisionsContainInterferences, one call a face pair).
    static COMMONS: std::cell::RefCell<Vec<CommonEntry>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn common_of(a: &k::Shape, b: &k::Shape) -> std::rc::Rc<Option<CommonOf>> {
    if let Some(c) = COMMONS.with_borrow(|cs| cs.iter().find(|(x, y, _)| x.is_same(a) && y.is_same(b)).map(|c| c.2.clone())) {
        return c;
    }
    let made = k::common(a, b).ok().map(|r| {
        let faces = r.shape.count(k::ShapeType::Face);
        let mut from = vec![(Vec::new(), Vec::new()); faces];
        for h in &r.history.records {
            let image = matches!(h.relation, k::Relation::Modified | k::Relation::Kept);
            if !image || h.input_kind != k::ShapeType::Face || h.output_kind != k::ShapeType::Face {
                continue;
            }
            if let Some(f) = from.get_mut(h.output_index as usize) {
                if h.arg == 0 { f.0.push(h.input_index) } else { f.1.push(h.input_index) }
            }
        }
        let edges = r.shape.edges().into_iter().zip(r.shape.edge_faces().unwrap_or_default()).collect();
        CommonOf { volume: r.shape.volume().ok(), from, edges }
    });
    let c = std::rc::Rc::new(made);
    COMMONS.with_borrow_mut(|cs| {
        if cs.len() >= 4 {
            cs.remove(0);
        }
        cs.push((a.clone(), b.clone(), c.clone()));
    });
    c
}

/// Whether face `t` of solid `s` and face `g` of solid `o` cross (meet along a curve inside both), read from the
/// solids' common: where two faces of solids cross, the common's boundary turns from one to the other, an edge of
/// it. None when a face isn't found among its solid's, or the faces only touch tangentially along such an edge (the
/// section decides). It also finds shallow crossings sections miss (the impeller's Extrude Flansch side and the
/// shell's offset face, 0.4-3.8 degrees apart along 5.6 mm).
fn crossing_in_common(c: &CommonOf, s: &k::Shape, o: &k::Shape, t: &k::Shape, g: &k::Shape) -> Option<bool> {
    let ti = s.faces().iter().position(|f| f.is_same(t))? as u32;
    let gi = o.faces().iter().position(|f| f.is_same(g))? as u32;
    let of = |f: u32, first: bool, i: u32| c.from.get(f as usize).is_some_and(|(a, b)| if first { a.contains(&i) } else { b.contains(&i) });
    let mut tangent = false;
    for (e, fs) in &c.edges {
        let [f1, f2] = fs[..] else { continue };
        if !((of(f1, true, ti) && of(f2, false, gi)) || (of(f2, true, ti) && of(f1, false, gi))) {
            continue;
        }
        let Ok(info) = e.edge_info() else { continue };
        let at = |f: f64| e.point_at(info.first_param + f * (info.last_param - info.first_param));
        if !at(0.5).is_ok_and(|m| off_edges(t, m) && off_edges(g, m)) {
            continue;
        }
        let apart = |m: DVec3| t.normal_at_point(m).ok().zip(g.normal_at_point(m).ok()).is_some_and(|(nt, ng)| nt.cross(ng).length() > 1e-3);
        if [0.25, 0.5, 0.75].into_iter().any(|f| at(f).is_ok_and(apart)) {
            return Some(true);
        }
        tangent = true;
    }
    (!tangent).then_some(false)
}

fn ev_collision_detection(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let cx = context_arg(i, &a)?;
    let tools = super::query::evaluate_refs(i, &cx, &field(&a, "tools"))?;
    let targets = super::query::evaluate_refs(i, &cx, &field(&a, "targets"))?;
    // `owners` (std's passOwners): faces, edges and vertices count as their
    // bodies (live: then the same as body against body).
    let owners = field(&a, "owners").as_bool() == Some(true);
    // Per face, as live: a body's faces, each with its body (std Tab's
    // editing logic reads `tool`'s plane).
    // (entity, its body, shape, its solid's shape)
    type Hit = (crate::reference::Reference, Option<crate::reference::Reference>, k::Shape, Option<k::Shape>);
    // The solid bodies among the inputs (for containment).
    type Solids = Vec<(crate::reference::Reference, k::Shape)>;
    // The faces standing for a mesh part's facets (each facet read as its one face).
    type Meshes = std::collections::HashSet<crate::reference::Reference>;
    let shapes = |refs: &[crate::reference::Reference]| -> (Vec<Hit>, Solids, Meshes) {
        let st = cx.state.lock();
        let q = QueryCx::new(&st);
        let solid = |b: usize| st.ctx.bodies[b].kind == crate::display::BodyKind::Solid;
        let mut out = Vec::new();
        let mut solids = Vec::new();
        let mut meshes = Meshes::new();
        let mut seen = std::collections::HashSet::new();
        for r in refs {
            for e in q.from_ref(r) {
                let (e, r) = match q.owner(&e) {
                    Some(o @ Ent::Body(_)) if owners && !matches!(e, Ent::Body(_)) => (o.clone(), q.to_ref(&o)),
                    _ => (e, r.clone()),
                };
                match e {
                    Ent::Body(b) => {
                        if !seen.insert(b) {
                            continue;
                        }
                        let body = &st.ctx.bodies[b];
                        // A mesh part (one face without a surface) as its facets, each read as that face: the distances
                        // need surfaces (live import24-stl-boolean-union s31: an Extrude through an STL part opens on Add).
                        let faceted = if body.shape.is_mesh() { body.shape.faceted().ok() } else { None };
                        let shape = faceted.as_ref().unwrap_or(&body.shape);
                        if solid(b) {
                            solids.push((r.clone(), shape.clone()));
                        }
                        if faceted.is_some() {
                            meshes.insert(q.to_ref(&Ent::Face(b, 0)));
                        }
                        for (fi, f) in shape.faces().into_iter().enumerate() {
                            let fi = if faceted.is_some() { 0 } else { fi };
                            out.push((q.to_ref(&Ent::Face(b, fi)), Some(r.clone()), f, solid(b).then(|| shape.clone())));
                        }
                        // A wire body: its edges (std Fill pattern finds the instances crossing the border so).
                        if body.kind == crate::display::BodyKind::Wire {
                            for (ei, e) in body.shape.edges().into_iter().enumerate() {
                                out.push((q.to_ref(&Ent::Edge(b, ei)), Some(r.clone()), e, None));
                            }
                        }
                    }
                    _ => {
                        let owner = q.owner(&e);
                        let of_solid = match &owner {
                            Some(Ent::Body(b)) if solid(*b) => Some(st.ctx.bodies[*b].shape.clone()),
                            _ => None,
                        };
                        if let Some(s) = q.shape(&e) {
                            out.push((r.clone(), owner.map(|o| q.to_ref(&o)), s, of_solid));
                        }
                    }
                }
            }
        }
        (out, solids, meshes)
    };
    let ((ts, tool_solids, tool_meshes), (gs, target_solids, target_meshes)) = (shapes(&tools), shapes(&targets));
    // Shapes whose boxes are apart never touch: only pairs whose boxes meet
    // need the kernel's distance (most of a Part Studio's pairs).
    let bbox = |s: &k::Shape| s.bounding_box(false).ok();
    let meet = |a: &Option<k::BoundingBox>, b: &Option<k::BoundingBox>| match (a, b) {
        (Some(a), Some(b)) => (a.min - BOX_GAP).cmple(b.max).all() && (b.min - BOX_GAP).cmple(a.max).all(),
        _ => true,
    };
    let (tbox, gbox): (Vec<_>, Vec<_>) = (ts.iter().map(|h| bbox(&h.2)).collect(), gs.iter().map(|h| bbox(&h.2)).collect());
    let (tsbox, gsbox): (Vec<_>, Vec<_>) = (tool_solids.iter().map(|s| bbox(&s.1)).collect(), target_solids.iter().map(|s| bbox(&s.1)).collect());
    // (Each its transient query, as live's qTransient(id): an older std's evCollision wraps the raw ids itself.)
    let one = |r: &crate::reference::Reference| match super::query::transient_queries(&cx, std::slice::from_ref(r)) {
        Value::Array(a, _) if a.len() == 1 => a[0].clone(),
        _ => super::query::query_of_refs(&cx, std::slice::from_ref(r)),
    };
    let clash = |kind: &str| std_enum("clashtype.gen.fs", "ClashType", kind).unwrap_or_else(|| Value::str(kind));
    // Solid body pairs where one holds the other (live "fs (10-25 f)"):
    // (tool body, target body, the tool is the inner one).
    // Only a solid whose tight box holds the other's can hold the other.
    let tight = |s: &k::Shape| s.bounding_box(true).ok();
    let holds = |a: &Option<k::BoundingBox>, b: &Option<k::BoundingBox>| match (a, b) {
        (Some(a), Some(b)) => (a.min - HOLD_GAP).cmple(b.min).all() && b.max.cmple(a.max + HOLD_GAP).all(),
        _ => true,
    };
    let (tstight, gstight): (Vec<_>, Vec<_>) = (tool_solids.iter().map(|_| std::cell::OnceCell::new()).collect(), target_solids.iter().map(|_| std::cell::OnceCell::new()).collect());
    // Each solid's volume once (a hose's routing compared each pair's anew: 49 integrals, 0.1 s a Hose Routing).
    let (tsvol, gsvol): (Vec<std::cell::OnceCell<f64>>, Vec<std::cell::OnceCell<f64>>) = (tool_solids.iter().map(|_| std::cell::OnceCell::new()).collect(), target_solids.iter().map(|_| std::cell::OnceCell::new()).collect());
    let mut inside = Vec::new();
    for ((((tb, t), tx), tt), tv) in tool_solids.iter().zip(&tsbox).zip(&tstight).zip(&tsvol) {
        for ((((gb, g), gx), gt), gv) in target_solids.iter().zip(&gsbox).zip(&gstight).zip(&gsvol) {
            if tb == gb || !meet(tx, gx) {
                continue;
            }
            i.check_deadline()?;
            let (tt, gt) = (tt.get_or_init(|| tight(t)), gt.get_or_init(|| tight(g)));
            // A solid with a vertex outside the other isn't inside it (no common to build: 1-3 s on the impeller).
            let out_of = |a: &k::Shape, b: &k::Shape| a.vertices().iter().take(8).any(|v| v.vertex_point().is_ok_and(|p| b.classify_point(p, 1e-7).is_ok_and(|c| c == k::PointClass::Outside)));
            if !(holds(gt, tt) && !out_of(t, g)) && !(holds(tt, gt) && !out_of(g, t)) {
                continue;
            }
            if !k::distance(t, g).is_ok_and(|d| d.distance <= 1e-8) {
                continue;
            }
            let Some(common) = common_of(t, g).as_ref().as_ref().and_then(|c| c.volume) else { continue };
            let (vt, vg) = (*tv.get_or_init(|| t.volume().unwrap_or(0.0).abs()), *gv.get_or_init(|| g.volume().unwrap_or(0.0).abs()));
            let near = |a: f64, b: f64| (a.abs() - b).abs() <= 1e-9 * b.max(1e-15);
            // (Equal solids overlap whole: the tool counts as inside, as live's Add of a Sweep that rebuilds the part.)
            if near(common, vt) && (vt < vg || near(vt, vg)) {
                inside.push((tb.clone(), gb.clone(), true));
            } else if near(common, vg) && vg < vt {
                inside.push((tb.clone(), gb.clone(), false));
            }
        }
    }
    let contained = |tb: &Option<crate::reference::Reference>, gb: &Option<crate::reference::Reference>| inside.iter().any(|(t, g, _)| Some(t) == tb.as_ref() && Some(g) == gb.as_ref());
    // A planar face's plane (a point, its unit normal), found once when asked: a shape whose box lies wholly on one
    // side of it, past the touching gap, is apart from it (no distance to measure: 2 ms a pair of
    // cf-sheet-metal-model-plus' walls in its Extrude 4).
    type PlaneOf = std::cell::OnceCell<Option<(DVec3, DVec3)>>;
    let (tplane, gplane): (Vec<PlaneOf>, Vec<PlaneOf>) = (ts.iter().map(|_| PlaneOf::new()).collect(), gs.iter().map(|_| PlaneOf::new()).collect());
    let plane_of = |s: &k::Shape| s.face_plane().ok().flatten().map(|p| (p.origin, p.normal.normalize()));
    let beside = |pl: &Option<(DVec3, DVec3)>, b: &Option<k::BoundingBox>| {
        let (Some((o, n)), Some(b)) = (pl, b) else { return false };
        let side = |c: DVec3| (c - *o).dot(*n);
        let corners = (0..8).map(|k| DVec3::new([b.min.x, b.max.x][k & 1], [b.min.y, b.max.y][k >> 1 & 1], [b.min.z, b.max.z][k >> 2]));
        let (lo, hi) = corners.map(side).fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), d| (lo.min(d), hi.max(d)));
        lo > BOX_GAP || hi < -BOX_GAP
    };
    let mut out: Vec<(&str, Vec<(&str, Value)>)> = Vec::new();
    let mut pairs: std::collections::HashMap<(crate::reference::Reference, crate::reference::Reference), usize> = std::collections::HashMap::new();
    let mut touched = std::collections::HashSet::new();
    for (((tr, tb, t, ts_solid), tx), tp) in ts.iter().zip(&tbox).zip(&tplane) {
        for (((gr, gb, g, gs_solid), gx), gp) in gs.iter().zip(&gbox).zip(&gplane) {
            let solids = ts_solid.as_ref().zip(gs_solid.as_ref());
            if t.is_same(g) || !meet(tx, gx) {
                continue;
            }
            if beside(tp.get_or_init(|| plane_of(t)), gx) || beside(gp.get_or_init(|| plane_of(g)), tx) {
                continue;
            }
            i.check_deadline()?;
            let Ok(d) = k::distance(t, g) else { continue };
            if d.distance > 1e-8 {
                continue;
            }
            // A body inside another touching its boundary: its touching
            // faces interfere (live "fs (10-25 f)" (1)).
            let kind = if contained(tb, gb) {
                "INTERFERE"
            } else if face_pair(t, g) {
                // Faces of two solids on curved surfaces whose sections are slow (B-spline, offset, swept): they
                // cross where the solids' common has an edge between them (2.2-7.5 s a section on the impeller's
                // offset faces, a depth edit of Extrude Flansch hit the dialog's 15 s limit).
                let fast = solids.filter(|_| !(analytic(t) && analytic(g)) && !one_surface(t, g)).and_then(|(s, o)| crossing_in_common(common_of(s, o).as_ref().as_ref()?, s, o, t, g));
                if fast.unwrap_or_else(|| faces_cross(t, g, solids.is_some())) { "INTERFERE" } else { "ABUT_NO_CLASS" }
            } else {
                match k::common(t, g).ok().and_then(|c| c.shape.volume().ok()) {
                    Some(v) if v > 1e-15 => "INTERFERE",
                    _ => "ABUT_NO_CLASS",
                }
            };
            touched.insert((tb.clone(), gb.clone()));
            // A mesh's facets are one face: one entry for it, interfering where any facet does. Only a mesh's: the
            // entries of other faces, edges and owners stay one per pair of shapes, as before (std Fill pattern
            // counts them: qa CUT1214-FILL-PATTERN-NONMANIFOLD, cf-fill-pattern 1736 instances, not 1800 and an error).
            if tool_meshes.contains(tr) || target_meshes.contains(gr) {
                match pairs.entry((tr.clone(), gr.clone())) {
                    std::collections::hash_map::Entry::Occupied(e) => {
                        if kind == "INTERFERE" {
                            out[*e.get()].0 = kind;
                        }
                        continue;
                    }
                    std::collections::hash_map::Entry::Vacant(e) => {
                        e.insert(out.len());
                    }
                }
            }
            let mut m = vec![("type", clash(kind)), ("tool", one(tr)), ("target", one(gr))];
            if let Some(b) = tb {
                m.push(("toolBody", one(b)));
            }
            if let Some(b) = gb {
                m.push(("targetBody", one(b)));
            }
            out.push((kind, m));
        }
    }
    let mut out: Vec<Value> = out
        .into_iter()
        .map(|(kind, mut m)| {
            m[0].1 = clash(kind);
            Value::map_from(m)
        })
        .collect();
    // One touching nothing: one entry for the two bodies (live (2), (3)).
    for (tb, gb, tool_inner) in inside {
        if touched.contains(&(Some(tb.clone()), Some(gb.clone()))) {
            continue;
        }
        let kind = if tool_inner { "TOOL_IN_TARGET" } else { "TARGET_IN_TOOL" };
        out.push(Value::map_from([("type", clash(kind)), ("tool", one(&tb)), ("target", one(&gb)), ("toolBody", one(&tb)), ("targetBody", one(&gb))]));
    }
    Ok(Value::array(out))
}

fn ev_face_periodicity(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let cx = context_arg(i, &a)?;
    let r = on_first(i, &cx, &a, "face", "INVALID_INPUT", |q, e| {
        Some(match q.shape(e)?.face_surface().ok()? {
            k::Surface::Cylinder { .. } | k::Surface::Cone { .. } => [true, false],
            k::Surface::Sphere { .. } => [true, false],
            k::Surface::Torus { .. } => [true, true],
            k::Surface::BSpline { u_periodic, v_periodic, .. } => [u_periodic, v_periodic],
            _ => [false, false],
        })
    })?;
    Ok(Value::array(vec![Value::bool(r[0]), Value::bool(r[1])]))
}

/// std topologyUtils clusterBodies: groups of bodies with identical topology
/// and geometry up to a rigid motion (not reflection), as indices into the
/// evaluated `bodies`. Compared by entity counts, the measure (volume, area
/// or length) and the inertia tensor's rotation invariants, each within
/// `relativeTolerance`.
fn cluster_bodies(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let cx = context_arg(i, &a)?;
    let tol = field(&a, "relativeTolerance").as_number().unwrap_or(1e-6);
    let signatures = with_ents(i, &cx, &field(&a, "bodies"), |_, q, ents| {
        Ok(ents
            .iter()
            .map(|e| {
                let s = q.shape(e)?;
                let props = if !s.solids().is_empty() {
                    k::volume_properties(&s)
                } else if !s.faces().is_empty() {
                    k::surface_properties(&s)
                } else {
                    k::linear_properties(&s)
                }
                .ok()?;
                let m = props.inertia;
                let tr = m.x_axis.x + m.y_axis.y + m.z_axis.z;
                let tr2 = (m * m).x_axis.x + (m * m).y_axis.y + (m * m).z_axis.z;
                let counts = [s.count(ShapeType::Face), s.count(ShapeType::Edge), s.count(ShapeType::Vertex)];
                Some((counts, [props.mass, tr, 0.5 * (tr * tr - tr2), m.determinant()]))
            })
            .collect::<Vec<_>>())
    })?;
    let same = |x: f64, y: f64| (x - y).abs() <= tol * x.abs().max(y.abs()) + 1e-30;
    let mut clusters: Vec<Vec<usize>> = Vec::new();
    for (k, sig) in signatures.iter().enumerate() {
        let found = sig.as_ref().and_then(|(c, v)| {
            clusters.iter().position(|cl| match &signatures[cl[0]] {
                Some((c0, v0)) => c0 == c && v0.iter().zip(v).all(|(x, y)| same(*x, *y)),
                None => false,
            })
        });
        match found {
            Some(ci) => clusters[ci].push(k),
            None => clusters.push(vec![k]),
        }
    }
    Ok(Value::array(clusters.into_iter().map(|cl| Value::array(cl.into_iter().map(|k| Value::num(k as f64)).collect())).collect()))
}

/// `@constructPaths`: the edges chained end to end into [Path]s (std
/// path.fs), each starting from the first unused edge in query order;
/// `flipped` marks edges traversed backwards.
fn construct_paths(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    const TOL: f64 = 1e-8;
    let cx = context_arg(i, &a)?;
    let edges = field(&a, "edges");
    let segs: Vec<(crate::reference::Reference, DVec3, DVec3, bool)> = with_ents(i, &cx, &edges, |_, q, ents| {
        Ok(ents
            .iter()
            .filter(|e| matches!(e, Ent::Edge(..)))
            .filter_map(|e| {
                let info = q.shape(e)?.edge_info().ok()?;
                Some((q.to_ref(e), info.start, info.end, info.closed))
            })
            .collect())
    })?;
    let near = |p: DVec3, q: DVec3| p.distance(q) <= TOL;
    let ends = |k: usize, flipped: bool| if flipped { (segs[k].2, segs[k].1) } else { (segs[k].1, segs[k].2) };
    let mut used = vec![false; segs.len()];
    let mut paths = Vec::new();
    for first in 0..segs.len() {
        if used[first] {
            continue;
        }
        used[first] = true;
        let mut chain = std::collections::VecDeque::from([(first, false)]);
        // Forward from the chain's end, then backward from its start.
        while let Some(next) = (0..segs.len()).filter(|k| !used[*k]).find_map(|k| {
            let end = ends(chain.back()?.0, chain.back()?.1).1;
            if near(segs[k].1, end) {
                Some((k, false))
            } else if near(segs[k].2, end) {
                Some((k, true))
            } else {
                None
            }
        }) {
            used[next.0] = true;
            chain.push_back(next);
        }
        while let Some(prev) = (0..segs.len()).filter(|k| !used[*k]).find_map(|k| {
            let start = ends(chain.front()?.0, chain.front()?.1).0;
            if near(segs[k].2, start) {
                Some((k, false))
            } else if near(segs[k].1, start) {
                Some((k, true))
            } else {
                None
            }
        }) {
            used[prev.0] = true;
            chain.push_front(prev);
        }
        let (front, back) = (chain[0], chain[chain.len() - 1]);
        let closed = if chain.len() == 1 { segs[front.0].3 || near(segs[front.0].1, segs[front.0].2) } else { near(ends(front.0, front.1).0, ends(back.0, back.1).1) };
        let refs: Vec<crate::reference::Reference> = chain.iter().map(|(k, _)| segs[*k].0.clone()).collect();
        let path = Value::map_from([
            ("edges", super::query::transient_queries(&cx, &refs)),
            ("flipped", Value::array(chain.iter().map(|(_, f)| Value::bool(*f)).collect())),
            ("closed", Value::bool(closed)),
        ]);
        paths.push(path.with_tag(std_tag("path.fs", "Path")));
    }
    Ok(Value::array(paths))
}

/// `@approximateSpline`: each target's positions approximated by a B-spline of `degree` with the fewest control points,
/// up to `maxControlPoints`, within `tolerance` (a straight edge to degree 3 is its 4-point cubic, as live; psui's edit-curve-approximate-planarize had 202), its end tangents kept along the
/// derivatives given (live ec67-approx-keep: 6 of 6). A closed target or one without those settings: interpolated.
fn approximate_spline(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let def = a.get(1).cloned().unwrap_or_default();
    let periodic = def.get("isPeriodic").as_bool().unwrap_or(false);
    let degree = def.get("degree").as_number().map(|d| d.round() as usize);
    let tolerance = length_of(def.get("tolerance"));
    let max_cps = def.get("maxControlPoints").as_number().map(|n| n.round() as usize);
    let mut out = Vec::new();
    for t in def.get("targets").as_array().iter().flat_map(|v| v.iter()) {
        let mut pts: Vec<DVec3> = t.get("positions").as_array().map(|v| v.iter().filter_map(vec3_of).collect()).unwrap_or_default();
        if periodic && pts.len() > 2 && pts[0].distance(pts[pts.len() - 1]) < 1e-9 {
            pts.pop();
        }
        let tangents: Vec<DVec3> = match (vec3_of(t.get("startDerivative")), vec3_of(t.get("endDerivative"))) {
            (Some(s), Some(e)) if !periodic => vec![s, e],
            _ => Vec::new(),
        };
        let ends = (vec3_of(t.get("startDerivative")).and_then(DVec3::try_normalize), vec3_of(t.get("endDerivative")).and_then(DVec3::try_normalize));
        let fitted = match (degree, tolerance, max_cps) {
            (Some(p), Some(tol), Some(max)) if !periodic && p >= 1 => fewest_points_fit(&pts, p, max, tol, ends),
            _ => None,
        };
        let curve = fitted.or_else(|| k::make_interpolated_spline(&pts, &tangents, periodic).ok().and_then(|s| s.edges().first()?.edge_bspline().ok()));
        match curve {
            Some(c) => out.push(bspline_value(&c)),
            None => return Err(raise_error(i, "BAD_BSPLINECURVE_DEFINITION", None)),
        }
    }
    Ok(Value::array(out))
}

/// The unit tangents a fit keeps at its start and end (std's Keep start / end derivative).
type Ends = (Option<DVec3>, Option<DVec3>);

/// The fewest poles a fit holding `ends` has: the two end points and one free neighbour per kept tangent.
fn fewest_poles(ends: Ends) -> usize {
    2 + ends.0.is_some() as usize + ends.1.is_some() as usize
}

/// The least-squares fit of `pts` with the fewest control points (`degree` + 1 to `max`) whose distance from every
/// point is within `tol`; the `max` one when none is.
fn fewest_points_fit(pts: &[DVec3], degree: usize, max: usize, tol: f64, ends: Ends) -> Option<k::BSplineCurveData> {
    let hi = max.min(pts.len());
    let lo = (degree + 1).max(fewest_poles(ends));
    if hi < lo {
        return None;
    }
    // (Counted up: the deviation doesn't always fall as points are added, live core approx-knots-1210's chain 0.087 mm
    // with 8, 0.116 with 9.)
    for n in lo..hi {
        let (curve, dev) = least_squares_bspline(pts, degree, n, ends)?;
        if dev <= tol {
            return Some(curve);
        }
    }
    least_squares_bspline(pts, degree, hi, ends).map(|r| r.0)
}

/// The clamped B-spline of `degree` with `n` control points nearest `pts` in least squares, its ends on the first
/// and last point (Piegl & Tiller A9.7: chord-length parameters, knots as live's), with its largest distance from
/// the points.
fn least_squares_bspline(pts: &[DVec3], degree: usize, n: usize, ends: Ends) -> Option<(k::BSplineCurveData, f64)> {
    let (m, p) = (pts.len().checked_sub(1)?, degree);
    if n < (p + 1).max(fewest_poles(ends)) || n > m + 1 {
        return None;
    }
    let total: f64 = pts.windows(2).map(|w| w[0].distance(w[1])).sum();
    if total.is_nan() || total <= 0.0 {
        return None;
    }
    let mut t = vec![0.0; m + 1];
    let mut acc = 0.0;
    for k in 1..=m {
        acc += pts[k].distance(pts[k - 1]);
        t[k] = acc / total;
    }
    t[m] = 1.0;
    let mut u = vec![0.0; n + p + 1];
    u[n..].fill(1.0);
    // Knots equally spaced in a length weighted by the points' curvature against the target's largest (live
    // core approx-knots-1210: lines 1, arcs 2.148 whatever their radius, within 0.02 mm; cov2's Curve 2 within 0.005).
    let turn: Vec<f64> = (0..=m)
        .map(|k| {
            if k == 0 || k == m {
                return 0.0;
            }
            let (a, b) = (pts[k] - pts[k - 1], pts[k + 1] - pts[k]);
            let len = 0.5 * (a.length() + b.length());
            if len > 0.0 { a.cross(b).length().atan2(a.dot(b)) / len } else { 0.0 }
        })
        .collect();
    let most = turn.iter().cloned().fold(0.0, f64::max);
    let weight = |k: usize| if most > 0.0 { 1.0 + 1.148 * (turn[k] / most).powf(0.75) } else { 1.0 };
    let mut w = vec![0.0; m + 1];
    for k in 1..=m {
        w[k] = w[k - 1] + 0.5 * (weight(k - 1) + weight(k)) * (t[k] - t[k - 1]);
    }
    let wt = w[m];
    let mut k = 1;
    for j in 1..n - p {
        let at = wt * j as f64 / (n - p) as f64;
        while k < m && w[k] < at {
            k += 1;
        }
        let span = w[k] - w[k - 1];
        u[p + j] = if span > 0.0 { t[k - 1] + (t[k] - t[k - 1]) * (at - w[k - 1]) / span } else { t[k] };
    }
    // The nonzero basis functions at `x`: (first index, values) (Piegl & Tiller A2.2).
    let basis = |x: f64| -> (usize, Vec<f64>) {
        let span = if x >= u[n] { n - 1 } else { (p..n).rev().find(|&s| u[s] <= x).unwrap_or(p) };
        let mut nb = vec![0.0; p + 1];
        let (mut left, mut right) = (vec![0.0; p + 1], vec![0.0; p + 1]);
        nb[0] = 1.0;
        for j in 1..=p {
            left[j] = x - u[span + 1 - j];
            right[j] = u[span + j] - x;
            let mut saved = 0.0;
            for r in 0..j {
                let den = right[r + 1] + left[j - r];
                let tmp = if den.abs() > 0.0 { nb[r] / den } else { 0.0 };
                nb[r] = saved + right[r + 1] * tmp;
                saved = left[j - r] * tmp;
            }
            nb[j] = saved;
        }
        (span - p, nb)
    };
    let rows: Vec<(usize, Vec<f64>)> = t.iter().map(|&x| basis(x)).collect();
    // Each pole as fixed + unknowns: the ends on the first and last point, a kept end derivative's neighbour on its
    // line (one length), the others free (three coordinates).
    let mut fixed = vec![DVec3::ZERO; n];
    let mut dirs: Vec<Vec<(usize, DVec3)>> = vec![Vec::new(); n];
    fixed[0] = pts[0];
    fixed[n - 1] = pts[m];
    let mut q = 0;
    for (j, d) in dirs.iter_mut().enumerate().take(n - 1).skip(1) {
        let along = match (j, ends) {
            (1, (Some(d0), _)) => Some((pts[0], d0)),
            (j, (_, Some(d1))) if j == n - 2 => Some((pts[m], -d1)),
            _ => None,
        };
        match along {
            Some((o, v)) => {
                fixed[j] = o;
                d.push((q, v));
                q += 1;
            }
            None => {
                d.extend([(q, DVec3::X), (q + 1, DVec3::Y), (q + 2, DVec3::Z)]);
                q += 3;
            }
        }
    }
    let mut ata = vec![vec![0.0; q]; q];
    let mut atr = vec![0.0; q];
    for ((first, nb), pt) in rows.iter().zip(pts).take(m).skip(1) {
        let mut r = *pt;
        let mut jac: Vec<(usize, DVec3)> = Vec::new();
        for (o, v) in nb.iter().enumerate() {
            r -= fixed[first + o] * *v;
            jac.extend(dirs[first + o].iter().map(|&(l, d)| (l, d * *v)));
        }
        for &(l1, d1) in &jac {
            atr[l1] += d1.dot(r);
            for &(l2, d2) in &jac {
                ata[l1][l2] += d1.dot(d2);
            }
        }
    }
    let z = solve_dense(ata, atr)?;
    let poles: Vec<DVec3> = fixed.iter().zip(&dirs).map(|(f, d)| *f + d.iter().map(|&(l, v)| v * z[l]).sum::<DVec3>()).collect();
    // Each point's distance from the curve (live measures it so: 8 poles within 0.1 mm where the distances at the
    // points' parameters need 11), its foot found from its parameter by Newton's method.
    let at = |x: f64| {
        let (first, nb) = basis(x.clamp(0.0, 1.0));
        nb.iter().enumerate().map(|(o, v)| poles[first + o] * *v).sum::<DVec3>()
    };
    let h = 1e-6;
    let dev = t
        .iter()
        .zip(pts)
        .map(|(&x0, q)| {
            let mut x = x0;
            for _ in 0..6 {
                let (c, c1) = (at(x), (at(x + h) - at(x - h)) / (2.0 * h));
                let c2 = (at(x + h) - 2.0 * c + at(x - h)) / (h * h);
                let den = c1.dot(c1) + (c - *q).dot(c2);
                if den.abs() < 1e-300 {
                    break;
                }
                x = (x - (c - *q).dot(c1) / den).clamp(0.0, 1.0);
            }
            (at(x) - *q).length().min((at(x0) - *q).length())
        })
        .fold(0.0, f64::max);
    let mut knots: Vec<f64> = Vec::new();
    let mut mults: Vec<u32> = Vec::new();
    for x in u {
        match knots.last() {
            Some(&k) if (x - k).abs() < 1e-12 => *mults.last_mut()? += 1,
            _ => {
                knots.push(x);
                mults.push(1);
            }
        }
    }
    Some((k::BSplineCurveData { poles, weights: None, knots, mults, degree: degree as u32, periodic: false }, dev))
}

/// `x` with `a x = b` (Gaussian elimination with partial pivoting); None when `a` is singular.
fn solve_dense(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let n = b.len();
    for c in 0..n {
        let piv = (c..n).max_by(|&x, &y| a[x][c].abs().total_cmp(&a[y][c].abs()))?;
        if a[piv][c].abs() < 1e-14 {
            return None;
        }
        a.swap(c, piv);
        b.swap(c, piv);
        for r in c + 1..n {
            let f = a[r][c] / a[c][c];
            if f == 0.0 {
                continue;
            }
            let pivot = a[c].clone();
            for (x, y) in a[r][c..].iter_mut().zip(&pivot[c..]) {
                *x -= f * y;
            }
            b[r] -= b[c] * f;
        }
    }
    let mut x = vec![0.0; n];
    for c in (0..n).rev() {
        x[c] = (b[c] - a[c].iter().zip(&x).skip(c + 1).map(|(p, q)| p * q).sum::<f64>()) / a[c][c];
    }
    Some(x)
}

/// `@evMaxPathDeviation`: the largest distance between two paths (sampled
/// both ways along their edges): `{ deviation, side1Point, side2Point }`.
fn ev_max_path_deviation(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    const SAMPLES: usize = 64;
    let cx = context_arg(i, &a)?;
    let edges_of = |i: &mut Interp, key: &str| -> R<Vec<k::Shape>> {
        with_ents(i, &cx, &field(&a, key), |_, q, ents| {
            let mut out = Vec::new();
            for e in &ents {
                match e {
                    Ent::Edge(..) => out.extend(q.shape(e)),
                    _ => out.extend(q.shape(e).map(|s| s.edges()).unwrap_or_default()),
                }
            }
            Ok(out)
        })
    };
    let (s1, s2) = (edges_of(i, "side1")?, edges_of(i, "side2")?);
    if s1.is_empty() || s2.is_empty() {
        return Err(raise_error(i, "INVALID_INPUT", None));
    }
    let (c1, c2) = (k::Shape::compound(&s1), k::Shape::compound(&s2));
    let mut best = (0.0f64, DVec3::ZERO, DVec3::ZERO);
    for (from, to, flip) in [(&s1, &c2, false), (&s2, &c1, true)] {
        for e in from.iter() {
            let Ok(info) = e.edge_info() else { continue };
            for j in 0..=SAMPLES {
                let u = info.first_param + (info.last_param - info.first_param) * j as f64 / SAMPLES as f64;
                let Ok(p) = e.point_at(u) else { continue };
                let Ok(d) = k::make_vertex(p).and_then(|v| k::distance(&v, to)) else { continue };
                if d.distance > best.0 {
                    best = if flip { (d.distance, d.point_b, p) } else { (d.distance, p, d.point_b) };
                }
            }
        }
    }
    Ok(Value::map_from([("deviation", length_value(best.0)), ("side1Point", point_value(best.1)), ("side2Point", point_value(best.2))]))
}

/// `@evEdgeCurvatureDerivatives`: d(curvature vector)/ds at each parameter
/// (the third derivative with respect to arc length; 1/m², e.g. 1/R² along
/// a circle), by central differences of the exact unit tangent.
fn ev_edge_curvature_derivatives(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let cx = context_arg(i, &a)?;
    let params: Vec<f64> = field(&a, "parameters").as_array().map(|v| v.iter().filter_map(|x| x.as_number()).collect()).unwrap_or_default();
    let arc = field(&a, "arcLengthParameterization").as_bool().unwrap_or(true);
    let out = on_first(i, &cx, &a, "edge", "NO_TANGENT_LINE", |q, e| {
        let s = q.shape(e)?;
        let info = s.edge_info().ok()?;
        let mut out = Vec::new();
        for t in &params {
            let (.., dk) = curve_frame(&s, edge_param(&s, &info, *t, arc))?;
            // Per square meter (std Bridging curve's G3 adds |c'|^3 k' to a length).
            out.push(meter_power_vector(dk, -2.0));
        }
        Some(out)
    })?;
    Ok(Value::array(out))
}
/// `@evPointsDeviation`: each point's distance to `topologies` (or only
/// the largest): `{ deviation, pointPoint, topologyPoint }` maps.
fn ev_points_deviation(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let cx = context_arg(i, &a)?;
    let points: Vec<DVec3> = field(&a, "points").as_array().map(|v| v.iter().filter_map(vec3_of).collect()).unwrap_or_default();
    let all = field(&a, "allDeviations").as_bool().unwrap_or(false);
    let target = with_ents(i, &cx, &field(&a, "topologies"), |_, q, ents| Ok(ents.iter().filter_map(|e| q.shape(e)).collect::<Vec<_>>()))?;
    if target.is_empty() || points.is_empty() {
        return Err(raise_error(i, "INVALID_INPUT", None));
    }
    let target = k::Shape::compound(&target);
    let mut rows = Vec::new();
    for p in points {
        let Ok(d) = k::make_vertex(p).and_then(|v| k::distance(&v, &target)) else { continue };
        rows.push((d.distance, p, d.point_b));
    }
    if !all
        && let Some(max) = rows.iter().cloned().max_by(|a, b| a.0.total_cmp(&b.0))
    {
        rows = vec![max];
    }
    Ok(Value::array(rows.into_iter().map(|(d, p, t)| Value::map_from([("deviation", length_value(d)), ("pointPoint", point_value(p)), ("topologyPoint", point_value(t))])).collect()))
}

/// `@evMeshPoints`: the distinct vertex positions of the mesh faces and
/// bodies (constrained surface from meshes).
fn ev_mesh_points(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let cx = context_arg(i, &a)?;
    let points = with_ents(i, &cx, &field(&a, "meshes"), |_, q, ents| {
        let mut seen = std::collections::HashSet::new();
        let mut out = Vec::new();
        for e in &ents {
            let Some(s) = q.shape(e) else { continue };
            for v in s.vertices() {
                let Ok(p) = v.vertex_point() else { continue };
                if seen.insert([(p.x * 1e9).round() as i64, (p.y * 1e9).round() as i64, (p.z * 1e9).round() as i64]) {
                    out.push(point_value(p));
                }
            }
        }
        Ok(out)
    })?;
    Ok(Value::array(points))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @approximateSpline's fit: a straight edge sampled at 202 points, to degree 3, is the 4-point cubic of one span
    /// (live's Edit curve, psui's edit-curve-approximate-planarize); a half circle of radius 20 mm within 0.01 mm
    /// takes no more than the 15 control points allowed, every sample within the tolerance.
    #[test]
    fn approximate_spline_takes_the_fewest_control_points() {
        let line: Vec<DVec3> = (0..202).map(|i| DVec3::new(0.005, 0.0, 0.02 * i as f64 / 201.0)).collect();
        let c = fewest_points_fit(&line, 3, 15, 1e-5, (None, None)).expect("a fit");
        assert_eq!((c.poles.len(), c.degree, c.knots.len()), (4, 3, 2), "{c:?}");
        assert!((c.poles[0] - line[0]).length() < 1e-15 && (c.poles[3] - line[201]).length() < 1e-15);
        let arc: Vec<DVec3> = (0..201).map(|i| {
            let a = std::f64::consts::PI * i as f64 / 200.0;
            DVec3::new(0.02 * a.cos(), 0.02 * a.sin(), 0.0)
        }).collect();
        let c = fewest_points_fit(&arc, 3, 15, 1e-5, (None, None)).expect("a fit");
        assert!(c.poles.len() <= 15, "{}", c.poles.len());
        let (fit, dev) = least_squares_bspline(&arc, 3, c.poles.len(), (None, None)).unwrap();
        assert!(dev <= 1e-5 && fit == c, "{dev}");
    }

    /// Live ec67-approx-keep (qa EDIT-CURVE-APPROXIMATE): kept start and end derivatives still fit within the maximum
    /// control points (6, not an interpolation through all 200 samples: 202), the end poles' neighbours on the tangents.
    #[test]
    fn approximate_spline_keeps_end_tangents_within_the_maximum() {
        let arc: Vec<DVec3> = (0..200).map(|i| {
            let a = std::f64::consts::PI * i as f64 / 199.0;
            DVec3::new(0.02 * a.cos(), 0.02 * a.sin(), 0.0)
        }).collect();
        let c = fewest_points_fit(&arc, 3, 6, 1e-9, (Some(DVec3::Y), Some(-DVec3::Y))).expect("a fit");
        let (p, n) = (&c.poles, c.poles.len());
        let start = (p[1] - p[0]).normalize();
        let end = (p[n - 1] - p[n - 2]).normalize();
        assert!(n == 6 && start.distance(DVec3::Y) < 1e-12 && end.distance(-DVec3::Y) < 1e-12, "{n} {start} {end}");
        let (_, dev) = least_squares_bspline(&arc, 3, 6, (Some(DVec3::Y), Some(-DVec3::Y))).unwrap();
        assert!(dev < 2e-4, "{dev}");
    }

    /// Live core approx-knots-1210 (Fit spline, approximate, degree 3, of 200 samples along a 20 mm line, a tangent
    /// R10 quarter arc and a 20 mm line): within 0.01 mm the 15 control points allowed, within 0.1 mm 8, their knots
    /// live's within 0.02 mm (equal steps on the lines, 2.148 times as many on the arc); the lone arc 5, one knot at 0.5.
    #[test]
    fn approximate_spline_knots_crowd_onto_curves_as_live() {
        let quarter = std::f64::consts::FRAC_PI_2;
        let length = 0.04 + 0.01 * quarter;
        let along = |s: f64| match s {
            s if s <= 0.02 => DVec3::new(s, 0.0, 0.0),
            s if s <= 0.02 + 0.01 * quarter => {
                let a = (s - 0.02) / 0.01;
                DVec3::new(0.02 + 0.01 * a.sin(), 0.01 - 0.01 * a.cos(), 0.0)
            }
            s => DVec3::new(0.03, 0.01 + s - 0.02 - 0.01 * quarter, 0.0),
        };
        let chain: Vec<DVec3> = (0..200).map(|i| along(length * i as f64 / 199.0)).collect();
        let lone: Vec<DVec3> = (0..200).map(|i| along(0.02 + 0.01 * quarter * i as f64 / 199.0)).collect();
        let live: [(&[DVec3], f64, usize, &[f64]); 3] = [
            (&chain, 1e-5, 15, &[0.110306, 0.220612, 0.330918, 0.397267, 0.448604, 0.5, 0.551396, 0.602733, 0.669082, 0.779388, 0.889694]),
            (&chain, 1e-4, 8, &[0.264734, 0.438334, 0.561666, 0.735266]),
            (&lone, 1e-5, 5, &[0.5]),
        ];
        for (pts, tol, poles, knots) in live {
            let c = fewest_points_fit(pts, 3, 15, tol, (None, None)).expect("a fit");
            assert_eq!(c.poles.len(), poles, "tol {tol}");
            let inner = &c.knots[1..c.knots.len() - 1];
            let scale = if poles == 5 { 0.01 * quarter } else { length };
            let off = inner.iter().zip(knots).map(|(a, b)| (a - b).abs() * scale).fold(0.0, f64::max);
            assert!(inner.len() == knots.len() && off < 2e-5, "tol {tol}: {inner:?}, {off} m off");
        }
    }

    /// faces_cross gives up by work, not time: two faces meeting along a line inside both cross, and with too little
    /// work for their section they still count as crossing; the same with every core busy (the CPU's speed decided
    /// it before, core's DRAFT-NONDETERMINISTIC). Two faces meeting only at a boundary don't, unless the work runs out.
    #[test]
    fn faces_cross_gives_up_by_work_alike_at_any_load() {
        let plane = |o: DVec3, n: DVec3, x: DVec3| k::Plane::new(o, n, x);
        let square = |p: k::Plane| k::make_plane_face(&p, -5.0, 5.0, -5.0, 5.0).unwrap();
        // Two squares crossing through each other's middles, and two meeting along an edge (an L).
        let a = square(plane(DVec3::ZERO, DVec3::Z, DVec3::X));
        let crossing = square(plane(DVec3::ZERO, DVec3::Y, DVec3::X));
        let abutting = square(plane(DVec3::new(0.0, 5.0, 5.0), DVec3::Y, DVec3::X));
        let answers = || [(faces_cross(&a, &crossing, false), faces_cross(&a, &abutting, false)), (faces_cross_within(&a, &crossing, false, 1), faces_cross_within(&a, &abutting, false, 1))];
        let quiet = answers();
        assert_eq!(quiet, [(true, false), (true, true)]);
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let spinners: Vec<_> = (0..std::thread::available_parallelism().map_or(4, |n| n.get()))
            .map(|_| {
                let stop = stop.clone();
                std::thread::spawn(move || {
                    let mut x = 0u64;
                    while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                        x = std::hint::black_box(x.wrapping_mul(6364136223846793005).wrapping_add(1));
                    }
                })
            })
            .collect();
        let busy = answers();
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
        spinners.into_iter().for_each(|t| t.join().unwrap());
        assert_eq!(busy, quiet);
    }

    #[test]
    fn crossing_read_from_the_common_as_sections_find_it() {
        let cube = k::make_box_corners(DVec3::ZERO, DVec3::splat(2.0)).unwrap();
        // A bar poking out of the cube's x = 2 side, and one touching that side from outside.
        let poking = k::make_box_corners(DVec3::new(1.0, 0.5, 0.5), DVec3::new(3.0, 1.5, 1.5)).unwrap();
        let touching = k::make_box_corners(DVec3::new(2.0, 0.5, 0.5), DVec3::new(3.0, 1.5, 1.5)).unwrap();
        let face = |s: &k::Shape, n: DVec3, at: f64| s.faces().into_iter().find(|f| f.face_plane().ok().flatten().is_some_and(|p| p.normal.normalize().abs() == n && (p.origin.dot(n) - at).abs() < 1e-9)).unwrap();
        for (bar, pairs) in [(&poking, [((DVec3::X, 2.0), (DVec3::Y, 0.5)), ((DVec3::X, 0.0), (DVec3::Y, 0.5)), ((DVec3::X, 2.0), (DVec3::X, 3.0))]), (&touching, [((DVec3::X, 2.0), (DVec3::Y, 0.5)), ((DVec3::X, 2.0), (DVec3::Z, 1.5)), ((DVec3::Z, 2.0), (DVec3::Y, 0.5))])] {
            let common = common_of(&cube, bar);
            for ((tn, ta), (gn, ga)) in pairs {
                let (t, g) = (face(&cube, tn, ta), face(bar, gn, ga));
                let fast = crossing_in_common(common.as_ref().as_ref().unwrap(), &cube, bar, &t, &g);
                assert_eq!(fast, Some(faces_cross(&t, &g, true)), "{tn} {ta} x {gn} {ga}");
            }
        }
        // The poking bar's y = 0.5 side crosses the cube's x = 2 side.
        let t = face(&cube, DVec3::X, 2.0);
        assert_eq!(crossing_in_common(common_of(&cube, &poking).as_ref().as_ref().unwrap(), &cube, &poking, &t, &face(&poking, DVec3::Y, 0.5)), Some(true));
    }
}
