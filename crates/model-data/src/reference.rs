//! Persistent references ("queries") from features to geometry.
//!
//! Features never store sub-shape indices. They store [`Reference`]s built
//! from persistent [`TopoName`]s that are derived only from feature ids,
//! sketch entity ids and creation roles, so they survive regeneration and
//! upstream edits. See `docs/ARCHITECTURE.md` (Persistent topological naming).
//!
//! Naming scheme:
//! * Faces are named from history: the feature that created them plus a
//!   [`Role`] (side of which profile edge, start/end cap, blend of which edge…).
//!   When a later operation splits a face, the pieces become
//!   `Split { parent, ordinal }` with ordinals ordered by a deterministic
//!   geometric key; a reference to the parent resolves to all pieces.
//! * Edges are named by their (sorted) pair of adjacent face names plus an
//!   ordinal for multiple edges between the same faces.
//! * Vertices are named by their sorted set of adjacent face names.

pub use crate::deep_names::Look;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::sync::Arc;

/// Stable feature identifier, unique within a document.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct FeatureId(pub u64);

impl FeatureId {
    pub fn new_random() -> Self {
        // 48 random bits are plenty within one document and keep names short.
        FeatureId(rand_u64() & 0xFFFF_FFFF_FFFF)
    }

    /// An id whose text (`F` and 12 hex digits) sorts as Onshape's feature id `id` sorts among others: a
    /// FeatureList map iterates by its ids, so std's `qCreatedBy(features)` lists bodies in that order. Its first
    /// seven characters after the `F` in ASCII order, then four bits of a hash of the whole id.
    pub fn from_onshape(id: &str) -> Self {
        const ALPHABET: &[u8] = b"-0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ_abcdefghijklmnopqrstuvwxyz";
        let chars = id.strip_prefix('F').unwrap_or(id).as_bytes();
        // 0 past the end (a shorter id sorts first), else 1 + the alphabet's characters below it.
        let rank = |k: usize| chars.get(k).map_or(0, |&c| 1 + ALPHABET.iter().filter(|&&a| a < c).count().min(63) as u64);
        let prefix = (0..7).fold(0u64, |n, k| n * 65 + rank(k));
        let hash = id.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
        FeatureId(0x8000_0000_0000 | (prefix << 4) | (hash & 15))
    }
}

impl fmt::Display for FeatureId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "F{:x}", self.0)
    }
}

pub fn rand_u64() -> u64 {
    let u = uuid::Uuid::new_v4();
    let b = u.as_bytes();
    u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])
}

/// An id above `last`, the highest one in use, that nothing had before, here or in another branch: ids count the time (the
/// milliseconds since 2026 and twelve random bits), and those of earlier versions, counted up from 1, lie below them all.
pub fn id_after(last: u64) -> u64 {
    const YEAR_2026_MS: u128 = 1_767_225_600_000;
    const COUNTED: u64 = 1 << 32;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
    let id = (now.saturating_sub(YEAR_2026_MS) as u64) << 12 | rand_u64() & 0xFFF;
    if id > last.max(COUNTED) { id } else { last.max(COUNTED) + 1 + (rand_u64() & 0xF_FFFF) }
}

/// Where a generated face/edge came from in a sketch or wire profile.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Source {
    /// Segment of a sketch entity. `segment` orders pieces of an entity split
    /// by intersections along its parameter.
    Sketch { sketch: FeatureId, entity: u32, segment: u16 },
    /// An existing named face/edge/vertex used as profile (e.g. extruding a face).
    Topo(Arc<TopoName>),
    /// A sketch region used as a profile (encoded region key, see
    /// [`Reference::SketchRegion`]).
    Region { sketch: FeatureId, key: Vec<u32> },
    /// Fallback when nothing better is known; ordered geometrically.
    Index(u32),
}

/// Why a face exists.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Role {
    /// Face swept from a profile edge (extrude/revolve/sweep/loft sides).
    Side(Source),
    /// Start cap (the profile itself) and end cap, keyed by the profile.
    CapStart(Option<Source>),
    CapEnd(Option<Source>),
    /// Face of the profile region itself (sketch region / planar face profile).
    Profile(Source),
    /// Fillet/chamfer face created from an edge or vertex.
    Blend(Arc<TopoName>),
    /// Generic "generated from" relation (e.g. a vertex sweeping into a face).
    Generated(Arc<TopoName>),
    /// Primitive / imported / otherwise new faces, ordered geometrically.
    New(u32),
    /// Copy of a face made by a pattern/mirror/transform instance.
    Copy { instance: u32, of: Arc<TopoName> },
    /// Offset/thicken/shell counterpart of a face.
    Offset(Arc<TopoName>),
    /// Named datum or sketch-produced face.
    Datum(u32),
}

/// (Compared, hashed, written, read and dropped in [`crate::deep_names`].)
#[derive(Clone)]
pub enum TopoName {
    Face { feature: FeatureId, role: Role },
    /// One piece of a face that a later feature split.
    Split { parent: Arc<TopoName>, by: FeatureId, ordinal: u16 },
    Edge { faces: [Arc<TopoName>; 2], ordinal: u16 },
    Vertex { faces: Arc<[Arc<TopoName>]>, ordinal: u16 },
    /// Edges/vertices of wire bodies and sketches.
    Wire { feature: FeatureId, source: Source },
    /// Lamina edges (open sheet boundaries) named by their single face.
    Boundary { face: Arc<TopoName>, ordinal: u16 },
}

impl TopoName {
    pub fn face(feature: FeatureId, role: Role) -> Self {
        TopoName::Face { feature, role }
    }

    /// Edge name from two adjacent face names (order independent).
    pub fn edge(a: Arc<TopoName>, b: Arc<TopoName>, ordinal: u16) -> Self {
        let faces = if a <= b { [a, b] } else { [b, a] };
        TopoName::Edge { faces, ordinal }
    }

    pub fn vertex(mut faces: Vec<Arc<TopoName>>, ordinal: u16) -> Self {
        faces.sort();
        faces.dedup();
        TopoName::Vertex { faces: faces.into(), ordinal }
    }

    /// The splits that made this piece, the newest first.
    pub fn splits(&self) -> impl Iterator<Item = (FeatureId, u16)> + '_ {
        let mut cur = self;
        std::iter::from_fn(move || {
            let TopoName::Split { parent, by, ordinal } = cur else { return None };
            cur = parent;
            Some((*by, *ordinal))
        })
    }

    /// The name before its newest `n` splits.
    pub fn before_splits(&self, n: usize) -> &TopoName {
        let mut cur = self;
        for _ in 0..n {
            let TopoName::Split { parent, .. } = cur else { break };
            cur = parent;
        }
        cur
    }

    /// Whether `self` is `ancestor` or descends from it through splits.
    pub fn descends_from(&self, ancestor: &TopoName) -> bool {
        let Some(since) = self.splits().count().checked_sub(ancestor.splits().count()) else { return false };
        self.before_splits(since) == ancestor
    }

    /// Whether this is a fillet's or chamfer's face on an edge or corner between some of `faces`, or a copy of one on a
    /// copy of them.
    pub fn blends(&self, faces: &[&TopoName]) -> bool {
        let among = |f: &TopoName| faces.iter().any(|a| f.descends_from(a) || a.descends_from(f));
        match self {
            TopoName::Split { parent, .. } => parent.blends(faces),
            TopoName::Face { role: Role::Blend(of), .. } => match of.before_splits(usize::MAX) {
                TopoName::Edge { faces: between, .. } => between.iter().all(|f| among(f)),
                TopoName::Vertex { faces: between, .. } => between.iter().all(|f| among(f)),
                _ => false,
            },
            TopoName::Face { feature, role: Role::Copy { instance, of } } => {
                let seeds: Vec<&TopoName> = faces.iter().filter_map(|f| f.seed_in(*feature, *instance)).collect();
                of.blends(&seeds)
            }
            _ => false,
        }
    }

    /// What this face is a copy of, if `feature` made it as its `instance`.
    fn seed_in(&self, feature: FeatureId, instance: u32) -> Option<&TopoName> {
        match self {
            TopoName::Split { parent, .. } => parent.seed_in(feature, instance),
            TopoName::Face { feature: f, role: Role::Copy { instance: i, of } } if (*f, *i) == (feature, instance) => Some(of),
            _ => None,
        }
    }

    /// `self` with every face name `f` maps somewhere in it put in its place (through splits, an edge's or vertex's
    /// faces, a boundary's face); `None` when nothing in it maps.
    pub fn renamed(&self, f: &dyn Fn(&TopoName) -> Option<Arc<TopoName>>) -> Option<TopoName> {
        self.renamed_until(f, |n| matches!(n, TopoName::Face { .. } | TopoName::Wire { .. }))
    }

    /// [`Self::renamed`], also in what a face was made from (the walls of a fillet's edge, a copy's seed).
    pub fn renamed_throughout(&self, f: &dyn Fn(&TopoName) -> Option<Arc<TopoName>>) -> Option<TopoName> {
        self.renamed_until(f, |_| false)
    }

    fn renamed_until(&self, f: &dyn Fn(&TopoName) -> Option<Arc<TopoName>>, stop: impl Fn(&TopoName) -> bool) -> Option<TopoName> {
        let mut any = false;
        let new = Arc::new(self.clone()).remade(
            |n| {
                let to = f(n);
                any |= to.is_some();
                to.or_else(|| stop(n).then(|| n.clone()))
            },
            |by| by,
        );
        any.then(|| (*new).clone())
    }

    /// Strip split wrappers: the original face this one came from.
    pub fn root(&self) -> &TopoName {
        let mut cur = self;
        while let TopoName::Split { parent, .. } = cur {
            cur = parent;
        }
        cur
    }

    /// The feature that originally created this entity (for faces).
    pub fn creator(&self) -> Option<FeatureId> {
        match self.root() {
            TopoName::Face { feature, .. } | TopoName::Wire { feature, .. } => Some(*feature),
            _ => None,
        }
    }
}

/// Stable identifier of a body (part, surface, wire body) in a Part Studio.
/// Assigned by the feature that created the body; kept by boolean targets.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct BodyId {
    pub feature: FeatureId,
    pub index: u32,
}

/// Body id of an inserted sketch's wire body (one per sketch feature).
pub fn sketch_body_id(sketch: FeatureId) -> BodyId {
    BodyId { feature: sketch, index: u32::MAX }
}

impl fmt::Display for BodyId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.feature, self.index)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum DatumPlane {
    Top,
    Front,
    Right,
}

/// Implicit mate connector inference (Onshape's hover points).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Inference {
    Centroid,
    /// The centre, as saved before v0.4.45: a circular edge's Z its circle's own axis (kept so saved mates solve as
    /// they did; "center_axis").
    Center,
    /// The centre as v0.4.45 saved it ("center_cone"): a circular edge's Z out through the planar face it bounds, a
    /// rim between curved faces against its cone (kept so those mates solve as they did), elsewhere as
    /// [`Inference::Center`].
    CenterOutward,
    /// The centre ("center"): a circular edge's Z as live's (1708, 2519): out through the planar face it bounds, else
    /// along the rim circle's own normal as the feature that made it runs it; elsewhere as [`Inference::Center`].
    CenterRim,
    Midpoint,
    Vertex,
    TopAxis,
    MidAxis,
    BottomAxis,
    Origin,
    /// An edge's end ([`Inference::Vertex`] is its start), Z back along the edge from that end (live asm-mc-on-spline-
    /// face: a corner as its straight side's POINT, Z up the side from it).
    VertexEnd,
}

/// A persistent selection of one entity.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Reference {
    Origin,
    Plane(DatumPlane),
    Face(TopoName),
    Edge(TopoName),
    Vertex(TopoName),
    Body(BodyId),
    /// A sketch entity (curve or point) of a sketch feature.
    SketchEntity { sketch: FeatureId, entity: u32 },
    /// A closed region of a sketch. `key` encodes the sketch solver's
    /// region id: `[ordinal, (entity << 1) | forward, ...]`.
    SketchRegion { sketch: FeatureId, key: Vec<u32> },
    /// A sketch region's own boundary edge (live 2059: regions get edges of their own, split where the curves cross,
    /// apart from the entities' whole edges): the `edge`th of region `region`'s face (the first region holding it);
    /// with `end`, that edge's start (0) or end (1) vertex.
    SketchRegionEdge { sketch: FeatureId, region: Vec<u32>, edge: u32, end: Option<u8> },
    /// An open fit spline's start (0) or end (1) vertex (live 2060: its edge's own vertices, apart from the
    /// interpolation points there; `spline.start` / `spline.end`).
    SketchCurveEnd { sketch: FeatureId, entity: u32, end: u8 },
    /// One of a sketch's bodies (live: a wire body per curve, a point body per point that is no curve's end, one
    /// sheet body for the regions): a curve's or point's by `entity`, the sheet with `None`.
    SketchBody { sketch: FeatureId, entity: Option<u32> },
    /// A whole sketch.
    Sketch(FeatureId),
    /// Plane created by a Plane feature.
    FeaturePlane(FeatureId),
    /// Mate connector created by a feature (index for features creating several).
    MateConnector { feature: FeatureId, index: u32 },
    /// A construction plane a FeatureScript feature made (`opPlane`), the `index`th of its feature: listed under the
    /// feature as "Plane n" and hidden or shown on its own (live 11-02).
    ConstructionPlane { feature: FeatureId, index: u32 },
    /// A feature (for feature patterns and "Up to" by feature).
    Feature(FeatureId),
    /// Implicit mate connector inferred on an entity.
    Implicit { on: Box<Reference>, inference: Inference },
    /// A query variable (`#name`, defined by a Query variable feature
    /// upstream). Stands for the variable's references; the regenerator
    /// expands it before a feature is evaluated and the `EvalCtx::resolve_*`
    /// helpers accept it too. Serialized as `{"QueryVariable":"name"}`;
    /// documents without it deserialize unchanged.
    QueryVariable(String),
    /// A node of a mesh body (Onshape's mesh parts have no vertices, but their nodes can be Used in a sketch: live
    /// c2-hex-bookcase-derived), by where it is: `at` in nanometres, the body's nearest node when resolved.
    MeshPoint { body: BodyId, at: [i64; 3] },
}

impl Reference {
    /// The mesh point of `body` at `p` (metres).
    pub fn mesh_point(body: BodyId, p: [f64; 3]) -> Reference {
        Reference::MeshPoint { body, at: p.map(|c| (c * 1e9).round() as i64) }
    }

    /// Feature this reference depends on, if any (for dependency tracking).
    pub fn depends_on(&self) -> Option<FeatureId> {
        match self {
            Reference::Origin | Reference::Plane(_) => None,
            Reference::Face(n) | Reference::Edge(n) | Reference::Vertex(n) => n.creator(),
            Reference::Body(b) | Reference::MeshPoint { body: b, .. } => Some(b.feature),
            Reference::SketchEntity { sketch, .. } | Reference::SketchRegion { sketch, .. } | Reference::SketchRegionEdge { sketch, .. } | Reference::SketchCurveEnd { sketch, .. } | Reference::SketchBody { sketch, .. } | Reference::Sketch(sketch) => Some(*sketch),
            Reference::FeaturePlane(f) | Reference::Feature(f) => Some(*f),
            Reference::MateConnector { feature, .. } | Reference::ConstructionPlane { feature, .. } => Some(*feature),
            Reference::Implicit { on, .. } => on.depends_on(),
            // Depends on the defining Query variable feature, which is only
            // known by name here.
            Reference::QueryVariable(_) => None,
        }
    }

    /// Short user-facing label ("Face of Extrude 1", "Top plane").
    pub fn kind_label(&self) -> &'static str {
        match self {
            Reference::Origin => "Origin",
            Reference::Plane(DatumPlane::Top) => "Top plane",
            Reference::Plane(DatumPlane::Front) => "Front plane",
            Reference::Plane(DatumPlane::Right) => "Right plane",
            Reference::Face(_) => "Face",
            Reference::Edge(_) => "Edge",
            Reference::Vertex(_) | Reference::MeshPoint { .. } => "Vertex",
            Reference::Body(_) => "Part",
            Reference::SketchEntity { .. } => "Sketch entity",
            Reference::SketchRegion { .. } => "Sketch region",
            Reference::SketchRegionEdge { end: None, .. } => "Sketch edge",
            Reference::SketchRegionEdge { .. } | Reference::SketchCurveEnd { .. } => "Sketch vertex",
            Reference::Sketch(_) | Reference::SketchBody { .. } => "Sketch",
            Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. } => "Plane",
            Reference::MateConnector { .. } => "Mate connector",
            Reference::Feature(_) => "Feature",
            Reference::Implicit { .. } => "Mate connector",
            Reference::QueryVariable(_) => "Query variable",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Above every id counted up by an earlier version, also one that only a missing reference still names, and never the
    /// same in two branches of a document.
    #[test]
    fn a_new_id_is_nobody_elses() {
        let mut ids: Vec<u64> = (0..50).map(|_| id_after(7)).collect();
        ids.sort();
        assert!(ids[0] > 1 << 32 && ids[49] < 1 << 53);
        let last = ids[49] + (1 << 40);
        assert!((0..50).all(|_| id_after(last) > last));
        assert!((0..4).any(|_| id_after(last) != id_after(last)));
    }

    /// A chamfer's face blends the corners of its own edge alone, whole or split, and on a copy those of the copy.
    #[test]
    fn a_blend_face_belongs_to_the_corners_of_its_edge() {
        let (block, chamfer, pattern) = (FeatureId(1), FeatureId(2), FeatureId(3));
        let wall = |k| Arc::new(TopoName::face(block, Role::New(k)));
        let blend = Arc::new(TopoName::face(chamfer, Role::Blend(Arc::new(TopoName::edge(wall(0), wall(1), 0)))));
        let split = TopoName::Split { parent: blend.clone(), by: pattern, ordinal: 1 };
        let copy = |instance, of| TopoName::face(pattern, Role::Copy { instance, of });
        let (near, far) = ([wall(0), wall(1), wall(2)], [wall(0), wall(3), wall(2)]);
        let blends = |face: &TopoName, corner: &[Arc<TopoName>]| face.blends(&corner.iter().map(|f| &**f).collect::<Vec<_>>());
        assert!(blends(&blend, &near) && blends(&split, &near));
        assert!(!blends(&blend, &far) && !blends(&wall(1), &near));
        let corner_of = |instance| [0, 1, 2].map(|k| Arc::new(copy(instance, wall(k))));
        assert!(blends(&copy(1, blend.clone()), &corner_of(1)));
        assert!(!blends(&copy(1, blend.clone()), &corner_of(2)) && !blends(&copy(1, blend), &near));
    }

    /// c2-curve-pattern-composite's Auto Boolean unions `qCreatedBy(features)`, a FeatureList map iterated by
    /// feature id: live keeps Extrude 1's part first because its id sorts first. Translated ids sort the same, every
    /// time.
    #[test]
    fn onshape_ids_keep_their_order() {
        let live = ["FeeR7HPGFb8Bwke_0", "FHP0Uq1hK6P9xVf_0", "FlsuTzfYbpQDc6j_1", "FTmooF7Av85igRm_1", "FbOtrevp7dOSPPs_1", "FGNq8WYRQGZzVhc_1", "FyQSoHlXdtqXLUo_1", "FU2lgxCgksIHkH4_2", "Fj2C81gtGAqFeCt_2", "FsQfFrbfqvXOI5u_2", "FNOoM9mmuH3ZS8R_3", "FHP0", "FHP0U", "F-x", "F0"];
        for _ in 0..3 {
            let mut by_live = live.to_vec();
            by_live.sort();
            let mut by_ours = live.to_vec();
            by_ours.sort_by_key(|id| FeatureId::from_onshape(id).to_string());
            assert_eq!(by_ours, by_live);
            assert!(live.iter().all(|id| FeatureId::from_onshape(id).to_string().len() == 13));
        }
        assert_eq!(FeatureId::from_onshape("FHP0Uq1hK6P9xVf_0"), FeatureId::from_onshape("FHP0Uq1hK6P9xVf_0"));
    }

    #[test]
    fn edge_names_are_order_independent() {
        let f = FeatureId(1);
        let a = Arc::new(TopoName::face(f, Role::CapStart(None)));
        let b = Arc::new(TopoName::face(f, Role::CapEnd(None)));
        assert_eq!(TopoName::edge(a.clone(), b.clone(), 0), TopoName::edge(b, a, 0));
    }

    #[test]
    fn split_descends_from_parent() {
        let f = FeatureId(1);
        let a = Arc::new(TopoName::face(f, Role::CapStart(None)));
        let s = TopoName::Split { parent: a.clone(), by: FeatureId(2), ordinal: 1 };
        assert!(s.descends_from(&a));
        assert_eq!(s.root(), &*a);
        assert_eq!(s.creator(), Some(f));
    }

    #[test]
    fn references_round_trip_through_json() {
        let f = FeatureId(7);
        let r = Reference::Edge(TopoName::edge(
            Arc::new(TopoName::face(f, Role::Side(Source::Sketch { sketch: FeatureId(3), entity: 4, segment: 0 }))),
            Arc::new(TopoName::face(f, Role::CapEnd(None))),
            0,
        ));
        let s = serde_json::to_string(&r).unwrap();
        let back: Reference = serde_json::from_str(&s).unwrap();
        assert_eq!(r, back);
    }

    #[test]
    fn query_variable_reference_serde() {
        let r = Reference::QueryVariable("holes".into());
        let s = serde_json::to_string(&r).unwrap();
        assert_eq!(s, r#"{"QueryVariable":"holes"}"#);
        assert_eq!(serde_json::from_str::<Reference>(&s).unwrap(), r);
        // Older variants still parse.
        let old: Reference = serde_json::from_str(r#"{"Plane":"Top"}"#).unwrap();
        assert_eq!(old, Reference::Plane(DatumPlane::Top));
    }
}
