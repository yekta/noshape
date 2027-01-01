use super::*;

/// A square of side `s` at height `z` (vertices `base..base+4`, edges `ebase..ebase+4`), counter-clockwise
/// seen from +z.
fn square(vertices: &mut Vec<DVec3>, edges: &mut Vec<MeshEdge>, c: DVec3, s: f64) -> Vec<Use> {
    let base = vertices.len() as u32;
    let h = s / 2.0;
    vertices.extend([c + DVec3::new(-h, -h, 0.0), c + DVec3::new(h, -h, 0.0), c + DVec3::new(h, h, 0.0), c + DVec3::new(-h, h, 0.0)]);
    (0..4)
        .map(|k| {
            let e = edges.len() as u32;
            edges.push(MeshEdge { curve: Some(Curve::Line), v: [base + k, base + (k + 1) % 4], t0: 0.0, t1: s });
            Use { edge: e, reversed: false }
        })
        .collect()
}

fn area(m: &FaceMesh, normal: DVec3) -> f64 {
    m.triangles.iter().map(|t| (m.points[t[1] as usize] - m.points[t[0] as usize]).cross(m.points[t[2] as usize] - m.points[t[0] as usize]).dot(normal) / 2.0).sum()
}

const DEFL: Deflection = Deflection { linear: 1.0, angular: 0.1 };

#[test]
fn a_plane_with_a_hole_is_its_boundary_nodes_triangulated() {
    let (mut v, mut e) = (Vec::new(), Vec::new());
    let outer = square(&mut v, &mut e, DVec3::ZERO, 4.0);
    // The hole runs clockwise seen from +z: its uses reversed, in reverse order.
    let inner: Vec<Use> = square(&mut v, &mut e, DVec3::new(0.5, 0.0, 0.0), 1.0).into_iter().rev().map(|u| Use { edge: u.edge, reversed: true }).collect();
    let normal = DVec3::Z;
    let loops = vec![outer, inner];
    let face = MeshFace { surface: MeshSurface::Plane { origin: DVec3::ZERO, normal, xdir: DVec3::X }, loops: loops.clone() };
    let out = mesh_body(&v, &e, &[face], DEFL);
    let m = out.faces[0].as_ref().expect("meshed");
    // V + 2H − 2 triangles, all counter-clockwise about the normal, covering the face.
    assert_eq!(m.points.len(), 8);
    assert_eq!(m.triangles.len(), 8);
    assert!(m.triangles.iter().all(|t| (m.points[t[1] as usize] - m.points[t[0] as usize]).cross(m.points[t[2] as usize] - m.points[t[0] as usize]).dot(normal) > 0.0));
    assert!((area(m, normal) - 15.0).abs() < 1e-12);
    assert!(m.normals.iter().all(|n| *n == normal));
    // Each edge's nodes, from v[0] to v[1], are mesh nodes at the edge's vertices.
    for (l, uses) in m.edge_nodes.iter().enumerate() {
        for (k, nodes) in uses.iter().enumerate() {
            let edge = &e[loops[l][k].edge as usize];
            assert_eq!(m.points[nodes[0] as usize], v[edge.v[0] as usize]);
            assert_eq!(m.points[*nodes.last().unwrap() as usize], v[edge.v[1] as usize]);
        }
    }
    assert!(out.edges.iter().all(|n| n.as_ref().is_some_and(|n| n.points.len() == 2)));
}

#[test]
fn a_hole_listed_before_the_outer_loop_is_still_a_hole() {
    let (mut v, mut e) = (Vec::new(), Vec::new());
    let outer = square(&mut v, &mut e, DVec3::ZERO, 4.0);
    let inner: Vec<Use> = square(&mut v, &mut e, DVec3::new(0.5, 0.0, 0.0), 1.0).into_iter().rev().map(|u| Use { edge: u.edge, reversed: true }).collect();
    let face = MeshFace { surface: MeshSurface::Plane { origin: DVec3::ZERO, normal: DVec3::Z, xdir: DVec3::X }, loops: vec![inner, outer] };
    let m = mesh_body(&v, &e, &[face], DEFL).faces.remove(0).expect("meshed");
    assert!((area(&m, DVec3::Z) - 15.0).abs() < 1e-12);
}

#[test]
fn a_loop_whose_uses_dont_join_is_declined() {
    let (mut v, mut e) = (Vec::new(), Vec::new());
    let mut outer = square(&mut v, &mut e, DVec3::ZERO, 4.0);
    outer.remove(1);
    let face = MeshFace { surface: MeshSurface::Plane { origin: DVec3::ZERO, normal: DVec3::Z, xdir: DVec3::X }, loops: vec![outer] };
    assert!(mesh_body(&v, &e, &[face], DEFL).faces[0].is_none());
}

#[test]
fn uses_listed_out_of_order_are_chained() {
    let (mut v, mut e) = (Vec::new(), Vec::new());
    let mut outer = square(&mut v, &mut e, DVec3::ZERO, 4.0);
    outer.swap(1, 2);
    let face = MeshFace { surface: MeshSurface::Plane { origin: DVec3::ZERO, normal: DVec3::Z, xdir: DVec3::X }, loops: vec![outer.clone()] };
    let m = mesh_body(&v, &e, &[face], DEFL).faces.remove(0).expect("meshed");
    assert!((area(&m, DVec3::Z) - 16.0).abs() < 1e-12);
    // Edge nodes listed per use as given.
    for (k, u) in outer.iter().enumerate() {
        assert_eq!(m.points[m.edge_nodes[0][k][0] as usize], v[e[u.edge as usize].v[0] as usize]);
    }
}

#[test]
fn a_reversed_use_lists_its_edge_nodes_from_the_edge_start() {
    let (mut v, mut e) = (Vec::new(), Vec::new());
    // The square's loop run clockwise (a face seen from below).
    let cw: Vec<Use> = square(&mut v, &mut e, DVec3::ZERO, 2.0).into_iter().rev().map(|u| Use { edge: u.edge, reversed: true }).collect();
    let face = MeshFace { surface: MeshSurface::Plane { origin: DVec3::ZERO, normal: -DVec3::Z, xdir: DVec3::X }, loops: vec![cw.clone()] };
    let m = mesh_body(&v, &e, &[face], DEFL).faces.remove(0).expect("meshed");
    assert!((area(&m, -DVec3::Z) - 4.0).abs() < 1e-12);
    for (k, u) in cw.iter().enumerate() {
        let edge = &e[u.edge as usize];
        let nodes = &m.edge_nodes[0][k];
        assert_eq!(m.points[nodes[0] as usize], v[edge.v[0] as usize]);
        assert_eq!(m.points[nodes[1] as usize], v[edge.v[1] as usize]);
    }
}

/// A cylinder of radius `r` and height `h` on the z axis: the bottom and top circles (closed at their seam
/// vertices) and the seam, and its face loop as OCCT has it (bottom, seam up, top back, seam down).
fn cylinder(r: f64, h: f64) -> (Vec<DVec3>, Vec<MeshEdge>, MeshFace) {
    let v = vec![DVec3::new(r, 0.0, 0.0), DVec3::new(r, 0.0, h)];
    let circle = |z: f64| Some(Curve::Circle { center: DVec3::new(0.0, 0.0, z), normal: DVec3::Z, xdir: DVec3::X, radius: r });
    let e = vec![
        MeshEdge { curve: circle(0.0), v: [0, 0], t0: 0.0, t1: std::f64::consts::TAU },
        MeshEdge { curve: circle(h), v: [1, 1], t0: 0.0, t1: std::f64::consts::TAU },
        MeshEdge { curve: Some(Curve::Line), v: [0, 1], t0: 0.0, t1: h },
    ];
    let face = MeshFace {
        surface: MeshSurface::Cylinder { origin: DVec3::ZERO, axis: DVec3::Z, xdir: DVec3::X, direct: true, radius: r },
        loops: vec![vec![Use { edge: 0, reversed: false }, Use { edge: 2, reversed: false }, Use { edge: 1, reversed: true }, Use { edge: 2, reversed: true }]],
    };
    (v, e, face)
}

#[test]
fn a_circle_is_split_as_brepmesh_splits_it() {
    let (v, e, _) = cylinder(2.0, 1.0);
    // The display's Auto: half of 2·2π/144 a step, the chord limit far looser: 144 segments.
    let n = edge_nodes(&v, &e[0], Deflection { linear: 10.0, angular: 2.0 * std::f64::consts::TAU / 144.0 }).unwrap();
    assert_eq!(n.points.len(), 145);
    assert_eq!((n.points[0], n.points[144]), (v[0], v[0]));
    // A tight chord deflection: 2 acos(1 − d/2r) a step.
    let n = edge_nodes(&v, &e[0], Deflection { linear: 0.02, angular: 1.0 }).unwrap();
    let step = 2.0 * (1.0f64 - 0.01 / 2.0).acos();
    assert_eq!(n.points.len() - 1, (std::f64::consts::TAU / step).ceil() as usize);
    // At least three segments.
    assert_eq!(edge_nodes(&v, &e[0], Deflection { linear: 100.0, angular: 10.0 }).unwrap().points.len(), 4);
}

#[test]
fn a_cylinder_between_two_circles_is_its_rims_zipped() {
    let (r, h) = (2.0, 1.0);
    let (v, e, face) = cylinder(r, h);
    let m = mesh_body(&v, &e, std::slice::from_ref(&face), DEFL).faces.remove(0).expect("meshed");
    // DEFL's 0.1 rad: 0.05 a step, 126 segments a rim, both rims with their seam node twice.
    let n = (std::f64::consts::TAU / 0.05).ceil() as usize;
    assert_eq!(m.points.len(), 2 * (n + 1));
    assert_eq!(m.triangles.len(), 2 * n);
    // The inscribed prism's side, normals outward, triangles turned like them.
    let chord = 2.0 * r * (std::f64::consts::PI / n as f64).sin();
    let area: f64 = m.triangles.iter().map(|t| (m.points[t[1] as usize] - m.points[t[0] as usize]).cross(m.points[t[2] as usize] - m.points[t[0] as usize]).length() / 2.0).sum();
    assert!((area - n as f64 * chord * h).abs() < 1e-9);
    for t in &m.triangles {
        let (a, b, c) = (m.points[t[0] as usize], m.points[t[1] as usize], m.points[t[2] as usize]);
        let tn = (b - a).cross(c - a);
        assert!(tn.dot(m.normals[t[0] as usize]) > 0.0, "a triangle against its normal");
        let mid = (a + b + c) / 3.0;
        assert!(tn.dot(DVec3::new(mid.x, mid.y, 0.0)) > 0.0, "the normal points inward");
    }
    // The seam's two uses: the same points, different nodes (u = 2π and u = 0).
    let (up, down) = (&m.edge_nodes[0][1], &m.edge_nodes[0][3]);
    assert_eq!(up.len(), 2);
    assert_ne!(up, down);
    for k in 0..2 {
        assert!((m.points[up[k] as usize] - m.points[down[k] as usize]).length() < 1e-12);
    }
    // A left-handed frame: the normal points inward, the triangles turn the other way.
    let mut inward = face;
    inward.surface = MeshSurface::Cylinder { origin: DVec3::ZERO, axis: DVec3::Z, xdir: DVec3::X, direct: false, radius: r };
    inward.loops = vec![inward.loops[0].iter().rev().map(|u| Use { edge: u.edge, reversed: !u.reversed }).collect()];
    let m = mesh_body(&v, &e, &[inward], DEFL).faces.remove(0).expect("meshed");
    let t = m.triangles[0];
    let (a, b, c) = (m.points[t[0] as usize], m.points[t[1] as usize], m.points[t[2] as usize]);
    assert!((b - a).cross(c - a).dot(m.normals[t[0] as usize]) > 0.0);
    assert!(m.normals[0].dot(DVec3::new(m.points[0].x, m.points[0].y, 0.0)) < 0.0);
}

#[test]
fn a_plane_with_a_round_hole_shares_the_circles_nodes() {
    let (mut v, mut e) = (Vec::new(), Vec::new());
    let outer = square(&mut v, &mut e, DVec3::ZERO, 10.0);
    let c = v.len() as u32;
    v.push(DVec3::new(1.0, 0.0, 0.0));
    let ce = e.len() as u32;
    e.push(MeshEdge { curve: Some(Curve::Circle { center: DVec3::ZERO, normal: DVec3::Z, xdir: DVec3::X, radius: 1.0 }), v: [c, c], t0: 0.0, t1: std::f64::consts::TAU });
    let face = MeshFace { surface: MeshSurface::Plane { origin: DVec3::ZERO, normal: DVec3::Z, xdir: DVec3::X }, loops: vec![outer, vec![Use { edge: ce, reversed: true }]] };
    let out = mesh_body(&v, &e, &[face], DEFL);
    let m = out.faces[0].as_ref().expect("meshed");
    let circle = out.edges[ce as usize].as_ref().unwrap();
    assert_eq!(m.edge_nodes[1][0].len(), circle.points.len());
    for (k, &i) in m.edge_nodes[1][0].iter().enumerate() {
        assert_eq!(m.points[i as usize], circle.points[k]);
    }
    let n = circle.points.len() - 1;
    let hole = n as f64 * (std::f64::consts::TAU / n as f64).sin() / 2.0;
    assert!((area(m, DVec3::Z) - (100.0 - hole)).abs() < 1e-9);
}

#[test]
fn a_face_beside_a_declined_one_keeps_its_mesh() {
    let (v, e, cyl) = cylinder(2.0, 1.0);
    let disc = |surface| MeshFace { surface, loops: vec![vec![Use { edge: 0, reversed: true }]] };
    // The bottom disc meshed here too: both taken.
    let both = mesh_body(&v, &e, &[cyl.clone(), disc(MeshSurface::Plane { origin: DVec3::ZERO, normal: -DVec3::Z, xdir: DVec3::X })], DEFL);
    assert!(both.faces.iter().all(|f| f.is_some()));
    // The disc on a surface BRepMesh meshes: the cylinder is as it was, and the disc gets its circle's nodes.
    let out = mesh_body(&v, &e, &[cyl, disc(MeshSurface::Other)], DEFL);
    assert!(out.faces[1].is_none());
    assert_eq!(out.faces[0].as_ref().unwrap().triangles, both.faces[0].as_ref().unwrap().triangles);
    assert_eq!(out.edges[0].as_ref().unwrap().points, both.edges[0].as_ref().unwrap().points);
}

#[test]
fn no_face_is_meshed_once_one_that_must_be_is_declined() {
    let (v, e, cyl) = cylinder(2.0, 1.0);
    // (Its outline lacks a side: declined as it is meshed.)
    let mut torn = cyl.clone();
    torn.loops[0].remove(1);
    let disc = |edge, z: f64, reversed| MeshFace { surface: MeshSurface::Plane { origin: DVec3::Z * z, normal: DVec3::Z * if reversed { -1.0 } else { 1.0 }, xdir: DVec3::X }, loops: vec![vec![Use { edge, reversed }]] };
    let meshed = |side: &MeshFace, must: &[u32]| {
        let faces = [disc(0, 0.0, true), side.clone(), disc(1, 1.0, false)];
        mesh_body_with(&v, &e, &faces, DEFL, MeshNurbs { must, ..Default::default() }).faces.iter().map(|f| f.is_some()).collect::<Vec<_>>()
    };
    assert_eq!(meshed(&torn, &[]), [true, false, true]);
    assert_eq!(meshed(&torn, &[0, 2]), [true, false, true], "none that must be is declined");
    assert_eq!(meshed(&torn, &[1]), [false; 3]);
    assert_eq!(meshed(&cyl, &[1]), [true; 3]);
}

/// A plate face with ten round holes of 144 nodes each (live-30's top face has ~1450 boundary nodes): the
/// triangulation alone, 200 times. `cargo test --release -p noshape-brep bench_cdt -- --ignored --nocapture`
#[test]
#[ignore = "bench"]
fn bench_cdt_plate_with_holes() {
    use std::f64::consts::TAU;
    let mut pts = vec![cdt::Pt { x: 0.0, y: 0.0 }, cdt::Pt { x: 100.0, y: 0.0 }, cdt::Pt { x: 100.0, y: 40.0 }, cdt::Pt { x: 0.0, y: 40.0 }];
    let mut rings = vec![vec![0, 1, 2, 3]];
    for h in 0..10 {
        let (cx, cy) = (10.0 + 20.0 * (h % 5) as f64, if h < 5 { 10.0 } else { 30.0 });
        let base = pts.len();
        pts.extend((0..144).map(|k| {
            let a = TAU * k as f64 / 144.0;
            cdt::Pt { x: cx + 6.0 * a.cos(), y: cy + 6.0 * a.sin() }
        }));
        rings.push((base..base + 144).collect());
    }
    let t = std::time::Instant::now();
    for _ in 0..200 {
        assert!(cdt::triangulate(&pts, &rings).is_some());
    }
    eprintln!("cdt: {} points, {:.3} ms each", pts.len(), t.elapsed().as_secs_f64() * 1e3 / 200.0);
}

#[test]
fn a_big_face_met_again_takes_its_last_triangulation() {
    use std::f64::consts::TAU;
    // A plate round ten holes of 40 nodes (≥ 256 nodes: cached), then the same plate moved (an edit moved the face
    // along its normal: the same outline, its coordinates a little off in the last bits).
    let plate = |dx: f64, dy: f64| {
        let mut pts = vec![cdt::Pt { x: dx, y: dy }, cdt::Pt { x: 100.0 + dx, y: dy }, cdt::Pt { x: 100.0 + dx, y: 40.0 + dy }, cdt::Pt { x: dx, y: 40.0 + dy }];
        let mut rings = vec![vec![0, 1, 2, 3]];
        for h in 0..10 {
            let (cx, cy) = (10.0 + 20.0 * (h % 5) as f64 + dx, if h < 5 { 10.0 } else { 30.0 } + dy);
            let base = pts.len();
            pts.extend((0..40).map(|k| {
                let a = TAU * k as f64 / 40.0;
                cdt::Pt { x: cx + 6.0 * a.cos(), y: cy + 6.0 * a.sin() }
            }));
            rings.push((base..base + 40).rev().collect());
        }
        (pts, rings)
    };
    let (pts, rings) = plate(0.0, 0.0);
    let first = cdt::triangulate(&pts, &rings).expect("clean");
    let hits = cdt::cache_hits();
    let (moved, rings) = plate(1e-9, 0.0);
    let again = cdt::triangulate(&moved, &rings).expect("clean");
    assert!(cdt::cache_hits() > hits, "the second one came from the cache");
    assert_eq!(first, again);
}

/// MESH-EMPTY-LOOP-PANIC: a face with a loop of no edges (CLI fuzz seed 355's mirror) is declined, not a panic.
#[test]
fn a_loop_with_no_edges_is_declined() {
    let (mut v, mut e) = (Vec::new(), Vec::new());
    let outer = square(&mut v, &mut e, DVec3::ZERO, 4.0);
    let plane = MeshSurface::Plane { origin: DVec3::ZERO, normal: DVec3::Z, xdir: DVec3::X };
    let faces = [MeshFace { surface: plane, loops: vec![outer, Vec::new()] }, MeshFace { surface: plane, loops: vec![Vec::new()] }];
    let out = mesh_body(&v, &e, &faces, DEFL);
    assert!(out.faces.iter().all(Option::is_none));
}

/// A B-spline face (lead 11-01: the imports' and the knurl's faces in noshape's mesher): a 100 × 50 mm patch arched
/// 20 mm high along x (quadratic in u, linear in v), its long sides B-spline edges, its ends lines. It is meshed with
/// interior nodes, every triangle's centre within the linear deflection (plus the chord's own share) of the
/// surface, every normal up, each edge's nodes its loop's.
#[test]
fn a_bspline_face_is_meshed_within_the_deflection() {
    use crate::nurbs::{NurbsCurve, NurbsSurface};
    // A dome over 100 x 50 mm: quadratic both ways, its four sides the surface's boundary curves.
    let (x, y, zu, zv) = ([0.0, 0.05, 0.1], [0.0, 0.025, 0.05], [0.0, 0.02, 0.0], [0.0, 0.01, 0.0]);
    let pole = |i: usize, j: usize| DVec3::new(x[i], y[j], zu[i] + zv[j]);
    let q = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    let surface = NurbsSurface { udegree: 2, vdegree: 2, uknots: q.clone(), vknots: q.clone(), nu: 3, nv: 3, poles: (0..3).flat_map(|i| (0..3).map(move |j| pole(i, j))).collect(), weights: Vec::new() };
    let curve = |poles: Vec<DVec3>| NurbsCurve { degree: 2, knots: q.clone(), poles, weights: Vec::new(), spans: Default::default() };
    let along_u = |j: usize| curve((0..3).map(|i| pole(i, j)).collect());
    let along_v = |i: usize| curve((0..3).map(|j| pole(i, j)).collect());
    let curves = [along_u(0), along_v(2), along_u(2), along_v(0)];
    let surfaces = [surface.clone()];
    let v = vec![pole(0, 0), pole(2, 0), pole(2, 2), pole(0, 2)];
    let nurbs = |index: u32, a: u32, b: u32| MeshEdge { curve: Some(Curve::Nurbs { index, t0: 0.0, t1: 1.0 }), v: [a, b], t0: 0.0, t1: 1.0 };
    let e = vec![nurbs(0, 0, 1), nurbs(1, 1, 2), nurbs(2, 3, 2), nurbs(3, 0, 3)];
    let face = MeshFace { surface: MeshSurface::Nurbs { index: 0 }, loops: vec![vec![Use { edge: 0, reversed: false }, Use { edge: 1, reversed: false }, Use { edge: 2, reversed: true }, Use { edge: 3, reversed: true }]] };
    let defl = Deflection { linear: 1e-4, angular: 0.5 };
    let out = mesh_body_with(&v, &e, std::slice::from_ref(&face), defl, MeshNurbs { curves: &curves, surfaces: &surfaces, face_pcurves: &[], ..Default::default() });
    let m = out.faces[0].as_ref().expect("meshed");
    let boundary: usize = out.edges.iter().flatten().map(|n| n.points.len()).sum::<usize>() - 4;
    assert!(m.points.len() > boundary, "interior nodes: {} of {}", m.points.len(), boundary);
    let mut worst: f64 = 0.0;
    for t in &m.triangles {
        let c = (m.points[t[0] as usize] + m.points[t[1] as usize] + m.points[t[2] as usize]) / 3.0;
        worst = worst.max(surface.param_of(c, None).1);
    }
    assert!(worst <= 2.0 * defl.linear, "a triangle {worst} m off the surface");
    assert!(m.normals.iter().all(|n| n.z > 0.0), "normals up");
    for t in &m.triangles {
        let (a, b, c) = (m.points[t[0] as usize], m.points[t[1] as usize], m.points[t[2] as usize]);
        assert!((b - a).cross(c - a).z > 0.0, "counter-clockwise about the surface normal");
    }
    let (n0, n2) = (out.edges[0].as_ref().unwrap(), out.edges[2].as_ref().unwrap());
    assert_eq!(m.edge_nodes[0][0].len(), n0.points.len());
    assert_eq!(m.edge_nodes[0][2].len(), n2.points.len());
}

#[test]
fn a_cylinder_piece_under_a_slanted_cut_is_meshed_as_a_grid() {
    use crate::nurbs::NurbsCurve;
    // A cylinder's piece from u 0 to 1.2 above z 0, under the plane z = 0.005 + 0.3 x: its top an ellipse's arc
    // (the circle's arc as a rational quadratic, lifted onto the plane), not a rim, so not a strip.
    let (r, th) = (0.01f64, 1.2f64);
    let lift = |p: DVec3| DVec3::new(p.x, p.y, 0.005 + 0.3 * p.x);
    let arc = [DVec3::new(r, 0.0, 0.0), DVec3::new(r, r * (th / 2.0).tan(), 0.0), DVec3::new(r * th.cos(), r * th.sin(), 0.0)];
    let top = NurbsCurve { degree: 2, knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], poles: arc.iter().map(|&p| lift(p)).collect(), weights: vec![1.0, (th / 2.0).cos(), 1.0], spans: Default::default() };
    let v = vec![arc[0], arc[2], lift(arc[2]), lift(arc[0])];
    let e = vec![
        MeshEdge { curve: Some(Curve::Circle { center: DVec3::ZERO, normal: DVec3::Z, xdir: DVec3::X, radius: r }), v: [0, 1], t0: 0.0, t1: th },
        MeshEdge { curve: Some(Curve::Line), v: [1, 2], t0: 0.0, t1: v[2].z },
        MeshEdge { curve: Some(Curve::Nurbs { index: 0, t0: 0.0, t1: 1.0 }), v: [3, 2], t0: 0.0, t1: 1.0 },
        MeshEdge { curve: Some(Curve::Line), v: [3, 0], t0: 0.0, t1: v[3].z },
    ];
    let face = MeshFace {
        surface: MeshSurface::Cylinder { origin: DVec3::ZERO, axis: DVec3::Z, xdir: DVec3::X, direct: true, radius: r },
        loops: vec![vec![Use { edge: 0, reversed: false }, Use { edge: 1, reversed: false }, Use { edge: 2, reversed: true }, Use { edge: 3, reversed: false }]],
    };
    let defl = Deflection { linear: 1e-5, angular: 0.5 };
    let curves = [top];
    let out = mesh_body_with(&v, &e, std::slice::from_ref(&face), defl, MeshNurbs { curves: &curves, surfaces: &[], face_pcurves: &[], ..Default::default() });
    let m = out.faces[0].as_ref().expect("meshed");
    for t in &m.triangles {
        let (a, b, c) = (m.points[t[0] as usize], m.points[t[1] as usize], m.points[t[2] as usize]);
        let mid = (a + b + c) / 3.0;
        assert!(r - mid.truncate().length() <= 2.0 * defl.linear, "a triangle {} m inside the surface", r - mid.truncate().length());
        let tn = (b - a).cross(c - a);
        assert!(tn.dot(DVec3::new(mid.x, mid.y, 0.0)) > 0.0, "a triangle turned inward");
        assert!(tn.dot(m.normals[t[0] as usize]) > 0.0, "a triangle against its normal");
    }
    for (p, n) in m.points.iter().zip(&m.normals) {
        assert!((r - p.truncate().length()).abs() < 1e-9, "a node off the cylinder");
        assert!((n.dot(DVec3::new(p.x, p.y, 0.0).normalize()) - 1.0).abs() < 1e-9, "a normal not the cylinder's");
    }
    assert_eq!(m.edge_nodes[0][2].len(), out.edges[2].as_ref().unwrap().points.len());
}

#[test]
fn a_whole_cylinder_under_a_slanted_cut_is_meshed_across_its_seam() {
    use crate::nurbs::NurbsCurve;
    // The whole turn under z = 0.005 + 0.3 x: its top a whole ellipse (the circle as nine rational poles,
    // lifted), its seam at u 0 used both ways.
    let r = 0.01f64;
    let lift = |x: f64, y: f64| DVec3::new(x, y, 0.005 + 0.3 * x);
    let corners = [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (-1.0, 1.0), (-1.0, 0.0), (-1.0, -1.0), (0.0, -1.0), (1.0, -1.0), (1.0, 0.0)];
    let w = std::f64::consts::FRAC_1_SQRT_2;
    let top = NurbsCurve {
        degree: 2,
        knots: vec![0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0],
        poles: corners.iter().map(|&(x, y)| lift(r * x, r * y)).collect(),
        weights: (0..9).map(|k| if k % 2 == 1 { w } else { 1.0 }).collect(),
        spans: Default::default(),
    };
    let v = vec![DVec3::new(r, 0.0, 0.0), lift(r, 0.0)];
    let e = vec![
        MeshEdge { curve: Some(Curve::Circle { center: DVec3::ZERO, normal: DVec3::Z, xdir: DVec3::X, radius: r }), v: [0, 0], t0: 0.0, t1: std::f64::consts::TAU },
        MeshEdge { curve: Some(Curve::Nurbs { index: 0, t0: 0.0, t1: 1.0 }), v: [1, 1], t0: 0.0, t1: 1.0 },
        MeshEdge { curve: Some(Curve::Line), v: [0, 1], t0: 0.0, t1: v[1].z },
    ];
    let face = MeshFace {
        surface: MeshSurface::Cylinder { origin: DVec3::ZERO, axis: DVec3::Z, xdir: DVec3::X, direct: true, radius: r },
        loops: vec![vec![Use { edge: 0, reversed: false }, Use { edge: 2, reversed: false }, Use { edge: 1, reversed: true }, Use { edge: 2, reversed: true }]],
    };
    let defl = Deflection { linear: 1e-5, angular: 0.5 };
    let curves = [top];
    let out = mesh_body_with(&v, &e, std::slice::from_ref(&face), defl, MeshNurbs { curves: &curves, surfaces: &[], face_pcurves: &[], ..Default::default() });
    let m = out.faces[0].as_ref().expect("meshed");
    let mut area = 0.0;
    for t in &m.triangles {
        let (a, b, c) = (m.points[t[0] as usize], m.points[t[1] as usize], m.points[t[2] as usize]);
        let mid = (a + b + c) / 3.0;
        assert!(r - mid.truncate().length() <= 2.0 * defl.linear, "a triangle {} m inside the surface", r - mid.truncate().length());
        let tn = (b - a).cross(c - a);
        assert!(tn.dot(DVec3::new(mid.x, mid.y, 0.0)) > 0.0, "a triangle turned inward");
        area += tn.length() / 2.0;
    }
    // The side's area: the mean height (0.005) round the whole turn, less the chords' share.
    let whole = std::f64::consts::TAU * r * 0.005;
    assert!(area < whole && area > whole * (1.0 - 1e-2), "area {area} of {whole}");
    // The seam's two uses: the same points, different nodes.
    let (up, down) = (&m.edge_nodes[0][1], &m.edge_nodes[0][3]);
    assert_eq!(up.len(), 2);
    assert_ne!(up, down);
}

#[test]
fn an_elliptical_edge_is_split_on_its_ellipse_within_the_deflections() {
    let (a, b) = (0.03, 0.01);
    let vertices = vec![DVec3::new(a, 0.0, 0.0)];
    let edge = MeshEdge { curve: Some(Curve::Ellipse { center: DVec3::ZERO, normal: DVec3::Z, xdir: DVec3::X, major: a, minor: b, faces: [(0, 0); 2] }), v: [0, 0], t0: 0.0, t1: std::f64::consts::TAU };
    let defl = Deflection { linear: 1e-4, angular: 0.35 };
    let n = edge_nodes(&vertices, &edge, defl).expect("nodes");
    assert_eq!((n.points.first(), n.points.last()), (Some(&vertices[0]), Some(&vertices[0])));
    for (w, t) in n.points.windows(2).zip(n.params.windows(2)) {
        // On the ellipse, and the chord's middle within the linear deflection of the curve's point there.
        let at = |t: f64| DVec3::new(a * t.cos(), b * t.sin(), 0.0);
        assert!((w[0] - at(t[0])).length() < 1e-12);
        assert!(((w[0] + w[1]) * 0.5 - at(0.5 * (t[0] + t[1]))).length() <= defl.linear, "sag at t {}", t[0]);
    }
}

/// A dome: a profile from the axis down to a 12 mm circle, revolved round z (hat8's Mac mini feet, from a STEP): its
/// loop starts at the pole's degenerate edge (along u, its own parameters 0 to 2π), then down the seam, round the
/// rim, up the seam. Read on by continuity round the unbounded revolution the rim ends a turn on, so the pole's nodes
/// go between the seam's two uses, not at their own 0 to 2π (there the loop crossed itself and the face went to
/// BRepMesh with every face beside it). Meshed, every triangle within the deflection of the surface.
#[test]
fn a_revolved_dome_whose_loop_starts_at_its_pole_is_meshed() {
    use crate::nurbs::NurbsCurve;
    use std::f64::consts::TAU;
    let (h, r) = (0.02, 0.012);
    let profile = NurbsCurve { degree: 2, knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], poles: vec![DVec3::new(0.0, 0.0, h), DVec3::new(r, 0.0, h), DVec3::new(r, 0.0, 0.0)], weights: Vec::new(), spans: Default::default() };
    let v = vec![DVec3::new(0.0, 0.0, h), DVec3::new(r, 0.0, 0.0)];
    let e = vec![
        MeshEdge { curve: Some(Curve::Degenerate), v: [0, 0], t0: 0.0, t1: TAU },
        MeshEdge { curve: Some(Curve::Nurbs { index: 0, t0: 0.0, t1: 1.0 }), v: [0, 1], t0: 0.0, t1: 1.0 },
        MeshEdge { curve: Some(Curve::Circle { center: DVec3::ZERO, normal: DVec3::Z, xdir: DVec3::X, radius: r }), v: [1, 1], t0: 0.0, t1: TAU },
    ];
    let face = MeshFace {
        surface: MeshSurface::Revolution { curve: 0, origin: DVec3::ZERO, axis: DVec3::Z, by: 0.0 },
        loops: vec![vec![Use { edge: 0, reversed: false }, Use { edge: 1, reversed: false }, Use { edge: 2, reversed: false }, Use { edge: 1, reversed: true }]],
    };
    let defl = Deflection { linear: 1e-5, angular: 0.3 };
    let curves = [profile];
    let out = mesh_body_with(&v, &e, std::slice::from_ref(&face), defl, MeshNurbs { curves: &curves, surfaces: &[], face_pcurves: &[], ..Default::default() });
    let m = out.faces[0].as_ref().expect("the dome meshed here");
    for t in &m.triangles {
        let c = (m.points[t[0] as usize] + m.points[t[1] as usize] + m.points[t[2] as usize]) / 3.0;
        // On the dome: its distance from the axis against the profile's at that height (x(z) = r·sqrt(1 - ((z-h)/h)²)
        // for this quadratic's ellipse-like arc is not exact: within the deflection of the meshed profile instead).
        let (rho, z) = (c.truncate().length(), c.z);
        assert!(rho <= r + 1e-9 && (0.0..=h + 1e-9).contains(&z), "a triangle's centre {c:?} off the dome");
    }
    assert!(m.triangles.len() > 20, "{} triangles", m.triangles.len());
}

/// A B-spline dome closed round its axis, its first row of poles one point, its edges with their curves on the face (an
/// imported cap's): the point's edge runs the whole turn from one node to the next, which is no step across the seam. The
/// loop read as one round the surface went to BRepMesh.
#[test]
fn a_bspline_dome_whose_poles_end_in_a_point_is_meshed() {
    use crate::nurbs::{NurbsCurve, NurbsSurface};
    let (h, r, w) = (0.02, 0.012, std::f64::consts::FRAC_1_SQRT_2);
    let turn = [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (-1.0, 1.0), (-1.0, 0.0), (-1.0, -1.0), (0.0, -1.0), (1.0, -1.0), (1.0, 0.0)];
    let weight = |i: usize| if i % 2 == 1 { w } else { 1.0 };
    let (round, down) = (vec![0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0], vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0]);
    let profile = [(0.0, h), (r, h), (r, 0.0)];
    let pole = |i: usize, j: usize| DVec3::new(profile[j].0 * turn[i].0, profile[j].0 * turn[i].1, profile[j].1);
    let surface = NurbsSurface {
        udegree: 2,
        vdegree: 2,
        uknots: round.clone(),
        vknots: down.clone(),
        nu: 9,
        nv: 3,
        poles: (0..9).flat_map(|i| (0..3).map(move |j| pole(i, j))).collect(),
        weights: (0..9).flat_map(|i| [weight(i); 3]).collect(),
    };
    let on_face = |a: (f64, f64), b: (f64, f64)| NurbsCurve { degree: 1, knots: vec![0.0, 0.0, 1.0, 1.0], poles: vec![DVec3::new(a.0, a.1, 0.0), DVec3::new(b.0, b.1, 0.0)], weights: Vec::new(), spans: Default::default() };
    let seam = NurbsCurve { degree: 2, knots: down, poles: (0..3).map(|j| pole(0, j)).collect(), weights: Vec::new(), spans: Default::default() };
    let rim = NurbsCurve { degree: 2, knots: round, poles: (0..9).map(|i| pole(i, 2)).collect(), weights: (0..9).map(weight).collect(), spans: Default::default() };
    let curves = [seam, rim, on_face((0.0, 0.0), (1.0, 0.0)), on_face((1.0, 0.0), (1.0, 1.0)), on_face((0.0, 1.0), (1.0, 1.0)), on_face((0.0, 0.0), (0.0, 1.0))];
    let v = vec![pole(0, 0), pole(0, 2)];
    let nurbs = |index, v| MeshEdge { curve: Some(Curve::Nurbs { index, t0: 0.0, t1: 1.0 }), v, t0: 0.0, t1: 1.0 };
    let e = vec![MeshEdge { curve: Some(Curve::Degenerate), v: [0, 0], t0: 0.0, t1: 1.0 }, nurbs(0, [0, 1]), nurbs(1, [1, 1])];
    let uses = [(2, true), (1, true), (0, false), (1, false)].map(|(edge, reversed)| Use { edge, reversed }).to_vec();
    let face = MeshFace { surface: MeshSurface::Nurbs { index: 0 }, loops: vec![uses] };
    let defl = Deflection { linear: 1e-5, angular: 0.3 };
    let on = [vec![vec![Some(4), Some(5), Some(2), Some(3)]]];
    let out = mesh_body_with(&v, &e, std::slice::from_ref(&face), defl, MeshNurbs { curves: &curves, surfaces: std::slice::from_ref(&surface), face_pcurves: &on, ..Default::default() });
    let m = out.faces[0].as_ref().expect("the dome meshed here");
    let rings: Vec<Vec<DVec3>> = (0..=200).map(|j| (0..=400).map(|i| surface.at(i as f64 / 400.0, j as f64 / 200.0)).collect()).collect();
    let whole: f64 = rings.windows(2).map(|w| w[0].windows(2).zip(w[1].windows(2)).map(|(a, b)| 0.5 * (a[1] - b[0]).cross(b[1] - a[0]).length()).sum::<f64>()).sum();
    let area: f64 = m.triangles.iter().map(|t| t.map(|i| m.points[i as usize])).map(|[a, b, c]| 0.5 * (b - a).cross(c - a).length()).sum();
    assert!((area / whole - 1.0).abs() < 5e-3, "area {area} of {whole}");
}

/// Domes from all but flat to a finger's end, their profile a quarter of an ellipse from the pole to the rim: each keeps
/// its area at every quality, and none is cut finer than that takes.
#[test]
fn a_dome_keeps_its_area_at_every_quality() {
    use crate::nurbs::NurbsCurve;
    let mut wrong = Vec::new();
    for (h, r) in [(0.002, 0.012), (0.006, 0.012), (0.012, 0.012), (0.02, 0.012), (0.03, 0.005)] {
        let w = 0.5f64.sqrt();
        let poles = vec![DVec3::new(0.0, 0.0, h), DVec3::new(r, 0.0, h), DVec3::new(r, 0.0, 0.0)];
        let curves = [NurbsCurve { degree: 2, knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], poles, weights: vec![1.0, w, 1.0], spans: Default::default() }];
        let steps = 20000;
        let at = |i: usize| (0.25 * TAU * i as f64 / steps as f64).sin_cos();
        let whole: f64 = (0..steps).map(|i| (at(i), at(i + 1))).map(|((s, c), (t, d))| 0.5 * TAU * r * (s + t) * (r * (t - s)).hypot(h * (c - d))).sum();
        let v = vec![DVec3::new(0.0, 0.0, h), DVec3::new(r, 0.0, 0.0)];
        let e = vec![
            MeshEdge { curve: Some(Curve::Degenerate), v: [0, 0], t0: 0.0, t1: TAU },
            MeshEdge { curve: Some(Curve::Nurbs { index: 0, t0: 0.0, t1: 1.0 }), v: [0, 1], t0: 0.0, t1: 1.0 },
            MeshEdge { curve: Some(Curve::Circle { center: DVec3::ZERO, normal: DVec3::Z, xdir: DVec3::X, radius: r }), v: [1, 1], t0: 0.0, t1: TAU },
        ];
        let uses = [(0, false), (1, false), (2, false), (1, true)].map(|(edge, reversed)| Use { edge, reversed }).to_vec();
        let face = MeshFace { surface: MeshSurface::Revolution { curve: 0, origin: DVec3::ZERO, axis: DVec3::Z, by: 0.0 }, loops: vec![uses] };
        for (q, most) in [(6.0, 400), (3.0, 1000), (1.0, 6000), (0.24, 60000)] {
            let defl = Deflection { linear: 2.0 * r * q, angular: TAU / 36.0 * q };
            let out = mesh_body_with(&v, &e, std::slice::from_ref(&face), defl, MeshNurbs { curves: &curves, ..Default::default() });
            let Some(m) = out.faces[0].as_ref() else {
                wrong.push(format!("{h} x {r} at {q}: not meshed"));
                continue;
            };
            let corners = |t: &[u32; 3]| t.map(|i| m.points[i as usize]);
            if m.triangles.iter().map(corners).any(|[a, b, c]| a == b || b == c || c == a) {
                wrong.push(format!("{h} x {r} at {q}: a triangle with two corners at the pole"));
            }
            let sum: f64 = m.triangles.iter().map(corners).map(|[a, b, c]| (b - a).cross(c - a).length() / 2.0).sum();
            if (sum / whole - 1.0).abs() > 1.05 * area_off(defl) || m.triangles.len() > most {
                wrong.push(format!("{h} x {r} at {q}: its area {:+.4} off, {:.4} allowed, {} triangles", sum / whole - 1.0, area_off(defl), m.triangles.len()));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A revolved band with a hole at 200° round (hat8's Mac mini vent band: 107 holes): the hole's ring reads on from its
/// own first node, where the angle round the axis is negative, while the outer loop runs 0 to 2π: moved a whole turn
/// into the outer loop's span, the face meshes (it was refused, and BRepMesh took it with its neighbours).
#[test]
fn a_revolved_band_with_a_hole_past_half_a_turn_is_meshed() {
    use crate::nurbs::NurbsCurve;
    use std::f64::consts::TAU;
    let (r, h) = (0.01, 0.03);
    let profile = NurbsCurve { degree: 1, knots: vec![0.0, 0.0, 1.0, 1.0], poles: vec![DVec3::new(r, 0.0, 0.0), DVec3::new(r, 0.0, h)], weights: Vec::new(), spans: Default::default() };
    let at = |deg: f64, z: f64| DVec3::new(r * deg.to_radians().cos(), r * deg.to_radians().sin(), z);
    let mut v = vec![DVec3::new(r, 0.0, 0.0), DVec3::new(r, 0.0, h)];
    let mut e = vec![
        MeshEdge { curve: Some(Curve::Circle { center: DVec3::ZERO, normal: DVec3::Z, xdir: DVec3::X, radius: r }), v: [0, 0], t0: 0.0, t1: TAU },
        MeshEdge { curve: Some(Curve::Nurbs { index: 0, t0: 0.0, t1: 1.0 }), v: [0, 1], t0: 0.0, t1: 1.0 },
        MeshEdge { curve: Some(Curve::Circle { center: DVec3::new(0.0, 0.0, h), normal: DVec3::Z, xdir: DVec3::X, radius: r }), v: [1, 1], t0: 0.0, t1: TAU },
    ];
    // The hole: a hexagon round (200°, 15 mm), its corners on the band, clockwise seen from outside.
    let corners: Vec<DVec3> = (0..6).map(|k| {
        let a = -(k as f64) * TAU / 6.0;
        at(200.0 + 12.0 * a.cos(), 0.015 + 0.004 * a.sin())
    }).collect();
    let first = v.len() as u32;
    v.extend(corners);
    let mut hole = Vec::new();
    for k in 0..6u32 {
        e.push(MeshEdge { curve: Some(Curve::Line), v: [first + k, first + (k + 1) % 6], t0: 0.0, t1: 1.0 });
        hole.push(Use { edge: e.len() as u32 - 1, reversed: false });
    }
    let face = MeshFace {
        surface: MeshSurface::Revolution { curve: 0, origin: DVec3::ZERO, axis: DVec3::Z, by: 0.0 },
        loops: vec![vec![Use { edge: 0, reversed: false }, Use { edge: 1, reversed: false }, Use { edge: 2, reversed: true }, Use { edge: 1, reversed: true }], hole],
    };
    let defl = Deflection { linear: 1e-5, angular: 0.3 };
    let curves = [profile];
    let out = mesh_body_with(&v, &e, std::slice::from_ref(&face), defl, MeshNurbs { curves: &curves, surfaces: &[], face_pcurves: &[], ..Default::default() });
    let m = out.faces[0].as_ref().expect("the band meshed here");
    // None of it inside the hole: no triangle's centre within the hexagon's angles and heights.
    for t in &m.triangles {
        let c = (m.points[t[0] as usize] + m.points[t[1] as usize] + m.points[t[2] as usize]) / 3.0;
        let deg = c.y.atan2(c.x).to_degrees().rem_euclid(360.0);
        assert!(!((195.0..205.0).contains(&deg) && (0.014..0.016).contains(&c.z)), "a triangle in the hole at {deg}°, z {}", c.z);
    }
}

/// A drill point as imported (a user's gripper housing, lead 11-18): a ~1 mm cone from its apex up to a rim, its seam a
/// straight B-spline, so not a strip: the grid takes it with the rim's columns and a few rows. At the apex the ring's
/// radius rounds to ±1e-18 and the normal flipped with it there: rows µm apart toward the apex, 25k triangles. Several
/// radii and drill angles, so the rounding goes both ways.
#[test]
fn a_cone_ending_at_its_apex_is_meshed_without_rows_crowding_the_apex() {
    use crate::nurbs::NurbsCurve;
    use std::f64::consts::TAU;
    for r in [0.001f64, 0.001007, 0.0007, 0.0013] {
        for deg in [59.0f64, 60.5, 62.0] {
            let a = deg.to_radians();
            let apex = DVec3::new(0.0, 0.0, -r / a.tan());
            let seam = NurbsCurve { degree: 1, knots: vec![0.0, 0.0, 1.0, 1.0], poles: vec![apex, DVec3::new(r, 0.0, 0.0)], weights: Vec::new(), spans: Default::default() };
            let v = vec![apex, DVec3::new(r, 0.0, 0.0)];
            let e = vec![
                MeshEdge { curve: Some(Curve::Degenerate), v: [0, 0], t0: 0.0, t1: TAU },
                MeshEdge { curve: Some(Curve::Nurbs { index: 0, t0: 0.0, t1: 1.0 }), v: [0, 1], t0: 0.0, t1: 1.0 },
                MeshEdge { curve: Some(Curve::Circle { center: DVec3::ZERO, normal: DVec3::Z, xdir: DVec3::X, radius: r }), v: [1, 1], t0: 0.0, t1: TAU },
            ];
            let surface = MeshSurface::Cone { origin: DVec3::ZERO, axis: DVec3::Z, xdir: DVec3::X, direct: true, radius: r, angle: a };
            let loops = [
                vec![Use { edge: 0, reversed: false }, Use { edge: 1, reversed: false }, Use { edge: 2, reversed: true }, Use { edge: 1, reversed: true }],
                vec![Use { edge: 0, reversed: true }, Use { edge: 1, reversed: false }, Use { edge: 2, reversed: false }, Use { edge: 1, reversed: true }],
            ];
            // The display's deflections: the body's size, 72 segments a turn (BRepMesh's angle twice the turn).
            let defl = Deflection { linear: 3.0 * r, angular: 2.0 * TAU / 72.0 };
            let curves = [seam];
            let mut meshed = 0;
            for l in loops {
                let face = MeshFace { surface, loops: vec![l] };
                let out = mesh_body_with(&v, &e, std::slice::from_ref(&face), defl, MeshNurbs { curves: &curves, surfaces: &[], face_pcurves: &[], ..Default::default() });
                let Some(m) = out.faces[0].as_ref() else { continue };
                meshed += 1;
                let rim = out.edges[2].as_ref().unwrap().points.len();
                assert!(m.triangles.len() <= 4 * rim, "r {r}, {deg}°: {} triangles for a rim of {rim} nodes", m.triangles.len());
            }
            assert!(meshed > 0, "r {r}, {deg}°: the cone meshed here");
        }
    }
}

#[test]
fn a_face_with_a_slit_narrower_than_its_steps_sag_is_meshed_whole() {
    use crate::nurbs::{NurbsCurve, NurbsSurface};
    // A flat B-spline face, 100 x 50 mm, a curved slit 0.1 mm wide cut into its front side (the front went black:
    // the slit's sides crossed between their nodes).
    let mm = |x: f64, y: f64| DVec3::new(x, y, 0.0) * 1e-3;
    let k = vec![0.0, 0.0, 1.0, 1.0];
    let surfaces = [NurbsSurface { udegree: 1, vdegree: 1, uknots: k.clone(), vknots: k, nu: 2, nv: 2, poles: vec![mm(0.0, 0.0), mm(0.0, 50.0), mm(100.0, 0.0), mm(100.0, 50.0)], weights: Vec::new() }];
    let curve = |poles: Vec<DVec3>| NurbsCurve { degree: 3, knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], poles, weights: Vec::new(), spans: Default::default() };
    let curves = [curve(vec![mm(40.0, 0.0), mm(40.0, 25.0), mm(48.0, 30.0), mm(70.0, 30.0)]), curve(vec![mm(70.0, 29.9), mm(48.1, 29.9), mm(40.1, 24.9), mm(40.1, 0.0)])];
    let v = vec![mm(0.0, 0.0), mm(40.0, 0.0), mm(70.0, 30.0), mm(70.0, 29.9), mm(40.1, 0.0), mm(100.0, 0.0), mm(100.0, 50.0), mm(0.0, 50.0)];
    let line = |a: u32, b: u32| MeshEdge { curve: Some(Curve::Line), v: [a, b], t0: 0.0, t1: 1.0 };
    let side = |index: u32, a: u32, b: u32| MeshEdge { curve: Some(Curve::Nurbs { index, t0: 0.0, t1: 1.0 }), v: [a, b], t0: 0.0, t1: 1.0 };
    let e = vec![line(0, 1), side(0, 1, 2), line(2, 3), side(1, 3, 4), line(4, 5), line(5, 6), line(6, 7), line(7, 0)];
    let uses = |r: bool| (0..8).map(|edge| Use { edge: if r { 7 - edge } else { edge }, reversed: r }).collect::<Vec<_>>();
    // The plate's front, and a flat face on the same edges, meshed as a plane.
    let faces = [MeshFace { surface: MeshSurface::Nurbs { index: 0 }, loops: vec![uses(false)] }, MeshFace { surface: MeshSurface::Plane { origin: DVec3::ZERO, normal: DVec3::Z, xdir: DVec3::X }, loops: vec![uses(true)] }];
    for q in [6.0, 3.0, 1.0, 0.24] {
        let defl = Deflection { linear: 0.1 * q, angular: TAU / 36.0 * q };
        let out = mesh_body_with(&v, &e, &faces, defl, MeshNurbs { curves: &curves, surfaces: &surfaces, face_pcurves: &[], ..Default::default() });
        // (The slit by its sides' nodes: 0.1 mm wide, their steps' sag on either side of it.)
        let ring: Vec<DVec3> = [1usize, 3].iter().flat_map(|&i| out.edges[i].as_ref().unwrap().points.clone()).collect();
        let slit = 0.5 * (0..ring.len()).map(|i| ring[i].cross(ring[(i + 1) % ring.len()]).z).sum::<f64>().abs();
        for f in 0..2 {
            let m = out.faces[f].as_ref().unwrap_or_else(|| panic!("face {f} meshed at {q}"));
            assert!((area(m, DVec3::Z) - (0.005 - slit)).abs() < 1e-9, "face {f} at {q}: {} m² beside a slit of {slit}", area(m, DVec3::Z));
        }
    }
}

#[test]
fn a_face_across_the_seam_of_a_closed_bspline_is_meshed() {
    use crate::nurbs::NurbsSurface;
    // A quarter of a round wall 20 mm in radius and 30 mm high, a rational B-spline closed at angle 0: the face runs from
    // -45° to 45°, past the seam, without an edge on it. A hole in it, all past the seam.
    let (r, h, w) = (0.02, 0.03, 0.5f64.sqrt());
    let ring = [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (-1.0, 1.0), (-1.0, 0.0), (-1.0, -1.0), (0.0, -1.0), (1.0, -1.0), (1.0, 0.0)];
    let surfaces = [NurbsSurface {
        udegree: 2,
        vdegree: 1,
        uknots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 3.0, 3.0, 4.0, 4.0, 4.0],
        vknots: vec![0.0, 0.0, 1.0, 1.0],
        nu: 9,
        nv: 2,
        poles: ring.iter().flat_map(|&(x, y)| [0.0, h].map(|z| DVec3::new(r * x, r * y, z))).collect(),
        weights: (0..18).map(|k| if (k / 2) % 2 == 1 { w } else { 1.0 }).collect(),
    }];
    let at = |deg: f64, z: f64| DVec3::new(r * deg.to_radians().cos(), r * deg.to_radians().sin(), z);
    let v = vec![at(-45.0, 0.0), at(45.0, 0.0), at(45.0, h), at(-45.0, h), at(10.0, 0.01), at(30.0, 0.01), at(30.0, 0.02), at(10.0, 0.02)];
    let arc = |z: f64, from: f64, to: f64, a: u32, b: u32| {
        let xdir = at(from, 0.0) / r;
        MeshEdge { curve: Some(Curve::Circle { center: DVec3::Z * z, normal: DVec3::Z, xdir, radius: r }), v: [a, b], t0: 0.0, t1: (to - from).to_radians() }
    };
    let line = |a: u32, b: u32| MeshEdge { curve: Some(Curve::Line), v: [a, b], t0: 0.0, t1: 1.0 };
    let e = vec![arc(0.0, -45.0, 45.0, 0, 1), line(1, 2), arc(h, -45.0, 45.0, 3, 2), line(3, 0), arc(0.01, 10.0, 30.0, 4, 5), line(5, 6), arc(0.02, 10.0, 30.0, 7, 6), line(7, 4)];
    let l = |k: u32| vec![Use { edge: k, reversed: false }, Use { edge: k + 1, reversed: false }, Use { edge: k + 2, reversed: true }, Use { edge: k + 3, reversed: false }];
    let face = MeshFace { surface: MeshSurface::Nurbs { index: 0 }, loops: vec![l(0), l(4)] };
    let out = mesh_body_with(&v, &e, std::slice::from_ref(&face), Deflection { linear: 1.0, angular: 0.1 }, MeshNurbs { curves: &[], surfaces: &surfaces, face_pcurves: &[], ..Default::default() });
    let m = out.faces[0].as_ref().expect("meshed");
    let out_of = |p: DVec3| DVec3::new(p.x, p.y, 0.0).normalize();
    let area: f64 = m.triangles.iter().map(|t| {
        let [a, b, c] = t.map(|i| m.points[i as usize]);
        (b - a).cross(c - a).dot(out_of(a + b + c)) / 2.0
    }).sum();
    let whole = r * (90f64.to_radians() * h - 20f64.to_radians() * 0.01);
    assert!((area - whole).abs() < 0.005 * whole, "{area} m² of {whole}");
    assert!(m.points.iter().zip(&m.normals).all(|(p, n)| n.dot(out_of(*p)) > 0.999), "its normals the wall's");
}

#[test]
fn an_outline_that_touches_itself_at_a_node_is_triangulated() {
    // A square with a sliver at its corner, outside it and into it (both ends of the sliver's sides
    // at one vertex of the outline).
    for (sliver, area, triangles) in [([(14.0, 12.0), (12.0, 14.0)], 106.0, 3), ([(8.0, 4.0), (4.0, 8.0)], 84.0, 5)] {
        let pts: Vec<cdt::Pt> = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), sliver[0], sliver[1], (10.0, 10.0), (0.0, 10.0)].map(|(x, y)| cdt::Pt { x, y }).to_vec();
        let t = cdt::triangulate(&pts, &[(0..7).collect()]).expect("triangulated");
        let sum: f64 = t.iter().map(|t| {
            let [a, b, c] = t.map(|i| pts[i as usize]);
            ((b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)) / 2.0
        }).sum();
        assert_eq!((t.len(), sum), (triangles, area));
    }
}

#[test]
fn a_bspline_face_that_runs_out_to_a_tip_is_meshed() {
    use crate::nurbs::{NurbsCurve, NurbsSurface};
    // A fillet's band, its arc shrinking from 3 mm to 30 nm over 14 mm: the last arc's ends are
    // two vertices the surface can't tell apart.
    let arc = |z: f64, r: f64| [DVec3::new(r, 0.0, z), DVec3::new(r, r, z), DVec3::new(0.0, r, z)];
    let (big, tip) = (arc(0.0, 2e-3), arc(0.014, 2e-8));
    let (one, line) = (vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], vec![0.0, 0.0, 1.0, 1.0]);
    let w = 0.5f64.sqrt();
    let poles = (0..3).flat_map(|k| [big[k], tip[k]]).collect();
    let surfaces = [NurbsSurface { udegree: 2, vdegree: 1, uknots: one.clone(), vknots: line.clone(), nu: 3, nv: 2, poles, weights: vec![1.0, 1.0, w, w, 1.0, 1.0] }];
    let round = |p: [DVec3; 3]| NurbsCurve { degree: 2, knots: one.clone(), poles: p.to_vec(), weights: vec![1.0, w, 1.0], spans: Default::default() };
    let side = |a: DVec3, b: DVec3| NurbsCurve { degree: 1, knots: line.clone(), poles: vec![a, b], weights: Vec::new(), spans: Default::default() };
    let curves = [round(big), side(big[2], tip[2]), round(tip), side(big[0], tip[0])];
    let v = vec![big[0], big[2], tip[2], tip[0]];
    let e: Vec<MeshEdge> = [(0, 1), (1, 2), (3, 2), (0, 3)].iter().enumerate().map(|(k, &(a, b))| MeshEdge { curve: Some(Curve::Nurbs { index: k as u32, t0: 0.0, t1: 1.0 }), v: [a, b], t0: 0.0, t1: 1.0 }).collect();
    let uses = [(0, false), (1, false), (2, true), (3, true)].map(|(edge, reversed)| Use { edge, reversed }).to_vec();
    let face = MeshFace { surface: MeshSurface::Nurbs { index: 0 }, loops: vec![uses] };
    for q in [6.0, 3.0, 1.0, 0.24] {
        let defl = Deflection { linear: 0.014 * q, angular: TAU / 36.0 * q };
        let out = mesh_body_with(&v, &e, std::slice::from_ref(&face), defl, MeshNurbs { curves: &curves, surfaces: &surfaces, face_pcurves: &[], ..Default::default() });
        let m = out.faces[0].as_ref().unwrap_or_else(|| panic!("meshed at {q}"));
        let sum: f64 = m.triangles.iter().map(|t| {
            let [a, b, c] = t.map(|i| m.points[i as usize]);
            (b - a).cross(c - a).length() / 2.0
        }).sum();
        // A cone's quarter: half its arc by its slant height.
        let whole = 0.5 * (2e-3 * TAU / 4.0) * 0.014f64.hypot(2e-3);
        assert!((sum - whole).abs() < 0.12 * whole, "{sum} m² of {whole} at {q}");
    }
}

#[test]
fn an_outline_that_crosses_itself_is_triangulated_with_its_lobe_wound_the_other_way() {
    use cdt::Pt;
    let pt = |x: f64, y: f64| Pt { x, y };
    // A square whose outline runs on past its corner round a sliver turned inside out (an imported plate's), and one whose
    // two sides cross a little before it.
    let met = vec![pt(0.0, 0.0), pt(100.0, 0.0), pt(100.0, 100.0), pt(0.0, 100.0), pt(0.0, 0.0), pt(-3.0, 0.1), pt(-5.0, 0.0), pt(-3.0, 0.4)];
    let crossed = vec![pt(-0.1, 0.01), pt(100.0, 0.0), pt(100.0, 100.0), pt(0.05, 100.0), pt(0.0, -0.01), pt(-0.05, 0.0)];
    for (name, pts) in [("met", met), ("crossed", crossed)] {
        let ring = vec![(0..pts.len()).collect::<Vec<_>>()];
        assert!(cdt::triangulate(&pts, &ring).is_none(), "{name}: not a plain outline");
        let tris = cdt::triangulate_lobes(&pts, &ring, &[], &|a, b| pts[a] == pts[b]).unwrap_or_else(|| panic!("{name}: triangulated"));
        // Every side of the outline has one triangle on it, run the outline's way; no other side is open.
        let at = |i: usize| (pts[i].x.to_bits(), pts[i].y.to_bits());
        let mut open: std::collections::HashMap<_, i32> = Default::default();
        for t in &tris {
            for k in 0..3 {
                let (a, b) = (at(t[k] as usize), at(t[(k + 1) % 3] as usize));
                *open.entry((a, b)).or_insert(0) += 1;
                *open.entry((b, a)).or_insert(0) -= 1;
            }
        }
        for k in 0..pts.len() {
            *open.entry((at(k), at((k + 1) % pts.len()))).or_insert(0) -= 1;
            *open.entry((at((k + 1) % pts.len()), at(k))).or_insert(0) += 1;
        }
        assert!(open.values().all(|n| *n == 0), "{name}: {tris:?}");
    }
}

#[test]
fn a_narrow_face_keeps_its_area_at_every_quality() {
    // The lens between two arcs on one chord, 60 mm long and 1.6 mm wide: a step's sag is much of its width (a fillet's
    // narrow end was half its area at the coarsest quality).
    let (r0, r1, c) = (0.05f64, 0.07f64, 0.03f64);
    let v = vec![DVec3::new(-c, 0.0, 0.0), DVec3::new(c, 0.0, 0.0)];
    let arc = |r: f64| {
        let (low, half) = (-(r * r - c * c).sqrt(), (c / r).asin());
        let xdir = DVec3::new(-half.sin(), half.cos(), 0.0);
        MeshEdge { curve: Some(Curve::Circle { center: DVec3::Y * low, normal: DVec3::NEG_Z, xdir, radius: r }), v: [0, 1], t0: 0.0, t1: 2.0 * half }
    };
    let cap = |r: f64| r * r * (c / r).asin() - c * (r * r - c * c).sqrt();
    let want = cap(r0) - cap(r1);
    let e = vec![arc(r0), arc(r1)];
    let face = MeshFace { surface: MeshSurface::Plane { origin: DVec3::ZERO, normal: DVec3::Z, xdir: DVec3::X }, loops: vec![vec![Use { edge: 1, reversed: false }, Use { edge: 0, reversed: true }]] };
    for (q, off) in [(6.0, 0.05), (3.0, 0.013), (1.0, 0.006), (0.24, 0.006)] {
        let out = mesh_body(&v, &e, std::slice::from_ref(&face), Deflection { linear: 0.1 * q, angular: TAU / 36.0 * q });
        let m = out.faces[0].as_ref().unwrap_or_else(|| panic!("meshed at {q}"));
        let a = area(m, DVec3::Z);
        assert!((a - want).abs() <= off * want, "at {q}: {a} m² of {want}");
    }
}

#[test]
fn a_flat_sliver_between_two_splines_keeps_its_area() {
    use crate::nurbs::NurbsCurve;
    // Two curves of degree 8 between the same ends, bent most in one place, a hair to a millimetre and a half apart: the
    // steps there lose more than a round's.
    let mut wrong = Vec::new();
    for case in 0..240usize {
        let at = |k: usize| ((case * 7919 + k * 104_729) % 1000) as f64 / 1000.0;
        let (long, wide) = (10.0 + 50.0 * at(1), 0.05 * 30f64.powf(at(2)));
        let (bow, peak) = (long * (0.05 + 0.4 * at(3)), 1 + case % 7);
        let curve = |off: f64| {
            let high = |k: usize| if k == 0 || k == 8 { 0.0 } else { bow * if k == peak { 2.0 } else { 0.25 } + off * [0.0, 1.0, 1.5, 2.0, 2.0, 2.0, 1.5, 1.0][k] };
            let poles = (0..9).map(|k| DVec3::new(long * k as f64 / 8.0, high(k), 0.0) * 1e-3).collect();
            NurbsCurve { degree: 8, knots: [vec![0.0; 9], vec![1.0; 9]].concat(), poles, weights: Vec::new(), spans: Default::default() }
        };
        let curves = [curve(0.0), curve(wide)];
        let v = vec![DVec3::ZERO, DVec3::X * long * 1e-3];
        let e: Vec<MeshEdge> = (0..2).map(|index| MeshEdge { curve: Some(Curve::Nurbs { index, t0: 0.0, t1: 1.0 }), v: [0, 1], t0: 0.0, t1: 1.0 }).collect();
        let face = MeshFace { surface: MeshSurface::Plane { origin: DVec3::ZERO, normal: DVec3::Z, xdir: DVec3::X }, loops: vec![vec![Use { edge: 0, reversed: false }, Use { edge: 1, reversed: true }]] };
        let under = |c: &NurbsCurve| (0..4000).map(|k| [k, k + 1].map(|k| c.derivs(k as f64 / 4000.0)[0])).map(|[a, b]| (b.x - a.x) * (a.y + b.y) / 2.0).sum::<f64>();
        let want = under(&curves[1]) - under(&curves[0]);
        for q in [6.0, 3.0, 1.0, 0.24] {
            let defl = Deflection { linear: 1e-4 * q, angular: TAU / 36.0 * q };
            let out = mesh_body_with(&v, &e, std::slice::from_ref(&face), defl, MeshNurbs { curves: &curves, ..Default::default() });
            let off = out.faces[0].as_ref().map_or(f64::NAN, |m| area(m, DVec3::Z) / want - 1.0);
            if off.is_nan() || off.abs() > 1.05 * area_off(defl) {
                wrong.push(format!("{long:.1} x {wide:.2}, bow {bow:.1} at {peak}, quality {q}: {off:+.4} of {:.4}", area_off(defl)));
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn a_copy_of_an_edge_takes_its_finer_steps() {
    // The lens' upper arc, and its copy 1 m up on a face that asks for nothing: a pattern's hole, whose first one's mesh
    // both have.
    let (r0, r1, c) = (0.05f64, 0.07f64, 0.03f64);
    let arc = |r: f64, z: f64, v: [u32; 2]| {
        let (low, half) = (-(r * r - c * c).sqrt(), (c / r).asin());
        let center = DVec3::new(0.0, low, z);
        MeshEdge { curve: Some(Curve::Circle { center, normal: DVec3::NEG_Z, xdir: DVec3::new(-half.sin(), half.cos(), 0.0), radius: r }), v, t0: 0.0, t1: 2.0 * half }
    };
    let at = |x: f64, y: f64, z: f64| DVec3::new(x, y, z);
    let v = vec![at(-c, 0.0, 0.0), at(c, 0.0, 0.0), at(-c, 0.0, 1.0), at(c, 0.0, 1.0), at(-c, -1.0, 1.0), at(c, -1.0, 1.0)];
    let line = |a: u32, b: u32| MeshEdge { curve: Some(Curve::Line), v: [a, b], t0: 0.0, t1: 1.0 };
    let e = vec![arc(r0, 0.0, [0, 1]), arc(r1, 0.0, [0, 1]), arc(r0, 1.0, [2, 3]), line(2, 4), line(4, 5), line(5, 3)];
    let face = |low: &[u32], high: u32, z: f64| MeshFace {
        surface: MeshSurface::Plane { origin: DVec3::Z * z, normal: DVec3::Z, xdir: DVec3::X },
        loops: vec![low.iter().map(|&edge| Use { edge, reversed: false }).chain([Use { edge: high, reversed: true }]).collect()],
    };
    let faces = [face(&[1], 0, 0.0), face(&[3, 4, 5], 2, 1.0)];
    let defl = Deflection { linear: 0.6, angular: TAU / 6.0 };
    let steps = |copies: &[u32]| {
        let out = mesh_body_with(&v, &e, &faces, defl, MeshNurbs { copies, ..Default::default() });
        assert!(out.faces.iter().all(|f| f.is_some()));
        [0, 2].map(|k| out.edges[k].as_ref().expect("its nodes").points.len())
    };
    let ([lens, own], [first, copy]) = (steps(&[]), steps(&[0, 1, 0, 3, 4, 5]));
    assert!(lens > own && first == lens && copy == lens, "{lens} {own}, {first} {copy}");
}

#[test]
fn a_copy_of_a_ring_s_circle_is_split_as_it_is() {
    // A flat ring's inner circle takes the outer one's steps; its copy 1 m up, round a disc, has them too: the disc's
    // neighbour there is a copy of the ring, on the ring's own mesh.
    let v = vec![DVec3::X * 0.05, DVec3::X * 0.049, DVec3::new(0.049, 0.0, 1.0)];
    let circle = |z: f64, radius: f64, k: u32| MeshEdge { curve: Some(Curve::Circle { center: DVec3::Z * z, normal: DVec3::Z, xdir: DVec3::X, radius }), v: [k, k], t0: 0.0, t1: TAU };
    let e = vec![circle(0.0, 0.05, 0), circle(0.0, 0.049, 1), circle(1.0, 0.049, 2)];
    let face = |z: f64, loops: Vec<Vec<Use>>| MeshFace { surface: MeshSurface::Plane { origin: DVec3::Z * z, normal: DVec3::Z, xdir: DVec3::X }, loops };
    let faces = [face(0.0, vec![vec![Use { edge: 0, reversed: false }], vec![Use { edge: 1, reversed: true }]]), face(1.0, vec![vec![Use { edge: 2, reversed: false }]])];
    let steps = |copies: &[u32]| {
        let out = mesh_body_with(&v, &e, &faces, Deflection { linear: 1e-3, angular: 1.0 }, MeshNurbs { copies, ..Default::default() });
        assert!(out.faces.iter().all(|f| f.is_some()));
        [1, 2].map(|k| out.edges[k].as_ref().expect("its nodes").params.clone())
    };
    let ([ring, own], [first, copy]) = (steps(&[]), steps(&[0, 1, 1]));
    assert!(ring.len() > own.len(), "{} {}", ring.len(), own.len());
    assert!(first == ring && copy == ring, "{} {} of {}", first.len(), copy.len(), ring.len());
}

#[test]
fn two_shallow_curves_of_one_step_each_are_split() {
    // Between the same two points: both of its ends are corners of the two. They meet there, and cross nowhere.
    use crate::nurbs::NurbsCurve;
    let bow = |high: f64| NurbsCurve { degree: 2, knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], poles: vec![DVec3::ZERO, DVec3::new(0.005, high, 0.0), DVec3::X * 0.01], weights: Vec::new(), spans: Default::default() };
    let v = vec![DVec3::ZERO, DVec3::X * 0.01];
    let e: Vec<MeshEdge> = (0..2).map(|index| MeshEdge { curve: Some(Curve::Nurbs { index, t0: 0.0, t1: 1.0 }), v: [0, 1], t0: 0.0, t1: 1.0 }).collect();
    let face = MeshFace { surface: MeshSurface::Plane { origin: DVec3::ZERO, normal: DVec3::Z, xdir: DVec3::X }, loops: vec![vec![Use { edge: 0, reversed: false }, Use { edge: 1, reversed: true }]] };
    let curves = [bow(1e-4), bow(3e-4)];
    let out = mesh_body_with(&v, &e, std::slice::from_ref(&face), Deflection { linear: 0.01, angular: 2.0 }, MeshNurbs { curves: &curves, ..Default::default() });
    // (A third of the way from its chord to its poles' lines.)
    let want = 2.0 / 3.0 * 0.01 * 1e-4;
    let a = area(out.faces[0].as_ref().expect("meshed"), DVec3::Z);
    assert!((a - want).abs() <= 0.3 * want, "{a} m² of {want}");
}

#[test]
fn steps_that_bring_a_face_no_nearer_are_asked_for_no_more() {
    // A few at a time of an outline of 40: looked at once they are a quarter of it.
    let ask = |was, missed| AskedFor::more(was, missed, 5, 40);
    let few = ask(ask(None, 1.0), 0.99);
    assert!(few.is_some_and(|a| a.steps == 10 && a.missed == 1.0), "since the first of them");
    assert!(ask(few, 0.98).is_none(), "ten steps for nothing");
    let again = ask(few, 0.5);
    assert!(again.is_some_and(|a| a.steps == 5 && a.missed == 0.5), "nearer: it goes on from there");
    // A few at a time of a long outline, too much one time and too little the next.
    let long = |was, missed| AskedFor::more(was, missed, 5, 4000);
    let once = long(long(None, 1.0), -0.99);
    assert!(once.is_some() && long(once, 0.98).is_none(), "twice for nothing");
}

/// A patch whose outline runs past the surface's corner: the nodes out there have the corner's parameters, all of them.
#[test]
fn an_outline_past_its_surfaces_corner_has_a_triangle_on_every_side() {
    use crate::nurbs::NurbsSurface;
    let ends = vec![0.0, 0.0, 1.0, 1.0];
    let poles = vec![DVec3::ZERO, DVec3::Y * 0.01, DVec3::X * 0.01, DVec3::new(0.01, 0.01, 1e-3)];
    let surfaces = [NurbsSurface { udegree: 1, vdegree: 1, uknots: ends.clone(), vknots: ends, nu: 2, nv: 2, poles, weights: vec![1.0; 4] }];
    let past = |x: f64, y: f64| DVec3::new(0.01 + x * 1e-7, 0.01 + y * 1e-7, 1e-3);
    let v = [DVec3::ZERO, DVec3::X * 0.01, past(2.0, 0.5), past(2.0, 2.0), past(0.5, 2.0), DVec3::Y * 0.01];
    let n = v.len() as u32;
    let e: Vec<MeshEdge> = (0..n).map(|k| MeshEdge { curve: Some(Curve::Line), v: [k, (k + 1) % n], t0: 0.0, t1: 1.0 }).collect();
    let face = MeshFace { surface: MeshSurface::Nurbs { index: 0 }, loops: vec![(0..n).map(|edge| Use { edge, reversed: false }).collect()] };
    let out = mesh_body_with(&v, &e, &[face], Deflection { linear: 0.014, angular: TAU / 36.0 }, MeshNurbs { surfaces: &surfaces, ..Default::default() });
    let m = out.faces[0].as_ref().expect("meshed");
    let node = |i: u32| v.iter().position(|p| p.distance(m.points[i as usize]) < 1e-9);
    let sides: Vec<_> = m.triangles.iter().flat_map(|t| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])]).map(|(a, b)| (node(a), node(b))).collect();
    let open: Vec<_> = (0..v.len()).filter(|&k| !sides.contains(&(Some(k), Some((k + 1) % v.len())))).collect();
    assert!(open.is_empty(), "no triangle on the outline's sides {open:?}");
}

#[test]
fn an_outline_that_meets_itself_has_no_triangle_over_another() {
    use crate::nurbs::NurbsSurface;
    // Two triangles, tip to tip: the second one's tip is the first one's node.
    let ends = vec![0.0, 0.0, 1.0, 1.0];
    let poles = vec![DVec3::ZERO, DVec3::Y * 0.01, DVec3::X * 0.01, DVec3::new(0.01, 0.01, 0.0)];
    let surfaces = [NurbsSurface { udegree: 1, vdegree: 1, uknots: ends.clone(), vknots: ends, nu: 2, nv: 2, poles, weights: vec![1.0; 4] }];
    let v = [(0.001, 0.001), (0.009, 0.001), (0.005, 0.004), (0.009, 0.007), (0.001, 0.007), (0.005, 0.004)].map(|(x, y)| DVec3::new(x, y, 0.0));
    let n = v.len() as u32;
    let e: Vec<MeshEdge> = (0..n).map(|k| MeshEdge { curve: Some(Curve::Line), v: [k, (k + 1) % n], t0: 0.0, t1: 1.0 }).collect();
    let face = MeshFace { surface: MeshSurface::Nurbs { index: 0 }, loops: vec![(0..n).map(|edge| Use { edge, reversed: false }).collect()] };
    let out = mesh_body_with(&v, &e, &[face], Deflection { linear: 0.014, angular: TAU / 36.0 }, MeshNurbs { surfaces: &surfaces, ..Default::default() });
    let m = out.faces[0].as_ref().expect("meshed");
    let (a, want) = (area(m, DVec3::Z), 2.4e-5);
    assert!((a - want).abs() < 1e-9, "{a} m² of {want} in {} triangles", m.triangles.len());
}

#[test]
fn a_thin_ring_keeps_its_area_at_every_quality() {
    // Between two circles 20 to 140 µm apart, 113 mm round, their nodes not across from each other: every step
    // crosses the other circle until it sags less than that.
    let (r0, r1, aside) = (0.018, 0.01792, 6e-5);
    let from = DVec3::new(0.13f64.cos(), 0.13f64.sin(), 0.0);
    let v = vec![DVec3::X * r0, DVec3::X * aside + r1 * from];
    let circle = |center: DVec3, xdir: DVec3, radius: f64, k: u32| MeshEdge { curve: Some(Curve::Circle { center, normal: DVec3::Z, xdir, radius }), v: [k, k], t0: 0.0, t1: TAU };
    let e = vec![circle(DVec3::ZERO, DVec3::X, r0, 0), circle(DVec3::X * aside, from, r1, 1)];
    let face = MeshFace { surface: MeshSurface::Plane { origin: DVec3::ZERO, normal: DVec3::Z, xdir: DVec3::X }, loops: vec![vec![Use { edge: 0, reversed: false }], vec![Use { edge: 1, reversed: true }]] };
    let want = 0.5 * TAU * (r0 * r0 - r1 * r1);
    for (q, off) in [(6.0, 0.09), (3.0, 0.023), (1.0, 0.006), (0.24, 0.006)] {
        let out = mesh_body(&v, &e, std::slice::from_ref(&face), Deflection { linear: 0.1 * q, angular: TAU / 36.0 * q });
        let m = out.faces[0].as_ref().unwrap_or_else(|| panic!("meshed at {q}"));
        let a = area(m, DVec3::Z);
        assert!((a - want).abs() <= off * want, "at {q}: {a} m² of {want}");
    }
}

#[test]
fn a_flat_ring_between_two_ovals_is_meshed_at_every_quality() {
    use crate::nurbs::NurbsCurve;
    // 95 to 190 mm round, 5 to 320 µm across, wider at the ends of one axis: its steps cross the other oval in one place
    // after another, each finer only where it does.
    let mut wrong = Vec::new();
    for case in 0..200usize {
        let at = |k: usize| ((case * 7919 + k * 104_729) % 1000) as f64 / 1000.0;
        let (a, b) = (0.015 + 0.015 * at(1), 0.008 + 0.012 * at(2));
        let gap = 5e-6 * 8f64.powf(at(3));
        let (more, aside) = (gap * (1.0 + 7.0 * at(4)), gap * 0.6 * at(5));
        let oval = |a: f64, b: f64, x: f64, first: usize| {
            let ring = [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (-1.0, 1.0), (-1.0, 0.0), (-1.0, -1.0), (0.0, -1.0), (1.0, -1.0)];
            let k = |i: usize| (i + 2 * first) % 8;
            let weights: Vec<f64> = (0..9).map(|i| if k(i) % 2 == 1 { 0.5f64.sqrt() } else { 1.0 }).collect();
            let poles = (0..9).map(|i| DVec3::new(x + a * ring[k(i)].0, b * ring[k(i)].1, 0.0)).collect();
            NurbsCurve { degree: 2, knots: vec![0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0], poles, weights, spans: Default::default() }
        };
        let curves = [oval(a + gap, b + more, 0.0, case % 4), oval(a, b, aside, case / 4 % 4)];
        let v: Vec<DVec3> = curves.iter().map(|c| c.derivs(0.0)[0]).collect();
        let e: Vec<MeshEdge> = (0..2u32).map(|index| MeshEdge { curve: Some(Curve::Nurbs { index, t0: 0.0, t1: 1.0 }), v: [index, index], t0: 0.0, t1: 1.0 }).collect();
        let face = MeshFace { surface: MeshSurface::Plane { origin: DVec3::ZERO, normal: DVec3::Z, xdir: DVec3::X }, loops: vec![vec![Use { edge: 0, reversed: false }], vec![Use { edge: 1, reversed: true }]] };
        let want = 0.5 * TAU * ((a + gap) * (b + more) - a * b);
        for q in [6.0, 3.0] {
            let defl = Deflection { linear: 0.1 * q, angular: TAU / 36.0 * q };
            let out = mesh_body_with(&v, &e, std::slice::from_ref(&face), defl, MeshNurbs { curves: &curves, ..Default::default() });
            let off = out.faces[0].as_ref().map_or(f64::NAN, |m| area(m, DVec3::Z) / want - 1.0);
            if off.is_nan() || off.abs() > 1.05 * area_off(defl) {
                wrong.push(format!("{:.1} x {:.1}, {:.1} and {:.1} µm, quality {q}: {off:+.4} of {:.4}", a * 1e3, b * 1e3, gap * 1e6, more * 1e6, area_off(defl)));
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
}

/// What lies between a [`turned_rim`]'s flat ring and its cylinder.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Rim {
    /// A round on a boss.
    Boss,
    /// A round on a bore: the cylinder is the hole's.
    Bore,
    /// A chamfer on a boss.
    Chamfer,
}

/// A turned rim: a flat ring `wide` across, a quarter round `round` in radius (or a chamfer that wide) from it down to a
/// cylinder `radius` across and `high`, all the way round or over `span` radians from `from`; and each face's own area.
fn turned_rim(rim: Rim, radius: f64, wide: f64, round: f64, high: f64, from: f64, span: f64) -> (Vec<DVec3>, Vec<MeshEdge>, Vec<MeshFace>, [f64; 3]) {
    let (top, whole) = (high + round, span >= TAU);
    let way = if rim == Rim::Bore { -1.0 } else { 1.0 };
    let rings = [(radius - way * (round + wide), top), (radius - way * round, top), (radius, high), (radius, 0.0)];
    let at = |(r, z): (f64, f64), u: f64| DVec3::new(r * u.cos(), r * u.sin(), z);
    let ends: &[f64] = if whole { &[0.0] } else { &[0.0, 1.0] };
    let v: Vec<DVec3> = ends.iter().flat_map(|&k| rings.map(|r| at(r, from + k * span))).collect();
    let far = if whole { 0 } else { 4 };
    let xdir = DVec3::new(from.cos(), from.sin(), 0.0);
    let mut e: Vec<MeshEdge> = (0..4u32)
        .map(|k| {
            let (radius, z) = rings[k as usize];
            MeshEdge { curve: Some(Curve::Circle { center: DVec3::Z * z, normal: DVec3::Z, xdir, radius }), v: [k, k + far], t0: 0.0, t1: span }
        })
        .collect();
    // The sides at each end (4 to 6, 7 to 9): along the ring, round the round, down the cylinder.
    for (k, &end) in ends.iter().enumerate() {
        let (first, u) = (4 * k as u32, from + end * span);
        let out = way * DVec3::new(u.cos(), u.sin(), 0.0);
        let arc = Curve::Circle { center: out * (way * radius - round) + DVec3::Z * high, normal: out.cross(DVec3::Z), xdir: out, radius: round };
        let line = |a: u32, t1: f64| MeshEdge { curve: Some(Curve::Line), v: [first + a, first + a + 1], t0: 0.0, t1 };
        // (The arc's normal turns it from the cylinder up to the ring.)
        let arc = MeshEdge { curve: Some(if rim == Rim::Chamfer { Curve::Line } else { arc }), v: [first + 2, first + 1], t0: 0.0, t1: TAU / 4.0 };
        e.extend([line(0, wide), arc, line(2, high)]);
    }
    let use_of = |edge: u32, reversed: bool| Use { edge, reversed };
    let there = if whole { 4 } else { 7 };
    let ring = if whole {
        vec![vec![use_of(1, false)], vec![use_of(0, true)]]
    } else {
        vec![vec![use_of(1, false), use_of(there, true), use_of(0, true), use_of(4, false)]]
    };
    let round_loop = vec![vec![use_of(2, false), use_of(there + 1, false), use_of(1, true), use_of(5, true)]];
    let wall = vec![vec![use_of(3, false), use_of(there + 2, true), use_of(2, true), use_of(6, false)]];
    let turned = |loops: Vec<Vec<Use>>| -> Vec<Vec<Use>> {
        if way > 0.0 {
            return loops;
        }
        loops.iter().map(|l| l.iter().rev().map(|u| use_of(u.edge, !u.reversed)).collect()).collect()
    };
    let (z, x) = (DVec3::Z * high, DVec3::X);
    let between = match rim {
        Rim::Chamfer => MeshSurface::Cone { origin: z, axis: DVec3::Z, xdir: x, direct: true, radius, angle: -TAU / 8.0 },
        _ => MeshSurface::Torus { origin: z, axis: DVec3::Z, xdir: x, direct: true, radius: radius - way * round, minor: round },
    };
    let faces = vec![
        MeshFace { surface: MeshSurface::Plane { origin: DVec3::Z * top, normal: DVec3::Z, xdir: x }, loops: turned(ring) },
        MeshFace { surface: between, loops: turned(round_loop) },
        MeshFace { surface: MeshSurface::Cylinder { origin: DVec3::ZERO, axis: DVec3::Z, xdir: x, direct: way > 0.0, radius }, loops: turned(wall) },
    ];
    let across = match rim {
        Rim::Chamfer => round * 2f64.sqrt() * (radius - 0.5 * round),
        _ => round * ((radius - way * round) * TAU / 4.0 + way * round),
    };
    let areas = [0.5 * span * wide * (2.0 * (radius - way * round) - way * wide), span * across, span * radius * high];
    (v, e, faces, areas)
}

/// Every face of a body within the quality's error, no triangle turned over, no more triangles than `most`.
fn faces_off(name: &str, body: &(Vec<DVec3>, Vec<MeshEdge>, Vec<MeshFace>, [f64; 3]), most: usize) -> Vec<String> {
    let (v, e, faces, areas) = body;
    let mut wrong = Vec::new();
    for q in [6.0, 3.0, 1.0, 0.24] {
        let defl = Deflection { linear: 1e-4 * q, angular: TAU / 36.0 * q };
        let out = mesh_body(v, e, faces, defl);
        let count: usize = out.faces.iter().flatten().map(|m| m.triangles.len()).sum();
        if count > most {
            wrong.push(format!("{name} at {q}: {count} triangles"));
        }
        for (k, (m, want)) in out.faces.iter().zip(areas).enumerate() {
            let Some(m) = m else {
                wrong.push(format!("{name} at {q}: face {k} isn't meshed"));
                continue;
            };
            let (mut sum, mut sides, mut twice) = (0.0, HashSet::default(), 0);
            for t in &m.triangles {
                let [a, b, c] = t.map(|i| m.points[i as usize]);
                sum += (b - a).cross(c - a).length() / 2.0;
                twice += (0..3).filter(|&i| !sides.insert((t[i], t[(i + 1) % 3]))).count();
            }
            let off = sum / want - 1.0;
            if off.abs() > 1.1 * area_off(defl) || twice > 0 {
                wrong.push(format!("{name} at {q}: face {k} {:+.2} %, {twice} sides twice, {} triangles", 100.0 * off, m.triangles.len()));
            }
        }
    }
    wrong
}

#[test]
fn a_thin_round_all_the_way_round_keeps_its_area_at_every_quality() {
    // Rounds much narrower than their circles' steps sag, beside narrow flat rings.
    let mut wrong = Vec::new();
    for (rim, (radius, wide, round)) in [Rim::Boss, Rim::Bore, Rim::Chamfer].into_iter().flat_map(|k| [(0.016, 1.1e-3, 2.5e-4), (0.016, 3e-4, 1e-4), (0.03, 5e-3, 3e-4), (0.03, 2e-4, 5e-4), (0.008, 6e-4, 5e-5), (0.05, 2e-3, 2e-5)].map(|b| (k, b))) {
        wrong.extend(faces_off(&format!("{rim:?} {radius} {wide} {round}"), &turned_rim(rim, radius, wide, round, 2e-3, 0.0, TAU), 60000));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_thin_round_part_of_the_way_round_keeps_its_area_at_every_quality() {
    // Narrow strips, one across the surfaces' seam, rings nearly closed (0.1 mm left), and a short piece.
    let mut wrong = Vec::new();
    for (rim, radius, round) in [Rim::Boss, Rim::Bore, Rim::Chamfer].into_iter().flat_map(|k| [(k, 0.016, 2.5e-4), (k, 0.03, 5e-5)]) {
        for (from, span) in [(0.3, 2.0), (-0.7, 1.5), (0.2, TAU - 1e-4 / radius), (-1.0, TAU - 1e-4 / radius), (1.0, 0.05), (3.0, 4.0)] {
            wrong.extend(faces_off(&format!("{rim:?} {radius} {round} from {from} by {span:.3}"), &turned_rim(rim, radius, 1.1e-3, round, 2e-3, from, span), 60000));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A body, the curves of its splines, and each face's area.
type Splined = (Vec<DVec3>, Vec<MeshEdge>, Vec<MeshFace>, [crate::nurbs::NurbsCurve; 2], [f64; 3]);

/// Half a [`turned_rim`], its flat side's edge and one end of its round splines, `off` the circle halfway.
fn round_between_splines(rim: Rim, radius: f64, round: f64, off: f64) -> Splined {
    let spline = |poles: Vec<DVec3>, weights: Vec<f64>| {
        let n = poles.len();
        crate::nurbs::NurbsCurve { degree: n - 1, knots: [vec![0.0; n], vec![1.0; n]].concat(), poles, weights, spans: Default::default() }
    };
    let way = if rim == Rim::Bore { -1.0 } else { 1.0 };
    let (v, mut e, faces, areas) = turned_rim(rim, radius, 0.2 * round, round, 2e-3, 0.0, TAU / 2.0);
    let half = [(1.0, 0.0, 0.0), (1.0, 2.0, off), (-1.0, 2.0, off), (-1.0, 0.0, 0.0)].map(|(x, y, z)| DVec3::new(radius * x, radius * y, 2e-3 + z));
    let quarter = vec![half[0], half[0] + DVec3::Z * round, DVec3::new(radius - way * round, 0.0, 2e-3 + round)];
    let curves = [spline(half.to_vec(), vec![1.0, 1.0 / 3.0, 1.0 / 3.0, 1.0]), spline(quarter, vec![1.0, 0.5f64.sqrt(), 1.0])];
    for (index, k) in [(0, 2), (1, 5)] {
        (e[k].curve, e[k].t1) = (Some(Curve::Nurbs { index, t0: 0.0, t1: 1.0 }), 1.0);
    }
    (v, e, faces, curves, areas)
}

fn area_of(m: &FaceMesh) -> f64 {
    m.triangles.iter().map(|t| t.map(|i| m.points[i as usize])).map(|[a, b, c]| (b - a).cross(c - a).length() / 2.0).sum()
}

#[test]
fn a_thin_round_beside_a_spline_off_its_circle_keeps_its_area_with_few_triangles() {
    // A 0.1 mm round half way round a 12 mm ring, a spline's steps not across from the other edges'. Without BENT_ROUNDS
    // its strips cut a fifth of it off, without its swapped sides it takes twice the triangles.
    for (rim, linear) in [(Rim::Boss, 1.2e-4), (Rim::Bore, 6e-4)] {
        let (v, e, faces, curves, areas) = round_between_splines(rim, 0.012, 1e-4, 1e-6);
        let defl = Deflection { linear, angular: TAU / 6.0 };
        let out = mesh_body_with(&v, &e, &faces, defl, MeshNurbs { curves: &curves, ..Default::default() });
        let m = out.faces[1].as_ref().expect("meshed");
        let off = area_of(m) / areas[1] - 1.0;
        assert!(off.abs() < area_off(defl), "{rim:?}: {off:+.4} of the face, {} triangles", m.triangles.len());
        assert!(m.triangles.len() < 800, "{rim:?}: {} triangles", m.triangles.len());
    }
}

#[test]
fn a_thin_round_between_splines_is_meshed_as_between_circles() {
    // (Up to 7.5 % off at fine, and fifteen times as slow, while a spline's steps weren't across from the circle's. A
    // spline's own steps are finer than a circle's.)
    let mut wrong = Vec::new();
    for (radius, round) in [0.012, 0.03, 0.1].into_iter().flat_map(|r| [(r, 1e-4), (r, 3e-4)]) {
        for rim in [Rim::Boss, Rim::Bore] {
            let (v, e, faces, curves, areas) = round_between_splines(rim, radius, round, 0.0);
            let circles = turned_rim(rim, radius, 0.2 * round, round, 2e-3, 0.0, TAU / 2.0);
            for q in [6.0, 3.0, 1.0, 0.24] {
                let defl = Deflection { linear: 1e-4 * q, angular: TAU / 36.0 * q };
                let of = |out: &BodyMesh, k: usize| out.faces[k].as_ref().map(|m| (area_of(m) / areas[k] - 1.0, m.triangles.len()));
                let own = mesh_body_with(&v, &e, &faces, defl, MeshNurbs { curves: &curves, ..Default::default() });
                let like = of(&mesh_body(&circles.0, &circles.1, &circles.2, defl), 1);
                let (Some((off, count)), Some((round_off, most))) = (of(&own, 1), like) else {
                    wrong.push(format!("{rim:?} {radius} {round} at {q}: not meshed"));
                    continue;
                };
                if off.abs() > 1.1 * round_off.abs() || off.abs() > area_off(defl) || count > 2 * most {
                    wrong.push(format!("{rim:?} {radius} {round} at {q}: {:+.3} %, {count} triangles, {:+.3} % and {most} between circles", 100.0 * off, 100.0 * round_off));
                }
                for k in [0, 2] {
                    match of(&own, k) {
                        Some((off, _)) if off.abs() <= 1.1 * area_off(defl) => {}
                        got => wrong.push(format!("{rim:?} {radius} {round} at {q}: beside it, face {k}: {got:?}")),
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

type Shape<const F: usize> = (Vec<DVec3>, Vec<MeshEdge>, [MeshFace; F], [crate::nurbs::NurbsCurve; 2], [f64; F]);

/// A quarter round on a boss, `span` round it at its foot from `from`, its ends mitred (longer at the top by `lean` of the
/// round) and its top rim in arcs that meet at `cuts`, a low wall under it and a flat ring on it, cut straight at its ends; and their areas.
fn mitred_round(radius: f64, round: f64, from: f64, span: f64, lean: f64, cuts: &[f64]) -> Shape<3> {
    let inner = radius - round;
    let more = |v: f64| lean * round / radius * (1.0 - v.cos());
    let at = |u: f64, v: f64| DVec3::new((inner + round * v.cos()) * u.cos(), (inner + round * v.cos()) * u.sin(), round * v.sin());
    let end = |side: f64, v: f64| at(from + if side > 0.0 { span + more(v) } else { -more(v) }, v);
    // Cubic pieces through the end's places, a hair off it at most.
    let pieces = 12;
    let curve = |side: f64| {
        let step = TAU / 4.0 / pieces as f64;
        let slope = |v: f64| (end(side, v + 1e-5) - end(side, v - 1e-5)) / 2e-5 * step / 3.0;
        let mut poles = vec![end(side, 0.0)];
        let mut knots = vec![0.0; 4];
        for k in 0..pieces {
            let (a, b) = (k as f64 * step, (k + 1) as f64 * step);
            poles.extend([end(side, a) + slope(a), end(side, b) - slope(b), end(side, b)]);
            knots.extend([(k + 1) as f64 / pieces as f64; 3]);
        }
        knots.push(1.0);
        crate::nurbs::NurbsCurve { degree: 3, knots, weights: vec![1.0; poles.len()], poles, spans: Default::default() }
    };
    let top = TAU / 4.0;
    let (first, last) = (from - more(top), from + span + more(top));
    // (The ring's inner rim ends a little further on than its outer one; the wall is lower than the round.)
    let (hole, low, on) = (inner - 1.3 * round, 0.2 * round, 0.6 * round / radius);
    let flat = |a: f64| DVec3::new(hole * a.cos(), hole * a.sin(), round);
    let mut v = vec![at(from, 0.0), at(from + span, 0.0), at(first, top), at(cuts[0], top), at(last, top)];
    v.extend([v[0] - low * DVec3::Z, v[1] - low * DVec3::Z, flat(first + on), flat(last - on)]);
    v.extend(cuts[1..].iter().map(|&u| at(u, top)));
    let arc = |ends: [u32; 2], radius: f64, z: f64, a: f64, b: f64| {
        let xdir = DVec3::new(a.cos(), a.sin(), 0.0);
        MeshEdge { curve: Some(Curve::Circle { center: DVec3::Z * z, normal: DVec3::Z, xdir, radius }), v: ends, t0: 0.0, t1: b - a }
    };
    let spline = |index: usize, ends: [u32; 2]| MeshEdge { curve: Some(Curve::Nurbs { index: index as _, t0: 0.0, t1: 1.0 }), v: ends, t0: 0.0, t1: 1.0 };
    let line = |ends: [u32; 2]| MeshEdge { curve: Some(Curve::Line), v: ends, t0: 0.0, t1: v[ends[1] as usize].distance(v[ends[0] as usize]) };
    let mut e = vec![arc([0, 1], radius, 0.0, from, from + span), line([2, 3]), line([3, 4]), spline(0, [0, 2]), spline(1, [1, 4])];
    e.extend([arc([5, 6], radius, -low, from, from + span), line([0, 5]), line([1, 6]), arc([7, 8], hole, round, first + on, last - on), line([2, 7]), line([4, 8])]);
    // (The top rim's joints and arcs: the first of them, then those past the rest.)
    let joints: Vec<(u32, f64)> = [(2, first), (3, cuts[0])].into_iter().chain((9..).zip(cuts[1..].iter().copied())).chain([(4, last)]).collect();
    let arcs: Vec<u32> = [1, 2].into_iter().chain(11..).take(cuts.len() + 1).collect();
    e.resize(10 + cuts.len(), e[1]);
    for (&k, w) in arcs.iter().zip(joints.windows(2)) {
        e[k as usize] = arc([w[0].0, w[1].0], inner, round, w[0].1, w[1].1);
    }
    let outline = |uses: &[(u32, bool)]| vec![uses.iter().map(|&(edge, reversed)| Use { edge, reversed }).collect::<Vec<_>>()];
    let around: Vec<_> = [(0, false), (4, false)].into_iter().chain(arcs.iter().rev().map(|&k| (k, true))).chain([(3, true)]).collect();
    let within: Vec<_> = arcs.iter().map(|&k| (k, false)).chain([(10, false), (8, true), (9, true)]).collect();
    let (axis, xdir) = (DVec3::Z, DVec3::X);
    let faces = [
        MeshFace { surface: MeshSurface::Torus { origin: DVec3::ZERO, axis, xdir, direct: true, radius: inner, minor: round }, loops: outline(&around) },
        MeshFace { surface: MeshSurface::Cylinder { origin: DVec3::ZERO, axis, xdir, direct: true, radius }, loops: outline(&[(5, false), (7, true), (0, true), (6, false)]) },
        MeshFace { surface: MeshSurface::Plane { origin: DVec3::Z * round, normal: DVec3::Z, xdir }, loops: outline(&within) },
    ];
    let ends = v[4].cross(v[8]).z + v[7].cross(v[2]).z;
    let ring = 0.5 * (inner * inner * (last - first) - hole * hole * (last - first - 2.0 * on) + ends);
    let n = 2000;
    let area = (0..n).map(|k| (k as f64 + 0.5) * top / n as f64).map(|v| (span + 2.0 * more(v)) * (inner + round * v.cos()) * round * top / n as f64).sum();
    (v, e, faces, [curve(-1.0), curve(1.0)], [area, radius * span * low, ring])
}

/// Whether a triangle on a round about a ring of `radius` looks inwards.
fn turned_over([a, b, c]: [DVec3; 3], radius: f64) -> bool {
    let mid = (a + b + c) / 3.0;
    (b - a).cross(c - a).dot(mid - radius * DVec3::new(mid.x, mid.y, 0.0).normalize()) < 0.0
}

#[test]
fn a_thin_round_with_mitred_ends_keeps_its_area_with_few_triangles() {
    // (Its rims' steps, or the thin faces' beside it, not across from each other, were halved until each sagged little of
    // the round: forty times the triangles in the 3D view.)
    let mut wrong = Vec::new();
    for (radius, round) in [(0.03, 3e-4), (0.05, 2e-4)] {
        // (The last two: a rim's node just inside each end, its next a whole step on.)
        for (from, span, lean, cuts) in [(0.3, 5.9, 1.0, &[0.37][..]), (-1.2, 5.9, -1.0, &[0.37]), (2.0, 1.7, 0.6, &[0.37]), (0.0, 1.0, 1.0, &[0.012, 0.988]), (0.0, 1.0, 1.0, &[0.02, 0.98])] {
            let cuts: Vec<f64> = cuts.iter().map(|c| from + c * span).collect();
            let (v, e, mut faces, curves, areas) = mitred_round(radius, round, from, span, lean, &cuts);
            if lean < 0.0 {
                // (Listed against the way its edges run, as an imported face's may be.)
                faces[0].loops[0].reverse();
            }
            let (view, exports) = (Deflection { linear: 0.1, angular: TAU / 36.0 }, [6.0, 3.0, 1.0, 0.3].map(|q| Deflection { linear: 1e-4 * q, angular: TAU / 36.0 * q }));
            for defl in [view].into_iter().chain(exports) {
                let name = format!("{radius} {round} from {from} by {span}, ends {lean}, at {:.0e} and {:.0}\u{b0}", defl.linear, defl.angular.to_degrees());
                let steps = edge_nodes(&v, &e[0], defl).expect("a circle").points.len() - 1;
                let out = mesh_body_with(&v, &e, &faces, defl, MeshNurbs { curves: &curves, ..Default::default() });
                for ((m, area), kind) in out.faces.iter().zip(areas).zip(["round", "wall", "ring"]) {
                    let Some(m) = m else {
                        wrong.push(format!("{name}, {kind}: not meshed"));
                        continue;
                    };
                    let mut sides: HashMap<(u32, u32), i32> = HashMap::default();
                    for t in &m.triangles {
                        for k in 0..3 {
                            let (a, b) = (t[k], t[(k + 1) % 3]);
                            *sides.entry((a.min(b), a.max(b))).or_default() += if a < b { 1 } else { -1 };
                        }
                    }
                    let open = sides.values().filter(|n| **n != 0).count();
                    let outline: usize = m.edge_nodes.iter().flatten().map(|ids| ids.len() - 1).sum();
                    let off = area_of(m) / area - 1.0;
                    // (A round smaller than what may be off has no side to look to.)
                    let bends = kind == "round" && defl.linear <= 2.0 * round;
                    let over = m.triangles.iter().filter(|t| bends && turned_over(t.map(|k| m.points[k as usize]), radius - round)).count();
                    // Two triangles for each step the widest rim has on its own, a tenth more and a few by the ends.
                    let ends = faces[0].loops[0].iter().zip(&m.edge_nodes[0]).filter(|(u, _)| kind == "round" && u.edge >= 3);
                    let rows = ends.map(|(_, ids)| ids.len() - 1).max().unwrap_or(1);
                    let most = 2 * (steps + steps / 10 + 6) * rows;
                    if off.abs() > area_off(defl) || open != outline || over > 0 || m.triangles.len() > most {
                        wrong.push(format!("{name}, {kind}: {:+.2} %, {open} open sides of {outline}, {over} turned over, {} triangles of {most}", 100.0 * off, m.triangles.len()));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_round_thicker_than_its_ring_is_wide_is_meshed() {
    // Its torus crosses its own axis, the round stays clear of that.
    let mut wrong = Vec::new();
    for (radius, wide, round) in [(0.01, 1e-3, 7e-3), (0.01, 4e-4, 9.5e-3), (0.01, 2e-3, 5e-3)] {
        for (from, span) in [(0.0, TAU), (0.4, 1.3), (-2.0, 5.0)] {
            wrong.extend(faces_off(&format!("{round} round by {span:.1}"), &turned_rim(Rim::Boss, radius, wide, round, 5e-3, from, span), 150000));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // One whose only outline goes round the axis covers the place where the torus crosses it: that isn't ours.
    let (v, e, faces, _) = turned_rim(Rim::Boss, 0.01, 1e-3, 7e-3, 5e-3, 0.0, TAU);
    let defl = Deflection { linear: 1e-4, angular: TAU / 36.0 };
    let nodes: Vec<_> = e.iter().map(|e| edge_nodes(&v, e, defl)).collect();
    let mut round = faces[1].clone();
    assert!(beside_the_axis(&e, &round, DVec3::ZERO, DVec3::Z, &nodes));
    round.loops = round.loops.iter().flatten().filter(|u| matches!(e[u.edge as usize].curve, Some(Curve::Circle { normal, .. }) if normal.cross(DVec3::Z).length() < 0.1)).map(|u| vec![*u]).take(1).collect();
    assert!(!beside_the_axis(&e, &round, DVec3::ZERO, DVec3::Z, &nodes));
}

#[test]
fn rounds_of_any_size_beside_any_ring_keep_their_area() {
    let mut seed = 88172645463325252u64;
    let mut at_random = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 11) as f64 / (1u64 << 53) as f64
    };
    let mut wrong = Vec::new();
    for i in 0..240 {
        let rim = [Rim::Boss, Rim::Bore, Rim::Chamfer][i % 3];
        // 1 to 200 mm, its round and its ring down to a thousandth of that.
        let radius = 10f64.powf(-3.0 + 2.3 * at_random());
        let mut part = |most: f64| (radius * 10f64.powf(-3.0 + (3.0 + most) * at_random())).max(1e-5);
        let (round, wide, high) = (part(-0.3), part(-0.4), part(0.0));
        let (from, span) = if i % 2 == 0 { (0.0, TAU) } else { (-3.0 + 6.0 * at_random(), 0.05 + 6.2 * at_random()) };
        let name = format!("{rim:?} {radius:.5} {wide:.6} {round:.6} {high:.6} from {from:.2} by {span:.2}");
        wrong.extend(faces_off(&name, &turned_rim(rim, radius, wide, round, high, from, span), 150000));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

fn normals_of(d1: &[[DVec3; 3]]) -> Vec<DVec3> {
    d1.iter().map(normal_of).collect()
}

/// A quarter of a cylinder of radius 2 mm, 20 mm long: u round it, v along.
fn quarter_round() -> crate::nurbs::NurbsSurface {
    let w = 0.5f64.sqrt();
    crate::nurbs::NurbsSurface {
        udegree: 2,
        vdegree: 1,
        uknots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        vknots: vec![0.0, 0.0, 1.0, 1.0],
        nu: 3,
        nv: 2,
        poles: [(2.0, 0.0), (2.0, 2.0), (0.0, 2.0)].iter().flat_map(|&(x, y)| [0.0, 20.0].map(|z| DVec3::new(x, y, z) * 1e-3)).collect(),
        weights: vec![1.0, 1.0, w, w, 1.0, 1.0],
    }
}

#[test]
fn a_side_that_spans_a_bend_is_cut_in_its_middle() {
    let s = quarter_round();
    let g = GridNurbs::new(&s, false);
    let nodes = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].map(|(u, v)| DVec2::new(u, v));
    let d1 = nodes.map(|q| g.d1(q.x, q.y));
    let cut = |angular: f64| too_bent(&g, (&nodes, &d1, &normals_of(&d1)), &[[0, 1, 2], [0, 2, 3]], &mut None, &[0, 1], (Deflection { linear: 1.0, angular }, 0.0, flat_area(&d1, &[[0, 1, 2], [0, 2, 3]])));
    // Only the side between the two triangles: the outline's are the edges'.
    assert_eq!(cut(TAU / 12.0), [(0, 2)]);
    assert!(cut(TAU / 4.0).is_empty(), "a quarter turn is what the quality allows");
}

#[test]
fn a_face_that_loses_more_to_its_bend_than_a_round_is_too_flat() {
    // Two triangles over a quarter turn: a sixth's or less loses less than half of that.
    let s = quarter_round();
    let g = GridNurbs::new(&s, false);
    let d1 = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].map(|(u, v)| g.d1(u, v));
    let flat = |angular: f64| too_flat(&d1, &normals_of(&d1), &[[0, 1, 2], [0, 2, 3]], angular).0;
    assert!(flat(TAU / 6.0) && flat(TAU / 12.0) && !flat(TAU / 4.0));
}

#[test]
fn a_narrow_band_round_a_bend_keeps_its_area() {
    use crate::nurbs::NurbsCurve;
    // A horn on a round wall 20 mm in radius, 70° long and 0.2 mm high at its wide end: a step's sag is as much as its
    // height, square to it, and its sides' nodes aren't above each other's.
    let (r, high, turn) = (0.02f64, 2e-4, 70f64.to_radians());
    let w = 0.5f64.sqrt();
    let quarter = [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let surfaces = [crate::nurbs::NurbsSurface {
        udegree: 2,
        vdegree: 1,
        uknots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        vknots: vec![0.0, 0.0, 1.0, 1.0],
        nu: 3,
        nv: 2,
        poles: quarter.iter().flat_map(|&(x, y)| [-0.01, 0.01].map(|z| DVec3::new(r * x, r * y, z))).collect(),
        weights: vec![1.0, 1.0, w, w, 1.0, 1.0],
    }];
    // (The top is the wall's cut by a plane: a circle's arc sheared.)
    let slope = high / (r * (1.0 - turn.cos()));
    let on = |a: f64, k: f64| DVec3::new(r * a.cos(), r * a.sin(), k * slope * r * (a.cos() - turn.cos()));
    let arc = |from: f64, to: f64, k: f64| {
        let half = 0.5 * (to - from);
        let (m, x) = (0.5 * (from + to), r / half.cos());
        let mid = DVec3::new(x * m.cos(), x * m.sin(), k * slope * (x * m.cos() - r * turn.cos()));
        NurbsCurve { degree: 2, knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], poles: vec![on(from, k), mid, on(to, k)], weights: vec![1.0, half.cos(), 1.0], spans: Default::default() }
    };
    let cut = 0.33 * turn;
    let side = NurbsCurve { degree: 1, knots: vec![0.0, 0.0, 1.0, 1.0], poles: vec![on(0.0, 0.0), on(0.0, 1.0)], weights: Vec::new(), spans: Default::default() };
    let curves = [arc(0.0, cut, 0.0), arc(cut, turn, 0.0), arc(0.0, turn, 1.0), side];
    let v = vec![on(0.0, 0.0), on(cut, 0.0), on(turn, 0.0), on(0.0, 1.0)];
    let e: Vec<MeshEdge> = [(0, 1), (1, 2), (3, 2), (0, 3)].iter().enumerate().map(|(k, &(a, b))| MeshEdge { curve: Some(Curve::Nurbs { index: k as u32, t0: 0.0, t1: 1.0 }), v: [a, b], t0: 0.0, t1: 1.0 }).collect();
    let uses = [(0, false), (1, false), (2, true), (3, true)].map(|(edge, reversed)| Use { edge, reversed }).to_vec();
    let face = MeshFace { surface: MeshSurface::Nurbs { index: 0 }, loops: vec![uses] };
    let whole = slope * r * r * (turn.sin() - turn * turn.cos());
    for (q, off) in [(6.0, 0.1), (3.0, 0.023), (1.0, 0.01), (0.24, 0.01)] {
        let defl = Deflection { linear: 0.02 * q, angular: TAU / 36.0 * q };
        let out = mesh_body_with(&v, &e, std::slice::from_ref(&face), defl, MeshNurbs { curves: &curves, surfaces: &surfaces, face_pcurves: &[], ..Default::default() });
        let m = out.faces[0].as_ref().unwrap_or_else(|| panic!("meshed at {q}"));
        let sum: f64 = m.triangles.iter().map(|t| t.map(|i| m.points[i as usize])).map(|[a, b, c]| (b - a).cross(c - a).length() / 2.0).sum();
        assert!((sum - whole).abs() < off * whole, "at {q}: {sum} m² of {whole}");
    }
}

#[test]
fn a_wavy_side_whose_steps_make_up_for_each_other_keeps_them() {
    use crate::nurbs::NurbsCurve;
    // A flat strip 60 mm long, 1 mm high on average, its lower side a wave: each step cuts off or adds much of the strip,
    // all of them nothing.
    let (n, pitch, wave, high) = (12usize, 0.005f64, 0.00144f64, 0.00095f64);
    let long = pitch * (n - 1) as f64;
    let flat = |x: f64, y: f64| DVec3::new(x, y, 0.0);
    let surfaces = [crate::nurbs::NurbsSurface {
        udegree: 1,
        vdegree: 1,
        uknots: vec![0.0, 0.0, 1.0, 1.0],
        vknots: vec![0.0, 0.0, 1.0, 1.0],
        nu: 2,
        nv: 2,
        poles: [0.0, long].iter().flat_map(|&x| [-0.002, 0.002].map(|y| flat(x, y))).collect(),
        weights: Vec::new(),
    }];
    let poles: Vec<DVec3> = (0..n).map(|k| flat(pitch * k as f64, if k % 2 == 0 { wave } else { -wave } * if k == 0 || k == n - 1 { 0.0 } else { 1.0 })).collect();
    let knots = [vec![0.0; 3], (1..n - 2).map(|k| k as f64).collect(), vec![(n - 2) as f64; 3]].concat();
    let curves = [NurbsCurve { degree: 2, knots, poles, weights: Vec::new(), spans: Default::default() }];
    let v = vec![flat(0.0, 0.0), flat(long, 0.0), flat(long, high), flat(0.0, high)];
    let line = |a: u32, b: u32| MeshEdge { curve: Some(Curve::Line), v: [a, b], t0: 0.0, t1: 1.0 };
    let e = vec![MeshEdge { curve: Some(Curve::Nurbs { index: 0, t0: 0.0, t1: (n - 2) as f64 }), v: [0, 1], t0: 0.0, t1: (n - 2) as f64 }, line(1, 2), line(2, 3), line(3, 0)];
    let face = MeshFace { surface: MeshSurface::Nurbs { index: 0 }, loops: vec![(0..4).map(|edge| Use { edge, reversed: false }).collect()] };
    let defl = Deflection { linear: 0.06, angular: TAU / 12.0 };
    let nurbs = MeshNurbs { curves: &curves, surfaces: &surfaces, ..Default::default() };
    let own = edge_nodes_with(&v, &e[0], defl, nurbs).expect("its nodes").points.len();
    let out = mesh_body_with(&v, &e, std::slice::from_ref(&face), defl, nurbs);
    assert!(out.faces[0].is_some());
    assert_eq!(out.edges[0].as_ref().map(|n| n.points.len()), Some(own));
}

#[test]
fn a_face_whose_curves_meet_a_hair_apart_is_no_loop_round_its_surface() {
    use crate::nurbs::NurbsCurve;
    // The face's own curves, the last one's end 8 µm from the first one's start.
    let surfaces = [quarter_round()];
    let at = |u: f64, v: f64| surfaces[0].at(u, v);
    let side = |a: DVec3, b: DVec3| NurbsCurve { degree: 1, knots: vec![0.0, 0.0, 1.0, 1.0], poles: vec![a, b], weights: Vec::new(), spans: Default::default() };
    let round = |v: f64| {
        let p = &surfaces[0].poles;
        let k = if v > 0.0 { 1 } else { 0 };
        NurbsCurve { degree: 2, knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], poles: vec![p[k], p[2 + k], p[4 + k]], weights: vec![1.0, 0.5f64.sqrt(), 1.0], spans: Default::default() }
    };
    let uv = |a: (f64, f64), b: (f64, f64)| side(DVec3::new(a.0, a.1, 0.0), DVec3::new(b.0, b.1, 0.0));
    let curves = [
        round(0.0), side(at(1.0, 0.0), at(1.0, 1.0)), round(1.0), side(at(0.0, 0.0), at(0.0, 1.0)),
        uv((0.0, 4e-4), (1.0, 0.0)), uv((1.0, 0.0), (1.0, 1.0)), uv((0.0, 1.0), (1.0, 1.0)), uv((0.0, 0.0), (0.0, 1.0)),
    ];
    let v = vec![at(0.0, 0.0), at(1.0, 0.0), at(1.0, 1.0), at(0.0, 1.0)];
    let e: Vec<MeshEdge> = [(0, 1), (1, 2), (3, 2), (0, 3)].iter().enumerate().map(|(k, &(a, b))| MeshEdge { curve: Some(Curve::Nurbs { index: k as u32, t0: 0.0, t1: 1.0 }), v: [a, b], t0: 0.0, t1: 1.0 }).collect();
    let uses = [(0, false), (1, false), (2, true), (3, true)].map(|(edge, reversed)| Use { edge, reversed }).to_vec();
    let face = MeshFace { surface: MeshSurface::Nurbs { index: 0 }, loops: vec![uses] };
    let own = [vec![(4..8).map(Some).collect::<Vec<_>>()]];
    let defl = Deflection { linear: 5e-4, angular: TAU / 12.0 };
    let out = mesh_body_with(&v, &e, std::slice::from_ref(&face), defl, MeshNurbs { curves: &curves, surfaces: &surfaces, face_pcurves: &own, ..Default::default() });
    let m = out.faces[0].as_ref().expect("meshed");
    let sum: f64 = m.triangles.iter().map(|t| t.map(|i| m.points[i as usize])).map(|[a, b, c]| (b - a).cross(c - a).length() / 2.0).sum();
    let whole = 2e-3 * TAU / 4.0 * 0.02;
    assert!((sum - whole).abs() < 0.02 * whole, "{sum} m² of {whole}");
}

#[test]
fn a_slit_that_touches_the_outline_at_its_tip_leaves_its_steps_as_they_are() {
    use crate::nurbs::{NurbsCurve, NurbsSurface};
    // A 40 x 20 mm face with a lens-shaped hole that starts on its lower side; on the face, the hole's curves start 4 µm below
    // that side.
    let (wide, high, tip) = (0.04f64, 0.02f64, 4e-6f64);
    let flat = |x: f64, y: f64| DVec3::new(x, y, 0.0);
    let surfaces = [NurbsSurface {
        udegree: 1,
        vdegree: 1,
        uknots: vec![0.0, 0.0, 1.0, 1.0],
        vknots: vec![0.0, 0.0, 1.0, 1.0],
        nu: 2,
        nv: 2,
        poles: [0.0, wide].iter().flat_map(|&x| [-0.01, high].map(|y| flat(x, y))).collect(),
        weights: Vec::new(),
    }];
    let curve = |poles: Vec<DVec3>| {
        let d = poles.len() - 1;
        NurbsCurve { degree: d, knots: [vec![0.0; d + 1], vec![1.0; d + 1]].concat(), poles, weights: Vec::new(), spans: Default::default() }
    };
    let on_face = |p: DVec3| DVec3::new(p.x / wide, (p.y + 0.01) / (high + 0.01), 0.0);
    let (mid, top) = (0.02f64, 0.003f64);
    let v = vec![flat(0.0, 0.0), flat(mid, 0.0), flat(wide, 0.0), flat(wide, high), flat(0.0, high), flat(mid, top)];
    let ends = [(0u32, 1u32), (1, 2), (2, 3), (3, 4), (4, 0), (1, 5), (1, 5)];
    let bulge = |k: usize| flat(if k == 5 { mid - 0.0003 } else { mid + 0.0003 }, 0.5 * top);
    let poles = |k: usize| -> Vec<DVec3> {
        let (a, b) = (v[ends[k].0 as usize], v[ends[k].1 as usize]);
        if k < 5 { vec![a, b] } else { vec![a, bulge(k), b] }
    };
    let own = |k: usize| -> Vec<DVec3> {
        let mut p = poles(k);
        if k >= 5 {
            p[0].y -= tip;
        }
        p.into_iter().map(on_face).collect()
    };
    let curves: Vec<NurbsCurve> = (0..7).map(|k| curve(poles(k))).chain((0..7).map(|k| curve(own(k)))).collect();
    let e: Vec<MeshEdge> = ends.iter().enumerate().map(|(k, &(a, b))| MeshEdge { curve: Some(Curve::Nurbs { index: k as u32, t0: 0.0, t1: 1.0 }), v: [a, b], t0: 0.0, t1: 1.0 }).collect();
    let uses = |of: &[(u32, bool)]| of.iter().map(|&(edge, reversed)| Use { edge, reversed }).collect::<Vec<_>>();
    let loops = vec![uses(&[(0, false), (1, false), (2, false), (3, false), (4, false)]), uses(&[(5, false), (6, true)])];
    let pcurves = [loops.iter().map(|l| l.iter().map(|u| Some(7 + u.edge)).collect()).collect::<Vec<Vec<Option<u32>>>>()];
    let face = MeshFace { surface: MeshSurface::Nurbs { index: 0 }, loops };
    let defl = Deflection { linear: 2e-5, angular: TAU / 12.0 };
    let nurbs = MeshNurbs { curves: &curves, surfaces: &surfaces, face_pcurves: &pcurves, ..Default::default() };
    let out = mesh_body_with(&v, &e, std::slice::from_ref(&face), defl, nurbs);
    for k in [0usize, 1, 5, 6] {
        let asked = edge_nodes_with(&v, &e[k], defl, nurbs).expect("its nodes").points.len();
        assert_eq!(out.edges[k].as_ref().map(|n| n.points.len()), Some(asked), "edge {k}");
    }
    let m = out.faces[0].as_ref().expect("meshed");
    let sum: f64 = m.triangles.iter().map(|t| t.map(|i| m.points[i as usize])).map(|[a, b, c]| (b - a).cross(c - a).z / 2.0).sum();
    let hole = 2.0 * (2.0 / 3.0) * 0.00015 * top;
    assert!((sum.abs() - (wide * high - hole)).abs() < 0.15 * hole, "{sum} m² of {}", wide * high - hole);
}

#[test]
fn a_face_whose_sides_meet_at_a_pinch_starts_on_the_right_one() {
    use crate::nurbs::{NurbsCurve, NurbsSurface};
    // A loop's section run along y, its two ends 2 mm apart at one side of the face and at one point at the other: the
    // point where the outline starts is on both of the face's straight sides.
    let ends = [(0.0, 1.0), (20.0, 15.0), (20.0, -15.0), (0.0, -1.0)];
    let pole = |k: usize, v: usize| DVec3::new(ends[k].0, [0.0, 20.0][v], if v == 1 && k.is_multiple_of(3) { 0.0 } else { ends[k].1 }) * 1e-3;
    let section = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    let surfaces = [NurbsSurface { udegree: 3, vdegree: 1, uknots: section.clone(), vknots: vec![0.0, 0.0, 1.0, 1.0], nu: 4, nv: 2, poles: (0..8).map(|i| pole(i / 2, i % 2)).collect(), weights: Vec::new() }];
    let round = |v: usize| NurbsCurve { degree: 3, knots: section.clone(), poles: (0..4).map(|k| pole(k, v)).collect(), weights: Vec::new(), spans: Default::default() };
    let side = |a: DVec3, b: DVec3| NurbsCurve { degree: 1, knots: vec![0.0, 0.0, 1.0, 1.0], poles: vec![a, b], weights: Vec::new(), spans: Default::default() };
    let uv = |a: (f64, f64), b: (f64, f64)| side(DVec3::new(a.0, a.1, 0.0), DVec3::new(b.0, b.1, 0.0));
    // `low`: how far the first section's curve on the face runs from its edge (an imported face's are only near theirs).
    let curves = |low: f64| [
        round(0), side(pole(3, 0), pole(3, 1)), round(1), side(pole(0, 0), pole(0, 1)),
        uv((0.0, low), (1.0, low)), uv((1.0, 0.0), (1.0, 1.0)), uv((0.0, 1.0), (1.0, 1.0)), uv((0.0, 0.0), (0.0, 1.0)),
    ];
    let v = vec![pole(0, 0), pole(3, 0), pole(3, 1), pole(0, 1)];
    let e: Vec<MeshEdge> = [(0, 1), (1, 2), (3, 2), (0, 3)].iter().enumerate().map(|(k, &(a, b))| MeshEdge { curve: Some(Curve::Nurbs { index: k as u32, t0: 0.0, t1: 1.0 }), v: [a, b], t0: 0.0, t1: 1.0 }).collect();
    let uses = [(2, true), (3, true), (0, false), (1, false)].map(|(edge, reversed)| Use { edge, reversed }).to_vec();
    let area = |t: [DVec3; 3]| (t[1] - t[0]).cross(t[2] - t[0]).length() / 2.0;
    let at = |i: usize, j: usize| surfaces[0].at(i as f64 / 200.0, j as f64 / 200.0);
    let whole: f64 = (0..40_000).map(|k| (k / 200, k % 200)).map(|(i, j)| area([at(i, j), at(i + 1, j), at(i, j + 1)]) + area([at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)])).sum();
    for (first, (linear, turn), low) in (0..8).flat_map(|k| [(5e-4, 12.0), (1e-4, 30.0), (2e-5, 90.0)].map(|q| (k % 4, q, if k < 4 { 0.0 } else { 0.002 }))) {
        let curves = curves(low);
        let (mut uses, mut own) = (uses.clone(), [6, 7, 4, 5].map(Some).to_vec());
        uses.rotate_left(first);
        own.rotate_left(first);
        let (face, own) = (MeshFace { surface: MeshSurface::Nurbs { index: 0 }, loops: vec![uses] }, [vec![own]]);
        let defl = Deflection { linear, angular: TAU / turn };
        let out = mesh_body_with(&v, &e, std::slice::from_ref(&face), defl, MeshNurbs { curves: &curves, surfaces: &surfaces, face_pcurves: &own, ..Default::default() });
        let m = out.faces[0].as_ref().unwrap_or_else(|| panic!("not meshed at {linear} from side {first}, {low}"));
        let sum: f64 = m.triangles.iter().map(|t| area(t.map(|i| m.points[i as usize]))).sum();
        assert!((sum - whole).abs() < area_off(defl) * whole, "{sum} m² of {whole} at {linear} from side {first}, {low}");
    }
}

#[test]
fn a_vertex_off_its_curves_is_put_where_they_meet() {
    // Two half circles whose shared vertices are said to be 0.5 mm above their plane at one end.
    let half = |t0: f64, v: [u32; 2]| MeshEdge { curve: Some(Curve::Circle { center: DVec3::ZERO, normal: DVec3::Z, xdir: DVec3::X, radius: 0.01 }), v, t0, t1: t0 + TAU / 2.0 };
    let (v, e) = (vec![DVec3::new(0.01, 0.0, 5e-4), DVec3::new(-0.01, 0.0, 0.0)], vec![half(0.0, [0, 1]), half(TAU / 2.0, [1, 0])]);
    let moved = at_curves(&v, &e, &[], DEFL, MeshNurbs::default()).expect("put elsewhere");
    assert_eq!(moved.moved, [0]);
    assert!(moved.vertices[0].distance(DVec3::X * 0.01) < 1e-12, "{:?}", moved.vertices);
    let face = MeshFace { surface: MeshSurface::Plane { origin: DVec3::ZERO, normal: DVec3::Z, xdir: DVec3::X }, loops: vec![vec![Use { edge: 0, reversed: false }, Use { edge: 1, reversed: false }]] };
    let out = mesh_body(&v, &e, std::slice::from_ref(&face), Deflection { linear: 1e-3, angular: TAU / 12.0 });
    let m = out.faces[0].as_ref().expect("meshed");
    assert!(m.points.iter().all(|p| p.z.abs() < 1e-12), "every node on the plane");
}

#[test]
fn a_section_said_to_be_a_point_is_meshed_as_the_arc_it_is() {
    use crate::nurbs::{NurbsCurve, NurbsSurface};
    // An arch along x, 20 mm wide, in two halves: the section between them is each half's own edge, said to be one point
    // (a fillet pinched by a corner), at a vertex in the middle of the arch.
    let (y, z) = ([-0.01, 0.0, 0.01], [0.0, 0.01, 0.0]);
    let (two, one) = (vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], vec![0.0, 0.0, 1.0, 1.0]);
    let pole = |x: f64, i: usize| DVec3::new(x, y[i], z[i]);
    let half = |x0: f64, x1: f64| NurbsSurface { udegree: 2, vdegree: 1, uknots: two.clone(), vknots: one.clone(), nu: 3, nv: 2, poles: (0..3).flat_map(|i| [pole(x0, i), pole(x1, i)]).collect(), weights: Vec::new() };
    let line = |a: DVec3, b: DVec3| NurbsCurve { degree: 1, knots: one.clone(), poles: vec![a, b], weights: Vec::new(), spans: Default::default() };
    let arch = |x: f64| NurbsCurve { degree: 2, knots: two.clone(), poles: (0..3).map(|i| pole(x, i)).collect(), weights: Vec::new(), spans: Default::default() };
    let side = |x0: f64, x1: f64, i: usize| line(pole(x0, i), pole(x1, i));
    let (l, r) = (0.03, 0.02);
    let on = |a: (f64, f64), b: (f64, f64)| line(DVec3::new(a.0, a.1, 0.0), DVec3::new(b.0, b.1, 0.0));
    let curves = [
        side(-l, 0.0, 0), side(-l, 0.0, 2), arch(-l), side(0.0, r, 0), side(0.0, r, 2), arch(r),
        on((0.0, 0.0), (0.0, 1.0)), on((1.0, 0.0), (1.0, 1.0)), on((0.0, 0.0), (1.0, 0.0)), on((0.0, 1.0), (1.0, 1.0)), on((1.0, 0.0), (0.0, 0.0)),
    ];
    let v = vec![pole(-l, 0), pole(-l, 2), DVec3::new(0.0, 0.0, 0.005), pole(r, 0), pole(r, 2)];
    let curve = |index: u32, a: u32, b: u32| MeshEdge { curve: Some(Curve::Nurbs { index, t0: 0.0, t1: 1.0 }), v: [a, b], t0: 0.0, t1: 1.0 };
    let point = MeshEdge { curve: Some(Curve::Degenerate), v: [2, 2], t0: 0.0, t1: 1.0 };
    let e = vec![curve(0, 0, 2), curve(1, 1, 2), curve(2, 0, 1), curve(3, 2, 3), curve(4, 2, 4), curve(5, 3, 4), point, point];
    let u = |edge: u32, reversed: bool| Use { edge, reversed };
    // (The second half's own edge runs the other way along the section.)
    let faces = [
        MeshFace { surface: MeshSurface::Nurbs { index: 0 }, loops: vec![vec![u(2, false), u(1, false), u(6, true), u(0, true)]] },
        MeshFace { surface: MeshSurface::Nurbs { index: 1 }, loops: vec![vec![u(3, true), u(7, true), u(4, false), u(5, true)]] },
    ];
    let pcurves = [vec![vec![Some(8), Some(7), Some(9), Some(6)]], vec![vec![Some(6), Some(10), Some(7), Some(9)]]];
    let surfaces = [half(-l, 0.0), half(0.0, r)];
    let out = mesh_body_with(&v, &e, &faces, Deflection { linear: 1e-3, angular: 0.3 }, MeshNurbs { curves: &curves, surfaces: &surfaces, face_pcurves: &pcurves, ..Default::default() });
    let mut sides: std::collections::HashMap<[[u64; 3]; 2], i32> = Default::default();
    let mut area = 0.0;
    for m in &out.faces {
        let m = m.as_ref().expect("both halves are meshed");
        let bits = |i: u32| m.points[i as usize].to_array().map(|x| (x + 0.0).to_bits());
        for t in &m.triangles {
            let p = t.map(|i| m.points[i as usize]);
            area += (p[1] - p[0]).cross(p[2] - p[0]).length() / 2.0;
            for k in 0..3 {
                let (a, b) = (bits(t[k]), bits(t[(k + 1) % 3]));
                *sides.entry([a.min(b), a.max(b)]).or_default() += if a < b { 1 } else { -1 };
            }
        }
    }
    let open = |[a, b]: &[[u64; 3]; 2]| [a, b].iter().all(|p| f64::from_bits(p[0]).abs() < 1e-9);
    assert!(sides.iter().all(|(s, n)| *n == 0 || !open(s)), "a gap along the section");
    let arch = arch(0.0);
    let section: f64 = (0..1000).map(|k| arch.at(k as f64 / 1000.0).distance(arch.at((k + 1) as f64 / 1000.0))).sum();
    assert!((area / (section * (l + r)) - 1.0).abs() < 0.01, "area {area}");
}

#[test]
fn an_edge_that_crosses_another_is_not_split_for_ever() {
    // A plate, 40 x 20 mm, a hole in it past its bent far side: the arc runs through the hole's sides, however fine its steps.
    let mm = |x: f64, y: f64| DVec3::new(x, y, 0.0) * 1e-3;
    let mut v = vec![mm(0.0, 0.0), mm(40.0, 0.0), mm(40.0, 20.0), mm(0.0, 20.0)];
    let line = |a: u32, b: u32| MeshEdge { curve: Some(Curve::Line), v: [a, b], t0: 0.0, t1: 1.0 };
    let (center, radius) = (mm(20.0, 120.0), 20e-3f64.hypot(100e-3));
    let half = 0.2f64.atan();
    // (Seen from below, for it to run on from the right side.)
    let arc = MeshEdge { curve: Some(Curve::Circle { center, normal: DVec3::NEG_Z, xdir: DVec3::NEG_Y, radius }), v: [2, 3], t0: -half, t1: half };
    let mut e = vec![line(0, 1), line(1, 2), arc, line(3, 0)];
    let hole = square(&mut v, &mut e, mm(20.0, 16.0), 6e-3);
    let hole = hole.into_iter().rev().map(|u| Use { reversed: true, ..u }).collect();
    let outer: Vec<Use> = (0..4).map(|edge| Use { edge, reversed: false }).collect();
    let plane = MeshSurface::Plane { origin: DVec3::ZERO, normal: DVec3::Z, xdir: DVec3::X };
    let steps = |loops: Vec<Vec<Use>>| {
        let defl = Deflection { linear: 0.05e-3, angular: 0.17 };
        mesh_body(&v, &e, &[MeshFace { surface: plane, loops }], defl).edges[2].as_ref().unwrap().points.len()
    };
    let alone = steps(vec![outer.clone()]);
    let crossed = steps(vec![outer, hole]);
    assert!(crossed <= alone, "{crossed} nodes on the arc that crosses the hole, {alone} without it");
}

#[test]
fn an_outline_that_runs_back_along_its_own_arc_is_not_split_for_ever() {
    // A band under an arc of 100 degrees, a notch in it from below up to the arc: 40 degrees of the arc are there twice.
    let (r, low) = (45e-3f64, 40e-3f64);
    let at = |r: f64, turn: f64| DVec3::new(turn.to_radians().cos(), turn.to_radians().sin(), 0.0) * r;
    let v = [at(r, 40.0), at(r, 140.0), at(low, 140.0), at(low, 110.0), at(r, 110.0), at(r, 70.0), at(low, 70.0), at(low, 40.0)];
    let line = |a: u32, b: u32| MeshEdge { curve: Some(Curve::Line), v: [a, b], t0: 0.0, t1: 1.0 };
    let arc = |a: u32, b: u32, t0: f64, t1: f64| MeshEdge { curve: Some(Curve::Circle { center: DVec3::ZERO, normal: DVec3::Z, xdir: DVec3::X, radius: r }), v: [a, b], t0: t0.to_radians(), t1: t1.to_radians() };
    let e = [arc(0, 1, 40.0, 140.0), line(1, 2), line(2, 3), line(3, 4), arc(5, 4, 70.0, 110.0), line(5, 6), line(6, 7), line(7, 0), line(1, 0)];
    let plane = MeshSurface::Plane { origin: DVec3::ZERO, normal: DVec3::Z, xdir: DVec3::X };
    let steps = |outline: Vec<Use>| mesh_body(&v, &e, &[MeshFace { surface: plane, loops: vec![outline] }], Deflection { linear: 0.05e-3, angular: 0.17 }).edges[0].as_ref().unwrap().points.len();
    let alone = steps(vec![Use { edge: 0, reversed: false }, Use { edge: 8, reversed: false }]);
    let twice = steps((0..8).map(|edge| Use { edge, reversed: edge == 4 }).collect());
    assert!(twice <= 4 * alone, "{twice} nodes on the arc the outline runs back along, {alone} without the notch");
}

/// A plate's far edge on an arc that stops 2 mm on, its corner 38 mm off: the step from there to the corner runs across
/// the hole, and its halves only bring its other end nearer to where the arc stops.
#[test]
fn a_cylinder_cut_on_a_slant_has_no_columns_of_its_outlines_heights() {
    // A hole through a face that leans a little, its two outlines in one point: its slanted one isn't the ends of a band.
    let (r, k) = (6e-3f64, 0.125f64);
    let v = [DVec3::new(r, 0.0, 0.0)];
    let along = DVec3::new(1.0, 0.0, -k).normalize();
    let ellipse = Curve::Ellipse { center: DVec3::new(0.0, 0.0, k * r), normal: DVec3::new(k, 0.0, 1.0).normalize(), xdir: along, major: r * (1.0 + k * k).sqrt(), minor: r, faces: [(0, 0); 2] };
    let e = [Curve::Circle { center: DVec3::ZERO, normal: DVec3::Z, xdir: DVec3::X, radius: r }, ellipse].map(|c| MeshEdge { curve: Some(c), v: [0, 0], t0: 0.0, t1: TAU });
    let uses = vec![Use { edge: 0, reversed: false }, Use { edge: 1, reversed: true }];
    let face = MeshFace { surface: MeshSurface::Cylinder { origin: DVec3::ZERO, axis: DVec3::Z, xdir: DVec3::X, direct: true, radius: r }, loops: vec![uses] };
    for steps in [36.0, 72.0] {
        let m = mesh_body(&v, &e, std::slice::from_ref(&face), Deflection { linear: 1e-3, angular: TAU / steps }).faces[0].take().expect("meshed");
        let sum: f64 = m.triangles.iter().map(|t| t.map(|i| m.points[i as usize])).map(|[a, b, c]| (b - a).cross(c - a).length() / 2.0).sum();
        let whole = TAU * r * r * k;
        assert!((sum - whole).abs() < 0.01 * whole, "{sum} m² of {whole} in {steps} steps");
        let outline = m.edge_nodes[0].iter().map(|n| n.len()).sum::<usize>();
        assert!(m.points.len() < 2 * outline, "{} nodes, {outline} of them its outline's", m.points.len());
    }
}

#[test]
fn an_edge_whose_curve_stops_short_of_its_corner_is_not_split_for_ever() {
    let mm = |x: f64, y: f64| DVec3::new(x, y, 0.0) * 1e-3;
    let mut v = vec![mm(0.0, 0.0), mm(40.0, 0.0), mm(40.0, 20.0), mm(0.0, 5.0)];
    let line = |a: u32, b: u32| MeshEdge { curve: Some(Curve::Line), v: [a, b], t0: 0.0, t1: 1.0 };
    let arc = MeshEdge { curve: Some(Curve::Circle { center: mm(40.0, 120.0), normal: DVec3::NEG_Z, xdir: DVec3::NEG_Y, radius: 0.1 }), v: [2, 3], t0: 0.0, t1: 0.02 };
    let mut e = vec![line(0, 1), line(1, 2), arc, line(3, 0)];
    let hole = square(&mut v, &mut e, mm(20.0, 10.0), 6e-3);
    let hole = hole.into_iter().rev().map(|u| Use { reversed: true, ..u }).collect();
    let outer: Vec<Use> = (0..4).map(|edge| Use { edge, reversed: false }).collect();
    let plane = MeshSurface::Plane { origin: DVec3::ZERO, normal: DVec3::Z, xdir: DVec3::X };
    let steps = |loops: Vec<Vec<Use>>| {
        let defl = Deflection { linear: 0.05e-3, angular: 0.17 };
        mesh_body(&v, &e, &[MeshFace { surface: plane, loops }], defl).edges[2].as_ref().unwrap().points.len()
    };
    let alone = steps(vec![outer.clone()]);
    let crossed = steps(vec![outer, hole]);
    assert!(crossed <= alone, "{crossed} nodes on the edge that crosses the hole, {alone} without it");
}

#[test]
fn a_spline_that_ends_away_from_its_corner_is_not_split_for_ever() {
    use crate::nurbs::NurbsCurve;
    let mm = |x: f64, y: f64| DVec3::new(x, y, 0.0) * 1e-3;
    let steps = |corner: DVec3| {
        let v = [mm(0.0, 0.0), mm(40.0, 0.0), mm(40.0, 2.0), corner];
        let line = |a: u32, b: u32| MeshEdge { curve: Some(Curve::Line), v: [a, b], t0: 0.0, t1: 1.0 };
        let curves = [NurbsCurve { degree: 2, knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], poles: vec![mm(40.0, 2.0), mm(20.0, 3.0), mm(0.0, 2.0)], weights: Vec::new(), spans: Default::default() }];
        let e = [line(0, 1), line(1, 2), MeshEdge { curve: Some(Curve::Nurbs { index: 0, t0: 0.0, t1: 1.0 }), v: [2, 3], t0: 0.0, t1: 1.0 }, line(3, 0)];
        let loops = vec![(0..4).map(|edge| Use { edge, reversed: false }).collect()];
        let face = MeshFace { surface: MeshSurface::Plane { origin: DVec3::ZERO, normal: DVec3::Z, xdir: DVec3::X }, loops };
        let out = mesh_body_with(&v, &e, &[face], Deflection { linear: 0.05e-3, angular: 0.17 }, MeshNurbs { curves: &curves, ..Default::default() });
        out.edges[2].as_ref().unwrap().params.windows(2).map(|w| w[1] - w[0]).fold(1.0, f64::min)
    };
    let (whole, short) = (steps(mm(0.0, 2.0)), steps(mm(0.0, 9.0)));
    assert!(short > 0.4 * whole, "a step {short} of the spline that ends 7 mm off its corner, {whole} at least of the one that ends there");
}

#[test]
fn a_thin_slit_in_a_finely_stepped_cylinder_is_not_split_for_ever() {
    // From one side to its middle, between a circle and an ellipse that leave one corner at half a degree: their steps
    // are a thousandth of the height apart there, and hundreds of them go round the wall.
    let (r, h, k) = (6e-3f64, 20e-3f64, 0.01f64);
    let on = |turn: f64, z: f64| DVec3::new(r * turn.cos(), r * turn.sin(), z);
    let v = [on(-1.0, -h), on(1.0, -h), on(1.0, 0.0), on(0.0, 0.0), on(1.0, k * r * 1f64.sin()), on(1.0, h), on(-1.0, h)];
    let line = |a: u32, b: u32| MeshEdge { curve: Some(Curve::Line), v: [a, b], t0: 0.0, t1: 1.0 };
    let arc = |z: f64, a: u32, b: u32, t0: f64| MeshEdge { curve: Some(Curve::Circle { center: DVec3::Z * z, normal: DVec3::Z, xdir: DVec3::X, radius: r }), v: [a, b], t0, t1: 1.0 };
    let long = DVec3::new(0.0, 1.0, k).normalize();
    let normal = DVec3::new(0.0, -k, 1.0).normalize();
    let slant = Curve::Ellipse { center: DVec3::ZERO, normal, xdir: long, major: r * (1.0 + k * k).sqrt(), minor: r, faces: [(0, 0); 2] };
    let quarter = std::f64::consts::FRAC_PI_2;
    let e = [arc(-h, 0, 1, -1.0), line(1, 2), arc(0.0, 3, 2, 0.0), MeshEdge { curve: Some(slant), v: [3, 4], t0: -quarter, t1: 1.0 - quarter }, line(4, 5), arc(h, 6, 5, -1.0), line(6, 0)];
    let uses = [(0, false), (1, false), (2, true), (3, false), (4, false), (5, true), (6, false)].map(|(edge, reversed)| Use { edge, reversed }).to_vec();
    let face = MeshFace { surface: MeshSurface::Cylinder { origin: DVec3::ZERO, axis: DVec3::Z, xdir: DVec3::X, direct: true, radius: r }, loops: vec![uses] };
    let out = mesh_body(&v, &e, &[face], Deflection { linear: 1e-3, angular: 0.01 });
    let nodes = |e: usize| out.edges[e].as_ref().unwrap().points.len();
    let m = out.faces[0].as_ref().expect("meshed");
    let sum: f64 = m.triangles.iter().map(|t| t.map(|i| m.points[i as usize])).map(|[a, b, c]| (b - a).cross(c - a).length() / 2.0).sum();
    let whole = 4.0 * r * h - k * r * r * (1.0 - 1f64.cos());
    assert!((sum - whole).abs() < 1e-4 * whole, "{sum} m² of {whole}");
    assert!(nodes(2).max(nodes(3)) <= nodes(0), "{} and {} nodes along the slit, {} on the whole rim", nodes(2), nodes(3), nodes(0));
}

#[test]
fn a_tiny_hole_keeps_its_nodes_when_its_steps_overlap() {
    // A hole 4 µm across, its circle split into two steps there and back.
    let e = [MeshEdge { curve: Some(Curve::Circle { center: DVec3::ZERO, normal: DVec3::Z, xdir: DVec3::X, radius: 2e-6 }), v: [0, 0], t0: 0.0, t1: TAU }];
    let at = |t: f64| DVec3::new(t.cos(), t.sin(), 0.0) * 2e-6;
    let mut nodes = [Some(EdgeNodes { params: vec![0.0, TAU / 2.0, TAU], points: vec![at(0.0), at(TAU / 2.0), at(0.0)] })];
    let cut = split_steps(&e, &mut nodes, &[((0, 0), (0, 1))], &[], 2, MeshNurbs::default(), &[1e-9; 8]);
    assert!(cut.contains(&0));
    assert_eq!(nodes[0].as_ref().unwrap().points.len(), 5);
}

#[test]
fn a_closed_edge_that_starts_straight_is_split() {
    use crate::nurbs::NurbsCurve;
    // A closed B-spline whose curvature at its start is none: one step from it back to it bends nowhere.
    let poles = [(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (3.0, 3.0), (-3.0, 3.0), (-2.0, 0.0), (-1.0, 0.0), (0.0, 0.0)];
    let knots = vec![0.0, 0.0, 0.0, 0.0, 0.2, 0.4, 0.6, 0.8, 1.0, 1.0, 1.0, 1.0];
    let c = NurbsCurve { degree: 3, knots, poles: poles.iter().map(|&(x, y)| DVec3::new(x, y, 0.0) * 1e-3).collect(), weights: Vec::new(), spans: Default::default() };
    let n = nurbs_edge_nodes(&c, DVec3::ZERO, DVec3::ZERO, 0.0, 1.0, Deflection { linear: 1.0, angular: 1.05 }).expect("split");
    assert!(n.points.len() > 6, "{} nodes", n.points.len());
}

#[test]
fn an_edge_that_ends_a_hair_past_its_curve_is_split() {
    use crate::nurbs::NurbsCurve;
    let poles: Vec<DVec3> = [(0.0, 0.0), (1.0, 2.0), (2.0, 0.0)].iter().map(|&(x, y)| DVec3::new(x, y, 0.0) * 0.01).collect();
    let c = NurbsCurve { degree: 2, knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], poles: poles.clone(), weights: Vec::new(), spans: Default::default() };
    let split = |t0: f64, t1: f64| nurbs_edge_nodes(&c, poles[0], poles[2], t0, t1, Deflection { linear: 1e-4, angular: 0.2 });
    let (whole, past) = (split(0.0, 1.0).expect("split"), split(-1.5e-7, 1.0 + 1.5e-7).expect("split past its ends"));
    assert_eq!(past.points, whole.points);
    assert!(split(0.0, 1.001).is_none(), "an edge well past its curve's end");
}

#[test]
fn a_kink_in_an_edge_leaves_no_run_of_ever_shorter_steps() {
    use crate::nurbs::NurbsCurve;
    // A straight piece that turns by 27 degrees into an arch, from either end: the straight one is one step.
    let poles = [(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (4.0, 1.0), (6.0, 1.0), (8.0, 0.0)];
    let knots = vec![0.0, 0.0, 0.0, 0.5, 0.5, 0.5, 1.0, 1.0, 1.0];
    let poles: Vec<DVec3> = poles.iter().map(|&(x, y)| DVec3::new(x, y, 0.0) * 0.01).collect();
    let c = NurbsCurve { degree: 2, knots, poles: poles.clone(), weights: Vec::new(), spans: Default::default() };
    for (a, b) in [(0.0, 1.0), (1.0, 0.0)] {
        let end = |t: f64| if t == 0.0 { poles[0] } else { poles[5] };
        let n = nurbs_edge_nodes(&c, end(a), end(b), a, b, Deflection { linear: 0.1, angular: 0.02 }).expect("split");
        let least = n.points.windows(2).map(|w| w[0].distance(w[1])).fold(f64::MAX, f64::min);
        assert!(least > 1e-4, "{} nodes, a step of {least:.1e} m", n.points.len());
        assert_eq!(n.params.iter().filter(|&&t| t <= 0.5).count(), 2, "{:?}", n.params);
    }
}

#[test]
fn an_edge_that_curls_within_micrometres_is_not_split_along_the_curl() {
    use crate::nurbs::NurbsCurve;
    // 16 mm along x, and a right angle within a micrometre of its end, from either end.
    let poles: Vec<DVec3> = [(0.0, 0.0), (5.0, 1.0), (16.0, 0.0), (16.0, 0.02)].iter().map(|&(x, y)| DVec3::new(x, y, 0.0) * 1e-3).collect();
    let c = NurbsCurve { degree: 3, knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], poles: poles.clone(), weights: Vec::new(), spans: Default::default() };
    for (a, b) in [(0.0, 1.0), (1.0, 0.0)] {
        let end = |t: f64| if t == 0.0 { poles[0] } else { poles[3] };
        let n = nurbs_edge_nodes(&c, end(a), end(b), a, b, Deflection { linear: 1e-4, angular: 0.2 }).expect("split");
        let least = n.points.windows(2).map(|w| w[0].distance(w[1])).fold(f64::MAX, f64::min);
        assert!(least > 1e-6, "{} nodes, a step of {least:.1e} m", n.points.len());
        let off = (0..=1000).map(|k| nearest_to(&n.points, c.at(k as f64 / 1000.0))).fold(0.0, f64::max);
        assert!(off < 5e-5, "{off:.1e} m off its curve");
    }
}

/// A lettering's rounded end cut straight: its edge is a line where the ball under it bulges past.
#[test]
fn a_ball_cut_short_by_a_straight_edge_is_left_to_the_kernel() {
    let r = 2e-3;
    // An eighth's lower part: the equator, two meridians up to 30 degrees, and a parallel or a line between those.
    let (s, c) = 30f64.to_radians().sin_cos();
    let v = [DVec3::X * r, DVec3::Y * r, DVec3::new(0.0, c, s) * r, DVec3::new(c, 0.0, s) * r];
    let arc = |center: DVec3, normal: DVec3, xdir: DVec3, radius: f64| Some(Curve::Circle { center, normal, xdir, radius });
    let quarter = std::f64::consts::FRAC_PI_2;
    let up = 30f64.to_radians();
    for (top, meshed) in [(arc(DVec3::Z * s * r, DVec3::Z, DVec3::X, c * r), true), (Some(Curve::Line), false)] {
        let e = [
            MeshEdge { curve: arc(DVec3::ZERO, DVec3::Z, DVec3::X, r), v: [0, 1], t0: 0.0, t1: quarter },
            MeshEdge { curve: arc(DVec3::ZERO, DVec3::X, DVec3::Y, r), v: [1, 2], t0: 0.0, t1: up },
            MeshEdge { curve: top, v: [3, 2], t0: 0.0, t1: if meshed { quarter } else { v[3].distance(v[2]) } },
            MeshEdge { curve: arc(DVec3::ZERO, DVec3::NEG_Y, DVec3::X, r), v: [0, 3], t0: 0.0, t1: up },
        ];
        let l = [(0, false), (1, false), (2, true), (3, true)].map(|(edge, reversed)| Use { edge, reversed }).to_vec();
        let face = MeshFace { surface: MeshSurface::Sphere { origin: DVec3::ZERO, axis: DVec3::Z, xdir: DVec3::X, direct: true, radius: r }, loops: vec![l] };
        let out = mesh_body(&v, &e, &[face], Deflection { linear: 1e-5, angular: 0.2 });
        assert_eq!(out.faces[0].is_some(), meshed);
    }
}

/// How far a point is from a line of nodes.
fn nearest_to(line: &[DVec3], p: DVec3) -> f64 {
    let to = |w: &[DVec3]| {
        let side = w[1] - w[0];
        p.distance(w[0] + side * ((p - w[0]).dot(side) / side.length_squared()).clamp(0.0, 1.0))
    };
    line.windows(2).map(to).fold(f64::MAX, f64::min)
}

#[test]
fn a_node_beyond_the_outlines_chord_is_taken_out() {
    // On the plane z 0, counter-clockwise from above: an outline's side from (0, 0) to (10, 0) mm whose curve sags to
    // y -1, a node inside it at y -0.3 (between the two), one well inside.
    let up = |x: f64, y: f64| [DVec3::new(x, y, 0.0) * 1e-3, DVec3::X, DVec3::Y];
    let d1 = [up(0.0, 0.0), up(10.0, 0.0), up(5.0, 8.0), up(5.0, -0.3), up(5.0, 3.0)];
    let points: Vec<DVec3> = d1[..3].iter().map(|d| d[0]).collect();
    assert_eq!(folded(&points, &d1, &normals_of(&d1), &[[0, 1, 3], [1, 4, 3], [4, 0, 3], [1, 2, 4], [2, 0, 4]], 0.0), [3]);
    assert_eq!(folded(&points, &d1, &normals_of(&d1), &[[0, 1, 4], [1, 2, 4], [2, 0, 4]], 0.0), [0u32; 0]);
}

#[test]
fn a_node_that_stands_a_triangle_up_is_taken_out_only_when_asked() {
    let up = |x: f64, y: f64, z: f64| [DVec3::new(x, y, z) * 1e-3, DVec3::X, DVec3::Y];
    let d1 = [up(0.0, 0.0, 0.0), up(10.0, 0.0, 0.0), up(5.0, 8.0, 0.0), up(5.0, 0.3, 2.0), up(5.0, 3.0, 0.0)];
    let points: Vec<DVec3> = d1[..3].iter().map(|d| d[0]).collect();
    let triangles = [[0, 1, 3], [1, 4, 3], [4, 0, 3], [1, 2, 4], [2, 0, 4]];
    assert_eq!(folded(&points, &d1, &normals_of(&d1), &triangles, 0.0), [0u32; 0]);
    assert_eq!(folded(&points, &d1, &normals_of(&d1), &triangles, STANDS), [3]);
}

#[test]
fn a_part_of_a_loop_that_runs_the_wrong_way_is_turned() {
    // Two triangles that touch at vertex 0, one loop of a face; the faces beyond their sides use the first's the other
    // way, as a solid's do, and the second's the same way.
    let line = |a: u32, b: u32| MeshEdge { curve: Some(Curve::Line), v: [a, b], t0: 0.0, t1: 1.0 };
    let e = [line(0, 1), line(1, 2), line(2, 0), line(0, 4), line(4, 3), line(3, 0)];
    let v = [(0.0, 0.0), (10.0, -5.0), (10.0, 5.0), (-10.0, -5.0), (-10.0, 5.0)].map(|(x, y)| DVec3::new(x, y, 0.0) * 1e-3);
    let plane = MeshSurface::Plane { origin: DVec3::ZERO, normal: DVec3::Z, xdir: DVec3::X };
    let u = |edge: u32, reversed: bool| Use { edge, reversed };
    let whole = MeshFace { surface: plane, loops: vec![(0..6).map(|k| u(k, false)).collect()] };
    let beyond = |k: u32, reversed: bool| MeshFace { surface: MeshSurface::Other, loops: vec![vec![u(k, reversed)]] };
    let mut faces = vec![whole.clone()];
    faces.extend((0..3).map(|k| beyond(k, true)));
    assert!(with_loops_turned(&e, &faces).is_none(), "nothing beyond the second");
    faces.extend((3..6).map(|k| beyond(k, false)));
    let turned = with_loops_turned(&e, &faces).expect("turned");
    assert_eq!(turned[0].loops[0], (0..6).map(|k| u(k, k > 2)).collect::<Vec<_>>());
    assert_eq!(turned[1..], faces[1..]);
    assert!(loop_nodes(&e, &turned[0].loops[0], &e.iter().map(|x| edge_nodes(&v, x, DEFL)).collect::<Vec<_>>()).is_some(), "still one loop");
}

#[test]
fn a_node_far_from_the_last_is_found_on_a_bent_bspline() {
    use crate::nurbs::NurbsSurface;
    // A strip 60 mm long rolled up along u (a fillet round a corner): from every corner's parameters to every point.
    let row = [(0.0, 0.0), (8.0, 0.0), (14.0, 2.0), (14.0, 9.0), (6.0, 12.0), (2.0, 6.0)];
    let s = NurbsSurface {
        udegree: 3,
        vdegree: 1,
        uknots: vec![0.0, 0.0, 0.0, 0.0, 0.3, 0.6, 1.0, 1.0, 1.0, 1.0],
        vknots: vec![0.0, 0.0, 1.0, 1.0],
        nu: 6,
        nv: 2,
        poles: row.iter().flat_map(|&(x, y)| [0.0, 60.0].map(|z| DVec3::new(x, y, z) * 1e-3)).collect(),
        weights: Vec::new(),
    };
    let g = GridNurbs::new(&s, false);
    for i in 0..=10 {
        for (j, seed) in [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0), (0.5, 0.0)].into_iter().flat_map(|q| [(0, q), (1, q)]) {
            let p = s.at(i as f64 / 10.0, j as f64);
            let (q, d) = g.param_of(p, Some(DVec2::new(seed.0, seed.1)));
            assert!(d < 1e-9, "u {} v {j} from {seed:?}: {q:?}, {d} m off", i as f64 / 10.0);
        }
    }
}

/// A lantern (Schwarz's) on 2 mm of the quarter round: rows a tenth of a millimetre apart, every other one half a step
/// round, joined to the next as if they were far apart.
fn lantern(s: &impl GridSurface) -> (Vec<DVec2>, Vec<[DVec3; 3]>, Vec<[u32; 3]>) {
    let rows = 21usize;
    let row = |j: usize| match j % 2 {
        0 => vec![0.0, 0.25, 0.5, 0.75, 1.0],
        _ => vec![0.0, 0.125, 0.375, 0.625, 0.875, 1.0],
    };
    let (mut nodes, mut ends) = (Vec::new(), Vec::new());
    for j in 0..rows {
        let first = nodes.len();
        nodes.extend(row(j).into_iter().map(|u| DVec2::new(u, 0.1 * j as f64 / (rows - 1) as f64)));
        ends.push((first, nodes.len() - 1));
    }
    let (low, high) = (ends[0], ends[rows - 1]);
    let ring: Vec<usize> = (low.0..=low.1).chain(ends[1..rows - 1].iter().map(|e| e.1)).chain((high.0..=high.1).rev()).chain(ends[1..rows - 1].iter().rev().map(|e| e.0)).collect();
    let inside: Vec<usize> = (0..nodes.len()).filter(|k| !ring.contains(k)).collect();
    let at: Vec<cdt::Pt> = nodes.iter().map(|q| cdt::Pt { x: q.x, y: 200.0 * q.y }).collect();
    let triangles = cdt::triangulate_with(&at, &[ring], &inside).expect("a triangulation");
    let d1 = nodes.iter().map(|q| s.d1(q.x, q.y)).collect();
    (nodes, d1, triangles)
}

#[test]
fn triangles_that_stand_up_from_a_bend_are_laid_along_it() {
    let s = quarter_round();
    let g = GridNurbs::new(&s, false);
    let (nodes, d1, mut triangles) = lantern(&g);
    let off = off_area(&g, &nodes, &d1, &triangles, (0.024, 0.0), &mut Default::default()).expect("a lantern's area is wrong").by;
    let round = 2e-3 * std::f64::consts::FRAC_PI_2 * 2e-3;
    assert!(off > 0.05 * round && (flat_area(&d1, &triangles) - off - round).abs() < 1e-3 * round, "{:.4} of the face", off / round);
    let count = triangles.len();
    swap_sides(&nodes, |k| d1[k as usize][0], 0, &mut triangles);
    assert_eq!(triangles.len(), count);
    assert!((flat_area(&d1, &triangles) - round).abs() < 0.012 * round);
    assert!(off_area(&g, &nodes, &d1, &triangles, (0.024, 0.0), &mut Default::default()).is_none());
    let wide: f64 = triangles.iter().map(|t| t.map(|k| nodes[k as usize])).map(|[a, b, c]| (b - a).perp_dot(c - a)).inspect(|w| assert!(*w > 0.0)).sum();
    assert!((wide / 2.0 - 0.1).abs() < 1e-12);
}

#[test]
fn sides_cut_in_their_middles_leave_no_gap() {
    let s = quarter_round();
    let (mut nodes, _, triangles) = lantern(&GridNurbs::new(&s, false));
    let of = |t: &[u32; 3]| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])];
    let mut sides: Vec<(u32, u32)> = triangles.iter().flat_map(of).filter(|(a, b)| a < b && triangles.iter().flat_map(of).any(|s| s == (*b, *a))).collect();
    sides.sort_unstable();
    // Two of three: triangles with none, one, two and three of their sides cut.
    let sides: Vec<(u32, u32)> = sides.into_iter().enumerate().filter(|(k, _)| k % 3 != 0).map(|(_, s)| s).collect();
    let first = nodes.len() as u32;
    let finer = cut_sides(&triangles, &sides, first);
    nodes.extend(sides.iter().map(|&(a, b)| 0.5 * (nodes[a as usize] + nodes[b as usize])).collect::<Vec<_>>());
    assert_eq!(finer.len(), triangles.len() + 2 * sides.len());
    let wide: f64 = finer.iter().map(|t| t.map(|k| nodes[k as usize])).map(|[a, b, c]| (b - a).perp_dot(c - a)).inspect(|w| assert!(*w > 0.0)).sum();
    assert!((wide / 2.0 - 0.1).abs() < 1e-12);
    let open = |tris: &[[u32; 3]]| {
        let all: HashSet<(u32, u32)> = tris.iter().flat_map(of).collect();
        assert_eq!(all.len(), 3 * tris.len(), "a side used twice the same way");
        all.iter().filter(|(a, b)| !all.contains(&(*b, *a))).count()
    };
    assert_eq!(open(&finer), open(&triangles));
}

#[test]
fn nodes_taken_out_leave_no_hole() {
    // 6 x 6 nodes in rows, two side by side and one by itself taken out.
    let at = |k: usize| cdt::Pt { x: (k % 6) as f64 + 0.03 * (k / 6) as f64, y: (k / 6) as f64 + 0.05 * (k % 6) as f64 };
    let triangles: Vec<[u32; 3]> = (0..25).map(|c| (c / 5 * 6 + c % 5) as u32).flat_map(|a| [[a, a + 1, a + 7], [a, a + 7, a + 6]]).collect();
    let gone = [14, 15, 27];
    let (left, new) = without(&triangles, &gone, &at).expect("holes filled");
    assert_eq!(new, triangles.iter().filter(|t| !t.iter().any(|k| gone.contains(k))).count());
    assert_eq!(left.len(), triangles.len() - 2 * gone.len());
    let kept: Vec<usize> = (0..36).filter(|k| !gone.contains(&(*k as u32))).collect();
    let area = |t: &[u32; 3], node: &dyn Fn(u32) -> usize| {
        let [a, b, c] = t.map(|k| at(node(k)));
        ((b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)) / 2.0
    };
    assert!(left.iter().all(|t| area(t, &|k| kept[k as usize]) > 0.0));
    let sum: f64 = left.iter().map(|t| area(t, &|k| kept[k as usize])).sum();
    let before: f64 = triangles.iter().map(|t| area(t, &|k| k as usize)).sum();
    assert!((sum - before).abs() < 1e-9, "{sum} of {before}");
    let sides: std::collections::HashSet<(u32, u32)> = left.iter().flat_map(|t| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])]).collect();
    assert_eq!(sides.len(), 3 * left.len());
    assert_eq!(sides.iter().filter(|(a, b)| !sides.contains(&(*b, *a))).count(), 20);
}

#[test]
fn a_boxs_steps_serve_one_a_little_larger() {
    let s = quarter_round();
    let g = GridNurbs::new(&s, false);
    let k = steps_over(&g, DVec2::ZERO, DVec2::new(0.5, 0.5), Deflection { linear: 1e-3, angular: TAU / 12.0 }, &[]).expect("its steps");
    assert!(k.serves(DVec2::ZERO, DVec2::new(0.51, 0.5)));
    assert!(!k.serves(DVec2::ZERO, DVec2::new(0.6, 0.5)) && !k.serves(DVec2::splat(1.0), DVec2::splat(1.5)));
}

#[test]
fn a_round_whose_parameters_run_askew_keeps_its_area_at_every_quality() {
    use crate::nurbs::NurbsCurve;
    // The quarter round again, each line along it 5 mm further on than its sixth of the way round from the last: its
    // sides are 20 mm along the round and a steep turn round it.
    let mut askew = quarter_round();
    for (k, p) in askew.poles.iter_mut().enumerate() {
        p.z += 0.015 * (k / 2) as f64;
    }
    let turn = |k: usize| NurbsCurve { degree: 2, knots: askew.uknots.clone(), poles: (0..3).map(|i| askew.poles[2 * i + k]).collect(), weights: vec![1.0, 0.5f64.sqrt(), 1.0], spans: Default::default() };
    let curves = [turn(0), turn(1)];
    let v = vec![askew.poles[0], askew.poles[4], askew.poles[5], askew.poles[1]];
    let line = |a: u32, b: u32| MeshEdge { curve: Some(Curve::Line), v: [a, b], t0: 0.0, t1: 1.0 };
    let round = |index: u32, a: u32, b: u32| MeshEdge { curve: Some(Curve::Nurbs { index, t0: 0.0, t1: 1.0 }), v: [a, b], t0: 0.0, t1: 1.0 };
    let e = vec![round(0, 0, 1), line(1, 2), round(1, 3, 2), line(0, 3)];
    let uses = [(0, false), (1, false), (2, true), (3, true)].map(|(edge, reversed)| Use { edge, reversed }).to_vec();
    let face = MeshFace { surface: MeshSurface::Nurbs { index: 0 }, loops: vec![uses] };
    let (surfaces, whole) = ([askew], 2e-3 * TAU / 4.0 * 0.02);
    for (q, most) in [(6.0, 1500), (3.0, 3000), (1.0, 12000)] {
        let defl = Deflection { linear: 2e-5 * q, angular: TAU / 36.0 * q };
        let out = mesh_body_with(&v, &e, std::slice::from_ref(&face), defl, MeshNurbs { curves: &curves, surfaces: &surfaces, ..Default::default() });
        let m = out.faces[0].as_ref().expect("meshed");
        let sum: f64 = m.triangles.iter().map(|t| t.map(|i| m.points[i as usize])).map(|[a, b, c]| (b - a).cross(c - a).length() / 2.0).sum();
        assert!((sum / whole - 1.0).abs() < area_off(defl), "{q}: {:+.4} of the face, {} triangles", sum / whole - 1.0, m.triangles.len());
        assert!(m.triangles.len() < most, "{q}: {} triangles", m.triangles.len());
    }
}

#[test]
fn a_round_with_ends_of_unlike_steps_turns_no_triangle_over() {
    use std::f64::consts::PI;
    // Half round a corner of 12 mm, a round of 2 mm from its flat rim to its upright one, one end's arc a spline, whose
    // steps aren't the other's: no strip, and cells far longer than its outline's steps turned triangles over.
    let (wide, round) = (0.012f64, 0.002f64);
    let surface = MeshSurface::Torus { origin: DVec3::ZERO, axis: DVec3::Z, xdir: DVec3::X, direct: true, radius: wide, minor: round };
    let ring = |radius: f64, z: f64, v: [u32; 2]| MeshEdge { curve: Some(Curve::Circle { center: DVec3::Z * z, normal: DVec3::Z, xdir: DVec3::X, radius }), v, t0: 0.0, t1: PI };
    let v = [(wide, round), (-wide, round), (round - wide, 0.0), (wide - round, 0.0)].map(|(x, z)| DVec3::new(x, 0.0, z));
    let arc = Curve::Circle { center: DVec3::NEG_X * wide, normal: DVec3::Y, xdir: DVec3::NEG_X, radius: round };
    let spline = crate::nurbs::NurbsCurve { degree: 2, knots: [[0.0; 3], [1.0; 3]].concat(), poles: vec![v[0], DVec3::new(wide - round, 0.0, round), v[3]], weights: vec![1.0, 0.5f64.sqrt(), 1.0], spans: Default::default() };
    let e = [
        ring(wide, round, [0, 1]),
        MeshEdge { curve: Some(arc), v: [1, 2], t0: PI / 2.0, t1: PI },
        ring(wide - round, 0.0, [3, 2]),
        MeshEdge { curve: Some(Curve::Nurbs { index: 0, t0: 0.0, t1: 1.0 }), v: [0, 3], t0: 0.0, t1: 1.0 },
    ];
    let uses = [(0, false), (1, false), (2, true), (3, true)].map(|(edge, reversed)| Use { edge, reversed }).to_vec();
    let face = MeshFace { surface, loops: vec![uses] };
    for q in [6.0, 1.0, 0.5, 0.24] {
        let defl = Deflection { linear: 2e-4, angular: TAU / 36.0 * q };
        let out = mesh_body_with(&v, &e, std::slice::from_ref(&face), defl, MeshNurbs { curves: std::slice::from_ref(&spline), ..Default::default() });
        let m = out.faces[0].as_ref().expect("meshed");
        let corners = |t: &[u32; 3]| t.map(|i| m.points[i as usize]);
        // (The face as it lies: its triangles' side is the one most of them show.)
        let over = m.triangles.iter().filter(|t| turned_over(corners(t), wide)).count();
        let over = over.min(m.triangles.len() - over);
        assert_eq!(over, 0, "{q}: of {} triangles", m.triangles.len());
    }
}

#[test]
fn a_threads_strip_is_no_round_between_two_rims() {
    // Its sides run several turns round its cylinder: columns across them had a node for each of the sides'.
    let wall = Revolved::new(DVec3::ZERO, DVec3::Z, DVec3::X, true, 2e-3, 0.0, 0.0);
    let strip = |turns: f64| {
        let row = |u: f64, v: f64, by: f64, n: usize| (0..n).map(move |k| DVec2::new(u + by * k as f64 / n as f64, v)).collect::<Vec<_>>();
        let side = |from: DVec2, to: DVec2| (0..200).map(|k| from.lerp(to, k as f64 / 200.0)).collect::<Vec<_>>();
        let far = turns * TAU;
        [row(0.0, 0.0, 3.0, 10), side(DVec2::new(3.0, 0.0), DVec2::new(far + 3.0, 8e-3)), row(far + 3.0, 8e-3, -3.0, 10), side(DVec2::new(far, 8e-3), DVec2::ZERO)].concat()
    };
    assert!(Band::of(&strip(12.0), &wall).is_none());
    assert!(Band::of(&strip(0.1), &wall).is_some());
}

#[test]
fn a_step_sags_no_more_than_a_corner_in_its_middle() {
    for turn in [0.05, 0.2, 0.5] {
        let long = 2.0_f64;
        let corner = 0.5 * long * (0.5 * long * f64::tan(0.5 * turn));
        assert!((most_sag(long * long, turn) - corner).abs() < 0.03 * corner, "{turn}: {} against {corner}", most_sag(long * long, turn));
    }
}

/// A bicubic patch 40 x 30 mm with a bump: bends up to about 30 mm in radius, both ways.
fn bump() -> crate::nurbs::NurbsSurface {
    let q = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    let high = [[0.0, 1.0, -2.0, 0.0], [2.0, 6.0, 3.0, -1.0], [-1.0, 5.0, 7.0, 2.0], [0.0, -2.0, 1.0, 3.0]];
    let pole = |i: usize, j: usize| DVec3::new(40.0 * i as f64 / 3.0, 10.0 * j as f64, high[i][j]) * 1e-3;
    crate::nurbs::NurbsSurface { udegree: 3, vdegree: 3, uknots: q.clone(), vknots: q, nu: 4, nv: 4, poles: (0..4).flat_map(|i| (0..4).map(move |j| pole(i, j))).collect(), weights: Vec::new() }
}

#[test]
fn a_surface_beside_another_has_its_own_slopes_and_parameters() {
    let s = bump();
    for by in [-2e-3, 0.5e-3, 2e-3] {
        let g = GridOffset { base: GridNurbs::new(&s, false), by };
        let h = 1e-5;
        for k in 0..64 {
            let (u, v) = (0.05 + 0.9 * (k % 8) as f64 / 7.0, 0.05 + 0.9 * (k / 8) as f64 / 7.0);
            let [p, su, sv, suu, suv, svv] = g.derivs(u, v);
            assert!((p - g.at(u, v)).length() < 1e-12 && ((p - s.at(u, v)).length() - by.abs()).abs() < 1e-12);
            let across = |d: DVec3| d.dot(su.cross(sv).normalize());
            let slope = |a: DVec3, b: DVec3| (a - b) / (2.0 * h);
            let off = [
                (su - slope(g.at(u + h, v), g.at(u - h, v))).length(),
                (sv - slope(g.at(u, v + h), g.at(u, v - h))).length(),
                across(suu - slope(g.d1(u + h, v)[1], g.d1(u - h, v)[1])).abs(),
                across(suv - slope(g.d1(u, v + h)[1], g.d1(u, v - h)[1])).abs(),
                across(svv - slope(g.d1(u, v + h)[2], g.d1(u, v - h)[2])).abs(),
            ];
            assert!(off.iter().all(|&o| o < 1e-7), "at {u:.2}, {v:.2} by {by}: {off:?}");
            for seed in [None, Some(DVec2::new(u - 0.03, v + 0.04))] {
                let (uv, far) = g.param_of(p, seed);
                assert!((uv - DVec2::new(u, v)).length() < 1e-6 && far < 1e-9, "at {u:.2}, {v:.2} by {by} from {seed:?}: {uv}, {far} off");
            }
        }
    }
}

#[test]
fn a_wall_beside_a_round_keeps_its_area_at_every_quality() {
    use crate::nurbs::NurbsCurve;
    // The round's inner and outer wall: radius 0.5, 1, 3 and 6 mm.
    let surfaces = [quarter_round()];
    for by in [-1.5e-3, -1e-3, 1e-3, 4e-3] {
        let r = 2e-3 + by;
        let at = |k: usize, z: f64| DVec3::new([r, r, 0.0][k], [0.0, r, r][k], z);
        let arc = |z: f64| NurbsCurve { degree: 2, knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], poles: (0..3).map(|k| at(k, z)).collect(), weights: vec![1.0, 0.5f64.sqrt(), 1.0], spans: Default::default() };
        let curves = [arc(0.0), arc(0.02)];
        let v = vec![at(0, 0.0), at(2, 0.0), at(2, 0.02), at(0, 0.02)];
        let round = |index: u32, a: u32, b: u32| MeshEdge { curve: Some(Curve::Nurbs { index, t0: 0.0, t1: 1.0 }), v: [a, b], t0: 0.0, t1: 1.0 };
        let line = |a: u32, b: u32| MeshEdge { curve: Some(Curve::Line), v: [a, b], t0: 0.0, t1: 0.02 };
        let e = vec![round(0, 0, 1), line(1, 2), round(1, 3, 2), line(0, 3)];
        let uses = [(0, false), (1, false), (2, true), (3, true)].map(|(edge, reversed)| Use { edge, reversed }).to_vec();
        let face = MeshFace { surface: MeshSurface::Offset { index: 0, by }, loops: vec![uses] };
        let want = 0.25 * TAU * r * 0.02;
        for q in [6.0, 3.0, 1.0, 0.24] {
            let defl = Deflection { linear: 1e-4 * q, angular: TAU / 36.0 * q };
            let out = mesh_body_with(&v, &e, std::slice::from_ref(&face), defl, MeshNurbs { curves: &curves, surfaces: &surfaces, ..Default::default() });
            let m = out.faces[0].as_ref().unwrap_or_else(|| panic!("by {by}, quality {q}: not meshed"));
            let has: f64 = m.triangles.iter().map(|t| t.map(|i| m.points[i as usize])).map(|[a, b, c]| (b - a).cross(c - a).length() / 2.0).sum();
            assert!((has / want - 1.0).abs() <= 1.05 * area_off(defl), "by {by}, quality {q}: {:+.4} of {:.4}", has / want - 1.0, area_off(defl));
            assert!(m.normals.iter().zip(&m.points).all(|(n, p)| n.dot(p.with_z(0.0)) > 0.0), "by {by}: normals outward");
        }
    }
}

/// The wall beside a revolved spline (a Shell's inner side): its own slopes, its points' parameters found again, and
/// its area kept at every quality, facing the way the spline's does.
#[test]
fn a_wall_beside_a_revolved_spline_is_meshed() {
    use std::f64::consts::PI;
    use crate::nurbs::NurbsCurve;
    // A vase: a wide foot, a narrow neck, the walls 1.5 mm in and out of it.
    let mm = |x: f64, z: f64| DVec3::new(x, 0.0, z) * 1e-3;
    let poles = vec![mm(10.0, 0.0), mm(17.0, 8.0), mm(3.0, 20.0), mm(12.0, 30.0)];
    let vase = NurbsCurve { degree: 3, knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], poles, weights: Vec::new(), spans: Default::default() };
    for by in [-1.5e-3, 1.5e-3] {
        let s = Revolution::new(&vase, DVec3::ZERO, DVec3::Z, by).unwrap();
        let h = 1e-5;
        for k in 0..64 {
            let (u, v) = (0.7 * (k % 8) as f64, 0.05 + 0.9 * (k / 8) as f64 / 7.0);
            let [p, su, sv, suu, suv, svv] = GridSurface::derivs(&s, u, v);
            let normal = su.cross(sv).normalize();
            let slope = |a: DVec3, b: DVec3| (a - b) / (2.0 * h);
            let d1 = |u: f64, v: f64| GridSurface::derivs(&s, u, v);
            let off = [
                (p - GridSurface::at(&s, u, v)).length(),
                (su - slope(d1(u + h, v)[0], d1(u - h, v)[0])).length(),
                (sv - slope(d1(u, v + h)[0], d1(u, v - h)[0])).length(),
                (suu - slope(d1(u + h, v)[1], d1(u - h, v)[1])).length(),
                (suv - slope(d1(u, v + h)[1], d1(u, v - h)[1])).length(),
                normal.dot(svv - slope(d1(u, v + h)[2], d1(u, v - h)[2])).abs(),
            ];
            assert!(off.iter().all(|&o| o < 1e-7), "at {u:.2}, {v:.2} by {by}: {off:?}");
            let (uv, far) = GridSurface::param_of(&s, p, Some(DVec2::new(u - 0.1, v)));
            assert!((uv - DVec2::new(u, v)).length() < 1e-6 && far < 1e-9, "at {u:.2}, {v:.2} by {by}: {uv}, {far} off");
        }
        // Half a turn of it, between its two rims and two splines through the wall's own points.
        let steps = 4000;
        let line: Vec<DVec3> = (0..=steps).map(|k| s.line(k as f64 / steps as f64)[0]).collect();
        let whole: f64 = line.windows(2).map(|w| 0.5 * PI * (w[0].x + w[1].x) * w[0].distance(w[1])).sum();
        let turned = |p: DVec3| DVec3::new(-p.x, 0.0, p.z);
        let side = |f: &dyn Fn(DVec3) -> DVec3| {
            let n = 400;
            let poles: Vec<DVec3> = (0..=n).map(|k| f(line[k * steps / n])).collect();
            let knots = std::iter::once(0).chain(0..=n).chain(std::iter::once(n)).map(|k| k as f64 / n as f64).collect();
            NurbsCurve { degree: 1, knots, poles, weights: Vec::new(), spans: Default::default() }
        };
        let curves = [vase.clone(), side(&|p| p), side(&turned)];
        let (a, b) = (line[0], line[steps]);
        let v = vec![a, b, turned(b), turned(a)];
        let spline = |index: u32, a: u32, b: u32| MeshEdge { curve: Some(Curve::Nurbs { index, t0: 0.0, t1: 1.0 }), v: [a, b], t0: 0.0, t1: 1.0 };
        let rim = |p: DVec3, a: u32, b: u32| MeshEdge { curve: Some(Curve::Circle { center: DVec3::Z * p.z, normal: DVec3::Z, xdir: DVec3::X, radius: p.x }), v: [a, b], t0: 0.0, t1: PI };
        let e = vec![rim(a, 0, 3), spline(2, 3, 2), rim(b, 1, 2), spline(1, 0, 1)];
        let uses = [(0, false), (1, false), (2, true), (3, true)].map(|(edge, reversed)| Use { edge, reversed }).to_vec();
        let face = MeshFace { surface: MeshSurface::Revolution { curve: 0, origin: DVec3::ZERO, axis: DVec3::Z, by }, loops: vec![uses] };
        for q in [6.0, 3.0, 1.0, 0.24] {
            let defl = Deflection { linear: 3e-5 * q, angular: TAU / 36.0 * q };
            let out = mesh_body_with(&v, &e, std::slice::from_ref(&face), defl, MeshNurbs { curves: &curves, ..Default::default() });
            let m = out.faces[0].as_ref().unwrap_or_else(|| panic!("by {by}, quality {q}: not meshed"));
            let has: f64 = m.triangles.iter().map(|t| t.map(|i| m.points[i as usize])).map(|[a, b, c]| (b - a).cross(c - a).length() / 2.0).sum();
            assert!((has / whole - 1.0).abs() <= 1.05 * area_off(defl), "by {by}, quality {q}: {:+.4} of {:.4}", has / whole - 1.0, area_off(defl));
            assert!(m.normals.iter().zip(&m.points).all(|(n, p)| n.dot(p.with_z(0.0)) > 0.0), "by {by}: normals outward");
        }
    }
}

/// An oval turned round an axis beside it (an o-ring that isn't round): closed both ways, its two edges its own seams.
/// Meshed here, with its area at every quality.
#[test]
fn a_ring_with_an_oval_section_is_meshed() {
    use crate::nurbs::NurbsCurve;
    let (big, w) = (0.05, 0.5f64.sqrt());
    for (a, b) in [(0.0025, 0.0018), (0.002, 0.003), (0.012, 0.004)] {
        let at = |k: usize| DVec3::new(big + a * [1.0, 1.0, 0.0, -1.0, -1.0, -1.0, 0.0, 1.0, 1.0][k], 0.0, b * [0.0, 1.0, 1.0, 1.0, 0.0, -1.0, -1.0, -1.0, 0.0][k]);
        let knots = [0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0].map(|k| k * TAU).to_vec();
        let oval = NurbsCurve { degree: 2, knots, poles: (0..9).map(at).collect(), weights: (0..9).map(|k| if k % 2 == 0 { 1.0 } else { w }).collect(), spans: Default::default() };
        let v = vec![at(0)];
        let e = vec![
            MeshEdge { curve: Some(Curve::Circle { center: DVec3::ZERO, normal: DVec3::Z, xdir: DVec3::X, radius: big + a }), v: [0, 0], t0: 0.0, t1: TAU },
            MeshEdge { curve: Some(Curve::Nurbs { index: 0, t0: 0.0, t1: TAU }), v: [0, 0], t0: 0.0, t1: TAU },
        ];
        let steps = 20000;
        let on = |i: usize| (TAU * i as f64 / steps as f64).sin_cos();
        let whole: f64 = (0..steps).map(|i| (on(i), on(i + 1))).map(|((s, c), (t, d))| 0.5 * TAU * (2.0 * big + a * (c + d)) * (a * (d - c)).hypot(b * (t - s))).sum();
        let curves = [oval];
        // Its loop from either of its edges, either way round.
        for uses in [[(0, false), (1, false), (0, true), (1, true)], [(1, false), (0, true), (1, true), (0, false)], [(0, true), (1, false), (0, false), (1, true)]] {
            let uses = uses.map(|(edge, reversed)| Use { edge, reversed }).to_vec();
            let face = MeshFace { surface: MeshSurface::Revolution { curve: 0, origin: DVec3::ZERO, axis: DVec3::Z, by: 0.0 }, loops: vec![uses.clone()] };
            for q in [6.0, 3.0, 1.0, 0.24] {
                let defl = Deflection { linear: 1e-4 * q, angular: TAU / 36.0 * q };
                let out = mesh_body_with(&v, &e, std::slice::from_ref(&face), defl, MeshNurbs { curves: &curves, ..Default::default() });
                let m = out.faces[0].as_ref().unwrap_or_else(|| panic!("{a} x {b} at {q}, {uses:?}: not meshed"));
                let has: f64 = m.triangles.iter().map(|t| t.map(|i| m.points[i as usize])).map(|[a, b, c]| (b - a).cross(c - a).length() / 2.0).sum();
                assert!((has / whole - 1.0).abs() <= 1.05 * area_off(defl), "{a} x {b} at {q}: {:+.4} of {:.4}", has / whole - 1.0, area_off(defl));
            }
        }
    }
}

/// A wall of a tube whose B-spline is closed across the tube, over the seam (a lofted ring's inner wall): finer steps
/// never take its outline apart. The display's steps, by angle alone: meshed whole, or left to the kernel at once.
#[test]
fn a_wall_over_its_tubes_seam_does_not_split_its_edges_for_ever() {
    use std::f64::consts::FRAC_PI_3;
    use crate::nurbs::NurbsSurface;
    let (r, long, w) = (0.01, 0.02, 0.5f64.sqrt());
    let round = [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (-1.0, 1.0), (-1.0, 0.0), (-1.0, -1.0), (0.0, -1.0), (1.0, -1.0), (1.0, 0.0)];
    let tube = NurbsSurface {
        udegree: 1,
        vdegree: 2,
        uknots: vec![0.0, 0.0, 1.0, 1.0],
        vknots: vec![0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0],
        nu: 2,
        nv: 9,
        poles: [0.0, long].iter().flat_map(|&z| round.map(|(x, y)| DVec3::new(r * x, r * y, z))).collect(),
        weights: (0..18).map(|k| if k % 9 % 2 == 0 { 1.0 } else { w }).collect(),
    };
    let surfaces = [tube];
    for by in [-2e-3, 1e-3] {
        // (∂u × ∂v is inward.)
        let radius = r - by;
        let at = |turn: f64, z: f64| DVec3::new(radius * turn.cos(), radius * turn.sin(), z);
        let v = vec![at(-FRAC_PI_3, 0.0), at(FRAC_PI_3, 0.0), at(FRAC_PI_3, long), at(-FRAC_PI_3, long)];
        let arc = |z: f64, a: u32, b: u32| MeshEdge { curve: Some(Curve::Circle { center: DVec3::Z * z, normal: DVec3::Z, xdir: DVec3::X, radius }), v: [a, b], t0: -FRAC_PI_3, t1: FRAC_PI_3 };
        let line = |a: u32, b: u32| MeshEdge { curve: Some(Curve::Line), v: [a, b], t0: 0.0, t1: long };
        let e = vec![arc(0.0, 0, 1), line(1, 2), arc(long, 3, 2), line(0, 3)];
        let uses = [(0, false), (1, false), (2, true), (3, true)].map(|(edge, reversed)| Use { edge, reversed }).to_vec();
        let face = MeshFace { surface: MeshSurface::Offset { index: 0, by }, loops: vec![uses] };
        let defl = Deflection { linear: 0.1, angular: TAU / 36.0 };
        let out = mesh_body_with(&v, &e, std::slice::from_ref(&face), defl, MeshNurbs { surfaces: &surfaces, linear: 1e-5, ..Default::default() });
        let nodes: Vec<usize> = out.edges.iter().flatten().map(|n| n.points.len()).collect();
        assert!(nodes.iter().all(|&n| n < 64), "by {by}: {nodes:?} nodes on its edges");
        if let Some(m) = &out.faces[0] {
            let has: f64 = m.triangles.iter().map(|t| t.map(|i| m.points[i as usize])).map(|[a, b, c]| (b - a).cross(c - a).length() / 2.0).sum();
            assert!((has / (2.0 * FRAC_PI_3 * radius * long) - 1.0).abs() < 0.01, "by {by}: {has:e}");
        }
    }
}

/// An offset further in than its surface bends at one end (a lofted ring's inner wall beside a 0.2 mm curl) turns back over
/// itself there, and no finer steps give it its area. The same wall outward is meshed.
#[test]
fn an_offset_past_its_surfaces_bends_is_the_kernels() {
    use crate::nurbs::{NurbsCurve, NurbsSurface};
    let (long, pieces) = (0.02, 60);
    let profile = [(0.0, 0.0), (5e-3, 0.0), (9.8e-3, 0.0), (1e-2, 0.0), (1e-2, 2e-4)];
    let surfaces = [NurbsSurface {
        udegree: 2,
        vdegree: 1,
        uknots: vec![0.0, 0.0, 0.0, 0.4, 0.8, 1.0, 1.0, 1.0],
        vknots: vec![0.0, 0.0, 1.0, 1.0],
        nu: 5,
        nv: 2,
        poles: profile.iter().flat_map(|&(x, y)| [0.0, long].map(|z| DVec3::new(x, y, z))).collect(),
        weights: vec![1.0; 10],
    }];
    for by in [-1e-3, 1e-3] {
        let wall = GridOffset { base: GridNurbs::new(&surfaces[0], false), by };
        // (Its rims by cubics, each with the wall's own points and slopes.)
        let rim = |v: f64| {
            let ends: Vec<[DVec3; 6]> = (0..=pieces).map(|k| wall.derivs(k as f64 / pieces as f64, v)).collect();
            let third = 1.0 / (3 * pieces) as f64;
            let poles = ends.windows(2).flat_map(|w| [w[0][0], w[0][0] + third * w[0][1], w[1][0] - third * w[1][1]]).chain([ends[pieces][0]]).collect::<Vec<_>>();
            let knots = [0.0].into_iter().chain((0..=pieces).flat_map(|k| [k as f64 / pieces as f64; 3])).chain([1.0]).collect();
            NurbsCurve { degree: 3, knots, weights: vec![1.0; poles.len()], poles, spans: Default::default() }
        };
        let curves = [rim(0.0), rim(1.0)];
        let v = vec![wall.at(0.0, 0.0), wall.at(1.0, 0.0), wall.at(1.0, 1.0), wall.at(0.0, 1.0)];
        let curve = |index: u32, a: u32, b: u32| MeshEdge { curve: Some(Curve::Nurbs { index, t0: 0.0, t1: 1.0 }), v: [a, b], t0: 0.0, t1: 1.0 };
        let line = |a: u32, b: u32| MeshEdge { curve: Some(Curve::Line), v: [a, b], t0: 0.0, t1: long };
        let e = vec![curve(0, 0, 1), line(1, 2), curve(1, 3, 2), line(0, 3)];
        let uses = [(0, false), (1, false), (2, true), (3, true)].map(|(edge, reversed)| Use { edge, reversed }).to_vec();
        let face = MeshFace { surface: MeshSurface::Offset { index: 0, by }, loops: vec![uses] };
        let defl = Deflection { linear: 0.03, angular: TAU / 36.0 };
        let nurbs = MeshNurbs { curves: &curves, surfaces: &surfaces, linear: 1e-5, ..Default::default() };
        let out = mesh_body_with(&v, &e, std::slice::from_ref(&face), defl, nurbs);
        let area = out.faces[0].as_ref().map(|m| m.triangles.iter().map(|t| t.map(|i| m.points[i as usize])).map(|[a, b, c]| (b - a).cross(c - a).length() / 2.0).sum::<f64>());
        if by < 0.0 {
            assert!(area.is_none(), "by {by}: area {area:?}");
        } else {
            let along: f64 = (0..4000).map(|k| wall.at(k as f64 / 4000.0, 0.0).distance(wall.at((k + 1) as f64 / 4000.0, 0.0))).sum();
            assert!(area.is_some_and(|a| (a / (along * long) - 1.0).abs() < 0.01), "by {by}: area {area:?} of {:e}", along * long);
        }
    }
}

#[test]
fn ripples_narrower_than_the_steps_are_not_cut_into() {
    // 2 x 2 mm with straight sides, 20 ripples 0.1 mm long and 0.02 mm high each way inside it, seen at a chord 0.1 mm off.
    let (side, each) = (2e-3f64, 8);
    let n = 20 * each;
    let turn = |k: usize| (TAU * k as f64 / each as f64).sin();
    let inside = |k: usize| k >= each && k + each <= n;
    let height = |i: usize, j: usize| if inside(i) && inside(j) { 0.02e-3 * turn(i) * turn(j) } else { 0.0 };
    let clamped = |n: usize| [vec![0.0; 3], (0..n - 2).map(|k| k as f64 / (n - 3) as f64).collect(), vec![1.0; 3]].concat();
    let along = |k: usize| side * k as f64 / n as f64;
    let poles = (0..=n).flat_map(|i| (0..=n).map(move |j| (i, j))).map(|(i, j)| DVec3::new(along(i), along(j), height(i, j))).collect();
    let surface = crate::nurbs::NurbsSurface { udegree: 3, vdegree: 3, uknots: clamped(n + 1), vknots: clamped(n + 1), nu: n + 1, nv: n + 1, poles, weights: Vec::new() };
    let v = [(0.0, 0.0), (side, 0.0), (side, side), (0.0, side)].map(|(x, y)| DVec3::new(x, y, 0.0));
    let e = [(0, 1), (1, 2), (2, 3), (3, 0)].map(|(a, b)| MeshEdge { curve: Some(Curve::Line), v: [a, b], t0: 0.0, t1: side });
    let uses = (0..4).map(|edge| Use { edge, reversed: false }).collect();
    let face = MeshFace { surface: MeshSurface::Nurbs { index: 0 }, loops: vec![uses] };
    let out = mesh_body_with(&v, &e, std::slice::from_ref(&face), Deflection { linear: 0.1e-3, angular: TAU / 36.0 }, MeshNurbs { surfaces: std::slice::from_ref(&surface), ..Default::default() });
    let many = out.faces[0].as_ref().expect("meshed").triangles.len();
    assert!(many < 150_000, "{many} triangles");
}

/// A chamfer's corner whose inner end is a round of next to no radius (a 1 mm chamfer on a 1 mm round, 1e-10 off):
/// its cone and the flat face beside it are meshed here, on the same nodes, each with its area.
#[test]
fn a_corner_round_of_next_to_no_radius_is_meshed() {
    use std::f64::consts::FRAC_PI_2;
    let (r, side) = (0.001, 0.02);
    for tiny in [1e-10, 1e-9, 3e-8] {
        let top = DVec3::new(0.0, 0.0, r - tiny);
        let v = vec![DVec3::X * r, DVec3::Y * r, top + DVec3::X * tiny, top + DVec3::Y * tiny, top + DVec3::new(tiny, -side, 0.0), top + DVec3::new(-side, -side, 0.0), top + DVec3::new(-side, tiny, 0.0)];
        let circle = |center: DVec3, radius: f64| Some(Curve::Circle { center, normal: DVec3::Z, xdir: DVec3::X, radius });
        let line = |a: u32, b: u32| MeshEdge { curve: Some(Curve::Line), v: [a, b], t0: 0.0, t1: v[a as usize].distance(v[b as usize]) };
        let e = vec![
            MeshEdge { curve: circle(DVec3::ZERO, r), v: [0, 1], t0: 0.0, t1: FRAC_PI_2 },
            MeshEdge { curve: circle(top, tiny), v: [2, 3], t0: 0.0, t1: FRAC_PI_2 },
            line(0, 2),
            line(1, 3),
            line(4, 2),
            line(3, 6),
            line(6, 5),
            line(5, 4),
        ];
        let on = |edge: u32, reversed: bool| Use { edge, reversed };
        let angle = -std::f64::consts::FRAC_PI_4;
        let cone = MeshSurface::Cone { origin: DVec3::ZERO, axis: DVec3::Z, xdir: DVec3::X, direct: true, radius: r, angle };
        let flat = MeshSurface::Plane { origin: top, normal: DVec3::Z, xdir: DVec3::X };
        let faces = [
            MeshFace { surface: cone, loops: vec![vec![on(0, false), on(3, false), on(1, true), on(2, true)]] },
            MeshFace { surface: flat, loops: vec![vec![on(4, false), on(1, false), on(5, false), on(6, false), on(7, false)]] },
        ];
        let own = [FRAC_PI_2 * (r + tiny) * (r - tiny) * std::f64::consts::SQRT_2 / 2.0, (side + tiny) * (side + tiny)];
        for (q, most) in [(6.0, 9.0), (3.0, 2.28), (1.0, 0.5), (0.24, 0.5)] {
            let turn = 4.0 * std::f64::consts::PI / 72.0 * q;
            let out = mesh_body(&v, &e, &faces, Deflection { linear: side * q, angular: turn });
            for (k, m) in out.faces.iter().enumerate() {
                let m = m.as_ref().unwrap_or_else(|| panic!("radius {tiny}, {q}: face {k} meshed here"));
                let off = 100.0 * (area_of(m) / own[k] - 1.0).abs();
                assert!(off < most, "radius {tiny}, {q}: face {k} {off:.2} % off");
            }
        }
    }
}

/// The chamfer of a hex nut's side: a flat side met by the chamfer's cone in a hyperbola. The flat face and the cone's
/// strip above it are both meshed here, on the same nodes, and keep their area; so is a side along a ruling of the
/// cone (a parabola), its nodes on it.
#[test]
fn a_flat_side_under_a_chamfers_cone_is_meshed() {
    // The cone z = high - r tan(30°) about z; the side x = across, y from -half to half, down to z 0.
    let (across, slope) = (0.008f64, 30f64.to_radians().tan());
    let half = across * slope;
    let corner = across.hypot(half);
    let high = 0.005 + corner * slope;
    let on_side = |y: f64| DVec3::new(across, y, high - across.hypot(y) * slope);
    // On the side: (z - high)² / slope² - y² = across²: about (across, 0, high), opening down.
    let hyperbola = Curve::Hyperbola { center: DVec3::new(across, 0.0, high), normal: -DVec3::X, xdir: -DVec3::Z, major: across * slope, minor: across, faces: [(0, 0); 2] };
    let ydir = (-DVec3::X).cross(-DVec3::Z);
    let t = (half / across).asinh() * ydir.y.signum();
    let line = |a: DVec3, b: DVec3, v: [u32; 2]| MeshEdge { curve: Some(Curve::Line), v, t0: 0.0, t1: a.distance(b) };
    let from = |s: f64| on_side(across * s.sinh() * ydir.y);
    // The cone's ring above: where it is as wide as the side is far.
    let ring_z = high - 0.9 * across * slope;
    let turn = (half / across).atan();
    let ring = |u: f64| DVec3::new(0.9 * across * u.cos(), 0.9 * across * u.sin(), ring_z);
    let (first, last) = (from(-t.abs()), from(t.abs()));
    let v = vec![first, last, DVec3::new(across, last.y, 0.0), DVec3::new(across, first.y, 0.0), ring(-turn), ring(turn)];
    let (low, up) = if first.y < last.y { (0, 1) } else { (1, 0) };
    let e = vec![
        MeshEdge { curve: Some(hyperbola), v: [0, 1], t0: -t.abs(), t1: t.abs() },
        line(v[1], v[2], [1, 2]),
        line(v[2], v[3], [2, 3]),
        line(v[3], v[0], [3, 0]),
        MeshEdge { curve: Some(Curve::Circle { center: DVec3::Z * ring_z, normal: DVec3::Z, xdir: DVec3::X, radius: 0.9 * across }), v: [4, 5], t0: -turn, t1: turn },
        line(v[low], v[4], [low as u32, 4]),
        line(v[up], v[5], [up as u32, 5]),
    ];
    let on = |edge: u32, reversed: bool| Use { edge, reversed };
    let flat = MeshSurface::Plane { origin: v[3], normal: DVec3::X, xdir: DVec3::Y };
    let cone = MeshSurface::Cone { origin: DVec3::Z * ring_z, axis: DVec3::Z, xdir: DVec3::X, direct: true, radius: 0.9 * across, angle: -60f64.to_radians() };
    let faces = [
        MeshFace { surface: flat, loops: vec![vec![on(0, false), on(1, false), on(2, false), on(3, false)]] },
        MeshFace { surface: cone, loops: vec![vec![on(0, low == 1), on(6, false), on(4, true), on(5, true)]] },
    ];
    // Each by a fine sum over its angle or width.
    let n = 20000;
    let mids = |a: f64, b: f64| (0..n).map(move |k| a + (b - a) * (k as f64 + 0.5) / n as f64);
    let own = [
        mids(-half, half).map(|y| on_side(y).z).sum::<f64>() * 2.0 * half / n as f64,
        mids(-turn, turn).map(|u| 0.5 * ((across / u.cos()).powi(2) - (0.9 * across).powi(2)) * (1.0 + slope * slope).sqrt()).sum::<f64>() * 2.0 * turn / n as f64,
    ];
    for (q, most) in [(6.0, 9.0), (3.0, 2.28), (1.0, 0.5), (0.24, 0.5)] {
        let defl = Deflection { linear: 0.02 * q, angular: 4.0 * std::f64::consts::PI / 72.0 * q };
        let out = mesh_body(&v, &e, &faces, defl);
        let edge = out.edges[0].as_ref().expect("the hyperbola's nodes");
        for (p, w) in edge.points.iter().zip(edge.params.windows(2)) {
            assert!(p.distance(on_side(p.y)) < 1e-12, "{q}: a node {} m off the edge", p.distance(on_side(p.y)));
            assert!(w[0] < w[1], "{q}: its steps in turn");
        }
        for (k, m) in out.faces.iter().enumerate() {
            let m = m.as_ref().unwrap_or_else(|| panic!("{q}: face {k} meshed here"));
            let off = 100.0 * (area_of(m) / own[k] - 1.0).abs();
            assert!(off < most, "{q}: face {k} {off:.2} % off");
        }
    }
    let focal = 0.002;
    let parabola = Curve::Parabola { center: DVec3::ZERO, normal: DVec3::Z, xdir: DVec3::X, focal, faces: [(0, 0); 2] };
    let at = |t: f64| DVec3::new(t * t / (4.0 * focal), t, 0.0);
    let edge = MeshEdge { curve: Some(parabola), v: [0, 1], t0: -0.004, t1: 0.007 };
    let defl = Deflection { linear: 2e-5, angular: 0.35 };
    let nodes = edge_nodes(&[at(-0.004), at(0.007)], &edge, defl).expect("the parabola's nodes");
    for (w, t) in nodes.points.windows(2).zip(nodes.params.windows(2)) {
        assert!(w[0].distance(at(t[0])) < 1e-12 && ((w[0] + w[1]) * 0.5).distance(at(0.5 * (t[0] + t[1]))) <= defl.linear, "sag at {}", t[0]);
    }
    // What each step's chord cuts off its arc, against a fine sum.
    for (curve, t0, t1) in [(hyperbola, -0.5, 0.9), (parabola, -0.004, 0.007)] {
        let p = |t: f64| conic_at(&curve, t).unwrap()[0];
        let sum: DVec3 = (0..n).map(|k| [k, k + 1].map(|k| p(t0 + (t1 - t0) * k as f64 / n as f64) - p(t0))).map(|[a, b]| a.cross(b) * 0.5).sum();
        let edges = [MeshEdge { curve: Some(curve), v: [0, 1], t0, t1 }];
        let bends = Bends { edges: &edges, nurbs: MeshNurbs::default(), kept: vec![Default::default()] };
        let cut = bends.of(0, (t0, p(t0)), (t1, p(t1))).unwrap().cut;
        assert!(cut.distance(sum) < 1e-6 * sum.length(), "cut {cut} of {sum}");
    }
}

/// A grid of 4 × 3 squares, each in two triangles: its sides once each in order, a triangle's own, how many it is on; and
/// the directed ones as triangles come and go.
#[test]
fn triangles_sides_are_numbered_once_each() {
    let at = |i: u32, j: u32| i * 4 + j;
    let mut triangles: Vec<[u32; 3]> = (0..4).flat_map(|i| (0..3).flat_map(move |j| [[at(i, j), at(i + 1, j), at(i + 1, j + 1)], [at(i, j), at(i + 1, j + 1), at(i, j + 1)]])).collect();
    let sides = Sides::of(&triangles, 20);
    let mut want: Vec<(u32, u32)> = triangles.iter().flat_map(|t| (0..3).map(|k| (t[k].min(t[(k + 1) % 3]), t[k].max(t[(k + 1) % 3])))).collect();
    want.sort_unstable();
    let on: Vec<u32> = want.chunk_by(|a, b| a == b).map(|c| c.len() as u32).collect();
    want.dedup();
    assert_eq!((&sides.all, &sides.on), (&want, &on));
    for (t, of) in triangles.iter().zip(&sides.of) {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            assert_eq!(sides.all[of[k] as usize], (a.min(b), a.max(b)));
        }
    }
    let mut on = Directed::of(&triangles, 20);
    let every = |on: &Directed, triangles: &[[u32; 3]]| {
        for a in 0..20 {
            for b in 0..20 {
                let i = triangles.iter().position(|t| (0..3).any(|k| (t[k], t[(k + 1) % 3]) == (a, b)));
                assert_eq!(on.triangle(a, b), i, "{a} to {b}");
            }
        }
    };
    every(&on, &triangles);
    // Each square's diagonal the other way.
    for i in (0..triangles.len()).step_by(2) {
        let ([a, b, c], [_, _, d]) = (triangles[i], triangles[i + 1]);
        on.drop(i, triangles[i]);
        on.drop(i + 1, triangles[i + 1]);
        (triangles[i], triangles[i + 1]) = ([a, b, d], [b, c, d]);
        on.add(i, triangles[i]);
        on.add(i + 1, triangles[i + 1]);
        every(&on, &triangles);
    }
}

/// A thin rolling-ball fillet as a kernel gives it, a quadratic arc across and a cubic along: `round` in radius and `across`
/// radians wide, along a rim `radius` round over `span` radians, rolled over by `roll` on its way and thicker by half at its end.
fn curled_round(radius: f64, round: f64, across: f64, span: f64, roll: f64) -> (Vec<DVec3>, Vec<MeshEdge>, Vec<MeshFace>, Vec<crate::nurbs::NurbsCurve>, crate::nurbs::NurbsSurface) {
    let (nv, c) = (40, (0.5 * across).cos());
    let station = |j: usize| {
        let f = j as f64 / (nv - 1) as f64;
        let (a, tilt, r) = (span * f, roll * f, round * (1.0 + 0.5 * f));
        let (out, foot) = (DVec3::new(a.cos(), a.sin(), 0.0), DVec3::new(radius * a.cos(), radius * a.sin(), 3e-3 * (3.0 * f).sin()));
        let at = |u: f64, r: f64| foot + r * (out * (u + tilt).cos() + DVec3::Z * (u + tilt).sin());
        [at(-0.5 * across, r), at(0.0, r / c), at(0.5 * across, r)]
    };
    let sections: Vec<[DVec3; 3]> = (0..nv).map(station).collect();
    let inner = (1..nv - 3).map(|k| k as f64 / (nv - 3) as f64);
    let vknots: Vec<f64> = [0.0; 4].into_iter().chain(inner).chain([1.0; 4]).collect();
    let curve = |degree: usize, knots: Vec<f64>, poles: Vec<DVec3>, weights: Vec<f64>| crate::nurbs::NurbsCurve { degree, knots, poles, weights, spans: Default::default() };
    let side = |i: usize| curve(3, vknots.clone(), sections.iter().map(|s| s[i]).collect(), vec![1.0; nv]);
    let end = |j: usize| curve(2, vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], sections[j].to_vec(), vec![1.0, c, 1.0]);
    let curves = vec![end(0), side(2), end(nv - 1), side(0)];
    let v = vec![sections[0][0], sections[0][2], sections[nv - 1][2], sections[nv - 1][0]];
    let e = [[0, 1], [1, 2], [3, 2], [0, 3]].into_iter().enumerate().map(|(k, v)| MeshEdge { curve: Some(Curve::Nurbs { index: k as u32, t0: 0.0, t1: 1.0 }), v, t0: 0.0, t1: 1.0 }).collect();
    let surface = crate::nurbs::NurbsSurface {
        udegree: 2,
        vdegree: 3,
        uknots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        vknots,
        nu: 3,
        nv,
        poles: (0..3).flat_map(|i| sections.iter().map(move |s| s[i])).collect(),
        weights: [1.0, c, 1.0].into_iter().flat_map(|w| vec![w; nv]).collect(),
    };
    let f = vec![MeshFace { surface: MeshSurface::Nurbs { index: 0 }, loops: vec![vec![Use { edge: 0, reversed: false }, Use { edge: 1, reversed: false }, Use { edge: 2, reversed: true }, Use { edge: 3, reversed: true }]] }];
    (v, e, f, curves, surface)
}

/// How deep a face's triangles cut into its surface at their sides' middles (`off`: a point's distance from it), the most
/// one's corners' normals are apart, and the most one that rises by more than 2 µm leans off them (degrees).
fn cut_and_turn(m: &FaceMesh, off: impl Fn(DVec3) -> f64) -> (f64, f64, f64) {
    let (mut deep, mut turn, mut lean) = (0f64, 0f64, 0f64);
    for t in &m.triangles {
        let ([p, q, r], face) = (t.map(|k| m.points[k as usize]), t.iter().map(|&k| m.normals[k as usize]).sum::<DVec3>());
        let flat = (q - p).cross(r - p);
        let (long, by) = (p.distance(q).max(q.distance(r)).max(r.distance(p)), flat.angle_between(face));
        if flat.length() / long * by.sin() > 2e-6 {
            lean = lean.max(by.to_degrees());
        }
        for k in 0..3 {
            let (a, b) = (t[k] as usize, t[(k + 1) % 3] as usize);
            deep = deep.max(off(0.5 * (m.points[a] + m.points[b])));
            turn = turn.max(m.normals[a].angle_between(m.normals[b]).to_degrees());
        }
    }
    (deep, turn, lean)
}

#[test]
fn a_thin_fillet_that_curls_is_cut_by_no_triangle() {
    // Its first triangles were laid along it, those of later rounds straight across its bend.
    let mut wrong = Vec::new();
    for (radius, round, across, span, roll) in [(0.015, 7.5e-4, 1.65, 2.2, 0.0), (0.015, 7.5e-4, 1.65, 2.2, 0.8), (0.03, 8e-4, 1.5, 1.2, 1.5), (0.008, 5e-4, 1.6, 3.0, -1.0), (0.06, 1e-3, 1.4, 0.6, 0.3)] {
        let (v, e, f, curves, surface) = curled_round(radius, round, across, span, roll);
        for (angular, linear, free) in [(10.0, 1e-4, 2.5e-5), (10.0, 1e-4, 0.0), (15.0, 2e-4, 4e-5), (30.0, 4e-4, 8e-5), (10.0, 1e-4, 6e-6)] {
            let defl = Deflection { linear, angular: f64::to_radians(angular) };
            let out = mesh_body_with(&v, &e, &f, defl, MeshNurbs { curves: &curves, surfaces: std::slice::from_ref(&surface), linear: free, ..Default::default() });
            let name = format!("{radius} {round} {across} {span} {roll} at {angular}° {:.0} µm", free * 1e6);
            let Some(m) = &out.faces[0] else {
                wrong.push(format!("{name}: not meshed"));
                continue;
            };
            let (deep, turn, lean) = cut_and_turn(m, |p| surface.param_of(p, None).1);
            let most = if free > 0.0 { free } else { linear };
            // (An export, which has no free-form limit, is not shaded: it answers for its distance alone.)
            if deep > 1.5 * most || turn > 2.0 * angular || free > 0.0 && lean > angular {
                wrong.push(format!("{name}: {:.1} µm deep, {turn:.1}° between corners, {lean:.1}° off them, {} triangles", deep * 1e6, m.triangles.len()));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn no_low_triangle_stands_up_in_a_long_round() {
    // Their areas are right at once, so no later round looked at them: one triangle, 25 to 95 µm high, leaned 23 to 47°.
    let mut wrong = Vec::new();
    for (radius, round, across, span, roll) in [(0.037, 5.1e-3, 1.1, 1.7, -0.7), (0.036, 3.6e-3, 1.0, 2.0, 0.6), (0.079, 2.8e-3, 1.1, 1.5, 0.8), (0.09, 2e-3, 0.9, 1.6, -0.9), (0.025, 2.6e-3, 1.4, 1.7, 0.6)] {
        let (v, e, f, curves, surface) = curled_round(radius, round, across, span, roll);
        let defl = Deflection { linear: 1e-4, angular: f64::to_radians(10.0) };
        let out = mesh_body_with(&v, &e, &f, defl, MeshNurbs { curves: &curves, surfaces: std::slice::from_ref(&surface), linear: 4e-5, ..Default::default() });
        let (_, _, lean) = cut_and_turn(out.faces[0].as_ref().unwrap(), |_| 0.0);
        if lean > 10.0 {
            wrong.push(format!("{radius} {round} {across} {span} {roll}: {lean:.1}°"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
