//! Measurement and mass properties for selections (Onshape's measure tool
//! and mass properties panel).

use super::context::Context;
use crate::reference::Reference;
use glam::DVec3;
use noshape_kernel as k;
use noshape_kernel::{Shape, ShapeType};

#[derive(Clone, Debug, PartialEq)]
pub enum Measurement {
    Length(f64),
    Area(f64),
    Radius(f64),
    Diameter(f64),
    /// Minimum distance with the closest points.
    Distance { distance: f64, a: DVec3, b: DVec3, dx: f64, dy: f64, dz: f64 },
    Angle(f64),
    /// A percentage (Curvature deviation).
    Percent(f64),
    Point(DVec3),
    Volume(f64),
}

#[derive(Clone, Debug, PartialEq)]
pub struct MassProperties {
    pub volume: f64,
    pub surface_area: f64,
    /// kg/m^3 if a density is known.
    pub density: Option<f64>,
    pub mass: Option<f64>,
    pub center_of_mass: DVec3,
    /// Principal moments (per unit density if no density).
    pub inertia: glam::DMat3,
}

/// Resolve one reference to kernel shapes (sub-shapes or whole bodies).
/// The bodies holding an entity: its parts, a composite part (which holds its members' shapes too) only when no part
/// does (live rc56-cp-open-select: a face of an open composite's member measures once, 1200 mm²).
fn owners(ctx: &Context, has: impl Fn(&super::context::Body) -> bool) -> Vec<&super::context::Body> {
    let parts: Vec<&super::context::Body> = ctx.bodies.iter().map(|b| &**b).filter(|b| b.composite.is_none() && has(b)).collect();
    if !parts.is_empty() {
        return parts;
    }
    ctx.bodies.iter().map(|b| &**b).filter(|b| has(b)).collect()
}

pub fn resolve_shapes(ctx: &Context, r: &Reference) -> Vec<Shape> {
    let mut out = Vec::new();
    match r {
        Reference::Face(n) => {
            for b in owners(ctx, |b| !b.find_faces(n).is_empty()) {
                for i in b.find_faces(n) {
                    if let Ok(s) = b.shape.sub_shape(ShapeType::Face, i) {
                        out.push(s);
                    }
                }
            }
        }
        Reference::Edge(n) => {
            for b in owners(ctx, |b| !b.find_edges(n).is_empty()) {
                for i in b.find_edges(n) {
                    if let Ok(s) = b.shape.sub_shape(ShapeType::Edge, i) {
                        out.push(s);
                    }
                }
            }
        }
        Reference::Vertex(n) => {
            for b in owners(ctx, |b| !b.find_vertices(n).is_empty()) {
                for i in b.find_vertices(n) {
                    if let Ok(s) = b.shape.sub_shape(ShapeType::Vertex, i) {
                        out.push(s);
                    }
                }
            }
        }
        // A mesh node: a vertex where it is (measure, Use).
        Reference::MeshPoint { body, at } => {
            let want = glam::DVec3::new(at[0] as f64, at[1] as f64, at[2] as f64) * 1e-9;
            if let Some(b) = ctx.bodies.iter().find(|b| &b.id == body)
                && let Some(p) = super::eval::mesh_nodes(&b.shape).into_iter().min_by(|p, q| p.distance_squared(want).total_cmp(&q.distance_squared(want)))
                && let Ok(v) = noshape_kernel::make_vertex(p)
            {
                out.push(v);
            }
        }
        Reference::Body(id) => {
            if let Some(b) = ctx.body(id) {
                // A curve of one edge (its Parts list row) measures as that edge
                // (CURVE-ROW-NO-HIGHLIGHT: "Length", as the curve picked in the graphics).
                let edges = if b.kind == crate::display::BodyKind::Wire { b.shape.edges() } else { Vec::new() };
                if edges.len() == 1 {
                    out.extend(edges);
                } else {
                    out.push(b.shape.clone());
                }
            }
        }
        Reference::Origin => out.push(k::make_vertex(DVec3::ZERO).ok().into_iter().next().unwrap_or_else(Shape::null)),
        // Default planes and plane features measure as their (unbounded)
        // plane: a large planar face (qa5 AN1: vertex / edge + Top plane).
        Reference::Plane(d) => {
            let f = match d {
                crate::reference::DatumPlane::Top => crate::display::PlaneFrame::TOP,
                crate::reference::DatumPlane::Front => crate::display::PlaneFrame::FRONT,
                crate::reference::DatumPlane::Right => crate::display::PlaneFrame::RIGHT,
            };
            out.extend(plane_face(&f));
        }
        Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. } => {
            if let Some(p) = ctx.planes.iter().find(|p| &p.reference == r) {
                out.extend(plane_face(&p.frame));
            }
        }
        Reference::SketchEntity { sketch, entity } => {
            if let Some(s) = ctx.sketch_holding(*sketch, *entity) {
                let id = noshape_sketch::EntityId(*entity);
                if let Some(p) = s.sketch.point(id) {
                    if let Ok(v) = k::make_vertex(s.frame.to_world(p)) {
                        out.push(v);
                    }
                } else if let Some(c) = s.sketch.curve(id)
                    && let Some(seg) = super::features::helpers_a::curve_segment(&c)
                    && let Ok(e) = k::make_edge_2d(&super::eval::kernel_plane(&s.frame), &seg)
                {
                    out.push(e);
                }
            }
        }
        // A sketch region measures as its face (live extrude-up-to-next-ok s1: "Area").
        Reference::SketchRegion { sketch, key } => {
            if let Some(s) = ctx.sketch(*sketch)
                && let Some(id) = super::eval::decode_region_key(key)
                && let Some(region) = noshape_sketch::regions::find_region_in(&s.regions, &id).or_else(|| s.split.iter().find(|r| r.id == id).cloned())
                && let Ok(p) = super::eval::region_profile(s, &region, crate::reference::Source::Region { sketch: *sketch, key: key.clone() })
            {
                out.push(p.shape);
            }
        }
        // Edge midpoints (Onshape lets you pick them to measure from).
        Reference::Implicit { on, inference: crate::reference::Inference::Midpoint } => {
            for e in resolve_shapes(ctx, on) {
                if let Ok(info) = e.edge_info()
                    && let Ok(p) = e.point_at((info.first_param + info.last_param) * 0.5)
                    && let Ok(v) = k::make_vertex(p)
                {
                    out.push(v);
                }
            }
        }
        // A mate connector measures as its origin (live measure-matrix mate-connector#2: with a sketch point, "Min dist").
        _ => {
            if let Some(c) = ctx.connectors.iter().find(|c| &c.reference == r)
                && let Ok(v) = k::make_vertex(c.origin)
            {
                out.push(v);
            }
        }
    }
    out.retain(|s| !s.is_null());
    out
}

/// A plane as a face for measuring: 2 km square, centred on its origin.
fn plane_face(f: &crate::display::PlaneFrame) -> Option<Shape> {
    k::make_plane_face(&super::eval::kernel_plane(f), -1e3, 1e3, -1e3, 1e3).ok()
}

/// Measurements for a selection (single entity properties, or pairwise
/// distance/angle for two entities).
/// The Origin selected in the Part Studio is its feature: it measures nothing, alone or with others (live
/// measure-matrix origin#0-12: Origin + a vertex reads the vertex's Point).
pub fn measure(ctx: &Context, refs: &[Reference]) -> Vec<(String, Measurement)> {
    // Among three or more picks it counts as one (Origin + two vertices: nothing, vertex#25).
    let kept: Vec<Reference> = refs.iter().filter(|r| refs.len() > 2 || **r != Reference::Origin).cloned().collect();
    if kept.is_empty() {
        return Vec::new();
    }
    measure_with(ctx, &[], &kept)
}

/// An open sketch's picks (`sketch`, as shapes) measured with the model picks `refs` (live esc-sketch-click-empty s22:
/// a sketch line and the Front plane read "Parallel dist").
pub fn measure_with(ctx: &Context, sketch: &[Shape], refs: &[Reference]) -> Vec<(String, Measurement)> {
    measure_picks(ctx, sketch, refs, false)
}

/// [`measure_with`] in pick order: `refs_first` when a model pick came before the sketch's own (live measure-matrix
/// s-region#4: the distances' axis rows run from the first pick).
pub fn measure_picks(ctx: &Context, sketch: &[Shape], refs: &[Reference], refs_first: bool) -> Vec<(String, Measurement)> {
    // A mate connector measures from the other pick to it (live measure-matrix mate-connector#3, sphere#6: the
    // distances' axis rows run toward the connector); so does an implicit one, an edge's point (live msp372-order-swap
    // s7 and s12: from the vertex to the "Edge point" in either pick order).
    let connector = |r: &Reference| matches!(r, Reference::Implicit { .. }) || ctx.connectors.iter().any(|c| &c.reference == r);
    let mut ordered = refs.to_vec();
    ordered.sort_by_key(connector);
    let refs = ordered.as_slice();
    let ref_shapes: Vec<Vec<Shape>> = refs.iter().map(|r| resolve_shapes(ctx, r)).collect();
    // Mate connectors stay last after the sketch's picks too (live s-arc#21: a connector, then an arc).
    let lead = if refs_first { refs.iter().filter(|r| !connector(r)).count() } else { 0 };
    let shapes: Vec<Vec<Shape>> = ref_shapes[..lead].iter().cloned().chain(sketch.iter().map(|s| vec![s.clone()])).chain(ref_shapes[lead..].iter().cloned()).collect();
    let rows = measure_shapes(&shapes);
    let is_plane = |r: &Reference| matches!(r, Reference::Plane(_) | Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. });
    if !refs.iter().any(is_plane) {
        return rows;
    }
    // Live (behaviours "ui (10-23 a)"): a default plane is unbounded. It
    // never contributes an Area, Max dist, Length or Position: alone it has
    // no measurements, two crossing planes give only their angle, and the
    // Area / Length of a pair are the other entity's own.
    if shapes.len() == 1 {
        return Vec::new();
    }
    let own: Vec<&Shape> = sketch.iter().chain(refs.iter().zip(&ref_shapes).filter(|(r, _)| !is_plane(r)).flat_map(|(_, s)| s.iter())).collect();
    let faces: Vec<&&Shape> = own.iter().filter(|s| s.shape_type() == ShapeType::Face).collect();
    let edges: Vec<&&Shape> = own.iter().filter(|s| s.shape_type() == ShapeType::Edge).collect();
    let area: f64 = faces.iter().filter_map(|s| s.area().ok()).sum();
    let length: f64 = edges.iter().filter_map(|s| curve_length(s)).sum();
    let only_planes = sketch.is_empty() && refs.iter().all(is_plane);
    let crossing_planes = only_planes && !rows.iter().any(|(l, _)| l == "Parallel dist");
    rows.into_iter()
        .filter_map(|(l, m)| match l.as_str() {
            "Max dist" | "Position" | "Center position" => None,
            "Area" => (!faces.is_empty()).then_some((l, Measurement::Area(area))),
            "Length" => (!edges.is_empty()).then_some((l, Measurement::Length(length))),
            "Min dist" if crossing_planes => None,
            // Two parallel planes read their distance as Max dist (live measure-matrix top#2, offset-plane#12).
            "Min dist" if only_planes => Some(("Max dist".to_string(), m)),
            _ => Some((l, m)),
        })
        .collect()
}

/// The Measure panel's type a row belongs to (bundle: each type and the rows it keeps; the other distances only
/// show with Show all).
pub fn row_type(label: &str) -> Option<&'static str> {
    Some(match label {
        "Point" => "Position",
        "Center" => "Center position",
        "Min dist" => "Min distance",
        "Max dist" => "Max distance",
        "Length" => "Length",
        "Diameter" => "Diameter",
        "Radius" => "Radius",
        "Angle" | "Perp planes angle" | "Perp lines angle" | "Perp axes angle" | "Perp line and plane angle" => "Angle",
        "Face tangent angle" => "Face tangent angle",
        "Curvature deviation" => "Curvature deviation",
        "Area" => "Surface area",
        _ => return None,
    })
}

/// The geometry a pair measurement looks at.
#[derive(Clone, Copy)]
enum Geo {
    Plane { origin: DVec3, normal: DVec3 },
    /// A cylinder's axis.
    Axis { origin: DVec3, dir: DVec3 },
    Line { origin: DVec3, dir: DVec3 },
    /// A circle's or sphere's center.
    Center(DVec3),
    Other,
}

/// Where the line through `o` along `d` meets the plane through `q` with normal `n`.
fn meeting_point(o: DVec3, d: DVec3, q: DVec3, n: DVec3) -> DVec3 {
    let den = d.dot(n);
    if den.abs() < 1e-12 { o } else { o + d * ((q - o).dot(n) / den) }
}

/// The angle between the directions from a point of the line through `p` along `u` toward the middles of `a` and
/// `b` (a face's area centroid, an edge's midpoint), each taken square to that line; None when a middle lies on it.
fn toward_middles(a: &Shape, b: &Shape, p: DVec3, u: DVec3) -> Option<f64> {
    let middle = |s: &Shape| match s.shape_type() {
        ShapeType::Face => s.centroid().ok(),
        ShapeType::Edge => s.edge_info().ok().map(|i| (i.start + i.end) * 0.5),
        _ => None,
    };
    let square = |m: DVec3| {
        let v = m - p;
        let w = v - u * v.dot(u);
        (w.length() > 1e-9).then_some(w)
    };
    let (wa, wb) = (square(middle(a)?)?, square(middle(b)?)?);
    Some(wa.angle_between(wb))
}

fn geo(s: &Shape) -> Geo {
    match s.shape_type() {
        ShapeType::Face => match s.face_surface() {
            Ok(k::Surface::Plane(p)) => Geo::Plane { origin: p.origin, normal: p.normal.normalize() },
            Ok(k::Surface::Cylinder { origin, axis, .. }) | Ok(k::Surface::Cone { origin, axis, .. }) => Geo::Axis { origin, dir: axis.normalize() },
            Ok(k::Surface::Torus { center, axis, .. }) => Geo::Axis { origin: center, dir: axis.normalize() },
            Ok(k::Surface::Sphere { center, .. }) => Geo::Center(center),
            _ => Geo::Other,
        },
        ShapeType::Edge => match s.edge_curve() {
            Ok(k::Curve::Line { origin, direction }) => Geo::Line { origin, dir: direction.normalize() },
            Ok(k::Curve::Circle { center, .. }) => Geo::Center(center),
            _ => Geo::Other,
        },
        _ => Geo::Other,
    }
}

/// A circular edge's axis.
fn circle_axis(s: &Shape) -> Option<DVec3> {
    match s.edge_curve() {
        Ok(k::Curve::Circle { axis, .. }) if s.shape_type() == ShapeType::Edge => Some(axis.normalize()),
        _ => None,
    }
}

fn parallel(a: DVec3, b: DVec3) -> bool {
    a.cross(b).length() < 1e-9
}

/// A distance row with its signed components (second minus first).
fn dist_row(label: &str, a: DVec3, b: DVec3) -> (String, Measurement) {
    let v = b - a;
    (label.into(), Measurement::Distance { distance: v.length(), a, b, dx: v.x, dy: v.y, dz: v.z })
}

/// The minimum distance between two shapes, as a row.
fn min_row(a: &Shape, b: &Shape) -> Option<(String, Measurement)> {
    let d = k::part_distance(a, b).ok()?;
    let (p, q) = refine_min(a, b, d.point_a, d.point_b);
    Some(dist_row("Min dist", p, q))
}

/// OCCT's minimum between two circles in parallel planes stops short of it (live measure-matrix s-arc#10: X 9.234 for
/// live's 9.211, on the centres' line): alternate nearest points until they settle, kept only where the distance
/// shrinks (a tie keeps OCCT's pair).
fn refine_min(a: &Shape, b: &Shape, p: DVec3, q: DVec3) -> (DVec3, DVec3) {
    let nearest = |s: &Shape, x: DVec3| k::make_vertex(x).ok().and_then(|v| k::part_distance(&v, s).ok()).map(|d| d.point_b);
    let (mut p2, mut q2) = (p, q);
    for _ in 0..50 {
        let Some(q3) = nearest(b, p2) else { break };
        let Some(p3) = nearest(a, q3) else { break };
        let moved = p3.distance(p2) + q3.distance(q2);
        (p2, q2) = (p3, q3);
        if moved <= 1e-13 {
            break;
        }
    }
    if p2.distance(q2) < p.distance(q) - 1e-10 { (p2, q2) } else { (p, q) }
}

/// An edge's length.
fn curve_length(s: &Shape) -> Option<f64> {
    s.length().ok()
}

/// `edge` lies in `face`: points along it (at most 9) all on the face.
fn lies_in(edge: &Shape, face: &Shape) -> bool {
    let pts = sample_points(std::slice::from_ref(edge));
    let step = pts.len().div_ceil(9).max(1);
    !pts.is_empty()
        && pts.iter().step_by(step).all(|p| k::make_vertex(*p).ok().and_then(|v| k::part_distance(&v, face).ok()).is_some_and(|d| d.distance < 1e-6))
}

/// The maximum distance between two shapes (over points sampled on both),
/// as a row.
fn max_row(a: &Shape, b: &Shape) -> Option<(String, Measurement)> {
    // Of equal pairs, the one whose (dz, dy, dx) is least (live measure-matrix s-line#1, cylinder#17); between two
    // faces, run from the larger face to the smaller, the least dz, the greatest dy, the least dx (live msp372-type-swap,
    // msp372-reclick-drop, msa436-face-face-facing, msa436-cyl-cyl).
    let faces = a.shape_type() == ShapeType::Face && b.shape_type() == ShapeType::Face;
    let s = if faces && a.area().unwrap_or(0.0) < b.area().unwrap_or(0.0) { -1.0 } else { 1.0 };
    let least = [true, !faces, true];
    let lower = |u: DVec3, v: DVec3| {
        [(u.z, v.z, least[0]), (u.y, v.y, least[1]), (u.x, v.x, least[2])].into_iter().find(|(p, q, _)| (p - q).abs() > 1e-9).is_some_and(|(p, q, l)| (s * p < s * q) == l)
    };
    let better = |d: f64, p: DVec3, q: DVec3, b: &(f64, DVec3, DVec3)| d > b.0 + 1e-9 || (d > b.0 - 1e-9 && lower(q - p, b.2 - b.1));
    let (pa, pb) = (sample_points(std::slice::from_ref(a)), sample_points(std::slice::from_ref(b)));
    // The farthest pair of each sampled point of `b`; the best few far apart within 1 % are refined, as the best
    // sampled pair can climb to a lower peak (live measure-matrix ellipse#2: 332.307 at the block's other corner).
    let mut pairs: Vec<(f64, DVec3, DVec3)> = pb
        .iter()
        .filter_map(|q| pa.iter().fold(None, |best: Option<(f64, DVec3, DVec3)>, p| match best {
            Some(b) if !better(q.distance(*p), *p, *q, &b) => Some(b),
            _ => Some((q.distance(*p), *p, *q)),
        }))
        .collect();
    pairs.sort_by(|x, y| y.0.total_cmp(&x.0));
    let mut starts: Vec<(f64, DVec3, DVec3)> = Vec::new();
    let top = pairs.first().map_or(0.0, |p| p.0);
    for c in pairs {
        if starts.len() == 4 || c.0 < top * 0.99 {
            break;
        }
        if starts.iter().all(|s| s.1.distance(c.1) + s.2.distance(c.2) > 1e-3 * c.0) {
            starts.push(c);
        }
    }
    let mut best: Option<(f64, DVec3, DVec3)> = None;
    for (_, p, q) in starts {
        let (p, q) = refine_max(std::slice::from_ref(a), std::slice::from_ref(b), p, q);
        if best.as_ref().is_none_or(|b| better(p.distance(q), p, q, b)) {
            best = Some((p.distance(q), p, q));
        }
    }
    best.map(|(_, p, q)| dist_row("Max dist", p, q))
}

/// The farthest pair of two shapes from the farthest sampled pair `(p, q)` (vertices, mesh nodes), on the exact
/// geometry: each end in turn moves to the point of its own shapes, near where it is, farthest from the other end,
/// until neither moves (MEASURE-MAX-DIST: two tubes' mesh nodes read 94.850 where the rims are 94.868 apart; live
/// measures the exact geometry).
fn refine_max(a: &[Shape], b: &[Shape], mut p: DVec3, mut q: DVec3) -> (DVec3, DVec3) {
    for _ in 0..12 {
        let q2 = farthest_near(b, q, p);
        let p2 = farthest_near(a, p, q2);
        let moved = p2.distance(p) + q2.distance(q);
        (p, q) = (p2, q2);
        if moved <= 1e-12 * (1.0 + p.distance(q)) {
            break;
        }
    }
    (p, q)
}

/// The point of `shapes` locally farthest from `from`, starting at `at` (a point on them): over the faces and edges
/// through `at`, a pattern search in the face's (u, v) (kept on the bounded face) or the edge's parameter.
fn farthest_near(shapes: &[Shape], at: DVec3, from: DVec3) -> DVec3 {
    let tol = 1e-6 * (1.0 + at.distance(from));
    let (mut best, mut best_d) = (at, at.distance(from));
    let mut face = (at, best_d);
    for s in shapes {
        for f in s.faces() {
            let Ok(pr) = f.project_point(at) else { continue };
            let Ok([u0, u1, v0, v1]) = f.uv_bounds() else { continue };
            if pr.distance > tol || !(u1 > u0 && v1 > v0) {
                continue;
            }
            // Kept on the face within 1 nm: at `tol` a disc's Max dist against its rim read 16.001 for live's 16.000.
            let on_face = |x: DVec3| f.project_point(x).is_ok_and(|r| r.distance <= 1e-9);
            // A full turn (a cylinder's, a torus's) wraps across its seam rather than stopping there (live cone#2).
            let turn = |lo: f64, hi: f64| move |x: f64| if (hi - lo - std::f64::consts::TAU).abs() < 1e-9 { lo + (x - lo).rem_euclid(hi - lo) } else { x.clamp(lo, hi) };
            let (wu, wv) = (turn(u0, u1), turn(v0, v1));
            let (mut u, mut v) = (pr.u, pr.v);
            let mut d = pr.point.distance(from);
            let (mut su, mut sv) = ((u1 - u0) * 0.05, (v1 - v0) * 0.05);
            while su > (u1 - u0) * 1e-13 || sv > (v1 - v0) * 1e-13 {
                let step = [(su, 0.0), (-su, 0.0), (0.0, sv), (0.0, -sv)].into_iter().find_map(|(du, dv)| {
                    let (nu, nv) = (wu(u + du), wv(v + dv));
                    let x = f.point_at_uv(nu, nv).ok()?;
                    (x.distance(from) > d && on_face(x)).then_some((nu, nv, x.distance(from)))
                });
                match step {
                    Some((nu, nv, nd)) => (u, v, d) = (nu, nv, nd),
                    None => (su, sv) = (su * 0.5, sv * 0.5),
                }
            }
            let Ok(x) = f.point_at_uv(u, v) else { continue };
            if matches!(f.face_surface(), Ok(k::Surface::Plane(_))) {
                if d > face.1 {
                    face = (x, d);
                }
            } else if d > best_d {
                (best, best_d) = (x, d);
            }
        }
        for e in s.edges() {
            let Ok(info) = e.edge_info() else { continue };
            let (t0, t1) = (info.first_param, info.last_param);
            if info.degenerated || t1.partial_cmp(&t0) != Some(std::cmp::Ordering::Greater) {
                continue;
            }
            let at_t = |t: f64| e.point_at(t).ok();
            // A closed edge (an ellipse, a circle) wraps across its seam (live measure-matrix ellipse#2).
            let wrap = |t: f64| if info.closed { t0 + (t - t0).rem_euclid(t1 - t0) } else { t.clamp(t0, t1) };
            // Where `at` is on the edge: the nearest of 64 samples, then refined.
            let n = 64;
            let Some((mut t, mut near)) = (0..=n).filter_map(|i| {
                let t = t0 + (t1 - t0) * i as f64 / n as f64;
                Some((t, at_t(t)?.distance(at)))
            }).min_by(|x, y| x.1.total_cmp(&y.1)) else { continue };
            let mut st = (t1 - t0) / n as f64;
            while st > (t1 - t0) * 1e-13 {
                match [st, -st].into_iter().find_map(|dt| {
                    let nt = wrap(t + dt);
                    let dd = at_t(nt)?.distance(at);
                    (dd < near).then_some((nt, dd))
                }) {
                    Some((nt, dd)) => (t, near) = (nt, dd),
                    None => st *= 0.5,
                }
            }
            if near > tol {
                continue;
            }
            let mut d = at_t(t).map_or(0.0, |x| x.distance(from));
            let mut st = (t1 - t0) * 0.05;
            while st > (t1 - t0) * 1e-13 {
                match [st, -st].into_iter().find_map(|dt| {
                    let nt = wrap(t + dt);
                    let nd = at_t(nt)?.distance(from);
                    (nd > d).then_some((nt, nd))
                }) {
                    Some((nt, nd)) => (t, d) = (nt, nd),
                    None => st *= 0.5,
                }
            }
            if d > best_d
                && let Some(x) = at_t(t)
            {
                (best, best_d) = (x, d);
            }
        }
    }
    // OCCT keeps a point within its 1e-7 m tolerance outside a planar face's boundary on the face: there the face's
    // search gains that much and stalls off the boundary's farthest point, which its edge finds exactly (live
    // measure-matrix circle#21: 13.022 for our 13.029). (A curved face's search stays in its (u, v) box.)
    if face.1 > best_d + 2e-7 { face.0 } else { best }
}

/// A circular edge's size: a full circle its Diameter, an arc short of one its Radius (live measure-matrix arc#0).
fn round_row(radius: f64, length: f64) -> (String, Measurement) {
    if length > std::f64::consts::TAU * radius * (1.0 - 1e-9) {
        ("Diameter".into(), Measurement::Diameter(radius * 2.0))
    } else {
        ("Radius".into(), Measurement::Radius(radius))
    }
}

fn is_right_angle(t: f64) -> bool {
    (t - std::f64::consts::FRAC_PI_2).abs() < 1e-9
}

/// Rows that join the first one on the status-bar line in a circular
/// context (bundle `isDistanceQuickMeasureInCircularContextType`).
const LINE_DISTANCES: [&str; 6] = ["Min dist", "Max dist", "Center dist", "Parallel axes dist", "Perp axes dist", "Center axes dist"];

/// Two shapes this near touch: a sketch's joined ends meet to its solver's tolerance, not exactly.
const TOUCHING: f64 = 5e-7;

/// Rows that make a circular context (bundle `isDistanceMeasureInCircularContextType`).
const CIRCULAR: [&str; 4] = ["Center dist", "Center axes dist", "Parallel axes dist", "Perp axes dist"];

/// The status-bar quick readout of `rows` measured on `count` entities
/// (bundle `getPrimaryMeasurements`): the first row that isn't secondary
/// (the Area / Length totals of a multi-selection are), then, when a
/// cylinder / circle is measured, the following distance rows on the same
/// line (live: "Parallel axes dist: 30.000 mm  Min dist: 22.000 mm  Max
/// dist: 42.942 mm"). Three or more entities show nothing (live: three
/// edges; "With three entities the measure readout disappears"; a box of 18
/// faces and edges).
pub fn quick_line(rows: &[(String, Measurement)], count: usize) -> Vec<(String, Measurement)> {
    if count > 2 {
        return Vec::new();
    }
    let secondary = |l: &str| count > 1 && (l == "Area" || l == "Length");
    let Some(first) = rows.iter().position(|(l, _)| !secondary(l)) else { return Vec::new() };
    let mut out = vec![rows[first].clone()];
    // (A plane across a cylinder reads "Perp axes angle: 90.000 deg" alone: its rows have no axis distance.)
    if rows.iter().any(|(l, _)| CIRCULAR.contains(&l.as_str())) {
        out.extend(rows[first + 1..].iter().filter(|(l, _)| LINE_DISTANCES.contains(&l.as_str())).cloned());
    }
    out
}

/// Measurements of resolved shapes, one list per selected entity, in the
/// order of Onshape's Measure panel (live psb 10-20 m,
/// dom/measure-readouts-final.txt); [`quick_line`] picks the status-bar
/// readout from them. Pairs use the first shape of each entity; three or
/// more entities give only the "Area" / "Length" totals.
pub fn measure_shapes(shapes: &[Vec<Shape>]) -> Vec<(String, Measurement)> {
    let mut out: Vec<(String, Measurement)> = Vec::new();
    let flat: Vec<&Shape> = shapes.iter().flatten().collect();
    // Single entity. An edge in pieces (one shown edge OCCT split for a seam: their reference is one): one edge, its
    // length theirs together.
    if shapes.len() == 1 && shapes[0].len() > 1 && shapes[0].iter().all(|s| s.shape_type() == ShapeType::Edge) {
        let total: f64 = shapes[0].iter().filter_map(curve_length).sum();
        if let Ok(k::Curve::Circle { center, radius, .. }) = shapes[0][0].edge_curve() {
            out.push(round_row(radius, total));
            out.push(("Center".into(), Measurement::Point(center)));
        }
        out.push(("Length".into(), Measurement::Length(total)));
        return out;
    }
    // A face in pieces (one shown face OCCT split at its surface's seam: a helical strip round a cylinder): one face,
    // its area theirs together; a cylinder's a part of one, by its radius.
    if shapes.len() == 1 && shapes[0].len() > 1 && shapes[0].iter().all(|s| s.shape_type() == ShapeType::Face) {
        if let Ok(k::Surface::Cylinder { radius, .. } | k::Surface::Sphere { radius, .. }) = shapes[0][0].face_surface() {
            out.push(("Radius".into(), Measurement::Radius(radius)));
        }
        out.push(("Area".into(), Measurement::Area(shapes[0].iter().filter_map(|s| s.area().ok()).sum())));
        return out;
    }
    if shapes.len() == 1 {
        for s in &shapes[0] {
            match s.shape_type() {
                ShapeType::Edge => match s.edge_curve() {
                    // Live: Diameter | Center | Length; an arc short of a full circle its Radius (measure-matrix arc#0).
                    Ok(k::Curve::Circle { center, radius, .. }) => {
                        out.push(round_row(radius, s.length().unwrap_or(0.0)));
                        out.push(("Center".into(), Measurement::Point(center)));
                        if let Ok(l) = s.length() {
                            out.push(("Length".into(), Measurement::Length(l)));
                        }
                    }
                    // Live measure-matrix ellipse#0: each radius with the centre and its end, then the Length.
                    Ok(k::Curve::Ellipse { center, axis, x_dir, major_radius, minor_radius }) => {
                        let ends = [("Min", minor_radius, axis.cross(x_dir).normalize()), ("Max", major_radius, x_dir.normalize())];
                        for (which, r, dir) in ends {
                            out.push((format!("{which} radius"), Measurement::Radius(r)));
                            out.push(("Ellipse center".into(), Measurement::Point(center)));
                            out.push((format!("{which} rad pt"), Measurement::Point(center + dir * r)));
                        }
                        if let Some(l) = curve_length(s) {
                            out.push(("Length".into(), Measurement::Length(l)));
                        }
                    }
                    _ => {
                        if let Some(l) = curve_length(s) {
                            out.push(("Length".into(), Measurement::Length(l)));
                        }
                    }
                },
                ShapeType::Face => {
                    // Live measure-matrix sphere#0: Radius | Area | Diameter | Center; a part of one (a 180° revolve's
                    // hemisphere) its Diameter first (live2 sphere-readout-1210 B).
                    if let Ok(k::Surface::Sphere { center, radius, .. }) = s.face_surface() {
                        let whole = s.uv_bounds().is_ok_and(|[u0, u1, v0, v1]| u1 - u0 >= std::f64::consts::TAU - 1e-6 && v1 - v0 >= std::f64::consts::PI - 1e-6);
                        let area = s.area().ok().map(|a| ("Area".to_string(), Measurement::Area(a)));
                        if whole {
                            out.push(("Radius".into(), Measurement::Radius(radius)));
                            out.extend(area);
                            out.push(("Diameter".into(), Measurement::Diameter(radius * 2.0)));
                        } else {
                            out.push(("Diameter".into(), Measurement::Diameter(radius * 2.0)));
                            out.extend(area);
                            out.push(("Radius".into(), Measurement::Radius(radius)));
                        }
                        out.push(("Center".into(), Measurement::Point(center)));
                        continue;
                    }
                    // Live: Diameter | Area | Radius (cylinder); Area. A
                    // partial cylinder (a sheet metal bend's quarter) reads
                    // its Radius first (live request 1622 b-9: "Radius:
                    // 2.000 mm"; MEASURE-PARTIAL-CYL-RADIUS).
                    let round = match s.face_surface() {
                        Ok(k::Surface::Cylinder { radius, .. }) => Some(radius),
                        _ => None,
                    };
                    let partial = matches!(s.face_surface(), Ok(k::Surface::Cylinder { .. })) && s.uv_bounds().is_ok_and(|[u0, u1, _, _]| u1 - u0 < std::f64::consts::TAU - 1e-6);
                    if let Some(r) = round.filter(|_| partial) {
                        out.push(("Radius".into(), Measurement::Radius(r)));
                    }
                    if let Some(r) = round.filter(|_| !partial) {
                        out.push(("Diameter".into(), Measurement::Diameter(r * 2.0)));
                    }
                    if let Ok(a) = s.area() {
                        out.push(("Area".into(), Measurement::Area(a)));
                    }
                    if let Some(r) = round.filter(|_| !partial) {
                        out.push(("Radius".into(), Measurement::Radius(r)));
                    }
                }
                ShapeType::Vertex => {
                    if let Ok(p) = s.vertex_point() {
                        out.push(("Point".into(), Measurement::Point(p)));
                    }
                }
                ShapeType::Solid | ShapeType::Compound | ShapeType::CompSolid => {
                    if let Ok(v) = k::mass_properties(s).map(|p| p.mass) {
                        out.push(("Volume".into(), Measurement::Volume(v)));
                    }
                }
                _ => {}
            }
        }
        return out;
    }
    let all_faces = flat.len() >= 2 && flat.iter().all(|s| s.shape_type() == ShapeType::Face);
    let area = || all_faces.then(|| ("Area".to_string(), Measurement::Area(flat.iter().filter_map(|s| s.area().ok()).sum()))).into_iter();
    // Totals over the faces / edges of mixed pairs (an edge + a face lists both).
    let face_area = || {
        let faces: Vec<&&Shape> = flat.iter().filter(|s| s.shape_type() == ShapeType::Face).collect();
        (!faces.is_empty()).then(|| ("Area".to_string(), Measurement::Area(faces.iter().filter_map(|s| s.area().ok()).sum()))).into_iter()
    };
    let edge_length = || {
        let edges: Vec<&&Shape> = flat.iter().filter(|s| s.shape_type() == ShapeType::Edge).collect();
        (!edges.is_empty()).then(|| ("Length".to_string(), Measurement::Length(edges.iter().filter_map(|s| curve_length(s)).sum()))).into_iter()
    };
    // Live: three or more picks list only their totals, Area then Length (measure-matrix cylinder#19, vertex#24).
    if shapes.len() > 2 {
        out.extend(face_area());
        out.extend(edge_length());
        return out;
    }
    // (No selection, e.g. the Measure tool opened with nothing selected.)
    let (Some(a), Some(b)) = (shapes.first().and_then(|s| s.first()), shapes.get(1).and_then(|s| s.first())) else { return out };
    let min = || min_row(a, b).into_iter();
    let max = || max_row(a, b).into_iter();
    let angle = k::angle_between(a, b).ok();
    let point = |s: &Shape| (s.shape_type() == ShapeType::Vertex).then(|| s.vertex_point().ok()).flatten();
    let touching = || min_row(a, b).is_some_and(|(_, m)| matches!(m, Measurement::Distance { distance, .. } if distance.abs() < TOUCHING));
    let on_face = || [("Face tangent angle".to_string(), Measurement::Angle(0.0)), ("Curvature deviation".to_string(), Measurement::Percent(0.0))];
    // A curve lying in a face (an ellipse on its plane, a spline edge on the face it bounds): the face's tangent
    // angle and curvature deviation first (live measure-matrix ellipse#9, spline#8, top#10).
    let curve_face = match (a.shape_type(), b.shape_type()) {
        (ShapeType::Edge, ShapeType::Face) => Some((a, b)),
        (ShapeType::Face, ShapeType::Edge) => Some((b, a)),
        _ => None,
    };
    if curve_face.is_some_and(|(e, f)| matches!(geo(e), Geo::Other) && touching() && lies_in(e, f)) {
        out.extend(on_face());
        out.extend(face_area());
        out.extend(max());
        out.extend(min());
        out.extend(edge_length());
        return out;
    }
    match (geo(a), geo(b)) {
        // (1) / (2) planes.
        (Geo::Plane { origin: o1, normal: n1 }, Geo::Plane { origin: o2, normal: n2 }) => {
            if parallel(n1, n2) {
                let d = n1 * (o2 - o1).dot(n1);
                out.push(dist_row("Parallel dist", DVec3::ZERO, d));
                out.extend(area());
                out.extend(min());
                out.extend(max());
            } else {
                // Live (measure-mass-1118): the angle between the directions from where the planes meet toward each
                // face's middle (a 45° chamfer against the top reads 135°; a sloped face against y = 0, 33.69°).
                let u = n1.cross(n2).normalize();
                let p = meeting_point(o1, n1.cross(u), o2, n2);
                let t = toward_middles(a, b, p, u).unwrap_or_else(|| std::f64::consts::PI - n1.angle_between(n2));
                out.push((if is_right_angle(t) { "Perp planes angle" } else { "Angle" }.into(), Measurement::Angle(t)));
                out.extend(area());
                out.extend(max());
                out.extend(min());
            }
        }
        // (3) / (4) straight edges.
        (Geo::Line { origin: o1, dir: d1 }, Geo::Line { origin: o2, dir: d2 }) => {
            if parallel(d1, d2) {
                let v = o2 - o1;
                out.push(dist_row("Parallel dist", DVec3::ZERO, v - d1 * v.dot(d1)));
                out.extend(max());
                out.extend(min());
            } else {
                // Live (measure-mass-1118): toward each edge's middle from where the lines meet (or come closest).
                let u = d1.cross(d2).normalize();
                let p = meeting_point(o1, d1, o2, d2.cross(u).normalize());
                let t = toward_middles(a, b, p, u).or(angle).unwrap_or_else(|| d1.angle_between(d2));
                out.push((if is_right_angle(t) { "Perp lines angle" } else { "Angle" }.into(), Measurement::Angle(t)));
                out.extend(min());
                // Skew lines: the distance along their common perpendicular.
                let n = d1.cross(d2).normalize();
                let perp = n * (o2 - o1).dot(n);
                if perp.length() > 1e-9 {
                    out.push(dist_row("Perp dist", DVec3::ZERO, perp));
                }
                out.extend(max());
            }
            out.extend(edge_length());
        }
        // (5) a straight edge and a planar face.
        (Geo::Line { origin: o, dir: d }, Geo::Plane { origin: p, normal: n }) | (Geo::Plane { origin: p, normal: n }, Geo::Line { origin: o, dir: d }) => {
            if d.dot(n).abs() < 1e-9 {
                // Live 1709: their distance first; in the face's plane, its curvature deviation next.
                // From the line to the plane, whichever was picked first (live measure-matrix line#12, #22).
                out.push(dist_row("Parallel dist", DVec3::ZERO, n * (p - o).dot(n)));
                if touching() {
                    out.push(("Curvature deviation".into(), Measurement::Percent(0.0)));
                    out.extend(face_area());
                    out.extend(min());
                    out.extend(max());
                } else {
                    out.extend(max());
                    out.extend(face_area());
                    out.extend(min());
                }
            } else {
                let t = angle.unwrap_or_else(|| std::f64::consts::FRAC_PI_2 - d.angle_between(n).min(std::f64::consts::PI - d.angle_between(n)));
                if is_right_angle(t) {
                    out.push(("Perp line and plane angle".into(), Measurement::Angle(t)));
                    // Live: Curvature deviation only where the line meets the face, then Area · Max · Min (AN1 c, 1709:
                    // a vertical edge standing on Top; psb measure 5a: a vertical edge 7.07 mm off the top face).
                    if touching() {
                        out.push(("Curvature deviation".into(), Measurement::Percent(0.0)));
                        out.extend(face_area());
                        out.extend(max());
                        out.extend(min());
                    } else {
                        out.extend(min());
                        out.extend(face_area());
                        out.extend(max());
                    }
                } else {
                    out.push(("Angle".into(), Measurement::Angle(t)));
                    // Live: "Curvature deviation: 0.00 %" (a line against a plane).
                    out.push(("Curvature deviation".into(), Measurement::Percent(0.0)));
                    out.extend(face_area());
                    out.extend(max());
                    out.extend(min());
                }
            }
            out.extend(edge_length());
        }
        // (6) two cylinders.
        (Geo::Axis { origin: o1, dir: d1 }, Geo::Axis { origin: o2, dir: d2 }) => {
            if parallel(d1, d2) {
                let v = o2 - o1;
                out.push(dist_row("Parallel axes dist", DVec3::ZERO, v - d1 * v.dot(d1)));
                out.extend(area());
                out.extend(min());
                out.extend(max());
            } else {
                let t = d1.angle_between(d2);
                let t = t.min(std::f64::consts::PI - t);
                out.push((if is_right_angle(t) { "Perp axes angle" } else { "Angle" }.into(), Measurement::Angle(t)));
                out.extend(area());
                let n = d1.cross(d2).normalize();
                out.push(dist_row("Perp axes dist", DVec3::ZERO, n * (o2 - o1).dot(n)));
                out.extend(max());
                out.extend(min());
            }
        }
        // Live 1709: a plane square to a cylinder's axis (a block's top and a standing cylinder).
        (Geo::Axis { dir: d, .. }, Geo::Plane { normal: n, .. }) | (Geo::Plane { normal: n, .. }, Geo::Axis { dir: d, .. }) if parallel(d, n) => {
            out.push(("Perp axes angle".into(), Measurement::Angle(std::f64::consts::FRAC_PI_2)));
            out.extend(area());
            out.extend(max());
            out.extend(min());
        }
        // Live 1709: a straight edge square to a cylinder's axis.
        (Geo::Line { origin: o1, dir: d1 }, Geo::Axis { origin: o2, dir: d2 }) | (Geo::Axis { origin: o2, dir: d2 }, Geo::Line { origin: o1, dir: d1 }) if d1.dot(d2).abs() < 1e-9 => {
            out.push(("Perp axes angle".into(), Measurement::Angle(std::f64::consts::FRAC_PI_2)));
            out.extend(min());
            out.extend(face_area());
            // From the axis to the edge in either pick order (live measure-matrix line#7, cylinder#12).
            let n = d1.cross(d2).normalize();
            out.push(dist_row("Center axes dist", DVec3::ZERO, n * (o1 - o2).dot(n)));
            out.extend(max());
            out.extend(edge_length());
        }
        // Live 1709: a straight edge along a cylinder's axis.
        (Geo::Line { origin: o1, dir: d1 }, Geo::Axis { origin: o2, dir: d2 }) | (Geo::Axis { origin: o2, dir: d2 }, Geo::Line { origin: o1, dir: d1 }) if parallel(d1, d2) => {
            out.extend(min());
            out.extend(max());
            out.extend(face_area());
            let v = o1 - o2;
            out.push(dist_row("Center axes dist", DVec3::ZERO, v - d2 * v.dot(d2)));
            out.extend(edge_length());
        }
        // Live 1709: a vertex and a cylinder.
        (Geo::Other, Geo::Axis { origin: o, dir: d }) | (Geo::Axis { origin: o, dir: d }, Geo::Other) if point(a).or(point(b)).is_some() => {
            let p = point(a).or(point(b)).unwrap_or_default();
            out.extend(min());
            out.extend(face_area());
            out.push(dist_row("Center axes dist", p, o + d * (p - o).dot(d)));
            out.extend(max());
        }
        // Live 1709: a circle and a plane it is parallel to; on the face, its tangent angle and curvature deviation first.
        (Geo::Center(c), Geo::Plane { origin: p, normal: n }) | (Geo::Plane { origin: p, normal: n }, Geo::Center(c)) if circle_axis(a).or(circle_axis(b)).is_some_and(|x| parallel(x, n)) => {
            let center = dist_row("Center dist", c, c + n * (p - c).dot(n));
            if touching() {
                out.extend(on_face());
                out.extend(face_area());
                out.push(center);
                out.extend(max());
                out.extend(min());
            } else {
                out.extend(min());
                out.extend(max());
                out.extend(face_area());
                out.push(center);
            }
            out.extend(edge_length());
        }
        // Live 1709: a circle on a cylinder, around its axis.
        (Geo::Center(c), Geo::Axis { origin: o, dir: d }) | (Geo::Axis { origin: o, dir: d }, Geo::Center(c))
            if circle_axis(a).or(circle_axis(b)).is_some_and(|x| parallel(x, d)) && (c - o).cross(d).length() < 1e-9 && touching() =>
        {
            out.extend(on_face());
            out.extend(face_area());
            out.push(dist_row("Center axes dist", c, c));
            out.extend(max());
            out.extend(min());
            out.extend(edge_length());
        }
        // Live measure-matrix: a circle or sphere and a cylinder, cone or torus, from the centre to the axis.
        (Geo::Center(c), Geo::Axis { origin: o, dir: d }) | (Geo::Axis { origin: o, dir: d }, Geo::Center(c)) => {
            let axes = dist_row("Center axes dist", c, o + d * (c - o).dot(d));
            out.extend(min());
            if circle_axis(a).or(circle_axis(b)).is_some() {
                out.extend(max());
                out.extend(face_area());
                out.push(axes);
                out.extend(edge_length());
            } else {
                out.extend(area());
                out.push(axes);
                out.extend(max());
            }
        }
        // Live measure-matrix: a sphere and a plane.
        (Geo::Center(c), Geo::Plane { origin: p, normal: n }) | (Geo::Plane { origin: p, normal: n }, Geo::Center(c)) if circle_axis(a).or(circle_axis(b)).is_none() => {
            out.extend(min());
            out.extend(area());
            out.push(dist_row("Center dist", c, c + n * (p - c).dot(n)));
            out.extend(max());
        }
        // Live 1709 / measure-matrix: a straight edge and a circle or sphere; meeting an arc's end, their angle first.
        (Geo::Line { origin: o, dir: d }, Geo::Center(c)) | (Geo::Center(c), Geo::Line { origin: o, dir: d }) => {
            // From the centre to the line, whichever was picked first (live measure-matrix arc#16, line#19).
            let center = dist_row("Center dist", c, o + d * (c - o).dot(d));
            let met = circle_axis(a).or(circle_axis(b)).zip(min_row(a, b)).filter(|_| !a.is_closed().unwrap_or(true) && !b.is_closed().unwrap_or(true));
            match met {
                Some((axis, (_, Measurement::Distance { distance, a: m, .. }))) if distance.abs() < 1e-9 => {
                    let t = d.angle_between(axis.cross(m - c));
                    out.push(("Intersection angle".into(), Measurement::Angle(t.min(std::f64::consts::PI - t))));
                    out.extend(min());
                    out.push(center);
                    out.extend(max());
                }
                _ => {
                    out.extend(min());
                    out.extend(max());
                    out.extend(face_area());
                    out.push(center);
                }
            }
            out.extend(edge_length());
        }
        // A cylinder and a plane parallel to its axis: "Center axes dist".
        (Geo::Axis { origin: o, dir: d }, Geo::Plane { origin: p, normal: n }) | (Geo::Plane { origin: p, normal: n }, Geo::Axis { origin: o, dir: d }) if d.dot(n).abs() < 1e-9 => {
            out.extend(min());
            out.extend(area());
            out.push(dist_row("Center axes dist", DVec3::ZERO, n * (p - o).dot(n)));
            out.extend(max());
        }
        // (7) two circles / spheres.
        // Two touching ones list Min before Max (live sp154c-tangent-arcs s41: arcs sharing an end).
        (Geo::Center(c1), Geo::Center(c2)) => {
            out.push(dist_row("Center dist", c1, c2));
            if touching() {
                out.extend(min());
                out.extend(max());
                out.extend(face_area());
            } else {
                out.extend(max());
                out.extend(face_area());
                out.extend(min());
            }
            out.extend(edge_length());
        }
        // (8) a vertex and a circle.
        (Geo::Center(c), Geo::Other) | (Geo::Other, Geo::Center(c)) if point(a).or(point(b)).is_some() => {
            let p = point(a).or(point(b)).unwrap_or_default();
            let full = [a, b].into_iter().find(|s| s.shape_type() == ShapeType::Edge).and_then(|e| e.edge_info().ok()).and_then(|i| match i.curve {
                k::Curve::Circle { axis, x_dir, radius, .. } if i.closed => Some((axis.normalize(), x_dir.normalize(), radius)),
                _ => None,
            });
            // A point on a full circle's axis: every rim point ties; live measures to the circle's start, whichever was
            // picked first (live measure-matrix circle#14: a connector at the centre, "Min dist" X 10).
            if let Some((_, x, r)) = full.filter(|(n, _, _)| ((p - c) - *n * (p - c).dot(*n)).length() < 1e-9) {
                let rim = c + x * r;
                out.push(dist_row("Min dist", p, rim));
                out.push(dist_row("Max dist", p, rim));
                out.push(dist_row("Center dist", c, p));
                out.extend(edge_length());
                return out;
            }
            out.extend(min());
            // A sphere: Min | Area | Center dist | Max (live measure-matrix vertex#10, sphere#8).
            if [a.shape_type(), b.shape_type()].contains(&ShapeType::Face) {
                out.extend(face_area());
                out.push(dist_row("Center dist", c, p));
                out.extend(max());
                return out;
            }
            // A full circle's farthest point is across the centre from the point (live s-point#4: 86.306).
            let radial = full.map(|(n, _, r)| ((p - c) - n * (p - c).dot(n)).try_normalize().map(|d| c - d * r));
            match radial.flatten() {
                Some(q) if point(a).is_some() => out.push(dist_row("Max dist", p, q)),
                Some(q) => out.push(dist_row("Max dist", q, p)),
                None => out.extend(max()),
            }
            // From the centre to the point, whichever was picked first (live measure-matrix arc#15, s-point#23).
            out.push(dist_row("Center dist", c, p));
            out.extend(edge_length());
            out.extend(face_area());
        }
        // Anything else (vertex + face / edge / vertex, curved faces):
        // Min dist | Area | Max dist | Length; two vertices only Min dist.
        // An edge with a face lists its Max dist before the Area (live measure-matrix spline#3: a spline edge and a
        // planar face); a point or a face with a face, after it.
        _ => {
            out.extend(min());
            if !(point(a).is_some() && point(b).is_some()) {
                let edge_face = [a.shape_type(), b.shape_type()].contains(&ShapeType::Edge) && [a.shape_type(), b.shape_type()].contains(&ShapeType::Face);
                if edge_face {
                    out.extend(max());
                    out.extend(face_area());
                } else {
                    out.extend(face_area());
                    out.extend(max());
                }
                out.extend(edge_length());
            }
        }
    }
    out
}

/// Mass properties of whole bodies (selected parts, or all parts).
pub fn mass_properties(ctx: &Context, bodies: &[crate::reference::BodyId], densities: &dyn Fn(&crate::reference::BodyId) -> Option<f64>) -> Option<MassProperties> {
    let mut volume = 0.0;
    let mut area = 0.0;
    let mut mass = 0.0;
    let mut com = DVec3::ZERO;
    // (weight, own center, inertia about the own center, weighted).
    let mut parts: Vec<(f64, DVec3, glam::DMat3)> = Vec::new();
    // Only parts (solids) have mass properties: Onshape's dialog can't
    // measure a surface, wire or point (live qa4 round 4 s3: an open loft
    // surface leaves Parts to measure, Volume and Surface area blank).
    let measured = || ctx.bodies.iter().filter(|b| b.kind == crate::display::BodyKind::Solid && (bodies.is_empty() || bodies.contains(&b.id)));
    // A part without a material is left out of the mass, centre and inertia while another has one (live
    // mp410-two-parts-material: its volume and area still count); with none, they are per unit density.
    let have_density = measured().any(|b| densities(&b.id).is_some());
    let mut any = false;
    for b in measured() {
        let Ok(p) = k::mass_properties(&b.shape) else { continue };
        let Ok(s) = k::surface_properties(&b.shape) else { continue };
        any = true;
        volume += p.mass;
        area += s.mass;
        let rho = densities(&b.id);
        if have_density && rho.is_none() {
            continue;
        }
        let w = p.mass * rho.unwrap_or(1.0);
        mass += w;
        com += p.center * w;
        parts.push((w, p.center, p.inertia * rho.unwrap_or(1.0)));
    }
    if !any {
        return None;
    }
    let total = if mass > 0.0 { mass } else { 1.0 };
    let com = com / total;
    Some(MassProperties {
        volume,
        surface_area: area,
        density: None,
        mass: have_density.then_some(mass),
        center_of_mass: com,
        inertia: combined_inertia(&parts, com),
    })
}

/// A part's mass properties with its Mass properties overrides (live2 mass-override-1119): a centre of mass moves the
/// inertia to it (parallel axis), a mass scales the inertia by itself over the computed one (the centre kept), and an
/// inertia replaces it. Without a material the inertia is per unit density, its mass the volume.
pub fn with_overrides(mut mp: MassProperties, mass: Option<f64>, center: Option<DVec3>, inertia: Option<glam::DMat3>) -> MassProperties {
    let weight = mp.mass.unwrap_or(mp.volume);
    if let Some(c) = center {
        let d = c - mp.center_of_mass;
        mp.inertia += (glam::DMat3::from_diagonal(DVec3::splat(d.length_squared())) - glam::DMat3::from_cols(d * d.x, d * d.y, d * d.z)) * weight;
        mp.center_of_mass = c;
    }
    if let Some(m) = mass {
        if weight > 0.0 {
            mp.inertia *= m / weight;
        }
        mp.mass = Some(m);
    }
    if let Some(i) = inertia {
        mp.inertia = i;
    }
    mp
}

/// [`with_overrides`] with a part's stored ones.
pub fn with_part_overrides(mp: MassProperties, p: &crate::partstudio::PartProperties) -> MassProperties {
    with_overrides(mp, p.mass_override, p.com_override.map(DVec3::from), p.inertia_override.map(|a| glam::DMat3::from_cols_array(&a)))
}

/// Live's calculation variance is a millionth of a power of the amount measured, in metres, whatever the shape and the
/// density: of a volume V, the volume's V^(2/3), the area's V^(1/3), the centre's 1, every inertia entry's V, the mass's
/// (in kg) the volume's (live 1731: a 60 × 40 × 20 block of 7850 kg/m³; mp410-variance s20: a 40 × 30 × 10 one of 2700);
/// on the Face tab, of an area A, the area's A^(2/3), the perimeter's A^(1/3), the moments' A. Floors under ours.
const LIVE_ACCURACY: f64 = 1e-6;

/// Mass properties › Show calculation variance (skasm audit G31): a bound on each value of [`mass_properties`]
/// (`mass` when every part has a density), as live shows them: from each part's kernel bounds
/// ([`k::mass_property_bounds`]) carried through the combination (summed, the centre's moved by its parts' mass
/// bounds, the inertia's by the parallel-axis terms), at least live's ([`LIVE_ACCURACY`],
/// far above our integration's error); one bound for every inertia entry, as live. About two more integrations a part.
pub fn mass_property_variance(ctx: &Context, bodies: &[crate::reference::BodyId], densities: &dyn Fn(&crate::reference::BodyId) -> Option<f64>) -> Option<MassProperties> {
    let whole = mass_properties(ctx, bodies, densities)?;
    let total = whole.mass.unwrap_or(whole.volume).max(f64::MIN_POSITIVE);
    let (mut volume, mut area, mut mass) = (0.0, 0.0, 0.0);
    let mut com = DVec3::ZERO;
    let mut inertia = glam::DMat3::ZERO;
    for b in ctx.bodies.iter().filter(|b| b.kind == crate::display::BodyKind::Solid && (bodies.is_empty() || bodies.contains(&b.id))) {
        let (Ok(p), Ok(pb), Ok(sb)) = (k::mass_properties(&b.shape), k::mass_property_bounds(&b.shape, k::PropsKind::Volume), k::mass_property_bounds(&b.shape, k::PropsKind::Surface)) else { continue };
        let rho = if whole.mass.is_some() { densities(&b.id).unwrap_or(1.0) } else { 1.0 };
        let (w, dw) = (p.mass * rho, pb.mass * rho);
        volume += pb.mass;
        area += sb.mass;
        mass += dw;
        // c = Σ w_i c_i / Σ w: each part's centre and weight bounds.
        let d = p.center - whole.center_of_mass;
        com += (pb.center * w + d.abs() * dw) / total;
        // I = Σ (I_i + w_i (|d|² E − d dᵀ)): each part's inertia and weight bounds.
        let outer = glam::DMat3::from_cols(d * d.x, d * d.y, d * d.z);
        let shift = glam::DMat3::IDENTITY * d.length_squared() - outer;
        let abs = |m: glam::DMat3| glam::DMat3::from_cols(m.x_axis.abs(), m.y_axis.abs(), m.z_axis.abs());
        inertia += abs(pb.inertia * rho) + abs(shift) * dw;
    }
    let cube_root = whole.volume.cbrt();
    let volume = volume.max(LIVE_ACCURACY * cube_root * cube_root);
    let mass = mass.max(LIVE_ACCURACY * cube_root * cube_root);
    let com = com.max(DVec3::splat(LIVE_ACCURACY));
    let i = inertia.to_cols_array().iter().fold(LIVE_ACCURACY * whole.volume, |m, x| m.max(*x));
    Some(MassProperties {
        volume,
        surface_area: area.max(LIVE_ACCURACY * cube_root),
        density: None,
        mass: whole.mass.map(|_| mass),
        center_of_mass: com,
        inertia: glam::DMat3::from_cols_array(&[i; 9]),
    })
}

/// The Face tab's calculation variance (planar faces, as live's tab takes): the area's, the perimeter's and the area
/// moments' (one for all) bounds, ours (the kernel's) or at least live's magnitudes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FaceVariance {
    pub area: f64,
    pub perimeter: f64,
    pub moment: f64,
}

/// [`FaceVariance`] of `faces` together.
pub fn face_property_variance(faces: &[Shape]) -> Option<FaceVariance> {
    let (mut area, mut ours_area, mut ours_perimeter) = (0.0, 0.0, 0.0);
    for f in faces {
        area += k::surface_properties(f).ok()?.mass;
        ours_area += k::mass_property_bounds(f, k::PropsKind::Surface).ok()?.mass;
        for e in f.edges() {
            ours_perimeter += k::mass_property_bounds(&e, k::PropsKind::Linear).map(|b| b.mass).unwrap_or(0.0);
        }
    }
    let cube_root = area.cbrt();
    Some(FaceVariance { area: ours_area.max(LIVE_ACCURACY * cube_root * cube_root), perimeter: ours_perimeter.max(LIVE_ACCURACY * cube_root), moment: LIVE_ACCURACY * area })
}

/// Inertia tensors of parts (each about its own center of mass, the
/// kernel's convention: off-diagonals are the negated products) moved to
/// the common center `com` by the parallel-axis theorem and summed:
/// `I + m (|d|² E − d dᵀ)`, `d` = part center − `com`.
pub fn combined_inertia(parts: &[(f64, DVec3, glam::DMat3)], com: DVec3) -> glam::DMat3 {
    let mut out = glam::DMat3::ZERO;
    for &(m, c, i) in parts {
        let d = c - com;
        let outer = glam::DMat3::from_cols(d * d.x, d * d.y, d * d.z);
        out += i + (glam::DMat3::IDENTITY * d.length_squared() - outer) * m;
    }
    out
}

/// Distance between two entities for a Measured variable (variable.fs):
/// the length and the vector from the first entity to the second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EntityDistance {
    pub distance: f64,
    pub delta: glam::DVec3,
}

/// Minimum (or, with `maximum`, the largest) distance between the shapes of
/// two references. The maximum starts from points sampled on both (their
/// vertices, mesh nodes and edge polylines) and is refined on the exact
/// geometry (`refine_max`). With `extend` the minimum is to the entities' surfaces and curves extended (std
/// variable.fs extendSide0 / extendSide1: a plane, line, cylinder or circle; c2-hgr-riser-weldment's BraceMFDist).
pub fn entity_distance(ctx: &Context, a: &Reference, b: &Reference, maximum: bool, extend: bool) -> Option<EntityDistance> {
    let (mut sa, mut sb) = (resolve_shapes(ctx, a), resolve_shapes(ctx, b));
    if sa.is_empty() || sb.is_empty() {
        return None;
    }
    if extend && !maximum {
        let reach = extension_reach(sa.iter().chain(&sb));
        sa = sa.iter().map(|s| extended(s, reach)).collect();
        sb = sb.iter().map(|s| extended(s, reach)).collect();
    }
    if !maximum {
        let mut best: Option<EntityDistance> = None;
        for x in &sa {
            for y in &sb {
                if let Ok(d) = k::part_distance(x, y)
                    && best.is_none_or(|b| d.distance < b.distance)
                {
                    best = Some(EntityDistance { distance: d.distance, delta: d.point_b - d.point_a });
                }
            }
        }
        return best;
    }
    let (pa, pb) = (sample_points(&sa), sample_points(&sb));
    let mut best: Option<(f64, DVec3, DVec3)> = None;
    for p in &pa {
        for q in &pb {
            let d = q.distance(*p);
            if best.is_none_or(|b| d > b.0) {
                best = Some((d, *p, *q));
            }
        }
    }
    best.map(|(_, p, q)| {
        let (p, q) = refine_max(&sa, &sb, p, q);
        EntityDistance { distance: p.distance(q), delta: q - p }
    })
}

/// Half the size of an extended entity: ten times the selections' extent, and a metre more.
fn extension_reach<'a>(shapes: impl Iterator<Item = &'a Shape>) -> f64 {
    let (mut lo, mut hi) = (DVec3::splat(f64::MAX), DVec3::splat(f64::MIN));
    for b in shapes.filter_map(|s| s.bounding_box(false).ok()) {
        (lo, hi) = (lo.min(b.min), hi.max(b.max));
    }
    10.0 * (hi - lo).max(DVec3::ZERO).length() + 1.0
}

/// A face as its plane or cylinder, an edge as its line or circle, `reach` each way about the entity; others as they
/// are.
fn extended(s: &Shape, reach: f64) -> Shape {
    let Ok(b) = s.bounding_box(false) else { return s.clone() };
    let mid = (b.min + b.max) * 0.5;
    let made = match s.shape_type() {
        ShapeType::Face => match s.face_surface() {
            Ok(k::Surface::Plane(p)) => {
                let at = mid - p.normal * (mid - p.origin).dot(p.normal);
                k::make_plane_face(&k::Plane::new(at, p.normal, p.x_dir), -reach, reach, -reach, reach)
            }
            Ok(k::Surface::Cylinder { origin, axis, x_dir, radius }) => {
                let at = origin + axis * (mid - origin).dot(axis) - axis * reach;
                k::make_cylinder(&k::Plane::new(at, axis, x_dir), radius, 2.0 * reach, std::f64::consts::TAU)
                    .map(|c| c.sub_shapes(ShapeType::Face).into_iter().find(|f| matches!(f.face_surface(), Ok(k::Surface::Cylinder { .. }))).unwrap_or_else(|| s.clone()))
            }
            _ => return s.clone(),
        },
        ShapeType::Edge => match s.edge_curve() {
            Ok(k::Curve::Line { origin, direction }) => {
                let at = origin + direction * (mid - origin).dot(direction);
                k::make_line(at - direction * reach, at + direction * reach)
            }
            Ok(k::Curve::Circle { center, axis, radius, .. }) => k::make_circle(center, axis, radius),
            _ => return s.clone(),
        },
        _ => return s.clone(),
    };
    made.unwrap_or_else(|_| s.clone())
}

fn sample_points(shapes: &[Shape]) -> Vec<glam::DVec3> {
    let mut out = Vec::new();
    for s in shapes {
        out.extend(s.sub_shapes(ShapeType::Vertex).iter().filter_map(|v| v.vertex_point().ok()));
        if let Ok(t) = k::tessellate(s, 1e-4, 0.2, false) {
            out.extend(t.positions.iter().map(|p| glam::DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64)));
            out.extend(t.edge_points.iter().map(|p| glam::DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64)));
        }
    }
    out
}

/// Total length of the edges (and wire bodies) of `refs`.
pub fn total_length(ctx: &Context, refs: &[Reference]) -> f64 {
    refs.iter().flat_map(|r| resolve_shapes(ctx, r)).flat_map(|s| if s.shape_type() == ShapeType::Edge { vec![s] } else { s.sub_shapes(ShapeType::Edge) }).filter_map(|e| curve_length(&e)).sum()
}

/// Diameter of a circular edge, cylinder or sphere.
pub fn entity_diameter(ctx: &Context, r: &Reference) -> Option<f64> {
    resolve_shapes(ctx, r).iter().find_map(|s| match s.shape_type() {
        ShapeType::Edge => match s.edge_curve().ok()? {
            k::Curve::Circle { radius, .. } => Some(2.0 * radius),
            _ => None,
        },
        ShapeType::Face => match s.face_surface().ok()? {
            k::Surface::Cylinder { radius, .. } | k::Surface::Sphere { radius, .. } => Some(2.0 * radius),
            _ => None,
        },
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reference::{BodyId, FeatureId};
    use std::sync::Arc;

    fn body(index: u32, shape: Shape) -> Arc<super::super::context::Body> {
        Arc::new(super::super::context::Body::new(BodyId { feature: FeatureId(1), index }, format!("Part {}", index + 1), crate::display::BodyKind::Solid, shape, Vec::new(), 0, FeatureId(1)))
    }

    /// Two 2×4×6 boxes 10 apart along X (unit density): mass 48 each,
    /// centres (1, 2, 3) and (11, 2, 3), joint centre (6, 2, 3). About it:
    /// Ixx = 2·48(4² + 6²)/12 = 416; Iyy = 2·(48(2² + 6²)/12 + 48·5²) = 2720;
    /// Izz = 2·(48(2² + 4²)/12 + 48·5²) = 2560; no products.
    #[test]
    fn mass_properties_move_each_part_to_the_joint_centre() {
        let a = k::make_box(&k::Plane::xy(), 2.0, 4.0, 6.0).unwrap();
        let b = k::make_box(&k::Plane::new(DVec3::new(10.0, 0.0, 0.0), DVec3::Z, DVec3::X), 2.0, 4.0, 6.0).unwrap();
        let ctx = Context { bodies: vec![body(0, a), body(1, b)].into(), ..Default::default() };
        let m = mass_properties(&ctx, &[], &|_| None).unwrap();
        assert!((m.volume - 96.0).abs() < 1e-6);
        assert!((m.center_of_mass - DVec3::new(6.0, 2.0, 3.0)).length() < 1e-9);
        let i = m.inertia;
        assert!((i.x_axis.x - 416.0).abs() < 1e-6, "Ixx {}", i.x_axis.x);
        assert!((i.y_axis.y - 2720.0).abs() < 1e-6, "Iyy {}", i.y_axis.y);
        assert!((i.z_axis.z - 2560.0).abs() < 1e-6, "Izz {}", i.z_axis.z);
        assert!(i.x_axis.y.abs() < 1e-6 && i.x_axis.z.abs() < 1e-6 && i.y_axis.z.abs() < 1e-6);
        // One part alone: its own inertia (no shift).
        let one = mass_properties(&ctx, &[BodyId { feature: FeatureId(1), index: 0 }], &|_| None).unwrap();
        assert!((one.inertia.y_axis.y - 160.0).abs() < 1e-6);
    }

    /// Live rc56-cp-open-select: an entity of an open composite's member resolves in the member alone (a face measured
    /// once, 1200 mm², not twice); held by the composite alone, in it.
    #[test]
    fn a_composite_parts_member_owns_its_entities() {
        let a = k::make_box(&k::Plane::xy(), 2.0, 4.0, 6.0).unwrap();
        let mut composite = body(1, a.clone());
        Arc::get_mut(&mut composite).unwrap().composite = Some(crate::display::CompositeInfo { members: vec![BodyId { feature: FeatureId(1), index: 0 }], closed: false, ..Default::default() });
        let ctx = Context { bodies: vec![body(0, a), composite].into(), ..Default::default() };
        assert_eq!(owners(&ctx, |_| true).iter().map(|b| b.id.index).collect::<Vec<_>>(), vec![0], "the member, not the composite too");
        assert_eq!(owners(&ctx, |b| b.composite.is_some()).iter().map(|b| b.id.index).collect::<Vec<_>>(), vec![1], "the composite when only it holds it");
    }

    /// Show calculation variance (G31) as live shows it: a 60 × 40 × 20 mm block of 0.831 lb and its top face (live 1731),
    /// a 40 × 30 × 10 one of 0.071 lb (mp410-variance s20), a 90 × 90 × 5 plate with 64 holes Ø5 (live variance64-1223 a).
    #[test]
    fn mass_property_variance_is_lives() {
        let near = |x: f64, want: f64| (x - want).abs() <= 5e-4 * want;
        // (Live's lb and lb mm² here; the model is in metres and kg.)
        const LB: f64 = 0.45359237;
        let block = |x: f64, y: f64, z: f64| k::make_box(&k::Plane::xy(), x, y, z).unwrap();
        let plate = {
            let hole = |i: usize| {
                let c = DVec3::new((i / 8 + 1) as f64, (i % 8 + 1) as f64, 0.0) * 0.01;
                k::make_wire(&[k::make_circle(c, DVec3::Z, 0.0025).unwrap()]).unwrap()
            };
            let top = block(0.09, 0.09, 0.005).faces().into_iter().find(|f| f.bounding_box(false).unwrap().max.z < 1e-6).unwrap();
            let face = k::make_face(&k::Plane::xy(), &top.wires()[0], &(0..64).map(hole).collect::<Vec<_>>()).unwrap();
            k::extrude(&face, DVec3::Z * 0.005).unwrap().shape
        };
        let p = k::mass_properties(&plate).unwrap();
        assert!(plate.faces().len() == 70 && (p.mass * 1e9 - 34216.8147).abs() < 1e-3, "{} faces, {} mm³", plate.faces().len(), p.mass * 1e9);
        for (name, solid, density, volume, area, inertia, mass) in [
            ("block", block(0.06, 0.04, 0.02), 7850.0, 1.321, 3.634e-2, 1.058e-4, 2.912e-9),
            ("small block", block(0.04, 0.03, 0.01), 2700.0, 5.241e-1, 2.289e-2, 2.646e-5, 1.156e-9),
            ("plate", plate, 7850.0, 1.054, 3.246e-2, 7.544e-5, 2.324e-9),
        ] {
            let ctx = Context { bodies: vec![body(0, solid)].into(), ..Default::default() };
            let v = mass_property_variance(&ctx, &[], &|_| Some(density)).unwrap();
            assert!(near(v.volume * 1e9, volume) && near(v.surface_area * 1e6, area) && near(v.mass.unwrap() / LB, mass), "{name}: {v:?}");
            assert!(v.center_of_mass.to_array().iter().all(|c| near(c * 1e3, 1e-3)), "{name}: {v:?}");
            assert!(v.inertia.to_cols_array().iter().all(|x| near(x * 1e6 / LB, inertia)), "{name}: {v:?}");
        }
        let a = k::make_box(&k::Plane::xy(), 0.06, 0.04, 0.02).unwrap();
        let top = a.faces().into_iter().find(|x| x.bounding_box(false).unwrap().min.z > 0.019).unwrap();
        let f = face_property_variance(std::slice::from_ref(&top)).unwrap();
        assert!(near(f.area * 1e6, 1.793e-2) && near(f.moment * 1e12, 2400.0) && near(f.perimeter * 1e3, 1.339e-4), "{f:?}");
    }

    /// A measured variable's Extend entities: two parallel faces 10 apart across, offset 10 sideways, are 10 apart on
    /// their planes (√200 as they are); an edge's line reaches a face it points at.
    #[test]
    fn extended_entities_are_planes_and_lines() {
        let cube = |x: f64, y: f64| k::make_box(&k::Plane::new(DVec3::new(x, y, 0.0), DVec3::Z, DVec3::X), 10.0, 10.0, 10.0).unwrap();
        let (a, b) = (cube(0.0, 0.0), cube(20.0, 20.0));
        let at_x = |c: &Shape, x: f64| c.faces().into_iter().find(|f| f.bounding_box(false).is_ok_and(|bb| (bb.min.x - x).abs() < 1e-6 && (bb.max.x - x).abs() < 1e-6)).unwrap();
        let (fa, fb) = (at_x(&a, 10.0), at_x(&b, 20.0));
        let dist = |x: &Shape, y: &Shape| k::part_distance(x, y).unwrap().distance;
        assert!((dist(&fa, &fb) - 200f64.sqrt()).abs() < 1e-6);
        let reach = extension_reach([&fa, &fb].into_iter());
        assert!((dist(&extended(&fa, reach), &extended(&fb, reach)) - 10.0).abs() < 1e-6);
        let edge = k::make_line(DVec3::new(-5.0, 25.0, 5.0), DVec3::new(0.0, 25.0, 5.0)).unwrap();
        assert!((dist(&extended(&edge, extension_reach([&edge, &fb].into_iter())), &fb) - 0.0).abs() < 1e-6);
        assert!((dist(&edge, &fb) - 20.0).abs() < 1e-6);
    }

    /// MEASURE-MAX-DIST (qa 10-27): Max dist between two Ø40 × 30 cylinders 50 apart is exact, from the rims:
    /// √(90² + 30²) between the side faces, 90 between the top circles (mesh nodes read 94.850 and 89.981).
    #[test]
    fn max_dist_is_exact_on_curved_faces_and_circles() {
        let cyl = |x: f64| k::make_cylinder(&k::Plane::new(DVec3::new(x, 0.0, 0.0), DVec3::Z, DVec3::X), 20.0, 30.0, std::f64::consts::TAU).unwrap();
        let side = |c: &Shape| c.faces().into_iter().max_by(|a, b| a.area().unwrap_or(0.0).total_cmp(&b.area().unwrap_or(0.0))).unwrap();
        let top = |c: &Shape| c.edges().into_iter().find(|e| matches!(e.edge_curve(), Ok(k::Curve::Circle { center, .. }) if center.z > 29.0)).unwrap();
        let (a, b) = (cyl(0.0), cyl(50.0));
        let max = |x: Shape, y: Shape| {
            measure_shapes(&[vec![x], vec![y]]).into_iter().find_map(|(l, m)| match m {
                Measurement::Distance { distance, .. } if l == "Max dist" => Some(distance),
                _ => None,
            })
        };
        let faces = max(side(&a), side(&b)).expect("a Max dist row");
        assert!((faces - (90.0f64 * 90.0 + 30.0 * 30.0).sqrt()).abs() < 1e-6, "faces: {faces}");
        let circles = max(top(&a), top(&b)).expect("a Max dist row");
        assert!((circles - 90.0).abs() < 1e-6, "circles: {circles}");
    }

    /// A rim against a ring (live measure-matrix circle#21): the farthest pair is exact on the ring's outer circle, not
    /// where the face's search stalls within OCCT's tolerance outside it (X 13.029 for live's 13.022).
    #[test]
    fn max_dist_to_a_ring_finds_its_outer_circle_exactly() {
        let rim = k::make_circle(DVec3::new(0.08, -0.015, 0.02), DVec3::Z, 0.01).unwrap();
        let disc = |r: f64| vec![k::Segment2d::Circle { center: glam::DVec2::new(0.09, -0.067), radius: r }];
        let ring = k::make_face_2d(&k::Plane::xy(), &disc(0.006), &[disc(0.003)]).unwrap();
        let (dx, dy) = measure_shapes(&[vec![rim], vec![ring]]).into_iter().find_map(|(l, m)| match m {
            Measurement::Distance { dx, dy, .. } if l == "Max dist" => Some((dx, dy)),
            _ => None,
        }).expect("a Max dist row");
        let u = glam::DVec2::new(0.01, -0.052).normalize();
        assert!((dx - (0.01 + 0.016 * u.x)).abs() < 1e-7 && (dy - (-0.052 + 0.016 * u.y)).abs() < 1e-7, "({dx}, {dy})");
    }

    /// The Measure tool with nothing selected (or a selection that resolves
    /// to nothing) measures nothing; it panicked on `shapes[0]`.
    /// Live (ui 10-23 a): default planes add no Area, Max dist, Length or
    /// Position; two crossing planes read only their angle; one alone reads
    /// nothing.
    #[test]
    fn default_planes_add_only_angles_and_distances() {
        use crate::reference::DatumPlane;
        let ctx = Context::default();
        let rows = measure(&ctx, &[Reference::Plane(DatumPlane::Top), Reference::Plane(DatumPlane::Front)]);
        let labels: Vec<&str> = rows.iter().map(|(l, _)| l.as_str()).collect();
        assert_eq!(labels, ["Perp planes angle"]);
        assert!(measure(&ctx, &[Reference::Plane(DatumPlane::Top)]).is_empty());
    }

    /// Live measure-matrix s-arc#10: a sketch arc and a circle 20 above it are nearest on their centres' line.
    #[test]
    fn min_dist_between_an_arc_and_a_circle_lies_on_their_centres_line() {
        let arc = [k::Segment2d::Arc { center: glam::DVec2::new(0.065, -0.07), radius: 0.012, start_angle: 0.0, end_angle: std::f64::consts::FRAC_PI_2 }];
        let arc = k::make_edge_2d(&k::Plane::xy(), &arc[0]).unwrap();
        let rim = k::make_circle(DVec3::new(0.08, -0.015, 0.02), DVec3::Z, 0.01).unwrap();
        let (dx, dy) = measure_shapes(&[vec![arc], vec![rim]]).into_iter().find_map(|(l, m)| match m {
            Measurement::Distance { dx, dy, .. } if l == "Min dist" => Some((dx, dy)), _ => None,
        }).expect("a Min dist row");
        let u = glam::DVec2::new(0.015, 0.055);
        let gap = u.length() - 0.022;
        let u = u.normalize();
        assert!((dx - gap * u.x).abs() < 1e-7 && (dy - gap * u.y).abs() < 1e-7, "({dx}, {dy})");
    }

    /// Live sp154c-tangent-arcs s41: two arcs sharing an end list Center, Min, Max dist; apart, Center, Max, Min (cc153).
    #[test]
    fn touching_arcs_list_min_dist_before_max_dist() {
        use std::f64::consts::PI;
        let arc = |cx: f64, a0: f64| {
            let seg = k::Segment2d::Arc { center: glam::DVec2::new(cx, 0.0), radius: 0.01, start_angle: a0, end_angle: a0 + PI };
            k::make_edge_2d(&k::Plane::xy(), &seg).unwrap()
        };
        let order = |cx: f64| -> Vec<String> {
            measure_shapes(&[vec![arc(0.0, 0.0)], vec![arc(cx, PI)]]).into_iter().map(|(l, _)| l).filter(|l| l.ends_with(" dist")).collect()
        };
        assert_eq!(order(0.02), ["Center dist", "Min dist", "Max dist"], "sharing (0.01, 0)");
        assert_eq!(order(0.02 + 3e-8), ["Center dist", "Min dist", "Max dist"], "joined as a solved sketch's ends are");
        assert_eq!(order(0.02 + 4e-7), ["Center dist", "Min dist", "Max dist"], "joined as after a drag (s43), read 0.000 mm");
        assert_eq!(order(0.03), ["Center dist", "Max dist", "Min dist"], "apart");
    }

    /// Live measure-matrix top#2: the Top plane and a plane 10 above it read Parallel dist and Max dist (no Min dist).
    #[test]
    fn two_parallel_planes_read_their_distance_as_max_dist() {
        use crate::display::PlaneFrame;
        use crate::reference::DatumPlane;
        let plane1 = Reference::FeaturePlane(FeatureId(2));
        let frame = PlaneFrame { origin: DVec3::new(0.0, 0.0, 0.01), ..PlaneFrame::TOP };
        let entity = super::super::context::PlaneEntity { reference: plane1.clone(), name: "Plane 1".into(), frame, half_width: 0.05, half_height: 0.05 };
        let ctx = Context { planes: vec![entity], ..Default::default() };
        let rows = measure(&ctx, &[Reference::Plane(DatumPlane::Top), plane1]);
        let labels: Vec<&str> = rows.iter().map(|(l, _)| l.as_str()).collect();
        assert_eq!(labels, ["Parallel dist", "Max dist"]);
        assert!(matches!(rows[1].1, Measurement::Distance { distance, .. } if (distance - 0.01).abs() < 1e-9));
    }

    /// qa5 AN1: a vertex or an edge with a default plane measures their
    /// distance (the plane is unbounded).
    #[test]
    fn vertex_and_edge_with_a_default_plane() {
        let ctx = Context::default();
        let top = resolve_shapes(&ctx, &Reference::Plane(crate::reference::DatumPlane::Top));
        assert_eq!(top.len(), 1);
        let v = k::make_vertex(DVec3::new(0.3, -0.2, 0.05)).unwrap();
        let rows = measure_shapes(&[vec![v], top.clone()]);
        assert!(!rows.is_empty(), "a result row");
        let e = k::make_line(DVec3::new(0.0, 0.0, 0.02), DVec3::new(0.1, 0.0, 0.02)).unwrap();
        assert!(!measure_shapes(&[vec![e], top]).is_empty());
    }

    /// qa5 AN1 through `measure` (the readout and the Measure panel): live
    /// (ui 10-23 a, case c) the Top plane with a vertical edge of a 40×20×10
    /// block standing on it reads exactly "Perp line and plane angle 90°",
    /// "Curvature deviation 0 %", "Min dist 0", "Length 10" (the edge's
    /// own). A vertex, an edge midpoint and a circle read their distance.
    #[test]
    fn edge_vertex_midpoint_and_circle_with_the_top_plane() {
        use crate::reference::{DatumPlane, Inference};
        let shape = k::make_box(&k::Plane::xy(), 0.04, 0.02, 0.01).unwrap();
        let block = body(0, shape.clone());
        let ctx = Context { bodies: vec![block.clone()].into(), ..Default::default() };
        let top = Reference::Plane(DatumPlane::Top);
        let edge = |pred: &dyn Fn(&Shape) -> bool| -> Reference {
            let i = (0..block.edges.len()).find(|&i| pred(&shape.sub_shape(ShapeType::Edge, i).unwrap())).unwrap();
            Reference::Edge((*block.edges[i]).clone())
        };
        let vertical = edge(&|e| matches!(e.edge_curve(), Ok(k::Curve::Line { direction, .. }) if direction.z.abs() > 0.9));
        let rows = measure(&ctx, &[vertical.clone(), top.clone()]);
        let labels: Vec<&str> = rows.iter().map(|(l, _)| l.as_str()).collect();
        assert_eq!(labels, ["Perp line and plane angle", "Curvature deviation", "Min dist", "Length"]);
        assert!(matches!(rows[0].1, Measurement::Angle(t) if (t - std::f64::consts::FRAC_PI_2).abs() < 1e-9));
        assert!(matches!(rows[2].1, Measurement::Distance { distance, .. } if distance.abs() < 1e-9));
        assert!(matches!(rows[3].1, Measurement::Length(l) if (l - 0.01).abs() < 1e-9));
        let min_dist = |rows: &[(String, Measurement)]| rows.iter().find_map(|(l, m)| match m {
            Measurement::Distance { distance, .. } if l == "Min dist" => Some(*distance),
            _ => None,
        });
        // The block's top corner (z = 10 mm).
        let vi = (0..block.vertices.len()).find(|&i| shape.sub_shape(ShapeType::Vertex, i).unwrap().vertex_point().unwrap().z > 0.005).unwrap();
        let vertex = Reference::Vertex((*block.vertices[vi]).clone());
        let d = min_dist(&measure(&ctx, &[vertex.clone(), top.clone()])).expect("vertex + Top: a Min dist");
        assert!((d - 0.01).abs() < 1e-9, "{d}");
        // The midpoint of the vertical edge (5 mm up).
        let mid = Reference::Implicit { on: Box::new(vertical), inference: Inference::Midpoint };
        let d = min_dist(&measure(&ctx, &[mid.clone(), top.clone()])).expect("midpoint + Top: a Min dist");
        assert!((d - 0.005).abs() < 1e-9, "{d}");
        // Live msp372-order-swap s7, s12: a vertex and an edge's point read from the vertex to the point in either order.
        let dz = |rows: &[(String, Measurement)]| rows.iter().find_map(|(l, m)| match m {
            Measurement::Distance { dz, .. } if l == "Min dist" => Some(*dz),
            _ => None,
        });
        // Two points: the vector itself, from the corner (z = 10 mm) down to the midpoint (5 mm).
        let towards = -0.005;
        for picks in [[vertex.clone(), mid.clone()], [mid, vertex]] {
            let dz = dz(&measure(&ctx, &picks)).expect("vertex + midpoint: a Min dist");
            assert!((dz - towards).abs() < 1e-9, "{dz} vs {towards}");
        }
        // A circle 3 mm above the Top plane.
        let circle = k::make_circle(DVec3::new(0.0, 0.0, 0.003), DVec3::Z, 0.002).unwrap();
        let ctx = Context { bodies: vec![body(1, circle.clone())].into(), ..Default::default() };
        let c = Reference::Edge((*ctx.bodies[0].edges[0]).clone());
        let rows = measure(&ctx, &[c, top.clone()]);
        let d = min_dist(&rows).expect("circle + Top: a Min dist");
        assert!((d - 0.003).abs() < 1e-9, "{d}");
        // Live measure-matrix circle#11, top#9: the panel's apart, Min dist · Center dist · Length; lying on Top, Face
        // tangent angle · Curvature deviation · Center dist · Min dist · Length; their quick lines without the Length
        // and Curvature deviation (parity-open-1120 ms3).
        let labels = |rows: &[(String, Measurement)]| rows.iter().map(|(l, _)| l.clone()).collect::<Vec<_>>();
        assert_eq!(labels(&rows), ["Min dist", "Center dist", "Length"]);
        assert_eq!(labels(&quick_line(&rows, 2)), ["Min dist", "Center dist"]);
        let lying = k::make_circle(DVec3::ZERO, DVec3::Z, 0.005).unwrap();
        let ctx = Context { bodies: vec![body(1, lying)].into(), ..Default::default() };
        let c = Reference::Edge((*ctx.bodies[0].edges[0]).clone());
        let rows = measure(&ctx, &[c, top]);
        assert_eq!(labels(&rows), ["Face tangent angle", "Curvature deviation", "Center dist", "Min dist", "Length"]);
        assert_eq!(labels(&quick_line(&rows, 2)), ["Face tangent angle", "Center dist", "Min dist"]);
    }

    /// Live "psb measure" (5a): a vertical edge 10 mm below a perpendicular face it doesn't meet reads "Perp line and
    /// plane angle", Min dist, Area, Max dist, Length: no Curvature deviation (that row only where they meet, AN1 c).
    #[test]
    fn a_perpendicular_edge_apart_from_the_face_has_no_curvature_deviation() {
        let lower = k::make_box(&k::Plane::xy(), 0.04, 0.02, 0.01).unwrap();
        let upper = k::make_box(&k::Plane::new(DVec3::new(0.0, 0.0, 0.02), DVec3::Z, DVec3::X), 0.04, 0.02, 0.01).unwrap();
        let edge = lower.edges().into_iter().find(|e| matches!(e.edge_curve(), Ok(k::Curve::Line { direction, .. }) if direction.z.abs() > 0.9)).unwrap();
        // The upper box's bottom face: its lowest horizontal one.
        let z = |f: &Shape| match f.face_surface() {
            Ok(k::Surface::Plane(p)) if p.normal.normalize().z.abs() > 0.9 => Some(p.origin.z),
            _ => None,
        };
        let face = upper.faces().into_iter().filter(|f| z(f).is_some()).min_by(|a, b| z(a).unwrap().total_cmp(&z(b).unwrap())).unwrap();
        let rows = measure_shapes(&[vec![edge], vec![face]]);
        let labels: Vec<&str> = rows.iter().map(|(l, _)| l.as_str()).collect();
        assert_eq!(labels, ["Perp line and plane angle", "Min dist", "Area", "Max dist", "Length"]);
    }

    /// qa4 round 4 S3-a: a surface body has no mass properties (ours gave a
    /// "volume" for an open loft); with a part beside it only the part counts.
    #[test]
    fn surfaces_have_no_mass_properties() {
        let face = k::make_box(&k::Plane::xy(), 2.0, 4.0, 6.0).unwrap().faces()[0].clone();
        let surf = Arc::new(super::super::context::Body::new(BodyId { feature: FeatureId(2), index: 0 }, "Surface 1".into(), crate::display::BodyKind::Surface, face, Vec::new(), 0, FeatureId(2)));
        let ctx = Context { bodies: vec![surf.clone()].into(), ..Default::default() };
        assert!(mass_properties(&ctx, &[], &|_| None).is_none());
        assert!(mass_properties(&ctx, std::slice::from_ref(&surf.id), &|_| None).is_none());
        let solid = body(0, k::make_box(&k::Plane::xy(), 2.0, 4.0, 6.0).unwrap());
        let ctx = Context { bodies: vec![surf, solid].into(), ..Default::default() };
        assert!((mass_properties(&ctx, &[], &|_| None).unwrap().volume - 48.0).abs() < 1e-9);
    }

    #[test]
    fn empty_selection_measures_nothing() {
        assert!(measure_shapes(&[]).is_empty());
        assert!(measure_shapes(&[Vec::new(), Vec::new()]).is_empty());
    }

    /// Live part-studio/81: two perpendicular faces read "Perp planes
    /// angle: 90.000 deg" (not the total area); opposite faces read the
    /// parallel distance; one face its area.
    #[test]
    fn readout_rules_for_face_pairs() {
        let b = k::make_box(&k::Plane::xy(), 2.0, 4.0, 6.0).unwrap();
        let faces = b.faces();
        let normal = |s: &Shape| match s.face_surface() {
            Ok(k::Surface::Plane(p)) => p.normal.normalize(),
            _ => DVec3::ZERO,
        };
        let x: Vec<&Shape> = faces.iter().filter(|f| normal(f).x.abs() > 0.9).collect();
        let z = faces.iter().find(|f| normal(f).z.abs() > 0.9).unwrap();
        let perp = measure_shapes(&[vec![x[0].clone()], vec![z.clone()]]);
        assert_eq!(perp[0].0, "Perp planes angle");
        assert!(matches!(perp[0].1, Measurement::Angle(t) if (t - std::f64::consts::FRAC_PI_2).abs() < 1e-9));
        assert!(perp.iter().any(|(l, _)| l == "Area") && perp.iter().any(|(l, _)| l == "Min dist"));
        let par = measure_shapes(&[vec![x[0].clone()], vec![x[1].clone()]]);
        assert_eq!(par[0].0, "Parallel dist");
        assert!(matches!(par[0].1, Measurement::Distance { distance, .. } if (distance - 2.0).abs() < 1e-9));
        // Panel order (live): Parallel dist | Area | Min dist | Max dist.
        let labels: Vec<&str> = par.iter().map(|(l, _)| l.as_str()).collect();
        assert_eq!(labels, ["Parallel dist", "Area", "Min dist", "Max dist"]);
        assert!(matches!(par[3].1, Measurement::Distance { distance, .. } if (distance - (2.0f64 * 2.0 + 4.0 * 4.0 + 6.0 * 6.0).sqrt()).abs() < 1e-6));
        // The status bar shows the first row only (the Area total is secondary).
        assert_eq!(quick_line(&par, 2).len(), 1);
        // Three edges: only their total length, and nothing in the status bar.
        let edges = z.edges();
        let three = measure_shapes(&[vec![edges[0].clone()], vec![edges[1].clone()], vec![edges[2].clone()]]);
        assert_eq!(three.len(), 1);
        assert_eq!(three[0].0, "Length");
        assert!(quick_line(&three, 3).is_empty());
        // Nor with faces among them (the pair rows don't reach the status bar).
        assert!(quick_line(&par, 3).is_empty());
        // An edge of the top face against a side face it is parallel to.
        let top_edge = z.edges().into_iter().find(|e| matches!(e.edge_curve(), Ok(k::Curve::Line { direction, .. }) if direction.x.abs() < 1e-9)).unwrap();
        let edge_par = measure_shapes(&[vec![top_edge], vec![x[0].clone()]]);
        assert_eq!(edge_par[0].0, "Parallel dist");
        let single = measure_shapes(&[vec![z.clone()]]);
        assert_eq!(single[0].0, "Area");
    }

    /// Live: two Ø8 holes 30 apart read "Parallel axes dist: 30.000 mm  Min
    /// dist: 22.000 mm  Max dist: …" on one line; one hole "Diameter" first,
    /// "Radius" last.
    #[test]
    fn cylinders_measure_axes_and_join_distances_on_the_line() {
        let holes = |x: f64| k::make_cylinder(&k::Plane::new(DVec3::new(x, 0.0, 0.0), DVec3::Z, DVec3::X), 0.004, 0.02, std::f64::consts::TAU).unwrap();
        let wall = |s: &Shape| s.faces().into_iter().find(|f| matches!(f.face_surface(), Ok(k::Surface::Cylinder { .. }))).unwrap();
        let (a, b) = (wall(&holes(0.0)), wall(&holes(0.03)));
        let rows = measure_shapes(&[vec![a.clone()], vec![b]]);
        let labels: Vec<&str> = rows.iter().map(|(l, _)| l.as_str()).collect();
        assert_eq!(labels, ["Parallel axes dist", "Area", "Min dist", "Max dist"]);
        assert!(matches!(rows[0].1, Measurement::Distance { distance, .. } if (distance - 0.03).abs() < 1e-9));
        assert!(matches!(rows[2].1, Measurement::Distance { distance, .. } if (distance - 0.022).abs() < 1e-9));
        let line: Vec<String> = quick_line(&rows, 2).into_iter().map(|(l, _)| l).collect();
        assert_eq!(line, ["Parallel axes dist", "Min dist", "Max dist"]);
        // Two circles (live measure-matrix arc#1): the rows' own order, Center dist first.
        let d = |x: f64| Measurement::Distance { distance: x, a: DVec3::ZERO, b: DVec3::X * x, dx: x, dy: 0.0, dz: 0.0 };
        let circles = [("Center dist".to_string(), d(1.0)), ("Max dist".to_string(), d(3.0)), ("Min dist".to_string(), d(2.0)), ("Length".to_string(), Measurement::Length(1.0))];
        let line: Vec<String> = quick_line(&circles, 2).into_iter().map(|(l, _)| l).collect();
        assert_eq!(line, ["Center dist", "Max dist", "Min dist"]);
        let one = measure_shapes(&[vec![a]]);
        let labels: Vec<&str> = one.iter().map(|(l, _)| l.as_str()).collect();
        assert_eq!(labels, ["Diameter", "Area", "Radius"]);
        // A quarter cylinder (a sheet metal bend face) reads its Radius (live 1622 b-9).
        let quarter = k::make_cylinder(&k::Plane::new(DVec3::ZERO, DVec3::Z, DVec3::X), 0.002, 0.02, std::f64::consts::FRAC_PI_2).unwrap();
        let rows = measure_shapes(&[vec![wall(&quarter)]]);
        let labels: Vec<&str> = rows.iter().map(|(l, _)| l.as_str()).collect();
        assert!(labels == ["Radius", "Area"] && matches!(rows[0].1, Measurement::Radius(r) if (r - 0.002).abs() < 1e-12), "{labels:?}");
    }

    /// Live 1709 (11-02): a 40 x 30 x 20 block and a Ø16 cylinder 25 tall standing 30 off its right face and 15
    /// behind its front.
    #[test]
    fn ellipses_spheres_and_three_picks_measure_as_live() {
        let labels = |r: &[(String, Measurement)]| r.iter().map(|(l, _)| l.clone()).collect::<Vec<_>>();
        let value = |r: &[(String, Measurement)], l: &str| r.iter().find_map(|(n, m)| match m { Measurement::Length(v) | Measurement::Radius(v) if n == l => Some(*v), _ => None }).unwrap();
        // Live measure-matrix ellipse#0, #2: a 12 x 6 ellipse, alone and with the face it bounds.
        let seg = k::Segment2d::Ellipse { center: glam::DVec2::new(0.33, -0.01), major_radius: 0.012, minor_radius: 0.006, rotation: 0.0 };
        let face = k::make_face_2d(&k::Plane::xy(), &[seg], &[]).unwrap();
        let rim = face.edges().remove(0);
        let r = measure_shapes(&[vec![rim.clone()]]);
        assert_eq!(labels(&r), ["Min radius", "Ellipse center", "Min rad pt", "Max radius", "Ellipse center", "Max rad pt", "Length"]);
        assert!((value(&r, "Length") - 0.058131).abs() < 1e-6, "{}", value(&r, "Length"));
        assert!((value(&r, "Min radius") - 0.006).abs() < 1e-12);
        let r = measure_shapes(&[vec![rim.clone()], vec![face.clone()]]);
        assert_eq!(labels(&r), ["Face tangent angle", "Curvature deviation", "Area", "Max dist", "Min dist", "Length"]);
        // Live sphere#0, vertex#10: a sphere alone, and a point with it.
        let sphere = k::make_sphere(&k::Plane::xy(), 0.01, std::f64::consts::TAU).unwrap();
        let ball = sphere.faces().into_iter().find(|f| matches!(f.face_surface(), Ok(k::Surface::Sphere { .. }))).unwrap();
        assert_eq!(labels(&measure_shapes(&[vec![ball.clone()]])), ["Radius", "Area", "Diameter", "Center"]);
        // Live2 sphere-readout-1210 B: a 180° revolve's hemisphere reads its Diameter first.
        let half = k::make_sphere(&k::Plane::xy(), 0.008, std::f64::consts::PI).unwrap();
        let dome = half.faces().into_iter().find(|f| matches!(f.face_surface(), Ok(k::Surface::Sphere { .. }))).unwrap();
        assert_eq!(labels(&measure_shapes(&[vec![dome]]))[0], "Diameter");
        let point = k::make_vertex(DVec3::new(0.05, 0.0, 0.0)).unwrap();
        assert_eq!(labels(&measure_shapes(&[vec![point.clone()], vec![ball.clone()]])), ["Min dist", "Area", "Center dist", "Max dist"]);
        // Live ellipse#2: the farthest point just past the ellipse's seam (its +X end) is found across it.
        let off = k::make_vertex(DVec3::new(0.30, -0.008, 0.0)).unwrap();
        let r = measure_shapes(&[vec![off], vec![rim.clone()]]);
        let max = r.iter().find_map(|(n, m)| match m { Measurement::Distance { distance, .. } if n == "Max dist" => Some(*distance), _ => None }).unwrap();
        let exact = (0..200_000).map(|i| {
            let t = std::f64::consts::TAU * i as f64 / 200_000.0;
            DVec3::new(0.33 + 0.012 * t.cos(), -0.01 + 0.006 * t.sin(), 0.0).distance(DVec3::new(0.30, -0.008, 0.0))
        }).fold(0.0, f64::max);
        assert!((max - exact).abs() < 1e-9, "{max} vs {exact}");
        // Live s-point#4: a point and a full circle, Max dist across the centre exactly.
        let circle = k::make_circle(DVec3::new(0.08, 0.0, 0.0), DVec3::Z, 0.006).unwrap();
        let r = measure_shapes(&[vec![point.clone()], vec![circle]]);
        let max = r.iter().find_map(|(n, m)| match m { Measurement::Distance { distance, .. } if n == "Max dist" => Some(*distance), _ => None }).unwrap();
        assert!((max - 0.036).abs() < 1e-12, "{max}");
        // Live cylinder#19, vertex#24, #25: three picks list only their totals.
        assert_eq!(labels(&measure_shapes(&[vec![point.clone()], vec![rim], vec![face]])), ["Area", "Length"]);
        assert!(measure_shapes(&[vec![point.clone()], vec![point.clone()], vec![point]]).is_empty());
    }

    #[test]
    fn a_block_and_a_standing_cylinder_measure_as_live() {
        let block = k::make_box(&k::Plane::xy(), 0.04, 0.03, 0.02).unwrap();
        let cyl = k::make_cylinder(&k::Plane::new(DVec3::new(0.07, 0.015, 0.0), DVec3::Z, DVec3::X), 0.008, 0.025, std::f64::consts::TAU).unwrap();
        let plane_at = |s: &Shape, n: DVec3, at: f64| s.faces().into_iter().find(|f| matches!(f.face_surface(), Ok(k::Surface::Plane(p)) if p.normal.normalize().dot(n).abs() > 0.99 && (p.origin.dot(n).abs() - at).abs() < 1e-9)).unwrap();
        let (top, front) = (plane_at(&block, DVec3::Z, 0.02), plane_at(&block, DVec3::Y, 0.0));
        let cyl_top = plane_at(&cyl, DVec3::Z, 0.025);
        let wall = cyl.faces().into_iter().find(|f| matches!(f.face_surface(), Ok(k::Surface::Cylinder { .. }))).unwrap();
        let rim = cyl.edges().into_iter().find(|e| matches!(e.edge_curve(), Ok(k::Curve::Circle { center, .. }) if center.z > 0.02)).unwrap();
        let edge = top.edges().into_iter().find(|e| matches!(e.edge_curve(), Ok(k::Curve::Line { origin, direction }) if direction.x.abs() > 0.9 && origin.y.abs() < 1e-9)).unwrap();
        let corner = block.vertices().into_iter().find(|v| v.vertex_point().is_ok_and(|p| p.distance(DVec3::new(0.0, 0.0, 0.02)) < 1e-9)).unwrap();
        let rows = |a: &Shape, b: &Shape| measure_shapes(&[vec![a.clone()], vec![b.clone()]]);
        let labels = |r: &[(String, Measurement)]| r.iter().map(|(l, _)| l.clone()).collect::<Vec<_>>();
        let dist = |r: &[(String, Measurement)], l: &str| r.iter().find_map(|(n, m)| match m { Measurement::Distance { distance, .. } if n == l => Some(*distance), _ => None }).unwrap();
        let r = rows(&top, &wall);
        assert_eq!(labels(&r), ["Perp axes angle", "Area", "Max dist", "Min dist"]);
        assert!((dist(&r, "Min dist") - 0.022).abs() < 1e-7);
        let r = rows(&top, &rim);
        assert_eq!(labels(&r), ["Min dist", "Max dist", "Area", "Center dist", "Length"]);
        assert!((dist(&r, "Center dist") - 0.005).abs() < 1e-9 && (dist(&r, "Min dist") - 0.022561).abs() < 1e-6);
        let r = rows(&cyl_top, &rim);
        assert_eq!(labels(&r), ["Face tangent angle", "Curvature deviation", "Area", "Center dist", "Max dist", "Min dist", "Length"]);
        assert!((dist(&r, "Max dist") - 0.016).abs() < 1e-7, "{}", dist(&r, "Max dist"));
        let r = rows(&wall, &rim);
        assert_eq!(labels(&r), ["Face tangent angle", "Curvature deviation", "Area", "Center axes dist", "Max dist", "Min dist", "Length"]);
        let r = rows(&front, &wall);
        assert_eq!(labels(&r), ["Min dist", "Area", "Center axes dist", "Max dist"]);
        assert!((dist(&r, "Center axes dist") - 0.015).abs() < 1e-9 && (dist(&r, "Min dist") - 0.025541).abs() < 1e-6);
        let r = rows(&corner, &wall);
        assert_eq!(labels(&r), ["Min dist", "Area", "Center axes dist", "Max dist"]);
        assert!((dist(&r, "Center axes dist") - 0.071589).abs() < 1e-6 && (dist(&r, "Min dist") - 0.063589).abs() < 1e-6);
        let r = rows(&edge, &wall);
        assert_eq!(labels(&r), ["Perp axes angle", "Min dist", "Area", "Center axes dist", "Max dist", "Length"]);
        assert!((dist(&r, "Center axes dist") - 0.015).abs() < 1e-9);
        // From the axis to the edge in either pick order.
        let dy = |r: &[(String, Measurement)]| r.iter().find_map(|(l, m)| match m {
            Measurement::Distance { dy, .. } if l == "Center axes dist" => Some(*dy),
            _ => None,
        });
        assert!((dy(&r).unwrap() + 0.015).abs() < 1e-9 && (dy(&rows(&wall, &edge)).unwrap() + 0.015).abs() < 1e-9);
        // Two parallel edges' far ends tie; live's pair has the least (dz, dy, dx) (live measure-matrix s-line#1).
        let low = block.edges().into_iter().find(|e| matches!(e.edge_curve(), Ok(k::Curve::Line { origin, direction }) if direction.x.abs() > 0.9 && (origin.y - 0.03).abs() < 1e-9 && origin.z.abs() < 1e-9)).unwrap();
        let far = rows(&edge, &low).into_iter().find_map(|(l, m)| match m {
            Measurement::Distance { dx, dy, dz, .. } if l == "Max dist" => Some(DVec3::new(dx, dy, dz)),
            _ => None,
        });
        assert!(far.unwrap().distance(DVec3::new(-0.04, 0.03, -0.02)) < 1e-9, "{far:?}");
        // A point at a full circle's centre measures to the circle's start (live measure-matrix circle#14).
        let centre = k::make_vertex(DVec3::new(0.07, 0.015, 0.025)).unwrap();
        let r = rows(&centre, &rim);
        assert_eq!(labels(&r), ["Min dist", "Max dist", "Center dist", "Length"]);
        let to_rim = |l: &str| r.iter().find_map(|(n, m)| match m {
            Measurement::Distance { dx, dy, dz, .. } if n == l => Some(DVec3::new(*dx, *dy, *dz)),
            _ => None,
        });
        assert!(to_rim("Min dist").unwrap().distance(DVec3::new(0.008, 0.0, 0.0)) < 1e-9 && to_rim("Max dist") == to_rim("Min dist"));
        let r = rows(&edge, &rim);
        assert_eq!(labels(&r), ["Min dist", "Max dist", "Center dist", "Length"]);
        assert!((dist(&r, "Center dist") - 0.015811).abs() < 1e-6);
        assert!(matches!(r[3].1, Measurement::Length(l) if (l - 0.090265).abs() < 1e-6));
        let upright = block.edges().into_iter().find(|e| matches!(e.edge_curve(), Ok(k::Curve::Line { origin, direction }) if direction.z.abs() > 0.9 && origin.truncate().distance(glam::DVec2::new(0.04, 0.03)) < 1e-9)).unwrap();
        let right = plane_at(&block, DVec3::X, 0.04);
        assert_eq!(labels(&rows(&upright, &top)), ["Perp line and plane angle", "Curvature deviation", "Area", "Max dist", "Min dist", "Length"]);
        assert_eq!(labels(&rows(&upright, &right)), ["Parallel dist", "Curvature deviation", "Area", "Min dist", "Max dist", "Length"]);
        let r = rows(&upright, &front);
        assert_eq!(labels(&r), ["Parallel dist", "Max dist", "Area", "Min dist", "Length"]);
        assert!((dist(&r, "Parallel dist") - 0.03).abs() < 1e-9);
        let r = rows(&upright, &wall);
        assert_eq!(labels(&r), ["Min dist", "Max dist", "Area", "Center axes dist", "Length"]);
        assert!((dist(&r, "Center axes dist") - 0.015f64.hypot(0.03)).abs() < 1e-9);
    }

    /// Two faces' Max dist ties take live's pair: from the larger face to the smaller, the least dz, the greatest dy, the
    /// least dx (live msp372-type-swap, msp372-reclick-drop, msa436-face-face-facing, msa436-cyl-cyl).
    #[test]
    fn two_faces_max_dist_ties_take_lives_pair() {
        let mm = |x: f64, y: f64, z: f64| DVec3::new(x, y, z) * 1e-3;
        let face = |s: &Shape, c: DVec3| s.sub_shapes(ShapeType::Face).into_iter().find(|f| f.centroid().is_ok_and(|m| m.distance(c) < 1e-6)).unwrap_or_else(|| panic!("a face centred at {c}"));
        let block = |a: DVec3, b: DVec3| k::make_box_corners(a, b).unwrap();
        let cyl = |at: DVec3, r: f64, h: f64| k::make_cylinder(&k::Plane { origin: at, x_dir: DVec3::X, normal: DVec3::Z }, r, h, std::f64::consts::TAU).unwrap();
        let b1 = block(mm(0., 0., 0.), mm(40., 30., 10.));
        let b2 = block(mm(0., 0., 0.), mm(40., 40., 20.));
        let b3 = block(mm(60., 0., 0.), mm(80., 20., 10.));
        let holed = k::cut(&block(mm(-20., -20., 0.), mm(20., 20., 20.)), &cyl(mm(0., 0., 0.), 0.005, 0.02)).unwrap().shape;
        let pin = cyl(mm(60., 0., 0.), 0.005, 0.03);
        let cases = [
            ("type-swap", face(&b1, mm(20., 15., 10.)), face(&b1, mm(40., 15., 5.)), [40., 30., -10.]),
            ("reclick", face(&b1, mm(20., 15., 10.)), face(&b1, mm(20., 0., 5.)), [-40., -30., -10.]),
            ("facing", face(&b2, mm(40., 20., 10.)), face(&b3, mm(70., 10., 10.)), [40., -40., -10.]),
            ("cyl-cyl", face(&pin, mm(60., 0., 15.)), face(&holed, mm(0., 0., 20.)), [-84.851, -21.213, 20.]),
        ];
        let mut wrong = Vec::new();
        for (name, a, b, want) in cases {
            let Some((_, Measurement::Distance { dx, dy, dz, .. })) = max_row(&a, &b) else { panic!("{name}: no Max dist") };
            let got = [dx * 1e3, dy * 1e3, dz * 1e3];
            if got.iter().zip(want).any(|(g, w)| (g - w).abs() > 1e-3) {
                wrong.push(format!("{name}: {got:.3?} vs live {want:?}"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
