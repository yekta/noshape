use noshape_sketch::*;
use std::f64::consts::PI;

fn v(x: f64, y: f64) -> DVec2 {
    DVec2::new(x, y)
}

#[test]
fn corner_rectangle_dims_fix_fully_constrained() {
    let mut sk = Sketch::new();
    let r = sk.corner_rectangle(v(0.0, 0.0), v(2.0, 1.0));
    sk.add_constraint(ConstraintKind::Fix { entity: r.points[0] }).unwrap();
    sk.add_constraint(ConstraintKind::Length { curve: r.curves[0], value: 3.0 }).unwrap();
    let h = sk.add_constraint(ConstraintKind::Length { curve: r.curves[1], value: 1.5 }).unwrap();
    let rep = sk.solve();
    assert!(rep.is_solved());
    assert_eq!(rep.dof, Some(0));
    for c in &r.curves {
        assert_eq!(rep.state(*c), Some(ConstraintState::FullyConstrained));
    }
    sk.remove_constraint(h).unwrap();
    let rep = sk.solve();
    assert_eq!(rep.dof, Some(1));
    // the top edge moves; the bottom and the vertical edges stay (the vertical ones' top ends only slide along them:
    // live colours a line by the line itself, behaviours "sketch snapping and hover")
    assert_eq!(rep.state(r.curves[0]), Some(ConstraintState::FullyConstrained));
    assert_eq!(rep.state(r.curves[2]), Some(ConstraintState::UnderConstrained));
    assert_eq!(rep.state(r.curves[1]), Some(ConstraintState::FullyConstrained));
    assert_eq!(rep.state(r.curves[3]), Some(ConstraintState::FullyConstrained));
    // regions
    assert_eq!(sk.regions().len(), 1);
}

#[test]
fn rectangle_variants_dof() {
    let mut sk = Sketch::new();
    let r = sk.center_rectangle(v(0.0, 0.0), v(2.0, 1.0));
    let rep = sk.solve();
    assert!(rep.is_solved());
    assert_eq!(rep.dof, Some(4));
    assert_eq!(sk.regions().len(), 1);
    assert!((sk.regions()[0].area() - 8.0).abs() < 1e-9);
    let _ = r;

    let mut sk = Sketch::new();
    let r = sk.three_point_rectangle(v(0.0, 0.0), v(2.0, 1.0), v(0.0, 3.0)).unwrap();
    let rep = sk.solve();
    assert!(rep.is_solved());
    assert_eq!(rep.dof, Some(5));
    // drag a corner: stays a rectangle
    let rep = sk.drag(&[(DragHandle::Point(r.points[2]), v(3.0, 4.0))]);
    assert!(rep.is_solved());
    let p: Vec<DVec2> = r.points.iter().map(|id| sk.point(*id).unwrap()).collect();
    assert!((p[1] - p[0]).dot(p[2] - p[1]).abs() < 1e-8);
    assert!(((p[1] - p[0]) - (p[2] - p[3])).length() < 1e-8);

    let mut sk = Sketch::new();
    sk.aligned_rectangle(v(1.0, 1.0), v(2.0, 2.0), v(1.0, 3.0)).unwrap();
    let rep = sk.solve();
    assert!(rep.is_solved());
    assert_eq!(rep.dof, Some(5));
}

#[test]
fn polygons_and_slot() {
    for on_vertex in [true, false] {
        for n in [3, 4, 6] {
            let mut sk = Sketch::new();
            let p = sk.polygon(v(0.0, 0.0), v(1.0, 0.0), n, on_vertex).unwrap();
            let rep = sk.solve();
            assert!(rep.is_solved(), "{rep:?}");
            assert_eq!(rep.dof, Some(4), "n={n} on_vertex={on_vertex} {rep:?}");
            let regions = sk.regions();
            assert_eq!(regions.len(), 1);
            let big_r = if on_vertex { 1.0 } else { 1.0 / (PI / n as f64).cos() };
            let area = 0.5 * n as f64 * big_r * big_r * (2.0 * PI / n as f64).sin();
            assert!((regions[0].area() - area).abs() < 1e-9);
            let _ = p;
            // Live (2496): one CIRCULAR_PATTERN, the corners snap1 / snap2, and the circle's ties: Inscribed TANGENT +
            // MIDPOINT on the seed, Circumscribed the seed's end COINCIDENT on the circle.
            let kinds: Vec<&str> = sk.constraints().filter(|c| !matches!(c.kind, ConstraintKind::CircularPatternLink { .. })).map(|c| c.kind.name()).collect();
            let want: &[&str] = if on_vertex { &["Coincident", "Coincident", "Coincident"] } else { &["Coincident", "Coincident", "Tangent", "Midpoint"] };
            let mut sorted = kinds.clone();
            sorted.sort();
            let mut w = want.to_vec();
            w.sort();
            assert_eq!(sorted, w, "n={n} on_vertex={on_vertex}");
            let links: Vec<_> = sk.constraints().filter(|c| matches!(c.kind, ConstraintKind::CircularPatternLink { .. })).map(|c| c.id).collect();
            assert_eq!(sk.constraint_group(links[0]), links, "one pattern");
        }
    }
    let mut sk = Sketch::new();
    let s = sk.straight_slot(v(0.0, 0.0), v(4.0, 0.0), 2.0).unwrap();
    let rep = sk.solve();
    assert!(rep.is_solved(), "{rep:?}");
    assert_eq!(rep.dof, Some(5));
    let reg = sk.regions();
    assert_eq!(reg.len(), 1);
    assert!((reg[0].area() - (8.0 + PI)).abs() < 1e-9);
    // change width through a radius dimension
    sk.add_constraint(ConstraintKind::Radius { curve: s.curves[1], value: 0.5 }).unwrap();
    let rep = sk.solve();
    assert!(rep.is_solved(), "{rep:?}");
    let reg = sk.regions();
    assert!((reg[0].area() - (4.0 + PI * 0.25)).abs() < 1e-6, "{}", reg[0].area());
}

#[test]
fn arcs_and_circles() {
    let mut sk = Sketch::new();
    let a = sk.three_point_arc(v(1.0, 0.0), v(0.0, 1.0), v(-1.0, 0.0)).unwrap();
    match sk.curve(a).unwrap() {
        Curve2::Arc { center, radius, start_angle, end_angle } => {
            assert!(center.length() < 1e-12);
            assert!((radius - 1.0).abs() < 1e-12);
            assert!((end_angle - start_angle - PI).abs() < 1e-12);
        }
        _ => panic!(),
    }
    // clockwise 3-point arc gets reversed into a CCW arc through the mid point
    let b = sk.three_point_arc(v(-1.0, 0.0), v(0.0, 1.0), v(1.0, 0.0)).unwrap();
    let cb = sk.curve(b).unwrap();
    assert!(cb.distance(v(0.0, 1.0)) < 1e-12);
    let c = sk.three_point_circle(v(1.0, 0.0), v(0.0, 1.0), v(-1.0, 0.0)).unwrap();
    assert!(matches!(sk.curve(c).unwrap(), Curve2::Circle { radius, .. } if (radius - 1.0).abs() < 1e-12));

    // tangent arc continuing a line
    let mut sk = Sketch::new();
    let l = sk.add_line(v(0.0, 0.0), v(2.0, 0.0));
    let (_, e) = sk.endpoints(l).unwrap();
    let t = sk.tangent_arc(e, v(2.0, 2.0)).unwrap();
    let rep = sk.solve();
    assert!(rep.is_solved());
    match sk.curve(t.curves[0]).unwrap() {
        Curve2::Arc { center, radius, .. } => {
            assert!((center - v(2.0, 1.0)).length() < 1e-9);
            assert!((radius - 1.0).abs() < 1e-9);
        }
        _ => panic!(),
    }
    assert!(!sk.entity(t.curves[0]).unwrap().clockwise, "counter-clockwise from the line's end");
    // From the line's start, curving up: swept clockwise, stored so (live sketch-tangent-arc-from-line-start s10).
    let (s, _) = sk.endpoints(l).unwrap();
    let back = sk.tangent_arc(s, v(-1.0, 1.0)).unwrap();
    assert!(sk.entity(back.curves[0]).unwrap().clockwise);
    let cp = sk.center_point_arc(v(0.0, 0.0), v(1.0, 0.0), v(0.0, 1.0), false);
    match sk.curve(cp).unwrap() {
        Curve2::Arc { start_angle, end_angle, .. } => assert!((end_angle - start_angle - 1.5 * PI).abs() < 1e-9),
        _ => panic!(),
    }
}

/// Live (behaviours "spec: skasm sketch tools"): the corner rectangle's
/// Horizontal is on the edge at the second click's y, its Perpendicular
/// between that edge and the one at the first click's x.
#[test]
fn corner_rectangle_constraints_follow_the_click_order() {
    let mut sk = Sketch::new();
    let r = sk.corner_rectangle(v(0.0, 1.0), v(2.0, 0.0));
    let at_y = |sk: &Sketch, y: f64| r.curves.iter().copied().find(|c| matches!(sk.curve(*c), Some(Curve2::Line { a, b }) if (a.y - y).abs() < 1e-12 && (b.y - y).abs() < 1e-12)).unwrap();
    let at_x = |sk: &Sketch, x: f64| r.curves.iter().copied().find(|c| matches!(sk.curve(*c), Some(Curve2::Line { a, b }) if (a.x - x).abs() < 1e-12 && (b.x - x).abs() < 1e-12)).unwrap();
    let (top, left) = (at_y(&sk, 0.0), at_x(&sk, 0.0));
    assert!(sk.constraints().any(|c| c.kind == ConstraintKind::Horizontal { a: top, b: None }));
    assert!(sk.constraints().any(|c| c.kind == ConstraintKind::Perpendicular { a: top, b: left }));
    assert_eq!(sk.solve().dof, Some(4));
}

/// Live (behaviours "spec: skasm sketch tools", clicks upper left then lower right): every edge runs from the first
/// click's side to the second's, bottom and top (+1, 0), left and right (0, -1).
#[test]
fn corner_rectangle_edges_run_from_the_first_click() {
    let mut sk = Sketch::new();
    let r = sk.corner_rectangle(v(0.0, 1.0), v(2.0, 0.0));
    for c in r.curves {
        let Some(Curve2::Line { a, b }) = sk.curve(c) else { panic!("not a line") };
        let d = (b - a).normalize();
        assert!(d == v(1.0, 0.0) || d == v(0.0, -1.0), "edge {a} -> {b}");
    }
}

/// A center point rectangle's point-to-point midpoints survive a save and
/// load (the document stores the sketch as JSON).
#[test]
fn center_rectangle_round_trips() {
    let mut sk = Sketch::new();
    sk.center_rectangle(v(1.0, 1.0), v(3.0, 2.0));
    let back: Sketch = serde_json::from_str(&serde_json::to_string(&sk).unwrap()).unwrap();
    let mids = |s: &Sketch| s.constraints().filter(|c| matches!(c.kind, ConstraintKind::MidpointOf { .. })).count();
    assert_eq!(mids(&back), 2);
    let mut back = back;
    let rep = back.solve();
    assert!(rep.is_solved() && rep.dof == Some(4), "{rep:?}");
}

/// Live2 pg164-centre-drag-1211: an Inscribed hexagon's centre dragged lands at the pointer, the rotation kept, its
/// circumradius the new centre's distance to the old third vertex (9 takes, 5, 15 or 60 moves alike).
#[test]
fn a_polygons_dragged_centre_sizes_it_through_its_old_third_vertex() {
    let mm = |x: f64, y: f64| v(x, y) * 1e-3;
    let mut sk = Sketch::new();
    let p = sk.polygon(mm(20.1017, 10.0508), mm(30.0148, 10.0508), 6, false).unwrap();
    let (m, cp, circle, seed) = (p.points[0], *p.points.last().unwrap(), p.construction[0], p.curves[0]);
    sk.add_constraint(ConstraintKind::Horizontal { a: cp, b: Some(m) }).unwrap();
    assert!(sk.solve().is_solved());
    // Target centre: circle r, the seed's start after (mm).
    for (to, r, v0) in [((30.0148, 10.0508), 13.1139, (43.1287, 2.4795)), ((20.1017, 20.2393), 1.0896, (21.1913, 19.6102)), ((25.0582, 15.0074), 7.0723, (32.1305, 10.9242))] {
        let mut s = sk.clone();
        let h = [(DragHandle::Point(cp), mm(to.0, to.1))];
        s.begin_drag(&h);
        assert!(s.drag(&h).drag_solved, "{to:?}");
        let Some(Geometry::Circle { radius, .. }) = s.entity(circle).map(|e| &e.geometry) else { panic!() };
        let start = s.point(s.endpoints(seed).unwrap().0).unwrap();
        assert!((radius * 1e3 - r).abs() < 2e-4 && (start - mm(v0.0, v0.1)).length() < 2e-7, "{to:?}: r {} start {}", radius * 1e3, start * 1e3);
    }
}

/// Live pg164-ipoly-drag-corner / -side: a hexagon centred on the Origin, its seed's middle point or the side itself
/// dragged, grows till the side has moved out as far as the pointer did (r 10.1885 -> 15.1451; the side pressed 0.83 mm
/// off it at 41.0294 and released at 50.1165: 40.2033 -> 49.2904).
#[test]
fn a_held_polygons_side_dragged_out_moves_with_the_pointer() {
    let mm = |x: f64, y: f64| v(x, y) * 1e-3;
    for (r, grab, to, want, point) in [(10.1885, (10.1885, 0.0), (15.1451, 4.9566), 15.1451, true), (40.2033, (41.0294, 16.0), (50.1165, 16.0), 49.2904, false)] {
        let mut sk = Sketch::new();
        let p = sk.polygon(mm(0.0, 0.0), mm(r, 0.0), 6, false).unwrap();
        let (m, cp, circle, seed) = (p.points[0], *p.points.last().unwrap(), p.construction[0], p.curves[0]);
        sk.add_constraint(ConstraintKind::Horizontal { a: cp, b: Some(m) }).unwrap();
        let o = sk.use_external_point(DVec2::ZERO);
        sk.add_constraint(ConstraintKind::Coincident { a: cp, b: o }).unwrap();
        assert!(sk.solve().is_solved());
        let handle = if point { DragHandle::Point(m) } else { DragHandle::Entity { id: seed, grab: mm(grab.0, grab.1) } };
        let h = [(handle, mm(to.0, to.1))];
        sk.begin_drag(&h);
        // In four steps, each from the drag's start (as the app's).
        let start = sk.clone();
        for k in 1..=4 {
            sk.restore_geometry(&start);
            assert!(sk.drag(&[(handle, mm(grab.0, grab.1).lerp(mm(to.0, to.1), k as f64 / 4.0))]).drag_solved);
        }
        let Some(Geometry::Circle { radius, .. }) = sk.entity(circle).map(|e| &e.geometry) else { panic!() };
        assert!((radius * 1e3 - want).abs() < 1e-4, "point {point}: r {} want {want}", radius * 1e3);
    }
}

/// Live2 hm1225-poly-drag, -drag2 (two takes each): a free hexagon dragged. Drawn to a side's middle a corner takes size
/// and turn along about the centre, and the middle moves nothing; drawn to a corner it moves whole, by a side straight out.
#[test]
fn a_free_polygon_dragged_by_a_corner_a_side_or_its_middle() {
    let mm = |x: f64, y: f64| v(x, y) * 1e-3;
    let c = (-114.8273, 40.0656);
    let half = 20.1017 / 2.0 * 3f64.sqrt();
    // Drawn to a corner, the handle's place, the pointer's (mm); the centre and one corner after.
    let cases = [
        (false, true, (-94.7256, 51.6713), (-89.769, 55.7614), c, (-115.8911, 69.6146)),
        (false, true, (-94.7256, 40.0656), (-86.7256, 40.0656), c, (-94.7256, 51.6713)),
        (false, true, c, (-108.7787, 46.1273), (-108.7787, 46.1273), (-114.8273, 40.0656 + 23.2114)),
        (true, true, (-94.7256, 40.0656), (-89.7256, 44.0656), (-109.8273, 44.0656), (-89.7256, 44.0656)),
        (true, false, (-116.8273, 40.0656 + half), (-115.8273, 45.0656 + half), (-114.8273, 45.0656), (-94.7256, 45.0656)),
    ];
    for (corner, point, grab, to, centre, after) in cases {
        let mut sk = Sketch::new();
        let p = sk.polygon(mm(c.0, c.1), mm(c.0 + 20.1017, c.1), 6, corner).unwrap();
        let cp = *p.points.last().unwrap();
        assert!(sk.solve().is_solved());
        let at = mm(grab.0, grab.1);
        let near = |sk: &Sketch, k: EntityKind, d: &dyn Fn(&Sketch, EntityId) -> f64| sk.entities().filter(|e| e.kind() == k).map(|e| e.id).min_by(|a, b| d(sk, *a).total_cmp(&d(sk, *b))).unwrap();
        let handle = if point {
            DragHandle::Point(near(&sk, EntityKind::Point, &|s, e| s.point(e).unwrap().distance(at)))
        } else {
            let mid = |s: &Sketch, e| s.endpoints(e).map(|(a, b)| (s.point(a).unwrap() + s.point(b).unwrap()) * 0.5).unwrap();
            DragHandle::Entity { id: near(&sk, EntityKind::Line, &|s, e| mid(s, e).distance(at)), grab: at }
        };
        let h = [(handle, mm(to.0, to.1))];
        sk.begin_drag(&h);
        assert!(sk.drag(&h).drag_solved, "{grab:?}");
        let got = sk.point(cp).unwrap();
        assert!(got.distance(mm(centre.0, centre.1)) < 2e-7, "{grab:?}: centre {}", got * 1e3);
        let to_after = |s: &Sketch, e| s.point(e).unwrap().distance(mm(after.0, after.1));
        let v = near(&sk, EntityKind::Point, &to_after);
        assert!(to_after(&sk, v) < 2e-7, "{grab:?}: nearest {}", sk.point(v).unwrap() * 1e3);
        assert!(sk.solve().is_solved());
    }
}
