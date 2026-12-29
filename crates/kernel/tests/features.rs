use glam::{DVec2, DVec3};
use noshape_kernel::*;
use std::f64::consts::PI;

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * b.abs().max(1.0)
}

fn rect_face(plane: &Plane, w: f64, h: f64) -> Shape {
    let p = [DVec2::new(-w / 2.0, -h / 2.0), DVec2::new(w / 2.0, -h / 2.0), DVec2::new(w / 2.0, h / 2.0), DVec2::new(-w / 2.0, h / 2.0)];
    let segs: Vec<_> = (0..4).map(|i| Segment2d::Line { a: p[i], b: p[(i + 1) % 4] }).collect();
    make_face_2d(plane, &segs, &[]).unwrap()
}

fn box10() -> Shape {
    make_box(&Plane::xy(), 10.0, 10.0, 10.0).unwrap()
}

fn face_at_z(s: &Shape, z: f64) -> Shape {
    s.faces().into_iter().find(|f| close(f.centroid().unwrap().z, z, 1e-7) && f.is_planar()).unwrap()
}

#[test]
fn sweep_along_arc() {
    // Circle profile in the XZ plane at (10,0,0), swept 90 degrees around Z.
    let path = make_arc(DVec3::ZERO, DVec3::Z, DVec3::X, 10.0, 0.0, PI / 2.0).unwrap();
    let prof_plane = Plane::new(DVec3::new(10.0, 0.0, 0.0), DVec3::Y, DVec3::X);
    let prof = make_face_2d(&prof_plane, &[Segment2d::Circle { center: DVec2::ZERO, radius: 1.0 }], &[]).unwrap();
    let r = sweep(&prof, &path, &SweepOptions::default()).unwrap();
    assert_eq!(r.shape.shape_type(), ShapeType::Solid);
    // Pappus: area * path length of the centroid.
    assert!(close(r.shape.volume().unwrap(), PI * 1.0 * (10.0 * PI / 2.0), 1e-4));
    assert_eq!(r.history.first_faces().len(), 1);
    assert_eq!(r.history.last_faces().len(), 1);
    let circle_edge = prof.index_of(&prof.edges()[0], ShapeType::Edge).unwrap() as u32;
    assert!(!r.history.generated(0, ShapeType::Edge, circle_edge).is_empty());
    // Pipe and other modes
    let p = sweep_pipe(&prof, &path).unwrap();
    assert!(close(p.shape.volume().unwrap(), PI * 5.0 * PI, 1e-4));
    let f = sweep(&prof, &path, &SweepOptions { mode: SweepMode::Frenet, ..Default::default() }).unwrap();
    assert!(close(f.shape.volume().unwrap(), PI * 5.0 * PI, 1e-4));
    let d = sweep(&prof, &path, &SweepOptions { mode: SweepMode::Discrete, ..Default::default() }).unwrap();
    assert!(d.shape.volume().unwrap() > 0.0);
    // Scaled sweep along a line: frustum.
    let line = make_line(DVec3::ZERO, DVec3::new(0.0, 0.0, 10.0)).unwrap();
    let c = make_face_2d(&Plane::xy(), &[Segment2d::Circle { center: DVec2::ZERO, radius: 2.0 }], &[]).unwrap();
    let s = sweep(&c, &line, &SweepOptions { scale_end: 0.5, ..Default::default() }).unwrap();
    assert!(close(s.shape.volume().unwrap(), PI * 10.0 / 3.0 * (4.0 + 2.0 + 1.0), 1e-3), "{}", s.shape.volume().unwrap());
    // Face with hole uses MakePipe.
    let ring = make_face_2d(&Plane::xy(), &[Segment2d::Circle { center: DVec2::ZERO, radius: 2.0 }], &[vec![Segment2d::Circle { center: DVec2::ZERO, radius: 1.0 }]]).unwrap();
    let t = sweep(&ring, &line, &SweepOptions::default()).unwrap();
    assert!(close(t.shape.volume().unwrap(), PI * 3.0 * 10.0, 1e-6));
}

/// asm-bjr-config's Sweep 1 (live: 14 faces, 300626.043 mm³): a profile from a hexagon's centre out to its top edge,
/// swept round the hexagon, each segment's piece a wedge mitred on the corner planes, all six meeting at the centre
/// (OCCT's pipe fails there: every corner's halving plane passes through the profile's edge on the axis).
#[test]
fn a_profile_from_a_polygons_centre_swept_round_it_mitres_as_live() {
    let mm = 1e-3;
    let z = 1.4 * mm;
    let corners = [(94.685, 0.0), (47.343, 82.0), (-47.343, 82.0), (-94.685, 0.0), (-47.343, -82.0), (47.343, -82.0)];
    let path = make_polyline(&corners.map(|(x, y)| DVec3::new(x * mm, y * mm, z)), true).unwrap();
    let plane = Plane::new(DVec3::ZERO, DVec3::X, DVec3::Y);
    let p = [(0.0, 3.0), (80.908, 3.0), (82.0, 0.0), (5.0, -28.026), (0.0, -28.026)].map(|(u, v)| DVec2::new(u * mm, v * mm));
    let segs: Vec<_> = (0..p.len()).map(|i| Segment2d::Line { a: p[i], b: p[(i + 1) % p.len()] }).collect();
    let prof = make_face_2d(&plane, &segs, &[]).unwrap();
    let r = sweep_mitred_lines(&prof, &path).unwrap();
    assert!(r.shape.is_valid() && r.shape.count(ShapeType::Solid) == 1);
    assert_eq!(r.shape.faces().len(), 14);
    let v = r.shape.volume().unwrap() / mm.powi(3);
    assert!((v - 300626.043).abs() < 1e-4 * 300626.043, "{v} mm³");
    let top = prof.edges().iter().position(|e| e.endpoints().unwrap().0.z.max(e.endpoints().unwrap().1.z) > 2.9 * mm && (e.endpoints().unwrap().0.z - e.endpoints().unwrap().1.z).abs() < 1e-12).unwrap();
    assert_eq!(r.history.generated(0, ShapeType::Edge, top as u32).len(), 1, "the top: one face over the six pieces");
}

/// A profile swept along a smooth path that bends tighter than it reaches, or comes back beside itself: all it passes
/// through, one body. Round a 10 x 0.8 mm stadium the 0.6 mm disc's body is what lies within 0.6 mm of the outline
/// (integrated over the height), the 1 x 1.2 mm rectangle's a block 1.2 mm high; round a ring of 2 mm the 3 mm disc's
/// is the torus' outer sheet.
#[test]
fn a_profile_swept_past_its_paths_bends_makes_all_it_passes_through() {
    use std::f64::consts::PI;
    let mm = 1e-3;
    let p = |x: f64, y: f64| DVec2::new(x * mm, y * mm);
    let arc = |x: f64, a: f64| Segment2d::Arc { center: p(x, 0.0), radius: 0.4 * mm, start_angle: a, end_angle: a + PI };
    let stadium = [Segment2d::Line { a: p(0.0, -0.4), b: p(10.0, -0.4) }, arc(10.0, -PI / 2.0), Segment2d::Line { a: p(10.0, 0.4), b: p(0.0, 0.4) }, arc(0.0, PI / 2.0)];
    let stadium = make_face_2d(&Plane::xy(), &stadium, &[]).unwrap().wires().remove(0);
    let ring = make_face_2d(&Plane::xy(), &[Segment2d::Circle { center: DVec2::ZERO, radius: 2.0 * mm }], &[]).unwrap().wires().remove(0);
    let across = Plane::new(DVec3::new(0.0, -0.4 * mm, 0.0), DVec3::X, DVec3::Y);
    let disc = make_face_2d(&across, &[Segment2d::Circle { center: DVec2::ZERO, radius: 0.6 * mm }], &[]).unwrap();
    let q = [p(-0.5, -0.6), p(0.5, -0.6), p(0.5, 0.6), p(-0.5, 0.6)];
    let rect = make_face_2d(&across, &[0, 1, 2, 3].map(|i| Segment2d::Line { a: q[i], b: q[(i + 1) % 4] }), &[]).unwrap();
    let at_ring = Plane::new(DVec3::new(2.0 * mm, 0.0, 0.0), DVec3::Y, DVec3::X);
    let wide = make_face_2d(&at_ring, &[Segment2d::Circle { center: DVec2::ZERO, radius: 3.0 * mm }], &[]).unwrap();
    // The ring's: 2 pi r dA over the disc's part beyond the axis.
    let n = 200_000;
    let outer: f64 = (0..n).map(|k| 5.0 * (k as f64 + 0.5) / n as f64).map(|r| 4.0 * PI * r * (9.0 - (r - 2.0) * (r - 2.0)).sqrt() * 5.0 / n as f64).sum();
    for (what, profile, path, faces, want) in [
        ("disc", &disc, &stadium, 4, 23.0471915),
        ("rectangle", &rect, &stadium, 6, 1.2 * (10.0 * 1.8 + PI * 0.81)),
        ("ring", &wide, &ring, 2, outer),
    ] {
        let r = sweep_through_itself(profile, path).unwrap();
        assert!(r.shape.is_valid() && r.shape.count(ShapeType::Solid) == 1, "{what}");
        let v = r.shape.volume().unwrap() / mm.powi(3);
        assert!((v - want).abs() < 1e-4 * want, "{what}: {v} mm³, not {want}");
        assert_eq!(r.shape.faces().len(), faces, "{what}");
        assert!((0..profile.edges().len() as u32).any(|e| !r.history.generated(0, ShapeType::Edge, e).is_empty()), "{what}");
    }
    let corner = make_polyline(&[DVec3::new(0.0, -0.4 * mm, 0.0), DVec3::new(5.0 * mm, -0.4 * mm, 0.0), DVec3::new(5.0 * mm, 5.0 * mm, 0.0)], false).unwrap();
    assert!(sweep_through_itself(&disc, &corner).is_err(), "a corner isn't smooth");
}

/// A disc as wide as a slot of two tangent arcs (radii 15 and 16.7385 mm), swept round the slot's outline in pieces: the
/// pieces only touch, and their fuse left two of six sides (126 for 435.8 mm³ at 1.6 mm) without a word. All or an error.
#[test]
fn a_sweep_in_pieces_never_leaves_a_piece_out() {
    let p = |x: f64, y: f64| DVec2::new((x * 1e9).round() / 1e9, (y * 1e9).round() / 1e9) * 1e-3;
    let arc = |c: DVec2, a: DVec2, b: DVec2| {
        let (start, end) = ((a - c).to_angle(), (b - c).to_angle());
        Segment2d::Arc { center: c, radius: (a - c).length(), start_angle: start, end_angle: if end <= start { end + 2.0 * PI } else { end } }
    };
    for (w, deg) in [(1.6, 158.95), (1.6, 159.0), (1.2, 159.0), (0.8, 150.0)] {
        let (h, far, cx) = (w / 2.0, f64::to_radians(deg), -1.7385);
        let r = 15.0 - cx;
        let q = |r: f64| p(cx + r * far.cos(), r * far.sin());
        let outline = [
            arc(p(0.0, 0.0), p(15.0 - h, 0.0), p(h - 15.0, 0.0)),
            arc(p(-15.0, 0.0), p(-15.0 - h, 0.0), p(h - 15.0, 0.0)),
            arc(p(0.0, 0.0), p(15.0 + h, 0.0), p(-15.0 - h, 0.0)),
            arc(p(cx, 0.0), q(r + h), p(15.0 + h, 0.0)),
            arc(q(r), q(r - h), q(r + h)),
            arc(p(cx, 0.0), q(r - h), p(15.0 - h, 0.0)),
        ];
        let path = make_face_2d(&Plane::xy(), &outline, &[]).unwrap().wires().remove(0);
        let at = Plane::new(DVec3::new((h - 15.0) * 1e-3, 0.0, 0.0), DVec3::Y, DVec3::X);
        let disc = make_face_2d(&at, &[Segment2d::Circle { center: DVec2::ZERO, radius: h * 1e-3 }], &[]).unwrap();
        let want = PI * h * h * (2.0 * (15.0 * PI + r * (2.0 * PI - far)) + 2.0 * PI * h);
        if let Ok(o) = sweep_through_itself(&disc, &path) {
            let v = o.shape.volume().unwrap() * 1e9;
            assert!((v - want).abs() < 1e-3 * want, "{w} mm, {deg} degrees: {v} mm³, not {want}");
        }
    }
}

/// Live (core/loft-coaxial-1206 seam): coaxial circles whose seams are 90° apart (the second sketch's x axis +y) loft to
/// the same cone as cone2, whose seams line up: one side face, generated from both circles.
#[test]
fn loft_coaxial_circles_with_turned_seams_is_one_cone() {
    let mm = 1e-3;
    let circle = |plane: &Plane, r: f64| make_face_2d(plane, &[Segment2d::Circle { center: DVec2::ZERO, radius: r * mm }], &[]).unwrap();
    let a = circle(&Plane::xy(), 30.0);
    // (Its plane facing down too: the circle runs the other way round.)
    for normal in [DVec3::Z, -DVec3::Z] {
        let b = circle(&Plane::new(DVec3::new(0.0, 0.0, 60.0 * mm), normal, DVec3::Y), 20.0);
        assert!(b.edges()[0].endpoints().unwrap().0.distance(DVec3::new(0.0, 20.0, 60.0) * mm) < 1e-12);
        let l = loft(&[a.clone(), b.clone()], &LoftOptions { solid: true, ..Default::default() }).unwrap();
        let sides: Vec<_> = l.shape.faces().iter().filter_map(|f| f.face_surface().ok()).filter(|s| !matches!(s, Surface::Plane(_))).collect();
        assert!(matches!(sides[..], [Surface::Cone { half_angle, .. }] if (half_angle.abs() - (1.0f64 / 6.0).atan()).abs() < 1e-12), "{sides:?}");
        let v = l.shape.volume().unwrap() / mm.powi(3);
        assert!((v - 119380.520836).abs() < 1e-5, "{v}");
        assert!(l.shape.is_valid());
        for (arg, s) in [&a, &b].into_iter().enumerate() {
            let e = s.index_of(&s.edges()[0], ShapeType::Edge).unwrap() as u32;
            assert!(l.history.generated(arg as u32, ShapeType::Edge, e).iter().any(|&(k, _)| k == ShapeType::Face), "section {arg}");
        }
    }
}

/// Live (c2-surf-intro-simple's Loft 1: a circle -> a rectangle -> an ellipse, 4 faces): side faces creased at an inner
/// section's corners stay one per segment, though they meet smoothly at both end sections.
#[test]
fn loft_through_a_square_between_circles_keeps_a_face_per_side() {
    let circle = |z: f64| make_wire_2d(&Plane::xy().offset(z), &[Segment2d::Circle { center: DVec2::ZERO, radius: 2.0 }]).unwrap();
    let l = loft(&[circle(0.0), rect_face(&Plane::xy().offset(3.0), 3.0, 3.0), circle(6.0)], &LoftOptions::default()).unwrap();
    assert_eq!(l.shape.faces().len(), 4);
}

#[test]
fn loft_rect_to_circle() {
    let r = rect_face(&Plane::xy(), 4.0, 4.0);
    let c = make_wire_2d(&Plane::xy().offset(5.0), &[Segment2d::Circle { center: DVec2::ZERO, radius: 2.0 }]).unwrap();
    let l = loft(&[r.clone(), c.clone()], &LoftOptions { solid: true, ..Default::default() }).unwrap();
    assert_eq!(l.shape.shape_type(), ShapeType::Solid);
    let v = l.shape.volume().unwrap();
    assert!(v > PI * 4.0 * 5.0 * 0.9 && v < 16.0 * 5.0, "volume {v}");
    assert!(l.shape.is_valid());
    assert_eq!(l.history.first_faces().len(), 1);
    assert_eq!(l.history.last_faces().len(), 1);
    for i in 0..4u32 {
        assert!(!l.history.generated(0, ShapeType::Edge, i).is_empty());
    }
    let ruled = loft(&[r.clone(), rect_face(&Plane::xy().offset(5.0), 2.0, 2.0)], &LoftOptions { solid: true, ruled: true, ..Default::default() }).unwrap();
    assert!(close(ruled.shape.volume().unwrap(), 5.0 / 3.0 * (16.0 + 4.0 + 8.0), 1e-6));
    // To a point (pyramid).
    let apex = make_vertex(DVec3::new(0.0, 0.0, 3.0)).unwrap();
    let pyr = loft(&[r.clone(), apex], &LoftOptions { solid: true, ruled: true, ..Default::default() }).unwrap();
    assert!(close(pyr.shape.volume().unwrap(), 16.0, 1e-6));
    // Vertex matching does not break the loft.
    let m = loft(&[r, rect_face(&Plane::xy().offset(5.0), 2.0, 2.0)], &LoftOptions {
        solid: true, ruled: true,
        start_points: Some(vec![DVec3::new(2.0, 2.0, 0.0), DVec3::new(1.0, 1.0, 5.0)]), ..Default::default()
    }).unwrap();
    assert!(close(m.shape.volume().unwrap(), 5.0 / 3.0 * 28.0, 1e-6));
}

/// asm-suspension 995636's Loft 1 (live): a Ø24 circle to a 15 x 24 tab 5 mm on, one connection from a point on the
/// circle to the tab's corner (the circle has no vertex there): the circle in 4 arcs of 90° from the point, so the 4
/// side faces come in two equal pairs, live's 85.6206 (the 15 mm sides) and 125.1336 mm² (the 24 mm ones); its own seam
/// split it lopsidedly (101 / 112 / 72 / 137).
#[test]
fn a_loft_connection_cuts_a_circle_into_equal_arcs_from_its_point() {
    let at = |x: f64| Plane::new(DVec3::new(x, 0.0, 0.0), DVec3::X, DVec3::Y);
    let circle = make_face_2d(&at(0.0), &[Segment2d::Circle { center: DVec2::ZERO, radius: 12.0 }], &[]).unwrap();
    let tab = rect_face(&at(5.0), 15.0, 24.0);
    let z = (144.0f64 - 56.25).sqrt();
    let l = loft(&[circle, tab], &LoftOptions { solid: true, start_points: Some(vec![DVec3::new(0.0, -7.5, z), DVec3::new(5.0, -7.5, 12.0)]), ..Default::default() }).unwrap();
    assert!(l.shape.is_valid());
    let mut sides: Vec<f64> = l.shape.faces().iter().filter(|f| !matches!(f.face_surface(), Ok(Surface::Plane(_)))).map(|f| f.area().unwrap()).collect();
    sides.sort_by(f64::total_cmp);
    assert_eq!(sides.len(), 4, "{sides:?}");
    for (got, live) in sides.iter().zip([85.6206, 85.6206, 125.1336, 125.1336]) {
        assert!((got - live).abs() < 0.01, "{sides:?}");
    }
}

/// A loft along a path bent tighter than its profiles: the profiles carried round the bend fold over, and a section cut
/// there has more edges than the profiles. OCCT's unchecked loft takes every section to have the first one's edges and
/// crashed on it (c2-loft-guide-curves-wave-washer's ring): refused before. Bent wider, it lofts.
#[test]
fn a_loft_whose_cut_sections_dont_match_is_refused_not_crashed() {
    let run = |r: f64| {
        let s = std::f64::consts::FRAC_1_SQRT_2;
        let path = make_wire(&[
            make_line(DVec3::ZERO, DVec3::new(0.0, 0.0, 10.0)).unwrap(),
            make_arc_3pts(DVec3::new(0.0, 0.0, 10.0), DVec3::new(r - r * s, 0.0, 10.0 + r * s), DVec3::new(r, 0.0, 10.0 + r)).unwrap(),
            make_line(DVec3::new(r, 0.0, 10.0 + r), DVec3::new(r + 20.0, 0.0, 10.0 + r)).unwrap(),
        ])
        .unwrap();
        let square = |o: DVec3, n: DVec3, x: DVec3| {
            let p = [DVec2::new(-5.0, -5.0), DVec2::new(5.0, -5.0), DVec2::new(5.0, 5.0), DVec2::new(-5.0, 5.0)];
            make_wire_2d(&Plane::new(o, n, x), &(0..4).map(|i| Segment2d::Line { a: p[i], b: p[(i + 1) % 4] }).collect::<Vec<_>>()).unwrap()
        };
        let ends = [square(DVec3::ZERO, DVec3::Z, DVec3::X), square(DVec3::new(r + 20.0, 0.0, 10.0 + r), DVec3::X, DVec3::Y)];
        loft(&ends, &LoftOptions { solid: true, path: Some((path, 5)), ..Default::default() })
    };
    let Err(e) = run(2.0) else { panic!("a folded loft built") };
    let e = e.to_string();
    assert!(e.contains("sections don't match"), "{e}");
    let ok = run(8.0).unwrap().shape;
    assert!(ok.is_valid() && ok.faces().len() == 6);
}

/// Two circles on a path through their centres that runs on past the second, their seams a quarter turn apart (live
/// c2-surf-workshop-pipe's Loft 2): a plane square to the path cuts the carried pipe across its seam too, two edges
/// against the circles' one, joined into one. Was "sections don't match", as still in a studio saved before ScopeRule 26.
#[test]
fn a_loft_of_circles_along_a_path_through_their_centres_joins_its_cut_sections() {
    let r = 50.0;
    let at = |t: f64| (DVec3::new(r - r * t.cos(), 0.0, r * t.sin()), DVec3::new(t.sin(), 0.0, t.cos()));
    let circle = |t: f64, radius: f64, x: DVec3| {
        let (o, n) = at(t);
        make_face_2d(&Plane::new(o, n, x), &[Segment2d::Arc { center: DVec2::ZERO, radius, start_angle: 0.0, end_angle: 2.0 * PI }], &[]).unwrap()
    };
    let (t1, end) = (PI / 6.0, PI / 2.0);
    let path = make_wire(&[make_arc_3pts(at(0.0).0, at(end / 2.0).0, at(end).0).unwrap()]).unwrap();
    let profiles = [circle(0.0, 9.0, DVec3::Y), circle(t1, 7.4, DVec3::new(t1.cos(), 0.0, -t1.sin()))];
    let opts = LoftOptions { solid: true, path: Some((path, 5)), ..Default::default() };
    let before = set_legacy_loft_path_seams(true);
    let legacy = loft(&profiles, &opts);
    set_legacy_loft_path_seams(before);
    assert!(legacy.is_err_and(|e| e.to_string().contains("sections don't match")));
    let l = loft(&profiles, &opts).unwrap();
    assert!(l.shape.is_valid() && l.shape.count(ShapeType::Solid) == 1);
    // (Between the two circles' cylinders over the path between them.)
    let (len, v) = (r * t1, l.shape.volume().unwrap());
    assert!(PI * 7.4 * 7.4 * len < v && v < PI * 9.0 * 9.0 * len, "{v}");
}

/// Two slots far from square to an arc that runs from the tip of the upper one to the tip of the lower (live
/// c2-loft-paths-guides' Loft 4): a plane square to the arc cuts a carried slot apart, so the sections are the slots as
/// carried; the loft starts where the path does, the upper slot's face its start cap. Was "sections don't match".
#[test]
fn a_loft_along_a_path_from_tip_to_tip_takes_the_profiles_as_carried() {
    let slot = |z: f64, ya: f64, yb: f64, r: f64| {
        let pl = Plane::new(DVec3::new(0.0, 0.0, z), DVec3::Z, DVec3::X);
        let (a, b) = (DVec2::new(0.0, ya), DVec2::new(0.0, yb));
        make_face_2d(
            &pl,
            &[
                Segment2d::Line { a: DVec2::new(r, ya), b: DVec2::new(r, yb) },
                Segment2d::Arc { center: b, radius: r, start_angle: 0.0, end_angle: PI },
                Segment2d::Line { a: DVec2::new(-r, yb), b: DVec2::new(-r, ya) },
                Segment2d::Arc { center: a, radius: r, start_angle: PI, end_angle: 2.0 * PI },
            ],
            &[],
        )
        .unwrap()
    };
    let lower = slot(50.8, -438.15, -336.55, 6.35);
    let upper = slot(88.9, -438.9374, -386.5626, 5.5626);
    let (from, to, r) = (DVec3::new(0.0, -381.0, 88.9), DVec3::new(0.0, -330.2, 50.8), 101.6);
    let m = (from + to) * 0.5;
    let n = DVec3::X.cross(to - from).normalize();
    let h = (r * r - (to - from).length_squared() / 4.0).sqrt();
    let c = if (m + n * h).z > m.z { m + n * h } else { m - n * h };
    let path = make_wire(&[make_arc_3pts(from, c + (m - c).normalize() * r, to).unwrap()]).unwrap();
    let l = loft(&[lower, upper], &LoftOptions { solid: true, path: Some((path, 5)), ..Default::default() }).unwrap();
    assert!(l.shape.is_valid() && l.shape.count(ShapeType::Solid) == 1);
    let z_of = |i: u32| l.shape.faces()[i as usize].bounding_box(true).unwrap().max.z;
    let (first, last) = (l.history.first_faces(), l.history.last_faces());
    assert!(first.len() == 1 && last.len() == 1, "{first:?} {last:?}");
    assert!((z_of(first[0]) - 88.9).abs() < 1e-6 && (z_of(last[0]) - 50.8).abs() < 1e-6, "{} {}", z_of(first[0]), z_of(last[0]));
}

/// Live "psb (10-24) loft end derivative": □20 -> □10 20 up with Start
/// Normal to profile m1 bulges (live 5476.391496; the ruled frustum is
/// 4666.67). The corner rule with a natural end gives 5476.310271 exactly;
/// Parasolid's interior columns carry a small extra bump (1.5e-5).
#[test]
fn loft_end_condition_normal() {
    let a = rect_face(&Plane::xy(), 20.0, 20.0);
    let b = rect_face(&Plane::xy().offset(20.0), 10.0, 10.0);
    let l = loft(&[a, b], &LoftOptions { solid: true, start: LoftEnd::Normal(1.0), ..Default::default() }).unwrap();
    let v = l.shape.volume().unwrap();
    assert!(close(v, 5476.310270954884, 1e-9), "volume {v}");
    assert!(l.shape.is_valid());
}

/// A surface loft between two lines along guides of two segments each (c2-hunting-knife's Loft 3 closes a hole with a
/// guide of several curves): one face through the profiles and guides exactly, bounded by their own 6 edges (to share
/// them with the faces round the hole); in their plane it is the hexagon they bound, 120 mm².
#[test]
fn a_loft_along_guides_of_several_curves_runs_through_them() {
    let p = |x: f64, y: f64| DVec3::new(x, y, 0.0);
    let chain = |pts: &[DVec3]| make_wire(&pts.windows(2).map(|w| make_line(w[0], w[1]).unwrap()).collect::<Vec<_>>()).unwrap();
    let a = chain(&[p(0.0, 0.0), p(10.0, 0.0)]);
    let b = chain(&[p(0.0, 10.0), p(10.0, 10.0)]);
    let g1 = chain(&[p(0.0, 0.0), p(-2.0, 5.0), p(0.0, 10.0)]);
    let g2 = chain(&[p(10.0, 0.0), p(12.0, 5.0), p(10.0, 10.0)]);
    let r = loft_guided_open(&[a, b], &[g1, g2], true, false).unwrap();
    let faces = r.faces();
    assert_eq!(faces.len(), 1);
    assert_eq!(faces[0].edges().len(), 6, "the profiles' 2 and the guides' 4 edges");
    assert!(close(faces[0].area().unwrap(), 120.0, 1e-6), "area {}", faces[0].area().unwrap());
    assert!(faces[0].is_valid());
}

/// A surface loft from an open profile to a point between two guides (c2-surf-workshop-singularities' Problem loft):
/// one face pinched at the point, bounded by the profile and the guides (live 1/3/3). Thickened where its normal has
/// no one direction at the point (here a cone over a bent profile), it fails as Parasolid's does, where OCCT's offset
/// crashed.
#[test]
fn a_surface_loft_to_a_point_between_guides_pinches_there() {
    let v = |x: f64, y: f64, z: f64| DVec3::new(x, y, z);
    let (a0, a1, apex) = (v(-10., 0., 0.), v(10., 0., 0.), v(0., 20., 0.));
    let profile = make_bspline(&[a0, v(0., 0., 8.), a1], None, &[0.0, 1.0], &[3, 3], 2, false).unwrap();
    let guides = [make_wire(&[make_line(a0, apex).unwrap()]).unwrap(), make_wire(&[make_line(a1, apex).unwrap()]).unwrap()];
    let r = loft_guided_open(&[make_wire(&[profile]).unwrap(), make_vertex(apex).unwrap()], &guides, true, false).unwrap();
    let faces = r.faces();
    assert!(faces.len() == 1 && faces[0].is_valid());
    assert!(faces[0].project_point(apex).unwrap().distance < 1e-6);
    let t = r.shown_topology().unwrap();
    let edges = (0..t.edges.len()).filter(|&i| t.edges[i] && t.joined[i] == i).count();
    assert_eq!((edges, t.vertices.iter().filter(|x| **x).count()), (3, 3), "the profile and the two guides");
    assert!(thicken(&r, 1.0, 0.0).is_err());
}

/// c2-surf-workshop-singularities' Problem loft (live core q-singularity-loft-1119): a surface loft from a sketch spline in
/// x = 0 to the point (42.24, 0, 0) mm along two guides from its ends. Live's face is the Coons sum of the four by their
/// own parameters: with every condition Default 3413.191 mm²; Normal to profile at the start 3532.206 (ours 3531.64:
/// live adds a small slope along the normal); that and the guides' conditions 3425.038.
#[test]
fn a_surface_loft_to_a_point_between_guides_is_live_s_coons_face() {
    let bezier = |poles: &[[f64; 3]]| {
        let poles: Vec<DVec3> = poles.iter().map(|&p| DVec3::from(p) * 1e-3).collect();
        let n = poles.len() as u32;
        make_wire(&[make_bspline(&poles, None, &[0.0, 1.0], &[n, n], n - 1, false).unwrap()]).unwrap()
    };
    let profile = bezier(&[[0.0, 0.0, 35.784604567], [0.0, -22.302460852, 35.784604567], [0.0, -34.258747972, 35.784604567], [0.0, -46.237605789, 29.165960082], [0.0, -56.626333874, 12.059001269], [0.0, -56.626333874, 0.0]]);
    let along_y0 = bezier(&[[0.0, 0.0, 35.784604567], [12.009841229, 0.0, 35.784604567], [24.344743095, 0.0, 32.869925122], [34.996119152, 0.0, 26.902055174], [42.236550155, 0.0, 16.694135353], [42.236550155, 0.0, 0.0]]);
    let along_z0 = bezier(&[[0.0, -56.626333874, 0.0], [42.236550155, -56.626333874, 0.0], [42.236550155, -30.348583069, 0.0], [42.236550155, 0.0, 0.0]]);
    let apex = DVec3::new(42.236550155, 0.0, 0.0) * 1e-3;
    let guides = [along_z0, along_y0];
    for (normal, conditions, live, tol) in [(None, [false, false], 3413.191, 2e-5), (Some(DVec3::X), [false, false], 3532.206, 3e-4), (Some(DVec3::X), [true, true], 3425.038, 1e-4)] {
        let r = loft_to_point(&profile, apex, &guides, normal, &[], &conditions, false).unwrap();
        let faces = r.faces();
        assert!(faces.len() == 1 && faces[0].is_valid());
        let area = faces[0].area().unwrap() * 1e6;
        assert!(close(area, live, tol), "{normal:?} {conditions:?}: {area} mm², live {live}");
        assert!(faces[0].project_point(apex).unwrap().distance < 1e-7);
    }
    // Thickened 5 mm, alone or joined with its mirror (the document's Thicken failure): it fails, as live's ("Failed to
    // thicken all selections."), pinched to the point with its curvature growing past any thickness toward it.
    let r = loft_to_point(&profile, apex, &guides, Some(DVec3::X), &[], &[true, true], false).unwrap();
    let m = transform(&r, &Transform::Mirror(Plane::new(DVec3::ZERO, DVec3::Y, DVec3::X)), true).unwrap().shape;
    let joined = sew(&[r.clone(), m], 1e-6, false).unwrap().shape;
    for s in [&r, &joined] {
        assert!(thicken(s, 0.005, 0.0).is_err());
    }
}

/// c2-surf-workshop-singularities' Loft 3 (live core singularities-loft3-1129): from a spline in y = 0, where the Base
/// part's face runs on along y, to (0, -56.63, 0) mm along two guides, Normal to guide on the one in x = 0. Default: live
/// 3377.830 mm²; Match tangent to that face: live 3459.512 (ours 3455.35, its start derivative live's to 0.6%); Match
/// curvature: live 3480.951, a quintic face (ours 3477.8, within 0.07 mm of points on live's).
#[test]
fn a_surface_loft_to_a_point_matches_tangent_to_the_face_it_leaves() {
    let bezier = |poles: &[[f64; 3]]| {
        let poles: Vec<DVec3> = poles.iter().map(|&p| DVec3::from(p) * 1e-3).collect();
        let n = poles.len() as u32;
        make_bspline(&poles, None, &[0.0, 1.0], &[n, n], n - 1, false).unwrap()
    };
    let profile = bezier(&[[0.0, 0.0, 35.784604567], [12.009841229, 0.0, 35.784604567], [24.344743095, 0.0, 32.869925122], [34.996119152, 0.0, 26.902055174], [42.236550155, 0.0, 16.694135353], [42.236550155, 0.0, 0.0]]);
    let in_x0 = bezier(&[[0.0, 0.0, 35.784604567], [0.0, -22.302460852, 35.784604567], [0.0, -34.258747972, 35.784604567], [0.0, -46.237605789, 29.165960082], [0.0, -56.626333874, 12.059001269], [0.0, -56.626333874, 0.0]]);
    let in_z0 = bezier(&[[0.0, -56.626333874, 0.0], [42.236550155, -56.626333874, 0.0], [42.236550155, -30.348583069, 0.0], [42.236550155, 0.0, 0.0]]);
    let apex = DVec3::new(0.0, -56.626333874, 0.0) * 1e-3;
    let guides = [make_wire(&[in_x0]).unwrap(), make_wire(&[in_z0]).unwrap()];
    let face = extrude(&profile, DVec3::new(0.0, 0.056, 0.0)).unwrap().shape;
    let profile = make_wire(&[profile]).unwrap();
    for (faces, curvature, live, tol) in [(vec![], false, 3377.830, 2e-5), (vec![face.clone()], false, 3459.512, 1.5e-3), (vec![face], true, 3480.951, 1e-3)] {
        let r = loft_to_point(&profile, apex, &guides, None, &faces, &[true, false], curvature).unwrap();
        let f = r.faces();
        assert!(f.len() == 1 && f[0].is_valid());
        let area = f[0].area().unwrap() * 1e6;
        assert!(close(area, live, tol), "{} adjacent faces, curvature {curvature}: {area} mm², live {live}", faces.len());
        if curvature {
            for p in [[10.7557, -14.5822, 34.3865], [27.7536, -9.6249, 27.9285], [23.5727, -33.2148, 24.5621], [36.7039, -25.8904, 15.9642], [31.8788, -45.5464, 6.7890]] {
                let gap = f[0].project_point(DVec3::from(p) * 1e-3).unwrap().distance * 1e3;
                assert!(gap < 0.07, "{gap:.3} mm off live's face at {p:?}");
            }
        }
    }
}

/// A surface loft through three open profiles along two guides (c2-surf-workshop-pipe's Loft): one face through every
/// profile. Half circles along straight guides make half a cylinder, π·5·10 mm².
#[test]
fn a_surface_loft_through_three_profiles_along_guides_passes_each() {
    let half = |y: f64| make_wire(&[make_arc(DVec3::new(0.0, y, 0.0), DVec3::Y, DVec3::X, 5.0, 0.0, PI).unwrap()]).unwrap();
    let side = |x: f64| make_wire(&[make_line(DVec3::new(x, 0.0, 0.0), DVec3::new(x, 10.0, 0.0)).unwrap()]).unwrap();
    let r = loft_guided_open(&[half(0.0), half(3.0), half(10.0)], &[side(5.0), side(-5.0)], true, false).unwrap();
    let faces = r.faces();
    assert!(faces.len() == 1 && faces[0].is_valid());
    assert!(close(faces[0].area().unwrap(), PI * 50.0, 1e-5), "area {}", faces[0].area().unwrap());
    // (The arcs' middles, (0, y, -5): x along X, the axis Y.)
    for y in [0.0, 3.0, 10.0] {
        assert!(faces[0].project_point(DVec3::new(0.0, y, -5.0)).unwrap().distance < 1e-6, "profile at y {y}");
    }
}

/// c2-surf-workshop-pipe's Loft (live2 q-pipe-loft-1119): a surface through three open profiles (a degree-8 spline and
/// two half ellipses) along two guides in y = 0. Across the profiles live's face follows a natural cubic spline, each
/// profile paired by its own parameter and each guide by a Hermite in its own; it is exact on its four boundaries and
/// within 0.02 mm of live's face inside (the rest is the middle profile's v: live 0.2365, ours the guides' mean share 0.2400).
#[test]
fn a_surface_loft_through_three_profiles_along_curved_guides_is_live_s_face() {
    let mm = |p: [f64; 3]| DVec3::from(p) * 1e-3;
    let bezier = |poles: &[[f64; 3]]| {
        let poles: Vec<DVec3> = poles.iter().map(|&p| mm(p)).collect();
        let n = poles.len() as u32;
        make_wire(&[make_bspline(&poles, None, &[0.0, 1.0], &[n, n], n - 1, false).unwrap()]).unwrap()
    };
    // Live's half ellipses: the minor axis the chord between the guides, bulging by the major radius to -y.
    let half = |center: [f64; 3], axis: [f64; 3], major: f64, minor: f64| {
        let plane = Plane::new(mm(center), DVec3::from(axis), DVec3::NEG_Y);
        let arc = Segment2d::EllipseArc { center: DVec2::ZERO, major_radius: major * 1e-3, minor_radius: minor * 1e-3, rotation: 0.0, start_angle: -PI / 2.0, end_angle: PI / 2.0 };
        make_wire(&[make_edge_2d(&plane, &arc).unwrap()]).unwrap()
    };
    let profiles = [
        bezier(&[[-99.30368735, 0.0, 40.895774008], [-99.30368735, -2.195254667, 40.895774008], [-99.231770398, -2.8890057, 40.453196968], [-99.567422139, -3.51757044, 42.518798348], [-99.137764681, -6.470724475, 39.874685624], [-98.777409327, -5.852063186, 37.657058166], [-99.010630197, -2.935869154, 39.092299795], [-98.949077387, -2.195254667, 38.713503698], [-98.949077387, 0.0, 38.713503698]]),
        half([-84.76664768020365, 0.0, 39.34171527340307], [0.9803095799927043, 0.0, -0.1974667753687386], 3.384485258188741, 1.238240943523987),
        half([-46.03655420216658, 0.0, 15.474651511895855], [0.8360187944662634, 0.0, -0.5487008067236423], 5.045092377946346, 4.712022070838416),
    ];
    let guides = [
        bezier(&[[-99.30368735, 0.0, 40.895774008], [-85.02764668, 0.0, 43.410146306], [-71.548910817, 0.0, 38.110364412], [-60.29433874, 0.0, 30.932533198], [-51.082656885, 0.0, 24.422802837], [-43.451063891, 0.0, 19.413990523]]),
        bezier(&[[0.0, 0.0, -7.491798415], [-30.204061034, 0.0, -7.491798415], [-50.490468646, 0.0, 3.163826863], [-52.251807764, 0.0, 24.575373331], [-82.26342031, 0.0, 44.371887775], [-98.949077387, 0.0, 38.713503698]]),
    ];
    let r = loft_guided_open(&profiles, &guides, true, false).unwrap();
    let faces = r.faces();
    assert!(faces.len() == 1 && faces[0].is_valid());
    // (Live 596.6602 mm²; the tube's tight curvature turns hundredths of a millimetre into tenths of a percent.)
    let area = faces[0].area().unwrap() * 1e6;
    assert!(close(area, 596.6602, 0.002), "area {area} mm², live 596.6602");
    // Live's samples on the guides and the end profiles, and inside.
    let edge = [[-99.303687, 0.000000, 40.895774], [-43.451064, 0.000000, 19.413991], [-99.308479, -2.455337, 40.925265], [-43.944852, -2.965426, 18.661639], [-99.243254, -4.146792, 40.523869], [-45.237608, -4.798043, 16.691952], [-99.049215, -4.516168, 39.329749], [-46.835512, -4.798151, 14.257333], [-98.956635, -2.790301, 38.760013], [-48.128257, -2.965426, 12.287664], [-98.949077, 0.000000, 38.713504], [-48.622045, -0.000000, 11.535313], [-86.834830, 0.000000, 40.962655], [-87.166517, -0.000000, 38.728982], [-74.216638, 0.000000, 37.411537], [-75.920261, -0.000000, 34.101762], [-62.455009, 0.000000, 31.622312], [-65.974055, -0.000000, 27.270649], [-52.128885, 0.000000, 25.193335], [-57.102450, -0.000000, 19.493481]];
    for p in edge {
        let d = faces[0].project_point(mm(p)).unwrap().distance;
        assert!(d < 1e-6, "boundary point {p:?} {} mm off", d * 1e3);
    }
    let inner = [[-93.035665, -1.239095, 41.410411], [-80.497889, -0.992808, 39.493762], [-68.246646, -0.977959, 34.583264], [-57.200042, -1.139732, 28.261090], [-47.713913, -1.407479, 21.995116], [-93.115099, -3.060033, 41.275012], [-80.653331, -2.660999, 38.920697], [-68.695406, -2.718481, 33.709690], [-57.972079, -3.124356, 27.205711], [-48.669513, -3.739265, 20.725243], [-93.159310, -4.011423, 40.563397], [-80.928453, -3.212264, 38.159591], [-69.473690, -3.163366, 32.717517], [-59.256024, -3.687032, 25.865100], [-50.222406, -4.554235, 18.808800], [-93.194610, -3.326847, 39.796942], [-81.206569, -2.571384, 37.416903], [-70.259634, -2.489114, 31.772486], [-60.546774, -2.920593, 24.566369], [-51.777935, -3.660321, 16.908582], [-93.260124, -1.283805, 39.575879], [-81.366685, -0.977791, 36.872609], [-70.720360, -0.939524, 30.972552], [-61.329442, -1.105588, 23.576410], [-52.737654, -1.394250, 15.664056]];
    for p in inner {
        let d = faces[0].project_point(mm(p)).unwrap().distance;
        assert!(d < 2e-5, "{p:?} {} mm off live's face", d * 1e3);
    }
}

/// c2-surf-workshop-loft's "Loft - With guide" (live core surf-workshop-loft-seams-1202): a three-line profile, two
/// one-curve profiles and a point along one guide. Live splits each one-curve profile at equal parameter (1/3 and 2/3)
/// for the first's corners, one face per span, all of them meeting at the point.
#[test]
fn a_surface_loft_to_a_point_splits_one_curve_profiles_at_equal_parameter() {
    let mm = |x: f64, y: f64, z: f64| DVec3::new(x, y, z) * 1e-3;
    let cubic = |p: [DVec3; 4]| make_wire(&[make_bspline(&p, None, &[0.0, 1.0], &[4, 4], 3, false).unwrap()]).unwrap();
    let at = |p: [DVec3; 4], t: f64| p[0] * (1.0 - t).powi(3) + p[1] * 3.0 * (1.0 - t).powi(2) * t + p[2] * 3.0 * (1.0 - t) * t * t + p[3] * t.powi(3);
    let first = [mm(0.0, 0.0, 60.0), mm(0.0, -30.0, 60.0), mm(0.0, -60.0, 30.0), mm(0.0, -70.0, 0.0)];
    let second = [mm(25.0, 0.0, 50.0), mm(25.0, -40.0, 50.0), mm(25.0, -60.0, 20.0), mm(25.0, -60.0, 0.0)];
    let third = [mm(50.0, 0.0, 40.0), mm(50.0, -30.0, 40.0), mm(50.0, -50.0, 15.0), mm(50.0, -50.0, 0.0)];
    let profiles = [make_polyline(&first, false).unwrap(), cubic(second), cubic(third), make_vertex(mm(75.0, 0.0, 0.0)).unwrap()];
    let guide = make_polyline(&[first[3], second[3], third[3], mm(75.0, 0.0, 0.0)], false).unwrap();
    let r = loft_guided_open(&profiles, &[guide], true, false).unwrap();
    let faces = r.faces();
    assert!(faces.len() == 3 && faces.iter().all(|f| f.is_valid()), "{} faces", faces.len());
    // (The faces are fitted: their seams within 2.5 µm of the profiles' points.)
    let on = |p: DVec3| faces.iter().filter(|f| f.project_point(p).unwrap().distance < 5e-6).count();
    for p in [second, third] {
        for t in [1.0 / 3.0, 2.0 / 3.0] {
            assert_eq!(on(at(p, t)), 2, "the seam at t {t} of the profile at x {} mm", p[0].x * 1e3);
        }
    }
    assert_eq!(on(mm(75.0, 0.0, 0.0)), 3, "the point");
}

/// Live 2291 (c2-hunting-knife's Loft 3, its face to 0.01 µm): between two profiles and two guides along its sides
/// the face blends the profiles linearly and fades each guide's difference from that across by the cubic Hermite
/// 1 - 3u² + 2u³; a guide of several curves pairs by each piece's share of its length, a spline in its own parameter.
/// Two lines lofted between two slanted line guides in their plane, the profiles trimmed by the guides
/// (c2-opt-loft-periodic-trim-thin's Loft 3): live's face is a plane bounded by 4 LINE edges, the trapezoid between.
#[test]
fn a_flat_loft_between_line_guides_has_line_edges() {
    let v = |x: f64, z: f64| DVec3::new(x, 0.0, z);
    let line = |a: DVec3, b: DVec3| make_wire(&[make_line(a, b).unwrap()]).unwrap();
    let profiles = [line(v(150.0, 0.0), v(210.0, 0.0)), line(v(150.0, 40.0), v(210.0, 40.0))];
    let guides = [line(v(160.0, -10.0), v(166.0, 50.0)), line(v(200.0, -10.0), v(194.0, 50.0))];
    let r = loft_guided_open(&profiles, &guides, true, true).unwrap();
    let faces = r.faces();
    assert_eq!(faces.len(), 1);
    assert!(faces[0].is_valid());
    assert!(matches!(faces[0].face_surface(), Ok(Surface::Plane(_))));
    let lines = r.edges().iter().filter(|e| matches!(e.edge_curve(), Ok(Curve::Line { .. }))).count();
    assert_eq!((r.edges().len(), lines), (4, 4), "live's 4 line edges");
    let area = faces[0].area().unwrap();
    assert!((area - 1360.0).abs() < 1e-6, "the trapezoid 38 and 30 wide, 40 high: {area}");
}

/// An open line lofted to an arc, a line and an arc (live c2-genesis-trunk-hanger's Loft 1, 964.888889 mm²): Parasolid
/// cuts the line in thirds, one face per segment (3 faces, 10 edges); split by the chain's lengths it was 965.77 mm².
#[test]
fn an_open_line_lofted_to_three_edges_is_cut_in_thirds() {
    let p = |x: f64, y: f64, z: f64| DVec3::new(x, y, z) * 1e-3;
    let (x0, x1, y, r) = (-21.981786715984344, 20.818213284015653, -7.158214493840937, 10.8);
    let chain = make_wire(&[
        make_arc(p(x0, y, 2.5), DVec3::Z, DVec3::X, r * 1e-3, PI, 1.5 * PI).unwrap(),
        make_line(p(x0, y - r, 2.5), p(x1, y - r, 2.5)).unwrap(),
        make_arc(p(x1, y, 2.5), DVec3::Z, DVec3::X, r * 1e-3, -0.5 * PI, 0.0).unwrap(),
    ])
    .unwrap();
    let top = make_wire(&[make_line(p(27.5, -3.75, 9.584045738629313), p(-27.5, -3.75, 9.584045738629313)).unwrap()]).unwrap();
    let r = loft(&[top, chain], &LoftOptions { solid: false, ..Default::default() }).unwrap().shape;
    assert_eq!((r.faces().len(), r.edges().len()), (3, 10));
    let mut cuts: Vec<f64> = r.vertices().iter().map(|v| v.vertex_point().unwrap()).filter(|q| (q.z * 1e3 - 9.584045738629313).abs() < 1e-6 && q.x.abs() < 0.02).map(|q| q.x * 1e3).collect();
    cuts.sort_by(f64::total_cmp);
    assert!(cuts.len() == 2 && close(cuts[0], -55.0 / 6.0, 1e-6) && close(cuts[1], 55.0 / 6.0, 1e-6), "the line's cuts {cuts:?} mm");
    let area = r.area().unwrap() * 1e6;
    assert!(close(area, 964.888889, 1e-4), "area {area} mm², live 964.888889");
}

/// An arc, a line and an arc lofted to a line in thirds (live c2-genesis-trunk-hanger's Loft 4): the rulings pair the
/// profiles along the smooth chain as live's, the arcs' faces 218.74303 and 223.82756 mm² (each segment at its own
/// fractions: 218.7276 and 223.7877).
#[test]
fn a_loft_between_smooth_chains_pairs_them_along_the_chain() {
    let p = |x: f64, y: f64, z: f64| DVec3::new(x, y, z) * 1e-3;
    let (x0, x1, y, r, z) = (-21.981786715984344, 20.818213284015653, 5.641785506159063, 10.8, 9.584045738629317);
    let chain = make_wire(&[
        make_arc(p(x1, y, 2.5), DVec3::Z, DVec3::X, r * 1e-3, 0.0, 0.5 * PI).unwrap(),
        make_line(p(x1, y + r, 2.5), p(x0, y + r, 2.5)).unwrap(),
        make_arc(p(x0, y, 2.5), DVec3::Z, DVec3::X, r * 1e-3, 0.5 * PI, PI).unwrap(),
    ])
    .unwrap();
    // (The line one edge, cut in thirds to match, as the document's; or already in thirds.)
    let third = 55.0 / 3.0;
    let thirds = make_wire(&[
        make_line(p(27.5, 3.75, z), p(27.5 - third, 3.75, z)).unwrap(),
        make_line(p(27.5 - third, 3.75, z), p(27.5 - 2.0 * third, 3.75, z)).unwrap(),
        make_line(p(27.5 - 2.0 * third, 3.75, z), p(-27.5, 3.75, z)).unwrap(),
    ])
    .unwrap();
    let whole = make_wire(&[make_line(p(27.5, 3.75, z), p(-27.5, 3.75, z)).unwrap()]).unwrap();
    for line in [whole, thirds] {
        let r = loft(&[line, chain.clone()], &LoftOptions { solid: false, ..Default::default() }).unwrap().shape;
        assert!(r.is_valid());
        let mut areas: Vec<f64> = r.faces().iter().map(|f| f.area().unwrap() * 1e6).collect();
        areas.sort_by(f64::total_cmp);
        assert_eq!(areas.len(), 3);
        assert!(close(areas[0], 218.74303, 1e-3) && close(areas[1], 223.82756, 1e-3), "faces {areas:?} mm², live 218.74303 and 223.82756");
        assert!(close(areas[2], 444.28534, 1e-4), "the flat middle {} mm²", areas[2]);
    }
}

/// Straight profiles, a guide of a cubic spline and a line, a straight guide: the face's points at u = 1/2 (the
/// pairing) and 1/4 (the Hermite) level with the spline's end.
#[test]
fn a_loft_between_guides_fades_them_across_as_live() {
    let v = |x: f64, y: f64, z: f64| DVec3::new(x, y, z);
    let line = |a: DVec3, b: DVec3| make_line(a, b).unwrap();
    let (a0, a1, b0, b1) = (v(0., 0., 0.), v(10., 0., 0.), v(0., 20., 3.), v(10., 20., 3.));
    let joint = v(0., 10., 3.);
    let spline = make_bspline(&[a0, v(-2., 3., 0.), v(-3., 8., 2.), joint], None, &[0.0, 1.0], &[4, 4], 3, false).unwrap();
    let share = spline.length().unwrap() / (spline.length().unwrap() + 10.0);
    let g0 = make_wire(&[spline, line(joint, b0)]).unwrap();
    let g1 = make_wire(&[line(a1, b1)]).unwrap();
    let r = loft_guided_open(&[make_wire(&[line(a0, a1)]).unwrap(), make_wire(&[line(b0, b1)]).unwrap()], &[g0, g1], true, false).unwrap();
    let faces = r.faces();
    assert_eq!(faces.len(), 1);
    assert!(faces[0].is_valid());
    let other = a1 + (b1 - a1) * share;
    let lin0 = a0 * (1.0 - share) + b0 * share;
    for u in [0.5, 0.25] {
        let h0 = 1.0 - 3.0 * u * u + 2.0 * u * u * u;
        let want = lin0 + (other - lin0) * u + (joint - lin0) * h0;
        let d = faces[0].project_point(want).unwrap().distance;
        assert!(d < 1e-6, "u {u}: {d} off the face");
    }
}

/// Live 2620 / 3027 (c2-hunting-knife's Loft 3): a guide of several pieces is one C1 curve. Each piece has its share of
/// the guide's length, and at a joint both pieces run at the geometric mean of their own speeds there (each piece's
/// parameter eased by a cubic); the guide's ends keep theirs. A guide of a cubic spline and a line, a straight guide.
#[test]
fn a_loft_guide_of_pieces_runs_at_the_geometric_mean_of_their_speeds() {
    let v = |x: f64, y: f64, z: f64| DVec3::new(x, y, z);
    let line = |a: DVec3, b: DVec3| make_line(a, b).unwrap();
    let (a0, a1, b0, b1) = (v(0., 0., 0.), v(10., 0., 0.), v(0., 20., 3.), v(10., 20., 3.));
    let joint = v(0., 10., 3.);
    let spline = make_bspline(&[a0, v(-2., 3., 0.), v(-3., 8., 2.), joint], None, &[0.0, 1.0], &[4, 4], 3, false).unwrap();
    let (ls, total) = (spline.length().unwrap(), spline.length().unwrap() + 10.0);
    let share = ls / total;
    // The pieces' own speeds at the joint, over their shares of the face's [0, 1]: the spline's end tangent over its
    // share (its poles' last leg times 3), the line's length over its share.
    let spline_speed = 3.0 * joint.distance(v(-3., 8., 2.)) / share;
    let line_speed = total;
    let mean = (spline_speed * line_speed).sqrt();
    let g0 = make_wire(&[spline, line(joint, b0)]).unwrap();
    let g1 = make_wire(&[line(a1, b1)]).unwrap();
    let r = loft_guided_open(&[make_wire(&[line(a0, a1)]).unwrap(), make_wire(&[line(b0, b1)]).unwrap()], &[g0, g1], true, false).unwrap();
    let face = r.faces()[0].clone();
    let [u0, u1, v0, v1] = face.uv_bounds().unwrap();
    // The side on the spline (u at one end), run along in v.
    let on = |u: f64, w: f64| face.point_at_uv(u, w).unwrap();
    let side = if on(u0, v0).distance(a0) < 1e-6 || on(u0, v1).distance(a0) < 1e-6 { u0 } else { u1 };
    let from_a0 = on(side, v0).distance(a0) < 1e-6;
    let at = |t: f64| if from_a0 { v0 + (v1 - v0) * t } else { v1 - (v1 - v0) * t };
    let h = 1e-6;
    let speed = |t0: f64, t1: f64| on(side, at(t0)).distance(on(side, at(t1))) / (t1 - t0).abs();
    // Off the joint by a step: the surface's spans meet there within tolerance, not to the last digit.
    let (left, right) = (speed(share - 2.0 * h, share - h), speed(share + h, share + 2.0 * h));
    assert!((left - mean).abs() < 1e-3 * mean && (right - mean).abs() < 1e-3 * mean, "at the joint: {left} and {right}, the mean of {spline_speed} and {line_speed} is {mean}");
}

/// Live 2276 (loft Start condition Normal to profile, magnitude 1, End None): a Ø20 circle on Top lofted to a Ø20
/// circle (D) 10 up and 5 aside, (I) 20 up and 5 aside (live's volumes), (G) on the plane x = 15 centred (15, 0, 15):
/// a solid facing out (it came out inside out, -5300 mm³) with its start step per pole column (0.9 (c·n) + 0.1 |c| over 3
/// for the column's chord c), near live's 5939.34 (its circles' pairing isn't ours yet: within 3 %).
#[test]
fn a_circle_loft_normal_to_its_start_as_live() {
    let circle = |plane: Plane| -> Shape { make_face_from_wire(&make_wire_2d(&plane, &[Segment2d::Circle { center: DVec2::ZERO, radius: 10.0 }]).unwrap(), true).unwrap() };
    let start = circle(Plane::xy());
    for (case, end, want) in [
        ("D", Plane::new(DVec3::new(5.0, 0.0, 10.0), DVec3::Z, DVec3::X), 3141.715161783061),
        ("I", Plane::new(DVec3::new(5.0, 0.0, 20.0), DVec3::Z, DVec3::X), 6283.005657435383),
        ("G", Plane::new(DVec3::new(15.0, 0.0, 15.0), DVec3::X, DVec3::Y), 5939.340041298628),
    ] {
        let l = loft(&[start.clone(), circle(end)], &LoftOptions { solid: true, start: LoftEnd::Normal(1.0), ..Default::default() }).unwrap();
        let v = l.shape.volume().unwrap();
        assert!(l.shape.is_valid(), "{case}");
        let tol = if case == "G" { 0.03 } else { 1e-4 };
        assert!(close(v, want, tol), "{case}: {v} vs live {want}");
    }
}

/// Live 2228 (c2-impeller-loft's Loft Gehäuse at V255): a Ø65 circle lofted, Normal to profile, to a D of a line, a
/// spline and a line closed by a line. Along the smooth line-spline-line run each section's own parameter is a cubic
/// in the face's u, its speed at a joint the geometric mean of the two pieces' (not each piece paired by its own
/// parameter: 257,272.8 mm³), and the start step is the rule at every u (per pole only: 258,101). Live 257,078.4
/// (its massproperties 257,080.9), its face within 0.3 µm of ours.
#[test]
fn a_loft_pairs_a_smooth_run_of_pieces_as_live() {
    let l = impeller_loft(1.0);
    assert!(l.is_valid());
    assert_eq!(l.faces().len(), 4);
    let v = l.volume().unwrap();
    assert!(close(v, 257_080.0, 2e-5), "{v} vs live 257,078.4 / 257,080.9");
}

/// c2-impeller-loft's Loft Gehäuse: the vertices the matching split the circle's long arc at stay through later
/// shells, Booleans and unifies, as live's (JJM / JJU after Boolean Flansch+Gehäuse, q2985), though the three arcs
/// lie between the same side face and end face.
#[test]
fn a_lofts_added_vertices_stay_for_good() {
    let l = impeller_loft(1.0);
    let u = unify_same_domain(&l).unwrap().shape;
    let arcs = |s: &Shape, r: f64| s.edges().iter().filter(|e| e.edge_info().is_ok_and(|i| matches!(i.curve, Curve::Circle { radius, .. } if (radius - r).abs() < 1e-9 * r))).count();
    assert_eq!(arcs(&l, 32.5), 4);
    assert_eq!(arcs(&u, 32.5), 4);
    // Shelled 3 mm with the circle's end open (Shell Gehäuse, on its own copy of the solid; in m, as the model's): its
    // rim keeps them too.
    let _ = set_working_scale(1000.0);
    let m = impeller_loft(1e-3);
    let cap = m.faces().into_iter().find(|f| f.face_plane().ok().flatten().is_some_and(|p| p.unit_normal().x.abs() > 1.0 - 1e-9 && p.origin.x.abs() < 1e-12)).expect("the circle's end");
    let s = shell_solid(&m, &[cap], 0.003, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    assert_eq!(arcs(&s, 0.0325), 4);
    let u = unify_same_domain(&s).unwrap().shape;
    assert_eq!(arcs(&u, 0.0325), 4);
    // A block fused into its far end (Boolean 1, the result's edges made anew): the same.
    let block = make_box_corners(DVec3::new(0.03, -0.01, -0.002), DVec3::new(0.05, 0.01, 0.01)).unwrap();
    let f = boolean(BooleanOp::Fuse, &[u], &[block], &BooleanOptions::default()).unwrap().shape;
    let u = unify_same_domain(&f).unwrap().shape;
    assert_eq!(arcs(&u, 0.0325), 4);
}

/// c2-impeller-loft's Chamfer Stevenrohr Halterung (its part at feature 26): an Offset chamfer, 3.5 mm down the stern
/// tube's side at 20°, of the tube end's arc and two 0.31 mm spline edges meeting it at 8.9°, which OCCT's chamfer
/// can't build, as a cut by rim_chamfer's tool. The strips' chamfers run on along their spline to Part 3's cylinder, as
/// live's (q2985c): the mitres at (5, ±2.59, -41.7795) mm, the run-on ends at (5, ±0.6138, -43.4532), 120.04 mm³ off
/// (ours 119.67: the run-on's spline taken on past its end), 33 faces as live's.
#[test]
fn a_tube_ends_offset_chamfer_runs_on_to_the_face_beyond_as_live() {
    let _ = set_working_scale(1000.0);
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/blend/impeller-chamfer26.bin");
    let s = Shape::from_bin_bytes(&std::fs::read(path).unwrap()).unwrap();
    // The end's arc and two strips: on x 5 at both ends, 53.6106 and 0.3117 mm long.
    let edges: Vec<usize> = (0..s.count(ShapeType::Edge))
        .filter(|&i| {
            let info = s.sub_shape(ShapeType::Edge, i).unwrap().edge_info().unwrap();
            let on_end = (info.start.x - 0.005).abs() < 1e-9 && (info.end.x - 0.005).abs() < 1e-9 && !info.closed;
            on_end && [53.6106, 0.3117].iter().any(|l| (info.length * 1e3 - l).abs() < 1e-3)
        })
        .collect();
    assert_eq!(edges.len(), 3);
    let d = 0.0035;
    let rc = rim_chamfer::prism_rim_chamfer(&s, &edges, d, d * 20f64.to_radians().tan()).unwrap().expect("the chamfer's tool");
    let cut = boolean(BooleanOp::Cut, std::slice::from_ref(&s), std::slice::from_ref(&rc.tool), &BooleanOptions::default()).unwrap().shape;
    assert!(cut.is_valid() && cut.count(ShapeType::Solid) == 1);
    let off = (s.volume().unwrap() - cut.volume().unwrap()) * 1e9;
    assert!((off - 120.04).abs() < 0.5, "{off} mm³ off, live 120.04");
    for (y, z) in [(2.59, -41.7795), (-2.59, -41.7795), (0.6138, -43.4532), (-0.6138, -43.4532)] {
        let at = DVec3::new(5.0, y, z) * 1e-3;
        assert!(cut.vertices().iter().any(|v| v.vertex_point().is_ok_and(|p| p.distance(at) < 5e-6)), "no vertex near (5, {y}, {z}) mm");
    }
    // The stop cylinder (in two pieces in the input) one face round the run-ons: live's 33 faces.
    let un = unify_same_domain_precise(&cut).unwrap().shape;
    assert!(un.is_valid());
    assert_eq!(un.count(ShapeType::Face), 33);
    let stop = |x: &Shape| {
        x.faces().iter().filter(|f| matches!(f.face_surface(), Ok(Surface::Cylinder { origin, .. }) if (origin.x - 0.12).abs() < 1e-9)).count()
    };
    assert_eq!((stop(&s), stop(&un)), (2, 1));
    // The strips' bevels ruled in their edge's normal planes, e (1.2739 mm) in along the end face (live's JeG / JeK).
    let e = d * 20f64.to_radians().tan();
    let mut checked = 0;
    for (k, &x) in edges.iter().enumerate() {
        let edge = s.sub_shape(ShapeType::Edge, x).unwrap();
        let info = edge.edge_info().unwrap();
        if info.length > 1e-3 {
            continue;
        }
        let to = |f: &Shape| distance(&make_vertex(rc.on_chamfer[k]).unwrap(), f).unwrap().distance;
        let face = rc.tool.faces().into_iter().min_by(|a, b| to(a).total_cmp(&to(b))).expect("the strip's bevel");
        let [u0, u1, v0, v1] = face.uv_bounds().unwrap();
        let at = |a: f64, b: f64| face.point_at_uv(a, b).unwrap();
        // (Whichever way it is ruled: the straight one.)
        let along_u = (at((u0 + u1) / 2.0, v0) - (at(u0, v0) + at(u1, v0)) / 2.0).length() < 1e-12;
        for j in 1..20 {
            let t = j as f64 / 20.0;
            let (a, b) = if along_u { (at(u0, v0 + (v1 - v0) * t), at(u1, v0 + (v1 - v0) * t)) } else { (at(u0 + (u1 - u0) * t, v0), at(u0 + (u1 - u0) * t, v1)) };
            let q = a + (b - a) * ((0.005 - a.x) / (b.x - a.x));
            let near = distance(&make_vertex(q).unwrap(), &edge).unwrap().point_b;
            if near.distance(info.start).min(near.distance(info.end)) < 1e-7 {
                continue;
            }
            let off = q - near;
            assert!((off.length() - e).abs() < 1e-8, "ruling {t} lies {} mm in, live {}", off.length() * 1e3, e * 1e3);
            let out_of_plane = (b - a).dot(DVec3::X.cross(off).normalize()) / (b - a).length();
            assert!(out_of_plane.abs() < 1e-5, "ruling {t} out of the edge's normal plane by {out_of_plane}");
            checked += 1;
        }
    }
    assert!(checked >= 6, "{checked} rulings checked");
    // Past its face's end along the rim, a strip's bevel runs on straight from 5% of the face further (its surface's end
    // in live), through the tip of the round Fillet 3 runs on over it (live's JfO corner; from the face's end: 0.0675 mm off).
    let tip = DVec3::new(0.097176, 0.957083, -46.774242) * 1e-3;
    let k = edges.iter().position(|&x| s.sub_shape(ShapeType::Edge, x).unwrap().edge_info().is_ok_and(|i| i.length < 1e-3 && i.start.y > 0.0)).unwrap();
    let near = |f: &Shape| distance(&make_vertex(rc.on_chamfer[k]).unwrap(), f).unwrap().distance;
    let bevel = cut.faces().into_iter().min_by(|a, b| near(a).total_cmp(&near(b))).unwrap();
    let on = extend_face_part_over(&bevel, &[tip], 0.0).unwrap();
    let miss = distance(&make_vertex(tip).unwrap(), &on).unwrap().distance;
    assert!(miss < 5e-6, "the run-on bevel passes {} mm from the round's tip, live 0", miss * 1e3);
    // Where the chain stops, the line between the tube and the side face runs on through the cut as one line (live).
    let mut ends: Vec<DVec3> = Vec::new();
    for &x in &edges {
        let i = s.sub_shape(ShapeType::Edge, x).unwrap().edge_info().unwrap();
        for p in [i.start, i.end] {
            match ends.iter().position(|q| q.distance(p) < 1e-9) {
                Some(k) => {
                    ends.remove(k);
                }
                None => ends.push(p),
            }
        }
    }
    assert_eq!(ends.len(), 2);
    let joined = join_edges_at(&un, &ends, 1e-8, 5e-3).unwrap().shape;
    assert!(joined.is_valid());
    for p in ends {
        assert!(!joined.vertices().iter().any(|v| v.vertex_point().is_ok_and(|q| q.distance(p) < 1e-7)), "the line stays split at {p}");
    }
}

/// The impeller's Loft Gehäuse, a unit `mm` long: its sketches' circle (in two arcs) to the flange's D, Normal to
/// profile at the circle.
fn impeller_loft(mm: f64) -> Shape {
    let v = |x: f64, y: f64| DVec2::new(x, y) * mm;
    // The sketch's circle: two arcs meeting where the D's short side lines up (±40.68° off +z).
    let (p, q) = (v(21.1864836303326, 24.6451397111407), v(-21.1864836303326, 24.6451397111407));
    let arcs = [Segment2d::Arc3 { a: p, mid: v(0.0, 32.5), b: q }, Segment2d::Arc3 { a: q, mid: v(0.0, -32.5), b: p }];
    let circle = make_face_from_wire(&make_wire_2d(&Plane::new(DVec3::new(0.0, 0.0, -34.0) * mm, DVec3::X, DVec3::Y), &arcs).unwrap(), true).unwrap();
    let (a, b) = (v(82.4182569980622, -30.0), v(82.4182569980622, 30.0));
    let spline = Segment2d::BSpline {
        poles: vec![a, v(99.8985510837477, -30.0), v(159.331083452021, 0.0), v(101.439282012209, 30.0), b],
        weights: None,
        knots: vec![0.0, 0.5, 1.0],
        mults: vec![4, 1, 4],
        degree: 3,
        periodic: false,
    };
    let (c, d) = (v(10.0, 30.0), v(10.0, -30.0));
    let profile = make_face_2d(&Plane::xy(), &[Segment2d::Line { a: d, b: a }, spline, Segment2d::Line { a: b, b: c }, Segment2d::Line { a: c, b: d }], &[]).unwrap();
    loft(&[circle, profile], &LoftOptions { solid: true, start: LoftEnd::Normal(1.0), squared_start_rule: true, ..Default::default() }).unwrap().shape
}

/// c2-cov2-transform-curvepattern-split-moveface-draft-loft's "Loft tangent to profile normal direction" (live
/// 1214): a 20 mm square tangent to its plane lofted to a circle of 8 at 30 mm, normal to Top there. Across the circle
/// live's field is the thirds spline of its own normals times the projected chord: mid-face, half way up, the side sits
/// at 9.02426 mm from the axis as live's (the projected chord put it at 8.9947 mm, 0.03 inside).
#[test]
fn a_loft_normal_to_a_direction_at_a_circle_leaves_square_to_it_as_live() {
    let mm = 1e-3;
    let r = rect_face(&Plane::xy(), 20.0 * mm, 20.0 * mm);
    let c = make_wire_2d(&Plane::xy().offset(30.0 * mm), &[Segment2d::Circle { center: DVec2::ZERO, radius: 8.0 * mm }]).unwrap();
    let opts = LoftOptions { solid: true, start: LoftEnd::Tangent(1.0), end: LoftEnd::AcrossDirection(1.0, DVec3::Z), ..Default::default() };
    let l = loft(&[r, c], &opts).unwrap();
    assert!(l.shape.is_valid());
    let at = DVec3::new(0.0, -9.0, 15.0) * mm;
    let q = l.shape.faces().into_iter().filter(|f| !f.is_planar()).filter_map(|f| f.project_point(at).ok()).min_by(|a, b| a.point.distance(at).total_cmp(&b.point.distance(at))).unwrap();
    assert!((q.point.y / mm + 9.02426).abs() < 2e-3, "mid-face half way up at y {:.5} mm, live -9.02426", q.point.y / mm);
}

/// c2-impeller-loft's Loft (live: its ends' rims the sketches' 4 circles and 3 lines): a loft's edges on its sections
/// keep the sections' curves, not ThruSections' B-spline copies; a square to a circle with Normal to profile, its 4
/// lines and the circle's 4 arcs, valid.
#[test]
fn a_lofts_rims_keep_their_sections_curves() {
    let r = rect_face(&Plane::xy(), 4.0, 4.0);
    let c = make_wire_2d(&Plane::xy().offset(5.0), &[Segment2d::Circle { center: DVec2::ZERO, radius: 2.0 }]).unwrap();
    let l = loft(&[r, c], &LoftOptions { solid: true, start: LoftEnd::Normal(1.0), ..Default::default() }).unwrap();
    assert!(l.shape.is_valid());
    let kinds = |want: fn(&Curve) -> bool| l.shape.edges().iter().filter(|e| e.edge_info().is_ok_and(|i| want(&i.curve))).count();
    assert_eq!(kinds(|c| matches!(c, Curve::Line { .. })), 4, "the square's lines");
    assert_eq!(kinds(|c| matches!(c, Curve::Circle { .. })), 4, "the circle's arcs");
}

/// LOFT-VERTEX-MATCH (live 2162: c2-impeller-loft's circle, two arcs of 81.36 and 278.64 deg, lofted to the four
/// corners of a D): the section with fewer vertices gets the others' corners spread evenly along the edge they fall
/// in, its long arc in thirds (3 x 92.88 deg), not at the other section's arc-length positions.
#[test]
fn a_lofts_added_vertices_split_their_edge_evenly() {
    let r = rect_face(&Plane::xy(), 4.0, 4.0);
    let at = |deg: f64| DVec2::new(deg.to_radians().cos(), deg.to_radians().sin()) * 2.0;
    let (a, b) = (90.0 - 40.68, 90.0 + 40.68);
    let c = make_wire_2d(&Plane::xy().offset(5.0), &[Segment2d::Arc3 { a: at(a), mid: at(90.0), b: at(b) }, Segment2d::Arc3 { a: at(b), mid: at(270.0), b: at(a + 360.0) }]).unwrap();
    let l = loft(&[r, c], &LoftOptions { solid: true, ..Default::default() }).unwrap();
    assert!(l.shape.is_valid());
    let mut arcs: Vec<f64> = l.shape.edges().iter().filter_map(|e| e.edge_info().ok()).filter(|i| matches!(i.curve, Curve::Circle { .. })).map(|i| (i.length / 2.0).to_degrees()).collect();
    arcs.sort_by(f64::total_cmp);
    assert_eq!(arcs.len(), 4, "{arcs:?}");
    assert!((arcs[0] - 81.36).abs() < 1e-6 && arcs[1..].iter().all(|x| (x - 92.88).abs() < 1e-6), "{arcs:?}");
}

/// Live c2-surf-workshop-loft's Loft 2: three lines lofted to a quintic Bezier cut it at even steps of its parameter,
/// 25.4816 / 19.5247 / 23.0474 mm (live's lengths, 2e-4 short of the exact curve's); by arc length it was 3 x 22.69.
#[test]
fn a_lofts_added_vertices_split_a_spline_at_even_parameters() {
    let p = |x: f64, u: f64, v: f64| DVec3::new(x, u, v) * 1e-3;
    let lines = make_wire(&[
        make_line(p(0.0, 0.0, 57.8308), p(0.0, -33.5192, 57.8308)).unwrap(),
        make_line(p(0.0, -33.5192, 57.8308), p(0.0, -63.5651, 32.6307)).unwrap(),
        make_line(p(0.0, -63.5651, 32.6307), p(0.0, -69.2192, 0.0)).unwrap(),
    ])
    .unwrap();
    let poles = [(0.0, 39.856141), (-22.685007, 39.856141), (-21.4116, 19.231975), (-28.335111, 15.129153), (-50.6442, 20.367741), (-50.6442, 0.0)].map(|(u, v)| p(50.0, u, v));
    let spline = make_wire(&[make_bspline(&poles, None, &[0.0, 1.0], &[6, 6], 5, false).unwrap()]).unwrap();
    let bezier = |t: f64| (0..6).map(|i| poles[i] * [1.0, 5.0, 10.0, 10.0, 5.0, 1.0][i] * t.powi(i as i32) * (1.0 - t).powi(5 - i as i32)).sum::<DVec3>();
    let r = loft(&[lines, spline], &LoftOptions { solid: false, ..Default::default() }).unwrap().shape;
    assert_eq!((r.faces().len(), r.edges().len()), (3, 10));
    let cuts: Vec<DVec3> = r.vertices().iter().map(|v| v.vertex_point().unwrap()).filter(|q| (q.x - 0.05).abs() < 1e-9 && q.z > 1e-6 && q.y < -1e-6).collect();
    for t in [1.0 / 3.0, 2.0 / 3.0] {
        assert!(cuts.iter().any(|q| q.distance(bezier(t)) < 1e-9), "a cut at t {t}: {cuts:?}");
    }
    let mut pieces: Vec<f64> = r.edges().iter().filter_map(|e| e.edge_info().ok()).filter(|i| (i.start.x - 0.05).abs() < 1e-9 && (i.end.x - 0.05).abs() < 1e-9).map(|i| i.length * 1e3).collect();
    pieces.sort_by(f64::total_cmp);
    assert!(pieces.len() == 3 && [19.5247, 23.0474, 25.4816].iter().zip(&pieces).all(|(w, g)| close(*g, *w, 3e-4 * w)), "{pieces:?} mm");
}

/// Live 2162: a polygon lofted to a circle between parallel planes cuts the circle into as many equal arcs, one cut at
/// the polygon's first corner's angle about the circle's centre (60 x 30 rectangles to a Ø65 circle 40 above: centred,
/// -153.435 / -63.435 / 26.565 / 116.565 deg; centred at (20, 0), -123.69 / -33.69 / 56.31 / 146.31).
#[test]
fn a_circle_lofted_to_a_polygon_splits_from_its_first_corner_about_its_centre() {
    for (cx, want) in [(0.0, [-153.435, -63.435, 26.565, 116.565]), (20.0, [-123.69, -33.69, 56.31, 146.31])] {
        let p = [(-30.0, -15.0), (30.0, -15.0), (30.0, 15.0), (-30.0, 15.0)].map(|(x, y)| DVec2::new(x + cx, y));
        let poly = make_wire_2d(&Plane::xy(), &(0..4).map(|i| Segment2d::Line { a: p[i], b: p[(i + 1) % 4] }).collect::<Vec<_>>()).unwrap();
        let c = make_wire_2d(&Plane::xy().offset(40.0), &[Segment2d::Circle { center: DVec2::ZERO, radius: 32.5 }]).unwrap();
        let l = loft(&[poly, c], &LoftOptions { solid: true, ..Default::default() }).unwrap();
        assert!(l.shape.is_valid());
        let mut got: Vec<f64> = l.shape.vertices().iter().filter_map(|v| v.vertex_point().ok()).filter(|p| (p.z - 40.0).abs() < 1e-6).map(|p| p.y.atan2(p.x).to_degrees()).collect();
        got.sort_by(f64::total_cmp);
        assert!(got.len() == 4 && got.iter().zip(want).all(|(g, w)| (g - w).abs() < 1e-2), "centre at {cx}: {got:?}");
    }
}

#[test]
fn extrude_variants() {
    let f = rect_face(&Plane::xy(), 2.0, 2.0);
    let s = extrude_symmetric(&f, DVec3::new(0.0, 0.0, 4.0)).unwrap();
    let bb = s.shape.bounding_box(true).unwrap();
    assert!(close(bb.min.z, -2.0, 1e-6) && close(bb.max.z, 2.0, 1e-6));
    assert_eq!(s.history.first_faces().len(), 1);
    let t = extrude_between(&f, DVec3::new(0.0, 0.0, -1.0), DVec3::new(0.0, 0.0, 3.0), 0.0).unwrap();
    assert!(close(t.shape.volume().unwrap(), 16.0, 1e-9));
    let first = t.shape.sub_shape(ShapeType::Face, t.history.first_faces()[0] as usize).unwrap();
    assert!(close(first.centroid().unwrap().z, -1.0, 1e-9));
    // Draft: positive angle narrows the profile.
    let d = extrude_between(&f, DVec3::ZERO, DVec3::new(0.0, 0.0, 2.0), 5f64.to_radians()).unwrap();
    let v = d.shape.volume().unwrap();
    assert!(v < 8.0 && v > 6.0, "draft volume {v}");
    assert!(d.shape.is_valid());
    assert_eq!(d.history.last_faces().len(), 1);
    // Surface extrude of a wire.
    let w = make_polyline(&[DVec3::ZERO, DVec3::X, DVec3::new(1.0, 1.0, 0.0)], false).unwrap();
    let srf = extrude(&w, DVec3::Z).unwrap();
    assert_eq!(srf.shape.faces().len(), 2);
    // Up to point.
    let u = extrude_up_to_point(&f, DVec3::Z, DVec3::new(5.0, 5.0, 3.0)).unwrap();
    assert!(close(u.shape.volume().unwrap(), 12.0, 1e-9));
}

/// A region partly inside the body it is extruded up to (the body crosses its sketch plane): its pieces below the body
/// and inside it touch, one solid, as Onshape's one body per region (asm-bjr-config studio 5d8bc1's Extrude 55: two
/// solids sharing a face made our Boolean decline the fuse).
#[test]
fn an_up_to_extrude_starting_inside_its_body_is_one_solid() {
    let f = make_face_from_wire(&make_polyline(&[DVec3::ZERO, DVec3::new(10.0, 0.0, 0.0), DVec3::new(10.0, 10.0, 0.0), DVec3::new(0.0, 10.0, 0.0)], true).unwrap(), true).unwrap();
    let crossing = make_box_corners(DVec3::new(-5.0, -5.0, -5.0), DVec3::new(5.0, 15.0, 5.0)).unwrap();
    let above = make_box_corners(DVec3::new(-5.0, -5.0, 8.0), DVec3::new(15.0, 15.0, 12.0)).unwrap();
    let r = extrude_up_to(&f, DVec3::Z, &Shape::compound(&[crossing, above]), 0.0).unwrap();
    assert_eq!(r.shape.solids().len(), 1);
    assert!(r.shape.is_valid());
    assert!(close(r.shape.volume().unwrap(), 10.0 * 10.0 * 8.0, 1e-6), "{}", r.shape.volume().unwrap());
}

#[test]
fn extrude_up_to_face_and_body() {
    // Inclined plane face as target.
    let target_plane = Plane::new(DVec3::new(0.0, 0.0, 5.0), DVec3::new(0.0, 0.0, 1.0), DVec3::X);
    let tgt = make_plane_face(&target_plane, -10.0, 10.0, -10.0, 10.0).unwrap();
    let f = rect_face(&Plane::xy(), 2.0, 2.0);
    let r = extrude_up_to(&f, DVec3::Z, &tgt, 0.0).unwrap();
    assert!(close(r.shape.volume().unwrap(), 20.0, 1e-6), "{}", r.shape.volume().unwrap());
    assert_eq!(r.history.first_faces().len(), 1);
    assert_eq!(r.history.last_faces().len(), 1);
    // Up to a body: a box floating at z in [3, 6].
    let body = make_box(&Plane::new(DVec3::new(-5.0, -5.0, 3.0), DVec3::Z, DVec3::X), 10.0, 10.0, 3.0).unwrap();
    let r2 = extrude_up_to(&f, DVec3::Z, &body, 0.0).unwrap();
    assert!(close(r2.shape.volume().unwrap(), 12.0, 1e-6));
    // Target that does not cover the profile -> error.
    let small = make_plane_face(&target_plane, -0.1, 0.1, -0.1, 0.1).unwrap();
    assert!(extrude_up_to(&f, DVec3::Z, &small, 0.0).is_err());
}

#[test]
fn draft_faces() {
    let b = box10();
    let sides: Vec<Shape> = b
        .faces()
        .into_iter()
        .filter(|f| f.face_plane().unwrap().unwrap().normal.z.abs() < 0.5)
        .collect();
    assert_eq!(sides.len(), 4);
    let r = draft(&b, &sides, DVec3::Z, &Plane::xy(), 3f64.to_radians()).unwrap();
    assert!(r.shape.is_valid());
    let v = r.shape.volume().unwrap();
    assert!((v - 1000.0).abs() > 1.0, "volume {v}");
    for (i, _) in sides.iter().enumerate() {
        let fi = b.index_of(&sides[i], ShapeType::Face).unwrap() as u32;
        assert_eq!(r.history.modified(0, ShapeType::Face, fi).len(), 1);
    }
}

#[test]
fn thicken_and_offset() {
    let f = rect_face(&Plane::xy(), 2.0, 2.0);
    let t = thicken(&f, 1.0, 0.0).unwrap();
    assert!(close(t.shape.volume().unwrap().abs(), 4.0, 1e-6));
    let t2 = thicken(&f, 1.0, 0.5).unwrap();
    assert!(close(t2.shape.volume().unwrap().abs(), 6.0, 1e-6));
    let o = offset_shape(&f, 2.0, JoinType::Arc).unwrap();
    assert!(close(o.shape.bounding_box(true).unwrap().center().z, 2.0, 1e-6));
    let b = box10();
    let ob = offset_shape(&b, 1.0, JoinType::Intersection).unwrap();
    assert!(close(ob.shape.volume().unwrap().abs(), 1728.0, 1e-6));
}

/// A sheet whose faces meet at an angle, thickened to one side (c2-surf-workshop-split's Thicken 1: walls standing round
/// a sheet's hole, 16022 mm³ against live's 14590): the faces' offsets meet where they cross, as live. An L of two
/// 20 x 10 faces thickened 1 mm: 20 x 19 inside its corner, 20 x 21 outside (each face's own slab: 400 both ways).
#[test]
fn a_sheets_faces_meeting_at_an_angle_thicken_to_where_their_offsets_cross() {
    let floor = rect_face(&Plane::new(DVec3::new(10.0, 5.0, 0.0), DVec3::Z, DVec3::X), 20.0, 10.0);
    let wall = rect_face(&Plane::new(DVec3::new(10.0, 0.0, 5.0), DVec3::Y, DVec3::X), 20.0, 10.0);
    let l = sew(&[floor, wall], 1e-6, false).unwrap().shape;
    let mut v: Vec<f64> = [(1.0, 0.0), (0.0, 1.0)].iter().map(|&(t1, t2)| {
        let r = thicken(&l, t1, t2).unwrap();
        assert!(r.shape.is_valid());
        r.shape.volume().unwrap().abs()
    }).collect();
    v.sort_by(f64::total_cmp);
    assert!(close(v[0], 380.0, 1e-6) && close(v[1], 420.0, 1e-6), "{v:?}");
}

/// An open tube's walls thickened both ways (live sw405-thin-mid: a thin Sweep of a 40 x 10 face, Mid plane 5 mm,
/// 15000 mm³): each side's offsets meet at the corners, as one side's do; face by face they overlapped (9486). 1 mm in
/// and 3 mm out: 46 x 16 outside, 38 x 8 inside, 30 long.
#[test]
fn a_tube_sheet_thickened_both_ways_meets_at_its_corners() {
    let faces = [
        rect_face(&Plane::new(DVec3::new(20.0, 15.0, 0.0), DVec3::Z, DVec3::X), 40.0, 30.0),
        rect_face(&Plane::new(DVec3::new(20.0, 15.0, 10.0), DVec3::Z, DVec3::X), 40.0, 30.0),
        rect_face(&Plane::new(DVec3::new(0.0, 15.0, 5.0), DVec3::X, DVec3::Y), 30.0, 10.0),
        rect_face(&Plane::new(DVec3::new(40.0, 15.0, 5.0), DVec3::X, DVec3::Y), 30.0, 10.0),
    ];
    let tube = sew(&faces, 1e-6, false).unwrap().shape;
    let bottom = tube.faces().into_iter().find(|f| close(f.centroid().unwrap().z, 0.0, 1e-9)).unwrap();
    let inward = bottom.normal_at_point(DVec3::new(20.0, 15.0, 0.0)).unwrap().z > 0.0;
    let (in1, out3) = if inward { (1.0, 3.0) } else { (3.0, 1.0) };
    for ((t1, t2), want) in [((2.5, 2.5), 15000.0), ((in1, out3), (46.0 * 16.0 - 38.0 * 8.0) * 30.0)] {
        let r = thicken_plain(&tube, t1, t2).unwrap();
        assert!(r.shape.is_valid() && !r.shape.self_intersects(), "{t1} {t2}");
        let v = r.shape.volume().unwrap().abs();
        assert!(close(v, want, 1e-9), "{t1} {t2}: {v} mm3 vs {want}");
        // Four walls' two offsets and the two end rings.
        assert_eq!(r.shape.faces().len(), 10, "{t1} {t2}");
    }
}

#[test]
fn delete_and_offset_faces() {
    let b = box10();
    let hole = make_cylinder(&Plane::new(DVec3::new(5.0, 5.0, -1.0), DVec3::Z, DVec3::X), 2.0, 12.0, 2.0 * PI).unwrap();
    let holed = cut(&b, &hole).unwrap().shape;
    let cyl: Vec<Shape> = holed.faces().into_iter().filter(|f| matches!(f.face_surface().unwrap(), Surface::Cylinder { .. })).collect();
    assert!(!cyl.is_empty());
    let r = delete_faces(&holed, &cyl).unwrap();
    assert!(close(r.shape.volume().unwrap(), 1000.0, 1e-6));
    let top = face_at_z(&b, 10.0);
    let o = offset_faces(&b, &[top], 2.0).unwrap();
    assert!(close(o.shape.volume().unwrap(), 1200.0, 1e-6), "{}", o.shape.volume().unwrap());
    assert!(matches!(replace_face(&b, &[], &b), Err(KernelError::Unsupported(_))));
}

/// A free-form face pinched to a point where its normal has no one direction (a ruled loft from a bent profile to a
/// point: the rulings leave the point at different angles): Thicken fails, as Parasolid's (c2-surf-workshop-
/// singularities' Thicken failure), where OCCT's offset crashed. A plane fan to a point thickens.
#[test]
fn thicken_fails_a_face_pinched_where_its_normal_has_no_one_direction() {
    let v = |x: f64, y: f64, z: f64| DVec3::new(x, y, z);
    let (a0, a1, apex) = (v(-10., 0., 0.), v(10., 0., 0.), v(0., 20., 0.));
    let ruled = LoftOptions { ruled: true, ..Default::default() };
    let bent = make_bspline(&[a0, v(0., 0., 8.), a1], None, &[0.0, 1.0], &[3, 3], 2, false).unwrap();
    let r = loft(&[make_wire(&[bent]).unwrap(), make_vertex(apex).unwrap()], &ruled).unwrap().shape;
    assert!(r.faces().len() == 1 && r.faces()[0].is_valid());
    let e = thicken(&r, 1.0, 0.0).map(|_| ()).unwrap_err().to_string();
    assert!(e.contains("pinched"), "{e}");
    let flat = make_bspline(&[a0, v(0., -2., 0.), a1], None, &[0.0, 1.0], &[3, 3], 2, false).unwrap();
    let f = loft(&[make_wire(&[flat]).unwrap(), make_vertex(apex).unwrap()], &ruled).unwrap().shape;
    assert!(thicken(&f, 1.0, 0.0).is_ok());
}

/// Two chamfers on opposite edges of a block, deleted at once: OCCT removes each on its own (two features apart, each
/// under its work bound), the block whole again.
#[test]
fn chamfers_apart_deleted_at_once_each_go() {
    let b = box10();
    let top = b.edges().into_iter().filter(|e| e.endpoints().is_ok_and(|(p, q)| p.z > 9.99 && q.z > 9.99 && (p.y - q.y).abs() < 1e-9)).collect::<Vec<_>>();
    assert_eq!(top.len(), 2, "the top's two edges along x");
    let s = chamfer(&b, &top, ChamferSpec::Equal(1.0), &[]).unwrap().shape;
    let bevels: Vec<Shape> = s.faces().into_iter().filter(|f| f.face_plane().ok().flatten().is_some_and(|p| p.unit_normal().z.abs() > 0.1 && p.unit_normal().z.abs() < 0.9)).collect();
    assert_eq!(bevels.len(), 2);
    let r = delete_faces(&s, &bevels).unwrap().shape;
    assert!(r.is_valid());
    assert_eq!(r.faces().len(), 6);
    assert!(close(r.volume().unwrap(), 1000.0, 1e-6), "{}", r.volume().unwrap());
}

/// A boss's side and cap, and a pocket's side and floor, deleted: each one's loop dropped from the top face, which goes on
/// across it, the block whole again (6 faces, 1000 mm³) and valid.
#[test]
fn a_boss_and_a_pocket_are_deleted_by_closing_their_loops() {
    let b = box10();
    let boss = make_cylinder(&Plane::new(DVec3::new(3.0, 3.0, 10.0), DVec3::Z, DVec3::X), 1.5, 3.0, 2.0 * PI).unwrap();
    let pocket = make_cylinder(&Plane::new(DVec3::new(7.0, 7.0, 6.0), DVec3::Z, DVec3::X), 1.5, 5.0, 2.0 * PI).unwrap();
    let s = cut(&fuse(&b, &boss).unwrap().shape, &pocket).unwrap().shape;
    let faces = s.faces();
    assert_eq!(faces.len(), 10);
    let at = |x: f64, y: f64| -> Vec<Shape> {
        faces.iter().filter(|f| f.bounding_box(true).unwrap().center().truncate().distance(glam::DVec2::new(x, y)) < 1e-6).cloned().collect()
    };
    let (boss_faces, pocket_faces) = (at(3.0, 3.0), at(7.0, 7.0));
    assert_eq!((boss_faces.len(), pocket_faces.len()), (2, 2));
    for (del, v) in [(&boss_faces, 1000.0 - PI * 2.25 * 4.0), (&pocket_faces, 1000.0 + PI * 2.25 * 3.0)] {
        let r = delete_faces(&s, del).unwrap().shape;
        assert!(r.is_valid());
        assert_eq!(r.faces().len(), 8);
        assert!(close(r.volume().unwrap(), v, 1e-6), "{}", r.volume().unwrap());
    }
    let all: Vec<Shape> = boss_faces.iter().chain(&pocket_faces).cloned().collect();
    let r = delete_faces(&s, &all).unwrap().shape;
    assert!(r.is_valid());
    assert_eq!(r.faces().len(), 6);
    assert!(close(r.volume().unwrap(), 1000.0, 1e-6), "{}", r.volume().unwrap());
}

/// A D-shaped tab on the block's top edge, flush with its side, and a D-shaped notch cut into it there, each deleted (side
/// and cap): the top and the side run on to their line again, one edge along it (c2-impeller-loft's Delete face 2), the
/// block whole: 6 faces, 12 edges, 1000 mm³.
#[test]
fn a_tab_and_a_notch_on_an_edge_are_deleted_by_running_the_two_faces_on() {
    let d = |z: f64, h: f64| {
        // (Its seam at y = -1, outside the block.)
        let c = make_cylinder(&Plane::new(DVec3::new(5.0, 3.0, z), DVec3::Z, DVec3::NEG_Y), 4.0, h, 2.0 * PI).unwrap();
        common(&c, &make_box(&Plane::new(DVec3::new(0.0, 0.0, z), DVec3::Z, DVec3::X), 10.0, 10.0, h).unwrap()).unwrap().shape
    };
    let tab = unify_same_domain(&fuse(&box10(), &d(10.0, 2.0)).unwrap().shape).unwrap().shape.solids()[0].clone();
    let notch = unify_same_domain(&cut(&box10(), &d(8.0, 3.0)).unwrap().shape).unwrap().shape.solids()[0].clone();
    // The D's side and cap (or floor): their boxes' centres half a unit from z = 11.5 (8.5), the block's 1.5 or more.
    for (s, z) in [(&tab, 11.5), (&notch, 8.5)] {
        let faces = s.faces();
        assert_eq!(faces.len(), 8);
        let del: Vec<Shape> = faces.iter().filter(|f| (f.bounding_box(true).unwrap().center().z - z).abs() < 0.51).cloned().collect();
        assert_eq!(del.len(), 2);
        let r = delete_faces(s, &del).unwrap().shape;
        assert!(r.is_valid());
        assert_eq!((r.faces().len(), r.edges().len()), (6, 12));
        assert!(close(r.volume().unwrap(), 1000.0, 1e-6), "{}", r.volume().unwrap());
    }
}

/// c2-impeller-loft's Delete face 1 (metres): a Ø20 tube's outer cylinder and end cap, standing out of the housing's
/// lofted wall. OCCT's defeaturing can't remove them (UnableToRemoveTheFeature) and gives the part back; the region
/// they enclose with the hole in the wall, cut away: live removes 23,474.97 mm³ (its part 95,009.49 -> 71,534.52;
/// this one starts 19.4 mm³ lower), 2 faces fewer.
#[test]
fn deleting_a_boss_through_a_curved_wall_cuts_its_region_away() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/defeature/impeller-delete-face-1.brep");
    let s = read_brep(&path).unwrap();
    let faces = s.faces();
    let before = s.volume().unwrap() * 1e9;
    let r = delete_faces(&s, &[faces[16].clone(), faces[18].clone()]).unwrap().shape;
    assert!(r.is_valid());
    assert_eq!(r.faces().len(), faces.len() - 2);
    let removed = before - r.volume().unwrap() * 1e9;
    assert!((removed - 23_474.97).abs() < 0.5, "{removed} mm³ removed");
}

/// c2-impeller-loft's Delete face 2 (two planes off a flange, OCCT's defeaturing): the part it's given stays as it was
/// (OCCT raised its tolerances in place: the same delete run again came out invalid).
#[test]
fn deleting_faces_leaves_its_input_as_it_was() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/defeature/impeller-delete-face-2.brep");
    let s = read_brep(&path).unwrap();
    let faces = s.faces();
    let before = s.to_brep_bytes().unwrap();
    let r = delete_faces(&s, &[faces[21].clone(), faces[27].clone()]).unwrap().shape;
    assert!(r.is_valid());
    assert!(s.to_brep_bytes().unwrap() == before, "the input changed");
}

/// c2-impeller-loft's Delete face 2, the flange's end (face 27, the plane x = 6 mm): put onto the housing's B-spline
/// below it, run on past its edges, and made one face with it, where the housing bulges 0.68 mm past the end at its
/// corners (their edges with the flange's underside become one). OCCT's defeature (2 s) gives the same part: 34 faces,
/// 96,645.252 mm³.
#[test]
fn a_flanges_end_is_deleted_onto_the_housing_below_it() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/defeature/impeller-delete-face-2.brep");
    let s = read_brep(&path).unwrap();
    let faces = s.faces();
    let r = delete_faces(&s, &[faces[27].clone()]).unwrap();
    assert!(r.shape.is_valid());
    assert_eq!(r.shape.faces().len(), faces.len() - 1);
    let v = r.shape.volume().unwrap() * 1e9;
    assert!((v - 96_645.252).abs() < 0.05, "{v} mm³");
    // The housing's face is one with the end's: its image the face on the housing's surface, the end's none.
    assert!(r.history.modified(0, ShapeType::Face, 27).is_empty());
    assert_eq!(r.history.modified(0, ShapeType::Face, 33).len(), 1);
    // With the groove floor (face 21), which OCCT can't remove: it is still in the part and its history says so (Delete
    // face then fails, never Ok with it left).
    let r = delete_faces(&s, &[faces[21].clone(), faces[27].clone()]).unwrap();
    assert_eq!(r.history.modified(0, ShapeType::Face, 21).len(), 1);
    assert_eq!(r.shape.faces().len(), faces.len() - 1);
}

/// cf-lighten's Lighten deletes its tools' rounds before rounding them again: a prism's rounds between plane sides,
/// convex or concave, go by running the sides on to their corner (the prism built again, as OCCT's Defeaturing).
#[test]
fn a_prisms_rounds_are_deleted_by_running_its_sides_on() {
    let plane = Plane::xy();
    let (r, k) = (5.0, 1.0 - PI / 4.0);
    let l = |a: (f64, f64), b: (f64, f64)| Segment2d::Line { a: DVec2::new(a.0, a.1), b: DVec2::new(b.0, b.1) };
    let arc = |c: (f64, f64), r: f64, a0: f64, a1: f64| Segment2d::Arc { center: DVec2::new(c.0, c.1), radius: r, start_angle: a0.to_radians(), end_angle: a1.to_radians() };
    let rounded = [
        l((-15.0, -10.0), (15.0, -10.0)),
        arc((15.0, -5.0), r, -90.0, 0.0),
        l((20.0, -5.0), (20.0, 5.0)),
        arc((15.0, 5.0), r, 0.0, 90.0),
        l((15.0, 10.0), (-15.0, 10.0)),
        arc((-15.0, 5.0), r, 90.0, 180.0),
        l((-20.0, 5.0), (-20.0, -5.0)),
        arc((-15.0, -5.0), r, 180.0, 270.0),
    ];
    let plate = extrude(&make_face_2d(&plane, &rounded, &[]).unwrap(), DVec3::new(0.0, 0.0, 10.0)).unwrap().shape;
    let rounds: Vec<Shape> = plate.faces().into_iter().filter(|f| matches!(f.face_surface().unwrap(), Surface::Cylinder { .. })).collect();
    assert_eq!(rounds.len(), 4);
    let d = delete_faces(&plate, &rounds[..2]).unwrap();
    assert!(d.shape.is_valid());
    assert_eq!(d.shape.faces().len(), 8);
    assert!(close(d.shape.volume().unwrap(), 10.0 * (800.0 - 2.0 * r * r * k), 1e-6), "{}", d.shape.volume().unwrap());
    // Every kept face has its image, on its own surface placed as it was (a plane read off it the same as off
    // OCCT's result: cf-surface-pattern's Plane 4); the deleted ones none.
    let out = d.shape.faces();
    for (i, f) in plate.faces().iter().enumerate() {
        let img = d.history.modified(0, ShapeType::Face, i as u32);
        let deleted = rounds[..2].iter().any(|g| g.is_same(f));
        assert_eq!(img.len(), usize::from(!deleted), "face {i}");
        let Some(&j) = img.first() else { continue };
        let (was, now) = (f.face_surface().unwrap(), out[j as usize].face_surface().unwrap());
        match (was, now) {
            (Surface::Plane(a), Surface::Plane(b)) => assert!(a.normal.dot(b.normal) > 1.0 - 1e-12 && a.x_dir.dot(b.x_dir) > 1.0 - 1e-12, "face {i}: {a:?} -> {b:?}"),
            (Surface::Cylinder { axis: a, x_dir: x, .. }, Surface::Cylinder { axis: b, x_dir: y, .. }) => assert!(a.dot(b) > 1.0 - 1e-12 && x.dot(y) > 1.0 - 1e-12, "face {i}"),
            (a, b) => panic!("face {i}: {a:?} -> {b:?}"),
        }
        if let (Ok(Some(a)), Ok(Some(b))) = (f.face_plane(), out[j as usize].face_plane()) {
            assert!(a.normal.dot(b.normal) > 1.0 - 1e-12, "face {i}: outward {:?} -> {:?}", a.normal, b.normal);
        }
    }
    // A concave round: an L's inner corner.
    let ri = 3.0;
    let c = std::f64::consts::FRAC_1_SQRT_2 * ri;
    let ell = [
        l((0.0, 0.0), (40.0, 0.0)),
        l((40.0, 0.0), (40.0, 10.0)),
        l((40.0, 10.0), (13.0, 10.0)),
        Segment2d::Arc3 { a: DVec2::new(13.0, 10.0), mid: DVec2::new(13.0 - c, 13.0 - c), b: DVec2::new(10.0, 13.0) },
        l((10.0, 13.0), (10.0, 30.0)),
        l((10.0, 30.0), (0.0, 30.0)),
        l((0.0, 30.0), (0.0, 0.0)),
    ];
    let solid = extrude(&make_face_2d(&plane, &ell, &[]).unwrap(), DVec3::new(0.0, 0.0, 10.0)).unwrap().shape;
    assert!(close(solid.volume().unwrap(), 10.0 * (600.0 + ri * ri * k), 1e-6));
    let round: Vec<Shape> = solid.faces().into_iter().filter(|f| matches!(f.face_surface().unwrap(), Surface::Cylinder { .. })).collect();
    let d = delete_faces(&solid, &round).unwrap();
    assert!(d.shape.is_valid());
    assert_eq!(d.shape.faces().len(), 8);
    assert!(close(d.shape.volume().unwrap(), 6000.0, 1e-6), "{}", d.shape.volume().unwrap());
    // A round between a line and an arc: a quarter disc's corner.
    let (big, rr) = (30.0_f64, 3.0);
    let cx = ((big - rr).powi(2) - rr * rr).sqrt();
    let at = rr.atan2(cx);
    let quarter = [
        l((0.0, 0.0), (cx, 0.0)),
        Segment2d::Arc { center: DVec2::new(cx, rr), radius: rr, start_angle: -PI / 2.0, end_angle: at },
        Segment2d::Arc { center: DVec2::ZERO, radius: big, start_angle: at, end_angle: PI / 2.0 },
        l((0.0, big), (0.0, 0.0)),
    ];
    let disc = extrude(&make_face_2d(&plane, &quarter, &[]).unwrap(), DVec3::new(0.0, 0.0, 10.0)).unwrap().shape;
    let small: Vec<Shape> = disc.faces().into_iter().filter(|f| matches!(f.face_surface().unwrap(), Surface::Cylinder { radius, .. } if radius < 5.0)).collect();
    assert_eq!(small.len(), 1);
    let d = delete_faces(&disc, &small).unwrap();
    assert!(d.shape.is_valid());
    assert_eq!(d.shape.faces().len(), 5);
    assert!(close(d.shape.volume().unwrap(), 10.0 * PI * big * big / 4.0, 1e-6), "{}", d.shape.volume().unwrap());
}

/// c2-gamma-imported's Move face 1 deletes a sheet-metal hat's bends before bending it again: holes through its flanges,
/// clear of the bends, stay as they are while its sides run on to their corners.
#[test]
fn a_prisms_rounds_are_deleted_past_holes_through_its_sides() {
    let r = 5.0;
    let l = |a: (f64, f64), b: (f64, f64)| Segment2d::Line { a: DVec2::new(a.0, a.1), b: DVec2::new(b.0, b.1) };
    let arc = |c: (f64, f64), a0: f64, a1: f64| Segment2d::Arc { center: DVec2::new(c.0, c.1), radius: r, start_angle: a0.to_radians(), end_angle: a1.to_radians() };
    let rounded = [
        l((-15.0, -10.0), (15.0, -10.0)),
        arc((15.0, -5.0), -90.0, 0.0),
        l((20.0, -5.0), (20.0, 5.0)),
        arc((15.0, 5.0), 0.0, 90.0),
        l((15.0, 10.0), (-15.0, 10.0)),
        arc((-15.0, 5.0), 90.0, 180.0),
        l((-20.0, 5.0), (-20.0, -5.0)),
        arc((-15.0, -5.0), 180.0, 270.0),
    ];
    let mut plate = extrude(&make_face_2d(&Plane::xy(), &rounded, &[]).unwrap(), DVec3::new(0.0, 0.0, 10.0)).unwrap().shape;
    for x in [-8.0, 0.0] {
        let hole = make_cylinder(&Plane::new(DVec3::new(x, -12.0, 5.0), DVec3::Y, DVec3::X), 2.0, 24.0, 2.0 * PI).unwrap();
        plate = cut(&plate, &hole).unwrap().shape;
    }
    let bends: Vec<Shape> = plate.faces().into_iter().filter(|f| matches!(f.face_surface().unwrap(), Surface::Cylinder { radius, .. } if radius > 4.0)).collect();
    assert_eq!(bends.len(), 4);
    let d = delete_faces(&plate, &bends).unwrap();
    assert!(d.shape.is_valid());
    assert_eq!(d.shape.faces().len(), plate.faces().len() - 4);
    let holes = d.shape.faces().into_iter().filter(|f| matches!(f.face_surface().unwrap(), Surface::Cylinder { radius, .. } if close(radius, 2.0, 1e-9))).count();
    assert_eq!(holes, plate.faces().len() - 10);
    let want = 10.0 * 800.0 - 2.0 * PI * 4.0 * 20.0;
    assert!(close(d.shape.volume().unwrap(), want, 1e-6), "{} vs {want}", d.shape.volume().unwrap());
}

#[test]
fn split_and_section() {
    let b = box10();
    let r = split_by_plane(&b, &Plane::new(DVec3::new(0.0, 0.0, 4.0), DVec3::Z, DVec3::X)).unwrap();
    let solids = r.shape.solids();
    assert_eq!(solids.len(), 2);
    let mut vols: Vec<f64> = solids.iter().map(|s| s.volume().unwrap()).collect();
    vols.sort_by(f64::total_cmp);
    assert!(close(vols[0], 400.0, 1e-6) && close(vols[1], 600.0, 1e-6));
    // Side faces are split into two pieces each.
    let side = b.faces().into_iter().position(|f| f.face_plane().unwrap().unwrap().normal.x < -0.5).unwrap() as u32;
    assert_eq!(r.history.modified(0, ShapeType::Face, side).len(), 2);
    // Split by another solid.
    let tool = make_box(&Plane::new(DVec3::new(5.0, -1.0, -1.0), DVec3::Z, DVec3::X), 10.0, 12.0, 12.0).unwrap();
    let r2 = split(std::slice::from_ref(&b), &[tool], &BooleanOptions::default()).unwrap();
    assert_eq!(r2.shape.solids().len(), 2);
    // Imprint a line onto the top face.
    let line = make_line(DVec3::new(0.0, 5.0, 10.0), DVec3::new(10.0, 5.0, 10.0)).unwrap();
    let im = imprint(&b, &[line]).unwrap();
    assert_eq!(im.shape.faces().len(), 7);
    // Plane section and caps.
    let sp = Plane::new(DVec3::new(0.0, 0.0, 5.0), DVec3::Z, DVec3::X);
    let wires = section_wires(&b, &sp).unwrap();
    assert_eq!(wires.len(), 1);
    assert!(close(wires[0].length().unwrap(), 40.0, 1e-6));
    let caps = section_caps(&b, &sp).unwrap();
    assert!(close(caps.area().unwrap(), 100.0, 1e-6));
    let holed = cut(&b, &make_cylinder(&Plane::new(DVec3::new(5.0, 5.0, -1.0), DVec3::Z, DVec3::X), 2.0, 12.0, 2.0 * PI).unwrap()).unwrap().shape;
    let caps2 = section_caps(&holed, &sp).unwrap();
    assert!(close(caps2.area().unwrap(), 100.0 - 4.0 * PI, 1e-6));
    // Intersection of two shapes.
    let s = section(&b, &make_plane_face(&sp, -1.0, 20.0, -1.0, 20.0).unwrap()).unwrap();
    assert_eq!(s.shape.edges().len(), 4);
}

#[test]
fn booleans_multi_and_unify() {
    let a = make_box(&Plane::xy(), 10.0, 10.0, 10.0).unwrap();
    let b = make_box(&Plane::new(DVec3::new(10.0, 0.0, 0.0), DVec3::Z, DVec3::X), 10.0, 10.0, 10.0).unwrap();
    let c = make_box(&Plane::new(DVec3::new(20.0, 0.0, 0.0), DVec3::Z, DVec3::X), 10.0, 10.0, 10.0).unwrap();
    let plain = boolean(BooleanOp::Fuse, std::slice::from_ref(&a), &[b.clone(), c.clone()], &BooleanOptions::default()).unwrap();
    assert!(close(plain.shape.volume().unwrap(), 3000.0, 1e-9));
    assert_eq!(plain.shape.faces().len(), 14);
    let u = boolean(BooleanOp::Fuse, std::slice::from_ref(&a), &[b, c], &BooleanOptions { unify: true, ..Default::default() }).unwrap();
    assert_eq!(u.shape.faces().len(), 6);
    // The top faces of all three boxes are merged into one output face.
    let top_a = a.faces().into_iter().position(|f| close(f.centroid().unwrap().z, 10.0, 1e-9)).unwrap() as u32;
    let ma = u.history.modified(0, ShapeType::Face, top_a);
    let mc = u.history.modified(2, ShapeType::Face, top_a);
    assert_eq!(ma.len(), 1);
    assert_eq!(ma, mc);
    // Coincident faces between boxes are deleted.
    let right_a = a.faces().into_iter().position(|f| close(f.centroid().unwrap().x, 10.0, 1e-9)).unwrap() as u32;
    assert!(u.history.is_deleted(0, ShapeType::Face, right_a));
    let fz = boolean(BooleanOp::Fuse, std::slice::from_ref(&a), &[a.translated(DVec3::new(5.0, 0.0, 0.0)).unwrap()], &BooleanOptions { fuzzy: 1e-5, glue: Glue::Off, ..Default::default() }).unwrap();
    assert!(close(fz.shape.volume().unwrap(), 1500.0, 1e-9));
}

#[test]
fn sew_fill_enclose() {
    let b = box10();
    let faces = b.faces();
    let r = sew(&faces, 1e-6, true).unwrap();
    assert_eq!(r.shape.shape_type(), ShapeType::Solid);
    assert!(close(r.shape.volume().unwrap(), 1000.0, 1e-6));
    assert!(sew(&faces[..5], 1e-6, true).is_err());
    // Fill the top boundary of a box with a planar patch.
    let top = face_at_z(&b, 10.0);
    let edges: Vec<FillEdge> = top.edges().into_iter().map(|e| FillEdge { edge: e, support: None, continuity: Continuity::Position }).collect();
    let f = fill_surface(&edges, &[]).unwrap();
    assert!(close(f.shape.area().unwrap(), 100.0, 1e-3));
    // Enclose: six planes around a region.
    let mut planes = Vec::new();
    for (o, n) in [(DVec3::ZERO, DVec3::Z), (DVec3::new(0.0, 0.0, 2.0), DVec3::Z), (DVec3::ZERO, DVec3::X), (DVec3::new(3.0, 0.0, 0.0), DVec3::X), (DVec3::ZERO, DVec3::Y), (DVec3::new(0.0, 4.0, 0.0), DVec3::Y)] {
        let p = Plane::from_normal(o, n);
        planes.push(make_plane_face(&p, -10.0, 10.0, -10.0, 10.0).unwrap());
    }
    let e = enclose(&planes).unwrap();
    let vols: Vec<f64> = e.shape.solids().iter().map(|s| s.volume().unwrap()).collect();
    assert!(vols.iter().any(|v| close(*v, 24.0, 1e-6)), "{vols:?}");
}

/// A sheet that bulges 0.1 mm wide through a wall, the bulge ending 3.6 µm below the bottom plane: the sheets meet that
/// plane twice, 12 µm apart. Enclosed in metres both places are one vertex, and the body is valid but a face of it takes
/// no mesh.
#[test]
fn sheets_crossing_in_a_small_loop_enclose_bodies_that_mesh() {
    let mm = |x: f64, y: f64, z: f64| DVec3::new(x, y, z) * 1e-3;
    let sheet = |nu: usize, nv: usize, poles: Vec<DVec3>| {
        let ends = |n: usize| [vec![0.0; n], vec![1.0; n]].concat();
        let (u_knots, v_knots, u_degree, v_degree) = (ends(nu), ends(nv), nu as u32 - 1, nv as u32 - 1);
        make_bspline_surface(&BSplineSurfaceData { poles, nu, nv, weights: None, u_knots, v_knots, u_degree, v_degree, u_periodic: false, v_periodic: false }, &[], false).unwrap()
    };
    // x = s (k² (z + d)(1 - z / 10) - y²) over y -4 to 4 and z -5 to 25, as a Bézier surface's poles.
    let (s, k, z0, dz) = (0.3, 0.1, -5.0, 30.0);
    let d = (0.006f64 / k).powi(2);
    let g = |z: f64| s * k * k * (z + d) * (1.0 - z / 10.0);
    let slope = |z: f64| s * k * k * (1.0 - (2.0 * z + d) / 10.0);
    let along = [g(z0), g(z0) + slope(z0) * dz / 3.0, g(z0 + dz) - slope(z0 + dz) * dz / 3.0, g(z0 + dz)];
    let bulge = [-1.0, 1.0, -1.0].iter().enumerate().flat_map(|(i, a)| (0..4).map(move |j| (i, a, j))).map(|(i, a, j)| mm(a * s * 16.0 + along[j], 4.0 * i as f64 - 4.0, z0 + dz * j as f64 / 3.0)).collect();
    let wall = [(-6.0, z0), (-6.0, z0 + dz), (6.0, z0), (6.0, z0 + dz)].iter().map(|&(y, z)| mm(0.0, y, z)).collect();
    let mut shapes = vec![sheet(3, 4, bulge), sheet(2, 2, wall)];
    for (o, n) in [(DVec3::ZERO, DVec3::Z), (mm(0.0, 0.0, 20.0), DVec3::Z), (mm(0.0, 3.0, 0.0), DVec3::Y), (mm(0.0, -3.0, 0.0), DVec3::Y)] {
        shapes.push(make_plane_face(&Plane::from_normal(o, n), -0.1, 0.1, -0.1, 0.1).unwrap());
    }
    let e = enclose(&shapes).unwrap();
    assert!(e.shape.is_valid());
    let mut volume = 0.0;
    for body in e.shape.solids() {
        let mesh = tessellate_closed(&body, 5e-6, 0.2).unwrap();
        let corner = |i: u32| DVec3::from(mesh.positions[i as usize].map(f64::from)) * 1e3;
        volume += mesh.indices.as_chunks::<3>().0.iter().map(|t| corner(t[0]).dot(corner(t[1]).cross(corner(t[2]))) / 6.0).sum::<f64>();
    }
    // 109.218 mm³ between the sheets; the mesh is within 5 µm of 120 mm² of them.
    assert!((volume - 109.218).abs() < 0.6, "{volume}");
}

#[test]
fn holes_and_rib() {
    let plate = make_box(&Plane::xy(), 50.0, 50.0, 10.0).unwrap();
    // Counterbored hole profile: (radius, depth)
    let prof = [DVec2::new(0.0, 0.0), DVec2::new(5.0, 0.0), DVec2::new(5.0, 3.0), DVec2::new(2.5, 3.0), DVec2::new(2.5, 10.0), DVec2::new(0.0, 10.0)];
    let tool = revolve_profile_tool(&prof, &Plane::xy()).unwrap();
    assert!(close(tool.volume().unwrap(), PI * (25.0 * 3.0 + 6.25 * 7.0), 1e-6));
    let frames: Vec<Plane> = [(10.0, 10.0), (40.0, 40.0)].iter().map(|&(x, y)| Plane::new(DVec3::new(x, y, 10.0), DVec3::Z, DVec3::X)).collect();
    let r = cut_holes(&plate, &prof, &frames).unwrap();
    assert!(close(r.shape.volume().unwrap(), 25000.0 - 2.0 * PI * (75.0 + 6.25 * 7.0), 1e-6));
    // Rib: an L-shaped base, rib along the inner corner diagonal.
    let base = fuse(&make_box(&Plane::xy(), 20.0, 2.0, 20.0).unwrap(), &make_box(&Plane::xy(), 20.0, 20.0, 2.0).unwrap()).unwrap().shape;
    let plane = Plane::new(DVec3::new(10.0, 0.0, 0.0), DVec3::X, DVec3::Y);
    let wire = make_polyline(&[DVec3::new(10.0, 2.0, 15.0), DVec3::new(10.0, 15.0, 2.0)], false).unwrap();
    let rr = rib(&base, &wire, &plane, 2.0).unwrap();
    assert_eq!(rr.shape.solids().len(), 1);
    // Rib region: triangle (2,2)-(2,15)-(15,2) between the profile and the
    // inner corner: area 84.5, times 2 thick.
    let added = rr.shape.volume().unwrap() - base.volume().unwrap();
    assert!((added - 169.0).abs() < 1e-6, "rib added {added}");
    // OCCT's LinearForm may fail on this input, but must not crash.
    let _ = rib_linear_form(&base, &wire, &plane, 2.0, true);
}

#[test]
fn hlr_box_iso() {
    let b = box10();
    let dir = DVec3::new(-1.0, -1.0, -1.0);
    for exact in [true, false] {
        let edges = project_hlr(&b, dir, DVec3::Z, exact).unwrap();
        let visible: Vec<_> = edges.iter().filter(|e| e.visibility == Visibility::Visible).collect();
        let hidden: Vec<_> = edges.iter().filter(|e| e.visibility == Visibility::Hidden).collect();
        assert_eq!(visible.len(), 9, "exact={exact}: {visible:#?}");
        assert_eq!(hidden.len(), 3, "exact={exact}");
        assert!(edges.iter().all(|e| e.class != EdgeClass::Smooth), "exact={exact}");
        if exact {
            assert!(edges.iter().all(|e| e.class == EdgeClass::Sharp));
        }
        let mut srcs: Vec<u32> = edges.iter().filter_map(|e| e.source_edge).collect();
        srcs.sort();
        srcs.dedup();
        assert_eq!(srcs.len(), 12, "exact={exact}");
    }
    // A cylinder has silhouette (outline) edges.
    let c = make_cylinder(&Plane::xy(), 5.0, 10.0, 2.0 * PI).unwrap();
    let e = project_hlr(&c, DVec3::new(0.0, -1.0, 0.0), DVec3::Z, true).unwrap();
    assert!(e.iter().any(|x| x.class == EdgeClass::Outline && x.source_edge.is_none()));
}

#[test]
fn helix_and_curves() {
    let h = make_helix(&Plane::xy(), 5.0, 2.0, 10.0, false, 0.0).unwrap();
    let len = h.length().unwrap();
    let expected = 5.0 * ((2.0 * PI * 5.0f64).powi(2) + 4.0).sqrt();
    assert!(close(len, expected, 1e-3), "{len} vs {expected}");
    let bb = h.bounding_box(true).unwrap();
    assert!(close(bb.max.z, 10.0, 1e-4));
    let tapered = make_helix(&Plane::xy(), 5.0, 2.0, 10.0, true, 0.1).unwrap();
    assert!(tapered.length().unwrap() > 0.0);
    let s = make_interpolated_spline(&[DVec3::ZERO, DVec3::new(1.0, 1.0, 0.0), DVec3::new(2.0, 0.0, 1.0)], &[], false).unwrap();
    assert!(matches!(s.edge_curve().unwrap(), Curve::BSpline { .. }));
    let bs = make_bspline(&[DVec3::ZERO, DVec3::X, DVec3::new(2.0, 1.0, 0.0)], None, &[0.0, 1.0], &[3, 3], 2, false).unwrap();
    assert!(bs.length().unwrap() > 2.0);
    let a = make_arc_3pts(DVec3::X, DVec3::Y, -DVec3::X).unwrap();
    assert!(close(a.length().unwrap(), PI, 1e-9));
    // 2D: ellipse, bspline, interpolated
    let e = make_edge_2d(&Plane::xy(), &Segment2d::Ellipse { center: DVec2::ZERO, major_radius: 2.0, minor_radius: 1.0, rotation: 0.3 }).unwrap();
    assert!(matches!(e.edge_curve().unwrap(), Curve::Ellipse { .. }));
    let w = make_wire_2d(&Plane::xy(), &[
        Segment2d::Line { a: DVec2::new(0.0, 0.0), b: DVec2::new(4.0, 0.0) },
        Segment2d::Arc { center: DVec2::new(4.0, 2.0), radius: 2.0, start_angle: -PI / 2.0, end_angle: PI / 2.0 },
        Segment2d::Line { a: DVec2::new(4.0, 4.0), b: DVec2::new(0.0, 4.0) },
        Segment2d::BSpline { poles: vec![DVec2::new(0.0, 4.0), DVec2::new(-1.0, 2.0), DVec2::new(0.0, 0.0)], weights: None, knots: vec![0.0, 1.0], mults: vec![3, 3], degree: 2, periodic: false },
    ]).unwrap();
    assert!(w.is_closed().unwrap());
    let f = make_face_from_wire(&w, true).unwrap();
    assert!(f.area().unwrap() > 16.0);
    let off = offset_wire_2d(&w, 0.5, JoinType::Arc, false).unwrap();
    assert!(off.length().unwrap() > w.length().unwrap());
    // Projection of a line onto a cylinder.
    let cyl = make_cylinder(&Plane::xy(), 5.0, 10.0, 2.0 * PI).unwrap();
    let line = make_line(DVec3::new(-2.0, -10.0, 5.0), DVec3::new(2.0, -10.0, 5.0)).unwrap();
    let pr = project_curves(&line, &cyl, Some(DVec3::Y)).unwrap();
    assert!(!pr.edges().is_empty());
}

#[test]
fn geometry_queries() {
    let c = make_cylinder(&Plane::xy(), 5.0, 10.0, 2.0 * PI).unwrap();
    let side = c.faces().into_iter().find(|f| matches!(f.face_surface().unwrap(), Surface::Cylinder { .. })).unwrap();
    if let Surface::Cylinder { radius, axis, .. } = side.face_surface().unwrap() {
        assert!(close(radius, 5.0, 1e-12));
        assert!((axis - DVec3::Z).length() < 1e-12);
    }
    let pr = side.project_point(DVec3::new(10.0, 0.0, 5.0)).unwrap();
    assert!(close(pr.distance, 5.0, 1e-9));
    let n = side.normal_at_point(DVec3::new(10.0, 0.0, 5.0)).unwrap();
    assert!((n - DVec3::X).length() < 1e-9);
    let n2 = side.normal_at_uv(pr.u, pr.v).unwrap();
    assert!((n2 - DVec3::X).length() < 1e-9);
    let uv = side.uv_bounds().unwrap();
    assert!(close(uv[1] - uv[0], 2.0 * PI, 1e-9));
    let circ = c.edges().into_iter().find(|e| matches!(e.edge_curve().unwrap(), Curve::Circle { .. })).unwrap();
    assert!(circ.is_closed().unwrap());
    let i = circ.edge_info().unwrap();
    let p = circ.point_at(i.first_param).unwrap();
    assert!(close(p.truncate().length(), 5.0, 1e-9));
    let t = circ.tangent_at(i.first_param).unwrap();
    assert!(close(t.length(), 1.0, 1e-9));
    assert_eq!(c.classify_point(DVec3::new(0.0, 0.0, 5.0), 1e-7).unwrap(), PointClass::Inside);
    assert_eq!(c.classify_point(DVec3::new(9.0, 0.0, 5.0), 1e-7).unwrap(), PointClass::Outside);
    let b = box10();
    let f0 = &b.faces();
    let a = angle_between(&f0[0], &f0[1]).unwrap();
    assert!(close(a, PI, 1e-9) || close(a, PI / 2.0, 1e-9) || a.abs() < 1e-9);
    let fixed = b.fixed(0.0).unwrap();
    assert!(fixed.is_valid());
}

#[test]
fn concurrent_tessellation_of_shared_shapes() {
    let b = box10();
    let c = make_cylinder(&Plane::new(DVec3::new(5.0, 5.0, 5.0), DVec3::Z, DVec3::X), 2.0, 10.0, 2.0 * PI).unwrap();
    let f = fuse(&b, &c).unwrap().shape;
    std::thread::scope(|s| {
        for i in 0..8 {
            let (b, f) = (b.clone(), f.clone());
            s.spawn(move || {
                let d = 0.5 / (i + 1) as f64;
                let t1 = tessellate(&b, d, 0.5, true).unwrap();
                let t2 = tessellate(&f, d, 0.5, true).unwrap();
                assert!(t1.triangle_count() > 0 && t2.triangle_count() > 0);
            });
        }
    });
}

#[test]
fn thicken_always_gives_positive_volume() {
    // Every combination of face orientation and thickness sides must give an
    // outward-oriented solid with volume area * (t1 + t2).
    let f = rect_face(&Plane::xy(), 4.0, 2.0);
    for face in [f.clone(), f.reversed().unwrap()] {
        for (t1, t2) in [(1.0, 0.0), (0.0, 1.0), (0.5, 0.25), (2.0, 1.0)] {
            let r = thicken(&face, t1, t2).unwrap();
            let v = r.shape.volume().unwrap();
            assert!(close(v, 8.0 * (t1 + t2), 1e-6), "t1={t1} t2={t2}: volume {v}");
            let vp = volume_properties(&r.shape).unwrap().mass;
            assert!(vp > 0.0, "inside-out solid for t1={t1} t2={t2}");
        }
    }
    // A curved sheet (half cylinder face).
    let c = make_cylinder(&Plane::xy(), 5.0, 10.0, PI).unwrap();
    let side = c.faces().into_iter().find(|x| matches!(x.face_surface().unwrap(), Surface::Cylinder { .. })).unwrap();
    for face in [side.clone(), side.reversed().unwrap()] {
        let r = thicken(&face, 1.0, 0.0).unwrap();
        assert!(r.shape.volume().unwrap() > 0.0);
    }
}

#[test]
fn project_curves_accepts_compounds() {
    let cyl = make_cylinder(&Plane::xy(), 5.0, 10.0, 2.0 * PI).unwrap();
    // A compound of two separate lines.
    let l1 = make_line(DVec3::new(-2.0, -10.0, 3.0), DVec3::new(2.0, -10.0, 3.0)).unwrap();
    let l2 = make_line(DVec3::new(-2.0, -10.0, 7.0), DVec3::new(2.0, -10.0, 7.0)).unwrap();
    let pr = project_curves(&Shape::compound(&[l1.clone(), l2.clone()]), &cyl, Some(DVec3::Y)).unwrap();
    assert!(pr.edges().len() >= 2, "{} edges", pr.edges().len());
    // A compound of faces as the curves (their boundaries are projected) and
    // a compound of faces as the target.
    let f = rect_face(&Plane::new(DVec3::new(0.0, -10.0, 5.0), -DVec3::Y, DVec3::X), 2.0, 2.0);
    let side = cyl.faces().into_iter().find(|x| matches!(x.face_surface().unwrap(), Surface::Cylinder { .. })).unwrap();
    let target = Shape::compound(std::slice::from_ref(&side));
    let pr = project_curves(&Shape::compound(&[f]), &target, Some(DVec3::Y)).unwrap();
    assert!(pr.edges().len() >= 4, "{} edges", pr.edges().len());
    // Normal projection of a compound.
    let pn = project_curves(&Shape::compound(&[l1, l2]), &target, None).unwrap();
    assert!(!pn.edges().is_empty());
}

#[test]
fn bspline_data_round_trip_and_edit() {
    let poles = [DVec3::ZERO, DVec3::new(1.0, 2.0, 0.0), DVec3::new(3.0, 2.0, 1.0), DVec3::new(4.0, 0.0, 0.0)];
    let e = make_bspline(&poles, None, &[0.0, 1.0], &[4, 4], 3, false).unwrap();
    let d = e.edge_bspline().unwrap();
    assert_eq!(d.degree, 3);
    assert_eq!(d.poles.len(), 4);
    assert!(d.weights.is_none());
    for (a, b) in d.poles.iter().zip(poles.iter()) {
        assert!((*a - *b).length() < 1e-12);
    }
    // Reversed edge: poles follow the edge direction.
    let r = e.reversed().unwrap().edge_bspline().unwrap();
    assert!((r.poles[0] - poles[3]).length() < 1e-12);
    // Edit a control point and a weight, rebuild.
    let mut d2 = d.clone();
    d2.poles[1] += DVec3::new(0.0, 0.0, 1.0);
    d2.weights = Some(vec![1.0, 2.0, 1.0, 1.0]);
    let e2 = make_bspline_edge(&d2).unwrap();
    let back = e2.edge_bspline().unwrap();
    assert!((back.poles[1] - d2.poles[1]).length() < 1e-12);
    assert!((back.weights.unwrap()[1] - 2.0).abs() < 1e-12);
    // Lines and arcs convert exactly (same endpoints, same length).
    let a = make_arc(DVec3::ZERO, DVec3::Z, DVec3::X, 2.0, 0.0, PI / 2.0).unwrap();
    let ad = a.edge_bspline().unwrap();
    assert!(ad.weights.is_some());
    let a2 = make_bspline_edge(&ad).unwrap();
    assert!(close(a2.length().unwrap(), PI, 1e-6), "{}", a2.length().unwrap());
    let l = make_line(DVec3::ZERO, DVec3::new(3.0, 4.0, 0.0)).unwrap();
    let ld = l.edge_bspline().unwrap();
    assert!((ld.poles[0]).length() < 1e-12 && (ld.poles.last().unwrap() - DVec3::new(3.0, 4.0, 0.0)).length() < 1e-12);
}

#[test]
fn interpolated_spline_keeps_tangent_magnitudes() {
    let pts = [DVec3::ZERO, DVec3::new(5.0, 0.0, 0.0), DVec3::new(10.0, 0.0, 0.0)];
    let d = DVec3::new(1.0, 1.0, 0.0).normalize();
    let max_y = |t: f64| {
        let e = make_interpolated_spline(&pts, &[d * t, DVec3::ZERO, DVec3::ZERO], false).unwrap();
        let i = e.edge_info().unwrap();
        (0..=100).map(|k| e.point_at(i.first_param + (i.last_param - i.first_param) * k as f64 / 100.0).unwrap().y).fold(f64::MIN, f64::max)
    };
    let small = max_y(1.0);
    let big = max_y(8.0);
    assert!(big > small * 2.0, "magnitude ignored: {small} vs {big}");
    // Start/end tangent form.
    let e = make_interpolated_spline(&pts, &[d * 8.0, DVec3::X], false).unwrap();
    let e1 = make_interpolated_spline(&pts, &[d, DVec3::X], false).unwrap();
    let span = |e: &Shape| {
        let i = e.edge_info().unwrap();
        (0..=100).map(|k| e.point_at(i.first_param + (i.last_param - i.first_param) * k as f64 / 100.0).unwrap().y.abs()).fold(0.0, f64::max)
    };
    assert!(span(&e) > span(&e1) * 2.0);
}

/// Sweep with the profile locked to faces ("Lock profile faces"): a 2 x 4 mm
/// rectangle swept a quarter turn round a Ø40 cylinder on its side face stays
/// radial, so it sweeps the Pappus volume of a revolve.
#[test]
fn sweep_locked_to_cylinder_face() {
    let mm = 1e-3;
    let cyl = make_cylinder(&Plane::from_normal(DVec3::ZERO, DVec3::Z), 20.0 * mm, 20.0 * mm, std::f64::consts::TAU).unwrap();
    let side: Vec<Shape> = cyl.faces().into_iter().filter(|f| matches!(f.face_surface(), Ok(Surface::Cylinder { .. }))).collect();
    let path = make_wire(&[make_arc(DVec3::new(0.0, 0.0, 10.0) * mm, DVec3::Z, DVec3::X, 20.0 * mm, 0.0, std::f64::consts::FRAC_PI_2).unwrap()]).unwrap();
    let p = |x: f64, z: f64| DVec3::new(x, 0.0, z) * mm;
    let pts = [p(19.0, 8.0), p(21.0, 8.0), p(21.0, 12.0), p(19.0, 12.0)];
    let edges: Vec<Shape> = (0..4).map(|i| make_line(pts[i], pts[(i + 1) % 4]).unwrap()).collect();
    let profile = make_face_from_wire(&make_wire(&edges).unwrap(), true).unwrap();
    let res = sweep_locked_to_faces(&[profile], &path, &Shape::compound(&side), &SweepOptions::default()).unwrap();
    assert!(res.shape.is_valid());
    let v = volume_properties(&res.shape).unwrap().mass / mm.powi(3);
    let want = 8.0 * std::f64::consts::FRAC_PI_2 * 20.0;
    assert!((v - want).abs() < 1e-3, "{v} vs {want}");
    // A path off the faces is refused.
    let off = make_wire(&[make_arc(DVec3::new(0.0, 0.0, 10.0) * mm, DVec3::Z, DVec3::X, 25.0 * mm, 0.0, 1.0).unwrap()]).unwrap();
    let face = make_face_from_wire(&make_wire(&edges).unwrap(), true).unwrap();
    assert!(sweep_locked_to_faces(&[face], &off, &Shape::compound(&side), &SweepOptions::default()).is_err());
}

/// A ruled B-spline surface between a spline and its translate is an
/// extrusion, as Parasolid reports such a surface (live IM2b: g50's F8,
/// EXTRUDED); between a spline and a scaled copy it stays a B-spline.
#[test]
fn ruled_translate_reports_as_extrusion() {
    let pts = |z: f64, k: f64| vec![DVec3::new(0.0, 0.0, z), DVec3::new(k * 0.01, k * 0.004, z), DVec3::new(k * 0.02, -k * 0.003, z), DVec3::new(k * 0.03, k * 0.002, z)];
    let a = make_interpolated_spline(&pts(0.0, 1.0), &[], false).unwrap();
    let b = make_interpolated_spline(&pts(0.01, 1.0), &[], false).unwrap();
    let ruled = loft(&[a.clone(), b], &LoftOptions { solid: false, ruled: true, ..Default::default() }).unwrap().shape;
    let f = ruled.sub_shape(ShapeType::Face, 0).unwrap();
    match f.face_surface().unwrap() {
        Surface::Extrusion { direction } => assert!(direction.normalize().dot(DVec3::Z).abs() > 1.0 - 1e-9, "{direction:?}"),
        s => panic!("expected an extrusion: {s:?}"),
    }
    let c = make_interpolated_spline(&pts(0.01, 1.5), &[], false).unwrap();
    let flared = loft(&[a, c], &LoftOptions { solid: false, ruled: true, ..Default::default() }).unwrap().shape;
    assert!(matches!(flared.sub_shape(ShapeType::Face, 0).unwrap().face_surface().unwrap(), Surface::BSpline { .. }));
}

/// A w × h rectangle centred on the origin, corners rounded r (lines and quarter arcs, counter-clockwise from the
/// bottom line), on `plane`.
fn rounded_rect(plane: &Plane, w: f64, h: f64, r: f64) -> Shape {
    let (x, y) = (w / 2.0, h / 2.0);
    let q = std::f64::consts::FRAC_PI_2;
    let segs = [
        Segment2d::Line { a: DVec2::new(-x + r, -y), b: DVec2::new(x - r, -y) },
        Segment2d::Arc { center: DVec2::new(x - r, -y + r), radius: r, start_angle: -q, end_angle: 0.0 },
        Segment2d::Line { a: DVec2::new(x, -y + r), b: DVec2::new(x, y - r) },
        Segment2d::Arc { center: DVec2::new(x - r, y - r), radius: r, start_angle: 0.0, end_angle: q },
        Segment2d::Line { a: DVec2::new(x - r, y), b: DVec2::new(-x + r, y) },
        Segment2d::Arc { center: DVec2::new(-x + r, y - r), radius: r, start_angle: q, end_angle: 2.0 * q },
        Segment2d::Line { a: DVec2::new(-x, y - r), b: DVec2::new(-x, -y + r) },
        Segment2d::Arc { center: DVec2::new(-x + r, -y + r), radius: r, start_angle: 2.0 * q, end_angle: 3.0 * q },
    ];
    make_wire_2d(plane, &segs).unwrap()
}

/// Live 1784: two sections with matching segments loft a face per segment ((a) rounded rectangles: 8 sides; (c) a D
/// and its half: 4, the tangent joints too); three or more sections ((b)) or sections of different topology ((d)
/// rounded rectangle to circle) one side face where the sections are smooth, the caps' edges split per segment; sides
/// lying in a plane are planes ((a)'s and (c)'s straight segments); (d)'s circle is split in equal arcs from the first
/// corner's direction (live 1788; its volume 0.2 % under live's, which lofts a cubic fit of each section: our section at
/// z 20 within 0.19 mm of live's, theirs a little fuller at the corners). Ours has a seam edge more (OCCT's closed faces
/// have one).
#[test]
fn loft_side_faces_as_live() {
    let xy = Plane::xy();
    let d = |s: f64, z: f64| {
        let p = |x: f64, y: f64| DVec2::new(20.0 + (x - 20.0) * s, 20.0 + (y - 20.0) * s);
        make_wire_2d(&xy.offset(z), &[
            Segment2d::Line { a: p(0.0, 0.0), b: p(40.0, 0.0) },
            Segment2d::Arc { center: p(40.0, 20.0), radius: 20.0 * s, start_angle: -PI / 2.0, end_angle: PI / 2.0 },
            Segment2d::Line { a: p(40.0, 40.0), b: p(0.0, 40.0) },
            Segment2d::Line { a: p(0.0, 40.0), b: p(0.0, 0.0) },
        ]).unwrap()
    };
    // (name, sections, faces, planes, edges, vertices, (live's volume, ours within this fraction of it))
    type Case = (&'static str, Vec<Shape>, usize, usize, usize, usize, (f64, f64));
    let cases: Vec<Case> = vec![
        ("a", vec![rounded_rect(&xy, 60.0, 40.0, 5.0), rounded_rect(&xy.offset(40.0), 40.0, 30.0, 5.0)], 10, 6, 24, 16, (69807.9004, 1e-5)),
        ("b", vec![rounded_rect(&xy, 60.0, 40.0, 5.0), rounded_rect(&xy.offset(40.0), 40.0, 30.0, 5.0), rounded_rect(&xy.offset(80.0), 60.0, 40.0, 5.0)], 3, 2, 17, 16, (128054.0491, 1e-5)),
        ("c", vec![d(1.0, 0.0), d(0.5, 30.0)], 6, 5, 12, 8, (38995.5716, 1e-5)),
        ("d", vec![rounded_rect(&xy, 60.0, 40.0, 5.0), make_wire_2d(&xy.offset(40.0), &[Segment2d::Circle { center: DVec2::ZERO, radius: 15.0 }]).unwrap()], 3, 2, 17, 16, (57601.5824, 2.5e-3)),
    ];
    for (name, secs, faces, planes, edges, vertices, live) in cases {
        let l = loft(&secs, &LoftOptions { solid: true, ..Default::default() }).unwrap().shape;
        assert!(l.is_valid(), "{name}");
        assert_eq!((l.count(ShapeType::Face), l.count(ShapeType::Edge), l.count(ShapeType::Vertex)), (faces, edges, vertices), "{name}");
        let flat = l.faces().iter().filter(|f| matches!(f.face_surface(), Ok(Surface::Plane(_)))).count();
        assert_eq!(flat, planes, "{name}: planes");
        let (v, within) = live;
        assert!((l.volume().unwrap() - v).abs() < within * v, "{name}: {} mm³, live {v}", l.volume().unwrap());
    }
}

/// c2-hunting-knife's Revolve 1 (live 10/27/19): a sphere cutting round a loft's one side face, a B-surface closed but
/// not periodic (closed where its first section starts): the cut's ring (OCCT's two halves, between the loft's seam and
/// the sphere's) keeps one vertex, where it crosses the loft's closure; none where it crosses the sphere's seam.
#[test]
fn a_ring_round_a_lofts_closure_keeps_a_vertex_there() {
    let xy = Plane::xy();
    let secs = [rounded_rect(&xy, 60.0, 40.0, 5.0), rounded_rect(&xy.offset(40.0), 40.0, 30.0, 5.0), rounded_rect(&xy.offset(80.0), 60.0, 40.0, 5.0)];
    let l = loft(&secs, &LoftOptions { solid: true, ..Default::default() }).unwrap().shape;
    let r = cut(&l, &make_sphere(&xy.offset(120.0), 60.0, 2.0 * PI).unwrap()).unwrap().shape;
    assert!(r.is_valid());
    let t = r.shown_topology().unwrap();
    assert_eq!((t.face_count(), t.edge_count(), t.vertex_count()), (3, 9, 9), "the bottom section's 8 edges and vertices, the ring and its vertex");
    let ring: Vec<DVec3> = r.vertices().iter().zip(&t.vertices).filter(|(_, s)| **s).filter_map(|(v, _)| v.vertex_point().ok()).filter(|p| p.z > 1.0).collect();
    assert!(ring.len() == 1 && ring[0].y.abs() > 10.0, "on the loft's seam, not the sphere's (in y = 0): {ring:?}");
    // A ring split round the side below it (c2-hunting-knife's Split 4, live 14/31/19) cuts the seam between that
    // vertex and the profile's: the vertex stays, the split's ring has none.
    let rings = section_plane(&r, &xy.offset(20.0)).unwrap().edges();
    let s = imprint_kept(&r, &rings).unwrap().shape;
    let t = s.shown_topology().unwrap();
    let shown: Vec<DVec3> = s.vertices().iter().zip(&t.vertices).filter(|(_, v)| **v).filter_map(|(v, _)| v.vertex_point().ok()).filter(|p| p.z > 1.0).collect();
    assert_eq!((t.face_count(), t.edge_count(), t.vertex_count(), rings.len()), (4, 10, 9, 1), "the split ring one edge, no vertex: {shown:?}");
    assert!(shown.len() == 1 && shown[0].z > 60.0 && shown[0].y.abs() > 10.0, "the cut's ring keeps its vertex: {shown:?}");
}

/// (d) of live 1784 / 1788: our section at z 20 against live's (1388.7098 mm², perimeter 138.9262).
#[test]
#[ignore = "T2: probe"]
fn loft_rect_to_circle_section_probe() {
    let xy = Plane::xy();
    let l = loft(&[rounded_rect(&xy, 60.0, 40.0, 5.0), make_wire_2d(&xy.offset(40.0), &[Segment2d::Circle { center: DVec2::ZERO, radius: 15.0 }]).unwrap()], &LoftOptions { solid: true, ..Default::default() }).unwrap().shape;
    for z in [10.0, 20.0, 30.0] {
        let cap = section_caps(&l, &xy.offset(z)).unwrap();
        let area = surface_properties(&cap).unwrap().mass;
        let len: f64 = cap.edges().iter().map(|e| linear_properties(e).map(|p| p.mass).unwrap_or(0.0)).sum();
        println!("z {z}: area {area:.4}, perimeter {len:.4}");
    }
    println!("volume {:.4} (live 57601.5824); faces {:?}", l.volume().unwrap(), l.faces().iter().map(|f| format!("{:?}", f.face_surface().ok()).chars().take(12).collect::<String>()).collect::<Vec<_>>());
}

/// EXTRUDE-SURFACE-CURVES (cf-curve-pattern-normal's Extrude 2, live 1/4/4): a curve extruded up to a cylinder lying
/// under it is one sheet ending on the cylinder; where the cylinder's seam crosses that end the edge stays whole, as
/// Parasolid's cylinders have no seam.
#[test]
fn a_curve_up_to_a_cylinder_ends_in_one_edge_across_its_seam() {
    // Axis along y, its seam (u = 0) on top.
    let cyl = make_cylinder(&Plane::new(DVec3::new(0.0, -0.05, 0.0), DVec3::Y, DVec3::Z), 0.02, 0.1, std::f64::consts::TAU).unwrap();
    let arc = make_interpolated_spline(&[DVec3::new(-0.015, -0.01, 0.04), DVec3::new(0.0, 0.005, 0.04), DVec3::new(0.015, 0.01, 0.04)], &[], false).unwrap();
    let r = extrude_up_to(&arc, DVec3::NEG_Z, &cyl, 0.0).unwrap().shape;
    assert!(r.is_valid());
    assert_eq!((r.count(ShapeType::Face), r.count(ShapeType::Edge), r.count(ShapeType::Vertex)), (1, 4, 4));
    let low = r.bounding_box(false).unwrap().min.z;
    assert!(low > 0.0099 && low < 0.02, "{low}");
}

/// A boss plate's round sewn with one corner rebuilt, not valid before it is healed: healing it leaves it, and so the
/// bodies that share its faces, as it was (OCCT moved its edges' curves on their faces in place).
#[test]
fn healing_leaves_the_shape_it_is_given_as_it_was() {
    let s = Shape::from_brep_bytes(include_bytes!("data/fix/boss-plate-sewn-corner.brep")).unwrap();
    let was = s.to_brep_bytes().unwrap();
    assert!(!s.is_valid());
    let healed = s.fixed(1.39e-7).unwrap();
    assert!(healed.is_valid() && (healed.volume().unwrap() - s.volume().unwrap()).abs() < 1e-15);
    assert!(s.to_brep_bytes().unwrap() == was, "the shape itself was changed");
}

/// cf-lighten's Lighten offsets its pocket tool's sides (a prism: two caps, planes and cylinders along y, its corners
/// rounded 0.01 mm) by 2.54 mm: the 0.79 mm strip between two of its rounds keeps its ends on the caps (live: 0.8 mm
/// edges), where OCCT's offset put both of the strip's corners at one point of its tangent faces' offsets.
#[test]
fn offset_prism_sides_keep_a_short_face_between_tangent_rounds() {
    let s = Shape::from_brep_bytes(include_bytes!("data/offset/lighten-tool.brep")).unwrap();
    let all = s.faces();
    let sides: Vec<Shape> = [0, 2, 4, 5, 6, 7, 8, 9].iter().map(|&i| all[i].clone()).collect();
    let r = offset_faces(&s, &sides, 0.00254).unwrap();
    assert!(r.shape.is_valid());
    let counts = |x: &Shape| (x.faces().len(), x.edges().len(), x.vertices().len());
    assert_eq!(counts(&r.shape), counts(&s));
    let strip: Vec<f64> = r.shape.edges().iter().map(|e| e.edge_info().unwrap().length * 1e3).filter(|l| (l - 0.7907).abs() < 1e-3).collect();
    assert_eq!(strip.len(), 2, "the strip's ends on the two caps");
    // Every face Modified to its offset: the rounds 0.01 -> 2.55 mm about the same axes.
    for (i, f) in all.iter().enumerate() {
        let out = r.history.modified(0, ShapeType::Face, i as u32);
        assert_eq!(out.len(), 1, "face {i}");
        if let (Surface::Cylinder { radius: a, .. }, Surface::Cylinder { radius: b, .. }) = (f.face_surface().unwrap(), r.shape.faces()[out[0] as usize].face_surface().unwrap()) {
            assert!(((b - a).abs() - 0.00254).abs() < 1e-9, "{a} -> {b}");
        }
    }
}

/// A plane square to a surface of revolution's axis meets it in a circle (live c2-valve-config's Extrude 3: its two
/// 0.039 mm CIRCLE edges where OCCT's section is a B-spline): the cut's edge on z = 1 is a circle of the profile's
/// radius there, about the axis.
#[test]
fn a_plane_square_to_a_revolved_spline_cuts_it_in_a_circle() {
    let w = make_wire_2d(&Plane::xz(), &[
        Segment2d::Line { a: DVec2::new(1.0, 0.0), b: DVec2::new(2.0, 0.0) },
        Segment2d::BSpline { poles: vec![DVec2::new(2.0, 0.0), DVec2::new(3.0, 1.0), DVec2::new(2.0, 2.0)], weights: None, knots: vec![0.0, 1.0], mults: vec![3, 3], degree: 2, periodic: false },
        Segment2d::Line { a: DVec2::new(2.0, 2.0), b: DVec2::new(1.0, 2.0) },
        Segment2d::Line { a: DVec2::new(1.0, 2.0), b: DVec2::new(1.0, 0.0) },
    ])
    .unwrap();
    let ring = revolve(&make_face_from_wire(&w, true).unwrap(), DVec3::ZERO, DVec3::Z, 2.0 * PI).unwrap().shape;
    let corner = make_box_corners(DVec3::new(0.0, 0.0, 1.0), DVec3::new(4.0, 4.0, 3.0)).unwrap();
    let cut = boolean(BooleanOp::Cut, &[ring], &[corner], &BooleanOptions::default()).unwrap().shape;
    assert!(cut.is_valid());
    // (The profile's x at z 1: the quadratic's middle, 2.5.)
    let rim = cut.edges().into_iter().filter_map(|e| e.edge_info().ok()).find(|i| (i.start.z - 1.0).abs() < 1e-9 && (i.end.z - 1.0).abs() < 1e-9 && i.start.length() > 2.0);
    match rim.map(|i| i.curve) {
        Some(Curve::Circle { center, radius, .. }) => assert!((center - DVec3::Z).length() < 1e-9 && close(radius, 2.5, 1e-7), "{center} {radius}"),
        other => panic!("the cut's edge on z = 1: {other:?}"),
    }
}

/// Live 2319: surface lofts of two wire profiles 50 apart along guides (Continuity None, trim guides on). Live pairs the
/// curves by arc length (an arc profile between straight guides: 2130.807 mm², ours from the arc's own parameter was
/// 2129.305), and a face lying on a plane or cylinder is one (two straight guides: a plane; two arc guides: an exact
/// cylinder, R 36.25).
#[test]
fn a_guided_surface_loft_as_live() {
    let v = |x: f64, y: f64, z: f64| DVec3::new(x, y, z);
    let line = |a: DVec3, b: DVec3| make_wire(&[make_line(a, b).unwrap()]).unwrap();
    let arc = |a: DVec3, m: DVec3, b: DVec3| make_wire(&[make_arc_3pts(a, m, b).unwrap()]).unwrap();
    let (la, lb) = (line(v(0., 0., 0.), v(40., 0., 0.)), line(v(0., 0., 50.), v(40., 0., 50.)));
    let (g0, g1) = (line(v(0., 0., 0.), v(0., 0., 50.)), line(v(40., 0., 0.), v(40., 0., 50.)));
    let (c0, c1) = (arc(v(0., 0., 0.), v(0., -10., 25.), v(0., 0., 50.)), arc(v(40., 0., 0.), v(40., -10., 25.), v(40., 0., 50.)));
    let aa = arc(v(0., 0., 0.), v(20., 10., 0.), v(40., 0., 0.));
    let b7 = line(v(5., 0., 50.), v(35., 0., 50.));
    let (t0, t1) = (arc(v(0., 0., 0.), v(0., -10., 25.), v(5., 0., 50.)), arc(v(40., 0., 0.), v(40., -10., 25.), v(35., 0., 50.)));
    let sp = make_wire(&[make_bspline(&[v(0., 0., 0.), v(20.0 / 3.0, 5., 0.), v(20., 15., 0.), v(40.0 - 20.0 / 3.0, 5., 0.), v(40., 0., 0.)], None, &[0.0, 0.5, 1.0], &[4, 1, 4], 3, false).unwrap()]).unwrap();
    let (g0s, g1s) = (g0.clone(), g1.clone());
    let cases = [
        ("one straight guide", &la, &lb, vec![g0.clone()], 2000.0, "plane"),
        ("two straight guides", &la, &lb, vec![g0.clone(), g1.clone()], 2000.0, "plane"),
        ("an arc profile", &aa, &lb, vec![g0, g1], 2130.807, ""),
        ("one arc guide", &la, &lb, vec![c0.clone()], 2118.1613, ""),
        ("two arc guides", &la, &lb, vec![c0, c1], 2206.937, "cylinder"),
        ("profiles of different length", &la, &b7, vec![t0, t1], 2113.639, ""),
        // Live 2380 (14): a spline profile (live's poles) between straight guides, paired by its own parameter.
        ("a spline profile", &sp, &lb, vec![g0s, g1s], 2113.2909, ""),
    ];
    for (case, a, b, g, live, kind) in cases {
        let r = loft_guided_open(&[(*a).clone(), (*b).clone()], &g, true, false).unwrap();
        let faces = r.faces();
        assert_eq!(faces.len(), 1, "{case}");
        let area = faces[0].area().unwrap();
        assert!(close(area, live, 2e-5), "{case}: {area} vs live {live}");
        let surface = faces[0].face_surface().unwrap();
        let kind_ok = match kind {
            "plane" => matches!(surface, Surface::Plane(_)),
            "cylinder" => matches!(surface, Surface::Cylinder { radius, .. } if (radius - 36.25).abs() < 1e-6),
            _ => true,
        };
        assert!(kind_ok, "{case}: {surface:?}");
        assert!(faces[0].is_valid(), "{case}");
    }
}

/// Probe: an offset-faces dump (NOSHAPE_DUMP_OPS's offsetfaces-N.brep / .txt, the path in NOSHAPE_PROBE_OFFSET without
/// its extension): the faces' surfaces and OCCT's offset of them, timed.
#[test]
#[ignore = "T2: probe"]
fn offset_faces_dump_probe() {
    let Ok(base) = std::env::var("NOSHAPE_PROBE_OFFSET") else { return };
    let s = read_brep(std::path::Path::new(&format!("{base}.brep"))).unwrap();
    let txt = std::fs::read_to_string(format!("{base}.txt")).unwrap();
    let faces = s.faces();
    let picked: Vec<Shape> = txt.lines().filter_map(|l| l.strip_prefix("face ")).filter_map(|i| i.trim().parse::<usize>().ok()).map(|i| faces[i].clone()).collect();
    let d: f64 = txt.lines().find_map(|l| l.strip_prefix("offset ")).and_then(|v| v.trim().parse().ok()).unwrap();
    let mut kinds = std::collections::BTreeMap::new();
    for f in &faces {
        *kinds.entry(format!("{:?}", f.face_surface().map(|s| format!("{s:?}").split([' ', '{', '(']).next().unwrap_or("").to_string()))).or_insert(0) += 1;
    }
    println!("{} faces {kinds:?}, solids {}, valid {}", faces.len(), s.count(ShapeType::Solid), s.is_valid());
    for (i, f) in faces.iter().enumerate() {
        if !f.is_valid() {
            println!("   invalid face {i}: {:?} area {:.3e}", f.face_surface().map(|s| format!("{s:?}").chars().take(90).collect::<String>()), f.area().unwrap_or(0.0));
        }
    }
    let bad_edges = s.edges().iter().filter(|e| !e.is_valid()).count();
    println!("   invalid edges {bad_edges} of {}", s.edges().len());
    for f in &picked {
        println!("moved: {:?} area {:.6e}", f.face_surface().map(|s| format!("{s:?}").chars().take(160).collect::<String>()), f.area().unwrap_or(0.0));
        for e in f.edges() {
            let Ok(i) = e.edge_info() else { continue };
            if let Ok(b) = e.edge_bspline() {
                let tan = |u: f64| e.tangent_at(u).map(|t| t.normalize()).unwrap_or_default();
                let joins: Vec<String> = b.knots.iter().zip(&b.mults).filter(|(_, m)| **m as i32 >= b.degree as i32).map(|(k, m)| format!("{k:.4}x{m} {:.2e}", (tan(*k - 1e-9) - tan(*k + 1e-9)).length())).collect();
                println!("   edge {:?}: degree {} poles {} knots {} C0 joins {:?}", i.curve, b.degree, b.poles.len(), b.knots.len(), joins);
            }
        }
    }
    for dist in [d, -d] {
        let t = std::time::Instant::now();
        let r = offset_faces(&s, &picked, dist);
        println!("offset {dist}: {:?} in {:?}", r.as_ref().map(|r| (r.shape.is_valid(), r.shape.count(ShapeType::Solid), r.shape.faces().len())).map_err(|e| e.to_string()), t.elapsed());
    }
}

/// Probe: each B-rep in NOSHAPE_PROBE_BREPS (a NOSHAPE_DUMP_OPS directory): its binary size and how long writing and
/// reading it back takes (a persistent regeneration cache's cost per body).
#[test]
#[ignore = "T2: probe"]
fn brep_bytes_cost_probe() {
    let Ok(dir) = std::env::var("NOSHAPE_PROBE_BREPS") else { return };
    let mut paths: Vec<_> = std::fs::read_dir(&dir).unwrap().filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "brep")).collect();
    paths.sort();
    for p in paths {
        let Ok(s) = read_brep(&p) else { continue };
        let t = std::time::Instant::now();
        let bytes = s.to_bin_bytes(false).unwrap();
        let w = t.elapsed();
        let t = std::time::Instant::now();
        let back = Shape::from_bin_bytes(&bytes).unwrap();
        let r = t.elapsed();
        println!("{} faces {} valid {} binary {} KB write {:?} read {:?} (faces back {})", p.file_name().unwrap().to_string_lossy(), s.faces().len(), s.is_valid(), bytes.len() / 1024, w, r, back.faces().len());
    }
}

/// Probe: a dumped tool's invalid faces (NOSHAPE_PROBE_TOOL, a .brep): each face's wires, their edges' kinds and
/// whether the wire or the face crosses itself.
#[test]
#[ignore = "T2: probe"]
fn invalid_face_probe() {
    let Ok(path) = std::env::var("NOSHAPE_PROBE_TOOL") else { return };
    let s = read_brep(std::path::Path::new(&path)).unwrap();
    println!("valid {} faces {}", s.is_valid(), s.faces().len());
    for (i, f) in s.faces().iter().enumerate() {
        if f.is_valid() {
            continue;
        }
        println!("face {i}: area {:.3} mm2, self-intersects {}", f.area().unwrap_or(0.0) * 1e6, f.self_intersects());
        let ws = f.wires();
        if ws.len() == 2 {
            let d = distance(&ws[0], &ws[1]).unwrap();
            println!("  wires {:.6} mm apart at {:?} / {:?}", d.distance * 1e3, d.point_a * 1e3, d.point_b * 1e3);
            // Each wire's edges, pairwise distances to the other wire's, the closest few.
            let mut pairs: Vec<(f64, usize, usize)> = Vec::new();
            for (a, ea) in ws[0].edges().iter().enumerate() {
                for (b, eb) in ws[1].edges().iter().enumerate() {
                    if let Ok(x) = distance(ea, eb) {
                        pairs.push((x.distance * 1e3, a, b));
                    }
                }
            }
            pairs.sort_by(|x, y| x.0.total_cmp(&y.0));
            println!("  closest edge pairs (mm, outer, inner): {:?}", &pairs[..pairs.len().min(5)]);
            let pl = f.face_plane().unwrap().unwrap();
            // The sketch loop (the inner wire) offset again by the wall's thickness, as the thin extrude does.
            for t in [d_wall(&ws[0], &ws[1]), -d_wall(&ws[0], &ws[1])] {
                let Ok(o) = offset_wire_2d(&ws[1], t, JoinType::Intersection, false) else { continue };
                let kinds: Vec<String> = o.edges().iter().filter_map(|e| e.edge_info().ok()).map(|i| format!("{:?}", i.curve).split([' ', '{']).next().unwrap_or("").to_string()).collect();
                println!("  offset {:.3} mm: {:?} -> face {:?}", t * 1e3, kinds, make_face(&pl, &o, &[]).map(|g| (g.is_valid(), g.area().unwrap_or(0.0) * 1e6)).map_err(|e| e.to_string()));
            }
            for (name, o, h) in [("as is", ws[0].clone(), ws[1].clone()), ("hole reversed", ws[0].clone(), ws[1].reversed().unwrap()), ("outer alone", ws[0].clone(), Shape::compound(&[])), ("inner alone", ws[1].clone(), Shape::compound(&[]))] {
                let holes: Vec<Shape> = if h.faces().is_empty() && h.edges().is_empty() { vec![] } else { vec![h] };
                match make_face(&pl, &o, &holes) {
                    Ok(g) => println!("  rebuilt {name}: valid {}, area {:.3} mm2", g.is_valid(), g.area().unwrap_or(0.0) * 1e6),
                    Err(e) => println!("  rebuilt {name}: {e}"),
                }
            }
        }
        for (k, w) in f.wires().iter().enumerate() {
            let kinds: Vec<String> = w.edges().iter().filter_map(|e| e.edge_info().ok()).map(|i| format!("{:?}", i.curve).split([' ', '{']).next().unwrap_or("").to_string()).collect();
            println!("  wire {k}: valid {}, closed {:?}, self-intersects {}, {} edges {:?}", w.is_valid(), w.is_closed(), w.self_intersects(), kinds.len(), kinds);
            for e in w.edges() {
                if !e.is_valid() {
                    println!("    invalid edge {:?}", e.edge_info().map(|i| (i.curve, i.start, i.end)));
                }
            }
        }
    }
}

fn d_wall(a: &Shape, b: &Shape) -> f64 {
    distance(a, b).map(|d| d.distance).unwrap_or(0.0)
}

/// A planar loop with B-spline corners offset in its plane (a thin feature's wall) gives offset curves; on B-splines
/// within 1e-9 of them (hat8's thin "Riser legs": its caps were invalid on the offset curves) the same face comes out
/// valid, its area unchanged.
#[test]
fn offset_curves_become_bsplines_on_them() {
    let corner = |a: (f64, f64), m: (f64, f64), b: (f64, f64)| Segment2d::BSpline {
        poles: vec![DVec2::new(a.0, a.1), DVec2::new(m.0, m.1), DVec2::new(b.0, b.1)],
        weights: None,
        knots: vec![0.0, 1.0],
        mults: vec![3, 3],
        degree: 2,
        periodic: false,
    };
    let l = |a: (f64, f64), b: (f64, f64)| Segment2d::Line { a: DVec2::new(a.0, a.1), b: DVec2::new(b.0, b.1) };
    let loop_ = [
        l((4.0, 0.0), (36.0, 0.0)),
        corner((36.0, 0.0), (40.0, 0.0), (40.0, 4.0)),
        l((40.0, 4.0), (40.0, 16.0)),
        corner((40.0, 16.0), (40.0, 20.0), (36.0, 20.0)),
        l((36.0, 20.0), (4.0, 20.0)),
        corner((4.0, 20.0), (0.0, 20.0), (0.0, 16.0)),
        l((0.0, 16.0), (0.0, 4.0)),
        corner((0.0, 4.0), (0.0, 0.0), (4.0, 0.0)),
    ];
    let plane = Plane::xy();
    let w = make_wire_2d(&plane, &loop_).unwrap();
    let kinds = |s: &Shape| s.edges().iter().filter_map(|e| e.edge_info().ok()).filter(|i| matches!(i.curve, Curve::Offset)).count();
    for d in [1.0, -1.0] {
        let o = offset_wire_2d(&w, d, JoinType::Intersection, false).unwrap();
        assert!(kinds(&o) > 0, "the offset has offset curves");
        let b = offset_curves_as_bsplines(&o).unwrap();
        assert_eq!(kinds(&b), 0);
        assert_eq!(b.edges().len(), o.edges().len());
        let (fo, fb) = (make_face(&plane, &o, &[]).unwrap(), make_face(&plane, &b, &[]).unwrap());
        assert!(fb.is_valid());
        let (ao, ab) = (fo.area().unwrap(), fb.area().unwrap());
        assert!((ao - ab).abs() < 1e-9 * ao, "{ao} vs {ab}");
    }
}

/// Probe: a delete-face dump (NOSHAPE_DUMP_OPS's defeature-N.brep / .txt, NOSHAPE_PROBE_DEFEATURE without the
/// extension): the body's and the deleted faces' surface kinds, their neighbours, and the delete timed.
#[test]
#[ignore = "T2: probe"]
fn defeature_dump_probe() {
    let Ok(base) = std::env::var("NOSHAPE_PROBE_DEFEATURE") else { return };
    let s = read_brep(std::path::Path::new(&format!("{base}.brep"))).unwrap();
    let txt = std::fs::read_to_string(format!("{base}.txt")).unwrap();
    let faces = s.faces();
    let picked: Vec<usize> = txt.lines().filter_map(|l| l.strip_prefix("face ")).filter_map(|i| i.trim().parse().ok()).collect();
    let kind = |f: &Shape| f.face_surface().map(|s| format!("{s:?}").split([' ', '{', '(']).next().unwrap_or("").to_string()).unwrap_or_default();
    let mut all = std::collections::BTreeMap::new();
    for f in &faces {
        *all.entry(kind(f)).or_insert(0) += 1;
    }
    let mut del = std::collections::BTreeMap::new();
    for &i in &picked {
        *del.entry(kind(&faces[i])).or_insert(0) += 1;
    }
    println!("{} faces {all:?}, solids {}, valid {}; deleting {} {del:?}", faces.len(), s.count(ShapeType::Solid), s.is_valid(), picked.len());
    let ef = s.edge_faces().unwrap();
    let mut neighbours = std::collections::BTreeMap::new();
    for fs in &ef {
        if fs.len() == 2 {
            for (a, b) in [(fs[0] as usize, fs[1] as usize), (fs[1] as usize, fs[0] as usize)] {
                if picked.contains(&a) && !picked.contains(&b) {
                    *neighbours.entry(kind(&faces[b])).or_insert(0) += 1;
                }
            }
        }
    }
    println!("kept neighbours of deleted faces (by edge): {neighbours:?}");
    if std::env::var_os("NOSHAPE_PROBE_DETAIL").is_some() {
        let edges = s.edges();
        println!("volume {:.4} mm³, {} edges", s.volume().unwrap_or(0.0) * 1e9, edges.len());
        let also: Vec<usize> = std::env::var("NOSHAPE_PROBE_ALSO").unwrap_or_default().split(',').filter_map(|i| i.trim().parse().ok()).collect();
        for &i in picked.iter().chain(&also) {
            println!("deleted face {i}: {} area {:.4} mm²", kind(&faces[i]), faces[i].area().unwrap_or(0.0) * 1e6);
            for (e, fs) in ef.iter().enumerate() {
                if fs.len() == 2 && fs.contains(&(i as u32)) {
                    let o = if fs[0] as usize == i { fs[1] } else { fs[0] } as usize;
                    let c = edges[e].edge_curve().map(|c| format!("{c:?}").chars().take(12).collect::<String>()).unwrap_or_default();
                    println!("  edge {e} {c} {:.3} mm to face {o} {} area {:.2} mm²", edges[e].length().unwrap_or(0.0) * 1e3, kind(&faces[o]), faces[o].area().unwrap_or(0.0) * 1e6);
                }
            }
        }
    }
    let shapes: Vec<Shape> = picked.iter().map(|&i| faces[i].clone()).collect();
    for _ in 0..2 {
        let t = std::time::Instant::now();
        let r = delete_faces(&s, &shapes);
        let took = t.elapsed();
        println!("delete: {:?} in {took:?}", r.as_ref().map(|r| (r.shape.is_valid(), r.shape.faces().len(), r.shape.edges().len(), r.shape.volume().unwrap_or(0.0))).map_err(|e| e.to_string()));
    }
}

/// Probe: a unify dump (NOSHAPE_DUMP_OPS's unify-N.brep, NOSHAPE_PROBE_UNIFY): unify timed, then the result's faces
/// left apart on one cylinder: their shared edges and what else meets there.
#[test]
#[ignore = "T2: probe"]
fn unify_apart_probe() {
    let Ok(path) = std::env::var("NOSHAPE_PROBE_UNIFY") else { return };
    let s = read_brep(std::path::Path::new(&path)).unwrap();
    let t = std::time::Instant::now();
    let r = unify_same_domain(&s).unwrap();
    println!("{} faces -> {} in {:?}", s.faces().len(), r.shape.faces().len(), t.elapsed());
    let faces = r.shape.faces();
    let cyl = |i: usize| match faces[i].face_surface() {
        Ok(Surface::Cylinder { origin, axis, radius, .. }) => Some((origin, axis, radius)),
        _ => None,
    };
    let ef = r.shape.edge_faces().unwrap();
    let edges = r.shape.edges();
    for (ei, fs) in ef.iter().enumerate() {
        if fs.len() != 2 || fs[0] == fs[1] {
            continue;
        }
        let (a, b) = (fs[0] as usize, fs[1] as usize);
        let cone = |i: usize| match faces[i].face_surface() {
            Ok(Surface::Cone { apex, axis, half_angle, .. }) => Some((apex, axis, half_angle)),
            _ => None,
        };
        let same = match (cyl(a), cyl(b), cone(a), cone(b)) {
            (Some((oa, da, ra)), Some((ob, db, rb)), ..) => (ra - rb).abs() < 1e-9 * ra.max(1.0) && da.cross(db).length() < 1e-9 && (ob - oa).cross(da).length() < 1e-9 * ra.max(1.0),
            (_, _, Some((pa, da, ha)), Some((pb, db, hb))) => (ha - hb).abs() < 1e-12 && pa.distance(pb) < 1e-9 && da.cross(db).length() < 1e-9,
            _ => false,
        };
        if !same {
            continue;
        }
        let info = edges[ei].edge_info().unwrap();
        let span = |i: usize| faces[i].uv_bounds().map(|b| b[1] - b[0]).unwrap_or(0.0);
        println!("   u spans {:.4} / {:.4} (2π {:.4})", span(a), span(b), 2.0 * PI);
        println!("apart: faces {a} ({:.3e} m2, {} edges) / {b} ({:.3e} m2, {} edges), edge {ei} {:?} length {:.4e} closed {} from {:?} to {:?}", faces[a].area().unwrap(), faces[a].edges().len(), faces[b].area().unwrap(), faces[b].edges().len(), info.curve, info.length, info.closed, info.start, info.end);
    }
}

/// Probe: a shape's shown faces before and after OCCT's binary round trip (the result store's), NOSHAPE_PROBE_SHAPE a
/// .brep (unified first).
#[test]
#[ignore = "T2: probe"]
fn binary_round_trip_shown_faces_probe() {
    let Ok(path) = std::env::var("NOSHAPE_PROBE_SHAPE") else { return };
    let s = unify_same_domain(&read_brep(std::path::Path::new(&path)).unwrap()).unwrap().shape;
    let back = s.to_bin_bytes(false).and_then(|b| Shape::from_bin_bytes(&b));
    let text = s.to_brep_bytes().and_then(|b| Shape::from_brep_bytes(&b));
    println!("binary {:?} text {:?}", back.as_ref().err(), text.as_ref().err());
    let (back, text) = (back.unwrap_or_else(|_| s.clone()), text.unwrap_or_else(|_| s.clone()));
    for (name, x) in [("in memory", &s), ("binary", &back), ("text", &text)] {
        let t = x.shown_topology().unwrap();
        println!("{name}: {} faces, shown {}", x.faces().len(), t.face_count());
    }
}

/// Probe: an imported STEP part's cylinders (NOSHAPE_PROBE_STEP, NOSHAPE_PROBE_PART a name prefix): each with its
/// axis, radius, area, (u, v) bounds and neighbours, to see why two pieces of one stay apart.
#[test]
#[ignore = "T2: probe"]
fn step_part_cylinders_probe() {
    let (Ok(path), Ok(part)) = (std::env::var("NOSHAPE_PROBE_STEP"), std::env::var("NOSHAPE_PROBE_PART")) else { return };
    let parts = noshape_kernel::read_step(std::path::Path::new(&path), noshape_kernel::LengthUnit::Millimeter).unwrap();
    let Some(p) = parts.iter().find(|p| p.name.as_deref().is_some_and(|n| n.starts_with(&part))) else { return };
    let faces = p.shape.faces();
    println!("{}: {} faces", p.name.as_deref().unwrap_or(""), faces.len());
    let t = noshape_kernel::tessellate(&p.shape, 1e-5, 0.01, false).unwrap();
    let pt = |k: usize| glam::DVec3::from(t.positions[t.indices[k] as usize].map(f64::from));
    let mesh: f64 = (0..t.indices.len() / 3).map(|k| pt(3 * k).dot(pt(3 * k + 1).cross(pt(3 * k + 2))) / 6.0).sum();
    println!("volume {:.6} mesh {mesh:.6}", p.shape.volume().unwrap());
    for f in &faces {
        if !matches!(f.face_surface(), Ok(noshape_kernel::Surface::Torus { .. } | noshape_kernel::Surface::Cone { .. })) {
            continue;
        }
        let t = noshape_kernel::tessellate(f, 1e-5, 0.01, false).unwrap();
        let tri = |k: usize| glam::DVec3::from(t.positions[t.indices[k] as usize].map(f64::from));
        let mesh: f64 = (0..t.indices.len() / 3).map(|k| (tri(3 * k + 1) - tri(3 * k)).cross(tri(3 * k + 2) - tri(3 * k)).length() / 2.0).sum();
        println!("{:?}: area {:.6} mesh {mesh:.6}", f.face_surface().map(|s| format!("{s:?}").chars().take(30).collect::<String>()), f.area().unwrap());
    }
    for (i, f) in faces.iter().enumerate() {
        let Ok(noshape_kernel::Surface::Cylinder { origin, axis, radius, .. }) = f.face_surface() else { continue };
        let area = f.area().unwrap();
        if area < 5.0 {
            continue;
        }
        let near: Vec<String> = p.shape.adjacent_faces(i).unwrap().iter().map(|&j| format!("{j}:{:?}", faces[j].face_surface().map(|s| format!("{s:?}").chars().take(60).collect::<String>()))).collect();
        println!("face {i}: r {radius:.6} origin {origin:.6} axis {axis:.6} area {area:.6} uv {:?}\n  near {near:?}", f.uv_bounds());
    }
}

/// Probe: a shape's faces on surfaces of linear extrusion (NOSHAPE_PROBE_SHAPE, a .brep): direction, (u, v) bounds and
/// the corners' points, to see whether two of them lie on one surface.
#[test]
#[ignore = "T2: probe"]
fn extrusion_faces_probe() {
    let Ok(path) = std::env::var("NOSHAPE_PROBE_SHAPE") else { return };
    let s = read_brep(std::path::Path::new(&path)).unwrap();
    for (i, f) in s.faces().iter().enumerate() {
        let Ok(Surface::Extrusion { direction }) = f.face_surface() else { continue };
        let b = f.uv_bounds().unwrap();
        let corners: Vec<DVec3> = [(b[0], b[2]), (b[1], b[2]), (b[0], b[3]), (b[1], b[3])].iter().map(|&(u, v)| f.point_at_uv(u, v).unwrap()).collect();
        println!("face {i}: dir {direction:.6} uv {b:.6?} area {:.4}\n  corners {corners:.4?}\n  normal mid {:.4}", f.area().unwrap(), f.normal_at_uv((b[0] + b[1]) / 2.0, (b[2] + b[3]) / 2.0).unwrap());
    }
}

/// Probe: a shape's faces by surface type and size (NOSHAPE_PROBE_SHAPE, a .brep).
#[test]
#[ignore = "T2: probe"]
fn shape_faces_probe() {
    let Ok(path) = std::env::var("NOSHAPE_PROBE_SHAPE") else { return };
    let s = read_brep(std::path::Path::new(&path)).unwrap();
    println!("{} faces, {} edges, solids {}", s.faces().len(), s.edges().len(), s.count(ShapeType::Solid));
    for (i, f) in s.faces().iter().enumerate() {
        let b = f.bounding_box(false).unwrap();
        println!("face {i}: {} area {:.3} mm² box {:.2?} {:.2?}", format!("{:?}", f.face_surface().unwrap()).chars().take(60).collect::<String>(), f.area().unwrap() * 1e6, b.min * 1e3, b.max * 1e3);
    }
}

/// Probe: a flat sheet cut by a box that only touches a stretch of one of its edges from outside, and by one that
/// cuts a notch: the sheet's edges after (a sheet metal definition sheet's cut, c2-sm-louver's Extrude 3).
#[test]
#[ignore = "T2: probe"]
fn sheet_cut_touching_edge_probe() {
    let sheet = make_plane_face(&Plane::xy(), 0.0, 0.1, 0.0, 0.05).unwrap();
    for (what, tool) in [
        ("touching", make_box_corners(DVec3::new(0.02, 0.05, -0.01), DVec3::new(0.03, 0.06, 0.01)).unwrap()),
        ("notch", make_box_corners(DVec3::new(0.02, 0.045, -0.01), DVec3::new(0.03, 0.06, 0.01)).unwrap()),
        ("touching and notch", fuse(&make_box_corners(DVec3::new(0.02, 0.05, -0.01), DVec3::new(0.03, 0.06, 0.01)).unwrap(), &make_box_corners(DVec3::new(0.06, 0.045, -0.01), DVec3::new(0.07, 0.06, 0.01)).unwrap()).unwrap().shape),
    ] {
        let r = cut(&sheet, &tool).unwrap().shape;
        let flat = |x0: f64, y0: f64, x1: f64, y1: f64| make_plane_face(&Plane::xy(), x0, x1, y0, y1).unwrap();
        let sheet_tool = match what {
            "touching" => flat(0.02, 0.05, 0.03, 0.06),
            "notch" => flat(0.02, 0.045, 0.03, 0.06),
            _ => Shape::compound(&[flat(0.02, 0.05, 0.03, 0.06), flat(0.06, 0.045, 0.07, 0.06)]),
        };
        let rs = cut(&sheet, &sheet_tool).unwrap().shape;
        let us = unify_same_domain(&rs).unwrap().shape;
        println!("  by a sheet: faces {} edges {} area {:.6}; unified: faces {} edges {}", rs.faces().len(), rs.edges().len(), rs.area().unwrap() * 1e4, us.faces().len(), us.edges().len());
        let u = unify_same_domain(&r).unwrap().shape;
        println!("{what}: faces {} edges {} area {:.6}; unified: edges {}", r.faces().len(), r.edges().len(), r.area().unwrap() * 1e4, u.edges().len());
    }
}

/// Probe: unify dumps (NOSHAPE_PROBE_DIR) holding a sheet in the plane x = NOSHAPE_PROBE_X mm: its edges along y =
/// NOSHAPE_PROBE_Y mm with each end's edge count, before and after the unify (c2-sm-louver's Extrude 3).
#[test]
#[ignore = "T2: probe"]
fn sheet_edges_along_a_line_probe() {
    let (Ok(dir), Ok(x), Ok(y)) = (std::env::var("NOSHAPE_PROBE_DIR"), std::env::var("NOSHAPE_PROBE_X"), std::env::var("NOSHAPE_PROBE_Y")) else { return };
    let (x, y): (f64, f64) = (x.parse::<f64>().unwrap() * 1e-3, y.parse::<f64>().unwrap() * 1e-3);
    let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "brep")).collect();
    files.sort();
    for p in files {
        let Ok(s) = read_brep(&p) else { continue };
        let on_plane = s.faces().iter().any(|f| f.bounding_box(false).is_ok_and(|b| (b.min.x - x).abs() < 1e-6 && (b.max.x - x).abs() < 1e-6));
        if !on_plane || s.count(ShapeType::Solid) > 0 {
            continue;
        }
        let show = |what: &str, s: &Shape| {
            let ve = s.ancestor_map(ShapeType::Vertex, ShapeType::Edge).unwrap().to_vecs();
            let verts = s.vertices();
            let valence = |pt: DVec3| verts.iter().position(|v| v.vertex_point().is_ok_and(|q| (q - pt).length() < 1e-9)).map_or(0, |i| ve[i].len());
            println!("{} {what}: {} faces {} edges", p.display(), s.faces().len(), s.edges().len());
            for e in s.edges() {
                let Ok(i) = e.edge_info() else { continue };
                if (i.start.y - y).abs() < 1e-6 && (i.end.y - y).abs() < 1e-6 {
                    let c = format!("start ({:.9}, {:.9}) end ({:.9}, {:.9}) mm", i.start.x * 1e3, i.start.y * 1e3, i.end.x * 1e3, i.end.y * 1e3);
                    println!("  z {:.3} -> {:.3} ({} / {} edges at the ends) {c}", i.start.z * 1e3, i.end.z * 1e3, valence(i.start), valence(i.end));
                }
            }
        };
        show("as dumped", &s);
        show("unified", &unify_same_domain(&s).unwrap().shape);
        show("unified whole", &unify_same_domain_whole(&s).unwrap().shape);
        show("edges unified", &unify_edges(&s).unwrap().shape);
    }
}

/// Probe: from unify dumps (NOSHAPE_PROBE_DIR) with NOSHAPE_PROBE_FACES faces, the faces with a vertex within 0.2 mm of
/// the box NOSHAPE_PROBE_BOX (x0,y0,z0,x1,y1,z1 mm) written as a compound to NOSHAPE_PROBE_OUT, with their shown counts.
#[test]
#[ignore = "T2: probe"]
fn faces_near_a_box_probe() {
    let (Ok(dir), Ok(n), Ok(bx), Ok(out)) = (std::env::var("NOSHAPE_PROBE_DIR"), std::env::var("NOSHAPE_PROBE_FACES"), std::env::var("NOSHAPE_PROBE_BOX"), std::env::var("NOSHAPE_PROBE_OUT")) else { return };
    let n: usize = n.parse().unwrap();
    let b: Vec<f64> = bx.split(',').map(|x| x.parse::<f64>().unwrap() * 1e-3).collect();
    let inside = |p: DVec3| p.x > b[0] && p.x < b[3] && p.y > b[1] && p.y < b[4] && p.z > b[2] && p.z < b[5];
    for e in std::fs::read_dir(&dir).unwrap().filter_map(|e| e.ok()) {
        let Ok(s) = read_brep(&e.path()) else { continue };
        if s.faces().len() < n || s.faces().len() > n + 40 {
            continue;
        }
        let Ok(s) = unify_same_domain(&s).map(|r| r.shape) else { continue };
        if s.faces().len() != n {
            continue;
        }
        let picked: Vec<Shape> = s.faces().into_iter().filter(|f| f.vertices().iter().any(|v| v.vertex_point().is_ok_and(inside))).collect();
        let c = Shape::compound(&picked);
        let t = c.shown_topology().unwrap();
        println!("{}: {} faces picked, edges {} shown {} vertices shown {}", e.path().display(), picked.len(), c.edges().len(), t.edge_count(), t.vertices.iter().filter(|v| **v).count());
        std::fs::write(&out, c.to_brep_bytes().unwrap()).unwrap();
    }
}

/// Probe: two solids from STEP files (NOSHAPE_PROBE_A, NOSHAPE_PROBE_B): validity and volume of each, then their common and
/// their fuse (solids, faces, volume).
#[test]
#[ignore = "T2: probe"]
fn two_step_solids_boolean_probe() {
    let (Ok(a), Ok(b)) = (std::env::var("NOSHAPE_PROBE_A"), std::env::var("NOSHAPE_PROBE_B")) else { return };
    let read = |p: &str| noshape_kernel::read_step(std::path::Path::new(p), noshape_kernel::LengthUnit::Meter).unwrap().remove(0).shape;
    let (a, b) = (read(&a), read(&b));
    for (n, s) in [("a", &a), ("b", &b)] {
        println!("{n}: valid {} faces {} volume {:.6} mm³", s.is_valid(), s.faces().len(), s.volume().unwrap() * 1e9);
    }
    // Radii about the x axis through NOSHAPE_PROBE_AXIS (y, z mm) of each of b's faces' points.
    if let Ok(ax) = std::env::var("NOSHAPE_PROBE_AXIS") {
        let c: Vec<f64> = ax.split(',').map(|x| x.parse::<f64>().unwrap() * 1e-3).collect();
        for (i, f) in b.faces().iter().enumerate() {
            let [u0, u1, v0, v1] = f.uv_bounds().unwrap();
            let r: Vec<f64> = (0..=40).flat_map(|i| (0..=40).map(move |j| (u0 + (u1 - u0) * i as f64 / 40.0, v0 + (v1 - v0) * j as f64 / 40.0))).filter_map(|(u, v)| f.point_at_uv(u, v).ok()).map(|p| (p.y - c[0]).hypot(p.z - c[1]) * 1e3).collect();
            println!("b face {i}: {} points, radius {:.6} .. {:.6} mm", r.len(), r.iter().cloned().fold(f64::MAX, f64::min), r.iter().cloned().fold(0.0, f64::max));
        }
    }
    for rust in [None, Some(false)] {
        set_rust_boolean(rust);
        match common(&a, &b) {
            Ok(r) => println!("common ({:?}, path {}, decline {}): solids {} volume {:.6} mm³", rust, last_boolean_path(), last_rust_decline(), r.shape.count(ShapeType::Solid), r.shape.volume().unwrap_or(0.0) * 1e9),
            Err(e) => println!("common ({rust:?}): {e}"),
        }
    }
    set_rust_boolean(None);
    match common(&a, &b) {
        Ok(r) => println!("common: solids {} faces {} volume {:.6} mm³", r.shape.count(ShapeType::Solid), r.shape.faces().len(), r.shape.volume().unwrap_or(0.0) * 1e9),
        Err(e) => println!("common: {e}"),
    }
    match fuse(&a, &b) {
        Ok(r) => println!("fuse: solids {} faces {} volume {:.6} mm³ valid {}", r.shape.count(ShapeType::Solid), r.shape.faces().len(), r.shape.volume().unwrap_or(0.0) * 1e9, r.shape.is_valid()),
        Err(e) => println!("fuse: {e}"),
    }    // Their faces: surface kind, exact area (mm²), centroid (mm), to match up (NOSHAPE_PROBE_FACES).
    if std::env::var_os("NOSHAPE_PROBE_FACES").is_some() {
        for (n, sh) in [("a", &a), ("b", &b)] {
            let mut rows: Vec<String> = sh.faces().iter().map(|f| format!("{n} face {:<12} area {:>12.6} at {:.3?}", format!("{:?}", f.face_surface().map(|s| std::mem::discriminant(&s))).chars().skip(16).take(12).collect::<String>(), f.area().unwrap_or(0.0) * 1e6, f.centroid().unwrap_or_default() * 1e3)).collect();
            rows.sort();
            rows.iter().for_each(|r| println!("{r}"));
        }
    }
    // Their largest B-spline faces (NOSHAPE_PROBE_BSPLINE): degrees, poles, knots; a's surface sampled on a grid and
    // projected onto b's face (distances, mm).
    if std::env::var_os("NOSHAPE_PROBE_BSPLINE").is_some() {
        let big = |sh: &Shape| sh.faces().into_iter().filter(|f| matches!(f.face_surface(), Ok(Surface::BSpline { .. }))).max_by(|x, y| x.area().unwrap_or(0.0).total_cmp(&y.area().unwrap_or(0.0)));
        if let (Some(fa), Some(fb)) = (big(&a), big(&b)) {
            for (n, f) in [("a", &fa), ("b", &fb)] {
                if let Ok(d) = f.face_bspline() {
                    println!("{n} bspline: degrees {} x {}, poles {} x {}, rational {}, u knots {:?}, v knots {:?}", d.u_degree, d.v_degree, d.nu, d.nv, d.weights.is_some(), d.u_knots, d.v_knots.iter().map(|k| (k * 1e5).round() / 1e5).collect::<Vec<_>>());
                }
            }
            if let (Ok(da), Ok(db)) = (fa.face_bspline(), fb.face_bspline())
                && da.poles.len() == db.poles.len()
            {
                let worst = da.poles.iter().zip(&db.poles).map(|(p, q)| (*p - *q).length()).fold(0.0, f64::max);
                println!("same layout: largest pole difference {:.6} mm", worst * 1e3);
            }
            let [u0, u1, v0, v1] = fa.uv_bounds().unwrap();
            let mut ds = Vec::new();
            for i in 0..=8 {
                for j in 0..=8 {
                    let (u, v) = (u0 + (u1 - u0) * i as f64 / 8.0, v0 + (v1 - v0) * j as f64 / 8.0);
                    let Ok(p) = fa.point_at_uv(u, v) else { continue };
                    let Ok(q) = fb.project_point(p) else { continue };
                    ds.push(q.distance * 1e3);
                }
            }
            ds.sort_by(f64::total_cmp);
            println!("a's grid to b: {} points, distance min {:.6} median {:.6} max {:.6} mm", ds.len(), ds.first().unwrap_or(&0.0), ds.get(ds.len() / 2).unwrap_or(&0.0), ds.last().unwrap_or(&0.0));
        }
    }
    // Each one less the other: where they differ (their pieces' volumes and boxes, mm).
    for (n, x, y) in [("a - b", &a, &b), ("b - a", &b, &a)] {
        match cut(x, y) {
            Ok(r) => {
                println!("{n}: volume {:.6} mm³", r.shape.volume().unwrap_or(0.0) * 1e9);
                for s in r.shape.solids().iter().take(12) {
                    let bb = s.bounding_box(false).unwrap();
                    println!("  piece {:.6} mm³ box {:.3?} {:.3?}", s.volume().unwrap_or(0.0) * 1e9, bb.min * 1e3, bb.max * 1e3);
                }
            }
            Err(e) => println!("{n}: {e}"),
        }
    }
}

/// Live (behaviours S4): a shell keeps concave edges sharp. A 60 × 40 × 20 block with a 40 × 20 × 12 pocket whose floor
/// edges are filleted R2, shelled 1 and 2 mm with its bottom removed: the walls are the block's less (the block t in,
/// open below, less the pocket grown by t with its floor edges R 2 + t), 29 faces (SHELL-SLOW: ~1.4 s in slabs, with
/// rounded corners at the pocket's vertical edges, 41 faces).
#[test]
fn a_pocketed_block_shells_with_sharp_concave_corners_as_live() {
    let b = make_box_corners(DVec3::ZERO, DVec3::new(60.0, 40.0, 20.0)).unwrap();
    let pocket = make_box_corners(DVec3::new(10.0, 10.0, 8.0), DVec3::new(50.0, 30.0, 21.0)).unwrap();
    let s = cut(&b, &pocket).unwrap().shape;
    let floor = |s: &Shape, z: f64| -> Vec<Shape> { s.edges().into_iter().filter(|e| e.endpoints().is_ok_and(|(p, q)| (p.z - z).abs() < 1e-9 && (q.z - z).abs() < 1e-9)).collect() };
    let s = fillet(&s, &floor(&s, 8.0), 2.0).unwrap().shape;
    let bottom: Vec<Shape> = s.faces().into_iter().filter(|f| f.centroid().unwrap().z.abs() < 1e-9).collect();
    for t in [1.0, 2.0] {
        let r = shell_solid(&s, &bottom, t, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
        let inner = make_box_corners(DVec3::new(t, t, -1.0), DVec3::new(60.0 - t, 40.0 - t, 20.0 - t)).unwrap();
        let g = make_box_corners(DVec3::new(10.0 - t, 10.0 - t, 8.0 - t), DVec3::new(50.0 + t, 30.0 + t, 30.0)).unwrap();
        let g = fillet(&g, &floor(&g, 8.0 - t), 2.0 + t).unwrap().shape;
        let want = cut(&s, &cut(&inner, &g).unwrap().shape).unwrap().shape;
        let (v, w) = (r.volume().unwrap(), want.volume().unwrap());
        assert!(r.is_valid(), "t {t}");
        assert_eq!(r.faces().len(), 29, "t {t}");
        assert!((v - w).abs() < 1e-9 * w, "t {t}: {v} vs {w} mm³");
    }
}

/// A wavy parting line across a block's side, from one end face to the other, drafted 20° both ways (live:
/// c2-parting-line-draft-parting-line's Draft 1, TOP 8 / 18, 367268.53 mm³ in [366635.71, 367901.36]): each side's
/// ruled sheet runs on past the curve's ends and cuts its wedge; the Split's line on the other side stays.
#[test]
fn a_wavy_parting_line_across_a_block_drafts_both_sides_as_live() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/draft/wave-parting-line.brep");
    let s = read_brep(&path).unwrap();
    let faces = s.faces();
    let r = draft_parting_curve(&s, &[faces[0].clone(), faces[1].clone()], &[s.edges()[2].clone()], DVec3::Z, &[20f64.to_radians(); 2]).unwrap().shape;
    assert!(r.is_valid());
    assert_eq!((r.faces().len(), r.edges().len()), (8, 18));
    let v = r.volume().unwrap() * 1e9;
    assert!((366635.71..=367901.36).contains(&v), "volume {v} mm³");
}


/// A loft along a closed path round four profiles closes into a ring, its sections as live's (c2-loft-guide-curves-
/// wave-washer, live2 q-wave-washer-sections-1119): each one every profile carried along the path, mixed by a natural
/// cubic spline through them, the first again at the end. Rectangles alternately 0 and 2.286 mm up round a circle, 5
/// sections: the one at 60 degrees stands 176/189 of the way up (a blend of its two neighbours: 2/3).
#[test]
fn a_loft_round_a_closed_path_mixes_its_sections_from_every_profile() {
    let (inner, outer, h, up) = (13.97, 25.4, 1.524, 2.286);
    let r = 0.5 * (inner + outer);
    let rect = |deg: f64, z0: f64| {
        let d = DVec3::new(deg.to_radians().cos(), deg.to_radians().sin(), 0.0);
        let p = [d * inner + DVec3::Z * z0, d * outer + DVec3::Z * z0, d * outer + DVec3::Z * (z0 + h), d * inner + DVec3::Z * (z0 + h)];
        make_wire(&(0..4).map(|i| make_line(p[i], p[(i + 1) % 4]).unwrap()).collect::<Vec<_>>()).unwrap()
    };
    let profiles = [rect(0.0, 0.0), rect(90.0, up), rect(180.0, 0.0), rect(270.0, up)];
    let path = make_wire(&[make_circle(DVec3::ZERO, DVec3::Z, r).unwrap()]).unwrap();
    let ring = loft(&profiles, &LoftOptions { solid: true, closed: true, path: Some((path, 5)), ..Default::default() }).unwrap().shape;
    assert!(ring.is_valid());
    assert_eq!(ring.faces().len(), 4, "a face per rectangle side, closed round");
    let want = (outer - inner) * h * std::f64::consts::TAU * r;
    let v = ring.volume().unwrap();
    assert!(close(v, want, 0.005 * want), "{v} mm3, about {want}");
    let z = up * 176.0 / 189.0;
    let a = 60f64.to_radians();
    let at = |z: f64| make_vertex(DVec3::new(r * a.cos(), r * a.sin(), z)).unwrap();
    for (z, out) in [(z - 0.05, true), (z + 0.05, false), (z + h - 0.05, false), (z + h + 0.05, true)] {
        let d = distance(&at(z), &ring).unwrap().distance;
        assert!(if out { close(d, 0.05, 0.01) } else { d < 1e-6 }, "z {z}: {d} mm from the ring");
    }
}

/// Make periodic with no path: a ring through its profiles in order, each point on a periodic cubic through the four
/// (live c2-opt-loft-periodic-trim-thin's Loft 1: 20 mm squares 40 to 60 mm out on Front and Right, 4 faces, the top and
/// bottom planes of 6100 mm², 122000 mm³; ours was open at the first profile, 87714 mm³).
#[test]
fn a_periodic_loft_without_a_path_closes_through_its_profiles() {
    // Rotated copies of one square, and c2-opt-loft-periodic-trim-thin's: two squares on Front and two on Right, each
    // sketch's pair wound alike (so opposite ways round the ring).
    let rotated = |deg: f64| {
        let d = DVec3::new(deg.to_radians().cos(), deg.to_radians().sin(), 0.0);
        [d * 40.0 - DVec3::Z * 10.0, d * 60.0 - DVec3::Z * 10.0, d * 60.0 + DVec3::Z * 10.0, d * 40.0 + DVec3::Z * 10.0]
    };
    let sketched = |axis: DVec3, centre: f64| [(-10.0, -10.0), (10.0, -10.0), (10.0, 10.0), (-10.0, 10.0)].map(|(u, v)| axis * (centre + u) + DVec3::Z * v);
    let square = |p: [DVec3; 4]| make_wire(&(0..4).map(|i| make_line(p[i], p[(i + 1) % 4]).unwrap()).collect::<Vec<_>>()).unwrap();
    let rings = [
        [rotated(0.0), rotated(90.0), rotated(180.0), rotated(270.0)],
        [sketched(DVec3::X, 50.0), sketched(DVec3::Y, 50.0), sketched(DVec3::X, -50.0), sketched(DVec3::Y, -50.0)],
    ];
    for corners in rings {
        let profiles = corners.map(square);
        let ring = loft(&profiles, &LoftOptions { solid: true, closed: true, periodic: true, ..Default::default() }).unwrap().shape;
        assert!(ring.is_valid());
        assert_eq!(ring.faces().len(), 4, "a face per square side, closed round");
        let planes = ring.faces().iter().filter(|f| matches!(f.face_surface(), Ok(Surface::Plane(_)))).count();
        assert_eq!(planes, 2, "the top and bottom are planes");
        let shown = ring.shown_topology().unwrap();
        assert_eq!((shown.edge_count(), shown.vertex_count()), (4, 0), "live's rings: no seam, no vertex");
        let v = ring.volume().unwrap();
        assert!(close(v, 122000.0, 1.0), "{v} mm3, live 122000");
        let c = ring.centroid().unwrap();
        assert!(c.length() < 1e-6, "centroid {c}");
    }
}

#[test]
fn a_spline_swept_along_a_planar_spline_is_lives_hermite_surface() {
    // live manualblend-sweep1-surface-1206: Sweep 1's profile (a degree 5 spline) along its path (a planar cubic),
    // profile control None. Live's face: bicubic, 18 x 6 poles, every inner knot doubled.
    let m = |p: [f64; 3]| DVec3::new(p[0], p[1], p[2]);
    let prof = [
        [-0.0717577473247972, -0.15311409326994888, 0.0],
        [-0.06719961393028878, -0.15133559645890074, 0.043757326900959015],
        [-0.048552709478797286, -0.14405992959429076, 0.06221657991409302],
        [-0.044823326226442105, -0.14260479529973918, 0.05176375061273575],
        [-0.025347658604077054, -0.13500576083507423, 0.011731634847819805],
        [-0.026383601132609687, -0.1354099658734007, 0.0],
    ];
    let path = [
        [-0.04798293858766556, -0.14383761584758759, 0.0],
        [-0.08156543970108032, -0.0577685721218586, 0.0],
        [-0.08423424512147903, 0.036084502935409546, 0.0],
        [-0.05020694434642792, 0.12326554954051971, 0.0],
    ];
    let prof = make_bspline(&prof.map(m), None, &[0.0, 1.0], &[6, 6], 5, false).unwrap();
    let path = make_bspline(&path.map(m), None, &[0.0, 1.0], &[4, 4], 3, false).unwrap();
    let r = sweep(&prof, &path, &SweepOptions::default()).unwrap();
    let faces = r.shape.faces();
    assert_eq!(faces.len(), 1);
    let s = faces[0].face_bspline().unwrap();
    assert_eq!((s.nu, s.nv, s.u_degree, s.v_degree), (18, 6, 3, 3));
    assert_eq!(s.v_knots, [0.0, 0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0, 1.0]);
    let live = [
        (0, 1, [-0.0896053153872127, -0.107372321061867, 0.0]),
        (1, 0, [-0.0708079384695331, -0.152743495949952, 0.00911800795985731]),
        (1, 1, [-0.0886133064155865, -0.107109878990554, 0.00911800795985731]),
        (2, 3, [-0.097814012575629, 0.0369451998189597, 0.0169122812810466]),
        (9, 2, [-0.0699814357010724, -0.0552879248630624, 0.0427657908706654]),
        (16, 4, [-0.044292689580009, 0.0740121845103832, 0.0024515305246122]),
        (17, 4, [-0.0445202031729114, 0.0740683768861976, 0.0]),
        (8, 5, [-0.0512541715312866, 0.123674288776703, 0.0458122162550959]),
    ];
    for (i, j, p) in live {
        let d = s.poles[i * s.nv + j].distance(m(p));
        assert!(d < 3e-8, "pole ({i}, {j}) {d:e} m off live's");
    }
    assert!(close(faces[0].area().unwrap(), 30042.993096e-6, 2e-8), "area {} mm2, live 30042.993096 (the pipe shell: 30043.27)", faces[0].area().unwrap() * 1e6);
}

/// Eight flat sheets inside `outer`, each with a hole of its own (the pool takes ten shapes at a time: faces in one lot
/// never meet).
fn sheets_within(outer: impl Fn() -> Shape) -> Shape {
    let corner = |i: usize| DVec3::new(0.01 * (i as f64 * PI / 4.0).cos(), 0.01 * (i as f64 * PI / 4.0).sin(), 0.0);
    let faces: Vec<Shape> = (0..8)
        .map(|_| {
            let hole: Vec<Shape> = (0..8).map(|i| make_line(corner(i), corner((i + 1) % 8)).unwrap()).collect();
            make_face(&Plane::xy(), &outer(), &[make_wire(&hole).unwrap()]).unwrap()
        })
        .collect();
    Shape::compound(&faces)
}

fn refused_on_pool(sheets: &Shape, checks: usize) -> usize {
    (0..checks).filter(|_| !sheets.is_valid_on_pool()).count()
}

/// FILLET-RANDOM-STANDOFFS: the check of a result on the thread pool gives the verdict of one thread, each time (OCCT
/// patch 0047: an edge's faces shared one evaluator of its curve, and a sound body was refused now and then).
#[test]
fn faces_on_the_same_spline_edges_are_valid_on_the_pool_each_time() {
    const SIDES: usize = 4;
    const POLES: usize = 24;
    let at = |t: f64| {
        let (a, r) = (2.0 * PI * t, 0.03 + 0.002 * (36.0 * PI * t).sin());
        DVec3::new(r * a.cos(), r * a.sin(), 0.0)
    };
    let spans = POLES - 3;
    let knots: Vec<f64> = (0..=spans).map(|i| i as f64 / spans as f64).collect();
    let mults: Vec<u32> = (0..=spans).map(|i| if i == 0 || i == spans { 4 } else { 1 }).collect();
    let turn = SIDES * (POLES - 1);
    let ring: Vec<Shape> = (0..SIDES)
        .map(|s| {
            let poles: Vec<DVec3> = (0..POLES).map(|k| at(((s * (POLES - 1) + k) % turn) as f64 / turn as f64)).collect();
            make_bspline(&poles, None, &knots, &mults, 3, false).unwrap()
        })
        .collect();
    let ring = make_wire(&ring).unwrap().edges();
    let sheets = sheets_within(|| make_wire(&ring).unwrap());
    assert!(sheets.is_valid() && sheets.edges().len() == SIDES + 8 * 8, "{} edges", sheets.edges().len());
    assert_eq!(refused_on_pool(&sheets, 100), 0, "of 100 checks");
}

/// The same for faces on one wire (OCCT patch 0047: the second face read whether the wire is closed before the first had
/// found out).
#[test]
fn faces_on_the_same_wire_are_valid_on_the_pool_each_time() {
    const SIDES: usize = 40;
    let corner = |i: usize| {
        let a = 2.0 * PI * (i % SIDES) as f64 / SIDES as f64;
        DVec3::new(0.03 * a.cos(), 0.03 * a.sin(), 0.0)
    };
    let ring: Vec<Shape> = (0..SIDES).map(|i| make_line(corner(i), corner(i + 1)).unwrap()).collect();
    let ring = make_wire(&ring).unwrap();
    let sheets = sheets_within(|| ring.clone());
    assert!(sheets.is_valid() && sheets.edges().len() == SIDES + 8 * 8, "{} edges", sheets.edges().len());
    assert_eq!(refused_on_pool(&sheets, 400), 0, "of 400 checks");
}

type Step<'a> = (&'a str, Box<dyn Fn() -> Result<OpResult> + 'a>);

/// A shape's text less the flags a look at it or a use of it sets (free, modified, checked).
fn text_of(s: &Shape) -> Vec<String> {
    let flags = |l: &str| l.len() == 7 && l.bytes().all(|b| b == b'0' || b == b'1');
    let all = String::from_utf8(s.to_brep_bytes().unwrap()).unwrap();
    all.lines().map(|l| if flags(l) { format!("---{}", &l[3..]) } else { l.to_string() }).collect()
}

/// What a text of [`text_of`] says of the vertices' points, the edges' ranges and everything's tolerances.
fn measures_of(text: &[String]) -> Vec<String> {
    let at = text.iter().position(|l| l.starts_with("TShapes ")).unwrap();
    let mut out = Vec::new();
    let mut lines = text[at..].iter().filter(|l| !l.trim().is_empty());
    let mut kind = "";
    while let Some(l) = lines.next() {
        let w: Vec<&str> = l.split_whitespace().collect();
        match w[..] {
            ["Ve"] => out.extend(lines.by_ref().take(2).cloned()),
            ["Ed"] => out.extend(lines.by_ref().take(1).cloned()),
            ["Fa"] => out.extend(lines.by_ref().take(1).map(|l| l.split_whitespace().take(2).collect::<Vec<_>>().join(" "))),
            ["1", _, _, from, to] if kind == "Ed" => out.push(format!("{from} {to}")),
            _ => {}
        }
        if let ["Ve" | "Ed" | "Wi" | "Fa" | "Sh" | "So" | "CS" | "Co"] = w[..] {
            kind = if w[0] == "Ed" { "Ed" } else { "" };
        }
    }
    out
}

/// The operations on a face or an edge of the part in `brep` (or those on the whole of it) that write into it: the feature
/// before still holds that part, and what comes next would depend on what the session did before.
fn no_operation_writes_into(name: &str, brep: &str, whole: bool) {
    let mut bad = std::collections::BTreeSet::new();
    let fresh = || Shape::from_brep_bytes(brep.as_bytes()).unwrap();
    let mut part = fresh();
    let (was, measures) = (text_of(&part), measures_of(&text_of(&part)));
    let bb = part.bounding_box(true).unwrap();
    let (mid, size) = ((bb.min + bb.max) / 2.0, bb.max - bb.min);
    let (nf, ne) = (part.faces().len(), part.edges().len());
    let tool = make_box_corners(mid, bb.max + size * 0.1).unwrap();
    let across = Plane::new(mid, DVec3::Z, DVec3::X);
    let sheet = make_plane_face(&across, -size.length(), size.length(), -size.length(), size.length()).unwrap();
    let d = 1e-4;
    for i in 0..if whole { 1 } else { 3 } {
        let (fi, ei) = (i * nf / 3, i * ne / 3);
        for k in 0.. {
            let (f, e) = (part.faces()[fi].clone(), part.edges()[ei].clone());
            let (fs, es) = (std::slice::from_ref(&f), std::slice::from_ref(&e));
            let p = std::slice::from_ref(&part);
            let t = std::slice::from_ref(&tool);
            let opts = BooleanOptions::default();
            let unify = BooleanOptions { unify: true, ..opts };
            let steps: Vec<Step> = if whole {
                vec![
                    ("fuse", Box::new(|| boolean(BooleanOp::Fuse, p, t, &opts))),
                    ("cut", Box::new(|| boolean(BooleanOp::Cut, p, t, &opts))),
                    ("common", Box::new(|| boolean(BooleanOp::Common, p, t, &opts))),
                    ("fuse unify", Box::new(|| boolean(BooleanOp::Fuse, p, t, &unify))),
                    ("cut unify", Box::new(|| boolean(BooleanOp::Cut, p, t, &unify))),
                    ("cut with it", Box::new(|| boolean(BooleanOp::Cut, t, p, &opts))),
                    ("fuse_all", Box::new(|| fuse_all(&[part.clone(), tool.clone()], &opts))),
                    ("split", Box::new(|| split(p, std::slice::from_ref(&sheet), &opts))),
                    ("split_by_plane", Box::new(|| split_by_plane(&part, &across))),
                    ("section", Box::new(|| section(&part, &sheet))),
                    ("section of solids", Box::new(|| section(&part, &tool))),
                    ("imprint", Box::new(|| imprint(&part, &section(&part, &sheet)?.shape.edges()))),
                    ("imprint_kept", Box::new(|| imprint_kept(&part, &section(&part, &sheet)?.shape.edges()))),
                    ("split_on", Box::new(|| split_on(&part, &section(&part, &sheet)?.shape.edges(), 1e-6))),
                    ("enclose", Box::new(|| enclose(&part.faces()))),
                    ("sew all", Box::new(|| sew(&part.faces(), 1e-6, true))),
                    ("sew_closing", Box::new(|| sew_closing(&part.faces(), 1e-6))),
                    ("unify_same_domain", Box::new(|| unify_same_domain(&part))),
                    ("join_edges", Box::new(|| join_edges(&part))),
                    ("unify_edges", Box::new(|| unify_edges(&part))),
                    ("remove_strip_faces", Box::new(|| noshape_kernel::boolean::remove_strip_faces(&part, 1e-5))),
                    ("divide_closed", Box::new(|| divide_closed(&part))),
                    ("merge_coincident_revolutions", Box::new(|| merge_coincident_revolutions(&part))),
                    ("offset_shape", Box::new(|| offset_shape(&part, d, JoinType::Intersection))),
                    ("offset_shape, arc", Box::new(|| offset_shape(&part, d, JoinType::Arc))),
                    ("offset_solid", Box::new(|| offset_solid(&part, &part.faces(), &vec![d; nf], 1000))),
                    ("shell closed", Box::new(|| shell(&part, &[], d, ShellSide::Inside, JoinType::Intersection))),
                    ("shell outside", Box::new(|| shell(&part, fs, d, ShellSide::Outside, JoinType::Arc))),
                    ("cut_holes", Box::new(|| cut_holes(&part, &[DVec2::ZERO, DVec2::new(d, 0.0), DVec2::new(d, size.z), DVec2::new(0.0, size.z)], &[across]))),
                ]
            } else {
                vec![
                    ("offset_faces", Box::new(|| offset_faces(&part, fs, d))),
                    ("offset_faces in", Box::new(|| offset_faces(&part, fs, -d))),
                    ("offset_shape of a face", Box::new(|| offset_shape(&f, d, JoinType::Intersection))),
                    ("offset_shape of a face, arc", Box::new(|| offset_shape(&f, -d, JoinType::Arc))),
                    ("thicken a face", Box::new(|| thicken(&f, d, 0.0))),
                    ("thicken a face, both", Box::new(|| thicken(&f, d, d))),
                    ("shell", Box::new(|| shell(&part, fs, d, ShellSide::Inside, JoinType::Intersection))),
                    ("draft", Box::new(|| draft(&part, fs, DVec3::Z, &across, 0.02))),
                    ("draft_wedges", Box::new(|| draft_wedges(&part, fs, DVec3::Z, &across, 0.02))),
                    ("delete_faces", Box::new(|| delete_faces(&part, fs))),
                    ("delete_faces_filling_rounds", Box::new(|| delete_faces_filling_rounds(&part, fs))),
                    ("extrude a face", Box::new(|| extrude(&f, DVec3::Z * d))),
                    ("extrude_up_to", Box::new(|| extrude_up_to(&f, DVec3::Z, &sheet, 0.0))),
                    ("sew faces", Box::new(|| sew(&[f.clone(), sheet.clone()], 1e-6, false))),
                    ("split a face", Box::new(|| split(fs, std::slice::from_ref(&sheet), &opts))),
                    ("fillet", Box::new(|| fillet_checked(&part, es, &[d]))),
                    ("chamfer", Box::new(|| chamfer_checked(&part, es, ChamferSpec::Equal(d), &[]))),
                    ("chamfer two", Box::new(|| chamfer_checked(&part, es, ChamferSpec::TwoDistances(d, 2.0 * d), &[]))),
                    ("fillet_variable", Box::new(|| fillet_variable_checked(&part, &e, &[(0.0, d), (1.0, 2.0 * d)]))),
                ]
            };
            let Some((what, step)) = steps.get(k) else { break };
            let start = std::time::Instant::now();
            let made = with_blend_budget(5.0, step).is_ok();
            let now = text_of(&part);
            let what = what.to_string();
            let does = if now == was { "" } else if measures_of(&now) == measures { ", ADDS CURVES" } else { ", WRITES" };
            println!("DID {name} {i} {what}: {} ms, ok {made}{does}", start.elapsed().as_millis());
            if now != was {
                drop(steps);
                part = fresh();
                bad.insert(what);
            }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

const RIBS: &str = include_str!("../../model/tests/data/move-face-chamfered-ribs.brep");
const BLOCK: &str = include_str!("../../model/tests/data/move-face-mirrored-block.brep");
const ACROSS: &str = include_str!("../../model/tests/data/move-face-across-ribs.brep");

#[test]
fn no_operation_writes_into_the_ribs_it_takes_a_face_of() {
    no_operation_writes_into("ribs", RIBS, false);
}

#[test]
fn no_operation_writes_into_the_ribs() {
    no_operation_writes_into("ribs", RIBS, true);
}

#[test]
fn no_operation_writes_into_the_block_it_takes_a_face_of() {
    no_operation_writes_into("block", BLOCK, false);
}

#[test]
fn no_operation_writes_into_the_block() {
    no_operation_writes_into("block", BLOCK, true);
}

#[test]
fn no_operation_writes_into_the_ribs_across_it_takes_a_face_of() {
    no_operation_writes_into("across", ACROSS, false);
}

#[test]
fn no_operation_writes_into_the_ribs_across() {
    no_operation_writes_into("across", ACROSS, true);
}
