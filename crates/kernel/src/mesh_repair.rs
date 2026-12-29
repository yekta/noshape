//! Faces whose triangles fold over one another, re-triangulated. BRepMesh folds some high-degree B-spline strips
//! (lead 11-08 P1, dx's exchange suite: cf-sheet-metal-model-plus's flange edge, an edge used twice the same way):
//! an exported STL with such a fold isn't a closed, consistently oriented surface. The face's own nodes are
//! triangulated again in its parameter plane (scaled by the surface's first derivatives, near isotropic) with its
//! boundary as constraints, so it stays welded to the faces around it.

use crate::geom::Surface;
use crate::mesh::{FaceRange, Tessellation};
use crate::shape::{Shape, ShapeType};
use glam::{DVec2, DVec3};
use noshape_brep::mesh::cdt::{self, Pt};
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};

/// Integer keys hashed by a multiply (an export's millions of welded points and edges: SipHash took most of an STL
/// export's repairs, pulley02-maxwell at Fine 21 of 25 s).
#[derive(Default)]
struct Mix(u64);

impl Hasher for Mix {
    fn finish(&self) -> u64 {
        self.0 ^ (self.0 >> 31)
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.write_u64(b as u64);
        }
    }
    fn write_u32(&mut self, x: u32) {
        self.write_u64(x as u64);
    }
    fn write_u64(&mut self, x: u64) {
        self.0 = (self.0.rotate_left(26) ^ x).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    }
}

type Fast = BuildHasherDefault<Mix>;

/// The directed welded edges of triangles `indices`, three per triangle.
fn edge_keys<'a>(indices: &'a [u32], weld: &'a [u32]) -> impl Iterator<Item = u64> + 'a {
    indices.as_chunks::<3>().0.iter().flat_map(move |tri| {
        let w = tri.map(|i| weld[i as usize]);
        (0..3).map(move |k| edge(w[k], w[(k + 1) % 3]))
    })
}

/// A directed welded edge as one key.
fn edge(a: u32, b: u32) -> u64 {
    (a as u64) << 32 | b as u64
}

/// The area of the surface under a face's triangles: each one's, and what it lost by cutting its curve short, from how
/// far its corners' normals lean (exact for an arc's chords: one across a thin round has nine tenths of its area).
fn covered(t: &Tessellation, f: &FaceRange) -> f64 {
    let at = |v: &[[f32; 3]], i: u32| DVec3::from(v[i as usize].map(f64::from));
    let under = |&[a, b, c]: &[u32; 3]| {
        let cross = (at(&t.positions, b) - at(&t.positions, a)).cross(at(&t.positions, c) - at(&t.positions, a));
        let Some(flat) = cross.try_normalize() else { return 0.0 };
        let upright = [a, b, c].map(|i| flat.dot(at(&t.normals, i)).abs()).into_iter().fold(1.0, f64::min);
        let lean = upright.acos();
        0.5 * cross.length() * if lean > 1e-3 { lean / lean.sin() } else { 1.0 }
    };
    t.indices[f.first_index as usize..(f.first_index + f.index_count) as usize].as_chunks::<3>().0.iter().map(under).sum()
}

/// The area of a face's triangles.
fn flat(t: &Tessellation, f: &FaceRange) -> f64 {
    let at = |i: u32| DVec3::from(t.positions[i as usize].map(f64::from));
    let area = |&[a, b, c]: &[u32; 3]| 0.5 * (at(b) - at(a)).cross(at(c) - at(a)).length();
    t.indices[f.first_index as usize..(f.first_index + f.index_count) as usize].as_chunks::<3>().0.iter().map(area).sum()
}

/// How much of a face's area its triangles may miss, or have too much, by the outline's steps.
const MISSED: f64 = 0.02;

/// Whether a face's area in one mesh (`scale` times too large) is off its area in another by more than [`MISSED`].
pub fn area_differs((a, f): (&Tessellation, usize), scale: f64, (b, g): (&Tessellation, usize)) -> bool {
    let own = covered(b, &b.faces[g]);
    (covered(a, &a.faces[f]) / scale - own).abs() > MISSED * own
}

/// Whether any face's does, of two meshes of the same shape.
pub fn areas_differ(a: &Tessellation, scale: f64, b: &Tessellation) -> bool {
    a.faces.len() != b.faces.len() || (0..a.faces.len()).any(|f| area_differs((a, f), scale, (b, f)))
}

/// The length of a face's outline: the sides that only one of its triangles has.
fn outline_length(t: &Tessellation, f: &FaceRange) -> f64 {
    let at = |i: u32| DVec3::from(t.positions[i as usize].map(f64::from));
    let tris = t.indices[f.first_index as usize..(f.first_index + f.index_count) as usize].as_chunks::<3>().0;
    let sides: HashSet<(u32, u32), Fast> = tris.iter().flat_map(|&[a, b, c]| [(a, b), (b, c), (c, a)]).collect();
    sides.iter().filter(|(a, b)| !sides.contains(&(*b, *a))).map(|(a, b)| at(*a).distance(at(*b))).sum()
}

/// The faces of `t` (the tessellation of `shape`, `up` times its size) with more or less than their own area, or whose
/// area isn't known. By [`MISSED`], or what an outline up to `chord` off its curves cuts off (a segment of a circle per
/// step, two thirds of its height; at most a quarter of the face: more is a part left out).
pub fn areas_off(shape: &Shape, t: &Tessellation, up: f64, chord: f64) -> Vec<usize> {
    let faces = shape.faces();
    let areas: Vec<_> = faces.iter().map(|face| face.area().ok()).collect();
    let off = |(area, f): (&Option<f64>, &FaceRange)| {
        let Some(area) = *area else { return true };
        let (flat, most) = (flat(t, f) / (up * up), covered(t, f) / (up * up));
        // (Between its triangles' area and what they lost at the most by cutting its curve short: as it should be.)
        let off = (flat - area).max(area - most);
        off > MISSED * area && off > (2.0 / 3.0 * chord * outline_length(t, f) / up).min(area / 4.0)
    };
    areas.par_iter().zip(&t.faces).enumerate().filter(|(_, both)| off(*both)).map(|(fi, _)| fi).collect()
}

/// How far the surface bulges over a side, from the normals at its ends (exact for an arc, and across a round).
fn sag([a, b]: [DVec3; 2], normals: [DVec3; 2]) -> f64 {
    let long = a.distance(b);
    let rise = normals.iter().map(|n| (b - a).dot(*n).abs()).fold(0.0, f64::max).min(long);
    let along = if rise == 0.0 { 0.0 } else { rise / 2.0 / (1.0 + (1.0 - (rise / long).powi(2)).max(0.0).sqrt()) };
    // (A side slanted across a round: the part of it in the plane its normals turn in is the arc's chord.)
    let across = (b - a).dot((normals[1] - normals[0]).normalize_or_zero()).abs();
    along.max(across / 2.0 * (normals[0].angle_between(normals[1]) / 4.0).tan())
}

/// How far the surface is off a triangle at the farthest, from how far it bulges over its sides: over the longest one's
/// middle, or inside where that is nearer to every side (the circle through its corners, lengths taken as the bulge's root).
fn most_off([a, b, c]: [f64; 3]) -> f64 {
    let most = a.max(b).max(c);
    if 2.0 * most >= a + b + c {
        return most;
    }
    4.0 * a * b * c / (2.0 * (a * b + b * c + c * a) - (a * a + b * b + c * c))
}

/// A round's own surface, which tells how far a point is off it.
#[derive(Clone, Copy)]
struct Round {
    center: DVec3,
    axis: DVec3,
    major: f64,
    minor: f64,
}

impl Round {
    fn of(face: &Shape) -> Option<Round> {
        match face.face_surface() {
            Ok(Surface::Torus { center, axis, major_radius, minor_radius }) => Some(Round { center, axis, major: major_radius, minor: minor_radius }),
            _ => None,
        }
    }

    /// The middle of the tube nearest a point.
    fn tube(&self, p: DVec3) -> Option<DVec3> {
        Some(self.center + self.major * (p - self.center).reject_from_normalized(self.axis).try_normalize()?)
    }

    /// How far a point is outside the tube, or inside (below 0).
    fn off(&self, p: DVec3) -> f64 {
        self.tube(p).map_or(0.0, |tube| p.distance(tube) - self.minor)
    }

    /// How far it is off a triangle at the farthest: at its sides' middles, at points between them (over a quarter turn
    /// from rim to rim the normals tell a sixth too little), or at the peak its sides tell, which the points may miss by
    /// a thirtieth.
    fn most_off(&self, [a, b, c]: [DVec3; 3]) -> f64 {
        let sides = [a + b, b + c, c + a].map(|p| self.off(0.5 * p));
        let inside = [a, b, c].map(|p| self.off(0.25 * (a + b + c + p)));
        let one_way = sides.iter().all(|off| *off < 0.0) || sides.iter().all(|off| *off > 0.0);
        let peak = if one_way { most_off(sides.map(f64::abs)) } else { 0.0 };
        sides.into_iter().chain(inside).chain([self.off((a + b + c) / 3.0)]).map(f64::abs).fold(peak, f64::max)
    }
}

/// How often a side is halved, and how many times a face's triangles may multiply, to come within a tolerance.
const HALVINGS: usize = 16;
const MANY: usize = 64;

/// The faces of `t` (the tessellation of `shape`, its faces in order) with a triangle further than `most` off the
/// surface (a thin round spanned from rim to rim): its longest side halved, the middle on the surface, until none is. The
/// outlines stay, so it stays as closed as it was. `these` faces, or all. Returns how many were cut.
pub fn cut_strays(shape: &Shape, t: &mut Tessellation, most: f64, these: Option<&[usize]>) -> usize {
    let at = |v: &[[f32; 3]], i: u32| DVec3::from(v[i as usize].map(f64::from));
    let sag = |a: u32, b: u32| sag([a, b].map(|i| at(&t.positions, i)), [a, b].map(|i| at(&t.normals, i)));
    let tris = |f: &FaceRange| t.indices[f.first_index as usize..(f.first_index + f.index_count) as usize].as_chunks::<3>().0;
    let off = |round: Option<Round>, tri: [u32; 3]| match (round, tri) {
        (Some(round), tri) => round.most_off(tri.map(|i| at(&t.positions, i))),
        (None, [a, b, c]) => most_off([sag(a, b), sag(b, c), sag(c, a)]),
    };
    let faces = shape.faces();
    let cut_face = |(fi, (f, face)): (usize, (&FaceRange, &Shape))| {
        if these.is_some_and(|these| !these.contains(&fi)) {
            return None;
        }
        let round = Round::of(face);
        tris(f).iter().any(|tri| off(round, *tri) > most).then(|| Patch::of(t, f, round).within(most, face)).flatten()
    };
    let cut: Vec<Option<Patch>> = t.faces.par_iter().zip(&faces).enumerate().map(cut_face).collect();
    let many = cut.iter().flatten().count();
    if many == 0 {
        return 0;
    }
    let old = std::mem::take(t);
    for (f, cut) in old.faces.iter().zip(cut) {
        let vertices = f.first_vertex as usize..(f.first_vertex + f.vertex_count) as usize;
        let indices = f.first_index as usize..(f.first_index + f.index_count) as usize;
        let (first_vertex, first_index) = (t.positions.len() as u32, t.indices.len() as u32);
        t.positions.extend_from_slice(&old.positions[vertices.clone()]);
        t.normals.extend_from_slice(&old.normals[vertices]);
        match cut {
            None => t.indices.extend(old.indices[indices].iter().map(|i| i - f.first_vertex + first_vertex)),
            Some(patch) => {
                let kept = f.vertex_count as usize;
                t.positions.extend(patch.points[kept..].iter().map(|p| p.as_vec3().to_array()));
                t.normals.extend(patch.normals[kept..].iter().map(|n| n.as_vec3().to_array()));
                t.indices.extend(patch.triangles.iter().flatten().map(|i| i + first_vertex));
            }
        }
        let (index_count, vertex_count) = (t.indices.len() as u32 - first_index, t.positions.len() as u32 - first_vertex);
        t.faces.push(FaceRange { first_index, index_count, first_vertex, vertex_count });
    }
    let Tessellation { positions, normals, indices, faces, .. } = std::mem::take(t);
    *t = Tessellation { positions, normals, indices, faces, ..old };
    many
}

/// One face's triangles, by its own nodes.
struct Patch {
    points: Vec<DVec3>,
    normals: Vec<DVec3>,
    triangles: Vec<[u32; 3]>,
    /// Per triangle, whether it is known to be near enough: it stays so until it is cut.
    near: Vec<bool>,
    round: Option<Round>,
}

/// The sides a point was found on nearer than the normals told, with how far it is.
type Found = HashMap<(u32, u32), f64, Fast>;
type Outline = HashSet<(u32, u32), Fast>;

impl Patch {
    fn of(t: &Tessellation, f: &FaceRange, round: Option<Round>) -> Patch {
        let vertices = f.first_vertex as usize..(f.first_vertex + f.vertex_count) as usize;
        let own = |v: &[[f32; 3]]| v[vertices.clone()].iter().map(|p| DVec3::from(p.map(f64::from))).collect();
        let indices = &t.indices[f.first_index as usize..(f.first_index + f.index_count) as usize];
        let triangles: Vec<_> = indices.as_chunks::<3>().0.iter().map(|tri| tri.map(|i| i - f.first_vertex)).collect();
        Patch { points: own(&t.positions), normals: own(&t.normals), near: vec![false; triangles.len()], triangles, round }
    }

    /// How far the surface bulges over a side: by a round itself, as `found`, or by the normals at its ends.
    fn sag(&self, side: (u32, u32), found: &Found) -> f64 {
        let ends = [side.0 as usize, side.1 as usize];
        if let Some(round) = self.round {
            return round.off(0.5 * (self.points[ends[0]] + self.points[ends[1]])).abs();
        }
        found.get(&side).copied().unwrap_or_else(|| sag(ends.map(|i| self.points[i]), ends.map(|i| self.normals[i])))
    }

    /// The sides that only one triangle has.
    fn outline(&self) -> Outline {
        let mut all: Vec<_> = self.triangles.iter().flat_map(sides).collect();
        all.sort_unstable();
        all.chunk_by(|a, b| a == b).filter(|same| same.len() == 1).map(|same| same[0]).collect()
    }

    /// Per triangle further than `most` off, its side inside the face with the most bulge; in order, each once.
    fn far(&mut self, most: f64, outline: &Outline, found: &Found) -> Vec<(u32, u32)> {
        let mut near = std::mem::take(&mut self.near);
        let mut worst = |(tri, near): (&[u32; 3], &mut bool)| {
            if *near {
                return None;
            }
            let off = |bulges| self.round.map_or_else(|| most_off(bulges), |round| round.most_off(tri.map(|i| self.points[i as usize])));
            let sides = sides(tri);
            let bulges = sides.map(|side| self.sag(side, found));
            *near = off(bulges) <= most;
            let inside = sides.into_iter().zip(bulges).filter(|(side, bulge)| *bulge > 0.0 && !outline.contains(side));
            (!*near).then(|| inside.max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))).flatten().map(|(side, _)| side)
        };
        let mut far: Vec<_> = self.triangles.iter().zip(&mut near).filter_map(&mut worst).collect();
        self.near = near;
        far.sort_unstable();
        far.dedup();
        far
    }

    /// The face cut until no triangle is further than `most` off, or than its outline is; `None` when none was.
    fn within(mut self, most: f64, face: &Shape) -> Option<Patch> {
        let (outline, mut found) = (self.outline(), Found::default());
        let rim = outline.iter().map(|side| self.sag(*side, &found)).fold(0.0, f64::max);
        // (A little to spare, for what the normals don't tell and the rounding to f32.)
        let most = (0.98 * most).max(rim.max((1.01 * rim).min(most)));
        let mut far = self.far(most, &outline, &found);
        if far.is_empty() {
            return None;
        }
        let mut feet = Feet::of(face, self.round, self.points.len());
        let many = MANY * self.triangles.len();
        for _ in 0..HALVINGS {
            let (mut sides, first) = (Vec::new(), self.points.len());
            if far.is_empty() || self.triangles.len() > many {
                break;
            }
            for side in far {
                let ends = [side.0 as usize, side.1 as usize];
                let middle = 0.5 * (self.points[ends[0]] + self.points[ends[1]]);
                let p = feet.foot(middle, ends, &self.points, self.sag(side, &found))?;
                // (The normals only suspect a side: a cone's tip has none of its own. Its middle on the surface tells.)
                if !found.contains_key(&side) && p.distance(middle) < 0.9 * self.sag(side, &found) {
                    found.insert(side, p.distance(middle));
                    feet.drop_last();
                    continue;
                }
                sides.push(side);
                self.points.push(p);
            }
            let normals = feet.normals(first, &self.points)?;
            // (On the side of the nodes' own.)
            let turned = |(n, side): (DVec3, &(u32, u32))| if n.dot(self.normals[side.0 as usize] + self.normals[side.1 as usize]) < 0.0 { -n } else { n };
            let normals: Vec<_> = normals.into_iter().zip(&sides).map(turned).collect();
            self.normals.extend(normals);
            (self.triangles, self.near) = cut_sides(&self.points, &self.triangles, &self.near, &sides, first as u32);
            far = self.far(most, &outline, &found);
        }
        Some(self)
    }
}

/// The feet on a face of the middles of its triangles' sides.
struct Feet<'a> {
    face: &'a Shape,
    round: Option<Round>,
    /// Per node, the parameters of a point near it, once one is known.
    near: Vec<Option<DVec2>>,
    /// The feet found so far, with their parameters.
    known: Vec<(DVec3, DVec2)>,
}

impl<'a> Feet<'a> {
    fn of(face: &'a Shape, round: Option<Round>, nodes: usize) -> Feet<'a> {
        Feet { face, round, near: vec![None; nodes], known: Vec::new() }
    }

    /// The foot of the `middle` between two nodes: the next node.
    fn foot(&mut self, middle: DVec3, ends: [usize; 2], points: &[DVec3], bulge: f64) -> Option<DVec3> {
        if let Some(round) = self.round {
            let tube = round.tube(middle)?;
            self.near.push(None);
            return Some(tube + round.minor * (middle - tube).try_normalize()?);
        }
        // (Newton's method from a point known nearby: a search over the whole face takes 1 ms.)
        let reach = (0.5 * points[ends[0]].distance(points[ends[1]])).min(2.0 * bulge);
        let nearest = || self.known.iter().min_by(|a, b| a.0.distance_squared(middle).total_cmp(&b.0.distance_squared(middle))).map(|known| known.1);
        let starts = ends.iter().find_map(|&end| self.near[end]).into_iter().chain(std::iter::once_with(nearest).flatten());
        let walked = starts.filter_map(|uv| self.face.foot_walked(middle, uv, false).ok().flatten()).find(|foot| foot.distance <= reach);
        let foot = match walked {
            Some(foot) => foot,
            None => self.face.project_point(middle).ok()?,
        };
        let uv = DVec2::new(foot.u, foot.v);
        for end in ends {
            self.near[end].get_or_insert(uv);
        }
        self.near.push(Some(uv));
        self.known.push((foot.point, uv));
        Some(foot.point)
    }

    /// The normals at the nodes from `first` on.
    fn normals(&self, first: usize, points: &[DVec3]) -> Option<Vec<DVec3>> {
        if let Some(round) = self.round {
            let normal = |p: &DVec3| (*p - round.tube(*p)?).try_normalize();
            return points[first..].iter().map(normal).collect();
        }
        let uvs: Vec<_> = self.near[first..].iter().copied().collect::<Option<_>>()?;
        Some(self.face.frames_at_uvs(&uvs).ok()?.iter().map(|frame| frame[2]).collect())
    }

    fn drop_last(&mut self) {
        self.near.pop();
    }
}

/// A triangle's sides, the lower node first.
fn sides(&[a, b, c]: &[u32; 3]) -> [(u32, u32); 3] {
    [(a, b), (b, c), (c, a)].map(|(a, b)| (a.min(b), a.max(b)))
}

/// The triangles with `sides` (each its lower node first, in order) cut at their middles, nodes `first` and on; and
/// which of them are still `near` enough.
fn cut_sides(points: &[DVec3], triangles: &[[u32; 3]], near: &[bool], sides: &[(u32, u32)], first: u32) -> (Vec<[u32; 3]>, Vec<bool>) {
    let middle = |a: u32, b: u32| sides.binary_search(&(a.min(b), a.max(b))).ok().map(|k| first + k as u32);
    let long = |a: u32, b: u32| points[a as usize].distance_squared(points[b as usize]);
    let mut out = Vec::with_capacity(triangles.len() + 2 * sides.len());
    let mut still = Vec::with_capacity(out.capacity());
    for (tri, near) in triangles.iter().zip(near) {
        // (Turned so that its last side is whole where one is, and its first is cut where one is.)
        let turned = (0..3).map(|k| [tri[k], tri[(k + 1) % 3], tri[(k + 2) % 3]]);
        let cuts = turned.map(|t| (t, [middle(t[0], t[1]), middle(t[1], t[2]), middle(t[2], t[0])]));
        let ([a, b, c], cuts) = cuts.max_by_key(|(_, m)| (m[2].is_none(), m[0].is_some())).expect("three turns");
        match cuts {
            [Some(m), Some(n), Some(o)] => out.extend([[a, m, o], [m, b, n], [o, n, c], [m, n, o]]),
            [Some(m), Some(n), None] if long(a, n) <= long(m, c) => out.extend([[m, b, n], [a, m, n], [a, n, c]]),
            [Some(m), Some(n), None] => out.extend([[m, b, n], [a, m, c], [m, n, c]]),
            [Some(m), None, None] => out.extend([[a, m, c], [m, b, c]]),
            _ => {
                out.push([a, b, c]);
                still.push(*near);
            }
        }
        still.resize(out.len(), false);
    }
    (out, still)
}

/// How many triangle sides have no triangle on their other side: 0 for a closed surface.
pub fn open_sides(t: &Tessellation) -> usize {
    open_sides_by(t, &weld(t))
}

pub(crate) fn open_sides_by(t: &Tessellation, weld: &[u32]) -> usize {
    let mut ways: Vec<u64> = edge_keys(&t.indices, weld).collect();
    let mut back: Vec<u64> = ways.iter().map(|k| k.rotate_left(32)).collect();
    ways.par_sort_unstable();
    back.par_sort_unstable();
    let (mut i, mut j, mut both) = (0, 0, 0);
    while i < ways.len() && j < back.len() {
        match ways[i].cmp(&back[j]) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => (i, j, both) = (i + 1, j + 1, both + 1),
        }
    }
    ways.len() - both
}

/// Each triangle wound against its neighbours (an edge it uses the way another triangle does) turned when that makes
/// fewer such edges: a mesher's triangle wound the other way, without turning one the corners' normals mislead
/// about. Returns how many.
pub fn orient_by_neighbours(t: &mut Tessellation) -> usize {
    let weld = weld(t);
    orient_by(t, &weld)
}

pub(crate) fn orient_by(t: &mut Tessellation, weld: &[u32]) -> usize {
    // No edge used twice the same way: nothing to turn (the usual case, told by sorting).
    let mut sorted: Vec<u64> = edge_keys(&t.indices, weld).collect();
    sorted.par_sort_unstable();
    if !sorted.windows(2).any(|p| p[0] == p[1]) {
        return 0;
    }
    drop(sorted);
    let mut used: HashMap<u64, u32, Fast> = HashMap::with_capacity_and_hasher(t.indices.len(), Fast::default());
    for k in edge_keys(&t.indices, weld) {
        *used.entry(k).or_default() += 1;
    }
    let mut turned = 0;
    // A few passes: a turned triangle may settle its neighbour's count.
    for _ in 0..4 {
        let before = turned;
        for tri in t.indices.as_chunks_mut::<3>().0 {
            let w = tri.map(|i| weld[i as usize]);
            let sides = [(w[0], w[1]), (w[1], w[2]), (w[2], w[0])];
            // (Its side used more its way than the other, by more than its own: where four triangles meet at one, two each way.)
            let count = |a: u32, b: u32| used.get(&edge(a, b)).copied().unwrap_or(0);
            let against = sides.iter().filter(|&&(a, b)| count(a, b) > count(b, a) + 1).count();
            if against == 0 {
                continue;
            }
            let turned_against = sides.iter().filter(|&&(a, b)| count(b, a) >= count(a, b)).count();
            if turned_against >= against {
                continue;
            }
            for (a, b) in sides {
                *used.get_mut(&edge(a, b)).expect("counted") -= 1;
                *used.entry(edge(b, a)).or_default() += 1;
            }
            tri.swap(1, 2);
            turned += 1;
        }
        if turned == before {
            break;
        }
    }
    turned
}

/// The triangles with two corners at one point dropped (a pole's: its other two sides are one edge both ways, so the
/// triangles beyond them meet). Returns how many.
pub fn drop_pinched_triangles(t: &mut Tessellation, weld: &[u32]) -> usize {
    let mut out = Vec::with_capacity(t.indices.len());
    for r in &mut t.faces {
        let first = out.len() as u32;
        for tri in t.indices[r.first_index as usize..(r.first_index + r.index_count) as usize].as_chunks::<3>().0 {
            let [a, b, c] = tri.map(|i| weld[i as usize]);
            if a != b && b != c && c != a {
                out.extend_from_slice(tri);
            }
        }
        r.first_index = first;
        r.index_count = out.len() as u32 - first;
    }
    let dropped = (t.indices.len() - out.len()) / 3;
    t.indices = out;
    dropped
}

/// Pairs of triangles on the same three points wound opposite ways dropped: a fin of no volume (BRepMesh left one on
/// the impeller's bottom face at Medium: a non-manifold edge in the STL). Each of its edges loses one use each way, so a
/// closed mesh stays closed. Returns how many triangles.
pub fn drop_cancelling_pairs(t: &mut Tessellation) -> usize {
    let weld = weld(t);
    drop_pairs_by(t, &weld)
}

pub(crate) fn drop_pairs_by(t: &mut Tessellation, weld: &[u32]) -> usize {
    let n = t.indices.len() / 3;
    // A triangle's points from its lowest, and its winding: (b, c) after the lowest a, or (c, b) for the other way.
    let key = |k: usize| {
        let [a, b, c] = [0, 1, 2].map(|i| weld[t.indices[3 * k + i] as usize]);
        let [a, b, c] = if a < b && a < c { [a, b, c] } else if b < c { [b, c, a] } else { [c, a, b] };
        if b < c { ([a, b, c], k as u32, true) } else { ([a, c, b], k as u32, false) }
    };
    let mut keys: Vec<([u32; 3], u32, bool)> = (0..n).into_par_iter().map(key).collect();
    keys.par_sort_unstable();
    let mut drop = vec![false; n];
    for same in keys.chunk_by(|a, b| a.0 == b.0).filter(|same| same.len() > 1) {
        // (Those of the one way not matched yet.)
        let mut open: Vec<(u32, bool)> = Vec::new();
        for &(_, k, way) in same {
            match open.pop() {
                Some((other, back)) if back != way => (drop[other as usize], drop[k as usize]) = (true, true),
                Some(last) => open.extend([last, (k, way)]),
                None => open.push((k, way)),
            }
        }
    }
    let dropped = drop.iter().filter(|d| **d).count();
    if dropped == 0 {
        return 0;
    }
    let mut out = Vec::with_capacity(t.indices.len() - 3 * dropped);
    for r in &mut t.faces {
        let first = out.len() as u32;
        let (lo, hi) = (r.first_index as usize / 3, (r.first_index + r.index_count) as usize / 3);
        for k in (lo..hi).filter(|k| !drop[*k]) {
            out.extend_from_slice(&t.indices[3 * k..3 * k + 3]);
        }
        r.first_index = first;
        r.index_count = out.len() as u32 - first;
    }
    t.indices = out;
    dropped
}

/// Each vertex's first vertex at the same position (the faces' meshes share their edges' points, not indices).
pub(crate) fn weld(t: &Tessellation) -> Vec<u32> {
    let mut id: HashMap<[u32; 3], u32, Fast> = HashMap::with_capacity_and_hasher(t.positions.len(), Fast::default());
    let noise = t.noise();
    t.positions
        .iter()
        .map(|p| {
            let n = id.len() as u32;
            *id.entry(p.map(|c| if c.abs() <= noise { 0 } else { c.to_bits() })).or_insert(n)
        })
        .collect()
}

/// Folded faces of `t` (the tessellation of `shape`, its faces in order) re-triangulated; returns how many.
pub fn repair_folded_faces(shape: &Shape, t: &mut Tessellation) -> usize {
    let weld = weld(t);
    repair_folded_by(shape, t, &weld).len()
}

/// Which ones were.
pub(crate) fn repair_folded_by(shape: &Shape, t: &mut Tessellation, weld: &[u32]) -> Vec<usize> {
    let tris_of = |r: &crate::mesh::FaceRange| &t.indices[r.first_index as usize..(r.first_index + r.index_count) as usize];
    // The folded faces: an edge used twice the same way within the face, and not the other.
    let folded: Vec<usize> = (0..t.faces.len())
        .into_par_iter()
        .filter(|&fi| {
            let mut keys: Vec<u64> = edge_keys(tris_of(&t.faces[fi]), weld).collect();
            keys.sort_unstable();
            // (Not a side four of its triangles meet at, two each way: a sliver's tip.)
            let used = |k: u64| keys.partition_point(|x| *x <= k) - keys.partition_point(|x| *x < k);
            keys.windows(2).any(|p| p[0] == p[1] && used(p[0]) > used(p[0].rotate_left(32)) + 1)
        })
        .collect();
    redo_faces(shape, t, &folded, weld)
}

/// The faces `these` of `t` (the tessellation of `shape`, its faces in order) triangulated again from their own nodes;
/// returns which could be.
pub fn redo_faces(shape: &Shape, t: &mut Tessellation, these: &[usize], weld: &[u32]) -> Vec<usize> {
    if these.is_empty() {
        return Vec::new();
    }
    let tris_of = |r: &crate::mesh::FaceRange| &t.indices[r.first_index as usize..(r.first_index + r.index_count) as usize];
    // Each directed welded edge of theirs, either way: the faces using it.
    let theirs = these.iter().flat_map(|&fi| edge_keys(tris_of(&t.faces[fi]), weld));
    let mut faces_of: HashMap<u64, Vec<usize>, Fast> = theirs.flat_map(|k| [k, k.rotate_left(32)]).map(|k| (k, Vec::new())).collect();
    for (fi, r) in t.faces.iter().enumerate() {
        for k in edge_keys(tris_of(r), weld) {
            if let Some(f) = faces_of.get_mut(&k).filter(|f| !f.contains(&fi)) {
                f.push(fi);
            }
        }
    }
    let mut fixed: Vec<(usize, Vec<u32>)> = Vec::new();
    for &fi in these {
        let tris = tris_of(&t.faces[fi]);
        let Ok(face) = shape.sub_shape(ShapeType::Face, fi) else { continue };
        let others = |a: u32, b: u32| faces_of.get(&edge(a, b)).is_some_and(|f| f.iter().any(|&g| g != fi));
        if let Some(new) = retriangulate(&face, t, tris, weld, &others) {
            fixed.push((fi, new));
        }
    }
    if fixed.is_empty() {
        return Vec::new();
    }
    // The indices again face by face, the fixed faces' new triangles in place of their old ones.
    let mut indices = Vec::with_capacity(t.indices.len());
    for (fi, r) in t.faces.iter_mut().enumerate() {
        let first = indices.len() as u32;
        match fixed.iter().find(|(f, _)| *f == fi) {
            Some((_, new)) => indices.extend_from_slice(new),
            None => indices.extend_from_slice(&t.indices[r.first_index as usize..(r.first_index + r.index_count) as usize]),
        }
        r.first_index = first;
        r.index_count = indices.len() as u32 - first;
    }
    t.indices = indices;
    fixed.into_iter().map(|(fi, _)| fi).collect()
}

/// A face's triangles from its own nodes: its boundary (the triangle sides another face shares) chained into rings,
/// the rest of its nodes inside; `None` when the boundary doesn't chain or the triangulation fails (the face is left).
/// `others(a, b)`: whether another face uses the welded edge a → b.
fn retriangulate(face: &Shape, t: &Tessellation, tris: &[u32], weld: &[u32], others: &dyn Fn(u32, u32) -> bool) -> Option<Vec<u32>> {
    // Boundary sides, by the face's own vertex indices, each once and against the face beyond it (a fold may have
    // turned one round).
    let mut next: HashMap<u32, u32> = HashMap::new();
    for tri in tris.as_chunks::<3>().0 {
        for k in 0..3 {
            let (a, b) = (tri[k], tri[(k + 1) % 3]);
            let (wa, wb) = (weld[a as usize], weld[b as usize]);
            let side = match (others(wb, wa), others(wa, wb)) {
                (true, false) => (a, b),
                (false, true) => (b, a),
                (false, false) => continue,
                (true, true) => return None,
            };
            if next.insert(side.0, side.1).is_some_and(|old| old != side.1) {
                return None;
            }
        }
    }
    let mut rings: Vec<Vec<u32>> = Vec::new();
    let mut left = next.clone();
    while let Some((&start, _)) = left.iter().next() {
        let mut ring = vec![start];
        let mut at = start;
        loop {
            let to = left.remove(&at)?;
            if to == start {
                break;
            }
            ring.push(to);
            at = to;
            if ring.len() > next.len() {
                return None;
            }
        }
        rings.push(ring);
    }
    let mut verts: Vec<u32> = tris.to_vec();
    verts.sort_unstable();
    verts.dedup();
    let local: HashMap<u32, usize> = verts.iter().enumerate().map(|(k, &v)| (v, k)).collect();
    let pos = |v: u32| DVec3::from(t.positions[v as usize].map(f64::from));
    let uv: Vec<DVec2> = verts.iter().map(|&v| face.project_point(pos(v)).map(|p| DVec2::new(p.u, p.v))).collect::<Result<_, _>>().ok()?;
    // Near isotropic: the parameters scaled by the surface's first derivatives at their middle.
    let mid = uv.iter().fold(DVec2::ZERO, |s, p| s + *p) / uv.len().max(1) as f64;
    let d = face.d2_at_uvs(&[mid]).ok()?.into_iter().next()?;
    let (su, sv) = (d[0].length().max(1e-12), d[1].length().max(1e-12));
    let pts: Vec<Pt> = uv.iter().map(|p| Pt { x: p.x * su, y: p.y * sv }).collect();
    let mut on_ring = vec![false; verts.len()];
    let rings: Vec<Vec<usize>> = rings.iter().map(|r| r.iter().map(|v| local[v]).inspect(|&k| on_ring[k] = true).collect()).collect();
    // The outer ring first (the largest), as the triangulation takes them.
    let mut rings = rings;
    let area = |r: &Vec<usize>| r.iter().zip(r.iter().cycle().skip(1)).map(|(&a, &b)| pts[a].x * pts[b].y - pts[b].x * pts[a].y).sum::<f64>().abs();
    rings.sort_by(|a, b| area(b).total_cmp(&area(a)));
    let interior: Vec<usize> = (0..verts.len()).filter(|&k| !on_ring[k]).collect();
    let out = cdt::triangulate_with(&pts, &rings, &interior)?;
    // Wound so each boundary side runs against the face beyond it; kept only when every one is used once that way and
    // no side twice (a periodic face's parameter plane doesn't close its rings: left as it was).
    let mut sides: HashMap<(u32, u32), u32> = HashMap::new();
    for tri in &out {
        for k in 0..3 {
            *sides.entry((verts[tri[k] as usize], verts[tri[(k + 1) % 3] as usize])).or_default() += 1;
        }
    }
    let flip = next.iter().all(|(&a, &b)| sides.contains_key(&(b, a)));
    if sides.values().any(|&n| n > 1) || next.iter().any(|(&a, &b)| sides.get(&if flip { (b, a) } else { (a, b) }) != Some(&1)) {
        return None;
    }
    let new = out.iter().flat_map(|tri| if flip { [tri[0], tri[2], tri[1]] } else { *tri }).map(|k| verts[k as usize]).collect();
    Some(new)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Plane, Segment2d, extrude, make_face_from_wire, make_wire_2d, tessellate_export};

    /// A face whose triangles lie over each other (an L's end fanned from a corner that doesn't see them all) is closed
    /// and counts one side once: its area tells, and its own nodes triangulated again mend it.
    #[test]
    fn a_folded_face_is_found_by_its_area_and_mended() {
        let corners = [(0.0, 0.0), (20.0, 0.0), (20.0, 8.0), (8.0, 8.0), (8.0, 20.0), (0.0, 20.0)].map(|(x, y)| DVec2::new(x, y) * 1e-3);
        let sides: Vec<_> = (0..6).map(|k| Segment2d::Line { a: corners[k], b: corners[(k + 1) % 6] }).collect();
        let wire = make_wire_2d(&Plane { origin: DVec3::ZERO, normal: DVec3::Z, x_dir: DVec3::X }, &sides).unwrap();
        let shape = extrude(&make_face_from_wire(&wire, true).unwrap(), DVec3::Z * 5e-3).unwrap().shape;
        let mut t = tessellate_export(&shape, 2e-4, 0.2, 0.0).unwrap();
        assert_eq!((open_sides(&t), areas_off(&shape, &t, 1.0, 1e-4)), (0, vec![]));
        let end = t.faces.iter().position(|f| f.index_count == 12).unwrap();
        let first = t.faces[end].first_index as usize;
        let node = |c: DVec2| t.indices[first..first + 12].iter().copied().find(|&i| DVec3::from(t.positions[i as usize].map(f64::from)).truncate().distance(c) < 1e-6).unwrap();
        let nodes = corners.map(node);
        let fan = [2, 3, 4, 5].map(|k| [nodes[1], nodes[k], nodes[(k + 1) % 6]]);
        t.indices[first..first + 12].copy_from_slice(fan.as_flattened());
        assert_eq!(areas_off(&shape, &t, 1.0, 1e-4), [end]);
        let weld = weld(&t);
        assert_eq!(redo_faces(&shape, &mut t, &[end], &weld), [end]);
        assert_eq!((open_sides(&t), areas_off(&shape, &t, 1.0, 1e-4)), (0, vec![]));
    }
}
