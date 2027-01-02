//! Solver-side behaviour behind Onshape sketch interactions: chamfer,
//! centerline dimensions, suggested (measured) dimension values and the
//! "both sides move" dimension edit.

use noshape_sketch::*;

fn v(x: f64, y: f64) -> DVec2 {
    DVec2::new(x, y)
}

/// An L profile's height typed, its step free: the left one of its two free uprights keeps its length, the other takes
/// the change, wherever the step, the Origin and the height are (live bk471-sketch-extrude s67,
/// ev1214-session-l-bracket s23, live2 hm1226-lprof-low, -mid19, -mid21, -high, -lowrev, -mir, -neg).
#[test]
fn an_l_profiles_new_height_keeps_its_left_free_upright() {
    let step_at = |step: f64| vec![(0.0, 0.0), (60.0, 0.0), (60.0, step), (8.2569, step), (8.2569, 40.0459), (0.0, 40.0459)];
    let high = vec![(0.0, 0.0), (10.0, 0.0), (10.0, 29.5946), (49.1892, 29.5946), (49.1892, 39.3243), (0.0, 39.3243)];
    let reversed = vec![(0.0, 0.0), (0.0, 40.0459), (8.2569, 40.0459), (8.2569, 8.1193), (60.0, 8.1193), (60.0, 0.0)];
    let mirrored = vec![(0.0, 0.0), (60.0, 0.0), (60.0, 40.0459), (52.0183, 40.0459), (52.0183, 8.1193), (0.0, 8.1193)];
    let negative = vec![(0.0, 0.0), (-60.0, 0.0), (-60.0, 8.1567), (-8.0184, 8.1567), (-8.0184, 40.2304), (0.0, 40.2304)];
    // (corners, the bottom, the side the height is typed on, the step's line, its height at 45 and at 35)
    for (name, corners, bottom, side, step, live) in [
        ("low", step_at(8.1193), 0, 5, 2, [13.0734, 3.0734]),
        ("mid19", step_at(19.1284), 0, 5, 2, [24.0826, 14.0826]),
        ("mid21", step_at(21.0551), 0, 5, 2, [26.0092, 16.0092]),
        ("high", high, 0, 5, 2, [29.5946, 29.5946]),
        ("reversed", reversed, 5, 0, 3, [13.0734, 3.0734]),
        ("mirrored", mirrored, 0, 1, 4, [8.1193, 8.1193]),
        ("left of the Origin", negative, 0, 5, 2, [8.1567, 8.1567]),
    ] {
        for (height, live, square_step) in [(45.0, live[0], false), (35.0, live[1], false), (45.0, live[0], true), (35.0, live[1], true)] {
            let mut sk = Sketch::new();
            let at = |i: usize| v(corners[i % 6].0, corners[i % 6].1) * 1e-3;
            let lines: Vec<EntityId> = (0..6).map(|i| sk.add_line(at(i), at(i + 1))).collect();
            let origin = sk.add_point(v(0.0, 0.0));
            sk.add_constraint(ConstraintKind::Fix { entity: origin }).unwrap();
            for i in 0..6 {
                let (_, end) = sk.endpoints(lines[i]).unwrap();
                let (start, _) = sk.endpoints(lines[(i + 1) % 6]).unwrap();
                sk.add_constraint(ConstraintKind::Coincident { a: end, b: start }).unwrap();
                let level = (at(i).y - at(i + 1).y).abs() < 1e-9;
                // (Drawn the other way round the step's line comes out Perpendicular to the one before it.)
                let square = square_step && i == step;
                sk.add_constraint(if square { ConstraintKind::Perpendicular { a: lines[i - 1], b: lines[i] } } else if level { ConstraintKind::Horizontal { a: lines[i], b: None } } else { ConstraintKind::Vertical { a: lines[i], b: None } }).unwrap();
            }
            let (start, _) = sk.endpoints(lines[0]).unwrap();
            sk.add_constraint(ConstraintKind::Coincident { a: start, b: origin }).unwrap();
            let mut length = |i: usize| sk.add_constraint(ConstraintKind::Length { curve: lines[i], value: at(i).distance(at(i + 1)) }).unwrap();
            length(bottom);
            let typed = length(side);
            assert!(sk.solve().is_solved());
            sk.set_dimension_value(typed, height * 1e-3).unwrap();
            let opts = sk.dimension_edit_options(typed);
            assert!(sk.solve_with(&opts).is_solved());
            let y = match sk.curve(lines[step]) { Some(Curve2::Line { a, .. }) => a.y * 1e3, _ => panic!("a line") };
            assert!((y - live).abs() < 1e-3, "{name} at {height}: the step at {y}, live {live}");
        }
    }
}

/// The same profile lying, its width typed: the free level line further left keeps its length, the other takes the
/// change, whichever is higher or drawn first (live2 hm1226-lprof-lieslow, -lieshigh, -lierev, -liemir, -lieneg).
#[test]
fn a_lying_l_profiles_new_width_keeps_its_left_free_level_line() {
    let low = [(0.0, 0.0), (0.0, 60.0), (8.2433, 60.0), (8.2433, 8.1), (40.09, 8.1), (40.09, 0.0)];
    let high = [(0.0, 0.0), (0.0, 10.0), (29.86, 10.0), (29.86, 50.0), (40.0, 50.0), (40.0, 0.0)];
    let reversed = [(0.0, 0.0), (40.09, 0.0), (40.09, 8.1), (8.2433, 8.1), (8.2433, 60.0), (0.0, 60.0)];
    let mirrored = [(0.0, 0.0), (40.09, 0.0), (40.09, 60.0), (32.13, 60.0), (32.13, 8.1), (0.0, 8.1)];
    let negative = [(0.0, 0.0), (0.0, 60.0), (-7.97, 60.0), (-7.97, 8.1), (-39.82, 8.1), (-39.82, 0.0)];
    // (corners, the line the height is typed on, the one the width is typed on, the inner upright, where it stands at 45 and 35)
    for (name, corners, tall, wide, inner, live) in [
        ("low", low, 0, 5, 2, [8.2433, 8.2433]),
        ("high", high, 0, 5, 2, [29.86, 29.86]),
        ("reversed", reversed, 5, 0, 3, [8.2433, 8.2433]),
        ("mirrored", mirrored, 1, 0, 3, [32.13, 32.13]),
        ("left of the Origin", negative, 0, 5, 2, [-13.15, -3.15]),
    ] {
        for (width, live, square_step) in [(45.0, live[0], false), (35.0, live[1], false), (45.0, live[0], true), (35.0, live[1], true)] {
            let mut sk = Sketch::new();
            let at = |i: usize| v(corners[i % 6].0, corners[i % 6].1) * 1e-3;
            let lines: Vec<EntityId> = (0..6).map(|i| sk.add_line(at(i), at(i + 1))).collect();
            let origin = sk.add_point(v(0.0, 0.0));
            sk.add_constraint(ConstraintKind::Fix { entity: origin }).unwrap();
            for i in 0..6 {
                let (_, end) = sk.endpoints(lines[i]).unwrap();
                let (start, _) = sk.endpoints(lines[(i + 1) % 6]).unwrap();
                sk.add_constraint(ConstraintKind::Coincident { a: end, b: start }).unwrap();
                let level = (at(i).y - at(i + 1).y).abs() < 1e-9;
                // (Drawn the other way round the step's line comes out Perpendicular to the one before it.)
                let square = square_step && i == inner + 1;
                sk.add_constraint(if square { ConstraintKind::Perpendicular { a: lines[i - 1], b: lines[i] } } else if level { ConstraintKind::Horizontal { a: lines[i], b: None } } else { ConstraintKind::Vertical { a: lines[i], b: None } }).unwrap();
            }
            let (start, _) = sk.endpoints(lines[0]).unwrap();
            sk.add_constraint(ConstraintKind::Coincident { a: start, b: origin }).unwrap();
            let mut length = |i: usize| sk.add_constraint(ConstraintKind::Length { curve: lines[i], value: at(i).distance(at(i + 1)) }).unwrap();
            length(tall);
            let typed = length(wide);
            assert!(sk.solve().is_solved());
            sk.set_dimension_value(typed, width * 1e-3).unwrap();
            let opts = sk.dimension_edit_options(typed);
            assert!(sk.solve_with(&opts).is_solved());
            let x = match sk.curve(lines[inner]) { Some(Curve2::Line { a, .. }) => a.x * 1e3, _ => panic!("a line") };
            assert!((x - live).abs() < 1e-3, "{name} at {width}: the inner upright at {x}, live {live}");
        }
    }
}

/// live2 hm1231-sk-slotloop14 s57: the right side of an open outline typed 40 for 40.0459 takes the top down; the short
/// upright hanging from it, of no size, keeps its free end.
#[test]
fn an_unsized_line_keeps_its_free_end_as_the_other_comes_along_it() {
    let mut sk = Sketch::new();
    let at = [v(0.0, 0.0), v(0.06, 0.0), v(0.06, 0.0400459), v(0.0, 0.0400459), v(0.0, 0.0122477)];
    let lines: Vec<EntityId> = at.windows(2).map(|p| sk.add_line(p[0], p[1])).collect();
    for (i, l) in lines.iter().enumerate() {
        sk.add_constraint(if i % 2 == 0 { ConstraintKind::Horizontal { a: *l, b: None } } else { ConstraintKind::Vertical { a: *l, b: None } }).unwrap();
        if i > 0 {
            sk.add_constraint(ConstraintKind::Coincident { a: sk.endpoints(lines[i - 1]).unwrap().1, b: sk.endpoints(*l).unwrap().0 }).unwrap();
        }
    }
    let (origin, corner) = (sk.endpoints(lines[0]).unwrap().0, sk.endpoints(lines[2]).unwrap().1);
    sk.add_constraint(ConstraintKind::Fix { entity: origin }).unwrap();
    sk.add_constraint(ConstraintKind::Vertical { a: origin, b: Some(corner) }).unwrap();
    sk.add_constraint(ConstraintKind::Length { curve: lines[0], value: 0.06 }).unwrap();
    let typed = sk.add_constraint(ConstraintKind::Length { curve: lines[1], value: 0.0400459 }).unwrap();
    assert!(sk.solve().is_solved());
    sk.set_dimension_value(typed, 0.04).unwrap();
    sk.scale_for_edit(typed);
    assert!(sk.solve_with(&sk.dimension_edit_options(typed)).is_solved());
    let now = <[EntityId; 2]>::from(sk.endpoints(lines[3]).unwrap()).map(|p| sk.point(p).unwrap());
    assert!(now[0].distance(v(0.0, 0.04)) < 1e-8, "{now:?}");
    assert!(now[1].distance(at[4]) < 1e-8, "{now:?}");
}

/// Live maker-tangent-to-used-arc s16: a circle Tangent to a corner arc (centre (8, 8), r 8, 180°–270°) from beyond
/// the arc's open side moves through its centre to touch the quarter from inside, its radius kept (centre (4.44, 4.53));
/// beside the quarter it touches it from outside, as before.
#[test]
fn a_circle_tangent_to_an_arc_touches_it_on_its_span() {
    let mm = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    for (from, to, r) in [(mm(16.23, 16.01), mm(4.44, 4.53), 3.029e-3), (mm(-6.0, -5.0), DVec2::NAN, 2e-3)] {
        let mut sk = Sketch::new();
        let arc = sk.add_arc_angles(mm(8.0, 8.0), 8e-3, std::f64::consts::PI, 1.5 * std::f64::consts::PI);
        let circle = sk.add_circle(from, r);
        sk.add_constraint(ConstraintKind::Tangent { a: circle, b: arc }).unwrap();
        assert!(sk.solve().is_solved());
        let Some(Curve2::Circle { center, radius }) = sk.curve(circle) else { panic!() };
        if to.is_nan() {
            assert!((center - mm(8.0, 8.0)).length() > 8e-3, "outside: {center}");
        } else {
            assert!((center - to).length() < 6e-6 && (radius - r).abs() < 1e-9, "{center} r {radius}");
        }
    }
}

/// Live chamfer-dir-fillet-mc-1129: a 5 mm chamfer at each corner of a corner rectangle (0, 0)-(30, 20) runs from the
/// bottom or top line's new end to the left or right line's, its first leg (`distanceAId`) along the bottom or top.
#[test]
fn a_rectangles_chamfers_run_from_its_bottom_or_top_to_its_side() {
    for (corner, from, to) in [((0.0, 0.0), (5.0, 0.0), (0.0, 5.0)), ((30.0, 0.0), (25.0, 0.0), (30.0, 5.0)), ((30.0, 20.0), (25.0, 20.0), (30.0, 15.0)), ((0.0, 20.0), (5.0, 20.0), (0.0, 15.0))] {
        let mut sk = Sketch::new();
        let rect = sk.corner_rectangle(v(0.0, 0.0), v(30.0, 20.0));
        let at = rect.points.iter().copied().find(|p| (sk.point(*p).unwrap() - v(corner.0, corner.1)).length() < 1e-9).unwrap();
        let r = sk.chamfer_corner(at, 5.0, 5.0).unwrap();
        assert!(sk.solve().is_solved());
        let line = r.created.iter().copied().find(|e| sk.kind(*e) == Some(EntityKind::Line) && !sk.entity(*e).unwrap().construction).unwrap();
        let c = sk.curve(line).unwrap();
        assert!((c.start_point() - v(from.0, from.1)).length() < 1e-9 && (c.end_point() - v(to.0, to.1)).length() < 1e-9, "{corner:?}: {:?} to {:?}", c.start_point(), c.end_point());
        let first_leg = r.created.iter().copied().find(|e| sk.entity(*e).is_some_and(|x| x.construction) && sk.kind(*e) == Some(EntityKind::Line)).unwrap();
        assert!((sk.curve(first_leg).unwrap().end_point() - v(from.0, from.1)).length() < 1e-9, "{corner:?}: distance A along the bottom or top");
    }
}

#[test]
fn chamfer_corner_cuts_both_lines_and_keeps_virtual_sharp() {
    let mut sk = Sketch::new();
    let a = sk.add_point(v(0.0, 0.0));
    let b = sk.add_point(v(10.0, 0.0));
    let c = sk.add_point(v(10.0, 10.0));
    let l1 = sk.add_line_between(a, b).unwrap();
    let l2 = sk.add_line_between(b, c).unwrap();
    let r = sk.chamfer_corner(b, 2.0, 3.0).unwrap();
    assert!(sk.solve().is_solved());
    let new_line = r.created.iter().copied().find(|e| sk.kind(*e) == Some(EntityKind::Line) && !sk.entity(*e).unwrap().construction).unwrap();
    // (from the line stored first: live chamfer-dir-fillet-mc-1129, (25, 0) to (30, 5) at a rectangle's bottom right)
    let (p, q) = sk.endpoints(new_line).unwrap();
    assert!((sk.point(p).unwrap() - v(8.0, 0.0)).length() < 1e-9);
    assert!((sk.point(q).unwrap() - v(10.0, 3.0)).length() < 1e-9);
    // the original lines now end at the chamfer
    assert!((sk.curve(l1).unwrap().end_point() - v(8.0, 0.0)).length() < 1e-9);
    assert!((sk.curve(l2).unwrap().start_point() - v(10.0, 3.0)).length() < 1e-9);
    // the corner survives as a point (live sketch-chamfer-too-large: kind "point", not construction), joined to the
    // chamfer's ends by two construction lines with their lengths, each on its own start point coincident with it
    // (live: visualSharp, distanceAId / distanceBId; 13 COINCIDENT on a rectangle's corner)
    assert!(!sk.entity(b).unwrap().construction);
    let on_sharp = sk.constraints().filter(|c| matches!(c.kind, ConstraintKind::Coincident { a, b: x } if (a == b || x == b) && sk.kind(if a == b { x } else { a }) == Some(EntityKind::Point))).count();
    assert_eq!(on_sharp, 2, "the legs' starts on the sharp");
    // and on each other (live rq-chamfer-too-large-constraints: distanceA/B's starts COINCIDENT too), still solving
    let pt = |e: EntityId| sk.kind(e) == Some(EntityKind::Point) && e != b;
    let starts = sk.constraints().filter(|c| matches!(c.kind, ConstraintKind::Coincident { a, b: x } if pt(a) && pt(x))).count();
    assert_eq!(starts, 1, "the legs' starts on each other");
    let rep = sk.solve();
    assert!(rep.is_solved() && rep.entity_states.values().all(|st| *st != ConstraintState::OverConstrained), "the extra COINCIDENT is no conflict: {rep:?}");
    let legs: Vec<(DVec2, DVec2, f64)> = sk.constraints().filter_map(|c| match c.kind {
        ConstraintKind::Length { curve, value } if sk.entity(curve)?.construction => {
            let cv = sk.curve(curve)?;
            Some((cv.start_point(), cv.end_point(), value))
        }
        _ => None,
    }).collect();
    assert_eq!(legs.len(), 2, "{legs:?}");
    assert!(legs.iter().all(|(s, _, _)| (*s - v(10.0, 0.0)).length() < 1e-9), "from the sharp: {legs:?}");
    assert!((legs[0].1 - v(8.0, 0.0)).length() < 1e-9 && legs[0].2 == 2.0 && (legs[1].1 - v(10.0, 3.0)).length() < 1e-9 && legs[1].2 == 3.0, "{legs:?}");
    assert!(sk.chamfer_corner(c, 1.0, 1.0).is_err());
}

#[test]
fn centerline_dimension_is_twice_the_distance() {
    let mut sk = Sketch::new();
    let axis = sk.add_line(v(-5.0, 0.0), v(5.0, 0.0));
    sk.set_construction(axis, true).unwrap();
    sk.add_constraint(ConstraintKind::Fix { entity: axis }).unwrap();
    let p = sk.add_point(v(1.0, 2.0));
    let kind = ConstraintKind::Distance { a: p, b: axis, value: 0.0, mode: DistanceMode::Centerline };
    assert!((sk.measure_new(&kind).unwrap() - 4.0).abs() < 1e-12);
    sk.add_constraint(ConstraintKind::Distance { a: p, b: axis, value: 10.0, mode: DistanceMode::Centerline }).unwrap();
    assert!(sk.solve().is_solved());
    assert!((sk.point(p).unwrap().y - 5.0).abs() < 1e-9);
}

#[test]
fn length_edit_moves_both_ends_equally() {
    // Live 1775: a length typed in the editor (10 -> 20) grows a lone line
    // about its midpoint, drawn either way; a regeneration with the new
    // value (live's posted probes p1 / q1–q3) moves the end with the larger
    // x instead.
    for (a, b) in [(v(0.0, 0.0), v(10.0, 0.0)), (v(10.0, 0.0), v(0.0, 0.0))] {
        for regen in [false, true] {
            let mut sk = Sketch::new();
            let l = sk.add_line(a, b);
            sk.add_constraint(ConstraintKind::Horizontal { a: l, b: None }).unwrap();
            let d = sk.add_constraint(ConstraintKind::Length { curve: l, value: 10.0 }).unwrap();
            assert!(sk.solve().is_solved());
            sk.set_dimension_value(d, 20.0).unwrap();
            if !regen {
                sk.scale_for_edit(d);
            }
            let opts = SolveOptions { constructive: regen, ..sk.dimension_edit_options(d) };
            assert!(sk.solve_with(&opts).is_solved());
            let c = sk.curve(l).unwrap();
            let (lo, hi) = (c.start_point().x.min(c.end_point().x), c.start_point().x.max(c.end_point().x));
            let want = if regen { (0.0, 20.0) } else { (-5.0, 15.0) };
            assert!((lo - want.0).abs() < 1e-6 && (hi - want.1).abs() < 1e-6, "regen {regen}: {c:?}");
        }
    }
}

/// Live sketch-slot-typed-width, -on-rectangle-edge, -on-arc, -on-spline: a slot's caps are stored clockwise, the
/// start cap from the centerline's right side (as drawn) to its left.
#[test]
fn slot_caps_are_stored_clockwise_from_the_right_side() {
    for k in 0..3 {
        let mut sk = Sketch::new();
        let (s, dir) = match k {
            0 => (sk.straight_slot(v(0.0, 0.0), v(30.0, 0.0), 20.0).unwrap(), v(1.0, 0.0)),
            1 => {
                let l = sk.add_line(v(0.0, 0.0), v(30.0, 0.0));
                (sk.slot_around(l, 20.0).unwrap(), v(1.0, 0.0))
            }
            _ => {
                let sp = sk.add_fit_spline(&[v(0.0, 0.0), v(30.0, 20.0), v(60.0, 0.0)]).unwrap();
                (sk.slot_around(sp, 20.0).unwrap(), sk.curve(sp).unwrap().tangent(sk.curve(sp).unwrap().domain().0).normalize())
            }
        };
        let caps: Vec<EntityId> = s.curves.iter().copied().filter(|c| sk.kind(*c) == Some(EntityKind::Arc)).collect();
        assert_eq!(caps.len(), 2, "{k}");
        assert!(caps.iter().all(|c| sk.entity(*c).unwrap().clockwise), "{k}");
        let start_cap = caps.iter().find_map(|c| match sk.entity(*c).unwrap().geometry {
            Geometry::Arc { center, end, .. } if sk.point(center).unwrap().length() < 1e-9 => Some(sk.point(end).unwrap()),
            _ => None,
        });
        let from = start_cap.expect("a cap on the start");
        assert!(dir.perp_dot(from) < -9.0, "{k}: from {from}, the right of {dir}");
    }
}

#[test]
fn slot_around_line_and_arc() {
    let mut sk = Sketch::new();
    let l = sk.add_line(v(0.0, 0.0), v(10.0, 0.0));
    let s = sk.slot_around(l, 2.0).unwrap();
    assert!(sk.solve().is_solved());
    assert!(!sk.entity(l).unwrap().construction, "centerline stays solid (live sketch/308)");
    assert_eq!(s.curves.len(), 4);
    let regions = sk.regions();
    assert_eq!(regions.len(), 1);
    let area = regions[0].area();
    assert!((area - (20.0 + std::f64::consts::PI)).abs() < 1e-3, "{area}");

    let mut sk = Sketch::new();
    let a = sk.add_arc(v(0.0, 0.0), v(10.0, 0.0), v(0.0, 10.0));
    sk.slot_around(a, 2.0).unwrap();
    assert!(sk.solve().is_solved());
    let regions = sk.regions();
    assert_eq!(regions.len(), 1);
    // quarter annulus (r 9..11) plus one full circle of radius 1 from the two caps
    let expect = std::f64::consts::PI / 4.0 * (121.0 - 81.0) + std::f64::consts::PI;
    assert!((regions[0].area() - expect).abs() < 1e-2, "{} vs {expect}", regions[0].area());

    // Live sl468-arc-center-2 s38: a clockwise arc's sides are stored clockwise too, the caps as before.
    let mut sk = Sketch::new();
    let a = sk.add_arc(v(0.0, 0.0), v(10.0, 0.0), v(0.0, 10.0));
    sk.set_clockwise(a, true);
    let s = sk.slot_around(a, 2.0).unwrap();
    let cw: Vec<bool> = s.curves.iter().map(|c| sk.entity(*c).unwrap().clockwise).collect();
    assert_eq!(cw, vec![true, true, true, true], "outer, end cap, inner, start cap");
}

/// Live slot-on-spline: Slot on a fit spline builds two offset splines and two caps on its ends (5 curves with the
/// spline), 6 COINCIDENT, 4 TANGENT and 3 OFFSET; one cap carries the width, and the sides follow it and the spline.
#[test]
fn a_slot_on_a_spline_wraps_it() {
    let mut sk = Sketch::new();
    let sp = sk.add_fit_spline(&[v(0.0, 0.0), v(0.03, 0.02), v(0.06, 0.0)]).unwrap();
    let before = sk.constraints().count();
    let (curves, caps) = sk.slot_chains(&[sp], 0.02).unwrap();
    assert_eq!((curves.len(), caps.len()), (4, 1));
    let kinds: Vec<EntityKind> = curves.iter().filter_map(|c| sk.kind(*c)).collect();
    assert_eq!(kinds.iter().filter(|k| **k == EntityKind::Arc).count(), 2, "{kinds:?}");
    let count = |k: fn(&ConstraintKind) -> bool| sk.constraints().skip(before).filter(|c| k(&c.kind)).count();
    let kinds = (
        count(|k| matches!(k, ConstraintKind::Coincident { .. })),
        count(|k| matches!(k, ConstraintKind::Tangent { .. })),
        count(|k| matches!(k, ConstraintKind::Offset { .. })),
    );
    assert_eq!(kinds, (6, 4, 3), "(COINCIDENT, TANGENT, OFFSET)");
    let d = sk.add_constraint(ConstraintKind::Diameter { curve: caps[0], value: 0.02 }).unwrap();
    assert!(sk.solve().is_solved());
    assert_eq!(sk.regions().len(), 1);
    let sides: Vec<EntityId> = curves.iter().copied().filter(|c| sk.kind(*c) != Some(EntityKind::Arc)).collect();
    let off_by = |sk: &Sketch, w: f64| {
        let spline = sk.curve(sp).unwrap();
        for side in &sides {
            let c = sk.curve(*side).unwrap();
            let (a, b) = c.domain();
            for i in 0..=8 {
                let e = (spline.distance(c.point(a + (b - a) * i as f64 / 8.0)) - w).abs();
                assert!(e < 5e-5, "side {i}/8 off by {e} from {w}");
            }
        }
    };
    off_by(&sk, 0.01);
    sk.set_dimension_value(d, 0.012).unwrap();
    assert!(sk.solve().is_solved());
    off_by(&sk, 0.006);
    let Some(Geometry::FitSpline { points, .. }) = sk.entity(sp).map(|e| e.geometry.clone()) else { panic!() };
    for y in [0.022, 0.024, 0.026] {
        sk.set_point(points[1], v(0.03, y)).unwrap();
        assert!(sk.solve().is_solved(), "spline's middle point at {y}");
    }
    off_by(&sk, 0.006);
    assert_eq!(sk.regions().len(), 1);
}

/// A slot saved before its spline sides were live's copies reads with `by_param` off (its sides pair by chord length).
#[test]
fn an_older_slot_offset_reads_without_by_param() {
    let k = ConstraintKind::Offset { reference: EntityId(1), curve: EntityId(2), master_ref: EntityId(3), master: EntityId(4), side: 1.0, by_param: false };
    let json = serde_json::to_string(&k).unwrap();
    assert!(!json.contains("by_param"), "{json}");
    assert_eq!(serde_json::from_str::<ConstraintKind>(&json).unwrap(), k);
}

/// Users type big changes: a slot on a spline follows its spline's points moved 6-30 mm in one step (an end 15 mm),
/// an end dragged 15 mm in one step, and a typed dimension that moves a point 10 mm.
#[test]
fn a_slot_on_a_spline_follows_a_big_move() {
    let mut sk = Sketch::new();
    let sp = sk.add_fit_spline(&[v(0.0, 0.0), v(0.03, 0.02), v(0.06, 0.0)]).unwrap();
    let (curves, caps) = sk.slot_chains(&[sp], 0.012).unwrap();
    sk.add_constraint(ConstraintKind::Diameter { curve: caps[0], value: 0.012 }).unwrap();
    assert!(sk.solve().is_solved());
    let sides: Vec<EntityId> = curves.iter().copied().filter(|c| sk.kind(*c) != Some(EntityKind::Arc)).collect();
    let off_by = |sk: &Sketch, w: f64| {
        let spline = sk.curve(sp).unwrap();
        for side in &sides {
            let c = sk.curve(*side).unwrap();
            let (a, b) = c.domain();
            for i in 0..=8 {
                let e = (spline.distance(c.point(a + (b - a) * i as f64 / 8.0)) - w).abs();
                assert!(e < 5e-5, "side {i}/8 off by {e} from {w}");
            }
        }
    };
    let Some(Geometry::FitSpline { points, .. }) = sk.entity(sp).map(|e| e.geometry.clone()) else { panic!() };
    for (k, to) in [(1, v(0.03, 0.026)), (0, v(0.0, 0.015)), (2, v(0.07, 0.01)), (1, v(0.03, -0.01))] {
        sk.set_point(points[k], to).unwrap();
        assert!(sk.solve().is_solved(), "the spline's point {k} moved to {to:?}");
        off_by(&sk, 0.006);
    }
    let to = sk.point(points[0]).unwrap() + v(0.0, 0.015);
    sk.begin_drag(&[(DragHandle::Point(points[0]), sk.point(points[0]).unwrap())]);
    assert!(sk.drag(&[(DragHandle::Point(points[0]), to)]).drag_solved, "an end dragged 15 mm in one step");
    assert!(sk.point(points[0]).unwrap().distance(to) < 1e-6);
    off_by(&sk, 0.006);
    assert!(sk.solve().is_solved());
    let dy = |sk: &Sketch| (sk.point(points[1]).unwrap().y - sk.point(points[0]).unwrap().y).abs();
    let d = sk.add_constraint(ConstraintKind::VerticalDistance { a: points[0], b: points[1], value: dy(&sk) }).unwrap();
    assert!(sk.solve().is_solved());
    sk.set_dimension_value(d, dy(&sk) - 0.01).unwrap();
    let want = dy(&sk) - 0.01;
    assert!(sk.solve().is_solved(), "typed 10 mm less");
    assert!((dy(&sk) - want).abs() < 1e-9, "{} for {want}", dy(&sk));
    off_by(&sk, 0.006);
    assert_eq!(sk.regions().len(), 1);
}

/// Live slot-on-arc: the Slot tool on a free arc builds it as on a line: the caps on their own centre points, 6
/// COINCIDENT, 4 TANGENT and 3 OFFSET (both sides from the arc, the start cap by the end cap's radius); only the end
/// cap carries the width, whose Ø then drives the whole slot.
#[test]
fn a_slot_on_an_arc_is_held_by_offsets_as_live() {
    let mut sk = Sketch::new();
    let a = sk.add_arc(v(0.0, 0.0), v(0.0227, 0.0), v(0.0, 0.0227));
    let before = sk.constraints().count();
    let (_, caps) = sk.slot_chains(&[a], 0.02).unwrap();
    assert_eq!(caps.len(), 1);
    let count = |sk: &Sketch, k: fn(&ConstraintKind) -> bool| sk.constraints().skip(before).filter(|c| k(&c.kind)).count();
    let kinds = (
        count(&sk, |k| matches!(k, ConstraintKind::Coincident { .. })),
        count(&sk, |k| matches!(k, ConstraintKind::Tangent { .. })),
        count(&sk, |k| matches!(k, ConstraintKind::Offset { .. })),
        count(&sk, |k| matches!(k, ConstraintKind::Equal { .. })),
    );
    assert_eq!(kinds, (6, 4, 3, 0), "(COINCIDENT, TANGENT, OFFSET, EQUAL)");
    let d = sk.add_constraint(ConstraintKind::Diameter { curve: caps[0], value: 0.02 }).unwrap();
    assert!(sk.solve().is_solved());
    let area = |sk: &Sketch, w: f64| {
        let (ro, ri) = (0.0227 + w / 2.0, 0.0227 - w / 2.0);
        let expect = std::f64::consts::PI / 4.0 * (ro * ro - ri * ri) + std::f64::consts::PI * w * w / 4.0;
        let regions = sk.regions();
        assert_eq!(regions.len(), 1);
        (regions[0].area() - expect).abs()
    };
    assert!(area(&sk, 0.02) < 1e-8, "20 mm wide");
    sk.set_dimension_value(d, 0.01).unwrap();
    assert!(sk.solve().is_solved());
    assert!(area(&sk, 0.01) < 1e-8, "Ø10 makes the whole slot 10 mm wide");
}

/// Live sp466-point-add s26: a through point added keeps the end derivatives (60.18, 60.18 / 60.18, -60.18); the tips
/// move in for them.
#[test]
fn a_through_point_added_keeps_the_end_derivatives() {
    let mut sk = Sketch::new();
    let s = sk.add_fit_spline_with_handles(&[v(0.0, 0.0), v(30.0892, 20.0595), v(60.1785, 0.0)]).unwrap();
    sk.set_fit_spline_end_derivatives(s, v(60.1785, 60.1785), v(60.1785, -60.1785)).unwrap();
    sk.insert_spline_point(s, v(15.0, 14.5)).unwrap();
    let (a, b) = sk.fit_spline_end_derivatives(s).unwrap();
    assert!(a.distance(v(60.1785, 60.1785)) < 1e-9 && b.distance(v(60.1785, -60.1785)) < 1e-9, "{a:?} {b:?}");
}

#[test]
fn spline_control_points_can_be_inserted() {
    let mut sk = Sketch::new();
    let s = sk.add_fit_spline(&[v(0.0, 0.0), v(5.0, 3.0), v(10.0, 0.0)]).unwrap();
    let c = sk.curve(s).unwrap();
    let (t0, t1) = c.domain();
    let mid = c.point(t0 + (t1 - t0) * 0.25);
    let p = sk.insert_spline_point(s, mid).unwrap();
    match &sk.entity(s).unwrap().geometry {
        Geometry::FitSpline { points, .. } => {
            assert_eq!(points.len(), 4);
            assert_eq!(points[1], p);
        }
        g => panic!("{g:?}"),
    }
    let b = sk.add_bspline(&[v(0.0, 0.0), v(5.0, 5.0), v(10.0, 0.0)], 2).unwrap();
    sk.insert_spline_point(b, v(7.5, 2.6)).unwrap();
    match &sk.entity(b).unwrap().geometry {
        Geometry::BSpline { control, degree, .. } => {
            assert_eq!(control.len(), 4);
            assert_eq!(*degree, 3);
        }
        g => panic!("{g:?}"),
    }
}

#[test]
fn copy_and_paste_sketch_entities() {
    let mut sk = Sketch::new();
    let r = sk.corner_rectangle(v(0.0, 0.0), v(4.0, 2.0));
    sk.add_constraint(ConstraintKind::Length { curve: r.curves[0], value: 4.0 }).unwrap();
    let other = sk.add_circle(v(10.0, 0.0), 1.0);
    let clip = sk.extract(&r.curves);
    assert!(clip.entity(other).is_none());
    assert_eq!(clip.entities().filter(|e| e.kind() == EntityKind::Line).count(), 4);
    // the 4 orientation constraints and the length dimension come along
    assert_eq!(clip.constraint_count(), 5);
    let before = sk.entity_count();
    let pasted = sk.paste(&clip, v(0.0, 5.0));
    assert_eq!(pasted.len(), 4);
    assert_eq!(sk.entity_count(), before + 8);
    assert!(sk.solve().is_solved());
    let c = sk.curve(pasted[0]).unwrap();
    assert!((c.start_point().y - 5.0).abs() < 1e-9 || (c.end_point().y - 5.0).abs() < 1e-9);
    // round trip through JSON (the clipboard format)
    let json = serde_json::to_string(&clip).unwrap();
    let back: Sketch = serde_json::from_str(&json).unwrap();
    assert_eq!(back.entity_count(), clip.entity_count());
}

#[test]
fn trimming_a_rectangle_side_keeps_the_other_sides() {
    let mut sk = Sketch::new();
    let r = sk.corner_rectangle(v(0.0, 0.0), v(4.0, 2.0));
    sk.trim(r.curves[2], v(1.0, 2.0)).unwrap();
    for (k, c) in r.curves.iter().enumerate() {
        assert_eq!(sk.entity(*c).is_some(), k != 2, "side {k}");
    }
    sk.trim(r.curves[0], v(1.0, 0.0)).unwrap();
    for (k, c) in r.curves.iter().enumerate() {
        assert_eq!(sk.entity(*c).is_some(), k % 2 == 1, "side {k} after the second trim");
    }
}

#[test]
fn trimming_rectangle_sides_off_the_line() {
    let mut sk = Sketch::new();
    let r = sk.corner_rectangle(v(-0.092, 0.0348), v(-0.0354, -0.00765));
    sk.solve();
    sk.trim(r.curves[2], v(-0.0779, 0.03593)).unwrap();
    sk.solve();
    sk.trim(r.curves[0], v(-0.0779, -0.006447)).unwrap();
    sk.solve();
    let alive: Vec<bool> = r.curves.iter().map(|c| sk.entity(*c).is_some()).collect();
    assert_eq!(alive, vec![false, true, false, true]);
}

#[test]
fn spline_tangent_handles_set_the_end_directions() {
    let mut sk = Sketch::new();
    let s = sk.add_fit_spline_with_handles(&[v(0.0, 0.0), v(5.0, 2.0), v(10.0, 0.0)]).unwrap();
    let (h0, h1) = sk.entity(s).unwrap().spline_handles().expect("handles");
    let c = sk.curve(s).unwrap();
    // the curve still interpolates its points
    assert!((c.start_point() - v(0.0, 0.0)).length() < 1e-9 && (c.end_point() - v(10.0, 0.0)).length() < 1e-9);
    // moving a handle turns the end tangent toward it
    sk.set_point(h0, v(0.0, 3.0)).unwrap();
    let c = sk.curve(s).unwrap();
    let (a, _) = c.domain();
    let t = c.tangent(a).normalize();
    assert!(t.x.abs() < 1e-6 && t.y > 0.99, "{t:?}");
    // a tangent constraint at the start uses the handle direction
    sk.set_point(h0, v(1.0, 1.5)).unwrap();
    let l = sk.add_line(v(-5.0, 0.0), v(0.0, 0.0));
    let (_, le) = sk.endpoints(l).unwrap();
    let (s0, _) = sk.endpoints(s).unwrap();
    sk.merge_points(le, s0).unwrap();
    sk.add_constraint(ConstraintKind::Tangent { a: l, b: s }).unwrap();
    let rep = sk.solve();
    assert!(rep.is_solved(), "{:?}", rep.status);
    let hp = sk.point(h0).unwrap();
    let sp = sk.point(s0).unwrap();
    let lc = sk.curve(l).unwrap();
    let ld = (lc.end_point() - lc.start_point()).normalize();
    assert!(ld.perp_dot((hp - sp).normalize()).abs() < 1e-6, "handle aligned with the line: {hp:?} {sp:?}");
    let _ = h1;
    // a point constrained on the spline follows the handled curve
    let p = sk.add_point(v(5.0, 3.0));
    sk.add_constraint(ConstraintKind::Coincident { a: p, b: s }).unwrap();
    assert!(sk.solve().is_solved());
    let c = sk.curve(s).unwrap();
    assert!(c.closest(sk.point(p).unwrap()).2 < 1e-6);
}


#[test]
fn bezier_degree_elevation_keeps_the_shape() {
    let mut sk = Sketch::new();
    let b = sk.add_bspline(&[v(0.0, 0.0), v(2.0, 4.0), v(6.0, 4.0), v(8.0, 0.0)], 3).unwrap();
    assert_eq!(sk.bezier_degree(b), Some(3));
    let before: Vec<DVec2> = (0..=10).map(|k| sk.curve(b).unwrap().point(k as f64 / 10.0)).collect();
    sk.set_bezier_degree(b, 5).unwrap();
    assert_eq!(sk.bezier_degree(b), Some(5));
    for (k, p) in before.iter().enumerate() {
        assert!((sk.curve(b).unwrap().point(k as f64 / 10.0) - *p).length() < 1e-9);
    }
    // back down: approximation, ends kept
    sk.set_bezier_degree(b, 3).unwrap();
    let c = sk.curve(b).unwrap();
    assert!((c.start_point() - v(0.0, 0.0)).length() < 1e-12 && (c.end_point() - v(8.0, 0.0)).length() < 1e-12);
    assert!((c.point(0.5) - before[5]).length() < 1e-6, "exact for an elevated cubic");
    assert!(sk.set_bezier_degree(b, 16).is_err());
}

#[test]
fn rho_dimension_sets_the_conic() {
    let mut sk = Sketch::new();
    let c = sk.add_conic(v(0.0, 0.0), v(5.0, 5.0), v(10.0, 0.0), 0.5).unwrap();
    let kind = ConstraintKind::Rho { conic: c, value: 0.0 };
    assert!((sk.measure_new(&kind).unwrap() - 0.5).abs() < 1e-12);
    let d = sk.add_constraint(ConstraintKind::Rho { conic: c, value: 0.3 }).unwrap();
    assert!(sk.solve().is_solved());
    assert!(matches!(sk.entity(c).unwrap().geometry, Geometry::Conic { rho, .. } if (rho - 0.3).abs() < 1e-12));
    sk.set_dimension_value(d, 0.8).unwrap();
    assert!(matches!(sk.entity(c).unwrap().geometry, Geometry::Conic { rho, .. } if (rho - 0.8).abs() < 1e-12));
    assert!(sk.set_dimension_value(d, 1.5).is_err());
}

#[test]
fn ellipse_quadrant_inference_and_constraint() {
    let mut sk = Sketch::new();
    let e = sk.add_ellipse(v(0.0, 0.0), v(4.0, 0.0), 2.0);
    let ctx = InferenceContext { snap_radius: 0.2, ..Default::default() };
    let r = infer(&sk, v(0.05, 1.95), &ctx);
    assert_eq!(r[0].kind, InferenceKind::Quadrant);
    assert_eq!(r[0].constraints, vec![AutoConstraint::QuadrantOf(e, false)]);
    sk.add_constraint(ConstraintKind::Fix { entity: e }).unwrap();
    let p = sk.add_point(v(0.3, 1.8));
    sk.add_constraint(ConstraintKind::Quadrant { point: p, ellipse: e, major: false }).unwrap();
    assert!(sk.solve().is_solved());
    let q = sk.point(p).unwrap();
    assert!(q.x.abs() < 1e-6 && (q.y.abs() - 2.0).abs() < 1e-6, "{q:?}");
}

#[test]
fn profile_inspector_finds_loose_ends_and_overlaps() {
    let mut sk = Sketch::new();
    let r = sk.corner_rectangle(v(0.0, 0.0), v(4.0, 2.0));
    assert!(sk.profile_issues().is_empty());
    sk.trim(r.curves[2], v(2.0, 2.0)).unwrap();
    let issues = sk.profile_issues();
    assert_eq!(issues.iter().filter(|i| i.message == "Unclosed loop").count(), 2);
    // a line lying on another
    sk.add_line(v(1.0, 0.0), v(3.0, 0.0));
    assert!(sk.profile_issues().iter().any(|i| i.message == "Overlapping"));
    // construction geometry is ignored
    let c = sk.add_line(v(10.0, 10.0), v(12.0, 10.0));
    sk.set_construction(c, true).unwrap();
    assert!(!sk.profile_issues().iter().any(|i| i.entities.contains(&c)));
}

#[test]
fn slot_around_a_chain_follows_it() {
    let mut sk = Sketch::new();
    let a = sk.add_point(v(0.0, 0.0));
    let b = sk.add_point(v(10.0, 0.0));
    let c = sk.add_point(v(10.0, 10.0));
    let l1 = sk.add_line_between(a, b).unwrap();
    let l2 = sk.add_line_between(b, c).unwrap();
    let (curves, caps) = sk.slot_chains(&[l1, l2], 2.0).unwrap();
    assert_eq!(caps.len(), 1, "as round one line, only the end cap takes the width (live2 hm1219-sktools2-slot s193)");
    assert!(sk.solve().is_solved());
    let regions = sk.regions();
    assert_eq!(regions.len(), 1, "one closed slot profile (the solid centerline dangles inside)");
    assert!(!sk.entity(l1).unwrap().construction && !sk.entity(l2).unwrap().construction, "centerline stays solid (live)");
    assert!(curves.len() >= 6);
    let arcs: Vec<_> = curves.iter().filter_map(|c| sk.entity(*c)).filter(|e| e.kind() == noshape_sketch::EntityKind::Arc).collect();
    assert!(arcs.len() == 3 && arcs.iter().all(|e| e.clockwise), "the caps and the corner stored clockwise (live2 hm1219-sktools2-slot s193)");
}

#[test]
fn linear_pattern_instances_follow_their_seed() {
    let mut sk = Sketch::new();
    let l = sk.add_line(v(0.0, 0.0), v(1.0, 0.0));
    let (s0, s1) = sk.endpoints(l).unwrap();
    let groups = sk.linear_pattern_groups(&[l], v(0.0, 2.0), 3).unwrap();
    let pts = |g: &Vec<EntityId>, sk: &Sketch| -> Vec<EntityId> { g.iter().copied().filter(|e| sk.kind(*e) == Some(EntityKind::Point)).collect() };
    let first = pts(&groups[0], &sk);
    for (k, g) in groups.iter().enumerate() {
        let ip = pts(g, &sk);
        for (j, seed) in [s0, s1].iter().enumerate() {
            if k == 0 && j == 0 {
                continue;
            }
            sk.add_constraint(ConstraintKind::PatternLink { seed: *seed, inst: ip[j], ref_seed: s0, ref_inst: first[0], k: (k + 1) as f64 }).unwrap();
        }
    }
    assert!(sk.solve().is_solved());
    // moving the seed end moves every instance end
    let rep = sk.drag(&[(DragHandle::Point(s1), v(1.5, 0.3))]);
    assert!(rep.is_solved(), "{:?}", rep.status);
    let top = pts(&groups[1], &sk);
    let p = sk.point(top[1]).unwrap();
    let q = sk.point(s1).unwrap();
    let step = sk.point(first[0]).unwrap() - sk.point(s0).unwrap();
    assert!(((p - q) - step * 2.0).length() < 1e-9, "{p:?} {q:?} {step:?}");
    assert!((q - v(1.5, 0.3)).length() < 1e-3, "the seed end followed the drag");
}

#[test]
fn circular_pattern_follows_seed_edits_and_center_drag() {
    let mut sk = Sketch::new();
    let line = sk.add_line(v(2.0, 1.0), v(3.0, 1.0));
    let (a, b) = sk.endpoints(line).unwrap();
    let groups = sk.circular_pattern_linked_groups(&[line], v(1.0, 1.0), 4, std::f64::consts::TAU).unwrap();
    let center = sk.constraints().find_map(|c| match c.kind {
        ConstraintKind::CircularPatternLink { center, .. } => Some(center),
        _ => None,
    }).unwrap();
    sk.add_constraint(ConstraintKind::Fix { entity: a }).unwrap();
    sk.add_constraint(ConstraintKind::Fix { entity: center }).unwrap();
    assert!(sk.solve().is_solved());
    let report = sk.drag(&[(DragHandle::Point(b), v(3.4, 1.6))]);
    assert!(report.is_solved(), "{report:?}");
    assert!((sk.point(b).unwrap() - v(3.4, 1.6)).length() < 1e-3);
    let check = |sk: &Sketch| {
        for (k, group) in groups.iter().enumerate() {
            let copy = group.iter().copied().find(|id| sk.kind(*id) == Some(EntityKind::Line)).unwrap();
            let (ca, cb) = sk.endpoints(copy).unwrap();
            let t = Transform::Rotate { center: sk.point(center).unwrap(), angle: std::f64::consts::FRAC_PI_2 * (k + 1) as f64 };
            assert!((sk.point(ca).unwrap() - t.apply(sk.point(a).unwrap())).length() < 1e-8);
            assert!((sk.point(cb).unwrap() - t.apply(sk.point(b).unwrap())).length() < 1e-8);
        }
    };
    check(&sk);
    let fix = sk.constraints().find(|c| matches!(c.kind, ConstraintKind::Fix { entity } if entity == center)).unwrap().id;
    sk.remove_constraint(fix).unwrap();
    sk.add_constraint(ConstraintKind::Fix { entity: b }).unwrap();
    let report = sk.drag(&[(DragHandle::Point(center), v(0.4, 0.7))]);
    assert!(report.is_solved(), "{report:?}");
    assert!((sk.point(center).unwrap() - v(0.4, 0.7)).length() < 1e-3);
    check(&sk);
}

/// The pattern alone keeps the copies' sizes: no Equal (live ui-parity sketch-circular-pattern-click-commit: one
/// CIRCULAR_PATTERN, no EQUAL).
#[test]
fn circular_pattern_keeps_circle_and_ellipse_sizes_linked() {
    let mut sk = Sketch::new();
    let circle = sk.add_circle(v(2.0, 0.0), 0.5);
    let ellipse = sk.add_ellipse(v(0.0, 3.0), v(1.0, 0.2), 0.4);
    let groups = sk.circular_pattern_linked_groups(&[circle, ellipse], DVec2::ZERO, 3, std::f64::consts::PI).unwrap();
    assert!(!sk.constraints().any(|c| matches!(c.kind, ConstraintKind::Equal { .. })));
    let radius = sk.add_constraint(ConstraintKind::Radius { curve: circle, value: 0.5 }).unwrap();
    let major = sk.add_constraint(ConstraintKind::EllipseRadius { ellipse, major: true, value: v(1.0, 0.2).length() }).unwrap();
    assert!(sk.solve().is_solved());
    sk.set_dimension_value(radius, 0.8).unwrap();
    sk.set_dimension_value(major, 1.8).unwrap();
    assert!(sk.solve().is_solved());
    for group in &groups {
        for id in group {
            match sk.curve(*id) {
                Some(Curve2::Circle { radius, .. }) => assert!((radius - 0.8).abs() < 1e-8),
                Some(Curve2::Ellipse { major, minor, .. }) => {
                    assert!((major.length() - 1.8).abs() < 1e-8);
                    let Some(Curve2::Ellipse { minor: seed_minor, .. }) = sk.curve(ellipse) else { unreachable!() };
                    assert!((minor - seed_minor).abs() < 1e-8);
                }
                _ => {}
            }
        }
    }
}

#[test]
fn removing_a_circular_pattern_drops_its_links_and_center() {
    let mut sk = Sketch::new();
    let p = sk.add_point(v(2.0, 0.0));
    let groups = sk.circular_pattern_linked_groups(&[p], DVec2::ZERO, 4, std::f64::consts::TAU).unwrap();
    assert!(sk.solve().is_solved());
    sk.remove_entities(&groups.into_iter().flatten().collect::<Vec<_>>());
    assert_eq!(sk.entity_count(), 1);
    assert_eq!(sk.constraint_count(), 0);
    assert_eq!(sk.point(p), Some(v(2.0, 0.0)));
}

#[test]
fn sketch_picking_prefers_a_movable_point_over_a_nearer_fixed_point() {
    let mut sk = Sketch::new();
    let fixed = sk.add_point(v(1.0, 1.0));
    let movable = sk.add_point(v(1.003, 1.0));
    sk.add_line(v(0.0, 1.0), v(2.0, 1.0));
    sk.add_constraint(ConstraintKind::Fix { entity: fixed }).unwrap();
    let report = sk.solve();
    assert_eq!(sk.pick(v(1.0, 1.0), 0.005), Some(fixed));
    assert_eq!(sk.pick_with_report(v(1.0, 1.0), 0.005, &report), Some(movable));
    assert_eq!(sk.pick_with_report(v(1.0, 1.0), 0.001, &report), Some(fixed));
    assert_eq!(sk.pick_with_report(v(4.0, 4.0), 0.005, &report), None);
}

#[test]
fn select_related_grows_tangent_chains_equal_sizes_and_parallels() {
    let mut sk = Sketch::new();
    let l1 = sk.add_line(v(0.0, 0.0), v(1.0, 0.0));
    let (_, e1) = sk.endpoints(l1).unwrap();
    let arc = sk.tangent_arc(e1, v(2.0, 1.0)).unwrap();
    let arc_end = *arc.points.last().unwrap();
    let up = sk.add_point(v(2.0, 2.0));
    let l2 = sk.add_line_between(arc_end, up).unwrap();
    let corner = sk.add_point(v(3.0, 2.0));
    let l3 = sk.add_line_between(up, corner).unwrap();
    let far = sk.add_line(v(5.0, 5.0), v(6.0, 5.0));
    let circle = sk.add_circle(v(8.0, 8.0), 1.0);
    let chain = sk.select_related(&[l1], RelatedSelection::TangentConnected);
    assert_eq!(chain.len(), 3, "{chain:?}");
    assert!(chain.contains(&arc.curves[0]) && chain.contains(&l2));
    assert!(!chain.contains(&l3), "the corner is not smooth");
    let equal = sk.select_related(&[l1, arc.curves[0]], RelatedSelection::EqualSize);
    assert!(equal.contains(&l3) && equal.contains(&far) && equal.contains(&l2), "unit-length lines: {equal:?}");
    assert!(equal.contains(&circle), "radius 1 like the arc");
    let parallel = sk.select_related(&[l1], RelatedSelection::Parallel);
    assert_eq!(parallel, vec![l1, l3, far]);
}

/// Live's slot (REST, qa5 sketch tools): 6 COINCIDENT, 4 TANGENT, 3 OFFSET
/// (+ the tool's DIAMETER on the end cap = 14). The width follows the one
/// dimension: both sides and the start cap move with it.
#[test]
fn slot_has_live_constraint_set_and_follows_its_width() {
    let mut sk = Sketch::new();
    let l = sk.add_line(v(0.0, 0.0), v(10.0, 0.0));
    let s = sk.slot_around(l, 2.0).unwrap();
    let count = |sk: &Sketch, name: &str| sk.constraints().filter(|c| c.kind.name() == name).count();
    assert_eq!((count(&sk, "Coincident"), count(&sk, "Tangent"), count(&sk, "Offset")), (6, 4, 3));
    let end_cap = s.curves[1];
    let dim = sk.add_constraint(ConstraintKind::Diameter { curve: end_cap, value: 2.0 }).unwrap();
    assert_eq!(sk.constraints().count(), 14);
    let rep = sk.solve();
    assert!(rep.is_solved() && rep.conflicting().is_empty(), "{rep:?}");
    assert_eq!(rep.dof, Some(4), "only the centerline is free");
    sk.set_dimension_value(dim, 4.0).unwrap();
    assert!(sk.solve().is_solved());
    for side in [s.curves[0], s.curves[2]] {
        let c = sk.curve(side).unwrap();
        assert!((c.start_point().y.abs() - 2.0).abs() < 1e-9 && (c.end_point().y.abs() - 2.0).abs() < 1e-9, "{c:?}");
    }
    let start_cap = sk.curve(s.curves[3]).unwrap();
    assert!(matches!(start_cap, Curve2::Arc { radius, center, .. } if (radius - 2.0).abs() < 1e-9 && center.length() < 1e-9), "{start_cap:?}");
    assert_eq!(sk.regions().len(), 1);
}

#[test]
fn corner_rectangle_width_edit_keeps_its_height() {
    // The corner rectangle's own constraints (Perpendicular top / left,
    // Parallel pairs, Horizontal top), as ops' e2e configurations drives it.
    // Regenerated with the new width (live probes 3, r1–r10, posted): it
    // keeps its lower-left corner and its height. Typed in the editor (live
    // 1785): the whole rectangle scales ×1.25 about its centre, or about its
    // corner Coincident with the Origin.
    for (constructive, origin) in [(true, false), (false, false), (false, true)] {
        let mut sk = Sketch::new();
        let r = sk.corner_rectangle(v(0.0, 0.0), v(40.0, 20.0));
        if origin {
            let o = sk.add_point(v(0.0, 0.0));
            sk.set_external(o, true).unwrap();
            sk.add_constraint(ConstraintKind::Coincident { a: r.points[0], b: o }).unwrap();
        }
        let bottom = r.curves[0];
        let d = sk.add_constraint(ConstraintKind::Length { curve: bottom, value: 40.0 }).unwrap();
        assert!(sk.solve().is_solved());
        sk.set_dimension_value(d, 50.0).unwrap();
        let opts = if constructive {
            SolveOptions { constructive: true, ..Default::default() }
        } else {
            assert!(sk.scale_for_edit(d));
            sk.dimension_edit_options(d)
        };
        assert!(sk.solve_with(&opts).is_solved());
        let at: Vec<DVec2> = r.points.iter().map(|p| sk.point(*p).unwrap()).collect();
        let want = match (constructive, origin) {
            (true, _) => [v(0.0, 0.0), v(50.0, 0.0), v(50.0, 20.0), v(0.0, 20.0)],
            (false, false) => [v(-5.0, -2.5), v(45.0, -2.5), v(45.0, 22.5), v(-5.0, 22.5)],
            (false, true) => [v(0.0, 0.0), v(50.0, 0.0), v(50.0, 25.0), v(0.0, 25.0)],
        };
        for (a, b) in at.iter().zip(want) {
            assert!((*a - b).length() < 1e-6, "constructive {constructive} origin {origin}: {at:?}");
        }
    }
}

#[test]
fn width_edit_with_other_dimensions_moves_the_far_side() {
    // Live probes 8 e1: a rectangle with width and height dimensioned isn't
    // scaled; the width typed anew in the editor moves its right side only.
    let mut sk = Sketch::new();
    let p = [v(10.0, 10.0), v(50.0, 10.0), v(50.0, 30.0), v(10.0, 30.0)];
    let pts: Vec<EntityId> = p.iter().map(|x| sk.add_point(*x)).collect();
    let l: Vec<EntityId> = (0..4).map(|i| sk.add_line_between(pts[i], pts[(i + 1) % 4]).unwrap()).collect();
    for (i, x) in l.iter().enumerate() {
        let k = if i % 2 == 0 { ConstraintKind::Horizontal { a: *x, b: None } } else { ConstraintKind::Vertical { a: *x, b: None } };
        sk.add_constraint(k).unwrap();
    }
    sk.add_constraint(ConstraintKind::Length { curve: l[1], value: 20.0 }).unwrap();
    let d = sk.add_constraint(ConstraintKind::Length { curve: l[0], value: 40.0 }).unwrap();
    assert!(sk.solve().is_solved());
    sk.set_dimension_value(d, 50.0).unwrap();
    assert!(!sk.scale_for_edit(d), "another dimension: no scaling");
    assert!(sk.solve_with(&sk.dimension_edit_options(d)).is_solved());
    let at: Vec<DVec2> = pts.iter().map(|x| sk.point(*x).unwrap()).collect();
    let want = [v(10.0, 10.0), v(60.0, 10.0), v(60.0, 30.0), v(10.0, 30.0)];
    for (a, b) in at.iter().zip(want) {
        assert!((*a - b).length() < 1e-6, "{at:?}");
    }
}

#[test]
fn slot_with_new_radius_and_centre_distance_keeps_its_top_line() {
    // Live fuzz s303 / s354 (regenerated with both values new): a slot with
    // a Horizontal bottom, its arcs Equal, the right arc's radius and the
    // centres' distance dimensioned. The free top line stays where it was
    // and grows from its left end; the arcs grow down from it.
    use std::f64::consts::FRAC_PI_2;
    let mut sk = Sketch::new();
    let bottom = sk.add_line(v(0.0, -5.0), v(30.0, -5.0));
    let right = sk.add_arc_angles(v(30.0, 0.0), 5.0, -FRAC_PI_2, FRAC_PI_2);
    let top = sk.add_line(v(30.0, 5.0), v(0.0, 5.0));
    let left = sk.add_arc_angles(v(0.0, 0.0), 5.0, FRAC_PI_2, 3.0 * FRAC_PI_2);
    let ends = |sk: &Sketch, e| sk.endpoints(e).unwrap();
    let centre = |sk: &Sketch, e| match sk.entity(e).map(|x| x.geometry.clone()) {
        Some(Geometry::Arc { center, .. }) => center,
        _ => unreachable!(),
    };
    let chain = [bottom, right, top, left];
    for i in 0..4 {
        let (a, b) = (chain[i], chain[(i + 1) % 4]);
        let (_, a_end) = ends(&sk, a);
        let (b_start, _) = ends(&sk, b);
        sk.add_constraint(ConstraintKind::Coincident { a: a_end, b: b_start }).unwrap();
        sk.add_constraint(ConstraintKind::Tangent { a, b }).unwrap();
    }
    sk.add_constraint(ConstraintKind::Equal { a: right, b: left }).unwrap();
    sk.add_constraint(ConstraintKind::Horizontal { a: bottom, b: None }).unwrap();
    let (lc, rc) = (centre(&sk, left), centre(&sk, right));
    sk.add_constraint(ConstraintKind::Distance { a: lc, b: rc, value: 36.0, mode: DistanceMode::Center }).unwrap();
    sk.add_constraint(ConstraintKind::Radius { curve: right, value: 6.0 }).unwrap();
    assert!(sk.solve_with(&SolveOptions { constructive: true, ..Default::default() }).is_solved());
    let (s, e) = ends(&sk, top);
    let at = [sk.point(s).unwrap(), sk.point(e).unwrap(), sk.point(lc).unwrap(), sk.point(rc).unwrap()];
    let want = [v(36.0, 5.0), v(0.0, 5.0), v(0.0, -1.0), v(36.0, -1.0)];
    for (a, b) in at.iter().zip(want) {
        assert!((*a - b).length() < 1e-6, "{at:?}");
    }
}

#[test]
fn a_tilted_rectangle_comes_onto_the_kept_one() {
    // Live probes 10 r6-k29 (fuzz s6 without its length): rectangle A
    // (its left side Vertical, its top Parallel to a separate line) stays;
    // rectangle B, drawn tilted, has its
    // sides Vertical / Horizontal, its top through A's top-left corner, its
    // right side Equal to A's left, its bottom Equal to A's top, and its
    // top-right 74.636 from A's top-left. B comes whole onto A.
    let mut sk = Sketch::new();
    let quad = |sk: &mut Sketch, p: [DVec2; 4]| -> Vec<EntityId> {
        let l: Vec<EntityId> = (0..4).map(|i| sk.add_line(p[i], p[(i + 1) % 4])).collect();
        for i in 0..4 {
            let (_, e) = sk.endpoints(l[i]).unwrap();
            let (s, _) = sk.endpoints(l[(i + 1) % 4]).unwrap();
            sk.add_constraint(ConstraintKind::Coincident { a: e, b: s }).unwrap();
        }
        l
    };
    // A: bottom, right, top, left (counter-clockwise).
    let a = quad(&mut sk, [v(59.551, 3.576), v(88.306, 3.576), v(88.306, 23.759), v(59.551, 23.759)]);
    let b = quad(&mut sk, [v(116.444, 1.658), v(150.007, -0.773), v(151.219, 15.965), v(117.656, 18.395)]);
    let level = sk.add_line(v(-0.91, -11.645), v(24.057, -11.645));
    sk.add_constraint(ConstraintKind::Parallel { a: a[2], b: level }).unwrap();
    sk.add_constraint(ConstraintKind::Vertical { a: a[3], b: None }).unwrap();
    sk.add_constraint(ConstraintKind::Vertical { a: b[1], b: None }).unwrap();
    sk.add_constraint(ConstraintKind::Horizontal { a: b[2], b: None }).unwrap();
    sk.add_constraint(ConstraintKind::Vertical { a: b[3], b: None }).unwrap();
    sk.add_constraint(ConstraintKind::Equal { a: a[3], b: b[1] }).unwrap();
    sk.add_constraint(ConstraintKind::Parallel { a: b[0], b: b[2] }).unwrap();
    sk.add_constraint(ConstraintKind::Equal { a: b[0], b: a[2] }).unwrap();
    let (a_top_left, _) = sk.endpoints(a[3]).unwrap();
    sk.add_constraint(ConstraintKind::Coincident { a: a_top_left, b: b[2] }).unwrap();
    sk.add_constraint(ConstraintKind::Parallel { a: a[3], b: b[1] }).unwrap();
    let (_, a_corner) = sk.endpoints(a[2]).unwrap();
    let (_, b_top_right) = sk.endpoints(b[1]).unwrap();
    sk.add_constraint(ConstraintKind::Distance { a: a_corner, b: b_top_right, value: 74.636, mode: DistanceMode::Center }).unwrap();
    let before: Vec<DVec2> = a.iter().map(|l| sk.point(sk.endpoints(*l).unwrap().0).unwrap()).collect();
    assert!(sk.solve_with(&SolveOptions { constructive: true, ..Default::default() }).is_solved());
    let starts = |sk: &Sketch, q: &[EntityId]| -> Vec<DVec2> { q.iter().map(|l| sk.point(sk.endpoints(*l).unwrap().0).unwrap()).collect() };
    let want_b = [v(105.432, 3.576), v(134.187, 3.576), v(134.187, 23.759), v(105.432, 23.759)];
    for (p, q) in starts(&sk, &a).iter().zip(&before).chain(starts(&sk, &b).iter().zip(&want_b)) {
        assert!((*p - *q).length() < 2e-3, "A {:?} B {:?}", starts(&sk, &a), starts(&sk, &b));
    }
}

#[test]
fn a_dragged_bolt_circle_hole_swings_the_pattern_about_the_next_hole() {
    // Live drag probes 9 g6: a Ø40 circle, three Ø6 holes 14 from its centre
    // (Equal, the first hole's and the big circle's radii dimensioned). The
    // top hole dragged to (3.0755, 16.1871): the next hole stays, the centre
    // swings about it and the last hole comes radially onto its circle.
    use std::f64::consts::{FRAC_PI_2, TAU};
    let mut sk = Sketch::new();
    let centre_of = |sk: &Sketch, c: EntityId| match sk.entity(c).unwrap().geometry {
        Geometry::Circle { center, .. } => center,
        _ => unreachable!(),
    };
    let big = sk.add_circle(v(0.0, 0.0), 20.0);
    let holes: Vec<EntityId> = (0..3).map(|i| sk.add_circle(DVec2::from_angle(FRAC_PI_2 + i as f64 * TAU / 3.0) * 14.0, 3.0)).collect();
    for h in &holes[1..] {
        sk.add_constraint(ConstraintKind::Equal { a: holes[0], b: *h }).unwrap();
    }
    sk.add_constraint(ConstraintKind::Radius { curve: big, value: 20.0 }).unwrap();
    sk.add_constraint(ConstraintKind::Radius { curve: holes[0], value: 3.0 }).unwrap();
    let c = centre_of(&sk, big);
    let hc: Vec<EntityId> = holes.iter().map(|h| centre_of(&sk, *h)).collect();
    for h in &hc {
        sk.add_constraint(ConstraintKind::Distance { a: c, b: *h, value: 14.0, mode: DistanceMode::Center }).unwrap();
    }
    assert!(sk.solve().is_solved());
    let rep = sk.drag(&[(DragHandle::Point(hc[0]), v(3.0755, 16.1871))]);
    assert!(rep.is_solved(), "{rep:?}");
    let got: Vec<DVec2> = [c, hc[0], hc[1], hc[2]].iter().map(|p| sk.point(*p).unwrap()).collect();
    let live = [v(-2.8875, 3.5205), v(3.0755, 16.1871), v(-12.1244, -7.0), v(8.5774, -4.5142)];
    for (p, q) in got.iter().zip(&live) {
        assert!((*p - *q).length() < 1e-3, "ours {got:?} live {live:?}");
    }
}

#[test]
fn a_slot_follows_its_centre_line_end_dragged_whole() {
    // Live sk38-slot-line-end-drag s48: a horizontal line (10,10)-(40,10) with a Ø20
    // slot on it; its end dragged to (45,25) carries the whole slot, the line kept level.
    let mut sk = Sketch::new();
    let mm = |x: f64, y: f64| v(x * 1e-3, y * 1e-3);
    let line = sk.add_line(mm(10.1885, 10.0508), mm(40.2033, 10.0508));
    sk.add_constraint(ConstraintKind::Horizontal { a: line, b: None }).unwrap();
    let (_, caps) = sk.slot_chains(&[line], 0.02).unwrap();
    let (_, end) = sk.endpoints(line).unwrap();
    let at_end = |c: &EntityId| sk.entity(*c).and_then(|e| e.center()).and_then(|p| sk.point(p)).is_some_and(|p| (p - mm(40.2033, 10.0508)).length() < 1e-9);
    let lead = caps.iter().copied().find(at_end).unwrap();
    sk.add_constraint(ConstraintKind::Diameter { curve: lead, value: 0.02 }).unwrap();
    for c in caps.iter().filter(|c| **c != lead) {
        sk.add_constraint(ConstraintKind::Equal { a: lead, b: *c }).unwrap();
    }
    assert!(sk.solve().is_solved());
    // Each step solves from the drag's start, as the app's.
    let h = |f: f64| [(DragHandle::Point(end), mm(40.2033 + 4.8189 * f, 10.0508 + 15.0074 * f))];
    let origin = sk.begin_drag(&h(0.0)).then(|| sk.clone());
    for k in 1..=16 {
        if let Some(o) = &origin {
            sk.restore_geometry(o);
        }
        let rep = sk.drag(&h(k as f64 / 16.0));
        assert!(rep.is_solved(), "step {k}: {:?}", rep.status);
    }
    let (s, e) = sk.endpoints(line).unwrap();
    let (s, e) = (sk.point(s).unwrap(), sk.point(e).unwrap());
    assert!((s - mm(10.1885, 25.0582)).length() < 1e-6 && (e - mm(45.0222, 25.0582)).length() < 1e-6, "{s:?} {e:?}");
}

#[test]
fn a_point_dragged_on_a_slots_round_end_takes_the_slot_as_live() {
    // Live hm1222-slotrim2 and hm1219-hooksnap s649: the Point's start, the pointer, the end's centre after.
    let mm = |x: f64, y: f64| v(x * 1e-3, y * 1e-3);
    for (far_x, from, to, centre) in [
        (56.4499, mm(31.3177, 49.6098), mm(15.1451, 9.5001), mm(14.6501, 19.4878)),
        (56.4499, mm(31.3177, 49.6098), mm(25.0582, 30.1525), mm(24.4388, 40.1333)),
        (56.4499, mm(31.3177, 49.6098), mm(31.3916, 40.0656), mm(40.0768, 45.0222)),
        (56.1745, mm(31.2488, 49.4738), mm(14.9396, 9.4592), mm(14.4410, 19.4468)),
    ] {
        let mut sk = Sketch::new();
        let line = sk.add_line(mm(40.2033, 45.0222), mm(far_x, 45.0222));
        sk.add_constraint(ConstraintKind::Horizontal { a: line, b: None }).unwrap();
        let slot = sk.slot_around(line, 0.02).unwrap();
        sk.add_constraint(ConstraintKind::Diameter { curve: slot.curves[1], value: 0.02 }).unwrap();
        let point = sk.add_point(from);
        sk.add_constraint(ConstraintKind::Coincident { a: point, b: slot.curves[3] }).unwrap();
        assert!(sk.solve().is_solved());
        // Each step solves from the drag's start, as the app's.
        let h = |f: f64| [(DragHandle::Point(point), from + (to - from) * f)];
        let origin = sk.begin_drag(&h(0.0)).then(|| sk.clone());
        for k in 1..=20 {
            if let Some(o) = &origin {
                sk.restore_geometry(o);
            }
            assert!(sk.drag(&h(k as f64 / 20.0)).is_solved(), "to {to:?}, step {k}");
        }
        let (near, far) = sk.endpoints(line).unwrap();
        let at = |p| sk.point(p).unwrap();
        assert!((at(point) - to).length() < 1e-9, "{:?}", at(point));
        assert!((at(near) - centre).length() < 2e-7, "to {to:?}: {:?}, live {centre:?}", at(near));
        assert!((at(far) - v(far_x * 1e-3, centre.y)).length() < 2e-7, "{:?}", at(far));
    }
}

#[test]
fn a_selection_dragged_by_its_point_on_a_slots_round_end_takes_the_slot_as_live() {
    // Live hm1219-hooksnap s649: two circles over the Origin selected with the Point move down by its 40.0146 mm.
    let mm = |x: f64, y: f64| v(x * 1e-3, y * 1e-3);
    let mut sk = Sketch::new();
    let line = sk.add_line(mm(40.2033, 45.0222), mm(56.1745, 45.0222));
    sk.add_constraint(ConstraintKind::Horizontal { a: line, b: None }).unwrap();
    let slot = sk.slot_around(line, 0.02).unwrap();
    sk.add_constraint(ConstraintKind::Diameter { curve: slot.curves[1], value: 0.02 }).unwrap();
    let (from, to) = (mm(31.2488, 49.4738), mm(14.9396, 9.4592));
    let point = sk.add_point(from);
    sk.add_constraint(ConstraintKind::Coincident { a: point, b: slot.curves[3] }).unwrap();
    let origin_point = sk.add_point(DVec2::ZERO);
    sk.add_constraint(ConstraintKind::Fix { entity: origin_point }).unwrap();
    let centres = [5.2323e-3, 9.0869e-3].map(|r| {
        let c = sk.add_circle(mm(0.0, 72.0080), r);
        let centre = sk.entity(c).unwrap().point_refs()[0];
        sk.add_constraint(ConstraintKind::Vertical { a: centre, b: Some(origin_point) }).unwrap();
        centre
    });
    assert!(sk.solve().is_solved());
    let h = |f: f64| std::iter::once((DragHandle::Point(point), from + (to - from) * f))
        .chain(centres.map(|c| (DragHandle::Point(c), mm(0.0, 72.0080) + (to - from) * f))).collect::<Vec<_>>();
    let origin = sk.begin_drag(&h(0.0)).then(|| sk.clone());
    for k in 1..=20 {
        if let Some(o) = &origin {
            sk.restore_geometry(o);
        }
        sk.drag(&h(k as f64 / 20.0));
    }
    let (near, far) = sk.endpoints(line).unwrap();
    let at = |p| sk.point(p).unwrap();
    assert!((at(point) - to).length() < 1e-6, "{:?}", at(point));
    assert!((at(near) - mm(14.4410, 19.4468)).length() < 1e-6 && (at(far) - mm(56.1745, 19.4468)).length() < 1e-6, "{:?} {:?}", at(near), at(far));
    assert!(centres.iter().all(|c| (at(*c) - mm(0.0, 31.9934)).length() < 1e-6), "{:?}", centres.map(at));
}

#[test]
fn a_dragged_slot_keeps_its_horizontal_bottom_level() {
    // Live drag probes 9 g4: a slot without dimensions (its bottom
    // Horizontal, its arcs Equal), the top line's start dragged up and out
    // in 25 steps: the bottom stays at its height (its end slides out with
    // the right arc), the arcs grow, the top follows the pointer.
    use std::f64::consts::FRAC_PI_2;
    let mut sk = Sketch::new();
    let bottom = sk.add_line(v(0.0, -6.0), v(30.0, -6.0));
    let right = sk.add_arc_angles(v(30.0, 0.0), 6.0, -FRAC_PI_2, FRAC_PI_2);
    let top = sk.add_line(v(30.0, 6.0), v(0.0, 6.0));
    let left = sk.add_arc_angles(v(0.0, 0.0), 6.0, FRAC_PI_2, 3.0 * FRAC_PI_2);
    let chain = [bottom, right, top, left];
    for i in 0..4 {
        let (a, b) = (chain[i], chain[(i + 1) % 4]);
        let (_, a_end) = sk.endpoints(a).unwrap();
        let (b_start, _) = sk.endpoints(b).unwrap();
        sk.add_constraint(ConstraintKind::Coincident { a: a_end, b: b_start }).unwrap();
        sk.add_constraint(ConstraintKind::Tangent { a, b }).unwrap();
    }
    sk.add_constraint(ConstraintKind::Equal { a: right, b: left }).unwrap();
    sk.add_constraint(ConstraintKind::Horizontal { a: bottom, b: None }).unwrap();
    assert!(sk.solve().is_solved());
    let (grab, _) = sk.endpoints(top).unwrap();
    for k in 1..=25 {
        let f = k as f64 / 25.0;
        assert!(sk.drag(&[(DragHandle::Point(grab), v(30.0 + 4.0 * f, 6.0 + 3.0 * f))]).is_solved());
    }
    let (s, e) = sk.endpoints(bottom).unwrap();
    for p in [s, e] {
        assert!((sk.point(p).unwrap().y + 6.0).abs() < 1e-6, "bottom {:?} {:?}", sk.point(s), sk.point(e));
    }
    assert!((sk.point(grab).unwrap() - v(34.0, 9.0)).length() < 1e-6);
}

#[test]
fn a_quad_side_equal_to_a_triangle_side_follows_its_corner_whole() {
    // Live fuzz s11, posted unsolved: an equilateral triangle (l1 20.621,
    // l2 = l1 = l3) and a quad whose l5 = l4 and l7 = l2. Live keeps l5, l4
    // grows along itself from their corner, l7 follows l4's moved end whole
    // and grows at its free start, l6 takes up the rest.
    let mut sk = Sketch::new();
    let pts = [
        (v(15.5648, 4.2244), v(-6.1147, 17.6617)),
        (v(-6.1147, 17.6617), v(-6.9141, -7.6995)),
        (v(-6.9141, -7.6995), v(15.5648, 4.2244)),
        (v(78.2501, 5.4463), v(66.0524, 13.3535)),
        (v(66.0524, 13.3535), v(52.3390, 3.5232)),
        (v(52.3390, 3.5232), v(63.7027, -9.1384)),
        (v(63.7027, -9.1384), v(78.2501, 5.4463)),
    ];
    let l: Vec<EntityId> = pts.iter().map(|(a, b)| sk.add_line(*a, *b)).collect();
    let ends = |sk: &Sketch, i: usize| sk.endpoints(l[i]).unwrap();
    for (a, b) in [(0, 1), (1, 2), (2, 0), (3, 4), (4, 5), (5, 6), (6, 3)] {
        let (e, s) = (ends(&sk, a).1, ends(&sk, b).0);
        sk.add_constraint(ConstraintKind::Coincident { a: e, b: s }).unwrap();
    }
    for (a, b) in [(0, 1), (2, 0), (1, 6), (4, 3)] {
        sk.add_constraint(ConstraintKind::Equal { a: l[a], b: l[b] }).unwrap();
    }
    let l3_start = ends(&sk, 2).0;
    sk.add_constraint(ConstraintKind::Coincident { a: l3_start, b: l[1] }).unwrap();
    sk.add_constraint(ConstraintKind::Length { curve: l[0], value: 20.621 }).unwrap();
    assert!(sk.solve_with(&SolveOptions { constructive: true, ..Default::default() }).is_solved());
    let got = [ends(&sk, 3).0, ends(&sk, 3).1, ends(&sk, 4).1, ends(&sk, 6).0].map(|p| sk.point(p).unwrap());
    let live = [v(80.2106, 4.1755), v(66.0524, 13.3535), v(52.3390, 3.5232), v(65.6481, -10.4245)];
    for (p, q) in got.iter().zip(&live) {
        assert!((*p - *q).length() < 2e-3, "ours {got:?} live {live:?}");
    }
}

#[test]
fn a_rectangle_with_a_circle_on_its_diagonal_grows_up_from_its_bottom() {
    // Live fuzz s485: a rectangle (H / V sides, width and height
    // dimensioned), a construction diagonal and a circle at its midpoint.
    // The height 20.266 -> 20.444: the bottom stays, the top goes up by the
    // whole change and the circle by half (the diagonal's end reads moved
    // through the top's corner; it isn't kept as it was).
    let mut sk = Sketch::new();
    let (x0, x1, y0, y1) = (-2.5976, 28.005, 5.8271, 26.0934);
    let c = [v(x0, y0), v(x1, y0), v(x1, y1), v(x0, y1)];
    let l: Vec<EntityId> = (0..4).map(|i| sk.add_line(c[i], c[(i + 1) % 4])).collect();
    let ends = |sk: &Sketch, i: EntityId| sk.endpoints(i).unwrap();
    for i in 0..4 {
        let (e, s) = (ends(&sk, l[i]).1, ends(&sk, l[(i + 1) % 4]).0);
        sk.add_constraint(ConstraintKind::Coincident { a: e, b: s }).unwrap();
        let kind = if i % 2 == 0 { ConstraintKind::Horizontal { a: l[i], b: None } } else { ConstraintKind::Vertical { a: l[i], b: None } };
        sk.add_constraint(kind).unwrap();
    }
    let diagonal = sk.add_line(c[0], c[2]);
    sk.entity_mut(diagonal).unwrap().construction = true;
    let (ds, de) = ends(&sk, diagonal);
    sk.add_constraint(ConstraintKind::Coincident { a: ds, b: ends(&sk, l[0]).0 }).unwrap();
    sk.add_constraint(ConstraintKind::Coincident { a: de, b: ends(&sk, l[2]).0 }).unwrap();
    let circle = sk.add_circle((c[0] + c[2]) * 0.5, 4.9698);
    let centre = match sk.entity(circle).unwrap().geometry {
        Geometry::Circle { center, .. } => center,
        _ => unreachable!(),
    };
    sk.add_constraint(ConstraintKind::Midpoint { point: centre, curve: diagonal }).unwrap();
    sk.add_constraint(ConstraintKind::Length { curve: l[0], value: 30.602602 }).unwrap();
    sk.add_constraint(ConstraintKind::Length { curve: l[1], value: 20.443754 }).unwrap();
    sk.add_constraint(ConstraintKind::Diameter { curve: circle, value: 9.300012 }).unwrap();
    assert!(sk.solve_with(&SolveOptions { constructive: true, ..Default::default() }).is_solved());
    let got = [ends(&sk, l[0]).0, ends(&sk, l[1]).1, centre].map(|p| sk.point(p).unwrap());
    let live = [v(-2.597643, 5.827106), v(28.004959, 26.27086), v(12.703658, 16.048983)];
    for (p, q) in got.iter().zip(&live) {
        assert!((*p - *q).length() < 2e-3, "ours {got:?} live {live:?}");
    }
}

#[test]
fn a_longer_chamfer_slides_its_ends_along_the_sides() {
    // Live fuzz s465: a rectangle with a 45° chamfer at its bottom-right
    // corner, the chamfer's length 6.757 -> 7.51: only the chamfer's ends
    // move, along the bottom and the right side; the outer box stays.
    let mut sk = Sketch::new();
    let (x0, x1, y0, y1) = (9.484914772801268, 39.92615074312081, -8.092778338134226, 14.262781702091216);
    let c = [v(x0, y0), v(35.14840455662541, y0), v(x1, -3.315032151638828), v(x1, y1), v(x0, y1)];
    let l: Vec<EntityId> = (0..5).map(|i| sk.add_line(c[i], c[(i + 1) % 5])).collect();
    let ends = |sk: &Sketch, i: EntityId| sk.endpoints(i).unwrap();
    for i in 0..5 {
        let (e, s) = (ends(&sk, l[i]).1, ends(&sk, l[(i + 1) % 5]).0);
        sk.add_constraint(ConstraintKind::Coincident { a: e, b: s }).unwrap();
    }
    sk.add_constraint(ConstraintKind::Horizontal { a: l[0], b: None }).unwrap();
    sk.add_constraint(ConstraintKind::Vertical { a: l[2], b: None }).unwrap();
    sk.add_constraint(ConstraintKind::Horizontal { a: l[3], b: None }).unwrap();
    sk.add_constraint(ConstraintKind::Vertical { a: l[4], b: None }).unwrap();
    sk.add_constraint(ConstraintKind::Angle { a: l[0], b: l[1], value: std::f64::consts::FRAC_PI_4 }).unwrap();
    sk.add_constraint(ConstraintKind::Length { curve: l[4], value: y1 - y0 }).unwrap();
    sk.add_constraint(ConstraintKind::Length { curve: l[3], value: x1 - x0 }).unwrap();
    sk.add_constraint(ConstraintKind::Length { curve: l[1], value: 7.509996366076509 }).unwrap();
    assert!(sk.solve_with(&SolveOptions { constructive: true, ..Default::default() }).is_solved());
    let got = [ends(&sk, l[0]).0, ends(&sk, l[0]).1, ends(&sk, l[1]).1, ends(&sk, l[2]).1].map(|p| sk.point(p).unwrap());
    let live = [v(9.484915, -8.092778), v(34.615782, -8.092778), v(39.926151, -2.782409), v(39.926151, 14.262782)];
    for (p, q) in got.iter().zip(&live) {
        assert!((*p - *q).length() < 2e-3, "ours {got:?} live {live:?}");
    }
}

#[test]
fn a_circle_tangent_to_two_splines_touches_them_along_their_length() {
    // SKETCH-TANGENT-SPLINE-CIRCLE (Onshape's public Spur Gear, its tooth
    // sketch as the FeatureScript host builds it): a root fillet circle
    // Tangent to the fixed root circle and to the two fixed involute fit
    // splines it isn't joined to touches the splines along their length
    // (r 0.5683 mm, on the gap's axis at x 11.818 mm), not at their ends'
    // normals (r 0.2864 mm before).
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/solve/spur-gear-fillet.json");
    let mut sk: Sketch = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
    // (The constraints as `add_constraint` makes them, hints and all.)
    let ids: Vec<ConstraintId> = sk.constraints().map(|c| c.id).collect();
    for id in ids {
        sk.recompute_hints(id).unwrap();
    }
    assert!(sk.solve().is_solved());
    let (centre, r) = sk
        .entities()
        .filter_map(|e| match sk.curve(e.id) {
            Some(Curve2::Circle { center, radius }) if radius < 0.005 => Some((center, radius)),
            _ => None,
        })
        .next()
        .unwrap();
    assert!((r * 1e3 - 0.5683).abs() < 1e-3 && (centre * 1e3 - v(11.8183, 0.0)).length() < 1e-3, "centre {:?} mm, r {} mm", centre * 1e3, r * 1e3);
}

/// The public Spur Gear's tooth sketch (createTooth: two involute fit
/// splines, the root circle, a fillet circle Tangent to all three) for
/// `teeth`, `module` and pitch diameter `pcd` (mm), solved: the fillet
/// circle's centre and radius (mm).
fn spur_gear_root_circle(teeth: f64, module: f64, pcd: f64) -> (DVec2, f64) {
    let mm = 1e-3;
    let pa = 20f64.to_radians();
    let (pcd, ded, add) = (pcd * mm, 1.25 * module * mm, module * mm);
    let base = pcd * pa.cos();
    let alpha = (pcd * pcd - base * base).sqrt() / base - pa;
    let beta = (360.0 / (4.0 * teeth)).to_radians() - alpha;
    let (mut inv1, mut inv2) = (Vec::new(), Vec::new());
    let mut t = 0.0;
    while t <= 2.0 {
        let (ca, sa) = ((t + beta).cos(), (t + beta).sin());
        let (cab, sab) = ((-beta - t).cos(), (-beta - t).sin());
        let (p1, p2) = if base >= pcd - 2.0 * ded && t == 0.0 {
            let r = pcd / 2.0 - ded;
            (v(r * ca, r * sa), v(r * cab, r * sab))
        } else {
            (v(base * 0.5 * (ca + t * sa), base * 0.5 * (sa - t * ca)), v(base * 0.5 * (cab - t * sab), base * 0.5 * (sab + t * cab)))
        };
        inv1.push(p1);
        inv2.push(p2);
        if p1.length() >= pcd / 2.0 + add {
            break;
        }
        t += 1.0 / 50.0;
    }
    let mut sk = Sketch::new();
    let s1 = sk.add_fit_spline(&inv1).unwrap();
    let s2 = sk.add_fit_spline(&inv2).unwrap();
    sk.add_circle(DVec2::ZERO, pcd / 2.0 + add);
    let dedendum = sk.add_circle(DVec2::ZERO, pcd / 2.0 - ded);
    let fillet = sk.add_circle(v(pcd / 2.0 - ded / 2.0, 0.0), 0.1 * mm);
    sk.set_construction(fillet, true).unwrap();
    for e in [dedendum, s1, s2] {
        sk.add_constraint(ConstraintKind::Fix { entity: e }).unwrap();
    }
    for e in [dedendum, s1, s2] {
        sk.add_constraint(ConstraintKind::Tangent { a: fillet, b: e }).unwrap();
    }
    assert!(sk.solve().is_solved());
    match sk.curve(fillet) {
        Some(Curve2::Circle { center, radius }) => (center / mm, radius / mm),
        c => panic!("{c:?}"),
    }
}

/// SKETCH-TANGENT-SPLINE-CIRCLE: the gear's root circles as live's: the
/// defaults, live 1830's REST-made 40 teeth / module 2 that kept the 25 mm
/// pitch (live's root fillet r 0.166393 = 2/3 of 0.2495895; the contact near
/// the spline's start used to step past it and stick: r 1.3237 unsolved),
/// and live 1861's at an 80 mm pitch.
#[test]
fn spur_gear_root_circles_as_live() {
    let (c, r) = spur_gear_root_circle(25.0, 1.0, 25.0);
    assert!((r - 0.5683).abs() < 1e-3, "25 teeth, module 1: centre {c} mm, r {r} mm");
    let (c, r) = spur_gear_root_circle(40.0, 2.0, 25.0);
    assert!((r - 0.2495895).abs() < 1e-6 && c.y.abs() < 1e-9, "40 teeth, module 2, pitch Ø25: centre {c} mm, r {r} mm");
    let (c, r) = spur_gear_root_circle(40.0, 2.0, 80.0);
    assert!((r - 1.06204944).abs() < 1e-5 && (c - v(38.56204944, 0.0)).length() < 1e-5, "40 teeth, module 2: centre {c} mm, r {r} mm");
}

/// A fit spline takes Onshape's stored end derivatives (per unit of its 0–1
/// centripetal parameter, live 1777): the curve's ends have exactly them, with
/// or without handles before (SKETCH-SPLINE-END-DERIVATIVES; dx's
/// cf-curve-pattern-normal Sketch 2: (-0.304, 0) and (-0.242, 0) m).
#[test]
fn a_fit_spline_takes_onshapes_end_derivatives() {
    let pts = [v(0.0, 0.0), v(0.04, 0.03), v(0.09, 0.01)];
    let (d0, d1) = (v(-0.304, 0.0), v(-0.242, 0.0));
    for with_handles in [false, true] {
        let mut sk = Sketch::new();
        let s = if with_handles { sk.add_fit_spline_with_handles(&pts) } else { sk.add_fit_spline(&pts) }.unwrap();
        sk.set_fit_spline_end_derivatives(s, d0, d1).unwrap();
        let Some(Curve2::Nurbs(nb)) = sk.curve(s) else { panic!("not a NURBS") };
        let (a, b) = nb.domain();
        let ends = (nb.eval_ders(a)[1] * (b - a), nb.eval_ders(b)[1] * (b - a));
        assert!((ends.0 - d0).length() < 1e-9 && (ends.1 - d1).length() < 1e-9, "{ends:?}");
        assert!((nb.eval_ders(a)[0] - pts[0]).length() < 1e-12 && (nb.eval_ders(b)[0] - pts[2]).length() < 1e-12);
        // Read back as Onshape stores them (the ui-parity state's derivatives).
        let (r0, r1) = sk.fit_spline_end_derivatives(s).unwrap();
        assert!((r0 - d0).length() < 1e-12 && (r1 - d1).length() < 1e-12, "{r0:?} {r1:?}");
    }
    let mut sk = Sketch::new();
    let line = sk.add_line(v(0.0, 0.0), v(0.01, 0.0));
    assert_eq!(sk.fit_spline_end_derivatives(line), None);
    assert!(sk.set_fit_spline_end_derivatives(line, d0, d1).is_err());
}

/// A drawn fit spline reports live's end derivatives: natural ends on its centripetal parameter (live
/// spline-escape-after-two-points: the chord at both ends; spline-four-points-dblclick: (60.72, 75.75), (60.44, 75.94)).
#[test]
fn a_drawn_fit_spline_reports_lives_end_derivatives() {
    let mm = |x: f64, y: f64| v(x * 1e-3, y * 1e-3);
    let cases: [(&[DVec2], DVec2, DVec2); 2] = [
        (&[mm(0.0, 0.0), mm(20.0673, 15.0835)], mm(20.0673, 15.0835), mm(20.0673, 15.0835)),
        (&[mm(0.0, 0.0), mm(20.1866, 15.1523), mm(39.8231, 0.0), mm(59.9088, 15.1926)], mm(60.7232, 75.7504), mm(60.4415, 75.9356)),
    ];
    for (pts, d0, d1) in cases {
        let mut sk = Sketch::new();
        let s = sk.add_fit_spline_with_handles(pts).unwrap();
        let (r0, r1) = sk.fit_spline_end_derivatives(s).unwrap();
        assert!((r0 - d0).length() < 0.01e-3 && (r1 - d1).length() < 0.01e-3, "{r0:?} {r1:?}");
    }
}

/// Live 2022: a free line's length set anew moves its start (the first click) and keeps its end, in all four
/// directions, by its dimension once the sketch has another one (its lines B2, C2, D2; and A in the typed box).
#[test]
fn a_free_lines_new_length_moves_its_start() {
    let cases = [
        ((20.13, 20.27), (39.968, 24.36), (25.276, 21.335)),
        ((39.968, 30.195), (20.13, 34.279), (34.822, 31.255)),
        ((-39.968, -19.692), (-20.13, -15.608), (-34.822, -18.633)),
        ((-20.13, -29.612), (-39.968, -25.819), (-25.235, -28.636)),
    ];
    for (a, b, want) in cases {
        let mut sk = Sketch::new();
        let q0 = sk.add_point(v(100.0, 100.0));
        let q1 = sk.add_point(v(120.0, 100.0));
        let other = sk.add_line_between(q0, q1).unwrap();
        sk.add_constraint(ConstraintKind::Length { curve: other, value: 20.0 }).unwrap();
        let (p0, p1) = (sk.add_point(v(a.0, a.1)), sk.add_point(v(b.0, b.1)));
        let l = sk.add_line_between(p0, p1).unwrap();
        let d = sk.add_constraint(ConstraintKind::Length { curve: l, value: (v(b.0, b.1) - v(a.0, a.1)).length() }).unwrap();
        assert!(sk.solve().is_solved());
        sk.set_dimension_value(d, 15.0).unwrap();
        assert!(!sk.scale_for_edit(d), "the sketch has a dimension: no scaling");
        assert!(sk.solve_with(&sk.free_line_edit_options(d).expect("a free line")).is_solved());
        assert!((sk.point(p1).unwrap() - v(b.0, b.1)).length() < 1e-9, "the end stays");
        // (Live's clicks to 0.001-0.006 mm: line A reads 20.27 in its typed-box table, 20.276 in its Dimension run.)
        assert!((sk.point(p0).unwrap() - v(want.0, want.1)).length() < 5e-3, "start {:?}, live {want:?}", sk.point(p0).unwrap());
    }
}

/// Live2 hm1228-sk-slotside2 s105: a line drawn Parallel to a sized level line and joined to nothing, 39.928 -> 40: its
/// start moves, its end and the other line stay.
#[test]
fn a_line_parallel_to_another_keeps_its_end_when_sized() {
    let mut sk = Sketch::new();
    let (q0, q1) = (sk.add_point(v(-59.8559, -19.964)), sk.add_point(v(-99.8559, -19.964)));
    let other = sk.add_line_between(q0, q1).unwrap();
    sk.add_constraint(ConstraintKind::Horizontal { a: other, b: None }).unwrap();
    sk.add_constraint(ConstraintKind::Length { curve: other, value: 40.0 }).unwrap();
    let (p0, p1) = (sk.add_point(v(-49.8411, 52.1817)), sk.add_point(v(-9.9131, 52.1817)));
    let l = sk.add_line_between(p0, p1).unwrap();
    sk.add_constraint(ConstraintKind::Parallel { a: other, b: l }).unwrap();
    let d = sk.add_constraint(ConstraintKind::Length { curve: l, value: 39.928 }).unwrap();
    assert!(sk.solve().is_solved());
    sk.set_dimension_value(d, 40.0).unwrap();
    assert!(!sk.scale_for_edit(d), "the other line is sized: no scaling");
    assert!(sk.solve_with(&sk.free_line_edit_options(d).expect("free but for its Parallel")).is_solved());
    for (got, want) in [(p0, v(-49.9131, 52.1817)), (p1, v(-9.9131, 52.1817)), (q0, v(-59.8559, -19.964)), (q1, v(-99.8559, -19.964))] {
        assert!((sk.point(got).unwrap() - want).length() < 1e-6, "{:?}, live {want:?}", sk.point(got).unwrap());
    }
}

/// Live line-length-edit-end-1201 (e), sk39-paste-then-edit-original s71: a horizontal line 5.2393 .. 35.2393 (its
/// own Horizontal and 30) with a pasted copy (its own 30) above it: the original's 40 moves its start by the whole 10
/// (-4.7607), its end kept; the copy unchanged.
#[test]
fn a_pasted_horizontal_lines_original_retyped_moves_its_start() {
    let mut sk = Sketch::new();
    let line = |sk: &mut Sketch, y: f64| {
        let (p0, p1) = (sk.add_point(v(5.2393, y)), sk.add_point(v(35.2393, y)));
        let l = sk.add_line_between(p0, p1).unwrap();
        sk.add_constraint(ConstraintKind::Horizontal { a: l, b: None }).unwrap();
        (p0, p1, sk.add_constraint(ConstraintKind::Length { curve: l, value: 30.0 }).unwrap())
    };
    let (p0, p1, d) = line(&mut sk, 5.0943);
    let (q0, q1, _) = line(&mut sk, 30.0148);
    assert!(sk.solve().is_solved());
    sk.set_dimension_value(d, 40.0).unwrap();
    assert!(!sk.scale_for_edit(d), "the copy's 30 too: no scaling");
    assert!(sk.solve_with(&sk.free_line_edit_options(d).expect("free but for its own Horizontal")).is_solved());
    for (got, want) in [(p0, v(-4.7607, 5.0943)), (p1, v(35.2393, 5.0943)), (q0, v(5.2393, 30.0148)), (q1, v(35.2393, 30.0148))] {
        assert!((sk.point(got).unwrap() - want).length() < 1e-6, "{:?}, live {want:?}", sk.point(got).unwrap());
    }
}

/// Live 2022 (8): two free lines of 18.543 and 20.254 mm, the first dimensioned to 15: the sketch's first dimension
/// scales the whole sketch, the other line too (16.384 mm), about the centre of the box of all its geometry.
#[test]
fn a_sketchs_first_dimension_scales_all_of_it() {
    let mut sk = Sketch::new();
    let pts = [v(20.13, 20.268), v(38.4, 23.4), v(21.0, 34.271), v(39.968, 30.0)];
    let ids: Vec<EntityId> = pts.iter().map(|p| sk.add_point(*p)).collect();
    let first = sk.add_line_between(ids[0], ids[1]).unwrap();
    sk.add_line_between(ids[2], ids[3]).unwrap();
    let len = (pts[1] - pts[0]).length();
    let d = sk.add_constraint(ConstraintKind::Length { curve: first, value: len }).unwrap();
    assert!(sk.solve().is_solved());
    sk.set_dimension_value(d, 15.0).unwrap();
    assert!(sk.scale_for_edit(d));
    assert!(sk.solve_with(&sk.dimension_edit_options(d)).is_solved());
    let (k, c) = (15.0 / len, v((20.13 + 39.968) / 2.0, (20.268 + 34.271) / 2.0));
    for (id, p) in ids.iter().zip(pts) {
        assert!((sk.point(*id).unwrap() - (c + (p - c) * k)).length() < 1e-6, "{:?}", sk.point(*id).unwrap());
    }
}

/// Live skdim18-typed-variable-expr: a corner rectangle (59.923,0)-(89.823,20.381), its corner on the x axis
/// (Horizontal to the origin); its width 29.9 -> 60 (`#width * 2`), the sketch's first dimension, scales it ×2.0067
/// about the origin: (120.246,0)-(180.246,40.898).
#[test]
fn a_sketchs_first_length_scales_it_about_the_origin_it_is_tied_to() {
    let mut sk = Sketch::new();
    let origin = sk.add_point(v(0.0, 0.0));
    sk.entity_mut(origin).unwrap().external = true;
    let (x0, x1, y1) = (59.9227, 89.8228, 20.3807);
    let p: Vec<EntityId> = [v(x0, 0.0), v(x1, 0.0), v(x1, y1), v(x0, y1)].iter().map(|q| sk.add_point(*q)).collect();
    let l: Vec<EntityId> = (0..4).map(|i| sk.add_line_between(p[i], p[(i + 1) % 4]).unwrap()).collect();
    sk.add_constraint(ConstraintKind::Horizontal { a: l[0], b: None }).unwrap();
    sk.add_constraint(ConstraintKind::Parallel { a: l[0], b: l[2] }).unwrap();
    sk.add_constraint(ConstraintKind::Parallel { a: l[1], b: l[3] }).unwrap();
    sk.add_constraint(ConstraintKind::Perpendicular { a: l[0], b: l[1] }).unwrap();
    sk.add_constraint(ConstraintKind::Horizontal { a: p[0], b: Some(origin) }).unwrap();
    let d = sk.add_constraint(ConstraintKind::Length { curve: l[0], value: x1 - x0 }).unwrap();
    assert!(sk.solve().is_solved());
    sk.set_dimension_value(d, 60.0).unwrap();
    assert!(sk.scale_for_edit(d));
    assert!(sk.solve_with(&sk.dimension_edit_options(d)).is_solved());
    for (q, want) in p.iter().zip([v(120.246, 0.0), v(180.246, 0.0), v(180.246, 40.8977), v(120.246, 40.8977)]) {
        assert!((sk.point(*q).unwrap() - want).length() < 2e-3, "{:?}, live {want:?}", sk.point(*q).unwrap());
    }
}

/// Live sk34-fixed-corner-first-dim: a free rectangle (10.19,10.05)-(40.2,30.15), its bottom left corner Fixed; its
/// bottom 30.01 -> 50, the sketch's first dimension, scales it ×1.666 about the fixed corner: (10.19,10.05)-(60.19,43.54).
#[test]
fn a_sketchs_first_dimension_scales_it_about_its_fixed_corner() {
    let mut sk = Sketch::new();
    let (x0, y0, x1, y1) = (10.19, 10.05, 40.2, 30.15);
    let p: Vec<EntityId> = [v(x0, y0), v(x1, y0), v(x1, y1), v(x0, y1)].iter().map(|q| sk.add_point(*q)).collect();
    let l: Vec<EntityId> = (0..4).map(|i| sk.add_line_between(p[i], p[(i + 1) % 4]).unwrap()).collect();
    sk.add_constraint(ConstraintKind::Horizontal { a: l[0], b: None }).unwrap();
    sk.add_constraint(ConstraintKind::Parallel { a: l[0], b: l[2] }).unwrap();
    sk.add_constraint(ConstraintKind::Parallel { a: l[1], b: l[3] }).unwrap();
    sk.add_constraint(ConstraintKind::Perpendicular { a: l[0], b: l[1] }).unwrap();
    sk.add_constraint(ConstraintKind::Fix { entity: p[0] }).unwrap();
    let d = sk.add_constraint(ConstraintKind::Length { curve: l[0], value: x1 - x0 }).unwrap();
    assert!(sk.solve().is_solved());
    sk.set_dimension_value(d, 50.0).unwrap();
    assert!(sk.scale_for_edit(d));
    assert!(sk.solve_with(&sk.dimension_edit_options(d)).is_solved());
    for (q, want) in p.iter().zip([v(10.19, 10.05), v(60.19, 10.05), v(60.19, 43.54), v(10.19, 43.54)]) {
        assert!((sk.point(*q).unwrap() - want).length() < 0.02, "{:?}, live {want:?}", sk.point(*q).unwrap());
    }
}

/// Live sk34-line-and-circle-dims: a free line (10.19,10.05)-(40.2,25.2) and a free circle (60.03,15.01) r7.99; the
/// circle's diameter 20, the first dimension, scales both ×1.2516 about their joint box (the circle's rim included);
/// the line's length 50 after moves only the line's start.
#[test]
fn a_first_diameter_scales_a_line_beside_it_about_the_joint_box() {
    let mut sk = Sketch::new();
    let (a, b) = (sk.add_point(v(10.19, 10.05)), sk.add_point(v(40.2, 25.2)));
    let line = sk.add_line_between(a, b).unwrap();
    let circle = sk.add_circle(v(60.03, 15.01), 7.99);
    let d = sk.add_constraint(ConstraintKind::Diameter { curve: circle, value: 15.98 }).unwrap();
    assert!(sk.solve().is_solved());
    sk.set_dimension_value(d, 20.0).unwrap();
    assert!(sk.scale_for_edit(d));
    assert!(sk.solve_with(&sk.dimension_edit_options(d)).is_solved());
    let cc = match sk.entity(circle).unwrap().geometry {
        Geometry::Circle { center, .. } => center,
        _ => unreachable!(),
    };
    for (got, want) in [(sk.point(a).unwrap(), v(2.89, 8.52)), (sk.point(b).unwrap(), v(40.48, 27.49)), (sk.point(cc).unwrap(), v(65.31, 14.73))] {
        assert!((got - want).length() < 0.03, "{got:?}, live {want:?}");
    }
    let len = (sk.point(b).unwrap() - sk.point(a).unwrap()).length();
    let l = sk.add_constraint(ConstraintKind::Length { curve: line, value: len }).unwrap();
    sk.set_dimension_value(l, 50.0).unwrap();
    assert!(!sk.scale_for_edit(l));
    assert!(sk.solve_with(&sk.free_line_edit_options(l).expect("a free line")).is_solved());
    for (got, want) in [(sk.point(a).unwrap(), v(-4.16, 4.96)), (sk.point(b).unwrap(), v(40.48, 27.49)), (sk.point(cc).unwrap(), v(65.31, 14.73))] {
        assert!((got - want).length() < 0.03, "{got:?}, live {want:?}");
    }
}

/// Live sk34-origin-distance-then-width: a free rectangle (10.19,10.05)-(40.2,30.15); the origin to its left side
/// 10.19 -> 20, the first dimension, scales it ×1.9627 about the origin across the side and about the box's middle
/// along it: (20,0.37)-(78.92,39.83).
#[test]
fn a_first_distance_from_the_origin_to_a_side_scales_about_the_origin_across_it() {
    let mut sk = Sketch::new();
    let origin = sk.add_point(v(0.0, 0.0));
    sk.entity_mut(origin).unwrap().external = true;
    let (x0, y0, x1, y1) = (10.19, 10.05, 40.2, 30.15);
    let p: Vec<EntityId> = [v(x0, y0), v(x1, y0), v(x1, y1), v(x0, y1)].iter().map(|q| sk.add_point(*q)).collect();
    let l: Vec<EntityId> = (0..4).map(|i| sk.add_line_between(p[i], p[(i + 1) % 4]).unwrap()).collect();
    sk.add_constraint(ConstraintKind::Horizontal { a: l[0], b: None }).unwrap();
    sk.add_constraint(ConstraintKind::Parallel { a: l[0], b: l[2] }).unwrap();
    sk.add_constraint(ConstraintKind::Parallel { a: l[1], b: l[3] }).unwrap();
    sk.add_constraint(ConstraintKind::Perpendicular { a: l[0], b: l[1] }).unwrap();
    let d = sk.add_constraint(ConstraintKind::Distance { a: origin, b: l[3], value: x0, mode: Default::default() }).unwrap();
    assert!(sk.solve().is_solved());
    sk.set_dimension_value(d, 20.0).unwrap();
    assert!(sk.scale_for_edit(d));
    assert!(sk.solve_with(&sk.dimension_edit_options(d)).is_solved());
    for (q, want) in p.iter().zip([v(20.0, 0.37), v(78.92, 0.37), v(78.92, 39.83), v(20.0, 39.83)]) {
        assert!((sk.point(*q).unwrap() - want).length() < 0.03, "{:?}, live {want:?}", sk.point(*q).unwrap());
    }
}

/// Live skdim18-point-origin-previews: a free line's end dimensioned to the origin horizontally, 9.978 -> 12, the
/// sketch's first dimension: the line scales ×1.2027 about the origin's x and its own middle height.
#[test]
fn a_sketchs_first_horizontal_distance_to_the_origin_scales_it() {
    let mut sk = Sketch::new();
    let origin = sk.add_point(v(0.0, 0.0));
    sk.entity_mut(origin).unwrap().external = true;
    let (a, b) = (sk.add_point(v(9.9777, 10.5301)), sk.add_point(v(39.9344, 25.2819)));
    sk.add_line_between(a, b).unwrap();
    let d = sk.add_constraint(ConstraintKind::HorizontalDistance { a, b: origin, value: 9.9777 }).unwrap();
    assert!(sk.solve().is_solved());
    sk.set_dimension_value(d, 12.0).unwrap();
    assert!(sk.scale_for_edit(d));
    assert!(sk.solve_with(&sk.dimension_edit_options(d)).is_solved());
    for (q, want) in [(a, v(12.0, 9.0351)), (b, v(48.0286, 26.7769))] {
        assert!((sk.point(q).unwrap() - want).length() < 2e-3, "{:?}, live {want:?}", sk.point(q).unwrap());
    }
}

/// Live skdim18-arc-and-circle-kinds: a 3-point arc on the x axis (its ends Horizontal to the origin, its centre their
/// midpoint) and a free circle; the arc's radius 9.913 -> 12, the sketch's first dimension, scales both ×1.2105 about
/// the origin. A fillet's radius scales nothing (live SK5).
#[test]
fn a_sketchs_first_radius_scales_all_of_it() {
    let mut sk = Sketch::new();
    let origin = sk.add_point(v(0.0, 0.0));
    sk.entity_mut(origin).unwrap().external = true;
    let arc = sk.add_arc(v(20.1017, 0.0), v(30.0148, 0.0), v(10.1885, 0.0));
    let Some(Geometry::Arc { center, start, end }) = sk.entity(arc).map(|e| e.geometry.clone()) else { panic!() };
    for p in [start, end] {
        sk.add_constraint(ConstraintKind::Horizontal { a: p, b: Some(origin) }).unwrap();
    }
    sk.add_constraint(ConstraintKind::MidpointOf { point: center, a: start, b: end }).unwrap();
    let circle = sk.add_circle(v(50.1165, 5.0943), 6.058);
    let d = sk.add_constraint(ConstraintKind::Radius { curve: arc, value: 9.9131 }).unwrap();
    assert!(sk.solve().is_solved());
    sk.set_dimension_value(d, 12.0).unwrap();
    assert!(sk.scale_for_edit(d));
    assert!(sk.solve_with(&sk.dimension_edit_options(d)).is_solved());
    for (p, want) in [(center, v(24.3333, 0.0)), (start, v(36.3333, 0.0)), (end, v(12.3333, 0.0))] {
        assert!((sk.point(p).unwrap() - want).length() < 2e-3, "{:?}, live {want:?}", sk.point(p).unwrap());
    }
    let Some(Geometry::Circle { center: c, radius }) = sk.entity(circle).map(|e| e.geometry.clone()) else { panic!() };
    assert!((sk.point(c).unwrap() - v(60.6667, 6.1667)).length() < 2e-3 && (radius - 7.3333).abs() < 2e-3, "{:?} r {radius}", sk.point(c));

    let mut sk = Sketch::new();
    let l = sk.add_line(v(0.0, 0.0), v(20.0, 0.0));
    let fillet = sk.add_arc(v(20.0, 5.0), v(20.0, 0.0), v(25.0, 5.0));
    sk.add_constraint(ConstraintKind::Tangent { a: l, b: fillet }).unwrap();
    let d = sk.add_constraint(ConstraintKind::Radius { curve: fillet, value: 5.0 }).unwrap();
    sk.set_dimension_value(d, 8.0).unwrap();
    assert!(!sk.scale_for_edit(d), "a fillet's radius scales nothing");
}

/// Live b33-dim-boss-zero-width: a corner rectangle's bottom side, the sketch's first dimension, 19.91 -> 0 scales
/// nothing: the side's start stays and the rectangle collapses onto its left side (x 10.1326).
#[test]
fn a_first_dimension_of_zero_keeps_the_lines_start() {
    let mut sk = Sketch::new();
    let (x0, x1, y0, y1) = (10.1326, 30.0423, 10.0437, 19.9986);
    let lines = [sk.add_line(v(x0, y0), v(x1, y0)), sk.add_line(v(x1, y0), v(x1, y1)), sk.add_line(v(x1, y1), v(x0, y1)), sk.add_line(v(x0, y1), v(x0, y0))];
    for i in 0..4 {
        let (_, e) = sk.endpoints(lines[i]).unwrap();
        let (s, _) = sk.endpoints(lines[(i + 1) % 4]).unwrap();
        sk.add_constraint(ConstraintKind::Coincident { a: e, b: s }).unwrap();
    }
    for (i, l) in lines.into_iter().enumerate() {
        sk.add_constraint(if i % 2 == 0 { ConstraintKind::Horizontal { a: l, b: None } } else { ConstraintKind::Vertical { a: l, b: None } }).unwrap();
    }
    let d = sk.add_constraint(ConstraintKind::Length { curve: lines[0], value: x1 - x0 }).unwrap();
    assert!(sk.solve().is_solved());
    sk.set_dimension_value(d, 0.0).unwrap();
    assert!(!sk.scale_for_edit(d));
    assert!(sk.solve_with(&sk.dimension_edit_options(d)).is_solved());
    let (s, e) = sk.endpoints(lines[0]).unwrap();
    let (rs, re) = sk.endpoints(lines[1]).unwrap();
    for (p, want) in [(s, v(x0, y0)), (e, v(x0, y0)), (rs, v(x0, y0)), (re, v(x0, y1))] {
        assert!((sk.point(p).unwrap() - want).length() < 1e-6, "{:?}, live {want:?}", sk.point(p));
    }
}

/// Live b33-dim-circle-grows-into-other: circles r5 at (70,15) and r4 at (90,15), the first's diameter 10 -> 40 the
/// sketch's first dimension: both ×4 about the middle of the circles' box (x 65..94), not of their centres.
#[test]
fn a_first_dimension_scales_circles_about_their_extents_box() {
    let mut sk = Sketch::new();
    let a = sk.add_circle(v(70.0, 15.0), 5.0);
    let b = sk.add_circle(v(90.0, 15.0), 4.0);
    let d = sk.add_constraint(ConstraintKind::Diameter { curve: a, value: 10.0 }).unwrap();
    assert!(sk.solve().is_solved());
    sk.set_dimension_value(d, 40.0).unwrap();
    assert!(sk.scale_for_edit(d));
    assert!(sk.solve_with(&sk.dimension_edit_options(d)).is_solved());
    for (c, want, r) in [(a, v(41.5, 15.0), 20.0), (b, v(121.5, 15.0), 16.0)] {
        let Some(Geometry::Circle { center, radius }) = sk.entity(c).map(|e| e.geometry.clone()) else { panic!() };
        assert!((sk.point(center).unwrap() - want).length() < 1e-6 && (radius - r).abs() < 1e-6, "{:?} r {radius}, want {want:?} r {r}", sk.point(center));
    }
}

/// Live (coincident.json, 11-17): a circle or ellipse made coincident with a point that can't move (a model vertex, a
/// Fixed point) translates the shortest way with its size kept; with a free point the point moves onto it (the
/// regeneration's solve).
#[test]
fn a_curve_onto_a_held_point_moves_whole_with_its_size_kept() {
    let mm = |x: f64, y: f64| v(x * 1e-3, y * 1e-3);
    let circle = |fixed: bool| {
        let mut sk = Sketch::new();
        let c = sk.add_circle(mm(65.657, -5.657), 5e-3);
        let p = sk.add_point(mm(60.0, 0.0));
        if fixed {
            sk.add_constraint(ConstraintKind::Fix { entity: p }).unwrap();
        }
        sk.add_constraint(ConstraintKind::Coincident { a: c, b: p }).unwrap();
        assert!(sk.solve_with(&SolveOptions { constructive: true, ..Default::default() }).is_solved());
        let Some(Curve2::Circle { center, radius }) = sk.curve(c) else { panic!() };
        (center, radius, sk.point(p).unwrap())
    };
    let (c, r, p) = circle(true);
    assert!((c - mm(63.536, -3.536)).length() < 2e-6 && (r - 5e-3).abs() < 1e-9 && (p - mm(60.0, 0.0)).length() < 1e-12, "{c} {r} {p}");
    let (c, r, p) = circle(false);
    assert!((c - mm(65.657, -5.657)).length() < 1e-9 && (r - 5e-3).abs() < 1e-9 && ((p - c).length() - r).abs() < 1e-9, "{c} {r} {p}");
    let mut sk = Sketch::new();
    let e = sk.add_ellipse(mm(0.0, 0.0), mm(8.0, 0.0), 4e-3);
    let p = sk.add_point(mm(11.0, 0.0));
    sk.add_constraint(ConstraintKind::Fix { entity: p }).unwrap();
    sk.add_constraint(ConstraintKind::Coincident { a: e, b: p }).unwrap();
    assert!(sk.solve_with(&SolveOptions { constructive: true, ..Default::default() }).is_solved());
    let Some(Curve2::Ellipse { center, major, minor }) = sk.curve(e) else { panic!() };
    assert!((center - mm(3.0, 0.0)).length() < 1e-9 && (major - mm(8.0, 0.0)).length() < 1e-9 && (minor - 4e-3).abs() < 1e-9, "{center} {major} {minor}");
}

/// A used rounded rectangle as the user's rack Sketch 1 (11-27): 4 lines and 4 corner B-splines of degree 2 with 29
/// poles about 1 mm apart, all used, no constraints. Its lines and splines.
fn used_rounded_rectangle(sk: &mut Sketch) -> (Vec<EntityId>, Vec<EntityId>) {
    let (h, r) = (0.0635, 0.03);
    let turn = |k: usize, p: DVec2| (0..k).fold(p, |p, _| v(-p.y, p.x));
    let c = v(h - r, r - h);
    let mut poles = vec![v(h - r, -h), v(h - r + 0.001, -h)];
    poles.extend((1..=25).map(|i| {
        let a = -std::f64::consts::FRAC_PI_2 * (1.0 - i as f64 / 26.0);
        c + r * v(a.cos(), a.sin())
    }));
    poles.extend([v(h, r - h - 0.001), v(h, r - h)]);
    let (mut lines, mut splines) = (Vec::new(), Vec::new());
    for k in 0..4 {
        lines.push(sk.add_line(turn(k, v(r - h, -h)), turn(k, v(h - r, -h))));
        splines.push(sk.add_bspline(&poles.iter().map(|p| turn(k, *p)).collect::<Vec<_>>(), 2).unwrap());
    }
    let ids: Vec<EntityId> = sk.entities().map(|e| e.id).collect();
    for id in ids {
        sk.entity_mut(id).unwrap().external = true;
    }
    (lines, splines)
}

/// The user's rack (11-27): a click on a used corner spline takes the spline, not one of its poles (not drawn, inside
/// the click's reach), and Tangent connected edges from it takes the whole loop, its ends met without constraints.
#[test]
fn a_used_rounded_rectangles_corner_spline_picks_and_chains_its_loop() {
    let mut sk = Sketch::new();
    let (lines, splines) = used_rounded_rectangle(&mut sk);
    assert_eq!(sk.hidden_poles().len(), 4 * 27);
    let Some(Geometry::BSpline { control, .. }) = sk.entity(splines[0]).map(|e| e.geometry.clone()) else { panic!("a B-spline") };
    let on = sk.curve(splines[0]).unwrap().closest(sk.point(control[14]).unwrap()).1;
    assert_eq!(sk.pick(on, 0.003), Some(splines[0]));
    let mut chain = sk.select_related(&[splines[0]], RelatedSelection::TangentConnected);
    chain.sort();
    let mut all = [lines, splines].concat();
    all.sort();
    assert_eq!(chain, all);
}

/// Live2 hm1223-levcirc-b, -e, -f, -g: a circle or a Point is level with the middle of a corner rectangle's left side; a
/// corner is dragged by (+7, +5) or (-7, -5): both stay, and the opposite side gives way by as much.
#[test]
fn what_is_level_with_a_sides_middle_stays_when_a_corner_is_dragged() {
    let mm = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    for (circle, first, corner, by) in [(true, true, 2, (7.0, 5.0)), (true, false, 2, (7.0, 5.0)), (false, false, 2, (7.0, 5.0)), (true, false, 0, (-7.0, -5.0))] {
        let mut sk = Sketch::new();
        let level = |sk: &mut Sketch| {
            let c = sk.add_point(mm(70.0, 15.0));
            if circle {
                sk.add_circle_at(c, 5e-3).unwrap();
            }
            c
        };
        let before = first.then(|| level(&mut sk));
        let r = sk.corner_rectangle(mm(55.0, 5.0), mm(85.0, 25.0));
        let c = before.unwrap_or_else(|| level(&mut sk));
        let left = *r.curves.iter().find(|c| sk.curve(**c).is_some_and(|l| (l.start_point() + l.end_point() - mm(110.0, 30.0)).length() < 1e-9)).unwrap();
        let middle = sk.add_point(mm(55.0, 15.0));
        sk.add_constraint(ConstraintKind::Midpoint { point: middle, curve: left }).unwrap();
        sk.add_constraint(ConstraintKind::Horizontal { a: c, b: Some(middle) }).unwrap();
        assert!(sk.solve().is_solved());
        let (p, was) = (r.points[corner], sk.clone());
        let (from, by) = (sk.point(p).unwrap(), mm(by.0, by.1));
        sk.begin_drag(&[(DragHandle::Point(p), from)]);
        for k in 1..=4 {
            sk.restore_geometry(&was);
            assert!(sk.drag(&[(DragHandle::Point(p), from + by * (k as f64 / 4.0))]).drag_solved);
        }
        let moved = |q: EntityId| (sk.point(q).unwrap() - was.point(q).unwrap()) * 1e3;
        let across = r.points[(corner + 2) % 4];
        for (q, want) in [(c, v(0.0, 0.0)), (middle, v(if corner == 0 { by.x * 1e3 } else { 0.0 }, 0.0)), (p, by * 1e3), (across, v(0.0, -by.y * 1e3))] {
            assert!((moved(q) - want).length() < 1e-3, "circle {circle}, drawn first {first}, corner {corner}: {:?} for {want:?}", moved(q));
        }
    }
}

/// Live2 hm1223-feel-bracket s217 (both takes): a circle on a rectangle's corner, the side and then the circle trimmed at
/// each other; a line 30.29 mm from the rectangle's right side dragged 7.43 mm: the corner goes along, the end the side's
/// piece and the arc share stays, the arc grows from r15.15 to r22.58.
#[test]
fn an_arcs_end_on_a_sides_piece_stays_when_its_centre_is_carried_along() {
    let mm = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    let mut sk = Sketch::new();
    let r = sk.corner_rectangle(mm(0.0, 0.0), mm(90.32, 60.44));
    let side = |sk: &Sketch, m: DVec2| *r.curves.iter().find(|c| sk.curve(**c).is_some_and(|l| ((l.start_point() + l.end_point()) * 0.5 - m).length() < 1e-9)).unwrap();
    let (top, right) = (side(&sk, mm(45.16, 60.44)), side(&sk, mm(90.32, 30.22)));
    sk.add_line(mm(60.58, 40.0), mm(60.58, 85.0));
    let circle = sk.add_circle_at(r.points[2], 15.15e-3).unwrap();
    let far = sk.add_line(mm(120.61, 40.34), mm(120.61, 84.95));
    sk.add_constraint(ConstraintKind::Vertical { a: far, b: None }).unwrap();
    sk.add_constraint(ConstraintKind::Distance { a: right, b: far, value: 30.29e-3, mode: DistanceMode::Center }).unwrap();
    sk.trim(top, mm(70.0, 60.44)).unwrap();
    sk.trim(circle, mm(97.0, 74.0)).unwrap();
    assert!(sk.solve().is_solved());
    let Some(Geometry::Arc { center, start, end }) = sk.entity(circle).map(|e| e.geometry.clone()) else { panic!("an arc") };
    let Some(Geometry::Line { end: grip, .. }) = sk.entity(far).map(|e| e.geometry.clone()) else { panic!("a line") };
    let was = sk.clone();
    let from = sk.point(grip).unwrap();
    sk.begin_drag(&[(DragHandle::Point(grip), from)]);
    for k in 1..=4 {
        sk.restore_geometry(&was);
        assert!(sk.drag(&[(DragHandle::Point(grip), from + mm(7.43, 7.16) * (k as f64 / 4.0))]).drag_solved);
    }
    let at = |p: EntityId| sk.point(p).unwrap() * 1e3;
    for (p, want) in [(center, (97.75, 60.44)), (start, (75.17, 60.44)), (end, (97.75, 37.86))] {
        assert!((at(p) - DVec2::new(want.0, want.1)).length() < 8e-3, "{:?} for {want:?}", at(p));
    }
}

/// Live drag16-sk-arc-end s12-16: a semicircle 3 point arc on the X axis (its ends Horizontal to the Origin, its centre
/// their midpoint), its end dragged off the axis to (45, 10): the centre stays, the ends slide out along the axis
/// (radius 20); its centre dragged off the axis (drag16-sk-arc-center): nothing moves.
#[test]
fn a_semicircle_on_the_axis_grows_about_its_centre() {
    let mm = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    let mut sk = Sketch::new();
    let origin = sk.add_point(DVec2::ZERO);
    sk.entity_mut(origin).unwrap().external = true;
    let arc = sk.three_point_arc(mm(10.0, 0.0), mm(25.0, 15.0), mm(40.0, 0.0)).unwrap();
    let Some(Geometry::Arc { center, start, end }) = sk.entity(arc).map(|e| e.geometry.clone()) else { panic!() };
    for p in [start, end] {
        sk.add_constraint(ConstraintKind::Horizontal { a: p, b: Some(origin) }).unwrap();
    }
    sk.add_constraint(ConstraintKind::MidpointOf { point: center, a: start, b: end }).unwrap();
    assert!(sk.solve().is_solved());
    let geo = |sk: &Sketch| [center, start, end].map(|p| sk.point(p).unwrap() * 1e3);
    // The end at (40, 0), whichever it is.
    let (p, want) = if sk.point(start).unwrap().x > sk.point(end).unwrap().x { (start, [v(25.0, 0.0), v(45.0, 0.0), v(5.0, 0.0)]) } else { (end, [v(25.0, 0.0), v(5.0, 0.0), v(45.0, 0.0)]) };
    let to = mm(45.0, 10.0);
    let (was, from) = (sk.clone(), sk.point(p).unwrap());
    sk.begin_drag(&[(DragHandle::Point(p), from)]);
    for k in 1..=4 {
        sk.restore_geometry(&was);
        assert!(sk.drag(&[(DragHandle::Point(p), from.lerp(to, k as f64 / 4.0))]).drag_solved);
    }
    let got = geo(&sk);
    for (g, w) in got.iter().zip(want) {
        assert!((*g - w).length() < 0.2, "centre, start, end: {got:?}");
    }
    let mut sk = was.clone();
    sk.begin_drag(&[(DragHandle::Point(center), mm(25.0, 0.0))]);
    sk.drag(&[(DragHandle::Point(center), mm(25.0, -10.0))]);
    assert!(geo(&sk).iter().zip(geo(&was)).all(|(a, b)| (*a - b).length() < 0.05), "centre dragged: {:?}", geo(&sk));
}

/// Live drag16-sk-spline-end, -spline-point s15-17: a spline through (0, 10), (15, 20), (30, 10), its end dragged to
/// (40, 0) or its middle point to (15, 35): the end derivatives stay as drawn, the handles placed for them.
#[test]
fn a_spline_keeps_its_end_derivatives_through_a_point_drag() {
    let mm = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    for (k, to) in [(2, mm(40.0, 0.0)), (1, mm(15.0, 35.0))] {
        let mut sk = Sketch::new();
        let s = sk.add_fit_spline_with_handles(&[mm(0.0, 10.0), mm(15.0, 20.0), mm(30.0, 10.0)]).unwrap();
        sk.add_handle_arms(s);
        let Some(Geometry::FitSpline { points, .. }) = sk.entity(s).map(|e| e.geometry.clone()) else { panic!() };
        let before = sk.fit_spline_end_derivatives(s).unwrap();
        let (p, from) = (points[k], sk.point(points[k]).unwrap());
        let was = sk.clone();
        sk.begin_drag(&[(DragHandle::Point(p), from)]);
        for step in 1..=4 {
            sk.restore_geometry(&was);
            assert!(sk.drag(&[(DragHandle::Point(p), from.lerp(to, step as f64 / 4.0))]).drag_solved);
        }
        let after = sk.fit_spline_end_derivatives(s).unwrap();
        assert!((sk.point(p).unwrap() - to).length() < 1e-9, "point {k} on the pointer");
        assert!((after.0 - before.0).length() < 1e-9 && (after.1 - before.1).length() < 1e-9, "point {k}: {before:?} -> {after:?}");
    }
}

/// Live skdim18-drag-defined-vs-free: a corner rectangle on the origin with only its width 30, its top-right corner
/// dragged to (40, 30): the width holds, the height follows the pointer to 30.
#[test]
fn a_corner_held_on_one_axis_follows_the_pointer_on_the_other() {
    let mut sk = Sketch::new();
    let origin = sk.add_point(v(0.0, 0.0));
    sk.entity_mut(origin).unwrap().external = true;
    let r = sk.corner_rectangle(v(0.0, 0.0), v(30.0, 20.2294));
    let at = |sk: &Sketch, q: DVec2| r.points.iter().copied().find(|p| (sk.point(*p).unwrap() - q).length() < 1e-9).unwrap();
    let (p0, p2) = (at(&sk, v(0.0, 0.0)), at(&sk, v(30.0, 20.2294)));
    sk.add_constraint(ConstraintKind::Coincident { a: p0, b: origin }).unwrap();
    sk.add_constraint(ConstraintKind::Length { curve: r.curves[0], value: 30.0 }).unwrap();
    assert!(sk.solve().is_solved());
    let from = sk.point(p2).unwrap();
    sk.begin_drag(&[(DragHandle::Point(p2), from)]);
    for k in 1..=4 {
        assert!(sk.drag(&[(DragHandle::Point(p2), from + (v(40.0, 30.0) - from) * (k as f64 / 4.0))]).drag_solved, "step {k}");
    }
    assert!((sk.point(p2).unwrap() - v(30.0, 30.0)).length() < 1e-6, "the corner at (30, 30): {:?}", sk.point(p2));
    assert!(sk.point(p0).unwrap().length() < 1e-9, "the origin corner stays");
}

/// Live sk35-tangent-arc-drag-end/-arc/-line-start: a level line (5.23,5.09)-(30.01,5.09) and a tangent arc from its end
/// up to (30.01,25.2). The arc's end dragged to (40,30): the line stretches, the arc stays tangent; the arc dragged out
/// to x 45: it grows about its centre, the line goes down with it; the line's start lifted to y 15: the whole line
/// lifts, the arc's far end stays and its radius halves.
#[test]
fn a_tangent_arcs_drags_keep_the_line_level_and_its_free_end() {
    let setup = || {
        let mut sk = Sketch::new();
        let (p0, p1) = (sk.add_point(v(5.23, 5.09)), sk.add_point(v(30.01, 5.09)));
        let line = sk.add_line_between(p0, p1).unwrap();
        let (c, e) = (sk.add_point(v(30.01, 15.15)), sk.add_point(v(30.01, 25.2)));
        let arc = sk.add_arc_between(c, p1, e).unwrap();
        sk.add_constraint(ConstraintKind::Horizontal { a: line, b: None }).unwrap();
        sk.add_constraint(ConstraintKind::Tangent { a: line, b: arc }).unwrap();
        sk.add_constraint(ConstraintKind::Vertical { a: p1, b: Some(e) }).unwrap();
        assert!(sk.solve().is_solved());
        (sk, [p0, p1, c, e], arc)
    };
    // Live's line start, line end, centre and arc end after the drag (within its drop's 0.3 mm of the cursor).
    let check = |n: &str, sk: &Sketch, p: [EntityId; 4], want: [(f64, f64); 4]| {
        for (q, w) in p.iter().zip(want) {
            assert!((sk.point(*q).unwrap() - v(w.0, w.1)).length() < 0.3, "{n}: {:?}, live {w:?}", sk.point(*q).unwrap());
        }
    };
    let steps = |from: DVec2, to: DVec2| (1..=10).map(move |i| from + (to - from) * (i as f64 / 10.0));
    {
        let (mut sk, p, _) = setup();
        for t in steps(v(30.01, 25.2), v(40.0, 30.0)) { sk.drag(&[(DragHandle::Point(p[3]), t)]); }
        check("the arc's end", &sk, p, [(5.23, 5.09), (40.0, 5.09), (40.0, 17.62), (40.0, 30.15)]);
    }
    {
        let (mut sk, p, arc) = setup();
        let mut grab = v(40.06, 15.15);
        for t in steps(grab, v(45.0, 15.0)) { sk.drag(&[(DragHandle::Entity { id: arc, grab }, t)]); grab = t; }
        check("the arc", &sk, p, [(5.23, 0.14), (30.01, 0.14), (30.01, 15.15), (30.01, 30.15)]);
    }
    {
        let (mut sk, p, _) = setup();
        for t in steps(v(5.23, 5.09), v(5.0, 15.0)) { sk.drag(&[(DragHandle::Point(p[0]), t)]); }
        check("the line's start", &sk, p, [(4.75, 15.01), (30.01, 15.01), (30.01, 20.1), (30.01, 25.2)]);
    }
}

/// An aligned rectangle (corners in mm), its first corner on the Origin when it's there, and its lines' ends.
fn aligned_rectangle(corners: [(f64, f64); 4]) -> (Sketch, Vec<(EntityId, EntityId)>) {
    let mm = |(x, y): (f64, f64)| v(x, y) * 1e-3;
    let mut sk = Sketch::new();
    let origin = sk.add_point(v(0.0, 0.0));
    sk.add_constraint(ConstraintKind::Fix { entity: origin }).unwrap();
    let lines: Vec<EntityId> = (0..4).map(|i| sk.add_line(mm(corners[i]), mm(corners[(i + 1) % 4]))).collect();
    let ends: Vec<_> = lines.iter().map(|l| sk.endpoints(*l).unwrap()).collect();
    for i in 0..4 {
        sk.add_constraint(ConstraintKind::Coincident { a: ends[i].1, b: ends[(i + 1) % 4].0 }).unwrap();
    }
    if corners[0] == (0.0, 0.0) {
        sk.add_constraint(ConstraintKind::Coincident { a: ends[0].0, b: origin }).unwrap();
    }
    for kind in [
        ConstraintKind::Parallel { a: lines[0], b: lines[2] },
        ConstraintKind::Parallel { a: lines[1], b: lines[3] },
        ConstraintKind::Perpendicular { a: lines[0], b: lines[1] },
    ] {
        sk.add_constraint(kind).unwrap();
    }
    assert!(sk.solve().is_solved());
    (sk, ends)
}

/// Either line's end at `corner` dragged to `to` puts the corners at `want` (mm).
fn corner_dragged(corners: [(f64, f64); 4], corner: usize, to: (f64, f64), want: [(f64, f64); 4]) {
    let (sk, ends) = aligned_rectangle(corners);
    for p in [ends[(corner + 3) % 4].1, ends[corner].0] {
        let mut sk = sk.clone();
        let handles = [(DragHandle::Point(p), v(to.0, to.1) * 1e-3)];
        assert!(sk.begin_drag(&handles));
        assert!(sk.drag(&handles).drag_solved);
        for (q, w) in ends.iter().zip(want) {
            let at = sk.point(q.0).unwrap() * 1e3;
            assert!((at - v(w.0, w.1)).length() < 1e-3, "{at}, live {w:?}");
        }
    }
}

/// Live dt157-aligned-rect-drag s25: an aligned rectangle's corner next to the one on the Origin dragged: the rectangle
/// turns, the Origin's other neighbour goes to its foot on the turned side.
#[test]
fn a_rectangles_corner_beside_the_origin_turns_it_with_the_other_neighbour_at_its_foot() {
    let corners = [(0.0, 0.0), (20.1017, 10.0508), (13.0523, 24.1495), (-7.0494, 14.0987)];
    corner_dragged(corners, 1, (25.0582, 5.0943), [(0.0, 0.0), (25.0582, 5.0943), (22.026, 20.0096), (-3.0322, 14.9154)]);
}

/// Live dt157-aligned-rect-drag-c s28 and -free s28: the corner across from the Origin, or any corner of a free
/// rectangle, dragged: the sides keep their directions and the corner across stays.
#[test]
fn a_tilted_rectangles_corner_keeps_its_sides_directions_and_the_corner_across() {
    let corners = [(0.0, 0.0), (20.1017, 10.0508), (13.0523, 24.1495), (-7.0494, 14.0987)];
    corner_dragged(corners, 2, (20.1017, 20.2393), [(0.0, 0.0), (24.1771, 12.0885), (20.1017, 20.2393), (-4.0754, 8.1508)]);
    let free = [(-29.7394, -19.964), (-9.9131, -9.7755), (-16.9936, 4.0028), (-36.8199, -6.1857)];
    corner_dragged(free, 1, (-4.9566, -14.732), [(-26.6889, -25.9001), (-4.9566, -14.732), (-15.0876, 4.9823), (-36.8199, -6.1857)]);
}

/// Live hm1219-hooksnap s629: a hook of two uprights, two arcs about one centre and the level line between their ends;
/// a circle over the Origin and a Point are selected and the outer upright's end is dragged: the outer arc keeps its
/// radius and far end as when the end is dragged alone, the circle and the Point move along, the inner arc stays.
#[test]
fn an_upright_dragged_with_a_selection_keeps_its_arcs_radius_and_far_end() {
    let mm = |x: f64, y: f64| v(x, y) * 1e-3;
    let mut sk = Sketch::new();
    let ends = |sk: &Sketch, l| sk.endpoints(l).unwrap();
    let outer = sk.add_line(mm(-4.9566, 60.1673), mm(-4.9566, 20.2393));
    let level = sk.add_line(mm(35.2467, 20.2393), mm(25.0582, 20.2393));
    let inner = sk.add_line(mm(5.2319, 20.2393), mm(5.2319, 60.1673));
    let mut arc = |a: f64, b: f64| {
        let (c, a, b) = (sk.add_point(mm(15.1451, 20.2393)), sk.add_point(mm(a, 20.2393)), sk.add_point(mm(b, 20.2393)));
        (sk.add_arc_between(c, a, b).unwrap(), c, a, b)
    };
    let (big, centre, joint, far) = arc(-4.9566, 35.2467);
    let (small, small_centre, small_joint, small_far) = arc(5.2319, 25.0582);
    let circle = sk.add_circle(mm(0.0, 72.008), 5.2319e-3);
    let Geometry::Circle { center: circle_centre, .. } = sk.entity(circle).unwrap().geometry else { panic!() };
    let point = sk.add_point(mm(31.2488, 49.4738));
    let ((free, outer_end), (l0, l1), (i0, _)) = (ends(&sk, outer), ends(&sk, level), ends(&sk, inner));
    for kind in [
        ConstraintKind::Vertical { a: outer, b: None },
        ConstraintKind::Vertical { a: inner, b: None },
        ConstraintKind::Horizontal { a: level, b: None },
        ConstraintKind::Coincident { a: outer_end, b: joint },
        ConstraintKind::Coincident { a: far, b: l0 },
        ConstraintKind::Coincident { a: small_far, b: l1 },
        ConstraintKind::Coincident { a: small_joint, b: i0 },
        ConstraintKind::Tangent { a: outer, b: big },
        ConstraintKind::Tangent { a: inner, b: small },
    ] {
        sk.add_constraint(kind).unwrap();
    }
    assert!(sk.solve().is_solved());
    let handles = [free, circle_centre, point].map(|p| (DragHandle::Point(p), sk.point(p).unwrap() + mm(3.6032, 3.0343)));
    assert!(sk.begin_drag(&handles));
    assert!(sk.drag(&handles).drag_solved);
    let live = [
        ("free end", free, (-1.3534, 63.2016)),
        ("joint", joint, (-1.3534, 8.7555)),
        ("centre", centre, (18.7483, 8.7555)),
        ("far end", far, (35.2467, 20.2393)),
        ("inner centre", small_centre, (15.1451, 20.2393)),
        ("Point", point, (34.8520, 52.5081)),
    ];
    for (n, p, w) in live {
        let at = sk.point(p).unwrap() * 1e3;
        assert!((at - v(w.0, w.1)).length() < 0.01, "{n} {at:?}, live {w:?}");
    }
}

/// Live chaindrag, 14 cases: an upright with a tangent arc from its end, the arc's far end free or with a level line on
/// it. The upright's free end dragged: the arc keeps its radius and far end, the joint slides along the upright (from
/// 180° away from the free end); an upright moved out of the radius' reach grows the arc. The joint dragged: it lands
/// at the pointer and the radius follows. The far end never moves.
#[test]
fn an_upright_dragged_beside_its_tangent_arc_keeps_the_arcs_radius_and_far_end() {
    let mm = |x: f64, y: f64| v(x, y) * 1e-3;
    let half = [(-59.754, 10.051), (-39.79, 10.051), (-19.826, 10.051)];
    // The free end, [joint, centre, far end], the joint dragged?, the dragged point's end, live's joint and centre.
    let cases = [
        ((-59.754, 50.254), half, false, (-56.174, 53.008), (-56.174, -1.356), (-36.21, -1.356)),
        ((-59.754, 50.254), half, false, (-65.812, 50.254), (-65.812, 10.051), (-42.819, 10.051)),
        ((-59.754, 50.254), half, false, (-49.841, 50.254), (-49.841, -7.199), (-29.877, -7.199)),
        ((60.03, 50.254), [(60.03, 10.051), (79.858, 10.051), (80.131, -9.775)], false, (63.609, 53.008), (63.609, 9.775), (83.438, 9.775)),
        ((-59.754, -29.877), half, true, (-56.174, 13.08), (-56.174, 13.08), (-37.874, 13.08)),
        ((-59.754, -29.877), half, true, (-65.812, 10.051), (-65.812, 10.051), (-42.819, 10.051)),
        ((-59.754, -29.877), half, true, (-49.841, 10.051), (-49.841, 10.051), (-34.834, 10.051)),
        ((60.03, -29.877), [(60.029, 10.051), (80.131, 10.051), (80.131, 30.153)], true, (63.609, 13.08), (63.609, 13.08), (80.691, 13.08)),
    ];
    for (i, (free, [joint, centre, far], at_joint, to, live_joint, live_centre)) in cases.into_iter().enumerate() {
        for level in [false, true] {
            let mut sk = Sketch::new();
            let line = sk.add_line(mm(free.0, free.1), mm(joint.0, joint.1));
            let (free_id, line_end) = sk.endpoints(line).unwrap();
            let (c, j, f) = (sk.add_point(mm(centre.0, centre.1)), sk.add_point(mm(joint.0, joint.1)), sk.add_point(mm(far.0, far.1)));
            // (The arc runs from the joint round the side away from the upright's free end.)
            let up = free.1 > joint.1;
            let arc = if up { sk.add_arc_between(c, j, f) } else { sk.add_arc_between(c, f, j) }.unwrap();
            sk.add_constraint(ConstraintKind::Vertical { a: line, b: None }).unwrap();
            sk.add_constraint(ConstraintKind::Coincident { a: line_end, b: j }).unwrap();
            sk.add_constraint(ConstraintKind::Tangent { a: line, b: arc }).unwrap();
            if level {
                let l = sk.add_line(mm(far.0, far.1), mm(far.0 - 9.913, far.1));
                sk.add_constraint(ConstraintKind::Coincident { a: f, b: sk.endpoints(l).unwrap().0 }).unwrap();
                sk.add_constraint(ConstraintKind::Horizontal { a: l, b: None }).unwrap();
            }
            assert!(sk.solve().is_solved(), "case {i}");
            let handles = [(DragHandle::Point(if at_joint { j } else { free_id }), mm(to.0, to.1))];
            assert!(sk.begin_drag(&handles));
            // As a held pointer: each step solves from the drag's start.
            assert!(sk.drag(&handles).drag_solved, "case {i}, level line {level}");
            let live_free = if at_joint { (to.0, free.1) } else { to };
            for (n, p, w) in [("free end", free_id, live_free), ("joint", j, live_joint), ("centre", c, live_centre), ("far end", f, far)] {
                let at = sk.point(p).unwrap() * 1e3;
                assert!((at - v(w.0, w.1)).length() < 0.01, "case {i}, level line {level}: {n} {at:?}, live {w:?}");
            }
        }
    }
}

/// Where a drag between two pixels in `moves` moves solves, in px from the press: each new whole pixel (rounded down) from
/// the third move on, 2 px off.
fn pixels(from: DVec2, to: DVec2, moves: usize) -> Vec<DVec2> {
    let mut out: Vec<DVec2> = (3..=moves).map(|k| (from + (to - from) * k as f64 / moves as f64).floor() - from).filter(|d| d.length() >= 2.0).collect();
    out.dedup();
    out
}

/// Live2 splarmpath: a spline (-10,0) (5,10) (20,0), its ends level with the Origin, a level line on its start; the end
/// handle's tip dragged by (-0.4, 0.5), about (-2, 2) or (-6, 7) mm. With the middle point selected it moves by the drag, with
/// the spline selected it gives way too; the start derivative stays, the ends slide. Each pointer move from the third on,
/// 2 px or more from the press, solves from the last one's result, so the count of moves shows in the shape.
#[test]
fn a_selected_splines_end_handle_drag_reshapes_it_as_live() {
    let mm = |p: (f64, f64)| v(p.0, p.1) * 1e-3;
    let cases = [
        (true, ((1167.0, 491.0), (1165.0, 488.0), 3), [(-9.913145, 0.0), (5.155192, 10.043736), (20.087473, 0.0)], [(30.134176, 30.115556), (29.86692, -30.147005)], (14.761916, 5.54993), [(-9.76966, 0.0), (4.799661, 10.577031), (19.206587, 0.0)], (26.716865, -33.36056)),
        (true, ((1167.0, 491.0), (1165.0, 488.0), 20), [(-9.913145, 0.0), (5.155192, 10.043736), (20.087473, 0.0)], [(30.134176, 30.115556), (29.86692, -30.147005)], (14.761916, 5.54993), [(-9.764072, 0.0), (4.799661, 10.577031), (19.209815, 0.0)], (26.733607, -33.357246)),
        (true, ((1167.0, 491.0), (1156.0, 480.0), 3), [(-9.913145, 0.0), (5.155192, 10.043736), (20.087473, 0.0)], [(30.134176, 30.115556), (29.86692, -30.147005)], (13.162029, 6.972052), [(-9.132139, 0.0), (3.199774, 11.999153), (15.570066, 0.0)], (14.442454, -41.8156)),
        (true, ((1167.0, 491.0), (1156.0, 480.0), 5), [(-9.913145, 0.0), (5.155192, 10.043736), (20.087473, 0.0)], [(30.134176, 30.115556), (29.86692, -30.147005)], (13.162029, 6.972052), [(-9.035594, 0.0), (3.199774, 11.999153), (15.684716, 0.0)], (15.09689, -41.723882)),
        (true, ((1167.0, 491.0), (1156.0, 480.0), 40), [(-9.913145, 0.0), (5.155192, 10.043736), (20.087473, 0.0)], [(30.134176, 30.115556), (29.86692, -30.147005)], (13.162029, 6.972052), [(-8.966557, 0.0), (3.199774, 11.999153), (15.761578, 0.0)], (15.533336, -41.660762)),
        (true, ((1167.0, 491.0), (1156.0, 480.0), 20), [(-9.913145, 0.0), (5.155192, 10.043736), (20.087473, 0.0)], [(30.134176, 30.115556), (29.86692, -30.147005)], (13.162029, 6.972052), [(-8.966557, 0.0), (3.199774, 11.999153), (15.761578, 0.0)], (15.533336, -41.660762)),
        (true, ((1160.0, 494.0), (1149.0, 483.0), 20), [(-9.849688, 0.0), (5.143179, 10.06803), (20.136045, 0.0)], [(29.985733, 30.20409), (29.985733, -30.20409)], (12.996585, 7.175853), [(-8.733911, 0.0), (3.001341, 12.209868), (15.302886, 0.0)], (13.758063, -42.807001)),
        (false, ((1167.0, 491.0), (1156.0, 480.0), 3), [(-9.913145, 0.0), (5.155192, 10.043736), (20.087473, 0.0)], [(30.134176, 30.115556), (29.86692, -30.147005)], (13.162029, 6.972052), [(-9.00612, 0.0), (3.334248, 10.068378), (15.521901, 0.0)], (14.185614, -41.91025)),
        (false, ((1167.0, 491.0), (1156.0, 480.0), 20), [(-9.913145, 0.0), (5.155192, 10.043736), (20.087473, 0.0)], [(30.134176, 30.115556), (29.86692, -30.147005)], (13.162029, 6.972052), [(-8.889713, 0.0), (3.106167, 10.048105), (15.849353, 0.0)], (15.978572, -41.455148)),
        (true, ((1167.0, 491.0), (1133.0, 451.0), 20), [(-9.913145, 0.0), (5.155192, 10.043736), (20.087473, 0.0)], [(30.134176, 30.115556), (29.86692, -30.147005)], (9.073428, 12.127245), [(-2.102715, 0.0), (-0.888826, 17.154346), (10.167887, 0.0)], (6.297353, -69.778404)),
        (true, ((1167.0, 491.0), (1133.0, 451.0), 40), [(-9.913145, 0.0), (5.155192, 10.043736), (20.087473, 0.0)], [(30.134176, 30.115556), (29.86692, -30.147005)], (9.073428, 12.127245), [(-2.05568, 0.0), (-0.888826, 17.154346), (10.172766, 0.0)], (6.324945, -69.77308)),
    ];
    for (i, (middle, (press, release, moves), before, [d0, d1], tip, after, live_d1)) in cases.into_iter().enumerate() {
        let mut sk = Sketch::new();
        let s = sk.add_fit_spline_with_handles(&before.map(mm)).unwrap();
        let (Some(Geometry::FitSpline { points, .. }), Some((_, h1))) = (sk.entity(s).map(|e| e.geometry.clone()), sk.entity(s).unwrap().spline_handles()) else { panic!() };
        let line = sk.add_line(v(-0.0297394, 0.0), mm(before[0]));
        let (far, near) = sk.endpoints(line).unwrap();
        sk.add_constraint(ConstraintKind::Coincident { a: near, b: points[0] }).unwrap();
        let origin = sk.add_entity(Geometry::Point { pos: DVec2::ZERO }, false, true).unwrap();
        for p in [far, near, points[2]] {
            sk.add_constraint(ConstraintKind::Horizontal { a: p, b: Some(origin) }).unwrap();
        }
        assert!(sk.solve().is_solved());
        sk.set_fit_spline_end_derivatives(s, mm(d0), mm(d1)).unwrap();
        let (start, from) = (sk.clone(), sk.point(h1).unwrap());
        for px in pixels(v(press.0, press.1), v(release.0, release.1), moves) {
            let by = (mm(tip) - from) * px / v(release.0 - press.0, release.1 - press.1);
            let with = if middle { (DragHandle::Point(points[1]), mm(before[1]) + by) } else { (DragHandle::Entity { id: s, grab: DVec2::ZERO }, by) };
            assert!(sk.drag_spline_handle(Some(&start), &[(DragHandle::Point(h1), from + by), with]).is_some(), "case {i}");
        }
        for (p, w) in points.iter().zip(after) {
            let at = sk.point(*p).unwrap();
            assert!((at - mm(w)).length() < 1e-7, "case {i}: {at:?}, live {w:?}");
        }
        let (e0, e1) = sk.fit_spline_end_derivatives(s).unwrap();
        assert!((e0 - mm(d0)).length() < 1e-8 && (e1 - mm(live_d1)).length() < 2e-7, "case {i}: {e0:?} {e1:?}, live {live_d1:?}");
        assert!((sk.point(far).unwrap() - v(-0.0297394, 0.0)).length() < 1e-9, "the line's far end stays");
    }
}

/// Live2 armdrag2-e3/-f3/-e5/-f5 and ev1214-session-sketch-2 s101: a spline's end arm dragged by its line. The end and
/// its tip move by the drag, a selected start tip too; the other points give way, the end derivative keeps its direction.
#[test]
fn a_splines_end_arm_drag_reshapes_it_as_live() {
    let mm = |p: (f64, f64)| v(p.0, p.1) * 1e-3;
    let three = vec![(10.1885, 20.2393), (25.0582, 35.1091), (40.2033, 20.2393)];
    let five = vec![(10.1885, 20.2393), (20.1017, 30.1525), (30.0148, 20.2393), (40.2033, 30.1525), (50.1165, 20.2393)];
    let (d3, d5) = ([(29.7057, 44.6438), (30.3234, -44.575)], [(39.7948, 68.0472), (39.4438, -67.9392)]);
    // The points, the end derivatives, the start tip selected?, the points after, the press and release (px) and how near
    // ours are (mm: an open 0.1 with the start tip selected).
    let cases = [
        (three.clone(), d3, true, vec![(12.6023, 17.9625), (27.635, 35.2694), (45.986, 11.9784)], [(1219.0, 432.0), (1240.0, 462.0)], 0.01),
        (three, d3, true, vec![(16.7687, 27.466), (30.5978, 35.5177), (48.4643, 25.7466)], [(1219.0, 432.0), (1249.0, 412.0)], 0.01),
        (five.clone(), d5, true, vec![(12.1036, 14.9722), (19.82, 32.57), (29.8208, 17.9725), (44.1158, 27.7954), (55.073, 11.4277)], [(1259.0, 435.0), (1277.0, 467.0)], 0.01),
        (five, d5, true, vec![(18.2338, 27.3445), (23.1234, 34.0098), (29.9093, 19.5751), (44.7016, 28.465), (58.6528, 25.1959)], [(1259.0, 435.0), (1290.0, 417.0)], 0.01),
        (vec![(0.0, -29.8771), (15.1451, -19.964), (30.0148, -29.8771), (45.1599, -19.964)], [(45.5189, 49.5661); 2], false,
            vec![(0.0, -30.7878), (15.0948, -18.254), (33.1615, -28.5971), (45.1599, -8.9494)], [(1236.0, 592.0), (1236.0, 552.0)], 2e-4),
    ];
    for (i, (before, [d0, d1], start_tip, after, [press, release], near)) in cases.into_iter().enumerate() {
        let mut sk = Sketch::new();
        let s = sk.add_fit_spline_with_handles(&before.iter().map(|p| mm(*p)).collect::<Vec<_>>()).unwrap();
        sk.set_fit_spline_end_derivatives(s, mm(d0), mm(d1)).unwrap();
        let (Some(Geometry::FitSpline { points, .. }), Some((h0, h1))) = (sk.entity(s).map(|e| e.geometry.clone()), sk.entity(s).unwrap().spline_handles()) else { panic!() };
        if !start_tip {
            let origin = sk.add_entity(Geometry::Point { pos: DVec2::ZERO }, false, true).unwrap();
            sk.add_constraint(ConstraintKind::Vertical { a: points[0], b: Some(origin) }).unwrap();
        }
        let arm = sk.handle_arms(s)[1].unwrap();
        let (t0, t1) = (sk.point(h0).unwrap(), sk.point(h1).unwrap());
        let start = sk.clone();
        let mut by = DVec2::ZERO;
        for px in pixels(v(press.0, press.1), v(release.0, release.1), 20) {
            by = v(px.x, -px.y) * 0.275365e-3;
            let mut handles = vec![(DragHandle::Entity { id: arm, grab: t1 }, t1 + by)];
            if start_tip {
                handles.push((DragHandle::Point(h0), t0 + by));
            }
            assert!(sk.drag_spline_handle(Some(&start), &handles).is_some(), "case {i}");
        }
        for (p, w) in points.iter().zip(&after) {
            let at = sk.point(*p).unwrap() * 1e3;
            assert!((at - v(w.0, w.1)).length() < near, "case {i}: {at:?}, live {w:?}");
        }
        assert!((sk.point(h1).unwrap() - t1 - by).length() < 1e-9, "case {i}: the end's tip moves by the drag");
    }
}

/// Live sk38-angle-free-lines s37: two free lines from one start, (10,10)-(40,14) drawn and picked first, then
/// (10,10)-(25,30); their angle 45.67° typed as 60°: the first line turns about the start, the second stays.
#[test]
fn an_angle_between_free_lines_turns_the_first_line() {
    let mm = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    let mut sk = Sketch::new();
    let a = sk.add_line(mm(10.1885, 10.0508), mm(40.2033, 14.1813));
    let b = sk.add_line(mm(10.1885, 10.0508), mm(25.0582, 30.1525));
    let (a0, b0) = (sk.endpoints(a).unwrap().0, sk.endpoints(b).unwrap().0);
    sk.add_constraint(ConstraintKind::Coincident { a: a0, b: b0 }).unwrap();
    let d = sk.add_constraint(ConstraintKind::Angle { a, b, value: 45.673178f64.to_radians() }).unwrap();
    assert!(sk.solve().is_solved());
    sk.set_dimension_value(d, 60f64.to_radians()).unwrap();
    // (As the app's edit: the first dimension's own step, then the solve.)
    assert!(sk.scale_for_edit(d));
    assert!(sk.solve_with(&sk.dimension_edit_options(d)).is_solved());
    let end = |l: EntityId| sk.point(sk.endpoints(l).unwrap().1).unwrap();
    let got = [sk.point(a0).unwrap(), end(a), end(b)];
    let live = [mm(10.1885, 10.0508), mm(40.2919, 6.6256), mm(25.0582, 30.1525)];
    for (p, q) in got.iter().zip(&live) {
        assert!((*p - *q).length() < 2e-5, "ours {got:?} live {live:?}");
    }
}

/// Live sc183-fillet-drag-arc retakes (12-05 11:31): a 75 × 40.07 rectangle on the Origin, its top right corner filleted
/// R20 (centre (55.03, 20.07)); its 45° point dragged in 15 moves. The radius holds: the centre follows, the arc through
/// the pointer, the right and top sides with it ((85, 45): centre (69.72, 31.95); (60, 25): (46.21, 10.46)).
#[test]
fn dragging_a_dimensioned_fillet_moves_its_centre_through_the_pointer() {
    for (to, live) in [(v(85.0, 45.0), v(69.72, 31.95)), (v(60.0, 25.0), v(46.21, 10.46))] {
        let mut sk = Sketch::new();
        let r = sk.corner_rectangle(v(0.0, 0.0), v(75.03, 40.07));
        sk.add_constraint(ConstraintKind::Fix { entity: r.points[0] }).unwrap();
        let corner = r.points.iter().copied().max_by(|a, b| (sk.point(*a).unwrap().x + sk.point(*a).unwrap().y).total_cmp(&(sk.point(*b).unwrap().x + sk.point(*b).unwrap().y))).unwrap();
        sk.fillet_corner(corner, 20.0).unwrap();
        assert!(sk.solve().is_solved());
        let arc = sk.entities().find(|e| matches!(e.geometry, Geometry::Arc { .. })).unwrap().id;
        let centre = |sk: &Sketch| match sk.curve(arc) { Some(Curve2::Arc { center, .. }) => center, _ => DVec2::NAN };
        assert!((centre(&sk) - v(55.03, 20.07)).length() < 1e-6);
        let mut grab = v(69.14, 34.24);
        for i in 1..=15 {
            let t = v(69.14, 34.24) + (to - v(69.14, 34.24)) * (i as f64 / 15.0);
            sk.drag(&[(DragHandle::Entity { id: arc, grab }, t)]);
            grab = t;
        }
        // (Within 0.8 mm, 3 px: live's own takes land up to 0.6 mm either side of the pointer's circle.)
        assert!((centre(&sk) - live).length() < 0.8, "dragged to {to:?}: centre {:?}, live {live:?}", centre(&sk));
        let radius = match sk.curve(arc) { Some(Curve2::Arc { radius, .. }) => radius, _ => f64::NAN };
        assert!((radius - 20.0).abs() < 1e-6, "radius {radius}");
    }
}

/// Live2 hm1224-dimfil s463, s417 (two takes): a 36.07 x 25.6 rectangle, its bottom left corner filleted R5; the arc's end
/// on the bottom side dragged up and right. The corner comes along, the arc stays inside it, the top right
/// corner stays.
#[test]
fn a_fillets_end_dragged_across_its_own_corner_keeps_the_arc_inside() {
    let mut sk = Sketch::new();
    let r = sk.corner_rectangle(v(0.0, 0.0), v(36.07, 25.6));
    let far = |a: f64, b: f64| move |sk: &Sketch, p: &EntityId| (sk.point(*p).unwrap() - v(a, b)).length();
    let near = |sk: &Sketch, x: f64, y: f64| r.points.iter().copied().min_by(|p, q| far(x, y)(sk, p).total_cmp(&far(x, y)(sk, q))).unwrap();
    let (corner, opposite) = (near(&sk, 0.0, 0.0), near(&sk, 36.07, 25.6));
    sk.fillet_corner(corner, 5.0).unwrap();
    assert!(sk.solve().is_solved());
    let arc = sk.entities().find(|e| matches!(e.geometry, Geometry::Arc { .. })).unwrap();
    let Geometry::Arc { center, start, end, .. } = arc.geometry else { unreachable!() };
    let bottom = [start, end].into_iter().min_by(|a, b| sk.point(*a).unwrap().y.total_cmp(&sk.point(*b).unwrap().y)).unwrap();
    // (Every step solves from the press, as the editor's drag does; 463: 1.65 mm right and 5.51 up, 417: the corner itself.)
    for (dragged, from, by) in [(bottom, v(5.0, 0.0), v(2.15, 5.6)), (corner, v(0.0, 0.0), v(5.5, 5.78))] {
        for i in 1..=20 {
            let to = from + by * (i as f64 / 20.0);
            let mut s = sk.clone();
            assert!(s.drag(&[(DragHandle::Point(dragged), to)]).drag_solved);
            let (c, e) = (s.point(center).unwrap(), s.point(bottom).unwrap());
            assert!((c - e - v(0.0, 5.0)).length() < 1e-3, "step {i} to {to:.3?}: the centre {c:.3?} above the end {e:.3?}");
            assert!((s.point(opposite).unwrap() - v(36.07, 25.6)).length() < 1e-3, "step {i}: {:?}", s.point(opposite));
            assert!((s.point(dragged).unwrap() - to).length() < 1e-3, "step {i}: {:?}", s.point(dragged));
        }
    }
}

/// Live2 hm1229-dim-behinddrag t2 s138, s148: an R20 arc's end on the upright line from the origin to the arc's centre,
/// where a larger arc round the origin meets it. The centre dragged down past the end, or the larger arc's rim out: the
/// end stays below the centre.
#[test]
fn an_arcs_end_stays_on_its_side_of_the_centre_on_a_line() {
    let mut sk = Sketch::new();
    let line = sk.add_line(v(0.0, 0.0), v(0.0, 59.86));
    sk.add_constraint(ConstraintKind::Vertical { a: line, b: None }).unwrap();
    let small = sk.add_arc(v(0.0, 59.86), v(0.0, 39.86), v(14.1421, 45.7179));
    let large = sk.add_arc(v(0.0, 0.0), v(0.0, 39.86), v(-34.36, 20.2046));
    let ends = |sk: &Sketch, id| match sk.entity(id).unwrap().geometry {
        Geometry::Arc { center, start, end, .. } => (center, start, end),
        _ => unreachable!(),
    };
    let ((centre, joint, _), (origin, other, _)) = (ends(&sk, small), ends(&sk, large));
    let (foot, top) = sk.endpoints(line).unwrap();
    for (a, b) in [(foot, origin), (top, centre), (joint, other), (joint, line)] {
        sk.add_constraint(ConstraintKind::Coincident { a, b }).unwrap();
    }
    sk.add_constraint(ConstraintKind::Fix { entity: origin }).unwrap();
    sk.add_constraint(ConstraintKind::Radius { curve: small, value: 20.0 }).unwrap();
    assert!(sk.solve().is_solved());
    let rim = v(-28.2843, 28.2843);
    for (handle, from, to, live) in [
        (DragHandle::Point(centre), v(0.0, 59.86), v(0.0, 38.14), 38.14),
        (DragHandle::Entity { id: large, grab: rim }, rim, rim * 1.75, 90.0),
    ] {
        for k in 1..=20 {
            let mut s = sk.clone();
            assert!(s.drag(&[(handle, from.lerp(to, k as f64 / 20.0))]).drag_solved, "move {k} to {live}");
            let (c, e) = (s.point(centre).unwrap(), s.point(joint).unwrap());
            assert!((c - e - v(0.0, 20.0)).length() < 1e-3, "move {k} to {live}: the centre {c:.3?}, the end {e:.3?}");
            assert!(k < 20 || (c.y - live).abs() < 0.3, "the centre {c:.3?}, live {live}");
        }
    }
}

/// Live sk553-trim-drag-slow-fit: a trim drag through a cross's upper arm, then its right arm leaves the corner one
/// Coincident (the arms' ends together), not one per trim.
#[test]
fn trimming_both_arms_of_a_cross_leaves_one_coincident_at_the_corner() {
    let mut sk = Sketch::new();
    let h = sk.add_line(v(0.003, 0.010), v(0.037, 0.010));
    sk.add_constraint(ConstraintKind::Horizontal { a: h, b: None }).unwrap();
    let w = sk.add_line(v(0.028, 0.003), v(0.028, 0.027));
    sk.add_constraint(ConstraintKind::Vertical { a: w, b: None }).unwrap();
    sk.trim(w, v(0.028, 0.0144)).unwrap();
    sk.trim(h, v(0.0311, 0.010)).unwrap();
    // (The arms share the corner point: live's COINCIDENT, the earlier trim's point-on-line one gone.)
    let kinds: Vec<String> = sk.constraints().map(|c| format!("{:?}", c.kind)).collect();
    let shared = sk.endpoints(h).zip(sk.endpoints(w)).map_or(0, |((a, b), (c, d))| [a, b].iter().filter(|p| **p == c || **p == d).count());
    assert_eq!(kinds.iter().filter(|k| k.starts_with("Coincident")).count() + shared, 1, "{kinds:?}, {shared} shared");
}

/// Live ev1213-sketch-drag-free-end-onto-other-line-end, -onto-line-interior: a line drawn PARALLEL to another, its end
/// dragged round: its start stays and the other line turns about its own start, its end going the shortest way.
#[test]
fn a_parallel_lines_dragged_end_turns_the_other_line() {
    let mm = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    for (to, other_end) in [(mm(30.0148, 12.2538), mm(24.0595, -1.0943)), (mm(25.0582, 10.6016), mm(19.5126, -1.8492))] {
        let mut sk = Sketch::new();
        let a = sk.add_line(mm(10.1885, 5.0943), mm(30.0148, 12.2537));
        let b = sk.add_line(mm(12.1161, 20.2393), mm(31.7461, 27.328));
        sk.add_constraint(ConstraintKind::Parallel { a: b, b: a }).unwrap();
        let end = sk.endpoints(b).unwrap().1;
        let from = sk.point(end).unwrap();
        let origin = sk.begin_drag(&[(DragHandle::Point(end), from)]).then(|| sk.clone());
        for k in 1..=25 {
            if let Some(o) = &origin {
                sk.restore_geometry(o);
            }
            sk.drag(&[(DragHandle::Point(end), from.lerp(to, f64::from(k) / 25.0))]);
        }
        let at = |p| sk.point(p).unwrap();
        let ((a0, a1), (b0, _)) = (sk.endpoints(a).unwrap(), sk.endpoints(b).unwrap());
        assert!(at(a0).distance(mm(10.1885, 5.0943)) < 1e-6 && at(b0).distance(mm(12.1161, 20.2393)) < 1e-6, "both starts stay");
        assert!(at(a1).distance(other_end) < 1e-5, "the other line's end {:?}, live {other_end:?}", at(a1));
    }
}

/// Live2 hm1221-userflow4 s331 (two takes): a level line ending on a slanted side, dragged 8 px down by its body, goes all
/// 8 px, its end along the side, its start straight down.
#[test]
fn a_level_line_on_a_slanted_side_follows_the_pointer_down() {
    let mut sk = Sketch::new();
    let side = sk.add_line(v(59.15039, 0.0), v(53.76, 10.93));
    let on = v(59.15039 + (53.76 - 59.15039) * 10.6949 / 10.93, 10.6949);
    let level = sk.add_line(v(42.4693, 10.6949), on);
    let (s, e) = sk.endpoints(level).unwrap();
    let (s0, s1) = sk.endpoints(side).unwrap();
    for kind in [
        ConstraintKind::Fix { entity: s0 },
        ConstraintKind::Fix { entity: s1 },
        ConstraintKind::Horizontal { a: level, b: None },
        ConstraintKind::Coincident { a: e, b: side },
    ] {
        sk.add_constraint(kind).unwrap();
    }
    assert!(sk.solve().is_solved());
    let handles = [(DragHandle::Entity { id: level, grab: v(48.0, 10.6949) }, v(48.0, 9.2728))];
    assert!(sk.begin_drag(&handles));
    assert!(sk.drag(&handles).drag_solved);
    let (s, e) = (sk.point(s).unwrap(), sk.point(e).unwrap());
    assert!((s - v(42.4693, 9.2728)).length() < 1e-3 && (e.y - 9.2728).abs() < 1e-3, "{s} {e}");
}

/// Live2 hm1225-rare-edit s176 (two takes): one piece of a split line dragged up and along: both pieces go up only.
#[test]
fn a_split_lines_piece_moves_both_pieces_across_only() {
    let mut sk = Sketch::new();
    let line = sk.add_line(v(40.2033, 50.2541), v(90.0444, 50.2541));
    let made = sk.split(line, v(55.073, 50.2541)).unwrap();
    let other = made.created.iter().copied().find(|e| sk.kind(*e) == Some(EntityKind::Line)).unwrap();
    assert!(sk.solve().is_solved());
    let grabbed = [line, other].into_iter().find(|l| sk.curve(*l).unwrap().start_point().x < 41.0).unwrap();
    let handles = [(DragHandle::Entity { id: grabbed, grab: v(50.0, 50.2541) }, v(51.9275, 56.0368))];
    assert!(sk.begin_drag(&handles));
    assert!(sk.drag(&handles).drag_solved);
    let mut ends: Vec<_> = [line, other].iter().flat_map(|l| { let (a, b) = sk.endpoints(*l).unwrap(); [sk.point(a).unwrap(), sk.point(b).unwrap()] }).collect();
    ends.sort_by(|a, b| a.x.total_cmp(&b.x));
    for (at, x) in ends.iter().zip([40.2033, 55.073, 55.073, 90.0444]) {
        assert!((*at - v(x, 56.0368)).length() < 1e-3, "{ends:?}");
    }
}

/// Live2 hm1224-ses-slotplate2 s205 (two takes): a side of a slot round a level line dragged up and along moves the slot
/// up only.
#[test]
fn a_level_slots_side_moves_the_slot_across_itself_only() {
    let mut sk = Sketch::new();
    let axis = sk.add_line(v(-39.9279, 15.0074), v(40.0721, 15.0074));
    sk.add_constraint(ConstraintKind::Horizontal { a: axis, b: None }).unwrap();
    sk.slot_around(axis, 20.0).unwrap();
    let cap = sk.entities().find(|e| e.kind() == EntityKind::Arc).unwrap().id;
    sk.add_constraint(ConstraintKind::Diameter { curve: cap, value: 20.0 }).unwrap();
    assert!(sk.solve().is_solved());
    let upper = sk.entities().find(|e| e.kind() == EntityKind::Line && sk.endpoints(e.id).is_some_and(|(a, _)| (sk.point(a).unwrap().y - 25.0074).abs() < 1e-6)).unwrap().id;
    let handles = [(DragHandle::Entity { id: upper, grab: v(25.0, 25.0074) }, v(30.0, 31.8915))];
    assert!(sk.begin_drag(&handles));
    assert!(sk.drag(&handles).drag_solved);
    let (a, b) = sk.endpoints(axis).map(|(a, b)| (sk.point(a).unwrap(), sk.point(b).unwrap())).unwrap();
    assert!((a - v(-39.9279, 21.8915)).length() < 1e-3 && (b - v(40.0721, 21.8915)).length() < 1e-3, "{a} {b}");
}

/// Live2 hm1224-ses-slotplate2 s215, s235 (two takes): a curve that takes its radius from a dimensioned one (a slot's
/// other cap, an equal or a patterned circle), dragged by its rim, moves with the pointer, its size held.
#[test]
fn a_rim_sized_through_another_curve_moves_with_the_pointer() {
    let through = |sk: &Sketch, circle: EntityId, centre: EntityId, rim: DVec2| {
        let handles = [(DragHandle::Entity { id: circle, grab: rim }, rim + v(6.0, -3.0))];
        let mut sk = sk.clone();
        assert!(sk.begin_drag(&handles));
        assert!(sk.drag(&handles).drag_solved);
        let (from, c) = (rim - v(5.0, 0.0), sk.point(centre).unwrap());
        assert!((c - from).length() > 5.0 && ((c - (rim + v(6.0, -3.0))).length() - 5.0).abs() < 1e-6, "the centre {from} at {c}");
    };
    let mut sk = Sketch::new();
    let (a, b) = (sk.add_circle(v(0.0, 0.0), 5.0), sk.add_circle(v(25.0, 0.0), 5.0));
    sk.add_constraint(ConstraintKind::Diameter { curve: a, value: 10.0 }).unwrap();
    let centre = |sk: &Sketch, e: EntityId| match sk.entity(e).unwrap().geometry { Geometry::Circle { center, .. } => center, _ => unreachable!() };
    let (ca, cb) = (centre(&sk, a), centre(&sk, b));
    let mut equal = sk.clone();
    equal.add_constraint(ConstraintKind::Equal { a, b }).unwrap();
    through(&equal, b, cb, v(30.0, 0.0));
    sk.add_constraint(ConstraintKind::PatternLink { seed: ca, inst: cb, ref_seed: ca, ref_inst: cb, k: 1.0 }).unwrap();
    sk.add_constraint(ConstraintKind::PatternLink { seed: a, inst: b, ref_seed: ca, ref_inst: cb, k: 1.0 }).unwrap();
    through(&sk, b, cb, v(30.0, 0.0));
}

/// Live2 hm1223-feel-hook s272 (two takes): the free end of a line whose angle is dimensioned, dragged off its
/// direction, stops nearest the pointer on it.
#[test]
fn an_angled_lines_end_stops_nearest_the_pointer() {
    let mut sk = Sketch::new();
    let origin = sk.add_point(v(0.0, 0.0));
    sk.add_constraint(ConstraintKind::Fix { entity: origin }).unwrap();
    let base = sk.add_line(v(0.0, 0.0), v(100.5083, 0.0));
    let leg = sk.add_line(v(100.5083, 0.0), v(130.2477, -16.9349));
    let ((a, b), (c, end)) = (sk.endpoints(base).unwrap(), sk.endpoints(leg).unwrap());
    let angle = (16.9349f64).atan2(130.2477 - 100.5083);
    for kind in [
        ConstraintKind::Coincident { a, b: origin },
        ConstraintKind::Horizontal { a: base, b: None },
        ConstraintKind::Length { curve: base, value: 100.5083 },
        ConstraintKind::Coincident { a: b, b: c },
        ConstraintKind::Angle { a: base, b: leg, value: angle },
    ] {
        sk.add_constraint(kind).unwrap();
    }
    assert!(sk.solve().is_solved());
    let to = v(136.0, -32.0);
    let handles = [(DragHandle::Point(end), to)];
    assert!(sk.begin_drag(&handles));
    assert!(sk.drag(&handles).drag_solved);
    let (at, corner) = (sk.point(end).unwrap(), v(100.5083, 0.0));
    let along = DVec2::from_angle(-angle);
    let want = corner + along * along.dot(to - corner);
    assert!((at - want).length() < 1e-3, "{at}, nearest {want}");
}

/// Half circle on the right, level bottom 70 long, the top a level line to the filleted left arc; metres.
fn arc_closed_profile(trimmed: bool) -> (Sketch, [EntityId; 6]) {
    let mut sk = Sketch::new();
    let v = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    let [a, b, c, e] = [v(-89.8016, -39.8107), v(-19.8016, -39.8107), v(-19.8016, 10.0712), v(-89.8016, 10.0712)].map(|p| sk.add_point(p));
    let [m, n] = [v(-19.8016, -14.8697), v(-76.861, -14.8697)].map(|p| sk.add_point(p));
    let d = if trimmed { sk.add_point(v(-69.94, 10.0712)) } else { c };
    let bottom = sk.add_line_between(a, b).unwrap();
    let right = sk.add_arc_between(m, b, c).unwrap();
    let top = sk.add_line_between(d, e).unwrap();
    sk.add_arc_between(n, e, a).unwrap();
    for l in [bottom, top] {
        sk.add_constraint(ConstraintKind::Horizontal { a: l, b: None }).unwrap();
    }
    if trimmed {
        sk.add_constraint(ConstraintKind::Coincident { a: c, b: top }).unwrap();
    }
    sk.add_constraint(ConstraintKind::Tangent { a: bottom, b: right }).unwrap();
    sk.add_constraint(ConstraintKind::Length { curve: bottom, value: 0.07 }).unwrap();
    sk.fillet_corner(a, 0.005).unwrap();
    sk.fillet_corner(e, 0.005).unwrap();
    assert!(sk.solve().is_solved());
    (sk, [bottom, right, b, c, m, e])
}

/// [`arc_closed_profile`] with its lines and half circle mirrored, then its top cut short, as in the take: its fillets
/// Equal, the mirror's axis Vertical.
fn mirrored_arc_closed_profile() -> (Sketch, [EntityId; 6]) {
    let (mut sk, ids) = arc_closed_profile(false);
    let v = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    let small: Vec<EntityId> = sk.entities().map(|e| e.id).filter(|a| matches!(sk.curve(*a), Some(Curve2::Arc { radius, .. }) if (radius - 0.005).abs() < 1e-6)).collect();
    let second = sk.constraints().find(|c| matches!(c.kind, ConstraintKind::Radius { curve, .. } if curve == small[1])).unwrap().id;
    sk.remove_constraint(second).unwrap();
    sk.add_constraint(ConstraintKind::Equal { a: small[0], b: small[1] }).unwrap();
    let top = sk.entities().map(|e| e.id).find(|l| sk.kind(*l) == Some(EntityKind::Line) && *l != ids[0]).unwrap();
    let axis = sk.add_line(v(20.1, -59.89), v(20.1, 50.25));
    sk.add_constraint(ConstraintKind::Vertical { a: axis, b: None }).unwrap();
    sk.mirror(&[top, ids[0], ids[1]], axis).unwrap();
    let cutter = sk.add_line(v(-69.94, 30.15), v(-69.94, -24.92));
    sk.trim(cutter, v(-69.94, 20.0)).unwrap();
    sk.trim(top, v(-60.0, 10.0712)).unwrap();
    assert!(sk.solve().is_solved());
    (sk, ids)
}

/// Both pulls of hm1224-ses-arcprofile on the mirrored profile, in the take's 20 moves. Ours threw the top end 100 to
/// 200 mm away.
#[test]
fn a_mirrored_profiles_pulls_are_lives() {
    let v = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    let (mut rim, [bottom, right, b, c, m, _]) = mirrored_arc_closed_profile();
    let mut low = rim.clone();
    drag_in(&mut rim, right, v(5.0, -15.0), v(12.0, -12.0), 20);
    drag_in(&mut low, bottom, v(-20.0, -40.0), v(-13.968, -46.039), 20);
    for (what, sk, live) in [
        ("rim", &rim, [(m, (-19.8, -14.87), 0.02), (b, (-19.8, -46.87), 0.1), (c, (-40.67, 9.39), 1.2)]),
        ("bottom", &low, [(b, (-13.77, -45.85), 0.01), (c, (-19.17, 10.07), 1.0), (m, (-13.77, -17.63), 0.2)]),
    ] {
        for (p, (x, y), within) in live {
            let at = sk.point(p).unwrap() * 1e3;
            assert!((at - DVec2::new(x, y)).length() < within, "{what}: {at:.3}, live ({x}, {y})");
        }
    }
}

/// Live2 hm1224-ses-arcprofile s175 (two takes): the mirrored profile's bottom pulled by its plain end: its fillet goes
/// along, the upper one stays, which puts the free arc between them. Ours kept the lower fillet's x and swung the arc 10 mm.
#[test]
fn a_profiles_bottom_pulled_by_its_end_takes_its_fillet_along() {
    let v = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    for (what, (mut sk, [_, _, b, ..])) in [("plain", arc_closed_profile(false)), ("mirrored", mirrored_arc_closed_profile())] {
        let centre = |sk: &Sketch, near: DVec2| sk.entities().filter_map(|e| if let Geometry::Arc { center, .. } = e.geometry { Some(center) } else { None })
            .min_by(|p, q| sk.point(*p).unwrap().distance(near).total_cmp(&sk.point(*q).unwrap().distance(near))).unwrap();
        let on = [v(-88.5181, -34.8107), v(-88.5181, 5.0712), v(-76.8614, -14.8697)].map(|at| centre(&sk, at));
        let (from, to) = (sk.point(b).unwrap(), v(-13.7683, -45.8483));
        assert!(sk.begin_drag(&[(DragHandle::Point(b), from)]));
        for i in 1..=20 {
            assert!(sk.drag(&[(DragHandle::Point(b), from.lerp(to, f64::from(i) / 20.0))]).drag_solved, "{what}: step {i}");
        }
        for (p, live) in on.into_iter().chain([b]).zip([v(-83.0654, -40.8483), v(-88.5181, 5.0712), v(-75.7909, -16.7010), to]) {
            let at = sk.point(p).unwrap();
            assert!(at.distance(live) < 5e-5, "{what}: {:.4}, live {:.4}", at * 1e3, live * 1e3);
        }
    }
}

/// Live2 hm1224-ses-arcprofile s170 and s200 (two takes): the half circle or its mirrored copy pulled by its rim: the
/// free arc across from it keeps its upper end and its radius, or the least one that reaches. Ours kept the top side's
/// height, which moved that arc's end. (The pointer where live's own half circle puts it: whole pixels of 0.28 mm there.)
#[test]
fn a_rim_pull_keeps_the_free_arc_across() {
    let v = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    for (what, mirrored, from, to, low, top, centre, radius) in [
        ("rim", false, v(5.0, -15.0), v(12.0692, -11.9938), v(-19.8017, -46.87), v(-40.67, 9.39), v(-90.42, -18.74), 28.135),
        ("copy's rim", true, v(35.0, -15.0), v(28.9563, -11.9960), v(-19.8017, -46.0477), v(-39.2816, 9.4737), v(-85.8574, -18.2279), 28.098),
    ] {
        let (mut sk, [_, right, b, c, ..]) = mirrored_arc_closed_profile();
        let arcs: Vec<(EntityId, f64)> = sk.entities().filter_map(|e| match sk.curve(e.id) {
            Some(Curve2::Arc { radius, .. }) => Some((e.id, radius)),
            _ => None,
        }).collect();
        let free = arcs.iter().find(|(_, r)| (r - 0.028098).abs() < 1e-5).unwrap().0;
        let copy = arcs.iter().find(|(id, r)| *id != right && (r - 0.024941).abs() < 1e-5).unwrap().0;
        drag_in(&mut sk, if mirrored { copy } else { right }, from, to, 20);
        let Some(Curve2::Arc { center, radius: r, .. }) = sk.curve(free) else { panic!("{what}: an arc") };
        assert!((r * 1e3 - radius).abs() < 0.01, "{what}: r {:.4}, live {radius}", r * 1e3);
        for (part, at, live) in [("centre", center, centre), ("low end", sk.point(b).unwrap(), low), ("top end", sk.point(c).unwrap(), top)] {
            assert!(at.distance(live) < 5e-5, "{what}, {part}: {:.4}, live {:.4}", at * 1e3, live * 1e3);
        }
    }
}

/// Live2 hm1224-ses-arcprofile s185 (two takes): the free arc pulled out by its rim: its centre stays, its corner with the
/// bottom side slides along it 70 mm from the half circle's end, which goes along whole, its top end straight onto the
/// moved circle. Ours moved the free arc's centre instead. (The pointer where live's own radius puts it.)
#[test]
fn a_free_arcs_rim_pull_takes_the_half_circle_across_along() {
    let v = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    let (mut sk, [_, right, b, ..]) = mirrored_arc_closed_profile();
    let free = sk.entities().map(|e| e.id).find(|a| matches!(sk.curve(*a), Some(Curve2::Arc { radius, .. }) if (radius - 0.028098).abs() < 1e-5)).unwrap();
    let out = v(-112.0, -14.0) - v(-76.861, -14.870);
    drag_in(&mut sk, free, v(-105.0, -15.0), v(-76.861, -14.870) + out.normalize() * 0.035001, 1);
    let circle = |id| match sk.curve(id) {
        Some(Curve2::Arc { center, radius, .. }) => (center, radius * 1e3),
        other => panic!("an arc, not {other:?}"),
    };
    let ((centre, r), (across, half)) = (circle(free), circle(right));
    assert!((r - 35.001).abs() < 2e-3 && (half - 24.941).abs() < 2e-3, "r {r:.4} and {half:.4}, live 35.001 and 24.941");
    let (s, e) = sk.endpoints(right).unwrap();
    let top = if sk.point(s).unwrap().y > sk.point(e).unwrap().y { s } else { e };
    for (part, at, live) in [
        ("centre", centre, v(-76.861, -14.870)),
        ("half circle's bottom end", sk.point(b).unwrap(), v(-31.418, -39.811)),
        ("half circle's centre", across, v(-31.418, -14.870)),
        ("half circle's top end", sk.point(top).unwrap(), v(-20.888, 7.739)),
    ] {
        assert!(at.distance(live) < 5e-6, "{part}: {:.4}, live {:.4}", at * 1e3, live * 1e3);
    }
}

/// Live2 hm1224-dimown-radius s486 and s510: an arc with a Radius of its own dragged by its rim goes along whole, and
/// each end straight onto the moved circle. Ours carried the ends along with the centre, 1.5 mm off.
#[test]
fn a_dimensioned_arcs_free_ends_go_straight_onto_its_moved_circle() {
    let v = |(x, y): (f64, f64)| DVec2::new(x, y) * 1e-3;
    for (centre, ends, to, live) in [
        ((-110.7698, 84.0378), [(-129.697, 75.3124), (-91.972, 75.037)], (-111.4372, 87.1608), [(-128.9206, 75.8162), (-93.7464, 76.1422)]),
        ((-61.1311, 85.4347), [(-82.0588, 77.5153), (-40.2033, 77.5153)], (-61.7416, 88.6153), [(-81.3782, 77.8871), (-41.8516, 78.3647)]),
    ] {
        let mut sk = Sketch::new();
        let arc = sk.add_arc(v(centre), v(ends[0]), v(ends[1]));
        let r = v(centre).distance(v(ends[0]));
        sk.add_constraint(ConstraintKind::Radius { curve: arc, value: r }).unwrap();
        assert!(sk.solve().is_solved());
        // A press on the rim, pulled so that the centre goes where live's did.
        let along = v(to) - v(centre);
        let grab = v(centre) - along.normalize() * r;
        drag_in(&mut sk, arc, grab, grab + along, 1);
        let Geometry::Arc { center, start, end } = sk.entity(arc).unwrap().geometry else { panic!("an arc") };
        for (p, want) in [(center, to), (start, live[0]), (end, live[1])] {
            let at = sk.point(p).unwrap();
            assert!(at.distance(v(want)) < 2e-6, "{:.4}, live {want:?}", at * 1e3);
        }
    }
}

fn drag_in(sk: &mut Sketch, id: EntityId, from: DVec2, to: DVec2, steps: u32) {
    let mut last = from;
    sk.begin_drag(&[(DragHandle::Entity { id, grab: from }, from)]);
    for i in 1..=steps {
        let at = from.lerp(to, f64::from(i) / f64::from(steps));
        assert!(sk.drag(&[(DragHandle::Entity { id, grab: last }, at)]).drag_solved, "step {i} of {steps}");
        last = at;
    }
}

/// Live2 hm1224-ses-arcprofile s169: the half circle's rim pulled from (5, -15) to (12, -12): r32 about the same centre,
/// its bottom end below it, its top end at (-40.67, 9.39) on the top side, which live lowers by 0.7 mm and ours keeps.
/// Ours didn't move.
#[test]
fn an_arcs_rim_pulled_slides_its_end_along_the_level_side() {
    for (trimmed, steps) in [(true, 1), (true, 20), (false, 1), (false, 20)] {
        let (mut sk, [_, right, b, c, m, _]) = arc_closed_profile(trimmed);
        drag_in(&mut sk, right, DVec2::new(5.0, -15.0) * 1e-3, DVec2::new(12.0, -12.0) * 1e-3, steps);
        for (p, live, within) in [(m, (-19.8, -14.87), 0.01), (b, (-19.8, -46.87), 0.1), (c, (-40.67, 9.39), 1.2)] {
            let at = sk.point(p).unwrap() * 1e3;
            assert!((at - DVec2::new(live.0, live.1)).length() < within, "trimmed {trimmed}, {steps} steps: {at:?}, live {live:?}");
        }
    }
}

/// Live2 hm1224-ses-arcprofile s174: the bottom pulled from (-20, -40) to (-14, -46) goes 6 mm right and down, the top
/// side stays, the half circle grows to r28.2 with its top end within 1 mm of its place. Ours threw the top to y = 702.
#[test]
fn a_profiles_bottom_pulled_leaves_its_top() {
    for (trimmed, steps) in [(true, 1), (true, 20), (false, 1), (false, 20)] {
        let (mut sk, [bottom, _, b, c, m, _]) = arc_closed_profile(trimmed);
        drag_in(&mut sk, bottom, DVec2::new(-20.0, -40.0) * 1e-3, DVec2::new(-13.968, -46.039) * 1e-3, steps);
        for (p, live, within) in [(b, (-13.77, -45.85), 0.01), (c, (-19.17, 10.07), 1.0), (m, (-13.77, -17.63), 0.2)] {
            let at = sk.point(p).unwrap() * 1e3;
            assert!((at - DVec2::new(live.0, live.1)).length() < within, "trimmed {trimmed}, {steps} steps: {at:?}, live {live:?}");
        }
    }
}

/// Live2 hm1227-arccentre2 to -arccentre7: a free arc dragged by its centre keeps one of its ends, whichever was drawn first
/// and wherever it is pulled; the other slides along its ray from the new centre. [centre, start, end] before and after.
#[test]
fn an_arc_dragged_by_its_centre_keeps_the_end_live_keeps() {
    type Arc = [(f64, f64); 3];
    let cases: &[(&str, Arc, Arc)] = &[
        ("arccentre2 s28", [(60.03, 30.15), (78.20, 30.15), (60.03, 48.33)], [(65.26, 24.09), (78.20, 30.15), (62.25, 38.06)]),
        ("arccentre2 s35", [(65.26, 24.09), (78.20, 30.15), (62.25, 38.06)], [(57.00, 27.12), (78.20, 30.15), (66.26, 46.44)]),
        ("arccentre2 s60", [(-39.93, 30.15), (-39.93, 48.05), (-22.03, 30.15)], [(-34.97, 24.09), (-37.87, 38.09), (-22.03, 30.15)]),
        ("arccentre2 s67", [(-34.97, 24.09), (-37.87, 38.09), (-22.03, 30.15)], [(-42.96, 27.12), (-34.05, 46.30), (-22.03, 30.15)]),
        ("arccentre3 s28", [(60.03, 30.15), (60.03, 48.05), (42.13, 30.15)], [(65.26, 24.09), (60.16, 47.45), (42.13, 30.15)]),
        ("arccentre3 s35", [(65.26, 24.09), (60.16, 47.45), (42.13, 30.15)], [(57.00, 27.12), (59.33, 42.12), (42.13, 30.15)]),
        ("arccentre3 s60", [(-39.93, 30.15), (-39.93, 12.25), (-22.03, 30.15)], [(-34.97, 24.09), (-39.93, 12.25), (-23.35, 29.54)]),
        ("arccentre3 s67", [(-34.97, 24.09), (-39.93, 12.25), (-23.35, 29.54)], [(-42.96, 27.12), (-39.93, 12.25), (-27.90, 28.98)]),
        ("arccentre3 s92", [(60.33, -45.05), (60.03, -62.92), (78.20, -44.75)], [(65.26, -50.80), (60.03, -62.92), (77.21, -45.21)]),
        ("arccentre3 s99", [(65.26, -50.80), (60.03, -62.92), (77.21, -45.21)], [(57.00, -47.78), (60.03, -62.92), (72.32, -45.83)]),
        ("arccentre3 s124", [(-39.82, -44.91), (-39.93, -26.85), (-21.75, -44.75)], [(-34.97, -50.80), (-37.92, -36.57), (-21.75, -44.75)]),
        ("arccentre3 s131", [(-34.97, -50.80), (-37.92, -36.57), (-21.75, -44.75)], [(-42.96, -47.78), (-34.17, -28.24), (-21.75, -44.75)]),
        ("arccentre4 s28", [(-79.86, -15.29), (-59.75, 0.14), (-99.96, 0.14)], [(-69.12, -14.73), (-50.87, 14.24), (-99.96, 0.14)]),
        ("arccentre4 s38", [(-79.86, -15.29), (-59.75, 0.14), (-99.96, 0.14)], [(-90.60, -14.73), (-74.77, -7.10), (-99.96, 0.14)]),
        ("arccentre4 s86", [(30.15, -15.01), (50.12, 0.14), (10.19, 0.14)], [(41.03, -14.73), (58.88, 14.48), (10.19, 0.14)]),
        ("arccentre4 s96", [(30.15, -15.01), (50.12, 0.14), (10.19, 0.14)], [(19.28, -14.73), (34.97, -7.16), (10.19, 0.14)]),
        ("arccentre4 s144", [(109.70, 39.90), (128.04, 40.07), (110.15, 58.24)], [(120.89, 40.07), (128.04, 40.07), (117.24, 46.23)]),
        ("arccentre4 s154", [(109.70, 39.90), (128.04, 40.07), (110.15, 58.24)], [(99.41, 40.07), (128.04, 40.07), (113.98, 64.72)]),
        ("arccentre4 s164", [(109.70, 39.90), (128.04, 40.07), (110.15, 58.24)], [(110.15, 50.80), (128.04, 40.07), (110.15, 71.68)]),
        ("arccentre4 s174", [(109.70, 39.90), (128.04, 40.07), (110.15, 58.24)], [(110.15, 29.33), (128.04, 40.07), (110.15, 50.20)]),
        ("arccentre5 s28", [(-112.84, 62.15), (-126.94, 62.09), (-112.90, 48.05)], [(-104.91, 59.07), (-118.39, 60.92), (-112.90, 48.05)]),
        ("arccentre5 s53", [(-46.81, 62.03), (-34.70, 69.25), (-58.93, 69.25)], [(-38.83, 59.07), (-30.36, 79.95), (-58.93, 69.25)]),
        ("arccentre5 s78", [(33.07, 62.12), (46.26, 67.05), (20.93, 69.25)], [(41.03, 59.07), (53.38, 77.92), (20.93, 69.25)]),
        ("arccentre5 s103", [(97.18, 62.12), (109.32, 69.25), (83.99, 67.05)], [(105.19, 59.07), (113.70, 80.06), (83.99, 67.05)]),
        ("arccentre5 s128", [(-112.90, 3.13), (-126.12, -1.51), (-99.68, -1.51)], [(-104.91, 0.00), (-126.12, -1.51), (-84.50, -5.91)]),
        ("arccentre5 s153", [(-46.98, 2.73), (-60.03, -1.51), (-35.52, -4.82)], [(-38.83, 0.00), (-60.03, -1.51), (-26.80, -17.53)]),
        ("arccentre5 s178", [(33.21, 2.73), (21.75, -4.82), (46.26, -1.51)], [(41.03, 0.00), (21.75, -4.82), (60.11, -5.52)]),
        ("arccentre5 s203", [(97.20, 3.17), (107.12, 13.08), (87.29, -6.75)], [(105.19, 0.00), (107.98, 18.92), (87.29, -6.75)]),
        ("arccentre5 s228", [(-112.90, -56.86), (-122.81, -66.78), (-102.99, -46.95)], [(-104.91, -59.89), (-122.81, -66.78), (-102.09, -40.92)]),
        ("arccentre5 s253", [(-46.81, -56.86), (-56.73, -46.95), (-36.90, -66.78)], [(-38.83, -59.89), (-44.62, -55.70), (-36.90, -66.78)]),
        ("arccentre5 s303", [(97.20, -59.00), (93.62, -70.36), (100.78, -70.36)], [(105.19, -59.89), (93.62, -70.36), (99.14, -74.27)]),
        ("arccentre6 s28", [(-112.91, 61.88), (-99.68, 67.05), (-123.64, 71.18)], [(-104.91, 59.07), (-92.69, 77.72), (-123.64, 71.18)]),
        ("arccentre6 s53", [(-46.86, 62.05), (-33.32, 65.67), (-56.73, 72.01)], [(-38.83, 59.07), (-24.69, 76.03), (-56.73, 72.01)]),
        ("arccentre6 s78", [(33.22, 62.40), (46.81, 64.57), (24.23, 72.83)], [(41.03, 59.07), (56.76, 74.04), (24.23, 72.83)]),
        ("arccentre6 s103", [(97.07, 62.11), (110.97, 63.47), (89.22, 73.66)], [(105.19, 59.07), (110.97, 63.47), (99.82, 63.97)]),
        ("arccentre6 s128", [(-112.93, 2.74), (-103.81, 13.91), (-117.58, 16.38)], [(-104.91, 0.00), (-103.28, 20.64), (-117.58, 16.38)]),
        ("arccentre6 s153", [(-46.75, 3.10), (-36.07, 12.25), (-49.29, 16.93)], [(-38.83, 0.00), (-34.46, 19.42), (-49.29, 16.93)]),
        ("arccentre6 s178", [(32.92, 2.98), (44.61, 11.15), (31.94, 17.21)], [(41.03, 0.00), (44.61, 11.15), (35.56, 10.36)]),
        ("arccentre6 s203", [(97.04, 3.00), (103.81, 4.82), (92.25, 8.12)], [(105.19, 0.00), (100.99, 14.69), (92.25, 8.12)]),
        ("arccentre6 s228", [(-112.85, -56.76), (-126.12, -61.54), (-102.16, -65.95)], [(-104.91, -59.89), (-126.12, -61.54), (-96.11, -79.25)]),
        ("arccentre6 s253", [(-46.99, -57.17), (-60.58, -59.34), (-38.00, -67.60)], [(-38.83, -59.89), (-60.58, -59.34), (-36.51, -81.53)]),
        ("arccentre6 s278", [(33.18, -56.66), (19.00, -56.86), (40.20, -68.98)], [(41.03, -59.89), (31.99, -58.65), (40.20, -68.98)]),
        ("arccentre7 s28", [(-112.96, 54.82), (-89.49, 60.99), (-126.39, 75.04)], [(-104.91, 52.18), (-77.68, 67.74), (-126.39, 75.04)]),
        ("arccentre7 s53", [(-46.89, 55.14), (-23.41, 60.44), (-60.03, 75.31)], [(-38.83, 52.18), (-23.41, 60.44), (-50.65, 65.08)]),
        ("arccentre7 s78", [(33.25, 55.02), (56.73, 60.17), (20.38, 75.31)], [(41.03, 52.18), (56.73, 60.17), (29.30, 65.32)]),
        ("arccentre7 s103", [(97.24, 55.48), (120.61, 59.89), (84.54, 75.59)], [(105.19, 52.18), (120.61, 59.89), (93.78, 65.11)]),
        ("arccentre7 s128", [(-112.84, -47.54), (-136.31, -53.56), (-99.68, -67.88)], [(-104.91, -50.80), (-122.70, -52.37), (-99.68, -67.88)]),
        ("arccentre7 s153", [(-46.84, -48.09), (-70.22, -53.01), (-33.87, -68.15)], [(-38.83, -50.80), (-56.82, -52.07), (-33.87, -68.15)]),
        ("arccentre7 s178", [(33.10, -47.74), (9.64, -52.73), (45.71, -68.15)], [(41.03, -50.80), (23.09, -51.91), (45.71, -68.15)]),
        ("arccentre7 s203", [(97.13, -47.86), (73.52, -52.46), (109.60, -68.43)], [(105.19, -50.80), (87.05, -51.75), (109.60, -68.43)]),
        ("arccentre7 s253", [(-46.46, 4.13), (-42.41, -2.34), (-42.41, 10.60)], [(-38.83, 0.00), (-42.41, -2.34), (-40.19, 4.05)]),
        ("arccentre7 s278", [(32.69, 4.13), (28.64, 10.60), (28.64, -2.34)], [(41.03, 0.00), (31.45, 8.20), (28.64, -2.34)]),
        ("arccentre7 s303", [(96.81, 4.24), (99.13, -3.72), (103.81, 8.67)], [(105.19, 0.00), (99.13, -3.72), (104.08, 7.02)]),
    ];
    for (take, before, after) in cases {
        let mm = |p: (f64, f64)| DVec2::new(p.0, p.1) * 1e-3;
        let mut sk = Sketch::new();
        let arc = sk.add_arc(mm(before[0]), mm(before[1]), mm(before[2]));
        let Some(Geometry::Arc { center, start, end }) = sk.entity(arc).map(|e| e.geometry.clone()) else { panic!() };
        let was = sk.clone();
        sk.begin_drag(&[(DragHandle::Point(center), mm(before[0]))]);
        for k in 1..=4 {
            sk.restore_geometry(&was);
            assert!(sk.drag(&[(DragHandle::Point(center), mm(before[0]).lerp(mm(after[0]), f64::from(k) / 4.0))]).drag_solved);
        }
        for (p, live) in [center, start, end].into_iter().zip(after) {
            let at = sk.point(p).unwrap() * 1e3;
            assert!((at - DVec2::new(live.0, live.1)).length() < 0.05, "{take}: {at:?}, live {live:?}");
        }
    }
}

/// An angle beside a sketch's one length: the length typed anew still scales the whole sketch about the Origin its line
/// stands on (live2 hm1229-dim-behindcorner s74, s84).
#[test]
fn a_first_length_scales_beside_an_angle() {
    let mut sk = Sketch::new();
    let origin = sk.add_point(DVec2::ZERO);
    sk.set_external(origin, true).unwrap();
    let mm = |x: f64, y: f64| v(x, y) * 1e-3;
    let (foot, top, near, free) = (sk.add_point(DVec2::ZERO), sk.add_point(mm(0.0, 40.0)), sk.add_point(mm(0.0, 40.0)), sk.add_point(mm(25.0172, 14.9828)));
    let (plumb, slant) = (sk.add_line_between(foot, top).unwrap(), sk.add_line_between(near, free).unwrap());
    for k in [
        ConstraintKind::Coincident { a: origin, b: foot },
        ConstraintKind::Coincident { a: top, b: near },
        ConstraintKind::Vertical { a: plumb, b: None },
    ] {
        sk.add_constraint(k).unwrap();
    }
    let length = sk.add_constraint(ConstraintKind::Length { curve: plumb, value: 0.04 }).unwrap();
    sk.add_constraint(ConstraintKind::Angle { a: plumb, b: slant, value: 45f64.to_radians() }).unwrap();
    assert!(sk.solve().is_solved());
    for (typed, live) in [(70.0, (43.78, 26.22)), (15.0, (9.38, 5.62))] {
        sk.set_dimension_value(length, typed * 1e-3).unwrap();
        sk.scale_for_edit(length);
        assert!(sk.solve_with(&sk.dimension_edit_options(length)).is_solved());
        let at = sk.point(free).unwrap() * 1e3;
        assert!((at - v(live.0, live.1)).length() < 0.02, "{typed} mm: {at:?}, live {live:?}");
    }
}

/// Two arcs that meet from outside, the first round the Origin: its radius typed anew carries the second along, still
/// outside, and its own free end keeps its angle (live2 hm1229-dim-behindmain s149, s159).
#[test]
fn a_typed_radius_carries_the_arc_on_its_end() {
    let mm = |x: f64, y: f64| v(x, y) * 1e-3;
    let mut sk = Sketch::new();
    let origin = sk.add_point(DVec2::ZERO);
    sk.set_external(origin, true).unwrap();
    let plumb = sk.add_line(DVec2::ZERO, mm(0.0, 60.0));
    let large = sk.add_arc(DVec2::ZERO, mm(0.0, 40.0), mm(-34.48, 20.275));
    let small = sk.add_arc(mm(0.0, 60.0), mm(0.0, 40.0), mm(14.1421, 45.8579));
    let slant = sk.add_line(mm(0.0, 60.0), mm(14.1421, 45.8579));
    let ends = |sk: &Sketch, e| sk.endpoints(e).unwrap();
    let centre = |sk: &Sketch, e| sk.entity(e).unwrap().center().unwrap();
    let ((foot, top), (meet, free), (near, far), (from, to)) = (ends(&sk, plumb), ends(&sk, large), ends(&sk, small), ends(&sk, slant));
    let (large_at, small_at) = (centre(&sk, large), centre(&sk, small));
    for (a, b) in [(origin, foot), (large_at, foot), (meet, plumb), (small_at, top), (near, meet), (from, top), (far, to)] {
        sk.add_constraint(ConstraintKind::Coincident { a, b }).unwrap();
    }
    sk.add_constraint(ConstraintKind::Vertical { a: plumb, b: None }).unwrap();
    let radius = sk.add_constraint(ConstraintKind::Radius { curve: large, value: 0.04 }).unwrap();
    sk.add_constraint(ConstraintKind::Radius { curve: small, value: 0.02 }).unwrap();
    sk.add_constraint(ConstraintKind::Angle { a: plumb, b: slant, value: 45f64.to_radians() }).unwrap();
    assert!(sk.solve().is_solved());
    for (typed, live) in [
        (80.0, [(0.0, 100.0), (0.0, 80.0), (-68.96, 40.55), (14.14, 85.86)]),
        (20.0, [(0.0, 40.0), (0.0, 20.0), (-17.24, 10.14), (14.14, 25.86)]),
    ] {
        sk.set_dimension_value(radius, typed * 1e-3).unwrap();
        sk.scale_for_edit(radius);
        assert!(sk.solve_with(&sk.dimension_edit_options(radius)).is_solved());
        for (what, p, live) in [("the small centre", small_at, live[0]), ("where they meet", meet, live[1]), ("the free end", free, live[2]), ("the slant line's end", to, live[3])] {
            let at = sk.point(p).unwrap() * 1e3;
            assert!((at - v(live.0, live.1)).length() < 0.02, "{typed} mm, {what}: {at:?}, live {live:?}");
        }
    }
}

/// A line's new length with its end sized to another line: its loose start moves, there and back, and the other line
/// stays (live2 hm1229-dim-behindpp s135, s145).
#[test]
fn a_lines_new_length_moves_the_end_nothing_is_sized_to() {
    let mut sk = Sketch::new();
    let line = sk.add_line(v(-59.8621, 40.1379), v(-19.8621, 40.1379));
    let other = sk.add_line(v(20.3316, 60.3733), v(45.435, 80.5113));
    sk.add_constraint(ConstraintKind::Horizontal { a: line, b: None }).unwrap();
    let (loose, sized) = sk.endpoints(line).unwrap();
    let (near, far) = sk.endpoints(other).unwrap();
    let length = sk.add_constraint(ConstraintKind::Length { curve: line, value: 40.0 }).unwrap();
    sk.add_constraint(ConstraintKind::Distance { a: sized, b: near, value: 45.0, mode: DistanceMode::Center }).unwrap();
    assert!(sk.solve().is_solved());
    let still = [sized, near, far].map(|p| (p, sk.point(p).unwrap()));
    for value in [60.0, 40.0] {
        sk.set_dimension_value(length, value).unwrap();
        let free = sk.free_line_edit_options(length).expect("a free line");
        sk.place_free_line(length);
        assert!(sk.solve_with(&free).is_solved());
        for (p, was) in still {
            let now = sk.point(p).unwrap();
            assert!((now - was).length() < 1e-3, "{value} typed: {was:.3?} went to {now:.3?}");
        }
        let at = sk.point(loose).unwrap();
        assert!((at - v(-19.8621 - value, 40.1379)).length() < 1e-2, "{value} typed: the loose end {at:.3?}");
    }
}

/// live2 hm1228-sk-ofscusp2 s93: a second square's upright side keeps its lower end, whichever end the solve of the
/// width left a rounding error further left.
#[test]
fn an_upright_side_typed_shorter_keeps_its_lower_end() {
    for noise in [-1e-13, 0.0, 1e-13] {
        let mut sk = Sketch::new();
        let first = sk.corner_rectangle(v(0.0, 0.0), v(0.036, 0.036));
        let origin = sk.add_point(v(0.0, 0.0));
        sk.set_external(origin, true).unwrap();
        sk.add_constraint(ConstraintKind::Coincident { a: first.points[0], b: origin }).unwrap();
        sk.add_constraint(ConstraintKind::Length { curve: first.curves[0], value: 0.036 }).unwrap();
        sk.add_constraint(ConstraintKind::Length { curve: first.curves[1], value: 0.036 }).unwrap();
        let second = sk.corner_rectangle(v(0.010034, 0.008061), v(0.028034, 0.028025));
        sk.add_constraint(ConstraintKind::Length { curve: second.curves[0], value: 0.018 }).unwrap();
        let height = sk.add_constraint(ConstraintKind::Length { curve: second.curves[1], value: 0.019964 }).unwrap();
        assert!(sk.solve().is_solved());
        let top = sk.point(second.points[2]).unwrap();
        sk.set_point(second.points[2], top + v(noise, 0.0)).unwrap();
        sk.set_dimension_value(height, 0.018).unwrap();
        assert!(sk.solve_with(&sk.dimension_edit_options(height)).is_solved());
        let (low, high) = (sk.point(second.points[0]).unwrap(), sk.point(second.points[2]).unwrap());
        assert!((low - v(0.010034, 0.008061)).length() < 1e-8 && (high - v(0.028034, 0.026061)).length() < 1e-8, "noise {noise}: {low} {high}");
    }
}
