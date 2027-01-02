//! Which of a feature's parts is which. A part's number comes from what the part is made from, kept with the feature
//! ([`crate::partstudio::Feature::part_numbers`]): with a region, a seed or a copy before it gone, every other part keeps
//! its number, its name, its colour and whatever uses it. A feature that keeps nothing numbers its parts by their place.

use crate::reference::{BodyId, FeatureId, Role, Source, TopoName};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::hash::{Hash, Hasher};

/// One part a feature made.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PartNumber {
    /// Its [`BodyId::index`].
    pub number: u32,
    #[serde(flatten)]
    pub of: MadeFrom,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MadeFrom {
    /// Another part's copy `at` (a pattern's instance counted from its seed, a Derived's location).
    Copy { part: BodyId, at: u32 },
    /// What its faces were swept, offset or built from ([`made_from`]).
    Faces(Vec<u64>),
}

impl PartNumber {
    /// Nothing tells it from the feature's other parts: it goes by its place.
    fn is_counted(&self) -> bool {
        matches!(&self.of, MadeFrom::Faces(faces) if faces.is_empty())
    }

    /// The part it's a copy of under another number.
    pub fn of_moved(&self, moved: &BTreeMap<BodyId, BodyId>) -> PartNumber {
        let of = match &self.of {
            MadeFrom::Copy { part, at } => MadeFrom::Copy { part: moved.get(part).unwrap_or(part).clone(), at: *at },
            faces => faces.clone(),
        };
        PartNumber { number: self.number, of }
    }
}

/// Parts of more faces are told apart by this many of them.
const FACES: usize = 24;
/// The parts that are gone whose numbers a feature still keeps.
const GONE: usize = 256;

/// A hash that is the same in every build: documents keep it.
struct Kept(u64);

impl Hasher for Kept {
    fn write(&mut self, bytes: &[u8]) {
        for c in bytes.chunks(8) {
            let mut b = [0; 8];
            b[..c.len()].copy_from_slice(c);
            self.write_u64(u64::from_le_bytes(b));
        }
    }

    fn write_u64(&mut self, v: u64) {
        let h = (self.0 ^ v).wrapping_add(0x9E37_79B9_7F4A_7C15);
        let h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        self.0 = h ^ (h >> 31);
    }

    fn finish(&self) -> u64 {
        self.0
    }
}

fn hash(of: impl Hash) -> u32 {
    let mut h = Kept(0);
    of.hash(&mut h);
    (h.finish() >> 32) as u32
}

/// The origin of a face swept from a sketch curve.
fn curve(sketch: FeatureId, entity: u32) -> u32 {
    hash((3u8, sketch, entity)).max(1)
}

/// What a part of these faces is made from, as `feature` made it: each face's origin in the high half (a sketch curve
/// whole, zero for the faces of the region itself) and the face's own name in the low half. Faces the feature only counts
/// (a Rib's) say nothing: parts of those alone go by their places.
pub fn made_from<'a>(feature: FeatureId, faces: impl Iterator<Item = &'a TopoName>) -> MadeFrom {
    let mut all: Vec<u64> = faces
        .filter_map(|name| {
            let uncut = name.before_splits(name.splits().count());
            if matches!(uncut, TopoName::Face { feature: f, role: Role::New(_) } if *f == feature) {
                return None;
            }
            // (Its own faces without its id: a pattern runs it again under another.)
            let own = |n: &TopoName| match n {
                TopoName::Face { feature: f, role } if *f == feature => hash((1u8, role)),
                n => hash((2u8, n)),
            };
            let origin = match uncut {
                TopoName::Face { role: Role::Side(Source::Sketch { sketch, entity, .. }), .. } => curve(*sketch, *entity),
                TopoName::Face { role: Role::CapStart(Some(Source::Region { .. })) | Role::CapEnd(Some(Source::Region { .. })) | Role::Profile(Source::Region { .. }), .. } => 0,
                n => own(n).max(1),
            };
            Some(u64::from(origin) << 32 | u64::from(own(name)))
        })
        .collect();
    all.sort_unstable();
    all.dedup();
    all.truncate(FACES);
    MadeFrom::Faces(all)
}

/// How much two parts are made from the same: shared origins of all, then shared faces. None where too little is.
fn likeness(a: &[u64], b: &[u64]) -> Option<(usize, usize)> {
    let origins = |p: &[u64]| -> HashSet<u32> { p.iter().map(|x| (x >> 32) as u32).filter(|o| *o != 0).collect() };
    let (oa, ob) = (origins(a), origins(b));
    let shared = oa.intersection(&ob).count();
    // (Two regions side by side share one curve of three or four; a region drawn anew in part, or cut in two, half.)
    (3 * shared > oa.len().min(ob.len())).then(|| (1000 * shared / (oa.len() + ob.len() - shared), a.iter().filter(|x| b.contains(x)).count()))
}

/// The numbers of the parts `made`, whose own are by place, where the feature keeps `kept`.
pub fn numbers(made: &[PartNumber], kept: &[PartNumber]) -> Vec<u32> {
    numbers_of(made, kept, true)
}

/// [`numbers`] where a part that is made from nothing it was made from is another one, also if it's the only one.
pub fn numbers_apart(made: &[PartNumber], kept: &[PartNumber]) -> Vec<u32> {
    numbers_of(made, kept, false)
}

fn numbers_of(made: &[PartNumber], kept: &[PartNumber], drawn_anew: bool) -> Vec<u32> {
    if kept.is_empty() {
        return made.iter().map(|m| m.number).collect();
    }
    if made.len() <= kept.len() && made.iter().zip(kept).all(|(m, k)| m.of == k.of && (!m.is_counted() || m.number == k.number)) {
        return kept[..made.len()].iter().map(|k| k.number).collect();
    }
    let same = same_parts(made, kept);
    let mut free = vec![true; kept.len()];
    same.iter().flatten().for_each(|k| free[*k] = false);
    let mut found: Vec<Option<u32>> = same.iter().map(|k| k.map(|k| kept[k].number)).collect();
    // (Counted now, or when it was noted: a Sweep given a twist, or rid of it.)
    for m in (0..made.len()).filter(|m| found[*m].is_none()).collect::<Vec<_>>() {
        let counted = made[m].is_counted();
        let by_number = (0..kept.len()).find(|&k| free[k] && kept[k].number == made[m].number && kept[k].is_counted());
        let by_order = counted && m < kept.len() && free[m] && !kept[m].is_counted();
        if let Some(k) = by_number.or(by_order.then_some(m)) {
            free[k] = false;
            found[m] = Some(kept[k].number);
        } else if counted && kept.iter().all(|k| k.number != made[m].number) {
            found[m] = Some(made[m].number);
        }
    }
    // The only part it ever made is the one it makes, drawn anew.
    if let ([m], [k], [None]) = (made, kept, &found[..])
        && let (MadeFrom::Faces(_), MadeFrom::Faces(_)) = (&m.of, &k.of)
        && drawn_anew
    {
        found[0] = Some(k.number);
    }
    let mut taken: HashSet<u32> = kept.iter().map(|k| k.number).collect();
    let new = |of: &MadeFrom, taken: &mut HashSet<u32>| {
        // (Above the places and the numbers of a cut's pieces, below the marks of shown copies.)
        let number = (0u32..).map(|again| hash((of, again)) & 0x3FFF_FFFF | 0x4000_0000).find(|n| !taken.contains(n)).unwrap_or(0);
        taken.insert(number);
        number
    };
    made.iter().zip(found).map(|(m, found)| found.unwrap_or_else(|| new(&m.of, &mut taken))).collect()
}

/// Which of `kept` each of `made` is, by what they are made from.
fn same_parts(made: &[PartNumber], kept: &[PartNumber]) -> Vec<Option<usize>> {
    let mut found: Vec<Option<usize>> = vec![None; made.len()];
    let mut free = vec![true; kept.len()];
    let mut same: HashMap<&MadeFrom, VecDeque<usize>> = HashMap::new();
    for (k, kept) in kept.iter().enumerate() {
        same.entry(&kept.of).or_default().push_back(k);
    }
    for (m, found) in made.iter().zip(&mut found).filter(|(m, _)| !m.is_counted()) {
        if let Some(k) = same.get_mut(&m.of).and_then(VecDeque::pop_front) {
            free[k] = false;
            *found = Some(k);
        }
    }
    let mut pairs = Vec::new();
    for (k, kept) in kept.iter().enumerate().filter(|(k, _)| free[*k]) {
        for (m, made) in made.iter().enumerate().filter(|(m, _)| found[*m].is_none()) {
            if let (MadeFrom::Faces(a), MadeFrom::Faces(b)) = (&kept.of, &made.of)
                && let Some(like) = likeness(a, b)
            {
                pairs.push((std::cmp::Reverse(like), k, m));
            }
        }
    }
    pairs.sort_unstable();
    for (_, k, m) in pairs {
        if free[k] && found[m].is_none() {
            free[k] = false;
            found[m] = Some(k);
        }
    }
    found
}

/// What parts are made from, once the curves and faces are called otherwise.
#[derive(Default)]
pub struct Renamed(HashMap<u32, u32>);

impl Renamed {
    pub fn curve(&mut self, sketch: FeatureId, was: u32, now: u32) {
        self.0.insert(curve(sketch, was), curve(sketch, now));
    }

    /// A face of a part `feature` makes, whole and split.
    pub fn face(&mut self, feature: FeatureId, was: &TopoName, now: &TopoName) {
        for k in 0..=was.splits().count() {
            let of = |n: &TopoName| made_from(feature, std::iter::once(n.before_splits(k)));
            if let (MadeFrom::Faces(was), MadeFrom::Faces(now)) = (of(was), of(now))
                && let ([was], [now]) = (&was[..], &now[..])
            {
                self.0.insert((was >> 32) as u32, (now >> 32) as u32);
                self.0.insert(*was as u32, *now as u32);
            }
        }
    }

    fn of(&self, of: &MadeFrom, moved: &BTreeMap<BodyId, BodyId>) -> MadeFrom {
        let half = |h: u64| u64::from(self.0.get(&(h as u32)).copied().unwrap_or(h as u32));
        match of {
            MadeFrom::Copy { part, at } => MadeFrom::Copy { part: moved.get(part).unwrap_or(part).clone(), at: *at },
            MadeFrom::Faces(faces) => {
                let mut now: Vec<u64> = faces.iter().map(|f| half(f >> 32) << 32 | half(*f)).collect();
                now.sort_unstable();
                MadeFrom::Faces(now)
            }
        }
    }
}

/// The places among `now` of the parts `was`, which a feature made before the names `renamed` and the parts `moved`: a
/// sketch's regions come in the order of its curves' ids, so its parts can change places.
pub fn places_now(was: &[PartNumber], now: &[PartNumber], renamed: &Renamed, moved: &BTreeMap<BodyId, BodyId>) -> Vec<usize> {
    let was: Vec<PartNumber> = was.iter().map(|w| PartNumber { number: w.number, of: renamed.of(&w.of, moved) }).collect();
    let mut places: Vec<Option<usize>> = vec![None; was.len()];
    let mut left = Vec::new();
    for (place, w) in same_parts(now, &was).into_iter().enumerate() {
        match w {
            Some(w) => places[w] = Some(place),
            None => left.push(place),
        }
    }
    let mut left = left.into_iter();
    places.into_iter().enumerate().map(|(w, place)| place.or_else(|| left.next()).unwrap_or(w)).collect()
}

/// What the feature keeps from now on: the parts it makes, and the numbers of those that are gone for when they return.
pub fn keep(made: &[PartNumber], kept: &[PartNumber]) -> Vec<PartNumber> {
    let now: Vec<PartNumber> = numbers(made, kept).into_iter().zip(made).map(|(number, m)| PartNumber { number, of: m.of.clone() }).collect();
    let gone = kept.iter().filter(|k| now.iter().all(|n| n.number != k.number)).take(GONE);
    let gone: Vec<PartNumber> = gone.cloned().collect();
    now.into_iter().chain(gone).collect()
}

/// What a feature keeps after a merge of `ours` and `theirs`, both gone on from `base`: every number either side gave, for
/// the part of the side that changed it since (`theirs`, if both did and it's theirs that wins).
pub fn merged(base: &[PartNumber], ours: &[PartNumber], theirs: &[PartNumber], theirs_wins: bool) -> Vec<PartNumber> {
    let (first, second) = if theirs_wins { (theirs, ours) } else { (ours, theirs) };
    let by_number = |list: &[PartNumber]| -> HashMap<u32, usize> { list.iter().enumerate().map(|(i, n)| (n.number, i)).collect() };
    let (in_base, in_first, in_second) = (by_number(base), by_number(first), by_number(second));
    let of_first = first.iter().map(|f| {
        let unchanged = in_base.get(&f.number).is_some_and(|&b| base[b] == *f);
        in_second.get(&f.number).filter(|_| unchanged).map_or(f, |&s| &second[s]).clone()
    });
    of_first.chain(second.iter().filter(|s| !in_first.contains_key(&s.number)).cloned()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    const SKETCH: FeatureId = FeatureId(3);
    const EXTRUDE: FeatureId = FeatureId(5);

    /// A part swept from a region with these curves (each a segment of an entity), numbered by its place.
    fn part(place: u32, curves: &[(u32, u16)]) -> PartNumber {
        let side = |(entity, segment): &(u32, u16)| TopoName::face(EXTRUDE, Role::Side(Source::Sketch { sketch: SKETCH, entity: *entity, segment: *segment }));
        let region = || Some(Source::Region { sketch: SKETCH, key: curves.iter().map(|c| c.0).collect() });
        let caps = [TopoName::face(EXTRUDE, Role::CapStart(region())), TopoName::face(EXTRUDE, Role::CapEnd(region()))];
        let faces: Vec<TopoName> = curves.iter().map(side).chain(caps).collect();
        PartNumber { number: 64 * place, of: made_from(EXTRUDE, faces.iter()) }
    }

    fn boxed(place: u32, first: u32) -> PartNumber {
        part(place, &[(first, 0), (first + 1, 0), (first + 2, 0), (first + 3, 0)])
    }

    #[test]
    fn a_part_keeps_its_number_when_one_before_it_goes() {
        let kept = keep(&[boxed(0, 10), boxed(1, 20), boxed(2, 30)], &[]);
        assert_eq!(kept.iter().map(|k| k.number).collect::<Vec<_>>(), [0, 64, 128]);
        let now = [boxed(0, 20), boxed(1, 30)];
        assert_eq!(numbers(&now, &kept), [64, 128]);
        // The one that went has its own number again, whatever its place.
        let kept = keep(&now, &kept);
        assert_eq!(numbers(&[boxed(0, 20), boxed(1, 10), boxed(2, 30)], &kept), [64, 0, 128]);
        // Nothing takes the number of a part that is gone.
        let other = numbers(&[boxed(0, 50), boxed(1, 30)], &kept);
        assert_eq!(other[1], 128);
        assert!(other[0] >= 0x4000_0000, "{other:?}");
    }

    #[test]
    fn a_region_drawn_anew_in_part_is_the_same_one() {
        let kept = keep(&[boxed(0, 10), boxed(1, 20)], &[]);
        // Two of the second's four lines are new; the first is gone.
        let now = part(0, &[(20, 0), (21, 0), (40, 0), (41, 0)]);
        assert_eq!(numbers(&[now], &kept), [64]);
        // One that only shares a side with it is another.
        let beside = part(0, &[(20, 0), (40, 0), (41, 0), (42, 0)]);
        assert!(numbers(&[beside], &kept)[0] >= 0x4000_0000);
        // A region cut in two: the first half keeps the number, the other has its own.
        let halves = [boxed(0, 10), part(1, &[(20, 0), (21, 0), (23, 1), (50, 0)]), part(2, &[(20, 1), (22, 0), (23, 0), (50, 0)])];
        let found = numbers(&halves, &kept);
        assert_eq!(found[..2], [0, 64]);
        assert!(found[2] >= 0x4000_0000);
    }

    #[test]
    fn the_only_part_stays_the_one_it_is() {
        let kept = keep(&[boxed(0, 10)], &[]);
        assert_eq!(numbers(&[boxed(0, 90)], &kept), [0]);
        let two = numbers(&[boxed(0, 90), boxed(1, 10)], &kept);
        assert_eq!(two[1], 0);
        assert!(two[0] >= 0x4000_0000);
    }

    #[test]
    fn a_copy_is_known_by_its_seed_and_its_own_number() {
        let copy = |place: u32, seed: u64, at: u32| PartNumber { number: place, of: MadeFrom::Copy { part: BodyId { feature: FeatureId(seed), index: 0 }, at } };
        let kept = keep(&[copy(0, 1, 1), copy(1, 2, 1), copy(2, 1, 2), copy(3, 2, 2)], &[]);
        assert_eq!(numbers(&[copy(0, 2, 1), copy(1, 2, 2)], &kept), [1, 3]);
        let other = numbers(&[copy(0, 7, 1)], &kept);
        assert!(other[0] >= 0x4000_0000);
        // (Neither does the only copy take another seed's number.)
        assert!(numbers(&[copy(0, 7, 1)], &kept[..1])[0] >= 0x4000_0000);
        assert_ne!(numbers(&[copy(0, 7, 1)], &kept), numbers(&[copy(0, 7, 2)], &kept));
    }

    /// Two regions whose curves take each other's ids, a third whose curves go behind them: each part is still found, and
    /// its copy by the id it has now.
    #[test]
    fn parts_are_found_again_when_their_curves_have_other_ids() {
        let was = [boxed(0, 10), boxed(1, 20), boxed(2, 30)];
        let ids = |e: u32| if e < 20 { e + 40 } else { e - 10 };
        let mut renamed = Renamed::default();
        (10..40).for_each(|e| renamed.curve(SKETCH, e, ids(e)));
        let now = [boxed(0, 10), boxed(1, 20), boxed(2, 50)];
        assert_eq!(places_now(&was, &now, &renamed, &BTreeMap::new()), [2, 0, 1]);
        assert_eq!(places_now(&was, &was, &Renamed::default(), &BTreeMap::new()), [0, 1, 2]);

        let id = |index| BodyId { feature: EXTRUDE, index };
        let copy = |index, at| PartNumber { number: 0, of: MadeFrom::Copy { part: id(index), at } };
        let moved = BTreeMap::from([(id(0), id(7)), (id(64), id(0))]);
        assert_eq!(places_now(&[copy(0, 1), copy(64, 1)], &[copy(0, 1), copy(7, 1)], &Renamed::default(), &moved), [1, 0]);
    }

    /// A Rib's faces are only counted: one that meets a face less now never takes the number of the one beside it.
    #[test]
    fn parts_whose_faces_are_only_counted_go_by_place() {
        let rib = |place: u32, faces: u32| {
            let names: Vec<TopoName> = (0..faces).map(|i| TopoName::face(EXTRUDE, Role::New(i))).collect();
            PartNumber { number: 64 * place, of: made_from(EXTRUDE, names.iter()) }
        };
        let kept = keep(&[rib(0, 6), rib(1, 5), rib(2, 6)], &[]);
        assert_eq!(numbers(&[rib(0, 5), rib(1, 5), rib(2, 7)], &kept), [0, 64, 128]);
        assert_eq!(numbers(&[rib(0, 5), rib(1, 6)], &kept), [0, 64]);
        // The first merged into the part beside it, then not any more; one more at the end.
        let two = keep(&[rib(1, 5), rib(2, 6)], &[]);
        assert_eq!(numbers(&[rib(1, 5), rib(2, 6)], &two), [64, 128]);
        assert_eq!(numbers(&[rib(0, 6), rib(1, 5), rib(2, 6), rib(3, 6)], &two), [0, 64, 128, 192]);
        assert_eq!(numbers(&[rib(2, 6)], &two), [128]);
        // Told apart once, counted now, and the other way round.
        let told = keep(&[boxed(0, 20), boxed(1, 30)], &keep(&[boxed(0, 10), boxed(1, 20), boxed(2, 30)], &[]));
        assert_eq!(numbers(&[rib(0, 6), rib(1, 6)], &told), [64, 128]);
        assert_eq!(numbers(&[boxed(0, 20), boxed(1, 30)], &keep(&[rib(0, 6), rib(1, 6)], &[])), [0, 64]);
    }

    /// Both sides of a merge went on numbering the same feature's parts.
    #[test]
    fn a_merge_keeps_the_numbers_of_both_sides() {
        let base = keep(&[boxed(0, 10), boxed(1, 20)], &[]);
        // Ours has one more part; theirs draws the second anew, half by half, and has another one more.
        let ours = keep(&[boxed(0, 10), boxed(1, 20), boxed(2, 30)], &base);
        let half = part(1, &[(20, 0), (21, 0), (40, 0), (41, 0)]);
        let anew = boxed(1, 40);
        let theirs = keep(&[boxed(0, 10), anew.clone(), boxed(2, 50)], &keep(&[boxed(0, 10), half], &base));
        assert_eq!((ours[1].number, theirs[1].number), (64, 64));
        assert_ne!(ours[2].number, theirs[2].number);
        for theirs_wins in [false, true] {
            let both = merged(&base, &ours, &theirs, theirs_wins);
            let found = numbers(&[boxed(0, 10), anew.clone(), boxed(2, 50), boxed(3, 30)], &both);
            assert_eq!(found, [0, 64, theirs[2].number, ours[2].number], "{theirs_wins}");
        }
    }

    /// Documents hold these hashes: a build that makes others would lose every kept number.
    #[test]
    fn the_hashes_documents_hold_stay_the_same() {
        let seed = Arc::new(TopoName::face(FeatureId(7), Role::New(4)));
        let faces = [
            TopoName::face(EXTRUDE, Role::Side(Source::Sketch { sketch: SKETCH, entity: 11, segment: 2 })),
            TopoName::face(EXTRUDE, Role::CapEnd(Some(Source::Region { sketch: SKETCH, key: vec![11, 12] }))),
            TopoName::face(EXTRUDE, Role::Offset(seed.clone())),
            TopoName::Split { parent: seed, by: FeatureId(9), ordinal: 1 },
        ];
        let MadeFrom::Faces(found) = made_from(EXTRUDE, faces.iter()) else { panic!("no faces") };
        assert_eq!(found, [3410693037u64, 1608293723670055808, 3409996799830479104, 5571452326655411807]);
        let text = serde_json::to_string(&PartNumber { number: 64, of: MadeFrom::Copy { part: BodyId { feature: FeatureId(7), index: 3 }, at: 2 } }).unwrap();
        assert_eq!(text, r#"{"number":64,"Copy":{"part":{"feature":7,"index":3},"at":2}}"#);
    }
}
