//! Offset past a tight bend: the copy is cut where it would fold, and the curve it is made from never moves (user 12-28).

use glam::DVec2;
use noshape_sketch::*;

const MM: f64 = 1e-3;

fn mm(p: &[(f64, f64)]) -> Vec<DVec2> {
    p.iter().map(|&(x, y)| DVec2::new(x, y) * MM).collect()
}

fn samples(c: &Curve2, n: usize) -> Vec<DVec2> {
    let (a, b) = c.domain();
    (0..=n).map(|i| c.point(a + (b - a) * i as f64 / n as f64)).collect()
}

struct Shape {
    name: &'static str,
    draw: fn(&mut Sketch) -> EntityId,
    /// (distance in mm, pieces of the copy; 0: refused).
    at: &'static [(f64, usize)],
}

fn spline(sk: &mut Sketch, p: &[(f64, f64)]) -> EntityId {
    sk.add_fit_spline(&mm(p)).unwrap()
}

/// A spline through `p`, whose last point is its first.
fn closed_spline(sk: &mut Sketch, p: &[(f64, f64)]) -> EntityId {
    let mut points: Vec<EntityId> = mm(&p[1..]).into_iter().map(|q| sk.add_point(q)).collect();
    points.insert(0, points[points.len() - 1]);
    sk.add_entity(Geometry::FitSpline { points, handles: None }, false, false).unwrap()
}

fn poles(sk: &mut Sketch, p: &[(f64, f64)]) -> EntityId {
    let control: Vec<EntityId> = mm(p).into_iter().map(|q| sk.add_point(q)).collect();
    let n = control.len();
    let knots = [0.0; 4].into_iter().chain((1..n - 3).map(|i| i as f64)).chain([(n - 3) as f64; 4]).collect();
    sk.add_entity(Geometry::BSpline { control, degree: 3, knots, weights: None }, false, false).unwrap()
}

const SHAPES: [Shape; 5] = [
    Shape { name: "S", draw: |sk| spline(sk, &[(0.0, 0.0), (20.0, 15.0), (40.0, 0.0), (60.0, 15.0)]), at: &[(2.0, 1), (8.0, 2), (-8.0, 2), (14.0, 2), (-14.0, 2)] },
    Shape { name: "bezier", draw: |sk| poles(sk, &[(0.0, 0.0), (20.0, 25.0), (5.0, 25.0), (25.0, 0.0)]), at: &[(0.5, 1), (2.0, 1), (-2.0, 2), (-6.0, 2)] },
    Shape { name: "ellipse", draw: |sk| sk.add_ellipse(DVec2::ZERO, DVec2::new(30.0 * MM, 0.0), 8.0 * MM), at: &[(1.0, 1), (5.0, 2), (-5.0, 1), (9.0, 0)] },
    Shape {
        name: "loop",
        draw: |sk| {
            let mut p: Vec<EntityId> = mm(&[(30.0, 20.0), (62.0, 34.0), (96.0, 18.0), (88.0, -22.0), (60.0, -10.0), (34.0, -24.0)]).into_iter().map(|q| sk.add_point(q)).collect();
            p.push(p[0]);
            sk.add_entity(Geometry::FitSpline { points: p, handles: None }, false, false).unwrap()
        },
        at: &[(2.0, 1), (-5.0, 1), (5.0, 1), (12.0, 1), (40.0, 1), (-40.0, 0)],
    },
    Shape { name: "wave", draw: |sk| spline(sk, &[(0.0, 0.0), (10.0, 8.0), (20.0, -8.0), (30.0, 8.0), (40.0, -8.0), (50.0, 0.0)]), at: &[(0.5, 1), (3.0, 3), (8.0, 3), (-8.0, 3)] },
];

/// How near (m) a copy keeps to the offset.
const NEAR: f64 = 2e-7;

/// The distance to `c`: the least of those from its three nearest stretches between `n` samples (at a fold two are all but
/// as near, and `closest` can take the farther).
fn nearest(c: &Curve2, n: usize) -> impl Fn(DVec2) -> f64 {
    let (a, b) = c.domain();
    let line = samples(c, n);
    move |p| {
        let far: Vec<f64> = line.iter().map(|q| q.distance_squared(p)).collect();
        let mut dips: Vec<usize> = (0..=n).filter(|&k| (k == 0 || far[k] <= far[k - 1]) && (k == n || far[k] <= far[k + 1])).collect();
        dips.sort_by(|&i, &j| far[i].total_cmp(&far[j]));
        let from = |k: usize| {
            let at = |k: f64| a + (b - a) * k.clamp(0.0, n as f64) / n as f64;
            let (mut lo, mut hi) = (at(k as f64 - 1.0), at(k as f64 + 1.0));
            for _ in 0..30 {
                let (s, t) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
                if c.point(s).distance_squared(p) < c.point(t).distance_squared(p) { hi = t } else { lo = s }
            }
            c.point(0.5 * (lo + hi)).distance(p)
        };
        dips.into_iter().take(3).map(from).fold(c.closest(p).2, f64::min)
    }
}

/// What is wrong with `copies` as the offset `d` of `source`, if anything.
fn wrong(source: &Curve2, copies: &[Curve2], d: f64, tol: f64) -> Option<String> {
    let near = nearest(source, 1000);
    for p in copies.iter().flat_map(|c| samples(c, 200)) {
        let off = near(p) - d.abs();
        if off.abs() > tol {
            return Some(format!("a point of the copy is {:.4} mm off its distance", off / MM));
        }
    }
    let copies: Vec<_> = copies.iter().map(|c| nearest(c, 200)).collect();
    let (a, b) = source.domain();
    for i in 1..200 {
        let t = a + (b - a) * f64::from(i) / 200.0;
        // (At a tip it has no normal.)
        if source.ders(t)[1].length() * (b - a) < 1e-9 {
            continue;
        }
        let p = source.point(t) + source.tangent(t).normalize().perp() * d;
        if near(p) < d.abs() - 1e-8 {
            continue;
        }
        let miss = copies.iter().map(|near| near(p)).fold(f64::INFINITY, f64::min);
        if miss > tol {
            return Some(format!("the copy misses {:.4} mm of the offset at {:.3}, {:.3}", miss / MM, p.x / MM, p.y / MM));
        }
    }
    None
}

#[test]
fn a_curves_offset_is_cut_at_a_tight_bend_and_never_moves_the_curve() {
    let mut bad = Vec::new();
    for s in &SHAPES {
        for &(d, pieces) in s.at {
            let mut sk = Sketch::new();
            let id = (s.draw)(&mut sk);
            sk.solve();
            let before = sk.clone();
            let source = sk.curve(id).unwrap();
            let made = sk.offset(&[id], d * MM);
            if made.is_err() || pieces == 0 {
                if made.is_ok() || pieces != 0 || sk.entities().count() != before.entities().count() {
                    bad.push(format!("{} {d}: {:?}, {} entities (was {})", s.name, made.map(|r| r.created.len()), sk.entities().count(), before.entities().count()));
                }
                continue;
            }
            let copies = |sk: &Sketch| -> Vec<Curve2> { made.as_ref().unwrap().created.iter().filter_map(|c| sk.curve(*c)).collect() };
            let ok = sk.solve().is_solved();
            let moved = samples(&sk.curve(id).unwrap(), 100).iter().zip(samples(&source, 100)).map(|(p, q)| p.distance(q)).fold(0.0, f64::max);
            let fault = wrong(&source, &copies(&sk), d * MM, NEAR);
            let n = copies(&sk).len();
            if !ok || moved > 1e-9 || fault.is_some() || n != pieces {
                bad.push(format!("{} {d}: {n} pieces, solved {ok}, the curve moved {moved:.2e} m, {fault:?}", s.name));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// A shape's offset made and solved: the sketch, its curve, the DISTANCE.
fn offset_of(s: &Shape, d: f64) -> (Sketch, EntityId, ConstraintId) {
    let mut sk = Sketch::new();
    let id = (s.draw)(&mut sk);
    let made = sk.offset(&[id], d * MM).unwrap();
    assert!(sk.solve().is_solved(), "{} {d}", s.name);
    let distance = made.constraints_added.into_iter().find(|c| matches!(sk.constraint(*c).map(|c| &c.kind), Some(ConstraintKind::Distance { .. }))).unwrap();
    (sk, id, distance)
}

fn copies(sk: &Sketch, source: EntityId) -> Vec<Curve2> {
    sk.entities().filter(|e| e.id != source && e.handle_of != Some(source)).filter_map(|e| sk.curve(e.id)).collect()
}

fn moved(sk: &Sketch, id: EntityId, from: &Curve2) -> f64 {
    samples(&sk.curve(id).unwrap(), 100).iter().zip(samples(from, 100)).map(|(p, q)| p.distance(q)).fold(0.0, f64::max)
}

#[test]
fn a_new_distance_cuts_the_copy_anew_and_leaves_the_curve() {
    let mut bad = Vec::new();
    for s in &SHAPES {
        let (first, others) = s.at.split_first().unwrap();
        for back in [false, true] {
            let (mut sk, id, dim) = offset_of(s, first.0);
            let (source, start, points) = (sk.curve(id).unwrap(), copies(&sk, id), sk.entities().count());
            for &(d, pieces) in others.iter().filter(|a| a.0 * first.0 > 0.0) {
                let before = sk.clone();
                sk.set_dimension_value(dim, d.abs() * MM).unwrap();
                let solved = sk.solve_with(&sk.dimension_edit_options(dim)).is_solved();
                let drift = moved(&sk, id, &source);
                if pieces == 0 {
                    if solved || drift > 1e-9 {
                        bad.push(format!("{} -> {d}: solved {solved}, moved {drift:.2e}", s.name));
                    }
                    sk = before;
                    continue;
                }
                let (n, fault) = (copies(&sk, id).len(), wrong(&source, &copies(&sk, id), d * MM, NEAR));
                if !solved || drift > 1e-9 || fault.is_some() || n != pieces {
                    bad.push(format!("{} -> {d}: {n} pieces, solved {solved}, moved {drift:.2e}, {fault:?}", s.name));
                }
                if back {
                    sk.set_dimension_value(dim, first.0.abs() * MM).unwrap();
                    let solved = sk.solve_with(&sk.dimension_edit_options(dim)).is_solved();
                    let again = copies(&sk, id);
                    let off = start.iter().flat_map(|a| samples(a, 50)).map(|p| again.iter().map(|b| b.closest(p).2).fold(f64::INFINITY, f64::min)).fold(0.0, f64::max);
                    if !solved || again.len() != start.len() || off > NEAR || moved(&sk, id, &source) > 1e-9 || sk.entities().count() != points {
                        bad.push(format!("{} {} -> {d} -> {}: solved {solved}, {} pieces, {off:.2e} off, {} entities (was {points})", s.name, first.0, first.0, again.len(), sk.entities().count()));
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// A distance on a curve that is no line or arc has no sign: the copy stays on its side (live hm1228-sk-ofsspneg s48:
/// 5, -3, 3 and -5 give the curves of 5, 3, 3 and 5).
#[test]
fn a_negative_distance_leaves_the_copy_on_its_side() {
    for shape in &SHAPES {
        let (mut sk, id, dim) = offset_of(shape, 2.0);
        let source = sk.curve(id).unwrap();
        for v in [-1.0, 1.0, -2.0, -1.5, 2.0] {
            sk.set_dimension_value(dim, v * MM).unwrap();
            for _ in 0..3 {
                assert!(sk.solve_with(&sk.dimension_edit_options(dim)).is_solved(), "{} {v}", shape.name);
                assert_eq!(wrong(&source, &copies(&sk, id), v.abs() * MM, 2e-7), None, "{} {v}", shape.name);
            }
        }
    }
}

/// A closed spline with its copy outside, 12 set to -12: the one whole copy stays (live hm1228-sk-ofsccwbig2 s73).
#[test]
fn a_closed_curves_copy_stays_outside_at_a_negative_distance() {
    let shape = SHAPES.iter().find(|s| s.name == "loop").unwrap();
    let (mut sk, id, dim) = offset_of(shape, 12.0);
    let source = sk.curve(id).unwrap();
    for v in [-12.0, 12.0, -13.0] {
        sk.set_dimension_value(dim, v * MM).unwrap();
        assert!(sk.solve_with(&sk.dimension_edit_options(dim)).is_solved(), "{v}");
        let own = copies(&sk, id);
        assert_eq!(own.len(), 1, "{v}");
        assert_eq!(wrong(&source, &own, v.abs() * MM, 2e-7), None, "{v}");
        assert!(moved(&sk, id, &source) < 1e-9, "{v}");
    }
}

/// The curve dragged, its copy goes along, cut where the curve now bends too tightly.
#[test]
fn a_dragged_curves_copy_stays_its_offset() {
    let (mut sk, id, _) = offset_of(&SHAPES[0], 2.0);
    let Some(Geometry::FitSpline { points, .. }) = sk.entity(id).map(|e| e.geometry.clone()) else { unreachable!() };
    let start = sk.point(points[1]).unwrap();
    for k in 1..=6 {
        let to = start + DVec2::new(1.0, 4.0) * MM * f64::from(k);
        let rep = sk.drag(&[(DragHandle::Point(points[1]), to)]);
        assert!(rep.drag_solved, "step {k}: {:?}", rep.status);
        assert!(sk.point(points[1]).unwrap().distance(to) < 1e-8, "step {k}");
        assert_eq!(wrong(&sk.curve(id).unwrap(), &copies(&sk, id), 2.0 * MM, 2e-7), None, "step {k}");
    }
}

/// A sketch saved with a folded copy (0.4.121 and before): solved as it opens, the copy is cut and the curve stays.
#[test]
fn a_saved_folded_copy_is_put_right() {
    let mut sk = Sketch::new();
    let id = (SHAPES[0].draw)(&mut sk);
    let source = sk.curve(id).unwrap();
    // The copy as those versions made it: through the offset of the whole curve, folded.
    let (a, b) = source.domain();
    let at: Vec<EntityId> = (0..=24)
        .map(|i| {
            let t = a + (b - a) * f64::from(i) / 24.0;
            sk.add_point(source.point(t) + source.tangent(t).normalize().perp() * 8.0 * MM)
        })
        .collect();
    let copy = sk.add_entity(Geometry::FitSpline { points: at, handles: None }, false, false).unwrap();
    sk.add_constraint(ConstraintKind::OffsetPair { source: id, copy, master_source: id, master_copy: copy, side: 1.0 }).unwrap();
    sk.add_constraint(ConstraintKind::Distance { a: id, b: copy, value: 8.0 * MM, mode: DistanceMode::Minimum }).unwrap();
    // Opened: the regeneration's solve of it, shown in the document's own sketch.
    let mut shown = sk.clone();
    assert!(sk.solve().is_solved());
    shown.adopt_solved(&sk);
    for sk in [&sk, &shown] {
        assert!(moved(sk, id, &source) < 1e-9);
        assert_eq!(wrong(&source, &copies(sk, id), 8.0 * MM, 2e-7), None);
    }
}

/// A distance changed by a variable: the regeneration's solve cuts the copy, the document's own sketch shows it so.
#[test]
fn a_regenerated_copy_is_shown_whole() {
    let (start, id, dim) = offset_of(&SHAPES[0], 2.0);
    let source = start.curve(id).unwrap();
    for v in [8.0, -8.0, -2.0] {
        let (mut shown, mut solved) = (start.clone(), start.clone());
        solved.set_dimension_value(dim, v * MM).unwrap();
        assert!(solved.solve_with(&solved.dimension_edit_options(dim)).is_solved());
        shown.adopt_solved(&solved);
        assert_eq!(wrong(&source, &copies(&shown, id), f64::abs(v) * MM, 2e-7), None, "{v}");
        assert_eq!(shown.entities().count(), solved.entities().count(), "{v}");
        assert!(moved(&shown, id, &source) < 1e-9);
    }
}

/// A distance near the fit's own error, and a curve hardly larger: still a copy, not "nothing left".
#[test]
fn a_tiny_offset_is_made() {
    for (scale, d) in [(1.0, 0.05), (1.0, 0.005), (0.002, 0.001), (0.002, 0.004)] {
        for side in [1.0, -1.0] {
            let mut sk = Sketch::new();
            let ellipse = sk.add_ellipse(DVec2::ZERO, DVec2::new(30.0 * MM * scale, 0.0), 18.0 * MM * scale);
            let made = sk.offset(&[ellipse], d * side * MM);
            assert!(made.is_ok(), "ellipse {scale} {d} {side}: {:?}", made.err());
            assert!(sk.solve().is_solved(), "ellipse {scale} {d} {side}");
            let mut sk = Sketch::new();
            let s = spline(&mut sk, &[(0.0, 0.0), (20.0 * scale, 15.0 * scale), (40.0 * scale, 0.0), (60.0 * scale, 15.0 * scale)]);
            let source = sk.curve(s).unwrap();
            let made = sk.offset(&[s], d * side * MM);
            assert!(made.is_ok(), "spline {scale} {d} {side}: {:?}", made.err());
            assert!(sk.solve().is_solved(), "spline {scale} {d} {side}");
            assert_eq!(wrong(&source, &copies(&sk, s), d * side * MM, 2e-7), None, "spline {scale} {d} {side}");
        }
    }
}

/// A line and a spline turning back beside it: 14 mm off, only a part of the spline's copy is that far from both.
#[test]
fn a_copy_cut_by_its_chains_other_curve_stays_cut() {
    let mut sk = Sketch::new();
    let (a, b) = (sk.add_point(DVec2::new(-40.0, 0.0) * MM), sk.add_point(DVec2::ZERO));
    let line = sk.add_line_between(a, b).unwrap();
    let turn = |x: f64, y: f64| DVec2::from_angle(150f64.to_radians()).rotate(DVec2::new(x, y)) * MM;
    let mut points = vec![b];
    points.extend([turn(15.0, 0.0), turn(30.0, 8.0), turn(45.0, 0.0)].map(|p| sk.add_point(p)));
    let s = sk.add_entity(Geometry::FitSpline { points, handles: None }, false, false).unwrap();
    for side in [1.0, -1.0] {
        let mut sk = sk.clone();
        let (l, source) = (sk.curve(line).unwrap(), sk.curve(s).unwrap());
        let made = sk.offset(&[line, s], 14.0 * side * MM);
        let near = |sk: &Sketch| sk.entities().filter(|e| ![line, s].contains(&e.id) && e.handle_of.is_none()).filter_map(|e| sk.curve(e.id)).flat_map(|c| samples(&c, 100)).map(|p| l.closest(p).2.min(source.closest(p).2) / MM).fold(f64::INFINITY, f64::min);
        for _ in 0..2 {
            assert!(sk.solve().is_solved(), "{side}");
            assert!(near(&sk) > 14.0 - 3e-4, "{side}: a copy {} mm off, {:?}", near(&sk), made.as_ref().map(|m| m.created.len()));
        }
        assert!(moved(&sk, s, &source) < 1e-9 && moved(&sk, line, &l) < 1e-9, "{side}: moved {} and {}", moved(&sk, s, &source), moved(&sk, line, &l));
    }
}

const STAR: [(f64, f64); 9] = [(0.0, 0.0), (18.0, 9.0), (36.0, 0.0), (27.0, 18.0), (36.0, 36.0), (18.0, 27.0), (0.0, 36.0), (9.0, 18.0), (0.0, 0.0)];
const HOOK: [(f64, f64); 4] = [(0.0, 0.0), (30.0, 20.0), (0.0, 20.0), (30.0, 0.0)];

/// A closed spline through a star's grid points stops and turns back at each tip, as a Bezier with a cusp does (it took all
/// memory, then was refused): outside, the copy runs round each tip; a new distance and its sign follow, the curve stays.
#[test]
fn a_curve_with_a_cusp_is_offset_round_it() {
    for name in ["star", "open star", "hook"] {
        for d in [1.0, -5.0] {
            let mut sk = Sketch::new();
            let s = match name {
                "star" => closed_spline(&mut sk, &STAR),
                "hook" => poles(&mut sk, &HOOK),
                _ => spline(&mut sk, &STAR),
            };
            let source = sk.curve(s).unwrap();
            let made = sk.offset(&[s], d * MM);
            assert!(made.is_ok(), "{name} {d}: {:?}", made.err());
            let dist = distance_of(&sk, &made.unwrap());
            for new in [1.5, -1.0, 1.0] {
                // (The copy keeps its side.)
                let side = d * f64::abs(new);
                sk.set_dimension_value(dist, d.abs() * new * MM).unwrap();
                assert!(sk.solve().is_solved(), "{name} {d} at {new}");
                let own = copies(&sk, s);
                assert_eq!(wrong(&source, &own, side * MM, 3e-7), None, "{name} {d} at {new}");
                assert!(moved(&sk, s, &source) < 1e-8, "{name} {d} at {new}");
                match name {
                    "star" => assert_eq!(own.len(), if side > 0.0 { 4 } else { 8 }, "{name} {d} at {new}"),
                    "open star" => assert_eq!(own.len(), 4, "{name} {d} at {new}"),
                    _ => (),
                }
            }
        }
    }
}

/// A curve that all but stops at a bend is offset right, from all but a cusp to a loop (by 12 mm it crosses itself).
#[test]
fn a_curve_all_but_stopping_is_offset() {
    let mut wrongs = Vec::new();
    for by in [1e-8, 1e-6, 1e-4, 1e-2, 0.1, 0.3, 1.0, 3.0, 6.0, 12.0] {
        for d in [5.0, -5.0, 0.5, -0.5, 12.0, -12.0] {
            let mut sk = Sketch::new();
            let s = poles(&mut sk, &[HOOK[0], (HOOK[1].0 + by, HOOK[1].1), HOOK[2], HOOK[3]]);
            let source = sk.curve(s).unwrap();
            match sk.offset(&[s], d * MM) {
                Ok(_) if by > 6.0 => {
                    let own = copies(&sk, s);
                    let off = own.iter().map(|c| off_its_stretch(&source, c, d * MM)).fold(0.0, f64::max);
                    let cut = tightest(&source)[usize::from(d < 0.0)] * d.abs() * MM > 1.0;
                    if own.is_empty() || own.len() > 1 + usize::from(cut) {
                        wrongs.push(format!("{by} {d}: {} copies, {:.4} mm off", own.len(), off / MM));
                    }
                }
                Ok(_) => wrongs.extend(wrong(&source, &copies(&sk, s), d * MM, 3e-7).map(|w| format!("{by} {d}: {w}"))),
                Err(e) => wrongs.push(format!("{by} {d}: {e:?}")),
            }
        }
    }
    assert!(wrongs.is_empty(), "{wrongs:#?}");
}

/// The curvatures of the tightest bends to the left and to the right of `c`.
fn tightest(c: &Curve2) -> [f64; 2] {
    let (a, b) = c.domain();
    let bend = |u: f64| { let d = c.ders(a + (b - a) * u); d[1].perp_dot(d[2]) / d[1].length().powi(3) };
    [1.0, -1.0].map(|side| {
        let k = (0..4000).max_by(|&i, &j| (side * bend(f64::from(i) / 4000.0)).total_cmp(&(side * bend(f64::from(j) / 4000.0)))).unwrap();
        let (mut lo, mut hi) = ((f64::from(k) - 1.0).max(0.0) / 4000.0, f64::from(k + 1) / 4000.0);
        for _ in 0..60 {
            let (p, q) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
            if side * bend(p) < side * bend(q) { lo = p } else { hi = q }
        }
        side * bend(0.5 * (lo + hi))
    })
}

/// `n` round lobes, 30 and `inner` mm from the middle.
fn lobes(n: i32, inner: f64) -> Vec<(f64, f64)> {
    let turn = |i: i32| f64::from(180 * (i % (2 * n))).to_radians() / f64::from(n);
    (0..=2 * n).map(|i| { let r = if i % 2 == 0 { 30.0 } else { inner }; (r * turn(i).cos(), r * turn(i).sin()) }).collect()
}

/// Just past the radius of a loop's tightest bend its copy folds over by less than the fit's tolerance: three round lobes
/// refused 0.4978 to 0.5003 mm inside and 48.88 to 49.12 mm outside as nothing left.
#[test]
fn a_loops_copy_is_made_at_the_radius_of_its_tightest_bend() {
    let lopsided = vec![(0.0, 0.0), (30.0, -10.0), (50.0, 15.0), (25.0, 18.0), (10.0, 35.0), (-10.0, 20.0), (0.0, 0.0)];
    offset_at_the_tightest_bend(&[("two", lobes(2, 14.0)), ("three", lobes(3, 12.0)), ("four", lobes(4, 12.0)), ("lopsided", lopsided)]);
}

#[test]
fn a_many_lobed_loops_copy_is_made_at_the_radius_of_its_tightest_bend() {
    offset_at_the_tightest_bend(&[("five", lobes(5, 14.0)), ("six", lobes(6, 16.0))]);
}

fn offset_at_the_tightest_bend(shapes: &[(&str, Vec<(f64, f64)>)]) {
    let mut bad = Vec::new();
    for (name, points) in shapes {
        let mut plain = Sketch::new();
        let s = closed_spline(&mut plain, points);
        let source = plain.curve(s).unwrap();
        for (side, bend) in [1.0, -1.0].into_iter().zip(tightest(&source)) {
            if bend <= 0.0 {
                continue;
            }
            for k in -2..=8 {
                let d = side * (1.0 + 0.004 * f64::from(k)) / bend;
                let mut sk = plain.clone();
                let fault = match sk.offset(&[s], d) {
                    Ok(_) => wrong(&source, &copies(&sk, s), d, 3e-7),
                    Err(e) => Some(e.to_string()),
                };
                if let Some(fault) = fault {
                    bad.push(format!("{name} {:.5} mm ({k}): {fault}", d / MM));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} wrong:\n{}", bad.len(), bad.join("\n"));
}

/// Farther inside than the loop is wide, nothing is left.
#[test]
fn an_offset_with_nothing_left_is_refused() {
    let mut sk = Sketch::new();
    let s = closed_spline(&mut sk, &[(30.0, 0.0), (0.0, 20.0), (-30.0, 0.0), (0.0, -20.0), (30.0, 0.0)]);
    let before = sk.entities().count();
    assert!([25.0, -25.0].into_iter().any(|d| sk.clone().offset(&[s], d * MM).is_err_and(|e| e.to_string().contains("Nothing of the curve is left"))));
    let inside = if sk.clone().offset(&[s], 25.0 * MM).is_err() { 25.0 } else { -25.0 };
    assert!(sk.offset(&[s], inside * MM).is_err());
    assert_eq!(sk.entities().count(), before);
}

/// The star's tip dragged, its copy goes along.
#[test]
fn a_dragged_tips_copy_goes_along() {
    let mut wrongs = Vec::new();
    for (d, at) in [(-3.0, 2), (3.0, 2), (-3.0, 1), (3.0, 1)] {
        let mut sk = Sketch::new();
        let s = closed_spline(&mut sk, &STAR);
        sk.offset(&[s], d * MM).unwrap();
        let Geometry::FitSpline { points, .. } = &sk.entity(s).unwrap().geometry else { panic!() };
        let p = points[at];
        let from = sk.point(p).unwrap();
        for i in 1..=5 {
            let report = sk.drag(&[(DragHandle::Point(p), from + DVec2::new(0.3, 0.2) * f64::from(i) * MM)]);
            let source = sk.curve(s).unwrap();
            let off = wrong(&source, &copies(&sk, s), d * MM, 1e-6);
            if !report.is_solved() || off.is_some() {
                wrongs.push(format!("{d} point {at} step {i}: {:?} {off:?}", report.status));
            }
        }
    }
    assert!(wrongs.is_empty(), "{wrongs:#?}");
}

fn area_and_length(c: &Curve2) -> (f64, f64) {
    let Curve2::Nurbs(n) = c else { panic!("a spline") };
    let line: Vec<DVec2> = n.knots.windows(2).filter(|w| w[1] > w[0]).flat_map(|w| (0..400).map(|i| n.point(w[0] + (w[1] - w[0]) * f64::from(i) / 400.0))).collect();
    let pairs = || (0..line.len()).map(|i| (line[i], line[(i + 1) % line.len()]));
    (0.5 * pairs().map(|(p, q)| p.perp_dot(q)).sum::<f64>().abs(), pairs().map(|(p, q)| p.distance(q)).sum())
}

/// A closed spline whose four tips are nearly points (live2 ofsfourccw: one closed copy outside, 658 poles at 5 mm): its copy
/// went 0.65 mm astray at the tips. Outside, the area grows by the curve's length and a full circle's.
#[test]
fn a_nearly_pointed_loops_copy_keeps_its_distance() {
    let points = [(10.19, 12.25), (28.09, 21.07), (46.26, 12.25), (37.17, 30.15), (46.26, 48.05), (28.09, 39.24), (10.19, 48.05), (19.0, 30.15)];
    for (d, pieces) in [(-5.0, 1), (-2.0, 1), (5.0, 4), (2.0, 4)] {
        let mut sk = Sketch::new();
        let mut p: Vec<EntityId> = mm(&points).into_iter().map(|q| sk.add_point(q)).collect();
        p.push(p[0]);
        let s = sk.add_entity(Geometry::FitSpline { points: p, handles: None }, false, false).unwrap();
        let source = sk.curve(s).unwrap();
        let made = sk.offset(&[s], d * MM);
        assert!(made.is_ok(), "{d}: {:?}", made.err());
        assert!(sk.solve().is_solved(), "{d}");
        let copies = copies(&sk, s);
        assert_eq!(copies.len(), pieces, "{d}");
        assert_eq!(wrong(&source, &copies, d * MM, 2e-7), None, "{d}");
        if let [copy] = &copies[..] {
            let (inner, length) = area_and_length(&source);
            let (got, right) = (area_and_length(copy).0, inner + length * d.abs() * MM + std::f64::consts::PI * d * d * MM * MM);
            assert!((got - right).abs() < 0.02 * MM * MM, "{d}: {} mm2, not {}", got / (MM * MM), right / (MM * MM));
        }
    }
}

/// A Bezier with an offset, then pulled into a cusp: a new distance gives a right copy or is refused, never a wrong one; the
/// sketch saved so opens as it was.
#[test]
fn a_new_distance_never_leaves_the_copy_off_it() {
    for d in [2.0, -2.0] {
        let mut sk = Sketch::new();
        let s = poles(&mut sk, &[(0.0, 0.0), (20.0, 25.0), (5.0, 25.0), (25.0, 0.0)]);
        sk.offset(&[s], d * MM).unwrap();
        assert!(sk.solve().is_solved(), "{d}");
        let Geometry::BSpline { control, .. } = sk.entity(s).unwrap().geometry.clone() else { panic!("a B-spline") };
        for (id, at) in control.into_iter().zip(mm(&[(0.0, 0.0), (30.0, 20.0), (0.0, 20.0), (30.0, 0.0)])) {
            sk.set_point(id, at).unwrap();
        }
        let dragged = sk.solve().is_solved();
        let mut opened: Sketch = serde_json::from_str(&serde_json::to_string(&sk).unwrap()).unwrap();
        assert_eq!(opened.solve().is_solved(), dragged, "{d}: opened");
        let source = sk.curve(s).unwrap();
        let distance = sk.constraints().find(|c| matches!(c.kind, ConstraintKind::Distance { .. })).unwrap().id;
        for new in [5.0, 1.0] {
            sk.set_dimension_value(distance, new * MM).unwrap();
            let solved = sk.solve().is_solved();
            assert!(!solved || copies(&sk, s).iter().flat_map(|c| samples(c, 400)).all(|p| (samples(&source, 20000).iter().map(|q| q.distance(p)).fold(f64::INFINITY, f64::min) - new * MM).abs() < 1.1e-5), "{d} to {new}");
        }
    }
}

/// A curve offset twice: the second copy leaves the first alone, and each keeps to its own distance.
fn curves_of(sk: &Sketch, source: EntityId, dist: ConstraintId) -> Vec<Curve2> {
    let Some(ConstraintKind::Distance { a, b, .. }) = sk.constraint(dist).map(|c| c.kind.clone()) else { return Vec::new() };
    let first = if a == source { b } else { a };
    let others = sk.constraints().filter_map(|c| match c.kind {
        ConstraintKind::OffsetPair { copy, master_copy, .. } if master_copy == first && copy != first => Some(copy),
        _ => None,
    });
    std::iter::once(first).chain(others).filter_map(|c| sk.curve(c)).collect()
}

fn distance_of(sk: &Sketch, made: &EditResult) -> ConstraintId {
    made.constraints_added.iter().copied().find(|c| matches!(sk.constraint(*c).map(|c| &c.kind), Some(ConstraintKind::Distance { .. }))).unwrap()
}

/// A curve offset twice has two copies, each at its own distance.
#[test]
fn a_curve_offset_twice_keeps_both_copies() {
    for (s, d1, d2) in [(&SHAPES[0], 1.0, 8.0), (&SHAPES[0], 8.0, 1.0), (&SHAPES[1], 1.0, -1.0), (&SHAPES[3], 1.0, 2.0)] {
        let (mut sk, src, first) = offset_of(s, d1);
        let from = sk.curve(src).unwrap();
        let once = sk.clone();
        let made = sk.offset(&[src], d2 * MM).unwrap();
        let second = distance_of(&sk, &made);
        let check = |sk: &mut Sketch, d1: f64, d2: Option<f64>, what: &str| {
            assert!(sk.solve().is_solved(), "{} {what}", s.name);
            assert_eq!(wrong(&from, &curves_of(sk, src, first), d1 * MM, NEAR), None, "{} {what}, first", s.name);
            if let Some(d2) = d2 {
                assert_eq!(wrong(&from, &curves_of(sk, src, second), d2 * MM, NEAR), None, "{} {what}, second", s.name);
            }
            assert!(moved(sk, src, &from) < 1e-9, "{} {what}", s.name);
        };
        check(&mut sk, d1, Some(d2), "made");
        // The second undone (the app puts the sketch back): the first goes on.
        let mut undone = once;
        check(&mut undone, d1, None, "undone");
        undone.set_dimension_value(first, 1.5 * MM).unwrap();
        check(&mut undone, 1.5, None, "undone, first changed");
        // The second's copies deleted, and the first's.
        for (gone, left, d) in [(second, first, d1), (first, second, d2)] {
            let mut sk = sk.clone();
            let ids: Vec<EntityId> = sk.entities().filter(|e| curves_of(&sk, src, gone).iter().any(|c| sk.curve(e.id).is_some_and(|k| k.start_point() == c.start_point() && k.end_point() == c.end_point()))).map(|e| e.id).collect();
            sk.remove_entities(&ids);
            assert!(sk.solve().is_solved(), "{}", s.name);
            assert_eq!(wrong(&from, &copies(&sk, src), d * MM, NEAR), None, "{} one deleted", s.name);
            sk.set_dimension_value(left, 1.25 * MM).unwrap();
            assert!(sk.solve().is_solved(), "{}", s.name);
            assert_eq!(wrong(&from, &copies(&sk, src), 1.25 * d.signum() * MM, NEAR), None, "{} one deleted, the other changed", s.name);
        }
        sk.set_dimension_value(first, 1.5 * MM).unwrap();
        check(&mut sk, 1.5, Some(d2), "first changed");
        sk.set_dimension_value(second, 0.5 * MM).unwrap();
        check(&mut sk, 1.5, Some(0.5 * d2.signum()), "second changed");
    }
}

/// A copy of a copy: it goes along as the first distance changes, and stays when the first copy goes.
#[test]
fn a_copy_of_a_copy_goes_along() {
    for s in [&SHAPES[0], &SHAPES[1]] {
        let (mut sk, src, first) = offset_of(s, 1.0);
        let from = sk.curve(src).unwrap();
        let between = sk.entities().find(|e| e.id != src && e.handle_of != Some(src) && sk.curve(e.id).is_some()).unwrap().id;
        let made = sk.offset(&[between], 0.5 * MM).unwrap();
        let second = distance_of(&sk, &made);
        for d in [1.0, 1.5, 0.75] {
            sk.set_dimension_value(first, d * MM).unwrap();
            assert!(sk.solve().is_solved(), "{} {d}", s.name);
            let mid = sk.curve(between).unwrap();
            assert_eq!(wrong(&from, std::slice::from_ref(&mid), d * MM, 2e-7), None, "{} {d}", s.name);
            assert_eq!(wrong(&mid, &curves_of(&sk, between, second), 0.5 * MM, 3e-7), None, "{} {d}, the copy's", s.name);
            assert!(moved(&sk, src, &from) < 1e-9, "{} {d}", s.name);
        }
        let last = curves_of(&sk, between, second);
        sk.remove_entities(&[between]);
        assert!(sk.solve().is_solved());
        assert!(moved(&sk, src, &from) < 1e-9);
        assert!(copies(&sk, src).iter().zip(&last).all(|(a, b)| a.start_point().distance(b.start_point()) < 1e-9 && a.end_point().distance(b.end_point()) < 1e-9), "{}", s.name);
    }
}

/// What the user cuts off a copy stays off: solved again, at another distance, and as it was at the first one again.
#[test]
fn a_cut_copy_stays_cut() {
    let line_at = |sk: &mut Sketch, p: DVec2, fixed: bool| {
        let l = sk.add_line(p + DVec2::new(3.0, -40.0) * MM, p + DVec2::new(-2.0, 40.0) * MM);
        if fixed {
            sk.add_constraint(ConstraintKind::Fix { entity: l }).unwrap();
        }
        l
    };
    for (s, d) in [(&SHAPES[0], 2.0), (&SHAPES[0], 8.0), (&SHAPES[1], -2.0), (&SHAPES[2], 5.0), (&SHAPES[4], 3.0)] {
        for what in ["trim", "trim by a fixed line", "trim middle", "split", "delete"] {
            let (mut sk, src, dist) = offset_of(s, d);
            let from = sk.curve(src).unwrap();
            let ids: Vec<EntityId> = sk.entities().filter(|e| e.id != src && e.handle_of != Some(src) && sk.curve(e.id).is_some()).map(|e| e.id).collect();
            let c = sk.curve(ids[0]).unwrap();
            let (a, b) = c.domain();
            let at = |f: f64| c.point(a + f * (b - a));
            let mut lines = Vec::new();
            match what {
                "trim" | "trim by a fixed line" => {
                    lines.push(line_at(&mut sk, at(0.3), what != "trim"));
                    sk.trim(ids[0], at(0.1)).unwrap();
                }
                "trim middle" => {
                    lines.extend([0.3, 0.6].map(|f| line_at(&mut sk, at(f), false)));
                    sk.trim(ids[0], at(0.45)).unwrap();
                }
                "split" => {
                    sk.split(ids[0], at(0.4)).unwrap();
                }
                _ => {
                    sk.remove_entities(&[ids[ids.len() - 1]]);
                }
            }
            let left = |sk: &Sketch| -> Vec<Curve2> { sk.entities().filter(|e| e.id != src && e.handle_of != Some(src) && !lines.contains(&e.id)).filter_map(|e| sk.curve(e.id)).collect() };
            let length = |sk: &Sketch| left(sk).iter().map(Curve2::length).sum::<f64>();
            let (cut, pieces) = (length(&sk), left(&sk).len());
            let name = format!("{} {d} {what}", s.name);
            assert!(sk.solve().is_solved(), "{name}");
            assert!((length(&sk) - cut).abs() < 1e-7 && left(&sk).len() == pieces, "{name}: {} of {cut}", length(&sk));
            assert!(moved(&sk, src, &from) < 1e-8, "{name}");
            if sk.constraint(dist).is_none() {
                continue;
            }
            for new in [0.75 * d, 1.25 * d, d] {
                sk.set_dimension_value(dist, new.abs() * MM).unwrap();
                assert!(sk.solve().is_solved(), "{name} to {new}");
                assert!(length(&sk) < cut + 0.25 * (c.length() - cut).abs().max(4.0 * MM) + 8.0 * MM, "{name} to {new}: whole again");
                assert!(moved(&sk, src, &from) < 1e-8, "{name} to {new}");
                let own = curves_of(&sk, src, dist);
                let off = own.iter().flat_map(|c| samples(c, 60)).map(|p| (from.closest(p).2 - new.abs() * MM).abs()).fold(0.0, f64::max);
                assert!(off < 2e-7, "{name} to {new}: {:.5} mm off", off / MM);
            }
            assert!((length(&sk) - cut).abs() < 1e-6, "{name}: {} of {cut} at first distance again", length(&sk));
        }
    }
}

/// A line running into a spline at an angle, offset round the corner and into it, and the copies cut: at a new distance the
/// line and the spline stay where they are (the line shrank to nothing), and what is left of the copies keeps to it.
#[test]
fn a_chains_curves_stay_when_its_cut_copies_get_a_new_distance() {
    let mut bad = Vec::new();
    for angle in [0.0f64, 20.0, 60.0, 90.0, 120.0, -60.0] {
        for d in [2.0, -2.0] {
            for what in ["trim", "trim middle", "split", "delete", "split the line's"] {
                let mut sk = Sketch::new();
                let (a, b) = (sk.add_point(DVec2::new(-40.0, 0.0) * MM), sk.add_point(DVec2::ZERO));
                let line = sk.add_line_between(a, b).unwrap();
                let turn = |x: f64, y: f64| DVec2::from_angle(angle.to_radians()).rotate(DVec2::new(x, y)) * MM;
                let mut points = vec![b];
                points.extend([turn(15.0, 0.0), turn(30.0, 8.0), turn(45.0, 0.0)].map(|p| sk.add_point(p)));
                let s = sk.add_entity(Geometry::FitSpline { points, handles: None }, false, false).unwrap();
                let from = [line, s].map(|id| sk.curve(id).unwrap());
                let made = sk.offset(&[line, s], d * MM).unwrap();
                let dist = distance_of(&sk, &made);
                let copy = |sk: &Sketch, of_line: bool| made.created.iter().copied().find(|id| sk.curve(*id).is_some_and(|c| (sk.kind(*id) == Some(EntityKind::Line)) == of_line && c.length() > 20.0 * MM)).unwrap();
                let id = copy(&sk, what == "split the line's");
                let c = sk.curve(id).unwrap();
                let (t0, t1) = c.domain();
                let at = |f: f64| c.point(t0 + f * (t1 - t0));
                let cutter = |sk: &mut Sketch, p: DVec2| sk.add_line(p + turn(1.0, -30.0), p + turn(-1.0, 30.0));
                match what {
                    "trim" => {
                        cutter(&mut sk, at(0.7));
                        sk.trim(id, at(0.9)).unwrap();
                    }
                    "trim middle" => {
                        cutter(&mut sk, at(0.4));
                        cutter(&mut sk, at(0.6));
                        sk.trim(id, at(0.5)).unwrap();
                    }
                    "delete" => {
                        sk.remove_entities(&[id]);
                    }
                    _ => {
                        sk.split(id, at(0.4)).unwrap();
                    }
                }
                for new in [0.75 * d, 1.25 * d, d] {
                    if sk.constraint(dist).is_none() {
                        break;
                    }
                    sk.set_dimension_value(dist, new.abs() * MM).unwrap();
                    let solved = sk.solve_with(&sk.dimension_edit_options(dist)).is_solved();
                    let gone = moved(&sk, line, &from[0]).max(moved(&sk, s, &from[1]));
                    let off = curves_of(&sk, line, dist).iter().flat_map(|c| samples(c, 60)).map(|p| (from[0].closest(p).2.min(from[1].closest(p).2) - new.abs() * MM).abs()).fold(0.0, f64::max);
                    if !solved || gone > 1e-8 {
                        bad.push(format!("{angle} {d} {what} to {new}: solved {solved}, moved {:.5}, {:.5} mm off", gone / MM, off / MM));
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} wrong:\n{}", bad.len(), bad.join("\n"));
}

/// The curve cut instead of its copy: the copy is the offset of what is left.
#[test]
fn a_trimmed_curves_copy_goes_along() {
    for (s, d) in [(&SHAPES[0], 2.0), (&SHAPES[0], 8.0), (&SHAPES[1], -2.0)] {
        let (mut sk, src, _) = offset_of(s, d);
        let from = sk.curve(src).unwrap();
        let (a, b) = from.domain();
        let p = from.point(a + 0.3 * (b - a));
        let line = sk.add_line(p + DVec2::new(3.0, -40.0) * MM, p + DVec2::new(-2.0, 40.0) * MM);
        sk.trim(src, from.point(a + 0.1 * (b - a))).unwrap();
        let left = sk.curve(src).unwrap();
        assert!(sk.solve().is_solved(), "{} {d}", s.name);
        assert!(moved(&sk, src, &left) < 1e-8, "{} {d}", s.name);
        let own: Vec<Curve2> = sk.entities().filter(|e| e.id != src && e.id != line && e.handle_of != Some(src)).filter_map(|e| sk.curve(e.id)).collect();
        assert_eq!(wrong(&left, &own, d * MM, 3e-7), None, "{} {d}", s.name);
    }
}

/// `s` offset by `d`, its copy trimmed at the end point of a line that is fixed.
fn cut_at_a_fixed_lines_end(s: &Shape, d: f64) -> (Sketch, EntityId, ConstraintId, EntityId) {
    let (mut sk, src, dist) = offset_of(s, d);
    let copy = sk.entities().find(|e| e.id != src && e.handle_of != Some(src) && sk.curve(e.id).is_some()).unwrap().id;
    let c = sk.curve(copy).unwrap();
    let (a, b) = c.domain();
    let end = c.point(a + 0.3 * (b - a));
    let line = sk.add_line(end + DVec2::new(-2.0, 40.0) * MM, end);
    sk.add_constraint(ConstraintKind::Fix { entity: line }).unwrap();
    sk.trim(copy, c.point(a + 0.1 * (b - a))).unwrap();
    assert!(sk.solve().is_solved(), "{} {d}", s.name);
    (sk, src, dist, line)
}

const CUT_AT_A_LINE: [(&Shape, f64); 4] = [(&SHAPES[0], 2.0), (&SHAPES[1], -2.0), (&SHAPES[2], 5.0), (&SHAPES[4], 3.0)];

/// Trimmed at the end point of a fixed line, the copy ends on that line at another distance too: the line's end goes along it.
#[test]
fn a_cut_copy_follows_a_fixed_lines_end() {
    for (s, d) in CUT_AT_A_LINE {
        let (sk, src, dist, line) = cut_at_a_fixed_lines_end(s, d);
        let (from, was) = (sk.curve(src).unwrap(), sk.curve(line).unwrap());
        for new in [0.75 * d, 1.25 * d] {
            let mut sk = sk.clone();
            sk.set_dimension_value(dist, new.abs() * MM).unwrap();
            assert!(sk.solve().is_solved(), "{} {d} to {new}", s.name);
            assert!(moved(&sk, src, &from) < 1e-9, "{} {d} to {new}", s.name);
            let now = sk.curve(line).unwrap();
            let along = (was.end_point() - was.start_point()).normalize();
            assert!(now.start_point().distance(was.start_point()) < 1e-9 && (now.end_point() - was.start_point()).dot(along.perp()).abs() < 1e-9, "{} {d} to {new}", s.name);
            let near = samples(&from, 4000).iter().map(|p| p.distance(now.end_point())).fold(f64::MAX, f64::min);
            assert!((near - new.abs() * MM).abs() < 1e-3 * MM, "{} {d} to {new}: the line ends {} mm away", s.name, near / MM);
            let copies: Vec<Curve2> = curves_of(&sk, src, dist);
            assert!(copies.iter().any(|c| [c.start_point(), c.end_point()].iter().any(|p| p.distance(now.end_point()) < 1e-9)), "{} {d} to {new}", s.name);
        }
    }
}

/// With that end point fixed too, no other distance reaches it: refused, and nothing moves, not as the red sketch is edited
/// elsewhere, saved and opened either.
#[test]
fn a_distance_a_fixed_end_forbids_is_refused() {
    for (s, d) in CUT_AT_A_LINE {
        let (mut sk, src, dist, line) = cut_at_a_fixed_lines_end(s, d);
        let end = sk.entity(line).unwrap().point_refs()[1];
        sk.add_constraint(ConstraintKind::Fix { entity: end }).unwrap();
        assert!(sk.solve().is_solved(), "{} {d}", s.name);
        let (from, was) = (sk.curve(src).unwrap(), curves_of(&sk, src, dist));
        let still = |sk: &Sketch, what: &str| {
            assert!(moved(sk, src, &from) < 1e-9, "{} {d} {what}", s.name);
            let now = curves_of(sk, src, dist);
            assert!(now.len() == was.len() && now.iter().zip(&was).all(|(a, b)| samples(a, 20).iter().zip(samples(b, 20)).all(|(p, q)| p.distance(q) < 1e-9)), "{} {d} {what}", s.name);
        };
        for new in [0.75 * d, 1.25 * d] {
            let mut sk = sk.clone();
            sk.set_dimension_value(dist, new.abs() * MM).unwrap();
            assert!(!sk.solve().is_solved(), "{} {d} to {new}", s.name);
            still(&sk, "refused");
            let mut opened: Sketch = serde_json::from_str(&serde_json::to_string(&sk).unwrap()).unwrap();
            for _ in 0..2 {
                assert!(!opened.solve().is_solved(), "{} {d} to {new}, opened", s.name);
                still(&opened, "opened");
                opened.add_line(DVec2::new(0.2, 0.2), DVec2::new(0.22, 0.23));
            }
            opened.set_dimension_value(dist, d.abs() * MM).unwrap();
            assert!(opened.solve().is_solved(), "{} {d} again", s.name);
            still(&opened, "again");
        }
        sk.add_line(DVec2::new(0.2, 0.2), DVec2::new(0.22, 0.23));
        assert!(sk.solve().is_solved(), "{} {d}", s.name);
        still(&sk, "a line elsewhere");
    }
}

/// An open curve that crosses itself is offset whole, as v0.4.120 did, though near the crossing its copy comes closer to the
/// other stretch than the distance.
#[test]
fn a_curve_that_crosses_itself_is_offset_whole() {
    const SPLINES: [&[(f64, f64)]; 3] = [
        &[(0.0, 0.0), (25.0, 18.0), (15.0, 30.0), (5.0, 18.0), (30.0, 0.0)],
        &[(0.0, 0.0), (40.0, 30.0), (20.0, 55.0), (0.0, 30.0), (40.0, 0.0)],
        &[(-30.0, 5.0), (0.0, 0.0), (25.0, 18.0), (15.0, 30.0), (5.0, 18.0), (30.0, 0.0), (60.0, 5.0)],
    ];
    let mut wrongs = Vec::new();
    for (k, points) in SPLINES.iter().enumerate() {
        for d in [0.5, -0.5, 2.0, -2.0, 5.0, -5.0] {
            let mut sk = Sketch::new();
            let s = spline(&mut sk, points);
            let source = sk.curve(s).unwrap();
            let made = match sk.offset(&[s], d * MM) {
                Ok(made) => made.constraints_added,
                Err(e) => { wrongs.push(format!("{k} {d}: {e:?}")); continue }
            };
            let distance = made.into_iter().find(|c| matches!(sk.constraint(*c).map(|c| &c.kind), Some(ConstraintKind::Distance { .. }))).unwrap();
            for new in [1.0, 1.2, 0.8] {
                if new != 1.0 {
                    sk.set_dimension_value(distance, d.abs() * new * MM).unwrap();
                    if !sk.solve().is_solved() { wrongs.push(format!("{k} {d} to {new}")); }
                }
                let own = copies(&sk, s);
                let off = own.iter().map(|c| off_its_stretch(&source, c, d * new * MM)).fold(0.0, f64::max);
                if own.len() != 1 || off > 1e-3 * MM || moved(&sk, s, &source) > 1e-8 {
                    wrongs.push(format!("{k} {d} at {new}: {} copies, {:.4} mm off", own.len(), off / MM));
                }
            }
        }
    }
    assert!(wrongs.is_empty(), "{wrongs:#?}");
}

/// How far `copy` is from the offset by `d` of the stretch of `source` it lies along, whatever else of it is near.
fn off_its_stretch(source: &Curve2, copy: &Curve2, d: f64) -> f64 {
    let (a, b) = source.domain();
    let offset: Vec<(DVec2, DVec2)> = (0..=4000)
        .map(|k| a + (b - a) * f64::from(k) / 4000.0)
        .map(|t| (source.point(t), source.tangent(t).normalize().perp()))
        .map(|(q, n)| (q + n * d, n))
        .collect();
    samples(copy, 50)
        .into_iter()
        .map(|p| {
            let (q, n) = offset.iter().min_by(|x, y| p.distance(x.0).total_cmp(&p.distance(y.0))).unwrap();
            if p.distance(*q) < 0.1 * MM { (p - *q).dot(*n).abs() } else { p.distance(*q) }
        })
        .fold(0.0, f64::max)
}

/// A spline that bends tighter than the distance over a hair of its length only: its offset runs backwards there so briefly
/// that it is easily passed over, and a copy not cut there would come nearer than the distance.
#[test]
fn a_spline_with_one_short_tight_bend_is_cut_there() {
    type Drawn = (&'static str, fn(&mut Sketch, &[(f64, f64)]) -> EntityId, f64, &'static [(f64, f64)]);
    let round: fn(&mut Sketch, &[(f64, f64)]) -> EntityId = |sk, p| sk.add_closed_fit_spline(&mm(p)).unwrap();
    let sets: [Drawn; 8] = [
        ("one", round, 1.0, &[(56.41, 39.96), (59.82, 33.09), (14.9, 29.93), (10.77, 19.94), (25.36, 22.24), (51.86, 25.56), (10.88, 32.9), (56.41, 39.96)]),
        ("two", round, 0.3, &[(23.57, 35.51), (40.32, 31.94), (23.32, 11.06), (20.38, 40.38), (10.11, 5.13), (23.57, 35.51)]),
        ("three", spline, 0.3, &[(21.33, 24.02), (14.93, 22.83), (24.62, 43.9), (6.96, 8.17), (35.61, 42.15)]),
        ("four", round, 0.3, &[(53.21, 43.85), (18.76, 30.35), (42.08, 9.52), (1.4, 15.65), (11.53, 3.77), (18.79, 23.08), (53.21, 43.85)]),
        ("five", round, 0.3, &[(25.92, 43.23), (47.82, 11.36), (9.54, 15.73), (21.1, 2.37), (8.12, 26.11), (25.92, 43.23)]),
        ("six", round, 0.3, &[(28.79, 19.87), (19.3, 7.33), (59.85, 26.8), (41.91, 15.27), (33.29, 20.16), (58.06, 30.55), (28.79, 19.87)]),
        ("seven", spline, 0.3, &[(28.46, 0.06), (59.67, 33.16), (39.44, 15.78), (13.13, 40.74), (55.23, 32.94), (34.17, 1.2)]),
        ("eight", poles, 1.0, &[(28.59, 27.7), (10.41, 2.97), (22.78, 38.69), (27.68, 43.98)]),
    ];
    let mut wrongs = Vec::new();
    for (name, draw, d, points) in sets {
        for d in [d, -d] {
            let mut sk = Sketch::new();
            let s = draw(&mut sk, points);
            let source = sk.curve(s).unwrap();
            let made = match sk.offset(&[s], d * MM) {
                Ok(made) => made.constraints_added,
                Err(e) => { wrongs.push(format!("{name} {d}: {e}")); continue }
            };
            let distance = made.into_iter().find(|c| matches!(sk.constraint(*c).map(|c| &c.kind), Some(ConstraintKind::Distance { .. }))).unwrap();
            let on_source = samples(&source, 8000);
            for new in [1.0, 1.1, 1.0] {
                sk.set_dimension_value(distance, d.abs() * new * MM).unwrap();
                if !sk.solve().is_solved() {
                    wrongs.push(format!("{name} {d} to {new}"));
                    continue;
                }
                let own = copies(&sk, s);
                // (One in one piece crosses itself as its source does.)
                let near = |p: DVec2| (on_source.iter().map(|q| p.distance(*q)).fold(f64::INFINITY, f64::min) - d.abs() * new * MM).abs();
                let off = match &own[..] {
                    [whole] => off_its_stretch(&source, whole, d * new * MM),
                    cut => cut.iter().flat_map(|c| samples(c, 60)).map(near).fold(0.0, f64::max),
                };
                if own.is_empty() || off > 2e-3 * MM || moved(&sk, s, &source) > 1e-8 {
                    wrongs.push(format!("{name} {d} at {new}: {} copies, {:.4} mm off", own.len(), off / MM));
                }
            }
        }
    }
    assert!(wrongs.is_empty(), "{wrongs:#?}");
}

/// The bend at the Bezier's end is tighter than 8 mm: its offset folds back before the end, 4 mm of it lie clear of the other
/// end. A figure eight has as much of it left on both sides.
#[test]
fn what_little_is_left_of_a_curve_is_offset() {
    let check = |sk: &mut Sketch, s: EntityId, d: f64, long: (f64, f64)| {
        let source = sk.curve(s).unwrap();
        let made = sk.offset(&[s], d * MM);
        assert!(made.is_ok(), "{d}: {:?}", made.err());
        assert!(sk.solve().is_solved(), "{d}");
        let copies = copies(sk, s);
        assert_eq!(wrong(&source, &copies, d * MM, 2e-7), None, "{d}");
        let length: f64 = copies.iter().map(Curve2::length).sum::<f64>() / MM;
        assert!((long.0..long.1).contains(&length), "{d}: {length}");
    };
    let mut sk = Sketch::new();
    let s = poles(&mut sk, &[(28.59, 27.7), (10.41, 2.97), (22.78, 38.69), (27.68, 43.98)]);
    check(&mut sk, s, -8.0, (3.9, 4.15));
    for d in [18.0, -18.0] {
        let mut sk = Sketch::new();
        let eight = [(0.0, 0.0), (20.0, 12.0), (40.0, 0.0), (20.0, -12.0), (0.0, 0.0), (-20.0, 12.0), (-40.0, 0.0), (-20.0, -12.0), (0.0, 0.0)];
        let s = closed_spline(&mut sk, &eight);
        check(&mut sk, s, d, (145.0, 153.0));
    }
}

/// The copy of a conic, a flat ellipse or a part of one keeps its distance to 0.0002 mm, when made and at a new distance.
#[test]
fn a_conics_or_an_ellipses_copy_keeps_its_distance() {
    let part = |t0: f64, t1: f64| move |sk: &mut Sketch| sk.add_elliptical_arc(DVec2::ZERO, DVec2::new(30.0 * MM, 0.0), 12.0 * MM, t0, t1);
    type Draw<'a> = &'a dyn Fn(&mut Sketch) -> EntityId;
    let shapes: [(&str, Draw, &[f64]); 6] = [
        ("flat ellipse", &|sk| sk.add_ellipse(DVec2::ZERO, DVec2::new(30.0 * MM, 0.0), 6.0 * MM), &[0.5, -0.5, -8.0]),
        ("long ellipse", &|sk| sk.add_ellipse(DVec2::ZERO, DVec2::new(91.0 * MM, 0.0), 40.0 * MM), &[15.0, -15.0]),
        ("part of an ellipse", &part(0.8, 2.4), &[8.0, -8.0, 14.0, -25.0]),
        ("an ellipse's end", &part(-1.0, 1.0), &[0.5, 3.0, -0.5, -25.0]),
        ("conic", &|sk| sk.add_conic(DVec2::ZERO, DVec2::new(30.0, 50.0) * MM, DVec2::new(60.0 * MM, 0.0), 0.5).unwrap(), &[0.5, -0.5, 8.0, -8.0]),
        ("a flat conic", &|sk| sk.add_conic(DVec2::ZERO, DVec2::new(30.0, 10.0) * MM, DVec2::new(60.0 * MM, 0.0), 0.3).unwrap(), &[0.5, -5.0]),
    ];
    let mut bad = Vec::new();
    for (name, draw, at) in shapes {
        for d in at {
            let mut sk = Sketch::new();
            let id = draw(&mut sk);
            let source = sk.curve(id).unwrap();
            let made = match sk.offset(&[id], d * MM) {
                Ok(made) => made,
                Err(e) => { bad.push(format!("{name} {d}: {e}")); continue }
            };
            let copies = copies(&sk, id);
            bad.extend(wrong(&source, &copies, d * MM, NEAR).map(|w| format!("{name} {d}: {w}")));
            let dim = distance_of(&sk, &made);
            for part in [0.8, 1.0] {
                sk.set_dimension_value(dim, part * d.abs() * MM).unwrap();
                let ok = sk.solve().is_solved();
                let now = curves_of(&sk, id, dim);
                bad.extend((!ok).then(|| format!("{name} {d} x {part}: not solved")));
                bad.extend(wrong(&source, &now, part * d * MM, NEAR).map(|w| format!("{name} {d} x {part}: {w}")));
                bad.extend((moved(&sk, id, &source) > 1e-9).then(|| format!("{name} {d} x {part}: the curve moved")));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The copy of a bean's outline is whole up to the tip where it is cut at its hollow, when made and at a new distance.
#[test]
fn a_beans_copy_is_whole_at_its_tip() {
    for made_at in [25.0, 37.5] {
        let mut sk = Sketch::new();
        let s = closed_spline(&mut sk, &[(0.0, 0.0), (30.0, -10.0), (50.0, 15.0), (25.0, 18.0), (10.0, 35.0), (-10.0, 20.0), (0.0, 0.0)]);
        let source = sk.curve(s).unwrap();
        let made = sk.offset(&[s], -made_at * MM).unwrap();
        let dim = distance_of(&sk, &made);
        assert_eq!(wrong(&source, &copies(&sk, s), -made_at * MM, 3e-7), None, "{made_at}");
        for d in [37.5, 25.0, 3.0, 30.0] {
            sk.set_dimension_value(dim, d * MM).unwrap();
            assert!(sk.solve().is_solved(), "{made_at} to {d}");
            assert_eq!(wrong(&source, &curves_of(&sk, s, dim), -d * MM, 3e-7), None, "{made_at} to {d}");
            assert!(moved(&sk, s, &source) < 1e-9, "{made_at} to {d}");
        }
    }
}

/// Curves 0.06 to 0.12 mm across: the fit is finer at a tiny distance, new or typed later.
#[test]
fn a_tiny_curves_copy_keeps_its_distance() {
    let s = 0.002;
    let at = |p: &[(f64, f64)]| p.iter().map(|&(x, y)| (x * s, y * s)).collect::<Vec<_>>();
    let open = at(&[(0.0, 0.0), (20.0, 15.0), (40.0, 0.0), (60.0, 15.0)]);
    let round = at(&[(0.0, 0.0), (30.0, 10.0), (60.0, 0.0), (45.0, 35.0), (15.0, 35.0)]);
    for d in [0.001, 0.004, 0.015, -0.001, -0.004, -0.015] {
        for kind in ["ellipse", "open spline", "closed spline", "line and spline"] {
            let mut sk = Sketch::new();
            let id = match kind {
                "ellipse" => sk.add_ellipse(DVec2::ZERO, DVec2::new(30.0 * MM * s, 0.0), 18.0 * MM * s),
                "closed spline" => closed_spline(&mut sk, &round),
                _ => spline(&mut sk, &open),
            };
            let mut ids = vec![id];
            if kind == "line and spline" {
                ids.push(sk.add_line(DVec2::new(-30.0, -40.0) * MM * s, DVec2::ZERO));
            }
            let sources: Vec<Curve2> = ids.iter().filter_map(|i| sk.curve(*i)).collect();
            let near: Vec<_> = sources.iter().map(|c| nearest(c, 2000)).collect();
            let made = sk.offset(&ids, d * MM).unwrap_or_else(|e| panic!("{kind} {d}: {e}"));
            let dist = distance_of(&sk, &made);
            for d in [d.abs(), 0.5 * d.abs()] {
                sk.set_dimension_value(dist, d * MM).unwrap();
                assert!(sk.solve().is_solved(), "{kind} {d}");
                let copies: Vec<DVec2> = made.created.iter().filter_map(|i| sk.curve(*i)).flat_map(|c| samples(&c, 200)).collect();
                let off = copies.iter().map(|p| (near.iter().map(|n| n(*p)).fold(f64::INFINITY, f64::min) - d * MM).abs()).fold(0.0, f64::max);
                assert!(!copies.is_empty() && off < (0.015 * d * MM).min(8e-8), "{kind} {d}: {:.7} mm off", off / MM);
            }
        }
    }
}

/// The outline of a plate with a notch 8.036 wide, picked line by line with 5 outside: once the notch's second wall is in,
/// neither wall nor the floor has a copy (live hm1228-sk-ofsnotchout: its message comes with that pick), whichever end comes first.
#[test]
fn a_notch_too_narrow_at_a_chains_end_has_no_copies() {
    let joints = [(20.135, 20.138), (80.098, 20.138), (80.098, 60.010), (54.135, 60.010), (54.135, 40.074), (46.098, 40.074), (46.098, 60.010), (20.135, 60.010)];
    let copies = |picked: &[usize]| {
        let mut sk = Sketch::new();
        let p: Vec<EntityId> = joints.iter().map(|q| sk.add_point(DVec2::new(q.0, q.1) * MM)).collect();
        let lines: Vec<EntityId> = (0..8).map(|k| sk.add_line_between(p[k], p[(k + 1) % 8]).unwrap()).collect();
        let picked: Vec<EntityId> = picked.iter().map(|&k| lines[k]).collect();
        let made = sk.offset(&picked, -5.0 * MM).unwrap();
        let ends = |c: noshape_sketch::Curve2| { let (a, b) = (c.start_point() / MM, c.end_point() / MM); [a.x.min(b.x), a.y.min(b.y), a.x.max(b.x), a.y.max(b.y)].map(|x| (x * 1e3).round() / 1e3) };
        made.created.iter().filter_map(|i| sk.curve(*i)).map(ends).collect::<Vec<_>>()
    };
    let (bottom, right) = ([20.135, 15.138, 85.098, 15.138], [85.098, 15.138, 85.098, 65.01]);
    assert_eq!(copies(&[0, 1, 2, 3, 4, 5]), [bottom, right, [54.135, 65.01, 85.098, 65.01]]);
    // (The other way round: the notch's walls and floor, then the two lines beside them.)
    let (left, top) = ([15.135, 20.138, 15.135, 65.01], [15.135, 65.01, 46.098, 65.01]);
    let mut mirrored = copies(&[7, 6, 5, 4, 3]);
    mirrored.sort_by(|a, b| a[2].total_cmp(&b[2]));
    assert_eq!(mirrored, [left, top]);
}

/// `sk` as an older version saved it, with nothing noted of its offsets.
fn without_offset_hints(sk: &Sketch) -> Sketch {
    let mut saved = serde_json::to_value(sk).unwrap();
    for c in saved["constraints"].as_object_mut().unwrap().values_mut() {
        if let Some(hints) = c.get_mut("hints").and_then(|h| h.as_object_mut()) {
            hints.retain(|k, _| !k.starts_with("offset_"));
        }
    }
    serde_json::from_value(saved).unwrap()
}

/// Split, or with a piece taken out, a copy has pieces nothing holds: at a new distance all of them are on it, the curve
/// stays, and the first distance gives them back (OFFSET-EDIT-KEEPS-THE-ORIGINAL).
#[test]
fn every_piece_of_a_cut_copy_takes_a_new_distance() {
    let conic = Shape { name: "conic", draw: |sk| sk.add_conic(DVec2::ZERO, DVec2::new(20.0, 25.0) * MM, DVec2::new(40.0, 0.0) * MM, 0.6).unwrap(), at: &[] };
    let arc = Shape { name: "arc", draw: |sk| sk.add_arc_angles(DVec2::ZERO, 20.0 * MM, 0.3, 2.6), at: &[] };
    let line = Shape { name: "line", draw: |sk| sk.add_line(DVec2::ZERO, DVec2::new(40.0, 10.0) * MM), at: &[] };
    let circle = Shape { name: "circle", draw: |sk| sk.add_circle(DVec2::ZERO, 20.0 * MM), at: &[] };
    let mut bad = Vec::new();
    for (s, d) in [(&SHAPES[0], 2.0), (&SHAPES[0], 8.0), (&SHAPES[1], -2.0), (&SHAPES[2], 3.0), (&SHAPES[2], -3.0), (&SHAPES[3], 3.0), (&SHAPES[4], 3.0), (&conic, 3.0), (&conic, -3.0), (&line, 3.0), (&line, -3.0), (&circle, 3.0), (&circle, -3.0), (&arc, 3.0), (&arc, -3.0)] {
        for (what, old) in [("split", false), ("piece deleted", false), ("trim middle", false), ("split", true), ("piece deleted", true), ("trim middle", true)] {
            let (mut sk, src, dist) = offset_of(s, d);
            let from = sk.curve(src).unwrap();
            let id = sk.entities().find(|e| e.id != src && e.handle_of != Some(src) && sk.curve(e.id).is_some()).unwrap().id;
            let c = sk.curve(id).unwrap();
            let (a, b) = c.domain();
            let at = |f: f64| c.point(a + f * (b - a));
            let mut lines = Vec::new();
            if what == "trim middle" {
                lines.extend([0.3, 0.6].map(|f| {
                    let l = sk.add_line(at(f) + (c.point(a + (f - 0.01) * (b - a)) - at(f)).normalize().perp() * 6.0 * MM, at(f) - (c.point(a + (f - 0.01) * (b - a)) - at(f)).normalize().perp() * 6.0 * MM);
                    sk.add_constraint(ConstraintKind::Fix { entity: l }).unwrap();
                    l
                }));
                sk.trim(id, at(0.45)).unwrap();
            } else {
                let cut = sk.split_closed(id, at(0.3), at(0.6)).unwrap();
                if what == "piece deleted" {
                    let new = cut.created.iter().copied().find(|e| sk.curve(*e).is_some()).unwrap();
                    if !c.is_closed() {
                        sk.split(new, at(0.6)).unwrap();
                    }
                    sk.remove_entities(&[new]);
                }
            }
            let left = |sk: &Sketch| -> Vec<Curve2> { sk.entities().filter(|e| e.id != src && e.handle_of != Some(src) && !lines.contains(&e.id)).filter_map(|e| sk.curve(e.id)).collect() };
            let name = format!("{} {d} {what}{}", s.name, if old { ", saved before 0.4.121" } else { "" });
            assert!(sk.solve().is_solved(), "{name}");
            if old {
                sk = without_offset_hints(&sk);
            }
            let was = left(&sk);
            // (A fold parts the whole copy too, or joins it.)
            let whole = |d: f64| {
                let (sk, src, _) = offset_of(s, d);
                copies(&sk, src).len()
            };
            for new in [1.05 * d, 0.75 * d, 1.3 * d, d] {
                let count = was.len() + whole(new) - whole(d);
                sk.set_dimension_value(dist, new.abs() * MM).unwrap();
                sk.scale_for_edit(dist);
                let solved = sk.solve_with(&sk.dimension_edit_options(dist)).is_solved();
                let now = left(&sk);
                let near = nearest(&from, 1000);
                let off = now.iter().flat_map(|c| samples(c, 60)).map(|p| (near(p) - new.abs() * MM).abs()).fold(0.0, f64::max);
                let gone = moved(&sk, src, &from);
                // (A trimmed end stays on the line it was trimmed to.)
                let ends = || now.iter().flat_map(|c| [c.start_point(), c.end_point()]);
                let apart = lines.iter().map(|l| ends().map(|p| sk.curve(*l).unwrap().closest(p).2).fold(f64::MAX, f64::min)).fold(0.0, f64::max);
                if apart > 1e-6 {
                    bad.push(format!("{name} to {new:.3}: an end is {:.5} mm off its line", apart / MM));
                }
                if !solved || off > 2.3e-7 || gone > 1e-8 || now.len() != count {
                    bad.push(format!("{name} to {new:.3}: solved {solved}, {} pieces of {}, {:.7} mm off, moved {:.5}", now.len(), count, off / MM, gone / MM));
                }
            }
            let now = left(&sk);
            let apart = |a: &Curve2, b: &Curve2| a.start_point().distance(b.start_point()).max(a.end_point().distance(b.end_point()));
            let back = was.iter().map(|a| now.iter().map(|b| apart(a, b)).fold(f64::MAX, f64::min)).fold(0.0, f64::max);
            if back > 2e-6 {
                bad.push(format!("{name} back: {:.5} mm off", back / MM));
            }
        }
    }
    assert!(bad.is_empty(), "{} wrong:\n{}", bad.len(), bad.join("\n"));
}

/// A line offset together with a spline, saved by 0.4.120: nothing said that the spline's copy was the spline's. At a new
/// distance both copies are on it, cut or whole, and the first distance gives them back.
#[test]
fn a_splines_copy_nothing_ties_to_it_takes_the_new_distance_with_the_lines() {
    let mut bad = Vec::new();
    for (shape, d) in [("line and spline", 3.0), ("line and spline", -3.0), ("line, spline, line", 3.0), ("line, spline, line", -3.0), ("loop", 3.0), ("loop", -3.0)] {
        for cut in ["whole", "split", "piece deleted", "line split"] {
            let mut sk = Sketch::new();
            let at = |x: f64, y: f64| DVec2::new(x, y) * MM;
            let p: Vec<EntityId> = [at(-40.0, 0.0), at(0.0, 0.0), at(22.0, 39.0), at(-40.0, 60.0)].map(|q| sk.add_point(q)).to_vec();
            let inner: Vec<EntityId> = [at(7.5, 13.0), at(8.0, 30.0)].map(|q| sk.add_point(q)).to_vec();
            let line = sk.add_line_between(p[0], p[1]).unwrap();
            let spline = sk.add_entity(Geometry::FitSpline { points: vec![p[1], inner[0], inner[1], p[2]], handles: None }, false, false).unwrap();
            let mut sources = vec![line, spline];
            if shape != "line and spline" {
                sources.push(sk.add_line_between(p[2], p[3]).unwrap());
            }
            if shape == "loop" {
                sources.push(sk.add_line_between(p[3], p[0]).unwrap());
            }
            let before: Vec<EntityId> = sk.entities().map(|e| e.id).collect();
            sk.offset(&sources, d * MM).unwrap();
            let mut sk = without_offset_hints(&sk);
            let untied: Vec<ConstraintId> = sk.constraints().filter(|c| matches!(c.kind, ConstraintKind::OffsetPair { source, .. } if source == spline)).map(|c| c.id).collect();
            for c in &untied {
                sk.remove_constraint(*c).unwrap();
            }
            let dist = sk.constraints().find(|c| matches!(c.kind, ConstraintKind::Distance { .. })).unwrap().id;
            let copy = |sk: &Sketch, spline: bool| {
                let of = |e: &&noshape_sketch::Entity| !before.contains(&e.id) && sk.curve(e.id).is_some_and(|c| if spline { matches!(c, Curve2::Nurbs(_)) } else { matches!(c, Curve2::Line { .. }) });
                sk.entities().find(of).unwrap().id
            };
            if cut != "whole" {
                let id = copy(&sk, cut != "line split");
                let c = sk.curve(id).unwrap();
                let (a, b) = c.domain();
                let new = sk.split_closed(id, c.point(a + 0.3 * (b - a)), c.point(a + 0.6 * (b - a))).unwrap().created.into_iter().find(|e| sk.curve(*e).is_some()).unwrap();
                if cut == "piece deleted" {
                    sk.remove_entities(&[new]);
                }
            }
            let curves: Vec<Curve2> = sources.iter().map(|s| sk.curve(*s).unwrap()).collect();
            // At an outer corner the copies run on to meet: what they are offset from runs on straight.
            let onwards: Vec<Curve2> = curves
                .iter()
                .flat_map(|c| {
                    let (a, b) = c.domain();
                    let step = 1e-6 * (b - a);
                    [(c.point(a), c.point(a + step)), (c.point(b), c.point(b - step))].map(|(end, inside)| Curve2::Line { a: end, b: end + (end - inside).normalize() * 40.0 * MM })
                })
                .collect();
            let left = |sk: &Sketch| -> Vec<Curve2> { sk.entities().filter(|e| !before.contains(&e.id) && e.handle_of.is_none()).filter_map(|e| sk.curve(e.id)).collect() };
            let was = left(&sk);
            for new in [1.05 * d, 0.75 * d, 1.3 * d, d] {
                sk.set_dimension_value(dist, new.abs() * MM).unwrap();
                sk.scale_for_edit(dist);
                let solved = sk.solve_with(&sk.dimension_edit_options(dist)).is_solved();
                let now = left(&sk);
                let near: Vec<_> = curves.iter().chain(&onwards).map(|c| nearest(c, 1000)).collect();
                let off = now.iter().flat_map(|c| samples(c, 60)).map(|p| near.iter().map(|n| (n(p) - new.abs() * MM).abs()).fold(f64::MAX, f64::min)).fold(0.0, f64::max);
                let gone = sources.iter().zip(&curves).map(|(s, c)| moved(&sk, *s, c)).fold(0.0, f64::max);
                if !solved || off > 2.3e-7 || gone > 1e-8 || now.len() != was.len() {
                    bad.push(format!("{shape} {d} {cut} to {new:.3}: solved {solved}, {} pieces of {}, {:.5} mm off, moved {:.5}", now.len(), was.len(), off / MM, gone / MM));
                }
            }
            let now = left(&sk);
            let apart = |a: &Curve2, b: &Curve2| a.start_point().distance(b.start_point()).max(a.end_point().distance(b.end_point()));
            let back = was.iter().map(|a| now.iter().map(|b| apart(a, b)).fold(f64::MAX, f64::min)).fold(0.0, f64::max);
            if back > 2e-6 {
                bad.push(format!("{shape} {d} {cut} back: {:.5} mm off", back / MM));
            }
        }
    }
    assert!(bad.is_empty(), "{} wrong:\n{}", bad.len(), bad.join("\n"));
}

/// A copy v0.4.120 made of a line and a spline, with an arc round their outer corner, cut there or on the spline (qa's trim120).
#[test]
fn a_cut_copy_with_an_arc_round_its_corner_takes_a_new_distance() {
    let mut bad = Vec::new();
    for name in ["split", "trimmed", "piece_deleted"] {
        let path = format!("{}/tests/fixtures/offset_0120/line_spline-{name}.json", env!("CARGO_MANIFEST_DIR"));
        let mut sk: Sketch = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let (dist, line, d) = sk
            .constraints()
            .find_map(|c| match c.kind {
                ConstraintKind::Distance { a, value, .. } if c.driving => Some((c.id, a, value)),
                _ => None,
            })
            .unwrap();
        let spline = sk.entities().find(|e| matches!(e.geometry, Geometry::FitSpline { .. })).unwrap().id;
        let sources = [line, spline].map(|s| (s, sk.curve(s).unwrap()));
        let near = [nearest(&sources[0].1, 2000), nearest(&sources[1].1, 2000)];
        let off = |sk: &Sketch, id: EntityId, d: f64| samples(&sk.curve(id).unwrap(), 60).into_iter().map(|p| (near[0](p).min(near[1](p)) - d).abs()).fold(0.0, f64::max);
        let all: Vec<(EntityId, Curve2)> = sk.entities().filter(|e| e.handle_of.is_none() && e.id != line && e.id != spline).filter_map(|e| Some((e.id, sk.curve(e.id)?))).collect();
        let (copies, others): (Vec<_>, Vec<_>) = all.into_iter().partition(|c| off(&sk, c.0, d) < 1e-6);
        assert!(copies.len() > 2, "{name}: {} pieces", copies.len());
        for new in [1.05 * d, 0.75 * d, 1.3 * d, d] {
            sk.set_dimension_value(dist, new).unwrap();
            sk.scale_for_edit(dist);
            let solved = sk.solve_with(&sk.dimension_edit_options(dist)).is_solved();
            let far = copies.iter().map(|c| off(&sk, c.0, new)).fold(0.0, f64::max);
            // (The line that cut the copy is on nothing else: it goes along as it is, live2 hm1231-sk-ofstrimarc3 t1.)
            let turned = |(s, c): &(EntityId, Curve2)| match sk.curve(*s) {
                Some(l @ Curve2::Line { .. }) => ((l.end_point() - l.start_point()) - (c.end_point() - c.start_point())).length(),
                _ => moved(&sk, *s, c),
            };
            let gone = sources.iter().map(|(s, c)| moved(&sk, *s, c)).chain(others.iter().map(turned)).fold(0.0, f64::max);
            if !solved || far > 2.3e-7 || gone > 1e-8 {
                bad.push(format!("{name} to {:.3}: solved {solved}, {:.5} mm off, others moved {:.5}", new / MM, far / MM, gone / MM));
            }
        }
        let back = copies.iter().map(|(c, was)| moved(&sk, *c, was)).fold(0.0, f64::max);
        if back > 2e-6 {
            bad.push(format!("{name} back: {:.5} mm off", back / MM));
        }
    }
    assert!(bad.is_empty(), "{} wrong:\n{}", bad.len(), bad.join("\n"));
}
