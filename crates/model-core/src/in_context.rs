//! Assembly contexts (Onshape "Modeling in context", help
//! Assembly__modeling_in_context): a Part Studio edited in the context of
//! an assembly keeps a snapshot of the other instances' geometry, placed
//! relative to the *primary instance* (the part Edit in context started
//! from). Features may reference that geometry (faces, edges, vertices of
//! the snapshot bodies); the snapshot never changes on its own ("references
//! are never lost or broken") until Update context replaces it.
//!
//! Snapshot bodies take part in regeneration only for features that
//! reference them: the regenerator appends them to the feature's context
//! and drops them again afterwards, so they are never merged, patterned or
//! listed as parts. Their topology is named from a synthetic creator
//! feature (`context_feature`), faces `Role::New(i)` in kernel order.

pub use noshape_model_data::in_context::{AssemblyContext, ContextBody};
use crate::display::BodyKind;
use crate::params::{ParamValue, ParamValues};
use crate::partstudio::PartStudio;
use crate::reference::{BodyId, FeatureId, Look, Reference, Role, TopoName};
use crate::regen::context::Body;
use noshape_kernel as k;
use std::collections::HashMap;
use std::sync::Arc;

/// Bit marking the synthetic creator features of context bodies.
const CONTEXT_BIT: u64 = 1 << 62;

/// Synthetic creator feature of body `body` of context `context`.
pub fn context_feature(context: u32, body: u32) -> FeatureId {
    FeatureId(CONTEXT_BIT | ((context as u64) << 24) | body as u64)
}

/// Whether `f` is a context body's synthetic creator.
pub fn is_context_feature(f: FeatureId) -> bool {
    f.0 & CONTEXT_BIT != 0
}

/// The context of a synthetic creator feature.
pub fn context_of(f: FeatureId) -> Option<u32> {
    is_context_feature(f).then_some(((f.0 & !CONTEXT_BIT) >> 24) as u32)
}

/// The snapshot as regeneration bodies (in scope through `noshape_model::in_context::*`).
pub trait ContextBodies {
    /// The snapshot as regeneration bodies, named from the synthetic
    /// creators. Bodies whose BREP does not read are skipped.
    fn regen_bodies(&self) -> Vec<Arc<Body>>;
}

impl ContextBodies for AssemblyContext {
    fn regen_bodies(&self) -> Vec<Arc<Body>> {
        let mut out = Vec::new();
        for (i, b) in self.parts() {
            let Ok(shape) = k::Shape::from_brep_bytes(b.brep.as_bytes()) else { continue };
            let feature = context_feature(self.id, i);
            let nf = shape.count(k::ShapeType::Face);
            let number = |f: usize| b.faces.get(f).copied().unwrap_or(f as u32);
            let faces = (0..nf).map(|f| Arc::new(TopoName::Face { feature, role: Role::New(number(f)) })).collect();
            let kind = if nf == 0 { BodyKind::Wire } else if shape.count(k::ShapeType::Solid) > 0 { BodyKind::Solid } else { BodyKind::Surface };
            out.push(Arc::new(Body::new(BodyId { feature, index: 0 }, b.instance.clone(), kind, shape, faces, 0, feature)));
        }
        out
    }
}

/// `fresh` shows the assembly of `old` as it is now: the parts and faces that were in `old` keep the numbers references
/// know them by. One that isn't there keeps its number too, and what refers to it has lost it.
pub fn keep_numbers(old: &AssemblyContext, fresh: &mut AssemblyContext) {
    let mut now: Vec<Option<ContextBody>> = std::mem::take(&mut fresh.bodies).into_iter().map(Some).collect();
    let at = |bodies: &[ContextBody], path: &[u64]| bodies.iter().filter(|b| b.path == path).count();
    for was in &old.bodies {
        // (An older version's snapshot has the part's name only: two of one name in an instance can't be told apart.)
        let alone = at(&old.bodies, &was.path) == 1 && now.iter().flatten().filter(|b| b.path == was.path).count() == 1;
        let same = |b: &ContextBody| match &was.body {
            Some(id) => b.body.as_ref() == Some(id),
            None => alone || b.part == was.part && old.bodies.iter().filter(|o| o.path == was.path && o.part == was.part).count() == 1,
        };
        let found = now.iter_mut().find(|b| b.as_ref().is_some_and(|b| b.path == was.path && same(b))).and_then(Option::take);
        fresh.bodies.push(match found {
            Some(mut b) => {
                number_faces(was, &mut b);
                b
            }
            None => ContextBody { brep: "".into(), ..was.clone() },
        });
    }
    // (A hidden part that no feature can have referred to isn't in the context.)
    fresh.bodies.extend(now.into_iter().flatten().filter(|b| !b.hidden));
}

/// The faces of `b` keep the numbers those of `was` have: by their names; by what they look like when `was` has none (an
/// older version's snapshot, or names that are made in another way since).
fn number_faces(was: &ContextBody, b: &mut ContextBody) {
    let names = std::mem::take(&mut b.face_names);
    let number = |place: usize| was.faces.get(place).copied().unwrap_or(place as u32);
    let mut known: HashMap<u64, u32> = (0..).zip(&was.face_names).map(|(n, name)| (*name, n)).collect();
    let by_name = names.iter().any(|n| known.contains_key(n));
    let (mut numbers, next) = if by_name {
        (names.iter().map(|n| known.remove(n)).collect::<Vec<_>>(), was.face_names.len() as u32)
    } else {
        let (then, now) = (looks(was), looks(b));
        let next = (0..then.len()).map(|i| number(i) + 1).max().unwrap_or(0).max(was.face_names.len() as u32);
        (same_looks(&then, &now).into_iter().map(|place| place.map(number)).collect(), next)
    };
    if numbers.len() < names.len() {
        numbers.resize(names.len(), None);
    }
    b.faces = numbers.iter().scan(next, |next, n| Some(n.unwrap_or_else(|| std::mem::replace(next, *next + 1)))).collect();
    b.face_names = was.face_names.clone();
    for (n, name) in b.faces.iter().zip(&names) {
        let n = *n as usize;
        if b.face_names.len() <= n {
            b.face_names.resize(n + 1, 0);
        }
        b.face_names[n] = *name;
    }
    if b.faces.iter().enumerate().all(|(i, n)| i as u32 == *n) {
        b.faces.clear();
    }
}

/// What can be told of a face wherever the part stands: its kind of surface, how many edges, its area.
type FaceLook = (std::mem::Discriminant<k::Surface>, usize, f64);

fn looks(b: &ContextBody) -> Vec<Option<FaceLook>> {
    let Ok(shape) = k::Shape::from_brep_bytes(b.brep.as_bytes()) else { return Vec::new() };
    let look = |f: &k::Shape| Some((std::mem::discriminant(&f.face_surface().ok()?), f.count(k::ShapeType::Edge), f.area().ok()?));
    shape.faces().iter().map(look).collect()
}

/// For each face of `now` its place in `then`: the same place while every face is still of its kind, else that of the only
/// one that looks the same. None: it can't be told.
fn same_looks(then: &[Option<FaceLook>], now: &[Option<FaceLook>]) -> Vec<Option<usize>> {
    let kind = |x: &Option<FaceLook>| x.map(|x| (x.0, x.1));
    if then.len() == now.len() && then.iter().zip(now).all(|(a, b)| a.is_some() && kind(a) == kind(b)) {
        return (0..now.len()).map(Some).collect();
    }
    let alike = |a: &Option<FaceLook>, b: &Option<FaceLook>| a.zip(*b).is_some_and(|(a, b)| (a.0, a.1) == (b.0, b.1) && (a.2 - b.2).abs() <= 1e-9 * a.2.max(b.2));
    let only = |list: &[Option<FaceLook>], x| list.iter().filter(|y| alike(y, x)).count() == 1;
    now.iter().map(|x| then.iter().position(|y| alike(y, x)).filter(|_| only(then, x) && only(now, x))).collect()
}

/// A new context's id and its default name ("Context N").
pub fn next_context(contexts: &[AssemblyContext]) -> (u32, String) {
    let id = crate::reference::short_id();
    let mut n = contexts.len() + 1;
    while contexts.iter().any(|c| c.name == format!("Context {n}")) {
        n += 1;
    }
    (id, format!("Context {n}"))
}

/// For each of a context's parts, its new place and the numbers of its faces that are others now.
pub type Places = Vec<(u32, HashMap<u32, u32>)>;

/// A part's context and place now, and the numbers of its faces that are others now.
type MovedPart = ((u32, u32), HashMap<u32, u32>);

/// Where the parts of a Part Studio's contexts went, by the numbers references knew them by.
#[derive(Default)]
pub struct MovedParts {
    /// By context and part as they were.
    parts: HashMap<(u32, u32), MovedPart>,
}

impl MovedParts {
    /// The parts of `c`, which was the context `was`; `places` are those [`number_alike`] gave.
    pub fn add(&mut self, was: u32, c: &AssemblyContext, places: Option<Places>) {
        let places = places.unwrap_or_else(|| (0..c.bodies.len() as u32).map(|p| (p, HashMap::new())).collect());
        for (part, (now, faces)) in (0..).zip(places) {
            if (was, part) != (c.id, now) || !faces.is_empty() {
                self.parts.insert((was, part), ((c.id, now), faces));
            }
        }
    }

    fn of(&self, f: FeatureId) -> Option<&MovedPart> {
        self.parts.get(&(context_of(f)?, (f.0 & 0xFF_FFFF) as u32))
    }

    fn feature(&self, f: FeatureId) -> FeatureId {
        self.of(f).map_or(f, |((context, part), _)| context_feature(*context, *part))
    }

    fn name(&self, n: &TopoName) -> Option<Arc<TopoName>> {
        let TopoName::Face { feature, role: Role::New(face) } = n else { return None };
        let (_, faces) = self.of(*feature)?;
        Some(Arc::new(TopoName::Face { feature: self.feature(*feature), role: Role::New(faces.get(face).copied().unwrap_or(*face)) }))
    }

    /// Everything in `ps` but its contexts refers to the parts where they are now.
    pub fn apply(&self, ps: &mut PartStudio) -> serde_json::Result<()> {
        if self.parts.is_empty() {
            return Ok(());
        }
        let contexts = std::mem::take(&mut ps.contexts);
        let mut v = serde_json::to_value(&*ps)?;
        self.in_value(&mut v);
        *ps = serde_json::from_value(v)?;
        ps.contexts = contexts;
        Ok(())
    }

    fn in_value(&self, v: &mut serde_json::Value) {
        use serde_json::Value;
        match v {
            Value::Number(n) => {
                if let Some(f) = n.as_u64().map(FeatureId).filter(|f| self.of(*f).is_some()) {
                    *v = self.feature(f).0.into();
                }
            }
            Value::Array(list) => list.iter_mut().for_each(|v| self.in_value(v)),
            Value::Object(fields) => {
                let name = (fields.len() == 1 && ["Face", "Split", "Edge", "Vertex", "Wire", "Boundary", "Nodes"].iter().any(|k| fields.contains_key(*k)))
                    .then(|| serde_json::from_value::<TopoName>(Value::Object(fields.clone())).ok())
                    .flatten();
                let Some(name) = name else { return fields.values_mut().for_each(|v| self.in_value(v)) };
                if let Some(now) = name.renamed_throughout(&|n| self.name(n)).and_then(|n| serde_json::to_value(n).ok()) {
                    *v = now;
                }
            }
            _ => {}
        }
    }
}

/// One numbering for the parts and faces a context has on the two sides of a merge and had in their base: `ours` keeps
/// its own. Every part of any of them has its place in all three afterwards, without a shape where it isn't. The places
/// and face numbers the parts of `base` and `theirs` got.
pub fn number_alike(base: &mut AssemblyContext, ours: &mut AssemblyContext, theirs: &mut AssemblyContext) -> [Places; 2] {
    let gone = |b: &ContextBody| ContextBody { brep: "".into(), ..b.clone() };
    let same = |a: &ContextBody, b: &ContextBody| a.path == b.path && if a.body.is_some() && b.body.is_some() { a.body == b.body } else { a.part == b.part };
    let mut all: Vec<ContextBody> = ours.bodies.clone();
    let mut place = |c: &AssemblyContext, before: Option<&Places>| -> Places {
        let mut taken = vec![false; all.len()];
        let mut places = Places::new();
        for (i, b) in c.bodies.iter().enumerate() {
            let was = before.and_then(|p| p.get(i));
            let first = was.map_or(i, |(p, _)| *p as usize);
            let found = std::iter::once(first).chain(0..taken.len()).find(|p| *p < taken.len() && !taken[*p] && same(&all[*p], b));
            let p = found.unwrap_or_else(|| {
                all.push(gone(b));
                taken.push(false);
                all.len() - 1
            });
            taken[p] = true;
            let (known, before) = (base.bodies.get(i).map_or(0, |b| b.face_names.len()), was.map(|(_, faces)| faces));
            places.push((p as u32, alike_faces(&mut all[p].face_names, &b.face_names, known, before)));
        }
        places
    };
    let of_base = place(base, None);
    let of_theirs = place(theirs, Some(&of_base));
    for (c, places) in [(base, &of_base), (theirs, &of_theirs)] {
        let mut bodies: Vec<ContextBody> = all.iter().map(gone).collect();
        for (mut b, (p, faces)) in std::mem::take(&mut c.bodies).into_iter().zip(places) {
            if !faces.is_empty() {
                let numbers = if b.faces.is_empty() { (0..b.face_names.len() as u32).collect() } else { b.faces };
                b.faces = numbers.iter().map(|n| faces.get(n).copied().unwrap_or(*n)).collect();
            }
            if !b.face_names.is_empty() {
                b.face_names = all[*p as usize].face_names.clone();
            }
            bodies[*p as usize] = b;
        }
        c.bodies = bodies;
    }
    for (p, b) in all.iter().enumerate() {
        match ours.bodies.get_mut(p) {
            Some(own) if !own.face_names.is_empty() => own.face_names = b.face_names.clone(),
            Some(_) => {}
            None => ours.bodies.push(gone(b)),
        }
    }
    [of_base, of_theirs]
}

/// The numbers of the faces called `names` in `all`, which gets those it doesn't have: only numbers that change. The
/// first `known` were there in the merge's base and are `before` now, also when they are called otherwise since.
fn alike_faces(all: &mut Vec<u64>, names: &[u64], known: usize, before: Option<&HashMap<u32, u32>>) -> HashMap<u32, u32> {
    if all.is_empty() {
        all.extend(names);
        return HashMap::new();
    }
    let mut moved = HashMap::new();
    for (n, name) in names.iter().enumerate() {
        if all.get(n) == Some(name) {
            continue;
        }
        let now = match all.iter().position(|a| a == name) {
            Some(now) => now,
            None if n < known && n < all.len() => before.and_then(|b| b.get(&(n as u32))).map_or(n, |now| *now as usize),
            None => {
                all.push(*name);
                all.len() - 1
            }
        };
        if now != n {
            moved.insert(n as u32, now as u32);
        }
    }
    moved
}

/// Whether `r` names geometry of an in-context snapshot (of context `ctx`,
/// or of any).
pub fn reference_uses_context(r: &Reference, ctx: Option<u32>) -> bool {
    let hit = |f: Option<FeatureId>| f.is_some_and(|f| is_context_feature(f) && ctx.is_none_or(|c| context_of(f) == Some(c)));
    match r {
        Reference::Face(n) | Reference::Edge(n) | Reference::Vertex(n) => topo_uses_context(n, &hit),
        Reference::Body(b) => hit(Some(b.feature)),
        Reference::Implicit { on, .. } => reference_uses_context(on, ctx),
        _ => false,
    }
}

fn topo_uses_context(n: &TopoName, hit: &dyn Fn(Option<FeatureId>) -> bool) -> bool {
    n.look(|n| match n {
        TopoName::Face { feature, .. } | TopoName::Wire { feature, .. } => if hit(Some(*feature)) { Look::Found } else { Look::Past },
        _ => Look::Inside,
    })
}

/// Whether feature parameters reference context geometry (of context
/// `ctx`, or of any context).
pub fn params_use_context(params: &ParamValues, ctx: Option<u32>) -> bool {
    params.0.values().any(|v| value_uses_context(v, ctx))
}

fn value_uses_context(v: &ParamValue, ctx: Option<u32>) -> bool {
    match v {
        ParamValue::Query(refs) => refs.iter().any(|r| reference_uses_context(r, ctx)),
        ParamValue::Array(items) => items.iter().any(|p| params_use_context(p, ctx)),
        ParamValue::Sketch(s) => s.external_refs.values().any(|r| reference_uses_context(r, ctx)),
        _ => false,
    }
}

/// The references of `params` into context geometry (any context), in
/// parameter order: what a feature's context arrow points at.
pub fn context_refs(params: &ParamValues) -> Vec<Reference> {
    fn walk(v: &ParamValue, out: &mut Vec<Reference>) {
        let push = |r: &Reference| {
            if reference_uses_context(r, None) && !out.contains(r) {
                out.push(r.clone());
            }
        };
        match v {
            ParamValue::Query(refs) => refs.iter().for_each(push),
            ParamValue::Array(items) => items.iter().for_each(|p| p.0.values().for_each(|v| walk(v, out))),
            ParamValue::Sketch(s) => s.external_refs.values().for_each(push),
            _ => {}
        }
    }
    let mut out = Vec::new();
    params.0.values().for_each(|v| walk(v, &mut out));
    out
}

/// The contexts some feature of `features` references (contexts that must
/// persist after the context is closed).
pub fn referenced_contexts(features: &[crate::partstudio::Feature]) -> Vec<u32> {
    let mut out = Vec::new();
    for f in features {
        for v in f.params.0.values() {
            collect_contexts(v, &mut out);
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

fn collect_contexts(v: &ParamValue, out: &mut Vec<u32>) {
    let push_ref = |r: &Reference, out: &mut Vec<u32>| {
        let mut ids = Vec::new();
        ref_contexts(r, &mut ids);
        out.extend(ids);
    };
    match v {
        ParamValue::Query(refs) => refs.iter().for_each(|r| push_ref(r, out)),
        ParamValue::Array(items) => items.iter().for_each(|p| p.0.values().for_each(|v| collect_contexts(v, out))),
        ParamValue::Sketch(s) => s.external_refs.values().for_each(|r| push_ref(r, out)),
        _ => {}
    }
}

fn ref_contexts(r: &Reference, out: &mut Vec<u32>) {
    fn topo(n: &TopoName, out: &mut Vec<u32>) {
        n.look(|n| match n {
            TopoName::Face { feature, .. } | TopoName::Wire { feature, .. } => {
                out.extend(context_of(*feature));
                Look::Past
            }
            _ => Look::Inside,
        });
    }
    match r {
        Reference::Face(n) | Reference::Edge(n) | Reference::Vertex(n) => topo(n, out),
        Reference::Body(b) => out.extend(context_of(b.feature)),
        Reference::Implicit { on, .. } => ref_contexts(on, out),
        _ => {}
    }
}

/// Context bodies as display bodies: translucent (Onshape draws the
/// assembly context at about 20 % opacity), pickable for references,
/// hidden ones per Hide/show context instances.
pub fn display_bodies(c: &AssemblyContext, bodies: &[Arc<Body>]) -> Vec<crate::display::BodyDisplay> {
    let mut out = Vec::new();
    for b in bodies {
        let Some(src) = c.bodies.get((b.id.feature.0 & 0xFF_FFFF) as usize) else { continue };
        let mesh = crate::regen::tessellate_shape(&b.shape, 1.0).unwrap_or_default();
        // What it draws (OCCT's quick box bounds B-spline faces by their control points: Zoom to fit framed those).
        let bounds = crate::regen::mesh_box(&mesh).or_else(|| b.shape.bounding_box(false).ok().map(|x| (x.min, x.max)));
        out.push(crate::display::BodyDisplay {
            id: b.id.clone(),
            name: src.instance.clone(),
            kind: b.kind,
            color: [src.color[0], src.color[1], src.color[2], CONTEXT_ALPHA],
            hidden: src.hidden || c.hidden.contains(&src.path),
            mesh: Arc::new(mesh),
            coarser: Vec::new(),
            levels_from: 0,
            face_refs: b.faces.iter().map(|n| Reference::Face((**n).clone())).collect(),
            edge_refs: b.edges.iter().map(|n| Reference::Edge((**n).clone())).collect(),
            vertex_refs: crate::regen::keep_shown(b.vertices.iter().map(|n| Reference::Vertex((**n).clone())), &crate::regen::shown_vertices(&b.shape)),
            bounds,
            composite: None,
            is_mesh: b.shape.is_mesh(),
            face_colors: Vec::new(),
        });
    }
    out
}

/// Default opacity of context bodies.
pub const CONTEXT_ALPHA: f32 = 0.2;

#[cfg(test)]
mod tests {
    use super::*;

    /// Faces of a context body (named as `regen_bodies` names them) measure
    /// alone and in pairs (the in-context measure readout, live assembly/706–707).
    #[test]
    fn context_body_faces_are_measured_alone_and_in_pairs() {
        let shape = k::make_box(&k::Plane::xy(), 0.04, 0.02, 0.01).unwrap();
        let feature = context_feature(1, 0);
        let nf = shape.count(k::ShapeType::Face);
        let faces: Vec<Arc<TopoName>> = (0..nf).map(|f| Arc::new(TopoName::Face { feature, role: Role::New(f as u32) })).collect();
        let body = Body::new(BodyId { feature, index: 0 }, "Part 1".into(), BodyKind::Solid, shape, faces.clone(), 0, feature);
        let ctx = crate::regen::context::Context { bodies: vec![Arc::new(body)].into(), ..Default::default() };
        let face = |i: usize| Reference::Face((*faces[i]).clone());
        for i in 0..nf {
            assert!(!crate::regen::measure::measure(&ctx, &[face(i)]).is_empty(), "face {i}");
        }
        let pair = crate::regen::measure::measure(&ctx, &[face(0), face(2)]);
        assert!(!pair.is_empty(), "{pair:?}");
    }

    /// Both sides of a merge took another part into the context, each at its next place, and B's face numbers are others.
    #[test]
    fn a_context_numbers_its_parts_alike_on_both_sides_of_a_merge() {
        let part = |path: u64, names: &[u64]| ContextBody {
            path: vec![path],
            instance: format!("Part {path} <1>"),
            part: format!("Part {path}"),
            color: [0.0; 4],
            brep: "x".into(),
            body: Some(BodyId { feature: FeatureId(path), index: 0 }),
            faces: Vec::new(),
            face_names: names.to_vec(),
            hidden: false,
        };
        let context = |bodies: Vec<ContextBody>| AssemblyContext {
            id: 7,
            name: "Context 1".into(),
            assembly: crate::document::TabId(1),
            primary: Vec::new(),
            primary_body: None,
            bodies,
            revision: 0,
            hidden: Vec::new(),
            state: 0,
            origin: None,
        };
        let mut base = context(vec![part(1, &[10, 11])]);
        let mut ours = context(vec![part(1, &[10, 11, 12]), part(2, &[20])]);
        let mut theirs = context(vec![part(1, &[10, 11, 13]), part(3, &[30])]);
        let [_, places] = number_alike(&mut base, &mut ours, &mut theirs);
        for c in [&base, &ours, &theirs] {
            assert_eq!(c.bodies.iter().map(|b| b.path[0]).collect::<Vec<_>>(), [1, 2, 3]);
        }
        assert_eq!(theirs.parts().map(|(p, b)| (p, b.path[0])).collect::<Vec<_>>(), [(0, 1), (2, 3)]);
        assert_eq!((&theirs.bodies[0].faces, &theirs.bodies[0].face_names), (&vec![0, 1, 3], &vec![10, 11, 12, 13]));

        let face = |part: u32, n: u32| TopoName::Face { feature: context_feature(7, part), role: Role::New(n) };
        let edge = |a: TopoName, b: TopoName| Reference::Edge(TopoName::edge(Arc::new(a), Arc::new(b), 0));
        let mut ps = PartStudio { contexts: vec![theirs], ..PartStudio::new() };
        ps.hidden_defaults = vec![Reference::Face(face(0, 2)), edge(face(0, 2), face(0, 1)), Reference::Face(face(1, 0)), Reference::Body(BodyId { feature: context_feature(7, 1), index: 0 })];
        let mut moved = MovedParts::default();
        moved.add(7, &ps.contexts[0], Some(places));
        moved.apply(&mut ps).unwrap();
        assert_eq!(ps.hidden_defaults, [Reference::Face(face(0, 3)), edge(face(0, 1), face(0, 3)), Reference::Face(face(2, 0)), Reference::Body(BodyId { feature: context_feature(7, 2), index: 0 })]);
    }
}
