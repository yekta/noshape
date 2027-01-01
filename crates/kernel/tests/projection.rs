//! PROJ-RULED: point projection and point distances on B-spline faces whose
//! interior BRepExtrema's global search misses (ruled lofts, curved
//! parting-line drafts).

use glam::DVec3;
use noshape_kernel as k;
use std::f64::consts::PI;

/// A ruled loft between two wavy closed splines (degree 3 × 1 B-spline).
fn ruled_sheet() -> k::Shape {
    let ring = |r: f64, z: f64| -> k::Shape {
        let pts: Vec<DVec3> = (0..48)
            .map(|i| {
                let t = i as f64 / 48.0 * 2.0 * PI;
                let rr = r * (1.0 + 0.05 * (3.0 * t).cos());
                DVec3::new(rr * t.cos(), rr * t.sin(), z + 0.002 * t.sin())
            })
            .collect();
        k::make_wire(&[k::make_interpolated_spline(&pts, &[], true).unwrap()]).unwrap()
    };
    let opts = k::LoftOptions { ruled: true, solid: false, ..Default::default() };
    k::loft(&[ring(0.01, 0.0), ring(0.009, 0.01)], &opts).unwrap().shape
}

/// Points of the face, and points 1 mm off along the normal: projection and
/// distance find them (they read the boundary before).
/// `on_face` keeps the samples inside a trimmed face (its UV box is larger).
fn check(face: &k::Shape, on_face: &dyn Fn(DVec3) -> bool) {
    let b = face.uv_bounds().unwrap();
    let mut checked = 0;
    for (fu, fv) in [(0.5, 0.4), (0.25, 0.2), (0.75, 0.1), (0.1, 0.9), (0.6, 0.6), (0.3, 0.3), (0.9, 0.15)] {
        let (u, v) = (b[0] + fu * (b[1] - b[0]), b[2] + fv * (b[3] - b[2]));
        let on = face.point_at_uv(u, v).unwrap();
        if !on_face(on) {
            continue;
        }
        checked += 1;
        let q = face.project_point(on).unwrap();
        assert!(q.distance < 1e-9, "({fu}, {fv}): {} mm", q.distance * 1e3);
        let n = face.normal_at_uv(u, v).unwrap().normalize();
        let off = on + n * 0.001;
        let q = face.project_point(off).unwrap();
        assert!((q.distance - 0.001).abs() < 1e-7, "({fu}, {fv}) off: {} mm", q.distance * 1e3);
        let d = k::distance(&k::make_vertex(off).unwrap(), face).unwrap();
        assert!((d.distance - 0.001).abs() < 1e-7, "({fu}, {fv}) distance: {} mm", d.distance * 1e3);
    }
    assert!(checked >= 3, "{checked} samples on the face");
}

#[test]
fn ruled_loft_interior_points() {
    let sheet = ruled_sheet();
    for f in sheet.faces() {
        check(&f, &|_| true);
    }
}

#[test]
fn curved_draft_face_interior_points() {
    let cyl = k::make_cylinder(&k::Plane::from_normal(DVec3::ZERO, DVec3::Z), 0.01, 0.02, 2.0 * PI).unwrap();
    let n = DVec3::new(0.0, -0.5, 3f64.sqrt() / 2.0);
    let cutter = k::make_plane_face(&k::Plane::from_normal(DVec3::new(0.0, 0.0, 0.01), n), -0.05, 0.05, -0.05, 0.05).unwrap();
    let halves = k::split(&[cyl], &[cutter], &k::BooleanOptions::default()).unwrap().shape.solids();
    let s = k::fuse_all(&halves, &k::BooleanOptions { unify: false, ..Default::default() }).unwrap().shape;
    let faces = s.faces();
    let side: Vec<&k::Shape> = faces.iter().filter(|f| !f.is_planar()).collect();
    let upper = (*side.iter().max_by(|a, b| a.centroid().unwrap().z.total_cmp(&b.centroid().unwrap().z)).unwrap()).clone();
    let lower = side.iter().min_by(|a, b| a.centroid().unwrap().z.total_cmp(&b.centroid().unwrap().z)).unwrap().edges();
    let parting: Vec<k::Shape> = upper.edges().into_iter().filter(|e| lower.iter().any(|u| u.is_same(e))).collect();
    let r = k::draft_parting_curve(&s, std::slice::from_ref(&upper), &parting, DVec3::Z, &[5f64.to_radians()]).unwrap().shape;
    let drafted = r.faces().into_iter().find(|f| matches!(f.face_surface(), Ok(k::Surface::BSpline { .. }))).unwrap();
    check(&drafted, &|p| r.classify_point(p, 1e-7).unwrap() == k::PointClass::OnBoundary);
}

/// A plate's face with 400 holes (a Fill pattern's): a point over the face projects onto the plane, a point over a
/// hole onto the hole's rim, a point over the plate's corner onto the corner (the fast paths: the plane's foot when
/// inside, else the nearest edge by the edges' boxes).
#[test]
fn projection_onto_a_face_with_many_holes() {
    let mut s = k::make_box_corners(DVec3::ZERO, DVec3::new(0.1, 0.1, 0.002)).unwrap();
    let mut holes = Vec::new();
    for i in 0..20 {
        for j in 0..20 {
            let c = DVec3::new(0.0025 + 0.005 * i as f64, 0.0025 + 0.005 * j as f64, -0.001);
            holes.push(k::make_cylinder(&k::Plane::from_normal(c, DVec3::Z), 0.001, 0.004, 2.0 * PI).unwrap());
        }
    }
    s = k::cut(&s, &k::fuse_all(&holes, &k::BooleanOptions::default()).unwrap().shape).unwrap().shape;
    let top = s.faces().into_iter().find(|f| f.is_planar() && (f.centroid().unwrap().z - 0.002).abs() < 1e-9).unwrap();
    assert_eq!(top.edges().len(), 404);
    let h = 0.003;
    // Over the face between holes.
    let q = top.project_point(DVec3::new(0.005, 0.005, 0.002 + h)).unwrap();
    assert!((q.distance - h).abs() < 1e-12 && q.point.distance(DVec3::new(0.005, 0.005, 0.002)) < 1e-12, "{q:?}");
    // Over a hole's centre: its rim, r 1 mm away sideways.
    let c = DVec3::new(0.0475, 0.0525, 0.002);
    let q = top.project_point(c + DVec3::Z * h).unwrap();
    assert!((q.distance - (h * h + 0.001f64.powi(2)).sqrt()).abs() < 1e-9 && ((q.point - c).length() - 0.001).abs() < 1e-9, "{q:?}");
    // Past the plate's corner.
    let q = top.project_point(DVec3::new(-0.001, -0.001, 0.002)).unwrap();
    assert!(q.point.distance(DVec3::new(0.0, 0.0, 0.002)) < 1e-9, "{q:?}");
    // On a hole's rim (a Draft's tangent check projects edge midpoints) and on the plate's edge: the point itself.
    for p in [c + DVec3::X * 0.001, DVec3::new(0.05, 0.0, 0.002)] {
        let q = top.project_point(p).unwrap();
        assert!(q.distance < 1e-9 && q.point.distance(p) < 1e-9, "{p:?}: {q:?}");
        // And just above it.
        let q = top.project_point(p + DVec3::Z * h).unwrap();
        assert!((q.distance - h).abs() < 1e-9 && q.point.distance(p) < 1e-9, "{p:?} + h: {q:?}");
    }
}

/// A B-spline face of many poles (a displacement map's template, here 64 × 64 bumps): a point's projection is its
/// nearest point on the face as the exhaustive distance finds it, or nearer (on the surface, above a bump, past its
/// edges), the point it gives lies on the face, and its distance is the distance to that point.
#[test]
fn projection_onto_a_bspline_of_many_poles() {
    let n = 64;
    let knots: Vec<f64> = (0..n + 4).map(|i| ((i as f64 - 3.0) / (n as f64 - 3.0)).clamp(0.0, 1.0)).collect();
    let poles: Vec<DVec3> = (0..n * n)
        .map(|k| {
            let (i, j) = ((k / n) as f64, (k % n) as f64);
            DVec3::new(i, j, 0.3 * (0.7 * i).sin() * (0.5 * j).cos()) * 1e-3
        })
        .collect();
    let data = k::BSplineSurfaceData { poles, nu: n, nv: n, weights: None, u_knots: knots.clone(), v_knots: knots, u_degree: 3, v_degree: 3, u_periodic: false, v_periodic: false };
    let face = k::make_bspline_surface(&data, &[], false).unwrap().faces().remove(0);
    let mm = |x: f64, y: f64, z: f64| DVec3::new(x, y, z) * 1e-3;
    let points = [mm(10.0, 20.0, 0.0), mm(31.3, 7.7, 0.8), mm(5.5, 50.2, -1.5), mm(-3.0, 30.0, 0.2), mm(70.0, 70.0, 1.0), mm(40.0, -2.0, -0.4), mm(22.2, 41.1, 5.0)];
    for p in points {
        let q = face.project_point(p).unwrap();
        let reference = k::distance(&k::make_vertex(p).unwrap(), &face).unwrap().distance;
        assert!(q.distance <= reference + 1e-9, "{p:?}: {} against {reference}", q.distance);
        assert!((q.point.distance(p) - q.distance).abs() < 1e-12, "{p:?}: {q:?}");
        let on = k::distance(&k::make_vertex(q.point).unwrap(), &face).unwrap().distance;
        assert!(on < 1e-9, "{p:?}: the point given is {on} off the face");
    }
    // A point of the surface is its own projection.
    let s = face.point_at_uv(0.37, 0.61).unwrap();
    let q = face.project_point(s).unwrap();
    assert!(q.distance < 1e-9 && q.point.distance(s) < 1e-9, "{q:?}");
}

/// `contains_point` answers as the projection does: points on a face (a plane with holes, a ruled B-spline loft) in,
/// points over a hole, past the edge or off the surface out.
#[test]
fn contains_point_agrees_with_the_projection() {
    let tol = 1e-7;
    let agree = |f: &k::Shape, p: DVec3| {
        let near = f.project_point(p).unwrap().distance < tol;
        assert_eq!(f.contains_point(p, tol).unwrap(), near, "{p:?}");
        near
    };
    let mut s = k::make_box_corners(DVec3::ZERO, DVec3::new(0.02, 0.02, 0.002)).unwrap();
    let hole = k::make_cylinder(&k::Plane::from_normal(DVec3::new(0.01, 0.01, -0.001), DVec3::Z), 0.003, 0.004, 2.0 * PI).unwrap();
    s = k::cut(&s, &hole).unwrap().shape;
    let top = s.faces().into_iter().find(|f| f.is_planar() && (f.centroid().unwrap().z - 0.002).abs() < 1e-9).unwrap();
    assert!(agree(&top, DVec3::new(0.002, 0.002, 0.002)));
    assert!(!agree(&top, DVec3::new(0.01, 0.01, 0.002)));
    assert!(!agree(&top, DVec3::new(0.025, 0.01, 0.002)));
    assert!(!agree(&top, DVec3::new(0.002, 0.002, 0.0021)));
    let sheet = ruled_sheet();
    for f in sheet.faces() {
        let b = f.uv_bounds().unwrap();
        for (fu, fv) in [(0.5, 0.4), (0.1, 0.9), (0.75, 0.1)] {
            let (u, v) = (b[0] + fu * (b[1] - b[0]), b[2] + fv * (b[3] - b[2]));
            let on = f.point_at_uv(u, v).unwrap();
            assert!(agree(&f, on));
            assert!(!agree(&f, on + f.normal_at_uv(u, v).unwrap().normalize() * 1e-4));
        }
    }
}

/// Straight lines projected along a direction onto a cylinder (c2-hunting-knife's Split 4 projects sketch lines onto
/// its handle): the section of the plane through the line along the direction, within the line's reach. A line
/// across the whole cylinder gives its circle, one ending inside it the arc it reaches, one reaching past its section
/// or off it nothing.
#[test]
fn lines_projected_along_onto_a_cylinder() {
    let r = 0.01;
    let cyl = k::make_cylinder(&k::Plane::from_normal(DVec3::ZERO, DVec3::Z), r, 0.03, 2.0 * PI).unwrap();
    let line = |x0: f64, x1: f64, z: f64| k::make_line(DVec3::new(x0, -0.02, z), DVec3::new(x1, -0.02, z)).unwrap();
    let length = |s: &k::Shape| s.edges().iter().map(|e| e.edge_info().unwrap().length).sum::<f64>();
    let whole = k::project_curves(&line(-0.02, 0.02, 0.01), &cyl, Some(DVec3::Y)).unwrap();
    assert!((length(&whole) - 2.0 * PI * r).abs() < 1e-9, "circle {}", length(&whole));
    assert!(whole.edges().iter().all(|e| e.vertices().iter().all(|v| (v.vertex_point().unwrap().z - 0.01).abs() < 1e-9)));
    let part = k::project_curves(&line(-0.005, 0.02, 0.01), &cyl, Some(DVec3::Y)).unwrap();
    assert!((length(&part) - 4.0 * PI / 3.0 * r).abs() < 1e-8, "arc {}", length(&part));
    assert!(k::project_curves(&line(0.015, 0.02, 0.01), &cyl, Some(DVec3::Y)).is_err());
    assert!(k::project_curves(&line(-0.02, 0.02, 0.04), &cyl, Some(DVec3::Y)).is_err());
}

/// A line projected along -y onto a revolved face, from the face's corner where its top circle touches the section's
/// plane (c2-surf-workshop-britatap's Touch screen split): one curve, from the far end's foot to the corner itself (OCCT's
/// section stopped 0.12 mm short of it and closed the gap with a short line and an arc of the circle; live: one edge).
#[test]
fn a_line_projected_from_a_tangent_corner_is_one_curve_to_it() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/projection/line-to-a-tangent-corner.brep");
    let s = k::read_brep(&path).unwrap();
    let parts = s.children();
    let r = k::project_curves(&parts[0], &parts[1], Some(DVec3::NEG_Y)).unwrap();
    let edges = r.sub_shapes(k::ShapeType::Edge);
    assert_eq!(edges.len(), 1);
    let corner = DVec3::new(91.0714, 0.0, 339.6737) * 1e-3;
    let ends: Vec<DVec3> = edges[0].vertices().iter().map(|v| v.vertex_point().unwrap()).collect();
    assert!(ends.iter().any(|p| (*p - corner).length() < 1e-7), "{ends:?}");
}

/// A hexagon's lines projected along the axis onto a cone's face (a hex socket on a screw head's chamfer cone,
/// c2-config-parts-screws' Split 3): each one curve on the cone, straight under its line, from foot to foot.
#[test]
fn hex_lines_projected_along_onto_a_cone() {
    let cone = k::make_cone(&k::Plane::from_normal(DVec3::ZERO, DVec3::Z), 0.004, 0.001, 0.002, 2.0 * PI).unwrap();
    let face = cone.faces().into_iter().find(|f| matches!(f.face_surface(), Ok(k::Surface::Cone { .. }))).unwrap();
    let radius_at = |z: f64| 0.004 - 1.5 * z;
    let corner = |i: usize| DVec3::new(0.0017 * (i as f64 * PI / 3.0).cos(), 0.0017 * (i as f64 * PI / 3.0).sin(), 0.01);
    for i in 0..6 {
        let (a, b) = (corner(i), corner(i + 1));
        let r = k::project_curves(&k::make_line(a, b).unwrap(), &face, Some(DVec3::NEG_Z)).unwrap();
        let edges = r.edges();
        assert_eq!(edges.len(), 1, "line {i}");
        let info = edges[0].edge_info().unwrap();
        for (end, want) in [(info.start, a), (info.end, b)] {
            let other = if want == a { b } else { a };
            assert!((end.truncate() - want.truncate()).length() < 1e-9 || (end.truncate() - other.truncate()).length() < 1e-9, "line {i}: end {end}");
        }
        assert!((info.start.truncate() - info.end.truncate()).length() > 0.0017 - 1e-9, "line {i}: from foot to foot");
        for k in 0..=8 {
            let p = edges[0].point_at(info.first_param + (info.last_param - info.first_param) * k as f64 / 8.0).unwrap();
            assert!((p.truncate().length() - radius_at(p.z)).abs() < 1e-7, "line {i}: {p} off the cone");
            assert!((p.truncate() - a.truncate()).perp_dot(b.truncate() - a.truncate()).abs() < 1e-7 * 0.0017, "line {i}: {p} off its line");
        }
    }
}

/// A line projected along -z over a torus' tube, shorter than the tube is wide: the plane's section (the tube's
/// circle) cut where the line's reach ends, top and bottom arcs, as BRepProj's.
#[test]
fn a_short_line_projected_along_onto_a_torus_is_cut_at_its_reach() {
    let (big, r) = (0.01, 0.003);
    let torus = k::make_torus(&k::Plane::from_normal(DVec3::ZERO, DVec3::Z), big, r, 2.0 * PI).unwrap();
    let line = k::make_line(DVec3::new(0.008, 0.0, 0.01), DVec3::new(0.012, 0.0, 0.01)).unwrap();
    let res = k::project_curves(&line, &torus, Some(DVec3::NEG_Z)).unwrap();
    let length: f64 = res.edges().iter().map(|e| e.edge_info().unwrap().length).sum();
    let want = 2.0 * r * (PI - 2.0 * (2.0f64 / 3.0).acos());
    assert!((length - want).abs() < 1e-7, "length {length}, want {want}");
    for e in res.edges() {
        let info = e.edge_info().unwrap();
        for k in 0..=8 {
            let p = e.point_at(info.first_param + (info.last_param - info.first_param) * k as f64 / 8.0).unwrap();
            assert!(p.x > 0.008 - 1e-9 && p.x < 0.012 + 1e-9 && p.y.abs() < 1e-9, "{p} outside the line's reach");
            assert!((((p.x - big).powi(2) + p.z * p.z).sqrt() - r).abs() < 1e-7, "{p} off the tube");
        }
    }
}

/// A swept face's foot past its end (a section blend's ball on a face swept along a direction): the surface's foot by
/// Newton's method from a nearby one, where the face's own projection stops at the face's boundary.
#[test]
fn surface_foot_near_past_a_swept_face() {
    let pts: Vec<DVec3> = (0..5).map(|i| DVec3::new(0.01 * i as f64, 0.003 * (i as f64 * 1.3).sin(), 0.0)).collect();
    let curve = k::make_interpolated_spline(&pts, &[], false).unwrap();
    let sheet = k::extrude(&curve, DVec3::new(0.0, 0.0, 0.01)).unwrap().shape;
    let face = sheet.faces().into_iter().next().unwrap();
    assert!(matches!(face.face_surface().unwrap(), k::Surface::Extrusion { .. }));
    let seed = face.project_point(DVec3::new(0.02, 0.0, 0.005)).unwrap();
    let seed = glam::DVec2::new(seed.u, seed.v);
    for z in [0.005, 0.015] {
        let on = face.project_point(DVec3::new(0.021, 0.0, 0.005)).unwrap();
        let foot = DVec3::new(on.point.x, on.point.y, z);
        let p = foot + face.normal_at_uv(on.u, on.v).unwrap().normalize() * 0.001;
        let r = face.surface_foot_near(p, seed).unwrap().expect("a foot on the surface");
        assert!((r.point - foot).length() < 1e-9, "z {z}: foot {:?}, expected {foot:?}", r.point);
        assert!((r.distance - 0.001).abs() < 1e-9);
        let bounded = face.project_point_near(p, seed).unwrap();
        assert_eq!(z < 0.01, (bounded.point - foot).length() < 1e-9, "z {z}: the face's own foot {:?}", bounded.point);
    }
}

/// A ball leaving a B-spline face past its end (c2-impeller-loft's Fillet Bohrungssitz Ansaugflasch): the walk stops at
/// the nearest point of the end, as the search over the whole face finds it.
#[test]
fn a_walk_past_a_spline_faces_end_stops_at_its_nearest_point() {
    let n = 5;
    let poles: Vec<DVec3> = (0..n * n).map(|i| (0.01 * (i / n) as f64, 0.01 * (i % n) as f64)).map(|(x, y)| DVec3::new(x, y, 0.004 * (x * 60.0).sin() * (y * 50.0).cos())).collect();
    let knots = vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0];
    let data = k::BSplineSurfaceData { poles, nu: n, nv: n, weights: None, u_knots: knots.clone(), v_knots: knots, u_degree: 3, v_degree: 3, u_periodic: false, v_periodic: false };
    let face = k::make_bspline_surface(&data, &[], false).unwrap().faces().remove(0);
    for (p, seed) in [
        (DVec3::new(0.0185, 0.0412, 0.002), glam::DVec2::new(0.45, 0.9)),
        (DVec3::new(0.0413, 0.0231, -0.001), glam::DVec2::new(0.9, 0.5)),
        (DVec3::new(-0.0011, 0.0127, 0.0015), glam::DVec2::new(0.2, 0.4)),
        (DVec3::new(0.0407, 0.0409, 0.001), glam::DVec2::new(0.8, 0.8)),
    ] {
        let want = face.project_point(p).unwrap();
        for inside in [false, true] {
            let r = face.foot_walked(p, seed, inside).unwrap().expect("the end's nearest point");
            assert!(r.point.distance(want.point) < 1e-8, "{p}: walked to {}, nearest {}", r.point, want.point);
            assert!((r.distance - want.distance).abs() < 1e-10);
        }
        let r = face.foot_stepped(p, seed).unwrap().expect("the end's nearest point");
        assert!(r.point.distance(want.point) < 1e-8, "{p}: stepped to {}, nearest {}", r.point, want.point);
    }
}

/// A face all the way round has no end: a walk goes on past where its parameters start, whichever turn it starts in.
#[test]
fn a_walk_round_a_closed_face_goes_on_past_its_seam() {
    let tube = k::make_cylinder(&k::Plane::from_normal(DVec3::ZERO, DVec3::Z), 15.0, 20.0, 2.0 * PI).unwrap();
    let round = tube.faces().into_iter().find(|f| f.face_surface().is_ok_and(|s| matches!(s, k::Surface::Cylinder { .. }))).unwrap();
    let at = |angle: f64, r: f64| DVec3::new(r * angle.cos(), r * angle.sin(), 7.0);
    for (start, angle) in [(-2.7, -2.9), (-0.1, 0.1), (0.1, -0.1), (2.0 * PI - 0.1, 2.0 * PI + 0.1)] {
        let (p, seed) = (at(angle, 14.5), glam::DVec2::new(start, 5.0));
        for (how, foot) in [("stepped", round.foot_stepped(p, seed)), ("walked", round.foot_walked(p, seed, false))] {
            let foot = foot.unwrap().expect("a foot");
            assert!(foot.point.distance(at(angle, 15.0)) < 1e-3, "{how} from {start} to {angle}: {}", foot.point);
        }
    }
}

/// A foot's parameters lie within the face's own turn, however far round a closed one the walk to it went: on a hole's
/// wall, a cone and a torus (round both ways), from starts all the way round.
#[test]
fn a_foot_found_round_a_closed_face_keeps_to_its_own_turn() {
    let base = k::Plane::from_normal(DVec3::ZERO, DVec3::Z);
    let closed = [
        k::make_cylinder(&base, 5.0, 20.0, 2.0 * PI).unwrap(),
        k::make_cone(&base, 8.0, 3.0, 20.0, 2.0 * PI).unwrap(),
        k::make_torus(&base, 20.0, 6.0, 2.0 * PI).unwrap(),
    ];
    for shape in closed {
        let face = shape.faces().into_iter().find(|f| !matches!(f.face_surface(), Ok(k::Surface::Plane(_)))).unwrap();
        let b = face.uv_bounds().unwrap();
        let round = [b[1] - b[0], b[3] - b[2]].map(|turn| (turn - 2.0 * PI).abs() < 1e-9);
        let across = |k: usize, i: usize| b[2 * k] + (b[2 * k + 1] - b[2 * k]) * if round[k] { i as f64 / 12.0 } else { 0.3 + 0.4 * i as f64 / 12.0 };
        let all: Vec<glam::DVec2> = (0..=12).flat_map(|i| (0..=12).map(move |j| (i, j))).map(|(i, j)| glam::DVec2::new(across(0, i), across(1, j))).collect();
        let points: Vec<DVec3> = face.frames_at_uvs(&all).unwrap().iter().map(|frame| frame[0]).collect();
        let mut feet = Vec::new();
        for &p in &points {
            for &seed in &all {
                let walked = [face.foot_walked(p, seed, true), face.foot_walked(p, seed, false), face.foot_stepped(p, seed), face.surface_foot_near(p, seed)];
                for foot in walked.into_iter().filter_map(|foot| foot.unwrap()).chain([face.project_point_near(p, seed).unwrap()]) {
                    let within = [(foot.u, b[0], b[1]), (foot.v, b[2], b[3])].iter().all(|&(t, first, last)| first - 1e-9 < t && t < last + 1e-9);
                    assert!(within, "{:?}: the foot of {p} from {seed} at ({}, {}), its face at {b:?}", face.face_surface(), foot.u, foot.v);
                    feet.push(foot);
                }
            }
        }
        let at = face.frames_at_uvs(&feet.iter().map(|foot| glam::DVec2::new(foot.u, foot.v)).collect::<Vec<_>>()).unwrap();
        let most = at.iter().zip(&feet).map(|(frame, foot)| frame[0].distance(foot.point)).fold(0.0, f64::max);
        assert!(most < 1e-9, "{:?}: a foot is {most} from where its parameters are", face.face_surface());
    }
}
