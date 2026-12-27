use noshape_sketch::*;
use std::f64::consts::PI;

fn v(x: f64, y: f64) -> DVec2 {
    DVec2::new(x, y)
}

fn solved(sk: &mut Sketch) -> SolveReport {
    let r = sk.solve();
    assert!(r.is_solved(), "{r:?}");
    assert!(r.max_residual < 1e-9, "{r:?}");
    r
}

#[test]
fn dof_per_entity_type_and_fix() {
    type Maker = Box<dyn Fn(&mut Sketch) -> EntityId>;
    let cases: Vec<(Maker, usize)> = vec![
        (Box::new(|s: &mut Sketch| s.add_point(v(1.0, 2.0))), 2),
        (Box::new(|s: &mut Sketch| s.add_line(v(0.0, 0.0), v(1.0, 2.0))), 4),
        (Box::new(|s: &mut Sketch| s.add_circle(v(0.0, 0.0), 1.0)), 3),
        (Box::new(|s: &mut Sketch| s.add_arc(v(0.0, 0.0), v(1.0, 0.0), v(0.0, 1.0))), 5),
        (Box::new(|s: &mut Sketch| s.add_ellipse(v(0.0, 0.0), v(2.0, 0.5), 1.0)), 5),
        (Box::new(|s: &mut Sketch| s.add_elliptical_arc(v(0.0, 0.0), v(2.0, 0.0), 1.0, 0.2, 2.0)), 7),
        (Box::new(|s: &mut Sketch| s.add_bspline(&[v(0.0, 0.0), v(1.0, 1.0), v(2.0, 0.0), v(3.0, 1.0)], 3).unwrap()), 8),
        (Box::new(|s: &mut Sketch| s.add_fit_spline(&[v(0.0, 0.0), v(1.0, 1.0), v(2.0, 0.0)]).unwrap()), 6),
        (Box::new(|s: &mut Sketch| s.add_conic(v(0.0, 0.0), v(1.0, 1.0), v(2.0, 0.0), 0.3).unwrap()), 6),
    ];
    for (make, dof) in cases {
        let mut sk = Sketch::new();
        let id = make(&mut sk);
        let r = solved(&mut sk);
        assert_eq!(r.dof, Some(dof), "{:?}", sk.kind(id));
        assert_eq!(r.state(id), Some(ConstraintState::UnderConstrained));
        let f = sk.add_constraint(ConstraintKind::Fix { entity: id }).unwrap();
        let r = solved(&mut sk);
        // Live (live2 sketch-state 11-17): Fix on a line holds the line, its two ends free to slide along it.
        let left = if sk.kind(id) == Some(EntityKind::Line) { 2 } else { 0 };
        assert_eq!(r.dof, Some(left), "{:?}", sk.kind(id));
        assert_eq!(r.state(id), Some(ConstraintState::FullyConstrained));
        assert!(r.redundant.is_empty(), "{:?} {:?}", sk.kind(id), r.redundant);
        let _ = f;
    }
}

#[test]
fn remaining_constraint_types_converge() {
    // concentric, coincident circle-circle, normal, equal ellipses
    let mut sk = Sketch::new();
    let c1 = sk.add_circle(v(0.0, 0.0), 1.0);
    let c2 = sk.add_circle(v(0.3, 0.2), 2.0);
    let a1 = sk.add_arc(v(0.5, -0.5), v(1.5, -0.5), v(0.5, 0.5));
    sk.add_constraint(ConstraintKind::Concentric { a: c1, b: c2 }).unwrap();
    sk.add_constraint(ConstraintKind::Coincident { a: a1, b: c1 }).unwrap();
    let l = sk.add_line(v(-3.0, 0.5), v(3.0, 0.8));
    sk.add_constraint(ConstraintKind::Normal { line: l, curve: c2 }).unwrap();
    let e1 = sk.add_ellipse(v(5.0, 0.0), v(2.0, 0.0), 1.0);
    let e2 = sk.add_ellipse(v(9.0, 0.0), v(1.5, 0.5), 0.7);
    sk.add_constraint(ConstraintKind::Equal { a: e1, b: e2 }).unwrap();
    solved(&mut sk);
    let (cc1, cc2) = (sk.curve(c1).unwrap(), sk.curve(c2).unwrap());
    if let (Curve2::Circle { center: o1, .. }, Curve2::Circle { center: o2, .. }) = (cc1, cc2) {
        assert!((o1 - o2).length() < 1e-9);
        assert!(sk.curve(l).unwrap().distance(o1) < 1e-6 || {
            let Curve2::Line { a, b } = sk.curve(l).unwrap() else { panic!() };
            ((b - a).perp_dot(o1 - a) / (b - a).length()).abs() < 1e-9
        });
    }
    if let Curve2::Arc { center, radius, .. } = sk.curve(a1).unwrap() {
        let Curve2::Circle { center: o1, radius: r1 } = sk.curve(c1).unwrap() else { panic!() };
        assert!((center - o1).length() < 1e-9 && (radius - r1).abs() < 1e-9);
    }

    // midpoint of arc, symmetric lines / circles / arcs, arc length, collinear
    let mut sk = Sketch::new();
    let arc = sk.add_arc(v(0.0, 0.0), v(1.0, 0.0), v(0.0, 1.0));
    let m = sk.add_point(v(0.5, 0.5));
    sk.add_constraint(ConstraintKind::Midpoint { point: m, curve: arc }).unwrap();
    let len = sk.add_constraint(ConstraintKind::Length { curve: arc, value: 2.0 }).unwrap();
    let axis = sk.add_line(v(5.0, -5.0), v(5.0, 5.0));
    let la = sk.add_line(v(3.0, 0.0), v(4.0, 1.0));
    let lb = sk.add_line(v(7.2, 0.1), v(6.1, 0.9));
    sk.add_constraint(ConstraintKind::Symmetric { a: la, b: lb, axis }).unwrap();
    let ca = sk.add_circle(v(3.0, 3.0), 0.5);
    let cb = sk.add_circle(v(7.1, 3.2), 0.7);
    sk.add_constraint(ConstraintKind::Symmetric { a: ca, b: cb, axis }).unwrap();
    let aa = sk.add_arc(v(3.0, -3.0), v(4.0, -3.0), v(3.0, -2.0));
    let ab = sk.add_arc(v(7.0, -3.0), v(7.0, -2.0), v(6.0, -3.0));
    sk.add_constraint(ConstraintKind::Symmetric { a: aa, b: ab, axis }).unwrap();
    solved(&mut sk);
    assert!((sk.measure(len).unwrap() - 2.0).abs() < 1e-9);
    let mp = sk.point(m).unwrap();
    let Curve2::Arc { center, start_angle, end_angle, .. } = sk.curve(arc).unwrap() else { panic!() };
    assert!(((mp - center).to_angle() - 0.5 * (start_angle + end_angle)).abs() < 1e-9);
    let (Curve2::Line { a: a0, b: a1 }, Curve2::Line { a: b0, b: b1 }) = (sk.curve(la).unwrap(), sk.curve(lb).unwrap()) else { panic!() };
    let ax = sk.curve(axis).unwrap();
    let Curve2::Line { a: x0, b: x1 } = ax else { panic!() };
    assert!((reflect(a0, x0, x1) - b0).length() < 1e-9);
    assert!((reflect(a1, x0, x1) - b1).length() < 1e-9);

    // distances between lines and circles in all modes
    let mut sk = Sketch::new();
    let l1 = sk.add_line(v(0.0, 0.0), v(4.0, 0.0));
    let l2 = sk.add_line(v(0.0, 1.0), v(4.0, 1.3));
    sk.add_constraint(ConstraintKind::Parallel { a: l1, b: l2 }).unwrap();
    let d = sk.add_constraint(ConstraintKind::Distance { a: l1, b: l2, value: 2.0, mode: DistanceMode::Center }).unwrap();
    let c1 = sk.add_circle(v(0.0, 5.0), 1.0);
    let c2 = sk.add_circle(v(4.0, 5.0), 1.0);
    let dmin = sk.add_constraint(ConstraintKind::Distance { a: c1, b: c2, value: 1.0, mode: DistanceMode::Minimum }).unwrap();
    let c3 = sk.add_circle(v(10.0, 5.0), 0.5);
    let c4 = sk.add_circle(v(12.0, 5.0), 0.5);
    let dmax = sk.add_constraint(ConstraintKind::Distance { a: c3, b: c4, value: 4.0, mode: DistanceMode::Maximum }).unwrap();
    let p = sk.add_point(v(0.0, 8.0));
    let dp = sk.add_constraint(ConstraintKind::Distance { a: p, b: c1, value: 1.5, mode: DistanceMode::Maximum }).unwrap();
    let vd = sk.add_constraint(ConstraintKind::VerticalDistance { a: l1, b: c1, value: 6.0 }).unwrap();
    solved(&mut sk);
    for (id, val) in [(d, 2.0), (dmin, 1.0), (dmax, 4.0), (dp, 1.5), (vd, 6.0)] {
        assert!((sk.measure(id).unwrap() - val).abs() < 1e-9, "{id}");
    }

    // tangent arc-arc through shared endpoint, spline-spline tangency, conic tangency
    let mut sk = Sketch::new();
    let c0 = sk.add_point(v(0.0, 0.0));
    let s0 = sk.add_point(v(1.0, 0.0));
    let e0 = sk.add_point(v(0.0, 1.0));
    let a0 = sk.add_arc_between(c0, s0, e0).unwrap();
    let c1p = sk.add_point(v(0.2, 2.1));
    let e1 = sk.add_point(v(-1.0, 2.0));
    let a1 = sk.add_arc_between(c1p, e1, e0).unwrap();
    sk.add_constraint(ConstraintKind::Tangent { a: a0, b: a1 }).unwrap();
    let sp1 = sk.add_bspline(&[v(3.0, 0.0), v(4.0, 1.0), v(5.0, 0.5)], 2).unwrap();
    let sp2 = sk.add_bspline(&[v(5.0, 0.5), v(6.0, 1.0), v(7.0, 0.0)], 2).unwrap();
    let (_, sp1e) = sk.endpoints(sp1).unwrap();
    let (sp2s, _) = sk.endpoints(sp2).unwrap();
    sk.add_constraint(ConstraintKind::Coincident { a: sp1e, b: sp2s }).unwrap();
    sk.add_constraint(ConstraintKind::Tangent { a: sp1, b: sp2 }).unwrap();
    let k = sk.add_conic(v(10.0, 0.0), v(11.0, 1.0), v(12.0, 0.0), 0.4).unwrap();
    let kl = sk.add_line(v(8.0, -1.2), v(10.0, 0.0));
    let (_, kle) = sk.endpoints(kl).unwrap();
    let (ks, _) = sk.endpoints(k).unwrap();
    sk.add_constraint(ConstraintKind::Coincident { a: kle, b: ks }).unwrap();
    sk.add_constraint(ConstraintKind::Tangent { a: kl, b: k }).unwrap();
    solved(&mut sk);
    let Curve2::Arc { center: o0, .. } = sk.curve(a0).unwrap() else { panic!() };
    let Curve2::Arc { center: o1, .. } = sk.curve(a1).unwrap() else { panic!() };
    let pe = sk.point(e0).unwrap();
    assert!((pe - o0).perp_dot(pe - o1).abs() < 1e-9);
    let t1 = sk.curve(sp1).unwrap().tangent(1.0).normalize();
    let t2 = sk.curve(sp2).unwrap().tangent(0.0).normalize();
    assert!(t1.perp_dot(t2).abs() < 1e-9);

    // horizontal / vertical point pairs and ellipse axis
    let mut sk = Sketch::new();
    let p1 = sk.add_point(v(0.0, 0.0));
    let p2 = sk.add_point(v(2.0, 0.5));
    let p3 = sk.add_point(v(0.3, 3.0));
    sk.add_constraint(ConstraintKind::Horizontal { a: p1, b: Some(p2) }).unwrap();
    sk.add_constraint(ConstraintKind::Vertical { a: p1, b: Some(p3) }).unwrap();
    let e = sk.add_ellipse(v(5.0, 5.0), v(1.0, 1.0), 0.5);
    sk.add_constraint(ConstraintKind::Vertical { a: e, b: None }).unwrap();
    sk.add_constraint(ConstraintKind::EllipseRadius { ellipse: e, major: false, value: 0.25 }).unwrap();
    solved(&mut sk);
    assert!((sk.point(p1).unwrap().y - sk.point(p2).unwrap().y).abs() < 1e-12);
    assert!((sk.point(p1).unwrap().x - sk.point(p3).unwrap().x).abs() < 1e-12);
    let Geometry::Ellipse { major, minor, .. } = sk.entity(e).unwrap().geometry else { panic!() };
    assert!(major.x.abs() < 1e-9 && (minor - 0.25).abs() < 1e-9, "{major} {minor}");
}

/// Live sk38-ellipse-rim-dim-then-drag s30-s34: the major diameter dimensioned at 30.29 and typed 10 mm scales the
/// free minor radius with it (7.1595 to 2.3636); a dimensioned minor stays.
#[test]
fn a_typed_major_radius_scales_a_free_minor() {
    let mut sk = Sketch::new();
    let e = sk.add_ellipse(v(20.1017e-3, 15.0074e-3), v(15.1451e-3, 0.0), 7.1595e-3);
    sk.add_constraint(ConstraintKind::Horizontal { a: e, b: None }).unwrap();
    let d = sk.add_constraint(ConstraintKind::EllipseRadius { ellipse: e, major: true, value: 15.1451e-3 }).unwrap();
    solved(&mut sk);
    sk.set_dimension_value(d, 5e-3).unwrap();
    solved(&mut sk);
    let Geometry::Ellipse { major, minor, .. } = sk.entity(e).unwrap().geometry else { panic!() };
    assert!((major.length() - 5e-3).abs() < 1e-9 && (minor - 2.3636e-3).abs() < 1e-7, "{major} {minor}");
    sk.add_constraint(ConstraintKind::EllipseRadius { ellipse: e, major: false, value: minor }).unwrap();
    sk.set_dimension_value(d, 4e-3).unwrap();
    solved(&mut sk);
    let Geometry::Ellipse { minor: held, .. } = sk.entity(e).unwrap().geometry else { panic!() };
    assert!((held - minor).abs() < 1e-9, "{held} {minor}");
}

/// Live cc153-ellipse-dim-edge s37: the minor diameter dimensioned and typed 20 mm scales the free major radius with
/// it, the ratio kept (15.1451 to 21.1538).
#[test]
fn a_typed_minor_radius_scales_a_free_major() {
    let mut sk = Sketch::new();
    let e = sk.add_ellipse(v(20.1017e-3, 15.0074e-3), v(15.1451e-3, 0.0), 7.1595e-3);
    sk.add_constraint(ConstraintKind::Horizontal { a: e, b: None }).unwrap();
    let d = sk.add_constraint(ConstraintKind::EllipseRadius { ellipse: e, major: false, value: 7.1595e-3 }).unwrap();
    solved(&mut sk);
    sk.set_dimension_value(d, 10e-3).unwrap();
    solved(&mut sk);
    let Geometry::Ellipse { major, minor, .. } = sk.entity(e).unwrap().geometry else { panic!() };
    assert!((minor - 10e-3).abs() < 1e-9 && (major.length() - 21.1538e-3).abs() < 1e-7 && major.y.abs() < 1e-9, "{major} {minor}");
}

/// Live cc153-midpoint-arc s37: a free point made the midpoint of a free arc lands on it in its own direction from the
/// centre; the arc keeps its centre, radius and nearer end, its far end turning in.
#[test]
fn a_points_midpoint_on_an_arc_shortens_the_arc_from_its_far_end() {
    let mm = |x: f64, y: f64| v(x * 1e-3, y * 1e-3);
    let mut sk = Sketch::new();
    let arc = sk.add_arc(mm(60.1673, 4.7438), mm(70.2181, 10.0508), mm(50.1165, 10.0508));
    let m = sk.add_point(mm(45.1599, 25.1959));
    sk.add_constraint(ConstraintKind::Midpoint { point: m, curve: arc }).unwrap();
    solved(&mut sk);
    let (s, e) = sk.endpoints(arc).unwrap();
    let Some(Curve2::Arc { center, .. }) = sk.curve(arc) else { panic!() };
    for (got, live) in [(center, mm(60.1673, 4.7438)), (sk.point(s).unwrap(), mm(58.1202, 15.9238)), (sk.point(e).unwrap(), mm(50.1165, 10.0508)), (sk.point(m).unwrap(), mm(53.4432, 13.9074))] {
        assert!((got - live).length() < 2e-7, "{got} vs live {live}");
    }
}

/// Live cc153-concentric-arc-circle s41 and cc153-equal-arc-circle s41 (the circle picked first): Concentric moves
/// the arc whole onto the circle's centre; Equal keeps the arc's centre and end directions at the circle's radius.
#[test]
fn an_arc_picked_second_moves_for_concentric_and_keeps_its_centre_for_equal() {
    let mm = |x: f64, y: f64| v(x * 1e-3, y * 1e-3);
    for (equal, live) in [(false, [mm(15.1451, 15.0074), mm(25.1959, 20.3144), mm(5.0943, 20.3144)]), (true, [mm(60.1673, 4.7438), mm(64.5504, 7.0581), mm(55.7842, 7.0581)])] {
        let mut sk = Sketch::new();
        let circle = sk.add_circle(mm(15.1451, 15.0074), 4.9566e-3);
        let arc = sk.add_arc(mm(60.1673, 4.7438), mm(70.2181, 10.0508), mm(50.1165, 10.0508));
        sk.add_constraint(if equal { ConstraintKind::Equal { a: circle, b: arc } } else { ConstraintKind::Concentric { a: circle, b: arc } }).unwrap();
        solved(&mut sk);
        let Some(Curve2::Circle { center, .. }) = sk.curve(circle) else { panic!() };
        assert!((center - mm(15.1451, 15.0074)).length() < 1e-9, "the circle stays: {center}");
        let (s, e) = sk.endpoints(arc).unwrap();
        let Some(Curve2::Arc { center, .. }) = sk.curve(arc) else { panic!() };
        for (got, live) in [center, sk.point(s).unwrap(), sk.point(e).unwrap()].into_iter().zip(live) {
            assert!((got - live).length() < 2e-7, "equal {equal}: {got} vs live {live}");
        }
    }
}

/// Live ev1212-collinear-two-lines s29: Coincident on a horizontal line and a slanted one turns the second about its
/// midpoint to horizontal and slides the first onto it, its midpoint keeping its place along the second.
#[test]
fn coincident_lines_turn_the_second_about_its_midpoint_and_slide_the_first_onto_it() {
    let mm = |x: f64, y: f64| v(x * 1e-3, y * 1e-3);
    let mut sk = Sketch::new();
    let first = sk.add_line(mm(5.2319, 5.0943), mm(20.1017, 5.0943));
    let second = sk.add_line(mm(25.0582, 12.2538), mm(40.2033, 16.1089));
    sk.add_constraint(ConstraintKind::Horizontal { a: first, b: None }).unwrap();
    sk.add_constraint(ConstraintKind::Coincident { a: first, b: second }).unwrap();
    solved(&mut sk);
    let ends = |l| sk.endpoints(l).map(|(s, e)| [sk.point(s).unwrap(), sk.point(e).unwrap()]).unwrap();
    let live = [mm(3.6073, 14.1813), mm(18.477, 14.1813), mm(24.8168, 14.1813), mm(40.4448, 14.1813)];
    for (got, live) in ends(first).into_iter().chain(ends(second)).zip(live) {
        assert!((got - live).length() < 2e-7, "{got} vs live {live}");
    }
}

/// Live cc153: a point made coincident with an ellipse lands on its nearest point (coincident-point-ellipse s40); an
/// ellipse made tangent to a line moves straight to it, the line staying (tangent-ellipse-line s44); Symmetric puts
/// the second circle at the first's mirror image and radius (symmetric-circles s52).
#[test]
fn ellipse_and_circle_placements_as_live() {
    let mm = |x: f64, y: f64| v(x * 1e-3, y * 1e-3);
    let near = |got: DVec2, live: DVec2| assert!((got - live).length() < 2e-7, "{got} vs live {live}");
    let mut sk = Sketch::new();
    let e = sk.add_ellipse(mm(20.1017, 15.0074), mm(15.1451, 0.0), 7.1595e-3);
    let p = sk.add_point(mm(40.2033, 5.0943));
    sk.add_constraint(ConstraintKind::Coincident { a: p, b: e }).unwrap();
    solved(&mut sk);
    near(sk.point(p).unwrap(), mm(33.6966, 11.8521));

    let mut sk = Sketch::new();
    let e = sk.add_ellipse(mm(20.1017, 15.0074), mm(15.1451, 0.0), 7.1595e-3);
    sk.add_constraint(ConstraintKind::Horizontal { a: e, b: None }).unwrap();
    let l = sk.add_line(mm(0.0, 30.1525), mm(40.2033, 30.1525));
    sk.add_constraint(ConstraintKind::Horizontal { a: l, b: None }).unwrap();
    sk.add_constraint(ConstraintKind::Tangent { a: e, b: l }).unwrap();
    solved(&mut sk);
    let Some(Curve2::Ellipse { center, .. }) = sk.curve(e) else { panic!() };
    near(center, mm(20.1017, 22.993));
    let (s, _) = sk.endpoints(l).unwrap();
    near(sk.point(s).unwrap(), mm(0.0, 30.1525));

    let mut sk = Sketch::new();
    let a = sk.add_circle(mm(15.1451, 15.0074), 4.9566e-3);
    let b = sk.add_circle(mm(35.2467, 18.0364), 7.9856e-3);
    let axis = sk.add_line(mm(25.0582, 0.0), mm(25.0582, 40.0656));
    sk.add_constraint(ConstraintKind::Vertical { a: axis, b: None }).unwrap();
    sk.add_constraint(ConstraintKind::Symmetric { a, b, axis }).unwrap();
    solved(&mut sk);
    let (Some(Curve2::Circle { center: ca, .. }), Some(Curve2::Circle { center: cb, radius })) = (sk.curve(a), sk.curve(b)) else { panic!() };
    near(ca, mm(15.1451, 15.0074));
    near(cb, mm(34.9714, 15.0074));
    assert!((radius - 4.9566e-3).abs() < 1e-9, "{radius}");
}

#[test]
fn a_dimensioned_ellipse_rim_drag_moves_it_through_the_pointer() {
    // Live sk38-ellipse-rim-dim-then-drag s52: the major radius held at 5 mm, its rim (25.1, 15) dragged to (30, 15)
    // moves the ellipse along; each step solves from the drag's start, as the app's.
    let mut sk = Sketch::new();
    let e = sk.add_ellipse(v(20.1017e-3, 15.0074e-3), v(5e-3, 0.0), 2.3636e-3);
    sk.add_constraint(ConstraintKind::Horizontal { a: e, b: None }).unwrap();
    sk.add_constraint(ConstraintKind::EllipseRadius { ellipse: e, major: true, value: 5e-3 }).unwrap();
    solved(&mut sk);
    let grab = v(25.1e-3, 15e-3);
    let h = |t| [(DragHandle::Entity { id: e, grab }, t)];
    let origin = sk.begin_drag(&h(grab)).then(|| sk.clone());
    for k in 1..=16 {
        if let Some(o) = &origin {
            sk.restore_geometry(o);
        }
        assert!(sk.drag(&h(v((25.1 + 4.9 * k as f64 / 16.0) * 1e-3, 15e-3))).is_solved(), "step {k}");
    }
    let Geometry::Ellipse { center, major, minor } = sk.entity(e).unwrap().geometry else { panic!() };
    let c = sk.point(center).unwrap();
    assert!((c - v(25.0017e-3, 15.0074e-3)).length() < 1e-7 && (major.length() - 5e-3).abs() < 1e-9 && (minor - 2.3636e-3).abs() < 1e-9, "{c} {major} {minor}");
}

/// Live sk34-drag-edge-free-rect s27: a free rectangle's right side (10.19..40.2 × 10.05..30.15) dragged by its body
/// from (40, 20) to (50, 25) moves out to x 50.39 (with the pointer's landing); the rectangle doesn't follow up and its
/// left side stays.
#[test]
fn a_free_rectangles_side_dragged_moves_only_across_itself() {
    let mut sk = Sketch::new();
    let r = sk.corner_rectangle(v(10.19e-3, 10.05e-3), v(40.2e-3, 30.15e-3));
    solved(&mut sk);
    let right = r.curves[1];
    let grab = v(40.2e-3, 20e-3);
    let h = |t| [(DragHandle::Entity { id: right, grab }, t)];
    let origin = sk.begin_drag(&h(grab)).then(|| sk.clone());
    for k in 1..=16 {
        if let Some(o) = &origin {
            sk.restore_geometry(o);
        }
        assert!(sk.drag(&h(grab + v(10e-3, 5e-3) * (k as f64 / 16.0))).is_solved(), "step {k}");
    }
    let at = |i: usize| sk.point(r.points[i]).unwrap();
    for (i, want) in [(0, v(10.19e-3, 10.05e-3)), (1, v(50.2e-3, 10.05e-3)), (2, v(50.2e-3, 30.15e-3)), (3, v(10.19e-3, 30.15e-3))] {
        assert!((at(i) - want).length() < 1e-9, "corner {i}: {} want {want}", at(i));
    }
}

/// Drags a held ellipse's rim from `grab` to each target in 16 steps, as the app's (each from the drag's start), and
/// returns its centre and x, y radii after each target.
fn ellipse_rim_drags(major_held: bool, radii: (f64, f64), grab: DVec2, targets: &[DVec2]) -> Vec<(DVec2, f64, f64)> {
    let mut out = Vec::new();
    for &to in targets {
        let mut sk = Sketch::new();
        let e = sk.add_ellipse(v(20.1017e-3, 15.0074e-3), v(radii.0, 0.0), radii.1);
        sk.add_constraint(ConstraintKind::Horizontal { a: e, b: None }).unwrap();
        let value = if major_held { radii.0 } else { radii.1 };
        sk.add_constraint(ConstraintKind::EllipseRadius { ellipse: e, major: major_held, value }).unwrap();
        solved(&mut sk);
        let h = |t| [(DragHandle::Entity { id: e, grab }, t)];
        let origin = sk.begin_drag(&h(grab)).then(|| sk.clone());
        for k in 1..=16 {
            if let Some(o) = &origin {
                sk.restore_geometry(o);
            }
            assert!(sk.drag(&h(grab + (to - grab) * (k as f64 / 16.0))).is_solved(), "{to} step {k}");
        }
        let Geometry::Ellipse { center, major, minor } = sk.entity(e).unwrap().geometry else { panic!() };
        out.push((sk.point(center).unwrap(), major.length(), minor));
    }
    out
}

#[test]
fn a_major_held_ellipses_minor_rim_drag_keeps_its_centre_as_live() {
    // Live ellipse-held-rim-drag-1201 (c): a 10 mm major diameter, the minor rim (20, 17.5) dragged to (20, 20) and
    // (20, 25): the centre stays, the major stays 5 and the minor becomes the pointer's distance (5.0237, 9.9803).
    let got = ellipse_rim_drags(true, (5e-3, 2.5455e-3), v(20e-3, 17.5e-3), &[v(20e-3, 20e-3), v(20e-3, 25e-3)]);
    for ((c, x, y), live) in got.into_iter().zip([5.0237e-3, 9.9803e-3]) {
        assert!((c - v(20.1017e-3, 15.0074e-3)).length() < 1e-6, "{c}");
        assert!((x - 5e-3).abs() < 1e-9 && (y - live).abs() < 0.05e-3, "{x} {y} live {live}");
    }
}

#[test]
fn a_minor_held_ellipses_major_rim_drag_keeps_its_centre_as_live() {
    // Live ellipse-held-rim-drag-1201 (d): a 5 mm minor diameter, the major rim (25, 15) dragged along y 15: the centre
    // stays, the minor stays 2.5 and the major is about the pointer's distance (7.1146, 9.8687, 15.1016, 20.0578).
    let targets = [27e-3, 30e-3, 35e-3, 40e-3].map(|x| v(x, 15e-3));
    let got = ellipse_rim_drags(false, (4.9107e-3, 2.5e-3), v(25e-3, 15e-3), &targets);
    for ((c, x, y), live) in got.into_iter().zip([7.1146e-3, 9.8687e-3, 15.1016e-3, 20.0578e-3]) {
        assert!((c - v(20.1017e-3, 15.0074e-3)).length() < 1e-6, "{c}");
        assert!((y - 2.5e-3).abs() < 1e-9 && (x - live).abs() < 0.25e-3, "{x} {y} live {live}");
    }
}

#[test]
fn angle_dimension_quadrant_is_stable() {
    let mut sk = Sketch::new();
    let a = sk.add_line(v(0.0, 0.0), v(1.0, 0.0));
    let b = sk.add_line(v(0.0, 0.0), v(-1.0, 0.6));
    // lines at ~149 deg: asking for 30 deg measures the supplement
    let ang = sk.add_constraint(ConstraintKind::Angle { a, b, value: 30f64.to_radians() }).unwrap();
    sk.add_constraint(ConstraintKind::Fix { entity: a }).unwrap();
    solved(&mut sk);
    let (b0, b1) = sk.endpoints(b).unwrap();
    let d = sk.point(b1).unwrap() - sk.point(b0).unwrap();
    assert!((d.to_angle() - 150f64.to_radians()).abs() < 1e-9, "{}", d.to_angle().to_degrees());
    // change the value repeatedly: never flips to the other quadrant
    for deg in [45.0, 80.0, 100.0, 135.0, 20.0] {
        sk.set_dimension_value(ang, f64::to_radians(deg)).unwrap();
        solved(&mut sk);
        assert!((sk.measure(ang).unwrap() - f64::to_radians(deg)).abs() < 1e-9);
    }
}

#[test]
fn conflicts_and_fixed_fixed() {
    // horizontal + vertical + length > 0 on one line
    let mut sk = Sketch::new();
    let l = sk.add_line(v(0.0, 0.0), v(1.0, 0.3));
    sk.add_constraint(ConstraintKind::Horizontal { a: l, b: None }).unwrap();
    sk.add_constraint(ConstraintKind::Length { curve: l, value: 1.0 }).unwrap();
    let bad = sk.add_constraint(ConstraintKind::Vertical { a: l, b: None }).unwrap();
    let r = sk.solve();
    assert!(r.conflicting().contains(&bad), "{r:?}");
    assert_eq!(r.state(l), Some(ConstraintState::OverConstrained));
    // geometry still satisfies the non-conflicting constraints
    let (a, b) = sk.endpoints(l).unwrap();
    let d = sk.point(b).unwrap() - sk.point(a).unwrap();
    assert!(d.y.abs() < 1e-9 && (d.length() - 1.0).abs() < 1e-9);
    sk.remove_constraint(bad).unwrap();
    assert!(sk.solve().is_solved());

    // two external points made coincident: conflict between fixed geometry
    let mut sk = Sketch::new();
    let p = sk.use_external_point(v(0.0, 0.0));
    let q = sk.use_external_point(v(1.0, 0.0));
    let c = sk.add_constraint(ConstraintKind::Coincident { a: p, b: q }).unwrap();
    let r = sk.solve();
    assert_eq!(r.conflicting(), &[c]);

    // inconsistent radius + diameter
    let mut sk = Sketch::new();
    let circ = sk.add_circle(v(0.0, 0.0), 1.0);
    sk.add_constraint(ConstraintKind::Radius { curve: circ, value: 1.0 }).unwrap();
    let dia = sk.add_constraint(ConstraintKind::Diameter { curve: circ, value: 3.0 }).unwrap();
    let r = sk.solve();
    assert!(r.conflicting().contains(&dia));
    // Redundant but consistent radius + diameter: a dimension the rest
    // already fixes over-defines the sketch (live fuzz s7: a radius
    // dimensioned twice, "Sketch could not be solved.").
    sk.set_dimension_value(dia, 2.0).unwrap();
    let r = sk.solve();
    assert_eq!(r.conflicting(), &[dia], "{r:?}");
    // switching it to a reference dimension removes the redundancy
    sk.set_driving(dia, false).unwrap();
    let r = sk.solve();
    assert!(r.redundant.is_empty());
    assert!((sk.constraint(dia).unwrap().value().unwrap() - 2.0).abs() < 1e-12);
}

/// Live2 ev1214-session-sketch-over-constrained s84: a drag of an over-defined sketch (a dimension the rest already
/// fixes) keeps it over-defined: the regeneration after the drag, which reuses the drag-kept analysis, still reports
/// the redundant dimension ("Sketch could not be solved." stays).
#[test]
fn a_drag_keeps_a_redundant_dimension_over_defining() {
    let mut sk = Sketch::new();
    let circ = sk.add_circle(v(0.0, 0.0), 1.0);
    sk.add_constraint(ConstraintKind::Radius { curve: circ, value: 1.0 }).unwrap();
    let dia = sk.add_constraint(ConstraintKind::Diameter { curve: circ, value: 2.0 }).unwrap();
    assert_eq!(sk.solve().conflicting(), &[dia]);
    sk.drag(&[(DragHandle::Entity { id: circ, grab: v(1.0, 0.0) }, v(3.0, 0.0))]);
    assert!(sk.analysis_current());
    let r = sk.solve_with(&SolveOptions { analyze: false, constructive: true, ..Default::default() });
    assert_eq!(r.conflicting(), &[dia], "{r:?}");
}

/// Live sk31-busy-drag-free-rect s46: a level line's end dragged up leaves the free line perpendicular to it as it was.
#[test]
fn a_dragged_level_line_leaves_the_free_line_perpendicular_to_it() {
    let mut sk = Sketch::new();
    let level = sk.add_line(v(5.1552, 5.0663), v(25.0649, 5.0663));
    let other = sk.add_line(v(16.5322, 7.0217), v(16.5322, 13.0657));
    sk.add_constraint(ConstraintKind::Horizontal { a: level, b: None }).unwrap();
    sk.add_constraint(ConstraintKind::Perpendicular { a: level, b: other }).unwrap();
    sk.solve();
    let ends = |sk: &Sketch, l| sk.endpoints(l).map(|(a, b)| (sk.point(a).unwrap(), sk.point(b).unwrap())).unwrap();
    let was = ends(&sk, other);
    let p = sk.endpoints(level).unwrap().0;
    assert!(sk.drag(&[(DragHandle::Point(p), v(8.1772, 9.1549))]).is_solved());
    let ((a, b), now) = (ends(&sk, level), ends(&sk, other));
    assert!((a - v(8.1772, 9.1549)).length() < 1e-6 && (b - v(25.0649, 9.1549)).length() < 1e-6, "{a:?} {b:?}");
    assert!((now.0 - was.0).length() < 1e-9 && (now.1 - was.1).length() < 1e-9, "{now:?}");
}

/// Live2 hm1225-unturned and hm1226-unturned2, 20 drags: a line's left end pulled up or down leaves what one Perpendicular or Parallel ties to
/// it where it is (a rectangle, an open L, a dimensioned line, a line), the line stays level and keeps its far end's x.
/// Only a free line Parallel to a free one turns with it, about its own second end, onto the foot of its first.
#[test]
fn a_dragged_line_leaves_the_shapes_tied_to_it_by_direction() {
    let v = |x: f64, y: f64| v(x * 1e-3, y * 1e-3);
    let ends = |sk: &Sketch, l| sk.endpoints(l).map(|(a, b)| [sk.point(a).unwrap(), sk.point(b).unwrap()]).unwrap();
    let mut wrong = Vec::new();
    for shape in ["corner rectangle", "aligned rectangle", "open L", "dimensioned", "parallel"] {
        for level in [true, false] {
            for to in [v(8.261, 7.0218), v(8.261, -5.9203)] {
                let mut sk = Sketch::new();
                let line = if shape == "dimensioned" { sk.add_line(v(5.0234, 3.0416), v(30.2234, 3.0416)) } else { sk.add_line(v(5.2319, 3.1667), v(30.0148, 3.1667)) };
                if level {
                    sk.add_constraint(ConstraintKind::Horizontal { a: line, b: None }).unwrap();
                }
                let (lo, hi) = (v(35.2467, 13.0799), v(50.1165, 21.0654));
                let others = match shape {
                    "corner rectangle" => sk.corner_rectangle(lo, hi).curves,
                    "aligned rectangle" => sk.aligned_rectangle((lo + hi) / 2.0, v(50.1165, 17.07265), hi).unwrap().curves,
                    "open L" => {
                        let (a, b) = (sk.add_line(v(10.1885, 15.0074), v(10.1885, 23.2684)), sk.add_line(v(10.1885, 23.2684), v(19.0002, 23.2684)));
                        let (p, q) = (sk.endpoints(a).unwrap().1, sk.endpoints(b).unwrap().0);
                        sk.add_constraint(ConstraintKind::Coincident { a: p, b: q }).unwrap();
                        vec![a, b]
                    }
                    "dimensioned" => {
                        let a = sk.add_line(v(23.2234, 11.1616), v(23.2234, 18.1616));
                        sk.add_constraint(ConstraintKind::Length { curve: a, value: 7e-3 }).unwrap();
                        vec![a]
                    }
                    _ => vec![sk.add_line(v(15.1451, -16.9349), v(27.2611, -16.9349))],
                };
                let upright = others.iter().copied().find(|l| (ends(&sk, *l)[0].x - ends(&sk, *l)[1].x).abs() < 1e-9);
                let tie = upright.map_or(ConstraintKind::Parallel { a: line, b: others[0] }, |b| ConstraintKind::Perpendicular { a: line, b });
                sk.add_constraint(tie).unwrap();
                solved(&mut sk);
                let (was, far) = (others.iter().map(|l| ends(&sk, *l)).collect::<Vec<_>>(), ends(&sk, line)[1]);
                let from = ends(&sk, line)[0];
                let held = sk.endpoints(line).unwrap().0;
                let h = |t| [(DragHandle::Point(held), t)];
                let handles: Vec<_> = (1..=8).map(|k| h(from.lerp(to, f64::from(k) / 8.0))).collect();
                let start = sk.begin_drag(&h(from)).then(|| sk.clone());
                for t in &handles {
                    if let Some(o) = &start {
                        sk.restore_geometry(o);
                    }
                    assert!(sk.drag(t).is_solved(), "{shape} {level} {to}");
                }
                let turns = shape == "parallel" && !level;
                let mut want = vec![[to, if turns { far } else { DVec2::new(far.x, to.y) }]];
                want.extend(was.iter().map(|w| if turns { [w[1] + (w[0] - w[1]).project_onto(to - far), w[1]] } else { *w }));
                let got: Vec<_> = std::iter::once(line).chain(others.iter().copied()).map(|l| ends(&sk, l)).collect();
                if want.iter().flatten().zip(got.iter().flatten()).any(|(a, b)| (*a - *b).length() > 1e-6) {
                    wrong.push(format!("{shape}, level {level}, to {to}: {:?}", got.iter().map(|l| l.map(|p| (p * 1e6).round() / 1e3)).collect::<Vec<_>>()));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong\n{}", wrong.len(), wrong.join("\n"));
}

/// Live2 hm1226-tieend, two takes alike, 16 drags: either end of a line pulled up or down, a Parallel or Perpendicular line
/// beside it drawn either way, before or after it. An end that isn't pulled goes to the foot of the perpendicular from its
/// old place onto its line's new one; a Parallel partner keeps its own end on the side of the one that stays.
#[test]
fn either_end_of_a_line_dragged_turns_a_parallel_one_and_slides_level_beside_a_perpendicular_one() {
    let mm = |x: f64, y: f64| v(x * 1e-3, y * 1e-3);
    let ends = |sk: &Sketch, l| sk.endpoints(l).map(|(a, b)| [sk.point(a).unwrap(), sk.point(b).unwrap()]).unwrap();
    let pulled = [mm(5.232, 3.167), mm(30.015, 3.167)];
    let (level, upright) = ([mm(15.145, -16.935), mm(27.261, -16.935)], [mm(35.247, 11.152), mm(35.247, 23.268)]);
    // Parallel, the partner's ends the other way round, the pulled line's end, its place; the pulled line, then the partner in live.
    let cases = [
        (true, false, 0, (8.261, 7.022), [30.015, 3.167], [[15.514, -14.853], [27.261, -16.935]]),
        (true, false, 0, (8.261, -5.920), [30.015, 3.167], [[16.945, -21.244], [27.261, -16.935]]),
        (true, false, 1, (33.044, 7.022), [5.232, 3.167], [[15.145, -16.935], [27.033, -15.287]]),
        (true, false, 1, (33.044, -5.920), [5.232, 3.167], [[15.145, -16.935], [26.093, -20.512]]),
        (true, true, 0, (8.261, 7.022), [30.015, 3.167], [[27.261, -16.935], [15.514, -14.853]]),
        (true, true, 0, (8.261, -5.920), [30.015, 3.167], [[27.261, -16.935], [16.945, -21.244]]),
        (true, true, 1, (33.044, 7.022), [5.232, 3.167], [[27.033, -15.287], [15.145, -16.935]]),
        (true, true, 1, (33.044, -5.920), [5.232, 3.167], [[26.093, -20.512], [15.145, -16.935]]),
        (false, false, 0, (8.261, 7.022), [30.015, 7.022], [[35.247, 11.152], [35.247, 23.268]]),
        (false, false, 0, (8.261, -5.920), [30.015, -5.920], [[35.247, 11.152], [35.247, 23.268]]),
        (false, false, 1, (33.044, 7.022), [5.232, 7.022], [[35.247, 11.152], [35.247, 23.268]]),
        (false, false, 1, (33.044, -5.920), [5.232, -5.920], [[35.247, 11.152], [35.247, 23.268]]),
    ];
    let mut wrong = Vec::new();
    for (parallel, turned, end, to, stays, partner) in cases {
        for partner_first in [false, true] {
            let mut sk = Sketch::new();
            let mut other = if parallel { level } else { upright };
            if turned {
                other.reverse();
            }
            let (line, tied) = if partner_first {
                let tied = sk.add_line(other[0], other[1]);
                (sk.add_line(pulled[0], pulled[1]), tied)
            } else {
                let line = sk.add_line(pulled[0], pulled[1]);
                (line, sk.add_line(other[0], other[1]))
            };
            let (a, b) = if partner_first { (tied, line) } else { (line, tied) };
            sk.add_constraint(if parallel { ConstraintKind::Parallel { a, b } } else { ConstraintKind::Perpendicular { a, b } }).unwrap();
            assert!(sk.solve().is_solved());
            let (first, last) = sk.endpoints(line).unwrap();
            let to = mm(to.0, to.1);
            // (As the app: every pointer move solves from the drag's start.)
            let handles: Vec<_> = (1..=8).map(|k| [(DragHandle::Point([first, last][end]), pulled[end].lerp(to, f64::from(k) / 8.0))]).collect();
            let start = sk.begin_drag(&handles[0]).then(|| sk.clone());
            for h in &handles {
                if let Some(o) = &start {
                    sk.restore_geometry(o);
                }
                assert!(sk.drag(h).is_solved(), "{parallel} {turned} {end} {to}");
            }
            let mut want = vec![to, mm(stays[0], stays[1])];
            if end == 1 {
                want.reverse();
            }
            want.extend(partner.map(|p| mm(p[0], p[1])));
            let got = [ends(&sk, line), ends(&sk, tied)].concat();
            if want.iter().zip(&got).any(|(a, b)| (*a - *b).length() > 2e-6) {
                wrong.push(format!("parallel {parallel}, turned {turned}, end {end}, partner first {partner_first}, to {to}: {:?}", got.iter().map(|p| (*p * 1e6).round() / 1e3).collect::<Vec<_>>()));
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong\n{}", wrong.len(), wrong.join("\n"));
}

/// Live2 hm1226-tie-parfree, -paron, -pardist, -parpast, -equal, -both, 75 pulls: of the three ends not pulled, the nearest
/// to the pulled one gives way, the partner's when as near as the own, the right one of the partner's two. The line's own other end: the partner stays, the line slides level. An end of the partner: the
/// line turns about its other end, that end follows, along the third line where it is on one, and the partner's other stays.
#[test]
fn a_parallel_pairs_end_nearest_the_pulled_one_gives_way() {
    type Line = [[f64; 2]; 2];
    // The third line the partner starts on, the pulled line, the partner, the pulled end; both in live after the pull.
    let cases: [(Option<Line>, Line, Line, usize, Line, Line); 75] = [
        (None, [[5.232, 3.442], [30.015, 3.442]], [[38.276, 19.964], [21.754, 19.964]], 1, [[5.232, 3.442], [33.044, -5.92]], [[36.594, 14.968], [21.754, 19.964]]),
        (None, [[5.232, 3.442], [30.015, 3.442]], [[21.754, 19.964], [38.276, 19.964]], 1, [[5.232, 3.442], [33.044, -5.92]], [[21.754, 19.964], [36.594, 14.968]]),
        (None, [[5.232, 3.442], [30.015, 3.442]], [[38.276, 19.964], [21.754, 19.964]], 1, [[5.232, 3.442], [33.044, -5.92]], [[36.594, 14.968], [21.754, 19.964]]),
        (None, [[5.232, 3.442], [30.015, 3.442]], [[38.276, 19.964], [21.754, 19.964]], 1, [[5.232, 3.442], [26.986, -5.92]], [[35.694, 13.964], [21.754, 19.964]]),
        (None, [[5.232, 3.442], [30.015, 3.442]], [[38.276, 19.964], [21.754, 19.964]], 1, [[5.232, 3.442], [30.015, -5.92]], [[36.212, 14.502], [21.754, 19.964]]),
        (None, [[5.232, 3.442], [30.015, 3.442]], [[38.276, 19.964], [21.754, 19.964]], 1, [[5.232, 3.442], [26.986, 12.529]], [[35.821, 25.84], [21.754, 19.964]]),
        (None, [[5.232, 3.442], [30.015, 3.442]], [[13.493, 19.964], [-3.029, 19.964]], 0, [[8.261, -5.92], [30.015, 3.442]], [[10.911, 25.963], [-3.029, 19.964]]),
        (None, [[5.232, 3.442], [30.015, 3.442]], [[13.493, 19.964], [-3.029, 19.964]], 0, [[2.203, -5.92], [30.015, 3.442]], [[11.811, 24.96], [-3.029, 19.964]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[11.02, 23.27], [23.13, 23.27]], 0, [[8.26, 7.02], [30.02, 3.17]], [[11.38, 25.35], [23.13, 23.27]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[11.02, 23.27], [23.13, 23.27]], 0, [[8.26, -5.92], [30.02, 3.17]], [[12.81, 18.96], [23.13, 23.27]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[11.02, 23.27], [23.13, 23.27]], 1, [[5.23, 3.17], [33.04, 7.02]], [[11.02, 23.27], [22.9, 24.92]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[11.02, 23.27], [23.13, 23.27]], 1, [[5.23, 3.17], [33.04, -5.92]], [[11.02, 23.27], [21.96, 19.69]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[11.02, -16.93], [23.13, -16.93]], 0, [[8.26, 7.02], [30.02, 3.17]], [[11.38, -14.85], [23.13, -16.93]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[11.02, -16.93], [23.13, -16.93]], 0, [[8.26, -5.92], [30.02, 3.17]], [[12.81, -21.24], [23.13, -16.93]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[11.02, -16.93], [23.13, -16.93]], 1, [[5.23, 3.17], [33.04, 7.02]], [[11.02, -16.93], [22.9, -15.29]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[11.02, -16.93], [23.13, -16.93]], 1, [[5.23, 3.17], [33.04, -5.92]], [[11.02, -16.93], [21.96, -20.51]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[-24.78, 11.15], [-12.94, 11.15]], 0, [[8.26, 7.02], [30.02, 3.17]], [[-24.78, 11.15], [-13.3, 9.12]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[-24.78, 11.15], [-12.94, 11.15]], 0, [[8.26, -5.92], [30.02, 3.17]], [[-24.78, 11.15], [-14.7, 15.36]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[-24.78, 11.15], [-12.94, 11.15]], 1, [[5.23, 7.02], [33.04, 7.02]], [[-24.78, 11.15], [-12.94, 11.15]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[-24.78, 11.15], [-12.94, 11.15]], 1, [[5.23, -5.92], [33.04, -5.92]], [[-24.78, 11.15], [-12.94, 11.15]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[45.16, 11.15], [57.0, 11.15]], 0, [[8.26, 7.02], [30.02, 7.02]], [[45.16, 11.15], [57.0, 11.15]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[45.16, 11.15], [57.0, 11.15]], 0, [[8.26, -5.92], [30.02, -5.92]], [[45.16, 11.15], [57.0, 11.15]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[45.16, 11.15], [57.0, 11.15]], 1, [[5.23, 3.17], [33.04, 7.02]], [[45.38, 9.54], [57.0, 11.15]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[45.16, 11.15], [57.0, 11.15]], 1, [[5.23, 3.17], [33.04, -5.92]], [[46.3, 14.65], [57.0, 11.15]]),
        (Some([[9.09, 18.04], [17.07, 38.14]]), [[5.23, 3.11], [30.02, 3.22]], [[11.14, 23.22], [23.13, 23.27]], 0, [[8.26, 7.02], [30.02, 3.22]], [[11.94, 25.22], [23.13, 23.27]]),
        (Some([[9.09, 18.04], [17.07, 38.14]]), [[5.23, 3.11], [30.02, 3.22]], [[11.14, 23.22], [23.13, 23.27]], 0, [[8.26, -5.92], [30.02, 3.22]], [[8.77, 17.23], [23.13, 23.27]]),
        (Some([[9.09, 18.04], [17.07, 38.14]]), [[5.23, 3.11], [30.02, 3.22]], [[11.14, 23.22], [23.13, 23.27]], 1, [[5.23, 3.11], [33.04, 7.02]], [[11.14, 23.22], [22.91, 24.87]]),
        (Some([[9.09, 18.04], [17.07, 38.14]]), [[5.23, 3.11], [30.02, 3.22]], [[11.14, 23.22], [23.13, 23.27]], 1, [[5.23, 3.11], [33.04, -5.92]], [[11.14, 23.22], [21.97, 19.7]]),
        (Some([[9.09, -21.89], [17.07, -1.79]]), [[5.23, 3.15], [30.02, 3.18]], [[11.05, -16.95], [23.13, -16.93]], 0, [[8.26, 7.02], [30.02, 3.18]], [[11.85, -14.94], [23.13, -16.93]]),
        (Some([[9.09, -21.89], [17.07, -1.79]]), [[5.23, 3.15], [30.02, 3.18]], [[11.05, -16.95], [23.13, -16.93]], 0, [[8.26, -5.92], [30.02, 3.18]], [[8.65, -22.99], [23.13, -16.93]]),
        (Some([[9.09, -21.89], [17.07, -1.79]]), [[5.23, 3.15], [30.02, 3.18]], [[11.05, -16.95], [23.13, -16.93]], 1, [[5.23, 3.15], [33.04, 7.02]], [[11.05, -16.95], [22.9, -15.3]]),
        (Some([[9.09, -21.89], [17.07, -1.79]]), [[5.23, 3.15], [30.02, 3.18]], [[11.05, -16.95], [23.13, -16.93]], 1, [[5.23, 3.15], [33.04, -5.92]], [[11.05, -16.95], [21.96, -20.51]]),
        (Some([[-26.99, 6.2], [-18.73, 26.02]]), [[5.23, 3.22], [30.02, 3.12]], [[-24.9, 11.2], [-12.94, 11.15]], 0, [[8.26, 7.02], [30.02, 3.12]], [[-24.9, 11.2], [-13.31, 9.12]]),
        (Some([[-26.99, 6.2], [-18.73, 26.02]]), [[5.23, 3.22], [30.02, 3.12]], [[-24.9, 11.2], [-12.94, 11.15]], 0, [[8.26, -5.92], [30.02, 3.12]], [[-24.9, 11.2], [-14.72, 15.43]]),
        (Some([[-26.99, 6.2], [-18.73, 26.02]]), [[5.23, 3.22], [30.02, 3.12]], [[-24.9, 11.2], [-12.94, 11.15]], 1, [[5.25, 7.13], [33.04, 7.02]], [[-24.9, 11.2], [-12.94, 11.15]]),
        (Some([[-26.99, 6.2], [-18.73, 26.02]]), [[5.23, 3.22], [30.02, 3.12]], [[-24.9, 11.2], [-12.94, 11.15]], 1, [[5.2, -5.81], [33.04, -5.92]], [[-24.9, 11.2], [-12.94, 11.15]]),
        (Some([[43.23, 6.2], [51.22, 26.02]]), [[5.23, 3.17], [30.02, 3.17]], [[45.22, 11.13], [57.0, 11.13]], 0, [[8.26, 7.02], [30.02, 7.02]], [[45.22, 11.13], [57.0, 11.13]]),
        (Some([[43.23, 6.2], [51.22, 26.02]]), [[5.23, 3.17], [30.02, 3.17]], [[45.22, 11.13], [57.0, 11.13]], 0, [[8.26, -5.92], [30.02, -5.92]], [[45.22, 11.13], [57.0, 11.13]]),
        (Some([[43.23, 6.2], [51.22, 26.02]]), [[5.23, 3.17], [30.02, 3.17]], [[45.22, 11.13], [57.0, 11.13]], 1, [[5.23, 3.17], [33.04, 7.02]], [[44.52, 9.4], [57.0, 11.13]]),
        (Some([[43.23, 6.2], [51.22, 26.02]]), [[5.23, 3.17], [30.02, 3.17]], [[45.22, 11.13], [57.0, 11.13]], 1, [[5.23, 3.17], [33.04, -5.92]], [[46.59, 14.53], [57.0, 11.13]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[11.02, 33.18], [23.13, 33.18]], 0, [[8.26, -5.92], [30.02, -5.92]], [[11.02, 33.18], [23.13, 33.18]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[11.02, 33.18], [23.13, 33.18]], 1, [[5.23, -5.92], [33.04, -5.92]], [[11.02, 33.18], [23.13, 33.18]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[11.02, 48.05], [23.13, 48.05]], 0, [[8.26, -5.92], [30.02, -5.92]], [[11.02, 48.05], [23.13, 48.05]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[11.02, 48.05], [23.13, 48.05]], 1, [[5.23, -5.92], [33.04, -5.92]], [[11.02, 48.05], [23.13, 48.05]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[-24.78, 11.15], [50.12, 11.15]], 0, [[8.26, -5.92], [30.02, -5.92]], [[-24.78, 11.15], [50.12, 11.15]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[-24.78, 11.15], [50.12, 11.15]], 1, [[5.23, 3.17], [33.04, -5.92]], [[-24.78, 11.15], [42.89, -10.96]]),
        (None, [[5.23, 3.17], [15.14, 3.17]], [[4.13, 17.21], [16.25, 17.21]], 0, [[8.26, -5.92], [15.14, -5.92]], [[4.13, 17.21], [16.25, 17.21]]),
        (None, [[5.23, 3.17], [15.14, 3.17]], [[4.13, 17.21], [16.25, 17.21]], 1, [[5.23, -5.92], [18.17, -5.92]], [[4.13, 17.21], [16.25, 17.21]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[-2.75, 11.15], [9.09, 11.15]], 0, [[8.26, -5.92], [30.02, 3.17]], [[-2.75, 11.15], [7.33, 15.36]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[-2.75, 11.15], [9.09, 11.15]], 1, [[5.23, 3.17], [33.04, -5.92]], [[-2.75, 11.15], [7.95, 7.66]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[2.2, 11.15], [14.04, 11.15]], 1, [[5.23, 3.17], [33.04, -5.92]], [[2.2, 11.15], [12.9, 7.66]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[-0.83, 11.15], [11.02, 11.15]], 1, [[5.23, 3.17], [33.04, -5.92]], [[-0.83, 11.15], [9.87, 7.66]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[-3.85, 11.15], [8.26, 11.15]], 1, [[5.23, 3.17], [33.04, -5.92]], [[-3.85, 11.15], [7.09, 7.58]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[-6.88, 11.15], [5.23, 11.15]], 1, [[5.23, -5.92], [33.04, -5.92]], [[-6.88, 11.15], [5.23, 11.15]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[-9.91, 11.15], [2.2, 11.15]], 1, [[5.23, -5.92], [33.04, -5.92]], [[-9.91, 11.15], [2.2, 11.15]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[2.2, -12.8], [14.04, -12.8]], 1, [[5.23, 3.17], [33.04, -5.92]], [[2.2, -12.8], [12.9, -16.3]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[-0.83, -12.8], [11.02, -12.8]], 1, [[5.23, -5.92], [33.04, -5.92]], [[-0.83, -12.8], [11.02, -12.8]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[-3.85, -12.8], [8.26, -12.8]], 1, [[5.23, -5.92], [33.04, -5.92]], [[-3.85, -12.8], [8.26, -12.8]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[-6.88, -12.8], [5.23, -12.8]], 1, [[5.23, -5.92], [33.04, -5.92]], [[-6.88, -12.8], [5.23, -12.8]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[-9.91, -12.8], [2.2, -12.8]], 1, [[5.23, -5.92], [33.04, -5.92]], [[-9.91, -12.8], [2.2, -12.8]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[27.26, 11.15], [39.1, 11.15]], 0, [[8.26, -5.92], [30.02, 3.17]], [[29.02, 6.94], [39.1, 11.15]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[30.02, 11.15], [42.13, 11.15]], 0, [[8.26, -5.92], [30.02, -5.92]], [[30.02, 11.15], [42.13, 11.15]]),
        (None, [[5.23, 3.17], [30.02, 3.17]], [[33.04, 11.15], [45.16, 11.15]], 0, [[8.26, -5.92], [30.02, -5.92]], [[33.04, 11.15], [45.16, 11.15]]),
        // (hm1226-tie-equal: the partner's end as far as the own other end, 0.16 mm nearer and 0.17 mm farther.)
        (None, [[5.232, 3.442], [30.015, 3.442]], [[3.029, 23.268], [15.145, 23.268]], 1, [[5.232, 3.442], [33.044, -5.92]], [[3.029, 23.268], [13.912, 19.605]]),
        (None, [[5.232, 3.442], [30.015, 3.442]], [[15.145, 23.268], [3.029, 23.268]], 1, [[5.232, 3.442], [33.044, -5.92]], [[13.912, 19.605], [3.029, 23.268]]),
        (None, [[30.015, 3.442], [5.232, 3.442]], [[3.029, 23.268], [15.145, 23.268]], 0, [[33.044, -5.92], [5.232, 3.442]], [[3.029, 23.268], [13.912, 19.605]]),
        (None, [[30.015, 3.442], [5.232, 3.442]], [[15.145, 23.268], [3.029, 23.268]], 0, [[33.044, -5.92], [5.232, 3.442]], [[13.912, 19.605], [3.029, 23.268]]),
        (None, [[5.232, 3.442], [30.015, 3.442]], [[3.029, 23.268], [15.145, 23.268]], 1, [[5.232, 3.442], [33.044, -5.92]], [[3.029, 23.268], [13.912, 19.605]]),
        (None, [[5.232, 3.442], [30.015, 3.442]], [[3.029, 23.268], [15.145, 23.268]], 1, [[5.232, 3.442], [33.044, -5.92]], [[3.029, 23.268], [13.912, 19.605]]),
        (None, [[5.232, 3.442], [30.015, 3.442]], [[3.029, -16.66], [15.145, -16.66]], 1, [[5.232, -5.92], [33.044, -5.92]], [[3.029, -16.66], [15.145, -16.66]]),
        (None, [[5.232, 3.442], [30.015, 3.442]], [[3.029, 23.268], [15.145, 23.268]], 1, [[5.232, 3.442], [33.044, 12.529]], [[3.029, 23.268], [13.976, 26.845]]),
        (None, [[5.232, 3.442], [30.015, 3.442]], [[32.218, 23.268], [20.102, 23.268]], 0, [[8.261, -5.92], [30.015, 3.442]], [[32.218, 23.268], [21.995, 18.869]]),
        (None, [[5.232, 3.442], [30.015, 3.442]], [[-1.928, 18.312], [10.188, 18.312]], 1, [[5.232, 3.442], [33.044, -5.92]], [[-1.928, 18.312], [8.955, 14.648]]),
        (None, [[5.232, 3.442], [30.015, 3.442]], [[3.304, 23.268], [15.42, 23.268]], 1, [[5.232, 3.442], [33.044, -5.92]], [[3.304, 23.268], [14.187, 19.605]]),
        (None, [[5.232, 3.442], [30.015, 3.442]], [[2.754, 23.268], [14.87, 23.268]], 1, [[5.232, -5.92], [33.044, -5.92]], [[2.754, 23.268], [14.87, 23.268]]),
    ];
    let mm = |p: [f64; 2]| v(p[0], p[1]) * 1e-3;
    let mut wrong = Vec::new();
    for (third, pulled, partner, end, line_after, partner_after) in cases {
        let mut sk = Sketch::new();
        let mut add = |l: Line| sk.add_line(mm(l[0]), mm(l[1]));
        let line = add(pulled);
        let third = third.map(add);
        let tied = sk.add_line(mm(partner[0]), mm(partner[1]));
        sk.add_constraint(ConstraintKind::Parallel { a: line, b: tied }).unwrap();
        if let Some(third) = third {
            let point = sk.endpoints(tied).unwrap().0;
            sk.add_constraint(ConstraintKind::Coincident { a: point, b: third }).unwrap();
        }
        assert!(sk.solve().is_solved());
        let ends = |sk: &Sketch, l| sk.endpoints(l).map(|(a, b)| [a, b].map(|p| sk.point(p).unwrap() * 1e3)).unwrap();
        let third_was = third.map(|t| ends(&sk, t));
        let point = [sk.endpoints(line).unwrap().0, sk.endpoints(line).unwrap().1][end];
        let from = sk.point(point).unwrap();
        // (As the app: every pointer move solves from the drag's start.)
        let handles: Vec<_> = (1..=8).map(|k| [(DragHandle::Point(point), from.lerp(mm(line_after[end]), f64::from(k) / 8.0))]).collect();
        let start = sk.begin_drag(&handles[0]).then(|| sk.clone());
        for h in &handles {
            if let Some(o) = &start {
                sk.restore_geometry(o);
            }
            assert!(sk.drag(h).is_solved());
        }
        let got = [ends(&sk, line), ends(&sk, tied)].concat();
        let want = [line_after, partner_after].concat().into_iter().map(|p| v(p[0], p[1]));
        let moved = third.zip(third_was).is_some_and(|(t, was)| ends(&sk, t).iter().zip(&was).any(|(a, b)| a.distance(*b) > 0.05));
        if moved || want.zip(&got).any(|(a, b)| a.distance(*b) > 0.06) {
            wrong.push(format!("{pulled:?} beside {partner:?}, end {end}: {:?}, live {line_after:?} {partner_after:?}, third moved {moved}", got.iter().map(|p| (*p * 100.0).round() / 100.0).collect::<Vec<_>>()));
        }
    }
    assert!(wrong.is_empty(), "{} wrong\n{}", wrong.len(), wrong.join("\n"));
}

/// Live2 hm1226-tie-block, 15 pulls: an end held by Fix is passed over and the next nearest gives way; an end joined to a
/// third line still gives, that line's end with it, also when its far end is fixed.
#[test]
fn a_parallel_pairs_fixed_end_is_passed_over() {
    type Line = [[f64; 2]; 2];
    type Case = (&'static [Line], usize, &'static [(usize, usize)], &'static [Line]);
    // The pulled line, the partner and a third line starting on an end of either; the pulled end; the fixed ends (line, end);
    // the lines in live after the pull.
    let cases: [Case; 15] = [
        (&[[[5.232, 3.442], [30.015, 3.442]], [[6.884, 14.457], [19.0, 14.457]]], 1, &[], &[[[5.232, 3.442], [33.044, -5.92]], [[6.884, 14.457], [17.767, 10.793]]]),
        (&[[[5.232, 3.442], [30.015, 3.442]], [[19.0, 14.457], [6.884, 14.457]]], 1, &[], &[[[5.232, 3.442], [33.044, -5.92]], [[17.767, 10.793], [6.884, 14.457]]]),
        (&[[[30.015, 3.442], [5.232, 3.442]], [[6.884, 14.457], [19.0, 14.457]]], 0, &[], &[[[33.044, -5.92], [5.232, 3.442]], [[6.884, 14.457], [17.767, 10.793]]]),
        (&[[[30.015, 3.442], [5.232, 3.442]], [[19.0, 14.457], [6.884, 14.457]]], 0, &[], &[[[33.044, -5.92], [5.232, 3.442]], [[17.767, 10.793], [6.884, 14.457]]]),
        (&[[[5.232, 3.442], [30.015, 3.442]], [[-6.884, -24.37], [5.232, -24.37]]], 1, &[], &[[[5.232, -5.92], [33.044, -5.92]], [[-6.884, -24.37], [5.232, -24.37]]]),
        (&[[[5.232, 3.442], [30.015, 3.442]], [[5.232, -24.37], [-6.884, -24.37]]], 1, &[], &[[[5.232, -5.92], [33.044, -5.92]], [[5.232, -24.37], [-6.884, -24.37]]]),
        (&[[[30.015, 3.442], [5.232, 3.442]], [[-6.884, -24.37], [5.232, -24.37]]], 0, &[], &[[[33.044, -5.92], [5.232, -5.92]], [[-6.884, -24.37], [5.232, -24.37]]]),
        (&[[[5.232, 3.442], [30.015, 3.442]], [[6.884, 14.457], [19.0, 14.457]]], 1, &[(1, 1)], &[[[5.232, -5.92], [33.044, -5.92]], [[6.884, 14.457], [19.0, 14.457]]]),
        (&[[[5.232, 3.442], [30.015, 3.442]], [[16.247, 14.457], [27.261, 14.457]]], 1, &[(1, 1)], &[[[5.232, 3.442], [33.044, -5.92]], [[17.368, 17.787], [27.261, 14.457]]]),
        (&[[[5.232, 3.442], [30.015, 3.442]], [[-6.884, -24.37], [5.232, -24.37]]], 1, &[(0, 0)], &[[[5.232, 3.442], [33.044, -5.92]], [[-6.884, -24.37], [3.999, -28.033]]]),
        (&[[[5.232, 3.442], [30.015, 3.442]], [[6.884, 14.457], [19.0, 14.457]]], 1, &[(1, 0), (1, 1)], &[[[5.232, -5.92], [33.044, -5.92]], [[6.884, 14.457], [19.0, 14.457]]]),
        (&[[[5.232, 3.442], [30.015, 3.442]], [[6.884, 14.457], [19.0, 14.457]], [[19.0, 14.457], [19.0, 30.979]]], 1, &[], &[[[5.232, 3.442], [33.044, -5.92]], [[6.884, 14.457], [19.0, 10.378]], [[19.0, 10.378], [19.0, 30.979]]]),
        (&[[[5.232, 3.442], [30.015, 3.442]], [[6.884, 14.457], [19.0, 14.457]], [[19.0, 14.457], [19.0, 30.979]]], 1, &[(2, 1)], &[[[5.232, 3.442], [33.044, -5.92]], [[6.884, 14.457], [19.0, 10.378]], [[19.0, 10.378], [19.0, 30.979]]]),
        (&[[[5.232, 3.442], [30.015, 3.442]], [[-6.884, -24.37], [5.232, -24.37]], [[5.232, 3.442], [5.232, 19.964]]], 1, &[], &[[[5.232, -5.92], [33.044, -5.92]], [[-6.884, -24.37], [5.232, -24.37]], [[5.232, -5.92], [5.232, 19.964]]]),
        (&[[[5.232, 3.442], [30.015, 3.442]], [[-6.884, -24.37], [5.232, -24.37]], [[5.232, 3.442], [5.232, 19.964]]], 1, &[(2, 1)], &[[[5.232, -5.92], [33.044, -5.92]], [[-6.884, -24.37], [5.232, -24.37]], [[5.232, -5.92], [5.232, 19.964]]]),
    ];
    let mm = |p: [f64; 2]| v(p[0], p[1]) * 1e-3;
    let mut wrong = Vec::new();
    // (A joint is a Coincident, or one point of both lines, as a line drawn from an end has it.)
    for ((lines, end, fixed, after), shared) in cases.into_iter().flat_map(|c| [(c, false), (c, true)]) {
        if shared && lines.len() < 3 {
            continue;
        }
        let mut sk = Sketch::new();
        let ids: Vec<_> = lines.iter().map(|l| sk.add_line(mm(l[0]), mm(l[1]))).collect();
        let ends = |sk: &Sketch, l: usize| sk.endpoints(ids[l]).map(|(a, b)| [a, b]).unwrap();
        sk.add_constraint(ConstraintKind::Parallel { a: ids[0], b: ids[1] }).unwrap();
        if let Some(third) = lines.get(2) {
            let at = (0..2).flat_map(|l| [(l, 0), (l, 1)]).find(|(l, e)| mm(lines[*l][*e]).distance(mm(third[0])) < 1e-6).unwrap();
            let (a, b) = (ends(&sk, at.0)[at.1], ends(&sk, 2)[0]);
            if shared {
                sk.merge_points(b, a).unwrap();
            } else {
                sk.add_constraint(ConstraintKind::Coincident { a, b }).unwrap();
            }
        }
        for (l, e) in fixed {
            let entity = ends(&sk, *l)[*e];
            sk.add_constraint(ConstraintKind::Fix { entity }).unwrap();
        }
        assert!(sk.solve().is_solved());
        let point = ends(&sk, 0)[end];
        let from = sk.point(point).unwrap();
        let handles: Vec<_> = (1..=8).map(|k| [(DragHandle::Point(point), from.lerp(mm(after[0][end]), f64::from(k) / 8.0))]).collect();
        let start = sk.begin_drag(&handles[0]).then(|| sk.clone());
        for h in &handles {
            if let Some(o) = &start {
                sk.restore_geometry(o);
            }
            assert!(sk.drag(h).is_solved());
        }
        let got: Vec<_> = (0..lines.len()).flat_map(|l| ends(&sk, l)).map(|p| sk.point(p).unwrap() * 1e3).collect();
        if after.concat().iter().zip(&got).any(|(a, b)| v(a[0], a[1]).distance(*b) > 0.06) {
            wrong.push(format!("{lines:?}, end {end}, fixed {fixed:?}, one point {shared}: {:?}, live {after:?}", got.iter().map(|p| (*p * 100.0).round() / 100.0).collect::<Vec<_>>()));
        }
    }
    assert!(wrong.is_empty(), "{} wrong\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn circle_drag_changes_radius_and_drag_respects_dims() {
    let mut sk = Sketch::new();
    let c = sk.add_circle(v(0.0, 0.0), 1.0);
    let (center,) = (sk.entity(c).unwrap().center().unwrap(),);
    sk.add_constraint(ConstraintKind::Fix { entity: center }).unwrap();
    sk.solve();
    let r = sk.drag(&[(DragHandle::Entity { id: c, grab: v(1.0, 0.0) }, v(2.0, 0.0))]);
    assert!(r.is_solved());
    assert!((sk.radius_of_test(c) - 2.0).abs() < 1e-9);
    assert_eq!(r.dof, Some(1));
    sk.add_constraint(ConstraintKind::Radius { curve: c, value: 1.5 }).unwrap();
    sk.solve();
    sk.drag(&[(DragHandle::Entity { id: c, grab: v(1.5, 0.0) }, v(3.0, 0.0))]);
    assert!((sk.radius_of_test(c) - 1.5).abs() < 1e-9);
    // dragging a line translates it
    let mut sk = Sketch::new();
    let l = sk.add_line(v(0.0, 0.0), v(1.0, 0.0));
    sk.add_constraint(ConstraintKind::Horizontal { a: l, b: None }).unwrap();
    sk.drag(&[(DragHandle::Entity { id: l, grab: v(0.5, 0.0) }, v(0.5, 1.0))]);
    let Curve2::Line { a, b } = sk.curve(l).unwrap() else { panic!() };
    assert!((a - v(0.0, 1.0)).length() < 1e-9 && (b - v(1.0, 1.0)).length() < 1e-9);
}

trait RadiusTest {
    fn radius_of_test(&self, id: EntityId) -> f64;
}
impl RadiusTest for Sketch {
    fn radius_of_test(&self, id: EntityId) -> f64 {
        match self.curve(id).unwrap() {
            Curve2::Circle { radius, .. } | Curve2::Arc { radius, .. } => radius,
            _ => panic!(),
        }
    }
}

#[test]
fn solver_is_deterministic_and_minimal() {
    let build = || {
        let mut sk = Sketch::new();
        let r = sk.corner_rectangle(v(0.0, 0.0), v(2.0, 1.0));
        sk.add_constraint(ConstraintKind::Length { curve: r.curves[0], value: 3.0 }).unwrap();
        sk.add_constraint(ConstraintKind::Length { curve: r.curves[1], value: 2.0 }).unwrap();
        let c = sk.add_circle(v(1.0, 0.5), 0.3);
        sk.add_constraint(ConstraintKind::Tangent { a: r.curves[0], b: c }).unwrap();
        sk.add_constraint(ConstraintKind::Tangent { a: r.curves[3], b: c }).unwrap();
        sk
    };
    let mut s1 = build();
    let mut s2 = build();
    s1.solve();
    s2.solve();
    let j1 = serde_json::to_string(&s1).unwrap();
    let j2 = serde_json::to_string(&s2).unwrap();
    assert_eq!(j1, j2);
    // solving an already-solved sketch changes nothing
    let before = j1.clone();
    s1.solve();
    assert_eq!(serde_json::to_string(&s1).unwrap(), before);
    // minimal change: the bottom-left corner (shared by the fixed-length edges)
    // stays near where it was since nothing pulls it
    let p0 = s1.entities().find(|e| e.kind() == EntityKind::Point).unwrap().id;
    assert!(s1.point(p0).unwrap().length() < 1.0);
    let _ = PI;
}

#[test]
fn invalid_constraints_are_rejected() {
    let mut sk = Sketch::new();
    let l = sk.add_line(v(0.0, 0.0), v(1.0, 0.0));
    let p = sk.add_point(v(0.0, 1.0));
    let c = sk.add_circle(v(0.0, 0.0), 1.0);
    assert!(sk.add_constraint(ConstraintKind::Parallel { a: l, b: p }).is_err());
    assert!(sk.add_constraint(ConstraintKind::Radius { curve: l, value: 1.0 }).is_err());
    assert!(sk.add_constraint(ConstraintKind::Parallel { a: l, b: l }).is_err());
    assert!(sk.add_constraint(ConstraintKind::Angle { a: l, b: c, value: 1.0 }).is_err());
    assert!(sk.add_constraint(ConstraintKind::Coincident { a: p, b: EntityId(999) }).is_err());
    assert!(sk.add_constraint(ConstraintKind::Length { curve: l, value: f64::NAN }).is_err());
    // removing an entity removes dependent constraints
    sk.add_constraint(ConstraintKind::Coincident { a: p, b: c }).unwrap();
    sk.remove_entity(c);
    assert_eq!(sk.constraint_count(), 0);
    // removing a line removes its now-orphaned endpoints
    let before = sk.entity_count();
    let removed = sk.remove_entity(l);
    assert_eq!(removed.len(), 3);
    assert_eq!(sk.entity_count(), before - 3);
}

#[test]
fn large_dimension_changes_converge() {
    let mut sk = Sketch::new();
    let r = sk.corner_rectangle(v(0.0, 0.0), v(2.0, 1.0));
    sk.add_constraint(ConstraintKind::Fix { entity: r.points[0] }).unwrap();
    let w = sk.add_constraint(ConstraintKind::Length { curve: r.curves[0], value: 2.0 }).unwrap();
    let h = sk.add_constraint(ConstraintKind::Length { curve: r.curves[1], value: 1.0 }).unwrap();
    let c = sk.add_circle(v(1.0, 0.5), 0.3);
    sk.add_constraint(ConstraintKind::Tangent { a: r.curves[0], b: c }).unwrap();
    sk.add_constraint(ConstraintKind::Tangent { a: r.curves[3], b: c }).unwrap();
    let rd = sk.add_constraint(ConstraintKind::Radius { curve: c, value: 0.3 }).unwrap();
    solved(&mut sk);
    for (id, val) in [(w, 200.0), (h, 150.0), (rd, 40.0), (w, 0.5), (h, 0.01), (rd, 0.001), (w, 1e3)] {
        sk.set_dimension_value(id, val).unwrap();
        let rep = sk.solve();
        assert!(rep.is_solved(), "{id} -> {val}: {rep:?}");
        assert!((sk.measure(id).unwrap() - val).abs() < 1e-9 * val.max(1.0));
    }
    let mut sk = Sketch::new();
    let a = sk.add_line(v(0.0, 0.0), v(1.0, 0.0));
    let b = sk.add_line(v(0.0, 0.0), v(1.0, 1.0));
    sk.add_constraint(ConstraintKind::Fix { entity: a }).unwrap();
    let ang = sk.add_constraint(ConstraintKind::Angle { a, b, value: PI / 4.0 }).unwrap();
    for deg in [170.0, 5.0, 179.0, 1.0, 90.0] {
        sk.set_dimension_value(ang, f64::to_radians(deg)).unwrap();
        let rep = sk.solve();
        assert!(rep.is_solved(), "{deg}: {rep:?}");
        assert!((sk.measure(ang).unwrap() - f64::to_radians(deg)).abs() < 1e-9);
    }
}


/// asm-scissor-lift 264eb3 Sketch 1 (live solves it): an arc between two projected points, tangent to a line ending on
/// one of them and through a third, is one equation more than it has unknowns, met only as closely as the points lie
/// on one circle: within live's zero length (1e-8 m) it is solved, a micron off it can't be.
#[test]
fn an_arc_through_three_projected_points_tangent_to_a_line_solves_within_live_zero_length() {
    for (off, solves) in [(7e-10, true), (1e-6, false)] {
        let mut sk = Sketch::new();
        let r = 1e-3;
        let a = sk.use_external_point(v(-2.0 * r, 0.0));
        let start = sk.use_external_point(v(0.0, 0.0));
        let end = sk.use_external_point(v(r, r));
        let on = sk.use_external_point(v(0.0, r) + DVec2::from_angle(-PI / 4.0) * (r + off));
        let line = sk.add_entity(Geometry::Line { start: a, end: start }, false, false).unwrap();
        let center = sk.add_point(v(0.0, r));
        let arc = sk.add_arc_between(center, start, end).unwrap();
        sk.add_constraint(ConstraintKind::Tangent { a: arc, b: line }).unwrap();
        sk.add_constraint(ConstraintKind::Coincident { a: on, b: arc }).unwrap();
        let rep = sk.solve();
        assert_eq!(rep.is_solved(), solves, "{off}: {rep:?}");
    }
}

/// Live 1862 (SKETCH-REDUNDANT-SOLVES): a Ø10 circle Tangent to two
/// Horizontal lines and the lines' 10 mm Distance dimensioned too can't be
/// solved, in whatever order they were added; without the Distance it solves.
#[test]
fn a_dimension_the_tangencies_already_fix_over_defines() {
    for order in 0..4 {
        for with_distance in [true, false] {
            let mut sk = Sketch::new();
            let a = sk.add_line(v(0.0, 0.0), v(0.03, 0.0));
            let b = sk.add_line(v(0.0, 0.01), v(0.03, 0.01));
            let c = sk.add_circle(v(0.015, 0.005), 0.005);
            sk.add_constraint(ConstraintKind::Horizontal { a, b: None }).unwrap();
            sk.add_constraint(ConstraintKind::Horizontal { a: b, b: None }).unwrap();
            let mut adds = vec![
                ConstraintKind::Tangent { a, b: c },
                ConstraintKind::Tangent { a: b, b: c },
                ConstraintKind::Diameter { curve: c, value: 0.01 },
                ConstraintKind::Distance { a, b, value: 0.01, mode: DistanceMode::Minimum },
            ];
            if !with_distance {
                adds.pop();
            }
            let n = adds.len();
            adds.rotate_left(order % n);
            for k in adds {
                sk.add_constraint(k).unwrap();
            }
            let r = sk.solve();
            assert_eq!(r.is_solved(), !with_distance, "order {order}, distance {with_distance}: {:?}", r.status);
        }
    }
}

/// asm-welding-config 9c7704's Sketch 13 (live keeps it): an arc whose ends lie on two horizontal lines tangent to a
/// Ø15.875 circle, its centre level with the circle's, then Ø15.875 itself. The rest only leaves the ends' dx, which
/// the Ø takes to 0 at a singular point: not a dimension the rest already fixes, unlike live 1862's above.
#[test]
fn a_dimension_meeting_the_rest_at_a_singular_point_solves() {
    let mut sk = Sketch::new();
    let r = 0.0079375;
    let c1 = sk.add_point(v(0.0, 0.0));
    sk.add_constraint(ConstraintKind::Fix { entity: c1 }).unwrap();
    let circle = sk.add_circle_at(c1, r).unwrap();
    sk.add_constraint(ConstraintKind::Diameter { curve: circle, value: 2.0 * r }).unwrap();
    let (top, bottom) = (sk.add_point(v(-0.055, r)), sk.add_point(v(-0.055, -r)));
    let (t1, b1) = (sk.add_point(v(0.0, r)), sk.add_point(v(0.0, -r)));
    let l1 = sk.add_line_between(top, t1).unwrap();
    let l2 = sk.add_line_between(bottom, b1).unwrap();
    for l in [l1, l2] {
        sk.add_constraint(ConstraintKind::Horizontal { a: l, b: None }).unwrap();
        sk.add_constraint(ConstraintKind::Tangent { a: l, b: circle }).unwrap();
    }
    let c2 = sk.add_point(v(-0.055, 0.0));
    let arc = sk.add_arc_between(c2, top, bottom).unwrap();
    sk.add_constraint(ConstraintKind::Horizontal { a: c2, b: Some(c1) }).unwrap();
    solved(&mut sk);
    sk.add_constraint(ConstraintKind::Diameter { curve: arc, value: 2.0 * r }).unwrap();
    solved(&mut sk);
}

/// asm-suspension 995636's Sketch 4 (live): a hexagon side 8 mm inside an r22.25 rim, a minimum DISTANCE between them:
/// from the line out to the rim, r - d (ours took d - r, -8, and pulled the side 18.5 mm out).
#[test]
fn a_minimum_distance_from_a_line_inside_a_circle_is_to_its_rim() {
    let mut sk = Sketch::new();
    let c = sk.add_point(v(0.0, 0.0));
    sk.add_constraint(ConstraintKind::Fix { entity: c }).unwrap();
    let rim = sk.add_circle_at(c, 0.02225).unwrap();
    sk.add_constraint(ConstraintKind::Radius { curve: rim, value: 0.02225 }).unwrap();
    let side = sk.add_line(v(-0.0082, -0.01425), v(0.0082, -0.01425));
    sk.add_constraint(ConstraintKind::Horizontal { a: side, b: None }).unwrap();
    let d = sk.add_constraint(ConstraintKind::Distance { a: side, b: rim, value: 0.008, mode: DistanceMode::Minimum }).unwrap();
    solved(&mut sk);
    let Some(Curve2::Line { a, .. }) = sk.curve(side) else { panic!("a line") };
    assert!((a.y + 0.01425).abs() < 1e-9, "the side stays: {a}");
    assert!((sk.measure(d).unwrap() - 0.008).abs() < 1e-12);
}

#[test]
fn a_minimum_distance_between_overlapping_circles_is_their_overlap() {
    // c2-hunting-knife's Sketch 8 (live): two mirrored R60.65 arcs 108.8 mm apart, a 12.5 mm Distance between them
    // measured on the centre line where they overlap.
    let mut sk = Sketch::new();
    let (r, x) = (0.0606532, 0.0544032);
    let a = sk.add_circle(v(x, 0.0), r);
    let b = sk.add_circle(v(-x, 0.0), r);
    sk.add_constraint(ConstraintKind::Radius { curve: a, value: r }).unwrap();
    sk.add_constraint(ConstraintKind::Radius { curve: b, value: r }).unwrap();
    let d = sk.add_constraint(ConstraintKind::Distance { a, b, value: 0.0125, mode: DistanceMode::Minimum }).unwrap();
    solved(&mut sk);
    assert!((sk.measure(d).unwrap() - 0.0125).abs() < 1e-9);
    sk.set_dimension_value(d, 0.014).unwrap();
    solved(&mut sk);
    let ca = sk.measure_new(&ConstraintKind::Distance { a, b, value: 0.0, mode: DistanceMode::Center }).unwrap();
    assert!((ca - (2.0 * r - 0.014)).abs() < 1e-9, "{ca}");
    // Apart, the gap as before.
    let mut sk = Sketch::new();
    let a = sk.add_circle(v(0.0, 0.0), 1.0);
    let b = sk.add_circle(v(3.0, 0.0), 1.0);
    let d = sk.add_constraint(ConstraintKind::Distance { a, b, value: 1.0, mode: DistanceMode::Minimum }).unwrap();
    solved(&mut sk);
    assert!((sk.measure(d).unwrap() - 1.0).abs() < 1e-9);
}

/// Live's MIRROR of two lines (asm-pinslot's washer, Sketch 1): the lines mirrored about the axis, their ends free:
/// bottom x 2.65–4.75 at y 0.5 and top 2.65–5.0 at y −0.5 hold it as they are; a turn of one turns the other.
#[test]
fn mirrored_lines_hold_as_lines_with_their_ends_free() {
    let mut sk = Sketch::new();
    let axis = sk.add_line(v(0.0, 0.0), v(1.0, 0.0));
    sk.add_constraint(ConstraintKind::Fix { entity: axis }).unwrap();
    let a = sk.add_line(v(2.65, 0.5), v(4.75, 0.5));
    let b = sk.add_line(v(2.65, -0.5), v(5.0, -0.5));
    let c = sk.add_constraint(ConstraintKind::Symmetric { a, b, axis }).unwrap();
    sk.mirror_lines_only(c).unwrap();
    solved(&mut sk);
    let ends = |sk: &Sketch, l: EntityId| match sk.curve(l) {
        Some(Curve2::Line { a, b }) => (a, b),
        _ => panic!("a line"),
    };
    let (b0, b1) = ends(&sk, b);
    assert!((b0 - v(2.65, -0.5)).length() < 1e-9 && (b1 - v(5.0, -0.5)).length() < 1e-9, "the trimmed end stays: {b0} {b1}");
    let (_, a1) = ends(&sk, a);
    let a_end = sk.entity(a).and_then(|e| e.point_refs().get(1).copied()).unwrap();
    assert!(sk.drag(&[(DragHandle::Point(a_end), a1 + v(0.0, 0.5))]).is_solved());
    let ((a0, a1), (b0, b1)) = (ends(&sk, a), ends(&sk, b));
    let mirror = |p: DVec2| v(p.x, -p.y);
    let (da, db) = ((a1 - a0).normalize(), (b1 - b0).normalize());
    assert!(mirror(da).perp_dot(db).abs() < 1e-9, "directions mirrored: {da} {db}");
    assert!((mirror(b0) - a0).perp_dot(da).abs() < 1e-9, "b's line the mirror of a's: {a0} {a1} {b0} {b1}");
}

/// Live's MIRROR of two arcs (live2 b601 cc192-symmetric-arcs s58): the circle mirrored, its centre and radius, the
/// mirrored arc's ends kept at their angles: (25.0582, 3.1667)–(5.2319, 3.1667) about (15.1451, −0.5287) r 10.5795
/// goes to (24.7162, 0.184)–(5.0232, 0.184), off the axis the fixed arc's ends are on.
#[test]
fn mirrored_arcs_hold_as_circles_with_their_ends_free() {
    let mm = |x: f64, y: f64| v(x * 1e-3, y * 1e-3);
    let mut sk = Sketch::new();
    let axis = sk.add_line(mm(0.0, -9.7755), mm(0.0, 30.1525));
    sk.add_constraint(ConstraintKind::Fix { entity: axis }).unwrap();
    let a = sk.add_arc(mm(-14.8697, -3.4866), mm(-4.9566, 0.0), mm(-24.7829, 0.0));
    sk.add_constraint(ConstraintKind::Fix { entity: a }).unwrap();
    let b = sk.add_arc(mm(15.1451, -0.5287), mm(25.0582, 3.1667), mm(5.2319, 3.1667));
    let c = sk.add_constraint(ConstraintKind::Symmetric { a, b, axis }).unwrap();
    sk.mirror_lines_only(c).unwrap();
    solved(&mut sk);
    let Some(Curve2::Arc { center, radius, start_angle, end_angle }) = sk.curve(b) else { panic!("an arc") };
    let at = |t: f64| center + radius * DVec2::from_angle(t);
    let (start, end) = (at(start_angle), at(end_angle));
    let near = |p: DVec2, x: f64, y: f64| (p - mm(x, y)).length() < 2e-7;
    assert!(near(center, 14.8697, -3.4866), "{center}");
    assert!(near(start, 24.7162, 0.184) && near(end, 5.0232, 0.184), "{start} {end}");
}

/// An ellipse held only at its major axis ends (two points on it there, its centre and axis vertical) keeps its minor
/// radius: nothing constrains it (live c2-surf-workshop-knifehandle P4, two Pierces at helpParameters π and 2π:
/// centre −7.1249, major 20.6713 mm, minor 16.6299 kept).
#[test]
fn ellipse_held_at_its_major_ends_keeps_its_minor_radius() {
    let mut sk = Sketch::new();
    let e = sk.add_ellipse(v(0.0, -13.0092), v(0.0, 23.6416), 16.6299);
    let Some(Geometry::Ellipse { center, .. }) = sk.entity(e).map(|x| x.geometry.clone()) else { panic!() };
    let origin = sk.add_point(v(0.0, 0.0));
    sk.add_constraint(ConstraintKind::Fix { entity: origin }).unwrap();
    sk.add_constraint(ConstraintKind::Vertical { a: center, b: Some(origin) }).unwrap();
    sk.add_constraint(ConstraintKind::Vertical { a: e, b: None }).unwrap();
    for y in [13.5464, -27.7962] {
        let p = sk.add_point(v(0.0, y));
        sk.add_constraint(ConstraintKind::Fix { entity: p }).unwrap();
        sk.add_constraint(ConstraintKind::Coincident { a: p, b: e }).unwrap();
    }
    solved(&mut sk);
    let Some(Curve2::Ellipse { center, major, minor }) = sk.curve(e) else { panic!() };
    assert!((minor - 16.6299).abs() < 1e-9, "minor {minor}");
    assert!((center - v(0.0, -7.1249)).length() < 1e-9 && (major.length() - 20.6713).abs() < 1e-9, "{center} {major}");
}

/// Live (skasm spline-image-1125 (2), (5)): a spline's body drag bends it toward the pointer, it doesn't move whole
/// (nor stay put with its start held): every free point and both handles move, the held start stays; a Bezier's
/// control points all move, by their weight at the grab, across the drag only.
#[test]
fn a_splines_body_drag_bends_it_as_live() {
    let mm = |x: f64, y: f64| v(x / 1000.0, y / 1000.0);
    let mut sk = Sketch::new();
    let s = sk.add_fit_spline_with_handles(&[mm(0.0, 0.0), mm(30.0, 20.0), mm(60.0, 0.0), mm(90.0, 20.0)]).unwrap();
    let refs = sk.entity(s).unwrap().point_refs().to_vec();
    sk.add_constraint(ConstraintKind::Fix { entity: refs[0] }).unwrap();
    solved(&mut sk);
    let before: Vec<DVec2> = refs.iter().map(|p| sk.point(*p).unwrap()).collect();
    let (_, grab, _) = sk.curve(s).unwrap().closest(mm(46.0, 16.0));
    let to = grab + mm(0.0, 10.0);
    let r = sk.drag(&[(DragHandle::Entity { id: s, grab }, to)]);
    assert!(r.is_solved(), "{r:?}");
    let after: Vec<DVec2> = refs.iter().map(|p| sk.point(*p).unwrap()).collect();
    assert!((after[0] - before[0]).length() < 1e-12, "the held start stays");
    assert!(after.iter().zip(&before).skip(1).all(|(a, b)| (*a - *b).length() > 1e-5), "every free point and handle moves: {before:?} -> {after:?}");
    assert!(sk.curve(s).unwrap().closest(to).2 < 5e-4, "the curve follows the pointer");
    // A Bezier: the control points' moves follow their Bernstein weights at the grab, x untouched.
    let mut sk = Sketch::new();
    let b = sk.add_bspline(&[mm(0.0, -30.0), mm(20.0, 0.0), mm(40.0, -30.0), mm(60.0, -10.0)], 3).unwrap();
    let ctrl = sk.entity(b).unwrap().point_refs().to_vec();
    solved(&mut sk);
    let before: Vec<DVec2> = ctrl.iter().map(|p| sk.point(*p).unwrap()).collect();
    let (u, grab, _) = sk.curve(b).unwrap().closest(mm(28.5, -16.0));
    sk.drag(&[(DragHandle::Entity { id: b, grab }, grab + mm(0.0, 10.0))]);
    let d: Vec<DVec2> = ctrl.iter().zip(&before).map(|(p, q)| sk.point(*p).unwrap() - *q).collect();
    assert!(d.iter().all(|d| d.x.abs() < 1e-9 && d.y > 1e-4), "{d:?}");
    let w = [(1.0 - u).powi(3), 3.0 * u * (1.0 - u).powi(2), 3.0 * u * u * (1.0 - u), u.powi(3)];
    let near = |i: usize| ((d[i].y / d[3].y) / (w[i] / w[3]) - 1.0).abs() < 0.02;
    assert!(near(0) && near(1) && near(2), "{d:?} {w:?}");
}

/// Live skasm/pierce (11-17): a spline crossing the sketch plane at (25, 0); Pierce with a circle's centre (r 3, at
/// (22, 4)) puts the centre on (25, 0), r unchanged.
#[test]
fn pierce_with_a_circles_centre_puts_it_on_the_pierce_point() {
    let mut sk = Sketch::new();
    let at = sk.use_external_point(v(25.0, 0.0));
    let c = sk.add_circle(v(22.0, 4.0), 3.0);
    let centre = sk.entity(c).and_then(|e| e.center()).unwrap();
    sk.add_constraint(ConstraintKind::Pierce { point: centre, target: at }).unwrap();
    solved(&mut sk);
    let Some(Curve2::Circle { center, radius }) = sk.curve(c) else { panic!("circle") };
    assert!((center - v(25.0, 0.0)).length() < 1e-9 && (radius - 3.0).abs() < 1e-9, "{center} r {radius}");
}

/// Live skasm/pierce (11-17): Pierce with a free curve slides it the shortest way through the pierce point (25, 0),
/// keeping its shape: a circle r 3 at (22, 4) to (23.2, 2.4), a line (16, 5)-(28, 9) to start at (18.4, -2.2).
#[test]
fn pierce_with_a_free_curve_slides_it_onto_the_pierce_point() {
    let mut sk = Sketch::new();
    let at = sk.use_external_point(v(25.0, 0.0));
    let c = sk.add_circle(v(22.0, 4.0), 3.0);
    sk.add_constraint(ConstraintKind::Pierce { point: c, target: at }).unwrap();
    solved(&mut sk);
    let Some(Curve2::Circle { center, radius }) = sk.curve(c) else { panic!("circle") };
    assert!((center - v(23.2, 2.4)).length() < 1e-9 && (radius - 3.0).abs() < 1e-9, "{center} r {radius}");

    let mut sk = Sketch::new();
    let at = sk.use_external_point(v(25.0, 0.0));
    let l = sk.add_line(v(16.0, 5.0), v(28.0, 9.0));
    sk.add_constraint(ConstraintKind::Pierce { point: l, target: at }).unwrap();
    solved(&mut sk);
    let Some(Curve2::Line { a, b }) = sk.curve(l) else { panic!("line") };
    assert!((a - v(18.4, -2.2)).length() < 1e-9 && (b - a - v(12.0, 4.0)).length() < 1e-9, "{a} {b}");
}

/// Live used22-dim-own-to-used s26: a line 10.04 over one taken with Use, the distance set to 8, moves over as it is; from a
/// part's edge named by the dimension alone, the same line scales (ev1213-face-sketch-dimension-circle-centre-to-model-edge).
#[test]
fn a_distance_to_a_used_line_moves_the_line_and_keeps_its_length() {
    for named_only in [false, true] {
        let mut sk = Sketch::new();
        let used = sk.add_line(v(0.0, 0.0), v(0.04, 0.0));
        sk.set_external(used, true).unwrap();
        sk.set_reference_only(used, named_only).unwrap();
        let l = sk.add_line(v(0.0101, 0.01004), v(0.03, 0.01004));
        sk.add_constraint(ConstraintKind::Horizontal { a: l, b: None }).unwrap();
        let d = sk.add_constraint(ConstraintKind::Distance { a: used, b: l, value: 0.008, mode: DistanceMode::Center }).unwrap();
        assert_eq!(sk.scale_for_edit(d), named_only);
        let opts = sk.dimension_edit_options(d);
        assert!(sk.solve_with(&opts).is_solved());
        let (a, b) = sk.endpoints(l).unwrap();
        let (a, b) = (sk.point(a).unwrap(), sk.point(b).unwrap());
        let length = if named_only { 0.0199 * 0.008 / 0.01004 } else { 0.0199 };
        assert!((a.y - 0.008).abs() < 1e-9 && (b.y - 0.008).abs() < 1e-9 && (b.x - a.x - length).abs() < 1e-9, "named only {named_only}: {a} {b}");
    }
}

/// Live sketch-hover-over-a s18: Fix pins a line, not its ends; its length set to 30 grows it about its midpoint.
#[test]
fn a_fixed_lines_new_length_keeps_its_midpoint() {
    let mut sk = Sketch::new();
    let l = sk.add_line(v(0.04, -0.02), v(0.06, -0.02));
    sk.add_constraint(ConstraintKind::Horizontal { a: l, b: None }).unwrap();
    sk.add_constraint(ConstraintKind::Fix { entity: l }).unwrap();
    let len = sk.add_constraint(ConstraintKind::Length { curve: l, value: 0.03 }).unwrap();
    assert!(sk.scale_for_edit(len));
    let opts = sk.dimension_edit_options(len);
    assert!(sk.solve_with(&opts).is_solved());
    let (a, b) = sk.endpoints(l).unwrap();
    let (a, b) = (sk.point(a).unwrap(), sk.point(b).unwrap());
    assert!((a - v(0.035, -0.02)).length() < 1e-9 && (b - v(0.065, -0.02)).length() < 1e-9, "{a} {b}");
}

/// Live cc184-tangent-circle-inside / -arcs: Tangent slides the free second circle or arc along the line of centres to
/// the nearer tangency, its radius kept; the first stays.
#[test]
fn tangent_slides_the_second_round_to_touch_keeping_its_radius() {
    let mut sk = Sketch::new();
    let big = sk.add_circle(v(0.0, 0.0), 15.1457);
    let small = sk.add_circle(v(5.2319, 3.1667), 3.8551);
    sk.add_constraint(ConstraintKind::Tangent { a: big, b: small }).unwrap();
    let Some(Curve2::Circle { center, radius }) = sk.curve(small) else { panic!("circle") };
    assert!((center - v(9.6591, 5.8463)).length() < 1e-3 && (radius - 3.8551).abs() < 1e-9, "inside, moved out: {center} {radius}");
    let mut sk = Sketch::new();
    let first = sk.add_arc(v(10.0508, -5.0529), v(20.1017, 0.0), v(0.0, 0.0));
    let second = sk.add_arc(v(40.0656, 1.6204), v(50.1165, 5.0943), v(30.0148, 5.0943));
    sk.add_constraint(ConstraintKind::Tangent { a: first, b: second }).unwrap();
    let (Some(Curve2::Arc { center: c1, .. }), Some(Curve2::Arc { center, radius, .. })) = (sk.curve(first), sk.curve(second)) else { panic!("arcs") };
    assert!((c1 - v(10.0508, -5.0529)).length() < 1e-9, "the first stays: {c1}");
    assert!((center - v(31.4129, -0.3034)).length() < 2e-3 && (radius - 10.6342).abs() < 1e-3, "moved in to touch: {center} {radius}");
}

/// Live cn180-coincident-point-line: a lone point made coincident with a line drops onto it by its perpendicular foot,
/// the line staying.
#[test]
fn a_lone_point_coincident_with_a_line_drops_onto_it() {
    let mut sk = Sketch::new();
    let pt = sk.add_point(v(15.1451, 12.2538));
    let l = sk.add_line(v(0.0, -9.7755), v(40.2033, 0.0));
    sk.add_constraint(ConstraintKind::Coincident { a: pt, b: l }).unwrap();
    assert!((sk.point(pt).unwrap() - v(19.3571, -5.0688)).length() < 1e-3, "{}", sk.point(pt).unwrap());
    let Some(Curve2::Line { a, b }) = sk.curve(l) else { panic!("line") };
    assert!((a - v(0.0, -9.7755)).length() < 1e-9 && (b - v(40.2033, 0.0)).length() < 1e-9, "the line stays: {a} {b}");
}

/// Live cn180-tangent-circle-line / -line-circle: a circle whose centre sits on the Origin takes the radius that
/// reaches the line, in either pick order; the line stays.
#[test]
fn tangent_grows_a_circle_held_at_its_centre_to_the_line() {
    for circle_first in [true, false] {
        let mut sk = Sketch::new();
        let origin = sk.use_external_point(v(0.0, 0.0));
        let c = sk.add_circle(v(0.0, 0.0), 10.1894);
        let centre = sk.entity(c).unwrap().center().unwrap();
        sk.add_constraint(ConstraintKind::Coincident { a: centre, b: origin }).unwrap();
        let l = sk.add_line(v(20.1017, -9.7755), v(30.0148, 20.2393));
        let (a, b) = if circle_first { (c, l) } else { (l, c) };
        sk.add_constraint(ConstraintKind::Tangent { a, b }).unwrap();
        let Some(Curve2::Circle { center, radius }) = sk.curve(c) else { panic!("circle") };
        assert!(center.length() < 1e-9 && (radius - 22.1533).abs() < 1e-3, "circle first {circle_first}: {center} {radius}");
    }
}

/// Live pg164-ipoly-delete-side: a polygon's first side deleted, its circular pattern stays on the other sides.
#[test]
fn a_polygons_seed_side_deleted_keeps_the_pattern() {
    let mut sk = Sketch::new();
    let ids = sk.polygon(v(0.0, 0.0), v(0.04, 0.0), 6, true).unwrap();
    solved(&mut sk);
    sk.remove_entity(ids.curves[0]);
    let links: Vec<_> = sk.constraints().filter_map(|c| match c.kind { ConstraintKind::CircularPatternLink { seed, inst, center, angle } => Some((seed, inst, center, angle)), _ => None }).collect();
    assert_eq!(links.len(), 8);
    solved(&mut sk);
    for (seed, inst, center, angle) in links {
        let (s, i, c) = (sk.point(seed).unwrap(), sk.point(inst).unwrap(), sk.point(center).unwrap());
        assert!((c + DVec2::from_angle(angle).rotate(s - c) - i).length() < 1e-9, "{s} {i} {angle}");
    }
}

/// Live cc192-tangent-ellipse-circle: a circle straight above an ellipse made Tangent to it drops onto its top, the
/// ellipse and the radius kept; an arc inside an ellipse touches it from within.
#[test]
fn a_circle_tangent_to_an_ellipse_touches_it() {
    let mm = |x: f64, y: f64| v(x * 1e-3, y * 1e-3);
    let mut sk = Sketch::new();
    let e = sk.add_ellipse(mm(20.1, 15.0), mm(15.15, 0.0), 7.16e-3);
    let c = sk.add_circle(mm(20.1, 40.07), 4.96e-3);
    let before = solved(&mut sk).dof.unwrap();
    sk.add_constraint(ConstraintKind::Tangent { a: c, b: e }).unwrap();
    let r = solved(&mut sk);
    assert_eq!(r.dof, Some(before - 1));
    let Some(Curve2::Circle { center, radius }) = sk.curve(c) else { panic!("the circle") };
    let Some(Curve2::Ellipse { center: ec, major, minor }) = sk.curve(e) else { panic!("the ellipse") };
    eprintln!("circle {center:?} r {radius} ellipse {ec:?} {major:?} {minor}");
    assert!((center.x - ec.x).abs() < 1e-7 && (center.y - (ec.y + minor + radius)).abs() < 1e-7, "on the top: {center:?} {ec:?}");
    let mut sk = Sketch::new();
    let e = sk.add_ellipse(mm(0.0, 0.0), mm(20.0, 0.0), 10e-3);
    let a = sk.add_arc(mm(8.0, 2.0), mm(12.0, 2.0), mm(8.0, 6.0));
    sk.add_constraint(ConstraintKind::Tangent { a: e, b: a }).unwrap();
    solved(&mut sk);
    let Some(Curve2::Arc { center, radius, .. }) = sk.curve(a) else { panic!("the arc") };
    let near = sk.curve(e).unwrap().closest(center).1;
    assert!(((near - center).length() - radius).abs() < 1e-9 && center.length() < 15e-3, "touches from within: {center:?} {radius}");
}

/// Live ea167-drag-top s30 and pg164-ellarc-drag-end s30: an end of an elliptical arc on one of its axes, dragged past
/// its place or back along the axis, changes that axis's radius; the centre, the other radius and the other end stay.
#[test]
fn an_elliptical_arcs_end_on_an_axis_drags_that_radius() {
    let (a, b) = (20.1017e-3, 8.1233e-3);
    for (top, to, radii) in [(true, v(0.0, 14.1813e-3), (a, 14.1813e-3)), (true, v(0.0, 5e-3), (a, 5e-3)), (false, v(-13.7683e-3, 6e-3), (13.7683e-3, b))] {
        let mut sk = Sketch::new();
        let e = sk.add_elliptical_arc(v(0.0, 0.0), v(a, 0.0), b, PI / 2.0, PI);
        let Geometry::EllipticalArc { center, start, end, .. } = sk.entity(e).unwrap().geometry else { panic!() };
        sk.add_constraint(ConstraintKind::Fix { entity: center }).unwrap();
        sk.add_constraint(ConstraintKind::Horizontal { a: e, b: None }).unwrap();
        sk.add_constraint(ConstraintKind::Horizontal { a: end, b: Some(center) }).unwrap();
        sk.add_constraint(ConstraintKind::Vertical { a: start, b: Some(center) }).unwrap();
        solved(&mut sk);
        let (p, other) = if top { (start, end) } else { (end, start) };
        let (from, still) = (sk.point(p).unwrap(), sk.point(other).unwrap());
        let h = |t| [(DragHandle::Point(p), t)];
        let origin = sk.begin_drag(&h(from)).then(|| sk.clone());
        for k in 1..=16 {
            if let Some(o) = &origin {
                sk.restore_geometry(o);
            }
            assert!(sk.drag(&h(from + (to - from) * (k as f64 / 16.0))).is_solved(), "step {k}");
        }
        let Geometry::EllipticalArc { major, minor, .. } = sk.entity(e).unwrap().geometry else { panic!() };
        assert!((major.length() - radii.0).abs() < 1e-8 && (minor - radii.1).abs() < 1e-8, "top {top}: {} x {minor}, not {radii:?}", major.length());
        assert!((sk.point(other).unwrap() - still).length() < 1e-8 && sk.point(center).unwrap().length() < 1e-9, "top {top}");
    }
}

/// Live ea167-drag-rim s30: an elliptical arc's upper-left quarter (centre on the origin, axis HORIZONTAL, start VERTICAL
/// and end HORIZONTAL with the centre) dragged by its rim from (-14.2, 5.74) to (-18, 9) grows both radii (26.19 and
/// 12.52) through the pointer; the centre and the quarter span stay. (Before, the body drag tried to translate it and,
/// its centre held, nothing moved.)
#[test]
fn an_elliptical_arcs_rim_drag_grows_it_through_the_pointer() {
    let mut sk = Sketch::new();
    let e = sk.add_elliptical_arc(v(0.0, 0.0), v(20.1017e-3, 0.0), 8.1233e-3, PI / 2.0, PI);
    let Geometry::EllipticalArc { center, start, end, .. } = sk.entity(e).unwrap().geometry else { panic!() };
    sk.add_constraint(ConstraintKind::Fix { entity: center }).unwrap();
    sk.add_constraint(ConstraintKind::Horizontal { a: e, b: None }).unwrap();
    sk.add_constraint(ConstraintKind::Horizontal { a: end, b: Some(center) }).unwrap();
    sk.add_constraint(ConstraintKind::Vertical { a: start, b: Some(center) }).unwrap();
    solved(&mut sk);
    let (grab, to) = (v(-14.2e-3, 5.74e-3), v(-18e-3, 9e-3));
    let h = |t| [(DragHandle::Entity { id: e, grab }, t)];
    let origin = sk.begin_drag(&h(grab)).then(|| sk.clone());
    let mut last = None;
    for k in 1..=16 {
        if let Some(o) = &origin {
            sk.restore_geometry(o);
        }
        let r = sk.drag(&h(grab + (to - grab) * (k as f64 / 16.0)));
        assert!(r.is_solved(), "step {k}");
        last = Some(r);
    }
    let Geometry::EllipticalArc { major, minor, .. } = sk.entity(e).unwrap().geometry else { panic!() };
    let (s, n) = (sk.point(start).unwrap(), sk.point(end).unwrap());
    let on = (to.x / major.length()).powi(2) + (to.y / minor).powi(2);
    assert!(last.is_some_and(|r| r.drag_solved) && (on - 1.0).abs() < 1e-3, "major {major} minor {minor}");
    // (The grabbed point's place round it kept, 45 deg: 25.46 x 12.73; live's 26.19 x 12.52 came from its pixel press.)
    assert!((major.length() - 25.459e-3).abs() < 1e-5 && (minor - 12.726e-3).abs() < 1e-5, "major {major} minor {minor}");
    assert!(s.x.abs() < 1e-9 && (s.y - minor).abs() < 1e-9 && n.y.abs() < 1e-9 && (n.x + major.length()).abs() < 1e-9, "start {s} end {n}");
}

/// Live2 hm1226-tie-perpadd, -perpthird and -perpfar, two takes each: a level line drawn first, a slanted one with its foot
/// on a third line, made Perpendicular; whichever is picked first, the level line stays and every line keeps its length.
#[test]
fn a_line_whose_foot_is_on_a_third_turns_onto_a_perpendicular_as_live() {
    type Line = [(f64, f64); 2];
    enum Tie { On, End, OnLevel, Middle, Tied }
    let slanted: Line = [(17.0726, 11.1523), (19.5509, 23.2684)];
    let leaning: Line = [(27.2611, 3.1667), (9.087, 15.0074)];
    let cells: [(&str, Tie, Line, Line, Line, Line); 5] = [
        ("free third line", Tie::On, [(12.1161, 9.2247), (32.2177, 17.2103)], [(17.0584, 11.1881), (19.5509, 23.2684)], [(10.9597, 8.4355), (29.033, 20.3184)], [(15.4033, 11.3571), (15.4033, 23.6918)]),
        ("end to end", Tie::End, [(1.1015, 17.2103), (17.0726, 11.1523)], slanted, [(1.1015, 17.2103), (17.0726, 11.1523)], [(17.0726, 11.1523), (17.0726, 23.5192)]),
        ("Horizontal", Tie::OnLevel, [(10.1885, 11.1523), (34.1453, 11.1523)], slanted, [(8.5551, 11.3176), (32.5119, 11.3176)], [(15.4392, 11.3176), (15.4392, 23.6846)]),
        ("its middle, tied to the level line", Tie::Middle, leaning, [(18.1741, 9.0871), (18.7248, 22.4423)], leaning, [(18.1741, 9.0871), (18.1741, 22.4536)]),
        ("tied to the level line", Tie::Tied, leaning, [(21.7577, 6.7523), (24.2321, 18.8625)], leaning, [(21.7577, 6.7523), (21.7577, 19.1127)]),
    ];
    for (name, tie, third, partner, third_to, partner_to) in cells {
        for level_first in [true, false] {
            let mut sk = Sketch::new();
            let mut add = |l: Line| sk.add_line(v(l[0].0, l[0].1), v(l[1].0, l[1].1));
            let (level, o, t) = (add([(5.2319, 3.1667), (30.0148, 3.1667)]), add(third), add(partner));
            let ((os, oe), (foot, _)) = (sk.endpoints(o).unwrap(), sk.endpoints(t).unwrap());
            match tie {
                Tie::End => sk.add_constraint(ConstraintKind::Coincident { a: foot, b: oe }).unwrap(),
                Tie::Middle => sk.add_constraint(ConstraintKind::Midpoint { point: foot, curve: o }).unwrap(),
                _ => sk.add_constraint(ConstraintKind::Coincident { a: foot, b: o }).unwrap(),
            };
            if matches!(tie, Tie::OnLevel) {
                sk.add_constraint(ConstraintKind::Horizontal { a: o, b: None }).unwrap();
            }
            if matches!(tie, Tie::Middle | Tie::Tied) {
                sk.add_constraint(ConstraintKind::Coincident { a: os, b: level }).unwrap();
            }
            sk.solve();
            let (a, b) = if level_first { (level, t) } else { (t, level) };
            sk.add_constraint(ConstraintKind::Perpendicular { a, b }).unwrap();
            assert!(sk.solve_with(&SolveOptions { constructive: true, ..Default::default() }).is_solved(), "{name}");
            for (line, want) in [(level, [(5.2319, 3.1667), (30.0148, 3.1667)]), (o, third_to), (t, partner_to)] {
                let (p, q) = sk.endpoints(line).unwrap();
                for (p, w) in [p, q].into_iter().zip(want) {
                    let at = sk.point(p).unwrap();
                    assert!((at - v(w.0, w.1)).length() < 2e-3, "{name}, level first {level_first}: {at:?}, live {w:?}");
                }
            }
        }
    }
}
