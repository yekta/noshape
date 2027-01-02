//! One numbering for a sketch's curves and dimensions on the two sides of a merge. Each branch counts on in a sketch by
//! itself: what the source drew gets free ids, in its sketch and wherever its document names a face, an edge or a region
//! by them. A sketch keeps where such a curve came from, so that the next merge knows it again.

use crate::reference::{BodyId, FeatureId, Role, Source, TopoName};
use crate::sketch_feature::{HiddenCopies, SketchData};
use noshape_sketch::{ConstraintId, EntityId, NewSketchIds};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

/// What a sketch counts, each by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Kind {
    Entity,
    Constraint,
    Text,
    Image,
    Pattern,
}

const KINDS: [Kind; 5] = [Kind::Entity, Kind::Constraint, Kind::Text, Kind::Image, Kind::Pattern];

/// `count` ids in a row from `first` on, which were `was` and the ones after it in `branch`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Run {
    kind: Kind,
    first: u32,
    count: u32,
    branch: u64,
    was: u32,
}

/// The branches that the things a merge brought in were drawn in, with their ids there.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Origins(Vec<Run>);

/// The branch a thing was drawn in and its id there.
type Origin = (u64, u32);

impl Origins {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn of(&self, kind: Kind, id: u32) -> Option<Origin> {
        let run = self.0.iter().find(|r| r.kind == kind && (r.first..r.first + r.count).contains(&id))?;
        Some((run.branch, run.was + (id - run.first)))
    }

    fn all(&self, kind: Kind) -> impl Iterator<Item = (Origin, u32)> + '_ {
        self.0.iter().filter(move |r| r.kind == kind).flat_map(|r| (0..r.count).map(|k| ((r.branch, r.was + k), r.first + k)))
    }

    fn note(&mut self, kind: Kind, id: u32, (branch, was): Origin) {
        match self.0.last_mut() {
            Some(r) if r.kind == kind && r.branch == branch && r.first + r.count == id && r.was + r.count == was => r.count += 1,
            _ => self.0.push(Run { kind, first: id, count: 1, branch, was }),
        }
    }
}

fn ids(s: &SketchData, kind: Kind) -> Vec<u32> {
    match kind {
        Kind::Entity => s.sketch.entities().map(|e| e.id.0).collect(),
        Kind::Constraint => s.sketch.constraints().map(|c| c.id.0).collect(),
        Kind::Text => s.texts.iter().map(|t| t.id).collect(),
        Kind::Image => s.images.iter().map(|i| i.id).collect(),
        Kind::Pattern => s.patterns.iter().map(|p| p.id).collect(),
    }
}

/// The first id nothing in `s` ever had, as far as it is known.
fn next(s: &SketchData, kind: Kind) -> u32 {
    let (entity, constraint) = s.sketch.next_ids();
    let counted = match kind {
        Kind::Entity => entity,
        Kind::Constraint => constraint,
        _ => ids(s, kind).into_iter().max().map_or(0, |id| id + 1),
    };
    s.origins.all(kind).map(|(_, id)| id + 1).max().unwrap_or(0).max(counted)
}

/// A sketch as one side of a merge has it, with the branches that side comes from, its own first: each by its number,
/// with the sketch as it was when the branch began (none: it wasn't there, or this is the first branch).
pub struct SketchSide<'a> {
    pub sketch: &'a SketchData,
    pub line: Vec<(u64, Option<&'a SketchData>)>,
}

impl SketchSide<'_> {
    fn origins(&self, kind: Kind) -> HashMap<u32, Origin> {
        let began: Vec<(u64, HashSet<u32>)> = self.line.iter().map(|(branch, began)| (*branch, began.map(|s| ids(s, kind).into_iter().collect()).unwrap_or_default())).collect();
        let drawn_in = |id: &u32| began.iter().find(|(_, had)| !had.contains(id)).or(began.last()).map_or(0, |(branch, _)| *branch);
        ids(self.sketch, kind).into_iter().map(|id| (id, self.sketch.origins.of(kind, id).unwrap_or_else(|| (drawn_in(&id), id)))).collect()
    }
}

/// The new ids of one side's sketch.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SketchIds {
    pub curves: NewSketchIds,
    texts: HashMap<u32, u32>,
    images: HashMap<u32, u32>,
    patterns: HashMap<u32, u32>,
}

impl SketchIds {
    pub fn is_empty(&self) -> bool {
        self.curves.is_empty() && [&self.texts, &self.images, &self.patterns].iter().all(|m| m.is_empty())
    }

    fn of(&mut self, kind: Kind) -> &mut HashMap<u32, u32> {
        match kind {
            Kind::Entity => &mut self.curves.entities,
            Kind::Constraint => &mut self.curves.constraints,
            Kind::Text => &mut self.texts,
            Kind::Image => &mut self.images,
            Kind::Pattern => &mut self.patterns,
        }
    }
}

/// The new ids of a sketch in the merge base and in the source: one thing has one id on all sides, the one it has in `ours`;
/// what the source drew has an id nothing in `ours` ever had. And the origins the merged sketch keeps.
pub fn numbered_alike(base: Option<&SketchSide>, ours: Option<&SketchSide>, theirs: &SketchSide) -> ([SketchIds; 2], Origins) {
    let mut origins = ours.map(|o| o.sketch.origins.clone()).unwrap_or_default();
    let mut new: [SketchIds; 2] = Default::default();
    for kind in KINDS {
        let in_ours = ours.map(|o| o.origins(kind)).unwrap_or_default();
        let mut at: HashMap<Origin, u32> = origins.all(kind).collect();
        at.extend(in_ours.iter().map(|(id, origin)| (*origin, *id)));
        let never_in_ours = ours.map_or(0, |o| next(o.sketch, kind));
        let mut free = [ours, base, Some(theirs)].into_iter().flatten().map(|s| next(s.sketch, kind)).max().unwrap_or(0);
        let mut used: HashSet<u32> = in_ours.keys().copied().collect();
        for (k, side) in [base, Some(theirs)].into_iter().enumerate() {
            let Some(side) = side else { continue };
            let mut has: Vec<(u32, Origin)> = side.origins(kind).into_iter().collect();
            has.sort_unstable();
            for (id, origin) in has {
                let of_base = k == 0;
                let to = match at.get(&origin) {
                    Some(to) => *to,
                    // (In the base, so that is what ours has under that id, or had: a merge before 0.4.131 kept no origins.)
                    None if of_base => id,
                    None if id >= never_in_ours && !used.contains(&id) => id,
                    None => {
                        free += 1;
                        free - 1
                    }
                };
                if !of_base && !at.contains_key(&origin) {
                    origins.note(kind, to, origin);
                }
                at.insert(origin, to);
                used.insert(to);
                if to != id {
                    new[k].of(kind).insert(id, to);
                }
            }
        }
    }
    (new, origins)
}

/// The new ids of the sketch in an earlier state, or that of a branch before it was merged: those its things have in
/// `now`.
pub fn numbered_as(now: &SketchSide, old: &SketchSide) -> SketchIds {
    let mut new = SketchIds::default();
    for kind in KINDS {
        let mut at: HashMap<Origin, u32> = now.sketch.origins.all(kind).collect();
        at.extend(now.origins(kind).into_iter().map(|(id, origin)| (origin, id)));
        let mut has: Vec<(u32, Option<u32>)> = old.origins(kind).into_iter().map(|(id, origin)| (id, at.get(&origin).copied())).collect();
        has.sort_unstable();
        let mut used: HashSet<u32> = has.iter().filter_map(|(_, to)| *to).collect();
        let mut free = next(now.sketch, kind).max(next(old.sketch, kind));
        for (id, to) in has {
            // (Gone since: nothing in `now` is it.)
            let to = to.unwrap_or_else(|| {
                if used.insert(id) {
                    return id;
                }
                free += 1;
                free - 1
            });
            if to != id {
                new.of(kind).insert(id, to);
            }
        }
    }
    new
}

impl SketchData {
    /// Gives its curves, dimensions, texts, images and patterns other ids, all at once.
    pub fn renumber(&mut self, ids: &SketchIds) {
        if ids.is_empty() {
            return;
        }
        let entity = |e: &mut u32| *e = ids.curves.entity(EntityId(*e)).0;
        let constraint = |c: &mut u32| *c = ids.curves.constraint(ConstraintId(*c)).0;
        let other = |map: &HashMap<u32, u32>, id: &mut u32| *id = map.get(id).copied().unwrap_or(*id);
        self.sketch.renumber(&ids.curves);
        rekey(&mut self.dimension_exprs, constraint);
        rekey(&mut self.external_refs, entity);
        rekey(&mut self.use_ends, entity);
        rekey(&mut self.dimension_labels, constraint);
        rekey(&mut self.dimension_tolerances, constraint);
        rekey_glyphs(&mut self.glyph_offsets, &ids.curves);
        self.intersections.iter_mut().flat_map(|l| &mut l.entities).for_each(entity);
        for t in &mut self.texts {
            other(&ids.texts, &mut t.id);
            t.corners.iter_mut().chain(&mut t.box_points).chain(&mut t.box_lines).for_each(entity);
            t.ratio_constraint.iter_mut().for_each(constraint);
        }
        for i in &mut self.images {
            other(&ids.images, &mut i.id);
            i.box_points.iter_mut().chain(&mut i.box_lines).for_each(entity);
            i.ratio_constraint.iter_mut().for_each(constraint);
        }
        for p in &mut self.patterns {
            other(&ids.patterns, &mut p.id);
            p.seeds.iter_mut().chain(p.instances.iter_mut().flatten()).for_each(entity);
            if let Some(HiddenCopies { instances, parted, exprs, labels, tolerances, glyph_offsets, .. }) = p.hidden.as_deref_mut() {
                instances.iter_mut().flatten().for_each(entity);
                parted.renumber(&ids.curves);
                rekey(exprs, constraint);
                rekey(labels, constraint);
                rekey(tolerances, constraint);
                rekey_glyphs(glyph_offsets, &ids.curves);
            }
        }
    }
}

impl SketchData {
    /// Takes away what refers to a curve or a dimension that isn't there ([`noshape_sketch::Sketch::drop_loose_ends`]).
    pub fn drop_loose_ends(&mut self) {
        self.sketch.drop_loose_ends();
        let sketch = &self.sketch;
        let entity = |id: &u32| sketch.entity(EntityId(*id)).is_some();
        let constraint = |id: &u32| sketch.constraint(ConstraintId(*id)).is_some();
        self.dimension_exprs.retain(|id, _| constraint(id));
        self.dimension_labels.retain(|id, _| constraint(id));
        self.dimension_tolerances.retain(|id, _| constraint(id));
        self.external_refs.retain(|id, _| entity(id));
        self.use_ends.retain(|id, _| entity(id));
        self.texts.retain(|t| t.corners.iter().all(entity));
        self.images.retain(|i| i.box_points.iter().all(entity));
        self.intersections.iter_mut().for_each(|l| l.entities.retain(entity));
        self.intersections.retain(|l| !l.entities.is_empty());
    }
}

fn rekey<T>(map: &mut BTreeMap<u32, T>, key: impl Fn(&mut u32)) {
    *map = std::mem::take(map)
        .into_iter()
        .map(|(mut k, v)| {
            key(&mut k);
            (k, v)
        })
        .collect();
}

/// Keys of the form `"<constraint>:<entity>"`.
fn rekey_glyphs(map: &mut BTreeMap<String, [f64; 2]>, ids: &NewSketchIds) {
    let now = |key: String| {
        let of = key.split_once(':').and_then(|(c, e)| Some((c.parse().ok()?, e.parse().ok()?)));
        of.map_or(key, |(c, e)| format!("{}:{}", ids.constraint(ConstraintId(c)).0, ids.entity(EntityId(e)).0))
    };
    *map = std::mem::take(map).into_iter().map(|(k, v)| (now(k), v)).collect();
}

/// The curves with other ids, by their sketch.
pub type NewCurves = HashMap<FeatureId, HashMap<u32, u32>>;

/// Every reference in `v` to one of `curves`, by itself or within the name of a face, an edge or a vertex, takes its new
/// id; whether there was one.
pub fn rename_curves(v: &mut Value, curves: &NewCurves) -> bool {
    match v {
        Value::Array(list) => list.iter_mut().fold(false, |any, v| rename_curves(v, curves) | any),
        Value::Object(fields) => {
            let is_name = fields.len() == 1 && ["Face", "Split", "Edge", "Vertex", "Wire", "Boundary", "Nodes"].iter().any(|k| fields.contains_key(*k));
            if let Some(name) = is_name.then(|| serde_json::from_value::<TopoName>(Value::Object(fields.clone())).ok()).flatten() {
                let now = renamed_name(&name, curves).and_then(|n| serde_json::to_value(n).ok());
                return now.is_some_and(|now| {
                    *v = now;
                    true
                });
            }
            let mut any = false;
            if let Some(ids) = fields.get("sketch").and_then(Value::as_u64).and_then(|s| curves.get(&FeatureId(s))) {
                if let Some(now) = fields.get("entity").and_then(Value::as_u64).and_then(|e| ids.get(&(e as u32))) {
                    fields.insert("entity".into(), (*now).into());
                    any = true;
                }
                for key in ["key", "region"] {
                    let Some(of) = fields.get(key).and_then(|k| serde_json::from_value::<Vec<u32>>(k.clone()).ok()) else { continue };
                    let now = region_key(&of, ids);
                    any |= now != of;
                    fields.insert(key.into(), now.into());
                }
            }
            fields.values_mut().fold(any, |any, v| rename_curves(v, curves) | any)
        }
        _ => false,
    }
}

/// Every part in `v` that has another id in `moved` takes it, but for what features note of the parts they make; whether
/// there was one.
pub fn rename_parts(v: &mut Value, moved: &BTreeMap<BodyId, BodyId>) -> bool {
    match v {
        Value::Array(list) => list.iter_mut().fold(false, |any, v| rename_parts(v, moved) | any),
        Value::Object(fields) => {
            let number = |k: &str| fields.get(k).and_then(Value::as_u64);
            if let (2, Some(feature), Some(index)) = (fields.len(), number("feature"), number("index")) {
                let now = moved.get(&BodyId { feature: FeatureId(feature), index: index as u32 });
                return now.is_some_and(|now| fields.insert("index".into(), now.index.into()).is_some());
            }
            // (These have a feature and an index too.)
            let others = ["part_numbers", "MateConnector", "ConstructionPlane"];
            fields.iter_mut().filter(|(k, _)| !others.contains(&k.as_str())).fold(false, |any, (_, v)| rename_parts(v, moved) | any)
        }
        _ => false,
    }
}

/// A region's key `[ordinal, (entity << 1) | forward, ...]`, its curves in the order of their ids.
fn region_key(key: &[u32], ids: &HashMap<u32, u32>) -> Vec<u32> {
    let mut now: Vec<u32> = key.iter().enumerate().map(|(k, x)| if k == 0 { *x } else { ids.get(&(x >> 1)).map_or(*x, |e| e << 1 | x & 1) }).collect();
    now[1.min(key.len())..].sort_unstable();
    now
}

/// [`rename_curves`] of one name; None: it names none of them.
pub fn renamed_name(n: &TopoName, curves: &NewCurves) -> Option<TopoName> {
    n.renamed_throughout(&|n| renamed(n, curves))
}

fn renamed(n: &TopoName, curves: &NewCurves) -> Option<Arc<TopoName>> {
    let source = |s: &Source| match s {
        Source::Sketch { sketch, entity, segment } => Some(Source::Sketch { sketch: *sketch, entity: *curves.get(sketch)?.get(entity)?, segment: *segment }),
        Source::Region { sketch, key } => {
            let now = region_key(key, curves.get(sketch)?);
            (now != *key).then_some(Source::Region { sketch: *sketch, key: now })
        }
        Source::Topo(_) | Source::Index(_) => None,
    };
    Some(Arc::new(match n {
        TopoName::Face { feature, role } => {
            let role = match role {
                Role::Side(s) => Role::Side(source(s)?),
                Role::CapStart(Some(s)) => Role::CapStart(Some(source(s)?)),
                Role::CapEnd(Some(s)) => Role::CapEnd(Some(source(s)?)),
                Role::Profile(s) => Role::Profile(source(s)?),
                _ => return None,
            };
            TopoName::Face { feature: *feature, role }
        }
        TopoName::Wire { feature, source: s } => TopoName::Wire { feature: *feature, source: source(s)? },
        _ => return None,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reference::Reference;
    use noshape_sketch::DVec2;

    const SKETCH: FeatureId = FeatureId(7);
    const MAIN: u64 = 1;
    const B1: u64 = 2;
    const B2: u64 = 3;

    fn with_circle(s: &SketchData, x: f64) -> SketchData {
        let mut s = s.clone();
        s.sketch.add_circle(DVec2::new(x, 0.0), 1.0);
        s
    }

    /// Where the circles are, by the circle's id.
    fn circles(s: &SketchData) -> BTreeMap<u32, i32> {
        let centre = |e: &noshape_sketch::Entity| s.sketch.point(e.point_refs()[0]).unwrap().x as i32;
        s.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Circle).map(|e| (e.id.0, centre(e))).collect()
    }

    fn side<'a>(sketch: &'a SketchData, line: &[(u64, Option<&'a SketchData>)]) -> SketchSide<'a> {
        SketchSide { sketch, line: line.to_vec() }
    }

    /// `ours` with what `theirs` drew: as a merge leaves it.
    fn joined(ours: &SketchData, theirs: &SketchData, origins: Origins) -> SketchData {
        let mut out = ours.clone();
        for (id, x) in circles(theirs) {
            if !circles(ours).contains_key(&id) {
                out.sketch.count_on_from((id - 1, 0));
                out.sketch.add_circle(DVec2::new(x.into(), 0.0), 1.0);
            }
        }
        out.origins = origins;
        out
    }

    #[test]
    fn curves_counted_alike_stay_apart_at_every_merge() {
        let base = with_circle(&SketchData::default(), 0.0);
        let (ours, theirs) = (with_circle(&base, 10.0), with_circle(&base, 20.0));
        assert_eq!((circles(&ours), circles(&theirs)), ([(1, 0), (3, 10)].into(), [(1, 0), (3, 20)].into()));
        let (main, b1) = ([(MAIN, None)], [(B1, Some(&base)), (MAIN, None)]);
        let ([of_base, of_theirs], origins) = numbered_alike(Some(&side(&base, &main)), Some(&side(&ours, &main)), &side(&theirs, &b1));
        assert!(of_base.is_empty());
        let mut told = theirs.clone();
        told.renumber(&of_theirs);
        assert_eq!(circles(&told), [(1, 0), (5, 20)].into());
        let merged = joined(&ours, &told, origins);
        assert_eq!(circles(&merged), [(1, 0), (3, 10), (5, 20)].into());

        // B1 draws on and is merged again: what came the first time is known, the new circle is new.
        let again = with_circle(&theirs, 30.0);
        let ([of_base, of_theirs], origins) = numbered_alike(Some(&side(&theirs, &b1)), Some(&side(&merged, &main)), &side(&again, &b1));
        let (mut was, mut told) = (theirs.clone(), again.clone());
        was.renumber(&of_base);
        told.renumber(&of_theirs);
        assert_eq!((circles(&was), circles(&told)), ([(1, 0), (5, 20)].into(), [(1, 0), (5, 20), (7, 30)].into()));
        let twice = joined(&merged, &told, origins);

        // Main into B1: B1's keep their ids, Main's get others there.
        let ([of_base, of_theirs], origins) = numbered_alike(Some(&side(&again, &b1)), Some(&side(&again, &b1)), &side(&twice, &main));
        assert!(of_base.is_empty());
        let mut told = twice.clone();
        told.renumber(&of_theirs);
        assert_eq!(circles(&told), [(1, 0), (3, 20), (5, 30), (9, 10)].into(), "{origins:?}");

        // A branch Main had before the first merge still means Main's circle by its old id.
        let b2 = with_circle(&ours, 40.0);
        let line = [(B2, Some(&ours)), (MAIN, None)];
        let ([of_base, of_theirs], _) = numbered_alike(Some(&side(&ours, &main)), Some(&side(&twice, &main)), &side(&b2, &line));
        assert!(of_base.is_empty());
        let mut told = b2.clone();
        told.renumber(&of_theirs);
        assert_eq!(circles(&told), [(1, 0), (3, 10), (9, 40)].into());

        // B1 as it was before the merges, as Main has it now.
        let mut then = theirs.clone();
        then.renumber(&numbered_as(&side(&twice, &main), &side(&theirs, &b1)));
        assert_eq!(circles(&then), [(1, 0), (5, 20)].into());
        // And with a circle B1 has deleted since, under an id that is another one's by now.
        let gone = with_circle(&with_circle(&theirs, 30.0), 50.0);
        let mut then = gone.clone();
        then.renumber(&numbered_as(&side(&merged, &main), &side(&gone, &b1)));
        assert_eq!(circles(&then), [(1, 0), (5, 20), (7, 50), (9, 30)].into());
    }

    #[test]
    fn a_sketch_only_the_source_has_keeps_its_ids_and_where_they_come_from() {
        let drawn = with_circle(&SketchData::default(), 5.0);
        let b1 = [(B1, None), (MAIN, None)];
        let ([_, ids], origins) = numbered_alike(None, None, &side(&drawn, &b1));
        assert!(ids.is_empty());
        let merged = SketchData { origins, ..drawn.clone() };
        // Both draw on in it.
        let (ours, theirs) = (with_circle(&merged, 10.0), with_circle(&drawn, 20.0));
        let ([of_base, of_theirs], _) = numbered_alike(Some(&side(&drawn, &b1)), Some(&side(&ours, &[(MAIN, None)])), &side(&theirs, &b1));
        assert!(of_base.is_empty());
        assert_eq!(of_theirs.curves.entities, [(2, 4), (3, 5)].into());
    }

    #[test]
    fn references_follow_their_curves() {
        let curves: NewCurves = [(SKETCH, [(4, 40), (9, 90)].into())].into();
        let wall = |feature, entity| Arc::new(TopoName::face(feature, Role::Side(Source::Sketch { sketch: SKETCH, entity, segment: 0 })));
        let region = |key: &[u32]| Reference::SketchRegion { sketch: SKETCH, key: key.to_vec() };
        let (cut, other) = (FeatureId(8), FeatureId(9));
        let copy = |of| Arc::new(TopoName::face(other, Role::Copy { instance: 2, of }));
        let was = vec![
            region(&[0, 8 | 1, 12, 18]),
            Reference::SketchEntity { sketch: SKETCH, entity: 9 },
            Reference::Edge(TopoName::edge(wall(cut, 4), wall(cut, 6), 0)),
            Reference::Face((*copy(wall(cut, 9))).clone()),
            Reference::SketchEntity { sketch: other, entity: 9 },
        ];
        let now = vec![
            region(&[0, 12, 80 | 1, 180]),
            Reference::SketchEntity { sketch: SKETCH, entity: 90 },
            Reference::Edge(TopoName::edge(wall(cut, 40), wall(cut, 6), 0)),
            Reference::Face((*copy(wall(cut, 90))).clone()),
            Reference::SketchEntity { sketch: other, entity: 9 },
        ];
        let mut v = serde_json::to_value(&was).unwrap();
        assert!(rename_curves(&mut v, &curves));
        assert_eq!(serde_json::from_value::<Vec<Reference>>(v.clone()).unwrap(), now);
        assert!(!rename_curves(&mut v, &curves));
    }

    #[test]
    fn parts_take_their_new_ids_and_a_connector_keeps_its_own() {
        let id = |index| BodyId { feature: SKETCH, index };
        let moved = [(id(2), id(3)), (id(3), id(4))].into();
        let refs = |a, b| vec![Reference::Body(id(a)), Reference::Body(id(b)), Reference::MateConnector { feature: SKETCH, index: 2 }];
        let mut v = serde_json::to_value(refs(2, 3)).unwrap();
        assert!(rename_parts(&mut v, &moved));
        assert_eq!(serde_json::from_value::<Vec<Reference>>(v).unwrap(), refs(3, 4));
    }
}
