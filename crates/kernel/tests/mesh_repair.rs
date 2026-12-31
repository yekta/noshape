//! Lead 11-08 P1: an exported mesh is a closed surface, each edge used once in each direction. A face whose triangles
//! fold over one another (BRepMesh on cf-sheet-metal-model-plus's flange strip) is re-triangulated from its own nodes.
use noshape_kernel::*;
use glam::DVec2;
use std::collections::HashMap;
use std::f64::consts::TAU;

/// Edges used twice the same way and edges used one way only, corners welded by position.
fn folds_and_holes(t: &Tessellation) -> (usize, usize) {
    let mut id: HashMap<[u32; 3], u32> = HashMap::new();
    let weld: Vec<u32> = t
        .positions
        .iter()
        .map(|p| {
            let n = id.len() as u32;
            *id.entry(p.map(f32::to_bits)).or_insert(n)
        })
        .collect();
    let mut used: HashMap<(u32, u32), u32> = HashMap::new();
    for tri in t.indices.as_chunks::<3>().0 {
        let w = tri.map(|i| weld[i as usize]);
        for k in 0..3 {
            *used.entry((w[k], w[(k + 1) % 3])).or_default() += 1;
        }
    }
    let folds = used.values().filter(|&&n| n > 1).count();
    let holes = used.keys().filter(|(a, b)| !used.contains_key(&(*b, *a))).count();
    (folds, holes)
}

/// The first triangle of the first face with more than one turned over.
fn turn_one_over(t: &mut Tessellation, face: usize) {
    let r = t.faces[face];
    assert!(r.index_count >= 6, "face {face} has {} triangles", r.index_count / 3);
    t.indices.swap(r.first_index as usize + 1, r.first_index as usize + 2);
}

#[test]
fn a_folded_face_is_triangulated_again_closed_and_outward() {
    let part = make_box_corners(DVec3::ZERO, DVec3::new(0.03, 0.02, 0.01)).unwrap();
    let mut t = tessellate(&part, 1e-4, 0.35, true).unwrap();
    assert_eq!(folds_and_holes(&t), (0, 0));
    let before = t.indices.len();
    turn_one_over(&mut t, 0);
    assert_ne!(folds_and_holes(&t), (0, 0));
    assert_eq!(repair_folded_faces(&part, &mut t), 1);
    assert_eq!(folds_and_holes(&t), (0, 0));
    assert_eq!(t.indices.len(), before);
    // Every triangle faces out of the box: its normal away from the centre.
    let centre = DVec3::new(0.015, 0.01, 0.005);
    for tri in t.indices.as_chunks::<3>().0 {
        let [a, b, c] = tri.map(|i| DVec3::from(t.positions[i as usize].map(f64::from)));
        assert!((b - a).cross(c - a).dot((a + b + c) / 3.0 - centre) > 0.0, "a triangle faces into the box");
    }
}

#[test]
fn a_face_that_cannot_be_laid_flat_is_left_as_it_was() {
    // A cylinder's side: its parameter plane doesn't close the rings round it.
    let part = make_cylinder(&Plane::new(DVec3::ZERO, DVec3::Z, DVec3::X), 0.01, 0.02, TAU).unwrap();
    let mut t = tessellate(&part, 1e-4, 0.35, true).unwrap();
    let side = (0..t.faces.len()).max_by_key(|&f| t.faces[f].index_count).unwrap();
    turn_one_over(&mut t, side);
    let folded = t.indices.clone();
    let fixed = repair_folded_faces(&part, &mut t);
    if fixed == 0 {
        assert_eq!(t.indices, folded);
    } else {
        assert_eq!(folds_and_holes(&t), (0, 0));
    }
}

#[test]
fn a_triangle_wound_against_its_neighbours_is_turned_back() {
    let part = make_cylinder(&Plane::new(DVec3::ZERO, DVec3::Z, DVec3::X), 0.01, 0.02, TAU).unwrap();
    let mut t = tessellate_closed(&part, 1e-4, 0.35).unwrap();
    assert_eq!(folds_and_holes(&t), (0, 0));
    let side = (0..t.faces.len()).max_by_key(|&f| t.faces[f].index_count).unwrap();
    turn_one_over(&mut t, side);
    assert_ne!(folds_and_holes(&t), (0, 0));
    assert_eq!(orient_by_neighbours(&mut t), 1);
    assert_eq!(folds_and_holes(&t), (0, 0));
}

/// Two tetrahedra on one side (a sliver's tip, where an outline comes back to its vertex): each side as often one way as
/// the other, so none is wound wrong.
#[test]
fn triangles_that_share_a_side_two_each_way_stay() {
    let mut t = Tessellation {
        positions: vec![[0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, -1.0, 0.0]],
        normals: vec![[0.0, 0.0, 1.0]; 6],
        indices: [(0, 1, 2, 3), (0, 1, 4, 5)].into_iter().flat_map(|(a, b, c, d)| [a, b, d, a, d, c, a, c, b, b, c, d]).collect(),
        ..Default::default()
    };
    let before = t.indices.clone();
    assert_eq!(orient_by_neighbours(&mut t), 0);
    assert_eq!(t.indices, before);
}

/// The impeller's Medium STL (lead 11-25, 3D printing): BRepMesh left a triangle and its copy wound the other way on the
/// bottom face, a fin of no volume (a non-manifold edge). Both go; the mesh is closed again; a closed mesh keeps all.
#[test]
fn a_triangle_pair_wound_both_ways_is_dropped() {
    let part = make_cylinder(&Plane::new(DVec3::ZERO, DVec3::Z, DVec3::X), 0.01, 0.02, TAU).unwrap();
    let mut t = tessellate_closed(&part, 1e-4, 0.35).unwrap();
    let triangles = t.triangle_count();
    assert_eq!(drop_cancelling_pairs(&mut t), 0);
    // A fin on one of the side's triangles: its corners copied, once each way.
    let side = (0..t.faces.len()).max_by_key(|&f| t.faces[f].index_count).unwrap();
    let first = t.faces[side].first_index as usize;
    let corners: Vec<[f32; 3]> = t.indices[first..first + 3].iter().map(|&i| t.positions[i as usize]).collect();
    let base = t.positions.len() as u32;
    for p in &corners {
        t.positions.push(*p);
        t.normals.push([0.0, 0.0, 1.0]);
    }
    let start = t.indices.len() as u32;
    t.indices.extend([base, base + 1, base + 2, base, base + 2, base + 1]);
    t.faces.push(FaceRange { first_index: start, index_count: 6, first_vertex: base, vertex_count: 3 });
    assert_ne!(folds_and_holes(&t), (0, 0));
    assert_eq!(drop_cancelling_pairs(&mut t), 2);
    assert_eq!((folds_and_holes(&t), t.triangle_count()), ((0, 0), triangles));
}

/// A face's area by a quick look is its exact one within half a percent: a plane with a round hole, a cylinder's side cut
/// by a wavy sheet, a ball, the sheet itself, the sheet thickened (an offset's exact area took an export seconds), and a
/// strip with uneven steps, whose creases no even grid tells well.
#[test]
fn a_faces_quick_area_is_the_exact_one() {
    let wave = |y: f64, lift: f64| {
        let points: Vec<_> = (0..4).map(|i| DVec3::new(-30.0 + 20.0 * i as f64, y, 12.0 + lift * (i % 2) as f64)).collect();
        make_wire(&[make_bspline(&points, None, &[0.0, 1.0], &[4, 4], 3, false).unwrap()]).unwrap()
    };
    let sheet = loft(&[wave(-30.0, 2.0), wave(30.0, -3.0)], &LoftOptions::default()).unwrap().shape;
    let post = make_cylinder(&Plane::xy(), 10.0, 30.0, TAU).unwrap();
    let plate = make_box(&Plane::new(DVec3::new(-20.0, -20.0, 0.0), DVec3::Z, DVec3::X), 40.0, 40.0, 5.0).unwrap();
    let holed = cut(&plate, &post).unwrap().shape;
    let pieces = split(std::slice::from_ref(&post), std::slice::from_ref(&sheet), &BooleanOptions::default()).unwrap().shape;
    let ball = make_sphere(&Plane::xy(), 10.0, TAU).unwrap();
    let thick = thicken(&sheet, 3.0, 0.0).unwrap().shape;
    // (Treads of uneven length on the surface, with risers forty times as steep between them.)
    let steps = 24;
    let poles = (0..2 * steps).map(|k| DVec3::new((k / 2) as f64, 5.0 * (k % 2) as f64, if k / 2 % 4 < 2 { 0.0 } else { 40.0 })).collect();
    let mut us: Vec<f64> = (0..steps).map(|i| (i as f64).powf(1.7)).collect();
    us.insert(0, us[0]);
    us.push(us[steps]);
    let creased = BSplineSurfaceData { poles, nu: steps, nv: 2, weights: None, u_knots: us, v_knots: vec![0.0, 0.0, 1.0, 1.0], u_degree: 1, v_degree: 1, u_periodic: false, v_periodic: false };
    let creased = make_bspline_surface(&creased, &[], false).unwrap();
    for (what, shape) in [("the plate", &holed), ("the post's pieces", &pieces), ("the ball", &ball), ("the sheet", &sheet), ("the thick sheet", &thick)] {
        for (i, face) in shape.faces().iter().enumerate() {
            let (exact, quick) = (face.area().unwrap(), face.area_estimate());
            assert!(quick.is_some_and(|quick| (quick / exact - 1.0).abs() < 5e-3), "{what}, face {i}: {quick:?} for {exact}");
        }
    }
    assert_eq!(creased.faces()[0].area_estimate(), None, "no quick area tells a creased strip's");
}

/// Two solids of one part touching in a plane, one turned over onto the other, so its face is a rounding off z 0: the two
/// faces are dropped as one place, so the file's points there are one place too (each solid's rim was open in it).
#[test]
fn solids_touching_within_rounding_export_closed() {
    // (Three-cornered: the two faces' triangles are the same ones.)
    let wedge = |side: f64| {
        let corners = [(0.0, 0.0), (0.05, 0.0), (0.02, 0.03 * side)].map(|(x, y)| glam::DVec2::new(x, y));
        let sides = [0, 1, 2].map(|k| Segment2d::Line { a: corners[k], b: corners[(k + 1) % 3] });
        extrude(&make_face_2d(&Plane::xy(), &sides, &[]).unwrap(), DVec3::Z * 0.01).unwrap().shape
    };
    let over = Transform::Rotate { origin: DVec3::ZERO, axis: DVec3::X, angle: std::f64::consts::PI };
    let part = Shape::compound(&[wedge(-1.0), wedge(1.0).transformed(&over).unwrap()]);
    for t in [tessellate_export(&part, 1e-4, 0.2, 0.0).unwrap(), tessellate_closed(&part, 1e-4, 0.2).unwrap()] {
        assert_eq!((folds_and_holes(&t), t.triangle_count()), ((0, 0), 14));
    }
}

/// Two solids touching over a part of a face: what both lose there isn't missing, and the export keeps its own mesh (it
/// meshed the whole part a second time, and took that one).
#[test]
fn a_face_touched_over_a_part_is_whole_in_an_export() {
    // (The four-cornered one's diagonal is the three-cornered one's side: one triangle of both.)
    let corners = [(0.0, 0.0), (0.05, 0.0), (0.02, 0.03), (0.025, -0.04)].map(DVec2::from);
    let prism = |of: &[usize], up: f64| {
        let sides: Vec<_> = (0..of.len()).map(|k| Segment2d::Line { a: corners[of[k]], b: corners[of[(k + 1) % of.len()]] }).collect();
        extrude(&make_face_2d(&Plane::xy(), &sides, &[]).unwrap(), DVec3::Z * up).unwrap().shape
    };
    let part = Shape::compound(&[prism(&[0, 1, 2], 0.01), prism(&[0, 3, 1, 2], -0.01)]);
    let t = tessellate_export(&part, 2e-4, 0.2, 0.0).unwrap();
    assert_eq!((folds_and_holes(&t), t.rust_faces, t.triangle_count()), ((0, 0), 0, 18));
    let lost = t.faces.iter().filter(|f| f.index_count == 0).count();
    assert_eq!(lost, 1, "the smaller one's end, all of it on the other's");
}

/// A flat face smaller than the chord an export may cut off: its triangle over a hollow side is within that, and no
/// reason to mesh the whole part again.
#[test]
fn a_tiny_flat_faces_hollow_side_may_be_cut_straight() {
    let (a, b, c) = (DVec2::ZERO, DVec2::new(3e-4, 0.0), DVec2::new(0.0, 2.5e-4));
    let hollow = Segment2d::BSpline { poles: vec![b, DVec2::new(5e-5, 2.5e-5), c], weights: None, knots: vec![0.0, 1.0], mults: vec![3, 3], degree: 2, periodic: false };
    let sides = [Segment2d::Line { a, b }, hollow, Segment2d::Line { a: c, b: a }];
    let part = extrude(&make_face_2d(&Plane::xy(), &sides, &[]).unwrap(), DVec3::Z * 5e-3).unwrap().shape;
    let t = tessellate_export(&part, 1e-3, 1.5, 1e-3).unwrap();
    assert_eq!((folds_and_holes(&t), t.rust_faces, t.triangle_count()), ((0, 0), 0, 8));
}

/// A second mesh for the sake of a face noshape's mesher declines ends there: BRepMesh would leave it open once more.
#[test]
fn a_mesh_whose_open_face_is_declined_is_given_up() {
    let part = make_box_corners(DVec3::ZERO, DVec3::new(0.011, 0.012, 0.013)).unwrap();
    let of = |ours: &[u32]| mesh::tessellate_closed_by(&part, 1e-4, 0.2, ours);
    set_rust_mesh(false);
    let (declined, left) = (of(&[2]).map(|_| ()), of(&[]).map(|(t, _)| t.rust_faces));
    set_rust_mesh(true);
    assert!(declined.is_err_and(|e| e.to_string().contains("declines")));
    assert_eq!(left.unwrap(), 0, "all BRepMesh's");
    let other = make_box_corners(DVec3::ONE, DVec3::new(1.011, 1.012, 1.013)).unwrap();
    assert_eq!(mesh::tessellate_closed_by(&other, 1e-4, 0.2, &[2]).unwrap().0.rust_faces, 6);
}

/// A plate whose top has ripples lower than half the export's chord: BRepMesh's mesh leaves them out, short of the face's
/// area with every part of its outline covered, and no reason to mesh the part again.
#[test]
fn a_rippled_face_covered_whole_keeps_its_mesh_in_an_export() {
    let (high, wide, n) = (2e-4, 6e-4, 25);
    let up = |i: usize, j: usize| if i % 2 == 1 && i + 2 < n && j > 1 && j + 2 < n { high } else { 0.0 };
    let poles = (0..n * n).map(|k| DVec3::new((k / n) as f64 * wide / 2.0, (k % n) as f64 * wide / 2.0, up(k / n, k % n))).collect();
    let knots: Vec<f64> = (0..n + 4).map(|k| k.clamp(3, n) as f64).collect();
    let top = BSplineSurfaceData { poles, nu: n, nv: n, weights: None, u_knots: knots.clone(), v_knots: knots, u_degree: 3, v_degree: 3, u_periodic: false, v_periodic: false };
    let part = extrude(&make_bspline_surface(&top, &[], false).unwrap(), DVec3::Z * -0.005).unwrap().shape;
    let t = tessellate_export(&part, 8e-4, 1.0, 0.0).unwrap();
    assert_eq!((folds_and_holes(&t), t.rust_faces), ((0, 0), 0));
}

/// A box one of whose edges has a curve that wanders 40 mm off between its corners, 5 mm apart, within the edge's own
/// tolerance (what a failed intersection leaves): meshed and drawn straight, and closed.
#[test]
fn an_edge_that_wanders_off_within_its_tolerance_is_straight() {
    let text = include_str!("data/fix/box-corner-off.brep");
    let bent = text
        .replacen("Curves 12\n1 0 0 0 0 0 1 \n", "Curves 12\n7 0 0 4 5 2 0 0 0 -0.1 -0.1 0 0 0 0.002 0 0 0.004 0 0 0.005 0 5 0.005 5\n", 1)
        .replacen(" 1e-07 1 1 0\n1  1 0 0 0.005\n", " 0.07 1 1 0\n1  1 0 0 0.005\n", 1);
    assert_eq!(bent.matches("0.07 1 1 0").count(), 1);
    let part = Shape::from_brep_bytes(bent.as_bytes()).unwrap();
    for t in [tessellate(&part, 1e-4, 0.35, true).unwrap(), tessellate_closed(&part, 1e-4, 0.35).unwrap()] {
        assert_eq!((folds_and_holes(&t), t.triangle_count()), ((0, 0), 12));
        assert!(t.edges.iter().all(|e| e.point_count == 2));
    }
}
