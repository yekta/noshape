//! offset_solid: a solid's faces moved along their outward normals by their own distances, the others trimmed or run
//! on to meet them (free-form faces as their exact offsets).

use glam::{DVec2, DVec3};
use noshape_kernel::*;

const MM: f64 = 1e-3;

fn mm(x: f64, y: f64, z: f64) -> DVec3 {
    DVec3::new(x, y, z) * MM
}

fn vol_mm3(s: &Shape) -> f64 {
    volume_properties(s).unwrap().mass / (MM * MM * MM)
}

/// `face`'s image in `r`.
fn image(r: &OpResult, input: &Shape, face: &Shape) -> Shape {
    let i = input.faces().iter().position(|f| f.is_same(face)).unwrap();
    let o = r.history.modified(0, ShapeType::Face, i as u32);
    assert_eq!(o.len(), 1);
    r.shape.faces()[o[0] as usize].clone()
}

fn face_at(s: &Shape, f: impl Fn(DVec3) -> bool) -> Shape {
    let v: Vec<Shape> = s.faces().into_iter().filter(|x| f(x.centroid().unwrap() / MM)).collect();
    assert_eq!(v.len(), 1);
    v[0].clone()
}

/// A 40 x 20 x 10 mm box, its top moved 2 mm up and its x = 40 side 1 mm in: a 39 x 20 x 12 box.
#[test]
fn a_boxs_faces_moved_by_their_own_distances() {
    let b = make_box_corners(mm(0.0, 0.0, 0.0), mm(40.0, 20.0, 10.0)).unwrap();
    let top = face_at(&b, |c| c.z > 9.9);
    let side = face_at(&b, |c| c.x > 39.9);
    let r = offset_solid(&b, &[top.clone(), side], &[2.0 * MM, -MM], 0).unwrap();
    assert!(r.shape.is_valid());
    assert_eq!(r.shape.faces().len(), 6);
    assert!((vol_mm3(&r.shape) - 39.0 * 20.0 * 12.0).abs() < 1e-6, "{} mm3", vol_mm3(&r.shape));
    assert!((image(&r, &b, &top).centroid().unwrap().z / MM - 12.0).abs() < 1e-9);
}

/// A Ø10 x 10 mm boss on a 40 x 40 x 10 mm block: its side moved 1 mm out (a seam's ends found along the seam) and its
/// top 2 mm up.
#[test]
fn a_cylinder_boss_moved_out_and_up() {
    let block = make_box_corners(mm(-20.0, -20.0, 0.0), mm(20.0, 20.0, 10.0)).unwrap();
    let boss = make_cylinder(&Plane::from_normal(mm(0.0, 0.0, 10.0), DVec3::Z), 5.0 * MM, 10.0 * MM, std::f64::consts::TAU).unwrap();
    let body = fuse(&block, &boss).unwrap().shape;
    let side = face_at(&body, |c| c.z > 10.1 && c.z < 19.9 && c.x.abs() < 1.0);
    let top = face_at(&body, |c| c.z > 19.9);
    let r = offset_solid(&body, &[side, top], &[1.0 * MM, 2.0 * MM], 0).unwrap_or_else(|e| panic!("{e}: {}", last_offset_report()));
    assert!(r.shape.is_valid());
    assert_eq!(r.shape.faces().len(), body.faces().len());
    let want = 40.0 * 40.0 * 10.0 + std::f64::consts::PI * 36.0 * 12.0;
    assert!((vol_mm3(&r.shape) - want).abs() < 1e-6 * want, "{} mm3, want {want}", vol_mm3(&r.shape));
}

/// A block whose back is a fit spline (its sides square planes past the spline's ends at an angle), the spline's face
/// moved 0.2 mm out: the new face lies 0.2 mm from the old one all over (an exact offset), its neighbours run on to it.
#[test]
fn a_spline_face_moved_lies_its_distance_from_the_old_one() {
    let spline = make_interpolated_spline(&[mm(0.0, 10.0, 0.0), mm(10.0, 13.0, 0.0), mm(20.0, 8.0, 0.0), mm(30.0, 11.0, 0.0)], &[], false).unwrap();
    let wire = make_wire(&[
        spline,
        make_line(mm(30.0, 11.0, 0.0), mm(30.0, 0.0, 0.0)).unwrap(),
        make_line(mm(30.0, 0.0, 0.0), mm(0.0, 0.0, 0.0)).unwrap(),
        make_line(mm(0.0, 0.0, 0.0), mm(0.0, 10.0, 0.0)).unwrap(),
    ])
    .unwrap();
    let body = extrude(&make_face_from_wire(&wire, true).unwrap(), mm(0.0, 0.0, 10.0)).unwrap().shape;
    let back: Vec<Shape> = body.faces().into_iter().filter(|f| !matches!(f.face_surface(), Ok(Surface::Plane(_)))).collect();
    assert_eq!(back.len(), 1);
    let r = offset_solid(&body, &back, &[0.2 * MM], 0).unwrap_or_else(|e| panic!("{e}: {}", last_offset_report()));
    assert!(r.shape.is_valid(), "{}", last_offset_report());
    assert_eq!(r.shape.faces().len(), 6);
    let moved = image(&r, &body, &back[0]);
    let [u0, u1, v0, v1] = moved.uv_bounds().unwrap();
    let [ou0, ou1, _, _] = back[0].uv_bounds().unwrap();
    for a in 0..=6 {
        for b in 0..=6 {
            let p = moved.point_at_uv(u0 + (u1 - u0) * a as f64 / 6.0, v0 + (v1 - v0) * b as f64 / 6.0).unwrap();
            let d = back[0].project_point(p).unwrap();
            // (Inside the old face: past its ends the foot is on its edge.)
            if d.u > ou0 + 1e-6 * (ou1 - ou0) && d.u < ou1 - 1e-6 * (ou1 - ou0) {
                assert!((d.distance / MM - 0.2).abs() < 1e-6, "{} mm at {:?}", d.distance / MM, DVec2::new(d.u, d.v));
            }
        }
    }
    let grown = vol_mm3(&r.shape) - vol_mm3(&body);
    let want = back[0].area().unwrap() / (MM * MM) * 0.2;
    assert!((grown - want).abs() < 0.05 * want, "{grown} mm3, about {want}");
}

/// A 40 x 20 x 10 mm box with a 0.1 mm triangle cut off its corner, the three faces there moved 1 mm in: the
/// triangle's offset vanishes (its corners pass each other), the three meet in a sharp corner again (a 39 x 19 x 9 box).
#[test]
fn a_corner_triangle_whose_offset_vanishes_goes() {
    let b = make_box_corners(mm(0.0, 0.0, 0.0), mm(40.0, 20.0, 10.0)).unwrap();
    let n = DVec3::ONE.normalize();
    let x = DVec3::new(1.0, -1.0, 0.0).normalize();
    let y = n.cross(x);
    let o = mm(40.0, 20.0, 10.0) - DVec3::ONE * 0.05 * MM - (x + y) * 2.5 * MM;
    let corner = make_box(&Plane::new(o, n, x), 5.0 * MM, 5.0 * MM, 5.0 * MM).unwrap();
    let body = cut(&b, &corner).unwrap().shape;
    assert_eq!(body.faces().len(), 7);
    let moved: Vec<Shape> = ["x", "y", "z"]
        .iter()
        .map(|a| match *a {
            "x" => face_at(&body, |c| c.x > 39.9 && c.y < 19.0),
            "y" => face_at(&body, |c| c.y > 19.9 && c.x < 39.0),
            _ => face_at(&body, |c| c.z > 9.9 && c.x < 39.0),
        })
        .collect();
    let r = offset_solid(&body, &moved, &[-MM], 0).unwrap_or_else(|e| panic!("{e}: {}", last_offset_report()));
    assert!(r.shape.is_valid());
    assert_eq!(r.shape.faces().len(), 6);
    assert!((vol_mm3(&r.shape) - 39.0 * 19.0 * 9.0).abs() < 1e-6, "{} mm3", vol_mm3(&r.shape));
    assert!(last_offset_report().contains("vanishes"));
}

/// Shell's inner wall: a 40 x 20 x 10 mm box, its top removed (NaN) and its other faces moved 1 mm in: an open shell of
/// five faces, its rim on the top's plane (a 38 x 18 floor at z = 1, walls up to z = 10).
#[test]
fn a_removed_face_leaves_the_others_offsets_open_at_its_rim() {
    let b = make_box_corners(mm(0.0, 0.0, 0.0), mm(40.0, 20.0, 10.0)).unwrap();
    let faces = b.faces();
    let dist: Vec<f64> = faces.iter().map(|f| if f.centroid().unwrap().z / MM > 9.9 { f64::NAN } else { -MM }).collect();
    let r = offset_solid(&b, &faces, &dist, 0).unwrap_or_else(|e| panic!("{e}: {}", last_offset_report()));
    assert_eq!(r.shape.shape_type(), ShapeType::Shell);
    assert!(r.shape.is_valid());
    assert_eq!(r.shape.faces().len(), 5);
    let area: f64 = r.shape.faces().iter().map(|f| f.area().unwrap()).sum::<f64>() / (MM * MM);
    let want = 38.0 * 18.0 + 2.0 * (38.0 + 18.0) * 9.0;
    assert!((area - want).abs() < 1e-6, "{area} mm2, want {want}");
    let top = faces.iter().position(|f| f.centroid().unwrap().z / MM > 9.9).unwrap();
    assert!(r.history.is_deleted(0, ShapeType::Face, top as u32));
    let bb = r.shape.bounding_box(true).unwrap();
    assert!((bb.max.z / MM - 10.0).abs() < 1e-9 && (bb.min.z / MM - 1.0).abs() < 1e-9, "{bb:?}");
}

/// A face whose move would turn an edge round (a 1 mm wide step's side moved 2 mm past its other side) fails, naming
/// the edge or vertex, and the input is left as it was.
#[test]
fn an_offset_that_changes_the_topology_fails() {
    let b = make_box_corners(mm(0.0, 0.0, 0.0), mm(1.0, 20.0, 10.0)).unwrap();
    let side = face_at(&b, |c| c.x > 0.9);
    let e = offset_solid(&b, &[side], &[-2.0 * MM], 0).unwrap_err();
    assert!(e.to_string().contains("offset:"), "{e}");
    assert!((vol_mm3(&b) - 200.0).abs() < 1e-9);
}

/// A dumped offset (NOSHAPE_OFFSET_DEBUG=<dir> writes offset-<n>.brep and .txt: each moved face's index and distance)
/// replayed: NOSHAPE_OFFSET_CASE = the dump's path without its extension.
#[test]
#[ignore = "T2 probe: NOSHAPE_OFFSET_CASE"]
fn dumped_offset_probe() {
    let Ok(case) = std::env::var("NOSHAPE_OFFSET_CASE") else { return };
    let s = read_brep(std::path::Path::new(&format!("{case}.brep"))).unwrap();
    let all = s.faces();
    let (mut faces, mut dist) = (Vec::new(), Vec::new());
    for l in std::fs::read_to_string(format!("{case}.txt")).unwrap().lines() {
        let mut w = l.split_whitespace();
        faces.push(all[w.next().unwrap().parse::<usize>().unwrap()].clone());
        dist.push(w.next().unwrap().parse::<f64>().unwrap());
    }
    for (i, f) in all.iter().enumerate() {
        let c = f.centroid().unwrap() / MM;
        let d = faces.iter().position(|x| x.is_same(f)).map(|k| dist[k] / MM).unwrap_or(0.0);
        println!("face {} {} area {:.4} at ({:.3}, {:.3}, {:.3}) moved {d}", i + 1, format!("{:?}", f.face_surface().ok()).chars().take(40).collect::<String>(), f.area().unwrap() / (MM * MM), c.x, c.y, c.z);
    }
    let edges = s.edges();
    for f in std::env::var("NOSHAPE_OFFSET_FACES").unwrap_or_default().split(',').filter_map(|x| x.parse::<usize>().ok()) {
        for e in all[f - 1].edges() {
            let k = edges.iter().position(|x| x.is_same(&e)).unwrap() + 1;
            let other: Vec<usize> = (0..all.len()).filter(|&g| g != f - 1 && all[g].edges().iter().any(|x| x.is_same(&e))).map(|g| g + 1).collect();
            let i = e.edge_info().unwrap();
            println!("face {f} edge {k} to {other:?} {} len {:.5} {:.4?} -> {:.4?}", format!("{:?}", i.curve).chars().take(12).collect::<String>(), i.length / MM, i.start / MM, i.end / MM);
        }
    }
    let t = std::time::Instant::now();
    let r = offset_solid(&s, &faces, &dist, 0);
    println!("{:?} in {:?}\n{}", r.as_ref().map(|r| vol_mm3(&r.shape)), t.elapsed(), last_offset_report());
}

/// Two tweaks one after the other (a block's top up 2 mm, then its +x side out 3 mm): their histories followed through
/// take the first's top and side faces to the faces they are in the second's result, and the top's edges the first
/// made run on to the moved side (they stopped 1 mm past their old ends: 1440 mm3, not 1560).
#[test]
fn histories_followed_through_two_tweaks() {
    let b = make_box_corners(DVec3::ZERO, DVec3::new(0.01, 0.01, 0.01)).unwrap();
    let face_at = |s: &Shape, p: DVec3| s.faces().iter().position(|f| f.project_point(p).is_ok_and(|q| q.distance < 1e-12)).unwrap();
    let top = face_at(&b, DVec3::new(0.005, 0.005, 0.01));
    let side = face_at(&b, DVec3::new(0.01, 0.005, 0.005));
    let up = |s: &Shape, f: usize, v: DVec3| tweak_faces(s, &[s.faces()[f].clone()], &Transform::Matrix(glam::DMat4::from_translation(v))).unwrap();
    let r1 = up(&b, top, DVec3::new(0.0, 0.0, 0.002));
    let side1 = face_at(&r1.shape, DVec3::new(0.01, 0.005, 0.005));
    let r2 = up(&r1.shape, side1, DVec3::new(0.003, 0.0, 0.0));
    let h = r1.history.then(&r2.history);
    let images = |f: usize| h.modified(0, ShapeType::Face, f as u32);
    assert_eq!(images(top), vec![face_at(&r2.shape, DVec3::new(0.005, 0.005, 0.012)) as u32]);
    assert_eq!(images(side), vec![face_at(&r2.shape, DVec3::new(0.013, 0.005, 0.005)) as u32]);
    let v = r2.shape.volume().unwrap();
    assert!((v / (0.013 * 0.01 * 0.012) - 1.0).abs() < 1e-9, "{} mm3", v * 1e9);
}

/// A cone's corner cut away by two planes, both moved together: their edges on the cone are unbounded hyperbolas, and the
/// corner between them is found from where it was (OCCT's search over the whole curves never ended: asm-scissor-lift
/// 404ddb's Move face 2).
#[test]
fn two_planes_of_a_notch_in_a_cone_moved_together() {
    let cone = make_cone(&Plane::from_normal(DVec3::ZERO, DVec3::Z), 10.0 * MM, 5.0 * MM, 5.0 * MM, std::f64::consts::TAU).unwrap();
    let notched = |x: f64, y: f64| cut(&cone, &make_box_corners(mm(x, y, -1.0), mm(20.0, 20.0, 6.0)).unwrap()).unwrap().shape;
    let s = notched(5.0, 3.0);
    let walls: Vec<Shape> = s.faces().into_iter().filter(|f| matches!(f.face_surface().unwrap(), Surface::Plane(p) if p.normal.z.abs() < 1e-9)).collect();
    assert_eq!(walls.len(), 2);
    for (dx, dy) in [(-0.1, -0.1), (0.3, 0.2)] {
        let r = tweak_faces(&s, &walls, &Transform::Matrix(glam::DMat4::from_translation(mm(dx, dy, 0.0)))).unwrap().shape;
        let want = vol_mm3(&notched(5.0 + dx, 3.0 + dy));
        assert!(r.is_valid() && r.faces().len() == s.faces().len());
        assert!((vol_mm3(&r) / want - 1.0).abs() < 1e-6, "({dx}, {dy}): {} mm3, not {want}", vol_mm3(&r));
    }
}

/// A plate 10 mm thick with `n` x `n` through holes, its top face, and its volume (mm³) with the top 2 mm higher.
fn holed_plate(n: usize) -> (Shape, [Shape; 1], f64) {
    let side = 4.0 * n as f64;
    let at = |x: f64, y: f64| DVec2::new(x, y) * MM;
    let corners = [at(0.0, 0.0), at(side, 0.0), at(side, side), at(0.0, side)];
    let outer: Vec<Segment2d> = (0..4).map(|i| Segment2d::Line { a: corners[i], b: corners[(i + 1) % 4] }).collect();
    let hole = |i: usize| vec![Segment2d::Circle { center: at(2.0 + 4.0 * (i % n) as f64, 2.0 + 4.0 * (i / n) as f64), radius: MM }];
    let holes: Vec<Vec<Segment2d>> = (0..n * n).map(hole).collect();
    let profile = make_face_2d(&Plane::from_normal(DVec3::ZERO, DVec3::Z), &outer, &holes).unwrap();
    let plate = extrude(&profile, mm(0.0, 0.0, 10.0)).unwrap().shape;
    let top = [face_at(&plate, |c| c.z > 9.9)];
    (plate, top, 12.0 * (side * side - (n * n) as f64 * std::f64::consts::PI))
}

/// Move face's kernel steps run on the blends' CPU budget: past it an error, and the next one builds. Each has 100 ms or
/// more to do: Windows counts a thread's CPU time in steps of 15.6 ms, and a plain box's face was moved before the first.
#[test]
fn a_face_move_past_its_budget_fails_and_the_next_one_builds() {
    let up = Transform::Matrix(glam::DMat4::from_translation(mm(0.0, 0.0, 2.0)));
    let tweak = |s: &Shape, top: &[Shape]| tweak_faces(s, top, &up);
    let offset = |s: &Shape, top: &[Shape]| offset_faces(s, top, 2.0 * MM);
    type Way<'a> = &'a dyn Fn(&Shape, &[Shape]) -> Result<OpResult>;
    let ways: [(&str, usize, Way); 2] = [("tweak", 40, &tweak), ("offset", 40, &offset)];
    for (name, holes, moved) in ways {
        let (plate, top, want) = holed_plate(holes);
        let late = with_blend_budget(1e-9, || moved(&plate, &top)).err();
        assert!(late.as_ref().is_some_and(|e| e.to_string().contains("took too long")), "{name}: {late:?}");
        let got = vol_mm3(&moved(&plate, &top).unwrap().shape);
        assert!((got / want - 1.0).abs() < 1e-9, "{name}: {got} mm3, not {want}");
    }
}

/// A block's side through the axis of a drilled hole (half a cylinder and half its cone tip in it) and with a round
/// hole's rim on it, moved 0.1 mm in: the plane cuts beside the cone's tip, and the rim stays one whole
/// circle (asm-scissor-lift 404ddb's Move face 2: no solid).
#[test]
fn a_side_through_a_drilled_holes_axis_moved() {
    let along = Plane::from_normal(mm(-1.0, 0.0, 5.0), DVec3::X);
    let drill = make_cylinder(&along, 3.0 * MM, 21.0 * MM, std::f64::consts::TAU).unwrap();
    let tip = make_cone(&Plane::from_normal(mm(20.0, 0.0, 5.0), DVec3::X), 3.0 * MM, 0.0, 2.0 * MM, std::f64::consts::TAU).unwrap();
    let across = make_cylinder(&Plane::from_normal(mm(30.0, -1.0, 5.0), DVec3::Y), 2.0 * MM, 30.0 * MM, std::f64::consts::TAU).unwrap();
    let block = |y: f64| {
        let b = make_box_corners(mm(0.0, y, 0.0), mm(40.0, 20.0, 10.0)).unwrap();
        [&drill, &tip, &across].iter().fold(b, |b, t| cut(&b, t).unwrap().shape)
    };
    let s = block(0.0);
    let side = face_at(&s, |c| c.y.abs() < 1e-9);
    let r = tweak_faces(&s, std::slice::from_ref(&side), &Transform::Matrix(glam::DMat4::from_translation(mm(0.0, 0.1, 0.0)))).unwrap().shape;
    let want = vol_mm3(&block(0.1));
    assert!(r.is_valid() && r.faces().len() == s.faces().len());
    assert!((vol_mm3(&r) - want).abs() < 1e-3, "{} mm3, not {want}", vol_mm3(&r));
    // (Not with its corners searched over whole curves: Move face tries that first and must be told.)
    assert!(tweak_faces_anywhere(&s, std::slice::from_ref(&side), &Transform::Matrix(glam::DMat4::from_translation(mm(0.0, 0.1, 0.0)))).is_err());
}

/// The flat end of a round boss under a round bar, moved out: four faces meet at its corners, which part in two (a rim
/// and the bar's edge apart). Sliding the corners along with the plane is no answer: 5 mm off the edges that stay, it
/// passed as valid with too little added (asm-scissor-lift 404ddb's Move face 1).
#[test]
fn a_boss_end_moved_off_the_corners_of_four_faces() {
    let bar = make_cylinder(&Plane::from_normal(mm(-59.0, 0.0, 14.0), DVec3::X), 14.0 * MM, 118.0 * MM, std::f64::consts::TAU).unwrap();
    let boss = |z: f64| {
        let b = make_cylinder(&Plane::from_normal(mm(0.0, 0.0, z), DVec3::Z), 14.0 * MM, (14.0 - z) * MM, std::f64::consts::TAU).unwrap();
        fuse(&bar, &b).unwrap().shape
    };
    let s = boss(0.0);
    let end: Vec<Shape> = s.faces().into_iter().filter(|f| f.is_planar() && f.centroid().unwrap().z.abs() < 1e-9).collect();
    assert!(!end.is_empty());
    let Ok(r) = tweak_faces(&s, &end, &Transform::Matrix(glam::DMat4::from_translation(mm(0.0, 0.0, -5.0)))) else { return };
    let want = vol_mm3(&boss(-5.0));
    assert!((vol_mm3(&r.shape) / want - 1.0).abs() < 1e-6, "{} mm3, not {want}", vol_mm3(&r.shape));
}

/// The input faces kept as they are (the same shapes) in `r`.
fn faces_kept(r: &OpResult, input: &Shape) -> usize {
    let out = r.shape.faces();
    input.faces().iter().filter(|f| out.iter().any(|o| o.is_same(f))).count()
}

/// Two bosses on a block, one's top moved up: the other boss, the block's bottom and its sides stay the same shapes.
#[test]
fn faces_away_from_the_moved_one_stay_the_same_shapes() {
    let block = make_box_corners(mm(0.0, 0.0, 0.0), mm(40.0, 20.0, 10.0)).unwrap();
    let boss = |x: f64| make_cylinder(&Plane::from_normal(mm(x, 10.0, 10.0), DVec3::Z), 4.0 * MM, 5.0 * MM, std::f64::consts::TAU).unwrap();
    let body = fuse(&fuse(&block, &boss(10.0)).unwrap().shape, &boss(30.0)).unwrap().shape;
    let was = vol_mm3(&body);
    let top = face_at(&body, |c| c.z > 14.9 && c.x < 20.0);
    let r = offset_solid(&body, &[top], &[2.0 * MM], 0).unwrap_or_else(|e| panic!("{e}: {}", last_offset_report()));
    assert!(r.shape.is_valid());
    assert_eq!(faces_kept(&r, &body), body.faces().len() - 2);
    assert!((vol_mm3(&r.shape) - was - 32.0 * std::f64::consts::PI).abs() < 1e-6, "{} mm3", vol_mm3(&r.shape));
    assert!(body.is_valid() && (vol_mm3(&body) - was).abs() < 1e-9, "the input stays as it was");
}

/// A hollow box's top moved up: the hollow stays, in a shell of its own.
#[test]
fn a_hollow_parts_outer_face_moved() {
    let outer = make_box_corners(mm(0.0, 0.0, 0.0), mm(40.0, 20.0, 10.0)).unwrap();
    let hollow = make_box_corners(mm(5.0, 5.0, 3.0), mm(35.0, 15.0, 7.0)).unwrap();
    let body = cut(&outer, &hollow).unwrap().shape;
    let top = face_at(&body, |c| c.z > 9.9);
    let r = offset_solid(&body, &[top], &[2.0 * MM], 0).unwrap_or_else(|e| panic!("{e}: {}", last_offset_report()));
    assert!(r.shape.is_valid());
    assert_eq!((r.shape.count(ShapeType::Shell), faces_kept(&r, &body)), (2, 7));
    assert!((vol_mm3(&r.shape) - (40.0 * 20.0 * 12.0 - 30.0 * 10.0 * 4.0)).abs() < 1e-6, "{} mm3", vol_mm3(&r.shape));
}

/// A face's offset records every face, edge and vertex as generated, the ones left alone too, whichever way made it: a
/// moved face's names don't depend on it.
#[test]
fn a_moved_faces_records_are_all_generated() {
    let block = make_box_corners(mm(-20.0, -20.0, 0.0), mm(20.0, 20.0, 10.0)).unwrap();
    let cone = make_cone(&Plane::from_normal(mm(0.0, 0.0, 10.0), DVec3::Z), 8.0 * MM, 5.0 * MM, 10.0 * MM, std::f64::consts::TAU).unwrap();
    let body = fuse(&block, &cone).unwrap().shape;
    let side = face_at(&body, |c| c.z > 10.1 && c.z < 19.9);
    let r = offset_faces(&body, &[side], 0.5 * MM).unwrap();
    assert!(r.shape.is_valid());
    for kind in [ShapeType::Face, ShapeType::Edge, ShapeType::Vertex] {
        for i in 0..body.count(kind) as u32 {
            assert_eq!(r.history.generated(0, kind, i).len(), 1, "{kind:?} {i}");
            assert!(r.history.modified(0, kind, i).is_empty(), "{kind:?} {i}");
        }
    }
}
