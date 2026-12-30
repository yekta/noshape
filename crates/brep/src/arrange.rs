//! The regions a set of curves divides a face's parameter plane into (a face split by the edges on it).

use crate::curve2::{inside_with, ray_misses_box, SpanBoxes, C2};
use crate::Decline;
use glam::DVec2;
use std::f64::consts::{PI, TAU};
use std::sync::OnceLock;

/// A bounded region: its outer loop (counter-clockwise), its holes (clockwise), each a list of (curve,
/// reversed), and a point strictly inside it.
pub(crate) struct Region {
    pub outer: Vec<(u32, bool)>,
    pub holes: Vec<Vec<(u32, bool)>>,
    pub inside: DVec2,
    /// A curve with the region on both sides (it ends inside the region).
    pub dangling: bool,
    /// Those curves (each once).
    pub inner: Vec<u32>,
}

/// The regions of the curves `segs` (each from point `ends[0]` to `ends[1]`; no two overlap or cross, they
/// meet at their ends only).
pub(crate) fn regions(pts: &[DVec2], segs: &[([u32; 2], C2)]) -> Result<Vec<Region>, Decline> {
    let n_h = segs.len() * 2;
    let from = |h: usize| segs[h / 2].0[h % 2] as usize;
    let to = |h: usize| segs[h / 2].0[1 - h % 2] as usize;
    let curve = |h: usize| if h.is_multiple_of(2) { segs[h / 2].1.clone() } else { segs[h / 2].1.reversed() };
    // Half-edges leaving each point, counter-clockwise by direction, then by how much they turn left, then by how
    // far left of the point they start (two rulings 0.16 mm apart ending at one vertex of 0.21 mm, OCCT's merged
    // corner: parallel, the left one further round) (each one's on all threads).
    let mut out: Vec<Vec<(f64, f64, f64, usize)>> = vec![Vec::new(); pts.len()];
    let leaving = crate::boolean::par_map(n_h, &|h| {
        let c = curve(h);
        let d = c.leaving();
        // -π is π (one direction).
        let a = d.y.atan2(d.x);
        (if a < 1e-9 - PI { a + TAU } else { a }, c.curvature(), d.normalize_or_zero().perp_dot(c.start() - pts[from(h)]))
    })?;
    for (h, (a, k, o)) in leaving.into_iter().enumerate() {
        out[from(h)].push((a, k, o, h));
    }
    let beside = |x: &(f64, f64, f64, usize)| x.2.abs() > 1e-7 * (curve(x.3).end() - pts[from(x.3)]).length();
    let open = |x: &(f64, f64, f64, usize)| (curve(x.3).end() - pts[from(x.3)]).length() > 1e-9;
    let mut pos = vec![0usize; n_h];
    for list in &mut out {
        // Directions a rounding apart are one (a curve leaving along a side, tangent to it), ordered by turn. (An
        // arc tangent to a line at a vertex a tolerance off the tangent point leaves it that far over its radius
        // apart in angle (2e-5 for 0.4 um on an 18 mm arc): a micrometre over the curves' radii, up to 1e-3 rad (a
        // knurl section's curvature at its end, 5.5e6 on its curve in the flank's parameters, merged opposite
        // directions).)
        list.sort_by(|a, b| a.0.total_cmp(&b.0));
        // (Counted round from the widest gap between them: two a rounding either side of -π are one too (a block's
        // end face, its wall leaving its corner at π and the tangent arc of a cylinder at 1e-8 - π).)
        let n = list.len();
        let gap = |i: usize| list[(i + 1) % n].0 - list[i].0 + if i + 1 == n { TAU } else { 0.0 };
        if let Some(w) = (0..n).max_by(|&i, &j| gap(i).total_cmp(&gap(j))).filter(|&w| w + 1 < n) {
            for x in &mut list[..=w] {
                x.0 += TAU;
            }
            list.rotate_left(w + 1);
        }
        for i in 1..list.len() {
            if list[i].0 - list[i - 1].0 < 1e-9 + (1e-6 * (list[i].1.abs() + list[i - 1].1.abs())).min(1e-3) {
                list[i].0 = list[i - 1].0;
            }
        }
        // (Curves leaving close to one another and not in one direction: ordered by where each first reaches
        // a circle round the point within the shortest one's chord (a section tangent to a face's edges at
        // both its ends: its direction at one a fit's 3e-4 rad off the edge's, the wrong way round: knifehandle
        // Fillet 3).)
        let mut i = 0;
        while i < n {
            let mut j = i + 1;
            // (Up to 0.2 rad where one starts beside the point: heading back to it first, its direction says nothing; or
            // where neither is closed: a side bent by a tolerance starts across its neighbour, 0.02 rad off (a strap's
            // round). At most a radian in all, so that a fan of sides doesn't wrap round.)
            let near = |a: &(f64, f64, f64, usize), b: &(f64, f64, f64, usize)| beside(a) || beside(b) || (open(a) && open(b));
            while j < n && list[j].0 - list[j - 1].0 < if near(&list[j], &list[j - 1]) && list[j].0 - list[i].0 < 1.0 { 0.2 } else { 1e-2 } {
                j += 1;
            }
            if j - i > 1 && list[j - 1].0 > list[i].0 {
                let p = pts[from(list[i].3)];
                let short = list[i..j].iter().map(|x| (curve(x.3).end() - p).length()).fold(f64::INFINITY, f64::min);
                let base = list[i].0;
                let reach = |h: usize, r: f64| {
                    let c = curve(h);
                    let k = (1..=64).find(|&k| (c.at(k as f64 / 64.0) - p).length() >= r)?;
                    let (mut lo, mut hi) = ((k - 1) as f64 / 64.0, k as f64 / 64.0);
                    for _ in 0..40 {
                        let m = 0.5 * (lo + hi);
                        if (c.at(m) - p).length() >= r { hi = m } else { lo = m }
                    }
                    let d = c.at(hi) - p;
                    Some((d.y.atan2(d.x) - base + PI).rem_euclid(TAU) - PI)
                };
                // (Of four such circles the one where they are farthest apart: nearer, two sides of a 0.1 mm sliver run
                // 2 um over one another (a strap's round), farther some meet again.)
                let mut best = (-1.0, Vec::new());
                for k in [0.25, 0.5, 0.75, 0.98] {
                    let at: Vec<Option<f64>> = list[i..j].iter().map(|x| reach(x.3, k * short)).collect();
                    let mut turns: Vec<f64> = at.iter().flatten().copied().collect();
                    turns.sort_by(f64::total_cmp);
                    let apart = if turns.len() < at.len() { 0.0 } else { turns.windows(2).map(|w| k * (w[1] - w[0])).fold(f64::INFINITY, f64::min) };
                    if apart > best.0 {
                        best = (apart, at);
                    }
                }
                for (x, at) in list[i..j].iter_mut().zip(best.1) {
                    let Some(turn) = at else { continue };
                    x.1 = turn;
                    x.0 = base;
                }
            }
            i = j;
        }
        list.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.total_cmp(&b.2)));
        for i in 0..n {
            if n > 1 {
                let j = (i + 1) % n;
                let gap = list[j].0 + if j == 0 { TAU } else { 0.0 } - list[i].0;
                if gap < 1e-9 && (list[j].1 - list[i].1).abs() < 1e-9 && (list[j].2 - list[i].2).abs() < 1e-9 {
                    return Err(Decline("two edges leave a vertex in one direction"));
                }
            }
            pos[list[i].3] = i;
        }
    }
    // Cycles, each with its region on the left.
    let mut cycle_of = vec![usize::MAX; n_h];
    let mut cycles: Vec<Vec<usize>> = Vec::new();
    for h0 in 0..n_h {
        if cycle_of[h0] != usize::MAX {
            continue;
        }
        let c = cycles.len();
        let mut cyc = Vec::new();
        let mut h = h0;
        loop {
            if cycle_of[h] != usize::MAX {
                if h != h0 {
                    return Err(Decline("a face's edges don't close"));
                }
                break;
            }
            cycle_of[h] = c;
            cyc.push(h);
            let list = &out[to(h)];
            h = list[(pos[h ^ 1] + list.len() - 1) % list.len()].3;
        }
        cycles.push(cyc);
    }
    let curves_of = |c: &[usize]| -> Vec<C2> { c.iter().map(|&h| curve(h)).collect() };
    // (Each curve's area term once, a half-edge's the way it runs, and its length by 16 chords: only to try the
    // longest first below (exact lengths were a gear's end face's pieces' most time).)
    let chord_length = |c: &C2| (0..16).map(|k| (c.at((k + 1) as f64 / 16.0) - c.at(k as f64 / 16.0)).length()).sum::<f64>();
    // (With the steps from its points to its ends, an edge's tolerance beside them: left out, a loop isn't closed and
    // its area is off by the gap times its distance from the origin (a sliver 0.4 by 0.026 mm 4 mm off: negative).)
    let steps = |k: usize| {
        let (v, c) = &segs[k];
        let (p, q, a, b) = (pts[v[0] as usize], pts[v[1] as usize], c.start(), c.end());
        if (p - a).length().max((q - b).length()) < 2e-4 { 0.5 * (p.perp_dot(a) + b.perp_dot(q)) } else { 0.0 }
    };
    let terms: Vec<(f64, f64)> = crate::boolean::par_map(segs.len(), &|k| (segs[k].1.area_term() + steps(k), chord_length(&segs[k].1)))?;
    let area_of = |h: usize| if h.is_multiple_of(2) { terms[h / 2].0 } else { -terms[h / 2].0 };
    // (A cycle running both ways along each of its curves (curves inside a face touching nothing else) encloses
    // nothing: 0, not its terms' rounding (6.8e-21, a region with no point inside: genesis-trunk-hanger's cuts).)
    let areas: Vec<f64> = cycles.iter().enumerate().map(|(ci, c)| if c.iter().all(|&h| cycle_of[h ^ 1] == ci) { 0.0 } else { c.iter().map(|&h| area_of(h)).sum() }).collect();
    // Connected components (a hole is never inside a cycle of its own component).
    let mut comp: Vec<usize> = (0..pts.len()).collect();
    fn find(c: &mut [usize], mut i: usize) -> usize {
        while c[i] != i {
            c[i] = c[c[i]];
            i = c[i];
        }
        i
    }
    for s in segs {
        let (a, b) = (find(&mut comp, s.0[0] as usize), find(&mut comp, s.0[1] as usize));
        comp[a] = b;
    }
    let comp_of: Vec<usize> = cycles.iter().map(|c| find(&mut comp, from(c[0]))).collect();
    let loop_of = |c: &[usize]| -> Vec<(u32, bool)> { c.iter().map(|&h| ((h / 2) as u32, h % 2 == 1)).collect() };
    let mut regions: Vec<Region> = Vec::new();
    let mut region_of_cycle = vec![usize::MAX; cycles.len()];
    for (ci, c) in cycles.iter().enumerate() {
        if areas[ci] > 0.0 {
            region_of_cycle[ci] = regions.len();
            regions.push(Region { outer: loop_of(c), holes: Vec::new(), inside: DVec2::ZERO, dangling: false, inner: Vec::new() });
        }
    }
    let cycle_curves: Vec<Vec<C2>> = crate::boolean::par_map(cycles.len(), &|i| curves_of(&cycles[i]))?;
    // Each cycle's box (its curves' control points'; None where one has none): a point outside isn't inside.
    let cycle_box: Vec<Option<(DVec2, DVec2)>> = cycle_curves
        .iter()
        .map(|cs| cs.iter().try_fold((DVec2::splat(f64::INFINITY), DVec2::splat(f64::NEG_INFINITY)), |(lo, hi), c| c.quick_box().map(|(a, b)| (lo.min(a), hi.max(b)))))
        .collect();
    // (Each cycle's curves' boxes and sample points, made when first asked: every hole's point asks the same
    // cycles' (cf-surface-pattern's 85-tool cut).)
    let cycle_spans: Vec<OnceLock<Vec<SpanBoxes>>> = (0..cycles.len()).map(|_| OnceLock::new()).collect();
    let mut members: Vec<Vec<usize>> = vec![Vec::new(); regions.len()];
    for (ci, c) in cycles.iter().enumerate() {
        if areas[ci] > 0.0 {
            members[region_of_cycle[ci]].push(ci);
            continue;
        }
        // The smallest positive cycle of another component around it.
        let q = pts[from(c[0])];
        let mut best: Option<usize> = None;
        for cj in 0..cycles.len() {
            if areas[cj] <= 0.0 || comp_of[cj] == comp_of[ci] || best.is_some_and(|b| areas[b] <= areas[cj]) {
                continue;
            }
            if cycle_box[cj].is_some_and(|(lo, hi)| q.x < lo.x || q.y < lo.y || q.x > hi.x || q.y > hi.y) {
                continue;
            }
            if inside_with(q, &cycle_curves[cj], cycle_spans[cj].get_or_init(|| cycle_curves[cj].iter().map(C2::span_boxes2).collect())) {
                best = Some(cj);
            }
        }
        if let Some(b) = best {
            let r = region_of_cycle[b];
            regions[r].holes.push(loop_of(c));
            members[r].push(ci);
        }
    }
    // Each region's point inside (on all threads): from the middle of the outer loop's longest curve, halfway to
    // the nearest curve across (elsewhere on it, then on the others, when that ray passes exactly between two
    // curves, or through a vertex short of the nearest hit: its two curves both missed it, the far side's taken (a
    // screw's six tool arcs round a ring's hole, the ray from the rim through two of their vertices)).
    let inside_of = |ri: usize| -> (Vec<u32>, Option<DVec2>) {
        let hs: Vec<usize> = members[ri].iter().flat_map(|&ci| cycles[ci].iter().copied()).collect();
        let dangling: Vec<u32> = hs.iter().filter(|&&h| h % 2 == 0 && members[ri].contains(&cycle_of[h ^ 1])).map(|&h| (h / 2) as u32).collect();
        // (Longest first, each length found once.)
        let mut by_length: Vec<(f64, usize)> = cycles[members[ri][0]].iter().map(|&h| (terms[h / 2].1, h)).collect();
        by_length.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut fallback = None;
        for &(len, h) in &by_length {
            let c = curve(h);
            for f in [0.5, 0.381_966, 0.618_034] {
                let t = c.at_fraction(f);
                let m = c.at(t);
                let dir = c.tangent(t).perp();
                let mut hits = Vec::new();
                for &g in &hs {
                    curve(g).ray_hits(m, dir, &mut hits);
                }
                let nearest = hits.into_iter().filter(|&s| s > 1e-9 * len).fold(f64::INFINITY, f64::min);
                if !nearest.is_finite() {
                    continue;
                }
                let dl = dir.length_squared();
                let through = hs.iter().any(|&g| {
                    let q = pts[from(g)] - m;
                    let s = q.dot(dir) / dl;
                    s > 1e-9 * len && s < nearest * (1.0 - 1e-6) && q.perp_dot(dir).abs() <= 1e-7 * len * dl.sqrt()
                });
                if !through {
                    return (dangling, Some(m + dir * (nearest * 0.5)));
                }
                fallback = fallback.or(Some(m + dir * (nearest * 0.5)));
            }
        }
        (dangling, fallback)
    };
    let found = crate::boolean::par_map(regions.len(), &inside_of)?;
    for (r, (inner, inside)) in regions.iter_mut().zip(found) {
        r.dangling = !inner.is_empty();
        r.inner = inner;
        let Some(inside) = inside else { return Err(Decline("no point inside a face piece")) };
        r.inside = inside;
    }
    Ok(regions)
}

/// A point inside region `r` (of the curves `segs`) farther from its curves than [`Region::inside`] when a few
/// tries find one (a thin region's first point is near its sides): along rays into it from points of its loops,
/// at fractions of the way across; the first at least `enough` in (a base's face round 433 grip faces' edges searched
/// every curve's rays for the deepest: 0.7 s).
pub(crate) fn deeper(segs: &[([u32; 2], C2)], r: &Region, enough: f64) -> DVec2 {
    let curves: Vec<C2> = r.outer.iter().chain(r.holes.iter().flatten()).map(|&(s, rev)| if rev { segs[s as usize].1.reversed() } else { segs[s as usize].1.clone() }).collect();
    // (The nearest curve's distance: the curve with the nearest box first, then those whose boxes are nearer than
    // the nearest found yet: the same distance, not each curve's (a gear's face, 294 curves round its 42 tooth gaps:
    // 7 s a face). The boxes hold the curves: their poles' (on a cylinder, the poles' angles where they span less
    // than half a turn: a convex wedge).)
    let boxes: Vec<Option<(DVec2, DVec2)>> = curves.iter().map(|c| c.quick_box()).collect();
    let spans: Vec<SpanBoxes> = curves.iter().map(|c| c.span_boxes2()).collect();
    let depth = |q: DVec2| {
        let away: Vec<f64> = boxes.iter().map(|b| b.map_or(0.0, |(lo, hi)| (lo - q).max(q - hi).max(DVec2::ZERO).length())).collect();
        let first = (0..away.len()).min_by(|&a, &b| away[a].total_cmp(&away[b]));
        let mut best = first.map_or(f64::INFINITY, |i| curves[i].distance_by(q, Some(&spans[i])));
        for (i, &a) in away.iter().enumerate() {
            if a < best && Some(i) != first {
                best = best.min(curves[i].distance_by(q, Some(&spans[i])));
            }
        }
        best
    };
    let mut best = (depth(r.inside), r.inside);
    for c in &curves {
        let len = c.length();
        for t in [0.5, 0.25, 0.75, 0.1, 0.9, 0.02, 0.98] {
            let m = c.at(t);
            let dir = c.tangent(t).perp();
            let mut hits = Vec::new();
            for ((g, b), sp) in curves.iter().zip(&boxes).zip(&spans) {
                if !b.is_some_and(|b| ray_misses_box(b, m, dir)) {
                    g.ray_hits_by(m, dir, &mut hits, Some(sp));
                }
            }
            let nearest = hits.into_iter().filter(|&s| s > 1e-9 * len).fold(f64::INFINITY, f64::min);
            if !nearest.is_finite() {
                continue;
            }
            for k in [0.5_f64, 0.25, 0.1, 0.03, 0.01] {
                // (No deeper than its way from `m` on its curve or to the curve the ray met.)
                if nearest * k.min(1.0 - k) * (1.0 + 1e-9) <= best.0 {
                    continue;
                }
                let q = m + dir * (nearest * k);
                let d = depth(q);
                if d > best.0 {
                    best = (d, q);
                }
                if best.0 >= enough {
                    return best.1;
                }
            }
        }
    }
    best.1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_curve_starting_beside_its_corner_and_heading_back_bounds_a_lens() {
        let pts = [DVec2::ZERO, DVec2::X, DVec2::ONE, DVec2::Y];
        let side = |a: usize, b: usize| ([a as u32, b as u32], C2::Seg { a: pts[a], b: pts[b] });
        // From 2e-4 above the corner down to 5e-5 above the bottom, then up to 0.04 and back.
        let bump = C2::Trig { c: DVec2::new(0.124 / (TAU + 0.124), 0.02005), u: DVec2::new(0.0, -0.02), v: DVec2::ZERO, w: DVec2::new(1.0 / (TAU + 0.124), 0.0), t0: -0.124, sweep: TAU + 0.124 };
        let segs = [side(0, 1), side(1, 2), side(2, 3), side(3, 0), ([0, 1], bump)];
        let found = regions(&pts, &segs).unwrap_or_else(|d| panic!("{d:?}"));
        let mut outer: Vec<Vec<u32>> = found.iter().map(|r| r.outer.iter().map(|x| x.0).collect()).collect();
        outer.iter_mut().for_each(|o| o.sort());
        outer.sort();
        assert_eq!(outer, [vec![0, 4], vec![1, 2, 3, 4]]);
    }

    #[test]
    fn sides_that_bend_over_one_another_beside_their_corner_are_ordered_where_they_part() {
        // A sliver from the corner in two by a line; one side starts across that line and across the
        // sliver's far side (0.02 rad off it).
        let pts = [DVec2::ZERO, DVec2::new(4.96e-4, 0.0), DVec2::new(4.41e-4, 2.0e-5), DVec2::new(5.63e-4, -2.4e-5)];
        let bent = C2::Trig { c: DVec2::ZERO, u: DVec2::ZERO, v: DVec2::new(0.0, -1.5e-5), w: pts[2] / PI, t0: 0.0, sweep: PI };
        let line = |a: usize, b: usize| ([a as u32, b as u32], C2::Seg { a: pts[a], b: pts[b] });
        let first = ([0, 1], C2::Seg { a: DVec2::new(0.0, 1e-9), b: pts[1] });
        let segs = [([0, 2], bent), first, line(0, 3), line(3, 1), line(1, 2)];
        let found = regions(&pts, &segs).unwrap_or_else(|d| panic!("{d:?}"));
        assert_eq!(found.iter().map(|r| r.outer.len()).collect::<Vec<_>>(), [3, 3]);
    }

    #[test]
    fn a_sliver_far_from_the_origin_whose_side_ends_beside_its_corner_is_a_region() {
        let pts = [DVec2::new(7.06e-4, 4.3506e-3), DVec2::new(3.268e-4, 4.3243e-3), DVec2::new(3.232e-4, 4.35e-3)];
        for off in [-4e-6, 4e-6] {
            let side = |a: usize, b: usize, off: f64| ([a as u32, b as u32], C2::Seg { a: pts[a] + DVec2::new(off, 0.0), b: pts[b] });
            let found = regions(&pts, &[side(0, 1, off), side(1, 2, 0.0), side(2, 0, 0.0)]).unwrap_or_else(|d| panic!("{d:?}"));
            assert_eq!(found.iter().map(|r| r.outer.len()).collect::<Vec<_>>(), [3], "{off}");
        }
    }
}
