//! Update… of an imported file: which part of the new file is which of the old one, and each of its faces. Only what fits
//! one old and one new part is taken for the same; the rest is new, or gone.

use super::importing::file_bodies;
use crate::features::importing::{FaceNumbers, ImportNumbers, PartNumber};
use crate::params::ParamValues;
use crate::regen::context::{face_key, same_surfaces};
use glam::DVec3;
use noshape_kernel as k;
use noshape_kernel::ShapeType;
use rayon::prelude::*;
use std::collections::BTreeSet;

/// Two places that are one (a file's coordinates are rounded).
const SAME: f64 = 1e-6;
/// The part numbers whose bodies' ids (64 apiece) are an Import's composite parts' (30,000 and on, 40,000).
const COMPOSITES: std::ops::Range<u32> = 468..626;

/// The numbers of an Import with the parameters `new` whose parts and faces were `old`'s before. None: by their place.
pub fn numbers_after_update(old: &ParamValues, new: &ParamValues) -> Option<ImportNumbers> {
    let (was, is) = (file_bodies(old).ok()?, file_bodies(new).ok()?);
    let (was, is) = (was.in_order(), is.in_order());
    let same = who_is_who(&parts_of(&was), &parts_of(&is));
    let faces = |l: &[(&k::Shape, Option<&str>, Option<usize>)]| -> Vec<u32> { l.iter().map(|b| b.0.count(ShapeType::Face) as u32).collect() };
    let meshes = |l: &[(&k::Shape, Option<&str>, Option<usize>)]| l.iter().filter_map(|b| b.2).max().map_or(0, |m| m + 1);
    let had = ImportNumbers::of(old);
    let before = had.clone().unwrap_or_else(|| ImportNumbers::by_place(&faces(&was), meshes(&was)));
    let mut next = before.next;
    let mut take = |kind: usize, n: u32| {
        if kind == 0 && COMPOSITES.contains(&next[0]) {
            next[0] = COMPOSITES.end;
        }
        next[kind] += n;
        next[kind] - n
    };
    let kept: Vec<Option<Vec<Option<usize>>>> = is.par_iter().zip(&same).map(|(b, o)| o.map(|o| same_faces(was[o].0, b.0))).collect();
    let mut numbers = ImportNumbers { meshes: vec![u32::MAX; meshes(&is)], ..Default::default() };
    for (i, (shape, _, mesh)) in is.iter().enumerate() {
        let count = shape.count(ShapeType::Face) as u32;
        let (number, faces) = match (same[i], &kept[i]) {
            (Some(o), Some(kept)) => {
                let own = before.part(o);
                let in_place = kept.len() == was[o].0.count(ShapeType::Face) && kept.iter().enumerate().all(|(f, o)| *o == Some(f));
                let faces = if in_place { own.faces.clone() } else { FaceNumbers::Each(kept.iter().map(|o| o.map_or_else(|| take(1, 1), |o| own.face(o as u32))).collect()) };
                (own.number, faces)
            }
            _ => (take(0, 1), FaceNumbers::From(take(1, count))),
        };
        numbers.parts.push(PartNumber { number, faces });
        if let (Some(m), Some(was_in)) = (*mesh, same[i].and_then(|o| was[o].2)) {
            let number = before.mesh(was_in);
            if numbers.meshes[m] == u32::MAX && !numbers.meshes.contains(&number) {
                numbers.meshes[m] = number;
            }
        }
    }
    for m in numbers.meshes.iter_mut().filter(|m| **m == u32::MAX) {
        *m = take(2, 1);
    }
    numbers.next = next;
    (had.is_some() || numbers != ImportNumbers::by_place(&faces(&is), meshes(&is))).then_some(numbers)
}

/// Whether Imports with these parameters hold the same parts: names, shapes and places, in any order.
pub fn same_parts(a: &ParamValues, b: &ParamValues) -> bool {
    let (Ok(a), Ok(b)) = (file_bodies(a), file_bodies(b)) else { return false };
    let (a, mut b) = (parts_of(&a.in_order()), parts_of(&b.in_order()));
    a.len() == b.len() && a.iter().all(|p| b.iter().position(|q| p.name == q.name && p.is_same(q)).map(|i| b.swap_remove(i)).is_some())
}

fn parts_of(bodies: &[(&k::Shape, Option<&str>, Option<usize>)]) -> Vec<Part> {
    bodies.par_iter().map(|(s, name, _)| Part::of(s, *name)).collect()
}

/// What tells a file's part from the others.
#[derive(Clone, Debug)]
struct Part {
    name: Option<String>,
    /// Its solids, faces and edges.
    counts: [usize; 3],
    /// Its box and its centre.
    place: [DVec3; 3],
    volume: f64,
}

impl Part {
    fn of(s: &k::Shape, name: Option<&str>) -> Self {
        let b = s.bounding_box(false).ok().map_or([DVec3::ZERO; 2], |b| [b.min, b.max]);
        let solid = (s.count(ShapeType::Solid) > 0).then(|| k::volume_properties(s).ok()).flatten();
        let (volume, centre) = solid.map_or((0.0, (b[0] + b[1]) / 2.0), |p| (p.mass, p.center));
        Part { name: name.map(str::to_string), counts: [ShapeType::Solid, ShapeType::Face, ShapeType::Edge].map(|t| s.count(t)), place: [b[0], b[1], centre], volume }
    }

    /// The same shape in the same place.
    fn is_same(&self, o: &Part) -> bool {
        self.counts == o.counts && self.place.iter().zip(&o.place).all(|(a, b)| a.distance(*b) < SAME) && (self.volume - o.volume).abs() <= 1e-6 * self.volume.abs().max(1e-12)
    }
}

/// For each new part, the old one it is. A file's only part is the other's only part, whatever became of it; else:
/// 1. the same name, shape and place;
/// 2. the same shape in the same place: renamed, or the file numbers its parts again;
/// 3. the same name, one of a kind in both files: a part that was changed. Not when 2 found a name that went from one part
///    to another: then names say nothing in this file.
fn who_is_who(old: &[Part], new: &[Part]) -> Vec<Option<usize>> {
    if let ([_], [_]) = (old, new) {
        return vec![Some(0)];
    }
    let mut of: Vec<Option<usize>> = vec![None; new.len()];
    let mut free: BTreeSet<usize> = (0..old.len()).collect();
    let mut pair = |of: &mut Vec<Option<usize>>, fits: &dyn Fn(&Part, &Part) -> bool| {
        let mut found = Vec::new();
        for n in (0..new.len()).filter(|n| of[*n].is_none()) {
            let olds: Vec<usize> = free.iter().copied().filter(|o| fits(&old[*o], &new[n])).collect();
            let news: Vec<usize> = (0..new.len()).filter(|m| of[*m].is_none() && olds.first().is_some_and(|o| fits(&old[*o], &new[*m]))).collect();
            // (Parts that can't be told apart at all: one is as good as the other, when there are as many.)
            if olds.len() == news.len() && let Some(i) = news.iter().position(|m| *m == n) {
                found.push((n, olds[i]));
            }
        }
        for (n, o) in &found {
            of[*n] = Some(*o);
            free.remove(o);
        }
        found
    };
    pair(&mut of, &|o, n| o.name == n.name && o.is_same(n));
    let renamed = pair(&mut of, &|o, n| o.is_same(n));
    let named = |l: &[Part], name: &Option<String>| l.iter().filter(|p| p.name == *name).count();
    if renamed.iter().any(|(n, o)| old[*o].name != new[*n].name && new[*n].name.is_some() && named(old, &new[*n].name) > 0) {
        return of;
    }
    pair(&mut of, &|o, n| o.name.is_some() && o.name == n.name && named(old, &o.name) == 1 && named(new, &o.name) == 1);
    of
}

/// For each face of `new`, in the order of their numbers, the one of `old` it is (the same part, perhaps changed or moved):
/// 1. the same surface, the same size and place;
/// 2. the only one on its surface in both;
/// 3. the only one left between the same faces.
fn same_faces(old: &k::Shape, new: &k::Shape) -> Vec<Option<usize>> {
    let (old, new) = (Faces::of(old), Faces::of(new));
    let n = new.faces.len();
    // The same part, or only moved: its faces in the order they had, all of them.
    let d = new.centre - old.centre;
    let in_place = |i: usize| (DVec3::from_slice(&old.keys[i][..3]) + d).distance(DVec3::from_slice(&new.keys[i][..3])) < SAME && (old.keys[i][3] - new.keys[i][3]).abs() < SAME;
    if old.faces.len() == n && (old.volume - new.volume).abs() <= 1e-6 * old.volume.abs().max(1e-12) && (0..n).all(in_place) {
        return (0..n).map(Some).collect();
    }
    let mut of: Vec<Option<usize>> = vec![None; n];
    let one = |l: Vec<usize>| if let [x] = l[..] { Some(x) } else { None };
    let on = |o: usize, m: usize| matches!((&old.faces[o], &new.faces[m]), (Some(a), Some(b)) if same_surfaces(a, b));
    let fits = |o: usize, m: usize| (0..4).all(|c| (old.keys[o][c] - new.keys[m][c]).abs() < SAME) && on(o, m);
    let alone = |o: usize, m: usize| old.is_analytic(o) && on(o, m);
    for rule in [&fits as &dyn Fn(usize, usize) -> bool, &alone] {
        let (free, used) = (of.clone(), of.iter().flatten().copied().collect::<BTreeSet<_>>());
        for m in (0..n).filter(|m| free[*m].is_none()) {
            // (Of all faces, not only those left: one of several on a plane is none for sure.)
            let Some(o) = one((0..old.faces.len()).filter(|o| rule(*o, m)).collect()) else { continue };
            if !used.contains(&o) && one((0..n).filter(|x| rule(o, *x)).collect()).is_some() {
                of[m] = Some(o);
            }
        }
    }
    loop {
        let used: BTreeSet<usize> = of.iter().flatten().copied().collect();
        // A face by its neighbours, all of them known.
        let round_new = |m: usize| new.beside[m].iter().map(|x| of[*x]).collect::<Option<BTreeSet<usize>>>().filter(|s| !s.is_empty());
        let round_old = |o: usize| Some(old.beside[o].clone()).filter(|s| s.iter().all(|x| used.contains(x)));
        let left_old: Vec<(usize, BTreeSet<usize>)> = (0..old.faces.len()).filter(|o| !used.contains(o)).filter_map(|o| Some((o, round_old(o)?))).collect();
        let left_new: Vec<(usize, BTreeSet<usize>)> = (0..n).filter(|m| of[*m].is_none()).filter_map(|m| Some((m, round_new(m)?))).collect();
        let found: Vec<(usize, usize)> = left_new
            .iter()
            .filter_map(|(m, s)| {
                let o = one(left_old.iter().filter(|(_, t)| t == s).map(|(o, _)| *o).collect())?;
                (left_new.iter().filter(|(_, t)| t == s).count() == 1 && old.kind(o) == new.kind(*m)).then_some((*m, o))
            })
            .collect();
        if found.is_empty() {
            return of;
        }
        for (m, o) in found {
            of[m] = Some(o);
        }
    }
}

/// A part's faces in the order of their numbers.
struct Faces {
    faces: Vec<Option<k::Surface>>,
    keys: Vec<[f64; 4]>,
    /// The faces each shares an edge with.
    beside: Vec<BTreeSet<usize>>,
    centre: DVec3,
    volume: f64,
}

impl Faces {
    fn of(s: &k::Shape) -> Self {
        let order = crate::naming::new_face_order(s.count(ShapeType::Face), &|i| face_key(s, i));
        let mut rank = vec![0; order.len()];
        for (r, i) in order.iter().enumerate() {
            rank[*i] = r;
        }
        let mut beside = vec![BTreeSet::new(); order.len()];
        for edge in s.edge_faces().unwrap_or_default() {
            for a in &edge {
                beside[rank[*a as usize]].extend(edge.iter().filter(|b| *b != a).map(|b| rank[*b as usize]));
            }
        }
        let all = s.faces();
        let p = Part::of(s, None);
        Self { faces: order.iter().map(|i| all.get(*i)?.face_surface().ok()).collect(), keys: order.iter().map(|i| face_key(s, *i)).collect(), beside, centre: p.place[2], volume: p.volume }
    }

    fn kind(&self, i: usize) -> Option<std::mem::Discriminant<k::Surface>> {
        self.faces[i].as_ref().map(std::mem::discriminant)
    }

    fn is_analytic(&self, i: usize) -> bool {
        use k::Surface as S;
        matches!(self.faces[i], Some(S::Plane(_) | S::Cylinder { .. } | S::Cone { .. } | S::Sphere { .. } | S::Torus { .. }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(name: &str, at: f64, size: f64) -> Part {
        let lo = DVec3::new(0.0, at, 0.0);
        let hi = lo + DVec3::new(size, 1.0, 1.0);
        Part { name: Some(name.into()), counts: [1, 6, 12], place: [lo, hi, (lo + hi) / 2.0], volume: size }
    }

    fn who(old: &[(&str, f64, f64)], new: &[(&str, f64, f64)]) -> Vec<Option<usize>> {
        let l = |l: &[(&str, f64, f64)]| l.iter().map(|(n, a, s)| part(n, *a, *s)).collect::<Vec<_>>();
        who_is_who(&l(old), &l(new))
    }

    const ABC: [(&str, f64, f64); 3] = [("A", 0.0, 1.0), ("B", 2.0, 2.0), ("C", 4.0, 3.0)];

    #[test]
    fn a_part_is_found_by_its_name_shape_and_place_never_by_its_place_in_the_list() {
        let [a, b, c] = ABC;
        assert_eq!(who(&ABC, &[c, a, b]), [Some(2), Some(0), Some(1)], "another order");
        assert_eq!(who(&ABC, &[a, c]), [Some(0), Some(2)], "B gone");
        assert_eq!(who(&ABC, &[("N", 9.0, 1.0), a, b, c]), [None, Some(0), Some(1), Some(2)], "a new one first");
        assert_eq!(who(&ABC, &[c, a, ("B", 2.0, 2.5)]), [Some(2), Some(0), Some(1)], "B changed");
        assert_eq!(who(&ABC, &[a, ("Lid", 2.0, 2.0), c]), [Some(0), Some(1), Some(2)], "B renamed");
        assert_eq!(who(&ABC, &[a, ("Lid", 2.0, 2.5), c]), [Some(0), None, Some(2)], "renamed and changed: another part");
        assert_eq!(who(&[("bracket v1", 0.0, 1.0)], &[("bracket v2", 3.0, 2.0)]), [Some(0)], "the only part of both files");
    }

    #[test]
    fn a_file_that_numbers_its_parts_again_is_read_by_their_shapes() {
        let old = [("Part 1", 0.0, 1.0), ("Part 2", 2.0, 2.0), ("Part 3", 4.0, 3.0)];
        assert_eq!(who(&old, &[("Part 1", 2.0, 2.0), ("Part 2", 4.0, 3.0)]), [Some(1), Some(2)]);
        // Part 2, now "Part 1", was changed too: "Part 1" was another part, so it's nobody's for sure.
        assert_eq!(who(&old, &[("Part 1", 2.0, 2.5), ("Part 2", 4.0, 3.0)]), [None, Some(2)]);
    }

    #[test]
    fn equal_parts_keep_their_places_when_one_is_gone() {
        let pins: Vec<(&str, f64, f64)> = (0..5).map(|i| ("Pin", 2.0 * f64::from(i), 1.0)).collect();
        let left: Vec<(&str, f64, f64)> = pins.iter().enumerate().filter(|(i, _)| *i != 1).map(|(_, p)| *p).collect();
        assert_eq!(who(&pins, &left), [Some(0), Some(2), Some(3), Some(4)]);
        let numbered = [("Pin 1", 0.0, 1.0), ("Pin 2", 2.0, 1.0), ("Pin 3", 4.0, 1.0), ("Pin 4", 6.0, 1.0), ("Pin 5", 8.0, 1.0)];
        assert_eq!(who(&numbered, &[("Pin 1", 0.0, 1.0), ("Pin 2", 4.0, 1.0), ("Pin 3", 6.0, 1.0), ("Pin 4", 8.0, 1.0)]), [Some(0), Some(2), Some(3), Some(4)]);
        // One of them moved: which it was, nobody can tell.
        assert_eq!(who(&pins, &[pins[0], ("Pin", 3.0, 1.0), pins[2], pins[3], pins[4]]), [Some(0), None, Some(2), Some(3), Some(4)]);
    }

    fn block(x: f64, hole: Option<f64>) -> k::Shape {
        let b = k::make_box_corners(DVec3::ZERO, DVec3::new(x, 0.01, 0.01)).unwrap();
        let Some(at) = hole else { return b };
        let drill = k::make_cylinder(&k::Plane { origin: DVec3::new(at, 0.005, -0.001), ..k::Plane::xy() }, 0.002, 0.02, std::f64::consts::TAU).unwrap();
        k::boolean(k::BooleanOp::Cut, &[b], &[drill], &k::BooleanOptions::default()).unwrap().shape
    }

    /// Each new face with the old one it is, as their centres.
    fn faces(old: &k::Shape, new: &k::Shape) -> Vec<([i64; 3], Option<[i64; 3]>)> {
        let (o, n) = (Faces::of(old), Faces::of(new));
        let at = |k: &[f64; 4]| [0, 1, 2].map(|c| (k[c] * 1e4).round() as i64);
        same_faces(old, new).into_iter().enumerate().map(|(i, f)| (at(&n.keys[i]), f.map(|f| at(&o.keys[f])))).collect()
    }

    #[test]
    fn a_changed_parts_faces_keep_who_they_are() {
        // 20 long, then 25: its far end is the face between the same four.
        let longer = faces(&block(0.02, None), &block(0.025, None));
        assert!(longer.iter().all(|(_, o)| o.is_some()), "{longer:?}");
        assert!(longer.contains(&([250, 50, 50], Some([200, 50, 50]))) && longer.contains(&([0, 50, 50], Some([0, 50, 50]))), "{longer:?}");
        // A hole more: six faces as before, the hole's own, second in their order, is new; and the hole gone again.
        let (plain, with_hole) = (block(0.02, None), block(0.02, Some(0.006)));
        let drilled = faces(&plain, &with_hole);
        assert!(drilled.len() == 7 && drilled.iter().all(|(n, o)| *o == (*n != [60, 50, 50]).then_some(*n)), "{drilled:?}");
        let filled = faces(&with_hole, &plain);
        assert!(filled.len() == 6 && filled.iter().all(|(n, o)| *o == Some(*n)), "{filled:?}");
        // The whole part moved.
        let moved = block(0.02, Some(0.006)).transformed(&k::Transform::Translate(DVec3::new(0.1, 0.0, 0.03))).unwrap();
        assert!(faces(&block(0.02, Some(0.006)), &moved).iter().all(|(n, o)| o.is_some_and(|o| n[0] - o[0] == 1000 && n[1] == o[1] && n[2] - o[2] == 300)));
    }
}
