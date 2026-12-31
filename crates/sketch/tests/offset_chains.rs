//! Offset of a spline, a Bezier or a part of an ellipse together with lines and arcs: at a new distance every copy goes along
//! and the original stays (user 12-28).

use glam::DVec2;
use noshape_sketch::*;

const MM: f64 = 1e-3;

fn at(p: (f64, f64)) -> DVec2 {
    DVec2::new(p.0, p.1) * MM
}

fn samples(c: &Curve2, n: usize) -> Vec<DVec2> {
    let (a, b) = c.domain();
    (0..=n).map(|i| c.point(a + (b - a) * i as f64 / n as f64)).collect()
}

enum Draw {
    Line,
    Arc { centre: (f64, f64), clockwise: bool },
    Spline(Vec<(f64, f64)>),
    Bezier([(f64, f64); 2]),
}

/// Curves joined end to end through `joints`, the last back to the first when there are as many joints as curves.
fn chain(sk: &mut Sketch, joints: &[(f64, f64)], curves: &[Draw]) -> Vec<EntityId> {
    let points: Vec<EntityId> = joints.iter().map(|p| sk.add_point(at(*p))).collect();
    curves
        .iter()
        .enumerate()
        .map(|(k, c)| {
            let (a, b) = (points[k], points[(k + 1) % points.len()]);
            match c {
                Draw::Line => sk.add_line_between(a, b).unwrap(),
                Draw::Arc { centre, clockwise } => {
                    let (from, to) = (sk.point(a).unwrap(), sk.point(b).unwrap());
                    let centre = at(*centre);
                    let centre = sk.add_point(centre + (from.midpoint(to) - centre).project_onto(to - from));
                    if *clockwise { sk.add_arc_between(centre, b, a).unwrap() } else { sk.add_arc_between(centre, a, b).unwrap() }
                }
                Draw::Spline(inner) => {
                    let points = std::iter::once(a).chain(inner.iter().map(|p| sk.add_point(at(*p)))).chain([b]).collect();
                    sk.add_entity(Geometry::FitSpline { points, handles: None }, false, false).unwrap()
                }
                Draw::Bezier(inner) => {
                    let control = std::iter::once(a).chain(inner.iter().map(|p| sk.add_point(at(*p)))).chain([b]).collect();
                    sk.add_entity(Geometry::BSpline { control, degree: 3, knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], weights: None }, false, false).unwrap()
                }
            }
        })
        .collect()
}

type Shape = (&'static str, fn(&mut Sketch) -> Vec<EntityId>);

fn line_spline(sk: &mut Sketch, degrees: f64) -> Vec<EntityId> {
    let turn = |x: f64, y: f64| {
        let p = DVec2::from_angle(degrees.to_radians()).rotate(DVec2::new(x, y));
        (p.x, p.y)
    };
    chain(sk, &[(-40.0, 0.0), (0.0, 0.0), turn(45.0, 0.0)], &[Draw::Line, Draw::Spline(vec![turn(15.0, 0.0), turn(30.0, 8.0)])])
}

const SHAPES: [Shape; 9] = [
    ("line, spline at 30", |sk| line_spline(sk, 30.0)),
    ("line, spline at 90", |sk| line_spline(sk, 90.0)),
    ("line, spline at 150", |sk| line_spline(sk, 150.0)),
    ("Bezier, line", |sk| chain(sk, &[(0.0, 0.0), (60.0, 0.0), (90.0, 10.0)], &[Draw::Bezier([(10.0, 30.0), (40.0, 30.0)]), Draw::Line])),
    ("spline and line round", |sk| chain(sk, &[(0.0, 0.0), (60.0, 0.0)], &[Draw::Spline(vec![(10.0, 25.0), (35.0, 30.0)]), Draw::Line])),
    ("spline, arc", |sk| chain(sk, &[(-50.0, 0.0), (0.0, 0.0), (20.0, 20.0)], &[Draw::Spline(vec![(-30.0, 12.0), (-15.0, 10.0)]), Draw::Arc { centre: (20.0, 0.0), clockwise: true }])),
    ("spline, line", |sk| chain(sk, &[(-50.0, 0.0), (0.0, 0.0), (20.0, -16.0)], &[Draw::Spline(vec![(-30.0, 12.0), (-15.0, 10.0)]), Draw::Line])),
    ("two splines", |sk| chain(sk, &[(0.0, 0.0), (40.0, 0.0), (80.0, 20.0)], &[Draw::Spline(vec![(20.0, 10.0)]), Draw::Spline(vec![(55.0, 15.0)])])),
    ("part of an ellipse, line", |sk| {
        let e = sk.add_elliptical_arc(DVec2::ZERO, at((30.0, 0.0)), 12.0 * MM, 0.8, std::f64::consts::PI);
        let end = sk.endpoints(e).unwrap().1;
        let far = sk.add_point(at((-30.0, -30.0)));
        vec![e, sk.add_line_between(end, far).unwrap()]
    }),
];

fn distance_of(sk: &Sketch, made: &EditResult) -> ConstraintId {
    made.constraints_added.iter().copied().find(|c| matches!(sk.constraint(*c).map(|c| &c.kind), Some(ConstraintKind::Distance { .. }))).unwrap()
}

fn copies(sk: &Sketch, sources: &[EntityId]) -> Vec<Curve2> {
    sk.entities().filter(|e| !sources.contains(&e.id) && e.handle_of.is_none()).filter_map(|e| sk.curve(e.id)).collect()
}

fn apart(a: &[Curve2], b: &[Curve2]) -> f64 {
    let far = |a: &[Curve2], b: &[Curve2]| a.iter().flat_map(|c| samples(c, 60)).map(|p| b.iter().map(|c| c.closest(p).2).fold(f64::INFINITY, f64::min)).fold(0.0, f64::max);
    if a.is_empty() || b.is_empty() { f64::INFINITY } else { far(a, b).max(far(b, a)) }
}

fn moved(sk: &Sketch, before: &[(EntityId, Curve2)]) -> f64 {
    before.iter().flat_map(|(id, c)| samples(&sk.curve(*id).unwrap(), 50).into_iter().zip(samples(c, 50))).map(|(p, q)| p.distance(q)).fold(0.0, f64::max)
}

fn retype(sk: &mut Sketch, dim: ConstraintId, d: f64) -> bool {
    sk.set_dimension_value(dim, d * MM).unwrap();
    sk.scale_for_edit(dim);
    sk.solve_with(&sk.dimension_edit_options(dim)).is_solved()
}

/// Each edit gives what an offset made at the new distance is; the original doesn't move by it, nor by making one.
fn follows(name: &str) {
    let draw = SHAPES.iter().find(|s| s.0 == name).unwrap().1;
    let mut bad = Vec::new();
    for (first, side) in [2.0, 8.0, 25.0].into_iter().flat_map(|d| [(d, 1.0), (d, -1.0)]) {
        let mut sk = Sketch::new();
        let ids = draw(&mut sk);
        let before: Vec<(EntityId, Curve2)> = ids.iter().map(|id| (*id, sk.curve(*id).unwrap())).collect();
        let bare = sk.clone();
        let Ok(made) = sk.offset(&ids, first * side * MM) else {
            // (Nothing of the closed one is 25 mm inside it.)
            if (name, first * side) != ("spline and line round", -25.0) {
                bad.push(format!("{}: not made", first * side));
            }
            continue;
        };
        let dim = distance_of(&sk, &made);
        if !sk.solve().is_solved() || moved(&sk, &before) > 1e-12 {
            bad.push(format!("{}: made, the original moved {:.1e}", first * side, moved(&sk, &before)));
        }
        for to in [1.5 * first, 0.5 * first, first] {
            let mut fresh = bare.clone();
            let could = fresh.offset(&ids, to * side * MM).is_ok();
            let was = copies(&sk, &ids);
            let start = std::time::Instant::now();
            let solved = retype(&mut sk, dim, to);
            let took = start.elapsed().as_secs_f64();
            if std::env::var("TIMES").is_ok() {
                println!("{name} {} -> {to}: {took:.3} s", first * side);
            }
            let off = apart(&copies(&sk, &ids), &if could { copies(&fresh, &ids) } else { was });
            if solved != could || off > 2e-7 || moved(&sk, &before) > 1e-12 {
                bad.push(format!("{} -> {to}: could {could}, solved {solved}, copies {off:.1e} off, moved {:.1e}", first * side, moved(&sk, &before)));
            }
        }
    }
    assert!(bad.is_empty(), "{name}: {} wrong\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn line_and_spline_at_30() {
    follows("line, spline at 30");
}

#[test]
fn line_and_spline_at_90() {
    follows("line, spline at 90");
}

#[test]
fn line_and_spline_at_150() {
    follows("line, spline at 150");
}

#[test]
fn bezier_and_line() {
    follows("Bezier, line");
}

#[test]
fn spline_and_line_round() {
    follows("spline and line round");
}

#[test]
fn spline_and_arc() {
    follows("spline, arc");
}

#[test]
fn spline_and_line() {
    follows("spline, line");
}

#[test]
fn two_splines() {
    follows("two splines");
}

#[test]
fn ellipse_and_line() {
    follows("part of an ellipse, line");
}

fn ends_at(sk: &Sketch, sources: &[EntityId], p: (f64, f64)) -> bool {
    copies(sk, sources).iter().any(|c| [c.start_point(), c.end_point()].iter().any(|q| q.distance(at(p)) < 2e-4 * MM))
}

/// Live's numbers (hm1228-sk-ofsorigbez): a free Bezier and a line, the copies' free ends and the sharp
/// corner between them at each distance, 8 again as first.
#[test]
fn an_outer_corner_is_sharp_where_live_has_it() {
    let mut sk = Sketch::new();
    let ids = chain(&mut sk, &[(-129.9723, 17.2103), (-69.9427, 17.2103), (-39.9279, 27.1235)], &[Draw::Bezier([(-119.7838, 47.2251), (-89.769, 47.2251)]), Draw::Line]);
    let before: Vec<(EntityId, Curve2)> = ids.iter().map(|id| (*id, sk.curve(*id).unwrap())).collect();
    let made = sk.offset(&ids, -8.0 * MM).unwrap();
    let dim = distance_of(&sk, &made);
    let eight = [(-122.3969, 14.6388), (-73.2449, 7.6947), (-37.419, 19.5271)];
    for (d, live) in [(8.0, eight), (12.0, [(-118.6092, 13.3531), (-74.896, 2.9368), (-36.1646, 15.7289)]), (4.0, [(-126.1846, 15.9246), (-71.5938, 12.4525), (-38.6735, 23.3253)]), (8.0, eight)] {
        assert!(retype(&mut sk, dim, d), "{d}");
        for p in live {
            assert!(ends_at(&sk, &ids, p), "{d}: no copy ends at {p:?}: {:?}", copies(&sk, &ids).iter().map(|c| (c.start_point() / MM, c.end_point() / MM)).collect::<Vec<_>>());
        }
        assert_eq!((copies(&sk, &ids).len(), moved(&sk, &before)), (2, 0.0), "{d}");
    }
}

/// Live's corners of a line and a spline at 60 degrees (hm1228-sk-ofsmixneg), 5 first, then across. (Live's own spline copy
/// may stay across at 5 again; ours is back.)
#[test]
fn an_inner_corner_is_where_live_has_it() {
    let mut sk = Sketch::new();
    let ids = chain(&mut sk, &[(-139.8855, 0.0), (-99.9575, 0.0), (-71.8703, 44.1961)], &[Draw::Line, Draw::Spline(vec![(-91.972, 14.732), (-84.2617, 30.1525)])]);
    let before: Vec<(EntityId, Curve2)> = ids.iter().map(|id| (*id, sk.curve(*id).unwrap())).collect();
    let made = sk.offset(&ids, -5.0 * MM).unwrap();
    let dim = distance_of(&sk, &made);
    for (d, live) in [(5.0, (-97.0694, -5.0)), (-2.0, (-101.113, 2.0)), (-5.0, (-102.8483, 5.0)), (5.0, (-97.0694, -5.0))] {
        assert!(retype(&mut sk, dim, d), "{d}");
        assert!(ends_at(&sk, &ids, live), "{d}: no copy ends at {live:?}: {:?}", copies(&sk, &ids).iter().map(|c| (c.start_point() / MM, c.end_point() / MM)).collect::<Vec<_>>());
        assert_eq!((copies(&sk, &ids).len(), moved(&sk, &before)), (2, 0.0), "{d}");
    }
}

/// The sign is the side where the distance sits on a line: -5 typed on copies at 5 puts all of them across, 5 back. Where it
/// sits on a spline, a Bezier or an ellipse nothing moves (live 12-28, hm1228-sk-ofsspneg).
#[test]
fn a_negative_distance_puts_a_lines_copies_across_and_leaves_a_splines() {
    for (name, draw) in SHAPES.iter().filter(|s| s.0 != "two splines") {
        let mut sk = Sketch::new();
        let ids = draw(&mut sk);
        let mut across = sk.clone();
        across.offset(&ids, -5.0 * MM).unwrap();
        let made = sk.offset(&ids, 5.0 * MM).unwrap();
        let (dim, first) = (distance_of(&sk, &made), copies(&sk, &ids));
        let on = sk.constraint(dim).map(|c| c.kind.clone());
        let on_line = matches!(on, Some(ConstraintKind::Distance { a, .. }) if matches!(sk.curve(a), Some(Curve2::Line { .. } | Curve2::Arc { .. })));
        let minus = if on_line { copies(&across, &ids) } else { first.clone() };
        for (d, want) in [(-5.0, &minus), (5.0, &first), (-5.0, &minus)] {
            assert!(retype(&mut sk, dim, d), "{name} {d}");
            let off = apart(&copies(&sk, &ids), want);
            assert!(off < 2e-7, "{name} {d}: {off:.1e} off");
        }
    }
}

/// How far the copies are from those of an offset made anew at `d`.
fn off_a_new_one(sk: &Sketch, ids: &[EntityId], d: f64) -> f64 {
    let mut fresh = sk.clone();
    let old: Vec<EntityId> = fresh.entities().map(|e| e.id).filter(|id| !ids.contains(id) && fresh.kind(*id).is_some_and(|k| k.is_curve()) && fresh.entity(*id).is_some_and(|e| e.handle_of.is_none())).collect();
    fresh.remove_entities(&old);
    fresh.offset(ids, d * MM).unwrap();
    apart(&copies(sk, ids), &copies(&fresh, ids))
}

/// The original dragged, its copies go along; saved and opened, regenerated, a copy trimmed: nothing else moves.
#[test]
fn copies_go_along_with_a_drag_and_stay_when_opened() {
    for (name, draw) in SHAPES {
        let mut sk = Sketch::new();
        let ids = draw(&mut sk);
        let made = sk.offset(&ids, 5.0 * MM).unwrap();
        let dim = distance_of(&sk, &made);
        assert!(sk.solve().is_solved(), "{name}");
        let (first, count) = (copies(&sk, &ids), sk.entities().count());
        let mut opened: Sketch = serde_json::from_str(&serde_json::to_string(&sk).unwrap()).unwrap();
        assert!(opened.solve().is_solved() && copies(&opened, &ids) == first && opened.entities().count() == count, "{name}: opened");
        // (As the app shows a regeneration's sketch.)
        let mut solved = opened.clone();
        assert!(retype(&mut solved, dim, 8.0), "{name}");
        opened.adopt_values(&solved);
        opened.adopt_geometry(&solved);
        assert!(apart(&copies(&opened, &ids), &copies(&solved, &ids)) < 1e-9, "{name}: {:.1e} off the regenerated one", apart(&copies(&opened, &ids), &copies(&solved, &ids)));
        let end = sk.endpoints(*ids.last().unwrap()).unwrap();
        let free = if sk.endpoints(ids[0]).is_some_and(|(a, b)| [a, b].contains(&end.1)) { end.0 } else { end.1 };
        let to = sk.point(free).unwrap() + DVec2::new(1.5, -2.0) * MM;
        for k in 1..=5 {
            let p = sk.point(free).unwrap();
            assert!(sk.drag(&[(DragHandle::Point(free), p + (to - p) / (6 - k) as f64)]).is_solved(), "{name}: drag {k}");
        }
        assert!(sk.point(free).unwrap().distance(to) < 1e-6, "{name}: the point is not at the pointer");
        let off = off_a_new_one(&sk, &ids, 5.0);
        assert!(off < 2e-7, "{name}: {off:.1e} off after a drag");
    }
}

/// The point two curves share dragged: on the outer side it is also the centre of the copies' corner arc.
#[test]
fn copies_go_along_with_a_dragged_joint() {
    for (name, draw) in SHAPES {
        for d in [5.0, -5.0] {
            let mut sk = Sketch::new();
            let ids = draw(&mut sk);
            sk.offset(&ids, d * MM).unwrap();
            let ((a, b), (c, e)) = (sk.endpoints(ids[0]).unwrap(), sk.endpoints(ids[1]).unwrap());
            let joint = if [c, e].contains(&b) { b } else { a };
            let from = sk.point(joint).unwrap();
            for k in 1..=5 {
                let to = from + DVec2::new(0.1, 0.14) * MM * f64::from(k);
                assert!(sk.drag(&[(DragHandle::Point(joint), to)]).is_solved(), "{name} {d}: drag {k}");
                assert!(sk.point(joint).unwrap().distance(to) < 1e-6, "{name} {d}: the point is not at the pointer");
            }
            let off = off_a_new_one(&sk, &ids, d);
            assert!(off < 2e-7, "{name} {d}: {off:.1e} off after a drag");
        }
    }
}

/// Pasted with its original, an offset takes a new distance as the first does.
#[test]
fn a_pasted_offset_takes_a_new_distance() {
    for (name, draw) in SHAPES {
        let mut one = Sketch::new();
        let ids = draw(&mut one);
        let made = one.offset(&ids, 5.0 * MM).unwrap();
        let mut sk = Sketch::new();
        sk.add_line(at((-200.0, 0.0)), at((-190.0, 7.0)));
        let line = sk.entities().last().unwrap().id;
        let first = distance_of(&one, &made);
        let dim = sk.paste_mapped(&one, at((3.0, 4.0))).1[&first];
        assert!(retype(&mut one, first, 7.0) && retype(&mut sk, dim, 7.0), "{name}");
        let shifted: Vec<Curve2> = one.entities().filter(|e| e.handle_of.is_none()).filter_map(|e| one.curve(e.id)).collect();
        let pasted: Vec<Curve2> = sk.entities().filter(|e| e.id != line && e.handle_of.is_none()).filter_map(|e| sk.curve(e.id)).collect();
        let far = pasted.iter().flat_map(|c| samples(c, 40)).map(|p| shifted.iter().map(|c| c.closest(p - at((3.0, 4.0))).2).fold(f64::INFINITY, f64::min)).fold(0.0, f64::max);
        assert!(pasted.len() == shifted.len() && far < 2e-7, "{name}: {} and {} curves, {far:.1e} apart", pasted.len(), shifted.len());
    }
}

const TWO_SPLINES: Shape = ("two splines as live's", |sk| {
    let through = |p| Draw::Spline(vec![p]);
    chain(sk, &[(-169.9003, -9.7755), (-89.769, 0.0), (-9.9131, 0.0)], &[through((-129.9723, 38.1381)), through((-51.7686, 42.2686))])
});
const LINE_ARC: Shape = ("a line and an arc", |sk| {
    chain(sk, &[(-19.8263, -19.964), (20.1017, -19.964), (21.6366, -2.8332)], &[Draw::Line, Draw::Arc { centre: (2.7537, -9.7755), clockwise: false }])
});
const LINE_ARC_BACK: Shape = ("a line and an arc turning back", |sk| {
    chain(sk, &[(70.2181, -19.964), (110.1461, -19.964), (96.3483, -10.2145)], &[Draw::Line, Draw::Arc { centre: (92.7981, -29.8771), clockwise: false }])
});
const LINE_ARC_AWAY: Shape = ("a line and an arc curling away", |sk| {
    chain(sk, &[(-109.8707, -19.964), (-69.9427, -19.964), (-61.1311, -14.8105)], &[Draw::Line, Draw::Arc { centre: (-61.1311, -24.9205), clockwise: true }])
});

/// Live's outer corners with an arc or between two splines (hm1228-sk-ofsarccorner, -ofstwospl, -ofsmiss): both run on, an arc
/// round its circle, a spline straight, to one sharp corner with no arc in it.
#[test]
fn an_arcs_outer_corner_is_sharp_where_live_has_it() {
    for ((name, draw), d, ends) in [
        (LINE_ARC, 5.0, [(-19.8263, -24.964), (22.76, -24.964), (26.3295, -1.1079)]),
        (LINE_ARC_BACK, 5.0, [(70.2181, -24.964), (117.2907, -24.964), (97.2367, -5.294)]),
        (LINE_ARC_AWAY, 5.0, [(-109.8707, -24.964), (-66.2409, -24.964), (-61.1311, -19.8105)]),
        (LINE_ARC_AWAY, 7.0, [(-109.8707, -26.964), (-63.4756, -26.964), (-61.1311, -21.8105)]),
        (TWO_SPLINES, 3.0, [(-167.2774, -11.2316), (-89.5596, -5.5322), (-12.409, -1.6645)]),
    ] {
        let mut sk = Sketch::new();
        let ids = draw(&mut sk);
        sk.offset(&ids, -d * MM).unwrap();
        let had: Vec<_> = copies(&sk, &ids).iter().map(|c| (c.start_point() / MM, c.end_point() / MM)).collect();
        assert_eq!(had.len(), 2, "{name} {d}: {had:?}");
        for p in ends {
            assert!(ends_at(&sk, &ids, p), "{name} {d}: no copy ends at {p:?}: {had:?}");
        }
    }
}

/// Where the two run on never meet, live refuses; ours is rounded there.
#[test]
fn an_outer_corner_that_cant_meet_is_rounded() {
    let mut sk = Sketch::new();
    let ids = LINE_ARC_AWAY.1(&mut sk);
    sk.offset(&ids, -8.0 * MM).unwrap();
    let round = copies(&sk, &ids).into_iter().filter(|c| matches!(c, Curve2::Arc { center, .. } if center.distance(at((-69.9427, -19.964))) < 1e-9)).count();
    assert_eq!((copies(&sk, &ids).len(), round), (3, 1));
}

/// Live's numbers (hm1228-sk-splclosed): a line and a spline round a closed outline, offset outwards: both tips sharp, the
/// spline's copy run straight on to them, at each distance and back.
#[test]
fn a_line_and_a_spline_round_an_outline_meet_in_sharp_tips_as_in_live() {
    let mut sk = Sketch::new();
    let ids = chain(&mut sk, &[(75.1301, 22.1386), (15.0127, 22.1386)], &[Draw::Line, Draw::Spline(vec![(25.0581, 47.0201), (50.0941, 52.12)])]);
    let before: Vec<(EntityId, Curve2)> = ids.iter().map(|id| (*id, sk.curve(*id).unwrap())).collect();
    let made = sk.offset(&ids, 2.0 * MM).unwrap();
    let dim = distance_of(&sk, &made);
    let two = [(12.5815, 20.1386), (78.5552, 20.1386)];
    for (d, live) in [(2.0, two), (8.0, [(5.2877, 14.1386), (88.8305, 14.1386)]), (2.0, two)] {
        assert!(retype(&mut sk, dim, d), "{d}");
        let had = copies(&sk, &ids);
        assert_eq!(had.len(), 2, "{d}");
        assert!(live.iter().all(|p| ends_at(&sk, &ids, *p)), "{d}: {:?}", had.iter().map(|c| [c.start_point() / MM, c.end_point() / MM]).collect::<Vec<_>>());
        assert!(moved(&sk, &before) < 1e-9, "{d}: the original moved");
    }
}

/// Live's numbers (hm1228-sk-linespl): a line and a spline, offset to the corner's inside: the copies meet where they
/// cross, their free ends stay square to the originals', at each distance and back.
#[test]
fn a_line_and_a_spline_meet_where_their_copies_cross_as_in_live() {
    let mut sk = Sketch::new();
    let joints = [(10.0673, 20.1295), (50.0941, 20.1295), (72.0393, 59.0745)];
    let ids = chain(&mut sk, &joints, &[Draw::Line, Draw::Spline(vec![(57.5122, 33.1112), (58.1303, 50.111)])]);
    let before: Vec<(EntityId, Curve2)> = ids.iter().map(|id| (*id, sk.curve(*id).unwrap())).collect();
    let made = sk.offset(&ids, 2.0 * MM).unwrap();
    let dim = distance_of(&sk, &made);
    let two = [(10.0673, 22.1295), (49.1706, 22.1295), (71.3413, 60.9487)];
    for (d, live) in [(2.0, two), (8.0, [(10.0673, 28.1295), (46.3485, 28.1296), (69.2472, 66.5715)]), (2.0, two)] {
        assert!(retype(&mut sk, dim, d), "{d}");
        let had = copies(&sk, &ids);
        assert_eq!(had.len(), 2, "{d}");
        assert!(live.iter().all(|p| ends_at(&sk, &ids, *p)), "{d}: {:?}", had.iter().map(|c| [c.start_point() / MM, c.end_point() / MM]).collect::<Vec<_>>());
        assert!(moved(&sk, &before) < 1e-9, "{d}: the original moved");
    }
}

/// Two arcs, an arc and a spline, and round a closed outline: each joint sharp, each copy its distance off, a new distance too.
/// A free original of only lines and arcs shares the new distance with its copy, as live's.
#[test]
fn arcs_and_splines_meet_in_sharp_outer_corners() {
    let shapes: [(Shape, f64, usize); 6] = [
        (TWO_SPLINES, 1.0, 2),
        (("two arcs", |sk| {
            let arc = |x| Draw::Arc { centre: (x, -15.0), clockwise: true };
            chain(sk, &[(-40.0, 0.0), (0.0, 0.0), (40.0, 0.0)], &[arc(-20.0), arc(20.0)])
        }), -1.0, 2),
        (("an arc and a spline", |sk| {
            chain(sk, &[(-50.0, 0.0), (0.0, 0.0), (40.0, 40.0)], &[Draw::Spline(vec![(-30.0, 12.0), (-15.0, 10.0)]), Draw::Arc { centre: (40.0, 0.0), clockwise: true }])
        }), -1.0, 2),
        (("a lens of two arcs", |sk| {
            let arc = |y| Draw::Arc { centre: (0.0, y), clockwise: false };
            chain(sk, &[(-30.0, 0.0), (30.0, 0.0)], &[arc(15.0), arc(-15.0)])
        }), -1.0, 2),
        (("a lens of an arc and a spline", |sk| {
            chain(sk, &[(-30.0, 0.0), (30.0, 0.0)], &[Draw::Arc { centre: (0.0, 15.0), clockwise: false }, Draw::Spline(vec![(10.0, 15.0), (-15.0, 12.0)])])
        }), -1.0, 2),
        (LINE_ARC, -1.0, 2),
    ];
    for ((name, draw), side, pieces) in shapes {
        let mut sk = Sketch::new();
        let ids = draw(&mut sk);
        let before: Vec<(EntityId, Curve2)> = ids.iter().map(|id| (*id, sk.curve(*id).unwrap())).collect();
        let side = if name.starts_with("two splines") { -side } else { side };
        let made = sk.offset(&ids, side * 3.0 * MM).unwrap();
        let dim = distance_of(&sk, &made);
        for d in [3.0, 2.0, 4.0, 3.0] {
            assert!(retype(&mut sk, dim, d), "{name} {d}");
            let had = copies(&sk, &ids);
            assert_eq!(had.len(), pieces, "{name} {d}");
            let off = had.iter().flat_map(|c| samples(c, 80)).map(|p| ids.iter().map(|i| sk.curve(*i).unwrap().closest(p).2).fold(f64::INFINITY, f64::min)).fold(f64::INFINITY, f64::min);
            assert!((off - d * MM).abs() < 1e-7, "{name} {d}: {off} at the nearest");
            assert!(!name.contains("spline") || moved(&sk, &before) < 1e-9, "{name} {d}: the original moved {:.1e}", moved(&sk, &before));
        }
    }
}

/// The offset `made`, then retyped: per distance its arc's radius, which side of the centre it's on and the points named.
fn past_an_arcs_radius(sk: &mut Sketch, ids: &[EntityId], first: f64, wanted: &[(f64, &[(f64, f64)])]) {
    for id in ids {
        sk.add_constraint(ConstraintKind::Fix { entity: *id }).unwrap();
    }
    let Some(Curve2::Arc { center, radius, .. }) = ids.iter().filter_map(|id| sk.curve(*id)).find(|c| matches!(c, Curve2::Arc { .. })) else { panic!("no arc") };
    let before: Vec<(EntityId, Curve2)> = ids.iter().map(|id| (*id, sk.curve(*id).unwrap())).collect();
    let made = sk.offset(ids, first * MM).unwrap();
    let dim = distance_of(sk, &made);
    for (d, ends) in wanted {
        assert!(retype(sk, dim, *d), "{d}");
        assert!(moved(sk, &before) < 1e-12, "{d}: the original moved");
        let copies = copies(sk, ids);
        assert_eq!(copies.len(), ids.len(), "{d}");
        let arc = copies.iter().find(|c| matches!(c, Curve2::Arc { .. })).unwrap();
        let Curve2::Arc { center: c, radius: r, .. } = arc else { unreachable!() };
        assert!(c.distance(center) < 1e-9 && (r - (radius - d * MM).abs()).abs() < 1e-9, "{d}: radius {}", r / MM);
        let source = samples(before.iter().map(|(_, c)| c).find(|c| matches!(c, Curve2::Arc { .. })).unwrap(), 2)[1] - center;
        let across = (samples(arc, 2)[1] - *c).dot(source) < 0.0;
        assert_eq!(across, d * MM > radius, "{d}");
        for p in *ends {
            let near = copies.iter().flat_map(|c| [c.start_point(), c.end_point()]).map(|q| q.distance(at(*p))).fold(f64::INFINITY, f64::min);
            // (Where a line touches its arc, an end is only as exact as the root of the solver's tolerance.)
            assert!(near < 2e-3 * MM, "{d}: no end at {p:?}, {near:.1e} off");
        }
    }
}

fn line_arc_line(sk: &mut Sketch) -> Vec<EntityId> {
    let joints = [(-89.77, -29.88), (-49.84, -29.88), (-39.927, -19.967), (-39.927, 10.05)];
    chain(sk, &joints, &[Draw::Line, Draw::Arc { centre: (-49.84, -19.967), clockwise: false }, Draw::Line])
}

/// Every curve of the chain is where it was drawn, moved by `by`, and its copy straight across from it, past the arc's radius too.
fn stands_across(sk: &Sketch, ids: &[EntityId], joints: &[(f64, f64)], by: (f64, f64), left: f64, step: &str) {
    let copies = copies(sk, ids);
    let across = [(0.0, left), (0.0, left), (-left, 0.0), (-left, 0.0)];
    for (n, id) in ids.iter().enumerate() {
        let source = sk.curve(*id).unwrap();
        for (p, k) in [(source.start_point(), n), (source.end_point(), n + 1)] {
            let want = (joints[k].0 + by.0, joints[k].1 + by.1);
            assert!(p.distance(at(want)) < 1e-5 * MM, "{step}: the original at {} for {want:?}", p / MM);
            let want = at((want.0 + across[k].0, want.1 + across[k].1));
            let off = [copies[n].start_point(), copies[n].end_point()].iter().map(|q| q.distance(want)).fold(f64::INFINITY, f64::min);
            assert!(off < 1e-5 * MM, "{step}: copy {n} is {:.1e} mm from {}", off / MM, want / MM);
        }
    }
}

/// live2 hm1228-sk-ofstwice s104 (15.148 -> 25): a line and an arc offset twice, the radius of one arc typed: the lines stay,
/// the shared centre moves, the free ends keep their angle.
#[test]
fn a_radius_typed_in_a_chain_offset_twice_keeps_the_lines() {
    let lines = [20.2393, 15.2393, 10.2393];
    for (typed_on, typed) in [(0, 25.0), (1, 30.0), (2, 35.0), (0, 8.0)] {
        let mut sk = Sketch::new();
        let joints = [(-79.8559, 20.2393), (-44.8845, 20.2393), (-29.7394, 35.1091)];
        let first = chain(&mut sk, &joints, &[Draw::Line, Draw::Arc { centre: (-44.8845, 35.387), clockwise: false }]);
        sk.add_constraint(ConstraintKind::Horizontal { a: first[0], b: None }).unwrap();
        sk.add_constraint(ConstraintKind::Tangent { a: first[0], b: first[1] }).unwrap();
        assert!(sk.solve().is_solved());
        let mut chains = vec![first];
        for _ in 0..2 {
            let from = chains.last().unwrap().clone();
            let made = sk.offset(&from, -5.0 * MM).unwrap();
            let copy_of = |s: EntityId| {
                made.constraints_added.iter().find_map(|c| match sk.constraint(*c)?.kind {
                    ConstraintKind::OffsetPair { source, copy, .. } if source == s => Some(copy),
                    ConstraintKind::Distance { a, b, .. } if a == s => Some(b),
                    ConstraintKind::Distance { a, b, .. } if b == s => Some(a),
                    _ => None,
                })
            };
            let copies = from.iter().map(|s| copy_of(*s).unwrap()).collect();
            chains.push(copies);
        }
        let radius = |sk: &Sketch, id: EntityId| match sk.curve(id).unwrap() {
            Curve2::Arc { radius, .. } => radius / MM,
            c => panic!("{c:?}"),
        };
        let was: Vec<DVec2> = chains.iter().map(|c| sk.curve(c[1]).unwrap().end_point()).collect();
        let value = radius(&sk, chains[typed_on][1]) * MM;
        let dim = sk.add_constraint(ConstraintKind::Radius { curve: chains[typed_on][1], value }).unwrap();
        assert!(retype(&mut sk, dim, typed), "{typed} on {typed_on}");
        let inner = typed - 5.0 * typed_on as f64;
        let centre = at((-44.8845, 20.2393 + inner));
        for (n, ids) in chains.iter().enumerate() {
            let line = sk.curve(ids[0]).unwrap();
            for (p, x) in [(line.start_point(), -79.8559), (line.end_point(), -44.8845)] {
                assert!(p.distance(at((x, lines[n]))) < 1e-3 * MM, "{typed} on {typed_on}: line {n} at {}", p / MM);
            }
            assert!((radius(&sk, ids[1]) - inner - 5.0 * n as f64).abs() < 1e-3, "{typed} on {typed_on}: arc {n}");
            let out = (was[n] - at((-44.8845, 35.387))).normalize();
            let free = centre + out * (inner + 5.0 * n as f64) * MM;
            assert!(sk.curve(ids[1]).unwrap().end_point().distance(free) < 1e-3 * MM, "{typed} on {typed_on}: end {n}");
        }
    }
}

/// live2 hm1231-sk-twice-free, -radius, -copyrad, -one, -onesh, -oneorg, -org and hm1228-sk-ofstwice s117: a level line and an arc
/// on from it, offset 5 mm downwards once or twice; one distance typed. Of the runs it parts, the side on the Origin stays,
/// else the one with fewer runs moves, else the original.
#[test]
fn a_distance_between_offsets_of_offsets_moves_the_smaller_side() {
    struct Case {
        copies: usize,
        sized: Option<usize>,
        on_origin: bool,
        edit: (usize, f64),
        up: &'static [f64],
        centre_up: f64,
    }
    let case = |copies, sized, on_origin, edit, up, centre_up| Case { copies, sized, on_origin, edit, up, centre_up };
    let cases = [
        case(2, None, false, (0, 8.0), &[3.0, 0.0, 0.0], 3.0),
        case(2, None, false, (1, 8.0), &[0.0, 0.0, -3.0], 0.0),
        case(2, Some(0), false, (0, 8.0), &[3.0, 0.0, 0.0], 3.0),
        case(2, Some(0), false, (1, 8.0), &[0.0, 0.0, -3.0], 0.0),
        case(2, Some(1), false, (0, 8.0), &[3.0, 0.0, 0.0], 0.0),
        case(2, Some(1), false, (1, 8.0), &[0.0, 0.0, -3.0], 0.0),
        case(1, Some(0), false, (0, 8.0), &[3.0, 0.0], 3.0),
        case(1, Some(0), false, (0, 3.0), &[-2.0, 0.0], -2.0),
        case(1, Some(0), true, (0, 8.0), &[0.0, -3.0], 0.0),
        case(1, Some(0), true, (0, 3.0), &[0.0, 2.0], 0.0),
        case(2, Some(0), true, (0, 8.0), &[0.0, -3.0, -3.0], 0.0),
        case(2, Some(0), true, (1, 8.0), &[0.0, 0.0, -3.0], 0.0),
    ];
    for (n, c) in cases.iter().enumerate() {
        let (left, line, r) = if c.on_origin { (0.0, 0.0, 25.0) } else { (-79.8559, 20.2393, 20.0) };
        let (joint, centre) = ((left + 35.0, line), (left + 35.0, line + r));
        let mut sk = Sketch::new();
        let joints = [(left, line), joint, (centre.0 + r, centre.1)];
        let mut runs = vec![chain(&mut sk, &joints, &[Draw::Line, Draw::Arc { centre, clockwise: false }])];
        if c.on_origin {
            let origin = sk.use_external_point(DVec2::ZERO);
            let start = sk.endpoints(runs[0][0]).unwrap().0;
            sk.add_constraint(ConstraintKind::Coincident { a: start, b: origin }).unwrap();
        }
        sk.add_constraint(ConstraintKind::Horizontal { a: runs[0][0], b: None }).unwrap();
        sk.add_constraint(ConstraintKind::Tangent { a: runs[0][0], b: runs[0][1] }).unwrap();
        let mut dims = Vec::new();
        for k in 0..c.copies {
            let made = sk.offset(&runs[k], -5.0 * MM).unwrap();
            let copy_of = |s: EntityId| {
                made.constraints_added.iter().find_map(|c| match sk.constraint(*c)?.kind {
                    ConstraintKind::OffsetPair { source, copy, .. } if source == s => Some(copy),
                    ConstraintKind::Distance { a, b, .. } if a == s => Some(b),
                    _ => None,
                })
            };
            let copies = runs[k].iter().map(|s| copy_of(*s).unwrap()).collect();
            dims.push(distance_of(&sk, &made));
            runs.push(copies);
        }
        if let Some(k) = c.sized {
            sk.add_constraint(ConstraintKind::Radius { curve: runs[k][1], value: (r + 5.0 * k as f64) * MM }).unwrap();
        }
        assert!(sk.solve().is_solved());
        assert!(retype(&mut sk, dims[c.edit.0], c.edit.1), "case {n}");
        for (k, run) in runs.iter().enumerate() {
            let y = line - 5.0 * k as f64 + c.up[k];
            let now = sk.curve(run[0]).unwrap();
            for (p, x) in [(now.start_point(), left), (now.end_point(), joint.0)] {
                assert!(p.distance(at((x, y))) < 1e-3 * MM, "case {n}, line {k}: {} for {x}, {y}", p / MM);
            }
            let Curve2::Arc { center, radius, .. } = sk.curve(run[1]).unwrap() else { panic!("case {n}: no arc") };
            assert!(center.distance(at((centre.0, centre.1 + c.centre_up))) < 1e-3 * MM, "case {n}, centre {k}: {}", center / MM);
            assert!((radius / MM - (centre.1 + c.centre_up - y)).abs() < 1e-3, "case {n}, radius {k}: {}", radius / MM);
        }
    }
}

/// Live2 hm1228-sk-ofsarcheld s107-s167 and -ofsagainst s199: a free arc drawn counter-clockwise stays when a negative
/// number takes its copy across it, and moves by every other number; a clockwise one (-ofsagainst s143) and a circle
/// (-ofsarcheld s207-s237) always move, the copy stays.
#[test]
fn a_negative_distance_moves_a_counter_clockwise_arcs_copy() {
    type Edits = &'static [(f64, f64, f64)];
    let cases: [(&str, f64, f64, Edits); 3] = [
        ("counter-clockwise", 14.8697, 19.8697, &[(-5.0, 14.8697, 9.8697), (-14.0, 23.8697, 9.8697), (-16.0, 25.8697, 9.8697), (-30.0, 39.8697, 9.8697), (-5.0, 14.8697, 9.8697)]),
        ("clockwise", 18.1017, 15.1017, &[(-3.0, 12.1017, 15.1017)]),
        ("circle", 15.1451, 20.1451, &[(-5.0, 25.1451, 20.1451), (-16.0, 36.1451, 20.1451), (5.0, 15.1451, 20.1451)]),
    ];
    for (name, own, copy, edits) in cases {
        let radius = |c: &Curve2| match c {
            Curve2::Arc { radius, .. } | Curve2::Circle { radius, .. } => radius / MM,
            c => panic!("{c:?}"),
        };
        let mut sk = Sketch::new();
        let id = if name == "circle" {
            sk.add_circle(at((-59.7542, 30.1525)), own * MM)
        } else {
            let m = sk.add_point(at((-59.7542, 30.1525)));
            let (s, e) = (sk.add_point(at((-59.7542 + own, 30.1525))), sk.add_point(at((-59.7542 - own, 30.1525))));
            let id = sk.add_arc_between(m, s, e).unwrap();
            sk.set_clockwise(id, name == "clockwise");
            id
        };
        let made_by = |sk: &Sketch, d: f64| {
            let mut sk = sk.clone();
            let made = sk.offset(&[id], d * MM).unwrap();
            ((radius(&copies(&sk, &[id])[0]) - copy).abs() < 1e-6).then_some((sk, made))
        };
        let d = (copy - own).abs();
        let (mut sk, made) = made_by(&sk, d).or_else(|| made_by(&sk, -d)).unwrap();
        let dim = distance_of(&sk, &made);
        sk.set_dimension_value(dim, d * MM).unwrap();
        assert!(sk.solve().is_solved() && (radius(&copies(&sk, &[id])[0]) - copy).abs() < 1e-6, "{name}: {d}");
        for &(typed, own, copy) in edits {
            assert!(retype(&mut sk, dim, typed), "{name}: {typed}");
            let now = (radius(&sk.curve(id).unwrap()), radius(&copies(&sk, &[id])[0]));
            assert!((now.0 - own).abs() < 1e-3 && (now.1 - copy).abs() < 1e-3, "{name}: {typed} gives {now:?}, not {own}, {copy}");
            let centre = match sk.curve(id).unwrap() {
                Curve2::Arc { center, .. } | Curve2::Circle { center, .. } => center,
                c => panic!("{c:?}"),
            };
            assert!(centre.distance(at((-59.7542, 30.1525))) < 1e-6 * MM, "{name}: {typed} moves the centre");
        }
    }
}

/// live2 hm1228-sk-ofschain, -ofschain2 (free: the first copy stays, all else moves), -ofsfix (held) and -ofsheld12 (its first
/// end on the Origin): past the radius the arc's copy is through its centre, and the way back ends where it began.
#[test]
fn past_an_arcs_radius_a_chain_keeps_its_lines_straight() {
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Tie {
        Free,
        Held,
        OnOrigin,
    }
    for tie in [Tie::Free, Tie::Held, Tie::OnOrigin] {
        for first in [2.0, -2.0] {
            let mut sk = Sketch::new();
            let (x, y) = if tie == Tie::OnOrigin { (0.0, 0.0) } else { (-89.769, -29.877) };
            let joints = [(x, y), (x + 39.928, y), (x + 49.841, y + 9.913), (x + 49.841, y + 39.928)];
            let ids = chain(&mut sk, &joints, &[Draw::Line, Draw::Arc { centre: (x + 39.928, y + 9.913), clockwise: false }, Draw::Line]);
            sk.add_constraint(ConstraintKind::Horizontal { a: ids[0], b: None }).unwrap();
            sk.add_constraint(ConstraintKind::Vertical { a: ids[2], b: None }).unwrap();
            match tie {
                Tie::Free => {}
                Tie::Held => {
                    for id in &ids {
                        sk.add_constraint(ConstraintKind::Fix { entity: *id }).unwrap();
                    }
                }
                Tie::OnOrigin => {
                    let (start, origin) = (sk.endpoints(ids[0]).unwrap().0, sk.add_point(DVec2::ZERO));
                    sk.entity_mut(origin).unwrap().external = true;
                    sk.add_constraint(ConstraintKind::Coincident { a: start, b: origin }).unwrap();
                }
            }
            let made = sk.offset(&ids, first * MM).unwrap();
            let dim = distance_of(&sk, &made);
            for d in [12.0, 1.0, -2.0, -12.0, 12.0, 15.0, -1.0, 2.0] {
                let step = format!("{tie:?} from {first}, {d}");
                assert!(retype(&mut sk, dim, d), "{step}");
                let left = d * first.signum();
                stands_across(&sk, &ids, &joints, (0.0, if tie == Tie::Free { first - left } else { 0.0 }), left, &step);
            }
        }
    }
}

/// live2 hm1228-sk-ofsfix.
#[test]
fn a_held_arcs_copy_goes_through_its_centre() {
    let mut sk = Sketch::new();
    let ids = line_arc_line(&mut sk);
    past_an_arcs_radius(
        &mut sk,
        &ids,
        2.0,
        &[
            (12.0, &[(-49.84, -17.88), (-51.927, -19.967)]),
            (1.0, &[(-49.84, -28.88), (-40.927, -19.967)]),
            (12.0, &[(-49.84, -17.88), (-51.927, -19.967)]),
            (15.0, &[(-49.84, -14.88), (-54.927, -19.967)]),
            (2.0, &[(-49.84, -27.88), (-41.927, -19.967)]),
        ],
    );
}

/// live2 hm1228-sk-ofsfixprof2.
#[test]
fn a_held_profiles_corner_goes_through_its_centre() {
    let mut sk = Sketch::new();
    let ids = chain(
        &mut sk,
        &[(20.1017, -40.0), (80.1313, -40.0), (80.1313, 5.0943), (75.1747, 10.0509), (30.0149, 10.0509), (20.1017, 0.0)],
        &[Draw::Line, Draw::Line, Draw::Arc { centre: (75.1747, 5.0943), clockwise: false }, Draw::Line, Draw::Line, Draw::Line],
    );
    let slanted: [&[(f64, f64)]; 4] = [
        &[(31.2696, 7.0508), (23.1017, -1.2305)],
        &[(32.5244, 4.0508), (26.1017, -2.4611)],
        &[(33.3609, 2.0508), (28.1017, -3.2814)],
        &[(35.0339, -1.9492), (32.1017, -4.9222)],
    ];
    past_an_arcs_radius(&mut sk, &ids, 3.0, &[(6.0, slanted[1]), (8.0, slanted[2]), (12.0, slanted[3]), (3.0, slanted[0])]);
}

/// A closed spline and one that ends on it: the closed one's copy too runs straight on to their sharp outer corner.
#[test]
fn a_closed_spline_with_a_tail_is_offset() {
    for d in [3.0, 8.0, 18.0, -3.0, -8.0, -18.0] {
        let mut sk = Sketch::new();
        let point = |sk: &mut Sketch, p: (f64, f64)| sk.add_point(at(p));
        let mut around = [(0.0, 0.0), (20.0, 12.0), (40.0, 0.0), (20.0, -12.0)].map(|p| point(&mut sk, p)).to_vec();
        around.push(around[0]);
        let mut tail = [(-20.0, 12.0), (-40.0, 0.0), (-20.0, -12.0)].map(|p| point(&mut sk, p)).to_vec();
        tail.push(around[0]);
        let handles = [(-30.0 - 2.0 / 9.0, 8.0 + 8.0 / 15.0), (-5.0 - 7.0 / 9.0, -6.0 - 2.0 / 15.0)].map(|p| point(&mut sk, p));
        let closed = sk.add_entity(Geometry::FitSpline { points: around, handles: None }, false, false).unwrap();
        let open = sk.add_entity(Geometry::FitSpline { points: tail, handles: Some((handles[0], handles[1])) }, false, false).unwrap();
        let ids = [closed, open];
        let before: Vec<_> = ids.iter().map(|id| (*id, sk.curve(*id).unwrap())).collect();
        let made = sk.offset(&ids, d * MM);
        assert!(made.is_ok(), "{d}: {:?}", made.err());
        assert!(sk.solve().is_solved(), "{d}");
        assert!(moved(&sk, &before) < 1e-9, "{d}");
        assert!(!copies(&sk, &ids).is_empty(), "{d}");
    }
}

/// Numbers that look random and are the same on every machine.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, from: f64, to: f64) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        from + (to - from) * (self.0 >> 40) as f64 / (1u64 << 24) as f64
    }

    /// Joints 15 to 30 mm on from each other, turning up to 80 degrees at each, a line, a spline or a Bezier between them.
    fn chain(&mut self, sk: &mut Sketch) -> Vec<EntityId> {
        let on = |p: DVec2, way: f64, long: f64| p + DVec2::from_angle(way) * long;
        let (mut p, mut way) = (DVec2::ZERO, self.roll(0.0, 6.0));
        let (mut joints, mut curves) = (vec![(0.0, 0.0)], Vec::new());
        for _ in 0..self.roll(1.0, 4.0) as usize {
            let bend = self.roll(-1.0, 1.0);
            let (a, b) = (on(p, way + bend, self.roll(5.0, 10.0)), on(p, way + 0.5 * bend, self.roll(12.0, 20.0)));
            let end = on(b, way - 0.5 * bend, self.roll(5.0, 10.0));
            curves.push(match self.roll(0.0, 4.0) as usize {
                0 if !curves.is_empty() => Draw::Line,
                1 => Draw::Bezier([a.into(), b.into()]),
                _ => Draw::Spline(vec![a.into(), b.into()]),
            });
            joints.push(end.into());
            (p, way) = (end, way + self.roll(-1.4, 1.4));
        }
        chain(sk, &joints, &curves)
    }
}

/// A small part of the set every change to Offset is measured on: made at one distance and taken to others, each copy is what
/// one made there is, none comes nearer than the distance, and the original stays.
#[test]
fn drawn_at_random_every_copy_keeps_its_distance() {
    let mut dice = Dice(1229);
    let (mut bad, mut refused) = (Vec::new(), Vec::new());
    for k in 0..12 {
        let mut bare = Sketch::new();
        let ids = dice.chain(&mut bare);
        let before: Vec<(EntityId, Curve2)> = ids.iter().map(|id| (*id, bare.curve(*id).unwrap())).collect();
        let near = |sk: &Sketch, d: f64| {
            let nearest = |p: DVec2| before.iter().map(|(_, c)| c.closest(p).2).fold(f64::INFINITY, f64::min);
            d - copies(sk, &ids).iter().flat_map(|c| samples(c, 40)).map(nearest).fold(f64::INFINITY, f64::min) / MM
        };
        for (first, to) in [(1.0, 4.0), (4.0, 1.5), (-1.0, -4.0), (-4.0, -1.5)] {
            let (mut sk, mut fresh) = (bare.clone(), bare.clone());
            let made = match sk.offset(&ids, first * MM) {
                Ok(made) => made,
                Err(e) => { refused.push(format!("{k} {first}: {e}")); continue }
            };
            let dim = distance_of(&sk, &made);
            let (solved, close) = (sk.solve().is_solved(), near(&sk, f64::abs(first)));
            if !solved || close > 1e-3 || moved(&sk, &before) > 1e-12 {
                bad.push(format!("{k} {first}: solved {solved}, {close:.4} mm too near, moved {:.1e}", moved(&sk, &before)));
            }
            let could = fresh.offset(&ids, to * MM).is_ok();
            let solved = retype(&mut sk, dim, f64::abs(to));
            let off = if could { apart(&copies(&sk, &ids), &copies(&fresh, &ids)) } else { 0.0 };
            if solved != could || off > 1e-6 || moved(&sk, &before) > 1e-12 {
                bad.push(format!("{k} {first} -> {to}: could {could}, solved {solved}, {off:.1e} off, moved {:.1e}", moved(&sk, &before)));
            }
        }
    }
    assert!(bad.is_empty() && refused.is_empty(), "{} wrong\n{}\nrefused: {refused:#?}", bad.len(), bad.join("\n"));
}

/// Only the copy moves when the distance of a line and an arc's copy is set, whatever their corner's angle.
#[test]
fn a_corner_at_an_arc_stays_when_its_copy_moves() {
    for degrees in [30.0f64, 60.0, 90.0, 120.0, 150.0] {
        for side in [-1.0, 1.0] {
            let mut sk = Sketch::new();
            let on = |a: f64| DVec2::from_angle(a.to_radians()) * 20.0 * MM;
            let c = on(degrees + 90.0);
            let line = sk.add_line(DVec2::new(-40.0 * MM, 0.0), DVec2::ZERO);
            let arc = sk.add_arc(c, DVec2::ZERO, c + on(degrees + 100.0));
            let (a, b) = (sk.endpoints(line).unwrap().1, sk.endpoints(arc).unwrap().0);
            sk.add_constraint(ConstraintKind::Coincident { a, b }).unwrap();
            let before: Vec<_> = [line, arc].map(|id| (id, sk.curve(id).unwrap())).to_vec();
            let made = sk.offset(&[line, arc], side * 2.0 * MM).unwrap();
            let dim = distance_of(&sk, &made);
            for d in [3.0, 1.0, 2.0] {
                assert!(retype(&mut sk, dim, d), "{degrees} {side} {d}");
                let by = moved(&sk, &before);
                assert!(by < 1e-6 * MM, "{degrees} {side} {d}: moved {by}");
            }
        }
    }
}

/// Notches round the width where their walls run out of room: outwards past half the width only the outline has copies,
/// everywhere else there is one per line; each at the distance from its line, and back at the first value as it was made.
#[test]
fn a_notch_comes_back_to_where_it_was_made() {
    let level = [(34.0, 8.0), (34.0, -3.0), (34.0, -8.0), (38.8, 8.0), (38.8, -8.0), (38.8, -12.8), (42.0, -7.0), (42.0, -8.0), (42.0, -16.0)];
    let slanted = [(34.0, 3.0), (34.0, -3.0), (34.0, -8.0), (42.0, -16.0)];
    for (wall, first, turned) in level.map(|(w, d)| (w, d, 0.0_f64)).into_iter().chain(slanted.map(|(w, d)| (w, d, 20.0))) {
        let mut sk = Sketch::new();
        let joints = [(0.0, 0.0), (60.0, 0.0), (60.0, 40.0), (wall, 40.0), (wall, 20.0), (26.0, 20.0), (26.0, 40.0), (0.0, 40.0)];
        let p: Vec<EntityId> = joints.iter().map(|q| sk.add_point(DVec2::from_angle(turned.to_radians()).rotate(at(*q)))).collect();
        let ids: Vec<EntityId> = (0..8).map(|k| sk.add_line_between(p[k], p[(k + 1) % 8]).unwrap()).collect();
        let before: Vec<(EntityId, Curve2)> = ids.iter().map(|id| (*id, sk.curve(*id).unwrap())).collect();
        let made = sk.offset(&ids, first * MM).unwrap();
        assert_eq!(moved(&sk, &before), 0.0, "{wall}, {first}, {turned}: making it moved the original");
        let dim = distance_of(&sk, &made);
        let count = if -2.0 * first >= wall - 26.0 { 5 } else { 8 };
        let mut at_first: Option<Vec<(DVec2, DVec2)>> = None;
        for d in [first.abs(), 4.8, 12.8, first.abs(), 12.8, first.abs()] {
            assert!(retype(&mut sk, dim, d), "{wall}, {first}, {turned}: {d}");
            let now = copies(&sk, &ids);
            assert_eq!(now.len(), count, "{wall}, {first}, {turned}: {d}");
            if d != first.abs() {
                continue;
            }
            let all: Vec<(DVec2, DVec2)> = ids.iter().map(|id| sk.curve(*id).unwrap()).chain(now).map(|c| (c.start_point(), c.end_point())).collect();
            let was = at_first.get_or_insert_with(|| all.clone());
            let off = all.iter().zip(was.iter()).map(|(a, b)| a.0.distance(b.0).max(a.1.distance(b.1))).fold(0.0, f64::max);
            assert!(off < 1e-6 * MM, "{wall}, {first}, {turned}: {off} from where it was made");
        }
    }
}

/// Live (hm1228-sk-ofsnotchorig): a notch with its corner on the Origin, offset 8 to the inside, then 4.8, 12.8 and 8. The
/// right side and the notch's left wall move, their copies stay; elsewhere the copies move, folded at 12.8.
#[test]
fn a_notch_on_the_origin_moves_as_live() {
    let (right, top, wall, floor, other) = (60.0072, 40.0741, 34.0439, 20.1380, 26.0077);
    let joints = [(0.0, 0.0), (right, 0.0), (right, top), (wall, top), (wall, floor), (other, floor), (other, top), (0.0, top)];
    let mut sk = Sketch::new();
    let origin = sk.add_point(DVec2::ZERO);
    sk.entity_mut(origin).unwrap().external = true;
    let p: Vec<EntityId> = joints.iter().map(|q| sk.add_point(at(*q))).collect();
    let ids: Vec<EntityId> = (0..8).map(|k| sk.add_line_between(p[k], p[(k + 1) % 8]).unwrap()).collect();
    sk.add_constraint(ConstraintKind::Coincident { a: p[0], b: origin }).unwrap();
    for (k, a) in ids.iter().copied().enumerate() {
        sk.add_constraint(if k % 2 == 0 { ConstraintKind::Horizontal { a, b: None } } else { ConstraintKind::Vertical { a, b: None } }).unwrap();
    }
    let made = sk.offset(&ids, 8.0 * MM).unwrap();
    let dim = distance_of(&sk, &made);
    let loop_of = |x0: f64, y0: f64, x1: f64, y1: f64, wall: f64, floor: f64, other: f64| {
        [(x0, y0), (x1, y0), (x1, y1), (wall, y1), (wall, floor), (other, floor), (other, y1), (x0, y1)]
    };
    for d in [4.8, 12.8, 8.0, 12.8, 8.0] {
        assert!(retype(&mut sk, dim, d), "{d}");
        let by = d - 8.0;
        for (id, want) in p.iter().zip(loop_of(0.0, 0.0, right + by, top, wall, floor, other + by)) {
            let is = sk.point(*id).unwrap() / MM;
            assert!(is.distance(want.into()) < 1e-6, "{d}: the original's corner at {is}, live {want:?}");
        }
        assert_eq!(copies(&sk, &ids).len(), 8, "{d}");
        for want in loop_of(d, d, right - 8.0, top - d, wall + d, floor - d, other - 8.0) {
            assert!(ends_at(&sk, &ids, want), "{d}: no corner at {want:?}: {:?}", copies(&sk, &ids));
        }
    }
}

/// Live (hm1228-sk-ofsstepfresh): a 3 mm step off the Origin, offset 8 to the inside, folds the same way at 12.8.
#[test]
fn a_step_folds_past_its_height_as_live() {
    let loop_of = |x0: f64, y0: f64, x1: f64, y1: f64, step: f64, y2: f64| [(x0, y0), (x1, y0), (x1, y1), (step, y1), (step, y2), (x0, y2)];
    let (x0, y0, x1, y1, step, y2) = (20.135, 20.138, 80.0979, 40.0741, 60.0072, 43.0104);
    let mut sk = Sketch::new();
    let p: Vec<EntityId> = loop_of(x0, y0, x1, y1, step, y2).iter().map(|q| sk.add_point(at(*q))).collect();
    let ids: Vec<EntityId> = (0..6).map(|k| sk.add_line_between(p[k], p[(k + 1) % 6]).unwrap()).collect();
    for (k, a) in ids.iter().copied().enumerate() {
        sk.add_constraint(if k % 2 == 0 { ConstraintKind::Horizontal { a, b: None } } else { ConstraintKind::Vertical { a, b: None } }).unwrap();
    }
    let made = sk.offset(&ids, 8.0 * MM).unwrap();
    let dim = distance_of(&sk, &made);
    for d in [4.8, 12.8, 8.0] {
        assert!(retype(&mut sk, dim, d), "{d}");
        let by = d - 8.0;
        for (id, want) in p.iter().zip(loop_of(x0, y0, x1 + by, y1, step + by, y2)) {
            let is = sk.point(*id).unwrap() / MM;
            assert!(is.distance(want.into()) < 1e-6, "{d}: the original's corner at {is}, live {want:?}");
        }
        assert_eq!(copies(&sk, &ids).len(), 6, "{d}");
        for want in loop_of(x0 + d, y0 + d, x1 - 8.0, y1 - d, step - 8.0, y2 - d) {
            assert!(ends_at(&sk, &ids, want), "{d}: no corner at {want:?}: {:?}", copies(&sk, &ids));
        }
    }
}

/// An offset set further than its shape has room for, whatever was typed before, comes back to where it was made: the
/// originals and the copies, on the Origin and off it, on both sides.
#[test]
fn an_offset_set_too_far_comes_back() {
    let notch = vec![(0.0, 0.0), (60.0, 0.0), (60.0, 40.0), (34.0, 40.0), (34.0, 20.0), (26.0, 20.0), (26.0, 40.0), (0.0, 40.0)];
    let slit = vec![(0.0, 0.0), (60.0, 0.0), (60.0, 40.0), (34.0, 40.0), (34.0, 35.0), (26.0, 35.0), (26.0, 40.0), (0.0, 40.0)];
    let step = vec![(0.0, 0.0), (60.0, 0.0), (60.0, 20.0), (40.0, 20.0), (40.0, 23.0), (0.0, 23.0)];
    let low = vec![(0.0, 0.0), (60.0, 0.0), (60.0, 20.0), (0.0, 20.0)];
    let slant = vec![(0.0, 0.0), (50.0, 0.0), (40.0, 20.0), (0.0, 20.0)];
    let mut bad = Vec::new();
    for (name, joints) in [("notch", notch), ("slit", slit), ("step", step), ("low", low), ("slant", slant)] {
        for (on, side) in [(true, 1.0), (true, -1.0), (false, 1.0), (false, -1.0)] {
            for steps in [vec![12.8, 8.0], vec![4.8, 12.8, 8.0], vec![4.8, 12.8, 18.0, 12.8, 8.0], vec![12.8, 4.8, 8.0]] {
                let mut sk = Sketch::new();
                let origin = sk.add_point(DVec2::ZERO);
                sk.entity_mut(origin).unwrap().external = true;
                let n = joints.len();
                let p: Vec<EntityId> = joints.iter().map(|q| sk.add_point(at(*q) + if on { DVec2::ZERO } else { at((7.0, 5.0)) })).collect();
                let ids: Vec<EntityId> = (0..n).map(|k| sk.add_line_between(p[k], p[(k + 1) % n]).unwrap()).collect();
                if on {
                    sk.add_constraint(ConstraintKind::Coincident { a: p[0], b: origin }).unwrap();
                }
                for (k, a) in ids.iter().copied().enumerate().filter(|(k, _)| name != "slant" || *k != 1) {
                    sk.add_constraint(if k % 2 == 0 { ConstraintKind::Horizontal { a, b: None } } else { ConstraintKind::Vertical { a, b: None } }).unwrap();
                }
                let made = sk.offset(&ids, side * 8.0 * MM).unwrap();
                let dim = distance_of(&sk, &made);
                let first: Vec<(EntityId, Curve2)> = sk.entities().filter_map(|e| Some((e.id, sk.curve(e.id)?))).collect();
                let solved = steps.iter().all(|d| retype(&mut sk, dim, *d));
                let went = moved(&sk, &first) / MM;
                if !solved || went > 1e-6 {
                    bad.push(format!("{name}, on the Origin {on}, side {side}, {steps:?}: solved {solved}, {went:.4} mm off"));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// A 60 x 10 rectangle on the Origin, 5 inside: nothing is left, so it gets one copy, and no value moves the original.
#[test]
fn a_rectangle_with_no_width_left_stays_on_the_origin() {
    let mut sk = Sketch::new();
    let origin = sk.add_point(DVec2::ZERO);
    sk.entity_mut(origin).unwrap().external = true;
    let p = [(0.0, 0.0), (60.0, 0.0), (60.0, 10.0), (0.0, 10.0)].map(|q| sk.add_point(at(q)));
    let ids: Vec<EntityId> = (0..4).map(|k| sk.add_line_between(p[k], p[(k + 1) % 4]).unwrap()).collect();
    sk.add_constraint(ConstraintKind::Coincident { a: p[0], b: origin }).unwrap();
    let before: Vec<(EntityId, Curve2)> = ids.iter().map(|id| (*id, sk.curve(*id).unwrap())).collect();
    let made = sk.offset(&ids, 5.0 * MM).unwrap();
    let dim = distance_of(&sk, &made);
    assert_eq!(copies(&sk, &ids).len(), 1);
    for d in [8.0, 5.0, 3.0, 5.0, 12.5] {
        assert!(retype(&mut sk, dim, d), "{d}");
        assert_eq!(moved(&sk, &before), 0.0, "{d}: the original moved");
    }
}

/// Live (hm1228-sk-ofsrectorig): a rectangle with its corner on the Origin, offset 8 to the inside, then 4.8, 12.8 and 8:
/// the original's right side moves and its copy stays, on the other sides the copies move.
#[test]
fn a_rectangle_on_the_origin_moves_as_live() {
    let (right, top) = (60.0072, 40.0741);
    let mut sk = Sketch::new();
    let origin = sk.add_point(DVec2::ZERO);
    sk.entity_mut(origin).unwrap().external = true;
    let p = [(0.0, 0.0), (right, 0.0), (right, top), (0.0, top)].map(|q| sk.add_point(at(q)));
    let ids: Vec<EntityId> = (0..4).map(|k| sk.add_line_between(p[k], p[(k + 1) % 4]).unwrap()).collect();
    sk.add_constraint(ConstraintKind::Coincident { a: p[0], b: origin }).unwrap();
    for (k, a) in ids.iter().copied().enumerate() {
        sk.add_constraint(if k % 2 == 0 { ConstraintKind::Horizontal { a, b: None } } else { ConstraintKind::Vertical { a, b: None } }).unwrap();
    }
    let made = sk.offset(&ids, 8.0 * MM).unwrap();
    let dim = distance_of(&sk, &made);
    for d in [8.0, 4.8, 12.8, 8.0] {
        assert!(retype(&mut sk, dim, d), "{d}");
        let x1 = right + d - 8.0;
        for (id, want) in p.iter().zip([(0.0, 0.0), (x1, 0.0), (x1, top), (0.0, top)]) {
            let is = sk.point(*id).unwrap() / MM;
            assert!(is.distance(want.into()) < 1e-6, "{d}: the original's corner at {is}, live {want:?}");
        }
        assert_eq!(copies(&sk, &ids).len(), 4, "{d}");
        for want in [(d, d), (right - 8.0, d), (right - 8.0, top - d), (d, top - d)] {
            assert!(ends_at(&sk, &ids, want), "{d}: no corner at {want:?}: {:?}", copies(&sk, &ids));
        }
    }
}

/// Live (hm1228-sk-ofsnotchout): a notch 8.036 wide offset outwards at 5 has no copy of its walls and its floor, the two
/// tops meet in line with the first wall's; 8, 4.8 and 12.8 typed after it only move what there is, and 8 is 8 again.
#[test]
fn a_notch_without_room_has_no_copies_of_its_walls() {
    let mut sk = Sketch::new();
    let joints = [(20.135, 20.138), (80.098, 20.138), (80.098, 60.010), (54.135, 60.010), (54.135, 40.074), (46.098, 40.074), (46.098, 60.010), (20.135, 60.010)];
    let p: Vec<EntityId> = joints.iter().map(|q| sk.add_point(at(*q))).collect();
    let ids: Vec<EntityId> = (0..8).map(|k| sk.add_line_between(p[k], p[(k + 1) % 8]).unwrap()).collect();
    let made = sk.offset(&ids, -5.0 * MM).unwrap();
    let dim = distance_of(&sk, &made);
    let corners = |x0: f64, y0: f64, x1: f64, y1: f64| [(x0, y0), (x1, y0), (x1, y1), (49.135, y1), (x0, y1)];
    let rest = |sk: &Sketch| ids.iter().map(|id| sk.curve(*id).unwrap()).map(|c| (c.start_point() / MM, c.end_point() / MM)).collect::<Vec<_>>();
    let check = |sk: &Sketch, d: f64, copy: [(f64, f64); 5], sources: [f64; 4]| {
        assert_eq!(copies(sk, &ids).len(), 5, "{d}");
        for q in copy {
            assert!(ends_at(sk, &ids, q), "{d}: no corner at {q:?}: {:?}", copies(sk, &ids));
        }
        let now = rest(sk);
        let [left, bottom, top, floor] = sources;
        let is = [now[7].0.x, now[0].0.y, now[2].0.y, now[4].0.y, now[1].0.x, now[3].0.x, now[5].0.x];
        for (is, want) in is.iter().zip([left, bottom, top, floor, 80.098, 54.135, 46.098]) {
            assert!((is - want).abs() < 2e-3, "{d}: {is} for {want}");
        }
    };
    check(&sk, 5.0, corners(15.135, 15.138, 85.098, 65.010), [20.135, 20.138, 60.010, 40.074]);
    for (d, x1, by) in [(8.0, 88.098, 3.0), (4.8, 84.898, -0.2), (12.8, 92.898, 7.8), (8.0, 88.098, 3.0)] {
        assert!(retype(&mut sk, dim, d), "{d}");
        check(&sk, d, corners(15.135, 15.138, x1, 65.010), [20.135 + by, 20.138 + by, 60.010 - by, 40.074 - by]);
    }
}

/// A rounded rectangle offset inwards past its corners' radius: the arcs have no room, the lines meet sharp.
#[test]
fn a_rounded_rectangle_past_its_radius_has_sharp_corners() {
    let mut sk = Sketch::new();
    let joints = [(6.0, 0.0), (54.0, 0.0), (60.0, 6.0), (60.0, 34.0), (54.0, 40.0), (6.0, 40.0), (0.0, 34.0), (0.0, 6.0)];
    let centers = [(54.0, 6.0), (54.0, 34.0), (6.0, 34.0), (6.0, 6.0)];
    let p: Vec<EntityId> = joints.iter().map(|q| sk.add_point(at(*q))).collect();
    let ids: Vec<EntityId> = (0..4)
        .flat_map(|k| {
            let c = sk.add_point(at(centers[k]));
            [sk.add_line_between(p[2 * k], p[2 * k + 1]).unwrap(), sk.add_arc_between(c, p[2 * k + 1], p[(2 * k + 2) % 8]).unwrap()]
        })
        .collect();
    let before: Vec<(EntityId, Curve2)> = ids.iter().map(|id| (*id, sk.curve(*id).unwrap())).collect();
    sk.offset(&ids, 8.0 * MM).unwrap();
    assert_eq!(moved(&sk, &before), 0.0);
    assert_eq!(copies(&sk, &ids).len(), 4);
    for q in [(8.0, 8.0), (52.0, 8.0), (52.0, 32.0), (8.0, 32.0)] {
        assert!(ends_at(&sk, &ids, q), "no corner at {q:?}: {:?}", copies(&sk, &ids));
    }
}

/// Live (hm1228-sk-ofsstepin): a 3 mm step offset outwards at 5, then set to 8 inside, 4.8, 12.8 and 8: its six copies stay
/// unfolded, the original or the copy of each side moves, and 8 is 8 again.
#[test]
fn a_free_steps_sides_move_as_in_live() {
    let mut sk = Sketch::new();
    let joints = [(20.135, 20.138), (80.098, 20.138), (80.098, 40.074), (60.007, 40.074), (60.007, 43.010), (20.135, 43.010)];
    let p: Vec<EntityId> = joints.iter().map(|q| sk.add_point(at(*q))).collect();
    let ids: Vec<EntityId> = (0..6).map(|k| sk.add_line_between(p[k], p[(k + 1) % 6]).unwrap()).collect();
    let made = sk.offset(&ids, -5.0 * MM).unwrap();
    let dim = distance_of(&sk, &made);
    let outline = |[left, step, right, bottom, low, high]: [f64; 6]| [(left, bottom), (right, bottom), (right, low), (step, low), (step, high), (left, high)];
    let inside = [7.135, 60.007, 80.098, 7.138, 53.074, 56.010];
    for (d, source, copy) in [
        (-8.0, inside, [15.135, 52.007, 72.098, 15.138, 45.074, 48.010]),
        (-4.8, [7.135, 56.807, 76.898, 7.138, 53.074, 56.010], [11.935, 52.007, 72.098, 11.938, 48.274, 51.210]),
        (-12.8, [7.135, 64.807, 84.898, 7.138, 53.074, 56.010], [19.935, 52.007, 72.098, 19.938, 40.274, 43.210]),
        (-8.0, inside, [15.135, 52.007, 72.098, 15.138, 45.074, 48.010]),
    ] {
        assert!(retype(&mut sk, dim, d), "{d}");
        assert_eq!(copies(&sk, &ids).len(), 6, "{d}");
        assert!(outline(copy).iter().all(|q| ends_at(&sk, &ids, *q)), "{d}: {:?}", copies(&sk, &ids));
        for (q, want) in p.iter().zip(outline(source)) {
            let is = sk.point(*q).unwrap() / MM;
            assert!(is.distance(DVec2::new(want.0, want.1)) < 2e-3, "{d}: {is} for {want:?}");
        }
    }
}

/// live2 hm1228-sk-ofssjoin: an edit leaves the free ends and the joint at their angles, on the sources and the copies.
#[test]
fn the_free_ends_of_an_s_stay_at_their_angles() {
    let mut wrong = Vec::new();
    for (pinned, first, last) in [(false, 90.0, -90.0), (true, 90.0, -90.0), (false, 100.0, -70.0), (true, 100.0, -70.0)] {
        for made_at in [8.0, -8.0, 2.0, -2.0, 5.0, -5.0] {
            let mut sk = Sketch::new();
            let mut arc = |c: DVec2, degrees: [f64; 2]| {
                let ends = degrees.map(|d: f64| c + DVec2::from_angle(d.to_radians()) * 20.0 * MM);
                let (c, from, to) = (sk.add_point(c), sk.add_point(ends[0]), sk.add_point(ends[1]));
                (sk.add_arc_between(c, from, to).unwrap(), c, to)
            };
            let (a, centre, a_end) = arc(at((0.0, 0.0)), [first, 180.0]);
            let (b, _, b_end) = arc(at((-40.0, 0.0)), [last, 0.0]);
            sk.add_constraint(ConstraintKind::Coincident { a: a_end, b: b_end }).unwrap();
            if pinned {
                sk.add_constraint(ConstraintKind::Fix { entity: centre }).unwrap();
            }
            let made = sk.offset(&[a, b], made_at * MM).unwrap();
            let dim = distance_of(&sk, &made);
            for d in [made_at.abs(), 4.8, 8.0, 12.8, 1.2, made_at.abs()] {
                let solved = retype(&mut sk, dim, d);
                let arcs: Vec<[f64; 3]> = [a, b].iter().chain(&made.created).filter_map(|id| match sk.curve(*id) {
                    Some(Curve2::Arc { radius, start_angle, end_angle, .. }) => Some([radius / MM, start_angle.to_degrees(), end_angle.to_degrees()]),
                    _ => None,
                }).collect();
                let kept = arcs.iter().zip([[first, 180.0], [last, 0.0], [first, 180.0], [last, 0.0]]).all(|(a, k)| (a[1] - k[0]).abs() < 1e-3 && (a[2] - k[1]).abs() < 1e-3);
                let apart = arcs.len() == 4 && ((arcs[0][0] - arcs[2][0]).abs() - d).abs() < 1e-4 && ((arcs[1][0] - arcs[3][0]).abs() - d).abs() < 1e-4;
                if !solved || !kept || !apart {
                    wrong.push(format!("pinned {pinned}, {first}/{last}, made at {made_at}, {d}: {solved} {arcs:.4?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong\n{}", wrong.len(), wrong.join("\n"));
}

/// Live hm1228-sk-ofschain: at a new distance the copy's line stays and the free original goes along whole; back to the first
/// distance everything is where it was.
#[test]
fn a_free_chain_moves_whole_at_a_new_distance_as_in_live() {
    let mut sk = Sketch::new();
    let joints = [(-89.769, -29.877), (-49.841, -29.877), (-39.928, -19.964), (-39.928, 10.051)];
    let ids = chain(&mut sk, &joints, &[Draw::Line, Draw::Arc { centre: (-49.841, -19.964), clockwise: false }, Draw::Line]);
    let made = sk.offset(&ids, -5.0 * MM).unwrap();
    let dim = distance_of(&sk, &made);
    for (d, up, copy) in [(-2.0, -7.0, 7.913), (12.0, 7.0, 21.913), (1.0, -4.0, 10.913), (5.0, 0.0, 14.913)] {
        assert!(retype(&mut sk, dim, d), "{d}");
        for (id, ends) in ids.iter().zip(joints.windows(2)) {
            for (is, want) in [sk.curve(*id).unwrap().start_point(), sk.curve(*id).unwrap().end_point()].iter().zip(ends) {
                assert!(is.distance(at((want.0, want.1 + up))) < 1e-4 * MM, "{d}: {is} for {want:?}");
            }
        }
        let radius = copies(&sk, &ids).iter().find_map(|c| if let Curve2::Arc { radius, .. } = c { Some(radius / MM) } else { None }).unwrap();
        assert!((radius - copy).abs() < 1e-4, "{d}: {radius}");
        assert!(ends_at(&sk, &ids, (-89.769, -34.877)), "{d}: {:?}", copies(&sk, &ids));
    }
}

/// Live hm1228-sk-ofsagainst s53, s70 and s85: the arc picked first, the line's copy stays and the inner of the arc and its
/// copy keeps its radius.
#[test]
fn a_chain_offset_by_its_arc_keeps_its_lines_copy_as_in_live() {
    let mut sk = Sketch::new();
    let p = [(-44.8845, 20.2393), (-79.8559, 20.2393), (-44.8845, 35.387), (-29.7394, 35.1091)].map(|q| sk.add_point(at(q)));
    let line = sk.add_line_between(p[0], p[1]).unwrap();
    let arc = sk.add_arc_between(p[2], p[0], p[3]).unwrap();
    sk.add_constraint(ConstraintKind::Horizontal { a: line, b: None }).unwrap();
    sk.add_constraint(ConstraintKind::Tangent { a: arc, b: line }).unwrap();
    let below = |d: f64| {
        let mut sk = sk.clone();
        let made = sk.offset(&[arc, line], d * MM).unwrap();
        ends_at(&sk, &[arc, line], (-79.8559, 15.2393)).then_some((sk, made))
    };
    let (mut sk, made) = below(5.0).or_else(|| below(-5.0)).unwrap();
    let dim = distance_of(&sk, &made);
    let radius = |c: &Curve2| if let Curve2::Arc { radius, .. } = c { Some(radius / MM) } else { None };
    for (d, joint, centre, own, copy) in [(3.0, 18.2393, 33.387, 15.1477, 18.1477), (-3.0, 12.2393, 27.387, 15.1477, 12.1477), (3.0, 18.2393, 27.387, 9.1477, 12.1477)] {
        assert!(retype(&mut sk, dim, d), "{d}");
        for (q, want) in [(p[0], (-44.8845, joint)), (p[1], (-79.8559, joint)), (p[2], (-44.8845, centre))] {
            assert!(sk.point(q).unwrap().distance(at(want)) < 1e-3 * MM, "{d}: {} for {want:?}", sk.point(q).unwrap() / MM);
        }
        let of_copy = copies(&sk, &[arc, line]).iter().find_map(radius).unwrap();
        let of_own = radius(&sk.curve(arc).unwrap()).unwrap();
        assert!((of_own - own).abs() < 1e-3 && (of_copy - copy).abs() < 1e-3, "{d}: {of_own}, {of_copy}");
        assert!(ends_at(&sk, &[arc, line], (-79.8559, 15.2393)) && ends_at(&sk, &[arc, line], (-44.8845, 15.2393)), "{d}: {:?}", copies(&sk, &[arc, line]));
    }
}

/// Live hm1228-sk-ofsdragsrc s63 and s73: a free original's loose end dragged, its arc keeps its radius and the joint
/// slides; the copies' loose ends don't follow. The same whichever way the curves were drawn.
#[test]
fn an_original_dragged_by_a_loose_end_keeps_its_arcs_radius_as_in_live() {
    let (line_end, joint, centre, arc_end) = ((-79.8559, 18.2393), (-44.8845, 18.2393), (-44.8845, 33.387), (-29.7394, 33.1091));
    // The place dragged to, then the joint, the arc's centre and end; the copy's loose line end and arc end.
    let by_line = ((-83.9864, 30.1525), (-40.1328, 30.1525), (-40.1328, 45.3001), (-30.3055, 33.773), (-79.8559, 27.1525), (-26.7399, 33.054));
    let by_arc = ((-21.7538, 42.2686), (-34.0245, 18.2393), (-34.0245, 33.387), (-21.7538, 42.2686), (-79.8559, 15.2393), (-15.8958, 32.5584));
    for back in [false, true] {
        for (n, (to, joint_to, centre_to, arc_to, line_copy, arc_copy)) in [by_line, by_arc].into_iter().enumerate() {
            let mut sk = Sketch::new();
            let p = [line_end, joint, centre, arc_end].map(|q| sk.add_point(at(q)));
            let line = if back { sk.add_line_between(p[1], p[0]) } else { sk.add_line_between(p[0], p[1]) }.unwrap();
            let arc = sk.add_arc_between(p[2], p[1], p[3]).unwrap();
            sk.add_constraint(ConstraintKind::Horizontal { a: line, b: None }).unwrap();
            sk.add_constraint(ConstraintKind::Tangent { a: line, b: arc }).unwrap();
            let ids = if back { [arc, line] } else { [line, arc] };
            let outside = |sk: &Sketch| copies(sk, &ids).iter().any(|c| matches!(c, Curve2::Arc { radius, .. } if *radius > 18.0 * MM));
            let mut other = sk.clone();
            sk.offset(&ids, 3.0 * MM).unwrap();
            if !outside(&sk) {
                other.offset(&ids, -3.0 * MM).unwrap();
                sk = other;
            }
            assert!(outside(&sk));
            let start = sk.clone();
            let dragged = p[if n == 0 { 0 } else { 3 }];
            let near = |q: DVec2, want: (f64, f64), what: &str| assert!(q.distance(at(want)) < 2e-3 * MM, "{back} {n}: {what} at {} for {want:?}", q / MM);
            for part in [0.3, 0.7, 1.0] {
                sk = start.clone();
                let from = start.point(dragged).unwrap();
                let report = sk.drag(&[(DragHandle::Point(dragged), from + (at(to) - from) * part)]);
                assert!(report.is_solved() && report.drag_solved);
            }
            for (q, want, what) in [(p[1], joint_to, "joint"), (p[2], centre_to, "centre"), (p[3], arc_to, "the arc's end")] {
                near(sk.point(q).unwrap(), want, what);
            }
            assert!(ends_at(&sk, &ids, line_copy) && ends_at(&sk, &ids, arc_copy), "{back} {n}: {:?}", copies(&sk, &ids));
        }
    }
}

/// Live hm1228-sk-ofssjoin and ofssjoinneg: of each arc and its copy the inner one keeps its radius, the second arc its centre,
/// and the first goes along the line through both.
#[test]
fn a_free_s_of_arcs_moves_as_in_live() {
    let out = [(8.0, [63.1394, 19.9361, 23.0907, 27.9361, 15.0907]), (4.8, [59.9394, 19.9361, 19.8907, 24.7361, 15.0907]), (12.8, [67.9394, 19.9361, 27.8907, 32.7361, 15.0907])];
    let across = [(-8.0, [47.1394, 19.9361, 7.0907, 11.9361, 15.0907]), (-4.8, [43.9394, 16.7361, 7.0907, 11.9361, 11.8907]), (-12.8, [51.9394, 24.7361, 7.0907, 11.9361, 19.8907])];
    for [a, b, c] in [out, across] {
        let mut sk = Sketch::new();
        let mut arc = |x: f64, r: f64, [from, to]: [f64; 2]| {
            let c = at((x, 40.0656));
            let on = |d: f64| c + DVec2::from_angle(d.to_radians()) * r * MM;
            let points = [c, on(from), on(to)].map(|p| sk.add_point(p));
            (sk.add_arc_between(points[0], points[1], points[2]).unwrap(), points[2])
        };
        let (p, p_end) = arc(60.1394, 19.9361, [90.0, 180.0]);
        let (q, q_end) = arc(20.1126, 20.0907, [-90.0, 0.0]);
        sk.add_constraint(ConstraintKind::Coincident { a: p_end, b: q_end }).unwrap();
        sk.add_constraint(ConstraintKind::Tangent { a: p, b: q }).unwrap();
        let made = sk.offset(&[p, q], -5.0 * MM).unwrap();
        let dim = distance_of(&sk, &made);
        let made: Vec<EntityId> = made.created.iter().copied().filter(|id| sk.curve(*id).is_some()).collect();
        for (d, want) in [a, b, c, a] {
            assert!(retype(&mut sk, dim, d), "{d}");
            let of = |id: EntityId| match sk.curve(id) {
                Some(Curve2::Arc { center, radius, start_angle, end_angle }) => (center / MM, radius / MM, start_angle.to_degrees(), end_angle.to_degrees()),
                other => panic!("{d}: {other:?}"),
            };
            let arcs = [of(p), of(q), of(made[0]), of(made[1])];
            let is = [arcs[0].0.x, arcs[0].1, arcs[1].1, arcs[2].1, arcs[3].1];
            assert!(is.iter().zip(want).all(|(p, q)| (p - q).abs() < 2e-4), "{d}: {is:.4?} for {want:?}");
            for (k, (centre, _, from, to)) in arcs.iter().enumerate() {
                let (x, ends) = if k % 2 == 0 { (want[0], [90.0, 180.0]) } else { (20.1126, [-90.0, 0.0]) };
                assert!(centre.distance(DVec2::new(x, 40.0656)) < 2e-4, "{d}: {centre}");
                assert!((from - ends[0]).abs() < 1e-5 && (to - ends[1]).abs() < 1e-5, "{d}: {from} {to}");
            }
        }
    }
}

/// Live (hm1228-sk-ofsnotchroom): the same notch made at 3 outside, where its walls have room, has eight copies at 8 too.
#[test]
fn a_notch_made_with_room_folds_past_it_as_in_live() {
    let mut sk = Sketch::new();
    let joints = [(20.135, 20.138), (80.098, 20.138), (80.098, 60.010), (54.135, 60.010), (54.135, 40.074), (46.098, 40.074), (46.098, 60.010), (20.135, 60.010)];
    let p: Vec<EntityId> = joints.iter().map(|q| sk.add_point(at(*q))).collect();
    let ids: Vec<EntityId> = (0..8).map(|k| sk.add_line_between(p[k], p[(k + 1) % 8]).unwrap()).collect();
    let made = sk.offset(&ids, -3.0 * MM).unwrap();
    let dim = distance_of(&sk, &made);
    let sources = |d: f64| [(20.135 + d, 20.138 + d), (80.098, 20.138 + d), (80.098, 60.010 - d), (54.135 + d, 60.010 - d), (54.135 + d, 40.074 - d), (46.098, 40.074 - d), (46.098, 60.010 - d), (20.135 + d, 60.010 - d)];
    let copy = |d: f64| [(17.135, 17.138), (83.098 + d, 17.138), (83.098 + d, 63.010), (51.135, 63.010), (51.135, 43.074), (49.098 + d, 43.074), (49.098 + d, 63.010), (17.135, 63.010)];
    for d in [3.0, 8.0, 3.0] {
        assert!(retype(&mut sk, dim, d), "{d}");
        assert_eq!(copies(&sk, &ids).len(), 8, "{d}");
        for (q, want) in p.iter().zip(sources(d - 3.0)) {
            let q = sk.point(*q).unwrap() / MM;
            assert!(q.distance(DVec2::new(want.0, want.1)) < 2e-3, "{d}: {q} for {want:?}");
        }
        for q in copy(d - 3.0) {
            assert!(ends_at(&sk, &ids, q), "{d}: no corner at {q:?}: {:?}", copies(&sk, &ids));
        }
    }
}

/// Live (hm1228-sk-ofsstepdragin, rectthin): an outline made at a distance that leaves nothing inside gets one copy, of the
/// first line picked, cut where the last one's would be; set to the other side, it is all there is.
#[test]
fn an_outline_with_nothing_left_inside_gets_one_copy_as_in_live() {
    let step = vec![(20.135, 20.138), (80.098, 20.138), (80.098, 40.0), (52.0, 40.0), (52.0, 43.0), (20.135, 43.0)];
    let thin = vec![(20.135, 20.138), (80.098, 20.138), (80.098, 30.029), (20.135, 30.029)];
    for (joints, d, from, to) in [(step, 12.8, (32.935, 32.938), (80.098, 32.938)), (thin, 8.0, (28.135, 28.138), (80.098, 28.138))] {
        let mut sk = Sketch::new();
        let n = joints.len();
        let p: Vec<EntityId> = joints.iter().map(|q| sk.add_point(at(*q))).collect();
        let ids: Vec<EntityId> = (0..n).map(|k| sk.add_line_between(p[k], p[(k + 1) % n]).unwrap()).collect();
        let made = sk.offset(&ids, d * MM).unwrap();
        let dim = distance_of(&sk, &made);
        assert_eq!(copies(&sk, &ids).len(), 1, "{d}");
        assert!(ends_at(&sk, &ids, from) && ends_at(&sk, &ids, to), "{d}: {:?}", copies(&sk, &ids));
        for typed in [-4.8, d] {
            assert!(retype(&mut sk, dim, typed), "{typed}");
            let all = copies(&sk, &ids);
            assert_eq!(all.len(), 1, "{typed}: {all:?}");
            let level = 20.138 + typed;
            assert!(sk.entities().filter_map(|e| sk.point(e.id)).any(|q| (q.y / MM - level).abs() < 2e-3), "{typed}: {all:?}");
            assert!(p.iter().zip(&joints).all(|(q, want)| sk.point(*q).unwrap().distance(at(*want)) < 1e-9), "{typed}: an original moved");
        }
    }
}

/// Live's takes hm1228-sk-rectthin, rectthinrev and rectthintop: the first line picked, cut at its own start.
#[test]
fn an_outline_with_nothing_left_inside_copies_the_first_pick_from_its_start() {
    let joints = [(20.135, 20.138), (80.098, 20.138), (80.098, 30.029), (20.135, 30.029)];
    let (bottom, top) = ([(28.135, 28.138), (80.098, 28.138)], [(72.098, 22.029), (20.135, 22.029)]);
    for (order, ends) in [([0, 1, 2, 3], bottom), ([0, 3, 2, 1], bottom), ([2, 3, 0, 1], top), ([2, 1, 0, 3], top)] {
        let mut sk = Sketch::new();
        let p: Vec<EntityId> = joints.iter().map(|q| sk.add_point(at(*q))).collect();
        let ids: Vec<EntityId> = (0..4).map(|k| sk.add_line_between(p[k], p[(k + 1) % 4]).unwrap()).collect();
        let picks = order.map(|k| ids[k]);
        let inside = [8.0, -8.0].into_iter().find_map(|d| {
            let mut sk = sk.clone();
            sk.offset(&picks, d * MM).unwrap();
            (copies(&sk, &ids).len() == 1).then_some(sk)
        });
        let sk = inside.unwrap_or_else(|| panic!("{order:?}: no single copy"));
        assert!(ends.iter().all(|q| ends_at(&sk, &ids, *q)), "{order:?}: {:?}", copies(&sk, &ids));
    }
}

/// Live's drawn rounded rectangle, free but for one tangent a corner: its curves and its left, right, bottom and top.
fn drawn_rounded_rectangle(sk: &mut Sketch) -> (Vec<EntityId>, [f64; 4]) {
    let ([left, right, bottom, top], [tl, tr, br, bl]) = ([20.135, 80.0979, 20.1295, 60.0017], [5.8727, 6.0292, 5.8746, 5.8727]);
    let joints = [(left + bl, bottom), (right - br, bottom), (right, bottom + br), (right, top - tr), (right - tr, top), (left + tl, top), (left, top - tl), (left, bottom + bl)];
    let centers = [(right - br, bottom + br), (right - tr, top - tr), (left + tl, top - tl), (left + bl, bottom + bl)];
    let p: Vec<EntityId> = joints.iter().map(|q| sk.add_point(at(*q))).collect();
    let ids: Vec<EntityId> = (0..4)
        .flat_map(|k| {
            let c = sk.add_point(at(centers[k]));
            [sk.add_line_between(p[2 * k], p[2 * k + 1]).unwrap(), sk.add_arc_between(c, p[2 * k + 1], p[(2 * k + 2) % 8]).unwrap()]
        })
        .collect();
    for (line, arc) in [(0, 1), (2, 3), (4, 5), (6, 7)] {
        sk.add_constraint(ConstraintKind::Tangent { a: ids[line], b: ids[arc] }).unwrap();
    }
    (ids, [left, right, bottom, top])
}

/// Live (hm1228-sk-rndbox t2): the same rectangle, free but for one tangent a corner, made at 5 with all its copies: 8 typed
/// after that drops none, the original's corners grow to it and its sides go out.
#[test]
fn a_rounded_rectangle_made_with_room_keeps_its_corners_past_their_radius() {
    let mut sk = Sketch::new();
    let (ids, [left, right, bottom, top]) = drawn_rounded_rectangle(&mut sk);
    let made = sk.offset(&ids, 5.0 * MM).unwrap();
    let dim = distance_of(&sk, &made);
    let radius = |c: &Curve2| if let Curve2::Arc { radius, .. } = c { Some(radius / MM) } else { None };
    let radii = |curves: &[Curve2]| curves.iter().filter_map(radius).collect::<Vec<f64>>();
    let sources = |sk: &Sketch| ids.iter().map(|id| sk.curve(*id).unwrap()).collect::<Vec<Curve2>>();
    let before: Vec<(EntityId, Curve2)> = ids.iter().map(|id| (*id, sk.curve(*id).unwrap())).collect();
    for (d, moves) in [(5.0, false), (8.0, true)] {
        assert!(retype(&mut sk, dim, d), "{d}");
        assert_eq!(moved(&sk, &before) > MM, moves, "{d}: the original");
        let (source, copy) = (radii(&sources(&sk)), radii(&copies(&sk, &ids)));
        assert_eq!((source.len(), copy.len(), copies(&sk, &ids).len()), (4, 4, 8), "{d}");
        assert!(source.iter().zip(&copy).all(|(s, c)| (s - c - d).abs() < 1e-6 && *c > 0.0), "{d}: {source:?} {copy:?}");
    }
    let now = sources(&sk);
    let sides = [left - now[6].start_point().x / MM, now[2].start_point().x / MM - right, bottom - now[0].start_point().y / MM, now[4].start_point().y / MM - top];
    assert!(sides.iter().all(|by| *by > 1.0 && *by < 3.0 + 1e-6), "the sides go out: {sides:?}");
}

/// Live (hm1228-sk-ofsrndfresh): the same rectangle made at 8.1, past its corners, then set to 4.8, 12.8 and 8: four copies
/// meet sharp at every distance, below the corners' radius too, and nothing of the original moves.
#[test]
fn a_rounded_rectangle_made_past_its_radius_stays_as_in_live() {
    let mut sk = Sketch::new();
    let (ids, [left, right, bottom, top]) = drawn_rounded_rectangle(&mut sk);
    let before: Vec<(EntityId, Curve2)> = ids.iter().map(|id| (*id, sk.curve(*id).unwrap())).collect();
    let picks: Vec<EntityId> = [0, 4, 3, 2, 1, 7, 6, 5].iter().map(|k| ids[*k]).collect();
    let made = sk.offset(&picks, 8.1 * MM).unwrap();
    let dim = distance_of(&sk, &made);
    for d in [8.1, 4.8, 12.8, 8.0] {
        assert!(retype(&mut sk, dim, d), "{d}");
        assert!(moved(&sk, &before) < 1e-9, "{d}: the original moved {}", moved(&sk, &before));
        assert_eq!(copies(&sk, &ids).len(), 4, "{d}");
        for q in [(left + d, bottom + d), (right - d, bottom + d), (right - d, top - d), (left + d, top - d)] {
            assert!(ends_at(&sk, &ids, q), "{d}: no corner at {q:?}: {:?}", copies(&sk, &ids));
        }
    }
}

/// How far `copies` are from being `d` away from the curve each belongs to, or from a joint (a rounded corner).
fn off_by(copies: &[Curve2], sources: &[Curve2], d: f64) -> f64 {
    let ends = sources.iter().flat_map(|s| [s.start_point(), s.end_point()]);
    let circle = |c: DVec2, r: f64, p: DVec2| (p.distance(c) - r).abs();
    let ways: Vec<Box<dyn Fn(DVec2) -> f64>> = sources
        .iter()
        .map(|s| -> Box<dyn Fn(DVec2) -> f64> {
            match *s {
                Curve2::Line { a, b } => Box::new(move |p| (p - a).perp_dot((b - a).normalize()).abs()),
                Curve2::Arc { center, radius, .. } => Box::new(move |p| circle(center, radius, p)),
                _ => unreachable!("lines and arcs only"),
            }
        })
        .chain(ends.map(|e| -> Box<dyn Fn(DVec2) -> f64> { Box::new(move |p| p.distance(e)) }))
        .collect();
    let far = |c: &Curve2| ways.iter().map(|w| samples(c, 20).into_iter().map(|p| (w(p) - d).abs()).fold(0.0, f64::max)).fold(f64::INFINITY, f64::min);
    copies.iter().map(far).fold(0.0, f64::max)
}

/// How far the ends of the same copies lie apart.
fn ends_apart(a: &[Curve2], b: &[Curve2]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a.start_point().distance(b.start_point()).max(a.end_point().distance(b.end_point()))).fold(0.0, f64::max)
}

fn beside(copies: &[Curve2], whole: &[Curve2]) -> f64 {
    copies.iter().flat_map(|c| samples(c, 40)).map(|p| whole.iter().map(|c| c.closest(p).2).fold(f64::INFINITY, f64::min)).fold(0.0, f64::max)
}

/// As `beside`, but a trimmed end that is free may run past the whole copy's end, `d` from the curve it belongs to run on.
fn beside_or_past(copies: &[Curve2], whole: &[Curve2], sources: &[Curve2], d: f64) -> f64 {
    let from = |s: &Curve2, p: DVec2| match *s {
        Curve2::Line { a, b } => (p - a).perp_dot((b - a).normalize()).abs(),
        Curve2::Arc { center, radius, .. } => (p.distance(center) - radius).abs(),
        _ => s.closest(p).2,
    };
    let off = |p: DVec2| whole.iter().map(|c| c.closest(p).2).chain(sources.iter().map(|s| (from(s, p) - d).abs())).fold(f64::INFINITY, f64::min);
    copies.iter().flat_map(|c| samples(c, 40)).map(off).fold(0.0, f64::max)
}

/// The arcs round the original's corners among `copies`: they come and go with the distance.
fn corners(copies: &[Curve2], sources: &[Curve2], d: f64) -> usize {
    let joints: Vec<DVec2> = sources.iter().flat_map(|s| [s.start_point(), s.end_point()]).collect();
    copies.iter().filter(|c| matches!(c, Curve2::Arc { center, radius, .. } if (radius - d).abs() < 1e-8 && joints.iter().any(|j| j.distance(*center) < 1e-8))).count()
}

#[derive(Clone, Copy, Debug)]
enum Cut {
    Split(f64),
    /// Split there, and the new piece deleted.
    SplitAway(f64),
    SplitMiddle,
    TrimEnd,
    TrimMiddle,
    Fillet,
    Chamfer,
}

/// Cuts `copy`; the curves that aren't pieces of a copy (cutters, the fillet's arc), or none when it can't be cut so.
fn cut(sk: &mut Sketch, copy: EntityId, how: Cut) -> Option<Vec<EntityId>> {
    let c = sk.curve(copy)?;
    let (a, b) = c.domain();
    let on = |t: f64| c.point(a + (b - a) * t);
    let across = |sk: &mut Sketch, t: f64| {
        let along = (on(t + 1e-3) - on(t - 1e-3)).normalize();
        sk.add_line(on(t) - along.perp() * 1.2 * MM, on(t) + along.perp() * 1.4 * MM)
    };
    match how {
        Cut::Split(t) => sk.split(copy, on(t)).map(|_| Vec::new()).ok(),
        Cut::SplitAway(t) => {
            let made = sk.split(copy, on(t)).ok()?.created;
            let new = made.into_iter().find(|e| sk.curve(*e).is_some())?;
            sk.remove_entities(&[new]);
            Some(Vec::new())
        }
        // A click by a line's middle also ties the new point halfway between the line's ends (live hm1228-sk-ofssplitfree).
        Cut::SplitMiddle => {
            let (a, b) = sk.endpoints(copy).filter(|_| matches!(c, Curve2::Line { .. }))?;
            let point = *sk.split(copy, on(0.5)).ok()?.created.first()?;
            sk.add_constraint(ConstraintKind::MidpointOf { point, a, b }).ok()?;
            Some(Vec::new())
        }
        Cut::TrimEnd => {
            let by = across(sk, 0.7);
            sk.trim(copy, on(0.85)).unwrap();
            Some(vec![by])
        }
        Cut::TrimMiddle => {
            let by = vec![across(sk, 0.3), across(sk, 0.6)];
            sk.trim(copy, on(0.45)).unwrap();
            Some(by)
        }
        Cut::Fillet | Cut::Chamfer => {
            let had: Vec<EntityId> = sk.entities().map(|e| e.id).collect();
            let corner = sk.endpoints(copy)?.1;
            if matches!(how, Cut::Fillet) {
                sk.fillet_corner(corner, 1.0 * MM).ok()?;
            } else {
                sk.chamfer_corner(corner, 1.0 * MM, 1.0 * MM).ok()?;
            }
            Some(sk.entities().filter(|e| !had.contains(&e.id) && sk.curve(e.id).is_some()).map(|e| e.id).collect())
        }
    }
}

/// Nothing is left of a piece there: the spline's copy crosses the line's before the cut, or the cut lies on the arc's copy past the corner.
/// Refused, and the sketch stays as it is.
const FOLDS: [(&str, f64, f64, std::ops::Range<usize>); 2] = [("line, spline at 150", 1.0, 3.9, 0..2), ("spline, arc", -1.0, 3.9, 1..2)];

/// A copy cut by Split, Trim, Fillet or Chamfer takes a new distance whole, every piece of it, and the original stays (qa 12-30: the
/// piece at the corner shrank to nothing, Ok). `as_edited`: typed in the sketch, else through a variable.
fn cut_copies_follow(cuts: &[Cut], as_edited: bool) {
    let lines: fn(&mut Sketch) -> Vec<EntityId> = |sk| chain(sk, &[(-40.0, 0.0), (0.0, 0.0), (20.0, 30.0)], &[Draw::Line, Draw::Line]);
    let closed: fn(&mut Sketch) -> Vec<EntityId> = |sk| chain(sk, &[(0.0, 0.0), (60.0, 0.0), (50.0, 40.0), (0.0, 0.0)], &[Draw::Line, Draw::Line, Draw::Line]);
    let arcs: fn(&mut Sketch) -> Vec<EntityId> =
        |sk| chain(sk, &[(-40.0, 0.0), (0.0, 0.0), (40.0, 0.0)], &[Draw::Arc { centre: (-20.0, -30.0), clockwise: true }, Draw::Arc { centre: (20.0, -35.0), clockwise: true }]);
    let line_arc: fn(&mut Sketch) -> Vec<EntityId> = |sk| chain(sk, &[(-40.0, 0.0), (0.0, 0.0), (30.0, 10.0)], &[Draw::Line, Draw::Arc { centre: (15.0, -5.0), clockwise: true }]);
    // (qa's, 12-30.)
    let line_spline: fn(&mut Sketch) -> Vec<EntityId> = |sk| chain(sk, &[(-40.0, 0.0), (0.0, 0.0), (22.0, 39.0)], &[Draw::Line, Draw::Spline(vec![(7.5, 13.0), (8.0, 30.0)])]);
    let mine = [("line, spline of qa's", line_spline), ("lines", lines), ("triangle", closed), ("line arc line", line_arc_line as _), ("arcs", arcs), ("line, arc", line_arc)];
    let mut bad = Vec::new();
    let mut tried = 0;
    for (name, draw) in SHAPES.iter().map(|s| (s.0, s.1)).chain(mine) {
        for (which, how, side) in (0..3).flat_map(|w| cuts.iter().flat_map(move |c| [(w, *c, 1.0), (w, *c, -1.0)])) {
            let mut sk = Sketch::new();
            let mut ids = draw(&mut sk);
            let before: Vec<(EntityId, Curve2)> = ids.iter().map(|id| (*id, sk.curve(*id).unwrap())).collect();
            let sources: Vec<Curve2> = before.iter().map(|b| b.1.clone()).collect();
            let straight = sources.iter().all(|s| matches!(s, Curve2::Line { .. } | Curve2::Arc { .. }));
            let Ok(made) = sk.offset(&ids, side * 3.0 * MM) else { continue };
            let dim = distance_of(&sk, &made);
            let mut whole = sk.clone();
            let copy: Vec<EntityId> = sk.entities().filter(|e| !ids.contains(&e.id) && e.handle_of.is_none() && sk.curve(e.id).is_some()).map(|e| e.id).collect();
            let Some(&copy) = copy.get(which) else { continue };
            let originals = ids.clone();
            let Some(others) = cut(&mut sk, copy, how) else { continue };
            tried += 1;
            ids.extend(&others);
            let was = copies(&sk, &ids);
            let pieces = was.len() - corners(&was, &sources, 3.0 * MM);
            let still = sk.solve().is_solved();
            let went = moved(&sk, &before).max(beside(&copies(&sk, &ids), &was));
            if !still || went > 1e-7 {
                bad.push(format!("{name}, copy {which} {how:?}, {side}: the cut alone: solved {still}, moved {went:.1e}"));
            }
            // From here on: Split's own solve leaves a chain up to 0.022 um away, within a spline's fit.
            let before: Vec<(EntityId, Curve2)> = before.iter().map(|b| (b.0, sk.curve(b.0).unwrap())).collect();
            for to in [3.3, 3.9, 2.0, 3.0] {
                let solved = if as_edited {
                    retype(&mut sk, dim, to)
                } else {
                    sk.set_dimension_value(dim, to * MM).unwrap();
                    sk.solve_with(&noshape_sketch::SolveOptions { constructive: true, ..sk.dimension_edit_options(dim) }).is_solved()
                };
                retype(&mut whole, dim, to);
                if !solved && FOLDS.iter().any(|f| (f.0, f.1, f.2) == (name, side, to) && f.3.contains(&which)) && moved(&sk, &before) < 1e-8 {
                    continue;
                }
                let now = copies(&sk, &ids);
                let sources: Vec<Curve2> = originals.iter().map(|id| sk.curve(*id).unwrap()).collect();
                let off = if straight { off_by(&now, &sources, to * MM) } else { beside_or_past(&now, &copies(&whole, &originals), &sources, to * MM) };
                let short = now.iter().map(|c| samples(c, 20).windows(2).map(|w| w[0].distance(w[1])).sum::<f64>()).fold(f64::INFINITY, f64::min);
                let went = moved(&sk, &before);
                let left = now.len() - corners(&now, &sources, to * MM);
                let back = if to == 3.0 { ends_apart(&now, &was) } else { 0.0 };
                // At a smooth joint the solver leaves an end up to 0.22 um along; it doesn't add up over repeated edits.
                if back > 5e-7 {
                    bad.push(format!("{name}, copy {which} {how:?}, {side}: back at 3 a copy's end is {back:.1e} from where it was"));
                }
                if !solved || off > 2e-7 || went > 1e-8 || short < 0.1 * MM || left != pieces {
                    bad.push(format!("{name}, copy {which} {how:?}, {side} x {to}: solved {solved}, {off:.1e} off, the original moved {went:.1e}, shortest {short:.1e}, {left} of {pieces} pieces"));
                }
            }
        }
    }
    assert!(tried > 10 && bad.is_empty(), "{tried} tried, {} wrong:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn a_split_copy_takes_a_new_distance_whole() {
    cut_copies_follow(&[Cut::Split(0.4), Cut::Split(0.8)], true);
}

#[test]
fn what_is_left_of_a_split_copy_takes_a_new_distance() {
    cut_copies_follow(&[Cut::SplitAway(0.4), Cut::SplitAway(0.8)], true);
}

/// A negative number puts every piece of a cut copy of lines and arcs on the other side, as it does a whole one (live).
#[test]
fn a_cut_copy_goes_to_the_other_side_for_a_negative_number() {
    let line: fn(&mut Sketch) -> Vec<EntityId> = |sk| chain(sk, &[(-40.0, 0.0), (0.0, 0.0)], &[Draw::Line]);
    let arc: fn(&mut Sketch) -> Vec<EntityId> = |sk| chain(sk, &[(-40.0, 0.0), (0.0, 0.0)], &[Draw::Arc { centre: (-20.0, -30.0), clockwise: true }]);
    let lines: fn(&mut Sketch) -> Vec<EntityId> = |sk| chain(sk, &[(-40.0, 0.0), (0.0, 0.0), (20.0, 30.0)], &[Draw::Line, Draw::Line]);
    let line_arc: fn(&mut Sketch) -> Vec<EntityId> = |sk| chain(sk, &[(-40.0, 0.0), (0.0, 0.0), (30.0, 10.0)], &[Draw::Line, Draw::Arc { centre: (15.0, -5.0), clockwise: true }]);
    let mut bad = Vec::new();
    for (name, draw) in [("line", line), ("arc", arc), ("lines", lines), ("line, arc", line_arc)] {
        for (how, side) in [Cut::Split(0.4), Cut::SplitAway(0.4), Cut::TrimEnd].into_iter().flat_map(|c| [(c, 1.0), (c, -1.0)]) {
            let mut sk = Sketch::new();
            let mut ids = draw(&mut sk);
            let before: Vec<(EntityId, Curve2)> = ids.iter().map(|id| (*id, sk.curve(*id).unwrap())).collect();
            let sources: Vec<Curve2> = before.iter().map(|b| b.1.clone()).collect();
            let made = sk.offset(&ids, side * 3.0 * MM).unwrap();
            let dim = distance_of(&sk, &made);
            let copy = sk.entities().filter(|e| !ids.contains(&e.id) && e.handle_of.is_none() && sk.curve(e.id).is_some()).map(|e| e.id).next().unwrap();
            ids.extend(cut(&mut sk, copy, how).unwrap());
            let was = copies(&sk, &ids);
            let pieces = was.len() - corners(&was, &sources, 3.0 * MM);
            for to in [-3.9, -2.0, 3.0] {
                let solved = retype(&mut sk, dim, to);
                let now = copies(&sk, &ids);
                let (off, went) = (off_by(&now, &sources, f64::abs(to) * MM), moved(&sk, &before));
                let left = now.len() - corners(&now, &sources, f64::abs(to) * MM);
                let near = was.iter().map(|w| samples(w, 2)[1]).flat_map(|m| now.iter().map(move |n| n.closest(m).2)).fold(f64::INFINITY, f64::min);
                let there = if to < 0.0 { near > (3.0 - to) * MM - 1e-6 } else { ends_apart(&now, &was) < 5e-7 };
                if !solved || off > 2e-7 || went > 1e-8 || !there || left != pieces {
                    bad.push(format!("{name}, copy {how:?}, {side} x {to}: solved {solved}, {off:.1e} off, the original moved {went:.1e}, {left} of {pieces} pieces, {:.3} mm from the first copy", near / MM));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} wrong:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn a_copy_split_at_its_middle_takes_a_new_distance_whole() {
    cut_copies_follow(&[Cut::SplitMiddle], true);
    cut_copies_follow(&[Cut::SplitMiddle], false);
}

#[test]
fn a_split_copy_takes_a_new_distance_from_a_variable() {
    cut_copies_follow(&[Cut::Split(0.4)], false);
}

#[test]
fn a_trimmed_copy_takes_a_new_distance_whole() {
    cut_copies_follow(&[Cut::TrimEnd, Cut::TrimMiddle], true);
}

#[test]
fn a_filleted_copy_takes_a_new_distance_whole() {
    cut_copies_follow(&[Cut::Fillet], true);
}

#[test]
fn a_chamfered_copy_takes_a_new_distance_whole() {
    cut_copies_follow(&[Cut::Chamfer], true);
}

/// Big jumps too: a filleted copy between a line and an arc, solved in one go or in steps.
#[test]
fn a_filleted_copy_takes_big_steps() {
    for side in [1.0, -1.0] {
        let mut sk = Sketch::new();
        let ids = chain(&mut sk, &[(-40.0, 0.0), (0.0, 0.0), (30.0, 10.0)], &[Draw::Line, Draw::Arc { centre: (15.0, -5.0), clockwise: true }]);
        let before: Vec<(EntityId, Curve2)> = ids.iter().map(|id| (*id, sk.curve(*id).unwrap())).collect();
        let made = sk.offset(&ids, side * 3.0 * MM).unwrap();
        let dim = distance_of(&sk, &made);
        let copy = sk.entities().filter(|e| !ids.contains(&e.id) && e.handle_of.is_none() && sk.curve(e.id).is_some()).map(|e| e.id).next().unwrap();
        cut(&mut sk, copy, Cut::Fillet).unwrap();
        for to in [8.0, 1.0, 3.0, 1.0, 8.0, 3.0] {
            assert!(retype(&mut sk, dim, to), "{side} x {to}");
            let went = moved(&sk, &before);
            assert!(went < 1e-8, "{side} x {to}: the original moved {went:.1e}");
        }
    }
}

/// A spline's copy, run on straight, meets the arc's at 3 and 3.3 mm and passes it by 0.04 mm at 3.9: an arc round the corner joins them
/// then, and goes at 3 again, the arc's copy cut or whole (v0.4.122 left them 0.008 mm out).
#[test]
fn a_cut_corner_opens_and_closes_with_the_distance() {
    let hows = ["trimmed", "split", "whole end, split spline"];
    for (how, held) in hows.iter().flat_map(|how| ["free", "sized", "spline fixed", "arc fixed", "both fixed", "live's"].map(|held| (*how, held))) {
        let mut sk = Sketch::new();
        // (Live's own shape: hm1230-sk-ofstrim39.)
        let live = held == "live's";
        let r = if live { 20.0667 } else { 20.0 };
        let ids = if live {
            let through = vec![(-29.948852956295013, 12.059688568115234), (-14.89787083119154, 10.09148359298706)];
            chain(&mut sk, &[(-49.97823387384415, 0.0), (0.0, 0.0), (r, r)], &[Draw::Spline(through), Draw::Arc { centre: (r, 0.0), clockwise: true }])
        } else {
            SHAPES.iter().find(|s| s.0 == "spline, arc").unwrap().1(&mut sk)
        };
        let (ends, fix) = (sk.curve(ids[0]).map(|c| c.start_point().distance(c.end_point())).unwrap(), |k: usize| ConstraintKind::Fix { entity: ids[k] });
        let holds = match held {
            "free" | "live's" => vec![],
            "sized" => {
                let (a, b) = sk.endpoints(ids[0]).unwrap();
                vec![ConstraintKind::Radius { curve: ids[1], value: r * MM }, ConstraintKind::Distance { a, b, value: ends, mode: noshape_sketch::DistanceMode::Minimum }]
            }
            "spline fixed" => vec![fix(0)],
            "arc fixed" => vec![fix(1)],
            _ => vec![fix(0), fix(1)],
        };
        for hold in holds {
            sk.add_constraint(hold).unwrap();
        }
        let before: Vec<(EntityId, Curve2)> = ids.iter().map(|id| (*id, sk.curve(*id).unwrap())).collect();
        let sources: Vec<Curve2> = before.iter().map(|b| b.1.clone()).collect();
        let dim = [3.0, -3.0]
            .into_iter()
            .find_map(|d| {
                let mut with = sk.clone();
                let made = with.offset(&ids, d * MM).unwrap();
                let inside = copies(&with, &ids).iter().any(|c| matches!(c, Curve2::Arc { radius, .. } if (radius - (r - 3.0) * MM).abs() < 1e-9));
                inside.then(|| (sk = with, distance_of(&sk, &made)).1)
            })
            .unwrap();
        let mut whole = sk.clone();
        let copy = |arc: bool| sk.entities().find(|e| !ids.contains(&e.id) && e.handle_of.is_none() && sk.curve(e.id).is_some_and(|c| matches!(c, Curve2::Arc { .. }) == arc)).unwrap().id;
        let (arc, spline) = (copy(true), copy(false));
        let round = |by: f64, deg: f64| (DVec2::new(r, 0.0) + (r - by) * DVec2::from_angle(f64::to_radians(deg))) * MM;
        let mut others = ids.clone();
        match how {
            "trimmed" => {
                others.push(sk.add_line(round(4.3, 153.0), round(1.7, 153.0)));
                sk.trim(arc, round(3.0, 168.0)).unwrap();
            }
            "split" => drop(sk.split(arc, round(3.0, 140.0)).unwrap()),
            _ => {
                let c = sk.curve(spline).unwrap();
                let (a, b) = c.domain();
                sk.split(spline, c.point((a + b) / 2.0)).unwrap();
            }
        }
        assert!(sk.solve().is_solved(), "{how}, {held}");
        let (was, free) = (copies(&sk, &others), sk.solve().dof);
        for (to, joins) in [(3.3, 0), (3.9, 1), (4.5, 1), (3.0, 0), (6.0, 1), (3.3, 0), (3.0, 0)] {
            assert!(retype(&mut sk, dim, to) && retype(&mut whole, dim, to), "{how}, {held} x {to}");
            let report = sk.solve();
            let spare = report.redundant.iter().filter_map(|c| sk.constraint(*c)).find(|c| c.kind.is_dimension());
            assert!(report.is_solved() && spare.is_none(), "{how}, {held} x {to}: over-defined by {spare:?}");
            assert!(joins == 1 || report.dof == free, "{how}, {held} x {to}: free {free:?}, now {:?}", report.dof);
            let now = copies(&sk, &others);
            let off = beside_or_past(&now, &copies(&whole, &ids), &sources, to * MM);
            let went = moved(&sk, &before);
            assert!(off < 1e-7 && went < 1e-9, "{how}, {held} x {to}: {off:.1e} off, the original moved {went:.1e}");
            assert_eq!((corners(&now, &sources, to * MM), now.len()), (joins, was.len() + joins), "{how}, {held} x {to}");
            if to == 3.0 {
                let back = ends_apart(&now, &was);
                assert!(back < 5e-7, "{how}, {held}: back at 3 a copy's end is {back:.1e} from where it was");
            }
        }
        for to in [21.0, 25.0] {
            let mut far = sk.clone();
            let solved = retype(&mut far, dim, to);
            assert!(!solved && moved(&far, &before) < 1e-9 && copies(&far, &others) == copies(&sk, &others), "{how}, {held} x {to}: solved {solved}");
        }
    }
}

/// The solve of a regeneration, without its own analysis, reports the freedom and states the edit's solve found.
fn still_analysed(sk: &Sketch, when: &str) {
    let mut sk = sk.clone();
    let edit = sk.solve();
    let regen = sk.solve_with(&SolveOptions { analyze: false, constructive: true, ..Default::default() });
    assert!(edit.dof.is_some() && regen.dof == edit.dof && regen.entity_states == edit.entity_states, "{when}: {:?} free, then {:?}, {} states", edit.dof, regen.dof, regen.entity_states.len());
}

/// A line's end level with an inner point of the trimmed copy's spline comes along; the copy keeps its shape (qa 12-30: a part of it
/// was left up to 1.5 mm off). One tied to a fixed point too can't go anywhere: refused, and everything stays.
#[test]
fn a_trimmed_copy_with_a_tied_inner_point_moves_whole() {
    for (later, fixed) in [(true, false), (false, false), (false, true), (true, true)] {
        let mut sk = Sketch::new();
        let r = 20.0667;
        let through = vec![(-29.948852956295013, 12.059688568115234), (-14.89787083119154, 10.09148359298706)];
        let ids = chain(&mut sk, &[(-49.97823387384415, 0.0), (0.0, 0.0), (r, r)], &[Draw::Spline(through), Draw::Arc { centre: (r, 0.0), clockwise: true }]);
        let sources: Vec<Curve2> = ids.iter().map(|id| sk.curve(*id).unwrap()).collect();
        let before: Vec<(EntityId, Curve2)> = ids.iter().copied().zip(sources.clone()).collect();
        let dim = [3.0, -3.0]
            .into_iter()
            .find_map(|d| {
                let mut with = sk.clone();
                let made = with.offset(&ids, d * MM).unwrap();
                let inside = copies(&with, &ids).iter().any(|c| matches!(c, Curve2::Arc { radius, .. } if (radius - (r - 3.0) * MM).abs() < 1e-9));
                inside.then(|| (sk = with, distance_of(&sk, &made)).1)
            })
            .unwrap();
        let mut whole = sk.clone();
        let copy = |arc: bool| sk.entities().find(|e| !ids.contains(&e.id) && e.handle_of.is_none() && sk.curve(e.id).is_some_and(|c| matches!(c, Curve2::Arc { .. }) == arc)).unwrap().id;
        let (arc, spline) = (copy(true), copy(false));
        let points = match &sk.entity(spline).unwrap().geometry {
            Geometry::BSpline { control, .. } => control.clone(),
            Geometry::FitSpline { points, .. } => points.clone(),
            _ => unreachable!(),
        };
        let inner = points[points.len() / 2];
        let line = sk.add_line(DVec2::new(6.06, 7.4) * MM, DVec2::new(3.74, 8.1) * MM);
        let start = sk.endpoints(line).unwrap().0;
        let tie = if fixed {
            let at = sk.add_point(sk.point(inner).unwrap());
            sk.add_constraint(ConstraintKind::Fix { entity: at }).unwrap();
            ConstraintKind::Coincident { a: at, b: inner }
        } else {
            ConstraintKind::Horizontal { a: start, b: Some(inner) }
        };
        if !later {
            sk.add_constraint(tie.clone()).unwrap();
            assert!(sk.solve().is_solved());
        }
        sk.trim(arc, DVec2::new(3.3715, 3.5345) * MM).unwrap();
        assert!(sk.solve().is_solved());
        if later {
            sk.add_constraint(tie).unwrap();
            assert!(sk.solve().is_solved());
        }
        let others: Vec<EntityId> = ids.iter().copied().chain([line]).collect();
        still_analysed(&sk, "tied");
        for to in [3.3, 3.9, 5.0, 3.0, 2.0, 3.0] {
            let had = sk.clone();
            let solved = retype(&mut sk, dim, to);
            assert_eq!(solved, !fixed || to == 3.0, "{later} {fixed} x {to}");
            if !solved {
                assert!(copies(&sk, &[]) == copies(&had, &[]), "{later} {fixed} x {to}: refused, but moved");
                sk = had;
                continue;
            }
            assert!(retype(&mut whole, dim, to) && sk.solve().is_solved());
            let off = beside_or_past(&copies(&sk, &others), &copies(&whole, &ids), &sources, to * MM);
            let level = (sk.point(start).unwrap() - sk.point(inner).unwrap()).y.abs();
            let untied = whole.curve(spline).unwrap();
            let bent = samples(&sk.curve(spline).unwrap(), 400).iter().map(|p| untied.closest(*p).2).fold(0.0, f64::max);
            let went = moved(&sk, &before);
            still_analysed(&sk, "typed");
            assert!(off.max(bent) < 1e-6 && went < 1e-9 && (fixed || level < 1e-9), "{later} {fixed} x {to}: {off:.1e} and {bent:.1e} off, the original moved {went:.1e}, the line {level:.1e}");
        }
    }
}

fn radii(sk: &Sketch, ids: [EntityId; 2]) -> [f64; 2] {
    ids.map(|id| match sk.curve(id).unwrap() {
        Curve2::Circle { radius, .. } | Curve2::Arc { radius, .. } => radius / MM,
        other => panic!("{other:?}"),
    })
}

/// live2 ofsarcheld2: a circle that is held can't be offset through its centre; the last good copy stays.
#[test]
fn a_held_circle_past_its_radius_is_refused() {
    type Held = fn(&mut Sketch, EntityId);
    let held: [(&str, Held); 3] = [
        ("fixed", |sk, c| {
            sk.add_constraint(ConstraintKind::Fix { entity: c }).unwrap();
        }),
        ("diameter", |sk, c| {
            sk.add_constraint(ConstraintKind::Diameter { curve: c, value: 30.29 * MM }).unwrap();
        }),
        ("radius", |sk, c| {
            sk.add_constraint(ConstraintKind::Radius { curve: c, value: 15.145 * MM }).unwrap();
        }),
    ];
    for (name, hold) in held {
        let mut sk = Sketch::new();
        let circle = sk.add_circle(DVec2::new(5.0, 3.0) * MM, 15.145 * MM);
        hold(&mut sk, circle);
        let made = sk.offset(&[circle], 5.0 * MM).unwrap();
        assert!(sk.solve().is_solved());
        let (copy, dim) = (made.created[0], made.constraints_added[0]);
        let outside = radii(&sk, [circle, copy])[1] > 15.145;
        let inward = if outside { -1.0 } else { 1.0 };
        for (d, wanted) in [(5.0, Some(10.145)), (15.0, Some(0.145)), (16.0, None), (30.0, None), (5.0, Some(10.145)), (-5.0, Some(20.145))] {
            let before = radii(&sk, [circle, copy]);
            assert_eq!(retype(&mut sk, dim, d * inward), wanted.is_some(), "{name} {d}");
            let now = radii(&sk, [circle, copy]);
            let right = [15.145, wanted.unwrap_or(before[1])];
            assert!(now.iter().zip(right).all(|(a, b)| (a - b).abs() < 1e-6), "{name} {d}: {now:?}, wanted {right:?}");
        }
    }
}

/// live2 ofsarcin: a free circle grows instead, also with a line's end on it.
#[test]
fn a_free_circle_past_its_radius_grows() {
    for tied in [false, true] {
        let mut sk = Sketch::new();
        let circle = sk.add_circle(DVec2::new(5.0, 3.0) * MM, 4.0 * MM);
        if tied {
            let line = sk.add_line(DVec2::new(9.0, 3.0) * MM, DVec2::new(20.0, 3.0) * MM);
            let Geometry::Line { start, .. } = sk.entity(line).unwrap().geometry else { panic!() };
            sk.add_constraint(ConstraintKind::Coincident { a: start, b: circle }).unwrap();
        }
        let made = sk.offset(&[circle], -3.0 * MM).unwrap();
        assert!(sk.solve().is_solved());
        let (copy, dim) = (made.created[0], made.constraints_added[0]);
        let inward = if radii(&sk, [circle, copy])[1] < 4.0 { 1.0 } else { -1.0 };
        for d in [3.9, 4.2, 8.5, 20.0, 3.0] {
            assert!(retype(&mut sk, dim, d * inward), "{tied} {d}");
            let [source, copy] = radii(&sk, [circle, copy]);
            assert!(copy > 0.0 && (source - copy - d).abs() < 1e-6, "{tied} {d}: {source} {copy}");
        }
    }
}

/// Live (hm1228-sk-ofsarcline, -ofsagainst): the DISTANCE is on the curve picked first, whichever way the chain runs.
#[test]
fn the_distance_is_on_the_curve_picked_first() {
    for line_first in [true, false] {
        let mut sk = Sketch::new();
        let ids = chain(&mut sk, &[(-79.8559, 20.2393), (-44.8845, 20.2393), (-29.7394, 35.1091)], &[Draw::Line, Draw::Arc { centre: (-44.8845, 35.387), clockwise: false }]);
        let picked = if line_first { [ids[0], ids[1]] } else { [ids[1], ids[0]] };
        let made = sk.offset(&picked, 3.0 * MM).unwrap();
        let on = |c: &ConstraintId| match sk.constraint(*c).unwrap().kind {
            ConstraintKind::Distance { a, .. } => Some(a),
            _ => None,
        };
        assert_eq!(made.constraints_added.iter().find_map(on), Some(picked[0]), "line first: {line_first}");
    }
}

/// Live (hm1228-sk-ofssplline, -ofsorigbez, -ofssplclosed, -ofsorigloop): a spline picked first has the DISTANCE, the line or
/// arc beside it is tied to it, and a new value moves both copies as one made there.
#[test]
fn the_distance_is_on_a_spline_picked_first() {
    for name in ["line, spline at 30", "Bezier, line", "spline and line round", "spline, arc"] {
        let draw = SHAPES.iter().find(|s| s.0 == name).unwrap().1;
        for side in [1.0, -1.0] {
            let mut sk = Sketch::new();
            let mut ids = draw(&mut sk);
            if !matches!(sk.kind(ids[0]), Some(EntityKind::BSpline | EntityKind::FitSpline)) {
                ids.reverse();
            }
            let made = sk.offset(&ids, side * 3.0 * MM).unwrap();
            let dim = distance_of(&sk, &made);
            assert!(matches!(sk.constraint(dim).unwrap().kind, ConstraintKind::Distance { a, .. } if a == ids[0]), "{name} {side}: on another curve");
            for to in [5.0, 2.0] {
                assert!(retype(&mut sk, dim, to), "{name} {side}: {to}");
                let off = off_a_new_one(&sk, &ids, side * to);
                assert!(off < 2e-7, "{name} {side}: {off:.1e} off at {to}");
            }
        }
    }
}

/// The value deleted or driven, nothing moves: the copies stay where they are and the originals too.
#[test]
fn a_spline_offsets_value_deleted_or_driven_moves_nothing() {
    for (name, draw) in SHAPES {
        for (reverse, drives, side) in [false, true].into_iter().flat_map(|r| [false, true].map(|d| (r, d))).flat_map(|(r, d)| [1.0, -1.0].map(|s| (r, d, s))) {
            let mut sk = Sketch::new();
            let mut ids = draw(&mut sk);
            if reverse {
                ids.reverse();
            }
            let made = sk.offset(&ids, side * 3.0 * MM).unwrap();
            let dim = distance_of(&sk, &made);
            let was: Vec<(EntityId, Curve2)> = sk.entities().filter_map(|e| sk.curve(e.id).map(|c| (e.id, c))).collect();
            if drives {
                sk.set_driving(dim, false).unwrap();
            } else {
                sk.remove_constraint(dim).unwrap();
            }
            assert!(sk.solve().is_solved(), "{name}, reversed {reverse}, driven {drives}, {side}");
            let off = moved(&sk, &was);
            assert!(off < 1e-6, "{name}, reversed {reverse}, driven {drives}, {side}: moved {off:.1e}");
        }
    }
}

/// How far a copy is from its source: a line's or an arc's along the whole of it, a spline's at the copy's middle.
fn pair_gap(sk: &Sketch, source: EntityId, copy: EntityId) -> f64 {
    let c = sk.curve(copy).unwrap();
    let (a, b) = c.domain();
    let p = c.point((a + b) / 2.0);
    match sk.curve(source).unwrap() {
        Curve2::Line { a, b } => (b - a).normalize().perp_dot(p - a).abs(),
        Curve2::Arc { center, radius, .. } => (p.distance(center) - radius).abs(),
        s => s.closest(p).2,
    }
}

/// An offset of 8 mm: its curves with the spline first or last, each one's copy, and the value.
struct Chained {
    sk: Sketch,
    ids: Vec<EntityId>,
    made: Vec<EntityId>,
    dim: ConstraintId,
    what: String,
}

impl Chained {
    fn all() -> Vec<Chained> {
        let names = ["spline, line", "spline, arc", "spline and line round", "Bezier, line"];
        names.into_iter().flat_map(|n| [(n, false, 1.0), (n, false, -1.0), (n, true, 1.0), (n, true, -1.0)]).map(|(name, line_first, side)| {
            let mut sk = Sketch::new();
            let mut ids = SHAPES.iter().find(|s| s.0 == name).unwrap().1(&mut sk);
            if line_first {
                ids.reverse();
            }
            let made = sk.offset(&ids, side * 8.0 * MM).unwrap();
            assert!(sk.solve().is_solved(), "{name}");
            let dim = distance_of(&sk, &made);
            let copy_of = |id: EntityId| sk.constraints().find_map(|c| match c.kind {
                ConstraintKind::OffsetPair { source, copy, .. } if source == id => Some(copy),
                _ => None,
            });
            let made = ids.iter().map(|id| copy_of(*id).unwrap()).collect();
            Chained { sk, ids, made, dim, what: format!("{name}, {} first, {side:+}", if line_first { "line" } else { "spline" }) }
        }).collect()
    }

    /// The line's or arc's place in `ids`; the spline is the other.
    fn plain(&self) -> usize {
        self.ids.iter().position(|id| matches!(self.sk.curve(*id), Some(Curve2::Line { .. } | Curve2::Arc { .. }))).unwrap()
    }

    fn shapes(&self, ids: &[EntityId]) -> Vec<(EntityId, Curve2)> {
        ids.iter().map(|id| (*id, self.sk.curve(*id).unwrap())).collect()
    }

    /// The end of a curve dragged there in eight steps: whether every step was solved, and how far the end is from the pointer.
    fn drag_end(&mut self, id: EntityId, by: DVec2) -> (bool, f64) {
        let end = self.sk.endpoints(id).unwrap().1;
        let from = self.sk.point(end).unwrap();
        self.sk.begin_drag(&[(DragHandle::Point(end), from)]);
        let solved = (1..=8).all(|k| self.sk.drag(&[(DragHandle::Point(end), from + by * k as f64 / 8.0)]).is_solved());
        (solved && self.sk.solve().is_solved(), self.sk.point(end).unwrap().distance(from + by))
    }

    /// What isn't as it should be at a distance of `d`: a copy elsewhere, or an original that moved.
    fn wrong_at(&self, d: f64, before: &[(EntityId, Curve2)]) -> Option<String> {
        let gaps: Vec<f64> = self.ids.iter().zip(&self.made).map(|(s, c)| pair_gap(&self.sk, *s, *c) / MM).collect();
        let off = moved(&self.sk, before) / MM;
        (gaps.iter().any(|g| (g - d).abs() > 1e-3) || off > 1e-3).then(|| format!("{}: at {d} the copies are {gaps:.4?} away, the originals moved {off:.1e}", self.what))
    }
}

/// Without its value an offset's lines stay parallel to their copies and its arcs round one centre, whatever is dragged.
#[test]
fn a_spline_offset_without_its_value_still_drags() {
    let mut bad = Vec::new();
    for (spline, copy) in [(false, true), (false, false), (true, true), (true, false)] {
        for mut c in Chained::all() {
            c.sk.remove_constraint(c.dim).unwrap();
            assert!(c.sk.solve().is_solved(), "{}", c.what);
            let k = if spline { 1 - c.plain() } else { c.plain() };
            let (solved, short) = c.drag_end(if copy { c.made[k] } else { c.ids[k] }, at((3.0, -4.0)));
            let off = match [c.ids[c.plain()], c.made[c.plain()]].map(|id| c.sk.curve(id).unwrap()) {
                [Curve2::Line { a, b }, Curve2::Line { a: p, b: q }] => (b - a).normalize().perp_dot((q - p).normalize()).abs(),
                [Curve2::Arc { center, .. }, Curve2::Arc { center: other, .. }] => center.distance(other),
                _ => f64::INFINITY,
            };
            if !solved || short > 1e-6 || off > 1e-6 {
                bad.push(format!("{}, spline {spline}, copy {copy}: solved {solved}, {short:.1e} from the pointer, {off:.1e} off its curve", c.what));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn a_spline_offset_takes_its_value_again_on_its_line() {
    let mut bad = Vec::new();
    for mut c in Chained::all().into_iter().filter(|c| !c.what.contains("arc")) {
        c.sk.remove_constraint(c.dim).unwrap();
        assert!(c.sk.solve().is_solved(), "{}", c.what);
        let k = c.plain();
        let all: Vec<EntityId> = c.ids.iter().chain(&c.made).copied().collect();
        let before = c.shapes(&all);
        c.sk.add_constraint(ConstraintKind::Distance { a: c.ids[k], b: c.made[k], value: 8.0 * MM, mode: DistanceMode::default() }).unwrap();
        let (solved, off) = (c.sk.solve().is_solved(), moved(&c.sk, &before));
        if !solved || off > 1e-6 {
            bad.push(format!("{}: solved {solved}, moved {off:.1e}", c.what));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Live hm1231-sk-ofsrevalue2 and -ofsrevalue3, -2b and -3b with the line picked last: a spline and a line offset by 8 mm, the
/// value deleted, then one put on the line and its copy. The sketch's only dimension scales it whole; beside another one the
/// copies move.
#[test]
fn a_new_value_on_an_offsets_line_moves_the_copies_or_scales_the_sketch() {
    type Ends = [(f64, f64); 2];
    // At each value: the line, its copy.
    let alone: [(f64, Ends, Ends); 2] = [
        (5.0, [(-2.9047, 11.0954), (-15.4682, 21.0774)], [(0.2057, 15.0102), (-12.378, 25.0082)]),
        (12.0, [(27.6461, -4.8348), (-2.5064, 19.122)], [(35.111, 4.5607), (4.9101, 28.5559)]),
    ];
    let line = [(10.1885, 4.2682), (-9.9131, 20.2393)];
    let beside: [(f64, Ends, Ends); 2] = [(5.0, line, [(13.2939, 8.182), (-6.818, 24.1614)]), (12.0, line, [(17.6485, 13.6627), (-2.4917, 29.6645)])];
    let mut bad = Vec::new();
    for (line_first, copy_first, other) in [false, true].into_iter().flat_map(|l| [false, true].map(|c| (l, c))).flat_map(|(l, c)| [false, true].map(|o| (l, c, o))) {
        let mut sk = Sketch::new();
        let mut ids = chain(&mut sk, &[(-59.7542, 20.2393), (-9.9131, 20.2393), (10.1885, 4.2682)], &[Draw::Spline(vec![(-39.9279, 32.08), (-24.7829, 30.1525)]), Draw::Line]);
        let (spline, line) = (ids[0], ids[1]);
        if line_first {
            ids.reverse();
        }
        let ends = |sk: &Sketch, id: EntityId| {
            let c = sk.curve(id).unwrap();
            [c.start_point() / MM, c.end_point() / MM]
        };
        let off = |sk: &Sketch, id: EntityId, q: Ends| {
            let (p, q) = (ends(sk, id), q.map(|q| DVec2::new(q.0, q.1)));
            (p[0].distance(q[0]).max(p[1].distance(q[1]))).min(p[0].distance(q[1]).max(p[1].distance(q[0])))
        };
        let made = [1.0, -1.0].into_iter().find_map(|side| {
            let mut tried = sk.clone();
            let made = tried.offset(&ids, side * 8.0 * MM).unwrap();
            let copies: Vec<EntityId> = [line, spline].iter().filter_map(|id| tried.constraints().find_map(|c| match c.kind {
                ConstraintKind::OffsetPair { source, copy, .. } if source == *id => Some(copy),
                _ => None,
            })).collect();
            (off(&tried, copies[0], [(15.1651, 10.5318), (-4.9688, 26.5287)]) < 0.05).then(|| {
                let dim = distance_of(&tried, &made);
                sk = tried;
                (dim, copies)
            })
        });
        let (dim, copies) = made.expect("live's copies at 8 mm");
        if other {
            let curve = chain(&mut sk, &[(30.0, -29.86), (60.0, -29.86)], &[Draw::Line])[0];
            sk.add_constraint(ConstraintKind::Length { curve, value: 30.0 * MM }).unwrap();
        }
        sk.remove_constraint(dim).unwrap();
        assert!(sk.solve().is_solved());
        let (a, b) = if copy_first { (copies[0], line) } else { (line, copies[0]) };
        let dim = sk.add_constraint(ConstraintKind::Distance { a, b, value: 8.0 * MM, mode: DistanceMode::default() }).unwrap();
        assert!(sk.solve().is_solved());
        for (to, at, copy_at) in if other { beside } else { alone } {
            let solved = retype(&mut sk, dim, to);
            let gaps = [pair_gap(&sk, line, copies[0]) / MM, pair_gap(&sk, spline, copies[1]) / MM];
            let apart = ends(&sk, copies[0]).into_iter().flat_map(|p| ends(&sk, copies[1]).map(|q| p.distance(q))).fold(f64::INFINITY, f64::min);
            if !solved || off(&sk, line, at).max(off(&sk, copies[0], copy_at)) > 0.05 || gaps.iter().any(|g| (g - to).abs() > 1e-3) || apart > 1e-3 {
                bad.push(format!("line first {line_first}, copy first {copy_first}, other {other}, {to}: solved {solved}, line {:.3?}, copy {:.3?}, gaps {gaps:.4?}, corner {apart:.4}", ends(&sk, line), ends(&sk, copies[0])));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Live2 hm1231-sk-ofstrimarc3 t1: a spline and an arc offset by 8 mm, an upright line across the spline's copy and the copy's
/// free part trimmed on it. A new value takes the line along with the copy's end.
#[test]
fn a_free_line_that_trimmed_an_offsets_copy_goes_along_with_it() {
    for arc_first in [false, true] {
        let mut sk = Sketch::new();
        let arc = Draw::Arc { centre: (10.1885, 20.2393), clockwise: true };
        let mut ids = chain(&mut sk, &[(-59.7542, 20.2393), (-9.9131, 20.2393), (10.1885, 40.341)], &[Draw::Spline(vec![(-39.9279, 32.08), (-24.7829, 30.1525)]), arc]);
        let (spline, arc) = (ids[0], ids[1]);
        if arc_first {
            ids.reverse();
        }
        let made = sk.offset(&ids, if arc_first { -8.0 } else { 8.0 } * MM).unwrap();
        assert!(sk.solve().is_solved());
        let dim = distance_of(&sk, &made);
        let copy_of = |id: EntityId| sk.constraints().find_map(|c| match c.kind {
            ConstraintKind::OffsetPair { source, copy, .. } if source == id => Some(copy),
            _ => None,
        });
        let (spline_copy, arc_copy) = (copy_of(spline).unwrap(), copy_of(arc).unwrap());
        let line = sk.add_line(at((-26.7104, 36.2105)), at((-26.7104, 41.9932)));
        sk.add_constraint(ConstraintKind::Vertical { a: line, b: None }).unwrap();
        sk.trim(spline_copy, at((-50.0, 38.0))).unwrap();
        assert!(sk.solve().is_solved());
        let before = [spline, arc].map(|id| (id, sk.curve(id).unwrap()));
        for (d, corner, top, x, ys) in [(5.0, (-13.3067, 29.075), 45.341, -27.548, [33.3297, 39.1124]), (12.0, (-15.8367, 39.0331), 52.341, -25.5938, [40.0513, 45.834])] {
            assert!(retype(&mut sk, dim, d), "arc first {arc_first}, {d}");
            let ends = |id: EntityId| {
                let c = sk.curve(id).unwrap();
                [c.start_point() / MM, c.end_point() / MM]
            };
            let near = |id: EntityId, p: (f64, f64)| ends(id).iter().any(|e| e.distance(DVec2::new(p.0, p.1)) < 0.02);
            let what = format!("arc first {arc_first}, {d}: arc {:.3?}, spline {:.3?}, line {:.3?}", ends(arc_copy), ends(spline_copy), ends(line));
            assert!(near(arc_copy, corner) && near(spline_copy, corner) && near(arc_copy, (10.1885, top)), "{what}");
            assert!(near(line, (x, ys[0])) && near(line, (x, ys[1])), "{what}");
            assert!(ends(spline_copy).iter().any(|e| (e.x - x).abs() < 0.02), "{what}");
            assert!((pair_gap(&sk, spline, spline_copy) / MM - d).abs() < 1e-3 && moved(&sk, &before) < 1e-6, "{what}");
        }
    }
}

#[test]
fn a_spline_or_its_copy_deleted_leaves_the_rest_of_an_offset() {
    let mut bad = Vec::new();
    for copy_first in [true, false] {
        for mut c in Chained::all() {
            let k = c.plain();
            let (spline, copy) = (c.ids[1 - k], c.made[1 - k]);
            let before = c.shapes(&[c.ids[k], c.made[k]]);
            for id in if copy_first { [copy, spline] } else { [spline, copy] } {
                c.sk.remove_entities(&[id]);
                let (solved, off) = (c.sk.solve().is_solved(), moved(&c.sk, &before));
                if !solved || off > 1e-6 {
                    bad.push(format!("{}, copy first {copy_first}: solved {solved}, moved {off:.1e}", c.what));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn a_spline_offsets_trimmed_copy_keeps_its_place_without_the_value() {
    let mut bad = Vec::new();
    for mut c in Chained::all() {
        let k = 1 - c.plain();
        // (To the arc's inner side live makes no offset: hm1231-sk-ofstrimarc t1.)
        if let [Curve2::Arc { radius, .. }, Curve2::Arc { radius: copy, .. }] = [c.ids[1 - k], c.made[1 - k]].map(|id| c.sk.curve(id).unwrap())
            && copy < radius
        {
            continue;
        }
        let whole = c.sk.curve(c.made[k]).unwrap();
        let (a, b) = whole.domain();
        // Across the copy at 0.6 of it; the part to the end its line isn't at goes.
        let (p, q) = (whole.point(a + 0.6 * (b - a)), whole.point(a + 0.6001 * (b - a)));
        let across = (q - p).normalize().perp() * 3.0 * MM;
        let (p1, p2) = (c.sk.add_point(p - across), c.sk.add_point(p + across));
        c.sk.add_line_between(p1, p2).unwrap();
        c.sk.trim_near(c.made[k], whole.point(a + 0.9 * (b - a)), 0.2 * MM).unwrap();
        let mut solved = c.sk.solve().is_solved();
        let before = c.shapes(&c.ids);
        for d in [5.0, 12.0, 8.0] {
            solved &= retype(&mut c.sk, c.dim, d);
            bad.extend((!solved).then(|| format!("{} at {d}: not solved", c.what)));
            bad.extend(c.wrong_at(d, &before));
        }
        let all: Vec<EntityId> = c.ids.iter().chain(&c.made).copied().collect();
        let was = c.shapes(&all);
        c.sk.remove_constraint(c.dim).unwrap();
        let (solved, off) = (c.sk.solve().is_solved(), moved(&c.sk, &was));
        if !solved || off > 1e-6 {
            bad.push(format!("{}, value deleted: solved {solved}, moved {off:.1e}", c.what));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn a_spline_offset_follows_a_variable_and_is_driven_and_driving_again() {
    let mut bad = Vec::new();
    for mut c in Chained::all() {
        let before = c.shapes(&c.ids);
        for d in [5.0, 12.0, 8.0] {
            c.sk.set_dimension_value(c.dim, d * MM).unwrap();
            let options = SolveOptions { constructive: true, ..c.sk.dimension_edit_options(c.dim) };
            let solved = c.sk.solve_with(&options).is_solved();
            bad.extend((!solved).then(|| format!("{} at {d}: not solved", c.what)));
            bad.extend(c.wrong_at(d, &before));
        }
        c.sk.set_driving(c.dim, false).unwrap();
        let line = c.ids[c.plain()];
        let (solved, short) = c.drag_end(line, at((2.0, 3.0)));
        if !solved || short > 1e-6 {
            bad.push(format!("{}, driven: solved {solved}, {short:.1e} from the pointer", c.what));
        }
        c.sk.set_driving(c.dim, true).unwrap();
        let mut solved = c.sk.solve().is_solved();
        let before = c.shapes(&c.ids);
        solved &= retype(&mut c.sk, c.dim, 5.0);
        bad.extend((!solved).then(|| format!("{}, driving again: not solved", c.what)));
        bad.extend(c.wrong_at(5.0, &before));
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Live hm1231-sk-ofsdelhost3 and -ofsdelhost3b: a curve of an offset spline and line or its copy deleted, then the value typed.
#[test]
fn a_copy_whose_curve_is_deleted_goes_along_with_the_offset() {
    for line_first in [true, false] {
        let mut sk = Sketch::new();
        let mut ids = chain(&mut sk, &[(14.0436, 22.1669), (-45.986, 8.1233), (-129.97, 0.0)], &[Draw::Line, Draw::Spline(vec![(-73.8, 64.02)])]);
        let (line, spline) = (ids[0], ids[1]);
        if !line_first {
            ids.reverse();
        }
        let ends_of = |sk: &Sketch, id: EntityId| {
            let c = sk.curve(id).unwrap();
            [c.start_point() / MM, c.end_point() / MM]
        };
        let near = |p: [DVec2; 2], q: [(f64, f64); 2]| {
            let q = q.map(|q| DVec2::new(q.0, q.1));
            (p[0].distance(q[0]).max(p[1].distance(q[1]))).min(p[0].distance(q[1]).max(p[1].distance(q[0]))) < 0.02
        };
        let at_8 = [(12.2213, 29.9566), (-40.3845, 17.6497)];
        let (dim, line_copy, spline_copy) = [1.0, -1.0]
            .into_iter()
            .find_map(|side| {
                let mut tried = sk.clone();
                let made = tried.offset(&ids, side * 8.0 * MM).unwrap();
                assert!(tried.solve().is_solved());
                let copy_of = |id: EntityId| tried.constraints().find_map(|c| match c.kind {
                    ConstraintKind::OffsetPair { source, copy, .. } if source == id => Some(copy),
                    _ => None,
                });
                let found = (distance_of(&tried, &made), copy_of(line)?, copy_of(spline)?);
                let there = near(ends_of(&tried, found.1), at_8);
                there.then(|| {
                    sk = tried;
                    found
                })
            })
            .expect("live's copies at 8 mm");
        let whole = sk.clone();
        let line_and_copy = |sk: &Sketch| [ends_of(sk, line), ends_of(sk, line_copy)];
        let shifted = |p: [DVec2; 2], by: (f64, f64)| p.map(|q| (q.x + by.0, q.y + by.1));
        sk.remove_entities(&[line]);
        assert!(sk.solve().is_solved());
        if line_first {
            assert!(sk.constraint(dim).is_none(), "the value goes with its own curve");
            let [source, copy] = line_and_copy(&whole);
            for (gone, by, copy_by) in [(spline, (-0.683, 2.921), (0.0, 0.0)), (spline_copy, (0.0, 0.0), (0.683, -2.921))] {
                let (mut sk, left) = (whole.clone(), if gone == spline { spline_copy } else { spline });
                sk.remove_entities(&[gone]);
                let kept = sk.curve(left).unwrap();
                assert!(retype(&mut sk, dim, 5.0), "a new value after the spline or its copy is deleted");
                let now = line_and_copy(&sk);
                assert!(near(now[0], shifted(source, by)) && near(now[1], shifted(copy, copy_by)), "the lines at {now:.4?}");
                assert!(moved(&sk, &[(left, kept)]) < 1e-6);
            }
            continue;
        }
        let source = sk.curve(spline).unwrap();
        assert!(retype(&mut sk, dim, 5.0), "a new value after the line is deleted");
        assert!((pair_gap(&sk, spline, spline_copy) / MM - 5.0).abs() < 1e-3);
        assert!(moved(&sk, &[(spline, source)]) < 1e-6);
        let now = ends_of(&sk, line_copy);
        assert!(near(now, [(9.3382, 29.1272), (-43.2676, 16.8203)]), "the line's copy came along to {now:.4?}");
    }
}

/// Live hm1231-sk-ofsdelloop: a line of an offset closed loop or its copy deleted, then the value typed. The copies that have
/// their curves go to it; the one that hasn't stays joined to them.
#[test]
fn a_closed_offset_takes_a_value_after_a_line_or_its_copy_is_deleted() {
    let mut whole = Sketch::new();
    let spline = Draw::Spline(vec![(-24.7829, 30.1525), (-39.9279, 32.08)]);
    let ids = chain(&mut whole, &[(-9.9131, 20.2393), (-59.7542, 20.2393), (-9.9131, -19.964)], &[spline, Draw::Line, Draw::Line]);
    let ends_of = |sk: &Sketch, id: EntityId| {
        let c = sk.curve(id).unwrap();
        [c.start_point() / MM, c.end_point() / MM]
    };
    let off = |p: [DVec2; 2], q: [(f64, f64); 2]| {
        let q = q.map(|q| DVec2::new(q.0, q.1));
        (p[0].distance(q[0]).max(p[1].distance(q[1]))).min(p[0].distance(q[1]).max(p[1].distance(q[0])))
    };
    let at_4 = [[(-66.2264, 20.3208), (-5.9131, -28.3296)], [(-5.9131, -28.3296), (-5.9131, 22.1956)]];
    let (whole, dim, copies) = [1.0, -1.0]
        .into_iter()
        .find_map(|side| {
            let mut sk = whole.clone();
            let made = sk.offset(&ids, side * 4.0 * MM).unwrap();
            assert!(sk.solve().is_solved());
            let copy_of = |id: EntityId| sk.constraints().find_map(|c| match c.kind {
                ConstraintKind::OffsetPair { source, copy, .. } if source == id => Some(copy),
                _ => None,
            });
            let copies = [copy_of(ids[1])?, copy_of(ids[2])?];
            let there = (0..2).all(|k| off(ends_of(&sk, copies[k]), at_4[k]) < 0.02);
            there.then(|| (sk.clone(), distance_of(&sk, &made), copies))
        })
        .expect("live's copies at 4 mm");
    let upright = [
        (6.0, [[(-69.4624, 20.3616), (-7.1688, -29.8863)], [(-7.1688, -29.8863), (-4.6852, 23.7742)]]),
        (2.5, [[(-63.7993, 20.2903), (-4.9714, -27.1621)], [(-4.9714, -27.1621), (-6.8341, 21.0116)]]),
    ];
    let slanted = [
        (6.0, [[(-67.4424, 21.9087), (-3.9131, -28.3296)], [(-3.9131, -28.3296), (-3.9131, 23.1737)]]),
        (2.5, [[(-65.3143, 19.13), (-7.4131, -28.3296)], [(-7.4131, -28.3296), (-7.4131, 21.462)]]),
    ];
    let mut bad = Vec::new();
    for (name, gone, live) in [("upright", ids[2], &upright), ("slanted", ids[1], &slanted), ("upright's copy", copies[1], &upright), ("slanted's copy", copies[0], &slanted)] {
        let mut sk = whole.clone();
        sk.remove_entities(&[gone]);
        assert!(sk.solve().is_solved(), "{name}");
        let drawn: Vec<(EntityId, Curve2)> = ids.iter().filter_map(|id| Some((*id, sk.curve(*id)?))).collect();
        for (d, at) in live {
            let solved = retype(&mut sk, dim, *d);
            let gap = pair_gap(&sk, ids[0], sk.constraints().find_map(|c| match c.kind {
                ConstraintKind::OffsetPair { source, copy, .. } if source == ids[0] => Some(copy),
                _ => None,
            }).unwrap()) / MM;
            let lines: Vec<f64> = (0..2).filter(|k| copies[*k] != gone).map(|k| off(ends_of(&sk, copies[k]), at[k])).collect();
            let still = moved(&sk, &drawn) / MM;
            if !solved || (gap - d).abs() > 1e-3 || lines.iter().any(|l| *l > 0.02) || still > 1e-3 {
                bad.push(format!("{name} deleted, at {d}: solved {solved}, the spline's copy {gap:.4} away, the lines' copies {lines:.4?} from live's, the drawn curves moved {still:.1e}"));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Live (hm1228-sk-ofsorigloop, -ofssplline: one OFFSET; -ofsspline, a lone spline: one).
#[test]
fn a_spline_picked_first_shows_one_offset_per_other_curve() {
    let shown = |name: &str, all: bool| {
        let mut sk = Sketch::new();
        let mut ids = SHAPES.iter().find(|s| s.0 == name).unwrap().1(&mut sk);
        if !matches!(sk.kind(ids[0]), Some(EntityKind::BSpline | EntityKind::FitSpline)) {
            ids.reverse();
        }
        ids.truncate(if all { ids.len() } else { 1 });
        sk.offset(&ids, 3.0 * MM).unwrap();
        sk.constraints().filter(|c| matches!(c.kind, ConstraintKind::OffsetPair { .. }) && !sk.is_own_offset_pair(c)).count()
    };
    assert_eq!((shown("spline and line round", true), shown("spline, arc", true)), (1, 1));
    assert_eq!(shown("spline and line round", false), 1, "the spline alone");
}
