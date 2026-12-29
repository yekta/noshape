//! Sweep, Loft, Thicken, Enclose, Rib and the FeatureScript primitives
//! (Cube, Sphere).
//!
//! Thin sweeps sweep the offset wall regions of `thin`; thin lofts loft the
//! wire profiles into a surface and thicken it. Unsupported options return a
//! clear error (see each evaluator): loft guides and path.

use super::helpers_a::*;
use crate::display::BodyKind;
use crate::naming::Name;
use crate::params::{ParamValue, ParamValues};
use crate::reference::{BodyId, Reference, Role, Source};
use crate::regen::eval::{EvalCtx, FResult, NamedShape, Profile, err, kernel_plane, sweep_names};
use glam::{DQuat, DVec2, DVec3};
use noshape_kernel as k;
use noshape_kernel::{Shape, ShapeType};
use std::collections::BTreeMap;

// ------------------------------------------------------------------ sweep

/// Onshape's SWEEP_FAILED.
const SWEEP_FAILED: &str = "Could not create valid swept body, check input.";

/// Onshape's message for a circle swept round a bend tighter than itself
/// (live "kern (10-23 18:40)"): it depends on where the circle's start (its
/// x direction) points. In the bend's plane: SWEEP_FAILED (G1: Ø6 on Front,
/// R2 bend on Top); across it: "Result of sweep intersects itself" (Sw2: Ø10
/// on Right, R4 bend on Front); turning the circle's start 90° swaps them.
fn tight_bend_message(profile: &Shape, path: &Shape) -> &'static str {
    const SELF_INTERSECTS: &str = "Result of sweep intersects itself, adjust path or profile selections.";
    let circle = match profile.edges().as_slice() {
        [e] => match e.edge_curve() {
            Ok(k::Curve::Circle { x_dir, radius, .. }) => Some((x_dir.normalize(), radius)),
            _ => None,
        },
        _ => None,
    };
    let Some((x_dir, r)) = circle else { return SWEEP_FAILED };
    let across = path.edges().iter().any(|e| match e.edge_curve() {
        Ok(k::Curve::Circle { axis, radius, .. }) => radius < r && x_dir.dot(axis.normalize()).abs() > 0.5,
        _ => false,
    });
    if across { SELF_INTERSECTS } else { SWEEP_FAILED }
}

/// `along_its_plane` read at an end of the path on the profile, where it comes nearest: a vertex's distance, not a
/// whole helix's (qa c2-loft-guide-curves-helix-sweep Sweep 1 80 ms, 878 ms with the edges' extrema). None when no end
/// is on the profile.
fn along_its_plane_at_an_end(profile: &Shape, normal: DVec3, path: &Shape) -> Option<bool> {
    for e in path.edges() {
        let Ok(i) = e.edge_info() else { continue };
        for t in [i.first_param, i.last_param] {
            let Ok(v) = e.point_at(t).and_then(k::make_vertex) else { continue };
            if k::distance(profile, &v).is_ok_and(|d| d.distance < 1e-7) {
                return Some(e.tangent_at(t).is_ok_and(|t| t.normalize_or_zero().dot(normal.normalize_or_zero()).abs() < 1e-6));
            }
        }
    }
    None
}

/// Whether a line of the path runs in the profile's plane.
fn slides_in_its_plane(normal: DVec3, path: &Shape) -> bool {
    path.edges().iter().any(|e| e.edge_info().is_ok_and(|i| matches!(i.curve, k::Curve::Line { .. }) && (i.end - i.start).normalize_or_zero().dot(normal.normalize_or_zero()).abs() < 1e-6))
}

/// Whether the path runs along the profile's plane where it comes nearest the profile (its tangent there square to
/// the profile's normal): live's sweep then meets itself.
pub fn along_its_plane(profile: &Shape, normal: DVec3, path: &Shape) -> bool {
    let near = path.edges().into_iter().filter_map(|e| Some((k::distance(profile, &e).ok()?, e))).min_by(|x, y| x.0.distance.total_cmp(&y.0.distance));
    let Some((d, e)) = near else { return false };
    let Ok(i) = e.edge_info() else { return false };
    let at = |k: usize| i.first_param + (i.last_param - i.first_param) * k as f64 / 32.0;
    let gap = |t: f64| e.point_at(t).map_or(f64::INFINITY, |q| q.distance(d.point_b));
    let Some(t) = (0..=32).map(at).min_by(|x, y| gap(*x).total_cmp(&gap(*y))) else { return false };
    e.tangent_at(t).is_ok_and(|t| t.normalize_or_zero().dot(normal.normalize_or_zero()).abs() < 1e-6)
}

/// Whether a sweep that counts as running into itself only touches itself: the profile a micrometre smaller all round
/// (about its middle) sweeps clear. A disc as wide as the slot it goes round: its two runs touch along the slot's middle.
pub fn only_touches_itself(profile: &Shape, sweep: impl FnOnce(&Shape) -> k::Result<k::OpResult>) -> bool {
    let smaller = || {
        let b = profile.bounding_box(true)?;
        let half = (b.max - b.min).max_element() / 2.0;
        profile.transformed(&k::Transform::Scale { center: b.center(), factor: 1.0 - 1e-6 / half.max(1e-5) })
    };
    smaller().and_then(|s| sweep(&s)).is_ok_and(|r| r.shape.count(ShapeType::Solid) > 0 && r.shape.is_valid() && !r.shape.self_intersects())
}

/// (Point, unit tangent) at `n + 1` even parameters along an edge.
fn edge_samples(e: &Shape, n: usize) -> Option<Vec<(DVec3, DVec3)>> {
    let i = e.edge_info().ok()?;
    (0..=n)
        .map(|k| {
            let t = i.first_param + (i.last_param - i.first_param) * k as f64 / n as f64;
            Some((e.point_at(t).ok()?, e.tangent_at(t).ok()?.normalize_or_zero()))
        })
        .collect()
}

/// (Point, unit tangent, arc length from the path's start) along a smooth path, dense enough for its turns and for a
/// profile of `size`; `None` where its edges don't make one chain or meet at a corner.
fn path_samples(path: &Shape, size: f64) -> Option<Vec<(DVec3, DVec3, f64)>> {
    let turning = |s: &[(DVec3, DVec3)]| s.windows(2).map(|w| w[0].1.angle_between(w[1].1)).sum::<f64>();
    // The path's edges end to end, each sampled the way the path runs (in the edges' own order, samples of edges
    // apart came next to each other: cf-snap-hook's Sweep 1 read a 117 mm step and checked a clear sweep, 77 ms).
    let chain = path_in_order(path)?;
    let mut path_pts: Vec<(DVec3, DVec3, f64)> = Vec::new();
    let mut arc = 0.0;
    for (e, reversed) in &chain {
        let coarse = edge_samples(e, 64)?;
        // (Steps no longer than a quarter of the profile's size: that 0.001 in wire's steps were its radius.)
        let length: f64 = coarse.windows(2).map(|w| w[0].0.distance(w[1].0)).sum();
        let n = ((turning(&coarse) / 0.05).ceil() as usize + 64).max((length / (0.25 * size).max(1e-12)).ceil() as usize).min(20_000);
        let mut s = edge_samples(e, n)?;
        if *reversed {
            s.reverse();
            s.iter_mut().for_each(|x| x.1 = -x.1);
        }
        // A corner between edges (not tangent): a bend as tight as can be.
        if let (Some(last), Some(first)) = (path_pts.last(), s.first())
            && last.1.angle_between(first.1) > 1e-3
        {
            return None;
        }
        for (k, (p, t)) in s.iter().enumerate() {
            if k > 0 || !path_pts.is_empty() {
                arc += p.distance(path_pts.last().map_or(*p, |l| l.0));
            }
            if k == 0 && !path_pts.is_empty() {
                continue;
            }
            path_pts.push((*p, *t, arc));
        }
    }
    Some(path_pts)
}

/// Whether a profile scaled along the way (to `scale` at the path's end) and swept square to the path folds back on
/// itself round a bend: a point of it that reaches further towards the bend's centre than the bend's radius runs
/// backwards there. OCCT's self-intersection check misses it (a Ø6 circle round an R2 bend at scale 0.9).
fn scaled_sweep_folds(profile: &Shape, path: &Shape, scale: f64) -> bool {
    let Some(edges) = profile.edges().iter().map(|e| edge_samples(e, 32)).collect::<Option<Vec<_>>>() else { return false };
    let pts: Vec<DVec3> = edges.into_iter().flatten().map(|(p, _)| p).collect();
    let centre = pts.iter().copied().sum::<DVec3>() / pts.len().max(1) as f64;
    let size = pts.iter().map(|p| p.distance(centre)).fold(0.0, f64::max);
    let Some(mut path_pts) = path_samples(path, size) else { return false };
    let Some(total) = path_pts.last().map(|l| l.2).filter(|t| *t > 0.0) else { return false };
    let square = |at: &(DVec3, DVec3, f64)| pts.iter().all(|p| (*p - at.0).dot(at.1).abs() <= 1e-3 * size);
    if !square(&path_pts[0]) {
        path_pts = path_pts.into_iter().rev().map(|(p, t, s)| (p, -t, total - s)).collect();
        if !square(&path_pts[0]) {
            return false;
        }
    }
    let mut arms: Vec<DVec3> = pts.iter().map(|p| *p - path_pts[0].0).collect();
    path_pts.windows(2).any(|w| {
        let turn = DQuat::from_rotation_arc(w[0].1, w[1].1);
        let step = w[0].0.distance(w[1].0);
        let to_centre = w[1].1 - w[0].1;
        let at = 1.0 + (scale - 1.0) * w[0].2 / total;
        let folds = arms.iter().any(|a| at * a.dot(to_centre) > 1.01 * step);
        arms.iter_mut().for_each(|a| *a = turn * *a);
        folds
    })
}

/// Whether sweeping `profile` (scaled up to `scale` along the way) along `path` could make a solid that meets itself,
/// on samples: only if the path bends tighter than the profile reaches from it, or comes back within twice that reach
/// of itself further along. When neither, OCCT's self-intersection check (seconds on a helix of many turns:
/// c2-helical-sweep's 8 turns 6.9 s, live's whole sweep 28 ms) can't find anything and is skipped.
pub fn may_self_intersect(profile: &Shape, path: &Shape, tool: &Shape, scale: f64) -> bool {
    let Some(fine) = profile.edges().iter().map(|e| edge_samples(e, 32)).collect::<Option<Vec<_>>>() else { return true };
    // (Every other sample; the most a point between two of them can be beyond them: twice the farthest the sample
    // between lies off the middle of their chord. The chord itself read a 0.001 in wire's reach as 1.4 times its
    // radius: c2-loft-guide-curves-driven-pattern's Sweep 1 ran OCCT's check, 1.2 s.)
    let gap = fine.iter().flat_map(|s| s.windows(3).step_by(2).map(|w| 2.0 * w[1].0.distance((w[0].0 + w[2].0) / 2.0))).fold(0.0, f64::max);
    let edge_pts: Vec<Vec<DVec3>> = fine.into_iter().map(|s| s.into_iter().step_by(2).map(|(p, _)| p).collect()).collect();
    let pts: Vec<DVec3> = edge_pts.iter().flatten().copied().collect();
    let centre = pts.iter().copied().sum::<DVec3>() / pts.len().max(1) as f64;
    let size = pts.iter().map(|p| p.distance(centre)).fold(0.0, f64::max);
    let Some(path_pts) = path_samples(path, size) else { return true };
    if path_pts.len() < 2 || pts.is_empty() {
        return true;
    }
    let step = path_pts.windows(2).map(|w| w[0].0.distance(w[1].0)).fold(0.0, f64::max);
    let reach = scale.max(1.0) * (pts.iter().map(|p| path_pts.iter().map(|q| p.distance(q.0)).fold(f64::INFINITY, f64::min)).fold(0.0, f64::max) + gap) + step;
    // The tightest bend: chord over turning angle between neighbouring samples.
    let tightest = path_pts.windows(2).filter_map(|w| {
        let a = w[0].1.angle_between(w[1].1);
        (a > 1e-12).then(|| w[0].0.distance(w[1].0) / a)
    }).fold(f64::INFINITY, f64::min);
    let normal = profile.find_plane(1e-7).ok().flatten().map(|p| p.unit_normal());
    // (A path of one helix edge: its axis and centre as the kernel fits them, at its arcs' ends.)
    let fit = match path.edges().as_slice() {
        [e] => e.helix_fit().ok().flatten(),
        _ => None,
    };
    if normal.and_then(|n| helical_sweep_clear(&edge_pts, n, &path_pts, fit, tool)).is_some() {
        return false;
    }
    if reach.is_nan() || reach >= 0.9 * tightest {
        return true;
    }
    // Two places further apart along the path than the profile's own neighbourhood, nearer than twice its reach.
    let near = 2.0 * reach + step;
    let cell = near.max(1e-12);
    let key = |p: DVec3| ((p.x / cell).floor() as i64, (p.y / cell).floor() as i64, (p.z / cell).floor() as i64);
    let mut grid: std::collections::HashMap<(i64, i64, i64), Vec<usize>> = std::collections::HashMap::new();
    for (i, (p, _, _)) in path_pts.iter().enumerate() {
        grid.entry(key(*p)).or_default().push(i);
    }
    // Along a closed path the way round is the shorter one (its start is its end).
    let total = path_pts.last().map_or(0.0, |l| l.2);
    let closed = path_pts.len() > 2 && path_pts[0].0.distance(path_pts[path_pts.len() - 1].0) <= step;
    if closed && path_pts[0].1.angle_between(path_pts[path_pts.len() - 1].1) > 1e-3 {
        return true;
    }
    let apart = |a: f64, b: f64| if closed { (a - b).abs().min(total - (a - b).abs()) } else { (a - b).abs() };
    for (p, _, s) in &path_pts {
        let (x, y, z) = key(*p);
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    let Some(cands) = grid.get(&(x + dx, y + dy, z + dz)) else { continue };
                    if cands.iter().any(|&j| apart(path_pts[j].2, *s) > 2.0 * near && path_pts[j].0.distance(*p) < near) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

/// A path's edges end to end from its start, each with whether it runs against its own direction; `None` where they
/// don't make one chain.
fn path_in_order(path: &Shape) -> Option<Vec<(Shape, bool)>> {
    let mut left: Vec<(Shape, DVec3, DVec3)> = path.edges().into_iter().map(|e| e.endpoints().ok().map(|(a, b)| (e, a, b))).collect::<Option<_>>()?;
    let scale = left.iter().map(|e| e.1.length().max(e.2.length())).fold(1.0, f64::max);
    let near = |p: DVec3, q: DVec3| p.distance(q) <= 1e-7 * scale;
    // An open path starts at an end no other edge reaches.
    let lone = |p: DVec3| left.iter().filter(|e| near(e.1, p) || near(e.2, p)).count() == 1;
    let first = left.iter().position(|e| lone(e.1)).map(|i| (i, false)).or_else(|| left.iter().position(|e| lone(e.2)).map(|i| (i, true))).unwrap_or((0, false));
    let (e, a, b) = left.swap_remove(first.0);
    let mut tail = if first.1 { a } else { b };
    let mut chain = vec![(e, first.1)];
    while !left.is_empty() {
        let i = left.iter().position(|e| near(e.1, tail) || near(e.2, tail))?;
        let (e, a, b) = left.swap_remove(i);
        let reversed = !near(a, tail);
        tail = if reversed { a } else { b };
        chain.push((e, reversed));
    }
    Some(chain)
}

/// A planar profile swept along a helix, its frame following the helix's screw motion (checked on the swept `tool`:
/// its vertices are the profile's at both ends). The screw keeps a point's radius r and w = z - rise·θ (θ its angle
/// round the axis), so two swept points meet only where two profile points share r and their w differ by a whole
/// number of pitches, or where the profile's own (r, w) image folds. Some where neither can happen: the profile within
/// a quarter turn, its w less than a pitch apart, crossed by the screw everywhere the same way and its (r, w) outline
/// not crossing itself. None when the path isn't a helix or the profile isn't so (the general test decides).
fn helical_sweep_clear(edges: &[Vec<DVec3>], normal: DVec3, path: &[(DVec3, DVec3, f64)], fit: Option<k::HelixFit>, tool: &Shape) -> Option<()> {
    let profile: Vec<DVec3> = edges.iter().flatten().copied().collect();
    let n = path.len();
    if n < 8 {
        return None;
    }
    let t = |i: usize| path[i].1;
    // The axis: the tangents of a helix make one angle with it (Onshape's helix: as fitted at its arcs' ends, whose
    // tangents mid-arc tilt this estimate 1e-4).
    let axis = match fit {
        Some(f) => f.axis.try_normalize()?,
        None => (t(n / 3) - t(0)).cross(t(2 * n / 3) - t(0)).try_normalize()?,
    };
    let cos = t(0).dot(axis);
    // (Onshape's helix, Parasolid's 9° rational arcs: its tangent's slope varies 2.6e-4 within an arc.)
    if path.iter().any(|q| (q.1.dot(axis) - cos).abs() > 1e-3) {
        return None;
    }
    // The centre: the points' projections across the axis lie on a circle.
    let flat = |p: DVec3| p - axis * p.dot(axis);
    let (a, b, c) = (flat(path[0].0), flat(path[n / 3].0), flat(path[2 * n / 3].0));
    let (ab, ac) = (b - a, c - a);
    let w = ab.cross(ac);
    if w.length_squared() < 1e-30 {
        return None;
    }
    let centre = match fit {
        Some(f) => flat(f.origin),
        None => a + (w.cross(ab) * ac.length_squared() + ac.cross(w) * ab.length_squared()) / (2.0 * w.length_squared()),
    };
    let r = (a - centre).length();
    let tol = 1e-6 * r.max(1e-3);
    if path.iter().any(|q| ((flat(q.0) - centre).length() - r).abs() > tol) {
        return None;
    }
    let e1 = (a - centre) / r;
    let e2 = axis.cross(e1);
    let angle = |p: DVec3| {
        let d = flat(p) - centre;
        d.dot(e2).atan2(d.dot(e1))
    };
    // The turned angle along the path (unwrapped) and the height's rise per radian.
    let mut phi = vec![0.0];
    for w in path.windows(2) {
        let mut d = angle(w[1].0) - angle(w[0].0);
        d -= (d / std::f64::consts::TAU).round() * std::f64::consts::TAU;
        phi.push(phi.last().copied().unwrap_or(0.0) + d);
    }
    let total = *phi.last()?;
    if total.abs() < 1e-9 {
        return None;
    }
    let h0 = path[0].0.dot(axis);
    let rise = (path[n - 1].0.dot(axis) - h0) / total;
    // (Onshape's helix lies 8 nm off the exact one in height on a 1.63 mm pitch: a hundred-thousandth of its pitch.)
    let tol_h = tol + 1e-5 * (rise * std::f64::consts::TAU).abs();
    if path.iter().zip(&phi).any(|(q, f)| (q.0.dot(axis) - h0 - rise * f).abs() > tol_h) {
        return None;
    }
    let pitch = (rise * std::f64::consts::TAU).abs();
    // Each profile point's (r, w), its angle from the first point's within a quarter turn, off the axis, and the
    // screw crossing the profile's plane the same way at every point.
    let p0 = *profile.first()?;
    let theta0 = angle(p0);
    let side = (axis.cross(flat(p0) - centre) + axis * rise).dot(normal).signum();
    let rw = |p: DVec3| -> Option<DVec2> {
        let d = flat(p) - centre;
        let mut a = angle(p) - theta0;
        a -= (a / std::f64::consts::TAU).round() * std::f64::consts::TAU;
        let speed = axis.cross(d) + axis * rise;
        let across = speed.dot(normal) * side;
        (d.length() > tol && a.abs() < std::f64::consts::FRAC_PI_4 && across > 1e-3 * speed.length()).then(|| DVec2::new(d.length(), p.dot(axis) - rise * a))
    };
    let images: Vec<Vec<DVec2>> = edges.iter().map(|e| e.iter().map(|p| rw(*p)).collect::<Option<Vec<_>>>()).collect::<Option<_>>()?;
    let (lo, hi) = images.iter().flatten().map(|q| q.y).fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), w| (l.min(w), h.max(w)));
    if outline_crosses(&images, tol) {
        return None;
    }
    // The frame follows the screw: each tool vertex is a profile point or one turned by the whole angle and raised,
    // within a hundredth of a pitch (OCCT places an oblique profile's sweep some 50 µm off it), which the turns'
    // clearance then allows for.
    let screw = |p: DVec3| {
        let d = flat(p) - centre;
        let (x, y) = (d.dot(e1), d.dot(e2));
        let (s, c) = total.sin_cos();
        centre + e1 * (x * c - y * s) + e2 * (x * s + y * c) + axis * (p.dot(axis) + rise * total)
    };
    let corners: Vec<DVec3> = tool.vertices().iter().filter_map(|v| v.vertex_point().ok()).collect();
    let ends: Vec<DVec3> = profile.iter().map(|p| screw(*p)).collect();
    let off = corners.iter().map(|v| profile.iter().chain(&ends).map(|p| p.distance(*v)).fold(f64::INFINITY, f64::min)).fold(0.0, f64::max);
    if corners.is_empty() || off > 0.01 * pitch || hi - lo >= pitch - 2.0 * (tol + off) {
        return None;
    }
    Some(())
}

/// Whether two pieces of the polylines cross each other (properly: not where neighbours meet, sharing an end within
/// `tol`, nor along one line).
fn outline_crosses(lines: &[Vec<DVec2>], tol: f64) -> bool {
    let segs: Vec<(DVec2, DVec2)> = lines.iter().flat_map(|l| l.windows(2).map(|w| (w[0], w[1]))).collect();
    let cross = |a: DVec2, b: DVec2| a.perp_dot(b);
    for (i, &(a, b)) in segs.iter().enumerate() {
        for &(c, d) in &segs[i + 1..] {
            if [a, b].iter().any(|p| p.distance(c) < tol || p.distance(d) < tol) {
                continue;
            }
            let (d1, d2) = (cross(b - a, c - a), cross(b - a, d - a));
            let (d3, d4) = (cross(d - c, a - c), cross(d - c, b - c));
            if d1 * d2 < 0.0 && d3 * d4 < 0.0 {
                return true;
            }
        }
    }
    false
}

/// The part of the sweep path a profile in its middle sweeps along (live
/// L12): the piece from the profile toward the path's start, or toward its
/// end with the path's Opposite direction. Unchanged when the profile's
/// plane doesn't cut the path. A closed path is swept whole from the profile
/// (`profile_at`, its centre), as live (cf-snap-hook's Sweep 1 round a rim).
fn half_path(path: &Shape, origin: DVec3, normal: DVec3, opposite: bool, profile_at: DVec3) -> Shape {
    let x = if normal.cross(DVec3::X).length() > 0.1 { DVec3::X } else { DVec3::Y };
    let plane = k::Plane::new(origin, normal, x);
    if path.is_closed().unwrap_or(false) {
        return closed_path_from(path, &plane, normal, profile_at).unwrap_or_else(|| path.clone());
    }
    let Some(start) = path.edges().first().and_then(|e| e.endpoints().ok()).map(|e| e.0) else { return path.clone() };
    let Ok(cut) = k::split_by_plane(path, &plane) else { return path.clone() };
    let edges = cut.shape.edges();
    if edges.len() <= path.edges().len() {
        return path.clone();
    }
    // The edges on the start's side of the profile's plane (or the other).
    let side = |p: DVec3| (p - origin).dot(normal) >= 0.0;
    let start_side = side(start);
    let kept: Vec<Shape> = edges
        .into_iter()
        .filter(|e| e.edge_info().ok().and_then(|i| e.point_at((i.first_param + i.last_param) * 0.5).ok()).is_some_and(|m| (side(m) == start_side) != opposite))
        .collect();
    if kept.is_empty() {
        return path.clone();
    }
    k::make_wire(&kept).unwrap_or_else(|_| path.clone())
}

/// A closed path as one loop starting where the profile's plane crosses it nearest the profile. `None`: it starts
/// there already, or the loop can't be rebuilt.
fn closed_path_from(path: &Shape, plane: &k::Plane, normal: DVec3, profile_at: DVec3) -> Option<Shape> {
    let tol = 1e-7 * (path.bounding_box(false).ok()?.diagonal() + 1.0);
    let on_plane = |p: DVec3| (p - plane.origin).dot(normal).abs() < tol;
    let start = path.edges().first()?.endpoints().ok()?.0;
    let pieces: Vec<(Shape, DVec3, DVec3)> = k::split_by_plane(path, plane).ok()?.shape.edges().into_iter().filter_map(|e| {
        let (a, b) = e.endpoints().ok()?;
        Some((e, a, b))
    }).collect();
    let q = pieces.iter().flat_map(|(_, a, b)| [*a, *b]).filter(|p| on_plane(*p)).min_by(|p, r| p.distance(profile_at).total_cmp(&r.distance(profile_at)))?;
    if q.distance(start) < tol {
        return None;
    }
    let mut left = pieces;
    let mut ordered = Vec::with_capacity(left.len());
    let mut at = q;
    while !left.is_empty() {
        let i = left.iter().position(|(_, a, b)| a.distance(at) < tol || b.distance(at) < tol)?;
        let (e, a, b) = left.remove(i);
        at = if a.distance(at) < tol { b } else { a };
        ordered.push(e);
    }
    (at.distance(q) < tol).then(|| k::make_wire(&ordered).ok()).flatten()
}

/// A loft end condition as loft.fs createProfileConditions builds it, from
/// `vals` (the feature's parameters or a Boundary surface profile row) and
/// ids [condition, magnitude, direction]. The profile's plane is its own
/// or else its sketch's (`sketch_normal`). Match tangent / curvature need the
/// adjacent faces' id (`adjacent`: the faces come from `match_faces`); without
/// one they aren't applied (a warning).
pub(super) fn loft_end(ev: &mut EvalCtx, vals: &ParamValues, ids: [&str; 3], adjacent: Option<&str>, profile: &Shape, sketch_normal: Option<DVec3>, which: &str) -> FResult<k::LoftEnd> {
    let [cond, mag, dir] = ids;
    let kind = vals.enum_(cond).to_string();
    let m = |ev: &EvalCtx| ev.eval_num_in(vals, mag, crate::params::NumKind::Real);
    Ok(match kind.as_str() {
        "NORMAL_TO_PROFILE" | "TANGENT_TO_PROFILE" => {
            let own = profile.face_plane().ok().flatten().or_else(|| k::make_face_from_wire(profile, true).ok().and_then(|f| f.face_plane().ok().flatten()));
            let Some(n) = own.map(|p| p.unit_normal()).or(sketch_normal) else {
                return err(format!("Only planar profiles are valid for Normal/Tangent to profile {which} condition."));
            };
            if kind == "NORMAL_TO_PROFILE" { k::LoftEnd::AlongDirection(m(ev)?, n) } else { k::LoftEnd::AcrossDirection(m(ev)?, n) }
        }
        "TANGENT_DIRECTION" | "NORMAL_DIRECTION" => {
            let d = vals.query(dir).first().and_then(|r| ev.resolve_direction(r));
            let Some(d) = d else { return err(format!("Select direction for {which} profile tangency.")) };
            if kind == "TANGENT_DIRECTION" { k::LoftEnd::AlongDirection(m(ev)?, d) } else { k::LoftEnd::AcrossDirection(m(ev)?, d) }
        }
        "MATCH_TANGENT" | "MATCH_CURVATURE" if adjacent.is_some() => {
            k::LoftEnd::Match(m(ev)?, kind == "MATCH_CURVATURE")
        }
        "MATCH_TANGENT" | "MATCH_CURVATURE" => {
            if !ev.warnings.iter().any(|w| w.starts_with("Match tangent")) {
                ev.warnings.push("Match tangent / Match curvature conditions are not supported yet and were ignored".into());
            }
            k::LoftEnd::Free
        }
        _ => k::LoftEnd::Free,
    })
}

/// The faces a Match tangent / curvature end meets: the adjacent faces chosen (`chosen`), or else (loft.fs) the faces
/// next to the profile's (`profile`) edges. None: the end is left free (a warning).
pub(super) fn match_faces(ev: &mut EvalCtx, end: &mut k::LoftEnd, chosen: &[Reference], profile: &[Reference]) -> FResult<Vec<Shape>> {
    if !matches!(end, k::LoftEnd::Match(..)) {
        return Ok(Vec::new());
    }
    let mut faces: Vec<Shape> = ev.resolve_faces(chosen).iter().map(|&(bi, fi)| ev.face_shape(bi, fi)).collect::<FResult<_>>()?;
    if faces.is_empty() {
        for (bi, fi) in ev.resolve_faces(profile) {
            let shape = &ev.ctx.bodies[bi].shape;
            for a in shape.adjacent_faces(fi).unwrap_or_default() {
                faces.push(shape.sub_shape(ShapeType::Face, a)?);
            }
        }
        for (bi, ei) in ev.resolve_edges(profile) {
            let shape = &ev.ctx.bodies[bi].shape;
            if let Some(fs) = shape.edge_faces().ok().and_then(|ef| ef.get(ei).cloned()) {
                for f in fs {
                    faces.push(shape.sub_shape(ShapeType::Face, f as usize)?);
                }
            }
        }
    }
    if faces.is_empty() {
        *end = k::LoftEnd::Free;
        if !ev.warnings.iter().any(|w| w.starts_with("Match tangent")) {
            ev.warnings.push("Match tangent / Match curvature conditions are not supported yet and were ignored".into());
        }
    }
    Ok(faces)
}

/// Onshape's LOFT_GUIDE_INTERSECT ("All guides should intersect each
/// profile boundary.", live: no field marked).
const LOFT_GUIDE_MISS: &str = "All guides should intersect each profile boundary.";

/// A loft of two profiles along guide curves (live "psb (10-24 f)", kern
/// G32 (f)): the kernel's guided loft. Side faces run between the profiles'
/// corners, ruled where no guide is, a Gordon surface with cubic Hermite
/// blending through the guides elsewhere (within 0.2 mm³ of live).
fn loft_guided(shapes: &[Shape], guides: &[Shape], solid: bool) -> FResult<Shape> {
    match shapes {
        [a, b] => match loft_along_guide_rulings(a, b, guides, solid) {
            Some(shape) => Ok(shape),
            None => k::loft_guided_curved(a, b, guides, solid).map_err(guided_error),
        },
        // A surface through more profiles: one face (c2-surf-workshop-knifehandle's Loft 1: six closed profiles to a
        // point between two guides, live one face).
        _ if !solid && guides.len() >= 2 => k::loft_guided_multi(shapes, guides).map_err(guided_error),
        _ => err("Loft guides with more than two profiles are not supported yet"),
    }
}

/// The loft of two coaxial circles is a cone (or cylinder); straight guides lying on it from one profile to the other
/// don't change it (live batch 568, es233-loft3: r 30 to r 20 over 60 mm, one cone face, 9.46°, 9554.78 mm²).
fn loft_along_guide_rulings(a: &Shape, b: &Shape, guides: &[Shape], solid: bool) -> Option<Shape> {
    let lines: Vec<(DVec3, DVec3)> = guides.iter().flat_map(|g| g.edges()).map(|e| match e.edge_curve() {
        Ok(k::Curve::Line { .. }) => e.endpoints().ok(),
        _ => None,
    }).collect::<Option<_>>()?;
    if lines.is_empty() {
        return None;
    }
    let shape = k::loft(&[a.clone(), b.clone()], &k::LoftOptions { solid, ..Default::default() }).ok()?.shape;
    let sides: Vec<Shape> = shape.faces().into_iter().filter(|f| !matches!(f.face_surface(), Ok(k::Surface::Plane(_)))).collect();
    if sides.is_empty() || !sides.iter().all(|f| matches!(f.face_surface(), Ok(k::Surface::Cone { .. } | k::Surface::Cylinder { .. }))) {
        return None;
    }
    let near = |s: &Shape, p: DVec3| k::make_vertex(p).and_then(|v| k::distance(s, &v)).is_ok_and(|d| d.distance < 1e-7);
    let on_sides = |p: DVec3| sides.iter().any(|f| near(f, p));
    // (A line meeting a quadric in three points lies on it.)
    let ruling = |&(p, q): &(DVec3, DVec3)| {
        let ends = (near(a, p) && near(b, q)) || (near(a, q) && near(b, p));
        ends && [p, (p + q) / 2.0, q].into_iter().all(on_sides)
    };
    lines.iter().all(ruling).then_some(shape)
}

fn guided_error(e: k::KernelError) -> crate::regen::eval::FeatureError {
    match e {
        k::KernelError::OperationFailed(m) if m.starts_with("All guides") => fe(LOFT_GUIDE_MISS),
        k::KernelError::OperationFailed(m) if m.starts_with("Loft guides") => fe(m),
        _ => fe(LOFT_FAILED),
    }
}

/// Onshape's LOFT_CONFLICTING_CONDITIONS.
const LOFT_CONFLICT: &str = "The selected end condition or guide constraint may be in conflict.";

/// Onshape's BSURF_INCONSISTENT_CONDITIONS_ERROR.
const LOFT_INCONSISTENT: &str = "Inconsistent boundary conditions will result in poor surface quality.";

/// loft.fs collectGuideDerivatives (live "psb (10-26 c)"): a guide's
/// continuity is checked where it meets each profile. Normal / Tangent to
/// guide need a planar guide (its sketch's plane, else the plane of its
/// edges) and a profile leaving the guide along / across that plane's
/// normal; Match tangent / curvature need a face at the guide edge the
/// profile leaves tangent to. Otherwise Parasolid reports a conflict. Where
/// the profiles comply, live's surface is the unconstrained one (areas equal
/// to 7 digits; Match curvature within 0.02 mm² of 590.9), so ours is too.
fn guide_conditions(ev: &EvalCtx, profiles: &[Shape]) -> FResult<()> {
    for g in ev.params.array("guidesArray") {
        let kind = g.enum_("guideDerivativeType");
        // (Unset is None, the default: a guide added through the API without it.)
        if kind == "DEFAULT" || kind.is_empty() {
            continue;
        }
        let refs = g.query("guideEntities");
        let edges = resolve_curves(ev, refs)?;
        let Some(guide) = wires_from(&edges)?.into_iter().next() else { continue };
        // The profile's tangent where the guide meets it.
        let tangents = || -> FResult<Vec<(DVec3, DVec3)>> {
            let mut out = Vec::new();
            for p in profiles {
                if p.shape_type() == ShapeType::Vertex {
                    continue;
                }
                let d = k::distance(&guide, p)?;
                let pe = p.edges().into_iter().min_by(|a, b| {
                    let da = k::make_vertex(d.point_b).and_then(|v| k::distance(&v, a)).map(|x| x.distance).unwrap_or(f64::MAX);
                    let db = k::make_vertex(d.point_b).and_then(|v| k::distance(&v, b)).map(|x| x.distance).unwrap_or(f64::MAX);
                    da.total_cmp(&db)
                });
                if let Some(e) = pe {
                    out.push((d.point_b, edge_tangent_near(&e, d.point_b)?));
                }
            }
            Ok(out)
        };
        const TOL: f64 = 1e-6;
        if kind == "NORMAL_TO_GUIDE" || kind == "TANGENT_TO_GUIDE" {
            let sketch_plane = match refs.first() {
                Some(Reference::SketchEntity { sketch, .. } | Reference::Sketch(sketch)) => ev.ctx.sketch(*sketch).map(|s| s.frame.normal),
                _ => None,
            };
            let Some(n) = sketch_plane.or_else(|| guide.find_plane(1e-7).ok().flatten().map(|p| p.unit_normal())) else {
                return err("Only planar guides are valid for Normal/Tangent to guide continuity.");
            };
            for (_, t) in tangents()? {
                let c = t.normalize().dot(n.normalize()).abs();
                // A profile leaving the guide's plane aslant: Normal to guide is Parasolid's inconsistent boundary (live
                // core q-guided-loft b / c), Tangent to guide a conflict (d; LG5 with the profile along the normal).
                if kind == "NORMAL_TO_GUIDE" && c < 1.0 - TOL {
                    return err(LOFT_INCONSISTENT);
                }
                if kind == "TANGENT_TO_GUIDE" && c > TOL {
                    return err(LOFT_CONFLICT);
                }
            }
        } else {
            // Faces at the guide's edges.
            let mut faces: Vec<Shape> = Vec::new();
            for (bi, ei) in ev.resolve_edges(refs) {
                let body = &ev.ctx.bodies[bi].shape;
                let all = body.faces();
                for f in body.edge_faces()?.get(ei).cloned().unwrap_or_default() {
                    faces.push(all[f as usize].clone());
                }
            }
            if faces.is_empty() {
                return err("A guide has no adjacent faces to match tangent or curvature to.");
            }
            for (p, t) in tangents()? {
                if !faces.iter().any(|f| f.normal_at_point(p).is_ok_and(|n| t.normalize().dot(n.normalize()).abs() <= TOL)) {
                    return err(LOFT_CONFLICT);
                }
            }
        }
    }
    Ok(())
}

/// Whether each guide meeting `profile` leaves it within the tangent plane its end condition sets: along a direction, the
/// plane of the profile's tangent and that direction; across one, the plane normal to it.
fn guides_leave_within(profile: &Shape, guides: &[Shape], cond: k::LoftEnd) -> FResult<()> {
    let (along, v) = match cond {
        k::LoftEnd::AlongDirection(_, v) => (true, v),
        k::LoftEnd::AcrossDirection(_, v) => (false, v),
        _ => return Ok(()),
    };
    if profile.shape_type() == ShapeType::Vertex {
        return Ok(());
    }
    let nearest = |s: &Shape, p: DVec3| {
        let d = |e: &Shape| k::make_vertex(p).and_then(|x| k::distance(&x, e)).map_or(f64::MAX, |x| x.distance);
        s.edges().into_iter().min_by(|a, b| d(a).total_cmp(&d(b)))
    };
    for g in guides {
        let d = k::distance(g, profile)?;
        if d.distance > 1e-6 {
            continue;
        }
        let (Some(ge), Some(pe)) = (nearest(g, d.point_a), nearest(profile, d.point_a)) else { continue };
        let (gt, pt) = (edge_tangent_near(&ge, d.point_a)?.normalize(), edge_tangent_near(&pe, d.point_a)?.normalize());
        let off = if along { gt.dot(pt.cross(v).normalize_or_zero()) } else { gt.dot(v.normalize()) };
        if off.abs() > 1e-6 {
            return err(LOFT_CONFLICT);
        }
    }
    Ok(())
}

/// Unit tangent of an edge at its point nearest `p`.
fn edge_tangent_near(e: &Shape, p: DVec3) -> FResult<DVec3> {
    let info = e.edge_info()?;
    let (mut lo, mut hi) = (info.first_param, info.last_param);
    let d = |t: f64| e.point_at(t).map(|q| (q - p).length()).unwrap_or(f64::MAX);
    let n = 64;
    let best = (0..=n).map(|i| lo + (hi - lo) * i as f64 / n as f64).min_by(|a, b| d(*a).total_cmp(&d(*b))).unwrap_or(lo);
    let step = (hi - lo) / n as f64;
    (lo, hi) = ((best - step).max(lo), (best + step).min(hi));
    for _ in 0..60 {
        let (m1, m2) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
        if d(m1) < d(m2) { hi = m2 } else { lo = m1 }
    }
    Ok(e.tangent_at((lo + hi) / 2.0)?)
}

/// Onshape's LOFT_FAILED.
const LOFT_FAILED: &str = "Could not create loft with given information. Check profile order, guide/profile intersections or end conditions.";

/// A path's lines that run on from each other along one line are one edge: Parasolid sweeps them into one face (live
/// c2-surf-workshop-cpcurves' Main pipe, three lines of a layout: one face per wall). The joined edge keeps the first
/// piece's source.
fn join_collinear_lines(mut edges: Vec<SourcedEdge>) -> FResult<Vec<SourcedEdge>> {
    let line = |e: &SourcedEdge| e.shape.edge_info().ok().filter(|i| matches!(i.curve, k::Curve::Line { .. })).map(|i| (i.start, i.end));
    'joined: loop {
        for i in 0..edges.len() {
            let Some((a0, a1)) = line(&edges[i]) else { continue };
            for j in i + 1..edges.len() {
                let Some((b0, b1)) = line(&edges[j]) else { continue };
                let scale = 1e-9 * (1.0 + a0.length().max(a1.length()).max(b0.length()).max(b1.length()));
                // Their shared end, and the far ends either side of it on one line.
                let ends = [(a0, a1, b0, b1), (a0, a1, b1, b0), (a1, a0, b0, b1), (a1, a0, b1, b0)];
                let Some(&(shared, far_a, _, far_b)) = ends.iter().find(|(sa, _, sb, _)| sa.distance(*sb) <= scale) else { continue };
                let (u, v) = (far_a - shared, far_b - shared);
                if u.cross(v).length() > scale * (u.length() + v.length()) || u.dot(v) >= 0.0 {
                    continue;
                }
                let joined = SourcedEdge { shape: k::make_line(far_a, far_b)?, source: edges[i].source.clone() };
                edges.remove(j);
                edges[i] = joined;
                continue 'joined;
            }
        }
        return Ok(edges);
    }
}

pub fn sweep(ev: &mut EvalCtx) -> FResult<()> {
    let body_type = ev.enum_("bodyType").to_string();
    // sweep.fs: the direction to lock is checked first (live: with no
    // path either, "Direction to lock" is the pink field).
    let lock_dir = match ev.enum_("profileControl") {
        "LOCK_DIRECTION" => {
            let no_dir = || crate::regen::eval::err_at(&["lockDirectionQuery"], "Select direction to lock.");
            let Some(r) = ev.query("lockDirectionQuery").first() else { return no_dir() };
            let Some(d) = ev.resolve_direction(r) else { return no_dir() };
            Some(d)
        }
        _ => None,
    };
    // sweep.fs (thinSweep, after the direction): the wall before the path.
    if body_type == "THIN" && ev.query("wallShape").is_empty() {
        return crate::regen::eval::err_at(&["wallShape"], "Select faces or sketch regions to sweep.");
    }
    let path_edges = resolve_curves(ev, ev.query("path"))?;
    if path_edges.is_empty() {
        // Live since 12-12 (live2 sw1212-sweep-open): a Solid sweep with no profiles either marks both fields; Thin's
        // wall is checked above, Surface's profiles below.
        if body_type == "SOLID" && ev.query("profiles").is_empty() {
            return crate::regen::eval::err_at(&["profiles", "path"], "Select entities for sweep path.");
        }
        return crate::regen::eval::err_at(&["path"], "Select entities for sweep path.");
    }
    let path_edges = join_collinear_lines(path_edges)?;
    let wires = wires_from(&path_edges)?;
    if wires.len() != 1 {
        // Live L13: no field is flagged.
        return err("Sweep path curves are not all connected.");
    }
    let path = wires[0].clone();
    // Twist: total rotation about the path (Turns, Angle, or one turn per Pitch length).
    let twist = if ev.bool("hasTwist") && matches!(ev.enum_("profileControl"), "NONE" | "KEEP_ORIENTATION") {
        let total = match ev.enum_("twistType") {
            "ANGLE" => ev.angle("angle")?,
            "PITCH" => {
                let len: f64 = path.edges().iter().filter_map(|e| e.length().ok()).sum();
                let turns = len / ev.length("pitch")?;
                if !(0.0..=1000.0).contains(&turns) {
                    return crate::regen::eval::err_at(&["pitch"], format!("Computed number of revolutions outside limit (between 0 and 1000). Current value is {turns}."));
                }
                std::f64::consts::TAU * turns
            }
            _ => std::f64::consts::TAU * ev.real("turns")?,
        };
        if ev.bool("ccw") { total } else { -total }
    } else {
        0.0
    };
    let mut opts = k::SweepOptions { scale_end: if ev.bool("hasScale") { ev.real("scaleFactor")? } else { 1.0 }, twist, ..Default::default() };
    let keep = ev.is("profileControl", "KEEP_ORIENTATION");
    // Lock profile faces: the profile keeps its orientation relative to the
    // faces' normal along the path (which lies on them).
    let lock_faces = if ev.is("profileControl", "LOCK_FACES") {
        let faces: Vec<Shape> = ev.resolve_faces(ev.query("lockFaces")).into_iter().filter_map(|(bi, fi)| ev.ctx.bodies[bi].shape.sub_shape(ShapeType::Face, fi).ok()).collect();
        // Live L13: no faces to lock sweeps as with no profile control.
        (!faces.is_empty()).then(|| Shape::compound(&faces))
    } else {
        None
    };
    let (extend, path_opposite) = (ev.bool("extendToFullPath"), ev.bool("pathOppositeDirection"));
    let path_of = |profile: &Shape, frame: Option<&crate::display::PlaneFrame>| match frame {
        Some(f) if !extend => half_path(&path, f.origin, f.normal, path_opposite, profile.bounding_box(false).map_or(f.origin, |b| b.center())),
        _ => path.clone(),
    };
    let sweep = |profile: &Shape, frame: Option<&crate::display::PlaneFrame>, opts: &k::SweepOptions| {
        let path = path_of(profile, frame);
        match &lock_faces {
            Some(f) => k::sweep_locked_to_faces(std::slice::from_ref(profile), &path, f, opts),
            None => k::sweep(profile, &path, opts),
        }
    };
    let mut tools = Vec::new();
    if body_type == "SURFACE" {
        let edges = resolve_curves(ev, ev.query("surfaceProfiles"))?;
        if edges.is_empty() {
            return err("Select sketch curves to sweep.");
        }
        opts.solid = false;
        // The profile's plane, where the path is cut: its sketch's (std's evOwnerSketchPlane), else the plane it lies in;
        // none, no cut (wire_profile's frame is a stand-in: Top cut c2-surf-workshop-mutualtrim's path at z = 0).
        let refs = ev.query("surfaceProfiles");
        let frames: Vec<crate::display::PlaneFrame> = refs
            .iter()
            .filter_map(|r| match r {
                Reference::SketchEntity { sketch, .. } | Reference::Sketch(sketch) => ev.ctx.sketch(*sketch).map(|s| s.frame),
                _ => None,
            })
            .collect();
        let sketch_frame = match frames.first() {
            Some(f) if frames.len() == refs.len() && frames.iter().all(|g| g.origin == f.origin && g.normal == f.normal) => Some(*f),
            _ => None,
        };
        for (i, w) in wires_from(&edges)?.into_iter().enumerate() {
            let frame = sketch_frame.or_else(|| w.find_plane(1e-7).ok().flatten().map(|pl| crate::display::PlaneFrame { origin: pl.origin, x: pl.x_dir, y: pl.normal.cross(pl.x_dir), normal: pl.normal }));
            let p = wire_profile(w, &edges, Source::Index(i as u32));
            if keep {
                opts.mode = fixed_mode_for(&p.shape)?;
            } else if let Some(d) = lock_dir {
                opts.mode = k::SweepMode::Binormal(d);
            }
            let mut res = sweep(&p.shape, frame.as_ref(), &opts).map_err(|_| fe(SWEEP_FAILED))?;
            res.shape = sheet_facing_as_live(res.shape, &p.shape, &path)?;
            let names = sweep_names(ev, &p, &res, false, false);
            tools.push(NamedShape::new(res.shape, names));
        }
        let op = ev.enum_("surfaceOperationType").to_string();
        return ev.apply_operation(tools, &op, None, BodyKind::Surface);
    }
    // Thin: the wall curves are offset into planar regions (see `thin`),
    // which are swept like solid profiles.
    let thin = body_type == "THIN";
    let refs = ev.query(if thin { "wallShape" } else { "profiles" });
    if refs.is_empty() {
        return crate::regen::eval::err_at(&[if thin { "wallShape" } else { "profiles" }], "Select faces or sketch regions to sweep.");
    }
    let path_open = !path.is_closed().unwrap_or(false);
    // Live "psb (10-24 c)": a wall that can't be made fails with Onshape's
    // trim text when Trim ends applies, else its thicken text.
    // (A wall of a part's straight edge: no planes to trim to, a warning and the ends left as swept, as sweep.fs.)
    let trim = path_open && ev.bool("trimEnds") && !(thin && super::thin::has_planeless_part_wall(ev, refs)?);
    if thin && path_open && ev.bool("trimEnds") && !trim {
        ev.warnings.push(THIN_NO_TRIM_PLANES.into());
    }
    let thin_fail = if trim { THIN_TRIM_FAILED } else { THIN_THICKEN_FAILED };
    // A wall's sweep direction (live q-thin-wall-side-1119): from a free end of the path, into it; lying on the path
    // (cpcurves' Main pipe at its chain's inner junction), against the path's own direction there.
    let along_wall = |f: &crate::display::PlaneFrame, m: DVec3| wall_sweep_direction(&path, m).unwrap_or(f.normal);
    // A wall that can't be made, of a region or face the path misses, fails as the sweep (live sw405-thin-region; on it, sw405-thin-tips).
    let off_path = || {
        let misses = |s: &Shape| k::distance(&path, s).is_ok_and(|d| d.distance > 1e-7);
        let (faces, curves): (Vec<Reference>, Vec<Reference>) = refs.iter().cloned().partition(|r| matches!(r, Reference::SketchRegion { .. } | Reference::Face(_)));
        let regions = ev.profiles(&faces).is_ok_and(|ps| ps.iter().any(|p| misses(&p.shape)));
        // A closed loop of curves bounds its region (sw405-thin-region: "Edges of Sketch 1").
        let loops = super::helpers_a::resolve_curves(ev, &curves).and_then(|e| super::helpers_a::wires_from(&e)).is_ok_and(|ws| {
            ws.iter().any(|w| w.is_closed().unwrap_or(false) && k::make_face_from_wire(w, true).is_ok_and(|f| misses(&f)))
        });
        regions || loops
    };
    let profiles = if thin { super::thin::thin_profiles_sided(ev, refs, super::thin::WallSide::AlongClosedToo(&along_wall), false).map_err(|_| fe(if off_path() { SWEEP_FAILED } else { thin_fail }))? } else { ev.profiles(refs)? };
    if profiles.is_empty() {
        return crate::regen::eval::err_at(&[if thin { "wallShape" } else { "profiles" }], "Select faces or sketch regions to sweep.");
    }
    // sweep.fs thinSweep: Onshape sweeps the wall as a sheet, thickens it
    // (normal to the sheet) and trims the ends to the cap planes. Swept
    // walls offset in their plane are the same while the path leaves the
    // wall square and nothing scales or twists; otherwise build it that way.
    if thin && lock_faces.is_none() && (opts.scale_end != 1.0 || opts.twist != 0.0 || profiles.iter().any(|p| oblique_to(&path, p))) {
        let walls = super::thin::wall_wires(ev, refs)?;
        let (t1, t2) = super::thin::thicknesses(ev)?;
        for (w, frame) in walls {
            let mut o = opts.clone();
            if keep {
                o.mode = k::SweepMode::Fixed { z: frame.normal, x: frame.x };
            } else if let Some(d) = lock_dir {
                o.mode = k::SweepMode::Binormal(d);
            }
            let eff = if extend { path.clone() } else { half_path(&path, frame.origin, frame.normal, path_opposite, w.bounding_box(false).map_or(frame.origin, |b| b.center())) };
            let shape = thin_sheet_sweep(&w, &frame, &eff, &o, t1, t2, trim, thin_fail).map_err(|e| if off_path() { fe(SWEEP_FAILED) } else { e })?;
            let names = name_new(ev, &shape);
            tools.push(NamedShape::new(shape, names));
        }
        let op = ev.enum_("operationType").to_string();
        let scope = super::extrude::scope(ev);
        return ev.apply_operation(tools, &op, scope, BodyKind::Solid);
    }
    for p in &profiles {
        if keep {
            opts.mode = k::SweepMode::Fixed { z: p.frame.normal, x: p.frame.x };
        } else if let Some(d) = lock_dir {
            opts.mode = k::SweepMode::Binormal(d);
        }
        // Round a sharp corner of the path the pieces meet mitred, in the plane that halves it, as Onshape's
        // (cf-box-dovetail-joint's dovetail swept round a board's rim: OCCT's transformed sections made an invalid
        // solid there); where that fails, the transformed sections as before. (Only at corners: along a smooth path
        // both are the same.)
        // A path leaving the profile along its own plane sweeps it flat into itself (live sw93-path-apart: the front face
        // along the top back edge, SWEEP_SELF_INT).
        // Kept square, the profile slides flat along a straight piece of the path in its own plane (live
        // sw210-keep-orientation: the front face along the top back edge, the Sweep path red).
        if keep && slides_in_its_plane(p.frame.normal, &path) {
            return crate::regen::eval::err_at(&["path"], SWEEP_FAILED);
        }
        if lock_faces.is_none() && along_its_plane_at_an_end(&p.shape, p.frame.normal, &path).unwrap_or_else(|| along_its_plane(&p.shape, p.frame.normal, &path)) {
            return err("Result of sweep intersects itself, adjust path or profile selections.");
        }
        let mitred = k::SweepOptions { transition: k::SweepTransition::RightCorner, ..opts.clone() };
        let solid_ok = |r: &k::OpResult| r.shape.count(ShapeType::Solid) > 0 && r.shape.is_valid();
        // Where OCCT's sweeps fail or come out invalid: a polygon path swept piece by piece, mitred (a profile reaching
        // the polygon's centre: asm-bjr-config's Sweep 1; live sw93-chain: the front face turned down the back edge,
        // reaching just to the bend).
        let pieces = || ((!path_open || (!keep && lock_dir.is_none())) && lock_faces.is_none() && opts.scale_end == 1.0 && opts.twist == 0.0).then(|| k::sweep_mitred_lines(&p.shape, &path).ok()).flatten().filter(solid_ok);
        // A smooth path bending tighter than the profile reaches, or coming back beside itself: all the profile passes
        // through (Onshape refuses it).
        let through = || (!keep && lock_dir.is_none() && lock_faces.is_none() && opts.scale_end == 1.0 && opts.twist == 0.0).then(|| k::sweep_through_itself(&p.shape, &path_of(&p.shape, Some(&p.frame))).ok()).flatten().filter(solid_ok);
        let (res, valid) = match sweep(&p.shape, Some(&p.frame), &mitred) {
            Ok(r) if solid_ok(&r) => (r, true),
            _ => match sweep(&p.shape, Some(&p.frame), &opts) {
                Ok(r) if solid_ok(&r) => (r, true),
                second => match pieces().or_else(through) {
                    Some(r) => (r, true),
                    None => {
                        let r = second.map_err(|_| fe(SWEEP_FAILED))?;
                        let valid = solid_ok(&r);
                        (r, valid)
                    }
                },
            },
        };
        if res.shape.count(ShapeType::Solid) == 0 {
            return err(SWEEP_FAILED);
        }
        // OCCT sweeps a profile round a bend tighter than the profile into a
        // self-intersecting solid. (OCCT's mitred pieces overlapping where the profile reaches a polygon path's centre
        // too.) Both are built piece by piece.
        // (Not one that only touches itself, as a disc as wide as the slot it goes round.)
        let touches = || only_touches_itself(&p.shape, |s| sweep(s, Some(&p.frame), &mitred));
        let only_scaled = opts.scale_end != 1.0 && opts.twist == 0.0 && !keep && lock_dir.is_none() && lock_faces.is_none();
        let folds = only_scaled && scaled_sweep_folds(&p.shape, &path_of(&p.shape, Some(&p.frame)), opts.scale_end);
        let res = if !valid || folds || may_self_intersect(&p.shape, &path, &res.shape, opts.scale_end) && res.shape.self_intersects() && !touches() {
            match valid.then(|| pieces().or_else(through)).flatten() {
                Some(r) => r,
                None => {
                    // Live sweep tight-bend: the tube folding through itself drawn dark red.
                    ev.error_shapes = vec![res.shape.clone()];
                    return err(tight_bend_message(&p.shape, &path));
                }
            }
        } else {
            res
        };
        let names = sweep_names(ev, p, &res, true, true);
        // Twisted or scaled, OCCT's sweep leaves the profile's straight edges at its ends B-splines: lines, as live's
        // (c2-opt-sweep-twist-scale's Sweep 1: 8 lines, 4 helices).
        let shape = if opts.twist != 0.0 || opts.scale_end != 1.0 {
            k::straighten_edges(&res.shape, 1e-6).ok().filter(|s| s.count(ShapeType::Face) == res.shape.count(ShapeType::Face) && s.is_valid()).unwrap_or(res.shape)
        } else {
            res.shape
        };
        let size = path.bounding_box(false).map_or(1.0, |b| (b.max - b.min).length());
        let shape = circular_ends(shape, &p.shape, (size * 2e-6).clamp(1e-9, 1e-4));
        tools.push(NamedShape::new(shape, names));
    }
    // Touching regions picked together are swept as one (`picked_regions`): its side faces split where the regions met
    // are one face where they lie on one surface, as live's (c2-genesis-trunk-hanger's Sweep 1: regions A and B, 73
    // faces; were 100).
    let regions = refs.iter().filter(|r| matches!(r, Reference::SketchRegion { .. })).count();
    if !thin && profiles.len() < regions {
        for t in tools.iter_mut() {
            let un = k::unify_same_domain(&t.shape)?;
            if crate::regen::eval::unify_merged(&t.shape, &un.shape) {
                let before = crate::regen::eval::names_for(&t.shape, t.names.faces.clone());
                let names = ev.name_result(&[&before], &un.history, &un.shape, &BTreeMap::new(), None);
                *t = NamedShape::new(un.shape, names);
            }
        }
    }
    let op = ev.enum_("operationType").to_string();
    let scope = super::extrude::scope(ev);
    ev.apply_operation(tools, &op, scope, BodyKind::Solid)
}

/// OCCT's sweep leaves the profile's circles and arcs B-splines at its ends: circles, as live's (c2-surfaces-lofts-projected's
/// Sweep 2: its two end edges). An edge is rebuilt where three of its points lie on a circle of one of the profile's
/// radii and the rest within `tol` of it (`canonical_edges`, which keeps the shape where the result isn't valid).
fn circular_ends(shape: Shape, profile: &Shape, tol: f64) -> Shape {
    let radii: Vec<f64> = profile.edges().iter().filter_map(|e| if let Ok(k::Curve::Circle { radius, .. }) = e.edge_curve() { Some(radius) } else { None }).collect();
    if radii.is_empty() {
        return shape;
    }
    let mut mids = Vec::new();
    let mut conics = Vec::new();
    for e in shape.edges() {
        let Ok(i) = e.edge_info() else { continue };
        if !matches!(i.curve, k::Curve::BSpline { .. }) {
            continue;
        }
        let at = |t: f64| e.point_at(i.first_param + (i.last_param - i.first_param) * t).ok();
        let ts = if i.closed { [0.0, 1.0 / 3.0, 2.0 / 3.0] } else { [0.0, 0.5, 1.0] };
        let (Some(a), Some(b), Some(c), Some(mid)) = (at(ts[0]), at(ts[1]), at(ts[2]), at(0.5)) else { continue };
        let Some((centre, normal)) = circumcentre(a, b, c) else { continue };
        let Some(&r) = radii.iter().find(|&&r| ((a - centre).length() - r).abs() <= 4.0 * tol) else { continue };
        mids.push(mid);
        conics.push(k::Conic { centre, normal, major_dir: (a - centre).normalize(), major: r, minor: r });
    }
    if conics.is_empty() {
        return shape;
    }
    k::canonical_edges(&shape, &mids, &conics, tol).map_or(shape, |r| r.shape)
}

/// The centre of the circle through three points and its plane's normal; None where they are in line.
pub(super) fn circumcentre(a: DVec3, b: DVec3, c: DVec3) -> Option<(DVec3, DVec3)> {
    let (u, v) = (b - a, c - a);
    let n = u.cross(v);
    let nn = n.length_squared();
    if nn <= 1e-12 * u.length_squared() * v.length_squared() {
        return None;
    }
    Some((a + (u.length_squared() * v.cross(n) + v.length_squared() * n.cross(u)) / (2.0 * nn), n / nn.sqrt()))
}

/// sweep.fs THIN_SWEEP_THICKEN_FAILED / THIN_SWEEP_TRIM_FAILED.
const THIN_THICKEN_FAILED: &str = "Failed to thicken swept body, check thickness.";
const THIN_TRIM_FAILED: &str = "Failed to trim result body, try deselecting \"Trim ends\" option.";
const THIN_NO_TRIM_PLANES: &str = "Failed to find planes to trim to. Try deselecting \"Trim ends\" option.";

/// Whether the path leaves the wall `p` other than square to its plane.
fn oblique_to(path: &Shape, p: &Profile) -> bool {
    let Some((_, t)) = path_end_near(path, p.shape.bounding_box(false).map(|b| b.center()).unwrap_or(p.frame.origin)) else { return false };
    t.normalize_or_zero().dot(p.frame.normal).abs() < 1.0 - 1e-9
}

/// The direction a wall at `m` is swept in: from a free end of the path, into it; lying on one edge, towards its nearer
/// end, the start on a tie (live q-thin-wall-side-1119: 1 mm in from the start or halfway, against the path; live
/// q-knifehandle-normals-1121: Sweep 1's wall 3 mm before the end, along it); on a chain of edges, towards its start
/// (c2-surf-workshop-cpcurves' Main pipe at an inner junction, nearer the end).
fn wall_sweep_direction(path: &Shape, m: DVec3) -> Option<DVec3> {
    let end = path_end_near(path, m);
    let on = k::make_vertex(m).ok().and_then(|v| k::distance(&v, path).ok()).map(|d| d.point_b);
    match (end, on) {
        (Some((q, t)), Some(p)) if p.distance(q) > 1e-6 => {
            let to_start = path.edges().len() > 1 || path_tangent_at(path, q).is_none_or(|d| d.dot(t) > 0.0);
            Some(path_tangent_at(path, p).map_or(t, |d| if to_start { -d } else { d }))
        }
        (Some((_, t)), _) => Some(t),
        _ => None,
    }
}

/// A sheet swept from a profile turned to face as live's (live q-sweep-normals-1119): an open profile's along its
/// tangent x the sweep direction (c2-surf-workshop-cpcurves' Sweep 6 faced the other way); a closed profile's tube
/// outward, whichever way the path leaves its sketch (manualblend's Sweep 2 against its sketch's normal, cpcurves' Main
/// pipe along it: Split 3 kept the wrong piece).
fn sheet_facing_as_live(sheet: Shape, profile: &Shape, path: &Shape) -> FResult<Shape> {
    let ends: Vec<DVec3> = profile.edges().iter().filter_map(|e| e.endpoints().ok()).flat_map(|(a, b)| [a, b]).collect();
    let closed = ends.iter().all(|p| ends.iter().filter(|q| q.distance(*p) < 1e-7).count() % 2 == 0);
    let Some(e) = profile.edges().into_iter().next() else { return Ok(sheet) };
    let i = e.edge_info()?;
    let u = 0.5 * (i.first_param + i.last_param);
    let (m, t) = (e.point_at(u)?, e.tangent_at(u)?);
    let t = if e.orientation() == k::Orientation::Reversed { -t } else { t };
    let want = if closed {
        // Outward: the loop's tangent x its area vector (1/2 the sum of p x dp along each edge as the loop runs).
        let mut area = DVec3::ZERO;
        for e in profile.edges() {
            let i = e.edge_info()?;
            let pts: Vec<DVec3> = (0..=64).filter_map(|j| e.point_at(i.first_param + (i.last_param - i.first_param) * j as f64 / 64.0).ok()).collect();
            let run = pts.windows(2).fold(DVec3::ZERO, |a, w| a + w[0].cross(w[1]));
            area += if e.orientation() == k::Orientation::Reversed { -run } else { run };
        }
        t.cross(area)
    } else {
        let Some(d) = wall_sweep_direction(path, m) else { return Ok(sheet) };
        t.cross(d)
    };
    let near = sheet.faces().iter().filter_map(|f| super::helpers_a::face_normal_near(f, m)).min_by(|a, b| a.0.distance(m).total_cmp(&b.0.distance(m)));
    match near {
        Some((_, n)) if n.dot(want) < 0.0 => Ok(sheet.reversed()?),
        _ => Ok(sheet),
    }
}

/// The path's direction (as the wire runs) at its point nearest `p`.
fn path_tangent_at(path: &Shape, p: DVec3) -> Option<DVec3> {
    let mut best: Option<(f64, DVec3)> = None;
    for e in path.edges() {
        let i = e.edge_info().ok()?;
        let sign = if e.orientation() == k::Orientation::Reversed { -1.0 } else { 1.0 };
        for j in 0..=256 {
            let u = i.first_param + (i.last_param - i.first_param) * j as f64 / 256.0;
            let Ok(q) = e.point_at(u) else { continue };
            if best.is_none_or(|b| q.distance(p) < b.0) {
                best = e.tangent_at(u).ok().map(|t| (q.distance(p), t.normalize_or_zero() * sign));
            }
        }
    }
    best.map(|b| b.1)
}

/// The path end nearest `p` and the path's direction there, pointing into the path.
fn path_end_near(path: &Shape, p: DVec3) -> Option<(DVec3, DVec3)> {
    let edges = path.edges();
    let mut best: Option<(f64, DVec3, DVec3)> = None;
    for e in &edges {
        let i = e.edge_info().ok()?;
        for (u, sign) in [(i.first_param, 1.0), (i.last_param, -1.0)] {
            let q = e.point_at(u).ok()?;
            let free = edges.iter().filter(|o| o.endpoints().is_ok_and(|(a, b)| a.distance(q) < 1e-9 || b.distance(q) < 1e-9)).count() == 1;
            if !free && edges.len() > 1 {
                continue;
            }
            let t = e.tangent_at(u).ok()?.normalize_or_zero() * sign;
            if best.is_none_or(|b| q.distance(p) < b.0) {
                best = Some((q.distance(p), q, t));
            }
        }
    }
    best.map(|(_, q, t)| (q, t))
}

/// sweep.fs thinSweep for one wall: the wall `w` swept along `path` as a
/// sheet, thickened `t1` outside a closed wall / right of an open one (seen
/// along the path) and `t2` on the other side, the thickness normal to the
/// sheet (live "psb (10-24 c)": Scale 2 keeps the wall 2 thick across the
/// cone). With `trim` the ends are cut to the cap planes (the wall's plane
/// at the start; at the end the end cap's plane, or for straight walls the
/// wall's plane turned as the path turns): the sheet is swept past both ends
/// along the path's end tangents (exactly, scale and twist included, on a
/// straight path), thickened and cut.
#[allow(clippy::too_many_arguments)]
fn thin_sheet_sweep(w: &Shape, frame: &crate::display::PlaneFrame, path: &Shape, opts: &k::SweepOptions, t1: f64, t2: f64, trim: bool, fail: &'static str) -> FResult<Shape> {
    let failed = |_| fe(fail);
    let sheet_opts = k::SweepOptions { solid: false, ..opts.clone() };
    let sheet = k::sweep(w, path, &sheet_opts).map_err(failed)?.shape;
    // A point on the wall, its direction and the path's at the wall.
    let e0 = w.edges().first().cloned().ok_or_else(|| fe(fail))?;
    let i0 = e0.edge_info()?;
    let um = (i0.first_param + i0.last_param) * 0.5;
    let (pm, tm) = (e0.point_at(um)?, e0.tangent_at(um)?.normalize_or_zero());
    let (p_start, ts) = path_end_near(path, pm).ok_or_else(|| fe(fail))?;
    // Side 1: right of the wall seen along the path; for a closed wall that
    // is turned to the outside.
    let mut s1 = tm.cross(ts).normalize_or_zero();
    if w.is_closed().unwrap_or(false) {
        let size = w.bounding_box(false).map(|b| (b.max - b.min).length()).unwrap_or(1.0);
        let inplane = (s1 - frame.normal * s1.dot(frame.normal)).normalize_or_zero();
        let face = k::make_face_from_wire(w, true).map_err(failed)?;
        let probe = k::make_vertex(pm + inplane * size * 1e-4)?;
        if k::distance(&probe, &face).is_ok_and(|d| d.distance < size * 1e-9) {
            s1 = -s1;
        }
    }
    let side = |sheet: &Shape| -> f64 {
        let n = sheet
            .faces()
            .iter()
            .filter_map(|f| f.project_point(pm).ok().map(|pr| (f.clone(), pr)))
            .min_by(|a, b| a.1.distance.total_cmp(&b.1.distance))
            .and_then(|(f, pr)| f.normal_at_uv(pr.u, pr.v).ok());
        if n.is_some_and(|n| n.dot(s1) < 0.0) { -1.0 } else { 1.0 }
    };
    let thicken = |sheet: &Shape| -> FResult<Shape> {
        let (a, b) = if side(sheet) > 0.0 { (t1, t2) } else { (t2, t1) };
        Ok(k::thicken(sheet, a, b).map_err(failed)?.shape)
    };
    if !trim {
        return thicken(&sheet);
    }
    // The cap planes. Start: the wall's plane, facing along the path.
    let ns = if frame.normal.dot(ts) < 0.0 { -frame.normal } else { frame.normal };
    let turn = glam::DQuat::from_rotation_arc(ts, ns);
    let start_plane = (pm - ns * (pm - frame.origin).dot(ns), ns);
    // End: the sheet's free edges wholly away from the start plane (a
    // closed wall's seam runs from it to the end and isn't one).
    let ef = sheet.edge_faces()?;
    let mut far: Vec<DVec3> = Vec::new();
    for (i, e) in sheet.edges().iter().enumerate() {
        if ef.get(i).is_some_and(|f| f.len() == 1)
            && let Ok(info) = e.edge_info()
        {
            let pts: Vec<DVec3> = (0..=8).map(|k| e.point_at(info.first_param + (info.last_param - info.first_param) * k as f64 / 8.0)).collect::<k::Result<_>>()?;
            if pts.iter().all(|q| (*q - start_plane.0).dot(ns).abs() > 1e-7) {
                far.extend(pts);
            }
        }
    }
    let (_, te) = path_end_far(path, p_start).ok_or_else(|| fe(fail))?;
    let end_plane = match fit_plane(&far) {
        Some((o, n)) => (o, if n.dot(te) < 0.0 { -n } else { n }),
        None => (far.iter().copied().sum::<DVec3>() / far.len().max(1) as f64, turn * te),
    };
    // Sweep past both ends and thicken.
    let reach = 10.0 * (t1 + t2) + 1e-3;
    let edges = path.edges();
    let len: f64 = edges.iter().filter_map(|e| e.length().ok()).sum();
    let straight = edges.len() == 1 && matches!(edges[0].edge_curve(), Ok(k::Curve::Line { .. }));
    let ext = if straight && opts.twist == 0.0 {
        // A straight, untwisted sweep is ruled between the wall and its
        // scaled copy at the end: rule it between the copies past both ends.
        let s = opts.scale_end;
        let at = |d: f64| -> FResult<Shape> {
            let moved = k::transform(w, &k::Transform::Translate(ts * d), true)?.shape;
            let f = 1.0 + (s - 1.0) * d / len;
            Ok(if (f - 1.0).abs() > 1e-12 { k::transform(&moved, &k::Transform::Scale { center: p_start + ts * d, factor: f }, true)?.shape } else { moved })
        };
        let ends = [at(-reach)?, at(len + reach)?];
        k::loft(&ends, &k::LoftOptions { ruled: true, ..Default::default() }).ok().map(|r| r.shape)
    } else if straight {
        // One longer line; the scale and twist laws carried on linearly.
        let s = opts.scale_end;
        let s0 = 1.0 - (s - 1.0) * reach / len;
        let line = k::make_line(p_start - ts * reach, p_start + ts * (len + reach))?;
        let moved = k::transform(w, &k::Transform::Translate(-ts * reach), true)?.shape;
        let scaled = if (s0 - 1.0).abs() > 1e-12 { k::transform(&moved, &k::Transform::Scale { center: p_start - ts * reach, factor: s0 }, true)?.shape } else { moved };
        let turned = if opts.twist != 0.0 {
            k::transform(&scaled, &k::Transform::Rotate { origin: p_start, axis: ts, angle: -opts.twist * reach / len }, true)?.shape
        } else {
            scaled
        };
        let o = k::SweepOptions { solid: false, scale_end: (s + (s - 1.0) * reach / len) / s0, twist: opts.twist * (len + 2.0 * reach) / len, ..opts.clone() };
        k::make_wire(&[line]).ok().and_then(|l| k::sweep(&turned, &l, &o).ok()).map(|r| r.shape)
    } else if opts.scale_end == 1.0 && opts.twist == 0.0 {
        let (q, tq) = path_end_far(path, p_start).ok_or_else(|| fe(fail))?;
        let mut all = vec![k::make_line(p_start - ts * reach, p_start)?];
        all.extend(edges.iter().cloned());
        all.push(k::make_line(q, q + tq * reach)?);
        let moved = k::transform(w, &k::Transform::Translate(-ts * reach), true)?.shape;
        k::make_wire(&all).ok().and_then(|l| k::sweep(&moved, &l, &sheet_opts).ok()).map(|r| r.shape)
    } else {
        None
    };
    let thick = thicken(ext.as_ref().unwrap_or(&sheet)).map_err(|_| fe(THIN_TRIM_FAILED))?;
    // Keep what lies between the two planes.
    let mut body = thick;
    for (o, n, keep_above) in [(start_plane.0, start_plane.1, true), (end_plane.0, end_plane.1, false)] {
        let x = if n.cross(DVec3::X).length() > 0.1 { DVec3::X } else { DVec3::Y };
        let plane = k::Plane::new(o, n, n.cross(x).normalize());
        let tol = 1e-7 * (1.0 + len);
        let pieces = match k::split_by_plane(&body, &plane) {
            Ok(r) => r.shape.solids(),
            Err(_) => vec![body.clone()],
        };
        let kept: Vec<Shape> = pieces.into_iter().filter(|s| s.centroid().is_ok_and(|c| ((c - o).dot(n) > tol) == keep_above)).collect();
        body = match kept.as_slice() {
            [] => return err(THIN_TRIM_FAILED),
            [one] => one.clone(),
            many => Shape::compound(many),
        };
    }
    Ok(body)
}

/// The path end away from `start` and the path's direction there, pointing
/// out of the path.
fn path_end_far(path: &Shape, start: DVec3) -> Option<(DVec3, DVec3)> {
    let edges = path.edges();
    let mut best: Option<(f64, DVec3, DVec3)> = None;
    for e in &edges {
        let i = e.edge_info().ok()?;
        for (u, sign) in [(i.first_param, -1.0), (i.last_param, 1.0)] {
            let q = e.point_at(u).ok()?;
            let free = edges.iter().filter(|o| o.endpoints().is_ok_and(|(a, b)| a.distance(q) < 1e-9 || b.distance(q) < 1e-9)).count() == 1;
            if !free && edges.len() > 1 {
                continue;
            }
            let t = e.tangent_at(u).ok()?.normalize_or_zero() * sign;
            if best.is_none_or(|b| q.distance(start) > b.0) {
                best = Some((q.distance(start), q, t));
            }
        }
    }
    best.map(|(_, q, t)| (q, t))
}

/// The plane through `pts` if they span one (not all on a line).
fn fit_plane(pts: &[DVec3]) -> Option<(DVec3, DVec3)> {
    let o = *pts.first()?;
    let far = pts.iter().copied().max_by(|a, b| a.distance(o).total_cmp(&b.distance(o)))?;
    let d = (far - o).try_normalize()?;
    let third = pts.iter().copied().max_by(|a, b| (*a - o).cross(d).length().total_cmp(&(*b - o).cross(d).length()))?;
    let n = d.cross(third - o).try_normalize()?;
    let size = far.distance(o).max(1e-9);
    if (third - o).cross(d).length() < size * 1e-6 || pts.iter().any(|p| (*p - o).dot(n).abs() > size * 1e-7) {
        return None;
    }
    Some((o, n))
}

/// Fixed trihedron for a wire profile: its plane if planar, else world Z.
fn fixed_mode_for(wire: &Shape) -> FResult<k::SweepMode> {
    match k::make_face_from_wire(wire, true).ok().and_then(|f| f.face_plane().ok().flatten()) {
        Some(pl) => Ok(k::SweepMode::Fixed { z: pl.unit_normal(), x: pl.unit_x() }),
        None => Ok(k::SweepMode::Fixed { z: DVec3::Z, x: DVec3::X }),
    }
}

// ------------------------------------------------------------------ loft

/// One loft section: a shape and (for faces/wires) its profile naming.
struct Section {
    shape: Shape,
    profile: Option<Profile>,
    /// A point profile's sketch plane normal (a sketch's point or a vertex of its bodies): its plane for the Normal /
    /// Tangent to profile end conditions (live c2-loft-paths-guides Loft 1: to Sketch 2's circle centre, tangent).
    point_normal: Option<DVec3>,
}

fn loft_sections(ev: &EvalCtx, items: &[ParamValues], query_id: &str, wire: bool) -> FResult<Vec<Section>> {
    let mut out = Vec::new();
    for (i, item) in items.iter().enumerate() {
        let refs = item.query(query_id);
        if refs.is_empty() {
            continue;
        }
        // Point profile.
        if (refs.len() == 1 && matches!(refs[0], Reference::Vertex(_) | Reference::Origin | Reference::MateConnector { .. } | Reference::Implicit { .. }))
            || matches!(&refs[0], Reference::SketchEntity { sketch, entity } if ev.ctx.sketch_holding(*sketch, *entity).is_some_and(|s| s.sketch.point(noshape_sketch::EntityId(*entity)).is_some()))
        {
            let p = ev.resolve_vertex_point(&refs[0]).ok_or_else(|| fe("Could not create valid profiles from selections."))?;
            let point_normal = ev.ctx.sketch_bodies_of(&refs[..1]).first().and_then(|(i, _)| ev.ctx.sketches.get(*i)).map(|sk| sk.frame.normal);
            out.push(Section { shape: k::make_vertex(p)?, profile: None, point_normal });
            continue;
        }
        if wire {
            let edges = resolve_curves(ev, refs)?;
            let mut wires = wires_from(&edges)?;
            // Faces in a wire profile: use their outer boundary.
            for (bi, fi) in ev.resolve_faces(refs) {
                let f = ev.face_shape(bi, fi)?;
                if let Some(w) = f.wires().first() {
                    wires.push(w.clone());
                }
            }
            // A sketch region too (live c2-opt-loft-periodic-trim-thin's thin Loft 2).
            let regions: Vec<Reference> = refs.iter().filter(|r| matches!(r, Reference::SketchRegion { .. })).cloned().collect();
            if !regions.is_empty() {
                for p in ev.profiles_with(&regions, false)? {
                    if let Some(w) = p.shape.wires().first() {
                        wires.push(w.clone());
                    }
                }
            }
            if wires.len() != 1 {
                return err("Could not create valid profiles from selections.");
            }
            let w = wires.remove(0);
            out.push(Section { shape: w.clone(), profile: Some(wire_profile(w, &edges, Source::Index(i as u32))), point_normal: None });
            continue;
        }
        // A curved face as a profile (std's opLoft takes any face: GearLab's bevel gear lofts its teeth through filled
        // 3D tooth outlines; ev.profiles takes planar faces only).
        let curved = |r: &Reference| {
            matches!(r, Reference::Face(_)) && {
                let faces = ev.resolve_faces(std::slice::from_ref(r));
                !faces.is_empty() && faces.iter().all(|&(bi, fi)| ev.face_shape(bi, fi).is_ok_and(|f| !f.is_planar()))
            }
        };
        let flat: Vec<Reference> = refs.iter().filter(|r| !curved(r)).cloned().collect();
        let mut profiles = ev.profiles_with(&flat, false)?;
        for r in refs.iter().filter(|r| curved(r)) {
            for (bi, fi) in ev.resolve_faces(std::slice::from_ref(r)) {
                let b = &ev.ctx.bodies[bi];
                let f = ev.face_shape(bi, fi)?;
                let edge_sources = f.edges().iter().map(|e| b.shape.index_of(e, ShapeType::Edge).map(|k| Source::Topo(b.edges[k].clone())).unwrap_or(Source::Index(0))).collect();
                let c = f.centroid()?;
                let frame = match face_normal_near(&f, c) {
                    Some((o, n)) => {
                        let x = super::bshared::canonical_x(n.normalize());
                        crate::display::PlaneFrame { origin: o, x, y: n.normalize().cross(x), normal: n.normalize() }
                    }
                    None => crate::display::PlaneFrame::TOP,
                };
                let key = match r {
                    Reference::Face(n) => Source::Topo(std::sync::Arc::new(n.clone())),
                    _ => Source::Index(i as u32),
                };
                profiles.push(Profile { shape: f, frame, edge_sources, key, from_face: true });
            }
        }
        // Sheet bodies with a single face.
        for r in refs {
            if let Reference::Body(id) = r
                && let Some(b) = ev.ctx.body(id)
                && b.kind == BodyKind::Surface
            {
                let faces = b.shape.faces();
                if faces.len() != 1 {
                    return err("Select a single sketch region or face per profile.");
                }
                let f = faces[0].clone();
                let edge_sources = f.edges().iter().map(|e| b.shape.index_of(e, ShapeType::Edge).map(|k| Source::Topo(b.edges[k].clone())).unwrap_or(Source::Index(0))).collect();
                let frame = match f.face_plane()? {
                    Some(pl) => crate::display::PlaneFrame { origin: pl.origin, x: pl.unit_x(), y: pl.unit_y(), normal: pl.unit_normal() },
                    None => crate::display::PlaneFrame::TOP,
                };
                profiles.push(Profile { shape: f, frame, edge_sources, key: Source::Topo(b.faces[0].clone()), from_face: true });
            }
        }
        // Faces of one profile that make one face together (a ring's region and the disk in its hole: c2-rings-loft's
        // Loft 1), as live's: that face.
        if profiles.len() > 1
            && let Some(one) = merged_profile(&profiles)
        {
            profiles = vec![one];
        }
        if profiles.len() != 1 {
            return err("Select a single sketch region or face per profile.");
        }
        let p = profiles.remove(0);
        if p.shape.wires().len() > 1 {
            return err("Cannot use faces or regions with inner loops as profiles.");
        }
        out.push(Section { shape: p.shape.clone(), profile: Some(p), point_normal: None });
    }
    Ok(out)
}

/// Coplanar profile faces fused into one face, if they make one: each of its edges keeps the source of the profile edge
/// it lies on.
fn merged_profile(profiles: &[Profile]) -> Option<Profile> {
    let n = profiles[0].frame.normal;
    let o = profiles[0].frame.origin;
    if profiles.iter().any(|p| p.frame.normal.cross(n).length() > 1e-9 || (p.frame.origin - o).dot(n).abs() > 1e-9) {
        return None;
    }
    let tools: Vec<Shape> = profiles[1..].iter().map(|p| p.shape.clone()).collect();
    let fused = k::boolean(k::BooleanOp::Fuse, std::slice::from_ref(&profiles[0].shape), &tools, &k::BooleanOptions { unify: true, ..Default::default() }).ok()?.shape;
    let [face] = fused.faces().try_into().ok()?;
    let sources: Vec<(Shape, Source)> = profiles.iter().flat_map(|p| p.shape.edges().into_iter().zip(p.edge_sources.iter().cloned())).collect();
    let edge_sources = face
        .edges()
        .iter()
        .map(|e| {
            let info = e.edge_info().ok()?;
            let mid = k::make_vertex(e.point_at(0.5 * (info.first_param + info.last_param)).ok()?).ok()?;
            sources.iter().find(|(x, _)| k::distance(&mid, x).is_ok_and(|d| d.distance < 1e-7)).map(|(_, s)| s.clone())
        })
        .collect::<Option<Vec<Source>>>()?;
    Some(Profile { shape: face, frame: profiles[0].frame, edge_sources, key: profiles[0].key.clone(), from_face: profiles[0].from_face })
}

/// Two circles in parallel planes whose centres are apart sideways by at least
/// the larger radius: Parasolid's loft between them twists through itself
/// (live L3: Ø20 circles 30 apart OK up to dx 9.999, failing from dx 10; a Ø10
/// top at dx 30 fails too).
fn oblique_circles(shapes: &[Shape]) -> bool {
    let circle = |s: &Shape| match s.edges().as_slice() {
        [e] => match e.edge_curve() {
            Ok(k::Curve::Circle { center, axis, radius, .. }) => Some((center, axis.normalize(), radius)),
            _ => None,
        },
        _ => None,
    };
    let [a, b] = shapes else { return false };
    let (Some((c1, n1, r1)), Some((c2, n2, r2))) = (circle(a), circle(b)) else { return false };
    if n1.cross(n2).length() > 1e-9 {
        return false;
    }
    let d = c2 - c1;
    let side = (d - n1 * d.dot(n1)).length();
    side >= r1.max(r2) * (1.0 - 1e-9)
}

fn loft_names(ev: &EvalCtx, sections: &[Section], res: &k::OpResult, caps: bool) -> Vec<Name> {
    let mut roles = BTreeMap::new();
    // Each cap from the profile it was made of (along a path the start cap is the path's first profile, live
    // c2-loft-paths-guides' Loft 4).
    if caps {
        for r in res.history.records.iter().filter(|r| r.output_kind == ShapeType::Face) {
            let Some(p) = sections.get(r.arg as usize).and_then(|s| s.profile.as_ref()) else { continue };
            match r.relation {
                k::Relation::First => roles.insert(r.output_index, Role::CapStart(Some(p.key.clone()))),
                k::Relation::Last => roles.insert(r.output_index, Role::CapEnd(Some(p.key.clone()))),
                _ => None,
            };
        }
    }
    let mut recs: Vec<&k::HistoryRecord> = res.history.records.iter().filter(|r| r.input_kind == ShapeType::Edge && r.relation == k::Relation::Generated && r.output_kind == ShapeType::Face).collect();
    recs.sort_by_key(|r| (r.arg, r.input_index));
    for r in recs {
        if let Some(src) = sections.get(r.arg as usize).and_then(|s| s.profile.as_ref()).and_then(|p| p.edge_sources.get(r.input_index as usize)) {
            roles.entry(r.output_index).or_insert_with(|| Role::Side(src.clone()));
        }
    }
    let empty = crate::naming::ShapeNames::default();
    ev.name_result(&[&empty], &res.history, &res.shape, &roles, None)
}

/// A thin loft's wall `t_out` outward and `t_in` inward of a one-face loft sheet between two planar profiles, along
/// the face's normals, cut to the profiles' planes; None when the sheet isn't one face or the cut leaves no one solid.
fn two_sided_loft_wall(sheet: &Shape, profiles: &[Shape], t_out: f64, t_in: f64) -> Option<Shape> {
    let [face] = sheet.faces().try_into().ok()?;
    let (p0, p1) = (profiles[0].find_plane(1e-6).ok()??, profiles[1].find_plane(1e-6).ok()??);
    let q = profiles[0].vertices().first()?.vertex_point().ok()?;
    let out = q - profiles[0].centroid().ok()?;
    let (a, b) = if face.normal_at_point(q).ok()?.dot(out) > 0.0 { (t_out, t_in) } else { (t_in, t_out) };
    let ext = k::extend_face(&face, 10.0 * (t_out + t_in) + 1e-3).ok()?;
    let mut body = k::thicken(&ext, a, b).ok()?.shape;
    let up = p0.normal * p0.normal.dot(p1.origin - p0.origin).signum();
    let tol = 1e-7 * (1.0 + (p1.origin - p0.origin).length());
    for (o, keep_above) in [(p0.origin, true), (p1.origin, false)] {
        let x = if up.cross(DVec3::X).length() > 0.1 { DVec3::X } else { DVec3::Y };
        let pieces = k::split_by_plane(&body, &k::Plane::new(o, up, up.cross(x).normalize())).ok()?.shape.solids();
        let kept: Vec<Shape> = pieces.into_iter().filter(|s| s.centroid().is_ok_and(|c| ((c - o).dot(up) > tol) == keep_above)).collect();
        let [one] = kept.try_into().ok()?;
        body = one;
    }
    body.is_valid().then_some(body)
}

pub fn loft(ev: &mut EvalCtx) -> FResult<()> {
    let body_type = ev.enum_("bodyType").to_string();
    let solid = body_type == "SOLID";
    let sections = if solid {
        loft_sections(ev, ev.params.array("sheetProfilesArray"), "sheetProfileEntities", false)?
    } else {
        loft_sections(ev, ev.params.array("wireProfilesArray"), "wireProfileEntities", true)?
    };
    // Live L15: no profile marks the field; one profile has its own text.
    if sections.is_empty() {
        // std loft.fs: the profiles field of the creation type.
        return crate::regen::eval::err_at(if solid { &["sheetProfilesArray"] } else { &["wireProfilesArray"] }, "Select profiles in order from start to finish.");
    }
    if sections.len() < 2 {
        return err("Select at least two profiles, a closed guide curve or a closed path.");
    }
    if sections[1..sections.len() - 1].iter().any(|s| s.profile.is_none()) {
        return err("Point profiles can only exist as first or last profiles.");
    }
    let shapes: Vec<Shape> = sections.iter().map(|s| s.shape.clone()).collect();
    // loft.fs guides (live "psb (10-24 f)").
    let guide_refs: Vec<Reference> = if ev.bool("addGuides") { ev.params.array("guidesArray").iter().flat_map(|g| g.query("guideEntities").to_vec()).collect() } else { Vec::new() };
    if ev.bool("addGuides") && ev.params.array("guidesArray").iter().any(|g| g.query("guideEntities").is_empty()) {
        // Live errors-1123 loft guides-empty (a guide with its box empty): the loft builds, with this info; none yet
        // (Guides just ticked, lf115-guides) says nothing.
        ev.infos.push("Some selections could not be used as guides, check that selections are not construction entities.".into());
    }
    if !guide_refs.is_empty() {
        let guides = wires_from(&resolve_curves(ev, &guide_refs)?)?;
        guide_conditions(ev, &shapes)?;
        // Start / end conditions with guides (live core q-guided-loft e / f): the condition sets the surface's tangent
        // plane along the profile; a guide leaving the profile out of it conflicts.
        let vals = ev.params;
        let normal = |s: &Section| s.profile.as_ref().map(|p| p.frame.normal).or(s.point_normal);
        let (first, last) = (&sections[0], &sections[sections.len() - 1]);
        // (Match tangent / curvature only to a point, below; elsewhere it is left free with a warning.)
        let to_point = !solid && sections.len() == 2 && sections[0].profile.is_some() && sections[1].profile.is_none();
        let adjacent = to_point.then_some("adjacentFacesStart");
        let mut start = loft_end(ev, vals, ["startCondition", "startMagnitude", "startDirection"], adjacent, &first.shape, normal(first), "start")?;
        let end = loft_end(ev, vals, ["endCondition", "endMagnitude", "endDirection"], None, &last.shape, normal(last), "end")?;
        let profile_refs = ev.params.array("wireProfilesArray").first().map(|i| i.query("wireProfileEntities").to_vec()).unwrap_or_default();
        let chosen = ev.query("adjacentFacesStart").to_vec();
        let start_faces = match_faces(ev, &mut start, &chosen, &profile_refs)?;
        guides_leave_within(&first.shape, &guides, start)?;
        guides_leave_within(&last.shape, &guides, end)?;
        // From an open profile to a point between two guides from its ends (live core q-singularity-loft-1119,
        // c2-surf-workshop-singularities' Problem loft): live's Coons face, Default or Normal to profile (magnitude 1)
        // at the profile, the guides' conditions as live's. Other conditions there aren't live's yet: as before.
        if !solid
            && let [from, to] = sections.as_slice()
            && from.profile.is_some()
            && to.profile.is_none()
            && from.shape.is_closed().is_ok_and(|c| !c)
            && matches!(end, k::LoftEnd::Free)
        {
            // Match tangent: live's face 0.12% off (c2-surf-workshop-singularities' Loft 3, core singularities-loft3-1129).
            let start_normal = match &start {
                k::LoftEnd::Free => Some(None),
                k::LoftEnd::AlongDirection(m, n) if ev.is("startCondition", "NORMAL_TO_PROFILE") && (m - 1.0).abs() < 1e-9 => Some(Some(n)),
                k::LoftEnd::Match(m, _) if (m - 1.0).abs() < 1e-9 => Some(None),
                _ => None,
            };
            let mut each = Vec::new();
            for g in ev.params.array("guidesArray") {
                if let Some(w) = wires_from(&resolve_curves(ev, g.query("guideEntities"))?)?.into_iter().next() {
                    each.push((w, !matches!(g.enum_("guideDerivativeType"), "DEFAULT" | "")));
                }
            }
            if let Some(start_normal) = start_normal
                && each.len() == 2
            {
                let apex = to.shape.vertex_point()?;
                let (wires, conditions): (Vec<Shape>, Vec<bool>) = each.into_iter().unzip();
                let shape = k::loft_to_point(&from.shape, apex, &wires, start_normal.copied(), &start_faces, &conditions, matches!(start, k::LoftEnd::Match(_, true))).map_err(guided_error)?;
                let names = name_new(ev, &shape);
                return super::bshared::surface_result(ev, NamedShape::new(shape, names));
            }
        }
        if matches!(start, k::LoftEnd::Match(..)) && !ev.warnings.iter().any(|w| w.starts_with("Match")) {
            ev.warnings.push("Match tangent / Match curvature conditions are not supported yet and were ignored".into());
        }
        // Surface lofts of open profiles (live "psb (10-26 c)"): Trim guides
        // and Trim profiles. A point ends them only after more than one open profile (c2-surf-workshop-loft's "Loft -
        // With guide"; after one, c2-surf-workshop-singularities' Problem loft came out 2678.7 mm² there, live 3425.0).
        let last_point = |i: usize, s: &Shape| shapes.len() > 2 && i + 1 == shapes.len() && s.shape_type() == ShapeType::Vertex;
        let open = !solid
            && shapes.iter().enumerate().all(|(i, s)| last_point(i, s) || (s.shape_type() != ShapeType::Face && s.is_closed().is_ok_and(|c| !c)));
        // (Through more than two profiles only without end conditions: they aren't applied there yet. A guide's
        // derivative doesn't shape live's face there: c2-surf-workshop-pipe's Loft, the same poles with None or Normal
        // to guide at any magnitude, live2 q-pipe-loft-1119.)
        let ends = !ev.is("startCondition", "DEFAULT") || !ev.is("endCondition", "DEFAULT");
        if open && shapes.len() > 2 && ends {
            return err("Loft guides with more than two profiles are not supported yet");
        }
        let shape = if open {
            k::loft_guided_open(&shapes, &guides, ev.bool("trimGuidesByProfiles"), ev.bool("trimProfiles")).map_err(guided_error)?
        } else if shapes.len() > 2 && !solid {
            // Each guide on its own: guides meeting at a point profile chain into one wire.
            let mut each = Vec::new();
            for g in ev.params.array("guidesArray") {
                each.extend(wires_from(&resolve_curves(ev, g.query("guideEntities"))?)?);
            }
            loft_guided(&shapes, &each, solid)?
        } else {
            loft_guided(&shapes, &guides, solid)?
        };
        let names = name_new(ev, &shape);
        if !solid {
            // std loft.fs: a surface Add joins the surfaces it meets, a solid where they close (makeSolid).
            return super::bshared::surface_result(ev, NamedShape::new(shape, names));
        }
        let op = ev.enum_("operationType").to_string();
        let scope = super::extrude::scope(ev);
        return ev.apply_operation(vec![NamedShape::new(shape, names)], &op, scope, BodyKind::Solid);
    }
    let mut opts = k::LoftOptions { solid, closed: ev.bool("makePeriodic"), periodic: ev.bool("makePeriodic"), ..Default::default() };
    // loft.fs createProfileConditions ("End conditions" is only a group
    // header: the conditions apply whether it's open or not).
    let vals = ev.params;
    let normal = |s: &Section| s.profile.as_ref().map(|p| p.frame.normal).or(s.point_normal);
    let (first, last) = (&sections[0], &sections[sections.len() - 1]);
    opts.start = loft_end(ev, vals, ["startCondition", "startMagnitude", "startDirection"], Some("adjacentFacesStart"), &first.shape, normal(first), "start")?;
    opts.end = loft_end(ev, vals, ["endCondition", "endMagnitude", "endDirection"], Some("adjacentFacesEnd"), &last.shape, normal(last), "end")?;
    let (sheet, wire) = (ev.params.array("sheetProfilesArray"), ev.params.array("wireProfilesArray"));
    let (items, profile_id) = if sheet.is_empty() { (wire, "wireProfileEntities") } else { (sheet, "sheetProfileEntities") };
    let profile_refs = |i: Option<&ParamValues>| i.map(|v| v.query(profile_id).to_vec()).unwrap_or_default();
    let (first_refs, last_refs) = (profile_refs(items.first()), profile_refs(items.last()));
    let (chosen_start, chosen_end) = (ev.query("adjacentFacesStart").to_vec(), ev.query("adjacentFacesEnd").to_vec());
    opts.start_faces = match_faces(ev, &mut opts.start, &chosen_start, &first_refs)?;
    opts.end_faces = match_faces(ev, &mut opts.end, &chosen_end, &last_refs)?;
    if sections.len() > 2 && [opts.start, opts.end].iter().any(|e| matches!(e, k::LoftEnd::Match(_, true))) {
        ev.warnings.push("Match curvature conditions across more than two profiles are applied as Match tangent".into());
    }
    opts.squared_start_rule = feature_version(ev.params.text("asVersion")).is_some_and(|v| v < LOFT_START_RULE_VERSION);
    // loft.fs Path (live "psb (10-24 f)"): the loft runs through Section
    // count sections taken along the path; it needn't touch the profiles.
    if ev.bool("addSections") && !ev.query("spine").is_empty() {
        let edges = resolve_curves(ev, ev.query("spine"))?;
        let wires = wires_from(&edges)?;
        let [spine] = wires.as_slice() else { return crate::regen::eval::err_at(&["spine"], "Loft path must be a contiguous set of curves.") };
        // A closed path round three or more profiles closes the loft back to its first (live
        // c2-loft-guide-curves-wave-washer's Loft 1: four profiles round a wave, a ring, Make periodic off).
        opts.closed |= sections.len() > 2 && spine.is_closed().unwrap_or(false);
        opts.path = Some((spine.clone(), ev.integer("sectionCount")?.max(1) as usize));
    }
    // Onshape's LOFT_DIRECTION_ERROR: closed profiles all in one plane, with no path to run along (live err18: a circle
    // and a square both sketched on Top). Open ones loft across that plane (c2-surf-intro-boundary's source's Loft 3: the
    // car's rear panel between two edges in y = 254 mm).
    let closed = |s: &Shape| s.shape_type() == ShapeType::Face || s.is_closed().unwrap_or(true);
    if opts.path.is_none() && sections.iter().all(|s| s.profile.is_some()) && shapes.iter().any(closed) && Shape::compound(&shapes).find_plane(1e-7)?.is_some() {
        return err("Could not determine loft direction.");
    }
    // Onshape's LOFT_CONNECTION_MATCHING: every connection needs a point on
    // each profile (point profiles excepted).
    if ev.bool("matchConnections") {
        for c in ev.params.array("connections") {
            // (A connection with nothing picked matches nothing: live builds the loft, c2-rings-loft's Loft 1.)
            if c.query("connectionEntities").is_empty() {
                continue;
            }
            let pts: Vec<DVec3> = c.query("connectionEntities").iter().filter_map(|r| ev.resolve_vertex_point(r).or_else(|| connection_edge_point(ev, c, r))).collect();
            let on = |s: &Shape| pts.iter().any(|p| k::make_vertex(*p).and_then(|v| k::distance(&v, s)).is_ok_and(|d| d.distance < 1e-6));
            if shapes.iter().any(|s| s.shape_type() != ShapeType::Vertex && !on(s)) {
                return crate::regen::eval::err_at(&["connections"], "Select a point on each profile to define a connection.");
            }
        }
    }
    // Match connections: each connection's point on each profile. One sets
    // where the profiles start; several split the profiles and are lofted
    // connection to connection.
    if ev.bool("matchConnections") {
        // std's connection manipulators (addLinearManipulatorForConnection): one per edge of each connection, keyed
        // "connection,edge", at its point along its tangent; a drag moves the edge's parameter (loftLinearManipulator).
        for (ci, c) in vals.array("connections").iter().enumerate() {
            let ts = connection_parameters(c);
            for (j, q) in c.query("connectionEdgeQueries").iter().enumerate() {
                if let Some((base, direction)) = connection_edge(ev, q).and_then(|e| edge_at(&e, ts.get(j).copied().unwrap_or(0.5))) {
                    use crate::display::FeatureManipulator as M;
                    ev.manipulators.push((format!("{ci},{j}"), M::Linear { base, direction, offset: 0.0, min: f64::NEG_INFINITY, max: f64::INFINITY, secondary: false, tangential: false, primary: None }));
                }
            }
        }
        let mut all = Vec::new();
        for c in ev.params.array("connections") {
            let pts: Vec<DVec3> = c.query("connectionEntities").iter().filter_map(|r| ev.resolve_vertex_point(r).or_else(|| connection_edge_point(ev, c, r))).collect();
            if pts.is_empty() {
                continue;
            }
            let mut on = vec![DVec3::NAN; shapes.len()];
            for (si, s) in shapes.iter().enumerate() {
                if s.shape_type() == ShapeType::Vertex {
                    continue;
                }
                let best = pts.iter().filter_map(|p| k::make_vertex(*p).ok().and_then(|v| k::distance(&v, s).ok()).map(|d| (*p, d.distance))).min_by(|a, b| a.1.total_cmp(&b.1));
                if let Some((p, d)) = best
                    && d < 1e-6
                {
                    on[si] = p;
                }
            }
            all.push(on);
        }
        if all.len() == 1 {
            opts.start_points = all.pop();
        } else {
            opts.connections = all;
        }
    }
    if oblique_circles(&shapes) {
        return err("Current selections would create a self-intersecting body.");
    }
    let res = k::loft(&shapes, &opts).map_err(|_| fe(LOFT_FAILED))?;
    if solid && res.shape.count(ShapeType::Solid) == 0 {
        return err(LOFT_FAILED);
    }
    let names = loft_names(ev, &sections, &res, solid);
    if body_type == "THIN" {
        // Thin loft: the lofted surface (through the wire profiles) is
        // thickened by thickness 1 / 2 (Flip wall swaps the sides).
        let (t1, t2) = super::thin::thicknesses(ev)?;
        // Live (behaviours "skasm (2026-10-31, P2 feature-sweep Loft 8)"):
        // Trim ends can't trim a wall on both sides of the loft surface, nor
        // a loft through more than two profiles.
        // (One smooth face between two profiles: the wall normal to it, either or both sides, trimmed to the profiles'
        // planes, live lf115-thin-two: circles r 30 and 20, 2 out and 1 in, 29245.5378 mm³, 4 faces.)
        if ev.bool("trimEnds")
            && shapes.len() == 2
            && let Some(wall) = two_sided_loft_wall(&res.shape, &shapes, t1, t2)
        {
            let names = super::helpers_a::name_new(ev, &wall);
            let op = ev.enum_("operationType").to_string();
            let scope = super::extrude::scope(ev);
            return ev.apply_operation(vec![NamedShape::new(wall, names)], &op, scope, BodyKind::Solid);
        }
        if ev.bool("trimEnds") && ((t1 > 0.0 && t2 > 0.0) || shapes.len() > 2) {
            return err(THIN_TRIM_FAILED);
        }
        // Closed planar profiles: the wall between each profile and its
        // offset, lofted (the outer loops' loft less the inner ones'), as a
        // thin extrude builds its wall. Live 1668 (i): two 4 × 4 squares, the
        // default 5 mm outwards → 3600 mm³, 10 faces; thickening the lofted
        // tube creased at its corners (16 faces, 1137 mm³).
        if shapes.len() >= 2 && shapes.iter().all(super::thin::closed_planar_wire) {
            let failed = || fe("Failed to thicken lofted body, check thickness.");
            // Outward, two profiles: the lofted surface offset along its normals, its faces mitred, cut by the
            // profiles' planes with Trim ends (the default), as live (a): 1370.10 mm³, 10 faces (the profiles'
            // offsets lofted below were 0.15 % over); without, ending at the profiles with caps ruled to the
            // offset (live (b): 1368.57, 16 faces, the top past its plane). The kernel takes ruled faces turning
            // outward about the profiles' axis; anything else is built as before.
            // (With Thickness 2 (no Trim ends), the inside moved in along the normals as well: live (c).)
            let trim = ev.bool("trimEnds");
            // (Flipped, the wall all inside (t1 0): Trim ends can't trim it where it pokes past a profile's plane,
            // live 1728 (a), square → Ø16; between two equal squares it doesn't, live 1668 (i): built as below. Without
            // Trim ends, the loft's faces are the outside, the inside offset in.)
            if trim
                && t1 == 0.0
                && t2 > 0.0
                && let (Ok(Some(p0)), Ok(Some(p1))) = (shapes[0].find_plane(1e-6), shapes[shapes.len() - 1].find_plane(1e-6))
                && let Ok(wall) = k::thicken_loft_out(&res.shape, 0.0, t2, &p0, &p1, false)
            {
                // Past the planes: below the first (away from the last) or above the last.
                let up = p0.normal * p0.normal.dot(p1.origin - p0.origin).signum();
                let tol = 1e-9 + 1e-9 * (p1.origin - p0.origin).length();
                let out = wall.shape.vertices().iter().filter_map(|v| v.vertex_point().ok()).any(|p| (p - p0.origin).dot(up) < -tol || (p - p1.origin).dot(up) > tol);
                if out {
                    return err(THIN_TRIM_FAILED);
                }
            }
            // (Through more profiles, without Trim ends: live (d).)
            if (t1 > 0.0 || t2 > 0.0) && (t2 == 0.0 || !trim) && (shapes.len() == 2 || !trim)
                && let (Ok(Some(p0)), Ok(Some(p1))) = (shapes[0].find_plane(1e-6), shapes[shapes.len() - 1].find_plane(1e-6))
                && let Ok(wall) = k::thicken_loft_out(&res.shape, t1, t2, &p0, &p1, trim)
                && wall.shape.count(ShapeType::Solid) == 1
            {
                // (A loft of flat sides walled by planes: its straight edges lines, as live's.)
                let flat = res.shape.faces().iter().all(|f| matches!(f.face_surface(), Ok(k::Surface::Plane(_))));
                let wall = if flat { k::straighten_edges(&wall.shape, 1e-9).ok().filter(|s| s.count(ShapeType::Face) == wall.shape.count(ShapeType::Face) && s.is_valid()).unwrap_or(wall.shape) } else { wall.shape };
                let names = super::helpers_a::name_new(ev, &wall);
                let tools = vec![NamedShape::new(wall, names)];
                let op = ev.enum_("operationType").to_string();
                let scope = super::extrude::scope(ev);
                return ev.apply_operation(tools, &op, scope, BodyKind::Solid);
            }
            let (mut outer, mut inner) = (Vec::new(), Vec::new());
            // (Between two polygons on planar sides, each side's wall offset along its normal, ruled: live's lines.)
            let normal = if shapes.len() == 2 { shapes.iter().map(|s| super::thin::normal_wall_loops(s, &res.shape, t1, t2)).collect::<Option<Vec<_>>>() } else { None };
            let ruled = normal.is_some();
            if let Some(loops) = normal {
                (outer, inner) = loops.into_iter().unzip();
            } else {
                for s in &shapes {
                    let (o, i) = super::thin::wall_loops(s, t1, t2).map_err(|_| failed())?;
                    outer.push(o);
                    inner.push(i);
                }
            }
            let solid_opts = k::LoftOptions { solid: true, ruled: ruled || opts.ruled, ..opts.clone() };
            let o = k::loft(&outer, &solid_opts).map_err(|_| failed())?.shape;
            let i = k::loft(&inner, &solid_opts).map_err(|_| failed())?.shape;
            let wall = k::boolean(k::BooleanOp::Cut, &[o], &[i], &k::BooleanOptions::default()).map_err(|_| failed())?.shape;
            if wall.count(ShapeType::Solid) == 0 {
                return Err(failed());
            }
            // (The ruled loft's straight edges are B-splines: lines, as live's.)
            let wall = if ruled { k::straighten_edges(&wall, 1e-9).ok().filter(|s| s.count(ShapeType::Face) == wall.count(ShapeType::Face) && s.is_valid()).unwrap_or(wall) } else { wall };
            let names = super::helpers_a::name_new(ev, &wall);
            let tools = vec![NamedShape::new(wall, names)];
            let op = ev.enum_("operationType").to_string();
            let scope = super::extrude::scope(ev);
            return ev.apply_operation(tools, &op, scope, BodyKind::Solid);
        }
        // Open planar profiles: each profile's wall loop (its offsets and
        // end caps, as a thin extrude), the loops lofted as solids corner to
        // corner (an L-shaped chain's creased sheet thickened wrongly).
        if shapes.len() >= 2 && shapes.iter().all(|s| s.shape_type() == ShapeType::Wire) {
            let failed = || fe("Failed to thicken lofted body, check thickness.");
            let mut loops = Vec::new();
            let mut starts = Vec::new();
            // The sides are taken about the first profile's sketch normal.
            let mut reference = ev.params.array("wireProfilesArray").first().and_then(|item| {
                item.query("wireProfileEntities").iter().find_map(|r| match r {
                    Reference::SketchEntity { sketch, .. } | Reference::Sketch(sketch) => ev.ctx.sketch(*sketch).map(|s| s.frame.normal),
                    _ => None,
                })
            });
            for s in &shapes {
                match super::thin::open_wall_loop(s, reference, t1, t2).map_err(|_| failed())? {
                    Some((l, start, n)) => {
                        reference.get_or_insert(n);
                        loops.push(l);
                        starts.push(start);
                    }
                    None => break,
                }
            }
            if loops.len() == shapes.len() {
                let solid_opts = k::LoftOptions { solid: true, start_points: Some(starts), ..opts.clone() };
                let wall = k::loft(&loops, &solid_opts).map_err(|_| failed())?.shape;
                if wall.count(ShapeType::Solid) == 0 || !wall.is_valid() {
                    return Err(failed());
                }
                let names = super::helpers_a::name_new(ev, &wall);
                let tools = vec![NamedShape::new(wall, names)];
                let op = ev.enum_("operationType").to_string();
                let scope = super::extrude::scope(ev);
                return ev.apply_operation(tools, &op, scope, BodyKind::Solid);
            }
        }
        let inp = ThickenInput {
            shape: res.shape.clone(),
            face_sources: names.iter().map(|n| Source::Topo(n.clone())).collect(),
            edge_sources: crate::regen::eval::names_for(&res.shape, names.clone()).edges.iter().map(|n| Source::Topo(n.clone())).collect(),
            group: None,
        };
        let th = k::thicken(&res.shape, t1, t2).map_err(|_| fe("Failed to thicken lofted body, check thickness."))?;
        if th.shape.count(ShapeType::Solid) == 0 {
            return err("Could not create loft with given information. Check profile order, guide/profile intersections or end conditions.");
        }
        let names = thicken_names(ev, &inp, &th.shape, t1.max(t2));
        let tools = vec![NamedShape::new(th.shape, names)];
        let op = ev.enum_("operationType").to_string();
        let scope = super::extrude::scope(ev);
        return ev.apply_operation(tools, &op, scope, BodyKind::Solid);
    }
    let tool = NamedShape::new(res.shape, names);
    if solid {
        let op = ev.enum_("operationType").to_string();
        let scope = super::extrude::scope(ev);
        ev.apply_operation(vec![tool], &op, scope, BodyKind::Solid)
    } else {
        // std loft.fs: a surface Add joins the surfaces it meets, a solid where they close (makeSolid).
        super::bshared::surface_result(ev, tool)
    }
}

/// A loft connection's point on edge `r`: std's connectionEdgeParameters (kept by its editing logic and its
/// connection manipulators, in step with connectionEdgeQueries) give where along the edge, in the curve's
/// parameter (loft.fs: arcLengthParameterization false), along the edge's direction; an edge without one is at
/// std's default, the middle (EDGE_INTERIOR_PARAMETER_BOUNDS[1]).
fn connection_edge_point(ev: &EvalCtx, c: &ParamValues, r: &Reference) -> Option<DVec3> {
    let edge = connection_edge(ev, r)?;
    let at = c.query("connectionEdgeQueries").iter().position(|q| q == r || connection_edge(ev, q).is_some_and(|e| e.is_same(&edge)));
    let t = at.and_then(|j| connection_parameters(c).get(j).copied()).unwrap_or(0.5);
    edge_at(&edge, t).map(|(p, _)| p)
}

/// A connection's edge: a part's or a sketch's.
fn connection_edge(ev: &EvalCtx, r: &Reference) -> Option<Shape> {
    if let Some(&(bi, ei)) = ev.resolve_edges(std::slice::from_ref(r)).first() {
        return ev.edge_shape(bi, ei).ok();
    }
    if matches!(r, Reference::SketchEntity { .. }) {
        return resolve_curves(ev, std::slice::from_ref(r)).ok()?.into_iter().next().map(|e| e.shape);
    }
    None
}

/// The point and tangent at std parameter `t` (0..1 along the edge's direction, in its curve's parameter) of `edge`.
fn edge_at(edge: &Shape, t: f64) -> Option<(DVec3, DVec3)> {
    let i = edge.edge_info().ok()?;
    let t = t.clamp(0.0, 1.0);
    let t = if edge.orientation() == k::Orientation::Reversed { 1.0 - t } else { t };
    let u = i.first_param + (i.last_param - i.first_param) * t;
    Some((edge.point_at(u).ok()?, edge.tangent_at(u).ok()?))
}

/// A loft connection's connectionEdgeParameters (stored as "fs:" and a JSON array of numbers).
pub(crate) fn connection_parameters(c: &ParamValues) -> Vec<f64> {
    let Some(ParamValue::Text(t)) = c.get("connectionEdgeParameters") else { return Vec::new() };
    t.strip_prefix("fs:").and_then(|j| serde_json::from_str::<Vec<f64>>(j).ok()).unwrap_or_default()
}

// ------------------------------------------------------------------ thicken

/// A face set to thicken with the persistent sources of its faces/edges.
struct ThickenInput {
    shape: Shape,
    face_sources: Vec<Source>,
    edge_sources: Vec<Source>,
    /// Faces of one body picked together: their slabs become one part.
    group: Option<usize>,
}

pub fn thicken(ev: &mut EvalCtx) -> FResult<()> {
    let refs = ev.query("entities");
    if refs.is_empty() {
        return crate::regen::eval::err_at(&["entities"], "Select surfaces or faces to thicken.");
    }
    let (mut t1, mut t2) = if ev.bool("midplane") {
        let t = ev.length("thickness")? * 0.5;
        (t, t)
    } else {
        (ev.length("thickness1")?, ev.length("thickness2")?)
    };
    if ev.bool("oppositeDirection") && !ev.bool("midplane") {
        std::mem::swap(&mut t1, &mut t2);
    }
    // Live L19: both thicknesses 0 fail with this text, no field and no input drawn failing.
    if t1 + t2 <= 0.0 {
        return Err(crate::regen::eval::FeatureError::invalid_input("Invalid input selections."));
    }
    let mut inputs: Vec<ThickenInput> = Vec::new();
    let mut consumed: Vec<BodyId> = Vec::new();
    // Faces picked per body: one body's faces are thickened together (live
    // L17: two adjacent faces give one part), and a surface is used up only
    // when all of its faces are (L16).
    let mut picked: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    // Corner fills of each body's picked faces (by body).
    let mut fills: Vec<(usize, Shape)> = Vec::new();
    let regions = refs.iter().any(|r| matches!(r, Reference::SketchRegion { .. }));
    for r in refs {
        match r {
            Reference::SketchRegion { .. } => {
                for p in ev.profiles(std::slice::from_ref(r))? {
                    inputs.push(ThickenInput { face_sources: vec![p.key.clone()], edge_sources: p.edge_sources.clone(), shape: p.shape, group: None });
                }
            }
            Reference::Face(_) => {
                for (bi, fi) in ev.resolve_faces(std::slice::from_ref(r)) {
                    let v = picked.entry(bi).or_default();
                    if !v.contains(&fi) {
                        v.push(fi);
                    }
                }
            }
            Reference::Body(id) => {
                if let Some(b) = ev.ctx.body(id)
                    && b.kind == BodyKind::Surface
                {
                    consumed.push(b.id.clone());
                    inputs.push(ThickenInput {
                        shape: b.shape.clone(),
                        face_sources: b.faces.iter().map(|x| Source::Topo(x.clone())).collect(),
                        edge_sources: b.edges.iter().map(|x| Source::Topo(x.clone())).collect(),
                        group: None,
                    });
                }
            }
            _ => {}
        }
    }
    for (bi, fis) in picked {
        let b = &ev.ctx.bodies[bi];
        let faces: Vec<Shape> = fis.iter().map(|&fi| b.shape.sub_shape(ShapeType::Face, fi)).collect::<k::Result<_>>()?;
        if b.kind == BodyKind::Surface && fis.len() >= b.shape.faces().len() {
            consumed.push(b.id.clone());
        }
        // Several faces of one body make one part (live L17). Each face is
        // thickened, the slabs are fused, and where they part at an edge the
        // corner is filled (corner_fills).
        let group = (fis.len() > 1).then_some(bi);
        if group.is_some() && b.kind == BodyKind::Solid {
            for f in corner_fills(&b.shape, &fis, t1, t2)? {
                fills.push((bi, f));
            }
        }
        for f in faces {
            let n = sub_names(b, &f);
            inputs.push(ThickenInput {
                face_sources: n.faces.iter().map(|x| Source::Topo(x.clone())).collect(),
                edge_sources: n.edges.iter().map(|x| Source::Topo(x.clone())).collect(),
                shape: f,
                group,
            });
        }
    }
    if inputs.is_empty() {
        return err("Select surfaces or faces to thicken.");
    }
    let mut tools: Vec<NamedShape> = Vec::new();
    let mut grouped: BTreeMap<usize, usize> = BTreeMap::new();
    for inp in &inputs {
        // Live's words alone (c2-surf-workshop-singularities' "Thicken failure"); the kernel's reason only in the log.
        // Live errors-1123 th-cyl-in: the selection drawn red.
        let blamed = ev.query("entities").to_vec();
        // Live th122-cyl-flip-10: a cylinder thickened in by its radius fails (OCCT makes it, its axis a seam).
        if inp.shape.faces().iter().any(|f| super::surfaces::offset_past_centre(f, t1) || super::surfaces::offset_past_centre(f, -t2)) {
            ev.error_refs = blamed;
            return err("Failed to thicken all selections.");
        }
        let made = match cone_slab(&inp.shape, t1, t2) {
            Some(slab) => slab,
            None => k::thicken(&inp.shape, t1, t2).map_err(|e| {
                ev.error_refs = blamed.clone();
                log::debug!("Failed to thicken all selections. ({e})");
                crate::regen::eval::FeatureError::new("Failed to thicken all selections.")
            })?.shape,
        };
        if made.count(ShapeType::Solid) == 0 {
            ev.error_refs = blamed;
            return err("Failed to thicken all selections.");
        }
        // A slab holding the picked face itself (one side 0): its own copy, else OCCT's fuse with the part keeps both
        // solids at the face they share (live th122-sphere: the r 10 sphere 5 mm out is one r 15 sphere).
        let shared = made.faces().iter().any(|f| inp.shape.faces().iter().any(|g| g.is_same(f)));
        let shape = if shared { made.tightened(made.max_edge_tolerance().max(1e-7))? } else { made };
        let names = thicken_names(ev, inp, &shape, t1.max(t2));
        let slab = NamedShape::new(shape, names);
        match inp.group.and_then(|g| grouped.get(&g).copied()) {
            Some(ti) => {
                let a = tools[ti].clone();
                let res = k::boolean(k::BooleanOp::Fuse, std::slice::from_ref(&a.shape), std::slice::from_ref(&slab.shape), &k::BooleanOptions::default())?;
                let names = ev.name_result(&[&a.names, &slab.names], &res.history, &res.shape, &BTreeMap::new(), None);
                tools[ti] = NamedShape::new(res.shape, names);
            }
            None => {
                if let Some(g) = inp.group {
                    grouped.insert(g, tools.len());
                }
                tools.push(slab);
            }
        }
    }
    for (bi, fill) in fills {
        let Some(&ti) = grouped.get(&bi) else { continue };
        let a = tools[ti].clone();
        let res = k::boolean(k::BooleanOp::Fuse, std::slice::from_ref(&a.shape), std::slice::from_ref(&fill), &k::BooleanOptions::default())?;
        let empty = crate::naming::ShapeNames::default();
        let names = ev.name_result(&[&a.names, &empty], &res.history, &res.shape, &BTreeMap::new(), None);
        tools[ti] = NamedShape::new(res.shape, names);
    }
    // The slabs' and fills' faces on one plane are one face (live L17: 8).
    for t in tools.iter_mut() {
        let un = k::unify_same_domain(&t.shape)?;
        if crate::regen::eval::unify_merged(&t.shape, &un.shape) {
            let before = crate::regen::eval::names_for(&t.shape, t.names.faces.clone());
            let names = ev.name_result(&[&before], &un.history, &un.shape, &BTreeMap::new(), None);
            *t = NamedShape::new(un.shape, names);
        }
    }
    let op = ev.enum_("operationType").to_string();
    let scope = scope_ids(ev);
    if !ev.bool("keepTools") {
        consumed.sort();
        consumed.dedup();
        remove_bodies(ev, &consumed);
    }
    // Each surface's or part's slab a part of its own, overlapping too (c2-surfaces-lofts-projected Thicken 1: two
    // parts); a sketch's regions as an Extrude's.
    if op == "NEW" && !regions {
        return ev.add_new_apart(tools, BodyKind::Solid);
    }
    let scope = ids_to_indices(ev, &scope);
    ev.apply_operation(tools, &op, scope, BodyKind::Solid)
}

/// The corners between the slabs of a body's picked faces `fis` (thickened
/// t1 along their outward normals, t2 against): at a straight edge between two
/// planar picked faces, where the slabs part (a convex edge thickened outward,
/// a concave one inward), the prism between the edge, the slabs' outer edges
/// and the line where their offset planes meet (Onshape's intersection join,
/// live L17: top + front of a 40 × 20 × 10 block, 2 mm: a 40 × 2 × 2 square
/// corner, 2560 mm³ in all).
fn corner_fills(body: &Shape, fis: &[usize], t1: f64, t2: f64) -> FResult<Vec<Shape>> {
    let faces = body.faces();
    let ef = body.edge_faces()?;
    let mut out = Vec::new();
    for (ei, fs) in ef.iter().enumerate() {
        let [a, b] = fs[..] else { continue };
        let (a, b) = (a as usize, b as usize);
        if a == b || !fis.contains(&a) || !fis.contains(&b) {
            continue;
        }
        let (fa, fb) = (&faces[a], &faces[b]);
        if !matches!(fa.face_surface(), Ok(k::Surface::Plane(_))) || !matches!(fb.face_surface(), Ok(k::Surface::Plane(_))) {
            continue;
        }
        let edge = body.sub_shape(ShapeType::Edge, ei)?;
        let info = edge.edge_info()?;
        if !matches!(info.curve, k::Curve::Line { .. }) {
            continue;
        }
        let (e0, e1) = (info.start, info.end);
        let mid = (e0 + e1) * 0.5;
        let (Some((_, n1)), Some((_, n2))) = (face_normal_near(fa, mid), face_normal_near(fb, mid)) else { continue };
        let (n1, n2) = (n1.normalize(), n2.normalize());
        let c = n1.dot(n2);
        if c.abs() > 1.0 - 1e-9 {
            continue;
        }
        let size = (e1 - e0).length().max(1e-9);
        let convex = body.classify_point(mid - (n1 + n2).normalize() * size * 1e-4, 1e-9)? == k::PointClass::Inside;
        for (d, t) in [(1.0, t1), (-1.0, t2)] {
            // The slabs part on the outside of a convex edge, the inside of a concave one.
            if t <= 1e-12 || (d > 0.0) != convex {
                continue;
            }
            let (m1, m2) = (n1 * d, n2 * d);
            let x = e0 + (m1 + m2) * (t / (1.0 + c));
            let pts = [e0, e0 + m1 * t, x, e0 + m2 * t];
            let wire = k::make_polyline(&pts, true)?;
            let face = k::make_face_from_wire(&wire, true)?;
            out.push(k::extrude(&face, e1 - e0)?.shape);
        }
    }
    Ok(out)
}

/// Geometric naming for thicken: faces on the input are start caps, faces
/// parallel to it are end caps, the rest are sides of the nearest input edge.
/// A whole cone face up to its apex thickened `t1` along its normal and `t2` against it, as live: each offset cone runs
/// to its own apex (live th122-cone-mid: 2 mm each side of a 26.6° cone, the outer apex 2 / sin 26.6° above the cone's),
/// where OCCT's offset leaves the slab open there. The slab is its (radius, height) quadrilateral revolved.
fn cone_slab(sheet: &Shape, t1: f64, t2: f64) -> Option<Shape> {
    let [face] = &sheet.faces()[..] else { return None };
    let k::Surface::Cone { apex, .. } = face.face_surface().ok()? else { return None };
    if !face.vertices().iter().any(|v| v.vertex_point().is_ok_and(|p| p.distance(apex) < 1e-7)) {
        return None;
    }
    let mut circles = face.edges().into_iter().filter_map(|e| match e.edge_info().ok()? {
        k::EdgeInfo { curve: k::Curve::Circle { center, radius, x_dir, .. }, closed: true, .. } => Some((center, radius, x_dir.normalize())),
        _ => None,
    });
    let (Some((c, r, x)), None) = (circles.next(), circles.next()) else { return None };
    let h = apex.distance(c);
    let u = (apex - c) / h;
    // The cone's outward normal in (radius, height); which way the face's normal goes picks the sides.
    let n = DVec2::new(h, r) / r.hypot(h);
    let outward = face.normal_at_point(c + x * r).ok()?.dot(x * n.x + u * n.y) > 0.0;
    let (out, inn) = if outward { (t1, t2) } else { (t2, t1) };
    let base = DVec2::new(r, 0.0);
    let quad = [DVec2::new(0.0, h + out / n.y), base + n * out, base - n * inn, DVec2::new(0.0, h - inn / n.y)];
    if out + inn <= 1e-9 || quad[1].x <= 1e-9 || quad[2].x <= 1e-9 {
        return None;
    }
    let pts: Vec<DVec3> = quad.iter().map(|q| c + x * q.x + u * q.y).collect();
    let wire = k::make_polyline(&pts, true).ok()?;
    let profile = k::make_face(&k::Plane::new(c, x.cross(u), x), &wire, &[]).ok()?;
    k::revolve(&profile, c, u, std::f64::consts::TAU).ok().map(|r| r.shape)
}

fn thicken_names(ev: &EvalCtx, inp: &ThickenInput, out: &Shape, tmax: f64) -> Vec<Name> {
    let in_faces = inp.shape.faces();
    let in_edges = inp.shape.edges();
    let tol = 1e-7_f64.max(tmax * 1e-6);
    let mut roles = BTreeMap::new();
    for (j, f) in out.faces().iter().enumerate() {
        let Some(p) = point_on_face(f) else { continue };
        let Ok(v) = k::make_vertex(p) else { continue };
        let nearest = |shapes: &[Shape]| shapes.iter().enumerate().filter_map(|(i, s)| k::distance(&v, s).ok().map(|d| (i, d.distance))).min_by(|a, b| a.1.total_cmp(&b.1));
        let Some((fi, d)) = nearest(&in_faces) else { continue };
        let src_f = inp.face_sources.get(fi).cloned().unwrap_or(Source::Index(fi as u32));
        if d < tol {
            roles.insert(j as u32, Role::CapStart(Some(src_f)));
            continue;
        }
        let n_out = f.normal_at_point(p).unwrap_or(DVec3::Z);
        let n_in = face_normal_near(&in_faces[fi], p).map(|x| x.1).unwrap_or(DVec3::Z);
        if n_out.dot(n_in).abs() > 0.5 {
            roles.insert(j as u32, Role::CapEnd(Some(src_f)));
        } else if let Some((ei, _)) = nearest(&in_edges) {
            roles.insert(j as u32, Role::Side(inp.edge_sources.get(ei).cloned().unwrap_or(Source::Index(ei as u32))));
        }
    }
    let empty = crate::naming::ShapeNames::default();
    let names = ev.name_result(&[&empty], &k::History::default(), out, &roles, None);
    dedup_names(ev, names)
}

// ------------------------------------------------------------------ enclose

/// The first FeatureScript version whose Loft takes its start magnitude per pole column as 0.9 (c·n) + 0.1 |c|: V414
/// (live 2378's bisection of c2-impeller-loft's Loft Gehäuse over every version: 257,007 mm³ through V413, 263,071
/// from V414; V255 had (0.9 (c·n)² + 0.1 |c|²) / |c|, live 2317).
const LOFT_START_RULE_VERSION: u32 = 414;

/// The version number of Onshape's asVersion text ("V255_HOLE_FEATURE_FIX_ERROR_DISPLAY": 255).
pub(crate) fn feature_version(text: &str) -> Option<u32> {
    let digits: String = text.strip_prefix('V')?.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

fn volume_of(s: &Shape) -> f64 {
    k::volume_properties(s).map(|p| p.mass).unwrap_or(f64::NAN)
}

/// Whether `region` (of volume `vr`) is `part`'s material (`vp`): the same volume, and a point just inside it inside
/// `part`.
fn is_material_of((region, vr): (&Shape, f64), (part, vp): (&Shape, f64)) -> bool {
    let off = (vr - vp).abs();
    if off.is_nan() || off > 1e-6 * vp.abs() {
        return false;
    }
    let Some(f) = region.faces().into_iter().next() else { return false };
    let Some(p) = super::helpers_a::inner_point(&f) else { return false };
    let Ok(n) = f.normal_at_point(p) else { return false };
    let step = region.bounding_box(false).map(|b| (b.max - b.min).length() * 1e-6).unwrap_or(1e-9);
    matches!(part.classify_point(p - n * step, step * 1e-2), Ok(k::PointClass::Inside))
}

pub fn enclose(ev: &mut EvalCtx) -> FResult<()> {
    let refs = ev.query("entities");
    // Live L29: the empty field is marked.
    if refs.is_empty() {
        return crate::regen::eval::err_at(&["entities"], "Select faces, parts, or planes to form a solid.");
    }
    let mut shapes: Vec<Shape> = Vec::new();
    let mut names: Vec<crate::naming::ShapeNames> = Vec::new();
    let mut owners: Vec<BodyId> = Vec::new();
    // A part whose faces are picked stays in the merge scope (std's exclusion subtracts faces from bodies); std deletes
    // the picked faces' parts afterwards, so a part goes only if one of them is still as it was.
    let mut face_owners: Vec<(BodyId, Shape)> = Vec::new();
    for r in refs {
        match r {
            Reference::Body(id) => {
                if let Some(b) = ev.ctx.body(id) {
                    shapes.push(b.shape.clone());
                    names.push(b.shape_names());
                    owners.push(b.id.clone());
                }
            }
            Reference::Face(_) => {
                for (bi, fi) in ev.resolve_faces(std::slice::from_ref(r)) {
                    let b = &ev.ctx.bodies[bi];
                    let f = b.shape.sub_shape(ShapeType::Face, fi)?;
                    names.push(sub_names(b, &f));
                    shapes.push(f.clone());
                    match b.kind {
                        BodyKind::Solid => face_owners.push((b.id.clone(), f)),
                        _ => owners.push(b.id.clone()),
                    }
                }
            }
            // Live L31: sketch regions can be picked.
            Reference::SketchRegion { .. } => {
                for p in ev.profiles(std::slice::from_ref(r))? {
                    shapes.push(p.shape);
                    names.push(Default::default());
                }
            }
            _ => {
                if let Some(frame) = ev.resolve_plane(r) {
                    shapes.push(big_plane_face(ev, &kernel_plane(&frame))?);
                    names.push(Default::default());
                }
            }
        }
    }
    if shapes.is_empty() {
        return crate::regen::eval::err_at(&["entities"], "Select faces, parts, or planes to form a solid.");
    }
    // The kernel's "no solid" is live's L30 text (the three default planes).
    let mut res = k::enclose(&shapes).map_err(|e| fe(if e.to_string().contains("do not enclose a region") { "Selections do not enclose a region." } else { "Failed to create a part from enclosed region." }))?;
    if res.shape.count(ShapeType::Solid) == 0 {
        return err("Selections do not enclose a region.");
    }
    // A region that is a selected part's own material isn't enclosed again: a hollowed part encloses its cavity (live:
    // cf-lighten's Lighten, which encloses its shelled tools to get their insides).
    // (Each volume once, not per region and part: cf-lighten's Lighten.)
    let parts: Vec<(&Shape, f64)> = shapes.iter().filter(|s| s.count(ShapeType::Solid) > 0).map(|s| (s, volume_of(s))).collect();
    let mut solids = res.shape.solids();
    if !parts.is_empty() {
        let empty: Vec<Shape> = solids.iter().filter(|r| {
            let vr = volume_of(r);
            !parts.iter().any(|&p| is_material_of((r, vr), p))
        }).cloned().collect();
        if !empty.is_empty() && empty.len() < solids.len() {
            solids = empty;
            let kept = if solids.len() == 1 { solids[0].clone() } else { Shape::compound(&solids) };
            res = k::OpResult { history: res.history.onto(&res.shape, &kept), shape: kept };
        }
    }
    // Live L31: every enclosed region goes into one part.
    if solids.len() > 1 {
        let fused = k::boolean(k::BooleanOp::Fuse, &solids[..1], &solids[1..], &k::BooleanOptions::default()).map_err(|_| fe("Failed to create a part from enclosed region."))?;
        let un = k::unify_same_domain(&fused.shape)?;
        res = k::OpResult { shape: un.shape, history: res.history };
    }
    let arg_refs: Vec<&crate::naming::ShapeNames> = names.iter().collect();
    let faces = ev.name_result(&arg_refs, &res.history, &res.shape, &BTreeMap::new(), None);
    let faces = rebrand(ev, faces);
    let tools = vec![NamedShape::new(res.shape, faces)];
    let op = ev.enum_("operationType").to_string();
    let scope = scope_ids(ev);
    if !ev.bool("keepTools") {
        owners.sort();
        owners.dedup();
        remove_bodies(ev, &owners);
    }
    let scope = ids_to_indices(ev, &scope);
    ev.apply_operation(tools, &op, scope, BodyKind::Solid)?;
    if !ev.bool("keepTools") {
        let as_was = |a: &Shape, b: &Shape| {
            let (Ok(ba), Ok(bb)) = (a.bounding_box(false), b.bounding_box(false)) else { return false };
            let (Ok(sa), Ok(sb)) = (a.area(), b.area()) else { return false };
            (sa - sb).abs() <= 1e-9 * sa.max(1e-12) && (ba.min - bb.min).abs().max_element() < 1e-9 && (ba.max - bb.max).abs().max_element() < 1e-9
        };
        let mut gone: Vec<BodyId> = face_owners.iter().filter(|(id, f)| ev.ctx.body(id).is_some_and(|b| b.shape.faces().iter().any(|g| as_was(f, g)))).map(|(id, _)| id.clone()).collect();
        gone.sort();
        gone.dedup();
        remove_bodies(ev, &gone);
    }
    Ok(())
}

// ------------------------------------------------------------------ rib

pub fn rib(ev: &mut EvalCtx) -> FResult<()> {
    let refs = ev.query("profiles");
    if refs.is_empty() {
        return crate::regen::eval::err_at(&["profiles"], "Select sketch profiles to create the ribs.");
    }
    // rib.fs applyDraft: the rib's sides drafted about its top edges, pulled
    // back toward the profile (wider into the part) unless opposite.
    let draft = if ev.bool("hasDraft") { Some((ev.angle("draftAngle")?, ev.bool("draftOpposite"))) } else { None };
    let t = ev.length("thickness")?;
    if t <= 0.0 {
        return crate::regen::eval::err_at(&["thickness"], "Error regenerating: a parameter is out of range.");
    }
    let frame = refs
        .iter()
        .find_map(|r| match r {
            Reference::SketchEntity { sketch, .. } | Reference::Sketch(sketch) => ev.ctx.sketch(*sketch).map(|s| s.frame),
            _ => None,
        })
        .ok_or_else(|| crate::regen::eval::FeatureError::at(&["profiles"], "Select sketch profiles to create the ribs."))?;
    let edges = resolve_curves(ev, refs)?;
    let wires = wires_from(&edges)?;
    if wires.is_empty() {
        return crate::regen::eval::err_at(&["profiles"], "Select sketch profiles to create the ribs.");
    }
    let normal = ev.is("ribExtrusionDirection", "NORMAL_TO_SKETCH_PLANE");
    // Parallel to the sketch plane: a closed profile fails first with
    // rib.fs's RIB_ONLY_OPEN_PROFILES (qa RIB-CLOSED-PROFILE-MSG), a chain of
    // several edges on the profiles (live L23/L24).
    if !normal && wires.iter().any(|w| w.is_closed().unwrap_or(false)) {
        return crate::regen::eval::err_at(&["profiles"], "Only open sketch profiles can be used when rib direction is parallel to sketch plane.");
    }
    if !normal && wires.iter().any(|w| w.edges().len() > 1) {
        return crate::regen::eval::err_at(&["profiles"], RIB_FAILED);
    }
    let dir = if ev.bool("oppositeDirection") { -frame.normal } else { frame.normal };
    let mut parts = ev.resolve_bodies(ev.query("parts"));
    parts.retain(|i| ev.ctx.bodies[*i].kind == BodyKind::Solid);
    // Live L22: no Parts is an error, no field marked (the dialog fills
    // Parts when it opens). Ribs saved before that used every part.
    if parts.is_empty() && ev.params.bool("legacyAllParts") {
        parts = (0..ev.ctx.bodies.len()).filter(|i| ev.ctx.bodies[*i].kind == BodyKind::Solid).collect();
    }
    if parts.is_empty() {
        return err("Select parts where the rib will be fitted into.");
    }
    let merge = ev.bool("mergeRibs");
    let (opposite, extend) = (ev.bool("oppositeDirection"), ev.bool("extendProfilesUpToPart"));
    // rib.fs: each profile's rib its own body, cut against all the selected parts at once (one Boolean, each part a
    // tool; c2-genesis-trunk-hanger's Rib 1 ends on the snaps' bosses beside the enclosure), then all of them merged
    // at once (V432_RIB_GROUP_BOOLEANS): crossing ribs each run through the others.
    let shapes: Vec<Shape> = parts.iter().map(|&i| ev.ctx.bodies[i].shape.clone()).collect();
    let mut pieces: Vec<Shape> = Vec::new();
    for w in &wires {
        // Normal to the sketch plane, an open chain is one rib per edge as
        // in rib.fs (each edge of the profiles query is a profile): a leg
        // that only runs along the rim is dropped as excess, the others
        // stay (live L24's L: only its vertical leg, 2 × 8 × 8).
        if normal && w.edges().len() > 1 && !w.is_closed().unwrap_or(false) {
            for e in w.edges() {
                pieces.push(k::make_wire(std::slice::from_ref(&e))?);
            }
        } else {
            pieces.push(w.clone());
        }
    }
    let one = |w: &Shape| {
        if normal && w.edges().len() > 1 {
            rib_normal(&shapes, w, dir, t, draft)
        } else if normal {
            rib_sheet(&shapes, w, dir, None, t, extend, draft)
        } else {
            rib_parallel(&shapes, w, frame.normal, opposite, t, extend, draft)
        }
    };
    // Each profile's rib on its own, in parallel (c2-parting-line-draft-parting-line's Rib 1: 24 profiles), in the
    // profiles' order.
    let outs: Vec<FResult<Vec<Shape>>> = if pieces.len() >= 2 {
        use rayon::prelude::*;
        let (legacy, stop) = (k::kernel_legacy(), k::stop_state());
        pieces.par_iter().map(|w| k::with_stop_state(stop, || k::with_kernel_legacy(legacy.clone(), || one(w)))).collect()
    } else {
        pieces.iter().map(one).collect()
    };
    let mut ribs: Vec<Shape> = Vec::new();
    let mut last_err = None;
    for res in outs {
        match res {
            Ok(r) => ribs.extend(r),
            Err(e) => last_err = Some(e),
        }
    }
    if ribs.is_empty() {
        // Onshape: RIB_PROFILE_FAILED when a profile failed, else RIB_NO_INTERSECTIONS.
        return Err(last_err.filter(|e| e.message != RIB_MISS).unwrap_or_else(|| fe(RIB_MISS)));
    }
    if merge {
        return merge_ribs(ev, &parts, &shapes, ribs);
    }
    // The ribs alone, each its own part where they touch too (rib.fs: one body per profile, no Boolean;
    // c2-genesis-trunk-hanger's Rib 2: five 6-face boxes). Each was cut against the parts already; the cut's seams
    // on its faces go (ours were 12/26/16).
    for (i, shape) in ribs.into_iter().enumerate() {
        let shape = match k::unify_same_domain(&shape) {
            Ok(un) if crate::regen::eval::unify_merged(&shape, &un.shape) => un.shape,
            _ => shape,
        };
        let names = name_new(ev, &shape);
        for (j, p) in crate::regen::eval::split_solids(&shape, &names, Some(ev.feature)).into_iter().enumerate() {
            push_body(ev, BodyId { feature: ev.feature, index: (i * 64 + j) as u32 }, BodyKind::Solid, p.shape, p.names.faces);
        }
    }
    Ok(())
}

/// rib.fs's merge (V432_RIB_GROUP_BOOLEANS, targetsAndToolsNeedGrouping): each rib fused into the parts it touches,
/// parts one rib joins becoming one part (the first of them).
fn merge_ribs(ev: &mut EvalCtx, parts: &[usize], shapes: &[Shape], ribs: Vec<Shape>) -> FResult<()> {
    // One part takes every rib (no distances: c2-parting-line-draft-parting-line's 24 ribs against its part, 2.5 s).
    let boxes: Vec<_> = if shapes.len() > 1 { shapes.iter().map(|s| s.bounding_box(false).ok()).collect() } else { Vec::new() };
    let near = |r: &Shape, j: usize| {
        let (Some(Some(b)), Ok(rb)) = (boxes.get(j), r.bounding_box(false)) else { return false };
        let gap = 1e-6;
        rb.min.cmple(b.max + gap).all() && rb.max.cmpge(b.min - gap).all() && k::distance(r, &shapes[j]).is_ok_and(|d| d.distance < gap)
    };
    let touches: Vec<Vec<usize>> = ribs.iter().map(|r| if shapes.len() == 1 { vec![0] } else { (0..shapes.len()).filter(|&j| near(r, j)).collect() }).collect();
    let mut group: Vec<usize> = (0..shapes.len()).collect();
    let root = |g: &[usize], mut i: usize| {
        while g[i] != i {
            i = g[i];
        }
        i
    };
    for t in &touches {
        for w in t.windows(2) {
            let (a, b) = (root(&group, w[0]), root(&group, w[1]));
            group[a.max(b)] = a.min(b);
        }
    }
    let mut leads: Vec<usize> = (0..shapes.len()).filter(|&j| root(&group, j) == j).collect();
    // From the last part back, so a split part's new pieces don't move the parts still to come.
    leads.sort_by_key(|&j| std::cmp::Reverse(parts[j]));
    let mut gone = Vec::new();
    for lead in leads {
        let mine: Vec<Shape> = ribs.iter().zip(&touches).filter(|(_, t)| t.first().is_some_and(|&j| root(&group, j) == lead)).map(|(r, _)| r.clone()).collect();
        if mine.is_empty() {
            continue;
        }
        let bi = parts[lead];
        let body = ev.ctx.bodies[bi].clone();
        let others: Vec<usize> = (0..shapes.len()).filter(|&j| j != lead && root(&group, j) == lead).collect();
        let empty = crate::naming::ShapeNames::default();
        let (res, names) = if others.is_empty() {
            let fused = k::boolean(k::BooleanOp::Fuse, std::slice::from_ref(&body.shape), &mine, &k::BooleanOptions::default())?;
            let mut trail = RibTrail::new(&body.shape);
            trail.step(&fused.history);
            // The part with its ribs fused in is the merge: its history is the part's faces through the fuse, the rest
            // new (as the fuse of the part with the merged shape gave, 3 s of OCCT a rib in
            // c2-parting-line-draft-parting-line).
            let res = k::OpResult { history: trail.history(&fused.shape), shape: fused.shape };
            let names = ev.name_result(&[&body.shape_names(), &empty], &res.history, &res.shape, &BTreeMap::new(), None);
            (res, names)
        } else {
            let others_bodies: Vec<_> = others.iter().map(|&j| ev.ctx.bodies[parts[j]].clone()).collect();
            let tools: Vec<Shape> = others.iter().map(|&j| shapes[j].clone()).chain(mine.iter().cloned()).collect();
            let res = k::boolean(k::BooleanOp::Fuse, std::slice::from_ref(&body.shape), &tools, &k::BooleanOptions::default())?;
            let own: Vec<_> = std::iter::once(&body).chain(&others_bodies).map(|b| b.shape_names()).collect();
            let args: Vec<&crate::naming::ShapeNames> = own.iter().chain(std::iter::repeat_n(&empty, mine.len())).collect();
            let names = ev.name_result(&args, &res.history, &res.shape, &BTreeMap::new(), None);
            gone.extend(others_bodies.iter().map(|b| b.id.clone()));
            (res, names)
        };
        // Like Parasolid, the rib's faces on the part's surfaces are the
        // part's (live "kern (10-23 23:00)" R1: 11 faces).
        let un = k::unify_same_domain(&res.shape)?;
        let (shape, names) = if crate::regen::eval::unify_merged(&res.shape, &un.shape) {
            let before = crate::regen::eval::names_for(&res.shape, names);
            let names = ev.name_result(&[&before], &un.history, &un.shape, &BTreeMap::new(), None);
            (un.shape, names)
        } else {
            (res.shape, names)
        };
        ev.replace_body(bi, shape, names);
    }
    ev.ctx.bodies.retain(|b| !gone.contains(&b.id));
    // A rib that touches no part stays a part of its own (rib.fs reports BOOLEAN_UNION_NO_OP and keeps it).
    for (i, (r, _)) in ribs.iter().zip(&touches).enumerate().filter(|(_, (_, t))| t.is_empty()) {
        let names = name_new(ev, r);
        push_body(ev, BodyId { feature: ev.feature, index: (i * 64) as u32 }, BodyKind::Solid, r.clone(), names);
    }
    Ok(())
}

/// Onshape's RIB_PROFILE_FAILED / RIB_NO_INTERSECTIONS.
const RIB_FAILED: &str = "Failed to create a rib from a selected profile.";
const RIB_MISS: &str = "None of the ribs intersected a part.";

/// Rib parallel to the sketch plane as rib.fs builds it (live L22): the
/// profile, extended at an end when "Extend profiles to part" is on or when
/// the end sits on a part face it points into, is swept along the rib
/// direction past the part and thickened about the sketch plane; the part
/// splits it, and the pieces that touch the profile but not the far end of
/// the sweep or of an extension are the rib.
/// Where a part's sub-shapes went through Rib's fuses (each step's argument 0 is the shape before it): for each
/// sub-shape now, the part's it comes from and whether it is still the part's own.
struct RibTrail {
    from: std::collections::HashMap<(ShapeType, u32), Vec<(u32, bool)>>,
}

impl RibTrail {
    const KINDS: [ShapeType; 3] = [ShapeType::Face, ShapeType::Edge, ShapeType::Vertex];

    fn new(part: &Shape) -> Self {
        let from = Self::KINDS.iter().flat_map(|&k| (0..part.count(k) as u32).map(move |i| ((k, i), vec![(i, true)]))).collect();
        Self { from }
    }

    fn step(&mut self, h: &k::History) {
        let mut next: std::collections::HashMap<(ShapeType, u32), Vec<(u32, bool)>> = std::collections::HashMap::new();
        for r in h.records.iter().filter(|r| r.arg == 0 && r.input_kind == r.output_kind && matches!(r.relation, k::Relation::Modified | k::Relation::Kept)) {
            let kept = r.relation == k::Relation::Kept;
            for &(p, was) in self.from.get(&(r.input_kind, r.input_index)).into_iter().flatten() {
                next.entry((r.output_kind, r.output_index)).or_default().push((p, was && kept));
            }
        }
        self.from = next;
    }

    /// The fuse of the part (argument 0) with `shape` (argument 1), which holds it.
    fn history(&self, shape: &Shape) -> k::History {
        let rec = |arg: u32, kind: ShapeType, input: u32, kept: bool, output: u32| k::HistoryRecord { arg, input_kind: kind, input_index: input, relation: if kept { k::Relation::Kept } else { k::Relation::Modified }, output_kind: kind, output_index: output };
        let mut records: Vec<k::HistoryRecord> = self.from.iter().flat_map(|(&(kind, out), ps)| ps.iter().map(move |&(p, kept)| rec(0, kind, p, kept, out))).collect();
        records.extend(Self::KINDS.iter().flat_map(|&kind| (0..shape.count(kind) as u32).map(move |j| rec(1, kind, j, true, j))));
        records.sort_by_key(|r| (r.arg, r.input_kind as u8, r.input_index, r.output_index));
        k::History { records }
    }
}

/// rib.fs measures and extends against all the selected parts at once: one part itself, several as a compound.
fn rib_base(parts: &[Shape]) -> Shape {
    match parts {
        [one] => one.clone(),
        _ => Shape::compound(parts),
    }
}

/// rib.fs applyBoolean: the rib less all the selected parts in one Boolean (each part a tool).
fn cut_by_parts(rib: &Shape, parts: &[Shape]) -> FResult<Shape> {
    Ok(k::boolean(k::BooleanOp::Cut, std::slice::from_ref(rib), parts, &k::BooleanOptions::default())?.shape)
}

fn rib_parallel(parts: &[Shape], wire: &Shape, normal: DVec3, opposite: bool, t: f64, extend: bool, draft: Option<(f64, bool)>) -> FResult<Vec<Shape>> {
    let edges = wire.edges();
    let [e] = edges.as_slice() else { return err(RIB_FAILED) };
    let info = e.edge_info()?;
    let (p0, p1) = (e.point_at(info.first_param)?, e.point_at(info.last_param)?);
    let mut dir = normal.cross((p1 - p0).normalize_or_zero());
    if opposite {
        dir = -dir;
    }
    rib_sheet(parts, wire, dir, Some(normal), t, extend, draft)
}

/// rib.fs's rib from one profile curve: the curve, extended at an end when
/// asked or when the end sits on a part face it points into, is extruded
/// along the rib direction `dir` past the part and thickened (about the
/// sketch plane `plane` for a parallel rib, about the surface for a rib
/// normal to the sketch); the part splits it, and the pieces that touch the
/// profile but not the far end of the sweep or of an extension are the rib.
fn rib_sheet(parts: &[Shape], wire: &Shape, dir: DVec3, plane: Option<DVec3>, t: f64, extend: bool, draft: Option<(f64, bool)>) -> FResult<Vec<Shape>> {
    let base = &rib_base(parts);
    let edges = wire.edges();
    let [e] = edges.as_slice() else { return err(RIB_FAILED) };
    let info = e.edge_info()?;
    let (p0, p1) = (e.point_at(info.first_param)?, e.point_at(info.last_param)?);
    let ends = [(p0, -e.tangent_at(info.first_param)?.normalize_or_zero()), (p1, e.tangent_at(info.last_param)?.normalize_or_zero())];
    let (bb, pb) = (base.bounding_box(false)?, wire.bounding_box(false)?);
    // rib.fs calculateLength: the diagonal of the parts and profiles' box.
    let len = (bb.max.max(pb.max) - bb.min.min(pb.min)).length();
    let tol = 1e-7 * (1.0 + len);
    let near = |s: &Shape, p: DVec3| k::make_vertex(p).and_then(|v| k::distance(s, &v)).is_ok_and(|d| d.distance < tol);
    let faces = base.faces();
    // rib.fs endNeedsExtension (V536): an end on a face it points into, an edge's faces too (c2-lora-enclosure-ribs:
    // ribs ending on a boss's top edge run into the boss).
    // Within a micron (its x 35 rib ends 0.61 um short of the wall, which live runs it into).
    let touches = |f: &Shape, p: DVec3| k::make_vertex(p).and_then(|v| k::distance(f, &v)).is_ok_and(|d| d.distance < tol.max(1e-6));
    let needs = |p: DVec3, d: DVec3| faces.iter().any(|f| touches(f, p) && f.normal_at_point(p).is_ok_and(|n| d.dot(n) < -1e-9));
    let mut curves = vec![e.clone()];
    let mut tips = Vec::new();
    for (p, d) in ends {
        if extend || needs(p, d) {
            curves.push(k::make_line(p, p + d * len)?);
            tips.push(p + d * len);
        }
    }
    let mut slab: Option<Shape> = None;
    for c in &curves {
        let face = k::extrude(c, dir * len).map_err(|_| fe(RIB_FAILED))?.shape;
        let s = match plane {
            Some(normal) => k::extrude_symmetric(&face, normal * t),
            None => k::thicken(&face, t * 0.5, t * 0.5),
        }
        .map_err(|_| fe(RIB_FAILED))?
        .shape;
        slab = Some(match slab {
            None => s,
            Some(a) => k::boolean(k::BooleanOp::Fuse, &[a], &[s], &k::BooleanOptions::default()).map_err(|_| fe(RIB_FAILED))?.shape,
        });
    }
    let Some(slab) = slab else { return err(RIB_FAILED) };
    let pieces = cut_by_parts(&slab, parts)?.solids();
    // rib.fs applyBoolean: the part must split the sweep, else no intersection, even where ends on its faces run into
    // it (live "kern (10-23 23:00)" R3: a rib toward a cylinder lying on the plate; depth batch 3's
    // mistake-rib-flipped-misses: the bracket's rib turned away from its corner). Extended to the part by the option
    // and never reaching it, the profile fails (live L22: a rib above an open box).
    if pieces.len() < 2 {
        let short = extend && curves[1..].iter().any(|c| k::distance(c, base).is_ok_and(|d| d.distance > tol));
        return err(if short { RIB_FAILED } else { RIB_MISS });
    }
    let far = p0 + dir * len;
    let mut rib: Vec<Shape> = pieces.into_iter().filter(|s| k::distance(s, e).is_ok_and(|d| d.distance < tol) && !near(s, far) && !tips.iter().any(|q| near(s, *q))).collect();
    if rib.is_empty() {
        return err(RIB_FAILED);
    }
    if let Some((angle, draft_opposite)) = draft {
        rib = draft_rib(parts, &rib, e, |s| rib_sides(s, e, dir, tol), p0, dir, angle, draft_opposite, tol)?;
    }
    Ok(rib)
}

/// A rib piece's thicken caps: the faces along the rib direction beside the
/// profile's interior (not its ends, nor the top and the part's side).
fn rib_sides(piece: &Shape, profile: &Shape, dir: DVec3, tol: f64) -> Vec<Shape> {
    let ends: Vec<DVec3> = profile.vertices().iter().filter_map(|v| v.vertex_point().ok()).collect();
    piece
        .faces()
        .into_iter()
        .filter(|f| {
            let Ok(c) = f.centroid() else { return false };
            let along = f.normal_at_point(c).is_ok_and(|n| n.dot(dir).abs() < 1e-9);
            let Ok(d) = k::make_vertex(c).and_then(|v| k::distance(&v, profile)) else { return false };
            along && !ends.iter().any(|p| (d.point_b - *p).length() < tol)
        })
        .collect()
}

/// rib.fs applyDraft: each rib piece's `caps` drafted by `angle` about the
/// plane through the profile normal to the rib direction `dir` (the rib's
/// top keeps its thickness), pulled along −dir (wider into the part) or
/// +dir when opposite; then split by the part again, keeping what touches
/// the profile (the draft can poke through the part elsewhere).
#[allow(clippy::too_many_arguments)]
fn draft_rib(parts: &[Shape], rib: &[Shape], profile: &Shape, caps: impl Fn(&Shape) -> Vec<Shape>, top: DVec3, dir: DVec3, angle: f64, opposite: bool, tol: f64) -> FResult<Vec<Shape>> {
    let x = if dir.cross(DVec3::X).length() > 0.1 { DVec3::X } else { DVec3::Y };
    let neutral = k::Plane::new(top, dir, dir.cross(x).normalize());
    let pull = if opposite { dir } else { -dir };
    let mut out = Vec::new();
    for piece in rib {
        let faces = caps(piece);
        let drafted = if faces.is_empty() { piece.clone() } else { super::detail_a::draft_robust(piece, &faces, pull, &neutral, angle).map_err(|_| fe(RIB_FAILED))?.shape };
        let cut = cut_by_parts(&drafted, parts)?;
        out.extend(cut.solids().into_iter().filter(|s| k::distance(s, profile).is_ok_and(|d| d.distance < tol)));
    }
    if out.is_empty() {
        return err(RIB_FAILED);
    }
    Ok(out)
}

/// Rib normal to the sketch plane from a closed chain of curves: the profile
/// thickened in-plane, extruded along `dir` up to the part, fused with it.
fn rib_normal(parts: &[Shape], wire: &Shape, dir: DVec3, t: f64, draft: Option<(f64, bool)>) -> FResult<Vec<Shape>> {
    let base = &rib_base(parts);
    let outline = k::offset_wire_2d(wire, t * 0.5, k::JoinType::Arc, false).map_err(|_| fe(RIB_FAILED))?;
    let outline = outline.wires().into_iter().next().unwrap_or(outline);
    let face = k::make_face_from_wire(&outline, true).map_err(|_| fe(RIB_FAILED))?;
    let body = k::extrude_up_to(&face, dir, base, 0.0).map_err(|_| fe(RIB_MISS))?;
    if body.shape.count(ShapeType::Solid) == 0 {
        return err(RIB_MISS);
    }
    let mut ribs = vec![body.shape];
    if let Some((angle, opposite)) = draft {
        let size = (outline.bounding_box(false)?.max - outline.bounding_box(false)?.min).length();
        let tol = 1e-7 * (1.0 + size);
        let top = wire.vertices().first().and_then(|v| v.vertex_point().ok()).unwrap_or_default();
        ribs = draft_rib(parts, &ribs, wire, |s| rib_sides(s, wire, dir, tol), top, dir, angle, opposite, tol)?;
    }
    // (A rib that doesn't reach the part is no rib of it.)
    if !ribs.iter().all(|r| k::distance(r, base).is_ok_and(|d| d.distance < 1e-7 * (1.0 + t))) {
        return err(RIB_MISS);
    }
    Ok(ribs)
}

// ------------------------------------------------------------------ primitives

pub fn cube(ev: &mut EvalCtx) -> FResult<()> {
    let s = ev.length("sideLength")?;
    if s <= 0.0 {
        return crate::regen::eval::err_at(&["sideLength"], "Error regenerating: a parameter is out of range.");
    }
    let shape = k::make_box(&k::Plane::xy(), s, s, s)?;
    let names = name_new(ev, &shape);
    ev.apply_operation(vec![NamedShape::new(shape, names)], "NEW", None, BodyKind::Solid)
}

pub fn sphere(ev: &mut EvalCtx) -> FResult<()> {
    let r = ev.length("radius")?;
    if r <= 0.0 {
        return crate::regen::eval::err_at(&["radius"], "Error regenerating: a parameter is out of range.");
    }
    // std primitives.fs fSphere: no (or a lost) center point is the origin.
    let c = ev.query("center").first().and_then(|q| ev.resolve_vertex_point(q)).unwrap_or(DVec3::ZERO);
    let shape = k::make_sphere(&k::Plane::new(c, DVec3::Z, DVec3::X), r, std::f64::consts::TAU)?;
    let names = name_new(ev, &shape);
    ev.apply_operation(vec![NamedShape::new(shape, names)], "NEW", None, BodyKind::Solid)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A square of half-width `h` at height `z` (mm), as a face.
    fn square(h: f64, z: f64) -> Shape {
        let c = [(-h, -h), (h, -h), (h, h), (-h, h)].map(|(x, y)| DVec3::new(x, y, z) * 1e-3);
        let edges: Vec<Shape> = (0..4).map(|i| k::make_line(c[i], c[(i + 1) % 4]).unwrap()).collect();
        k::make_face_from_wire(&k::make_wire(&edges).unwrap(), true).unwrap()
    }

    /// The live guide arc at corner (sx, sy): through (−10,−10,0),
    /// (−12,−12,10), (−5,−5,end) mirrored by the signs.
    fn guide(sx: f64, sy: f64, end: f64) -> Shape {
        let p = |x: f64, y: f64, z: f64| DVec3::new(sx * x, sy * y, z) * 1e-3;
        k::make_wire(&[k::make_arc_3pts(p(-10.0, -10.0, 0.0), p(-12.0, -12.0, 10.0), p(-5.0, -5.0, end)).unwrap()]).unwrap()
    }

    /// Live "psb (10-24 f) loft and guides" case 4/5: □20 → □10 20 up.
    #[test]
    fn guided_loft_as_live() {
        let shapes = [square(10.0, 0.0), square(5.0, 20.0)];
        let vol = |g: Vec<Shape>| loft_guided(&shapes, &g, true).unwrap().volume().unwrap() * 1e9;
        // Gordon faces with Hermite blending: within 0.2 mm³ of live.
        let one = vol(vec![guide(1.0, 1.0, 20.0)]);
        assert!((one - 5634.73412077918).abs() < 0.2, "{one}");
        let two = vol(vec![guide(1.0, 1.0, 20.0), guide(-1.0, -1.0, 20.0)]);
        assert!((two - 6602.796189766023).abs() < 0.2, "{two}");
        let four = vol(vec![guide(1.0, 1.0, 20.0), guide(-1.0, -1.0, 20.0), guide(1.0, -1.0, 20.0), guide(-1.0, 1.0, 20.0)]);
        assert!((four - 9511.270069510634).abs() < 0.2, "{four}");
        let miss = loft_guided(&shapes, &[guide(1.0, 1.0, 18.0)], true).unwrap_err();
        assert_eq!(miss.message, LOFT_GUIDE_MISS);
    }

    /// Live kern G32 (f): □20 on Top → Ø16 circle 20 up, one guide arc
    /// (10,0,0) → (13,0,10) → (8,0,20): 6379.53965799 mm³, 6 faces (the
    /// circle split in 5 from the guide's end, the guide inside the +x face).
    #[test]
    fn guided_loft_square_to_circle_as_live() {
        let circle = k::make_face_from_wire(&k::make_wire(&[k::make_circle(DVec3::new(0.0, 0.0, 0.02), DVec3::Z, 0.008).unwrap()]).unwrap(), true).unwrap();
        let shapes = [square(10.0, 0.0), circle];
        let g = k::make_wire(&[k::make_arc_3pts(DVec3::new(0.01, 0.0, 0.0), DVec3::new(0.013, 0.0, 0.01), DVec3::new(0.008, 0.0, 0.02)).unwrap()]).unwrap();
        let r = loft_guided(&shapes, &[g], true).unwrap();
        let v = r.volume().unwrap() * 1e9;
        assert_eq!(r.faces().len(), 6);
        assert!((v - 6379.53965799).abs() < 0.2, "{v}");
        // The guided face (live 454.5765529) and a ruled one (298.9130792).
        let mut areas: Vec<f64> = r.faces().iter().map(|f| f.area().unwrap() * 1e6).collect();
        areas.sort_by(f64::total_cmp);
        assert!((areas[5] - 454.5765529).abs() < 0.05 && (areas[1] - 298.9130792).abs() < 0.005, "{areas:?}");
    }

    /// Live batch 568 (es233-loft3): circles r 30 at z 0 and r 20 at z 60 guided by the lines (±30, 0, 0)-(±20, 0, 60)
    /// on their cone: the cone, r 30, half angle 9.46°, 9554.78 mm², 3 faces. A guide off it still shapes the loft.
    #[test]
    fn guides_along_the_cone_of_two_coaxial_circles_leave_it_a_cone() {
        let circle = |r: f64, z: f64| k::make_face_from_wire(&k::make_wire(&[k::make_circle(DVec3::new(0.0, 0.0, z), DVec3::Z, r).unwrap()]).unwrap(), true).unwrap();
        let shapes = [circle(0.03, 0.0), circle(0.02, 0.06)];
        let line = |x0: f64, x1: f64| k::make_wire(&[k::make_line(DVec3::new(x0, 0.0, 0.0), DVec3::new(x1, 0.0, 0.06)).unwrap()]).unwrap();
        let r = loft_guided(&shapes, &[line(0.03, 0.02), line(-0.03, -0.02)], true).unwrap();
        assert_eq!(r.faces().len(), 3);
        let side = r.faces().into_iter().find(|f| !f.is_planar()).unwrap();
        let Ok(k::Surface::Cone { half_angle, .. }) = side.face_surface() else { panic!("{:?}", side.face_surface()) };
        assert!((half_angle.abs().to_degrees() - 9.46).abs() < 0.005, "{half_angle}");
        let area = side.area().unwrap() * 1e6;
        assert!((area - 9554.78).abs() < 0.01, "{area}");
        let bent = k::make_wire(&[k::make_arc_3pts(DVec3::new(0.03, 0.0, 0.0), DVec3::new(0.03, 0.0, 0.03), DVec3::new(0.02, 0.0, 0.06)).unwrap()]).unwrap();
        let r = loft_guided(&shapes, &[bent], true).unwrap();
        assert!(r.faces().iter().any(|f| !matches!(f.face_surface(), Ok(k::Surface::Plane(_) | k::Surface::Cone { .. }))));
    }
}

#[cfg(test)]
mod sweep_tests {
    use super::*;

    /// A closed path round a 40 × 20 mm rectangle with 5 mm corner rounds (lines and arcs, listed out of order), and a
    /// circle profile at its start square to it.
    fn rounded_loop(profile_r: f64) -> (Shape, Shape) {
        let mm = |x: f64, y: f64| DVec3::new(x, y, 0.0) * 1e-3;
        let d = 5.0 * (1.0 - std::f64::consts::FRAC_1_SQRT_2);
        let lines = [(mm(5.0, 0.0), mm(35.0, 0.0)), (mm(40.0, 5.0), mm(40.0, 15.0)), (mm(35.0, 20.0), mm(5.0, 20.0)), (mm(0.0, 15.0), mm(0.0, 5.0))];
        let arcs = [(mm(35.0, 0.0), mm(40.0 - d, d), mm(40.0, 5.0)), (mm(40.0, 15.0), mm(40.0 - d, 20.0 - d), mm(35.0, 20.0)), (mm(5.0, 20.0), mm(d, 20.0 - d), mm(0.0, 15.0)), (mm(0.0, 5.0), mm(d, d), mm(5.0, 0.0))];
        let mut edges: Vec<Shape> = Vec::new();
        for i in [2, 0, 3, 1] {
            edges.push(k::make_arc_3pts(arcs[i].0, arcs[i].1, arcs[i].2).unwrap());
            edges.push(k::make_line(lines[(i + 2) % 4].0, lines[(i + 2) % 4].1).unwrap());
        }
        let profile = k::make_wire(&[k::make_circle(mm(20.0, 0.0), DVec3::X, profile_r * 1e-3).unwrap()]).unwrap();
        (profile, Shape::compound(&edges))
    }

    /// cf-snap-hook's Sweep 1: a closed path of lines and arcs whose edges come out of order; a profile well inside its
    /// bends can't meet itself (the check of the swept solid, 77 ms, was run because samples of edges apart were taken
    /// as neighbours).
    #[test]
    fn a_small_profile_round_a_closed_path_of_edges_out_of_order_is_clear() {
        let (profile, path) = rounded_loop(2.0);
        assert!(path_in_order(&path).is_some_and(|c| c.len() == 8));
        assert!(!may_self_intersect(&profile, &path, &profile, 1.0));
    }

    /// The same path with a profile wider than its bends: still checked.
    #[test]
    fn a_profile_wider_than_the_paths_bends_is_still_checked() {
        let (profile, path) = rounded_loop(6.0);
        assert!(may_self_intersect(&profile, &path, &profile, 1.0));
    }

    /// A V profile in a plane through a helix's axis (or tilted `tilt` from it about the radius), `h` high, swept
    /// along an 8-turn helix of radius 25.4 mm and pitch 15.875 mm (c2-helical-sweep's thread), the profile just below
    /// the helix's start as there.
    fn thread(h: f64, tilt: f64) -> (Shape, Shape, Shape) {
        let (s, c) = tilt.sin_cos();
        let mm = |x: f64, z: f64| DVec3::new(x, (z + 0.6) * s, -0.6 + (z + 0.6) * c) * 1e-3;
        let path = k::make_helix(&k::Plane::new(DVec3::ZERO, DVec3::Z, DVec3::X), 0.0254, 0.015875, 0.127, false, 0.0).unwrap();
        let (a, b, c) = (mm(25.414, -0.6), mm(16.66, -0.6 - h / 2.0), mm(25.414, -0.6 - h));
        let wire = k::make_wire(&[k::make_line(a, b).unwrap(), k::make_line(b, c).unwrap(), k::make_line(c, a).unwrap()]).unwrap();
        let profile = k::make_face_from_wire(&wire, true).unwrap();
        let tool = k::sweep(&profile, &path, &k::SweepOptions { solid: true, ..Default::default() }).unwrap().shape;
        (profile, path, tool)
    }

    /// The helix's screw motion decides: turns 15.875 mm apart can't meet a 10.1 mm profile (OCCT's whole check
    /// skipped: 6.9 s there), a 20 mm one can (checked). The same with the profile's plane tilted 5° off the axis
    /// (c2-fan-blade-sweep's thread profile: OCCT's check 190 s), and tilted so far the turns' 10.1 mm profiles reach
    /// a pitch along the screw.
    #[test]
    fn a_thread_lower_than_its_pitch_skips_the_self_intersection_check() {
        for tilt in [0.0, 5f64.to_radians()] {
            let (profile, path, tool) = thread(10.1, tilt);
            assert!(!may_self_intersect(&profile, &path, &tool, 1.0), "{tilt}");
            let (profile, path, tool) = thread(20.0, tilt);
            assert!(may_self_intersect(&profile, &path, &tool, 1.0), "{tilt}");
        }
        let (profile, path, tool) = thread(10.1, 40f64.to_radians());
        assert!(may_self_intersect(&profile, &path, &tool, 1.0));
    }
}
