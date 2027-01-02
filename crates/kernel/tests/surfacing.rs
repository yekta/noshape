//! Wrap / unwrap, isocline curves and surface fitting.

use glam::{DVec2, DVec3};
use noshape_kernel::*;
use std::f64::consts::PI;

fn area(s: &Shape) -> f64 {
    s.faces().iter().map(|f| f.area().unwrap()).sum()
}

/// 40 x 20 rectangle with a centered circular hole of radius 5 on the plane
/// z = 10 (tangent to a cylinder of radius 10 around the X axis).
fn holed_plate() -> (Shape, Plane) {
    let plane = Plane::new(DVec3::new(0.0, 0.0, 10.0), DVec3::Z, DVec3::X);
    let outer = vec![
        Segment2d::Line { a: DVec2::new(-20.0, -10.0), b: DVec2::new(20.0, -10.0) },
        Segment2d::Line { a: DVec2::new(20.0, -10.0), b: DVec2::new(20.0, 10.0) },
        Segment2d::Line { a: DVec2::new(20.0, 10.0), b: DVec2::new(-20.0, 10.0) },
        Segment2d::Line { a: DVec2::new(-20.0, 10.0), b: DVec2::new(-20.0, -10.0) },
    ];
    let hole = vec![Segment2d::Circle { center: DVec2::ZERO, radius: 5.0 }];
    (make_face_2d(&plane, &outer, &[hole]).unwrap(), plane)
}

fn cylinder_x() -> Developable {
    Developable::Cylinder { origin: DVec3::ZERO, axis: DVec3::X, x_dir: DVec3::Z, radius: 10.0 }
}

#[test]
fn wrap_plate_onto_cylinder_preserves_area() {
    let (face, plane) = holed_plate();
    let src = Developable::Plane { origin: plane.origin, x_dir: DVec3::X, normal: DVec3::Z };
    let dst = cylinder_x();
    // Tangent line (x axis at z = 10) stays in place: source (x, y) -> flat (R*phi, h) = (y?, x).
    let a_s = src.flat(DVec3::new(0.0, 0.0, 10.0), 0.0);
    let a_d = dst.flat(DVec3::new(0.0, 0.0, 10.0), 0.0);
    // source X (along the axis) -> cylinder axial (flat y)
    let (sx, _, sn) = src.flat_axes(a_s, 0.0);
    let (dx, dy, dn) = dst.flat_axes(a_d, 0.0);
    assert!(sx.dot(DVec3::X) > 0.99 && dy.dot(DVec3::X) > 0.99);
    let mirror = (sn.dot(DVec3::Z) > 0.0) != (dn.dot(DVec3::Z) > 0.0);
    let _ = dx;
    let pl = Placement2d::align(a_s, DVec2::X, a_d, DVec2::Y, mirror);
    let res = wrap_faces(std::slice::from_ref(&face), &src, 0.0, &dst, 0.0, &pl, 1e-7).unwrap();
    let out = res.shape.clone();
    assert_eq!(out.faces().len(), 1);
    let f = &out.faces()[0];
    assert!(matches!(f.face_surface().unwrap(), Surface::Cylinder { .. }));
    let a0 = area(&face);
    let a1 = area(&out);
    assert!((a0 - a1).abs() < 1e-6 * a0, "area {a0} -> {a1}");
    // Every vertex lies on the cylinder; the axial extent is kept.
    let bb = out.bounding_box(true).unwrap();
    assert!((bb.max.x - 20.0).abs() < 1e-6 && (bb.min.x + 20.0).abs() < 1e-6, "{bb:?}");
    for v in out.vertices() {
        let p = v.vertex_point().unwrap();
        assert!(((p.y * p.y + p.z * p.z).sqrt() - 10.0).abs() < 1e-7);
    }
    // History: the source face generated the result.
    assert!(!res.history.generated(0, ShapeType::Face, 0).is_empty());
    // Two wires (outer + hole).
    assert_eq!(f.wires().len(), 2);
    assert!(f.is_valid());

    // Unwrap back onto the original plane: same area, back in place.
    let back = Placement2d::align(a_d, DVec2::Y, a_s, DVec2::X, mirror);
    let res2 = wrap_faces(std::slice::from_ref(f), &dst, 0.0, &src, 0.0, &back, 1e-7).unwrap();
    let a2 = area(&res2.shape);
    assert!((a2 - a0).abs() < 1e-6 * a0, "unwrap area {a2}");
    let bb2 = res2.shape.bounding_box(true).unwrap();
    assert!((bb2.max.y - 10.0).abs() < 1e-6 && (bb2.min.y + 10.0).abs() < 1e-6 && (bb2.max.z - 10.0).abs() < 1e-6, "{bb2:?}");
}

/// A wrapped sheet (c2-sm-rocker-enclosure's rolled bends) given to Thicken and Offset surface stays as it was: OCCT
/// raised its vertices' tolerances in place at each use, in every earlier feature that holds the sheet.
#[test]
fn a_sheet_thickened_or_offset_stays_as_it_was() {
    let (face, plane) = holed_plate();
    let src = Developable::Plane { origin: plane.origin, x_dir: DVec3::X, normal: DVec3::Z };
    let a_s = src.flat(DVec3::new(0.0, 0.0, 10.0), 0.0);
    let cone = Developable::Cone { origin: DVec3::ZERO, axis: DVec3::X, x_dir: DVec3::Z, radius: 10.0, half_angle: 10f64.to_radians() };
    for (what, dst) in [("cylinder", cylinder_x()), ("cone", cone)] {
        let pl = Placement2d::align(a_s, DVec2::X, dst.flat(DVec3::new(0.0, 0.0, 10.0), 0.0), DVec2::Y, false);
        let sheet = wrap_faces(std::slice::from_ref(&face), &src, 0.0, &dst, 0.0, &pl, 1e-5).unwrap().shape;
        let was = sheet.to_brep_bytes().unwrap();
        let same = |op: &str| assert!(sheet.to_brep_bytes().unwrap() == was, "{op} changed the sheet on the {what}");
        for (t1, t2) in [(1.0, 0.0), (0.0, 1.0), (0.5, 0.5)] {
            thicken_plain(&sheet, t1, t2).unwrap();
            same(&format!("Thicken {t1} {t2}"));
            thicken(&sheet, t1, t2).unwrap();
            same(&format!("Thicken {t1} {t2}, its edges exact,"));
        }
        for join in [JoinType::Arc, JoinType::Intersection] {
            offset_shape(&sheet, 0.5, join).unwrap();
            same("Offset surface");
        }
    }
}

/// A plane past a corner by more than the corner's tolerance and less than the Boolean's reach widens the corner.
#[test]
fn a_body_cut_by_a_plane_stays_as_it_was() {
    let ground = Plane::new(DVec3::ZERO, DVec3::Z, DVec3::X);
    let across = DVec3::new(1.0, -1.0, 0.0).normalize();
    let plane = Plane::new(across * 1.7e-7, across, DVec3::Z);
    for (op, cut) in [("section", section_plane as fn(&Shape, &Plane) -> Result<Shape>), ("caps", section_caps)] {
        let sheet = make_plane_face(&ground, 0.0, 10.0, 0.0, 10.0).unwrap();
        let block = make_box_corners(DVec3::ZERO, DVec3::splat(10.0)).unwrap();
        for (what, body) in [("sheet", sheet), ("block", block)] {
            let was = body.to_brep_bytes().unwrap();
            cut(&body, &plane).unwrap();
            assert!(body.to_brep_bytes().unwrap() == was, "a plane's {op} changed the {what}");
        }
    }
}

#[test]
fn wrap_onto_cone_and_overlap_error() {
    let (face, plane) = holed_plate();
    let src = Developable::Plane { origin: plane.origin, x_dir: DVec3::X, normal: DVec3::Z };
    // Cone around X, radius 10 at x = 0, half angle 10 degrees.
    let dst = Developable::Cone { origin: DVec3::ZERO, axis: DVec3::X, x_dir: DVec3::Z, radius: 10.0, half_angle: 10f64.to_radians() };
    let a_s = src.flat(DVec3::new(0.0, 0.0, 10.0), 0.0);
    let a_d = dst.flat(DVec3::new(0.0, 0.0, 10.0), 0.0);
    let (gx, gy, _) = dst.flat_axes(a_d, 0.0);
    // Generator direction (axial-ish) in flat coordinates.
    let genr = DVec3::new(10f64.to_radians().cos(), 0.0, 10f64.to_radians().sin());
    let d_axial = DVec2::new(genr.dot(gx), genr.dot(gy));
    let pl = Placement2d::align(a_s, DVec2::X, a_d, d_axial, false);
    let res = wrap_faces(std::slice::from_ref(&face), &src, 0.0, &dst, 0.0, &pl, 1e-7).unwrap();
    let a0 = area(&face);
    let a1 = area(&res.shape);
    assert!((a0 - a1).abs() < 1e-4 * a0, "cone area {a0} -> {a1}");
    assert!(matches!(res.shape.faces()[0].face_surface().unwrap(), Surface::Cone { .. }));

    // A strip longer than the circumference fails cleanly.
    let long = make_plane_face(&plane, -5.0, 5.0, -40.0, 40.0).unwrap();
    let cyl = cylinder_x();
    let pl = Placement2d::align(a_s, DVec2::X, cyl.flat(DVec3::new(0.0, 0.0, 10.0), 0.0), DVec2::Y, false);
    assert!(wrap_faces(&[long], &src, 0.0, &cyl, 0.0, &pl, 1e-7).is_err());
}

#[test]
fn isocline_on_sphere_and_split() {
    let sphere = make_sphere(&Plane::xy(), 10.0, 2.0 * PI).unwrap();
    let face = sphere.faces()[0].clone();
    // normal . Z = sin(30 deg): latitude 30 degrees, a circle at z = 5.
    let curves = isocline_curves(&face, DVec3::Z, 30f64.to_radians(), false).unwrap();
    assert!(!curves.is_empty());
    let total: f64 = curves.iter().map(|e| e.length().unwrap()).sum();
    let expected = 2.0 * PI * 10.0 * 30f64.to_radians().cos();
    assert!((total - expected).abs() < 1e-3 * expected, "isocline length {total} vs {expected}");
    for e in &curves {
        assert!(matches!(e.edge_curve(), Ok(Curve::Circle { .. })), "a parallel is a circle, as live");
        for t in [0.1, 0.5, 0.9] {
            let info = e.edge_info().unwrap();
            let p = e.point_at(info.first_param + (info.last_param - info.first_param) * t).unwrap();
            assert!((p.z - 5.0).abs() < 1e-4, "point {p:?}");
        }
    }
    // Split the face along the curve.
    let ext = isocline_curves(&face, DVec3::Z, 30f64.to_radians(), true).unwrap();
    let split = imprint(&sphere, &ext).unwrap();
    assert!(split.shape.faces().len() >= 2, "split into {} faces", split.shape.faces().len());
    let a: f64 = split.shape.faces().iter().map(|f| f.area().unwrap()).sum();
    assert!((a - 4.0 * PI * 100.0).abs() < 1e-3 * a);
}

#[test]
fn isocline_on_drafted_box_side() {
    // A cylinder side face: normal . Z = 0 everywhere -> angle 0 has no clean
    // curve; angle 10 deg none.
    let cyl = make_cylinder(&Plane::xy(), 5.0, 10.0, 2.0 * PI).unwrap();
    let side = cyl.faces().into_iter().find(|f| matches!(f.face_surface().unwrap(), Surface::Cylinder { .. })).unwrap();
    let c = isocline_curves(&side, DVec3::Z, 10f64.to_radians(), false).unwrap();
    assert!(c.is_empty());
    // Relative to X, the 30 degree isoclines are the two lines at phi = +-60 deg.
    let c = isocline_curves(&side, DVec3::X, 30f64.to_radians(), false).unwrap();
    assert_eq!(c.len(), 2, "two vertical lines");
    for e in &c {
        assert!(matches!(e.edge_curve(), Ok(Curve::Line { .. })), "a ruling is a line, as live");
        assert!((e.length().unwrap() - 10.0).abs() < 1e-5);
        let (a, _) = e.endpoints().unwrap();
        assert!((a.x - 2.5).abs() < 1e-5, "{a:?}");
    }
}

#[test]
fn fit_surface_through_points() {
    // z = 0.05 (x^2 - y^2) sampled on a jittered grid.
    let f = |x: f64, y: f64| 0.05 * (x * x - y * y);
    let mut pts = Vec::new();
    for i in 0..7 {
        for j in 0..6 {
            let x = -6.0 + 2.0 * i as f64 + 0.1 * ((i * 7 + j * 3) % 5) as f64;
            let y = -5.0 + 2.0 * j as f64;
            pts.push(DVec3::new(x, y, f(x, y)));
        }
    }
    let fit = fit_surface(&pts, &[], &SurfaceFitOptions { tolerance: 1e-6, interpolate: true, smooth: false }).unwrap();
    assert!(fit.max_deviation < 1e-3, "deviation {}", fit.max_deviation);
    assert!(fit.face.area().unwrap() > 100.0);
    // Dense noisy samples: smoothing fit stays close.
    let mut dense = Vec::new();
    for i in 0..60 {
        for j in 0..50 {
            let x = -6.0 + 12.0 * i as f64 / 59.0;
            let y = -5.0 + 10.0 * j as f64 / 49.0;
            let noise = 1e-3 * (((i * 31 + j * 17) % 7) as f64 - 3.0);
            dense.push(DVec3::new(x, y, f(x, y) + noise));
        }
    }
    let fit = fit_surface(&dense, &[], &SurfaceFitOptions { tolerance: 1e-4, interpolate: false, smooth: false }).unwrap();
    assert!(fit.max_deviation < 0.05, "dense deviation {}", fit.max_deviation);
    // Collinear points are rejected.
    assert!(fit_surface(&[DVec3::ZERO, DVec3::X, DVec3::X * 2.0], &[], &SurfaceFitOptions::default()).is_err());
}

#[test]
fn fit_surface_meets_its_tolerance_at_the_points() {
    // Live cs105-limit: three top corners and one bottom corner of a 40 x 30 x 10 mm block, 0.01 mm tolerance;
    // live's maximum deviation is 3.2e-4 mm.
    let mm = |x: f64, y: f64, z: f64| DVec3::new(x, y, z) * 1e-3;
    let pts = [mm(0.0, 0.0, 10.0), mm(40.0, 0.0, 10.0), mm(40.0, 30.0, 10.0), mm(40.0, 0.0, 0.0)];
    let fit = fit_surface(&pts, &[], &SurfaceFitOptions { tolerance: 1e-5, interpolate: true, smooth: false }).unwrap();
    assert!(fit.max_deviation < 1e-6, "deviation {}", fit.max_deviation);
    let worst = pts.iter().map(|p| fit.face.project_point(*p).unwrap().distance).fold(0.0, f64::max);
    assert!(worst < 1e-6, "projected deviation {worst}");
}

#[test]
fn a_flat_fitted_surface_lies_along_its_points_longest_side() {
    // Live batches 62 and 105, corners of a 40 x 30 x 10 mm block at 0.01 mm: the four top ones 1207.01 mm², three of
    // them 1207.41 (their box turned along the long side), the front face's 405.01, three on a slope 1272.5008.
    let mm = |x: f64, y: f64, z: f64| DVec3::new(x, y, z) * 1e-3;
    let (a, b, c, d) = (mm(0.0, 0.0, 10.0), mm(40.0, 0.0, 10.0), mm(40.0, 30.0, 10.0), mm(0.0, 30.0, 10.0));
    let low = [mm(0.0, 0.0, 0.0), mm(40.0, 0.0, 0.0), mm(40.0, 30.0, 0.0)];
    let turned = [DVec3::new(-0.07, -19.27, 10.0), DVec3::new(54.47, 30.07, 10.0)];
    let flat = [DVec3::new(-0.05, -0.05, 10.0), DVec3::new(40.05, 30.05, 10.0)];
    let front = [DVec3::new(-0.05, 0.0, -0.05), DVec3::new(40.05, 0.0, 10.05)];
    let slope = [DVec3::new(-0.0702, -18.5282, -0.0222), DVec3::new(55.4548, 30.0666, 16.1761)];
    let cases: [(&[DVec3], f64, [DVec3; 2]); 4] =
        [(&[a, b, c, d], 1207.01, flat), (&[a, b, c], 1207.41, turned), (&[low[0], a, b, low[1]], 405.01, front), (&[a, b, low[2]], 1272.5008, slope)];
    for (points, live, [min, max]) in cases {
        let fit = fit_surface(points, &[], &SurfaceFitOptions { tolerance: 1e-5, interpolate: true, smooth: false }).unwrap();
        let got = area(&fit.face) * 1e6;
        assert!((got - live).abs() < 0.01, "{points:?}: {got} mm², live {live}");
        let on = fit.face.bounding_box(true).unwrap();
        assert!((on.min * 1e3 - min).length() < 0.02 && (on.max * 1e3 - max).length() < 0.02, "{points:?}: {on:?}, live {min} {max}");
    }
}

#[test]
fn fit_surface_turns_onto_a_normal_in_its_plane() {
    // Live's cs-bspline-1203 / -vary-1203 takes: the top corners of a 40 x 30
    // block, the first (then the first two) with a normal along the front edge
    // (x), so the surface stands up there. Areas 1360.625 / 1327.968 mm², row
    // 1's box z -3.03..10.22; an 80 x 30 block 3436.731; the left edge's normal
    // (y) 1269.75, bulging up. Within 2.5% while the fit's constants are provisional.
    let opts = SurfaceFitOptions { tolerance: 1e-2, ..SurfaceFitOptions::default() };
    let pts = [DVec3::new(0.0, 0.0, 10.0), DVec3::new(40.0, 0.0, 10.0), DVec3::new(40.0, 30.0, 10.0), DVec3::new(0.0, 30.0, 10.0)];
    let fit = fit_surface(&pts, &[(0, DVec3::X)], &opts).unwrap();
    assert!(fit.max_deviation < 1e-6, "deviation {}", fit.max_deviation);
    let n = fit.face.normal_at_point(pts[0]).unwrap();
    assert!(n.dot(DVec3::X).abs() > 0.99, "normal at the corner {n}");
    let b = fit.face.bounding_box(true).unwrap();
    assert!((b.min.z + 3.03).abs() < 0.4 && (b.max.z - 10.22).abs() < 0.3, "box {b:?}");
    let a = area(&fit.face);
    assert!((a - 1360.625).abs() < 13.6, "area {a}");
    let both = fit_surface(&pts, &[(0, DVec3::X), (1, DVec3::X)], &opts).unwrap();
    assert!(both.max_deviation < 1e-6, "deviation {}", both.max_deviation);
    let a = area(&both.face);
    assert!((a - 1327.968).abs() < 13.3, "area {a}");
    let wide = [DVec3::new(0.0, 0.0, 10.0), DVec3::new(80.0, 0.0, 10.0), DVec3::new(80.0, 30.0, 10.0), DVec3::new(0.0, 30.0, 10.0)];
    let a = area(&fit_surface(&wide, &[(0, DVec3::X)], &opts).unwrap().face);
    assert!((a - 3436.731).abs() < 52.0, "wide area {a}");
    let yedge = fit_surface(&pts, &[(0, DVec3::NEG_Y)], &opts).unwrap();
    let n = yedge.face.normal_at_point(pts[0]).unwrap();
    assert!(n.dot(DVec3::Y).abs() > 0.99, "normal at the corner {n}");
    let b = yedge.face.bounding_box(true).unwrap();
    assert!(b.min.z > 9.5 && b.max.z > 15.0, "y-edge box {b:?}");
    let a = area(&yedge.face);
    assert!((a - 1269.75).abs() < 31.7, "y-edge area {a}");
}


/// FeatureScript's `opCreateBSplineSurface` (std's `bSplineSurface` examples,
/// with their knots padded and control points overlapped as std does).
#[test]
fn bspline_surface_from_featurescript_definition() {
    let inch = 0.0254;
    let grid = |rows: &[&[[f64; 3]]]| -> (Vec<DVec3>, usize, usize) {
        let pts = rows.iter().flat_map(|r| r.iter().map(|p| DVec3::from_array(*p) * inch)).collect();
        (pts, rows.len(), rows[0].len())
    };
    // A bump on the XY plane: clamped, degree 2 both ways.
    let (poles, nu, nv) = grid(&[
        &[[-2., 2., 0.], [-1., 2., 0.], [0., 2., 0.], [1., 2., 0.], [2., 2., 0.]],
        &[[-2., 1., 0.], [-1., 1., 0.], [0., 1., 0.], [1., 1., 0.], [2., 1., 0.]],
        &[[-2., 0., 0.], [-1., 0., 0.], [0., 0., 1.], [1., 0., 0.], [2., 0., 0.]],
        &[[-2., -2., 0.], [-1., -2., 0.], [0., -2., 0.], [1., -2., 0.], [2., -2., 0.]],
    ]);
    let bump = BSplineSurfaceData {
        poles,
        nu,
        nv,
        weights: None,
        u_knots: vec![0.0, 0.0, 0.0, 0.1, 1.0, 1.0, 1.0],
        v_knots: vec![0.0, 0.0, 0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0, 1.0, 1.0],
        u_degree: 2,
        v_degree: 2,
        u_periodic: false,
        v_periodic: false,
    };
    let sheet = make_bspline_surface(&bump, &[], false).unwrap();
    assert!(sheet.is_valid());
    assert_eq!((sheet.count(ShapeType::Face), sheet.count(ShapeType::Edge), sheet.count(ShapeType::Solid)), (1, 4, 0));
    // Clamped: the corners are the corner control points.
    let b = sheet.bounding_box(true).unwrap();
    assert!((b.min.x + 2.0 * inch).abs() < 1e-6 && (b.max.y - 2.0 * inch).abs() < 1e-6 && (b.min.y + 2.0 * inch).abs() < 1e-6, "{b:?}");
    assert!(b.max.z > 0.1 * inch && b.max.z < inch, "{b:?}");
    let full = area(&sheet);
    // face_bspline gives the surface back in the same form (open).
    same_surface(&sheet.faces()[0].face_bspline().unwrap(), &bump);

    // Inside a square loop of four lines in (u, v): a smaller sheet.
    let line = |a: DVec2, b: DVec2| BSplineCurve2dData { poles: vec![a, b], weights: None, knots: vec![0.0, 0.0, 1.0, 1.0], degree: 1, periodic: false };
    let (p0, p1, p2, p3) = (DVec2::new(0.25, 0.25), DVec2::new(0.75, 0.25), DVec2::new(0.75, 0.75), DVec2::new(0.25, 0.75));
    let trimmed = make_bspline_surface(&bump, &[line(p0, p1), line(p1, p2), line(p2, p3), line(p3, p0)], false).unwrap();
    assert!(trimmed.is_valid());
    assert_eq!((trimmed.count(ShapeType::Face), trimmed.count(ShapeType::Edge)), (1, 4));
    let a = area(&trimmed);
    assert!(a > 0.05 * full && a < 0.6 * full, "{a} of {full}");
    // An open loop is refused.
    assert!(make_bspline_surface(&bump, &[line(p0, p1), line(p1, p2), line(p2, p3)], false).is_err());
    // So are knots that don't fit the control points.
    let mut bad = bump.clone();
    bad.u_knots.pop();
    assert!(make_bspline_surface(&bad, &[], false).is_err());

    // A sheared tube: periodic in u (4 rows + the 2 overlapping ones), linear in v.
    let (poles, nu, nv) = grid(&[
        &[[0., 0., 1.], [-1., 0., 0.], [-2., 0., -1.]],
        &[[1., 1., 1.], [0., 1., 0.], [-1., 1., -1.]],
        &[[2., 0., 1.], [1., 0., 0.], [0., 0., -1.]],
        &[[1., -1., 1.], [0., -1., 0.], [-1., -1., -1.]],
        &[[0., 0., 1.], [-1., 0., 0.], [-2., 0., -1.]],
        &[[1., 1., 1.], [0., 1., 0.], [-1., 1., -1.]],
    ]);
    let tube = BSplineSurfaceData {
        poles,
        nu,
        nv,
        weights: None,
        u_knots: vec![-0.5, -0.25, 0.0, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5],
        v_knots: vec![0.0, 0.0, 0.5, 1.0, 1.0],
        u_degree: 2,
        v_degree: 1,
        u_periodic: true,
        v_periodic: false,
    };
    let t = make_bspline_surface(&tube, &[], true).unwrap();
    // Periodic in u: the overlapping rows and the unrolled knots come back.
    same_surface(&t.faces()[0].face_bspline().unwrap(), &tube);
    // Closed round u: one face with a seam (two end loops + the seam), and no
    // solid since its ends are open.
    assert!(t.is_valid());
    assert_eq!((t.count(ShapeType::Face), t.count(ShapeType::Edge), t.count(ShapeType::Solid)), (1, 3, 0));

    // A torus-like net periodic both ways (8 x 8 + overlaps): with make_solid, a solid.
    let (big, small) = (0.03, 0.01);
    let ring = |i: usize, j: usize| {
        let (a, b) = (2.0 * PI * (i % 8) as f64 / 8.0, 2.0 * PI * (j % 8) as f64 / 8.0);
        DVec3::new((big + small * b.cos()) * a.cos(), (big + small * b.cos()) * a.sin(), small * b.sin())
    };
    let knots: Vec<f64> = (0..13).map(|i| (i as f64 - 2.0) / 8.0).collect();
    let torus = BSplineSurfaceData {
        poles: (0..10).flat_map(|i| (0..10).map(move |j| (i, j))).map(|(i, j)| ring(i, j)).collect(),
        nu: 10,
        nv: 10,
        weights: None,
        u_knots: knots.clone(),
        v_knots: knots,
        u_degree: 2,
        v_degree: 2,
        u_periodic: true,
        v_periodic: true,
    };
    let solid = make_bspline_surface(&torus, &[], true).unwrap();
    assert!(solid.is_valid());
    assert_eq!(solid.count(ShapeType::Solid), 1);
    let v = volume_properties(&solid).unwrap().mass;
    let exact = 2.0 * PI * PI * big * small * small; // the torus through the net (the spline lies inside)
    assert!(v > 0.6 * exact && v < exact, "{v} vs {exact}");
    assert_eq!(make_bspline_surface(&torus, &[], false).unwrap().count(ShapeType::Solid), 0);
}

/// Wrapped onto a cylinder, the plate's sides along the axis are lines and
/// the sides around it are arcs, as in Onshape (std sheet metal Bend calls
/// evLine on the wrapped bend's edges).
#[test]
fn wrapped_straight_sides_are_lines_and_arcs() {
    let (face, plane) = holed_plate();
    let src = Developable::Plane { origin: plane.origin, x_dir: DVec3::X, normal: DVec3::Z };
    let dst = cylinder_x();
    let a_s = src.flat(DVec3::new(0.0, 0.0, 10.0), 0.0);
    let a_d = dst.flat(DVec3::new(0.0, 0.0, 10.0), 0.0);
    let (_, _, sn) = src.flat_axes(a_s, 0.0);
    let (_, _, dn) = dst.flat_axes(a_d, 0.0);
    let mirror = (sn.dot(DVec3::Z) > 0.0) != (dn.dot(DVec3::Z) > 0.0);
    let pl = Placement2d::align(a_s, DVec2::X, a_d, DVec2::Y, mirror);
    let out = wrap_faces(std::slice::from_ref(&face), &src, 0.0, &dst, 0.0, &pl, 1e-7).unwrap().shape;
    let kinds: Vec<String> = out.edges().iter().map(|e| format!("{:?}", e.edge_info().unwrap().curve).split([' ', '{', '(']).next().unwrap_or_default().to_string()).collect();
    let (mut lines, mut arcs) = (0, 0);
    for e in out.edges() {
        let i = e.edge_info().unwrap();
        let along = (i.end - i.start).normalize_or_zero().dot(DVec3::X).abs() > 1.0 - 1e-9;
        match i.curve {
            Curve::Line { .. } if along => lines += 1,
            Curve::Circle { radius, .. } if (radius - 10.0).abs() < 1e-7 => arcs += 1,
            _ => {}
        }
    }
    assert_eq!((lines, arcs), (2, 2), "{kinds:?}");
}

/// Two B-spline surfaces in FeatureScript's form, equal to 1e-9.
fn same_surface(got: &BSplineSurfaceData, want: &BSplineSurfaceData) {
    let near = |a: &[f64], b: &[f64]| a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-9);
    assert_eq!((got.nu, got.nv, got.u_degree, got.v_degree, got.u_periodic, got.v_periodic), (want.nu, want.nv, want.u_degree, want.v_degree, want.u_periodic, want.v_periodic));
    assert!(near(&got.u_knots, &want.u_knots) && near(&got.v_knots, &want.v_knots), "knots {:?} {:?}", got.u_knots, got.v_knots);
    assert!(got.poles.iter().zip(&want.poles).all(|(a, b)| a.distance(*b) < 1e-9), "poles {:?}", got.poles);
    assert_eq!(got.weights.is_some(), want.weights.is_some());
}

/// FILL-G1-DOME: a fill G1 to a shelled box's four outer walls (live 1739 FI2 builds a dome with a warning).
#[test]
#[ignore = "T2: probe"]
fn fill_g1_on_a_shelled_box_probe() {
    let b = make_box_corners(DVec3::ZERO, DVec3::new(60.0, 40.0, 20.0)).unwrap();
    let top: Vec<Shape> = b.faces().into_iter().filter(|f| f.centroid().unwrap().z > 19.99).collect();
    let s = shell_solid(&b, &top, 2.0, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    let faces = s.faces();
    // The outer top edges (z 20, on the outer walls) and each one's outer wall.
    let mut boundary = Vec::new();
    for e in s.edges() {
        let Ok(i) = e.edge_info() else { continue };
        let m = (i.start + i.end) * 0.5;
        if i.start.z < 19.99 || i.end.z < 19.99 || !(m.x.abs() < 1e-6 || (m.x - 60.0).abs() < 1e-6 || m.y.abs() < 1e-6 || (m.y - 40.0).abs() < 1e-6) {
            continue;
        }
        let wall = faces.iter().find(|f| f.index_of(&e, ShapeType::Edge).is_some() && f.centroid().unwrap().z < 19.0).cloned();
        boundary.push(FillEdge { edge: e.clone(), support: wall, continuity: Continuity::Tangent });
    }
    println!("{} boundary edges, supports {}", boundary.len(), boundary.iter().filter(|b| b.support.is_some()).count());
    let loose: Vec<FillEdge> = boundary.iter().map(|b| FillEdge { continuity: Continuity::TangentLoose, ..b.clone() }).collect();
    match fill_surface(&boundary, &[]).or_else(|_| fill_surface(&loose, &[])) {
        Ok(r) => {
            println!("fill: {} faces, area {:.4} (live 4327.5624)", r.shape.count(ShapeType::Face), surface_properties(&r.shape).unwrap().mass);
            let bb = r.shape.bounding_box(true).unwrap();
            println!("bounds {:?} {:?} (live z 20 .. 42.969)", bb.min, bb.max);
            for (x, y) in [(30.0, 20.0), (30.0, 8.0), (30.0, 4.0), (6.5, 20.0), (54.5, 20.0), (2.5, 2.5), (2.5, 17.5)] {
                let l = make_line(DVec3::new(x, y, 0.0), DVec3::new(x, y, 60.0)).unwrap();
                let d = distance(&l, &r.shape).unwrap();
                println!("z at ({x}, {y}): {:?}", d.point_b.z);
            }
            let f = &r.shape.faces()[0];
            for p in [DVec3::new(0.0, 20.0, 20.0), DVec3::new(0.0, 14.0, 20.0), DVec3::new(30.0, 0.0, 20.0), DVec3::new(20.0, 0.0, 20.0), DVec3::new(60.0, 20.0, 20.0), DVec3::new(30.0, 40.0, 20.0), DVec3::new(5.0, 0.0, 20.0)] {
                let n = f.normal_at_point(p).unwrap();
                println!("normal at {p:?}: {n:?}, {:.4} deg from horizontal", n.z.abs().asin().to_degrees());
            }
        }
        Err(e) => println!("fill failed: {e}"),
    }
}

/// Live 1805's FI2 sheet (G1 Fill of a 60 x 40 box shelled 2 mm, top removed): its surface.
#[test]
#[ignore = "T2: probe"]
fn fill_g1_live_dome_probe() {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell/fi2-fill-live.x_t");
    let s = read_parasolid(&p, LengthUnit::Millimeter).unwrap();
    for f in s.faces() {
        println!("face area {:.4} {:?}", surface_properties(&f).unwrap().mass, f.face_surface().map(|s| format!("{s:?}").chars().take(80).collect::<String>()));
        if let Ok(b) = f.face_bspline() {
            println!("deg {} x {}, poles {} x {}, rational {}, uk {:?}\nvk {:?}", b.u_degree, b.v_degree, b.nu, b.nv, b.weights.is_some(), b.u_knots, b.v_knots);
            for i in 0..b.nu {
                let row: Vec<String> = (0..b.nv).map(|j| { let q = b.poles[i * b.nv + j]; format!("({:.3},{:.3},{:.3})", q.x, q.y, q.z) }).collect();
                println!("{i}: {}", row.join(" "));
            }
        }
    }
    for e in s.edges() { if let Ok(i) = e.edge_info() { println!("edge {:?} -> {:?}", i.start, i.end); } }
}

/// FS-WAVE-SPRING (dx's FeatureScript corpus, cf-wave-spring, live +916.533 mm³ in a ±12.5 mm box): the community
/// Wave Spring's strip (a loft between two 595-point fit splines, ten wavy turns) thickened 0.5 mm stays on the strip.
/// OCCT's simple offset built its edges on the offset surface with 30 segments and they flew off it (patch 0020).
#[test]
fn a_long_wavy_strip_thickens_along_it() {
    let (ro, ri, th) = (0.0125, 0.010, 0.0005);
    let (waves, turns) = (5.5, 10.0 - 0.5 / 5.5);
    let free = (0.025 + 0.02 * 2.0 * th) / (1.0 - 1.0 / (waves * turns) + 1.0 / turns);
    let wave_h = (free / turns - th) / 2.0 - 0.02 * th;
    let (mut outer, mut inner) = (Vec::new(), Vec::new());
    let mut t = 0.0;
    while t <= 1.0 + 1e-8 {
        let a = 2.0 * PI * t * turns;
        let z = wave_h * (waves * a).cos() + free * t;
        outer.push(DVec3::new(ro * a.cos(), ro * a.sin(), z));
        inner.push(DVec3::new(ri * a.cos(), ri * a.sin(), z));
        t += 1.0 / (60.0 * turns);
    }
    let a = make_interpolated_spline(&outer, &[], false).unwrap();
    let b = make_interpolated_spline(&inner, &[], false).unwrap();
    let strip = loft(&[a, b], &LoftOptions { solid: false, ..Default::default() }).unwrap().shape;
    let helices: Vec<f64> = strip.edges().iter().map(|e| e.length().unwrap()).filter(|l| *l > 0.1).collect();
    let r = thicken(&strip, 0.0, th).unwrap().shape;
    assert!(r.is_valid());
    // Each helix and its offset, within the wall's reach of each other's length (the 30-segment ones were 10 % short).
    let mut long: Vec<f64> = r.edges().iter().map(|e| e.length().unwrap()).filter(|l| *l > 0.1).collect();
    long.sort_by(f64::total_cmp);
    assert_eq!(long.len(), 4, "{long:?}");
    for (k, l) in long.iter().enumerate() {
        let h = if k < 2 { helices.iter().copied().fold(f64::MAX, f64::min) } else { helices.iter().copied().fold(0.0, f64::max) };
        assert!((l - h).abs() < 0.01 * h, "{} mm beside a {} mm helix", l * 1e3, h * 1e3);
    }
}

/// SETBACK-FILL-PATCH: a G1 fill round a setback corner (cf-setback-fillet's Setback Fillet 1, its first corner: six
/// edges, each tangent to its fillet or plane) as Parasolid's: the least bending inside the boundary over the plane
/// that fits it. Live's patch JcC is 26.0706 mm² (live 2061 / 2104, exact); OCCT's plate made 26.929. T1.
#[test]
fn a_g1_fill_of_a_setback_corner_bends_least_inside_its_boundary() {
    set_working_scale(1000.0).unwrap();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/fill/setback-corner-1.brep");
    let s = read_brep(&path).unwrap();
    let all = s.edges();
    let faces = s.faces();
    let boundary: Vec<FillEdge> = [0usize, 6, 11, 12, 17, 18]
        .iter()
        .map(|&i| {
            let e = all[i].clone();
            let support = faces.iter().find(|f| f.edges().iter().any(|x| x.is_same(&e))).cloned();
            FillEdge { edge: e, support, continuity: Continuity::Tangent }
        })
        .collect();
    let r = fill_surface(&boundary, &[]).unwrap().shape;
    assert!(r.is_valid());
    let a = area(&r) * 1e6;
    assert!((a - 26.0706).abs() < 0.05, "{a} mm², live 26.0706");
}

/// A G2 fill matches the support's curvature across each edge, as live's Fill (c2-body-draft-naming's Fill 1 of three
/// G2 edges): a three-sided hole in a sphere filled G2 to it bends across its edges as the sphere does (1.2 % off on
/// Linux, 5.8 % on macOS arm64, whose fairing settles elsewhere; G1 alone, 26 %). The edges don't share their ends. T1.
#[test]
fn a_g2_fill_of_a_hole_in_a_sphere_follows_the_sphere() {
    set_working_scale(1000.0).unwrap();
    let r = 0.01;
    let sphere = make_sphere(&Plane::from_normal(DVec3::ZERO, DVec3::Z), r, 2.0 * PI).unwrap();
    let face = sphere.faces()[0].clone();
    let corner = |k: usize| {
        let (polar, az) = (35f64.to_radians(), 2.0 * PI * k as f64 / 3.0);
        DVec3::new(polar.sin() * az.cos(), polar.sin() * az.sin(), polar.cos()) * r
    };
    let on_sphere = |a: DVec3, b: DVec3, t: f64| a.lerp(b, t).normalize() * r;
    // The fill's curvature across its edges, as a share of the sphere's: the worst of a few points along each.
    let fill = |continuity: Continuity| -> f64 {
        let boundary: Vec<FillEdge> = (0..3)
            .map(|k| {
                let pts: Vec<DVec3> = (0..=16).map(|j| on_sphere(corner(k), corner((k + 1) % 3), j as f64 / 16.0)).collect();
                FillEdge { edge: make_edge_on(&face, &pts).unwrap(), support: Some(face.clone()), continuity }
            })
            .collect();
        let f = fill_surface(&boundary, &[]).unwrap().shape;
        assert!(f.is_valid());
        let f = f.faces()[0].clone();
        let mut worst = 0f64;
        for k in 0..3 {
            for t in [0.25, 0.5, 0.75] {
                let (a, b) = (corner(k), corner((k + 1) % 3));
                let p = on_sphere(a, b, t);
                let along = (on_sphere(a, b, t + 1e-3) - on_sphere(a, b, t - 1e-3)).normalize();
                let pr = f.project_point(p).unwrap();
                let [su, sv, suu, suv, svv, n] = f.d2_at_uvs(&[DVec2::new(pr.u, pr.v)]).unwrap()[0];
                let n = n.normalize();
                let across = n.cross(along).normalize();
                let (e, ff, g) = (su.dot(su), su.dot(sv), sv.dot(sv));
                let (cu, cv) = (across.dot(su), across.dot(sv));
                let det = e * g - ff * ff;
                let (du, dv) = ((g * cu - ff * cv) / det, (e * cv - ff * cu) / det);
                let normal = (n.dot(suu) * du * du + 2.0 * n.dot(suv) * du * dv + n.dot(svv) * dv * dv) / (e * du * du + 2.0 * ff * du * dv + g * dv * dv);
                worst = worst.max((normal.abs() * r - 1.0).abs());
            }
        }
        worst
    };
    let g2 = fill(Continuity::Curvature);
    assert!(g2 < 0.1, "G2 fill's curvature across its edges {} % off the sphere's", g2 * 100.0);
}

/// A B-surface bounded by its parameter box with dense C2 knots (live.igs' cf-spur-gear flanks: cubic, 45 knots; ours
/// read each 0.4 % short): its area as its fine mesh's.
#[test]
fn a_bsurface_with_dense_knots_integrates_to_its_area() {
    let (nx, ny) = (61, 4);
    let mm = 1e-3;
    let heights: Vec<f64> = (0..nx).flat_map(|i| (0..ny).map(move |j| 2.0 * mm * (i as f64 * 0.7).sin() + 0.3 * mm * j as f64)).collect();
    let face = bspline_surface_from_grid(&Plane::from_normal(DVec3::ZERO, DVec3::Z), 0.0, mm, 0.0, 3.0 * mm, &heights, nx, ny, 3, 1e-9).unwrap();
    let area = surface_properties(&face).unwrap().mass;
    let m = tessellate(&face, 1e-9, 0.02, false).unwrap();
    let p = |i: u32| DVec3::from(m.positions[i as usize].map(f64::from));
    let mesh: f64 = m.indices.chunks(3).map(|t| (p(t[1]) - p(t[0])).cross(p(t[2]) - p(t[0])).length() / 2.0).sum();
    assert!((area - mesh).abs() < 2e-5 * mesh, "area {} mm², its mesh's {}", area / (mm * mm), mesh / (mm * mm));
}

/// A free-form face a Boolean built again is the old one, more than 32 knot spans long too (c2-impeller-loft's chamfer
/// at the holder pipe took 1.5 s for five such faces); one dented inside its outline is not.
#[test]
fn a_rebuilt_long_spline_face_lies_on_the_old_one() {
    let (nx, ny, mm) = (61, 7, 1e-3);
    let sheet = |dent: f64| {
        let z = |i: usize, j: usize| 2.0 * mm * (i as f64 * 0.7).sin() + if (i, j) == (30, 3) { dent } else { 0.0 };
        let heights: Vec<f64> = (0..nx).flat_map(|i| (0..ny).map(move |j| z(i, j))).collect();
        bspline_surface_from_grid(&Plane::from_normal(DVec3::ZERO, DVec3::Z), 0.0, mm, 0.0, 3.0 * mm, &heights, nx, ny, 3, 1e-9).unwrap()
    };
    let face = sheet(0.0);
    assert!(face.faces()[0].face_bspline().unwrap().u_knots.len() > 40);
    let on = |f: &Shape| face_lies_on(&f.faces()[0], &face, 1e-7).unwrap();
    assert!(on(&sheet(0.0)));
    assert!(!on(&sheet(0.2 * mm)));
}

/// Live (suite truth 11-18, c2-surf-workshop-boundary / -split's Boundary surface 1): two U and two V cubic Béziers
/// give the bilinearly blended Coons patch, one bicubic B-spline of 4 x 4 poles, 3762.6094 mm2, its middle at
/// (-1.953, -32.284, 20.404) mm.
#[test]
fn a_coons_patch_of_four_beziers_is_lives_boundary_surface() {
    let bezier = |p: [[f64; 3]; 4]| {
        let poles: Vec<DVec3> = p.iter().map(|q| DVec3::from(*q) * 1e-3).collect();
        make_bspline(&poles, None, &[0.0, 1.0], &[4, 4], 3, false).unwrap()
    };
    let front = bezier([[-25.0, 0.0, 50.003853], [-12.310798, 0.0, 39.898601], [2.599354, 0.0, 41.083458], [25.0, 0.0, 48.350553]]);
    let top = bezier([[-25.0, -54.299746, 0.0], [-8.985328, -62.557317, 0.0], [8.280489, -63.558228, 0.0], [25.0, -45.291491, 0.0]]);
    let right = bezier([[25.0, -45.291491, 0.0], [25.0, -24.299338, 2.765952], [25.0, -24.959569, 46.527136], [25.0, 0.0, 48.350553]]);
    let left = bezier([[-25.0, -54.299746, 0.0], [-25.0, -48.224552, 31.393944], [-25.0, -14.976384, 12.721917], [-25.0, 0.0, 50.003853]]);
    // The sides in any order and sense: u0 / u1 and v0 / v1 opposite.
    let r = coons_surface(&[vec![front.clone()], vec![top.clone()], vec![left.clone()], vec![right.clone()]]).unwrap();
    assert_eq!(r.shape.faces().len(), 1);
    assert!((area(&r.shape) * 1e6 - 3762.6094).abs() < 1e-3, "{}", area(&r.shape) * 1e6);
    let mid = DVec3::new(-1.953, -32.284, 20.404) * 1e-3;
    let d = distance(&r.shape, &make_vertex(mid).unwrap()).unwrap().distance;
    assert!(d < 1e-6, "{d}");
    // Sides that don't meet at four corners: no patch.
    assert!(coons_surface(&[vec![front.clone()], vec![top.clone()], vec![left.clone()], vec![left]]).is_err());
}

/// Live's Boundary surface with two arcs for sides (live bsurf-g1-second-derivative-1201 case ta: a 60 x 40 x 20 block's
/// top back edge, a spline at y 80, R 50 arcs at x 0 and 60): the bilinear Coons patch of the four sides, each arc run by
/// its angle, 3089.62397 mm² (live's arcs are 7-pole cubics within 0.24 um of R 50).
#[test]
fn a_coons_patch_with_arc_sides_runs_them_by_angle_as_live() {
    let mm = |x: f64, y: f64, z: f64| DVec3::new(x, y, z) * 1e-3;
    let line = make_line(mm(60.0, 40.0, 20.0), mm(0.0, 40.0, 20.0)).unwrap();
    let poles = [mm(60.0, 80.0, 40.0), mm(52.906844, 80.0, 40.916091), mm(39.717214, 80.0, 42.260926), mm(19.508225, 80.0, 62.079481), mm(6.184968, 80.0, 47.220834), mm(0.0, 80.0, 40.0)];
    let spline = make_bspline(&poles, None, &[0.0, 0.318199442273451, 0.649593473988644, 1.0], &[4, 1, 1, 4], 3, false).unwrap();
    let arc = |x: f64| make_arc(mm(x, 40.0, 70.0), DVec3::X, -DVec3::Z, 0.05, 0.0, (0.8f64).atan2(0.6)).unwrap();
    let r = coons_surface(&[vec![line], vec![spline], vec![arc(60.0)], vec![arc(0.0)]]).unwrap();
    assert_eq!(r.shape.faces().len(), 1);
    assert!((area(&r.shape) * 1e6 - 3089.624).abs() < 0.01, "{}", area(&r.shape) * 1e6);
}

/// A Boundary surface side held in curvature bends across it as its support does (live PIPE-BSURF 12-10: within 1e-5/mm
/// mid-side): a patch continuing a quarter cylinder R 20 between two cubic sides that leave it tangent but bend 1.81 times
/// as much, held to it along one straight edge, bends across that edge at 1/R; held only tangent, as its sides. T1.
#[test]
fn a_coons_side_held_in_curvature_bends_as_its_support() {
    let (r, h) = (0.02, 0.04);
    let cyl = make_cylinder(&Plane::from_normal(DVec3::ZERO, DVec3::X), r, h, PI / 2.0).unwrap();
    let face = cyl.faces().into_iter().find(|f| !f.is_planar()).unwrap();
    let lines: Vec<Shape> = face.edges().into_iter().filter(|e| e.endpoints().is_ok_and(|(a, b)| (a - b).normalize().cross(DVec3::X).length() < 1e-9)).collect();
    assert_eq!(lines.len(), 2);
    let radial = |e: &Shape| e.endpoints().unwrap().0.with_x(0.0).normalize();
    let (ra, rb) = (radial(&lines[0]), radial(&lines[1]));
    let w = -rb;
    let x = |t: f64| DVec3::X * t;
    let far = make_line(w * r, x(h) + w * r).unwrap();
    // Sides leaving tangent to the cylinder but bending 1.81 times as much (a cubic with arms 0.45 R).
    let side = |at: f64| {
        let (a, b) = (x(at) + ra * r, x(at) + w * r);
        make_bspline(&[a, a + w * 0.45 * r, b + ra * 0.45 * r, b], None, &[0.0, 1.0], &[4, 4], 3, false).unwrap()
    };
    let across = |continuity: Continuity| -> f64 {
        let held = FillEdge { edge: lines[0].clone(), support: Some(face.clone()), continuity };
        let free = |e: Shape| FillEdge { edge: e, support: None, continuity: Continuity::Position };
        let patch = coons_surface_held(&[vec![held], vec![free(far.clone())], vec![free(side(0.0))], vec![free(side(h))]], [1.0; 4]).unwrap().shape;
        let f = patch.faces()[0].clone();
        // The normal curvature across the edge (along w) mid-side, in units of 1/R.
        let pr = f.project_point(x(h / 2.0) + ra * r).unwrap();
        let [su, sv, suu, suv, svv, nn] = f.d2_at_uvs(&[DVec2::new(pr.u, pr.v)]).unwrap()[0];
        let nn = nn.normalize();
        let (e, ff, g) = (su.dot(su), su.dot(sv), sv.dot(sv));
        let (cu, cv) = (w.dot(su), w.dot(sv));
        let det = e * g - ff * ff;
        let (du, dv) = ((g * cu - ff * cv) / det, (e * cv - ff * cu) / det);
        (nn.dot(suu) * du * du + 2.0 * nn.dot(suv) * du * dv + nn.dot(svv) * dv * dv).abs() / (e * du * du + 2.0 * ff * du * dv + g * dv * dv) * r
    };
    let g2 = across(Continuity::Curvature);
    // (The sides' own bend at the corners gives way as (1 - u)^5 along the edge, as live's bsurf-held2-1207.)
    assert!((g2 - 1.0 - 0.81 / 16.0).abs() < 0.01, "held in curvature: {g2} x the cylinder's");
    let g1 = across(Continuity::Tangent);
    assert!((g1 - 1.81).abs() < 0.05, "held tangent: {g1} x the cylinder's");
}

/// A Boundary surface side held in curvature blends the support's second derivative across the whole patch (live
/// bsurf-g1-second-derivative-1201 case tc: a 60 x 40 x 20 block's top back edge held to the flat top in curvature, a
/// spline at y 80, R 50 arcs at x 0 and 60): 3112.59969 mm² where the plain patch has 3089.62397, and live's points. T1.
#[test]
fn a_coons_side_held_in_curvature_bends_the_whole_patch_as_live() {
    let mm = |x: f64, y: f64, z: f64| DVec3::new(x, y, z) * 1e-3;
    let block = make_box_corners(mm(0.0, 0.0, 0.0), mm(60.0, 40.0, 20.0)).unwrap();
    let top = block.faces().into_iter().find(|f| f.edges().iter().all(|e| e.endpoints().is_ok_and(|(a, b)| (a.z - 0.02).abs() < 1e-9 && (b.z - 0.02).abs() < 1e-9))).unwrap();
    let edge = top.edges().into_iter().find(|e| e.endpoints().is_ok_and(|(a, b)| (a.y - 0.04).abs() < 1e-9 && (b.y - 0.04).abs() < 1e-9)).unwrap();
    let poles = [mm(60.0, 80.0, 40.0), mm(52.906844, 80.0, 40.916091), mm(39.717214, 80.0, 42.260926), mm(19.508225, 80.0, 62.079481), mm(6.184968, 80.0, 47.220834), mm(0.0, 80.0, 40.0)];
    let spline = make_bspline(&poles, None, &[0.0, 0.318199442273451, 0.649593473988644, 1.0], &[4, 1, 1, 4], 3, false).unwrap();
    let arc = |x: f64| make_arc(mm(x, 40.0, 70.0), DVec3::X, -DVec3::Z, 0.05, 0.0, (0.8f64).atan2(0.6)).unwrap();
    let free = |e: Shape| FillEdge { edge: e, support: None, continuity: Continuity::Position };
    let of = |continuity: Continuity, magnitude: f64| {
        let held = FillEdge { edge: edge.clone(), support: Some(top.clone()), continuity };
        coons_surface_held(&[vec![held], vec![free(spline.clone())], vec![free(arc(60.0))], vec![free(arc(0.0))]], [magnitude, 1.0, 1.0, 1.0]).unwrap().shape
    };
    // (Held tangent at magnitude 2, case td; 3106.34 at magnitude 1.)
    let tangent = area(&of(Continuity::Tangent, 2.0)) * 1e6;
    assert!((tangent - 3182.31871).abs() < 0.3, "{tangent}");
    let patch = of(Continuity::Curvature, 1.0);
    assert!((area(&patch) * 1e6 - 3112.59969).abs() < 0.02, "{}", area(&patch) * 1e6);
    for p in [mm(44.5764, 62.3604, 26.589), mm(29.7453, 51.4875, 21.6951), mm(29.4905, 62.3604, 28.9745), mm(14.2896, 72.0372, 39.6233)] {
        let d = distance(&patch, &make_vertex(p).unwrap()).unwrap().distance;
        assert!(d < 1e-6, "{:.5} mm off live at {p}", d * 1e3);
    }
}

/// Both sides of a Boundary surface held in curvature, or one of them (live bsurf-held2-1207, S cases h22 and h21: two
/// blocks' level top edges, sides of two R 25 arcs, whose bend at the corners the held curvature gives way to):
/// 2790.68902 and 2791.01510 mm², 2781.88284 held tangent only. T1.
#[test]
fn a_coons_patch_between_two_held_sides_is_as_live() {
    let mm = |x: f64, y: f64, z: f64| DVec3::new(x, y, z) * 1e-3;
    let top_edge = |lo: DVec3, hi: DVec3, y: f64| {
        let top = make_box_corners(lo, hi).unwrap().faces().into_iter().find(|f| f.edges().iter().all(|e| e.endpoints().is_ok_and(|(a, b)| (a.z - hi.z).abs() < 1e-9 && (b.z - hi.z).abs() < 1e-9))).unwrap();
        let edge = top.edges().into_iter().find(|e| e.endpoints().is_ok_and(|(a, b)| (a.y - y).abs() < 1e-9 && (b.y - y).abs() < 1e-9)).unwrap();
        (edge, top)
    };
    let (low, high) = (top_edge(mm(0.0, 0.0, 0.0), mm(60.0, 40.0, 20.0), 0.04), top_edge(mm(0.0, 80.0, 20.0), mm(60.0, 100.0, 40.0), 0.08));
    let turn = (0.8f64).atan2(0.6);
    let free = |e: Shape| FillEdge { edge: e, support: None, continuity: Continuity::Position };
    let s = |x: f64| vec![free(make_arc(mm(x, 40.0, 45.0), DVec3::X, -DVec3::Z, 0.025, 0.0, turn).unwrap()), free(make_arc(mm(x, 80.0, 15.0), DVec3::X, DVec3::Z, 0.025, 0.0, turn).unwrap())];
    let held = |(e, f): &(Shape, Shape), continuity: Continuity| vec![FillEdge { edge: e.clone(), support: Some(f.clone()), continuity }];
    let of = |a: Continuity, b: Continuity| area(&coons_surface_held(&[held(&low, a), held(&high, b), s(0.0), s(60.0)], [1.0; 4]).unwrap().shape) * 1e6;
    for (name, ours, live) in [("tangent", of(Continuity::Tangent, Continuity::Tangent), 2781.88284), ("both", of(Continuity::Curvature, Continuity::Curvature), 2790.68902), ("one", of(Continuity::Curvature, Continuity::Tangent), 2791.0151)] {
        assert!((ours - live).abs() < 0.02, "{name}: {ours}, live {live}");
    }
    // Magnitudes (live bsurf-mag-1207 s13 and s02): 1 and 3 with both held, 2 with the low side free.
    let high_at = |m: f64, low_side: Vec<FillEdge>| area(&coons_surface_held(&[low_side, held(&high, Continuity::Tangent), s(0.0), s(60.0)], [1.0, m, 1.0, 1.0]).unwrap().shape) * 1e6;
    for (ours, live) in [(high_at(3.0, held(&low, Continuity::Tangent)), 2854.5192), (high_at(2.0, vec![free(low.0.clone())]), 2800.5196)] {
        assert!((ours - live).abs() < 0.02, "magnitude: {ours}, live {live}");
    }
}

/// A side interpolated through many points (a side of an earlier held patch has a knot at each of its 41) gives the patch
/// of the smooth curve it follows: an opening in an R 50 sphere held in curvature all round, one side as its arc and as a
/// spline through 41 of its points. T1.
#[test]
fn a_coons_side_with_many_knots_gives_the_patch_of_its_smooth_curve() {
    let r = 0.05;
    let ball = make_sphere(&Plane::new(DVec3::ZERO, DVec3::Z, DVec3::X), r, 2.0 * PI).unwrap().faces().remove(0);
    let (south, north, east) = (10f64.to_radians(), 50f64.to_radians(), 60f64.to_radians());
    let level = |lat: f64| make_arc(DVec3::Z * r * lat.sin(), DVec3::Z, DVec3::X, r * lat.cos(), 0.0, east).unwrap();
    let upright = |lon: f64| make_arc(DVec3::ZERO, DVec3::new(lon.sin(), -lon.cos(), 0.0), DVec3::new(lon.cos(), lon.sin(), 0.0), r, south, north).unwrap();
    let points: Vec<DVec3> = (0..=40).map(|i| south + (north - south) * i as f64 / 40.0).map(|a| DVec3::new(a.cos(), 0.0, a.sin()) * r).collect();
    let held = |e: Shape| vec![FillEdge { edge: e, support: Some(ball.clone()), continuity: Continuity::Curvature }];
    let of = |west: Shape| area(&coons_surface_held(&[held(level(south)), held(level(north)), held(west), held(upright(east))], [1.0; 4]).unwrap().shape) * 1e6;
    let (arc, spline) = (of(upright(0.0)), of(make_interpolated_spline(&points, &[], false).unwrap()));
    assert!((arc - spline).abs() < 0.05, "{arc} mm² by the arc, {spline} by the spline");
}

/// Two patches side by side between two half cylinders (live boundary-blend-two-1223: R 15 below, R 8 above and off centre,
/// three degree-7 bridging curves), the second held to the first; and the first with one rim held in curvature. T1.
#[test]
fn coons_patches_between_two_half_cylinders_are_as_live() {
    let mm = |p: [f64; 3]| DVec3::from(p) * 1e-3;
    // A quarter of a rim from `from` (a unit vector) toward `to`, with its cylinder's face.
    let rim = |c: [f64; 3], r: f64, from: DVec3, to: DVec3, up: f64| {
        let arc = make_arc(mm(c), from.cross(to), from, r * 1e-3, 0.0, PI / 2.0).unwrap();
        let face = extrude(&arc, DVec3::Z * up * 1e-3).unwrap().shape.faces().remove(0);
        let edge = face.edges().into_iter().find(|e| e.endpoints().is_ok_and(|(a, b)| (a.z - c[2] * 1e-3).abs() < 1e-9 && (b.z - c[2] * 1e-3).abs() < 1e-9)).unwrap();
        (edge, face)
    };
    let curve = |poles: [[f64; 3]; 8]| make_bspline(&poles.map(mm), None, &[0.0, 1.0], &[8, 8], 7, false).unwrap();
    let top = curve([[15.0, 0.0, 20.0], [15.0, 0.992284882, 24.5033595], [14.9234177, 2.06574846, 29.3751381], [14.7476985, 1.61443301, 36.4881648], [18.0, 0.842535121, 46.6944445], [18.0, 0.0, 54.2907932], [18.0, 0.0, 57.1044566], [18.0, 0.0, 60.0]]);
    let mid = curve([[0.0, 15.0, 20.0], [-1.10182073, 15.0, 25.000474], [-2.29378126, 14.9055771, 30.4100362], [1.06449663, 14.6889222, 37.0466084], [6.20731668, 8.0, 46.4870672], [10.0, 8.0, 53.6603862], [10.0, 8.0, 56.7847325], [10.0, 8.0, 60.0]]);
    let bottom = curve([[-15.0, 0.0, 20.0], [-15.0, -1.15562446, 25.2446555], [-14.8961303, -2.4057904, 30.9183755], [-14.6577996, -1.88018412, 37.3209063], [2.0, -0.981224456, 46.3851835], [2.0, 0.0, 53.3507113], [2.0, 0.0, 56.6276744], [2.0, 0.0, 60.0]]);
    let (c0, c1) = ([0.0, 0.0, 20.0], [10.0, 0.0, 60.0]);
    let low = [rim(c0, 15.0, DVec3::X, DVec3::Y, -20.0), rim(c0, 15.0, DVec3::Y, -DVec3::X, -20.0)];
    let high = [rim(c1, 8.0, DVec3::X, DVec3::Y, 20.0), rim(c1, 8.0, DVec3::Y, -DVec3::X, 20.0)];
    let side = |e: &Shape, f: Option<&Shape>, continuity: Continuity| vec![FillEdge { edge: e.clone(), support: f.cloned(), continuity }];
    let (g0, g1, g2) = (Continuity::Position, Continuity::Tangent, Continuity::Curvature);
    // (Live's second patch with only the upper rim free, 800.175 mm²: ours 794.27, BOUNDARY-HELD-FREE-RIM.)
    for (a, b, live1, live2) in [(g2, g2, 744.946, Some(799.184)), (g1, g1, 744.440, Some(799.201)), (g2, g0, 764.972, None), (g0, g2, 727.046, Some(804.913)), (g0, g0, 743.094, Some(801.715))] {
        let of = |k: usize, v0: Vec<FillEdge>, v1: Vec<FillEdge>| coons_surface_held(&[side(&low[k].0, (a != g0).then_some(&low[k].1), a), side(&high[k].0, (b != g0).then_some(&high[k].1), b), v0, v1], [1.0; 4]);
        let first = of(0, side(&top, None, g0), side(&mid, None, g0)).unwrap().shape;
        assert!((area(&first) * 1e6 - live1).abs() < 0.05, "{a:?} {b:?}: {}, live {live1}", area(&first) * 1e6);
        let Some(live2) = live2 else { continue };
        let join = if a == g0 { g2 } else { a };
        let face = first.faces().remove(0);
        let shared = face.edges().into_iter().find(|e| distance(e, &make_vertex(mid.point_at(0.5).unwrap()).unwrap()).is_ok_and(|d| d.distance < 1e-6)).unwrap();
        let second = of(1, side(&shared, Some(&face), join), side(&bottom, None, g0)).unwrap().shape;
        assert!((area(&second) * 1e6 - live2).abs() < 0.06, "{a:?} {b:?}, held to the first: {}, live {live2}", area(&second) * 1e6);
        // The shared edge in cubic pieces that meet in their tangents only, 0.0003 mm off, as a Split leaves its edges: 784.03
        // where the blend took their errors for bends (c2-surf-workshop-singularities: 986 mm² for live's 964.14).
        let info = shared.edge_info().unwrap();
        let (n, h) = (16, (info.last_param - info.first_param) / 16.0);
        let at = |i: f64| shared.point_at(info.first_param + h * i).unwrap();
        let slope = |i: usize| if i == 0 { at(1e-4) - at(0.0) } else { at(i as f64) - at(i as f64 - 1e-4) } * (1e4 / 3.0);
        let mut poles: Vec<DVec3> = (0..=n).flat_map(|i| [at(i as f64) - slope(i), at(i as f64) + slope(i)]).collect();
        (poles[0], poles[2 * n + 1]) = (at(0.0), at(n as f64));
        let knots: Vec<f64> = (0..=n).map(|i| i as f64).collect();
        let mults: Vec<u32> = (0..=n).map(|i| if i == 0 || i == n { 4 } else { 2 }).collect();
        let pieces = make_bspline(&poles, None, &knots, &mults, 3, false).unwrap();
        let cut = of(1, side(&pieces, Some(&face), join), side(&bottom, None, g0)).unwrap().shape;
        assert!((area(&cut) * 1e6 - live2).abs() < 0.3, "{a:?} {b:?}, held to the first along a cut edge: {}, live {live2}", area(&cut) * 1e6);
    }
}

/// Studios saved with the older revolve edges keep v0.4.110's blend: its areas (mm²) of the patches the tests above compare
/// with live's, held tangent and in curvature, on one side, on both and all round, and with magnitudes. T1.
#[test]
fn the_old_coons_blend_gives_the_patches_of_v0_4_110() {
    let mm = |x: f64, y: f64, z: f64| DVec3::new(x, y, z) * 1e-3;
    let top_edge = |lo: DVec3, hi: DVec3, y: f64| {
        let top = make_box_corners(lo, hi).unwrap().faces().into_iter().find(|f| f.edges().iter().all(|e| e.endpoints().is_ok_and(|(a, b)| (a.z - hi.z).abs() < 1e-9 && (b.z - hi.z).abs() < 1e-9))).unwrap();
        let edge = top.edges().into_iter().find(|e| e.endpoints().is_ok_and(|(a, b)| (a.y - y).abs() < 1e-9 && (b.y - y).abs() < 1e-9)).unwrap();
        (edge, top)
    };
    let (low, high) = (top_edge(mm(0.0, 0.0, 0.0), mm(60.0, 40.0, 20.0), 0.04), top_edge(mm(0.0, 80.0, 20.0), mm(60.0, 100.0, 40.0), 0.08));
    let turn = (0.8f64).atan2(0.6);
    let free = |e: Shape| FillEdge { edge: e, support: None, continuity: Continuity::Position };
    let s = |x: f64| vec![free(make_arc(mm(x, 40.0, 45.0), DVec3::X, -DVec3::Z, 0.025, 0.0, turn).unwrap()), free(make_arc(mm(x, 80.0, 15.0), DVec3::X, DVec3::Z, 0.025, 0.0, turn).unwrap())];
    let held = |(e, f): &(Shape, Shape), continuity: Continuity| vec![FillEdge { edge: e.clone(), support: Some(f.clone()), continuity }];
    let r = 0.05;
    let ball = make_sphere(&Plane::new(DVec3::ZERO, DVec3::Z, DVec3::X), r, 2.0 * PI).unwrap().faces().remove(0);
    let (south, north, east) = (10f64.to_radians(), 50f64.to_radians(), 60f64.to_radians());
    let level = |lat: f64| make_arc(DVec3::Z * r * lat.sin(), DVec3::Z, DVec3::X, r * lat.cos(), 0.0, east).unwrap();
    let upright = |lon: f64| make_arc(DVec3::ZERO, DVec3::new(lon.sin(), -lon.cos(), 0.0), DVec3::new(lon.cos(), lon.sin(), 0.0), r, south, north).unwrap();
    let on_ball = |e: Shape| vec![FillEdge { edge: e, support: Some(ball.clone()), continuity: Continuity::Curvature }];
    let (g1, g2) = (Continuity::Tangent, Continuity::Curvature);
    let cases = [
        ("tangent", [held(&low, g1), held(&high, g1), s(0.0), s(60.0)], [1.0; 4], 2781.8805987),
        ("both in curvature", [held(&low, g2), held(&high, g2), s(0.0), s(60.0)], [1.0; 4], 2781.9655673),
        ("one in curvature", [held(&low, g2), held(&high, g1), s(0.0), s(60.0)], [1.0; 4], 2781.9230830),
        ("magnitude 3", [held(&low, g1), held(&high, g1), s(0.0), s(60.0)], [1.0, 3.0, 1.0, 1.0], 2781.8805987),
        ("one side", [vec![free(low.0.clone())], held(&high, g1), s(0.0), s(60.0)], [1.0, 2.0, 1.0, 1.0], 2781.8805987),
        ("all round", [on_ball(level(south)), on_ball(level(north)), on_ball(upright(0.0)), on_ball(upright(east))], [1.0; 4], 1550.8219163),
    ];
    for (name, sides, magnitudes, before) in &cases {
        let ours = area(&coons_surface_held_old(sides, *magnitudes).unwrap().shape) * 1e6;
        assert!((ours - before).abs() < 1e-4, "{name}: {ours}, v0.4.110 {before}");
    }
}

/// A Boundary surface side runs by its curves' own parameters unless it is held in curvature (live's pipe "Boundary
/// surface - Top" 536.16 mm², ours 539.86 by arc length): a flat patch continuing a box's top face tangent, one free side
/// a straight cubic whose parameter runs unevenly (half way at 23.75 % of its length), meets the opposite straight side
/// at its middle by parameter, not by length. T1.
#[test]
fn a_coons_side_runs_by_its_own_parameter_unless_held_in_curvature() {
    let mm = |x: f64, y: f64, z: f64| DVec3::new(x, y, z) * 1e-3;
    let block = make_box_corners(mm(0.0, 0.0, 0.0), mm(40.0, 40.0, 10.0)).unwrap();
    let top = block.faces().into_iter().find(|f| f.is_planar() && f.project_point(mm(20.0, 20.0, 10.0)).is_ok_and(|p| p.point.distance(mm(20.0, 20.0, 10.0)) < 1e-9)).unwrap();
    let edge = top.edges().into_iter().find(|e| e.endpoints().is_ok_and(|(a, b)| (a.y - 0.04).abs() < 1e-9 && (b.y - 0.04).abs() < 1e-9)).unwrap();
    let uneven = make_bspline(&[mm(0.0, 40.0, 10.0), mm(0.0, 44.0, 10.0), mm(0.0, 48.0, 10.0), mm(0.0, 80.0, 10.0)], None, &[0.0, 1.0], &[4, 4], 3, false).unwrap();
    let free = |e: Shape| FillEdge { edge: e, support: None, continuity: Continuity::Position };
    let held = FillEdge { edge, support: Some(top), continuity: Continuity::Tangent };
    let sides = [vec![held], vec![free(make_line(mm(0.0, 80.0, 10.0), mm(40.0, 80.0, 10.0)).unwrap())], vec![free(uneven)], vec![free(make_line(mm(40.0, 40.0, 10.0), mm(40.0, 80.0, 10.0)).unwrap())]];
    let patch = coons_surface_held(&sides, [1.0; 4]).unwrap().shape;
    let f = patch.faces()[0].clone();
    let uv = |p: DVec3| {
        let q = f.project_point(p).unwrap();
        DVec2::new(q.u, q.v)
    };
    // Across the patch, from the held side to the far one.
    let (near, far) = (uv(mm(0.0, 40.0, 10.0)), uv(mm(0.0, 80.0, 10.0)));
    let across = |p: DVec3| (uv(p) - near).dot(far - near) / (far - near).length_squared();
    let (by_parameter, other) = (across(mm(0.0, 49.5, 10.0)), across(mm(40.0, 60.0, 10.0)));
    assert!((by_parameter - other).abs() < 1e-6, "the uneven side's middle by parameter at {by_parameter}, the straight side's middle at {other}");
    assert!((area(&patch) * 1e6 - 1600.0).abs() < 1e-3, "{}", area(&patch) * 1e6);
}

/// A held Boundary surface side's cross derivative is the plain Coons patch's put in the support's tangent plane, so it
/// leans along the side where that one does (live's pipe "Boundary surface - Bottom": up to 47° off square, ours square
/// bulged 1.0 mm, 627.59 mm² vs live 616.74; leaning 0.32 mm, 612.39): a patch rising from a box's top face, held tangent
/// to it with sides leaving it level, whose far side's parameter runs unevenly (half way at 9.5 of 40 mm) leans mid-side by that chord's lean,
/// -10.5 / 40 along per across. T1.
#[test]
fn a_held_coons_side_leans_as_the_plain_coons_patch() {
    let mm = |x: f64, y: f64, z: f64| DVec3::new(x, y, z) * 1e-3;
    let block = make_box_corners(mm(0.0, 0.0, 0.0), mm(40.0, 40.0, 10.0)).unwrap();
    let top = block.faces().into_iter().find(|f| f.is_planar() && f.project_point(mm(20.0, 20.0, 10.0)).is_ok_and(|p| p.point.distance(mm(20.0, 20.0, 10.0)) < 1e-9)).unwrap();
    let edge = top.edges().into_iter().find(|e| e.endpoints().is_ok_and(|(a, b)| (a.y - 0.04).abs() < 1e-9 && (b.y - 0.04).abs() < 1e-9)).unwrap();
    let uneven = make_bspline(&[mm(0.0, 80.0, 30.0), mm(4.0, 80.0, 30.0), mm(8.0, 80.0, 30.0), mm(40.0, 80.0, 30.0)], None, &[0.0, 1.0], &[4, 4], 3, false).unwrap();
    let free = |e: Shape| FillEdge { edge: e, support: None, continuity: Continuity::Position };
    let held = FillEdge { edge, support: Some(top), continuity: Continuity::Tangent };
    // The other sides leave the top face level (so the patch can stay tangent to it at the corners).
    let rise = |x: f64| make_bspline(&[mm(x, 40.0, 10.0), mm(x, 160.0 / 3.0, 10.0), mm(x, 200.0 / 3.0, 30.0), mm(x, 80.0, 30.0)], None, &[0.0, 1.0], &[4, 4], 3, false).unwrap();
    let sides = [vec![held], vec![free(uneven)], vec![free(rise(0.0))], vec![free(rise(40.0))]];
    let f = coons_surface_held(&sides, [1.0; 4]).unwrap().shape.faces()[0].clone();
    let q = f.project_point(mm(20.0, 40.0, 10.0)).unwrap();
    let [su, sv, ..] = f.d2_at_uvs(&[DVec2::new(q.u, q.v)]).unwrap()[0];
    let d = if su.y.abs() > sv.y.abs() { su } else { sv };
    assert!(d.z.abs() < 1e-6 * d.length(), "the cross derivative leaves the support's plane: {d}");
    let lean = d.x / d.y;
    assert!((lean + 10.5 / 40.0).abs() < 0.01, "along per across {lean}, the plain Coons patch's {}", -10.5 / 40.0);
}

/// Fills that only pass through a boundary no steeper than 45 degrees, against points of live's surfaces (synthetic, live
/// fill-uv-layout-1223, fill-uv-one-1224 and fill-uv-step-1224): a triangle of 100 mm sides, each side a line or an arc of the
/// given rise. The least bending inside the boundary was 0.4 to 3.4 mm off. T1.
#[test]
fn a_gentle_g0_fill_bends_as_live() {
    let mm = |p: [f64; 3]| DVec3::from(p) * 1e-3;
    let t = [mm([0.0; 3]), mm([100.0, 0.0, 0.0]), mm([50.0, 86.60254037844386, 0.0])];
    let side = |i: usize, rise: f64| {
        let (a, b) = (t[i], t[(i + 1) % 3]);
        if rise == 0.0 { make_line(a, b).unwrap() } else { make_arc_3pts(a, (a + b) / 2.0 + DVec3::Z * rise * 1e-3, b).unwrap() }
    };
    let cases = [
        ("three arcs of 5", [5.0; 3], 0.02, [[50.0274, 28.8064, 6.5527], [36.3115, 15.8319, 5.871], [68.136, 23.4547, 5.8718], [58.0556, 5.7567, 5.4279], [26.5182, 34.3689, 5.4613]]),
        ("three arcs of 10", [10.0; 3], 0.12, [[49.9952, 28.8908, 13.0491], [36.0893, 15.8576, 11.7013], [68.251, 23.3327, 11.6971], [58.2057, 5.7663, 10.8388], [25.452, 32.5826, 10.7777]]),
        ("three arcs of 20", [20.0; 3], 0.9, [[50.0322, 29.082, 25.6605], [35.4742, 15.904, 23.1115], [68.674, 22.9165, 23.0675], [58.8084, 5.7758, 21.5306], [26.1059, 33.825, 21.614]]),
        ("one arc", [10.0, 0.0, 0.0], 0.05, [[49.9265, 29.0958, 4.313], [38.5144, 16.0208, 6.0553], [66.8712, 25.8642, 3.7148], [58.2903, 5.807, 8.4026], [26.3153, 34.2399, 1.3844]]),
        ("two arcs", [10.0, 10.0, 0.0], 0.35, [[50.0877, 29.0801, 8.5969], [38.607, 15.9763, 8.0985], [67.1072, 25.5988, 9.7727], [57.7868, 5.8128, 9.8224], [26.204, 33.9653, 2.3696]]),
        ("one up, two down", [10.0, -10.0, -10.0], 0.45, [[49.8782, 28.8622, -4.4526], [38.439, 15.7646, 0.1883], [67.0668, 25.6293, -4.5604], [58.764, 5.6666, 5.9697], [25.973, 33.4881, -8.0451]]),
        ("one arc of 20", [20.0, 0.0, 0.0], 0.7, [[50.2837, 29.8284, 8.0116], [38.0526, 16.4714, 11.478], [67.3612, 26.7287, 6.8974], [58.881, 5.9313, 16.5951], [25.9622, 33.7434, 2.6036]]),
    ];
    for (name, rises, within, live) in cases {
        let edges: Vec<_> = (0..3).map(|i| side(i, rises[i])).collect();
        let boundary: Vec<FillEdge> = edges.iter().map(|e| FillEdge { edge: e.clone(), support: None, continuity: Continuity::Position }).collect();
        let r = fill_surface(&boundary, &[]).unwrap().shape;
        assert!(r.is_valid() && r.faces().len() == 1, "{name}");
        let f = r.faces()[0].clone();
        let gap = live.iter().map(|p| f.project_point(mm(*p)).unwrap().distance * 1e3).fold(0.0, f64::max);
        let off = edges.iter().flat_map(|e| {
            let i = e.edge_info().unwrap();
            (0..=40).map(move |k| e.point_at(i.first_param + (i.last_param - i.first_param) * k as f64 / 40.0).unwrap())
        });
        let off = off.map(|p| f.project_point(p).unwrap().distance * 1e3).fold(0.0, f64::max);
        println!("{name}: {gap:.3} mm off live's, {off:.2e} mm off its boundary");
        assert!(gap < within && off < 1e-3, "{name}: {gap} mm off live's surface, {off} mm off its boundary");
    }
}

/// A four-sided G0 fill with two opposite straight sides is its Coons patch, the ruled surface between the other two, as
/// live's (live/core/fill-algo-1210): A, a twisted quad of lines, the bilinear z = 40 uv (10514.989 mm²); B, its y 0 side
/// an arc through (50, 0, 30), ruled from the arc to the opposite line (11112.281 mm², live's arc a 16-span cubic). T1.
/// Live fill-algo 12-10: a boundary whose edges all lie on one cylinder is filled by that exact cylinder: a 60° × 40 mm
/// hole in a cylinder R 50 (R·θ·h = 2094.395 mm²) and an L-shaped one, the 60° × 40 hole less its 30° × 20 corner. T1.
#[test]
fn a_fill_of_a_hole_in_a_cylinder_is_the_cylinder_as_live() {
    let at = |deg: f64, z: f64| DVec3::new(50.0 * deg.to_radians().cos(), 50.0 * deg.to_radians().sin(), z) * 1e-3;
    let arc = |a: f64, b: f64, z: f64| make_arc_3pts(at(a, z), at((a + b) / 2.0, z), at(b, z)).unwrap();
    let rect = vec![arc(-30.0, 30.0, 0.0), make_line(at(30.0, 0.0), at(30.0, 40.0)).unwrap(), arc(30.0, -30.0, 40.0), make_line(at(-30.0, 40.0), at(-30.0, 0.0)).unwrap()];
    let ell = vec![
        arc(-30.0, 30.0, 0.0),
        make_line(at(30.0, 0.0), at(30.0, 20.0)).unwrap(),
        arc(30.0, 0.0, 20.0),
        make_line(at(0.0, 20.0), at(0.0, 40.0)).unwrap(),
        arc(0.0, -30.0, 40.0),
        make_line(at(-30.0, 40.0), at(-30.0, 0.0)).unwrap(),
    ];
    let full = 50.0 * 60f64.to_radians() * 40.0;
    for (name, edges, want) in [("rect", rect, full), ("L", ell, full - 50.0 * 30f64.to_radians() * 20.0)] {
        let boundary: Vec<FillEdge> = edges.into_iter().map(|edge| FillEdge { edge, support: None, continuity: Continuity::Position }).collect();
        let f = fill_surface(&boundary, &[]).unwrap().shape.faces()[0].clone();
        let a = f.area().unwrap() * 1e6;
        assert!((a - want).abs() < 1e-3, "{name}: {a} mm² vs {want}");
        assert!(matches!(f.face_surface(), Ok(Surface::Cylinder { radius, .. }) if (radius - 0.05).abs() < 1e-12), "{name}: {:?}", f.face_surface());
    }
}

#[test]
fn a_g0_fill_between_two_straight_sides_is_ruled_as_live() {
    let mm = |x: f64, y: f64, z: f64| DVec3::new(x, y, z) * 1e-3;
    for (arc, want, mid) in [(false, 10514.989, mm(50.0, 50.0, 10.0)), (true, 11112.281, mm(50.0, 50.0, 25.0))] {
        let first = if arc { make_arc_3pts(mm(0.0, 0.0, 0.0), mm(50.0, 0.0, 30.0), mm(100.0, 0.0, 0.0)) } else { make_line(mm(0.0, 0.0, 0.0), mm(100.0, 0.0, 0.0)) };
        let edges = [first.unwrap(), make_line(mm(100.0, 0.0, 0.0), mm(100.0, 100.0, 40.0)).unwrap(), make_line(mm(100.0, 100.0, 40.0), mm(0.0, 100.0, 0.0)).unwrap(), make_line(mm(0.0, 100.0, 0.0), mm(0.0, 0.0, 0.0)).unwrap()];
        let boundary: Vec<FillEdge> = edges.into_iter().map(|edge| FillEdge { edge, support: None, continuity: Continuity::Position }).collect();
        let f = fill_surface(&boundary, &[]).unwrap().shape.faces()[0].clone();
        let a = f.area().unwrap() * 1e6;
        assert!((a - want).abs() < 0.01, "arc {arc}: {a} mm², live {want}");
        assert!(f.project_point(mid).unwrap().distance < 1e-9, "arc {arc}");
        if !arc {
            assert!(matches!(f.face_surface(), Ok(Surface::BSpline { u_degree: 1, v_degree: 1, .. })), "{:?}", f.face_surface());
        }
    }
}
