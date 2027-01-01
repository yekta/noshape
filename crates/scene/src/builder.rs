//! Converts a [`StudioDisplay`] into a render [`Scene`] and a [`PickMap`]
//! translating pick ids back into persistent references.
//!
//! Geometry buffers are cached per `Arc<MeshBuffers>` and use local pick ids,
//! so a regeneration that keeps a body's tessellation re-uses its GPU data.
//! Hover and selection only rewrite the per-id state buffer, except for
//! invisible-but-pickable elements (vertices, sketch regions) whose highlight
//! overlays are rebuilt on demand.

use crate::palette as theme;
use crate::sketch_split::{SplitFor, SplitSketch, SplitView};
use crate::view_look;
use glam::DVec3;
use noshape_model::display::{BodyKind, PlaneDisplay, SharedMesh, SketchEntityState, StudioDisplay};
use noshape_model::reference::{FeatureId, Reference};
use noshape_render::renderer::Uploader;
use noshape_render::{Drawable, ImageData, ImageHandle, Ink, Instance, LineData, LineSegment, LinesHandle, MeshData, MeshHandle, PointData, PointSprite, PointsHandle, Scene, SilhouetteData, SilhouetteSegment, TexturedData, state};
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PickKind {
    Face,
    Edge,
    Vertex,
    Plane,
    Origin,
    SketchCurve,
    SketchPoint,
    SketchRegion,
    Connector,
}

impl PickKind {
    /// Higher wins when several candidates are under the cursor radius, in live's order (live/feel/3d.json
    /// "pick_priority": a sketch point over a sketch line over a mate connector over a vertex over an edge over the
    /// origin over a sketch region over a face over a plane).
    pub fn priority(self) -> i32 {
        match self {
            PickKind::SketchPoint => 8,
            PickKind::SketchCurve => 7,
            PickKind::Connector => 6,
            PickKind::Vertex => 5,
            PickKind::Edge => 4,
            PickKind::Origin => 3,
            PickKind::SketchRegion => 2,
            PickKind::Face => 1,
            PickKind::Plane => 0,
        }
    }
}

/// A kind's class for the viewport's pick: edges reach further over faces (and over a sketch region lying on one).
pub fn pick_class(kind: PickKind) -> noshape_render::PickClass {
    match kind {
        PickKind::Edge => noshape_render::PickClass::Edge,
        PickKind::Face | PickKind::SketchRegion => noshape_render::PickClass::Face,
        PickKind::Plane => noshape_render::PickClass::Plane,
        PickKind::Vertex => noshape_render::PickClass::Point,
        _ => noshape_render::PickClass::Other,
    }
}

#[derive(Clone, Debug)]
pub struct PickTarget {
    pub reference: Reference,
    pub kind: PickKind,
    /// World position hint (vertex position, region centroid...).
    pub anchor: Option<DVec3>,
}

#[derive(Clone, Debug, Default)]
pub struct PickMap {
    /// Runs of consecutive ids, ascending by their first id − 1: a body's faces, edges and vertices are shared with
    /// the previous build's while the body is unchanged ([`GpuCache`]'s `picks`: cloning every name each build took
    /// most of a scene build on a dialog's open and close).
    runs: Vec<(u32, PickRun)>,
    /// The targets pushed one by one (planes, sketches, connectors), in [`PickRun::Own`] runs.
    own: Vec<PickTarget>,
    len: u32,
    /// Ids by [`shallow_hash`] of their reference: one group per distinct reference (a custom feature's faces are
    /// named from earlier faces, recursively; cloning and hashing every name whole took most of a scene build).
    by_ref: HashMap<u64, IdGroups, std::hash::BuildHasherDefault<KeyHasher>>,
    /// Per pickable body, ascending: (its first face id − 1, face count, its first edge id − 1, its index in the
    /// display's bodies, edge count).
    bodies: Vec<(u32, u32, u32, usize, u32)>,
    /// Ids that win over others of their kind under the cursor (a spline's handle arm over the spline it runs
    /// along), ascending.
    boosted: Vec<u32>,
}

#[derive(Clone, Debug)]
enum PickRun {
    Shared(Arc<[PickTarget]>),
    /// `own[from..from + len]`.
    Own { from: usize, len: usize },
}

/// A body's pick targets and their [`shallow_hash`]es, kept across builds while its mesh lives and its names stay.
struct BodyPicks {
    faces: Arc<[PickTarget]>,
    edges: Arc<[PickTarget]>,
    vertices: Arc<[PickTarget]>,
    hashes: [Vec<u64>; 3],
}

impl BodyPicks {
    fn of(b: &noshape_model::display::BodyDisplay) -> Self {
        let faces: Arc<[PickTarget]> = b.face_refs.iter().map(|r| PickTarget { reference: r.clone(), kind: PickKind::Face, anchor: None }).collect();
        let edges: Arc<[PickTarget]> = b.edge_refs.iter().map(|r| PickTarget { reference: r.clone(), kind: PickKind::Edge, anchor: None }).collect();
        let vertices: Arc<[PickTarget]> = b
            .vertex_refs
            .iter()
            .enumerate()
            .map(|(i, r)| PickTarget { reference: r.clone(), kind: PickKind::Vertex, anchor: b.mesh.vertices.get(i).map(|p| DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64)) })
            .collect();
        let hashes = [&faces, &edges, &vertices].map(|ts| ts.iter().map(|t| shallow_hash(&t.reference)).collect());
        BodyPicks { faces, edges, vertices, hashes }
    }

    /// Whether these are `b`'s (same mesh, so the same vertex anchors): its names unchanged.
    fn matches(&self, b: &noshape_model::display::BodyDisplay) -> bool {
        let same = |ts: &[PickTarget], rs: &[Reference]| ts.len() == rs.len() && ts.iter().zip(rs).all(|(t, r)| t.reference == *r);
        same(&self.faces, &b.face_refs) && same(&self.edges, &b.edge_refs) && same(&self.vertices, &b.vertex_refs)
    }
}

/// The pick ids of one [`shallow_hash`]: one reference's (most), or groups of the references that share it.
#[derive(Clone, Debug)]
enum IdGroups {
    One(u32),
    Many(Vec<Vec<u32>>),
}

/// A fast multiply-rotate hasher for [`shallow_hash`] (SipHash's per-write cost dominated the scene build), also
/// keying the map by those hashes.
#[derive(Default)]
struct KeyHasher(u64);

impl KeyHasher {
    fn add(&mut self, w: u64) {
        self.0 = (self.0.rotate_left(5) ^ w).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
}

impl std::hash::Hasher for KeyHasher {
    fn write(&mut self, bytes: &[u8]) {
        for c in bytes.chunks(8) {
            let mut b = [0u8; 8];
            b[..c.len()].copy_from_slice(c);
            self.add(u64::from_le_bytes(b));
        }
    }
    fn write_u8(&mut self, n: u8) {
        self.add(n as u64);
    }
    fn write_u16(&mut self, n: u16) {
        self.add(n as u64);
    }
    fn write_u32(&mut self, n: u32) {
        self.add(n as u64);
    }
    fn write_u64(&mut self, n: u64) {
        self.add(n);
    }
    fn write_usize(&mut self, n: usize) {
        self.add(n as u64);
    }
    fn write_isize(&mut self, n: isize) {
        self.add(n as u64);
    }
    fn finish(&self) -> u64 {
        self.0
    }
}

/// A reference's hash from its first few levels only: equal references hash alike, and names that differ that
/// close to the top rarely collide.
fn shallow_hash(r: &Reference) -> u64 {
    use noshape_model::reference::{Role, Source, TopoName};
    use std::hash::{Hash, Hasher};
    const DEPTH: u32 = 4;
    fn source(s: &Source, h: &mut impl Hasher, depth: u32) {
        std::mem::discriminant(s).hash(h);
        match s {
            Source::Topo(n) => name(n, h, depth),
            other => other.hash(h),
        }
    }
    fn role(r: &Role, h: &mut impl Hasher, depth: u32) {
        std::mem::discriminant(r).hash(h);
        match r {
            Role::Side(s) | Role::Profile(s) => source(s, h, depth),
            Role::CapStart(s) | Role::CapEnd(s) => {
                if let Some(s) = s {
                    source(s, h, depth);
                }
            }
            Role::Blend(n) | Role::Generated(n) | Role::Offset(n) => name(n, h, depth),
            Role::New(i) | Role::Datum(i) => i.hash(h),
            Role::Copy { instance, of } => {
                instance.hash(h);
                name(of, h, depth);
            }
        }
    }
    fn name(n: &TopoName, h: &mut impl Hasher, depth: u32) {
        std::mem::discriminant(n).hash(h);
        let Some(d) = depth.checked_sub(1) else { return };
        match n {
            TopoName::Face { feature, role: r } => {
                feature.hash(h);
                role(r, h, d);
            }
            TopoName::Split { parent, by, ordinal } => {
                by.hash(h);
                ordinal.hash(h);
                name(parent, h, d);
            }
            TopoName::Edge { faces, ordinal } => {
                ordinal.hash(h);
                faces.iter().for_each(|f| name(f, h, d));
            }
            TopoName::Vertex { faces, ordinal } => {
                ordinal.hash(h);
                faces.len().hash(h);
                faces.iter().take(3).for_each(|f| name(f, h, d));
            }
            TopoName::Wire { feature, source: s } => {
                feature.hash(h);
                source(s, h, d);
            }
            TopoName::Boundary { face, ordinal } => {
                ordinal.hash(h);
                name(face, h, d);
            }
        }
    }
    let mut h = KeyHasher::default();
    std::mem::discriminant(r).hash(&mut h);
    match r {
        Reference::Face(n) | Reference::Edge(n) | Reference::Vertex(n) => name(n, &mut h, DEPTH),
        other => other.hash(&mut h),
    }
    h.finish()
}

impl PickMap {
    fn push(&mut self, t: PickTarget) -> u32 {
        let h = shallow_hash(&t.reference);
        self.own.push(t);
        match self.runs.last_mut() {
            Some((_, PickRun::Own { len, .. })) => *len += 1,
            _ => self.runs.push((self.len, PickRun::Own { from: self.own.len() - 1, len: 1 })),
        }
        self.len += 1;
        self.index(h, self.len);
        self.len
    }

    /// Appends a run of targets with their hashes, returning the base such that its `k`-th (1-based) has id
    /// `base + k`.
    fn extend(&mut self, targets: &Arc<[PickTarget]>, hashes: &[u64]) -> u32 {
        let base = self.len;
        if targets.is_empty() {
            return base;
        }
        self.runs.push((base, PickRun::Shared(targets.clone())));
        self.len += targets.len() as u32;
        for (k, &h) in hashes.iter().enumerate() {
            self.index(h, base + k as u32 + 1);
        }
        base
    }

    /// Files id `id` (already stored) under its reference's hash `h`.
    fn index(&mut self, h: u64, id: u32) {
        let Self { runs, own, by_ref, .. } = self;
        let at = |a: u32| target_in(runs, own, a).map(|t| &t.reference);
        let same = |a: u32| at(a) == at(id);
        match by_ref.entry(h) {
            std::collections::hash_map::Entry::Vacant(e) => {
                e.insert(IdGroups::One(id));
            }
            std::collections::hash_map::Entry::Occupied(mut e) => {
                let g = e.get_mut();
                match g {
                    IdGroups::One(a) => *g = if same(*a) { IdGroups::Many(vec![vec![*a, id]]) } else { IdGroups::Many(vec![vec![*a], vec![id]]) },
                    IdGroups::Many(groups) => match groups.iter_mut().find(|g| same(g[0])) {
                        Some(g) => g.push(id),
                        None => groups.push(vec![id]),
                    },
                }
            }
        }
    }
    pub fn get(&self, id: u32) -> Option<&PickTarget> {
        target_in(&self.runs, &self.own, id)
    }
    fn iter(&self) -> impl Iterator<Item = &PickTarget> {
        self.runs.iter().flat_map(|(_, r)| match r {
            PickRun::Shared(ts) => &ts[..],
            PickRun::Own { from, len } => &self.own[*from..from + len],
        })
    }
    /// The body (index in the display's bodies), face index and edge id base of face pick `id`.
    pub fn face_at(&self, id: u32) -> Option<(usize, usize, u32)> {
        let k = self.bodies.partition_point(|b| b.0 < id).checked_sub(1)?;
        let (base, count, edge_base, body, _) = self.bodies[k];
        (id > base && id - base <= count).then(|| (body, (id - base - 1) as usize, edge_base))
    }
    /// Each face and edge pick id's body (its slot + 1, 0 for other ids), for [`noshape_render::PickBuffer::pick_reaching`].
    /// Each model vertex pick id's position; and whether the origin is among the picks (shown).
    pub fn vertex_point_fn(&self) -> Arc<dyn Fn(u32) -> Option<DVec3> + Send + Sync> {
        let points: Vec<Option<DVec3>> = self.iter().map(|t| if matches!(t.kind, PickKind::Vertex | PickKind::SketchPoint) { t.anchor } else { None }).collect();
        Arc::new(move |id| points.get((id as usize).checked_sub(1)?).copied().flatten())
    }
    pub fn has_origin(&self) -> bool {
        self.iter().any(|t| t.kind == PickKind::Origin)
    }

    pub fn body_fn(&self) -> Arc<dyn Fn(u32) -> u32 + Send + Sync> {
        let bodies: Vec<(u32, u32, u32, u32)> = self.bodies.iter().map(|b| (b.0, b.1, b.2, b.4)).collect();
        Arc::new(move |id| {
            let Some(k) = bodies.partition_point(|b| b.0 < id).checked_sub(1) else { return 0 };
            let (base, count, edge_base, edges) = bodies[k];
            let own = (id > base && id - base <= count) || (id > edge_base && id - edge_base <= edges);
            if own { k as u32 + 1 } else { 0 }
        })
    }
    /// Each edge or shown sketch curve pick id's distance from a point, its polyline in `display` (the one these picks
    /// were built from) projected by the given projection, for the viewport's `pick_edge_distance`.
    pub fn edge_distance_fn(&self, display: &StudioDisplay) -> noshape_render::EdgeDistanceFn {
        let bodies: Vec<(u32, u32, Arc<noshape_model::display::MeshBuffers>)> = self
            .bodies
            .iter()
            .filter_map(|b| {
                let mesh = &display.bodies.get(b.3)?.mesh;
                (mesh.edges.len() == b.4 as usize).then(|| (b.2, b.4, mesh.clone()))
            })
            .collect();
        // A shown sketch curve's drawn polyline (live arc-reach-1203 measures to it).
        let curves: std::collections::HashMap<u32, Vec<[f32; 3]>> = self
            .iter()
            .enumerate()
            .filter_map(|(i, t)| {
                let Reference::SketchEntity { sketch, entity } = &t.reference else { return None };
                if t.kind != PickKind::SketchCurve {
                    return None;
                }
                let c = display.sketches.iter().filter(|s| s.feature == *sketch).flat_map(|s| &s.curves).find(|c| c.entity == *entity)?;
                Some((i as u32 + 1, c.points.clone()))
            })
            .collect();
        // A shown plane's rectangle (`plane_measure`).
        let planes: std::collections::HashMap<u32, [DVec3; 4]> = self
            .iter()
            .enumerate()
            .filter(|(_, t)| t.kind == PickKind::Plane)
            .filter_map(|(i, t)| {
                let pl = display.planes.iter().find(|p| p.reference == t.reference)?;
                Some((i as u32 + 1, [pl.corner(-1.0, -1.0), pl.corner(1.0, -1.0), pl.corner(1.0, 1.0), pl.corner(-1.0, 1.0)]))
            })
            .collect();
        Arc::new(move |id, at, (centre, half), project| {
            if let Some(corners) = planes.get(&id) {
                return plane_measure(corners, at, centre, half, project);
            }
            let line = match curves.get(&id) {
                Some(line) => line,
                None => {
                    let k = bodies.partition_point(|b| b.0 < id).checked_sub(1)?;
                    let (base, count, mesh) = &bodies[k];
                    if id - base > *count {
                        return None;
                    }
                    mesh.edges.get((id - base - 1) as usize)?
                }
            };
            let pts: Vec<glam::DVec2> = line.iter().filter_map(|p| project(DVec3::new(f64::from(p[0]), f64::from(p[1]), f64::from(p[2])))).collect();
            if let [p] = pts.as_slice() {
                return Some((p.distance(at), 0.0, noshape_render::segment_square_distance(*p, *p, centre, half)));
            }
            let length = pts.windows(2).map(|w| w[0].distance(w[1])).sum();
            pts.windows(2)
                .map(|w| {
                    let s = w[1] - w[0];
                    let u = ((at - w[0]).dot(s) / s.length_squared().max(1e-12)).clamp(0.0, 1.0);
                    ((w[0] + s * u).distance(at), noshape_render::segment_square_distance(w[0], w[1], centre, half))
                })
                .reduce(|a, b| (a.0.min(b.0), a.1.min(b.1)))
                .map(|(d, square)| (d, length, square))
        })
    }
    /// Each edge pick id's twin in an earlier body (the same line, both parts' edges where they meet), else the id
    /// itself: a click on one takes the earlier part's (live gu78-aligned-flip s7: Part 1's upright, drawn under Part
    /// 2's). Found on the first pick that asks.
    pub fn same_edge_fn(&self, display: &StudioDisplay) -> Arc<dyn Fn(u32) -> u32 + Send + Sync> {
        let bodies: Vec<(u32, Arc<noshape_model::display::MeshBuffers>)> = self
            .bodies
            .iter()
            .filter_map(|b| {
                let mesh = &display.bodies.get(b.3)?.mesh;
                (mesh.edges.len() == b.4 as usize).then(|| (b.2, mesh.clone()))
            })
            .collect();
        let twins = std::sync::OnceLock::<HashMap<u32, u32>>::new();
        Arc::new(move |id| *twins.get_or_init(|| earlier_twins(&bodies)).get(&id).unwrap_or(&id))
    }
    pub fn ids_for(&self, r: &Reference) -> &[u32] {
        let same = |a: u32| self.get(a).is_some_and(|t| t.reference == *r);
        match self.by_ref.get(&shallow_hash(r)) {
            Some(IdGroups::One(a)) if same(*a) => std::slice::from_ref(a),
            Some(IdGroups::Many(groups)) => groups.iter().find(|g| same(g[0])).map(|g| g.as_slice()).unwrap_or(&[]),
            _ => &[],
        }
    }
    pub fn len(&self) -> usize {
        self.len as usize
    }
    /// Ids of the targets `f` accepts.
    pub fn ids_where<'a>(&'a self, f: impl Fn(&PickTarget) -> bool + 'a) -> impl Iterator<Item = u32> + 'a {
        self.iter().enumerate().filter(move |(_, t)| f(t)).map(|(i, _)| i as u32 + 1)
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn priority_fn(&self) -> Arc<dyn Fn(u32) -> i32 + Send + Sync> {
        self.priority_fn_filtered(|_| true)
    }

    /// `id` wins over the other targets of its kind under the cursor ([`Self::priority_fn`]).
    pub fn boost(&mut self, id: u32) {
        if let Err(k) = self.boosted.binary_search(&id) {
            self.boosted.insert(k, id);
        }
    }

    /// Like [`Self::priority_fn`], but kinds `allow` rejects are never
    /// picked or hovered (a dialog field's selection filter, Onshape).
    pub fn priority_fn_filtered(&self, allow: impl Fn(PickKind) -> bool) -> Arc<dyn Fn(u32) -> i32 + Send + Sync> {
        self.priority_fn_with(allow)
    }

    /// Each pick id's class: the viewport reaches edges further over a face (live reach-px-1119), the curves of a
    /// sketch not being edited by their distance (live workflow 36) and its points in a vertex's square (live
    /// hover-pick-1120 sk-along / sk-perp: -7 to +6 px of the point on both axes).
    pub fn class_fn(&self, editing: Option<FeatureId>) -> Arc<dyn Fn(u32) -> noshape_render::PickClass + Send + Sync> {
        let class: Vec<noshape_render::PickClass> = self
            .iter()
            .map(|t| match (t.kind, &t.reference) {
                (PickKind::SketchCurve, Reference::SketchEntity { sketch, .. }) if Some(*sketch) != editing => noshape_render::PickClass::Line,
                (PickKind::SketchPoint, Reference::SketchEntity { sketch, .. }) if Some(*sketch) != editing => noshape_render::PickClass::SketchPoint,
                _ => pick_class(t.kind),
            })
            .collect();
        Arc::new(move |id| if id == 0 { noshape_render::PickClass::Other } else { class.get(id as usize - 1).copied().unwrap_or(noshape_render::PickClass::Other) })
    }

    fn priority_fn_with(&self, allow: impl Fn(PickKind) -> bool) -> Arc<dyn Fn(u32) -> i32 + Send + Sync> {
        // (×2: a boosted id one above its kind, below the next kind.)
        let prio: Vec<i32> = self
            .iter()
            .zip(1u32..)
            .map(|(t, id)| if allow(t.kind) { 2 * t.kind.priority() + i32::from(self.boosted.binary_search(&id).is_ok()) } else { i32::MIN })
            .collect();
        Arc::new(move |id| if id == 0 { -1 } else { prio.get(id as usize - 1).copied().unwrap_or(0) })
    }
}

/// Edges by their sorted quantized end points: (edge id, body index, edge index).
type EdgesByEnds = HashMap<([i64; 3], [i64; 3]), Vec<(u32, usize, usize)>>;

/// Edge ids (bodies' first edge id − 1 and meshes, ascending) whose polyline an earlier body has too (within 10 µm,
/// either way along), each to that earlier body's edge.
/// A plane as the pick measures it: the pointer's distance from its rectangle on screen (0 inside), the rectangle's
/// thickness there (under its 2 px outline: drawn as a line, edge-on) and its outline's distance from the pick square.
fn plane_measure(corners: &[DVec3; 4], at: glam::DVec2, centre: glam::DVec2, half: f64, project: &dyn Fn(DVec3) -> Option<glam::DVec2>) -> Option<(f64, f64, f64)> {
    let q: Vec<glam::DVec2> = corners.iter().map(|&c| project(c)).collect::<Option<_>>()?;
    let area = (0..4).map(|i| q[i].perp_dot(q[(i + 1) % 4])).sum::<f64>().abs() / 2.0;
    let longest = (0..4).map(|i| q[i].distance(q[(i + 1) % 4])).fold(0.0, f64::max);
    let thickness = if longest < 1.0 { 0.0 } else { area / longest };
    let sides: Vec<f64> = (0..4).map(|i| (q[(i + 1) % 4] - q[i]).perp_dot(at - q[i])).collect();
    let inside = thickness > 2.0 && (sides.iter().all(|s| *s >= 0.0) || sides.iter().all(|s| *s <= 0.0));
    let (d, square) = (0..4)
        .map(|i| {
            let (a, b) = (q[i], q[(i + 1) % 4]);
            let s = b - a;
            let u = ((at - a).dot(s) / s.length_squared().max(1e-12)).clamp(0.0, 1.0);
            ((a + s * u).distance(at), noshape_render::segment_square_distance(a, b, centre, half))
        })
        .fold((f64::INFINITY, f64::INFINITY), |a, b| (a.0.min(b.0), a.1.min(b.1)));
    Some((if inside { 0.0 } else { d }, thickness, square))
}

fn earlier_twins(bodies: &[(u32, Arc<noshape_model::display::MeshBuffers>)]) -> HashMap<u32, u32> {
    let key = |p: &[f32; 3]| p.map(|c| (f64::from(c) / 1e-5).round() as i64);
    let ends = |l: &[[f32; 3]]| {
        let (a, b) = (key(l.first()?), key(l.last()?));
        Some(if a <= b { (a, b) } else { (b, a) })
    };
    let close = |p: &[f32; 3], q: &[f32; 3]| p.iter().zip(q).all(|(a, b)| (a - b).abs() <= 1e-5);
    let same = |l: &[[f32; 3]], m: &[[f32; 3]]| l.len() == m.len() && (l.iter().zip(m).all(|(p, q)| close(p, q)) || l.iter().zip(m.iter().rev()).all(|(p, q)| close(p, q)));
    let mut seen = EdgesByEnds::new();
    let mut twins = HashMap::new();
    for (k, (base, mesh)) in bodies.iter().enumerate() {
        for (i, line) in mesh.edges.iter().enumerate() {
            let Some(ends) = ends(line) else { continue };
            let id = base + 1 + i as u32;
            let earlier = seen.get(&ends).and_then(|v| v.iter().find(|&&(_, b, e)| b != k && same(&bodies[b].1.edges[e], line)));
            match earlier {
                Some(&(first, _, _)) => {
                    twins.insert(id, first);
                }
                None => seen.entry(ends).or_default().push((id, k, i)),
            }
        }
    }
    twins
}

/// Pick `id`'s target in `runs` (ascending by first id − 1) and the singly pushed `own`.
fn target_in<'a>(runs: &'a [(u32, PickRun)], own: &'a [PickTarget], id: u32) -> Option<&'a PickTarget> {
    let k = runs.partition_point(|(base, _)| *base < id).checked_sub(1)?;
    let (base, run) = &runs[k];
    let i = (id - base - 1) as usize;
    match run {
        PickRun::Shared(ts) => ts.get(i),
        PickRun::Own { from, len } => (i < *len).then(|| &own[from + i]),
    }
}

struct CachedBody {
    mesh: MeshHandle,
    edges: LinesHandle,
    vertices: PointsHandle,
    /// Mesh faces' triangle sides (live G35), when the body has mesh faces.
    mesh_lines: Option<LinesHandle>,
    /// Silhouette candidates of its curved faces ([`silhouette_edges`]).
    silhouettes: Option<LinesHandle>,
    /// The edges simplified to each coarser line level
    /// ([`noshape_render::scene::LINE_LOD_TOLERANCES`]).
    edge_lods: Vec<LinesHandle>,
}

/// GPU caches that survive across rebuilds.
#[derive(Default)]
pub struct GpuCache {
    bodies: HashMap<usize, (std::sync::Weak<noshape_model::display::MeshBuffers>, Arc<CachedBody>)>,
    /// Colored body meshes keyed by (mesh, colors) pointers.
    colored: HashMap<(usize, usize), ColoredMesh>,
    /// Hidden-edge overlays (faded, on top) keyed by mesh pointer.
    hidden_edges: HashMap<usize, (std::sync::Weak<noshape_model::display::MeshBuffers>, LinesHandle)>,
    /// Edges without the tangent ones (and the tangent ones dash-dot) for
    /// the Tangent edges phantom/removed modes, keyed by mesh pointer.
    tangent: HashMap<usize, (std::sync::Weak<noshape_model::display::MeshBuffers>, TangentLines)>,
    /// Sketch image textures keyed by their (shared) encoded data.
    images: HashMap<usize, (std::sync::Weak<str>, Option<ImageHandle>)>,
    /// Boundary (laminar) edges for "Highlight boundary edges": solid and
    /// dashed-on-top lines, keyed by mesh pointer (`None`: the body has none).
    boundary: HashMap<usize, (std::sync::Weak<noshape_model::display::MeshBuffers>, Option<BoundaryLines>)>,
    /// The unit cube of the bodies' lowest level of detail
    /// ([`Instance::lod_box`]).
    lod_box: Option<MeshHandle>,
    /// Decal images decoded, keyed by their (shared) encoded bytes.
    decal_images: HashMap<usize, (std::sync::Weak<Vec<u8>>, Option<DecodedImage>)>,
    /// Bodies' pick targets keyed by their mesh's pointer.
    picks: HashMap<usize, (std::sync::Weak<noshape_model::display::MeshBuffers>, Arc<BodyPicks>)>,
}


/// Boundary edges: solid (visible) and dashed on top (hidden) lines.
type BoundaryLines = (LinesHandle, LinesHandle);
/// Per-body per-vertex sRGB colors (face appearances).
pub type VertexColors = Arc<HashMap<noshape_model::BodyId, Arc<Vec<[u8; 4]>>>>;
/// A per-vertex-colored mesh upload and the colors it was made from.
type ColoredMesh = (std::sync::Weak<Vec<[u8; 4]>>, MeshHandle);

#[derive(Clone)]
struct TangentLines {
    sharp: LinesHandle,
    phantom: LinesHandle,
}

/// Onshape's "Tangent edges" camera-menu choice.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TangentEdges {
    #[default]
    Visible,
    Phantom,
    Removed,
}

impl TangentEdges {
    pub const ALL: [TangentEdges; 3] = [TangentEdges::Visible, TangentEdges::Phantom, TangentEdges::Removed];
    pub fn label(self) -> &'static str {
        match self {
            TangentEdges::Visible => "Tangent edges visible",
            TangentEdges::Phantom => "Tangent edges phantom",
            TangentEdges::Removed => "Tangent edges removed",
        }
    }
}

/// What is highlighted / filtered.
#[derive(Clone, Default)]
pub struct SceneOptions {
    pub show_planes: bool,
    pub show_sketches: bool,
    pub show_origin: bool,
    /// Sketch being edited (drawn with constraint-state colors, others dimmed).
    pub editing_sketch: Option<FeatureId>,
    /// The view sketches are drawn for (its camera, its size in px): their curves are split as finely as it shows.
    pub sketch_view: Option<(noshape_render::Camera, glam::DVec2)>,
    pub split_for: SplitFor,
    /// Its geometry being dragged: its regions unfilled (live fc-1120 (2), back on release).
    pub sketch_dragging: bool,
    /// Sketches drawn through the parts as an edited one looks (constraint-state colours, its points): a double-clicked
    /// face's sketch (live feel/3d dblclick-face.png: Sketch 1 blue with its corner dots, seen through the block).
    pub through_sketches: Vec<FeatureId>,
    /// A hidden sketch whose row is hovered: its curves over the parts in its own colour (live hover-list-1122 p02).
    pub lit_through: Option<FeatureId>,
    /// Hidden sketches drawn for now (a double-clicked face's, a hovered row's): their curves behind a part don't pick
    /// through it as a shown sketch's do (live dc574 s13: the top face lights over the picked line).
    pub shown_for_now: Vec<FeatureId>,
    /// Bodies rendered dimmed (e.g. features below the rolled-back bar preview).
    pub transparent_bodies: bool,
    /// Solid bodies drawn light gray instead of their colour (Interference
    /// detection results, live analysis/82: `#d1d6da`, see-through).
    pub neutral_bodies: bool,
    pub display_mode: DisplayMode,
    /// Section view clipping planes (normal, offset along normal), up to
    /// three; geometry is cut away where all of them clip it.
    pub section: Vec<(glam::DVec3, f64)>,
    /// The section plane being edited (drawn selected, see `Scene::clip_selected`).
    pub section_selected: Option<usize>,
    /// Per-vertex colors (sRGB) replacing a body's color: analysis maps
    /// and face appearances. Indexed like the body's mesh positions.
    pub vertex_colors: Option<VertexColors>,
    /// Draw edges hidden behind faces, faded toward the background.
    pub hidden_edges_visible: bool,
    /// How tangent (smooth) edges are drawn.
    pub tangent_edges: TangentEdges,
    /// Parts the section view leaves whole.
    pub section_skip: Vec<noshape_model::BodyId>,
    /// The section view's Intersection tab: the cut parts show only their caps
    /// (live2 sv2 12-12: their faces and edges vanish, the cut stays, flat).
    pub section_intersection: bool,
    /// Feature preview bodies: shaded with the preview lighting.
    pub preview_bodies: Vec<noshape_model::BodyId>,
    /// The preview bodies keep the part lighting (an edited feature's: `Instance::preview_lit`).
    pub preview_lit: bool,
    /// The compare layer of every body and decal instance
    /// ([`noshape_render::scene::compare`]; 0 none): a feature preview's
    /// two models ([`Scene::preview_mix`]).
    pub body_layer: u8,
    /// Bodies drawn for display only: not pickable and never highlighted
    /// (a Transform's moved preview, whose original is the selectable ghost).
    pub display_only: Vec<noshape_model::BodyId>,
    /// Bodies whose round sides get no line either (a cutting tool, drawn without its edges).
    pub no_silhouettes: Vec<noshape_model::BodyId>,
    /// Onshape's "Highlight boundary edges": laminar edges in red, solid
    /// where visible and dashed where hidden.
    pub highlight_boundary: bool,
    /// Graphics preferences (line widths, sketch colors).
    pub graphics: crate::graphics_prefs::GraphicsPrefs,
    /// Zebra stripes on the parts (analysis tool).
    pub zebra: Option<noshape_render::Zebra>,
    /// Reflection analysis: the parts mirror an environment map.
    pub reflection: Option<noshape_render::Reflection>,
    /// Meshes drawn instead of a part's (Thickness analysis: refined and
    /// colored per vertex, with the part's face pick ids).
    pub replaced_meshes: Option<Arc<HashMap<noshape_model::BodyId, noshape_render::MeshHandle>>>,
    /// Isolate's other parts below 10 % transparency (live ui/iso-901): drawn
    /// solid but washed out, faces and edges mixed toward white by
    /// [`ISOLATE_GHOST`] in sRGB.
    pub ghost_bodies: Vec<noshape_model::BodyId>,
    /// Parts picks go through (Isolate's see-through parts without "Select
    /// transparent geometry"); every other part is picked nearest-first even
    /// when translucent.
    pub pick_through_bodies: Vec<noshape_model::BodyId>,
    /// The open sketch's own plane: its fill takes no pick, so what lies behind it does (live sketch-hover-over-d s96:
    /// a click on an empty spot of a sketch on Top lights and takes the Front plane behind it).
    pub sketch_plane: Option<Reference>,
    /// The open sketch's normal: a plane parallel to the sketch takes no pick either, what lies behind it does (live2
    /// hm1219-planesk, t1 = t2: Plane 1 above a sketch on a top face never lights, Front or Right behind it do).
    pub sketch_normal: Option<DVec3>,
    /// Isolate › Show internal geometry (live asm/isolate-1122): the isolated parts drawn again over the see-through
    /// ones (`front_bodies`), which show through them only as faint edges (`faint_through_bodies`).
    pub front_bodies: Vec<noshape_model::BodyId>,
    pub faint_through_bodies: Vec<noshape_model::BodyId>,
    /// How far the ghosts go toward white ([`ISOLATE_GHOST`] if unset;
    /// [`MAKE_TRANSPARENT_GHOST`] for Make transparent).
    pub ghost_mix: Option<f32>,
    /// Isolate's planes (live ui/iso-901): no fill, the outline at
    /// [`FAINT_PLANE_ALPHA`] of its opacity (172 → 252 over white).
    pub faint_planes: bool,
    /// Show dimensions is on: the parts' faces turned from the light come
    /// up 5–8 levels (live part-studio/40 vs selection/02).
    pub dims_shown: bool,
}

/// Opacity of the selection drawn again over the datum planes (fitted to
/// live selection/04's blue: 56 under one plane, 73 under two).
const SELECTION_OVER_PLANES: f32 = 0.44;

/// [`SceneOptions::dims_shown`]'s lighting shift: ambient 0.5 → 0.535,
/// light 0.5 → 0.465 (front face (84,111,127) vs live (86,110,124), the
/// top face unchanged as live's).
const DIMS_SHOWN_AMBIENT: f32 = 0.035;

/// The layer of the highlight fills [`with_highlights`] adds (a picked
/// sketch region's tint, a lit plane's fill).
pub const HIGHLIGHT_FILL_LAYER: i32 = 8;
/// The layer of the highlight lines [`with_highlights`] adds (a picked
/// region's outline, a lit plane's border).
pub const HIGHLIGHT_LINES_LAYER: i32 = 12;

/// See [`SceneOptions::faint_planes`].
pub const FAINT_PLANE_ALPHA: f32 = 0.04;

/// How far Isolate's ghosts are mixed toward white (live iso-900 → iso-901:
/// 160 → 234, 107 → 220, 209 → 246, i.e. 0.78 of the way, every face).
pub const ISOLATE_GHOST: f32 = 0.78;
/// Make transparent's parts (live 10-27, "spec: psui part-studio.md 2.18 /
/// 2.19"): 0.29 of the colour over white on every channel (Part 1's top
/// (142,187,214) → (222,235,243)).
pub const MAKE_TRANSPARENT_GHOST: f32 = 0.71;

/// A linear color mixed toward white by `k` in sRGB (see [`ISOLATE_GHOST`]).
fn ghost_color(c: [f32; 4], k: f32) -> [f32; 4] {
    let ch = |x: f32| {
        let s = if x <= 0.003_130_8 { x * 12.92 } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 };
        let s = s + (1.0 - s) * k;
        if s <= 0.040_45 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
    };
    [ch(c[0]), ch(c[1]), ch(c[2]), c[3]]
}

/// Viewport render style (Onshape's display modes).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DisplayMode {
    #[default]
    ShadedWithEdges,
    Shaded,
    HiddenLine,
    /// Onshape "Translucent": every part see-through.
    Translucent,
}

/// Highlighted regions by sketch and key, each split for a view.
type SplitRegions = HashMap<(FeatureId, Vec<u32>), (SplitView, noshape_model::display::SketchRegionDisplay)>;

pub struct BuiltScene {
    pub scene: Scene,
    pub picks: PickMap,
    /// Index range of static instances; overlays are appended after.
    pub static_instances: usize,
    /// Decal instances: (instance index, the face, the Decal feature), for
    /// the selection tint.
    pub decals: Vec<(usize, Reference, FeatureId)>,
    /// The first pick id of the edges a preview consumed ([`add_consumed_edge_picks`]); every pick from it on is one.
    pub consumed_from: u32,
    /// The Origin glyph's instances (its pickable copy and its on-top one).
    pub origin_glyphs: Vec<usize>,
    /// The views the drawn sketches' curves are split for.
    pub sketch_views: Vec<SplitView>,
    /// Highlighted regions as last split for the view.
    regions: std::sync::Mutex<SplitRegions>,
}

impl BuiltScene {
    /// A region to highlight as finely as the view shows it, once for each step of the zoom.
    fn region<'a>(&self, sk: &noshape_model::display::SketchDisplay, r: &'a noshape_model::display::SketchRegionDisplay, view: Option<(noshape_render::Camera, glam::DVec2)>) -> std::borrow::Cow<'a, noshape_model::display::SketchRegionDisplay> {
        use std::borrow::Cow;
        let Some((camera, size)) = view else { return Cow::Borrowed(r) };
        let mut kept = self.regions.lock().unwrap_or_else(|e| e.into_inner());
        let key = (sk.feature, r.key.clone());
        if let Some((_, split)) = kept.get(&key).filter(|(v, _)| v.serves(&camera, size)) {
            return Cow::Owned(split.clone());
        }
        let Some((view, split)) = SplitView::region(sk, r, &camera, size) else { return Cow::Borrowed(r) };
        kept.insert(key, (view, split.clone()));
        Cow::Owned(split)
    }

    /// Whether a drawn sketch's curves are split too coarsely for this view: to be built again.
    pub fn sketches_too_coarse(&self, camera: &noshape_render::Camera, size: glam::DVec2) -> bool {
        self.sketch_views.iter().any(|v| !v.serves(camera, size))
    }

    /// Whether `r` is drawn here only as a consumed edge's pick (or not at all).
    pub fn consumed(&self, r: &Reference) -> bool {
        self.picks.ids_for(r).iter().all(|&id| id >= self.consumed_from)
    }
}

/// Pick base of display-only bodies: beyond any scene's pick ids.
const DISPLAY_ONLY_PICK_BASE: u32 = 1 << 30;

pub fn build(display: &StudioDisplay, opts: &SceneOptions, cache: &mut GpuCache, up: &Uploader) -> BuiltScene {
    let _t = noshape_render::perf::scope("s.build");
    // Live (behaviours "psui (2026-10-27, P2) PS-SECTION overlap"): a Part Studio's section caps are flat
    // interference red where two parts overlap, as an assembly's (the earlier capture saw no overlap).
    let mut scene = Scene { section_interference: true, no_occlusion: matches!(opts.display_mode, DisplayMode::HiddenLine | DisplayMode::Translucent), no_ground_shadow: opts.editing_sketch.is_some(), ..Default::default() };
    let mut picks = PickMap::default();
    let mut sketch_views = Vec::new();

    // ---------------------------------------------------------------- bodies
    cache.bodies.retain(|_, (w, _)| w.strong_count() > 0);
    cache.colored.retain(|_, (w, _)| w.strong_count() > 0);
    cache.hidden_edges.retain(|_, (w, _)| w.strong_count() > 0);
    cache.tangent.retain(|_, (w, _)| w.strong_count() > 0);
    cache.images.retain(|_, (w, _)| w.strong_count() > 0);
    cache.picks.retain(|_, (w, _)| w.strong_count() > 0);
    let t_upload = std::time::Instant::now();
    let uploaded = upload_bodies_in_parallel(display, opts, cache, up);
    if uploaded > 0 && noshape_render::perf::enabled() {
        log::info!(target: "perf", "scene: {uploaded} body meshes uploaded in {:.1} ms", t_upload.elapsed().as_secs_f64() * 1000.0);
    }
    let mut bodies = 0u32;
    let bodies_from = scene.instances.len();
    for (part_index, b) in display.bodies.iter().enumerate().filter(|(_, b)| !b.hidden) {
        let colors = opts.vertex_colors.as_ref().and_then(|m| m.get(&b.id)).filter(|c| c.len() == b.mesh.positions.len());
        let replaced = opts.replaced_meshes.as_ref().and_then(|m| m.get(&b.id));
        // Pattern copies sharing one mesh (`SharedMesh`): uploaded once and
        // drawn placed by their transforms, so the renderer draws all the
        // copies with one instanced call.
        let shared = SharedMesh::of(display, b).filter(|_| colors.is_none() && replaced.is_none() && !noshape_render::renderer::instancing_disabled());
        let display_only = opts.display_only.contains(&b.id);
        let first_instance = scene.instances.len();
        // Display-only bodies get pick ids past the highlight states (so no
        // state ever applies to them) and draw unpickable.
        let (face_base, edge_base, vert_base) = if display_only {
            (DISPLAY_ONLY_PICK_BASE, DISPLAY_ONLY_PICK_BASE, DISPLAY_ONLY_PICK_BASE)
        } else {
            let key = Arc::as_ptr(&b.mesh) as usize;
            let bp = match cache.picks.get(&key).filter(|(_, bp)| bp.matches(b)) {
                Some((_, bp)) => bp.clone(),
                None => {
                    let bp = Arc::new(BodyPicks::of(b));
                    cache.picks.insert(key, (Arc::downgrade(&b.mesh), bp.clone()));
                    bp
                }
            };
            (picks.extend(&bp.faces, &bp.hashes[0]), picks.extend(&bp.edges, &bp.hashes[1]), picks.extend(&bp.vertices, &bp.hashes[2]))
        };
        if !display_only {
            picks.bodies.push((face_base, b.face_refs.len() as u32, edge_base, part_index, b.edge_refs.len() as u32));
        }
        let mut color = crate::view_look::part_color(b.color);
        if opts.neutral_bodies && b.kind == BodyKind::Solid {
            // The overlap shows through nearly unchanged (live analysis/83).
            color = theme::linear(theme::view().part.neutral);
            color[3] = 0.2;
        }
        if opts.transparent_bodies || b.kind == BodyKind::Surface {
            color[3] = color[3].min(if b.kind == BodyKind::Surface { 0.85 } else { 0.35 });
        }
        // Onshape's display levels, coarsest first (`BodyDisplay::coarser`):
        // each level's instances draw only when the renderer picks that
        // level for the body (`Instance::mesh_lod`).
        let finest = shared.map_or(&b.mesh, |s| &s.mesh);
        let coarser: &[Arc<noshape_model::display::MeshBuffers>] = if colors.is_some() || replaced.is_some() { &[] } else { shared.map_or(&b.coarser[..], |s| &s.coarser[..]) };
        let levels: Vec<&Arc<noshape_model::display::MeshBuffers>> = coarser.iter().chain(std::iter::once(finest)).collect();
        let mut finest_cached = None;
        for (li, &gmesh) in levels.iter().enumerate() {
            let is_finest = li + 1 == levels.len();
            let level_first = scene.instances.len();
            let key = Arc::as_ptr(gmesh) as usize;
            let cached = match cache.bodies.get(&key) {
                Some((_, c)) => c.clone(),
                None => {
                    let c = Arc::new(upload_body(gmesh, up));
                    cache.bodies.insert(key, (Arc::downgrade(gmesh), c.clone()));
                    c
                }
            };
            if b.kind != BodyKind::Wire {
                let mesh = match colors {
                    _ if replaced.is_some() => Instance::new(Drawable::Mesh(replaced.cloned().expect("checked"))).pick_base(face_base).per_primitive_color(),
                    Some(c) => {
                        let ckey = (Arc::as_ptr(&b.mesh) as usize, Arc::as_ptr(c) as usize);
                        let handle = match cache.colored.get(&ckey) {
                            Some((_, h)) => h.clone(),
                            None => {
                                let pick_ids = face_pick_ids(&b.mesh);
                                let h = up.upload_mesh_colored(&b.mesh.positions, &b.mesh.normals, &pick_ids, c, &b.mesh.indices);
                                cache.colored.insert(ckey, (Arc::downgrade(c), h.clone()));
                                h
                            }
                        };
                        Instance::new(Drawable::Mesh(handle)).pick_base(face_base).per_primitive_color()
                    }
                    None => Instance::new(Drawable::Mesh(cached.mesh.clone())).pick_base(face_base),
                };
                let mesh = match opts.display_mode {
                    DisplayMode::ShadedWithEdges | DisplayMode::Shaded => mesh.with_color(color).zebra(opts.zebra.filter(|_| replaced.is_none())).reflection(opts.reflection.clone().filter(|_| replaced.is_none())).ambient(if opts.dims_shown { DIMS_SHOWN_AMBIENT } else { 0.0 }),
                    // Onshape's TRANSLUCENT_PASS_ALPHA: the shaded part's front faces at 25 % (live 11-02: a plate's top one
                    // layer, each channel a quarter of the way from white).
                    DisplayMode::Translucent => mesh.with_color([color[0], color[1], color[2], color[3].min(0.25)]).front_only(),
                    // Faces drawn flat in the background color hide what is behind
                    // them (live part-studio/61: white, unlit, only the edges show).
                    DisplayMode::HiddenLine => mesh.with_color(theme::linear(theme::view().unshaded_face)).unlit(),
                };
                // (The renderer draws a preview's back faces under the datum
                // planes and picked regions and its front faces over them.)
                let mesh = if opts.preview_bodies.contains(&b.id) { if opts.preview_lit { mesh.preview_lit() } else { mesh.preview() } } else { mesh.pick_solid(!opts.pick_through_bodies.contains(&b.id)) };
                let mesh = if opts.ghost_bodies.contains(&b.id) { mesh.ghost(opts.ghost_mix.unwrap_or(ISOLATE_GHOST)) } else { mesh };
                // The cap hatch's id: live's Part Studio parts read 230, 234,
                // 238, … (occurrence id + mesh group hash; live ui (10-26),
                // icons2 caps 3).
                let mesh = mesh.hatch_id(230 + 4 * part_index as u32).depth_rank(part_index);
                // A solid's faces (not an imported mesh's, whose winding nobody checked): back faces culled where
                // nothing cuts or shows through it (the renderer decides).
                let plain = !opts.preview_bodies.contains(&b.id) && !opts.ghost_bodies.contains(&b.id);
                let mesh = if b.kind == BodyKind::Solid && plain && cached.mesh_lines.is_none() && replaced.is_none() { mesh.closed() } else { mesh };
                // Parts excluded from the section view are not cut.
                let mesh = if opts.section_skip.contains(&b.id) { mesh.ignore_clip() } else { mesh };
                let shaded = matches!(opts.display_mode, DisplayMode::ShadedWithEdges | DisplayMode::Shaded);
                let mesh = mesh.asks_other_ink(shaded && plain && crate::view_look::asks_other_ink(color));
                if opts.front_bodies.contains(&b.id) {
                    scene.instances.push(mesh.clone().over_transparent());
                }
                scene.instances.push(mesh);
            }
            if opts.faint_through_bodies.contains(&b.id) {
                let e = theme::linear(theme::view().edge.shaded);
                scene.instances.push(Instance::new(Drawable::Lines(cached.edges.clone())).with_color([e[0], e[1], e[2], 0.08]).unpickable().hidden_only().layer(1));
            }
            let edge_color = match (b.kind, opts.display_mode) {
                (BodyKind::Wire, _) => theme::linear(theme::view().edge.shaded),
                (_, DisplayMode::HiddenLine) => theme::linear(theme::view().edge.unshaded),
                _ => crate::view_look::edge(color),
            };
            let edge_color = if opts.ghost_bodies.contains(&b.id) { ghost_color(edge_color, opts.ghost_mix.unwrap_or(ISOLATE_GHOST)) } else { edge_color };
            // A mesh part's triangle sides: thin dark-grey lines at every zoom
            // (live G35, part-studio/551: #464646, 1 px), like edges hidden in
            // plain Shaded mode.
            if let Some(lines) = cached.mesh_lines.clone().filter(|_| opts.display_mode != DisplayMode::Shaded) {
                let l = Instance::new(Drawable::Lines(lines)).with_color(theme::linear(theme::view().edge.mesh)).unpickable().line_scale(opts.graphics.line_width).layer(1);
                scene.instances.push(if opts.section_skip.contains(&b.id) { l.ignore_clip() } else { l });
            }
            // Onshape's backface silhouettes: the outline band of opaque solids
            // (with edges and in hidden line).
            let backed = b.kind == BodyKind::Solid && color[3] >= 0.999 && matches!(opts.display_mode, DisplayMode::ShadedWithEdges | DisplayMode::HiddenLine) && replaced.is_none();
            if backed {
                let s = Instance::new(Drawable::Mesh(cached.mesh.clone())).with_color(edge_color).pick_base(face_base).line_scale(opts.graphics.line_width).back_silhouette();
                scene.instances.push(if opts.section_skip.contains(&b.id) { s.ignore_clip() } else { s });
            }
            // Silhouettes of curved faces, like the edges (not in plain Shaded).
            if let Some(sil) = cached.silhouettes.clone().filter(|_| opts.display_mode != DisplayMode::Shaded && b.kind != BodyKind::Wire && !opts.no_silhouettes.contains(&b.id)) {
                let s = Instance::new(Drawable::Lines(sil)).with_color(edge_color).pick_base(face_base).line_scale(opts.graphics.line_width).layer(1);
                // At rest the backface band is the outline (live edge-ink-1125 c1/c2: ~0.7 px of ink outside the face).
                let s = if backed { s.backed() } else { s };
                scene.instances.push(if opts.section_skip.contains(&b.id) { s.ignore_clip() } else { s });
            }
            let edges = Instance::new(Drawable::Lines(cached.edges.clone())).with_color(edge_color).pick_base(edge_base).line_scale(opts.graphics.line_width).layer(1).part_edges();
            let edges = if opts.section_skip.contains(&b.id) { edges.ignore_clip() } else { edges };
            // Translucent: the edges behind the part are picked through it (live vw395-translucent s12).
            let through = opts.display_mode == DisplayMode::Translucent;
            let edges = if through { edges.pick_over() } else { edges };
            // Shaded mode hides edges visually but keeps them pickable.
            let tangent = (opts.tangent_edges != TangentEdges::Visible && b.kind != BodyKind::Wire && opts.display_mode != DisplayMode::Shaded).then(|| {
                match cache.tangent.get(&key) {
                    Some((_, t)) => t.clone(),
                    None => {
                        let smooth = gmesh.smooth_edges();
                        let (mut sharp, mut phantom) = (LineData::default(), LineData::default());
                        for (ei, pl) in gmesh.edges.iter().enumerate() {
                            if smooth.get(ei).copied().unwrap_or(false) {
                                phantom.push_polyline(pl, [0, 0, 0, 255], 0, 1.0, LineSegment::DASH_DOT);
                            } else {
                                sharp.push_polyline(pl, [0, 0, 0, 255], ei as u32 + 1, noshape_render::scene::PART_EDGE_WIDTH, 0);
                            }
                        }
                        let t = TangentLines { sharp: up.upload_lines(&sharp), phantom: up.upload_lines(&phantom) };
                        cache.tangent.insert(key, (Arc::downgrade(gmesh), t.clone()));
                        t
                    }
                }
            });
            match tangent {
                // Tangent edges phantom/removed: draw the sharp ones (and the
                // tangent ones dash-dot); all of them stay pickable.
                Some(t) => {
                    scene.instances.push(edges.pick_only());
                    let sharp = Instance::new(Drawable::Lines(t.sharp)).with_color(edge_color).pick_base(edge_base).line_scale(opts.graphics.line_width).layer(1).part_edges();
                    scene.instances.push(if through { sharp.pick_over() } else { sharp });
                    if opts.tangent_edges == TangentEdges::Phantom {
                        // Phantom edges: Graphics preferences width (0.5 px default) and color.
                        let c = theme::lin(opts.graphics.phantom_color);
                        scene.instances.push(Instance::new(Drawable::Lines(t.phantom)).with_color(c).unpickable().line_scale(opts.graphics.phantom_width / 0.5).layer(1));
                    }
                }
                None if opts.display_mode == DisplayMode::Shaded => scene.instances.push(edges.pick_only()),
                // The full edges (also the pick) and each coarser line level.
                None => {
                    for (k, l) in cached.edge_lods.iter().enumerate().filter(|_| is_finest) {
                        let mut e = edges.clone().line_lod(k as u8 + 2);
                        e.drawable = Drawable::Lines(l.clone());
                        scene.instances.push(e);
                    }
                    scene.instances.push(edges.line_lod(1));
                }
            }
            if opts.hidden_edges_visible && b.kind != BodyKind::Wire {
                let handle = match cache.hidden_edges.get(&key) {
                    Some((_, h)) => h.clone(),
                    None => {
                        let mut l = LineData::default();
                        // Onshape's hidden edge pass: through the part, the edge color mixed 85 % toward the
                        // background (HIDDEN_LINE_FADE_AMOUNT), solid (live 11-02: light grey, white over faces).
                        for pl in &gmesh.edges {
                            l.push_polyline(pl, [0, 0, 0, 255], 0, 1.0, 0);
                        }
                        let h = up.upload_lines(&l);
                        cache.hidden_edges.insert(key, (Arc::downgrade(gmesh), h.clone()));
                        h
                    }
                };
                scene.instances.push(Instance::new(Drawable::Lines(handle)).with_color(crate::view_look::hidden_edge(opts.display_mode)).unpickable().hidden_only().layer(1));
            }
            if opts.highlight_boundary && b.kind != BodyKind::Wire {
                let lines = match cache.boundary.get(&key) {
                    Some((_, l)) => l.clone(),
                    None => {
                        let laminar = laminar_edges(gmesh);
                        let (mut solid, mut dashed) = (LineData::default(), LineData::default());
                        for (pl, _) in gmesh.edges.iter().zip(&laminar).filter(|(_, l)| **l) {
                            solid.push_polyline(pl, [0, 0, 0, 255], 0, 2.0, 0);
                            dashed.push_polyline(pl, [0, 0, 0, 255], 0, 1.5, LineSegment::DASHED | LineSegment::ON_TOP);
                        }
                        let l = (!solid.segments.is_empty()).then(|| (up.upload_lines(&solid), up.upload_lines(&dashed)));
                        cache.boundary.insert(key, (Arc::downgrade(gmesh), l.clone()));
                        l
                    }
                };
                if let Some((solid, dashed)) = lines {
                    let red = theme::linear(theme::view().edge.boundary);
                    scene.instances.push(Instance::new(Drawable::Lines(solid)).with_color(red).unpickable().layer(3));
                    scene.instances.push(Instance::new(Drawable::Lines(dashed)).with_color(red).unpickable().layer(3));
                }
            }
            if levels.len() > 1 {
                for i in &mut scene.instances[level_first..] {
                    i.mesh_lod = b.levels_from + li as u8 + 1;
                }
            }
            if is_finest {
                finest_cached = Some(cached);
            }
        }
        let cached = finest_cached.expect("a body has its finest level");
        // B-rep vertices are the same at every level.
        scene.instances.push(Instance::new(Drawable::Points(cached.vertices.clone())).pick_base(vert_base).pick_only().layer(2));
        // Onshape's lowest level of detail of the body: its bounding box.
        let body = bodies + 1;
        bodies = body;
        // Intersection: a cut part feeds the caps only.
        let only_cut = opts.section_intersection && !opts.section.is_empty() && !opts.section_skip.contains(&b.id);
        for i in &mut scene.instances[first_instance..] {
            i.body = body;
            if only_cut && !i.ignore_clip {
                i.mask_only = true;
                i.pickable = false;
            }
        }
        if let Some(bounds) = cached.mesh.bounds().filter(|_| b.kind != BodyKind::Wire) {
            let unit = cache.lod_box.get_or_insert_with(|| up.upload_mesh(&noshape_render::scene::lod_box_mesh())).clone();
            let lod = Instance::lod_box(unit, body, bounds, color);
            scene.instances.push(if opts.section_skip.contains(&b.id) { lod.ignore_clip() } else if only_cut { lod.mask_only() } else { lod });
        }
        if let Some(s) = shared {
            let placement = placement_matrix(&s.transform);
            for i in &mut scene.instances[first_instance..] {
                i.transform = placement * i.transform;
            }
        }
        if display_only {
            for i in &mut scene.instances[first_instance..] {
                i.pickable = false;
            }
        }
    }

    // ---------------------------------------------------------------- decals
    // Live (behaviours "icons2 decal rendering"): the image on its face,
    // unlit, texel by texel, on both sides, with the part's opacity.
    let mut decal_instances = Vec::new();
    for dec in &display.decals {
        let Some(b) = display.bodies.iter().find(|b| b.id == dec.body && !b.hidden) else { continue };
        let face = Reference::Face((*dec.face).clone());
        let Some(fi) = b.face_refs.iter().position(|r| *r == face) else { continue };
        let Some(bytes) = &dec.image_bytes else { continue };
        let key = Arc::as_ptr(bytes) as usize;
        let rgba = match cache.decal_images.get(&key) {
            Some((_, img)) => img.clone(),
            None => {
                let img = image::load_from_memory(bytes).ok().map(|i| {
                    let i = i.to_rgba8();
                    Arc::new((i.width(), i.height(), i.into_raw()))
                });
                cache.decal_images.insert(key, (Arc::downgrade(bytes), img.clone()));
                img
            }
        };
        let (Some(rgba), Some(&(start, count))) = (rgba, b.mesh.face_ranges.get(fi)) else { continue };
        let m = &b.mesh;
        let mut t = TexturedData { width: rgba.0, height: rgba.1, rgba: rgba.2.clone(), ..Default::default() };
        let mut local: HashMap<u32, u32> = HashMap::new();
        let mut uv_of = |i: u32, t: &mut TexturedData| -> Option<u32> {
            if let Some(&k) = local.get(&i) {
                return Some(k);
            }
            let p = *m.positions.get(i as usize)?;
            let uv = dec.uv_at(DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64));
            t.positions.push(p);
            // Texture rows run top down; the image's v runs up.
            t.uvs.push([uv[0] as f32, (1.0 - uv[1]) as f32]);
            let k = t.positions.len() as u32 - 1;
            local.insert(i, k);
            Some(k)
        };
        // On a cylinder one turn moves (u, v) by 2πr·(l00, l10): a triangle
        // across the angle's wrap (in the gap opposite the image, outside
        // it) spans about that much and would stretch the image over itself.
        let wrap = match dec.mapping {
            noshape_model::regen::context::DecalMapping::Cylindrical { radius, .. } => {
                let half = std::f64::consts::PI * radius;
                Some([(half * dec.uv_linear[0][0].abs()) as f32, (half * dec.uv_linear[1][0].abs()) as f32])
            }
            noshape_model::regen::context::DecalMapping::Planar { .. } => None,
        };
        for tri in m.indices[start as usize..(start + count) as usize].as_chunks::<3>().0 {
            let Some(k) = tri.iter().map(|&i| uv_of(i, &mut t)).collect::<Option<Vec<u32>>>() else { continue };
            if let Some(half_turn) = wrap {
                let across = (0..2).any(|c| {
                    let (lo, hi) = k.iter().map(|&j| t.uvs[j as usize][c]).fold((f32::MAX, f32::MIN), |(a, b), u| (a.min(u), b.max(u)));
                    half_turn[c] > 1e-6 && hi - lo > half_turn[c]
                });
                if across {
                    continue;
                }
            }
            t.indices.extend(k);
        }
        if t.indices.is_empty() {
            continue;
        }
        let inst = Instance::new(Drawable::Image(up.upload_textured(&t))).with_color([1.0, 1.0, 1.0, b.color[3]]).unpickable().layer(9);
        decal_instances.push((scene.instances.len(), face, dec.feature));
        scene.instances.push(if opts.section_skip.contains(&b.id) { inst.ignore_clip() } else if opts.section_intersection && !opts.section.is_empty() { inst.mask_only() } else { inst });
    }
    if opts.body_layer != 0 {
        for i in &mut scene.instances[bodies_from..] {
            i.compare = opts.body_layer;
        }
    }

    // ---------------------------------------------------------------- planes
    if opts.show_planes {
        for pl in display.planes.iter().filter(|p| !p.hidden) {
            let id = picks.push(PickTarget { reference: pl.reference.clone(), kind: PickKind::Plane, anchor: Some(pl.frame.origin) });
            let f = &pl.frame;
            let look = &theme::view().plane;
            let ring = plane_ring(pl, f64::from(look.corner));
            let (fill, outline) = (theme::linear(look.fill), theme::linear(look.outline));
            let outline_alpha = outline[3] * if opts.faint_planes { FAINT_PLANE_ALPHA } else { 1.0 };
            if !opts.faint_planes {
                let mesh = ring_mesh(&ring, f.normal.as_vec3().into(), id);
                let fill = Instance::new(Drawable::Mesh(up.upload_mesh(&mesh))).with_color(fill).ignore_clip().unlit().layer(5);
                let parallel = opts.sketch_normal.is_some_and(|n| f.normal.cross(n).length() < 1e-9);
                scene.instances.push(if parallel || opts.sketch_plane.as_ref() == Some(&pl.reference) { fill.pick_through() } else { fill });
            }
            let mut border = LineData::default();
            let closed: Vec<[f32; 3]> = ring.iter().chain(&ring[..1]).copied().collect();
            border.push_polyline(&closed, [0, 0, 0, 0], id, look.width, LineSegment::NO_HOLD | LineSegment::DRAWN_PICK | crate::view_look::plane_border());
            scene.instances.push(Instance::new(Drawable::Lines(up.upload_lines(&border))).with_color([outline[0], outline[1], outline[2], outline_alpha]).ignore_clip().pick_behind().layer(5));
            // Its name in the plane at the top-left corner, inside: over the
            // plane's fill, hidden by parts in front (live selection/02);
            // Isolate takes the names away (qa5 KB3). A FeatureScript feature's
            // planes have none (live 11-02, "Leave planes").
            if !opts.faint_planes && !matches!(pl.reference, Reference::ConstructionPlane { .. }) {
                scene.instances.extend(plane_name(up, pl, look.text, look.rim_width));
            }
        }
    }

    // ---------------------------------------------------------------- origin
    let mut origin_glyphs = Vec::new();
    if opts.show_origin && display.show_origin {
        let id = picks.push(PickTarget { reference: Reference::Origin, kind: PickKind::Origin, anchor: Some(DVec3::ZERO) });
        // Onshape draws the origin as an 11 px ring with a center dot (point style 4), over everything: the edge-on
        // planes crossing it while sketching (live sketch/06), a part through it or in front (live workflows 21, 37).
        // Only where it shows does it take the pointer: the on-top copy (lit with it) is out of the pick pass.
        let glyph = |pick_id: u32, style: u32| PointData { points: vec![PointSprite { position: [0.0; 3], color: theme::view().origin.rgb8(), pick_id, size: 11.0, style, _pad: 0 }] };
        origin_glyphs = vec![scene.instances.len(), scene.instances.len() + 1];
        scene.instances.push(Instance::new(Drawable::Points(up.upload_points(&glyph(id, 4)))).per_primitive_color().ignore_clip().layer(6));
        scene.instances.push(Instance::new(Drawable::Points(up.upload_points(&glyph(id, 4 | LineSegment::ON_TOP)))).per_primitive_color().unpickable().ignore_clip().layer(6));
    }

    // ---------------------------------------------------------------- sketches
    if opts.show_sketches || opts.editing_sketch.is_some() {
        for sk in &display.sketches {
            let editing = opts.editing_sketch == Some(sk.feature);
            let through = !editing && opts.through_sketches.contains(&sk.feature);
            // (A sketch on a sheet metal flat is drawn in the flat view: live 2468.)
            if (sk.hidden || sk.on_flat) && !editing {
                continue;
            }
            if !opts.show_sketches && !editing {
                continue;
            }
            let split = SplitSketch::of(sk, opts.sketch_view, opts.sketch_dragging, opts.split_for);
            sketch_views.extend(split.view());
            let mut lines = LineData::default();
            for (k, c) in sk.curves.iter().enumerate() {
                // A spline's handle arm: only while the sketch is edited (live: the white handles show then).
                if c.handle && !editing {
                    continue;
                }
                let id = picks.push(PickTarget { reference: Reference::SketchEntity { sketch: sk.feature, entity: c.entity }, kind: PickKind::SketchCurve, anchor: None });
                // (A handle arm, 1 px beside its 2 px spline, wins under the cursor.)
                if c.handle {
                    picks.boost(id);
                }
                let color = sketch_curve_color(opts, sk, c);
                // Hovered / selected it keeps a dark core like a part edge
                // (live sketch/21, 22).
                // (A handle arm on top: it runs along its spline from the end, and under it it couldn't be picked.)
                let style = view_look::sketch_line() | sketch_curve_style(c, editing) | if through || opts.lit_through == Some(sk.feature) { LineSegment::ON_TOP } else { 0 };
                // Graphics preferences: active 2 px, inactive 1 px by default.
                let width = if c.handle { 1.0 } else if editing || through { opts.graphics.sketch_line_width } else { opts.graphics.inactive_line_width };
                lines.push_polyline(split.curve(k), color, id, width, style);
            }
            let mut points = PointData::default();
            // At rest a curve's end (a lone line's, a rectangle's corners) and a centre show as a ~4 px dot in the sketch's
            // colour; handles and a closed curve's seam don't (live behaviours "psui exited sketch dots and fill" 11-22:
            // every exited sketch keeps its corner dots, after a click elsewhere and a reload; live2 nav-feel-1119 rgb 153).
            let curve_end = if editing || through { CurveEnds::default() } else { CurveEnds::of(&sk.curves) };
            let curve_end = |q: &[f32; 3]| curve_end.contains(q);
            for p in &sk.points {
                // A spline's handles show only while its sketch is edited: hidden, they take no picks (live
                // cv50-bridging-spline-to-corner: a click on the spline by its end's handle picks the spline).
                let hidden_handle = (p.handle || p.tip) && !editing && !through;
                let id = if hidden_handle {
                    0
                } else {
                    picks.push(PickTarget {
                        reference: Reference::SketchEntity { sketch: sk.feature, entity: p.entity },
                        kind: PickKind::SketchPoint,
                        anchor: Some(DVec3::new(p.position[0] as f64, p.position[1] as f64, p.position[2] as f64)),
                    })
                };
                let color = match sk.color.filter(|_| !editing) {
                    Some(c) => lin_to_u8(c),
                    None => sketch_color(&opts.graphics, p.state, false, editing || through, p.external),
                };
                // Live (sketch/07, 28; with the anti-aliased rim): vertices of
                // the edited sketch are 6.7 px dots while under-defined (blue),
                // 6 px once defined.
                let own = &theme::view().sketch_mark;
                let vertex = view_look::size(if p.state == SketchEntityState::Under { 6.7 } else { 6.0 }, own.dot);
                // (A spline's handle tip: Onshape's 9 px hollow handle in the point's colour, on top; lit, its disc.)
                let size = if p.standalone {
                    view_look::size(8.0, own.hollow)
                } else if !editing && !through {
                    // (And a circle's or an arc's centre: live hover-matrix-1121 ps/sketch-region-none, sketch-arc-none.)
                    if p.center || (!p.handle && !p.tip && curve_end(&p.position)) { 4.0 } else { 0.0 }
                } else if p.tip {
                    view_look::size(9.0, own.hollow)
                } else if p.handle {
                    5.0
                } else {
                    vertex
                };
                // Standalone points and spline handles are hollow (live sketch/100, Point tool).
                let style = if p.tip { PointSprite::HANDLE_TIP } else if p.standalone || p.handle { PointSprite::HOLLOW } else { 0 };
                let style = style | PointSprite::SKETCH_POINT | if p.center { PointSprite::CENTER } else { 0 };
                let style = style | if p.standalone { PointSprite::STANDALONE } else { 0 };
                let style = style | if through { LineSegment::ON_TOP } else { 0 };
                points.points.push(PointSprite { position: p.position, color, pick_id: id, size, style, _pad: 0 });
            }
            for d in &sk.dimensions {
                let color: [u8; 4] = if d.driven { theme::view().dimension.driven } else { theme::view().dimension.driving }.rgb8();
                for seg in &d.lines {
                    lines.segments.push(LineSegment { a: seg[0], b: seg[1], color, pick_id: 0, width: 1.0, style: LineSegment::ON_TOP | view_look::sketch_straight(), dash_from: 0.0 });
                }
            }
            // Inserted images (Insert image): textured quads in their boxes,
            // depth tested like the model (Onshape shows them in 3D too).
            for img in &sk.images {
                let key = Arc::as_ptr(&img.data_base64) as *const u8 as usize;
                let handle = match cache.images.get(&key) {
                    Some((_, h)) => h.clone(),
                    None => {
                        let h = decode_image(&img.data_base64).map(|d| up.upload_image(&d));
                        cache.images.insert(key, (Arc::downgrade(&img.data_base64), h.clone()));
                        h
                    }
                };
                let Some(handle) = handle else { continue };
                let [ll, lr, _, ul] = img.corners.map(glam::Vec3::from);
                let (x, y) = (lr - ll, ul - ll);
                let z = x.cross(y).normalize_or_zero();
                let m = glam::Mat4::from_cols(x.extend(0.0), y.extend(0.0), z.extend(0.0), ll.extend(1.0));
                // Live (spline-image-1125 (6)): full colour while its sketch is edited, ~50 % opacity otherwise.
                let alpha = if editing { 1.0 } else { 0.5 };
                scene.instances.push(Instance::new(Drawable::Image(handle)).with_transform(m).with_color([1.0, 1.0, 1.0, alpha]).ignore_clip().layer(8));
            }
            let plane = sk.frame.normal.as_vec3();
            // Drawn a second time in the other ink, where a part behind it asks for that.
            let both = editing && view_look::any_asks_other_ink(&display.bodies);
            let own = if both { Ink::Own } else { Ink::Everywhere };
            if editing
                && display.bodies.iter().any(|b| !b.hidden)
                && let Some((under, round)) = view_look::sketch_rim(&lines, &points)
            {
                let mut rim = |under: &LineData, round: &PointData, ink: Ink| {
                    scene.instances.push(Instance::new(Drawable::Lines(up.upload_lines(under))).per_primitive_color().unpickable().ignore_clip().ink(ink).layer(10));
                    scene.instances.push(Instance::new(Drawable::Points(up.upload_points(round))).per_primitive_color().unpickable().ignore_clip().pick_plane(plane).ink(ink).layer(10));
                };
                rim(&under, &round, own);
                if both {
                    let (under, round) = view_look::in_other_ink(&under, &round);
                    rim(&under, &round, Ink::Other);
                }
            }
            let curves = Instance::new(Drawable::Lines(up.upload_lines(&lines))).per_primitive_color().ignore_clip().pick_plane(plane).ink(own).layer(10);
            // Out of a sketch a shown sketch's curves pick through the parts (live2 dc574-dblmid: Sketch 1's back line
            // under the block's top face lights, and a click there selects it).
            let curves = if opts.editing_sketch.is_none() && !opts.shown_for_now.contains(&sk.feature) { curves.pick_over() } else { curves };
            let dots = Instance::new(Drawable::Points(up.upload_points(&points))).per_primitive_color().ignore_clip().pick_plane(plane).ink(own).layer(11);
            // A lit curve's band over its unlit end points, a lit point over the band (live hover-matrix-1121 sk/line-*,
            // ps/sketch-line-*: the band covers the end dot; skasm/hm-sk-1122 c1a: a hovered end on a selected line).
            let lit = (curves.clone().unpickable().selected_only().over_lines(), dots.clone().unpickable().selected_only().over_lines());
            scene.instances.extend([curves.unlit_only(), dots.unlit_only(), lit.0, lit.1]);
            if both {
                let (lines, points) = view_look::in_other_ink(&lines, &points);
                let again = |d: Drawable| Instance::new(d).per_primitive_color().ignore_clip().pick_plane(plane).unpickable().ink(Ink::Other);
                let (curves, dots) = (again(Drawable::Lines(up.upload_lines(&lines))).layer(10), again(Drawable::Points(up.upload_points(&points))).layer(11));
                let lit = (curves.clone().selected_only().over_lines(), dots.clone().selected_only().over_lines());
                scene.instances.extend([curves.unlit_only(), dots.unlit_only(), lit.0, lit.1]);
            }
            // Graphics preferences "Underconstrained occluded color": the parts of
            // the edited sketch's underconstrained geometry hidden behind parts.
            if editing {
                let oc = theme::rgb8(opts.graphics.sketch_under_occluded);
                let mut hidden = LineData::default();
                for (k, c) in sk.curves.iter().enumerate().filter(|(_, c)| c.state == SketchEntityState::Under && !c.external && !c.handle) {
                    let style = view_look::sketch_line() | if c.construction { LineSegment::CONSTRUCTION } else { 0 };
                    hidden.push_polyline(split.curve(k), oc, 0, opts.graphics.sketch_line_width, style);
                }
                let hidden_pts = PointData {
                    points: sk.points.iter().filter(|p| p.state == SketchEntityState::Under).map(|p| PointSprite { position: p.position, color: oc, pick_id: 0, size: if p.standalone { 7.0 } else if p.handle { 3.5 } else { 7.0 }, style: 0, _pad: 0 }).collect(),
                };
                if !hidden.segments.is_empty() {
                    scene.instances.push(Instance::new(Drawable::Lines(up.upload_lines(&hidden))).per_primitive_color().unpickable().hidden_only().ignore_clip().layer(10));
                }
                if !hidden_pts.points.is_empty() {
                    scene.instances.push(Instance::new(Drawable::Points(up.upload_points(&hidden_pts))).per_primitive_color().unpickable().hidden_only().ignore_clip().layer(11));
                }
            } else if !through {
                // A shown sketch's curves behind a part: dashed in their colour (live workflow 11: a line under the
                // plate's top face; Shift+H 1673: "dashed through the part").
                let mut hidden = LineData::default();
                for (k, c) in sk.curves.iter().enumerate().filter(|(_, c)| !c.handle) {
                    hidden.push_polyline(split.curve(k), sketch_curve_color(opts, sk, c), 0, opts.graphics.inactive_line_width, LineSegment::DASHED | view_look::sketch_line());
                }
                if !hidden.segments.is_empty() {
                    scene.instances.push(Instance::new(Drawable::Lines(up.upload_lines(&hidden))).per_primitive_color().unpickable().hidden_only().ignore_clip().layer(10));
                }
            }
            // Regions: invisible, pickable; highlight overlay added on hover/selection.
            // All regions of a sketch share one mesh (vertices carry their region's
            // pick id), so a sketch with hundreds of regions is one draw call.
            let n: [f32; 3] = sk.frame.normal.as_vec3().into();
            let mut mesh = MeshData::default();
            // While editing, the face's imprinted pieces are picked but not filled (live of468-use-face: a click inside
            // the face picks it; only the sketch's own loops are filled).
            let mut imprinted = MeshData::default();
            for (k, r) in sk.regions.iter().enumerate() {
                let (positions, indices) = split.fill(k);
                let id = picks.push(PickTarget { reference: Reference::SketchRegion { sketch: sk.feature, key: r.key.clone() }, kind: PickKind::SketchRegion, anchor: None });
                let m = if editing && r.imprinted { &mut imprinted } else { &mut mesh };
                let base = m.positions.len() as u32;
                m.positions.extend_from_slice(positions);
                m.normals.extend(std::iter::repeat_n(n, positions.len()));
                m.pick_ids.extend(std::iter::repeat_n(id, positions.len()));
                m.indices.extend(indices.iter().map(|i| i + base));
            }
            if !imprinted.indices.is_empty() {
                scene.instances.push(Instance::new(Drawable::Mesh(up.upload_mesh(&imprinted))).with_color([0.0, 0.0, 0.0, 0.0]).pick_only().ignore_clip().layer(9));
            }
            if !mesh.indices.is_empty() {
                // The sketch being edited shows its closed regions filled
                // (`#9aa5af`; live sketch/17: rgb(221,226,230) over the plane's
                // rgb(245,248,250): 0.265). Dark: `#f2f2f2` at 20%
                // (`--os-sketch-face-color`), #616161 over one plane's #3d3d3d.
                let fill = if editing && !opts.sketch_dragging {
                    let c = theme::linear(theme::view().region.fill);
                    // Flat: lit, the fill came out darker and grayer
                    // ((215,218,221) over the plane).
                    // Picked as solid (live2 USER P0 11-17: the region beats the planes behind it; see-through, the
                    // planes drawn after it took its pixels in the pick).
                    Instance::new(Drawable::Mesh(up.upload_mesh(&mesh))).with_color(c).unlit().pick_solid(true)
                } else {
                    Instance::new(Drawable::Mesh(up.upload_mesh(&mesh))).with_color([0.0, 0.0, 0.0, 0.0]).pick_only()
                };
                scene.instances.push(fill.ignore_clip().layer(9));
                // A shown sketch's own closed loops at rest: filled light grey too (live2 feature-dialogs-1119
                // Lo-extrude-open.png: (227,230,233) over the white background, the editing fill at a third). Not on a
                // part's face (live behaviours "psui exited sketch dots and fill" c-1: its lines over the face's colour).
                if !editing && !sk.on_face {
                    let own: Vec<_> = sk.regions.iter().enumerate().filter(|(_, r)| !r.imprinted).map(|(k, _)| split.fill(k)).collect();
                    if !own.is_empty() {
                        let mut m = MeshData::default();
                        for (positions, indices) in own {
                            let base = m.positions.len() as u32;
                            m.positions.extend_from_slice(positions);
                            m.normals.extend(std::iter::repeat_n(n, positions.len()));
                            m.pick_ids.extend(std::iter::repeat_n(0, positions.len()));
                            m.indices.extend(indices.iter().map(|i| i + base));
                        }
                        let c = theme::linear(theme::view().region.fill);
                        scene.instances.push(Instance::new(Drawable::Mesh(up.upload_mesh(&m))).with_color([c[0], c[1], c[2], theme::pick(0.33, 0.2)]).unlit().unpickable().ignore_clip().layer(9));
                    }
                }
            }
        }
    }

    // ---------------------------------------------------------------- connectors
    // (Drawn and picked by `connector_glyphs` for each frame's camera.)
    for mc in &display.connectors {
        picks.push(PickTarget { reference: mc.reference.clone(), kind: PickKind::Connector, anchor: Some(mc.origin) });
    }

    let mut planes = opts.section.iter().map(|(n, d)| noshape_render::ClipPlane::new(n.as_vec3(), *d as f32));
    scene.clip = planes.next();
    scene.clip_extra = planes.take(2).collect();
    if let Some(slot) = opts.section_selected.and_then(|i| scene.clip_selected.get_mut(i)) {
        *slot = true;
    }
    let static_instances = scene.instances.len();
    scene.states = vec![0; picks.len() + 1];
    BuiltScene { scene, picks, static_instances, decals: decal_instances, consumed_from: u32::MAX, origin_glyphs, sketch_views, regions: Default::default() }
}

/// While a dialog previews: the edges of `base` (the model before the feature) the preview no longer has, as pick-only
/// lines with picks of their own, so a click where a consumed edge was still reaches it (live: a fillet's selected edge
/// clicked again leaves the field).
pub fn add_consumed_edge_picks(built: &mut BuiltScene, base: &StudioDisplay, up: &Uploader) {
    let mut lines = LineData::default();
    built.consumed_from = built.picks.len() as u32 + 1;
    for b in base.bodies.iter().filter(|b| !b.hidden) {
        for (e, pl) in b.edge_refs.iter().zip(&b.mesh.edges) {
            if !built.picks.ids_for(e).is_empty() {
                continue;
            }
            let id = built.picks.push(PickTarget { reference: e.clone(), kind: PickKind::Edge, anchor: None });
            lines.push_polyline(pl, [0, 0, 0, 0], id, noshape_render::scene::PART_EDGE_WIDTH, 0);
        }
    }
    if lines.segments.is_empty() {
        return;
    }
    built.scene.instances.insert(built.static_instances, Instance::new(Drawable::Lines(up.upload_lines(&lines))).per_primitive_color().pick_only().layer(1));
    built.static_instances += 1;
    built.scene.states.resize(built.picks.len() + 1, 0);
}

/// A shown sketch curve's drawn colour: custom sketch appearance (Edit sketch appearance) when not editing, a handle
/// arm's grey, else the Graphics preferences' colour for its state.
pub fn sketch_curve_color(opts: &SceneOptions, sk: &noshape_model::display::SketchDisplay, c: &noshape_model::display::SketchCurveDisplay) -> [u8; 4] {
    let editing = opts.editing_sketch == Some(sk.feature);
    match sk.color.filter(|_| !editing) {
        Some(c) => lin_to_u8(c),
        // (A handle arm: Onshape's thin grey handle line, sketch/100–101.)
        None if c.handle => theme::view().sketch.handle.rgb8(),
        None => sketch_color(&opts.graphics, c.state, c.construction, editing || opts.through_sketches.contains(&sk.feature), c.external),
    }
}

fn sketch_color(g: &crate::graphics_prefs::GraphicsPrefs, st: SketchEntityState, construction: bool, editing: bool, external: bool) -> [u8; 4] {
    // Constrained / underconstrained / inactive colors come from the Graphics preferences.
    let hex = if !editing {
        g.inactive_color
    } else if external {
        // Used (projected) geometry is fixed by its Use constraint: Onshape
        // draws it in the constrained color (live sketch/202).
        g.sketch_constrained
    } else {
        match st {
            SketchEntityState::Under => g.sketch_under,
            SketchEntityState::Full => g.sketch_constrained,
            // Construction geometry stays in the constrained colour over-defined (live sketch-hover-over-d).
            SketchEntityState::Over if construction => g.sketch_constrained,
            SketchEntityState::Over => theme::view().sketch.conflict.hex(),
            SketchEntityState::Inactive => g.inactive_color,
        }
    };
    let a = if construction && !view_look::new_look() { 200 } else { 255 };
    let hex = theme::sketch_color_for_theme(hex);
    [((hex >> 16) & 0xff) as u8, ((hex >> 8) & 0xff) as u8, (hex & 0xff) as u8, a]
}

/// A plane name's size on screen at any zoom, smaller only on a plane too small for it (live client
/// `PLANE_TEXT_HEIGHT_PX` 20, Flama; circmid-1698 0-top-view: cap 14 px, its ink 2 px in from the plane's corner and the
/// baseline 17 px down). Logical px; our font's cap is 0.76 of its ascender.
const PLANE_NAME_ASC_PX: f64 = 18.4;
const PLANE_NAME_BASELINE_PX: f64 = 17.0;
/// Our font's cap, a share of its ascender.
const PLANE_NAME_CAP: f64 = 0.76;

/// Where a name starts and how far down its baseline is for the same room before its first letter as above its capitals.
fn even_name(contours: &[Vec<glam::DVec2>], inset: f64) -> (f64, f64) {
    (contours.iter().flatten().fold(f64::MAX, |a, q| a.min(q.x)), inset + PLANE_NAME_CAP * PLANE_NAME_ASC_PX)
}

/// A plane's name in its plane, at its upper left corner, with a rim of `rim_width` px round it.
fn plane_name(up: &Uploader, pl: &PlaneDisplay, ink: noshape_theme::Color, rim_width: f32) -> impl Iterator<Item = Instance> {
    let f = &pl.frame;
    let contours = plane_name_contours(&pl.name);
    let look = &theme::view().plane;
    let inset = f64::from(look.name_inset);
    let (left, baseline) = if crate::view_look::new_look() { even_name(&contours, inset) } else { (0.0, PLANE_NAME_BASELINE_PX) };
    // In pixels from the corner, in the plane: the renderer sizes it for each frame's camera.
    let to_px = |q: glam::DVec2| glam::DVec3::new(inset + (q.x - left) * PLANE_NAME_ASC_PX, q.y * PLANE_NAME_ASC_PX - baseline, 0.0);
    let rim = (rim_width > 0.0).then(|| noshape_render::overlay::rim_mesh(&contours, 2.0 * f64::from(rim_width) / PLANE_NAME_ASC_PX, to_px, glam::DVec3::Z)).flatten();
    let name = noshape_render::overlay::fill_mesh(&contours, to_px, glam::DVec3::Z);
    // Live shrinks the name's text box (the ink, 2 px padding, a 24 px line) only to fit the plane's half width and
    // half height.
    let ink_w = contours.iter().flatten().fold(0.0_f64, |a, q| a.max(q.x - left)) * PLANE_NAME_ASC_PX;
    let max = (pl.half_width / (ink_w + 2.0 * inset)).min(pl.half_height / (24.0 + 2.0 * inset)) as f32;
    // Inside a rounded corner.
    let round = 2.0 * pl.half_width.min(pl.half_height) * f64::from(look.corner) * 0.35;
    let corner = (pl.corner(-1.0, 1.0) + (f.x - f.y) * round).as_vec3();
    let frame = glam::Mat4::from_cols(f.x.as_vec3().extend(0.0), f.y.as_vec3().extend(0.0), f.normal.as_vec3().extend(0.0), corner.extend(1.0));
    // Just under 1: drawn with the see-through meshes, so it writes no depth and ambient occlusion leaves it alone (it
    // darkened the name by 8 per cent); parts in front still hide it.
    [(rim, look.rim, true), (name, ink, false)].into_iter().filter_map(|(m, c, rim)| Some((m?, theme::linear(c), rim))).map(move |(m, c, rim)| {
        let name = Instance::new(Drawable::Mesh(up.upload_mesh(&m))).with_transform(frame).pixel_sized(max).with_color([c[0], c[1], c[2], 0.998]).unlit().unpickable().ignore_clip().over_transparent().layer(5);
        // Over the plane alone the letters are plain.
        if rim { name.over_parts() } else { name }
    })
}

/// A plane's border, its corners rounded by `share` of its shorter side.
fn plane_ring(pl: &PlaneDisplay, share: f64) -> Vec<[f32; 3]> {
    const STEPS: usize = 8;
    if share <= 0.0 {
        return [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(u, v)| pl.corner(u, v).as_vec3().into()).to_vec();
    }
    let r = 2.0 * pl.half_width.min(pl.half_height) * share;
    let (ru, rv) = (r / pl.half_width.max(1e-12), r / pl.half_height.max(1e-12));
    let corner = |k: usize| [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)][k];
    (0..4 * (STEPS + 1))
        .map(|i| {
            let (k, step) = (i / (STEPS + 1), i % (STEPS + 1));
            let (u, v) = corner(k);
            let (sin, cos) = ((k as f64 + step as f64 / STEPS as f64) * std::f64::consts::FRAC_PI_2).sin_cos();
            pl.corner(u * (1.0 - ru) + cos * ru, v * (1.0 - rv) + sin * rv).as_vec3().into()
        })
        .collect()
}

/// A convex ring filled.
fn ring_mesh(ring: &[[f32; 3]], normal: [f32; 3], pick_id: u32) -> MeshData {
    let n = ring.len() as u32;
    MeshData { positions: ring.to_vec(), normals: vec![normal; ring.len()], pick_ids: vec![pick_id; ring.len()], indices: (1..n - 1).flat_map(|i| [0, i, i + 1]).collect() }
}

type Contours = Arc<Vec<Vec<glam::DVec2>>>;

/// A plane name's glyph outlines (ascender 1), laid out once per name.
fn plane_name_contours(name: &str) -> Contours {
    thread_local! {
        /// Classic's and the new look's.
        static CACHE: std::cell::RefCell<[HashMap<String, Contours>; 2]> = Default::default();
    }
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        let c = &mut c[usize::from(crate::view_look::new_look())];
        if let Some(t) = c.get(name) {
            return t.clone();
        }
        // Renames could grow it without bound.
        if c.len() > 512 {
            c.clear();
        }
        let t = Arc::new(crate::view_look::label(name).polylines(6));
        c.insert(name.to_string(), t.clone());
        t
    })
}

/// A rigid 3x4 row-major placement (`SharedMesh::transform`) as a matrix.
fn placement_matrix(m: &[f64; 12]) -> glam::Mat4 {
    let c = |i: usize| m[i] as f32;
    glam::Mat4::from_cols(glam::Vec4::new(c(0), c(4), c(8), 0.0), glam::Vec4::new(c(1), c(5), c(9), 0.0), glam::Vec4::new(c(2), c(6), c(10), 0.0), glam::Vec4::new(c(3), c(7), c(11), 1.0))
}

/// Per-vertex local face id (1-based) from face index ranges.
pub(crate) fn face_pick_ids(m: &noshape_model::display::MeshBuffers) -> Vec<u32> {
    let mut pick_ids = vec![0u32; m.positions.len()];
    for (fi, &(start, count)) in m.face_ranges.iter().enumerate() {
        for &ix in &m.indices[start as usize..(start + count) as usize] {
            if let Some(p) = pick_ids.get_mut(ix as usize) {
                *p = fi as u32 + 1;
            }
        }
    }
    pick_ids
}

/// A sketch image (base64 PNG / JPEG / GIF / BMP) as a unit-square textured
/// quad; the instance transform places it in its box.
fn decode_image(data_base64: &str) -> Option<ImageData> {
    let bytes = noshape_model::sketch_feature::base64_decode(data_base64)?;
    let rgba = image::load_from_memory(&bytes).ok()?.to_rgba8();
    let (width, height) = rgba.dimensions();
    Some(ImageData { corners: [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]], width, height, rgba: rgba.into_raw() })
}

/// The display levels [`build`] draws for each shown body that aren't uploaded yet, uploaded on every core (NIST's
/// 400 bodies took ~330 ms on one, mostly their silhouette edges); returns how many.
fn upload_bodies_in_parallel(display: &StudioDisplay, opts: &SceneOptions, cache: &mut GpuCache, up: &Uploader) -> usize {
    let mut todo: Vec<Arc<noshape_model::display::MeshBuffers>> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for b in display.bodies.iter().filter(|b| !b.hidden) {
        let colors = opts.vertex_colors.as_ref().and_then(|m| m.get(&b.id)).filter(|c| c.len() == b.mesh.positions.len());
        let replaced = opts.replaced_meshes.as_ref().and_then(|m| m.get(&b.id));
        let shared = SharedMesh::of(display, b).filter(|_| colors.is_none() && replaced.is_none() && !noshape_render::renderer::instancing_disabled());
        let finest = shared.map_or(&b.mesh, |s| &s.mesh);
        let coarser: &[Arc<noshape_model::display::MeshBuffers>] = if colors.is_some() || replaced.is_some() { &[] } else { shared.map_or(&b.coarser[..], |s| &s.coarser[..]) };
        for m in coarser.iter().chain(std::iter::once(finest)) {
            let key = Arc::as_ptr(m) as usize;
            if !cache.bodies.contains_key(&key) && seen.insert(key) {
                todo.push(m.clone());
            }
        }
    }
    if todo.len() < 2 {
        return 0;
    }
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(todo.len());
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done: Vec<(usize, CachedBody)> = std::thread::scope(|s| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    let mut out = Vec::new();
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(m) = todo.get(i) else { break };
                        out.push((i, upload_body(m, up)));
                    }
                    out
                })
            })
            .collect();
        workers.into_iter().flat_map(|w| w.join().unwrap_or_default()).collect()
    });
    let n = done.len();
    for (i, body) in done {
        let m = &todo[i];
        cache.bodies.insert(Arc::as_ptr(m) as usize, (Arc::downgrade(m), Arc::new(body)));
    }
    n
}

fn upload_body(m: &noshape_model::display::MeshBuffers, up: &Uploader) -> CachedBody {
    let pick_ids = face_pick_ids(m);

    let mut lines = LineData::default();
    lines.segments.reserve(m.edges.iter().map(|e| e.len().saturating_sub(1)).sum());
    for (ei, pl) in m.edges.iter().enumerate() {
        // Onshape DEFAULT_LINE_WIDTH 1 (live EDGE-HIGHLIGHT-LOOK: a plain edge is 1 CSS px, antialiased); picked at
        // that width, no hold (live reach-px-1119: lit from 5 px, gone at 6, a click 4 px out takes it).
        lines.push_polyline(pl, [0, 0, 0, 255], ei as u32 + 1, 1.0, LineSegment::CORE | LineSegment::DRAWN_PICK);
    }
    let points = PointData {
        points: m.vertices.iter().enumerate().map(|(i, p)| PointSprite { position: *p, color: [255; 4], pick_id: i as u32 + 1, size: 6.0, style: 0, _pad: 0 }).collect(),
    };
    let mesh_lines = (!m.mesh_lines.is_empty()).then(|| {
        let mut l = LineData::default();
        l.segments.reserve(m.mesh_lines.len() / 2);
        for s in m.mesh_lines.as_chunks::<2>().0 {
            l.push_polyline(s, [0, 0, 0, 255], 0, 1.0, 0);
        }
        up.upload_lines(&l)
    });
    let sil = silhouette_edges(m);
    let silhouettes = (!sil.segments.is_empty()).then(|| up.upload_silhouettes(&sil));
    let edge_lods = edge_lods(m, up);
    CachedBody { mesh: up.upload_mesh_parts(&m.positions, &m.normals, &pick_ids, &m.indices), edges: up.upload_lines(&lines), vertices: up.upload_points(&points), mesh_lines, silhouettes, edge_lods }
}

/// A mesh's edges at each coarser line level (uploaded; empty without
/// edges).
pub fn edge_lods(m: &noshape_model::display::MeshBuffers, up: &Uploader) -> Vec<LinesHandle> {
    let Some((lo, hi)) = noshape_render::scene::bounds_of(m.positions.iter().copied()) else { return Vec::new() };
    if m.edges.is_empty() {
        return Vec::new();
    }
    noshape_render::scene::edge_line_lods(&m.edges, (hi - lo).length()).iter().map(|l| up.upload_lines(l)).collect()
}

/// Onshape's edge-based silhouettes: every tessellation edge inside a face
/// (shared by two of its triangles) whose two facets aren't coplanar, with
/// both facet normals; the renderer draws the ones where one facet faces
/// the viewer and the other doesn't, like the part's edges (`PART_EDGE_WIDTH`).
/// Where a face closes on itself (a cylinder's seam) each side has vertices of
/// its own, so those are paired by position.
pub fn silhouette_edges(m: &noshape_model::display::MeshBuffers) -> SilhouetteData {
    let mut out = SilhouetteData::default();
    let p = |i: u32| glam::Vec3::from_array(m.positions[i as usize]);
    let candidate = |out: &mut SilhouetteData, fi: usize, (a, b): (u32, u32), n1: glam::Vec3, n2: glam::Vec3| {
        if n1.dot(n2) < 1.0 - 1e-6 {
            out.segments.push(SilhouetteSegment { a: m.positions[a as usize], b: m.positions[b as usize], n1: n1.into(), n2: n2.into(), pick_id: fi as u32 + 1, width: noshape_render::scene::PART_EDGE_WIDTH });
        }
    };
    for (fi, &(start, count)) in m.face_ranges.iter().enumerate() {
        let before = out.segments.len();
        let tris = m.indices[start as usize..(start + count) as usize].as_chunks::<3>().0;
        // Each side by its (smaller, larger) vertex index: the first
        // triangle's normal, until the second one comes.
        let mut open: HashMap<(u32, u32), glam::Vec3> = HashMap::new();
        for t in tris {
            if t.iter().any(|&i| i as usize >= m.positions.len()) {
                continue;
            }
            let n = (p(t[1]) - p(t[0])).cross(p(t[2]) - p(t[0])).normalize_or_zero();
            if n == glam::Vec3::ZERO {
                continue;
            }
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                let key = (a.min(b), a.max(b));
                match open.remove(&key) {
                    Some(other) => candidate(&mut out, fi, (a, b), other, n),
                    None => {
                        open.insert(key, n);
                    }
                }
            }
        }
        if out.segments.len() == before {
            continue;
        }
        let q = |i: u32| m.positions[i as usize].map(|v| (f64::from(v) * 1e6).round() as i64);
        let mut seam: HashMap<EdgeKey, glam::Vec3> = HashMap::new();
        for (key, n) in open {
            let (qa, qb) = (q(key.0), q(key.1));
            if qa == qb {
                continue;
            }
            let place = if qa <= qb { (qa, qb) } else { (qb, qa) };
            match seam.remove(&place) {
                Some(other) => candidate(&mut out, fi, key, other, n),
                None => {
                    seam.insert(place, n);
                }
            }
        }
    }
    out
}

/// Apply hover/selection state and rebuild highlight overlays for pick-only
/// elements. Returns a new scene sharing all static GPU buffers.
/// `errors`: the inputs a failing edited feature blames. Live (errors-1123 extrude depth0, chamfer too-big): drawn red
/// instead of the orange selection: edges and face outlines red, sketch regions red-outlined with a light red fill, no
/// face fill; its other inputs stay orange (upnext, draft, loft…). `accent` (hovered parts and rows) keeps its colour.
/// How [`with_highlights`] lights the selection: in the error colour (a failed feature's picks), and as an open
/// feature dialog's picks (`dialog`: a plane picked there takes the light dialog fill, live feel/mirror 33, not a
/// selected plane's amber).
#[derive(Clone, Copy, Debug, Default)]
pub struct Highlighting<'a> {
    pub errors: &'a [Reference],
    pub dialog: bool,
    /// Selected parts drawn by their outline alone, in their own colour (an open part appearance editor: live
    /// tools-1119 a1-appearance, a2-red).
    pub untinted_parts: bool,
    /// Selected faces drawn by their boundary alone, in their own colour (an open face or feature appearance editor:
    /// live appearance-1123 q1-face-appearance-dialog, q1-feature-appearance-dialog).
    pub untinted_faces: bool,
    /// Parts showing an analysis's colours: picked, they and their faces keep them and are outlined (live
    /// hm1228-thickness-picked).
    pub mapped: &'a [noshape_model::BodyId],
    /// Picked regions drawn by their outline alone: a preview whose tool fails or misses every part (live errors-1123
    /// extrude remove-miss, add-miss: the region outline orange, no fill).
    pub regions_outlined: bool,
    /// A sketch's row hovered: its curves take the hover band, as hovered in the graphics (live hover-list-1122 p02, p27).
    pub curves_hovered: bool,
    /// A Sheet metal table row or a flat view bend hovered: its faces lit as hovered in the graphics, the pale orange
    /// fill and outline (live workflows-1123 02 s19, qa SM-TABLE-BEND-LIT-LOOK), not the accent's amber.
    pub faces_hovered: bool,
    /// Lit as hovered with the hovered reference (a hovered text's strokes: live sketch-hover-text-states #fcc484).
    pub hovered_too: &'a [Reference],
    /// The sketch being edited: its selected regions take the sketch's amber fill, not a picked region's tint.
    pub editing_sketch: Option<FeatureId>,
    /// The hovered vertex is under a mate connector field's white corner mark: its disc depth-tested, the mark over its
    /// middle (live mc-infer-1122 ps-corner), as the assembly's `hover_vertex_open`.
    pub vertex_marked: bool,
    /// [`SceneOptions::sketch_view`], for the highlighted regions.
    pub sketch_view: Option<(noshape_render::Camera, glam::DVec2)>,
}

#[allow(clippy::too_many_arguments)]
pub fn with_highlights(built: &BuiltScene, display: &StudioDisplay, selection: &[Reference], hover: Option<&Reference>, accent: &[Reference], extra: Vec<Instance>, mode: Highlighting, up: &Uploader) -> Scene {
    let Highlighting { errors, dialog, untinted_parts, untinted_faces, mapped, regions_outlined, curves_hovered, faces_hovered, hovered_too, editing_sketch, vertex_marked, sketch_view } = mode;
    let _t = noshape_render::perf::scope("s.with_highlights");
    let mut scene = Scene { instances: built.scene.instances[..built.static_instances].to_vec(), states: vec![0; built.picks.len() + 1], clip: built.scene.clip, clip_extra: built.scene.clip_extra.clone(), clip_selected: built.scene.clip_selected, clip_hovered: [false; 3], compare: built.scene.compare, preview_mix: built.scene.preview_mix, section_interference: built.scene.section_interference, hover_outline: false, hover_outline_rgb: None, body_outline: false, body_outline_rgb: None, no_occlusion: built.scene.no_occlusion, no_ground_shadow: built.scene.no_ground_shadow, desk: built.scene.desk };
    let mut overlay_pts = PointData::default();
    // (mesh, colour, flat after the see-through meshes, a picked region's tint)
    // (mesh, colour, picked, tint, pick through)
    let mut overlay_regions: Vec<(MeshData, [f32; 4], bool, bool, bool)> = Vec::new();
    let mut lit_names: Vec<Instance> = Vec::new();
    let mut overlay_lines = LineData::default();
    let mut hidden_hover = LineData::default();
    let sel_color = theme::linear(theme::view().highlight.selected);
    let err_color = theme::linear(theme::view().error.line);
    let hov_color = theme::linear(theme::view().highlight.hover);
    // Onshape outlines hovered and selected faces (their boundary edges
    // light orange / amber) instead of tinting a hovered face.
    // Lit faces (pick id, flag): their boundary edges are found from their ids after the marks.
    let mut lit_faces: Vec<(u32, u32)> = Vec::new();
    // Faces without edges (a mesh part's mesh face) get the part's
    // silhouette outline instead (live G35: light orange on hover, orange
    // around the selected part).
    let mut silhouette: Vec<u32> = Vec::new();

    let mut mark = |r: &Reference, flag: u32, scene: &mut Scene| {
        // A sketch region is drawn from the display, also when its sketch
        // is hidden (no picks): the usual case for an extrude's region.
        if let Reference::SketchRegion { sketch, key } = r
            && let Some(sk) = display.sketches.iter().find(|s| s.feature == *sketch)
            && let Some(reg) = sk.regions.iter().find(|g| &g.key == key)
        {
            let split = built.region(sk, reg, sketch_view);
            let reg = &*split;
            // Live (dialogs/extrude-02, 04): a hovered region shows only
            // its boundary in light orange; a selected one is filled
            // amber with an amber boundary.
            let hovered = flag == state::HOVER;
            let error = flag == state::ERROR;
            let c = if hovered { hov_color } else if error { err_color } else { sel_color };
            // Region meshes sit 1 µm above the plane (regen
            // display.rs); the outline goes back onto the plane so
            // it doesn't count as hiding the sketch's own curves
            // (the underconstrained-occluded pass drew them #4040ff).
            let down = (sk.frame.normal * 1e-6).as_vec3();
            let flat = |p: [f32; 3]| -> [f32; 3] { (glam::Vec3::from(p) - down).into() };
            let outline = region_outline(&reg.positions, &reg.indices);
            // A hovered region's boundary shared with a picked region keeps the picked colour (live
            // hover-tool-state-1203 §2: the inner disk hovered beside a picked ring, chg 0).
            let picked: Vec<([f32; 3], [f32; 3])> = if hovered {
                selection
                    .iter()
                    .filter_map(|s| match s {
                        Reference::SketchRegion { sketch: s2, key: k2 } if s2 == sketch && k2 != key => sk.regions.iter().find(|g| &g.key == k2),
                        _ => None,
                    })
                    .flat_map(|g| {
                        let g = built.region(sk, g, sketch_view);
                        region_outline(&g.positions, &g.indices)
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let on_picked = |a: [f32; 3], b: [f32; 3]| {
                let (a, b) = (glam::Vec3::from(a), glam::Vec3::from(b));
                let (m, tol) = ((a + b) * 0.5, a.distance(b) * 0.25);
                picked.iter().any(|&(p, q)| {
                    let (p, q) = (glam::Vec3::from(p), glam::Vec3::from(q));
                    let t = ((m - p).dot(q - p) / (q - p).length_squared().max(f32::MIN_POSITIVE)).clamp(0.0, 1.0);
                    m.distance(p + (q - p) * t) < tol
                })
            };
            // Classic: a part's edge along it shows through.
            let outline_style = if crate::view_look::solid_marks() { LineSegment::SMOOTH | LineSegment::LIFTED } else { 0 };
            for &(a, b) in outline.iter().filter(|&&(a, b)| !on_picked(a, b)) {
                // Live (dialogs/extrude-02, 03): 3 rows of colour on a 30°
                // edge (~2.6 px), hovered or picked.
                overlay_lines.segments.push(LineSegment { a: flat(a), b: flat(b), color: lin_to_u8(c), pick_id: 0, width: 3.0, style: outline_style, dash_from: 0.0 });
            }
            // Live part-studio/2028: a picked region shows its corners as
            // small grey dots.
            if !hovered {
                let ends: Vec<glam::Vec3> = sk.points.iter().filter(|q| !q.standalone && !q.center && !q.handle && !q.tip && !q.external).map(|q| glam::Vec3::from(q.position)).collect();
                for p in outline_corners(&outline, &ends) {
                    overlay_pts.points.push(PointSprite { position: flat(p), color: crate::view_look::mark([155, 155, 155, 255], theme::view().sketch.inactive), pick_id: 0, size: 3.5, style: LineSegment::ON_TOP, _pad: 0 });
                }
            }
            if !hovered && !regions_outlined {
                let n: [f32; 3] = sk.frame.normal.as_vec3().into();
                let editing = editing_sketch == Some(*sketch);
                let fill = if error {
                    [c[0], c[1], c[2], 0.3]
                } else if editing {
                    theme::linear(theme::view().region.selected)
                } else {
                    theme::linear(theme::view().region.picked)
                };
                overlay_regions.push((MeshData { positions: reg.positions.clone(), normals: vec![n; reg.positions.len()], pick_ids: vec![0; reg.positions.len()], indices: reg.indices.clone() }, fill, !error, !error && !editing, false));
            }
        }
        // A hovered or selected datum plane (live behaviours "icons2
        // plane/origin highlight", selection/01): a ~3 px solid border,
        // #ffc685 hovered / #ffa90a selected; selected, a solid amber fill
        // too. Hover leaves the fill as it is (the plane's own state isn't
        // set, it would tint the fill).
        let plane_lit = (flag == state::SELECTED || flag == state::HOVER)
            && built.picks.ids_for(r).iter().any(|&id| built.picks.get(id).is_some_and(|t| t.kind == PickKind::Plane));
        if plane_lit && let Some(pl) = display.planes.iter().find(|p| !p.hidden && &p.reference == r) {
            let f = &pl.frame;
            let ring = plane_ring(pl, f64::from(theme::view().plane.corner));
            if flag == state::SELECTED {
                let n: [f32; 3] = f.normal.as_vec3().into();
                let fill = theme::linear(if dialog { theme::view().plane.picked } else { theme::view().plane.selected });
                overlay_regions.push((ring_mesh(&ring, n, 0), fill, true, false, true));
            }
            // The fill would hide the name.
            if flag == state::SELECTED && !dialog && crate::view_look::new_look() && !matches!(pl.reference, Reference::ConstructionPlane { .. }) {
                lit_names.extend(plane_name(up, pl, theme::view().plane.selected_text, 0.0));
            }
            let border = if flag == state::HOVER { hov_color } else if flag == state::ERROR { err_color } else { sel_color };
            let border_style = LineSegment::ON_TOP | if crate::view_look::solid_marks() { LineSegment::SMOOTH } else { 0 };
            for i in 0..ring.len() {
                // Over the parts in front of it, hovered or selected (live box-drag-plane-border-1123; at rest the
                // plain border and the selected fill stay hidden by them).
                overlay_lines.segments.push(LineSegment { a: ring[i], b: ring[(i + 1) % ring.len()], color: lin_to_u8(border), pick_id: 0, width: 3.0, style: border_style, dash_from: 0.0 });
            }
        }
        for &id in built.picks.ids_for(r) {
            let t = built.picks.get(id);
            // An erroring input face shows only its red outline; a lit
            // plane its overlay above; a hovered sketch region only its
            // boundary (live sketch/25: the fill doesn't change).
            let face = t.is_some_and(|t| t.kind == PickKind::Face);
            let own_colours = || untinted_faces || (!mapped.is_empty() && built.picks.face_at(id).and_then(|(bi, ..)| display.bodies.get(bi)).is_some_and(|b| mapped.contains(&b.id)));
            if !(face && (flag == state::ERROR || (flag == state::SELECTED && own_colours()))) && !plane_lit && !(flag == state::HOVER && t.is_some_and(|t| t.kind == PickKind::SketchRegion)) {
                scene.add_flag(id, flag);
            }
            let Some(t) = t else { continue };
            match t.kind {
                PickKind::Vertex => {
                    if let Some(a) = t.anchor {
                        let p: [f32; 3] = a.as_vec3().into();
                        if flag == state::ERROR {
                            overlay_pts.points.push(PointSprite { position: p, color: lin_to_u8(err_color), pick_id: 0, size: 8.0, style: LineSegment::ON_TOP, _pad: 0 });
                        } else {
                            let c = if flag == state::HOVER { hov_color } else { sel_color };
                            let under = vertex_marked && flag == state::HOVER;
                            overlay_pts.points.extend(vertex_disc(p, lin_to_u8(c)).map(|p| PointSprite { style: if under { p.style & !LineSegment::ON_TOP } else { p.style }, ..p }));
                        }
                    }
                }
                PickKind::Face if flag & (state::HOVER | state::SELECTED | state::ERROR) != 0 => lit_faces.push((id, flag)),
                _ => {}
            }
        }
    };
    // Hovered parts and list rows, never red: the error colours only the
    // failing feature's inputs (qa PART-HOVER-RED: a part hovered for an
    // empty Split was drawn red; live's part hover is the light orange).
    for r in accent {
        // A part a hovered feature row made: its outline in hover orange, as its part row hovered (live hover-list-1122
        // p01); nothing while it is selected (p14).
        if let Reference::Body(b) = r
            && let Some(body) = display.body(b).filter(|b| !b.hidden && !b.face_refs.is_empty())
        {
            if !selection.contains(r) {
                for f in &body.face_refs {
                    for &id in built.picks.ids_for(f) {
                        scene.add_flag(id, state::HOVER | state::OUTLINE);
                        scene.hover_outline = true;
                    }
                }
            }
            continue;
        }
        let hovered = (curves_hovered && matches!(r, Reference::SketchEntity { .. })) || (faces_hovered && matches!(r, Reference::Face(_)));
        let lit = if hovered { state::HOVER } else { state::ACCENT };
        mark(r, lit, &mut scene);
        if faces_hovered && matches!(r, Reference::Face(_)) {
            for &id in built.picks.ids_for(r) {
                scene.add_flag(id, state::FILLED);
            }
        }
    }
    // A whole selected part: Onshape's lighter part amber (live #c09039 …
    // #f0b850, part-studio/09), not a selected face's. In a dialog its band, also while the feature fails (live
    // workflow 19 step 10: Subtract's Tools Part 2 with no Targets yet).
    for r in selection {
        let error = errors.contains(r);
        if let Reference::Body(b) = r
            && (untinted_parts || mapped.contains(b))
            && let Some(body) = display.body(b).filter(|b| !b.face_refs.is_empty())
        {
            for f in &body.face_refs {
                for &id in built.picks.ids_for(f) {
                    scene.add_flag(id, state::OUTLINE | state::BAND);
                }
            }
            scene.body_outline = true;
            continue;
        }
        // A part its selected feature row made: a selected face's amber on every face, its edges plain under it and one
        // #FFA90A silhouette round it (live hover-list-1122 p13), not each face's boundary.
        if !error
            && let Reference::Body(b) = r
            && selection.contains(&Reference::Feature(b.feature))
            && let Some(body) = display.body(b).filter(|b| !b.face_refs.is_empty())
        {
            for f in &body.face_refs {
                for &id in built.picks.ids_for(f) {
                    scene.add_flag(id, state::SELECTED | state::OUTLINE | state::BAND);
                }
            }
            for e in body.edge_refs.iter().filter(|e| !selection.contains(e)) {
                for &id in built.picks.ids_for(e) {
                    scene.add_flag(id, state::BODY);
                }
            }
            scene.body_outline = true;
            let [r, g, b, _] = theme::view().highlight.selected.rgb8();
            scene.body_outline_rgb = Some([r, g, b]);
            continue;
        }
        let flag = if error {
            state::ERROR
        } else if matches!(r, Reference::Body(_)) {
            state::SELECTED | state::BODY
        } else if dialog && matches!(r, Reference::Face(_)) {
            // A face in a feature dialog's field: its shading under a light tint, its boundary orange (live workflows 2,
            // 11, 12, 21: 20 % #FFA90A, where a face selected outside a dialog is amber).
            state::SELECTED | state::TINT
        } else {
            state::SELECTED
        };
        mark(r, flag, &mut scene);
        // A curve (its Curves row): drawn as its edges selected, as when
        // picked in the graphics (CURVE-ROW-NO-HIGHLIGHT).
        if let Reference::Body(b) = r
            && let Some(body) = display.body(b).filter(|b| b.face_refs.is_empty())
        {
            for e in &body.edge_refs {
                mark(e, if error { state::ERROR } else { state::SELECTED }, &mut scene);
            }
        }
        // A whole part: its faces take the part amber, their boundaries the plain edges under it (live2
        // hl-pixels-1118: the internal top-front edge stays dark, only the silhouette is outlined); a face selected
        // itself as well keeps a selected face's look and border.
        if !error
            && let Reference::Body(b) = r
            && let Some(body) = display.body(b)
        {
            for f in body.face_refs.iter().filter(|f| !selection.contains(f)) {
                for &id in built.picks.ids_for(f) {
                    scene.add_flag(id, state::SELECTED | state::BODY);
                }
            }
            // Its edges: the plain dark edge under the part's tint (the edge shader's BODY amber).
            for e in body.edge_refs.iter().filter(|e| !selection.contains(e)) {
                for &id in built.picks.ids_for(e) {
                    scene.add_flag(id, state::BODY);
                }
            }
        }
    }
    // Blamed inputs outside the selection (a failing chamfer's edge picked through its face).
    for r in errors.iter().filter(|r| !selection.contains(r)) {
        mark(r, state::ERROR, &mut scene);
    }
    // A decal on a selected face (or of a selected Decal feature) is tinted
    // (live: hovered it isn't).
    for (i, face, feature) in &built.decals {
        if (selection.contains(face) || selection.contains(&Reference::Feature(*feature)))
            && let Some(inst) = scene.instances.get_mut(*i)
        {
            inst.decal_selected = true;
        }
    }
    // What is selected isn't pre-highlighted again (live selection/05 =
    // 04, sketch/23 = 22, "plane and mate connector hover" (c); a part edge
    // too, behaviours "psui (2026-10-27, P1) EDGE-HIGHLIGHT-LOOK" (c)).
    // Nor a face or edge of a part selected whole outside a dialog (live hover-list-1122 p16, p19: no change).
    let in_selected_part = |h: &Reference| {
        !untinted_parts && selection.iter().any(|r| matches!(r, Reference::Body(b) if display.body(b).is_some_and(|b| b.face_refs.contains(h) || b.edge_refs.contains(h))))
    };
    for r in hovered_too.iter().filter(|r| !selection.contains(r)) {
        mark(r, state::HOVER, &mut scene);
    }
    if let Some(h) = hover.filter(|h| !selection.contains(h) && !in_selected_part(h)) {
        match h {
            // A hovered part (live "psui (2026-10-27, P2) PART-HOVER-RED look"): its outline in hover orange, no
            // tint, its own edges as at rest.
            // A hovered curve's row: its edges pre-highlighted, as the curve hovered in the graphics.
            Reference::Body(b) if display.body(b).is_some_and(|b| b.face_refs.is_empty()) => {
                for e in display.body(b).filter(|b| !b.hidden).map(|b| b.edge_refs.as_slice()).unwrap_or_default() {
                    mark(e, state::HOVER, &mut scene);
                }
            }
            Reference::Body(b) => {
                for f in display.body(b).filter(|b| !b.hidden).map(|b| b.face_refs.as_slice()).unwrap_or_default() {
                    for &id in built.picks.ids_for(f) {
                        scene.add_flag(id, state::HOVER | state::OUTLINE);
                        scene.hover_outline = true;
                    }
                }
            }
            h => mark(h, state::HOVER, &mut scene),
        }
        // A hovered closed edge (a circle's rim) drawn whole, its hidden back half too, tool open or not (live
        // mc-reach-1122 R5).
        if matches!(h, Reference::Edge(_)) {
            for b in display.bodies.iter().filter(|b| !b.hidden) {
                let Some(pl) = b.edge_refs.iter().position(|e| e == h).and_then(|k| b.mesh.edges.get(k)) else { continue };
                if pl.len() > 2 && pl.first() == pl.last() {
                    hidden_hover.push_polyline(pl, lin_to_u8(hov_color), 0, 5.0, 0);
                }
            }
        }
    }
    if !hidden_hover.segments.is_empty() {
        scene.instances.push(Instance::new(Drawable::Lines(up.upload_lines(&hidden_hover))).per_primitive_color().unpickable().hidden_only().ignore_clip().layer(HIGHLIGHT_LINES_LAYER));
    }
    let _t = noshape_render::perf::scope("s.wh_after_marks");
    // A face's boundary edges: a solid 2 device px line, not the band of an
    // edge highlighted itself (live EDGE-HIGHLIGHT-LOOK (d)).
    let mut tables: HashMap<usize, Arc<Vec<Vec<u32>>>> = HashMap::new();
    let mut boundary: Vec<(u32, u32)> = Vec::new();
    for (id, flag) in lit_faces {
        let Some((bi, fi, edge_base)) = built.picks.face_at(id) else { continue };
        let Some(b) = display.bodies.get(bi) else { continue };
        let table = tables.entry(bi).or_insert_with(|| face_edge_table(&b.mesh));
        match table.get(fi) {
            Some(edges) if !edges.is_empty() => boundary.extend(edges.iter().map(|e| (edge_base + e + 1, flag))),
            _ => silhouette.push(id),
        }
    }
    // An edge lit itself on a lit face's boundary (LINED): its band's core over the face's line, not the dark edge
    // (live ps-owner-matrix-1124: hovered on a selected face #FFC06A, selected on a hovered face #F8A820). A hovered
    // edge keeps its hover colour (SELECTED left off: LINED alone means over a selected face's line).
    for (id, flag) in boundary {
        let own = scene.states.get(id as usize).copied().unwrap_or(0);
        let lit = state::HOVER | state::SELECTED;
        let add = match (own & lit, flag & lit) {
            (0, _) if own & state::ERROR == 0 => flag | state::OUTLINE,
            (state::HOVER, state::SELECTED) => state::LINED,
            (state::SELECTED, f) if f != 0 => flag | state::LINED,
            _ => flag,
        };
        scene.add_flag(id, add);
    }
    for id in silhouette {
        scene.add_flag(id, state::OUTLINE);
    }
    // A part selected whole: a #FFC04C silhouette round it, 2 device px, drawn through the parts in front too, never
    // over its own image (live2 11-14 feel/hidden-part-selection.png, hl-pixels-1118): the renderer's band over the
    // mask of its image (state BAND, `Scene::body_outline`). Its edges stay plain dark under its tint.
    let whole = state::SELECTED | state::BODY;
    let part_faces: Vec<u32> = (1..scene.states.len() as u32).filter(|&id| scene.states[id as usize] & whole == whole && built.picks.get(id).is_some_and(|t| t.kind == PickKind::Face)).collect();
    for &id in &part_faces {
        scene.add_flag(id, state::OUTLINE | state::BAND);
    }
    scene.body_outline |= !part_faces.is_empty();
    // Selected faces drawn again at SELECTION_OVER_PLANES over the planes in
    // front of them (live selection/04: under one plane (229,170,56), two
    // (228,176,73); the plane alone over the face gives (224,174,73)). Only
    // the part meshes holding a selected face.
    let selected: Vec<u32> = (1..scene.states.len() as u32).filter(|&id| scene.states[id as usize] & state::SELECTED != 0 && built.picks.get(id).is_some_and(|t| t.kind == PickKind::Face)).collect();
    if !selected.is_empty() {
        let mut bodies: Vec<&Instance> = scene.instances[..built.static_instances]
            .iter()
            .filter(|i| matches!(i.drawable, Drawable::Mesh(_)) && i.pickable && !i.pick_only && !i.back_silhouette && !i.preview && !i.unlit && i.color[3] >= 0.999)
            .collect();
        bodies.sort_by_key(|i| i.pick_base);
        let mut again = Vec::new();
        for (k, b) in bodies.iter().enumerate() {
            let next = bodies.get(k + 1).map_or(u32::MAX, |n| n.pick_base);
            if selected.iter().any(|&s| s > b.pick_base && (s <= next || next == b.pick_base)) {
                let c = b.color;
                again.push((*b).clone().with_color([c[0], c[1], c[2], SELECTION_OVER_PLANES]).over_transparent().selected_only());
            }
        }
        scene.instances.extend(again);
    }
    // Fills never show through, but a selected face's boundary and a selected edge are drawn over everything: a hidden
    // selected face shows as its outline through the part (live sel-see-through-1122). The part edges drawn again where
    // hidden, only their selected lines (where seen, the band stays as drawn).
    // A failing feature's picked edge too, red (live errors-1123 fl-joint2: the joint edge red over Flange 1's wall).
    let lit_edge = |s: u32| s & (state::SELECTED | state::BODY) == state::SELECTED || s & state::ERROR != 0;
    let selected_edge = (1..scene.states.len() as u32).any(|id| lit_edge(scene.states[id as usize]) && built.picks.get(id).is_some_and(|t| t.kind == PickKind::Edge));
    if selected_edge {
        let edges: Vec<Instance> = scene.instances[..built.static_instances]
            .iter()
            .filter(|i| matches!(i.drawable, Drawable::Lines(_)) && i.pickable && !i.pick_only && built.picks.get(i.pick_base + 1).is_some_and(|t| t.kind == PickKind::Edge))
            .map(|i| i.clone().unpickable().selected_only().hidden_only())
            .collect();
        scene.instances.extend(edges);
    }
    if !overlay_pts.points.is_empty() {
        // After the sketches' lit points (a hovered sketch vertex's disc over its own).
        scene.instances.push(Instance::new(Drawable::Points(up.upload_points(&overlay_pts))).per_primitive_color().unpickable().ignore_clip().over_lines().layer(20));
    }
    for (m, c, picked, tint, through) in overlay_regions {
        let inst = Instance::new(Drawable::Mesh(up.upload_mesh(&m))).with_color(c).unpickable().ignore_clip().layer(HIGHLIGHT_FILL_LAYER);
        // A selected plane's fill hides nothing from the pick: the plane under it lights and is clicked off again (live2
        // hm1219-pointpick-model s408-s411).
        let inst = if through { inst.pick_through() } else { inst };
        // A picked region tints the preview built on it from above (live
        // part-studio/230): flat, after the see-through meshes.
        let inst = if tint && !crate::view_look::solid_marks() { inst.region_tint() } else { inst };
        scene.instances.push(if picked { inst.unlit().over_transparent() } else { inst });
    }
    scene.instances.extend(lit_names.into_iter().map(|name| name.layer(HIGHLIGHT_FILL_LAYER + 1)));
    if !overlay_lines.segments.is_empty() {
        scene.instances.push(Instance::new(Drawable::Lines(up.upload_lines(&overlay_lines))).per_primitive_color().unpickable().ignore_clip().layer(HIGHLIGHT_LINES_LAYER));
    }
    scene.instances.extend(extra);
    scene
}

/// A failed feature's error geometry while its dialog is open. `ghost`: geometry not in the result (live "lp wall
/// over" 2256–2262: a Feature pattern's instances): faces translucent dark red (flat, as live's top and front faces
/// read alike), edges red 3–4 px. Otherwise a part of the result (live feedback-gaps 5: a failed Shell's part): its
/// own shading under the error red at 25 % (solved from two faces), edges red 5 px. Faces depth-tested (the parts
/// inside the block don't show), edges drawn through everything.
pub fn error_geometry(mesh: &noshape_model::display::MeshBuffers, ghost: bool, up: &Uploader) -> Vec<Instance> {
    let mut out = Vec::new();
    if !mesh.indices.is_empty() {
        // 1 µm off the face, like sketch regions: a ghost face lying on a
        // part face shows over it.
        let positions = mesh.positions.iter().zip(&mesh.normals).map(|(p, n)| std::array::from_fn(|i| p[i] + n[i] * 1e-6)).collect();
        let m = MeshData { positions, normals: mesh.normals.clone(), pick_ids: vec![0; mesh.positions.len()], indices: mesh.indices.clone() };
        let fill = theme::linear(if ghost { theme::view().error.ghost } else { theme::view().error.part });
        out.push(Instance::new(Drawable::Mesh(up.upload_mesh(&m))).with_color(fill).unlit().unpickable().ignore_clip().layer(8));
    }
    let color = lin_to_u8(theme::linear(theme::view().error.line));
    let mut lines = LineData::default();
    for pl in &mesh.edges {
        for w in pl.windows(2) {
            lines.segments.push(LineSegment { a: w[0], b: w[1], color, pick_id: 0, width: if ghost { 3.5 } else { 5.0 }, style: LineSegment::ON_TOP, dash_from: 0.0 });
        }
    }
    if !lines.segments.is_empty() {
        out.push(Instance::new(Drawable::Lines(up.upload_lines(&lines))).per_primitive_color().unpickable().ignore_clip().layer(12));
    }
    out
}

/// A feature's debug geometry while its dialog is open: Helix's profiles
/// (magenta) and FeatureScript `debug()` entities in their colours (live "fs
/// (10-25 c)": faces lit at half opacity, edges 2 px and points 6 px drawn
/// through the model).
pub fn debug_geometry(debug: &noshape_model::display::DebugGeometry, up: &Uploader) -> Vec<Instance> {
    use noshape_model::display::ColoredDebug;
    let mut out = Vec::new();
    let color = lin_to_u8(theme::linear(theme::view().debug.line));
    let mut lines = LineData::default();
    for pl in &debug.lines {
        lines.push_polyline(pl, color, 0, 2.5, LineSegment::ON_TOP);
    }
    let mut points = Vec::new();
    let mut solid_lines = LineData::default();
    for item in &debug.colored {
        match item {
            ColoredDebug::Faces(mesh, [r, g, b]) => {
                // Through the model, as live (a debugged face behind the part shows).
                let m = MeshData { positions: mesh.positions.clone(), normals: mesh.normals.clone(), pick_ids: vec![0; mesh.positions.len()], indices: mesh.indices.clone() };
                let mut fill = noshape_render::srgb(*r, *g, *b);
                fill[3] = 0.5;
                out.push(Instance::new(Drawable::Mesh(up.upload_mesh(&m))).with_color(fill).on_top().unpickable().ignore_clip().layer(8));
            }
            ColoredDebug::Solid(mesh, [r, g, b]) => {
                let m = MeshData { positions: mesh.positions.clone(), normals: mesh.normals.clone(), pick_ids: vec![0; mesh.positions.len()], indices: mesh.indices.clone() };
                out.push(Instance::new(Drawable::Mesh(up.upload_mesh(&m))).with_color(noshape_render::srgb(*r, *g, *b)).unpickable().ignore_clip().layer(8));
                for pl in &mesh.edges {
                    solid_lines.push_polyline(pl, [*r, *g, *b, 255], 0, 2.0, 0);
                }
            }
            ColoredDebug::Line(pl, [r, g, b]) => lines.push_polyline(pl, [*r, *g, *b, 255], 0, 2.0, LineSegment::ON_TOP),
            ColoredDebug::Point(p, [r, g, b]) => points.push(PointSprite { position: *p, color: [*r, *g, *b, 255], pick_id: 0, size: 6.0, style: LineSegment::ON_TOP, _pad: 0 }),
        }
    }
    if !points.is_empty() {
        out.push(Instance::new(Drawable::Points(up.upload_points(&PointData { points }))).per_primitive_color().unpickable().ignore_clip().layer(20));
    }
    if !lines.segments.is_empty() {
        out.push(Instance::new(Drawable::Lines(up.upload_lines(&lines))).per_primitive_color().unpickable().ignore_clip().layer(12));
    }
    if !solid_lines.segments.is_empty() {
        out.push(Instance::new(Drawable::Lines(up.upload_lines(&solid_lines))).per_primitive_color().unpickable().ignore_clip().layer(12));
    }
    if !debug.points.is_empty() {
        let c = lin_to_u8(theme::linear(theme::view().debug.point));
        let pts = PointData { points: debug.points.iter().map(|p| PointSprite { position: *p, color: c, pick_id: 0, size: 7.0, style: LineSegment::ON_TOP, _pad: 0 }).collect() };
        out.push(Instance::new(Drawable::Points(up.upload_points(&pts))).per_primitive_color().unpickable().ignore_clip().layer(20));
    }
    out
}

/// A sketch region whose chip is hovered in a dialog (live CHIP-HOVER: the
/// entity in the query-hover yellow-green): the region filled flat in that
/// colour over everything see-through, like a picked region's fill.
pub fn query_region(display: &StudioDisplay, r: &Reference, up: &Uploader) -> Option<Instance> {
    let Reference::SketchRegion { sketch, key } = r else { return None };
    let sk = display.sketches.iter().find(|s| s.feature == *sketch)?;
    let reg = sk.regions.iter().find(|g| &g.key == key)?;
    let n: [f32; 3] = sk.frame.normal.as_vec3().into();
    let k = theme::linear(theme::view().highlight.chip_fill);
    let m = MeshData { positions: reg.positions.clone(), normals: vec![n; reg.positions.len()], pick_ids: vec![0; reg.positions.len()], indices: reg.indices.clone() };
    Some(Instance::new(Drawable::Mesh(up.upload_mesh(&m))).with_color([k[0], k[1], k[2], 0.7]).unpickable().ignore_clip().layer(8).unlit().over_transparent())
}

/// A hovered or selected vertex (live hover-matrix-1121, vertex-hovered / -selected), in the Part Studio and the
/// assembly alike: an 11 px disc of the colour, see-through (the edges meeting there show through it) inside an opaque
/// rim.
pub fn vertex_disc(position: [f32; 3], rgb: [u8; 4]) -> [PointSprite; 2] {
    let core = if crate::view_look::solid_marks() { 255 } else { 184 };
    [(core, 0), (190, PointSprite::RING)].map(|(alpha, style)| PointSprite { position, color: [rgb[0], rgb[1], rgb[2], alpha], pick_id: 0, size: 11.0, style: LineSegment::ON_TOP | style, _pad: 0 })
}

/// Create selection's result faces (live part-studio/387): see-through
/// yellow-green over the part, which leaves them out (`state::HIDDEN`), so
/// what lies behind them shows (a hole's walls). Not pickable (the hidden
/// faces' pick ids would hide it too): a click there reaches what is behind.
pub fn query_faces(display: &StudioDisplay, faces: &[Reference], up: &Uploader) -> Option<Instance> {
    let m = faces_mesh(display, |r| faces.contains(r))?;
    let k = theme::linear(theme::view().highlight.chip_fill);
    Some(Instance::new(Drawable::Mesh(up.upload_mesh(&m))).with_color([k[0], k[1], k[2], QUERY_FACE_ALPHA]).unpickable())
}

/// Versions and history › Compare with a feature's row selected (live wf23-18 step 25): the faces that feature made on
/// one side, see-through in the selection orange over everything, and its edges orange. Drawn for both sides, the
/// geometry the two share reads stronger than one side's own.
pub fn compare_feature(display: &StudioDisplay, feature: FeatureId, up: &Uploader) -> Vec<Instance> {
    let (faces, lines) = compare_feature_geometry(display, feature);
    let mut out = Vec::new();
    if let Some(m) = faces {
        let k = theme::linear(theme::view().highlight.selected_fill);
        out.push(Instance::new(Drawable::Mesh(up.upload_mesh(&m))).with_color([k[0], k[1], k[2], COMPARE_FEATURE_ALPHA]).unpickable().front_only().on_top());
    }
    if !lines.segments.is_empty() {
        out.push(Instance::new(Drawable::Lines(up.upload_lines(&lines))).per_primitive_color().unpickable().layer(12));
    }
    out
}

/// [`compare_feature`]'s faces (one mesh) and orange edges, before the GPU.
pub fn compare_feature_geometry(display: &StudioDisplay, feature: FeatureId) -> (Option<MeshData>, LineData) {
    let mine = |r: &Reference| r.depends_on() == Some(feature);
    let color = lin_to_u8(theme::linear(theme::view().highlight.selected));
    let mut lines = LineData::default();
    for b in display.bodies.iter().filter(|b| !b.hidden && b.face_refs.iter().any(mine)) {
        // The edges bounding the feature's faces (an edge's own name doesn't say which feature made it).
        let table = face_edge_table(&b.mesh);
        let edges: std::collections::BTreeSet<u32> = b.face_refs.iter().enumerate().filter(|(_, r)| mine(r)).filter_map(|(fi, _)| table.get(fi)).flatten().copied().collect();
        for pl in edges.into_iter().filter_map(|e| b.mesh.edges.get(e as usize)) {
            lines.push_polyline(pl, color, 0, 1.5, 0);
        }
    }
    (faces_mesh(display, mine), lines)
}

/// How opaque one side's faces of a feature selected in Compare are.
pub const COMPARE_FEATURE_ALPHA: f32 = 0.45;

/// The shown faces passing `keep`, as one mesh (None: none).
fn faces_mesh(display: &StudioDisplay, keep: impl Fn(&Reference) -> bool) -> Option<MeshData> {
    let mut m = MeshData { positions: Vec::new(), normals: Vec::new(), pick_ids: Vec::new(), indices: Vec::new() };
    for b in display.bodies.iter().filter(|b| !b.hidden) {
        for (fi, r) in b.face_refs.iter().enumerate() {
            if !keep(r) {
                continue;
            }
            let Some(&(first, count)) = b.mesh.face_ranges.get(fi) else { continue };
            for &ix in b.mesh.indices.get(first as usize..(first + count) as usize).unwrap_or(&[]) {
                let i = ix as usize;
                let (Some(p), Some(n)) = (b.mesh.positions.get(i), b.mesh.normals.get(i)) else { continue };
                m.indices.push(m.positions.len() as u32);
                m.positions.push(*p);
                m.normals.push(*n);
                m.pick_ids.push(0);
            }
        }
    }
    (!m.indices.is_empty()).then_some(m)
}

/// How opaque Create selection's see-through result faces are.
pub const QUERY_FACE_ALPHA: f32 = 0.5;

/// The boundary edges of `faces` where other geometry hides them, dashed in
/// the selection color (live "lp wall over" 2258: the seed of a failed
/// Feature pattern behind the block).
pub fn hidden_edges_dashed(display: &StudioDisplay, faces: &[Reference], up: &Uploader) -> Option<Instance> {
    let edges: std::collections::HashSet<Reference> = faces_edges(display, faces).into_iter().flatten().flatten().collect();
    let color = lin_to_u8(theme::linear(theme::view().highlight.selected));
    let mut lines = LineData::default();
    for b in display.bodies.iter().filter(|b| !b.hidden) {
        for (pl, r) in b.mesh.edges.iter().zip(&b.edge_refs) {
            if edges.contains(r) {
                lines.push_polyline(pl, color, 0, 1.5, LineSegment::DASHED);
            }
        }
    }
    (!lines.segments.is_empty()).then(|| Instance::new(Drawable::Lines(up.upload_lines(&lines))).per_primitive_color().unpickable().ignore_clip().hidden_only().layer(12))
}

/// The silhouette of `faces` in the hover orange: their edges
/// where one neighbouring face turns toward the viewer and the other away,
/// and their curved faces' own silhouettes (live selection/10: a feature
/// hovered in the list outlines its part with ~2 px of #ffc685 on the
/// outline itself; the inner edges stay black). A face boundary used by one
/// face only (a sheet's) always shows, as does one against a face not in
/// `faces` (live hm1227-rowmenu-one: a Fillet's row outlines its whole face).
pub fn hover_silhouette(display: &StudioDisplay, faces: &[Reference], up: &Uploader) -> Option<Instance> {
    silhouette_segments(display, faces, 2.6, true).map(|d| silhouette_instance(&d, theme::view().highlight.hover.hex(), up))
}

/// [`hover_silhouette`] in the selection's orange.
pub fn selected_silhouette(display: &StudioDisplay, faces: &[Reference], up: &Uploader) -> Option<Instance> {
    silhouette_segments(display, faces, 2.6, true).map(|d| silhouette_instance(&d, theme::view().highlight.selected.hex(), up))
}

/// The silhouette of `faces` (see [`hover_silhouette`]) in `color`, `width` px.
pub fn silhouette(display: &StudioDisplay, faces: &[Reference], color: u32, width: f32, up: &Uploader) -> Option<Instance> {
    silhouette_data(display, faces, width).map(|d| silhouette_instance(&d, color, up))
}

/// [`silhouette`]'s segments, without the GPU (a background task's part: 20-28 ms for a whole part of c2-bottle-split).
pub fn silhouette_data(display: &StudioDisplay, faces: &[Reference], width: f32) -> Option<SilhouetteData> {
    silhouette_segments(display, faces, width, false)
}

/// `bounded`: the edges between `faces` and the body's other faces always show.
fn silhouette_segments(display: &StudioDisplay, faces: &[Reference], width: f32, bounded: bool) -> Option<SilhouetteData> {
    let want: std::collections::HashSet<&Reference> = faces.iter().collect();
    let q = |p: &[f32; 3]| [(p[0] * 1e6).round() as i64, (p[1] * 1e6).round() as i64, (p[2] * 1e6).round() as i64];
    let mut out = SilhouetteData::default();
    for b in display.bodies.iter().filter(|b| !b.hidden) {
        let m = &b.mesh;
        let lit: Vec<bool> = (0..m.face_ranges.len()).map(|fi| b.face_refs.get(fi).is_some_and(|r| want.contains(r))).collect();
        if !lit.contains(&true) {
            continue;
        }
        out.segments.extend(silhouette_edges(m).segments.into_iter().filter(|s| lit.get(s.pick_id as usize - 1) == Some(&true)).map(|s| SilhouetteSegment { pick_id: 0, width, ..s }));
        // Each face's boundary sides (used once within the face, by
        // position: a periodic face's seam is used twice) with the facet
        // normal, then paired across faces.
        let mut sides: HashMap<EdgeKey, Vec<BoundarySide>> = HashMap::new();
        for (fi, &(start, count)) in m.face_ranges.iter().enumerate() {
            let mut own: HashMap<EdgeKey, (u32, glam::Vec3, [f32; 3], [f32; 3])> = HashMap::new();
            for t in m.indices[start as usize..(start + count) as usize].as_chunks::<3>().0 {
                let Some(p) = t.iter().map(|&i| m.positions.get(i as usize).copied()).collect::<Option<Vec<[f32; 3]>>>() else { continue };
                let v = |i: usize| glam::Vec3::from_array(p[i]);
                let n = (v(1) - v(0)).cross(v(2) - v(0)).normalize_or_zero();
                if n == glam::Vec3::ZERO {
                    continue;
                }
                for (i, j) in [(0, 1), (1, 2), (2, 0)] {
                    let (qa, qb) = (q(&p[i]), q(&p[j]));
                    let key = if qa <= qb { (qa, qb) } else { (qb, qa) };
                    own.entry(key).or_insert((0, n, p[i], p[j])).0 += 1;
                }
            }
            for (key, (uses, n, a, b)) in own {
                if uses == 1 {
                    sides.entry(key).or_default().push((fi, n, a, b));
                }
            }
        }
        for users in sides.values() {
            let Some(&(fi, n1, a, b)) = users.iter().find(|u| lit[u.0]) else { continue };
            let n2 = users.iter().find(|u| u.0 != fi && (lit[u.0] || !bounded)).map_or(-n1, |u| u.1);
            out.segments.push(SilhouetteSegment { a, b, n1: n1.into(), n2: n2.into(), pick_id: 0, width });
        }
    }
    (!out.segments.is_empty()).then_some(out)
}

/// [`silhouette_data`] uploaded, in `color`.
pub fn silhouette_instance(data: &SilhouetteData, color: u32, up: &Uploader) -> Instance {
    let k = theme::lin(color);
    Instance::new(Drawable::Lines(up.upload_silhouettes(data))).with_color([k[0], k[1], k[2], 1.0]).unpickable().layer(12)
}

/// A mate connector's state for its glyph.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectorLook {
    Rest,
    Hovered,
    Selected,
    /// The connector its open dialog placed: paler (live mc-infer-1122: #d2e3ed over the face).
    Placed,
}

/// Mate connector glyphs, built for each frame's camera (constant screen
/// size, live behaviours "icons2 (10-26) plane and mate connector hover"):
/// a ring between 12.5 and 18 px in the connector's XY plane and the wedge
/// between +X and +Y filled (white at rest, MATE_CONNECTOR_PRE_SELECTED /
/// SELECTED amber hovered / selected), outlined in a soft navy
/// `MATE_CONNECTOR_STROKE`, a blue Z axis up from the centre and short
/// red X / green Y ticks outside the ring.
pub struct ConnectorGlyphs {
    items: Vec<(DVec3, DVec3, DVec3, DVec3, ConnectorLook)>,
    /// Each glyph's pick id (none: unpickable): the whole disc takes the pointer, in its plane (an assembly's
    /// connectors: live 3d.json, a reach of 23 px across and 14 up and down at a tilt).
    picks: Vec<u32>,
    /// Every part's opacity: a mate dialog's first pick 0.2 (live2 recheck-1119 asm2: its blue axis (183,146,71) over
    /// the picked face's (229,183,37), full-strength (0,0,208)).
    opacity: f32,
}

impl ConnectorGlyphs {
    /// Glyphs at frames `(origin, x, z)`, each with its look and pick id.
    pub fn picked(items: impl IntoIterator<Item = (DVec3, DVec3, DVec3, ConnectorLook, u32)>) -> Arc<Self> {
        Self::faded(items, 1.0)
    }

    /// [`Self::picked`] at `opacity` (disc, rim and axes alike).
    pub fn faded(items: impl IntoIterator<Item = (DVec3, DVec3, DVec3, ConnectorLook, u32)>, opacity: f32) -> Arc<Self> {
        let (items, picks) = items.into_iter().map(|(o, x, z, look, pick)| ((o, x, z.cross(x), z, look), pick)).unzip();
        Arc::new(Self { items, picks, opacity })
    }
}

// Onshape's MATE_CONNECTOR_DIAMETER_PX 36 and RING_WIDTH_PX 4 (behaviours "psui (2026-10-27, P2) interaction 3.4").
const MC_R_IN_PX: f64 = 14.0;
const MC_R_OUT_PX: f64 = 18.0;
/// The blue z-axis from the centre (live b3/ps-mc-* and b4: its top 20 px above the centre in the iso view, 4 px above
/// ours at 18; the zoom limits' +23 px).
const MC_Z_AXIS_PX: f64 = 23.0;
/// Live hover-matrix-1121 b3/ps-mc-*: 41 navy rim px (ours 77 at 1.3 px), two soft 1 px lines.
const MC_RIM_PX: f32 = 1.0;
/// Fill (sRGB) and opacity, each over what is behind the disc (live over a face (142,187,214): rest (232,241,247),
/// hover (187,190,134), selected (220,204,90)): MATE_CONNECTOR_COLOR rgba(255,255,255,0.8), PRE_SELECTED
/// rgba(255,194,14,0.4) and SELECTED rgba(255,194,14,0.5) instead of the white.
const MC_FILL_REST: ([u8; 3], f32) = ([255, 255, 255], 0.8);
const MC_FILL_HOVER: ([u8; 3], f32) = ([255, 194, 14], 0.4);
const MC_FILL_SELECTED: ([u8; 3], f32) = ([255, 194, 14], 0.5);
/// Live mc-infer-1122 picked-ps: (210,227,237) over that face, white at 0.55.
const MC_FILL_PLACED: ([u8; 3], f32) = ([255, 255, 255], 0.55);
/// The rim, the same in every state: live's darkest rim pixels (hover-matrix b3/ps-mc-*: #1d3e52..#26465b at rest, hovered
/// and selected; its MATE_CONNECTOR_STROKE #002847 drawn soft).
const MC_RIM: [u8; 4] = [29, 62, 82, 255];

impl noshape_render::camera_geometry::CameraGeometry for ConnectorGlyphs {
    fn key(&self) -> Option<u64> {
        Some(noshape_render::camera_geometry::key_of("ConnectorGlyphs", &(&self.items, &self.picks)))
    }

    /// Live 1701: a glyph is in the scene bounds the zoom limits use: the
    /// disc ±18 px, the triad's arms out to +33 px in x / y and +23 px in z,
    /// at the pixel size at its origin.
    fn zoom_points(&self, view: &noshape_render::camera_geometry::View) -> Vec<DVec3> {
        let mut out = Vec::new();
        for &(o, x, y, z, _) in &self.items {
            let Some(px) = view.world_per_px(o) else { continue };
            out.extend([o - x * (MC_R_OUT_PX * px), o - y * (MC_R_OUT_PX * px), o + x * (33.0 * px), o + y * (33.0 * px), o + z * (MC_Z_AXIS_PX * px)]);
        }
        out
    }

    fn build(&self, view: &noshape_render::camera_geometry::View, up: &Uploader) -> Vec<Instance> {
        let mut out = Vec::new();
        let f = |p: DVec3| -> [f32; 3] { p.as_vec3().into() };
        for (i, &(o, x, y, z, look)) in self.items.iter().enumerate() {
            let Some(px) = view.world_per_px(o) else { continue };
            let (ri, ro) = (MC_R_IN_PX * px, MC_R_OUT_PX * px);
            let at = |r: f64, a: f64| o + x * (r * a.cos()) + y * (r * a.sin());
            let n = 64usize;
            let ang = |k: usize| k as f64 / n as f64 * std::f64::consts::TAU;
            // Fill: the ring, plus the wedge from +X to +Y (0..90°).
            let mut m = MeshData { positions: Vec::new(), normals: Vec::new(), pick_ids: Vec::new(), indices: Vec::new() };
            let quad = |a: DVec3, b: DVec3, c: DVec3, d: DVec3, m: &mut MeshData| {
                let base = m.positions.len() as u32;
                m.positions.extend([f(a), f(b), f(c), f(d)]);
                m.indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
            };
            for k in 0..n {
                let (a0, a1) = (ang(k), ang(k + 1));
                quad(at(ri, a0), at(ro, a0), at(ro, a1), at(ri, a1), &mut m);
                if a1 <= std::f64::consts::FRAC_PI_2 + 1e-9 {
                    quad(o, at(ri, a0), at(ri, a1), o, &mut m);
                }
            }
            let nrm: [f32; 3] = z.as_vec3().into();
            m.normals = vec![nrm; m.positions.len()];
            m.pick_ids = vec![0; m.positions.len()];
            let (rgb, alpha) = match look {
                ConnectorLook::Rest => MC_FILL_REST,
                ConnectorLook::Hovered => MC_FILL_HOVER,
                ConnectorLook::Selected => MC_FILL_SELECTED,
                ConnectorLook::Placed => MC_FILL_PLACED,
            };
            let lit = &theme::view().highlight;
            let c = match look {
                ConnectorLook::Hovered if crate::view_look::new_look() => theme::linear(lit.hover_fill),
                ConnectorLook::Selected if crate::view_look::new_look() => theme::linear(lit.selected_fill),
                _ if crate::view_look::new_look() => theme::linear(theme::view().mate.paper),
                _ => theme::lin(u32::from(rgb[0]) << 16 | u32::from(rgb[1]) << 8 | u32::from(rgb[2])),
            };
            out.push(Instance::new(Drawable::Mesh(up.upload_mesh(&m))).with_color([c[0], c[1], c[2], alpha * self.opacity]).unlit().unpickable().pick_through().ignore_clip().on_top().layer(30));
            if let Some(&pick) = self.picks.get(i).filter(|p| **p != 0) {
                out.push(Instance::new(Drawable::Mesh(up.upload_mesh(&pick_disc(o, x, y, z, ro, pick)))).pick_only().ignore_clip().on_top().layer(30));
            }
            // Outline: outer circle, the inner circle outside the wedge, the
            // wedge's two sides up to the inner circle (through the ring they drew a navy square at its front; live
            // hover-matrix-recheck-1123 cells 5, 9: the front rows dark / lit / dark).
            let fade = |[r, g, b, a]: [u8; 4]| [r, g, b, (f32::from(a) * self.opacity).round() as u8];
            let rim = fade(if crate::view_look::new_look() { theme::view().edge.shaded.rgb8() } else { MC_RIM });
            let mut l = LineData::default();
            let outer: Vec<[f32; 3]> = (0..=n).map(|k| f(at(ro, ang(k)))).collect();
            let inner: Vec<[f32; 3]> = (n / 4..=n).map(|k| f(at(ri, ang(k)))).collect();
            l.push_polyline(&outer, rim, 0, MC_RIM_PX, LineSegment::ON_TOP);
            l.push_polyline(&inner, rim, 0, MC_RIM_PX, LineSegment::ON_TOP);
            l.push_polyline(&[f(o), f(at(ri, 0.0))], rim, 0, MC_RIM_PX, LineSegment::ON_TOP);
            l.push_polyline(&[f(o), f(at(ri, std::f64::consts::FRAC_PI_2))], rim, 0, MC_RIM_PX, LineSegment::ON_TOP);
            out.push(Instance::new(Drawable::Lines(up.upload_lines(&l))).per_primitive_color().unpickable().ignore_clip().layer(31));
            // Axes: Z up from the centre, X / Y ticks outside the ring; over a lit owner vertex's disc, which covers the
            // rim's centre (live b3/ps-mc-hover: the blue axis whole down to the centre).
            let axis = |c: noshape_theme::Color| fade(c.rgb8());
            let mut a = LineData::default();
            a.push_polyline(&[f(o), f(o + z * (MC_Z_AXIS_PX * px))], axis(theme::view().axis.z), 0, 3.0, LineSegment::ON_TOP);
            a.push_polyline(&[f(o + x * (19.5 * px)), f(o + x * (29.0 * px))], axis(theme::view().axis.x), 0, 2.5, LineSegment::ON_TOP);
            a.push_polyline(&[f(o + y * (19.5 * px)), f(o + y * (29.0 * px))], axis(theme::view().axis.y), 0, 2.5, LineSegment::ON_TOP);
            out.push(Instance::new(Drawable::Lines(up.upload_lines(&a))).per_primitive_color().unpickable().ignore_clip().over_lines().layer(31));
        }
        out
    }
}

/// A glyph's pick area: the whole disc of radius `r` in its XY plane, every vertex with `pick`.
fn pick_disc(o: DVec3, x: DVec3, y: DVec3, z: DVec3, r: f64, pick: u32) -> MeshData {
    let n = 48u32;
    let f = |p: DVec3| -> [f32; 3] { p.as_vec3().into() };
    let mut d = MeshData { positions: vec![f(o)], normals: Vec::new(), pick_ids: Vec::new(), indices: Vec::new() };
    for k in 0..n {
        let a = f64::from(k) / f64::from(n) * std::f64::consts::TAU;
        d.positions.push(f(o + x * (r * a.cos()) + y * (r * a.sin())));
        d.indices.extend([0, k + 1, (k + 1) % n + 1]);
    }
    d.normals = vec![z.as_vec3().into(); d.positions.len()];
    d.pick_ids = vec![pick; d.positions.len()];
    d
}

/// The curves' ends (a lone line's, a rectangle's corners; not a closed curve's seam).
#[derive(Default)]
struct CurveEnds(std::collections::HashSet<[i64; 3]>);

impl CurveEnds {
    fn key(q: &[f32; 3]) -> [i64; 3] {
        q.map(|c| (f64::from(c) * 1e7).round() as i64)
    }

    fn of(curves: &[noshape_model::display::SketchCurveDisplay]) -> Self {
        let mut ends = std::collections::HashSet::new();
        for c in curves.iter().filter(|c| !c.handle) {
            let (Some(first), Some(last)) = (c.points.first(), c.points.last()) else { continue };
            if Self::key(first) == Self::key(last) {
                continue;
            }
            ends.insert(Self::key(first));
            ends.insert(Self::key(last));
        }
        CurveEnds(ends)
    }

    fn contains(&self, q: &[f32; 3]) -> bool {
        self.0.contains(&Self::key(q))
    }
}

/// A sketch curve's line style. A shown sketch's curves win the tie with the part edges they lie on (live2 11-17
/// sel-feel 3: the double-clicked face's sketch drawn blue along the part's base edges).
fn sketch_curve_style(c: &noshape_model::display::SketchCurveDisplay, editing: bool) -> u32 {
    let lifted = if editing { 0 } else { LineSegment::LIFTED };
    let used = if c.external && editing { LineSegment::USED } else { 0 };
    // A text's thin strokes light as they are, no band (live batch 12 sketch-hover-text-states: #fcc484 / #fca808).
    let core = if noshape_sketch::text::glyph_text_id(noshape_sketch::EntityId(c.entity)).is_some() { 0 } else { LineSegment::CORE };
    core | lifted | used | if c.handle { LineSegment::ON_TOP } else if c.construction { LineSegment::CONSTRUCTION } else { 0 }
}

/// The mate connectors' glyphs: `lit` gives each one's look, `pick` its pick id (0: none); the whole disc takes the
/// pointer, as in an assembly (live hover-pick-1120: 22 px across, 13–14 up and down in the iso view).
pub fn connector_glyphs(display: &StudioDisplay, lit: impl Fn(&Reference) -> ConnectorLook, pick: impl Fn(&Reference) -> u32) -> Option<Arc<ConnectorGlyphs>> {
    let (items, picks): (Vec<_>, Vec<_>) = display.connectors.iter().map(|c| ((c.origin, c.x, c.z.cross(c.x), c.z, lit(&c.reference)), pick(&c.reference))).unzip();
    (!items.is_empty()).then(|| Arc::new(ConnectorGlyphs { items, picks, opacity: 1.0 }))
}

/// Mate connector inference while hovering (live behaviours 1327, 33725, psui/hole-mc-1851/4): the hovered
/// entity's inference points as small white dots, and the one nearest the pointer as a hovered connector glyph.
/// Shared by the Part Studio (Mate connector, in-feature connectors) and the assembly (mates, snap mode).
pub struct InferenceMarks {
    marks: Vec<InferenceMark>,
    /// The mark of the point lying with the chosen one: over its glyph's disc, under the glyph's lines (live
    /// mc-infer-1122 ps-ctop).
    doubled: Option<InferenceMark>,
    glyph: ConnectorGlyphs,
}

/// One inference point: its origin, X and Z (the plane its mark lies in) and its mark's shape.
#[derive(Clone, Copy, Debug)]
pub struct InferenceMark {
    pub origin: DVec3,
    pub x: DVec3,
    pub z: DVec3,
    pub shape: MarkShape,
    /// Another point lies there (a round cap's centroid and its rim's centre): its mark shows under the chosen one's
    /// glyph (live mc-infer-1122 ps-ctop; none on a block's face or on the rim alone).
    pub doubled: bool,
}

/// Live (psui/hole-mc-1851/4, asm/mc-infer-1122 ps-frontc): a corner's mark is a ~12 px disc, an edge midpoint's a
/// ~8.8 px square (fitted to ps-fc's and ps-frontc's pixels), the other points' (a cap's centre) a ~12 px disc with a grey inner ring at half its radius (asm-cylL10
/// 13 x 7 px on the cap, qa FEEL-MC-MARKER-LOOK-ASM), all lying in the point's plane (ellipses and rhombi at an angle),
/// white with a thin grey rim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkShape {
    Corner,
    Midpoint,
    Point,
}

impl InferenceMark {
    /// The mark of the inference point `of` at `origin` in the plane of `x` and `z`.
    pub fn new(origin: DVec3, x: DVec3, z: DVec3, of: &Reference) -> Self {
        use noshape_model::reference::Inference;
        let shape = match of {
            Reference::Implicit { inference: Inference::Vertex | Inference::VertexEnd, .. } => MarkShape::Corner,
            Reference::Implicit { inference: Inference::Midpoint, on } if matches!(**on, Reference::Edge(_)) => MarkShape::Midpoint,
            _ => MarkShape::Point,
        };
        Self { origin, x, z, shape, doubled: false }
    }

    pub fn doubled(self, doubled: bool) -> Self {
        Self { doubled, ..self }
    }
}

impl From<(DVec3, DVec3, DVec3)> for InferenceMark {
    fn from((origin, x, z): (DVec3, DVec3, DVec3)) -> Self {
        Self { origin, x, z, shape: MarkShape::Point, doubled: false }
    }
}

const MARK_CORNER_PX: f64 = 6.0;
const MARK_POINT_PX: f64 = 6.0;
const MARK_MIDPOINT_PX: f64 = 4.4;

impl InferenceMarks {
    /// Whether a mark sits at `p` (its white disc covers the Origin glyph there, live mc-infer-1122 r6 ps-frontc).
    pub fn marks_at(&self, p: DVec3) -> bool {
        self.marks.iter().any(|m| m.origin.distance(p) <= 1e-9)
    }

    /// `points`: each point's mark (an `(origin, x, z)` a plain point's); `chosen` the one under the pointer.
    pub fn new<P: Into<InferenceMark>>(points: impl IntoIterator<Item = P>, chosen: Option<usize>) -> Arc<Self> {
        let mut marks = Vec::new();
        let mut items = Vec::new();
        let mut doubled = None;
        for (i, m) in points.into_iter().map(Into::into).enumerate() {
            if Some(i) == chosen {
                items.push((m.origin, m.x, m.z.cross(m.x), m.z, ConnectorLook::Hovered));
                doubled = m.doubled.then_some(m);
            } else {
                marks.push(m);
            }
        }
        Arc::new(Self { marks, doubled, glyph: ConnectorGlyphs { items, picks: Vec::new(), opacity: 1.0 } })
    }
}

impl noshape_render::camera_geometry::CameraGeometry for InferenceMarks {
    fn key(&self) -> Option<u64> {
        Some(noshape_render::camera_geometry::key_of("InferenceMarks", &(&self.marks, &self.doubled, &self.glyph.items, &self.glyph.picks)))
    }

    /// In a feature preview's top layer (compare::POST), with the lit edges drawn again over the preview: the glyph's
    /// Z axis along a hovered edge stays solid over the edge's band (live mc-infer-1122 ps-emid, qa
    /// FEEL-MC-PS-EDGE-TRIAD-HIDDEN).
    fn build(&self, view: &noshape_render::camera_geometry::View, up: &Uploader) -> Vec<Instance> {
        self.instances(view, up).into_iter().map(|i| i.compare_layer(noshape_render::scene::compare::POST)).collect()
    }
}

impl InferenceMarks {
    fn instances(&self, view: &noshape_render::camera_geometry::View, up: &Uploader) -> Vec<Instance> {
        let mut out = noshape_render::camera_geometry::CameraGeometry::build(&self.glyph, view, up);
        out.extend(Self::discs(&self.marks, 22, view, up));
        out.extend(Self::discs(self.doubled.as_slice(), 30, view, up));
        out
    }

    /// The marks' white discs and grey rims.
    fn discs(marks: &[InferenceMark], layer: i32, view: &noshape_render::camera_geometry::View, up: &Uploader) -> Vec<Instance> {
        let mut out = Vec::new();
        if marks.is_empty() {
            return out;
        }
        const N: usize = 24;
        let grey = crate::view_look::mark([0x9f, 0x9f, 0x9f, 255], theme::view().handle.idle.outline);
        let f = |p: DVec3| -> [f32; 3] { p.as_vec3().into() };
        let mut m = MeshData { positions: Vec::new(), normals: Vec::new(), pick_ids: Vec::new(), indices: Vec::new() };
        let mut rim = LineData::default();
        for mk in marks {
            let Some(px) = view.world_per_px(mk.origin) else { continue };
            let (z, x) = (mk.z.normalize_or_zero(), mk.x.normalize_or_zero());
            let y = z.cross(x);
            // 30 px toward the eye: over the face, its edge lines and the faces' depth bias (at 3 px the white disc
            // lost to the face: hollow rings, live2 asm-dialogs-1119 hz), with no shift on screen.
            let o = mk.origin - view.camera.forward().normalize_or_zero() * (30.0 * px);
            let outline: Vec<DVec3> = match mk.shape {
                MarkShape::Midpoint => {
                    let h = px * MARK_MIDPOINT_PX;
                    [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)].iter().map(|(a, b)| o + x * (h * a) + y * (h * b)).collect()
                }
                shape => {
                    let r = px * if shape == MarkShape::Corner { MARK_CORNER_PX } else { MARK_POINT_PX };
                    (0..N).map(|k| k as f64 / N as f64 * std::f64::consts::TAU).map(|a| o + x * (r * a.cos()) + y * (r * a.sin())).collect()
                }
            };
            let (base, n) = (m.positions.len() as u32, outline.len() as u32);
            m.positions.push(f(o));
            m.positions.extend(outline.iter().map(|q| f(*q)));
            for k in 0..n {
                m.indices.extend([base, base + 1 + k, base + 1 + (k + 1) % n]);
            }
            let ring: Vec<[f32; 3]> = outline.iter().chain(outline.first()).map(|q| f(*q)).collect();
            rim.push_polyline(&ring, grey, 0, 1.0, 0);
            if mk.shape == MarkShape::Point {
                let inner: Vec<[f32; 3]> = outline.iter().chain(outline.first()).map(|q| f(o + (*q - o) * 0.5)).collect();
                rim.push_polyline(&inner, grey, 0, 1.0, 0);
            }
        }
        let n = m.positions.len();
        m.normals = vec![[0.0, 0.0, 1.0]; n];
        m.pick_ids = vec![0; n];
        let white = theme::linear(theme::view().mate.point_paper);
        let (mesh, rim) = (up.upload_mesh(&m), up.upload_lines(&rim));
        // Also on top, under the lines: a cylinder's far cap centre shows through its side (live mc-infer-1122 cyl10/14,
        // qa FEEL-MC-CAP-MARKER-HIDDEN); a visible one over its face's boundary line as before.
        for top in [true, false] {
            let disc = Instance::new(Drawable::Mesh(mesh.clone())).with_color([white[0], white[1], white[2], 1.0]).unlit().unpickable().pick_through().ignore_clip().layer(layer);
            let ring = Instance::new(Drawable::Lines(rim.clone())).per_primitive_color().unpickable().ignore_clip().layer(layer);
            out.extend(if top { [disc.on_top(), ring.on_top()] } else { [disc, ring] });
        }
        out
    }
}

/// A hovered / selected mate connector's owner part: its edges in the
/// secondary yellow-green (#f2ff80; live (235,246,146) / (208,219,117) /
/// (218,235,137) across an edge: 0.86 over the black edge and the face).
pub fn owner_secondary(display: &StudioDisplay, body: &noshape_model::BodyId, up: &Uploader) -> Vec<Instance> {
    let Some(b) = display.body(body).filter(|b| !b.hidden) else { return Vec::new() };
    let mut lines = LineData::default();
    let [r, g, blue, _] = theme::view().highlight.chip.rgb8();
    for pl in &b.mesh.edges {
        lines.push_polyline(pl, [r, g, blue, 219], 0, 3.0, LineSegment::LIFTED);
    }
    if lines.segments.is_empty() {
        return Vec::new();
    }
    let seen = Instance::new(Drawable::Lines(up.upload_lines(&lines))).per_primitive_color().unpickable().layer(12);
    vec![seen.clone().hidden_only(), seen]
}

/// A lit mate connector's origin vertex: a secondary yellow-green disc ~10 px across under the glyph (live hover-matrix
/// b3/ps-mc-*: #F1FE81 round the block's corner, hovered and selected).
pub fn connector_origin_lit(at: DVec3, up: &Uploader) -> Instance {
    let dot = PointSprite { position: at.as_vec3().into(), color: theme::view().highlight.chip.rgb8(), pick_id: 0, size: 10.0, style: 1, _pad: 0 };
    Instance::new(Drawable::Points(up.upload_points(&PointData { points: vec![dot] }))).per_primitive_color().unpickable().ignore_clip().layer(12)
}

/// A decoded image: width, height, RGBA8 rows.
type DecodedImage = Arc<(u32, u32, Vec<u8>)>;

/// A face's boundary side: face index, facet normal, ends.
type BoundarySide = (usize, glam::Vec3, [f32; 3], [f32; 3]);

/// An edge by its quantized end points.
type EdgeKey = ([i64; 3], [i64; 3]);

/// The outline's corners: a sketch curve's end on it, or a turn of more than 60° (a tessellated circle's vertices,
/// turning a few degrees each, are none: live errors-1123's depth-0 circle keeps its red outline whole).
fn outline_corners(segs: &[([f32; 3], [f32; 3])], ends: &[glam::Vec3]) -> Vec<[f32; 3]> {
    let key = |p: &[f32; 3]| [(p[0] * 1e6).round() as i64, (p[1] * 1e6).round() as i64, (p[2] * 1e6).round() as i64];
    let mut dirs: HashMap<[i64; 3], ([f32; 3], Vec<glam::Vec3>)> = HashMap::new();
    for (a, b) in segs {
        let d = (glam::Vec3::from(*b) - glam::Vec3::from(*a)).normalize_or_zero();
        dirs.entry(key(a)).or_insert((*a, Vec::new())).1.push(d);
        dirs.entry(key(b)).or_insert((*b, Vec::new())).1.push(-d);
    }
    let at_end = |p: &[f32; 3]| ends.iter().any(|e| e.distance(glam::Vec3::from(*p)) < 1e-5);
    dirs.into_values().filter(|(p, ds)| ds.len() == 2 && (ds[0].dot(-ds[1]) < 0.5 || at_end(p))).map(|(p, _)| p).collect()
}

/// The boundary of a triangulated region: the triangle edges used once
/// (vertices matched by position, so split meshes work too).
fn region_outline(positions: &[[f32; 3]], indices: &[u32]) -> Vec<([f32; 3], [f32; 3])> {
    let q = |p: &[f32; 3]| p.map(|x| (f64::from(x) * 1e9).round() as i64);
    // Edge (quantized ends) -> (uses, ends).
    let mut count: HashMap<EdgeKey, (u32, [f32; 3], [f32; 3])> = HashMap::new();
    for t in indices.as_chunks::<3>().0 {
        for (i, j) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let (Some(a), Some(b)) = (positions.get(i as usize), positions.get(j as usize)) else { continue };
            let (qa, qb) = (q(a), q(b));
            let key = if qa <= qb { (qa, qb) } else { (qb, qa) };
            count.entry(key).or_insert((0, *a, *b)).0 += 1;
        }
    }
    count.into_values().filter(|(n, _, _)| *n == 1).map(|(_, a, b)| (a, b)).collect()
}

/// `NOSHAPE_PERF`: log a regeneration's per-feature timing breakdown.
pub fn log_regen_perf(label: &str, display: &StudioDisplay, studio: &noshape_model::partstudio::PartStudio) {
    if !noshape_render::perf::enabled() {
        return;
    }
    let mut parts: Vec<String> = Vec::new();
    for st in display.features.iter().filter(|s| s.time_ms > 0.05) {
        let name = studio.features.iter().find(|f| f.id == st.id).map(|f| f.name.as_str()).unwrap_or("?");
        parts.push(format!("{name} {:.1}", st.time_ms));
    }
    let tris: usize = display.bodies.iter().map(|b| b.mesh.indices.len() / 3).sum();
    log::info!(target: "perf", "regen[{label}]: total {:.1} ms, {tris} triangles; feature eval times (cached ones keep their last time): [{}]", display.regen_ms, parts.join(", "));
}

/// Per edge: whether only one face of the body touches it (a laminar or
/// boundary edge: the open edges of surfaces, gaps in imported parts). An
/// edge's points are vertices of the triangles of the faces it bounds.
fn laminar_edges(m: &noshape_model::display::MeshBuffers) -> Vec<bool> {
    let q = |p: &[f32; 3]| [(p[0] * 1e5).round() as i64, (p[1] * 1e5).round() as i64, (p[2] * 1e5).round() as i64];
    let mut faces_at: HashMap<[i64; 3], Vec<u32>> = HashMap::new();
    for (f, &(first, count)) in m.face_ranges.iter().enumerate() {
        for &i in m.indices.get(first as usize..(first + count) as usize).unwrap_or(&[]) {
            if let Some(p) = m.positions.get(i as usize) {
                let e = faces_at.entry(q(p)).or_default();
                if e.last() != Some(&(f as u32)) && !e.contains(&(f as u32)) {
                    e.push(f as u32);
                }
            }
        }
    }
    m.edges
        .iter()
        .map(|pl| {
            let mut common: Option<Vec<u32>> = None;
            for p in pl {
                let at = faces_at.get(&q(p)).cloned().unwrap_or_default();
                common = Some(match common {
                    None => at,
                    Some(c) => c.into_iter().filter(|f| at.contains(f)).collect(),
                });
            }
            common.is_some_and(|c| c.len() == 1)
        })
        .collect()
}

/// The edges bounding a body face: those whose polyline points are all
/// vertices of the face's triangles (the mesher shares edge points with the
/// faces it bounds).
pub fn face_edges(display: &StudioDisplay, r: &Reference) -> Vec<Reference> {
    faces_edges(display, std::slice::from_ref(r)).into_iter().next().flatten().unwrap_or_default()
}

/// [`face_edges`] of several faces in one pass over the bodies (a selected feature lights hundreds of faces; looked
/// up one by one, each searched every face and edge of its body). `None` for a face no shown body has.
pub fn faces_edges(display: &StudioDisplay, faces: &[Reference]) -> Vec<Option<Vec<Reference>>> {
    let mut out = vec![None; faces.len()];
    if faces.is_empty() {
        return out;
    }
    let mut wanted: HashMap<&Reference, Vec<usize>> = HashMap::new();
    for (k, f) in faces.iter().enumerate() {
        wanted.entry(f).or_default().push(k);
    }
    for b in display.bodies.iter().filter(|b| !b.hidden) {
        let mut table: Option<Arc<Vec<Vec<u32>>>> = None;
        for (fi, f) in b.face_refs.iter().enumerate() {
            let Some(ks) = wanted.remove(f) else { continue };
            let t = table.get_or_insert_with(|| face_edge_table(&b.mesh));
            let edges: Vec<Reference> = t.get(fi).map(|es| es.iter().filter_map(|&e| b.edge_refs.get(e as usize).cloned()).collect()).unwrap_or_default();
            for k in ks {
                out[k] = Some(edges.clone());
            }
        }
        if wanted.is_empty() {
            break;
        }
    }
    out
}

/// Per face of `mesh`, the edges bounding it ([`face_edges`]'s rule), worked out once per mesh.
/// Builds every shown body's face → edge table ahead, on the caller's (background) thread: a face's or feature's first
/// selection then finds it cached instead of building it on the UI thread (cf-surface-pattern: 16-21 ms on the first
/// click of each feature's row).
pub fn prewarm_face_edges(display: &StudioDisplay) {
    for b in display.bodies.iter().filter(|b| !b.hidden && !b.face_refs.is_empty()) {
        face_edge_table(&b.mesh);
    }
}

fn face_edge_table(mesh: &Arc<noshape_model::display::MeshBuffers>) -> Arc<Vec<Vec<u32>>> {
    type Table = (std::sync::Weak<noshape_model::display::MeshBuffers>, Arc<Vec<Vec<u32>>>);
    static CACHE: std::sync::Mutex<Vec<Table>> = std::sync::Mutex::new(Vec::new());
    if let Some(t) = CACHE.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|(w, _)| std::ptr::eq(w.as_ptr(), Arc::as_ptr(mesh))).map(|(_, t)| t.clone()) {
        return t;
    }
    let m = &**mesh;
    let q = |p: &[f32; 3]| [(p[0] * 1e5).round() as i64, (p[1] * 1e5).round() as i64, (p[2] * 1e5).round() as i64];
    let mut faces_at: HashMap<[i64; 3], Vec<u32>> = HashMap::new();
    for (f, &(first, count)) in m.face_ranges.iter().enumerate() {
        for &i in m.indices.get(first as usize..(first + count) as usize).unwrap_or(&[]) {
            if let Some(p) = m.positions.get(i as usize) {
                let e = faces_at.entry(q(p)).or_default();
                if e.last() != Some(&(f as u32)) && !e.contains(&(f as u32)) {
                    e.push(f as u32);
                }
            }
        }
    }
    let mut table = vec![Vec::new(); m.face_ranges.len()];
    for (ei, pl) in m.edges.iter().enumerate() {
        let Some(first) = pl.first() else { continue };
        let mut common = faces_at.get(&q(first)).cloned().unwrap_or_default();
        for p in &pl[1..] {
            if common.is_empty() {
                break;
            }
            let at = faces_at.get(&q(p)).map(Vec::as_slice).unwrap_or(&[]);
            common.retain(|f| at.contains(f));
        }
        for f in common {
            table[f as usize].push(ei as u32);
        }
    }
    let table = Arc::new(table);
    let mut c = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    c.retain(|(w, _)| w.strong_count() > 0);
    c.push((Arc::downgrade(mesh), table.clone()));
    table
}

fn lin_to_u8(c: [f32; 4]) -> [u8; 4] {
    let f = |x: f32| (if x <= 0.0031308 { x * 12.92 } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 } * 255.0).round().clamp(0.0, 255.0) as u8;
    [f(c[0]), f(c[1]), f(c[2]), 255]
}

#[cfg(test)]
mod connector_zoom_tests {
    use super::{ConnectorGlyphs, ConnectorLook};
    use glam::{DVec2, DVec3};
    use noshape_render::camera_geometry::{CameraGeometry, View};

    /// Live 3d.json explicit_mate_connector: an assembly connector's pick is its whole 36 px disc (the reach 18 px
    /// plus the pick square's 5: 23 across), lying in the connector's plane.
    #[test]
    fn a_shown_sketchs_curves_win_the_tie_with_the_edges_they_lie_on() {
        let c = |construction: bool, handle: bool| noshape_model::display::SketchCurveDisplay { entity: 1, points: Vec::new(), construction, external: false, state: noshape_model::display::SketchEntityState::Under, handle, curve: None };
        for (curve, what) in [(c(false, false), "a line"), (c(true, false), "a construction line")] {
            assert!(super::sketch_curve_style(&curve, false) & noshape_render::LineSegment::LIFTED != 0, "{what} of a shown sketch: lifted");
            assert!(super::sketch_curve_style(&curve, true) & noshape_render::LineSegment::LIFTED == 0, "{what} of the edited sketch: as before");
        }
    }

    #[test]
    fn a_picked_glyphs_disc_takes_the_pointer_across_it() {
        let o = DVec3::new(0.0, 0.0, 0.01);
        let d = super::pick_disc(o, DVec3::X, DVec3::Y, DVec3::Z, 18.0, 7);
        assert!(d.pick_ids.iter().all(|p| *p == 7) && d.positions.len() == 49 && d.indices.len() == 48 * 3);
        let r = d.positions[1..].iter().map(|p| DVec3::new(f64::from(p[0]), f64::from(p[1]), f64::from(p[2])).distance(o));
        assert!(r.clone().all(|r| (r - 18.0).abs() < 1e-4), "all on the rim");
        assert!(d.positions.iter().all(|p| (f64::from(p[2]) - 0.01).abs() < 1e-6), "in the connector's plane");
    }

    /// Live 1701: a mate connector glyph reaches 18 px back along x / y, 33
    /// px out along them and 23 px up z, at the pixel size at its origin.
    #[test]
    fn connector_glyph_extent_counts_for_the_zoom_limits() {
        let o = DVec3::new(0.0, 0.0, 0.01);
        let glyphs = ConnectorGlyphs { items: vec![(o, DVec3::X, DVec3::Y, DVec3::Z, ConnectorLook::Rest)], picks: Vec::new(), opacity: 1.0 };
        let view = View { camera: Default::default(), size: DVec2::new(1200.0, 800.0) };
        let px = view.world_per_px(o).unwrap();
        let pts = glyphs.zoom_points(&view);
        let want = [o - DVec3::X * 18.0 * px, o - DVec3::Y * 18.0 * px, o + DVec3::X * 33.0 * px, o + DVec3::Y * 33.0 * px, o + DVec3::Z * 23.0 * px];
        assert_eq!(pts.len(), want.len());
        for (p, w) in pts.iter().zip(want) {
            assert!(p.distance(w) < 1e-12, "{p:?} vs {w:?}");
        }
    }
}

#[cfg(test)]
mod plane_ring_tests {
    use noshape_model::display::{PlaneDisplay, PlaneFrame};
    use noshape_model::reference::Reference;

    /// The rounded border touches the plane's four sides and stays inside them; its corners are quarter circles.
    #[test]
    fn a_rounded_plane_keeps_its_sides() {
        let frame = PlaneFrame { origin: glam::DVec3::ZERO, x: glam::DVec3::X, y: glam::DVec3::Y, normal: glam::DVec3::Z };
        let plane = PlaneDisplay { reference: Reference::Origin, name: "Top".into(), frame, half_width: 3.0, half_height: 1.0, center: glam::DVec2::ZERO, hidden: false };
        let ring = super::plane_ring(&plane, 0.1);
        let most = |i: usize| ring.iter().map(|p| p[i].abs()).fold(0.0, f32::max);
        assert!((most(0) - 3.0).abs() < 1e-6 && (most(1) - 1.0).abs() < 1e-6, "{ring:?}");
        let centre = glam::Vec2::new(2.8, 0.8);
        let corner: Vec<f32> = ring.iter().map(|p| glam::Vec2::new(p[0], p[1])).filter(|p| p.cmpge(centre - 1e-6).all()).map(|p| p.distance(centre)).collect();
        assert!(corner.len() == 9 && corner.iter().all(|d| (d - 0.2).abs() < 1e-5), "{corner:?}");
    }

    /// A name in the new look's font has the same room to the plane's left edge as to its upper one.
    #[test]
    fn a_name_has_even_room() {
        for name in ["Front", "Top", "Right", "Plane 1"] {
            let contours = noshape_sketch::text::layout_label(name).polylines(6);
            let (left, baseline) = super::even_name(&contours, 8.0);
            let cap = contours[0].iter().fold(0.0_f64, |a, q| a.max(q.y));
            let first = contours.iter().flatten().fold(f64::MAX, |a, q| a.min(q.x));
            let (beside, above) = (8.0 + (first - left) * super::PLANE_NAME_ASC_PX, baseline - cap * super::PLANE_NAME_ASC_PX);
            assert!((beside - 8.0).abs() < 0.01 && (above - 8.0).abs() < 0.6, "{name}: {beside} px beside, {above} above");
        }
    }
}

#[cfg(test)]
mod pick_priority_tests {
    use super::PickKind;

    /// Live's client pick priorities: mate connector 46, vertex 30, edge 20, face 5 (feel 3D, assembly).
    #[test]
    fn a_mate_connector_wins_over_a_vertex_an_edge_and_a_face() {
        let order = [PickKind::Connector, PickKind::Vertex, PickKind::Edge, PickKind::Face].map(PickKind::priority);
        assert!(order.windows(2).all(|w| w[0] > w[1]), "{order:?}");
    }

    /// Live gu78-aligned-flip s7: two parts' uprights on one line; a click on either takes Part 1's.
    #[test]
    fn an_edge_on_an_earlier_parts_edge_gives_that_one() {
        use noshape_model::display::MeshBuffers;
        let up = vec![[0.0127f32, -0.0127, -0.005334], [0.0127, -0.0127, 0.005334]];
        let top = vec![[0.0f32, 0.0, 0.005334], [0.0127, -0.0127, 0.005334]];
        let part1 = MeshBuffers { edges: vec![top.clone(), up.clone()], ..Default::default() };
        let part2 = MeshBuffers { edges: vec![up.iter().rev().copied().collect(), top.iter().map(|p| [p[0] + 0.001, p[1], p[2]]).collect()], ..Default::default() };
        let twins = super::earlier_twins(&[(10, std::sync::Arc::new(part1)), (20, std::sync::Arc::new(part2))]);
        assert_eq!(twins.get(&21), Some(&12), "Part 2's upright, reversed, is Part 1's");
        assert_eq!(twins.len(), 1, "{twins:?}");
    }
}

#[cfg(test)]
mod inference_mark_tests {
    use super::{InferenceMark, InferenceMarks, MarkShape};
    use glam::DVec3;
    use noshape_model::reference::{FeatureId, Inference, Reference, Role, TopoName};
    use std::sync::Arc;

    /// The point under the pointer becomes the connector glyph, the others marks: corners discs, edge midpoints
    /// squares, a plain (origin, x, z) a point's disc (MC-INFERENCE-DOTS, FEEL-MC-MARKER-SHAPES).
    #[test]
    fn the_chosen_point_is_the_glyph_and_corners_keep_their_kind() {
        let face = || Arc::new(TopoName::Face { feature: FeatureId(1), role: Role::CapEnd(None) });
        let edge = Reference::Edge(TopoName::Edge { faces: [face(), face()], ordinal: 0 });
        let at = |on: &Reference, inference| Reference::Implicit { on: Box::new(on.clone()), inference };
        let p = |x: f64, r: &Reference| InferenceMark::new(DVec3::new(x, 0.0, 0.0), DVec3::X, DVec3::Z, r);
        let (corner, mid) = (at(&edge, Inference::Vertex), at(&edge, Inference::Midpoint));
        let m = InferenceMarks::new([p(0.0, &corner), p(1.0, &mid), p(2.0, &mid), p(3.0, &corner)], Some(1));
        assert_eq!(m.glyph.items.len(), 1);
        let shapes = m.marks.iter().map(|k| (k.origin.x, k.shape)).collect::<Vec<_>>();
        assert_eq!(shapes, vec![(0.0, MarkShape::Corner), (2.0, MarkShape::Midpoint), (3.0, MarkShape::Corner)], "an edge midpoint a square (live ps-frontc)");
        let plain = InferenceMarks::new([(DVec3::ZERO, DVec3::X, DVec3::Z)], None);
        assert_eq!(plain.marks[0].shape, MarkShape::Point);
    }
}

#[cfg(test)]
mod curve_end_tests {
    use super::CurveEnds;
    use noshape_model::display::{SketchCurveDisplay, SketchEntityState};

    fn curve(points: &[[f32; 3]]) -> SketchCurveDisplay {
        SketchCurveDisplay { entity: 0, points: points.to_vec(), construction: false, external: false, state: SketchEntityState::Under, handle: false, curve: None }
    }

    /// Live behaviours "psui exited sketch dots and fill" (11-22): a lone line's ends and a rectangle's corners are drawn
    /// at rest; a closed curve's seam isn't.
    #[test]
    fn curve_ends_and_shared_corners_are_dotted() {
        let (a, b, c) = ([0.0, 0.0, 0.0], [0.01, 0.0, 0.0], [0.01, 0.01, 0.0]);
        let lone = CurveEnds::of(&[curve(&[a, c])]);
        assert!(lone.contains(&a) && lone.contains(&c), "a lone line's ends");
        let corner = CurveEnds::of(&[curve(&[a, b]), curve(&[b, c])]);
        assert_eq!((corner.contains(&a), corner.contains(&b), corner.contains(&c)), (true, true, true), "two lines meeting at b");
        let closed = CurveEnds::of(&[curve(&[a, b, c, a])]);
        assert!(!closed.contains(&a), "a closed curve's seam");
    }
}

#[cfg(test)]
mod sketch_look_tests {
    use super::{LineSegment, SketchEntityState, sketch_color, sketch_curve_style};
    use crate::graphics_prefs::GraphicsPrefs;
    use noshape_model::display::SketchCurveDisplay;

    /// A line's colour says its state, construction only changes its dashes, and a line that isn't edited has one of its own.
    #[test]
    fn a_sketch_line_says_its_state_in_both_looks() {
        if !crate::in_classic::in_both_looks(module_path!(), "a_sketch_line_says_its_state_in_both_looks") {
            return;
        }
        let g = GraphicsPrefs::default();
        let sketch = &crate::palette::view().sketch;
        let rgb = |st, construction, editing, external| {
            let [r, g, b, _] = sketch_color(&g, st, construction, editing, external);
            u32::from(r) << 16 | u32::from(g) << 8 | u32::from(b)
        };
        let (under, full, over, inactive) = (sketch.under_defined.hex(), sketch.defined.hex(), sketch.conflict.hex(), sketch.inactive.hex());
        use SketchEntityState::{Full, Over, Under};
        assert_eq!([Under, Full, Over].map(|st| rgb(st, false, true, false)), [under, full, over], "(under, full, over) while edited");
        assert_eq!([Under, Full, Over].map(|st| rgb(st, false, false, false)), [inactive; 3], "not edited");
        assert_eq!([Under, Full, Over].map(|st| rgb(st, false, true, true)), [full; 3], "used geometry");
        assert_eq!([Under, Full, Over].map(|st| rgb(st, true, true, false)), [under, full, full], "construction");
        let different: std::collections::HashSet<u32> = [under, full, over, inactive].into();
        assert_eq!(different.len(), 4, "{different:06x?}");
        let style = |construction| sketch_curve_style(&SketchCurveDisplay { entity: 1, points: vec![], construction, external: false, state: Under, handle: false, curve: None }, true);
        assert_ne!(style(true) & LineSegment::CONSTRUCTION, 0, "construction dash-dot");
        assert_eq!(style(false) & LineSegment::CONSTRUCTION, 0, "a plain line solid");
    }

    /// Live (interaction-feel "sketch look"): an edited sketch's lines under-defined #0000d0, fully defined #000,
    /// over-defined #cd0000, 2 px; an inactive sketch's #999, 1 px; construction the entity's colour, dash-dot.
    #[test]
    fn sketch_lines_take_lives_colours_and_widths() {
        if !crate::in_classic::in_classic(module_path!(), "sketch_lines_take_lives_colours_and_widths") {
            return;
        }
        let g = GraphicsPrefs::default();
        let rgb = |c: [u8; 4]| (u32::from(c[0]) << 16 | u32::from(c[1]) << 8 | u32::from(c[2]), c[3] == 255);
        let edited = [SketchEntityState::Under, SketchEntityState::Full, SketchEntityState::Over].map(|st| rgb(sketch_color(&g, st, false, true, false)));
        assert_eq!(edited, [(0x0000d0, true), (0x000000, true), (0xcd0000, true)], "(under, full, over) while edited");
        assert_eq!(rgb(sketch_color(&g, SketchEntityState::Under, false, false, false)), (0x999999, true), "inactive");
        assert_eq!(rgb(sketch_color(&g, SketchEntityState::Full, false, true, true)).0, 0x000000, "used geometry");
        assert_eq!(rgb(sketch_color(&g, SketchEntityState::Under, true, true, false)).0, 0x0000d0, "construction keeps the colour");
        // Live sketch-hover-over-d: an over-defined construction line stays black.
        assert_eq!(rgb(sketch_color(&g, SketchEntityState::Over, true, true, false)).0, 0x000000, "construction over-defined");
        assert_eq!((g.sketch_line_width, g.inactive_line_width), (2.0, 1.0), "(active, inactive) width");
        let curve = |construction| SketchCurveDisplay { entity: 1, points: vec![], construction, external: false, state: SketchEntityState::Under, handle: false, curve: None };
        assert_ne!(sketch_curve_style(&curve(true), true) & LineSegment::CONSTRUCTION, 0, "construction dash-dot");
        assert_eq!(sketch_curve_style(&curve(false), true) & LineSegment::CONSTRUCTION, 0, "a plain line solid");
    }
}
