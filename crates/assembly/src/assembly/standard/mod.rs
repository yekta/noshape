//! Standard content parts: regeneration of a spec's Part Studio. The specs and the catalogue are in
//! `noshape_model_data::assembly::standard` (re-exported here).

pub use noshape_model_data::assembly::standard::*;
use crate::configuration::ConfigValues;
use crate::custom::{CustomFeatureProvider, DocumentScripts};
use crate::document::{Document, TabContent};
use crate::params::ParamValue;
use crate::partstudio::PartStudio;
use crate::reference::{BodyId, FeatureId};
use crate::regen::{RegenOptions, RegenResult, Regenerator};
use noshape_units::{ExprValue, UnitPrefs};
use std::sync::{Arc, LazyLock};

/// The part of a regenerated standard part (its only body).
pub fn part_body(r: &RegenResult) -> Option<BodyId> {
    match &*r.context.bodies {
        [b] => Some(b.id.clone()),
        _ => None,
    }
}

/// The built-in Feature Studio, compiled once (registers the feature types).
pub fn scripts() -> Arc<DocumentScripts> {
    static SCRIPTS: LazyLock<Arc<DocumentScripts>> = LazyLock::new(|| {
        let mut doc = Document::new();
        doc.tabs.clear();
        doc.settings.tab_order.clear();
        let source = test_source().unwrap_or_else(|| SOURCE.to_string());
        let id = doc.add_tab("Standard content", TabContent::FeatureStudio(crate::custom::FeatureStudio::new(&source)));
        if let Some(t) = doc.tab_mut(id) {
            t.id = STANDARD_TAB;
        }
        DocumentScripts::from_document(&doc)
    });
    SCRIPTS.clone()
}

/// Tests only: the script from the file `NOSHAPE_STD_FS` names, so
/// fasteners.fs can be iterated on without rebuilding.
#[cfg(test)]
fn test_source() -> Option<String> {
    std::env::var("NOSHAPE_STD_FS").ok().and_then(|p| std::fs::read_to_string(p).ok())
}

#[cfg(not(test))]
fn test_source() -> Option<String> {
    None
}

/// Regenerate a standard part (the error says why it failed).
pub fn regenerate(spec: &StandardSpec) -> Result<RegenResult, String> {
    let scripts = scripts();
    if let Some(e) = scripts.studios().find_map(|(_, _, c)| c.first_error().map(|d| d.to_string())) {
        return Err(format!("Standard content script: {e}"));
    }
    let ps = part_studio(spec).ok_or("Unknown standard content item")?;
    let provider: Arc<dyn CustomFeatureProvider> = scripts;
    let opts = RegenOptions { custom_features: Some(provider), ..Default::default() };
    let mut r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &UnitPrefs::default(), &opts);
    if component(spec).is_some_and(|c| c.name == "Eye bolt DIN 444") {
        eye_aliases(Arc::make_mut(&mut r.context));
    }
    if part_body(&r).is_none() {
        let why: Vec<String> = r.display.features.iter().filter_map(|f| f.message.clone()).collect();
        let bodies: Vec<String> = r.context.bodies.iter().map(|b| format!("{:?}", b.id)).collect();
        let notices: Vec<String> = crate::custom::run::outputs().values().flat_map(|o| o.notices.iter().map(|n| format!("{} {}: {}", n.module, n.pos, n.message))).collect();
        return Err(format!("{} was not generated: {} (bodies: {}; notices: {})", spec.part_name(), why.join("; "), bodies.join(", "), notices.join(" | ")));
    }
    Ok(r)
}

/// The faces a DIN 444 eye bolt had before 12-22 (a flat plate for its eye, on a shank that ended in the pin's hole), by
/// what stands for them now: the plate's rim and sides the ball, its underside the shank's round, the shank's end the hole.
/// Mates and drawings saved on them keep resolving.
fn eye_aliases(ctx: &mut crate::regen::context::Context) {
    use crate::naming::Name;
    use crate::reference::{Role, Source, TopoName};
    use crate::regen::context::LookupKind;
    use noshape_kernel::Surface;
    fn cap(r: &Role, start: bool) -> bool {
        if start { matches!(r, Role::CapStart(_)) } else { matches!(r, Role::CapEnd(_)) }
    }
    /// `n`, a face an operation of the script made, with that operation's role changed.
    fn with_role(n: &TopoName, f: &dyn Fn(&Role) -> Option<Role>) -> Option<TopoName> {
        let TopoName::Face { feature, role } = n else { return None };
        let role = match role {
            Role::Generated(inner) => Role::Generated(Arc::new(with_role(inner, f)?)),
            r => f(r)?,
        };
        Some(TopoName::Face { feature: *feature, role })
    }
    fn whole(n: &TopoName) -> &TopoName {
        match n {
            TopoName::Split { parent, .. } => whole(parent),
            n => n,
        }
    }
    let Some(b) = ctx.bodies.iter().next().cloned() else { return };
    let faces = b.shape.faces();
    let named = |is: &dyn Fn(&Surface, &TopoName) -> bool| faces.iter().zip(b.faces.iter()).find(|(f, n)| f.face_surface().is_ok_and(|s| is(&s, whole(n)))).map(|(_, n)| n.clone());
    let flat = |start: bool| named(&|s, n| matches!((s, n), (Surface::Plane(p), TopoName::Face { role: Role::Generated(x), .. }) if p.normal.y.abs() > 0.5 && matches!(&**x, TopoName::Face { role, .. } if cap(role, start))));
    let (Some(hole), Some(ball), Some(round), Some(chamfer), Some(end), Some(start_flat), Some(end_flat)) = (
        named(&|s, _| matches!(s, Surface::Cylinder { axis, .. } if axis.y.abs() > 0.5)),
        named(&|s, _| matches!(s, Surface::Sphere { .. })),
        named(&|s, _| matches!(s, Surface::Torus { .. })),
        named(&|s, _| matches!(s, Surface::Cone { .. })),
        named(&|s, _| matches!(s, Surface::Plane(p) if p.normal.z.abs() > 0.5)),
        flat(true),
        flat(false),
    ) else {
        return;
    };
    let round = Arc::new(whole(&round).clone());
    let mut shank: Vec<(f64, Name)> = Vec::new();
    for (f, n) in faces.iter().zip(b.faces.iter()) {
        if let (Ok(Surface::Cylinder { axis, .. }), Ok(bb)) = (f.face_surface(), f.bounding_box(false))
            && axis.z.abs() > 0.5
        {
            shank.push((bb.min.z, n.clone()));
        }
    }
    shank.sort_by(|p, q| p.0.total_cmp(&q.0));
    let (Some((_, thread)), Some((_, upper)), Some(by)) = (shank.first(), shank.last(), hole.creator()) else { return };
    // The old plate's faces, a letter each: its rim, sides, bottom (two pieces) and two flats, the hole; the shank's top
    // disc, three pieces, chamfer and end.
    let curve = |of: &Name, entity: u32| {
        with_role(whole(of), &|r| match r {
            Role::Side(Source::Sketch { sketch, segment, .. }) => Some(Role::Side(Source::Sketch { sketch: *sketch, entity, segment: *segment })),
            _ => None,
        })
    };
    let old_flat = |of: &Name| {
        let region = |s: &Option<Source>| match s {
            Some(Source::Region { sketch, .. }) => Some(Source::Region { sketch: *sketch, key: vec![0, 2, 7, 12, 18, 24] }),
            _ => None,
        };
        with_role(whole(of), &|r| match r {
            Role::CapStart(s) => region(s).map(|s| Role::CapStart(Some(s))),
            Role::CapEnd(s) => region(s).map(|s| Role::CapEnd(Some(s))),
            _ => None,
        })
    };
    let old = |face: char| -> Option<Name> {
        let piece = |n: Option<TopoName>, ordinal: u16| n.map(|n| TopoName::Split { parent: Arc::new(n), by, ordinal });
        match face {
            'h' => return Some(hole.clone()),
            'k' => return Some(chamfer.clone()),
            'd' => return Some(end.clone()),
            'o' => curve(&hole, 1),
            'l' => curve(&hole, 6),
            'r' => curve(&hole, 12),
            'b' => piece(curve(&hole, 9), 0),
            'c' => piece(curve(&hole, 9), 1),
            'S' => old_flat(&start_flat),
            'E' => old_flat(&end_flat),
            'n' => with_role(&end, &|r| matches!(r, Role::New(0)).then_some(Role::New(1))),
            'x' => piece(curve(&chamfer, 5), 0),
            'y' => piece(curve(&chamfer, 5), 1),
            _ => piece(curve(&chamfer, 5), 2),
        }
        .map(Arc::new)
    };
    let faces = [('o', &ball), ('l', &ball), ('r', &ball), ('b', &round), ('c', &round), ('S', &start_flat), ('E', &end_flat), ('n', &hole), ('x', upper), ('y', thread), ('z', upper)];
    ctx.bodies.add_aliases(faces.into_iter().filter_map(|(c, to)| Some((old(c)?, to.clone()))));
    // Its edges and corners that are none now: a flat's by an edge or corner of that flat, the others by the neck's.
    let on = |n: &TopoName, face: &Name| match n {
        TopoName::Edge { faces, .. } => faces.iter().any(|f| f.descends_from(face)),
        TopoName::Vertex { faces, .. } => faces.iter().any(|f| f.descends_from(face)),
        _ => false,
    };
    let gone = |c: &str, names: &[Name]| {
        let (a, b) = if c.contains('S') { (&start_flat, &start_flat) } else if c.contains('E') { (&end_flat, &end_flat) } else { (&round, upper) };
        names.iter().find(|n| on(n, a) && on(n, b) && !on(n, &hole)).or_else(|| names.iter().find(|n| on(n, a) && !on(n, &hole))).cloned()
    };
    const EDGES: &str = "Eb Sc hE hS hy kd ky lE lS lb lc lx lz nl nr nx nz oE oS ol or rE rS rb rc rx rz xb zc";
    const CORNERS: &str = "hE hS hy kd ky lEb lSc lxb lzc nlx nlz nrx nrz olE olS orE orS rEb rSc rxb rzc";
    let mut lost = Vec::new();
    for (kind, table, names) in [(LookupKind::Edge, EDGES, &b.edges), (LookupKind::Vertex, CORNERS, &b.vertices)] {
        for c in table.split(' ') {
            let Some(of) = c.chars().map(old).collect::<Option<Vec<Name>>>() else { continue };
            let n = if kind == LookupKind::Edge { TopoName::edge(of[0].clone(), of[1].clone(), 0) } else { TopoName::vertex(of, 0) };
            if ctx.bodies.find_untracked(kind, &n).is_empty() {
                lost.extend(gone(c, names).map(|to| (Arc::new(n), to)));
            }
        }
    }
    ctx.bodies.add_aliases(lost);
}

/// Script generating the standard parts. Every part has its mate connector
/// origin at the Part Studio origin with the head (or the part) above it.
pub const SOURCE: &str = include_str!("fasteners.fs");

/// Whether a picked entity is a planar face (the Insert closest / furthest
/// buttons want planar faces with holes in them).
pub fn planar_face(ctx: &Arc<crate::regen::context::Context>, body: Option<&BodyId>, on: &crate::reference::Reference) -> bool {
    face_surface_is(ctx, body, on, |s| matches!(s, noshape_kernel::Surface::Plane(_)))
}

/// Whether a picked entity is a cylinder's face (an assembly face's menu offers Section view… on it, as the Part Studio's).
pub fn cylinder_face(ctx: &Arc<crate::regen::context::Context>, body: Option<&BodyId>, on: &crate::reference::Reference) -> bool {
    face_surface_is(ctx, body, on, |s| matches!(s, noshape_kernel::Surface::Cylinder { .. }))
}

fn face_surface_is(ctx: &crate::regen::context::Context, body: Option<&BodyId>, on: &crate::reference::Reference, is: impl Fn(&noshape_kernel::Surface) -> bool) -> bool {
    let crate::reference::Reference::Face(n) = on else { return false };
    ctx.bodies.iter().filter(|b| body.is_none_or(|id| &b.id == id)).any(|b| {
        b.find_faces(n).first().is_some_and(|&fi| b.shape.sub_shape(noshape_kernel::ShapeType::Face, fi).ok().and_then(|f| f.face_surface().ok()).is_some_and(|s| is(&s)))
    })
}

/// A tapped Hole feature's hole at `point` (a circle of diameter `d` there): its thread ("M6x1.00") and major
/// diameter, for auto-size (live 2204).
pub fn tapped_hole(ctx: &crate::regen::context::Context, point: &super::eval::InferencePoint, d: f64) -> Option<(String, f64)> {
    ctx.holes.iter().find(|h| h.matches_circle(point.frame.origin, d / 2.0, 1e-6)).and_then(|h| Some((h.thread.clone()?, h.diameter)))
}

/// Auto-size for a picked hole: by its thread when a tapped Hole made it, else by its diameter.
pub fn auto_size_hole(c: &'static Component, ctx: &crate::regen::context::Context, point: &super::eval::InferencePoint, d: f64) -> Option<&'static str> {
    match tapped_hole(ctx, point, d) {
        Some((thread, major)) => auto_size_tapped(c, &thread, major),
        None => auto_size(c, d),
    }
}

/// Holes to fasten standard content to, from a picked entity (studio
/// coordinates): a circular edge or cylindrical face gives one hole (the
/// end whose face points most along `toward`, the viewer), a planar face
/// every circular hole in it. Each hole: its connector (center of the
/// circle, primary axis out of the face around it) and diameter.
pub fn hole_connectors(ctx: &Arc<crate::regen::context::Context>, body: Option<&BodyId>, on: &crate::reference::Reference, toward: glam::DVec3, units: &UnitPrefs) -> Vec<(super::eval::InferencePoint, f64)> {
    use crate::reference::{Inference, Reference};
    use noshape_kernel::{Curve, ShapeType, Surface};
    let Some(b) = ctx.bodies.iter().find(|b| {
        body.is_none_or(|id| &b.id == id)
            && match on {
                Reference::Face(n) => !b.find_faces(n).is_empty(),
                Reference::Edge(n) => !b.find_edges(n).is_empty(),
                _ => false,
            }
    }) else {
        return Vec::new();
    };
    let Ok(edge_faces) = b.shape.edge_faces() else { return Vec::new() };
    let surface = |fi: u32| b.shape.sub_shape(ShapeType::Face, fi as usize).ok().and_then(|f| f.face_surface().ok());
    let planar = |fi: u32| matches!(surface(fi), Some(Surface::Plane(_)));
    let circle = |ei: usize| match b.shape.sub_shape(ShapeType::Edge, ei).ok().and_then(|e| e.edge_info().ok()).map(|i| i.curve) {
        Some(Curve::Circle { radius, .. }) => Some(radius),
        _ => None,
    };
    let cylinder = |fi: u32| matches!(surface(fi), Some(Surface::Cylinder { .. }));
    let circles_of = |fi: u32| edge_faces.iter().enumerate().filter(move |(_, f)| f.contains(&fi)).map(|(e, _)| e).filter(|e| circle(*e).is_some()).collect::<Vec<_>>();
    let other = |ei: usize, fi: u32| edge_faces[ei].iter().copied().find(|f| *f != fi);
    // A hole's end at circular edge `ei` of cylinder `cyl`: the edge and the
    // planar face around it, through a fillet or chamfer ring if there is one.
    let end = |ei: usize, cyl: u32| -> Option<(usize, u32)> {
        let g = other(ei, cyl)?;
        if planar(g) {
            return Some((ei, g));
        }
        circles_of(g).into_iter().filter(|e| *e != ei).find_map(|e| other(e, g).filter(|h| planar(*h)).map(|h| (e, h)))
    };
    // The cylinder behind a ring face (fillet or chamfer around a hole).
    let ring_cylinder = |g: u32| circles_of(g).into_iter().find_map(|e| other(e, g).filter(|c| cylinder(*c)).map(|c| (e, c)));
    // (edge, planar face around it, diameter)
    let mut holes: Vec<(usize, u32, f64)> = Vec::new();
    // Planar face: every hole in it; edge or cylinder: one end of one hole.
    let mut single = true;
    let cyl_ends = |cyl: u32, holes: &mut Vec<(usize, u32, f64)>| {
        for e in circles_of(cyl) {
            if let (Some((edge, face)), Some(r)) = (end(e, cyl), circle(e)) {
                holes.push((edge, face, 2.0 * r));
            }
        }
    };
    match on {
        Reference::Edge(n) => {
            if let Some(&ei) = b.find_edges(n).first()
                && circle(ei).is_some()
            {
                let faces = &edge_faces[ei];
                if let Some(&c) = faces.iter().find(|f| cylinder(**f)) {
                    cyl_ends(c, &mut holes);
                } else if let Some((_, c)) = faces.iter().find_map(|f| ring_cylinder(*f)) {
                    cyl_ends(c, &mut holes);
                }
            }
        }
        Reference::Face(n) => {
            let Some(&fi) = b.find_faces(n).first() else { return Vec::new() };
            let fi = fi as u32;
            if cylinder(fi) {
                cyl_ends(fi, &mut holes);
            } else if planar(fi) {
                single = false;
                for e in circles_of(fi) {
                    let Some(g) = other(e, fi) else { continue };
                    let d = if cylinder(g) { circle(e) } else { ring_cylinder(g).and_then(|(ce, _)| circle(ce)) };
                    if let Some(r) = d {
                        holes.push((e, fi, 2.0 * r));
                    }
                }
            } else if let Some((_, c)) = ring_cylinder(fi) {
                cyl_ends(c, &mut holes);
            }
        }
        _ => {}
    }
    let mut out: Vec<(super::eval::InferencePoint, f64)> = Vec::new();
    for (ei, fi, d) in holes {
        let (Some(en), Some(fname)) = (b.edges.get(ei), b.faces.get(fi as usize)) else { continue };
        let reference = Reference::Implicit { on: Box::new(Reference::Edge((**en).clone())), inference: Inference::CenterRim };
        let align = Reference::Face((**fname).clone());
        if let Some(frame) = super::eval::resolve_connector_aligned(ctx, body, &reference, Some(&align), units) {
            out.push((super::eval::InferencePoint { reference, align: Some(align), frame, rim_centre_too: false }, d));
        }
    }
    if single && out.len() > 1 {
        let best = out.iter().enumerate().max_by(|a, c| a.1.0.frame.z().dot(toward).total_cmp(&c.1.0.frame.z().dot(toward))).map(|(i, _)| i).unwrap_or(0);
        out = vec![out.swap_remove(best)];
    }
    out
}

/// The apex of a countersunk head's cone below its top (z = 0), as fasteners.fs draws the cone: through the rim (dk at
/// c below the top) and the shank (d at k), or at 82 degrees from the rim (undercut and filleted forms; ASME socket
/// countersunk's from c = its rim depth). Live's connector sits there (2906: #10-24 −5.2887 mm, 2979: ISO 10642 M6
/// −6.72 mm).
fn countersunk_apex(dim: &dyn Fn(&str) -> Option<f64>, flag: &dyn Fn(&str) -> bool, d_size: f64) -> f64 {
    let (dk, k, c, d) = (dim("dk").unwrap_or(0.0), dim("k").unwrap_or(0.0), dim("c").unwrap_or(0.0), dim("d").unwrap_or(d_size));
    let t41 = 41f64.to_radians().tan();
    let ru = dim("ru").unwrap_or(0.0);
    if flag("filletAtK") && ru > 1e-9 {
        let (ca, sa) = (41f64.to_radians().cos(), 41f64.to_radians().sin());
        let rim = k + (d / 2.0 + ru - dk / 2.0 - ru / ca) * ca / sa;
        return -rim - dk / 2.0 / t41;
    }
    if flag("undercut") || flag("cskFillet") || dk - d <= 1e-12 {
        return -dk / 2.0 / t41;
    }
    -c - dk * (k - c) / (dk - d)
}

fn mm(v: f64) -> ParamValue {
    ParamValue::Expr(ExprValue::new(format!("{} mm", (v * 1e6).round() / 1e6)))
}

/// The one-feature Part Studio generating a standard part (plus its mate
/// connectors). `None` for an unknown spec.
pub fn part_studio(spec: &StandardSpec) -> Option<PartStudio> {
    let c = component(spec)?;
    let s = spec.size_row()?;
    let u = c.unit();
    let units = UnitPrefs::default();
    scripts();
    let mut ps = PartStudio::new();
    let mut f = ps.new_feature(&crate::custom::type_id(STANDARD_TAB, c.shape.feature()), &units)?;
    f.id = PART_FEATURE;
    f.name = spec.part_name();
    // The forms (integers and reals), then what the chosen options change.
    let mut form = c.form.clone();
    for p in &c.params {
        if let Some(over) = p.forms.get(spec.param(&p.label)) {
            form.extend(over.iter().map(|(k, v)| (k.clone(), *v)));
        }
    }
    for (k, v) in &form {
        f.params.set(k, ParamValue::Expr(ExprValue::new(format!("{v}"))));
    }
    if !s.dims.contains_key("d") && matches!(c.shape, Shape::Screw | Shape::Nut | Shape::Pin) {
        f.params.set("d", mm(s.d * u));
    }
    // Plain dimensions, then those of the chosen options ("sd@Head
    // type=Type I": the recess of a Type I head), which take precedence.
    for (k, v) in s.dims.iter().filter(|(k, _)| !k.contains('@')) {
        f.params.set(k, mm(v * u));
    }
    let mut chosen = s.dims.clone();
    for (k, v) in &s.dims {
        if let Some((name, cond)) = k.split_once('@')
            && let Some((param, option)) = cond.split_once('=')
            && spec.param(param) == option
        {
            f.params.set(name, mm(v * u));
            chosen.insert(name.to_string(), *v);
        }
    }
    for (k, v) in &s.counts {
        f.params.set(k, ParamValue::Expr(ExprValue::new(format!("{v}"))));
    }
    // Dimensions of the chosen length (a blind standoff's hole depth).
    if let Some(over) = spec.length.as_ref().and_then(|l| s.length_dims.get(l)) {
        for (k, v) in over {
            f.params.set(k, mm(v * u));
            chosen.insert(k.clone(), *v);
        }
    }
    // Hex sockets' drill point (live: ISO 140, inch 120 degrees; a form's
    // own angle wins: ASME socket countersunk 140).
    if c.shape == Shape::Screw && !form.contains_key("drill") {
        f.params.set("drill", ParamValue::Expr(ExprValue::new(if c.inch { "120" } else { "140" })));
    }
    if c.shape.has_length()
        && let Some(len) = spec.length.as_deref().and_then(|l| c.length_m(l))
    {
        f.params.set("l", mm(len * 1e3));
        // The chosen Thread length (where the shank face splits; live's
        // askew head bolt).
        if c.shape == Shape::Screw
            && let Some(lt) = spec.thread_length()
            && let Some(lt) = c.length_m(&lt)
        {
            f.params.set("lt", mm(lt * 1e3));
        }
    }
    ps.features.push(f);
    // Live's frames and mate connectors (2979, 17 families): screws' head top at z = 0 (a hex or square head's
    // underside), a connector under the head pointing into it (a countersunk head's at its cone's apex); set screws
    // from z = 0 up, theirs on top; nuts and washers centred, one connector on each face pointing into the part (ours
    // bottom first, connector_reference 0; a nylon insert nut only its bottom one); straight pins and rings centred,
    // theirs at the middle. Ours were built from the bearing face (nuts and washers from z = 0 up, pins down): moved
    // there by one Transform. Other shapes keep theirs (connectors_into_part).
    let dim = |k: &str| chosen.get(k).map(|v| v * u);
    let flag = |k: &str| form.get(k).is_some_and(|v| *v == 1.0);
    // (In mm, as the dimensions.)
    let len = if c.shape.has_length() { spec.length.as_deref().and_then(|l| c.length_m(l)).map(|m| m * 1e3) } else { None };
    let height = c.shape.height_key().iter().find_map(|k| dim(k)).unwrap_or(0.0);
    // (z in our build's frame, Z along +z) of each connector, and the move to live's frame (mm).
    let (dz, ends): (f64, Vec<(f64, bool)>) = match c.shape {
        _ if c.near_only.is_some() => (0.0, vec![(0.0, c.near_only == Some(false))]),
        Shape::Screw => match form.get("head").map(|h| *h as i64) {
            Some(3) => (-dim("k").unwrap_or(0.0), vec![(0.0, true)]),
            Some(4 | 5) => (0.0, vec![(countersunk_apex(&dim, &flag, s.d * u), true)]),
            Some(0) => (len.unwrap_or(0.0), vec![(0.0, true)]),
            // (DIN 444: live's by size and Type, near the top of the shank, read off its parts.)
            Some(7) => (0.0, vec![(-dim("mc").unwrap_or(0.0), true)]),
            _ => (0.0, vec![(0.0, true)]),
        },
        Shape::Nut => {
            // (A nylon insert nut, form 5: centred on its hex, w; m is its overall height.)
            let nylon = form.get("form").is_some_and(|f| *f == 5.0);
            let hex = if nylon { dim("w").unwrap_or(height) } else { height };
            (-hex / 2.0, if nylon { vec![(0.0, true)] } else { vec![(0.0, true), (height, false)] })
        }
        Shape::Washer => (-height / 2.0, vec![(0.0, true), (height, false)]),
        // Parallel, dowel, slotted and coiled pins (built from z = 0 down): centred, the connector at the middle; a
        // taper pin is centred already.
        Shape::Pin if matches!(form.get("form").map(|f| *f as i64), Some(0 | 1 | 3 | 4)) => {
            let l = len.unwrap_or(0.0);
            (l / 2.0, vec![(-l / 2.0, true)])
        }
        Shape::Pin if form.get("form").is_some_and(|f| *f == 2.0) => (0.0, vec![(0.0, true)]),
        Shape::RetainingRing => (0.0, vec![(0.0, true)]),
        Shape::ORing => (0.0, vec![(0.0, false)]),
        // Not measured in live yet (other pins, shoulder screws, standoffs, PEM parts): as they were, the first
        // connector into the part from z = 0, a part without length its top one up.
        _ if c.shape.has_length() => (0.0, vec![(0.0, false)]),
        _ => (0.0, vec![(0.0, false), (height, true)]),
    };
    if dz.abs() > 1e-12 {
        let mut t = ps.new_feature("transform", &units)?;
        t.id = FeatureId(PART_FEATURE.0 + 100);
        t.params.set("entities", ParamValue::Query(vec![crate::reference::Reference::Feature(PART_FEATURE)]));
        t.params.set("transformType", ParamValue::Enum("TRANSLATION_3D".into()));
        t.params.set("dz", mm(dz));
        ps.features.push(t);
    }
    for (i, (z, up)) in ends.into_iter().enumerate() {
        let mut m = ps.new_feature("mateConnector", &units)?;
        m.id = FeatureId(PART_FEATURE.0 + 1 + i as u64);
        m.params.set("originQuery", ParamValue::Query(vec![crate::reference::Reference::Origin]));
        m.params.set("ownerPart", ParamValue::Query(vec![crate::reference::Reference::Feature(PART_FEATURE)]));
        if !up {
            m.params.set("flipPrimary", ParamValue::Bool(true));
        }
        if (z + dz).abs() > 1e-12 {
            m.params.set("transform", ParamValue::Bool(true));
            // (Along the connector's own Z: a flipped one's points down.)
            m.params.set("translationZ", mm(if up { z + dz } else { -(z + dz) }));
        }
        ps.features.push(m);
    }
    Some(ps)
}
