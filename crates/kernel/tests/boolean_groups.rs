//! A cut with many tools gathers the tools that don't touch each other into
//! one argument each group (boolean.cpp group_disjoint); tools that cross
//! must stay apart, and the result is the same solid.

use noshape_kernel::*;
use std::f64::consts::PI;

#[test]
fn cut_with_many_tools_some_crossing() {
    let plate = make_box_corners(DVec3::ZERO, DVec3::new(100.0, 100.0, 10.0)).unwrap();
    // 12 holes Ø6 through the plate, apart from each other and from the bars.
    let r = 3.0;
    let mut tools: Vec<Shape> = Vec::new();
    for i in 0..4 {
        for j in 0..3 {
            let c = DVec3::new(15.0 + 22.0 * i as f64, 15.0 + 70.0 * (j as f64 / 2.0), -1.0);
            if (c.y - 50.0).abs() < 1.0 {
                continue;
            }
            tools.push(make_cylinder(&Plane::new(c, DVec3::Z, DVec3::X), r, 12.0, 2.0 * PI).unwrap());
        }
    }
    for i in 0..4 {
        tools.push(make_cylinder(&Plane::new(DVec3::new(15.0 + 22.0 * i as f64, 95.0, -1.0), DVec3::Z, DVec3::X), r, 12.0, 2.0 * PI).unwrap());
    }
    let holes = tools.len();
    assert_eq!(holes, 12);
    // Two through slots crossing each other in the middle (a plus).
    tools.push(make_box_corners(DVec3::new(20.0, 48.0, -1.0), DVec3::new(80.0, 52.0, 11.0)).unwrap());
    tools.push(make_box_corners(DVec3::new(48.0, 30.0, -1.0), DVec3::new(52.0, 70.0, 11.0)).unwrap());
    // OCCT's build from the faces (patch 0001's CutByFaces: 14 tools, the slots one group of crossing ones):
    // the plate's solid Modified as in the usual build, not deleted (bool's replays compare the two).
    set_rust_boolean(Some(false));
    let by_faces = boolean(BooleanOp::Cut, std::slice::from_ref(&plate), &tools, &BooleanOptions::default());
    set_rust_boolean(None);
    let h = by_faces.unwrap().history;
    let solid = |rel: Relation| h.records.iter().any(|x| x.arg == 0 && x.input_kind == ShapeType::Solid && x.input_index == 0 && x.relation == rel);
    assert!(solid(Relation::Modified) && !solid(Relation::Deleted), "{:?}", h.records.iter().filter(|x| x.input_kind == ShapeType::Solid).collect::<Vec<_>>());
    let res = boolean(BooleanOp::Cut, &[plate], &tools, &BooleanOptions::default()).unwrap().shape;
    let want = 100.0 * 100.0 * 10.0 - holes as f64 * PI * r * r * 10.0 - (60.0 * 4.0 + 40.0 * 4.0 - 4.0 * 4.0) * 10.0;
    let v = res.volume().unwrap();
    assert!((v - want).abs() < 1e-6 * want, "volume {v}, want {want}");
    assert_eq!(res.count(ShapeType::Solid), 1);
    assert!(res.is_valid());
}

/// Holes straight through a plate are built directly (boolean.cpp
/// cut_through_holes; big-plate's 400 cost ~1.7 s of CPU in OCCT): the same
/// solid as a cut, each tool's side the hole's wall, its caps gone.
#[test]
fn holes_through_a_plate_built_directly() {
    let _ = set_working_scale(1000.0);
    let mm = 1e-3;
    let plate = make_box_corners(DVec3::ZERO, DVec3::new(160.0, 160.0, 10.0) * mm).unwrap();
    let r = 4.0 * mm;
    let mut tools: Vec<Shape> = Vec::new();
    for i in 0..8 {
        for j in 0..8 {
            let c = DVec3::new(10.0 + 20.0 * i as f64, 10.0 + 20.0 * j as f64, -5.0) * mm;
            tools.push(make_cylinder(&Plane::new(c, DVec3::Z, DVec3::X), r, 20.0 * mm, 2.0 * PI).unwrap());
        }
    }
    let t = std::time::Instant::now();
    let res = boolean(BooleanOp::Cut, &[plate], &tools, &BooleanOptions::default()).unwrap();
    eprintln!("64 holes in {:.1} ms", t.elapsed().as_secs_f64() * 1e3);
    let s = &res.shape;
    assert!(s.is_valid());
    let want = (160.0 * 160.0 - 64.0 * PI * 16.0) * 10.0 * 1e-9;
    assert!((s.volume().unwrap() - want).abs() < 1e-12, "{} vs {want}", s.volume().unwrap());
    assert_eq!(s.faces().len(), 6 + 64);
    for (k, tool) in tools.iter().enumerate() {
        let side = tool.faces().iter().position(|f| matches!(f.face_surface(), Ok(Surface::Cylinder { .. }))).unwrap() as u32;
        let walls = res.history.modified(k as u32 + 1, ShapeType::Face, side);
        assert_eq!(walls.len(), 1, "tool {k}: {:?}", res.history.of_input(k as u32 + 1, ShapeType::Face, side).collect::<Vec<_>>());
    }
}

/// A boss standing on a face is fused directly (boolean.cpp fuse_on_face):
/// the face gets the boss's outline as an inner loop; the same solid as the
/// boolean's. Off the face's edge it is fused as usual.
#[test]
fn a_boss_on_a_face_fused_directly() {
    let _ = set_working_scale(1000.0);
    let mm = 1e-3;
    let plate = make_box_corners(DVec3::ZERO, DVec3::new(100.0, 60.0, 10.0) * mm).unwrap();
    let boss = make_cylinder(&Plane::new(DVec3::new(30.0, 30.0, 10.0) * mm, DVec3::Z, DVec3::X), 5.0 * mm, 8.0 * mm, 2.0 * PI).unwrap();
    let t = std::time::Instant::now();
    let r = boolean(BooleanOp::Fuse, std::slice::from_ref(&plate), std::slice::from_ref(&boss), &BooleanOptions::default()).unwrap();
    eprintln!("boss in {:.2} ms", t.elapsed().as_secs_f64() * 1e3);
    assert!(r.shape.is_valid());
    let want = (100.0 * 60.0 * 10.0 + PI * 25.0 * 8.0) * 1e-9;
    assert!((r.shape.volume().unwrap() - want).abs() < 1e-13, "{}", r.shape.volume().unwrap());
    assert_eq!(r.shape.faces().len(), 6 + 2);
    let top = plate.faces().iter().position(|f| f.centroid().unwrap().z > 9.9 * mm).unwrap() as u32;
    assert_eq!(r.history.modified(0, ShapeType::Face, top).len(), 1);
    let bottom_cap = boss.faces().iter().position(|f| f.centroid().unwrap().z < 10.1 * mm && matches!(f.face_surface(), Ok(Surface::Plane(_)))).unwrap() as u32;
    assert!(r.history.is_deleted(1, ShapeType::Face, bottom_cap));
    // Over the plate's edge: the boolean's (the boss's foot is split).
    let edge = make_cylinder(&Plane::new(DVec3::new(98.0, 30.0, 10.0) * mm, DVec3::Z, DVec3::X), 5.0 * mm, 8.0 * mm, 2.0 * PI).unwrap();
    let r = boolean(BooleanOp::Fuse, &[plate], &[edge], &BooleanOptions::default()).unwrap();
    assert!(r.shape.is_valid());
    let v = r.shape.volume().unwrap();
    assert!((v - (100.0 * 60.0 * 10.0 + PI * 25.0 * 8.0) * 1e-9).abs() < 1e-12, "{v}");
}

/// A fin fused flush under a plate of 100 fins goes the local way
/// (boolean.cpp local_boolean: only the faces it reaches and their
/// neighbours through OCCT) and gives OCCT's whole-part result: the same
/// solid, faces and history (the corpus replay compares all of it).
#[test]
fn a_small_fuse_on_a_big_part_is_done_locally() {
    let _ = set_working_scale(1000.0);
    let mm = 1e-3;
    let n = 100;
    let len = (2 * n + 10) as f64;
    let plate = make_box_corners(DVec3::ZERO, DVec3::new(len, 20.0, 10.0) * mm).unwrap();
    let fins: Vec<Shape> = (0..n).map(|i| make_box_corners(DVec3::new(2.0 + 2.0 * i as f64, 0.0, 10.0) * mm, DVec3::new(3.0 + 2.0 * i as f64, 20.0, 15.0) * mm).unwrap()).collect();
    let part = boolean(BooleanOp::Fuse, &[plate], &fins, &BooleanOptions { unify: true, ..Default::default() }).unwrap().shape;
    assert!(part.count(ShapeType::Face) >= 200, "{}", part.count(ShapeType::Face));
    let fin = make_box_corners(DVec3::new(2.0, 0.0, -5.0) * mm, DVec3::new(3.0, 20.0, 0.0) * mm).unwrap();
    let local = boolean(BooleanOp::Fuse, std::slice::from_ref(&part), std::slice::from_ref(&fin), &BooleanOptions::default()).unwrap();
    assert_eq!(last_boolean_path(), "local");
    assert!(local.shape.is_valid());
    let want = (len * 20.0 * 10.0 + (n + 1) as f64 * 20.0 * 5.0) * 1e-9;
    assert!((local.shape.volume().unwrap() - want).abs() < 1e-9 * want, "{}", local.shape.volume().unwrap());
    // The whole Boolean's result, through OCCT (a fuzzy value keeps it off the local path; noshape's own
    // Boolean switched off, which would take it).
    set_rust_boolean(Some(false));
    let whole = boolean(BooleanOp::Fuse, &[part], &[fin], &BooleanOptions { fuzzy: 1e-12, ..Default::default() }).unwrap();
    set_rust_boolean(None);
    assert_eq!(last_boolean_path(), "occt");
    assert_eq!(noshape_kernel::bool_corpus::Summary::of(&local).differences(&noshape_kernel::bool_corpus::Summary::of(&whole)), Vec::<String>::new());
}

/// classify_point on a part of 200+ faces goes by rays (geom.cpp
/// RayClassifier): points inside, outside, on faces and on edges of a plate
/// with 100 fins, against the union of its boxes.
#[test]
fn points_against_a_big_part_classified_by_rays() {
    let _ = set_working_scale(1000.0);
    let mm = 1e-3;
    let n = 100;
    let len = (2 * n + 10) as f64;
    let plate = make_box_corners(DVec3::ZERO, DVec3::new(len, 20.0, 10.0) * mm).unwrap();
    let fins: Vec<Shape> = (0..n).map(|i| make_box_corners(DVec3::new(2.0 + 2.0 * i as f64, 0.0, 10.0) * mm, DVec3::new(3.0 + 2.0 * i as f64, 20.0, 15.0) * mm).unwrap()).collect();
    let part = boolean(BooleanOp::Fuse, &[plate], &fins, &BooleanOptions { unify: true, ..Default::default() }).unwrap().shape;
    assert!(part.count(ShapeType::Face) >= 200);
    // In the closed union of the boxes (mm).
    let closed = |p: DVec3| {
        let inb = |a: DVec3, b: DVec3| p.cmpge(a).all() && p.cmple(b).all();
        inb(DVec3::ZERO, DVec3::new(len, 20.0, 10.0)) || (0..n).any(|i| inb(DVec3::new(2.0 + 2.0 * i as f64, 0.0, 10.0), DVec3::new(3.0 + 2.0 * i as f64, 20.0, 15.0)))
    };
    let truth = |p: DVec3| {
        if !closed(p) {
            return PointClass::Outside;
        }
        let e = 1e-3;
        let all_in = (0..27).all(|k| closed(p + DVec3::new((k % 3) as f64 - 1.0, ((k / 3) % 3) as f64 - 1.0, (k / 9) as f64 - 1.0) * e));
        if all_in { PointClass::Inside } else { PointClass::OnBoundary }
    };
    let xs: Vec<f64> = (-2..=60).map(|k| k as f64 * 0.5).chain([len - 0.5, len, len + 0.5]).collect();
    let mut wrong = Vec::new();
    for &x in &xs {
        for y in [-1.0, 0.0, 7.3, 20.0, 21.0] {
            for z in [-1.0, 0.0, 4.1, 10.0, 12.5, 15.0, 16.0] {
                let p = DVec3::new(x, y, z);
                let got = part.classify_point(p * mm, 1e-7).unwrap();
                if got != truth(p) {
                    wrong.push(format!("{p}: {got:?}, want {:?}", truth(p)));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
}

/// The unify after a local Boolean on a part the unify found nothing in
/// looks only where the Boolean changed the part (boolean.cpp `UnifyScope`):
/// the same result as the whole unify, in fuses whose faces merge into the
/// part's big faces and whose edges merge into chains, and in cuts.
/// classify_point on a small part with a free-form face goes by rays too (OCCT's classifier took ~65 ms a point on
/// c2-hunting-knife's 14-face blade): a loft through circles of 10, 14 and 10 mm, points inside, outside and on it.
#[test]
fn points_against_a_free_form_part_classified_by_rays() {
    let _ = set_working_scale(1000.0);
    let mm = 1e-3;
    let ring = |z: f64, r: f64| make_wire(&[make_circle(DVec3::new(0.0, 0.0, z) * mm, DVec3::Z, r * mm).unwrap()]).unwrap();
    let part = loft(&[ring(0.0, 10.0), ring(10.0, 14.0), ring(20.0, 10.0)], &LoftOptions { solid: true, ..Default::default() }).unwrap().shape;
    assert!(part.faces().iter().any(|f| matches!(f.face_surface(), Ok(Surface::BSpline { .. }))));
    let mut want: Vec<(DVec3, PointClass)> = (1..20).map(|z| (DVec3::new(0.0, 0.0, z as f64), PointClass::Inside)).collect();
    want.extend([
        (DVec3::new(13.9, 0.0, 10.0), PointClass::Inside),
        (DVec3::new(0.0, -13.9, 10.0), PointClass::Inside),
        (DVec3::new(9.0, 0.0, 0.5), PointClass::Inside),
        (DVec3::new(14.1, 0.0, 10.0), PointClass::Outside),
        (DVec3::new(0.0, -14.1, 10.0), PointClass::Outside),
        (DVec3::new(9.0, 9.0, 0.5), PointClass::Outside),
        (DVec3::new(0.0, 0.0, 21.0), PointClass::Outside),
        (DVec3::new(0.0, 0.0, -1.0), PointClass::Outside),
        (DVec3::new(30.0, 0.0, 10.0), PointClass::Outside),
        (DVec3::new(0.0, 0.0, 0.0), PointClass::OnBoundary),
        (DVec3::new(3.0, 4.0, 20.0), PointClass::OnBoundary),
        (DVec3::new(14.0, 0.0, 10.0), PointClass::OnBoundary),
    ]);
    let wrong: Vec<String> = want
        .iter()
        .filter_map(|&(p, w)| {
            let got = part.classify_point(p * mm, 1e-7).unwrap();
            (got != w).then(|| format!("{p}: {got:?}, want {w:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_unify_after_a_local_boolean_matches_the_whole_one() {
    use noshape_kernel::bool_corpus::Summary;
    let _ = set_working_scale(1000.0);
    let mm = 1e-3;
    let n = 100;
    let len = (2 * n + 10) as f64;
    let plate = make_box_corners(DVec3::ZERO, DVec3::new(len, 20.0, 10.0) * mm).unwrap();
    let fins: Vec<Shape> = (0..n).map(|i| make_box_corners(DVec3::new(2.0 + 2.0 * i as f64, 0.0, 10.0) * mm, DVec3::new(3.0 + 2.0 * i as f64, 20.0, 15.0) * mm).unwrap()).collect();
    let part = boolean(BooleanOp::Fuse, &[plate], &fins, &BooleanOptions { unify: true, ..Default::default() }).unwrap().shape;
    // As the regeneration does after every Boolean: a unify, which finds
    // nothing more; the next one knows.
    let part = unify_same_domain(&part).unwrap().shape;
    let _ = unify_same_domain(&part).unwrap();
    assert_eq!(last_unify_path(), "known");
    let cases = [
        ("a fin under the plate", BooleanOp::Fuse, DVec3::new(2.0, 0.0, -5.0), DVec3::new(3.0, 20.0, 0.0)),
        ("the gap between two fins filled", BooleanOp::Fuse, DVec3::new(3.0, 0.0, 10.0), DVec3::new(4.0, 20.0, 15.0)),
        ("the plate made longer, flush", BooleanOp::Fuse, DVec3::new(len, 0.0, 0.0), DVec3::new(len + 5.0, 20.0, 10.0)),
        ("a fin on the end, flush", BooleanOp::Fuse, DVec3::new(len - 1.0, 0.0, 10.0), DVec3::new(len, 20.0, 15.0)),
        ("a notch in a fin", BooleanOp::Cut, DVec3::new(1.5, 5.0, 12.0), DVec3::new(3.5, 8.0, 16.0)),
        ("a pocket in the bottom", BooleanOp::Cut, DVec3::new(20.0, 5.0, -1.0), DVec3::new(30.0, 15.0, 4.0)),
    ];
    for (what, op, a, b) in cases {
        let tool = make_box_corners(a * mm, b * mm).unwrap();
        let r = boolean(op, std::slice::from_ref(&part), &[tool], &BooleanOptions::default()).unwrap();
        assert_eq!(last_boolean_path(), "local", "{what}");
        let scoped = unify_same_domain(&r.shape).unwrap();
        assert_eq!(last_unify_path(), "scoped", "{what}");
        let whole = unify_same_domain_whole(&r.shape).unwrap();
        assert_eq!(Summary::of(&scoped).differences(&Summary::of(&whole)), Vec::<String>::new(), "{what}");
        assert!(scoped.shape.count(ShapeType::Face) <= r.shape.count(ShapeType::Face), "{what}");
        let _ = unify_same_domain(&scoped.shape).unwrap();
        assert_eq!(last_unify_path(), "known", "{what}");
    }
}

/// The fin fused under the 400-fin plate (corpus case a2121c5b, Extrude 3 of
/// fins-400), as the regeneration runs it: the Boolean, the unify, the
/// naming's maps, `NOSHAPE_BENCH_N` times (default 20) for `perf record`.
/// NOSHAPE_BENCH_CASE=<dir>/<name>.
#[test]
#[ignore = "bench: NOSHAPE_BENCH_CASE=/root/core-scratch/bool-one/a2121c5b456e7188"]
fn local_fuse_bench() {
    let Ok(case) = std::env::var("NOSHAPE_BENCH_CASE") else { return };
    let path = std::path::Path::new(&case);
    let c = noshape_kernel::bool_corpus::load(path.parent().unwrap(), path.file_name().unwrap().to_str().unwrap()).expect("the case");
    let _ = set_working_scale(1000.0);
    let n: usize = std::env::var("NOSHAPE_BENCH_N").ok().and_then(|v| v.parse().ok()).unwrap_or(20);
    let mut ms = Vec::new();
    for _ in 0..n {
        // A fresh target each round, known to have nothing to merge (as a
        // regenerated part is).
        let target = Shape::from_brep_bytes(&c.objects[0].to_brep_bytes().unwrap()).unwrap();
        let target = unify_same_domain(&target).unwrap().shape;
        let _ = target.ancestor_map(ShapeType::Edge, ShapeType::Face).unwrap();
        let _ = target.ancestor_map(ShapeType::Vertex, ShapeType::Face).unwrap();
        // The auto scope's classification made the face boxes.
        let _ = target.classify_point(DVec3::ZERO, 1e-9);
        let t = std::time::Instant::now();
        let r = boolean(c.op, std::slice::from_ref(&target), &c.tools, &c.opts).unwrap();
        let u = unify_same_domain(&r.shape).unwrap();
        let _ = u.shape.ancestor_map(ShapeType::Edge, ShapeType::Face).unwrap();
        let _ = u.shape.ancestor_map(ShapeType::Vertex, ShapeType::Face).unwrap();
        ms.push(t.elapsed().as_secs_f64() * 1e3);
    }
    ms.sort_by(f64::total_cmp);
    eprintln!("local fuse + unify + maps: median {:.1} ms, best {:.1} ms ({} runs, path {}, unify {})", ms[ms.len() / 2], ms[0], n, last_boolean_path(), last_unify_path());
}


/// Display meshes of faces a Boolean left alone come from the kernel's mesh
/// cache (mesh.cpp `MeshSet`); only the new faces are meshed: the same
/// triangles, normals and edge polylines as meshing a fresh copy whole, for a
/// fuse (straight shared edges: partial) and a round hole (circular edges
/// shared with kept faces: meshed whole).
#[test]
fn display_meshes_of_kept_faces_are_reused() {
    let _ = set_working_scale(1000.0);
    let mm = 1e-3;
    let n = 100;
    let len = (2 * n + 10) as f64;
    let plate = make_box_corners(DVec3::ZERO, DVec3::new(len, 20.0, 10.0) * mm).unwrap();
    let fins: Vec<Shape> = (0..n).map(|i| make_box_corners(DVec3::new(2.0 + 2.0 * i as f64, 0.0, 10.0) * mm, DVec3::new(3.0 + 2.0 * i as f64, 20.0, 15.0) * mm).unwrap()).collect();
    let part = boolean(BooleanOp::Fuse, &[plate], &fins, &BooleanOptions { unify: true, ..Default::default() }).unwrap().shape;
    let part = unify_same_domain(&part).unwrap().shape;
    let (lin, ang) = (0.2 * mm, 0.3);
    let _ = tessellate(&part, lin, ang, false).unwrap();
    let fin = make_box_corners(DVec3::new(2.0, 0.0, -5.0) * mm, DVec3::new(3.0, 20.0, 0.0) * mm).unwrap();
    let hole = make_cylinder(&Plane::new(DVec3::new(50.5, 10.0, -1.0) * mm, DVec3::Z, DVec3::X), 3.0 * mm, 12.0 * mm, 2.0 * PI).unwrap();
    for (what, op, tool) in [("a fin fused under the plate", BooleanOp::Fuse, fin), ("a round hole", BooleanOp::Cut, hole)] {
        let r = boolean(op, std::slice::from_ref(&part), &[tool], &BooleanOptions::default()).unwrap().shape;
        let t = std::time::Instant::now();
        let cached = tessellate(&r, lin, ang, false).unwrap();
        let ms = t.elapsed().as_secs_f64() * 1e3;
        let fresh = Shape::from_brep_bytes(&r.to_brep_bytes().unwrap()).unwrap();
        let t = std::time::Instant::now();
        let whole = tessellate(&fresh, lin, ang, false).unwrap();
        eprintln!("{what}: {ms:.1} ms with the cache, {:.1} ms whole", t.elapsed().as_secs_f64() * 1e3);
        assert_eq!(cached.triangle_count(), whole.triangle_count(), "{what}");
        assert_eq!(cached.indices, whole.indices, "{what}");
        assert_eq!(cached.faces.len(), whole.faces.len(), "{what}");
        assert_eq!(cached.edge_points.len(), whole.edge_points.len(), "{what}");
        let near = |a: &[[f32; 3]], b: &[[f32; 3]]| a.len() == b.len() && a.iter().zip(b).all(|(p, q)| (0..3).all(|k| (p[k] - q[k]).abs() < 1e-6));
        assert!(near(&cached.positions, &whole.positions), "{what}: positions");
        assert!(near(&cached.normals, &whole.normals), "{what}: normals");
        assert!(near(&cached.edge_points, &whole.edge_points), "{what}: edge points");
    }
}

/// qa CYL-UNIFY-OPPOSITE: one circle extruded both ways from its plane, fused
/// and unified: one cylinder face over the whole length (live: 3 faces, one
/// 753.98 mm² cylinder), each half's face mapped onto it.
#[test]
fn opposite_extrudes_of_a_circle_unify_into_one_cylinder() {
    let _ = set_working_scale(1000.0);
    let mm = 1e-3;
    let c = make_circle(DVec3::new(0.0, 0.0, 5.0 * mm), DVec3::Y, 6.0 * mm).unwrap();
    let f = make_face_from_wire(&make_wire(&[c]).unwrap(), true).unwrap();
    let a = extrude(&f, DVec3::new(0.0, -10.0 * mm, 0.0)).unwrap().shape;
    let b = extrude(&f, DVec3::new(0.0, 10.0 * mm, 0.0)).unwrap().shape;
    let fused = fuse(&a, &b).unwrap().shape;
    let v = fused.volume().unwrap();
    for (what, r) in [("unify", unify_same_domain(&fused).unwrap()), ("whole", unify_same_domain_whole(&fused).unwrap())] {
        let s = &r.shape;
        let cyl: Vec<f64> = s.faces().iter().filter(|x| matches!(x.face_surface(), Ok(Surface::Cylinder { .. }))).map(|x| x.area().unwrap() * 1e6).collect();
        assert_eq!(s.count(ShapeType::Face), 3, "{what}: {cyl:?}");
        assert!(cyl.len() == 1 && (cyl[0] - 240.0 * std::f64::consts::PI).abs() < 1e-6, "{what}: {cyl:?}");
        assert!(s.is_valid() && (s.volume().unwrap() - v).abs() < 1e-9 * v, "{what}");
        let out_cyl = s.faces().iter().position(|x| matches!(x.face_surface(), Ok(Surface::Cylinder { .. }))).unwrap() as u32;
        for (i, x) in fused.faces().iter().enumerate() {
            let images = r.history.modified(0, ShapeType::Face, i as u32);
            assert_eq!(images.len(), 1, "{what}: face {i}");
            if matches!(x.face_surface(), Ok(Surface::Cylinder { .. })) {
                assert_eq!(images[0], out_cyl, "{what}: face {i}");
            }
        }
    }
}

/// A part with a curved side (a surface of linear extrusion: its curve in the mirror plane) fused with its mirror image:
/// the side and its image are one surface extruded the other way, one face after the unify (c2-hunting-knife's Mirror 1:
/// its edge strip, live one face).
#[test]
fn a_curved_side_and_its_mirror_image_unify_into_one_face() {
    let p = |x: f64, z: f64| DVec3::new(x, 0.0, z);
    let spline = make_interpolated_spline(&[p(0.0, 0.0), p(5.0, 2.0), p(10.0, 1.0), p(15.0, 4.0)], &[], false).unwrap();
    let wire = make_wire(&[spline, make_line(p(15.0, 4.0), p(15.0, 10.0)).unwrap(), make_line(p(15.0, 10.0), p(0.0, 10.0)).unwrap(), make_line(p(0.0, 10.0), p(0.0, 0.0)).unwrap()]).unwrap();
    let half = extrude(&make_face_from_wire(&wire, true).unwrap(), DVec3::new(0.0, 5.0, 0.0)).unwrap().shape;
    let image = transform(&half, &Transform::Mirror(Plane::new(DVec3::ZERO, DVec3::Y, DVec3::X)), true).unwrap().shape;
    let fused = fuse(&half, &image).unwrap().shape;
    let r = unify_same_domain(&fused).unwrap();
    let s = &r.shape;
    let curved: Vec<f64> = s.faces().iter().filter(|f| matches!(f.face_surface(), Ok(Surface::Extrusion { .. }))).map(|f| f.area().unwrap()).collect();
    let one: f64 = half.faces().iter().filter(|f| matches!(f.face_surface(), Ok(Surface::Extrusion { .. }))).map(|f| f.area().unwrap()).sum();
    // The two caps, three planes and the curved side, each once.
    assert_eq!(s.faces().len(), 6, "{curved:?}");
    assert!(curved.len() == 1 && (curved[0] - 2.0 * one).abs() < 1e-9 * one, "{curved:?} vs 2 × {one}");
    let v = 2.0 * half.volume().unwrap();
    assert!(s.is_valid() && (s.volume().unwrap() - v).abs() < 1e-9 * v);
}

/// A curved wall with two strips below it, each extruded from a piece of its edge (what two bosses' rounds running off a
/// flange leave: c2-impeller-loft's Fillet Bohrungssitz Ansaugflasch): one face with both after one unify.
#[test]
fn a_curved_side_takes_two_strips_below_it() {
    let p = |x: f64, z: f64| DVec3::new(x, 0.0, z);
    let spline = make_interpolated_spline(&[p(0.0, 0.0), p(5.0, 2.0), p(10.0, 1.0), p(15.0, 4.0)], &[], false).unwrap();
    let wire = make_wire(&[spline.clone(), make_line(p(15.0, 4.0), p(15.0, 10.0)).unwrap(), make_line(p(15.0, 10.0), p(0.0, 10.0)).unwrap(), make_line(p(0.0, 10.0), p(0.0, 0.0)).unwrap()]).unwrap();
    let half = extrude(&make_face_from_wire(&wire, true).unwrap(), DVec3::new(0.0, 5.0, 0.0)).unwrap().shape;
    let strip = |x: f64| {
        let about = make_box_corners(DVec3::new(x, -1.0, -5.0), DVec3::new(x + 3.0, 1.0, 9.0)).unwrap();
        let near = common(&spline, &about).unwrap().shape.edges().remove(0);
        extrude(&extrude(&near, DVec3::new(0.0, 0.0, 3.0)).unwrap().shape, DVec3::new(0.0, -2.0, 0.0)).unwrap().shape
    };
    let fused = boolean(BooleanOp::Fuse, std::slice::from_ref(&half), &[strip(1.0), strip(9.0)], &BooleanOptions::default()).unwrap().shape;
    let s = unify_same_domain(&fused).unwrap().shape;
    // The wall with both strips, and each strip's own top.
    let curved = |s: &Shape| s.faces().iter().filter(|f| matches!(f.face_surface(), Ok(Surface::Extrusion { direction }) if direction.y.abs() > 0.5)).count();
    assert_eq!([curved(&fused), curved(&s)], [5, 3], "of {} faces", s.faces().len());
    let v = fused.volume().unwrap();
    assert!(s.is_valid() && (s.volume().unwrap() - v).abs() < 1e-9 * v);
}

/// Three curved walls end to end, the first on the whole curve, the others each on a piece of it: one face, the last
/// one's neighbour put on the first's surface.
#[test]
fn a_curved_side_in_a_chain_of_pieces_unifies_into_one_face() {
    let p = |x: f64, z: f64| DVec3::new(x, 0.0, z);
    let spline = make_interpolated_spline(&[p(0.0, 0.0), p(5.0, 2.0), p(10.0, 1.0), p(15.0, 4.0)], &[], false).unwrap();
    let block = |low: &Shape, y: f64, dy: f64| {
        let i = low.edge_info().unwrap();
        let (a, b) = (i.start, i.end);
        let (c, d) = (p(b.x, 10.0), p(a.x, 10.0));
        let wire = make_wire(&[low.clone(), make_line(b, c).unwrap(), make_line(c, d).unwrap(), make_line(d, a).unwrap()]).unwrap();
        extrude(&make_face_from_wire(&wire, true).unwrap(), DVec3::new(0.0, dy, 0.0)).unwrap().shape.translated(DVec3::new(0.0, y, 0.0)).unwrap()
    };
    let about = make_box_corners(DVec3::new(5.0, -1.0, -5.0), DVec3::new(10.0, 1.0, 9.0)).unwrap();
    let piece = || common(&spline, &about).unwrap().shape.edges().remove(0);
    let walls = [block(&spline, 0.0, 2.0), block(&piece(), 2.0, 2.0), block(&piece(), 4.0, 3.0)];
    let fused = boolean(BooleanOp::Fuse, &walls[..1], &walls[1..], &BooleanOptions::default()).unwrap().shape;
    let s = unify_same_domain(&fused).unwrap().shape;
    let curved = |s: &Shape| s.faces().iter().filter(|f| matches!(f.face_surface(), Ok(Surface::Extrusion { .. }))).count();
    assert_eq!([curved(&fused), curved(&s)], [3, 1], "of {} faces", s.faces().len());
    let v = fused.volume().unwrap();
    assert!(s.is_valid() && (s.volume().unwrap() - v).abs() < 1e-9 * v);
}

/// The same with both halves placed by a location (their faces located, as a mirror's in a part: c2-hunting-knife's
/// Mirror 1, its edge strip in two for live's one).
#[test]
fn a_located_curved_side_and_its_mirror_image_unify_into_one_face() {
    let p = |x: f64, z: f64| DVec3::new(x, 0.0, z);
    let spline = make_interpolated_spline(&[p(0.0, 0.0), p(5.0, 2.0), p(10.0, 1.0), p(15.0, 4.0)], &[], false).unwrap();
    let wire = make_wire(&[spline, make_line(p(15.0, 4.0), p(15.0, 10.0)).unwrap(), make_line(p(15.0, 10.0), p(0.0, 10.0)).unwrap(), make_line(p(0.0, 10.0), p(0.0, 0.0)).unwrap()]).unwrap();
    let half = extrude(&make_face_from_wire(&wire, true).unwrap(), DVec3::new(0.0, 5.0, 0.0)).unwrap().shape;
    let image = transform(&half, &Transform::Mirror(Plane::new(DVec3::ZERO, DVec3::Y, DVec3::X)), true).unwrap().shape;
    let at = DVec3::new(3.0, 0.0, 7.0);
    let fused = fuse(&half.translated(at).unwrap(), &image.translated(at).unwrap()).unwrap().shape;
    let s = unify_same_domain(&fused).unwrap().shape;
    let curved: Vec<f64> = s.faces().iter().filter(|f| matches!(f.face_surface(), Ok(Surface::Extrusion { .. }))).map(|f| f.area().unwrap()).collect();
    let one: f64 = half.faces().iter().filter(|f| matches!(f.face_surface(), Ok(Surface::Extrusion { .. }))).map(|f| f.area().unwrap()).sum();
    assert_eq!(s.faces().len(), 6, "{curved:?}");
    assert!(curved.len() == 1 && (curved[0] - 2.0 * one).abs() < 1e-9 * one, "{curved:?} vs 2 × {one}");
    let v = 2.0 * half.volume().unwrap();
    assert!(s.is_valid() && (s.volume().unwrap() - v).abs() < 1e-9 * v);
}

/// A sheet placed by a location (its edges located, as a sheet metal definition sheet in a part) with a notch, cut
/// down to the notch's floor: the cut's new edges and the floor (the sheet's own, located) are one line after the
/// unify, the sheet a rectangle again (c2-sm-louver's Extrude 3: its side face stayed in three, live one).
#[test]
fn a_located_sheets_new_edge_and_its_own_on_one_line_unify() {
    let p = |x: f64, y: f64| DVec2::new(x, y);
    let pts = [p(0.0, 0.0), p(100.0, 0.0), p(100.0, 50.0), p(30.0, 50.0), p(30.0, 40.0), p(20.0, 40.0), p(20.0, 50.0), p(0.0, 50.0)];
    let segs: Vec<Segment2d> = (0..pts.len()).map(|i| Segment2d::Line { a: pts[i], b: pts[(i + 1) % pts.len()] }).collect();
    let sheet = make_face_2d(&Plane::xy(), &segs, &[]).unwrap().translated(DVec3::new(0.0, 0.0, 5.0)).unwrap();
    let tool = make_box_corners(DVec3::new(-10.0, 40.0, 0.0), DVec3::new(110.0, 60.0, 10.0)).unwrap();
    let cut_sheet = cut(&sheet, &tool).unwrap().shape;
    let u = unify_same_domain(&cut_sheet).unwrap().shape;
    // A 100 x 40 rectangle's four edges.
    assert_eq!(u.edges().len(), 4, "{} edges (cut: {})", u.edges().len(), cut_sheet.edges().len());
    assert!((u.area().unwrap() - 4000.0).abs() < 1e-9);
}

/// with_call_budget: a section that takes longer than its budget fails with
/// "section took too long" (std's collision checks in editing logic give up
/// on such a pair, qa MIRROR-HANG-402); without one it runs to the end. The
/// budget is so small that the first check of the deadline (the section's
/// progress indicator) stops it, whatever the machine's speed.
#[test]
fn a_section_under_a_call_budget_gives_up() {
    let plate = make_box_corners(DVec3::ZERO, DVec3::new(100.0, 100.0, 10.0)).unwrap();
    let mut tools = Vec::new();
    for i in 0..20 {
        for j in 0..20 {
            tools.push(make_cylinder(&Plane::new(DVec3::new(2.5 + 5.0 * i as f64, 2.5 + 5.0 * j as f64, -1.0), DVec3::Z, DVec3::X), 1.5, 12.0, 2.0 * PI).unwrap());
        }
    }
    let holes = boolean(BooleanOp::Cut, &[plate], &tools, &BooleanOptions::default()).unwrap().shape;
    let tilted = make_box_corners(DVec3::new(-10.0, -10.0, 4.0), DVec3::new(110.0, 110.0, 6.0)).unwrap();
    let tilted = tilted.transformed(&Transform::Rotate { origin: DVec3::new(50.0, 50.0, 5.0), axis: DVec3::new(1.0, 1.0, 0.0), angle: 0.05 }).unwrap();
    let t = std::time::Instant::now();
    let r = with_call_budget(1e-9, || section(&holes, &tilted));
    let e = r.err().map(|e| e.to_string()).unwrap_or_default();
    assert!(e.contains("took too long"), "{e:?} after {:?}", t.elapsed());
    let s = section(&holes, &tilted).unwrap().shape;
    assert!(s.count(ShapeType::Edge) > 400);
}

/// with_section_work: a section's bound is a count of work, not time: the same count on every run, also with every core
/// busy, so a check that gives up answers alike on a fast and a busy machine (core's DRAFT-NONDETERMINISTIC sweep: the
/// FeatureScript host's faces_cross answered by the CPU's speed). One step fewer than it takes fails, as many succeed.
#[test]
fn a_sections_work_bound_answers_alike_at_any_speed() {
    let plate = make_box_corners(DVec3::ZERO, DVec3::new(50.0, 50.0, 10.0)).unwrap();
    let mut tools = Vec::new();
    for i in 0..6 {
        for j in 0..6 {
            tools.push(make_cylinder(&Plane::new(DVec3::new(4.0 + 8.0 * i as f64, 4.0 + 8.0 * j as f64, -1.0), DVec3::Z, DVec3::X), 2.0, 12.0, 2.0 * PI).unwrap());
        }
    }
    let holes = boolean(BooleanOp::Cut, &[plate], &tools, &BooleanOptions::default()).unwrap().shape;
    let tilted = make_box_corners(DVec3::new(-10.0, -10.0, 4.0), DVec3::new(60.0, 60.0, 6.0)).unwrap();
    let tilted = tilted.transformed(&Transform::Rotate { origin: DVec3::new(25.0, 25.0, 5.0), axis: DVec3::new(1.0, 1.0, 0.0), angle: 0.05 }).unwrap();
    let run = |steps: u64| {
        let r = with_section_work(steps, || section(&holes, &tilted)).map(|r| r.shape.count(ShapeType::Edge)).map_err(|e| e.to_string());
        (r, last_section_work())
    };
    let (edges, used) = run(u64::MAX);
    assert!(edges.as_ref().is_ok_and(|n| *n > 40) && used > 0, "{edges:?} in {used} steps");
    // Every core busy while it runs again: the same steps.
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let spinners: Vec<_> = (0..std::thread::available_parallelism().map_or(4, |n| n.get()))
        .map(|_| {
            let stop = stop.clone();
            std::thread::spawn(move || {
                let mut x = 0u64;
                while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                    x = std::hint::black_box(x.wrapping_mul(6364136223846793005).wrapping_add(1));
                }
            })
        })
        .collect();
    let busy = run(u64::MAX);
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    spinners.into_iter().for_each(|t| t.join().unwrap());
    assert_eq!(busy, (edges.clone(), used));
    let short = run(used - 1).0;
    assert!(short.as_ref().is_err_and(|e| e.contains("took too much work")), "{short:?}");
    assert_eq!(run(used), (edges, used));
}

/// with_blend_budget: a fillet longer than its budget fails with "fillet took
/// too long" on every platform (off Linux the budget is a deadline OCCT patch
/// 0007's hook stops the fillet builder at; BUDGET-OFF-LINUX), and without a
/// short budget it builds. The budget is so small that the hook's first
/// check stops it, whatever the machine's speed.
#[test]
fn a_fillet_under_a_short_budget_gives_up() {
    let plate = make_box_corners(DVec3::ZERO, DVec3::new(100.0, 100.0, 10.0)).unwrap();
    let mut tools = Vec::new();
    for i in 0..10 {
        for j in 0..10 {
            tools.push(make_cylinder(&Plane::new(DVec3::new(5.0 + 10.0 * i as f64, 5.0 + 10.0 * j as f64, -1.0), DVec3::Z, DVec3::X), 3.0, 12.0, 2.0 * PI).unwrap());
        }
    }
    let plate = boolean(BooleanOp::Cut, &[plate], &tools, &BooleanOptions::default()).unwrap().shape;
    // The holes' top circles.
    let edges: Vec<Shape> = plate.edges().into_iter().filter(|e| e.edge_info().is_ok_and(|i| matches!(i.curve, Curve::Circle { .. }) && e.point_at(i.first_param).is_ok_and(|p| p.z > 9.9))).collect();
    assert_eq!(edges.len(), 100);
    // (OCCT's fillet: noshape's own takes these rims without a budget.)
    set_rust_blend(Some(false));
    let t = std::time::Instant::now();
    let r = with_blend_budget(1e-9, || fillet(&plate, &edges, 1.0));
    set_rust_blend(None);
    let e = r.err().map(|e| e.to_string()).unwrap_or_default();
    assert!(e.contains("took too long"), "{e:?} after {:?}", t.elapsed());
    let full = fillet(&plate, &edges, 1.0).unwrap().shape;
    assert_eq!(full.count(ShapeType::Solid), 1);
    // In one feature's budget scope, a budget run out stops the rest: the same fillet without a short budget, as a
    // fallback would try it, fails at once; and the scope says so (core's determinism sweep, docs/TESTS.md "Budgets").
    set_rust_blend(Some(false));
    let (after, spent) = with_budget_scope(|| {
        let first = with_blend_budget(1e-9, || fillet(&plate, &edges, 1.0));
        assert!(first.is_err());
        fillet(&plate, &edges, 1.0)
    });
    set_rust_blend(None);
    assert!(spent);
    assert!(after.err().is_some_and(|e| e.to_string().contains("took too long")));
    let (again, spent) = with_budget_scope(|| fillet(&plate, &edges, 1.0));
    assert!(!spent && again.is_ok());
}

/// A solid turned inside out (its faces' normals pointing in: a negative volume) is told from one that isn't.
#[test]
fn an_inside_out_solid_is_told() {
    let b = make_box_corners(DVec3::ZERO, DVec3::new(10.0, 20.0, 30.0)).unwrap();
    assert!(!b.has_inside_out_solid());
    assert!(b.reversed().unwrap().has_inside_out_solid());
    let c = make_cylinder(&Plane::xy(), 5.0, 10.0, std::f64::consts::TAU).unwrap();
    assert!(!c.has_inside_out_solid());
    assert!(c.reversed().unwrap().has_inside_out_solid());
}

/// A part that is inside out is turned round before a split (OCCT left the wall loose in it, uncut).
#[test]
fn a_splits_inside_out_pieces_are_turned_round() {
    let b = make_box_corners(DVec3::ZERO, DVec3::new(10.0, 20.0, 30.0)).unwrap().reversed().unwrap();
    // (A wall that bends, so that OCCT's splitter makes them.)
    let wall = make_cylinder(&Plane::xy(), 12.0, 40.0, std::f64::consts::TAU).unwrap().translated(DVec3::new(0.0, 0.0, -5.0)).unwrap();
    let side = wall.faces().into_iter().find(|f| f.face_plane().unwrap().is_none()).unwrap();
    let pieces = noshape_kernel::split(&[b], &[side], &Default::default()).unwrap().shape.solids();
    let volumes: Vec<f64> = pieces.iter().map(|p| p.volume().unwrap()).collect();
    assert!(volumes.len() == 2 && volumes.iter().all(|v| *v > 0.0) && (volumes.iter().sum::<f64>() - 6000.0).abs() < 1e-6, "{volumes:?}");
}

/// c2-rings-loft's ring after Extrude 5, the engraving's faces only (the ring's seam taken off them by the unify): the
/// engraving's edges left in pieces where the seam was, B-splines and ellipses, are one edge each, no vertex there
/// (live 335 edges and 206 vertices on the ring, 7 more of each on ours).
#[test]
fn an_engravings_edges_split_where_a_seam_was_show_whole() {
    let s = read_brep(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/topology/rings-loft-engraving.brep")).unwrap();
    let t = s.shown_topology().unwrap();
    assert_eq!((t.edge_count(), t.vertices.iter().filter(|v| **v).count()), (83, 54));
}

/// A tube sheet with a hole across its seam (c2-surf-workshop-cpcurves' Delete face 2: a split tube's half, the face
/// alone): the hole's two pieces OCCT ends at the seam are one edge, no vertex there, as live (1/3/2 there, here 1/3/0).
#[test]
fn a_sheets_hole_across_its_seam_shows_one_edge() {
    let tube = make_cylinder(&Plane::xy(), 10.0, 20.0, 2.0 * PI).unwrap();
    let wall = tube.faces().into_iter().find(|f| matches!(f.face_surface(), Ok(Surface::Cylinder { .. }))).unwrap();
    let pin = make_cylinder(&Plane::new(DVec3::new(0.0, 0.0, 10.0), DVec3::X, DVec3::Y), 3.0, 15.0, 2.0 * PI).unwrap();
    let s = boolean(BooleanOp::Cut, &[wall], &[pin], &BooleanOptions::default()).unwrap().shape;
    let t = s.shown_topology().unwrap();
    assert_eq!((s.faces().len(), t.edge_count(), t.vertex_count()), (1, 3, 0));
}

/// c2-surf-workshop-cpcurves' Thicken 1: a thickened tube's flat ends are rings, the cut each keeps where the sheet's seam
/// was (one face along both its sides) no edge, as live (4/4/0).
#[test]
fn a_thickened_tubes_end_rings_show_no_cut() {
    let tube = make_cylinder(&Plane::xy(), 10.0, 20.0, 2.0 * PI).unwrap();
    let wall = tube.faces().into_iter().find(|f| matches!(f.face_surface(), Ok(Surface::Cylinder { .. }))).unwrap();
    let s = thicken(&wall, 1.0, 0.0).unwrap().shape;
    let t = s.shown_topology().unwrap();
    assert_eq!((s.faces().len(), t.edge_count(), t.vertex_count()), (4, 4, 0));
}

/// c2-surf-workshop-cpcurves' Thicken 1, Part 3: a tube cut off below a V, its seam meeting one arc of the V; the
/// thickened wall's side along that arc, cut where the seam was, is one face with one edge each side, as live (5/8/4).
#[test]
fn a_thickened_walls_side_shows_no_cut_where_the_seam_was() {
    let mut s = make_cylinder(&Plane::xy(), 10.0, 20.0, 2.0 * PI).unwrap();
    for slope in [0.2, -0.2] {
        let n = DVec3::new(-slope, 0.0, 1.0).normalize();
        let pieces = split_by_plane(&s, &Plane::from_normal(DVec3::new(0.0, 0.0, 4.0), n)).unwrap().shape.solids();
        s = pieces.into_iter().max_by(|a, b| a.centroid().unwrap().z.total_cmp(&b.centroid().unwrap().z)).unwrap();
    }
    let wall = s.faces().into_iter().find(|f| matches!(f.face_surface(), Ok(Surface::Cylinder { .. }))).unwrap();
    let t = thicken(&wall, 1.0, 0.0).unwrap().shape.shown_topology().unwrap();
    assert_eq!((t.face_count(), t.edge_count(), t.vertex_count()), (5, 8, 4));
}

/// c2-parting-line-draft-parting-line's Split 3, its TOP part: the sections between the parting extrusion and each draft
/// face, three B-spline pieces with no seam between two faces neither periodic nor analytic, keep their vertices as live
/// (13/34/24; joined as if a seam had been there, 13/30/20).
#[test]
fn sections_between_faces_with_no_seam_keep_their_vertices() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/topology/parting-line-split3-top.brep.zst");
    let bytes = zstd::decode_all(std::fs::File::open(path).unwrap()).unwrap();
    let s = Shape::from_brep_bytes(&bytes).unwrap();
    let t = s.shown_topology().unwrap();
    assert_eq!((s.faces().len(), t.edge_count(), t.vertex_count()), (13, 34, 24));
}

/// Round holes in a lofted face (live rims52-1227's part): OCCT's walk of a rim starts beside the hole's seam and closes
/// with a straight piece 0.02 to 0.18 mm long; each rim is one edge on both faces, no vertex shown, as live's 52.
/// (CUT-HOLE-RIM-TWO-EDGES.)
#[test]
fn round_holes_in_a_lofted_face_have_rims_of_one_edge() {
    let ring = |&(x, a, b): &(f64, f64, f64)| -> Vec<DVec3> {
        let on = |v: f64, r: f64| r * v.abs().powf(2.0 / 2.4).copysign(v);
        (0..80).map(|i| PI + 2.0 * PI * i as f64 / 80.0).map(|t| DVec3::new(x, on(t.cos(), a), on(t.sin(), b)) * 1e-3).collect()
    };
    let rings: Vec<Vec<DVec3>> = [(-70.0, 34.0, 22.0), (-25.0, 40.0, 27.0), (25.0, 39.0, 26.0), (70.0, 32.0, 20.0)].iter().map(ring).collect();
    let starts: Vec<DVec3> = rings.iter().map(|r| r[0]).collect();
    let wires: Vec<Shape> = rings.iter().map(|r| make_wire(&[make_interpolated_spline(r, &[], true).unwrap()]).unwrap()).collect();
    let mut part = loft_tool(&wires, false, &starts, true).unwrap().shape;
    let before = part.shown_topology().unwrap();
    let (n0, e0, v0) = (part.faces().len(), before.edge_count(), before.vertex_count());
    let holes = [(0.0, 4.5), (-9.0, 4.5), (0.0, -13.5), (0.0, -4.5), (9.0, -4.5), (18.0, -4.5), (18.0, 4.5), (36.0, 4.5), (54.0, -13.5)];
    for (i, &(x, y)) in holes.iter().enumerate() {
        let foot = DVec3::new(x, y, 17.0) * 1e-3;
        let pin = make_cylinder(&Plane::new(foot, DVec3::Z, DVec3::NEG_X), 3e-3, 23e-3, 2.0 * PI).unwrap();
        let taken = common(&part, &pin).unwrap().shape.volume().unwrap();
        let cut = cut(&part, &pin).unwrap().shape;
        let lost = part.volume().unwrap() - cut.volume().unwrap();
        assert!((lost - taken).abs() < 1e-13, "hole {i}: {lost} m3 gone, {taken} in the pin");
        let t = cut.shown_topology().unwrap();
        assert_eq!((cut.faces().len(), t.edge_count(), t.vertex_count()), (n0 + 2 * i + 2, e0 + 2 * i + 2, v0), "hole {i}");
        assert!(cut.is_valid() && cut.open_edges().unwrap() == 0, "hole {i}");
        let near = |p: DVec3| ((p.x - foot.x).hypot(p.y - foot.y) - 3e-3).abs();
        let rim = |e: &Shape| e.bounding_box(true).is_ok_and(|b| b.min.z > 17.5e-3 && near(DVec3::new(b.max.x, foot.y, 0.0)) < 1e-5);
        let rims: Vec<Shape> = cut.edges().into_iter().filter(|e| rim(e)).collect();
        assert_eq!(rims.len(), 1, "hole {i}");
        let info = rims[0].edge_info().unwrap();
        let at = |k: i32| info.first_param + (info.last_param - info.first_param) * k as f64 / 4000.0;
        let off = (0..=4000).map(|k| near(rims[0].point_at(at(k)).unwrap())).fold(0.0, f64::max);
        assert!(off < 1e-8, "hole {i}: the rim {off} m off its wall");
        part = cut;
    }
}

/// c2-impeller-loft's Loft Gehäuse: its end's sketch circle split into three arcs, one curve, between the loft's side and
/// the end's plane with no seam: three edges and their vertices, as live (4/10/8).
#[test]
fn a_sketch_circles_arcs_between_two_faces_stay_apart() {
    let s = read_brep(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/topology/impeller-loft-housing.brep")).unwrap();
    let t = s.shown_topology().unwrap();
    assert_eq!((s.faces().len(), t.edge_count(), t.vertex_count()), (4, 10, 8));
}

/// c2-parting-line-draft-parting-line's Rib 1, fused into BOTTOM and unified: BOTTOM's side walls' parting edges, each
/// in two at BOTTOM's own vertex away from the ribs, stay two; at the rib's corner on the base (the Boolean's vertex)
/// an 8.338 mm and a 0.224 mm line 3.2e-5 rad apart are one, as live (73/214/144; before, 73/213/143).
#[test]
fn a_fuses_unify_joins_edges_only_at_the_booleans_vertices() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/topology/parting-line-rib1.brep.zst");
    let inputs = Shape::from_brep_bytes(&zstd::decode_all(std::fs::File::open(path).unwrap()).unwrap()).unwrap();
    let [objects, tools] = inputs.children().try_into().unwrap();
    let r = boolean(BooleanOp::Fuse, &objects.children(), &tools.children(), &BooleanOptions::default()).unwrap();
    let u = unify_same_domain(&r.shape).unwrap().shape;
    assert!(u.is_valid());
    assert_eq!(counts(&u), (73, 214, 144));
}

fn counts(s: &Shape) -> (usize, usize, usize) {
    (s.count(ShapeType::Face), s.count(ShapeType::Edge), s.count(ShapeType::Vertex))
}

/// Two 10 mm cubes side by side, the second moved by `d` (z, or y), fused and unified, as live's opBoolean UNION
/// (live/bool/q-union-merge): their tops (fronts) two faces for d from 0.5 um (live's down to 0.1 um, OCCT's tolerance), the step faces between
/// them gone up to 10 um (Parasolid's 1e-5 m), there from 20 um.
#[test]
fn a_step_up_to_ten_microns_between_two_fused_blocks_is_gone() {
    let _ = set_working_scale(1000.0);
    let mm = 1e-3;
    let a = make_box_corners(DVec3::ZERO, DVec3::splat(10.0) * mm).unwrap();
    for (axis, along) in [("z", DVec3::Z), ("y", DVec3::Y)] {
        for (um, want) in [(0.5, (8, 18, 12)), (2.0, (8, 18, 12)), (10.0, (8, 18, 12)), (20.0, (10, 24, 16))] {
            let o = along * um * 1e-6;
            let b = make_box_corners(DVec3::new(10.0, 0.0, 0.0) * mm + o, DVec3::new(20.0, 10.0, 10.0) * mm + o).unwrap();
            let u = unify_same_domain(&fuse(&a, &b).unwrap().shape).unwrap().shape;
            assert_eq!(counts(&u), want, "{axis} {um} um");
            let v = 2000.0 * mm * mm * mm;
            assert!(u.is_valid() && (u.volume().unwrap() - v).abs() < 1e-6 * v, "{axis} {um} um");
        }
    }
}

/// Only a step's face goes: the walls of a foil up to 10 um thick (they stand between two faces that face away from each
/// other) and the floor of a slot as narrow (its walls face each other) stay, and with them the volume.
#[test]
fn a_foils_walls_and_a_narrow_slots_floor_stay() {
    let _ = set_working_scale(1000.0);
    let b = |lo: [f64; 3], hi: [f64; 3]| make_box_corners(DVec3::from(lo) * 1e-3, DVec3::from(hi) * 1e-3).unwrap();
    let block = b([0.0; 3], [40.0, 40.0, 20.0]);
    for um in [1.0, 5.0, 10.0, 50.0] {
        let foil = common(&block, &b([10.0, 10.0, 10.0], [60.0, 30.0, 10.0 + um * 1e-3])).unwrap().shape;
        let v = 600.0 * um * 1e-3 * 1e-9;
        assert_eq!(counts(&foil), (6, 12, 8), "foil {um} um");
        assert!(foil.is_valid() && (foil.volume().unwrap() - v).abs() < 1e-3 * v, "foil {um} um: {} of {v}", foil.volume().unwrap());
    }
    for um in [5.0, 10.0, 50.0] {
        let cut = boolean(BooleanOp::Cut, std::slice::from_ref(&block), &[b([-1.0, 20.0, 10.0], [41.0, 20.0 + um * 1e-3, 21.0])], &BooleanOptions::default()).unwrap().shape;
        assert_eq!(counts(&cut), (10, 24, 16), "slot {um} um");
        assert!(cut.is_valid(), "slot {um} um");
    }
}

/// A step only partly under 10 um stays (asm-isaac-ball a04711's Extrude 4: live keeps a 0.05 mm² face 1 to 110 um
/// wide): the second block's top rising from 1 um over the first's at y = 0 to 110 um at y = 10 mm.
#[test]
fn a_step_wider_than_ten_microns_somewhere_stays() {
    let _ = set_working_scale(1000.0);
    let mm = 1e-3;
    let a = make_box_corners(DVec3::ZERO, DVec3::splat(10.0) * mm).unwrap();
    let p = |y: f64, z: f64| DVec2::new(y, z) * mm;
    let pts = [p(0.0, 0.0), p(10.0, 0.0), p(10.0, 10.110), p(0.0, 10.001)];
    let segs: Vec<Segment2d> = (0..4).map(|i| Segment2d::Line { a: pts[i], b: pts[(i + 1) % 4] }).collect();
    let side = make_face_2d(&Plane::new(DVec3::new(10.0, 0.0, 0.0) * mm, DVec3::X, DVec3::Y), &segs, &[]).unwrap();
    let b = extrude(&side, DVec3::X * 10.0 * mm).unwrap().shape;
    let u = unify_same_domain(&fuse(&a, &b).unwrap().shape).unwrap().shape;
    let step: Vec<f64> = u.faces().iter().filter(|f| f.centroid().and_then(|c| f.normal_at_point(c)).is_ok_and(|n| n.x.abs() > 0.999) && f.centroid().is_ok_and(|c| (c.x - 10.0 * mm).abs() < 1e-9)).map(|f| f.area().unwrap() / (mm * mm)).collect();
    assert!(step.len() == 1 && (step[0] - 0.555).abs() < 1e-3, "{step:?}");
    assert!(u.is_valid());
}

/// Two blocks fused, each with an r 1 mm hole, the holes' axes 5 um apart (c2-gamma-imported's Boolean 2): where they
/// meet, the two crescents between their circles (5 um wide at most) are gone, as live's (one circle there), both
/// together: the hole's two cylinders then meet edge to edge. (NOSHAPE_BOOL_KEEP_STRIPS=1 keeps them: 10 faces.)
#[test]
fn crescents_where_two_holes_meet_five_microns_off_centre_are_gone() {
    let _ = set_working_scale(1000.0);
    let mm = 1e-3;
    // (Each hole's seam through a point where the circles cross: each crescent two edges between those points, the
    // second's new edge's curve on its cylinder a turn away until moved.)
    let (e, h) = (0.005, (1.0f64 - 0.0025 * 0.0025).sqrt());
    let block = |z: f64, x: f64, seam: DVec3| {
        let b = make_box_corners(DVec3::new(0.0, 0.0, z) * mm, DVec3::new(10.0, 10.0, z + 5.0) * mm).unwrap();
        let hole = make_cylinder(&Plane::new(DVec3::new(x, 5.0, z - 1.0) * mm, DVec3::Z, seam.normalize()), 1.0 * mm, 7.0 * mm, 2.0 * PI).unwrap();
        boolean(BooleanOp::Cut, &[b], &[hole], &BooleanOptions::default()).unwrap().shape
    };
    let (a, b) = (block(0.0, 5.0, DVec3::new(e / 2.0, h, 0.0)), block(5.0, 5.0 + e, DVec3::new(-e / 2.0, h, 0.0)));
    let u = unify_same_domain(&fuse(&a, &b).unwrap().shape).unwrap().shape;
    let keep = std::env::var_os("NOSHAPE_BOOL_KEEP_STRIPS").is_some();
    let v = (1000.0 - 10.0 * PI) * mm * mm * mm;
    assert_eq!(u.count(ShapeType::Face), if keep { 10 } else { 8 });
    assert!(u.is_valid() && (u.volume().unwrap() - v).abs() < 1e-6 * v, "{}", u.volume().unwrap());
}

/// A block with a 12 mm round fused with a box whose top runs 20 um past the round's tangent line (c2-gamma-imported's
/// Boolean 2): the 20 um of the round's circle on the side, 1.7e-8 m off the top's line, joins it as one straight
/// edge, as live's (no vertex where the round begins).
#[test]
fn a_round_twenty_microns_under_a_flat_top_joins_its_line() {
    let _ = set_working_scale(1000.0);
    let mm = 1e-3;
    let p = |x: f64, y: f64| DVec2::new(x, y) * mm;
    let segs = [
        Segment2d::Line { a: p(-52.0, -30.0), b: p(12.0, -30.0) },
        Segment2d::Line { a: p(12.0, -30.0), b: p(12.0, -12.0) },
        Segment2d::Arc { center: p(0.0, -12.0), radius: 12.0 * mm, start_angle: 0.0, end_angle: PI / 2.0 },
        Segment2d::Line { a: p(0.0, 0.0), b: p(-52.0, 0.0) },
        Segment2d::Line { a: p(-52.0, 0.0), b: p(-52.0, -30.0) },
    ];
    let side = make_face_2d(&Plane::xy(), &segs, &[]).unwrap();
    let a = extrude(&side, DVec3::Z * 10.0 * mm).unwrap().shape;
    let b = make_box_corners(DVec3::new(-52.0, -5.0, 0.0) * mm, DVec3::new(0.02, 0.0, 10.0) * mm).unwrap();
    let u = unify_same_domain(&fuse(&a, &b).unwrap().shape).unwrap().shape;
    let at_tangent: Vec<DVec3> = u.vertices().iter().filter_map(|v| v.vertex_point().ok()).filter(|q| q.x.abs() < 0.1 * mm && q.y.abs() < 1e-3 * mm).collect();
    assert!(at_tangent.iter().all(|q| q.x > 0.01 * mm), "{at_tangent:?}");
    assert!(u.is_valid());
}

/// Two blocks with one 4 mm round stacked and fused, the upper one 1e-12 m off (as c2-gamma-imported's Boolean 2):
/// the unified part has no vertex left between them, the round's lines on the side faces one edge each, as live's (USD
/// joins lines only within 1e-12 rad of the chain's chord).
#[test]
fn stacked_rounded_blocks_unify_as_one_block() {
    let _ = set_working_scale(1000.0);
    let mm = 1e-3;
    let p = |x: f64, y: f64| DVec2::new(x, y) * mm;
    let profile = |x0: f64, reversed: bool| {
        let mut segs = vec![
            Segment2d::Line { a: p(x0, 0.0), b: p(10.0, 0.0) },
            Segment2d::Line { a: p(10.0, 0.0), b: p(10.0, 6.0) },
            Segment2d::Arc3 { a: p(10.0, 6.0), mid: p(6.0 + 4.0 * 0.5f64.sqrt(), 6.0 + 4.0 * 0.5f64.sqrt()), b: p(6.0, 10.0) },
            Segment2d::Line { a: p(6.0, 10.0), b: p(x0, 10.0) },
            Segment2d::Line { a: p(x0, 10.0), b: p(x0, 0.0) },
        ];
        if reversed {
            segs.reverse();
            for s in segs.iter_mut() {
                *s = match *s {
                    Segment2d::Line { a, b } => Segment2d::Line { a: b, b: a },
                    Segment2d::Arc3 { a, mid, b } => Segment2d::Arc3 { a: b, mid, b: a },
                    ref x => x.clone(),
                };
            }
        }
        segs
    };
    // (The upper block 1e-12 m off in x and y: its lines 5e-10 rad off the lower's chord, past OCCT's 1e-12 rad.)
    let block = |z0: f64, x0: f64, reversed: bool, d: f64| {
        let side = make_face_2d(&Plane::new(DVec3::new(d, d, z0) * mm, DVec3::Z, DVec3::X), &profile(x0, reversed), &[]).unwrap();
        extrude(&side, DVec3::Z * 2.0 * mm).unwrap().shape
    };
    let mut bad = Vec::new();
    for (x0, reversed, mirrored, swapped) in (0..16).map(|k| (if k & 1 == 0 { 0.0 } else { 5.0 }, k & 2 != 0, k & 4 != 0, k & 8 != 0)) {
        let low = block(0.0, 0.0, false, 0.0);
        let up = if mirrored { block(0.0, x0, reversed, 1e-9).transformed(&Transform::Mirror(Plane::new(DVec3::new(0.0, 0.0, 2.0) * mm, DVec3::Z, DVec3::X))).unwrap() } else { block(2.0, x0, reversed, 1e-9) };
        let f = if swapped { fuse(&up, &low) } else { fuse(&low, &up) }.unwrap().shape;
        let u = unify_same_domain(&f).unwrap().shape;
        // (The round's lines and the side at x 10 have no vertex at z 2; a narrower upper block's step meets them only at x 5.)
        let middle: Vec<DVec3> = u.vertices().iter().filter_map(|v| v.vertex_point().ok()).filter(|q| (q.z - 2.0 * mm).abs() < 1e-6 * mm && q.x > 5.5 * mm).collect();
        if !middle.is_empty() || !u.is_valid() {
            bad.push(format!("x0 {x0} reversed {reversed} mirrored {mirrored} swapped {swapped}: {middle:?} valid {}", u.is_valid()));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// A circular pattern's tools (one shape placed at each step: group_disjoint checks the first one against the rest):
/// overlapping neighbours stay apart, neighbours apart share a group, and the cut is the one with each tool copied.
#[test]
fn a_patterns_tools_group_as_their_copies_do() {
    let blank = make_cylinder(&Plane::new(DVec3::ZERO, DVec3::Z, DVec3::X), 20.0, 10.0, 2.0 * PI).unwrap();
    // (12 steps of 30 degrees: at r 15 they are 7.8 apart, so 12 wide teeth overlap their neighbours and 4 wide don't.)
    for width in [12.0, 4.0] {
        let tooth = make_box_corners(DVec3::new(15.0, -width / 2.0, -1.0), DVec3::new(25.0, width / 2.0, 11.0)).unwrap();
        let at = |k: usize, copy: bool| transform(&tooth, &Transform::Rotate { origin: DVec3::ZERO, axis: DVec3::Z, angle: PI * k as f64 / 6.0 }, copy).unwrap().shape;
        let placed: Vec<Shape> = (0..12).map(|k| at(k, false)).collect();
        let copies: Vec<Shape> = (0..12).map(|k| at(k, true)).collect();
        set_rust_boolean(Some(false));
        let a = boolean(BooleanOp::Cut, std::slice::from_ref(&blank), &placed, &BooleanOptions::default()).unwrap().shape;
        let b = boolean(BooleanOp::Cut, std::slice::from_ref(&blank), &copies, &BooleanOptions::default()).unwrap().shape;
        set_rust_boolean(None);
        assert!(a.is_valid() && b.is_valid(), "width {width}");
        let (va, vb) = (a.volume().unwrap(), b.volume().unwrap());
        assert!((va - vb).abs() < 1e-9 * vb, "width {width}: {va} vs {vb}");
        assert_eq!(counts(&a), counts(&b), "width {width}");
    }
}

/// 16 pins of two stacked cylinders, the upper one mirrored (its frame left-handed) or turned a quarter turn (its
/// circles' vertices elsewhere), fused to a plate: the model's unify gives each pin's wall one face, as one-piece pins
/// (its groups merged in one pass over the part, not a pass each: c2-wire-clip-imported's Boolean 2).
#[test]
fn stacked_pins_unify_as_one_piece_pins() {
    let plate = make_box_corners(DVec3::ZERO, DVec3::new(100.0, 100.0, 5.0)).unwrap();
    let (r, n) = (4.0, 4);
    let pins = |split: bool| {
        let mut tools: Vec<Shape> = Vec::new();
        for i in 0..n {
            for j in 0..n {
                let c = DVec3::new(20.0 + 20.0 * i as f64, 20.0 + 20.0 * j as f64, 4.0);
                if !split {
                    tools.push(make_cylinder(&Plane::new(c, DVec3::Z, DVec3::X), r, 21.0, 2.0 * PI).unwrap());
                    continue;
                }
                tools.push(make_cylinder(&Plane::new(c, DVec3::Z, DVec3::X), r, 11.0, 2.0 * PI).unwrap());
                let top = c + DVec3::new(0.0, 0.0, 11.0);
                if (i + j) % 2 == 1 {
                    tools.push(make_cylinder(&Plane::new(top, DVec3::Z, DVec3::Y), r, 10.0, 2.0 * PI).unwrap());
                    continue;
                }
                let upper = make_cylinder(&Plane::new(top, DVec3::Z, DVec3::X), r, 10.0, 2.0 * PI).unwrap();
                tools.push(upper.transformed(&Transform::Mirror(Plane::new(c, DVec3::Y, DVec3::X))).unwrap());
            }
        }
        let fused = boolean(BooleanOp::Fuse, std::slice::from_ref(&plate), &tools, &BooleanOptions::default()).unwrap().shape;
        unify_same_domain(&fused).unwrap().shape
    };
    let (split, whole) = (pins(true), pins(false));
    assert!(split.is_valid(), "unified invalid");
    let counts = |s: &Shape| (s.count(ShapeType::Face), s.count(ShapeType::Edge), s.count(ShapeType::Vertex));
    assert_eq!(counts(&split), counts(&whole));
    assert_eq!(split.count(ShapeType::Face), 6 + 2 * n * n);
    let want = 100.0 * 100.0 * 5.0 + (n * n) as f64 * PI * r * r * 20.0;
    let v = split.volume().unwrap();
    assert!((v - want).abs() <= 1e-9 * want, "volume {v} against {want}");
}
