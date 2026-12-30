//! Fillets with Onshape's cross sections where OCCT has none: conic (rho),
//! asymmetric (two distances: an elliptic section), partial fillets (flat caps
//! at the bounds) and fillets that stop at the selected edges (no tangent
//! propagation; the section runs straight on into the tangent neighbour).
//!
//! Per edge, the region between the edge and the section curve is swept
//! along it (a prism for lines, a revolution for arcs) and cut away (convex
//! edges) or added (concave edges). Supported edges: lines between planes,
//! arcs between faces whose section through the arc's axis is a line (planes
//! across the axis, coaxial cylinders and cones).

use crate::naming::Name;
use crate::reference::{Role, TopoName};
use crate::regen::eval::{EvalCtx, FResult, FeatureError, NamedShape};
use glam::{DVec2, DVec3, DVec4};
use noshape_kernel as k;
use noshape_kernel::{Shape, ShapeType};
use std::collections::BTreeMap;
use std::sync::Arc;

mod corner;
mod tight;
pub use tight::tight_corners_blend;
pub use corner::{FarEnd, FaceFrom, v_corner_pairs, v_corners_blend, v_corners_body};

/// Cross-section curve between the two tangent lines.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Section {
    /// Circular arc (equal distances) or the elliptic arc of an asymmetric fillet.
    Circular,
    /// Conic through the tangent points with shoulder `rho` (0.5 = parabola).
    Conic(f64),
    /// Straight line between the tangent points (a chamfer).
    Chamfer,
    /// Curvature continuous with the faces (Onshape "Curvature", magnitude m):
    /// see [`curvature_profile`].
    Curvature(f64),
}

#[derive(Clone, Debug)]
pub struct BlendSpec {
    pub section: Section,
    /// Radius on the first and second face of each edge (asymmetric: different).
    pub r1: f64,
    pub r2: f64,
    /// Width measurement: the chord between the tangent lines (equal distances).
    pub width: Option<f64>,
    /// Partial fillet bounds (None = the whole selection).
    pub partial: Option<Partial>,
    /// Run on past ends that continue tangentially into unselected edges.
    pub run_on: bool,
    /// Allow edge overflow off: a ball wider than a face rests on that face's
    /// far edge (the cliff) instead (live oracle_p1 F7).
    pub cliff: bool,
    /// Face blend: the radii are offsets of side 1 and side 2 (see [`Sides`]).
    pub sides: Option<Sides>,
    /// Allow edge overflow on a concave line: past a free end the round runs on and the faces it meets there,
    /// extended, trim it (live c2-hunting-knife's Fillet 2: the round crosses the grind face to the blade's side).
    pub overflow: bool,
    /// A chamfer OCCT can't build, as sections: `r1` on these faces, `r2` on the others or, with an angle, the chamfer
    /// at that angle to the `r1` face (its other distance from the angle between the faces at each section).
    pub reference: Option<ChamferRef>,
    /// Convex rounds run over concave rounds this feature has just made: their sections' corners out in the air off
    /// those rounds' extruded faces too (see [`Frame::air`]).
    pub over_rounds: bool,
}

/// See [`BlendSpec::reference`].
#[derive(Clone, Debug)]
pub struct ChamferRef {
    pub faces: Vec<usize>,
    pub angle: Option<f64>,
    /// The section's constant offsets from the reference face and from the other (live 2441 / 2462: a chamfer is the
    /// chord between the feet of a point at fixed offsets from both faces, sized so its distances (and angle) are the
    /// asked ones at the middle of the chain's longest edge): set by [`section_blend`].
    pub offsets: Option<(f64, f64)>,
    /// Stopped at its selection (tangent propagation off): sections even where the faces' angle is the same all along,
    /// which OCCT would run on.
    pub stopped: bool,
}

/// The offsets from the reference face and the other whose feet lie `d` and `e` from the edge, faces at cos `c`.
fn feet_offsets(d: f64, e: f64, c: f64) -> FResult<(f64, f64)> {
    let s = (1.0 - c * c).sqrt();
    if s < 1e-9 {
        return Err(fail("the faces at the edge are tangent"));
    }
    Ok(((e - d * c) / s, (d - e * c) / s))
}

/// Face blend sizes (live psb 10-26 b, L brackets at 60°, 90° and 135°): the
/// section's centre lies at `r1` from side 1 and `r2` from side 2 and it
/// touches each side at the foot of the perpendicular from that centre, so
/// a setback is (d_other + d_own·cos θ) / sin θ, θ the angle between the
/// sides. A width is the chord between the touch points, with the offsets in
/// the ratio side 1 : side 2 = `ratio`. A setback at or behind the corner
/// fails like live ("Provided dimension is too small.").
#[derive(Clone, Debug)]
pub struct Sides {
    /// Faces of side 1 (indices in the body).
    pub side1: Vec<usize>,
    pub ratio: f64,
    /// Tangent hold lines (live 2233): where one is nearer the edge than the radius, the section is the circle touching
    /// its face at the hold line (measured in the section plane) and the other face; elsewhere the plain round.
    pub hold: Vec<HoldLine>,
}

/// A tangent hold line's edge with its points at even parameters, sampled once and read at every station.
#[derive(Clone, Debug)]
pub struct HoldLine {
    edge: Shape,
    t: (f64, f64),
    pts: Vec<DVec3>,
}

impl HoldLine {
    const N: usize = 32;

    pub fn new(edge: Shape) -> FResult<Self> {
        let info = edge.edge_info()?;
        let t = (info.first_param, info.last_param);
        let pts = (0..=Self::N).map(|i| edge.point_at(t.0 + (t.1 - t.0) * i as f64 / Self::N as f64)).collect::<Result<Vec<_>, _>>()?;
        Ok(HoldLine { edge, t, pts })
    }
}

/// A partial fillet bound along the selected chain (position 0 = the chain's
/// start, see [`chain`]).
#[derive(Clone, Copy, Debug)]
pub enum Bound {
    /// Fraction of the chain's length.
    Fraction(f64),
    /// Distance along the chain.
    Offset(f64),
    /// Distance back from the chain's end (a second bound's offset).
    OffsetFromEnd(f64),
    /// The chain point nearest this point (a vertex, or a face's nearest point).
    Point(DVec3),
    /// Where the chain first crosses this plane (origin, normal): a datum plane or a planar face; the chain's nearest
    /// point to it if it doesn't.
    Plane(DVec3, DVec3),
}

#[derive(Clone, Copy, Debug)]
pub struct Partial {
    pub first: Bound,
    pub second: Option<Bound>,
    /// One bound: true covers first → end (Onshape's default arrow), false start → first.
    pub opposite: bool,
    /// The first picked edge: where it ends the chain, the chain starts at its free end (std's path over the tangent
    /// propagated edges leads with it: c2-cov2-face-blend-partial-fillet's Fillet 3, its end offset from the far end).
    pub from_edge: Option<usize>,
}

/// Distance along `chain` (of length `total`) of a partial fillet's bound.
fn bound_along(chain: &[ChainEdge], total: f64, bd: Bound) -> FResult<f64> {
    Ok(match bd {
        Bound::Fraction(f) => f.clamp(0.0, 1.0) * total,
        Bound::Offset(d) => d.clamp(0.0, total),
        Bound::OffsetFromEnd(d) => (total - d).clamp(0.0, total),
        Bound::Point(q) => {
            let (mut best, mut acc, mut where_) = (f64::INFINITY, 0.0, 0.0);
            for c in chain {
                for i in 0..=64 {
                    let t = i as f64 / 64.0;
                    let info = c.shape.edge_info()?;
                    let prm = info.first_param + (info.last_param - info.first_param) * if c.forward { t } else { 1.0 - t };
                    let dist = (c.shape.point_at(prm)? - q).length();
                    if dist < best {
                        best = dist;
                        where_ = acc + t * c.length;
                    }
                }
                acc += c.length;
            }
            where_
        }
        Bound::Plane(o, n) => {
            // (The first sign change of the distance to the plane, else the nearest approach.)
            let (mut best, mut acc, mut where_, mut prev): (f64, f64, f64, Option<(f64, f64)>) = (f64::INFINITY, 0.0, 0.0, None);
            let mut crossing = None;
            'chain: for c in chain {
                let info = c.shape.edge_info()?;
                for i in 0..=64 {
                    let t = i as f64 / 64.0;
                    let prm = info.first_param + (info.last_param - info.first_param) * if c.forward { t } else { 1.0 - t };
                    let d = (c.shape.point_at(prm)? - o).dot(n);
                    let at = acc + t * c.length;
                    if let Some((pd, pat)) = prev
                        && pd != 0.0
                        && (pd < 0.0) != (d < 0.0)
                    {
                        crossing = Some(pat + (at - pat) * pd / (pd - d));
                        break 'chain;
                    }
                    if d.abs() < best {
                        best = d.abs();
                        where_ = at;
                    }
                    prev = Some((d, at));
                }
                acc += c.length;
            }
            crossing.unwrap_or(where_)
        }
    })
}

/// A partial fillet's range along `edges`' chain (from its end nearest the origin corner): from, to and its length.
pub(super) fn partial_range(shape: &Shape, edges: &[usize], p: &Partial) -> FResult<(f64, f64, f64)> {
    let chain = chain_from(shape, edges, false, p.from_edge)?;
    let total: f64 = chain.iter().map(|c| c.length).sum();
    let a = bound_along(&chain, total, p.first)?;
    Ok(match p.second {
        Some(sb) => {
            let b = bound_along(&chain, total, sb)?;
            (a.min(b), a.max(b), total)
        }
        None if p.opposite => (a, total, total),
        None => (0.0, a, total),
    })
}

fn fail(why: impl std::fmt::Display) -> FeatureError {
    log::debug!("section blend: {why}");
    if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
        eprintln!("section blend: {why}");
    }
    FeatureError::new("Failed to fillet selections.")
}

/// One selected edge, oriented along the chain.
struct ChainEdge {
    index: usize,
    shape: Shape,
    /// Chain-oriented start and end points and length.
    start: DVec3,
    end: DVec3,
    length: f64,
    /// Whether the chain runs along the edge's own parameter direction.
    forward: bool,
}

/// Order the edges as one chain from the end with the smallest (x, y, z)
/// (Onshape's position 0 on a block's edge is its end nearest the origin).
/// Edges that don't form one chain keep their order, each its own piece.
/// An edge of a run (see [`chain_runs`]): its index, start, end, length, and whether it runs along its own parameter.
pub(super) type RunEdge = (usize, DVec3, DVec3, f64, bool);

/// `edges` as runs of connected edges, each from its own free end, in the run's order.
pub(super) fn chain_runs(shape: &Shape, edges: &[usize]) -> FResult<Vec<Vec<RunEdge>>> {
    let mut runs: Vec<Vec<RunEdge>> = Vec::new();
    for c in chain_ordered(shape, edges, true)? {
        let joined = runs.last().and_then(|r| r.last()).is_some_and(|l| (l.2 - c.start).length() < 1e-9);
        if !joined {
            runs.push(Vec::new());
        }
        runs.last_mut().expect("a run").push((c.index, c.start, c.end, c.length, c.forward));
    }
    Ok(runs)
}

fn chain(shape: &Shape, edges: &[usize]) -> FResult<Vec<ChainEdge>> {
    chain_ordered(shape, edges, false)
}

/// [`chain`]; with `own_ends` each of several chains starts from its own free end (the rolling balls' junctions), else
/// a later chain runs as its first edge does (the section route's run-ons read their ends so: qa's
/// rust-zero-solid-f197's Fillet 1, two straight edges).
fn chain_ordered(shape: &Shape, edges: &[usize], own_ends: bool) -> FResult<Vec<ChainEdge>> {
    chain_from(shape, edges, own_ends, None)
}

/// `p` on a 1 nm grid, the key free ends order by (x, then y, then z, compared exactly: a total order): mirrored free
/// ends' x agree only to rounding, which the platforms' maths libraries leave apart either way (c2-impeller-loft chained
/// a fillet's two mirrored concave rounds from opposite ends on macOS and Linux: 253 edges on one, 254 on the other).
fn grid_key(p: DVec3) -> (i64, i64, i64) {
    let q = |v: f64| (v / 1e-9).round() as i64;
    (q(p.x), q(p.y), q(p.z))
}

/// [`chain_ordered`] starting at `seed`'s free end where that edge ends the chain.
fn chain_from(shape: &Shape, edges: &[usize], own_ends: bool, seed: Option<usize>) -> FResult<Vec<ChainEdge>> {
    let mut items = Vec::new();
    for &i in edges {
        let e = shape.sub_shape(ShapeType::Edge, i)?;
        let info = e.edge_info()?;
        items.push((i, e, info.start, info.end, info.length));
    }
    let tol = 1e-9;
    let lt = |a: DVec3, b: DVec3| grid_key(a) < grid_key(b);
    let near = |a: DVec3, b: DVec3| (a - b).length() < tol;
    // Free ends: points used by exactly one edge.
    let ends: Vec<DVec3> = items.iter().flat_map(|it| [it.2, it.3]).collect();
    let count = |p: DVec3| ends.iter().filter(|q| near(**q, p)).count();
    let first_free = |left: &[(usize, Shape, DVec3, DVec3, f64)]| {
        left.iter().flat_map(|it| [it.2, it.3]).filter(|p| count(*p) == 1).fold(None, |m: Option<DVec3>, p| match m {
            Some(q) if !lt(p, q) => Some(q),
            _ => Some(p),
        })
    };
    // The free end of the first edge's run behind its start (a closed run: its start): a later chain starts there,
    // through its first edge as that edge runs (asm-scissor-lift's Fillet 13: a wall's outline began at a corner,
    // its edges before it a run of their own).
    // (Apart from the last run, from its free end nearer where the last run started, however its edges are oriented:
    // side by side, runs go the same way (asm-scissor-lift's Fillet 13 outlines); rust-zero-solid-f197's Fillet 1 ran
    // on into a slot once its second line came reversed.)
    let behind = |left: &[(usize, Shape, DVec3, DVec3, f64)], last: Option<DVec3>| {
        let walk = |from: DVec3| {
            let (mut p, mut used) = (from, vec![0]);
            while let Some((j, it)) = left.iter().enumerate().find(|(j, it)| !used.contains(j) && (near(it.2, p) || near(it.3, p))) {
                used.push(j);
                p = if near(it.2, p) { it.3 } else { it.2 };
            }
            let free = left.iter().flat_map(|it| [it.2, it.3]).filter(|q| near(*q, p)).count() == 1;
            free.then_some(p)
        };
        let Some(p) = walk(left[0].2) else { return left[0].2 };
        match (last, walk(left[0].3)) {
            (Some(l), Some(q)) if (q - l).length() < (p - l).length() - tol => q,
            _ => p,
        }
    };
    let seeded = seed.and_then(|e| items.iter().find(|it| it.0 == e)).and_then(|it| match (count(it.2) == 1, count(it.3) == 1) {
        (true, false) => Some(it.2),
        (false, true) => Some(it.3),
        _ => None,
    });
    let mut start = seeded.or_else(|| first_free(&items));
    let mut out: Vec<ChainEdge> = Vec::new();
    let mut run_start = None;
    let mut left = items;
    while !left.is_empty() {
        let at = match start.filter(|s| left.iter().any(|it| near(it.2, *s) || near(it.3, *s))) {
            Some(s) => s,
            None if own_ends => first_free(&left).unwrap_or(left[0].2),
            None if out.is_empty() => start.unwrap_or(left[0].2),
            None => behind(&left, run_start),
        };
        let pos = left.iter().position(|it| near(it.2, at) || near(it.3, at)).unwrap_or(0);
        let (index, shape, a, b, length) = left.remove(pos);
        let forward = near(a, at) || !near(b, at);
        let (s, e) = if forward { (a, b) } else { (b, a) };
        start = Some(e);
        if out.last().is_none_or(|l| !near(l.end, s)) {
            run_start = Some(s);
        }
        out.push(ChainEdge { index, shape, start: s, end: e, length, forward });
    }
    Ok(out)
}

/// `chain` with each closed loop of pieces the app shows as one edge as that edge, where a face along it is free-form: one
/// round all the way and one face, as live's (OCCT leaves a cone's cut in a free-form face in two smooth pieces, whose
/// rounds met 0.14 degrees apart).
fn whole_loops(shape: &Shape, chain: Vec<ChainEdge>, ef: &[Vec<u32>], faces: &[Shape]) -> FResult<Vec<ChainEdge>> {
    let free_form = |f: &u32| matches!(faces[*f as usize].face_surface(), Ok(k::Surface::BSpline { .. } | k::Surface::Bezier { .. }));
    let near = |a: DVec3, b: DVec3| (a - b).length() < 1e-9;
    let alike = |a: &ChainEdge, b: &ChainEdge| ef.get(a.index).is_some_and(|f| f.len() == 2 && Some(f) == ef.get(b.index));
    if !chain.windows(2).any(|w| near(w[0].end, w[1].start) && alike(&w[0], &w[1]) && ef[w[0].index].iter().any(free_form)) {
        return Ok(chain);
    }
    let shown = crate::regen::context::joined_pieces(shape);
    let mut out: Vec<ChainEdge> = Vec::new();
    let mut left = chain.into_iter().peekable();
    while let Some(first) = left.next() {
        let mut run = vec![first];
        while let Some(next) = left.next_if(|c| shown.get(c.index).is_some_and(|s| Some(s) == shown.get(run[0].index)) && alike(c, &run[0])) {
            run.push(next);
        }
        match one_loop(&run)? {
            Some(whole) => out.push(whole),
            None => out.extend(run),
        }
    }
    Ok(out)
}

/// The pieces of a closed loop smooth at every joint as one edge; none for any other run.
fn one_loop(run: &[ChainEdge]) -> FResult<Option<ChainEdge>> {
    if run.len() < 2 {
        return Ok(None);
    }
    for (i, c) in run.iter().enumerate() {
        let next = &run[(i + 1) % run.len()];
        if (c.end - next.start).length() > 1e-9 || tangent_dir(c, false)?.dot(tangent_dir(next, true)?) < 1.0 - 5e-7 {
            return Ok(None);
        }
    }
    let Ok(shape) = k::concat_edges(&run.iter().map(|c| c.shape.clone()).collect::<Vec<_>>()) else { return Ok(None) };
    let info = shape.edge_info()?;
    if (info.start - info.end).length() > 1e-9 {
        return Ok(None);
    }
    let Some(on) = run.iter().find(|c| (c.start - info.start).length() < 1e-9) else { return Ok(None) };
    let forward = shape.tangent_at(info.first_param)?.dot(tangent_dir(on, true)?) > 0.0;
    Ok(Some(ChainEdge { index: run[0].index, shape, start: info.start, end: info.start, length: info.length, forward }))
}

/// Std fillet.fs's partial fillet checks (getPath and the bounds), with
/// its messages: one open chain (or a closed one with two bounds), offsets
/// within the chain, two distinct bounds.
pub fn check_partial(shape: &Shape, edges: &[usize], p: &Partial) -> FResult<()> {
    let tol = 1e-9;
    let mut ends = Vec::new();
    for &i in edges {
        let info = shape.sub_shape(ShapeType::Edge, i)?.edge_info()?;
        ends.extend([info.start, info.end]);
    }
    if ends.iter().any(|a| ends.iter().filter(|b| (**b - *a).length() < tol).count() > 2) {
        return Err(FeatureError::new("Edges do not form a continuous path."));
    }
    let chain = chain_from(shape, edges, false, p.from_edge)?;
    if chain.windows(2).any(|w| (w[0].end - w[1].start).length() > tol) {
        return Err(FeatureError::new("Only one edge or one chain of tangent edges can be partially fillet."));
    }
    let closed = chain.first().zip(chain.last()).is_some_and(|(a, b)| (a.start - b.end).length() < tol);
    if closed && p.second.is_none() {
        return Err(FeatureError::new("Closed entity requires a second boundary point."));
    }
    let total: f64 = chain.iter().map(|c| c.length).sum();
    let parameter = |b: Bound, second: bool| -> FResult<Option<f64>> {
        let t = match b {
            Bound::Fraction(f) => f,
            Bound::Offset(d) => d / total,
            Bound::OffsetFromEnd(d) => (total - d) / total,
            Bound::Point(_) | Bound::Plane(..) => return Ok(None),
        };
        if matches!(b, Bound::Offset(_) | Bound::OffsetFromEnd(_)) && !(0.0..=1.0).contains(&t) {
            let field = if second { "endPartialOffset" } else { "startPartialOffset" };
            return Err(FeatureError { faulty: vec![field], ..FeatureError::new("Enter a value less than the length of the selected edge(s).") });
        }
        Ok(Some(t))
    };
    let a = parameter(p.first, false)?;
    if let Some(sb) = p.second
        && let (Some(a), Some(b)) = (a, parameter(sb, true)?)
        && ((a - b) * total).abs() < 1e-8
    {
        return Err(FeatureError::new("Boundary points cannot be equal."));
    }
    Ok(())
}

/// Directions at a point of an edge: into each face (perpendicular to the
/// edge) and toward each face's material, from the solid itself.
struct Frame {
    u: [DVec3; 2],
    m: [DVec3; 2],
    /// How far each face reaches from the edge along `u` (infinite: unknown).
    extent: [f64; 2],
    /// A convex round's corner out in the air: a face is free-form, and the tool's sides on it made OCCT's cut invalid.
    air: bool,
}

/// The length-weighted middle of a face's edges: where its area lies, roughly, without the centroid's integral.
fn boundary_middle(face: &Shape) -> Option<DVec3> {
    let (mut sum, mut w) = (DVec3::ZERO, 0.0);
    for e in face.edges() {
        let Ok(i) = e.edge_info() else { continue };
        let Ok(m) = e.point_at((i.first_param + i.last_param) / 2.0) else { continue };
        sum += (i.start + i.end + 2.0 * m) * (i.length / 4.0);
        w += i.length;
    }
    (w > 0.0).then(|| sum / w)
}

fn frame_at(body: &Shape, faces: [&Shape; 2], p: DVec3, tangent: DVec3, scale: f64) -> FResult<Frame> {
    // (Shorter steps where the part is narrower than one there: a 1 mm round's edges on a 1 m duct.)
    let step = |d: f64| frame_by_steps(body, faces, p, tangent, d);
    step(scale * 1e-4).or_else(|_| step(scale * 1e-5)).or_else(|_| step(scale * 1e-6))
}

fn frame_by_steps(body: &Shape, faces: [&Shape; 2], p: DVec3, tangent: DVec3, d: f64) -> FResult<Frame> {
    let mut u = [DVec3::ZERO; 2];
    let mut m = [DVec3::ZERO; 2];
    for i in 0..2 {
        let n = faces[i].normal_at_point(p)?.normalize();
        let dir = n.cross(tangent).normalize();
        let mut found = false;
        // Along the face: the side the face lies on (at a concave edge both
        // sides of the edge have material below them).
        let off_face = |su: f64| -> f64 {
            k::make_vertex(p + dir * (su * d)).and_then(|q| k::distance(&q, faces[i])).map_or(f64::INFINITY, |r| r.distance)
        };
        let off = [off_face(1.0), off_face(-1.0)];
        let sides: Vec<f64> = [1.0, -1.0].into_iter().zip(off).filter(|&(_, o)| o < d * 1e-3).map(|(su, _)| su).collect();
        // (Both off a curved face: the step along its tangent plane leaves it by ~d²/2R on its side, by ~d past the
        // edge: that side, without the centroid's area integral (cf-snap-hook's Fillet 5: 4 tori, 30 of its 66 ms).)
        let sides = match (sides.as_slice(), off.map(|o| o < d * 0.5)) {
            ([], [true, false]) => vec![1.0],
            ([], [false, true]) => vec![-1.0],
            _ => sides,
        };
        // (Undecided, both a step from a face's corner or both on it: the side its boundary's middle is on, else its
        // centroid's (an area integral: 1.07 s on c2-impeller-loft's Stroemungskanal face). A concave corner's section
        // went into the material otherwise: c2-extension-spring's Curvature fillet.)
        let side_of = |c: DVec3| ((c - p).dot(dir).abs() > d).then(|| (c - p).dot(dir).signum());
        let sides = match sides.as_slice() {
            [_] => sides,
            _ => match boundary_middle(faces[i]).and_then(side_of).or_else(|| faces[i].centroid().ok().and_then(side_of)) {
                Some(su) => vec![su],
                None => vec![1.0, -1.0],
            },
        };
        'search: for su in sides {
            for sn in [-1.0, 1.0] {
                let q = p + dir * (su * d) + n * (sn * d);
                if body.classify_point(q, d * 1e-3)? == k::PointClass::Inside {
                    u[i] = dir * su;
                    m[i] = n * sn;
                    found = true;
                    break 'search;
                }
            }
        }
        if !found {
            return Err(fail("could not orient a face at the edge"));
        }
    }
    Ok(Frame { u, m, extent: [f64::INFINITY; 2], air: false })
}

/// Whether face 0 of a frame takes side 1: an asymmetric round's radius goes on the face the edge, as it runs (`own`),
/// has on its left, as live's: a block's top back edge rounded 3 / 6 takes 3 on the top (c2-opt-fillet-partial-asym-
/// smooth's Fillet 2; flipped, c2-cov2-face-blend-partial-fillet's Fillet 2). Else `default`.
fn radius_first(spec: &BlendSpec, f: &Frame, own: DVec3, default: bool) -> bool {
    match spec.reference.is_none() && spec.sides.is_none() && spec.r1 != spec.r2 {
        true => (-f.m[0]).cross(own).dot(f.u[0]) > 0.0,
        false => default,
    }
}

/// Whether `spec` is a fillet's asymmetric round (two radii; not a face blend's or a chamfer's).
fn asymmetric(spec: &BlendSpec) -> bool {
    spec.section == Section::Circular && spec.r1 != spec.r2 && spec.width.is_none() && spec.sides.is_none() && spec.reference.is_none()
}

/// Setbacks along the two faces of a frame (face 0, face 1); `first_is_side1`
/// says which face is side 1 of a face blend.
fn setbacks(f: &Frame, spec: &BlendSpec, first_is_side1: bool) -> FResult<(f64, f64)> {
    let half = f.m[0].dot(f.m[1]).clamp(-1.0, 1.0).acos() / 2.0;
    if let Some(r) = spec.reference.as_ref().filter(|_| spec.section == Section::Chamfer) {
        if let Some((o_ref, o_other)) = r.offsets {
            let c = f.u[0].dot(f.u[1]).clamp(-1.0, 1.0);
            let sn = (1.0 - c * c).sqrt();
            if sn < 1e-9 {
                return Err(fail("the faces at the edge are tangent"));
            }
            let (on_ref, on_other) = ((o_other + o_ref * c) / sn, (o_ref + o_other * c) / sn);
            return Ok(if first_is_side1 { (on_ref, on_other) } else { (on_other, on_ref) });
        }
        let other = match r.angle {
            // The triangle edge - r1 point - chamfer's far end: its angle at the edge is the faces' angle.
            Some(a) => {
                let between = f.u[0].dot(f.u[1]).clamp(-1.0, 1.0).acos();
                if a + between >= std::f64::consts::PI - 1e-9 {
                    return Err(fail("the chamfer's angle doesn't meet the other face"));
                }
                spec.r1 * a.sin() / (a + between).sin()
            }
            None => spec.r2,
        };
        return Ok(if first_is_side1 { (spec.r1, other) } else { (other, spec.r1) });
    }
    let Some(sides) = &spec.sides else {
        return Ok(match spec.width {
            // A chamfer's distances lie along the faces.
            None if spec.section == Section::Chamfer => (spec.r1, spec.r2),
            Some(w) => {
                let s = w / (2.0 * half.cos());
                (s, s)
            }
            // An asymmetric round's ball sits each radius off the face the other radius is set back on (live USER-FLOW-3's
            // Fillet 1, 2 / 1 mm where the faces are 105 deg apart: 1.80 and 0.50; square, the radii themselves).
            None if asymmetric(spec) => {
                let c = f.u[0].dot(f.u[1]).clamp(-1.0, 1.0);
                let sn = (1.0 - c * c).sqrt();
                if sn < 1e-9 {
                    return Err(fail("the faces at the edge are tangent"));
                }
                let (d0, d1) = if first_is_side1 { (spec.r1, spec.r2) } else { (spec.r2, spec.r1) };
                let (s0, s1) = ((d0 + d1 * c) / sn, (d1 + d0 * c) / sn);
                if s0 <= 0.0 || s1 <= 0.0 {
                    return Err(fail("the faces at the edge are too open for the asymmetric round"));
                }
                (s0, s1)
            }
            None if first_is_side1 => (spec.r1 * half.tan(), spec.r2 * half.tan()),
            None => (spec.r2 * half.tan(), spec.r1 * half.tan()),
        });
    };
    let c = f.u[0].dot(f.u[1]).clamp(-1.0, 1.0);
    let sn = (1.0 - c * c).sqrt();
    if sn < 1e-9 {
        return Err(fail("the faces at the edge are tangent"));
    }
    let (mut d0, mut d1) = if spec.width.is_some() { (sides.ratio, 1.0) } else { (spec.r1, spec.r2) };
    if !first_is_side1 {
        std::mem::swap(&mut d0, &mut d1);
    }
    let (mut t0, mut t1) = ((d1 + d0 * c) / sn, (d0 + d1 * c) / sn);
    if let Some(w) = spec.width {
        let k = w / (f.u[0] * t0 - f.u[1] * t1).length().max(1e-300);
        (t0, t1) = (t0 * k, t1 * k);
    }
    let size = t0.abs().max(t1.abs()).max(1e-300);
    if t0 <= size * 1e-9 || t1 <= size * 1e-9 {
        return Err(FeatureError::new("Provided dimension is too small."));
    }
    Ok((t0, t1))
}

/// The section face at `p` (2D region between the corner, the tangent points
/// and the curve) and its three edges (corner → T1, curve, T2 → corner).
fn section_face(p: DVec3, f: &Frame, spec: &BlendSpec, first_is_side1: bool) -> FResult<(Shape, [Shape; 3], bool)> {
    let (wire, edges, convex) = section_wire(p, f, spec, first_is_side1)?;
    Ok((k::make_face_from_wire(&wire, true)?, edges, convex))
}

/// [`section_face`]'s outline only (a loft's sections: ThruSections reads their wires).
fn section_wire(p: DVec3, f: &Frame, spec: &BlendSpec, first_is_side1: bool) -> FResult<(Shape, [Shape; 3], bool)> {
    let convex = f.u[0].dot(f.m[1]) > 0.0;
    let cos_phi = f.m[0].dot(f.m[1]).clamp(-1.0, 1.0);
    let phi = cos_phi.acos();
    if phi < 1e-6 || phi > std::f64::consts::PI - 1e-6 {
        return Err(fail("the faces at the edge are tangent"));
    }
    let half = phi / 2.0;
    let (s1, s2) = setbacks(f, spec, first_is_side1)?;
    let (t1, t2) = (p + f.u[0] * s1, p + f.u[1] * s2);
    // A ball wider than a face: tangent to the other face, through the
    // cliff (that face's far edge).
    if spec.cliff && matches!(spec.section, Section::Circular) && (s1 - s2).abs() <= 1e-12 * s1.max(s2) && (s1 > f.extent[0] || s2 > f.extent[1]) {
        let i = if s1 > f.extent[0] { 0 } else { 1 };
        let j = 1 - i;
        if [s1, s2][j] > f.extent[j] {
            return Err(fail("the fillet is wider than both faces"));
        }
        let r = s1 / half.tan();
        let cliff = p + f.u[i] * f.extent[i];
        let w = if convex { f.m[j] } else { -f.m[j] } * r;
        let v = w - f.u[i] * f.extent[i];
        let b = f.u[j].dot(v);
        let disc = b * b - v.length_squared() + r * r;
        let s = if disc >= 0.0 { [-b + disc.sqrt(), -b - disc.sqrt()].into_iter().filter(|s| *s > 0.0 && *s <= [s1, s2][j] * (1.0 + 1e-9)).fold(f64::NAN, f64::max) } else { f64::NAN };
        if !s.is_finite() {
            return Err(fail("no cliff fillet fits"));
        }
        let t = p + f.u[j] * s;
        let c = t + w;
        let arc = k::make_arc_3pts(t, c + ((t - c) + (cliff - c)).normalize() * r, cliff)?;
        let edges = if j == 0 { [k::make_line(p, t)?, arc, k::make_line(cliff, p)?] } else { [k::make_line(p, cliff)?, arc, k::make_line(t, p)?] };
        return Ok((k::make_wire(&edges)?, edges, convex));
    }
    let curve = match spec.section {
        Section::Circular if (s1 - s2).abs() <= 1e-12 * s1.max(s2) => {
            let r = s1 / half.tan();
            let c = t1 + if convex { f.m[0] } else { -f.m[0] } * r;
            k::make_arc_3pts(t1, c + (p - c).normalize() * r, t2)?
        }
        Section::Circular => rational(t1, p, t2, half.cos())?,
        // (Rho 0, in FILLET_RHO_BOUNDS: the shoulder on the chord, the conic the chord itself.)
        Section::Conic(rho) if rho <= 0.0 => k::make_line(t1, t2)?,
        Section::Conic(rho) => rational(t1, p, t2, rho / (1.0 - rho))?,
        Section::Chamfer => k::make_line(t1, t2)?,
        Section::Curvature(m) => curvature_profile(p, t1, t2, m)?,
    };
    // (A chamfer as sections: its corner out in the air, so the tool's sides needn't lie on free-form faces; its line
    // run on a tenth past each face, so the faces cross only the chamfer, not where three of the tool's faces meet.)
    if spec.reference.is_some() && convex && matches!(spec.section, Section::Chamfer) {
        let run = (t1 - t2) * 0.1;
        let (a, b) = (t1 + run, t2 - run);
        let corner = p - (f.m[0] + f.m[1]).normalize() * s1.max(s2) * 1.2;
        let edges = [k::make_line(corner, a)?, k::make_line(a, b)?, k::make_line(b, corner)?];
        return Ok((k::make_wire(&edges)?, edges, convex));
    }
    let p = if (spec.reference.is_some() || f.air) && convex { p - (f.m[0] + f.m[1]).normalize() * s1.max(s2) } else { p };
    let edges = [k::make_line(p, t1)?, curve, k::make_line(t2, p)?];
    Ok((k::make_wire(&edges)?, edges, convex))
}

/// The tightest bend (one over the radius) along an edge; 0 along a line.
fn tightest_bend(edge: &Shape) -> FResult<f64> {
    let info = edge.edge_info()?;
    if matches!(info.curve, k::Curve::Line { .. }) {
        return Ok(0.0);
    }
    let pts = (0..=32).map(|j| edge.point_at(info.first_param + (info.last_param - info.first_param) * j as f64 / 32.0)).collect::<Result<Vec<_>, _>>()?;
    let bends = pts.windows(3).map(|w| {
        let (a, b) = (w[1] - w[0], w[2] - w[1]);
        2.0 * a.cross(b).length() / (a.length() * b.length() * (w[2] - w[0]).length())
    });
    Ok(bends.filter(|x| x.is_finite()).fold(0.0, f64::max))
}

/// A folding piece's three-sided corner (live c2-body-draft-naming's Fillet 2 across Fillet 1's end): where its
/// neighbours' contacts on the face it doesn't fold on end at the joints (A, B), and where their contacts on the face it
/// folds on meet (C, their lines' closest point). `before` and `after`: stations just inside the neighbours; `start` and
/// `end`: the folding piece's own frames there.
fn pinch_corner(spec: &BlendSpec, side: usize, before: &(DVec3, Frame, bool, DVec3), after: &(DVec3, Frame, bool, DVec3), [start, end]: [&Frame; 2], scale: f64) -> FResult<Option<[DVec3; 3]>> {
    let contacts = |(p, fr, first, _): &(DVec3, Frame, bool, DVec3), own: &Frame| -> FResult<Option<(DVec3, DVec3)>> {
        let s = setbacks(fr, spec, *first)?;
        let at = |j: usize| *p + fr.u[j] * [s.0, s.1][j];
        Ok((0..2).find(|&j| fr.m[j].dot(own.m[side]) > 1.0 - 1e-6).map(|j| (at(j), at(1 - j))))
    };
    let (Some((a1, a)), Some((a2, b))) = (contacts(before, start)?, contacts(after, end)?) else { return Ok(None) };
    let (d1, d2) = (before.3, after.3);
    let (dd, w) = (d1.dot(d2), a1 - a2);
    let denom = 1.0 - dd * dd;
    if denom < 1e-6 {
        return Ok(None);
    }
    let t = (dd * d2.dot(w) - d1.dot(w)) / denom;
    let s = (d2.dot(w) - dd * d1.dot(w)) / denom;
    let (q1, q2) = (a1 + d1 * t, a2 + d2 * s);
    Ok((q1.distance(q2) < scale * 1e-7).then_some([a, b, (q1 + q2) / 2.0]))
}

/// Onshape's curvature-continuous blend section (live G11, exact): a quintic
/// B-spline, knots 0⁶ ½² 1⁶, from tangent point `a` to `b` around `corner`.
/// In units of the setbacks along the two faces, the control points are
/// (1,0) (1−0.3m,0) (1−0.6m,0) (u,v) (v,u) (0,1−0.6m) (0,1−0.3m) (0,1): the
/// first three on a face make it G2 to the face, u = ⅔(1−m), and v puts the
/// midpoint at (1−m)/2 from the corner on each face; when that would leave
/// the face, v stays at 0.001 and u keeps the midpoint (m = 0.8).
pub fn curvature_profile(corner: DVec3, a: DVec3, b: DVec3, m: f64) -> FResult<Shape> {
    if !(0.0..1.0).contains(&m) {
        return Err(fail("curvature magnitude out of range"));
    }
    let (da, db) = (a - corner, b - corner);
    let at = |x: f64, y: f64| corner + da * x + db * y;
    // Weights of the control points at t = ½: 1/8, 3/8, 3/8, 1/8 (points 2..5).
    let mid = (1.0 - m) / 2.0;
    let mut p2 = 1.0 - 0.6 * m;
    let mut u = 2.0 / 3.0 * (1.0 - m);
    let mut v = (mid - 0.125 * p2 - 0.375 * u) / 0.375;
    if v < 0.001 {
        v = 0.001;
        u = (mid - 0.125 * p2 - 0.375 * v) / 0.375;
    }
    // Above 0.8 Parasolid moves the third points too (live "kern (10-24
    // 00:30) curvature section": exact poles at 0.8 / 0.9 / 0.95 / 0.99, in
    // setbacks (p2, v) below; the second points stay at 1 − 0.3m and the
    // midpoint at (1−m)/2). The rule behind them isn't known: p2 and v are
    // interpolated between those, u keeps the midpoint; above 0.99 the inner
    // points close in on the corner with 1 − m.
    const HIGH: [(f64, f64, f64); 4] = [(0.8, 0.52, 0.001), (0.9, 0.3670668738876986, 0.0013922239490643808), (0.95, 0.1615265245644751, 0.0005127210380370142), (0.99, 0.01073877481929723, 0.0031029341051257)];
    if m > HIGH[0].0 {
        (p2, v) = match HIGH.windows(2).find(|w| m <= w[1].0) {
            Some(w) => {
                let f = (m - w[0].0) / (w[1].0 - w[0].0);
                (w[0].1 + (w[1].1 - w[0].1) * f, w[0].2 + (w[1].2 - w[0].2) * f)
            }
            None => {
                let k = (1.0 - m) / (1.0 - HIGH[3].0);
                (HIGH[3].1 * k, HIGH[3].2 * k)
            }
        };
        u = (mid - 0.125 * p2) / 0.375 - v;
    }
    let pts = [at(1.0, 0.0), at(1.0 - 0.3 * m, 0.0), at(p2, 0.0), at(u, v), at(v, u), at(0.0, p2), at(0.0, 1.0 - 0.3 * m), at(0.0, 1.0)];
    Ok(k::make_bspline(&pts, None, &[0.0, 0.5, 1.0], &[6, 2, 6], 5, false)?)
}

fn rational(a: DVec3, corner: DVec3, b: DVec3, w: f64) -> FResult<Shape> {
    if w.is_nan() || w <= 0.0 {
        return Err(fail("degenerate conic"));
    }
    Ok(k::make_bspline(&[a, corner, b], Some(&[1.0, w, 1.0]), &[0.0, 1.0], &[3, 3], 2, false)?)
}

/// The cubic spline edge through `points` at even parameters: a loft's sections made this way share their knots. (By chord
/// length each brought its own, a side through 62 of them 1308 poles: 2 s of c2-config-parts-linear-rail's round at 2 mm.)
fn even_spline(points: &[DVec3]) -> FResult<Shape> {
    let last = (points.len() - 1) as f64;
    let params: Vec<f64> = (0..points.len()).map(|i| i as f64 / last).collect();
    let rows: Vec<[DVec4; 3]> = points.iter().map(|p| [p.extend(1.0); 3]).collect();
    let (poles, full) = corner::interpolate(&params, &rows)?;
    let (mut knots, mut mults): (Vec<f64>, Vec<u32>) = (Vec::new(), Vec::new());
    for u in full {
        if knots.last() == Some(&u) {
            *mults.last_mut().expect("a knot") += 1;
        } else {
            knots.push(u);
            mults.push(1);
        }
    }
    let poles: Vec<DVec3> = poles.iter().map(|p| p[0].truncate()).collect();
    Ok(k::make_bspline(&poles, None, &knots, &mults, 3, false)?)
}

/// A two-section loft's sections copied, the loft through them on its own: it raises their tolerance (trunk-hanger
/// "1.5": a junction's section, lofted by both its edges, left at 6.3 um). Longer lofts leave theirs as they were; copying
/// theirs too doubled cli-draft-hang's Fillet 4 (1.16 to 2.5 s).
fn own_sections(secs: &[Shape]) -> FResult<Vec<Shape>> {
    if secs.len() > 2 {
        return Ok(secs.to_vec());
    }
    secs.iter().map(|s| Ok(s.transformed(&k::Transform::Translate(DVec3::ZERO))?)).collect()
}

/// Names of the tool faces: the swept curve is the fillet face (`Blend(edge)`);
/// caps and the faces on the supports are generated by the edge.
fn tool_names(feature: crate::reference::FeatureId, tool: &k::OpResult, profile: &Shape, curve: &Shape, edge: &Name) -> Vec<Name> {
    let n = tool.shape.count(ShapeType::Face);
    let blend = Arc::new(TopoName::face(feature, Role::Blend(edge.clone())));
    let generated = Arc::new(TopoName::face(feature, Role::Generated(edge.clone())));
    let curve_faces: Vec<u32> = profile
        .index_of(curve, ShapeType::Edge)
        .map(|i| tool.history.generated(0, ShapeType::Edge, i as u32).into_iter().filter(|g| g.0 == ShapeType::Face).map(|g| g.1).collect())
        .unwrap_or_default();
    (0..n as u32).map(|i| if curve_faces.contains(&i) { blend.clone() } else { generated.clone() }).collect()
}

/// A revolved tool whose round meets its flat side on the part's face where the part's edges there leave the circle a
/// little, along the round's surface (a wall crossing the floor the round rests on: c2-impeller-loft's Fillet Bohrungssitz
/// Ansaugflasch, a blade's 1.1 mm edge 34 um inside the circle, 0.3 um off the round): those two faces bounded by the
/// part's edges there instead, so the cut meets them exactly (OCCT's cut by the circle left the part as it was, its fuzzy
/// retries took 0.5 s and cut 0.33 mm³ more than the tools hold). The tool as it was where it has no such edge or the
/// faces don't close up.
fn on_part_edges(part: &Shape, tool: Shape, names: Vec<Name>, scale: f64) -> (Shape, Vec<Name>) {
    let tol = scale * 1e-7;
    let rebuilt = || -> FResult<Option<(Shape, Vec<Name>)>> {
        let faces = tool.faces();
        let ef = tool.edge_faces()?;
        let mut part_edges = None;
        for (ei, e) in tool.edges().iter().enumerate() {
            let Some([a, b]) = ef.get(ei).and_then(|f| <[u32; 2]>::try_from(f.as_slice()).ok()) else { continue };
            let (flat, round) = match (faces[a as usize].is_planar(), faces[b as usize].is_planar()) {
                (true, false) => (a as usize, b as usize),
                (false, true) => (b as usize, a as usize),
                _ => continue,
            };
            let info = e.edge_info()?;
            let k::Curve::Circle { center, axis, x_dir, radius } = info.curve else { continue };
            let n = axis.normalize();
            let y = n.cross(x_dir);
            let on_plane = |q: DVec3| (q - center).dot(n).abs() <= tol;
            let on_circle = |q: DVec3| on_plane(q) && ((q - center - n * (q - center).dot(n)).length() - radius).abs() <= tol;
            // (The circle's parameter is its angle from `x_dir`, from its first parameter on.)
            let angle = |q: DVec3| {
                let v = q - center;
                info.first_param + (v.dot(y).atan2(v.dot(x_dir)) - info.first_param).rem_euclid(std::f64::consts::TAU)
            };
            let part_edges = part_edges.get_or_insert_with(|| part.edges());
            let mut spans: Vec<(f64, f64, Shape)> = Vec::new();
            for p in part_edges.iter() {
                let Ok(j) = p.edge_info() else { continue };
                if matches!(j.curve, k::Curve::Circle { .. }) || !on_circle(j.start) || !on_circle(j.end) || (j.start - j.end).length() <= tol {
                    continue;
                }
                let pts: Vec<DVec3> = (1..16).filter_map(|k| p.point_at(j.first_param + (j.last_param - j.first_param) * k as f64 / 16.0).ok()).collect();
                let on_round = |q: DVec3| on_plane(q) && k::make_vertex(q).and_then(|v| k::distance(&v, &faces[round])).is_ok_and(|d| d.distance <= scale * 1e-5);
                if pts.len() < 15 || !pts.iter().all(|&q| on_round(q)) {
                    continue;
                }
                let (s0, s1) = (angle(j.start).min(angle(j.end)), angle(j.start).max(angle(j.end)));
                // (Its middle between its ends' angles: an edge over the circle's seam is left alone.)
                let m = angle(pts[7]);
                if m <= s0 || m >= s1 || s1 > info.last_param + 1e-9 {
                    continue;
                }
                spans.push((s0, s1, p.clone()));
            }
            if spans.is_empty() {
                continue;
            }
            spans.sort_by(|a, b| a.0.total_cmp(&b.0));
            let gap = tol / radius;
            let mut pieces = Vec::new();
            let mut at = info.first_param;
            for (s0, s1, p) in spans {
                if s0 < at - gap {
                    return Ok(None);
                }
                if s0 - at > gap {
                    pieces.push(k::make_arc(center, axis, x_dir, radius, at, s0)?);
                }
                pieces.push(p);
                at = s1;
            }
            if info.last_param - at > gap {
                pieces.push(k::make_arc(center, axis, x_dir, radius, at, info.last_param)?);
            }
            let flat_face = k::face_with_edge_replaced(&faces[flat], e, &pieces)?;
            let round_face = k::face_with_edge_replaced(&faces[round], e, &pieces)?;
            let parts: Vec<Shape> = faces.iter().enumerate().map(|(i, f)| if i == flat { flat_face.clone() } else if i == round { round_face.clone() } else { f.clone() }).collect();
            let sewn = k::sew(&parts, scale * 1e-8, true)?.shape;
            let (Some(solid), true) = (sewn.solids().into_iter().next(), sewn.count(ShapeType::Solid) == 1) else { return Ok(None) };
            let (v0, v1) = (tool.volume()?, solid.volume()?);
            if !solid.is_valid() || (v1 - v0).abs() > 1e-4 * v0.abs() {
                return Ok(None);
            }
            // (Each face named as the tool's face it lies on.)
            let mut new_names = Vec::new();
            for f in solid.faces() {
                let q = super::helpers_a::point_on_face_estimate(&f).ok_or_else(|| fail("a face with no point"))?;
                let Some(i) = faces.iter().position(|g| g.contains_point(q, scale * 1e-6).unwrap_or(false)) else { return Ok(None) };
                new_names.push(names[i].clone());
            }
            return Ok(Some((solid, new_names)));
        }
        Ok(None)
    };
    match rebuilt() {
        Ok(Some(r)) => r,
        _ => (tool, names),
    }
}

/// A run-on round's pieces to fuse, and the faces to rebuild on their extensions first (index, extended face).
type RunOn = (Vec<NamedShape>, Vec<(usize, Shape)>);
/// Where two concave rounds meet: the centre of the ball touching all three faces, and each round's (chain index, wall
/// face).
type Mitre = (DVec3, [(usize, usize); 2]);

/// A concave round's tool run on past the free ends of its edge `from`..`to` ([`BlendSpec::overflow`]): the pieces of it inside every
/// face its run-on pieces meet (supports aside), each face extended, named as the tool's faces they lie on; and the
/// free-form faces among those, each extended only where the run-on needs it (its index, the extended face): the body's
/// face is rebuilt on that before the fuse, so the round's piece on it merges with it (live extends the face the
/// round runs onto: c2-hunting-knife's grind face).
fn trimmed_run_on(shape: &Shape, (supports, [from, to]): ([usize; 2], [DVec3; 2]), (tool, names): (Shape, Vec<Name>), generated: &Name, run_on: &[Shape], len: f64, scale: f64) -> FResult<RunOn> {
    let tol = scale * 1e-7;
    let bb = shape.bounding_box(false)?;
    // The run-on's points over the body (beyond its box another face trims it).
    let mut points = Vec::new();
    for piece in run_on {
        for e in piece.edges() {
            let info = e.edge_info()?;
            for i in 0..=16 {
                let q = e.point_at(info.first_param + (info.last_param - info.first_param) * i as f64 / 16.0)?;
                if q.cmpge(bb.min - DVec3::splat(tol)).all() && q.cmple(bb.max + DVec3::splat(tol)).all() {
                    points.push(q);
                }
            }
        }
    }
    let mut walls = Vec::new();
    let mut refaced = Vec::new();
    // (Boxes first: a distance to each of the knife's faces took 100 ms of its Fillet 2.)
    let boxes: Vec<k::BoundingBox> = run_on.iter().filter_map(|p| p.bounding_box(false).ok()).collect();
    let near_box = |f: &Shape| f.bounding_box(false).map_or(true, |b| boxes.iter().any(|r| (b.min - DVec3::splat(tol)).cmple(r.max).all() && r.min.cmple(b.max + DVec3::splat(tol)).all()));
    // (The faces it meets in parallel: a distance to a free-form face takes ms.)
    use rayon::prelude::*;
    let body_faces = shape.faces();
    let legacy = k::kernel_legacy();
    let met: Vec<bool> = body_faces
        .par_iter()
        .enumerate()
        .map(|(i, f)| !supports.contains(&i) && near_box(f) && k::with_kernel_legacy(legacy.clone(), || {
            let (b, mesh) = (f.bounding_box(false).ok(), FaceMesh::new());
            run_on.iter().any(|p| touches(f, b, &mesh, p, tol))
        }))
        .collect();
    for (i, f) in body_faces.iter().enumerate() {
        if !met[i] {
            continue;
        }
        if matches!(f.face_surface()?, k::Surface::BSpline { .. }) {
            let ext = k::extend_face_part_over(f, &points, 0.05 * len)?;
            refaced.push((i, ext.clone()));
            walls.push(ext);
        } else {
            walls.push(k::extend_face(f, 2.0 * len)?);
        }
    }
    if walls.is_empty() {
        return Ok((vec![NamedShape::new(tool, names)], refaced));
    }
    let pieces = k::split(std::slice::from_ref(&tool), &walls, &k::BooleanOptions::default())?.shape.solids();
    let inside = |q: DVec3| walls.iter().all(|w| w.project_point(q).is_ok_and(|pr| w.normal_at_point(q).is_ok_and(|n| (q - pr.point).dot(n) < 0.0)));
    let faces = tool.faces();
    let on = |f: &Shape| -> Name {
        let q = super::helpers_a::point_on_face_estimate(f);
        q.and_then(|q| faces.iter().zip(&names).find(|(t, _)| t.contains_point(q, scale * 1e-6).unwrap_or(false))).map_or_else(|| generated.clone(), |(_, n)| n.clone())
    };
    let mut kept = Vec::new();
    for piece in pieces {
        if !inside(piece.centroid_estimate()?) {
            continue;
        }
        let piece_names = piece.faces().iter().map(on).collect();
        kept.push(NamedShape::new(piece, piece_names));
    }
    // (Kept only inside a thin rib the round runs through, off its edge: nothing of the round either.)
    let on_edge = |p: &NamedShape| (1..8).any(|i| p.shape.classify_point(from.lerp(to, i as f64 / 8.0), scale * 1e-6).is_ok_and(|c| c != k::PointClass::Outside));
    if !kept.iter().any(on_edge) {
        return Err(fail("nothing of the round is inside the faces past its ends"));
    }
    Ok((kept, refaced))
}

/// Concave rounds' tools without the pieces of them that `part`'s walls close off from every rounded edge and every other
/// tool, as the inside of a tube standing in the round (rust-zero-solid-f197's Fillet 1); none where there is no such piece.
/// Not looked for in a lofted tool: c2-loft-paths-guides' round fused once more took 170 s to fail again.
fn reached(part: &Shape, tools: &[NamedShape], chain: &[ChainEdge], scale: f64) -> Option<Vec<NamedShape>> {
    let tol = scale * 1e-7;
    let ends: Vec<DVec3> = chain.iter().flat_map(|c| c.shape.vertices()).filter_map(|v| v.vertex_point().ok()).collect();
    let at_ends = |f: &Shape| f.vertices().iter().filter_map(|v| v.vertex_point().ok()).any(|p| ends.iter().any(|q| (p - *q).length() <= tol));
    let mut away: Option<Vec<k::BoundingBox>> = None;
    let mut out = tools.to_vec();
    let mut changed = false;
    for (i, t) in tools.iter().enumerate() {
        if !t.shape.faces().iter().all(plain_face) {
            continue;
        }
        let Ok(tb) = t.shape.bounding_box(true) else { continue };
        let (lo, hi) = (tb.min + DVec3::splat(tol), tb.max - DVec3::splat(tol));
        let away = away.get_or_insert_with(|| part.faces().iter().filter(|f| !at_ends(f)).filter_map(|f| f.bounding_box(true).ok()).collect());
        if !away.iter().any(|b| b.min.cmplt(hi).all() && lo.cmplt(b.max).all()) {
            continue;
        }
        let Ok(rest) = k::cut(&t.shape, part) else { continue };
        let pieces = rest.shape.solids();
        if pieces.len() < 2 {
            continue;
        }
        let near = |p: &Shape, s: &Shape| k::distance(p, s).map_or(true, |d| d.distance <= tol);
        let (kept, closed_off): (Vec<Shape>, Vec<Shape>) = pieces
            .into_iter()
            .partition(|p| chain.iter().any(|c| near(p, &c.shape)) || tools.iter().enumerate().any(|(j, o)| j != i && near(p, &o.shape)));
        if kept.is_empty() || closed_off.is_empty() {
            continue;
        }
        // (The pieces outside the part, not the tool less its closed-off ones: its walls through the tube's stayed open.)
        let less = match &kept[..] {
            [one] => one.clone(),
            _ => Shape::compound(&kept),
        };
        let faces = t.shape.faces();
        let names = less
            .faces()
            .iter()
            .map(|f| {
                let q = super::helpers_a::point_on_face_estimate(f);
                let own = q.and_then(|q| faces.iter().zip(&t.names.faces).find(|(g, _)| g.contains_point(q, scale * 1e-6).unwrap_or(false)));
                own.or_else(|| faces.iter().zip(&t.names.faces).next()).map(|(_, n)| n.clone())
            })
            .collect::<Option<Vec<Name>>>();
        if let Some(names) = names {
            out[i] = NamedShape::new(less, names);
            changed = true;
        }
    }
    changed.then_some(out)
}

/// Whether concave rounds fused at once may have closed off a piece of a tool: no whole part, or one face of a tool in
/// pieces that neither the rounds nor the faces they lie on (`supports`) join.
fn may_be_closed_off(s: &Shape, names: &[Name], tools: &[NamedShape], supports: &[Name]) -> FResult<bool> {
    if s.count(ShapeType::Solid) != 1 || s.open_edges()? > 0 {
        return Ok(true);
    }
    let made: Vec<&Name> = tools.iter().flat_map(|t| &t.names.faces).collect();
    let round: Vec<bool> = names.iter().map(|n| made.iter().copied().chain(supports).any(|f| n.descends_from(f))).collect();
    let mut group: Vec<usize> = (0..names.len()).collect();
    for fs in s.edge_faces()? {
        let [a, b] = fs[..] else { continue };
        let (a, b) = (a as usize, b as usize);
        if round.get(a) == Some(&true) && round.get(b) == Some(&true) && group[a] != group[b] {
            let (from, to) = (group[a], group[b]);
            group.iter_mut().filter(|g| **g == from).for_each(|g| *g = to);
        }
    }
    let apart = |f: &Name| {
        let mut own = names.iter().zip(&group).filter(|(n, _)| n.descends_from(f)).map(|(_, g)| g);
        own.next().is_some_and(|first| own.any(|g| g != first))
    };
    Ok(made.into_iter().any(apart))
}

/// A surface's round: its faces less what each tool covers, with the tools' faces off the sheet between them sewn in
/// (a Boolean can't add a solid tool to a sheet: c2-surf-workshop-mutualtrim's Fillet 1, the round of the edge where
/// its two trimmed surfaces meet, live's 3/6/4 sheet).
fn sheet_blend(ev: &EvalCtx, sheet: &NamedShape, tools: Vec<NamedShape>, rounded: &[Shape], scale: f64) -> FResult<NamedShape> {
    let near = scale * 1e-4;
    let on_sheet = |p: DVec3| k::make_vertex(p).is_ok_and(|v| k::distance(&v, &sheet.shape).is_ok_and(|d| d.distance <= near));
    // The tools' faces that don't lie on the sheet (the rounds), and their edges that do (the touch curves).
    let mut rounds: Vec<(Shape, Name)> = Vec::new();
    let mut touches: Vec<Shape> = Vec::new();
    for t in &tools {
        for (f, n) in t.shape.faces().into_iter().zip(&t.names.faces) {
            let Ok([u0, u1, v0, v1]) = f.uv_bounds() else { continue };
            let inside = [(0.5, 0.5), (0.25, 0.5), (0.75, 0.5), (0.5, 0.25), (0.5, 0.75)].iter().filter_map(|(a, b)| f.point_at_uv(u0 + (u1 - u0) * a, v0 + (v1 - v0) * b).ok());
            if inside.clone().all(on_sheet) {
                continue;
            }
            for e in f.edges() {
                let Ok(i) = e.edge_info() else { continue };
                if [0.25, 0.5, 0.75].iter().filter_map(|x| e.point_at(i.first_param + (i.last_param - i.first_param) * x).ok()).all(on_sheet) && !touches.iter().any(|t| t.is_same(&e)) {
                    touches.push(e);
                }
            }
            rounds.push((f, n.clone()));
        }
    }
    if rounds.is_empty() || touches.is_empty() {
        return Err(fail("a sheet's round with no face off the sheet"));
    }
    // The sheet split along the touch curves; its pieces along the rounded edges (between them and the curves) dropped.
    // (Within twice the touch curves' distance from it: a loft's edge only approximates its curve on the face.)
    let split = k::split_on(&sheet.shape, &touches, 2.0 * near)?;
    let split_names = ev.name_result(&[&sheet.names], &split.history, &split.shape, &BTreeMap::new(), None);
    let mut parts = Vec::new();
    let mut part_names = Vec::new();
    for (f, n) in split.shape.faces().into_iter().zip(split_names) {
        let along = |e: &Shape| e.edge_info().is_ok_and(|i| e.point_at(0.5 * (i.first_param + i.last_param)).is_ok_and(|q| k::make_vertex(q).is_ok_and(|v| rounded.iter().any(|r| k::distance(&v, r).is_ok_and(|d| d.distance <= near)))));
        if f.edges().iter().any(along) {
            continue;
        }
        part_names.push(crate::regen::eval::names_for(&f, vec![n]));
        parts.push(f);
    }
    for (f, n) in rounds {
        part_names.push(crate::regen::eval::names_for(&f, vec![n]));
        parts.push(f);
    }
    // (At the tools' sides' distance from the sheet: a loft only approximates the faces it lies on.)
    let sewn = k::sew(&parts, 2.0 * near, false)?;
    if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
        eprintln!("section blend: sheet: {} touch curves, split faces {}, kept {}, sewn valid {} shells {} faces {}", touches.len(), split.shape.faces().len(), parts.len(), sewn.shape.is_valid(), sewn.shape.count(ShapeType::Shell), sewn.shape.faces().len());
    }
    if sewn.shape.count(ShapeType::Shell) != 1 || !sewn.shape.is_valid() {
        return Err(fail("a sheet's round that didn't sew into one surface"));
    }
    let names = ev.name_result(&part_names.iter().collect::<Vec<_>>(), &sewn.history, &sewn.shape, &BTreeMap::new(), None);
    Ok(NamedShape::new(sewn.shape, names))
}

/// Whether the run-on piece `p` touches face `f` (within `tol`): a vertex of it first (its distance to the grind face
/// took 6 ms of c2-hunting-knife's Fillet 2), only those within `f`'s box `b` (116 vertex distances, 9 ms each, of
/// c2-impeller-loft's Fillet 3), then the faces' meshes before an exact distance (the blade face's distance to a
/// run-on took 140-200 ms of it), `f`'s mesh made once in `mesh` for all the run-ons it's tried against (its blade
/// faces' took 10-18 ms each time).
fn touches(f: &Shape, b: Option<k::BoundingBox>, mesh: &FaceMesh, p: &Shape, tol: f64) -> bool {
    let in_box = |v: &Shape| b.is_none_or(|b| v.vertex_point().is_ok_and(|q| (b.min - DVec3::splat(tol)).cmple(q).all() && q.cmple(b.max + DVec3::splat(tol)).all()));
    if p.vertices().iter().any(|v| in_box(v) && k::distance(v, f).is_ok_and(|d| d.distance <= tol)) {
        return true;
    }
    let meshed = mesh.get_or_init(|| {
        let d = (1e-3 * b.or_else(|| f.bounding_box(false).ok()).map_or(0.0, |b| b.diagonal())).max(10.0 * tol);
        k::touch_mesh(f, d).ok().map(|m| (m, d))
    });
    match meshed {
        Some((m, d)) => k::touching_meshed(m, *d, p, tol),
        None => k::touching(f, p, tol),
    }
    .unwrap_or(false)
}

/// A face's mesh for [`touches`] (a copy of the face carrying it, and its deflection), made when first needed.
type FaceMesh = std::sync::OnceLock<Option<(Shape, f64)>>;

/// A convex round's tool with its run-on pieces past its edge's free ends (each with the edge's end and the way out).
struct RunOnTool {
    tool: Shape,
    names: Vec<Name>,
    supports: [usize; 2],
    generated: Name,
    run_on: Vec<(Shape, DVec3, DVec3)>,
    len: f64,
    /// The edge's middle.
    mid: DVec3,
}

/// Convex rounds' tools run on past their edges' free ends, cut back at each end by the faces the run-on meets there,
/// in the order it meets them, each extended, until the tool's middle no longer reaches the run-on's tip: the round
/// ends on those faces' extensions, as live's (c2-impeller-loft's Fillet 3: on the housing's face at the far end).
/// Faces met only past the first that close it never cut (an extended bore cylinder beyond the far end ran along the
/// whole tool). An end whose first face doesn't span the tool runs into a corner: the rounds there lose only what is
/// behind every face of the corner (that face and its neighbours along the rounds' faces), for all the rounds at
/// once (the impeller's near end: two rounds meeting in a ridge end on the collar's two chamfer faces and its x 5 face).
/// With whether a run-on ran into a corner.
fn closed_run_on((body_faces, tight): (&[Shape], &[std::sync::OnceLock<Option<k::BoundingBox>>]), ef: &[Vec<u32>], tools: Vec<RunOnTool>, scale: f64) -> FResult<(RunOn, bool)> {
    let tol = scale * 1e-7;
    let corner_reach = |b: k::BoundingBox, q: DVec3, out: DVec3, far: bool| -> f64 {
        let cs = (0..8).map(|i| DVec3::new(if i & 1 == 0 { b.min.x } else { b.max.x }, if i & 2 == 0 { b.min.y } else { b.max.y }, if i & 4 == 0 { b.min.z } else { b.max.z }));
        if far { cs.map(|c| (c - q).dot(out)).fold(f64::MIN, f64::max) } else { cs.map(|c| (c - q).dot(out)).fold(f64::MAX, f64::min) }
    };
    // (Tight boxes: a B-spline face's loose box follows its poles, past where a wall cut the piece.)
    let reach = |s: &Shape, q: DVec3, out: DVec3| s.bounding_box(true).map_or(0.0, |b| corner_reach(b, q, out, true));
    // (Each body face's boxes once, not again for every run-on: c2-impeller-loft's Fillet 3 took 280 of them.)
    let loose: Vec<Option<k::BoundingBox>> = body_faces.iter().map(|f| f.bounding_box(false).ok()).collect();
    let tight_of = |i: usize| *tight[i].get_or_init(|| body_faces[i].bounding_box(true).ok());
    let meshes: Vec<FaceMesh> = body_faces.iter().map(|_| FaceMesh::new()).collect();
    // (A point inside a solid without its area integral where its box's middle is one: B-spline and offset faces made
    // c2-impeller-loft's Fillet 3's tools' and cells' centroids 0.6 of its 4 s.)
    let inner = |s: &Shape| -> FResult<DVec3> {
        let Ok(b) = s.bounding_box(true) else { return Ok(s.centroid()?) };
        let c = b.center();
        if s.classify_point(c, tol)? == k::PointClass::Inside {
            return Ok(c);
        }
        // (Else the middle of the widest span inside along a line through the box's middle.)
        let d = b.diagonal().max(tol);
        let mut best: Option<(f64, DVec3)> = None;
        for dir in [DVec3::X, DVec3::Y, DVec3::Z] {
            let start = c - dir * d;
            let mut ts: Vec<f64> = s.line_crossings(start, dir, 2.0 * d)?.into_iter().map(|x| x.0).collect();
            ts.sort_by(f64::total_cmp);
            for w in ts.windows(2) {
                let q = start + dir * (0.5 * (w[0] + w[1]));
                if w[1] - w[0] > best.map_or(0.0, |x| x.0) && s.classify_point(q, tol)? == k::PointClass::Inside {
                    best = Some((w[1] - w[0], q));
                }
            }
        }
        match best {
            Some((_, q)) => Ok(q),
            None => Ok(s.centroid()?),
        }
    };
    // (Any point inside a cell, for which side of the walls it is on: on a line across a face's inner point along
    // its normal, not inner's widest span through the box's middle (tight boxes and three lines: 60 ms of
    // c2-impeller-loft's Fillet 3's corner cells).)
    let some_inside = |s: &Shape| -> FResult<DVec3> {
        let d = s.bounding_box(false).map_or(1.0, |b| b.diagonal()).max(tol);
        for f in s.faces() {
            let Some(p) = super::helpers_a::inner_point(&f) else { continue };
            let Ok(n) = f.normal_at_point(p) else { continue };
            let start = p - n * d;
            let mut ts: Vec<f64> = s.line_crossings(start, n, 2.0 * d)?.into_iter().map(|x| x.0).collect();
            ts.sort_by(f64::total_cmp);
            let mut spans: Vec<(f64, DVec3)> = ts.windows(2).map(|w| (w[1] - w[0], start + n * (0.5 * (w[0] + w[1])))).collect();
            spans.sort_by(|a, b| b.0.total_cmp(&a.0));
            for (_, q) in spans {
                if s.classify_point(q, tol)? == k::PointClass::Inside {
                    return Ok(q);
                }
            }
        }
        Ok(s.centroid()?)
    };
    // (The round's middle by its edge's middle: a short edge's tool with a long run-on has its box's middle in the
    // run-on, past the face that cuts it off on macOS and Windows (c2-surf-workshop-knifehandle's Fillet 2: 0.33 mm
    // edges run on 1.1 mm over the tip).)
    let middle = |t: &RunOnTool| -> FResult<DVec3> {
        let far = inner(&t.tool)?;
        for f in [0.05, 0.02, 0.1, 0.3] {
            let p = t.mid + (far - t.mid) * f;
            if t.tool.classify_point(p, tol)? == k::PointClass::Inside {
                return Ok(p);
            }
        }
        Ok(far)
    };
    let neighbours = |f: usize| -> Vec<usize> {
        let mut n: Vec<usize> = ef.iter().filter(|fs| fs.contains(&(f as u32))).flat_map(|fs| fs.iter().map(|&g| g as usize)).filter(|&g| g != f).collect();
        n.sort_unstable();
        n.dedup();
        n
    };
    let points_of = |run: &Shape| -> Vec<DVec3> {
        run.edges()
            .iter()
            .filter_map(|e| e.edge_info().ok().map(|i| (e.clone(), i)))
            .flat_map(|(e, i)| (0..=16).filter_map(move |k| e.point_at(i.first_param + (i.last_param - i.first_param) * k as f64 / 16.0).ok()))
            .collect()
    };
    // Each tool's run-ons cut back on their own: its piece, its corner ends (the tool, the run-on, the end, the way out,
    // its faces) and the faces refaced. (The tools side by side: c2-impeller-loft's Fillet 3's two, 170 and 115 ms one
    // after another.)
    let legacy = k::kernel_legacy();
    // (Rayon's, not threads joined here: this may run on a rayon worker and the Booleans use rayon.)
    use rayon::prelude::*;
    type Corner = (usize, Shape, DVec3, DVec3, Vec<usize>);
    type CutBack = (Shape, Vec<Corner>, Vec<(usize, Shape)>);
    let one = |ti: usize, t: &RunOnTool| -> FResult<CutBack> {
        let mut refaced = Vec::new();
        let mut corners: Vec<Corner> = Vec::new();
            let seed = middle(t)?;
            if t.tool.classify_point(seed, tol)? != k::PointClass::Inside {
                return Err(fail("a run-on round's tool with its centroid outside it"));
            }
            let mut piece = t.tool.clone();
            // (The piece's tight box once until a wall cuts it: lofted pieces' boxes, 264 ms of c2-impeller-loft's Fillet 3.)
            let mut piece_box = piece.bounding_box(true).ok();
            let piece_reach = |b: Option<k::BoundingBox>, q: DVec3, out: DVec3| b.map_or(0.0, |b| corner_reach(b, q, out, true));
            // (Boxes are loose: the middle reaches the tip until a wall takes a thousandth of the edge off it.)
            let margin = (1e-3 * t.len).max(10.0 * tol);
            for (run, q, out) in &t.run_on {
                let tip = piece_reach(piece_box, *q, *out).min(reach(run, *q, *out)) - margin;
                let rb = run.bounding_box(false)?;
                let rt = run.bounding_box(true).ok();
                let near: Vec<usize> = (0..body_faces.len()).filter(|i| !t.supports.contains(i) && loose[*i].is_some_and(|b| (b.min - DVec3::splat(tol)).cmple(rb.max).all() && rb.min.cmple(b.max + DVec3::splat(tol)).all())).collect();
                // (Their tight boxes side by side: c2-impeller-loft's Fillet 3's six, 37 ms one after another.)
                near.par_iter().for_each(|&i| k::with_kernel_legacy(legacy.clone(), || { tight_of(i); }));
                let met: Vec<(f64, usize)> = near
                    .into_iter()
                    // (Tight boxes before the distances: 268 of them were a tenth of c2-impeller-loft's Fillet 3.)
                    .filter(|i| rt.is_none_or(|r| tight_of(*i).is_some_and(|b| (b.min - DVec3::splat(tol)).cmple(r.max).all() && r.min.cmple(b.max + DVec3::splat(tol)).all())))
                    .map(|i| (tight_of(i).map_or(f64::MAX, |b| corner_reach(b, *q, *out, false)), i))
                    .collect();
                // (Each face's distance to the run-on on its own thread: B-spline faces against a lofted run, 280-390 ms of
                // c2-impeller-loft's Fillet 3 one after another.)
                let touching: Vec<bool> = std::thread::scope(|sc| {
                    let hs: Vec<_> = met.iter().map(|&(_, i)| { let (f, b, m, l) = (&body_faces[i], tight_of(i), &meshes[i], legacy.clone()); sc.spawn(move || k::with_kernel_legacy(l, || touches(f, b, m, run, tol))) }).collect();
                    hs.into_iter().map(|h| h.join().unwrap_or(false)).collect()
                });
                let mut met: Vec<(f64, usize)> = met.into_iter().zip(touching).filter_map(|(m, t)| t.then_some(m)).collect();
                met.sort_by(|a, b| a.0.total_cmp(&b.0));
                let points = points_of(run);
                let at_end = |i: usize| body_faces[i].vertices().iter().any(|v| v.vertex_point().is_ok_and(|p| (p - *q).length() <= scale * 1e-6));
                // (A run-on over free-form faces only, toward free-form faces: c2-surf-workshop-knifehandle's Fillet 2, the
                // round carried ~1.3 mm on over the blade's tip, as live's.)
                let free_form_face = |i: usize| matches!(body_faces[i].face_surface(), Ok(k::Surface::BSpline { .. }));
                let over_free_form = t.supports.iter().any(|&i| free_form_face(i)) && (0..body_faces.len()).filter(|&i| !t.supports.contains(&i) && at_end(i)).all(free_form_face);
                let cut_by = |piece: &Shape, i: usize| -> FResult<(Shape, Vec<Shape>)> {
                    let f = &body_faces[i];
                    let free_form = matches!(f.face_surface()?, k::Surface::BSpline { .. });
                    // (Over free-form faces toward free-form faces its whole surface: the face's own part doesn't reach across
                    // the run-on past the knife's tip faces, and splitting by it first took 4 s of its Fillet 2.)
                    let wall = match free_form {
                        true if over_free_form => k::extend_face_over(f, &points, 0.05 * t.len)?,
                        true => k::extend_face_part_over(f, &points, 0.05 * t.len)?,
                        false => k::extend_face(f, 2.0 * t.len)?,
                    };
                    let cells = k::split(std::slice::from_ref(piece), std::slice::from_ref(&wall), &k::BooleanOptions::default())?.shape.solids();
                    Ok((wall, cells))
                };
                // (Of the faces met first, reaching exactly as far and each cutting the piece across, one at the edge's end
                // first: the shell's outer face, as wide as its inner one, cut c2-impeller-loft's Fillet 3 rounds through the
                // wall to it; live's end on the inner one. Welding Fillet 5's tube rim, met 0.1 um before the plate's side at the
                // end, stays first.)
                let ties = met.iter().take_while(|m| m.0 - met[0].0 <= scale * 1e-9).count();
                // (The tie at the edge's end cut first, and first if it cuts across: the other ties' cuts were c2-impeller-loft's
                // Fillet 3's far ends' second split of each round.)
                let mut tie_cuts: Vec<(usize, (Shape, Vec<Shape>))> = Vec::new();
                if ties > 1 && let Some(e) = met[..ties].iter().position(|m| at_end(m.1)) {
                    let cut = cut_by(&piece, met[e].1)?;
                    let across = cut.1.len() > 1;
                    tie_cuts.push((met[e].1, cut));
                    if across {
                        met[..=e].rotate_right(1);
                    }
                }
                for (n, &(_, i)) in met.iter().enumerate() {
                    if piece_reach(piece_box, *q, *out) < tip {
                        break;
                    }
                    let f = &body_faces[i];
                    let free_form = !matches!(f.face_surface()?, k::Surface::Plane(_) | k::Surface::Cylinder { .. } | k::Surface::Cone { .. } | k::Surface::Sphere { .. } | k::Surface::Torus { .. });
                    let (wall, cells) = match tie_cuts.iter().position(|c| c.0 == i) {
                        Some(k) => tie_cuts.swap_remove(k).1,
                        None => cut_by(&piece, i)?,
                    };
                    tie_cuts.clear();
                    if n == 0 && cells.len() == 1 && !over_free_form {
                        // A face its run-on meets first that doesn't cut it across: a corner, with that face's neighbours
                        // that border a support.
                        let mut faces = vec![i];
                        faces.extend(neighbours(i).into_iter().filter(|&g| !t.supports.contains(&g) && neighbours(g).iter().any(|s| t.supports.contains(s))));
                        corners.push((ti, run.clone(), *q, *out, faces));
                        break;
                    }
                    let cells_n = cells.len();
                    let Some(p) = cells.into_iter().find(|p| p.classify_point(seed, tol).is_ok_and(|c| c == k::PointClass::Inside)) else {
                        return Err(fail("a run-on round's middle lost to the faces past its end"));
                    };
                    // (A free-form wall that cut is the face the round ends on: the body's face rebuilt on its extension.)
                    // (It cut where it split the piece: two volume integrals of lofted pieces took 240 ms of c2-impeller-loft's
                    // Fillet 3.)
                    if free_form && cells_n > 1 {
                        refaced.push((i, wall.clone()));
                    }
                    piece = p;
                    piece_box = piece.bounding_box(true).ok();
                }
                if corners.last().is_some_and(|c| c.0 == ti && c.2 == *q) {
                    continue;
                }
                if piece_reach(piece_box, *q, *out) >= tip {
                    return Err(fail("a run-on round not closed by the faces past its end"));
                }
            }
        Ok((piece, corners, refaced))
    };
    let each: Vec<FResult<CutBack>> = tools.par_iter().enumerate().map(|(ti, t)| k::with_kernel_legacy(legacy.clone(), || one(ti, t))).collect();
    // (In the tools' order: the first tool's failure as one after another.)
    let mut refaced = Vec::new();
    let mut pieces = Vec::new();
    let mut corners: Vec<Corner> = Vec::new();
    for r in each {
        let (piece, c, f) = r?;
        pieces.push(vec![piece]);
        corners.extend(c);
        refaced.extend(f);
    }
    if !corners.is_empty() {
        let mut faces: Vec<usize> = corners.iter().flat_map(|c| c.4.iter().copied()).collect();
        faces.sort_unstable();
        faces.dedup();
        let points: Vec<DVec3> = corners.iter().flat_map(|c| points_of(&c.1)).collect();
        let len = tools.iter().map(|t| t.len).fold(0.0, f64::max);
        let mut walls = Vec::new();
        for &i in &faces {
            let f = &body_faces[i];
            if matches!(f.face_surface()?, k::Surface::BSpline { .. }) {
                let wall = k::extend_face_part_over(f, &points, 0.05 * len)?;
                refaced.push((i, wall.clone()));
                walls.push(wall);
            } else {
                walls.push(k::extend_face(f, 2.0 * len)?);
            }
        }
        let behind = |w: &Shape, q: DVec3| w.project_point(q).is_ok_and(|pr| w.normal_at_point(pr.point).is_ok_and(|n| (q - pr.point).dot(n) < 0.0));
        // (The rounds at the corner side by side: c2-impeller-loft's Fillet 3's two, 170 ms one after another.)
        let trim = |cells: &[Shape]| -> FResult<Vec<Shape>> {
            // (The round less the cells behind every wall, not the cells left: those split its faces at each wall.)
            let mut whole = Vec::new();
            for piece in cells.iter() {
                let (dropped, kept): (Vec<Shape>, Vec<Shape>) = k::split(std::slice::from_ref(piece), &walls, &k::BooleanOptions::default())?.shape.solids().into_iter().partition(|c| some_inside(c).is_ok_and(|q| walls.iter().all(|w| behind(w, q))));
                if dropped.is_empty() {
                    whole.push(piece.clone());
                    continue;
                }
                match k::boolean(k::BooleanOp::Cut, std::slice::from_ref(piece), &dropped, &k::BooleanOptions::default()) {
                    Ok(r) if r.shape.count(ShapeType::Solid) == 1 => whole.push(r.shape.solids().remove(0)),
                    _ => whole.extend(kept),
                }
            }
            // (Their tight boxes for the check below made here, side by side: 27 ms one after another of
            // c2-impeller-loft's Fillet 3.)
            for p in &whole {
                let _ = p.bounding_box(true);
            }
            Ok(whole)
        };
        let at: Vec<usize> = (0..pieces.len()).filter(|&ti| corners.iter().any(|c| c.0 == ti)).collect();
        let trimmed: Vec<FResult<Vec<Shape>>> = at.par_iter().map(|&ti| k::with_kernel_legacy(legacy.clone(), || trim(&pieces[ti]))).collect();
        for (&ti, whole) in at.iter().zip(trimmed) {
            pieces[ti] = whole?;
        }
        for (ti, run, q, out) in corners.iter().map(|c| (c.0, &c.1, c.2, c.3)) {
            let margin = (1e-3 * tools[ti].len).max(10.0 * tol);
            let tip = reach(&tools[ti].tool, q, out).min(reach(run, q, out)) - margin;
            if pieces[ti].is_empty() || pieces[ti].iter().any(|p| reach(p, q, out) >= tip) {
                return Err(fail("a run-on round not closed by the corner past its end"));
            }
        }
    }
    let cornered = !corners.is_empty();
    let mut kept = Vec::new();
    for (t, cells) in tools.iter().zip(pieces) {
        let faces = t.tool.faces();
        let on = |f: &Shape| -> Name {
            let q = super::helpers_a::point_on_face_estimate(f);
            q.and_then(|q| faces.iter().zip(&t.names).find(|(g, _)| g.contains_point(q, scale * 1e-6).unwrap_or(false))).map_or_else(|| t.generated.clone(), |(_, n)| n.clone())
        };
        for c in cells {
            let names = c.faces().iter().map(on).collect();
            kept.push(NamedShape::new(c, names));
        }
    }
    Ok(((kept, refaced), cornered))
}

/// How far a face reaches from `p` along `u` (in it, perpendicular to the edge), up to `setback`: infinite where it
/// reaches the setback; else its far edge, within the face's tolerance there. A probe past the face is nearest to that
/// edge, so its nearest point's distance along `u` is the next guess: exact where the edge runs along the blended one
/// (a flange's rim, three probes), halving where the guesses stall.
fn face_reach(face: &Shape, p: DVec3, u: DVec3, setback: f64, scale: f64) -> FResult<f64> {
    let tol = |t: f64| (scale * 1e-7).max(t * 1e-4);
    // On the face where the probe's nearest point is inside it: off it along its normal there (a curved face bends
    // away from `u`; judged by the distance alone, its probes crept back towards `p`: ~27 a station, 3 s of
    // c2-impeller-loft's Fillet Bohrungssitz Ansaugflasch).
    let probe = |t: f64| -> FResult<(bool, f64)> {
        let q = p + u * t;
        let d = k::distance(&k::make_vertex(q)?, face)?;
        let inside = || {
            let off = q - d.point_b;
            face.normal_at_point(d.point_b).is_ok_and(|n| {
                let n = n.normalize_or_zero();
                (off - n * off.dot(n)).length() <= tol(t)
            })
        };
        Ok((d.distance <= tol(t) || inside(), (d.point_b - p).dot(u)))
    };
    let (on, mut guess) = probe(setback)?;
    if on {
        return Ok(f64::INFINITY);
    }
    let (mut lo, mut hi, mut stepped) = (0.0, setback, false);
    for _ in 0..60 {
        if hi - lo <= 2.0 * tol(lo) + scale * 1e-9 {
            break;
        }
        let t = if guess > lo && guess < hi { guess } else { 0.5 * (lo + hi) };
        let (on, next) = probe(t)?;
        if on {
            lo = t;
            // (Just past it once, then halving: a far edge slanting across `u` leaves the guesses short.)
            guess = if stepped { f64::NAN } else { t + 2.0 * tol(t) };
            stepped = true;
        } else {
            hi = t;
            guess = next;
            stepped = false;
        }
    }
    Ok(lo)
}

/// Whether an edge end continues tangentially into another edge of the body.
fn tangent_continues(body: &Shape, at: DVec3, dir: DVec3, skip: usize) -> bool {
    tangent_next(body, at, dir, skip).is_some()
}

/// The faces an edge's round stops at where another edge goes on in line past its end `at` (`out` leads out of it): the
/// round doesn't lie on that edge's faces, so it ends at the wall its own face meets there in a concave edge, extended
/// (live fillet-face-chain-duct-1224: a lip's edge going on as a slanted face's).
fn walls_past(shape: &Shape, faces: &[Shape], ef: &[Vec<u32>], edge: usize, at: DVec3, out: DVec3, scale: f64) -> Vec<usize> {
    let Some((next, _)) = tangent_next_edge(shape, at, out, edge) else { return Vec::new() };
    let (Some(own), Some(on)) = (ef.get(edge), ef.get(next)) else { return Vec::new() };
    let normal = |f: u32| faces[f as usize].normal_at_point(at).ok().and_then(|n| n.try_normalize());
    let goes_on = |f: u32| on.contains(&f) || normal(f).is_none_or(|n| on.iter().any(|o| normal(*o).is_none_or(|m| n.dot(m) > 0.9998)));
    let left: Vec<u32> = own.iter().copied().filter(|f| !goes_on(*f)).collect();
    if left.is_empty() {
        return Vec::new();
    }
    let edges = shape.edges();
    let concave = |f: u32, e: usize, wall: u32| -> Option<bool> {
        let i = edges[e].edge_info().ok()?;
        let t = (i.first_param + i.last_param) / 2.0;
        let fr = frame_at(shape, [&faces[f as usize], &faces[wall as usize]], edges[e].point_at(t).ok()?, edges[e].tangent_at(t).ok()?.try_normalize()?, scale).ok()?;
        Some(fr.u[0].dot(fr.m[1]) < -1e-6)
    };
    let ends_here = |e: usize| edges[e].endpoints().is_ok_and(|(a, b)| a.distance(at) <= scale * 1e-7 || b.distance(at) <= scale * 1e-7);
    left.iter()
        .flat_map(|&f| ef.iter().enumerate().filter(move |(e, fs)| *e != edge && fs.len() == 2 && fs.contains(&f)).map(move |(e, fs)| (f, e, if fs[0] == f { fs[1] } else { fs[0] })))
        .filter(|&(f, e, wall)| wall != f && !own.contains(&wall) && ends_here(e) && concave(f, e, wall) == Some(true))
        .map(|(_, _, wall)| wall as usize)
        .collect()
}

/// A tool cut off at the faces its round stops at ([`walls_past`]), kept where the edge is (`mid` on it), and its names.
fn stopped_at(tool: Shape, names: Vec<Name>, walls: &[(&Shape, DVec3)], mid: DVec3, generated: &Name, r: f64, scale: f64) -> FResult<(Shape, Vec<Name>)> {
    let mut kept = tool.clone();
    for (wall, at) in walls {
        kept = if wall.is_planar() {
            let n = wall.normal_at_point(*at)?.normalize();
            let away = if (mid - *at).dot(n) > 0.0 { -n } else { n };
            // (Wide enough for a side carried back along the whole edge.)
            k::cut(&kept, &half_space((*at, away), r.max(scale * 0.1))?)?.shape
        } else {
            keep_by_face(&kept, wall, Some(mid), true, 4.0 * r, r)?.ok_or_else(|| fail("nothing of the round before the wall it stops at"))?
        };
    }
    let faces = tool.faces();
    let name = |f: &Shape| {
        super::helpers_a::point_on_face_estimate(f)
            .and_then(|q| faces.iter().zip(&names).find(|(t, _)| t.contains_point(q, scale * 1e-6).unwrap_or(false)))
            .map_or_else(|| generated.clone(), |(_, n)| n.clone())
    };
    let names = kept.faces().iter().map(name).collect();
    Ok((kept, names))
}

/// The body's edge an edge's end continues into tangentially: a point a tenth along it.
fn tangent_next(body: &Shape, at: DVec3, dir: DVec3, skip: usize) -> Option<DVec3> {
    tangent_next_edge(body, at, dir, skip).map(|(_, p)| p)
}

/// [`tangent_next`] with that edge's index.
fn tangent_next_edge(body: &Shape, at: DVec3, dir: DVec3, skip: usize) -> Option<(usize, DVec3)> {
    body.edges().iter().enumerate().find_map(|(j, e)| {
        if j == skip {
            return None;
        }
        let info = e.edge_info().ok()?;
        // The curve's parameter at a point (start / end follow the edge's
        // orientation, first / last parameter the curve's).
        let first = |q: DVec3| e.point_at(info.first_param).is_ok_and(|x| (x - q).length() < 1e-9);
        let (from, sign) = if (info.start - at).length() < 1e-9 {
            (first(info.start), 1.0)
        } else if (info.end - at).length() < 1e-9 {
            (first(info.end), -1.0)
        } else {
            return None;
        };
        let (t0, t1) = if from { (info.first_param, info.last_param) } else { (info.last_param, info.first_param) };
        if e.tangent_at(t0).ok()?.normalize().dot(dir) * sign <= 0.9998 {
            return None;
        }
        Some((j, e.point_at(t0 + (t1 - t0) * 0.1).ok()?))
    })
}

/// The cosine of 0.1 rad: OCCT runs a round on past a corner this slight.
const SLIGHT: f64 = 0.995_004;

/// The one edge that goes on from `edge`'s end `p`, the other edges `at` that vertex as good as smooth: its index, its
/// direction away from `p`, a point a quarter along it, and the sum of the normals of `edge`'s faces.
fn next_edge(edges: &[Shape], at: &[usize], faces: &[Shape], ef: &[Vec<u32>], edge: usize, p: DVec3) -> Option<(usize, DVec3, DVec3, DVec3)> {
    let normals = |e: usize| -> Option<[DVec3; 2]> {
        let [a, b] = ef.get(e)?[..] else { return None };
        Some([faces.get(a as usize)?.normal_at_point(p).ok()?.try_normalize()?, faces.get(b as usize)?.normal_at_point(p).ok()?.try_normalize()?])
    };
    let [na, nb] = normals(edge)?;
    let (mut next, mut smooth) = (Vec::new(), 0);
    for &o in at.iter().filter(|o| **o != edge) {
        let [a, b] = normals(o)?;
        if a.dot(b) >= SLIGHT {
            smooth += 1;
        } else {
            next.push(o);
        }
    }
    let ([next], true) = (&next[..], smooth > 0) else { return None };
    let info = edges.get(*next)?.edge_info().ok()?;
    let from_start = edges[*next].point_at(info.first_param).is_ok_and(|q| (q - p).length() < 1e-9);
    let (t, u, sign) = if from_start { (info.first_param, info.last_param, 1.0) } else { (info.last_param, info.first_param, -1.0) };
    let d = edges[*next].tangent_at(t).ok()?.try_normalize()? * sign;
    Some((*next, d, edges[*next].point_at(t + (u - t) * 0.25).ok()?, na + nb))
}

/// Whether `edge`, leading `out` at its end `p`, meets the next edge there at a slight corner (1.15 to 5.7 degrees)
/// where the part turns away from it.
pub fn slight_corner(edges: &[Shape], at: &[usize], faces: &[Shape], ef: &[Vec<u32>], edge: usize, (p, out): (DVec3, DVec3)) -> bool {
    next_edge(edges, at, faces, ef, edge, p).is_some_and(|(_, d, _, n)| (SLIGHT..=0.9998).contains(&d.dot(out)) && d.dot(n) < 0.0)
}

/// The face the next side lies on where the line `edge`, leading `out` at its end `p`, meets it at a slight corner (1.15 to
/// 5.7 degrees) turned out of the part, and how far back along `edge` that side's plane, carried on into the part, cuts a
/// round of `r` off (live corner-1227). Infinitely far where the side can't be carried back: no line, no plane.
pub fn side_carried_back(edges: &[Shape], at: &[usize], faces: &[Shape], ef: &[Vec<u32>], edge: usize, (p, out): (DVec3, DVec3), r: f64) -> Option<(usize, f64)> {
    let (next, d, _, n) = next_edge(edges, at, faces, ef, edge, p)?;
    if !(SLIGHT..=0.9998).contains(&d.dot(out)) || d.dot(n) <= 0.0 {
        return None;
    }
    let apart = |a: usize, b: usize| ef[a].iter().copied().filter(|f| !ef[b].contains(f)).map(|f| f as usize).collect::<Vec<_>>();
    let (wall, own) = (apart(next, edge), apart(edge, next));
    let common: Vec<usize> = ef[edge].iter().filter(|f| ef[next].contains(f)).map(|f| *f as usize).collect();
    let cannot = Some((wall.first().copied().unwrap_or(0), f64::INFINITY));
    let ([wall], [own], [common]) = (&wall[..], &own[..], &common[..]) else { return cannot };
    if !faces[*wall].is_planar() || !matches!(edges[edge].edge_curve(), Ok(k::Curve::Line { .. })) {
        return cannot;
    }
    let normal = |f: usize| faces[f].normal_at_point(p).ok().and_then(|n| n.try_normalize());
    let (Some(side), Some(own), Some(top)) = (normal(*wall), normal(*own), normal(*common)) else { return cannot };
    let across = top.cross(out).normalize_or_zero();
    let across = if across.dot(own) > 0.0 { -across } else { across };
    let turn = top.dot(own).clamp(-0.999, 0.999);
    let reach = r * ((1.0 - turn) / (1.0 + turn)).sqrt().max(1.0) * (across.dot(side) / out.dot(side));
    if reach.is_finite() && reach > 0.0 { Some((*wall, reach)) } else { cannot }
}

/// Whether the spline `edge`, leading `out` at its end `p`, goes smoothly into an edge beside a face of its own that
/// bends into the part from there: its round runs straight on and that side cuts it (live hm1227-asm-mc-spline-sides).
pub fn spline_leaves_side(edges: &[Shape], at: &[usize], faces: &[Shape], ef: &[Vec<u32>], edge: usize, (p, out): (DVec3, DVec3)) -> bool {
    matches!(edges[edge].edge_curve(), Ok(k::Curve::BSpline { .. }))
        && next_edge(edges, at, faces, ef, edge, p).is_some_and(|(next, d, q, n)| {
            d.dot(out) > 0.9998 && ef[next].iter().any(|f| ef[edge].contains(f)) && (q - p - out * (q - p).dot(out)).dot(n) < -1e-3 * (q - p).length()
        })
}

/// Whether the round of `chain` runs straight on off its side at one of its free ends ([`spline_leaves_side`]).
fn leaves_side(shape: &Shape, chain: &[ChainEdge], faces: &[Shape], ef: &[Vec<u32>]) -> FResult<bool> {
    let splines: Vec<&ChainEdge> = chain.iter().filter(|c| matches!(c.shape.edge_curve(), Ok(k::Curve::BSpline { .. }))).collect();
    if splines.is_empty() {
        return Ok(false);
    }
    let edges = shape.edges();
    for c in splines {
        for (p, out) in [(c.start, -tangent_dir(c, true)?), (c.end, tangent_dir(c, false)?)] {
            let free = chain.iter().flat_map(|o| [o.start, o.end]).filter(|q| (*q - p).length() < 1e-9).count() == 1;
            if free && spline_leaves_side(&edges, &edges_ending_at(&edges, p), faces, ef, c.index, (p, out)) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// The body's edges with an end at `p`.
fn edges_ending_at(edges: &[Shape], p: DVec3) -> Vec<usize> {
    let ends = |e: &Shape| e.edge_info().is_ok_and(|i| (i.start - p).length() < 1e-9 || (i.end - p).length() < 1e-9);
    (0..edges.len()).filter(|&i| ends(&edges[i])).collect()
}

/// The point and the chain-forward tangent at `fraction` of the chain of
/// `edges` (as a partial fillet's bounds measure it, along each edge's
/// parameter), and the chain's length: where a partial fillet's bound
/// manipulator ends.
pub fn partial_point(shape: &Shape, edges: &[usize], fraction: f64) -> Option<(DVec3, DVec3, f64)> {
    let chain = chain(shape, edges).ok()?;
    let total: f64 = chain.iter().map(|c| c.length).sum();
    let mut at = fraction.clamp(0.0, 1.0) * total;
    for (k, c) in chain.iter().enumerate() {
        if at <= c.length || k + 1 == chain.len() {
            let info = c.shape.edge_info().ok()?;
            let t = (at / c.length.max(1e-300)).clamp(0.0, 1.0);
            let prm = info.first_param + (info.last_param - info.first_param) * if c.forward { t } else { 1.0 - t };
            let d = c.shape.tangent_at(prm).ok()?.try_normalize()?;
            return Some((c.shape.point_at(prm).ok()?, if c.forward { d } else { -d }, total));
        }
        at -= c.length;
    }
    None
}

/// Per chain edge, the face a cliff round's ball is wider than at the edge's middle (lines, and circles unless `circles`:
/// none).
fn cliff_faces(shape: &Shape, chain: &[ChainEdge], ef: &[Vec<u32>], faces: &[Shape], spec: &BlendSpec, scale: f64, circles: bool) -> FResult<Vec<Option<usize>>> {
    chain
        .iter()
        .map(|c| -> FResult<Option<usize>> {
            let info = c.shape.edge_info()?;
            let fs = ef.get(c.index).filter(|f| f.len() == 2);
            let skipped = match info.curve {
                k::Curve::Line { .. } => true,
                k::Curve::Circle { .. } => !circles,
                _ => false,
            };
            let (Some(fs), false) = (fs, skipped) else { return Ok(None) };
            let m = 0.5 * (info.first_param + info.last_param);
            let (p, ff) = (c.shape.point_at(m)?, [&faces[fs[0] as usize], &faces[fs[1] as usize]]);
            let fr = frame_at(shape, ff, p, c.shape.tangent_at(m)?.normalize(), scale)?;
            let (s1, s2) = setbacks(&fr, spec, true)?;
            let reach = [face_reach(ff[0], p, fr.u[0], s1, scale)?, face_reach(ff[1], p, fr.u[1], s2, scale)?];
            Ok((0..2).filter(|&j| reach[j].is_finite()).min_by(|&a, &b| reach[a].total_cmp(&reach[b])))
        })
        .collect()
}

/// Whether a round of radius `r` along curved `edges` (circles too), overflow off, rests on a face's far edge somewhere
/// (a cliff round).
pub fn cliff_ahead(shape: &Shape, edges: &[usize], r: f64) -> bool {
    // (Circles too: OCCT's failing fillet tries took 1 s of c2-impeller-loft's Bohrungssitz before the section blend.)
    let curved = |e: &usize| shape.sub_shape(ShapeType::Edge, *e).and_then(|e| e.edge_info()).is_ok_and(|i| !matches!(i.curve, k::Curve::Line { .. }));
    if !edges.iter().all(curved) {
        return false;
    }
    let spec = BlendSpec { section: Section::Circular, r1: r, r2: r, width: None, partial: None, run_on: false, cliff: true, sides: None, overflow: false, reference: None, over_rounds: false };
    (|| -> FResult<bool> {
        let (ef, faces) = (shape.edge_faces()?, shape.faces());
        let scale = shape.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0).max(1e-9);
        let chain = chain_from(shape, edges, false, None)?;
        Ok(cliff_faces(shape, &chain, &ef, &faces, &spec, scale, true)?.iter().any(Option::is_some))
    })()
    .unwrap_or(false)
}

/// Whether `edges` meet at a V corner: two concave edges whose other faces are a plane and a curved face leaving that
/// plane along an edge from their vertex (c2-impeller-loft's Fillet 29 at x = 5), which OCCT never rounds.
pub fn v_corner_ahead(shape: &Shape, edges: &[usize]) -> bool {
    (|| -> FResult<bool> {
        let (ef, faces) = (shape.edge_faces()?, shape.faces());
        let scale = shape.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0).max(1e-9);
        let near = |a: DVec3, b: DVec3| (a - b).length() < scale * 1e-9;
        let chain = chain_from(shape, edges, false, None)?;
        let ends: Vec<DVec3> = chain.iter().flat_map(|c| [c.start, c.end]).collect();
        let concave = |i: usize| -> Option<BallEdge> {
            let [f0, f1] = ef.get(chain[i].index)?[..] else { return None };
            let fs = [f0 as usize, f1 as usize];
            with_concave_balls(|| ball_edge(&chain[i], fs, [&faces[fs[0]], &faces[fs[1]]], scale)).ok().filter(|b| !b.convex && !b.straight)
        };
        let plane = |f: usize| matches!(faces[f].face_surface(), Ok(k::Surface::Plane(_)));
        for i in 0..chain.len() {
            for j in i + 1..chain.len() {
                for q in [chain[i].start, chain[i].end] {
                    if !near(chain[j].start, q) && !near(chain[j].end, q) {
                        continue;
                    }
                    let (Some(ei), Some(ej)) = (concave(i), concave(j)) else { continue };
                    let other = |e: &BallEdge, o: &BallEdge| e.faces.iter().copied().find(|f| !o.faces.contains(f));
                    let (Some(fa), Some(fb)) = (other(&ei, &ej), other(&ej, &ei)) else { continue };
                    // (Each round's wall is the other edge's face: the one walled by the plane, the other by the curved face.)
                    for (wall, u, u_wall) in [(fb, j, fa), (fa, i, fb)] {
                        let c = &chain[u];
                        let far = if near(c.start, q) { c.end } else { c.start };
                        let own = q + (far - q) * 0.1;
                        if plane(wall) && !plane(u_wall) && edge_wall(&faces, u_wall, &ef[c.index], q, own, &ends, scale).is_some() {
                            return Ok(true);
                        }
                    }
                }
            }
        }
        Ok(false)
    })()
    .unwrap_or(false)
}

/// Blend `edges` of body `bi` with `spec` (see the module docs).
pub fn section_blend(ev: &mut EvalCtx, bi: usize, edges: &[usize], spec: &BlendSpec) -> FResult<()> {
    let conic = matches!(spec.section, Section::Conic(_)) && spec.r1 == spec.r2 && spec.width.is_none() && spec.partial.is_none() && spec.sides.is_none() && spec.reference.is_none();
    // A conic round beside a curved face: sections from the faces' tangents put its contact off that face, so rolling
    // balls on the faces first (c2-surf-workshop-knifehandle's Fillet 3: on the blade's tip the tangent plane's contact
    // lay 2 mm out along the curved spine, and the tool's flat side was left as a face). An asymmetric round's too (live
    // USER-FLOW-3's Fillet 1 round a loft's cut end: no Boolean takes tools touching the loft's sides to some um).
    let curved = (conic || (asymmetric(spec) && spec.partial.is_none())) && {
        let shape = &ev.ctx.bodies[bi].shape;
        let (ef, faces) = (shape.edge_faces()?, shape.faces());
        edges.iter().any(|&e| ef.get(e).is_some_and(|fs| fs.iter().any(|&f| !faces[f as usize].is_planar())))
    };
    if curved {
        let balls = rolling_balls(ev, bi, edges, spec);
        if let Err(e) = &balls
            && std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some()
        {
            eprintln!("section blend: rolling balls failed: {}", e.message);
        }
        return if balls.is_ok() { balls } else { sections(ev, bi, edges, spec, false, None, false).or(balls) };
    }
    let first = sections(ev, bi, edges, spec, false, None, false);
    // A conic round whose sections from the faces' tangents at the edge fail: rolling balls on the faces themselves, the
    // conic between their contacts (c2-impeller-loft's Fillet 3: R 3 on a rib's 30 deg lips curving away, each ball
    // past the rib's middle, the two rounds meeting in a ridge as live's).
    if !conic || first.is_ok() {
        return first;
    }
    rolling_balls(ev, bi, edges, spec).or(first)
}

/// The round by rolling balls; where they failed beside a swept face, again with each foot on it moved to the edge's middle
/// (the foot's own put c2-impeller-loft's Fillet 3 lips at another bound of the rib side and the build failed).
fn rolling_balls(ev: &mut EvalCtx, bi: usize, edges: &[usize], spec: &BlendSpec) -> FResult<()> {
    let balls = sections(ev, bi, edges, spec, true, None, false);
    if balls.is_ok() {
        return balls;
    }
    let shape = &ev.ctx.bodies[bi].shape;
    let (ef, faces) = (shape.edge_faces()?, shape.faces());
    let swept = |f: &u32| matches!(faces[*f as usize].face_surface(), Ok(k::Surface::Extrusion { .. }));
    if !edges.iter().any(|&e| ef.get(e).is_some_and(|fs| fs.iter().any(swept))) {
        return balls;
    }
    sections(ev, bi, edges, spec, true, None, true).or(balls)
}

/// A round's rolling-ball tools and contact conics ([`rolling_ball_blend`]'s), made ahead (while OCCT tries the round),
/// and the direct build by them when made before OCCT's try ended.
pub struct BallTools(FResult<BallSet>, Option<k::Result<k::OpResult>>);

impl BallTools {
    /// Whether they are all there, for `edges` edges [`rolling_ball_blend`] would make them again for.
    pub fn done(&self, edges: usize) -> bool {
        self.0.is_ok() && edges <= MANY_BALLS
    }
}

/// Rolling-ball tools, their contact conics, and what each tool is of.
type BallSet = (Vec<Shape>, Vec<k::Conic>, Vec<ToolOf>);
/// A tool's chain edge, the faces its balls touch, and its run-ons' ends.
type ToolOf = (usize, [usize; 2], Left);
/// Whether a tool's run-on past each end left the part, and there having rolled round (over 60 degrees).
type Left = [Option<bool>; 2];
/// A crease: the other round's ball and contacts, the seam edge between the two walls (edge, parameters), and the common
/// face's index in the supports.
type Crease = ((DVec3, [DVec3; 2]), (Shape, f64, f64), usize);

/// [`rolling_ball_tools`]'s tools for `edges` of `shape` at radius `r`, then the direct build by them (c2-hunting-
/// knife's Fillet 3: 25 ms after OCCT's 26 ms try, run beside it); given up once `stop` is set.
pub fn rolling_ball_tools(shape: &Shape, edges: &[usize], r: f64, stop: &std::sync::atomic::AtomicBool) -> BallTools {
    let made = (|| {
        let ef = shape.edge_faces()?;
        let scale = shape.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0).max(1e-9);
        let faces = shape.faces();
        let chain = whole_loops(shape, chain_ordered(shape, edges, true)?, &ef, &faces)?;
        let tools = ball_tools(shape, &chain, &ef, &faces, ([r; 2], Section::Circular, false, false), scale, Some(stop))?;
        let rims = tools.2.iter().map(|&(ci, ..)| shape.sub_shape(ShapeType::Edge, chain[ci].index)).collect::<Result<Vec<_>, _>>();
        Ok((tools, rims))
    })();
    match made {
        Ok((tools, Ok(rims))) if !stop.load(std::sync::atomic::Ordering::Relaxed) => {
            let direct = k::with_cancel(stop, || k::blend_direct(shape, &tools.0, &rims));
            let given_up = direct.is_err() && stop.load(std::sync::atomic::Ordering::Relaxed);
            BallTools(Ok(tools), (!given_up).then_some(direct))
        }
        Ok((tools, _)) => BallTools(Ok(tools), None),
        Err(e) => BallTools(Err(e), None),
    }
}

/// A round of radius `r` whose sections on curved faces are exact rolling balls, one face per edge, running on past
/// the chains' free ends until off the part (live c2-hunting-knife's Fillet 3: the tip's rolling-ball faces where
/// OCCT's pinch, the corners' single faces trimmed by the side planes where OCCT's split in two).
/// (`made`: its tools from [`rolling_ball_tools`] on the body as it is.)
pub fn rolling_ball_blend(ev: &mut EvalCtx, bi: usize, edges: &[usize], r: f64, made: Option<BallTools>) -> FResult<()> {
    let spec = BlendSpec { section: Section::Circular, r1: r, r2: r, width: None, partial: None, run_on: false, cliff: false, sides: None, overflow: false, reference: None, over_rounds: false };
    sections(ev, bi, edges, &spec, true, made, false)
}

/// [`rolling_ball_blend`] where the ball rolls round and off the part, nowhere else.
pub fn rolled_off_blend(ev: &mut EvalCtx, bi: usize, edges: &[usize], r: f64) -> FResult<()> {
    ROLLED_OFF_ONLY.set(true);
    // (Its own tools: those made ahead don't roll on past the ends.)
    let done = rolling_ball_blend(ev, bi, edges, r, None);
    ROLLED_OFF_ONLY.set(false);
    done
}

/// [`rolling_ball_blend`], and again with concave edges' balls where one stopped it.
pub fn rolling_ball_blend_any(ev: &mut EvalCtx, bi: usize, edges: &[usize], r: f64, made: Option<BallTools>) -> FResult<()> {
    CONCAVE_MISSED.set(false);
    match rolling_ball_blend(ev, bi, edges, r, made) {
        Err(_) if CONCAVE_MISSED.get() => with_concave_balls(|| rolling_ball_blend(ev, bi, edges, r, None)),
        done => done,
    }
}

/// A plane's picked run up a tube, over a transition along a B-spline wall, round its tip and back down to a second tube
/// (c2-impeller-loft's Fillet Ansaugflansch zum Gehaeuse), its ball between the plane and each wall in turn from inside
/// the corner: the run's rounds built onto the part in one go ([`k::concave_run`]), then the rolling balls of the edges
/// left. False (nothing done) for a chain with no such run.
pub fn concave_run_blend(ev: &mut EvalCtx, bi: usize, edges: &[usize], r: f64) -> FResult<bool> {
    let out = concave_run_built(ev, bi, edges, r);
    if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
        eprintln!("concave run: {:?}", out.as_ref().map_err(|e| &e.message));
    }
    out
}

fn concave_run_built(ev: &mut EvalCtx, bi: usize, edges: &[usize], r: f64) -> FResult<bool> {
    let body = ev.ctx.bodies[bi].clone();
    let shape = &body.shape;
    let (faces, ef) = (shape.faces(), shape.edge_faces()?);
    let run = concave_run_faces(shape, &faces, &ef, edges);
    let Some(run) = run? else { return Ok(false) };
    let picks: Vec<Shape> = run.faces.iter().map(|&f| faces[f].clone()).collect();
    let res = k::concave_run(shape, &picks, r, run.back)?;
    let names = ev.name_result(&[&body.shape_names()], &res.history, &res.shape, &BTreeMap::new(), Some(&super::detail::blend_role));
    // The picked edges left: those with their middle on one the run didn't take whole.
    let mut rest = Vec::new();
    for (i, e) in res.shape.edges().iter().enumerate() {
        // (A cone's tip has no point.)
        let Ok(middle) = e.edge_info().and_then(|i| e.point_at(0.5 * (i.first_param + i.last_param))) else { continue };
        let middle = k::make_vertex(middle)?;
        for &p in edges.iter().filter(|p| !run.taken.contains(p)) {
            if k::distance(&shape.sub_shape(ShapeType::Edge, p)?, &middle)?.distance < 1e-8 {
                rest.push(i);
                break;
            }
        }
    }
    if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
        eprintln!("concave run: back {:.3} mm, {} edges taken, left {rest:?}", run.back * 1e3, run.taken.len());
    }
    ev.replace_body(bi, res.shape, names);
    if !rest.is_empty()
        && let Err(e) = with_concave_balls(|| rolling_ball_blend(ev, bi, &rest, r, None))
    {
        ev.ctx.bodies[bi] = body;
        return Err(e);
    }
    Ok(true)
}

/// A run for [`k::concave_run`]: its plane, tube, transition, wall, transition, tube, then the faces between the wall's two
/// edges on the plane; the edges it takes whole, and how far back along the tubes it runs.
struct ConcaveRun {
    faces: Vec<usize>,
    taken: Vec<usize>,
    back: f64,
}

fn concave_run_faces(shape: &Shape, faces: &[Shape], ef: &[Vec<u32>], edges: &[usize]) -> FResult<Option<ConcaveRun>> {
    if edges.len() < 6 || edges.iter().any(|&e| ef.get(e).is_none_or(|f| f.len() != 2)) {
        return Ok(None);
    }
    let sides = |e: usize| [ef[e][0] as usize, ef[e][1] as usize];
    let Some(top) = sides(edges[0]).into_iter().find(|f| edges.iter().all(|&e| sides(e).contains(f))) else { return Ok(None) };
    if !matches!(faces[top].face_surface()?, k::Surface::Plane(_)) {
        return Ok(None);
    }
    let chain = chain(shape, edges)?;
    let walls: Vec<usize> = chain.iter().map(|c| sides(c.index)[usize::from(sides(c.index)[0] == top)]).collect();
    let tube = |i: usize| matches!(faces[walls[i]].face_surface(), Ok(k::Surface::Cylinder { .. }));
    let spline = |i: usize| matches!(faces[walls[i]].face_surface(), Ok(k::Surface::BSpline { .. }));
    let rises = |i: usize| spline(i) || matches!(faces[walls[i]].face_surface(), Ok(k::Surface::Revolution { .. }));
    let met = |i: usize| (chain[i].end - chain[i + 1].start).length() < 1e-9;
    for i in 2..chain.len() {
        let Some(j) = (i + 1..chain.len().saturating_sub(2)).rev().find(|&j| walls[j] == walls[i]) else { continue };
        if !(i - 2..j + 2).all(met) || !tube(i - 2) || !tube(j + 2) || !spline(i) || !rises(i - 1) || !rises(j + 1) {
            continue;
        }
        // (Into the corner all along, but for the faces between the wall's two edges: the ball passes those by.)
        let scale = shape.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0).max(1e-9);
        for c in chain[i - 2..=i].iter().chain(&chain[j..=j + 2]) {
            let info = c.shape.edge_info()?;
            let m = 0.5 * (info.first_param + info.last_param);
            let fr = frame_at(shape, [&faces[sides(c.index)[0]], &faces[sides(c.index)[1]]], c.shape.point_at(m)?, c.shape.tangent_at(m)?.normalize(), scale)?;
            if fr.u[0].dot(fr.m[1]) >= 0.0 {
                return Ok(None);
            }
        }
        let mut run = vec![top, walls[i - 2], walls[i - 1], walls[i], walls[j + 1], walls[j + 2]];
        run.extend(&walls[i + 1..j]);
        let taken = chain[i - 1..=j + 1].iter().map(|c| c.index).collect();
        return Ok(Some(ConcaveRun { faces: run, taken, back: chain[i - 2].length.min(chain[j + 2].length) / 2.0 }));
    }
    Ok(None)
}

/// Whether the part gained or lost less than `most` between two bodies (exactly measured only where a quick measure
/// leaves it open).
fn changed_less(before: &Shape, after: &Shape, most: f64) -> bool {
    match k::props::volume_change_within(before, after, 0.0, usize::MAX) {
        Ok(Some((change, error))) if (change.abs() - most).abs() > 10.0 * error => change.abs() < most,
        _ => k::volume_change(before, after).is_ok_and(|change| change.abs() < most),
    }
}

/// Whether a stretch of a round of size `r` is missing from `after`: an edge ends short of its corner by a tenth of the
/// round, and the part gained or lost another volume than its mesh did. OCCT's checker lets such a body by
/// (c2-surf-workshop-knifehandle's face at 1 mm: the round of a 26 degree edge missing over 104 of its 246 mm, one
/// vertex's tolerance 85 mm). A loose corner alone is no fault (c2-duct-multipart, crash979-before-shell).
pub(super) fn stretch_missing(before: Option<&Shape>, after: &Shape, r: f64) -> bool {
    let gap = after.largest_end_gap();
    if gap <= 0.1 * r || gap <= 2.0 * before.map_or(0.0, |b| b.largest_end_gap()) || after.count(ShapeType::Solid) == 0 {
        return false;
    }
    let (Ok(area), Ok(at)) = (k::area_estimate(after), after.bounding_box(false)) else { return false };
    let least = 1e-4 * r * area;
    let debug = std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some();
    // Faces that close the part have no stretch missing, whatever an edge's end is short of (motor-mount-jack's slot rims at
    // 1 mm, 0.42 mm short: right, where the mesh of the bore beside them is off by 1 % of its area).
    let closed = |fine| {
        let open = before.and_then(|b| k::props::closing_error(b, after, fine).ok());
        if debug {
            eprintln!("round of {:.4} mm: an edge ends {:.6} mm short, open by {:.6?} mm³ of {:.6} at {fine}", r * 1e3, gap * 1e3, open.map(|o| o * 1e9), least * 1e9);
        }
        open.is_some_and(|open| open < 0.25 * least)
    };
    if closed(1) {
        return false;
    }
    // Of the faces at a loose corner alone: the others' meshes are off by more than a round takes (a part of a user's,
    // 25 mm³ of 24,000), and fine ones take their time (74 s).
    let loose = Shape::compound(&after.faces().into_iter().filter(|f| f.largest_end_gap() > 0.1 * r).collect::<Vec<_>>());
    let o = 0.5 * (at.min + at.max);
    let Ok(own) = k::faces_volume_about(&loose, o) else { return false };
    let off = |deflection: f64, angle: f64| k::tessellate(&loose, deflection * r, angle, true).ok().map(|m| own - m.volume_about(o));
    let Some(rough) = off(0.05, 0.2).filter(|off| off.abs() > least) else { return false };
    if before.is_some_and(|b| !changed_less(b, after, 20.0 * rough.abs())) {
        return false;
    }
    // A mesh's own error shrinks with its deflection, a missing stretch doesn't. (Off by more than its deflection over
    // all its faces, it can't be its own: a fine one took 0.18 s of motor-mount-jack's 0.5. Nor beside an edge's end ten
    // radii off its corner: 2.4 s of c2-surf-workshop-knifehandle's 3.8.)
    let beyond = gap > 10.0 * r || k::area_estimate(&loose).is_ok_and(|area| rough.abs() > 2.0 * 0.05 * r * area);
    // (A stretch as short as the gap has no volume to miss: only such a mesh tells. The fine one took 0.8 s of
    // c2-surf-workshop-split's 1.)
    if !beyond && r * r * gap < least {
        return false;
    }
    // (Measured finer where the rough measure says open: it reads 5 mm³ on the jack's rims, the fine one 0.006.)
    if closed(4) {
        return false;
    }
    // Four times as rough a mesh is off by four times as much where the error is the mesh's own: none is left without it.
    let own_error = || off(0.2, 0.4).is_some_and(|coarse| (4.0 * rough - coarse).abs() < 0.75 * rough.abs());
    let missing = beyond || !own_error() && off(0.0125, 0.05).is_some_and(|fine| fine.abs() > least.max(0.5 * rough.abs()));
    if debug {
        eprintln!("round of {:.4} mm: an edge ends {:.6} mm short, volume off by {:.6} mm³ (at most {:.6}), missing {missing}, beyond {beyond}", r * 1e3, gap * 1e3, rough * 1e9, least * 1e9);
    }
    missing
}

/// `f`, a Boolean of a round's tools, given up past the steps of work [`with_tools_work`] leaves it: lofted tools along a
/// thread's or a loft's wall touch it all the way, and OCCT's cut took minutes to come out bad (c2-config-parts-screws,
/// c2-loft-paths-guides). Without such a bound it runs on all threads up to [`ENDLESS_WORK`]: work counted to the step runs
/// on one, 3 times as long (NOSHAPE_WORK_TRACE=1 counts and prints it all so).
fn tools_boolean<T>(f: impl FnOnce() -> FResult<T>) -> FResult<T> {
    let left = TOOLS_LEFT.get();
    if left == u64::MAX && std::env::var_os("NOSHAPE_WORK_TRACE").is_none() {
        let (r, used) = k::with_total_work("fillet.tools", ENDLESS_WORK, f);
        return if used > ENDLESS_WORK { Err(fail("the rounds' Booleans took too much work")) } else { r };
    }
    let bound = left.min(u64::MAX / 2);
    let (r, used) = k::with_work_counted("fillet.tools", bound, f);
    if left != u64::MAX {
        TOOLS_LEFT.set(left.saturating_sub(used));
    }
    if used > bound { Err(fail("the rounds' Booleans took too much work")) } else { r }
}

thread_local! {
    static TOOLS_LEFT: std::cell::Cell<u64> = const { std::cell::Cell::new(u64::MAX) };
}

/// Whether a try's Booleans are counted against a bound here.
fn bounded_work() -> bool {
    TOOLS_LEFT.get() != u64::MAX
}

/// The steps of work a ball's round that rolled round and off the part may take (a rail's edge at 1 mm: 24k over all
/// threads; at 2 mm it comes to an error after 5.8 million of one thread's, 50 s of c2-config-parts-linear-rail).
const ROLLED_OFF_WORK: u64 = 75_000;

/// The steps of work a try may put into one Boolean (the largest of one that came out took 141k, 57k of one v0.4.118
/// builds too; c2-opt-loft-periodic-trim-thin's cut by one loft doesn't end in 259k).
pub(super) const ONE_BOOLEAN_WORK: u64 = 150_000;

/// The steps of work after which a round's Boolean won't come out any more (c2-config-parts-screws' cut by a loft along
/// its thread ran a minute to a bad part).
const ENDLESS_WORK: u64 = 1_500_000;

/// The most edges rolling balls are tried along: c2-config-parts-sprockets' outline of 159 took 2.6 s more to fail.
const MANY_BALLS: usize = 128;
/// The most edges rounded where a face's side of one is only told by the exact test
/// ([`sides_untold`]).
const MANY_OFF: usize = 32;

/// A try with a work limit and more lofts than this ends before it makes them (25 along a loft's wall at 3 mm didn't end
/// in 2 million steps, c2-surfaces-lofts-projected; a try that comes out has at most four, its corners' tools beside them).
pub(super) const MANY_LOFTS: usize = 8;

/// The steps of work left as they were, but for those used since.
struct ToolsBound {
    before: u64,
    given: u64,
}

impl ToolsBound {
    /// The tools' Booleans from here on given `steps` of work between them, at most what was left.
    fn new(steps: u64) -> Self {
        let before = TOOLS_LEFT.get();
        let given = steps.min(before);
        TOOLS_LEFT.set(given);
        ToolsBound { before, given }
    }
}

impl Drop for ToolsBound {
    fn drop(&mut self) {
        let used = self.given - TOOLS_LEFT.get();
        if std::env::var_os("NOSHAPE_WORK_TRACE").is_some() {
            eprintln!("work: fillet.try {used} of {} steps", self.given);
        }
        TOOLS_LEFT.set(if self.before == u64::MAX { u64::MAX } else { self.before - used });
    }
}

/// `f`, a try at rounds, its tools' Booleans given `steps` of work between them.
pub(super) fn with_tools_work<T>(steps: u64, f: impl FnOnce() -> T) -> T {
    let _bound = ToolsBound::new(steps);
    f()
}

fn sections(ev: &mut EvalCtx, bi: usize, edges: &[usize], spec: &BlendSpec, ball: bool, made: Option<BallTools>, at_middle: bool) -> FResult<()> {
    use super::sheetmetal_util::{body_named, bool_named_with};
    let body = ev.ctx.bodies[bi].clone();
    let shape = &body.shape;
    let faces = shape.faces();
    // (The faces' tight boxes once, for the run-ons and the edges kept along the rounds.)
    let tight_faces: Vec<std::sync::OnceLock<Option<k::BoundingBox>>> = faces.iter().map(|_| std::sync::OnceLock::new()).collect();
    let ef = shape.edge_faces()?;
    let scale = shape.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0).max(1e-9);
    let chain = chain_from(shape, edges, ball, spec.partial.and_then(|p| p.from_edge))?;
    let chain = if ball && spec.partial.is_none() && spec.sides.is_none() { whole_loops(shape, chain, &ef, &faces)? } else { chain };
    let total: f64 = chain.iter().map(|c| c.length).sum();
    // An edge's ends free in the chain: the chain's own ends, or where the next selected edge doesn't start (a stadium's
    // two straight edges, each run out at both ends).
    // (A chamfer's only: a fillet's chain runs on at its own ends alone, rust-zero-solid-f197's Fillet 1.)
    let free_start = |ci: usize| ci == 0 || (spec.reference.is_some() && (chain[ci - 1].end - chain[ci].start).length() > 1e-9);
    let free_end = |ci: usize| ci + 1 == chain.len() || (spec.reference.is_some() && (chain[ci].end - chain[ci + 1].start).length() > 1e-9);
    // Distance along the chain of a bound.
    let along = |bd: Bound| bound_along(&chain, total, bd);
    let (lo, hi) = match spec.partial {
        None => (0.0, total),
        Some(p) => {
            let a = along(p.first)?;
            match p.second {
                Some(sb) => {
                    let b = along(sb)?;
                    (a.min(b), a.max(b))
                }
                None if p.opposite => (a, total),
                None => (0.0, a),
            }
        }
    };
    if hi - lo <= 1e-12 * total {
        return Err(fail("empty partial range"));
    }
    // Stations along the chain: the point, its frame, whether its first face is side 1, the chain's tangent.
    // A chamfer as sections: each edge's frame oriented once, at its middle (classifying points at every section took
    // half its time); the sections only follow the faces' normals.
    // (A held blend's too: ~450 stations to find its pieces, c2-variable-fillet-faceblend's Face blend 1.)
    let held_any = spec.sides.as_ref().is_some_and(|s| !s.hold.is_empty());
    let edge_frames: Vec<Option<Frame>> = match spec.reference.is_some() || held_any {
        true => chain
            .iter()
            .map(|c| {
                let info = c.shape.edge_info().ok()?;
                let m = 0.5 * (info.first_param + info.last_param);
                let fs = ef.get(c.index).filter(|f| f.len() == 2)?;
                frame_at(shape, [&faces[fs[0] as usize], &faces[fs[1] as usize]], c.shape.point_at(m).ok()?, c.shape.tangent_at(m).ok()?.normalize(), scale).ok()
            })
            .collect(),
        false => Vec::new(),
    };
    // A round's stations: each edge's sides as signs against its faces' normals, probed once at its middle (the probes
    // at every station were most of c2-impeller-loft's and c2-surf-workshop-knifehandle's fillets).
    let edge_signs: Vec<Option<[(f64, f64); 2]>> = match edge_frames.is_empty() {
        true => chain
            .iter()
            .map(|c| {
                let info = c.shape.edge_info().ok()?;
                let m = 0.5 * (info.first_param + info.last_param);
                let fs = ef.get(c.index).filter(|f| f.len() == 2)?;
                let ff = [&faces[fs[0] as usize], &faces[fs[1] as usize]];
                let (p, t) = (c.shape.point_at(m).ok()?, c.shape.tangent_at(m).ok()?.normalize() * if c.forward { 1.0 } else { -1.0 });
                let fr = frame_at(shape, ff, p, t, scale).ok()?;
                let mut signs = [(0.0, 0.0); 2];
                for k in 0..2 {
                    let n = ff[k].normal_at_point(p).ok()?.normalize();
                    signs[k] = (fr.u[k].dot(n.cross(t).normalize()).signum(), fr.m[k].dot(n).signum());
                }
                Some(signs)
            })
            .collect(),
        false => Vec::new(),
    };
    // A chamfer's chord feet on each free-form face, by chain distance: the next station's projection starts at the
    // nearest (c2-hunting-knife's Chamfer 1: 195 projections of a point off the face, 35 ms).
    let feet: std::sync::Mutex<std::collections::HashMap<u32, Vec<(f64, DVec2)>>> = Default::default();
    let chord_foot = |fi: u32, face: &Shape, a: DVec3, s: f64| -> FResult<DVec3> {
        let near = feet.lock().unwrap_or_else(|e| e.into_inner()).get(&fi).and_then(|v| v.iter().min_by(|x, y| (x.0 - s).abs().total_cmp(&(y.0 - s).abs())).map(|x| x.1));
        let pr = match near {
            Some(uv) => face.project_point_near(a, uv)?,
            None => face.project_point(a)?,
        };
        feet.lock().unwrap_or_else(|e| e.into_inner()).entry(fi).or_default().push((s, DVec2::new(pr.u, pr.v)));
        Ok(pr.point)
    };
    // A cliff round along a curved edge: the face the ball is wider than, at the edge's middle (at its ends the other
    // face may turn away too: the round's ends are trimmed by the faces there).
    let cliff_faces = if spec.cliff { cliff_faces(shape, &chain, &ef, &faces, spec, scale, false)? } else { Vec::new() };
    let curved = |c: &ChainEdge| c.shape.edge_info().is_ok_and(|i| !matches!(i.curve, k::Curve::Line { .. } | k::Curve::Circle { .. }));
    if spec.cliff && chain.iter().any(curved) && cliff_faces.iter().all(Option::is_none) {
        return Err(fail("the ball fits both faces"));
    }
    // A spline's round that leaves its side at a smooth joint: there and at its other end the tool runs on off the part.
    let leaves = spec.run_on && spec.reference.is_none() && leaves_side(shape, &chain, &faces, &ef)?;
    // (Edges bending tighter than the round is wide: its sections fold back there.)
    let folding: Vec<bool> = chain.iter().map(|c| tightest_bend(&c.shape).is_ok_and(|b| b * spec.r1.max(spec.r2) > 1.0)).collect();
    let station = |s: f64| -> FResult<(DVec3, Frame, bool, DVec3)> {
        let mut acc = 0.0;
        let last = chain.len() - 1;
        for (i, c) in chain.iter().enumerate() {
            if s <= acc + c.length || i == last {
                let info = c.shape.edge_info()?;
                let f = ((s - acc) / c.length).clamp(0.0, 1.0);
                let t = info.first_param + (info.last_param - info.first_param) * if c.forward { f } else { 1.0 - f };
                let p = c.shape.point_at(t)?;
                let fs = ef.get(c.index).cloned().unwrap_or_default();
                if fs.len() != 2 {
                    return Err(fail("the edge doesn't have two faces"));
                }
                let ff = [&faces[fs[0] as usize], &faces[fs[1] as usize]];
                let side1_first = match &spec.reference {
                    Some(r) => r.faces.contains(&(fs[0] as usize)),
                    None => spec.sides.as_ref().is_none_or(|sd| sd.side1.contains(&(fs[0] as usize))),
                };
                // Along the walk: a chamfer runs on past its chain's ends outward (c2-surf-workshop-knifehandle's
                // Chamfer 1: a reversed edge's bevel probed inward and stopped short).
                let tangent = c.shape.tangent_at(t)?.normalize() * if c.forward { 1.0 } else { -1.0 };
                let oriented = match edge_frames.get(i).and_then(|f| f.as_ref()) {
                    Some(rf) => {
                        let mut fr = Frame { u: rf.u, m: rf.m, extent: rf.extent, air: false };
                        for (k, face) in ff.iter().enumerate() {
                            let n = if face.is_planar() { rf.m[k] } else { surface_normal(face, p)? };
                            let dir = n.cross(tangent).normalize();
                            fr.u[k] = if dir.dot(rf.u[k]) < 0.0 { -dir } else { dir };
                            fr.m[k] = if n.dot(rf.m[k]) < 0.0 { -n } else { n };
                        }
                        Some(fr)
                    }
                    None => match edge_signs.get(i).and_then(|s| s.as_ref()) {
                        Some(signs) => {
                            let mut fr = Frame { u: [DVec3::ZERO; 2], m: [DVec3::ZERO; 2], extent: [f64::INFINITY; 2], air: false };
                            for (k, face) in ff.iter().enumerate() {
                                let n = face.normal_at_point(p)?.normalize();
                                fr.u[k] = n.cross(tangent).normalize() * signs[k].0;
                                fr.m[k] = n * signs[k].1;
                            }
                            Some(fr)
                        }
                        None => None,
                    },
                };
                let fr = match oriented.map_or_else(|| frame_at(shape, ff, p, tangent, scale), Ok) {
                    Ok(fr) => fr,
                    // At a free end (a part's corner) the probes fall on the end face: orient from just inside, or from
                    // the middle where a face ends in a cusp there (a concave round's end on a side face, nanometres
                    // high 5 µm from its tangent end: c2-genesis-trunk-hanger's "3.7").
                    Err(_) => {
                        let at = |g: f64| -> FResult<Frame> {
                            let fi = info.first_param + (info.last_param - info.first_param) * if c.forward { g } else { 1.0 - g };
                            frame_at(shape, ff, c.shape.point_at(fi)?, c.shape.tangent_at(fi)?.normalize(), scale)
                        };
                        let inner = at(f.clamp(1e-3, 1.0 - 1e-3)).or_else(|_| at(0.5))?;
                        let mut fr = Frame { u: inner.u, m: inner.m, extent: inner.extent, air: false };
                        for (i, face) in ff.iter().enumerate() {
                            let n = face.normal_at_point(p)?.normalize();
                            let dir = n.cross(tangent).normalize();
                            fr.u[i] = if dir.dot(inner.u[i]) < 0.0 { -dir } else { dir };
                            fr.m[i] = if n.dot(inner.m[i]) < 0.0 { -n } else { n };
                        }
                        fr
                    }
                };
                // A chamfer as sections measures along the faces' sections, not their tangents (a hollow grind): each
                // face's direction is the chord to its point at the first distance.
                let mut fr = fr;
                // (c2-surf-workshop-knifehandle's Fillet 1: a conic round on the lofted handle's rim; c2-genesis-trunk-hanger's
                // "3.7": a convex round on a concave round's extruded face, the loft along it 4e-4 mm off, a sliver left;
                // c2-cov2-face-blend-partial-fillet's back face: a round across an extruded round's end, four left.
                // One that leaves its side: the tool's side ran along the next one for 0.15 mm, a sliver of it left.)
                fr.air = spec.reference.is_none()
                    && (leaves
                        || ff.iter().any(|f| match f.face_surface() {
                            Ok(k::Surface::BSpline { .. } | k::Surface::Bezier { .. }) => true,
                            Ok(k::Surface::Extrusion { .. }) => spec.over_rounds || !folding[i] && !matches!(c.shape.edge_curve(), Ok(k::Curve::Line { .. })),
                            _ => false,
                        }));
                if spec.reference.is_some() {
                    for (i, face) in ff.iter().enumerate().filter(|(_, f)| !f.is_planar()) {
                        let mut a = p + fr.u[i] * spec.r1;
                        for _ in 0..2 {
                            let v = chord_foot(fs[i], face, a, s)? - p;
                            let v = v - tangent * v.dot(tangent);
                            a = p + v.normalize() * spec.r1;
                        }
                        fr.u[i] = (a - p).normalize();
                    }
                }
                // With overflow off a ball wider than a face rests on its far edge, found at each station along a curved
                // edge (live c2-impeller-loft's Fillet 4: an r 5 round on a 4 mm flange takes the whole side face).
                if let Some(&Some(j)) = cliff_faces.get(i) {
                    let (s1, s2) = setbacks(&fr, spec, side1_first)?;
                    fr.extent[j] = face_reach(ff[j], p, fr.u[j], [s1, s2][j], scale)?;
                }
                let side1_first = radius_first(spec, &fr, if c.forward { tangent } else { -tangent }, side1_first);
                return Ok((p, fr, side1_first, tangent));
            }
            acc += c.length;
        }
        Err(fail("empty chain"))
    };
    // A chamfer as sections: its offsets from the asked distances at one place, the same all along.
    let sized;
    let spec = match spec.reference.as_ref().filter(|r| r.offsets.is_none() && spec.section == Section::Chamfer) {
        Some(r) => {
            // (The middle of the chain's longest edge: c2-hunting-knife's Chamfer 1, live 2462.)
            let (mut acc, mut mid, mut longest) = (0.0f64, (lo + hi) / 2.0, 0.0f64);
            for c in &chain {
                if c.length > longest {
                    (mid, longest) = ((acc + c.length / 2.0).clamp(lo, hi), c.length);
                }
                acc += c.length;
            }
            // (Only where the faces' angle varies along the chain: elsewhere the offsets are OCCT's distances, and a
            // chamfer OCCT can't build stays failed: c2-rings-loft's pattern of Chamfer 2.)
            let mut spread = (f64::INFINITY, f64::NEG_INFINITY);
            for k in 0..=8 {
                let (_, fr, _, _) = station(lo + (hi - lo) * k as f64 / 8.0)?;
                let a = fr.u[0].dot(fr.u[1]).clamp(-1.0, 1.0).acos();
                spread = (spread.0.min(a), spread.1.max(a));
            }
            if !r.stopped && spread.1 - spread.0 < 1e-3 {
                return Err(fail("the faces' angle is the same all along"));
            }
            let (_, fr, ref_first, _) = station(mid)?;
            let (d, e) = setbacks(&fr, spec, ref_first)?;
            let (d, e) = if ref_first { (d, e) } else { (e, d) };
            let offsets = feet_offsets(d, e, fr.u[0].dot(fr.u[1]).clamp(-1.0, 1.0))?;
            sized = BlendSpec { reference: Some(ChamferRef { offsets: Some(offsets), ..r.clone() }), ..spec.clone() };
            &sized
        }
        None => spec,
    };
    let ranges = hold_ranges(spec, lo, hi, scale, &station)?;
    if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
        eprintln!("section blend: ranges {ranges:?} of {total}");
    }
    let partial = spec.partial.is_some() || ranges.len() > 1;
    // Running on into a tangent neighbour: the section carries on until it leaves the part (a chamfer's prism, G7),
    // not a fixed distance.
    let is_off = |at: DVec3, fr: &Frame, side1_first: bool| -> FResult<bool> {
        let (f, _, _) = section_face(at, fr, spec, side1_first)?;
        Ok(k::distance(&f, shape)?.distance > scale * 1e-9 && shape.classify_point(f.centroid()?, scale * 1e-9)? == k::PointClass::Outside)
    };
    let off_the_part = |end: DVec3, out: DVec3, ext: f64, fr: &Frame, side1_first: bool| -> FResult<f64> {
        let bb = shape.bounding_box(false)?;
        let limit = (bb.max - bb.min).length() + ext;
        let mut e = ext;
        while e < limit {
            if is_off(end + out * e, fr, side1_first)? {
                return Ok(e);
            }
            e *= 1.5;
        }
        Ok(limit)
    };
    // A chain's free end at a slight corner, or a spline's at a smooth joint: the round runs on past it and the next side cuts it off (live
    // hm1227-asm-mc-spline-sides).
    let slight = |p: DVec3, out: DVec3, edge: usize| {
        let edges = shape.edges();
        if !spec.run_on || spec.reference.is_some() {
            return false;
        }
        let at = edges_ending_at(&edges, p);
        slight_corner(&edges, &at, &faces, &ef, edge, (p, out)) || spline_leaves_side(&edges, &at, &faces, &ef, edge, (p, out))
    };
    // A chain's free end at a slight corner turned out of the part: the next side, carried back, cuts the round off (live
    // corner-1227).
    let carried_back = |p: DVec3, out: DVec3, c: &ChainEdge| -> Option<usize> {
        if !spec.run_on || spec.reference.is_some() {
            return None;
        }
        let edges = shape.edges();
        let (wall, reach) = side_carried_back(&edges, &edges_ending_at(&edges, p), &faces, &ef, c.index, (p, out), spec.r1.max(spec.r2))?;
        let convex = || super::cusp_blend::convexity(shape, &faces, &ef[c.index], &edges[c.index], (scale * 1e-6).max(1e-6)) == Some(true);
        (reach.is_finite() && (chain.len() == 1 || reach <= c.length) && convex()).then_some(wall)
    };
    // Other curves (live NE: an elliptic boss's foot): sections along the
    // whole chain, lofted into one tool (live's blend face is one spline).
    let general = chain.iter().any(|c| c.shape.edge_info().is_ok_and(|i| !matches!(i.curve, k::Curve::Line { .. } | k::Curve::Circle { .. })));
    let feature = ev.feature;
    let (mut cuts, mut adds) = (Vec::new(), Vec::new());
    // Each cut's chain edge (its rim, for the direct build).
    let mut cut_edges: Vec<usize> = Vec::new();
    let mut left_ends: Vec<Left> = Vec::new();
    // (Each concave round's too.)
    let mut add_edges: Vec<usize> = Vec::new();
    let mut refaced: Vec<(usize, Shape)> = Vec::new();
    // (Sharp corners whose pieces cut by zones: each piece's other face's plane and the other piece's (point, normal).)
    let mut zones: Vec<[(DVec3, DVec3); 2]> = Vec::new();
    let mut conics = Vec::new();
    // (The direct build by the ball tools, made with them.)
    let mut direct = None;
    if ball {
        let (tools, contacts, of) = match made {
            Some(BallTools(made, made_direct)) => {
                direct = made_direct;
                made?
            }
            None => {
                let hold = !ev.bool("allowEdgeOverflow");
                let loops = CONCAVE_BALLS.get() && spec.r1 == spec.r2 && matches!(spec.section, Section::Circular) && !at_middle && !hold;
                match loops.then(|| kept_loop_tools(shape, &chain, spec.r1)).flatten() {
                    Some(kept) => {
                        if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
                            eprintln!("section blend: the overflow check's tools");
                        }
                        kept?
                    }
                    None if chain.len() > MANY_BALLS => return Err(fail("too many edges for rolling balls")),
                    None => ball_tools(shape, &chain, &ef, &faces, ([spec.r1, spec.r2], spec.section, at_middle, hold), scale, None)?,
                }
            }
        };
        conics = contacts;
        // Which of each tool's faces lie on its supports (generated) and which are its blend: the tools in parallel
        // (a point on each face and a test against both supports: 6.4 of c2-hunting-knife's Fillet 5's 36 ms in turn).
        use rayon::prelude::*;
        let legacy = k::kernel_legacy();
        let on_supports: Vec<Vec<bool>> = tools
            .par_iter()
            .enumerate()
            .map(|(ti, tool)| {
                k::with_kernel_legacy(legacy.clone(), || {
                    let [f0, f1] = of[ti].1;
                    let supports = [&faces[f0], &faces[f1]];
                    tool.faces()
                        .iter()
                        .map(|f| match super::helpers_a::point_on_face_estimate(f) {
                            Some(q) if supports.iter().any(|s| s.contains_point(q, scale * 1e-6).unwrap_or(false)) => true,
                            Some(_) => f.is_planar(),
                            None => false,
                        })
                        .collect()
                })
            })
            .collect();
        for (ti, (tool, on)) in tools.into_iter().zip(on_supports).enumerate() {
            let ci = of[ti].0;
            let ename = body.edges[chain[ci].index].clone();
            let blend = Arc::new(TopoName::face(feature, Role::Blend(ename.clone())));
            let generated = Arc::new(TopoName::face(feature, Role::Generated(ename)));
            let names = on.into_iter().map(|g| if g { generated.clone() } else { blend.clone() }).collect();
            let fs = &ef[chain[ci].index];
            if CONCAVE_BALLS.with(|c| c.get())
                && fs.len() == 2
                && ball_edge(&chain[ci], [fs[0] as usize, fs[1] as usize], [&faces[fs[0] as usize], &faces[fs[1] as usize]], scale).is_ok_and(|b| !b.convex)
            {
                adds.push(NamedShape::new(tool, names));
                add_edges.push(chain[ci].index);
                continue;
            }
            left_ends.push(of[ti].2);
            cuts.push(NamedShape::new(tool, names));
            cut_edges.push(chain[ci].index);
        }
    }
    // (A convex round on a line run past its faces: crossing ones checked below.)
    let mut past_faces = false;
    // (A folding piece between two lines' pieces: its corner, filled after the Booleans.)
    let mut pinched: Option<(usize, [DVec3; 3])> = None;
    // (A folding piece begun where its contact crosses a line's: its corner, filled after the Booleans.)
    let mut crossed_corner: Option<(usize, [DVec3; 3])> = None;
    for &(lo, hi, held) in ranges.iter().filter(|_| !ball) {
    if general || held {
        const N: usize = 64;
        let whole = (chain[0].start - chain[chain.len() - 1].end).length() < 1e-9 && lo <= 1e-12 && hi >= total - 1e-12;
        // A round over a curve tighter than its setback on a support (c2-body-draft-naming's Fillet 2 across Fillet 1's
        // end: setback 9 mm, the end's radius 7.2 mm): its sections fold back there. Per piece the side it folds on and
        // the least radius along it.
        // (Their frames' turn along the edge is its own bend toward the face: only an edge bending tighter than half
        // its setback at its middle needs the stations, each a distance to both faces (c2-impeller-loft's failing
        // fillets: 3000 more, 6-10 s -> 22-25 s).)
        let may_bend = |ci: usize, plo: f64, phi: f64| -> FResult<bool> {
            let bend = tightest_bend(&chain[ci].shape)?;
            if bend <= 0.0 {
                return Ok(false);
            }
            let (_, fr, side1_first, _) = station((plo + phi) / 2.0)?;
            let (s1, s2) = setbacks(&fr, spec, side1_first)?;
            Ok(2.0 * bend * s1.max(s2) > 1.0)
        };
        let fold_of = |ci: usize, plo: f64, phi: f64| -> FResult<Option<(usize, f64)>> {
            if !may_bend(ci, plo, phi)? {
                return Ok(None);
            }
            let mut least: Option<(usize, f64)> = None;
            let h = 1e-4 * (phi - plo);
            for j in 0..=16 {
                let x = plo + (phi - plo) * (0.001 + 0.998 * j as f64 / 16.0);
                let (p, fr, side1_first, tangent) = station(x)?;
                let (p2, fr2, _, _) = station(x + h)?;
                let dl = (p2 - p).dot(tangent);
                let setback = setbacks(&fr, spec, side1_first)?;
                for (i, sb) in [(0, setback.0), (1, setback.1)] {
                    let kappa = (fr2.u[i] - fr.u[i]).dot(tangent) / dl;
                    if kappa < 0.0 && -1.0 / kappa < sb && least.is_none_or(|(_, r)| -1.0 / kappa < r) {
                        // (Folding on both faces: not clipped, as before.)
                        if least.is_some_and(|(side, _)| side != i) {
                            return Ok(None);
                        }
                        least = Some((i, -1.0 / kappa));
                    }
                }
            }
            Ok(least)
        };
        let edge_ranges: Vec<(f64, f64, usize)> = chain
            .iter()
            .scan(0.0f64, |acc, c| {
                let r = (acc.max(lo), (*acc + c.length).min(hi));
                *acc += c.length;
                Some(r)
            })
            .enumerate()
            .filter(|(_, (a, b))| b > a)
            .map(|(ci, (a, b))| (a, b, ci))
            .collect();
        let may_fold = !whole && !held && spec.reference.is_none() && chain.len() > 1;
        let edge_folds = match may_fold {
            true => edge_ranges.iter().map(|&(a, b, ci)| fold_of(ci, a, b)).collect::<FResult<Vec<_>>>()?,
            false => Vec::new(),
        };
        // Where the chain breaks after edge `ci`: a gap, or a sharp turn.
        let apart = |ci: usize| {
            let (a, b) = (&chain[ci], &chain[ci + 1]);
            (a.end - b.start).length() > 1e-9 || tangent_dir(a, false).ok().zip(tangent_dir(b, true).ok()).is_some_and(|(ta, tb)| ta.dot(tb) < 0.9998)
        };
        // A chamfer as sections: one loft (one face) per edge, as live's; others one along the chain.
        let mut pieces = vec![(lo, hi, 0)];
        if held && spec.reference.is_none() {
            // A held blend: one loft (one face) per chain edge and hold line edge, as live's (c2-variable-fillet-
            // faceblend: 8 faces round a pocket's rim); its radius bends where either changes, a loft through such a
            // bend needs ~4x the sections.
            pieces = held_pieces(spec, &chain, lo, hi, scale, &station)?;
            if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
                eprintln!("section blend: held pieces {pieces:?}");
            }
        } else if spec.reference.is_none() && (0..chain.len().saturating_sub(1)).any(&apart) {
            // Edges in separate runs (both walls of a slab picked): one loft per run, never one across the gap between
            // them (asm-scissor-lift's Fillet 13: a loft jumping between the two walls' outlines, 23 s of Boolean), nor
            // round a sharp corner (a mixed corner's convex chain run on round a concave round into an edge at 90 deg).
            // (A chain with a sharp corner: a piece per edge, each round its own face as live's (a mixed corner's: the
            // concave round's end curve's round between the lines' ones).)
            pieces.clear();
            let sharp = (0..chain.len() - 1).any(|ci| apart(ci) && (chain[ci].end - chain[ci + 1].start).length() <= 1e-9);
            let (mut acc, mut from, mut first) = (0.0f64, 0.0f64, 0usize);
            for (ci, c) in chain.iter().enumerate() {
                acc += c.length;
                if ci + 1 == chain.len() || sharp || apart(ci) {
                    let (a, b) = (from.max(lo), acc.min(hi));
                    if b > a {
                        pieces.push((a, b, first));
                    }
                    (from, first) = (acc, ci + 1);
                }
            }
        } else if !whole && chain.len() > 1 && (spec.reference.is_some() || edge_folds.iter().any(Option::is_some)) {
            // (A round that folds on an edge: one loft per edge, the folding one clipped below.)
            pieces = edge_ranges.clone();
        }
        let closed = whole && pieces.len() == 1;
        let folds: Vec<Option<(usize, f64)>> = match pieces.len() > 1 && edge_folds.len() == pieces.len() {
            true => edge_folds,
            false => vec![None; pieces.len()],
        };
        if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() && folds.iter().any(Option::is_some) {
            eprintln!("section blend: folds {folds:?}");
        }
        // A folding piece after a line's starts where its contact on the face it folds on crosses the line's, unclipped
        // (live c2-cov2-face-blend-partial-fillet's Fillet 3: the y 37 line to z 15.70, then the ellipse's offset).
        let mut crossed: Vec<Option<f64>> = vec![None; pieces.len()];
        for (pi, &(plo, phi, _)) in pieces.iter().enumerate() {
            let Some((side, _)) = folds[pi] else { continue };
            if pi == 0 || !matches!(chain[pieces[pi - 1].2].shape.edge_curve(), Ok(k::Curve::Line { .. })) {
                continue;
            }
            let nudge = 1e-9 * total;
            // (Not where its contact crosses the next line's too: the lines either side pinch it into a three-sided corner,
            // filled whole, live c2-body-draft-naming's Fillet 2.)
            if pi + 1 < pieces.len() && matches!(chain[pieces[pi + 1].2].shape.edge_curve(), Ok(k::Curve::Line { .. })) {
                let (ap, afr, afirst, _) = station(phi + nudge)?;
                let own_end = station(phi - nudge)?.1;
                if let Some(j2) = (0..2).find(|&j| afr.m[j].dot(own_end.m[side]) > 1.0 - 1e-6) {
                    let s2 = setbacks(&afr, spec, afirst)?;
                    let (a2, w2) = (ap + afr.u[j2] * [s2.0, s2.1][j2], afr.u[j2]);
                    let h = |x: f64| -> FResult<f64> {
                        let (p, fr, first, _) = station(x)?;
                        let s = setbacks(&fr, spec, first)?;
                        Ok((p + fr.u[side] * [s.0, s.1][side] - a2).dot(w2))
                    };
                    let hs: Vec<f64> = (1..32).map(|k| h(plo + (phi - plo) * k as f64 / 32.0)).collect::<FResult<_>>()?;
                    let tol = scale * 1e-7;
                    if hs.iter().any(|&v| v > tol) && hs.iter().any(|&v| v < -tol) {
                        continue;
                    }
                }
            }
            let (bp, bfr, bfirst, _) = station(plo - nudge)?;
            let own = station(plo + nudge)?.1;
            let Some(j) = (0..2).find(|&j| bfr.m[j].dot(own.m[side]) > 1.0 - 1e-6) else { continue };
            let bs = setbacks(&bfr, spec, bfirst)?;
            let (a, w) = (bp + bfr.u[j] * [bs.0, bs.1][j], bfr.u[j]);
            let g = |x: f64| -> FResult<f64> {
                let (p, fr, first, _) = station(x)?;
                let s = setbacks(&fr, spec, first)?;
                Ok((p + fr.u[side] * [s.0, s.1][side] - a).dot(w))
            };
            // From the far end back to the first station across the line's contact, then bisected.
            let far = g(phi - nudge)?;
            let tol = scale * 1e-7;
            if far.abs() <= tol {
                continue;
            }
            let (mut out, mut back) = (phi - nudge, None);
            for s in 1..64 {
                let x = phi - (phi - plo) * s as f64 / 64.0;
                if g(x)? * far.signum() < -tol {
                    back = Some(x);
                    break;
                }
                out = x;
            }
            let Some(mut inn) = back else { continue };
            if inn <= plo + 1e-3 * (phi - plo) {
                continue;
            }
            for _ in 0..48 {
                let mid = (inn + out) / 2.0;
                match g(mid)? * far.signum() <= 0.0 {
                    true => inn = mid,
                    false => out = mid,
                }
            }
            // Its corner: A where the contacts cross, B its other contact there, C the line's other contact at the joint.
            let (p, fr, first, _) = station(out)?;
            let s = setbacks(&fr, spec, first)?;
            let s = [s.0, s.1];
            crossed_corner = Some((pieces[pi].2, [p + fr.u[side] * s[side], p + fr.u[1 - side] * s[1 - side], bp + bfr.u[1 - j] * [bs.0, bs.1][1 - j]]));
            // (Begun a fifth of the way back: begun on the line's contact, or a tenth back, the Booleans failed.)
            crossed[pi] = Some(out - 0.2 * (out - plo));
        }
        if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() && crossed.iter().any(Option::is_some) {
            eprintln!("section blend: crossed {crossed:?}");
        }
        let last_piece = pieces.len() - 1;
        // A round's sections as wires (its bare loft reads only those); a chamfer's as faces (its loft's history).
        let section = if spec.reference.is_some() { section_face } else { section_wire };
        // Where chain lines `ci` and `cj` meet at `p` at a sharp corner on one plane they share, their other faces meeting
        // concave: the part under `cj`'s other face, which `ci`'s round leaves to `cj`'s (or to both: their run-ons'
        // common), as the plane bounding it (point, normal into it).
        let beyond_own = |ci: usize, cj: usize, p: DVec3| -> FResult<Option<[(DVec3, DVec3); 2]>> {
            let line = |c: usize| matches!(chain[c].shape.edge_curve(), Ok(k::Curve::Line { .. }));
            let own = ef.get(chain[ci].index).cloned().unwrap_or_default();
            let theirs = ef.get(chain[cj].index).cloned().unwrap_or_default();
            let shared: Vec<u32> = theirs.iter().copied().filter(|f| own.contains(f)).collect();
            let mine: Vec<u32> = own.iter().copied().filter(|f| !theirs.contains(f)).collect();
            let other: Vec<u32> = theirs.iter().copied().filter(|f| !own.contains(f)).collect();
            let ([sf], [mf], [of]) = (&shared[..], &mine[..], &other[..]) else { return Ok(None) };
            if !line(ci) || !line(cj) || [sf, mf, of].iter().any(|f| !faces[**f as usize].is_planar()) {
                return Ok(None);
            }
            let plane = |f: u32| -> FResult<(DVec3, DVec3)> {
                let on = faces[f as usize].project_point(p)?.point;
                Ok((on, faces[f as usize].normal_at_point(on)?.normalize()))
            };
            Ok(Some([plane(*mf)?, plane(*of)?]))
        };
        let mut jobs = Vec::new();
        for (pi, &(plo, phi, ci)) in pieces.iter().enumerate() {
            let plo = crossed[pi].unwrap_or(plo);
            // (A chamfer as sections: a ruled face, fewer sections; its cut took most of its time. At 24 a long curved
            // chain's loft strayed: c2-surf-workshop-knifehandle's mirrored chamfer faces 319.00 / 319.48 mm², live 319.35.)
            let total_n = if spec.reference.is_some() { 48 } else { N };
            let total_n = if held && pieces.len() > 1 { total_n.max(24 * pieces.len()) } else { total_n };
            let n = if pieces.len() > 1 { ((total_n as f64 * (phi - plo) / (hi - lo)).ceil() as usize).max(6) } else { total_n };
            // (A folding piece's sections twice as dense: at the usual count its side on a curved face left slivers there.)
            let fold = folds[pi].filter(|_| crossed[pi].is_none());
            let n = if fold.is_some() { 2 * n } else { n };
            // (Stations a hair inside a piece: one at its end vertex belongs to its own edge.)
            let nudge = if pieces.len() > 1 { 1e-9 * total } else { 0.0 };
            let line_at = |q: usize| matches!(chain[pieces[q].2].shape.edge_curve(), Ok(k::Curve::Line { .. }));
            if let Some((side, _)) = fold
                && pi > 0
                && pi < last_piece
                && line_at(pi - 1)
                && line_at(pi + 1)
            {
                let (before, after) = (station(plo - nudge)?, station(phi + nudge)?);
                let (start, end) = (station(plo + nudge)?.1, station(phi - nudge)?.1);
                pinched = pinch_corner(spec, side, &before, &after, [&start, &end], scale)?.map(|p| (ci, p));
                if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
                    eprintln!("section blend: folding piece {pi}'s corner {pinched:?}");
                }
            }
            // A plane at the vertex `q` of chain edge `ci`, not one of its faces, square to `out`.
            let square_end = |ci: usize, q: DVec3, out: DVec3| {
                let own = ef.get(chain[ci].index).cloned().unwrap_or_default();
                faces.iter().enumerate().any(|(i, f)| {
                    !own.contains(&(i as u32))
                        && f.is_planar()
                        && f.vertices().iter().any(|v| v.vertex_point().is_ok_and(|x| (x - q).length() <= scale * 1e-7))
                        && f.normal_at_point(q).is_ok_and(|n| n.normalize().dot(out).abs() > 1.0 - 1e-9)
                })
            };
            // A point at a vertex of only one chain edge.
            let free_at = |q: DVec3| chain.iter().filter(|o| (o.start - q).length() <= scale * 1e-7 || (o.end - q).length() <= scale * 1e-7).count() == 1;
            // A piece ending at a sharp corner of its chain (no gap there).
            let joint = |q: usize| q > 0 && (chain[q - 1].end - chain[q].start).length() <= 1e-9 && apart(q - 1);
            let (sharp_start, sharp_end) = (pi > 0 && joint(ci), pi < last_piece && joint(pieces[pi + 1].2));
            let mut secs = Vec::new();
            let mut starts = Vec::new();
            let mut beyond: Vec<(DVec3, DVec3)> = Vec::new();
            let mut corners: Vec<DVec3> = Vec::new();
            let mut convex = false;
            let count = if closed { n } else { n + 1 };
            for k in 0..count {
                // A closed loft starts a quarter of the way round: its own seam
                // on the edge's (the periodic faces' seam) made OCCT's boolean
                // with an elliptic boss's whole side come back empty.
                let f = if closed { (k as f64 / n as f64 + 0.25).fract() } else { k as f64 / n as f64 };
                let (p, fr, side1_first, tangent) = station((plo + (phi - plo) * f).clamp(plo + nudge, phi - nudge))?;
                let here = match held {
                    true => held_spec(spec, p, tangent, &fr, scale)?,
                    false => spec.clone(),
                };
                let (face, e3, cv) = section(p, &fr, &here, side1_first)?;
                // (One loft can't cut and add: a run turning from convex to concave through faces meeting tangent is
                // refused before its Boolean (asm-scissor-lift's Fillet 13: 18.9 s to an invalid result).)
                if k > 0 && cv != convex {
                    return Err(fail("the round turns from convex to concave along the edges"));
                }
                convex = cv;
                // (Its corner: the edge's point, or out in the air for a chamfer as sections.)
                let corner = e3[0].edge_info()?.start;
                // A chamfer as sections runs straight on past a free end of its chain until it is off the part.
                let run_on = if spec.reference.is_some() && !closed && convex && ((k == 0 && (pi == 0 || free_start(ci))) || (k == n && (pi == last_piece || free_end(ci)))) {
                    let out = if k == 0 { -tangent } else { tangent };
                    let e = 2.0 * spec.r1.max(spec.r2);
                    let probe = p + out * e + (fr.u[0] + fr.u[1]) * (0.1 * e);
                    (!tangent_continues(shape, p, out, usize::MAX) && shape.classify_point(probe, scale * 1e-9)? == k::PointClass::Outside).then_some(out * e)
                } else {
                    None
                };
                // (A line's piece beside a folding one runs on past their joint by its setback: what the folding one's
                // clip leaves near its ends; within the round, the corner being convex.)
                let line = matches!(chain[ci].shape.edge_curve(), Ok(k::Curve::Line { .. }));
                let sharp = (k == 0 && sharp_start) || (k == n && sharp_end);
                let beside = |q: usize| folds.get(q).is_some_and(|f| f.is_some());
                let at_slight = convex && !held && !closed && folds[pi].is_none() && (k == 0 || k == n) && free_at(p) && slight(p, if k == 0 { -tangent } else { tangent }, chain[ci].index);
                let run_on = match run_on {
                    None if line && convex && ((k == 0 && pi > 0 && beside(pi - 1)) || (k == n && beside(pi + 1))) => {
                        let (s1, s2) = setbacks(&fr, &here, side1_first)?;
                        Some(if k == 0 { -tangent } else { tangent } * s1.max(s2))
                    }
                    // A convex piece runs on past a sharp corner of its chain while that's off the part (its end flush
                    // with the other piece's faces left the Booleans open), as a line's round meets the next one there.
                    None if convex && !held && folds[pi].is_none() && sharp => {
                        let out = if k == 0 { -tangent } else { tangent };
                        let e = 2.0 * here.r1.max(here.r2);
                        let probe = p + out * e + (fr.u[0] + fr.u[1]) * (0.1 * e);
                        match shape.classify_point(probe, scale * 1e-9)? == k::PointClass::Outside {
                            true => Some(out * e),
                            // Into the part: two lines' rounds on a plane they share, their other faces meeting concave,
                            // each runs on and cuts only off the part under the other's other face; under both faces
                            // what both run-ons would cut (c2-genesis-trunk-hanger's 3.7: the groove's rounds into the
                            // end plane, square-capped, left slivers of the three faces there).
                            false => beyond_own(ci, if k == 0 { ci - 1 } else { pieces[pi + 1].2 }, p)?.map(|[own, (oo, on)]| {
                                corners.push(p);
                                beyond.push((oo, -on));
                                zones.push([own, (oo, on)]);
                                out * e
                            }),
                        }
                    }
                    None if at_slight => {
                        let out = if k == 0 { -tangent } else { tangent };
                        let least = 2.0 * here.r1.max(here.r2);
                        let far = off_the_part(p, out, least, &fr, side1_first)?;
                        // (Hardly further than it must: at three times its radius c2-surf-workshop-split's 3 mm loft folds.)
                        let mut e = far;
                        for near in [1.1, 1.2, 1.35].map(|f| f * far / 1.5) {
                            if near > least && is_off(p + out * near, &fr, side1_first)? {
                                e = near;
                                break;
                            }
                        }
                        Some(out * e)
                    }
                    // A round's line ending free (no other chain edge there) on a face not square to it runs on while that's
                    // off the part, as a line's round alone does: that face trims it (c2-genesis-trunk-hanger's 3.7 rounds into
                    // the slanted end planes; capped square at the vertex they left slivers of them).
                    None if spec.reference.is_none() && convex && !held && !closed && folds[pi].is_none() && (line || leaves) && (k == 0 || k == n) && free_at(p) && !square_end(ci, p, if k == 0 { -tangent } else { tangent }) => {
                        let out = if k == 0 { -tangent } else { tangent };
                        let e = 2.0 * here.r1.max(here.r2);
                        let probe = p + out * e + (fr.u[0] + fr.u[1]) * (0.1 * e);
                        (!tangent_continues(shape, p, out, usize::MAX) && shape.classify_point(probe, scale * 1e-9)? == k::PointClass::Outside).then_some(out * e)
                    }
                    r => r,
                };
                // (A folding piece's sections clipped a tenth short of its least radius on the side it folds on.)
                let face = match fold {
                    Some((side, rho)) => {
                        let (u, v) = (fr.u[side], fr.u[1 - side]);
                        let c = u.dot(v);
                        let dual = (u - v * c) / (1.0 - c * c);
                        let normal = dual.normalize();
                        let origin = corner + u * (0.9 * rho);
                        let plane = k::Plane { origin, x_dir: normal.any_orthonormal_vector(), normal };
                        let whole_face = k::make_face_from_wire(&face, true)?;
                        let kept = k::split_by_plane(&whole_face, &plane)?.shape.faces().into_iter().find(|f| super::helpers_a::point_on_face_estimate(f).is_some_and(|q| (q - origin).dot(normal) < 0.0));
                        let Some(kept) = kept else { return Err(fail("a folding round's section clipped away")) };
                        kept.wires().into_iter().next().ok_or_else(|| fail("a clipped section with no wire"))?
                    }
                    None => face,
                };
                // A chamfer's run-on bends with its edge's turn at the end (c2-surf-workshop-knifehandle's Chamfer 1 runs on
                // up the blade's curving tip onto its round as live's; straight on, it met the round 0.36 mm short).
                let past: Vec<(Shape, DVec3)> = match run_on {
                    Some(v) => {
                        let out = v.normalize();
                        let turn = match spec.reference.is_some() {
                            true => {
                                let h = ((phi - plo) / n as f64).min(v.length());
                                let inside = if k == 0 { -station((plo + h).min(phi))?.3 } else { station((phi - h).max(plo))?.3 };
                                (out - inside) / h
                            }
                            false => DVec3::ZERO,
                        };
                        match turn.length() * v.length() > 1e-4 {
                            true => (1..=3)
                                .map(|j| {
                                    let s = v.length() * j as f64 / 3.0;
                                    let q = glam::DQuat::from_rotation_arc(out, (out + turn * s).normalize());
                                    let at = p + out * s + turn * (0.5 * s * s);
                                    let bent = Frame { u: [q * fr.u[0], q * fr.u[1]], m: [q * fr.m[0], q * fr.m[1]], extent: fr.extent, air: fr.air };
                                    Ok((section(at, &bent, &here, side1_first)?.0, at + q * (corner - p)))
                                })
                                .collect::<FResult<Vec<_>>>()?,
                            // (Past a sharp corner, sections as dense as the piece's own: one 7 mm on from a curving piece's
                            // last made its loft swing out, a tool fifteen times the round.)
                            false => {
                                let steps = match (sharp || at_slight || leaves) && spec.reference.is_none() {
                                    true => (v.length() * n as f64 / (phi - plo)).ceil().clamp(1.0, 16.0) as usize,
                                    false => 1,
                                };
                                (1..=steps).map(|j| Ok((section(p + v * (j as f64 / steps as f64), &fr, &here, side1_first)?.0, corner + v * (j as f64 / steps as f64)))).collect::<FResult<Vec<_>>>()?
                            }
                        }
                    }
                    None => Vec::new(),
                };
                if k == 0 {
                    for (f, q) in past.iter().rev() {
                        secs.push(f.clone());
                        starts.push(*q);
                    }
                }
                secs.push(face);
                starts.push(corner);
                if k != 0 {
                    for (f, q) in past {
                        secs.push(f);
                        starts.push(q);
                    }
                }
            }
            jobs.push((pi, ci, secs, starts, convex, (corners, beyond)));
        }
        // The lofts in parallel (c2-variable-fillet-faceblend's eight took 425 ms one after another); a round's bare (a
        // chamfer's sides as the Loft feature makes them: c2-hunting-knife's Chamfer 1 needs them).
        use rayon::prelude::*;
        let legacy = k::kernel_legacy();
        let chamfer = spec.reference.is_some();
        // A round's line between planes: its sections all one, extruded (a cylinder, as live's; lofted, a B-spline).
        let prism = |ci: usize| {
            !chamfer && !held && !closed && matches!(chain[ci].shape.edge_curve(), Ok(k::Curve::Line { .. })) && ef.get(chain[ci].index).is_some_and(|fs| fs.iter().all(|&f| faces[f as usize].is_planar()))
        };
        if bounded_work() && jobs.len() > MANY_LOFTS {
            return Err(fail("too many tools for a try with a work limit"));
        }
        let lofts = jobs
            .par_iter()
            // Every section starts at its corner: a curvature section's B-spline wires twisted otherwise.
            .map(|(_, ci, secs, starts, _, _)| {
                k::with_kernel_legacy(legacy.clone(), || match (chamfer, prism(*ci), secs.first(), starts.first().zip(starts.last())) {
                    (false, true, Some(first), Some((a, b))) => k::make_face_from_wire(first, true).and_then(|f| k::extrude(&f, *b - *a)),
                    (true, ..) => k::loft(secs, &k::LoftOptions { solid: true, closed, start_points: Some(starts.clone()), ..Default::default() }),
                    _ => k::loft_tool(secs, closed, starts, false),
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        // (Run-on tools past a sharp corner into the part, whole, for the second piece there: (corners, tool).)
        let mut run_past: Vec<(Vec<DVec3>, NamedShape)> = Vec::new();
        for ((pi, ci, secs, _, convex, (corners, beyond)), tool) in jobs.into_iter().zip(lofts) {
            if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
                eprintln!("section blend: loft of {} sections (closed {closed}, chain {} edges): valid {} volume {:?} faces {}", secs.len(), chain.len(), tool.shape.is_valid(), tool.shape.volume(), tool.shape.count(ShapeType::Face));
            }
            // (A try's loft that comes out inside out never cuts clean: a 3 mm round on a nut's 5 mm thread, 2.3 s of work.)
            if bounded_work() && tool.shape.volume().is_ok_and(|v| v <= 0.0) {
                return Err(fail("a round's tool came out inside out"));
            }
            // The face touching neither support is the blend face (a held blend's later pieces on one edge: its splits).
            let ename = body.edges[chain[ci].index].clone();
            let on_edge = pieces[..pi].iter().filter(|q| q.2 == ci).count();
            let blend = match on_edge {
                0 => Arc::new(TopoName::face(feature, Role::Blend(ename.clone()))),
                k => Arc::new(TopoName::face(feature, Role::Blend(Arc::new(TopoName::Split { parent: ename.clone(), by: feature, ordinal: k as u16 })))),
            };
            let generated = Arc::new(TopoName::face(feature, Role::Generated(ename)));
            let supports: Vec<&Shape> = chain.iter().flat_map(|c| ef.get(c.index).cloned().unwrap_or_default()).map(|f| &faces[f as usize]).collect();
            // (Only the end sections can be a cap.)
            let ends = [secs.first(), secs.last()]
                .into_iter()
                .flatten()
                .map(|s| if s.shape_type() == ShapeType::Face { Ok(s.clone()) } else { k::make_face_from_wire(s, true) })
                .collect::<Result<Vec<_>, _>>()?;
            // (A point on each face found once: per section it was ~1,000 projections in c2-variable-fillet-faceblend.)
            let name_faces = |shape: &Shape| -> Vec<Name> {
                shape
                    .faces()
                    .iter()
                    .map(|f| {
                        let Some(q) = super::helpers_a::point_on_face_estimate(f) else { return blend.clone() };
                        let on = |s: &Shape| s.contains_point(q, scale * 1e-6).unwrap_or(false);
                        if (f.is_planar() && ends.iter().any(on)) || supports.iter().any(|s| on(s)) { generated.clone() } else { blend.clone() }
                    })
                    .collect()
            };
            let mut shape = tool.shape;
            let r = spec.r1.max(spec.r2);
            // (A zone piece is cut by the other piece's other face's plane, but not where the other piece's run-on is: the
            // second piece at a corner keeps the first's run-on, so the run-ons' common is cut once. As the common added
            // as a tool of its own, coinciding with both pieces, the part's cut took 630 ms of trunk-hanger's 3.7, now 240.)
            let ext = (!beyond.is_empty()).then(|| shape.clone());
            let mut firsts = Vec::new();
            for (q, w) in corners.iter().zip(&beyond) {
                let mut wall = half_space(*w, r)?;
                if let Some(i) = run_past.iter().position(|(qs, _)| qs.iter().any(|p| (*p - *q).length() <= scale * 1e-7)) {
                    wall = k::cut(&wall, &run_past[i].1.shape)?.shape;
                    firsts.push(i);
                }
                shape = k::cut(&shape, &wall)?.shape;
            }
            let mut names = name_faces(&shape);
            // (Its faces on the first's run-on named as the first's.)
            for (f, n) in shape.faces().iter().zip(names.iter_mut()) {
                let Some(q) = super::helpers_a::point_on_face_estimate(f) else { continue };
                let on_first = |i: &usize| {
                    let t = &run_past[*i].1;
                    t.shape.faces().iter().zip(&t.names.faces).find(|(g, _)| g.contains_point(q, scale * 1e-6).unwrap_or(false)).map(|(_, m)| m.clone())
                };
                if let Some(m) = firsts.iter().find_map(on_first) {
                    *n = m;
                }
            }
            if let Some(ext) = ext {
                let names = name_faces(&ext);
                run_past.push((corners, NamedShape::new(ext, names)));
            }
            let named = NamedShape::new(shape, names);
            if convex {
                cuts.push(named);
                cut_edges.push(chain[ci].index);
            } else {
                adds.push(named);
            }
        }
    }
    let mut at = 0.0;
    for (ci, c) in chain.iter().enumerate().filter(|_| !general && !held) {
        let (a, b) = ((lo - at).max(0.0), (hi - at).min(c.length));
        at += c.length;
        if b <= a {
            continue;
        }
        let fs = ef.get(c.index).cloned().unwrap_or_default();
        if fs.len() != 2 {
            return Err(fail("the edge doesn't have two faces"));
        }
        let ff = [&faces[fs[0] as usize], &faces[fs[1] as usize]];
        let side1_first = match &spec.reference {
            Some(r) => r.faces.contains(&(fs[0] as usize)),
            None => spec.sides.as_ref().is_none_or(|sd| sd.side1.contains(&(fs[0] as usize))),
        };
        let info = c.shape.edge_info()?;
        let ename = body.edges[c.index].clone();
        let r_ext = 2.0 * spec.r1.max(spec.r2).max(spec.width.unwrap_or(0.0));
        // Only planes slanted to the edge at its free end `p` besides its own faces: a concave round runs into them,
        // trimmed (c2-genesis-trunk-hanger's "3.7": the grooves' rounds end where two 20° end planes meet, as live's).
        let slanted_end = |p: DVec3, out: DVec3| {
            let mut at = faces.iter().enumerate().filter(|(i, f)| !fs.contains(&(*i as u32)) && f.vertices().iter().any(|v| v.vertex_point().is_ok_and(|x| (x - p).length() <= scale * 1e-7))).peekable();
            at.peek().is_some() && at.all(|(_, f)| f.is_planar() && f.normal_at_point(p).is_ok_and(|n| (0.1..1.0 - 1e-9).contains(&n.normalize().dot(out).abs())))
        };
        // A concave round on a convex one this feature has just made: the ball rolls on round that one's cylinder, below the
        // face it ends on, until its section is all in the part (and a hair on). The length past the arc's end.
        let round_a_round = |is_start: bool| -> FResult<Option<f64>> {
            let k::Curve::Circle { center, radius, .. } = &info.curve else { return Ok(None) };
            if !spec.over_rounds || !(if is_start { free_start(ci) } else { free_end(ci) }) {
                return Ok(None);
            }
            let mid_prm = (info.first_param + info.last_param) / 2.0;
            let mid = c.shape.point_at(mid_prm)?;
            let fr = frame_at(shape, ff, mid, c.shape.tangent_at(mid_prm)?.normalize(), scale)?;
            let concave = fr.u[0].dot(fr.m[1]) <= 0.0;
            let outside = (fr.u[0] + fr.u[1]).dot(mid - *center) > 0.0;
            Ok((concave && outside).then(|| radius * ((radius / (radius + spec.r1.max(spec.r2))).acos() + 0.05)))
        };
        // How far to run on past a bound: only at the chain's ends, not at partial bounds; and whether that run-on is
        // a concave round's, trimmed where it meets the faces beyond.
        let ext_at = |is_start: bool| -> FResult<(f64, bool)> {
            let (end_of_chain, at_bound) = if is_start { (free_start(ci), partial && a > 1e-12) } else { (free_end(ci), partial && b < c.length - 1e-12) };
            // (An end no other picked edge meets, between the chain's ends: a concave round runs on into slanted planes there,
            // a convex one where nothing of the part is ahead.)
            let q = if is_start { c.start } else { c.end };
            let gap = !end_of_chain && chain.iter().filter(|o| (o.start - q).length() <= scale * 1e-7 || (o.end - q).length() <= scale * 1e-7).count() == 1;
            // A closed edge has no free end.
            if !(end_of_chain || gap) || at_bound || (c.start - c.end).length() < 1e-9 {
                return Ok((0.0, false));
            }
            let (p, out) = if is_start { (c.start, -tangent_dir(c, true)?) } else { (c.end, tangent_dir(c, false)?) };
            if let Some(ext) = round_a_round(is_start)? {
                return Ok((ext, false));
            }
            if let Some(next) = tangent_next(shape, p, out, c.index) {
                // (Between picked edges only where the part curves away from the section, which then leaves it: live
                // fillet-face-chain-1223's block with round corners; beside a slot's ends it would run on into the part.)
                let leaves = || -> FResult<bool> {
                    let fr = frame_at(shape, ff, c.shape.point_at((info.first_param + info.last_param) / 2.0)?, out, scale)?;
                    let bend = (next - p) - out * (next - p).dot(out);
                    Ok(fr.u[0].dot(fr.m[1]) > 0.0 && bend.dot(fr.u[0] + fr.u[1]) > scale * 1e-9)
                };
                return Ok((if spec.run_on && (!gap || (matches!(info.curve, k::Curve::Line { .. }) && leaves()?)) { r_ext } else { 0.0 }, false));
            }
            // Past a free end there's nothing to cut: run on so the tool ends outside.
            let mid_prm = (info.first_param + info.last_param) / 2.0;
            let mid = c.shape.point_at(mid_prm)?;
            let fr = frame_at(shape, ff, mid, c.shape.tangent_at(mid_prm)?.normalize(), scale)?;
            // A concave edge's section is added: running on past the part's
            // end would stick out of it (with overflow, what does is trimmed).
            if fr.u[0].dot(fr.m[1]) <= 0.0 {
                let trim = matches!(info.curve, k::Curve::Line { .. }) && ((spec.overflow && !gap) || slanted_end(p, out));
                return Ok(if trim { (r_ext, true) } else { (0.0, false) });
            }
            if !gap && (slight(p, out, c.index) || carried_back(p, out, c).is_some()) {
                return Ok((r_ext, false));
            }
            let probe = p + out * (r_ext * 0.5) + (fr.u[0] + fr.u[1]) * (r_ext * 0.05);
            Ok((if shape.classify_point(probe, scale * 1e-9)? == k::PointClass::Outside { r_ext } else { 0.0 }, false))
        };
        let ((e0, trim0), (e1, trim1)) = (ext_at(true)?, ext_at(false)?);
        let walls_at = |is_start: bool, ext: f64| -> FResult<Vec<(&Shape, DVec3)>> {
            if !spec.run_on || ext <= 0.0 || !(if is_start { free_start(ci) } else { free_end(ci) }) {
                return Ok(Vec::new());
            }
            let (p, out) = if is_start { (c.start, -tangent_dir(c, true)?) } else { (c.end, tangent_dir(c, false)?) };
            if let Some(w) = carried_back(p, out, c) {
                return Ok(vec![(&faces[w], p)]);
            }
            let square_to = |w: usize| faces[w].normal_at_point(p).is_ok_and(|n| n.normalize().dot(out).abs() > 0.1);
            Ok(walls_past(shape, &faces, &ef, c.index, p, out, scale).into_iter().filter(|w| square_to(*w)).map(|w| (&faces[w], p)).collect())
        };
        let (walls0, walls1) = (walls_at(true, e0)?, walls_at(false, e1)?);
        // A free end where an edge left out folds back along this one: a concave round's arc on an end face, the wall it
        // comes off cut away behind it. The ball rolls straight on along that wall, not round the arc's circle (live
        // fillet-face-chain-duct-1224's small cylinder beside the torus).
        let folds_back = |is_start: bool| -> FResult<bool> {
            if !spec.over_rounds || !(if is_start { free_start(ci) } else { free_end(ci) }) {
                return Ok(false);
            }
            let (p, back) = if is_start { (c.start, tangent_dir(c, true)?) } else { (c.end, -tangent_dir(c, false)?) };
            let Some((e, _)) = tangent_next_edge(shape, p, back, c.index) else { return Ok(false) };
            // (Not at the foot of the wall: there the part goes on past the arc.)
            let convex = || super::cusp_blend::convexity(shape, &faces, &ef[e], &shape.edges()[e], scale * 1e-6) == Some(true);
            Ok(chain.iter().all(|o| o.index != e) && convex())
        };
        let (tool, names, convex) = match &info.curve {
            k::Curve::Line { .. } => {
                let d = (c.end - c.start).normalize();
                let mut fr = frame_at(shape, ff, c.start + d * ((a + b) / 2.0), d, scale)?;
                let side1_first = radius_first(spec, &fr, if c.forward { d } else { -d }, side1_first);
                // With overflow off the ball rests on a face's far edge; on, a section wider than a face runs on past it
                // and the cut trims it where it meets the faces beyond (live c2-extension-spring's Fillet 2: a 1.5 mm
                // Curvature round across a 1 mm arm's end, two meeting in the middle of a 3 mm end).
                if spec.cliff {
                    for (k, fi) in ff.iter().enumerate() {
                        let line_dist = |q: DVec3| (q - c.start - d * (q - c.start).dot(d)).length();
                        fr.extent[k] = fi.vertices().iter().filter_map(|v| v.vertex_point().ok()).map(line_dist).fold(0.0, f64::max);
                    }
                }
                // (Where it stops at a wall: past what the wall's slant leaves of it.)
                let reach = |end: DVec3, out: DVec3, ext: f64, walls: &[(&Shape, DVec3)]| -> FResult<f64> {
                    if ext <= 0.0 || !spec.run_on {
                        return Ok(ext);
                    }
                    if !walls.is_empty() {
                        return Ok(6.0 * ext);
                    }
                    off_the_part(end, out, ext, &fr, side1_first)
                };
                let (e0, e1) = (reach(c.start + d * a, -d, e0, &walls0)?, reach(c.start + d * b, d, e1, &walls1)?);
                let p0 = c.start + d * (a - e0);
                let (face, edges3, convex) = section_face(p0, &fr, spec, side1_first)?;
                // (Overflow's run-on is a concave round's. A convex one between planes taller than one of them runs past
                // its far edge, the faces beyond trimming it (qa FILLET-R12-BLOCK-OVERFLOW: live's R12 on a 10 mm high
                // block's top edges); one within its faces fails, as live's.)
                if spec.overflow && convex {
                    let (s1, s2) = setbacks(&fr, spec, side1_first)?;
                    let line_dist = |q: DVec3| (q - c.start - d * (q - c.start).dot(d)).length();
                    let reach = |fi: &Shape| fi.vertices().iter().filter_map(|v| v.vertex_point().ok()).map(line_dist).fold(0.0, f64::max);
                    if !ff.iter().all(|fi| fi.is_planar()) || !ff.iter().zip([s1, s2]).any(|(fi, sb)| sb > reach(fi) + scale * 1e-7) {
                        return Err(fail("a convex edge's round with overflow"));
                    }
                    past_faces = true;
                }
                let tool = k::extrude(&face, d * (b - a + e0 + e1))?;
                let names = tool_names(feature, &tool, &face, &edges3[1], &ename);
                if !convex && ((spec.overflow && e0 + e1 > 0.0) || trim0 || trim1) {
                    let run_on = [(c.start + d * (a - e0), e0), (c.start + d * b, e1)]
                        .into_iter()
                        .filter(|(_, e)| *e > 0.0)
                        .map(|(q, e)| k::extrude(&section_face(q, &fr, spec, side1_first)?.0, d * e).map(|t| t.shape).map_err(FeatureError::from))
                        .collect::<FResult<Vec<_>>>()?;
                    let generated = Arc::new(TopoName::face(feature, Role::Generated(ename.clone())));
                    let (kept, faces_on) = trimmed_run_on(shape, ([fs[0] as usize, fs[1] as usize], [c.start + d * a, c.start + d * b]), (tool.shape, names), &generated, &run_on, r_ext, scale)?;
                    adds.extend(kept);
                    refaced.extend(faces_on);
                    continue;
                }
                (tool.shape, names, convex)
            }
            k::Curve::Circle { center, axis, radius, .. } => {
                // Angles along the chain direction.
                let span = (info.last_param - info.first_param).abs();
                let (f0, f1) = (a / c.length, b / c.length);
                let (back0, back1) = (folds_back(true)?, folds_back(false)?);
                let (g0, g1) = (if back0 { 0.0 } else { e0 / radius }, if back1 { 0.0 } else { e1 / radius });
                let mut ax = axis.normalize();
                if !c.forward {
                    ax = -ax;
                }
                let p0 = rotate(c.start, *center, ax, f0 * span - g0);
                let along = ax.cross(rotate(c.start, *center, ax, (f0 + f1) / 2.0 * span) - *center).normalize();
                let fr = frame_at(shape, ff, rotate(c.start, *center, ax, (f0 + f1) / 2.0 * span), along, scale)?;
                let side1_first = radius_first(spec, &fr, if c.forward { along } else { -along }, side1_first);
                // Frame at p0: rotate the mid frame back.
                let back = (f0 - (f0 + f1) / 2.0) * span - g0;
                let rot = |v: DVec3| glam::DQuat::from_axis_angle(ax, back) * v;
                let fr0 = Frame { u: [rot(fr.u[0]), rot(fr.u[1])], m: [rot(fr.m[0]), rot(fr.m[1])], extent: fr.extent, air: fr.air };
                let (face, edges3, convex) = section_face(p0, &fr0, spec, side1_first)?;
                for is_start in [true, false].into_iter().filter(|s| convex && if *s { back0 } else { back1 }) {
                    let (p, out) = if is_start { (c.start, -tangent_dir(c, true)?) } else { (c.end, tangent_dir(c, false)?) };
                    let turn = glam::DQuat::from_axis_angle(ax, if is_start { -0.5 } else { 0.5 } * (f1 - f0) * span);
                    let fr = Frame { u: fr.u.map(|v| turn * v), m: fr.m.map(|v| turn * v), extent: fr.extent, air: fr.air };
                    let (face, edges3, _) = section_face(p, &fr, spec, side1_first)?;
                    let tool = k::extrude(&face, out * off_the_part(p, out, r_ext, &fr, side1_first)?)?;
                    let names = tool_names(feature, &tool, &face, &edges3[1], &ename);
                    cuts.push(NamedShape::new(tool.shape, names));
                    cut_edges.push(chain[ci].index);
                }
                let mut angle = (f1 - f0) * span + g0 + g1;
                // A closed circle (live K3: a conic on a Ø20 boss's top edge) is
                // blended all round; an arc never runs on past a full turn.
                let closed = span >= std::f64::consts::TAU - 1e-9;
                if angle >= std::f64::consts::TAU - 1e-9 {
                    if !(closed && e0 == 0.0 && e1 == 0.0) {
                        return Err(fail("the blend would run all round"));
                    }
                    angle = std::f64::consts::TAU;
                }
                let tool = k::revolve(&face, *center, ax, angle)?;
                let names = tool_names(feature, &tool, &face, &edges3[1], &ename);
                let (tool, names) = if convex { on_part_edges(shape, tool.shape, names, scale) } else { (tool.shape, names) };
                (tool, names, convex)
            }
            _ => return Err(fail("only lines and arcs")),
        };
        let (tool, names) = if convex && !(walls0.is_empty() && walls1.is_empty()) {
            let mid = c.shape.point_at((info.first_param + info.last_param) / 2.0)?;
            let generated = Arc::new(TopoName::face(feature, Role::Generated(ename.clone())));
            stopped_at(tool, names, &[walls0, walls1].concat(), mid, &generated, spec.r1.max(spec.r2), scale)?
        } else {
            (tool, names)
        };
        let named = NamedShape::new(tool, names);
        if convex {
            cuts.push(named);
            cut_edges.push(chain[ci].index);
        } else {
            adds.push(named);
            add_edges.push(chain[ci].index);
        }
    }
    }
    // (Rounds run past their faces that cross in the part away from a corner they share fail, as live's: R12 on a 40 x
    // 20 x 10 block's top edges, the top's two rounds crossing.)
    if past_faces {
        let ends = |e: usize| -> FResult<[DVec3; 2]> {
            let i = shape.sub_shape(ShapeType::Edge, e)?.edge_info()?;
            Ok([i.start, i.end])
        };
        for i in 0..cuts.len() {
            for j in i + 1..cuts.len() {
                let (a, b) = (ends(cut_edges[i])?, ends(cut_edges[j])?);
                if a.iter().any(|p| b.iter().any(|q| p.distance(*q) < scale * 1e-7)) || k::distance(&cuts[i].shape, &cuts[j].shape)?.distance > scale * 1e-7 {
                    continue;
                }
                let both = k::boolean(k::BooleanOp::Common, std::slice::from_ref(&cuts[i].shape), std::slice::from_ref(&cuts[j].shape), &k::BooleanOptions::default())?.shape;
                let inside = k::boolean(k::BooleanOp::Common, std::slice::from_ref(shape), std::slice::from_ref(&both), &k::BooleanOptions::default())?.shape;
                if inside.volume().unwrap_or(0.0) > scale.powi(3) * 1e-9 {
                    return Err(fail("rounds past their faces crossing"));
                }
            }
        }
    }
    // Held blends (hold lines) built directly where they can be: the loft's sides only approximate a curved wall, and a
    // cut by them leaves slivers (c2-variable-fillet-faceblend's rounded ends).
    // (A conic round's ball tools run on past a free end of the chain, over the part's end: built directly they leave
    // it open, so they go to closed_run_on first; the build failed there in 140 ms of c2-impeller-loft's Fillet 3.)
    let near_end = |a: DVec3, b: DVec3| (a - b).length() < scale * 1e-9;
    // (A closed edge's ends are its own: not free.)
    let free_end = chain.iter().any(|c| [c.start, c.end].iter().any(|&q| chain.iter().map(|o| near_end(o.start, q) as usize + near_end(o.end, q) as usize).sum::<usize>() == 1));
    // (Closed edges have nothing to run on past: declined directly, their rounds go to the Boolean (c2-rings-loft's
    // Fillet 1, two bore ellipses: one round each, as live).)
    let all_closed = chain.iter().all(|c| near_end(c.start, c.end));
    let conic_run_on = ball && matches!(spec.section, Section::Conic(_)) && free_end && direct.is_none();
    // (Concave rounds joined to each other end to end: a tool on a boss's round only touches it along the contact, where
    // the fuse left slivers. With free ends only a long chain: OCCT's fuses of c2-impeller-loft's #43, 33 tools, took 28 s
    // for the direct build's 1.)
    if ball && cuts.is_empty() && !adds.is_empty() && (!free_end || adds.len() > 8) && add_edges.len() == adds.len() {
        // (A closed edge on free-form faces: the fuse's tools reach a little into the part, and the round's edge weaves in and
        // out of the faces it touches; the direct build's lie on them.)
        let on_faces = all_closed && add_edges.iter().any(|&e| ef[e].iter().any(|&f| !plain_face(&faces[f as usize])));
        let made = on_faces.then(|| with_sides_on_faces(|| ball_tools(shape, &chain, &ef, &faces, ([spec.r1, spec.r2], spec.section, at_middle, !ev.bool("allowEdgeOverflow")), scale, None)));
        let tools: Vec<Shape> = match made {
            Some(Ok((made, ..))) if made.len() == adds.len() => made,
            _ => adds.iter().map(|t| t.shape.clone()).collect(),
        };
        // (Overflow off, the face past a sharp edge stays as it is: not this round, trimmed by it; the fuse's as before.)
        let past_edge = on_faces && !ev.bool("allowEdgeOverflow") && sharp_edges_in_reach(shape, &chain, &ef, &faces, spec.r1, scale)?.iter().any(|(_, points)| points.iter().any(|q| tools.iter().any(|t| holds_point(t, *q, 1e-3 * spec.r1))));
        let rims = add_edges.iter().map(|&e| shape.sub_shape(ShapeType::Edge, e)).collect::<Result<Vec<_>, _>>()?;
        let made = (!past_edge).then(|| k::blend_direct_adding(shape, &tools, &rims));
        match made {
            Some(Ok(res)) if res.shape.count(ShapeType::Solid) == 1 && (!free_end || within_tools(shape, &res.shape, k::BooleanOp::Fuse, &adds)) => {
                let names = body.shape_names();
                let face_names = ev.name_result(&[&names], &res.history, &res.shape, &BTreeMap::new(), Some(&|n: &Name| Role::Blend(n.clone())));
                ev.replace_body(bi, res.shape, face_names);
                return Ok(());
            }
            other => {
                if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
                    eprintln!("section blend: the concave rounds' direct build declined: {:?}", other.map(|o| o.map(|r| (r.shape.is_valid(), r.shape.count(ShapeType::Solid))).map_err(|e| e.to_string())));
                }
            }
        }
    }
    let walls = if spec.run_on && adds.is_empty() && refaced.is_empty() { super::wall_touch::touched_walls(shape, &chain.iter().map(|c| c.index).collect::<Vec<_>>()) } else { Vec::new() };
    if !walls.is_empty() {
        let reach = spec.r1.max(spec.r2).max(spec.width.unwrap_or(0.0));
        cuts = cuts.iter().map(|t| super::wall_touch::outside_walls(t, &walls, reach, scale)).collect::<FResult<Vec<_>>>()?.concat();
    }
    let ball = ball && walls.is_empty();
    if walls.is_empty() && (ball || ranges.iter().any(|r| r.2)) && adds.is_empty() && !cuts.is_empty() && !conic_run_on {
        let tools: Vec<Shape> = cuts.iter().map(|t| t.shape.clone()).collect();
        let rims = cut_edges.iter().map(|&e| shape.sub_shape(ShapeType::Edge, e)).collect::<Result<Vec<_>, _>>()?;
        let build = if asymmetric(spec) { k::blend_direct_mitred } else { k::blend_direct };
        match direct.take().unwrap_or_else(|| build(shape, &tools, &rims)) {
            // (Checked valid by the build.)
            Ok(res) if res.shape.count(ShapeType::Solid) == 1 => {
                let names = body.shape_names();
                let face_names = ev.name_result(&[&names], &res.history, &res.shape, &BTreeMap::new(), Some(&|n: &Name| Role::Blend(n.clone())));
                let (shape, face_names) = if ball { conic_contacts(ev, shape, &chain.iter().map(|c| c.shape.clone()).collect::<Vec<_>>(), &conics, res.shape, face_names, spec.r1)? } else { (res.shape, face_names) };
                ev.replace_body(bi, shape, face_names);
                return Ok(());
            }
            other => {
                if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
                    eprintln!("section blend: direct build declined: {:?}", other.map(|r| (r.shape.is_valid(), r.shape.count(ShapeType::Solid))).map_err(|e| e.to_string()));
                }
                // (A rolling ball's sides only approximate its curved faces: a boolean by them leaves slivers. Run on past a
                // free end, they're trimmed below and built directly again. A conic round's too: its sections by the faces'
                // tangents follow (c2-surf-workshop-britatap's Fillet 1: the balls' Boolean failed after 7 s).)
                if ball && !free_end && !all_closed {
                    return Err(fail("the rolling balls' direct build declined"));
                }
            }
        }
    }
    // A conic round's rolling-ball tools for the Boolean: each run on past a free end only up to the faces it meets
    // there, extended (c2-impeller-loft's Fillet 3: run on through the lips' collar it cut that off; live's rounds end on
    // the chamfer faces).
    // (The faces a concave round's run-on extended: their old edge joins the new piece; a convex one's ends stay.)
    // A round's rolling-ball tools the direct build declined, run on past a free end the same way, then built directly
    // again (asm-welding-config's Fillet 5: R 0.1 in round a plate's outline whose ends run under a tube's rim).
    let joined_refaced = refaced.len();
    // (The part refaced for a declined run-on direct build, when that is all the Boolean way refaces: c2-impeller-loft's
    // Fillet 3 refaced the same 4 faces again, 50 ms.)
    let mut refaced_part = None;
    let circular = !matches!(spec.section, Section::Conic(_));
    // (A ball that rolled round and off the part leaves nothing for a corner to cut back: its whole round is cut. Not one
    // folded on itself: its Boolean took 21 s and more to an error, qa's cli-draft-hang and c2-config-parts-linear-rail.)
    let ends_free = |c: &ChainEdge| [c.start, c.end].map(|q| chain.iter().map(|o| near_end(o.start, q) as usize + near_end(o.end, q) as usize).sum::<usize>() == 1);
    let rolled_off = circular
        && left_ends.iter().any(|l| l.contains(&Some(true)))
        && cut_edges.iter().zip(&left_ends).all(|(&ei, l)| chain.iter().find(|c| c.index == ei).is_some_and(|c| ends_free(c).iter().zip(l).all(|(free, l)| !free || l.is_some())))
        && cuts.iter().all(|t| t.shape.is_valid());
    if ROLLED_OFF_ONLY.get() && !rolled_off {
        return Err(fail("the ball doesn't roll off the part"));
    }
    let _bound = rolled_off.then(|| ToolsBound::new(ROLLED_OFF_WORK));
    if ball && (!circular || (adds.is_empty() && !cuts.is_empty())) && !all_closed && !rolled_off {
        let near = |a: DVec3, b: DVec3| (a - b).length() < scale * 1e-9;
        let mut trimmed = Vec::new();
        let mut running = Vec::new();
        let (mut rims_trimmed, mut rims_running) = (Vec::new(), Vec::new());
        for (tool, &ei) in cuts.iter().zip(&cut_edges) {
            let Some(c) = chain.iter().find(|c| c.index == ei) else { return Err(fail("a tool with no chain edge")) };
            let fs = &ef[c.index];
            let supports = [fs[0] as usize, fs[1] as usize];
            let mut run_on = Vec::new();
            let mut sound = None;
            for (q, out) in [(c.start, -tangent_dir(c, true)?), (c.end, tangent_dir(c, false)?)] {
                if chain.iter().filter(|o| near(o.start, q) || near(o.end, q)).count() > 1 {
                    continue;
                }
                // (A ledge far narrower than the round between it and the next picked edge's: both roll on over it and
                // cross. Cut by the ledge's face carried on, a wedge of the part stayed between them.)
                let met = |x: DVec3| chain.iter().filter(|o| near(o.start, x) || near(o.end, x)).count();
                if circular && chain.iter().filter(|o| o.index != ei).flat_map(|o| [o.start, o.end]).any(|x| (x - q).length() < 0.1 * spec.r1 && met(x) == 1) {
                    continue;
                }
                // (A round folded on itself has no end to run on, and OCCT can take 100 times longer to split it:
                // cli-draft-hang's Fillet 4 round a 227 deg turn, 21.5 s to the error it gave in 1.1 s.)
                if !*sound.get_or_insert_with(|| tool.shape.is_valid()) {
                    if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
                        eprintln!("section blend: edge {ei}'s round folded on itself, not run on");
                    }
                    return Err(fail("a run-on round folded on itself"));
                }
                let plane = k::Plane { origin: q, x_dir: out.any_orthonormal_vector(), normal: out };
                for piece in k::split_by_plane(&tool.shape, &plane)?.shape.solids() {
                    if (piece.centroid()? - q).dot(out) > 0.0 {
                        run_on.push((piece, q, out));
                    }
                }
            }
            if run_on.is_empty() {
                trimmed.push(tool.clone());
                rims_trimmed.push(ei);
                continue;
            }
            let generated = Arc::new(TopoName::face(feature, Role::Generated(body.edges[c.index].clone())));
            rims_running.push(ei);
            running.push(RunOnTool { tool: tool.shape.clone(), names: tool.names.faces.clone(), supports, generated, run_on, len: c.length, mid: c.shape.edge_info().and_then(|i| c.shape.point_at(0.5 * (i.first_param + i.last_param)))? });
        }
        let n_running = running.len();
        if !running.is_empty() {
            let ((kept, faces_on), cornered) = closed_run_on((&faces, &tight_faces), &ef, running, scale)?;
            if circular && kept.len() != n_running {
                return Err(fail("a run-on round left in pieces"));
            }
            // The direct build again by the tools run on (c2-surf-workshop-knifehandle's Fillet 2: the tip's small rounds,
            // which the Boolean's builder failed on beside the long rounds' near-coincident sides; its Fillet 3, the
            // Blade's side cut by the run-on round's touch curve along its crease, as live's 12 edges).
            if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
                eprintln!("section blend: run on: {n_running} tools, {} pieces kept, {} faces refaced, volumes {:?}", kept.len(), faces_on.len(), kept.iter().map(|t| t.shape.volume().unwrap_or(0.0) * 1e9).collect::<Vec<_>>());
            }
            if !circular && adds.is_empty() && kept.len() == n_running {
                let mut part = shape.clone();
                for (i, on) in &faces_on {
                    part = k::reface_on(&part, *i, on)?;
                }
                let edges: Vec<usize> = rims_trimmed.iter().chain(&rims_running).copied().collect();
                let tools: Vec<Shape> = trimmed.iter().chain(&kept).map(|t| t.shape.clone()).collect();
                let rims = edges.iter().map(|&e| part.sub_shape(ShapeType::Edge, e)).collect::<Result<Vec<_>, _>>()?;
                // (Not where a run-on ran into a corner: the rounds keep what lies between the corner's faces, their touch
                // curves ending inside the part's faces, and the build declined (c2-impeller-loft's Fillet 3, 0.085 mm
                // short of its x 0 face: 140 ms).)
                match (!cornered).then(|| k::blend_direct(&part, &tools, &rims)) {
                    Some(Ok(res)) if res.shape.count(ShapeType::Solid) == 1 => {
                        let names = body.shape_names();
                        let face_names = ev.name_result(&[&names], &res.history, &res.shape, &BTreeMap::new(), Some(&|n: &Name| Role::Blend(n.clone())));
                        // (A face the run-on extended: its old edge and the new piece running on from it one edge, as
                        // the Boolean way's join and live's: knifehandle's Fillet 3, the run-on face's edge on the blade's
                        // side in two.)
                        let corners: Vec<DVec3> = faces_on.iter().flat_map(|(i, _)| faces[*i].vertices()).filter_map(|v| v.vertex_point().ok()).collect();
                        let un = k::join_edges_at(&res.shape, &corners, scale * 1e-7, 1e-4)?;
                        let face_names = ev.name_result(&[&crate::regen::eval::names_for(&res.shape, face_names)], &un.history, &un.shape, &BTreeMap::new(), None);
                        if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
                            eprintln!("section blend: run-on direct build: {} edges, joined {}", res.shape.edges().len(), un.shape.edges().len());
                        }
                        let (shape, face_names) = conic_contacts(ev, shape, &chain.iter().map(|c| c.shape.clone()).collect::<Vec<_>>(), &conics, un.shape, face_names, spec.r1)?;
                        ev.replace_body(bi, shape, face_names);
                        return Ok(());
                    }
                    other => {
                        if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
                            eprintln!("section blend: direct build by the run-on tools declined: {:?}", other.map(|r| r.map(|r| r.shape.count(ShapeType::Solid)).map_err(|e| e.to_string())));
                        }
                    }
                }
                if joined_refaced == 0 {
                    refaced_part = Some(part);
                }
            }
            trimmed.extend(kept);
            refaced.extend(faces_on);
        }
        cuts = trimmed;
        if circular {
            if n_running == 0 || refaced.len() > joined_refaced {
                return Err(fail("the rolling balls' direct build declined"));
            }
            let tools: Vec<Shape> = cuts.iter().map(|t| t.shape.clone()).collect();
            let rims = rims_trimmed.iter().chain(&rims_running).map(|&e| shape.sub_shape(ShapeType::Edge, e)).collect::<Result<Vec<_>, _>>()?;
            let res = match k::blend_direct(shape, &tools, &rims) {
                Ok(res) if res.shape.count(ShapeType::Solid) == 1 => res,
                _ => return Err(fail("the rolling balls' direct build declined, run on")),
            };
            let names = body.shape_names();
            let face_names = ev.name_result(&[&names], &res.history, &res.shape, &BTreeMap::new(), Some(&|n: &Name| Role::Blend(n.clone())));
            // (The pieces of a face the run-ons end on, split where the part's slivers were, one face again: live's
            // 890 mm² tube bottom, 7 pieces in ours.)
            let un = k::unify_same_domain(&res.shape)?;
            let face_names = ev.name_result(&[&crate::regen::eval::names_for(&res.shape, face_names)], &un.history, &un.shape, &BTreeMap::new(), None);
            let (shape, face_names) = conic_contacts(ev, shape, &chain.iter().map(|c| c.shape.clone()).collect::<Vec<_>>(), &conics, un.shape, face_names, spec.r1)?;
            ev.replace_body(bi, shape, face_names);
            return Ok(());
        }
    }
    // (Where convex rounds end on faces, the faces they reach keep their edges away from the rounds as they were: the
    // unify joined the three arcs round c2-impeller-loft's front face, live's three. The rounds' tight boxes: a lofted
    // tool's loose one reached the bottom arc.)
    let kept_along: Vec<Shape> = if refaced.len() > joined_refaced {
        let boxes: Vec<k::BoundingBox> = cuts.iter().filter_map(|t| t.shape.bounding_box(true).ok()).collect();
        let meets = |b: k::BoundingBox| boxes.iter().any(|t| t.min.cmple(b.max).all() && b.min.cmple(t.max).all());
        // (Tight boxes only where the loose one meets: a tight box lies inside it; each edge once. Every face's and edge's
        // tight box was 50 ms of c2-impeller-loft's Fillet 3.)
        let tight_meets = |s: &Shape| s.bounding_box(false).is_ok_and(meets) && s.bounding_box(true).is_ok_and(meets);
        let mut edges: Vec<Shape> = Vec::new();
        let face_meets = |i: usize| faces[i].bounding_box(false).is_ok_and(meets) && tight_faces[i].get_or_init(|| faces[i].bounding_box(true).ok()).is_some_and(meets);
        for e in (0..faces.len()).filter(|&i| face_meets(i)).flat_map(|i| faces[i].edges()) {
            if !edges.iter().any(|x| x.is_same(&e)) {
                edges.push(e);
            }
        }
        edges.retain(|e| !tight_meets(e));
        edges
    } else {
        Vec::new()
    };
    // (A convex round's side lofted along a curved face only approximates it: where the cut leaves the part open (a
    // mixed corner's convex chain round a concave round's end), the cut again with a thousandth of the radius' tolerance.)
    let again: Vec<NamedShape> = if adds.is_empty() && refaced.is_empty() { cuts.clone() } else { Vec::new() };
    // (Two edges on one face: the second edge's tool always changes what the first one's cut left there, so never cut one
    // at a time: knifehandle's Chamfer 1, 65 ms.)
    let on = |c: &ChainEdge| ef.get(c.index).cloned().unwrap_or_default();
    let tools_touch = chain.iter().enumerate().any(|(i, a)| chain[i + 1..].iter().any(|b| on(a).iter().any(|f| on(b).contains(f))));
    let mut named = body_named(&body);
    let uncut = named.clone();
    match refaced_part {
        Some(part) => named.shape = part,
        None => {
            for (i, on) in &refaced {
                named.shape = k::reface_on(&named.shape, *i, on)?;
            }
        }
    }
    if named.shape.count(ShapeType::Solid) == 0 {
        named = sheet_blend(ev, &named, cuts.into_iter().chain(adds).collect(), &chain.iter().map(|c| c.shape.clone()).collect::<Vec<_>>(), scale)?;
    } else {
        let on_free_form = || add_edges.iter().any(|&e| ef[e].iter().any(|&f| !plain_face(&faces[f as usize])));
        let supports: Vec<Name> = chain.iter().flat_map(on).filter_map(|f| uncut.names.faces.get(f as usize).cloned()).collect();
        for (op, mut tools) in [(k::BooleanOp::Cut, cuts), (k::BooleanOp::Fuse, adds)] {
            if tools.is_empty() {
                continue;
            }
            let at_once = |tools: &[NamedShape]| tools_boolean(|| bool_named_with(ev, op, &named, tools, &k::BooleanOptions { tools_touch, takes_open: true, fused_once: bounded_work(), ..Default::default() }));
            let fused = |tools: &[NamedShape]| if bounded_work() { with_tools_work(ONE_BOOLEAN_WORK, || at_once(tools)) } else { at_once(tools) };
            let mut first = fused(&tools);
            // (After the fuse: the cuts that look for closed-off pieces took 0.65 s of c2-impeller-loft's Fillet 38.)
            // (Not after a failed one: c2-config-parts-nuts' 1 mm round took 40 s to fail.)
            if op == k::BooleanOp::Fuse
                && let Ok((fused_shape, names)) = &first
                && may_be_closed_off(fused_shape, names, &tools, &supports)?
                && let Some(less) = reached(&named.shape, &tools, &chain, scale)
            {
                tools = less;
                first = fused(&tools);
            }
            let (mut s, mut n) = first?;
            // (Closed rounds crossing at a thin wall's bottom: OCCT's cut can leave the part as it was (c2-rings-loft's
            // Fillet 1 at Extrude 1 depth 10.4 mm); again with a tolerance of a 200th of the radius.)
            let unchanged = |s: &Shape| (named.shape.volume().unwrap_or(0.0) - s.volume().unwrap_or(0.0)).abs() < 1e-3 * tools.iter().map(|t| t.shape.volume().unwrap_or(0.0)).sum::<f64>();
            if all_closed && op == k::BooleanOp::Cut && unchanged(&s) {
                let shapes: Vec<Shape> = tools.iter().map(|t| t.shape.clone()).collect();
                let res = tools_boolean(|| Ok(k::boolean(op, std::slice::from_ref(&named.shape), &shapes, &k::BooleanOptions { fuzzy: 5e-3 * spec.r1.max(spec.r2), ..Default::default() })?))?;
                let mut args: Vec<&crate::naming::ShapeNames> = vec![&named.names];
                args.extend(tools.iter().map(|t| &t.names));
                n = ev.name_result(&args, &res.history, &res.shape, &BTreeMap::new(), None);
                s = res.shape;
            }
            // (A concave chain's rounds fused at once, OCCT's fuses can lose the part where their lofts meet a free-form
            // wall tangentially (c2-impeller-loft's #38 round its loft side: three pieces): then one round at a time, up to
            // the first that fails. On plain walls the rounds are exact, and one at a time leaves the same open part
            // (c2-genesis-trunk-hanger's Fillet 1: 1.1 s more to fail).)
            let mut open = s.open_edges()? > 0;
            let mut kept = open || within_tools(&named.shape, &s, op, &tools);
            let apart = op == k::BooleanOp::Fuse && (open || s.count(ShapeType::Solid) != 1);
            if apart && std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
                eprintln!("section blend: {} rounds fused apart (open {open}, {} solids), on a free-form wall {}", tools.len(), s.count(ShapeType::Solid), on_free_form());
            }
            // (A bounded try ends where nothing at all is left: no round fused apart after that has come out.)
            let gone = bounded_work() && s.count(ShapeType::Solid) == 0;
            if tools.len() > 1 && !gone && (!kept || apart && on_free_form()) {
                let mut acc = named.clone();
                let mut all_kept = true;
                for t in &tools {
                    let (s1, n1) = tools_boolean(|| bool_named_with(ev, op, &acc, std::slice::from_ref(t), &k::BooleanOptions { takes_open: true, ..Default::default() }))?;
                    all_kept = s1.open_edges()? > 0 || within_tools(&acc.shape, &s1, op, std::slice::from_ref(t));
                    if !all_kept {
                        break;
                    }
                    acc = NamedShape::new(s1, n1);
                }
                if all_kept && acc.shape.open_edges()? == 0 && acc.shape.count(ShapeType::Solid) >= 1 {
                    (s, n) = (acc.shape, acc.names.faces);
                    (open, kept) = (false, true);
                }
            }
            if gone || !open && !kept {
                return Err(fail("the rounds' Booleans lost the part"));
            }
            // (OCCT's fuse can give the part back as it was, valid, the picked edge still sharp: FILLET-OK-UNCHANGED. The
            // edge first: a free-form part's volume takes long.)
            let sharp = || left_sharp(&named.shape, &s, &add_edges.iter().filter_map(|&e| shape.sub_shape(ShapeType::Edge, e).ok()).collect::<Vec<_>>());
            if !open && op == k::BooleanOp::Fuse && sharp() && unchanged(&s) {
                return Err(fail("the rounds' fuse left the part as it was"));
            }
            // (Its cut too, or it takes a bit off beside the edge: a rail's edge between a hole's chamfer and a groove,
            // FILLET-OPEN-BODIES-0113. Nearly smooth edges aside.)
            let turned = |e: usize| -> Option<Shape> {
                let edge = shape.sub_shape(ShapeType::Edge, e).ok()?;
                let i = edge.edge_info().ok()?;
                let p = edge.point_at(0.5 * (i.first_param + i.last_param)).ok()?;
                let &[f, g] = ef.get(e)?.as_slice() else { return None };
                let [n, m] = [f, g].map(|f| faces[f as usize].normal_at_point(p).map(|n| n.normalize_or_zero()));
                (n.ok()?.dot(m.ok()?) < 0.995).then_some(edge)
            };
            if !open && op == k::BooleanOp::Cut && spec.partial.is_none() && left_sharp(&named.shape, &s, &cut_edges.iter().filter_map(|&e| turned(e)).collect::<Vec<_>>()) {
                return Err(fail("the rounds' cut left an edge sharp"));
            }
            // (A concave round's loft a hair off a free-form wall leaves skins of a few um apart from the part: dropped
            // (c2-impeller-loft's #38 loft side, 0.01 mm3 along 30 mm).)
            if op == k::BooleanOp::Fuse && uncut.shape.count(ShapeType::Solid) == 1 && s.count(ShapeType::Solid) > 1 {
                let tiny = 1e-3 * spec.r1.max(spec.r2).powi(3);
                let pieces = crate::regen::eval::split_solids(&s, &n, None);
                let big: Vec<&NamedShape> = pieces.iter().filter(|p| p.shape.volume().unwrap_or(0.0).abs() >= tiny).collect();
                if let [one] = big[..] {
                    named = one.clone();
                    continue;
                }
            }
            named = NamedShape::new(s, n);
        }
        // An open part (the tools' Booleans leaving holes: asm-scissor-lift 9cbb0e's Fillet 18 with concave balls)
        // fails here: unifying it crashed the kernel.
        if named.shape.open_edges()? > 0 {
            let shapes: Vec<Shape> = again.iter().map(|t| t.shape.clone()).collect();
            // (At the working scale last, a spline's round run straight on through the next side: it stays open in metres.)
            let mended = [
                k::BooleanOptions { fuzzy: 1e-3 * spec.r1.max(spec.r2), takes_open: true, ..Default::default() },
                k::BooleanOptions { scaled: true, takes_open: true, ..Default::default() },
            ];
            let whole = |s: &Shape| s.count(ShapeType::Solid) == 1 && s.open_edges().is_ok_and(|n| n == 0) && within_tools(&uncut.shape, s, k::BooleanOp::Cut, &again);
            let cut = |opts: &k::BooleanOptions| tools_boolean(|| Ok(k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&uncut.shape), &shapes, opts)?));
            let mut res = None;
            for opts in mended.iter().take(if leaves { 2 } else { 1 }).filter(|_| !again.is_empty()) {
                res = cut(opts).ok().filter(|r| whole(&r.shape));
                if res.is_some() {
                    break;
                }
            }
            let Some(res) = res else { return Err(fail("the rounds' Booleans left the part open")) };
            let mut args: Vec<&crate::naming::ShapeNames> = vec![&uncut.names];
            args.extend(again.iter().map(|t| &t.names));
            let n = ev.name_result(&args, &res.history, &res.shape, &BTreeMap::new(), None);
            named = NamedShape::new(res.shape, n);
        }
    }
    // (Marked after the Booleans, which drop marks.)
    if !kept_along.is_empty() {
        k::mark_kept_edges(&named.shape, &kept_along, true)?;
    }
    // (Where the run-on extended faces, the edges between two of its tools' faces keep their ends: live's extended face
    // keeps the vertex where its old span ends (c2-impeller-loft's Fillet 3: the bevel's edge on the x 5 plane, live's
    // Jf5 and Jf1); the unify joined them.)
    if refaced.len() > joined_refaced {
        let on_tool = |n: &Name| {
            let mut n: &TopoName = n;
            while let TopoName::Split { parent, .. } = n {
                n = parent;
            }
            matches!(n, TopoName::Face { feature: f, role: Role::Generated(_) } if *f == feature)
        };
        let names = &named.names.faces;
        let between = |fs: &[u32]| fs.len() == 2 && fs.iter().all(|f| names.get(*f as usize).is_some_and(on_tool));
        let meets: Vec<Shape> = named.shape.edges().into_iter().zip(named.shape.edge_faces()?).filter(|(_, fs)| between(fs)).map(|(e, _)| e).collect();
        if !meets.is_empty() {
            k::mark_kept_ends(&named.shape, &meets)?;
        }
    }
    // (At a sharp corner cut by zones, a round's edge on one of the two other faces keeps its vertex where the other's
    // plane crosses it, between the zones: live's (c2-genesis-trunk-hanger's 3.7: the floor's edge with the round
    // across the groove is 0.052 + 3.75 + 0.052 mm, split under the walls).)
    if !zones.is_empty() {
        let tol = scale * 1e-7;
        let on = |(o, n): (DVec3, DVec3), q: DVec3| (q - o).dot(n).abs() <= tol;
        let tool = |n: &Name| {
            let mut n: &TopoName = n;
            while let TopoName::Split { parent, .. } = n {
                n = parent;
            }
            matches!(n, TopoName::Face { feature: f, .. } if *f == feature)
        };
        let names = &named.names.faces;
        let mut split = Vec::new();
        for (e, fs) in named.shape.edges().into_iter().zip(named.shape.edge_faces()?) {
            let Ok(i) = e.edge_info() else { continue };
            if fs.len() != 2 || !fs.iter().any(|f| names.get(*f as usize).is_some_and(tool)) {
                continue;
            }
            let mid = (i.start + i.end) * 0.5;
            if zones.iter().any(|&[a, b]| [(a, b), (b, a)].iter().any(|&(x, y)| on(x, i.start) && on(x, i.end) && on(x, mid) && (on(y, i.start) || on(y, i.end)))) {
                split.push(e);
            }
        }
        if !split.is_empty() {
            k::mark_kept_ends(&named.shape, &split)?;
        }
    }
    // A hold line is the user's split of its face: it stays (live 2233: the top's strip beyond an r 6 round).
    let held = spec.sides.as_ref().is_some_and(|s| !s.hold.is_empty());
    let un = if held { k::unify_edges(&named.shape)? } else { k::unify_same_domain(&named.shape)? };
    if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
        eprintln!("section blend: boolean valid {} solids {}, unified valid {} solids {}", named.shape.is_valid(), named.shape.count(ShapeType::Solid), un.shape.is_valid(), un.shape.count(ShapeType::Solid));
    }
    let mut names = ev.name_result(&[&named.names], &un.history, &un.shape, &BTreeMap::new(), None);
    let mut shape = un.shape;
    // (A Boolean leaves the pieces of a face a convex round's run-on extended on copies of its surface, apart: one face
    // again.)
    if refaced.len() > joined_refaced {
        let ons: Vec<Shape> = refaced[joined_refaced..].iter().map(|(_, on)| on.clone()).collect();
        let merged = k::merge_on_surfaces(&shape, &ons, scale * 1e-7)?;
        if !merged.shape.is_same(&shape) {
            names = ev.name_result(&[&crate::regen::eval::names_for(&shape, names)], &merged.history, &merged.shape, &BTreeMap::new(), None);
            shape = merged.shape;
        }
    }
    // A face extended to meet the round: its old edge and the new piece running on from it one edge, as live's.
    if joined_refaced > 0 {
        let corners: Vec<DVec3> = refaced[..joined_refaced].iter().flat_map(|(i, _)| faces[*i].vertices()).filter_map(|v| v.vertex_point().ok()).collect();
        let joined = k::join_edges_at(&shape, &corners, scale * 1e-7, 1e-4)?;
        names = ev.name_result(&[&crate::regen::eval::names_for(&shape, names)], &joined.history, &joined.shape, &BTreeMap::new(), None);
        shape = joined.shape;
    }
    // A chamfer's sliver end (an edge under 0.02 mm it made): one vertex, as live's (c2-hunting-knife's Chamfer 1: the
    // bottom strip 0.011 mm wide where it meets the slope, live 2462's JZQ; 0.037 and 0.044 mm edges stay).
    if spec.reference.is_some() {
        const SLIVER: f64 = 2e-5;
        let mid = |x: &Shape| x.edge_info().ok().filter(|i| i.length < SLIVER).and_then(|i| x.point_at(0.5 * (i.first_param + i.last_param)).ok());
        let before: Vec<DVec3> = body.shape.edges().iter().filter_map(mid).collect();
        let made: Vec<DVec3> = shape.edges().iter().filter_map(mid).filter(|p| before.iter().all(|q| (*p - *q).length() > SLIVER)).collect();
        if !made.is_empty() {
            let collapsed = k::collapse_short_edges(&shape, &made, SLIVER)?;
            names = ev.name_result(&[&crate::regen::eval::names_for(&shape, names)], &collapsed.history, &collapsed.shape, &BTreeMap::new(), None);
            shape = collapsed.shape;
        }
    }
    // A folding round's corner as live's: three-sided, filled.
    if let Some((ci, corner)) = pinched {
        let corner_name = TopoName::face(feature, Role::Blend(body.edges[chain[ci].index].clone()));
        let filled = fill_pinched_corner(&shape, &names, &corner_name, corner, scale)?;
        if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
            eprintln!("section blend: pinched corner filled: {}", filled.is_some());
        }
        if let Some((s, n)) = filled {
            (shape, names) = (s, n);
        }
    }
    if let Some((ci, corner)) = crossed_corner {
        let ename = body.edges[chain[ci].index].clone();
        let corner_name = Arc::new(TopoName::face(feature, Role::Blend(Arc::new(TopoName::Split { parent: ename, by: feature, ordinal: 1 }))));
        let filled = fill_crossed_corner(&shape, &names, &corner_name, corner, scale)?;
        if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
            eprintln!("section blend: crossed corner {corner:?} filled: {}", filled.is_some());
        }
        if let Some((s, n)) = filled {
            (shape, names) = (s, n);
        }
    }
    // (A surface's round: one surface again.)
    let sheet = body.shape.count(ShapeType::Solid) == 0;
    if !shape.is_valid() || (sheet && shape.count(ShapeType::Shell) != 1) || (!sheet && shape.count(ShapeType::Solid) != 1) {
        return Err(fail("the result is not one valid solid"));
    }
    if stretch_missing(Some(&body.shape), &shape, spec.r1.max(spec.r2)) {
        return Err(fail("an edge of the round ends short of its corner"));
    }
    if !sheet && let Some((split, cuts, round)) = split_at_support_seams(&shape, &names, feature, scale)? {
        if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
            eprintln!("section blend: round split at {} support seams: valid {}", cuts.len(), split.shape.is_valid());
        }
        if split.shape.is_valid() && split.shape.count(ShapeType::Solid) == 1 {
            k::mark_kept_edges(&split.shape, &cuts, false)?;
            names = ev.name_result(&[&crate::regen::eval::names_for(&shape, names)], &split.history, &split.shape, &BTreeMap::new(), None);
            shape = split.shape;
            // (A closed loft's round closes where its first and last sections meet, an edge on it once the cuts open the
            // ring (britatap's 1380.65 mm² piece in two): joined on its surface made periodic.)
            let joined = k::join_across_closure(&shape, &round)?;
            if joined.shape.is_valid() && joined.shape.count(ShapeType::Solid) == 1 && joined.shape.count(ShapeType::Face) < shape.count(ShapeType::Face) {
                names = ev.name_result(&[&crate::regen::eval::names_for(&shape, names)], &joined.history, &joined.shape, &BTreeMap::new(), None);
                shape = joined.shape;
            }
        }
    }
    ev.replace_body(bi, shape, names);
    Ok(())
}

/// Points along an edge, evenly by parameter.
fn points_along(e: &Shape) -> FResult<Vec<DVec3>> {
    const N: usize = 64;
    let i = e.edge_info()?;
    Ok((0..=N).map(|j| e.point_at(i.first_param + (i.last_param - i.first_param) * j as f64 / N as f64)).collect::<Result<Vec<_>, _>>()?)
}

/// How far `q` is from the line through `points`.
fn off_line(points: &[DVec3], q: DVec3) -> f64 {
    let off = |w: &[DVec3]| {
        let d = w[1] - w[0];
        (w[0] + d * ((q - w[0]).dot(d) / d.length_squared().max(1e-300)).clamp(0.0, 1.0) - q).length()
    };
    points.windows(2).map(off).fold(f64::MAX, f64::min)
}

/// The sharp edges a round of closed concave edges (`chain`) may run past: those of the faces it rests on that reach
/// under its ball. Each with the face past it and points along it.
fn sharp_edges_in_reach(shape: &Shape, chain: &[ChainEdge], ef: &[Vec<u32>], faces: &[Shape], r: f64, scale: f64) -> FResult<Vec<(usize, Vec<DVec3>)>> {
    let all = shape.edges();
    let supports: Vec<u32> = chain.iter().flat_map(|c| ef[c.index].iter().copied()).collect();
    let lines = chain.iter().map(|c| points_along(&c.shape)).collect::<FResult<Vec<_>>>()?;
    let boxes = chain.iter().map(|c| c.shape.bounding_box(false)).collect::<Result<Vec<_>, _>>()?;
    let in_reach = |e: &Shape| e.bounding_box(false).map_or(true, |b| boxes.iter().any(|c| (b.min - c.max).max(c.min - b.max).max(DVec3::ZERO).length() < 2.0 * r));
    // A face is never nearer than its surface: what that says of a plane or a cylinder, without a projection.
    let walls = supports.iter().map(|&f| Ok((f, faces[f as usize].face_surface()?))).collect::<FResult<BTreeMap<u32, k::Surface>>>()?;
    let at_least = |f: u32, c: DVec3| match walls.get(&f) {
        Some(k::Surface::Plane(p)) => (c - p.origin).dot(p.normal.normalize()).abs(),
        Some(k::Surface::Cylinder { origin, axis, radius, .. }) => ((c - *origin).cross(axis.normalize()).length() - radius).abs(),
        _ => 0.0,
    };
    // (A plane's normal is the same everywhere.)
    let planes = walls.iter().filter(|w| matches!(w.1, k::Surface::Plane(_)));
    let flat = planes.map(|(&f, _)| Ok((f, faces[f as usize].normal_at_uv(0.0, 0.0)?.normalize()))).collect::<FResult<BTreeMap<u32, DVec3>>>()?;
    // (A ball that just touches: the round ends at that point.)
    let just = r * (1.0 - 1e-6);
    // How near the ball resting on the face `on` at `q` comes to the face across the picked edge: its centre's distance, 0
    // where it misses that face past its end; none where it stays clear.
    let covered = |on: u32, q: DVec3| -> FResult<Option<f64>> {
        let beside: Vec<(f64, u32)> = chain.iter().zip(&lines).filter_map(|(c, l)| ef[c.index].iter().find(|&&f| f != on).filter(|_| ef[c.index].contains(&on)).map(|&f| (off_line(l, q), f))).collect();
        let nearest = beside.iter().fold(f64::MAX, |m, b| m.min(b.0));
        if nearest >= 4.0 * r {
            return Ok(None);
        }
        let up = match flat.get(&on) {
            Some(n) => *n,
            None => faces[on as usize].normal_at_point(q)?.normalize(),
        };
        let center = q + up * r;
        // (One face squarely across, out of the ball's reach, is enough: those beside it are missed past their ends.)
        let mut across: Vec<(f64, u32)> = beside.into_iter().filter(|b| b.0 < nearest + r).collect();
        across.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        let (mut clear, mut least, mut asked) = (false, f64::MAX, Vec::new());
        for (_, f) in across {
            if asked.contains(&f) || clear && at_least(f, center) > 1.06 * r {
                continue;
            }
            asked.push(f);
            let foot = faces[f as usize].project_point(center)?;
            let out = center - foot.point;
            least = least.min(out.length());
            if least < just {
                return Ok(Some(least));
            }
            let normal = match flat.get(&f) {
                Some(n) => *n,
                None => faces[f as usize].normal_at_uv(foot.u, foot.v)?.normalize(),
            };
            clear = clear || out.normalize().dot(normal) >= 0.99;
        }
        Ok(if clear { Some(least).filter(|d| *d < 1.05 * r) } else { Some(0.0) })
    };
    let mut far = Vec::new();
    for (e, fs) in ef.iter().enumerate() {
        let [a, b] = fs[..] else { continue };
        if chain.iter().any(|c| c.index == e) || supports.contains(&a) == supports.contains(&b) || !in_reach(&all[e]) {
            continue;
        }
        let (on, past) = if supports.contains(&a) { (a, b) } else { (b, a) };
        let points = points_along(&all[e])?;
        if !points.iter().any(|q| lines.iter().any(|l| off_line(l, *q) < 2.0 * r)) || super::cusp_blend::convexity(shape, faces, fs, &all[e], scale * 1e-5) != Some(true) {
            continue;
        }
        // Under the ball at a point, or so near it at some that it may be between two. As near all along (a groove as deep
        // as its foot's radius), the round ends on the edge or before it.
        let (mut under, mut close) = (false, Vec::new());
        for q in &points {
            match covered(on, *q)? {
                Some(d) if d < just => under = true,
                Some(d) => close.push(d),
                None => {}
            }
            if under {
                break;
            }
        }
        let alike = |c: &[f64]| c.len() == points.len() && c.iter().all(|d| (d - c[0]).abs() < 1e-6 * r);
        if under || !close.is_empty() && !alike(&close) {
            far.push((past as usize, points));
        }
    }
    Ok(far)
}

/// Which of `points` solid `t` holds, inside or within `tol` of its faces, as [`holds_point`] says of one.
fn holds_points(t: &Shape, points: &[DVec3], tol: f64) -> FResult<Vec<bool>> {
    let b = t.bounding_box(false)?;
    let near = |q: &DVec3| q.cmpge(b.min - tol).all() && q.cmple(b.max + tol).all();
    let asked: Vec<DVec3> = points.iter().copied().filter(near).collect();
    let mut off = if asked.is_empty() { Vec::new() } else { k::point_distances(&asked, t)? }.into_iter();
    points.iter().map(|q| Ok(near(q) && (off.next().is_some_and(|d| d <= tol) || t.classify_point(*q, tol)? == k::PointClass::Inside))).collect()
}

fn holds_point(t: &Shape, q: DVec3, tol: f64) -> bool {
    k::make_vertex(q).and_then(|v| k::distance(&v, t)).is_ok_and(|d| d.distance <= tol)
}

/// The round of closed concave edges that runs past a sharp edge of a face it rests on, Allow edge overflow on: as
/// Onshape's, the face past that edge, carried on in its own surface, trims the round (live overedge-1227: a boss's foot
/// 1 mm from a plate's side). `Ok(false)`, nothing done, where the round stays on its faces.
pub fn foot_overflow_blend(ev: &mut EvalCtx, bi: usize, edges: &[usize], r: f64) -> FResult<bool> {
    let body = ev.ctx.bodies[bi].clone();
    let shape = &body.shape;
    if shape.count(ShapeType::Solid) != 1 {
        return Ok(false);
    }
    let scale = shape.bounding_box(false)?.diagonal().max(1e-9);
    let tol = scale * 1e-7;
    let chain = chain_from(shape, edges, false, None)?;
    if !chain.iter().all(|c| chain.iter().filter(|o| (o.start - c.end).length() < tol).count() == 1) {
        return Ok(false);
    }
    let (ef, faces, all) = (shape.edge_faces()?, shape.faces(), shape.edges());
    let rounded: Vec<usize> = chain.iter().map(|c| c.index).collect();
    let concave = |e: usize| super::cusp_blend::convexity(shape, &faces, &ef[e], &all[e], scale * 1e-5) == Some(false);
    if rounded.iter().any(|&e| ef[e].len() != 2) || !rounded.iter().all(|&e| concave(e)) {
        return Ok(false);
    }
    let far = sharp_edges_in_reach(shape, &chain, &ef, &faces, r, scale)?;
    if far.is_empty() {
        return Ok(false);
    }
    let debug = std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some();
    if debug {
        eprintln!("foot overflow: ball tools for a loop of {} edges", chain.len());
    }
    let made = with_concave_balls(|| with_sides_on_faces(|| ball_tools(shape, &chain, &ef, &faces, ([r; 2], Section::Circular, false, false), scale, None)));
    let Ok((tools, conics, of)) = made else {
        keep_loop_tools(shape, &chain, &ef, &faces, r, made);
        return Ok(false);
    };
    let near = 1e-3 * r;
    let mut walls = Vec::new();
    let mut over: Vec<(usize, DVec3)> = Vec::new();
    for (f, points) in &far {
        let held = tools.iter().map(|t| holds_points(t, points, near)).collect::<FResult<Vec<_>>>()?;
        let inside: Vec<DVec3> = points.iter().enumerate().filter(|(i, _)| held.iter().any(|h| h[*i])).map(|(_, q)| *q).collect();
        if inside.is_empty() {
            continue;
        }
        let w = walls.len();
        over.extend(inside.iter().map(|q| (w, *q)));
        walls.push(match faces[*f].face_surface()? {
            k::Surface::BSpline { .. } => {
                let mut reach = inside.clone();
                for t in &tools {
                    for e in t.edges() {
                        let i = e.edge_info()?;
                        reach.extend((0..=16).filter_map(|j| e.point_at(i.first_param + (i.last_param - i.first_param) * j as f64 / 16.0).ok()).filter(|q| inside.iter().any(|p| (*q - *p).length() < 2.0 * r)));
                    }
                }
                k::extend_face_part_over(&faces[*f], &reach, r)?
            }
            _ => k::extend_face(&faces[*f], 4.0 * r)?,
        });
    }
    if walls.is_empty() {
        keep_loop_tools(shape, &chain, &ef, &faces, r, Ok((tools, conics, of)));
        return Ok(false);
    }
    // How far a piece's points reach out of a wall, at most (negative: into the part).
    let side = |p: &Shape, w: &Shape| -> f64 {
        let mut far = 0.0f64;
        for e in p.edges() {
            let Ok(i) = e.edge_info() else { continue };
            for j in 0..=8 {
                let Ok(q) = e.point_at(i.first_param + (i.last_param - i.first_param) * j as f64 / 8.0) else { continue };
                let Ok(d) = w.project_point(q).and_then(|pr| Ok((q - pr.point).dot(w.normal_at_point(q)?.normalize()))) else { continue };
                if d.abs() > far.abs() {
                    far = d;
                }
            }
        }
        far
    };
    let mut adds = Vec::new();
    let mut trimmed = vec![false; walls.len()];
    for tool in &tools {
        for piece in k::split(std::slice::from_ref(tool), &walls, &k::BooleanOptions::default())?.shape.solids() {
            let mut past = Vec::new();
            for (w, wall) in walls.iter().enumerate() {
                let points: Vec<DVec3> = over.iter().filter(|(o, _)| *o == w).map(|(_, q)| *q).collect();
                if side(&piece, wall) > 0.0 && holds_points(&piece, &points, near)?.contains(&true) {
                    past.push(w);
                }
            }
            let hangs = !past.is_empty();
            past.iter().for_each(|&w| trimmed[w] = true);
            let volume = piece.volume()?.abs();
            if debug {
                eprintln!("foot overflow: a piece of {:.6} mm3, {}", volume * 1e9, if hangs { "cut off" } else { "kept" });
            }
            if !hangs {
                adds.push(piece);
            }
        }
    }
    if adds.is_empty() {
        return Ok(false);
    }
    // (A round only some um past the edge: OCCT's split leaves it whole, a lip on the part (DIN 444's M36 eye bolt on a Mac).)
    let lip = |w: usize, wall: &Shape| {
        let beside = |q: &DVec3| over.iter().any(|(o, p)| *o == w && (*q - *p).length() < 2.0 * r);
        let out = |q: DVec3| wall.project_point(q).and_then(|pr| Ok((q - pr.point).dot(wall.normal_at_point(q)?.normalize()))).unwrap_or(0.0);
        let points = adds.iter().flat_map(|t| t.edges()).filter_map(|e| e.edge_info().ok().map(|i| (e, i)));
        points.flat_map(|(e, i)| (0..=128).filter_map(move |j| e.point_at(i.first_param + (i.last_param - i.first_param) * j as f64 / 128.0).ok())).filter(beside).map(out).fold(0.0, f64::max)
    };
    for (w, wall) in walls.iter().enumerate().filter(|(w, _)| !trimmed[*w]) {
        let lip = lip(w, wall);
        if debug {
            eprintln!("foot overflow: no piece past wall {w} to cut off, the round {:.3} um past it", lip * 1e6);
        }
        if lip > scale * 1e-6 {
            return Ok(false);
        }
    }
    let rims = rounded.iter().map(|&e| shape.sub_shape(ShapeType::Edge, e)).collect::<Result<Vec<_>, _>>()?;
    let res = k::blend_direct_adding(shape, &adds, &rims)?;
    if res.shape.count(ShapeType::Solid) != 1 || left_sharp(shape, &res.shape, &rims) {
        return Err(fail("a foot's round past an edge was lost"));
    }
    let names = ev.name_result(&[&body.shape_names()], &res.history, &res.shape, &BTreeMap::new(), Some(&|n: &Name| Role::Blend(n.clone())));
    let un = k::unify_same_domain(&res.shape)?;
    let mut names = ev.name_result(&[&crate::regen::eval::names_for(&res.shape, names)], &un.history, &un.shape, &BTreeMap::new(), None);
    let mut shape = un.shape;
    // The face past the edge and the piece it was carried on by, on two surfaces so far.
    walls.retain(|w| matches!(w.face_surface(), Ok(k::Surface::BSpline { .. })));
    if !walls.is_empty() {
        let merged = k::merge_on_surfaces(&shape, &walls, tol)?;
        if !merged.shape.is_same(&shape) {
            names = ev.name_result(&[&crate::regen::eval::names_for(&shape, names)], &merged.history, &merged.shape, &BTreeMap::new(), None);
            shape = merged.shape;
        }
    }
    if !shape.is_valid() || shape.count(ShapeType::Solid) != 1 {
        return Err(fail("a foot's round past an edge isn't one valid solid"));
    }
    ev.replace_body(bi, shape, names);
    Ok(true)
}

/// The parameter of the point of `edge` nearest `q`, by Newton's method from `t`.
fn nearest_along(edge: &Shape, (first, last): (f64, f64), closed: bool, mut t: f64, q: DVec3) -> FResult<f64> {
    let span = last - first;
    let h = span * 1e-4;
    let within = |t: f64| if closed { first + (t - first).rem_euclid(span) } else { t.clamp(first, last) };
    for _ in 0..60 {
        let (a, b) = (within(t).min(last - h), within(t));
        let along = (edge.point_at(a + h)? - edge.point_at(a)?) / h;
        let tangent = edge.tangent_at(b)?.normalize();
        let next = within(b + (q - edge.point_at(b)?).dot(tangent) / along.dot(tangent));
        let step = (next - b).abs();
        t = next;
        if step < span * 1e-13 || closed && span - step < span * 1e-13 {
            return Ok(t);
        }
    }
    Err(fail("no nearest point on an edge"))
}

/// A stretch of a closed edge, as fractions of its length (the end past 1 where it runs over the edge's start), and the
/// side and edge its balls roll over, if any.
struct Stretch {
    from: f64,
    to: f64,
    over: Option<(usize, Support, usize)>,
}

/// The round of one closed concave edge whose ball would rest past a sharp edge of a face it touches, Allow edge overflow
/// off: there live's ball rolls over that edge, a second round face, and the face past it stays as it is (overedge-1227: a
/// boss's foot 1 mm from a plate's side, a loft's foot under a cut's rim). `Ok(false)`, nothing done, where no ball gets there.
pub fn foot_over_edge_blend(ev: &mut EvalCtx, bi: usize, edges: &[usize], r: f64) -> FResult<bool> {
    const STATIONS: usize = 64;
    let body = ev.ctx.bodies[bi].clone();
    let shape = &body.shape;
    let [picked] = edges else { return Ok(false) };
    if shape.count(ShapeType::Solid) != 1 {
        return Ok(false);
    }
    let scale = shape.bounding_box(false)?.diagonal().max(1e-9);
    let chain = chain_from(shape, edges, false, None)?;
    let [c] = &chain[..] else { return Ok(false) };
    if (c.start - c.end).length() > scale * 1e-7 {
        return Ok(false);
    }
    let (ef, faces, all) = (shape.edge_faces()?, shape.faces(), shape.edges());
    let [f0, f1] = ef[*picked][..] else { return Ok(false) };
    let turned = |e: usize| super::cusp_blend::convexity(shape, &faces, &ef[e], &all[e], scale * 1e-5);
    if f0 == f1 || turned(*picked) != Some(false) || sharp_edges_in_reach(shape, &chain, &ef, &faces, r, scale)?.is_empty() {
        return Ok(false);
    }
    let on = [f0 as usize, f1 as usize];
    let edge = with_concave_balls(|| ball_edge(c, on, [&faces[on[0]], &faces[on[1]]], scale))?;
    let sup = [edge.sup[0].natural(), edge.sup[1].natural()];
    let info = c.shape.edge_info()?;
    let span = info.last_param - info.first_param;
    let lengths = lengths_along(&c.shape, info.first_param, info.last_param)?;
    let at = |f: f64| -> FResult<(DVec3, DVec3)> {
        let t = info.first_param + span * at_length(&lengths, f.rem_euclid(1.0));
        Ok((c.shape.point_at(t)?, c.shape.tangent_at(t)?.normalize()))
    };
    type Touch = (DVec3, [DVec3; 2]);
    let plain = |f: f64| -> FResult<Touch> {
        let (p, d) = at(f)?;
        let own = [sup[0].fresh(), sup[1].fresh()];
        let out = own[0].foot(p)?.1 + own[1].foot(p)?.1;
        rolling_ball(p, d, &own, [r; 2], p + out.normalize_or(edge.inward) * r)
    };
    // The side whose contact lies past its face, if any (0 or 1); both: not this round.
    let past = |t: &Touch| -> FResult<Option<usize>> {
        match (faces[on[0]].contains_point(t.1[0], scale * 1e-9)?, faces[on[1]].contains_point(t.1[1], scale * 1e-9)?) {
            (true, true) => Ok(None),
            (false, true) => Ok(Some(0)),
            (true, false) => Ok(Some(1)),
            (false, false) => Err(fail("a ball past both its faces")),
        }
    };
    let balls = (0..STATIONS).map(|i| plain(i as f64 / STATIONS as f64)).collect::<FResult<Vec<_>>>()?;
    let sides = balls.iter().map(past).collect::<FResult<Vec<_>>>()?;
    // Where the contacts cross the faces' edges.
    let mut crossings = Vec::new();
    for i in 0..STATIONS {
        let (was, is) = (sides[i], sides[(i + 1) % STATIONS]);
        if was == is {
            continue;
        }
        if was.is_some() && is.is_some() {
            return Err(fail("a ball going from one face's edge to the other's"));
        }
        let (mut lo, mut hi) = (i as f64 / STATIONS as f64, (i + 1) as f64 / STATIONS as f64);
        while hi - lo > 1e-13 {
            let mid = 0.5 * (lo + hi);
            if past(&plain(mid)?)? == was { lo = mid } else { hi = mid }
        }
        // (The last ball on the faces.)
        crossings.push((if was.is_none() { lo } else { hi }, is));
    }
    if crossings.is_empty() {
        return if sides[0].is_none() { Ok(false) } else { Err(fail("a ball past its face all round")) };
    }
    let mut stretches = Vec::new();
    for (i, &(from, side)) in crossings.iter().enumerate() {
        let to = crossings.get(i + 1).map_or(crossings[0].0 + 1.0, |c| c.0);
        let over = match side {
            None => None,
            Some(j) => {
                let touch = plain(0.5 * (from + to))?.1[j];
                let v = k::make_vertex(touch)?;
                let mut nearest: Option<(f64, usize, DVec3)> = None;
                for e in (0..all.len()).filter(|&e| e != *picked && ef[e].contains(&(on[j] as u32))) {
                    let d = k::distance(&v, &all[e])?;
                    if nearest.is_none_or(|n| d.distance < n.0) {
                        nearest = Some((d.distance, e, d.point_b));
                    }
                }
                let Some((_, e, q)) = nearest.filter(|n| turned(n.1) == Some(true)) else { return Ok(false) };
                let Some(&next) = ef[e].iter().find(|&&f| f as usize != on[j]) else { return Ok(false) };
                let i = all[e].edge_info()?;
                let range = (i.first_param, i.last_param);
                let closed = (all[e].point_at(range.0)? - all[e].point_at(range.1)?).length() < scale * 1e-9;
                let mut t = (range.0, f64::MAX);
                for k in 0..=256 {
                    let u = range.0 + (range.1 - range.0) * k as f64 / 256.0;
                    let d = (all[e].point_at(u)? - q).length();
                    if d < t.1 {
                        t = (u, d);
                    }
                }
                Some((j, Support::Rim { edge: all[e].clone(), range, closed, t: t.0 }, next as usize))
            }
        };
        stretches.push(Stretch { from, to, over });
    }
    let start = |s: &Support| match s {
        Support::Rim { range, closed: false, t, .. } => *t > range.0 && *t < range.1,
        _ => true,
    };
    // The ball at `f` of a stretch over an edge, the last one's centre `guess`: on the other face and the edge, clear of the
    // face past it.
    let over_edge = |f: f64, guess: DVec3, (j, rim, next): &(usize, Support, usize)| -> FResult<(Touch, Support)> {
        let (p, d) = at(f)?;
        let Support::Rim { edge, range, closed, t } = rim else { return Err(fail("not an edge")) };
        let t = nearest_along(edge, *range, *closed, *t, guess)?;
        let rim = Support::Rim { edge: edge.clone(), range: *range, closed: *closed, t };
        let own = if *j == 0 { [rim.clone(), sup[1].fresh()] } else { [sup[0].fresh(), rim.clone()] };
        let ball = rolling_ball(p, d, &own, [r; 2], guess)?;
        let clear = faces[*next].project_point(ball.0)?.distance > r * (1.0 - 1e-6);
        if !clear || !start(&rim) || !faces[on[1 - j]].contains_point(ball.1[1 - j], scale * 1e-7)? {
            return Err(fail("a ball over an edge that touches the face past it"));
        }
        Ok((ball, rim))
    };
    let turning = |s: &Stretch| -> FResult<usize> {
        let dirs = (0..=32).map(|i| Ok(at(s.from + (s.to - s.from) * i as f64 / 32.0)?.1)).collect::<FResult<Vec<_>>>()?;
        let turn: f64 = dirs.windows(2).map(|w| w[0].dot(w[1]).clamp(-1.0, 1.0).acos()).sum();
        Ok(((turn / 0.1).ceil() as usize).clamp(8, 240))
    };
    // A circle between faces of revolution about its axis: the round's own part of it exactly.
    let about = match info.curve {
        k::Curve::Circle { center, axis, .. } => Some((center, axis.normalize())),
        _ => None,
    };
    let tool = |s: &Stretch, fine: usize| -> FResult<Shape> {
        let section = |t: &Touch| ball_section(t.0, t.1, &sup, [r; 2], Section::Circular);
        let first = plain(s.from)?;
        if let (None, Some((o, a))) = (&s.over, about) {
            let half = plain(0.5 * (s.from + s.to))?;
            let turned = |q: DVec3| o + glam::DQuat::from_axis_angle(a, 0.5 * (s.to - s.from) * span) * (q - o);
            if (0..2).all(|i| (turned(first.1[i]) - half.1[i]).length() < scale * 1e-9) {
                return Ok(k::revolve(&k::make_face_from_wire(&section(&first)?.0, true)?, o, a, (s.to - s.from) * span)?.shape);
            }
        }
        let n = turning(s)? * fine;
        let (mut sections, mut starts, mut guess) = (Vec::new(), Vec::new(), first.0);
        let mut over = s.over.clone();
        for i in 0..=n {
            let f = s.from + (s.to - s.from) * i as f64 / n as f64;
            let ball = match &mut over {
                Some(o) if i > 0 && i < n => {
                    let (ball, rim) = over_edge(f, guess, o)?;
                    o.1 = rim;
                    ball
                }
                _ => plain(f)?,
            };
            guess = ball.0;
            let (wire, start) = section(&ball)?;
            sections.push(wire);
            starts.push(start);
        }
        Ok(k::loft_tool(&sections, false, &starts, false)?.shape)
    };
    let rims = vec![c.shape.clone(); stretches.len()];
    let mut last = fail("a foot's round over an edge");
    // (A free-form foot's tool strays off its faces between sections as far apart as a cylinder's may be.)
    for fine in [2, 4] {
        let made = stretches.iter().map(|s| tool(s, fine)).collect::<FResult<Vec<_>>>()?;
        match k::blend_direct_adding(shape, &made, &rims) {
            Ok(res) if res.shape.count(ShapeType::Solid) == 1 && res.shape.is_valid() && !left_sharp(shape, &res.shape, &rims) => {
                let names = ev.name_result(&[&body.shape_names()], &res.history, &res.shape, &BTreeMap::new(), Some(&|n: &Name| Role::Blend(n.clone())));
                ev.replace_body(bi, res.shape, names);
                return Ok(true);
            }
            Ok(_) => {}
            Err(e) => last = e.into(),
        }
        if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
            eprintln!("foot over an edge: {} stretches, {fine} times the sections: {}", stretches.len(), last.message);
        }
    }
    Err(last)
}

/// Whether an edge of `shape` still runs through the middle of one of `edges`, rounded in it from `before`. (As many as
/// before: a composite's other part has its own edge there where the two touch.)
pub(super) fn left_sharp(before: &Shape, shape: &Shape, edges: &[Shape]) -> bool {
    const TOL: f64 = 1e-8;
    let middle = |e: &Shape| e.edge_info().ok().and_then(|i| e.point_at(0.5 * (i.first_param + i.last_param)).ok());
    let middles: Vec<DVec3> = edges.iter().filter_map(middle).collect();
    let through = |s: &Shape| -> Vec<usize> {
        let mut n = vec![0; middles.len()];
        for e in s.edges() {
            let Ok(b) = e.bounding_box(false) else { continue };
            for (p, n) in middles.iter().zip(&mut n) {
                if p.cmpge(b.min - TOL).all() && p.cmple(b.max + TOL).all() && k::point_distances(&[*p], &e).is_ok_and(|d| d[0] < TOL) {
                    *n += 1;
                }
            }
        }
        n
    };
    let left = through(shape);
    left.iter().any(|n| *n > 0) && left.iter().zip(through(before)).any(|(n, had)| *n > 0 && *n >= had)
}

/// A round's faces split across at each end of a tangent seam on one of its rails (its support changing there), as
/// Parasolid's blends, a face for each pair of faces they roll on (c2-surf-workshop-britatap's Fillet 1: the round in
/// three, two 134.7 mm² ends past face 4's seams with faces 7 and 8): the round's section by the plane across the rail.
fn split_at_support_seams(shape: &Shape, names: &[Arc<TopoName>], feature: crate::reference::FeatureId, scale: f64) -> FResult<Option<(k::OpResult, Vec<Shape>, Shape)>> {
    let blend = |f: u32| own_blend_face(names, f, feature);
    let (faces, edges, vertices) = (shape.faces(), shape.edges(), shape.vertices());
    let (ef, ve) = (shape.edge_faces()?, shape.vertex_edges()?);
    let tol = scale * 1e-6;
    let (mut cuts, mut rounds): (Vec<Shape>, Vec<u32>) = (Vec::new(), Vec::new());
    for (vi, es) in ve.iter().enumerate() {
        let es: Vec<usize> = es.iter().map(|&e| e as usize).collect();
        let rails: Vec<usize> = es.iter().copied().filter(|&e| ef[e].iter().any(|&f| blend(f))).collect();
        let (3, &[a, b]) = (es.len(), rails.as_slice()) else { continue };
        let Some(&seam) = es.iter().find(|e| !rails.contains(e)) else { continue };
        let shared: Vec<u32> = ef[a].iter().copied().filter(|f| ef[b].contains(f) && blend(*f)).collect();
        let (&[x, y], &[round]) = (ef[seam].as_slice(), shared.as_slice()) else { continue };
        let p = vertices[vi].vertex_point()?;
        let (nx, ny) = (faces[x as usize].normal_at_point(p)?.normalize(), faces[y as usize].normal_at_point(p)?.normalize());
        if blend(x) || blend(y) || nx.dot(ny).abs() < 2f64.to_radians().cos() {
            continue;
        }
        // (A spline's round that ran straight on: the next side cuts it from there, no rail.)
        let rail = |e: usize| {
            let on = |f: u32, q: DVec3| faces[f as usize].normal_at_point(q).ok().and_then(|n| n.try_normalize());
            let mid = edges[e].edge_info().and_then(|i| edges[e].point_at((i.first_param + i.last_param) * 0.5));
            !matches!((ef[e].as_slice(), mid), (&[f, g], Ok(q)) if on(f, q).zip(on(g, q)).is_some_and(|(m, n)| m.dot(n).abs() < 5f64.to_radians().cos()))
        };
        if !rail(a) || !rail(b) {
            continue;
        }
        let info = edges[a].edge_info()?;
        let at = if (edges[a].point_at(info.first_param)? - p).length() < (edges[a].point_at(info.last_param)? - p).length() { info.first_param } else { info.last_param };
        let normal = edges[a].tangent_at(at)?.normalize();
        let plane = k::Plane { origin: p, x_dir: normal.any_orthonormal_vector(), normal };
        let cut = k::split_by_plane(&faces[round as usize], &plane)?.shape;
        let in_plane = |q: DVec3| (q - p).dot(normal).abs() < tol;
        let across = cut.edges().into_iter().find(|e| {
            let ends: Vec<DVec3> = e.vertices().iter().filter_map(|v| v.vertex_point().ok()).collect();
            ends.len() == 2 && ends.iter().all(|q| in_plane(*q)) && ends.iter().any(|q| (*q - p).length() < tol)
        });
        if let Some(e) = across {
            rounds.push(round);
            cuts.push(e);
        }
    }
    if cuts.is_empty() {
        return Ok(None);
    }
    // (Where a cut misses the shape's faces, the round as it is.)
    let Ok(res) = k::split_on(shape, &cuts, tol) else { return Ok(None) };
    Ok(Some((res, cuts, faces[rounds[0] as usize].clone())))
}

/// Whether face `f` is one of `feature`'s blend faces (or a piece split off one).
fn own_blend_face(names: &[Arc<TopoName>], f: u32, feature: crate::reference::FeatureId) -> bool {
    let Some(mut n) = names.get(f as usize).map(|n| &**n) else { return false };
    while let TopoName::Split { parent, .. } = n {
        n = parent;
    }
    matches!(n, TopoName::Face { feature: g, role: Role::Blend(_) } if *g == feature)
}

/// A face a rolling ball touches; a plane or cylinder extended past the face's boundary (a ball running on past a
/// chain's free end).
#[derive(Clone)]
enum Support {
    Plane { o: DVec3, n: DVec3 },
    Cylinder { o: DVec3, a: DVec3, r: f64, s: f64 },
    /// A cone carried on past its face: its radius `r` at `o`, `slope` (sine and cosine of the half angle).
    Cone { o: DVec3, a: DVec3, r: f64, slope: (f64, f64), s: f64 },
    /// A torus at a concave edge, whole: a ball run on past where a boss's round ends touches it still, where the face's
    /// nearest point stays on its boundary (c2-impeller-loft's #43).
    /// `rims`: the sharp convex circles that end it, where a round holds on (Allow edge overflow off).
    Torus { o: DVec3, a: DVec3, big: f64, r: f64, s: f64, rims: Vec<TorusRim> },
    /// A sharp edge the ball rolls on along, a circle: tangent to nothing there, a radius off its nearest point.
    Circle { o: DVec3, a: DVec3, r: f64 },
    /// Any such edge: its nearest point by Newton's method from the parameter `t`.
    Rim { edge: Shape, range: (f64, f64), closed: bool, t: f64 },
    /// Any other face: each foot by Newton's method on it from the last one where that lands inside it (c2-hunting-
    /// knife's Fillet 8 on the revolved ring: 1100 projections, 57 ms), else its projection.
    Face(Shape, f64, std::sync::Arc<std::sync::Mutex<Option<glam::DVec2>>>),
    /// A B-spline face by its own surface: each foot by Newton's method from the last one (the ball's centres move
    /// little from section to section; a bridge projection each took ~0.4 ms on c2-hunting-knife's lofted handle, 3772
    /// of them in Fillet 8), the first one the face's projection. `s`: the inward side of the surface's du x dv.
    /// `natural`: past the surface's edge its end spans carried on (live's crease of impeller F29 ends on face 30 there),
    /// else each foot stops at the edge.
    Nurbs { face: Shape, n: std::sync::Arc<k::NurbsSurface>, s: f64, natural: bool, last: std::sync::Arc<std::sync::Mutex<Option<glam::DVec2>>> },
    /// A face swept along `d`, the same all along it: each foot that of the point moved along `d` to `at` (a point on the
    /// face), moved back; so past where the face is cut off too (c2-impeller-loft's rib side, cut by the channel's offset
    /// face where Fillet 3's lips end).
    /// `own`: moved to its own foot's place along `d` instead (where the face narrows, `at` lies past it).
    Extruded { face: Shape, d: DVec3, at: DVec3, s: f64, own: bool, last: std::sync::Arc<std::sync::Mutex<Option<glam::DVec2>>> },
}

/// A circle about a torus's axis that ends a face on it: its place round the tube, the side of it (as an angle's sign) the
/// face is on, and the face past it.
#[derive(Clone)]
struct TorusRim {
    at: f64,
    side: f64,
    past: usize,
    o: DVec3,
    r: f64,
}

/// Where `q` lies round the tube of a torus about `o`, `a`: 0 outermost, a quarter turn toward `a`.
fn round_the_tube(q: DVec3, o: DVec3, a: DVec3, big: f64) -> f64 {
    let v = q - o;
    let up = v.dot(a);
    up.atan2((v - a * up).length() - big)
}

/// The angle `x` within half a turn of 0.
fn half_turn(x: f64) -> f64 {
    use std::f64::consts::PI;
    (x + PI).rem_euclid(2.0 * PI) - PI
}

impl Support {
    /// `inward`: the normal into the material at `p` on the face.
    fn of(face: &Shape, p: DVec3, inward: DVec3) -> FResult<Support> {
        Ok(match face.face_surface()? {
            k::Surface::Plane(pl) => {
                let n = pl.unit_normal();
                Support::Plane { o: pl.origin, n: if n.dot(inward) < 0.0 { -n } else { n } }
            }
            k::Surface::Cylinder { origin, axis, radius, .. } => {
                let a = axis.normalize();
                let v = p - origin;
                let s = if (v - a * v.dot(a)).dot(inward) < 0.0 { -1.0 } else { 1.0 };
                Support::Cylinder { o: origin, a, r: radius, s }
            }
            k::Surface::BSpline { .. } => match face.face_nurbs()? {
                Some(n) => {
                    let pr = face.project_point(p)?;
                    let [_, su, sv] = n.d1(pr.u, pr.v);
                    let s = if su.cross(sv).dot(inward) < 0.0 { -1.0 } else { 1.0 };
                    Support::Nurbs { face: face.clone(), n: std::sync::Arc::new(n), s, natural: false, last: std::sync::Arc::new(std::sync::Mutex::new(Some(glam::DVec2::new(pr.u, pr.v)))) }
                }
                None => Support::Face(face.clone(), if face.normal_at_point(p)?.dot(inward) < 0.0 { -1.0 } else { 1.0 }, Default::default()),
            },
            k::Surface::Extrusion { direction } if direction.length() > 0.0 => {
                let s = if face.normal_at_point(p)?.dot(inward) < 0.0 { -1.0 } else { 1.0 };
                Support::Extruded { face: face.clone(), d: direction.normalize(), at: p, s, own: true, last: Default::default() }
            }
            _ => Support::Face(face.clone(), if face.normal_at_point(p)?.dot(inward) < 0.0 { -1.0 } else { 1.0 }, Default::default()),
        })
    }

    /// The cone `face` lies on, carried on; `inward` as [`Support::of`]'s.
    fn whole_cone(face: &Shape, p: DVec3, inward: DVec3) -> Option<Support> {
        let Ok(k::Surface::Cone { origin, axis, ref_radius, half_angle, .. }) = face.face_surface() else { return None };
        let whole = |s: f64| Support::Cone { o: origin, a: axis.normalize(), r: ref_radius, slope: half_angle.sin_cos(), s };
        Some(whole(if whole(1.0).foot(p).ok()?.1.dot(inward) < 0.0 { -1.0 } else { 1.0 }))
    }

    /// [`Support::of`] at a concave edge.
    fn of_concave(face: &Shape, p: DVec3, inward: DVec3) -> FResult<Support> {
        let k::Surface::Torus { center, axis, major_radius, minor_radius } = face.face_surface()? else {
            return Support::of(face, p, inward);
        };
        let whole = Support::Torus { o: center, a: axis.normalize(), big: major_radius, r: minor_radius.abs(), s: 1.0, rims: Vec::new() };
        let (_, n) = whole.foot(p)?;
        Ok(match whole {
            Support::Torus { o, a, big, r, rims, .. } if n.dot(inward) < 0.0 => Support::Torus { o, a, big, r, s: -1.0, rims },
            whole => whole,
        })
    }

    /// A copy with its own last foot (a support another thread's balls use too).
    fn forked(&self) -> Support {
        let own = |last: &std::sync::Arc<std::sync::Mutex<Option<glam::DVec2>>>| std::sync::Arc::new(std::sync::Mutex::new(*last.lock().unwrap_or_else(|e| e.into_inner())));
        match self {
            Support::Face(f, s, last) => Support::Face(f.clone(), *s, own(last)),
            Support::Nurbs { face, n, s, natural, last } => Support::Nurbs { face: face.clone(), n: n.clone(), s: *s, natural: *natural, last: own(last) },
            Support::Extruded { face, d, at, s, own: by_own, last } => Support::Extruded { face: face.clone(), d: *d, at: *at, s: *s, own: *by_own, last: own(last) },
            other => other.clone(),
        }
    }

    /// Its foot from the face's projection rather than from its last foot (Newton's method from a foot on another part
    /// of the face can land there again: c2-impeller-loft's transition face, half of a surface round the tube's top).
    fn fresh_foot(&self, q: DVec3) -> FResult<(DVec3, DVec3)> {
        self.fresh().foot(q)
    }

    /// A copy with no last foot: its first foot the face's projection (a last foot elsewhere on a curved face can lead
    /// Newton's method to another foot: c2-surf-workshop-pipe's Fillet 2, 4.5 mm off across the pipe).
    fn fresh(&self) -> Support {
        match self {
            Support::Face(f, s, _) => Support::Face(f.clone(), *s, Default::default()),
            Support::Nurbs { face, n, s, natural, .. } => Support::Nurbs { face: face.clone(), n: n.clone(), s: *s, natural: *natural, last: Default::default() },
            Support::Extruded { face, d, at, s, own, .. } => Support::Extruded { face: face.clone(), d: *d, at: *at, s: *s, own: *own, last: Default::default() },
            other => other.clone(),
        }
    }

    /// A copy whose B-spline surface carries on past its edges.
    fn natural(&self) -> Support {
        match self.forked() {
            Support::Nurbs { face, n, s, last, .. } => Support::Nurbs { face, n, s, natural: true, last },
            other => other,
        }
    }

    /// Whether the ball centred at `centre` touches it off its face: a free-form face's foot on its surface carried on
    /// past the face's edges, another face's nearest point on its edge, not square under the centre.
    fn off_face(&self, centre: DVec3) -> bool {
        match self {
            Support::Face(..) => self.foot(centre).is_ok_and(|(x, n)| (centre - x).normalize_or_zero().dot(n).abs() < 1.0 - 1e-10),
            Support::Nurbs { face, last, natural, .. } => {
                // (Or its foot held on the face's boundary, not square under the centre: c2-impeller-loft's transition
                // face where the ball's plane leans back over the tube beside it.)
                let square = *natural || self.foot(centre).is_ok_and(|(x, n)| (centre - x).normalize_or_zero().dot(n).abs() >= 1.0 - 1e-8);
                let uv = *last.lock().unwrap_or_else(|e| e.into_inner());
                !square || uv.is_some_and(|uv| face.contains_uv(uv.x, uv.y, 0.0).is_ok_and(|inside| !inside))
            }
            Support::Torus { o, a, big, rims, .. } => {
                let at = round_the_tube(centre, *o, *a, *big);
                rims.iter().any(|m| half_turn(at - m.at) * m.side < 0.0)
            }
            _ => false,
        }
    }

    /// The point nearest `q` and the unit normal into the material there.
    fn foot(&self, q: DVec3) -> FResult<(DVec3, DVec3)> {
        self.foot_by(q, true)
    }

    fn last_foot(&self) -> Option<glam::DVec2> {
        match self {
            Support::Nurbs { last, .. } => *last.lock().unwrap_or_else(|e| e.into_inner()),
            _ => None,
        }
    }

    fn set_last_foot(&self, uv: Option<glam::DVec2>) {
        if let Support::Nurbs { last, .. } = self {
            *last.lock().unwrap_or_else(|e| e.into_inner()) = uv;
        }
    }

    /// `held`: a free-form face's foot looked for near its last one where Newton's method goes far from it.
    fn foot_by(&self, q: DVec3, held: bool) -> FResult<(DVec3, DVec3)> {
        Ok(match self {
            Support::Plane { o, n } => (q - *n * (q - *o).dot(*n), *n),
            Support::Cylinder { o, a, r, s } => {
                let v = q - *o;
                let along = *a * v.dot(*a);
                let radial = (v - along).normalize_or_zero();
                if radial == DVec3::ZERO {
                    return Err(fail("a ball centred on a cylinder's axis"));
                }
                (*o + along + radial * *r, radial * *s)
            }
            Support::Cone { o, a, r, slope: (sin, cos), s } => {
                let v = q - *o;
                let up = v.dot(*a);
                let radial = (v - *a * up).normalize_or_zero();
                let n = radial * *cos - *a * *sin;
                let foot = q - n * ((v.dot(radial) - r) * cos - up * sin);
                if radial == DVec3::ZERO || (foot - *o).dot(radial) <= 0.0 {
                    return Err(fail("a ball past a cone's tip"));
                }
                (foot, n * *s)
            }
            Support::Circle { o, a, r } => {
                let v = q - *o;
                let foot = *o + (v - *a * v.dot(*a)).normalize_or_zero() * *r;
                (foot, (q - foot).normalize_or_zero())
            }
            Support::Rim { edge, range, closed, t } => {
                let foot = edge.point_at(nearest_along(edge, *range, *closed, *t, q)?)?;
                (foot, (q - foot).normalize_or_zero())
            }
            Support::Torus { o, a, big, r, s, .. } => {
                let v = q - *o;
                let ring = *o + (v - *a * v.dot(*a)).normalize_or_zero() * *big;
                let out = (q - ring).normalize_or_zero();
                if out == DVec3::ZERO {
                    return Err(fail("a ball centred on a torus's middle"));
                }
                (ring + out * *r, out * *s)
            }
            Support::Face(f, s, last) => {
                let seed = *last.lock().unwrap_or_else(|e| e.into_inner());
                let pr = match seed {
                    Some(uv) => f.project_point_near(q, uv)?,
                    None => f.project_point(q)?,
                };
                *last.lock().unwrap_or_else(|e| e.into_inner()) = Some(glam::DVec2::new(pr.u, pr.v));
                (pr.point, f.normal_at_uv(pr.u, pr.v)?.normalize() * *s)
            }
            Support::Extruded { face, d, at, s, own, last } => {
                let seed = *last.lock().unwrap_or_else(|e| e.into_inner());
                // (The foot on the surface, past the face's boundary too: the face's own projection where the foot
                // fell off it took 0.3 ms, 9 in 10 of c2-surf-workshop-knifehandle's Fillet 3 feet.)
                let project = |x: DVec3| match seed {
                    Some(uv) => face.surface_foot_near(x, uv).transpose().unwrap_or_else(|| face.project_point(x)),
                    None => face.project_point(x),
                };
                // (Moved along d to where its own foot on the face lies: the face's point at the edge's middle put it
                // past the face where that narrows, c2-surf-workshop-knifehandle's top toward the tip in Fillet 2.)
                let reference = if *own { project(q).map_or(*at, |pr| pr.point) } else { *at };
                let shift = *d * (q - reference).dot(*d);
                let pr = project(q - shift)?;
                *last.lock().unwrap_or_else(|e| e.into_inner()) = Some(glam::DVec2::new(pr.u, pr.v));
                (pr.point + shift, face.normal_at_uv(pr.u, pr.v)?.normalize() * *s)
            }
            Support::Nurbs { face, n, s, natural, last } => {
                let seed = *last.lock().unwrap_or_else(|e| e.into_inner());
                let uv = match seed {
                    // (A Newton step that lands farther than it started went over the surface's far side: c2-impeller-
                    // loft's transition face, half of a surface round the tube's top, its foot thrown to the other half.)
                    Some(seed) => match n.param_of(q, Some(seed)) {
                        (uv, d) if held && d > (n.at(seed.x, seed.y) - q).length() * (1.0 + 1e-9) => {
                            let near = n.param_near(q, seed, 2.0);
                            if near.1 < d { near.0 } else { uv }
                        }
                        (uv, _) => uv,
                    },
                    None => {
                        let pr = face.project_point(q)?;
                        glam::DVec2::new(pr.u, pr.v)
                    }
                };
                let uv = if *natural { natural_foot(n, q, uv) } else { uv };
                *last.lock().unwrap_or_else(|e| e.into_inner()) = Some(uv);
                let [p, su, sv] = n.d1(uv.x, uv.y);
                (p, su.cross(sv).normalize() * *s)
            }
        })
    }
}

/// The foot of `q` on the surface carried on past its edges (each end span's polynomial), by Newton's method from `uv`.
fn natural_foot(n: &k::NurbsSurface, q: DVec3, mut uv: glam::DVec2) -> glam::DVec2 {
    for _ in 0..40 {
        let [s, su, sv, suu, suv, svv] = n.derivs(uv.x, uv.y);
        let r = s - q;
        let (f, g) = (r.dot(su), r.dot(sv));
        let (a, b, d) = (su.length_squared() + r.dot(suu), su.dot(sv) + r.dot(suv), sv.length_squared() + r.dot(svv));
        let det = a * d - b * b;
        if det.abs() < 1e-300 {
            break;
        }
        let step = glam::DVec2::new((d * f - b * g) / det, (a * g - b * f) / det);
        uv -= step;
        if step.abs().max_element() <= 1e-15 * (1.0 + uv.abs().max_element()) {
            break;
        }
    }
    uv
}

/// The point `far` on from `at` along `way` on the curve two supports cross in, and the curve's direction there.
fn crossing_ahead(sup: &[Support; 2], at: DVec3, way: DVec3, far: f64) -> FResult<(DVec3, DVec3)> {
    let ahead = at + way * far;
    let mut p = ahead;
    for _ in 0..40 {
        let ((f0, n0), (f1, n1)) = (sup[0].foot(p)?, sup[1].foot(p)?);
        let m = glam::DMat3::from_cols(n0, n1, way).transpose();
        if m.determinant().abs() < 1e-9 {
            return Err(fail("the faces at the edge are tangent"));
        }
        let step = m.inverse() * DVec3::new((f0 - p).dot(n0), (f1 - p).dot(n1), (ahead - p).dot(way));
        p += step;
        if step.length() < far * 1e-13 {
            break;
        }
    }
    let t = sup[0].foot(p)?.1.cross(sup[1].foot(p)?.1).normalize();
    Ok((p, if t.dot(way) < 0.0 { -t } else { t }))
}

/// The ball inside the material touching both supports, `rad` off each (a sphere but for an asymmetric round), its
/// centre in the plane through `origin` across `normal`: its centre and contacts.
fn rolling_ball(origin: DVec3, normal: DVec3, sup: &[Support; 2], rad: Radii, guess: DVec3) -> FResult<(DVec3, [DVec3; 2])> {
    let from = [sup[0].last_foot(), sup[1].last_foot()];
    rolling_ball_by(origin, normal, sup, rad, guess, true).or_else(|_| {
        // (Steps held near can go to and fro on a strongly bent face: c2-surf-workshop-pipe's Fillet 2.)
        sup[0].set_last_foot(from[0]);
        sup[1].set_last_foot(from[1]);
        rolling_ball_by(origin, normal, sup, rad, guess, false)
    })
}

/// A ball and its contacts, and its supports' last feet.
type BallAndFeet = ((DVec3, [DVec3; 2]), [Option<glam::DVec2>; 2]);

/// The ball found from the edge itself at `p`, whatever ball came before: guessed `inward`'s length off it between the
/// supports' normals there.
fn ball_at_edge(p: DVec3, t: DVec3, sup: &[Support; 2], rad: Radii, inward: DVec3) -> FResult<BallAndFeet> {
    let own = [sup[0].fresh(), sup[1].fresh()];
    let out = own[0].foot(p)?.1 + own[1].foot(p)?.1;
    let ball = rolling_ball(p, t, &own, rad, p + out.normalize_or(inward.normalize()) * inward.length())?;
    Ok((ball, [own[0].last_foot(), own[1].last_foot()]))
}

/// `held`: each step at most a radius, each foot near the last one.
fn rolling_ball_by(origin: DVec3, normal: DVec3, sup: &[Support; 2], rad: Radii, guess: DVec3, held: bool) -> FResult<(DVec3, [DVec3; 2])> {
    let t = normal.normalize();
    let e1 = t.any_orthonormal_vector();
    let e2 = t.cross(e1);
    let mut c = guess - t * (guess - origin).dot(t);
    for _ in 0..60 {
        // (c - foot) · n = r on both, c = origin + a e1 + b e2 (each foot's tangent plane).
        let row = |(f, n): (DVec3, DVec3), r: f64| (n.dot(e1), n.dot(e2), r + (f - origin).dot(n));
        let ((a0, b0, r0), (a1, b1, r1)) = (row(sup[0].foot_by(c, held)?, rad[0]), row(sup[1].foot_by(c, held)?, rad[1]));
        let det = a0 * b1 - a1 * b0;
        if det.abs() < 1e-12 {
            return Err(fail("the faces at the edge are tangent"));
        }
        let next = origin + e1 * ((r0 * b1 - r1 * b0) / det) + e2 * ((a0 * r1 - a1 * r0) / det);
        // (At most a radius a step: a foot on a free-form face's boundary tilts its tangent plane, and the next centre
        // went round to the face's far branch, c2-impeller-loft's U-shaped loft side from one side to the other.)
        let most = rad[0].max(rad[1]);
        let next = if held && (next - c).length() > most { c + (next - c) * (most / (next - c).length()) } else { next };
        let moved = (next - c).length();
        c = next;
        if moved < rad[0].max(rad[1]) * 1e-12 {
            return Ok((c, [sup[0].foot_by(c, held)?.0, sup[1].foot_by(c, held)?.0]));
        }
    }
    Err(fail("no rolling ball fits"))
}

/// A ball's section: the region between its arc (contact 0 to 1) and the edge, its sides on the supports (a line on a
/// plane, an arc through three points on a curved face) from the contacts to the edge's point in the section's plane
/// (the direct build's strips on the part's faces), as its wire (a loft's section; a face cost 0.8 ms). With its first
/// vertex (for the loft).
fn ball_section(c: DVec3, t: [DVec3; 2], sup: &[Support; 2], rad: Radii, section: Section) -> FResult<(Shape, DVec3)> {
    ball_section_deep(c, t, sup, rad, section, 0.0)
}

/// [`ball_section`] with the edge's point moved `deep` on past the ball, into the edge's material, the sides leaving the
/// supports at the contacts toward it: a tool overlapping the part and its neighbours rather than touching them along
/// faces a loft holds only to some um (the run-ons a mitre's corner is the common of).
fn ball_section_deep(c: DVec3, [t0, t1]: [DVec3; 2], sup: &[Support; 2], rad: Radii, section: Section, deep: f64) -> FResult<(Shape, DVec3)> {
    let r = rad[0].max(rad[1]);
    // (On a cone carried on, clear of it: sides through three points of its slanted sections crossed the ball's arc.)
    let deep = if sup.iter().any(|s| matches!(s, Support::Cone { .. })) { deep.max(0.1 * r) } else { deep };
    let (v0, v1) = ((t0 - c).normalize(), (t1 - c).normalize());
    let half = v0.dot(v1).clamp(-1.0, 1.0).acos() / 2.0;
    if half < 1e-6 || half > std::f64::consts::FRAC_PI_2 - 1e-6 {
        return Err(fail("the faces at the edge are tangent"));
    }
    let n = v0.cross(v1).normalize();
    let in_plane = |x: DVec3| x - n * (x - c).dot(n);
    // The edge's point: on both supports, in the plane (Newton from the tangent lines' corner).
    let mut p = c + (v0 + v1).normalize() * (r / half.cos());
    let mut last = f64::INFINITY;
    for _ in 0..40 {
        let ((f0, n0), (f1, n1)) = (sup[0].foot(p)?, sup[1].foot(p)?);
        let (d0, d1) = ((p - f0).dot(n0), (p - f1).dot(n1));
        let (g0, g1) = (in_plane(c + n0) - c, in_plane(c + n1) - c);
        // Solve g0·x = -d0, g1·x = -d1 for x in the plane (spanned by g0, g1).
        let (a, b, e) = (g0.dot(g0), g0.dot(g1), g1.dot(g1));
        let det = a * e - b * b;
        if det.abs() < 1e-24 {
            return Err(fail("the faces at the edge are tangent"));
        }
        let (k0, k1) = ((-d0 * e + d1 * b) / det, (-d1 * a + d0 * b) / det);
        let step = g0 * k0 + g1 * k1;
        p += step;
        last = step.length();
        if last < r * 1e-13 {
            break;
        }
    }
    // (The supports no longer cross there, past the edge's turn: the point between them where they come nearest.)
    if last > r * 1e-3 {
        p = nearest_both(c + (v0 + v1).normalize() * (r / half.cos()), sup, in_plane, c, r)?;
    }
    // (On a plane support exactly: its side a line in it, the direct build's strip on that face; a ball run onto a
    // free-form face beside its own left the point a hair off the plane, c2-surf-workshop-britatap's Fillet 1.)
    for s in sup {
        if let Support::Plane { o, n: m } = s {
            p -= *m * (p - *o).dot(*m);
        }
    }
    let onto = |s: &Support, q: DVec3| settle(q, r * 1e-13, |x| Ok(in_plane(s.foot(x)?.0)));
    let lift = (v0 + v1).normalize() * deep;
    // (Along the plane when one support is a plane: the round's side on it lies on it, the Boolean meeting the plane along
    // a face rather than tangentially at the contact (c2-impeller-loft's #38 loft side left the part open there).)
    let lift = match sup {
        [Support::Plane { n: m, .. }, other] | [other, Support::Plane { n: m, .. }] if !matches!(other, Support::Plane { .. }) => {
            let along = lift - *m * lift.dot(*m);
            if along.length() > deep * 1e-6 { along.normalize() * deep } else { lift }
        }
        _ => lift,
    };
    // (From `from` lifted by `la` to `to` lifted by `lb`.)
    let side = |s: &Support, from: DVec3, to: DVec3, [la, lb]: [DVec3; 2]| -> FResult<Shape> {
        if matches!(s, Support::Plane { .. }) {
            return Ok(k::make_line(from + la, to + lb)?);
        }
        if deep > 0.0 {
            const N: usize = 8;
            let mut pts = Vec::new();
            for i in 0..=N {
                let w = i as f64 / N as f64;
                let on = if i == 0 { from } else if i == N { to } else { onto(s, from + (to - from) * w)? };
                // (Off a free-form face at once from its contact: lifted along its length, the loft's side ran a hair
                // outside c2-impeller-loft's loft side near the contact, its fuse leaving skins apart.)
                let (wa, wb) = if matches!(s, Support::Nurbs { .. }) { ((1.0 - w).sqrt(), w.sqrt()) } else { (1.0 - w, w) };
                pts.push(on + la * wa + lb * wb);
            }
            return even_spline(&pts);
        }
        let m = onto(s, (from + to) / 2.0)?;
        // (A cylinder cut along its axis: straight. So is a section run on past a boss's round onto its plate, m held at the
        // round's end near a contact (c2-impeller-loft's #43): the height of the arc through m at its middle tells, not
        // m's distance from there.)
        let (am, mb) = (m - from, to - m);
        if am.cross(to - from).length() / 4.0 <= am.length() * mb.length() * 1e-5 {
            return Ok(k::make_line(from, to)?);
        }
        // (A swept face's section, any curve: through its feet; an arc strayed 0.04 mm and 17 deg off c2-impeller-loft's
        // rib side at its lip, and the direct build took the round's side for no side of the part.)
        if matches!(s, Support::Extruded { .. } | Support::Torus { .. }) {
            const N: usize = 8;
            let mut pts = vec![from];
            for i in 1..N {
                pts.push(onto(s, from + (to - from) * (i as f64 / N as f64))?);
            }
            pts.push(to);
            return Ok(k::make_interpolated_spline(&pts, &[], false)?);
        }
        Ok(k::make_arc_3pts(from, m, to)?)
    };
    // (A conic's: through the contacts, tangent to the faces there, its shoulder rho of the way to where those tangents
    // meet.)
    let arc = match section {
        Section::Conic(rho) if rho <= 0.0 => k::make_line(t0, t1)?,
        Section::Conic(rho) => rational(t0, c + (v0 + v1).normalize() * (r / half.cos()), t1, rho / (1.0 - rho))?,
        _ if rad[0] == rad[1] => k::make_arc_3pts(t0, c + (v0 + v1).normalize() * r, t1)?,
        // An asymmetric round's: tangent to the faces at the contacts, its shoulder where those tangents meet, weighted
        // as a circle's would be.
        _ => {
            let w = v0.dot(v1);
            let (a, b) = ((rad[0] - w * rad[1]) / (1.0 - w * w), (rad[1] - w * rad[0]) / (1.0 - w * w));
            rational(t0, c + v0 * a + v1 * b, t1, half.cos())?
        }
    };
    Ok((k::make_wire(&[side(&sup[0], p, t0, [lift, DVec3::ZERO])?, arc, side(&sup[1], t1, p, [DVec3::ZERO, lift])?])?, p + lift))
}

/// The point of a section's plane (`flat` onto it, through `c`) nearest both supports, from `p` on: Levenberg-Marquardt on
/// the two distances, which have no common zero there.
fn nearest_both(mut p: DVec3, sup: &[Support; 2], flat: impl Fn(DVec3) -> DVec3, c: DVec3, r: f64) -> FResult<DVec3> {
    let at = |p: DVec3| -> FResult<[(f64, DVec3); 2]> {
        let ((f0, n0), (f1, n1)) = (sup[0].foot(p)?, sup[1].foot(p)?);
        Ok([((p - f0).dot(n0), flat(c + n0) - c), ((p - f1).dot(n1), flat(c + n1) - c)])
    };
    let mut now = at(p)?;
    let mut damp = 1e-2;
    for _ in 0..200 {
        let [(d0, g0), (d1, g1)] = now;
        // (In the plane: x = g0·s + g1·t with (g·gᵀ + damp)·(s, t) = -d.)
        let (a, b, e) = (g0.dot(g0) + damp, g0.dot(g1), g1.dot(g1) + damp);
        let det = a * e - b * b;
        let step = g0 * ((-d0 * e + d1 * b) / det) + g1 * ((-d1 * a + d0 * b) / det);
        let next = at(p + step)?;
        if next[0].0.powi(2) + next[1].0.powi(2) < d0 * d0 + d1 * d1 {
            p += step;
            now = next;
            damp = (damp / 4.0).max(1e-9);
        } else {
            damp *= 4.0;
        }
        if step.length() < r * 1e-9 {
            break;
        }
    }
    Ok(p)
}

/// `q` moved by `step` (onto a support, within a plane) until it stays put two steps running, at most 20 steps (20 each
/// took 7040 projections of c2-surf-workshop-knifehandle's Fillet 3; one still step isn't enough: a foot's uv seed moves
/// on, and Fillet 2's topology changed).
fn settle(mut q: DVec3, tol: f64, mut step: impl FnMut(DVec3) -> FResult<DVec3>) -> FResult<DVec3> {
    let mut still = 0;
    for _ in 0..20 {
        let next = step(q)?;
        still = if (next - q).length() < tol { still + 1 } else { 0 };
        q = next;
        if still == 2 {
            break;
        }
    }
    Ok(q)
}

/// A shared ball's section with its contacts in the order of `own` (an edge's own contacts there).
fn ball_section_as(shared: &(DVec3, [DVec3; 2]), own: [DVec3; 2], sup: &[Support; 2], rad: Radii, section: Section) -> FResult<(Shape, DVec3)> {
    let (c, [a, b]) = *shared;
    let swap = (a - own[1]).length() + (b - own[0]).length() < (a - own[0]).length() + (b - own[1]).length();
    ball_section(c, if swap { [b, a] } else { [a, b] }, sup, rad, section)
}

/// One chain edge's rolling ball: its supports, the normals into the material at its middle, and whether it is a line
/// between planes (its round a cylinder: one section extruded).
struct BallEdge {
    faces: [usize; 2],
    sup: [Support; 2],
    inward: DVec3,
    straight: bool,
    convex: bool,
    /// Whether an asymmetric round's first radius is its setback on face 0 (live's rule, [`radius_first`]'s).
    first: bool,
}

/// Whether live rounds two convex edges in line at `q` (along `t`) on different faces together: their rounds end within
/// 0.01 mm of each other there, on faces less than 7 degrees apart (line-edges-tilt-1225: 0.0099 mm and 6 degrees build,
/// 0.0103 mm or 8 degrees are refused, whatever the radius).
fn meet_in_line(edges: [&BallEdge; 2], q: DVec3, t: DVec3, rr: [f64; 2]) -> bool {
    const GAP: f64 = 1e-5;
    let ends = |e: &BallEdge| -> FResult<[(DVec3, DVec3); 2]> {
        let (sup, rad) = ([e.sup[0].fresh(), e.sup[1].fresh()], e.radii(rr));
        let feet = rolling_ball(q, t, &sup, rad, q + e.inward * rad[0])?.1;
        Ok([(feet[0], sup[0].foot(feet[0])?.1), (feet[1], sup[1].foot(feet[1])?.1)])
    };
    let (Ok(a), Ok(b)) = (ends(edges[0]), ends(edges[1])) else { return true };
    let apart = |swap: bool| {
        let of = |i: usize| (a[i], b[if swap { 1 - i } else { i }]);
        [of(0), of(1)].iter().fold((0.0f64, 0.0f64), |(gap, angle), ((p, n), (o, m))| (gap.max(p.distance(*o)), angle.max(n.angle_between(*m))))
    };
    let (gap, angle) = [apart(false), apart(true)].into_iter().min_by(|x, y| x.1.total_cmp(&y.1)).unwrap_or_default();
    if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
        eprintln!("edges in line: gap {:.5} mm, {:.3} degrees", gap * 1e3, angle.to_degrees());
    }
    gap <= GAP && angle < 7f64.to_radians()
}

/// How far a round's ball sits off each of an edge's two supports, in their order (equal but for an asymmetric round's).
type Radii = [f64; 2];

thread_local! {
    static CONCAVE_BALLS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Set where a concave edge's ball was asked for without [`with_concave_balls`].
    static CONCAVE_MISSED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Set where only a round that rolls round and off the part is wanted ([`rolled_off_blend`]).
    static ROLLED_OFF_ONLY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Concave balls' sections with their sides on free-form faces, not a little into them ([`with_sides_on_faces`]).
    static SIDES_ON_FACES: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static LOOP_TOOLS: std::cell::RefCell<Option<LoopTools>> = const { std::cell::RefCell::new(None) };
}

/// The ball tools (or why there are none) [`foot_overflow_blend`] made of closed concave loops it then left alone, for the
/// section route: c2-valve-config's 3 mm round, refused by both, took 1.6 s for the 0.9 of one.
struct LoopTools {
    shape: Shape,
    chain: Vec<(usize, bool)>,
    r: f64,
    made: FResult<BallSet>,
}

/// Keeps the tools unless their sides lie on a free-form face ([`with_sides_on_faces`]), where the section route's don't.
fn keep_loop_tools(shape: &Shape, chain: &[ChainEdge], ef: &[Vec<u32>], faces: &[Shape], r: f64, made: FResult<BallSet>) {
    let free_form = |f: &u32| matches!(faces[*f as usize].face_surface(), Ok(k::Surface::BSpline { .. }) | Err(_));
    if !chain.iter().any(|c| ef[c.index].iter().any(free_form)) {
        LOOP_TOOLS.set(Some(LoopTools { shape: shape.clone(), chain: chain.iter().map(|c| (c.index, c.forward)).collect(), r, made }));
    }
}

fn kept_loop_tools(shape: &Shape, chain: &[ChainEdge], r: f64) -> Option<FResult<BallSet>> {
    let same = |t: &LoopTools| t.r == r && t.shape.is_same(shape) && t.chain.iter().copied().eq(chain.iter().map(|c| (c.index, c.forward)));
    LOOP_TOOLS.take().filter(same).map(|t| t.made)
}

pub fn forget_loop_tools() {
    LOOP_TOOLS.set(None);
}

/// The planes a concave edge's free end runs into (a point on each, its outward normal): none where its faces meet a
/// face it ends square on or one curved.
fn concave_end_walls(c: &ChainEdge, e: &BallEdge, ends: &[Option<(DVec3, [DVec3; 2])>; 2], outs: &[DVec3; 2], supports: &[u32], faces: &[Shape], tol: f64) -> [Vec<(DVec3, DVec3)>; 2] {
    let mut walls = [Vec::new(), Vec::new()];
    if e.convex {
        return walls;
    }
    for end in 0..2 {
        if ends[end].is_some() {
            continue;
        }
        let q = if end == 0 { c.start } else { c.end };
        let at: Vec<(DVec3, DVec3)> = faces
            .iter()
            .enumerate()
            .filter(|(i, f)| !supports.contains(&(*i as u32)) && f.vertices().iter().any(|v| v.vertex_point().is_ok_and(|p| (p - q).length() < tol)))
            .map(|(_, f)| match f.face_surface() {
                Ok(k::Surface::Plane(_)) => f.normal_at_point(q).ok().map(|n| (q, n)),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()
            .unwrap_or_default();
        // (Square to the edge the tool's own end lies on it already.)
        if at.iter().any(|(_, n)| n.dot(outs[end]) < 0.05) || at.iter().all(|(_, n)| n.dot(outs[end]) > 0.999) {
            continue;
        }
        walls[end] = at;
    }
    walls
}

/// How far past `q`, the free end of a concave edge, its round's `section` goes on along `out` until all of it is in the
/// part, where the faces it ends at are planes leaning towards it: cut square there it would end in a step. 0 elsewhere.
fn leaning_wall_reach(section: &Shape, q: DVec3, out: DVec3, supports: &[u32], faces: &[Shape], tol: f64) -> FResult<f64> {
    let mut walls = Vec::new();
    for (i, f) in faces.iter().enumerate() {
        if supports.contains(&(i as u32)) || !f.vertices().iter().any(|v| v.vertex_point().is_ok_and(|p| (p - q).length() < tol)) {
            continue;
        }
        let n = f.normal_at_point(q)?;
        if !matches!(f.face_surface()?, k::Surface::Plane(_)) || n.dot(out) > -0.05 {
            return Ok(0.0);
        }
        walls.push(n);
    }
    let mut reach = 0.0f64;
    for e in section.edges() {
        let i = e.edge_info()?;
        for j in 0..=8 {
            let p = e.point_at(i.first_param + (i.last_param - i.first_param) * j as f64 / 8.0)?;
            reach = reach.max(walls.iter().map(|n| n.dot(q - p) / n.dot(out)).fold(f64::INFINITY, f64::min));
        }
    }
    Ok(if walls.is_empty() || reach < tol { 0.0 } else { 1.05 * reach })
}

/// The planar faces a concave edge's supports end at whose plane `tool` crosses near them: a point on each, and the way
/// off the round. A face the support drops off at (a convex edge) always counts, one that rises from it (a thin wall's
/// inner side) only where the tool comes out of the part behind it. A round that rolls on over a rib's top ends at the
/// rib's far side; one that is still over the top there is an error (live/core/ledge-rib-1227). Never a wall behind whose
/// plane the edge itself lies: the next side round a corner (c2-impeller-loft's Fillet Ansaugflansch zum Gehaeuse).
fn ledge_walls(shape: &Shape, ef: &[Vec<u32>], (c, e): (&ChainEdge, &BallEdge), faces: &[Shape], tool: &Shape, scale: f64) -> FResult<Vec<(DVec3, DVec3)>> {
    let tb = tool.bounding_box(false)?;
    let tol = scale * 1e-7;
    let corners: Vec<DVec3> = (0..8).map(|i| DVec3::new([tb.min.x, tb.max.x][i & 1], [tb.min.y, tb.max.y][(i >> 1) & 1], [tb.min.z, tb.max.z][i >> 2])).collect();
    let edges = shape.edges();
    // (Along the edge, not at its ends alone: prize-wheel's dipped edge has both on the wall's plane.)
    let ci = c.shape.edge_info()?;
    let along = (0..=4).map(|i| c.shape.point_at(ci.first_param + (ci.last_param - ci.first_param) * f64::from(i) / 4.0)).collect::<Result<Vec<_>, _>>()?;
    let edge_behind = |m: DVec3, n: DVec3| along.iter().any(|q| n.dot(m - *q) > tol);
    let mut walls: Vec<(DVec3, DVec3)> = Vec::new();
    for (j, fs) in ef.iter().enumerate() {
        let [a, b] = fs[..] else { continue };
        let (s, w) = match (e.faces.contains(&(a as usize)), e.faces.contains(&(b as usize))) {
            (true, false) => (a as usize, b as usize),
            (false, true) => (b as usize, a as usize),
            _ => continue,
        };
        // (A round holding on the rim there goes on over the wall.)
        if e.sup.iter().any(|s| matches!(s, Support::Torus { rims, .. } if rims.iter().any(|m| m.past == w))) {
            continue;
        }
        let wall = &faces[w];
        if !matches!(wall.face_surface()?, k::Surface::Plane(_)) {
            continue;
        }
        let wb = wall.bounding_box(false)?;
        if !((wb.min - DVec3::splat(tol)).cmple(tb.max).all() && tb.min.cmple(wb.max + DVec3::splat(tol)).all()) {
            continue;
        }
        let info = edges[j].edge_info()?;
        let mid = (info.first_param + info.last_param) / 2.0;
        let m = edges[j].point_at(mid)?;
        let n = wall.normal_at_point(m)?.normalize();
        let crosses = |n: DVec3| corners.iter().any(|&q| n.dot(q - m) > tol) && !walls.iter().any(|(q, o)| o.dot(n) > 1.0 - 1e-9 && o.dot(m - *q).abs() < tol);
        if !crosses(n) && !crosses(-n) {
            continue;
        }
        let Some((u, _)) = into_face(&faces[s], m, edges[j].tangent_at(mid)?.normalize(), scale * 1e-5)? else { continue };
        if u.dot(n) < -0.05 && crosses(n) {
            walls.push((m, n));
        } else if u.dot(n) > 0.05 && crosses(-n) && !edge_behind(m, n) && comes_out_past(shape, tool, (m, -n), tol) {
            let foot = matches!(edges[j].edge_curve(), Ok(k::Curve::Line { .. })).then_some(edges[j].tangent_at(mid)?.normalize());
            let over = |q: DVec3| foot.filter(|_| e.straight).and_then(|t| passes_over(shape, tool, (q, -n), (m, t), tol));
            if over(m) != Some(true) {
                walls.push((m, -n));
                continue;
            }
            let behind = faces.iter().filter(|f| matches!(f.face_surface(), Ok(k::Surface::Plane(_)))).filter_map(|f| {
                let q = f.vertices().first()?.vertex_point().ok()?;
                (f.normal_at_point(q).ok()?.normalize().dot(n) < -1.0 + 1e-9 && n.dot(m - q) > tol).then_some(q)
            });
            let Some(q) = behind.min_by(|p, q| n.dot(m - *p).total_cmp(&n.dot(m - *q))) else { continue };
            match over(q) {
                Some(true) => return Err(fail("a concave round that rolls over a rib")),
                Some(false) => walls.push((q, -n)),
                None => {}
            }
        }
    }
    Ok(walls)
}

/// Whether `tool` past the wall (a point on it, the way through it) comes out of `shape`: a corner of it, or an arc
/// between two that lie on the floor behind a thin rib.
fn comes_out_past(shape: &Shape, tool: &Shape, (m, way): (DVec3, DVec3), tol: f64) -> bool {
    let out = |q: DVec3| way.dot(q - m) > tol && shape.classify_point(q, tol).is_ok_and(|c| c == k::PointClass::Outside);
    tool.edges().iter().any(|e| {
        let Ok(i) = e.edge_info() else { return false };
        (0..=16).any(|j| e.point_at(i.first_param + (i.last_param - i.first_param) * j as f64 / 16.0).is_ok_and(out))
    })
}

/// Whether `tool` goes through the wall's plane over the wall's top: a crossing of its edges there, looked at over the
/// middle `p` of the wall's straight foot along `t`, lies outside `shape`. None where the tool ends before the plane.
fn passes_over(shape: &Shape, tool: &Shape, (m, way): (DVec3, DVec3), (p, t): (DVec3, DVec3), tol: f64) -> Option<bool> {
    let mut over = None;
    for e in tool.edges() {
        let Ok(i) = e.edge_info() else { continue };
        let at = |j: f64| e.point_at(i.first_param + (i.last_param - i.first_param) * j / 16.0).ok();
        let past = |j: f64| at(j).is_some_and(|q| way.dot(q - m) > tol);
        for j in (0..16).map(f64::from).filter(|&j| past(j) != past(j + 1.0)) {
            let (mut lo, mut hi) = (j, j + 1.0);
            for _ in 0..40 {
                let c = (lo + hi) / 2.0;
                if past(c) == past(j) { lo = c } else { hi = c }
            }
            let Some(q) = at(lo) else { continue };
            *over.get_or_insert(false) |= shape.classify_point(q - t * t.dot(q - p), tol).is_ok_and(|c| c == k::PointClass::Outside);
        }
    }
    over
}

/// A point inside `solid`: just within one of its faces.
fn point_inside(solid: &Shape, r: f64) -> Option<DVec3> {
    solid.faces().iter().find_map(|f| {
        let on = super::helpers_a::inner_point(f)?;
        let n = f.normal_at_point(on).ok()?.normalize();
        [1e-3, 1e-4, 1e-5].into_iter().map(|d| on - n * d * r).find(|p| solid.classify_point(*p, r * 1e-9).is_ok_and(|c| c == k::PointClass::Inside))
    })
}

/// `tool` less what lies outside each wall (a point on it, its outward normal).
/// Where a round on a plane meets a curved partner face at `q` across the plane's edge with it: the plane standing on
/// the round's plane along that edge's chord, its normal away from `own` (the round runs off the plane there).
fn edge_wall(faces: &[Shape], partner: usize, sup: &[u32], q: DVec3, own: DVec3, ends: &[DVec3], scale: f64) -> Option<(DVec3, DVec3)> {
    sup.iter().find_map(|s| {
        let Ok(k::Surface::Plane(_)) = faces[*s as usize].face_surface() else { return None };
        let np = faces[*s as usize].normal_at_point(q).ok()?.normalize();
        faces[partner].edges().iter().find_map(|e| {
            let ps: Vec<DVec3> = e.vertices().iter().filter_map(|v| v.vertex_point().ok()).collect();
            if ps.len() != 2 || !ps.iter().any(|p| (*p - q).length() < scale * 1e-6) || ps.iter().any(|p| (*p - q).dot(np).abs() > scale * 1e-9) {
                return None;
            }
            let far = if (ps[0] - q).length() < scale * 1e-6 { ps[1] } else { ps[0] };
            if ends.iter().any(|p| (*p - far).length() < scale * 1e-6) {
                return None;
            }
            let n = (far - q).cross(np).try_normalize()?;
            Some((q, if (own - q).dot(n) > 0.0 { -n } else { n }))
        })
    })
}

/// The pieces of `tool` on the side of `face` extended where `toward` is (None: behind it, against its normal), or
/// on the other side, fused; None where none is.
fn keep_by_face(tool: &Shape, face: &Shape, toward: Option<DVec3>, same: bool, reach: f64, r: f64) -> FResult<Option<Shape>> {
    let wall = k::extend_face(face, reach)?;
    let pieces = k::split(std::slice::from_ref(tool), std::slice::from_ref(&wall), &k::BooleanOptions::default())?.shape.solids();
    let behind = |p: DVec3| wall.project_point(p).is_ok_and(|pr| wall.normal_at_point(pr.point).is_ok_and(|n| (p - pr.point).dot(n) < 0.0));
    let want = toward.is_none_or(behind) == same;
    let side = |p: DVec3| behind(p) == want;
    let kept: Vec<Shape> = pieces.into_iter().filter(|x| point_inside(x, r).is_some_and(side) && x.volume().is_ok_and(|v| v > 1e-6 * r * r * r)).collect();
    let Some(first) = kept.first() else { return Ok(None) };
    Ok(Some(kept[1..].iter().try_fold(first.clone(), |a, b| k::fuse(&a, b).map(|o| o.shape))?))
}

fn trim_by_walls<'a>(mut tool: Shape, walls: impl Iterator<Item = &'a (DVec3, DVec3)>, r: f64) -> FResult<Shape> {
    for &w in walls {
        tool = k::cut(&tool, &half_space(w, r)?)?.shape;
    }
    Ok(tool)
}

/// A box 40 radii wide beyond the plane through `q` square to `n` (the side `n` points to).
fn half_space((q, n): (DVec3, DVec3), r: f64) -> FResult<Shape> {
    let x = n.any_orthonormal_vector();
    let y = n.cross(x);
    let l = 40.0 * r;
    Ok(k::make_box(&k::Plane::new(q - x * (l / 2.0) - y * (l / 2.0), n, x), l, l, l)?)
}

/// `f` with concave edges' balls rolled too (in the air, each support's side flipped), their tools added to the part:
/// a chain turning from convex to concave OCCT can't round (the scissor's Studio 9cbb0e Fillet 2).
pub fn with_concave_balls<T>(f: impl FnOnce() -> T) -> T {
    let was = CONCAVE_BALLS.with(|c| c.replace(true));
    let out = f();
    CONCAVE_BALLS.with(|c| c.set(was));
    out
}

/// `f` with concave edges' ball tools whose sides lie on the free-form faces they touch, for the direct build; a Boolean
/// takes them a little into the part.
fn with_sides_on_faces<T>(f: impl FnOnce() -> T) -> T {
    let was = SIDES_ON_FACES.with(|c| c.replace(true));
    let out = f();
    SIDES_ON_FACES.with(|c| c.set(was));
    out
}

impl BallEdge {
    fn forked(&self) -> BallEdge {
        BallEdge { faces: self.faces, sup: [self.sup[0].forked(), self.sup[1].forked()], inward: self.inward, straight: self.straight, convex: self.convex, first: self.first }
    }
    /// How far the ball of a round of radii `[r1, r2]` sits off this edge's supports: r1, set back on one face, is its
    /// distance off the other.
    fn radii(&self, [r1, r2]: Radii) -> Radii {
        if self.first { [r2, r1] } else { [r1, r2] }
    }
}

/// Whether an arc about `axis` through `center` runs between a plane square to the axis and a cylinder about it.
fn coaxial_supports(sup: &[Support; 2], center: DVec3, axis: DVec3, scale: f64) -> bool {
    let square = |s: &Support| matches!(s, Support::Plane { n, .. } if n.dot(axis).abs() > 1.0 - 1e-9);
    let about = |s: &Support| match s {
        Support::Cylinder { o, a, .. } => a.dot(axis).abs() > 1.0 - 1e-9 && (center - *o - *a * (center - *o).dot(*a)).length() < scale * 1e-9,
        _ => false,
    };
    (square(&sup[0]) && about(&sup[1])) || (about(&sup[0]) && square(&sup[1]))
}

fn ball_edge(c: &ChainEdge, faces: [usize; 2], ff: [&Shape; 2], scale: f64) -> FResult<BallEdge> {
    let info = c.shape.edge_info()?;
    // Each face's own normal reversed into the material (no classifier: c2-hunting-knife's Fillet 3 classified 70
    // points ~30 ms), and the side of the edge it lies on.
    let t = info.first_param + (info.last_param - info.first_param) * 0.5;
    let (p, tangent) = (c.shape.point_at(t)?, c.shape.tangent_at(t)?.normalize());
    let step = (info.length * 1e-3).max(scale * 1e-7);
    let mut m = [DVec3::ZERO; 2];
    let mut u = [DVec3::ZERO; 2];
    for k in 0..2 {
        // (A short piece of a rim: its own step can be too small to tell the face's side.)
        let side = match into_face(ff[k], p, tangent, step)? {
            Some(side) => Some(side),
            None => into_face(ff[k], p, tangent, step.max(scale * 1e-5))?,
        };
        let Some((uk, mk)) = side else {
            return Err(fail("could not tell which side of the edge a face lies on"));
        };
        (u[k], m[k]) = (uk, mk);
    }
    let convex = u[0].dot(m[1]) > 0.0;
    let first = (-m[0]).cross(tangent).dot(u[0]) > 0.0;
    if !convex && !CONCAVE_BALLS.with(|c| c.get()) {
        CONCAVE_MISSED.set(true);
        return Err(fail("a concave edge's rolling ball"));
    }
    let m = if convex { m } else { [-m[0], -m[1]] };
    let of = if convex { Support::of } else { Support::of_concave };
    let sup = [of(ff[0], p, m[0])?, of(ff[1], p, m[1])?];
    let straight = matches!(info.curve, k::Curve::Line { .. }) && sup.iter().all(|s| matches!(s, Support::Plane { .. }));
    Ok(BallEdge { faces, sup, inward: (m[0] + m[1]).normalize(), straight, convex, first })
}

/// The sharp convex circles about its axis that end torus face `f`; `on`: a point of it.
fn torus_rims(shape: &Shape, ef: &[Vec<u32>], faces: &[Shape], f: usize, (o, a, big): (DVec3, DVec3, f64), on: DVec3, scale: f64) -> FResult<Vec<TorusRim>> {
    let mut out: Vec<TorusRim> = Vec::new();
    for (i, fs) in ef.iter().enumerate() {
        let past = match fs[..] {
            [x, y] if x as usize == f && y as usize != f => y as usize,
            [x, y] if y as usize == f && x as usize != f => x as usize,
            _ => continue,
        };
        let edge = shape.sub_shape(ShapeType::Edge, i)?;
        let info = edge.edge_info()?;
        let k::Curve::Circle { center, axis, radius, .. } = info.curve else { continue };
        let off = center - o;
        if axis.normalize().dot(a).abs() < 1.0 - 1e-9 || (off - a * off.dot(a)).length() > scale * 1e-9 {
            continue;
        }
        let c = ChainEdge { index: i, shape: edge, start: info.start, end: info.end, length: info.length, forward: true };
        let at = c.start;
        let sharp = faces[f].normal_at_point(at)?.normalize().dot(faces[past].normal_at_point(at)?.normalize()).abs() < 1.0 - 1e-4;
        if !sharp || !ball_edge(&c, [f, past], [&faces[f], &faces[past]], scale).is_ok_and(|b| b.convex) {
            continue;
        }
        let at = round_the_tube(at, o, a, big);
        let side = half_turn(round_the_tube(on, o, a, big) - at).signum();
        out.push(TorusRim { at, side, past, o: center, r: radius });
    }
    Ok(out)
}

/// The direction into face `f` from a point `p` of its edge across `tangent`, and the face's normal into the material;
/// None where neither side is on the face.
fn into_face(f: &Shape, p: DVec3, tangent: DVec3, step: f64) -> FResult<Option<(DVec3, DVec3)>> {
    let m = -f.normal_at_point(p)?.normalize();
    let dir = m.cross(tangent).normalize();
    // (Both sides on the face: a step within the face's tolerance of its edge, which classifies it on (the scissor's
    // Studio 9cbb0e Fillet 23, a 2 mm edge's 2 µm step): longer ones.)
    let exact = matches!(f.face_surface()?, k::Surface::Plane(_) | k::Surface::Cylinder { .. } | k::Surface::Cone { .. } | k::Surface::Sphere { .. } | k::Surface::Torus { .. });
    for step in [step, step * 10.0, step * 100.0] {
        // (On an exact surface whether each side is on the face, without its distance to the edges.)
        let on = |v: DVec3| exact && f.contains_point(p + v * step, step * 1e-2).unwrap_or(false);
        match (on(dir), on(-dir)) {
            (true, true) => continue,
            (true, false) => return Ok(Some((dir, m))),
            (false, true) => return Ok(Some((-dir, m))),
            _ => {}
        }
        return Ok(match side_by_distance(f, p, dir, step) {
            Side::Both => continue,
            Side::Ahead => Some((dir, m)),
            Side::Behind => Some((-dir, m)),
            Side::Neither => None,
        });
    }
    Ok(None)
}

/// Which side of an edge its face lies on: along a direction, against it, both or neither.
#[derive(PartialEq)]
enum Side {
    Ahead,
    Behind,
    Both,
    Neither,
}

/// The side of its edge's point `p` along `dir` face `f` lies on, by how far a step to each side is off it.
fn side_by_distance(f: &Shape, p: DVec3, dir: DVec3, step: f64) -> Side {
    let near = |v: DVec3| f.project_point(p + v * step).map(|q| q.distance).unwrap_or(f64::INFINITY);
    let (a, b) = (near(dir), near(-dir));
    // (On a face curving away within the step, its sag there: under a fifth of the step, where the side off the
    // face projects back onto the edge, a step away; c2-impeller-loft's rib side, ~2 mm round at its lip.)
    match (a < step * 1e-2, b < step * 1e-2) {
        (true, true) => Side::Both,
        (true, false) => Side::Ahead,
        (false, true) => Side::Behind,
        _ if a < step * 0.2 && b > step * 0.8 => Side::Ahead,
        _ if b < step * 0.2 && a > step * 0.8 => Side::Behind,
        _ => Side::Neither,
    }
}

/// Whether, on a chain of over [`MANY_OFF`] edges, a face's side of its edge isn't told by its distance: a gear's
/// outline whose tools were all made to be declined (sprockets, 80 edges: 3 s at 3 mm, 0.2 s at 1 mm).
fn sides_untold(chain: &[ChainEdge], edges: &[BallEdge], faces: &[Shape], scale: f64) -> FResult<bool> {
    if chain.len() <= MANY_OFF {
        return Ok(false);
    }
    for (c, e) in chain.iter().zip(edges) {
        let info = c.shape.edge_info()?;
        let t = info.first_param + (info.last_param - info.first_param) * 0.5;
        let (p, d, step) = (c.shape.point_at(t)?, c.shape.tangent_at(t)?.normalize(), (info.length * 1e-3).max(scale * 1e-5));
        let untold = |f: usize| faces[f].normal_at_point(p).is_ok_and(|n| side_by_distance(&faces[f], p, n.normalize().cross(d).normalize(), step) == Side::Neither);
        if e.faces.iter().any(|&f| untold(f)) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The ball touching the three faces of two chain edges meeting at `q` (one face common, each support carried on past
/// its edges), from the vertex; None where the edges share no face or it doesn't settle within the radius's reach.
fn three_face_ball([a, b]: [&BallEdge; 2], q: DVec3, r: f64, scale: f64) -> Option<DVec3> {
    let s = a.faces.iter().position(|f| b.faces.contains(f))?;
    let t = b.faces.iter().position(|f| *f == a.faces[s])?;
    let c = ball_touching([&a.sup[s], &a.sup[1 - s], &b.sup[1 - t]], q + (a.inward + b.inward).normalize_or(a.inward) * r, r, (q, 10.0 * r + scale))?;
    ((c - q).length() < 4.0 * r).then_some(c)
}

/// The ball of radius `r` inside the material touching three supports, by Newton's method from `c`; None where it
/// doesn't settle within `reach` of `around`.
fn ball_touching(sups: [&Support; 3], mut c: DVec3, r: f64, (around, reach): (DVec3, f64)) -> Option<DVec3> {
    for _ in 0..50 {
        let mut f = [0.0; 3];
        let mut n = [DVec3::ZERO; 3];
        for k in 0..3 {
            let (foot, inward) = sups[k].foot(c).ok()?;
            (f[k], n[k]) = ((c - foot).dot(inward) - r, inward);
        }
        if f.iter().all(|x| x.abs() < r * 1e-10) {
            return Some(c);
        }
        let m = glam::DMat3::from_cols(n[0], n[1], n[2]).transpose();
        if m.determinant().abs() < 1e-9 {
            return None;
        }
        c -= m.inverse() * DVec3::from_array(f);
        if !c.is_finite() || (c - around).length() > reach {
            return None;
        }
    }
    None
}

/// The crease where two concave rounds of edges meeting at `q` cross, the third edge there convex (a V corner: live's
/// JhJ between c2-impeller-loft's Fillet 29 rounds JhC and JhG). It starts at the three-face ball's foot on the common
/// face, where both rounds touch that face and each other (tangent: no surface intersection finds that end), and runs
/// back along `a`'s spine toward `own` (a point of `a`'s edge), each section's arc meeting `b`'s round, up to `a`'s
/// contact with its other face. The points from that foot to that end, each with `a`'s and `b`'s ball centres there;
/// None where the three-face ball doesn't settle. B-spline faces carry on past their edges (live's JhJ ends on face 30
/// 0.026 mm past its edge with Fillet 29's face).
fn rounds_crease([a, b]: [&BallEdge; 2], q: DVec3, own: DVec3, r: f64, scale: f64) -> FResult<Option<Vec<[DVec3; 3]>>> {
    let natural = |e: &BallEdge| BallEdge { faces: e.faces, sup: [e.sup[0].natural(), e.sup[1].natural()], inward: e.inward, straight: e.straight, convex: e.convex, first: e.first };
    let (a, b) = (&natural(a), &natural(b));
    let Some(c3) = three_face_ball([a, b], q, r, scale) else { return Ok(None) };
    let Some(s) = a.faces.iter().position(|f| b.faces.contains(f)) else { return Ok(None) };
    let spine = |e: &BallEdge, c: DVec3| -> FResult<DVec3> { Ok(e.sup[0].foot(c)?.1.cross(e.sup[1].foot(c)?.1).normalize()) };
    // (A point's distance from `b`'s spine less the radius: the ball centre in the plane through it square to the spine.)
    let off_b = |p: DVec3, guess: &mut DVec3| -> FResult<f64> {
        let mut c = *guess;
        for _ in 0..40 {
            let (next, _) = rolling_ball(p, spine(b, c)?, &b.sup, [r; 2], c)?;
            let moved = (next - c).length();
            c = next;
            if moved < r * 1e-12 {
                break;
            }
        }
        *guess = c;
        Ok((p - c).length() - r)
    };
    // `a`'s section arc at centre `c`: from the common face's contact (0) to the other's (1).
    let arc = |c: DVec3| -> FResult<(DVec3, DVec3, f64)> {
        let u = (a.sup[s].foot(c)?.0 - c).normalize();
        let w = a.sup[1 - s].foot(c)?.0 - c;
        let v = (w - u * w.dot(u)).normalize();
        Ok((u, v, w.normalize().dot(u).clamp(-1.0, 1.0).acos()))
    };
    let at = |c: DVec3, (u, v, _): (DVec3, DVec3, f64), th: f64| c + (u * th.cos() + v * th.sin()) * r;
    let mut d = spine(a, c3)?;
    if d.dot(own - q) < 0.0 {
        d = -d;
    }
    let mut out = vec![[at(c3, arc(c3)?, 0.0), c3, c3]];
    let (mut c, mut gb, mut th) = (c3, c3, 0.0f64);
    let h = r * 0.02;
    for _ in 0..400 {
        let mut t = spine(a, c)?;
        if t.dot(d) < 0.0 {
            t = -t;
        }
        let (next, _) = rolling_ball(c + t * h, t, &a.sup, [r; 2], c)?;
        let frame = arc(next)?;
        // The crease's point on this arc: the sign change nearest the last one's angle, bracketed outward from it.
        const N: usize = 48;
        let dx = frame.2 / N as f64;
        let x0 = th.clamp(0.0, frame.2);
        let g0 = off_b(at(next, frame, x0), &mut gb)?;
        let (mut up, mut down) = ((x0, g0), (x0, g0));
        let mut root = None;
        'outward: for k in 1..=N {
            for side in [1.0, -1.0] {
                let prev = if side > 0.0 { up } else { down };
                let x = (x0 + side * dx * k as f64).clamp(0.0, frame.2);
                if x == prev.0 {
                    continue;
                }
                let gx = off_b(at(next, frame, x), &mut gb)?;
                if gx.signum() != prev.1.signum() {
                    root = Some(if side > 0.0 { (prev, (x, gx)) } else { ((x, gx), prev) });
                    break 'outward;
                }
                if side > 0.0 {
                    up = (x, gx);
                } else {
                    down = (x, gx);
                }
            }
        }
        let Some(((mut lo, mut glo), (mut hi, mut ghi))) = root else {
            // Past `a`'s other contact: that end, between this arc and the last at the contact's angle.
            d = t;
            let (mut c0, mut c1) = (c, next);
            let g_end = |cc: DVec3, gb: &mut DVec3| -> FResult<f64> {
                let f = arc(cc)?;
                off_b(at(cc, f, f.2), gb)
            };
            let g0 = g_end(c0, &mut gb)?;
            for _ in 0..60 {
                let m = rolling_ball((c0 + c1) * 0.5, d, &a.sup, [r; 2], c0)?.0;
                let gm = g_end(m, &mut gb)?;
                if gm.signum() == g0.signum() {
                    c0 = m;
                } else {
                    c1 = m;
                }
                if (c1 - c0).length() < r * 1e-10 {
                    break;
                }
            }
            let f = arc(c0)?;
            let p = at(c0, f, f.2);
            off_b(p, &mut gb)?;
            out.push([p, c0, gb]);
            return Ok(Some(out));
        };
        // (Regula falsi, Illinois: the stale end's value halved.)
        let mut m = 0.5 * (lo + hi);
        let mut stale = 0;
        for _ in 0..60 {
            m = if ghi != glo { (lo * ghi - hi * glo) / (ghi - glo) } else { 0.5 * (lo + hi) };
            let gm = off_b(at(next, frame, m), &mut gb)?;
            if gm == 0.0 || (hi - lo).abs() < 1e-12 {
                break;
            }
            if gm.signum() == glo.signum() {
                (lo, glo) = (m, gm);
                if stale == 1 {
                    ghi *= 0.5;
                }
                stale = 1;
            } else {
                (hi, ghi) = (m, gm);
                if stale == -1 {
                    glo *= 0.5;
                }
                stale = -1;
            }
            if gm.abs() < r * 1e-13 {
                break;
            }
        }
        let p = at(next, frame, m);
        d = t;
        th = m;
        off_b(p, &mut gb)?;
        out.push([p, next, gb]);
        c = next;
    }
    Ok(None)
}

/// A V corner's crease (see [`rounds_crease`]) for edges `a` and `b` of `shape` meeting at a vertex, rounds of radius
/// `r`, marched along `a`'s round.
pub fn v_corner_crease(shape: &Shape, [a, b]: [usize; 2], r: f64) -> FResult<Option<Vec<DVec3>>> {
    with_concave_balls(|| {
        let scale = shape.bounding_box(false).map(|x| x.diagonal()).unwrap_or(1.0).max(1e-9);
        let ef = shape.edge_faces()?;
        let faces = shape.faces();
        let edges = shape.edges();
        let ball = |e: usize| -> FResult<(BallEdge, DVec3, DVec3)> {
            let info = edges[e].edge_info()?;
            let c = ChainEdge { index: e, shape: edges[e].clone(), start: info.start, end: info.end, length: info.length, forward: true };
            let [f0, f1] = ef[e][..] else { return Err(fail("an edge not between two faces")) };
            Ok((ball_edge(&c, [f0 as usize, f1 as usize], [&faces[f0 as usize], &faces[f1 as usize]], scale)?, info.start, info.end))
        };
        let (ea, a0, a1) = ball(a)?;
        let (eb, b0, b1) = ball(b)?;
        let close = |x: DVec3, y: DVec3| x.distance(y) < scale * 1e-9;
        let (q, own) = if close(a0, b0) || close(a0, b1) { (a0, a1) } else if close(a1, b0) || close(a1, b1) { (a1, a0) } else { return Ok(None) };
        Ok(rounds_crease([&ea, &eb], q, own, r, scale)?.map(|c| c.into_iter().map(|x| x[0]).collect()))
    })
}

/// The edge between faces `p` and `q` through the vertex `at`: the edge, its curve's parameter there and its span.
fn seam_edge(shape: &Shape, ef: &[Vec<u32>], [p, qf]: [usize; 2], at: DVec3, scale: f64) -> Option<(Shape, f64, f64)> {
    ef.iter().enumerate().find_map(|(e, fs)| {
        let pair = fs.len() == 2 && ((fs[0] as usize == p && fs[1] as usize == qf) || (fs[0] as usize == qf && fs[1] as usize == p));
        let edge = shape.sub_shape(ShapeType::Edge, e).ok().filter(|_| pair)?;
        let info = edge.edge_info().ok()?;
        let t = if (info.start - at).length() < scale * 1e-9 || (info.end - at).length() < scale * 1e-9 {
            if (edge.point_at(info.first_param).ok()? - at).length() < scale * 1e-9 { info.first_param } else { info.last_param }
        } else {
            return None;
        };
        Some((edge, t, (info.last_param - info.first_param).abs()))
    })
}

/// The sections of balls rolling round the edge where two walls meet at a crease, from the ball tangent to one wall
/// there to the one tangent to the other (each touching `sup[common]` and the edge): live's patch between
/// c2-impeller-loft's transition face's round and its loft side's. Each ball's contacts in `sup`'s order.
fn crease_sections(seam: &(Shape, f64, f64), [from, to]: [&(DVec3, [DVec3; 2]); 2], sup: &[Support; 2], common: usize, r: f64, kind: Section) -> FResult<(Vec<Shape>, Vec<DVec3>)> {
    let (edge, tq, span) = seam;
    let h = span * 1e-7;
    // (Their feet from the crease on, not from wherever the edge's own balls left them.)
    let sup = &[sup[0].fresh(), sup[1].fresh()];
    // (A point's parameter on the edge, from the vertex's.)
    let param = |g: DVec3| -> FResult<f64> {
        let mut t = *tq;
        for _ in 0..40 {
            let x = edge.point_at(t)?;
            let d = (edge.point_at(t + h)? - x) / h;
            let step = (x - g).dot(d) / d.length_squared().max(1e-300);
            t -= step;
            if step.abs() < span * 1e-13 {
                break;
            }
        }
        Ok(t)
    };
    let on_edge = |b: &(DVec3, [DVec3; 2])| b.1[1 - common];
    let (ta, tb) = (param(on_edge(from))?, param(on_edge(to))?);
    // (The ball touching the edge at its parameter `t` square to it and the common face, nearest `guess`.)
    let ball_at = |t: f64, guess: DVec3| -> FResult<(DVec3, DVec3)> {
        let g = edge.point_at(t)?;
        let d = (edge.point_at(t + h)? - g).normalize();
        let u = (guess - g - d * (guess - g).dot(d)).normalize();
        let v = d.cross(u);
        let at = |phi: f64| g + (u * phi.cos() + v * phi.sin()) * r;
        let off = |phi: f64| -> FResult<f64> {
            let c = at(phi);
            let (x, n) = sup[common].foot(c)?;
            Ok((c - x).dot(n) - r)
        };
        let mut phi = 0.0;
        for _ in 0..40 {
            let f = off(phi)?;
            if f.abs() < r * 1e-12 {
                return Ok((at(phi), g));
            }
            let slope = (off(phi + 1e-7)? - f) / 1e-7;
            phi -= f / slope;
        }
        Err(fail("no rolling ball fits"))
    };
    let n = (((to.0 - from.0).length() / (0.25 * r)).ceil() as usize).clamp(2, 40);
    let (mut secs, mut starts) = (Vec::new(), Vec::new());
    let mut guess = from.0;
    for i in 0..=n {
        let w = i as f64 / n as f64;
        let (c, g) = match i {
            0 => ball_at(ta + (tb - ta) * 0.02, from.0)?,
            _ if i == n => (to.0, on_edge(to)),
            _ => ball_at(ta + (tb - ta) * w, guess + (to.0 - from.0) / n as f64)?,
        };
        guess = c;
        let mut touch = [g; 2];
        touch[common] = sup[common].foot(c)?.0;
        let (face, start) = ball_section(c, touch, sup, [r, r], kind)?;
        secs.push(face);
        starts.push(start);
    }
    Ok((secs, starts))
}

/// The ball where two chain edges meet whose faces other than a common one are tangent along an edge there (a line's
/// plane running on into a round): the ball touching the common face and that edge, the boundary between the two
/// edges' rounds (live's circle KjpB between c2-hunting-knife's spine round and corner face). None otherwise.
fn tangency_ball(shape: &Shape, ef: &[Vec<u32>], [a, b]: [&BallEdge; 2], q: DVec3, rad: Radii, scale: f64) -> FResult<Option<(DVec3, [DVec3; 2])>> {
    let common: Vec<usize> = a.faces.iter().copied().filter(|f| b.faces.contains(f)).collect();
    let [s] = common[..] else { return Ok(None) };
    let (ks, kp) = if a.faces[0] == s { (0, 1) } else { (1, 0) };
    let p = a.faces[kp];
    let Some(qf) = b.faces.iter().copied().find(|f| *f != s) else { return Ok(None) };
    let Some((edge, mut t, span)) = seam_edge(shape, ef, [p, qf], q, scale) else { return Ok(None) };
    let (sp, ss) = (a.sup[kp].fresh(), a.sup[ks].fresh());
    let r = rad[0].max(rad[1]);
    let ball_at = |t: f64| -> FResult<(f64, DVec3, DVec3)> {
        let g = edge.point_at(t)?;
        let c = g + sp.foot(g)?.1 * rad[kp];
        let (f, n) = ss.foot(c)?;
        Ok(((c - f).dot(n) - rad[ks], c, g))
    };
    let h = span * 1e-6;
    for _ in 0..30 {
        let (f, c, g) = ball_at(t)?;
        if f.abs() < r * 1e-12 {
            let touch = ss.foot(c)?.0;
            return Ok(Some((c, if ks == 0 { [touch, g] } else { [g, touch] })));
        }
        let slope = (ball_at(t + h)?.0 - f) / h;
        if slope.abs() < 1e-300 {
            return Ok(None);
        }
        t -= f / slope;
    }
    Ok(None)
}

/// The curve's length from `first` to each of 1025 even steps of its parameter up to `last`, by chords.
fn lengths_along(edge: &Shape, first: f64, last: f64) -> FResult<Vec<f64>> {
    const STEPS: usize = 1024;
    let mut lengths = vec![0.0];
    let mut from = edge.point_at(first)?;
    for i in 1..=STEPS {
        let to = edge.point_at(first + (last - first) * i as f64 / STEPS as f64)?;
        lengths.push(lengths[i - 1] + (to - from).length());
        from = to;
    }
    Ok(lengths)
}

/// [`lengths_along`] with as much weight on the curve's turning: even steps of it are neither far apart along a straight
/// side nor around a tight corner.
fn lengths_and_turns_along(edge: &Shape, first: f64, last: f64) -> FResult<Vec<f64>> {
    let lengths = lengths_along(edge, first, last)?;
    let steps = lengths.len() - 1;
    let points = (0..=steps).map(|i| edge.point_at(first + (last - first) * i as f64 / steps as f64)).collect::<Result<Vec<_>, _>>()?;
    let mut turns = vec![0.0];
    for i in 1..=steps {
        let turn = if i < steps { (points[i] - points[i - 1]).angle_between(points[i + 1] - points[i]) } else { 0.0 };
        turns.push(turns[i - 1] + if turn.is_finite() { turn } else { 0.0 });
    }
    let whole = |of: &[f64]| of[steps].max(1e-300);
    Ok(lengths.iter().zip(&turns).map(|(l, t)| l / whole(&lengths) + t / whole(&turns)).collect())
}

/// About the volume a ring of `sections` sweeps, each begun at its own start.
fn swept_volume(sections: &[Shape], starts: &[DVec3]) -> f64 {
    let step = |i: usize| (starts[(i + 1) % starts.len()] - starts[i]).length();
    sections.iter().enumerate().map(|(i, s)| s.area().unwrap_or(0.0) * step(i)).sum::<f64>().max(1e-300)
}

/// Where along the parameter (0 to 1) the fraction `f` of the whole length lies, by [`lengths_along`].
fn at_length(lengths: &[f64], f: f64) -> f64 {
    let steps = lengths.len() - 1;
    let want = f.clamp(0.0, 1.0) * lengths[steps];
    let i = lengths.partition_point(|&l| l <= want).clamp(1, steps);
    let (a, b) = (lengths[i - 1], lengths[i]);
    let within = if b > a { (want - a) / (b - a) } else { 0.0 };
    (i as f64 - 1.0 + within) / steps as f64
}

/// Where two concave prism rounds meet: the three-face ball, the other round's way out, whether it starts there, and
/// past a mitre its plane wall (a point and its normal into the air).
type PrismCorner = (DVec3, DVec3, bool, Option<(DVec3, DVec3)>);

/// The cutting tools of a convex chain's rolling-ball round, one per edge: a line between planes one section extruded,
/// other edges a loft of exact ball sections (more where the edge turns). Two edges meeting share one section there
/// (the straight edge's), so their tools meet exactly; at a free end the ball rolls on along its supports until it is
/// off the part.
/// (`stop`: given up when set, between balls and before each loft: tools made ahead that turn out not to be needed.)
fn ball_tools(shape: &Shape, chain: &[ChainEdge], ef: &[Vec<u32>], faces: &[Shape], (rr, kind, at_middle, hold): (Radii, Section, bool, bool), scale: f64, stop: Option<&std::sync::atomic::AtomicBool>) -> FResult<BallSet> {
    let r = rr[0].max(rr[1]);
    let halt = || -> FResult<()> {
        match stop.is_some_and(|s| s.load(std::sync::atomic::Ordering::Relaxed)) {
            true => Err(fail("not needed")),
            false => Ok(()),
        }
    };
    let near = |a: DVec3, b: DVec3| (a - b).length() < scale * 1e-9;
    let sides_on_faces = SIDES_ON_FACES.with(|c| c.get());
    let mut edges = chain
        .iter()
        .map(|c| {
            let fs = ef.get(c.index).filter(|f| f.len() == 2).ok_or_else(|| fail("the edge doesn't have two faces"))?;
            ball_edge(c, [fs[0] as usize, fs[1] as usize], [&faces[fs[0] as usize], &faces[fs[1] as usize]], scale)
        })
        .collect::<FResult<Vec<_>>>()?;
    if sides_untold(chain, &edges, faces, scale)? {
        return Err(fail("too many edges, and a side of one its face lies on isn't told"));
    }
    for s in edges.iter_mut().flat_map(|e| e.sup.iter_mut()) {
        if let Support::Extruded { own, .. } = s {
            *own = !at_middle;
        }
    }
    // A cone narrower than the round and in the air past its face (a hole's chamfer): the ball rolls on the cone carried on
    // (live RAIL-EDGE-FILLET-ALONE), as on a cylinder, not on the face's own edge. A small one leaves the face only past
    // the edge's ends: always where it's asked to roll off the part (live RAIL-EDGE-FILLET-SMALL).
    for (c, e) in chain.iter().zip(&mut edges).filter(|(_, e)| e.convex) {
        for j in 0..2 {
            let info = c.shape.edge_info()?;
            let t = (info.first_param + info.last_param) / 2.0;
            let (p, d) = (c.shape.point_at(t)?, c.shape.tangent_at(t)?.normalize());
            let Some(cone) = Support::whole_cone(&faces[e.faces[j]], p, e.inward) else { continue };
            let sup = if j == 0 { [cone.clone(), e.sup[1].fresh()] } else { [e.sup[0].fresh(), cone.clone()] };
            let Ok((_, touch)) = rolling_ball(p, d, &sup, e.radii(rr), p + e.inward * r) else { continue };
            if ROLLED_OFF_ONLY.get() || shape.classify_point(touch[j], r * 1e-3)? == k::PointClass::Outside {
                e.sup[j] = cone;
            }
        }
    }
    if hold {
        for (c, e) in chain.iter().zip(&mut edges) {
            for (s, &f) in e.sup.iter_mut().zip(&e.faces) {
                if let Support::Torus { o, a, big, rims, .. } = s {
                    let info = c.shape.edge_info()?;
                    let on = c.shape.point_at((info.first_param + info.last_param) / 2.0)?;
                    *rims = torus_rims(shape, ef, faces, f, (*o, *a, *big), on, scale)?;
                }
            }
        }
    }
    // Corners three of the chain's edges meet at, each straight and convex between planes, three faces in all: the ball
    // touching the three (live's sphere there, c2-curve-pattern-composite's Fillet 2 at its box's corners), each edge's
    // round ending on the plane through it square to the edge, and the corner's tool (from the vertex to the ball, less
    // the ball) fused into its first edge's. Any other corner of three convex edges: `curved_corner`'s; of more: declined.
    let mut corners: Vec<(DVec3, DVec3, usize)> = Vec::new();
    let mut corner_tools: Vec<Shape> = Vec::new();
    // (How far along each edge the corners' balls reach: two on one edge may meet but not pass, live's all 12 edges of a
    // 10-tall box R6 failing.)
    let mut taken = vec![0.0; chain.len()];
    // (Each edge's ball where it ends at such a corner: its centre and contacts, by the edge's index and the vertex.)
    let mut corner_ends: Vec<(usize, DVec3, (DVec3, [DVec3; 2]))> = Vec::new();
    // A corner of three convex edges among curved faces or edges: the ball touching its three faces, each edge's round
    // ending in its section through the ball, the corner's tool the cone from the ball's centre through its contacts,
    // out past the vertex, less the ball. Where two of the edges run on in one line and the third leaves along one of
    // them (a T, the face between the two a sliver at the vertex: c2-genesis-trunk-hanger's "1.5" at its grooves) no
    // ball touches the three faces there: the round of the line's other edge rolls on between its face along the line
    // and the face tangent to its other one at the vertex until it touches the sliver's face, that run part of the
    // corner's tool. The corner's ball, the edge its tool is fused into, each edge's ball there, the tool.
    type CornerEnd = (usize, (DVec3, [DVec3; 2]));
    let out_of = |i: usize, q: DVec3| -> FResult<DVec3> { if near(chain[i].start, q) { tangent_dir(&chain[i], true) } else { Ok(-tangent_dir(&chain[i], false)?) } };
    let cone_less_ball = |centre: DVec3, feet: [DVec3; 3], past: Option<DVec3>| -> FResult<Shape> {
        let no = || fail("rounds meeting three at a corner");
        let u = feet.map(|f| (f - centre) / r);
        let m = glam::DMat3::from_cols(u[0], u[1], u[2]);
        // (Out past the vertex where the cone holds it.)
        let a = past.filter(|_| m.determinant().abs() > 1e-6).map(|p| m.inverse() * (p - centre));
        let l = a.filter(|a| a.min_element() > 0.0).map_or(3.0 * r, |a| (1.5 * a.element_sum()).max(3.0 * r));
        let tips = u.map(|v| centre + v * l);
        let tri = |p: [DVec3; 3]| -> FResult<Shape> {
            let sides = (0..3).map(|k| k::make_line(p[k], p[(k + 1) % 3])).collect::<Result<Vec<_>, _>>()?;
            Ok(k::make_face_from_wire(&k::make_wire(&sides)?, true)?)
        };
        let cell = k::sew(&[tri([centre, tips[0], tips[1]])?, tri([centre, tips[1], tips[2]])?, tri([centre, tips[2], tips[0]])?, tri(tips)?], scale * 1e-9, true)?.shape;
        if !cell.volume().is_ok_and(|v| v > 0.0) {
            return Err(no());
        }
        // (Its poles and seam a quarter turn and more from the cone's middle: no edge of theirs across the patch.)
        let toward = u.iter().sum::<DVec3>().normalize();
        let ball = k::make_sphere(&k::Plane::new(centre, toward.any_orthonormal_vector(), -toward), r, std::f64::consts::TAU)?;
        Ok(k::cut(&cell, &ball)?.shape)
    };
    let curved_corner = |q: DVec3, at: &[usize]| -> FResult<(DVec3, usize, Vec<CornerEnd>, Shape)> {
        let no = || fail("rounds meeting three at a corner");
        if at.len() != 3 || at.iter().any(|&i| !edges[i].convex) {
            return Err(no());
        }
        let outs = at.iter().map(|&i| out_of(i, q)).collect::<FResult<Vec<_>>>()?;
        let sup_on = |f: usize| at.iter().find_map(|&i| edges[i].faces.iter().position(|&g| g == f).map(|k| edges[i].sup[k].natural())).ok_or_else(no);
        let inside = |c: DVec3| shape.classify_point(c, scale * 1e-9).is_ok_and(|k| k == k::PointClass::Inside);
        let mut fs: Vec<usize> = at.iter().flat_map(|&i| edges[i].faces).collect();
        fs.sort_unstable();
        fs.dedup();
        let normals = fs.iter().map(|&f| Ok(faces[f].normal_at_point(q)?.normalize())).collect::<FResult<Vec<_>>>()?;
        if let [n0, n1, n2] = normals[..]
            && glam::DMat3::from_cols(n0, n1, n2).determinant().abs() > 1e-3
        {
            let sups = fs.iter().map(|&f| sup_on(f)).collect::<FResult<Vec<_>>>()?;
            let guess = q + glam::DMat3::from_cols(n0, n1, n2).transpose().inverse() * DVec3::splat(-r);
            let centre = ball_touching([&sups[0], &sups[1], &sups[2]], guess, r, (q, 10.0 * r + scale)).ok_or_else(no)?;
            // (Past the vertex along each edge; a curved one's turning there may leave it a little behind, its round
            // starting a hair past the edge's end, out of the part: the trunk-hanger's at the grooves' ends.)
            let behind = |k: usize| (centre - q).dot(outs[k]) <= if edges[at[k]].straight { 0.0 } else { -0.25 * r };
            if (centre - q).length() > 4.0 * r || !inside(centre) || (0..3).any(behind) {
                return Err(no());
            }
            let feet = sups.iter().map(|s| Ok(s.foot(centre)?.0)).collect::<FResult<Vec<_>>>()?;
            let foot = |f: usize| feet[fs.iter().position(|&g| g == f).unwrap_or(0)];
            let ends = at.iter().map(|&i| (i, (centre, edges[i].faces.map(foot)))).collect();
            return Ok((centre, at[0], ends, cone_less_ball(centre, [feet[0], feet[1], feet[2]], Some(q))?));
        }
        // The T: edges a and b in one line sharing face x, c leaving along b sharing b's other face z, c's other face w
        // tangent at the vertex to a's other face y.
        let t = (0..3).flat_map(|ka| (0..3).map(move |kb| (ka, kb))).find_map(|(ka, kb)| {
            let kc = 3usize.checked_sub(ka + kb).filter(|&kc| ka != kb && kc != ka && kc != kb)?;
            let (ea, eb, ec) = (&edges[at[ka]], &edges[at[kb]], &edges[at[kc]]);
            if outs[ka].dot(outs[kb]) > -1.0 + 1e-6 || outs[kc].dot(outs[kb]) < 1.0 - 1e-4 {
                return None;
            }
            let x = *ea.faces.iter().find(|f| eb.faces.contains(f))?;
            let y = *ea.faces.iter().find(|&&f| f != x)?;
            let z = *eb.faces.iter().find(|&&f| f != x)?;
            let w = *ec.faces.iter().find(|&&f| f != z)?;
            let (ny, nw) = (faces[y].normal_at_point(q).ok()?, faces[w].normal_at_point(q).ok()?);
            (ec.faces.contains(&z) && w != x && ny.normalize().dot(nw.normalize()) > 1.0 - 1e-6).then_some((ka, kb, kc, x, z, w))
        });
        let Some((ka, kb, kc, x, z, w)) = t else { return Err(no()) };
        let d = outs[kb];
        let pair = [sup_on(x)?, sup_on(w)?];
        let third = sup_on(z)?;
        let gap = |c: DVec3| -> FResult<f64> {
            let (f, n) = third.foot(c)?;
            Ok((c - f).dot(n) - r)
        };
        let start = rolling_ball(q, d, &pair, rr, q + edges[at[ka]].inward * r)?;
        if gap(start.0)? <= 0.0 {
            return Err(no());
        }
        // Out along b in quarter radii to the first ball past the sliver's face, then bisected.
        let reach = chain[at[kb]].length.min(chain[at[kc]].length);
        let (mut lo, mut lo_ball, mut hi) = (0.0, start, None);
        while hi.is_none() && lo < reach {
            let s = (lo + 0.25 * r).min(reach);
            let b = rolling_ball(q + d * s, d, &pair, rr, lo_ball.0)?;
            match gap(b.0)? > 0.0 {
                true => (lo, lo_ball) = (s, b),
                false => hi = Some(s),
            }
        }
        let mut hi = hi.ok_or_else(no)?;
        while hi - lo > r * 1e-12 {
            let mid = 0.5 * (lo + hi);
            let b = rolling_ball(q + d * mid, d, &pair, rr, lo_ball.0)?;
            match gap(b.0)? > 0.0 {
                true => (lo, lo_ball) = (mid, b),
                false => hi = mid,
            }
        }
        let (centre, touch) = rolling_ball(q + d * hi, d, &pair, rr, lo_ball.0)?;
        if !inside(centre) {
            return Err(no());
        }
        let fz = third.foot(centre)?.0;
        // (The run: a section every eighth of the way, from the one the line's other edge ends in.)
        const N: usize = 8;
        let (mut secs, mut starts, mut guess) = (Vec::new(), Vec::new(), start.0);
        for i in 0..=N {
            let (c, t) = rolling_ball(q + d * (hi * i as f64 / N as f64), d, &pair, rr, guess)?;
            guess = c;
            let (sec, first) = ball_section(c, t, &pair, rr, kind)?;
            secs.push(sec);
            starts.push(first);
        }
        let run = k::loft(&secs, &k::LoftOptions { solid: true, closed: false, start_points: Some(starts), ..Default::default() })?.shape;
        let tool = k::fuse(&run, &cone_less_ball(centre, [touch[0], touch[1], fz], None)?)?.shape;
        let on = |i: usize, c: DVec3, feet: [(usize, DVec3); 3]| (i, (c, edges[i].faces.map(|f| feet.iter().find(|(g, _)| *g == f).map_or(c, |x| x.1))));
        let y = edges[at[ka]].faces.iter().copied().find(|&f| f != x).unwrap_or(x);
        let ends = vec![
            on(at[ka], start.0, [(x, start.1[0]), (y, start.1[1]), (w, start.1[1])]),
            on(at[kb], centre, [(x, touch[0]), (z, fz), (w, touch[1])]),
            on(at[kc], centre, [(x, touch[0]), (z, fz), (w, touch[1])]),
        ];
        Ok((centre, at[ka], ends, tool))
    };
    for q in chain.iter().flat_map(|c| [c.start, c.end]) {
        if corners.iter().any(|(v, ..)| near(*v, q)) {
            continue;
        }
        let at: Vec<usize> = chain.iter().enumerate().filter(|(_, c)| near(c.start, q) || near(c.end, q)).map(|(i, _)| i).collect();
        if at.len() < 3 {
            continue;
        }
        // (An asymmetric round's three faces have no one ball.)
        if rr[0] != rr[1] {
            return Err(fail("rounds meeting three at a corner"));
        }
        let mut fs: Vec<usize> = at.iter().flat_map(|&i| edges[i].faces).collect();
        fs.sort_unstable();
        fs.dedup();
        if at.len() != 3 || fs.len() != 3 || at.iter().any(|&i| !edges[i].straight || !edges[i].convex) || fs.iter().any(|&f| !faces[f].is_planar()) {
            let (centre, first, ends, tool) = curved_corner(q, &at)?;
            for (i, end) in ends {
                taken[i] += (end.0 - q).dot(out_of(i, q)?).max(0.0);
                if taken[i] > chain[i].length * (1.0 + 1e-9) {
                    return Err(fail("rounds meeting three at a corner"));
                }
                corner_ends.push((chain[i].index, q, end));
            }
            if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
                eprintln!("ball corner at {:?}: ball {:?}, tool volume {:?}", q * 1e3, centre * 1e3, tool.volume().map(|v| v * 1e9));
            }
            corner_tools.push(tool);
            corners.push((q, centre, first));
            continue;
        }
        let normals = fs.iter().map(|&f| faces[f].normal_at_point(q)).collect::<Result<Vec<_>, _>>()?;
        let m = glam::DMat3::from_cols(normals[0], normals[1], normals[2]).transpose();
        if m.determinant().abs() < 1e-6 {
            return Err(fail("rounds meeting three at a corner"));
        }
        let centre = q + m.inverse() * DVec3::splat(-r);
        if !shape.classify_point(centre, scale * 1e-9).is_ok_and(|k| k == k::PointClass::Inside) {
            return Err(fail("rounds meeting three at a corner"));
        }
        let foot = |f: usize| centre + normals[fs.iter().position(|&g| g == f).unwrap_or(0)] * r;
        // Each edge's point on the plane through the ball square to it.
        let mut on_edge = [DVec3::ZERO; 3];
        for (k, &i) in at.iter().enumerate() {
            let far = if near(chain[i].start, q) { chain[i].end } else { chain[i].start };
            let d = (far - q).normalize();
            let s = (centre - q).dot(d);
            taken[i] += s;
            if s <= 0.0 || s >= (far - q).length() || taken[i] > (far - q).length() * (1.0 + 1e-9) {
                return Err(fail("rounds meeting three at a corner"));
            }
            on_edge[k] = q + d * s;
        }
        let quad = |pts: [DVec3; 4]| -> FResult<Shape> {
            let sides = (0..4).map(|k| k::make_line(pts[k], pts[(k + 1) % 4])).collect::<Result<Vec<_>, _>>()?;
            Ok(k::make_face_from_wire(&k::make_wire(&sides)?, true)?)
        };
        let mut sides = Vec::new();
        for (k, &i) in at.iter().enumerate() {
            let [a, b] = edges[i].faces;
            sides.push(quad([on_edge[k], foot(a), centre, foot(b)])?);
            // The face the edge ends on, holding the other two.
            let opp = fs.iter().copied().find(|f| !edges[i].faces.contains(f)).ok_or_else(|| fail("rounds meeting three at a corner"))?;
            let others: Vec<usize> = (0..3).filter(|&o| o != k).collect();
            sides.push(quad([q, on_edge[others[0]], foot(opp), on_edge[others[1]]])?);
        }
        let cell = k::sew(&sides, scale * 1e-9, true)?.shape;
        if !cell.volume().is_ok_and(|v| v > 0.0) {
            return Err(fail("rounds meeting three at a corner"));
        }
        // (Its poles and seam a quarter turn and more from the corner: no edge of theirs across the patch, live's.)
        let toward = (q - centre).normalize();
        let ball = k::make_sphere(&k::Plane::new(centre, toward.any_orthonormal_vector(), -toward), r, std::f64::consts::TAU)?;
        corner_tools.push(k::cut(&cell, &ball)?.shape);
        corners.push((q, centre, at[0]));
    }
    let corner_at = |q: DVec3| corners.iter().find(|(v, ..)| near(*v, q)).map(|(_, c, _)| *c);
    // The ball at a chain vertex shared by two edges; None at a free end. On `own`: the edges there, forked for the edge
    // asking (both edges ask, each on its thread: one support's last foot shared made c2-surf-workshop-knifehandle's
    // Fillet 2 tip run-on stop a step short in one regeneration in five).
    // The ball touching all three faces where two concave rounds meet whose other faces meet at an angle: each round
    // ends square to its edge at the vertex, runs on past it to that ball, and the common of the two run-ons is the
    // corner (their crease the rounds' own intersection, live's four faces for c2-impeller-loft's Fillet Stevenrohr zum
    // Halter). None at any other vertex.
    let mitre_at = |own: &[(usize, BallEdge)], q: DVec3| -> FResult<Option<Mitre>> {
        let at: Vec<(usize, DVec3)> = chain.iter().enumerate().filter_map(|(i, c)| if near(c.start, q) { Some((i, tangent_dir(c, true).map(|t| -t))) } else if near(c.end, q) { Some((i, tangent_dir(c, false))) } else { None }).map(|(i, out)| out.map(|o| (i, o))).collect::<FResult<_>>()?;
        let [(i, out_i), (j, out_j)] = at[..] else { return Ok(None) };
        let (Some(ei), Some(ej)) = (own.iter().find(|x| x.0 == i).map(|x| &x.1), own.iter().find(|x| x.0 == j).map(|x| &x.1)) else { return Ok(None) };
        if ei.convex || ej.convex || rr[0] != rr[1] {
            return Ok(None);
        }
        // (The two other faces at an angle there: tangent ones are [`tangency_ball`]'s.)
        let other = |e: &BallEdge, o: &BallEdge| e.faces.iter().copied().find(|f| !o.faces.contains(f));
        let (Some(fa), Some(fb)) = (other(ei, ej), other(ej, ei)) else { return Ok(None) };
        let (Ok(na), Ok(nb)) = (faces[fa].normal_at_point(q), faces[fb].normal_at_point(q)) else { return Ok(None) };
        if na.normalize().dot(nb.normalize()).abs() > 1.0 - 1e-6 {
            return Ok(None);
        }
        // (Past the vertex along both edges: an outside corner; inside one the rounds overlap and share a ball.)
        Ok(three_face_ball([ei, ej], q, r, scale).filter(|c| (*c - q).dot(out_i) > 0.0 && (*c - q).dot(out_j) > 0.0).map(|c| (c, [(i, fb), (j, fa)])))
    };
    let junction = |own: &[(usize, BallEdge)], q: DVec3, asking: &BallEdge| -> FResult<Option<(DVec3, [DVec3; 2])>> {
        let at: Vec<(usize, bool)> = chain.iter().enumerate().filter_map(|(i, c)| if near(c.start, q) { Some((i, true)) } else if near(c.end, q) { Some((i, false)) } else { None }).collect();
        if at.len() != 2 {
            return Ok(None);
        }
        let (i, is_start) = at.iter().copied().find(|(i, _)| edges[*i].straight).unwrap_or(at[0]);
        let j = if at[0].0 == i { at[1].0 } else { at[0].0 };
        let edge = |n: usize| own.iter().find(|x| x.0 == n).map(|x| &x.1).ok_or_else(|| fail("a chain vertex's edge not forked"));
        let (ei, ej) = (edge(i)?, edge(j)?);
        if mitre_at(own, q)?.is_some() {
            return Ok(None);
        }
        // Two asymmetric rounds at an outside corner share no ball: each rolls on past it, their mitre where they cross
        // (live USER-FLOW-3's Fillet 1: one edge from the top's corner to the loft's own edge).
        if rr[0] != rr[1] && ei.convex && ej.convex {
            let (a, b) = (tangent_dir(&chain[at[0].0], at[0].1)?, tangent_dir(&chain[at[1].0], at[1].1)?);
            if a.dot(b).abs() < 0.9998 {
                return Ok(None);
            }
        }
        if rr[0] != rr[1] {
            if let Some(b) = tangency_ball(shape, ef, [ei, ej], q, ei.radii(rr), scale)? {
                return Ok(Some(b));
            }
            return Ok(Some(rolling_ball(q, tangent_dir(&chain[i], is_start)?, &ei.sup, ei.radii(rr), q + ei.inward * r)?));
        }
        // Two concave rounds meeting at an inside corner (walls at an angle, the ball before the vertex along both
        // edges): the ball touching the three faces, each round's own contacts on it (live c2-impeller-loft's Fillet
        // Ansaugflansch zum Gehaeuse where the flange's face meets the tube).
        let out = |n: usize, start: bool| -> FResult<DVec3> { if start { Ok(-tangent_dir(&chain[n], true)?) } else { tangent_dir(&chain[n], false) } };
        let j_start = at.iter().find(|x| x.0 == j).is_some_and(|x| x.1);
        let (out_i, out_j) = (out(i, is_start)?, out(j, j_start)?);
        if !ei.convex && !ej.convex && out_i.dot(out_j) > -0.9998
            && let Some(c) = three_face_ball([ei, ej], q, r, scale).filter(|c| (*c - q).dot(out_i) < 0.0 && (*c - q).dot(out_j) < 0.0)
        {
            return Ok(Some((c, [asking.sup[0].foot(c)?.0, asking.sup[1].foot(c)?.0])));
        }
        // (Walked along their walls' common edge tangent to either wall, touching the other on that edge where the walls
        // meet at a crease: each round's own, the balls between rolling round that edge (see `crease`).)
        let on_both = |c: DVec3| [ei, ej].iter().all(|e| e.sup.iter().all(|s| s.fresh_foot(c).is_ok_and(|(x, _)| ((x - c).length() - r).abs() < r * 1e-3)));
        let mut balls = Vec::new();
        for pair in [[ei, ej], [ej, ei]] {
            if let Some(b) = tangency_ball(shape, ef, pair, q, pair[0].radii(rr), scale)?.filter(|b| on_both(b.0)) {
                balls.push((pair[0].faces, b));
            }
        }
        if let Some((_, b)) = balls.iter().find(|x| x.0 == asking.faces).or(balls.first()) {
            return Ok(Some((b.0, [asking.sup[0].fresh_foot(b.0)?.0, asking.sup[1].fresh_foot(b.0)?.0])));
        }
        let ball = rolling_ball(q, tangent_dir(&chain[i], is_start)?, &ei.sup, ei.radii(rr), q + ei.inward * r)?;
        // At a sharp outside corner whose faces no one ball touches (one narrower than the round, a slot beside it), both
        // rounds roll on past it, their mitre where they cross (asm-infento-subs f0eedd's Fillet 3): ended on one's last
        // section, a wedge stays between their tools.
        if ei.convex && ej.convex && out_i.dot(out_j).abs() < 0.9998 && !on_both(ball.0) {
            return Ok(None);
        }
        // (Two edges in line on different faces: no ball touches all of them, one round would take the other's section.)
        if ei.convex && ej.convex && out_i.dot(out_j) < -0.9998 && !on_both(ball.0) && !meet_in_line([ei, ej], q, out_i, rr) {
            return Err(fail("edges in line on different faces"));
        }
        Ok(Some(ball))
    };
    // Where two concave rounds' walls meet at a crease (each round's junction ball tangent to its own wall, touching the
    // other's on their common edge, apart): for the round whose ball is farther from the vertex, the other's ball, their
    // common edge, and the common face's index in its supports (c2-impeller-loft's transition faces meeting its loft
    // side: live's patches from x -0.36 to 2.6 on both sides).
    let crease = |own: &[(usize, BallEdge)], q: DVec3, asking: &BallEdge, mine: &(DVec3, [DVec3; 2])| -> FResult<Option<Crease>> {
        let at: Vec<usize> = chain.iter().enumerate().filter(|(_, c)| near(c.start, q) || near(c.end, q)).map(|(i, _)| i).collect();
        let [i, j] = at[..] else { return Ok(None) };
        let (Some(ei), Some(ej)) = (own.iter().find(|x| x.0 == i).map(|x| &x.1), own.iter().find(|x| x.0 == j).map(|x| &x.1)) else { return Ok(None) };
        let other = if ei.faces == asking.faces { ej } else { ei };
        if ei.convex || ej.convex || other.faces == asking.faces {
            return Ok(None);
        }
        let Some(common) = asking.faces.iter().position(|f| other.faces.contains(f)) else { return Ok(None) };
        let Some(wall) = other.faces.iter().copied().find(|f| !asking.faces.contains(f)) else { return Ok(None) };
        let Some(theirs) = tangency_ball(shape, ef, [other, asking], q, other.radii(rr), scale)? else { return Ok(None) };
        if (theirs.0 - mine.0).length() < r * 1e-3 || (theirs.0 - q).length() >= (mine.0 - q).length() {
            return Ok(None);
        }
        let Some(seam) = seam_edge(shape, ef, [asking.faces[1 - common], wall], q, scale) else { return Ok(None) };
        // (Its contacts in the asking edge's order: the common face's, and the crease's point for its wall's.)
        let oc = usize::from(other.faces[1] == asking.faces[common]);
        let mut touch = [theirs.1[1 - oc]; 2];
        touch[common] = theirs.1[oc];
        Ok(Some(((theirs.0, touch), seam, common)))
    };
    // (A line (its length its chord's) between faces extruded along it (planes, a cylinder about a parallel axis, a
    // concave edge's): its ball's section the same all along, one section extruded; c2-surf-workshop-knifehandle's
    // Fillet 3 lofted it, the loft's caps invalid.)
    let prism_of = |c: &ChainEdge, e: &BallEdge| {
        let along = (c.end - c.start).normalize();
        e.straight
            || ((c.length - (c.end - c.start).length()).abs() <= c.length * 1e-9
                && e.sup.iter().all(|s| match s {
                    Support::Plane { .. } => true,
                    Support::Extruded { d, .. } => d.dot(along).abs() > 1.0 - 1e-9,
                    Support::Cylinder { a, .. } => !e.convex && a.dot(along).abs() > 1.0 - 1e-9,
                    _ => false,
                }))
    };
    // Where two concave prism rounds meet at a corner: the three-face ball and the other round's way out of the
    // vertex. Equal cylinders whose axes cross at that ball meet in the plane halfway between them, each run on past it
    // and cut there (live c2-impeller-loft's #38 tube round on to the flange's wall, x -40, not capped at x -37).
    // (Also, past a mitre, the other round's wall where it is a plane: a point on it and its normal into the air.)
    let prism_corner = |own: &[(usize, BallEdge)], me: usize, q: DVec3| -> FResult<Option<PrismCorner>> {
        let at: Vec<(usize, bool)> = chain.iter().enumerate().filter_map(|(i, c)| if near(c.start, q) { Some((i, true)) } else if near(c.end, q) { Some((i, false)) } else { None }).collect();
        let [(i, i_start), (j, j_start)] = at[..] else { return Ok(None) };
        let ((me, me_start), (other, other_start)) = if i == me { ((i, i_start), (j, j_start)) } else if j == me { ((j, j_start), (i, i_start)) } else { return Ok(None) };
        let (Some(em), Some(eo)) = (own.iter().find(|x| x.0 == me).map(|x| &x.1), own.iter().find(|x| x.0 == other).map(|x| &x.1)) else { return Ok(None) };
        if em.convex || eo.convex || !prism_of(&chain[me], em) || !prism_of(&chain[other], eo) {
            return Ok(None);
        }
        let out = |n: usize, start: bool| -> FResult<DVec3> { if start { Ok(-tangent_dir(&chain[n], true)?) } else { tangent_dir(&chain[n], false) } };
        let (out_m, out_o) = (out(me, me_start)?, out(other, other_start)?);
        if out_m.dot(out_o).abs() > 0.9998 {
            return Ok(None);
        }
        // (Before the vertex along both (an inside corner) or past it along both (a mitre).)
        let wall = eo.faces.iter().position(|f| !em.faces.contains(f)).and_then(|k| match eo.sup[k] {
            Support::Plane { o, n } => Some((o, n)),
            _ => None,
        });
        Ok(three_face_ball([em, eo], q, r, scale)
            .filter(|c| ((*c - q).dot(out_m) < 0.0) == ((*c - q).dot(out_o) < 0.0))
            .map(|c| (c, out_o, (c - q).dot(out_m) > 0.0, wall.map(|(o, n)| (c - n * (c - o).dot(n), n)))))
    };
    // A section off the part: its corners and their middle outside.
    let pbox = shape.bounding_box(false)?;
    let off = |wire: &Shape| -> FResult<bool> {
        let out = |p: DVec3| !(pbox.min.cmple(p).all() && p.cmple(pbox.max).all()) || shape.classify_point(p, scale * 1e-9).is_ok_and(|k| k == k::PointClass::Outside);
        let corners: Vec<DVec3> = wire.vertices().iter().filter_map(|v| v.vertex_point().ok()).collect();
        Ok(!corners.is_empty() && corners.iter().all(|p| out(*p)) && out(corners.iter().sum::<DVec3>() / corners.len() as f64))
    };
    // Each edge's tool on its own (in parallel: c2-hunting-knife's six lofts took 200 ms one after another).
    // A ball's tool: made (a line's extrusion, an arc's revolution), or its sections to loft once every edge's are known
    // good (a bad one declines the round before any loft).
    enum Ball {
        Tool(Shape),
        /// A line's round and its run on past mitred ends.
        Ran(Shape, Shape),
        Loft(Vec<Shape>, bool, Vec<DVec3>, usize, f64, Box<Ends>, Runs, Left),
    }
    // (Where its balls roll onto faces beside the edge's own: the sections each support run ends at, and each section's faces.)
    type Runs = (Vec<usize>, Vec<[usize; 2]>);
    // (Past each mitred end: the sections the ball rolls on with, and their starts.)
    type Ends = [Option<(Vec<Shape>, Vec<DVec3>)>; 2];
    // (A ball rolled onto a face beside the edge: its supports, the face, its centre, its touch points.)
    type Onto = ([Support; 2], usize, DVec3, [DVec3; 2]);
    // (`folds`: a ball behind the last one is skipped as over a bump; none where most of the edge's balls are, the edge
    // then built again without (cli-draft-hang's Fillet 4: 39 of 40 skipped, its round tried on to 3.1 s from 1.1).)
    let build = |c: &ChainEdge, e: &BallEdge, own: &[(usize, BallEdge)], folds: bool| -> FResult<Option<Ball>> {
        halt()?;
        let corner_end = |q: DVec3| corner_ends.iter().find(|(i, v, _)| *i == c.index && near(*v, q)).map(|(.., e)| *e);
        let on_face = |g: usize, x: DVec3| k::point_distances(&[x], &faces[g]).is_ok_and(|d| d[0] < r * 1e-3);
        // (The faces beside support `j`'s.)
        let beside = |j: usize| -> Vec<usize> {
            let mut gs: Vec<usize> = ef.iter().filter(|fs| fs.contains(&(e.faces[j] as u32))).flatten().map(|&g| g as usize).filter(|g| !e.faces.contains(g)).collect();
            gs.sort_unstable();
            gs.dedup();
            gs
        };
        // (A junction's ball with a contact off its sphere is none: c2-impeller-loft's blade tip, a foot on its U-shaped
        // loft side gone round to the tube end, 145 mm from the centre. A convex round's then touches a face beside that
        // one: c2-surf-workshop-britatap's Fillet 1, where its two mirrored bridge patches meet.)
        type Rolled = (DVec3, [DVec3; 2]);
        let touching = |b: &Rolled, j: usize| rr.iter().any(|x| ((b.1[j] - b.0).length() - x).abs() < r * 1e-3);
        let ball = |b: Option<Rolled>, q: DVec3| -> FResult<Option<Rolled>> {
            let Some(b) = b else { return Ok(None) };
            let Some(j) = (0..2).find(|&j| !touching(&b, j)) else { return Ok(Some(b)) };
            if !e.convex {
                return Ok(None);
            }
            // (Square to the same edge for both rounds meeting there: their tools share that section's plane.)
            let Some(first) = chain.iter().find(|x| near(x.start, q) || near(x.end, q)) else { return Ok(None) };
            let (t, inward) = (tangent_dir(first, near(first.start, q))?, e.sup[j].fresh_foot(b.1[j])?.1);
            for g in beside(j) {
                let Ok(sg) = Support::of(&faces[g], b.1[j], inward) else { continue };
                let sup = if j == 0 { [sg, e.sup[1].fresh()] } else { [e.sup[0].fresh(), sg] };
                if let Ok(x) = rolling_ball(q, t, &sup, e.radii(rr), b.0)
                    && touching(&x, 0)
                    && touching(&x, 1)
                    && on_face(g, x.1[j])
                {
                    return Ok(Some(x));
                }
            }
            Ok(None)
        };
        let ends = [
            match corner_end(c.start) {
                Some(j) => Some(j),
                None => ball(junction(own, c.start, e)?, c.start)?,
            },
            match corner_end(c.end) {
                Some(j) => Some(j),
                None => ball(junction(own, c.end, e)?, c.end)?,
            },
        ];
        let mitres = [mitre_at(own, c.start)?.map(|m| m.0), mitre_at(own, c.end)?.map(|m| m.0)];
        // (A mitred round's sections a little into its faces: its tool and the corner's cross the part's faces rather
        // than lying along free-form ones to some um, which no Boolean fuses.)
        let free = !sides_on_faces && !e.convex && e.sup.iter().any(|s| matches!(s, Support::Nurbs { .. }));
        let deep = if mitres.iter().any(Option::is_some) || free { 0.05 * r } else { 0.0 };
        let outs = [-tangent_dir(c, true)?, tangent_dir(c, false)?];
        let rolls_on = |end: usize| e.convex && ends[end].is_none() && corner_at(if end == 0 { c.start } else { c.end }).is_none() && !tangent_continues(shape, if end == 0 { c.start } else { c.end }, outs[end], c.index);
        let rolls_on_free = |q: DVec3| (near(q, c.start) && ends[0].is_none() && mitres[0].is_none()) || (near(q, c.end) && ends[1].is_none() && mitres[1].is_none());
        if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
            eprintln!("ball edge {}: convex {} straight {} {:?} -> {:?} junctions {} {} rolls on {} {}", c.index, e.convex, e.straight, c.start * 1e3, c.end * 1e3, ends[0].is_some(), ends[1].is_some(), rolls_on(0), rolls_on(1));
        }
        if prism_of(c, e) {
            // (Along a cylinder support's axis where there is one: the edge's chord 3e-7 rad off it made c2-impeller-
            // loft's #38 tube round a swept face, live's a cylinder.)
            let chord = (c.end - c.start).normalize();
            let d = e.sup.iter().find_map(|s| if let Support::Cylinder { a, .. } = s { Some(if a.dot(chord) < 0.0 { -*a } else { *a }) } else { None }).unwrap_or(chord);
            let ball = |q: DVec3| rolling_ball(q, d, &e.sup, e.radii(rr), q + e.inward * r);
            // (Its contacts exactly square to the extrusion, the junction ball's too: an arc 0.3 um off it extrudes as a swept
            // surface, live's round a cylinder.)
            let section = |q: DVec3| -> FResult<(Shape, DVec3)> {
                let (c, t) = ball(q)?;
                ball_section(c, t.map(|x| x - d * (x - c).dot(d)), &e.sup, e.radii(rr), kind)
            };
            // Run on past a free end until the section is off the part.
            let mut ext = [0.0f64; 2];
            for end in 0..2 {
                if !rolls_on(end) {
                    continue;
                }
                let q = if end == 0 { c.start } else { c.end };
                for k in 1..=12 {
                    ext[end] = 0.5 * r * k as f64;
                    if off(&section(q + outs[end] * ext[end])?.0)? {
                        break;
                    }
                }
            }
            // A concave edge's free end on planes it runs into: run on and trimmed by them (live's round ends on the
            // asm-scissor-lift's chamfer, not square to its edge sticking out past it).
            let walls = concave_end_walls(c, e, &ends, &outs, &ef[c.index], faces, scale * 1e-9);
            for (end, w) in walls.iter().enumerate() {
                if !w.is_empty() {
                    ext[end] = 4.0 * r;
                }
            }
            for end in 0..2 {
                let q = if end == 0 { c.start } else { c.end };
                if !e.convex && walls[end].is_empty() && ends[end].is_none() && corner_at(q).is_none() && mitres[end].is_none() {
                    ext[end] = leaning_wall_reach(&section(q)?.0, q, outs[end], &ef[c.index], faces, scale * 1e-9)?.min(4.0 * r);
                }
            }
            let me = chain.iter().position(|x| x.index == c.index).ok_or_else(|| fail("a chain edge not in its chain"))?;
            let inside = [prism_corner(own, me, c.start)?, prism_corner(own, me, c.end)?];
            // From the ball at its start to the one at its end (a junction's ball off the vertex's plane).
            let s0 = match (&ends[0], corner_at(c.start)) {
                _ if inside[0].is_some() => inside[0].map_or(0.0, |(centre, ..)| (centre - c.start).dot(d) - 2.0 * r),
                (Some(j), _) => (j.0 - c.start).dot(d),
                (None, Some(centre)) => (centre - c.start).dot(d),
                (None, None) => -ext[0],
            };
            let s1 = match (&ends[1], corner_at(c.end)) {
                _ if inside[1].is_some() => inside[1].map_or(0.0, |(centre, ..)| (centre - c.start).dot(d) + 2.0 * r),
                (Some(j), _) => (j.0 - c.start).dot(d),
                (None, Some(centre)) => (centre - c.start).dot(d),
                (None, None) => (c.end - c.start).dot(d) + ext[1],
            };
            let (first, _) = match &ends[0] {
                Some(j) if inside[0].is_none() => ball_section_as(&(j.0, j.1.map(|x| x - d * (x - j.0).dot(d))), ball(c.start + d * s0)?.1, &e.sup, e.radii(rr), kind)?,
                _ => section(c.start + d * s0)?,
            };
            let tool = k::extrude(&k::make_face_from_wire(&first, true)?, d * (s1 - s0))?.shape;
            let tool = trim_by_walls(tool, walls.iter().flatten(), r)?;
            // (At an inside corner cut only where the other round's balls roll: past its round, below the plane wall here,
            // the run on is the corner's, live's tube round down to the flange's wall. Past a mitre all of it in front of
            // the other's wall (off the part); behind it the run on fills the corner (#38's flange rim at x -40).)
            let mut tool = tool;
            for (centre, theirs, mitre, wall, out) in inside.iter().zip(outs).filter_map(|(m, out)| m.map(|(c, t, mitre, wall)| (c, t, mitre, wall, out))) {
                let half = half_space((centre, (out - theirs).normalize()), r)?;
                let beyond = match (mitre, wall) {
                    (true, Some(w)) => k::common(&half, &half_space(w, r)?)?.shape,
                    (true, None) => half,
                    (false, _) => k::common(&k::make_cylinder(&k::Plane::from_normal(centre + theirs * (2.0 * r), -theirs), r, 40.0 * r, std::f64::consts::TAU)?, &half)?.shape,
                };
                tool = k::cut(&tool, &beyond)?.shape;
            }
            let mitres = [mitres[0].filter(|_| inside[0].is_none()), mitres[1].filter(|_| inside[1].is_none())];
            if mitres.iter().all(Option::is_none) {
                return Ok(Some(Ball::Tool(tool)));
            }
            // Past a mitred end: the round run on a quarter radius past the three-face ball (its run on, kept where
            // its partner's is too).
            let r0 = mitres[0].map_or(s0, |tri| (tri - c.start).dot(d) - 0.25 * r);
            let r1 = mitres[1].map_or(s1, |tri| (tri - c.start).dot(d) + 0.25 * r);
            let ran = k::extrude(&k::make_face_from_wire(&section(c.start + d * r0)?.0, true)?, d * (r1 - r0))?.shape;
            return Ok(Some(Ball::Ran(tool, ran)));
        }
        let info = c.shape.edge_info()?;
        // An arc between a plane square to its axis and a cylinder about it: the balls' centres run round that axis, the
        // round a torus (live's; a loft only approximates it): the section revolved.
        if let k::Curve::Circle { center, axis, .. } = info.curve
            && coaxial_supports(&e.sup, center, axis.normalize(), scale)
        {
            let t0 = tangent_dir(c, true)?;
            let a = {
                let a = axis.normalize();
                if a.dot((c.start - center).cross(t0)) < 0.0 { -a } else { a }
            };
            let closed = near(c.start, c.end);
            // The point and travel direction `phi` round the axis from the edge's start.
            let at = |phi: f64| {
                let q = rotate(c.start, center, a, phi);
                (q, a.cross(q - center).normalize())
            };
            let ball = |phi: f64| {
                let (q, t) = at(phi);
                rolling_ball(q, t, &e.sup, e.radii(rr), q + e.inward * r)
            };
            let angle_of = |v: DVec3| {
                let v0 = c.start - center;
                let (x, y) = (v0 - a * v0.dot(a), v - center - a * (v - center).dot(a));
                a.dot(x.cross(y)).atan2(x.dot(y))
            };
            let span = if closed { std::f64::consts::TAU } else { angle_of(c.end).rem_euclid(std::f64::consts::TAU) };
            // Run on past a free end until the section is off the part.
            let (centre0, _) = ball(0.0)?;
            let reach = ((centre0 - center) - a * (centre0 - center).dot(a)).length().max(r);
            let mut ext = [0.0f64; 2];
            for (end, e_end) in ext.iter_mut().enumerate() {
                if closed || !rolls_on(end) {
                    continue;
                }
                for k in 1..=12 {
                    *e_end = 0.5 * r * k as f64 / reach;
                    let phi = if end == 0 { -*e_end } else { span + *e_end };
                    let (cb, tb) = ball(phi)?;
                    if off(&ball_section(cb, tb, &e.sup, e.radii(rr), kind)?.0)? {
                        break;
                    }
                }
            }
            // From the ball at its start to the one at its end (a junction's ball off the vertex's plane).
            let phi0 = match &ends[0] {
                Some(j) => angle_of(j.0),
                None => -ext[0],
            };
            let phi1 = match &ends[1] {
                Some(j) => {
                    let p = angle_of(j.0);
                    if p < phi0 + 1e-9 { p + std::f64::consts::TAU } else { p }
                }
                None => span + ext[1],
            };
            let (first, _) = match &ends[0] {
                Some(j) => ball_section_as(j, ball(phi0)?.1, &e.sup, e.radii(rr), kind)?,
                None => {
                    let (cb, tb) = ball(phi0)?;
                    ball_section(cb, tb, &e.sup, e.radii(rr), kind)?
                }
            };
            let tool = k::revolve(&k::make_face_from_wire(&first, true)?, center, a, if closed { std::f64::consts::TAU } else { phi1 - phi0 })?.shape;
            if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
                eprintln!("ball torus: {:.4} rad from {:.4}: valid {} volume {:?}", phi1 - phi0, phi0, tool.is_valid(), tool.volume());
            }
            return Ok(Some(Ball::Tool(tool)));
        }
        // (Round a closed edge the direct build's stations by length and turn: at even parameters of a spline that runs slow
        // through its turns they crowd there, and the loft strayed 2 mm off its walls between the others; at even lengths a
        // tight corner had too few.)
        let lengths = if sides_on_faces && near(c.start, c.end) { Some(lengths_and_turns_along(&c.shape, info.first_param, info.last_param)?) } else { None };
        let at = |f: f64| -> FResult<(DVec3, DVec3)> {
            let f = if c.forward { f } else { 1.0 - f };
            let t = info.first_param + (info.last_param - info.first_param) * lengths.as_ref().map_or(f, |l| at_length(l, f));
            Ok((c.shape.point_at(t)?, c.shape.tangent_at(t)?.normalize()))
        };
        let mut turn = 0.0;
        let mut prev = at(0.0)?.1;
        for i in 1..=32 {
            let t = at(i as f64 / 32.0)?.1;
            turn += prev.dot(t).clamp(-1.0, 1.0).acos();
            prev = t;
        }
        let closed = near(c.start, c.end);
        // (A section per 0.1 rad of turn: the knife's R3.5 tip within 1e-6 mm of its balls.)
        // (An asymmetric round's thrice as many: its neighbour past a corner crosses the faces' edge where the round only
        // grazes it, 1.7 um off there moving the crossing 23 um, live USER-FLOW-3's Fillet 1.)
        // (So has one along a torus: climbing a boss's round the ball turns far more than the edge does; at one per 0.1
        // rad the loft wandered 42 um between its sections, at four times as many 0.2 um.)
        let finer = if e.sup.iter().any(|s| matches!(s, Support::Torus { .. })) { 4 } else if rr[0] != rr[1] { 3 } else { 1 };
        let finer = if lengths.is_some() { 2 * finer } else { finer };
        let n = ((turn / 0.1).ceil() as usize).clamp(8, 240) * finer;
        let (mut secs, mut starts, mut centres): (Vec<Shape>, Vec<DVec3>, Vec<DVec3>) = (Vec::new(), Vec::new(), Vec::new());
        let (mut centres_at, mut folded, mut bridged): (Vec<DVec3>, usize, usize) = (Vec::new(), 0, 0);
        let mut last_kept: Option<(f64, DVec3, [DVec3; 2], [Support; 2])> = None;
        // (A closed edge's first station is a quarter round from its start: the ball guessed there from the supports'
        // normals, not the edge's middle's (c2-rings-loft's Fillet 1 at 9.6 mm: a bore's ellipse, the guess on its axis).)
        let mut guess = match closed {
            true => {
                let p = at(0.25)?.0;
                let (n0, n1) = (e.sup[0].foot(p)?.1, e.sup[1].foot(p)?.1);
                p + (n0 + n1).normalize_or(e.inward) * r
            }
            false => at(0.0)?.0 + e.inward * r,
        };
        let fs = &ef[c.index];
        let end_plane = |q: DVec3, out: DVec3| -> Option<DVec3> {
            if !rolls_on_free(q) {
                return None;
            }
            faces.iter().enumerate().filter(|(i, f)| !fs.contains(&(*i as u32)) && f.vertices().iter().any(|v| v.vertex_point().is_ok_and(|p| near(p, q)))).find_map(|(_, f)| match f.face_surface() {
                Ok(k::Surface::Plane(pl)) if pl.unit_normal().dot(out).abs() > 0.98 => Some(pl.unit_normal()),
                _ => None,
            })
        };
        let end_planes = [end_plane(c.start, outs[0]), end_plane(c.end, outs[1])];
        // (An end at a junction's ball: the stations run to where that ball's plane crosses the edge, not to the vertex:
        // c2-curve-pattern-composite's R10 round over an R20 turn met its junction's ball short of the vertex, and the
        // loft doubled back over its last stations, its sides 0.3 mm past the turn's tangent line.)
        let reach = |j: &(DVec3, [DVec3; 2]), from: f64| -> f64 {
            let g = |f: f64| at(f).map(|(p, t)| (j.0 - p).dot(t));
            let (mut a, mut b) = (from, if from < 0.5 { from + 0.01 } else { from - 0.01 });
            let (Ok(mut ga), Ok(mut gb)) = (g(a), g(b)) else { return from };
            for _ in 0..40 {
                if (gb - ga).abs() < 1e-300 {
                    break;
                }
                let next = b - gb * (b - a) / (gb - ga);
                if !next.is_finite() || (next - from).abs() > 0.5 {
                    return from;
                }
                let Ok(gn) = g(next) else { return from };
                (a, ga, b, gb) = (b, gb, next, gn);
                if gb.abs() < scale * 1e-12 {
                    return b;
                }
            }
            from
        };
        let (f0, f1) = match closed {
            true => (0.0, 1.0),
            false => (ends[0].as_ref().map_or(0.0, |j| reach(j, 0.0)), ends[1].as_ref().map_or(1.0, |j| reach(j, 1.0))),
        };
        if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() && (f0 != 0.0 || f1 != 1.0) {
            eprintln!("ball loft: edge {} stations from {f0:.4} to {f1:.4} of it (junction balls)", c.index);
        }
        // (A concave edge between junction balls turning tighter than its balls' offset: the planes square to it lean
        // back past an end's ball. The balls from one junction's to the other's, their planes turning from the one ball's
        // to the other's: c2-impeller-loft's transition face, its round's centres 0.36 mm apart, its contact swept 3 mm.)
        let plane_of = |j: &(DVec3, [DVec3; 2])| (j.1[0] - j.0).cross(j.1[1] - j.0).normalize_or_zero();
        let chord = match (&ends[0], &ends[1]) {
            (Some(a), Some(b)) if !e.convex && !closed && (f1 - f0).abs() > 1e-9 => {
                let leans = (1..8).any(|i| {
                    at(f0 + (f1 - f0) * i as f64 / 8.0).is_ok_and(|(p, t)| {
                        let d = if c.forward { t } else { -t };
                        (a.0 - p).dot(d) > r * 1e-3 || (b.0 - p).dot(d) < -r * 1e-3
                    })
                });
                let d0 = at(f0).map(|(_, t)| if c.forward { t } else { -t });
                let (m0, m1) = (plane_of(a), plane_of(b));
                match d0 {
                    Ok(d0) if leans && m0 != DVec3::ZERO && m1 != DVec3::ZERO => {
                        let m0 = if m0.dot(d0) < 0.0 { -m0 } else { m0 };
                        let m1 = if m1.dot(m0) < 0.0 { -m1 } else { m1 };
                        Some((a.0, b.0, m0, m1))
                    }
                    _ => None,
                }
            }
            _ => None,
        };
        if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() && chord.is_some() {
            eprintln!("ball loft: edge {} balls turning from one junction ball's plane to the other's", c.index);
        }
        // (Its centre going back as its planes turn: sections square to the turn cross by its ball's top. One end's
        // section revolved instead, about the line through its ball square to both planes, up to the other's plane; the
        // end where the chain carries on tangentially, its neighbour's round met exactly: c2-impeller-loft's transition
        // faces, centres 0.34 mm apart while their contacts sweep 1.8 mm.)
        if let Some((a, b, m0, m1)) = chord
            && (b - a).dot(m0 + m1) < 0.0
            && m0.cross(m1).length() > 1e-9
        {
            let back = tangent_continues(shape, c.end, outs[1], c.index) && !tangent_continues(shape, c.start, outs[0], c.index);
            let (o, j, from, to) = if back { (b, &ends[1], m1, m0) } else { (a, &ends[0], m0, m1) };
            if let Some(j) = j {
                let (first, _) = ball_section_as(j, j.1, &e.sup, e.radii(rr), kind)?;
                let turn = from.dot(to).clamp(-1.0, 1.0).acos();
                let mut tool = k::revolve(&k::make_face_from_wire(&first, true)?, o, from.cross(to).normalize(), turn)?.shape;
                // (At its other end, where its ball meets the other round's round their walls' crease.)
                let (q, far) = if back { (c.start, &ends[0]) } else { (c.end, &ends[1]) };
                if let Some(far) = far
                    && let Some((theirs, seam, common)) = crease(own, q, e, far)?
                {
                    let (secs, starts) = crease_sections(&seam, [far, &theirs], &e.sup, common, r, kind)?;
                    let piece = k::loft_tool(&own_sections(&secs)?, false, &starts, false)?.shape;
                    if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
                        eprintln!("ball crease: edge {} {} sections to {:?}: valid {} volume {:?}", c.index, secs.len(), theirs.0 * 1e3, piece.is_valid(), piece.volume());
                    }
                    tool = k::fuse(&tool, &piece)?.shape;
                }
                if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
                    eprintln!("ball fan: edge {} revolved {turn:.4} rad about its {} ball: valid {} volume {:?}", c.index, if back { "end" } else { "start" }, tool.is_valid(), tool.volume());
                }
                return Ok(Some(Ball::Tool(tool)));
            }
        }
        let at = |f: f64| -> FResult<(DVec3, DVec3)> {
            match chord {
                Some((a, b, m0, m1)) => {
                    let w = (f - f0) / (f1 - f0);
                    Ok((a + (b - a) * w, (m0 * (1.0 - w) + m1 * w).normalize()))
                }
                None => at(f),
            }
        };
        // (A step a tenth of a radian of turn or a quarter radius along.)
        let n = chord.map_or(n, |(a, b, m0, m1)| {
            let turn = m0.dot(m1).clamp(-1.0, 1.0).acos() / 0.1;
            (turn.max((b - a).length() / (0.25 * r)).ceil() as usize).clamp(1, 240)
        });
        // A contact off its free-form face where the ball rolls on onto a face beside it, tangent to it across their
        // edge: the ball on that face there, each run of supports its own tool, the runs meeting in the section where
        // the contact crosses the edge (c2-surf-workshop-britatap's Fillet 1: live's round touches the bridge patches).
        let onto_beside = |j: usize, p: DVec3, t: DVec3, touch: DVec3, guess: DVec3, prefer: Option<usize>| -> FResult<Option<Onto>> {
            // (Past a torus's sharp rim: held on the rim, tangent to the other face alone, as live's (c2-impeller-loft's #43,
            // a boss's round cut off by its bolt's seat). Its section's sides stay on the faces.)
            if let Support::Torus { o, a, big, rims, .. } = &e.sup[j] {
                let at = round_the_tube(touch, *o, *a, *big);
                let Some(m) = rims.iter().min_by(|x, y| half_turn(at - x.at).abs().total_cmp(&half_turn(at - y.at).abs())) else {
                    return Ok(None);
                };
                let rim = Support::Circle { o: m.o, a: *a, r: m.r };
                let sup = if j == 0 { [rim, e.sup[1].forked()] } else { [e.sup[0].forked(), rim] };
                let (cg, tg) = rolling_ball(p, t, &sup, e.radii(rr), guess)?;
                return Ok(Some(([e.sup[0].forked(), e.sup[1].forked()], m.past, cg, tg)));
            }
            let inward = e.sup[j].foot(touch)?.1;
            let mut gs = beside(j);
            gs.sort_by_key(|&g| Some(g) != prefer);
            for g in gs {
                if !faces[g].normal_at_point(touch).is_ok_and(|m| m.normalize().dot(inward).abs() > 1.0 - 1e-4) {
                    continue;
                }
                let sg = Support::of(&faces[g], touch, inward)?;
                let sup = if j == 0 { [sg, e.sup[1].forked()] } else { [e.sup[0].forked(), sg] };
                let rolled = rolling_ball(p, t, &sup, e.radii(rr), guess);
                // (On the edge between two such faces, the first of them that the ball goes on onto: its foot there may not
                // be square to a hair, the mirrored patches of britatap's Fillet 1.)
                if let Ok((cg, tg)) = rolled
                    && (!sup[j].off_face(cg) || Some(g) == prefer && ((cg - tg[j]).length() - e.radii(rr)[j]).abs() < r * 1e-3 && on_face(g, tg[j]))
                    && (tg[j] - touch).length() < r
                {
                    return Ok(Some((sup, g, cg, tg)));
                }
            }
            Ok(None)
        };
        let step_f = if closed { 1.0 / n as f64 } else { (f1 - f0) / n as f64 };
        // (Where contact `j` crosses its face's edge between `from` and a station on: the section there, on its own supports;
        // none where it crosses at `from`'s station itself. No ball on them is one off its face: c2-impeller-loft's
        // transition face, its round's contact on the tube beside it from the first station on.)
        let crossing = |j: usize, from: f64, off_at_from: bool, guess: DVec3| -> FResult<Option<(Shape, DVec3)>> {
            let f_at = |w: f64| if closed { (from + step_f * w).rem_euclid(1.0) } else { from + step_f * w };
            let (mut lo, mut hi) = (0.0, 1.0);
            for _ in 0..30 {
                let mid = 0.5 * (lo + hi);
                let (q, tq) = at(f_at(mid))?;
                let off = rolling_ball(q, tq, &e.sup, e.radii(rr), guess).map_or(true, |(cq, _)| e.sup[j].off_face(cq));
                if off == off_at_from { lo = mid } else { hi = mid }
            }
            let on = if off_at_from { hi } else { lo };
            if on < 1e-6 {
                return Ok(None);
            }
            let (q, tq) = at(f_at(on))?;
            let (cx, tx) = rolling_ball(q, tq, &e.sup, e.radii(rr), guess)?;
            ball_section_deep(cx, tx, &e.sup, e.radii(rr), kind, deep).map(Some)
        };
        let mut breaks: Vec<usize> = Vec::new();
        let mut sec_on: Vec<[usize; 2]> = Vec::new();
        let mut station_on: Vec<([usize; 2], f64)> = Vec::new();
        let mut prev_touch: Option<[DVec3; 2]> = None;
        for k in 0..if closed { n } else { n + 1 } {
            halt()?;
            let f = if closed { (k as f64 / n as f64 + 0.25).fract() } else { f0 + (f1 - f0) * k as f64 / n as f64 };
            let (p, t) = at(f)?;
            // (At a free end on a plane nearly square to the edge, the ball in that plane: the round ends on it, not a
            // few um off it, c2-surf-workshop-knifehandle's blade end at x 15.4.)
            // (Along a line between junction balls, each section in its station's plane: planes through the contacts
            // there twisted the loft.)
            let plane = end_planes[if k == 0 { 0 } else { 1 }].filter(|_| !closed && (k == 0 || k == n)).or(chord.map(|_| t));
            let t = match plane {
                Some(n) => if n.dot(t) < 0.0 { -n } else { n },
                None => t,
            };
            // (A concave edge's free end where its faces turn tangent: the ball vanishes there, the loft packs its
            // stations toward the end and ends on the end point (asm-scissor-lift's tab ends at the plate).)
            let vanishing = !e.convex && !closed && ((k == 0 && ends[0].is_none() && mitres[0].is_none()) || (k == n && ends[1].is_none() && mitres[1].is_none()));
            // (Between junction balls the ball there, its contacts moved into its plane below: the transition face runs
            // on from the tube nearly round it, a ball rolled there took its far branch.)
            // (At a junction's station its ball where one rolled there lies near it: the transition face's far branch
            // 0.1 mm off, the next edge's round then starting from another ball than this one's ends on.)
            let junction_ball = match k {
                0 if !closed && !e.convex => ends[0].as_ref(),
                _ if k == n && !closed && !e.convex => ends[1].as_ref(),
                _ => None,
            };
            let rolled = match chord {
                Some(_) => e.sup[0].foot(p).and_then(|a| Ok((p, [a.0, e.sup[1].foot(p)?.0]))),
                None => match (rolling_ball(p, t, &e.sup, e.radii(rr), guess), junction_ball) {
                    (Ok(x), Some(j)) if plane.is_none() && (x.0 - j.0).length() < r => Ok(*j),
                    (rolled, _) => rolled,
                },
            };
            if vanishing && rolled.as_ref().map_or(true, |(_, touch)| (touch[0] - touch[1]).length() < r * 1e-3) {
                let fracs: &[f64] = if k == 0 { &[0.02, 0.1, 0.3, 0.6] } else { &[0.6, 0.3, 0.1, 0.02] };
                for &d in fracs {
                    let (q, tq) = at(if k == 0 { d / n as f64 } else { 1.0 - d / n as f64 })?;
                    // (A ball touching both faces almost at one point makes a loft that crosses itself at its end.)
                    if let Ok((cq, touch)) = rolling_ball(q, tq, &e.sup, e.radii(rr), guess)
                        && (touch[0] - touch[1]).length() >= r * 0.05
                        && let Ok((face, start)) = ball_section(cq, touch, &e.sup, e.radii(rr), kind)
                    {
                        guess = cq;
                        secs.push(face);
                        starts.push(start);
                    }
                }
                let at_end = if k == 0 { 0 } else { secs.len() };
                secs.insert(at_end, k::make_vertex(p)?);
                starts.insert(at_end, p);
                if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
                    eprintln!("ball concave: vanishing end at {:?} ({})", p, if rolled.is_ok() { "tiny" } else { "no ball" });
                }
                continue;
            }
            // (No ball on the faces as they are where its contact leaves its own face's surface: the ball on them carried
            // on past their edges, its contact then moved onto the face beside, live c2-impeller-loft's Fillet
            // Ansaugflansch zum Gehaeuse from the loft's transition faces onto its sides.)
            // (A ball leaping from the last one, its contact gone round its face's surface to a far part of it: none.)
            let leap = |x: &(DVec3, [DVec3; 2])| centres_at.last().is_some_and(|pb: &DVec3| (x.0 - guess).length() > r + 4.0 * (p - *pb).length());
            // (Round a closed foot a long step's ball can come out on the far side of a free-form wall's tight corner, and the
            // next ones follow it: one guessed at the edge itself instead, where that lies nearer.)
            let off_edge = |x: &(DVec3, [DVec3; 2])| (x.0 - p).length();
            let strays = closed && !e.convex && e.sup.iter().any(|s| matches!(s, Support::Nurbs { .. })) && rolled.as_ref().map_or(true, |x| leap(x) || off_edge(x) > 1.5 * r);
            let nearer = strays.then(|| ball_at_edge(p, t, &e.sup, e.radii(rr), e.inward * r).ok()).flatten();
            let nearer = nearer.filter(|(x, _)| rolled.as_ref().map_or(true, |was| off_edge(x) < off_edge(was) - 1e-6 * r)).map(|(x, feet)| {
                e.sup[0].set_last_foot(feet[0]);
                e.sup[1].set_last_foot(feet[1]);
                x
            });
            let is_nearer = nearer.is_some();
            let rolled = nearer.map_or(rolled, Ok);
            let rolled = rolled.and_then(|x| if !is_nearer && leap(&x) { Err(fail("a rolling ball leaps from the last one")) } else { Ok(x) });
            let mut carried = None;
            let rolled = rolled.or_else(|err| {
                let nat = [e.sup[0].natural(), e.sup[1].natural()];
                let got = match rolling_ball(p, t, &nat, e.radii(rr), guess) {
                    Ok(got) if !leap(&got) => got,
                    // (Nor there: the ball onto the face beside from the last station's contact.)
                    _ => {
                        let Some(pt) = prev_touch else { return Err(err) };
                        for (j, &ptj) in pt.iter().enumerate() {
                            if let Some((_, _, cg, tg)) = onto_beside(j, p, t, ptj, guess, None)?
                                && !leap(&(cg, tg))
                            {
                                carried = Some([j == 0, j == 1]);
                                return Ok((cg, tg));
                            }
                        }
                        return Err(err);
                    }
                };
                // (Both contacts on their faces: the ball as it is, the faces' own feet only lost on the way to it.)
                let offs = [nat[0].off_face(got.0), nat[1].off_face(got.0)];
                carried = offs.contains(&true).then_some(offs);
                Ok::<_, FeatureError>(got)
            });
            let (mut centre, mut touch) = rolled?;
            // (A ball off its own face behind the last one: the edge turns tighter than its balls' offset and the planes
            // square to it lean back over the face beside, c2-impeller-loft's transition face over its tube; the round
            // goes on from where its balls pass the last one.)
            if !e.convex
                && carried.is_some()
                && (closed || k < n)
                && plane.is_none()
                && let (Some(&b), Some(&pb)) = (centres.last(), centres_at.last())
                && (centre - b).dot((p - pb).normalize_or_zero()) < -r * 1e-6
            {
                folded += 1;
                continue;
            }
            let mut sup_k = None;
            let mut on = e.faces;
            let offs = carried.unwrap_or([e.sup[0].off_face(centre), e.sup[1].off_face(centre)]);
            if carried.is_some() && offs[0] == offs[1] {
                return Err(fail("no rolling ball fits"));
            }
            if offs[0] != offs[1] && plane.is_none() {
                let j = if offs[0] { 0 } else { 1 };
                // (Where the contact lies on the corner of two faces beside its own, the one it goes on onto: the
                // previous station's, or at the first the one half a step on.)
                let mut prefer = station_on.last().map(|(was, _)| was[j]).filter(|&g| g != e.faces[j]);
                if station_on.is_empty() {
                    let (q, tq) = at(if closed { (f + 0.5 * step_f).rem_euclid(1.0) } else { f + 0.5 * step_f })?;
                    let sup = [e.sup[0].forked(), e.sup[1].forked()];
                    if let Ok((cq, tq2)) = rolling_ball(q, tq, &sup, e.radii(rr), centre)
                        && sup[j].off_face(cq)
                        && let Some((_, g, ..)) = onto_beside(j, q, tq, tq2[j], cq, None)?
                    {
                        prefer = Some(g);
                    }
                }
                match onto_beside(j, p, t, touch[j], guess, prefer)? {
                    Some((sup, g, cg, tg)) => {
                        (centre, touch, on[j]) = (cg, tg, g);
                        sup_k = Some(sup);
                    }
                    None if carried.is_some() => {
                        return Err(fail("no rolling ball fits"));
                    }
                    None => {}
                }
            }
            // (A ball behind the last one along the edge: where the edge turns tighter than its balls' offset, the planes
            // square to it fold their path back over itself, c2-surf-workshop-knifehandle's Fillet 1 over its cap's top
            // bumps; the path goes on from where it passes the last ball.)
            if folds
                && e.convex
                && (closed || k < n)
                && plane.is_none()
                && let (Some(&b), Some(&pb)) = (centres.last(), centres_at.last())
                && (centre - b).dot((p - pb).normalize_or_zero()) < -r * 1e-6
            {
                guess = centre;
                folded += 1;
                continue;
            }
            let kept_sup = [e.sup[0].forked(), e.sup[1].forked()];
            if let Some(&(was, from)) = station_on.last()
                && was != on
            {
                let j = if was[0] != on[0] { 0 } else { 1 };
                if was[j] != e.faces[j] && on[j] != e.faces[j] {
                    return Err(fail("a rolling ball's contact crosses between faces beside its own"));
                }
                match crossing(j, from, was[j] != e.faces[j], guess)? {
                    Some((face, start)) => {
                        breaks.push(secs.len());
                        sec_on.push(e.faces);
                        secs.push(face);
                        starts.push(start);
                    }
                    None => breaks.push(secs.len() - 1),
                }
            }
            station_on.push((on, f));
            guess = centre;
            prev_touch = Some(touch);
            // (Its contacts there moved into the plane along the faces: the section lies on it, the plane trimmed along
            // it; their feet a few um off the plane left a wedge face, the blade end at x 15.4.)
            if plane.is_some() {
                for (q, s) in touch.iter_mut().zip(&e.sup) {
                    for _ in 0..20 {
                        *q = s.foot(*q - t * (*q - p).dot(t))?.0;
                    }
                    *q -= t * (*q - p).dot(t);
                }
            }
            // (A jump, found as it happens: the rest of the balls not rolled for nothing. A ball keeping pace with the edge
            // goes on: knifehandle's Fillet 1 past its cap's bump at 1.04 times the edge's step; c2-hunting-knife's Fillet
            // 8's at 2.5 and 3.2 times, two lofts then declined anyway.)
            let along = |c: DVec3, q: DVec3| c.length() / q.length().max(scale * 1e-9);
            if let ([.., a, b], [.., pa, pb]) = (centres.as_slice(), centres_at.as_slice())
                && (centre - *b).length() > 4.0 * (*b - *a).length() + scale * 1e-9
                && along(centre - *b, p - *pb) > 2.0 * along(*b - *a, *pb - *pa).max(1.0)
            {
                return Err(fail("the rolling balls jump along the edge"));
            }
            // (Not one far from this station's ball: the loft side's tip, the junction's ball on its U's other branch.)
            let shared = if closed { None } else if k == 0 { ends[0].as_ref() } else if k == n { ends[1].as_ref() } else { None };
            let shared = shared.filter(|j| (j.0 - centre).length() < r);
            // (A contact jumping over a bump of its face between two stations: the ball touching both sides of the bump
            // found between them, and the gap bridged by sections from it, its other contact held: live's corner patches,
            // c2-surf-workshop-knifehandle's Fillet 1 over its cap's top bumps.)
            if e.convex
                && plane.is_none()
                && sup_k.is_none()
                && shared.is_none()
                && let Some((fb, cb, tb, sb)) = &last_kept
                && let Some(j) = (0..2).find(|&j| {
                    let d = (touch[j] - tb[j]).length();
                    d > r && d > 1.5 * (centre - *cb).length()
                })
            {
                let span = if closed { (f - fb).rem_euclid(1.0) } else { f - fb };
                // (The ball rolled from one side's station toward the other's (`back`: from this one), its contact still
                // on its own side of the bump, how far clear of the other; none where it rolls no more or has gone over.
                // The other side's foot walked there from its station's ball, the projection kept on that side.)
                // (The bridging ball's centre, its contacts, the other side's foot.)
                type Bridge = (DVec3, [DVec3; 2], DVec3);
                let find = |back: bool| -> FResult<Option<Bridge>> {
                    let (nc, nt, ns, fc, ft, fs) = if back { (centre, touch, &kept_sup, *cb, *tb, sb) } else { (*cb, *tb, sb, centre, touch, &kept_sup) };
                    let far_foot = |x: DVec3| -> FResult<DVec3> {
                        let s = fs[j].forked();
                        let mut q = ft[j];
                        for i in 1..=10 {
                            q = s.foot(fc + (x - fc) * (i as f64 / 10.0))?.0;
                        }
                        Ok(q)
                    };
                    let clear = |w: f64| -> FResult<Option<(f64, DVec3, [DVec3; 2])>> {
                        let w = if back { 1.0 - w } else { w };
                        let (q, tq) = at(if closed { (fb + span * w).rem_euclid(1.0) } else { fb + span * w })?;
                        let s = [ns[0].forked(), ns[1].forked()];
                        let Ok((ca, ta)) = rolling_ball(q, tq, &s, e.radii(rr), nc) else { return Ok(None) };
                        if (ta[j] - nt[j]).length() > (ta[j] - ft[j]).length() {
                            return Ok(None);
                        }
                        Ok(Some(((ca - far_foot(ca)?).length() - e.radii(rr)[j], ca, ta)))
                    };
                    let (mut lo, mut hi) = (0.0, 1.0);
                    for _ in 0..30 {
                        let mid = 0.5 * (lo + hi);
                        if clear(mid)?.is_some() { lo = mid } else { hi = mid }
                    }
                    if clear(lo)?.is_some_and(|(d, ..)| d < 0.0) {
                        hi = lo;
                        lo = 0.0;
                        for _ in 0..30 {
                            let mid = 0.5 * (lo + hi);
                            match clear(mid)? {
                                Some((d, ..)) if d > 0.0 => lo = mid,
                                _ => hi = mid,
                            }
                        }
                    }
                    let Some((_, cx, tx)) = clear(lo)? else { return Ok(None) };
                    let far = far_foot(cx)?;
                    if (far - tx[j]).length() <= 0.1 * r {
                        return Ok(None);
                    }
                    Ok(Some((cx, tx, far)))
                };
                let found = match find(false)? {
                    Some(x) => Some((x, false)),
                    None => find(true)?.map(|x| (x, true)),
                };
                if let Some(((cx, tx, far), back)) = found {
                    // (Its sections from the last station's side of the bump to this one's.)
                    let (from, to) = if back { (far, tx[j]) } else { (tx[j], far) };
                    let walk = sb[j].forked();
                    const M: usize = 6;
                    // (Its own piece, as live's corner face: one loft through it pinches at the contact held.)
                    breaks.push(secs.len());
                    for i in 0..=M {
                        let mut tw = tx;
                        tw[j] = match i {
                            0 => from,
                            M => to,
                            _ => walk.foot(from + (to - from) * (i as f64 / M as f64))?.0,
                        };
                        let (face, start) = ball_section_deep(cx, tw, &e.sup, e.radii(rr), kind, deep)?;
                        sec_on.push(on);
                        secs.push(face);
                        starts.push(start);
                        bridged += 1;
                    }
                    breaks.push(secs.len() - 1);
                }
            }
            centres.push(centre);
            centres_at.push(p);
            let (face, start) = match shared {
                Some(j) => ball_section_as(j, touch, sup_k.as_ref().unwrap_or(&e.sup), e.radii(rr), kind)?,
                None => ball_section_deep(centre, touch, sup_k.as_ref().unwrap_or(&e.sup), e.radii(rr), kind, deep)?,
            };
            sec_on.push(on);
            secs.push(face);
            starts.push(start);
            last_kept = Some((f, centre, touch, kept_sup));
        }
        if closed
            && let (Some(&(first, _)), Some(&(last, from))) = (station_on.first(), station_on.last())
            && first != last
        {
            let j = if first[0] != last[0] { 0 } else { 1 };
            match crossing(j, from, last[j] != e.faces[j], guess)? {
                Some((face, start)) => {
                    breaks.push(secs.len());
                    sec_on.push(e.faces);
                    secs.push(face);
                    starts.push(start);
                }
                None => breaks.push(secs.len() - 1),
            }
        }
        if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() && !breaks.is_empty() {
            eprintln!("ball loft: edge {} rolls onto faces beside its own: sections {breaks:?} of {} where a contact crosses", c.index, secs.len());
        }
        // Past a free end the ball rolls on along the supports' surfaces, each station a step on from the last centre;
        // a free-form face's surface carried on past its edges (c2-surf-workshop-knifehandle's Fillet 2: the round of
        // the blade's tip edges runs on over the tip and side faces, as live's).
        let mut lead = 0;
        let mut left: Left = [None; 2];
        // (Both ends in short steps where the ball rolls round and off the part at one: the loft through long ones at the
        // other folded, RAIL-EDGE's 2 mm.)
        let mut run_on: [(Vec<Shape>, Vec<DVec3>); 2] = Default::default();
        let mut walks = std::collections::VecDeque::from([(0, false), (1, false)]);
        while let Some((end, short)) = walks.pop_front() {
            let out = outs[end];
            if closed || !rolls_on(end) {
                continue;
            }
            let (mut last, mut dir) = (if end == 0 { centres[0] } else { centres[centres.len() - 1] }, out);
            let carried = |s: &Support| -> FResult<Support> {
                match s {
                    // (An asymmetric round's own spans carried on: a face extended turns in curvature at its edge, and
                    // the loft over both strayed 0.027 mm off the face beside the corner, live USER-FLOW-3's Fillet 1.)
                    Support::Nurbs { .. } if rr[0] != rr[1] => Ok(s.natural()),
                    Support::Face(face, ..) | Support::Nurbs { face, .. } => {
                        let (foot, inward) = s.foot(last)?;
                        Support::of(&k::extend_face(face, 12.0 * r)?, foot, inward)
                    }
                    other => Ok(other.clone()),
                }
            };
            let extends = e.sup.iter().all(|s| !matches!(s, Support::Face(..) | Support::Nurbs { .. }));
            // (Over free-form faces only toward free-form faces: an end on a plane or other elementary face is met by it
            // as it is, c2-surf-workshop-knifehandle's blade end at x 15.4.)
            let q = if end == 0 { c.start } else { c.end };
            let free_form = |f: &Shape| matches!(f.face_surface(), Ok(k::Surface::BSpline { .. }));
            let toward_free_form = faces.iter().enumerate().filter(|(i, f)| !fs.contains(&(*i as u32)) && f.vertices().iter().any(|v| v.vertex_point().is_ok_and(|p| near(p, q)))).all(|(_, f)| free_form(f));
            if !extends && !toward_free_form {
                continue;
            }
            let Ok(sup) = carried(&e.sup[0]).and_then(|a| Ok([a, carried(&e.sup[1])?])) else { continue };
            let (mut more, mut more_starts) = (Vec::new(), Vec::new());
            // (An asymmetric round's stations go on along the edge itself, where its faces' surfaces carried on cross, as
            // far apart as on it and square to it: a loft through sections spaced and turned otherwise strays off the
            // faces beside the corner, live USER-FLOW-3's Fillet 1.)
            let mut along_edge = match (rr[0] != rr[1], centres_at.as_slice()) {
                (true, [a, b, .., y, z]) => Some((q, out, if end == 0 { (*b - *a).length() } else { (*z - *y).length() })),
                _ => None,
            };
            let from = along_edge;
            let mut stride = 0.5 * r;
            // A ball that rolls round and off the part (live RAIL-EDGE-FILLET-ALONE: one round over the edge, the hole it
            // breaks into and the edge past it): walked again from the edge's end in steps turning little, as the loft over
            // the long ones strays; not round to the edge's own other end.
            let (first, mut fine, mut long) = ((last, dir), short, None);
            let before = left[end].take();
            let (back, mut away) = (if end == 0 { centres[centres.len() - 1] } else { centres[0] }, false);
            let mut step = 0;
            // (Beside a cone a small ball has far to go, and rests on the part where its section's corners are off it: live
            // RAIL-EDGE-FILLET-SMALL, 0.1 mm along the edge of a hole of 3.5.)
            let cone = extends && e.sup.iter().any(|s| matches!(s, Support::Cone { .. }));
            while step < if fine || cone { 160 } else { 24 } {
                step += 1;
                // (A ball that no longer fits on a free-form face carried on: shorter steps toward where it vanishes, down
                // to a sixteenth of the radius, then the run-on stops there: a ball nearer that point lands its section
                // elsewhere on each platform, c2-surf-workshop-knifehandle's Fillet 2.)
                let ball = loop {
                    if let Some((at, way, far)) = &mut along_edge {
                        let next = crossing_ahead(&sup, *at, *way, *far);
                        break next.and_then(|(p, t)| {
                            let (centre, touch) = rolling_ball(p, t, &sup, e.radii(rr), last + (p - *at))?;
                            (*at, *way) = (p, t);
                            Ok((centre, touch, ball_section(centre, touch, &sup, e.radii(rr), kind)?))
                        });
                    }
                    let q = last + dir * stride;
                    let ball = rolling_ball(q, dir, &sup, e.radii(rr), q).and_then(|(centre, touch)| Ok((centre, touch, ball_section(centre, touch, &sup, e.radii(rr), kind)?)));
                    if ball.is_ok() || extends || stride <= r / 16.0 {
                        break ball;
                    }
                    stride /= 2.0;
                };
                let (centre, touch, (face, start)) = match ball {
                    Ok(b) => b,
                    Err(e) if !extends => {
                        if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
                            eprintln!("ball run-on at end {end} stopped after {step} steps: {}", e.message);
                        }
                        break;
                    }
                    Err(_) if fine => break,
                    Err(e) => return Err(e),
                };
                let way = (centre - last).normalize();
                if fine && way.dot(dir) < 0.9945 && stride > r / 16.0 {
                    stride /= 2.0;
                    continue;
                }
                if fine && way.dot(dir) > 0.9986 && stride < 0.5 * r {
                    stride *= 1.5;
                }
                dir = way;
                last = centre;
                let done = off(&face)? && !(cone && touch.iter().any(|t| shape.classify_point(*t, r * 1e-4).is_ok_and(|k| k != k::PointClass::Outside)));
                more.push(face);
                more_starts.push(start);
                let round = extends && dir.dot(first.1) < if cone { 0.8 } else { 0.5 };
                if done && round && !fine {
                    fine = true;
                    long = Some((std::mem::take(&mut more), std::mem::take(&mut more_starts)));
                    ((last, dir), stride, step, along_edge) = (first, 0.5 * r, 0, from);
                    continue;
                }
                if done {
                    left[end] = Some(round);
                    break;
                }
                away |= (last - back).length() > r;
                if (fine || cone) && away && (last - back).length() < 0.5 * r {
                    break;
                }
            }
            if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
                eprintln!("ball run-on at end {end}: {step} steps, fine {fine}, off the part {:?}, turned {:.3}, {} sections, to {:?}", left[end], dir.dot(first.1), more.len(), last * 1e3);
            }
            if left[end] != Some(true)
                && let Some(long) = long
            {
                (more, more_starts) = long;
            }
            // (Short steps that never took it off the part: as the long ones left it.)
            if short && left[end].is_none() {
                left[end] = before;
                if before.is_none() {
                    walks.push_back((end, false));
                }
                continue;
            }
            // (Along a cone that never takes the ball off the part, the round ends at the edge's end: run on, it only cost
            // time to the same error, 1.8 s at cli-draft-segv's drafted edge.)
            if left[end].is_none() && e.sup.iter().any(|s| matches!(s, Support::Cone { .. })) {
                continue;
            }
            run_on[end] = (more, more_starts);
            if left[end] == Some(true) {
                match walks.front_mut() {
                    Some(other) => other.1 = true,
                    None if end == 1 && left[0] == Some(false) => walks.push_back((0, true)),
                    None => {}
                }
            }
        }
        // (On a cone carried on, only where the ball rolls round and off the part: elsewhere it only cost time to the same
        // error, c2-config-parts-screws' head.)
        if !left.contains(&Some(true)) && e.sup.iter().any(|s| matches!(s, Support::Cone { .. })) {
            (run_on, left) = (Default::default(), [None; 2]);
        }
        let [(mut before, mut before_starts), (after, after_starts)] = run_on;
        before.reverse();
        before_starts.reverse();
        lead += before.len();
        secs.splice(0..0, before);
        starts.splice(0..0, before_starts);
        secs.extend(after);
        starts.extend(after_starts);
        // Past a mitred end: the ball rolled on over the supports carried past their edges, from the end's station to a
        // quarter radius past the three-face ball, in deep sections (its loft only met in the common with the other
        // edge's).
        let mut runs: Ends = [None, None];
        for (end, out) in outs.into_iter().enumerate() {
            let Some(tri) = mitres[end].filter(|_| !closed) else { continue };
            let (mut last, mut dir) = (if end == 0 { centres[0] } else { centres[centres.len() - 1] }, out);
            let carried = |s: &Support| -> FResult<Support> {
                match s {
                    Support::Face(face, ..) | Support::Nurbs { face, .. } => {
                        let (foot, inward) = s.foot(last)?;
                        Support::of(&k::extend_face(face, 12.0 * r)?, foot, inward)
                    }
                    other => Ok(other.clone()),
                }
            };
            let sup = [carried(&e.sup[0])?, carried(&e.sup[1])?];
            let (mut more, mut more_starts): (Vec<Shape>, Vec<DVec3>) = (Vec::new(), Vec::new());
            let stride = 0.25 * r;
            for _ in 0..48 {
                let q = last + dir * stride;
                let (centre, touch) = rolling_ball(q, dir, &sup, e.radii(rr), q)?;
                let (face, start) = ball_section_deep(centre, touch, &sup, e.radii(rr), kind, deep)?;
                dir = (centre - last).normalize();
                last = centre;
                more.push(face);
                more_starts.push(start);
                if (last - tri).dot(dir) > 0.25 * r {
                    break;
                }
            }
            if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
                eprintln!("ball mitre: edge {} end {end} run on {} sections to {:?} (three-face ball {:?})", c.index, more.len(), last * 1e3, tri * 1e3);
            }
            runs[end] = Some((more, more_starts));
        }
        if folded * 2 > n {
            return Ok(None);
        }
        // Balls that jump from one station to the next, or a section far off the others' size (a junction's ball
        // taken on another branch): a loft through them comes out inside out or vast (c2-hunting-knife's Fillet 8 on
        // its lean handle: two such lofts, 440 ms, then declined anyway). Declined before lofting.
        let median = |mut v: Vec<f64>| -> f64 {
            v.sort_by(|a, b| a.total_cmp(b));
            v.get(v.len() / 2).copied().unwrap_or(0.0)
        };
        // (A step long against the others and against the edge's own step there: stations by the edge's parameter lie
        // 0.4 to 7 mm apart round the knifehandle's cap.)
        let steps: Vec<f64> = centres.windows(2).map(|w| (w[1] - w[0]).length()).collect();
        let ratios: Vec<f64> = steps.iter().zip(centres_at.windows(2)).map(|(d, q)| d / (q[1] - q[0]).length().max(scale * 1e-9)).collect();
        let (step, ratio) = (median(steps.clone()), median(ratios.clone()));
        if steps.iter().zip(&ratios).any(|(&d, &w)| d > 4.0 * step + scale * 1e-9 && w > 4.0 * ratio) {
            return Err(fail("the rolling balls jump along the edge"));
        }
        // (The edge's own sections: a run-on's shrink to nothing where its ball leaves the faces.)
        let own = if e.convex { &secs[lead..lead + if closed { n } else { n + 1 } - folded + bridged] } else { &secs[..] };
        let areas: Vec<f64> = own.iter().filter(|f| f.shape_type() != ShapeType::Vertex).map(|f| f.area().unwrap_or(0.0)).collect();
        let size = median(areas.clone());
        // (A concave edge's sections shrink toward an end where its faces turn tangent.)
        if areas.iter().any(|&a| a > 8.0 * size || (e.convex && a < size / 8.0)) {
            return Err(fail("a rolling ball's section far off the others' size"));
        }
        // (Not past run-ons or vanishing ends: those sections have no faces of their own.)
        let switched = match lead == 0 && runs.iter().all(Option::is_none) && secs.len() == sec_on.len() {
            true => (breaks, sec_on),
            false => Default::default(),
        };
        Ok(Some(Ball::Loft(secs, closed, starts, n, turn, Box::new(runs), switched, left)))
    };
    let build_edge = |c: &ChainEdge, e: &BallEdge, own: &[(usize, BallEdge)]| -> FResult<Ball> {
        match build(c, e, own, true)? {
            Some(ball) => Ok(ball),
            None => build(c, e, own, false)?.ok_or_else(|| fail("the rolling balls fold back")),
        }
    };
    use rayon::prelude::*;
    let legacy = k::kernel_legacy();
    let forks: Vec<Vec<(usize, BallEdge)>> = chain
        .iter()
        .map(|c| chain.iter().enumerate().filter(|(_, d)| [d.start, d.end].iter().any(|&x| near(x, c.start) || near(x, c.end))).map(|(i, _)| (i, edges[i].forked())).collect())
        .collect();
    let built = chain.par_iter().zip(edges.par_iter()).zip(forks.par_iter()).map(|((c, e), own)| k::with_kernel_legacy(legacy.clone(), || build_edge(c, e, own))).collect::<FResult<Vec<_>>>()?;
    // Each support run's sections, starts and faces, from the section a contact crosses at to the next.
    type Run = (Vec<Shape>, Vec<DVec3>, [usize; 2]);
    let mut support_runs: Vec<Vec<Run>> = built
        .iter()
        .map(|b| {
            let Ball::Loft(secs, closed, starts, .., (breaks, sec_on), _) = b else { return Vec::new() };
            if breaks.is_empty() {
                return Vec::new();
            }
            let len = secs.len();
            let spans: Vec<(usize, usize)> = match closed {
                true => (0..breaks.len()).map(|w| (breaks[w], breaks[(w + 1) % breaks.len()])).collect(),
                false => std::iter::once(0).chain(breaks.iter().copied()).zip(breaks.iter().copied().chain(std::iter::once(len - 1))).collect(),
            };
            spans
                .into_iter()
                .map(|(a, b)| if a < b { (a..=b).collect::<Vec<_>>() } else { (a..len).chain(0..=b).collect() })
                .filter(|idx| idx.len() >= 2)
                .map(|idx| (idx.iter().map(|&i| secs[i].clone()).collect(), idx.iter().map(|&i| starts[i]).collect(), sec_on[idx[idx.len() / 2]]))
                .collect()
        })
        .collect();
    // A run going on into the next edge's first on the same faces, one tool (britatap's Fillet 1: the round of the
    // revolved face and the plane one face across the junction of its two edges, as live's).
    let same = |a: [usize; 2], b: [usize; 2]| a == b || a == [b[1], b[0]];
    for i in 0..chain.len() {
        let Some(j) = (0..chain.len()).find(|&j| j != i && near(chain[i].end, chain[j].start)) else { continue };
        let (Some(last), Some(first)) = (support_runs[i].last(), support_runs[j].first()) else { continue };
        let joined = support_runs[j].len() > 1 && same(last.2, first.2) && (last.1[last.1.len() - 1] - first.1[0]).length() < scale * 1e-6;
        if !joined {
            continue;
        }
        let (secs, starts, _) = support_runs[j].remove(0);
        let last = support_runs[i].last_mut().expect("a last run");
        last.0.extend(secs.into_iter().skip(1));
        last.1.extend(starts.into_iter().skip(1));
    }
    let left: Vec<Left> = built.iter().map(|b| if let Ball::Loft(.., left) = b { *left } else { [None; 2] }).collect();
    let built_tools = built
        .into_par_iter()
        .zip(support_runs)
        .map(|(b, support_runs)| match b {
            Ball::Tool(t) => Ok((t, None, Vec::new())),
            Ball::Ran(t, ran) => Ok((t, Some(ran), Vec::new())),
            Ball::Loft(secs, closed, starts, n, turn, runs, (breaks, _), _) => k::with_kernel_legacy(legacy.clone(), || {
                halt()?;
                if !breaks.is_empty() {
                    let mut pieces = Vec::new();
                    for (run, at, on) in support_runs {
                        let tool = k::loft_tool(&own_sections(&run)?, false, &at, false)?;
                        if tool.shape.volume().is_ok_and(|v| v < 0.0) {
                            return Err(fail("a rolling balls' tool inside out"));
                        }
                        pieces.push((tool.shape, on));
                    }
                    if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
                        eprintln!("ball loft: {} support runs: {:?}", pieces.len(), pieces.iter().map(|(t, on)| (on, t.is_valid(), t.volume().map(|v| v * 1e9))).collect::<Vec<_>>());
                    }
                    let Some((first, _)) = pieces.first() else { return Err(fail("no support run")) };
                    return Ok((first.clone(), None, pieces));
                }
                let mut tool = k::loft_tool(&own_sections(&secs)?, closed, &starts, rr[0] != rr[1])?;
                // (A whole ring facing in, as OCCT may leave one: turned the right way out.)
                if closed && tool.shape.volume().is_ok_and(|v| v < 0.0 && (0.5..2.0).contains(&(-v / swept_volume(&secs, &starts)))) {
                    tool.shape = tool.shape.reversed()?;
                }
                // (A loft inside out: its balls turned over somewhere; a Boolean by it took 10 s of c2-surf-workshop-
                // knifehandle's Fillet 2 to come out in pieces.)
                if tool.shape.volume().is_ok_and(|v| v < 0.0) {
                    return Err(fail("a rolling balls' tool inside out"));
                }
                if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
                    eprintln!("ball loft: {} sections ({n} on the edge, turning {turn:.3}): valid {} volume {:?}", secs.len(), tool.shape.is_valid(), tool.shape.volume());
                }
                if runs.iter().all(Option::is_none) {
                    return Ok((tool.shape, None, Vec::new()));
                }
                // The round run on past its mitred ends, one loft: its pieces kept are chosen among its neighbours'.
                let (mut all, mut at) = (Vec::new(), Vec::new());
                if let Some((more, more_starts)) = &runs[0] {
                    all.extend(more.iter().rev().cloned());
                    at.extend(more_starts.iter().rev().copied());
                }
                all.extend(secs.iter().cloned());
                at.extend(starts.iter().copied());
                if let Some((more, more_starts)) = &runs[1] {
                    all.extend(more.iter().cloned());
                    at.extend(more_starts.iter().copied());
                }
                Ok((tool.shape, Some(k::loft_tool(&own_sections(&all)?, false, &at, false)?.shape), Vec::new()))
            }),
        })
        .collect::<FResult<Vec<_>>>()?;
    let mut tools = Vec::new();
    let mut ran = Vec::new();
    // (Each tool's chain edge and the faces its balls touch: a support run's beside the edge's own.)
    let mut of: Vec<ToolOf> = edges.iter().zip(left).enumerate().map(|(i, (e, left))| (i, e.faces, left)).collect();
    let mut more: Vec<Shape> = Vec::new();
    for (i, (t, r, m)) in built_tools.into_iter().enumerate() {
        tools.push(t);
        ran.push(r);
        for (w, (t, on)) in m.into_iter().enumerate() {
            match w {
                0 => of[i].1 = on,
                _ => {
                    more.push(t);
                    of.push((i, on, [None; 2]));
                }
            }
        }
    }
    // Rounds meeting at outside corners (mitres): each round run on is kept behind its partners' own faces, and
    // where it lies in a partner's run on too (the corner, its crease the rounds' own intersection). One split of all
    // of them by each other and by those faces, so the pieces kept share their faces and each round's are one surface.
    let mut behind: Vec<Vec<(usize, DVec3)>> = vec![Vec::new(); chain.len()];
    let mut pairs: Vec<(usize, usize)> = Vec::new();
    // (Rounds kept whole on one wall: a V corner's round whose wall is the other's plane support.)
    let mut whole: Vec<(usize, usize, (DVec3, DVec3))> = Vec::new();
    let mut wedges: Vec<(usize, Shape)> = Vec::new();
    // (Each round's cut at a mitre: the plane bisecting the two edges, live's crease in the symmetry plane of the
    // Fillet 29 ridge; at a V corner the other round's cut by the curved face's tangent plane.)
    let mut cuts: Vec<(usize, usize, (DVec3, DVec3))> = Vec::new();
    let ends: Vec<DVec3> = chain.iter().flat_map(|c| [c.start, c.end]).collect();
    // (Each partner's face as its tangent plane at the corner: a curved face extended made the split fail or crawl.)
    let mut walls: Vec<(DVec3, DVec3)> = Vec::new();
    let mut wall_face: Vec<usize> = Vec::new();
    for (i, c) in chain.iter().enumerate() {
        for q in [c.start, c.end] {
            let Some((centre, [(a, fa), (b, fb)])) = mitre_at(&forks[i], q)? else { continue };
            if ran[a].is_none() || ran[b].is_none() || pairs.contains(&(a.min(b), a.max(b))) {
                continue;
            }
            let mut at = [0; 2];
            let mut owns = [DVec3::ZERO; 2];
            for (k, (t, f)) in [(a, fa), (b, fb)].into_iter().enumerate() {
                let foot = faces[f].project_point(q)?.point;
                let n = faces[f].normal_at_point(foot)?.normalize();
                let w = match walls.iter().position(|(o, m): &(DVec3, DVec3)| m.dot(n) > 1.0 - 1e-9 && (foot - *o).dot(n).abs() < scale * 1e-9) {
                    Some(w) => w,
                    None => {
                        walls.push((foot, n));
                        wall_face.push(f);
                        walls.len() - 1
                    }
                };
                let far = if near(chain[t].start, q) { chain[t].end } else { chain[t].start };
                let own = q + (far - q).normalize() * (0.25 * r).min((far - q).length() / 2.0);
                behind[t].push((w, own));
                at[k] = w;
                owns[k] = own;
            }
            // A V corner (one wall a plane, the other a curved face leaving that plane along an edge from the vertex,
            // live's Fillet 29 at x = 5): no mitre there but the union of the two rounds, the one walled by the plane
            // run on to the three-face ball, the other cut where it runs off the plane.
            let plane = |f: usize| matches!(faces[f].face_surface(), Ok(k::Surface::Plane(_)));
            let off_plane = |t: usize, f: usize, own: DVec3| !plane(f) && edge_wall(faces, f, &ef[chain[t].index], q, own, &ends, scale).is_some();
            let v = if plane(fa) && off_plane(b, fb, owns[1]) { Some((a, at[0])) } else if plane(fb) && off_plane(a, fa, owns[0]) { Some((b, at[1])) } else { None };
            if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
                eprintln!("ball mitre: {a} {b} at {:?} centre {:?}: V corner {v:?}", q * 1e3, centre * 1e3);
            }
            // (That round ends at the ball's section there: the plane through its centre and its contacts.)
            if let Some((t, w)) = v {
                let e = &forks[i].iter().find(|x| x.0 == t).ok_or_else(|| fail("a mitred round not forked"))?.1;
                let (f0, f1) = (e.sup[0].foot(centre)?.0, e.sup[1].foot(centre)?.0);
                let n = (f0 - centre).cross(f1 - centre).normalize();
                let own = owns[if t == a { 0 } else { 1 }];
                let n = if (own - centre).dot(n) < 0.0 { n } else { -n };
                // (A tenth of the radius short of it: the two rounds touch there, along the tube, and no Boolean takes
                // that.)
                whole.push((t, w, (centre - n * (0.1 * r), n)));
                let (u, wu, own) = if t == a { (b, at[1], owns[1]) } else { (a, at[0], owns[0]) };
                let (o, m) = walls[wu];
                let (o, m) = edge_wall(faces, wall_face[wu], &ef[chain[u].index], q, own, &ends, scale).unwrap_or((o, m));
                let m = if (own - o).dot(m) < 0.0 { m } else { -m };
                // (Leant a fiftieth toward the round's own side, off the plane its edge leaves: its contact there runs
                // from V along that cut, and a cut through a contact line leaves a lens face. Live's Fillet 29 at x = 5.)
                const LEAN: f64 = 0.02;
                let side = ef[chain[u].index].iter().map(|f| *f as usize).find(|f| plane(*f));
                let m = match side.and_then(|f| faces[f].normal_at_point(q).ok()) {
                    Some(s) => (m - s.normalize() * LEAN).normalize(),
                    None => m,
                };
                cuts.push((u, wu, (o, m)));
            } else {
                let m = (owns[1] - owns[0]).normalize();
                cuts.push((a, at[0], (q, m)));
                cuts.push((b, at[1], (q, -m)));
            }
            pairs.push((a.min(b), a.max(b)));
        }
    }
    let group: Vec<usize> = (0..chain.len()).filter(|i| !behind[*i].is_empty()).collect();
    if !group.is_empty() {
        for i in &group {
            let mut t = ran[*i].clone().ok_or_else(|| fail("a mitred round not run on"))?;
            for &(w, own) in &behind[*i] {
                if let Some((.., cut)) = cuts.iter().find(|x| (x.0, x.1) == (*i, w)) {
                    t = trim_by_walls(t, std::iter::once(cut), r)?;
                    continue;
                }
                let (o, n) = walls[w];
                t = match faces[wall_face[w]].face_surface() {
                    Ok(k::Surface::Plane(_)) => trim_by_walls(t, std::iter::once(&(o, if (own - o).dot(n) < 0.0 { n } else { -n })), r)?,
                    _ => match edge_wall(faces, wall_face[w], &ef[chain[*i].index], o, own, &ends, scale) {
                        Some(ew) => trim_by_walls(t, std::iter::once(&ew), r)?,
                        None => trim_by_walls(t, std::iter::once(&(o, if (own - o).dot(n) < 0.0 { n } else { -n })), r)?,
                    },
                };
            }
            tools[*i] = t;
        }
        // At a V corner: the walled round's run on past its plane up to its end, a piece of its own (one solid of it
        // across the plane came out of every Boolean inside the part), its largest piece (the rounds' sides also graze
        // each other along the supports, slivers of 1e-5 mm3).
        let l = 40.0 * r;
        for (t, w, end) in &whole {
            let Some(full) = &ran[*t] else { continue };
            let own = behind[*t].iter().find(|x| x.0 == *w).map_or(DVec3::ZERO, |x| x.1);
            let (o, n) = walls[*w];
            let n = if (own - o).dot(n) < 0.0 { n } else { -n };
            let x = n.any_orthonormal_vector();
            let y = n.cross(x);
            let beyond = k::make_box(&k::Plane::new(o - x * (l / 2.0) - y * (l / 2.0), n, x), l, l, l)?;
            let wedge = k::common(&trim_by_walls(full.clone(), std::iter::once(end), r)?, &beyond)?.shape;
            let sized: Vec<(f64, Shape)> = wedge.solids().into_iter().map(|x| (x.volume().unwrap_or(0.0), x)).collect();
            let top = sized.iter().map(|x| x.0).fold(0.0, f64::max);
            let Some((_, wedge)) = sized.into_iter().find(|x| x.0 >= top && top > 1e-5 * r * r * r) else { continue };
            if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
                eprintln!("ball mitre: V wedge of {t}: faces {} valid {} volume {:?}", wedge.count(ShapeType::Face), wedge.is_valid(), wedge.volume().map(|v| v * 1e9));
            }
            // (Past the ledge its round is trimmed by: added after that.)
            wedges.push((*t, wedge));
        }
    }
    // A concave round's free end where a face meets its supports tangent to one of them (c2-impeller-loft's Fillet 29:
    // the tube's side running on from under it): the round is kept behind that face's surface, which grows over it.
    for (i, c) in chain.iter().enumerate() {
        if edges[i].convex {
            continue;
        }
        for q in [c.start, c.end] {
            if chain.iter().enumerate().any(|(j, d)| j != i && (near(d.start, q) || near(d.end, q))) {
                continue;
            }
            let fs = &ef[c.index];
            let sup_normals: Vec<DVec3> = fs.iter().filter_map(|f| faces[*f as usize].normal_at_point(q).ok().map(|n| n.normalize())).collect();
            let tangent = faces.iter().enumerate().filter(|(j, f)| !fs.contains(&(*j as u32)) && f.vertices().iter().any(|v| v.vertex_point().is_ok_and(|p| near(p, q))));
            let tangent: Vec<usize> = tangent.filter(|(_, f)| f.normal_at_point(q).is_ok_and(|n| sup_normals.iter().any(|m| m.dot(n.normalize()) > 1.0 - 1e-6))).map(|(j, _)| j).collect();
            for j in tangent {
                let kept = keep_by_face(&tools[i], &faces[j], None, true, 3.0 * r, r)?;
                if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
                    eprintln!("ball concave: free end of edge {} at {:?} kept behind face {j}: volume {:?}", c.index, q * 1e3, kept.as_ref().map(|x| x.volume().map(|v| v * 1e9)));
                }
                tools[i] = match kept {
                    Some(t) => t,
                    // (Its own faces tangent there: the round runs out to a point, nothing past it to keep off.)
                    None if matches!(sup_normals[..], [a, b] if a.dot(b) > 1.0 - 1e-6) => continue,
                    None => return Err(fail("a concave round's free end with nothing behind its tangent face")),
                };
            }
        }
    }
    for ((_, _, first), corner) in corners.iter().zip(corner_tools) {
        tools[*first] = k::fuse(&tools[*first], &corner)?.shape;
    }
    // (A concave round wider than a ledge its face is: trimmed by the wall the ledge drops off at, as live's.)
    let mut tools = tools.into_iter().zip(chain.iter().zip(&edges)).map(|(t, e)| if e.1.convex { Ok(t) } else { trim_by_walls(t.clone(), ledge_walls(shape, ef, e, faces, &t, scale)?.iter(), r) }).collect::<FResult<Vec<_>>>()?;
    for (t, wedge) in wedges {
        tools[t] = k::fuse(&tools[t], &wedge)?.shape;
    }
    let conics = edges.iter().flat_map(|e| plane_cylinder_contacts(&e.sup, e.radii(rr))).collect();
    tools.extend(more);
    Ok((tools, conics, of))
}

/// The contact curves of a ball rolling between a plane and a cylinder, `rad` off each: the plane so offset meets the
/// cylinder so offset along the ball's centres, an ellipse; its contact with the plane is that ellipse moved onto
/// the plane, its contact with the cylinder (radially in) the cylinder's section by a plane through the same axis
/// point, tilted R'/R as much (live c2-hunting-knife's Jjt: 3.015587 x 3). None where the plane runs along the axis.
fn plane_cylinder_contacts(sup: &[Support; 2], rad: Radii) -> Vec<k::Conic> {
    let (plane, cyl, on_plane, on_cyl) = match sup {
        [p @ Support::Plane { .. }, c @ Support::Cylinder { .. }] => (p, c, rad[0], rad[1]),
        [c @ Support::Cylinder { .. }, p @ Support::Plane { .. }] => (p, c, rad[1], rad[0]),
        _ => return Vec::new(),
    };
    let (Support::Plane { o: po, n }, Support::Cylinder { o: co, a, r: rc, s }) = (plane, cyl) else { return Vec::new() };
    let na = n.dot(*a);
    if na.abs() < 1e-9 {
        return Vec::new();
    }
    let spine = rc + s * on_cyl;
    let o = *co + *a * ((*po + *n * on_plane - *co).dot(*n) / na);
    let ellipse = |centre: DVec3, normal: DVec3, minor: f64| {
        let normal = normal.normalize();
        let along = *a - normal * a.dot(normal);
        let major_dir = if along.length() < 1e-12 { normal.any_orthonormal_vector() } else { along.normalize() };
        k::Conic { centre, normal, major_dir, major: minor / a.dot(normal).abs(), minor }
    };
    let tilted = (*n - *a * na) * (spine / rc) + *a * na;
    vec![ellipse(o - *n * on_plane, *n, spine), ellipse(o, tilted, *rc)]
}

/// A rolling ball's new edges on the result rebuilt as the conics they are (`conics`, its contacts with planes and
/// cylinders: live's contact edges of c2-hunting-knife's Fillet 3), within 0.004 r.
fn conic_contacts(ev: &EvalCtx, before: &Shape, chain: &[Shape], conics: &[k::Conic], shape: Shape, names: Vec<Name>, r: f64) -> FResult<(Shape, Vec<Name>)> {
    let old = before.edges();
    // (A chain edge's box farther off than that first: a distance each took most of c2-hunting-knife's Fillet 3's 9 ms
    // here.)
    let boxes: Vec<Option<k::BoundingBox>> = chain.iter().map(|c| c.bounding_box(false).ok()).collect();
    let near_chain = |p: DVec3| {
        let near_box = |b: &Option<k::BoundingBox>| b.as_ref().is_none_or(|b| (p - p.clamp(b.min, b.max)).length() < 4.0 * r);
        k::make_vertex(p).is_ok_and(|v| chain.iter().zip(&boxes).any(|(c, b)| near_box(b) && k::distance(&v, c).is_ok_and(|d| d.distance < 4.0 * r)))
    };
    let mids: Vec<DVec3> = shape
        .edges()
        .iter()
        .filter(|e| !old.iter().any(|o| o.is_same(e)))
        .filter_map(|e| {
            let i = e.edge_info().ok()?;
            e.point_at(0.5 * (i.first_param + i.last_param)).ok()
        })
        .filter(|p| near_chain(*p))
        .collect();
    if mids.is_empty() || conics.is_empty() {
        return Ok((shape, names));
    }
    let res = k::canonical_edges(&shape, &mids, conics, 0.004 * r)?;
    let names = ev.name_result(&[&crate::regen::eval::names_for(&shape, names)], &res.history, &res.shape, &BTreeMap::new(), None);
    Ok((res.shape, names))
}

/// The radius a hold line sets at a station: the circle touching the face the hold line is on at its crossing of the
/// section plane (through `p` across `tangent`) and the other face. None where no hold line crosses the section.
fn hold_radius(hold: &[HoldLine], p: DVec3, tangent: DVec3, f: &Frame, scale: f64) -> FResult<Option<f64>> {
    Ok(hold_of(hold, p, tangent, f, scale)?.map(|(r, _)| r))
}

/// [`hold_radius`] and the hold line's edge (its index in `hold`) that sets it.
fn hold_of(hold: &[HoldLine], p: DVec3, tangent: DVec3, f: &Frame, scale: f64) -> FResult<Option<(f64, usize)>> {
    let mut best: Option<(f64, usize)> = None;
    for (ei, h) in hold.iter().enumerate() {
        let (e, (t0, t1)) = (&h.edge, h.t);
        let g = |t: f64| -> FResult<f64> { Ok((e.point_at(t)? - p).dot(tangent)) };
        let n = HoldLine::N;
        let gs: Vec<f64> = h.pts.iter().map(|q| (*q - p).dot(tangent)).collect();
        // Where the section's plane crosses it, and an end on the plane (a hold line ending where the chain's edges
        // meet: the sign test misses an end at 0 to rounding).
        let mut at: Vec<f64> = [(t0, gs[0]), (t1, gs[n])].into_iter().filter(|(_, v)| v.abs() <= scale * 1e-9).map(|(t, _)| t).collect();
        let mut prev = (t0, gs[0]);
        for (i, &gi) in gs.iter().enumerate().skip(1) {
            let cur = (t0 + (t1 - t0) * i as f64 / n as f64, gi);
            if (prev.1 <= 0.0) != (cur.1 <= 0.0) || cur.1 == 0.0 {
                // (Illinois: regula falsi halving the end that stays, ~6 evaluations to a point on the plane.)
                let (mut a, mut b, mut kept) = (prev, cur, 0i8);
                let mut root = if prev.1.abs() < cur.1.abs() { prev.0 } else { cur.0 };
                for _ in 0..60 {
                    if b.1 == a.1 {
                        break;
                    }
                    let m = (a.0 * b.1 - b.0 * a.1) / (b.1 - a.1);
                    if !(m > a.0.min(b.0) && m < a.0.max(b.0)) || (b.0 - a.0).abs() <= (t1 - t0).abs() * 1e-15 {
                        break;
                    }
                    let gm = g(m)?;
                    root = m;
                    if (gm <= 0.0) == (a.1 <= 0.0) {
                        a = (m, gm);
                        if kept == 1 {
                            b.1 *= 0.5;
                        }
                        kept = 1;
                    } else {
                        b = (m, gm);
                        if kept == -1 {
                            a.1 *= 0.5;
                        }
                        kept = -1;
                    }
                    if gm.abs() <= scale * 1e-15 {
                        break;
                    }
                }
                at.push(root);
            }
            prev = cur;
        }
        for t in at {
            let v = e.point_at(t)? - p;
            for u in f.u {
                let s = v.dot(u);
                if s > 0.0 && (v - u * s).length() < scale * 1e-6 && best.is_none_or(|b| s < b.0) {
                    best = Some((s, ei));
                }
            }
        }
    }
    // Equal offsets d from both sides touch each at (d + d·cos θ) / sin θ from the edge (see [`Sides`]).
    let c = f.u[0].dot(f.u[1]).clamp(-1.0, 1.0);
    Ok(best.map(|(s, ei)| (s * (1.0 - c * c).sqrt() / (1.0 + c), ei)))
}

/// A held station's spec: the radius the hold line sets, capped by the entered one.
fn held_spec(spec: &BlendSpec, p: DVec3, tangent: DVec3, f: &Frame, scale: f64) -> FResult<BlendSpec> {
    let hold = spec.sides.as_ref().map(|s| s.hold.as_slice()).unwrap_or(&[]);
    let r = hold_radius(hold, p, tangent, f, scale)?.map_or(spec.r1, |h| h.min(spec.r1));
    Ok(BlendSpec { r1: r, r2: r, ..spec.clone() })
}

type Station<'a> = dyn Fn(f64) -> FResult<(DVec3, Frame, bool, DVec3)> + 'a;

/// A face's surface normal at `p` on it, either way round: a cylinder's straight from its axis (projecting onto the face
/// took ~0.3 ms, 800 times in c2-variable-fillet-faceblend's held Face blend 1), others projected.
fn surface_normal(face: &Shape, p: DVec3) -> FResult<DVec3> {
    if let Ok(k::Surface::Cylinder { origin, axis, .. }) = face.face_surface() {
        let v = p - origin;
        if let Some(n) = (v - axis * v.dot(axis)).try_normalize() {
            return Ok(n);
        }
    }
    Ok(face.normal_at_point(p)?.normalize())
}

/// A held range [lo, hi] of the chain in pieces (from, to, chain edge): split at the chain's vertices and where the
/// hold line's edge that sets the radius changes.
fn held_pieces(spec: &BlendSpec, chain: &[ChainEdge], lo: f64, hi: f64, scale: f64, station: &Station) -> FResult<Vec<(f64, f64, usize)>> {
    let hold = spec.sides.as_ref().map(|s| s.hold.as_slice()).unwrap_or(&[]);
    let which = |s: f64| -> FResult<Option<usize>> {
        let (p, fr, _, tangent) = station(s)?;
        Ok(hold_of(hold, p, tangent, &fr, scale)?.map(|h| h.1))
    };
    let span = hi - lo;
    let mut at: Vec<f64> = Vec::new();
    let mut acc = 0.0;
    for c in chain {
        acc += c.length;
        if acc > lo + 1e-9 * span && acc < hi - 1e-9 * span {
            at.push(acc);
        }
    }
    const M: usize = 64;
    let mut prev = (lo, which(lo)?);
    for i in 1..=M {
        let s = lo + span * i as f64 / M as f64;
        let cur = (s, which(s)?);
        if cur.1 != prev.1 {
            let (mut a, mut b) = (prev.0, cur.0);
            for _ in 0..30 {
                let m = 0.5 * (a + b);
                if which(m)? == prev.1 {
                    a = m;
                } else {
                    b = m;
                }
            }
            at.push(0.5 * (a + b));
        }
        prev = cur;
    }
    at.sort_by(f64::total_cmp);
    at.dedup_by(|b, a| (*b - *a).abs() < 1e-6 * span);
    let mut out = Vec::new();
    let mut from = lo;
    for to in at.into_iter().chain([hi]) {
        if to - from > 1e-9 * span {
            let mid = 0.5 * (from + to);
            let (mut acc, mut ci) = (0.0, chain.len() - 1);
            for (i, c) in chain.iter().enumerate() {
                if mid <= acc + c.length {
                    ci = i;
                    break;
                }
                acc += c.length;
            }
            out.push((from, to, ci));
        }
        from = to;
    }
    Ok(out)
}

/// The chain's range [lo, hi] in pieces, each held (a hold line nearer the edge than the radius: its section follows
/// the hold line) or not (the plain round). Live 2233: the entered radius caps the hold line's.
fn hold_ranges(spec: &BlendSpec, lo: f64, hi: f64, scale: f64, station: &Station) -> FResult<Vec<(f64, f64, bool)>> {
    let hold = spec.sides.as_ref().map(|s| s.hold.as_slice()).unwrap_or(&[]);
    if hold.is_empty() {
        return Ok(vec![(lo, hi, false)]);
    }
    if spec.section != Section::Circular || spec.width.is_some() || (spec.r1 - spec.r2).abs() > 1e-12 * spec.r1 {
        return Err(FeatureError::new("Tangent hold lines are supported with a symmetric circular radius only"));
    }
    let held = |s: f64| -> FResult<bool> {
        let (p, fr, _, tangent) = station(s)?;
        Ok(hold_radius(hold, p, tangent, &fr, scale)?.is_some_and(|r| r < spec.r1 * (1.0 - 1e-9)))
    };
    const N: usize = 64;
    let mut ranges: Vec<(f64, f64, bool)> = Vec::new();
    let mut start = lo;
    let mut prev = (lo, held(lo)?);
    for i in 1..=N {
        let s = lo + (hi - lo) * i as f64 / N as f64;
        let cur = (s, held(s)?);
        if cur.1 != prev.1 {
            // Where the hold line's distance passes the radius.
            let (mut a, mut b) = (prev.0, cur.0);
            for _ in 0..40 {
                let m = 0.5 * (a + b);
                if held(m)? == prev.1 {
                    a = m;
                } else {
                    b = m;
                }
            }
            let at = 0.5 * (a + b);
            ranges.push((start, at, prev.1));
            start = at;
        }
        prev = cur;
    }
    ranges.push((start, hi, prev.1));
    ranges.retain(|r| r.1 - r.0 > 1e-9 * (hi - lo));
    Ok(ranges)
}

fn rotate(p: DVec3, center: DVec3, axis: DVec3, angle: f64) -> DVec3 {
    center + glam::DQuat::from_axis_angle(axis, angle) * (p - center)
}

/// Unit tangent of a chain edge at its chain start (or end), along the chain.
fn tangent_dir(c: &ChainEdge, at_start: bool) -> FResult<DVec3> {
    let info = c.shape.edge_info()?;
    let param = if at_start == c.forward { info.first_param } else { info.last_param };
    let t = c.shape.tangent_at(param)?.normalize();
    Ok(if c.forward { t } else { -t })
}

/// The geometry of a face blend between two faces without a common edge,
/// from their tangent planes at their closest points, after live's checks
/// of the sides and touch points (see [`apart_blend`]).
struct Apart {
    corner: DVec3,
    line: DVec3,
    u: [DVec3; 2],
    fr: Frame,
    convex: bool,
    s: [f64; 2],
    reach: [(f64, f64); 2],
    along: [(f64, f64); 2],
    scale: f64,
}

fn sides_geometry(shape: &Shape, f1: usize, f2: usize, spec: &BlendSpec, flips: [bool; 2]) -> FResult<Apart> {
    let unsupported = || fail("faces whose closest points are tangent or touch");
    let faces = shape.faces();
    let (fa, fb) = (&faces[f1], &faces[f2]);
    let curved = !fa.is_planar() || !fb.is_planar();
    let d = k::distance(fa, fb)?;
    let (pa, pb) = (d.point_a, d.point_b);
    let scale = shape.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0).max(1e-9);
    if d.distance <= scale * 1e-9 {
        return Err(unsupported());
    }
    // Outward normals and the blend side of each face.
    let o = [fa.normal_at_point(pa)?.normalize(), fb.normal_at_point(pb)?.normalize()];
    let v = (pb - pa).normalize();
    let aligned = [o[0].dot(v) >= -1e-5, o[1].dot(v) >= -1e-5];
    let n: [DVec3; 2] = std::array::from_fn(|i| {
        let flip_normal = if aligned[i] { flips[i] } else { !flips[i] };
        if flip_normal { -o[i] } else { o[i] }
    });
    let line = o[0].cross(o[1]);
    if line.length() < 1e-9 {
        return Err(unsupported());
    }
    let line = line.normalize();
    // The corner: the point of both planes nearest the closest points' middle.
    let mid = (pa + pb) * 0.5;
    let (c1, c2) = (o[0].dot(pa), o[1].dot(pb));
    let c3 = line.dot(mid);
    let m = glam::DMat3::from_cols(o[0], o[1], line).transpose();
    let corner = m.inverse() * DVec3::new(c1, c2, c3);
    // In each face's plane, across the line, toward the face.
    let u: [DVec3; 2] = std::array::from_fn(|i| {
        let w = o[i].cross(line).normalize();
        if ([pa, pb][i] - corner).dot(w) >= 0.0 { w } else { -w }
    });
    // Material directions; the corner is convex when face 1 lies on face 2's
    // material side.
    let mat = [-o[0], -o[1]];
    let convex = u[0].dot(mat[1]) > 0.0;
    // A side is wrong when its blend side disagrees with the corner.
    let wrong: [bool; 2] = std::array::from_fn(|i| n[i].dot(if convex { mat[i] } else { -mat[i] }) < 0.0);
    let fr = Frame { u, m: mat, extent: [f64::INFINITY; 2], air: false };
    let (s1, s2) = setbacks(&fr, spec, true)?;
    // Each face's reach across and along the line, from points on its edges.
    let reach = |f: &Shape, w: DVec3| -> FResult<((f64, f64), (f64, f64))> {
        let (mut a, mut l) = ((f64::INFINITY, f64::NEG_INFINITY), (f64::INFINITY, f64::NEG_INFINITY));
        for e in f.edges() {
            let info = e.edge_info()?;
            for k in 0..=16 {
                let q = e.point_at(info.first_param + (info.last_param - info.first_param) * k as f64 / 16.0)? - corner;
                a = (a.0.min(q.dot(w)), a.1.max(q.dot(w)));
                l = (l.0.min(q.dot(line)), l.1.max(q.dot(line)));
            }
        }
        Ok((a, l))
    };
    let ((a0, l0), (a1, l1)) = (reach(fa, u[0])?, reach(fb, u[1])?);
    let tol = scale * 1e-9;
    // Where the blend with the right sides would touch each face.
    #[derive(PartialEq)]
    enum Touch {
        Short,
        On,
        Past,
    }
    let touch = |s: f64, (lo, hi): (f64, f64)| if s < lo - tol { Touch::Short } else if s > hi + tol { Touch::Past } else { Touch::On };
    let t = [touch(s1, a0), touch(s2, a1)];
    let too_small = || FeatureError::new("Provided dimension is too small.");
    let too_large = || FeatureError::new("Provided dimension is too large.");
    match (wrong[0], wrong[1]) {
        (false, false) => {
            for ti in &t {
                match ti {
                    Touch::Short => return Err(too_small()),
                    Touch::Past => return Err(too_large()),
                    Touch::On => {}
                }
            }
        }
        (true, true) => {
            if curved || t.iter().any(|x| *x != Touch::On) {
                return Err(too_large());
            }
            return Err(FeatureError::new("Both side 1 and side 2 directions are invalid."));
        }
        _ => {
            let w = if wrong[0] { 0 } else { 1 };
            // On curved faces live also fails at the face's edge (NP2 r1).
            let lo = [a0.0, a1.0][w];
            if t[w] == Touch::Short || (curved && [s1, s2][w] <= lo + scale * 1e-7) {
                return Err(fail("the wrong side's touch point is short of its face"));
            }
            if curved {
                return Err(too_large());
            }
            if t.iter().any(|x| *x != Touch::On) {
                return Err(too_large());
            }
            return Err(FeatureError::new(format!("Side {} direction is invalid.", w + 1)));
        }
    }
    Ok(Apart { corner, line, u, fr, convex, s: [s1, s2], reach: [a0, a1], along: [l0, l1], scale })
}

/// Live's checks of the sides and touch points for curved faces without a
/// common edge, on their tangent planes at the closest points.
pub fn apart_senses(shape: &Shape, f1: usize, f2: usize, spec: &BlendSpec, flips: [bool; 2]) -> FResult<()> {
    sides_geometry(shape, f1, f2, spec, flips).map(|_| ())
}

/// Whether a blend's Boolean left the part there: `after` has at most the tools' volume more (a fuse) or less (a cut)
/// than `before`. OCCT can hand back a valid single solid that is only a piece of a tool (c2-impeller-loft's Fillet
/// Flansch zum Stroemungskanal: 2.26 mm3 of a part of 119,957).
pub(super) fn within_tools(before: &Shape, after: &Shape, op: k::BooleanOp, tools: &[NamedShape]) -> bool {
    within(before, after, op, tools.iter().map(|t| &t.shape))
}

/// The faces `before` has that `after` hasn't, and the other way round. A free-form part's rebuilt faces (all of them
/// after a Boolean at the working scale) count as the same where kind of surface, box and length of the outline are, and
/// the face lies on the old ones ([`k::face_lies_on`]: a wall dented inside its outline is a changed one), those it joined
/// again out of pieces too (an import's walls and split edges): their integrals take long (c2-impeller-loft: 0.4 to 2 s a
/// Boolean).
fn changed_faces(before: &Shape, after: &Shape) -> [Vec<Shape>; 2] {
    let only = |a: &Shape, b: &Shape| -> Vec<Shape> { a.faces().into_iter().filter(|f| b.index_of(f, ShapeType::Face).is_none()).collect() };
    let (gone, made) = (only(before, after), only(after, before));
    if gone.iter().all(plain_face) {
        return [gone, made];
    }
    let tol = before.bounding_box(false).map_or(0.0, |b| b.diagonal()) * 1e-6;
    let apart = |a: DVec3, b: DVec3| (a - b).abs().max_element();
    let looks = |f: &Shape| Some((f.bounding_box(false).ok()?, std::mem::discriminant(&f.face_surface().ok()?)));
    // The outline of faces side by side: the edges only one of them has.
    let outline = |fs: &[&Shape]| -> Option<f64> {
        let own: Vec<Vec<Shape>> = fs.iter().map(|f| f.edges()).collect();
        let shared = |i: usize, e: &Shape| fs.iter().enumerate().any(|(j, f)| j != i && f.index_of(e, ShapeType::Edge).is_some());
        own.iter().enumerate().flat_map(|(i, es)| es.iter().filter(move |e| !shared(i, e))).map(|e| e.length().ok()).sum()
    };
    let mut gone: Vec<_> = gone.into_iter().map(|f| (looks(&f), f)).collect();
    let made = made
        .into_iter()
        .filter(|f| {
            let Some((b, kind)) = looks(f) else { return true };
            // The pieces it can be made of: those within its box, alone where one fills it.
            let within: Vec<(usize, k::BoundingBox)> = gone
                .iter()
                .enumerate()
                .filter_map(|(i, (l, _))| l.as_ref().filter(|(g, x)| *x == kind && g.min.cmpge(b.min - tol).all() && g.max.cmple(b.max + tol).all()).map(|(g, _)| (i, *g)))
                .collect();
            let fills = |min: DVec3, max: DVec3| apart(min, b.min) < tol && apart(max, b.max) < tol;
            let Some(long) = (!within.is_empty()).then(|| outline(&[f])).flatten() else { return true };
            let same = |of: &[usize]| outline(&of.iter().map(|&i| &gone[i].1).collect::<Vec<_>>()).is_some_and(|l| (l - long).abs() < 10.0 * tol);
            let all: Vec<usize> = within.iter().map(|x| x.0).collect();
            let of = all.iter().zip(&within).find(|(i, (_, g))| fills(g.min, g.max) && same(&[**i])).map(|(i, _)| vec![*i]).or_else(|| {
                let (min, max) = within.iter().fold((DVec3::MAX, DVec3::MIN), |(a, z), (_, g)| (a.min(g.min), z.max(g.max)));
                (all.len() > 1 && fills(min, max) && same(&all)).then_some(all)
            });
            let Some(mut of) = of else { return true };
            if !k::face_lies_on(f, &Shape::compound(&of.iter().map(|&i| gone[i].1.clone()).collect::<Vec<_>>()), tol).unwrap_or(false) {
                return true;
            }
            of.sort_unstable();
            for i in of.into_iter().rev() {
                gone.swap_remove(i);
            }
            false
        })
        .collect();
    [gone.into_iter().map(|(_, f)| f).collect(), made]
}

pub(super) fn plain_face(f: &Shape) -> bool {
    matches!(f.face_surface(), Ok(k::Surface::Plane(_) | k::Surface::Cylinder { .. } | k::Surface::Cone { .. } | k::Surface::Sphere { .. } | k::Surface::Torus { .. }))
}

/// Whether only faces beside the tools are among a part's `gone` ones, one of them free-form: enough there. `false` for
/// plain faces, whose volume is quick, and where no face is left.
fn only_near_faces_gone(before: &Shape, gone: &[Shape], tools: &[&Shape]) -> bool {
    if gone.iter().all(plain_face) || gone.len() == before.faces().len() {
        return false;
    }
    let by: Vec<k::BoundingBox> = tools.iter().filter_map(|t| t.bounding_box(false).ok()).collect();
    gone.iter().all(|f| f.bounding_box(false).is_ok_and(|b| by.iter().any(|t| b.min.cmple(t.max).all() && t.min.cmple(b.max).all())))
}

fn within<'a>(before: &Shape, after: &Shape, op: k::BooleanOp, tools: impl Iterator<Item = &'a Shape>) -> bool {
    let started = std::time::Instant::now();
    let tools: Vec<&Shape> = tools.collect();
    let [gone, made] = changed_faces(before, after);
    if only_near_faces_gone(before, &gone, &tools) {
        return true;
    }
    let volumes = || -> k::Result<(f64, f64)> {
        Ok((k::volume_change(&Shape::compound(&gone), &Shape::compound(&made))?, tools.iter().map(|t| t.volume().map(f64::abs)).sum::<k::Result<f64>>()?))
    };
    // (Not `volume_change_estimate`: -532 for +450 of a box fused to a 20 mm one.)
    let Ok((change, most)) = volumes() else { return true };
    let change = if op == k::BooleanOp::Cut { -change } else { change };
    let size = before.bounding_box(false).map_or(0.0, |b| b.diagonal());
    let fits_within = |slack: f64| change > -0.01 * most - slack && change < 1.01 * most + slack;
    // (An edge loose by more than a um reads as much off as its tolerance along it: asm-isaac-ball's a2e4a2 Chamfer 2,
    // whose fuse leaves an ellipse 0.063 mm off its curve on a pin, +42.78 mm3 for a tool of 40.32.)
    let loose = || -> f64 { gone.iter().chain(&made).flat_map(|f| f.edges()).map(|e| (e.max_edge_tolerance(), e)).filter(|(t, _)| *t > 1e-6).filter_map(|(t, e)| Some(t * e.edge_info().ok()?.length)).sum() };
    let fits = fits_within(size.powi(3) * 1e-9) || fits_within(size.powi(3) * 1e-9 + loose() * size / 3.0);
    if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
        eprintln!("blend volume: {op:?} {:.6} of {:.6} mm3 in {:.1} ms, fits {fits}, {} faces gone, {} made", change * 1e9, most * 1e9, started.elapsed().as_secs_f64() * 1e3, gone.len(), made.len());
    }
    fits
}

/// A face blend between two planar faces of one body without a common edge
/// (live psb 10-26 b, GA/GC: an L bracket with an inside chamfer, and one
/// with a groove between base and wall). Like faceBlend.fs:
/// - The side each face blends on comes from wallsNormalAlignment: at the
///   faces' closest points, a face whose normal leans toward the other face
///   is "aligned", and its normal is reversed unless aligned XOR Flip.
/// - A side whose direction disagrees with the corner (outward on a concave
///   corner, inward on a convex one) is wrong. Live's messages (GA–GD, 22
///   cases), from where the blend with the right sides would touch:
///   - one side wrong: its touch point short of its face "Failed to blend
///     faces.", any other touch point off its face "Provided dimension is
///     too large.", else "Side N direction is invalid.";
///   - both wrong: a touch point off its face "Provided dimension is too
///     large.", else "Both side 1 and side 2 directions are invalid.";
///   - with a curved side (NP2, a cylinder; 7 cases) the direction messages
///     become "Provided dimension is too large.", and a wrong side's touch
///     point at its face's edge already fails.
/// - The section runs along the planes' intersection line over both faces'
///   common length, touching each face where the section's centre puts it;
///   with the right sides a touch point short of its face is "Provided
///   dimension is too small.", past its far end "Provided dimension is too
///   large.".
/// - The walls are trimmed to the blend: on a concave corner the space
///   between a wall's plane and the other face (GC's groove) is filled.
pub fn apart_blend(ev: &mut EvalCtx, bi: usize, f1: usize, f2: usize, spec: &BlendSpec, flips: [bool; 2]) -> FResult<()> {
    use super::sheetmetal_util::{body_named, bool_named};
    let body = ev.ctx.bodies[bi].clone();
    let Apart { corner, line, u, fr, convex, s: [s1, s2], reach: [a0, a1], along: [l0, l1], scale } = sides_geometry(&body.shape, f1, f2, spec, flips)?;
    let tol = scale * 1e-9;
    let (from, to) = (l0.0.max(l1.0), l0.1.min(l1.1));
    if to - from <= tol {
        return Err(fail("the faces don't overlap along the blend"));
    }
    let (face, edges3, _) = section_face(corner + line * from, &fr, spec, true)?;
    let tool = k::extrude(&face, line * (to - from))?;
    let names = tool_names(ev.feature, &tool, &face, &edges3[1], &body.faces[f1]);
    let mut tools = vec![NamedShape::new(tool.shape, names)];
    // The walls are trimmed to the blend: on a concave corner what lies
    // between a wall's plane and the other face, as far as that face reaches
    // past the corner (GC's groove under the base's plane), becomes material.
    let (h1, h2) = ((-a1.0).max(0.0), (-a0.0).max(0.0));
    if !convex && (h1 > tol || h2 > tol) {
        let at = |a: f64, b: f64| corner + line * from + u[0] * a + u[1] * b;
        for (a, b) in [((-h2, s1), (-h1, 0.0)), ((-h2, 0.0), (0.0, s2))] {
            if a.1 - a.0 <= tol || b.1 - b.0 <= tol {
                continue;
            }
            let pts = [at(a.0, b.0), at(a.1, b.0), at(a.1, b.1), at(a.0, b.1)];
            let wire = k::make_wire(&(0..4).map(|k| k::make_line(pts[k], pts[(k + 1) % 4])).collect::<Result<Vec<_>, _>>()?)?;
            let back = k::extrude(&k::make_face_from_wire(&wire, true)?, line * (to - from))?;
            let n = back.shape.count(ShapeType::Face);
            tools.push(NamedShape::new(back.shape, (0..n).map(|_| Arc::new(TopoName::face(ev.feature, Role::Generated(body.faces[f1].clone())))).collect()));
        }
    }
    let op = if convex { k::BooleanOp::Cut } else { k::BooleanOp::Fuse };
    let (shape, names) = bool_named(ev, op, &body_named(&body), &tools)?;
    let named = NamedShape::new(shape, names);
    let un = k::unify_same_domain(&named.shape)?;
    let names = ev.name_result(&[&named.names], &un.history, &un.shape, &BTreeMap::new(), None);
    if !un.shape.is_valid() || un.shape.count(ShapeType::Solid) != 1 || !within_tools(&body.shape, &un.shape, op, &tools) {
        return Err(fail("the result is not one valid solid"));
    }
    ev.replace_body(bi, un.shape, names);
    Ok(())
}

/// The faces between two faces without a common edge, for a face blend
/// that consumes them (live NP2: a chamfer between a plate and a boss; GC:
/// a groove): in the plane through the faces' closest points across the
/// gap, the shortest run of the body's section from one face to the other.
/// `None` when the section doesn't join them.
pub fn gap_faces(shape: &Shape, f1: usize, f2: usize) -> FResult<Option<Vec<usize>>> {
    let faces = shape.faces();
    let d = k::distance(&faces[f1], &faces[f2])?;
    let (mut pa, mut pb) = (d.point_a, d.point_b);
    let gap = pb - pa;
    let scale = shape.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0).max(1e-9);
    let tol = scale * 1e-6;
    if gap.length() <= tol {
        return Ok(None);
    }
    let mut np = gap.cross(faces[f1].normal_at_point(pa)?);
    if np.length() < 1e-9 * gap.length() {
        np = gap.cross(faces[f2].normal_at_point(pb)?);
    }
    if np.length() < 1e-9 * gap.length() {
        return Ok(None);
    }
    let np = np.normalize();
    let mut plane = k::Plane::from_normal(pa, np);
    // Sides as far apart all along (a round between them) are closest at an end, on a cap the plane would run in
    // (c2-surfaces-lofts-projected's Face blend 2 took the cap for the gap): the section moves midway along the sides.
    let in_plane = |f: &Shape| f.face_plane().ok().flatten().is_some_and(|q| q.normal.cross(np).length() < 1e-9 && (q.origin - pa).dot(np).abs() < tol);
    if faces.iter().enumerate().any(|(i, f)| i != f1 && i != f2 && in_plane(f)) {
        let (Ok(b1), Ok(b2)) = (faces[f1].bounding_box(false), faces[f2].bounding_box(false)) else { return Ok(None) };
        let mid = 0.25 * (b1.min + b1.max + b2.min + b2.max);
        plane = k::Plane::from_normal(pa + np * (mid - pa).dot(np), np);
        let (Ok(c1), Ok(c2)) = (k::section_plane(&faces[f1], &plane), k::section_plane(&faces[f2], &plane)) else { return Ok(None) };
        let Ok(d) = k::distance(&c1, &c2) else { return Ok(None) };
        (pa, pb) = (d.point_a, d.point_b);
    }
    // Section segments of the other faces: (face, from, to, length).
    let mut segs: Vec<(usize, DVec3, DVec3, f64)> = Vec::new();
    for (i, f) in faces.iter().enumerate() {
        if i == f1 || i == f2 {
            continue;
        }
        let Ok(sec) = k::section_plane(f, &plane) else { continue };
        for e in sec.edges() {
            let Ok((a, b)) = e.endpoints() else { continue };
            segs.push((i, a, b, e.length().unwrap_or((b - a).length())));
        }
    }
    // Dijkstra over the segments' ends from pa to pb.
    let mut nodes: Vec<DVec3> = vec![pa, pb];
    let mut node = |p: DVec3| -> usize {
        if let Some(i) = nodes.iter().position(|q| (*q - p).length() < tol) {
            return i;
        }
        nodes.push(p);
        nodes.len() - 1
    };
    let links: Vec<(usize, usize, usize, f64)> = segs.iter().map(|&(f, a, b, l)| (node(a), node(b), f, l)).collect();
    let n = nodes.len();
    let mut dist = vec![f64::INFINITY; n];
    let mut prev: Vec<Option<(usize, usize)>> = vec![None; n];
    let mut done = vec![false; n];
    dist[0] = 0.0;
    while let Some(u) = (0..n).filter(|i| !done[*i] && dist[*i].is_finite()).min_by(|x, y| dist[*x].total_cmp(&dist[*y])) {
        done[u] = true;
        if u == 1 {
            break;
        }
        for (li, &(a, b, _, l)) in links.iter().enumerate() {
            let v = if a == u { b } else if b == u { a } else { continue };
            if dist[u] + l < dist[v] {
                dist[v] = dist[u] + l;
                prev[v] = Some((u, li));
            }
        }
    }
    if !dist[1].is_finite() {
        return Ok(None);
    }
    let mut out = Vec::new();
    let mut at = 1;
    while let Some((u, li)) = prev[at] {
        let f = links[li].2;
        if !out.contains(&f) {
            out.push(f);
        }
        at = u;
    }
    Ok(Some(out))
}

/// A closed edge where a plane meets a cylinder (a hole's or a boss's rim on a slanted face).
struct Rim {
    plane: Shape,
    wall: Shape,
    origin: DVec3,
    axis: DVec3,
    x_dir: DVec3,
    rc: f64,
    /// A point of the rim, the plane's outward normal.
    p: DVec3,
    np: DVec3,
    /// Into the material from the plane.
    wp: DVec3,
    /// +1 when the material is outside the cylinder (a hole), -1 inside (a boss).
    out: f64,
    /// The angles about the axis (from [`Rim::frame`]'s x) the rim's edges span when they are an arc of the plane and
    /// cylinder's whole intersection, the rest of it outside the body (a notch's edge), as (start, sweep); empty when
    /// they are all of it.
    arc: Vec<(f64, f64)>,
}

impl Rim {
    /// The rim's point at angle `a` about the axis from `x` (`y` = axis × `x`).
    fn at(&self, x: DVec3, y: DVec3, a: f64) -> (DVec3, DVec3) {
        let radial = x * a.cos() + y * a.sin();
        let on_cyl = self.origin + radial * self.rc;
        (on_cyl + self.axis * ((self.p - on_cyl).dot(self.np) / self.axis.dot(self.np)), radial)
    }

    /// The point of the cylinder nearest `q`.
    fn onto_wall(&self, q: DVec3) -> DVec3 {
        let along = self.axis * (q - self.origin).dot(self.axis);
        self.origin + along + (q - self.origin - along).normalize() * self.rc
    }

    fn frame(&self) -> (DVec3, DVec3) {
        let x = (self.x_dir - self.axis * self.x_dir.dot(self.axis)).normalize();
        (x, self.axis.cross(x))
    }

    /// The angle of a whole rim's middle, where Parasolid's ellipse is halfway round from its start (its major axis's
    /// end opposite the cylinder's axis seen on the plane), the end toward that axis.
    fn whole_middle(&self) -> f64 {
        let (x, y) = self.frame();
        match (self.np - self.axis * self.axis.dot(self.np)).try_normalize() {
            Some(n) => {
                let v = -n * self.axis.dot(self.np).signum();
                v.dot(y).atan2(v.dot(x))
            }
            None => 0.0,
        }
    }

    /// The angle about the axis of `q`.
    fn angle_of(&self, q: DVec3) -> f64 {
        let (x, y) = self.frame();
        (q - self.origin).dot(y).atan2((q - self.origin).dot(x))
    }

    /// Whether the rim's point at angle `a` is on the body's edges.
    fn on_arc(&self, a: f64) -> bool {
        const TAU: f64 = std::f64::consts::TAU;
        self.arc.is_empty() || self.arc.iter().any(|&(start, sweep)| (a - start).rem_euclid(TAU) <= sweep + 1e-9)
    }
}

/// A rim's blend: a round of a radius, a chamfer of equal distances, or an Offset chamfer of a distance and an angle or
/// two distances.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RimBlend {
    Round,
    Chamfer,
    /// An Offset chamfer measured on the cylinder (`on_wall`) or the plane, the other side an angle or a distance:
    /// constant offsets from both faces sized at the rim's middle (live c2-hunting-knife's Chamfer 2).
    Offset { on_wall: bool, other: OffsetOther },
}

/// An Offset chamfer's other side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OffsetOther {
    Angle(f64),
    Distance(f64),
}

/// The rims a blend's edges make ([`rims_of`]), found once for [`rims_overflow`] and [`ring_blend`].
pub struct Rims(Vec<(Rim, usize)>);

/// Whether every rim is all of its plane and cylinder's intersection (no arc of it).
pub fn rims_whole(rims: &Rims) -> bool {
    rims.0.iter().all(|(rim, _)| rim.arc.is_empty())
}

/// Whether an Offset chamfer's first distance runs down every rim's wall: live 2675 puts it on the cylinder, the face or
/// the edges picked alike (c2-hunting-knife's hole rims, c2-fan-blade-sweep's pin tops); `flipped(i)` (a rim, by its
/// first edge's index: a direction override on its edges, or Opposite direction) puts it on the plane. None where the
/// rims disagree.
pub fn rims_measure_on_wall(rims: &Rims, flipped: impl Fn(usize) -> bool) -> Option<bool> {
    let mut on: Option<bool> = None;
    for (_, i) in &rims.0 {
        let wall = !flipped(*i);
        if on.is_some_and(|o| o != wall) {
            return None;
        }
        on = Some(wall);
    }
    on
}

/// These edges' rims, if they all are (see [`rims_of`]).
pub fn rims(shape: &Shape, edges: &[usize]) -> Option<Rims> {
    let scale = shape.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0).max(1e-9);
    rims_of(shape, edges, scale).ok().map(Rims)
}

/// The rims these edges make: each group of edges between one plane and one cylinder, all the edges between them
/// (pieces of a rim a seam split), as a rim and the first of its edges (an index in `edges`).
fn rims_of(shape: &Shape, edges: &[usize], scale: f64) -> FResult<Vec<(Rim, usize)>> {
    let faces = shape.faces();
    let ef = shape.edge_faces()?;
    let mut groups: Vec<([u32; 2], Vec<usize>)> = Vec::new();
    for (i, &e) in edges.iter().enumerate() {
        let fs = ef.get(e).filter(|f| f.len() == 2).ok_or_else(|| fail("the edge doesn't have two faces"))?;
        let pair = match (faces[fs[0] as usize].face_surface()?, faces[fs[1] as usize].face_surface()?) {
            (k::Surface::Plane(_), k::Surface::Cylinder { .. }) => [fs[0], fs[1]],
            (k::Surface::Cylinder { .. }, k::Surface::Plane(_)) => [fs[1], fs[0]],
            _ => return Err(fail("not a plane and a cylinder")),
        };
        match groups.iter_mut().find(|g| g.0 == pair) {
            Some(g) => g.1.push(i),
            None => groups.push((pair, vec![i])),
        }
    }
    groups
        .into_iter()
        .map(|(pair, members)| {
            let between = ef.iter().filter(|f| f.len() == 2 && (f[0] == pair[0] && f[1] == pair[1] || f[0] == pair[1] && f[1] == pair[0])).count();
            // All of them, round a closed loop (each vertex ending two of its pieces, or one closed piece twice).
            let mut ends: Vec<Shape> = Vec::new();
            for &m in &members {
                let vs = shape.sub_shape(ShapeType::Edge, edges[m])?.vertices();
                if vs.len() == 1 {
                    ends.push(vs[0].clone());
                }
                ends.extend(vs);
            }
            let closed = ends.iter().all(|v| ends.iter().filter(|w| w.is_same(v)).count() % 2 == 0);
            let mut rim = rim_of(shape, [&faces[pair[0] as usize], &faces[pair[1] as usize]], edges[members[0]], scale)?;
            if between == members.len() && closed {
                return Ok((rim, members[0]));
            }
            // An arc: the rest of the whole intersection must be off the body.
            const TAU: f64 = std::f64::consts::TAU;
            for &m in &members {
                let e = shape.sub_shape(ShapeType::Edge, edges[m])?;
                let info = e.edge_info()?;
                let [a0, a1, am] = [info.start, info.end, e.point_at(0.5 * (info.first_param + info.last_param))?].map(|q| rim.angle_of(q));
                let sweep = (a1 - a0).rem_euclid(TAU);
                rim.arc.push(if (am - a0).rem_euclid(TAU) < sweep { (a0, sweep) } else { (a1, TAU - sweep) });
            }
            let (x, y) = rim.frame();
            // (Off the part's box is off the part, without a classification: each takes ~0.7 ms on rounds' faces,
            // ~1.4 on c2-rings-loft's ring after its Fillet 1.)
            let bb = shape.bounding_box(false)?;
            let pad = DVec3::splat(scale * 1e-6);
            const N: usize = 32;
            for k in 0..N {
                let a = k as f64 * TAU / N as f64;
                if rim.on_arc(a) {
                    continue;
                }
                let (q, radial) = rim.at(x, y, a);
                if q.cmpge(bb.min - pad).all() && q.cmple(bb.max + pad).all() && !off_part(shape, q, (rim.np + radial * 0.3).normalize(), scale)? {
                    return Err(fail("not a whole rim"));
                }
            }
            Ok((rim, members[0]))
        })
        .collect()
}

fn rim_of(shape: &Shape, sides: [&Shape; 2], e: usize, scale: f64) -> FResult<Rim> {
    // (A concave rim's round would be added the same way, from the air's wedge: not checked against live yet.)
    match rim_and_kind(shape, sides, e, scale)? {
        (rim, true) => Ok(rim),
        _ => Err(fail("a concave rim")),
    }
}

/// The rim, and whether it is convex.
fn rim_and_kind(shape: &Shape, [plane, wall]: [&Shape; 2], e: usize, scale: f64) -> FResult<(Rim, bool)> {
    let edge = shape.sub_shape(ShapeType::Edge, e)?;
    let info = edge.edge_info()?;
    let k::Surface::Cylinder { origin, axis, x_dir, radius: rc } = wall.face_surface()? else { return Err(fail("not a cylinder")) };
    let axis = axis.normalize();
    // (Its middle: an arc's ends are corners.)
    let mid = 0.5 * (info.first_param + info.last_param);
    let p = edge.point_at(mid)?;
    let np = plane.normal_at_point(p)?.normalize();
    if axis.dot(np).abs() < 0.05 {
        return Err(fail("a cylinder along its plane"));
    }
    let fr = frame_at(shape, [plane, wall], p, edge.tangent_at(mid)?.normalize(), scale)?;
    let radial = (p - origin - axis * (p - origin).dot(axis)).normalize();
    let rim = Rim { plane: plane.clone(), wall: wall.clone(), origin, axis, x_dir, rc, p, np, wp: fr.m[0], out: fr.m[1].dot(radial).signum(), arc: Vec::new() };
    Ok((rim, fr.u[0].dot(fr.m[1]) > 0.0))
}

/// Whether blends of these rims (closed edges where a plane meets a cylinder, or arcs of that whose rest is off the
/// body) run off their plane or into each other somewhere: there live trims each blend by what it meets (OCCT's rolls
/// on, or fails), [`ring_blend`]'s way. The blend's touch points at 32 angles round each rim (on its arc) must lie on
/// the plane, and on a cylinder another rim shares, with room for that rim's blend too.
pub fn rims_overflow(rims: &Rims, shape: &Shape, sizes: &[f64], kind: RimBlend) -> bool {
    let scale = shape.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0).max(1e-9);
    let rims = &rims.0;
    let size = |i: usize| sizes.get(i).or(sizes.first()).copied().unwrap_or(0.0);
    let r_max = rims.iter().map(|(_, i)| size(*i)).fold(0.0, f64::max);
    const N: usize = 32;
    for (i, (rim, first)) in rims.iter().enumerate() {
        let r = size(*first);
        let shared = rims.iter().enumerate().any(|(j, (o, _))| j != i && o.wall.is_same(&rim.wall));
        // (A hair short of the touch line: a blend that just consumes a face, its touch line on the face's far edge,
        // stays OCCT's, as live's.)
        let reach = (1.0 - 1e-6) * (1.0 + r_max / r);
        let (x, y) = rim.frame();
        for k in 0..N {
            let a = k as f64 * std::f64::consts::TAU / N as f64;
            let (p, radial) = rim.at(x, y, a);
            if !rim.on_arc(a) {
                continue;
            }
            // Outward normals there.
            let n_w = radial * -rim.out;
            let (tp, tw) = match kind {
                // The ball's centre r inside both.
                RimBlend::Round => {
                    let c = p + (rim.np + n_w) * (-r / (1.0 + rim.np.dot(n_w)));
                    (c + rim.np * r, c + n_w * r)
                }
                // r along each face, square to the rim (an Offset chamfer's sizes near enough for this check).
                RimBlend::Chamfer | RimBlend::Offset { .. } => {
                    let t = (rim.at(x, y, a + 1e-4).0 - rim.at(x, y, a - 1e-4).0).normalize();
                    let along = |n: DVec3, into: DVec3| {
                        let u = t.cross(n).normalize();
                        if u.dot(into) < 0.0 { -u } else { u }
                    };
                    (p + along(rim.np, radial * rim.out) * r, p + along(n_w, rim.wp) * r)
                }
            };
            let on_plane = rim.plane.contains_point(p + (tp - p) * (1.0 - 1e-6), scale * 1e-9).unwrap_or(false);
            // (A lone rim's round meeting something cut in its wall is OCCT's, as live's: motor-mount-jack's Fillet 1. OCCT's
            // face classifier can call a point well inside the wall outside it: then the wall is there if the solid is on
            // its inner side and not its outer, the dock's Rib Round Dizi at 45° on a wall its grooves cross the seam of.)
            let on_wall = !shared || {
                let q = rim.onto_wall(p + (tw - p) * reach);
                let class = |d: f64| shape.classify_point(q + n_w * (d * scale * 1e-5), scale * 1e-9).ok();
                rim.wall.contains_point(q, scale * 1e-9).unwrap_or(false)
                    || (class(-1.0) == Some(k::PointClass::Inside) && class(1.0) == Some(k::PointClass::Outside))
            };
            if !on_plane || !on_wall {
                return true;
            }
        }
    }
    false
}

/// Whether `q` is off the solid: the first face a ray from it along `dir` crosses is one into the material (or none);
/// classified where the ray's crossings aren't clear (one at its start, on a face's edge or tangent).
fn off_part(shape: &Shape, q: DVec3, dir: DVec3, scale: f64) -> FResult<bool> {
    if let Ok(hits) = shape.line_crossings(q, dir, 2.0 * scale)
        && hits.iter().all(|&(t, tr, on)| !on && tr != 0 && t > scale * 1e-7)
    {
        return Ok(hits.iter().min_by(|a, b| a.0.total_cmp(&b.0)).is_none_or(|h| h.1 == 1));
    }
    Ok(shape.classify_point(q, scale * 1e-9)? == k::PointClass::Outside)
}

/// Whether any rim's plane is tilted to its cylinder's axis (the faces' angle varies along it: an equal-distance
/// chamfer's setback then follows the angle, live 2441).
pub fn rims_tilted(rims: &Rims) -> bool {
    rims.0.iter().any(|(rim, _)| rim.axis.dot(rim.np).abs() < 1.0 - 1e-9)
}

/// Fillets and chamfers of convex closed edges where a plane meets a cylinder (or arcs of that whose rest is off the
/// body) whose blends run off the plane or into each other ([`rims_overflow`]), or where OCCT's chain fails: each rim
/// blended on its own all round (a round on a wedge of its plane and cylinder, OCCT's blend of a lone rim; a chamfer
/// as [`rim_chamfer_tool`]), the region between the rim and its blend cut away, so each blend ends where it meets
/// another face or blend, as live's
/// (c2-rings-loft's Fillet 1: a ring's two R2 rims meet at its narrow bottom and run out onto its outside; its Chamfer
/// 1: a notch's arc chamfered through the strip of plane beside it, the chamfer running on past the arc's ends until
/// it leaves the part).
/// Equal chamfers of straight convex edges between two planes, run past their edges' ends where OCCT's can't: each the
/// part cut by its chamfer's prism along the edge (the edge and its two offset lines on the faces) until it leaves the
/// part, as live's (c2-rings-loft's Chamfer 3: 10 mm on alternate 15 mm edges of a hexagonal prism, its top a
/// triangle). `Ok(false)` (nothing done) unless every edge is such, and each prism takes material only at its edge.
pub fn planar_chamfer_cut(ev: &mut EvalCtx, bi: usize, edges: &[usize], d: f64) -> FResult<bool> {
    use super::sheetmetal_util::{body_named, bool_named};
    let body = ev.ctx.bodies[bi].clone();
    let shape = &body.shape;
    let scale = shape.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0).max(1e-9);
    let faces = shape.faces();
    let ef = shape.edge_faces()?;
    let mut tools = Vec::new();
    for &e in edges {
        let edge = shape.sub_shape(ShapeType::Edge, e)?;
        let info = edge.edge_info()?;
        let k::Curve::Line { .. } = info.curve else { return Ok(false) };
        let Some(fs) = ef.get(e).filter(|f| f.len() == 2) else { return Ok(false) };
        let ff = [&faces[fs[0] as usize], &faces[fs[1] as usize]];
        if !ff.iter().all(|f| f.is_planar()) {
            return Ok(false);
        }
        let (a, b) = (info.start, info.end);
        let t = (b - a).normalize();
        let fr = frame_at(shape, ff, a + (b - a) * 0.5, t, scale)?;
        // Convex: the faces' material on the chamfer's side of the edge.
        if fr.u[0].dot(fr.m[1]) <= 1e-9 || fr.u[1].dot(fr.m[0]) <= 1e-9 {
            return Ok(false);
        }
        let l = 2.0 * scale;
        let p0 = a - t * l;
        let (pa, pb) = (p0 + fr.u[0] * d, p0 + fr.u[1] * d);
        // Past the faces (out of the material) on the two sides along them: only the chamfer's plane cuts.
        let pts = [pa, pa - fr.m[0] * d, p0 - (fr.m[0] + fr.m[1]) * d, pb - fr.m[1] * d, pb];
        let lines: Vec<Shape> = (0..pts.len()).map(|i| k::make_line(pts[i], pts[(i + 1) % pts.len()])).collect::<Result<_, _>>()?;
        let section = k::make_face_from_wire(&k::make_wire(&lines)?, true)?;
        let tool = k::extrude(&section, t * ((b - a).length() + 2.0 * l))?.shape;
        // Only where its edge is: what it takes off the part, each piece at the edge.
        let taken = k::common(shape, &tool)?.shape;
        if taken.solids().iter().any(|piece| k::distance(piece, &edge).map_or(true, |dd| dd.distance > scale * 1e-7)) {
            return Ok(false);
        }
        let ename = body.edges[e].clone();
        let blend = Arc::new(TopoName::face(ev.feature, Role::Blend(ename.clone())));
        let generated = Arc::new(TopoName::face(ev.feature, Role::Generated(ename)));
        // Its chamfer face: the one through both offset lines.
        let names: Vec<Name> = tool
            .faces()
            .iter()
            .map(|f| if f.contains_point(pa + t * l, scale * 1e-9).unwrap_or(false) && f.contains_point(pb + t * l, scale * 1e-9).unwrap_or(false) { blend.clone() } else { generated.clone() })
            .collect();
        tools.push(NamedShape::new(tool, names));
    }
    if tools.is_empty() {
        return Ok(false);
    }
    let (cut, names) = bool_named(ev, k::BooleanOp::Cut, &body_named(&body), &tools)?;
    let cut = NamedShape::new(cut, names);
    let un = k::unify_same_domain(&cut.shape)?;
    if !un.shape.is_valid() || un.shape.count(ShapeType::Solid) != 1 || !within_tools(&body.shape, &un.shape, k::BooleanOp::Cut, &tools) {
        return Ok(false);
    }
    let names = ev.name_result(&[&cut.names], &un.history, &un.shape, &BTreeMap::new(), None);
    ev.replace_body(bi, un.shape, names);
    Ok(true)
}

/// Whether every one of `edges` is a straight concave edge between two planes (their corner open).
pub fn concave_planar_lines(shape: &Shape, edges: &[usize]) -> FResult<bool> {
    let scale = shape.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0).max(1e-9);
    let (faces, ef) = (shape.faces(), shape.edge_faces()?);
    for &e in edges {
        let info = shape.sub_shape(ShapeType::Edge, e)?.edge_info()?;
        let k::Curve::Line { .. } = info.curve else { return Ok(false) };
        let Some(fs) = ef.get(e).filter(|f| f.len() == 2) else { return Ok(false) };
        let ff = [&faces[fs[0] as usize], &faces[fs[1] as usize]];
        if !ff.iter().all(|f| f.is_planar()) {
            return Ok(false);
        }
        let fr = frame_at(shape, ff, (info.start + info.end) * 0.5, (info.end - info.start).normalize(), scale)?;
        if fr.u[0].dot(fr.m[1]) >= -1e-9 || fr.u[1].dot(fr.m[0]) >= -1e-9 {
            return Ok(false);
        }
    }
    Ok(!edges.is_empty())
}

/// Chamfers of straight concave edges between two planes ([`concave_planar_lines`]) as live builds them where OCCT's
/// takes material off instead (asm-isaac-ball's a2e4a2 Chamfer 2: a slot's corner a hole runs through, 568 mm³ taken
/// where live adds 40.31): each corner filled with its chamfer's prism along the edge, less every hole crossing it (the
/// hole runs on through the chamfer face). `spec`'s first distance on the `reference` faces. False where it doesn't
/// apply or doesn't come out one valid solid with more material.
pub fn planar_concave_chamfer(ev: &mut EvalCtx, bi: usize, edges: &[usize], spec: k::ChamferSpec, reference: &[Shape]) -> FResult<bool> {
    use super::sheetmetal_util::{body_named, bool_named};
    let (d1, d2) = match spec {
        k::ChamferSpec::Equal(d) => (d, d),
        k::ChamferSpec::TwoDistances(a, b) => (a, b),
        k::ChamferSpec::DistanceAngle(..) => return Ok(false),
    };
    let body = ev.ctx.bodies[bi].clone();
    let shape = &body.shape;
    if !concave_planar_lines(shape, edges)? {
        return Ok(false);
    }
    let scale = shape.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0).max(1e-9);
    let (faces, ef) = (shape.faces(), shape.edge_faces()?);
    // The part's holes: cylinders whose material is outside them.
    let holes: Vec<(&Shape, DVec3, DVec3, f64)> = faces
        .iter()
        .filter_map(|f| match f.face_surface() {
            Ok(k::Surface::Cylinder { origin, axis, radius, .. }) => Some((f, origin, axis.normalize(), radius)),
            _ => None,
        })
        .filter(|(f, origin, axis, _)| {
            let c = f.centroid().unwrap_or(*origin);
            let out = c - *origin - *axis * (c - *origin).dot(*axis);
            f.normal_at_point(c).is_ok_and(|n| n.dot(out) < 0.0)
        })
        .collect();
    let mut tools = Vec::new();
    for (i, &e) in edges.iter().enumerate() {
        let edge = shape.sub_shape(ShapeType::Edge, e)?;
        let info = edge.edge_info()?;
        let fs = &ef[e];
        let ff = [&faces[fs[0] as usize], &faces[fs[1] as usize]];
        let (a, b) = (info.start, info.end);
        let fr = frame_at(shape, ff, (a + b) * 0.5, (b - a).normalize(), scale)?;
        let on_first = reference.get(i).is_some_and(|r| r.is_same(ff[0]));
        let (ua, ub) = if on_first { (fr.u[0] * d1, fr.u[1] * d2) } else { (fr.u[1] * d1, fr.u[0] * d2) };
        let lines = [k::make_line(a, a + ua)?, k::make_line(a + ua, a + ub)?, k::make_line(a + ub, a)?];
        let section = k::make_face_from_wire(&k::make_wire(&lines)?, true)?;
        let mut tool = k::extrude(&section, b - a)?.shape;
        let reach = tool.bounding_box(true)?;
        for (f, origin, axis, radius) in &holes {
            let Ok(fb) = f.bounding_box(true) else { continue };
            if fb.min.cmpgt(reach.max).any() || reach.min.cmpgt(fb.max).any() {
                continue;
            }
            let cyl = k::make_cylinder(&k::Plane::from_normal(*origin - *axis * scale * 2.0, *axis), *radius, scale * 4.0, std::f64::consts::TAU)?;
            tool = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&tool), std::slice::from_ref(&cyl), &k::BooleanOptions::default())?.shape;
        }
        let ename = body.edges[e].clone();
        let blend = Arc::new(TopoName::face(ev.feature, Role::Blend(ename.clone())));
        let generated = Arc::new(TopoName::face(ev.feature, Role::Generated(ename)));
        // Its chamfer face: the one through both offset lines.
        let mid = (b - a) * 0.5;
        let names: Vec<Name> = tool
            .faces()
            .iter()
            .map(|f| if f.contains_point(a + ua + mid, scale * 1e-9).unwrap_or(false) && f.contains_point(a + ub + mid, scale * 1e-9).unwrap_or(false) { blend.clone() } else { generated.clone() })
            .collect();
        tools.push(NamedShape::new(tool, names));
    }
    let (fused, names) = bool_named(ev, k::BooleanOp::Fuse, &body_named(&body), &tools)?;
    let fused = NamedShape::new(fused, names);
    let un = k::unify_same_domain(&fused.shape)?;
    if !un.shape.is_valid() || un.shape.count(ShapeType::Solid) != 1 || !within_tools(&body.shape, &un.shape, k::BooleanOp::Fuse, &tools) || un.shape.volume()? <= shape.volume()? {
        return Ok(false);
    }
    let names = ev.name_result(&[&fused.names], &un.history, &un.shape, &BTreeMap::new(), None);
    ev.replace_body(bi, un.shape, names);
    Ok(true)
}

/// An Offset chamfer of `edges` on one plane face whose sides run straight along its normal (a tube's end): the part
/// less [`k::rim_chamfer::prism_rim_chamfer`]'s tool, each chamfer face named for its edge. `spec`'s first distance
/// on the `reference` faces (the plane face or the sides). False where it doesn't apply or doesn't come out one valid
/// solid.
pub fn rim_chamfer_cut(ev: &mut EvalCtx, bi: usize, edges: &[usize], spec: k::ChamferSpec, reference: &[Shape]) -> FResult<bool> {
    use super::sheetmetal_util::{body_named, bool_named};
    let body = ev.ctx.bodies[bi].clone();
    let shape = &body.shape;
    let ef = shape.edge_faces()?;
    let faces = shape.faces();
    let Some(&first) = edges.first() else { return Ok(false) };
    let mut common = ef.get(first).cloned().unwrap_or_default();
    for &x in edges {
        let fs = ef.get(x).cloned().unwrap_or_default();
        common.retain(|f| fs.contains(f));
    }
    let [pf] = common[..] else { return Ok(false) };
    // (Down the sides d, in along the plane e.)
    let on_plane = reference.iter().any(|r| r.is_same(&faces[pf as usize]));
    let (d, e) = match spec {
        k::ChamferSpec::Equal(d) => (d, d),
        k::ChamferSpec::TwoDistances(a, b) if on_plane => (b, a),
        k::ChamferSpec::TwoDistances(a, b) => (a, b),
        k::ChamferSpec::DistanceAngle(a, t) if on_plane => (a * t.tan(), a),
        k::ChamferSpec::DistanceAngle(a, t) => (a, a * t.tan()),
    };
    let Some(rc) = k::rim_chamfer::prism_rim_chamfer(shape, edges, d, e)? else { return Ok(false) };
    let scale = shape.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0).max(1e-9);
    let generated = Arc::new(TopoName::face(ev.feature, Role::Generated(body.edges[first].clone())));
    let names: Vec<Name> = rc
        .tool
        .faces()
        .iter()
        .map(|f| match rc.on_chamfer.iter().position(|p| f.contains_point(*p, scale * 1e-7).unwrap_or(false)) {
            Some(i) => Arc::new(TopoName::face(ev.feature, Role::Blend(body.edges[edges[i]].clone()))),
            None => generated.clone(),
        })
        .collect();
    let tool = [NamedShape::new(rc.tool, names)];
    let (cut, names) = bool_named(ev, k::BooleanOp::Cut, &body_named(&body), &tool)?;
    if cut.count(ShapeType::Solid) != 1 {
        return Ok(false);
    }
    let cut = NamedShape::new(cut, names);
    // (The stop face's pieces the cut leaves merge with it: their curves are the cut's B-spline sections.)
    let un = k::unify_same_domain_precise(&cut.shape)?;
    if !un.shape.is_valid() || un.shape.count(ShapeType::Solid) != 1 || !within_tools(&body.shape, &un.shape, k::BooleanOp::Cut, &tool) {
        return Ok(false);
    }
    let names = ev.name_result(&[&cut.names], &un.history, &un.shape, &BTreeMap::new(), None);
    // Where the chain stops, the line between the side faces runs on along the cut's straight section (live: one line;
    // c2-impeller-loft's Chamfer Stevenrohr Halterung, the cut's section 6 um off it over 3.5 mm).
    let mut ends: Vec<DVec3> = Vec::new();
    for &x in edges {
        let i = shape.sub_shape(ShapeType::Edge, x)?.edge_info()?;
        for p in [i.start, i.end] {
            match ends.iter().position(|q| q.distance(p) <= scale * 1e-7) {
                Some(k) => {
                    ends.remove(k);
                }
                None => ends.push(p),
            }
        }
    }
    let joined = k::join_edges_at(&un.shape, &ends, scale * 1e-7, 5e-3)?;
    if joined.shape.count(ShapeType::Edge) < un.shape.count(ShapeType::Edge) && joined.shape.is_valid() {
        let names = ev.name_result(&[&crate::regen::eval::names_for(&un.shape, names)], &joined.history, &joined.shape, &BTreeMap::new(), None);
        ev.replace_body(bi, joined.shape, names);
        return Ok(true);
    }
    ev.replace_body(bi, un.shape, names);
    Ok(true)
}

/// Whether a chamfer `d` wide on a boss's end plane leaves of it only a disc about the axis: each of its other edges
/// between R - d and R from the axis (sweep seed 30: a D-shaped end, 0.5 mm off an R 0.53 arc whose chord runs 0.05 mm
/// from the axis; live's cone runs on round the axis, the end a disc of R 0.03).
fn cap_closes(plane: &Shape, edge: &Shape, rim: &Rim, d: f64, tol: f64) -> FResult<bool> {
    if rim.out > 0.0 || d >= rim.rc {
        return Ok(false);
    }
    let from_axis = |q: DVec3| {
        let off = q - rim.origin;
        (off - rim.axis * off.dot(rim.axis)).length()
    };
    let mut others = 0;
    for e in plane.edges() {
        if e.is_same(edge) {
            continue;
        }
        others += 1;
        let i = e.edge_info()?;
        for n in 0..=32 {
            let r = from_axis(e.point_at(i.first_param + (i.last_param - i.first_param) * n as f64 / 32.0)?);
            if r <= rim.rc - d + tol || r > rim.rc + tol {
                return Ok(false);
            }
        }
    }
    Ok(others > 0)
}

/// A face an arc chamfer's run-on stops at ([`arc_chamfer_run_on`]): a plane, or a cylinder's origin, axis and radius.
enum Stop {
    Wall(k::Plane),
    Round(DVec3, DVec3, f64),
}

/// A chamfer of arcs where a plane square to a cylinder's axis meets it, where OCCT's fails (asm-isaac-ball's e54410
/// Chamfer 1: 2 / 5 mm on an arch's R 10.5 rim, ending at z 0 beside 0.19 mm ledges): the chamfer's section revolved, run
/// on round the axis past each end, as live's (one cone face, ending on the side planes and the ledges). The part less
/// the revolved section kept inside the faces along the axis its run-ons meet. False where it doesn't apply or doesn't
/// come out one valid solid with less volume. `closing`: only where each chamfer leaves of its plane a disc
/// ([`cap_closes`]; OCCT's stops short at the arc's ends there), its run-ons meeting round the axis. A concave arc (a
/// boss's foot on its plate) is added the same way, but only as far as the arc goes, the planes it meets trimming it to
/// nothing at its ends (live core-bossplate-R25_0-hole: one cone face from side to side); `closing` takes it where it runs
/// smoothly into such planes at both ends (OCCT's went on along them: five faces, 5 mm3 too many).
pub fn arc_chamfer_run_on(ev: &mut EvalCtx, bi: usize, edges: &[usize], spec: k::ChamferSpec, reference: &[Shape], closing: bool) -> FResult<bool> {
    use super::sheetmetal_util::body_named;
    use rayon::prelude::*;
    use std::f64::consts::{PI, TAU};
    let body = ev.ctx.bodies[bi].clone();
    let shape = &body.shape;
    let arc = |e: usize| shape.sub_shape(ShapeType::Edge, e).and_then(|s| s.edge_info()).is_ok_and(|i| matches!(i.curve, k::Curve::Circle { .. }));
    if closing && !edges.iter().all(|&e| arc(e)) {
        return Ok(false);
    }
    let scale = shape.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0).max(1e-9);
    let tol = scale * 1e-7;
    let faces = shape.faces();
    let ef = shape.edge_faces()?;
    let mut tools = Vec::new();
    let mut kind: Option<bool> = None;
    for &e in edges {
        let Some(fs) = ef.get(e).filter(|f| f.len() == 2) else { return Ok(false) };
        let pair = match (faces[fs[0] as usize].face_surface()?, faces[fs[1] as usize].face_surface()?) {
            (k::Surface::Plane(_), k::Surface::Cylinder { .. }) => [fs[0] as usize, fs[1] as usize],
            (k::Surface::Cylinder { .. }, k::Surface::Plane(_)) => [fs[1] as usize, fs[0] as usize],
            _ => return Ok(false),
        };
        let Ok((rim, convex)) = rim_and_kind(shape, [&faces[pair[0]], &faces[pair[1]]], e, scale) else { return Ok(false) };
        if kind.is_some_and(|k| k != convex) {
            return Ok(false);
        }
        kind = Some(convex);
        let edge = shape.sub_shape(ShapeType::Edge, e)?;
        let info = edge.edge_info()?;
        if info.closed || rim.axis.dot(rim.np).abs() < 1.0 - 1e-9 {
            return Ok(false);
        }
        // (Along the plane d, along the cylinder w.)
        let on_plane = reference.iter().any(|r| r.is_same(&faces[pair[0]]));
        let (d, w) = match spec {
            k::ChamferSpec::Equal(d) => (d, d),
            k::ChamferSpec::TwoDistances(a, b) if on_plane => (a, b),
            k::ChamferSpec::TwoDistances(a, b) => (b, a),
            k::ChamferSpec::DistanceAngle(a, t) if on_plane => (a, a * t.tan()),
            k::ChamferSpec::DistanceAngle(a, t) => (a * t.tan(), a),
        };
        let mid = 0.5 * (info.first_param + info.last_param);
        let fr = frame_at(shape, [&faces[pair[0]], &faces[pair[1]]], rim.p, edge.tangent_at(mid)?.normalize(), scale)?;
        let section = k::make_face_from_wire(&k::make_polyline(&[rim.p, rim.p + fr.u[0] * d, rim.p + fr.u[1] * w], true)?, true)?;
        // The arc's half sweep about the axis from its middle; the run-on round it past each end, short of half way.
        let wrap = |a: f64| (a + PI).rem_euclid(TAU) - PI;
        let am = rim.angle_of(rim.p);
        let half = wrap(rim.angle_of(info.end) - am).abs().max(wrap(rim.angle_of(info.start) - am).abs());
        if half >= PI - 1e-3 {
            return Ok(false);
        }
        let closes = convex && cap_closes(&faces[pair[0]], &edge, &rim, d, tol)?;
        // A concave arc running smoothly into the plane's sides at both ends (a boss as wide as its plate).
        let into_side = |q: DVec3| {
            let radial = (q - rim.origin - rim.axis * (q - rim.origin).dot(rim.axis)).normalize();
            faces.iter().enumerate().any(|(i, f)| {
                !pair.contains(&i)
                    && f.face_plane().ok().flatten().is_some_and(|pl| pl.normal.dot(radial).abs() > 1.0 - 1e-9)
                    && f.contains_point(q, tol).unwrap_or(false)
            })
        };
        if closing && !closes && (convex || ![info.start, info.end].into_iter().all(into_side)) {
            return Ok(false);
        }
        let ext = if closes { PI - half } else { (0.9 * (PI - half)).min(PI / 3.0) };
        let ring = k::revolve_between(&section, rim.origin, rim.axis, -(half + ext), half + ext)?.shape;
        // Cut at each end by the half plane from the axis through it.
        let big = 4.0 * scale;
        let half_plane = |q: DVec3| -> FResult<Shape> {
            let on_axis = rim.origin + rim.axis * (q - rim.origin).dot(rim.axis);
            let radial = (q - on_axis).normalize();
            let (a, b) = (on_axis - rim.axis * big, on_axis + rim.axis * big);
            Ok(k::make_face_from_wire(&k::make_polyline(&[a, b, b + radial * big, a + radial * big], true)?, true)?)
        };
        let cells = k::split(std::slice::from_ref(&ring), &[half_plane(info.start)?, half_plane(info.end)?], &k::BooleanOptions::default())?.shape.solids();
        let side = |c: &Shape| -> FResult<f64> { Ok(wrap(rim.angle_of(c.centroid()?) - am)) };
        let beyond = |q: DVec3| -> FResult<Option<Shape>> {
            let aq = wrap(rim.angle_of(q) - am);
            for c in &cells {
                let a = side(c)?;
                if a.signum() == aq.signum() && a.abs() > aq.abs() {
                    return Ok(Some(c.clone()));
                }
            }
            Ok(None)
        };
        // (Run-ons meeting round the axis: one cell, both.)
        let back = || cells.iter().find(|c| side(c).is_ok_and(|a| a.abs() > half)).cloned();
        let ends = if closes { (back(), back()) } else { (beyond(info.start)?, beyond(info.end)?) };
        let (Some(run0), Some(run1)) = ends else { return Ok(false) };
        let Some(middle) = cells.iter().find(|c| side(c).is_ok_and(|a| a.abs() < half)).cloned() else { return Ok(false) };
        // The whole ring kept on the arc's side of the faces along the axis its run-ons meet, extended: planes (e54410:
        // the ledges at z 0 and the side planes y 9.5 / 30.5: live's cone ends on them, the part going on past them)
        // and cylinders (crash957's Chamfer 3: the arc ends on the hole's other r 12.722 cylinder, its axis 1.3 mm
        // over, and a 45° face: live's cone a 0.857 mm² triangle between them).
        let mut walls: Vec<k::Plane> = Vec::new();
        let mut rounds: Vec<(DVec3, DVec3, f64)> = Vec::new();
        let runs = if convex { vec![&run0, &run1] } else { vec![&middle] };
        let boxes = runs.iter().map(|r| r.bounding_box(false)).collect::<Result<Vec<_>, _>>()?;
        let near_box = |f: &Shape| {
            f.bounding_box(false).is_ok_and(|b| boxes.iter().any(|r| (b.min - r.max).max_element() <= tol && (r.min - b.max).max_element() <= tol))
        };
        // A face its run-ons may stop at: a plane along the axis, or a cylinder round a parallel axis other than the
        // arc's own.
        let stop_of = |f: &Shape| -> Option<Stop> {
            if let Ok(Some(pl)) = f.face_plane() {
                return (pl.normal.dot(rim.axis).abs() < 1e-9).then_some(Stop::Wall(pl));
            }
            let Ok(k::Surface::Cylinder { origin, axis, radius, .. }) = f.face_surface() else { return None };
            let axis = axis.normalize();
            if axis.dot(rim.axis).abs() <= 1.0 - 1e-9 {
                return None;
            }
            let off = origin - rim.origin;
            let own = (off - rim.axis * off.dot(rim.axis)).length() <= tol && (radius - rim.rc).abs() <= tol;
            (!own).then_some(Stop::Round(origin, axis, radius))
        };
        // (In parallel, by contact, only for such faces: a distance to each face took 38 of crash957's 180 ms.)
        let legacy = k::kernel_legacy();
        let met: Vec<Option<Stop>> = faces
            .par_iter()
            .enumerate()
            .map(|(i, f)| {
                if pair.contains(&i) || !near_box(f) {
                    return None;
                }
                let stop = stop_of(f)?;
                k::with_kernel_legacy(legacy.clone(), || runs.iter().any(|r| k::touching(r, f, tol).unwrap_or(false))).then_some(stop)
            })
            .collect();
        for stop in met.into_iter().flatten() {
            match stop {
                Stop::Wall(pl) => walls.push(pl),
                Stop::Round(origin, axis, radius) => rounds.push((origin, axis, radius)),
            }
        }
        if !convex && !rounds.is_empty() {
            return Ok(false);
        }
        let corners = |c: &Shape| -> FResult<[DVec3; 8]> {
            let b = c.bounding_box(false)?;
            Ok(std::array::from_fn(|i| DVec3::new([b.min.x, b.max.x][i & 1], [b.min.y, b.max.y][(i >> 1) & 1], [b.min.z, b.max.z][i >> 2])))
        };
        let arc_cell = middle.clone();
        let mut pieces = match (convex, closes) {
            (false, _) => vec![middle],
            (true, true) => vec![middle, run0],
            (true, false) => vec![middle, run0, run1],
        };
        for &(origin, axis, radius) in &rounds {
            let base = origin + axis * (rim.p - origin).dot(axis) - axis * (2.0 * scale);
            let drum = k::make_cylinder(&k::Plane::from_normal(base, axis), radius, 4.0 * scale, TAU)?;
            let off = rim.p - origin;
            let inside = (off - axis * off.dot(axis)).length() < radius;
            let trim = |c: &Shape| -> FResult<Vec<Shape>> {
                // (A piece wholly inside the drum keeps as it is; one wholly outside it, round its box, keeps as it is
                // where the drum is cut away and goes where it is kept.)
                if inside && corners(c)?.iter().all(|&q| (q - origin - axis * (q - origin).dot(axis)).length() < radius - tol) {
                    return Ok(vec![c.clone()]);
                }
                let b = c.bounding_box(false)?;
                let off = b.center() - origin;
                if (off - axis * off.dot(axis)).length() - 0.5 * b.diagonal() > radius + tol {
                    return Ok(if inside { Vec::new() } else { vec![c.clone()] });
                }
                let r = if inside { k::common(c, &drum)? } else { k::cut(c, &drum)? };
                Ok(r.shape.solids())
            };
            let next: FResult<Vec<Vec<Shape>>> = pieces.par_iter().map(|c| k::with_kernel_legacy(legacy.clone(), || trim(c))).collect();
            pieces = next?.concat();
        }
        for pl in &walls {
            let keep = (rim.p - pl.origin).dot(pl.normal);
            let trim = |c: &Shape| -> FResult<Vec<Shape>> {
                // (A piece wholly on the kept side keeps as it is.)
                if corners(c)?.iter().all(|&q| (q - pl.origin).dot(pl.normal) * keep.signum() > tol) {
                    return Ok(vec![c.clone()]);
                }
                let mut kept = Vec::new();
                for cell in k::split_by_plane(c, pl)?.shape.solids() {
                    if (cell.centroid()? - pl.origin).dot(pl.normal) * keep > 0.0 {
                        kept.push(cell);
                    }
                }
                Ok(kept)
            };
            let next: FResult<Vec<Vec<Shape>>> = pieces.par_iter().map(|c| k::with_kernel_legacy(legacy.clone(), || trim(c))).collect();
            pieces = next?.concat();
        }
        // (Only the cells joined to the arc's own: a run-on trimmed by a wall may come back round past it.)
        let joined: Vec<bool> = pieces.par_iter().map(|c| k::with_kernel_legacy(legacy.clone(), || k::touching(c, &arc_cell, tol).unwrap_or(false))).collect();
        let pieces: Vec<Shape> = pieces.into_iter().zip(joined).filter_map(|(c, j)| j.then_some(c)).collect();
        // (Material standing free at an arc's end, cut off along the axis there.)
        let cut_off = |f: &Shape| f.face_plane().ok().flatten().is_some_and(|pl| pl.normal.dot(rim.axis).abs() < 1e-9 && (pl.origin - rim.origin).dot(pl.normal).abs() < tol);
        if !convex && (pieces.len() != 1 || pieces[0].faces().iter().any(cut_off)) {
            return Ok(false);
        }
        let ename = body.edges[e].clone();
        let blend = Arc::new(TopoName::face(ev.feature, Role::Blend(ename.clone())));
        let generated = Arc::new(TopoName::face(ev.feature, Role::Generated(ename)));
        for piece in pieces {
            let names = piece.faces().iter().map(|f| if matches!(f.face_surface(), Ok(k::Surface::Cone { .. })) { blend.clone() } else { generated.clone() }).collect();
            tools.push(NamedShape::new(piece, names));
        }
    }
    // (A piece at a time, unified as cut: one tool takes OCCT's local Boolean, its unify looking only where it cut;
    // the pieces cut together and the whole part unified took 45 ms of crash957's.)
    let op = if kind == Some(false) { k::BooleanOp::Fuse } else { k::BooleanOp::Cut };
    let mut un = body_named(&body);
    for t in &tools {
        let r = k::boolean(op, std::slice::from_ref(&un.shape), std::slice::from_ref(&t.shape), &k::BooleanOptions { unify: true, ..Default::default() })?;
        let names = ev.name_result(&[&un.names, &t.names], &r.history, &r.shape, &BTreeMap::new(), None);
        un = NamedShape::new(r.shape, names);
    }
    // (Valid where the cut changed it: the faces it made or trimmed and their neighbours, as a draft's; the whole part
    // checked again was a tenth of crash957's chamfer.)
    let new_faces = un.shape.faces();
    let changed: Vec<u32> = new_faces.iter().enumerate().filter(|(_, f)| shape.index_of(f, ShapeType::Face).is_none()).map(|(i, _)| i as u32).collect();
    // (Material taken off or added: one solid with a chamfer cone the part didn't have; the two volumes took 8-12 ms here.)
    let cone = changed.iter().any(|&i| matches!(new_faces[i as usize].face_surface(), Ok(k::Surface::Cone { .. })));
    if un.shape.count(ShapeType::Solid) != 1 || !cone || !un.shape.faces_valid(&changed) || !within_tools(shape, &un.shape, op, &tools) {
        return Ok(false);
    }
    ev.replace_body(bi, un.shape, un.names.faces);
    Ok(true)
}

/// What each rim's round or chamfer takes off `body` (in parallel: OCCT's round of its wedge and two Booleans each).
fn rim_tools(body: &crate::regen::context::Body, feature: crate::reference::FeatureId, rims: &Rims, edges: &[usize], sizes: &[f64], kind: RimBlend) -> FResult<Vec<NamedShape>> {
    let shape = &body.shape;
    let scale = shape.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0).max(1e-9);
    let tool_of = |(rim, i): &(Rim, usize)| -> FResult<NamedShape> {
        let i = *i;
        let r = sizes.get(i).or(sizes.first()).copied().ok_or_else(|| fail("no size"))?;
        let e = edges[i];
        let ename = body.edges[e].clone();
        let blend = Arc::new(TopoName::face(feature, Role::Blend(ename.clone())));
        let generated = Arc::new(TopoName::face(feature, Role::Generated(ename.clone())));
        let (axis, np, p) = (rim.axis, rim.np, rim.p);
        let cos = axis.dot(np);
        // The wedge: a slab on the plane around the rim, with the cylinder's inside or outside.
        let q = rim.origin + axis * ((p - rim.origin).dot(np) / cos);
        let half = rim.rc / cos.abs() + 4.0 * r;
        let depth = 4.0 * r + rim.rc;
        let down = if rim.wp.dot(np) < 0.0 { -np } else { np };
        let x = (axis - np * cos).try_normalize().unwrap_or_else(|| np.any_orthonormal_vector());
        let y = down.cross(x);
        let slab = k::make_box(&k::Plane::new(q - x * half - y * half, down, x), 2.0 * half, 2.0 * half, depth)?;
        let long = 2.0 * (half + depth);
        let cyl = k::make_cylinder(&k::Plane::new(rim.origin + axis * ((q - rim.origin).dot(axis) - long), axis, seam_where_whole(rim, r)?), rim.rc, 2.0 * long, std::f64::consts::TAU)?;
        let wedge = if rim.out < 0.0 { k::common(&slab, &cyl)? } else { k::cut(&slab, &cyl)? }.shape;
        let at = k::make_vertex(p)?;
        let edge = wedge
            .edges()
            .into_iter()
            .filter(|c| c.edge_info().is_ok_and(|i| i.closed))
            .map(|c| (k::distance(&c, &at).map_or(f64::INFINITY, |d| d.distance), c))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .filter(|(d, _)| *d < scale * 1e-6)
            .ok_or_else(|| fail("no rim on the wedge"))?
            .1;
        let tool = match kind {
            RimBlend::Round => k::cut(&wedge, &k::fillet(&wedge, std::slice::from_ref(&edge), r)?.shape)?.shape,
            // A chamfer: the chord of one rolling ball all round (live 2384 / 2441); on a rim square to its plane that is
            // OCCT's chamfer (the setback the same all round), faster.
            RimBlend::Chamfer if rim.axis.dot(rim.np).abs() >= 1.0 - 1e-9 => k::cut(&wedge, &k::chamfer(&wedge, std::slice::from_ref(&edge), k::ChamferSpec::Equal(r), &[])?.shape)?.shape,
            RimBlend::Chamfer | RimBlend::Offset { .. } => rim_chamfer_tool(rim, &shape.sub_shape(ShapeType::Edge, e)?, r, kind, &wedge, seam_where_whole(rim, r)?, scale)?,
        };
        if !tool.is_valid() || tool.count(ShapeType::Solid) != 1 {
            return Err(fail("the rim's blend left no one solid to cut"));
        }
        // Its blend: the face on neither the plane nor the cylinder.
        let names: Vec<Name> = tool
            .faces()
            .iter()
            .map(|f| if matches!(f.face_surface(), Ok(k::Surface::Plane(_) | k::Surface::Cylinder { .. })) { generated.clone() } else { blend.clone() })
            .collect();
        Ok(NamedShape::new(tool, names))
    };
    use rayon::prelude::*;
    let legacy = k::kernel_legacy();
    rims.0.par_iter().map(|x| k::with_kernel_legacy(legacy.clone(), || tool_of(x))).collect()
}

pub fn ring_blend(ev: &mut EvalCtx, bi: usize, rims: &Rims, edges: &[usize], sizes: &[f64], kind: RimBlend) -> FResult<()> {
    use super::sheetmetal_util::{body_named, bool_named};
    let body = ev.ctx.bodies[bi].clone();
    let shape = &body.shape;
    let cuts = rim_tools(&body, ev.feature, rims, edges, sizes, kind)?;
    // A round or chamfer built directly where it can be (the tools' touch curves put on the part's faces, no cut:
    // c2-rings-loft's Fillet 1 375 -> ~95 ms, c2-hunting-knife's Chamfer 2 ~73 -> ~36 ms), else the cut.
    let tools: Vec<Shape> = cuts.iter().map(|c| c.shape.clone()).collect();
    let rim_edges = rims.0.iter().map(|(_, i)| shape.sub_shape(ShapeType::Edge, edges[*i])).collect::<Result<Vec<_>, _>>()?;
    if let Ok(res) = k::blend_direct(shape, &tools, &rim_edges)
        && res.shape.count(ShapeType::Solid) == 1
    {
        let names = ev.name_result(&[&body.shape_names()], &res.history, &res.shape, &BTreeMap::new(), Some(&super::detail::blend_role));
        let un = k::unify_same_domain(&res.shape)?;
        if un.shape.is_valid() && un.shape.count(ShapeType::Solid) == 1 {
            let names = ev.name_result(&[&crate::regen::eval::names_for(&res.shape, names)], &un.history, &un.shape, &BTreeMap::new(), None);
            ev.replace_body(bi, un.shape, names);
            return Ok(());
        }
    }
    let (cut, names) = bool_named(ev, k::BooleanOp::Cut, &body_named(&body), &cuts)?;
    let cut = NamedShape::new(cut, names);
    let un = k::unify_same_domain(&cut.shape)?;
    if !un.shape.is_valid() || un.shape.count(ShapeType::Solid) != 1 || !within_tools(&body.shape, &un.shape, k::BooleanOp::Cut, &cuts) {
        return Err(fail("the result is not one valid solid"));
    }
    let names = ev.name_result(&[&cut.names], &un.history, &un.shape, &BTreeMap::new(), None);
    ev.replace_body(bi, un.shape, names);
    Ok(())
}

/// A planar face's whole rim of straight edges between planes, rounded or chamfered past every side face along it
/// (each side narrower than its blend's setback there): each edge's blend that of its two planes, run on past the side
/// and along the edge, the blends cut together so they meet in ridges, as live's (B472: a 40 x 30 x 10 block's four top
/// edges at R12 or 12 mm, four cylinders or planes, the sides gone). `Ok(false)` (nothing done) unless the edges are
/// all of one planar face's, each consumes its side, its setback on the face is within the face's width, and the sides'
/// other edges are convex edges to planes (not a boss's foot on a plate).
pub fn face_rim_overflow_blend(ev: &mut EvalCtx, bi: usize, edges: &[usize], sizes: &[f64], kind: RimBlend) -> FResult<bool> {
    use super::sheetmetal_util::{body_named, bool_named};
    if edges.is_empty() || !matches!(kind, RimBlend::Round | RimBlend::Chamfer) {
        return Ok(false);
    }
    let body = ev.ctx.bodies[bi].clone();
    let shape = &body.shape;
    let scale = shape.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0).max(1e-9);
    let tol = scale * 1e-9;
    let faces = shape.faces();
    let ef = shape.edge_faces()?;
    let all = shape.edges();
    let plane = |f: u32| matches!(faces.get(f as usize).map(|f| f.face_surface()), Some(Ok(k::Surface::Plane(_))));
    let pair = |e: usize| ef.get(e).filter(|f| f.len() == 2 && f[0] != f[1]);
    let Some(top) = pair(edges[0]).and_then(|fs| fs.iter().copied().find(|&f| plane(f) && edges.iter().all(|&e| pair(e).is_some_and(|x| x.contains(&f))))) else { return Ok(false) };
    let rim: Vec<usize> = (0..ef.len()).filter(|&e| ef[e].contains(&top)).collect();
    let mut picked = edges.to_vec();
    picked.sort_unstable();
    picked.dedup();
    if rim != picked {
        return Ok(false);
    }
    // A straight edge between two planes: its ends, direction, and each face's outward normal, the way into it square
    // to the edge and how far it reaches that way; None unless convex.
    struct Wedge {
        a: DVec3,
        len: f64,
        d: DVec3,
        n: [DVec3; 2],
        w: [DVec3; 2],
        across: [f64; 2],
    }
    let wedge = |e: usize, first: u32| -> Option<Wedge> {
        let fs = pair(e)?;
        let second = if fs[0] == first { fs[1] } else { fs[0] };
        if !plane(first) || !plane(second) {
            return None;
        }
        let info = all.get(e)?.edge_info().ok()?;
        if !matches!(info.curve, k::Curve::Line { .. }) {
            return None;
        }
        let (a, b) = (info.start, info.end);
        let d = (b - a).normalize_or_zero();
        let mid = (a + b) * 0.5;
        let mut out = Wedge { a, len: (b - a).length(), d, n: [DVec3::ZERO; 2], w: [DVec3::ZERO; 2], across: [0.0; 2] };
        for (k, f) in [first, second].into_iter().enumerate() {
            let f = &faces[f as usize];
            let n = f.normal_at_point(mid).ok()?.normalize();
            let w = n.cross(d).normalize_or_zero();
            let reach = |w: DVec3| f.vertices().iter().filter_map(|v| v.vertex_point().ok()).map(|p| (p - a).dot(w)).fold(0.0, f64::max);
            (out.n[k], out.w[k], out.across[k]) = if reach(w) >= reach(-w) { (n, w, reach(w)) } else { (n, -w, reach(-w)) };
        }
        (out.w[0].dot(out.n[1]) < -1e-9 && out.w[1].dot(out.n[0]) < -1e-9).then_some(out)
    };
    let mut cuts = Vec::with_capacity(edges.len());
    for (i, &e) in edges.iter().enumerate() {
        let size = sizes.get(i).or(sizes.first()).copied().unwrap_or(0.0);
        let Some(wg) = wedge(e, top) else { return Ok(false) };
        let t = match kind {
            RimBlend::Round => size * (0.5 * wg.n[0].dot(wg.n[1]).clamp(-1.0, 1.0).acos()).tan(),
            _ => size,
        };
        if t > wg.across[0] + tol || t <= wg.across[1] + tol {
            return Ok(false);
        }
        cuts.push((e, size, t, wg));
    }
    // The blends' edges on the face, each `t` in from its edge, must leave it a face between them: where two meeting
    // edges' lines cross is on the face side of every other (live: a 40 x 20 top's four edges at R12 fail, 12 + 12 past
    // its 20; a 40 x 30 top's at R20 likewise; at R12 they run on).
    let slack = scale * 1e-7;
    for (i, (_, _, ti, wi)) in cuts.iter().enumerate() {
        for (_, _, tj, wj) in &cuts[i + 1..] {
            let ends = |w: &Wedge| [w.a, w.a + w.d * w.len];
            if !ends(wi).iter().any(|p| ends(wj).iter().any(|q| p.distance(*q) <= slack)) {
                continue;
            }
            let m = glam::DMat3::from_cols(wi.w[0], wj.w[0], wi.n[0]).transpose();
            if m.determinant().abs() < 1e-12 {
                continue;
            }
            let corner = m.inverse() * DVec3::new(wi.a.dot(wi.w[0]) + ti, wj.a.dot(wj.w[0]) + tj, wi.a.dot(wi.n[0]));
            if cuts.iter().any(|(_, _, tk, wk)| (corner - wk.a).dot(wk.w[0]) < tk - slack) {
                return Ok(false);
            }
        }
    }
    let feature = ev.feature;
    let far = 2.0 * scale;
    let mut sides: Vec<u32> = Vec::new();
    let mut tools = Vec::new();
    for (e, size, t, Wedge { a, len, d, n, w, .. }) in cuts {
        if let Some(fs) = pair(e) {
            sides.extend(fs.iter().filter(|&&f| f != top));
        }
        let (t1, t2) = (a + w[0] * t, a + w[1] * t);
        let m = 2.0 * t.max(size);
        // Its section, out past both planes, from `far` before the edge to `far` past it.
        let section: Vec<DVec3> = match kind {
            RimBlend::Round => vec![t1 - n[0] * size, t1 + n[0] * m, a + (n[0] + n[1]) * m, t2 + n[1] * m],
            _ => {
                let u = (t1 - t2).normalize_or_zero();
                vec![t1 + u * m, a + (n[0] + n[1]) * (2.0 * m), t2 - u * m]
            }
        };
        let long = len + 2.0 * far;
        let wire = k::make_polyline(&section.iter().map(|q| *q - d * far).collect::<Vec<_>>(), true)?;
        let prism = k::extrude(&k::make_face_from_wire(&wire, true)?, d * long)?.shape;
        let tool = match kind {
            RimBlend::Round => k::cut(&prism, &k::make_cylinder(&k::Plane::from_normal(t1 - n[0] * size - d * far, d), size, long, std::f64::consts::TAU)?)?.shape,
            _ => prism,
        };
        if !tool.is_valid() || tool.count(ShapeType::Solid) != 1 {
            return Ok(false);
        }
        let ename = body.edges[e].clone();
        let blend = Arc::new(TopoName::face(feature, Role::Blend(ename.clone())));
        let generated = Arc::new(TopoName::face(feature, Role::Generated(ename)));
        let on_blend = (t1 + t2) * 0.5 + d * (0.5 * len);
        let names: Vec<Name> = tool
            .faces()
            .iter()
            .map(|f| {
                let is_blend = match kind {
                    RimBlend::Round => matches!(f.face_surface(), Ok(k::Surface::Cylinder { .. })),
                    _ => f.contains_point(on_blend, scale * 1e-7).unwrap_or(false),
                };
                if is_blend { blend.clone() } else { generated.clone() }
            })
            .collect();
        tools.push(NamedShape::new(tool, names));
    }
    // The sides' other edges: convex, to planes.
    for &side in &sides {
        for e in (0..ef.len()).filter(|&e| ef[e].contains(&side) && !rim.contains(&e)) {
            if !pair(e).is_some_and(|fs| fs.iter().all(|f| sides.contains(f) || plane(*f))) || wedge(e, side).is_none() {
                return Ok(false);
            }
        }
    }
    let (cut, names) = bool_named(ev, k::BooleanOp::Cut, &body_named(&body), &tools)?;
    if !cut.is_valid() || cut.count(ShapeType::Solid) != 1 {
        return Ok(false);
    }
    let cut = NamedShape::new(cut, names);
    let un = k::unify_same_domain(&cut.shape)?;
    if !un.shape.is_valid() || un.shape.count(ShapeType::Solid) != 1 || !within_tools(&body.shape, &un.shape, k::BooleanOp::Cut, &tools) {
        return Ok(false);
    }
    let names = ev.name_result(&[&cut.names], &un.history, &un.shape, &BTreeMap::new(), None);
    ev.replace_body(bi, un.shape, names);
    Ok(true)
}

/// Rounds of concave arcs where a plane meets a cylinder square to it, whose ends run on tangentially into convex edges
/// left out (the tangent chain stops where the convexity changes): as live's (asm-isaac-ball's Fillet 2, a tab's
/// underside rounded into the cylinder below it, the tab's corner rounds' bottom edges convex), the round runs along the
/// arc and the faces round the plane face run on along its normal to trim it (the corner rounds extended down to it).
/// Built as the region between the round and the corner, its section revolved about the cylinder's axis, within the
/// plane face swept along its normal, added to the body. `Ok(false)` (nothing done) unless every edge is such an arc and
/// the plane face's other neighbours run along its normal (planes along it, cylinders about it), so the sweep's sides are
/// them run on.
pub fn stopped_concave_arc_round(ev: &mut EvalCtx, bi: usize, edges: &[usize], r: f64) -> FResult<bool> {
    use super::sheetmetal_util::{body_named, bool_named};
    let body = ev.ctx.bodies[bi].clone();
    let shape = &body.shape;
    let scale = shape.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0).max(1e-9);
    let tol = scale * 1e-9;
    let faces = shape.faces();
    let ef = shape.edge_faces()?;
    let feature = ev.feature;
    let mut adds = Vec::new();
    for &e in edges {
        let Some(fs) = ef.get(e).filter(|f| f.len() == 2) else { return Ok(false) };
        let (pi, ci) = match (faces[fs[0] as usize].face_surface()?, faces[fs[1] as usize].face_surface()?) {
            (k::Surface::Plane(_), k::Surface::Cylinder { .. }) => (fs[0] as usize, fs[1] as usize),
            (k::Surface::Cylinder { .. }, k::Surface::Plane(_)) => (fs[1] as usize, fs[0] as usize),
            _ => return Ok(false),
        };
        let (plane, wall) = (&faces[pi], &faces[ci]);
        let k::Surface::Cylinder { origin, axis, radius: rc, .. } = wall.face_surface()? else { return Ok(false) };
        let a = axis.normalize();
        let edge = shape.sub_shape(ShapeType::Edge, e)?;
        let info = edge.edge_info()?;
        if info.closed || !matches!(info.curve, k::Curve::Circle { .. }) {
            return Ok(false);
        }
        let mid = edge.point_at(0.5 * (info.first_param + info.last_param))?;
        // The plane's outward normal along the axis.
        let np = plane.normal_at_point(mid)?.normalize();
        if np.dot(a).abs() < 1.0 - 1e-9 {
            return Ok(false);
        }
        // The cylinder's outward normal there: away from the axis (a boss) or towards it (a hole).
        let foot = origin + a * (mid - origin).dot(a);
        let radial = (mid - foot).normalize();
        let s = if wall.normal_at_point(mid)?.dot(radial) > 0.0 { 1.0 } else { -1.0 };
        // Concave: just off the edge on both faces' outer sides is outside the body.
        let probe = mid + radial * (s * r * 0.25) + np * (r * 0.25);
        if !matches!(shape.classify_point(probe, tol * 1e3), Ok(k::PointClass::Outside)) {
            return Ok(false);
        }
        // The plane face's other neighbours run along its normal.
        for oe in plane.edges() {
            let Some(oi) = shape.index_of(&oe, ShapeType::Edge) else { return Ok(false) };
            if edges.contains(&oi) {
                continue;
            }
            let Some(of) = ef.get(oi).and_then(|f| f.iter().map(|&x| x as usize).find(|&x| x != pi)) else { return Ok(false) };
            let along = match faces[of].face_surface()? {
                k::Surface::Plane(_) => faces[of].normal_at_point(oe.point_at(0.5 * (oe.edge_info()?.first_param + oe.edge_info()?.last_param))?)?.normalize().dot(np).abs() < 1e-9,
                k::Surface::Cylinder { axis: ax, .. } => ax.normalize().cross(np).length() < 1e-9,
                _ => false,
            };
            if !along {
                return Ok(false);
            }
        }
        // The section in the half-plane through the axis opposite the edge's middle (the revolution's seam away from the
        // round: one face): from the corner along the plane by r, the round back to the wall, the wall back to the
        // corner; revolved all round.
        let corner = foot - radial * rc + a * (mid - foot).dot(a);
        let corner = corner + np * (mid - corner).dot(np);
        let q = |rho: f64, h: f64| corner - radial * (s * rho) + np * h;
        let d = std::f64::consts::FRAC_1_SQRT_2;
        let wire = k::make_wire(&[k::make_line(q(0.0, 0.0), q(r, 0.0))?, k::make_arc_3pts(q(r, 0.0), q(r - r * d, r - r * d), q(0.0, r))?, k::make_line(q(0.0, r), q(0.0, 0.0))?])?;
        let ring = k::revolve(&k::make_face_from_wire(&wire, true)?, origin, a, std::f64::consts::TAU)?.shape;
        // (Swept back from the far side, its sides cylinders and planes as the faces they run on (axes the same way),
        // not swept surfaces: they unify with those faces.)
        let far = k::transform(plane, &k::Transform::Translate(np * (2.0 * r)), true)?.shape;
        let sweep = k::extrude(&far, -np * (2.0 * r))?.shape.with_elementary_surfaces()?;
        let tool = k::common(&ring, &sweep)?.shape;
        if !tool.is_valid() || tool.count(ShapeType::Solid) != 1 || tool.volume().unwrap_or(0.0) <= 0.0 {
            return Err(fail("the stopped arc's round left no one solid to add"));
        }
        let ename = body.edges[e].clone();
        let blend = Arc::new(TopoName::face(feature, Role::Blend(ename.clone())));
        let generated = Arc::new(TopoName::face(feature, Role::Generated(ename)));
        let names: Vec<Name> = tool.faces().iter().map(|f| if matches!(f.face_surface(), Ok(k::Surface::Torus { .. })) { blend.clone() } else { generated.clone() }).collect();
        adds.push(NamedShape::new(tool, names));
    }
    let (fused, names) = bool_named(ev, k::BooleanOp::Fuse, &body_named(&body), &adds)?;
    let fused = NamedShape::new(fused, names);
    let un = k::unify_same_domain(&fused.shape)?;
    if !un.shape.is_valid() || un.shape.count(ShapeType::Solid) != 1 || !within_tools(&body.shape, &un.shape, k::BooleanOp::Fuse, &adds) {
        return Err(fail("the result is not one valid solid"));
    }
    let names = ev.name_result(&[&fused.names], &un.history, &un.shape, &BTreeMap::new(), None);
    // The corner rounds' straight tangent edges OCCT's fillet left B-splines, beside the lines their run on adds: as
    // lines they join them (one edge each, as live).
    if let Ok(straight) = k::straighten_edges(&un.shape, scale * 1e-7)
        && !straight.is_same(&un.shape)
        && straight.count(ShapeType::Face) == un.shape.count(ShapeType::Face)
        && let Ok(again) = k::unify_same_domain(&straight)
        && again.shape.is_valid()
        && again.shape.count(ShapeType::Solid) == 1
    {
        // (The straightened shape's faces in the unified one's order.)
        let before = crate::regen::eval::names_for(&straight, names.clone());
        let names = ev.name_result(&[&before], &again.history, &again.shape, &BTreeMap::new(), None);
        ev.replace_body(bi, again.shape, names);
        return Ok(true);
    }
    ev.replace_body(bi, un.shape, names);
    Ok(true)
}

/// Rounds of arcs where a plane meets a cylinder whose ends run on tangentially into edges left out (a picked face's
/// edge, or tangent propagation off): as live's (cf-surface-pattern's Fillet 1, live 2227), the ball rolls between the
/// plane and the cylinder along the arc, then runs straight on past each end between the plane and the cylinder's
/// tangent plane there (a cylinder), until the body trims it. Built on a wedge: the slab under the plane with the
/// cylinder's arc and its two tangent planes, whose three top edges OCCT rounds; the wedge minus its round is cut away.
/// `Ok(false)` (nothing done) unless every edge is such an arc.
pub fn run_on_rim_blend(ev: &mut EvalCtx, bi: usize, edges: &[usize], r: f64) -> FResult<bool> {
    use super::sheetmetal_util::{body_named, bool_named};
    const TAU: f64 = std::f64::consts::TAU;
    let body = ev.ctx.bodies[bi].clone();
    let shape = &body.shape;
    let scale = shape.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0).max(1e-9);
    let faces = shape.faces();
    let ef = shape.edge_faces()?;
    let feature = ev.feature;
    let mut cuts = Vec::new();
    for &e in edges {
        let Some(fs) = ef.get(e).filter(|f| f.len() == 2) else { return Ok(false) };
        let pair = match (faces[fs[0] as usize].face_surface()?, faces[fs[1] as usize].face_surface()?) {
            (k::Surface::Plane(_), k::Surface::Cylinder { .. }) => [fs[0], fs[1]],
            (k::Surface::Cylinder { .. }, k::Surface::Plane(_)) => [fs[1], fs[0]],
            _ => return Ok(false),
        };
        let Ok(rim) = rim_of(shape, [&faces[pair[0] as usize], &faces[pair[1] as usize]], e, scale) else { return Ok(false) };
        let edge = shape.sub_shape(ShapeType::Edge, e)?;
        let info = edge.edge_info()?;
        if info.closed {
            return Ok(false);
        }
        // The arc's angles about the axis, less than half way round (its end tangents then part).
        let [a0, a1, am] = [info.start, info.end, edge.point_at(0.5 * (info.first_param + info.last_param))?].map(|q| rim.angle_of(q));
        let sweep = (a1 - a0).rem_euclid(TAU);
        let (start, sweep) = if (am - a0).rem_euclid(TAU) < sweep { (a0, sweep) } else { (a1, TAU - sweep) };
        if !(1e-3..std::f64::consts::PI - 0.05).contains(&sweep) {
            return Ok(false);
        }
        // In the plane square to the axis through its origin: the arc, its ends' tangents away from it and a far
        // side closing them.
        let (x, y) = rim.frame();
        let radial = |a: f64| x * a.cos() + y * a.sin();
        let o = rim.origin;
        let (pa, pb, pm) = (o + radial(start) * rim.rc, o + radial(start + sweep) * rim.rc, o + radial(start + 0.5 * sweep) * rim.rc);
        let (ta, tb) = (-rim.axis.cross(radial(start)), rim.axis.cross(radial(start + sweep)));
        let len = 2.0 * scale.max(rim.rc) + 4.0 * r;
        let back = -radial(start + 0.5 * sweep) * len;
        let (fa, fb) = (pa + ta * len, pb + tb * len);
        let tall = 4.0 * (len + rim.rc + 4.0 * r) + (rim.p - o).dot(rim.axis).abs();
        let at = |q: DVec3| q - rim.axis * tall;
        let wire = k::make_wire(&[
            k::make_arc_3pts(at(pa), at(pm), at(pb))?,
            k::make_line(at(pb), at(fb))?,
            k::make_line(at(fb), at(fb + back))?,
            k::make_line(at(fb + back), at(fa + back))?,
            k::make_line(at(fa + back), at(fa))?,
            k::make_line(at(fa), at(pa))?,
        ])?;
        let prism = k::extrude(&k::make_face_from_wire(&wire, true)?, rim.axis * (2.0 * tall))?.shape;
        // The slab under the plane, its top on it.
        let np = rim.np;
        let cos = rim.axis.dot(np);
        let q = o + rim.axis * ((rim.p - o).dot(np) / cos);
        let half = (rim.rc + 2.0 * len) / cos.abs();
        let down = if rim.wp.dot(np) < 0.0 { -np } else { np };
        let sx = (rim.axis - np * cos).try_normalize().unwrap_or_else(|| np.any_orthonormal_vector());
        let sy = down.cross(sx);
        let slab = k::make_box(&k::Plane::new(q - sx * half - sy * half, down, sx), 2.0 * half, 2.0 * half, 4.0 * r)?;
        let wedge = if rim.out < 0.0 { k::common(&slab, &prism)? } else { k::cut(&slab, &prism)? }.shape;
        // Its top edges along the arc and the tangents (not the far side's).
        let flat = |v: DVec3| v - rim.axis * v.dot(rim.axis);
        let tol = scale * 1e-7;
        let chain: Vec<Shape> = wedge
            .edges()
            .into_iter()
            .filter(|c| {
                let Ok(i) = c.edge_info() else { return false };
                let Ok(m) = c.point_at(0.5 * (i.first_param + i.last_param)) else { return false };
                let on_top = [i.start, i.end, m].iter().all(|v| (*v - rim.p).dot(np).abs() < tol);
                on_top && flat(m - pa).length().min(flat(m - pb).length()) < 0.75 * len
            })
            .collect();
        if chain.len() != 3 {
            return Err(fail("the run-on wedge's top chain"));
        }
        let rounded = k::fillet(&wedge, &chain, r)?;
        let tool = k::cut(&wedge, &rounded.shape)?;
        if !tool.shape.is_valid() || tool.shape.count(ShapeType::Solid) != 1 {
            return Err(fail("the run-on round left no one solid to cut"));
        }
        // Its round: the faces on neither the planes nor the wall.
        let ename = body.edges[e].clone();
        let blend = Arc::new(TopoName::face(feature, Role::Blend(ename.clone())));
        let generated = Arc::new(TopoName::face(feature, Role::Generated(ename)));
        let names: Vec<Name> = tool
            .shape
            .faces()
            .iter()
            .map(|f| match f.face_surface() {
                Ok(k::Surface::Plane(_)) => generated.clone(),
                Ok(k::Surface::Cylinder { axis, radius, .. }) if (radius - rim.rc).abs() < tol && axis.normalize().cross(rim.axis).length() < 1e-9 => generated.clone(),
                _ => blend.clone(),
            })
            .collect();
        cuts.push(NamedShape::new(tool.shape, names));
    }
    let (cut, names) = bool_named(ev, k::BooleanOp::Cut, &body_named(&body), &cuts)?;
    let cut = NamedShape::new(cut, names);
    let un = k::unify_same_domain(&cut.shape)?;
    if !un.shape.is_valid() || un.shape.count(ShapeType::Solid) != 1 || !within_tools(&body.shape, &un.shape, k::BooleanOp::Cut, &cuts) {
        return Err(fail("the result is not one valid solid"));
    }
    let names = ev.name_result(&[&cut.names], &un.history, &un.shape, &BTreeMap::new(), None);
    ev.replace_body(bi, un.shape, names);
    Ok(true)
}

/// A face's section through its axis, in (distance from the axis, height along it) about a circle edge's centre.
enum Meridian {
    Line { at: glam::DVec2, dir: glam::DVec2 },
    Circle { center: glam::DVec2, radius: f64 },
}

/// What [`coaxial_round`] did.
pub enum Coaxial {
    /// Nothing: an edge that isn't such a circle.
    No,
    Built,
    /// Nothing: a ball rolls over another edge on its way round, and that couldn't be built either.
    OverEdge,
}

/// How far `q` is along a face's section from `from` (0) to `to` (1), below 0 or past 1 outside.
fn strip_place(m: &Meridian, from: glam::DVec2, to: glam::DVec2, q: glam::DVec2) -> f64 {
    match *m {
        Meridian::Line { .. } => (q - from).dot(to - from) / (to - from).length_squared(),
        Meridian::Circle { center, .. } => (from - center).angle_to(q - center) / (from - center).angle_to(to - center),
    }
}

/// The stretches of `edge` (parameters; past its last one where a closed edge's run crosses its start) where `place` is
/// between 0 and 1. None where a stretch ends with the edge.
fn strip_runs(edge: &Shape, place: &dyn Fn(DVec3) -> f64) -> FResult<Option<Vec<(f64, f64)>>> {
    const N: usize = 96;
    let info = edge.edge_info()?;
    let step = (info.last_param - info.first_param) / N as f64;
    let inside = |f: f64| -> FResult<f64> {
        let s = place(point_on(edge, &info, f)?);
        Ok(if s < -1e-6 { f64::INFINITY } else { s })
    };
    let at = (0..=N).map(|k| inside(info.first_param + step * k as f64)).collect::<FResult<Vec<f64>>>()?;
    // (A dip between two samples: from the nearest one on.)
    let mut seeds: Vec<f64> = (0..=N).filter(|&k| at[k] < 1.0).map(|k| info.first_param + step * k as f64).collect();
    if let Some(k) = (0..=N).filter(|&k| at[k].is_finite()).min_by(|&i, &j| at[i].total_cmp(&at[j]))
        && seeds.is_empty()
    {
        let (mut best, mut d) = ((at[k], info.first_param + step * k as f64), step * 0.5);
        while d > step * 1e-4 {
            let (l, r) = (inside(best.1 - d)?, inside(best.1 + d)?);
            if l.min(r) < best.0 {
                best = if l < r { (l, best.1 - d) } else { (r, best.1 + d) };
            } else {
                d *= 0.5;
            }
        }
        if best.0 < 1.0 - 1e-6 {
            seeds.push(best.1);
        }
    }
    let period = info.last_param - info.first_param;
    let mut runs: Vec<(f64, f64)> = Vec::new();
    for s in seeds {
        if runs.iter().any(|r| [s, s + period, s - period].iter().any(|x| (r.0..=r.1).contains(x))) {
            continue;
        }
        let mut ends = [s; 2];
        for (end, dir) in ends.iter_mut().zip([-1.0, 1.0]) {
            let (mut lo, mut hi) = (0.0, step * 0.25);
            while inside(s + dir * hi)? < 1.0 {
                (lo, hi) = (hi, hi + step * 0.25);
                if hi > period || (!info.closed && !(info.first_param..=info.last_param).contains(&(s + dir * hi))) {
                    return Ok(None);
                }
            }
            for _ in 0..60 {
                let m = (lo + hi) / 2.0;
                if inside(s + dir * m)? < 1.0 { lo = m } else { hi = m }
            }
            *end = s + dir * hi;
        }
        runs.push((ends[0], ends[1]));
    }
    Ok(Some(runs))
}

/// A point of an edge; a closed one's parameters go round.
fn point_on(edge: &Shape, info: &k::EdgeInfo, f: f64) -> FResult<DVec3> {
    let period = info.last_param - info.first_param;
    let f = if info.closed { info.first_param + (f - info.first_param).rem_euclid(period) } else { f.clamp(info.first_param, info.last_param) };
    Ok(edge.point_at(f)?)
}

/// The point of a section nearest `c`.
fn foot_on(m: &Meridian, c: glam::DVec2) -> glam::DVec2 {
    match *m {
        Meridian::Line { at, dir } => at + dir.normalize() * (c - at).dot(dir.normalize()),
        Meridian::Circle { center, radius } => center + (c - center).normalize() * radius,
    }
}

/// An axis `a` through `o`, angles about it from `x`.
struct Around {
    o: DVec3,
    a: DVec3,
    x: DVec3,
}

impl Around {
    fn section(&self, p: DVec3) -> glam::DVec2 {
        let h = (p - self.o).dot(self.a);
        glam::DVec2::new((p - self.o - self.a * h).length(), h)
    }
    fn is_axis(&self, at: DVec3, dir: DVec3, tol: f64) -> bool {
        dir.normalize().cross(self.a).length() < 1e-9 && self.section(at).x < tol
    }
    fn angle(&self, p: DVec3) -> f64 {
        let v = p - self.o;
        v.dot(self.a.cross(self.x)).atan2(v.dot(self.x))
    }
    fn at(&self, q: glam::DVec2, angle: f64) -> DVec3 {
        self.o + (self.x * angle.cos() + self.a.cross(self.x) * angle.sin()) * q.x + self.a * q.y
    }
}

/// A coaxial round's ball, in section: its centre, the edge's point, the arc's middle, the touch points on the face it
/// leaves over an edge and on the wall, and the wall's section carried out by the radius.
struct OverBall<'a> {
    r: f64,
    near: glam::DVec2,
    c: glam::DVec2,
    mid: glam::DVec2,
    t: [glam::DVec2; 2],
    wall: Meridian,
    wall_foot: &'a dyn Fn(glam::DVec2) -> glam::DVec2,
}

/// The face of `s` nearest `p`.
fn face_at(s: &Shape, p: DVec3) -> FResult<usize> {
    let near = s.faces().iter().map(|f| k::distance(f, &k::make_vertex(p)?).map(|d| d.distance)).collect::<Result<Vec<f64>, k::KernelError>>()?;
    (0..near.len()).min_by(|&i, &j| near[i].total_cmp(&near[j])).ok_or_else(|| fail("a round with no faces"))
}

/// The regions a concave coaxial round adds where its ball rolls over other edges on the way (`runs`: each edge and its
/// parameters there), and which face of each is the round: the torus between them, and over each a loft of the balls that
/// touch the wall and the edge. All run some way into the part under the two faces.
fn over_edge_tools(around: &Around, b: &OverBall, runs: &[(Shape, f64, f64)]) -> FResult<Vec<(Shape, usize)>> {
    use glam::DVec2;
    use std::f64::consts::TAU;
    const STATIONS: usize = 32;
    let deep = b.near + (b.near - b.c).normalize() * (b.r * 0.1);
    let section = |foot: DVec3, mid: DVec3, over: DVec3, deep: DVec3| -> FResult<Shape> {
        Ok(k::make_wire(&[k::make_arc_3pts(foot, mid, over)?, k::make_line(over, deep)?, k::make_line(deep, foot)?])?)
    };
    let own = |angle: f64| section(around.at(b.t[1], angle), around.at(b.mid, angle), around.at(b.t[0], angle), around.at(deep, angle));
    let mut out = Vec::new();
    let mut arcs: Vec<(f64, f64)> = Vec::new();
    for (edge, f0, f1) in runs {
        let (f0, f1) = (*f0, *f1);
        let info = edge.edge_info()?;
        let point = |f: f64| point_on(edge, &info, f);
        let (a0, a1) = (around.angle(point(f0)?), around.angle(point(f1)?));
        let turn = |x: f64| (x + TAU / 2.0).rem_euclid(TAU) - TAU / 2.0;
        // (The way round of the edge's own middle.)
        let forward = turn(around.angle(point((f0 + f1) / 2.0)?) - a0) > 0.0;
        arcs.push(if forward { (a0, a0 + (a1 - a0).rem_euclid(TAU)) } else { (a1, a1 + (a0 - a1).rem_euclid(TAU)) });
        let mut c = around.at(b.c, a0);
        let (mut secs, mut starts) = (vec![own(a0)?], vec![around.at(b.t[1], a0)]);
        let mut middle = DVec3::ZERO;
        for i in 1..STATIONS {
            // (Closer toward the ends, where the round leaves its face tangent: evenly, slivers of the face stuck out.)
            let f = f0 + (f1 - f0) * (1.0 - (std::f64::consts::PI * i as f64 / STATIONS as f64).cos()) / 2.0;
            let q = point(f)?;
            let h = (f1 - f0) * 1e-5;
            let along = (point(f + h)? - point(f - h)?).normalize();
            // The ball: its centre on the wall's section carried out, r from the edge, square to it.
            let mut off = f64::INFINITY;
            for _ in 0..30 {
                let s = around.section(c);
                let (g, n) = match b.wall {
                    Meridian::Line { at, dir } => {
                        let n = DVec2::new(-dir.y, dir.x).normalize();
                        ((s - at).dot(n), n)
                    }
                    Meridian::Circle { center, radius } => ((s - center).length() - radius, (s - center).normalize()),
                };
                let radial = (c - around.o - around.a * s.y).normalize();
                let miss = DVec3::new(g, (c - q).length() - b.r, (c - q).dot(along));
                off = miss.abs().max_element();
                if off < b.r * 1e-12 {
                    break;
                }
                let rows = glam::DMat3::from_cols(radial * n.x + around.a * n.y, (c - q).normalize(), along).transpose();
                if rows.determinant().abs() < 1e-12 {
                    return Err(fail("a ball with no place over the edge"));
                }
                c -= rows.inverse() * miss;
            }
            if off > b.r * 1e-9 {
                return Err(fail("a ball with no place over the edge"));
            }
            let angle = around.angle(c);
            let foot = around.at((b.wall_foot)(around.section(c)), angle);
            let mid = c + ((foot - c) + (q - c)).normalize() * b.r;
            if i == STATIONS / 2 {
                middle = mid;
            }
            secs.push(section(foot, mid, q, around.at(deep, angle))?);
            starts.push(foot);
        }
        secs.push(own(a1)?);
        starts.push(around.at(b.t[1], a1));
        let tool = k::loft_tool(&secs, false, &starts, true)?.shape;
        out.push((tool.clone(), face_at(&tool, middle)?));
    }
    arcs.sort_by(|p, q| p.0.total_cmp(&q.0));
    for (i, arc) in arcs.iter().enumerate() {
        let next = arcs[(i + 1) % arcs.len()].0;
        let span = (next - arc.1).rem_euclid(TAU);
        let s = k::revolve(&k::make_face_from_wire(&own(arc.1)?, true)?, around.o, around.a, span)?.shape;
        let at = face_at(&s, around.at(b.mid, arc.1 + span / 2.0))?;
        out.push((s, at));
    }
    if out.iter().any(|(s, _)| !s.is_valid() || s.count(ShapeType::Solid) != 1) {
        return Err(fail("a round over an edge didn't close"));
    }
    Ok(out)
}

/// The edges that make up one whole circle, and that circle as a single edge.
type Circle = (Vec<usize>, Shape);

/// `edges` as whole circles, each with the edges it is made of: a closed one, or the arcs between the same two faces that
/// make it up (a ball on a shaft: cut where the ball's seam meets it). None for anything else.
fn whole_circles(all: &[Shape], ef: &[Vec<u32>], edges: &[usize], tol: f64) -> FResult<Option<Vec<Circle>>> {
    let mut out: Vec<(Vec<usize>, Shape)> = Vec::new();
    for &e in edges {
        if out.iter().any(|(es, _)| es.contains(&e)) {
            continue;
        }
        let info = all[e].edge_info()?;
        let k::Curve::Circle { center, axis, radius, .. } = info.curve else { return Ok(None) };
        let Some(sides) = ef.get(e).filter(|f| f.len() == 2) else { return Ok(None) };
        if info.closed {
            out.push((vec![e], all[e].clone()));
            continue;
        }
        let (mut arcs, mut length) = (Vec::new(), 0.0);
        for &j in edges {
            let other = all[j].edge_info()?;
            if ef.get(j).is_some_and(|f| f.len() == 2 && f.iter().all(|x| sides.contains(x)))
                && matches!(other.curve, k::Curve::Circle { center: c, axis: a, radius: r, .. } if c.distance(center) < tol && (r - radius).abs() < tol && a.cross(axis).length() < 1e-9)
            {
                arcs.push(j);
                length += other.length;
            }
        }
        if (length - std::f64::consts::TAU * radius).abs() > tol {
            return Ok(None);
        }
        out.push((arcs, k::make_circle(center, axis, radius)?));
    }
    Ok(Some(out))
}

/// A round wider than the narrow cone face beside its edge, in section.
struct PastNarrow {
    /// The ball's centre.
    c: glam::DVec2,
    /// The narrow face's far rim, and where the ball meets the face past it (the rim itself with overflow off).
    rim: glam::DVec2,
    end: glam::DVec2,
    /// Out of the part at the rim.
    out: glam::DVec2,
}

/// The round of a convex circle whose ball touches the face `f` (a chamfer's cone, or the face beside one) past its far rim
/// (live round-wider-chamfer-1225, a chamfered cylinder's upper circle): with overflow on the ball stays on both faces carried
/// on (`c`) and the face past the rim cuts it; off, it rolls on the rim and on the other face (`wall`: the ball's centre's line
/// `r` from it). None unless the far rim is one whole convex circle, not picked, to a plane, cylinder or cone about the axis.
fn past_narrow((faces, ef, all): (&[Shape], &[Vec<u32>], &[Shape]), f: u32, (es, picked): (&[usize], &[usize]), around: &Around, (near, c, r, wall): (glam::DVec2, glam::DVec2, f64, &Meridian), (overflow, tol): (bool, f64)) -> FResult<Option<PastNarrow>> {
    use glam::DVec2;
    let far: Vec<usize> = (0..ef.len()).filter(|j| !es.contains(j) && ef[*j].contains(&f) && ef[*j].iter().any(|x| *x != f)).collect();
    if far.is_empty() || far.iter().any(|j| picked.contains(j)) {
        return Ok(None);
    }
    let Some(circles) = whole_circles(all, ef, &far, tol)? else { return Ok(None) };
    let [(pieces, whole)] = circles.as_slice() else { return Ok(None) };
    let [a, b] = ef[pieces[0]][..] else { return Ok(None) };
    let next = &faces[if a == f { b } else { a } as usize];
    let k::Curve::Circle { center, axis, radius, .. } = whole.edge_info()?.curve else { return Ok(None) };
    if !around.is_axis(center, axis, tol) {
        return Ok(None);
    }
    let rim = DVec2::new(radius, (center - around.o).dot(around.a));
    let on = around.at(rim, 0.0);
    match next.face_surface()? {
        k::Surface::Plane(pl) if pl.normal.normalize().cross(around.a).length() < 1e-9 => {}
        k::Surface::Cylinder { origin, axis, .. } | k::Surface::Cone { origin, axis, .. } if around.is_axis(origin, axis, tol) => {}
        _ => return Ok(None),
    }
    let section = |n: DVec3| DVec2::new(n.dot(around.x), n.dot(around.a)).normalize();
    let (own, past) = (section(faces[f as usize].normal_at_point(on)?), section(next.normal_at_point(on)?));
    let out = (own + past).normalize();
    // (Convex, the narrow face inside the next one's plane.)
    if (near - rim).dot(past) >= -1e-3 * (near - rim).length() {
        return Ok(None);
    }
    let on_rim = || {
        let Meridian::Line { at, dir } = *wall else { return None };
        let d = dir.normalize();
        let t = (rim - at).dot(d);
        let h2 = r * r - (at + d * t - rim).length_squared();
        if h2 <= 0.0 {
            return None;
        }
        let ends = [at + d * (t - h2.sqrt()), at + d * (t + h2.sqrt())];
        let c = if ends[0].distance(c) < ends[1].distance(c) { ends[0] } else { ends[1] };
        // (The ball over the rim, not over the face before it.)
        ((c - rim).dot(rim - near) > 0.0 && c.x > r).then_some(PastNarrow { c, rim, end: rim, out })
    };
    if !overflow {
        return Ok(on_rim());
    }
    let into = if past.perp().dot(own) < 0.0 { past.perp() } else { -past.perp() };
    let m = (c - rim).dot(into);
    let h2 = r * r - (c - rim - into * m).length_squared();
    if h2 <= 0.0 {
        return Ok(None);
    }
    let Some(way) = [m - h2.sqrt(), m + h2.sqrt()].into_iter().find(|w| *w > 0.0) else { return Ok(None) };
    // (So near the rim the kernel, whose tolerance is 1e-7 m, takes both circles for one: the ball meets the rim itself.)
    if way < 4e-7 {
        return Ok(on_rim());
    }
    let end = rim + into * way;
    for k in 0..8 {
        if !next.contains_point(around.at(end, k as f64 * std::f64::consts::FRAC_PI_4), tol)? {
            return Ok(None);
        }
    }
    Ok(Some(PastNarrow { c, rim, end, out }))
}

/// Rounds of whole circles between faces of revolution about the circle's axis, a torus or sphere among them (cf-snap-hook's
/// Fillet 5: R1 where the bosses' R5 rounds meet the case's floor): the round is a torus, the 2D round of the two faces'
/// sections revolved, the region between it and the edge added (concave) or cut away (convex). OCCT approximates it in
/// sixteen B-spline pieces an edge (live: one face). Between a cone and a cylinder, plane or cone only where the ball is
/// wider than one of them ([`past_narrow`]). Nothing done unless every edge is such a circle.
pub fn coaxial_round(ev: &mut EvalCtx, bi: usize, edges: &[usize], r: f64) -> FResult<Coaxial> {
    use super::sheetmetal_util::body_named;
    use glam::DVec2;
    let body = ev.ctx.bodies[bi].clone();
    let shape = &body.shape;
    let scale = shape.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0).max(1e-9);
    let tol = scale * 1e-9;
    let faces = shape.faces();
    let (ef, all_edges) = (shape.edge_faces()?, shape.edges());
    let feature = ev.feature;
    let (mut cuts, mut adds) = (Vec::new(), Vec::new());
    let (mut cut_edges, mut add_edges) = (Vec::new(), Vec::new());
    let (mut rolled, mut narrow) = (false, false);
    let Some(circles) = whole_circles(&all_edges, &ef, edges, tol * 1e3)? else { return Ok(Coaxial::No) };
    let in_pieces = circles.iter().any(|(es, _)| es.len() > 1);
    for (es, edge) in circles {
        let e = es[0];
        let info = edge.edge_info()?;
        let k::Curve::Circle { center: o, axis, .. } = info.curve else { return Ok(Coaxial::No) };
        let fs = &ef[e];
        let a = axis.normalize();
        let p0 = info.start;
        let x = (p0 - o - a * (p0 - o).dot(a)).normalize();
        let to3 = |q: DVec2| o + x * q.x + a * q.y;
        let to2 = |q: DVec3| DVec2::new((q - o).dot(x), (q - o).dot(a));
        let on_axis = |c: DVec3, ax: DVec3| ax.normalize().cross(a).length() < 1e-9 && (c - o - a * (c - o).dot(a)).length() < tol * 1e3;
        let ff = [&faces[fs[0] as usize], &faces[fs[1] as usize]];
        let (mut curved, mut cone) = (false, false);
        let mut mer = Vec::new();
        for f in ff {
            let n = f.normal_at_point(p0)?.normalize();
            let line = || Meridian::Line { at: to2(p0), dir: DVec2::new(-n.dot(a), n.dot(x)) };
            mer.push(match f.face_surface()? {
                k::Surface::Plane(pl) if pl.normal.normalize().cross(a).length() < 1e-9 => line(),
                k::Surface::Cylinder { origin, axis, .. } if on_axis(origin, axis) => line(),
                k::Surface::Cone { origin, axis, .. } if on_axis(origin, axis) => {
                    cone = true;
                    line()
                }
                k::Surface::Torus { center, axis, major_radius, minor_radius } if on_axis(center, axis) => {
                    curved = true;
                    Meridian::Circle { center: DVec2::new(major_radius, (center - o).dot(a)), radius: minor_radius }
                }
                k::Surface::Sphere { center, radius, .. } if on_axis(center, a) => {
                    curved = true;
                    Meridian::Circle { center: DVec2::new(0.0, (center - o).dot(a)), radius }
                }
                _ => return Ok(Coaxial::No),
            });
        }
        if !curved && !cone {
            return Ok(Coaxial::No);
        }
        let fr = frame_at(shape, ff, p0, edge.tangent_at(info.first_param)?.normalize(), scale)?;
        let convex = fr.u[0].dot(fr.m[1]) > 0.0;
        if !curved && !convex {
            return Ok(Coaxial::No);
        }
        // The ball's centre: r from both sections, on the material's side of both (convex) or the air's.
        let side = |i: usize| to2(o + fr.m[i] * if convex { 1.0 } else { -1.0 });
        let offset = |i: usize| -> Meridian {
            let s = side(i);
            match mer[i] {
                Meridian::Line { at, dir } => {
                    let nrm = DVec2::new(-dir.y, dir.x).normalize();
                    Meridian::Line { at: at + nrm * (r * nrm.dot(s).signum()), dir }
                }
                Meridian::Circle { center, radius } => {
                    let away = (to2(p0) - center).dot(s) > 0.0;
                    Meridian::Circle { center, radius: if away { radius + r } else { radius - r } }
                }
            }
        };
        let near = to2(p0);
        let cands: Vec<DVec2> = match (offset(0), offset(1)) {
            (Meridian::Line { at: a0, dir: d0 }, Meridian::Line { at: a1, dir: d1 }) => {
                let den = d0.perp_dot(d1);
                if den.abs() < 1e-12 { vec![] } else { vec![a0 + d0 * ((a1 - a0).perp_dot(d1) / den)] }
            }
            (Meridian::Line { at, dir }, Meridian::Circle { center, radius }) | (Meridian::Circle { center, radius }, Meridian::Line { at, dir }) => {
                let d = dir.normalize();
                let t = (center - at).dot(d);
                let h2 = radius * radius - (at + d * t - center).length_squared();
                if h2 < 0.0 { vec![] } else { vec![at + d * (t - h2.sqrt()), at + d * (t + h2.sqrt())] }
            }
            (Meridian::Circle { center: c0, radius: r0 }, Meridian::Circle { center: c1, radius: r1 }) => {
                let dd = (c1 - c0).length();
                if dd < 1e-12 || dd > r0 + r1 || dd < (r0 - r1).abs() {
                    vec![]
                } else {
                    let l = (r0 * r0 - r1 * r1 + dd * dd) / (2.0 * dd);
                    let h = (r0 * r0 - l * l).max(0.0).sqrt();
                    let u = (c1 - c0) / dd;
                    let m = c0 + u * l;
                    vec![m + u.perp() * h, m - u.perp() * h]
                }
            }
        };
        let Some(mut c) = cands.into_iter().filter(|c| c.x > r).min_by(|p, q| (*p - near).length().total_cmp(&(*q - near).length())) else { return Ok(Coaxial::No) };
        if (c - near).length() > 4.0 * r {
            return Ok(Coaxial::No);
        }
        let mut t = [foot_on(&mer[0], c), foot_on(&mer[1], c)];
        let around = Around { o, a, x };
        let mut fits = [true; 2];
        for i in 0..2 {
            if (to3(t[i]) - p0).dot(fr.u[i]) <= 0.0 {
                return Ok(Coaxial::No);
            }
            fits[i] = ff[i].contains_point(to3(t[i]), scale * 1e-7)?;
        }
        // The narrow face's side, its far rim and where the ball ends past it.
        let past = match (curved, fits) {
            (true, [true, true]) => None,
            (false, [false, true] | [true, false]) => {
                let i = usize::from(fits[0]);
                let at = (near, c, r, &offset(1 - i));
                let Some(p) = past_narrow((&faces, &ef, &all_edges), fs[i], (&es, edges), &around, at, (ev.bool("allowEdgeOverflow"), scale * 1e-7))? else { return Ok(Coaxial::No) };
                c = p.c;
                t[i] = p.end;
                t[1 - i] = foot_on(&mer[1 - i], c);
                if !ff[1 - i].contains_point(to3(t[1 - i]), scale * 1e-7)? {
                    return Ok(Coaxial::No);
                }
                Some((i, p.rim, p.out))
            }
            _ => return Ok(Coaxial::No),
        };
        let mid = c + if past.is_some() { ((t[0] - c) + (t[1] - c)).normalize() } else { (near - c).normalize() } * r;
        let ename = body.edges[e].clone();
        let blend = Arc::new(TopoName::face(feature, Role::Blend(ename.clone())));
        let generated = Arc::new(TopoName::face(feature, Role::Generated(ename)));
        // Another edge of a face between the edge and its touch circle (a flat cut into the ball): the round rolls over it
        // there (live's DIN 444 eye bolts; the torus ran on past the flat, a bump of the ball left).
        let mut over: [Vec<(Shape, f64, f64)>; 2] = Default::default();
        for (i, m) in mer.iter().enumerate() {
            if past.is_some_and(|(n, ..)| n == i) {
                continue;
            }
            // (Not a seam: both its sides on this face.)
            let rim: Vec<&Shape> = (0..all_edges.len()).filter(|j| !es.contains(j)).filter(|&j| ef.get(j).is_some_and(|f| f.contains(&fs[i]) && f.iter().any(|x| *x != fs[i]))).map(|j| &all_edges[j]).collect();
            for other in &rim {
                // (An arc by its whole circle: a rim in pieces, cut where a seam meets it, runs on over their ends.)
                let info = other.edge_info()?;
                let whole = match info.curve {
                    k::Curve::Circle { center, axis, radius, .. } if !info.closed => k::make_circle(center, axis, radius)?,
                    _ => (*other).clone(),
                };
                let Some(runs) = strip_runs(&whole, &|p| strip_place(m, near, t[i], around.section(p)))? else { return Ok(Coaxial::OverEdge) };
                let winfo = whole.edge_info()?;
                for (p, q) in runs {
                    let at = |f: f64| point_on(&whole, &winfo, p + (q - p) * f);
                    if !info.closed {
                        if k::point_distances(&[at(0.5)?], other)?[0] > scale * 1e-7 || over[i].iter().any(|o| o.0.edge_info().is_ok_and(|x| point_on(&o.0, &x, (o.1 + o.2) / 2.0).is_ok_and(|x| at(0.5).is_ok_and(|y| x.distance(y) < scale * 1e-7)))) {
                            continue;
                        }
                        for f in [0.0, 0.25, 0.75, 1.0] {
                            let c = at(f)?;
                            if !rim.iter().any(|r| k::point_distances(&[c], r).is_ok_and(|d| d[0] < scale * 1e-7)) {
                                return Ok(Coaxial::OverEdge);
                            }
                        }
                    }
                    over[i].push((whole.clone(), p, q));
                }
            }
        }
        if over.iter().any(|x| !x.is_empty()) {
            let i = usize::from(over[0].is_empty());
            if past.is_some() {
                return Ok(Coaxial::No);
            }
            if convex || !over[1 - i].is_empty() {
                return Ok(Coaxial::OverEdge);
            }
            let ball = OverBall { r, near, c, mid, t: [t[i], t[1 - i]], wall: offset(1 - i), wall_foot: &|c| foot_on(&mer[1 - i], c) };
            let Ok(tools) = over_edge_tools(&around, &ball, &over[i]) else { return Ok(Coaxial::OverEdge) };
            rolled = true;
            for (shape, round) in tools {
                let names = (0..shape.count(ShapeType::Face)).map(|n| if n == round { blend.clone() } else { generated.clone() }).collect();
                adds.push(NamedShape::new(shape, names));
            }
            continue;
        }
        // Along a section from the edge's point to its touch point.
        let along = |m: &Meridian, from: DVec2, to: DVec2| -> FResult<Shape> {
            Ok(match *m {
                Meridian::Line { .. } => k::make_line(to3(from), to3(to))?,
                Meridian::Circle { center, radius } => {
                    let mid = center + ((from - center).normalize() + (to - center).normalize()).normalize() * radius;
                    k::make_arc_3pts(to3(from), to3(mid), to3(to))?
                }
            })
        };
        // (Over the narrow face to its rim; a ball that ends past it runs on out of the part and the region is closed there:
        // the piece between the rim and the ball may be as short as the tolerance.)
        let (mut lines, mut ends) = (Vec::new(), t);
        for (i, m) in mer.iter().enumerate() {
            match past {
                Some((n, rim, out)) if n == i => {
                    narrow = true;
                    if rim.distance(t[i]) > tol {
                        let by = (r * 0.05).min(1e-5);
                        let (arm, on) = (t[i] - c, by / r);
                        let turn = |a: f64| c + DVec2::from_angle(a).rotate(arm);
                        ends[i] = if (turn(on) - t[i]).dot(out) > 0.0 { turn(on) } else { turn(-on) };
                        let corner = rim + out * by;
                        lines.push(k::make_line(to3(near), to3(corner))?);
                        lines.push(k::make_line(to3(corner), to3(ends[i]))?);
                    } else {
                        lines.push(k::make_line(to3(near), to3(rim))?);
                    }
                }
                _ => lines.push(along(m, near, t[i])?),
            }
        }
        lines.push(k::make_arc_3pts(to3(ends[0]), to3(mid), to3(ends[1]))?);
        let wire = k::make_wire(&lines)?;
        let tool = k::revolve(&k::make_face_from_wire(&wire, true)?, o, a, std::f64::consts::TAU)?;
        if !tool.shape.is_valid() || tool.shape.count(ShapeType::Solid) != 1 {
            return Err(fail("the coaxial round's region didn't revolve"));
        }
        let names: Vec<Name> = tool
            .shape
            .faces()
            .iter()
            .map(|f| match f.face_surface() {
                Ok(k::Surface::Torus { major_radius, minor_radius, .. }) if (minor_radius - r).abs() < tol * 1e3 && (major_radius - c.x).abs() < tol * 1e3 => blend.clone(),
                _ => generated.clone(),
            })
            .collect();
        let named = NamedShape::new(tool.shape, names);
        if convex {
            cuts.push(named);
            cut_edges.push(edge);
        } else {
            adds.push(named);
            add_edges.push(edge);
        }
    }
    // Built directly where they can be (the tools' touch circles put on the part's faces, no Boolean: cf-snap-hook's
    // Fillet 5, the bosses' rounds into the floor, its Boolean 50 of 64 ms).
    if !rolled && !narrow && !in_pieces {
        let tools: Vec<Shape> = cuts.iter().chain(&adds).map(|t| t.shape.clone()).collect();
        let rims: Vec<Shape> = cut_edges.iter().chain(&add_edges).cloned().collect();
        if let Ok(res) = k::blend_direct(shape, &tools, &rims)
            && res.shape.count(ShapeType::Solid) == 1
        {
            let names = ev.name_result(&[&body.shape_names()], &res.history, &res.shape, &BTreeMap::new(), Some(&super::detail::blend_role));
            let un = k::unify_same_domain(&res.shape)?;
            if un.shape.is_valid() && un.shape.count(ShapeType::Solid) == 1 {
                let names = ev.name_result(&[&crate::regen::eval::names_for(&res.shape, names)], &un.history, &un.shape, &BTreeMap::new(), None);
                ev.replace_body(bi, un.shape, names);
                return Ok(Coaxial::Built);
            }
        }
    }
    let mut named = body_named(&body);
    // (Over edges: a tool at a time. OCCT fails on them together for the M24 and M30 eye bolts.)
    let together = |n: usize| if rolled { 1 } else { n.max(1) };
    let steps = cuts.chunks(together(cuts.len())).map(|t| (k::BooleanOp::Cut, t)).chain(adds.chunks(together(adds.len())).map(|t| (k::BooleanOp::Fuse, t)));
    for (op, tools) in steps {
        // (At the working scale, an added region glued: OCCT's Boolean of tools lying on the tori they round took
        // 306 ms in metres, 38 so.)
        let glue = if op == k::BooleanOp::Fuse && !rolled { k::Glue::Shift } else { k::Glue::Off };
        let opts = k::BooleanOptions { glue, scaled: true, ..Default::default() };
        let shapes: Vec<Shape> = tools.iter().map(|t| t.shape.clone()).collect();
        let res = k::boolean(op, std::slice::from_ref(&named.shape), &shapes, &opts)?;
        if !within_tools(&named.shape, &res.shape, op, tools) {
            return Err(fail("the rounds' Booleans lost the part"));
        }
        let mut args: Vec<&crate::naming::ShapeNames> = vec![&named.names];
        args.extend(tools.iter().map(|t| &t.names));
        let n = ev.name_result(&args, &res.history, &res.shape, &BTreeMap::new(), None);
        named = NamedShape::new(res.shape, n);
    }
    let un = k::unify_same_domain(&named.shape)?;
    if !un.shape.is_valid() || un.shape.count(ShapeType::Solid) != 1 {
        return Err(fail("the result is not one valid solid"));
    }
    let names = ev.name_result(&[&named.names], &un.history, &un.shape, &BTreeMap::new(), None);
    ev.replace_body(bi, un.shape, names);
    Ok(Coaxial::Built)
}

/// A round of a closed edge where a cylinder (a tube) meets another face (a wall), overflow off, whose ball would
/// touch the tube past its end: there the ball rolls over the tube's end rim instead, touching the wall and the rim
/// edge (live c2-impeller-loft's Fillet 1: R10 where its stern tube meets the housing, face JWO between the round and
/// the rim). Built as OCCT's round on the part with the tube run on past its end, less what lies between the two balls
/// that touch the tube exactly at the rim, and there a loft of the rim balls' sections. `Ok(false)` (nothing done)
/// unless the edge is such a loop and some ball has to roll over the rim.
pub fn cliff_end_round(ev: &mut EvalCtx, bi: usize, edges: &[usize], r: f64) -> FResult<bool> {
    let &[e] = edges else { return Ok(false) };
    let body = ev.ctx.bodies[bi].clone();
    let shape = &body.shape;
    let faces = shape.faces();
    let ef = shape.edge_faces()?;
    let edge = shape.sub_shape(ShapeType::Edge, e)?;
    if !edge.edge_info()?.closed {
        return Ok(false);
    }
    let Some(&[f0, f1]) = ef.get(e).map(|f| f.as_slice()) else { return Ok(false) };
    let (tube_i, wall_i) = match (faces[f0 as usize].face_surface()?, faces[f1 as usize].face_surface()?) {
        (k::Surface::Cylinder { .. }, k::Surface::Cylinder { .. }) => return Ok(false),
        (k::Surface::Cylinder { .. }, _) => (f0 as usize, f1 as usize),
        (_, k::Surface::Cylinder { .. }) => (f1 as usize, f0 as usize),
        _ => return Ok(false),
    };
    let k::Surface::Cylinder { axis, radius: rt, .. } = faces[tube_i].face_surface()? else { return Ok(false) };
    let axis = axis.normalize();
    let wall = faces[wall_i].clone();
    let scale = shape.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0).max(1e-9);
    // The tube's end rim: a whole circle of it between it and a plane across the axis.
    let rim = ef.iter().enumerate().find_map(|(i, fs)| {
        if i == e || !fs.contains(&(tube_i as u32)) || fs.len() != 2 {
            return None;
        }
        let cap = fs.iter().copied().find(|&f| f as usize != tube_i)? as usize;
        let k::Surface::Plane(pl) = faces[cap].face_surface().ok()? else { return None };
        let info = shape.sub_shape(ShapeType::Edge, i).ok()?.edge_info().ok()?;
        let k::Curve::Circle { center, .. } = info.curve else { return None };
        (pl.normal.normalize().dot(axis).abs() > 1.0 - 1e-9 && info.closed).then_some((center, cap))
    });
    let Some((rim_center, cap_i)) = rim else { return Ok(false) };
    // Out of the tube's end: the cap's outward normal.
    let out = if faces[cap_i].normal_at_point(rim_center)?.dot(axis) >= 0.0 { axis } else { -axis };
    let x_dir = axis.any_orthonormal_vector();
    let y_dir = axis.cross(x_dir);
    // The wall's nearest point and normal: Newton steps on its parameters from the last answer (the balls move a
    // little at a time), OCCT's projection where they don't settle (~1.7 ms on the impeller's 111-pole wall).
    let bounds = wall.uv_bounds()?;
    let hint = std::cell::Cell::new(None::<DVec2>);
    // (The wall read once as NURBS where it is a B-spline: its normal's side is the face's, checked at the first foot.)
    let nurbs = wall.face_nurbs()?;
    let side = std::cell::Cell::new(0.0f64);
    // [S, Su, Sv, Suu, Suv, Svv, the face's normal].
    let eval = |uv: DVec2| -> FResult<[DVec3; 7]> {
        match (&nurbs, side.get()) {
            (Some(ns), sg) if sg != 0.0 => {
                let [s0, su, sv, suu, suv, svv] = ns.derivs(uv.x, uv.y);
                Ok([s0, su, sv, suu, suv, svv, su.cross(sv) * sg])
            }
            _ => {
                let [su, sv, suu, suv, svv, n] = wall.d2_at_uvs(&[uv])?[0];
                Ok([wall.point_at_uv(uv.x, uv.y)?, su, sv, suu, suv, svv, n])
            }
        }
    };
    let foot_on = |p: DVec3, check: bool| -> FResult<(DVec3, DVec3)> {
        if let Some(mut uv) = hint.get() {
            for _ in 0..16 {
                let [s0, su, sv, suu, suv, svv, n] = eval(uv)?;
                let d = p - s0;
                let (a, b, c) = (su.dot(su) - d.dot(suu), su.dot(sv) - d.dot(suv), sv.dot(sv) - d.dot(svv));
                let det = a * c - b * b;
                if det.abs() < 1e-300 {
                    break;
                }
                let (r1, r2) = (su.dot(d), sv.dot(d));
                let step = DVec2::new((r1 * c - r2 * b) / det, (a * r2 - b * r1) / det);
                uv = DVec2::new((uv.x + step.x).clamp(bounds[0], bounds[1]), (uv.y + step.y).clamp(bounds[2], bounds[3]));
                if (su * step.x + sv * step.y).length() < scale * 1e-9 {
                    let s1 = eval(uv)?[0];
                    let n = n.normalize();
                    // (A foot inside the face's parameters, the offset along its normal.)
                    let along = (p - s1).cross(n).length() <= scale * 1e-9;
                    if along && (!check || wall.contains_uv(uv.x, uv.y, scale * 1e-7).unwrap_or(false)) {
                        hint.set(Some(uv));
                        return Ok((s1, n));
                    }
                    break;
                }
            }
        }
        let pr = wall.project_point(p)?;
        if side.get() == 0.0 && nurbs.is_some() {
            let [_, su, sv, ..] = nurbs.as_ref().map(|ns| ns.derivs(pr.u, pr.v)).unwrap_or([DVec3::ZERO; 6]);
            let n = wall.normal_at_uv(pr.u, pr.v)?;
            side.set(if su.cross(sv).dot(n) >= 0.0 { 1.0 } else { -1.0 });
        }
        hint.set(Some(DVec2::new(pr.u, pr.v)));
        Ok((pr.point, wall.normal_at_uv(pr.u, pr.v)?.normalize()))
    };
    // (On the face checked only for the touches: the solvers' steps may look a little past its edge.)
    let foot = |p: DVec3| foot_on(p, false);
    let touch = |p: DVec3| -> FResult<DVec3> { Ok(foot_on(p, true)?.0) };
    // Signed distance from the wall's surface: positive in the air.
    let sd = |p: DVec3| -> FResult<f64> {
        let (q, n) = foot(p)?;
        Ok((p - q).dot(n))
    };
    // The ball touching the rim at angle `a` and the wall: its tilt past the rim plane (0: it touches the tube at the
    // rim), centre, touch points on the rim and the wall. None where no such ball reaches the wall. (Secant steps: each
    // step projects onto the wall, ~ms on a dense spline.)
    let ball = |a: f64| -> FResult<Option<(f64, DVec3, DVec3, DVec3)>> {
        let u = x_dir * a.cos() + y_dir * a.sin();
        let kp = rim_center + u * rt;
        let f = |psi: f64| -> FResult<f64> { Ok(sd(kp + (u * psi.cos() + out * psi.sin()) * r)? - r) };
        let (mut x0, mut x1) = (0.0f64, 0.5f64);
        let (mut f0, mut f1) = (f(x0)?, f(x1)?);
        for _ in 0..30 {
            if (f1 - f0).abs() < 1e-300 {
                break;
            }
            let x2 = (x1 - f1 * (x1 - x0) / (f1 - f0)).clamp(-1.2, 1.5);
            (x0, f0) = (x1, f1);
            x1 = x2;
            f1 = f(x1)?;
            if f1.abs() < scale * 1e-10 {
                break;
            }
        }
        if !f1.is_finite() || f1.abs() > scale * 1e-7 {
            return Ok(None);
        }
        let c = kp + (u * x1.cos() + out * x1.sin()) * r;
        Ok(Some((x1, c, kp, touch(c)?)))
    };
    // The rim angles whose ball tilts past the rim plane: one run of them, its ends where the tilt is 0.
    const N: usize = 36;
    let step = std::f64::consts::TAU / N as f64;
    let tilts: Vec<Option<f64>> = (0..N).map(|k| ball(k as f64 * step).map(|b| b.map(|b| b.0))).collect::<FResult<_>>()?;
    let past = |k: usize| tilts[k % N].is_some_and(|t| t > 0.0);
    let Some(start) = (0..N).find(|&k| past(k) && !past(k + N - 1)) else { return Ok(false) };
    let len = (0..N).take_while(|&j| past(start + j)).count();
    if len >= N - 1 || (0..N).filter(|&k| past(k)).count() != len {
        return Ok(false);
    }
    // The tilt's zero between an angle not past (`lo`) and one past (`hi`): secant steps on the tilt.
    let edge_at = |lo: f64, hi: f64| -> FResult<f64> {
        let tilt = |a: f64| -> FResult<Option<f64>> { Ok(ball(a)?.map(|b| b.0)) };
        let (Some(mut t0), Some(mut t1)) = (tilt(lo)?, tilt(hi)?) else { return Ok(0.5 * (lo + hi)) };
        let (mut x0, mut x1) = (lo, hi);
        for _ in 0..20 {
            if (t1 - t0).abs() < 1e-300 {
                break;
            }
            let x2 = (x1 - t1 * (x1 - x0) / (t1 - t0)).clamp(lo.min(hi), lo.max(hi));
            (x0, t0) = (x1, t1);
            x1 = x2;
            let Some(t) = tilt(x1)? else { break };
            t1 = t;
            if t1.abs() < 1e-10 {
                break;
            }
        }
        Ok(x1)
    };
    let a0 = edge_at((start as f64 - 1.0) * step, start as f64 * step)?;
    let a1 = edge_at((start + len) as f64 * step, (start + len - 1) as f64 * step)?;
    // The balls all round by their angle about the tube's axis: on the tube (centre rt + r from the axis, the wall r
    // away) except over the rim's band [a0, a1], where they roll over the rim (`ball`).
    let dir = |a: f64| x_dir * a.cos() + y_dir * a.sin();
    let tube_ball = |a: f64, guess: f64| -> FResult<Option<(DVec3, DVec3, DVec3)>> {
        let u = dir(a);
        let f = |s: f64| -> FResult<f64> { Ok(sd(rim_center + out * s + u * (rt + r))? - r) };
        let (mut x0, mut x1) = (guess, guess - 0.1 * r);
        let (mut f0, mut f1) = (f(x0)?, f(x1)?);
        for _ in 0..40 {
            if (f1 - f0).abs() < 1e-300 {
                break;
            }
            let x2 = x1 - f1 * (x1 - x0) / (f1 - f0);
            (x0, f0) = (x1, f1);
            x1 = x2;
            f1 = f(x1)?;
            if f1.abs() < scale * 1e-11 {
                break;
            }
        }
        if !f1.is_finite() || f1.abs() > scale * 1e-8 {
            return Ok(None);
        }
        let c = rim_center + out * x1 + u * (rt + r);
        Ok(Some((c, rim_center + out * x1 + u * rt, touch(c)?)))
    };
    // The balls' arcs from the tube (or rim) to the wall: over the rim (live's JWO) from a0 to a1, on the tube (JWK)
    // from a1 round to a0, each run of arcs lofted into its face.
    let arc = |(c, kp, tw): (DVec3, DVec3, DVec3)| -> FResult<Shape> {
        Ok(k::make_wire(&[k::make_arc_3pts(kp, c + (0.5 * (kp + tw) - c).normalize() * r, tw)?])?)
    };
    // Sections ~3° apart, and one at the tube's seam (where its face and the rim are split: the faces' edges must pass
    // through that point to sew).
    let seam = faces[tube_i].edges().into_iter().find_map(|x| {
        let i = x.edge_info().ok()?;
        let k::Curve::Line { .. } = i.curve else { return None };
        let v = i.start - rim_center;
        Some(v.dot(y_dir).atan2(v.dot(x_dir)))
    });
    let angles = |from: f64, to: f64| -> Vec<f64> {
        let n = ((to - from) / 3f64.to_radians()).ceil().max(2.0) as usize;
        let mut v: Vec<f64> = (0..=n).map(|j| from + (to - from) * j as f64 / n as f64).collect();
        if let Some(s) = seam {
            let s = from + (s - from).rem_euclid(std::f64::consts::TAU);
            let step = (to - from) / n as f64;
            if s > from + 0.05 * step && s < to - 0.05 * step && !v.iter().any(|a| (a - s).abs() < 1e-9) {
                v.retain(|a| (a - s).abs() > 0.3 * step || *a == from || *a == to);
                v.push(s);
                v.sort_by(f64::total_cmp);
            }
        }
        v
    };
    let (mut over, mut on) = (Vec::new(), Vec::new());
    for a in angles(a0, a1) {
        let Some((_, c, kp, tw)) = ball(a)? else { return Err(fail("a rim ball doesn't reach the wall")) };
        over.push((a, c, kp, tw));
    }
    let last = over.len() - 1;
    on.push(over[last]);
    let mut guess = (over[last].2 - rim_center).dot(out);
    let around = angles(a1, a0 + std::f64::consts::TAU);
    for &a in &around[1..around.len() - 1] {
        let Some((c, kp, tw)) = tube_ball(a, guess)? else { return Err(fail("a ball on the tube doesn't reach the wall")) };
        guess = (kp - rim_center).dot(out);
        on.push((a, c, kp, tw));
    }
    on.push(over[0]);
    let face_of = |run: &[(f64, DVec3, DVec3, DVec3)]| -> FResult<Shape> {
        let arcs: Vec<Shape> = run.iter().map(|&(_, c, kp, tw)| arc((c, kp, tw))).collect::<FResult<_>>()?;
        Ok(k::loft(&arcs, &k::LoftOptions { solid: false, ..Default::default() })?.shape)
    };
    let (jwo, jwk) = (face_of(&over)?, face_of(&on)?);
    // Their edges along the touches (not the end arcs): the wall's (through the wall touches) and the tube's.
    let along = |f: &Shape, run: &[(f64, DVec3, DVec3, DVec3)], pick: fn(&(f64, DVec3, DVec3, DVec3)) -> DVec3| -> FResult<Shape> {
        let mid = pick(&run[run.len() / 2]);
        let v = k::make_vertex(mid)?;
        f.edges().into_iter().min_by(|x, y| k::distance(x, &v).map_or(f64::INFINITY, |d| d.distance).total_cmp(&k::distance(y, &v).map_or(f64::INFINITY, |d| d.distance))).ok_or_else(|| fail("a blend face without edges"))
    };
    let wall_curves = [along(&jwo, &over, |b| b.3)?, along(&jwk, &on, |b| b.3)?];
    let tube_curve = along(&jwk, &on, |b| b.2)?;
    // The wall, the tube and the end's cap split by the faces' touch edges as they are (they lie on them within the
    // loft's tolerance, and the blend faces sew to the same curves; the three together, so the rim they share splits
    // alike; only these: the whole part's split checked the curves against every face, 0.6 s on the impeller). The
    // wall's and the tube's pieces along the edge (between it and the touches) are under the round.
    let part_names = body.shape_names();
    let trio = Shape::compound(&[wall.clone(), faces[tube_i].clone(), faces[cap_i].clone()]);
    let trio_names = crate::regen::eval::names_for(&trio, vec![part_names.faces[wall_i].clone(), part_names.faces[tube_i].clone(), part_names.faces[cap_i].clone()]);
    let curves = [wall_curves[0].clone(), wall_curves[1].clone(), tube_curve];
    let on_edge = |f: &Shape| {
        f.edges().iter().any(|x| {
            let Ok(i) = x.edge_info() else { return false };
            x.point_at(0.5 * (i.first_param + i.last_param)).is_ok_and(|q| k::make_vertex(q).and_then(|v| k::distance(&v, &edge)).is_ok_and(|d| d.distance < scale * 1e-7))
        })
    };
    let blend = Arc::new(TopoName::face(ev.feature, Role::Blend(body.edges[e].clone())));
    let blends = Shape::compound(&[jwo, jwk]);
    let blend_names = crate::regen::eval::names_for(&blends, vec![blend.clone(), blend]);
    // Split in 2D along the curves on their faces (the general split took ~270 ms of 9 edge-face intersections), else
    // where that doesn't sew, by the general split.
    for general in [false, true] {
        let split = match general {
            false => match k::split_on(&trio, &curves, scale * 1e-6) {
                Ok(s) => s,
                Err(_) => continue,
            },
            true => k::imprint(&trio, &curves)?,
        };
        let split_names = ev.name_result(&[&trio_names], &split.history, &split.shape, &BTreeMap::new(), None);
        let (mut kept, mut kept_names) = (Vec::new(), Vec::new());
        for (f, n) in split.shape.faces().into_iter().zip(split_names) {
            if !on_edge(&f) {
                kept.push(f);
                kept_names.push(n);
            }
        }
        for (i, f) in faces.iter().enumerate() {
            if i != wall_i && i != tube_i && i != cap_i {
                kept.push(f.clone());
                kept_names.push(part_names.faces[i].clone());
            }
        }
        if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
            eprintln!("cliff end: angles {:.2}..{:.2} deg; split {} faces (general {general}), kept {} of the part's {}", a0.to_degrees(), a1.to_degrees(), split.shape.faces().len(), kept.len(), faces.len());
        }
        let kept_shape = Shape::compound(&kept);
        let kept_names = crate::regen::eval::names_for(&kept_shape, kept_names);
        let sewn = match k::sew(&[kept_shape, blends.clone()], scale * 1e-6, true) {
            Ok(s) => s,
            Err(_) if !general => continue,
            Err(e) => return Err(e.into()),
        };
        let sewn_names = ev.name_result(&[&kept_names, &blend_names], &sewn.history, &sewn.shape, &BTreeMap::new(), None);
        let un = k::unify_same_domain(&sewn.shape)?;
        if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
            eprintln!("cliff end: sewn valid {} faces {} volume {:?} (was {:?}); unified valid {} faces {}", sewn.shape.is_valid(), sewn.shape.faces().len(), sewn.shape.volume().map(|v| v * 1e9), shape.volume().map(|v| v * 1e9), un.shape.is_valid(), un.shape.faces().len());
        }
        if !un.shape.is_valid() || un.shape.count(ShapeType::Solid) != 1 {
            if !general {
                continue;
            }
            return Err(fail("the round over the rim is not one valid solid"));
        }
        let named = NamedShape::new(sewn.shape, sewn_names);
        let names = ev.name_result(&[&named.names], &un.history, &un.shape, &BTreeMap::new(), None);
        ev.replace_body(bi, un.shape, names);
        return Ok(true);
    }
    Err(fail("the round over the rim didn't sew"))
}

/// Rounds of boss rims (closed edges where a plane meets a cylinder square to it, the material inside) whose wall is
/// shorter than the round needs, with Allow edge overflow off: as Onshape's, the ball rolls on the cap and over the
/// wall's far edge, the round replacing the wall (cf-snap-hook's Fillet 4: R5 on Ø12 bosses 2 mm tall, live 18
/// faces and 76.32 mm³ off each): a torus of the radius tangent to the cap at R - √(h(2r - h)) from the axis,
/// through the far circle; what lies between it and the corner cut away. `Ok(false)` (nothing done) unless every
/// edge is such a rim.
pub fn cliff_rim_blend(ev: &mut EvalCtx, bi: usize, edges: &[usize], sizes: &[f64]) -> FResult<bool> {
    use super::sheetmetal_util::{body_named, bool_named};
    let body = ev.ctx.bodies[bi].clone();
    let shape = &body.shape;
    let scale = shape.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0).max(1e-9);
    let Ok(rims) = rims_of(shape, edges, scale) else { return Ok(false) };
    let feature = ev.feature;
    let mut cuts = Vec::new();
    for (rim, i) in rims {
        let r = sizes.get(i).or(sizes.first()).copied().unwrap_or(0.0);
        // A whole boss rim, its plane square to the axis.
        if !rim.arc.is_empty() || rim.out > 0.0 || rim.axis.dot(rim.np).abs() < 1.0 - 1e-9 || r <= 0.0 {
            return Ok(false);
        }
        let (x, y) = rim.frame();
        let (p0, radial) = rim.at(x, y, 0.0);
        let along = rim.axis * rim.axis.dot(rim.wp).signum();
        let tol = scale * 1e-7;
        // The wall's depth from the cap: its edges round the axis (not its seam) all at 0 or at one far depth h.
        let mut depths: Vec<f64> = Vec::new();
        for e in rim.wall.edges() {
            let Ok(info) = e.edge_info() else { return Ok(false) };
            if let (Ok(a), Ok(b)) = (e.point_at(info.first_param), e.point_at(info.last_param))
                && ((b - a).cross(along).length() < tol && (b - a).length() > tol)
            {
                continue;
            }
            for t in [info.first_param, 0.5 * (info.first_param + info.last_param), info.last_param] {
                let q = e.point_at(t)?;
                depths.push((q - p0).dot(along));
            }
        }
        let h = depths.iter().copied().fold(0.0, f64::max);
        if depths.iter().any(|d| d.abs() > tol && (d - h).abs() > tol) || h <= tol || h >= r * (1.0 - 1e-9) {
            return Ok(false);
        }
        let big = rim.rc;
        let c = big - (h * (2.0 * r - h)).sqrt();
        if c <= tol {
            return Ok(false);
        }
        // In the half-plane through the axis and p0: (s from the axis, t into the boss).
        let cap = p0 - radial * big;
        let at = |s: f64, t: f64| cap + radial * s + along * t;
        let o = (c, r);
        let a_c = (h - r).atan2(big - c);
        let mid = 0.5 * (a_c - std::f64::consts::FRAC_PI_2);
        let profile = k::make_wire(&[
            k::make_line(at(c, 0.0), at(big, 0.0))?,
            k::make_line(at(big, 0.0), at(big, h))?,
            k::make_arc_3pts(at(big, h), at(o.0 + r * mid.cos(), o.1 + r * mid.sin()), at(c, 0.0))?,
        ])?;
        let face = k::make_face_from_wire(&profile, true)?;
        let tool = k::revolve(&face, cap, rim.axis, std::f64::consts::TAU)?;
        if !tool.shape.is_valid() || tool.shape.count(ShapeType::Solid) != 1 {
            return Ok(false);
        }
        let ename = body.edges[edges[i]].clone();
        let blend = Arc::new(TopoName::face(feature, Role::Blend(ename.clone())));
        let generated = Arc::new(TopoName::face(feature, Role::Generated(ename)));
        let names: Vec<Name> = tool.shape.faces().iter().map(|f| if matches!(f.face_surface(), Ok(k::Surface::Plane(_) | k::Surface::Cylinder { .. })) { generated.clone() } else { blend.clone() }).collect();
        cuts.push(NamedShape::new(tool.shape, names));
    }
    let (cut, names) = bool_named(ev, k::BooleanOp::Cut, &body_named(&body), &cuts)?;
    let cut = NamedShape::new(cut, names);
    let un = k::unify_same_domain(&cut.shape)?;
    if !un.shape.is_valid() || un.shape.count(ShapeType::Solid) != 1 || !within_tools(&body.shape, &un.shape, k::BooleanOp::Cut, &cuts) {
        return Err(fail("the result is not one valid solid"));
    }
    let names = ev.name_result(&[&cut.names], &un.history, &un.shape, &BTreeMap::new(), None);
    ev.replace_body(bi, un.shape, names);
    Ok(true)
}

/// A boss standing out of a plane, its base edges in pieces: where faces run up its wall from the plane (a round beside it)
/// or it stands over the plane's side.
struct PartBoss {
    around: Around,
    plane: usize,
    /// Its radius and its rim's height off the plane.
    rc: f64,
    h: f64,
    /// Whether its rim is a whole circle.
    whole_rim: bool,
    /// Its edges on the plane, and those of the other faces (with the face), each from an angle over a span (from its
    /// parameters' end where `true`).
    arcs: Vec<(usize, f64, f64)>,
    ups: Vec<(usize, usize, f64, f64, bool)>,
}

/// An edge about an axis: the angle it starts at, its span, and whether that start is its last parameter's.
fn edge_span(around: &Around, edge: &Shape) -> FResult<(f64, f64, bool)> {
    let info = edge.edge_info()?;
    let angle = |f: f64| -> FResult<f64> { Ok(around.angle(edge.point_at(f)?)) };
    let turn = |x: f64| x.rem_euclid(std::f64::consts::TAU);
    let (a, m, b) = (angle(info.first_param)?, angle((info.first_param + info.last_param) / 2.0)?, angle(info.last_param)?);
    Ok(if turn(m - a) < turn(b - a) { (a, turn(b - a), false) } else { (b, turn(a - b), true) })
}

/// Arcs about an axis (an edge, its angle, its span) in order round it, those that meet (where a wall's seam cuts a circle)
/// as one.
fn joined_arcs(mut arcs: Vec<(usize, f64, f64)>) -> Vec<(usize, f64, f64)> {
    use std::f64::consts::TAU;
    arcs.sort_by(|p, q| p.1.total_cmp(&q.1));
    let mut i = 0;
    while arcs.len() > 1 && i < arcs.len() {
        let next = (i + 1) % arcs.len();
        let gap = (arcs[next].1 - arcs[i].1 - arcs[i].2).rem_euclid(TAU);
        if gap.min(TAU - gap) < 1e-9 {
            arcs[i].2 += arcs[next].2;
            arcs.remove(next);
            i = i.min(arcs.len() - 1);
        } else {
            i += 1;
        }
    }
    arcs
}

/// The bosses `edges` (none a whole circle) are the bases of. None where one is no boss's, or a boss's rim isn't all at one
/// height below `r`.
fn part_bosses(shape: &Shape, edges: &[usize], r: f64, scale: f64) -> FResult<Option<Vec<PartBoss>>> {
    let tol = scale * 1e-7;
    let (faces, all, ef) = (shape.faces(), shape.edges(), shape.edge_faces()?);
    let mut bosses: Vec<PartBoss> = Vec::new();
    let mut others = Vec::new();
    let wall_of = |b: &PartBoss, f: usize| matches!(faces[f].face_surface(), Ok(k::Surface::Cylinder { origin, axis, radius, .. }) if (radius - b.rc).abs() < tol && axis.normalize().cross(b.around.a).length() < 1e-9 && b.around.section(origin).x < tol);
    for &e in edges {
        let Some(fs) = ef.get(e).filter(|f| f.len() == 2) else { return Ok(None) };
        let side = fs.iter().position(|&f| matches!(faces[f as usize].face_surface(), Ok(k::Surface::Plane(_))));
        let info = all[e].edge_info()?;
        let (Some(i), k::Curve::Circle { center, axis, radius, .. }) = (side, info.curve) else {
            others.push(e);
            continue;
        };
        let (plane, wall) = (fs[i] as usize, fs[1 - i] as usize);
        let p = info.start;
        let n = faces[plane].normal_at_point(p)?.normalize();
        let x = (p - center).normalize();
        let k::Surface::Cylinder { axis: wa, .. } = faces[wall].face_surface()? else { return Ok(None) };
        if axis.normalize().cross(n).length() > 1e-9 || wa.normalize().cross(n).length() > 1e-9 || faces[wall].normal_at_point(p)?.dot(x) <= 0.0 {
            return Ok(None);
        }
        let at = match bosses.iter().position(|b| b.plane == plane && (b.around.o - center).length() < tol && (b.rc - radius).abs() < tol) {
            Some(at) => at,
            None => {
                bosses.push(PartBoss { around: Around { o: center, a: n, x }, plane, rc: radius, h: 0.0, whole_rim: false, arcs: Vec::new(), ups: Vec::new() });
                bosses.len() - 1
            }
        };
        let (a, span, _) = edge_span(&bosses[at].around, &all[e])?;
        bosses[at].arcs.push((e, a, span));
    }
    for e in others {
        let near = |b: &PartBoss| all[e].point_at(all[e].edge_info()?.first_param).map(|p| b.around.section(p).y.abs() < r + tol);
        let mut found = None;
        for (at, b) in bosses.iter().enumerate() {
            if let Some(i) = ef[e].iter().position(|&f| wall_of(b, f as usize))
                && near(b)?
            {
                found = Some((at, ef[e][1 - i] as usize));
            }
        }
        let Some((at, up)) = found else { return Ok(None) };
        let (a, span, last) = edge_span(&bosses[at].around, &all[e])?;
        bosses[at].ups.push((e, up, a, span, last));
    }
    for b in &mut bosses {
        let mut round = 0.0;
        for (j, fs) in ef.iter().enumerate() {
            let [f, g] = fs[..] else { continue };
            let cap = if wall_of(b, f as usize) { g } else if wall_of(b, g as usize) { f } else { continue } as usize;
            let info = all[j].edge_info()?;
            let k::Curve::Circle { center, radius, .. } = info.curve else { continue };
            let h = b.around.section(center).y;
            let capped = matches!(faces[cap].face_surface(), Ok(k::Surface::Plane(_))) && faces[cap].normal_at_point(info.start)?.normalize().dot(b.around.a) > 1.0 - 1e-9;
            if !capped || h <= tol {
                continue;
            }
            if b.h > 0.0 && (h - b.h).abs() > tol {
                return Ok(None);
            }
            // (No bore just inside the rim: the rounds' tools run that far into the boss.)
            for i in 0..4 {
                let q = all[j].point_at(info.first_param + (info.last_param - info.first_param) * (0.5 + i as f64) / 4.0)?;
                let inner = b.around.at(glam::DVec2::new(b.rc - 0.3 * r, h), b.around.angle(q));
                if !faces[cap].contains_point(inner, tol)? {
                    return Ok(None);
                }
            }
            b.h = h;
            round += info.length / radius;
        }
        if b.h <= tol || b.h >= r * (1.0 - 1e-9) {
            return Ok(None);
        }
        b.whole_rim = (round - std::f64::consts::TAU).abs() < 1e-6;
        b.arcs = joined_arcs(std::mem::take(&mut b.arcs));
    }
    Ok(Some(bosses))
}

/// What lies between a boss's base arcs on its plane.
enum BossGap {
    /// The plane's side: the round runs on past it and is trimmed there.
    Off,
    /// A face (`ups` index) the ball rolls up onto and down again under a whole rim, between the angles where it leaves the
    /// plane and is back on it.
    Rolled(usize, f64, f64),
    /// Faces that rise over the rim: the round runs into them up to past the rim's ends there (live's c2-impeller-loft
    /// #47 keeps its torus into #38's round).
    Into(f64, f64),
}

/// A ball on a face and a boss's rim: its centre, where it touches the rim and the face, there on the face, and its lean
/// from square to the boss's axis.
#[derive(Clone, Copy)]
struct RimBall {
    c: DVec3,
    q: DVec3,
    foot: DVec3,
    uv: glam::DVec2,
    lean: f64,
}

/// [`cliff_boss_blend`]'s regions for bosses whose base edges are in pieces, live's rounds there (c2-impeller-loft's Fillet
/// Bohrungssitz Ansaugflasch: r 2 on 1 mm seats that stand into the housing's round): the torus on the plane, and
/// under a whole rim a loft of the balls that roll on the face beside the plane and the rim.
fn part_boss_tools(ev: &EvalCtx, body: &crate::regen::context::Body, edges: &[usize], r: f64, scale: f64) -> FResult<Option<(Vec<NamedShape>, Vec<Plug>)>> {
    use glam::DVec2;
    use rayon::prelude::*;
    use std::f64::consts::TAU;
    let (shape, feature) = (&body.shape, ev.feature);
    let tol = scale * 1e-7;
    let Some(bosses) = part_bosses(shape, edges, r, scale)? else { return Ok(None) };
    let (faces, all, ef) = (shape.faces(), shape.edges(), shape.edge_faces()?);
    let turn = |x: f64| x.rem_euclid(TAU);
    let legacy = k::kernel_legacy();
    let built = |b: &PartBoss| -> FResult<Option<BossTools>> {
        let around = &b.around;
        let n = around.a;
        let big = b.rc + (r * r - (r - b.h) * (r - b.h)).sqrt();
        let plane = &faces[b.plane];
        let radial = |angle: f64| around.at(DVec2::new(1.0, 0.0), angle) - around.o;
        // The plane's sides near the boss, and its cap's where it stands over them.
        let mut sides: Vec<usize> = Vec::new();
        let mut cutters: Vec<Shape> = Vec::new();
        // (Curved ones: the stretch near the boss, its ends, and which way it's outside.)
        let mut curved: Vec<(Shape, [DVec3; 2], DVec3)> = Vec::new();
        for (j, fs) in ef.iter().enumerate() {
            let [f, g] = fs[..] else { continue };
            let (f, g) = (f as usize, g as usize);
            let info = all[j].edge_info()?;
            let t = (info.first_param + info.last_param) / 2.0;
            let m = all[j].point_at(t)?;
            let level = if f == b.plane || g == b.plane { 0.0 } else { b.h };
            if (around.section(m).y - level).abs() > tol {
                continue;
            }
            let is_cap = |f: usize| -> FResult<bool> { Ok(matches!(faces[f].face_surface()?, k::Surface::Plane(_)) && faces[f].normal_at_point(m)?.normalize().dot(n) > 1.0 - 1e-9) };
            let (on, w) = match level {
                0.0 => if f == b.plane { (f, g) } else { (g, f) },
                _ if is_cap(f)? => (f, g),
                _ if is_cap(g)? => (g, f),
                _ => continue,
            };
            let reach = if level == 0.0 { big + 0.1 * r } else { b.rc - tol };
            if k::point_distances(&[around.o + n * level], &all[j])?[0] > reach {
                continue;
            }
            let out_of = faces[w].normal_at_point(m)?.normalize();
            if out_of.dot(n).abs() > 1e-6 {
                continue;
            }
            // (Not the cap's bore.)
            if level > 0.0 && out_of.dot(m - around.o) < 0.0 {
                continue;
            }
            let Some((u, _)) = into_face(&faces[on], m, all[j].tangent_at(t)?.normalize(), scale * 1e-5)? else { return Ok(None) };
            if u.dot(out_of) > -0.5 {
                continue;
            }
            if level == 0.0 {
                sides.push(j);
            }
            if let k::Curve::Line { .. } = info.curve {
                cutters.push(half_space((around.o - out_of * (around.o - m).dot(out_of), out_of), r)?);
                continue;
            }
            let away = k::distance(&all[j], &k::make_vertex(around.o + n * level)?)?.point_a - around.o;
            let away = (away - n * away.dot(n)).try_normalize().filter(|d| d.dot(out_of) > 0.3).unwrap_or(out_of);
            // (Only its stretch near the boss: one that turns back would fold its strip.)
            let about = k::make_cylinder(&k::Plane::new(around.o - n * r, n, radial(0.0)), 1.5 * big, 3.0 * r, TAU)?;
            let near = k::common(&all[j], &about)?.shape.translated(-n * (r + level))?;
            curved.push((near, [info.start - n * level, info.end - n * level], away));
        }
        // Each one's strip of a boss's width outside it, the ones that touch swept one way (no wedge left between two).
        for (near, ends, _) in &curved {
            let mut line = vec![*ends];
            while let Some((_, e, _)) = curved.iter().find(|(_, e, _)| !line.contains(e) && line.iter().flatten().any(|p| e.iter().any(|q| p.distance(*q) < 10.0 * tol))) {
                line.push(*e);
            }
            let away: DVec3 = curved.iter().filter(|(_, e, _)| line.contains(e)).map(|(_, _, a)| *a).sum();
            cutters.push(k::extrude(&k::extrude(near, away.normalize() * (3.0 * big))?.shape, n * (3.0 * r))?.shape);
        }
        let on_side = |p: DVec3| -> FResult<bool> {
            for &j in &sides {
                if k::point_distances(&[p], &all[j])?[0] < tol {
                    return Ok(true);
                }
            }
            Ok(false)
        };
        let on_plane = |angle: f64| plane.contains_point(around.at(DVec2::new(big, 0.0), angle), scale * 1e-9);
        // The gap after each arc.
        let mut gaps = Vec::new();
        for (i, &(_, a, span)) in b.arcs.iter().enumerate() {
            // (A whole circle in arcs has none.)
            if span > TAU - 1e-9 {
                continue;
            }
            let from = a + span;
            let mut wide = turn(b.arcs[(i + 1) % b.arcs.len()].1 - from);
            if wide < 1e-9 {
                wide = TAU;
            }
            let ends = [from, from + wide].map(|x| around.at(DVec2::new(b.rc, 0.0), x));
            let near = |x: f64, y: f64| { let d = turn(x - y); d.min(TAU - d) < 1e-6 };
            let height = |angle: f64, u: &(usize, usize, f64, f64, bool)| -> FResult<f64> { Ok(around.section(boss_point(around, &all[u.0], u, angle)?).y) };
            let mine: Vec<usize> = (0..b.ups.len()).filter(|&u| near(b.ups[u].2, from) || near(b.ups[u].2 + b.ups[u].3, from + wide)).collect();
            for &u in &mine {
                let (_, f, ..) = b.ups[u];
                let p = if near(b.ups[u].2, from) { ends[0] } else { ends[1] };
                // (Rising off the plane tangent to it: a wall ends the round.)
                if faces[f].normal_at_point(p)?.normalize().dot(n) < 1.0 - 1e-6 {
                    return Ok(None);
                }
            }
            gaps.push(match mine[..] {
                [] if on_side(ends[0])? && on_side(ends[1])? => BossGap::Off,
                [u] if b.whole_rim && near(b.ups[u].2, from) && (b.ups[u].3 - wide).abs() < 1e-6 => {
                    // Where the ball's foot on the plane leaves it and is back.
                    let mid = from + wide / 2.0;
                    if on_plane(mid)? {
                        return Ok(None);
                    }
                    let edge_of = |way: f64| -> FResult<Option<f64>> {
                        let step = 0.02;
                        let mut d = step;
                        while !on_plane(mid + way * d)? {
                            d += step;
                            if d > TAU / 2.0 {
                                return Ok(None);
                            }
                        }
                        let (mut lo, mut hi) = (d - step, d);
                        for _ in 0..50 {
                            let m = (lo + hi) / 2.0;
                            if on_plane(mid + way * m)? { hi = m } else { lo = m }
                        }
                        Ok(Some(mid + way * hi))
                    };
                    let (Some(p), Some(q)) = (edge_of(-1.0)?, edge_of(1.0)?) else { return Ok(None) };
                    BossGap::Rolled(u, p, q)
                }
                [u, v] => {
                    let (u, v) = if near(b.ups[u].2, from) { (&b.ups[u], &b.ups[v]) } else { (&b.ups[v], &b.ups[u]) };
                    let (p, q) = (from + u.3, from + wide - v.3);
                    if (height(u.2 + u.3, u)? - b.h).abs() > tol || (height(v.2, v)? - b.h).abs() > tol || q - p < 1e-3 {
                        return Ok(None);
                    }
                    let past = ((q - p) / 3.0).min(0.1);
                    BossGap::Into(p + past, q - past)
                }
                _ => return Ok(None),
            });
        }
        let deep = 0.2 * r;
        const BACK: usize = 5;
        // The region under a ball, in its plane: from its foot over the arc to the rim, and back through the part (`under`:
        // along the face it rolls on, whose hollow a straight way would cross).
        // And that region up to the ball's centre: a pocket, its side straight through the face at the foot.
        let section = |foot: DVec3, under: [DVec3; BACK], c: DVec3, q: DVec3| -> FResult<[Shape; 2]> {
            let m = (q - c).cross(foot - c).normalize();
            let flat = |x: DVec3| x - m * (x - c).dot(m);
            let mid = c + ((foot - c) + (q - c)).normalize() * r;
            let back: Vec<DVec3> = std::iter::once(q).chain(under.into_iter().map(flat)).chain([foot]).collect();
            let back = back.windows(2).map(|p| k::make_line(p[0], p[1])).collect::<Result<Vec<_>, _>>()?;
            let side = k::make_line(flat(under[BACK - 1]), c)?;
            let pocket: Vec<Shape> = [side, k::make_line(c, q)?].into_iter().chain(back[..BACK].iter().cloned()).collect();
            let under: Vec<Shape> = std::iter::once(k::make_arc_3pts(foot, mid, q)?).chain(back).collect();
            Ok([k::make_wire(&under)?, k::make_wire(&pocket)?])
        };
        let along = |i: usize| i as f64 / (BACK - 1) as f64;
        let on = |angle: f64| {
            let under = std::array::from_fn(|i| around.at(DVec2::new(b.rc - deep + (big - b.rc + deep) * along(i), -deep), angle));
            section(around.at(DVec2::new(big, 0.0), angle), under, around.at(DVec2::new(big, r), angle), around.at(DVec2::new(b.rc, b.h), angle))
        };
        let names_of = |s: &Shape, e: usize, middle: DVec3| -> FResult<Vec<Name>> {
            let at = face_at(s, middle)?;
            let ename = body.edges[e].clone();
            let (blend, generated) = (Arc::new(TopoName::face(feature, Role::Blend(ename.clone()))), Arc::new(TopoName::face(feature, Role::Generated(ename))));
            Ok((0..s.count(ShapeType::Face)).map(|i| if i == at { blend.clone() } else { generated.clone() }).collect())
        };
        let (mut tools, mut pockets): (Vec<NamedShape>, Vec<NamedShape>) = Default::default();
        let mut add = |s: [Shape; 2], names: Vec<Name>| {
            let [s, pocket] = s;
            let of = vec![names[0].clone(); pocket.count(ShapeType::Face)];
            pockets.push(NamedShape::new(pocket, of));
            tools.push(NamedShape::new(s, names));
        };
        // The tori, from each gap the round stops at to the next.
        let torus_mid = |angle: f64| {
            let (c, q, f) = (around.at(DVec2::new(big, r), angle), around.at(DVec2::new(b.rc, b.h), angle), around.at(DVec2::new(big, 0.0), angle));
            c + ((f - c) + (q - c)).normalize() * r
        };
        let stops: Vec<(usize, f64, f64)> = gaps.iter().enumerate().filter_map(|(i, g)| match *g {
            BossGap::Off => None,
            BossGap::Rolled(_, p, q) | BossGap::Into(p, q) => Some((i, p, q)),
        }).collect();
        let runs: Vec<(usize, f64, f64)> = if stops.is_empty() {
            let (_, a, span) = b.arcs[0];
            vec![(0, a + span, TAU)]
        } else {
            (0..stops.len()).map(|i| {
                let (_, _, from) = stops[i];
                let (last, to, _) = stops[(i + 1) % stops.len()];
                (last, from, turn(to - from))
            }).collect()
        };
        for (arc, from, span) in runs {
            let [s, pocket] = on(from)?;
            let turned = |w: &Shape| -> FResult<Shape> { Ok(k::revolve(&k::make_face_from_wire(w, true)?, around.o, n, span)?.shape) };
            let s = turned(&s)?;
            let names = names_of(&s, b.arcs[arc].0, torus_mid(from + span / 2.0))?;
            add([s, turned(&pocket)?], names);
        }
        // The balls on the face beside the plane and the rim.
        for g in &gaps {
            let BossGap::Rolled(u, from, to) = *g else { continue };
            let up = &b.ups[u];
            // The face beside the plane, and those it runs on into tangent.
            let mut walls = vec![up.1];
            for (j, fs) in ef.iter().enumerate() {
                let [f, g] = fs[..] else { continue };
                let (f, g) = (f as usize, g as usize);
                let w = if f == up.1 { g } else if g == up.1 { f } else { continue };
                let info = all[j].edge_info()?;
                let m = all[j].point_at((info.first_param + info.last_param) / 2.0)?;
                if w != b.plane && !walls.contains(&w) && faces[w].normal_at_point(m)?.normalize().dot(faces[up.1].normal_at_point(m)?.normalize()) > 1.0 - 1e-6 {
                    walls.push(w);
                }
            }
            // The ball on `w` and the rim at an angle, from one near it (none: off the face, `inside`: past its edges).
            let roll = |w: usize, angle: f64, near: (DVec2, f64), inside: bool| -> FResult<Option<RimBall>> {
                let (q, out_way) = (around.at(DVec2::new(b.rc, b.h), angle), radial(angle));
                let (mut uv, mut lean) = near;
                for _ in 0..60 {
                    let c = q + (out_way * lean.cos() + n * lean.sin()) * r;
                    // (On its surface, past its edges too: a projection onto the face for each step out there was half of
                    // c2-impeller-loft's #47.)
                    let pr = match faces[w].foot_walked(c, uv, false)? {
                        Some(pr) => pr,
                        None => faces[w].project_point(c)?,
                    };
                    let up_way = faces[w].normal_at_uv(pr.u, pr.v)?.normalize();
                    uv = DVec2::new(pr.u, pr.v);
                    let miss = (c - pr.point).dot(up_way) - r;
                    if miss.abs() < r * 1e-10 {
                        let held = faces[w].contains_uv(pr.u, pr.v, scale * 1e-9)?;
                        if inside && !held {
                            return Ok(None);
                        }
                        let pr = if held { pr } else { faces[w].project_point(c)? };
                        let off = ((c - pr.point).length() - r).abs();
                        let on = off < r * if inside { 1e-6 } else { 1e-4 };
                        return Ok(on.then_some(RimBall { c, q, foot: pr.point, uv: DVec2::new(pr.u, pr.v), lean }));
                    }
                    let rate = (n * lean.cos() - out_way * lean.sin()).dot(up_way) * r;
                    if rate.abs() < r * 1e-6 {
                        break;
                    }
                    lean -= (miss / rate).clamp(-0.3, 0.3);
                }
                Ok(None)
            };
            let start = |w: usize, p: DVec3| -> FResult<DVec2> { let pr = faces[w].project_point(p)?; Ok(DVec2::new(pr.u, pr.v)) };
            const STATIONS: usize = 32;
            // The faces it rolls on in turn, each with the angle it leaves it at and the ball there.
            let first = (start(up.1, around.at(DVec2::new(big, 0.0), from))?, ((r - b.h) / r).asin());
            let mut parts: Vec<(usize, f64, Option<RimBall>)> = Vec::new();
            let (mut w, mut ball, mut before) = (up.1, None::<RimBall>, from);
            let mut found: Vec<(usize, f64, RimBall)> = Vec::new();
            for i in 1..STATIONS {
                // (Closer toward the ends, where the ball leaves the plane tangent.)
                let angle = from + (to - from) * (1.0 - (std::f64::consts::PI * i as f64 / STATIONS as f64).cos()) / 2.0;
                let near = ball.as_ref().map_or(first, |b| (b.uv, b.lean));
                let mut now = roll(w, angle, near, true)?;
                if now.is_none() {
                    let Some(last) = &ball else { return Err(fail("no ball fits under the rim")) };
                    for &other in walls.iter().filter(|&&x| x != w) {
                        let Some(found) = roll(other, angle, (start(other, last.foot)?, last.lean), true)? else { continue };
                        let (mut lo, mut hi, mut at) = (before, angle, *last);
                        for _ in 0..40 {
                            let m = (lo + hi) / 2.0;
                            match roll(w, m, (at.uv, at.lean), true)? {
                                Some(x) => (lo, at) = (m, x),
                                None => hi = m,
                            }
                        }
                        parts.push((w, lo, Some(at)));
                        (w, now) = (other, Some(found));
                        break;
                    }
                }
                let Some(at) = now else { return Err(fail("no ball under the rim on the faces beside the plane")) };
                found.push((w, angle, at));
                (ball, before) = (Some(at), angle);
            }
            parts.push((w, to, None));
            let ball_section = |w: usize, angle: f64, at: &RimBall| -> FResult<[Shape; 2]> {
                let base = if turn(angle - up.2) < up.3 { boss_point(around, &all[up.0], up, angle)? } else { around.at(DVec2::new(b.rc, 0.0), angle) };
                let mut under = [base - (radial(angle) + n) * deep; BACK];
                // (Each face's last foot, for the next one's.)
                let mut feet = [Some(at.uv), None];
                for (i, x) in under.iter_mut().enumerate().skip(1) {
                    let p = base.lerp(at.foot, along(i));
                    let mut best = f64::MAX;
                    let on = [w, up.1];
                    let on = &on[..if w == up.1 { 1 } else { 2 }];
                    // (A foot inside one face: off the other, only its edge with this one is near.)
                    let held = on.iter().zip(&feet).map(|(&f, near)| near.map_or(Ok(None), |uv| faces[f].foot_walked(p, uv, true))).collect::<k::Result<Vec<_>>>()?;
                    let any = held.iter().any(Option::is_some);
                    for ((&f, near), held) in on.iter().zip(&mut feet).zip(held) {
                        let pr = match held {
                            Some(pr) => pr,
                            None if any => continue,
                            None => faces[f].project_point(p)?,
                        };
                        *near = Some(DVec2::new(pr.u, pr.v));
                        if pr.point.distance(p) < best {
                            best = pr.point.distance(p);
                            *x = pr.point - faces[f].normal_at_uv(pr.u, pr.v)?.normalize() * deep;
                        }
                    }
                }
                section(at.foot, under, at.c, at.q)
            };
            // (Each section's start: the foot, the pocket's centre.)
            let rest_at = |angle: f64| [around.at(DVec2::new(big, 0.0), angle), around.at(DVec2::new(big, r), angle)];
            let (mut a, mut enter) = (from, None::<(RimBall, [Shape; 2])>);
            for (w, z, leave) in parts {
                let (mut secs, mut starts) = match &enter {
                    Some((x, sec)) => (vec![sec.clone()], vec![[x.foot, x.c]]),
                    None => (vec![on(from)?], vec![rest_at(from)]),
                };
                let stop = leave.as_ref().map_or(rest_at(to), |x| [x.foot, x.c]);
                // (Each ball from the nearest one found on this face above, side by side.)
                let mut near: Vec<(f64, (DVec2, f64))> = vec![(a, match &enter { Some((x, _)) => (start(w, x.foot)?, x.lean), None => first })];
                near.extend(found.iter().filter(|f| f.0 == w && f.1 > a && f.1 < z).map(|(_, angle, x)| (*angle, (x.uv, x.lean))));
                near.extend(leave.iter().map(|x| (z, (x.uv, x.lean))));
                let angles: Vec<f64> = (1..STATIONS).map(|i| a + (z - a) * (1.0 - (std::f64::consts::PI * i as f64 / STATIONS as f64).cos()) / 2.0).collect();
                let rolled: Vec<FResult<Option<RimBall>>> = angles.par_iter().map(|&angle| {
                    let from = near.iter().min_by(|x, y| (x.0 - angle).abs().total_cmp(&(y.0 - angle).abs())).map_or(first, |x| x.1);
                    k::with_kernel_legacy(legacy.clone(), || roll(w, angle, from, false))
                }).collect();
                let mut middle = DVec3::ZERO;
                let mut balls = Vec::new();
                for (i, (&angle, at)) in angles.iter().zip(rolled).enumerate() {
                    let Some(at) = at? else { return Err(fail("no ball between two that fit under the rim")) };
                    if i + 1 == STATIONS / 2 {
                        middle = at.c + ((at.foot - at.c) + (at.q - at.c)).normalize() * r;
                    }
                    // (Not next to an end: the faces meet there only as well as the part's edges do, and the foot would swing.)
                    if at.foot.distance(starts[0][0]) > 0.1 * r && at.foot.distance(stop[0]) > 0.1 * r {
                        balls.push((angle, at));
                    }
                }
                let sections: Vec<FResult<[Shape; 2]>> = balls.par_iter().map(|(angle, at)| k::with_kernel_legacy(legacy.clone(), || ball_section(w, *angle, at))).collect();
                for (sec, (_, at)) in sections.into_iter().zip(&balls) {
                    secs.push(sec?);
                    starts.push([at.foot, at.c]);
                }
                let leave = match leave {
                    Some(x) => Some((x, ball_section(w, z, &x)?)),
                    None => None,
                };
                secs.push(match &leave { Some((_, sec)) => sec.clone(), None => on(to)? });
                starts.push(stop);
                let through = |i: usize| -> FResult<Shape> {
                    let s = k::loft_tool(&secs.iter().map(|x| x[i].clone()).collect::<Vec<_>>(), false, &starts.iter().map(|x| x[i]).collect::<Vec<_>>(), true)?.shape;
                    Ok(if s.volume()? < 0.0 { s.reversed()? } else { s })
                };
                let (s, pocket) = rayon::join(|| k::with_kernel_legacy(legacy.clone(), || through(0)), || k::with_kernel_legacy(legacy.clone(), || through(1)));
                let s = s?;
                let names = names_of(&s, up.0, middle)?;
                add([s, pocket?], names);
                (a, enter) = (z, leave);
            }
        }
        Ok(Some(BossTools { tools, pockets, cutters }))
    };
    // (A round's parts joined, or cut back at the plane's sides, beside the other bosses'.)
    let finished = |b: &PartBoss| -> FResult<Option<BossRound>> {
        let Some(BossTools { mut tools, pockets, cutters }) = built(b)? else { return Ok(None) };
        let open = || fail("a boss's round didn't close");
        // (Its foot on a face as bent as the ball: a boolean would have to find where they touch, so it's sewn in.)
        if tools.len() > 1 {
            let ([tool], [pocket]) = (&join_tools(tools)?[..], &join_tools(pockets)?[..]) else { return Err(open()) };
            return Ok(Some(BossRound::Sewn(Plug { pocket: pocket.shape.clone(), tool: tool.clone(), cutters })));
        }
        let tool = tools.pop().ok_or_else(open)?;
        if !tool.shape.is_valid() || tool.shape.count(ShapeType::Solid) != 1 {
            return Err(open());
        }
        let cut = (!cutters.is_empty()).then(|| k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&tool.shape), &cutters, &k::BooleanOptions::default())).transpose()?;
        Ok(Some(BossRound::Fused(tool, cut.map(|c| (cutters, c)))))
    };
    let each: Vec<FResult<_>> = bosses.par_iter().map(|b| k::with_kernel_legacy(legacy.clone(), || finished(b))).collect();
    let (mut out, mut plugs) = (Vec::new(), Vec::new());
    for (b, round) in bosses.iter().zip(each) {
        let (tool, cut) = match round? {
            None => return Ok(None),
            Some(BossRound::Sewn(plug)) => {
                plugs.push(plug);
                continue;
            }
            Some(BossRound::Fused(tool, cut)) => (tool, cut),
        };
        let Some((cutters, cut)) = cut else {
            out.push(tool);
            continue;
        };
        let side = Arc::new(TopoName::face(feature, Role::Generated(body.edges[b.arcs[0].0].clone())));
        let cutters: Vec<NamedShape> = cutters.into_iter().map(|c| { let n = c.count(ShapeType::Face); NamedShape::new(c, vec![side.clone(); n]) }).collect();
        let args: Vec<&crate::naming::ShapeNames> = std::iter::once(&tool.names).chain(cutters.iter().map(|c| &c.names)).collect();
        let names = ev.name_result(&args, &cut.history, &cut.shape, &BTreeMap::new(), None);
        out.push(NamedShape::new(cut.shape, names));
    }
    Ok(Some((out, plugs)))
}

/// A boss's tools and their pockets, and what cuts them back to the plane's sides.
struct BossTools {
    tools: Vec<NamedShape>,
    pockets: Vec<NamedShape>,
    cutters: Vec<Shape>,
}

/// A boss's round: fused onto the part (with what cut it back at the plane's sides, and that cut), or sewn in.
enum BossRound {
    Fused(NamedShape, Option<(Vec<Shape>, k::OpResult)>),
    Sewn(Plug),
}

/// A round sewn into the part: the pocket cut for it, the region it fills, and what trims that at the plane's sides.
struct Plug {
    pocket: Shape,
    tool: NamedShape,
    cutters: Vec<Shape>,
}

impl Plug {
    /// The region cut back at the plane's sides.
    fn trimmed(&self) -> k::Result<k::OpResult> {
        k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&self.tool.shape), &self.cutters, &k::BooleanOptions::default())
    }

    /// The name its sides carry.
    fn side(&self) -> FResult<Name> {
        let names = &self.tool.names.faces;
        names.iter().find(|n| !is_round(n)).cloned().ok_or_else(|| fail("a round with no sides"))
    }
}

fn is_round(name: &Name) -> bool {
    matches!(&**name, TopoName::Face { role: Role::Blend(_), .. })
}

/// `part` with rounds sewn into their pockets (`open`: the part with those cut and then `cuts`, `trims`: each round's region
/// [`Plug::trimmed`]): the pockets' faces out, the rounds' in with their sides at the cutters.
fn plugged(ev: &EvalCtx, part: &NamedShape, open: &k::OpResult, (plugs, cuts): (&[Plug], &[NamedShape]), trims: Vec<k::Result<k::OpResult>>) -> FResult<NamedShape> {
    // A cut's faces, less its first argument's `gone` and those of the first `off` of what cuts it.
    let left = |cut: &k::OpResult, body: &NamedShape, by: &[NamedShape], gone: &dyn Fn(usize) -> bool, off: usize| -> Vec<(Shape, Name)> {
        let args: Vec<&crate::naming::ShapeNames> = std::iter::once(&body.names).chain(by.iter().map(|t| &t.names)).collect();
        let names = ev.name_result(&args, &cut.history, &cut.shape, &BTreeMap::new(), None);
        let drop: Vec<u32> = cut.history.records.iter().filter(|x| face_kept(x) && if x.arg == 0 { gone(x.input_index as usize) } else { x.arg as usize <= off }).map(|x| x.output_index).collect();
        cut.shape.faces().into_iter().zip(names).enumerate().filter(|(i, _)| !drop.contains(&(*i as u32))).map(|(_, f)| f).collect()
    };
    let named = |s: &Shape, side: &Name| NamedShape::new(s.clone(), vec![side.clone(); s.count(ShapeType::Face)]);
    let sides = plugs.iter().map(Plug::side).collect::<FResult<Vec<_>>>()?;
    let by: Vec<NamedShape> = plugs.iter().zip(&sides).map(|(x, side)| named(&x.pocket, side)).chain(cuts.iter().cloned()).collect();
    let mut faces = left(open, part, &by, &|_| false, plugs.len());
    for ((plug, side), cut) in plugs.iter().zip(&sides).zip(trims) {
        let cutters: Vec<NamedShape> = plug.cutters.iter().map(|c| named(c, side)).collect();
        faces.extend(left(&cut?, &plug.tool, &cutters, &|i| !is_round(&plug.tool.names.faces[i]), 0));
    }
    let mut solids = sewn_named(&faces, 1e-6)?;
    match solids.pop() {
        Some(part) if solids.is_empty() => Ok(part),
        _ => Err(fail("a boss's round didn't close")),
    }
}

/// The solids faces close into sewn together, each face's name kept.
fn sewn_named(faces: &[(Shape, Name)], tolerance: f64) -> FResult<Vec<NamedShape>> {
    let sewn = k::sew(&faces.iter().map(|(f, _)| f.clone()).collect::<Vec<_>>(), tolerance, true)?;
    let kept: Vec<_> = sewn.history.records.iter().filter(|x| face_kept(x)).map(|x| Ok((sewn.shape.sub_shape(ShapeType::Face, x.output_index as usize)?, &faces[x.arg as usize].1))).collect::<FResult<_>>()?;
    let mut out = Vec::new();
    for s in sewn.shape.solids() {
        let mut names: Vec<Option<Name>> = vec![None; s.count(ShapeType::Face)];
        for (f, name) in &kept {
            if let Some(j) = s.index_of(f, ShapeType::Face) {
                names[j] = Some((*name).clone());
            }
        }
        let names = names.into_iter().collect::<Option<Vec<Name>>>().ok_or_else(|| fail("a boss's round didn't close"))?;
        out.push(NamedShape::new(s, names));
    }
    Ok(out)
}

fn face_kept(x: &k::HistoryRecord) -> bool {
    x.input_kind == ShapeType::Face && x.output_kind == ShapeType::Face && matches!(x.relation, k::Relation::Modified | k::Relation::Kept)
}

/// Tools that meet in caps they share, sewn into one without them.
fn join_tools(tools: Vec<NamedShape>) -> FResult<Vec<NamedShape>> {
    if tools.len() < 2 {
        return Ok(tools);
    }
    let mut faces = Vec::new();
    for (i, t) in tools.iter().enumerate() {
        for (f, name) in t.shape.faces().into_iter().zip(&t.names.faces) {
            let cap = if f.face_plane()?.is_some() { Some((f.centroid()?, f.area()?)) } else { None };
            faces.push((i, f, name.clone(), cap));
        }
    }
    let met = |i: usize, cap: &Option<(DVec3, f64)>| cap.is_some_and(|(c, a)| {
        faces.iter().any(|(j, _, _, other)| *j != i && other.is_some_and(|(d, b)| c.distance(d) < 1e-8 && (a - b).abs() < 1e-4 * a))
    });
    let left: Vec<(Shape, Name)> = faces.iter().filter(|(i, _, _, cap)| !met(*i, cap)).map(|(_, f, name, _)| (f.clone(), name.clone())).collect();
    sewn_named(&left, 1e-8)
}

/// The point of a boss's edge `up` at `angle` about its axis.
fn boss_point(around: &Around, edge: &Shape, &(_, _, a, span, last): &(usize, usize, f64, f64, bool), angle: f64) -> FResult<DVec3> {
    let info = edge.edge_info()?;
    let at = |f: f64| edge.point_at(if last { info.last_param + (info.first_param - info.last_param) * f } else { info.first_param + (info.last_param - info.first_param) * f });
    let want = (angle - a).rem_euclid(std::f64::consts::TAU);
    let (mut lo, mut hi) = (0.0, 1.0);
    if want >= span - 1e-9 {
        return Ok(at(if want > (span + std::f64::consts::TAU) / 2.0 { 0.0 } else { 1.0 })?);
    }
    for _ in 0..50 {
        let m = (lo + hi) / 2.0;
        if (around.angle(at(m)?) - a).rem_euclid(std::f64::consts::TAU) < want { lo = m } else { hi = m }
    }
    Ok(at((lo + hi) / 2.0)?)
}

/// [`cliff_boss_blend`] on the boss bases among `edges`, where the others are apart from them: those on the part it leaves,
/// under the names they had, none left where `rims` finds them bore rims [`ring_blend`] rounds (their cuts made with the
/// bosses' pockets). None, with the part as it was, where there's nothing to split.
pub fn cliff_bosses_first(ev: &mut EvalCtx, bi: usize, edges: &[usize], r: f64, rims: impl Fn(&Shape, &[usize]) -> Option<Rims>) -> FResult<Option<Vec<usize>>> {
    let before = ev.ctx.bodies[bi].clone();
    if before.composite.is_some() {
        return Ok(None);
    }
    let (all, faces, ef) = (before.shape.edges(), before.shape.faces(), before.shape.edge_faces()?);
    let mut walls: Vec<usize> = Vec::new();
    for &e in edges {
        let Some(&[f, g]) = ef.get(e).map(|f| &f[..]) else { return Ok(None) };
        let (f, g) = (f as usize, g as usize);
        let (plane, wall) = match (faces[f].face_surface()?, faces[g].face_surface()?) {
            (k::Surface::Plane(_), k::Surface::Cylinder { .. }) => (f, g),
            (k::Surface::Cylinder { .. }, k::Surface::Plane(_)) => (g, f),
            _ => continue,
        };
        let info = all[e].edge_info()?;
        let k::Curve::Circle { center, radius, .. } = info.curve else { continue };
        let n = faces[plane].normal_at_point(info.start)?.normalize();
        // (A boss: its material inside the wall, which rises from the plane and ends below the ball's centre.)
        let mut rise = (f64::MAX, f64::MIN);
        for v in faces[wall].vertices() {
            let h = (v.vertex_point()? - center).dot(n);
            rise = (rise.0.min(h), rise.1.max(h));
        }
        if faces[wall].normal_at_point(info.start)?.dot(info.start - center) > 0.0 && rise.1 > radius * 1e-6 && rise.1 < r && rise.0 > -r {
            walls.push(wall);
        }
    }
    let (bosses, others): (Vec<usize>, Vec<usize>) = edges.iter().partition(|&&e| ef[e].iter().any(|&f| walls.contains(&(f as usize))));
    let ends = |es: &[usize]| es.iter().map(|&e| all[e].endpoints()).collect::<k::Result<Vec<_>>>();
    let (a, b) = (ends(&bosses)?, ends(&others)?);
    let tol = r * 1e-6;
    let meet = a.iter().any(|x| b.iter().any(|y| [x.0, x.1].iter().any(|p| p.distance(y.0) < tol || p.distance(y.1) < tol)));
    if bosses.is_empty() || others.is_empty() || meet {
        return Ok(None);
    }
    if let Some(rims) = rims(&before.shape, &others)
        && let Ok(cuts) = rim_tools(&before, ev.feature, &rims, &others, &[r], RimBlend::Round)
        && matches!(cliff_bosses_with(ev, bi, &bosses, &[r], &cuts), Ok(true))
    {
        return Ok(Some(Vec::new()));
    }
    if !cliff_boss_blend(ev, bi, &bosses, &[r])? {
        return Ok(None);
    }
    let after = ev.ctx.bodies[bi].shape.edges();
    let found: Option<Vec<usize>> = others.iter().map(|&e| after.iter().position(|x| super::surfaces::same_edge(x, &all[e]))).collect();
    ev.ctx.bodies[bi] = match &found {
        Some(found) => {
            let part = &ev.ctx.bodies[bi];
            let mut names = part.shape_names();
            for (&now, &e) in found.iter().zip(&others) {
                names.edges[now] = before.edges[e].clone();
            }
            Arc::new(crate::regen::context::Body::named(part.id.clone(), part.name.clone(), part.kind, part.shape.clone(), names, part.color, ev.feature))
        }
        None => before,
    };
    Ok(found)
}

/// Boss bases whose wall is shorter than the round, overflow off (concave rims, the plane square to the axis; one in pieces:
/// [`part_boss_tools`]):
/// live's ball rolls on the plane and over the wall's far rim, a torus from the plane to that rim, the wall gone and the
/// cap as it was; where the round runs off the plane, the plane's sides carried on trim it (c2-impeller-loft's Fillet
/// Bohrungen Flansch: r 5 on 1.5 mm seats, 7 tori of ~96 mm²).
pub fn cliff_boss_blend(ev: &mut EvalCtx, bi: usize, edges: &[usize], sizes: &[f64]) -> FResult<bool> {
    cliff_bosses_with(ev, bi, edges, sizes, &[])
}

/// [`cliff_boss_blend`], `cuts` (rounds of edges apart from the bosses) taken off the part with it.
fn cliff_bosses_with(ev: &mut EvalCtx, bi: usize, edges: &[usize], sizes: &[f64], cuts: &[NamedShape]) -> FResult<bool> {
    use super::sheetmetal_util::body_named;
    use rayon::prelude::*;
    let body = ev.ctx.bodies[bi].clone();
    let shape = &body.shape;
    let scale = shape.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0).max(1e-9);
    let tol = scale * 1e-7;
    let faces = shape.faces();
    let ef = shape.edge_faces()?;
    let feature = ev.feature;
    let (mut adds, mut plugs, mut rings) = (Vec::new(), Vec::new(), Vec::new());
    let open: Vec<usize> = edges.iter().copied().filter(|&e| shape.sub_shape(ShapeType::Edge, e).and_then(|x| x.edge_info()).is_ok_and(|i| !i.closed)).collect();
    // (The whole circles first: what isn't a boss among them turns up before the others' tools are built.)
    for (i, &e) in edges.iter().enumerate() {
        if open.contains(&e) {
            continue;
        }
        let r = sizes.get(i).or(sizes.first()).copied().unwrap_or(0.0);
        let Some(fs) = ef.get(e).filter(|f| f.len() == 2) else { return Ok(false) };
        let [f0, f1] = [&faces[fs[0] as usize], &faces[fs[1] as usize]];
        let (plane, wall) = match (f0.face_surface()?, f1.face_surface()?) {
            (k::Surface::Plane(_), k::Surface::Cylinder { .. }) => (f0, f1),
            (k::Surface::Cylinder { .. }, k::Surface::Plane(_)) => (f1, f0),
            _ => return Ok(false),
        };
        let k::Surface::Cylinder { origin, axis, radius: rc, .. } = wall.face_surface()? else { return Ok(false) };
        let edge = shape.sub_shape(ShapeType::Edge, e)?;
        let info = edge.edge_info()?;
        if !info.closed || r <= 0.0 {
            return Ok(false);
        }
        let p = edge.point_at(info.first_param)?;
        let n = plane.normal_at_point(p)?.normalize();
        let axis = axis.normalize();
        if axis.dot(n).abs() < 1.0 - 1e-9 {
            return Ok(false);
        }
        let base = origin + axis * (p - origin).dot(axis);
        let Some(radial) = (p - base).try_normalize() else { return Ok(false) };
        // A boss (its material inside the wall) standing out of the plane.
        if wall.normal_at_point(p)?.dot(radial) <= 0.0 {
            return Ok(false);
        }
        // The wall's far edges all at one height h off the plane, each with a cap: a plane facing the same way.
        let mut h: Option<f64> = None;
        for we in wall.edges() {
            let Ok(wi) = we.edge_info() else { return Ok(false) };
            let (a, b) = (we.point_at(wi.first_param)?, we.point_at(wi.last_param)?);
            if (b - a).cross(axis).length() < tol && (b - a).length() > tol {
                continue;
            }
            let ds = [wi.first_param, 0.5 * (wi.first_param + wi.last_param), wi.last_param].map(|t| we.point_at(t).map(|q| (q - p).dot(n)));
            let mut far = false;
            for d in ds {
                let d = d?;
                if d.abs() <= tol {
                    continue;
                }
                far = true;
                match h {
                    None => h = Some(d),
                    Some(x) if (x - d).abs() <= tol => {}
                    _ => return Ok(false),
                }
            }
            if far {
                let cap = faces.iter().find(|f| !f.is_same(wall) && f.edges().iter().any(|x| x.is_same(&we)));
                if !cap.is_some_and(|f| matches!(f.face_surface(), Ok(k::Surface::Plane(_))) && f.normal_at_point(a).is_ok_and(|m| m.normalize().dot(n) > 1.0 - 1e-9)) {
                    return Ok(false);
                }
            }
        }
        let Some(h) = h.filter(|&h| h > tol && h < r * (1.0 - 1e-9)) else { return Ok(false) };
        // In the half-plane through the axis and p (s from the axis, t off the plane): the ball's centre at (big, r),
        // touching the plane at big and the far rim at (rc, h).
        let big = rc + (r * r - (r - h) * (r - h)).sqrt();
        let at = |s: f64, t: f64| base + radial * s + n * t;
        let (a0, a1) = (-std::f64::consts::FRAC_PI_2, (h - r).atan2(rc - big));
        let mid = 0.5 * (a0 + a1);
        let profile = k::make_wire(&[
            k::make_line(at(rc, 0.0), at(big, 0.0))?,
            k::make_arc_3pts(at(big, 0.0), at(big + r * mid.cos(), r + r * mid.sin()), at(rc, h))?,
            k::make_line(at(rc, h), at(rc, 0.0))?,
        ])?;
        let tool = k::revolve(&k::make_face_from_wire(&profile, true)?, base, axis, std::f64::consts::TAU)?.shape;
        // (Trimmed by the plane's outline carried on off it.)
        let Some(outer) = plane.wires().into_iter().max_by(|a, b| {
            let d = |w: &Shape| w.bounding_box(false).map(|bb| bb.diagonal()).unwrap_or(0.0);
            d(a).total_cmp(&d(b))
        }) else {
            return Ok(false);
        };
        let prism = k::extrude(&k::make_face_from_wire(&outer, true)?, n * (h + r))?.shape;
        rings.push((tool, prism, body.edges[e].clone()));
    }
    let legacy = k::kernel_legacy();
    // (The fused part is checked: a tool trimmed where the outline crosses its torus can fail OCCT's check alone.)
    let trimmed: Vec<k::Result<k::OpResult>> = rings.par_iter().map(|(tool, prism, _)| k::with_kernel_legacy(legacy.clone(), || k::common(tool, prism))).collect();
    for (tool, (_, _, ename)) in trimmed.into_iter().zip(rings) {
        let tool = tool?.shape;
        if tool.count(ShapeType::Solid) != 1 {
            return Ok(false);
        }
        let blend = Arc::new(TopoName::face(feature, Role::Blend(ename.clone())));
        let generated = Arc::new(TopoName::face(feature, Role::Generated(ename)));
        let names: Vec<Name> = tool.faces().iter().map(|f| if matches!(f.face_surface(), Ok(k::Surface::Torus { .. })) { blend.clone() } else { generated.clone() }).collect();
        adds.push(NamedShape::new(tool, names));
    }
    if !open.is_empty() {
        if sizes.windows(2).any(|w| w[0] != w[1]) {
            return Ok(false);
        }
        let Some(tools) = part_boss_tools(ev, &body, &open, sizes.first().copied().unwrap_or(0.0), scale)? else { return Ok(false) };
        adds.splice(0..0, tools.0);
        plugs = tools.1;
    }
    // The tools fused on, `at_once` together, then the pockets cut.
    let steps = |at_once: usize| -> k::Result<Vec<k::OpResult>> {
        let mut done: Vec<k::OpResult> = Vec::new();
        let tools = adds.chunks(at_once).map(|t| (k::BooleanOp::Fuse, t.iter().map(|t| t.shape.clone()).collect::<Vec<_>>()));
        let pockets = (!plugs.is_empty() || !cuts.is_empty()).then(|| (k::BooleanOp::Cut, plugs.iter().map(|x| &x.pocket).chain(cuts.iter().map(|c| &c.shape)).cloned().collect()));
        for (op, tools) in tools.chain(pockets) {
            let part = done.last().map_or(shape, |r| &r.shape);
            done.push(k::boolean(op, std::slice::from_ref(part), &tools, &k::BooleanOptions::default())?);
        }
        Ok(done)
    };
    let trims = || -> Vec<k::Result<k::OpResult>> { plugs.par_iter().map(|x| k::with_kernel_legacy(legacy.clone(), || x.trimmed())).collect() };
    let fused = |at_once: usize| -> FResult<Option<(NamedShape, k::OpResult)>> {
        let (steps, trims) = rayon::join(|| k::with_kernel_legacy(legacy.clone(), || steps(at_once)), trims);
        let steps = steps?;
        let mut part = body_named(&body);
        for (tools, res) in adds.chunks(at_once).zip(&steps) {
            if !within_tools(&part.shape, &res.shape, k::BooleanOp::Fuse, tools) {
                return Ok(None);
            }
            let args: Vec<&crate::naming::ShapeNames> = std::iter::once(&part.names).chain(tools.iter().map(|t| &t.names)).collect();
            let names = ev.name_result(&args, &res.history, &res.shape, &BTreeMap::new(), None);
            part = NamedShape::new(res.shape.clone(), names);
        }
        if let (Some(open), false) = (steps.last(), plugs.is_empty() && cuts.is_empty()) {
            let filled = plugged(ev, &part, open, (&plugs, cuts), trims)?;
            if !within(&part.shape, &open.shape, k::BooleanOp::Cut, plugs.iter().map(|x| &x.pocket).chain(cuts.iter().map(|c| &c.shape))) || !within(&open.shape, &filled.shape, k::BooleanOp::Fuse, plugs.iter().map(|x| &x.tool.shape)) {
                return Ok(None);
            }
            part = filled;
        }
        let un = k::unify_same_domain(&part.shape)?;
        let whole = un.shape.is_valid() && un.shape.count(ShapeType::Solid) == 1 && un.shape.open_edges()? == 0;
        Ok(whole.then_some((part, un)))
    };
    let built = match fused(adds.len().max(1)) {
        Ok(Some(b)) => b,
        _ if open.is_empty() => return Ok(false),
        // (One at a time where OCCT fails on them together.)
        _ => match fused(1)? {
            Some(b) => b,
            None => return Ok(false),
        },
    };
    let (fused, un) = built;
    let names = ev.name_result(&[&fused.names], &un.history, &un.shape, &BTreeMap::new(), None);
    ev.replace_body(bi, un.shape, names);
    Ok(true)
}

/// Where a rim's round can have its seam (the wedge's cylinder's x direction): an angle about the axis at which
/// its touch lines on the plane and the cylinder stay (a point a little past each lies on its face), from the
/// cylinder's own seam round; the seam's ends then split only pieces of one curve (one edge, as live's, which has no
/// seam), never a curve where the round meets another face or round.
/// The region a rim's chamfer `d` takes off `wedge` (the rim's plane and cylinder about it), all round the rim: live's
/// chamfer is the chord of one ball rolling between the plane and the cylinder (2384, 2441), its radius `d tan(φ / 2)`
/// at the edge's middle (φ the faces' angle there), so the setback is `d` there and follows the angle elsewhere. The
/// wedge split by the closed sheet through the ball's touch points (each chord a little longer both ways), the piece
/// at the rim kept: its faces on the plane and the cylinder are theirs. The sheet starts at `seam` (a radial off the
/// part).
fn rim_chamfer_tool(rim: &Rim, edge: &Shape, d: f64, kind: RimBlend, wedge: &Shape, seam: DVec3, scale: f64) -> FResult<Shape> {
    let (x, y) = rim.frame();
    let angle = |v: DVec3| v.dot(y).atan2(v.dot(x));
    // The edge's middle: an arc's; a whole rim's, where Parasolid's ellipse is halfway round from its start. An equal
    // chamfer (live 2441, our axis): the major axis's end toward the cylinder's axis seen on the plane; an Offset one
    // (live c2-hunting-knife's Chamfer 2, Parasolid's axis = ours: its hole's rims start at x 27.5 and 32.5): the end
    // away from it. (Which is Parasolid's rule for both is open.)
    let a_mid = if rim.arc.is_empty() {
        rim.whole_middle() + if matches!(kind, RimBlend::Offset { .. }) { std::f64::consts::PI } else { 0.0 }
    } else {
        let info = edge.edge_info()?;
        rim.angle_of(edge.point_at(0.5 * (info.first_param + info.last_param))?)
    };
    // The point `ow` off the cylinder and `op` under the plane at angle `a`, and its feet on the plane and the cylinder.
    let ball = |a: f64, ow: f64, op: f64| -> (DVec3, DVec3, DVec3) {
        let (p, radial) = rim.at(x, y, a);
        let base = rim.origin + radial * (rim.rc + rim.out * ow);
        let c = base + rim.axis * (((p - base).dot(rim.np) - op) / rim.axis.dot(rim.np));
        (p, c + rim.np * op, c - radial * (rim.out * ow))
    };
    let (_, radial) = rim.at(x, y, a_mid);
    let phi = std::f64::consts::PI - rim.np.dot(-radial * rim.out).clamp(-1.0, 1.0).acos();
    // An equal chamfer: one rolling ball, its setback `d` at the middle. An Offset one: the offsets whose feet lie at
    // the asked distances there (Distance 1 on its face, the other from the angle or its distance).
    let (ow, op) = match kind {
        RimBlend::Offset { on_wall, other } => {
            let e = match other {
                OffsetOther::Angle(a) if a + phi < std::f64::consts::PI - 1e-9 => d * a.sin() / (a + phi).sin(),
                OffsetOther::Angle(_) => return Err(fail("the chamfer's angle doesn't meet the other face")),
                OffsetOther::Distance(e) => e,
            };
            let (o_ref, o_other) = feet_offsets(d, e, phi.cos())?;
            if on_wall { (o_ref, o_other) } else { (o_other, o_ref) }
        }
        _ => {
            let r = d * (phi / 2.0).tan();
            (r, r)
        }
    };
    let r = ow.max(op);
    if !r.is_finite() || ow <= 0.0 || op <= 0.0 {
        return Err(fail("the rim's faces are tangent"));
    }
    const N: usize = 64;
    let mut chords = Vec::new();
    for k in 0..N {
        // (From the wedge's seam, off the part: the sheet's own seam would split the chamfer face.)
        let (_, t1, t2) = ball(angle(seam) + k as f64 * std::f64::consts::TAU / N as f64, ow, op);
        let past = (t2 - t1) * 0.25;
        chords.push(k::make_wire(&[k::make_line(t1 - past, t2 + past)?])?);
    }
    let sheet = k::loft(&chords, &k::LoftOptions { solid: false, closed: true, ..Default::default() })?.shape;
    let (p, t1, t2) = ball(a_mid, ow, op);
    let inside = (p + t1 + t2) / 3.0;
    let pieces = k::split(std::slice::from_ref(wedge), std::slice::from_ref(&sheet), &k::BooleanOptions::default())?.shape.solids();
    // The piece keeping the wedge's rim edge (closed, through the rim's point): no classification against the sheet's
    // B-spline (~1 ms each, a dozen pieces a rim).
    let at = k::make_vertex(p)?;
    let keeps_rim = |piece: &Shape| piece.edges().iter().any(|e| e.edge_info().is_ok_and(|i| i.closed) && k::distance(e, &at).is_ok_and(|d| d.distance < scale * 1e-7));
    let mut kept = pieces.iter().filter(|piece| keeps_rim(piece));
    if let (Some(one), None) = (kept.next(), kept.next()) {
        return Ok(one.clone());
    }
    pieces
        .into_iter()
        .find(|piece| piece.classify_point(inside, scale * 1e-9).is_ok_and(|c| c == k::PointClass::Inside))
        .ok_or_else(|| fail("the chamfer's sheet didn't cut the rim off the wedge"))
}

fn seam_where_whole(rim: &Rim, r: f64) -> FResult<DVec3> {
    let (x, y) = rim.frame();
    // An arc's blend: the middle of the longest way round off the arc, where the result keeps none of it (just past
    // the arc's ends the blend runs on until it leaves the part).
    if !rim.arc.is_empty() {
        const N: usize = 64;
        let angle = |k: usize| k as f64 * std::f64::consts::TAU / N as f64;
        let off: Vec<bool> = (0..N).map(|k| !rim.on_arc(angle(k))).collect();
        let (mut best, mut best_len) = (0, 0);
        for start in (0..N).filter(|&k| off[k] && !off[(k + N - 1) % N]) {
            let len = (0..N).take_while(|&j| off[(start + j) % N]).count();
            if len > best_len {
                (best, best_len) = (start, len);
            }
        }
        return Ok(rim.at(x, y, angle(best) + angle(best_len) / 2.0).1);
    }
    let along_w = rim.axis * rim.axis.dot(rim.wp).signum();
    const N: usize = 16;
    for k in 0..N {
        // 0, +1, -1, +2, ... steps from the cylinder's seam.
        let step = (k as f64 / 2.0).ceil() * if k % 2 == 1 { 1.0 } else { -1.0 };
        let (p, radial) = rim.at(x, y, step * std::f64::consts::TAU / N as f64);
        let into_p = (radial - rim.np * radial.dot(rim.np)).normalize() * rim.out;
        if rim.plane.contains_point(p + into_p * (1.2 * r), r * 1e-3)? && rim.wall.contains_point(rim.onto_wall(p + along_w * (2.2 * r)), r * 1e-3)? {
            return Ok(radial);
        }
    }
    Ok(x)
}

/// A variable round's radius law as cubic Hermite spans: its points (fraction from the edge's start, radius) and the
/// slope (per fraction) at each.
pub type RadiusLaw = (Vec<(f64, f64)>, Vec<f64>);

/// Whether a variable round of straight edge `e` between two planes is wider somewhere than a face beside it (its
/// setback past the face's far side): where OCCT's variable fillet fails (c2-tpd-fillet-variable: 40 mm on 25 mm walls,
/// ~70 ms to fail), so [`variable_round`] goes first. The law's largest radius is bounded by its Bézier values.
pub fn variable_round_overflows(shape: &Shape, e: usize, (points, slopes): &RadiusLaw) -> bool {
    let (Ok(edge), Ok(ef)) = (shape.sub_shape(ShapeType::Edge, e), shape.edge_faces()) else { return false };
    let Ok(info) = edge.edge_info() else { return false };
    let k::Curve::Line { .. } = info.curve else { return false };
    let Some(fs) = ef.get(e).filter(|f| f.len() == 2) else { return false };
    let faces = shape.faces();
    let mid = 0.5 * (info.start + info.end);
    let d = (info.end - info.start).normalize();
    let mut normals = Vec::new();
    let mut width = f64::INFINITY;
    for &f in fs {
        let face = &faces[f as usize];
        let (Ok(Some(_)), Ok(n)) = (face.face_plane(), face.normal_at_point(mid)) else { return false };
        normals.push(n.normalize());
        let off = |q: DVec3| (q - info.start - d * (q - info.start).dot(d)).length();
        width = width.min(face.vertices().iter().filter_map(|v| v.vertex_point().ok()).map(off).fold(0.0, f64::max));
    }
    let half = 0.5 * normals[0].dot(normals[1]).clamp(-1.0, 1.0).acos();
    let len = (info.end - info.start).length().max(1e-12);
    let mut r_max = points.iter().map(|p| p.1).fold(0.0, f64::max);
    for (w, m) in points.windows(2).zip(slopes.windows(2)) {
        let h = (w[1].0 - w[0].0) * len;
        r_max = r_max.max(w[0].1 + m[0] / len * h / 3.0).max(w[1].1 - m[1] / len * h / 3.0);
    }
    r_max * half.tan() > width * (1.0 + 1e-9)
}

/// A variable round of straight edges between planes where OCCT's fails (c2-tpd-fillet-variable's Fillet 1: radii to
/// 40 mm on 25 mm walls, the round running down onto the floor): per edge, its exact round (`k::round_tool`: the
/// circular section swept with the radius its law gives, `law`: the Hermite spans' points (fraction from the edge's
/// start, radius) and slopes per fraction), on past a free end (into a corner's neighbour's round, mitred there), and
/// every edge's region between the edge and its round cut away (added at a concave edge) at once, so a round ends where
/// it meets the faces beyond or another round.
pub fn variable_round(ev: &mut EvalCtx, bi: usize, laws: &[(usize, RadiusLaw)]) -> FResult<()> {
    variable_round_in(ev, bi, laws, None)
}

/// The cubic Bézier `b` (values over t in [0, 1]) over [t0, t1] alone (de Casteljau).
fn bezier_part(b: [f64; 4], t0: f64, t1: f64) -> [f64; 4] {
    let split = |b: [f64; 4], t: f64| -> ([f64; 4], [f64; 4]) {
        let l = |a: f64, c: f64| a + (c - a) * t;
        let (p01, p12, p23) = (l(b[0], b[1]), l(b[1], b[2]), l(b[2], b[3]));
        let (p012, p123) = (l(p01, p12), l(p12, p23));
        let p = l(p012, p123);
        ([b[0], p01, p012, p], [p, p123, p23, b[3]])
    };
    let (_, right) = split(b, t0);
    if t1 >= 1.0 - 1e-15 || t0 >= 1.0 - 1e-15 {
        return right;
    }
    split(right, (t1 - t0) / (1.0 - t0)).0
}

/// [`variable_round`] of one edge's span alone where `range` is given (a partial variable fillet, live 3028: the whole
/// edge's law within the span, flat ends): from and to, as distances along each edge from its start.
pub fn variable_round_in(ev: &mut EvalCtx, bi: usize, laws: &[(usize, RadiusLaw)], range: Option<(f64, f64)>) -> FResult<()> {
    use super::sheetmetal_util::{body_named, bool_named};
    let body = ev.ctx.bodies[bi].clone();
    let shape = &body.shape;
    let faces = shape.faces();
    let ef = shape.edge_faces()?;
    let scale = shape.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0).max(1e-9);
    let feature = ev.feature;
    let (mut cuts, mut adds) = (Vec::new(), Vec::new());
    for (e, (points, slopes)) in laws {
        let (Some(&(_, r_start)), Some(&(_, r_end))) = (points.first(), points.last()) else { return Err(fail("an empty law")) };
        let edge = shape.sub_shape(ShapeType::Edge, *e)?;
        let info = edge.edge_info()?;
        if !matches!(info.curve, k::Curve::Line { .. }) {
            return Err(fail("a variable round of a curved edge"));
        }
        let fs = ef.get(*e).filter(|f| f.len() == 2).ok_or_else(|| fail("the edge doesn't have two faces"))?;
        let ff = [&faces[fs[0] as usize], &faces[fs[1] as usize]];
        if ff.iter().any(|f| f.face_plane().ok().flatten().is_none()) {
            return Err(fail("a variable round off planes"));
        }
        let (a, b) = (info.start, info.end);
        let len = (b - a).length();
        let d = (b - a) / len;
        let fr = frame_at(shape, ff, (a + b) * 0.5, d, scale)?;
        let convex = fr.u[0].dot(fr.m[1]) > 0.0;
        // On past an end with nothing of the part beyond it (a corner's: the neighbour's round meets this one there).
        let ext = |p: DVec3, out: DVec3, r: f64| -> FResult<f64> {
            if !convex {
                return Ok(0.0);
            }
            let probe = p + out * (r * 0.5) + (fr.u[0] + fr.u[1]) * (r * 0.05);
            Ok(if shape.classify_point(probe, scale * 1e-9)? == k::PointClass::Outside { 1.5 * r } else { 0.0 })
        };
        let (lo, hi) = range.unwrap_or((0.0, len));
        let (e0, e1) = (if lo <= 1e-12 * len { ext(a, -d, r_start)? } else { 0.0 }, if hi >= len * (1.0 - 1e-12) { ext(b, d, r_end)? } else { 0.0 });
        // The law's spans as cubic Béziers in s (the slopes per fraction: per length / len), the ends' run-ons constant.
        let mut spans: Vec<(f64, f64, [f64; 4])> = Vec::new();
        if e0 > 0.0 {
            spans.push((-e0, 0.0, [r_start; 4]));
        }
        for (k, w) in points.windows(2).enumerate() {
            let (s0, s1) = (w[0].0 * len, w[1].0 * len);
            let h = s1 - s0;
            let (m0, m1) = (slopes[k] / len, slopes[k + 1] / len);
            let b = [w[0].1, w[0].1 + m0 * h / 3.0, w[1].1 - m1 * h / 3.0, w[1].1];
            // (Only what lies in the range: the span cut at its ends.)
            let (c0, c1) = (s0.max(lo), s1.min(hi));
            if c1 - c0 <= 1e-12 * len {
                continue;
            }
            spans.push((c0, c1, if c0 > s0 || c1 < s1 { bezier_part(b, (c0 - s0) / h, (c1 - s0) / h) } else { b }));
        }
        if e1 > 0.0 {
            spans.push((len, len + e1, [r_end; 4]));
        }
        let half = fr.m[0].dot(fr.m[1]).clamp(-1.0, 1.0).acos() / 2.0;
        let tool = k::round_tool(a, d, fr.u[0], fr.u[1], half, &spans)?;
        if !tool.is_valid() || tool.count(ShapeType::Solid) != 1 {
            return Err(fail("a variable round's tool isn't one solid"));
        }
        // Its round: the face on neither support's plane.
        let ename = body.edges[*e].clone();
        let blend = Arc::new(TopoName::face(feature, Role::Blend(ename.clone())));
        let generated = Arc::new(TopoName::face(feature, Role::Generated(ename)));
        let names: Vec<Name> = tool.faces().iter().map(|f| if f.face_plane().ok().flatten().is_some() { generated.clone() } else { blend.clone() }).collect();
        let named = NamedShape::new(tool, names);
        if convex { cuts.push(named) } else { adds.push(named) }
    }
    let mut named = body_named(&body);
    for (op, tools) in [(k::BooleanOp::Cut, cuts), (k::BooleanOp::Fuse, adds)] {
        if tools.is_empty() {
            continue;
        }
        let (s, n) = bool_named(ev, op, &named, &tools)?;
        if !within_tools(&named.shape, &s, op, &tools) {
            return Err(fail("the rounds' Booleans lost the part"));
        }
        named = NamedShape::new(s, n);
    }
    let un = k::unify_same_domain(&named.shape)?;
    if !un.shape.is_valid() || un.shape.count(ShapeType::Solid) != 1 {
        return Err(fail("the result is not one valid solid"));
    }
    let names = ev.name_result(&[&named.names], &un.history, &un.shape, &BTreeMap::new(), None);
    ev.replace_body(bi, un.shape, names);
    Ok(())
}

/// A chamfer whose sides Onshape measures other than OCCT where a face is curved across the edge. Tangent (APEX_RANGE):
/// `d` along each face's tangent line from where the two meet, or `d` along the reference face's and the chamfer at an
/// angle to it. Offset's distance and angle: the angle to the straight line from the chamfer's side to the edge (OCCT:
/// to the reference face's tangent there).
#[derive(Clone, Copy)]
pub enum ChamferSides {
    Tangent(f64, f64),
    TangentAngle(f64, f64),
    OffsetAngle(f64, f64),
}

/// A point on a face's section across an edge and its unit tangent, at a parameter from the edge.
type SectionCurve = Box<dyn Fn(f64) -> (glam::DVec2, glam::DVec2)>;

/// A face's section across an edge: a line, or a circle about a center.
enum Sec {
    Line,
    Circle(DVec3, f64),
}

/// The section of a face across edge curve `curve` at `p`, where it is the same all along the edge (a plane or a
/// parallel cylinder along a line; a face of revolution about an arc's axis).
fn constant_section(surface: &k::Surface, curve: &k::Curve, p: DVec3) -> Option<Sec> {
    let parallel = |a: DVec3, b: DVec3| a.normalize().cross(b.normalize()).length() < 1e-9;
    let on_axis = |q: DVec3, c: DVec3, axis: DVec3| (q - c).cross(axis.normalize()).length() < 1e-9;
    match (curve, surface) {
        (k::Curve::Line { .. }, k::Surface::Plane(_)) => Some(Sec::Line),
        (k::Curve::Line { direction, .. }, k::Surface::Cylinder { origin, axis, radius, .. }) if parallel(*direction, *axis) => {
            let a = axis.normalize();
            Some(Sec::Circle(*origin + a * (p - *origin).dot(a), *radius))
        }
        (k::Curve::Circle { axis, .. }, k::Surface::Plane(pl)) if parallel(*axis, pl.normal) => Some(Sec::Line),
        (k::Curve::Circle { center, axis, .. }, k::Surface::Cylinder { origin, axis: a, .. } | k::Surface::Cone { origin, axis: a, .. })
            if parallel(*axis, *a) && on_axis(*origin, *center, *axis) =>
        {
            Some(Sec::Line)
        }
        (k::Curve::Circle { center, axis, .. }, k::Surface::Sphere { center: c, radius, .. }) if on_axis(*c, *center, *axis) => Some(Sec::Circle(*c, *radius)),
        (k::Curve::Circle { center, axis, .. }, k::Surface::Torus { center: c, axis: a, major_radius, minor_radius }) if parallel(*axis, *a) && on_axis(*c, *center, *axis) => {
            let a = a.normalize();
            let radial = ((p - *c) - a * (p - *c).dot(a)).normalize_or_zero();
            Some(Sec::Circle(*c + radial * *major_radius, *minor_radius))
        }
        _ => None,
    }
}

/// A chamfer in OCCT's terms at edge `e` (an index in `shape`'s edges): the straight distances from the edge to where
/// it meets `faces[0]` (the reference face) and `faces[1]`; Some(None) where OCCT reads `chamfer` as Onshape does. None
/// where a face's section changes along the edge. Live (11-08, a flat on a round shaft) for all five.
pub fn chamfer_offsets(shape: &Shape, e: usize, faces: [&Shape; 2], chamfer: ChamferSides) -> FResult<Option<Option<[f64; 2]>>> {
    use glam::DVec2;
    let edge = shape.sub_shape(ShapeType::Edge, e)?;
    let info = edge.edge_info()?;
    let mid = 0.5 * (info.first_param + info.last_param);
    let (p, t) = (edge.point_at(mid)?, edge.tangent_at(mid)?.normalize());
    let scale = shape.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0).max(1e-9);
    let mut secs = Vec::new();
    for f in faces {
        let Some(sec) = constant_section(&f.face_surface()?, &info.curve, p) else { return Ok(None) };
        secs.push(sec);
    }
    // (OCCT's distance and angle stops below 90°: an acute edge's chamfer can lean further.)
    let curved = match chamfer {
        ChamferSides::OffsetAngle(_, angle) | ChamferSides::TangentAngle(_, angle) if angle >= std::f64::consts::FRAC_PI_2 => true,
        ChamferSides::OffsetAngle(..) => matches!(secs[0], Sec::Circle(..)),
        _ => secs.iter().any(|s| matches!(s, Sec::Circle(..))),
    };
    if !curved {
        return Ok(Some(None));
    }
    let frame = frame_at(shape, faces, p, t, scale)?;
    let e1 = frame.u[0].normalize();
    let e2 = t.cross(e1);
    let flat = |v: DVec3| DVec2::new(v.dot(e1), v.dot(e2));
    // Each face's section from the edge (the origin) into the face: a point and its unit tangent at parameter φ
    // (a length along a line, an angle around a circle).
    let curves: Vec<SectionCurve> = secs
        .iter()
        .zip(frame.u)
        .map(|(sec, u)| -> SectionCurve {
            let b = flat(u).normalize();
            match *sec {
                Sec::Line => Box::new(move |s| (b * s, b)),
                Sec::Circle(c, r) => {
                    let c = flat(c - p);
                    let a = -c / r;
                    Box::new(move |phi: f64| (c + (a * phi.cos() + b * phi.sin()) * r, b * phi.cos() - a * phi.sin()))
                }
            }
        })
        .collect();
    let start = |sec: &Sec, d: f64| match sec {
        Sec::Line => d,
        Sec::Circle(_, r) => d / r,
    };
    let angle_between = |a: DVec2, b: DVec2| a.perp_dot(b).abs().atan2(a.dot(b));
    let residual = |x: [f64; 2]| -> [f64; 2] {
        let (p0, t0) = curves[0](x[0]);
        let (p1, t1) = curves[1](x[1]);
        match chamfer {
            ChamferSides::Tangent(d0, d1) => {
                let gap = (p0 - t0 * d0) - (p1 - t1 * d1);
                [gap.x, gap.y]
            }
            ChamferSides::TangentAngle(d, angle) => {
                let apex = p0 - t0 * d;
                [(apex - p1).perp_dot(t1), angle_between(p1 - p0, -t0) - angle]
            }
            ChamferSides::OffsetAngle(d, angle) => [p0.length() - d, angle_between(p1 - p0, -p0) - angle],
        }
    };
    let (d0, d1) = match chamfer {
        ChamferSides::Tangent(a, b) => (a, b),
        ChamferSides::TangentAngle(d, angle) | ChamferSides::OffsetAngle(d, angle) if angle < std::f64::consts::FRAC_PI_4 => (d, d * angle.tan()),
        ChamferSides::TangentAngle(d, _) | ChamferSides::OffsetAngle(d, _) => (d, 2.0 * d),
    };
    let mut x = [start(&secs[0], d0), start(&secs[1], d1)];
    let tol = 1e-12 * scale;
    for _ in 0..60 {
        let f = residual(x);
        if f[0].hypot(f[1]) < tol {
            break;
        }
        let mut jac = [[0.0; 2]; 2];
        for j in 0..2 {
            let h = 1e-7 * x[j].abs().max(1e-3 * d0.max(1e-9));
            let mut y = x;
            y[j] += h;
            let g = residual(y);
            jac[0][j] = (g[0] - f[0]) / h;
            jac[1][j] = (g[1] - f[1]) / h;
        }
        let det = jac[0][0] * jac[1][1] - jac[0][1] * jac[1][0];
        if det.is_nan() || det.abs() <= 1e-300 {
            return Ok(None);
        }
        x[0] -= (f[0] * jac[1][1] - f[1] * jac[0][1]) / det;
        x[1] -= (jac[0][0] * f[1] - jac[1][0] * f[0]) / det;
    }
    let f = residual(x);
    let inside = |sec: &Sec, v: f64| v.is_finite() && v > 0.0 && (matches!(sec, Sec::Line) || v < std::f64::consts::PI);
    let miss = f[0].hypot(f[1]);
    if miss.is_nan() || miss >= tol * 1e3 || !inside(&secs[0], x[0]) || !inside(&secs[1], x[1]) {
        return Ok(None);
    }
    Ok(Some(Some([curves[0](x[0]).0.length(), curves[1](x[1]).0.length()])))
}

/// A folding round begun where its contact crosses the line's before it (live c2-cov2-face-blend-partial-fillet's Fillet 3,
/// its SPLINE face): the line's round cut from A (the contacts' crossing) to C (the line's other contact at the joint),
/// the folding round from A to B (its other contact there), the face under both from C to B, each straight in its
/// parameters; the faces within the three points' box (the cuts' corner side, the run-on pieces) replaced by one fill on
/// their rim. None where it doesn't come out one valid solid.
fn fill_crossed_corner(shape: &Shape, names: &[Name], corner: &Name, [a, b, c]: [DVec3; 3], scale: f64) -> FResult<Option<(Shape, Vec<Name>)>> {
    let tol = scale * 1e-7;
    let faces = shape.faces();
    let made = (|| -> Result<Option<(Shape, Vec<Name>)>, k::KernelError> {
        let on = |f: &Shape, p: DVec3| f.contains_point(p, tol * 100.0).unwrap_or(false);
        let near = |p: DVec3, q: DVec3| p.distance(q) < tol * 100.0;
        // (The lofted round's contact a few tenths of a micron off: the points snapped to the body's vertices, faces
        // found a little wider.)
        let vertices: Vec<DVec3> = shape.vertices().iter().filter_map(|v| v.vertex_point().ok()).collect();
        let snap = |p: DVec3| vertices.iter().copied().filter(|q| q.distance(p) < tol * 1e3).min_by(|x, y| x.distance(p).total_cmp(&y.distance(p))).unwrap_or(p);
        let (a, b, c) = (snap(a), snap(b), snap(c));
        let near_face = |f: &Shape, p: DVec3| f.contains_point(p, tol * 1e3).unwrap_or(false);
        let pick = |p: DVec3, q: DVec3| {
            let v: Vec<usize> = (0..faces.len()).filter(|&i| !faces[i].is_planar() && near_face(&faces[i], p) && near_face(&faces[i], q)).collect();
            (v.len() == 1).then(|| v[0])
        };
        let cut = |i: usize, p: DVec3, q: DVec3| -> Result<Shape, k::KernelError> {
            let f = &faces[i];
            let (pp, pq) = (f.project_point(p)?, f.project_point(q)?);
            let mut pts = (0..=16).map(|j| f.point_at_uv(pp.u + (pq.u - pp.u) * j as f64 / 16.0, pp.v + (pq.v - pp.v) * j as f64 / 16.0)).collect::<Result<Vec<_>, _>>()?;
            (pts[0], pts[16]) = (p, q);
            k::make_edge_on(f, &pts)
        };
        let (Some(fac), Some(fab), Some(fcb)) = (pick(a, c), pick(a, b), pick(c, b)) else { return Ok(None) };
        // B on the edge the folding round and the face under it share.
        let (body_ef, body_edges) = (shape.edge_faces()?, shape.edges());
        let bv = k::make_vertex(b)?;
        let mut b = b;
        let mut best = f64::INFINITY;
        for (e, fs) in body_edges.iter().zip(&body_ef) {
            if fs.contains(&(fab as u32)) && fs.contains(&(fcb as u32)) {
                let d = k::distance(&bv, e)?;
                if d.distance < best {
                    (best, b) = (d.distance, d.point_b);
                }
            }
        }
        let cuts = [cut(fac, a, c)?, cut(fab, a, b)?, cut(fcb, c, b)?];
        let split = k::imprint(shape, &cuts)?.shape;
        let (sf, ef, edges) = (split.faces(), split.edge_faces()?, split.edges());
        // The corner: the faces within the box of its three points (the cuts' side, and the run-on pieces inside).
        let (lo, hi) = (a.min(b).min(c) - DVec3::splat(tol * 1e3), a.max(b).max(c) + DVec3::splat(tol * 1e3));
        let dropped: Vec<bool> = sf.iter().map(|f| f.bounding_box(true).is_ok_and(|bb| bb.min.cmpge(lo).all() && bb.max.cmple(hi).all())).collect();
        // Its rim, each edge with the kept face beside it, in order.
        let mut rim: Vec<(Shape, usize, DVec3, DVec3)> = Vec::new();
        for (ei, fs) in ef.iter().enumerate() {
            let [f, g] = fs[..] else { continue };
            let (f, g) = (f as usize, g as usize);
            if dropped[f] == dropped[g] {
                continue;
            }
            let i = edges[ei].edge_info()?;
            rim.push((edges[ei].clone(), if dropped[f] { g } else { f }, i.start, i.end));
        }
        if rim.is_empty() {
            return Ok(None);
        }
        let mut ordered = vec![rim.remove(0)];
        let mut end = ordered[0].3;
        while !rim.is_empty() {
            let Some(next) = rim.iter().position(|r| near(r.2, end) || near(r.3, end)) else { return Ok(None) };
            let r = rim.remove(next);
            end = if near(r.2, end) { r.3 } else { r.2 };
            ordered.push(r);
        }
        if ordered.len() < 3 || !near(end, ordered[0].2) {
            return Ok(None);
        }
        // (Two rim edges on one kept face, an old vertex between them, as live's one edge: one edge on its surface
        // through both, the face rebuilt on it.)
        let mut kept = sf.clone();
        let mut i = 0;
        while ordered.len() > 3 && i < ordered.len() {
            let j = (i + 1) % ordered.len();
            if ordered[i].1 != ordered[j].1 {
                i += 1;
                continue;
            }
            let (x, y, f) = (ordered[i].clone(), ordered[j].clone(), ordered[i].1);
            if kept[f].wires().len() != 1 {
                return Ok(None);
            }
            let mid = if near(x.3, y.2) || near(x.3, y.3) { x.3 } else { x.2 };
            let from = |e: &Shape, p: DVec3| -> Result<Vec<DVec3>, k::KernelError> {
                let i = e.edge_info()?;
                let mut pts = (0..=8).map(|k| e.point_at(i.first_param + (i.last_param - i.first_param) * k as f64 / 8.0)).collect::<Result<Vec<_>, _>>()?;
                if !near(pts[0], p) {
                    pts.reverse();
                }
                Ok(pts)
            };
            let (p0, p1) = (if near(x.2, mid) { x.3 } else { x.2 }, if near(y.2, mid) { y.3 } else { y.2 });
            let mut pts = from(&x.0, p0)?;
            pts.extend(from(&y.0, mid)?.into_iter().skip(1));
            let edge = k::make_edge_on(&kept[f], &pts)?;
            let same = |e: &Shape, g: &Shape| {
                let (Ok(a), Ok(b)) = (e.edge_info(), g.edge_info()) else { return false };
                e.point_at(0.5 * (a.first_param + a.last_param)).is_ok_and(|m| g.point_at(0.5 * (b.first_param + b.last_param)).is_ok_and(|n| near(m, n)))
            };
            let mut rest: Vec<Shape> = kept[f].edges().into_iter().filter(|e| !same(e, &x.0) && !same(e, &y.0)).collect();
            // (The wire's edges in order, end to end.)
            let ends = |e: &Shape| e.edge_info().map(|i| (i.start, i.end));
            let mut tip = ends(&edge)?.1;
            let mut chain = vec![edge.clone()];
            while !rest.is_empty() {
                let Some(n) = rest.iter().position(|e| ends(e).is_ok_and(|(a, b)| near(a, tip) || near(b, tip))) else { return Ok(None) };
                let e = rest.remove(n);
                let (a, b) = ends(&e)?;
                tip = if near(a, tip) { b } else { a };
                chain.push(e);
            }
            kept[f] = k::make_face_on_own_curves(&kept[f], &k::make_wire(&chain)?)?;
            ordered[i] = (edge, f, p0, p1);
            ordered.remove(j);
        }
        let fill = [k::Continuity::Curvature, k::Continuity::Tangent].into_iter().find_map(|continuity| {
            let boundary: Vec<k::FillEdge> = ordered.iter().map(|(e, f, _, _)| k::FillEdge { edge: e.clone(), support: Some(kept[*f].clone()), continuity }).collect();
            k::fill_surface(&boundary, &[]).ok().map(|r| r.shape).filter(|r| r.is_valid())
        });
        let Some(fill) = fill.and_then(|f| f.faces().into_iter().next()) else { return Ok(None) };
        let mut parts: Vec<Shape> = kept.into_iter().zip(&dropped).filter(|(_, d)| !**d).map(|(f, _)| f).collect();
        parts.push(fill.clone());
        let sewn = k::sew(&parts, tol * 10.0, true)?.shape;
        if !sewn.is_valid() || sewn.count(ShapeType::Solid) != 1 || sewn.open_edges()? != 0 {
            return Ok(None);
        }
        // Each face named after the old face it lies on; the fill the corner's.
        let named = sewn
            .faces()
            .iter()
            .map(|f| {
                let Some(p) = super::helpers_a::point_on_face(f).filter(|p| !on(&fill, *p)) else { return corner.clone() };
                (0..faces.len()).find(|&i| on(&faces[i], p)).map_or_else(|| corner.clone(), |i| names[i].clone())
            })
            .collect();
        Ok(Some((sewn, named)))
    })();
    match made {
        Ok(r) => Ok(r),
        Err(e) => {
            if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
                eprintln!("section blend: crossed corner fill failed: {e}");
            }
            Ok(None)
        }
    }
}

/// A folding round's corner as live's (c2-body-draft-naming's Fillet 2 across Fillet 1's end, live's Fill 1 of its three
/// edges = its corner face): its neighbours' rounds cut back along the lines from A and B, where they meet the face the
/// round doesn't fold on, to C, where their contacts on the face it folds on meet (straight in their parameters: 14.7412
/// mm, live's 14.7414), and the three-sided hole left by them and the corner (named `corner`) filled as the Fill feature
/// fills its rim. None where it doesn't come out one valid solid.
fn fill_pinched_corner(shape: &Shape, names: &[Name], corner: &TopoName, [a, b, c]: [DVec3; 3], scale: f64) -> FResult<Option<(Shape, Vec<Name>)>> {
    let tol = scale * 1e-7;
    let faces = shape.faces();
    let near = |p: DVec3, q: DVec3| p.distance(q) < tol * 100.0;
    let has = |f: &Shape, p: DVec3| f.vertices().iter().any(|v| v.vertex_point().is_ok_and(|q| near(p, q)));
    let corner_set: Vec<usize> = (0..faces.len()).filter(|&i| names.get(i).is_some_and(|n| n.descends_from(corner))).collect();
    let round_with = |p: DVec3| (0..faces.len()).find(|&i| !corner_set.contains(&i) && !faces[i].is_planar() && has(&faces[i], c) && has(&faces[i], p));
    let (Some(ia), Some(ib)) = (round_with(a), round_with(b)) else { return Ok(None) };
    if corner_set.is_empty() || ia == ib {
        return Ok(None);
    }
    let made = (|| -> Result<Option<(Shape, Vec<Name>)>, k::KernelError> {
        // The line from `p` to C on face `i`, straight in its parameters.
        let cut = |i: usize, p: DVec3| -> Result<Option<Shape>, k::KernelError> {
            let f = &faces[i];
            let (pp, pc) = (f.project_point(p)?, f.project_point(c)?);
            if pp.distance > tol * 100.0 || pc.distance > tol * 100.0 {
                return Ok(None);
            }
            let pts = (0..=16).map(|j| f.point_at_uv(pp.u + (pc.u - pp.u) * j as f64 / 16.0, pp.v + (pc.v - pp.v) * j as f64 / 16.0)).collect::<Result<Vec<_>, _>>()?;
            Ok(Some(k::make_edge_on(f, &pts)?))
        };
        let (Some(ca), Some(bc)) = (cut(ia, a)?, cut(ib, b)?) else { return Ok(None) };
        let split = k::split_on(shape, &[ca.clone(), bc.clone()], tol)?.shape;
        let sf = split.faces();
        let ef = split.edge_faces()?;
        let edges = split.edges();
        // Each split face near the corner by the old face it lies on: the corner's, or a piece of a neighbour.
        let mine: Vec<usize> = corner_set.iter().copied().chain([ia, ib]).collect();
        let boxes: Vec<k::BoundingBox> = mine.iter().map(|&i| faces[i].bounding_box(true)).collect::<Result<_, _>>()?;
        let pad = DVec3::splat(tol * 100.0);
        let origin: Vec<Option<usize>> = sf
            .iter()
            .map(|f| {
                let p = super::helpers_a::point_on_face_estimate(f)?;
                mine.iter().zip(&boxes).find(|(i, bx)| (bx.min - pad).cmple(p).all() && p.cmple(bx.max + pad).all() && faces[**i].contains_point(p, tol * 10.0).unwrap_or(false)).map(|(i, _)| *i)
            })
            .collect();
        let on_cut = |e: &Shape| -> Result<bool, k::KernelError> {
            let i = e.edge_info()?;
            let mid = k::make_vertex(e.point_at(0.5 * (i.first_param + i.last_param))?)?;
            Ok(k::distance(&mid, &ca)?.distance < tol * 10.0 || k::distance(&mid, &bc)?.distance < tol * 10.0)
        };
        let cut_edge: Vec<bool> = edges.iter().zip(&ef).map(|(e, fs)| if fs.iter().any(|&f| origin[f as usize].is_some_and(|o| o == ia || o == ib)) { on_cut(e) } else { Ok(false) }).collect::<Result<_, _>>()?;
        // The corner and what lies past the cuts from it.
        let mut dropped: Vec<bool> = origin.iter().map(|o| o.is_some_and(|o| corner_set.contains(&o))).collect();
        let mut stack: Vec<usize> = (0..sf.len()).filter(|&i| dropped[i]).collect();
        while let Some(i) = stack.pop() {
            for (ei, fs) in ef.iter().enumerate() {
                if cut_edge[ei] || !fs.contains(&(i as u32)) {
                    continue;
                }
                for j in fs.iter().map(|&j| j as usize) {
                    if !dropped[j] && origin[j].is_some() {
                        dropped[j] = true;
                        stack.push(j);
                    }
                }
            }
        }
        // (Each neighbour keeps a piece.)
        if [ia, ib].iter().any(|&n| !(0..sf.len()).any(|i| origin[i] == Some(n) && !dropped[i])) {
            return Ok(None);
        }
        // The hole's rim: each edge between a dropped face and a kept one, with the kept one, in order round it.
        let mut rim: Vec<(Shape, usize, DVec3, DVec3)> = Vec::new();
        let mut cuts_on_rim = 0;
        for (ei, fs) in ef.iter().enumerate() {
            let (d, kept): (Vec<usize>, Vec<usize>) = fs.iter().map(|&f| f as usize).partition(|&f| dropped[f]);
            if d.len() == 1 && kept.len() == 1 {
                let i = edges[ei].edge_info()?;
                rim.push((edges[ei].clone(), kept[0], i.start, i.end));
                cuts_on_rim += cut_edge[ei] as usize;
            }
        }
        if rim.len() < 3 || cuts_on_rim != 2 {
            return Ok(None);
        }
        let mut ordered = vec![rim.remove(0)];
        let mut end = ordered[0].3;
        while !rim.is_empty() {
            let Some(next) = rim.iter().position(|r| near(r.2, end) || near(r.3, end)) else { return Ok(None) };
            let r = rim.remove(next);
            end = if near(r.2, end) { r.3 } else { r.2 };
            ordered.push(r);
        }
        if !near(end, ordered[0].2) {
            return Ok(None);
        }
        // (As the Fill feature's G2 of those edges: OCCT's plate declines it, the fair G1 fill.)
        let fill = [k::Continuity::Curvature, k::Continuity::Tangent].into_iter().find_map(|continuity| {
            let boundary: Vec<k::FillEdge> = ordered.iter().map(|(e, f, _, _)| k::FillEdge { edge: e.clone(), support: Some(sf[*f].clone()), continuity }).collect();
            k::fill_surface(&boundary, &[]).ok().map(|r| r.shape).filter(|r| r.is_valid())
        });
        let Some(fill) = fill.and_then(|f| f.faces().into_iter().next()) else { return Ok(None) };
        let mut parts: Vec<Shape> = sf.iter().zip(&dropped).filter(|(_, d)| !**d).map(|(f, _)| f.clone()).collect();
        parts.push(fill);
        let sewn = k::sew(&parts, tol * 10.0, true)?.shape;
        if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
            eprintln!("section blend: corner fill sewn: valid {} solids {} open {:?}", sewn.is_valid(), sewn.count(ShapeType::Solid), sewn.open_edges());
        }
        if !sewn.is_valid() || sewn.count(ShapeType::Solid) != 1 || sewn.open_edges()? != 0 {
            return Ok(None);
        }
        // Each face named after the old face it lies on; the fill the corner's.
        let corner_name = names[corner_set[0]].clone();
        let old_boxes: Vec<k::BoundingBox> = faces.iter().map(|f| f.bounding_box(true)).collect::<Result<_, _>>()?;
        let named = sewn
            .faces()
            .iter()
            .map(|f| {
                let p = super::helpers_a::point_on_face_estimate(f);
                let from = p.and_then(|p| (0..faces.len()).filter(|i| !corner_set.contains(i)).find(|&i| (old_boxes[i].min - pad).cmple(p).all() && p.cmple(old_boxes[i].max + pad).all() && faces[i].contains_point(p, tol * 10.0).unwrap_or(false)));
                from.map_or_else(|| corner_name.clone(), |i| names[i].clone())
            })
            .collect();
        Ok(Some((sewn, named)))
    })();
    match made {
        Ok(r) => Ok(r),
        Err(e) => {
            if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
                eprintln!("section blend: corner fill failed: {e}");
            }
            Ok(None)
        }
    }
}

/// Where a round of radius `r` runs into a tube it also rounds onto, OCCT's fillet leaves a corner patch (a B-spline
/// between the round, the tube, the plane under them and the torus of the round's end) that Parasolid makes a canal:
/// balls of radius `r` rolled on the round and the tube from the torus's end down to where they pinch on the plane, the
/// round and the tube run on up to their contact curves (asm-suspension's Lower Control Arm Fillet 3: live's 158.817 mm²
/// canal, 3890.94 mm² round, -131.3 mm³ a corner, OCCT's patch 241.32 mm² with slivers). Each such corner of `shape`
/// (named `names`) spliced in face by face; None where there is none or a splice doesn't come out one valid solid.
pub fn canal_corners(shape: &Shape, names: &[Name], r: f64) -> FResult<Option<(Shape, Vec<Name>)>> {
    let scale = shape.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0).max(1e-9);
    let (mut cur, mut cur_names) = (shape.clone(), names.to_vec());
    let mut any = false;
    // (First each corner by itself; then those that only come out valid once their neighbours are canals too.)
    for each_valid in [true, false] {
        let (mut s, mut n) = (cur.clone(), cur_names.clone());
        let mut more = false;
        for _ in 0..16 {
            let Some(next) = canal_corner(&s, &n, r, scale, each_valid && shape.is_valid())? else { break };
            (s, n) = next;
            more = true;
        }
        if more && s.is_valid() {
            (cur, cur_names) = (s, n);
            any = true;
        }
    }
    Ok(any.then_some((cur, cur_names)))
}

fn canal_corner(shape: &Shape, names: &[Name], r: f64, scale: f64, whole: bool) -> FResult<Option<(Shape, Vec<Name>)>> {
    let tol = scale * 1e-7;
    let faces = shape.faces();
    let ef = shape.edge_faces()?;
    let edges = shape.edges();
    let near = |a: DVec3, b: DVec3| a.distance(b) < tol * 100.0;
    let corners = |f: &Shape| -> Vec<DVec3> { f.vertices().iter().filter_map(|v| v.vertex_point().ok()).collect() };
    let shared = |a: &Shape, b: &Shape| -> Vec<DVec3> {
        let cb = corners(b);
        corners(a).into_iter().filter(|p| cb.iter().any(|q| near(*p, *q))).collect()
    };
    let edge_between = |a: &Shape, p: DVec3, q: DVec3| a.edges().into_iter().find(|e| e.edge_info().is_ok_and(|i| (near(i.start, p) && near(i.end, q)) || (near(i.start, q) && near(i.end, p))));
    for (pi, patch) in faces.iter().enumerate() {
        if !matches!(patch.face_surface(), Ok(k::Surface::BSpline { .. })) {
            continue;
        }
        // Its four neighbours: the round (radius r), the tube, the plane, the end torus (minor radius r).
        let mut nb: Vec<usize> = Vec::new();
        for (ei, e) in edges.iter().enumerate() {
            if !patch.edges().iter().any(|x| x.is_same(e)) {
                continue;
            }
            for f in ef[ei].iter().map(|&f| f as usize) {
                if f != pi && !nb.contains(&f) {
                    nb.push(f);
                }
            }
        }
        if nb.len() != 4 {
            continue;
        }
        let (mut round, mut tube, mut plane, mut torus, mut walked) = (None, None, None, None, None);
        for &f in &nb {
            match faces[f].face_surface() {
                Ok(k::Surface::Cylinder { origin, axis, radius, .. }) if (radius - r).abs() < tol => round = Some((f, origin, axis.normalize())),
                Ok(k::Surface::Cylinder { origin, axis, radius, .. }) if radius > r => tube = Some((f, origin, axis.normalize(), radius)),
                Ok(k::Surface::Plane(_)) => plane = Some(f),
                Ok(k::Surface::Torus { minor_radius, .. }) if (minor_radius - r).abs() < tol => torus = Some(f),
                // (OCCT walks a tube's foot between two corners: the torus as a B-spline.)
                Ok(k::Surface::BSpline { .. }) => walked = Some(f),
                _ => {}
            }
        }
        let (Some((ri, ro, d)), Some((ti, to, a, rc)), Some(li), Some(ni)) = (round, tube, plane, torus.or(walked)) else { continue };
        let (rf, tf, lf, nf_) = (&faces[ri], &faces[ti], &faces[li], &faces[ni]);
        let one = |v: Vec<DVec3>| if v.len() == 1 { Some(v[0]) } else { None };
        let at = |x: &Shape, y: &Shape| one(shared(patch, x).into_iter().filter(|p| corners(y).iter().any(|q| near(*p, *q))).collect());
        let (Some(pa), Some(pc), Some(pd), Some(pe)) = (at(rf, nf_), at(nf_, tf), at(rf, lf), at(lf, tf)) else { continue };
        // The round's axis and the directions from it to A (toward its other face) and D (toward the plane).
        let foot = |p: DVec3| ro + d * (p - ro).dot(d);
        let or = foot(pa);
        let (ns, nf) = ((pa - or).normalize(), (pd - foot(pd)).normalize());
        let theta = ns.dot(nf).clamp(-1.0, 1.0).acos();
        if theta < 0.1 || ((pa - or).length() - r).abs() > tol * 100.0 {
            continue;
        }
        // A ball's centre at t (0 at A, theta at the plane): 2r from the round's axis, rc + r from the tube's; of the two,
        // the one nearer `prev`.
        let centre = |t: f64, prev: DVec3| -> Option<DVec3> {
            let u = (ns * (theta - t).sin() + nf * t.sin()) / theta.sin();
            let w = or + u.normalize() * 2.0 * r - to;
            let (wd, wa, da) = (w.dot(d), w.dot(a), d.dot(a));
            // |w + d s - a ((w + d s) . a)|² = (rc + r)²
            let (qa, qb, qc) = (1.0 - da * da, 2.0 * (wd - wa * da), w.length_squared() - wa * wa - (rc + r).powi(2));
            let disc = qb * qb - 4.0 * qa * qc;
            if qa.abs() < 1e-12 || disc < -tol {
                return None;
            }
            let sq = disc.max(0.0).sqrt();
            [(-qb + sq) / (2.0 * qa), (-qb - sq) / (2.0 * qa)].map(|s| to + w + d * s).into_iter().min_by(|x, y| x.distance(prev).total_cmp(&y.distance(prev)))
        };
        let path = |from: i64, to_: i64, steps: i64| -> Option<Vec<DVec3>> {
            let mut prev = pa + ns * r;
            (from..=to_).map(|i| centre(theta * i as f64 / steps as f64, prev).inspect(|c| prev = *c)).collect()
        };
        let n: usize = 24;
        let Some(cs) = path(0, n as i64, n as i64) else { continue };
        if cs[0].distance(pa + ns * r) > tol * 1e3 {
            continue;
        }
        let c0 = cs[0];
        let ends_round = |e: Shape| {
            let i = e.edge_info()?;
            Ok::<_, k::KernelError>([0.25, 0.5, 0.75].iter().map(|t| e.point_at(i.first_param + (i.last_param - i.first_param) * t)).collect::<k::Result<Vec<_>>>()?.iter().all(|p| (p.distance(c0) - r).abs() < tol * 1e3))
        };
        if torus.is_none() && !edge_between(patch, pa, pc).is_some_and(|e| ends_round(e).unwrap_or(false)) {
            continue;
        }
        let on_round = |c: DVec3| foot(c) + (c - foot(c)) * 0.5;
        let on_tube = |c: DVec3| {
            let ft = to + a * (c - to).dot(a);
            ft + (c - ft) * (rc / (rc + r))
        };
        let cr_pts: Vec<DVec3> = cs.iter().map(|&c| on_round(c)).collect();
        let ct_pts: Vec<DVec3> = cs.iter().map(|&c| on_tube(c)).collect();
        let pb = cr_pts[n];
        // (A canal only where its balls pinch on the plane: both contacts meet there.)
        if !near(pb, ct_pts[n]) || !near(cr_pts[0], pa) || !near(ct_pts[0], pc) {
            continue;
        }
        let made = (|| -> Result<Option<(Shape, Vec<Name>)>, k::KernelError> {
            // The plane less the triangle D B E under the round run on.
            let db = k::make_line(pd, pb)?;
            let split = k::split_on(shape, std::slice::from_ref(&db), tol)?.shape;
            let split = if !whole || split.is_valid() { split } else { split.fixed(tol * 10.0)? };
            let sf = split.faces();
            let tri = (pd + pb + pe) / 3.0;
            let Some(tri_i) = sf.iter().position(|f| matches!(f.face_surface(), Ok(k::Surface::Plane(_))) && f.contains_point(tri, tol).unwrap_or(false)) else { return Ok(None) };
            let find = |x: &Shape| sf.iter().position(|f| matches!((f.face_surface(), x.face_surface()), (Ok(k::Surface::Cylinder { radius: p, .. }), Ok(k::Surface::Cylinder { radius: q, .. })) if (p - q).abs() < tol) && shared(f, x).len() >= 2);
            let (Some(rs), Some(ts), Some(ps)) = (find(rf), find(tf), sf.iter().position(|f| f.is_same(patch) || (matches!(f.face_surface(), Ok(k::Surface::BSpline { .. })) && [pa, pc, pd, pe].iter().all(|p| corners(f).iter().any(|q| near(*p, *q)))))) else { return Ok(None) };
            let (Some(ad), Some(ec), Some(be)) = (edge_between(&sf[rs], pa, pd), edge_between(&sf[ts], pe, pc), edge_between(&sf[tri_i], pb, pe)) else { return Ok(None) };
            let db = edge_between(&sf[tri_i], pd, pb).unwrap_or(db);
            let cr = k::make_edge_on(&sf[rs], &cr_pts)?;
            let ct = k::make_edge_on(&sf[ts], &ct_pts)?;
            let round_whole = k::face_with_edge_replaced(&sf[rs], &ad, &[db, cr.clone()])?;
            // (A boss's wall that already borders the plane there, the round running into its foot: the piece up to the canal
            // beside it, joined with it below.)
            // (A face made from a wire that runs the wrong way round comes out inside out.)
            let bounded = |on: &Shape, wire: Shape| -> Result<Shape, k::KernelError> {
                let f = k::make_face_on(on, &wire)?;
                if f.area()? < 0.0 { k::make_face_on(on, &wire.reversed()?) } else { Ok(f) }
            };
            let bordered = sf.iter().enumerate().any(|(i, f)| i != tri_i && f.edges().iter().any(|e| e.is_same(&be)));
            let tubes = if bordered {
                vec![sf[ts].clone(), bounded(&sf[ts], k::make_wire(&[be, ec, ct.clone()])?)?]
            } else {
                vec![k::face_with_edge_replaced(&sf[ts], &ec, &[be, ct.clone()])?]
            };
            // The canal: on a pipe of radius r round the centres (from a little before A), between the contact curves
            // and the ball's arc at A.
            let Some(pts) = path(-4, 4 * n as i64, 4 * n as i64) else { return Ok(None) };
            let spine = k::make_interpolated_spline(&pts, &[], false)?;
            // (The profile's seam opposite the canal, so the canal's face doesn't cross it.)
            let tangent = (pts[1] - pts[0]).normalize();
            let away = -((on_round(pts[0]) - pts[0]).normalize() + (on_tube(pts[0]) - pts[0]).normalize());
            let seam = (away - tangent * away.dot(tangent)).normalize();
            let circle = k::make_arc(pts[0], tangent, seam, r, 0.0, std::f64::consts::TAU)?;
            let prof = k::make_face_from_wire(&k::make_wire(&[circle])?, true)?;
            let pipe = k::sweep_pipe(&prof, &k::make_wire(&[spine])?)?.shape;
            let Some(side) = pipe.faces().into_iter().max_by(|x, y| x.area().unwrap_or(0.0).total_cmp(&y.area().unwrap_or(0.0))) else { return Ok(None) };
            let arc = k::make_arc_3pts(pa, c0 + ((pa + pc) * 0.5 - c0).normalize() * r, pc)?;
            let canal = bounded(&side, k::make_wire(&[cr, ct, arc])?)?;
            // Sewn: the rest as they were, the round and the tube whole, the canal.
            let mut parts: Vec<Shape> = Vec::new();
            for (i, f) in sf.iter().enumerate() {
                if ![tri_i, rs, ts, ps].contains(&i) {
                    parts.push(f.clone());
                }
            }
            parts.extend([round_whole, canal]);
            parts.extend(tubes);
            let sewn = k::sew(&parts, tol * 10.0, true)?.shape;
            let sewn = k::faces_wound_right(&sewn)?;
            let sewn = if !whole || sewn.is_valid() { sewn } else { sewn.fixed(tol * 10.0)? };
            let un = k::unify_same_domain_precise(&sewn)?.shape;
            let un = if un.is_valid() { un } else { k::hole_wires_restarted(&un)? };
            // (OCCT's other corner may still make it invalid: checked once all are canals.)
            // (The two patches lie within a radius of each other.)
            if (un.volume()? - shape.volume()?).abs() > patch.area()? * r {
                return Ok(None);
            }
            if (!un.is_valid() && whole) || un.count(ShapeType::Solid) != 1 || un.count(ShapeType::Face) != shape.count(ShapeType::Face) {
                return Ok(None);
            }
            // Each face named after the face it came from: the one a point inside it lies on, the canal the patch's.
            let inside = |f: &Shape| -> Option<DVec3> {
                let [u0, u1, v0, v1] = f.uv_bounds().ok()?;
                (1..8).flat_map(|i| (1..8).map(move |j| (i, j))).filter_map(|(i, j)| f.point_at_uv(u0 + (u1 - u0) * i as f64 / 8.0, v0 + (v1 - v0) * j as f64 / 8.0).ok()).find(|p| f.contains_point(*p, tol).unwrap_or(false))
            };
            let old_faces = faces.iter().enumerate();
            let mut out = Vec::new();
            for f in un.faces() {
                let from = inside(&f).and_then(|p| old_faces.clone().filter(|(i, _)| *i != pi).find(|(_, g)| g.contains_point(p, tol * 10.0).unwrap_or(false)).map(|(i, _)| i));
                // (The round and the tube grown past their old faces: by their surfaces.)
                let from = from.or_else(|| match f.face_surface() {
                    Ok(k::Surface::Cylinder { radius, .. }) if (radius - r).abs() < tol => Some(ri),
                    Ok(k::Surface::Cylinder { radius, .. }) if (radius - rc).abs() < tol => Some(ti),
                    _ => None,
                });
                out.push(names.get(from.unwrap_or(pi)).cloned().ok_or_else(|| k::KernelError::OperationFailed("a face with no name".into()))?);
            }
            Ok(Some((un, out)))
        })();
        match made {
            Ok(Some(x)) => return Ok(Some(x)),
            Ok(None) => {}
            Err(e) => {
                if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
                    eprintln!("canal corner: {e}");
                }
            }
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::{sides_untold, NamedShape, changed_faces, only_near_faces_gone, within_tools, ChainEdge, Section, Support, ball_edge, ball_section, ball_tools, chain, chain_ordered, grid_key, holds_point, holds_points, into_face, keep_loop_tools, kept_loop_tools, own_sections, plane_cylinder_contacts, rolling_ball, settle, tangency_ball, with_concave_balls};
    use glam::DVec3;
    use noshape_kernel::{self as k, Shape, ShapeType};

    /// A sprocket's outline of 64 edges, its teeth's sides relieved round the axis (c2-config-parts-sprockets' shape: 16
    /// teeth, 2.8 mm thick): refused before its tools are made only where no distance tells its faces' sides and its balls
    /// touch past them, and only as an outline of many edges.
    #[test]
    fn a_long_outline_with_balls_past_its_faces_gets_no_tools() {
        let (n, pitch, seat, outer, lean) = (16, 4.0 / (std::f64::consts::PI / 16.0).sin(), 2.55, 21.7, 65f64.to_radians());
        let turned = |i: usize, x: f64, y: f64| glam::DQuat::from_rotation_z(i as f64 * std::f64::consts::TAU / n as f64) * DVec3::new(pitch + x, y, 0.0);
        // A roller's seat to where its flanks go on tangent, and the flank to the outer circle.
        let (x, y) = (-seat * lean.cos(), seat * lean.sin());
        let b = (pitch + x) * lean.sin() + y * lean.cos();
        let along = -b + (b * b - (pitch + x).powi(2) - y * y + outer * outer).sqrt();
        let (tx, ty) = (x + along * lean.sin(), y + along * lean.cos());
        let mut outline = Vec::new();
        for i in 0..n {
            let (a, c) = (turned(i, tx, ty), turned(i + 1, tx, -ty));
            outline.push(k::make_line(turned(i, tx, -ty), turned(i, x, -y)).unwrap());
            outline.push(k::make_arc_3pts(turned(i, x, -y), turned(i, -seat, 0.0), turned(i, x, y)).unwrap());
            outline.push(k::make_line(turned(i, x, y), a).unwrap());
            outline.push(k::make_arc_3pts(a, (a + c).normalize() * outer, c).unwrap());
        }
        let face = k::make_face_from_wire(&k::make_wire(&outline).unwrap(), true).unwrap();
        let mut body = k::extrude(&face, DVec3::Z * 2.8).unwrap().shape;
        for (z, s) in [(2.8, -1.0), (0.0, 1.0)] {
            let p = |x: f64, d: f64| DVec3::new(x, 0.0, z + s * d);
            let relief = [k::make_arc_3pts(p(20.3, 0.0), p(21.35, 0.25), p(22.2, 0.9)), k::make_line(p(22.2, 0.9), p(22.2, 0.0)), k::make_line(p(22.2, 0.0), p(20.3, 0.0))];
            let relief = k::make_face_from_wire(&k::make_wire(&relief.map(Result::unwrap)).unwrap(), true).unwrap();
            body = k::cut(&body, &k::revolve(&relief, DVec3::ZERO, DVec3::Z, std::f64::consts::TAU).unwrap().shape).unwrap().shape;
        }
        let (faces, ef) = (body.faces(), body.edge_faces().unwrap());
        let top = faces.iter().position(|f| f.bounding_box(false).is_ok_and(|b| b.min.z > 2.8 - 1e-6)).unwrap() as u32;
        let rim: Vec<usize> = (0..ef.len()).filter(|&i| ef[i].contains(&top)).collect();
        assert_eq!(rim.len(), 64);
        let chain = chain_ordered(&body, &rim, false).unwrap();
        let scale = body.bounding_box(false).unwrap().diagonal();
        let edges: Vec<_> = chain.iter().map(|c| ball_edge(c, [ef[c.index][0] as usize, ef[c.index][1] as usize], [&faces[ef[c.index][0] as usize], &faces[ef[c.index][1] as usize]], scale).unwrap()).collect();
        // (Its sides told by their distance: the tools are made.)
        assert!(!sides_untold(&chain, &edges, &faces, scale).unwrap());
        // The faces a little off the outline: no side of it is told.
        let off: Vec<Shape> = faces.iter().map(|f| f.translated(DVec3::Z * 3e-3).unwrap()).collect();
        assert!(sides_untold(&chain, &edges, &off, scale).unwrap());
        assert!(!sides_untold(&chain[..32], &edges[..32], &off, scale).unwrap());
    }

    /// A loft through a round's sections leaves them as they were: trunk-hanger "1.5"'s round fading to a point ends at
    /// a junction's section, which a two-section loft by it left at 6.3 um; the round's loft through it then ended there
    /// (cut into the part, it added 89 mm³).
    #[test]
    fn a_loft_leaves_its_sections_as_they_were() {
        let secs = Shape::from_brep_bytes(include_bytes!("../../../tests/data/trunk-hanger-fading-round-sections.brep")).unwrap().children();
        let starts: Vec<DVec3> = [
            [-32.781787, -7.158214, 2.5], [-32.384140, -6.901622, 3.033332], [-32.118753, -6.730374, 3.389275], [-31.454188, -6.301546, 4.280603],
            [-30.788262, -5.871839, 5.173759], [-30.121683, -5.441711, 6.067788], [-29.455318, -5.011721, 6.961531], [-28.789812, -4.582286, 7.854122],
            [-28.125501, -4.153621, 8.745110], [-27.462467, -3.725777, 9.634386], [-27.308470, -3.627043, 9.840930], [-27.156657, -3.529571, 10.044544],
        ]
        .iter()
        .map(|p| DVec3::from_array(*p) * 1e-3)
        .collect();
        assert_eq!((secs.len(), secs[0].shape_type()), (12, ShapeType::Vertex));
        let tolerance = |s: &[Shape]| s.iter().map(Shape::max_edge_tolerance).fold(0.0, f64::max);
        assert!(tolerance(&secs) <= 1e-7);
        let piece = k::loft_tool(&own_sections(&secs[10..]).unwrap(), false, &starts[10..], false).unwrap();
        assert!(piece.shape.volume().unwrap() > 0.0);
        let _ = k::loft_tool(&own_sections(&secs[1..]).unwrap(), false, &starts[1..], false);
        assert!(tolerance(&secs) <= 1e-7, "sections left at {} um", tolerance(&secs) * 1e6);
    }

    /// Free ends whose x differ only by rounding order by y (the same on every platform), not by the rounding.
    #[test]
    fn free_ends_equal_but_for_rounding_order_by_the_next_coordinate() {
        let (a, b) = (DVec3::new(0.005, 0.001, -0.044), DVec3::new(0.005 + 1e-17, -0.001, -0.044));
        assert!(grid_key(b) < grid_key(a));
        assert!(grid_key(DVec3::new(0.004, 0.0, 0.0)) < grid_key(DVec3::new(0.005, -1.0, 0.0)));
        assert_eq!(grid_key(a), grid_key(DVec3::new(0.005 - 1e-17, 0.001, -0.044)));
    }

    /// A point settling onto a support stops two steps after it stays put (not 20 projections each), and a point whose
    /// projection still moves takes all 20.
    #[test]
    fn a_settling_point_stops_two_steps_after_it_stays_put() {
        let mut n = 0;
        // Halfway to x = 1 each step: still (within 1e-13) after ~43 steps; capped at 20.
        let q = settle(DVec3::ZERO, 1e-13, |x| {
            n += 1;
            Ok(x + (DVec3::X - x) / 2.0)
        })
        .unwrap();
        assert_eq!(n, 20);
        assert!((q.x - (1.0 - 0.5f64.powi(20))).abs() < 1e-15, "{q}");
        // Onto the plane z = 0 at once: the first step moves, the next two stay.
        let mut n = 0;
        let q = settle(DVec3::new(1.0, 2.0, 3.0), 1e-13, |x| {
            n += 1;
            Ok(DVec3::new(x.x, x.y, 0.0))
        })
        .unwrap();
        assert_eq!((n, q), (3, DVec3::new(1.0, 2.0, 0.0)));
        // A step that stays put once and then moves on (a foot's uv seed) keeps going.
        let mut n = 0;
        settle(DVec3::ZERO, 1e-13, |x| {
            n += 1;
            Ok(if n == 2 { x } else { x + DVec3::X * 1e-3 })
        })
        .unwrap();
        assert_eq!(n, 20);
    }

    /// A concave round wider than the ledge it rests on (the scissor's Studio 9cbb0e Fillet 2, live's): its tool trimmed
    /// by the face the ledge drops off at, and not run on past its free ends: a wall x 0..3 to y 5 on a ledge to x 4 at
    /// y 2, 10 long, rounded 1.5 at the wall's foot (its ball's centre at x 4.5, past the ledge).
    #[test]
    fn a_concave_round_wider_than_its_ledge_is_trimmed_by_the_ledges_drop() {
        let p = |x: f64, y: f64| DVec3::new(x, y, 0.0);
        let outline = [p(0.0, 0.0), p(4.0, 0.0), p(4.0, 2.0), p(3.0, 2.0), p(3.0, 5.0), p(0.0, 5.0), p(0.0, 0.0)];
        let lines: Vec<Shape> = outline.windows(2).map(|w| k::make_line(w[0], w[1]).unwrap()).collect();
        let face = k::make_face_from_wire(&k::make_wire(&lines).unwrap(), true).unwrap();
        let body = k::extrude(&face, DVec3::Z * 10.0).unwrap().shape;
        let foot = (0..body.count(ShapeType::Edge))
            .find(|&i| body.sub_shape(ShapeType::Edge, i).unwrap().edge_info().is_ok_and(|f| [f.start, f.end].iter().all(|q| (q.x - 3.0).abs() < 1e-9 && (q.y - 2.0).abs() < 1e-9)))
            .unwrap();
        let chain = chain_ordered(&body, &[foot], true).unwrap();
        let scale = body.bounding_box(false).unwrap().diagonal();
        let (tools, ..) = with_concave_balls(|| ball_tools(&body, &chain, &body.edge_faces().unwrap(), &body.faces(), ([1.5; 2], Section::Circular, false, false), scale, None)).unwrap();
        let b = tools[0].bounding_box(false).unwrap();
        assert!(b.max.x < 4.0 + 1e-6 && b.min.z > -1e-6 && b.max.z < 10.0 + 1e-6, "{b:?}");
        // Between the ledge, the wall and the ball's arc, x 3..4.
        let n = 2000;
        let area: f64 = (0..n).map(|i| 3.0 + (i as f64 + 0.5) / n as f64).map(|x| 3.5 - (1.5f64.powi(2) - (x - 4.5).powi(2)).sqrt() - 2.0).sum::<f64>() / n as f64;
        let v = tools[0].volume().unwrap();
        assert!((v - area * 10.0).abs() < 1e-4, "{v} vs {}", area * 10.0);
    }

    #[test]
    fn a_solid_holds_the_same_points_asked_together_as_one_by_one() {
        let solid = k::make_box(&k::Plane::xy(), 10.0, 10.0, 10.0).unwrap();
        let points: Vec<DVec3> = [-2.0, -1e-4, 0.0, 5.0, 10.0, 10.0005, 11.0].iter().flat_map(|&x| [-2.0, 0.0, 5.0].map(|y| DVec3::new(x, y, 4.0))).collect();
        let held = holds_points(&solid, &points, 1e-3).unwrap();
        assert_eq!(held, points.iter().map(|q| holds_point(&solid, *q, 1e-3)).collect::<Vec<_>>());
        assert_eq!(held.iter().filter(|h| **h).count(), 10);
    }

    /// The overflow check's tools go to the section route once, for the same edges and radius only.
    #[test]
    fn a_loops_tools_are_handed_on_once() {
        let body = k::make_box(&k::Plane::xy(), 10.0, 20.0, 5.0).unwrap();
        let chain = chain_ordered(&body, &[0], true).unwrap();
        let (ef, faces) = (body.edge_faces().unwrap(), body.faces());
        let keep = || keep_loop_tools(&body, &chain, &ef, &faces, 1.0, Ok((vec![body.clone()], Vec::new(), Vec::new())));
        keep();
        assert!(kept_loop_tools(&body, &chain, 2.0).is_none() && kept_loop_tools(&body, &chain, 1.0).is_none());
        keep();
        assert!(kept_loop_tools(&body, &chain, 1.0).is_some_and(|t| t.is_ok_and(|(t, ..)| t.len() == 1)));
        assert!(kept_loop_tools(&body, &chain, 1.0).is_none());
    }

    /// The three edges of a box's corner rounded 5 (c2-curve-pattern-composite's Fillet 2, live's): each round ends on
    /// the plane through the corner's ball square to its edge, and the corner is that ball's eighth.
    #[test]
    fn three_rounds_at_a_box_corner_meet_in_a_sphere() {
        let body = k::make_box_corners(DVec3::ZERO, DVec3::new(40.0, 30.0, 20.0)).unwrap();
        let corner = DVec3::new(40.0, 30.0, 20.0);
        let at: Vec<usize> = (0..body.count(ShapeType::Edge))
            .filter(|&i| body.sub_shape(ShapeType::Edge, i).unwrap().edge_info().is_ok_and(|f| [f.start, f.end].iter().any(|q| (*q - corner).length() < 1e-9)))
            .collect();
        assert_eq!(at.len(), 3);
        let chain = chain_ordered(&body, &at, true).unwrap();
        let scale = body.bounding_box(false).unwrap().diagonal();
        let (tools, ..) = ball_tools(&body, &chain, &body.edge_faces().unwrap(), &body.faces(), ([5.0; 2], Section::Circular, false, false), scale, None).unwrap();
        let rims: Vec<Shape> = chain.iter().map(|c| c.shape.clone()).collect();
        let made = k::blend_direct(&body, &tools, &rims).unwrap().shape;
        assert!(made.is_valid());
        let r: f64 = 5.0;
        let pi = std::f64::consts::PI;
        let removed = (1.0 - pi / 4.0) * r * r * (40.0 + 30.0 + 20.0 - 3.0 * r) + r.powi(3) * (1.0 - pi / 6.0);
        let v = made.volume().unwrap();
        assert!((v - (24000.0 - removed)).abs() < 1e-6, "{v} vs {}", 24000.0 - removed);
        let faces = made.faces();
        assert_eq!(faces.len(), 10);
        let spheres: Vec<f64> = faces.iter().filter(|f| matches!(f.face_surface(), Ok(k::Surface::Sphere { .. }))).map(|f| f.area().unwrap()).collect();
        assert_eq!(spheres.len(), 1);
        assert!((spheres[0] - pi * r * r / 2.0).abs() < 1e-6, "{spheres:?}");
    }

    /// A round over a slanted end across an R20 turn between two planes (c2-curve-pattern-composite's Fillet 2): the
    /// turn's junction balls lie short of its vertices, and the loft between them ends on them without doubling back, so
    /// the direct build takes it.
    #[test]
    fn a_round_over_a_slanted_end_across_a_turn_builds_directly() {
        // The block's section in x = 0: y 0..40, z 0..30, its y = 0, z = 30 corner turned R20; 100 long.
        let p = |y: f64, z: f64| DVec3::new(0.0, y, z);
        let segs = [
            k::make_line(p(40.0, 0.0), p(40.0, 30.0)).unwrap(),
            k::make_line(p(40.0, 30.0), p(20.0, 30.0)).unwrap(),
            k::make_arc_3pts(p(20.0, 30.0), p(20.0 - 20.0 * std::f64::consts::FRAC_1_SQRT_2, 10.0 + 20.0 * std::f64::consts::FRAC_1_SQRT_2), p(0.0, 10.0)).unwrap(),
            k::make_line(p(0.0, 10.0), p(0.0, 0.0)).unwrap(),
            k::make_line(p(0.0, 0.0), p(40.0, 0.0)).unwrap(),
        ];
        let block = k::extrude(&k::make_face_from_wire(&k::make_wire(&segs).unwrap(), true).unwrap(), DVec3::X * 100.0).unwrap().shape;
        // Its end cut by a vertical plane at 25 deg: x = 80 - 0.47 y.
        let q = |x: f64, y: f64| DVec3::new(x, y, -10.0);
        let wedge = [q(80.0, 0.0), q(200.0, 0.0), q(200.0, 50.0), q(80.0 - 0.47 * 50.0, 50.0), q(80.0, 0.0)];
        let lines: Vec<Shape> = wedge.windows(2).map(|w| k::make_line(w[0], w[1]).unwrap()).collect();
        let cutter = k::extrude(&k::make_face_from_wire(&k::make_wire(&lines).unwrap(), true).unwrap(), DVec3::Z * 60.0).unwrap().shape;
        let body = k::cut(&block, &cutter).unwrap().shape;
        // The end face's top, turn and front edges.
        let at: Vec<usize> = (0..body.count(ShapeType::Edge))
            .filter(|&i| {
                body.sub_shape(ShapeType::Edge, i).unwrap().edge_info().is_ok_and(|f| {
                    let on_end = |v: DVec3| (v.x - (80.0 - 0.47 * v.y)).abs() < 1e-6;
                    on_end(f.start) && on_end(f.end) && f.start.z.max(f.end.z) > 1e-6 && f.start.y.min(f.end.y) < 40.0 - 1e-6
                })
            })
            .collect();
        assert_eq!(at.len(), 3);
        let chain = chain_ordered(&body, &at, true).unwrap();
        let scale = body.bounding_box(false).unwrap().diagonal();
        let (tools, ..) = ball_tools(&body, &chain, &body.edge_faces().unwrap(), &body.faces(), ([10.0; 2], Section::Circular, false, false), scale, None).unwrap();
        let rims: Vec<Shape> = chain.iter().map(|c| c.shape.clone()).collect();
        let made = k::blend_direct(&body, &tools, &rims).unwrap().shape;
        assert!(made.is_valid());
        assert!(made.volume().unwrap() < body.volume().unwrap());
        // (Doubling back, its edges strayed 4.4e-3 off the faces they lie on: 4.7e-5 of the part's size; 8.3e-4 now.)
        assert!(made.max_edge_tolerance() < scale * 2e-5, "{}", made.max_edge_tolerance());
    }

    /// Two walls' outlines picked whole (asm-scissor-lift's Fillet 13): the second outline's edges listed from a corner
    /// in its middle still run as one piece from its free end, each edge in its own direction.
    #[test]
    fn a_later_run_listed_from_its_middle_starts_at_its_free_end() {
        let p = DVec3::new;
        let a = [p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), p(1.0, 0.0, 1.0), p(1.0, 0.0, 0.0)];
        let b = [p(0.0, 5.0, 0.0), p(0.0, 5.0, 1.0), p(1.0, 5.0, 1.0), p(1.0, 5.0, 0.0)];
        let lines: Vec<Shape> = [a, b].iter().flat_map(|w| w.windows(2).map(|s| k::make_line(s[0], s[1]).unwrap()).collect::<Vec<_>>()).collect();
        let body = Shape::compound(&lines);
        let index = |s: DVec3, e: DVec3| {
            (0..body.count(ShapeType::Edge))
                .find(|&i| body.sub_shape(ShapeType::Edge, i).unwrap().edge_info().is_ok_and(|f| (f.start - s).length() < 1e-12 && (f.end - e).length() < 1e-12))
                .unwrap()
        };
        let (a0, a1, a2) = (index(a[0], a[1]), index(a[1], a[2]), index(a[2], a[3]));
        let (b0, b1, b2) = (index(b[0], b[1]), index(b[1], b[2]), index(b[2], b[3]));
        let out = chain(&body, &[a0, a1, a2, b1, b2, b0]).unwrap();
        assert_eq!(out.iter().map(|c| c.index).collect::<Vec<_>>(), [a0, a1, a2, b0, b1, b2]);
        assert!(out.iter().all(|c| c.forward));
        let gaps = out.windows(2).filter(|w| (w[0].end - w[1].start).length() > 1e-9).count();
        assert_eq!(gaps, 1, "the second outline split into runs");
    }

    /// rust-zero-solid-f197's Fillet 1 (mm): the second line, apart from the first, runs from its end nearer where the
    /// first started, against its own direction.
    #[test]
    fn a_later_run_starts_at_its_end_nearer_the_last_runs_start() {
        let p = DVec3::new;
        let lines = [k::make_line(p(59.0, 39.0, -1.0), p(1.0, 39.0, -1.0)).unwrap(), k::make_line(p(59.0, 1.0, -20.0), p(59.0, 1.0, -1.0)).unwrap()];
        let body = Shape::compound(&lines);
        let first = (0..2).find(|&i| (body.sub_shape(ShapeType::Edge, i).unwrap().edge_info().unwrap().start - p(59.0, 39.0, -1.0)).length() < 1e-9).unwrap();
        let out = chain(&body, &[first, 1 - first]).unwrap();
        assert!(!out[1].forward);
        assert!((out[1].start - p(59.0, 1.0, -1.0)).length() < 1e-9);
    }

    /// An asymmetric round's ball between a box's top and side (mm): its centre 2 below the top and 0.5 in from the side,
    /// each contact that centre's foot, and its section's arc inside the corner, tangent to both faces.
    #[test]
    fn an_asymmetric_ball_sits_each_radius_off_its_face() {
        let sup = [Support::Plane { o: DVec3::ZERO, n: -DVec3::Z }, Support::Plane { o: DVec3::ZERO, n: -DVec3::X }];
        let (c, [t0, t1]) = rolling_ball(DVec3::new(0.0, 3.0, 0.0), DVec3::Y, &sup, [2.0, 0.5], DVec3::new(-1.0, 3.0, -1.0)).unwrap();
        assert!((c - DVec3::new(-0.5, 3.0, -2.0)).length() < 1e-12, "{c:?}");
        assert!((t0 - DVec3::new(-0.5, 3.0, 0.0)).length() < 1e-12 && (t1 - DVec3::new(0.0, 3.0, -2.0)).length() < 1e-12, "{t0:?} {t1:?}");
        let (wire, _) = ball_section(c, [t0, t1], &sup, [2.0, 0.5], Section::Circular).unwrap();
        let arc = wire.edges().into_iter().find(|e| e.edge_info().is_ok_and(|i| !matches!(i.curve, k::Curve::Line { .. }))).expect("the arc");
        let info = arc.edge_info().unwrap();
        for i in 1..10 {
            let q = arc.point_at(info.first_param + (info.last_param - info.first_param) * i as f64 / 10.0).unwrap();
            assert!(q.x < 0.0 && q.x > -0.5 && q.z < 0.0 && q.z > -2.0 && (q.y - 3.0).abs() < 1e-12, "off the corner: {q:?}");
        }
        for (t, across) in [(info.first_param, DVec3::Z), (info.last_param, DVec3::X)] {
            assert!(arc.tangent_at(t).unwrap().normalize().dot(across).abs() < 1e-9, "not tangent to its face");
        }
    }

    /// An asymmetric round's first radius is its setback on the face the edge has on its left as it runs, whichever way the
    /// chain runs along it and in whichever order its faces come: the ball sits that far off the other face.
    #[test]
    fn an_asymmetric_rounds_first_face_doesnt_turn_with_the_chain() {
        let body = k::make_box(&k::Plane::new(DVec3::ZERO, DVec3::Z, DVec3::X), 4.0, 3.0, 2.0).unwrap();
        let (faces, ef) = (body.faces(), body.edge_faces().unwrap());
        for (e, fs) in ef.iter().enumerate() {
            let shape = body.sub_shape(ShapeType::Edge, e).unwrap();
            let info = shape.edge_info().unwrap();
            let middle = (info.start + info.end) / 2.0;
            let along = shape.tangent_at((info.first_param + info.last_param) / 2.0).unwrap().normalize();
            let fs = [fs[0] as usize, fs[1] as usize];
            for (forward, fs) in [(true, fs), (false, fs), (true, [fs[1], fs[0]]), (false, [fs[1], fs[0]])] {
                let (start, end) = if forward { (info.start, info.end) } else { (info.end, info.start) };
                let c = ChainEdge { index: e, shape: shape.clone(), start, end, length: info.length, forward };
                let edge = ball_edge(&c, fs, [&faces[fs[0]], &faces[fs[1]]], 5.4).unwrap();
                let (_, touch) = rolling_ball(middle, along, &edge.sup, edge.radii([0.6, 0.2]), middle + edge.inward * 0.6).unwrap();
                for k in 0..2 {
                    let left = faces[fs[k]].normal_at_point(middle).unwrap().normalize().cross(along);
                    let want = if (touch[k] - middle).dot(left) > 0.0 { 0.6 } else { 0.2 };
                    assert!(((touch[k] - middle).length() - want).abs() < 1e-9, "edge {e} forward {forward}: {} on a face it has on its {}", (touch[k] - middle).length(), if want == 0.6 { "left" } else { "right" });
                }
            }
        }
    }

    /// Live c2-hunting-knife's Fillet 3 (mm): the 0.5 ball between the bottom plane and the R3 cove, and its contacts'
    /// ellipses: Kj1B on the plane 3.502620 x 3.5, KjtB on the cove 3.003056 x 3 (and the top's Jj1 3.513369, Jjt
    /// 3.015587).
    #[test]
    fn a_rolling_ball_between_a_plane_and_a_cylinder_touches_both_along_live_ellipses() {
        let axis = DVec3::new(4.768546, -4.899886, 0.0);
        let cove = Support::Cylinder { o: axis, a: DVec3::Z, r: 3.0, s: 1.0 };
        for (point, outward, majors) in [
            (DVec3::new(2.828121, -2.0, -10.390551), DVec3::new(0.038671, 0.0, -0.999252), (3.502620, 3.003056)),
            (DVec3::new(2.852363, -2.0, 5.250451), DVec3::new(0.087156, 0.0, 0.996195), (3.513369, 3.015587)),
        ] {
            let n = -outward.normalize();
            let plane = Support::Plane { o: point, n };
            let sup = [plane, cove.clone()];
            // Across the edge (the plane's line on the cove) halfway along it.
            let round = axis + DVec3::new(-0.4, 2.973, 0.0).normalize() * 3.0;
            let on_edge = round.with_z(point.z - n.x * (round.x - point.x) / n.z);
            let tangent = DVec3::Z.cross(on_edge - axis).normalize();
            let (c, [t0, t1]) = rolling_ball(on_edge, tangent, &sup, [0.5; 2], on_edge + (n + (on_edge - axis).with_z(0.0).normalize()) * 0.3).unwrap();
            assert!(((c - point).dot(n) - 0.5).abs() < 1e-9, "the ball's centre is off the plane by {}", (c - point).dot(n));
            assert!(((c - axis).with_z(0.0).length() - 3.5).abs() < 1e-9);
            let conics = plane_cylinder_contacts(&sup, [0.5; 2]);
            assert_eq!(conics.len(), 2);
            assert!((conics[0].major - majors.0).abs() < 2e-6 && (conics[0].minor - 3.5).abs() < 1e-9, "{:?}", conics[0]);
            assert!((conics[1].major - majors.1).abs() < 2e-6 && (conics[1].minor - 3.0).abs() < 1e-9, "{:?}", conics[1]);
            for (t, e) in [(t0, &conics[0]), (t1, &conics[1])] {
                let v = t - e.centre;
                let (x, y) = (v.dot(e.major_dir), v.dot(e.normal.cross(e.major_dir)));
                assert!(v.dot(e.normal).abs() < 1e-9 && ((x / e.major).powi(2) + (y / e.minor).powi(2) - 1.0).abs() < 1e-9, "a contact off its ellipse: {t:?}");
            }
        }
    }

    /// A step off an edge within its face's tolerance lands on the face on both sides (the scissor's Studio 9cbb0e
    /// Fillet 23, a 2 mm edge's 2 µm step): a longer one finds the side the face lies on.
    #[test]
    fn a_face_side_is_found_past_the_face_tolerance() {
        let cube = k::make_box_corners(DVec3::ZERO, DVec3::splat(0.01)).unwrap();
        let top = cube.sub_shapes(ShapeType::Face).into_iter().find(|f| f.normal_at_point(DVec3::splat(0.005).with_z(0.01)).is_ok_and(|n| n.z > 0.99) && f.centroid().is_ok_and(|c| c.z > 0.0099)).unwrap();
        let tol = top.max_edge_tolerance();
        let (p, tangent) = (DVec3::new(0.005, 0.0, 0.01), DVec3::X);
        for step in [tol * 0.1, tol, 1e-5] {
            let (dir, _) = into_face(&top, p, tangent, step).unwrap().unwrap_or_else(|| panic!("no side at a {step} step"));
            assert!(dir.y > 0.99, "{dir} at a {step} step");
        }
    }

    /// Two rounds of a rim meeting where their sides run on into each other tangent across a seam (a flat lofted tube's
    /// two halves under its flat end, c2-surf-workshop-pipe's Fillet 2): the ball there lies square to the rim at the
    /// vertex (its side's foot found by Newton's method from the half's far end: 4.5 mm off across the pipe, the round's
    /// tools skewed and not built).
    #[test]
    fn the_ball_where_a_rim_crosses_a_tangent_seam_is_square_to_the_rim() {
        // (Each section a flat ellipse in two halves, split at the middles of its long sides.)
        let halves = |c: DVec3, a: f64, b: f64| {
            let half = |t0: f64| {
                let ts: Vec<f64> = (0..=16).map(|i| t0 + std::f64::consts::PI * i as f64 / 16.0).collect();
                let pts: Vec<DVec3> = ts.iter().map(|t| c + DVec3::new(b * t.cos(), a * t.sin(), 0.0)).collect();
                let tangents: Vec<DVec3> = ts.iter().map(|t| DVec3::new(-b * t.sin(), a * t.cos(), 0.0) * (std::f64::consts::PI / 16.0)).collect();
                k::make_interpolated_spline(&pts, &tangents, false).unwrap()
            };
            k::make_wire(&[half(0.0), half(std::f64::consts::PI)]).unwrap()
        };
        let body = k::loft(&[halves(DVec3::ZERO, 6.0, 1.5), halves(DVec3::new(3.0, 0.0, 20.0), 5.0, 1.1)], &k::LoftOptions { solid: true, ..Default::default() }).unwrap().shape;
        let (faces, ef) = (body.faces(), body.edge_faces().unwrap());
        let scale = body.bounding_box(false).unwrap().diagonal();
        let top = faces.iter().position(|f| matches!(f.face_surface(), Ok(k::Surface::Plane(_))) && f.vertices().iter().all(|v| (v.vertex_point().unwrap().z - 20.0).abs() < 1e-9)).unwrap();
        let rim: Vec<usize> = (0..ef.len()).filter(|&e| ef[e].contains(&(top as u32))).collect();
        assert_eq!(rim.len(), 2);
        let ball = |e: usize| {
            let shape = body.sub_shape(ShapeType::Edge, e).unwrap();
            let info = shape.edge_info().unwrap();
            let c = ChainEdge { index: e, shape, start: info.start, end: info.end, length: info.length, forward: true };
            let fs = [ef[e][0] as usize, ef[e][1] as usize];
            ball_edge(&c, fs, [&faces[fs[0]], &faces[fs[1]]], scale).unwrap()
        };
        let (a, b) = (ball(rim[0]), ball(rim[1]));
        assert_eq!(a.sup.iter().chain(&b.sup).filter(|s| matches!(s, Support::Nurbs { .. })).count(), 2, "the tube's halves B-splines");
        let q = DVec3::new(4.1, 0.0, 20.0);
        let (c, _) = tangency_ball(&body, &ef, [&a, &b], q, [0.4; 2], scale).unwrap().expect("the seam's ball");
        assert!(c.y.abs() < 1e-9 && (c.z - 19.6).abs() < 1e-9 && c.x < 4.1, "{c}");
    }

    /// A blend's Boolean that hands back only a piece of a tool, or takes more than the tool, isn't the part's blend.
    #[test]
    fn a_blends_boolean_keeps_the_part() {
        let block = |lo: DVec3, hi: DVec3| k::make_box_corners(lo, hi).unwrap();
        let part = block(DVec3::ZERO, DVec3::splat(20.0));
        let tool = NamedShape::new(block(DVec3::new(15.0, 5.0, 15.0), DVec3::new(25.0, 15.0, 22.0)), Vec::new());
        let done = |op| k::boolean(op, std::slice::from_ref(&part), std::slice::from_ref(&tool.shape), &k::BooleanOptions::default()).unwrap().shape;
        let kept = |after: &Shape, op| within_tools(&part, after, op, std::slice::from_ref(&tool));
        assert!(kept(&done(k::BooleanOp::Fuse), k::BooleanOp::Fuse), "the part and its tool");
        assert!(kept(&done(k::BooleanOp::Cut), k::BooleanOp::Cut), "the part less its tool");
        assert!(!kept(&tool.shape, k::BooleanOp::Fuse), "the tool alone");
        assert!(!kept(&tool.shape, k::BooleanOp::Cut), "a cut leaving the tool");
        assert!(!kept(&block(DVec3::ZERO, DVec3::new(20.0, 20.0, 30.0)), k::BooleanOp::Fuse), "more than the tool added");
        assert!(!kept(&done(k::BooleanOp::Fuse), k::BooleanOp::Cut), "a cut adding");
        // (A free-form wall: the faces beside the tool alone may go.)
        let rim = k::Segment2d::Ellipse { center: glam::DVec2::ZERO, major_radius: 20.0, minor_radius: 10.0, rotation: 0.0 };
        let part = k::extrude(&k::make_face_2d(&k::Plane::xy(), &[rim], &[]).unwrap(), DVec3::Z * 20.0).unwrap().shape;
        let foot = block(DVec3::new(-30.0, -30.0, -5.0), DVec3::new(30.0, 30.0, 0.0));
        let part = k::boolean(k::BooleanOp::Fuse, std::slice::from_ref(&part), std::slice::from_ref(&foot), &k::BooleanOptions::default()).unwrap().shape;
        let tool = block(DVec3::new(15.0, -2.0, 15.0), DVec3::new(25.0, 2.0, 22.0));
        let cut = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&part), std::slice::from_ref(&tool), &k::BooleanOptions::default()).unwrap().shape;
        let near = |after: &Shape| only_near_faces_gone(&part, &changed_faces(&part, after)[0], &[&tool]);
        assert!(near(&cut), "the wall and the top cut");
        assert!(!near(&foot), "the foot alone");
        let tool = NamedShape::new(tool, Vec::new());
        assert!(!within_tools(&part, &foot, k::BooleanOp::Cut, std::slice::from_ref(&tool)), "a cut leaving the foot");
    }

    /// A free-form top pressed in between its walls, box and outline as they were: a changed face, and no cut of a corner.
    #[test]
    fn a_wall_dented_inside_its_outline_is_a_changed_face() {
        let block = |lo: DVec3, hi: DVec3| k::make_box_corners(lo, hi).unwrap();
        let cut = |a: &Shape, b: &Shape| k::boolean(k::BooleanOp::Cut, std::slice::from_ref(a), std::slice::from_ref(b), &k::BooleanOptions::default()).unwrap().shape;
        // Knots 5 apart from -5 to 25: the middle pole moves the top inside the block's 20 by 20 alone.
        let block_under = |middle: f64| {
            let knots: Vec<f64> = [-5.0; 3].into_iter().chain((-1..=5).map(|i| f64::from(i) * 5.0)).chain([25.0; 3]).collect();
            let along = |i: usize| knots[i + 1..i + 4].iter().sum::<f64>() / 3.0;
            let height = |i: usize, j: usize| match (i, j) {
                (2, 2) => 22.0,
                (4, 4) => middle,
                (6, 6) => 18.0,
                _ => 20.0,
            };
            let poles = (0..81).map(|n| (n / 9, n % 9)).map(|(i, j)| DVec3::new(along(i), along(j), height(i, j))).collect();
            let top = k::BSplineSurfaceData { poles, nu: 9, nv: 9, weights: None, u_knots: knots.clone(), v_knots: knots.clone(), u_degree: 3, v_degree: 3, u_periodic: false, v_periodic: false };
            let above = k::extrude(&k::make_bspline_surface(&top, &[], false).unwrap(), DVec3::Z * 30.0).unwrap().shape;
            cut(&block(DVec3::ZERO, DVec3::new(20.0, 20.0, 30.0)), &above)
        };
        let part = block_under(20.0);
        let tool = NamedShape::new(block(DVec3::splat(-1.0), DVec3::splat(2.0)), Vec::new());
        let looks = |s: &Shape| {
            let top = s.faces().into_iter().find(|f| !super::plain_face(f)).unwrap();
            let b = top.bounding_box(false).unwrap();
            (b.min, b.max, top.edges().iter().map(|e| e.length().unwrap()).sum::<f64>())
        };
        for (middle, right) in [(20.0, true), (19.99, false), (19.0, false), (21.0, false)] {
            let after = cut(&block_under(middle), &tool.shape);
            let (was, is) = (looks(&part), looks(&after));
            assert!((was.0 - is.0).length() + (was.1 - is.1).length() + (was.2 - is.2).abs() < 1e-6, "{middle}: the top's box and outline stay, {was:?} {is:?}");
            let [gone, made] = changed_faces(&part, &after);
            assert_eq!(gone.iter().chain(&made).all(super::plain_face), right, "{middle}: {} faces gone, {} made", gone.len(), made.len());
            if (middle - 20.0_f64).abs() >= 1.0 {
                assert!(!within_tools(&part, &after, k::BooleanOp::Cut, std::slice::from_ref(&tool)), "{middle}: a cut of the corner that moves the top too");
            }
        }
        assert!(within_tools(&part, &cut(&part, &tool.shape), k::BooleanOp::Cut, std::slice::from_ref(&tool)), "the corner cut alone");
    }

    #[test]
    fn a_wall_joined_out_of_pieces_is_no_changed_face() {
        let rim = k::Segment2d::Ellipse { center: glam::DVec2::ZERO, major_radius: 20.0, minor_radius: 10.0, rotation: 0.0 };
        let wall = |z: f64| k::extrude(&k::make_face_2d(&k::Plane::xy(), std::slice::from_ref(&rim), &[]).unwrap(), DVec3::Z * z).unwrap().shape;
        let halfway = wall(10.0).edges().into_iter().filter(|e| e.bounding_box(true).unwrap().min.z > 9.0).collect::<Vec<_>>();
        let joined = wall(20.0);
        let pieces = k::imprint(&joined, &halfway).unwrap().shape;
        assert!(joined.faces().len() < pieces.faces().len(), "{} faces of {}", joined.faces().len(), pieces.faces().len());
        let changed = |after: &Shape| changed_faces(&pieces, after).map(|f| f.len());
        assert_eq!(changed(&joined), [0, 0], "the wall in one piece");
        // A hole through the wall leaves its box as it was, not its outline.
        let bar = k::make_box_corners(DVec3::new(-30.0, -2.0, 8.0), DVec3::new(30.0, 2.0, 12.0)).unwrap();
        let cut = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&joined), &[bar], &k::BooleanOptions::default()).unwrap().shape;
        let [gone, made] = changed(&cut);
        assert!(gone > 0 && made > 4, "{gone} gone, {made} made");
    }

    /// Two rounds at a post's foot that meet round its corner: neither is cut off at the other's wall, behind whose plane
    /// its own edge lies (c2-impeller-loft's Fillet Ansaugflansch zum Gehaeuse lost 70 mm³).
    #[test]
    fn a_foots_round_is_not_cut_at_the_next_side_round_the_corner() {
        let at = |x: f64, y: f64, z: f64| k::Plane::new(DVec3::new(x, y, z), DVec3::Z, DVec3::X);
        let (plate, post) = (k::make_box(&at(0.0, 0.0, 0.0), 100.0, 100.0, 10.0).unwrap(), k::make_box(&at(40.0, 40.0, 10.0), 20.0, 20.0, 20.0).unwrap());
        let body = k::fuse(&plate, &post).unwrap().shape;
        let foot = |mid: DVec3| body.edges().iter().position(|e| e.edge_info().is_ok_and(|i| ((i.start + i.end) / 2.0 - mid).length() < 1e-6)).unwrap();
        let picked = [foot(DVec3::new(50.0, 40.0, 10.0)), foot(DVec3::new(40.0, 50.0, 10.0))];
        let (ef, faces) = (body.edge_faces().unwrap(), body.faces());
        let chain = chain_ordered(&body, &picked, true).unwrap();
        let (tools, ..) = with_concave_balls(|| ball_tools(&body, &chain, &ef, &faces, ([3.0; 2], Section::Circular, false, false), 180.0, None)).unwrap();
        let along = 9.0 * (1.0 - std::f64::consts::FRAC_PI_4) * 20.0;
        for t in &tools {
            assert!(t.volume().unwrap() > along * (1.0 - 1e-6), "{} of {along} mm³", t.volume().unwrap());
        }
    }
}
