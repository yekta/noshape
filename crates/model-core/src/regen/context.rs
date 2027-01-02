//! Regeneration context: the state of a Part Studio after a feature.

use serde::{Deserialize, Serialize};
use crate::display::{BodyKind, PlaneFrame};
use crate::naming::{GeoKey, Name, name_edges, name_vertices};
use crate::reference::{BodyId, DatumPlane, FeatureId, Look, Reference, Role, Source, TopoName};
use glam::{DMat4, DVec3};
use noshape_kernel::{Shape, ShapeType};
use noshape_units::Quantity;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::{Arc, OnceLock};

/// A part, surface or wire body with persistent names for its sub-shapes.
#[derive(Serialize, Deserialize)]
pub struct Body {
    pub id: BodyId,
    pub name: String,
    pub kind: BodyKind,
    pub shape: Shape,
    #[serde(with = "shared_names")]
    pub faces: Vec<Name>,
    #[serde(with = "shared_names")]
    pub edges: Vec<Name>,
    #[serde(with = "shared_names")]
    pub vertices: Vec<Name>,
    /// Index into the part color palette.
    pub color: usize,
    /// Set on Composite part bodies.
    pub composite: Option<crate::display::CompositeInfo>,
    #[serde(skip)]
    face_lookup: OnceLock<HashMap<Name, usize>>,
    #[serde(skip)]
    edge_lookup: OnceLock<HashMap<Name, usize>>,
    #[serde(skip)]
    vertex_lookup: OnceLock<HashMap<Name, usize>>,
}

impl std::fmt::Debug for Body {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Body").field("id", &self.id).field("name", &self.name).field("faces", &self.faces.len()).finish()
    }
}

/// Geometric ordering key of one face: bounding-box center and diagonal.
/// Cheap (no surface integration) and deterministic.
pub fn face_key(shape: &Shape, i: usize) -> GeoKey {
    shape.sub_shape(ShapeType::Face, i).ok().and_then(|f| f.bounding_box(false).ok()).map(|b| {
        let c = b.center();
        [c.x, c.y, c.z, b.diagonal()]
    }).unwrap_or([0.0; 4])
}

pub fn edge_key(shape: &Shape, i: usize) -> GeoKey {
    match shape.sub_shape(ShapeType::Edge, i).and_then(|e| e.edge_info().map(|info| (e, info))) {
        Ok((e, i)) => {
            let m = e.point_at((i.first_param + i.last_param) * 0.5).unwrap_or((i.start + i.end) * 0.5);
            [m.x, m.y, m.z, i.length]
        }
        Err(_) => [0.0; 4],
    }
}

pub fn vertex_key(shape: &Shape, i: usize) -> GeoKey {
    shape.sub_shape(ShapeType::Vertex, i).ok().and_then(|v| v.vertex_point().ok()).map(|p| [p.x, p.y, p.z, 0.0]).unwrap_or([0.0; 4])
}

/// Whether faces `a` and `b` lie on the same surface (analytic ones compared within 0.1 µm and 1e-7 rad; two free-form
/// ones count as the same, a kind changed as not).
fn same_surface(a: &Shape, b: &Shape) -> bool {
    use noshape_kernel::Surface as S;
    const TOL: f64 = 1e-7;
    let (Ok(x), Ok(y)) = (a.face_surface(), b.face_surface()) else { return true };
    let along = |u: DVec3, v: DVec3| u.cross(v).length() < TOL;
    let on_axis = |o: DVec3, p: DVec3, ax: DVec3| (p - o).cross(ax.normalize()).length() < TOL;
    let near = |p: DVec3, q: DVec3| p.distance(q) < TOL;
    match (&x, &y) {
        (S::Plane(p), S::Plane(q)) => along(p.normal, q.normal) && (q.origin - p.origin).dot(p.normal).abs() < TOL,
        (S::Cylinder { origin: o1, axis: a1, radius: r1, .. }, S::Cylinder { origin: o2, axis: a2, radius: r2, .. }) => along(*a1, *a2) && on_axis(*o1, *o2, *a1) && (r1 - r2).abs() < TOL,
        (S::Cone { axis: a1, half_angle: h1, apex: p1, .. }, S::Cone { axis: a2, half_angle: h2, apex: p2, .. }) => along(*a1, *a2) && near(*p1, *p2) && (h1.abs() - h2.abs()).abs() < TOL,
        (S::Sphere { center: c1, radius: r1, .. }, S::Sphere { center: c2, radius: r2, .. }) => near(*c1, *c2) && (r1 - r2).abs() < TOL,
        (S::Torus { center: c1, axis: a1, major_radius: m1, minor_radius: n1 }, S::Torus { center: c2, axis: a2, major_radius: m2, minor_radius: n2 }) => {
            near(*c1, *c2) && along(*a1, *a2) && (m1 - m2).abs() < TOL && (n1 - n2).abs() < TOL
        }
        _ => std::mem::discriminant(&x) == std::mem::discriminant(&y),
    }
}

/// Whether face `cand` is the piece `refd` names, split again by a feature the name doesn't know of (the dock's
/// Halka Round: its picks name the wall's piece split by Rib Halka, which an earlier cut had split before): the
/// same face, and `refd`'s splits among `cand`'s in their order.
fn split_again(cand: &TopoName, refd: &TopoName) -> bool {
    let (cs, rs) = (cand.splits().count(), refd.splits().count());
    if rs == 0 || cs <= rs {
        return false;
    }
    let mut it = cand.splits();
    refd.splits().all(|r| it.any(|c| c == r)) && cand.before_splits(cs) == refd.before_splits(rs)
}

impl Body {
    /// Build a body from its shape and face names; edge and vertex names are
    /// derived from face adjacency.
    pub fn new(id: BodyId, name: String, kind: BodyKind, shape: Shape, mut faces: Vec<Name>, color: usize, wire_feature: FeatureId) -> Self {
        join_face_names(&shape, &mut faces);
        let (edges, vertices) = if faces.is_empty() {
            // Wire / point bodies: name edges by index from the creating feature.
            let ne = shape.count(ShapeType::Edge);
            let nv = shape.count(ShapeType::Vertex);
            let e = (0..ne).map(|i| Arc::new(TopoName::Wire { feature: wire_feature, source: crate::reference::Source::Index(i as u32) })).collect();
            let v = (0..nv).map(|i| Arc::new(TopoName::Wire { feature: wire_feature, source: crate::reference::Source::Index(1_000_000 + i as u32) })).collect();
            (e, v)
        } else {
            let ef = shape.edge_faces().unwrap_or_default();
            let vf = shape.vertex_faces().unwrap_or_default();
            (name_edges(&faces, &ef, &|i| edge_key(&shape, i), &joined_pieces(&shape)), name_vertices(&faces, &vf, &|i| vertex_key(&shape, i)))
        };
        Self {
            id,
            name,
            kind,
            shape,
            faces,
            edges,
            vertices,
            color,
            composite: None,
            face_lookup: OnceLock::new(),
            edge_lookup: OnceLock::new(),
            vertex_lookup: OnceLock::new(),
        }
    }

    /// The same body under another id.
    pub(crate) fn with_id(&self, id: BodyId) -> Self {
        Self {
            id,
            name: self.name.clone(),
            kind: self.kind,
            shape: self.shape.clone(),
            faces: self.faces.clone(),
            edges: self.edges.clone(),
            vertices: self.vertices.clone(),
            color: self.color,
            composite: self.composite.clone(),
            face_lookup: OnceLock::new(),
            edge_lookup: OnceLock::new(),
            vertex_lookup: OnceLock::new(),
        }
    }

    /// [`Body::new`] with the edge and vertex names already derived from the
    /// faces' ([`super::eval::names_for`], as `new` derives them): a part's
    /// 5000 edges and 3300 vertices named once, not twice.
    pub fn named(id: BodyId, name: String, kind: BodyKind, shape: Shape, names: crate::naming::ShapeNames, color: usize, wire_feature: FeatureId) -> Self {
        if names.faces.is_empty() || names.edges.len() != shape.count(ShapeType::Edge) || names.vertices.len() != shape.count(ShapeType::Vertex) {
            return Body::new(id, name, kind, shape, names.faces, color, wire_feature);
        }
        // (Faces shown as one: one name, and the edges and vertices named again from it.)
        let mut joined = names.faces.clone();
        if join_face_names(&shape, &mut joined) {
            return Body::new(id, name, kind, shape, joined, color, wire_feature);
        }
        Self {
            id,
            name,
            kind,
            shape,
            faces: names.faces,
            edges: names.edges,
            vertices: names.vertices,
            color,
            composite: None,
            face_lookup: OnceLock::new(),
            edge_lookup: OnceLock::new(),
            vertex_lookup: OnceLock::new(),
        }
    }

    pub fn renamed(&self, name: String) -> Body {
        Body { name, ..self.clone_shallow() }
    }

    pub fn recoloured(&self, color: usize) -> Body {
        Body { color, ..self.clone_shallow() }
    }

    fn clone_shallow(&self) -> Body {
        Body {
            id: self.id.clone(),
            name: self.name.clone(),
            kind: self.kind,
            shape: self.shape.clone(),
            faces: self.faces.clone(),
            edges: self.edges.clone(),
            vertices: self.vertices.clone(),
            color: self.color,
            composite: self.composite.clone(),
            face_lookup: OnceLock::new(),
            edge_lookup: OnceLock::new(),
            vertex_lookup: OnceLock::new(),
        }
    }

    fn lookup<'a>(cell: &'a OnceLock<HashMap<Name, usize>>, names: &[Name]) -> &'a HashMap<Name, usize> {
        cell.get_or_init(|| names.iter().enumerate().map(|(i, n)| (n.clone(), i)).collect())
    }

    /// Whether a face, edge or vertex of this body has exactly the name `n`
    /// (the first, cheap step of `find_faces` / `find_edges` / `find_vertices`).
    pub fn has_exact(&self, n: &TopoName) -> bool {
        Self::lookup(&self.face_lookup, &self.faces).contains_key(n)
            || Self::lookup(&self.edge_lookup, &self.edges).contains_key(n)
            || Self::lookup(&self.vertex_lookup, &self.vertices).contains_key(n)
    }

    /// Indices of faces matching a name: exact, else all split descendants.
    pub fn find_faces(&self, n: &TopoName) -> Vec<usize> {
        let map = Self::lookup(&self.face_lookup, &self.faces);
        if let Some(&i) = map.get(n) {
            // (Pieces shown as one face share its name, one Arc: all of them. Only when some name repeats.)
            if map.len() == self.faces.len() {
                return vec![i];
            }
            return (0..self.faces.len()).filter(|&j| j == i || Arc::ptr_eq(&self.faces[j], &self.faces[i])).collect();
        }
        let pieces: Vec<usize> = self.faces.iter().enumerate().filter(|(_, f)| f.descends_from(n)).map(|(i, _)| i).collect();
        if !pieces.is_empty() {
            return pieces;
        }
        // A piece of a face that is whole again (the feature that split it
        // was suppressed or changed): the whole face, like Onshape.
        let whole: Vec<usize> = self.faces.iter().enumerate().filter(|(_, f)| n.descends_from(f)).map(|(i, _)| i).collect();
        if !whole.is_empty() {
            return whole;
        }
        self.faces.iter().enumerate().filter(|(_, f)| split_again(f, n)).map(|(i, _)| i).collect()
    }

    pub fn find_edges(&self, n: &TopoName) -> Vec<usize> {
        let map = Self::lookup(&self.edge_lookup, &self.edges);
        if let Some(&i) = map.get(n) {
            // (Pieces shown as one edge share its name, one Arc: all of them. Only when some name repeats.)
            if map.len() == self.edges.len() {
                return vec![i];
            }
            return (0..self.edges.len()).filter(|&j| j == i || Arc::ptr_eq(&self.edges[j], &self.edges[i])).collect();
        }
        // Fuzzy: an edge whose adjacent faces descend from the referenced
        // faces; else (faces split when the reference was made are whole
        // again) one whose faces are their ancestors.
        let pieces = self.edges_related(n, |cand, refd| cand.descends_from(refd));
        if !pieces.is_empty() {
            let as_named = self.edges_related(n, |cand, refd| cand == refd);
            return if as_named.is_empty() { pieces } else { self.if_one_edge(as_named) };
        }
        let whole = self.edges_related(n, |cand, refd| refd.descends_from(cand));
        if !whole.is_empty() {
            return self.if_one_edge(whole);
        }
        let split = |f: &Arc<TopoName>| matches!(**f, TopoName::Split { .. });
        let names_a_piece = match n {
            TopoName::Edge { faces, .. } => faces.iter().any(split),
            TopoName::Boundary { face, .. } => split(face),
            _ => false,
        };
        if !names_a_piece {
            return Vec::new();
        }
        self.edges_related(n, |cand, refd| cand.descends_from(refd) || split_again(cand, refd))
    }

    /// `edges` where they go by one name, else none: which of several a pick meant can't be told from its faces (a wall's
    /// edge left and right of a patterned boss), and all of them would blend edges nobody picked.
    fn if_one_edge(&self, edges: Vec<usize>) -> Vec<usize> {
        let one = edges.iter().all(|&e| self.edges[e] == self.edges[edges[0]]);
        if one { edges } else { Vec::new() }
    }

    /// Edges whose adjacent faces relate (`rel(candidate face, referenced face)`)
    /// to those of the edge name `n`.
    fn edges_related(&self, n: &TopoName, rel: impl Fn(&TopoName, &TopoName) -> bool) -> Vec<usize> {
        match n {
            TopoName::Edge { faces: [a, b], .. } => self
                .edges
                .iter()
                .enumerate()
                .filter(|(_, e)| match &***e {
                    TopoName::Edge { faces: [c, d], .. } => (rel(c, a) && rel(d, b)) || (rel(c, b) && rel(d, a)),
                    _ => false,
                })
                .map(|(i, _)| i)
                .collect(),
            TopoName::Boundary { face, .. } => self
                .edges
                .iter()
                .enumerate()
                .filter(|(_, e)| matches!(&***e, TopoName::Boundary { face: f, .. } if rel(f, face)))
                .map(|(i, _)| i)
                .collect(),
            _ => Vec::new(),
        }
    }

    pub fn find_vertices(&self, n: &TopoName) -> Vec<usize> {
        let map = Self::lookup(&self.vertex_lookup, &self.vertices);
        if let Some(i) = map.get(n) {
            return vec![*i];
        }
        let TopoName::Vertex { faces, .. } = n else { return Vec::new() };
        let related = |rel: &dyn Fn(&TopoName, &TopoName) -> bool| -> Vec<usize> {
            self.vertices
                .iter()
                .enumerate()
                .filter(|(_, v)| match &***v {
                    TopoName::Vertex { faces: fs, .. } => fs.len() == faces.len() && faces.iter().all(|a| fs.iter().any(|b| rel(b, a))),
                    _ => false,
                })
                .map(|(i, _)| i)
                .collect()
        };
        // As for edges: split pieces first, else the faces they were split from.
        let pieces = related(&|cand, refd| cand.descends_from(refd));
        if !pieces.is_empty() {
            return pieces;
        }
        related(&|cand, refd| refd.descends_from(cand))
    }

    /// The vertices that replaced vertex `n` where a feature cut its corner (a chamfer or fillet on one of its edges:
    /// one of its faces gave way to the new face, the others stay, whole or split). For drawings, which keep a
    /// dimension on such a corner (live2 errors-1119-asmdrw); features don't follow a vertex that way.
    pub fn find_replaced_vertices(&self, n: &TopoName) -> Vec<usize> {
        let TopoName::Vertex { faces, .. } = n else { return Vec::new() };
        if faces.len() < 3 {
            return Vec::new();
        }
        self.vertices
            .iter()
            .enumerate()
            .filter(|(_, v)| match &***v {
                TopoName::Vertex { faces: fs, .. } => fs.len() == faces.len() && faces.iter().filter(|a| fs.iter().any(|b| b == *a || b.descends_from(a))).count() == faces.len() - 1,
                _ => false,
            })
            .map(|(i, _)| i)
            .collect()
    }

    pub fn shape_names(&self) -> crate::naming::ShapeNames {
        crate::naming::ShapeNames { faces: self.faces.clone(), edges: self.edges.clone(), vertices: self.vertices.clone() }
    }
}

/// A solved sketch.
#[derive(Clone, Serialize, Deserialize)]
pub struct SketchResult {
    pub feature: FeatureId,
    pub name: String,
    pub frame: PlaneFrame,
    pub sketch: noshape_sketch::Sketch,
    pub report: noshape_sketch::SolveReport,
    pub regions: Vec<noshape_sketch::regions::Region>,
    /// Which `regions` are pieces of the sketch plane's face outside the sketch's own loops (imprinted: sketch faces
    /// that qSketchRegion leaves out, as live); empty when nothing is imprinted.
    pub imprinted: Vec<bool>,
    /// The sketch's own regions the imprinted face edges split: references made before imprinting still resolve.
    pub split: Vec<noshape_sketch::regions::Region>,
    pub wires: Vec<noshape_sketch::regions::Wire>,
    /// Dimension label texts by constraint id.
    pub dimension_text: BTreeMap<u32, String>,
    /// Inserted images (Insert image): drawn in their solved boxes.
    pub images: Vec<SketchResultImage>,
    /// Its regions' edges run their loops' way, not their curves' ([`Context::legacy_edge_directions`]).
    pub legacy_edge_directions: bool,
    /// The sketch's bodies this result holds (`None`: all). A FeatureScript operation on some of them (delete,
    /// transform, pattern) leaves pieces of one sketch, each holding its own.
    #[serde(default)]
    pub bodies: Option<SketchBodies>,
}

/// Bodies of a sketch (live: a wire body per curve, a point body per point that is no curve's end, one sheet body
/// for the regions): curves and points by entity id, and the sheet.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SketchBodies {
    pub entities: BTreeSet<u32>,
    pub sheet: bool,
}

impl SketchResult {
    /// The points that are only the ends of lines, arcs, elliptical arcs or conics: those curves' own end vertices
    /// stand for them, so they have no body of their own (live: a rectangle 4 wires, 8 vertices).
    pub fn curve_end_points(&self) -> HashSet<u32> {
        use noshape_sketch::Geometry as G;
        let (mut ends, mut kept) = (HashSet::new(), HashSet::new());
        for e in self.sketch.entities() {
            match &e.geometry {
                G::Line { start, end } | G::Arc { start, end, .. } | G::EllipticalArc { start, end, .. } | G::Conic { start, end, .. } => {
                    ends.extend([start.0, end.0]);
                }
                G::Point { .. } => {}
                _ => kept.extend(e.point_refs().iter().map(|p| p.0)),
            }
            kept.extend(e.center().map(|c| c.0));
            if let G::Conic { control, .. } = &e.geometry {
                kept.insert(control.0);
            }
        }
        ends.retain(|p| !kept.contains(p));
        ends
    }

    /// Every body of the sketch: its curves, its points with a body of their own, its sheet if it has regions.
    pub fn all_bodies(&self) -> SketchBodies {
        let ends = self.curve_end_points();
        let entities = self.sketch.entities().filter(|e| e.kind().is_curve() || (e.kind() == noshape_sketch::EntityKind::Point && !ends.contains(&e.id.0))).map(|e| e.id.0).collect();
        SketchBodies { entities, sheet: !self.regions.is_empty() }
    }

    /// The bodies this result holds.
    pub fn held(&self) -> SketchBodies {
        self.bodies.clone().unwrap_or_else(|| self.all_bodies())
    }

    /// Whether it holds an entity's body (a curve's end point goes with its curve).
    pub fn holds(&self, entity: u32) -> bool {
        let Some(b) = &self.bodies else { return self.sketch.entity(noshape_sketch::EntityId(entity)).is_some() };
        b.entities.contains(&entity) || self.sketch.entities().any(|e| b.entities.contains(&e.id.0) && e.endpoints().is_some_and(|(a, z)| a.0 == entity || z.0 == entity))
    }

    /// Whether it holds the regions' sheet.
    pub fn holds_sheet(&self) -> bool {
        self.bodies.as_ref().is_none_or(|b| b.sheet)
    }
}

/// An inserted sketch image: its box corner points and encoded file.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SketchResultImage {
    pub id: u32,
    /// Box corner point entities: lower-left, lower-right, upper-right, upper-left.
    pub box_points: Vec<u32>,
    /// PNG / JPEG / GIF / BMP bytes, base64 encoded.
    pub data_base64: Arc<str>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlaneEntity {
    pub reference: Reference,
    pub name: String,
    pub frame: PlaneFrame,
    pub half_width: f64,
    pub half_height: f64,
}

/// What features did to the default planes and the Origin: bodies like any other to an operation that takes every
/// body (live 12-27: opDeleteBodies, opTransform).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Defaults {
    gone: Vec<Reference>,
    moved: Vec<(Reference, DMat4)>,
}

impl Defaults {
    pub fn plane(&self, d: DatumPlane) -> Option<PlaneFrame> {
        let frame = match d {
            DatumPlane::Top => PlaneFrame::TOP,
            DatumPlane::Front => PlaneFrame::FRONT,
            DatumPlane::Right => PlaneFrame::RIGHT,
        };
        let r = Reference::Plane(d);
        (!self.gone.contains(&r)).then(|| self.motion(&r).map_or(frame, |m| super::eval::transform_frame(&frame, m)))
    }

    pub fn origin(&self) -> Option<DVec3> {
        let r = Reference::Origin;
        (!self.gone.contains(&r)).then(|| self.motion(&r).map_or(DVec3::ZERO, |m| m.transform_point3(DVec3::ZERO)))
    }

    fn motion(&self, r: &Reference) -> Option<&DMat4> {
        self.moved.iter().find(|(x, _)| x == r).map(|(_, m)| m)
    }

    fn holds(r: &Reference) -> bool {
        matches!(r, Reference::Plane(_) | Reference::Origin)
    }

    /// Delete `r`, if it is one of them.
    pub fn delete(&mut self, r: &Reference) {
        if Self::holds(r) && !self.gone.contains(r) {
            self.gone.push(r.clone());
        }
    }

    /// Move `r`, if it is one of them.
    pub fn transform(&mut self, r: &Reference, m: &DMat4) {
        if !Self::holds(r) {
            return;
        }
        match self.moved.iter_mut().find(|(x, _)| x == r) {
            Some((_, was)) => *was = *m * *was,
            None => self.moved.push((r.clone(), *m)),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Connector {
    pub reference: Reference,
    pub name: String,
    pub origin: DVec3,
    pub x: DVec3,
    pub z: DVec3,
}

/// Point bodies and other datum points.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PointEntity {
    pub reference: Reference,
    pub position: DVec3,
}

/// A merge scope an evaluation found: its tools, the bodies they touch, and whether exactly
/// ([`crate::regen::eval::touching`]).
pub type ScopeNote = (Vec<Shape>, Vec<BodyId>, bool);

/// What a feature's evaluation read of its input's bodies (incremental regeneration: a cached evaluation is reused
/// when the bodies it read are the very same and every name lookup comes out the same). Bodies by address; any
/// access to the whole list (iteration, a slice) reads them all.
#[derive(Default)]
pub struct BodyReads {
    pub all: std::sync::atomic::AtomicBool,
    pub bodies: parking_lot::Mutex<Vec<usize>>,
    /// Name lookups over all bodies (a reference resolved): replayed on the old and the new input.
    pub lookups: parking_lot::Mutex<Vec<(LookupKind, TopoName)>>,
    /// NOSHAPE_REUSE_TRACE: where the evaluation first read all the bodies (why it can't be reused).
    pub first_all: parking_lot::Mutex<Option<String>>,
    /// The bounds of all the bodies, when the evaluation asked for them (a datum plane's tool face sized to the
    /// model): compared with the new input's.
    pub bounds: parking_lot::Mutex<Option<Option<(DVec3, DVec3)>>>,
    /// The solids found touching tools (`eval::touching`): the tools and the ids found, found again on a new input.
    pub scopes: parking_lot::Mutex<Vec<ScopeNote>>,
}

/// NOSHAPE_REUSE_TRACE: note where evaluations read all the bodies.
pub fn trace_reads() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("NOSHAPE_REUSE_TRACE").is_some())
}

/// What a name lookup looked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LookupKind {
    Face,
    Edge,
    Vertex,
}

impl BodyReads {
    fn read(&self, b: &Arc<Body>) {
        if self.all.load(std::sync::atomic::Ordering::Relaxed) {
            return;
        }
        let p = Arc::as_ptr(b) as usize;
        let mut v = self.bodies.lock();
        if v.last() != Some(&p) {
            v.push(p);
        }
    }
    pub fn read_all(&self) {
        if !self.all.swap(true, std::sync::atomic::Ordering::Relaxed) && trace_reads() {
            *self.first_all.lock() = Some(std::backtrace::Backtrace::force_capture().to_string());
        }
    }
}

/// A context's bodies: a list, which can note what a feature reads of it ([`BodyReads`]). Single bodies by index
/// (`bodies[i]`, `get`) are noted one by one; anything else (`iter`, slices, `retain`) as reading them all.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Bodies {
    v: Vec<Arc<Body>>,
    #[serde(skip)]
    reads: Option<Arc<BodyReads>>,
    /// Other names faces go by (a merged face's other parents': [`Bodies::add_aliases`]), looked at only when a name
    /// finds nothing.
    #[serde(default)]
    aliases: Arc<Vec<(Name, Name)>>,
    /// The aliases a merge made (another parent's name, the merged face's name): a merged face's history.
    #[serde(default)]
    merges: Arc<Vec<(Name, Name)>>,
    /// (a body, a later feature that changed its shape): its history besides its faces' creators.
    #[serde(default)]
    modified: Arc<Vec<(BodyId, FeatureId)>>,
    /// (a face's name, a later feature that gave the face another surface, as a Draft does).
    #[serde(default)]
    reshaped: Arc<Vec<(Name, FeatureId)>>,
}

/// How many renamings [`Bodies::find_untracked`] follows: merges, and the pieces of pieces older versions named a face
/// a pattern split and joined once per instance.
const ALIAS_STEPS: usize = 64;

impl Bodies {
    pub fn new() -> Self {
        Self::default()
    }
    /// Start noting reads into `reads` (`None`: stop).
    pub fn track(&mut self, reads: Option<Arc<BodyReads>>) {
        self.reads = reads;
    }
    fn all(&self) {
        if let Some(r) = &self.reads {
            r.read_all();
        }
    }
    pub fn len(&self) -> usize {
        self.v.len()
    }
    pub fn is_empty(&self) -> bool {
        self.v.is_empty()
    }
    pub fn get(&self, i: usize) -> Option<&Arc<Body>> {
        let b = self.v.get(i)?;
        if let Some(r) = &self.reads {
            r.read(b);
        }
        Some(b)
    }
    /// Every body's sub-shapes named `n` (body index, sub-shape index): a name lookup, not a read of the bodies'
    /// geometry (noted as a lookup, replayed when an evaluation is reused).
    pub fn find(&self, kind: LookupKind, n: &TopoName) -> Vec<(usize, usize)> {
        if let Some(r) = &self.reads {
            r.lookups.lock().push((kind, n.clone()));
        }
        self.find_untracked(kind, n)
    }
    /// Notes a name lookup made some other way (replayed with [`Bodies::find_untracked`] when the evaluation is reused).
    pub fn note_lookup(&self, kind: LookupKind, n: &TopoName) {
        if let Some(r) = &self.reads {
            r.lookups.lock().push((kind, n.clone()));
        }
    }
    pub fn find_untracked(&self, kind: LookupKind, n: &TopoName) -> Vec<(usize, usize)> {
        if self.aliases.is_empty() {
            return self.find_named(kind, n);
        }
        // Not a name any face goes by now: under another name a merged face goes by (a reference made when an older
        // version named it by another of its parents: hat15's SSD pad sketches, made in v0.4.43), followed a few
        // merges on; that name exactly before the near matches of this one (a piece of another face of that parent
        // made whole again).
        let exact = |m: &TopoName| self.v.iter().any(|b| b.has_exact(m));
        let mut chain: Vec<TopoName> = Vec::new();
        if !exact(n) {
            let mut cur = n.clone();
            for _ in 0..ALIAS_STEPS {
                let Some(next) = self.other_name(&cur) else { break };
                if exact(&next) {
                    return self.find_named(kind, &next);
                }
                if chain.contains(&next) {
                    break;
                }
                chain.push(next.clone());
                cur = next;
            }
        }
        let found = self.find_named(kind, n);
        if !found.is_empty() {
            return found;
        }
        chain.iter().map(|m| self.find_named(kind, m)).find(|f| !f.is_empty()).unwrap_or_default()
    }
    /// `n` by the other names its faces go by, one renaming on. In what a face was made from (a fillet's walls) only a
    /// piece made whole again: merged with another, its fillet would be the other's.
    fn other_name(&self, n: &TopoName) -> Option<TopoName> {
        let whole_again = |a: &TopoName, to: &TopoName| matches!(a, TopoName::Split { .. }) && a.descends_from(to);
        n.renamed(&|x| self.aliases.iter().find(|(a, _)| **a == *x).map(|(_, to)| to.clone())).or_else(|| {
            if !self.aliases.iter().any(|(a, to)| whole_again(a, to)) {
                return None;
            }
            n.renamed_throughout(&|x| self.aliases.iter().find(|(a, to)| **a == *x && whole_again(a, to)).map(|(_, to)| to.clone()))
        })
    }
    /// The names `n` leads to through the other names faces go by, nearest first (empty: none).
    pub fn alias_chain(&self, n: &TopoName) -> Vec<TopoName> {
        let mut chain: Vec<TopoName> = Vec::new();
        if self.aliases.is_empty() {
            return chain;
        }
        let mut cur = n.clone();
        for _ in 0..ALIAS_STEPS {
            let Some(next) = self.other_name(&cur) else { break };
            if chain.contains(&next) {
                break;
            }
            chain.push(next.clone());
            cur = next;
        }
        chain
    }
    /// The names of the faces merged into the face named `n`, through chained merges.
    pub fn merged_into(&self, n: &Name) -> Vec<Name> {
        let mut found: Vec<Name> = Vec::new();
        let mut at = 0;
        let mut into = n.clone();
        loop {
            for (from, _) in self.merges.iter().filter(|(_, to)| *to == into) {
                if from != n && !found.contains(from) {
                    found.push(from.clone());
                }
            }
            let Some(next) = found.get(at) else { return found };
            into = next.clone();
            at += 1;
        }
    }
    /// (a face's name, the feature whose face was merged into it) for every merged face, through chained merges.
    pub fn merged_faces(&self) -> Vec<(TopoName, FeatureId)> {
        let next: HashMap<&TopoName, &TopoName> = self.merges.iter().map(|(a, b)| (&**a, &**b)).collect();
        let mut seen: HashSet<(&TopoName, FeatureId)> = HashSet::new();
        for (from, to) in self.merges.iter() {
            let Some(f) = from.creator() else { continue };
            let mut cur: &TopoName = to;
            for _ in 0..8 {
                match next.get(cur) {
                    Some(n) => cur = n,
                    None => break,
                }
            }
            if cur.creator() != Some(f) {
                seen.insert((cur, f));
            }
        }
        seen.into_iter().map(|(n, f)| (n.clone(), f)).collect()
    }
    /// Records `pairs` (another name, the face's name) for [`Bodies::find_untracked`].
    pub fn add_aliases(&mut self, pairs: impl IntoIterator<Item = (Name, Name)>) {
        // (The first wins at lookup: no check for repeats, which would scan the list each time.)
        Arc::make_mut(&mut self.aliases).extend(pairs.into_iter().filter(|(from, to)| from != to));
    }
    /// Renames the other names faces go by and the names they lead to (`f`: a new name, or none to keep it; a
    /// FeatureScript operation's names, made under its marker feature).
    pub fn rename_aliases(&mut self, f: impl Fn(&Name) -> Option<Name>) {
        for list in [&mut self.aliases, &mut self.merges] {
            if !list.iter().any(|(a, b)| f(a).is_some() || f(b).is_some()) {
                continue;
            }
            for (a, b) in Arc::make_mut(list).iter_mut() {
                if let Some(x) = f(a) {
                    *a = x;
                }
                if let Some(y) = f(b) {
                    *b = y;
                }
            }
        }
    }
    /// Takes over the other names faces go by from `later`, bodies made from these: those noted since, renamed by `f`.
    pub fn take_aliases(&mut self, later: &mut Bodies, f: impl Fn(&Name) -> Name) {
        for (mine, theirs) in [(&mut self.aliases, &mut later.aliases), (&mut self.merges, &mut later.merges)] {
            let known = mine.len();
            if theirs.len() <= known {
                continue;
            }
            *mine = std::mem::take(theirs);
            for (from, to) in &mut Arc::make_mut(mine)[known..] {
                *from = f(from);
                *to = f(to);
            }
        }
    }
    /// Records a merge's `pairs` (another parent's name, the merged face's name): aliases, and the merged faces'
    /// history ([`Bodies::merged_faces`]).
    pub fn add_merges(&mut self, pairs: Vec<(Name, Name)>) {
        let pairs: Vec<(Name, Name)> = pairs.into_iter().filter(|(from, to)| from != to).collect();
        Arc::make_mut(&mut self.merges).extend(pairs.iter().cloned());
        self.add_aliases(pairs);
    }
    /// Notes what `feature` changed from `before`: each body it kept with a new shape, and each face of those whose
    /// name it kept on another surface when `faces` (a direct edit's: live USER-FLOW-3 s286, a Union lights for its
    /// part; s387, a Draft for its face). (Faces only for those: a Boolean's rebuilt faces aren't each read again.)
    pub fn note_changes(&mut self, before: &[Arc<Body>], feature: FeatureId, faces_too: bool) {
        let old: HashMap<&BodyId, &Arc<Body>> = before.iter().map(|b| (&b.id, b)).collect();
        let (mut bodies, mut faces) = (Vec::new(), Vec::new());
        for b in &self.v {
            let Some(o) = old.get(&b.id) else { continue };
            if Arc::ptr_eq(b, o) || b.shape.is_same(&o.shape) {
                continue;
            }
            bodies.push((b.id.clone(), feature));
            if !faces_too {
                continue;
            }
            let was: HashMap<&Name, usize> = o.faces.iter().enumerate().map(|(i, n)| (n, i)).collect();
            let (now_f, old_f) = (b.shape.faces(), o.shape.faces());
            for (i, n) in b.faces.iter().enumerate() {
                let (Some(&j), Some(x)) = (was.get(n), now_f.get(i)) else { continue };
                // (A face only moved with its body keeps its TShape: a Transform lights for the part, not each face.)
                let Some(y) = old_f.get(j).filter(|y| !x.is_partner(y)) else { continue };
                if n.creator() != Some(feature) && !same_surface(x, y) {
                    faces.push((n.clone(), feature));
                }
            }
        }
        if !bodies.is_empty() {
            Arc::make_mut(&mut self.modified).extend(bodies);
        }
        if !faces.is_empty() {
            Arc::make_mut(&mut self.reshaped).extend(faces);
        }
    }
    /// The bodies `feature` made of `sources` keep what had changed those (live ev1214-session-boolean s153: a part
    /// intersected from a Union's lights that Union too).
    pub fn inherit_changes(&mut self, sources: &[BodyId], feature: FeatureId) {
        let mut from: Vec<FeatureId> = Vec::new();
        for (b, f) in self.modified.iter() {
            if sources.contains(b) && !from.contains(f) {
                from.push(*f);
            }
        }
        if from.is_empty() {
            return;
        }
        let made: Vec<BodyId> = self.v.iter().filter(|b| b.id.feature == feature).map(|b| b.id.clone()).collect();
        Arc::make_mut(&mut self.modified).extend(made.iter().flat_map(|b| from.iter().map(|f| (b.clone(), *f))));
    }
    /// Brings the other names and the changes noted to what they are after `now` instead of `before`, which this was
    /// made from: `now`'s and those added since `before`. False when one of `before`'s was changed since.
    pub fn follow_notes(&mut self, before: &Bodies, now: &Bodies) -> bool {
        fn follow<T: Clone + PartialEq>(list: &mut Arc<Vec<T>>, before: &Arc<Vec<T>>, now: &Arc<Vec<T>>) -> bool {
            if Arc::ptr_eq(before, now) {
                return true;
            }
            if Arc::ptr_eq(list, before) {
                *list = now.clone();
                return true;
            }
            let Some(added) = list.strip_prefix(before.as_slice()) else { return false };
            *list = if added.is_empty() { now.clone() } else { Arc::new([now.as_slice(), added].concat()) };
            true
        }
        follow(&mut self.aliases, &before.aliases, &now.aliases)
            && follow(&mut self.merges, &before.merges, &now.merges)
            && follow(&mut self.modified, &before.modified, &now.modified)
            && follow(&mut self.reshaped, &before.reshaped, &now.reshaped)
    }
    /// (a body, a feature that changed it after it was made) for each change [`Bodies::note_changes`] noted.
    pub fn modified(&self) -> &[(BodyId, FeatureId)] {
        &self.modified
    }
    /// (a face's name, a feature that gave it another surface) for each [`Bodies::note_changes`] noted.
    pub fn reshaped_faces(&self) -> Vec<(TopoName, FeatureId)> {
        self.reshaped.iter().map(|(n, f)| ((**n).clone(), *f)).collect()
    }
    /// Puts `v` in place of the bodies, as a new list would (no reads noted from here on), keeping the other names
    /// faces go by.
    pub fn set_all(&mut self, v: Vec<Arc<Body>>) {
        self.v = v;
        self.reads = None;
    }
    /// Every body, member and note under the id `of` gives for its own.
    fn renumber(&mut self, of: &impl Fn(&BodyId) -> BodyId) {
        for b in &mut self.v {
            let members = b.composite.iter().flat_map(|c| &c.members);
            if of(&b.id) == b.id && members.clone().all(|m| of(m) == *m) {
                continue;
            }
            let mut moved = b.with_id(of(&b.id));
            if let Some(c) = &mut moved.composite {
                c.members.iter_mut().for_each(|m| *m = of(m));
            }
            *b = Arc::new(moved);
        }
        if self.modified.iter().any(|(id, _)| of(id) != *id) {
            Arc::make_mut(&mut self.modified).iter_mut().for_each(|(id, _)| *id = of(id));
        }
    }
    /// Takes the bodies out, keeping the other names faces go by.
    pub fn take_all(&mut self) -> Vec<Arc<Body>> {
        self.reads = None;
        std::mem::take(&mut self.v)
    }
    fn find_named(&self, kind: LookupKind, n: &TopoName) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        // (An open composite's entities are its members': features change the members, never the composite.)
        for (bi, b) in self.v.iter().enumerate().filter(|(_, b)| b.composite.as_ref().is_none_or(|c| c.closed)) {
            let found = match kind {
                LookupKind::Face => b.find_faces(n),
                LookupKind::Edge => b.find_edges(n),
                LookupKind::Vertex => b.find_vertices(n),
            };
            out.extend(found.into_iter().map(|i| (bi, i)));
        }
        out
    }
    /// Puts `b` in place of body `i` (the regenerator's own bookkeeping, not features).
    pub fn replace_untracked(&mut self, i: usize, b: Arc<Body>) {
        self.v[i] = b;
    }
    /// Index of the body with id `id` (ids are no read: an input whose body ids differ is never reused).
    pub fn position_id(&self, id: &BodyId) -> Option<usize> {
        self.v.iter().position(|b| &b.id == id)
    }
    /// The bodies without noting a read (the regenerator's own bookkeeping, not features).
    pub fn untracked(&self) -> &[Arc<Body>] {
        &self.v
    }
    pub fn push(&mut self, b: Arc<Body>) {
        self.v.push(b);
    }
    /// (Positions are no read: an input whose body ids differ is never reused.)
    pub fn insert(&mut self, i: usize, b: Arc<Body>) {
        self.v.insert(i, b);
    }
    /// Removes body `i`, a read of it.
    pub fn remove(&mut self, i: usize) -> Arc<Body> {
        if let Some(r) = &self.reads {
            r.read(&self.v[i]);
        }
        self.v.remove(i)
    }
    /// Removes the bodies with these ids, a read of each.
    pub fn remove_ids(&mut self, ids: &[BodyId]) {
        while let Some(i) = self.v.iter().position(|b| ids.contains(&b.id)) {
            self.remove(i);
        }
    }
    /// Notes the solids found touching `tools` (found again when the evaluation is reused).
    pub fn note_scope(&self, tools: Vec<Shape>, ids: Vec<BodyId>, exact: bool) {
        if let Some(r) = &self.reads {
            r.scopes.lock().push((tools, ids, exact));
        }
    }
    /// The bounds of all the bodies (noted, compared with a new input's when the evaluation is reused).
    pub fn bounds(&self) -> Option<(DVec3, DVec3)> {
        let b = self.bounds_untracked();
        if let Some(r) = &self.reads {
            *r.bounds.lock() = Some(b);
        }
        b
    }
    pub fn bounds_untracked(&self) -> Option<(DVec3, DVec3)> {
        let mut acc: Option<(DVec3, DVec3)> = None;
        for b in &self.v {
            if let Ok(bb) = b.shape.bounding_box(false) {
                acc = Some(match acc {
                    None => (bb.min, bb.max),
                    Some((a, c)) => (a.min(bb.min), c.max(bb.max)),
                });
            }
        }
        acc
    }
    pub fn retain(&mut self, f: impl FnMut(&Arc<Body>) -> bool) {
        self.all();
        self.v.retain(f);
    }
    pub fn extend(&mut self, it: impl IntoIterator<Item = Arc<Body>>) {
        self.v.extend(it);
    }
    pub fn append(&mut self, other: &mut Vec<Arc<Body>>) {
        self.v.append(other);
    }
    pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, Arc<Body>> {
        self.all();
        self.v.iter_mut()
    }
    pub fn to_vec(&self) -> Vec<Arc<Body>> {
        self.all();
        self.v.clone()
    }
}

impl std::ops::Deref for Bodies {
    type Target = [Arc<Body>];
    fn deref(&self) -> &[Arc<Body>] {
        self.all();
        &self.v
    }
}

impl std::ops::DerefMut for Bodies {
    fn deref_mut(&mut self) -> &mut [Arc<Body>] {
        self.all();
        &mut self.v
    }
}

impl std::ops::Index<usize> for Bodies {
    type Output = Arc<Body>;
    fn index(&self, i: usize) -> &Arc<Body> {
        let b = &self.v[i];
        if let Some(r) = &self.reads {
            r.read(b);
        }
        b
    }
}

impl std::ops::IndexMut<usize> for Bodies {
    fn index_mut(&mut self, i: usize) -> &mut Arc<Body> {
        if let Some(r) = &self.reads {
            r.read(&self.v[i]);
        }
        &mut self.v[i]
    }
}

impl<'a> IntoIterator for &'a Bodies {
    type Item = &'a Arc<Body>;
    type IntoIter = std::slice::Iter<'a, Arc<Body>>;
    fn into_iter(self) -> Self::IntoIter {
        self.all();
        self.v.iter()
    }
}

impl IntoIterator for Bodies {
    type Item = Arc<Body>;
    type IntoIter = std::vec::IntoIter<Arc<Body>>;
    fn into_iter(self) -> Self::IntoIter {
        self.all();
        self.v.into_iter()
    }
}

impl FromIterator<Arc<Body>> for Bodies {
    fn from_iter<I: IntoIterator<Item = Arc<Body>>>(it: I) -> Self {
        Bodies { v: it.into_iter().collect(), reads: None, aliases: Arc::default(), merges: Arc::default(), modified: Arc::default(), reshaped: Arc::default() }
    }
}

impl From<Vec<Arc<Body>>> for Bodies {
    fn from(v: Vec<Arc<Body>>) -> Self {
        Bodies { v, reads: None, aliases: Arc::default(), merges: Arc::default(), modified: Arc::default(), reshaped: Arc::default() }
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Context {
    /// The studio's planar faces keep OCCT's plane x ([`crate::partstudio::PartStudio::legacy_face_frames`]).
    pub legacy_face_frames: bool,
    /// The studio's tilted planar faces keep x = Z × n ([`crate::partstudio::PartStudio::legacy_tilted_face_frames`]).
    pub legacy_tilted_face_frames: bool,
    /// The studio's sketches on construction planes keep the planes' own frames
    /// ([`crate::partstudio::PartStudio::legacy_plane_sketch_frames`]).
    pub legacy_plane_sketch_frames: bool,
    /// The studio's sketch regions' edges run their loops' way ([`crate::partstudio::PartStudio::legacy_edge_directions`]).
    pub legacy_edge_directions: bool,
    /// The studio's part patterns' Add with a merge scope leaves the seeds apart
    /// ([`crate::partstudio::PartStudio::legacy_pattern_seeds`]).
    pub legacy_pattern_seeds: bool,
    /// The studio's part patterns' Remove and Intersect leave the seeds as they are
    /// ([`crate::partstudio::PartStudio::legacy_remove_seeds`]).
    pub legacy_remove_seeds: bool,
    /// The studio's sketches on a moved part's faces take the frame from the face where it is now
    /// ([`crate::partstudio::PartStudio::legacy_moved_face_frames`]).
    pub legacy_moved_face_frames: bool,
    /// The studio's revolved faces' axis connectors along the revolve's axis
    /// ([`crate::partstudio::PartStudio::legacy_revolve_axes`]).
    pub legacy_revolve_axes: bool,
    /// The studio's Subtracts leave their tools' faces in the targets under the tools' names
    /// ([`crate::partstudio::PartStudio::legacy_cut_face_names`]).
    pub legacy_cut_face_names: bool,
    /// The studio's revolves' edges run the kernel's ways
    /// ([`crate::partstudio::PartStudio::legacy_revolve_edge_directions`]).
    pub legacy_revolve_edge_directions: bool,
    pub bodies: Bodies,
    pub sketches: Vec<Arc<SketchResult>>,
    /// Sketches a Derived feature brought in from its source: (the Derived
    /// feature, the source sketch's feature id, which the copy keeps).
    pub derived_sketches: Vec<(FeatureId, FeatureId)>,
    /// Sketch copies a Feature pattern made (live L41): (the pattern, the
    /// copy's own id). The copies follow the pattern's visibility.
    pub sketch_copies: Vec<(FeatureId, FeatureId)>,
    /// Sketches FeatureScript brought in or copied for its own use, never
    /// shown (std Form's flat sketches: a form's "Form profile").
    pub hidden_sketches: Vec<FeatureId>,
    pub planes: Vec<PlaneEntity>,
    pub defaults: Defaults,
    pub connectors: Vec<Connector>,
    /// Mate connectors' owner parts: a connector moves with its owner
    /// (mateConnector.fs "Owner entity"; a Transform of the part).
    pub connector_owners: Vec<(Reference, BodyId)>,
    /// Edges a Boolean's union made (between faces of different parts, on none of their edges): that Boolean's in
    /// their labels, live's "Edge of Boolean 1" where the faces' latest creator would say Extrude 2 (live
    /// ev1212-bool-union-then-chamfer-undo-redo s136).
    #[serde(default)]
    pub edge_owners: Vec<(Reference, FeatureId)>,
    /// The edges Fillets and Chamfers rounded, in the order they were picked: a side's edges start by its last rounded
    /// one (live hm1227-asm-mc-spline-sides).
    #[serde(default)]
    pub rounded_edges: Vec<(FeatureId, Name)>,
    pub points: Vec<PointEntity>,
    pub variables: BTreeMap<String, Quantity>,
    /// Query variables by name (Query variable feature), as persistent references.
    pub query_variables: BTreeMap<String, Vec<Reference>>,
    pub next_part: usize,
    pub next_surface: usize,
    pub next_curve: usize,
    pub next_color: usize,
    // --- batch SM: sheet metal models and frame members ---
    /// Sheet metal models by body (see `crate::sheetmetal`).
    #[serde(with = "pairs")]
    pub sheet_metal: BTreeMap<BodyId, Arc<crate::sheetmetal::SheetMetalData>>,
    /// Flat patterns of sheet metal parts built by the standard library
    /// (custom/host/sheetmetal.rs), in live's placement.
    #[serde(with = "pairs")]
    pub sheet_metal_flats: BTreeMap<BodyId, Arc<crate::sheetmetal::FlatPattern>>,
    /// Frame members (frame segments, gussets, end caps) by body, for cut lists.
    #[serde(with = "pairs")]
    pub frame_members: BTreeMap<BodyId, Arc<super::features::frames::FrameMember>>,
    /// Form tools tagged by Tag features (purpose Form), for sheet metal Form.
    pub form_tools: Vec<crate::sheetmetal::FormTool>,
    // --- end batch SM ---
    /// Holes made by Hole features (drawings' hole / thread callouts).
    pub holes: Vec<HoleRecord>,
    /// Each Revolve's axis as its axis entity is drawn (before Opposite direction): its faces' connectors point
    /// against it ([`super::implicit`]).
    #[serde(default)]
    pub revolve_axes: Vec<(FeatureId, DVec3)>,
    /// Images Decal features put on faces (std decalUtils.fs DecalData).
    pub decals: Vec<DecalRecord>,
    /// Appearances features gave their parts (Import: the file's colours),
    /// linear RGBA; a part's own appearance (part properties) wins.
    #[serde(with = "pairs")]
    pub part_appearance: BTreeMap<BodyId, [f32; 4]>,
    /// Appearances features gave single faces (Import), by body and face
    /// name: the body's faces descending from it keep it. Linear RGBA.
    pub face_appearance: Vec<(BodyId, crate::naming::Name, [f32; 4])>,
    /// The part each split piece or pattern / mirror / transform copy came from, and whether it keeps that part's name
    /// (live appearance-1123 Q5: copies take their source's appearance, a Split's pieces its name too).
    #[serde(default, with = "pairs")]
    pub part_source: BTreeMap<BodyId, (BodyId, bool)>,
    /// FeatureScript attributes (`setAttribute`), kept from feature to
    /// feature (custom/host loads and saves them around each custom feature).
    #[serde(skip)]
    pub fs_attributes: Vec<(crate::reference::Reference, noshape_featurescript::Value)>,
    /// FeatureScript variables that aren't quantities (`setVariable(context, "t", <function>)`: cf-parametric-curve's
    /// Define Parameter), kept from feature to feature like the attributes.
    #[serde(skip)]
    pub fs_variables: BTreeMap<String, noshape_featurescript::Value>,
    /// Bodies FeatureScript keeps out of the Part Studio (std sheet metal's
    /// definition sheets): no part, no display; custom features see them
    /// through attribute queries only.
    pub fs_hidden_bodies: Vec<Arc<Body>>,
    /// Transient ids FeatureScript stored in attributes that must outlive the
    /// feature (std Form's tool bodies, kept in the walls' attributes).
    pub fs_transients: Vec<(Arc<str>, crate::reference::Reference)>,
    /// How many transient ids FeatureScript has handed out so far in this regeneration: the next feature's go on
    /// from there, so ids (and std's attribute ids made from them) never repeat across features, as Onshape's.
    pub fs_transient_next: usize,
    /// Sheet metal definition joints in the order they appeared (the std
    /// rebuild's: an edge by its end points and its faces' boxes, a rolled
    /// face by its box, in 0.1 µm): an entity a later feature changes, or an
    /// edge beside a face it cuts down, is new, as Onshape gives it a new
    /// transient id. The table letters follow it (live request 1604).
    pub sm_births: Vec<Vec<i64>>,
    /// Parts named from outside the studio (an imported file's names, a
    /// Derived source's): `renumber_default_names` leaves them as they are
    /// (live, qa5 NAME3).
    pub own_names: std::collections::BTreeSet<BodyId>,
    /// The moves Transforms made of each part since it was built (a copy's: its source's, then its own): a sketch on
    /// one of its faces is in the face's frame from before, moved with it, as Parasolid's surfaces keep theirs (live
    /// c2-sm-hem-plus's Sketch 3 on a face Transform 1 turned).
    #[serde(with = "pairs")]
    pub placements: BTreeMap<BodyId, DMat4>,
    /// Sketches on a sheet metal part's flat (live 2468) and the part: std's flat filters and opSMFlatOperation take
    /// their regions as the flat's.
    #[serde(default)]
    pub flat_sketches: BTreeMap<FeatureId, BodyId>,
    /// The numbers of the bodies each feature's Boolean changed and of the pieces it made ([`PieceNumbers`]), until a
    /// later feature picks one of them ([`Context::follow_pieces`]).
    #[serde(default)]
    pub piece_numbers: BTreeMap<FeatureId, PieceNumbers>,
}

/// A piece's number: this, 64 times its part's place in the parts list, and its own among the part's pieces (0: the part).
const PIECE: u32 = 10_000;
const PIECES_OF_A_PART: u32 = 64;
const PIECES_END: u32 = 20_000;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PieceNumbers {
    parts: std::collections::BTreeSet<u32>,
    made: std::collections::BTreeSet<u32>,
}

impl PieceNumbers {
    /// How far the numbers moved since `picked` was saved, if that is the only way all of it is found again: not where a
    /// part picked of is still one the feature changes (its piece is gone), nor where several pieces would do.
    fn moved(&self, picked: &std::collections::BTreeSet<u32>) -> Option<i64> {
        let part = |n: u32| (n - PIECE) / PIECES_OF_A_PART;
        if picked.iter().any(|n| self.parts.contains(&part(*n))) {
            return None;
        }
        let first = i64::from(*picked.first()?);
        let whole = |by: i64| self.made.iter().all(|m| (i64::from(PIECE)..i64::from(PIECES_END)).contains(&(i64::from(*m) - by)));
        let mut fits = self.made.iter().map(|m| i64::from(*m) - first).filter(|by| {
            let found = |n: &u32| u32::try_from(i64::from(*n) + by).is_ok_and(|n| self.made.contains(&n));
            by % i64::from(PIECES_OF_A_PART) == 0 && whole(*by) && picked.iter().all(found)
        });
        let by = fits.next()?;
        fits.next().is_none().then_some(by)
    }
}

/// A Decal's image on a face (std decalUtils.fs `DecalData`, the "decals"
/// attribute): a face point maps to image coordinates by `mapping` (meters
/// in the plane, or arc length and height on the cylinder), then by the UV
/// transform; the image covers UV [0, 1]².
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DecalRecord {
    pub feature: FeatureId,
    pub body: BodyId,
    pub face: crate::naming::Name,
    /// The image's file tab.
    pub image: String,
    /// Its encoded bytes (PNG / JPEG …), for display.
    pub image_bytes: Option<std::sync::Arc<Vec<u8>>>,
    pub mapping: DecalMapping,
    /// TransformUV: uv = translation + linear · local.
    pub uv_linear: [[f64; 2]; 2],
    pub uv_translation: [f64; 2],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum DecalMapping {
    /// Local coordinates along `x` and `y` from `origin`.
    Planar { origin: DVec3, x: DVec3, y: DVec3, z: DVec3 },
    /// Arc length round `z` from `x` (radius · angle) and height along `z`.
    Cylindrical { origin: DVec3, x: DVec3, y: DVec3, z: DVec3, radius: f64 },
}

impl DecalRecord {
    /// Image coordinates of a point on the face (std getDecalUvSpacePosition).
    pub fn uv_at(&self, p: DVec3) -> [f64; 2] {
        let local = match &self.mapping {
            DecalMapping::Planar { origin, x, y, .. } => [(p - *origin).dot(*x), (p - *origin).dot(*y)],
            DecalMapping::Cylindrical { origin, x, y, z, radius } => {
                let d = p - *origin;
                let r = d.normalize_or_zero();
                let mut theta = r.dot(*y).atan2(r.dot(*x));
                if self.uv_translation[0] <= 0.0 && theta < 0.0 {
                    theta += std::f64::consts::TAU;
                } else if self.uv_translation[0] >= 1.0 && theta > 0.0 {
                    theta -= std::f64::consts::TAU;
                }
                [theta * radius, d.dot(*z)]
            }
        };
        let l = &self.uv_linear;
        [self.uv_translation[0] + l[0][0] * local[0] + l[0][1] * local[1], self.uv_translation[1] + l[1][0] * local[0] + l[1][1] * local[1]]
    }
}

/// One hole of a Hole feature: where it starts, its direction into the
/// material and its sizes (meters, radians).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HoleRecord {
    pub feature: FeatureId,
    pub start: DVec3,
    pub dir: DVec3,
    pub diameter: f64,
    /// Blind depth (None: through all / up to).
    pub depth: Option<f64>,
    pub through: bool,
    pub tap_drill: Option<f64>,
    pub tapped_depth: Option<f64>,
    /// Thread designation ("M6x1.0", "#10-24") and thread class ("6H").
    pub thread: Option<String>,
    pub thread_class: Option<String>,
    /// Counterbore (diameter, depth), countersink (diameter, angle).
    pub cbore: Option<(f64, f64)>,
    pub csink: Option<(f64, f64)>,
    /// Inch hole standard (callout values in inches).
    pub inch: bool,
    /// Fit tolerance of the diameter (callout "⌀6.350 H7 +0.015/−0.000").
    pub diameter_fit: Option<crate::fits::HoleFit>,
    /// The hole runs out of the last part it cuts (the Part Studio callout
    /// then reads THRU, live dialogs/hole-30).
    pub exits: bool,
    /// The parts it cuts (the Hole table lists the hole under each).
    pub parts: Vec<BodyId>,
    /// Drill tip angle (None: flat).
    pub tip_angle: Option<f64>,
    /// The feature pattern that copied it (still its Hole feature's hole).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pattern: Option<FeatureId>,
}

impl HoleRecord {
    /// Is a circle of `radius` centered at `center` part of this hole
    /// (on its axis, with one of its diameters)?
    pub fn matches_circle(&self, center: DVec3, radius: f64, tol: f64) -> bool {
        let v = center - self.start;
        let off = (v - self.dir * v.dot(self.dir)).length();
        let d = radius * 2.0;
        let sizes = [Some(self.diameter), self.tap_drill, self.cbore.map(|c| c.0), self.csink.map(|c| c.0)];
        off < tol && sizes.iter().flatten().any(|s| (s - d).abs() < tol.max(1e-7))
    }
}

impl Context {
    /// The x of a sketch or evPlane on a planar face of plane `pl`, by the rules the studio was saved under.
    pub fn planar_face_x(&self, pl: &noshape_kernel::Plane) -> DVec3 {
        let n = pl.unit_normal();
        if self.legacy_face_frames {
            pl.unit_x()
        } else if self.legacy_tilted_face_frames {
            PlaneFrame::face_x_1897(n)
        } else {
            PlaneFrame::face_x(n)
        }
    }

    /// Everything but the bodies the same as `o` (an evaluation's other inputs, for reusing it): shared parts by
    /// identity, values by equality; FeatureScript attributes only when both have none. Every field is named here, so
    /// a new one has to say how it compares.
    pub fn same_but_bodies(&self, o: &Context) -> bool {
        let Context {
            legacy_face_frames,
            legacy_tilted_face_frames,
            legacy_plane_sketch_frames,
            legacy_edge_directions,
            legacy_pattern_seeds,
            legacy_remove_seeds,
            legacy_moved_face_frames,
            legacy_revolve_axes,
            legacy_cut_face_names,
            legacy_revolve_edge_directions,
            bodies: _,
            sketches,
            derived_sketches,
            sketch_copies,
            hidden_sketches,
            planes,
            defaults,
            connectors,
            connector_owners,
            edge_owners,
            rounded_edges,
            points,
            variables,
            query_variables,
            next_part,
            next_surface,
            next_curve,
            next_color,
            sheet_metal,
            sheet_metal_flats,
            frame_members,
            form_tools,
            holes,
            revolve_axes,
            decals,
            part_appearance,
            face_appearance,
            part_source,
            fs_attributes,
            fs_variables,
            fs_hidden_bodies,
            fs_transients,
            fs_transient_next,
            sm_births,
            own_names,
            placements,
            flat_sketches,
            piece_numbers,
        } = self;
        fn same_arcs<T>(a: &[Arc<T>], b: &[Arc<T>]) -> bool {
            a.len() == b.len() && a.iter().zip(b).all(|(x, y)| Arc::ptr_eq(x, y))
        }
        fn same_map<K: PartialEq, V>(a: &BTreeMap<K, Arc<V>>, b: &BTreeMap<K, Arc<V>>) -> bool {
            a.len() == b.len() && a.iter().zip(b).all(|((k, v), (l, w))| k == l && Arc::ptr_eq(v, w))
        }
        *legacy_face_frames == o.legacy_face_frames
            && *legacy_tilted_face_frames == o.legacy_tilted_face_frames
            && *legacy_plane_sketch_frames == o.legacy_plane_sketch_frames
            && *legacy_edge_directions == o.legacy_edge_directions
            && *legacy_pattern_seeds == o.legacy_pattern_seeds
            && *legacy_remove_seeds == o.legacy_remove_seeds
            && *legacy_moved_face_frames == o.legacy_moved_face_frames
            && *legacy_revolve_axes == o.legacy_revolve_axes
            && *legacy_cut_face_names == o.legacy_cut_face_names
            && *legacy_revolve_edge_directions == o.legacy_revolve_edge_directions
            && same_arcs(sketches, &o.sketches)
            && *derived_sketches == o.derived_sketches
            && *sketch_copies == o.sketch_copies
            && *hidden_sketches == o.hidden_sketches
            && *planes == o.planes
            && *defaults == o.defaults
            && *connectors == o.connectors
            && *connector_owners == o.connector_owners
            && *edge_owners == o.edge_owners
            && *rounded_edges == o.rounded_edges
            && *points == o.points
            && *variables == o.variables
            && *query_variables == o.query_variables
            && (*next_part, *next_surface, *next_curve, *next_color) == (o.next_part, o.next_surface, o.next_curve, o.next_color)
            && same_map(sheet_metal, &o.sheet_metal)
            && same_map(sheet_metal_flats, &o.sheet_metal_flats)
            && same_map(frame_members, &o.frame_members)
            && form_tools.is_empty()
            && o.form_tools.is_empty()
            && *holes == o.holes
            && *revolve_axes == o.revolve_axes
            && *decals == o.decals
            && *part_appearance == o.part_appearance
            && *face_appearance == o.face_appearance
            && *part_source == o.part_source
            && fs_attributes.is_empty()
            && o.fs_attributes.is_empty()
            && fs_variables.is_empty()
            && o.fs_variables.is_empty()
            && same_arcs(fs_hidden_bodies, &o.fs_hidden_bodies)
            && *fs_transients == o.fs_transients
            && *fs_transient_next == o.fs_transient_next
            && *sm_births == o.sm_births
            && *own_names == o.own_names
            && *placements == o.placements
            && *flat_sketches == o.flat_sketches
            && *piece_numbers == o.piece_numbers
    }

    pub fn body(&self, id: &BodyId) -> Option<&Arc<Body>> {
        self.bodies.iter().find(|b| &b.id == id)
    }

    /// A part property a custom feature set with `setProperty` (live's propertySource 2: a wire clip's Description),
    /// by FeatureScript's PropertyType name ("DESCRIPTION", "PART_NUMBER"), as text.
    pub fn feature_property(&self, body: &BodyId, kind: &str) -> Option<String> {
        let r = Reference::Body(body.clone());
        let (_, v) = self.fs_attributes.iter().rev().find(|(e, v)| *e == r && v.get("name").get("property").as_str().as_deref() == Some(kind) && v.get("name").get("custom").is_undefined())?;
        v.get("attribute").as_str().map(|s| s.to_string())
    }

    /// A sketch's result: of its pieces, the one holding its regions first.
    pub fn sketch(&self, f: FeatureId) -> Option<&Arc<SketchResult>> {
        self.sketches.iter().find(|s| s.feature == f && s.holds_sheet()).or_else(|| self.sketches.iter().find(|s| s.feature == f))
    }

    /// `n` by the sketch regions there are now, where it says one the sketch no longer has and finds nothing so: a whole
    /// sketch's ends are named by its regions of the day, and a size that makes its curves cross gives them others.
    pub fn name_now(&self, kind: LookupKind, n: &TopoName) -> Option<TopoName> {
        let region = |n: &TopoName| match n {
            TopoName::Face { role: Role::CapStart(Some(s @ Source::Region { .. })) | Role::CapEnd(Some(s @ Source::Region { .. })) | Role::Profile(s @ Source::Region { .. }), .. } => Some(s.clone()),
            _ => None,
        };
        if !n.look(|n| if region(n).is_some() { Look::Found } else { Look::Inside }) {
            return None;
        }
        let exact = |n: &TopoName| self.bodies.v.iter().any(|b| b.has_exact(n));
        if exact(n) {
            return None;
        }
        let now = n.renamed_throughout(&|n| {
            let Source::Region { sketch, key } = region(n)? else { return None };
            let (s, id) = (self.sketch(sketch)?, super::eval::decode_region_key(&key)?);
            if s.regions.iter().chain(&s.split).any(|r| r.id == id) {
                return None;
            }
            let key = super::eval::encode_region_key(&noshape_sketch::regions::find_region_in(&s.regions, &id)?.id);
            let mut n = n.clone();
            if let TopoName::Face { role: Role::CapStart(Some(s)) | Role::CapEnd(Some(s)) | Role::Profile(s), .. } = &mut n {
                *s = Source::Region { sketch, key };
            }
            Some(Arc::new(n))
        })?;
        let found = |n: &TopoName| !self.bodies.find_untracked(kind, n).is_empty();
        if !exact(&now) && (found(n) || !found(&now)) {
            return None;
        }
        self.bodies.note_lookup(kind, n);
        Some(now)
    }

    /// The piece of a sketch holding an entity's body.
    pub fn sketch_holding(&self, f: FeatureId, entity: u32) -> Option<&Arc<SketchResult>> {
        self.sketches.iter().find(|s| s.feature == f && s.holds(entity))
    }

    /// The sketch bodies references stand for, by piece (`sketches` index): a whole sketch all its pieces' bodies, a
    /// sketch body itself, a curve or its end its wire, a point its point body (a curve's end its curve's wire), a
    /// region or its edges the sheet.
    pub fn sketch_bodies_of(&self, refs: &[Reference]) -> Vec<(usize, SketchBodies)> {
        let mut out: Vec<(usize, SketchBodies)> = Vec::new();
        let mut add = |i: usize, entity: Option<u32>| {
            let at = match out.iter().position(|(j, _)| *j == i) {
                Some(at) => at,
                None => {
                    out.push((i, SketchBodies::default()));
                    out.len() - 1
                }
            };
            match entity {
                Some(e) => {
                    out[at].1.entities.insert(e);
                }
                None => out[at].1.sheet = true,
            }
        };
        let piece = |f: FeatureId, e: u32| self.sketches.iter().position(|s| s.feature == f && s.holds(e));
        let sheet = |f: FeatureId| self.sketches.iter().position(|s| s.feature == f && s.holds_sheet() && !s.regions.is_empty());
        for r in refs {
            match r {
                Reference::Sketch(f) => {
                    for (i, s) in self.sketches.iter().enumerate().filter(|(_, s)| s.feature == *f) {
                        let held = s.held();
                        for e in held.entities {
                            add(i, Some(e));
                        }
                        if held.sheet {
                            add(i, None);
                        }
                    }
                }
                Reference::SketchBody { sketch, entity: None } | Reference::SketchRegion { sketch, .. } | Reference::SketchRegionEdge { sketch, .. } => {
                    if let Some(i) = sheet(*sketch) {
                        add(i, None);
                    }
                }
                Reference::SketchBody { sketch, entity: Some(e) } | Reference::SketchEntity { sketch, entity: e } | Reference::SketchCurveEnd { sketch, entity: e, .. } => {
                    let Some(i) = piece(*sketch, *e) else { continue };
                    let s = &self.sketches[i];
                    // A point that is only curves' ends: the first of those curves' wire.
                    let body = match s.curve_end_points().contains(e) {
                        true => s.sketch.entities().find(|c| s.holds(c.id.0) && c.endpoints().is_some_and(|(a, b)| a.0 == *e || b.0 == *e)).map(|c| c.id.0),
                        false => Some(*e),
                    };
                    if let Some(b) = body {
                        add(i, Some(b));
                    }
                }
                _ => {}
            }
        }
        out
    }

    /// Splits `take` of piece `i`'s bodies off into a piece of their own (the same sketch, at the end of `sketches`);
    /// `i` itself when it holds no others. The piece holding them.
    pub fn split_sketch(&mut self, i: usize, take: &SketchBodies) -> usize {
        let held = self.sketches[i].held();
        let taken = SketchBodies { entities: held.entities.intersection(&take.entities).copied().collect(), sheet: held.sheet && take.sheet };
        let rest = SketchBodies { entities: held.entities.difference(&take.entities).copied().collect(), sheet: held.sheet && !take.sheet };
        if rest.entities.is_empty() && !rest.sheet {
            return i;
        }
        let mut kept = (*self.sketches[i]).clone();
        kept.bodies = Some(rest);
        let mut piece = (*self.sketches[i]).clone();
        piece.bodies = Some(taken);
        self.sketches[i] = Arc::new(kept);
        self.sketches.push(Arc::new(piece));
        self.sketches.len() - 1
    }

    /// Deletes sketch bodies (live opDeleteBodies on some of a sketch's: those only); a piece left with none goes.
    pub fn delete_sketch_bodies(&mut self, bodies: &[(usize, SketchBodies)]) {
        let mut gone = Vec::new();
        for (i, take) in bodies {
            let held = self.sketches[*i].held();
            let rest = SketchBodies { entities: held.entities.difference(&take.entities).copied().collect(), sheet: held.sheet && !take.sheet };
            if rest.entities.is_empty() && !rest.sheet {
                gone.push(*i);
                continue;
            }
            let mut kept = (*self.sketches[*i]).clone();
            kept.bodies = Some(rest);
            self.sketches[*i] = Arc::new(kept);
        }
        let mut i = 0;
        self.sketches.retain(|_| {
            i += 1;
            !gone.contains(&(i - 1))
        });
    }

    /// The pieces cut off parts, each with the part it is of.
    pub fn pieces(&self) -> Vec<(BodyId, BodyId)> {
        self.part_source.iter().filter(|(_, (_, cut))| *cut).map(|(piece, (part, _))| (piece.clone(), part.clone())).collect()
    }

    /// `piece` was cut off `part`: it shows that part's name and appearance until it has its own, and the colour a feature
    /// gave the part up to now (live split-names-1227: a feature that colours one piece later changes that one only).
    pub fn piece_of(&mut self, piece: &BodyId, part: &BodyId) {
        self.part_source.insert(piece.clone(), (part.clone(), true));
        if let Some(c) = self.part_appearance.get(part).copied() {
            self.part_appearance.insert(piece.clone(), c);
        }
    }

    /// The id of the `own`th piece `feature` cuts off the part at `place` in the parts list.
    pub fn new_piece(&mut self, feature: FeatureId, place: usize, own: usize) -> BodyId {
        let index = PIECE + place as u32 * PIECES_OF_A_PART + own as u32;
        self.piece_numbers.entry(feature).or_default().made.insert(index);
        BodyId { feature, index }
    }

    /// Notes the parts `feature`'s Boolean works on, by their places in the list.
    pub fn note_cut_parts(&mut self, feature: FeatureId, places: &[usize]) {
        self.piece_numbers.entry(feature).or_default().parts.extend(places.iter().map(|p| *p as u32));
    }

    /// This context with the pieces `params` picks under the numbers they were saved with: a feature before the cut that
    /// makes a part more or less than it did moves them (Infento's Extrude 51). The first pick of a cut's pieces decides.
    pub fn follow_pieces(&self, params: &crate::params::ParamValues) -> Option<Context> {
        use crate::params::{ParamValue, ParamValues};
        use std::collections::BTreeSet;
        fn walk(p: &ParamValues, picked: &mut BTreeMap<FeatureId, BTreeSet<u32>>) {
            for v in p.0.values() {
                match v {
                    ParamValue::Query(q) => {
                        for r in q.iter() {
                            if let Reference::Body(id) = r
                                && (PIECE..PIECES_END).contains(&id.index)
                            {
                                picked.entry(id.feature).or_default().insert(id.index);
                            }
                        }
                    }
                    ParamValue::Array(items) => items.iter().for_each(|i| walk(i, picked)),
                    _ => {}
                }
            }
        }
        if self.piece_numbers.is_empty() {
            return None;
        }
        let mut picked = BTreeMap::new();
        walk(params, &mut picked);
        let mut out: Option<Context> = None;
        for (feature, picked) in picked {
            let Some(numbers) = self.piece_numbers.get(&feature) else { continue };
            let by = if picked.is_subset(&numbers.made) { 0 } else {
                let Some(by) = numbers.moved(&picked) else { continue };
                by
            };
            let out = out.get_or_insert_with(|| self.clone());
            out.piece_numbers.remove(&feature);
            if by != 0 {
                out.renumber_pieces(feature, by);
            }
        }
        out
    }

    fn renumber_pieces(&mut self, feature: FeatureId, by: i64) {
        let of = |id: &BodyId| {
            let moved = id.feature == feature && (PIECE..PIECES_END).contains(&id.index);
            if moved { BodyId { feature, index: (i64::from(id.index) - by) as u32 } } else { id.clone() }
        };
        fn keys<V>(m: &mut BTreeMap<BodyId, V>, of: impl Fn(&BodyId) -> BodyId) {
            *m = std::mem::take(m).into_iter().map(|(k, v)| (of(&k), v)).collect();
        }
        let refs = |r: &mut Reference| {
            if let Reference::Body(id) = r {
                *id = of(id);
            }
        };
        self.bodies.renumber(&of);
        keys(&mut self.sheet_metal, of);
        keys(&mut self.sheet_metal_flats, of);
        keys(&mut self.frame_members, of);
        keys(&mut self.part_appearance, of);
        keys(&mut self.part_source, of);
        keys(&mut self.placements, of);
        self.part_source.values_mut().for_each(|(from, _)| *from = of(from));
        self.own_names = self.own_names.iter().map(of).collect();
        self.flat_sketches.values_mut().for_each(|id| *id = of(id));
        self.face_appearance.iter_mut().for_each(|(id, ..)| *id = of(id));
        self.decals.iter_mut().for_each(|d| d.body = of(&d.body));
        self.holes.iter_mut().flat_map(|h| &mut h.parts).for_each(|id| *id = of(id));
        for (r, owner) in &mut self.connector_owners {
            refs(r);
            *owner = of(owner);
        }
        self.query_variables.values_mut().flatten().for_each(refs);
        self.fs_attributes.iter_mut().for_each(|(r, _)| refs(r));
        self.fs_transients.iter_mut().for_each(|(_, r)| refs(r));
    }

    /// Onshape numbers default names by list order ("Part 1", "Part 2", …):
    /// when a part goes, the ones after it move up (live "qa5 booleans": the
    /// old Part 3 becomes "Part 2"). Other names (renamed, derived, imported)
    /// are left alone but hold their place: a new part after an imported
    /// "Hole block" is "Part 2" (live de49-offset-thicken s30).
    pub fn renumber_default_names(&mut self) {
        let mut n = [0usize; 3];
        for b in self.bodies.iter_mut() {
            let (prefix, k) = match b.kind {
                BodyKind::Solid => ("Part ", 0),
                BodyKind::Surface => ("Surface ", 1),
                BodyKind::Wire | BodyKind::Point => ("Curve ", 2),
            };
            // Any kind's default name: a part turned into a sheet (Delete
            // face › Leave open) becomes "Surface n" (live request 1547, qa
            // BODY-NAME-BY-TYPE).
            let numbered = |p: &str| b.name.strip_prefix(p).is_some_and(|r| !r.is_empty() && r.bytes().all(|c| c.is_ascii_digit()));
            if b.composite.is_none() && self.own_names.contains(&b.id) {
                n[k] += 1;
                continue;
            }
            let default = b.composite.is_none() && ["Part ", "Surface ", "Curve "].into_iter().any(numbered);
            if !default {
                continue;
            }
            n[k] += 1;
            let want = format!("{prefix}{}", n[k]);
            if b.name != want {
                *b = Arc::new(b.renamed(want));
            }
        }
        (self.next_part, self.next_surface, self.next_curve) = (n[0], n[1], n[2]);
    }

    pub fn alloc_part_name(&mut self, kind: BodyKind) -> String {
        match kind {
            BodyKind::Solid => {
                self.next_part += 1;
                format!("Part {}", self.next_part)
            }
            BodyKind::Surface => {
                self.next_surface += 1;
                format!("Surface {}", self.next_surface)
            }
            BodyKind::Wire | BodyKind::Point => {
                self.next_curve += 1;
                format!("Curve {}", self.next_curve)
            }
        }
    }

    pub fn alloc_color(&mut self) -> usize {
        let c = self.next_color;
        self.next_color += 1;
        c
    }

    /// The colours taken from `start` on given again, in their order, to the bodies left: a feature's tools and the
    /// bodies it deleted spend none (live: a sheet metal part is the studio's first colour, std's thickened plate and
    /// definition surface gone).
    pub fn reuse_colours_from(&mut self, start: usize) {
        let mut taken: Vec<usize> = self.bodies.iter().map(|b| b.color).filter(|c| *c >= start).collect();
        taken.sort_unstable();
        taken.dedup();
        for b in self.bodies.iter_mut() {
            if let Some(i) = taken.iter().position(|c| *c == b.color)
                && start + i != b.color
            {
                *b = Arc::new(b.recoloured(start + i));
            }
        }
        self.next_color = start + taken.len();
    }

    /// World bounds of all bodies.
    pub fn bounds(&self) -> Option<(DVec3, DVec3)> {
        self.bodies.bounds()
    }
}

/// A body's names as stored: the pieces shown as one face share one Arc ([`join_face_names`], found by `Arc::ptr_eq`), so
/// each name is written once and a piece sharing an earlier one's as its index.
/// A map keyed by a struct ([`BodyId`]) as a list of pairs: JSON keys are strings only ([`super::persist`]).
mod pairs {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use std::collections::BTreeMap;

    pub fn serialize<S: Serializer, K: Serialize, V: Serialize>(map: &BTreeMap<K, V>, s: S) -> Result<S::Ok, S::Error> {
        s.collect_seq(map.iter())
    }

    pub fn deserialize<'de, D: Deserializer<'de>, K: Deserialize<'de> + Ord, V: Deserialize<'de>>(d: D) -> Result<BTreeMap<K, V>, D::Error> {
        Ok(Vec::<(K, V)>::deserialize(d)?.into_iter().collect())
    }
}

mod shared_names {
    use super::{Name, TopoName};
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use std::sync::Arc;

    #[derive(Serialize, Deserialize)]
    enum Entry<T> {
        Name(T),
        Same(u32),
    }

    pub fn serialize<S: Serializer>(names: &[Name], s: S) -> Result<S::Ok, S::Error> {
        let mut first = std::collections::HashMap::with_capacity(names.len());
        s.collect_seq(names.iter().enumerate().map(|(i, n)| match *first.entry(Arc::as_ptr(n)).or_insert(i as u32) {
            j if j as usize == i => Entry::Name(&**n),
            j => Entry::Same(j),
        }))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Name>, D::Error> {
        let entries = Vec::<Entry<TopoName>>::deserialize(d)?;
        let mut out: Vec<Name> = Vec::with_capacity(entries.len());
        for e in entries {
            let n = match e {
                Entry::Name(n) => Arc::new(n),
                Entry::Same(j) => out.get(j as usize).cloned().ok_or_else(|| serde::de::Error::custom("a shared name before its first"))?,
            };
            out.push(n);
        }
        Ok(out)
    }
}

/// Faces shown as one face ([`noshape_kernel::ShownTopology::faces_joined`]: pieces of one periodic surface OCCT split
/// only at its seam, a cut's helical strip round a cylinder) take one name, one Arc: the least of theirs, so it doesn't
/// depend on the pieces' order. Not in a studio saved before (its references name the pieces). True when any changed.
pub fn join_face_names(shape: &Shape, faces: &mut [Name]) -> bool {
    if noshape_kernel::legacy_topology() || faces.len() < 2 {
        return false;
    }
    let Ok(t) = shape.shown_topology() else { return false };
    if t.faces_joined.len() != faces.len() || t.faces_joined.iter().enumerate().all(|(i, &r)| r == i) {
        return false;
    }
    let mut changed = false;
    for root in 0..faces.len() {
        let group: Vec<usize> = (0..faces.len()).filter(|&i| t.faces_joined[i] == root).collect();
        if group.len() < 2 {
            continue;
        }
        let Some(least) = group.iter().map(|&i| faces[i].clone()).min() else { continue };
        for &i in &group {
            if !Arc::ptr_eq(&faces[i], &least) {
                faces[i] = least.clone();
                changed = true;
            }
        }
    }
    changed
}

/// Per edge, the first of the pieces shown as one edge with it ([`noshape_kernel::ShownTopology::joined`]): they share
/// its name. Not in a studio saved before (its references name the pieces).
pub fn joined_pieces(shape: &Shape) -> Vec<usize> {
    if noshape_kernel::legacy_topology() {
        return Vec::new();
    }
    shape.shown_topology().map(|t| t.joined).unwrap_or_default()
}
