//! Looking at the model: parts, their faces, edges and vertices with stable
//! ids and geometry, datums, measurements and mass properties.

use noshape_model::prelude::*;
use super::{doc_field, s, strings, studio_target, tab_field};
use crate::error::OpError;
use crate::registry::{Args, Op, OpOutput, opt, req};
use crate::{Ctx, refs};
use glam::DVec3;
use noshape_kernel::{Curve, ShapeType, Surface};
use noshape_model::reference::{BodyId, Reference};
use noshape_model::regen::context::Body;
use noshape_units::{Dim, UnitPrefs};
use serde_json::{Value, json};

pub fn ops() -> Vec<Op> {
    vec![
        Op {
            group: "query",
            verb: "parts",
            summary: "The parts, surfaces and curves of a Part Studio",
            description: "Each body with its id (`body:…`), name, kind, volume and centroid (solids), surface area, bounding box and face/edge/vertex counts; a closed composite part also its `members`, the parts it consumed, each with its own. Lengths in the workspace units (see `units`).",
            fields: vec![doc_field(), tab_field(), opt("configuration", json!({ "type": "object" }), "In this configuration: {input: option or value} by id or name (config_list); the other inputs as shown."), opt("check", json!({ "type": "boolean", "default": false }), "Also each solid's `valid`: whether it passes OCCT's shape check (closed shells, faces and edges that agree); slower.")],
            mutates: false,
            destructive: false,
            run: parts,
        },
        Op {
            group: "query",
            verb: "entities",
            summary: "Faces, edges or vertices with stable ids and their geometry, to select for features",
            description: "Lists the faces / edges / vertices of the parts (or of `part`) with an id to pass to selection parameters, the feature that made them, and geometry: faces: surface type, area, centroid, normal (planar), axis and radius (cylinders, cones...); edges: curve type, length, endpoints, midpoint, center/radius (circles); vertices: position. Filters narrow the list: `surface`/`curve` type, `normal` (planar faces whose outward normal is within 1° of it), `direction` (line edges along it, either way, or circles around it; planar faces facing along it either way, turned faces around it), `created_by` (feature id or name; also `feature`), `of` (next to every one of these entities: `{\"kind\": \"edges\", \"of\": [\"face:…\"]}` is a face's edges, two faces give their common edge), `near` (closest first: by the distance to the entity, then to its centroid; max `limit`). `at` picks several entities in one call: for each point, the closest entity that passes the filters (in the points' order). With `context: true`, the shown Assembly context's geometry instead (Modeling in context: assembly_edit_in_context); `part` is then an instance name.",
            fields: vec![
                doc_field(),
                tab_field(),
                req("kind", json!({ "type": "string", "enum": ["faces", "edges", "vertices"] }), "Which entities. A mesh part (imported STL, OBJ, …) has no edges or vertices: `vertices` lists its nodes (`meshpoint:…` ids), which a sketch can Use."),
                opt("part", s(), "Only this part (`body:…` id or part name)."),
                opt("surface", json!({ "type": "string", "enum": ["plane", "cylinder", "cone", "sphere", "torus", "bspline", "extruded", "revolved", "other"] }), "Faces: only this surface type."),
                opt("curve", json!({ "type": "string", "enum": ["line", "circle", "ellipse", "bspline", "other"] }), "Edges: only this curve type."),
                opt("normal", json!({ "type": "array", "items": { "type": "number" }, "minItems": 3, "maxItems": 3 }), "Faces: outward normal direction, e.g. [0,0,1] for faces facing +Z."),
                opt("created_by", s(), "Only entities made by this feature (id or name; `feature` is taken for it too)."),
                opt("direction", json!({ "type": "array", "items": { "type": "number" }, "minItems": 3, "maxItems": 3 }), "Edges: lines parallel to this direction (either way) or circles whose axis it is; faces: planar faces whose normal is along it (either way) or cylinders, cones... whose axis it is; within 1°. E.g. [0,0,1] for vertical edges, or for horizontal faces and vertical holes. Not for vertices."),
                opt("of", strings(), "Only those next to every one of these faces / edges / vertices (ids): a face's edges, vertices or neighbouring faces, an edge's two faces or its vertices, a vertex's edges or faces; two faces: their common edges."),
                opt("near", json!({ "type": "array", "items": { "type": ["number", "string"] }, "minItems": 3, "maxItems": 3 }), "Sort by distance from this point (workspace units)."),
                opt("at", json!({ "type": "array", "items": { "type": "array", "items": { "type": ["number", "string"] }, "minItems": 3, "maxItems": 3 }, "minItems": 1 }), "Points (workspace units): the closest entity to each, in order (replaces `near` / `limit`)."),
                opt("limit", json!({ "type": "integer", "minimum": 1 }), "At most this many results (default 200)."),
                opt("context", json!({ "type": "boolean", "default": false }), "The shown Assembly context's instances instead of the parts."),
                opt("sketches", json!({ "type": "boolean", "default": false }), "Vertices: the sketches' points too (`entity:…` ids), those a pattern copied included (live's vertices of a feature pattern's sketch copies)."),
            ],
            mutates: false,
            destructive: false,
            run: entities,
        },
        Op {
            group: "query",
            verb: "datums",
            summary: "Planes, the origin, sketches and mate connectors of a Part Studio",
            description: "Default planes (`plane:top`, `plane:front`, `plane:right`), Plane features (`fplane:…`), sketches (`sketch:…`) with their plane frames and whether they're hidden, and mate connectors (`mc:…`).",
            fields: vec![doc_field(), tab_field(), opt("configuration", json!({ "type": "object" }), "In this configuration: {input: option or value} by id or name (config_list); the other inputs as shown.")],
            mutates: false,
            destructive: false,
            run: datums,
        },
        Op {
            group: "query",
            verb: "measure",
            summary: "Measure entities (lengths, areas, radii, distances, angles)",
            description: "The Measure tool: one entity gives its length/area/radius...; two give the minimum distance (with dx, dy, dz) and the angle between them. Values in workspace units. A whole part among them gives no measurement, as Onshape (live 2463: its readout and Measure panel stay empty; measure its faces, edges or vertices, or its volume with query_mass).",
            fields: vec![doc_field(), tab_field(), req("entities", strings(), "Reference ids.")],
            mutates: false,
            destructive: false,
            run: measure,
        },
        Op {
            group: "query",
            verb: "mass_properties",
            summary: "Mass properties: volume, surface area, mass, center of mass, inertia",
            description: "Of the given parts, or all parts. Mass, center of mass and inertia need a material (or density) on every part, as in Onshape; mass overrides apply. Inertia (kg·length²) is about the center of mass, or about mate connector `reference`'s axes.",
            fields: vec![doc_field(), tab_field(), opt("parts", strings(), "Part ids (`body:…`) or names; default all."), opt("faces", strings(), "The Face tab instead: planar faces in one plane (`face:…` ids): `surface_area`, `perimeter`, `centroid`, the area moments about it (Lxx, Lxy, Lyy) and `Lzz`."), opt("reference", s(), "Mate connector id (`mc:…`) for the inertia axes."), opt("configuration", json!({ "type": "object" }), "In this configuration: {input: option or value} by id or name (config_list); the other inputs as shown."), opt("variance", json!({ "type": "boolean" }), "Show calculation variance: `variance` holds each value's ± bound (none for an overridden value).")],
            mutates: false,
            destructive: false,
            run: mass,
        },
    ]
}

/// Workspace length unit per meter.
/// Regenerate in the `configuration` the call names ({input: option},
/// ids or names; the other inputs as the Part Studio shows them), else as
/// it shows.
fn regenerate_configured(od: &mut crate::OpenDoc, tab: noshape_model::document::TabId, a: &Args) -> Result<noshape_model::regen::RegenResult, OpError> {
    let cfg = asked_config(od, tab, a)?;
    od.regenerate_unmeshed(tab, cfg.as_ref())
}

/// The `configuration` argument over the tab's current one; None: not given.
fn asked_config(od: &crate::OpenDoc, tab: noshape_model::document::TabId, a: &Args) -> Result<Option<noshape_model::configuration::ConfigValues>, OpError> {
    let Some(values) = a.object("configuration")? else { return Ok(None) };
    let units = od.doc().settings.units;
    let ps = crate::doc::studio(od.doc(), tab)?;
    let mut cfg = od.active_config.get(&tab).cloned().unwrap_or_default();
    cfg.0.extend(super::configuration::studio_values(ps, &units, values, "configuration")?.0);
    Ok(Some(cfg))
}

pub(crate) fn len_scale(u: &UnitPrefs) -> f64 {
    1.0 / u.si_factor(Dim::LENGTH)
}

pub(crate) fn units_json(u: &UnitPrefs) -> Value {
    json!({ "length": u.length.to_string(), "angle": u.angle.to_string() })
}

pub(crate) fn r6(x: f64) -> f64 {
    (x * 1e6).round() / 1e6
}

pub(crate) fn pt(p: DVec3, k: f64) -> Value {
    json!([r6(p.x * k), r6(p.y * k), r6(p.z * k)])
}

fn dir(d: DVec3) -> Value {
    json!([r6(d.x), r6(d.y), r6(d.z)])
}

/// A part by id or by the name the parts list shows (a renamed part's
/// name included).
pub(crate) fn find_part<'a>(r: &'a noshape_model::regen::RegenResult, key: &str) -> Result<&'a Body, OpError> {
    let shown = |b: &Body| r.display.bodies.iter().find(|d| d.id == b.id).map(|d| d.name.clone()).unwrap_or_else(|| b.name.clone());
    let named: Vec<_> = r.context.bodies.iter().map(|b| (shown(b), b.id.clone())).collect();
    let id = refs::pick_part(&named, key).map_err(|e| e.with_param("part"))?;
    Ok(r.context.bodies.iter().find(|b| b.id == id).expect("listed"))
}

fn parts(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = studio_target(ctx, a)?;
    let units = od.doc().settings.units;
    let k = len_scale(&units);
    let check = a.bool_or("check", false)?;
    let r = regenerate_configured(od, tab, a)?;
    let ps = crate::doc::studio(od.doc(), tab)?;
    // Each part's volume, area and box at once (each a whole-body
    // integration or distance search: ~350 ms in a row for a filleted part).
    let bodies = &r.context.bodies;
    // NOSHAPE_EDGE_TOL_TRACE: each edge off its faces by over 1e-7 m, its curve and its faces' surfaces.
    if std::env::var_os("NOSHAPE_EDGE_TOL_TRACE").is_some() {
        for b in bodies.iter().filter(|b| b.shape.max_edge_tolerance() > 1e-7) {
            let faces = b.shape.sub_shapes(noshape_kernel::ShapeType::Face);
            let ef = b.shape.edge_faces().unwrap_or_default();
            for (i, e) in b.shape.sub_shapes(noshape_kernel::ShapeType::Edge).iter().enumerate().filter(|(_, e)| e.max_edge_tolerance() > 1e-7) {
                let kind = |s: Result<noshape_kernel::Surface, _>| s.map(|s| format!("{s:?}").split([' ', '{', '(']).next().unwrap_or("").to_string()).unwrap_or_default();
                let on: Vec<String> = ef.get(i).into_iter().flatten().filter_map(|f| faces.get(*f as usize)).map(|f| kind(f.face_surface())).collect();
                let curve = e.edge_info().map(|x| format!("{:?}", x.curve).split([' ', '{', '(']).next().unwrap_or("").to_string()).unwrap_or_default();
                eprintln!("EDGETOL {} edge {i}: {:.2e} m, {curve} on {}", b.name, e.max_edge_tolerance(), on.join(" / "));
            }
        }
    }
    let volumes: Vec<std::sync::OnceLock<Option<noshape_kernel::MassProperties>>> = bodies.iter().map(|_| Default::default()).collect();
    let areas: Vec<std::sync::OnceLock<Option<f64>>> = bodies.iter().map(|_| Default::default()).collect();
    let boxes: Vec<std::sync::OnceLock<Option<noshape_kernel::BoundingBox>>> = bodies.iter().map(|_| Default::default()).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let tasks = 3 * bodies.len();
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get()).min(tasks);
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    let t = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if t >= tasks {
                        break;
                    }
                    let b = &bodies[t / 3];
                    match t % 3 {
                        0 => _ = volumes[t / 3].set(matches!(b.kind, noshape_model::display::BodyKind::Solid).then(|| noshape_kernel::mass_properties(&b.shape).ok()).flatten()),
                        1 => _ = areas[t / 3].set(b.shape.area().ok()),
                        _ => _ = boxes[t / 3].set(b.shape.bounding_box(true).ok()),
                    }
                }
            });
        }
    });
    let measures = volumes.into_iter().zip(areas).zip(boxes).map(|((v, a), bb)| (v.into_inner().flatten(), a.into_inner().flatten(), bb.into_inner().flatten()));
    // (Not construction points: live's parts lists leave them out, c2-cov-point's Point 1.)
    let out: Vec<Value> = r
        .context
        .bodies
        .iter()
        .zip(measures)
        .filter(|(b, _)| b.kind != noshape_model::display::BodyKind::Point)
        .map(|(b, (volume, area, bbox))| {
            let d = r.display.body(&b.id);
            let shown = b.shape.shown_topology().unwrap_or_default();
            let mut v = json!({
                "id": refs::body_id(&b.id),
                "name": d.map(|d| d.name.clone()).unwrap_or_else(|| b.name.clone()),
                // A Composite part is its own kind, as live's (its members are parts of their own).
                "kind": if b.composite.is_some() { "Composite".to_string() } else { format!("{:?}", b.kind) },
                // (Pieces of one face OCCT split at its surface's seam: one face.)
                "faces": (0..b.faces.len()).filter(|&i| face_pieces(b, &shown, i).first() == Some(&i)).count(),
                // Onshape's topology: no seams, no vertices on full circles.
                "edges": shown.edge_count(),
                "vertices": shown.vertices.iter().filter(|&&v| v).count(),
                "hidden": d.is_some_and(|d| d.hidden),
            });
            // As shown: its appearance, else its default part colour.
            if let Some(d) = d {
                let s = |c: f32| crate::appearance::lin_to_srgb(c);
                v["color"] = json!(format!("#{:02x}{:02x}{:02x}", s(d.color[0]), s(d.color[1]), s(d.color[2])));
            }
            if let Some(mp) = volume {
                v["volume"] = json!(r6(mp.mass * k * k * k));
                v["centroid"] = pt(mp.center, k);
            }
            if let Some(area) = area {
                v["surface_area"] = json!(r6(area * k * k));
            }
            if let Some(bb) = bbox {
                v["bounding_box"] = json!({ "min": pt(bb.min, k), "max": pt(bb.max, k) });
            }
            if check && matches!(b.kind, noshape_model::display::BodyKind::Solid) {
                v["valid"] = json!(b.shape.is_valid());
            }
            // How far its edges may lie off their faces, and their total length: what an exchange round trip may
            // move its volume and area by (docs/PARITY-SUITES.md §3).
            v["edge_tolerance"] = json!(b.shape.max_edge_tolerance() * k);
            // NOSHAPE_PARITY_VALIDITY: its BRepCheck validity and raw counts, for suite pairs (a part valid on one side
            // and not the other, or topology the shown counts hide, is a difference: DECISIONS 11-17).
            if std::env::var_os("NOSHAPE_PARITY_VALIDITY").is_some() {
                use noshape_kernel::ShapeType;
                v["check"] = json!(format!("valid {} raw {}/{}/{}", b.shape.is_valid(), b.shape.count(ShapeType::Face), b.shape.count(ShapeType::Edge), b.shape.count(ShapeType::Vertex)));
            }
            if let Ok(l) = noshape_kernel::linear_properties(&b.shape) {
                v["edge_length"] = json!(r6(l.mass * k));
            }
            // A closed composite's parts, consumed (live's Part Studio fetch lists them in its place, unnamed:
            // c2-cov2-isocline-query-tag's Composite part 1).
            if let Some(c) = b.composite.as_ref().filter(|c| c.closed) {
                v["members"] = b.shape.children().iter().zip(&c.member_names).map(|(m, name)| member_json(m, name, k)).collect();
            }
            if let Some(p) = ps.part_properties.get(&b.id) {
                if let Some(m) = &p.material {
                    v["material"] = json!(m);
                }
                if let Some(n) = &p.part_number {
                    v["part_number"] = json!(n);
                }
                for (k, x) in [("revision", &p.revision), ("description", &p.description), ("state", &p.meta.state)] {
                    if let Some(x) = x {
                        v[k] = json!(x);
                    }
                }
            }
            v
        })
        .collect();
    Ok(json!({ "units": units_json(&units), "parts": out }).into())
}

fn surface_name(s: &Surface) -> &'static str {
    match s {
        Surface::Plane(_) => "plane",
        Surface::Cylinder { .. } => "cylinder",
        Surface::Cone { .. } => "cone",
        Surface::Sphere { .. } => "sphere",
        Surface::Torus { .. } => "torus",
        Surface::BSpline { .. } | Surface::Bezier { .. } => "bspline",
        // Onshape's EXTRUDED and REVOLVED (a B-surface that is an exact
        // extrusion reports as one, as after Parasolid's import).
        Surface::Extrusion { .. } => "extruded",
        Surface::Revolution { .. } => "revolved",
        _ => "other",
    }
}

fn curve_name(c: &Curve) -> &'static str {
    match c {
        Curve::Line { .. } => "line",
        Curve::Circle { .. } => "circle",
        Curve::Ellipse { .. } => "ellipse",
        Curve::BSpline { .. } | Curve::Bezier { .. } => "bspline",
        _ => "other",
    }
}

/// The pieces of the face `i` is shown as one with ([`noshape_kernel::ShownTopology::faces_joined`], sharing its name: a
/// studio saved before names them apart), in order; `[i]` alone if none.
/// A closed composite's member: its name, kind, shown counts and measures, as a part's.
fn member_json(m: &noshape_kernel::Shape, name: &str, k: f64) -> Value {
    let shown = m.shown_topology().unwrap_or_default();
    let kind = if !m.solids().is_empty() {
        "Solid"
    } else if m.count(ShapeType::Face) > 0 {
        "Surface"
    } else {
        "Wire"
    };
    let mut v = json!({ "name": name, "kind": kind, "faces": shown.face_count(), "edges": shown.edge_count(), "vertices": shown.vertex_count() });
    if kind == "Solid"
        && let Ok(mp) = noshape_kernel::mass_properties(m)
    {
        v["volume"] = json!(r6(mp.mass * k * k * k));
        v["centroid"] = pt(mp.center, k);
    }
    if let Ok(area) = m.area() {
        v["surface_area"] = json!(r6(area * k * k));
    }
    if let Ok(bb) = m.bounding_box(true) {
        v["bounding_box"] = json!({ "min": pt(bb.min, k), "max": pt(bb.max, k) });
    }
    v
}

fn face_pieces(b: &Body, shown: &noshape_kernel::ShownTopology, i: usize) -> Vec<usize> {
    let Some(&root) = shown.faces_joined.get(i) else { return vec![i] };
    (0..b.faces.len()).filter(|&j| shown.faces_joined.get(j) == Some(&root) && std::sync::Arc::ptr_eq(&b.faces[j], &b.faces[i])).collect()
}

/// A face shown as one with other pieces: its area theirs together, its centroid theirs by area.
fn joined_face_json(b: &Body, pieces: &[usize], k: f64, v: &mut Value) -> DVec3 {
    let (mut area, mut moment) = (0.0, DVec3::ZERO);
    for &j in pieces {
        let Ok(f) = b.shape.sub_shape(ShapeType::Face, j) else { continue };
        let (c, Some(a)) = face_props(&f) else { continue };
        area += a;
        moment += c * a;
    }
    let c = if area > 0.0 { moment / area } else { DVec3::ZERO };
    v["area"] = json!(r6(area * k * k));
    v["centroid"] = pt(c, k);
    c
}

/// A face's area centroid and area, kept with the face itself (holding it keeps its identity from being reused): OCCT's
/// surface integration was a tenth of a big Part Studio's queries (asm-infento-subs' 349-feature studio, every query
/// over every face). Dropped whole past 50 000 faces.
fn face_props(f: &noshape_kernel::Shape) -> (DVec3, Option<f64>) {
    use std::collections::HashMap;
    use std::sync::{LazyLock, Mutex};
    type Props = Vec<(noshape_kernel::Shape, DVec3, Option<f64>)>;
    static CACHE: LazyLock<Mutex<(usize, HashMap<u64, Props>)>> = LazyLock::new(|| Mutex::new((0, HashMap::new())));
    let h = f.hash_code();
    if let Some(hit) = CACHE.lock().ok().and_then(|c| c.1.get(&h).and_then(|v| v.iter().find(|(s, ..)| s.is_same(f)).map(|(_, c, a)| (*c, *a)))) {
        return hit;
    }
    let (c, a) = (f.centroid().unwrap_or_default(), f.area().ok());
    if let Ok(mut cache) = CACHE.lock() {
        if cache.0 >= 50_000 {
            *cache = (0, HashMap::new());
        }
        cache.0 += 1;
        cache.1.entry(h).or_default().push((f.clone(), c, a));
    }
    (c, a)
}

fn face_json(b: &Body, i: usize, k: f64, names: &dyn Fn(Option<noshape_model::reference::FeatureId>) -> Option<String>, surface: Option<&str>) -> Option<(Value, DVec3, &'static str, Option<DVec3>)> {
    let f = b.shape.sub_shape(ShapeType::Face, i).ok()?;
    let name = b.faces.get(i)?;
    let face_surface = f.face_surface().ok();
    // (Of another kind than asked for: no more.)
    if surface.is_some_and(|want| face_surface.as_ref().map_or("other", surface_name) != want) {
        return None;
    }
    let mut v = json!({ "id": refs::to_id(&Reference::Face((**name).clone())), "part": refs::body_id(&b.id) });
    if let Some(n) = names(name.creator()) {
        v["created_by"] = json!(n);
    }
    let (c, area) = face_props(&f);
    v["centroid"] = pt(c, k);
    if let Some(a) = area {
        v["area"] = json!(r6(a * k * k));
    }
    let mut kind = "other";
    let mut normal = None;
    if let Some(s) = face_surface {
        kind = surface_name(&s);
        match s {
            Surface::Cylinder { origin, axis, radius, .. } => {
                v["axis"] = json!({ "origin": pt(origin, k), "direction": dir(axis) });
                v["radius"] = json!(r6(radius * k));
            }
            Surface::Cone { origin, axis, half_angle, .. } => {
                v["axis"] = json!({ "origin": pt(origin, k), "direction": dir(axis) });
                v["half_angle_deg"] = json!(r6(half_angle.to_degrees()));
            }
            Surface::Sphere { center, radius, .. } => {
                v["center"] = pt(center, k);
                v["radius"] = json!(r6(radius * k));
            }
            Surface::Torus { center, axis, major_radius, minor_radius } => {
                v["axis"] = json!({ "origin": pt(center, k), "direction": dir(axis) });
                v["major_radius"] = json!(r6(major_radius * k));
                v["minor_radius"] = json!(r6(minor_radius * k));
            }
            _ => {}
        }
    }
    if let Ok(Some(p)) = f.face_plane() {
        v["normal"] = dir(p.normal);
        normal = Some(p.normal);
    }
    v["surface"] = json!(kind);
    Some((v, c, kind, normal))
}

fn edge_json(b: &Body, i: usize, k: f64, names: &dyn Fn(Option<noshape_model::reference::FeatureId>) -> Option<String>) -> Option<(Value, DVec3, &'static str)> {
    let e = b.shape.sub_shape(ShapeType::Edge, i).ok()?;
    let name = b.edges.get(i)?;
    let mut v = json!({ "id": refs::to_id(&Reference::Edge((**name).clone())), "part": refs::body_id(&b.id) });
    if let Some(n) = names(name.creator()) {
        v["created_by"] = json!(n);
    }
    let info = e.edge_info().ok()?;
    let kind = curve_name(&info.curve);
    v["curve"] = json!(kind);
    v["length"] = json!(r6(info.length * k));
    v["start"] = pt(info.start, k);
    v["end"] = pt(info.end, k);
    let mid = noshape_kernel::linear_properties(&e).map(|p| p.center).unwrap_or((info.start + info.end) * 0.5);
    v["midpoint"] = pt(mid, k);
    match info.curve {
        Curve::Circle { center, axis, radius, .. } => {
            v["center"] = pt(center, k);
            v["axis"] = dir(axis);
            v["radius"] = json!(r6(radius * k));
        }
        Curve::Line { direction, .. } => v["direction"] = dir(direction),
        _ => {}
    }
    if info.closed {
        v["closed"] = json!(true);
    }
    Some((v, mid, kind))
}

/// An edge shown as one with other pieces ([`noshape_kernel::ShownTopology::joined`]): its length theirs together, its
/// ends the run's, its midpoint their centre by length (a rim across a cylinder's seam: EDGE-CENTRE-SEAM, c2-rings-loft's
/// rims crossing 0 deg were centred on their 0-60 deg piece). The midpoint, where it moved.
fn joined_json(b: &Body, i: usize, shown: &noshape_kernel::ShownTopology, k: f64, v: &mut Value) -> Option<DVec3> {
    let pieces: Vec<usize> = (0..shown.joined.len()).filter(|&j| shown.joined[j] == i).collect();
    if pieces.len() < 2 {
        return None;
    }
    let edges: Vec<noshape_kernel::Shape> = pieces.iter().filter_map(|&j| b.shape.sub_shape(ShapeType::Edge, j).ok()).collect();
    let infos: Vec<noshape_kernel::EdgeInfo> = edges.iter().filter_map(|e| e.edge_info().ok()).collect();
    v["length"] = json!(r6(infos.iter().map(|e| e.length).sum::<f64>() * k));
    // The run's ends: the end points no other piece has.
    let tol = 1e-9 * infos.iter().map(|e| e.length).sum::<f64>().max(1e-9);
    let ends: Vec<DVec3> = infos.iter().flat_map(|e| [e.start, e.end]).collect();
    let free: Vec<DVec3> = ends.iter().copied().filter(|p| ends.iter().filter(|q| q.distance(*p) <= tol).count() == 1).collect();
    if let [a, b] = free[..] {
        v["start"] = pt(a, k);
        v["end"] = pt(b, k);
    } else if free.is_empty() {
        v["closed"] = json!(true);
    }
    let props: Vec<noshape_kernel::MassProperties> = edges.iter().filter_map(|e| noshape_kernel::linear_properties(e).ok()).collect();
    let mass: f64 = props.iter().map(|p| p.mass).sum();
    if props.len() != edges.len() || mass <= 0.0 {
        return None;
    }
    let mid = props.iter().map(|p| p.center * p.mass).sum::<DVec3>() / mass;
    v["midpoint"] = pt(mid, k);
    Some(mid)
}

pub(crate) fn entities(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = studio_target(ctx, a)?;
    let units = od.doc().settings.units;
    let k = len_scale(&units);
    let kind = a.str("kind")?;
    if !["faces", "edges", "vertices"].contains(&kind) {
        return Err(OpError::param("kind", "faces, edges or vertices"));
    }
    let r = od.regenerate_unmeshed(tab, None)?;
    let ps = crate::doc::studio(od.doc(), tab)?.clone();
    let names = |f: Option<noshape_model::reference::FeatureId>| f.and_then(|f| ps.feature(f)).map(|f| f.name.clone());
    let created_by = match a.opt_str("created_by")? {
        Some(c) => Some(crate::doc::find_feature(&ps, c).map_err(|e| e.with_param("created_by"))?),
        None => None,
    };
    let context_bodies: Vec<std::sync::Arc<Body>> = if a.bool_or("context", false)? {
        let c = ps.active_context.and_then(|id| ps.contexts.iter().find(|c| c.id == id)).ok_or_else(|| OpError::param("context", "no Assembly context is shown (assembly_edit_in_context, context_show)"))?;
        c.regen_bodies()
    } else {
        Vec::new()
    };
    let bodies: Vec<&Body> = match (a.opt_str("part")?, a.bool_or("context", false)?) {
        (Some(p), true) => vec![&**context_bodies.iter().find(|b| b.name == p).ok_or_else(|| OpError::param("part", &format!("the context's instances: {}", context_bodies.iter().map(|b| b.name.as_str()).collect::<Vec<_>>().join(", "))))?],
        (None, true) => context_bodies.iter().map(|b| &**b).collect(),
        (Some(p), false) => vec![find_part(&r, p)?],
        (None, false) => r.context.bodies.iter().map(|b| &**b).collect(),
    };
    let normal = match a.opt_array("normal")? {
        Some(n) => {
            let v: Vec<f64> = n.iter().filter_map(Value::as_f64).collect();
            if v.len() != 3 {
                return Err(OpError::param("normal", "three numbers"));
            }
            Some(DVec3::new(v[0], v[1], v[2]).normalize_or_zero())
        }
        None => None,
    };
    let near = match a.opt_array("near")? {
        Some(n) => {
            let v: Vec<f64> = n.iter().map(|x| crate::ops::sketch::length_value(x, &units).map(|m| m * k)).collect::<Result<_, _>>().map_err(|e| e.with_param("near"))?;
            if v.len() != 3 {
                return Err(OpError::param("near", "three coordinates"));
            }
            Some(DVec3::new(v[0], v[1], v[2]) / k)
        }
        None => None,
    };
    let direction = match a.opt_array("direction")? {
        Some(n) => {
            let v: Vec<f64> = n.iter().filter_map(Value::as_f64).collect();
            if v.len() != 3 || DVec3::new(v[0], v[1], v[2]).length() == 0.0 {
                return Err(OpError::param("direction", "three numbers, not all 0"));
            }
            Some(DVec3::new(v[0], v[1], v[2]).normalize())
        }
        None => None,
    };
    if direction.is_some() && kind == "vertices" {
        return Err(OpError::param("direction", "filters edges (lines along it, circles around it) and faces (planar faces facing along it, cylinders and cones around it), not vertices"));
    }
    let along = |x: &Value| x.as_array().filter(|c| c.len() == 3).map(|c| DVec3::new(c[0].as_f64().unwrap_or(0.0), c[1].as_f64().unwrap_or(0.0), c[2].as_f64().unwrap_or(0.0)));
    let parallel = |d: DVec3, want: DVec3| d.length() > 0.0 && d.angle_between(want).min(d.angle_between(-want)) < 1f64.to_radians();
    let at: Option<Vec<DVec3>> = match a.opt_array("at")? {
        Some(points) => Some(
            points
                .iter()
                .map(|p| {
                    let c = p.as_array().filter(|c| c.len() == 3).ok_or_else(|| OpError::param("at", "points of three coordinates"))?;
                    let v: Vec<f64> = c.iter().map(|x| crate::ops::sketch::length_value(x, &units).map(|m| m * k)).collect::<Result<_, _>>().map_err(|e| e.with_param("at"))?;
                    Ok(DVec3::new(v[0], v[1], v[2]) / k)
                })
                .collect::<Result<_, OpError>>()?,
        ),
        None => None,
    };
    let of: Vec<Reference> = match a.opt_array("of")? {
        Some(ids) => ids
            .iter()
            .enumerate()
            .map(|(i, x)| match x.as_str().and_then(refs::parse_str) {
                Some(r @ (Reference::Face(_) | Reference::Edge(_) | Reference::Vertex(_))) => Ok(r),
                _ => Err(OpError::param(&format!("of[{i}]"), "a face, edge or vertex id (query_entities)")),
            })
            .collect::<Result<_, _>>()?,
        None => Vec::new(),
    };
    let surface = a.opt_str("surface")?;
    let curve = a.opt_str("curve")?;
    let limit = a.opt_u64("limit")?.unwrap_or(200) as usize;
    // (distance from `near`, the entity's point, its JSON, its shape for `at`)
    let mut out: Vec<Found> = Vec::new();
    let shape_of = |b: &Body, t: ShapeType, i: usize| if at.is_some() || near.is_some() { b.shape.sub_shape(t, i).ok() } else { None };
    let target = match kind {
        "faces" => ShapeType::Face,
        "edges" => ShapeType::Edge,
        _ => ShapeType::Vertex,
    };
    let mut of_found = false;
    for b in bodies {
        let next = if of.is_empty() {
            None
        } else {
            let Some(set) = next_to(b, &of, target).map_err(|e| OpError::new("kernel", e.to_string()))? else { continue };
            of_found = true;
            Some(set)
        };
        let keep = |i: usize| next.as_ref().is_none_or(|n| n.contains(&i));
        match kind {
            "faces" => {
                let shown = b.shape.shown_topology().unwrap_or_default();
                for i in 0..b.faces.len() {
                    if created_by.is_some_and(|f| b.faces[i].creator() != Some(f)) || !keep(i) {
                        continue;
                    }
                    // (Pieces shown as one face: listed once, as the first, its area theirs.)
                    let pieces = face_pieces(b, &shown, i);
                    if pieces.first() != Some(&i) {
                        continue;
                    }
                    let Some((mut v, mut c, _, n)) = face_json(b, i, k, &names, surface) else { continue };
                    if pieces.len() > 1 {
                        c = joined_face_json(b, &pieces, k, &mut v);
                    }
                    if let Some(want) = normal
                        && !n.is_some_and(|n| n.angle_between(want) < 1f64.to_radians())
                    {
                        continue;
                    }
                    // (A planar face's normal or a turned face's axis along `direction`, either way.)
                    if let Some(want) = direction
                        && !n.or_else(|| along(&v["axis"]["direction"])).is_some_and(|d| parallel(d, want))
                    {
                        continue;
                    }
                    out.push((near.map(|p| p.distance(c)).unwrap_or(0.0), c, v, shape_of(b, ShapeType::Face, i)));
                }
            }
            "edges" => {
                // Onshape's edges only (no seams or degenerated edges).
                let shown = b.shape.shown_topology().unwrap_or_default();
                for i in 0..b.edges.len() {
                    // (Pieces shown as one edge: listed once, as the first.)
                    if !shown.edges.get(i).copied().unwrap_or(true) || shown.joined.get(i).is_some_and(|&r| r != i) || !keep(i) {
                        continue;
                    }
                    if created_by.is_some_and(|f| b.edges[i].creator() != Some(f) && !edge_touches(&b.edges[i], f)) {
                        continue;
                    }
                    let Some((mut v, m, ck)) = edge_json(b, i, k, &names) else { continue };
                    let m = joined_json(b, i, &shown, k, &mut v).unwrap_or(m);
                    if curve.is_some_and(|c| c != ck) {
                        continue;
                    }
                    if let Some(want) = direction
                        && !along(&v["direction"]).or_else(|| along(&v["axis"])).is_some_and(|d| parallel(d, want))
                    {
                        continue;
                    }
                    out.push((near.map(|p| p.distance(m)).unwrap_or(0.0), m, v, shape_of(b, ShapeType::Edge, i)));
                }
            }
            "vertices" => {
                // A mesh body's nodes (it has no vertices; a sketch can Use them: live c2-hex-bookcase-derived).
                if b.shape.is_mesh() {
                    for p in noshape_model::regen::eval::mesh_nodes(&b.shape) {
                        let v = json!({ "id": refs::to_id(&Reference::mesh_point(b.id.clone(), p.to_array())), "part": refs::body_id(&b.id), "position": pt(p, k) });
                        out.push((near.map(|q| q.distance(p)).unwrap_or(0.0), p, v, None));
                    }
                    continue;
                }
                // Onshape's vertices only (none at seam ends or on full circles).
                let shown = b.shape.shown_topology().unwrap_or_default();
                for i in 0..b.vertices.len() {
                    if !shown.vertices.get(i).copied().unwrap_or(true) || !keep(i) {
                        continue;
                    }
                    let Ok(vx) = b.shape.sub_shape(ShapeType::Vertex, i) else { continue };
                    let Ok(p) = vx.vertex_point() else { continue };
                    let v = json!({ "id": refs::to_id(&Reference::Vertex((*b.vertices[i]).clone())), "part": refs::body_id(&b.id), "position": pt(p, k) });
                    out.push((near.map(|q| q.distance(p)).unwrap_or(0.0), p, v, None));
                }
            }
            _ => return Err(OpError::param("kind", "faces, edges or vertices")),
        }
    }
    if kind == "vertices" && a.bool_or("sketches", false)? && of.is_empty() && a.opt_str("part")?.is_none() {
        for sk in &r.context.sketches {
            for e in sk.sketch.entities() {
                let noshape_sketch::Geometry::Point { pos } = e.geometry else { continue };
                let p = sk.frame.to_world(pos);
                let v = json!({ "id": refs::to_id(&Reference::SketchEntity { sketch: sk.feature, entity: e.id.0 }), "sketch": sk.name, "position": pt(p, k) });
                out.push((near.map(|q| q.distance(p)).unwrap_or(0.0), p, v, None));
            }
        }
    }
    if !of.is_empty() && !of_found {
        return Err(OpError::param("of", "no part has all of these entities (ids from query_entities)"));
    }
    if let Some(points) = at {
        // The entity closest to each point; between entities it touches
        // alike (a point on an edge touches both faces), the one whose
        // centroid / midpoint is closer.
        let mut list = Vec::new();
        for p in &points {
            let probe = noshape_kernel::make_vertex(*p).map_err(|e| OpError::new("kernel", e.to_string()))?;
            let gap = |x: &Found| match &x.3 {
                Some(sh) => noshape_kernel::distance(sh, &probe).map(|d| d.distance).unwrap_or(f64::INFINITY),
                None => x.1.distance(*p),
            };
            let best = out.iter().map(|x| ((gap(x) / 1e-7).round(), x.1.distance(*p), x)).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
            list.push(best.map(|(_, _, x)| x.2.clone()).unwrap_or(Value::Null));
        }
        return Ok(json!({ "units": units_json(&units), "count": list.len(), kind: list }).into());
    }
    if let Some(p) = near {
        // Closest first by the distance to the entity itself (a point on a
        // big face is near it, wherever its centroid), then its centroid /
        // midpoint, as `at` picks.
        let probe = noshape_kernel::make_vertex(p).map_err(|e| OpError::new("kernel", e.to_string()))?;
        let gap = |x: &Found| match &x.3 {
            Some(sh) => noshape_kernel::distance(sh, &probe).map(|d| d.distance).unwrap_or(f64::INFINITY),
            None => x.1.distance(p),
        };
        let mut keyed: Vec<(f64, Found)> = out.into_iter().map(|x| ((gap(&x) / 1e-7).round(), x)).collect();
        keyed.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.0.total_cmp(&b.1.0)));
        out = keyed.into_iter().map(|(_, x)| x).collect();
    }
    let total = out.len();
    let list: Vec<Value> = out.into_iter().take(limit).map(|(_, _, v, _)| v).collect();
    Ok(json!({ "units": units_json(&units), "count": total, kind: list }).into())
}

/// The faces / edges / vertices (`target`) of `b` next to every one of
/// `of`; `None` when `b` hasn't them all.
fn next_to(b: &Body, of: &[Reference], target: ShapeType) -> Result<Option<std::collections::HashSet<usize>>, noshape_kernel::KernelError> {
    let (edge_faces, vertex_faces, vertex_edges) = (b.shape.edge_faces()?, b.shape.vertex_faces()?, b.shape.vertex_edges()?);
    let has = |list: &[u32], i: usize| list.iter().any(|&x| x as usize == i);
    let mut all: Option<std::collections::HashSet<usize>> = None;
    for r in of {
        let (own, kind) = match r {
            Reference::Face(n) => (b.find_faces(n), ShapeType::Face),
            Reference::Edge(n) => (b.find_edges(n), ShapeType::Edge),
            Reference::Vertex(n) => (b.find_vertices(n), ShapeType::Vertex),
            _ => return Ok(None),
        };
        if own.is_empty() {
            return Ok(None);
        }
        // Each of `own`'s neighbours of the target kind.
        let mut set = std::collections::HashSet::new();
        for &o in &own {
            let near: Vec<usize> = match (kind, target) {
                (ShapeType::Face, ShapeType::Edge) => (0..edge_faces.len()).filter(|&e| has(&edge_faces[e], o)).collect(),
                (ShapeType::Face, ShapeType::Vertex) => (0..vertex_faces.len()).filter(|&v| has(&vertex_faces[v], o)).collect(),
                (ShapeType::Face, _) => b.shape.adjacent_faces(o)?.into_iter().filter(|&f| f != o).collect(),
                (ShapeType::Edge, ShapeType::Face) => edge_faces.get(o).map(|f| f.iter().map(|&x| x as usize).collect()).unwrap_or_default(),
                (ShapeType::Edge, ShapeType::Vertex) => (0..vertex_edges.len()).filter(|&v| has(&vertex_edges[v], o)).collect(),
                // Edges sharing a vertex with it.
                (ShapeType::Edge, _) => vertex_edges.iter().filter(|es| has(es, o)).flat_map(|es| es.iter().map(|&x| x as usize)).filter(|&e| e != o).collect(),
                (ShapeType::Vertex, ShapeType::Face) => vertex_faces.get(o).map(|f| f.iter().map(|&x| x as usize).collect()).unwrap_or_default(),
                (ShapeType::Vertex, ShapeType::Edge) => vertex_edges.get(o).map(|e| e.iter().map(|&x| x as usize).collect()).unwrap_or_default(),
                // The other ends of its edges.
                _ => {
                    let ve = &vertex_edges;
                    ve.get(o).into_iter().flatten().flat_map(|&e| (0..ve.len()).filter(move |&v| v != o && has(&ve[v], e as usize))).collect()
                }
            };
            set.extend(near);
        }
        all = Some(match all {
            None => set,
            Some(prev) => prev.intersection(&set).copied().collect(),
        });
    }
    Ok(all)
}

/// A listed entity: (distance from `near`, its point, its JSON, its shape).
type Found = (f64, DVec3, Value, Option<noshape_kernel::Shape>);

/// An edge between faces one of which `f` created (edges of a feature).
fn edge_touches(n: &noshape_model::reference::TopoName, f: noshape_model::reference::FeatureId) -> bool {
    match n {
        noshape_model::reference::TopoName::Edge { faces, .. } => faces.iter().any(|x| x.creator() == Some(f)),
        noshape_model::reference::TopoName::Boundary { face, .. } => face.creator() == Some(f),
        _ => false,
    }
}

fn frame_json(fr: &noshape_model::display::PlaneFrame, k: f64) -> Value {
    json!({ "origin": pt(fr.origin, k), "x": dir(fr.x), "y": dir(fr.y), "normal": dir(fr.normal) })
}

fn datums(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = studio_target(ctx, a)?;
    let units = od.doc().settings.units;
    let k = len_scale(&units);
    let r = regenerate_configured(od, tab, a)?;
    let planes: Vec<Value> = r.display.planes.iter().map(|p| json!({ "id": refs::to_id(&p.reference), "name": p.name, "frame": frame_json(&p.frame, k), "hidden": p.hidden })).collect();
    let sketches: Vec<Value> = r.display.sketches.iter().map(|s| json!({ "id": refs::to_id(&Reference::Sketch(s.feature)), "feature": s.feature.to_string(), "name": s.name, "frame": frame_json(&s.frame, k), "regions": s.regions.len(), "hidden": s.hidden })).collect();
    let connectors: Vec<Value> = r.display.connectors.iter().map(|c| json!({ "id": refs::to_id(&c.reference), "name": c.name, "origin": pt(c.origin, k), "x": dir(c.x), "z": dir(c.z) })).collect();
    Ok(json!({ "units": units_json(&units), "origin": "origin", "planes": planes, "sketches": sketches, "mate_connectors": connectors }).into())
}

fn parse_refs(a: &Args, name: &str) -> Result<Vec<Reference>, OpError> {
    a.array(name)?.iter().enumerate().map(|(i, v)| refs::parse(v).map_err(|e| e.with_param(format!("{name}[{i}]")))).collect()
}

fn measure(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    use noshape_model::regen::measure::measure;
    let (od, tab) = studio_target(ctx, a)?;
    let units = od.doc().settings.units;
    let k = len_scale(&units);
    let sel = parse_refs(a, "entities")?;
    // Onshape measures no whole part (live 2463); the other entities measure without it (live measure-matrix part#4: a
    // part and a sketch arc read the arc's Radius).
    let is_part = |r: &Reference| matches!(r, Reference::Body(_));
    let note = sel.iter().any(is_part).then_some("Onshape measures no whole part: pick its faces, edges or vertices (or query_mass for its volume).");
    let sel: Vec<Reference> = sel.into_iter().filter(|r| !is_part(r)).collect();
    let out: Vec<Value> = if sel.is_empty() {
        Vec::new()
    } else {
        let r = od.regenerate_unmeshed(tab, None)?;
        measure(&r.context, &sel).into_iter().map(|(label, m)| measurement_json(label, m, k)).collect()
    };
    let mut res = json!({ "units": units_json(&units), "measurements": out });
    if let Some(n) = note {
        res["note"] = json!(n);
    }
    Ok(res.into())
}

/// A Measure tool reading in workspace units (`k`: length unit per meter).
pub(crate) fn measurement_json(label: String, m: noshape_model::regen::measure::Measurement, k: f64) -> Value {
    use noshape_model::regen::measure::Measurement;
    let v = match m {
        Measurement::Length(x) => json!({ "length": r6(x * k) }),
        Measurement::Area(x) => json!({ "area": r6(x * k * k) }),
        Measurement::Radius(x) => json!({ "radius": r6(x * k) }),
        Measurement::Diameter(x) => json!({ "diameter": r6(x * k) }),
        Measurement::Distance { distance, a, b, dx, dy, dz } => json!({ "distance": r6(distance * k), "from": pt(a, k), "to": pt(b, k), "dx": r6(dx * k), "dy": r6(dy * k), "dz": r6(dz * k) }),
        Measurement::Angle(x) => json!({ "angle_deg": r6(x.to_degrees()) }),
        Measurement::Percent(x) => json!({ "percent": r6(x) }),
        Measurement::Point(p) => json!({ "point": pt(p, k) }),
        Measurement::Volume(x) => json!({ "volume": r6(x * k * k * k) }),
    };
    json!({ "label": label, "value": v })
}

/// The Face tab's values (Mass and section properties) in the document's units.
pub(crate) fn face_section_json(f: &noshape_model::assembly::analysis::FaceSection, units: &noshape_units::UnitPrefs) -> Value {
    let k = len_scale(units);
    let k4 = k * k * k * k;
    json!({
        "units": units_json(units),
        "surface_area": r6(f.area * k * k),
        "perimeter": r6(f.perimeter * k),
        "centroid": pt(f.centroid, k),
        "area_moments": { "Lxx": r6(f.moments[0][0] * k4), "Lxy": r6(f.moments[0][1] * k4), "Lyy": r6(f.moments[1][1] * k4) },
        "Lzz": r6(f.polar * k4),
    })
}

/// The face `id` names, where it is.
fn face_shape(r: &noshape_model::regen::RegenResult, id: &Value) -> Option<(noshape_kernel::Shape, glam::DMat4)> {
    let Some(Reference::Face(name)) = refs::parse_str(id.as_str()?) else { return None };
    r.context.bodies.iter().find_map(|b| Some((b.shape.sub_shape(noshape_kernel::ShapeType::Face, *b.find_faces(&name).first()?).ok()?, glam::DMat4::IDENTITY)))
}

fn mass(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = studio_target(ctx, a)?;
    let units = od.doc().settings.units;
    let k = len_scale(&units);
    let config = asked_config(od, tab, a)?.unwrap_or(od.current_config(tab)?);
    let r = regenerate_configured(od, tab, a)?;
    let ps = &*noshape_model::configured_properties::studio_in(crate::doc::studio(od.doc(), tab)?, &config);
    let bodies: Vec<BodyId> = match a.opt_array("parts")? {
        Some(list) => list.iter().enumerate().map(|(i, v)| v.as_str().ok_or_else(|| OpError::param(&format!("parts[{i}]"), "part id or name")).and_then(|s| find_part(&r, s).map(|b| b.id.clone()).map_err(|e| e.with_param(format!("parts[{i}]"))))).collect::<Result<_, _>>()?,
        None => Vec::new(),
    };
    if let Some(list) = a.opt_array("faces")? {
        if let Some(other) = ["parts", "reference", "variance"].into_iter().find(|p| a.get(p).is_some_and(|v| !v.is_null())) {
            return Err(OpError::param(other, "give `faces` alone"));
        }
        let faces = list.iter().enumerate().map(|(i, v)| face_shape(&r, v).ok_or_else(|| OpError::param(&format!("faces[{i}]"), "a face id of this Part Studio (query_entities)"))).collect::<Result<Vec<_>, _>>()?;
        let f = noshape_model::assembly::analysis::planar_section(&faces, None).ok_or_else(|| OpError::param("faces", "Face selections are not coplanar"))?;
        return Ok(face_section_json(&f, &units).into());
    }
    let reference = match a.opt_str("reference")? {
        Some(id) => {
            let rf = refs::parse_str(id).ok_or_else(|| OpError::param("reference", "not a reference id"))?;
            Some(r.display.connectors.iter().find(|c| c.reference == rf).ok_or_else(|| OpError::param("reference", "not a mate connector of this Part Studio"))?.clone())
        }
        None => None,
    };
    let mp = crate::analysis::studio_mass_properties(&r.context, &r.display, ps, &bodies, reference.as_ref()).ok_or_else(|| OpError::invalid("nothing to measure: no solid parts"))?;
    let mut v = json!({
        "units": units_json(&units),
        "volume": r6(mp.props.volume * k * k * k),
        "surface_area": r6(mp.props.surface_area * k * k),
    });
    if let Some(m) = mp.props.mass {
        let c = mp.props.center_of_mass;
        let i = mp.props.inertia;
        let f = k * k;
        v["mass_kg"] = json!(r6(m));
        v["center_of_mass"] = pt(c, k);
        v["inertia"] = json!([[r6(i.x_axis.x * f), r6(i.y_axis.x * f), r6(i.z_axis.x * f)], [r6(i.x_axis.y * f), r6(i.y_axis.y * f), r6(i.z_axis.y * f)], [r6(i.x_axis.z * f), r6(i.y_axis.z * f), r6(i.z_axis.z * f)]]);
        v["inertia_unit"] = json!(format!("kg·{}²", units.length));
    } else {
        v["note"] = json!("Assign a material (or density) to every part to get mass, center of mass and inertia.");
    }
    if let Some(n) = &mp.reference {
        v["reference"] = json!(n);
    }
    if a.bool_or("variance", false)? {
        let density = |b: &BodyId| ps.part_properties.get(b).and_then(|p| p.density);
        if let Some(var) = noshape_model::regen::measure::mass_property_variance(&r.context, &bodies, &density) {
            let all: Vec<BodyId> = if bodies.is_empty() { r.display.bodies.iter().map(|b| b.id.clone()).collect() } else { bodies.clone() };
            let props = |b: &BodyId| ps.part_properties.get(b);
            let one = match all.as_slice() {
                [b] => props(b),
                _ => None,
            };
            let mass_over = !all.is_empty() && all.iter().all(|b| props(b).and_then(|p| p.mass_override).is_some());
            // The inertia's bound scales with an overriding mass, as the inertia.
            let computed = noshape_model::regen::measure::mass_properties(&r.context, &bodies, &density).and_then(|m| m.mass);
            let scale = match (mp.props.mass, computed) {
                (Some(a), Some(b)) if b > 0.0 => a / b,
                _ => 1.0,
            };
            let over = Overridden { mass: mass_over, center: one.is_some_and(|p| p.com_override.is_some()), inertia: one.is_some_and(|p| p.inertia_override.is_some()) };
            v["variance"] = variance_json(&var, k, over, mp.props.mass.is_some(), scale);
        }
    }
    Ok(v.into())
}

/// The values an override replaces: Show calculation variance gives them no bound.
pub(crate) struct Overridden {
    pub mass: bool,
    pub center: bool,
    pub inertia: bool,
}

/// Show calculation variance: each mass property's ± bound in workspace
/// units (kg for the mass, kg·length² for the inertia, one per entry as
/// live); the mass, centre and inertia only with a mass, none for what an
/// override replaces.
pub(crate) fn variance_json(b: &noshape_model::regen::measure::MassProperties, k: f64, over: Overridden, has_mass: bool, inertia_scale: f64) -> Value {
    let f = k * k;
    let i = b.inertia * inertia_scale;
    json!({
        "volume": b.volume * k * k * k,
        "surface_area": b.surface_area * f,
        "mass_kg": b.mass.filter(|_| has_mass && !over.mass),
        "center_of_mass": (has_mass && !over.center).then(|| json!([b.center_of_mass.x * k, b.center_of_mass.y * k, b.center_of_mass.z * k])),
        "inertia": (has_mass && !over.inertia).then(|| json!([[i.x_axis.x * f, i.y_axis.x * f, i.z_axis.x * f], [i.x_axis.y * f, i.y_axis.y * f, i.z_axis.y * f], [i.x_axis.z * f, i.y_axis.z * f, i.z_axis.z * f]])),
    })
}
