//! Persistent topological naming.
//!
//! Given the names of the input shapes' faces/edges, the kernel's operation
//! history and deterministic geometric keys, assigns [`TopoName`]s to every
//! face of an operation's output. Edge and vertex names are then derived from
//! face adjacency (see `reference.rs` for the scheme).

use crate::reference::{FeatureId, Role, TopoName};
use std::collections::BTreeMap;
use std::sync::Arc;

pub type Name = Arc<TopoName>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    Face,
    Edge,
    Vertex,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Relation {
    /// Output is the (possibly modified) continuation of the input entity.
    Modified,
    /// Output was generated from the input entity (e.g. edge -> fillet face).
    Generated,
    /// Output is the identical entity (same TShape) as the input.
    Same,
}

/// One kernel history record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HistRecord {
    pub arg: u32,
    pub in_kind: Kind,
    pub in_index: u32,
    pub relation: Relation,
    pub out_kind: Kind,
    pub out_index: u32,
}

/// Names of one input argument's sub-shapes (indexed like the kernel's maps).
#[derive(Clone, Debug, Default)]
pub struct ShapeNames {
    pub faces: Vec<Name>,
    pub edges: Vec<Name>,
    pub vertices: Vec<Name>,
}

/// Deterministic ordering key for a sub-shape (centroid, size) so ordinals
/// assigned to split pieces are stable across regenerations.
pub type GeoKey = [f64; 4];

fn key_cmp(a: &GeoKey, b: &GeoKey) -> std::cmp::Ordering {
    // Quantize to 1e-9 m so tiny numeric noise does not reorder pieces.
    let q = |x: f64| (x * 1e9).round() as i64;
    for i in 0..4 {
        let c = q(a[i]).cmp(&q(b[i]));
        if c != std::cmp::Ordering::Equal {
            return c;
        }
    }
    std::cmp::Ordering::Equal
}

/// A parent name's rank (lower first) where it has one: [`FaceNamingInput::parent_rank`].
pub type ParentRank<'a> = dyn Fn(&Name) -> Option<(u32, u32)> + 'a;

pub struct FaceNamingInput<'a> {
    pub feature: FeatureId,
    pub args: &'a [&'a ShapeNames],
    pub records: &'a [HistRecord],
    /// Number of output faces.
    pub out_count: usize,
    /// Geometric key of an output face; only called for faces that need
    /// ordering (split pieces, new faces, duplicates), so it may be costly.
    pub out_face_key: &'a dyn Fn(usize) -> GeoKey,
    /// Feature-specific roles for output faces (e.g. caps, sweep sides).
    /// Takes precedence over history-derived names.
    pub roles: &'a BTreeMap<u32, Role>,
    /// How to name a face generated from an input edge/vertex
    /// (default: `Role::Generated(edge name)`).
    pub generated_role: Option<&'a dyn Fn(&Name) -> Role>,
    /// Ranks parent names ahead of their (argument, face) order (the faces a unify merges after a boolean: by where
    /// they were in the boolean's arguments, not where its result put them).
    pub parent_rank: Option<&'a ParentRank<'a>>,
    /// Filled with (name, output face) for the names a merged face's other parents would have given it: references
    /// made when another parent was chosen still find it (an older version's choice, before `parent_rank`).
    pub aliases: Option<&'a std::cell::RefCell<Vec<(Name, usize)>>>,
}

/// Name every output face.
pub fn name_faces(input: &FaceNamingInput) -> Vec<Name> {
    let n = input.out_count;
    let key_cache: std::cell::RefCell<std::collections::HashMap<usize, GeoKey>> = Default::default();
    let key = |i: usize| -> GeoKey { *key_cache.borrow_mut().entry(i).or_insert_with(|| (input.out_face_key)(i)) };
    // parents[j] = list of (relation, parent name)
    let mut parents: Vec<Vec<(Relation, Name)>> = vec![Vec::new(); n];
    // How many outputs each (arg, face) parent continues into.
    let mut fanout: BTreeMap<(u32, u32), Vec<u32>> = BTreeMap::new();
    for r in input.records {
        if r.out_kind != Kind::Face || r.out_index as usize >= n {
            continue;
        }
        let Some(arg) = input.args.get(r.arg as usize) else { continue };
        let name = match r.in_kind {
            Kind::Face => arg.faces.get(r.in_index as usize).cloned(),
            Kind::Edge => arg.edges.get(r.in_index as usize).cloned(),
            Kind::Vertex => arg.vertices.get(r.in_index as usize).cloned(),
        };
        let Some(name) = name else { continue };
        if r.in_kind == Kind::Face && matches!(r.relation, Relation::Modified | Relation::Same) {
            fanout.entry((r.arg, r.in_index)).or_default().push(r.out_index);
            parents[r.out_index as usize].push((r.relation, name));
        } else {
            parents[r.out_index as usize].push((Relation::Generated, name));
        }
    }
    // Ordinal of an output among the outputs of the same parent face, by key.
    let mut split_ordinal: BTreeMap<(u32, u32, u32), u16> = BTreeMap::new();
    for ((arg, idx), outs) in &mut fanout {
        outs.sort_unstable();
        outs.dedup();
        if outs.len() > 1 {
            let mut sorted = outs.clone();
            sorted.sort_by(|a, b| key_cmp(&key(*a as usize), &key(*b as usize)).then(a.cmp(b)));
            for (ord, o) in sorted.iter().enumerate() {
                split_ordinal.insert((*arg, *idx, *o), ord as u16);
            }
        }
    }
    // Index of (arg, face) by parent name for split lookups.
    let mut parent_key: BTreeMap<*const TopoName, (u32, u32)> = BTreeMap::new();
    for (ai, a) in input.args.iter().enumerate() {
        for (fi, f) in a.faces.iter().enumerate() {
            parent_key.insert(Arc::as_ptr(f), (ai as u32, fi as u32));
        }
    }

    let mut out: Vec<Option<Name>> = vec![None; n];
    let mut unnamed: Vec<u32> = Vec::new();
    for j in 0..n {
        if let Some(role) = input.roles.get(&(j as u32)) {
            out[j] = Some(Arc::new(TopoName::face(input.feature, role.clone())));
            continue;
        }
        let ps = &parents[j];
        // Prefer face continuations. A merged face keeps the name of its
        // first parent by (argument, face index): a boolean's target comes
        // first, and its faces come first in the result, so the existing part
        // keeps its identity (Onshape: the merged face is still created by the
        // part's feature). Ties: the smallest name. Picking by name alone
        // depended on (random) feature ids.
        let mut face_parents: Vec<&Name> = ps.iter().filter(|(r, _)| *r != Relation::Generated).map(|(_, n)| n).collect();
        face_parents.sort_by(|a, b| {
            let at = |n: &Name| parent_key.get(&Arc::as_ptr(n)).copied().unwrap_or((u32::MAX, u32::MAX));
            let rank = |n: &Name| input.parent_rank.and_then(|r| r(n)).unwrap_or((u32::MAX, u32::MAX));
            rank(a).cmp(&rank(b)).then_with(|| at(a).cmp(&at(b))).then_with(|| a.cmp(b))
        });
        let named = |p: &Name| {
            let key = parent_key.get(&Arc::as_ptr(p)).copied();
            match key.and_then(|(a, i)| split_ordinal.get(&(a, i, j as u32))) {
                Some(ord) => Arc::new(TopoName::Split { parent: p.clone(), by: input.feature, ordinal: *ord }),
                None => p.clone(),
            }
        };
        if let Some(p) = face_parents.first() {
            // The names the old naming could have given it. After a boolean's unify (`parent_rank`) it went by the
            // result's order, so any of its other parents (fuzz slow1151's pattern direction: a copy's face, a tool's);
            // otherwise by argument, so only its other parents from the same argument, never a tool's (qa
            // rust-zero-solid-f197: a mirror copy's face named that way, which no older version resolved, then drafted
            // the part inside out).
            if let Some(sink) = input.aliases {
                let arg_of = |n: &Name| parent_key.get(&Arc::as_ptr(n)).map(|k| k.0);
                let pa = arg_of(p);
                sink.borrow_mut().extend(face_parents[1..].iter().filter(|q| input.parent_rank.is_some() || arg_of(q) == pa).map(|q| (named(q), j)));
            }
            out[j] = Some(named(p));
            continue;
        }
        let mut gen_parents: Vec<&Name> = ps.iter().map(|(_, n)| n).collect();
        gen_parents.sort();
        if let Some(g) = gen_parents.first() {
            let role = match input.generated_role {
                Some(f) => f(g),
                None => Role::Generated((*g).clone()),
            };
            out[j] = Some(Arc::new(TopoName::face(input.feature, role)));
            continue;
        }
        unnamed.push(j as u32);
    }
    // New faces: ordinal by geometric key.
    unnamed.sort_by(|a, b| by_key(&key, *a as usize, *b as usize));
    for (ord, j) in unnamed.iter().enumerate() {
        out[*j as usize] = Some(Arc::new(TopoName::face(input.feature, Role::New(ord as u32))));
    }
    // Disambiguate accidental duplicates (e.g. two outputs generated from the
    // same edge) with split ordinals.
    let names: Vec<Name> = out.into_iter().map(|n| n.expect("all faces named")).collect();
    disambiguate(names, &key, input.feature)
}

fn by_key(key: &dyn Fn(usize) -> GeoKey, a: usize, b: usize) -> std::cmp::Ordering {
    key_cmp(&key(a), &key(b)).then(a.cmp(&b))
}

/// The faces of a new shape in the order [`name_faces`] numbers them.
pub fn new_face_order(count: usize, key: &dyn Fn(usize) -> GeoKey) -> Vec<usize> {
    let keys: Vec<GeoKey> = (0..count).map(key).collect();
    let mut order: Vec<usize> = (0..count).collect();
    order.sort_by(|a, b| by_key(&|i| keys[i], *a, *b));
    order
}

fn disambiguate(mut names: Vec<Name>, key: &dyn Fn(usize) -> GeoKey, feature: FeatureId) -> Vec<Name> {
    let mut groups: BTreeMap<Name, Vec<usize>> = BTreeMap::new();
    for (i, n) in names.iter().enumerate() {
        groups.entry(n.clone()).or_default().push(i);
    }
    for (name, mut idxs) in groups {
        if idxs.len() < 2 {
            continue;
        }
        idxs.sort_by(|a, b| key_cmp(&key(*a), &key(*b)).then(a.cmp(b)));
        for (ord, i) in idxs.into_iter().enumerate() {
            names[i] = Arc::new(TopoName::Split { parent: name.clone(), by: feature, ordinal: ord as u16 });
        }
    }
    names
}

/// Name edges from face adjacency: `edge_faces[e]` lists the face indices
/// adjacent to edge `e` (1 for boundary edges, 2 normally, more for
/// non-manifold). `edge_keys` orders multiple edges between the same faces.
/// `joined[e]` (when given): the first of the pieces shown as one edge with `e`; the pieces share its name, so a
/// selection of the edge is all of them (live shows one edge where OCCT's seam split it).
pub fn name_edges(face_names: &[Name], edge_faces: &[Vec<u32>], edge_key: &dyn Fn(usize) -> GeoKey, joined: &[usize]) -> Vec<Name> {
    let first = |e: usize| joined.get(e).copied().filter(|&r| r < edge_faces.len()).unwrap_or(e);
    let mut base: Vec<(Vec<Name>, usize)> = Vec::with_capacity(edge_faces.len());
    for (e, faces) in edge_faces.iter().enumerate() {
        if first(e) != e {
            continue;
        }
        let mut fs: Vec<Name> = faces.iter().filter_map(|f| face_names.get(*f as usize).cloned()).collect();
        fs.sort();
        base.push((fs, e));
    }
    let mut groups: BTreeMap<Vec<Name>, Vec<usize>> = BTreeMap::new();
    // An edge a face shares with a pattern copy joined onto it keeps its place among the face's boundary edges, so
    // the others keep their names (a surface mirrored with Add is one sheet since 4a52a26bb; saved references kept).
    let mut copy_joints: BTreeMap<Name, Vec<usize>> = BTreeMap::new();
    for (fs, e) in &base {
        groups.entry(fs.clone()).or_default().push(*e);
        if let [a, b] = fs.as_slice() && copy_joint(a, b) {
            copy_joints.entry(a.clone()).or_default().push(*e);
            copy_joints.entry(b.clone()).or_default().push(*e);
        }
    }
    let mut out: Vec<Option<Name>> = vec![None; edge_faces.len()];
    for (fs, edges) in groups {
        let mut slots: Vec<(usize, bool)> = edges.iter().map(|&e| (e, true)).collect();
        if let [f] = fs.as_slice() && let Some(joints) = copy_joints.get(f) {
            slots.extend(joints.iter().map(|&e| (e, false)));
        }
        if slots.len() > 1 {
            slots.sort_by_cached_key(|(e, _)| {
                let k = edge_key(*e);
                (k.map(|x| (x * 1e9).round() as i64), *e)
            });
        }
        for (ord, (e, _)) in slots.into_iter().enumerate().filter(|(_, (_, own))| *own) {
            let ord = ord as u16;
            let name = match fs.len() {
                0 => TopoName::Boundary { face: Arc::new(TopoName::face(FeatureId(0), Role::New(e as u32))), ordinal: ord },
                1 => TopoName::Boundary { face: fs[0].clone(), ordinal: ord },
                2 => TopoName::edge(fs[0].clone(), fs[1].clone(), ord),
                _ => TopoName::Vertex { faces: fs.clone().into(), ordinal: ord },
            };
            out[e] = Some(Arc::new(name));
        }
    }
    for e in 0..out.len() {
        if out[e].is_none() {
            out[e] = out[first(e)].clone();
        }
    }
    out.into_iter().map(|n| n.expect("all edges named")).collect()
}

/// Whether an edge between faces `a` and `b` joins a pattern copy to a face of another feature.
fn copy_joint(a: &TopoName, b: &TopoName) -> bool {
    fn origin(n: &TopoName) -> Option<(FeatureId, bool)> {
        match n.root() {
            TopoName::Face { feature, role } => Some((*feature, matches!(role, Role::Copy { .. }))),
            _ => None,
        }
    }
    matches!((origin(a), origin(b)), (Some((fa, ca)), Some((fb, cb))) if fa != fb && (ca || cb))
}

/// Name vertices from their adjacent faces.
pub fn name_vertices(face_names: &[Name], vertex_faces: &[Vec<u32>], vertex_key: &dyn Fn(usize) -> GeoKey) -> Vec<Name> {
    let mut groups: BTreeMap<Vec<Name>, Vec<usize>> = BTreeMap::new();
    for (v, faces) in vertex_faces.iter().enumerate() {
        let mut fs: Vec<Name> = faces.iter().filter_map(|f| face_names.get(*f as usize).cloned()).collect();
        fs.sort();
        fs.dedup();
        groups.entry(fs).or_default().push(v);
    }
    let mut out: Vec<Option<Name>> = vec![None; vertex_faces.len()];
    for (fs, mut vs) in groups {
        if vs.len() > 1 {
            vs.sort_by_cached_key(|v| {
                let k = vertex_key(*v);
                (k.map(|x| (x * 1e9).round() as i64), *v)
            });
        }
        for (ord, v) in vs.into_iter().enumerate() {
            out[v] = Some(Arc::new(TopoName::vertex(fs.clone(), ord as u16)));
        }
    }
    out.into_iter().map(|n| n.expect("all vertices named")).collect()
}

/// A body's faces in Onshape's evaluateQuery order (creation order, live request 1608) where we know it: a body only one
/// Extrude made gives the first profile edge's side, the start cap, the end cap, then the other sides in profile order
/// (std's Convert numbers its walls in this order; Butt joint - Direction 1 follows it; a Split's first piece keeps the
/// first face in it, live split-order-1123). `None` for other bodies.
pub fn extrude_face_order(faces: &[Name]) -> Option<Vec<usize>> {
    let plain: Vec<(FeatureId, u8, Option<&crate::reference::Source>)> = faces
        .iter()
        .map(|n| match &**n {
            TopoName::Face { feature, role: Role::Side(s) } => Some((*feature, 0, Some(s))),
            TopoName::Face { feature, role: Role::CapStart(_) } => Some((*feature, 1, None)),
            TopoName::Face { feature, role: Role::CapEnd(_) } => Some((*feature, 2, None)),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    if !plain.windows(2).all(|w| w[0].0 == w[1].0) || plain.iter().filter(|x| x.1 == 1).count() != 1 || plain.iter().filter(|x| x.1 == 2).count() != 1 {
        return None;
    }
    let mut sides: Vec<usize> = (0..faces.len()).filter(|&i| plain[i].1 == 0).collect();
    sides.sort_by(|a, b| plain[*a].2.cmp(&plain[*b].2).then(a.cmp(b)));
    let cap = |k: u8| (0..faces.len()).find(|&i| plain[i].1 == k);
    let mut out: Vec<usize> = sides.first().copied().into_iter().chain(cap(1)).chain(cap(2)).collect();
    out.extend(sides.iter().skip(1));
    Some(out)
}

/// [`extrude_face_order`], body order for other bodies.
pub fn creation_order(faces: &[Name]) -> Vec<usize> {
    extrude_face_order(faces).unwrap_or_else(|| (0..faces.len()).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reference::Source;

    fn face(f: u64, role: Role) -> Name {
        Arc::new(TopoName::face(FeatureId(f), role))
    }

    #[test]
    fn split_face_gets_ordered_ordinals_and_kept_faces_keep_names() {
        // Input body: 2 faces A, B. Output: A unchanged, B split in two.
        let a = face(1, Role::CapStart(None));
        let b = face(1, Role::CapEnd(None));
        let input = ShapeNames { faces: vec![a.clone(), b.clone()], ..Default::default() };
        let args = [&input];
        let records = [
            HistRecord { arg: 0, in_kind: Kind::Face, in_index: 0, relation: Relation::Same, out_kind: Kind::Face, out_index: 0 },
            HistRecord { arg: 0, in_kind: Kind::Face, in_index: 1, relation: Relation::Modified, out_kind: Kind::Face, out_index: 2 },
            HistRecord { arg: 0, in_kind: Kind::Face, in_index: 1, relation: Relation::Modified, out_kind: Kind::Face, out_index: 1 },
        ];
        let keys = [[0.0; 4], [2.0, 0.0, 0.0, 1.0], [1.0, 0.0, 0.0, 1.0]];
        let roles = BTreeMap::new();
        let names = name_faces(&FaceNamingInput { feature: FeatureId(9), args: &args, records: &records, out_count: keys.len(), out_face_key: &|i| keys[i], roles: &roles, generated_role: None, parent_rank: None, aliases: None });
        assert_eq!(names[0], a);
        // Face 2 has the smaller key -> ordinal 0.
        assert_eq!(*names[2], TopoName::Split { parent: b.clone(), by: FeatureId(9), ordinal: 0 });
        assert_eq!(*names[1], TopoName::Split { parent: b.clone(), by: FeatureId(9), ordinal: 1 });
        assert!(names[1].descends_from(&b));
    }

    #[test]
    fn generated_faces_and_roles() {
        let side_src = |e| Source::Sketch { sketch: FeatureId(2), entity: e, segment: 0 };
        let e0 = Arc::new(TopoName::Wire { feature: FeatureId(2), source: side_src(5) });
        let input = ShapeNames { edges: vec![e0.clone()], ..Default::default() };
        let args = [&input];
        let records = [HistRecord { arg: 0, in_kind: Kind::Edge, in_index: 0, relation: Relation::Generated, out_kind: Kind::Face, out_index: 1 }];
        let keys = [[0.0; 4], [1.0, 0.0, 0.0, 0.0], [5.0, 0.0, 0.0, 0.0]];
        let mut roles = BTreeMap::new();
        roles.insert(0, Role::CapStart(None));
        let side = |n: &Name| match &**n {
            TopoName::Wire { source, .. } => Role::Side(source.clone()),
            _ => Role::Generated(n.clone()),
        };
        let names = name_faces(&FaceNamingInput { feature: FeatureId(3), args: &args, records: &records, out_count: keys.len(), out_face_key: &|i| keys[i], roles: &roles, generated_role: Some(&side), parent_rank: None, aliases: None });
        assert_eq!(*names[0], TopoName::face(FeatureId(3), Role::CapStart(None)));
        assert_eq!(*names[1], TopoName::face(FeatureId(3), Role::Side(side_src(5))));
        assert_eq!(*names[2], TopoName::face(FeatureId(3), Role::New(0)));
    }

    #[test]
    fn edges_named_by_face_pairs_with_ordinals() {
        let a = face(1, Role::CapStart(None));
        let b = face(1, Role::CapEnd(None));
        let faces = vec![a.clone(), b.clone()];
        let edge_faces = vec![vec![0, 1], vec![1, 0], vec![0]];
        let keys = [[1.0, 0.0, 0.0, 0.0], [0.0; 4], [0.0; 4]];
        let names = name_edges(&faces, &edge_faces, &|i| keys[i], &[]);
        assert_eq!(*names[1], TopoName::edge(a.clone(), b.clone(), 0));
        assert_eq!(*names[0], TopoName::edge(a.clone(), b.clone(), 1));
        assert_eq!(*names[2], TopoName::Boundary { face: a, ordinal: 0 });
    }

    #[test]
    fn a_boundary_edge_shared_with_a_joined_copy_keeps_the_others_names() {
        let a = face(1, Role::CapStart(None));
        let c = face(2, Role::Copy { instance: 1, of: a.clone() });
        let keys = [[0.0; 4], [1.0, 0.0, 0.0, 0.0], [2.0, 0.0, 0.0, 0.0], [3.0, 0.0, 0.0, 0.0], [-1.0, 0.0, 0.0, 0.0]];
        let apart = name_edges(std::slice::from_ref(&a), &[vec![0], vec![0], vec![0], vec![0]], &|i| keys[i], &[]);
        let joined = name_edges(&[a.clone(), c.clone()], &[vec![0, 1], vec![0], vec![0], vec![0], vec![1]], &|i| keys[i], &[]);
        assert_eq!(joined[0], Arc::new(TopoName::edge(a.clone(), c.clone(), 0)));
        assert_eq!(joined[1..4], apart[1..4]);
        assert_eq!(*joined[4], TopoName::Boundary { face: c, ordinal: 0 });
        assert_eq!(*joined[3], TopoName::Boundary { face: a, ordinal: 3 });
    }
}

