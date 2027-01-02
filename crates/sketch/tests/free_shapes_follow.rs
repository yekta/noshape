//! What has no size or place of its own follows new values without folding over: one step or many, back is as drawn.
use noshape_sketch::*;

const MM: f64 = 1e-3;
const AMOUNTS: [f64; 8] = [0.05, 0.1, 0.3, 0.5, 0.7, 0.9, 1.0, -0.3];

fn v(x: f64, y: f64) -> DVec2 {
    DVec2::new(x, y) * MM
}

/// A drawn sketch, the dimensions that change with what they change by (mm at 1), and how far a point may go then.
struct Case {
    name: &'static str,
    sk: Sketch,
    values: Vec<(ConstraintId, f64)>,
    reach: f64,
}

impl Case {
    fn at(&self, from: &Sketch, t: f64) -> (Sketch, SolveReport) {
        let mut sk = from.clone();
        for (id, by) in &self.values {
            let drawn = self.sk.constraint(*id).unwrap().value().unwrap();
            sk.set_dimension_value(*id, drawn + by * MM * t).unwrap();
        }
        let r = sk.solve_with(&SolveOptions { constructive: true, ..Default::default() });
        (sk, r)
    }

    fn lines(&self) -> Vec<EntityId> {
        self.sk.entities().filter(|e| e.kind() == EntityKind::Line && !e.construction).map(|e| e.id).collect()
    }
}

fn along(sk: &Sketch, l: EntityId) -> DVec2 {
    let (a, b) = sk.endpoints(l).unwrap();
    sk.point(b).unwrap() - sk.point(a).unwrap()
}

fn farthest(a: &Sketch, b: &Sketch) -> f64 {
    a.entities().filter_map(|e| Some(a.point(e.id)?.distance(b.point(e.id)?))).fold(0.0, f64::max) / MM
}

fn level(sk: &mut Sketch, l: EntityId) {
    sk.add_constraint(ConstraintKind::Horizontal { a: l, b: None }).unwrap();
}

fn upright(sk: &mut Sketch, l: EntityId) {
    sk.add_constraint(ConstraintKind::Vertical { a: l, b: None }).unwrap();
}

fn tangent(sk: &mut Sketch, a: EntityId, b: EntityId) {
    sk.add_constraint(ConstraintKind::Tangent { a, b }).unwrap();
}

fn distance(sk: &mut Sketch, a: EntityId, b: EntityId, mm: f64) -> ConstraintId {
    sk.add_constraint(ConstraintKind::Distance { a, b, value: mm * MM, mode: DistanceMode::Center }).unwrap()
}

fn radius(sk: &mut Sketch, curve: EntityId, mm: f64) -> ConstraintId {
    sk.add_constraint(ConstraintKind::Radius { curve, value: mm * MM }).unwrap()
}

/// Half a bottle: a shoulder arc whose height is free and a neck whose place across is, joined by a short slanted line.
fn bottle() -> Case {
    let mut sk = Sketch::new();
    let origin = sk.add_point(DVec2::ZERO);
    sk.set_external(origin, true).unwrap();
    let at = [
        (0.0, 0.0), (-31.0, 0.0), (-31.0, 121.717607338), (0.0, 0.0), (0.0, 148.0), (-17.8, 148.0), (-17.8, 134.5), (-23.539669123, 134.5),
        (-23.539670669, 133.2), (-23.994669461, 131.982224939), (-23.539669123, 131.326499127), (-23.539669123, 130.744953051), (-23.942553721, 130.111138125),
        (-26.395613128, 128.96120735), (-23.0, 121.717602482), (-24.239669123, 130.744953901), (-24.239669123, 131.326500023), (-23.539669123, 130.3), (-23.539669123, 131.9),
    ];
    let p: Vec<EntityId> = at.iter().map(|(x, y)| sk.add_point(v(*x, *y))).collect();
    let mut line = |a: usize, b: usize| sk.add_line_between(p[a], p[b]).unwrap();
    let (base, side, axis, top, collar, ledge, neck, slant) = (line(0, 1), line(1, 2), line(3, 4), line(4, 5), line(5, 6), line(6, 7), line(10, 11), line(12, 13));
    let mut arc = |c: usize, a: usize, b: usize| sk.add_arc_between(p[c], p[a], p[b]).unwrap();
    let (upper, shoulder, lower, middle) = (arc(8, 7, 9), arc(14, 13, 2), arc(15, 12, 11), arc(16, 10, 9));
    let (low, high) = (p[17], p[18]);
    for (a, b) in [(p[0], origin), (p[3], origin), (low, slant), (low, neck), (high, neck), (high, upper)] {
        sk.add_constraint(ConstraintKind::Coincident { a, b }).unwrap();
    }
    for l in [base, top, ledge] {
        level(&mut sk, l);
    }
    for l in [side, axis, collar, neck] {
        upright(&mut sk, l);
    }
    sk.add_constraint(ConstraintKind::Vertical { a: high, b: Some(p[7]) }).unwrap();
    for (a, b) in [(upper, ledge), (slant, shoulder), (shoulder, side), (neck, lower), (slant, lower), (upper, middle), (neck, middle)] {
        tangent(&mut sk, a, b);
    }
    sk.add_constraint(ConstraintKind::Equal { a: middle, b: lower }).unwrap();
    let values = vec![
        (distance(&mut sk, axis, side, 31.0), 3.5),
        (distance(&mut sk, top, base, 148.0), -11.0),
        (distance(&mut sk, top, ledge, 13.5), 2.9),
        (radius(&mut sk, upper, 1.3), -0.2),
        (radius(&mut sk, shoulder, 8.0), 0.5),
        (distance(&mut sk, collar, axis, 17.8), 1.9),
        (distance(&mut sk, high, low, 1.6), -0.12),
        (radius(&mut sk, lower, 0.7), 0.15),
    ];
    Case { name: "bottle", sk, values, reach: 16.0 }
}

/// A level and an upright line of given lengths, rounded by an arc without a radius.
fn free_round() -> Case {
    let mut sk = Sketch::new();
    let origin = sk.add_point(DVec2::ZERO);
    sk.set_external(origin, true).unwrap();
    let p: Vec<EntityId> = [(0.0, 0.0), (21.0, 0.0), (27.0, 6.0), (27.0, 19.0), (21.0, 6.0)].iter().map(|(x, y)| sk.add_point(v(*x, *y))).collect();
    let (a, b) = (sk.add_line_between(p[0], p[1]).unwrap(), sk.add_line_between(p[2], p[3]).unwrap());
    let arc = sk.add_arc_between(p[4], p[1], p[2]).unwrap();
    sk.add_constraint(ConstraintKind::Coincident { a: p[0], b: origin }).unwrap();
    level(&mut sk, a);
    upright(&mut sk, b);
    tangent(&mut sk, a, arc);
    tangent(&mut sk, arc, b);
    let values = vec![(distance(&mut sk, p[0], b, 27.0), -14.0), (distance(&mut sk, a, p[3], 19.0), -9.0)];
    Case { name: "free round", sk, values, reach: 24.0 }
}

/// Two level lines at a distance, joined by two arcs of no size with a slanted line between them (an S).
fn free_s() -> Case {
    let mut sk = Sketch::new();
    let origin = sk.add_point(DVec2::ZERO);
    sk.set_external(origin, true).unwrap();
    let (s, c) = 40f64.to_radians().sin_cos();
    let n = DVec2::new(-s, c);
    let (c1, r1) = (DVec2::new(18.0, 5.0), 5.0);
    let e1 = c1 - n * r1;
    let e2 = e1 + DVec2::new(c, s) * 4.0;
    let r2 = 6.5;
    let c2 = e2 - n * r2;
    let top = c2 + DVec2::Y * r2;
    let p: Vec<EntityId> = [DVec2::ZERO, DVec2::new(18.0, 0.0), c1, e1, e2, c2, top, DVec2::new(44.0, top.y)].iter().map(|q| sk.add_point(*q * MM)).collect();
    let (a, slant, b) = (sk.add_line_between(p[0], p[1]).unwrap(), sk.add_line_between(p[3], p[4]).unwrap(), sk.add_line_between(p[6], p[7]).unwrap());
    let (low, high) = (sk.add_arc_between(p[2], p[1], p[3]).unwrap(), sk.add_arc_between(p[5], p[6], p[4]).unwrap());
    sk.add_constraint(ConstraintKind::Coincident { a: p[0], b: origin }).unwrap();
    level(&mut sk, a);
    level(&mut sk, b);
    for (x, y) in [(a, low), (low, slant), (slant, high), (high, b)] {
        tangent(&mut sk, x, y);
    }
    let h = top.y;
    let w = sk.add_constraint(ConstraintKind::HorizontalDistance { a: p[0], b: p[7], value: 44.0 * MM }).unwrap();
    let values = vec![(distance(&mut sk, a, b, h), -0.7 * h), (w, -16.0)];
    Case { name: "free S", sk, values, reach: 33.0 }
}

/// A circle without a size or a place, tangent to a level and an upright side of a dimensioned corner.
fn free_circle() -> Case {
    let mut sk = Sketch::new();
    let origin = sk.add_point(DVec2::ZERO);
    sk.set_external(origin, true).unwrap();
    let p: Vec<EntityId> = [(0.0, 0.0), (0.0, 23.0), (37.0, 23.0), (37.0, 0.0)].iter().map(|(x, y)| sk.add_point(v(*x, *y))).collect();
    let l: Vec<EntityId> = (0..4).map(|k| sk.add_line_between(p[k], p[(k + 1) % 4]).unwrap()).collect();
    sk.add_constraint(ConstraintKind::Coincident { a: p[0], b: origin }).unwrap();
    for k in [1, 3] {
        level(&mut sk, l[k]);
    }
    for k in [0, 2] {
        upright(&mut sk, l[k]);
    }
    let circle = sk.add_circle(v(31.5, 17.5), 5.5 * MM);
    tangent(&mut sk, circle, l[1]);
    tangent(&mut sk, circle, l[2]);
    let values = vec![(distance(&mut sk, l[0], l[2], 37.0), -19.0), (distance(&mut sk, l[3], l[1], 23.0), -12.0)];
    Case { name: "free circle", sk, values, reach: 32.0 }
}

/// A spline without a size, running on from a level line into an upright one.
fn free_spline() -> Case {
    let mut sk = Sketch::new();
    let origin = sk.add_point(DVec2::ZERO);
    sk.set_external(origin, true).unwrap();
    let p: Vec<EntityId> = [(0.0, 0.0), (20.0, 0.0), (31.0, 12.0), (31.0, 25.0)].iter().map(|(x, y)| sk.add_point(v(*x, *y))).collect();
    let (a, b) = (sk.add_line_between(p[0], p[1]).unwrap(), sk.add_line_between(p[2], p[3]).unwrap());
    let mid = sk.add_point(v(28.0, 4.0));
    let s = sk.add_entity(Geometry::FitSpline { points: vec![p[1], mid, p[2]], handles: None }, false, false).unwrap();
    sk.add_constraint(ConstraintKind::Coincident { a: p[0], b: origin }).unwrap();
    level(&mut sk, a);
    upright(&mut sk, b);
    tangent(&mut sk, a, s);
    tangent(&mut sk, s, b);
    let values = vec![(distance(&mut sk, p[0], b, 31.0), -12.0), (distance(&mut sk, a, p[3], 25.0), -9.0)];
    Case { name: "free spline", sk, values, reach: 24.0 }
}

fn cases() -> Vec<Case> {
    let mut all = vec![bottle(), free_round(), free_s(), free_circle(), free_spline()];
    for c in &mut all {
        let r = c.sk.solve();
        assert!(r.is_solved(), "{} as drawn: {r:?}", c.name);
    }
    all
}

#[test]
fn nothing_free_folds_over_or_jumps_at_new_values() {
    let mut bad = Vec::new();
    for c in cases() {
        for t in AMOUNTS {
            let (sk, r) = c.at(&c.sk, t);
            let far = farthest(&sk, &c.sk);
            println!("{} at {t}: {:?}, {far:.3} mm", c.name, r.status);
            if !r.is_solved() {
                bad.push(format!("{} at {t}: {:?}", c.name, r.status));
                continue;
            }
            for l in c.lines() {
                let (was, now) = (along(&c.sk, l), along(&sk, l));
                // (live runs the S's slanted line past its own start: `a_free_s_keeps_its_radii_and_its_slope`.)
                let ran_back = c.name == "free S" && t > 0.69 && was.perp_dot(now).abs() < 1e-7 * was.length() * now.length();
                if was.dot(now) <= 0.0 && !ran_back {
                    bad.push(format!("{} at {t}: {l} {:.3} -> {:.3}", c.name, was / MM, now / MM));
                }
            }
            if far > c.reach * t.abs() + 1e-6 {
                bad.push(format!("{} at {t}: a point went {far:.2} mm", c.name));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// (Holds before these rules too: what follows a value may not drift at the value it was drawn with.)
#[test]
fn back_at_the_drawn_values_is_the_drawn_shape() {
    for c in cases() {
        let (same, r) = c.at(&c.sk, 0.0);
        assert!(r.is_solved(), "{}", c.name);
        assert!(farthest(&same, &c.sk) < 1e-6, "{}", c.name);
    }
}

/// live2 openold-0101 "narrow": with the body narrower than its ring the slanted line runs on through no length at all.
#[test]
fn a_bottles_slanted_line_runs_on_past_its_end() {
    let mut c = bottle();
    c.values.truncate(1);
    c.values[0].1 = -1.0;
    let at = |sk: &Sketch, x: f64, y: f64| sk.entities().filter(|e| sk.point(e.id).is_some_and(|p| p.distance(v(x, y)) < 1e-4 * MM)).count();
    assert_eq!(at(&c.sk, -26.395613, 128.961207), 1);
    for (t, upper, centre) in [
        (5.0, (-21.395614, 131.305078), (-18.0, 124.061474)),
        (7.0, (-19.395614, 132.242626), (-16.0, 124.999022)),
        (8.0, (-18.395614, 132.711401), (-15.0, 125.467796)),
        (10.0, (-16.395614, 133.648949), (-13.0, 126.405344)),
    ] {
        let (sk, r) = c.at(&c.sk, t);
        assert!(r.is_solved(), "at {t}: {r:?}");
        for (x, y) in [upper, centre, (-23.942554, 130.111139)] {
            assert_eq!(at(&sk, x, y), 1, "at {t}: no point where live has ({x}, {y})");
        }
    }
}

/// live2 openold-0101 bottle-madeup: the slanted line keeps its direction and the neck its place, the shoulder arc follows.
#[test]
fn a_bottles_shoulder_follows_its_neck() {
    let c = bottle();
    for (t, live) in [
        (0.3, [(-23.539671, 127.250109), (-23.539671, 126.759558), (-23.968454, 126.084997), (-27.359282, 124.495465), (-23.9, 117.116043)]),
        (0.6, [(-23.539671, 123.175339), (-23.539671, 122.774162), (-23.994354, 122.058856), (-28.322950, 120.029723), (-24.8, 112.514483)]),
        (1.0, [(-23.539671, 117.745007), (-23.539671, 117.460301), (-24.028887, 116.690668), (-29.607840, 114.075399), (-26.0, 106.379070)]),
        (1.6, [(-23.539671, 109.605843), (-23.539671, 109.489510), (-24.080686, 108.638386), (-31.535176, 105.143914), (-27.8, 97.175949)]),
    ] {
        let (sk, r) = c.at(&c.sk, t);
        assert!(r.is_solved(), "at {t}: {r:?}");
        let drawn = [(-23.539669123, 131.326499127), (-23.539669123, 130.744953051), (-23.942553721, 130.111138125), (-26.395613128, 128.96120735), (-23.0, 121.717602482)];
        for (was, (x, y)) in drawn.iter().zip(live) {
            let p = c.sk.entities().filter(|e| e.kind() == EntityKind::Point).map(|e| e.id).min_by(|a, b| c.sk.point(*a).unwrap().distance(v(was.0, was.1)).total_cmp(&c.sk.point(*b).unwrap().distance(v(was.0, was.1)))).unwrap();
            let now = sk.point(p).unwrap();
            assert!(now.distance(v(x, y)) < 1e-5 * MM, "at {t}: {:.6} is not live's ({x}, {y})", now / MM);
        }
    }
}

/// live2 bottle-neck: the neck alone, wider until it stands outside the ring. Its upright goes out, the ledge runs back to the ring, and
/// nothing else moves.
#[test]
fn a_wider_neck_moves_nothing_but_itself() {
    let mut c = bottle();
    let neck = c.values[5].0;
    let points: Vec<EntityId> = c.sk.entities().filter(|e| e.kind() == EntityKind::Point && !e.external).map(|e| e.id).collect();
    for wide in [22.0, 24.0, 26.0, 29.0] {
        c.values = vec![(neck, wide - 17.8)];
        let (sk, r) = c.at(&c.sk, 1.0);
        assert!(r.is_solved(), "at {wide}: {r:?}");
        for (k, p) in points.iter().enumerate() {
            let drawn = c.sk.point(*p).unwrap();
            let live = if k == 5 || k == 6 { v(-wide, drawn.y / MM) } else { drawn };
            let now = sk.point(*p).unwrap();
            assert!(now.distance(live) < 1e-5 * MM, "point {k} at {wide}: {:.6} is not live's {:.6}", now / MM, live / MM);
        }
    }
}

/// live2 bottle-madeup-far: a body much narrower alone. Its shoulder arc goes in below the neck, which stays with its slanted line,
/// and that line runs back past its own start to reach it.
#[test]
fn a_narrower_bottle_keeps_its_neck() {
    let mut c = bottle();
    c.values.truncate(1);
    c.values[0].1 = -10.0;
    let points: Vec<EntityId> = c.sk.entities().filter(|e| e.kind() == EntityKind::Point && !e.external).map(|e| e.id).collect();
    for (t, live) in [
        (0.5, [(-26.000000, 124.061474), (-21.395614, 131.305078), (-18.000000, 124.061474), (-23.942554, 130.111139), (-23.539671, 134.500000)]),
        (0.7, [(-24.000000, 124.999022), (-19.395614, 132.242626), (-16.000000, 124.999022), (-23.942554, 130.111139), (-23.539671, 134.500000)]),
        (0.8, [(-23.000000, 125.467796), (-18.395614, 132.711401), (-15.000000, 125.467796), (-23.942554, 130.111139), (-23.539671, 134.500000)]),
        (1.0, [(-21.000000, 126.405344), (-16.395614, 133.648949), (-13.000000, 126.405344), (-23.942554, 130.111139), (-23.539671, 134.500000)]),
    ] {
        let (sk, r) = c.at(&c.sk, t);
        assert!(r.is_solved(), "at {t}: {r:?}");
        // (The side's top, the slanted line's far end, the shoulder's centre, the slanted line's start, the ledge's end.)
        for (k, (x, y)) in [2, 13, 14, 12, 7].into_iter().zip(live) {
            let now = sk.point(points[k]).unwrap();
            assert!(now.distance(v(x, y)) < 1e-5 * MM, "point {k} at {t}: {:.6} is not live's ({x}, {y})", now / MM);
        }
    }
}

/// A plate for a train: a fixed line over upright and level lines of given lengths that no distance places. 200 is the Origin.
fn train() -> (Case, std::collections::HashMap<u32, EntityId>) {
    let points: &[(u32, f64, f64)] = &[
        (0, 6.9, 4.4), (1, 6.9, 2.7), (3, 2.6, -8.3), (4, 6.9, -8.3), (6, -6.9, -8.3), (7, -2.6, -8.3), (9, -2.6, -23.6), (11, 2.6, -23.6),
        (14, -13.7, -26.900000006), (15, 13.7, -26.900000006), (17, -13.7, -69.400000006), (19, 13.7, -69.400000006), (22, -9.3, -31.2),
        (23, 9.3, -31.2), (25, 9.3, -64.9), (27, -9.3, -64.9), (30, 11.4, 4.4), (31, 11.4, -21.9), (33, 14.3, -26.900000006),
        (36, 14.3, -70.700000006), (38, -14.3, -70.700000006), (40, -14.3, -26.900000006), (42, -6.9, 4.4), (43, -11.4, 4.4), (45, -11.4, -21.9),
        (48, 6.9, 7.3), (50, 14.7, 7.3), (51, 14.7, -21.9), (53, 17.4, -26.900000006), (56, 17.4, -73.800000006), (58, -6.9, 7.3), (61, 0.0, 4.4),
        (66, -14.7, 7.3), (68, -14.7, -21.9), (70, -17.4, -26.900000006), (73, -17.4, -73.800000006), (76, 6.9, -25.7), (78, -6.9, -25.7),
        (81, 0.0, 0.0), (82, 0.0, -8.3), (84, 0.0, 2.7), (100, -21.3, 2.7), (101, 20.2, 2.7),
    ];
    let lines: &[(u32, u32, u32)] = &[
        (2, 0, 1), (5, 3, 4), (8, 6, 7), (10, 7, 9), (12, 9, 11), (13, 11, 3), (16, 14, 15), (18, 14, 17), (20, 17, 19), (21, 19, 15), (24, 22, 23),
        (26, 23, 25), (28, 25, 27), (29, 22, 27), (32, 30, 31), (34, 15, 33), (35, 31, 33), (37, 33, 36), (39, 36, 38), (41, 38, 40), (44, 42, 43),
        (46, 43, 45), (47, 45, 40), (49, 0, 48), (52, 50, 51), (54, 33, 53), (55, 51, 53), (57, 53, 56), (59, 42, 58), (62, 42, 61), (63, 0, 61),
        (64, 0, 30), (65, 50, 48), (67, 58, 66), (69, 66, 68), (71, 40, 70), (72, 68, 70), (74, 70, 73), (75, 73, 56), (77, 4, 76), (79, 6, 78),
        (80, 78, 76), (83, 81, 82), (102, 100, 101),
    ];
    let uprights = [2, 10, 18, 26, 32, 37, 41, 46, 49, 52, 57, 59, 69, 74, 77, 79, 83];
    let levels = [5, 8, 12, 16, 20, 24, 28, 34, 39, 44, 54, 62, 67, 71];
    let above: &[(u32, u32)] = &[(61, 200), (84, 200), (11, 3), (19, 15), (58, 42)];
    let beside: &[(u32, u32)] = &[(6, 4), (40, 14), (45, 31), (51, 31), (68, 31), (73, 56), (78, 76)];
    let square = [(10, 8), (12, 10), (18, 16), (20, 18), (28, 26), (32, 16)];
    let on = [(81, 200), (84, 102), (1, 102)];
    let lengths: &[(u32, f64, f64)] = &[
        (2, 1.7, 0.0), (5, 4.3, 0.56), (8, 4.3, 0.0), (10, 15.3, 0.0), (16, 27.4, 3.56), (18, 42.5, 0.0), (26, 33.7, 0.0), (24, 18.6, 2.42),
        (32, 26.3, 0.0), (34, 0.6, 0.0), (37, 43.8, 5.69), (39, 28.6, 0.0), (44, 4.5, 0.0), (49, 2.9, 0.38), (54, 3.1, 0.0), (57, 46.9, 0.0),
        (59, 2.9, 0.38), (65, 7.8, 0.0), (64, 4.5, 0.0), (67, 7.8, 1.01), (71, 3.1, 0.0), (52, 29.2, 0.0), (77, 17.4, 2.26), (83, 8.3, 0.0),
        (62, 6.9, 0.0),
    ];
    let mut sk = Sketch::new();
    let mut id = std::collections::HashMap::from([(200, sk.add_point(DVec2::ZERO))]);
    for (n, x, y) in points {
        id.insert(*n, sk.add_point(v(*x, *y)));
    }
    for (n, a, b) in lines {
        id.insert(*n, sk.add_line_between(id[a], id[b]).unwrap());
    }
    for n in [200, 102] {
        sk.set_external(id[&n], true).unwrap();
    }
    for n in uprights {
        upright(&mut sk, id[&n]);
    }
    for n in levels {
        level(&mut sk, id[&n]);
    }
    for (a, b) in above {
        sk.add_constraint(ConstraintKind::Vertical { a: id[a], b: Some(id[b]) }).unwrap();
    }
    for (a, b) in beside {
        sk.add_constraint(ConstraintKind::Horizontal { a: id[a], b: Some(id[b]) }).unwrap();
    }
    for (a, b) in square {
        sk.add_constraint(ConstraintKind::Perpendicular { a: id[&a], b: id[&b] }).unwrap();
    }
    for (a, b) in on {
        sk.add_constraint(ConstraintKind::Coincident { a: id[&a], b: id[&b] }).unwrap();
    }
    let values = lengths.iter().map(|(n, mm, by)| (sk.add_constraint(ConstraintKind::Length { curve: id[n], value: mm * MM }).unwrap(), *by)).collect();
    (Case { name: "train", sk, values, reach: 16.0 }, id)
}

/// live2 openold-0101 train-madeup: line 16, held at neither end, grows to the left; the fixed line and the points by it stay.
#[test]
fn a_plates_free_level_line_grows_to_the_left() {
    let (mut c, id) = train();
    assert!(c.sk.solve().is_solved());
    let moved: &[(u32, f64, f64)] = &[
        (3, 2.04, -6.04), (4, 6.9, -6.04), (6, -6.9, -6.04), (7, -2.6, -6.04), (9, -2.6, -21.34), (11, 2.04, -21.34), (14, -17.26, -21.21),
        (15, 13.7, -21.21), (17, -17.26, -63.71), (19, 13.7, -63.71), (23, 11.72, -31.2), (25, 11.72, -64.9), (33, 14.3, -21.21),
        (40, -14.3, -21.21), (48, 6.9, 7.68), (50, 14.690738, 7.3), (51, 14.690738, -21.9), (53, 17.4, -21.21), (56, 17.4, -68.11), (58, -6.9, 7.68),
        (66, -15.71, 7.68), (68, -15.71, -21.9), (70, -17.4, -21.21), (73, -17.4, -68.11),
    ];
    let points: Vec<u32> = id.iter().filter(|(_, e)| c.sk.point(**e).is_some()).map(|(n, _)| *n).collect();
    let (sk, r) = c.at(&c.sk, 1.0);
    assert!(r.is_solved(), "{r:?}");
    let mut off = vec![];
    for n in &points {
        let live = moved.iter().find(|m| m.0 == *n).map_or(c.sk.point(id[n]).unwrap(), |m| v(m.1, m.2));
        let ours = sk.point(id[n]).unwrap();
        if ours.distance(live) > 1e-3 * MM {
            off.push(format!("{n}: {:.6} is not live's {:.6}", ours / MM, live / MM));
        }
    }
    assert!(off.is_empty(), "{off:#?}");
    let (half, r) = c.at(&c.sk, 0.5);
    assert!(r.is_solved(), "{r:?}");
    let ours = half.point(id[&14]).unwrap();
    assert!(ours.distance(v(-15.48, -24.055)) < 1e-5 * MM, "at a half: {:.6}", ours / MM);
}

/// live2 01-01 (skasm 14:47): in a box's corner that shrinks, a circle without a size keeps its radius and follows the corner.
#[test]
fn a_free_circle_keeps_its_radius_in_a_shrinking_corner() {
    let c = free_circle();
    let circle = c.sk.entities().find(|e| matches!(e.geometry, Geometry::Circle { .. })).unwrap().id;
    for t in [0.1, 0.5, 0.7, 1.0, 0.0] {
        let (sk, r) = c.at(&c.sk, t);
        assert!(r.is_solved(), "{t}: {r:?}");
        let Some(Geometry::Circle { center, radius }) = sk.entity(circle).map(|e| e.geometry.clone()) else { panic!() };
        let want = DVec2::new(37.0 - 19.0 * t - 5.5, 23.0 - 12.0 * t - 5.5);
        let got = sk.point(center).unwrap() / MM;
        assert!((got - want).length() < 1e-5 && (radius / MM - 5.5).abs() < 1e-5, "{t}: {got:.6} r {:.6}, live {want:.6}", radius / MM);
    }
}

/// live2 01-01 (skasm 14:47): an S keeps both radii and its slope; only the slanted line gives, at last past its own start.
#[test]
fn a_free_s_keeps_its_radii_and_its_slope() {
    let c = free_s();
    // The slanted line's far end, the upper arc's centre, its level end, the top line's far end.
    let live = [
        (0.1, [(23.839175, 3.372613), (28.017295, -1.606675), (28.017295, 4.893325), (42.4, 4.893325)]),
        (0.5, [(22.083414, 1.899354), (26.261533, -3.079934), (26.261533, 3.420066), (36.0, 3.420066)]),
        (1.0, [(19.888712, 0.057781), (24.066831, -4.921508), (24.066831, 1.578492), (28.0, 1.578492)]),
        (0.0, [(24.278116, 3.740928), (28.456235, -1.238361), (28.456235, 5.261639), (44.0, 5.261639)]),
    ];
    let mut off = Vec::new();
    for (t, points) in live {
        let (sk, r) = c.at(&c.sk, t);
        assert!(r.is_solved(), "{t}: {r:?}");
        for (id, (x, y)) in (5..).zip(points) {
            let got = sk.point(EntityId(id)).unwrap() / MM;
            if (got - DVec2::new(x, y)).length() > 2e-5 {
                off.push(format!("{t}: {id} at {got:.6}, live ({x}, {y})"));
            }
        }
    }
    assert!(off.is_empty(), "{}", off.join("\n"));
}

/// A rectangle's top, bottom, left and right, each corner two points: `width` the edge its Length sits on, `held` with its
/// left side on the Origin's vertical.
fn rectangle(x: f64, top: f64, bottom: f64, across: f64, width: Option<&str>, by: (f64, f64), held: bool) -> (Case, [EntityId; 4]) {
    let mut sk = Sketch::new();
    let line = |sk: &mut Sketch, a: DVec2, b: DVec2| sk.add_line(a, b);
    let t = line(&mut sk, v(x, top), v(x + across, top));
    let b = line(&mut sk, v(x, bottom), v(x + across, bottom));
    let l = line(&mut sk, v(x, top), v(x, bottom));
    let r = line(&mut sk, v(x + across, top), v(x + across, bottom));
    let ends = |sk: &Sketch, l: EntityId| sk.endpoints(l).unwrap();
    for (p, q) in [(ends(&sk, t).0, ends(&sk, l).0), (ends(&sk, t).1, ends(&sk, r).0), (ends(&sk, b).0, ends(&sk, l).1), (ends(&sk, b).1, ends(&sk, r).1)] {
        sk.add_constraint(ConstraintKind::Coincident { a: p, b: q }).unwrap();
    }
    level(&mut sk, t);
    level(&mut sk, b);
    if held {
        let o = sk.add_point(DVec2::ZERO);
        sk.set_external(o, true).unwrap();
        for p in [ends(&sk, l).0, ends(&sk, l).1] {
            sk.add_constraint(ConstraintKind::Vertical { a: p, b: Some(o) }).unwrap();
        }
    } else {
        upright(&mut sk, l);
    }
    sk.add_constraint(ConstraintKind::Parallel { a: r, b: l }).unwrap();
    let mut values = Vec::new();
    if let Some(w) = width {
        let id = sk.add_constraint(ConstraintKind::Length { curve: if w == "top" { t } else { b }, value: across * MM }).unwrap();
        values.push((id, by.0));
    }
    let id = sk.add_constraint(ConstraintKind::Length { curve: r, value: (top - bottom) * MM }).unwrap();
    values.push((id, by.1));
    (Case { name: "rectangle", sk, values, reach: 20.0 }, [t, b, l, r])
}

/// live2 01-01 (six1, six2, six7): of a rectangle's two level edges the one with a Length of its own stays, and the left
/// side does; with only the height dimensioned the bottom stays.
#[test]
fn a_rectangles_edge_with_its_own_length_stays() {
    // (x, top, bottom, across, the width's edge, width and height by, on the Origin's vertical) -> (right, top, bottom).
    let live = [
        ((0.0, 47.0, -58.0, 29.0, Some("top"), (5.0, -13.0), true), (34.0, 47.0, -45.0)),
        ((0.0, 47.0, -58.0, 29.0, Some("top"), (5.0, 13.0), true), (34.0, 47.0, -71.0)),
        ((0.0, 47.0, -58.0, 29.0, Some("bottom"), (5.0, -13.0), true), (34.0, 34.0, -58.0)),
        ((0.0, 47.0, -58.0, 29.0, None, (0.0, -13.0), true), (29.0, 34.0, -58.0)),
        ((-48.0, 57.0, 13.0, 31.0, Some("bottom"), (7.0, -8.0), false), (-10.0, 49.0, 13.0)),
        ((-48.0, 57.0, 13.0, 31.0, Some("top"), (7.0, -8.0), false), (-10.0, 57.0, 21.0)),
    ];
    for ((x, top, bottom, across, width, by, held), (right, t1, b1)) in live {
        let (case, [t, b, ..]) = rectangle(x, top, bottom, across, width, by, held);
        for at in [0.5, 1.0] {
            let (sk, r) = case.at(&case.sk, at);
            assert!(r.is_solved(), "{width:?} by {by:?} at {at}");
            let to = |was: f64, now: f64| was + (now - was) * at;
            for (l, y) in [(t, to(top, t1)), (b, to(bottom, b1))] {
                let (p, q) = sk.endpoints(l).unwrap();
                let (p, q) = (sk.point(p).unwrap(), sk.point(q).unwrap());
                let (far, near) = (v(to(x + across, right), y), v(x, y));
                assert!(p.distance(near) < 1e-8 && q.distance(far) < 1e-8, "{width:?} by {by:?}, {held}, at {at}: {} {}, live {} {}", p / MM, q / MM, near / MM, far / MM);
            }
        }
    }
}

/// live2 01-01 (six3): a level line 24 long and an upright 21 long from one corner; the corner stays, the far ends move.
#[test]
fn two_lines_keep_the_corner_they_start_from() {
    let mut sk = Sketch::new();
    let across = sk.add_line(v(-27.0, 51.0), v(-3.0, 51.0));
    let down = sk.add_line(v(-27.0, 51.0), v(-27.0, 30.0));
    let (a, b) = (sk.endpoints(across).unwrap(), sk.endpoints(down).unwrap());
    sk.add_constraint(ConstraintKind::Coincident { a: a.0, b: b.0 }).unwrap();
    level(&mut sk, across);
    upright(&mut sk, down);
    let w = sk.add_constraint(ConstraintKind::Length { curve: across, value: 24.0 * MM }).unwrap();
    let h = sk.add_constraint(ConstraintKind::Length { curve: down, value: 21.0 * MM }).unwrap();
    let case = Case { name: "corner", sk, values: vec![(w, 4.0), (h, -5.0)], reach: 10.0 };
    for t in [0.5, 1.0] {
        let (sk, r) = case.at(&case.sk, t);
        assert!(r.is_solved());
        for (p, live) in [(a.0, v(-27.0, 51.0)), (a.1, v(-3.0 + 4.0 * t, 51.0)), (b.1, v(-27.0, 30.0 + 5.0 * t))] {
            assert!(sk.point(p).unwrap().distance(live) < 1e-8, "at {t}: {}, live {}", sk.point(p).unwrap() / MM, live / MM);
        }
    }
}

/// live2 01-01 (six2, six8): a rectangle keeps its left side at a new width, with its construction diagonal and a circle on
/// the diagonal's middle as well.
#[test]
fn a_rectangle_with_a_diagonal_keeps_its_left_side() {
    let (x, across, top, bottom) = (-48.0, 31.0, 57.0, 13.0);
    let mut sk = Sketch::new();
    let corners = [(x, bottom), (x + across, bottom), (x + across, top), (x, top)].map(|(x, y)| sk.add_point(v(x, y)));
    let [low, right, high, left] = [0, 1, 2, 3].map(|i| sk.add_line_between(corners[i], corners[(i + 1) % 4]).unwrap());
    let diagonal = sk.add_entity(Geometry::Line { start: corners[0], end: corners[2] }, true, false).unwrap();
    let middle = sk.add_point(v(x + across / 2.0, (top + bottom) / 2.0));
    let circle = sk.add_entity(Geometry::Circle { center: middle, radius: 6.0 * MM }, false, false).unwrap();
    for kind in [
        ConstraintKind::Perpendicular { a: high, b: left },
        ConstraintKind::Parallel { a: low, b: high },
        ConstraintKind::Parallel { a: left, b: right },
        ConstraintKind::Horizontal { a: high, b: None },
        ConstraintKind::Midpoint { point: middle, curve: diagonal },
        ConstraintKind::Length { curve: right, value: (top - bottom) * MM },
        ConstraintKind::Diameter { curve: circle, value: 12.0 * MM },
    ] {
        sk.add_constraint(kind).unwrap();
    }
    let width = sk.add_constraint(ConstraintKind::Length { curve: high, value: across * MM }).unwrap();
    for wide in [34.0, 38.0, 24.0] {
        let mut sk = sk.clone();
        sk.set_dimension_value(width, wide * MM).unwrap();
        assert!(sk.solve_with(&SolveOptions { analyze: false, constructive: true, ..Default::default() }).is_solved());
        let at = corners.map(|p| sk.point(p).unwrap());
        let live = [(x, bottom), (x + wide, bottom), (x + wide, top), (x, top)].map(|(x, y)| v(x, y));
        assert!(at.iter().zip(live).all(|(a, b)| a.distance(b) < 1e-8), "width {wide}: {at:?}");
        assert!(sk.point(middle).unwrap().distance(v(x + wide / 2.0, (top + bottom) / 2.0)) < 1e-8, "width {wide}: the circle");
    }
}

/// A level line under two slanted sides goes down with the arc it ends on: its free corners go straight down, and the sides'
/// upper ends stay on the level lines above.
#[test]
fn a_slanted_side_stays_on_its_upper_level_line() {
    let mut sk = Sketch::new();
    let origin = sk.add_point(DVec2::ZERO);
    sk.set_external(origin, true).unwrap();
    let upper = [(0.0, 0.0), (-19.0, 0.0), (19.0, 0.0), (-26.0, 0.0), (26.0, 0.0)].map(|(x, y)| sk.add_point(v(x, y)));
    let lower = [(0.0, -45.0), (21.0, -45.0), (-21.0, -45.0), (-31.0, -45.0), (31.0, -45.0)].map(|(x, y)| sk.add_point(v(x, y)));
    let bowl = sk.add_entity(Geometry::Arc { center: upper[0], start: upper[1], end: upper[2] }, false, false).unwrap();
    let arch = sk.add_entity(Geometry::Arc { center: lower[0], start: lower[1], end: lower[2] }, false, false).unwrap();
    let lines = [(upper[3], upper[1]), (lower[3], lower[2]), (lower[1], lower[4]), (upper[2], upper[4]), (upper[3], lower[3]), (lower[4], upper[4])];
    let [ul, ll, lr, ur, ..] = lines.map(|(a, b)| sk.add_line_between(a, b).unwrap());
    let [crown, dip] = [(0.0, -24.0), (0.0, -19.0)].map(|(x, y)| sk.add_point(v(x, y)));
    for kind in [
        ConstraintKind::Horizontal { a: upper[1], b: Some(origin) },
        ConstraintKind::Horizontal { a: upper[2], b: Some(origin) },
        ConstraintKind::MidpointOf { point: upper[0], a: upper[1], b: upper[2] },
        ConstraintKind::MidpointOf { point: lower[0], a: lower[1], b: lower[2] },
        ConstraintKind::Horizontal { a: upper[3], b: Some(origin) },
        ConstraintKind::Horizontal { a: lr, b: None },
        ConstraintKind::Horizontal { a: ur, b: None },
        ConstraintKind::Midpoint { point: crown, curve: arch },
        ConstraintKind::Midpoint { point: dip, curve: bowl },
        ConstraintKind::Vertical { a: upper[0], b: Some(origin) },
        ConstraintKind::Vertical { a: lower[0], b: Some(origin) },
        ConstraintKind::Vertical { a: crown, b: Some(origin) },
        ConstraintKind::Vertical { a: dip, b: Some(origin) },
        ConstraintKind::Parallel { a: ul, b: ll },
        ConstraintKind::Horizontal { a: ll, b: None },
        ConstraintKind::Coincident { a: ll, b: lr },
        ConstraintKind::Coincident { a: ul, b: ur },
        ConstraintKind::Diameter { curve: arch, value: 42.0 * MM },
        ConstraintKind::VerticalDistance { a: crown, b: dip, value: 5.0 * MM },
    ] {
        sk.add_constraint(kind).unwrap();
    }
    let wide = sk.add_constraint(ConstraintKind::Diameter { curve: bowl, value: 38.0 * MM }).unwrap();
    for (diameter, down) in [(42.0, 2.0), (39.0, 0.5), (34.0, -2.0)] {
        let mut sk = sk.clone();
        sk.set_dimension_value(wide, diameter * MM).unwrap();
        assert!(sk.solve_with(&SolveOptions { analyze: false, constructive: true, ..Default::default() }).is_solved());
        let corners = [(lower[3], v(-31.0, -45.0 - down)), (lower[4], v(31.0, -45.0 - down)), (upper[3], v(-26.0, 0.0)), (upper[4], v(26.0, 0.0))];
        for (p, want) in corners {
            let at = sk.point(p).unwrap();
            assert!(at.distance(want) < 1e-8, "diameter {diameter}: {at:?} is not {want:?}");
        }
    }
}

/// live2 01-01 (hm0101-sk-slotdim3, the slot in a frame): a slot without a width keeps its radius and goes along whole with
/// the frame's top, and with its middle's distance from it; the free circle level with its middle too.
#[test]
fn a_slot_without_a_width_moves_whole_with_its_frame() {
    let mut sk = Sketch::new();
    let origin = sk.add_point(DVec2::ZERO);
    sk.set_external(origin, true).unwrap();
    let outline = [(0.0, 0.0), (-50.0, 0.0), (-48.5, 4.0), (-48.5, 18.0), (-50.0, 22.0), (0.0, 22.0)].map(|(x, y)| sk.add_point(v(x, y)));
    let [low, _, upright, _, top, right] = [0, 1, 2, 3, 4, 5].map(|i| sk.add_line_between(outline[i], outline[(i + 1) % 6]).unwrap());
    let [a, b, c, d] = [(-33.4, 14.8), (-13.9, 14.8), (-33.4, 7.2), (-13.9, 7.2)].map(|(x, y)| sk.add_point(v(x, y)));
    let [ab, cd] = [(a, b), (c, d)].map(|(p, q)| sk.add_line_between(p, q).unwrap());
    let [left, far, middle, ball] = [(-33.4, 11.0), (-13.9, 11.0), (-23.65, 11.0), (-6.3, 11.0)].map(|(x, y)| sk.add_point(v(x, y)));
    sk.add_entity(Geometry::Circle { center: ball, radius: 2.2 * MM }, false, false).unwrap();
    let [al, ar] = [(left, a, c), (far, d, b)].map(|(center, start, end)| sk.add_entity(Geometry::Arc { center, start, end }, false, false).unwrap());
    let [cb, da, ac, bd] = [(c, b), (d, a), (a, c), (b, d)].map(|(start, end)| sk.add_entity(Geometry::Line { start, end }, true, false).unwrap());
    for kind in [
        ConstraintKind::Coincident { a: outline[0], b: origin },
        ConstraintKind::Horizontal { a: low, b: None },
        ConstraintKind::Horizontal { a: top, b: None },
        ConstraintKind::Horizontal { a: ab, b: None },
        ConstraintKind::Horizontal { a: cd, b: None },
        ConstraintKind::Horizontal { a: ball, b: Some(middle) },
        ConstraintKind::Vertical { a: upright, b: None },
        ConstraintKind::Vertical { a: outline[5], b: Some(origin) },
        ConstraintKind::Vertical { a: outline[4], b: Some(outline[1]) },
        ConstraintKind::MidpointOf { point: left, a, b: c },
        ConstraintKind::MidpointOf { point: far, a: d, b },
        ConstraintKind::Midpoint { point: middle, curve: cb },
        ConstraintKind::Midpoint { point: middle, curve: da },
        ConstraintKind::Midpoint { point: left, curve: ac },
        ConstraintKind::Midpoint { point: far, curve: bd },
        ConstraintKind::Parallel { a: ab, b: cd },
    ] {
        sk.add_constraint(kind).unwrap();
    }
    tangent(&mut sk, al, ab);
    tangent(&mut sk, ar, ab);
    let high = sk.add_constraint(ConstraintKind::Length { curve: right, value: 22.0 * MM }).unwrap();
    sk.add_constraint(ConstraintKind::Length { curve: low, value: 50.0 * MM }).unwrap();
    sk.add_constraint(ConstraintKind::Length { curve: upright, value: 14.0 * MM }).unwrap();
    sk.add_constraint(ConstraintKind::VerticalDistance { a: outline[2], b: outline[1], value: 4.0 * MM }).unwrap();
    let under = distance(&mut sk, middle, top, 11.0);
    // (The frame's height, the middle under its top) -> the slot's upper and lower line and the circle's centre.
    for ((h, m), (up, down, round)) in [((24.2, 11.0), (17.0, 9.4, 13.2)), ((24.2, 9.5), (18.5, 10.9, 14.7)), ((22.0, 9.5), (16.3, 8.7, 12.5))] {
        let mut sk = sk.clone();
        sk.set_dimension_value(high, h * MM).unwrap();
        sk.set_dimension_value(under, m * MM).unwrap();
        assert!(sk.solve_with(&SolveOptions { analyze: false, constructive: true, ..Default::default() }).is_solved());
        let live = [(a, -33.4, up), (b, -13.9, up), (c, -33.4, down), (d, -13.9, down), (ball, -6.3, round), (outline[3], -48.5, 18.0), (outline[4], -50.0, h)];
        for (p, x, y) in live {
            let ours = sk.point(p).unwrap();
            assert!(ours.distance(v(x, y)) < 1e-4 * MM, "height {h}, {m} under it: {} is not live's {x}, {y}", ours / MM);
        }
    }
}

/// A spline running on from one level line, over a middle point with its own place, into another.
fn outlet(tangents: [bool; 2], tips_on_lines: bool) -> (Case, [EntityId; 5]) {
    let mut sk = Sketch::new();
    let origin = sk.add_point(DVec2::ZERO);
    sk.set_external(origin, true).unwrap();
    let [up0, up1, down0, down1, mid, tip_up, tip_down, far] =
        [(17.0, 26.0), (68.0, 26.0), (17.0, -26.0), (68.0, -26.0), (104.0, 0.0), (81.5, 26.0), (82.0, -26.0), (138.0, 0.0)].map(|(x, y)| sk.add_point(v(x, y)));
    let [up, down, back] = [(up0, up1), (down0, down1), (up0, down0)].map(|(a, b)| sk.add_line_between(a, b).unwrap());
    let axis = sk.add_line_between(origin, far).unwrap();
    sk.set_construction(axis, true).unwrap();
    let s = sk.add_entity(Geometry::FitSpline { points: vec![up1, mid, down1], handles: Some((tip_up, tip_down)) }, false, false).unwrap();
    sk.add_handle_arms(s);
    for l in [up, down, axis] {
        level(&mut sk, l);
    }
    sk.add_constraint(ConstraintKind::Perpendicular { a: down, b: back }).unwrap();
    sk.add_constraint(ConstraintKind::Symmetric { a: up0, b: down0, axis }).unwrap();
    sk.add_constraint(ConstraintKind::Symmetric { a: up1, b: down1, axis }).unwrap();
    sk.add_constraint(ConstraintKind::Coincident { a: mid, b: axis }).unwrap();
    for (l, tip, wanted) in [(up, tip_up, tangents[0]), (down, tip_down, tangents[1])] {
        if wanted {
            tangent(&mut sk, s, l);
        }
        if tips_on_lines {
            sk.add_constraint(ConstraintKind::Coincident { a: tip, b: l }).unwrap();
        }
    }
    let long = sk.add_constraint(ConstraintKind::Length { curve: back, value: 52.0 * MM }).unwrap();
    let values = vec![(long, 5.2), (distance(&mut sk, origin, back, 17.0), -1.19), (distance(&mut sk, mid, back, 87.0), 17.4)];
    (Case { name: "outlet", sk, values, reach: 20.0 }, [up1, mid, down1, tip_up, tip_down])
}

/// live2 openold-0101 impeller-madeup: the whole spline goes along with its middle point, its handles as they were, and the
/// lines it runs on from grow; also with one of the two Tangents.
#[test]
fn a_free_spline_goes_along_with_its_middle_point() {
    for (tangents, tips) in [([true, true], true), ([true, true], false), ([true, false], false)] {
        let (c, points) = outlet(tangents, tips);
        for (t, live) in [
            (0.0, [(68.0, 26.0), (104.0, 0.0), (68.0, -26.0), (81.5, 26.0), (82.0, -26.0)]),
            (0.5, [(76.105, 27.3), (112.105, 0.0), (76.105, -27.3), (89.605, 27.3), (90.105, -27.3)]),
            (1.0, [(84.21, 28.6), (120.21, 0.0), (84.21, -28.6), (97.71, 28.6), (98.21, -28.6)]),
        ] {
            let (sk, r) = c.at(&c.sk, t);
            assert!(r.is_solved(), "{tangents:?} {tips} at {t}: {r:?}");
            for (p, (x, y)) in points.into_iter().zip(live) {
                let now = sk.point(p).unwrap();
                assert!(now.distance(v(x, y)) < 1e-4 * MM, "{tangents:?} {tips} at {t}: {:.6} is not live's ({x}, {y})", now / MM);
            }
        }
    }
}

/// A level line beside an arc, its near end sized onto its free one: the line keeps its length and goes along, never
/// shrinking to nothing.
#[test]
fn a_line_sized_onto_its_free_end_keeps_its_length() {
    let mut sk = Sketch::new();
    let origin = sk.add_point(DVec2::ZERO);
    sk.set_external(origin, true).unwrap();
    let h = (600f64 * 600.0 - 110.0 * 110.0).sqrt();
    let [near, far, tip, crown, center] = [(-110.0, 12.0), (-96.0, 12.0), (-100.0, -7.0), (0.0, 612.0 - h), (0.0, 12.0 - h)].map(|(x, y)| sk.add_point(v(x, y)));
    let [low, start, back] = [(0.0, -11.0), (-66.0, -11.0), (-97.0, -11.0)].map(|(x, y)| sk.add_point(v(x, y)));
    let [flat, base] = [(near, far), (low, start)].map(|(a, b)| sk.add_line_between(a, b).unwrap());
    level(&mut sk, flat);
    level(&mut sk, base);
    sk.add_constraint(ConstraintKind::Vertical { a: low, b: Some(origin) }).unwrap();
    distance(&mut sk, origin, low, 11.0);
    let long = sk.add_constraint(ConstraintKind::Length { curve: base, value: 66.0 * MM }).unwrap();
    let side = sk.add_entity(Geometry::FitSpline { points: vec![start, near], handles: Some((back, tip)) }, false, false).unwrap();
    sk.add_handle_arms(side);
    tangent(&mut sk, side, base);
    let arm = |p| sk.entities().filter(|e| e.kind() == EntityKind::Line && e.id != flat && e.id != base).map(|e| e.id).find(|a| sk.endpoints(*a).is_some_and(|(x, y)| x == p || y == p)).unwrap();
    let [tip_arm, back_arm] = [tip, back].map(arm);
    let over = sk.add_arc_between(center, crown, near).unwrap();
    let round = radius(&mut sk, over, 600.0);
    sk.add_constraint(ConstraintKind::Vertical { a: crown, b: Some(origin) }).unwrap();
    distance(&mut sk, origin, crown, 612.0 - h);
    let across = sk.add_constraint(ConstraintKind::HorizontalDistance { a: origin, b: near, value: 110.0 * MM }).unwrap();
    let drop = sk.add_constraint(ConstraintKind::VerticalDistance { a: near, b: crown, value: (600.0 - h) * MM }).unwrap();
    let reach = sk.add_constraint(ConstraintKind::Length { curve: tip_arm, value: 10f64.hypot(19.0) * MM }).unwrap();
    sk.add_constraint(ConstraintKind::Length { curve: back_arm, value: 31.0 * MM }).unwrap();
    sk.add_constraint(ConstraintKind::Angle { a: tip_arm, b: flat, value: 1.9f64.atan() }).unwrap();
    let c = Case { name: "sized onto", sk, values: vec![(across, -14.0), (round, 500.0), (drop, 2.0), (reach, -2.0), (long, 4.0)], reach: 40.0 };
    let (sk, r) = c.at(&c.sk, 1.0);
    let (a, b) = (sk.point(near).unwrap() / MM, sk.point(far).unwrap() / MM);
    assert!(r.is_solved(), "{r:?}");
    assert!((a.x + 96.0).abs() < 1e-4 && b.distance(a + DVec2::new(14.0, 0.0)) < 1e-4, "{a:.4} to {b:.4}");
}

/// The spline goes along whole at any size, and however far the line of the plane beside it runs (c2-impeller-loft's outlet
/// flange: a plane's line is as long as the model is large).
#[test]
fn a_planes_line_doesnt_decide_where_a_spline_goes() {
    for plane in [None, Some((-20.0, 150.0)), Some((-90.0, 260.0)), Some((5.0, 9.0)), Some((-900.0, 1400.0))] {
        let (mut c, points) = outlet([true, true], true);
        if let Some((from, to)) = plane {
            let [a, b] = [from, to].map(|x| c.sk.add_point(v(x, 0.0)));
            let line = c.sk.add_line_between(a, b).unwrap();
            let [up0, down0] = [(17.0, 26.0), (17.0, -26.0)].map(|(x, y)| c.sk.entities().find(|e| c.sk.point(e.id).is_some_and(|p| p.distance(v(x, y)) < 1e-9)).unwrap().id);
            c.sk.add_constraint(ConstraintKind::Symmetric { a: down0, b: up0, axis: line }).unwrap();
            for e in [a, b, line] {
                c.sk.set_external(e, true).unwrap();
            }
        }
        let mut sk = c.sk.clone();
        for (id, value) in c.values.iter().map(|(id, _)| *id).zip([118.0, 23.0, 441.0]) {
            sk.set_dimension_value(id, value * MM).unwrap();
        }
        let r = sk.solve_with(&SolveOptions { constructive: true, ..Default::default() });
        assert!(r.is_solved(), "{plane:?}: {r:?}");
        for (p, (x, y)) in points.into_iter().zip([(428.0, 59.0), (464.0, 0.0), (428.0, -59.0), (441.5, 59.0), (442.0, -59.0)]) {
            let now = sk.point(p).unwrap();
            assert!(now.distance(v(x, y)) < 1e-4 * MM, "{plane:?}: {:.4}, not ({x}, {y})", now / MM);
        }
    }
}

/// The spline's handles stay on their sides at any size, also where its line folds over while the sketch is placed.
#[test]
fn a_spline_goes_along_whole_at_any_size() {
    for long in [30.0, 52.0, 118.0, 240.0] {
        for gap in [5.0, 17.0, 23.0, 70.0] {
            for reach in [40.0, 87.0, 150.0, 441.0, 700.0] {
                let (c, points) = outlet([true, true], true);
                let mut sk = c.sk.clone();
                for (id, value) in c.values.iter().map(|(id, _)| *id).zip([long, gap, reach]) {
                    sk.set_dimension_value(id, value * MM).unwrap();
                }
                let r = sk.solve_with(&SolveOptions { constructive: true, ..Default::default() });
                assert!(r.is_solved(), "{long} {gap} {reach}: {r:?}");
                let (x, y) = (gap + reach, 0.5 * long);
                for (p, want) in points.into_iter().zip([v(x - 36.0, y), v(x, 0.0), v(x - 36.0, -y), v(x - 22.5, y), v(x - 22.0, -y)]) {
                    let now = sk.point(p).unwrap();
                    assert!(now.distance(want) < 1e-4 * MM, "{long} {gap} {reach}: {:.4}, not {:.4}", now / MM, want / MM);
                }
            }
        }
    }
}
