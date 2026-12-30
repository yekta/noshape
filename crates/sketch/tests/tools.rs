use noshape_sketch::*;
use std::f64::consts::PI;

fn v(x: f64, y: f64) -> DVec2 {
    DVec2::new(x, y)
}

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

#[test]
fn trim_line_end_and_middle() {
    let mut sk = Sketch::new();
    let h = sk.add_line(v(0.0, 0.0), v(10.0, 0.0));
    let v1 = sk.add_line(v(3.0, -1.0), v(3.0, 1.0));
    let v2 = sk.add_line(v(7.0, -1.0), v(7.0, 1.0));
    // trim the left end
    let r = sk.trim(h, v(1.0, 0.0)).unwrap();
    assert!(r.modified.contains(&h));
    let c = sk.curve(h).unwrap();
    assert!((c.start_point() - v(3.0, 0.0)).length() < 1e-9, "{c:?}");
    assert!((c.end_point() - v(10.0, 0.0)).length() < 1e-9);
    // trim the middle piece (between the vertical lines)
    let mut sk2 = Sketch::new();
    let h2 = sk2.add_line(v(0.0, 0.0), v(10.0, 0.0));
    sk2.add_line(v(3.0, -1.0), v(3.0, 1.0));
    sk2.add_line(v(7.0, -1.0), v(7.0, 1.0));
    let r = sk2.trim(h2, v(5.0, 0.0)).unwrap();
    assert_eq!(r.created.iter().filter(|e| sk2.kind(**e) == Some(EntityKind::Line)).count(), 1);
    let a = sk2.curve(h2).unwrap();
    assert!((a.end_point() - v(3.0, 0.0)).length() < 1e-9);
    let rep = sk2.solve();
    assert!(rep.is_solved(), "{rep:?}");
    // Live: the pieces are Coincident curve to curve.
    let piece = r.created.iter().copied().find(|e| sk2.kind(*e) == Some(EntityKind::Line)).unwrap();
    assert!(sk2.constraints().any(|c| c.kind == ConstraintKind::Coincident { a: h2, b: piece }));
    // an arc trimmed in its middle: Coincident pieces on one centre, nothing redundant
    let mut sk4 = Sketch::new();
    let arc = sk4.add_arc(v(0.0, 0.0), v(5.0, 0.0), v(-5.0, 0.0));
    sk4.add_line(v(2.0, 0.0), v(2.0, 6.0));
    sk4.add_line(v(-2.0, 0.0), v(-2.0, 6.0));
    let before = sk4.solve().dof;
    let r = sk4.trim(arc, v(0.0, 5.0)).unwrap();
    let piece = r.created.iter().copied().find(|e| sk4.kind(*e) == Some(EntityKind::Arc)).unwrap();
    assert!(sk4.constraints().any(|c| c.kind == ConstraintKind::Coincident { a: arc, b: piece }));
    let rep = sk4.solve();
    assert!(rep.is_solved(), "{rep:?}");
    assert_eq!(rep.dof, before, "the pieces keep the arc's freedom");
    // the endpoints stay on the cutting lines when those move
    let mut sk3 = sk.clone();
    let (s, _) = sk3.endpoints(v1).unwrap();
    sk3.solve();
    let rep = sk3.drag(&[(DragHandle::Entity { id: v1, grab: v(3.0, 0.5) }, v(4.0, 0.5))]);
    assert!(rep.is_solved(), "{rep:?}");
    let hs = sk3.curve(h).unwrap().start_point();
    assert!(sk3.curve(v1).unwrap().distance(hs) < 1e-8);
    let _ = (s, v2);
}

/// Live te150g-p2b: a trimmed-off end held Horizontal to another point stays a Point, Coincident on the trimmed line.
#[test]
fn a_trimmed_off_end_held_by_a_relation_stays_a_point() {
    let mut sk = Sketch::new();
    let other = sk.add_point(v(-20.0, 0.0));
    let h = sk.add_line(v(5.1, 0.0), v(39.8, 0.0));
    sk.add_line(v(15.0, -10.0), v(15.0, 10.0));
    let (s, _) = sk.endpoints(h).unwrap();
    sk.add_constraint(ConstraintKind::Horizontal { a: s, b: Some(other) }).unwrap();
    sk.trim(h, v(9.0, 0.0)).unwrap();
    assert!((sk.curve(h).unwrap().start_point() - v(15.0, 0.0)).length() < 1e-9);
    assert_eq!(sk.kind(s), Some(EntityKind::Point));
    assert!(sk.constraints().any(|c| c.kind == ConstraintKind::Coincident { a: s, b: h }));
    assert!(sk.constraints().any(|c| c.kind == ConstraintKind::Horizontal { a: s, b: Some(other) }));
    assert!(sk.solve().is_solved());
    // With nothing holding it, the end goes.
    let mut sk = Sketch::new();
    let h = sk.add_line(v(5.1, 0.0), v(39.8, 0.0));
    sk.add_line(v(15.0, -10.0), v(15.0, 10.0));
    let (s, _) = sk.endpoints(h).unwrap();
    sk.trim(h, v(9.0, 0.0)).unwrap();
    assert_eq!(sk.kind(s), None);
}

/// Live ea167-trim and ea167-trim-line-first: a quarter ellipse trimmed away whole leaves its ends that are level or
/// plumb with its centre, on the origin; an end only Coincident on a line goes.
/// Live2 hm1223-arcscorner--t2 s195 (its constraintRefs), hm1223-arcsdrag s191: a D shape's upright level with the middles
/// of its bottom and top, trimmed at both, ends on those midpoints; dragged 4 mm it moves nothing.
#[test]
fn an_upright_trimmed_at_two_sides_middles_stays_on_them() {
    let mut sk = Sketch::new();
    let bottom = sk.add_line(v(10.0, 0.0), v(30.0, 0.0));
    let (corner, right) = sk.endpoints(bottom).unwrap();
    let centre = sk.add_point(v(30.0, 10.0));
    let top = sk.add_line(v(30.0, 20.0), v(10.0, 20.0));
    let (high, left_top) = sk.endpoints(top).unwrap();
    let arc = sk.add_arc_between(centre, right, high).unwrap();
    let left = sk.add_line_between(left_top, corner).unwrap();
    let (low, up) = (sk.add_point(v(20.0, 0.0)), sk.add_point(v(20.0, 20.0)));
    let upright = sk.add_line(v(20.0, -4.8), v(20.0, 25.1));
    let (from, to) = sk.endpoints(upright).unwrap();
    for k in [
        ConstraintKind::Fix { entity: corner },
        ConstraintKind::Horizontal { a: bottom, b: None },
        ConstraintKind::Length { curve: bottom, value: 20.0 },
        ConstraintKind::Vertical { a: left, b: None },
        ConstraintKind::Horizontal { a: top, b: None },
        ConstraintKind::Tangent { a: arc, b: bottom },
        ConstraintKind::Radius { curve: arc, value: 10.0 },
        ConstraintKind::Midpoint { point: low, curve: bottom },
        ConstraintKind::Midpoint { point: up, curve: top },
        ConstraintKind::Vertical { a: from, b: Some(low) },
        ConstraintKind::Vertical { a: to, b: Some(up) },
    ] {
        sk.add_constraint(k).unwrap();
    }
    sk.trim(upright, v(20.0, -2.5)).unwrap();
    sk.trim(upright, v(20.0, 22.5)).unwrap();
    let (a, b) = sk.endpoints(upright).unwrap();
    let tied = |p: EntityId, q: EntityId| sk.constraints().any(|c| matches!(c.kind, ConstraintKind::Coincident { a, b } if (a, b) == (p, q) || (a, b) == (q, p)));
    assert!(tied(a, low) && tied(b, up), "{:?}", sk.constraints().map(|c| c.kind.clone()).collect::<Vec<_>>());
    assert!(!tied(a, bottom) && !tied(b, top));
    let before: Vec<DVec2> = [a, b, high, left_top].map(|p| sk.point(p).unwrap()).to_vec();
    sk.drag(&[(DragHandle::Entity { id: upright, grab: v(20.0, 10.0) }, v(24.0, 10.0))]);
    let after: Vec<DVec2> = [a, b, high, left_top].map(|p| sk.point(p).unwrap()).to_vec();
    for (p, q) in before.iter().zip(&after) {
        assert!((*p - *q).length() < 1e-3, "{before:?} {after:?}");
    }
}

#[test]
fn an_arc_trimmed_away_whole_leaves_its_ends_level_with_the_origin() {
    for on_line in [false, true] {
        let mut sk = Sketch::new();
        let o = sk.add_point(v(0.0, 0.0));
        let line = sk.add_line(v(0.0, -4.8), v(0.0, 15.0));
        let (centre, start, end) = (sk.add_point(v(0.0, 0.0)), sk.add_point(v(0.0, 8.1)), sk.add_point(v(-20.1, 0.0)));
        let arc = sk.add_arc_between(centre, start, end).unwrap();
        sk.add_constraint(ConstraintKind::Coincident { a: centre, b: o }).unwrap();
        sk.add_constraint(ConstraintKind::Horizontal { a: end, b: Some(centre) }).unwrap();
        sk.add_constraint(if on_line { ConstraintKind::Coincident { a: start, b: line } } else { ConstraintKind::Vertical { a: start, b: Some(o) } }).unwrap();
        sk.trim(arc, v(-14.2, 5.7)).unwrap();
        assert_eq!([arc, centre, start, end].map(|e| sk.kind(e).is_some()), [false, false, !on_line, true], "start on the line: {on_line}");
        assert!(sk.constraints().any(|c| c.kind == ConstraintKind::Horizontal { a: end, b: Some(o) }));
        assert_eq!(sk.constraints().count(), if on_line { 1 } else { 2 });
    }
    // Nothing level with it: all of it goes.
    let mut sk = Sketch::new();
    let h = sk.add_line(v(5.0, 0.0), v(39.0, 0.0));
    let (s, _) = sk.endpoints(h).unwrap();
    sk.add_constraint(ConstraintKind::Horizontal { a: h, b: None }).unwrap();
    sk.trim(h, v(9.0, 0.0)).unwrap();
    assert_eq!(sk.kind(s), None);
}

/// Live2 hm1224-ses-arcprofile s151 (two takes): an arc ends on a mirrored line's end; the line trimmed from there to an
/// upright's end leaves the arc's end on the line, symmetric now with the copy's end.
#[test]
fn a_trimmed_mirrored_end_leaves_its_symmetric_to_the_point_on_it() {
    let mut sk = Sketch::new();
    let axis = sk.add_line(v(0.0, -5.0), v(0.0, 5.0));
    let line = sk.add_line(v(-4.0, 1.0), v(-1.0, 1.0));
    let copy = sk.add_line(v(4.0, 1.0), v(1.0, 1.0));
    let arc = sk.add_line(v(-1.0, 1.0), v(-1.0, -1.0));
    sk.add_line(v(-3.0, 1.0), v(-3.0, -2.0));
    let (end, copied, top) = (sk.endpoints(line).unwrap().1, sk.endpoints(copy).unwrap().1, sk.endpoints(arc).unwrap().0);
    sk.add_constraint(ConstraintKind::Coincident { a: top, b: end }).unwrap();
    sk.add_constraint(ConstraintKind::Symmetric { a: end, b: copied, axis }).unwrap();
    sk.trim(line, v(-2.0, 1.0)).unwrap();
    assert_eq!(sk.kind(end), None);
    let has = |k: ConstraintKind| sk.constraints().any(|c| c.kind == k);
    assert!(has(ConstraintKind::Coincident { a: top, b: line }));
    assert!(has(ConstraintKind::Symmetric { a: top, b: copied, axis }));
}

/// The same with the arc mirrored too, each by its own click (live2 hm1224-ses-arcprofile s151): every Symmetric stays.
#[test]
fn a_trimmed_mirrored_line_beside_a_mirrored_arc_keeps_every_symmetric() {
    let mut sk = Sketch::new();
    let axis = sk.add_line(v(20.0, -60.0), v(20.0, 50.0));
    let top = sk.add_line(v(-20.0, 10.0), v(-88.0, 10.0));
    let low = sk.add_line(v(-88.0, -40.0), v(-20.0, -40.0));
    let arc = sk.add_arc(v(-20.0, -15.0), v(-20.0, -40.0), v(-20.0, 10.0));
    let (te, le) = (sk.endpoints(top).unwrap().0, sk.endpoints(low).unwrap().1);
    let (a0, a1) = sk.endpoints(arc).unwrap();
    sk.add_constraint(ConstraintKind::Coincident { a: a1, b: te }).unwrap();
    sk.add_constraint(ConstraintKind::Coincident { a: a0, b: le }).unwrap();
    sk.add_constraint(ConstraintKind::Tangent { a: arc, b: top }).unwrap();
    for e in [top, low, arc] {
        sk.mirror(&[e], axis).unwrap();
    }
    let cut = sk.add_line(v(-70.0, 10.0), v(-70.0, -25.0));
    sk.add_constraint(ConstraintKind::Coincident { a: sk.endpoints(cut).unwrap().0, b: top }).unwrap();
    let count = |sk: &Sketch| sk.constraints().filter(|c| matches!(c.kind, ConstraintKind::Symmetric { .. })).count();
    let before = count(&sk);
    sk.trim(top, v(-60.0, 10.0)).unwrap();
    assert_eq!(count(&sk), before);
    sk.solve();
    let (s, e) = sk.endpoints(top).unwrap();
    let at = |p: EntityId, x: f64| sk.point(p).is_some_and(|q| q.distance(v(x, 10.0)) < 1e-6);
    assert!(at(s, -70.0) && at(e, -88.0), "{:?} {:?}", sk.point(s), sk.point(e));
    let copy = sk.constraints().find_map(|c| match c.kind {
        ConstraintKind::Symmetric { a, b, .. } if a == top => Some(b),
        _ => None,
    });
    let (s, e) = sk.endpoints(copy.unwrap()).unwrap();
    assert!(at(s, 60.0) && at(e, 128.0), "{:?} {:?}", sk.point(s), sk.point(e));
}

/// Live ev1214-sketch-trim-horizontal-first-cross-left-part-13-click s30: a level line crossed at its midpoint point by an
/// upright one, its left half trimmed away: the old end stays as a Point on the line, the midpoint point halfway between it
/// and the other end.
#[test]
fn a_trimmed_lines_midpoint_point_stays_halfway_between_its_old_ends() {
    let mut sk = Sketch::new();
    let level = sk.add_line(v(10.2, 5.1), v(30.0, 5.1));
    let upright = sk.add_line(v(20.1, 18.0), v(20.1, -7.8));
    let middle = sk.add_point(v(20.1, 5.1));
    sk.add_constraint(ConstraintKind::Horizontal { a: level, b: None }).unwrap();
    sk.add_constraint(ConstraintKind::Vertical { a: upright, b: None }).unwrap();
    sk.add_constraint(ConstraintKind::Midpoint { point: middle, curve: level }).unwrap();
    let (old, end) = sk.endpoints(level).unwrap();
    sk.trim(level, v(13.0, 5.1)).unwrap();
    let c = sk.curve(level).unwrap();
    assert!(c.start_point().distance(v(20.1, 5.1)) < 1e-9 && c.end_point().distance(v(30.0, 5.1)) < 1e-9, "{c:?}");
    assert!(sk.point(old).is_some_and(|q| q.distance(v(10.2, 5.1)) < 1e-9), "the old end stays");
    let has = |k: &ConstraintKind| sk.constraints().any(|c| c.kind == *k);
    assert!(has(&ConstraintKind::MidpointOf { point: middle, a: old, b: end }));
    assert!(has(&ConstraintKind::Coincident { a: old, b: level }));
    let coincident = sk.constraints().filter(|c| matches!(c.kind, ConstraintKind::Coincident { .. })).count();
    assert_eq!((coincident, sk.constraints().count()), (2, 5));
}

#[test]
fn trim_circle_to_arc_and_delete_isolated() {
    let mut sk = Sketch::new();
    let c = sk.add_circle(v(0.0, 0.0), 1.0);
    sk.add_line(v(-2.0, 0.0), v(2.0, 0.0));
    sk.trim(c, v(0.0, -1.0)).unwrap();
    match sk.curve(c).unwrap() {
        Curve2::Arc { start_angle, end_angle, .. } => {
            assert!(close(end_angle - start_angle, PI, 1e-9));
            let mid = sk.curve(c).unwrap().point(0.5 * (start_angle + end_angle));
            assert!(mid.y > 0.9);
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(sk.regions().len(), 1);
    let lone = sk.add_line(v(5.0, 5.0), v(6.0, 6.0));
    let r = sk.trim(lone, v(5.5, 5.5)).unwrap();
    assert!(r.removed.contains(&lone));
    assert!(sk.entity(lone).is_none());
}

/// Live sketch-edit-feel-1122 sk3: a circle at (14, 3) R 6 on the line (0, 0) → (40, 0) crossing it at 8.8 and 19.2;
/// Trim's hover lights the piece under the pointer between those crossings (the line's ends past them).
#[test]
fn trim_hover_pieces_of_a_circle_on_a_line_end_at_the_crossings() {
    let mut sk = Sketch::new();
    let l = sk.add_line(v(0.0, 0.0), v(40.0, 0.0));
    let c = sk.add_circle(v(14.0, 3.0), 6.0);
    let x = 27.0_f64.sqrt();
    let ends = |id, at| {
        let (t0, t1) = sk.trim_span(id, at).unwrap();
        let curve = sk.curve(id).unwrap();
        let (a, b) = curve.domain();
        let p = |t: f64| curve.point(if curve.is_periodic() && t > b { t - (b - a) } else { t });
        let (p0, p1) = (p(t0), p(t1));
        if p0.x <= p1.x { (p0, p1) } else { (p1, p0) }
    };
    let near = |(p, q): (DVec2, DVec2), (a, b): (DVec2, DVec2)| (p - a).length() < 1e-6 && (q - b).length() < 1e-6;
    let (left, right) = (v(14.0 - x, 0.0), v(14.0 + x, 0.0));
    assert!(near(ends(c, v(14.0, -2.9)), (left, right)), "the lower arc");
    assert!(near(ends(c, v(14.0, 9.0)), (left, right)), "the upper arc");
    assert!(near(ends(l, v(14.0, 0.0)), (left, right)), "the chord");
    assert!(near(ends(l, v(4.0, 0.0)), (v(0.0, 0.0), left)), "left of the circle");
    assert!(near(ends(l, v(30.0, 0.0)), (right, v(40.0, 0.0))), "right of it");
    // A click on the upper arc (live S4 retry, trim-upper-arc-reach-and-click.png): it goes, the lower arc stays between
    // the crossings, each end coincident with the line; the line whole.
    sk.trim(c, v(14.0, 9.0)).unwrap();
    let (a, b) = sk.endpoints(c).expect("an arc");
    let mut got = [sk.point(a).unwrap(), sk.point(b).unwrap()];
    got.sort_by(|p, q| p.x.total_cmp(&q.x));
    assert!(near((got[0], got[1]), (left, right)), "{got:?}");
    let arc = sk.curve(c).unwrap();
    assert!(arc.point(0.5 * (arc.domain().0 + arc.domain().1)).y < 0.0, "the lower arc kept");
    let line = sk.curve(l).unwrap();
    assert!((line.point(line.domain().0) - v(0.0, 0.0)).length() < 1e-9 && (line.point(line.domain().1) - v(40.0, 0.0)).length() < 1e-9, "the line whole");
    for p in [a, b] {
        assert!(sk.constraints().any(|k| matches!(k.kind, ConstraintKind::Coincident { a: x, b: y } if (x == p && y == l) || (x == l && y == p))), "end {p:?} coincident with the line");
    }
}

#[test]
fn split_and_extend() {
    let mut sk = Sketch::new();
    let l = sk.add_line(v(0.0, 0.0), v(4.0, 0.0));
    let r = sk.split(l, v(1.0, 0.3)).unwrap();
    let new_line = *r.created.iter().find(|e| sk.kind(**e) == Some(EntityKind::Line)).unwrap();
    assert!((sk.curve(l).unwrap().end_point() - v(1.0, 0.0)).length() < 1e-12);
    assert!((sk.curve(new_line).unwrap().start_point() - v(1.0, 0.0)).length() < 1e-12);
    assert!(sk.solve().is_solved());

    let mut sk = Sketch::new();
    let l = sk.add_line(v(0.0, 0.0), v(2.0, 0.0));
    let wall = sk.add_line(v(5.0, -1.0), v(5.0, 1.0));
    sk.extend(l, wall).unwrap();
    assert!((sk.curve(l).unwrap().end_point() - v(5.0, 0.0)).length() < 1e-9);
    let rep = sk.solve();
    assert!(rep.is_solved());
    // extended endpoint is constrained onto the wall
    let r = sk.drag(&[(DragHandle::Entity { id: wall, grab: v(5.0, 0.5) }, v(6.0, 0.5))]);
    assert!(r.is_solved());
    assert!(sk.curve(wall).unwrap().distance(sk.curve(l).unwrap().end_point()) < 1e-8);

    // arc extend
    let mut sk = Sketch::new();
    let a = sk.add_arc(v(0.0, 0.0), v(1.0, 0.0), v(0.0, 1.0));
    let to = sk.add_line(v(-2.0, 0.0), v(-1.5, 0.0));
    sk.add_line(v(-2.0, -0.2), v(2.0, -0.2));
    sk.extend(a, to).unwrap();
    let c = sk.curve(a).unwrap();
    assert!((c.end_point() - v(-1.0, 0.0)).length() < 1e-9, "{c:?}");

    // Live (audit 1969): the boundary counts as its infinite line, and the
    // end that reaches it moves.
    let mut sk = Sketch::new();
    let l = sk.add_line(v(0.0, 0.06), v(0.02, 0.06));
    let short = sk.add_line(v(0.05, 0.03), v(0.05, 0.05));
    sk.extend(l, short).unwrap();
    let c = sk.curve(l).unwrap();
    assert!((c.start_point() - v(0.0, 0.06)).length() < 1e-12);
    assert!((c.end_point() - v(0.05, 0.06)).length() < 1e-9, "{c:?}");
    assert!(sk.solve().is_solved());
    let left = sk.add_line(v(-0.01, -0.01), v(-0.01, 0.01));
    sk.extend(l, left).unwrap();
    let c = sk.curve(l).unwrap();
    assert!((c.start_point() - v(-0.01, 0.06)).length() < 1e-9, "the start reaches the left boundary: {c:?}");
}

/// A side of twice the fillet radius, filleted at both ends: live keeps it at zero length with its direction, which its
/// Tangents to both arcs still use (c2-fan-blade-sweep's Sketch 2), through a resize too.
#[test]
fn a_side_two_fillets_consume_keeps_its_direction() {
    let mut sk = Sketch::new();
    let r = sk.corner_rectangle(v(0.0, 0.0), v(4.0, 2.0));
    sk.fillet(r.curves[1], r.curves[2], 1.0).unwrap();
    sk.fillet(r.curves[0], r.curves[1], 1.0).unwrap();
    let held = sk.entity(r.curves[1]).and_then(|e| e.held_direction);
    assert!(held.is_some_and(|d| d.x.abs() < 1e-9 && (d.y.abs() - 1.0).abs() < 1e-9), "{held:?}");
    let rep = sk.solve();
    assert!(rep.is_solved(), "{rep:?}");
    let cut = 2.0 * (1.0 - PI / 4.0);
    let area = |sk: &Sketch| sk.regions().first().map_or(0.0, |r| r.area());
    assert!(close(area(&sk), 8.0 - cut, 1e-9), "{}", area(&sk));
    sk.add_constraint(ConstraintKind::Length { curve: r.curves[3], value: 3.0 }).unwrap();
    let rep = sk.solve();
    assert!(rep.is_solved(), "{rep:?}");
    // Taller: the side grows back along its direction between the two arcs.
    assert!(close(area(&sk), 12.0 - cut, 1e-6), "{}", area(&sk));
}

#[test]
fn fillet_lines() {
    let mut sk = Sketch::new();
    let r = sk.corner_rectangle(v(0.0, 0.0), v(4.0, 3.0));
    // corner point 2 (top right) joins line 1 (right) and line 2 (top)
    let res = sk.fillet(r.curves[1], r.curves[2], 0.5).unwrap();
    let arc = *res.created.iter().find(|e| sk.kind(**e) == Some(EntityKind::Arc)).unwrap();
    match sk.curve(arc).unwrap() {
        Curve2::Arc { center, radius, start_angle, end_angle } => {
            assert!((center - v(3.5, 2.5)).length() < 1e-9, "{center}");
            assert!(close(radius, 0.5, 1e-12));
            assert!(close(end_angle - start_angle, PI / 2.0, 1e-9));
        }
        _ => panic!(),
    }
    let rep = sk.solve();
    assert!(rep.is_solved(), "{rep:?}");
    let regions = sk.regions();
    assert_eq!(regions.len(), 1);
    assert!(close(regions[0].area(), 12.0 - (1.0 - PI / 4.0) * 0.25, 1e-9));
    // fillet survives a resize: tangency is kept
    let w = sk.add_constraint(ConstraintKind::Length { curve: r.curves[0], value: 5.0 }).unwrap();
    let rep = sk.solve();
    assert!(rep.is_solved(), "{rep:?}");
    let _ = w;
    let regions = sk.regions();
    assert!(close(regions[0].area(), 15.0 - (1.0 - PI / 4.0) * 0.25, 1e-7), "{}", regions[0].area());

    // fillet at a corner point of two lines at 60 degrees
    let mut sk = Sketch::new();
    let p = sk.add_point(v(0.0, 0.0));
    let a = sk.add_point(v(3.0, 0.0));
    let b = sk.add_point(v(1.5, 1.5 * 3f64.sqrt()));
    sk.add_line_between(p, a).unwrap();
    sk.add_line_between(p, b).unwrap();
    let res = sk.fillet_corner(p, 0.4).unwrap();
    assert!(sk.entity(p).is_some(), "the corner stays as the visual sharp (live)");
    let arc = *res.created.iter().find(|e| sk.kind(**e) == Some(EntityKind::Arc)).unwrap();
    if let Curve2::Arc { center, .. } = sk.curve(arc).unwrap() {
        assert!(close(center.y, 0.4, 1e-9));
        assert!(close(center.x, 0.4 * 3f64.sqrt(), 1e-9));
    }
    assert!(sk.solve().is_solved());
}

/// Live2 hm1223-feel-hook s325 (two takes): an arc, the line drawn on from its end and an arc after it, offset together:
/// the copied line runs the way the drawn one does, whichever way the chain is walked.
#[test]
fn an_offset_chains_lines_run_as_their_own() {
    for turned in [false, true] {
        let mut sk = Sketch::new();
        let arc = sk.add_arc(DVec2::new(45.0, 45.0), DVec2::new(45.0, 90.0), DVec2::new(0.0, 45.0));
        let (a, b) = (DVec2::new(45.0, 90.0), DVec2::new(75.0, 90.0));
        let line = if turned { sk.add_line(b, a) } else { sk.add_line(a, b) };
        let far = sk.add_arc(DVec2::new(75.0, 50.0), DVec2::new(115.0, 50.0), DVec2::new(75.0, 90.0));
        for (ids, d) in [([arc, line, far], 5.0), ([far, line, arc], 5.0), ([line, arc, far], -5.0)] {
            let mut sk = sk.clone();
            let res = sk.offset(&ids, d).unwrap();
            let copy = res.created.iter().copied().find(|e| sk.kind(*e) == Some(EntityKind::Line)).expect("the line's copy");
            let run = |id| { let Some(Curve2::Line { a, b }) = sk.curve(id) else { panic!("a line") }; (b - a).normalize() };
            assert!(run(copy).dot(run(line)) > 0.999, "turned {turned}, {ids:?}: {:?}", run(copy));
        }
    }
}

#[test]
fn offset_rectangle_outward_and_inward() {
    let mut sk = Sketch::new();
    let r = sk.corner_rectangle(v(0.0, 0.0), v(2.0, 2.0));
    // rectangle loop is CCW: left of each edge = inside -> negative = outward
    let res = sk.offset(&r.curves, -0.5).unwrap();
    assert!(!res.created.is_empty());
    let rep = sk.solve();
    assert!(rep.is_solved(), "{rep:?}");
    let regions = sk.regions();
    let mut areas: Vec<f64> = regions.iter().map(|x| x.area()).collect();
    areas.sort_by(f64::total_cmp);
    assert_eq!(areas.len(), 2, "{areas:?}");
    assert!(close(areas[0], 4.0, 1e-9));
    // Live (qa4 OFF-CORNER): the copies' lines meet at sharp corners.
    assert!(close(areas[1], 9.0 - 4.0, 1e-9), "{areas:?}");

    let mut sk = Sketch::new();
    let r = sk.corner_rectangle(v(0.0, 0.0), v(2.0, 2.0));
    sk.offset(&r.curves, 0.5).unwrap();
    assert!(sk.solve().is_solved());
    let regions = sk.regions();
    let mut areas: Vec<f64> = regions.iter().map(|x| x.area()).collect();
    areas.sort_by(f64::total_cmp);
    assert_eq!(areas.len(), 2, "{areas:?}");
    assert!(close(areas[0], 1.0, 1e-9), "{areas:?}");

    // circle and open polyline
    let mut sk = Sketch::new();
    let c = sk.add_circle(v(0.0, 0.0), 1.0);
    sk.offset(&[c], -0.25).unwrap();
    assert_eq!(sk.regions().len(), 2);
    let mut sk = Sketch::new();
    let p0 = sk.add_point(v(0.0, 0.0));
    let p1 = sk.add_point(v(2.0, 0.0));
    let p2 = sk.add_point(v(2.0, 2.0));
    let l0 = sk.add_line_between(p0, p1).unwrap();
    let l1 = sk.add_line_between(p1, p2).unwrap();
    let res = sk.offset(&[l0, l1], 0.3).unwrap();
    let lines = res.created.iter().filter(|e| sk.kind(**e) == Some(EntityKind::Line)).count();
    assert_eq!(lines, 2);
    assert!(sk.solve().is_solved());
}

#[test]
fn mirror_with_symmetric_constraints() {
    let mut sk = Sketch::new();
    let axis = sk.add_line(v(0.0, -5.0), v(0.0, 5.0));
    sk.set_construction(axis, true).unwrap();
    sk.add_constraint(ConstraintKind::Vertical { a: axis, b: None }).unwrap();
    sk.add_constraint(ConstraintKind::Fix { entity: axis }).unwrap();
    let l = sk.add_line(v(1.0, 0.0), v(3.0, 1.0));
    let c = sk.add_circle(v(2.0, 3.0), 0.5);
    let a = sk.add_arc(v(2.0, -2.0), v(3.0, -2.0), v(2.0, -1.0));
    let res = sk.mirror(&[l, c, a], axis).unwrap();
    assert!(res.constraints_added.len() >= 7);
    let rep = sk.solve();
    assert!(rep.is_solved(), "{rep:?}");
    let (s, _) = sk.endpoints(l).unwrap();
    sk.drag(&[(DragHandle::Point(s), v(1.5, 0.5))]);
    let mirrored_line = res.created.iter().copied().find(|e| sk.kind(*e) == Some(EntityKind::Line)).unwrap();
    let (ms, _) = sk.endpoints(mirrored_line).unwrap();
    assert!((sk.point(ms).unwrap() - v(-1.5, 0.5)).length() < 1e-8);
    let ma = res.created.iter().copied().find(|e| sk.kind(*e) == Some(EntityKind::Arc)).unwrap();
    match sk.curve(ma).unwrap() {
        Curve2::Arc { center, start_angle, end_angle, .. } => {
            assert!((center - v(-2.0, -2.0)).length() < 1e-9);
            assert!(close(end_angle - start_angle, PI / 2.0, 1e-9));
        }
        _ => panic!(),
    }
    // Live stores a mirror copy of a circle or an arc clockwise (core q-arc-sense-1120), and a copy of that back.
    let mc = res.created.iter().copied().find(|e| sk.kind(*e) == Some(EntityKind::Circle)).unwrap();
    assert!(sk.entity(ma).unwrap().clockwise && sk.entity(mc).unwrap().clockwise && !sk.entity(a).unwrap().clockwise);
    let axis2 = sk.add_line(v(10.0, -5.0), v(10.0, 5.0));
    let back = sk.mirror(&[ma], axis2).unwrap();
    let again = back.created.iter().copied().find(|e| sk.kind(*e) == Some(EntityKind::Arc)).unwrap();
    assert!(!sk.entity(again).unwrap().clockwise);
}

/// Live's centre-point arc swept clockwise is stored clockwise (core q-arc-sense-1120: its edges run start to end
/// clockwise); swept counter-clockwise, or a three-point arc whatever the click order, not.
#[test]
fn a_centre_point_arc_swept_clockwise_is_stored_clockwise() {
    let mut sk = Sketch::new();
    let cw = sk.center_point_arc(v(0.0, 0.0), v(0.0, 1.0), v(1.0, 0.0), false);
    let ccw = sk.center_point_arc(v(5.0, 0.0), v(6.0, 0.0), v(5.0, 1.0), true);
    let three = sk.three_point_arc(v(0.0, -10.0), v(2.0, -11.0), v(0.0, -12.0)).unwrap();
    assert!(sk.entity(cw).unwrap().clockwise);
    assert!(!sk.entity(ccw).unwrap().clockwise && !sk.entity(three).unwrap().clockwise);
    let json = serde_json::to_string(sk.entity(ccw).unwrap()).unwrap();
    assert!(!json.contains("clockwise"), "{json}");
}

/// Live's sketch Mirror (live/feel/mirror.json): one mirror constraint per copy (a line's, an arc's, a circle's,
/// a point's), a segment's ends one each, a circle's or an arc's centre none of its own; the source's own
/// constraints not copied; mirroring again makes a second copy (sketch-tools-1123). The sketch solves.
#[test]
fn mirror_constrains_each_copy_as_live() {
    let mut sk = Sketch::new();
    let axis = sk.add_line(v(-5.0, -10.0), v(-5.0, 10.0));
    let l = sk.add_line(v(0.0, 0.0), v(4.0, 0.0));
    sk.add_constraint(ConstraintKind::Horizontal { a: l, b: None }).unwrap();
    let a = sk.add_arc(v(2.0, -3.0), v(3.0, -3.0), v(2.0, -2.0));
    let p = sk.add_point(v(1.0, 5.0));
    let c = sk.add_circle(v(3.0, 6.0), 0.5);
    let before = sk.constraints().count();
    let res = sk.mirror(&[l, a, p, c], axis).unwrap();
    let sym = |x: EntityId| sk.constraints().filter(|k| matches!(k.kind, ConstraintKind::Symmetric { a, b, .. } if a == x || b == x)).count();
    let copy = |k: EntityKind| res.created.iter().copied().find(|e| sk.kind(*e) == Some(k)).unwrap();
    let (line, arc, circle) = (copy(EntityKind::Line), copy(EntityKind::Arc), copy(EntityKind::Circle));
    assert_eq!((sym(line), sym(arc), sym(circle)), (1, 1, 1), "the curve pairs");
    let (s, e) = sk.endpoints(line).unwrap();
    assert_eq!((sym(s), sym(e)), (1, 1), "a line's ends");
    let arc_centre = sk.entity(arc).unwrap().center().unwrap();
    let circle_centre = sk.entity(circle).unwrap().center().unwrap();
    assert_eq!((sym(arc_centre), sym(circle_centre)), (0, 0), "centres through their curves");
    let copied = |k: &ConstraintKind| match k {
        ConstraintKind::Equal { .. } => true,
        ConstraintKind::Horizontal { a, .. } => *a == line,
        _ => false,
    };
    assert!(!sk.constraints().any(|k| copied(&k.kind)), "no EQUAL, the source's HORIZONTAL not copied");
    // line 1 + 2 ends, arc 1 + 2 ends, point 1, circle 1.
    assert_eq!(sk.constraints().count() - before, 8);
    let rep = sk.solve();
    assert!(rep.is_solved(), "{rep:?}");
    // Again: a second, coincident copy of each with its own mirror constraints (live sketch-tools-1123).
    let again = sk.mirror(&[l, a, p, c], axis).unwrap();
    assert_eq!((again.created.iter().filter(|e| sk.kind(**e) != Some(EntityKind::Point)).count(), again.constraints_added.len()), (3, 8), "{again:?}");
    assert!(sk.solve().is_solved());
}

/// Live workflows-1122 22 s35: a line ending on the mirror line gets a copy with its own end there, three SYMMETRIC
/// (the line and both ends) and no COINCIDENT; the sketch solves and the copy follows its source.
#[test]
fn mirror_copies_an_end_on_the_axis_too() {
    let mut sk = Sketch::new();
    let axis = sk.add_line(v(0.0, -10.0), v(0.0, 30.0));
    sk.add_constraint(ConstraintKind::Vertical { a: axis, b: None }).unwrap();
    let l = sk.add_line(v(0.0, 5.0), v(25.0, 5.0));
    let (s, e) = sk.endpoints(l).unwrap();
    sk.add_constraint(ConstraintKind::Coincident { a: s, b: axis }).unwrap();
    sk.add_constraint(ConstraintKind::Horizontal { a: l, b: None }).unwrap();
    let before = sk.constraints().count();
    let res = sk.mirror(&[l], axis).unwrap();
    let copy = res.created.iter().copied().find(|x| sk.kind(*x) == Some(EntityKind::Line)).unwrap();
    let (cs, ce) = sk.endpoints(copy).unwrap();
    assert!(cs != s && ce != e, "the copy has its own ends");
    let added: Vec<&ConstraintKind> = sk.constraints().skip(before).map(|c| &c.kind).collect();
    assert_eq!(added.len(), 3, "{added:?}");
    assert!(added.iter().all(|k| matches!(k, ConstraintKind::Symmetric { .. })), "{added:?}");
    let rep = sk.solve();
    assert!(rep.is_solved(), "{rep:?}");
    sk.drag(&[(DragHandle::Point(e), v(20.0, 5.0))]);
    let pe = sk.point(e).unwrap();
    assert!(pe.x < 24.0, "the source end moved: {pe:?}");
    // The axis is only vertical: the drag may slide it, so mirror about where it is.
    let (a0, _) = sk.endpoints(axis).unwrap();
    let ax = sk.point(a0).unwrap().x;
    assert!((sk.point(ce).unwrap() - v(2.0 * ax - pe.x, pe.y)).length() < 1e-6, "{:?} for {pe:?}, axis x {ax}", sk.point(ce));
    assert!((sk.point(cs).unwrap() - sk.point(s).unwrap()).length() < 1e-6, "{:?}", sk.point(cs));
}

/// Live sk36-mirror-rect-then-drag s54-s57: a mirrored rectangle's corner dragged moves, its opposite corner stays,
/// the copy follows.
#[test]
fn a_mirrored_rectangles_corner_drags_and_the_copy_follows() {
    let mut sk = Sketch::new();
    let axis = sk.add_line(v(0.0, -10.0), v(0.0, 35.0));
    sk.add_constraint(ConstraintKind::Vertical { a: axis, b: None }).unwrap();
    let r = sk.corner_rectangle(v(5.0, 5.0), v(20.0, 20.0));
    sk.mirror(&r.curves, axis).unwrap();
    assert!(sk.solve().is_solved());
    let rep = sk.drag(&[(DragHandle::Point(r.points[2]), v(25.0, 28.0))]);
    assert!(rep.drag_solved, "{rep:?}");
    let (corner, opposite) = (sk.point(r.points[2]).unwrap(), sk.point(r.points[0]).unwrap());
    assert!((corner - v(25.0, 28.0)).length() < 1e-6, "{corner:?}");
    assert!((opposite - v(5.0, 5.0)).length() < 1e-6, "{opposite:?}");
    let copies: Vec<DVec2> = sk.entities().filter_map(|e| match e.geometry { Geometry::Point { pos } if pos.x < 0.0 => Some(pos), _ => None }).collect();
    assert!(copies.iter().any(|q| (*q - v(-25.0, 28.0)).length() < 1e-6), "{copies:?}");
}

/// Live sk36-split-rect-bottom-then-drag s79: a rectangle's bottom split, its split point dragged straight down stays
/// on the bottom under the pointer; the rectangle doesn't move.
#[test]
fn a_split_rectangle_bottoms_point_dragged_down_slides_under_the_pointer() {
    let mut sk = Sketch::new();
    let r = sk.corner_rectangle(v(0.0, 0.0), v(30.0, 20.0));
    sk.add_constraint(ConstraintKind::Fix { entity: r.points[0] }).unwrap();
    sk.add_constraint(ConstraintKind::Length { curve: r.curves[3], value: 20.0 }).unwrap();
    sk.add_constraint(ConstraintKind::Length { curve: r.curves[0], value: 30.0 }).unwrap();
    assert!(sk.solve().is_solved());
    let p = sk.split(r.curves[0], v(10.19, 0.0)).unwrap().created[0];
    assert!(sk.solve().is_solved());
    sk.drag(&[(DragHandle::Point(p), v(10.0, -5.0))]);
    let at = sk.point(p).unwrap();
    assert!((at - v(10.0, 0.0)).length() < 1e-6, "{at:?}");
    for (q, want) in r.points.iter().zip([v(0.0, 0.0), v(30.0, 0.0), v(30.0, 20.0), v(0.0, 20.0)]) {
        let got = sk.point(*q).unwrap();
        assert!((got - want).length() < 1e-6, "{got:?} {want:?}");
    }
}

/// Live's mirrored spline (live/feel/mirror.json, 17-18): one mirror constraint for the curve and one for each end;
/// its inner fit points and handles held through the curve's. Moving a source fit point moves the copy's.
#[test]
fn mirror_spline_as_one_curve_and_its_ends() {
    let mut sk = Sketch::new();
    let axis = sk.add_line(v(-5.0, -10.0), v(-5.0, 10.0));
    sk.add_constraint(ConstraintKind::Fix { entity: axis }).unwrap();
    let spline = sk.add_fit_spline_with_handles(&[v(0.0, 0.0), v(2.0, 3.0), v(4.0, 1.0), v(6.0, 4.0)]).unwrap();
    let before = sk.constraints().count();
    let res = sk.mirror(&[spline], axis).unwrap();
    let copy = res.created.iter().copied().find(|e| sk.kind(*e) == Some(EntityKind::FitSpline)).unwrap();
    let sym = |x: EntityId| sk.constraints().filter(|k| matches!(k.kind, ConstraintKind::Symmetric { a, b, .. } if a == x || b == x)).count();
    let Some(Geometry::FitSpline { points, handles: Some((h0, h1)) }) = sk.entity(copy).map(|e| e.geometry.clone()) else { panic!() };
    assert_eq!((sym(copy), sym(points[0]), sym(points[3])), (1, 1, 1), "the curve and its ends");
    assert_eq!((sym(points[1]), sym(points[2]), sym(h0), sym(h1)), (0, 0, 0, 0), "inner points through the curve");
    assert_eq!(sk.constraints().count() - before, 3);
    let Some(Geometry::FitSpline { points: src, .. }) = sk.entity(spline).map(|e| e.geometry.clone()) else { panic!() };
    sk.set_point(src[1], v(1.0, 5.0)).unwrap();
    sk.add_constraint(ConstraintKind::Fix { entity: src[1] }).unwrap();
    let rep = sk.solve();
    assert!(rep.is_solved(), "{rep:?}");
    assert!((sk.point(points[1]).unwrap() - v(-11.0, 5.0)).length() < 1e-9, "{:?}", sk.point(points[1]));
    for (p, q) in src.iter().zip(&points) {
        let (p, q) = (sk.point(*p).unwrap(), sk.point(*q).unwrap());
        assert!((v(-10.0 - p.x, p.y) - q).length() < 1e-9, "{p} {q}");
    }
}

#[test]
fn patterns_transform_and_external() {
    let mut sk = Sketch::new();
    let r = sk.corner_rectangle(v(0.0, 0.0), v(1.0, 1.0));
    let res = sk.linear_pattern(&r.curves, v(2.0, 0.0), 3).unwrap();
    assert_eq!(res.created.iter().filter(|e| sk.kind(**e) == Some(EntityKind::Line)).count(), 8);
    assert_eq!(sk.regions().len(), 3);
    let c = sk.add_circle(v(5.0, 0.0), 0.2);
    let res = sk.circular_pattern(&[c], v(0.0, 0.0), 6, 2.0 * PI).unwrap();
    assert_eq!(res.created.iter().filter(|e| sk.kind(**e) == Some(EntityKind::Circle)).count(), 5);

    let mut sk = Sketch::new();
    let r = sk.corner_rectangle(v(0.0, 0.0), v(2.0, 1.0));
    sk.add_constraint(ConstraintKind::Fix { entity: r.points[0] }).unwrap();
    sk.transform(&r.curves, Transform::Translate(v(1.0, 1.0))).unwrap();
    let rep = sk.solve();
    assert!(rep.is_solved());
    assert!((sk.point(r.points[0]).unwrap() - v(1.0, 1.0)).length() < 1e-12);
    sk.transform(&r.curves, Transform::Scale { center: v(1.0, 1.0), factor: 2.0 }).unwrap();
    assert!((sk.point(r.points[2]).unwrap() - v(5.0, 3.0)).length() < 1e-12);

    let mut sk = Sketch::new();
    let res = sk.use_external(&Curve2::Line { a: v(0.0, 0.0), b: v(4.0, 0.0) }).unwrap();
    let ext = *res.created.last().unwrap();
    let p = sk.add_point(v(1.0, 0.5));
    sk.add_constraint(ConstraintKind::Pierce { point: p, target: ext }).unwrap();
    let ep = sk.use_external_point(v(3.0, 3.0));
    let q = sk.add_point(v(2.5, 2.0));
    sk.add_constraint(ConstraintKind::Pierce { point: q, target: ep }).unwrap();
    let rep = sk.solve();
    assert!(rep.is_solved(), "{rep:?}");
    assert!(sk.point(p).unwrap().y.abs() < 1e-10);
    assert!((sk.point(q).unwrap() - v(3.0, 3.0)).length() < 1e-12);
    assert_eq!(rep.state(ext), Some(ConstraintState::FullyConstrained));
    assert_eq!(rep.state(q), Some(ConstraintState::FullyConstrained));
    assert_eq!(rep.state(p), Some(ConstraintState::UnderConstrained));
    sk.drag(&[(DragHandle::Entity { id: ext, grab: v(1.0, 0.0) }, v(1.0, 1.0))]);
    assert!(sk.curve(ext).unwrap().start_point().length() < 1e-12);
    // a non-external point cannot pierce
    assert!(sk.add_constraint(ConstraintKind::Pierce { point: q, target: p }).is_err());
}

/// SK5 (live, qa5 sketch tools): 30.089 × 22.065 rectangle, top-right
/// fillet R5, then a new radius. The top line keeps its R5-trimmed length
/// (25.089) and the right edge follows the arc: width = 25.089 + R. R3:
/// bottom 28.089, right 19.065; R8: bottom 33.089, right 14.065.
#[test]
fn fillet_radius_change_moves_like_onshape() {
    for (radius, bottom_len, right_len) in [(0.003, 28.089, 19.065), (0.008, 33.089, 14.065)] {
        let mut sk = Sketch::new();
        let r = sk.corner_rectangle(v(0.0, 0.0), v(0.030089, 0.022065));
        let res = sk.fillet_corner(r.points[2], 0.005).unwrap();
        let arc = res.created.iter().copied().find(|e| sk.kind(*e) == Some(EntityKind::Arc)).unwrap();
        assert!(sk.solve().is_solved());
        let dim = sk.constraints().find(|c| matches!(c.kind, ConstraintKind::Radius { curve, .. } if curve == arc)).unwrap().id;
        sk.set_dimension_value(dim, radius).unwrap();
        let opts = sk.dimension_edit_options(dim);
        assert!(sk.solve_with(&opts).is_solved());
        let len = |l: EntityId| {
            let c = sk.curve(l).unwrap();
            (c.end_point() - c.start_point()).length() * 1000.0
        };
        let [bottom, right, top, left] = [r.curves[0], r.curves[1], r.curves[2], r.curves[3]];
        for (l, want) in [(top, 25.089), (bottom, bottom_len), (left, 22.065), (right, right_len)] {
            assert!(close(len(l), want, 1e-6), "R{radius}: {l:?}: {} vs {want}", len(l));
        }
        assert!((sk.point(r.points[0]).unwrap()).length() < 1e-12, "the far corner stays");
    }
}

/// Live2 hm1221-userflow2 s85: a step drawn as one chain, its inner corner filleted R5 then R3: the level line coming
/// into the corner moves up 2 mm (y 10.0508 -> 12.0508), the plumb line going out of it stays at x 15.1451.
#[test]
fn fillet_radius_change_moves_the_line_coming_into_the_corner() {
    let mut sk = Sketch::new();
    let at = [(0.0, 0.0), (40.2033, 0.0), (40.2033, 10.0508), (15.1451, 10.0508), (15.1451, 25.1959), (0.0, 25.1959)];
    let pts: Vec<EntityId> = at.iter().map(|&(x, y)| sk.add_point(v(x * 1e-3, y * 1e-3))).collect();
    let lines: Vec<EntityId> = (0..6).map(|k| sk.add_line_between(pts[k], pts[(k + 1) % 6]).unwrap()).collect();
    for (k, &l) in lines.iter().enumerate() {
        let kind = if k % 2 == 0 { ConstraintKind::Horizontal { a: l, b: None } } else { ConstraintKind::Vertical { a: l, b: None } };
        sk.add_constraint(kind).unwrap();
    }
    let res = sk.fillet_corner(pts[3], 0.005).unwrap();
    let arc = res.created.iter().copied().find(|e| sk.kind(*e) == Some(EntityKind::Arc)).unwrap();
    assert!(sk.solve().is_solved());
    let dim = sk.constraints().find(|c| matches!(c.kind, ConstraintKind::Radius { curve, .. } if curve == arc)).unwrap().id;
    sk.set_dimension_value(dim, 0.003).unwrap();
    let opts = sk.dimension_edit_options(dim);
    assert!(sk.solve_with(&opts).is_solved());
    let ends = |l: EntityId| {
        let c = sk.curve(l).unwrap();
        (c.start_point() * 1000.0, c.end_point() * 1000.0)
    };
    let (level, plumb) = (ends(lines[2]), ends(lines[3]));
    assert!(close(level.0.y, 12.0508, 1e-6) && close(level.1.y, 12.0508, 1e-6), "the level line moves up: {level:?}");
    assert!(close(plumb.0.x, 15.1451, 1e-6) && close(plumb.1.x, 15.1451, 1e-6), "the plumb line stays: {plumb:?}");
    assert!(close(plumb.1.y, 25.1959, 1e-6), "{plumb:?}");
}

/// Live2 SKFILLET-RADIUS-WHICH-MOVES (live/sketch/skfillet-radius-moves.json, hm1221-filrmoves): a corner rectangle
/// (10,10)-(50,40), "w" = a Length on its top line and "h" on its left one (Distances to the virtual sharp once the
/// fillet trims them), one corner (BL, BR, TR, TL) filleted R5 then R3; "org": (0,0)-(40,30) on the Origin. Live's arc
/// centre and bottom, top, left and right lines after the R3 as (offset, from, to) in mm. Lines checked where `whole`:
/// in the other 4 runs live also slides a line our least move keeps (none and h at BL: the bottom keeps its length and
/// takes the right edge 2 mm left; w at TR: the left edge and bottom go down 2 mm; w at BR: the top goes down 2 mm).
#[test]
fn fillet_radius_change_moves_live_s_rectangle_lines() {
    // (dims, corner, whole, live's arc centre, live's bottom, top, left and right lines)
    type Run = (&'static str, usize, bool, [f64; 2], [[f64; 3]; 4]);
    const RUNS: &[Run] = &[
        ("none", 2, true, [45.1165, 37.0656], [[10.0508, 10.1885, 48.1165], [40.0656, 10.1885, 45.1165], [10.1885, 10.0508, 40.0656], [48.1165, 10.0508, 37.0656]]),
        ("none", 3, true, [13.1885, 35.0656], [[10.0508, 10.1885, 50.1165], [38.0656, 13.1885, 50.1165], [10.1885, 10.0508, 35.0656], [50.1165, 10.0508, 38.0656]]),
        ("none", 0, false, [13.1885, 15.0508], [[12.0508, 13.1885, 48.1165], [40.0656, 10.1885, 48.1165], [10.1885, 15.0508, 40.0656], [48.1165, 12.0508, 40.0656]]),
        ("none", 1, true, [45.1165, 13.0508], [[10.0508, 10.1885, 45.1165], [40.0656, 10.1885, 48.1165], [10.1885, 10.0508, 40.0656], [48.1165, 13.0508, 40.0656]]),
        ("h", 2, true, [45.1165, 37.0656], [[10.0508, 10.1885, 48.1165], [40.0656, 10.1885, 45.1165], [10.1885, 10.0508, 40.0656], [48.1165, 10.0508, 37.0656]]),
        ("h", 3, true, [13.1885, 35.0656], [[8.0508, 10.1885, 50.1165], [38.0656, 13.1885, 50.1165], [10.1885, 8.0508, 35.0656], [50.1165, 8.0508, 38.0656]]),
        ("h", 0, false, [13.1885, 15.0508], [[12.0508, 13.1885, 48.1165], [42.0656, 10.1885, 48.1165], [10.1885, 15.0508, 42.0656], [48.1165, 12.0508, 42.0656]]),
        ("h", 1, true, [45.1165, 13.0508], [[10.0508, 10.1885, 45.1165], [40.0656, 10.1885, 48.1165], [10.1885, 10.0508, 40.0656], [48.1165, 13.0508, 40.0656]]),
        ("w", 2, false, [47.1165, 35.0656], [[8.0508, 10.1885, 50.1165], [38.0656, 10.1885, 47.1165], [10.1885, 8.0508, 38.0656], [50.1165, 8.0508, 35.0656]]),
        ("w", 3, true, [13.1885, 35.0656], [[10.0508, 10.1885, 50.1165], [38.0656, 13.1885, 50.1165], [10.1885, 10.0508, 35.0656], [50.1165, 10.0508, 38.0656]]),
        ("w", 0, true, [13.1885, 15.0508], [[12.0508, 13.1885, 50.1165], [40.0656, 10.1885, 50.1165], [10.1885, 15.0508, 40.0656], [50.1165, 12.0508, 40.0656]]),
        ("w", 1, false, [45.1165, 13.0508], [[10.0508, 8.1885, 45.1165], [38.0656, 8.1885, 48.1165], [8.1885, 10.0508, 38.0656], [48.1165, 13.0508, 38.0656]]),
        ("wh", 2, true, [47.1165, 35.0656], [[8.0508, 10.1885, 50.1165], [38.0656, 10.1885, 47.1165], [10.1885, 8.0508, 38.0656], [50.1165, 8.0508, 35.0656]]),
        ("wh", 3, true, [13.1885, 35.0656], [[8.0508, 10.1885, 50.1165], [38.0656, 13.1885, 50.1165], [10.1885, 8.0508, 35.0656], [50.1165, 8.0508, 38.0656]]),
        ("wh", 0, true, [13.1885, 15.0508], [[12.0508, 13.1885, 50.1165], [42.0656, 10.1885, 50.1165], [10.1885, 15.0508, 42.0656], [50.1165, 12.0508, 42.0656]]),
        ("wh", 1, true, [45.1165, 13.0508], [[10.0508, 8.1885, 45.1165], [40.0656, 8.1885, 48.1165], [8.1885, 10.0508, 40.0656], [48.1165, 13.0508, 40.0656]]),
        ("org", 2, true, [35.2033, 27.1525], [[0.0, 0.0, 38.2033], [30.1525, 0.0, 35.2033], [0.0, 0.0, 30.1525], [38.2033, 0.0, 27.1525]]),
    ];
    let mut wrong = Vec::new();
    for &(dims, corner, whole, centre, want) in RUNS {
        let mut sk = Sketch::new();
        let (p0, p1) = if dims == "org" { (v(0.0, 0.0), v(0.0402033, 0.0301525)) } else { (v(0.0101885, 0.0100508), v(0.0501165, 0.0400656)) };
        let r = sk.corner_rectangle(p0, p1);
        let [bottom, right, top, left] = [r.curves[0], r.curves[1], r.curves[2], r.curves[3]];
        if dims == "org" {
            sk.add_constraint(ConstraintKind::Fix { entity: r.points[0] }).unwrap();
        }
        if dims.contains('w') {
            sk.add_constraint(ConstraintKind::Length { curve: top, value: p1.x - p0.x }).unwrap();
        }
        if dims.contains('h') {
            sk.add_constraint(ConstraintKind::Length { curve: left, value: p1.y - p0.y }).unwrap();
        }
        let res = sk.fillet_corner(r.points[corner], 0.005).unwrap();
        let arc = res.created.iter().copied().find(|e| sk.kind(*e) == Some(EntityKind::Arc)).unwrap();
        assert!(sk.solve().is_solved());
        let dim = sk.constraints().find(|c| matches!(c.kind, ConstraintKind::Radius { curve, .. } if curve == arc)).unwrap().id;
        sk.set_dimension_value(dim, 0.003).unwrap();
        let opts = sk.dimension_edit_options(dim);
        assert!(sk.solve_with(&opts).is_solved(), "{dims} {corner}");
        let Curve2::Arc { center, .. } = sk.curve(arc).unwrap() else { panic!() };
        if !close(center.x * 1000.0, centre[0], 1e-3) || !close(center.y * 1000.0, centre[1], 1e-3) {
            wrong.push(format!("{dims} corner {corner} centre: {:.4?} vs live {centre:?}", center * 1000.0));
        }
        if !whole {
            continue;
        }
        for (name, l, level, want) in [("bottom", bottom, true, want[0]), ("top", top, true, want[1]), ("left", left, false, want[2]), ("right", right, false, want[3])] {
            let c = sk.curve(l).unwrap();
            let (a, b) = (c.start_point() * 1000.0, c.end_point() * 1000.0);
            let got = if level { [a.y, a.x.min(b.x), a.x.max(b.x)] } else { [a.x, a.y.min(b.y), a.y.max(b.y)] };
            if got.iter().zip(want).any(|(g, w)| !close(*g, w, 1e-3)) {
                wrong.push(format!("{dims} corner {corner} {name}: {got:.4?} vs live {want:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} off:\n{}", wrong.len(), wrong.join("\n"));
}

/// An open L's fillet keeps the legs' free ends when its radius changes: the corner stays and the legs grow back (live c,
/// a fillet using a whole leg typed smaller).
#[test]
fn fillet_radius_change_keeps_an_open_corner() {
    let mut sk = Sketch::new();
    let c = sk.add_point(v(0.0, 0.0));
    let a = sk.add_point(v(0.02186, 0.0));
    let b = sk.add_point(v(0.0, 0.03));
    sk.add_line_between(c, a).unwrap();
    sk.add_line_between(c, b).unwrap();
    let res = sk.fillet_corner(c, 0.021859).unwrap();
    let arc = res.created.iter().copied().find(|e| sk.kind(*e) == Some(EntityKind::Arc)).unwrap();
    assert!(sk.solve().is_solved());
    let dim = sk.constraints().find(|k| matches!(k.kind, ConstraintKind::Radius { curve, .. } if curve == arc)).unwrap().id;
    sk.set_dimension_value(dim, 0.005).unwrap();
    let opts = sk.dimension_edit_options(dim);
    let solved = sk.solve_with(&opts);
    assert!(solved.is_solved(), "{solved:?}");
    let Curve2::Arc { center, .. } = sk.curve(arc).unwrap() else { panic!() };
    assert!(close(center.x, 0.005, 1e-9) && close(center.y, 0.005, 1e-9), "{center:?}");
    for (p, want) in [(a, v(0.02186, 0.0)), (b, v(0.0, 0.03))] {
        let got = sk.point(p).unwrap();
        assert!(close(got.x, want.x, 1e-9) && close(got.y, want.y, 1e-9), "{got:?}");
    }
}

/// A closed fit spline (last point = first) is periodic: smooth at the seam.
#[test]
fn closed_fit_spline_is_smooth_at_the_seam() {
    let mut sk = Sketch::new();
    let mut pts: Vec<DVec2> = (0..12)
        .map(|k| {
            let a = (60.0 + 30.0 * k as f64).to_radians();
            let r = if k % 2 == 0 { 0.0547 } else { 0.0775 };
            v(r * a.cos(), r * a.sin())
        })
        .collect();
    pts.push(pts[0]);
    let id = sk.add_closed_fit_spline(&pts).unwrap();
    let c = sk.curve(id).unwrap();
    let (a, b) = c.domain();
    assert!((c.point(a) - c.point(b)).length() < 1e-12);
    let (ta, tb) = (c.tangent(a).normalize(), c.tangent(b).normalize());
    assert!((ta - tb).length() < 1e-9, "seam tangents {ta} {tb}");
    // Six-fold symmetry: the lobe tip at 90 degrees has a horizontal tangent.
    let near_tip = (0..=200).map(|i| a + (b - a) * i as f64 / 200.0).map(|t| c.point(t)).fold(DVec2::ZERO, |m, p| if p.y > m.y { p } else { m });
    assert!(near_tip.x.abs() < 2e-3 && (near_tip.y - 0.0775).abs() < 1e-3, "{near_tip}");
}

/// Live 1777 / 1836 (SKETCH-SPLINE-CENTRIPETAL): a fit spline's knots are
/// centripetal (cumulative square roots of the chords: s202's p7 has
/// interior knots 0.3425, 0.6367), and a closed one is periodic (live's
/// closed spline extruded 10 mm: 19782.85 mm³, a 1978.285 mm² profile);
/// with no end derivatives the ends are natural (live 1861).
/// Live om190-offset-spline: a spline offset 5 mm is a 39-pole cubic through the true offset at its Greville points
/// (its spans halved where they stray), the source unmoved.
#[test]
fn a_spline_offset_is_lives_many_pole_copy() {
    let mm = |x: f64, y: f64| v(x * 1e-3, y * 1e-3);
    let mut sk = Sketch::new();
    let s = sk.add_fit_spline(&[mm(0.0, 0.0), mm(30.0148, 20.2393), mm(60.0296, 0.0)]).unwrap();
    let res = sk.offset(&[s], -0.005).unwrap();
    let copy = res.created.iter().copied().find(|e| sk.kind(*e) == Some(EntityKind::BSpline)).expect("a spline copy");
    let Some(Geometry::BSpline { control, .. }) = sk.entity(copy).map(|e| e.geometry.clone()) else { panic!() };
    let poles: Vec<DVec2> = control.iter().map(|p| sk.point(*p).unwrap() * 1e3).collect();
    assert_eq!(poles.len(), 39, "{poles:?}");
    for (i, live) in [(0, v(3.5556, -3.5153)), (1, v(4.8063, -2.2504)), (2, v(7.2894, 0.2611)), (19, v(30.0148, 15.2398)), (38, v(56.474, -3.5153))] {
        assert!(poles[i].distance(live) < 2e-4, "pole {i}: {} live {live}", poles[i]);
    }
    let Some(Geometry::FitSpline { points, .. }) = sk.entity(s).map(|e| e.geometry.clone()) else { panic!() };
    let end = sk.point(points[2]).unwrap();
    assert!(end.distance(mm(60.0296, 0.0)) < 1e-9, "the source unmoved: {end}");
}

/// Live om190-offset-ellipse / -offset-spline: an ellipse's or a spline's copy gets one OFFSET and a DISTANCE 5 mm,
/// which holds the copy at that offset: a new value moves it, and it follows its source.
#[test]
fn a_spline_or_ellipse_offset_keeps_an_editable_distance() {
    let mm = |x: f64, y: f64| v(x * 1e-3, y * 1e-3);
    // The copy's distance from its source, least and most, over its length.
    let gap = |sk: &Sketch, src: EntityId, copy: EntityId| {
        let (sc, cc) = (sk.curve(src).unwrap(), sk.curve(copy).unwrap());
        let (u0, u1) = cc.domain();
        (0..=200).map(|i| sc.closest(cc.point(u0 + (u1 - u0) * i as f64 / 200.0)).2).fold((f64::MAX, 0.0f64), |(lo, hi), d| (lo.min(d), hi.max(d)))
    };
    for ellipse in [true, false] {
        let mut sk = Sketch::new();
        let s = if ellipse { sk.add_ellipse(mm(20.1017, 15.0074), mm(15.1451, 0.0), 7.1595e-3) } else { sk.add_fit_spline(&[mm(0.0, 0.0), mm(30.0148, 20.2393), mm(60.0296, 0.0)]).unwrap() };
        let res = sk.offset(&[s], -0.005).unwrap();
        let copy = res.created.iter().copied().find(|e| matches!(sk.kind(*e), Some(EntityKind::BSpline | EntityKind::FitSpline))).expect("a spline copy");
        let kinds: Vec<_> = res.constraints_added.iter().map(|c| sk.constraint(*c).unwrap().kind.clone()).collect();
        assert!(matches!(kinds[..], [ConstraintKind::OffsetPair { .. }, ConstraintKind::Distance { value, .. }] if close(value, 0.005, 1e-12)), "{kinds:?}");
        let dist = res.constraints_added[1];
        assert!(close(sk.measure(dist).unwrap(), 0.005, 2e-5), "{:?}", sk.measure(dist));
        let at = |sk: &Sketch| (0..=8).map(|i| sk.curve(s).unwrap().point(i as f64 / 8.0)).collect::<Vec<_>>();
        let before = at(&sk);
        assert!(sk.solve().is_solved());
        // The source stays as it was (live: the ellipse's axes, the spline's ends to 1e-4 mm).
        assert!(before.iter().zip(at(&sk)).all(|(a, b)| a.distance(b) < 1e-10), "ellipse {ellipse}: the source moved");
        let (lo, hi) = gap(&sk, s, copy);
        assert!(close(lo, 0.005, 5e-5) && close(hi, 0.005, 5e-5), "ellipse {ellipse}: {lo} {hi}");
        sk.set_dimension_value(dist, 0.008).unwrap();
        assert!(sk.solve().is_solved());
        let (lo, hi) = gap(&sk, s, copy);
        assert!(close(lo, 0.008, 5e-5) && close(hi, 0.008, 5e-5), "ellipse {ellipse} at 8: {lo} {hi}");
        let moved = if ellipse { sk.entity(s).and_then(|e| e.center()).unwrap() } else {
            let Some(Geometry::FitSpline { points, .. }) = sk.entity(s).map(|e| e.geometry.clone()) else { panic!() };
            points[1]
        };
        sk.set_point(moved, sk.point(moved).unwrap() + mm(3.0, 2.0)).unwrap();
        assert!(sk.solve().is_solved());
        let (lo, hi) = gap(&sk, s, copy);
        assert!(close(lo, 0.008, 5e-5) && close(hi, 0.008, 5e-5), "ellipse {ellipse} moved: {lo} {hi}");
    }
}

#[test]
fn fit_splines_are_centripetal_and_closed_ones_periodic() {
    let mm = |x: f64, y: f64| v(x * 1e-3, y * 1e-3);
    let pts = [mm(118.591988, -2.29809), mm(128.129138, 7.889517), mm(137.666288, 4.004219), mm(152.043988, -2.29809)];
    let nb = Nurbs::interpolate_with_ends(&pts, v(0.0146, 0.0615), v(0.0245, -0.0123)).unwrap();
    let inner: Vec<f64> = nb.knots.iter().copied().filter(|k| *k > 1e-9 && *k < 1.0 - 1e-9).collect();
    assert!(inner.len() == 2 && (inner[0] - 0.3425).abs() < 1e-4 && (inner[1] - 0.6367).abs() < 1e-4, "{inner:?}");
    // Live 1861: skFitSpline through 4 points, no derivatives: centripetal
    // knots, natural ends, these control points.
    let nb = Nurbs::interpolate(&[mm(0.0, 0.0), mm(10.0, 2.0), mm(12.0, 10.0), mm(25.0, 12.0)]).unwrap();
    assert_eq!(nb.degree, 3);
    let inner: Vec<f64> = nb.knots.iter().copied().filter(|k| *k > 1e-9 && *k < 1.0 - 1e-9).collect();
    assert!(inner.len() == 2 && (inner[0] - 0.32950028).abs() < 1e-8 && (inner[1] - 0.625795524).abs() < 1e-8, "{inner:?}");
    let live = [(0.0, 0.0), (4.24206415, -0.117932998), (12.29870301, -0.341914423), (9.459277054, 12.86737159), (19.433440481, 12.310685391), (25.0, 12.0)];
    assert_eq!(nb.ctrl.len(), live.len());
    for (c, (x, y)) in nb.ctrl.iter().zip(live) {
        assert!((*c - mm(x, y)).length() < 1e-9, "{c} vs ({x}, {y}) mm");
    }
    let mut sk = Sketch::new();
    let ring = [mm(0.0, 0.0), mm(30.0, -10.0), mm(50.0, 15.0), mm(25.0, 35.0), mm(-5.0, 20.0), mm(0.0, 0.0)];
    let id = sk.add_closed_fit_spline(&ring).unwrap();
    let c = sk.curve(id).unwrap();
    let (a, b) = c.domain();
    let q: Vec<DVec2> = (0..=20000).map(|i| c.point(a + (b - a) * i as f64 / 20000.0)).collect();
    let area = q.windows(2).map(|w| w[0].perp_dot(w[1])).sum::<f64>().abs() * 0.5 * 1e6;
    assert!((area - 1978.285).abs() < 0.01, "{area} mm²");
    assert!((c.tangent(a).normalize() - c.tangent(b).normalize()).length() < 1e-9);
}

/// A closed 3D fit (Onshape's opFitSpline through points whose last is the first) is the closed sketch spline's
/// periodic cubic at the centripetal parameters (live 1836 above; cf-3d-spline's Curve 1 then has live's box): on a
/// plane its control points are the sketch's, and tilting the points tilts the curve.
#[test]
fn a_closed_3d_fit_is_the_closed_sketch_splines() {
    let mm = |x: f64, y: f64| v(x * 1e-3, y * 1e-3);
    let ring = [mm(0.0, 0.0), mm(30.0, -10.0), mm(50.0, 15.0), mm(25.0, 35.0), mm(-5.0, 20.0), mm(0.0, 0.0)];
    let flat = Nurbs::interpolate_periodic(&ring).unwrap();
    let (knots, poles) = noshape_sketch::nurbs::fit_3d_closed(&ring.map(|p| glam::DVec3::new(p.x, p.y, 0.0))).unwrap();
    assert_eq!(poles.len(), flat.ctrl.len());
    assert!(knots.iter().zip(&flat.knots).all(|(a, b)| (a - b).abs() < 1e-12), "{knots:?} vs {:?}", flat.knots);
    for (p, c) in poles.iter().zip(&flat.ctrl) {
        assert!((p.truncate() - *c).length() < 1e-12 && p.z.abs() < 1e-15, "{p} vs {c}");
    }
    let tilt = glam::DQuat::from_axis_angle(glam::DVec3::new(1.0, 2.0, 0.5).normalize(), 0.7);
    let (_, tilted) = noshape_sketch::nurbs::fit_3d_closed(&ring.map(|p| tilt * glam::DVec3::new(p.x, p.y, 0.0))).unwrap();
    for (p, c) in tilted.iter().zip(&flat.ctrl) {
        assert!((*p - tilt * glam::DVec3::new(c.x, c.y, 0.0)).length() < 1e-12, "{p}");
    }
}

/// Live (behaviours "psb (10-24 j) sketch offset constraints", qa4
/// OFF-CONSTR): the first pair gets the offset DISTANCE, every other pair an
/// OFFSET tied to it, so the copies follow their sources when those move and
/// the one distance drives them all.
#[test]
fn offset_copies_follow_their_sources() {
    let mut sk = Sketch::new();
    let r = sk.corner_rectangle(v(0.0, 0.0), v(4.0, 2.0));
    let res = sk.offset(&r.curves, 0.5).unwrap();
    let kinds: Vec<&ConstraintKind> = res.constraints_added.iter().filter_map(|c| sk.constraint(*c)).map(|c| &c.kind).collect();
    let dist: Vec<ConstraintId> = res.constraints_added.iter().copied().filter(|c| matches!(sk.constraint(*c).map(|c| &c.kind), Some(ConstraintKind::Distance { .. }))).collect();
    assert_eq!(dist.len(), 1, "{kinds:?}");
    assert_eq!(kinds.iter().filter(|k| matches!(k, ConstraintKind::OffsetPair { .. })).count(), 3, "{kinds:?}");
    assert!(!kinds.iter().any(|k| matches!(k, ConstraintKind::Parallel { .. })), "{kinds:?}");
    assert!(sk.solve().is_solved());
    let copies: Vec<EntityId> = res.created.iter().copied().filter(|e| sk.kind(*e) == Some(EntityKind::Line)).collect();
    // Each copy with its source: the parallel side nearest to it.
    let ends = |sk: &Sketch, id: EntityId| {
        let (a, b) = sk.endpoints(id).unwrap();
        (sk.point(a).unwrap(), sk.point(b).unwrap())
    };
    let pairs: Vec<(EntityId, EntityId)> = copies
        .iter()
        .map(|&c| {
            let (c0, c1) = ends(&sk, c);
            let src = *r.curves.iter().filter(|&&s| { let (a, b) = ends(&sk, s); (b - a).perp_dot(c1 - c0).abs() < 1e-9 }).min_by(|&&x, &&y| {
                let m = (c0 + c1) / 2.0;
                let dx = { let (a, b) = ends(&sk, x); ((a + b) / 2.0 - m).length() };
                let dy = { let (a, b) = ends(&sk, y); ((a + b) / 2.0 - m).length() };
                dx.total_cmp(&dy)
            }).unwrap();
            (src, c)
        })
        .collect();
    let gap = |sk: &Sketch, want: f64| {
        for &(src, copy) in &pairs {
            let (s0, s1) = sk.endpoints(src).unwrap();
            let (a, b) = (sk.point(s0).unwrap(), sk.point(s1).unwrap());
            let (c0, c1) = sk.endpoints(copy).unwrap();
            for p in [sk.point(c0).unwrap(), sk.point(c1).unwrap()] {
                let d = (b - a).perp_dot(p - a).abs() / (b - a).length();
                assert!(close(d, want, 1e-7), "copy {copy:?} of {src:?} at {d}, not {want}");
            }
        }
    };
    gap(&sk, 0.5);
    // The source's right side moves out: its copy follows, still 0.5 inside.
    let rep = sk.drag(&[(DragHandle::Entity { id: r.curves[1], grab: v(4.0, 1.0) }, v(6.0, 1.0))]);
    assert!(rep.is_solved(), "{rep:?}");
    gap(&sk, 0.5);
    // The one distance drives every copy.
    sk.set_dimension_value(dist[0], 0.3).unwrap();
    assert!(sk.solve().is_solved());
    gap(&sk, 0.3);
}

/// Live hm1228-sk-ofsarcheld2 s221: an offset of 5 inside a fixed circle of 15.1 set to 16 isn't solved ("Sketch could not be
/// solved."), the copy stays as it is; ours made a circle of -0.9. 15 still solves after it.
#[test]
fn an_offset_deeper_than_its_circle_is_not_solved() {
    for typed in [true, false] {
        let mut sk = Sketch::new();
        let c = sk.add_circle(v(0.0, 0.0), 15.1451);
        sk.add_constraint(ConstraintKind::Fix { entity: c }).unwrap();
        let res = sk.offset(&[c], 5.0).unwrap();
        let (dist, copy) = (res.constraints_added[0], *res.created.last().unwrap());
        let r = |sk: &Sketch, id| match sk.curve(id) {
            Some(Curve2::Circle { radius, .. }) => radius,
            other => panic!("{other:?}"),
        };
        let inside = sk.constraint(dist).and_then(|c| c.value()).unwrap().signum();
        let solve = |sk: &mut Sketch, to: f64| {
            sk.set_dimension_value(dist, to * inside).unwrap();
            let opts = if typed { sk.dimension_edit_options(dist) } else { noshape_sketch::SolveOptions::default() };
            sk.solve_with(&opts).status
        };
        let status = solve(&mut sk, 16.0);
        assert!(matches!(status, SolveStatus::Overconstrained { .. }), "typed {typed}: {status:?}");
        assert!(close(r(&sk, copy), 10.1451, 1e-7) && close(r(&sk, c), 15.1451, 1e-7), "typed {typed}: {} {}", r(&sk, copy), r(&sk, c));
        assert_eq!(solve(&mut sk, 15.0), SolveStatus::Solved);
        assert!(close(r(&sk, copy), 0.1451, 1e-7), "typed {typed}: {}", r(&sk, copy));
    }
}

/// Live (behaviours "psb (10-24 j)" (c), "qa4 round 5" (4)): a lone line or
/// circle gets one DISTANCE and one OFFSET on the pair alone; the line's copy
/// stays parallel when its source turns, the circle's grows with the value.
#[test]
fn offset_lone_line_and_circle_stay_offsets() {
    let mut sk = Sketch::new();
    let l = sk.add_line(v(0.0, 0.0), v(4.0, 0.0));
    let res = sk.offset(&[l], 1.0).unwrap();
    let kinds: Vec<ConstraintKind> = res.constraints_added.iter().filter_map(|c| sk.constraint(*c)).map(|c| c.kind.clone()).collect();
    assert_eq!(kinds.len(), 2, "{kinds:?}");
    assert!(matches!(kinds[0], ConstraintKind::Distance { .. }) && matches!(kinds[1], ConstraintKind::OffsetPair { .. }), "{kinds:?}");
    let copy = res.created.iter().copied().find(|e| sk.kind(*e) == Some(EntityKind::Line)).unwrap();
    let rep = sk.drag(&[(DragHandle::Entity { id: l, grab: v(4.0, 0.0) }, v(4.0, 2.0))]);
    assert!(rep.is_solved(), "{rep:?}");
    let (s0, s1) = sk.endpoints(l).unwrap();
    let (a, b) = (sk.point(s0).unwrap(), sk.point(s1).unwrap());
    let (c0, c1) = sk.endpoints(copy).unwrap();
    for p in [sk.point(c0).unwrap(), sk.point(c1).unwrap()] {
        assert!(close((b - a).perp_dot(p - a).abs() / (b - a).length(), 1.0, 1e-7), "{p}");
    }

    let mut sk = Sketch::new();
    let c = sk.add_circle(v(0.0, 0.0), 5.0);
    let res = sk.offset(&[c], -3.0).unwrap();
    let dist = res.constraints_added[0];
    assert!(matches!(sk.constraint(dist).map(|c| &c.kind), Some(ConstraintKind::Distance { .. })));
    assert!(matches!(sk.constraint(res.constraints_added[1]).map(|c| &c.kind), Some(ConstraintKind::OffsetPair { .. })));
    let copy = *res.created.last().unwrap();
    sk.set_dimension_value(dist, 2.0).unwrap();
    assert!(sk.solve().is_solved());
    let r = |sk: &Sketch, id| match sk.curve(id) {
        Some(Curve2::Circle { radius, .. }) => radius,
        other => panic!("{other:?}"),
    };
    assert!(close(r(&sk, copy) - r(&sk, c), 2.0, 1e-7), "{} {}", r(&sk, copy), r(&sk, c));
}

/// Live "skb (10-25) sketch Use on a face sketch": a used circle's centre
/// point is construction; a used line's end points are not.
#[test]
fn used_circle_centre_is_construction() {
    let mut sk = Sketch::new();
    let res = sk.use_external(&Curve2::Circle { center: v(10.0, 10.0), radius: 3.0 }).unwrap();
    let circle = *res.created.last().unwrap();
    let centre = sk.entity(circle).and_then(|e| e.center()).unwrap();
    assert!(sk.entity(centre).unwrap().construction && sk.entity(centre).unwrap().external);
    let res = sk.use_external(&Curve2::Line { a: v(40.0, 20.0), b: v(0.0, 20.0) }).unwrap();
    let line = *res.created.last().unwrap();
    let (a, b) = sk.endpoints(line).unwrap();
    assert!(!sk.entity(a).unwrap().construction && !sk.entity(b).unwrap().construction);
}

/// SKETCH-DEGENERATE-SOLVE (live behaviours "skasm (2026-10-31) hole row
/// name, unsolvable dimension colours" (b)): a 20 × 10 corner rectangle from
/// the origin (bottom 20, left 10), the top-right corner filleted R6, then
/// R20: live solves it with the arc's centre at (0, −10), the right edge
/// running down to y −10 and the top line shrunk to a point.
#[test]
fn fillet_radius_past_the_rectangle_collapses_the_top_line() {
    let mut sk = Sketch::new();
    let r = sk.corner_rectangle(v(0.0, 0.0), v(0.020, 0.010));
    // The corner on the origin (live: Coincident with it).
    sk.add_constraint(ConstraintKind::Fix { entity: r.points[0] }).unwrap();
    sk.add_constraint(ConstraintKind::Length { curve: r.curves[0], value: 0.020 }).unwrap();
    sk.add_constraint(ConstraintKind::Length { curve: r.curves[3], value: 0.010 }).unwrap();
    let res = sk.fillet_corner(r.points[2], 0.006).unwrap();
    let arc = res.created.iter().copied().find(|e| sk.kind(*e) == Some(EntityKind::Arc)).unwrap();
    assert!(sk.solve().is_solved());
    let dim = sk.constraints().find(|c| matches!(c.kind, ConstraintKind::Radius { curve, .. } if curve == arc)).unwrap().id;
    sk.set_dimension_value(dim, 0.020).unwrap();
    let opts = sk.dimension_edit_options(dim);
    let rep = sk.solve_with(&opts);
    let Curve2::Arc { center, .. } = sk.curve(arc).unwrap() else { panic!() };
    let right = sk.curve(r.curves[1]).unwrap();
    let top = sk.curve(r.curves[2]).unwrap();
    eprintln!("{rep:?}\ncentre {center:?} right {:?}–{:?} top {:?}–{:?}", right.start_point(), right.end_point(), top.start_point(), top.end_point());
    assert!(rep.is_solved(), "{rep:?}");
    assert!((center - v(0.0, -0.010)).length() < 1e-9, "{center:?}");
    assert!((top.end_point() - top.start_point()).length() < 1e-9);
    assert!(right.start_point().y.min(right.end_point().y) < -0.010 + 1e-9);
}

/// Live (the same request, (b)): a distance dimension set to 0 between a
/// rectangle's top and bottom solves, the lines coincident and the sides
/// shrunk to points (a dimension edit may collapse lines; CON-HV-COLLAPSE
/// only refuses constraints doing it).
#[test]
fn distance_set_to_zero_collapses_the_sides() {
    let mut sk = Sketch::new();
    let r = sk.corner_rectangle(v(0.0, 0.0), v(0.020, 0.010));
    sk.add_constraint(ConstraintKind::Fix { entity: r.points[0] }).unwrap();
    sk.add_constraint(ConstraintKind::Length { curve: r.curves[0], value: 0.020 }).unwrap();
    let d = sk.add_constraint(ConstraintKind::Distance { a: r.curves[0], b: r.curves[2], value: 0.010, mode: DistanceMode::default() }).unwrap();
    assert!(sk.solve().is_solved());
    sk.set_dimension_value(d, 0.0).unwrap();
    let opts = sk.dimension_edit_options(d);
    let rep = sk.solve_with(&opts);
    assert!(rep.is_solved(), "{rep:?}");
    let side = sk.curve(r.curves[1]).unwrap();
    assert!((side.end_point() - side.start_point()).length() < 1e-9, "{side:?}");
}

/// Live sketch-tools-1123 fillet.md / chamfer.md: two crossing lines picked left of and below their crossing: each is
/// cut there keeping the picked side, the fillet (no visualSharp point) or chamfer joins them in that quadrant.
#[test]
fn picked_crossing_lines_fillet_and_chamfer_in_the_picks_quadrant() {
    let mm = |x: f64, y: f64| v(x * 1e-3, y * 1e-3);
    let lines = |sk: &mut Sketch| (sk.add_line(mm(-110.0, -25.0), mm(-75.0, -25.0)), sk.add_line(mm(-92.0, -10.0), mm(-92.0, -45.0)));
    let ends = |sk: &Sketch, id: EntityId| {
        let c = sk.curve(id).unwrap();
        (c.start_point() * 1e3, c.end_point() * 1e3)
    };
    let near = |p: DVec2, x: f64, y: f64| (p - v(x, y)).length() < 1e-6;

    let mut sk = Sketch::new();
    let (h, w) = lines(&mut sk);
    let r = sk.fillet_picked((h, mm(-100.0, -25.0)), (w, mm(-92.0, -35.0)), 3e-3).unwrap();
    assert!(sk.solve().is_solved());
    let (hs, he) = ends(&sk, h);
    let (ws, we) = ends(&sk, w);
    assert!(near(hs, -110.0, -25.0) && near(he, -95.0, -25.0), "horizontal {hs} {he}");
    assert!(near(ws, -92.0, -28.0) && near(we, -92.0, -45.0), "vertical {ws} {we}");
    let arc = r.created.iter().copied().find(|e| sk.kind(*e) == Some(EntityKind::Arc)).expect("the fillet arc");
    let Some(Curve2::Arc { center, radius, .. }) = sk.curve(arc) else { panic!("an arc") };
    assert!(near(center * 1e3, -95.0, -28.0) && close(radius, 3e-3, 1e-12), "arc {center} r {radius}");
    let lone = sk.entities().filter(|e| e.kind() == EntityKind::Point && sk.users_of_point(e.id).is_empty()).count();
    assert_eq!(lone, 0, "no visualSharp point");

    let mut sk = Sketch::new();
    let (h, w) = lines(&mut sk);
    sk.chamfer_picked((h, mm(-100.0, -25.0)), (w, mm(-92.0, -35.0)), 4e-3, 6e-3).unwrap();
    assert!(sk.solve().is_solved());
    let (hs, he) = ends(&sk, h);
    let (ws, we) = ends(&sk, w);
    assert!(near(hs, -110.0, -25.0) && near(he, -96.0, -25.0), "horizontal {hs} {he}");
    assert!(near(ws, -92.0, -31.0) && near(we, -92.0, -45.0), "vertical {ws} {we}");
    // (Live sk28-chamfer-two-lines: no point at the sharp, the legs' starts only coincident.)
    let lone = sk.entities().filter(|e| e.kind() == EntityKind::Point && sk.users_of_point(e.id).is_empty()).count();
    assert_eq!(lone, 0, "no point at the sharp");

    let mut sk = Sketch::new();
    let a = sk.add_line(mm(0.0, 0.0), mm(10.0, 0.0));
    let b = sk.add_line(mm(0.0, 5.0), mm(10.0, 5.0));
    let n = sk.entities().count();
    assert!(sk.fillet_picked((a, mm(5.0, 0.0)), (b, mm(5.0, 5.0)), 1e-3).is_err(), "parallel lines");
    assert_eq!(sk.entities().count(), n, "left as it was");
}

/// Two lines short of their crossing: filleted when the arc touches both within their ends (live
/// ev1214-sketch-fillet-separate-lines, R5), else left alone (live2 hm1219-sktools-fillet s240, R3).
#[test]
fn a_picked_fillet_never_lengthens_the_lines() {
    let mm = |x: f64, y: f64| v(x * 1e-3, y * 1e-3);
    let mut sk = Sketch::new();
    let a = sk.add_line(mm(5.23, 5.09), mm(15.15, 5.09));
    let b = sk.add_line(mm(20.10, 8.12), mm(20.10, 18.04));
    let before = sk.entity_count();
    assert!(sk.fillet_picked((a, mm(10.0, 5.09)), (b, mm(20.10, 14.0)), 3e-3).is_err(), "R3 would touch the level line 2 mm past its end");
    assert_eq!(sk.entity_count(), before);
    let r = sk.fillet_picked((a, mm(10.0, 5.09)), (b, mm(20.10, 14.0)), 5e-3).unwrap();
    assert!(r.created.iter().any(|e| sk.kind(*e) == Some(EntityKind::Arc)));
}

/// Live2 hm1224-lowlevel s397, s447 (two takes): an upright line 8 mm beside a level one's end, ending 8 or 2 mm above it:
/// R5 would lengthen them, so both stay as they are.
#[test]
fn a_picked_fillet_too_small_for_two_lines_apart_changes_nothing() {
    let mm = |x: f64, y: f64| v(x * 1e-3, y * 1e-3);
    for (x, low, from, to) in [(-89.769, 28.2249, -81.7834, -44.8845), (0.2754, 22.1669, 8.261, 45.1599)] {
        let mut sk = Sketch::new();
        let level = sk.add_line(mm(from, 20.2393), mm(to, 20.2393));
        let upright = sk.add_line(mm(x, low), mm(x, 65.1239));
        let before = sk.entity_count();
        assert!(sk.fillet_picked((level, mm(from + 20.0, 20.2393)), (upright, mm(x, 50.0)), 5e-3).is_err(), "at {x}");
        assert_eq!(sk.entity_count(), before);
    }
}

#[test]
fn a_circles_centre_on_a_line_is_a_trim_boundary_as_live() {
    // Live (skasm circle-trim-cons-1125): a click between the centre and the right crossing removes only that span; the
    // left piece ends on the centre point.
    let mut sk = Sketch::new();
    let g = sk.add_line(v(0.0, 0.0), v(40.0, 0.0));
    let c = sk.add_circle(v(20.0, 0.0), 5.0);
    let centre = sk.entity(c).and_then(|e| e.center()).unwrap();
    let (t0, t1) = sk.trim_span(g, v(22.0, 0.0)).unwrap();
    let curve = sk.curve(g).unwrap();
    let (a, b) = (curve.point(t0.min(t1)).x, curve.point(t0.max(t1)).x);
    assert!((a - 20.0).abs() < 1e-6 && (b - 25.0).abs() < 1e-6, "hover span {a}..{b}");
    sk.trim(g, v(22.0, 0.0)).unwrap();
    let (_, end) = sk.endpoints(g).unwrap();
    assert_eq!(end, centre, "the left piece ends on the circle's centre");
    let rest: Vec<_> = sk.entities().filter(|e| e.kind() == EntityKind::Line && e.id != g).map(|e| e.id).collect();
    let (s, _) = sk.endpoints(rest[0]).unwrap();
    assert!((sk.point(s).unwrap().x - 25.0).abs() < 1e-6, "the right piece starts at the crossing");
}

/// Live sk28-chamfer-value-box s22: a corner chamfer's first distance 5 -> 3 mm moves its end along the side; the
/// virtual sharp, and so the rectangle, stay.
#[test]
fn a_chamfer_distance_edit_keeps_the_sharp() {
    let mm = |x: f64, y: f64| v(x * 1e-3, y * 1e-3);
    let mut sk = Sketch::new();
    let r = sk.corner_rectangle(mm(0.0, 0.0), mm(40.0, 30.0));
    let at = |sk: &Sketch, p: EntityId| sk.point(p).unwrap() * 1e3;
    let corner = r.points.iter().copied().find(|p| (at(&sk, *p) - v(40.0, 30.0)).length() < 1e-9).expect("the corner");
    sk.chamfer_corner(corner, 5e-3, 5e-3).unwrap();
    assert!(sk.solve().is_solved());
    let (dim, leg) = sk
        .constraints()
        .find_map(|c| match c.kind {
            ConstraintKind::Length { curve, .. } if sk.entity(curve).is_some_and(|e| e.construction) => Some((c.id, curve)),
            _ => None,
        })
        .expect("a chamfer leg's length");
    sk.set_dimension_value(dim, 3e-3).unwrap();
    let opts = sk.dimension_edit_options(dim);
    assert!(sk.solve_with(&opts).is_solved());
    let (s, e) = sk.endpoints(leg).unwrap();
    let (s, e) = (at(&sk, s), at(&sk, e));
    assert!((s - v(40.0, 30.0)).length() < 1e-6 && (at(&sk, corner) - v(40.0, 30.0)).length() < 1e-6, "the sharp stays: {s}");
    assert!(((e - s).length() - 3.0).abs() < 1e-6, "the leg 3 mm: {s} -> {e}");
}

/// Live sk28-circular-pattern-drag-after s24-27: the seed circle's centre dragged 20 -> 30 mm: the pattern turns and
/// grows about its centre, which stays at the origin.
#[test]
fn a_circular_patterns_centre_stays_when_its_seed_is_dragged() {
    let mut sk = Sketch::new();
    let c = sk.add_circle(v(0.02, 0.0), 0.005);
    sk.circular_pattern_linked_groups(&[c], v(0.0, 0.0), 3, 2.0 * PI).unwrap();
    assert!(sk.solve().is_solved());
    let centre = sk
        .constraints()
        .find_map(|k| match k.kind {
            ConstraintKind::CircularPatternLink { center, .. } => Some(center),
            _ => None,
        })
        .expect("the pattern's centre");
    let seed = sk.entity(c).unwrap().point_refs()[0];
    for x in [0.022, 0.026, 0.030] {
        sk.drag(&[(DragHandle::Point(seed), v(x, 0.0))]);
    }
    let at = sk.point(centre).unwrap();
    assert!(at.length() < 1e-9, "the centre stays: {at}");
    assert!((sk.point(seed).unwrap() - v(0.03, 0.0)).length() < 1e-9, "the seed at the pointer");
}

/// Live sk28-split-point-drag s19-s22: a horizontal line from the Origin split at 10 mm, its split point dragged
/// 8 mm straight up: the point stays near 10 mm and the far end at 30 mm.
#[test]
fn a_split_lines_point_dragged_off_the_axis_leaves_the_far_end() {
    let mut sk = Sketch::new();
    let l = sk.add_line(v(0.0, 0.0), v(0.03, 0.0));
    let o = sk.use_external_point(v(0.0, 0.0));
    let (s, _) = sk.endpoints(l).unwrap();
    sk.add_constraint(ConstraintKind::Coincident { a: s, b: o }).unwrap();
    sk.add_constraint(ConstraintKind::Horizontal { a: l, b: None }).unwrap();
    let res = sk.split(l, v(0.01, 0.0)).unwrap();
    let p = res.created[0];
    let far = |sk: &Sketch| sk.entities().filter(|e| e.kind() == EntityKind::Line).filter_map(|e| sk.endpoints(e.id)).map(|(_, b)| sk.point(b).unwrap()).fold(0.0_f64, |m, q| m.max(q.x));
    let start = sk.clone();
    for k in 1..=4 {
        let to = v(0.01, 0.002 * k as f64);
        if k == 1 {
            sk.begin_drag(&[(DragHandle::Point(p), to)]);
        }
        sk.restore_geometry(&start);
        sk.drag(&[(DragHandle::Point(p), to)]);
    }
    assert!((far(&sk) - 0.03).abs() < 1e-6, "the far end stays at 30 mm: {}", far(&sk));
    assert!((sk.point(p).unwrap() - v(0.01, 0.0)).length() < 5e-4, "the point stays near 10 mm: {:?}", sk.point(p));
}

/// Live us189-fillet-corner: a corner of a used face loop (each line on its own end point) takes a fillet, the used
/// lines cut back to the arc.
#[test]
fn a_used_loops_corner_takes_a_fillet() {
    let mut sk = Sketch::new();
    let a = sk.use_external(&Curve2::Line { a: v(-10.0, -5.0), b: v(30.0, -5.0) }).unwrap();
    let b = sk.use_external(&Curve2::Line { a: v(30.0, -5.0), b: v(30.0, 15.0) }).unwrap();
    let line = |r: &EditResult| *r.created.iter().find(|e| sk.kind(**e) == Some(EntityKind::Line)).unwrap();
    let (la, lb) = (line(&a), line(&b));
    let corner = sk.endpoints(la).unwrap().1;
    let res = sk.fillet_corner(corner, 5.0).unwrap();
    let arc = *res.created.iter().find(|e| sk.kind(**e) == Some(EntityKind::Arc)).expect("an arc");
    assert!(matches!(sk.curve(arc), Some(Curve2::Arc { radius, .. }) if close(radius, 5.0, 1e-9)));
    assert!(matches!(sk.curve(la), Some(Curve2::Line { b, .. }) if close(b.x, 25.0, 1e-6)), "{:?}", sk.curve(la));
    assert!(matches!(sk.curve(lb), Some(Curve2::Line { a, .. }) if close(a.y, 0.0, 1e-6)), "{:?}", sk.curve(lb));
}

/// Live2 hm1219-sktools-trim s165-s196 (Top): five lines and a circle on the first two's crossing; the first line trimmed
/// right of the fourth and left of the circle, the slanted fifth below the second and fourth's crossing, then the fourth
/// between the first and that crossing. Live: 7 COINCIDENT (the circle's 2, the first line's start on the circle, the
/// fifth's start, the split pieces' 3 less the first line's end on the fourth). Here the fourth's lower piece shares the
/// first line's end, which counts as one.
#[test]
fn trimming_a_line_between_a_trimmed_end_and_a_crossing_leaves_lives_coincidents() {
    let m = |x: f64, y: f64| v(x * 1e-3, y * 1e-3);
    let mut sk = Sketch::new();
    let l1 = sk.add_line(m(0.0, 0.0), m(60.0296, 0.0));
    sk.add_line(m(0.0, 20.2393), m(60.0296, 20.2393));
    let l3 = sk.add_line(m(15.1451, -9.7755), m(15.1451, 30.1525));
    let l4 = sk.add_line(m(40.2033, -9.7755), m(40.2033, 30.1525));
    let l5 = sk.add_line(m(25.0582, 5.0943), m(55.073, 35.1091));
    let c = sk.add_point(m(15.1451, 0.0));
    sk.add_circle_at(c, 6.0596e-3).unwrap();
    sk.add_constraint(ConstraintKind::Coincident { a: c, b: l1 }).unwrap();
    sk.add_constraint(ConstraintKind::Coincident { a: c, b: l3 }).unwrap();
    for (line, at) in [(l1, m(50.0, 0.0)), (l1, m(4.0, 0.0)), (l5, m(40.0, 20.0)), (l4, m(40.0, 20.0))] {
        sk.trim_near(line, at, 1.5e-3 / 3.6).unwrap();
    }
    let coincident = sk.constraints().filter(|c| matches!(c.kind, ConstraintKind::Coincident { .. })).count();
    let mut users = std::collections::HashMap::new();
    for e in sk.entities().filter(|e| sk.curve(e.id).is_some()) {
        if let Some((s, t)) = sk.endpoints(e.id) {
            *users.entry(s).or_insert(0) += 1;
            *users.entry(t).or_insert(0) += 1;
        }
    }
    let shared: usize = users.values().map(|n: &usize| n.saturating_sub(1)).sum();
    assert_eq!(coincident + shared, 7, "{coincident} Coincident, {shared} shared");
    assert_eq!(sk.endpoints(l4).map(|(_, e)| sk.point(e).unwrap()), sk.endpoints(l1).map(|(_, e)| sk.point(e).unwrap()));
}

/// Live2 hm1221-userflow4 s178 (t1 = t2): a closed loop of five lines and an arc, a corner on the Origin, offset 5 mm out,
/// the distance set to 3: nothing scales; the corner stays, and the copies of the two sides through it move to 3 mm.
#[test]
fn a_loops_new_offset_distance_scales_nothing() {
    let mm = |x: f64, y: f64| v(x * 1e-3, y * 1e-3);
    let mut sk = Sketch::new();
    let o = sk.add_entity(Geometry::Point { pos: v(0.0, 0.0) }, false, true).unwrap();
    let p: Vec<EntityId> = [(0.0, 0.0), (60.0296, 0.0), (55.073, 10.0508), (20.1017, 10.0508), (20.1017, 40.0656), (0.0, 40.0656)].iter().map(|(x, y)| sk.add_point(mm(*x, *y))).collect();
    let c = sk.add_point(mm(10.05085, 40.0656));
    let line = |sk: &mut Sketch, a: usize, b: usize| sk.add_line_between(p[a], p[b]).unwrap();
    let (bottom, slant, top, side) = (line(&mut sk, 0, 1), line(&mut sk, 1, 2), line(&mut sk, 2, 3), line(&mut sk, 3, 4));
    let arc = sk.add_arc_between(c, p[4], p[5]).unwrap();
    let left = line(&mut sk, 5, 0);
    for k in [
        ConstraintKind::Coincident { a: p[0], b: o },
        ConstraintKind::Horizontal { a: bottom, b: None },
        ConstraintKind::Horizontal { a: top, b: None },
        ConstraintKind::Vertical { a: side, b: None },
        ConstraintKind::Tangent { a: side, b: arc },
        ConstraintKind::Vertical { a: p[5], b: Some(o) },
    ] {
        sk.add_constraint(k).unwrap();
    }
    // The lines hanging on the loop: up from the bottom's middle to the top, one ending on the slanted side, one on the right side.
    let mut hanging = |a: (f64, f64), b: (f64, f64)| {
        let (a, b) = (sk.add_point(mm(a.0, a.1)), sk.add_point(mm(b.0, b.1)));
        (sk.add_line_between(a, b).unwrap(), a, b)
    };
    let up = hanging((30.0148, 0.0), (30.0148, 10.0508));
    let to_slant = hanging((45.1599, 7.0218), (56.5668, 7.0218));
    let to_side = hanging((2.2029, 25.1959), (20.1017, 25.1959));
    for k in [
        ConstraintKind::Midpoint { point: up.1, curve: bottom },
        ConstraintKind::Perpendicular { a: up.0, b: bottom },
        ConstraintKind::Coincident { a: up.2, b: top },
        ConstraintKind::Parallel { a: to_slant.0, b: bottom },
        ConstraintKind::Coincident { a: to_slant.2, b: slant },
        ConstraintKind::Parallel { a: to_side.0, b: bottom },
        ConstraintKind::Coincident { a: to_side.2, b: side },
    ] {
        sk.add_constraint(k).unwrap();
    }
    let r = sk.offset(&[bottom, slant, top, side, arc, left], -0.005).unwrap();
    assert!(sk.solve().is_solved());
    let lowest = |sk: &Sketch| r.created.iter().filter_map(|e| sk.point(*e)).fold(DVec2::splat(f64::INFINITY), DVec2::min);
    assert!((lowest(&sk) - mm(-5.0, -5.0)).length() < 1e-8, "5 mm out: {:?}", lowest(&sk));
    let dist = r.constraints_added.iter().copied().find(|c| matches!(sk.constraint(*c).unwrap().kind, ConstraintKind::Distance { .. })).unwrap();
    sk.set_dimension_value(dist, 0.003).unwrap();
    assert!(sk.scale_for_edit(dist), "placed, not scaled");
    assert!(sk.solve_with(&sk.dimension_edit_options(dist)).is_solved());
    assert!((lowest(&sk) - mm(-3.0, -3.0)).length() < 1e-8, "3 mm out: {:?}", lowest(&sk));
    assert!(sk.point(p[0]).unwrap().length() < 1e-9, "the corner on the Origin");
    // Live's corners, the arc's centre and its copy's radius (15.0508, as before).
    for (q, at) in p.iter().zip([(0.0, 0.0), (61.0159, 0.0), (55.073, 12.0508), (24.1017, 12.0508), (24.1017, 40.0656), (0.0, 40.0656)]) {
        assert!((sk.point(*q).unwrap() - mm(at.0, at.1)).length() < 1e-6, "{:?}, live {at:?}", sk.point(*q));
    }
    assert!((sk.point(c).unwrap() - mm(12.0508, 40.0656)).length() < 1e-6, "{:?}", sk.point(c));
    let copy = r.created.iter().find_map(|e| match sk.curve(*e)? { Curve2::Arc { radius, .. } => Some(radius), _ => None }).unwrap();
    assert!((copy - 15.0508e-3).abs() < 1e-6, "{copy}");
    // The hanging lines go along as wholes.
    for (l, a, b) in [(up, (30.508, 0.0), (30.508, 12.0508)), (to_slant, (45.1599, 9.0218), (56.5668, 9.0218)), (to_side, (6.2029, 25.1959), (24.1017, 25.1959))] {
        for (q, at) in [(l.1, a), (l.2, b)] {
            assert!((sk.point(q).unwrap() - mm(at.0, at.1)).length() < 1e-6, "{:?}, live {at:?}", sk.point(q));
        }
    }
    // s198: the slanted side's upper corner filleted R5, then R2: the side goes along whole with the arc's end on it, its
    // direction kept, and the line hanging on it too; the top stays.
    let res = sk.fillet_corner(p[2], 0.005).unwrap();
    let round = res.created.iter().copied().find(|e| sk.kind(*e) == Some(EntityKind::Arc)).unwrap();
    assert!(sk.solve().is_solved());
    let dim = sk.constraints().find(|c| matches!(c.kind, ConstraintKind::Radius { curve, .. } if curve == round)).unwrap().id;
    sk.set_dimension_value(dim, 0.002).unwrap();
    sk.scale_for_edit(dim);
    assert!(sk.solve_with(&sk.dimension_edit_options(dim)).is_solved());
    let ends = |l: EntityId| {
        let c = sk.curve(l).unwrap();
        [c.start_point(), c.end_point()]
    };
    let outer = r.created.iter().filter_map(|e| sk.point(*e)).fold(DVec2::splat(f64::NEG_INFINITY), DVec2::max);
    assert!((outer.x - 63.9748e-3).abs() < 1e-6, "the copy's bottom right corner {outer:?}");
    for (l, live) in [(bottom, [(0.0, 0.0), (59.1504, 0.0)]), (slant, [(59.1504, 0.0), (53.7576, 10.9354)]), (up.0, [(29.5752, 0.0), (29.5752, 12.0508)]), (to_slant.0, [(42.4693, 10.6949), (53.8762, 10.6949)])] {
        for (q, at) in ends(l).into_iter().zip(live) {
            assert!((q - mm(at.0, at.1)).length() < 1e-6, "{:?}, live {live:?}", ends(l).map(|q| q * 1e3));
        }
    }
}

/// A loop of lines through `points` (mm), the first on the Origin if it's there, offset 5 mm with side `first` picked first
/// (`out`: outwards), then the distance set to `to`: how far each side and its copy moved along the side's normal, mm.
fn offset_loop_moves(points: &[(f64, f64)], first: usize, out: bool, to: f64) -> Vec<(f64, f64)> {
    let mm = |x: f64, y: f64| v(x * 1e-3, y * 1e-3);
    let n = points.len();
    let mut sk = Sketch::new();
    let o = sk.add_entity(Geometry::Point { pos: v(0.0, 0.0) }, false, true).unwrap();
    let p: Vec<EntityId> = points.iter().map(|(x, y)| sk.add_point(mm(*x, *y))).collect();
    let lines: Vec<EntityId> = (0..n).map(|i| sk.add_line_between(p[i], p[(i + 1) % n]).unwrap()).collect();
    if points[0] == (0.0, 0.0) {
        sk.add_constraint(ConstraintKind::Coincident { a: p[0], b: o }).unwrap();
    }
    for (i, l) in lines.iter().enumerate() {
        let (a, b) = (points[i], points[(i + 1) % n]);
        if a.1 == b.1 {
            sk.add_constraint(ConstraintKind::Horizontal { a: *l, b: None }).unwrap();
        } else if a.0 == b.0 {
            sk.add_constraint(ConstraintKind::Vertical { a: *l, b: None }).unwrap();
        }
    }
    let area: f64 = (0..n).map(|i| points[i].0 * points[(i + 1) % n].1 - points[(i + 1) % n].0 * points[i].1).sum();
    let picks: Vec<EntityId> = (0..n).map(|i| lines[(first + i) % n]).collect();
    let r = sk.offset(&picks, if out == (area > 0.0) { -0.005 } else { 0.005 }).unwrap();
    assert!(sk.solve().is_solved());
    let pairs: Vec<(EntityId, EntityId)> = lines
        .iter()
        .map(|l| {
            let copy = r.constraints_added.iter().find_map(|c| match sk.constraint(*c)?.kind {
                ConstraintKind::OffsetPair { source, copy, .. } if source == *l => Some(copy),
                ConstraintKind::Distance { a, b, .. } if a == *l => Some(b),
                _ => None,
            });
            (*l, copy.expect("its copy"))
        })
        .collect();
    let ends = |sk: &Sketch, l: EntityId| {
        let (a, b) = sk.endpoints(l).unwrap();
        (sk.point(a).unwrap(), sk.point(b).unwrap())
    };
    let before: Vec<_> = pairs.iter().map(|(s, c)| (ends(&sk, *s), ends(&sk, *c))).collect();
    let dist = r.constraints_added.iter().copied().find(|c| matches!(sk.constraint(*c).unwrap().kind, ConstraintKind::Distance { .. })).unwrap();
    sk.set_dimension_value(dist, to * 1e-3).unwrap();
    sk.scale_for_edit(dist);
    assert!(sk.solve_with(&sk.dimension_edit_options(dist)).is_solved());
    pairs
        .iter()
        .zip(before)
        .map(|((s, c), (s0, c0))| {
            let moved = |(a0, b0): (DVec2, DVec2), l: EntityId| {
                let (a, b) = ends(&sk, l);
                let across = (b0 - a0).normalize().perp();
                assert!(((a - a0).dot(across) - (b - b0).dot(across)).abs() < 1e-9, "it turned");
                (a - a0).dot(across).abs() * 1e3
            };
            (moved(s0, *s), moved(c0, *c))
        })
        .collect()
}

/// Live2 OFFLOOP (12-21, 12-22): an offset loop's distance set anew, which of each side and its copy moves. A free level
/// rectangle, bottom, right, top, left: o the original, c the copy, the whole change.
#[test]
fn a_free_rectangles_offset_moves_as_live2_offloop() {
    let ccw = [(10.189, 10.051), (50.116, 10.051), (50.116, 30.152), (10.189, 30.152)];
    // (Clockwise: left, top, right, bottom.)
    let cw = [(10.189, 10.051), (10.189, 30.152), (50.116, 30.152), (50.116, 10.051)];
    let in_ccw = |m: Vec<(f64, f64)>| vec![m[3], m[2], m[1], m[0]];
    for (first, out, to, want) in [
        (0, true, 3.0, "ocoo"),
        (1, true, 3.0, "oooo"),
        (2, true, 3.0, "ocoo"),
        (3, true, 3.0, "ocoo"),
        (0, true, -3.0, "ocoo"),
        (0, false, 3.0, "cocc"),
        (1, false, 3.0, "coco"),
        (2, false, 3.0, "cocc"),
        (3, false, 3.0, "ccco"),
    ] {
        let by = 5.0 - to;
        for (turn, moves) in [("ccw", offset_loop_moves(&ccw, first, out, to)), ("cw", in_ccw(offset_loop_moves(&cw, 3 - first, out, to)))] {
            let got: String = moves.iter().map(|(s, c)| if (s - by).abs() < 1e-6 && *c < 1e-6 { 'o' } else if (c - by).abs() < 1e-6 && *s < 1e-6 { 'c' } else { '?' }).collect();
            assert_eq!(got, want, "first {first}, out {out}, {to}, {turn}: {moves:?}");
        }
    }
}

/// Live2 OFFLOOP a, d, f, e: the bottom left corner on the Origin, the bottom picked first; (original, copy) in mm.
#[test]
fn an_offset_loop_on_the_origin_moves_as_live2_offloop() {
    let level = [(0.0, 0.0), (40.203, 0.0), (40.203, 20.239), (0.0, 20.239)];
    let slanted = [(0.0, 0.0), (50.116, 0.0), (40.203, 20.239), (0.0, 20.239)];
    let clockwise = [(0.0, 0.0), (0.0, 20.239), (40.203, 20.239), (50.116, 0.0)];
    for (name, points, first, out, to, want) in [
        ("a", level, 0, true, 3.0, [(0.0, 2.0), (0.0, 2.0), (2.0, 0.0), (0.0, 2.0)]),
        ("d", slanted, 0, true, 3.0, [(0.0, 2.0), (0.88, 1.12), (2.0, 0.0), (0.0, 2.0)]),
        ("f", slanted, 0, true, 8.0, [(0.0, 3.0), (1.319, 1.68), (3.0, 0.0), (0.0, 3.0)]),
        ("e", clockwise, 3, false, 3.0, [(0.0, 2.0), (2.0, 0.0), (2.0, 0.0), (0.0, 2.0)]),
    ] {
        let got = offset_loop_moves(&points, first, out, to);
        let near = got.iter().zip(&want).all(|(g, w)| (g.0 - w.0).abs() < 2e-3 && (g.1 - w.1).abs() < 2e-3);
        assert!(near, "{name}: {got:?}, live {want:?}");
    }
}

/// Live2 hm1226-chadrag s280 (lines level and plumb: each far end slides square to its line), hm1225-rare-edit s115 (free
/// lines: the far ends stay): a chamfer's line pressed at its middle and dragged puts the corner under the pointer.
#[test]
fn a_dragged_chamfers_corner_goes_under_the_pointer() {
    for (tied, from, corner, to, press, at, ends) in [
        (true, v(0.0, 20.24), v(40.2, 20.24), v(40.2, 60.17), v(37.5, 22.5), v(41.86, 18.59), [v(0.0, 18.59), v(41.86, 60.17)]),
        (false, v(-149.8, 20.24), v(-109.87, 20.24), v(-109.87, 60.17), v(-112.5, 22.5), v(-116.75, 18.04), [v(-149.8, 20.24), v(-109.87, 60.17)]),
    ] {
        let mut sk = Sketch::new();
        let [a, b, c] = [from, corner, to].map(|p| sk.add_point(p));
        let (l1, l2) = (sk.add_line_between(a, b).unwrap(), sk.add_line_between(b, c).unwrap());
        if tied {
            sk.add_constraint(ConstraintKind::Horizontal { a: l1, b: None }).unwrap();
            sk.add_constraint(ConstraintKind::Vertical { a: l2, b: None }).unwrap();
        }
        let r = sk.chamfer_corner(b, 5.0, 5.0).unwrap();
        assert!(sk.solve().is_solved());
        let line = r.created.iter().copied().find(|e| sk.kind(*e) == Some(EntityKind::Line) && !sk.entity(*e).unwrap().construction).unwrap();
        let sharp = sk.entities().map(|e| e.id).find(|e| sk.kind(*e) == Some(EntityKind::Point) && sk.users_of_point(*e).is_empty() && *e != ORIGIN).unwrap();
        let handle = DragHandle::Entity { id: line, grab: press };
        sk.begin_drag(&[(handle, press)]);
        assert!(sk.drag(&[(handle, at)]).is_solved());
        assert!((sk.point(sharp).unwrap() - at).length() < 1e-6, "tied {tied}: corner {:?}", sk.point(sharp));
        for (l, want) in [l1, l2].into_iter().zip(ends) {
            let c = sk.curve(l).unwrap();
            let near = [c.start_point(), c.end_point()].into_iter().map(|p| (p - want).length()).fold(f64::MAX, f64::min);
            assert!(near < 1e-6, "tied {tied}: {:?} to {:?}, live's far end {want:?}", c.start_point(), c.end_point());
        }
        let c = sk.curve(line).unwrap();
        for end in [c.start_point(), c.end_point()] {
            assert!(((end - at).length() - 5.0).abs() < 1e-6, "tied {tied}: the 5 stays");
        }
    }
}

/// Live2 hm1226-chafree s238 (free lines) and -chadrag s367 (level and plumb), two takes each: a chamfer pulled in by its end
/// on the level line. Free, both far ends stay; tied, the level line slides square to itself, the plumb one keeps its far end's height.
#[test]
fn a_chamfer_pulled_by_its_end_keeps_the_lines_far_ends() {
    let (from, corner, to) = (v(-99.9575, 29.3264), v(-60.0296, 29.3264), v(-60.0296, 69.5297));
    let at = v(-68.5659, 34.283);
    for (tied, sharp_at, other_end, far) in [
        (false, v(-63.6271, 35.0628), v(-63.108, 40.0358), [from, to]),
        (true, v(-63.5659, 34.283), v(-63.5659, 39.283), [v(-99.9575, 34.283), v(-63.5659, 69.5297)]),
    ] {
        let mut sk = Sketch::new();
        let [a, b, c] = [from, corner, to].map(|p| sk.add_point(p));
        let (l1, l2) = (sk.add_line_between(a, b).unwrap(), sk.add_line_between(b, c).unwrap());
        if tied {
            sk.add_constraint(ConstraintKind::Horizontal { a: l1, b: None }).unwrap();
            sk.add_constraint(ConstraintKind::Vertical { a: l2, b: None }).unwrap();
        }
        sk.chamfer_corner(b, 5.0, 5.0).unwrap();
        assert!(sk.solve().is_solved());
        let (s, e) = sk.endpoints(l1).unwrap();
        let end = if s == a { e } else { s };
        let (s, e) = sk.endpoints(l2).unwrap();
        let end2 = if s == c { e } else { s };
        let press = sk.point(end).unwrap();
        sk.begin_drag(&[(DragHandle::Point(end), press)]);
        for i in 1..=5 {
            assert!(sk.drag(&[(DragHandle::Point(end), press + (at - press) * (i as f64 / 5.0))]).is_solved());
        }
        for (p, want) in [(end, at), (b, sharp_at), (end2, other_end), (a, far[0]), (c, far[1])] {
            let q = sk.point(p).unwrap();
            assert!((q - want).length() < 1e-3, "tied {tied}: {q:?}, live {want:?}");
        }
    }
}

/// Live2 hm1226-chadrag s425, s454, two takes each: a fillet's arc between two free lines, level and plumb, does as the
/// chamfer: its corner goes under the pointer, the radius stays, each far end slides square to its line.
#[test]
fn a_dragged_fillets_corner_goes_under_the_pointer() {
    for (from, corner, to, press, at) in [
        (v(0.0, -80.27), v(41.03, -80.27), v(41.03, -40.07), v(39.435, -78.835), v(35.52, -74.49)),
        (v(-100.78, -77.24), v(-60.58, -77.24), v(-60.58, -37.31), v(-62.264, -75.936), v(-58.1, -79.99)),
    ] {
        let mut sk = Sketch::new();
        let [a, b, c] = [from, corner, to].map(|p| sk.add_point(p));
        let (l1, l2) = (sk.add_line_between(a, b).unwrap(), sk.add_line_between(b, c).unwrap());
        sk.add_constraint(ConstraintKind::Horizontal { a: l1, b: None }).unwrap();
        sk.add_constraint(ConstraintKind::Vertical { a: l2, b: None }).unwrap();
        sk.fillet_corner(b, 5.0).unwrap();
        assert!(sk.solve().is_solved());
        let arc = sk.entities().find(|e| e.kind() == EntityKind::Arc).unwrap().id;
        // In steps, as the pointer goes: held, each step takes the arc from where the last one left it.
        let mut grab = press;
        sk.begin_drag(&[(DragHandle::Entity { id: arc, grab }, press)]);
        for i in 1..=6 {
            let p = press + (at - press) * (i as f64 / 6.0);
            assert!(sk.drag(&[(DragHandle::Entity { id: arc, grab }, p)]).is_solved());
            grab = p;
        }
        let near = |p: DVec2, want: DVec2| (p - want).length() < 1e-6;
        assert!(near(sk.point(b).unwrap(), at), "corner {:?}, live {at:?}", sk.point(b));
        let Some(Curve2::Arc { center, radius, .. }) = sk.curve(arc) else { panic!("an arc") };
        let inside = at + v(-5.0, 5.0);
        assert!((radius - 5.0).abs() < 1e-6 && near(center, inside), "centre {center:?}, live {inside:?}, radius {radius}");
        assert!(near(sk.point(a).unwrap(), v(from.x, at.y)) && near(sk.point(c).unwrap(), v(at.x, to.y)), "far ends {:?} {:?}", sk.point(a), sk.point(c));
    }
}

/// Live2 hm1226-tie-perpfree and -perpon, two takes each, 32 pulls alike: a line pulled by an end keeps its direction, its
/// other end at the foot on that; the later line, tied to it by Perpendicular alone, stays, and so does a third line that one
/// starts on.
#[test]
fn a_line_pulled_by_an_end_leaves_its_perpendicular_partner() {
    let level = [v(5.23, 3.17), v(30.01, 3.17)];
    // (The third line, then the foot on it and the upright partner's far end.)
    for (third, foot, far) in [([v(12.12, 9.22), v(32.22, 17.21)], 17.06, 23.27), ([v(-1.93, -2.89), v(-21.75, 5.09)], -6.86, 11.15), ([v(40.22, -2.9), v(60.03, 5.12)], 45.14, 11.15)] {
        for on_third in [false, true] {
            for (end, at) in [(0, v(8.26, 7.02)), (0, v(8.26, -5.92)), (1, v(33.04, 7.02)), (1, v(33.04, -5.92))] {
                let [p, q] = third;
                let start = p + (q - p) * ((foot - p.x) / (q.x - p.x));
                let mut sk = Sketch::new();
                let l = sk.add_line(level[0], level[1]);
                let o = sk.add_line(p, q);
                let t = sk.add_line(start, v(foot, far));
                if on_third {
                    sk.add_constraint(ConstraintKind::Coincident { a: sk.endpoints(t).unwrap().0, b: o }).unwrap();
                }
                sk.add_constraint(ConstraintKind::Perpendicular { a: l, b: t }).unwrap();
                assert!(sk.solve().is_solved());
                let ends = sk.endpoints(l).unwrap();
                let (pulled, other) = if end == 0 { ends } else { (ends.1, ends.0) };
                sk.begin_drag(&[(DragHandle::Point(pulled), level[end])]);
                for i in 1..=5 {
                    assert!(sk.drag(&[(DragHandle::Point(pulled), level[end] + (at - level[end]) * (i as f64 / 5.0))]).is_solved());
                }
                let near = |p: DVec2, want: DVec2| (p - want).length() < 1e-5;
                let case = format!("third line {on_third}, foot {foot}, end {end} to {at:?}");
                assert!(near(sk.point(pulled).unwrap(), at) && near(sk.point(other).unwrap(), v(level[1 - end].x, at.y)), "{case}: {:?} {:?}", sk.point(pulled), sk.point(other));
                for (id, want) in [(o, [p, q]), (t, [start, v(foot, far)])] {
                    let c = sk.curve(id).unwrap();
                    assert!(near(c.start_point(), want[0]) && near(c.end_point(), want[1]), "{case}: {:?} {:?}, live stays at {want:?}", c.start_point(), c.end_point());
                }
            }
        }
    }
}

/// Live sc183-chamfer-drag s39: on a rectangle the corner goes as far as the pointer does, not under it.
#[test]
fn a_dragged_chamfer_on_a_rectangle_goes_as_far_as_the_pointer() {
    let mut sk = Sketch::new();
    let [o, b, c, d] = [v(0.0, 0.0), v(60.03, 0.0), v(60.03, 40.07), v(0.0, 40.07)].map(|p| sk.add_point(p));
    sk.add_constraint(ConstraintKind::Fix { entity: o }).unwrap();
    let [bottom, right, top, left] = [(o, b), (b, c), (c, d), (d, o)].map(|(p, q)| sk.add_line_between(p, q).unwrap());
    for l in [bottom, top] {
        sk.add_constraint(ConstraintKind::Horizontal { a: l, b: None }).unwrap();
    }
    for l in [right, left] {
        sk.add_constraint(ConstraintKind::Vertical { a: l, b: None }).unwrap();
    }
    let r = sk.chamfer_corner(c, 5.0, 5.0).unwrap();
    assert!(sk.solve().is_solved());
    let line = r.created.iter().copied().find(|e| sk.kind(*e) == Some(EntityKind::Line) && !sk.entity(*e).unwrap().construction).unwrap();
    let sharp = sk.entities().map(|e| e.id).find(|e| sk.kind(*e) == Some(EntityKind::Point) && sk.users_of_point(*e).is_empty() && *e != ORIGIN).unwrap();
    let (press, at) = (v(57.53, 37.57), v(50.09, 30.13));
    let handle = DragHandle::Entity { id: line, grab: press };
    sk.begin_drag(&[(handle, press)]);
    assert!(sk.drag(&[(handle, at)]).is_solved());
    let corner = sk.point(sharp).unwrap();
    assert!((corner - v(52.59, 32.63)).length() < 0.02, "the corner at {corner:?}");
}
