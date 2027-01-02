use noshape_sketch::*;
use std::f64::consts::PI;

fn v(x: f64, y: f64) -> DVec2 {
    DVec2::new(x, y)
}

/// Rectangle from 4 shared corner points + H/V constraints.
fn rect(sk: &mut Sketch, w: f64, h: f64) -> ([EntityId; 4], [EntityId; 4]) {
    let p = [sk.add_point(v(0.0, 0.0)), sk.add_point(v(w, 0.1)), sk.add_point(v(w + 0.2, h)), sk.add_point(v(-0.1, h - 0.1))];
    let l = [
        sk.add_line_between(p[0], p[1]).unwrap(),
        sk.add_line_between(p[1], p[2]).unwrap(),
        sk.add_line_between(p[2], p[3]).unwrap(),
        sk.add_line_between(p[3], p[0]).unwrap(),
    ];
    sk.add_constraint(ConstraintKind::Horizontal { a: l[0], b: None }).unwrap();
    sk.add_constraint(ConstraintKind::Horizontal { a: l[2], b: None }).unwrap();
    sk.add_constraint(ConstraintKind::Vertical { a: l[1], b: None }).unwrap();
    sk.add_constraint(ConstraintKind::Vertical { a: l[3], b: None }).unwrap();
    (p, l)
}

#[test]
fn rectangle_dof() {
    let mut sk = Sketch::new();
    let (p, l) = rect(&mut sk, 2.0, 1.0);
    let r = sk.solve();
    assert!(r.is_solved(), "{r:?}");
    assert_eq!(r.dof, Some(4));
    sk.add_constraint(ConstraintKind::Fix { entity: p[0] }).unwrap();
    let r = sk.solve();
    assert_eq!(r.dof, Some(2));
    let w = sk.add_constraint(ConstraintKind::Length { curve: l[0], value: 3.0 }).unwrap();
    sk.add_constraint(ConstraintKind::Distance { a: l[0], b: l[2], value: 1.5, mode: DistanceMode::Center }).unwrap();
    let r = sk.solve();
    assert!(r.is_solved(), "{r:?}");
    assert_eq!(r.dof, Some(0));
    for id in l.iter().chain(p.iter()) {
        assert_eq!(r.state(*id), Some(ConstraintState::FullyConstrained), "{id}");
    }
    let a = sk.point(p[0]).unwrap();
    let c = sk.point(p[2]).unwrap();
    assert!(((c - a) - v(3.0, 1.5)).length() < 1e-9, "{a} {c}");
    // remove the width: DOF 1, the right edge moves; the bottom and top lines stay where they are (only their right
    // ends slide along them: live colours a line by the line itself, behaviours "sketch snapping and hover")
    sk.remove_constraint(w).unwrap();
    let r = sk.solve();
    assert_eq!(r.dof, Some(1));
    assert_eq!(r.state(l[3]), Some(ConstraintState::FullyConstrained));
    assert_eq!(r.state(l[1]), Some(ConstraintState::UnderConstrained));
    assert_eq!(r.state(l[0]), Some(ConstraintState::FullyConstrained));
    assert_eq!(r.state(l[2]), Some(ConstraintState::FullyConstrained));
    assert_eq!(r.state(p[1]), Some(ConstraintState::UnderConstrained));
    assert_eq!(r.state(p[3]), Some(ConstraintState::FullyConstrained));
}

#[test]
fn conflicting_dimensions_are_named() {
    let mut sk = Sketch::new();
    let (p, l) = rect(&mut sk, 2.0, 1.0);
    sk.add_constraint(ConstraintKind::Fix { entity: p[0] }).unwrap();
    sk.add_constraint(ConstraintKind::Length { curve: l[0], value: 3.0 }).unwrap();
    sk.add_constraint(ConstraintKind::Length { curve: l[1], value: 1.0 }).unwrap();
    let bad = sk.add_constraint(ConstraintKind::Distance { a: p[0], b: p[2], value: 5.0, mode: DistanceMode::Center }).unwrap();
    let r = sk.solve();
    let conf = r.conflicting().to_vec();
    assert!(!conf.is_empty(), "{r:?}");
    assert!(conf.contains(&bad), "{conf:?}");
    assert!(matches!(r.status, SolveStatus::Overconstrained { .. }));
    assert_eq!(r.state(p[0]), Some(ConstraintState::OverConstrained));
    // rest of the sketch still solved
    let a = sk.point(p[0]).unwrap();
    let c = sk.point(p[2]).unwrap();
    assert!(((c - a).abs() - v(3.0, 1.0)).length() < 1e-8, "{a} {c}");
}

#[test]
fn redundant_consistent_is_solved() {
    let mut sk = Sketch::new();
    let (_, l) = rect(&mut sk, 2.0, 1.0);
    let red = sk.add_constraint(ConstraintKind::Parallel { a: l[0], b: l[2] }).unwrap();
    let r = sk.solve();
    assert!(r.is_solved(), "{r:?}");
    assert!(r.redundant.contains(&red), "{:?}", r.redundant);
    assert_eq!(r.dof, Some(4));
}

#[test]
fn drag_keeps_rectangle() {
    let mut sk = Sketch::new();
    let (p, l) = rect(&mut sk, 2.0, 1.0);
    sk.add_constraint(ConstraintKind::Fix { entity: p[0] }).unwrap();
    sk.solve();
    let r = sk.drag(&[(DragHandle::Point(p[2]), v(4.0, 3.0))]);
    assert!(r.is_solved(), "{r:?}");
    let c = sk.point(p[2]).unwrap();
    assert!((c - v(4.0, 3.0)).length() < 1e-6, "{c}");
    for (i, li) in l.iter().enumerate() {
        let (a, b) = sk.endpoints(*li).unwrap();
        let d = sk.point(b).unwrap() - sk.point(a).unwrap();
        if i % 2 == 0 {
            assert!(d.y.abs() < 1e-9);
        } else {
            assert!(d.x.abs() < 1e-9);
        }
    }
    assert!(sk.point(p[0]).unwrap().length() < 1e-12);
    // fully constrained point does not move
    let r = sk.drag(&[(DragHandle::Point(p[0]), v(1.0, 1.0))]);
    assert!(r.is_solved());
    assert!(sk.point(p[0]).unwrap().length() < 1e-9);
}

#[test]
fn each_constraint_converges() {
    // lines
    let check = |sk: &mut Sketch| {
        let r = sk.solve();
        assert!(r.is_solved(), "{r:?}");
        assert!(r.max_residual < 1e-9);
    };
    let mut sk = Sketch::new();
    let a = sk.add_line(v(0.0, 0.0), v(1.0, 0.2));
    let b = sk.add_line(v(0.0, 1.0), v(1.0, 1.5));
    sk.add_constraint(ConstraintKind::Parallel { a, b }).unwrap();
    check(&mut sk);
    let mut sk = Sketch::new();
    let a = sk.add_line(v(0.0, 0.0), v(1.0, 0.2));
    let b = sk.add_line(v(0.0, 1.0), v(1.0, 1.5));
    sk.add_constraint(ConstraintKind::Perpendicular { a, b }).unwrap();
    sk.add_constraint(ConstraintKind::Equal { a, b }).unwrap();
    let cl = sk.add_line(v(3.0, 0.0), v(4.0, 1.0));
    sk.add_constraint(ConstraintKind::Collinear { a, b: cl }).unwrap();
    check(&mut sk);
    let la = sk.endpoints(a).unwrap();
    let lb = sk.endpoints(b).unwrap();
    let da = sk.point(la.1).unwrap() - sk.point(la.0).unwrap();
    let db = sk.point(lb.1).unwrap() - sk.point(lb.0).unwrap();
    assert!(da.dot(db).abs() < 1e-9);
    assert!((da.length() - db.length()).abs() < 1e-9);

    // angle
    let mut sk = Sketch::new();
    let a = sk.add_line(v(0.0, 0.0), v(1.0, 0.0));
    let b = sk.add_line(v(0.0, 0.0), v(1.0, 1.2));
    let c = sk.add_constraint(ConstraintKind::Angle { a, b, value: 30f64.to_radians() }).unwrap();
    check(&mut sk);
    assert!((sk.measure(c).unwrap() - 30f64.to_radians()).abs() < 1e-9);

    // tangent line-circle, circle-circle, point on circle, midpoint, symmetric
    let mut sk = Sketch::new();
    let l = sk.add_line(v(-2.0, 1.2), v(2.0, 1.1));
    let c1 = sk.add_circle(v(0.0, 0.0), 1.0);
    let c2 = sk.add_circle(v(2.5, 0.3), 1.0);
    let a1 = sk.add_arc(v(0.0, -3.0), v(1.0, -3.0), v(0.0, -2.0));
    sk.add_constraint(ConstraintKind::Tangent { a: l, b: c1 }).unwrap();
    sk.add_constraint(ConstraintKind::Tangent { a: c1, b: c2 }).unwrap();
    sk.add_constraint(ConstraintKind::Tangent { a: a1, b: c1 }).unwrap();
    sk.add_constraint(ConstraintKind::Equal { a: a1, b: c2 }).unwrap();
    let p = sk.add_point(v(0.3, 0.3));
    sk.add_constraint(ConstraintKind::Midpoint { point: p, curve: l }).unwrap();
    let q = sk.add_point(v(5.0, 5.0));
    sk.add_constraint(ConstraintKind::Coincident { a: q, b: c2 }).unwrap();
    let axis = sk.add_line(v(0.0, -5.0), v(0.0, 5.0));
    let s1 = sk.add_point(v(-1.0, 3.0));
    let s2 = sk.add_point(v(1.2, 3.1));
    sk.add_constraint(ConstraintKind::Symmetric { a: s1, b: s2, axis }).unwrap();
    let r1 = sk.add_constraint(ConstraintKind::Radius { curve: c1, value: 0.8 }).unwrap();
    let ang = sk.add_constraint(ConstraintKind::ArcAngle { arc: a1, value: 120f64.to_radians() }).unwrap();
    check(&mut sk);
    assert!((sk.measure(r1).unwrap() - 0.8).abs() < 1e-9);
    assert!((sk.measure(ang).unwrap() - 120f64.to_radians()).abs() < 1e-9);
    let cc1 = sk.curve(c1).unwrap();
    let cl = sk.curve(l).unwrap();
    if let (Curve2::Circle { center, radius }, Curve2::Line { a, b }) = (cc1, cl) {
        let d = (b - a).perp_dot(center - a).abs() / (b - a).length();
        assert!((d - radius).abs() < 1e-9);
    } else {
        panic!()
    }

    // dimensions: horizontal / vertical distance, diameter, point-line distance
    let mut sk = Sketch::new();
    let p1 = sk.add_point(v(0.0, 0.0));
    let p2 = sk.add_point(v(1.0, 1.0));
    sk.add_constraint(ConstraintKind::HorizontalDistance { a: p1, b: p2, value: 2.5 }).unwrap();
    sk.add_constraint(ConstraintKind::VerticalDistance { a: p1, b: p2, value: 0.5 }).unwrap();
    let c = sk.add_circle(v(3.0, 3.0), 1.0);
    sk.add_constraint(ConstraintKind::Diameter { curve: c, value: 3.0 }).unwrap();
    let l = sk.add_line(v(-1.0, -1.0), v(5.0, -1.2));
    sk.add_constraint(ConstraintKind::Distance { a: p1, b: l, value: 0.7, mode: DistanceMode::Center }).unwrap();
    sk.add_constraint(ConstraintKind::Distance { a: c, b: l, value: 0.25, mode: DistanceMode::Minimum }).unwrap();
    sk.add_constraint(ConstraintKind::Distance { a: p2, b: c, value: 0.4, mode: DistanceMode::Minimum }).unwrap();
    check(&mut sk);
    let d = sk.point(p2).unwrap() - sk.point(p1).unwrap();
    assert!((d - v(2.5, 0.5)).length() < 1e-9);
    let _ = PI;
}

#[test]
fn ellipse_spline_conic_constraints() {
    let mut sk = Sketch::new();
    let e = sk.add_ellipse(v(0.0, 0.0), v(2.0, 0.2), 1.0);
    sk.add_constraint(ConstraintKind::Horizontal { a: e, b: None }).unwrap();
    let l = sk.add_line(v(-3.0, 1.3), v(3.0, 1.5));
    sk.add_constraint(ConstraintKind::Tangent { a: l, b: e }).unwrap();
    let p = sk.add_point(v(2.5, 0.5));
    sk.add_constraint(ConstraintKind::Coincident { a: p, b: e }).unwrap();
    sk.add_constraint(ConstraintKind::EllipseRadius { ellipse: e, major: true, value: 2.5 }).unwrap();
    let r = sk.solve();
    assert!(r.is_solved(), "{r:?}");

    let mut sk = Sketch::new();
    let s = sk.add_bspline(&[v(0.0, 0.0), v(1.0, 1.0), v(2.0, -1.0), v(3.0, 0.0)], 3).unwrap();
    let q = sk.add_point(v(1.5, 0.5));
    sk.add_constraint(ConstraintKind::Coincident { a: q, b: s }).unwrap();
    let (s0, _) = sk.endpoints(s).unwrap();
    let l = sk.add_line(v(-2.0, 0.5), v(0.0, 0.1));
    let (_, le) = sk.endpoints(l).unwrap();
    sk.add_constraint(ConstraintKind::Coincident { a: le, b: s0 }).unwrap();
    sk.add_constraint(ConstraintKind::Tangent { a: l, b: s }).unwrap();
    let arc = sk.add_arc(v(3.0, 1.0), v(3.1, 0.1), v(4.0, 1.0));
    let (_, s_end) = sk.endpoints(s).unwrap();
    let (a_s, _) = sk.endpoints(arc).unwrap();
    sk.add_constraint(ConstraintKind::Coincident { a: a_s, b: s_end }).unwrap();
    sk.add_constraint(ConstraintKind::Curvature { a: s, b: arc }).unwrap();
    let r = sk.solve();
    assert!(r.is_solved(), "{r:?}");
    let sc = sk.curve(s).unwrap();
    let qp = sk.point(q).unwrap();
    assert!(sc.distance(qp) < 1e-8);
    // G2: spline end curvature equals arc curvature
    let (_, t1) = sc.domain();
    let ks = sc.curvature(t1);
    let ac = sk.curve(arc).unwrap();
    let ka = ac.curvature(ac.domain().0);
    assert!((ks - ka).abs() < 1e-6, "{ks} {ka}");

    let mut sk = Sketch::new();
    let k = sk.add_conic(v(0.0, 0.0), v(1.0, 1.0), v(2.0, 0.0), 0.4).unwrap();
    let q = sk.add_point(v(1.0, 0.8));
    sk.add_constraint(ConstraintKind::Coincident { a: q, b: k }).unwrap();
    sk.add_constraint(ConstraintKind::Fix { entity: k }).unwrap();
    let r = sk.solve();
    assert!(r.is_solved(), "{r:?}");
    assert_eq!(r.dof, Some(1));

    let mut sk = Sketch::new();
    let f = sk.add_fit_spline(&[v(0.0, 0.0), v(1.0, 1.0), v(2.0, 0.5), v(3.0, 1.5)]).unwrap();
    let q = sk.add_point(v(1.5, 1.2));
    sk.add_constraint(ConstraintKind::Coincident { a: q, b: f }).unwrap();
    let l = sk.add_line(v(-1.0, -0.8), v(0.0, 0.0));
    let (_, le) = sk.endpoints(l).unwrap();
    let (f0, _) = sk.endpoints(f).unwrap();
    sk.add_constraint(ConstraintKind::Coincident { a: le, b: f0 }).unwrap();
    sk.add_constraint(ConstraintKind::Tangent { a: l, b: f }).unwrap();
    let r = sk.solve();
    assert!(r.is_solved(), "{r:?}");
    assert!(sk.curve(f).unwrap().distance(sk.point(q).unwrap()) < 1e-7);
}

#[test]
fn driven_dimension_is_measured() {
    let mut sk = Sketch::new();
    let l = sk.add_line(v(0.0, 0.0), v(3.0, 4.0));
    let d = sk.add_reference(ConstraintKind::Length { curve: l, value: 0.0 }).unwrap();
    assert!((sk.constraint(d).unwrap().value().unwrap() - 5.0).abs() < 1e-12);
    let r = sk.solve();
    assert!(r.is_solved());
    assert_eq!(r.dof, Some(4));
}

#[test]
fn serde_roundtrip() {
    let mut sk = Sketch::new();
    let (p, _) = rect(&mut sk, 2.0, 1.0);
    sk.add_constraint(ConstraintKind::Fix { entity: p[0] }).unwrap();
    let s = serde_json::to_string(&sk).unwrap();
    let mut back: Sketch = serde_json::from_str(&s).unwrap();
    let r = back.solve();
    assert!(r.is_solved());
    assert_eq!(r.dof, Some(2));
}

/// The DOF analysis stays current while only solving or dragging moves the
/// geometry (a regeneration per drag frame reuses it); any edit drops it.
#[test]
fn analysis_stays_current_through_drags_only() {
    let mut sk = Sketch::new();
    let a = sk.add_point(DVec2::ZERO);
    let b = sk.add_point(DVec2::new(1.0, 0.5));
    let l = sk.add_line_between(a, b).unwrap();
    sk.add_constraint(ConstraintKind::Horizontal { a: l, b: None }).unwrap();
    assert!(!sk.analysis_current());
    let full = sk.solve();
    assert!(sk.analysis_current());
    sk.drag(&[(DragHandle::Point(b), DVec2::new(2.0, 0.3))]);
    assert!(sk.analysis_current());
    let reused = sk.solve_with(&SolveOptions { analyze: false, ..Default::default() });
    assert_eq!(reused.dof, full.dof);
    assert_eq!(reused.entity_states, full.entity_states);
    sk.add_constraint(ConstraintKind::Length { curve: l, value: 1.0 }).unwrap();
    assert!(!sk.analysis_current());
}

/// qa SKETCH-DRAG-BIG: a sketch without a current DOF analysis (a loaded
/// document's) gets one before a drag without moving, and the drag keeps it
/// current, so a solve without `analyze` (a drag step's regeneration)
/// reports it instead of redoing it.
#[test]
fn refreshed_analysis_survives_a_drag_without_moving_the_sketch() {
    let mut sk = Sketch::new();
    let r = sk.corner_rectangle(v(0.0, 0.0), v(0.04, 0.02));
    sk.solve();
    let mut sk: Sketch = serde_json::from_str(&serde_json::to_string(&sk).unwrap()).unwrap();
    assert!(!sk.analysis_current(), "a loaded sketch has no analysis");
    let before: Vec<_> = r.points.iter().map(|p| sk.point(*p).unwrap()).collect();
    sk.refresh_analysis();
    assert!(sk.analysis_current());
    assert!(r.points.iter().zip(&before).all(|(p, b)| sk.point(*p).unwrap() == *b), "nothing moved");
    sk.drag(&[(DragHandle::Point(r.points[2]), v(0.05, 0.03))]);
    assert!(sk.analysis_current(), "a drag keeps the analysis");
    let rep = sk.solve_with(&SolveOptions { analyze: false, ..Default::default() });
    assert_eq!(rep.dof, Some(4), "{rep:?}");
}

/// Conflicting constraints in one part of a sketch don't stop drags in the
/// rest: a line with two different lengths (its component never solves)
/// stays as it is, while a separate circle and a free point drag (both used
/// to stay put).
#[test]
fn drags_work_beside_conflicting_constraints() {
    let mut sk = Sketch::new();
    let l = sk.add_line(DVec2::new(0.0, 0.0), DVec2::new(1.0, 0.0));
    sk.add_constraint(ConstraintKind::Length { curve: l, value: 1.0 }).unwrap();
    sk.add_constraint_ext(ConstraintKind::Length { curve: l, value: 2.0 }, true).unwrap();
    let c = sk.add_circle(DVec2::new(5.0, 5.0), 1.0);
    let p = sk.add_point(DVec2::new(-3.0, 2.0));
    sk.solve();
    let line_before = sk.endpoints(l).unwrap();
    let Some(Curve2::Circle { center, .. }) = sk.curve(c) else { panic!() };
    let Some(Geometry::Circle { center: cid, .. }) = sk.entity(c).map(|e| e.geometry.clone()) else { panic!() };
    let r = sk.drag(&[(DragHandle::Point(cid), center + DVec2::new(0.5, 0.25))]);
    // It moved; the sketch as a whole still doesn't solve (never Solved with a residual).
    assert!(r.drag_solved && !r.is_solved(), "{r:?}");
    let Some(Curve2::Circle { center: moved, .. }) = sk.curve(c) else { panic!() };
    assert!((moved - center - DVec2::new(0.5, 0.25)).length() < 1e-9, "the circle moved by {:?}", moved - center);
    sk.drag(&[(DragHandle::Point(p), DVec2::new(-2.0, 2.5))]);
    assert!((sk.point(p).unwrap() - DVec2::new(-2.0, 2.5)).length() < 1e-12);
    assert_eq!(sk.endpoints(l).unwrap(), line_before, "the conflicting line keeps its state");
}

/// CONFLICT-COLLAPSE-ON-DRAG: a line with conflicting Horizontal +
/// Vertical keeps its state (and the sketch its error) while another line
/// is dragged, and doesn't move when dragged itself (live).
#[test]
fn a_conflicting_line_does_not_collapse_on_drag() {
    let mut sk = Sketch::new();
    let l = sk.add_line(DVec2::new(0.045, 0.07), DVec2::new(0.065, 0.07));
    sk.add_constraint(ConstraintKind::Horizontal { a: l, b: None }).unwrap();
    sk.add_constraint_ext(ConstraintKind::Vertical { a: l, b: None }, true).unwrap();
    let r = sk.solve();
    assert!(!r.is_solved(), "{r:?}");
    let ends = |sk: &Sketch| match sk.curve(l) {
        Some(Curve2::Line { a, b }) => (a, b),
        _ => panic!(),
    };
    let before = ends(&sk);
    let free = sk.add_line(DVec2::new(0.0, 0.0), DVec2::new(0.02, 0.01));
    sk.solve();
    let Some(Geometry::Line { end, .. }) = sk.entity(free).map(|e| e.geometry.clone()) else { panic!() };
    let r = sk.drag(&[(DragHandle::Point(end), DVec2::new(0.025, 0.015))]);
    assert!(r.drag_solved && !r.is_solved(), "{r:?}");
    assert!((sk.point(end).unwrap() - DVec2::new(0.025, 0.015)).length() < 1e-12);
    assert_eq!(ends(&sk), before, "the conflicting line keeps its state");
    let r = sk.solve();
    assert!(!r.is_solved(), "the sketch still reads unsolved: {r:?}");
    assert_eq!(ends(&sk), before);
    let Some(Geometry::Line { start, .. }) = sk.entity(l).map(|e| e.geometry.clone()) else { panic!() };
    let r = sk.drag(&[(DragHandle::Point(start), DVec2::new(0.05, 0.08))]);
    assert!(!r.is_solved(), "{r:?}");
    let (a, b) = ends(&sk);
    assert!((b - a).length() > 1e-6, "dragging the line itself doesn't collapse it: {a:?} {b:?}");
}

/// Curvature and its rate of change along the arc length at a curve's end,
/// both taken away from that end (finite differences of the curvature).
fn end_flow(c: &Curve2, at_end: bool) -> (f64, f64) {
    let (a, b) = c.domain();
    let h = (b - a) * 1e-5;
    let (t0, t1, s) = if at_end { (b, b - h, -1.0) } else { (a, a + h, 1.0) };
    let ds = (c.point(t1) - c.point(t0)).length();
    let (k0, k1) = (c.curvature(t0) * s, c.curvature(t1) * s);
    (k0, (k1 - k0) / ds)
}

/// Live 1716: Flow between a spline and a line it starts on makes the
/// spline leave the line flat (tangent, no curvature, no change of
/// curvature); with an arc at its end the spline's curvature matches the
/// arc's and stops changing; a conic flattens onto a line.
#[test]
fn flow_makes_a_g3_joint() {
    // (a) fit spline + line, joined at the spline's start.
    let mut sk = Sketch::new();
    let l = sk.add_line(v(-30.0, 0.0), v(0.0, 0.0));
    let s = sk.add_fit_spline(&[v(0.0, 0.0), v(20.0, 10.0), v(40.0, 0.0)]).unwrap();
    let ((_, le), (s0, _)) = (sk.endpoints(l).unwrap(), sk.endpoints(s).unwrap());
    sk.add_constraint(ConstraintKind::Coincident { a: le, b: s0 }).unwrap();
    sk.add_constraint(ConstraintKind::Flow { a: s, b: l }).unwrap();
    let r = sk.solve();
    assert!(r.is_solved(), "{r:?}");
    let (sc, lc) = (sk.curve(s).unwrap(), sk.curve(l).unwrap());
    let (k, dk) = end_flow(&sc, false);
    assert!(k.abs() < 1e-5 && dk.abs() < 1e-4, "spline start: k {k}, dk/ds {dk}");
    assert!(sc.tangent(sc.domain().0).normalize().perp_dot(lc.tangent(0.0).normalize()).abs() < 1e-6);

    // (b) cubic B-spline ending on an arc.
    let mut sk = Sketch::new();
    let s = sk.add_bspline(&[v(0.0, 0.0), v(1.0, 1.0), v(2.0, -1.0), v(3.0, 0.0)], 3).unwrap();
    let arc = sk.add_arc(v(3.0, 1.0), v(3.1, 0.1), v(4.0, 1.0));
    let ((_, se), (a0, _)) = (sk.endpoints(s).unwrap(), sk.endpoints(arc).unwrap());
    sk.add_constraint(ConstraintKind::Coincident { a: se, b: a0 }).unwrap();
    sk.add_constraint(ConstraintKind::Flow { a: s, b: arc }).unwrap();
    let r = sk.solve();
    assert!(r.is_solved(), "{r:?}");
    let (sc, ac) = (sk.curve(s).unwrap(), sk.curve(arc).unwrap());
    let (k, dk) = end_flow(&sc, true);
    let (ka, _) = end_flow(&ac, false);
    assert!((k + ka).abs() < 1e-6, "G2: spline {k}, arc {ka}");
    assert!(dk.abs() < 1e-4, "G3: dk/ds {dk}");

    // (b2) live 1716 (b) at its scale: a drawn spline (with handles) from a
    // line's end to the end of a 3 point arc of radius 10 above it; a
    // curvature residual in 1/mm didn't move it (G16).
    let mut sk = Sketch::new();
    let l = sk.add_line(v(-30.0, 0.0), v(0.0, 0.0));
    let s = sk.add_fit_spline_with_handles(&[v(0.0, 0.0), v(20.0, 10.0), v(40.0, 0.0)]).unwrap();
    let arc = sk.add_arc(v(50.0, 0.0), v(60.0, 0.0), v(40.0, 0.0));
    let ((_, le), (s0, se), (_, ae)) = (sk.endpoints(l).unwrap(), sk.endpoints(s).unwrap(), sk.endpoints(arc).unwrap());
    sk.add_constraint(ConstraintKind::Coincident { a: le, b: s0 }).unwrap();
    sk.add_constraint(ConstraintKind::Coincident { a: se, b: ae }).unwrap();
    sk.add_constraint(ConstraintKind::Flow { a: s, b: arc }).unwrap();
    let r = sk.solve();
    assert!(r.is_solved(), "{r:?}");
    let (k, dk) = end_flow(&sk.curve(s).unwrap(), true);
    let (ka, _) = end_flow(&sk.curve(arc).unwrap(), true);
    assert!((k + ka).abs() < 1e-6 && dk.abs() < 1e-5, "G2: spline {k}, arc {ka}; G3 {dk}");

    // (c) two fit splines.
    let mut sk = Sketch::new();
    let s = sk.add_fit_spline(&[v(0.0, 0.0), v(20.0, 10.0), v(40.0, 0.0)]).unwrap();
    let t = sk.add_fit_spline(&[v(40.0, 0.0), v(55.0, -10.0), v(70.0, 0.0)]).unwrap();
    let ((_, se), (t0, _)) = (sk.endpoints(s).unwrap(), sk.endpoints(t).unwrap());
    sk.add_constraint(ConstraintKind::Coincident { a: se, b: t0 }).unwrap();
    sk.add_constraint(ConstraintKind::Flow { a: s, b: t }).unwrap();
    let r = sk.solve();
    assert!(r.is_solved(), "{r:?}");
    let ((ka, dka), (kb, dkb)) = (end_flow(&sk.curve(s).unwrap(), true), end_flow(&sk.curve(t).unwrap(), false));
    assert!((ka + kb).abs() < 1e-5 && (dka - dkb).abs() < 1e-4, "G2 {ka} {kb}, G3 {dka} {dkb}");

    // (d) conic + line.
    let mut sk = Sketch::new();
    let l = sk.add_line(v(-30.0, -30.0), v(0.0, -30.0));
    let c = sk.add_conic(v(0.0, -30.0), v(15.0, -22.0), v(30.0, -30.0), 0.5).unwrap();
    let ((_, le), (c0, _)) = (sk.endpoints(l).unwrap(), sk.endpoints(c).unwrap());
    sk.add_constraint(ConstraintKind::Coincident { a: le, b: c0 }).unwrap();
    sk.add_constraint(ConstraintKind::Flow { a: c, b: l }).unwrap();
    let r = sk.solve();
    assert!(r.is_solved(), "{r:?}");
    let (k, dk) = end_flow(&sk.curve(c).unwrap(), false);
    assert!(k.abs() < 1e-5 && dk.abs() < 1e-4, "conic start: k {k}, dk/ds {dk}");
}


/// G16: Curvature between a sketch-sized B-spline and an arc solves at
/// 40 mm as at 4 mm (a residual in 1/mm stalled the solver).
#[test]
fn curvature_to_an_arc_solves_at_sketch_size() {
    for scale in [0.1, 1.0, 10.0] {
        let q = |x: f64, y: f64| v(x * scale, y * scale);
        let mut sk = Sketch::new();
        let s = sk.add_bspline(&[q(0.0, 0.0), q(10.0, 8.0), q(20.0, -4.0), q(30.0, 6.0), q(40.0, 0.0)], 3).unwrap();
        let arc = sk.add_arc(q(50.0, 0.0), q(40.0, 0.0), q(60.0, 0.0));
        let ((_, se), (a0, _)) = (sk.endpoints(s).unwrap(), sk.endpoints(arc).unwrap());
        sk.add_constraint(ConstraintKind::Coincident { a: se, b: a0 }).unwrap();
        sk.add_constraint(ConstraintKind::Curvature { a: s, b: arc }).unwrap();
        let r = sk.solve();
        assert!(r.is_solved(), "scale {scale}: {r:?}");
    }
}

/// qa SKETCH-CONSTRUCTIVE-RECURSION (P0): a closed spline lists its first
/// point twice; the constructive solve's shared-point split took that for a
/// point shared by two curves and called itself on the copy without end
/// (a stack overflow opening the document). It solves now.
#[test]
fn a_closed_spline_beside_a_new_dimension_solves() {
    let mut sk = Sketch::new();
    sk.add_closed_fit_spline(&[v(0.0, 0.0), v(10.0, 0.0), v(10.0, 10.0), v(0.0, 10.0), v(0.0, 0.0)]).unwrap();
    let l = sk.add_line(v(20.0, 0.0), v(30.0, 0.0));
    sk.add_constraint(ConstraintKind::Length { curve: l, value: 12.0 }).unwrap();
    let r = sk.solve_with(&SolveOptions { constructive: true, ..Default::default() });
    assert!(r.is_solved(), "{r:?}");
    let (a, b) = sk.endpoints(l).unwrap();
    assert!(((sk.point(b).unwrap() - sk.point(a).unwrap()).length() - 12.0).abs() < 1e-9);
}

/// Thousands of curves in one chain, joined by shared points and by
/// Coincidents, with a dimension that doesn't hold yet: the constructive
/// solve neither overflows nor stalls (such components keep the old solve).
#[test]
fn a_chain_of_thousands_of_curves_solves() {
    const N: usize = 4000;
    // Shared point entities (a polyline as the tools draw it).
    let mut sk = Sketch::new();
    let pts: Vec<_> = (0..=N).map(|i| sk.add_point(v(i as f64, (i % 2) as f64))).collect();
    let lines: Vec<_> = (0..N).map(|i| sk.add_entity(Geometry::Line { start: pts[i], end: pts[i + 1] }, false, false).unwrap()).collect();
    sk.add_constraint(ConstraintKind::Length { curve: lines[0], value: 3.0 }).unwrap();
    assert!(sk.solve_with(&SolveOptions { constructive: true, analyze: false, ..Default::default() }).is_solved());
    // Separate points joined by Coincidents, closed round.
    let mut sk = Sketch::new();
    let lines: Vec<_> = (0..N).map(|i| {
        let a = DVec2::from_angle(i as f64 / N as f64 * std::f64::consts::TAU) * 500.0;
        let b = DVec2::from_angle((i + 1) as f64 / N as f64 * std::f64::consts::TAU) * 500.0;
        sk.add_line(a, b)
    }).collect();
    for i in 0..N {
        let (_, e) = sk.endpoints(lines[i]).unwrap();
        let (s, _) = sk.endpoints(lines[(i + 1) % N]).unwrap();
        sk.add_constraint(ConstraintKind::Coincident { a: e, b: s }).unwrap();
    }
    sk.add_constraint(ConstraintKind::Length { curve: lines[0], value: 1.0 }).unwrap();
    assert!(sk.solve_with(&SolveOptions { constructive: true, analyze: false, ..Default::default() }).is_solved());
}

/// Live sp466-handle-shorten s33: a spline from the Origin, its start handle's tip dragged onto the Origin too (a
/// third COINCIDENT, the arm of no length): solved (the regeneration then calls it degenerate), not overconstrained.
#[test]
fn a_spline_handle_tip_held_on_the_origin_beside_its_start_solves() {
    let mut sk = Sketch::new();
    let origin = sk.add_point(v(0.0, 0.0));
    sk.set_external(origin, true).unwrap();
    let s = sk.add_fit_spline_with_handles(&[v(0.0, 0.0), v(0.03009, 0.02006), v(0.06018, 0.0)]).unwrap();
    sk.add_handle_arms(s);
    let Some(Geometry::FitSpline { points, handles: Some((h0, _)) }) = sk.entity(s).map(|e| e.geometry.clone()) else { panic!("handles") };
    sk.add_constraint(ConstraintKind::Coincident { a: points[0], b: origin }).unwrap();
    sk.add_constraint(ConstraintKind::Horizontal { a: points[2], b: Some(origin) }).unwrap();
    assert!(sk.solve().is_solved());
    sk.set_point(h0, v(0.0005, 0.0005)).unwrap();
    sk.add_constraint(ConstraintKind::Coincident { a: h0, b: origin }).unwrap();
    let r = sk.solve_with(&SolveOptions { constructive: true, ..Default::default() });
    assert!(r.is_solved(), "{r:?}");
    assert!(sk.point(h0).unwrap().length() < 1e-9, "the tip on the Origin");
}

/// Live2 hm1221-userflow4 s267: an arc of a set radius from a plumb line at x 0 to an upright tangent to it, its free end
/// level with its centre. To first order the upright can't move; raising that end moves it all the same, and live draws it
/// under-defined to the end of the take. With that end held level with the centre it's fully defined.
#[test]
fn an_upright_held_only_to_first_order_is_under_defined() {
    let mut sk = Sketch::new();
    let r = 0.0120508;
    let origin = sk.add_point(v(0.0, 0.0));
    sk.add_constraint(ConstraintKind::Fix { entity: origin }).unwrap();
    let left = sk.add_line(v(0.0, 0.0), v(0.0, 0.04));
    let upright = sk.add_line(v(2.0 * r, 0.014), v(2.0 * r, 0.04));
    let arc = sk.add_arc(v(r, 0.04), v(2.0 * r, 0.04), v(0.0, 0.04));
    let ends = |sk: &Sketch, e| sk.entity(e).unwrap().point_refs();
    let (l, u, a) = (ends(&sk, left), ends(&sk, upright), ends(&sk, arc));
    for (a, b) in [(l[0], origin), (l[1], a[2]), (u[1], a[1])] {
        sk.add_constraint(ConstraintKind::Coincident { a, b }).unwrap();
    }
    for a in [left, upright] {
        sk.add_constraint(ConstraintKind::Vertical { a, b: None }).unwrap();
    }
    sk.add_constraint(ConstraintKind::Tangent { a: arc, b: upright }).unwrap();
    sk.add_constraint(ConstraintKind::Radius { curve: arc, value: r }).unwrap();
    let s = sk.solve();
    assert!(s.is_solved(), "{s:?}");
    assert_eq!(s.state(left), Some(ConstraintState::FullyConstrained));
    assert_eq!(s.state(upright), Some(ConstraintState::UnderConstrained));
    sk.add_constraint(ConstraintKind::Horizontal { a: a[0], b: Some(a[2]) }).unwrap();
    assert_eq!(sk.solve().state(upright), Some(ConstraintState::FullyConstrained));
}

/// Live2 hm1223-feel-flangeP s178: a dimension moves a circular pattern's seed; the pattern's centre, held by nothing, stays
/// on the Origin and the copies turn about it.
#[test]
fn a_dimension_edit_leaves_a_circular_patterns_centre() {
    let mut sk = Sketch::new();
    let origin = sk.add_point(v(0.0, 0.0));
    sk.add_constraint(ConstraintKind::Fix { entity: origin }).unwrap();
    let hole = sk.add_circle(v(0.0, 50.0), 5.8);
    let c = sk.entity(hole).unwrap().point_refs()[0];
    sk.add_constraint(ConstraintKind::Vertical { a: origin, b: Some(c) }).unwrap();
    let far = sk.add_constraint(ConstraintKind::Distance { a: origin, b: c, value: 50.0, mode: DistanceMode::Center }).unwrap();
    let copies = sk.circular_pattern_linked_groups(&[hole], v(0.0, 0.0), 3, std::f64::consts::TAU).unwrap();
    assert!(sk.solve().is_solved());
    sk.set_dimension_value(far, 51.0).unwrap();
    let opts = sk.dimension_edit_options(far);
    assert!(sk.solve_with(&opts).is_solved());
    for (k, g) in copies.iter().enumerate() {
        let hole = g.iter().find(|e| sk.kind(**e) == Some(EntityKind::Circle)).unwrap();
        let at = sk.point(sk.entity(*hole).unwrap().point_refs()[0]).unwrap();
        let want = DVec2::from_angle(std::f64::consts::TAU * (k + 1) as f64 / 3.0).rotate(v(0.0, 51.0));
        assert!(at.distance(want) < 1e-6, "copy {k}: {at:?}, not {want:?}");
    }
}

/// Live2 hm1223-distpar (t1 = t2): two lines with nothing between them but a 14.87 mm distance, either one's end dragged:
/// the other turns with it, the distance kept, the first line's free end stays and the rest moves square to the lines.
#[test]
fn a_line_a_distance_from_another_turns_with_it() {
    let at = [v(0.2754, 0.1377), v(40.2033, 0.1377), v(5.2319, 15.0074), v(35.2467, 15.0074)];
    for (k, want) in [
        (1, [v(0.2754, 0.1377), v(40.2033, 8.1233), v(4.9847, 16.2437), v(33.8451, 22.0158)]),
        (3, [v(0.2754, 0.1377), v(39.116, 6.6364), v(5.0633, 16.0152), v(35.2467, 21.0654)]),
        (0, [v(-3.8551, -5.9203), v(40.2033, 0.1377), v(5.862, 10.4254), v(35.3198, 14.4758)]),
    ] {
        let mut sk = Sketch::new();
        let (la, lb) = (sk.add_line(at[0], at[1]), sk.add_line(at[2], at[3]));
        sk.add_constraint(ConstraintKind::Distance { a: la, b: lb, value: 14.8697, mode: DistanceMode::Minimum }).unwrap();
        assert!(sk.solve().is_solved());
        let ((s, e), (o, q)) = (sk.endpoints(la).unwrap(), sk.endpoints(lb).unwrap());
        let ends = [s, e, o, q];
        sk.begin_drag(&[(DragHandle::Point(ends[k]), at[k])]);
        sk.drag(&[(DragHandle::Point(ends[k]), want[k])]);
        for (p, w) in ends.iter().zip(want) {
            assert!(sk.point(*p).unwrap().distance(w) < 1e-3, "end {k} dragged: {:?}, live {w:?}", sk.point(*p));
        }
    }
}

/// Live2 hm1224-lineorder-g (t1 = t2): of the other three ends the one farthest from the dragged end stays, on whichever
/// line it is.
#[test]
fn of_two_lines_a_distance_apart_the_end_farthest_from_the_dragged_one_stays() {
    let at = [v(0.2754, 0.1377), v(30.0148, 0.1377), v(-1.3768, 15.0074), v(31.6670, 15.0074)];
    for (k, want) in [
        (3, [v(0.2754, 0.1377), v(29.0312, 5.4561), v(-1.3673, 14.9558), v(31.6670, 21.0654)]),
        (2, [v(1.3403, 5.6638), v(30.0148, 0.1377), v(0.0, 21.0654), v(31.6587, 14.9642)]),
        (1, [v(0.2690, 0.1690), v(30.0148, 6.1957), v(-1.3768, 15.0074), v(30.3640, 21.4383)]),
        (0, [v(0.0, 6.1957), v(30.0216, 0.1714), v(-0.0978, 21.3815), v(31.6670, 15.0074)]),
    ] {
        let mut sk = Sketch::new();
        let (la, lb) = (sk.add_line(at[0], at[1]), sk.add_line(at[2], at[3]));
        sk.add_constraint(ConstraintKind::Distance { a: la, b: lb, value: 14.8697, mode: DistanceMode::Minimum }).unwrap();
        assert!(sk.solve().is_solved());
        let ((s, e), (o, q)) = (sk.endpoints(la).unwrap(), sk.endpoints(lb).unwrap());
        let ends = [s, e, o, q];
        sk.begin_drag(&[(DragHandle::Point(ends[k]), at[k])]);
        sk.drag(&[(DragHandle::Point(ends[k]), want[k])]);
        for (p, w) in ends.iter().zip(want) {
            assert!(sk.point(*p).unwrap().distance(w) < 1e-3, "end {k} dragged: {:?}, live {w:?}", sk.point(*p));
        }
    }
}

/// Live2 hm1225-levelpull, live sk546-drag-horizontal-points s45: an end tied level (or plumb) to a pulled point slides
/// along its own line, past the far end too, and the far end stays; the point pulled is a line's end or stands alone.
#[test]
fn an_end_tied_level_to_a_pulled_point_slides_along_its_own_line() {
    let (tied, far) = (v(25.884, 8.123), v(38.361, 11.576));
    for (upright, lone, y, x) in [(false, false, 10.051, 32.850), (false, false, 14.181, 47.775), (false, true, 10.051, 32.850), (true, false, 10.051, 32.850)] {
        let turned = |p: DVec2| if upright { v(p.y, p.x) } else { p };
        let mut sk = Sketch::new();
        let p = if lone {
            sk.add_point(turned(v(15.110, 8.123)))
        } else {
            let l = sk.add_line(turned(v(5.155, 5.066)), turned(v(15.110, 8.123)));
            sk.endpoints(l).unwrap().1
        };
        let line = sk.add_line(turned(tied), turned(far));
        let (q, f) = sk.endpoints(line).unwrap();
        sk.add_constraint(if upright { ConstraintKind::Vertical { a: p, b: Some(q) } } else { ConstraintKind::Horizontal { a: p, b: Some(q) } }).unwrap();
        assert!(sk.solve().is_solved());
        let to = turned(v(15.110, y));
        sk.begin_drag(&[(DragHandle::Point(p), sk.point(p).unwrap())]);
        sk.drag(&[(DragHandle::Point(p), to)]);
        for (id, want) in [(p, to), (q, turned(v(x, y))), (f, turned(far))] {
            assert!(sk.point(id).unwrap().distance(want) < 2e-3, "upright {upright}, lone {lone}: {:?}, live {want:?}", sk.point(id));
        }
    }
}

/// A D shape, its left side held by nothing but its 10 mm from the upright axis (hm1218-arcs s236): that distance keeps
/// the side parallel with the axis too, a drag of a corner doesn't take it off x 10.
#[test]
fn a_distance_between_two_lines_keeps_them_parallel() {
    let mut sk = Sketch::new();
    let origin = sk.add_point(v(0.0, 0.0));
    sk.add_constraint(ConstraintKind::Fix { entity: origin }).unwrap();
    let axis = sk.add_line(v(0.0, -10.0), v(0.0, 50.0));
    let p = [v(10.0, 0.0), v(30.0, 0.0), v(30.0, 20.0), v(10.0, 20.0)].map(|q| sk.add_point(q));
    let [bottom, top, left] = [(0, 1), (2, 3), (3, 0)].map(|(a, b)| sk.add_line_between(p[a], p[b]).unwrap());
    let arc = sk.add_arc(v(30.0, 10.0), v(30.0, 0.0), v(30.0, 20.0));
    let a = sk.entity(arc).unwrap().point_refs();
    use ConstraintKind::*;
    for k in [
        Vertical { a: axis, b: None },
        Coincident { a: origin, b: axis },
        Horizontal { a: bottom, b: None },
        Horizontal { a: origin, b: Some(p[0]) },
        Horizontal { a: top, b: None },
        Coincident { a: a[1], b: p[1] },
        Coincident { a: a[2], b: p[2] },
        Tangent { a: arc, b: bottom },
        Radius { curve: arc, value: 10.0 },
        Distance { a: axis, b: left, value: 10.0, mode: DistanceMode::Minimum },
        Distance { a: p[0], b: p[1], value: 20.0, mode: DistanceMode::Minimum },
    ] {
        sk.add_constraint(k).unwrap();
    }
    let s = sk.solve();
    assert!(s.is_solved(), "{s:?}");
    assert_eq!(s.state(left), Some(ConstraintState::FullyConstrained));
    for (corner, to) in [(0, v(14.0, 0.0)), (3, v(14.0, 20.0)), (1, v(34.0, 0.0))] {
        sk.begin_drag(&[(DragHandle::Point(p[corner]), sk.point(p[corner]).unwrap())]);
        sk.drag(&[(DragHandle::Point(p[corner]), to)]);
        let x = p.map(|e| sk.point(e).unwrap().x);
        assert!((x[0] - 10.0).abs() < 1e-6 && (x[3] - 10.0).abs() < 1e-6 && (x[1] - 30.0).abs() < 1e-6, "corner {corner}: {x:?}");
    }
}

/// A distance from a line's end to another line isn't one between the lines: neither line's direction is tied to the other's.
#[test]
fn a_distance_from_a_lines_end_to_a_line_ties_no_directions() {
    let mut sk = Sketch::new();
    let base = sk.add_line(v(0.0, 0.0), v(50.0, 0.0));
    sk.add_constraint(ConstraintKind::Fix { entity: base }).unwrap();
    let (p, q) = (sk.add_point(v(10.0, 20.0)), sk.add_point(v(40.0, 20.0)));
    let line = sk.add_line_between(p, q).unwrap();
    sk.add_constraint(ConstraintKind::Distance { a: p, b: base, value: 20.0, mode: DistanceMode::Minimum }).unwrap();
    let s = sk.solve();
    // (Three for the line, two for the fixed one's ends, free along it.)
    assert_eq!((s.dof, s.state(line)), (Some(5), Some(ConstraintState::UnderConstrained)));
    sk.begin_drag(&[(DragHandle::Point(q), v(40.0, 20.0))]);
    sk.drag(&[(DragHandle::Point(q), v(38.0, 34.0))]);
    let (p, q) = (sk.point(p).unwrap(), sk.point(q).unwrap());
    assert!((q - v(38.0, 34.0)).length() < 1e-6 && (p.y - 20.0).abs() < 1e-6, "{p:?} {q:?}");
}

/// Live (public cf-parameter-pattern, Sketch 1 solved again by its Parameter pattern): a rectangle with both its sizes and
/// both its signed distances from the Origin given new values at once keeps its sides' order, whatever they are.
#[test]
fn a_rectangle_given_four_new_values_at_once_does_not_turn_over() {
    let mm = 1e-3;
    let mut wrong = Vec::new();
    for (height, width, x, y) in [(15.0, 25.0, 35.0, -10.0), (20.0, 30.0, 40.0, 20.0), (25.0, 35.0, 75.0, -15.0), (25.0, 35.0, 15.0, 10.0), (10.0, 20.0, 75.0, -15.0)] {
        let mut sk = Sketch::new();
        let (p, q) = (sk.add_point(v(15.0, 20.0) * mm), sk.add_point(v(35.0, 20.0) * mm));
        let top = sk.add_line_between(p, q).unwrap();
        let (r, s) = (sk.add_point(v(15.0, 10.0) * mm), sk.add_point(v(35.0, 10.0) * mm));
        let bottom = sk.add_line_between(r, s).unwrap();
        let left = sk.add_line_between(p, r).unwrap();
        let right = sk.add_line_between(q, s).unwrap();
        let origin = sk.add_entity(Geometry::Point { pos: v(0.0, 0.0) }, false, true).unwrap();
        let o = sk.add_point(v(0.0, 0.0));
        let mut add = |kind| sk.add_constraint(kind).unwrap();
        add(ConstraintKind::Horizontal { a: top, b: None });
        add(ConstraintKind::Horizontal { a: bottom, b: None });
        add(ConstraintKind::Coincident { a: o, b: origin });
        add(ConstraintKind::Fix { entity: o });
        add(ConstraintKind::Perpendicular { a: bottom, b: left });
        add(ConstraintKind::Parallel { a: top, b: bottom });
        add(ConstraintKind::Parallel { a: left, b: right });
        add(ConstraintKind::Horizontal { a: bottom, b: None });
        let sizes = [
            add(ConstraintKind::Length { curve: left, value: 10.0 * mm }),
            add(ConstraintKind::Length { curve: bottom, value: 20.0 * mm }),
            add(ConstraintKind::Distance { a: o, b: left, value: 15.0 * mm, mode: DistanceMode::Center }),
            add(ConstraintKind::Distance { a: o, b: bottom, value: 10.0 * mm, mode: DistanceMode::Center }),
        ];
        assert!(sk.solve().is_solved());
        for (id, to) in sizes.iter().zip([height, width, x, y]) {
            sk.set_dimension_value(*id, to * mm).unwrap();
        }
        assert!(sk.slot_widths_options(&sizes).is_none(), "two distances from the Origin are no slot's half widths");
        let report = sk.solve_with(&SolveOptions { analyze: false, constructive: true, ..Default::default() });
        let at = [p, q, r, s].map(|p| sk.point(p).unwrap() / mm);
        let want = [v(x, y + height), v(x + width, y + height), v(x, y), v(x + width, y)];
        if !report.is_solved() || at.iter().zip(want).any(|(a, b)| a.distance(b) > 1e-4) {
            wrong.push(format!("{height} {width} {x} {y}: {at:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The same with two distances from one line, not the Origin: a rectangle's left and right sides measured from it.
#[test]
fn a_rectangle_with_two_distances_from_one_line_does_not_turn_over() {
    let mm = 1e-3;
    let mut wrong = Vec::new();
    for (left_at, right_at, y, height) in [(40.0, 70.0, 20.0, 20.0), (75.0, 110.0, -15.0, 25.0), (35.0, 60.0, -10.0, 15.0), (3.0, 4.0, 10.0, 10.0), (20.0, 30.0, 1.0, 50.0)] {
        let mut sk = Sketch::new();
        let [p, q, r, s] = [(15.0, 20.0), (35.0, 20.0), (15.0, 10.0), (35.0, 10.0)].map(|(x, y)| sk.add_point(v(x, y) * mm));
        let [top, bottom, left, right] = [(p, q), (r, s), (p, r), (q, s)].map(|(a, b)| sk.add_line_between(a, b).unwrap());
        let axis = sk.add_line(v(0.0, -50.0) * mm, v(0.0, 50.0) * mm);
        let origin = sk.add_entity(Geometry::Point { pos: v(0.0, 0.0) }, false, true).unwrap();
        let mut add = |kind| sk.add_constraint(kind).unwrap();
        add(ConstraintKind::Fix { entity: axis });
        add(ConstraintKind::Horizontal { a: top, b: None });
        add(ConstraintKind::Horizontal { a: bottom, b: None });
        let sizes = [
            add(ConstraintKind::Distance { a: axis, b: left, value: 15.0 * mm, mode: DistanceMode::Center }),
            add(ConstraintKind::Distance { a: axis, b: right, value: 35.0 * mm, mode: DistanceMode::Center }),
            add(ConstraintKind::Distance { a: origin, b: bottom, value: 10.0 * mm, mode: DistanceMode::Center }),
            add(ConstraintKind::Length { curve: left, value: 10.0 * mm }),
        ];
        assert!(sk.solve().is_solved());
        for (id, to) in sizes.iter().zip([left_at, right_at, y, height]) {
            sk.set_dimension_value(*id, to * mm).unwrap();
        }
        assert!(sk.slot_widths_options(&sizes).is_none(), "two distances from a line are no slot's half widths");
        let report = sk.solve_with(&SolveOptions { analyze: false, constructive: true, ..Default::default() });
        let at = [p, q, r, s].map(|p| sk.point(p).unwrap() / mm);
        let want = [v(left_at, y + height), v(right_at, y + height), v(left_at, y), v(right_at, y)];
        if !report.is_solved() || at.iter().zip(want).any(|(a, b)| a.distance(b) > 1e-4) {
            wrong.push(format!("{left_at} {right_at} {y} {height}: {at:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A rectangle about its construction diagonal's middle, both sizes changed at once, any number of times over: always the
/// same way up (its shared corners were taken in no fixed order, and half of the runs turned it over).
#[test]
fn a_centred_rectangle_resized_both_ways_comes_out_the_same_every_time() {
    let mm = 1e-3;
    let mut seen: Vec<([DVec2; 4], usize)> = Vec::new();
    for _ in 0..40 {
        let mut sk = Sketch::new();
        let origin = sk.add_entity(Geometry::Point { pos: v(0.0, 0.0) }, false, true).unwrap();
        let p = [(-40.0, -25.0), (40.0, -25.0), (40.0, 25.0), (-40.0, 25.0)].map(|(x, y)| sk.add_point(v(x, y) * mm));
        let [bottom, right, top, left, across] = [(0, 1), (1, 2), (2, 3), (3, 0), (0, 2)].map(|(a, b)| sk.add_line_between(p[a], p[b]).unwrap());
        sk.set_construction(across, true).unwrap();
        let mut add = |kind| sk.add_constraint(kind).unwrap();
        add(ConstraintKind::Perpendicular { a: top, b: left });
        add(ConstraintKind::Parallel { a: bottom, b: top });
        add(ConstraintKind::Parallel { a: left, b: right });
        add(ConstraintKind::Horizontal { a: top, b: None });
        add(ConstraintKind::Midpoint { point: origin, curve: across });
        let width = add(ConstraintKind::Length { curve: top, value: 80.0 * mm });
        let height = add(ConstraintKind::Length { curve: right, value: 50.0 * mm });
        assert!(sk.solve().is_solved());
        sk.set_dimension_value(width, 200.0 * mm).unwrap();
        sk.set_dimension_value(height, 87.5 * mm).unwrap();
        assert!(sk.solve_with(&SolveOptions { analyze: false, constructive: true, ..Default::default() }).is_solved());
        let at = p.map(|p| (sk.point(p).unwrap() / mm * 1e4).round() / 1e4);
        match seen.iter_mut().find(|(s, _)| *s == at) {
            Some((_, n)) => *n += 1,
            None => seen.push((at, 1)),
        }
    }
    assert_eq!(seen, [([v(-100.0, -43.75), v(100.0, -43.75), v(100.0, 43.75), v(-100.0, 43.75)], 40)]);
}

/// Live2 hm1229-dim-behindpp: 60 typed on a level 40 mm line, 45 mm between its right end and another line. The
/// line grows at its free end, drawn either way, and the other line stays.
#[test]
fn a_line_grows_at_the_end_nothing_is_dimensioned_from() {
    let mm = 1e-3;
    for (from, to) in [(-59.862, -19.862), (-19.862, -59.862)] {
        let mut sk = Sketch::new();
        let [a, b, c, d] = [(from, 40.138), (to, 40.138), (20.332, 60.373), (45.435, 80.511)].map(|(x, y)| sk.add_point(v(x, y) * mm));
        let first = sk.add_line_between(a, b).unwrap();
        sk.add_line_between(c, d).unwrap();
        let near = if from > to { a } else { b };
        let far = if from > to { b } else { a };
        sk.add_constraint(ConstraintKind::Horizontal { a: first, b: None }).unwrap();
        let size = sk.add_constraint(ConstraintKind::Length { curve: first, value: 40.0 * mm }).unwrap();
        let gap = (sk.point(c).unwrap() - sk.point(near).unwrap()).length();
        sk.add_constraint(ConstraintKind::Distance { a: near, b: c, value: gap, mode: DistanceMode::Center }).unwrap();
        assert!(sk.solve().is_solved());
        for (value, left) in [(60.0, -79.862), (40.0, -59.862)] {
            sk.set_dimension_value(size, value * mm).unwrap();
            assert!(sk.solve_with(&SolveOptions { analyze: false, constructive: true, ..Default::default() }).is_solved());
            for (p, x, y) in [(far, left, 40.138), (near, -19.862, 40.138), (c, 20.332, 60.373), (d, 45.435, 80.511)] {
                let q = sk.point(p).unwrap() / mm;
                assert!((q - v(x, y)).length() < 1e-6, "{value} mm, drawn from {from}: {q:?} for ({x}, {y})");
            }
        }
    }
}

/// One distance of a sized rectangle changed, past its own height or to the other side of the Origin: the rectangle moves
/// there as it is, as in live (live2 hm1230-sk-dimsignvar, -dimsigntyped; its left side turned round, and the whole with it).
#[test]
fn a_rectangle_moved_past_its_own_height_does_not_turn_over() {
    let mm = 1e-3;
    let mut wrong = Vec::new();
    for (upward, shared) in [(false, true), (true, true), (false, false), (true, false)] {
        for (x, y) in [-40.0, -10.0, 1.0, 5.0, 7.0, 10.0, 15.0, 20.0, 40.0].map(|y| (35.0, y)).into_iter().chain([-60.0, -20.0, -1.0, 5.0, 20.0, 80.0].map(|x| (x, -10.0))) {
            let mut sk = Sketch::new();
            let [p, q, r, s] = [(35.0, 5.0), (60.0, 5.0), (35.0, -10.0), (60.0, -10.0)].map(|(x, y)| sk.add_point(v(x, y) * mm));
            let sides = if upward { [(p, q), (r, s), (r, p), (s, q)] } else { [(p, q), (r, s), (p, r), (q, s)] };
            // (Its corners one point each, or two joined ones as the rectangle tool draws them.)
            let mut joints = Vec::new();
            let [top, bottom, left, right] = [0, 1, 2, 3].map(|i| {
                let (a, b) = sides[i];
                if shared || i < 2 {
                    return sk.add_line_between(a, b).unwrap();
                }
                let own = [a, b].map(|c| {
                    let own = sk.add_point(sk.point(c).unwrap());
                    joints.push((own, c));
                    own
                });
                sk.add_line_between(own[0], own[1]).unwrap()
            });
            let origin = sk.add_entity(Geometry::Point { pos: v(0.0, 0.0) }, false, true).unwrap();
            let mut add = |kind| sk.add_constraint(kind).unwrap();
            for (a, b) in joints {
                add(ConstraintKind::Coincident { a, b });
            }
            add(ConstraintKind::Horizontal { a: top, b: None });
            add(ConstraintKind::Horizontal { a: bottom, b: None });
            add(ConstraintKind::Fix { entity: origin });
            add(ConstraintKind::Perpendicular { a: bottom, b: left });
            add(ConstraintKind::Parallel { a: top, b: bottom });
            add(ConstraintKind::Parallel { a: left, b: right });
            add(ConstraintKind::Length { curve: left, value: 15.0 * mm });
            add(ConstraintKind::Length { curve: bottom, value: 25.0 * mm });
            let across = add(ConstraintKind::Distance { a: origin, b: left, value: 35.0 * mm, mode: DistanceMode::Center });
            // (Placed below the origin: a distance counts downward.)
            let up = add(ConstraintKind::Distance { a: origin, b: bottom, value: 10.0 * mm, mode: DistanceMode::Center });
            assert!(sk.solve().is_solved());
            // (Live, hm1230-sk-dimsignvar: on from there to -3 and back up to 10 with a variable, no side remembered.)
            for (x, y) in [(x, y), (35.0, -3.0), (35.0, 10.0), (35.0, -10.0)] {
                sk.set_dimension_value(across, x * mm).unwrap();
                sk.set_dimension_value(up, -y * mm).unwrap();
                let report = sk.solve_with(&SolveOptions { analyze: false, constructive: true, ..Default::default() });
                let at = [p, q, r, s].map(|p| sk.point(p).unwrap() / mm);
                let want = [v(x, y + 15.0), v(x + 25.0, y + 15.0), v(x, y), v(x + 25.0, y)];
                if !report.is_solved() || at.iter().zip(want).any(|(a, b)| a.distance(b) > 1e-4) {
                    wrong.push(format!("upward {upward}, shared {shared}, to {x} {y}: {at:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The same for a rectangle drawn from any of its corners, its left or bottom side at a signed distance: the distance back
/// from minus to plus, and the width changed with the distance at minus (qa's turnsweep: 18 of 307 turned over or landed on
/// the Origin's other side).
#[test]
fn a_rectangle_drawn_from_any_corner_does_not_turn_over() {
    let mm = 1e-3;
    let mut wrong = Vec::new();
    let sweep = |f: &mut dyn FnMut(usize, bool, bool, f64, f64)| {
        for corner in 0..4 {
            for (shared, left_moves) in [(false, false), (false, true), (true, false), (true, true)] {
                for at in [5.0, 10.0, 20.0, 35.0] {
                    for other in [5.0, 10.0, 20.0, 35.0, 50.0] {
                        f(corner, shared, left_moves, at, other);
                    }
                }
            }
        }
    };
    sweep(&mut |corner, shared, left_moves, at, other| {
        let (x, y) = if left_moves { (at, other) } else { (other, at) };
        let (right, top) = (x + 25.0, y + 15.0);
        let ([x0, y0], [x1, y1]) = [([x, y], [right, top]), ([right, top], [x, y]), ([x, top], [right, y]), ([right, y], [x, top])][corner];
        let mut sk = Sketch::new();
        let corners = [(x0, y0), (x1, y0), (x0, y1), (x1, y1)].map(|(x, y)| sk.add_point(v(x, y) * mm));
        let mut joints = Vec::new();
        let lines = [(0, 1), (2, 3), (0, 2), (1, 3)].map(|(a, b)| {
            let [a, b] = [a, b].map(|c| {
                if shared {
                    return corners[c];
                }
                let own = sk.add_point(sk.point(corners[c]).unwrap());
                joints.push((own, corners[c]));
                own
            });
            sk.add_line_between(a, b).unwrap()
        });
        let origin = sk.add_entity(Geometry::Point { pos: v(0.0, 0.0) }, false, true).unwrap();
        let mut add = |kind| sk.add_constraint(kind).unwrap();
        for (a, b) in joints {
            add(ConstraintKind::Coincident { a, b });
        }
        add(ConstraintKind::Fix { entity: origin });
        add(ConstraintKind::Perpendicular { a: lines[1], b: lines[2] });
        add(ConstraintKind::Parallel { a: lines[0], b: lines[1] });
        add(ConstraintKind::Parallel { a: lines[2], b: lines[3] });
        add(ConstraintKind::Horizontal { a: lines[1], b: None });
        let (bottom, left) = (lines[usize::from(y0 > y1)], lines[2 + usize::from(x0 > x1)]);
        let width = add(ConstraintKind::Length { curve: bottom, value: 25.0 * mm });
        add(ConstraintKind::Length { curve: left, value: 15.0 * mm });
        let (near, far) = if left_moves { (left, bottom) } else { (bottom, left) };
        add(ConstraintKind::Distance { a: far, b: origin, value: other * mm, mode: DistanceMode::Center });
        let near = add(ConstraintKind::Distance { a: near, b: origin, value: at * mm, mode: DistanceMode::Center });
        assert!(sk.solve().is_solved());
        let mut check = |sk: &mut Sketch, what: &str, opts: SolveOptions, d: f64, w: f64| {
            let report = sk.solve_with(&SolveOptions { analyze: false, constructive: true, ..opts });
            let (x, y) = if left_moves { (d, other) } else { (other, d) };
            let place = |[a, b]: [f64; 2]| v(if a == right { x + w } else { x }, if b == top { y + 15.0 } else { y });
            let want = [[x0, y0], [x1, y0], [x0, y1], [x1, y1]].map(place);
            let at_now = corners.map(|p| sk.point(p).unwrap() / mm);
            if !report.is_solved() || at_now.iter().zip(want).any(|(a, b)| a.distance(b) > 1e-4) {
                wrong.push(format!("{what}: corner {corner}, shared {shared}, left {left_moves}, {at} / {other}: {at_now:?}"));
            }
        };
        // (Typed in the box: solved to the other side, then that side kept with the value's size.)
        let mut typed = sk.clone();
        typed.set_dimension_value(near, -at * mm).unwrap();
        typed.solve();
        typed.recompute_hints(near).unwrap();
        typed.set_dimension_value(near, at * mm).unwrap();
        typed.recompute_hints(near).unwrap();
        let opts = typed.dimension_edit_options(near);
        check(&mut typed, "typed minus", opts, -at, 25.0);
        let mut both = sk.clone();
        sk.set_dimension_value(near, -at * mm).unwrap();
        let opts = sk.dimension_edit_options(near);
        check(&mut sk, "to minus", opts.clone(), -at, 25.0);
        sk.set_dimension_value(near, at * mm).unwrap();
        check(&mut sk, "back to plus", opts, at, 25.0);
        both.set_dimension_value(near, -at * mm).unwrap();
        both.set_dimension_value(width, 26.0 * mm).unwrap();
        let opts = both.dimension_edit_options(width);
        check(&mut both.clone(), "both in an edit", opts, -at, 26.0);
        check(&mut both, "both", SolveOptions::default(), -at, 26.0);
    });
    assert!(wrong.is_empty(), "{} wrong: {:#?}", wrong.len(), &wrong[..wrong.len().min(12)]);
}

/// A thin rectangle, each side at its distance from the Origin, moved further than its own thickness and made longer: it
/// stays on its side of the Origin (qa's made-up enclosure: 13 of 61 such changes landed on the other side in 0.4.128).
#[test]
fn a_thin_rectangle_made_longer_and_moved_stays_on_its_side_of_the_origin() {
    let mm = 1e-3;
    let mut wrong = Vec::new();
    for reversed in [false, true] {
        for (x0, width, y0, height) in [(34.5, 7.3, 18.9, 1.2), (40.0, 2.0, 30.0, 2.0), (10.0, 2.0, 10.0, 2.0), (20.0, 20.0, 10.0, 1.0), (30.0, 10.0, 20.0, 2.0)] {
            for (longer, up) in [0.4, 1.0, 3.0].into_iter().flat_map(|l| [-6.0, -4.0, 4.0, 6.0].map(|up| (l, up))) {
                let (x1, y1) = (x0 + width, y0 + height);
                let (from, to) = if reversed { ([x1, y1], [x0, y0]) } else { ([x0, y0], [x1, y1]) };
                let mut sk = Sketch::new();
                let corners = [(from[0], from[1]), (to[0], from[1]), (to[0], to[1]), (from[0], to[1])].map(|(x, y)| sk.add_point(v(x, y) * mm));
                let lines = [(0, 1), (3, 2), (0, 3), (1, 2)].map(|(a, b)| sk.add_line_between(corners[a], corners[b]).unwrap());
                let origin = sk.add_entity(Geometry::Point { pos: v(0.0, 0.0) }, false, true).unwrap();
                let mut add = |kind| sk.add_constraint(kind).unwrap();
                add(ConstraintKind::Fix { entity: origin });
                add(ConstraintKind::Perpendicular { a: lines[1], b: lines[2] });
                add(ConstraintKind::Parallel { a: lines[0], b: lines[1] });
                add(ConstraintKind::Parallel { a: lines[2], b: lines[3] });
                add(ConstraintKind::Horizontal { a: lines[1], b: None });
                let [bottom, top, left, right] = if reversed { [1, 0, 3, 2] } else { [0, 1, 2, 3] }.map(|i| lines[i]);
                let sizes = [(left, x0), (right, x1), (bottom, y0), (top, y1)].map(|(line, d)| add(ConstraintKind::Distance { a: line, b: origin, value: d * mm, mode: DistanceMode::Center }));
                assert!(sk.solve().is_solved());
                let now = [x0, x1 + longer, y0 + up, y1 + up];
                for (size, d) in sizes.into_iter().zip(now) {
                    sk.set_dimension_value(size, d * mm).unwrap();
                }
                let solved = sk.solve_with(&SolveOptions { analyze: false, constructive: true, ..Default::default() }).is_solved();
                let at = corners.map(|p| sk.point(p).unwrap() / mm);
                let place = |x: f64, y: f64| v(if x == x0 { now[0] } else { now[1] }, if y == y0 { now[2] } else { now[3] });
                let want = [place(from[0], from[1]), place(to[0], from[1]), place(to[0], to[1]), place(from[0], to[1])];
                if !solved || at.iter().zip(want).any(|(a, b)| a.distance(b) > 1e-4) {
                    wrong.push(format!("{x0} {y0} {width} x {height}, longer {longer}, up {up}, reversed {reversed}: {at:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong: {:#?}", wrong.len(), &wrong[..wrong.len().min(12)]);
}

/// A rectangle's left and right sides sized past each other, or both to one place: live takes it and the sides change
/// places, bottom and top with them (qa T4 to T6, `rt/r29/thinc.log`).
#[test]
fn sides_sized_past_each_other_change_places() {
    let mm = 1e-3;
    let mut wrong = Vec::new();
    for (reversed, upright) in [false, true].into_iter().flat_map(|r| [(r, false), (r, true)]) {
        for (left, right) in [(45.0, 40.0), (30.0, 25.0), (40.0, 40.0)] {
            let turn = |x: f64, y: f64| if upright { v(y, x) } else { v(x, y) };
            let (from, to) = if reversed { ([40.0, 30.0], [30.0, 20.0]) } else { ([30.0, 20.0], [40.0, 30.0]) };
            let mut sk = Sketch::new();
            let drawn = [(from[0], from[1]), (to[0], from[1]), (to[0], to[1]), (from[0], to[1])];
            let corners = drawn.map(|(x, y)| sk.add_point(turn(x, y) * mm));
            let lines = [(0, 1), (3, 2), (0, 3), (1, 2)].map(|(a, b)| sk.add_line_between(corners[a], corners[b]).unwrap());
            let origin = sk.add_entity(Geometry::Point { pos: v(0.0, 0.0) }, false, true).unwrap();
            let mut add = |kind| sk.add_constraint(kind).unwrap();
            add(ConstraintKind::Fix { entity: origin });
            add(ConstraintKind::Perpendicular { a: lines[1], b: lines[2] });
            add(ConstraintKind::Parallel { a: lines[0], b: lines[1] });
            add(ConstraintKind::Parallel { a: lines[2], b: lines[3] });
            add(if upright { ConstraintKind::Vertical { a: lines[1], b: None } } else { ConstraintKind::Horizontal { a: lines[1], b: None } });
            let sides = if reversed { [3, 2, 1, 0] } else { [2, 3, 0, 1] }.map(|i| lines[i]);
            let sizes = [0, 1, 2, 3].map(|i| add(ConstraintKind::Distance { a: sides[i], b: origin, value: [30.0, 40.0, 20.0, 30.0][i] * mm, mode: DistanceMode::Center }));
            assert!(sk.solve().is_solved());
            sk.set_dimension_value(sizes[0], left * mm).unwrap();
            sk.set_dimension_value(sizes[1], right * mm).unwrap();
            let report = sk.solve_with(&SolveOptions { analyze: false, constructive: true, ..Default::default() });
            let at = corners.map(|p| sk.point(p).unwrap() / mm);
            let want = drawn.map(|(x, y)| turn(if x == 30.0 { left } else { right }, y));
            if !report.is_solved() || at.iter().zip(want).any(|(a, b)| a.distance(b) > 1e-4) {
                wrong.push(format!("{left} / {right}, reversed {reversed}, upright {upright}: {:?} {at:?}", report.status));
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
}

/// Four sizes of a closed outline changed at once, its upright on the left sized but at no given distance: the upright keeps
/// its x, as in live (live2 hm1230-sk-wildq), whether the outline closes in its first line's end or both ends stand on the Origin.
#[test]
fn an_upright_no_size_places_stays_when_the_outlines_other_sizes_change() {
    let mm = 1e-3;
    for apart in [false, true] {
        let mut sk = Sketch::new();
        let corners = [(0.0, 0.0), (-35.0, 0.0), (-40.926, 2.5), (-40.926, 12.5), (-35.0, 15.0), (0.0, 15.0)].map(|(x, y)| sk.add_point(v(x, y) * mm));
        let last = if apart { sk.add_point(v(0.0, 0.0)) } else { corners[0] };
        let [first, _, left, _, top, closing] = [0, 1, 2, 3, 4, 5].map(|i| sk.add_line_between(corners[i], if i == 5 { last } else { corners[i + 1] }).unwrap());
        let origin = sk.add_entity(Geometry::Point { pos: v(0.0, 0.0) }, false, true).unwrap();
        let mut add = |kind| sk.add_constraint(kind).unwrap();
        add(ConstraintKind::Fix { entity: origin });
        add(ConstraintKind::Coincident { a: corners[0], b: origin });
        add(ConstraintKind::Horizontal { a: first, b: None });
        add(ConstraintKind::Vertical { a: left, b: None });
        add(ConstraintKind::Horizontal { a: top, b: None });
        add(ConstraintKind::Vertical { a: corners[5], b: Some(origin) });
        if apart {
            add(ConstraintKind::Coincident { a: last, b: origin });
        }
        add(ConstraintKind::Vertical { a: corners[4], b: Some(corners[1]) });
        let sizes = [
            (add(ConstraintKind::Length { curve: closing, value: 15.0 * mm }), 7.5),
            (add(ConstraintKind::Length { curve: first, value: 35.0 * mm }), 56.0),
            (add(ConstraintKind::Length { curve: left, value: 10.0 * mm }), 8.0),
            (add(ConstraintKind::VerticalDistance { a: corners[2], b: corners[1], value: 2.5 * mm }), 5.5),
        ];
        assert!(sk.solve().is_solved());
        for (size, value) in sizes {
            sk.set_dimension_value(size, value * mm).unwrap();
        }
        let report = sk.solve_with(&SolveOptions { analyze: false, constructive: true, ..Default::default() });
        let at = corners.map(|p| sk.point(p).unwrap() / mm);
        let want = [(0.0, 0.0), (-56.0, 0.0), (-40.926, 5.5), (-40.926, 13.5), (-56.0, 7.5), (0.0, 7.5)].map(|(x, y)| v(x, y));
        assert!(report.is_solved() && at.iter().zip(want).all(|(a, b)| a.distance(b) < 1e-3), "apart {apart}: {at:?}");
    }
}

/// A snap's section on two fixed points, its hook (`lip` and `barb`, a rounded corner between them) free to grow. Returns
/// the sketch, its points and the four dimensions: the web's rounding, the overhang, the lead-in's angle, the hook's rounding.
/// Its curves are drawn from the `first` on.
fn snap_section(first: usize) -> (Sketch, Vec<EntityId>, [ConstraintId; 4]) {
    let mut sk = Sketch::new();
    let at = [
        (13.641785506, 0.0),
        (11.141785506, 0.0),
        (13.641785506, -2.181336959),
        (11.921210805, -2.376641302),
        (14.970319028, -1.992656601),
        (15.141785506, -2.330141429),
        (11.995442273, -5.56384522),
        (11.844706526, -5.199813416),
        (12.850467164, -2.888863426),
        (12.724517324, -2.617475903),
        (14.998441136, -2.190669598),
        (12.667082176, -2.809051485),
        (15.550297074, -1.910287233),
        (12.940409663, -2.682201315),
    ];
    let p: Vec<EntityId> = at.iter().map(|&(x, y)| sk.add_point(v(x, y) * 1e-3)).collect();
    let [seam, gap, root, inner, web_end, web_start, tip, lip, hook_start, hook_end, web_mid, hook_mid, web_corner, hook_corner] = p[..] else { unreachable!() };
    let ends = [(root, inner), (root, web_end), (web_start, tip), (tip, lip), (lip, hook_start), (hook_end, inner), (root, seam), (gap, inner), (web_start, web_end), (hook_start, hook_end)];
    let mut curves = [seam; 10];
    for i in (0..ends.len()).map(|i| (i + first) % ends.len()) {
        let (a, b) = ends[i];
        curves[i] = match i {
            8 => sk.add_arc_between(web_mid, a, b).unwrap(),
            9 => sk.add_arc_between(hook_mid, a, b).unwrap(),
            _ => sk.add_line_between(a, b).unwrap(),
        };
    }
    let [base, web, lead, _, barb, under, stem, _, web_arc, hook_arc] = curves;
    for kind in [
        ConstraintKind::Fix { entity: seam },
        ConstraintKind::Fix { entity: gap },
        ConstraintKind::Vertical { a: stem, b: None },
        ConstraintKind::Tangent { a: web_arc, b: lead },
        ConstraintKind::Tangent { a: web, b: web_arc },
        ConstraintKind::Tangent { a: hook_arc, b: barb },
        ConstraintKind::Tangent { a: under, b: hook_arc },
        ConstraintKind::Coincident { a: web_corner, b: lead },
        ConstraintKind::Coincident { a: web_corner, b: web },
        ConstraintKind::Coincident { a: hook_corner, b: under },
        ConstraintKind::Coincident { a: hook_corner, b: barb },
    ] {
        sk.add_constraint(kind).unwrap();
    }
    let dims = [
        ConstraintKind::Radius { curve: web_arc, value: 0.2e-3 },
        ConstraintKind::HorizontalDistance { a: web_start, b: root, value: 1.5e-3 },
        ConstraintKind::Angle { a: base, b: lead, value: 39.308500738327666f64.to_radians() },
        ConstraintKind::Radius { curve: hook_arc, value: 0.2e-3 },
    ]
    .map(|kind| sk.add_constraint(kind).unwrap());
    assert!(sk.solve().is_solved());
    (sk, p, dims)
}

/// qa's snap-v2 (SKETCH-VARIABLE-CHANGE-FOLDS-FREE-PART): the hook went 102 mm, or 4 mm over to its other side; typed one by
/// one it stays there. The hook is 2.8 mm long.
#[test]
fn values_changed_together_neither_throw_nor_fold_a_free_part() {
    let sets: [&[usize]; 7] = [&[0], &[1], &[2], &[0, 1], &[0, 2], &[1, 2], &[0, 1, 2]];
    for first in 0..10 {
        let (start, p, [_, overhang, angle, rounding]) = snap_section(first);
        let values = [(overhang, 1.8e-3), (angle, 43.2394f64.to_radians()), (rounding, 0.35e-3)];
        for set in sets {
            for opts in [SolveOptions::default(), SolveOptions { constructive: true, ..Default::default() }] {
                let mut sk = start.clone();
                for i in set {
                    sk.set_dimension_value(values[*i].0, values[*i].1).unwrap();
                }
                let rep = sk.solve_with(&opts);
                let moved = p.iter().map(|q| sk.point(*q).unwrap().distance(start.point(*q).unwrap())).fold(0.0, f64::max);
                let along = |s: &Sketch, (a, b): (EntityId, EntityId)| s.point(b).unwrap() - s.point(a).unwrap();
                let lines = start.entities().filter(|e| e.kind() == EntityKind::Line).filter_map(|e| start.endpoints(e.id));
                let turned = lines.filter(|l| along(&sk, *l).dot(along(&start, *l)) < 0.0).count();
                assert!(rep.is_solved() && moved < 2.0e-3 && turned == 0, "from curve {first}, values {set:?}, constructive {}: {:?}, moved {:.3} mm, {turned} lines turned", opts.constructive, rep.status, moved * 1e3);
            }
        }
    }
}

/// A closed outline's base typed longer: the upright beyond the slant goes along by the whole change, both slants kept (live2
/// hm1230-sk-wildq, hm1231-sk-wildc1 to -wildc3), and stays when its length and its foot's height are both set (-wildqb).
#[test]
fn an_upright_beyond_a_slant_goes_along_with_the_base_unless_two_sizes_hold_it() {
    let mm = 1e-3;
    for (long, high) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut sk = Sketch::new();
        let corners = [(0.0, 0.0), (-33.742, 0.0), (-39.668, 2.5), (-39.668, 12.5), (-33.742, 15.0), (0.0, 15.0)].map(|(x, y)| v(x, y) * mm);
        let lines = [0, 1, 2, 3, 4, 5].map(|i| sk.add_line(corners[i], corners[(i + 1) % 6]));
        let ends = lines.map(|l| sk.endpoints(l).unwrap());
        let corners = ends.map(|(start, _)| start);
        let [first, _, left, _, top, closing] = lines;
        let origin = sk.add_entity(Geometry::Point { pos: v(0.0, 0.0) }, false, true).unwrap();
        let mut add = |kind| sk.add_constraint(kind).unwrap();
        add(ConstraintKind::Fix { entity: origin });
        for i in 0..6 {
            add(ConstraintKind::Coincident { a: ends[i].1, b: corners[(i + 1) % 6] });
        }
        add(ConstraintKind::Coincident { a: corners[0], b: origin });
        add(ConstraintKind::Horizontal { a: first, b: None });
        add(ConstraintKind::Vertical { a: left, b: None });
        add(ConstraintKind::Horizontal { a: top, b: None });
        add(ConstraintKind::Vertical { a: corners[5], b: Some(origin) });
        add(ConstraintKind::Vertical { a: corners[4], b: Some(corners[1]) });
        add(ConstraintKind::Length { curve: closing, value: 15.0 * mm });
        if long {
            add(ConstraintKind::Length { curve: left, value: 10.0 * mm });
        }
        if high {
            add(ConstraintKind::VerticalDistance { a: corners[2], b: corners[1], value: 2.5 * mm });
        }
        let base = add(ConstraintKind::Length { curve: first, value: 33.742 * mm });
        assert!(sk.solve().is_solved());
        for length in [35.0, 45.0] {
            sk.set_dimension_value(base, length * mm).unwrap();
            let report = sk.solve_with(&SolveOptions { analyze: false, constructive: true, ..Default::default() });
            let at = corners.map(|p| sk.point(p).unwrap() / mm);
            let left = if long && high { -39.668 } else { -39.668 + 33.742 - length };
            let want = [(0.0, 0.0), (-length, 0.0), (left, 2.5), (left, 12.5), (-length, 15.0), (0.0, 15.0)].map(|(x, y)| v(x, y));
            assert!(report.is_solved() && at.iter().zip(want).all(|(a, b)| a.distance(b) < 1e-3), "length set {long}, height set {high}, base {length}: {at:?}");
        }
    }
}

/// Two slanted lines with a small rounding between them, the rounding's lower end a set distance beside the first line's
/// fixed start: another radius solves, typed or by a variable (c2-genesis-trunk-hanger, snap-v2).
#[test]
fn a_rounding_beside_a_fixed_corner_takes_another_radius() {
    let mm = 1e-3;
    let mut wrong = Vec::new();
    for (radius, whole, typed) in [0.17, 0.24, 0.1, 0.4].into_iter().flat_map(|r| [(r, 0, false), (r, 0, true), (r, 1, false), (r, 1, true), (r, 2, false), (r, 2, true)]) {
        let mut sk = Sketch::new();
        let p = |x: f64, y: f64| v(x, y) * mm;
        let near = sk.add_line(p(13.641785506, -2.181336959), p(14.970319028, -1.992656601));
        let far = sk.add_line(p(15.141785506, -2.330141429), p(11.995442273, -5.56384522));
        let arc = sk.add_arc(p(14.998441136, -2.190669598), p(15.141785506, -2.330141429), p(14.970319028, -1.992656601));
        let ((corner, near_end), (far_start, far_end), (arc_start, arc_end)) = (sk.endpoints(near).unwrap(), sk.endpoints(far).unwrap(), sk.endpoints(arc).unwrap());
        let other = sk.add_line(p(13.641785506, -2.181336959), p(11.921210805, -2.376641302));
        let last = sk.add_line(p(11.995442273, -5.56384522), p(11.844706526, -5.199813416));
        let sharp = sk.add_point(p(15.550297074, -1.910287233));
        let (other_start, _) = sk.endpoints(other).unwrap();
        let (last_start, _) = sk.endpoints(last).unwrap();
        let mut add = |kind| sk.add_constraint(kind).unwrap();
        add(ConstraintKind::Fix { entity: corner });
        add(ConstraintKind::Coincident { a: arc_start, b: far_start });
        add(ConstraintKind::Coincident { a: arc_end, b: near_end });
        add(ConstraintKind::Coincident { a: other_start, b: corner });
        add(ConstraintKind::Coincident { a: last_start, b: far_end });
        add(ConstraintKind::Tangent { a: arc, b: far });
        add(ConstraintKind::Tangent { a: near, b: arc });
        add(ConstraintKind::HorizontalDistance { a: far_start, b: corner, value: 1.5 * mm });
        if whole > 0 {
            add(ConstraintKind::Coincident { a: sharp, b: far });
            add(ConstraintKind::Coincident { a: sharp, b: near });
        }
        if whole > 1 {
            add(ConstraintKind::VerticalDistance { a: far_end, b: corner, value: 3.382508261 * mm });
        }
        let size = add(ConstraintKind::Radius { curve: arc, value: 0.2 * mm });
        assert!(sk.solve().is_solved());
        sk.set_dimension_value(size, radius * mm).unwrap();
        let opts = if typed { sk.dimension_edit_options(size) } else { SolveOptions { analyze: false, constructive: true, ..Default::default() } };
        let report = sk.solve_with(&opts);
        let at = [corner, near_end, far_start, far_end].map(|p| sk.point(p).unwrap() / mm);
        if !report.is_solved() {
            wrong.push(format!("radius {radius}, whole {whole}, typed {typed}: {at:.3?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live2 hm1231-sk-roundsmall2: another radius of the rounding turns only the first line, about its fixed start; the
/// second stays, both ends.
#[test]
fn a_roundings_new_radius_turns_only_the_line_from_the_fixed_corner() {
    let mm = 1e-3;
    let mut wrong = Vec::new();
    for (radius, end, middle) in [
        (0.17, (13.3539, -2.8296), (13.3755, -2.9982)),
        (0.24, (13.2707, -2.7173), (13.3235, -2.9514)),
        (0.1, (13.4235, -2.9452), (13.4275, -3.0451)),
        (0.4, (13.0244, -2.4872), (13.2046, -2.8444)),
    ] {
        let mut sk = Sketch::new();
        let p = |(x, y): (f64, f64)| v(x, y) * mm;
        let (corner, turned, held, far) = ((12.0019, -3.0032), (13.32, -2.781), (13.5019, -3.112), (10.5761, -6.3617));
        let a = sk.add_line(p(corner), p(turned));
        let b = sk.add_line(p(held), p(far));
        let arc = sk.add_arc(p((13.3532, -2.9782)), p(held), p(turned));
        let ((a0, a1), (b0, b1), (s, e)) = (sk.endpoints(a).unwrap(), sk.endpoints(b).unwrap(), sk.endpoints(arc).unwrap());
        let mut add = |kind| sk.add_constraint(kind).unwrap();
        add(ConstraintKind::Fix { entity: a0 });
        add(ConstraintKind::Coincident { a: s, b: b0 });
        add(ConstraintKind::Coincident { a: e, b: a1 });
        add(ConstraintKind::Tangent { a: arc, b });
        add(ConstraintKind::Tangent { a, b: arc });
        add(ConstraintKind::HorizontalDistance { a: b0, b: a0, value: 1.5 * mm });
        let size = add(ConstraintKind::Radius { curve: arc, value: 0.2 * mm });
        assert!(sk.solve().is_solved());
        sk.set_dimension_value(size, radius * mm).unwrap();
        let report = sk.solve_with(&sk.dimension_edit_options(size));
        let centre = sk.entity(arc).unwrap().center().unwrap();
        let ours = [a0, a1, b0, b1, centre].map(|p| sk.point(p).unwrap() / mm);
        let live = [corner, end, held, far, middle].map(|(x, y)| v(x, y));
        if !report.is_solved() || ours.iter().zip(&live).any(|(o, l)| (*o - *l).length() > 1e-3) {
            wrong.push(format!("radius {radius}: {ours:.4?}\n        live {live:.4?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A line and a tangent arc offset as one, with the line's Length, the Radius, the offset and a maximum Distance from a fixed
/// line to the copy all given: live refuses another offset or Radius (chainarca); neither may come out
/// solved with the line shrunk to nothing.
#[test]
fn an_offset_chain_with_one_size_too_many_is_refused() {
    let mm = 1e-3;
    let mut wrong = Vec::new();
    for projected in [false, true] {
        for (offset, radius) in [(7.0, 12.0), (5.0, 16.0)] {
            let mut sk = Sketch::new();
            let [a, b, c, d] = [(0.0, 0.0), (0.0, 29.0), (12.0, 29.0), (12.0, 41.0)].map(|(x, y)| sk.add_point(v(x, y) * mm));
            let base = sk.add_line(v(-30.0, 0.0) * mm, v(-50.0, 0.0) * mm);
            let (from, to) = sk.endpoints(base).unwrap();
            for e in [from, to, base] {
                sk.set_external(e, projected).unwrap();
            }
            let line = sk.add_line_between(a, b).unwrap();
            let arc = sk.add_arc_between(c, d, b).unwrap();
            sk.add_constraint(ConstraintKind::Fix { entity: a }).unwrap();
            if !projected {
                sk.add_constraint(ConstraintKind::Fix { entity: base }).unwrap();
            }
            sk.add_constraint(ConstraintKind::Vertical { a: line, b: None }).unwrap();
            sk.add_constraint(ConstraintKind::Tangent { a: line, b: arc }).unwrap();
            let far = |sk: &Sketch, e: EntityId| matches!(sk.curve(e), Some(Curve2::Arc { radius, .. }) if (radius - 17.0 * mm).abs() < 1e-9);
            let (mut sk, made, copy) = [5.0, -5.0]
                .into_iter()
                .find_map(|by| {
                    let mut sk = sk.clone();
                    let made = sk.offset(&[line, arc], by * mm).unwrap();
                    let copy = made.created.iter().copied().find(|e| far(&sk, *e))?;
                    Some((sk, made, copy))
                })
                .unwrap();
            let by = made.constraints_added.iter().copied().find(|c| sk.constraint(*c).is_some_and(|c| c.kind.is_dimension())).unwrap();
            let size = sk.add_constraint(ConstraintKind::Radius { curve: arc, value: 12.0 * mm }).unwrap();
            sk.add_constraint(ConstraintKind::Length { curve: line, value: 29.0 * mm }).unwrap();
            sk.add_constraint(ConstraintKind::Distance { a: copy, b: base, value: 46.0 * mm, mode: DistanceMode::Maximum }).unwrap();
            sk.solve();
            let sign = sk.constraint(by).unwrap().kind.value().unwrap().signum();
            let edited = if offset != 5.0 { by } else { size };
            sk.set_dimension_value(edited, if offset != 5.0 { offset * sign * mm } else { radius * mm }).unwrap();
            for constructive in [false, true] {
                let mut sk = sk.clone();
                let report = sk.solve_with(&SolveOptions { constructive, ..sk.dimension_edit_options(edited) });
                if report.is_solved() {
                    wrong.push(format!("projected {projected}, offset {offset}, radius {radius}, constructive {constructive}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A rectangle symmetric about an upright through a used edge's middle, its width not given: where the edge grows and the
/// rectangle gets higher at once, its free corner stays and its sides never change places.
#[test]
fn a_rectangle_about_a_used_edges_middle_does_not_turn_over() {
    let mm = 1e-3;
    let mut wrong = Vec::new();
    for s in [1.0, -1.0] {
        for (edge, height, y) in [(260.0, 47.0, 14.0), (260.0, 47.0, 55.0), (260.0, 26.0, 36.0), (70.0, 26.0, 36.0), (58.0, 40.0, 36.0)] {
            let mut sk = Sketch::new();
            let mut used = |x: f64, y: f64| sk.add_entity(Geometry::Point { pos: v(x * s, y) * mm }, false, true).unwrap();
            let (origin, end, far) = (used(0.0, 0.0), used(0.0, 36.0), used(-50.0, 36.0));
            let top = sk.add_entity(Geometry::Line { start: end, end: far }, true, true).unwrap();
            let once_used = sk.add_point(v(-18.0 * s, 0.0) * mm);
            let [a, b, c, d, low, high] = [(-18.0, 0.0), (-32.0, 0.0), (-18.0, 26.0), (-32.0, 26.0), (-25.0, 0.0), (-25.0, 36.0)].map(|(x, y)| sk.add_point(v(x * s, y) * mm));
            let [under, over, near, side, axis] = [(a, b), (c, d), (a, c), (b, d), (low, high)].map(|(p, q)| sk.add_line_between(p, q).unwrap());
            let mut add = |kind| sk.add_constraint(kind).unwrap();
            add(ConstraintKind::Horizontal { a, b: Some(origin) });
            add(ConstraintKind::Horizontal { a: under, b: None });
            add(ConstraintKind::Horizontal { a: over, b: None });
            add(ConstraintKind::Midpoint { point: low, curve: under });
            add(ConstraintKind::Perpendicular { a: axis, b: under });
            add(ConstraintKind::Perpendicular { a: over, b: near });
            add(ConstraintKind::Parallel { a: under, b: over });
            add(ConstraintKind::Parallel { a: near, b: side });
            add(ConstraintKind::Midpoint { point: high, curve: top });
            add(ConstraintKind::Symmetric { a: side, b: near, axis });
            add(ConstraintKind::Coincident { a, b: once_used });
            let size = add(ConstraintKind::Length { curve: side, value: 26.0 * mm });
            sk.set_point(end, v(0.0, y) * mm).unwrap();
            sk.set_point(far, v(-edge * s, y) * mm).unwrap();
            sk.set_dimension_value(size, height * mm).unwrap();
            let report = sk.solve_with(&SolveOptions { analyze: false, constructive: true, ..Default::default() });
            let [a, b, c, d] = [a, b, c, d].map(|p| sk.point(p).unwrap() / mm);
            let about = [a + b, c + d].iter().all(|m| (m.x * 0.5 + edge * s * 0.5).abs() < 1e-4);
            let upright = (c - a - v(0.0, height)).length() < 1e-4 && (d - b - v(0.0, height)).length() < 1e-4;
            if !report.is_solved() || !about || !upright || (a.x - b.x) * s <= 0.0 {
                wrong.push(format!("side {s}, edge {edge}, height {height}, y {y}: {:?}, {a} {b} {c} {d}", report.status));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A rectangle with one corner on a projected vertex that moves past the rectangle's free side: it goes along whole and
/// never turns over, whichever corner it was drawn from and whether its sides are Perpendicular and Parallel or upright.
#[test]
fn a_rectangle_on_a_projected_corner_does_not_turn_over() {
    let mm = 1e-3;
    let mut wrong = Vec::new();
    for (sx, sy) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
        for level in [false, true] {
            for (to, size) in [(v(20.0, 45.0), None), (v(180.0, 45.0), None), (v(60.0, -40.0), None), (v(150.0, 160.0), None), (v(20.0, 45.0), Some(7.0)), (v(180.0, 90.0), Some(60.0))] {
                let mut sk = Sketch::new();
                let (x, y, w, h) = (60.0, 45.0, 20.0 * sx, 17.0 * sy);
                let corner = sk.add_entity(Geometry::Point { pos: v(x, y) * mm }, false, true).unwrap();
                let corners = [(x, y), (x + w, y), (x, y + h), (x + w, y + h)].map(|(x, y)| sk.add_point(v(x, y) * mm));
                let lines = [(0, 1), (2, 3), (0, 2), (1, 3)].map(|(a, b)| sk.add_line_between(corners[a], corners[b]).unwrap());
                let mut add = |kind| sk.add_constraint(kind).unwrap();
                if level {
                    for (i, l) in lines.into_iter().enumerate() {
                        add(if i < 2 { ConstraintKind::Horizontal { a: l, b: None } } else { ConstraintKind::Vertical { a: l, b: None } });
                    }
                } else {
                    add(ConstraintKind::Perpendicular { a: lines[1], b: lines[2] });
                    add(ConstraintKind::Parallel { a: lines[0], b: lines[1] });
                    add(ConstraintKind::Parallel { a: lines[2], b: lines[3] });
                    add(ConstraintKind::Horizontal { a: lines[1], b: None });
                }
                add(ConstraintKind::Coincident { a: corners[0], b: corner });
                let width = add(ConstraintKind::Length { curve: lines[0], value: 20.0 * mm });
                add(ConstraintKind::Length { curve: lines[2], value: 17.0 * mm });
                let size = size.unwrap_or(20.0);
                sk.set_dimension_value(width, size * mm).unwrap();
                sk.set_point(corner, to * mm).unwrap();
                let rep = sk.solve_with(&SolveOptions { analyze: false, constructive: true, ..Default::default() });
                let want = [v(0.0, 0.0), v(size * sx, 0.0), v(0.0, h), v(size * sx, h)].map(|d| to + d);
                let now = corners.map(|p| sk.point(p).unwrap() / mm);
                if !rep.is_solved() || now.iter().zip(want).any(|(a, b)| a.distance(b) > 1e-4) {
                    wrong.push(format!("({sx}, {sy}), level {level}, to {to}, {size} wide: {now:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong, {wrong:#?}", wrong.len());
}
