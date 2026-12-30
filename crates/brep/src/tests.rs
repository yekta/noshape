use crate::*;
use glam::DVec3;

const TOL: f64 = 1e-7;

/// A prism: the polygon `base` (counter-clockwise seen from +z) at z0, extruded to z1.
fn prism(base: &[(f64, f64)], z0: f64, z1: f64) -> Body {
    let n = base.len();
    let mut b = Body::default();
    for &z in &[z0, z1] {
        for &(x, y) in base {
            b.vertices.push(DVec3::new(x, y, z));
        }
    }
    let n32 = n as u32;
    // Bottom edges 0..n, top edges n..2n, vertical edges 2n..3n.
    for k in 0..n32 {
        b.edges.push(Edge { v: [k, (k + 1) % n32], curve: Curve::Line });
    }
    for k in 0..n32 {
        b.edges.push(Edge { v: [n32 + k, n32 + (k + 1) % n32], curve: Curve::Line });
    }
    for k in 0..n32 {
        b.edges.push(Edge { v: [k, n32 + k], curve: Curve::Line });
    }
    let fw = |e: u32| Use { edge: e, reversed: false };
    let rv = |e: u32| Use { edge: e, reversed: true };
    b.faces.push(Face {
        surface: Surface::Plane { origin: DVec3::new(0.0, 0.0, z0), normal: DVec3::Z },
        reversed: true,
        loops: vec![(0..n32).rev().map(rv).collect()],
    });
    b.faces.push(Face { surface: Surface::Plane { origin: DVec3::new(0.0, 0.0, z1), normal: DVec3::Z }, reversed: false, loops: vec![(0..n32).map(|k| fw(n32 + k)).collect()] });
    for k in 0..n {
        let (a, c) = (base[k], base[(k + 1) % n]);
        let normal = DVec3::new(c.1 - a.1, a.0 - c.0, 0.0).normalize();
        let k32 = k as u32;
        b.faces.push(Face {
            surface: Surface::Plane { origin: DVec3::new(a.0, a.1, z0), normal },
            reversed: false,
            loops: vec![vec![fw(k32), fw(2 * n32 + (k32 + 1) % n32), rv(n32 + k32), rv(2 * n32 + k32)]],
        });
    }
    b.solids.push(Solid { shells: vec![(0..b.faces.len() as u32).collect()] });
    b
}

fn cuboid(lo: (f64, f64, f64), hi: (f64, f64, f64)) -> Body {
    prism(&[(lo.0, lo.1), (hi.0, lo.1), (hi.0, hi.1), (lo.0, hi.1)], lo.2, hi.2)
}

fn volume(b: &Body) -> f64 {
    let mut v = 0.0;
    for f in &b.faces {
        let Surface::Plane { origin, .. } = f.surface else { panic!("planes only") };
        for l in &f.loops {
            for u in l {
                let e = b.edges[u.edge as usize];
                let (p, q) = if u.reversed { (e.v[1], e.v[0]) } else { (e.v[0], e.v[1]) };
                v += origin.dot(b.vertices[p as usize].cross(b.vertices[q as usize]));
            }
        }
    }
    v / 6.0
}

/// Every edge used once each way, loops closed.
fn check_closed(b: &Body) {
    let mut uses = vec![[0, 0]; b.edges.len()];
    for f in &b.faces {
        for l in &f.loops {
            for (k, u) in l.iter().enumerate() {
                uses[u.edge as usize][u.reversed as usize] += 1;
                let end = |u: &Use| {
                    let e = b.edges[u.edge as usize];
                    if u.reversed { e.v[0] } else { e.v[1] }
                };
                let start = |u: &Use| {
                    let e = b.edges[u.edge as usize];
                    if u.reversed { e.v[1] } else { e.v[0] }
                };
                assert_eq!(end(u), start(&l[(k + 1) % l.len()]), "loop not closed");
            }
        }
    }
    assert!(uses.iter().all(|u| *u == [1, 1]), "edges not used once each way: {uses:?}");
}

fn counts(o: &Output) -> (usize, usize, usize, usize) {
    (o.body.solids.len(), o.body.faces.len(), o.body.edges.len(), o.body.vertices.len())
}

#[test]
fn a_prism_is_closed_and_has_its_volume() {
    let b = cuboid((0.0, 0.0, 0.0), (2.0, 3.0, 4.0));
    check_closed(&b);
    assert!((volume(&b) - 24.0).abs() < 1e-12);
}

#[test]
fn overlapping_boxes() {
    let a = cuboid((0.0, 0.0, 0.0), (2.0, 2.0, 2.0));
    let b = cuboid((1.0, 1.0, 1.0), (3.0, 3.0, 3.0));
    let fuse = boolean(Op::Fuse, &[&a, &b], TOL).unwrap();
    check_closed(&fuse.body);
    assert!((volume(&fuse.body) - 15.0).abs() < 1e-9);
    assert_eq!(counts(&fuse), (1, 12, 30, 20));
    let cut = boolean(Op::Cut, &[&a, &b], TOL).unwrap();
    check_closed(&cut.body);
    assert!((volume(&cut.body) - 7.0).abs() < 1e-9);
    assert_eq!(counts(&cut), (1, 9, 21, 14));
    let common = boolean(Op::Common, &[&a, &b], TOL).unwrap();
    check_closed(&common.body);
    assert!((volume(&common.body) - 1.0).abs() < 1e-9);
    assert_eq!(counts(&common), (1, 6, 12, 8));
}

#[test]
fn a_boss_on_a_face_and_a_pocket_in_it() {
    let base = cuboid((0.0, 0.0, 0.0), (4.0, 4.0, 1.0));
    let boss = cuboid((1.0, 1.0, 1.0), (2.0, 2.0, 2.0));
    let fuse = boolean(Op::Fuse, &[&base, &boss], TOL).unwrap();
    check_closed(&fuse.body);
    assert!((volume(&fuse.body) - 17.0).abs() < 1e-9);
    // The base's top gets a hole where the boss stands; the boss's bottom goes.
    assert_eq!(counts(&fuse), (1, 11, 24, 16));
    let pocket = cuboid((1.0, 1.0, 0.5), (2.0, 2.0, 1.5));
    let cut = boolean(Op::Cut, &[&base, &pocket], TOL).unwrap();
    check_closed(&cut.body);
    assert!((volume(&cut.body) - 15.5).abs() < 1e-9);
    assert_eq!(counts(&cut), (1, 11, 24, 16));
}

#[test]
fn a_hole_through_and_a_step() {
    let plate = cuboid((0.0, 0.0, 0.0), (4.0, 4.0, 1.0));
    let tool = prism(&[(1.0, 1.0), (2.0, 1.0), (1.5, 2.0)], -1.0, 2.0);
    let cut = boolean(Op::Cut, &[&plate, &tool], TOL).unwrap();
    check_closed(&cut.body);
    assert!((volume(&cut.body) - (16.0 - 0.5)).abs() < 1e-9);
    assert_eq!(counts(&cut), (1, 9, 21, 14));
    // A step off one edge: flush with three faces.
    let step = cuboid((3.0, 0.0, 0.5), (4.0, 4.0, 1.0));
    let cut = boolean(Op::Cut, &[&plate, &step], TOL).unwrap();
    check_closed(&cut.body);
    assert!((volume(&cut.body) - 14.0).abs() < 1e-9);
    assert_eq!(counts(&cut).1, 8);
}

#[test]
fn boxes_side_by_side_fuse_into_one() {
    let a = cuboid((0.0, 0.0, 0.0), (1.0, 1.0, 1.0));
    let b = cuboid((1.0, 0.0, 0.0), (2.0, 1.0, 1.0));
    let fuse = boolean(Op::Fuse, &[&a, &b], TOL).unwrap();
    check_closed(&fuse.body);
    assert!((volume(&fuse.body) - 2.0).abs() < 1e-9);
    // No unify: the coplanar faces stay apart.
    assert_eq!(counts(&fuse), (1, 10, 20, 12));
}

#[test]
fn apart_tools_cut_two_holes() {
    let plate = cuboid((0.0, 0.0, 0.0), (6.0, 2.0, 1.0));
    let h1 = cuboid((1.0, 0.5, -1.0), (2.0, 1.5, 2.0));
    let h2 = cuboid((4.0, 0.5, -1.0), (5.0, 1.5, 2.0));
    let cut = boolean(Op::Cut, &[&plate, &h1, &h2], TOL).unwrap();
    check_closed(&cut.body);
    assert!((volume(&cut.body) - 10.0).abs() < 1e-9);
    assert_eq!(counts(&cut).1, 14);
}

#[test]
fn near_coincidences_by_occts_rule() {
    // Within the tolerance: on it (one solid); past it, even by a little: apart (two), as OCCT's (no grey band).
    let a = cuboid((0.0, 0.0, 0.0), (1.0, 1.0, 1.0));
    let b = cuboid((0.5, 0.5, 1.0 + 0.5 * TOL), (1.5, 1.5, 2.0));
    assert_eq!(boolean(Op::Fuse, &[&a, &b], TOL).unwrap().body.solids.len(), 1);
    let b = cuboid((0.5, 0.5, 1.0 + 1.5 * TOL), (1.5, 1.5, 2.0));
    assert_eq!(boolean(Op::Fuse, &[&a, &b], TOL).unwrap().body.solids.len(), 2);
    let b = cuboid((0.5, 0.5, 1.0 + 1e-6), (1.5, 1.5, 2.0));
    assert_eq!(boolean(Op::Fuse, &[&a, &b], TOL).unwrap().body.solids.len(), 2);
}

#[test]
fn the_result_is_the_same_every_time() {
    let a = cuboid((0.0, 0.0, 0.0), (2.0, 2.0, 2.0));
    let b = prism(&[(1.0, -1.0), (3.0, 1.0), (1.0, 3.0), (-1.0, 1.0)], 0.5, 1.5);
    let r1 = boolean(Op::Cut, &[&a, &b], TOL).unwrap();
    let r2 = boolean(Op::Cut, &[&a, &b], TOL).unwrap();
    check_closed(&r1.body);
    assert_eq!(r1.body, r2.body);
    assert_eq!(r1.history, r2.history);
}

/// A cylinder along z: centre (cx, cy), radius r, from z0 to z1, its seam at +x.
fn cylinder(cx: f64, cy: f64, r: f64, z0: f64, z1: f64) -> Body {
    let c0 = DVec3::new(cx, cy, z0);
    let c1 = DVec3::new(cx, cy, z1);
    let circ = |c: DVec3| Curve::Circle { center: c, normal: DVec3::Z, xdir: DVec3::X, radius: r };
    let edges = vec![Edge { v: [0, 0], curve: circ(c0) }, Edge { v: [1, 1], curve: circ(c1) }, Edge { v: [0, 1], curve: Curve::Line }];
    let u = |e: u32, reversed: bool| Use { edge: e, reversed };
    let faces = vec![
        Face { surface: Surface::Plane { origin: c0, normal: DVec3::Z }, reversed: true, loops: vec![vec![u(0, true)]] },
        Face { surface: Surface::Plane { origin: c1, normal: DVec3::Z }, reversed: false, loops: vec![vec![u(1, false)]] },
        Face {
            surface: Surface::Cylinder { origin: c0, axis: DVec3::Z, xdir: DVec3::X, radius: r },
            reversed: false,
            loops: vec![vec![u(0, false), u(2, false), u(1, true), u(2, true)]],
        },
    ];
    Body { vertices: vec![c0 + DVec3::X * r, c1 + DVec3::X * r], edges, faces, solids: vec![Solid { shells: vec![vec![0, 1, 2]] }], ..Default::default() }
}

/// Every edge used once each way (a seam both ways by one face).
fn check_used_both_ways(b: &Body) {
    let mut uses = vec![[0, 0]; b.edges.len()];
    for f in &b.faces {
        for l in &f.loops {
            for u in l {
                uses[u.edge as usize][u.reversed as usize] += 1;
            }
        }
    }
    assert!(uses.iter().all(|u| *u == [1, 1]), "edges not used once each way: {uses:?}");
}

#[test]
fn a_void_and_a_cut_through_it() {
    let block = cuboid((0.0, 0.0, 0.0), (4.0, 4.0, 4.0));
    let hollow = boolean(Op::Cut, &[&block, &cuboid((1.0, 1.0, 1.0), (3.0, 3.0, 3.0))], TOL).unwrap();
    // One solid: the block's shell and the void's, inside out.
    assert_eq!(hollow.body.solids.len(), 1);
    assert_eq!(hollow.body.solids[0].shells.len(), 2);
    check_closed(&hollow.body);
    assert!((volume(&hollow.body) - 56.0).abs() < 1e-12);
    // A hole from the top into the void: one shell again.
    let open = boolean(Op::Cut, &[&hollow.body, &cuboid((1.5, 1.5, 2.0), (2.5, 2.5, 5.0))], TOL).unwrap();
    assert_eq!(open.body.solids[0].shells.len(), 1);
    check_closed(&open.body);
    assert!((volume(&open.body) - 55.0).abs() < 1e-12);
}

#[test]
fn a_slot_cut_by_two_boxes_side_by_side() {
    // The tools' faces where they meet face each other inside the tools: in neither's piece of the result.
    let plate = cuboid((0.0, 0.0, 0.0), (4.0, 4.0, 1.0));
    let (a, b) = (cuboid((1.0, -1.0, 0.5), (2.0, 5.0, 2.0)), cuboid((2.0, -1.0, 0.5), (3.0, 5.0, 2.0)));
    let cut = boolean(Op::Cut, &[&plate, &a, &b], TOL).unwrap();
    check_closed(&cut.body);
    // Bottom, four sides, the top either side of the slot, its walls and its floor (a piece of each tool's).
    assert_eq!(cut.body.faces.len(), 11);
    assert!((volume(&cut.body) - (16.0 - 4.0)).abs() < 1e-12);
}

#[test]
fn a_hole_through_a_plate_and_a_blind_one() {
    let plate = cuboid((0.0, 0.0, 0.0), (4.0, 4.0, 1.0));
    let tool = cylinder(2.0, 2.0, 0.5, -1.0, 2.0);
    let cut = boolean(Op::Cut, &[&plate, &tool], TOL).unwrap();
    check_used_both_ways(&cut.body);
    // The plate's six faces (top and bottom with a hole) and the hole's wall; its circles and seam.
    assert_eq!(counts(&cut), (1, 7, 15, 10));
    let blind = cylinder(2.0, 2.0, 0.5, 0.5, 1.0);
    let cut = boolean(Op::Cut, &[&plate, &blind], TOL).unwrap();
    check_used_both_ways(&cut.body);
    assert_eq!(counts(&cut), (1, 8, 15, 10));
}

#[test]
fn a_round_boss_on_a_plate() {
    let plate = cuboid((0.0, 0.0, 0.0), (4.0, 4.0, 1.0));
    let boss = cylinder(2.0, 2.0, 0.5, 1.0, 2.0);
    let fuse = boolean(Op::Fuse, &[&plate, &boss], TOL).unwrap();
    check_used_both_ways(&fuse.body);
    assert_eq!(counts(&fuse), (1, 8, 15, 10));
    // Through the plate's side: the cylinder's wall meets the plate's side in lines.
    let side = cylinder(4.0, 2.0, 0.5, -1.0, 2.0);
    let cut = boolean(Op::Cut, &[&plate, &side], TOL).unwrap();
    check_used_both_ways(&cut.body);
    assert_eq!(cut.body.faces.len(), 8);
}

#[test]
fn a_cylinder_halved_along_its_seam() {
    let cyl = cylinder(0.0, 0.0, 1.0, 0.0, 2.0);
    let half = boolean(Op::Cut, &[&cyl, &cuboid((-2.0, -2.0, -1.0), (2.0, 0.0, 3.0))], TOL).unwrap();
    check_used_both_ways(&half.body);
    // Two half disks, the half wall and the flat side; the seam is the flat side's edge at +x.
    assert_eq!(counts(&half), (1, 4, 6, 4));
    // A round boss on the half: its circle starts in the half wall's gap.
    let boss = boolean(Op::Fuse, &[&half.body, &cylinder(0.0, 0.0, 1.0, 1.0, 3.0)], TOL).unwrap();
    check_closed(&boss.body);
}

/// A drill: a cylinder along z from z0 to z1 with a cone's tip below z0 (half-angle 59°, as a 118° drill point).
fn drill(cx: f64, cy: f64, r: f64, z0: f64, z1: f64) -> Body {
    let ang = 59f64.to_radians();
    let (c0, c1) = (DVec3::new(cx, cy, z0), DVec3::new(cx, cy, z1));
    let apex = DVec3::new(cx, cy, z0 - r / ang.tan());
    let circ = |c: DVec3| Curve::Circle { center: c, normal: DVec3::Z, xdir: DVec3::X, radius: r };
    let edges = vec![
        Edge { v: [0, 0], curve: circ(c0) },
        Edge { v: [1, 1], curve: circ(c1) },
        Edge { v: [0, 1], curve: Curve::Line },
        Edge { v: [2, 0], curve: Curve::Line },
        Edge { v: [2, 2], curve: Curve::Degenerate },
    ];
    let u = |e: u32, reversed: bool| Use { edge: e, reversed };
    let faces = vec![
        Face { surface: Surface::Plane { origin: c1, normal: DVec3::Z }, reversed: false, loops: vec![vec![u(1, false)]] },
        Face {
            surface: Surface::Cylinder { origin: c0, axis: DVec3::Z, xdir: DVec3::X, radius: r },
            reversed: false,
            loops: vec![vec![u(0, false), u(2, false), u(1, true), u(2, true)]],
        },
        Face {
            surface: Surface::Cone { origin: c0, axis: DVec3::Z, xdir: DVec3::X, radius: r, angle: ang },
            reversed: false,
            loops: vec![vec![u(4, false), u(3, false), u(0, true), u(3, true)]],
        },
    ];
    Body { vertices: vec![c0 + DVec3::X * r, c1 + DVec3::X * r, apex], edges, faces, solids: vec![Solid { shells: vec![vec![0, 1, 2]] }], ..Default::default() }
}

#[test]
fn a_drilled_hole() {
    let plate = cuboid((0.0, 0.0, 0.0), (4.0, 4.0, 1.0));
    // Blind: the tip inside the plate.
    let tool = drill(2.0, 2.0, 0.5, 0.5, 2.0);
    let cut = boolean(Op::Cut, &[&plate, &tool], TOL).unwrap();
    check_used_both_ways_but_apex(&cut.body);
    assert_eq!(counts(&cut), (1, 8, 17, 11));
    // Through, the tip below the plate.
    let tool = drill(2.0, 2.0, 0.5, -0.5, 2.0);
    let cut = boolean(Op::Cut, &[&plate, &tool], TOL).unwrap();
    check_used_both_ways_but_apex(&cut.body);
    assert_eq!(counts(&cut), (1, 7, 15, 10));
    // A cone cut by the plate's top: a section circle on the cone.
    let tool = drill(2.0, 2.0, 0.5, 1.2, 2.0);
    let cut = boolean(Op::Cut, &[&plate, &tool], TOL).unwrap();
    check_used_both_ways_but_apex(&cut.body);
    assert_eq!(cut.body.faces.len(), 7);
}

/// Every edge used once each way, a cone's apex (one face, twice) aside.
fn check_used_both_ways_but_apex(b: &Body) {
    let mut uses = vec![[0, 0]; b.edges.len()];
    for f in &b.faces {
        for l in &f.loops {
            for u in l {
                uses[u.edge as usize][u.reversed as usize] += 1;
            }
        }
    }
    for (e, u) in uses.iter().enumerate() {
        if b.edges[e].curve != Curve::Degenerate {
            assert_eq!(*u, [1, 1], "edge {e}");
        }
    }
}

#[test]
fn an_arc_leaving_along_a_side_splits_the_face() {
    use crate::curve2::C2;
    use glam::DVec2;
    // A 0.02 × 0.04 rectangle and an arc from its corner to its side, tangent to the side there (a cylinder
    // touching a box's edge; the face came out with no pieces).
    let s6 = 0.024_494_897_427_831_803;
    let pts = [DVec2::ZERO, DVec2::new(-0.02, 0.0), DVec2::new(0.0, -0.04), DVec2::new(-0.02, -0.04), DVec2::new(0.0, -s6)];
    let seg = |a: usize, b: usize| ([a as u32, b as u32], C2::Seg { a: pts[a], b: pts[b] });
    let a0 = 1.369_438_406_004_566_6;
    let arc = C2::Arc { c: DVec2::new(-0.024_999_999_999_999_98, -0.024_494_897_427_831_768), r: 0.024_999_999_999_999_98, a0, sweep: -1.369_438_406_004_567_5 };
    let segs = [seg(0, 1), seg(2, 3), seg(0, 4), seg(4, 2), seg(1, 3), ([1, 4], arc)];
    assert_eq!(crate::arrange::regions(&pts, &segs).unwrap().len(), 2);
}

#[test]
fn parallel_curves_leaving_one_vertex_go_by_their_side() {
    use crate::curve2::C2;
    use glam::DVec2;
    // A unit square and a line up from its corner vertex that starts 0.1 mm right of the vertex's place (two
    // rulings ending at one merged vertex of OCCT's): the same direction as the square's side, told apart by side.
    let pts = [DVec2::ZERO, DVec2::X, DVec2::ONE, DVec2::Y, DVec2::new(1e-4, 1.0)];
    let seg = |a: usize, b: usize| ([a as u32, b as u32], C2::Seg { a: pts[a], b: pts[b] });
    let segs = [seg(0, 1), seg(1, 2), seg(2, 4), seg(4, 3), seg(3, 0), ([0, 4], C2::Seg { a: DVec2::new(1e-4, 0.0), b: pts[4] })];
    let r = crate::arrange::regions(&pts, &segs).expect("the regions");
    assert_eq!(r.len(), 2);
}

#[test]
fn a_tiny_arc_at_a_vertex_merges_no_directions() {
    use crate::curve2::C2;
    use glam::DVec2;
    // A unit square split across from the middle of its left side by a 0.1 um quarter arc and a line: the arc's
    // curvature (1e7) allowed 10 rad of merged directions, the side's two halves (up and down) one ("two edges
    // leave a vertex in one direction"; a knurl section's curve in a flank's parameters).
    let r = 1e-7;
    let pts = [DVec2::ZERO, DVec2::X, DVec2::ONE, DVec2::Y, DVec2::new(0.0, 0.5), DVec2::new(1.0, 0.5), DVec2::new(r, 0.5 + r)];
    let seg = |a: usize, b: usize| ([a as u32, b as u32], C2::Seg { a: pts[a], b: pts[b] });
    let arc = ([4, 6], C2::Arc { c: DVec2::new(0.0, 0.5 + r), r, a0: -std::f64::consts::FRAC_PI_2, sweep: std::f64::consts::FRAC_PI_2 });
    let segs = [seg(0, 1), seg(1, 5), seg(5, 2), seg(2, 3), seg(3, 4), seg(4, 0), arc, seg(6, 5)];
    let regions = crate::arrange::regions(&pts, &segs).expect("the regions");
    assert_eq!(regions.len(), 2);
}

#[test]
fn an_arc_and_a_side_leaving_a_vertex_either_side_of_minus_pi_are_one_direction() {
    use crate::curve2::C2;
    use glam::DVec2;
    use std::f64::consts::FRAC_PI_2;
    // A rectangle's corner cut off by a quarter arc tangent to its bottom side, leaving the vertex there at 1e-8 - π
    // and the side going back at π (a block's end face under a cylinder tangent to its walls, 553beda0): one direction,
    // the arc turning in; the arc was taken for one leaving the other way round, and a piece was lost.
    let pts = [DVec2::ZERO, DVec2::new(2.0, 0.0), DVec2::new(10.0, 0.0), DVec2::new(10.0, 4.0), DVec2::new(0.0, 4.0), DVec2::new(0.0, 2.0)];
    let seg = |a: usize, b: usize| ([a as u32, b as u32], C2::Seg { a: pts[a], b: pts[b] });
    let arc = ([1, 5], C2::Arc { c: DVec2::new(2.0, 2.0), r: 2.0, a0: 1e-8 - FRAC_PI_2, sweep: -FRAC_PI_2 - 1e-8 });
    let segs = [seg(0, 1), seg(1, 2), seg(2, 3), seg(3, 4), seg(4, 5), seg(5, 0), arc];
    let regions = crate::arrange::regions(&pts, &segs).expect("the regions");
    assert_eq!(regions.len(), 2);
}

#[test]
fn curves_inside_a_face_touching_nothing_else_enclose_no_region() {
    use crate::curve2::C2;
    use glam::DVec2;
    // A unit square with two lines meeting inside it, touching nothing else (a tool's tangent lines on a face): their
    // cycle runs both ways along each, its area terms rounding to 1.4e-17, which was taken as a region with no point
    // inside (genesis-trunk-hanger's cuts declined). One region, the two lines inside it.
    let pts = [DVec2::ZERO, DVec2::X, DVec2::ONE, DVec2::Y, DVec2::new(0.308, 0.7448571428571428), DVec2::new(0.356, 0.341), DVec2::new(0.8303333333333334, 0.482)];
    let seg = |a: usize, b: usize| ([a as u32, b as u32], C2::Seg { a: pts[a], b: pts[b] });
    let segs = [seg(0, 1), seg(1, 2), seg(2, 3), seg(3, 0), seg(4, 5), seg(5, 6)];
    let regions = crate::arrange::regions(&pts, &segs).expect("the regions");
    assert_eq!(regions.len(), 1);
    let mut inner = regions[0].inner.clone();
    inner.sort_unstable();
    assert_eq!(inner, [4, 5]);
}

fn segment(a: DVec3, b: DVec3) -> Body {
    Body { vertices: vec![a, b], edges: vec![Edge { v: [0, 1], curve: Curve::Line }], ..Default::default() }
}

#[test]
fn a_line_through_a_box() {
    let bx = cuboid((0.0, 0.0, 0.0), (4.0, 4.0, 4.0));
    // In through the bottom, out through the top: one piece, its ends made by the line and each face.
    let r = boolean(Op::Common, &[&segment(DVec3::new(1.0, 2.0, -1.0), DVec3::new(1.0, 2.0, 5.0)), &bx], TOL).unwrap();
    assert_eq!((r.body.edges.len(), r.body.vertices.len(), r.body.faces.len()), (1, 2, 0));
    let generated = r.history.iter().filter(|h| h.relation == Relation::Generated).count();
    assert_eq!(generated, 4);
    assert!(r.history.iter().any(|h| h.kind == Kind::Edge && h.arg == 0 && h.relation == Relation::Modified));
    // Corner to corner through two vertices: they're modified, nothing generated.
    let r = boolean(Op::Common, &[&segment(DVec3::splat(-1.0), DVec3::splat(5.0)), &bx], TOL).unwrap();
    assert_eq!(r.body.edges.len(), 1);
    assert_eq!(r.history.iter().filter(|h| h.kind == Kind::Vertex && h.arg == 1 && h.relation == Relation::Modified).count(), 2);
    assert!(r.history.iter().all(|h| h.relation != Relation::Generated));
    // Along a face: its piece on the face, its ends made by the face's edges it crosses.
    let r = boolean(Op::Common, &[&segment(DVec3::new(1.0, 0.0, -1.0), DVec3::new(1.0, 0.0, 5.0)), &bx], TOL).unwrap();
    assert_eq!(r.body.edges.len(), 1);
    assert_eq!(r.history.iter().filter(|h| h.kind == Kind::Edge && h.arg == 1 && h.relation == Relation::Generated).count(), 2);
    // Along an edge: the edge's piece is the line's too.
    let r = boolean(Op::Common, &[&segment(DVec3::new(0.0, 0.0, -1.0), DVec3::new(0.0, 0.0, 5.0)), &bx], TOL).unwrap();
    assert_eq!(r.body.edges.len(), 1);
    assert_eq!(r.history.iter().filter(|h| h.kind == Kind::Edge && h.relation == Relation::Modified).count(), 2);
    // Beside it, missing it: declined.
    assert!(boolean(Op::Common, &[&segment(DVec3::new(6.0, 0.0, -1.0), DVec3::new(6.0, 0.0, 5.0)), &bx], TOL).is_err_and(|d| d == Decline("a line apart from the solid")));
}


#[test]
fn faces_on_crossing_planes_have_nothing_in_common() {
    // Two squares, one across the other: faces have in common only where they overlap.
    let sq = |z: bool| {
        let p = |a: f64, b: f64| if z { DVec3::new(a, b, 0.5) } else { DVec3::new(a, 0.5, b) };
        let vertices = vec![p(0.0, 0.0), p(1.0, 0.0), p(1.0, 1.0), p(0.0, 1.0)];
        let edges = (0..4).map(|k| Edge { v: [k, (k + 1) % 4], curve: Curve::Line }).collect();
        let normal = if z { DVec3::Z } else { -DVec3::Y };
        let loops = vec![(0..4).map(|k| Use { edge: k, reversed: false }).collect()];
        Body { vertices, edges, faces: vec![Face { surface: Surface::Plane { origin: p(0.0, 0.0), normal }, reversed: false, loops }], ..Default::default() }
    };
    let r = boolean(Op::Common, &[&sq(true), &sq(false)], TOL).unwrap();
    assert!(r.body.faces.is_empty() && r.body.edges.is_empty());
    assert_eq!(r.history.iter().filter(|h| h.relation == Relation::Deleted).count(), 18);
    // The same square twice: their common the object's face (the tool's Modified to it), as OCCT's.
    let r = boolean(Op::Common, &[&sq(true), &sq(true)], TOL).unwrap();
    assert_eq!(r.body.faces.len(), 1);
    assert!(r.history.iter().any(|h| h.kind == Kind::Face && h.arg == 1 && h.relation == Relation::Modified && h.out == 0));
}

/// `b` turned by `angle` about the x axis.
fn turned_about_x(b: &Body, angle: f64) -> Body {
    let q = glam::DQuat::from_rotation_x(angle);
    let mut out = b.clone();
    for p in &mut out.vertices {
        *p = q * *p;
    }
    for e in &mut out.edges {
        if let Curve::Circle { center, normal, xdir, .. } = &mut e.curve {
            (*center, *normal, *xdir) = (q * *center, q * *normal, q * *xdir);
        }
    }
    for f in &mut out.faces {
        match &mut f.surface {
            Surface::Plane { origin, normal } => (*origin, *normal) = (q * *origin, q * *normal),
            Surface::Cylinder { origin, axis, xdir, .. } | Surface::Cone { origin, axis, xdir, .. } => {
                (*origin, *axis, *xdir) = (q * *origin, q * *axis, q * *xdir)
            }
            Surface::Nurbs { .. } | Surface::Torus { .. } | Surface::Sphere { .. } | Surface::Extrusion { .. } | Surface::Revolution { .. } => {}
        }
    }
    out
}

#[test]
fn a_hole_through_a_tilted_plate() {
    // A plane at an angle to a cylinder: ellipses (OCCT's: radii r / cos and r, normal the plane's).
    let a = 30f64.to_radians();
    let plate = turned_about_x(&cuboid((-2.0, -2.0, -0.5), (2.0, 2.0, 0.5)), a);
    let hole = cylinder(0.0, 0.0, 0.5, -3.0, 3.0);
    let cut = boolean(Op::Cut, &[&plate, &hole], TOL).unwrap();
    check_used_both_ways(&cut.body);
    assert_eq!(counts(&cut), (1, 7, 15, 10));
    let ellipses: Vec<(f64, f64)> = cut.body.edges.iter().filter_map(|e| if let Curve::Ellipse { major, minor, .. } = e.curve { Some((major, minor)) } else { None }).collect();
    assert_eq!(ellipses.len(), 2);
    for (major, minor) in ellipses {
        assert!((major - 0.5 / a.cos()).abs() < 1e-12 && (minor - 0.5).abs() < 1e-12, "{major} {minor}");
    }
    // Nearly along the axis (80°): its long ellipses as well (the plate's big faces, and its narrow ones 10° off
    // across the axis, crossed now too).
    let b = 80f64.to_radians();
    let steep = turned_about_x(&cuboid((-2.0, -2.0, -0.5), (2.0, 2.0, 0.5)), b);
    let cut = boolean(Op::Cut, &[&steep, &hole], TOL).unwrap();
    check_used_both_ways(&cut.body);
    let ellipses: Vec<(f64, f64)> = cut.body.edges.iter().filter_map(|e| if let Curve::Ellipse { major, minor, .. } = e.curve { Some((major, minor)) } else { None }).collect();
    assert!(!ellipses.is_empty());
    for (major, minor) in ellipses {
        let on = |c: f64| (major - 0.5 / c).abs() < 1e-12;
        assert!((on(b.cos()) || on(b.sin())) && (minor - 0.5).abs() < 1e-12, "{major} {minor}");
    }
}

#[test]
fn a_boss_on_a_plate_a_hair_off_its_foot() {
    // (The foot's circle lies on the plate within the tolerances, not in its plane: a whole turn there, not the point its ends meet in.)
    let boss = cylinder(0.0, 0.0, 0.5, 0.0, 1.0);
    let plate = cuboid((-2.0, -2.0, -1.0), (2.0, 2.0, 0.0));
    let square = boolean(Op::Fuse, &[&plate, &boss], TOL).unwrap();
    check_used_both_ways(&square.body);
    for a in [1.2e-7, -1.2e-7, 4e-9] {
        let fused = boolean(Op::Fuse, &[&turned_about_x(&plate, a), &boss], TOL).unwrap();
        check_used_both_ways(&fused.body);
        assert_eq!(counts(&fused), counts(&square), "{a}");
    }
}

/// A cone between radius `r0` at height `z0` and `r1` at `z1` about the vertical through (cx, cy), capped.
fn frustum(cx: f64, cy: f64, r0: f64, r1: f64, z0: f64, z1: f64) -> Body {
    let (c0, c1) = (DVec3::new(cx, cy, z0), DVec3::new(cx, cy, z1));
    let circ = |c: DVec3, r: f64| Curve::Circle { center: c, normal: DVec3::Z, xdir: DVec3::X, radius: r };
    let edges = vec![Edge { v: [0, 0], curve: circ(c0, r0) }, Edge { v: [1, 1], curve: circ(c1, r1) }, Edge { v: [0, 1], curve: Curve::Line }];
    let u = |e: u32, reversed: bool| Use { edge: e, reversed };
    let angle = ((r1 - r0) / (z1 - z0)).atan();
    let faces = vec![
        Face { surface: Surface::Plane { origin: c0, normal: -DVec3::Z }, reversed: false, loops: vec![vec![u(0, true)]] },
        Face { surface: Surface::Plane { origin: c1, normal: DVec3::Z }, reversed: false, loops: vec![vec![u(1, false)]] },
        Face {
            surface: Surface::Cone { origin: c0, axis: DVec3::Z, xdir: DVec3::X, radius: r0, angle },
            reversed: false,
            loops: vec![vec![u(0, false), u(2, false), u(1, true), u(2, true)]],
        },
    ];
    Body { vertices: vec![c0 + DVec3::X * r0, c1 + DVec3::X * r1], edges, faces, solids: vec![Solid { shells: vec![vec![0, 1, 2]] }], ..Default::default() }
}

#[test]
fn a_cone_cut_a_hair_off_its_axis() {
    // (Two tolerances off it, far from its apex: the hyperbola's two arcs.)
    let cone = frustum(2.0, 2.0, 0.5, 1.0, 0.0, 1.0);
    for x in [2.0 + 2e-7, 2.0 - 3e-7] {
        let half = boolean(Op::Common, &[&cone, &cuboid((0.0, 0.0, -1.0), (x, 4.0, 2.0))], TOL).unwrap();
        check_used_both_ways(&half.body);
        assert_eq!(counts(&half), (1, 4, 6, 4), "{x}");
    }
}

#[test]
fn a_cone_halved_through_its_axis() {
    // A plane through the axis: the cone's two rulings there.
    let cone = frustum(2.0, 2.0, 0.5, 1.0, 0.0, 1.0);
    let half = boolean(Op::Common, &[&cone, &cuboid((0.0, 0.0, -1.0), (2.0, 4.0, 2.0))], TOL).unwrap();
    check_used_both_ways(&half.body);
    assert_eq!(counts(&half), (1, 4, 6, 4));
    let rulings = half.body.edges.iter().filter(|e| e.curve == Curve::Line && (half.body.vertices[e.v[0] as usize].z - half.body.vertices[e.v[1] as usize].z).abs() > 0.5).count();
    assert_eq!(rulings, 2);
    // Along the axis but off it: a hyperbola (OCCT's: centred level with the apex, radii |dd| / tan and |dd|).
    let cut = boolean(Op::Common, &[&cone, &cuboid((0.0, 0.0, -1.0), (2.2, 4.0, 2.0))], TOL).unwrap();
    check_used_both_ways(&cut.body);
    assert_eq!(counts(&cut), (1, 4, 6, 4));
    let hyps: Vec<(DVec3, f64, f64)> = cut.body.edges.iter().filter_map(|e| if let Curve::Hyperbola { center, major, minor, .. } = e.curve { Some((center, major, minor)) } else { None }).collect();
    // (Two arcs of its branch: its vertex is below the cone.)
    assert_eq!(hyps.len(), 2);
    for (c, major, minor) in hyps {
        assert!((c - DVec3::new(2.2, 2.0, -1.0)).length() < 1e-12 && (major - 0.4).abs() < 1e-12 && (minor - 0.2).abs() < 1e-12, "{c} {major} {minor}");
    }
    // Clear of the cone: nothing to cut.
    let clear = boolean(Op::Cut, &[&cone, &cuboid((3.2, 0.0, -1.0), (4.0, 4.0, 2.0))], TOL).unwrap();
    assert_eq!(counts(&clear), (1, 3, 3, 2));
}

#[test]
fn cross_drilled_holes_of_one_radius() {
    // Cylinders of one radius whose axes meet: two ellipses in the planes between them (OCCT's).
    let block = cuboid((-2.0, -2.0, -2.0), (2.0, 2.0, 2.0));
    let down = cylinder(0.0, 0.0, 0.5, -3.0, 3.0);
    let across = turned_about_x(&cylinder(0.0, 0.0, 0.5, -3.0, 3.0), 90f64.to_radians());
    let cut = boolean(Op::Cut, &[&block, &down, &across], TOL).unwrap();
    check_used_both_ways(&cut.body);
    let ellipses: Vec<(f64, f64)> = cut.body.edges.iter().filter_map(|e| if let Curve::Ellipse { major, minor, .. } = e.curve { Some((major, minor)) } else { None }).collect();
    // (Each also cut where OCCT's curve starts.)
    assert_eq!(counts(&cut), (1, 10, 26, 16));
    assert_eq!(ellipses.len(), 6);
    for (major, minor) in ellipses {
        assert!((major - 0.5 * 2f64.sqrt()).abs() < 1e-12 && (minor - 0.5).abs() < 1e-12, "{major} {minor}");
    }
    // Of other radii: declined.
    let thinner = turned_about_x(&cylinder(0.0, 0.0, 0.4, -3.0, 3.0), 90f64.to_radians());
    assert!(boolean(Op::Cut, &[&block, &down, &thinner], TOL).is_err());
}

/// A Boolean under a set cancel flag declines "cancelled" (the kernel stops there instead of handing it to OCCT).
#[test]
fn a_cancelled_boolean_declines() {
    let flag = std::sync::atomic::AtomicBool::new(true);
    crate::set_thread_cancel(&flag as *const _ as usize);
    let (a, b) = (cuboid((0.0, 0.0, 0.0), (2.0, 2.0, 2.0)), cuboid((1.0, 1.0, 1.0), (3.0, 3.0, 3.0)));
    let r = crate::boolean(crate::Op::Fuse, &[&a, &b], 1e-7);
    crate::set_thread_cancel(0);
    assert!(matches!(r, Err(crate::Decline("cancelled"))), "{:?}", r.map(|_| ()));
    assert!(crate::boolean(crate::Op::Fuse, &[&a, &b], 1e-7).is_ok());
}

/// The gap between arcs that meet, one's end rounded a little past the next one's start: the gap elsewhere, not a whole
/// turn there (c2-config-parts-pulleys' rim with a groove at the top: "an arc across a cylinder's seam").
#[test]
fn arcs_meeting_end_to_start_leave_no_gap_between_them() {
    let (mid, width) = crate::boolean::gap(&[(-1.5707963267948983, 3.033520317723272), (-4.6043166445181685, 3.033520317723274)]).unwrap();
    assert!((mid - std::f64::consts::FRAC_PI_2).abs() < 1e-9 && (width - 0.21614467173304).abs() < 1e-9, "{mid} {width}");
    let (mid, width) = crate::boolean::gap(&[(0.0, 1.0), (1.0, 1.0)]).unwrap();
    assert!((mid - (2.0 + 0.5 * (std::f64::consts::TAU - 2.0))).abs() < 1e-12 && (width - (std::f64::consts::TAU - 2.0)).abs() < 1e-12, "{mid} {width}");
}

/// Straight edges between the same two vertices are split at the same ones, either way round; one that only shares an
/// end, or passes two of them with another between, keeps its own.
#[test]
fn edges_along_one_line_are_split_alike() {
    let mut c = [vec![1, 5, 4], vec![1, 7, 5], vec![5, 1], vec![1, 9], vec![1, 8, 5]];
    let mut grown = crate::boolean::along_one_line(&mut c.iter_mut().collect::<Vec<_>>());
    grown.sort_unstable();
    grown.dedup();
    assert_eq!(c, [vec![1, 7, 5, 4], vec![1, 7, 5], vec![5, 7, 1], vec![1, 9], vec![1, 8, 5]]);
    assert_eq!(grown, [0, 2]);
}

/// A cut across an edge inside a face (an input's INTERNAL one): only the part of it on what stays is kept.
#[test]
fn an_edge_inside_a_face_is_cut_with_it() {
    let mut a = cuboid((0.0, 0.0, 0.0), (10.0, 10.0, 10.0));
    let n = a.vertices.len() as u32;
    a.vertices.extend([DVec3::new(2.0, 4.0, 10.0), DVec3::new(8.0, 6.0, 10.0)]);
    a.face_inner_edges.push([1, a.edges.len() as u32]);
    a.edges.push(Edge { v: [n, n + 1], curve: Curve::Line });
    let cut = boolean(Op::Cut, &[&a, &cuboid((5.0, -1.0, -1.0), (11.0, 11.0, 11.0))], TOL).unwrap();
    assert!((volume(&cut.body) - 500.0).abs() < 1e-9);
    let inner: Vec<Use> = cut.face_internal.iter().flatten().copied().collect();
    assert_eq!(inner.len(), 1);
    let mut ends = cut.body.edges[inner[0].edge as usize].v.map(|w| cut.body.vertices[w as usize]);
    ends.sort_by(|p, q| p.x.total_cmp(&q.x));
    assert!((ends[0] - DVec3::new(2.0, 4.0, 10.0)).length() < 1e-9 && (ends[1] - DVec3::new(5.0, 5.0, 10.0)).length() < 1e-9, "{ends:?}");
}

#[test]
fn a_wedge_is_cut_a_hair_from_its_tip() {
    // (Its two flats closer there than the tolerance, their edges still two.)
    let wedge = prism(&[(0.0, 0.0), (1.0, 0.0), (1.0, 0.1)], 0.0, 1.0);
    for w in [3e-7, 5.5e-7] {
        for z in [-1.0, 0.5] {
            let cut = boolean(Op::Cut, &[&wedge, &cuboid((-1.0, -1.0, z), (w * 10.0, 1.0, 2.0))], TOL).unwrap();
            check_used_both_ways(&cut.body);
            assert!((volume(&cut.body) - 0.05).abs() < 1e-9, "{w} {z}");
        }
    }
}

#[test]
fn a_corner_clipped_by_less_than_a_micron_is_cut() {
    let block = cuboid((0.0, 0.0, 0.0), (10.0, 10.0, 10.0));
    for (w, d) in [(2.4e-6, 4.2e-7), (4.2e-7, 2.4e-6), (1e-6, 1e-6)] {
        let wedge = prism(&[(-w, -d), (2.0 * w, -d), (-w, 2.0 * d)], 4.0, 11.0);
        let cut = boolean(Op::Cut, &[&block, &wedge], TOL).unwrap();
        check_closed(&cut.body);
        assert_eq!(counts(&cut), (1, 8, 18, 12), "{w} {d}");
        let kept = boolean(Op::Common, &[&block, &wedge], TOL).unwrap();
        check_closed(&kept.body);
        assert_eq!(counts(&kept), (1, 5, 9, 6), "{w} {d}");
    }
}

#[test]
fn a_face_without_width_is_left_out() {
    let mut a = cuboid((0.0, 0.0, 0.0), (10.0, 10.0, 10.0));
    let twin = a.edges.len() as u32;
    a.edges.push(a.edges[4].clone());
    let side = a.faces[2].loops[0].iter_mut().find(|u| u.edge == 4).unwrap();
    let old = *side;
    side.edge = twin;
    let slit = vec![old, Use { edge: twin, reversed: !old.reversed }];
    a.faces.push(Face { surface: Surface::Plane { origin: DVec3::new(0.0, 0.0, 10.0), normal: DVec3::new(0.0, -1.0, 1.0).normalize() }, reversed: false, loops: vec![slit] });
    a.solids[0].shells[0].push(a.faces.len() as u32 - 1);
    for (tool, left) in [
        (cuboid((5.0, -1.0, -1.0), (11.0, 11.0, 11.0)), 500.0),
        (cuboid((3.0, -1.0, 8.0), (6.0, 2.0, 11.0)), 988.0),
        (cuboid((3.0, 4.0, 8.0), (6.0, 6.0, 11.0)), 988.0),
    ] {
        let cut = boolean(Op::Cut, &[&a, &tool], TOL).unwrap();
        check_used_both_ways(&cut.body);
        assert!((volume(&cut.body) - left).abs() < 1e-9, "{left}");
    }
}

#[test]
fn loose_edges_a_few_microns_apart_are_one() {
    // (A block's edge past another's, both 5 um loose: one edge where they meet, its ends too.)
    let mut a = cuboid((-1.0, -1.0, -1.0), (0.0, 0.0, 1.0));
    a.edge_tol = vec![5e-6; a.edges.len()];
    let past = |t: &Body, slant: f64, dx: f64, dy: f64| {
        let mut t = turned_about_x(t, slant);
        let q = glam::DQuat::from_rotation_y(slant);
        let put = |p: DVec3| q * p + DVec3::new(dx, dy, 0.0);
        t.vertices.iter_mut().for_each(|p| *p = put(*p));
        for f in &mut t.faces {
            if let Surface::Plane { origin, normal } = &mut f.surface {
                (*origin, *normal) = (put(*origin), q * *normal);
            }
        }
        t.edge_tol = vec![5e-6; t.edges.len()];
        t
    };
    let same = past(&cuboid((-1.0, -1.0, -1.0), (0.0, 0.0, 1.0)), 0.5, -3e-6, 3e-6);
    let across = past(&cuboid((0.0, 0.0, -1.0), (1.0, 1.0, 1.0)), 0.02, -3e-6, -3e-6);
    for (tool, solids, left) in [(same, 4, 0.73439), (across, 1, 2.0)] {
        let cut = boolean(Op::Cut, &[&a, &tool], TOL).unwrap();
        check_used_both_ways(&cut.body);
        assert_eq!(cut.body.solids.len(), solids);
        assert!((volume(&cut.body) - left).abs() < 1e-5, "{}", volume(&cut.body));
    }
}

/// A square sheet across z = `z`, from `lo` to `hi` both ways, its normal up (or down).
fn level_sheet(z: f64, lo: f64, hi: f64, up: bool) -> Body {
    let vertices = vec![DVec3::new(lo, lo, z), DVec3::new(hi, lo, z), DVec3::new(hi, hi, z), DVec3::new(lo, hi, z)];
    let edges = (0..4).map(|k| Edge { v: [k, (k + 1) % 4], curve: Curve::Line }).collect();
    let loops = vec![match up {
        true => (0..4).map(|k| Use { edge: k, reversed: false }).collect(),
        false => (0..4).rev().map(|k| Use { edge: k, reversed: true }).collect(),
    }];
    let normal = if up { DVec3::Z } else { -DVec3::Z };
    Body { vertices, edges, faces: vec![Face { surface: Surface::Plane { origin: DVec3::new(lo, lo, z), normal }, reversed: false, loops }], ..Default::default() }
}

/// One solid of a result, as a body of its own.
fn solid_of(b: &Body, solid: usize) -> Body {
    let faces = b.solids[solid].shells.iter().flatten().map(|&f| b.faces[f as usize].clone()).collect();
    Body { vertices: b.vertices.clone(), edges: b.edges.clone(), faces, ..Default::default() }
}

#[test]
fn a_sheet_splits_a_box_into_two_that_share_its_piece() {
    let block = cuboid((0.0, 0.0, 0.0), (2.0, 2.0, 3.0));
    for up in [true, false] {
        let r = boolean(Op::Split, &[&block, &level_sheet(1.0, -1.0, 3.0, up)], TOL).unwrap();
        assert_eq!(counts(&r), (2, 12, 20, 12));
        // The half the sheet's normal points into comes first.
        let v = [volume(&solid_of(&r.body, 0)), volume(&solid_of(&r.body, 1))];
        let want = if up { [8.0, 4.0] } else { [4.0, 8.0] };
        assert!((v[0] - want[0]).abs() < 1e-9 && (v[1] - want[1]).abs() < 1e-9, "{up}: {v:?}");
        let twins: Vec<usize> = (0..12).filter(|&f| r.face_twin[f] != u32::MAX).collect();
        assert_eq!(twins.len(), 1);
        let (b, a) = (&r.body.faces[twins[0]], &r.body.faces[r.face_twin[twins[0]] as usize]);
        assert!(a.reversed != b.reversed && r.face_twin[twins[0]] < twins[0] as u32);
        // Each wall's two parts come from it, the ends stay, the sheet becomes its piece.
        let modified = |arg: u32| r.history.iter().filter(|h| h.kind == Kind::Face && h.arg == arg && h.relation == Relation::Modified).count();
        assert!(modified(0) >= 8 && modified(1) >= 1, "{} {}", modified(0), modified(1));
        assert!(!r.history.iter().any(|h| h.kind == Kind::Face && h.arg == 0 && h.relation == Relation::Deleted));
    }
}

#[test]
fn a_sheet_that_does_not_part_the_solid_splits_nothing() {
    let block = cuboid((0.0, 0.0, 0.0), (2.0, 2.0, 3.0));
    // Ends inside it; passes beside it; two solids; the sheet first.
    for (args, what) in [
        ([&block, &level_sheet(1.0, -1.0, 1.0, true)], "ends inside"),
        ([&block, &level_sheet(4.0, -1.0, 3.0, true)], "beside"),
        ([&block, &cuboid((1.0, 1.0, 1.0), (4.0, 4.0, 4.0))], "a solid"),
        ([&level_sheet(1.0, -1.0, 3.0, true), &block], "the sheet first"),
    ] {
        assert!(boolean(Op::Split, &args, TOL).is_err(), "{what}");
    }
}

#[test]
fn a_sheet_splits_a_cylinder_and_a_box_with_a_hole() {
    let rod = cylinder(0.0, 0.0, 1.0, 0.0, 3.0);
    let r = boolean(Op::Split, &[&rod, &level_sheet(1.0, -2.0, 2.0, true)], TOL).unwrap();
    assert_eq!((r.body.solids.len(), r.body.faces.len()), (2, 6));
    let holed = boolean(Op::Cut, &[&cuboid((-2.0, -2.0, 0.0), (2.0, 2.0, 3.0)), &cylinder(0.0, 0.0, 1.0, -1.0, 4.0)], TOL).unwrap().body;
    let r = boolean(Op::Split, &[&holed, &level_sheet(1.0, -3.0, 3.0, true)], TOL).unwrap();
    assert_eq!((r.body.solids.len(), r.body.faces.len()), (2, 14));
    let cut = r.face_twin.iter().position(|&t| t != u32::MAX).unwrap();
    assert_eq!(r.body.faces[cut].loops.len(), 2);
}
