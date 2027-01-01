//! noshape's own display mesher (crates/brep `mesh`, cpp/mesh_rust.cpp) against BRepMesh: the same shapes
//! meshed with it (faces it takes) and without it (a copy: new faces, so the mesh cache has none) give the same
//! faces (area, bounds, turned like the normals), the same edge polylines and a watertight mesh.
use noshape_kernel::*;
use std::collections::HashMap;
use std::f64::consts::TAU;

const MM: f64 = 1e-3;

fn mesh(s: &Shape, rust: bool) -> Tessellation {
    set_rust_mesh(rust);
    // The display's angle-based deflections (display.rs display_deflection).
    let t = tessellate(s, s.bounding_box(false).unwrap().diagonal(), 2.0 * TAU / 144.0, true).unwrap();
    set_rust_mesh(true);
    t
}

fn p(q: [f32; 3]) -> DVec3 {
    DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64)
}

/// Per face: area (along the vertex normals), bounds.
fn faces(t: &Tessellation) -> Vec<(f64, DVec3, DVec3)> {
    t.faces
        .iter()
        .map(|r| {
            let tris = &t.indices[r.first_index as usize..(r.first_index + r.index_count) as usize];
            let mut area = 0.0;
            for c in tris.chunks(3) {
                let (a, b, cc) = (p(t.positions[c[0] as usize]), p(t.positions[c[1] as usize]), p(t.positions[c[2] as usize]));
                let n = (b - a).cross(cc - a);
                let normal = p(t.normals[c[0] as usize]);
                // Turned like the normals.
                assert!(n.dot(normal) >= 0.0, "a triangle against its normal");
                area += n.length() / 2.0;
            }
            let pts = &t.positions[r.first_vertex as usize..(r.first_vertex + r.vertex_count) as usize];
            let lo = pts.iter().fold(DVec3::splat(f64::MAX), |m, &q| m.min(p(q)));
            let hi = pts.iter().fold(DVec3::splat(f64::MIN), |m, &q| m.max(p(q)));
            (area, lo, hi)
        })
        .collect()
}

fn assert_watertight(m: &Tessellation) {
    let mut id: HashMap<[u32; 3], u32> = HashMap::new();
    let weld: Vec<u32> = m
        .positions
        .iter()
        .map(|q| {
            let n = id.len() as u32;
            *id.entry(q.map(f32::to_bits)).or_insert(n)
        })
        .collect();
    let mut edges: HashMap<(u32, u32), i32> = HashMap::new();
    for t in m.indices.chunks(3) {
        for k in 0..3 {
            let (a, b) = (weld[t[k] as usize], weld[t[(k + 1) % 3] as usize]);
            *edges.entry((a.min(b), a.max(b))).or_insert(0) += 1;
        }
    }
    let open = edges.values().filter(|&&n| n != 2).count();
    assert_eq!(open, 0, "{open} of {} edges not shared by two triangles", edges.len());
}

/// Normals (PSUI-CONE-SHADING, a cone's tip shaded as a blob): every node's normal is the face's own outward
/// one there and BRepMesh's at the same point (an apex's nodes, the same point three times or more, aside:
/// theirs differ by side line); every triangle's vertex normals are within 7° of the face's normal at its middle
/// (an apex's too: one axial normal there was 59° off a 31° cone's).
fn assert_normals(s: &Shape, rust: &Tessellation, occt: &Tessellation) {
    assert_normals_with(s, rust, occt, true);
}

/// [`assert_normals`], the triangles' part only if `triangles`.
fn assert_normals_with(s: &Shape, rust: &Tessellation, occt: &Tessellation, triangles: bool) {
    let faces = s.faces();
    let nodes = |t: &Tessellation, i: usize| -> Vec<([u32; 3], DVec3, DVec3)> {
        let r = &t.faces[i];
        (r.first_vertex..r.first_vertex + r.vertex_count).map(|k| (t.positions[k as usize].map(f32::to_bits), p(t.positions[k as usize]), p(t.normals[k as usize]).normalize())).collect()
    };
    for (i, f) in faces.iter().enumerate() {
        let (ours, theirs) = (nodes(rust, i), nodes(occt, i));
        let mut count: HashMap<[u32; 3], usize> = HashMap::new();
        for (b, _, _) in &ours {
            *count.entry(*b).or_insert(0) += 1;
        }
        let at: HashMap<[u32; 3], DVec3> = theirs.iter().map(|(b, _, n)| (*b, *n)).collect();
        for (b, q, n) in ours.iter().filter(|(b, _, _)| count[b] < 3) {
            // (None at an apex itself.)
            let Ok(exact) = f.normal_at_point(*q) else { continue };
            assert!(n.dot(exact) > 1.0 - 1e-5, "face {i}: the normal at {q} is {:.3}° off the surface's", n.angle_between(exact).to_degrees());
            // (Where BRepMesh's is the surface's: at a sphere's pole its own is turned round.)
            if let Some(m) = at.get(b).filter(|m| m.dot(exact) > 1.0 - 1e-5) {
                assert!(n.dot(*m) > 1.0 - 1e-5, "face {i}: the normal at {q} is {:.3}° off BRepMesh's", n.angle_between(*m).to_degrees());
            }
        }
        if !triangles {
            continue;
        }
        let r = &rust.faces[i];
        for c in rust.indices[r.first_index as usize..(r.first_index + r.index_count) as usize].chunks(3) {
            let mid = c.iter().map(|&k| p(rust.positions[k as usize])).sum::<DVec3>() / 3.0;
            let Ok(exact) = f.normal_at_point(mid) else { continue };
            for &k in c {
                let n = p(rust.normals[k as usize]).normalize();
                assert!(n.angle_between(exact) < 7f64.to_radians(), "face {i}: a triangle's normal at {} is {:.1}° off the surface's at its middle", p(rust.positions[k as usize]), n.angle_between(exact).to_degrees());
            }
        }
    }
}

/// `s` meshed both ways: the same faces and edges, watertight; returns how many faces the Rust mesher took.
fn same_as_brepmesh(s: &Shape) -> usize {
    let rust = mesh(s, true);
    let copy = transform(s, &Transform::Translate(DVec3::ZERO), true).unwrap().shape;
    let occt = mesh(&copy, false);
    assert_eq!(occt.rust_faces, 0);
    assert_eq!(rust.faces.len(), occt.faces.len());
    let tol = s.bounding_box(false).unwrap().diagonal() * 1e-6;
    for (i, (a, b)) in faces(&rust).into_iter().zip(faces(&occt)).enumerate() {
        // Within the polygons' own error: a 144-gon's area is 1 − 8e-5 of its circle's (BRepMesh triangulates a
        // cone between the same rims a little differently); a sphere's is short in both directions, each up to
        // (π / 144)² ≈ 5e-4 between its rows (BRepMesh's 7.4e-4 under, ours 4e-4).
        assert!((a.0 - b.0).abs() <= 1e-3 * b.0.max(MM * MM), "face {i}: area {} against BRepMesh's {}", a.0, b.0);
        // Its rows where BRepMesh has none, a doubly curved face's extremes differ by up to a polygon's sag (the
        // sphere's equator: ours on it, BRepMesh's 4.6e-4 of the radius inside).
        let btol = tol.max(1e-3 * (b.2 - b.1).max_element());
        assert!((a.1 - b.1).abs().max_element() <= btol && (a.2 - b.2).abs().max_element() <= btol, "face {i}: bounds {:?} {:?} against {:?} {:?}", a.1, a.2, b.1, b.2);
    }
    assert_eq!(rust.edges.len(), occt.edges.len());
    for i in 0..rust.edges.len() {
        let (a, b) = (rust.edge_polyline(i), occt.edge_polyline(i));
        assert_eq!(a.len(), b.len(), "edge {i}: points");
        assert!(a.iter().zip(b).all(|(x, y)| (p(*x) - p(*y)).length() <= tol), "edge {i}: points differ");
    }
    assert_watertight(&rust);
    assert_normals(s, &rust, &occt);
    rust.rust_faces
}

/// A plate with 1 mm fins across it, fused and unified (the fin plate in small): planes and lines only.
fn fins(n: usize) -> Shape {
    let len = (2 * n + 4) as f64;
    let base = make_box_corners(DVec3::ZERO, DVec3::new(len, 20.0, 5.0) * MM).unwrap();
    let tools: Vec<Shape> = (0..n).map(|i| make_box_corners(DVec3::new(2.0 + 2.0 * i as f64, 0.0, 5.0) * MM, DVec3::new(3.0 + 2.0 * i as f64, 20.0, 9.0) * MM).unwrap()).collect();
    boolean(BooleanOp::Fuse, &[base], &tools, &BooleanOptions { unify: true, ..Default::default() }).unwrap().shape
}

#[test]
fn planes_bounded_by_lines_mesh_as_brepmesh_meshes_them() {
    let s = fins(30);
    let n = s.faces().len();
    assert_eq!(same_as_brepmesh(&s), n, "every face of the fin plate");
}

#[test]
fn holes_mesh_as_brepmesh_meshes_them() {
    // A plate with four through holes: planes with circles, cylinders with seams.
    let plate = make_box_corners(DVec3::ZERO, DVec3::new(40.0, 20.0, 5.0) * MM).unwrap();
    let holes: Vec<Shape> = (0..4).map(|i| make_cylinder(&Plane::new(DVec3::new(5.0 + 10.0 * i as f64, 10.0, -1.0) * MM, DVec3::Z, DVec3::X), 2.0 * MM, 7.0 * MM, TAU).unwrap()).collect();
    let s = boolean(BooleanOp::Cut, &[plate], &holes, &BooleanOptions::default()).unwrap().shape;
    assert_eq!(same_as_brepmesh(&s), s.faces().len(), "every face");
}

#[test]
fn a_countersink_meshes_as_brepmesh_meshes_it() {
    // A hole with a 90° countersink: a cone between two circles.
    let plate = make_box_corners(DVec3::new(-10.0, -10.0, 0.0) * MM, DVec3::new(10.0, 10.0, 5.0) * MM).unwrap();
    let hole = make_cylinder(&Plane::new(DVec3::new(0.0, 0.0, -1.0) * MM, DVec3::Z, DVec3::X), 2.0 * MM, 7.0 * MM, TAU).unwrap();
    let sink = make_cone(&Plane::new(DVec3::new(0.0, 0.0, 3.0) * MM, DVec3::Z, DVec3::X), 1.0 * MM, 4.0 * MM, 3.0 * MM, TAU).unwrap();
    let s = boolean(BooleanOp::Cut, &[plate], &[hole, sink], &BooleanOptions::default()).unwrap().shape;
    assert_eq!(same_as_brepmesh(&s), s.faces().len(), "every face");
}

#[test]
fn fillets_round_a_boss_mesh_as_brepmesh_meshes_them() {
    // A boss on a plate, its foot and its top edge filleted: a concave and a convex torus between the plate, the
    // boss's side and its top.
    let plate = make_box_corners(DVec3::new(-10.0, -10.0, 0.0) * MM, DVec3::new(10.0, 10.0, 5.0) * MM).unwrap();
    let boss = make_cylinder(&Plane::new(DVec3::new(0.0, 0.0, 5.0) * MM, DVec3::Z, DVec3::X), 4.0 * MM, 4.0 * MM, TAU).unwrap();
    let s = boolean(BooleanOp::Fuse, &[plate], &[boss], &BooleanOptions { unify: true, ..Default::default() }).unwrap().shape;
    let round: Vec<Shape> = s.edges().into_iter().filter(|e| e.edge_info().is_ok_and(|i| i.closed && !i.degenerated && i.start.z > 4.9 * MM)).collect();
    assert_eq!(round.len(), 2);
    let s = fillet(&s, &round, 1.0 * MM).unwrap().shape;
    assert_eq!(same_as_brepmesh(&s), s.faces().len(), "every face");
}

#[test]
fn a_big_bodys_mesh_copied_out_in_parallel_is_brepmeshs() {
    // Three filleted bosses on a plate: over 20k nodes, so the bridge copies the faces' meshes out in groups on
    // threads (mesh_bridge.rs); the same faces, edges and normals as BRepMesh's, watertight.
    let plate = make_box_corners(DVec3::new(-30.0, -10.0, 0.0) * MM, DVec3::new(30.0, 10.0, 5.0) * MM).unwrap();
    let bosses: Vec<Shape> = [-18.0, 0.0, 18.0].iter().map(|&x| make_cylinder(&Plane::new(DVec3::new(x, 0.0, 5.0) * MM, DVec3::Z, DVec3::X), 4.0 * MM, 4.0 * MM, TAU).unwrap()).collect();
    let s = boolean(BooleanOp::Fuse, &[plate], &bosses, &BooleanOptions { unify: true, ..Default::default() }).unwrap().shape;
    let round: Vec<Shape> = s.edges().into_iter().filter(|e| e.edge_info().is_ok_and(|i| i.closed && !i.degenerated && i.start.z > 4.9 * MM)).collect();
    assert_eq!(round.len(), 6);
    let s = fillet(&s, &round, 1.0 * MM).unwrap().shape;
    assert!(mesh(&s, true).positions.len() >= 20_000, "the parallel copy");
    assert_eq!(same_as_brepmesh(&s), s.faces().len(), "every face");
}

#[test]
fn a_cone_to_its_apex_and_a_sphere_mesh_as_brepmesh_meshes_them() {
    // An apex and two poles: degenerate edges, one node each.
    let cone = make_cone(&Plane::new(DVec3::ZERO, DVec3::Z, DVec3::X), 3.0 * MM, 0.0, 5.0 * MM, TAU).unwrap();
    assert_eq!(same_as_brepmesh(&cone), cone.faces().len(), "the cone and its base");
    let ball = make_sphere(&Plane::new(DVec3::ZERO, DVec3::Z, DVec3::X), 4.0 * MM, TAU).unwrap();
    assert_eq!(same_as_brepmesh(&ball), 1, "the sphere");
}

#[test]
fn a_hole_drilled_on_a_slant_meshes_here_with_its_elliptical_rims() {
    // A hole drilled at an angle: its rims are ellipses, BRepMesh's until they were edges here too (cf-o-ring-generator's
    // seven rings each had one: 1.3 s of BRepMesh in its 1.5 s); now every face is ours, within BRepMesh's area,
    // watertight.
    let plate = make_box_corners(DVec3::ZERO, DVec3::new(40.0, 20.0, 5.0) * MM).unwrap();
    let axis = DVec3::new(0.3, 0.0, 1.0).normalize();
    let hole = make_cylinder(&Plane::new(DVec3::new(20.0, 10.0, -5.0) * MM, axis, DVec3::Y), 2.0 * MM, 15.0 * MM, TAU).unwrap();
    let s = boolean(BooleanOp::Cut, &[plate], &[hole], &BooleanOptions::default()).unwrap().shape;
    assert!(s.sub_shapes(ShapeType::Edge).iter().any(|e| matches!(e.edge_curve(), Ok(Curve::Ellipse { .. }))), "an elliptical rim");
    assert_hose_meshes_here(&s);
}

#[test]
fn a_patterns_instances_share_one_mesh() {
    // A body and a moved instance of it (the same faces at another place).
    let s = fins(5);
    let moved = transform(&s, &Transform::Translate(DVec3::new(0.0, 30.0, 0.0) * MM), false).unwrap().shape;
    let both = Shape::compound(&[s.clone(), moved]);
    assert_eq!(same_as_brepmesh(&both), 2 * s.faces().len());
}

/// This thread's CPU time in ms (Linux; 0 elsewhere): the bench's measure on a busy machine.
fn cpu_ms() -> f64 {
    std::fs::read_to_string("/proc/thread-self/schedstat").ok().and_then(|s| s.split_whitespace().next()?.parse::<f64>().ok()).unwrap_or(0.0) / 1e6
}

/// The 400-fin plate's display mesh, ours against BRepMesh (fresh copies, so the mesh cache serves nothing,
/// with their maps made, as a regenerated part has them): median of 5 each, wall and CPU time. `cargo test --release -p noshape-kernel --test all rust_mesh::bench -- --ignored --nocapture`;
/// NOSHAPE_BENCH_OURS=1: ours only, 40 copies (under `perf record`).
#[test]
#[ignore = "bench"]
fn bench_fin_plate_display_mesh() {
    let s = fins(400);
    let median = |mut v: Vec<f64>| {
        v.sort_by(|a, b| a.total_cmp(b));
        v[v.len() / 2]
    };
    let times = |rust: bool| {
        let (wall, cpu): (Vec<f64>, Vec<f64>) = (0..5)
            .map(|_| {
                let copy = transform(&s, &Transform::Translate(DVec3::ZERO), true).unwrap().shape;
                // Its maps, as the regeneration's naming leaves them on a part.
                let _ = copy.ancestor_map(ShapeType::Edge, ShapeType::Face).unwrap();
                let (t, c) = (std::time::Instant::now(), cpu_ms());
                kernel_profile_mark("before");
                let m = mesh(&copy, rust);
                kernel_profile_mark(if rust { "ours" } else { "BRepMesh" });
                assert_eq!(m.rust_faces > 0, rust);
                (t.elapsed().as_secs_f64() * 1e3, cpu_ms() - c)
            })
            .unzip();
        (median(wall), median(cpu))
    };
    if std::env::var_os("NOSHAPE_BENCH_OURS").is_some() {
        // Ours only, many rounds on one set of copies' worth of work (under `perf record`).
        let copies: Vec<Shape> = (0..40).map(|_| transform(&s, &Transform::Translate(DVec3::ZERO), true).unwrap().shape).collect();
        for c in &copies {
            let _ = c.ancestor_map(ShapeType::Edge, ShapeType::Face).unwrap();
        }
        // A profiler attaches here (`perf record -p`), past the setup.
        eprintln!("fin plate: meshing in 1 s");
        std::thread::sleep(std::time::Duration::from_secs(1));
        let t = std::time::Instant::now();
        for c in &copies {
            mesh(c, true);
        }
        eprintln!("fin plate, ours: {:.1} ms each", t.elapsed().as_secs_f64() * 1e3 / 40.0);
        return;
    }
    let (ours, occt) = (times(true), times(false));
    eprintln!(
        "fin plate ({} faces) display mesh: ours {:.1} ms (CPU {:.1}), BRepMesh {:.1} ms (CPU {:.1}): {:.1}× ({:.1}× CPU)",
        s.faces().len(),
        ours.0,
        ours.1,
        occt.0,
        occt.1,
        occt.0 / ours.0,
        occt.1 / ours.1
    );
}

/// The fin plate's display mesh by step (the kernel profile, wall time) over three fresh copies: for
/// tools/tiers/perf.sh, which can't pass the environment. `cargo test --release -p noshape-kernel --test all
/// rust_mesh::bench_profile_fin -- --ignored --nocapture --test-threads=1` (alone: the profile switch is read once).
#[test]
#[ignore = "bench"]
fn bench_profile_fin_plate_display_mesh() {
    // SAFETY: set before any kernel call of this test process (run alone), read by the kernel once.
    unsafe { std::env::set_var("NOSHAPE_KERNEL_PROFILE", "1") };
    let s = fins(400);
    let copies: Vec<Shape> = (0..3).map(|_| transform(&s, &Transform::Translate(DVec3::ZERO), true).unwrap().shape).collect();
    for c in &copies {
        let _ = c.ancestor_map(ShapeType::Edge, ShapeType::Face).unwrap();
    }
    kernel_profile_mark("");
    let t = std::time::Instant::now();
    for c in &copies {
        mesh(c, true);
    }
    eprintln!("fin plate, ours: {:.1} ms each (profiled)", t.elapsed().as_secs_f64() * 1e3 / 3.0);
    kernel_profile_mark("ours, three copies");
}

/// This process's CPU time in ms, its threads' that ended included (Linux, 10 ms ticks; 0 elsewhere).
fn process_cpu_ms() -> f64 {
    std::fs::read_to_string("/proc/self/stat").ok().and_then(|s| {
        let f: Vec<&str> = s.rsplit_once(')')?.1.split_whitespace().collect();
        Some((f.get(11)?.parse::<f64>().ok()? + f.get(12)?.parse::<f64>().ok()?) * 10.0)
    }).unwrap_or(0.0)
}

/// The filleted boss (live-30's bosses: two tori of ~5000 nodes and their neighbours) meshed 40 times each way,
/// fresh copies: wall and process CPU per mesh, all threads counted. `cargo test --release -p noshape-kernel
/// --test all rust_mesh::bench_filleted -- --ignored --nocapture`; NOSHAPE_BENCH_OURS=1: ours only, ten rounds
/// (under `perf record`).
#[test]
#[ignore = "bench"]
fn bench_filleted_boss_display_mesh() {
    let plate = make_box_corners(DVec3::new(-10.0, -10.0, 0.0) * MM, DVec3::new(10.0, 10.0, 5.0) * MM).unwrap();
    let boss = make_cylinder(&Plane::new(DVec3::new(0.0, 0.0, 5.0) * MM, DVec3::Z, DVec3::X), 4.0 * MM, 4.0 * MM, TAU).unwrap();
    let s = boolean(BooleanOp::Fuse, &[plate], &[boss], &BooleanOptions { unify: true, ..Default::default() }).unwrap().shape;
    let round: Vec<Shape> = s.edges().into_iter().filter(|e| e.edge_info().is_ok_and(|i| i.closed && !i.degenerated && i.start.z > 4.9 * MM)).collect();
    let s = fillet(&s, &round, 1.0 * MM).unwrap().shape;
    let times = |rust: bool| {
        let copies: Vec<Shape> = (0..40).map(|_| transform(&s, &Transform::Translate(DVec3::ZERO), true).unwrap().shape).collect();
        let (t, c) = (std::time::Instant::now(), process_cpu_ms());
        let nodes: usize = copies.iter().map(|copy| mesh(copy, rust).positions.len()).sum();
        (t.elapsed().as_secs_f64() * 1e3 / 40.0, (process_cpu_ms() - c) / 40.0, nodes / 40)
    };
    if std::env::var_os("NOSHAPE_BENCH_OURS").is_some() {
        for _ in 0..10 {
            times(true);
        }
        return;
    }
    let (ours, occt) = (times(true), times(false));
    eprintln!("filleted boss ({} nodes) display mesh: ours {:.2} ms (CPU {:.2}), BRepMesh {:.2} ms (CPU {:.2}): {:.1}× ({:.1}× CPU)", ours.2, ours.0, ours.1, occt.0, occt.1, occt.0 / ours.0, occt.1 / ours.1);
}

/// A big shape's box (its faces boxed in parallel, kernel geom.cpp) is the box of its faces, each boxed alone.
#[test]
fn a_big_shapes_box_is_its_faces_boxes() {
    let s = fins(80);
    assert!(s.faces().len() >= 256, "the parallel path");
    let b = s.bounding_box(false).unwrap();
    let (mut lo, mut hi) = (DVec3::splat(f64::MAX), DVec3::splat(f64::MIN));
    for f in s.faces() {
        let fb = f.bounding_box(false).unwrap();
        lo = lo.min(fb.min);
        hi = hi.max(fb.max);
    }
    // Within the faces' tolerance gaps (one box keeps the largest gap all round).
    assert!((b.min - lo).abs().max_element() < 1e-6 && (b.max - hi).abs().max_element() < 1e-6, "{b:?} against {lo} {hi}");
}

#[test]
fn a_lofts_bspline_sides_mesh_here_within_brepmeshs_area() {
    // Three squares lofted smooth: four B-spline sides (no seam) between B-spline edges, and the two square caps.
    // Its B-spline edges are split here (not as BRepMesh splits them), so the faces and their area against
    // BRepMesh's, not the polylines.
    let square = |z: f64, h: f64| make_polyline(&[DVec3::new(-h, -h, z) * MM, DVec3::new(h, -h, z) * MM, DVec3::new(h, h, z) * MM, DVec3::new(-h, h, z) * MM], true).unwrap();
    let s = loft(&[square(0.0, 10.0), square(15.0, 6.0), square(30.0, 10.0)], &LoftOptions { solid: true, ..Default::default() }).unwrap().shape;
    assert_eq!(s.faces().len(), 6);
    let rust = mesh(&s, true);
    let copy = transform(&s, &Transform::Translate(DVec3::ZERO), true).unwrap().shape;
    let occt = mesh(&copy, false);
    assert_eq!(rust.rust_faces, 6, "every face");
    for (i, (a, b)) in faces(&rust).into_iter().zip(faces(&occt)).enumerate() {
        assert!((a.0 - b.0).abs() <= 2e-3 * b.0, "face {i}: area {} against BRepMesh's {}", a.0, b.0);
    }
    assert_watertight(&rust);
    assert_normals(&s, &rust, &occt);
}

/// A tiny face BRepMesh meshes is shaded by its own normals, as the same face ten times as large is: OCCT finds none on a
/// face under about 0.3 mm and gave +z all over (a solder joint shaded flat, its steep triangles turned inside out).
#[test]
fn a_tiny_lofts_sides_from_brepmesh_keep_their_normals() {
    let square = |z: f64, h: f64| make_polyline(&[DVec3::new(-h, -h, z) * MM, DVec3::new(h, -h, z) * MM, DVec3::new(h, h, z) * MM, DVec3::new(-h, h, z) * MM], true).unwrap();
    for size in [0.1, 0.01] {
        let s = loft(&[square(0.0, 10.0 * size), square(15.0 * size, 6.0 * size), square(30.0 * size, 10.0 * size)], &LoftOptions { solid: true, ..Default::default() }).unwrap().shape;
        let t = mesh(&s, false);
        assert_eq!(t.rust_faces, 0, "BRepMesh's");
        for c in t.indices.chunks(3) {
            let [a, b, d] = [c[0], c[1], c[2]].map(|i| p(t.positions[i as usize]));
            let n = (b - a).cross(d - a).normalize();
            for &i in c {
                let off = p(t.normals[i as usize]).angle_between(n).to_degrees();
                assert!(off < 20.0, "size {size}: a normal {off:.0} degrees off its triangle");
            }
        }
    }
}

/// A patch whose middle runs back over itself (as a loft's side does where its rounded corners pass each other): the normal
/// turns over there in no length, which no step however short follows. It took 442,036 triangles.
#[test]
fn a_bspline_face_folded_back_over_itself_meshes_with_few_triangles() {
    let patch = |middle: [f64; 4]| {
        let flat = [0.0, 10.0 / 3.0, 20.0 / 3.0, 10.0];
        let poles = (0..4).flat_map(|i| [(flat[i], 0.0), (middle[i], 6.0), (flat[i], 0.0)].into_iter().enumerate().map(|(j, (x, z))| DVec3::new(x, 5.0 * j as f64, z) * MM)).collect();
        let (u_knots, v_knots) = ([[0.0; 4], [1.0; 4]].concat(), [[0.0; 3], [1.0; 3]].concat());
        let data = BSplineSurfaceData { poles, nu: 4, nv: 3, weights: None, u_knots, v_knots, u_degree: 3, v_degree: 2, u_periodic: false, v_periodic: false };
        let t = mesh(&make_bspline_surface(&data, &[], false).unwrap(), true);
        assert_eq!(t.rust_faces, 1, "meshed here");
        t.indices.len() / 3
    };
    let folded = patch([0.0, 25.0, -15.0, 10.0]);
    assert!(folded <= 100_000, "{folded} triangles");
}

#[test]
fn a_bspline_tube_with_a_seam_meshes_here_within_brepmeshs_area() {
    // A wavy tube, periodic round u (a Displacement map wrapped round a cylinder): one face with a seam, its two
    // uses at the u range's ends.
    let (n, rows) = (12, 6);
    let mut poles = Vec::new();
    for i in 0..n + 3 {
        for j in 0..rows {
            let a = TAU * (i % n) as f64 / n as f64;
            let r = (10.0 + if (i % n + j) % 2 == 0 { 0.6 } else { 0.0 }) * MM;
            poles.push(DVec3::new(r * a.cos(), r * a.sin(), 6.0 * j as f64 * MM));
        }
    }
    let tube = BSplineSurfaceData {
        poles,
        nu: n + 3,
        nv: rows,
        weights: None,
        u_knots: (0..n + 3 + 4).map(|k| (k as f64 - 3.0) / n as f64).collect(),
        v_knots: [0.0; 4].into_iter().chain([1.0 / 3.0, 2.0 / 3.0]).chain([1.0; 4]).collect(),
        u_degree: 3,
        v_degree: 3,
        u_periodic: true,
        v_periodic: false,
    };
    let s = make_bspline_surface(&tube, &[], false).unwrap();
    assert_eq!((s.count(ShapeType::Face), s.count(ShapeType::Edge)), (1, 3), "one face with a seam");
    let rust = mesh(&s, true);
    let copy = transform(&s, &Transform::Translate(DVec3::ZERO), true).unwrap().shape;
    let occt = mesh(&copy, false);
    assert_eq!(rust.rust_faces, 1, "meshed here");
    let (a, b) = (faces(&rust)[0].0, faces(&occt)[0].0);
    assert!((a - b).abs() <= 2e-3 * b, "area {a} against BRepMesh's {b}");
    assert_normals(&s, &rust, &occt);
}

/// A hose as cf-hose-routing's: a Ø12 circle swept along a fit spline, solid or `hollow` (a Ø10 bore swept along the
/// same path taken out).
fn hose(hollow: bool) -> Shape {
    let pts = [DVec3::new(0.0, 0.0, 0.0), DVec3::new(40.0, 10.0, 5.0), DVec3::new(80.0, -10.0, 30.0), DVec3::new(120.0, 20.0, 40.0), DVec3::new(160.0, 0.0, 20.0)].map(|q| q * MM);
    let path = make_interpolated_spline(&pts, &[], false).unwrap();
    let swept = |r: f64| sweep(&make_circle(pts[0], (pts[1] - pts[0]).normalize(), r * MM).unwrap(), &path, &SweepOptions { with_correction: true, ..Default::default() }).unwrap().shape;
    let tube = swept(6.0);
    if hollow { cut(&tube, &swept(5.0)).unwrap().shape } else { tube }
}

/// [`hose`] meshed here entirely, within BRepMesh's area per face, watertight, its nodes' normals the surface's.
fn assert_hose_meshes_here(s: &Shape) {
    let n = s.faces().len();
    let rust = mesh(s, true);
    let copy = transform(s, &Transform::Translate(DVec3::ZERO), true).unwrap().shape;
    let occt = mesh(&copy, false);
    assert_eq!(rust.rust_faces, n, "every face meshed here");
    for (i, (a, b)) in faces(&rust).into_iter().zip(faces(&occt)).enumerate() {
        assert!((a.0 - b.0).abs() <= 2e-3 * b.0, "face {i}: area {} against BRepMesh's {}", a.0, b.0);
    }
    assert_watertight(&rust);
    // The nodes' normals (a triangle's middle can find its foot on the wall's far side: BRepMesh's own mesh is 92°
    // off by that check).
    assert_normals_with(s, &rust, &occt, false);
}

#[test]
fn a_hose_swept_along_a_spline_meshes_here_within_brepmeshs_area() {
    // cf-hose-routing's hoses (BRepMesh took 2-6 s each): the wall, a B-spline closed round u with a seam, walked its
    // seam at one end of the u range and its rim on from there towards the other (the rim came out a period apart),
    // its rim's first nodes all found at the seam, its seam split into nodes nanometres apart near a crease (the
    // triangulation failed): now all meshed here.
    assert_hose_meshes_here(&hose(false));
}

/// Our mesh of a B-spline-bounded shape no denser than BRepMesh's at the same deflections: each B-spline edge split
/// into steps as long as they fit (once cut short by 0.7 at a time: 18 % more nodes on NIST's threads, as many more
/// triangles), and the faces' triangles no more than BRepMesh's.
#[test]
fn a_hoses_mesh_is_no_denser_than_brepmeshs() {
    let s = hose(false);
    let rust = mesh(&s, true);
    let copy = transform(&s, &Transform::Translate(DVec3::ZERO), true).unwrap().shape;
    let occt = mesh(&copy, false);
    let points = |t: &Tessellation| (0..t.edges.len()).map(|i| t.edge_polyline(i).len()).sum::<usize>();
    let tris = |t: &Tessellation| t.indices.len() / 3;
    eprintln!("hose: edge points ours {} BRepMesh {}, triangles ours {} BRepMesh {}", points(&rust), points(&occt), tris(&rust), tris(&occt));
    assert!(points(&rust) <= points(&occt), "edge points: ours {} against BRepMesh's {}", points(&rust), points(&occt));
    assert!(tris(&rust) <= tris(&occt), "triangles: ours {} against BRepMesh's {}", tris(&rust), tris(&occt));
}

#[test]
#[ignore = "T2: the hollow hose (~1 min in a debug build, BRepMesh's side)"]
fn a_hollow_hose_meshes_here_within_brepmeshs_area() {
    assert_hose_meshes_here(&hose(true));
}

/// A Ø50 × 60 cylinder's round top replaced by an `n` × `n` template over its parameters, moved 0..1 mm along its
/// normal by a leather-like pattern (a Displacement map's): the wall's top rim follows the bumps.
fn displaced_top(n: usize) -> Shape {
    let cyl = make_cylinder(&Plane::xy(), 25.0 * MM, 60.0 * MM, TAU).unwrap();
    let top = cyl.faces().into_iter().find(|f| f.is_planar() && (f.centroid().unwrap().z - 60.0 * MM).abs() < 1e-9).unwrap();
    let [u0, u1, v0, v1] = top.uv_bounds().unwrap();
    let mut poles = Vec::with_capacity(n * n);
    for i in 0..n {
        for j in 0..n {
            let (u, v) = (u0 + (u1 - u0) * i as f64 / (n - 1) as f64, v0 + (v1 - v0) * j as f64 / (n - 1) as f64);
            // (A deterministic speckle: two incommensurate waves and a hashed jitter.)
            let h = ((i * 7919 + j * 104729) % 1000) as f64 / 1000.0;
            let d = 0.5 + 0.25 * ((0.37 * i as f64).sin() * (0.23 * j as f64).cos()) + 0.25 * (h - 0.5);
            poles.push(top.point_at_uv(u, v).unwrap() + top.normal_at_uv(u, v).unwrap() * d * MM);
        }
    }
    let knots: Vec<f64> = (0..n + 6).map(|i| ((i as f64 - 5.0) / (n as f64 - 5.0)).clamp(0.0, 1.0)).collect();
    let data = BSplineSurfaceData { poles, nu: n, nv: n, weights: None, u_knots: knots.clone(), v_knots: knots, u_degree: 5, v_degree: 5, u_periodic: false, v_periodic: false };
    let t = make_bspline_surface(&data, &[], false).unwrap().faces().remove(0);
    replace_face_mapped(&cyl, &top, &t).unwrap()
}

#[test]
#[ignore = "T2 probe: NOSHAPE_DISPLACED_TOP_N"]
fn displaced_top_probe() {
    let n: usize = std::env::var("NOSHAPE_DISPLACED_TOP_N").ok().and_then(|v| v.parse().ok()).unwrap_or(128);
    // (NOSHAPE_DISPLACED_TOP_BREP: a dumped part instead.)
    let s = match std::env::var("NOSHAPE_DISPLACED_TOP_BREP") {
        Ok(p) => read_brep(std::path::Path::new(&p)).unwrap(),
        Err(_) => displaced_top(n),
    };
    let t0 = std::time::Instant::now();
    let rust = mesh(&s, true);
    println!("DTOP n {n}: rust took {} of {} faces in {:.2?}", rust.rust_faces, s.count(ShapeType::Face), t0.elapsed());
    let copy = transform(&s, &Transform::Translate(DVec3::ZERO), true).unwrap().shape;
    let occt = mesh(&copy, false);
    for (who, t) in [("rust", &rust), ("occt", &occt)] {
        for (fi, r) in t.faces.iter().enumerate() {
            let tris = &t.indices[r.first_index as usize..(r.first_index + r.index_count) as usize];
            let (mut bad, mut worst) = (0, 0.0f64);
            for c in tris.chunks(3) {
                let (a, b, cc) = (p(t.positions[c[0] as usize]), p(t.positions[c[1] as usize]), p(t.positions[c[2] as usize]));
                let nn = (b - a).cross(cc - a);
                if nn.dot(p(t.normals[c[0] as usize])) < 0.0 {
                    bad += 1;
                    worst = worst.max(nn.length() / 2.0);
                }
            }
            println!("DTOP {who} face {fi}: {} triangles, {bad} against their normal (largest {worst:e} m²)", tris.len() / 3);
        }
    }
}

/// DISPLACEMENT-MAP's top case (its wall's rim follows the bumps): every face meshed here (BRepMesh's own mesh of the
/// bumpy top has triangles turned against the surface), each turned like its normals, its area the face's within
/// 2e-3, watertight.
#[test]
fn a_displaced_top_and_its_wall_mesh_here() {
    let s = displaced_top(256);
    let rust = mesh(&s, true);
    assert_eq!(rust.rust_faces, 3, "meshed here");
    for (i, (m, f)) in faces(&rust).into_iter().zip(s.faces()).enumerate() {
        let a = f.area().unwrap();
        assert!((m.0 - a).abs() <= 2e-3 * a, "face {i}: mesh area {} against the face's {a}", m.0);
    }
    assert_watertight(&rust);
}

/// RELEASE-BUILD-FILLET-HANG: a fuzz part's degenerate faces (boxes kilometres wide) go to BRepMesh, whose frontier walk
/// in a GCC 13 build of OCCT (CI's, the releases') went round for ever: the document never opened. OCCT patch 0022
/// gives a face's walk 2 s, then that face fails; the rest of the part is meshed.
#[test]
fn a_degenerate_face_doesnt_hold_the_display_mesh() {
    let s = read_brep(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/mesh/fuzz4539-degenerate.brep")).unwrap();
    let m = tessellate(&s, s.bounding_box(false).unwrap().diagonal(), 2.0 * TAU / 144.0, true).unwrap();
    assert!(!m.indices.is_empty());
}

/// The same mesh timed (~1 s on a quiet host; up to 2 s a stopped face): a wall-clock bound, so T2.
#[test]
#[ignore = "T2: timing"]
fn a_degenerate_face_meshes_in_bounded_time() {
    let s = read_brep(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/mesh/fuzz4539-degenerate.brep")).unwrap();
    let t = std::time::Instant::now();
    tessellate(&s, s.bounding_box(false).unwrap().diagonal(), 2.0 * TAU / 144.0, true).unwrap();
    assert!(t.elapsed().as_secs_f64() < 30.0, "{:?}", t.elapsed());
}

/// A profile with a spline side extruded: the wall a B-spline curve's linear extrusion (as a gear's tooth flanks:
/// cf-drive-train-generator's 1,928 sent its plates and cylinders to BRepMesh with them, 1.3 s), now meshed here as
/// a strip between its rims: every face here, within BRepMesh's area, watertight, no denser than BRepMesh.
#[test]
fn an_extruded_spline_wall_meshes_here_as_a_strip() {
    let mm = |x: f64, y: f64| DVec3::new(x, y, 0.0) * MM;
    let spline = make_interpolated_spline(&[mm(0.0, 0.0), mm(10.0, 3.0), mm(20.0, -2.0), mm(30.0, 4.0), mm(40.0, 0.0)], &[], false).unwrap();
    let wire = make_wire(&[spline, make_line(mm(40.0, 0.0), mm(40.0, -10.0)).unwrap(), make_line(mm(40.0, -10.0), mm(0.0, -10.0)).unwrap(), make_line(mm(0.0, -10.0), mm(0.0, 0.0)).unwrap()]).unwrap();
    let s = extrude(&make_face_from_wire(&wire, true).unwrap(), DVec3::Z * 10.0 * MM).unwrap().shape;
    assert_hose_meshes_here(&s);
    let rust = mesh(&s, true);
    let occt = mesh(&transform(&s, &Transform::Translate(DVec3::ZERO), true).unwrap().shape, false);
    assert!(rust.indices.len() <= occt.indices.len(), "triangles: ours {} against BRepMesh's {}", rust.indices.len() / 3, occt.indices.len() / 3);
}

/// A Ø40 sphere cut by a plane tilted 30°: the sphere's face keeps its top pole (a degenerate edge) and is bounded by
/// a circle that isn't a row of its parameters, so it isn't a strip: meshed here on the grid across its pole (as
/// knob-jason's fillet corners, cf-setback-fillet's and clamp-guillem's 91 faces, BRepMesh's before), within
/// BRepMesh's area, watertight.
#[test]
fn a_sphere_cut_aslant_meshes_here_across_its_pole() {
    let ball = make_sphere(&Plane::xy(), 20.0 * MM, TAU).unwrap();
    let slab = make_box_corners(DVec3::new(-50.0, -50.0, -60.0) * MM, DVec3::new(50.0, 50.0, -5.0) * MM).unwrap();
    let tilted = transform(&slab, &Transform::Rotate { origin: DVec3::ZERO, axis: DVec3::X, angle: 30f64.to_radians() }, true).unwrap().shape;
    let s = cut(&ball, &tilted).unwrap().shape;
    assert_hose_meshes_here(&s);
}

/// A vase: a spline profile revolved round Z, whole and through 270°: its wall a surface of revolution (as
/// c2-valve-config's, cf-o-ring-generator's and c2-housing-draft's 45, BRepMesh's before), meshed here on its grid:
/// within BRepMesh's area, watertight.
#[test]
fn a_revolved_spline_meshes_here() {
    let mm = |x: f64, z: f64| DVec3::new(x, 0.0, z) * MM;
    let spline = make_interpolated_spline(&[mm(10.0, 0.0), mm(15.0, 10.0), mm(8.0, 20.0), mm(12.0, 30.0)], &[], false).unwrap();
    let wire = make_wire(&[spline, make_line(mm(12.0, 30.0), mm(0.0, 30.0)).unwrap(), make_line(mm(0.0, 30.0), mm(0.0, 0.0)).unwrap(), make_line(mm(0.0, 0.0), mm(10.0, 0.0)).unwrap()]).unwrap();
    let profile = make_face_from_wire(&wire, true).unwrap();
    for angle in [TAU, 0.75 * TAU] {
        let s = revolve(&profile, DVec3::ZERO, DVec3::Z, angle).unwrap().shape;
        assert_hose_meshes_here(&s);
    }
}


/// A disc turned round an axis in its plane: an o-ring (cf-o-ring-generator's seven: BRepMesh's 1.3 s of its 1.5 s
/// when they were surfaces of revolution), a torus, meshed here: within BRepMesh's area, watertight, its triangles
/// facing out.
#[test]
fn an_o_ring_revolved_from_a_disc_meshes_here_as_a_torus() {
    // (Its circle an ellipse with equal radii, as the generator's: a circle, so a torus.)
    let profile = Segment2d::Ellipse { center: DVec2::new(10.0, 0.0) * MM, major_radius: 2.0 * MM, minor_radius: 2.0 * MM, rotation: 0.0 };
    let disc = make_face_from_wire(&make_wire_2d(&Plane::new(DVec3::ZERO, DVec3::Y, DVec3::X), &[profile]).unwrap(), true).unwrap();
    let ring = revolve(&disc, DVec3::ZERO, DVec3::Z, TAU).unwrap().shape;
    let kinds: Vec<String> = ring.faces().iter().map(|f| format!("{:?}", f.face_surface()).chars().take(24).collect()).collect();
    assert!(kinds.iter().all(|k| k.starts_with("Ok(Torus")), "a torus: {kinds:?}");
    assert_hose_meshes_here(&ring);
}

/// The display mesh cache lets go of faces no shape refers to any more (a closed document's, an edit's replaced
/// ones): 200 boxes meshed one after another at two deflections (a view's and a thumbnail's: each face a key in two
/// sets), each box dropped, leave at most a few hundred faces in each, not their 1200 (lead 11-16: each open of a
/// 30-feature part kept ~2 MB here until the app quit). Deflections no other test uses: another test's meshes may
/// push these sets out (fewer faces then, never more).
#[test]
fn the_mesh_cache_drops_faces_no_shape_keeps() {
    let sets = [(0.123_457 * MM, 0.314_159), (0.654_321 * MM, 0.271_828)];
    for i in 0..200 {
        let b = make_box_corners(DVec3::new(i as f64, 0.0, 0.0) * MM, DVec3::new(i as f64 + 1.0, 1.0, 1.0) * MM).unwrap();
        for (lin, ang) in sets {
            tessellate(&b, lin, ang, false).unwrap();
        }
    }
    for (lin, ang) in sets {
        let kept = mesh_cache_faces(lin, ang);
        assert!(kept <= 300, "{kept} faces kept of 1200, all of them gone with their boxes");
    }
}

/// A thickened freeform face, as it is, moved and mirrored: its other wall runs beside it, and noshape's mesher takes
/// both, on the right side of each other, closed and with their areas at every quality.
#[test]
fn a_wall_beside_a_freeform_face_is_meshed_with_it() {
    let (nx, ny, step) = (13, 9, 0.004);
    let heights: Vec<f64> = (0..nx * ny).map(|k| 0.004 * ((k / ny) as f64 * 0.55).sin() + 0.003 * ((k % ny) as f64 * 0.7).cos()).collect();
    let sheet = bspline_surface_from_grid(&Plane::new(DVec3::ZERO, DVec3::Z, DVec3::X), 0.0, step, 0.0, step, &heights, nx, ny, 5, 1e-5).unwrap();
    assert_walls_mesh_here(&thicken(&sheet, 0.002, 0.0).unwrap().shape);
}

/// A thickened vase (a spline turned three quarters round an axis): its other wall runs beside a surface of revolution.
#[test]
fn a_wall_beside_a_revolved_face_is_meshed_with_it() {
    let mm = |x: f64, z: f64| DVec3::new(x, 0.0, z) * MM;
    let spline = make_interpolated_spline(&[mm(20.0, 0.0), mm(28.0, 12.0), mm(16.0, 28.0), mm(22.0, 40.0)], &[], false).unwrap();
    let sheet = revolve(&make_wire(&[spline]).unwrap(), DVec3::ZERO, DVec3::Z, 0.75 * TAU).unwrap().shape;
    assert_walls_mesh_here(&thicken(&sheet, 0.002, 0.0).unwrap().shape);
}

/// A wall of two faces beside each other, one OCCT's offset of the other, as it is, moved and mirrored: every face meshed
/// here, on the right side of the other, closed and with its area.
fn assert_walls_mesh_here(wall: &Shape) {
    assert!(wall.faces().iter().any(|f| matches!(f.face_surface().unwrap(), Surface::Offset { .. })), "no wall beside the face");
    let side = Plane::new(DVec3::new(0.01, 0.0, 0.0), DVec3::new(1.0, 1.0, 0.0).normalize(), DVec3::Z);
    let places = [Transform::Translate(DVec3::new(0.0, 0.05, 0.02)), Transform::Mirror(side)].map(|t| transform(wall, &t, false).unwrap().shape);
    for (k, s) in [wall, &places[0], &places[1]].into_iter().enumerate() {
        let (faces, volume, whole) = (s.faces().len(), s.volume().unwrap(), surface_properties(s).unwrap().mass);
        for q in [6.0, 3.0, 1.0] {
            let m = tessellate_closed(s, 1e-4 * q, TAU / 36.0 * q).unwrap();
            assert_eq!(m.rust_faces, faces, "place {k}, quality {q}");
            assert_watertight(&m);
            let at = |i: u32| DVec3::from(m.positions[i as usize].map(f64::from));
            let (mut has, mut holds) = (0.0, 0.0);
            for t in m.indices.chunks(3) {
                let [a, b, c] = [at(t[0]), at(t[1]), at(t[2])];
                has += (b - a).cross(c - a).length() / 2.0;
                holds += a.dot(b.cross(c)) / 6.0;
            }
            // (The wall is 2 mm thick, a coarse chord 0.6 mm off.)
            let off = 0.01 * q;
            assert!((has / whole - 1.0).abs() < 0.5 * off && (holds / volume - 1.0).abs() < off, "place {k}, quality {q}: area {has} of {whole}, volume {holds} of {volume}");
        }
    }
}

/// Three free-form sheets sewn side by side, 0.2 mm apart where the first two meet (an import's gap): the edge they share
/// lies off one of them.
fn sheets_with_a_gap() -> Shape {
    let (n, step) = (9, 5.0 * MM);
    let sheet = |x0: f64| {
        let heights: Vec<f64> = (0..n * n).map(|k| 4.0 * MM * ((k % n) as f64 * 0.7).sin() * (1.0 + 0.3 * ((k / n) as f64 / (n - 1) as f64 * TAU / 2.0).sin())).collect();
        bspline_surface_from_grid(&Plane::xy(), x0, step, 0.0, step, &heights, n, n, 5, 1e-7).unwrap()
    };
    let wide = step * (n - 1) as f64;
    let sheets = [sheet(-wide - 0.2 * MM), sheet(0.0), sheet(wide)];
    sew(&sheets, 0.5 * MM, false).unwrap().shape
}

/// PATCHY-ORGANIC-SURFACES: a face left to BRepMesh took every face beside it along, round a whole free-form body (330 of
/// a shell's 344). Only that face is, and it takes the nodes its edges have here.
#[test]
fn a_face_not_meshed_here_leaves_its_neighbours_alone() {
    let s = sheets_with_a_gap();
    assert_eq!(s.faces().len(), 3);
    let t = tessellate_closed(&s, 0.1 * MM, TAU / 72.0).unwrap();
    assert_eq!(t.rust_faces, 2, "faces meshed here");
    // Closed where two faces meet: only the sheets' rim is one triangle's.
    let mut sides: HashMap<[[u32; 3]; 2], usize> = HashMap::new();
    for c in t.indices.chunks(3) {
        for k in 0..3 {
            let mut side = [c[k], c[(k + 1) % 3]].map(|i| t.positions[i as usize].map(f32::to_bits));
            side.sort();
            *sides.entry(side).or_insert(0) += 1;
        }
    }
    assert!(sides.values().all(|&n| n <= 2), "a side of three triangles");
    let shared = |e: &Shape| s.faces().iter().filter(|f| f.edges().iter().any(|g| g.is_same(e))).count() == 2;
    let mut met = 0;
    for (i, _) in s.edges().iter().enumerate().filter(|(_, e)| shared(e)) {
        met += 1;
        for q in t.edge_polyline(i).windows(2) {
            let mut side = [q[0], q[1]].map(|p| p.map(f32::to_bits));
            side.sort();
            assert_eq!(sides.get(&side), Some(&2), "edge {i} isn't both faces' at {:?}", q[0]);
        }
    }
    assert_eq!(met, 2, "edges two sheets share");
}

/// A hex nut's chamfer: its cone meets the flat sides in hyperbolas, which were left to BRepMesh with every face beside
/// them (its steps not the neighbours', so an STL had open sides).
#[test]
fn a_chamfers_hyperbolas_mesh_here_and_close() {
    let block = make_box_corners(DVec3::new(-8.0, -8.0, 0.0) * MM, DVec3::new(8.0, 8.0, 7.0) * MM).unwrap();
    let cone = make_cone(&Plane::new(DVec3::ZERO, DVec3::Z, DVec3::X), 22.0 * MM, 7.0 * MM, 8.0 * MM, TAU).unwrap();
    let s = common(&block, &cone).unwrap().shape;
    assert!(s.sub_shapes(ShapeType::Edge).iter().any(|e| matches!(e.edge_curve(), Ok(Curve::Hyperbola))), "a hyperbola");
    for q in [6.0, 3.0, 1.0, 0.24] {
        let m = tessellate_closed(&s, 0.02 * q, TAU / 36.0 * q).unwrap();
        assert_eq!((m.rust_faces, open_sides(&m)), (s.faces().len(), 0), "quality {q}");
    }
}

/// A turned wall (`radius` outside, 6 mm high, 2 mm thick, 337° round) with its outer top edge rounded; with a `window`, a
/// slot through one side of it as wide as that part of the radius, its sides leaning, so the rounding ends in curves.
fn rounded_wall(radius: f64, round: f64, window: Option<f64>) -> Shape {
    let high = 6.0;
    let q = |x: f64, y: f64| DVec2::new(x, y) * MM;
    let arc = Segment2d::Arc { center: q(radius - round, high - round), radius: round * MM, start_angle: 0.0, end_angle: TAU / 4.0 };
    let line = |a: DVec2, b: DVec2| Segment2d::Line { a, b };
    let profile = [line(q(radius - 2.0, 0.0), q(radius, 0.0)), line(q(radius, 0.0), q(radius, high - round)), arc, line(q(radius - round, high), q(radius - 2.0, high)), line(q(radius - 2.0, high), q(radius - 2.0, 0.0))];
    let wire = make_wire_2d(&Plane { origin: DVec3::ZERO, normal: -DVec3::Y, x_dir: DVec3::X }, &profile).unwrap();
    let wall = revolve(&make_face_from_wire(&wire, true).unwrap(), DVec3::ZERO, DVec3::Z, 337f64.to_radians()).unwrap().shape;
    let Some(part) = window else { return wall };
    let (x, lean) = (part * radius, 0.3 * high);
    let sides = [q(-x - lean, -high), q(x - lean, -high), q(x + 2.0 * lean, 2.0 * high), q(-x + 2.0 * lean, 2.0 * high)];
    let sides: Vec<_> = (0..4).map(|k| line(sides[k], sides[(k + 1) % 4])).collect();
    let wire = make_wire_2d(&Plane { origin: DVec3::ZERO, normal: -DVec3::Y, x_dir: DVec3::X }, &sides).unwrap();
    let slot = extrude(&make_face_from_wire(&wire, true).unwrap(), DVec3::Y * 2.0 * radius * MM).unwrap().shape;
    cut(&wall, &slot).unwrap().shape
}

/// How far (mm) the triangles of a [`rounded_wall`]'s rounding are off the true torus at the farthest.
fn round_off(s: &Shape, radius: f64, round: f64, t: &Tessellation) -> f64 {
    let off = |q: DVec3| ((q.x.hypot(q.y) / MM - (radius - round)).hypot(q.z / MM - (6.0 - round)) - round).abs();
    let mut most = 0f64;
    let rounds: Vec<usize> = s.faces().iter().enumerate().filter(|(_, f)| matches!(f.face_surface(), Ok(Surface::Torus { .. }))).map(|(k, _)| k).collect();
    assert!(!rounds.is_empty(), "no torus");
    for fi in rounds {
        let r = &t.faces[fi];
        for c in t.indices[r.first_index as usize..(r.first_index + r.index_count) as usize].chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|k| p(t.positions[c[k] as usize]));
            for i in 0..=6 {
                for j in 0..=6 - i {
                    most = most.max(off(a + (b - a) * (i as f64 / 6.0) + (c - a) * (j as f64 / 6.0)));
                }
            }
        }
    }
    most
}

/// A round's seam is one place, though one end comes back at y 0 and the other at radius * sin 2π: a mesh that differs
/// only there is closed, so a pin off the origin keeps BRepMesh's even rim and fan caps in an export.
#[test]
fn a_seams_two_ends_are_one_place() {
    let radius = 1.0 * MM;
    let end = |angle: f64| [(radius * angle.cos()) as f32, (radius * angle.sin()) as f32, 0.0];
    assert_ne!(end(0.0), end(TAU));
    let tip = [0.0, 0.0, radius as f32];
    let t = Tessellation {
        positions: vec![end(0.0), end(TAU), end(TAU / 4.0), tip, [0.0; 3]],
        indices: vec![0, 2, 3, 1, 3, 4, 1, 4, 2, 2, 4, 3],
        ..Default::default()
    };
    assert_eq!((open_sides(&t), t.welded_positions().0.len()), (0, 4));
}

/// A thin round's STL keeps to the chord tolerance asked for (MESH-THIN-TORUS-COARSE: BRepMesh spanned a 0.4 mm round
/// from rim to rim, 0.1 mm off at 0.006 mm), at each preset and at finer ones of one's own, whole or ended by a slot, and
/// closed all the same.
#[test]
fn a_thin_rounds_export_keeps_to_its_tolerance() {
    let asked = [("coarse", 0.24, 12.5, 0.635), ("medium", 0.12, 6.25, 0.254), ("fine", 0.06, 2.5, 0.0254), ("own", 0.03, 2.5, 0.0254), ("own fine", 0.006, 2.0, 0.0254), ("own finest", 0.002, 1.0, 0.0254)];
    for radius in [10.0, 38.99, 60.0] {
        for round in [0.2, 0.395, 0.6, 1.0] {
            for (name, chord, angle, facet) in asked {
                for window in [None, Some(0.2)] {
                    let s = rounded_wall(radius, round, window);
                    let t = tessellate_export(&s, chord * 2e-3, f64::to_radians(2.0 * angle), 0.7 * facet * 1e-3).unwrap();
                    let off = round_off(&s, radius, round, &t);
                    // (The rims are BRepMesh's steps, on the tolerance to within a thousandth or so.)
                    assert!(off <= 1.002 * chord, "{name}: R{round} on {radius}, window {window:?}: {off:.7} mm off at {chord}");
                    assert_eq!(open_sides(&t), 0, "{name}: R{round} on {radius}, window {window:?}");
                }
            }
        }
    }
}

/// The 3D view's mesh is its own, whatever an export of the same shape made at the same steps before.
#[test]
fn an_exports_faces_dont_reach_the_view() {
    let nut = || {
        let block = make_box_corners(DVec3::new(-9.0, -9.0, 0.0) * MM, DVec3::new(9.0, 9.0, 7.0) * MM).unwrap();
        common(&block, &make_cone(&Plane::new(DVec3::ZERO, DVec3::Z, DVec3::X), 24.0 * MM, 7.0 * MM, 8.0 * MM, TAU).unwrap()).unwrap().shape
    };
    let view = |s: &Shape| tessellate(s, 0.05 * MM, TAU / 36.0, true).unwrap();
    let (alone, s) = (view(&nut()), nut());
    let export = tessellate_closed(&s, 0.05 * MM, TAU / 36.0).unwrap();
    let after = view(&s);
    assert!(alone.rust_faces < export.rust_faces, "the chamfer's hyperbolas are the export's alone");
    assert_eq!((after.rust_faces, after.positions == alone.positions, after.indices == alone.indices), (alone.rust_faces, true, true));
}

/// A board's top face with a groove that a round pad narrows to nothing: its two parts meet in a point. Our mesher draws
/// it, and whole; on a large face OCCT's gave no triangles at all, and one looked into the board.
#[test]
fn a_plates_face_is_whole_where_a_groove_narrows_to_a_point() {
    let q = |x: f64, y: f64| DVec2::new(x, y) * MM;
    let top = Plane { origin: DVec3::Z * 1.6 * MM, normal: DVec3::Z, x_dir: DVec3::X };
    let line = |a: DVec2, b: DVec2| Segment2d::Line { a, b };
    let corners = [q(-12.0, -12.0), q(12.0, -12.0), q(12.0, 12.0), q(-12.0, 12.0)];
    let square: Vec<_> = (0..4).map(|k| line(corners[k], corners[(k + 1) % 4])).collect();
    let mut plate = extrude(&make_face_2d(&Plane::xy(), &square, &[]).unwrap(), DVec3::Z * 1.6 * MM).unwrap().shape;
    let from = 21f64.sqrt().atan2(-2.0);
    for s in [1.0, -1.0] {
        let p = [q(0.0, 0.0), q(0.0, 8.0 * s), q(1.5, 8.0 * s), q(1.5, 5.25f64.sqrt() * s)];
        let (t0, t1) = if s > 0.0 { (from, std::f64::consts::PI) } else { (std::f64::consts::PI, std::f64::consts::TAU - from) };
        let mut edges: Vec<_> = (0..3).map(|k| make_edge_2d(&top, &line(p[k], p[k + 1])).unwrap()).collect();
        edges.push(make_arc(DVec3::new(2.5, 0.0, 1.6) * MM, DVec3::Z, DVec3::X, 2.5 * MM, t0, t1).unwrap());
        let part = extrude(&make_face(&top, &make_wire(&edges).unwrap(), &[]).unwrap(), -DVec3::Z * 0.5 * MM).unwrap().shape;
        plate = cut(&plate, &part).unwrap().shape;
    }
    let t = mesh(&plate, true);
    assert_eq!(t.rust_faces, plate.faces().len(), "faces left to OCCT");
    for (f, (area, ..)) in plate.faces().iter().zip(&faces(&t)) {
        let true_area = f.area().unwrap();
        assert!((area - true_area).abs() < 0.01 * true_area + 0.02 * MM * MM, "{area} of {true_area}");
    }
}

/// Plates whose outlines touch in points: each face is drawn as large as the body's, and the body stays as it was.
#[test]
fn a_plates_faces_are_whole_wherever_their_outlines_touch() {
    type Ring = Vec<(f64, f64)>;
    let square = |x: f64, y: f64, a: f64| -> Ring { vec![(x, y), (x + a, y), (x + a, y + a), (x, y + a)] };
    let plate = square(-10.0, -10.0, 20.0);
    let pad = |y: f64| -> Ring { vec![(0.0, y), (1.0, y - 1.0), (2.0, y), (1.0, y + 1.0)] };
    let cases: Vec<(&str, Ring, Vec<Ring>)> = vec![
        ("three pads at a groove", plate.clone(), vec![vec![(0.0, -7.0), (0.0, -4.0), (0.0, 0.0), (0.0, 4.0), (0.0, 7.0), (-2.0, 7.0), (-2.0, -7.0)], pad(-4.0), pad(0.0), pad(4.0)]),
        ("two holes at a corner", plate, vec![square(-3.0, -3.0, 3.0), square(0.0, 0.0, 4.0)]),
        ("a hole at the outer side", vec![(-10.0, -10.0), (10.0, -10.0), (10.0, 0.0), (10.0, 10.0), (-10.0, 10.0)], vec![vec![(10.0, 0.0), (7.0, 2.0), (4.0, 0.0), (7.0, -2.0)]]),
    ];
    for (what, outer, holes) in cases {
        let sides = |r: &Ring| -> Vec<Segment2d> { (0..r.len()).map(|k| { let (a, b) = (r[k], r[(k + 1) % r.len()]); Segment2d::Line { a: DVec2::new(a.0, a.1) * MM, b: DVec2::new(b.0, b.1) * MM } }).collect() };
        let twice = |r: &Ring| (0..r.len()).map(|i| r[i].0 * r[(i + 1) % r.len()].1 - r[i].1 * r[(i + 1) % r.len()].0).sum::<f64>().abs();
        let want = (twice(&outer) - holes.iter().map(twice).sum::<f64>()) / 2.0 * MM * MM;
        let face = make_face_2d(&Plane::xy(), &sides(&outer), &holes.iter().map(sides).collect::<Vec<_>>()).unwrap();
        let body = extrude(&face, DVec3::Z * 2.0 * MM).unwrap().shape;
        let before = (body.volume().unwrap(), body.faces().len(), body.edges().len());
        let t = mesh(&body, true);
        assert_eq!(t.rust_faces, body.faces().len(), "{what}: faces left to OCCT");
        for (f, (area, ..)) in body.faces().iter().zip(&faces(&t)) {
            let true_area = f.area().unwrap();
            assert!((area - true_area).abs() < 1e-3 * true_area, "{what}: {area} of {true_area}");
        }
        assert_eq!(faces(&t).iter().filter(|(a, ..)| (a - want).abs() < 1e-3 * want).count(), 2, "{what}: the top and the bottom are {want} each");
        assert_eq!((body.volume().unwrap(), body.faces().len(), body.edges().len()), before, "{what}");
    }
}
