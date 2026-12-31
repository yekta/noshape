//! Robust shell: the offset and the boolean (slab) constructions agree, and
//! cases OCCT's offset can't do still give the right solid.

use glam::{DVec2, DVec3};
use noshape_kernel::*;

fn bx(a: [f64; 3], b: [f64; 3]) -> Shape {
    make_box_corners(DVec3::from(a), DVec3::from(b)).unwrap()
}

fn cyl_z(x: f64, y: f64, z0: f64, r: f64, h: f64) -> Shape {
    make_cylinder(&Plane::from_normal(DVec3::new(x, y, z0), DVec3::Z), r, h, std::f64::consts::TAU).unwrap()
}

fn vol(s: &Shape) -> f64 {
    volume_properties(s).unwrap().mass
}

fn edges_where(s: &Shape, f: impl Fn(&EdgeInfo) -> bool) -> Vec<Shape> {
    s.edges().into_iter().filter(|e| e.edge_info().map(|i| !i.degenerated && f(&i)).unwrap_or(false)).collect()
}

fn faces_where(s: &Shape, f: impl Fn(DVec3) -> bool) -> Vec<Shape> {
    s.faces().into_iter().filter(|x| f(x.centroid().unwrap())).collect()
}

/// 40 x 20 x 10 block, optionally with 3 mm vertical corner fillets and a
/// 1 mm chamfer all round the top.
fn block(fillets: bool, chamfer_top: bool) -> Shape {
    let mut s = bx([0.0; 3], [40.0, 20.0, 10.0]);
    if fillets {
        let v = edges_where(&s, |i| (i.start.z - i.end.z).abs() > 1e-6);
        s = fillet(&s, &v, 3.0).unwrap().shape;
    }
    if chamfer_top {
        let t = edges_where(&s, |i| i.start.z > 9.99 && i.end.z > 9.99);
        s = chamfer(&s, &t, ChamferSpec::Equal(1.0), &[]).unwrap().shape;
    }
    s
}

fn top(s: &Shape, z: f64) -> Vec<Shape> {
    faces_where(s, |c| c.z > z - 1e-6)
}

fn shelled(s: &Shape, faces: &[Shape], t: f64, side: ShellSide, m: ShellMethod) -> Option<(Shape, f64)> {
    let r = shell_solid(s, faces, t, side, m).ok()?;
    assert!(r.shape.is_valid(), "{m:?}: invalid solid");
    let v = vol(&r.shape);
    Some((r.shape, v))
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6 * a.abs().max(b.abs()).max(1.0)
}

/// A tub: a block with R3 fillets on its vertical and bottom edges (spheres at the bottom corners), the top sharp.
fn tub() -> Shape {
    let p = bx([0.0; 3], [40.0, 20.0, 10.0]);
    let es = edges_where(&p, |i| !(i.start.z > 9.99 && i.end.z > 9.99));
    fillet(&p, &es, 3.0).unwrap().shape
}

/// A block whose three edges at the origin are filleted R2 / R3 / R4 in one feature: a free-form (B-spline) corner.
fn mixed_corner() -> Shape {
    let p = bx([0.0; 3], [40.0, 20.0, 10.0]);
    // The three edges at the origin, R2 / R3 / R4 in one fillet: a free-form corner patch.
    let at0 = |i: &EdgeInfo| i.start.length() < 1e-9 || i.end.length() < 1e-9;
    let es: Vec<Shape> = edges_where(&p, at0);
    assert_eq!(es.len(), 3);
    let rs: Vec<f64> = es.iter().map(|e| { let i = e.edge_info().unwrap(); let d = (i.end - i.start).abs(); if d.x > 1e-9 { 2.0 } else if d.y > 1e-9 { 3.0 } else { 4.0 } }).collect();
    fillet_checked(&p, &es, &rs).unwrap().shape
}

/// A pocket with R3 vertical corners and an R2 floor fillet (tori where the floor fillet turns the corners).
fn round_pocket() -> Shape {
    let p = unify_same_domain(&cut(&bx([0.0; 3], [60.0, 40.0, 20.0]), &bx([20.0, 10.0, 10.0], [40.0, 30.0, 21.0])).unwrap().shape).unwrap().shape;
    let v = edges_where(&p, |i| (i.start.z - i.end.z).abs() > 1e-6 && i.start.x > 19.0 && i.start.x < 41.0 && i.start.y > 9.0 && i.start.y < 31.0);
    let p = fillet(&p, &v, 3.0).unwrap().shape;
    let floor = edges_where(&p, |i| (i.start.z - 10.0).abs() < 1e-9 && (i.end.z - 10.0).abs() < 1e-9);
    fillet(&p, &floor, 2.0).unwrap().shape
}

/// A hollow (no face removed, cf-lighten's Lighten 1): a plate with rounded corners and a hole, shelled 2 mm inward,
/// built directly (its offsets a void's shell inside the part's own), the same solid as OCCT's offset.
#[test]
fn a_hollow_of_planes_and_cylinders_is_built_directly() {
    let p = cut(&bx([0.0; 3], [60.0, 30.0, 10.0]), &cyl_z(30.0, 15.0, -1.0, 4.0, 12.0)).unwrap().shape;
    let corners = edges_where(&p, |i| (i.start.z - i.end.z).abs() > 1e-6 && (i.start.x < 1e-6 || i.start.x > 60.0 - 1e-6));
    let p = fillet(&p, &corners, 5.0).unwrap().shape;
    let (r, v) = shelled(&p, &[], 2.0, ShellSide::Inside, ShellMethod::Auto).expect("the hollow");
    assert_ne!(last_shell_path(), "offset");
    assert_eq!(r.count(ShapeType::Shell), 2, "the part's shell and the void's");
    let (_, vo) = shelled(&p, &[], 2.0, ShellSide::Inside, ShellMethod::Offset).expect("OCCT's hollow");
    assert!(close(v, vo), "volume {v} against OCCT's {vo}");
}

/// Edges inside faces (an imprint that closes no region; c2 shell-hang Shell 5's input) bound no wall: the part shells
/// as without them, its reversed faces kept the right way round.
#[test]
fn edges_inside_faces_leave_the_shell_as_without_them() {
    let segs = [
        ([3.0, 3.0, 0.0], [7.0, 5.0, 0.0]),
        ([3.0, 3.0, 10.0], [7.0, 5.0, 10.0]),
        ([0.0, 3.0, 3.0], [0.0, 6.0, 6.0]),
        ([10.0, 3.0, 3.0], [10.0, 6.0, 6.0]),
        ([3.0, 0.0, 3.0], [6.0, 0.0, 6.0]),
        ([3.0, 10.0, 3.0], [6.0, 10.0, 6.0]),
    ];
    let lines: Vec<Shape> = segs.iter().map(|(a, b)| make_line(DVec3::from(*a), DVec3::from(*b)).unwrap()).collect();
    let p = imprint(&bx([0.0; 3], [10.0; 3]), &lines).unwrap().shape;
    assert_eq!(p.faces().len(), 6, "the segments split no face");
    assert!(close(vol(&p), 1000.0));
    let top = faces_where(&p, |c| c.z > 10.0 - 1e-9);
    let (r, v) = shelled(&p, &top, 1.0, ShellSide::Inside, ShellMethod::Auto).expect("the shell");
    assert!(close(v, 1000.0 - 8.0 * 8.0 * 9.0), "volume {v}");
    assert_eq!(r.faces().len(), 11);
}

/// Where OCCT's offset works, the slab construction gives the same solid.
#[test]
fn offset_and_slabs_agree() {
    let plate_hole = |y: f64| cut(&bx([0.0; 3], [100.0, 40.0, 12.0]), &cyl_z(50.0, y, -1.0, 5.0, 14.0)).unwrap().shape;
    let step = cut(&bx([0.0; 3], [40.0, 40.0, 20.0]), &bx([-1.0, -1.0, 10.0], [20.0, 41.0, 21.0])).unwrap().shape;
    let cases: Vec<(&str, Shape, Vec<Shape>)> = {
        let b = bx([0.0; 3], [40.0, 20.0, 10.0]);
        let p = plate_hole(20.0);
        let f = block(true, false);
        let c = block(false, true);
        let fc = block(true, true);
        let cy = cyl_z(0.0, 0.0, 0.0, 15.0, 40.0);
        vec![
            ("box", b.clone(), top(&b, 10.0)),
            ("box hollow", b.clone(), vec![]),
            ("plate hole", p.clone(), top(&p, 12.0)),
            ("fillets", f.clone(), top(&f, 10.0)),
            ("chamfer", c.clone(), top(&c, 10.0)),
            ("fillets+chamfer", fc.clone(), top(&fc, 10.0)),
            ("step", step.clone(), faces_where(&step, |c| c.z < 1e-6)),
            ("cylinder", cy.clone(), top(&cy, 40.0)),
        ]
    };
    for (name, s, faces) in &cases {
        for t in [1.0, 2.5] {
            for side in [ShellSide::Inside, ShellSide::Outside] {
                let a = shelled(s, faces, t, side, ShellMethod::Offset);
                let b = shelled(s, faces, t, side, ShellMethod::Slabs);
                match (a, b) {
                    (Some((_, va)), Some((_, vb))) => assert!(close(va, vb), "{name} t={t} {side:?}: offset {va} vs slabs {vb}"),
                    (a, b) => eprintln!("{name} t={t} {side:?}: offset {:?}, slabs {:?}", a.map(|x| x.1), b.map(|x| x.1)),
                }
            }
        }
    }
}

/// QA3 case A: a Ø10 hole 3 mm from the front of a 12 mm plate, shelled
/// 2.5 mm from the top: the hole's wall merges with the front wall.
/// A box opened on two faces sharing an edge, 2 mm in (opening a box's top and front together): the walls' direct
/// construction keeps that edge's pieces at its ends, from the box's corners to the side walls' offsets, the two rims
/// meeting there; the cavity a box 36 x 28 x 18 mm, 10 faces (4 walls, their offsets, 2 rims).
#[test]
fn shell_box_opened_on_two_adjacent_faces() {
    box_opened(&[DVec3::Z, -DVec3::Y], 36.0 * 28.0 * 18.0, 10);
}

/// A box opened on three faces at a corner (top, front and right), 2 mm in: the corner goes with the middle of its
/// three edges; the cavity 38 x 28 x 18 mm, 9 faces (3 walls, their offsets, 3 L-shaped rims).
#[test]
fn shell_box_opened_on_three_faces_at_a_corner() {
    box_opened(&[DVec3::Z, -DVec3::Y, DVec3::X], 38.0 * 28.0 * 18.0, 9);
}

fn box_opened(open: &[DVec3], cavity: f64, faces: usize) {
    let b = bx([0.0, 0.0, 0.0], [40.0, 30.0, 20.0]);
    let rm: Vec<Shape> = b.faces().into_iter().filter(|f| open.iter().any(|&n| f.normal_at_point(f.centroid().unwrap()).is_ok_and(|m| m.dot(n) > 1.0 - 1e-9))).collect();
    assert_eq!(rm.len(), open.len());
    for method in [ShellMethod::Quadrics, ShellMethod::Auto] {
        let r = shell_solid(&b, &rm, 2.0, ShellSide::Inside, method).unwrap().shape;
        assert!((vol(&b) - vol(&r) - cavity).abs() < 1e-6, "{method:?}: {} taken, {cavity} as live", vol(&b) - vol(&r));
        assert_eq!(r.faces().len(), faces, "{method:?}");
    }
}

/// A removed face with less than a wall's depth behind it still opens when another removed face does (shell corpus
/// 1b21da33, live 49 faces, 18598.695 mm³): a 1 mm tray whose +y wall a 30° slope cuts down to a 0.577 mm step, the
/// step and the slope removed, 1 mm in. Live's cavity runs on past the step's plane up to the slope: the lip between
/// the floor's offset and the slope (1 x 0.577 mm, 58 mm long between the end walls) goes.
#[test]
fn shell_opens_a_shallow_removed_face_beside_another() {
    let tray = cut(&bx([0.0, 0.0, -20.0], [60.0, 42.0, 0.0]), &bx([1.0, 1.0, -19.0], [59.0, 39.0, 1.0])).unwrap().shape;
    let k = 1.0 / 3f64.sqrt();
    let above = bx([-1.0, -100.0, 0.0], [61.0, 100.0, 100.0]).transformed(&Transform::Rotate { origin: DVec3::ZERO, axis: DVec3::X, angle: -std::f64::consts::FRAC_PI_6 }).unwrap();
    let part = cut(&tray, &above.translated(DVec3::new(0.0, 39.0, -19.0 + k)).unwrap()).unwrap().shape;
    let along = |f: &Shape, n: DVec3| f.normal_at_point(f.centroid().unwrap()).is_ok_and(|m| m.dot(n) > 1.0 - 1e-9);
    let rm: Vec<Shape> = part.faces().into_iter().filter(|f| along(f, DVec3::new(0.0, 0.5, 0.5 * 3f64.sqrt())) || along(f, -DVec3::Y) && f.centroid().unwrap().z < -18.0).collect();
    assert_eq!(rm.len(), 2);
    let r = shell_solid(&part, &rm, 1.0, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    let lip = 0.5 * k * 1.0 * 58.0;
    assert!((vol(&part) - vol(&r) - lip).abs() < 1e-3, "{} taken, the lip {lip}", vol(&part) - vol(&r));
}

/// A removed frame-shaped face opens (shell corpus b9283587, t 0.1: live refuses it): a 60 x 40 x 20 mm box with 1 mm
/// walls, open at its front, a tube r 6..7 mm from floor to ceiling, the front's rim and the ceiling removed, 0.1 mm in.
/// Every wall's hollow runs out through the rim and up through the ceiling (not a 0.1 mm skin across the rim, 13.06 mm³).
#[test]
fn shell_opens_a_removed_rim_of_a_thin_walled_box() {
    let tray = cut(&bx([0.0; 3], [60.0, 40.0, 20.0]), &bx([1.0, -1.0, 1.0], [59.0, 39.0, 19.0])).unwrap().shape;
    let part = cut(&fuse(&tray, &cyl_z(20.0, 20.0, 1.0, 7.0, 18.0)).unwrap().shape, &cyl_z(20.0, 20.0, -1.0, 6.0, 22.0)).unwrap().shape;
    let along = |f: &Shape, n: DVec3| f.normal_at_point(f.centroid().unwrap()).is_ok_and(|m| m.dot(n) > 1.0 - 1e-9);
    let rm: Vec<Shape> = part.faces().into_iter().filter(|f| along(f, -DVec3::Y) && f.centroid().unwrap().y.abs() < 1e-9 || along(f, -DVec3::Z) && (f.centroid().unwrap().z - 19.0).abs() < 1e-9).collect();
    assert_eq!(rm.len(), 2);
    let r = shell_solid(&part, &rm, 0.1, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    // (the hollow: the outer box's offset less the cavity's and the bore's, plus the tube's own)
    let pi = std::f64::consts::PI;
    let hollow = 59.8 * 39.9 * 19.8 - 58.2 * 39.1 * 18.1 - pi * 6.1 * 6.1 * 1.7 + pi * (6.9 * 6.9 - 6.1 * 6.1) * 18.1;
    assert!((vol(&part) - vol(&r) - hollow).abs() < 1e-3, "{} taken, the hollow {hollow}", vol(&part) - vol(&r));
    assert_eq!(r.count(ShapeType::Face), 26);
}

/// Walls thicker than the part beside a shallow opening (shell corpus 50484ee4): a 60 x 40 x 20 mm block opened on
/// its front and its bottom, 25 mm in. The bottom has less than a wall behind it, the front's walls fill the rest:
/// refused, as before the shallow opening opened (not the block back unchanged).
#[test]
fn shell_walls_that_fill_the_part_beside_a_shallow_opening_fail() {
    let b = bx([0.0; 3], [60.0, 40.0, 20.0]);
    let along = |f: &Shape, n: DVec3| f.normal_at_point(f.centroid().unwrap()).is_ok_and(|m| m.dot(n) > 1.0 - 1e-9);
    let rm: Vec<Shape> = b.faces().into_iter().filter(|f| along(f, -DVec3::Y) || along(f, -DVec3::Z)).collect();
    assert_eq!(rm.len(), 2);
    let r = shell_solid(&b, &rm, 25.0, ShellSide::Inside, ShellMethod::Auto);
    assert!(r.as_ref().is_err_and(|e| e.to_string().contains("the walls fill the part")), "{:?}", r.map(|r| vol(&r.shape)));
}

#[test]
fn shell_walls_that_overlap() {
    let s = cut(&bx([0.0; 3], [100.0, 40.0, 12.0]), &cyl_z(50.0, 8.0, -1.0, 5.0, 14.0)).unwrap().shape;
    let faces = top(&s, 12.0);
    // Cavity: 95 x 35 x 9.5 box minus the hole grown by 2.5 mm (r = 7.5),
    // which reaches 0.5 mm past the inner front wall (y = 2.5).
    let r: f64 = 7.5;
    let d = 8.0 - 2.5;
    let segment = r * r * (d / r).acos() - d * (r * r - d * d).sqrt();
    let cavity = 95.0 * 35.0 * 9.5 - (std::f64::consts::PI * r * r - segment) * 9.5;
    let want = vol(&s) - cavity;
    for m in [ShellMethod::Auto, ShellMethod::Slabs] {
        let (_, v) = shelled(&s, &faces, 2.5, ShellSide::Inside, m).expect("shell");
        assert!(close(v, want), "{m:?}: {v} vs {want}");
    }
}

/// USER-FLOW-1's part (lead 12-20): an 80 x 50 x 20 block, a Ø10 hole through at (70, 40), R5 on the vertical edges;
/// shelled from the top, the hole's offset wall (r 5 + t) reaches the inner walls x 80 - t and y 50 - t at t 2.5.
fn user_flow_block() -> Shape {
    let b = cut(&bx([0.0; 3], [80.0, 50.0, 20.0]), &cyl_z(70.0, 40.0, -1.0, 5.0, 22.0)).unwrap().shape;
    let v = edges_where(&b, |i| (i.start.z - i.end.z).abs() > 1e-6 && (i.start.x.abs() < 1e-6 || (i.start.x - 80.0).abs() < 1e-6));
    assert_eq!(v.len(), 4);
    fillet(&b, &v, 5.0).unwrap().shape
}

/// The block shelled t from the top: the cavity is the inner rectangle with R(5 - t) corners less the hole's offset
/// disk, whose segments past the two inner walls (each 10 - t from its centre) stay out of the cavity, 20 - t deep.
fn user_flow_shell_volume(t: f64) -> f64 {
    let pi = std::f64::consts::PI;
    let (r, d) = (5.0 + t, 10.0 - t);
    let segment = if d < r { r * r * (d / r).acos() - d * (r * r - d * d).sqrt() } else { 0.0 };
    let cavity = (80.0 - 2.0 * t) * (50.0 - 2.0 * t) - 4.0 * (5.0 - t).powi(2) * (1.0 - pi / 4.0) - (pi * r * r - 2.0 * segment);
    (80.0 * 50.0 - (4.0 - pi) * 25.0 - pi * 25.0) * 20.0 - cavity * (20.0 - t)
}

/// At exactly 2t the hole's offset wall touches both inner walls along a line each: it builds (live builds it, the
/// default 2.5 mm; it used to fail "Could not shell part with selections."), the corner beyond the touch lines solid:
/// the cavity less the offset disk's three quarters and the square between its centre and that corner (live 20
/// faces, 22311.670 mm³).
#[test]
fn shell_walls_whose_offsets_touch_build() {
    let p = user_flow_block();
    let r = shell_solid(&p, &top(&p, 20.0), 2.5, ShellSide::Inside, ShellMethod::Auto).expect("shell at 2.5 mm").shape;
    assert!(r.is_valid() && r.solids().len() == 1);
    let pi = std::f64::consts::PI;
    let want = 78000.0 - 17.5 * (75.0 * 45.0 - 3.0 * 6.25 * (1.0 - pi / 4.0) - 0.75 * pi * 56.25 - 56.25);
    assert!(close(vol(&r), want), "{} vs {want}", vol(&r));
    assert_eq!(r.faces().len(), 20);
}

/// Just past 2t the hole's offset wall crosses both inner walls: the corner beyond it is a pocket of its own.
#[test]
fn shell_walls_whose_offsets_just_cross_build() {
    let p = user_flow_block();
    let r = shell_solid(&p, &top(&p, 20.0), 2.6, ShellSide::Inside, ShellMethod::Auto).expect("shell at 2.6 mm").shape;
    assert!(r.is_valid() && r.solids().len() == 1);
    let want = user_flow_shell_volume(2.6);
    assert!(close(vol(&r), want), "{} vs {want}", vol(&r));
}

/// QA3 case B: 3 mm corner fillets and a 1 mm chamfer round the top,
/// shelled 2.5 mm from the top. The chamfer's corner cones vanish in the
/// offset (OCCT's offset fails); the exact solid has volume 4125.9988 mm³
/// (built from half-spaces in the kernel scratch study).
#[test]
fn shell_where_offset_faces_vanish() {
    let s = block(true, true);
    let faces = top(&s, 10.0);
    let (r, v) = shelled(&s, &faces, 2.5, ShellSide::Inside, ShellMethod::Auto).expect("shell");
    assert!((v - 4125.9988).abs() < 1e-3, "{v}");
    assert!(r.faces().len() < 40, "{} faces", r.faces().len());
    // 1 mm (no vanishing): offset and slabs agree with the exact 1846.8729.
    let (_, v) = shelled(&s, &faces, 1.0, ShellSide::Inside, ShellMethod::Auto).expect("shell");
    assert!((v - 1846.8729).abs() < 1e-3, "{v}");
}

/// History: original faces Modified, offset faces Generated by their face,
/// the rim Modified from the removed face; every output face has a parent.
#[test]
fn shell_history_names_every_face() {
    let s = block(true, true);
    let faces = top(&s, 10.0);
    let top_index = s.index_of(&faces[0], ShapeType::Face).unwrap() as u32;
    for (t, m) in [(1.0, ShellMethod::Offset), (1.0, ShellMethod::Slabs), (2.5, ShellMethod::Auto)] {
        let r = shell_solid(&s, &faces, t, ShellSide::Inside, m).unwrap();
        let n = r.shape.faces().len();
        for i in 0..n as u32 {
            let parents: Vec<_> = r.history.of_output(ShapeType::Face, i).collect();
            assert!(!parents.is_empty(), "t={t} {m:?}: face {i} has no parent");
        }
        let rim: Vec<_> = r.history.of_input(0, ShapeType::Face, top_index).filter(|h| h.relation == Relation::Modified).collect();
        assert_eq!(rim.len(), 1, "t={t} {m:?}: rim");
        let generated = r.history.records.iter().filter(|h| h.relation == Relation::Generated && h.output_kind == ShapeType::Face).count();
        assert!(generated > 0, "t={t} {m:?}: no offset faces");
    }
}

/// Live G50: a 50 × 30 × 30 block, a 5 mm chamfer on the vertical edge at
/// (50, 0), then R3 fillets on the two top edges meeting there, shelled with
/// the top removed: Onshape's wall closes the rim corner with one flat
/// triangle (20 faces / 50 edges / 32 vertices at 1, 1.5, 2 and 2.05 mm;
/// 5990.51958739 mm³ at 1 mm, Onshape's x_t read back 5990.5231). In metres.
#[test]
fn chamfer_then_fillets_shell_like_onshape() {
    let s = bx([0.0; 3], [0.05, 0.03, 0.03]);
    let corner = edges_where(&s, |i| (i.start.z - i.end.z).abs() > 1e-9 && (i.start.x - 0.05).abs() < 1e-9 && i.start.y.abs() < 1e-9);
    let s = chamfer_checked(&s, &corner, ChamferSpec::Equal(0.005), &[]).unwrap().shape;
    let tops = edges_where(&s, |i| (i.start.z - 0.03).abs() < 1e-9 && (i.end.z - 0.03).abs() < 1e-9 && ((i.start.y.abs() < 1e-9 && i.end.y.abs() < 1e-9) || ((i.start.x - 0.05).abs() < 1e-9 && (i.end.x - 0.05).abs() < 1e-9)));
    assert_eq!(tops.len(), 2);
    let s = fillet_checked(&s, &tops, &[0.003]).unwrap().shape;
    assert_eq!(s.count(ShapeType::Face), 9);
    let top = faces_where(&s, |c| c.z > 0.029999);
    assert_eq!(top.len(), 1);
    for (t, want) in [(0.001, 5990.51958739), (0.0015, 8746.15438317), (0.002, 11348.9952635), (0.00205, 11601.0764818)] {
        let r = shell_solid(&s, &top, t, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
        let v = vol(&r) * 1e9;
        assert_eq!((r.count(ShapeType::Face), r.count(ShapeType::Edge), r.count(ShapeType::Vertex)), (20, 50, 32), "{t}");
        assert!((v - want).abs() < 0.01, "{t}: {v} vs {want}");
    }
    // Live G51: Onshape fails from 2.053 mm up to the fillet radius, then
    // works again.
    for t in [0.00206, 0.0025, 0.00299] {
        assert!(shell_solid(&s, &top, t, ShellSide::Inside, ShellMethod::Auto).is_err(), "{t} should fail like Onshape");
    }
    let r = shell_solid(&s, &top, 0.003, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    assert!(r.is_valid() && vol(&r) > 0.0);
}

/// Live G46: R3 on the two top edges at (50, 0, 30) of a 50 x 30 x 30 block, then a 2 mm chamfer of the vertical
/// edge between them (OCCT's patch across the fillets, a B-spline), shelled with the top removed. Live HIGH (request
/// 1674): 6052.6808 / 13946.7022 mm³, 21 faces; ours is the exact offset (live's inner patch isn't symmetric, so
/// this pins ours). Slabs, ~3 s a shell (SHELL-SLOW: three of the nine slabs are free-form).
#[test]
#[ignore = "T2: ~7 s, our exact offset vs live's +1.2 mm³ (docs/handoff/core.md G46)"]
fn fillets_then_chamfer_shell_like_onshape() {
    let _ = set_working_scale(1000.0);
    let s = bx([0.0; 3], [0.05, 0.03, 0.03]);
    let tops = edges_where(&s, |i| (i.start.z - 0.03).abs() < 1e-9 && (i.end.z - 0.03).abs() < 1e-9 && ((i.start.y.abs() < 1e-9 && i.end.y.abs() < 1e-9) || ((i.start.x - 0.05).abs() < 1e-9 && (i.end.x - 0.05).abs() < 1e-9)));
    assert_eq!(tops.len(), 2);
    let s = fillet_checked(&s, &tops, &[0.003]).unwrap().shape;
    let corner = edges_where(&s, |i| (i.start.z - i.end.z).abs() > 1e-9 && (i.start.x - 0.05).abs() < 1e-9 && i.start.y.abs() < 1e-9 && (i.end.x - 0.05).abs() < 1e-9 && i.end.y.abs() < 1e-9);
    assert_eq!(corner.len(), 1);
    let s = chamfer_checked(&s, &corner, ChamferSpec::Equal(0.002), &[]).unwrap().shape;
    assert_eq!(s.count(ShapeType::Face), 10);
    // Live HIGH 44789.962486; our chamfer's corner patch is ~0.11 mm³ over (docs/handoff/core.md G46).
    assert!((vol(&s) * 1e9 - 44789.962486).abs() < 0.15, "{}", vol(&s) * 1e9);
    let top = faces_where(&s, |c| c.z > 0.029999);
    assert_eq!(top.len(), 1);
    for (t, want) in [(0.001, 6053.881842), (0.0025, 13946.756013)] {
        let t0 = std::time::Instant::now();
        let r = shell_solid(&s, &top, t, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
        let took = t0.elapsed();
        let v = vol(&r) * 1e9;
        assert_eq!(r.count(ShapeType::Face), 21, "{t}");
        assert!((v - want).abs() < 0.01, "{t}: {v} vs {want}");
        eprintln!("shell {t}: {v:.6} mm³ in {took:?} ({})", last_shell_path());
    }
}

/// fs's std_reference shellTop (live 2653.5 mm³): a 20 mm cube at x = 900
/// with its top removed, shelled 1.5 mm inward. Its caps lie on planes whose
/// origin stayed at the sketch's (the world origin), 900 mm from the faces:
/// the region construction centred each offset half-space there and lost the
/// floor (2220 mm³).
#[test]
fn inward_shell_of_a_part_far_from_its_planes_origin() {
    let _ = set_working_scale(1000.0);
    let plane = Plane::new(DVec3::ZERO, DVec3::Z, DVec3::X);
    let sq = |a: (f64, f64), b: (f64, f64)| Segment2d::Line { a: DVec2::new(a.0, a.1), b: DVec2::new(b.0, b.1) };
    let (x0, x1) = (0.9, 0.92);
    let face = make_face_2d(&plane, &[sq((x0, 0.0), (x1, 0.0)), sq((x1, 0.0), (x1, 0.02)), sq((x1, 0.02), (x0, 0.02)), sq((x0, 0.02), (x0, 0.0))], &[]).unwrap();
    let cube = extrude(&face, DVec3::new(0.0, 0.0, 0.02)).unwrap().shape;
    let top = cube.faces().into_iter().find(|f| f.centroid().is_ok_and(|c| (c.z - 0.02).abs() < 1e-9)).unwrap();
    let r = shell_solid(&cube, &[top], 0.0015, ShellSide::Inside, ShellMethod::Auto).unwrap();
    assert!((r.shape.volume().unwrap() * 1e9 - 2653.5).abs() < 1e-6, "{}", r.shape.volume().unwrap() * 1e9);
    assert_eq!(r.shape.count(ShapeType::Face), 11);
}

/// qa's SHELL-WALLS (live "qa (2026-10-26, P0 wrong geometry check)"), in
/// metres as the model regenerates it: plate 80 x 50 x 10 mm with a Ø20
/// through hole at its centre, R2 fillets round the top face (its four
/// outer edges and the hole's rim), the top face removed. Onshape: 2.5 mm
/// → 14951.9619 mm³ / 19 faces, 1.5 mm → 9609.9491 mm³ / 27 faces (an
/// open box with a tube round the hole). The fillets' inward offset
/// collapses past their axis (t > R): the walls must stay.
#[test]
fn shell_of_a_filleted_plate_with_a_hole_keeps_its_walls() {
    let _ = set_working_scale(1000.0);
    let mm = 1e-3;
    let mut s = cut(&bx([0.0; 3], [80.0 * mm, 50.0 * mm, 10.0 * mm]), &cyl_z(40.0 * mm, 25.0 * mm, -mm, 10.0 * mm, 12.0 * mm)).unwrap().shape;
    let t = edges_where(&s, |i| (i.start.z - 10.0 * mm).abs() < 1e-9 && (i.end.z - 10.0 * mm).abs() < 1e-9);
    assert_eq!(t.len(), 5);
    s = fillet_checked(&s, &t, &[2.0 * mm]).unwrap().shape;
    let faces = faces_where(&s, |c| c.z > 10.0 * mm - 1e-9);
    assert_eq!(faces.len(), 1);
    for th in [1.5, 2.5] {
        for m in [ShellMethod::Offset, ShellMethod::Slabs] {
            match shell_solid(&s, &faces, th * mm, ShellSide::Inside, m) {
                Ok(r) => eprintln!("{th} {m:?}: {:.4} mm³ {} faces valid {}", vol(&r.shape) * 1e9, r.shape.count(ShapeType::Face), r.shape.is_valid()),
                Err(e) => eprintln!("{th} {m:?}: {e}"),
            }
        }
    }
    // Within 1 mm³: live's fillets meeting at the plate's sharp vertical
    // corners keep ~1 mm³ more than OCCT's mitre (live "core (2026-10-26
    // b)"; the same offset at t ≤ R, before any collapse). At 1.5 mm ours
    // has 28 faces, live 27 (open).
    for (th, want, nf) in [(2.5, 14951.9619, Some(19)), (1.5, 9609.9491, None)] {
        let r = shell_solid(&s, &faces, th * mm, ShellSide::Inside, ShellMethod::Auto).unwrap_or_else(|e| panic!("{th} mm: {e}")).shape;
        let v = vol(&r) * 1e9;
        assert!(r.is_valid());
        assert!((v - want).abs() < 1.0, "{th} mm: {v} vs {want}");
        if let Some(nf) = nf {
            assert_eq!(r.count(ShapeType::Face), nf, "{th} mm");
        }
    }
}

/// Live "qa5 (10-25 p2)" (6) (qa5 P1-16), in metres as the model regenerates
/// it: block 75.554 x 20.245 x 10 mm, R1 on three vertical edges, a 1 mm
/// chamfer round the top (the tangent chain), four Ø6.35 through holes at
/// x 15 / 40, y 6 / 14.245; the top face removed. Onshape: 1 mm → 3998.627
/// mm³ (33 faces, the hole walls stand as tubes), 2.5 mm → 8503.961 mm³
/// (47 faces, the tubes merge with each other and the side walls).
#[test]
fn shell_block_with_close_holes_like_onshape() {
    let _ = set_working_scale(1000.0);
    let mm = 1e-3;
    let (a, b, h) = (75.554 * mm, 20.245 * mm, 10.0 * mm);
    let mut s = bx([0.0; 3], [a, b, h]);
    let v = edges_where(&s, |i| (i.start.z - i.end.z).abs() > 1e-9 && !(i.start.x.abs() < 1e-9 && (i.start.y - b).abs() < 1e-9));
    assert_eq!(v.len(), 3);
    s = fillet_checked(&s, &v, &[1.0 * mm]).unwrap().shape;
    let t = edges_where(&s, |i| (i.start.z - h).abs() < 1e-9 && (i.end.z - h).abs() < 1e-9);
    s = chamfer_checked(&s, &t, ChamferSpec::Equal(1.0 * mm), &[]).unwrap().shape;
    for (x, y) in [(15.0, 6.0), (15.0, 14.245), (40.0, 6.0), (40.0, 14.245)] {
        let c = make_cylinder(&Plane::from_normal(DVec3::new(x * mm, y * mm, -mm), DVec3::Z), 3.175 * mm, 12.0 * mm, std::f64::consts::TAU).unwrap();
        s = cut(&s, &c).unwrap().shape;
    }
    eprintln!("solid {:.3} mm³, {} faces", vol(&s) * 1e9, s.count(ShapeType::Face));
    let faces = faces_where(&s, |c| c.z > h - 1e-9);
    assert_eq!(faces.len(), 1);
    for th in [1.0, 2.5] {
        for m in [ShellMethod::Offset, ShellMethod::Slabs] {
            match shell_solid(&s, &faces, th * mm, ShellSide::Inside, m) {
                Ok(r) => eprintln!("{th} {m:?}: {:.3} mm³ {} faces valid {}", vol(&r.shape) * 1e9, r.shape.count(ShapeType::Face), r.shape.is_valid()),
                Err(e) => eprintln!("{th} {m:?}: {e}"),
            }
        }
    }
    for (th, want, nf) in [(1.0, 3998.627, 33), (2.5, 8503.961, 47)] {
        let r = shell_solid(&s, &faces, th * mm, ShellSide::Inside, ShellMethod::Auto).unwrap_or_else(|e| panic!("{th} mm: {e}")).shape;
        // Regions since the holes' tubes are added to the wall (1.2 / 2.3 s in slabs).
        assert_eq!(last_shell_path(), "regions", "{th} mm");
        let v = vol(&r) * 1e9;
        assert!(r.is_valid());
        assert!((v - want).abs() < 0.01, "{th} mm: {v} vs {want}");
        assert_eq!(r.count(ShapeType::Face), nf, "{th} mm");
    }
}

/// qa's SHELL-FILLETED-BOX (live "qa (2026-10-26, P0 shell check 2)"): a
/// 40 x 30 x 20 mm box with its 12 edges filleted R1, shelled thicker than
/// the radius: the fillets' and corners' inner offsets collapse and the
/// cavity is a sharp box. Live: hollow 2 mm 8948.0826 mm³ / 32 faces, open
/// top 2 mm 7076.0826 / 31, hollow 4 mm 15476.0826 / 32 (the hand math).
#[test]
fn shell_of_a_box_filleted_all_round_has_a_sharp_cavity() {
    let _ = set_working_scale(1000.0);
    let mm = 1e-3;
    let b = bx([0.0; 3], [40.0 * mm, 30.0 * mm, 20.0 * mm]);
    let all = edges_where(&b, |_| true);
    assert_eq!(all.len(), 12);
    let s = fillet_checked(&b, &all, &[1.0 * mm]).unwrap().shape;
    let top = faces_where(&s, |c| c.z > 20.0 * mm - 1e-9);
    assert_eq!(top.len(), 1);
    for (t, open, want, nf) in [(2.0, false, 8948.0826, 32), (2.0, true, 7076.0826, 31), (4.0, false, 15476.0826, 32)] {
        let faces: &[Shape] = if open { &top } else { &[] };
        let r = shell_solid(&s, faces, t * mm, ShellSide::Inside, ShellMethod::Auto).unwrap_or_else(|e| panic!("{t} mm open {open}: {e}")).shape;
        let v = vol(&r) * 1e9;
        eprintln!("{t} mm open {open}: {v:.4} mm³ {} faces", r.count(ShapeType::Face));
        assert!(r.is_valid());
        assert!((v - want).abs() < 0.01, "{t} mm open {open}: {v} vs {want}");
        assert_eq!(r.count(ShapeType::Face), nf, "{t} mm open {open}");
    }
}

/// qa's shell matrix against live's oracle (live "spec: core SHELL-WALLS /
/// SHELL-FILLETED-BOX", cases 22–24, 27, 28): 80 x 50 x 10 mm plates with a
/// centred Ø20 hole and the top face filleted R, shelled t > R with the top
/// removed; v0.4.8 lost walls in every one (#22 6305.5 vs 9559.7). Within
/// 0.55·R mm³ (R1 −0.47, R2 −0.96 in every case): live's volumes here are
/// REST mass properties at LOW precision, off by the same order (+0.28 /
/// +0.61 mm³ on a 40 × 30 × 20 block with R2 / R4 top fillets, behaviours
/// "core (2026-10-27)"); its corners are the exact mitre OCCT builds
/// (blend `top_edge_fillets_mitre_at_sharp_corners_as_live`).
#[test]
fn shell_matrix_cases_with_a_hole_keep_their_walls() {
    let _ = set_working_scale(1000.0);
    let mm = 1e-3;
    for (r, t, want) in [(1.0, 1.5, 9559.7209), (1.0, 2.5, 15158.7320), (1.0, 4.0, 22340.1910), (2.0, 4.0, 22133.4210)] {
        let mut s = cut(&bx([0.0; 3], [80.0 * mm, 50.0 * mm, 10.0 * mm]), &cyl_z(40.0 * mm, 25.0 * mm, -mm, 10.0 * mm, 12.0 * mm)).unwrap().shape;
        let top = edges_where(&s, |i| (i.start.z - 10.0 * mm).abs() < 1e-9 && (i.end.z - 10.0 * mm).abs() < 1e-9);
        s = fillet_checked(&s, &top, &[r * mm]).unwrap().shape;
        let faces = faces_where(&s, |c| c.z > 10.0 * mm - 1e-9);
        let out = shell_solid(&s, &faces, t * mm, ShellSide::Inside, ShellMethod::Auto).unwrap_or_else(|e| panic!("R{r} t{t}: {e}")).shape;
        let v = vol(&out) * 1e9;
        eprintln!("R{r} t{t}: {v:.4} mm³ (live {want}) {} faces", out.count(ShapeType::Face));
        assert!(out.is_valid(), "R{r} t{t}");
        assert!((v - want).abs() < 0.55 * r, "R{r} t{t}: {v} vs {want}");
    }
}

/// Live's rule for blind holes (behaviours "core (2026-10-27 b)", qa5 P1-5's
/// 75.554 × 20.245 × 15 block, Ø6.35 holes from the top, top removed): the
/// shell fails as soon as the hole's lowest flat level (a drilled tip's
/// shoulder or a flat bottom) is less than 2t above the floor.
#[test]
fn shell_fails_when_a_blind_holes_bottom_is_within_2t_of_the_floor() {
    let _ = set_working_scale(1000.0);
    let mm = 1e-3;
    let r = 3.175 * mm;
    let tip = r / 59f64.to_radians().tan();
    let part = |depth: f64, drilled: bool| {
        let mut s = bx([0.0; 3], [75.554 * mm, 20.245 * mm, 15.0 * mm]);
        for y in [6.0, 14.245] {
            let z = (15.0 - depth) * mm;
            let mut tool = cyl_z(15.0 * mm, y * mm, z, r, 16.0 * mm - z);
            if drilled {
                let cone = make_cone(&Plane::from_normal(DVec3::new(15.0 * mm, y * mm, z - tip), DVec3::Z), 0.0, r, tip, std::f64::consts::TAU).unwrap();
                tool = fuse(&tool, &cone).unwrap().shape;
            }
            s = cut(&s, &tool).unwrap().shape;
        }
        s
    };
    for (depth, drilled, t, ok) in [(10.0, false, 2.5, true), (10.5, false, 2.5, false), (12.0, false, 1.0, true), (10.0, true, 2.5, true), (10.5, true, 2.5, false), (12.0, true, 2.5, false)] {
        let s = part(depth, drilled);
        let top = faces_where(&s, |c| c.z > 15.0 * mm - 1e-9);
        let out = shell_solid(&s, &top, t * mm, ShellSide::Inside, ShellMethod::Auto);
        assert_eq!(out.is_ok(), ok, "depth {depth} drilled {drilled} t {t}: {:?}", out.as_ref().map(|o| vol(&o.shape) * 1e9).map_err(|e| e.to_string()));
        if let Ok(o) = out {
            assert!(o.shape.is_valid(), "depth {depth} drilled {drilled} t {t}");
        }
    }
}

/// SHELL-SLOW: a chamfer round the top over filleted corners makes cones,
/// which sent the whole part to slabs (here ~2.3 s, regions ~0.2 s; wf-block
/// keeps slabs for its hole, see by_regions). The regions path builds them
/// with the slabs' volumes; t below and above the fillets' radius.
#[test]
fn shell_over_chamfered_fillet_corners_by_regions() {
    let _ = set_working_scale(1000.0);
    let mm = 1e-3;
    let (a, b, h) = (40.0 * mm, 20.0 * mm, 10.0 * mm);
    let mut s = bx([0.0; 3], [a, b, h]);
    let v = edges_where(&s, |i| (i.start.z - i.end.z).abs() > 1e-9);
    s = fillet_checked(&s, &v, &[2.0 * mm]).unwrap().shape;
    let t = edges_where(&s, |i| (i.start.z - h).abs() < 1e-9 && (i.end.z - h).abs() < 1e-9);
    s = chamfer_checked(&s, &t, ChamferSpec::Equal(1.0 * mm), &[]).unwrap().shape;
    let faces = faces_where(&s, |c| c.z > h - 1e-9);
    assert_eq!(faces.len(), 1);
    // Faces: the slabs split each inner offset cone in two at 1 mm (39); one
    // offset face per face here.
    for (th, nf) in [(1.0, 35), (2.5, 27)] {
        let auto = shell_solid(&s, &faces, th * mm, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
        assert_eq!(last_shell_path(), "regions", "{th} mm");
        let slabs = shell_solid(&s, &faces, th * mm, ShellSide::Inside, ShellMethod::Slabs).unwrap().shape;
        assert!(auto.is_valid());
        let (va, vs) = (vol(&auto) * 1e9, vol(&slabs) * 1e9);
        assert!((va - vs).abs() < 1e-6, "{th} mm: {va} vs slabs {vs}");
        assert_eq!(auto.count(ShapeType::Face), nf, "{th} mm");
    }
}

/// SHELL-SLOW: a hole whose offset tube crosses a top chamfer's offset plane
/// (not the side wall's): the regions path's wall is exact, 3479.07658 mm³
/// (by sections: the offset box less the tube, the chamfer's offset y = z −
/// 8.586 above z 8.586). Cutting the tube from the planes' polytope came out
/// 3479.08807, so slabs took such parts (wf-block: ~3 s).
#[test]
fn shell_of_a_hole_by_a_chamfer_is_exact() {
    let _ = set_working_scale(1000.0);
    let mm = 1e-3;
    let (a, b, h) = (75.554 * mm, 20.245 * mm, 10.0 * mm);
    let mut s = bx([0.0; 3], [a, b, h]);
    let t = edges_where(&s, |i| (i.start.z - h).abs() < 1e-9 && (i.end.z - h).abs() < 1e-9);
    s = chamfer_checked(&s, &t, ChamferSpec::Equal(1.0 * mm), &[]).unwrap().shape;
    let c = make_cylinder(&Plane::from_normal(DVec3::new(15.0 * mm, 6.0 * mm, -mm), DVec3::Z), 3.175 * mm, 12.0 * mm, std::f64::consts::TAU).unwrap();
    s = cut(&s, &c).unwrap().shape;
    let faces = faces_where(&s, |c| c.z > h - 1e-9);
    let r = shell_solid(&s, &faces, mm, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    assert_eq!(last_shell_path(), "regions");
    assert!(r.is_valid());
    assert!((vol(&r) * 1e9 - 3479.07658).abs() < 1e-3, "{}", vol(&r) * 1e9);
    assert_eq!(r.count(ShapeType::Face), 21);
}

/// qa GUARD-SEGV-MALLOC-DEADLOCK: Shell and Draft leave their input as it was
/// (OCCT's offset, Booleans and draft change their input in place: added
/// curves on faces, raised tolerances; on a body the model keeps, and a budget
/// or guard jump halfway through left it damaged for every later op). The
/// input's BRep, curves and tolerances included, is the same afterwards.
#[test]
fn shell_and_draft_leave_their_input_as_it_was() {
    let _ = set_working_scale(1000.0);
    let mm = 1e-3;
    let mut s = cut(&bx([0.0; 3], [80.0 * mm, 50.0 * mm, 10.0 * mm]), &cyl_z(40.0 * mm, 25.0 * mm, -mm, 10.0 * mm, 12.0 * mm)).unwrap().shape;
    let t = edges_where(&s, |i| (i.start.z - 10.0 * mm).abs() < 1e-9 && (i.end.z - 10.0 * mm).abs() < 1e-9);
    s = fillet_checked(&s, &t, &[2.0 * mm]).unwrap().shape;
    let before = s.to_brep_bytes().unwrap();
    let top = faces_where(&s, |c| c.z > 10.0 * mm - 1e-9);
    for th in [1.5, 2.5] {
        for m in [ShellMethod::Auto, ShellMethod::Offset, ShellMethod::Slabs] {
            let _ = shell_solid(&s, &top, th * mm, ShellSide::Inside, m);
            assert!(s.to_brep_bytes().unwrap() == before, "shell {th} mm {m:?} changed its input");
        }
    }
    let sides = faces_where(&s, |c| (c.x.abs() < 1e-9 || (c.x - 80.0 * mm).abs() < 1e-9) && c.z < 9.0 * mm);
    assert_eq!(sides.len(), 2);
    let _ = draft(&s, &sides, DVec3::Z, &Plane::xy(), 3f64.to_radians());
    assert!(s.to_brep_bytes().unwrap() == before, "draft changed its input");
}

/// The same for every op that takes a body the model keeps: none may change
/// it (a jump halfway through such an edit corrupts the body for good). Each
/// op on a fresh part.
#[test]
fn ops_leave_their_input_as_it_was() {
    let _ = set_working_scale(1000.0);
    let mm = 1e-3;
    let part = || {
        let s = cut(&bx([0.0; 3], [80.0 * mm, 50.0 * mm, 10.0 * mm]), &cyl_z(40.0 * mm, 25.0 * mm, -mm, 10.0 * mm, 12.0 * mm)).unwrap().shape;
        let t = edges_where(&s, |i| (i.start.z - 10.0 * mm).abs() < 1e-9 && (i.end.z - 10.0 * mm).abs() < 1e-9);
        fillet_checked(&s, &t, &[2.0 * mm]).unwrap().shape
    };
    let tool = bx([60.0 * mm, 10.0 * mm, 5.0 * mm], [100.0 * mm, 40.0 * mm, 20.0 * mm]);
    let circle = |z: f64| make_circle(DVec3::new(20.0 * mm, 25.0 * mm, z), DVec3::Z, 3.0 * mm).unwrap();
    let profile = make_face_from_wire(&make_wire(&[circle(30.0 * mm)]).unwrap(), true).unwrap();
    let plane = Plane::from_normal(DVec3::new(0.0, 0.0, 5.0 * mm), DVec3::Z);
    type Op<'a> = (&'a str, Box<dyn Fn(&Shape) + 'a>);
    let ops: Vec<Op> = vec![
        ("fuse", Box::new(|s| drop(fuse(s, &tool)))),
        ("cut", Box::new(|s| drop(cut(s, &tool)))),
        ("common", Box::new(|s| drop(common(s, &tool)))),
        ("boolean", Box::new(|s| drop(boolean(BooleanOp::Fuse, std::slice::from_ref(s), std::slice::from_ref(&tool), &BooleanOptions::default())))),
        ("split_by_plane", Box::new(|s| drop(split_by_plane(s, &plane)))),
        ("section_plane", Box::new(|s| drop(section_plane(s, &plane)))),
        ("unify_same_domain", Box::new(|s| drop(unify_same_domain(s)))),
        ("fillet_checked", Box::new(|s| drop(fillet_checked(s, &edges_where(s, |i| i.start.z.abs() < 1e-9 && i.end.z.abs() < 1e-9), &[1.0 * mm])))),
        ("chamfer_checked", Box::new(|s| drop(chamfer_checked(s, &edges_where(s, |i| i.start.z.abs() < 1e-9 && i.end.z.abs() < 1e-9), ChamferSpec::Equal(1.0 * mm), &[])))),
        ("draft", Box::new(|s| drop(draft(s, &faces_where(s, |c| (c.x.abs() < 1e-9 || (c.x - 80.0 * mm).abs() < 1e-9) && c.z < 9.0 * mm), DVec3::Z, &Plane::xy(), 3f64.to_radians())))),
        ("draft_parting_curve", Box::new(|s| {
            let sides = faces_where(s, |c| (c.x.abs() < 1e-9 || (c.x - 80.0 * mm).abs() < 1e-9) && c.z < 9.0 * mm);
            let parting = edges_where(s, |i| (i.start.z - 5.0 * mm).abs() < 1e-9 && (i.end.z - 5.0 * mm).abs() < 1e-9);
            drop(draft_parting_curve(s, &sides, &parting, DVec3::Z, &vec![3f64.to_radians(); sides.len()]))
        })),
        ("draft_wedges", Box::new(|s| drop(draft_wedges(s, &faces_where(s, |c| (c.x.abs() < 1e-9 || (c.x - 80.0 * mm).abs() < 1e-9) && c.z < 9.0 * mm), DVec3::Z, &Plane::xy(), 3f64.to_radians())))),
        ("delete_faces", Box::new(|s| drop(delete_faces(s, &faces_where(s, |c| c.z > 8.0 * mm && c.z < 10.0 * mm - 1e-9))))),
        ("offset_faces", Box::new(|s| drop(offset_faces(s, &faces_where(s, |c| c.z > 10.0 * mm - 1e-9), 1.0 * mm)))),
        ("offset_shape", Box::new(|s| drop(offset_shape(s, 0.5 * mm, JoinType::Arc)))),
        ("shell", Box::new(|s| drop(shell(s, &faces_where(s, |c| c.z > 10.0 * mm - 1e-9), 1.0 * mm, ShellSide::Inside, JoinType::Arc)))),
        ("shell_solid", Box::new(|s| drop(shell_solid(s, &faces_where(s, |c| c.z > 10.0 * mm - 1e-9), 1.0 * mm, ShellSide::Inside, ShellMethod::Auto)))),
        ("extrude_up_to", Box::new(|s| drop(extrude_up_to(&profile, -DVec3::Z, s, 0.0)))),
        ("project_curves", Box::new(|s| drop(project_curves(&circle(30.0 * mm), s, Some(-DVec3::Z))))),
        ("imprint", Box::new(|s| drop(imprint(s, &[circle(10.0 * mm)])))),
    ];
    let mut changed = Vec::new();
    for (what, op) in &ops {
        let s = part();
        let before = s.to_brep_bytes().unwrap();
        op(&s);
        if s.to_brep_bytes().unwrap() != before {
            changed.push(*what);
        }
    }
    assert!(changed.is_empty(), "changed their input: {changed:?}");
}

/// Solids bounded by planes: the direct wall (ShellMethod::Planes) is the slabs' wall: volume, counts and each input
/// face's images; where offsets would meet (a 3 mm wall between pockets, shelled 2 mm) it declines.
#[test]
fn planes_and_slabs_agree() {
    let unified = |s: Shape| unify_same_domain(&s).unwrap().shape;
    let l_block = unified(fuse(&bx([0.0; 3], [40.0, 20.0, 10.0]), &bx([0.0, 0.0, 0.0], [10.0, 40.0, 10.0])).unwrap().shape);
    let pocket = unified(cut(&bx([0.0; 3], [60.0, 40.0, 20.0]), &bx([20.0, 10.0, 10.0], [40.0, 30.0, 21.0])).unwrap().shape);
    let stepped = unified(fuse(&bx([0.0; 3], [60.0, 40.0, 10.0]), &bx([0.0, 0.0, 0.0], [30.0, 40.0, 20.0])).unwrap().shape);
    let pockets = unified(cut(&cut(&bx([0.0; 3], [60.0, 40.0, 20.0]), &bx([5.0, 5.0, 5.0], [28.5, 35.0, 21.0])).unwrap().shape, &bx([31.5, 5.0, 5.0], [55.0, 35.0, 21.0])).unwrap().shape);
    let bottom = |s: &Shape| faces_where(s, |c| c.z.abs() < 1e-9);
    let cases: Vec<(&str, Shape, Vec<Shape>, f64)> = vec![
        ("L, top removed", l_block.clone(), top(&l_block, 10.0), 2.0),
        ("pocket, bottom removed", pocket.clone(), bottom(&pocket), 2.0),
        ("stepped, bottom removed", stepped.clone(), bottom(&stepped), 1.5),
    ];
    let images = |r: &OpResult, s: &Shape| -> Vec<(usize, usize)> {
        (0..s.faces().len()).map(|i| (r.history.modified(0, ShapeType::Face, i as u32).len(), r.history.generated(0, ShapeType::Face, i as u32).len())).collect()
    };
    for (name, s, rm, t) in cases {
        let p = shell_solid(&s, &rm, t, ShellSide::Inside, ShellMethod::Planes).unwrap_or_else(|e| panic!("{name}: planes declined: {e}"));
        let q = shell_solid(&s, &rm, t, ShellSide::Inside, ShellMethod::Slabs).unwrap();
        assert!(p.shape.is_valid(), "{name}");
        assert!(close(vol(&p.shape), vol(&q.shape)), "{name}: {} vs slabs {}", vol(&p.shape), vol(&q.shape));
        for k in [ShapeType::Face, ShapeType::Edge, ShapeType::Vertex] {
            assert_eq!(p.shape.count(k), q.shape.count(k), "{name}: {k:?}");
        }
        assert_eq!(images(&p, &s), images(&q, &s), "{name}: each face's images (modified, generated)");
    }
    // A pocket's floor corners (all three edges concave) mitred, as live 1747: 13472 mm³, 21 faces, all planes.
    let w = shell_solid(&pocket, &bottom(&pocket), 2.0, ShellSide::Inside, ShellMethod::Planes).unwrap().shape;
    assert!((vol(&w) - 13472.0).abs() < 1e-6 && w.count(ShapeType::Face) == 21, "{} mm³, {} faces", vol(&w), w.count(ShapeType::Face));
    let rm = top(&pockets, 20.0);
    assert!(shell_solid(&pockets, &rm, 2.0, ShellSide::Inside, ShellMethod::Planes).is_err(), "offsets meeting across the 3 mm wall");
    // Both tops of the step removed: the step's riser hangs over the cavity, its foot past the removed step face.
    let rm = faces_where(&stepped, |c| ((c.z - 10.0).abs() < 1e-9 && c.x > 30.0) || (c.z - 20.0).abs() < 1e-9);
    assert!(shell_solid(&stepped, &rm, 1.5, ShellSide::Inside, ShellMethod::Planes).is_err(), "a rim past its removed face");
    // (Quadrics: the riser's wall's foot a face of its own, facing the cavity, as OCCT's offset.)
    let q = shell_solid(&stepped, &rm, 1.5, ShellSide::Inside, ShellMethod::Quadrics).expect("a rim past its removed face (quadrics)").shape;
    let o = shell_solid(&stepped, &rm, 1.5, ShellSide::Inside, ShellMethod::Offset).unwrap().shape;
    assert!(q.is_valid() && close(vol(&q), vol(&o)) && q.count(ShapeType::Face) == o.count(ShapeType::Face), "{} vs {} mm³", vol(&q), vol(&o));
    let rm = top(&pockets, 20.0);
    assert!(shell_solid(&pockets, &rm, 2.0, ShellSide::Inside, ShellMethod::Quadrics).is_err(), "offsets meeting across the 3 mm wall (quadrics)");
}

/// A shell case: name, part, faces removed, thickness.
type Case = (&'static str, Shape, Vec<Shape>, f64);

/// Solids of planes, cylinders and cones: the direct wall (ShellMethod::Quadrics) against the slabs'.
#[test]
fn quadrics_and_slabs_agree() {
    let unified = |s: Shape| unify_same_domain(&s).unwrap().shape;
    let plate_hole = unified(cut(&bx([0.0; 3], [100.0, 40.0, 12.0]), &cyl_z(50.0, 20.0, -1.0, 5.0, 14.0)).unwrap().shape);
    let filleted = block(true, false);
    let l_block = unified(fuse(&bx([0.0; 3], [40.0, 20.0, 10.0]), &bx([0.0, 0.0, 0.0], [10.0, 40.0, 10.0])).unwrap().shape);
    let inner = edges_where(&l_block, |i| (i.start.z - i.end.z).abs() > 1e-6 && (i.start.x - 10.0).abs() < 1e-9 && (i.start.y - 20.0).abs() < 1e-9);
    let l_fillet = fillet(&l_block, &inner, 4.0).unwrap().shape;
    let sunk = {
        let p = unified(cut(&bx([0.0; 3], [60.0, 40.0, 12.0]), &cyl_z(30.0, 20.0, -1.0, 4.0, 14.0)).unwrap().shape);
        let rim = edges_where(&p, |i| i.start.z > 11.99 && i.end.z > 11.99 && i.start.distance(DVec3::new(30.0, 20.0, 12.0)) < 4.1);
        chamfer(&p, &rim, ChamferSpec::Equal(1.5), &[]).unwrap().shape
    };
    let bottom = |s: &Shape| faces_where(s, |c| c.z.abs() < 1e-9);
    // SHELL-SLOW's plate: 80 × 50 × 10, a Ø20 hole, R2 vertical outer fillets (t 1.5: the fillets stay; t 3: they collapse).
    let qa_plate = {
        let p = unified(cut(&bx([0.0; 3], [80.0, 50.0, 10.0]), &cyl_z(40.0, 25.0, -1.0, 10.0, 12.0)).unwrap().shape);
        let v = edges_where(&p, |i| (i.start.z - i.end.z).abs() > 1e-6 && matches!(i.curve, Curve::Line { .. }) && (i.start.x.abs() < 1e-9 || (i.start.x - 80.0).abs() < 1e-9));
        fillet(&p, &v, 2.0).unwrap().shape
    };
    // Chamfers on two top edges meeting at a corner: below their mitre a vertex of four faces (both chamfers, both
    // sides), whose offsets meet in a point. (The slabs' corner filler imprints an edge on each side face there, at
    // (0, 0.707, 7.293) and (0.707, 0, 7.293): two edges and two vertices more than ours, whose outside is the part's.)
    let chamfered = {
        let p = bx([0.0; 3], [40.0, 20.0, 10.0]);
        let es = edges_where(&p, |i| i.start.z > 9.99 && i.end.z > 9.99 && (i.start.y.abs() < 1e-9 && i.end.y.abs() < 1e-9 || i.start.x.abs() < 1e-9 && i.end.x.abs() < 1e-9));
        let p = chamfer(&p, &es, ChamferSpec::Equal(2.0), &[]).unwrap().shape;
        unified(cut(&p, &bx([15.0, 5.0, 4.0], [25.0, 15.0, 11.0])).unwrap().shape)
    };
    // A block with a blind Ø10 hole 10 deep from the top (its floor edge concave).
    let blind = unified(cut(&bx([0.0; 3], [60.0, 40.0, 20.0]), &cyl_z(30.0, 20.0, 10.0, 5.0, 11.0)).unwrap().shape);
    let (tub, round_pocket, mixed) = (tub(), round_pocket(), mixed_corner());
    // A block whose top is a vault (an R50 cylinder along x, 15 mm high in the middle); a slot cut in its floor.
    let vault = {
        let c = make_cylinder(&Plane::from_normal(DVec3::new(-1.0, 10.0, -35.0), DVec3::X), 50.0, 42.0, std::f64::consts::TAU).unwrap();
        let p = common(&bx([0.0; 3], [40.0, 20.0, 20.0]), &c).unwrap().shape;
        unified(cut(&p, &bx([10.0, 8.0, -1.0], [30.0, 12.0, 4.0])).unwrap().shape)
    };
    // (The countersunk plate: the slabs' offset cone has its seam opposite the offset hole's, splitting the circle
    // they share in two (one more shown edge, two more vertices); ours keep the faces' frames, the circle whole, its
    // corners only shown, as live's.)
    let cases: Vec<Case> = vec![
        ("plate with a hole, top removed", plate_hole.clone(), top(&plate_hole, 12.0), 2.0),
        ("plate with a hole, bottom removed", plate_hole.clone(), bottom(&plate_hole), 2.0),
        ("filleted block, top removed", filleted.clone(), top(&filleted, 10.0), 1.0),
        ("L with a filleted inner corner, top removed", l_fillet.clone(), top(&l_fillet, 10.0), 2.0),
        ("countersunk plate, bottom removed", sunk.clone(), bottom(&sunk), 2.0),
        ("two chamfers meeting (a vertex of four faces), bottom removed", chamfered.clone(), bottom(&chamfered), 1.0),
        ("a blind hole, bottom removed (a concave cylinder-plane edge)", blind.clone(), bottom(&blind), 2.0),
        ("rounded bottom corners (spheres), top removed", tub.clone(), top(&tub, 10.0), 1.0),
        ("a rounded pocket (tori at its floor corners), bottom removed", round_pocket.clone(), bottom(&round_pocket), 1.0),
        ("a free-form corner (R2 / R3 / R4 at one vertex), top removed", mixed.clone(), top(&mixed, 10.0), 1.0),
        ("a vaulted top removed (a curved opening)", vault.clone(), faces_where(&vault, |c| c.z > 12.0), 1.0),
        ("a hole's wall removed (a closed curved opening)", plate_hole.clone(), plate_hole.faces().into_iter().filter(|f| matches!(f.face_surface(), Ok(Surface::Cylinder { .. }))).collect(), 2.0),
        ("qa plate R2, top removed, 1.5", qa_plate.clone(), top(&qa_plate, 10.0), 1.5),
        ("qa plate R2, top removed, 3 (the fillets collapse)", qa_plate.clone(), top(&qa_plate, 10.0), 3.0),
    ];
    let images = |r: &OpResult, s: &Shape| -> Vec<(usize, usize)> {
        (0..s.faces().len()).map(|i| (r.history.modified(0, ShapeType::Face, i as u32).len(), r.history.generated(0, ShapeType::Face, i as u32).len())).collect()
    };
    let mut report = String::new();
    let shown = |x: &Shape| {
        let st = x.shown_topology().unwrap();
        [x.count(ShapeType::Face), st.edges.iter().filter(|b| **b).count(), st.vertices.iter().filter(|b| **b).count()]
    };
    for (name, s, rm, t) in cases {
        let q = shell_solid(&s, &rm, t, ShellSide::Inside, ShellMethod::Slabs).unwrap();
        match shell_solid(&s, &rm, t, ShellSide::Inside, ShellMethod::Quadrics) {
            Err(e) => report += &format!("{name}: quadrics declined: {e}\n"),
            Ok(p) => {
                let counts = shown;
                let (a, b) = (shown(&p.shape), shown(&q.shape));
                // The slabs over-split (a seam opposite another's, an edge imprinted by a corner filler, an offset face
                // left in pieces where their union isn't unified, which depends on the process's working scale): ours
                // may have fewer shown edges and vertices and fewer generated faces, never more, and the same faces.
                let (ia, ib) = (images(&p, &s), images(&q, &s));
                let images_ok = ia.iter().zip(&ib).all(|(x, y)| x.0 == y.0 && x.1 <= y.1);
                let counts_ok = a[0] <= b[0] && a[1] <= b[1] && a[2] <= b[2];
                if !p.shape.is_valid() || !close(vol(&p.shape), vol(&q.shape)) || !counts_ok || !images_ok {
                    report += &format!("{name}: quadrics {} {:?} vs slabs {} {:?}; images {:?} vs {:?}\n", vol(&p.shape), counts(&p.shape), vol(&q.shape), counts(&q.shape), images(&p, &s), images(&q, &s));
                    let mine: Vec<DVec3> = p.shape.vertices().iter().map(|v| v.vertex_point().unwrap()).collect();
                    for v in q.shape.vertices() {
                        let x = v.vertex_point().unwrap();
                        if mine.iter().all(|m| m.distance(x) > 1e-6) {
                            eprintln!("  slabs' extra vertex at {x:.4?}");
                        }
                    }
                }
            }
        }
    }
    assert!(report.is_empty(), "{report}");
}

/// SHELL-SLOW's plate (80 × 50 × 10, a Ø20 hole, R2 vertical outer fillets): the automatic path and its time.
#[test]
#[ignore = "T2 probe"]
fn qa_plate_shell_path() {
    let p = unify_same_domain(&cut(&bx([0.0; 3], [80.0, 50.0, 10.0]), &cyl_z(40.0, 25.0, -1.0, 10.0, 12.0)).unwrap().shape).unwrap().shape;
    let v = edges_where(&p, |i| (i.start.z - i.end.z).abs() > 1e-6 && matches!(i.curve, Curve::Line { .. }) && (i.start.x.abs() < 1e-9 || (i.start.x - 80.0).abs() < 1e-9));
    let p = fillet(&p, &v, 2.0).unwrap().shape;
    for t in [1.5, 2.5, 3.0] {
        let t0 = std::time::Instant::now();
        let r = shell_solid(&p, &top(&p, 10.0), t, ShellSide::Inside, ShellMethod::Auto).map(|r| vol(&r.shape));
        println!("qa plate t {t}: {r:?} by {} in {:.0} ms", last_shell_path(), t0.elapsed().as_secs_f64() * 1e3);
    }
}

/// The shell corpus's cases (~/agents/bool-corpora/shellcorpus on the vibe hosts: cases/<name>.brep + .txt as
/// NOSHAPE_DUMP_OPS writes them; those listed in its `taken`, else all), each shelled with and without the direct walls,
/// best of 3: one line each way. The run without them is a process of its own: its settings hold for a whole process, and
/// the nightly's other Shells beside it failed by them.
/// `tools/tiers/perf.sh -p noshape-kernel --test all -- shell::shell_corpus_time --ignored --nocapture --test-threads=1`
#[test]
#[ignore = "T2 bench: needs ~/agents/bool-corpora/shellcorpus"]
fn shell_corpus_time() {
    const SLABS: &str = "NOSHAPE_TEST_SHELL_SLABS";
    let dir = std::path::PathBuf::from(format!("{}/agents/bool-corpora/shellcorpus", std::env::var("HOME").unwrap_or_default()));
    let names: Vec<String> = match std::fs::read_to_string(dir.join("taken")) {
        Ok(t) => t.lines().map(str::to_string).filter(|l| !l.is_empty()).collect(),
        Err(_) => {
            let mut v: Vec<String> = std::fs::read_dir(dir.join("cases")).expect("cases").filter_map(|e| e.ok()?.path().file_stem().map(|x| x.to_string_lossy().to_string())).collect();
            v.sort();
            v.dedup();
            v
        }
    };
    let run = || {
        let (mut total, mut vols) = (0.0, Vec::new());
        for n in &names {
            let body = read_brep(&dir.join(format!("cases/{n}.brep"))).unwrap();
            let txt = std::fs::read_to_string(dir.join(format!("cases/{n}.txt"))).unwrap();
            let faces = body.faces();
            let picked: Vec<Shape> = txt.lines().filter_map(|l| l.strip_prefix("face ")).filter_map(|i| faces.get(i.trim().parse::<usize>().ok()?).cloned()).collect();
            let w: Vec<&str> = txt.lines().last().unwrap().split_whitespace().collect();
            let t: f64 = w[2].parse().unwrap();
            let side = if w[4] == "1" { ShellSide::Outside } else { ShellSide::Inside };
            let mut best = f64::MAX;
            let mut v = 0.0;
            for _ in 0..3 {
                let t0 = std::time::Instant::now();
                v = shell_solid(&body, &picked, t, side, ShellMethod::Auto).map(|r| vol(&r.shape)).unwrap_or(f64::NAN);
                best = best.min(t0.elapsed().as_secs_f64() * 1e3);
            }
            total += best;
            vols.push(v);
        }
        (total, vols)
    };
    let (ms, vols) = run();
    if std::env::var_os(SLABS).is_some() {
        println!("{SLABS} {ms} {}", vols.iter().map(f64::to_string).collect::<Vec<_>>().join(" "));
        return;
    }
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["shell::shell_corpus_time", "--exact", "--ignored", "--nocapture"])
        .envs([(SLABS, "1"), ("NOSHAPE_SHELL_NO_QUADRICS", "1"), ("NOSHAPE_SHELL_NO_PLANES", "1")])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}: {}", out.status, String::from_utf8_lossy(&out.stderr));
    let text = String::from_utf8_lossy(&out.stdout);
    let line = text.lines().find_map(|l| l.split_once(SLABS)).expect("the slabs' line").1;
    let slabs: Vec<f64> = line.split_whitespace().map(|x| x.parse().unwrap()).collect();
    let same = slabs.len() == vols.len() + 1 && slabs[1..].iter().zip(&vols).all(|(a, b)| (a - b).abs() <= 1e-9 * a.abs().max(1e-12) || a.is_nan() && b.is_nan());
    println!("shell corpus: {} cases taken; slabs {:.1} ms, direct {ms:.1} ms (best of 3 each); volumes {}", names.len(), slabs[0], if same { "the same" } else { "DIFFER" });
}

/// Parasolid refuses to shell a solid with a void, a box or a cylinder void in a plain block alike (live 1757: "Could
/// not shell part with selections."); without the void the block shells.
#[test]
fn a_solid_with_a_void_doesnt_shell() {
    let block = bx([0.0; 3], [60.0, 40.0, 20.0]);
    for void in [bx([20.0, 10.0, 5.0], [40.0, 30.0, 15.0]), cyl_z(30.0, 20.0, 5.0, 5.0, 10.0)] {
        let s = cut(&block, &void).unwrap().shape;
        assert_eq!(s.solids()[0].count(ShapeType::Shell), 2);
        for m in [ShellMethod::Auto, ShellMethod::Quadrics, ShellMethod::Slabs] {
            assert!(shell_solid(&s, &top(&s, 20.0), 1.0, ShellSide::Inside, m).is_err(), "{m:?}");
        }
    }
    assert!(close(vol(&shell_solid(&block, &top(&block, 20.0), 1.0, ShellSide::Inside, ShellMethod::Auto).unwrap().shape), 60.0 * 40.0 * 20.0 - 58.0 * 38.0 * 19.0));
}

/// A removed fillet as the opening (live 1752): Parasolid ends the walls next to it in flat rims normal to them,
/// 2175.269908 mm³ and 16 faces; the direct construction makes them (5 ms; the slabs took it before).
#[test]
fn a_removed_fillet_opening_is_lives() {
    let b = bx([0.0; 3], [40.0, 20.0, 10.0]);
    let e = edges_where(&b, |i| i.start.y.abs() < 1e-9 && i.end.y.abs() < 1e-9 && i.start.z > 9.99 && i.end.z > 9.99);
    assert_eq!(e.len(), 1);
    let s = fillet(&b, &e, 5.0).unwrap().shape;
    let rm: Vec<Shape> = s.faces().into_iter().filter(|f| !matches!(f.face_surface(), Ok(Surface::Plane { .. }))).collect();
    assert_eq!(rm.len(), 1);
    for method in [ShellMethod::Quadrics, ShellMethod::Auto] {
        let r = shell_solid(&s, &rm, 1.0, ShellSide::Inside, method).unwrap();
        assert!(r.shape.is_valid());
        let v = vol(&r.shape);
        assert!((v - 2175.269908169872).abs() < 1e-4, "{method:?}: {v}");
        assert_eq!(r.shape.count(ShapeType::Face), 16, "{method:?}");
    }
}

/// Outwards by a face its neighbours run into smoothly, a filleted edge's, the wall ends in a flat rim from that edge
/// out, past the opening (live: the box with rounded uprights 7001.2182 mm³ and 38 faces); the slabs cut it off in the
/// opening's plane, 5 % short. The others' volumes are worked out by hand from the same rule.
#[test]
fn an_outward_wall_goes_on_past_a_smooth_opening_as_live() {
    let r = 0.003;
    let b = bx([0.0; 3], [0.06, 0.04, 0.02]);
    let uprights = edges_where(&b, |i| (i.start.z - i.end.z).abs() > 0.01);
    let low = |s: &Shape| edges_where(s, |i| i.start.z.abs() < 1e-9 && i.end.z.abs() < 1e-9);
    let round = fillet(&b, &uprights, r).unwrap().shape;
    let round = fillet(&round, &low(&round), r).unwrap().shape;
    let plain = fillet(&b, &low(&b), r).unwrap().shape;
    let c = make_cylinder(&Plane::from_normal(DVec3::ZERO, DVec3::Z), 0.014, 0.04, std::f64::consts::TAU).unwrap();
    let tub = fillet(&c, &low(&c), r).unwrap().shape;
    let (bottom, top, side) = (|c: DVec3| c.z.abs() < 1e-9, |c: DVec3| (c.z - 0.02).abs() < 1e-9, |c: DVec3| c.x.abs() < 1e-9);
    let check = |name: &str, s: &Shape, rm: &[Shape], want: f64, faces: usize| {
        let r = shell_solid(s, rm, 0.001, ShellSide::Outside, ShellMethod::Auto).unwrap().shape;
        assert!(r.is_valid(), "{name}");
        let v = vol(&r) * 1e9;
        assert!((v - want).abs() < 1e-2, "{name}: {v}");
        assert_eq!(r.count(ShapeType::Face), faces, "{name}");
    };
    check("round box, bottom", &round, &faces_where(&round, bottom), 7001.2198, 38);
    check("round box, bottom and top", &round, &faces_where(&round, |c| bottom(c) || top(c)), 4410.9527, 37);
    check("round box, bottom and a side", &round, &faces_where(&round, |c| bottom(c) || side(c)), 6389.2198, 40);
    check("box, bottom", &plain, &faces_where(&plain, bottom), 7138.2781, 22);
    check("cylinder, bottom", &tub, &faces_where(&tub, bottom), 4535.2597, 7);
}

/// The same by a side of a block whose top's edges are rounded, whichever of the four it is: 26 mm of plain walls, the
/// opened side's left off, and the rounds' 6 mm whole, less the block. (Joining the round's wall from pieces, one arc
/// began a hair short of the whole turn: "parameters out of range" by two of the sides.)
#[test]
fn a_block_with_a_rounded_top_opens_outwards_by_any_side() {
    let b = bx([0.0; 3], [0.04, 0.04, 0.03]);
    let s = fillet(&b, &edges_where(&b, |i| i.start.z > 0.029 && i.end.z > 0.029), 0.005).unwrap().shape;
    let want = 4772.0 + 900.0 + 120.0 * 11.0 * std::f64::consts::FRAC_PI_4 + 4.0 * (144.0 - 250.0 / 3.0);
    let sides: [fn(DVec3) -> bool; 4] = [|c| c.x.abs() < 1e-9, |c| (c.x - 0.04).abs() < 1e-9, |c| c.y.abs() < 1e-9, |c| (c.y - 0.04).abs() < 1e-9];
    for (k, side) in sides.into_iter().enumerate() {
        let r = shell_solid(&s, &faces_where(&s, side), 0.001, ShellSide::Outside, ShellMethod::Auto).unwrap().shape;
        assert!(r.is_valid(), "side {k}");
        let v = vol(&r) * 1e9;
        assert!((v - want).abs() < 1e-2, "side {k}: {v}, not {want}");
        assert_eq!(r.count(ShapeType::Face), 20, "side {k}");
    }
}

/// Outward walls round a part's rounded top edges are full up to their corners. (With each round's own slab the walls at
/// the top's corners were as thin as 0.014 of what was asked, on every such block, and still an Ok.) The volumes by hand.
fn rounded_top_walls(name: &str, s: &Shape, open: fn(DVec3) -> bool, want: f64, faces: usize) {
    full_walls(name, s, ShellSide::Outside, open, want, faces);
}

fn full_walls(name: &str, s: &Shape, side: ShellSide, open: fn(DVec3) -> bool, want: f64, faces: usize) {
    full_walls_of(name, s, side, 0.001, open, want, faces);
}

fn outward_walls(name: &str, s: &Shape, t: f64, open: fn(DVec3) -> bool, want: f64, faces: usize) {
    full_walls_of(name, s, ShellSide::Outside, t, open, want, faces);
}

fn full_walls_of(name: &str, s: &Shape, side: ShellSide, t: f64, open: fn(DVec3) -> bool, want: f64, faces: usize) {
    let open = faces_where(s, open);
    assert_eq!(open.len(), 1, "{name}");
    let r = shell_solid(s, &open, t, side, ShellMethod::Auto).unwrap_or_else(|e| panic!("{name}: {e}")).shape;
    assert!(r.is_valid(), "{name}");
    let (thin, thick, points) = wrong_walls(s, &open, t, &r, 100);
    assert!(points > 1000 && thin.is_empty() && thick.is_empty(), "{name}: {points} points, {} thin {:?}, {} thick", thin.len(), thin.first(), thick.len());
    let v = vol(&r) * 1e9;
    assert!((v - want).abs() < 1e-2, "{name}: {v}, not {want}");
    assert_eq!(r.count(ShapeType::Face), faces, "{name}");
}

/// What a 1 mm wall adds along 1 mm of an edge rounded by `r`, and at a corner of two such edges (mm).
fn round_wall(r: f64) -> (f64, f64) {
    ((2.0 * r + 1.0) * std::f64::consts::FRAC_PI_4, 2.0 / 3.0 * ((r + 1.0).powi(3) - r.powi(3)))
}

fn rounded_top_block(r: f64) -> Shape {
    let b = bx([0.0; 3], [0.04, 0.03, 0.02]);
    fillet(&b, &edges_where(&b, |i| i.start.z > 0.019 && i.end.z > 0.019), r * 1e-3).unwrap().shape
}

fn rounded_top_block_walls(r: f64) {
    let s = rounded_top_block(r);
    let (along, corner) = round_wall(r);
    let rounds = 2.0 * (70.0 - 4.0 * r) * along + 4.0 * corner;
    let top = (40.0 - 2.0 * r) * (30.0 - 2.0 * r);
    let walls = |outline: f64| outline * (21.0 - r) - 1200.0 * (20.0 - r);
    rounded_top_walls(&format!("{r} mm, the side at x 40"), &s, |c| (c.x - 0.04).abs() < 1e-9, walls(41.0 * 32.0) + top + rounds, 20);
    rounded_top_walls(&format!("{r} mm, the side at y 30"), &s, |c| (c.y - 0.03).abs() < 1e-9, walls(42.0 * 31.0) + top + rounds, 20);
    rounded_top_walls(&format!("{r} mm, the top"), &s, |c| (c.z - 0.02).abs() < 1e-9, walls(42.0 * 32.0) + rounds, 22);
}

#[test]
fn a_block_with_3_mm_rounds_has_full_outward_walls() {
    rounded_top_block_walls(3.0);
}

#[test]
fn a_block_with_1_mm_rounds_has_full_outward_walls() {
    rounded_top_block_walls(1.0);
}

/// The L-shaped part's top edges are rounded by 3 mm.
fn rounded_top_ell() -> Shape {
    rounded_ell(3.0)
}

fn rounded_ell(r: f64) -> Shape {
    rounded_outline(&ELL, r)
}

const ELL: [[f64; 2]; 6] = [[0.0, 0.0], [40.0, 0.0], [40.0, 15.0], [15.0, 15.0], [15.0, 30.0], [0.0, 30.0]];

fn plain_ell() -> Shape {
    upright(&ELL)
}

/// 20 mm high on `outline` (mm).
fn upright(outline: &[[f64; 2]]) -> Shape {
    let outline: Vec<DVec3> = outline.iter().map(|[x, y]| DVec3::new(*x, *y, 0.0) * 1e-3).collect();
    extrude(&make_face_from_wire(&make_polyline(&outline, true).unwrap(), true).unwrap(), DVec3::Z * 0.02).unwrap().shape
}

/// The same with its top edges rounded by `r`.
fn rounded_outline(outline: &[[f64; 2]], r: f64) -> Shape {
    let part = upright(outline);
    fillet(&part, &edges_where(&part, |i| i.start.z > 0.019 && i.end.z > 0.019), r * 1e-3).unwrap().shape
}

#[test]
fn an_ell_with_rounds_opens_outwards_by_its_inner_corner() {
    let s = rounded_top_ell();
    let (along, corner) = round_wall(3.0);
    let top = 34.0 * 9.0 + 9.0 * 15.0;
    let walls = |outline: f64| outline * 18.0 - 825.0 * 17.0;
    let rounds = 116.0 * along + 4.0 * corner; // (five corners that turn out, one that turns in)
    rounded_top_walls("the side at y 15", &s, |c| (c.y - 0.015).abs() < 1e-9 && c.x > 0.02, walls(42.0 * 16.0 + 17.0 * 16.0) + top + rounds, 29);
    rounded_top_walls("the side at x 15", &s, |c| (c.x - 0.015).abs() < 1e-9, walls(42.0 * 17.0 + 16.0 * 15.0) + top + rounds, 29);
}

/// The same L with its top edges chamfered by 3 mm. Opened at a side, the filler at the corner that turns in must keep clear
/// of the part's own corner (0.087 mm from it, the two were joined and the body came out 0.95 mm3 too big). Opened at a
/// chamfer that ends at that corner, the walls beside it end in the chamfer's plane, as at the corners that turn out. The
/// volumes are worked out by hand from the walls' sections.
#[test]
fn an_ell_with_chamfers_opens_outwards_by_its_inner_corner() {
    let ell = plain_ell();
    let s = chamfer(&ell, &edges_where(&ell, |i| i.start.z > 0.019 && i.end.z > 0.019), ChamferSpec::Equal(0.003), &[]).unwrap().shape;
    rounded_top_walls("the side at y 0", &s, |c| c.y.abs() < 1e-9, 3727.9285, 27);
    rounded_top_walls("the side at y 15", &s, |c| (c.y - 0.015).abs() < 1e-9 && c.x > 0.02, 4049.1368, 28);
    let slope = |c: DVec3| c.z > 0.0171 && c.z < 0.0199;
    assert_eq!(faces_where(&s, slope).len(), 6);
    rounded_top_walls("the chamfer along y 15", &s, |c| c.z > 0.0171 && c.z < 0.0199 && c.y > 0.0121 && c.y < 0.0149 && c.x > 0.02, 4370.2154, 28);
    rounded_top_walls("the chamfer along x 15", &s, |c| c.z > 0.0171 && c.z < 0.0199 && c.x > 0.0121 && c.x < 0.0149 && c.y > 0.018, 4430.9261, 28);
}

/// An L whose corner that turns in is wider than a right angle, its top edges chamfered or rounded by 1 mm: beside an
/// opening there the filler of the part's corner ran past the walls' planes, and the walls along the chamfers stopped short
/// of the opening. The volumes by hand; live's of the round opened at 1 mm, its walls ending flat there.
#[test]
fn an_ell_with_a_slanted_leg_opens_outwards_by_its_inner_corner() {
    let ell = upright(&[[0.0, 0.0], [40.0, 0.0], [40.0, 15.0], [15.0, 15.0], [6.0, 30.0], [0.0, 30.0]]);
    let top = edges_where(&ell, |i| i.start.z > 0.019 && i.end.z > 0.019);
    let side = |c: DVec3| (c.y - 0.015).abs() < 1e-9 && c.x > 0.02;
    let above = |c: DVec3| c.z > 0.0191 && c.z < 0.0199 && c.y > 0.0141 && c.y < 0.0149 && c.x > 0.02;
    let s = chamfer(&ell, &top, ChamferSpec::Equal(0.001), &[]).unwrap().shape;
    outward_walls("chamfered, the side at y 15", &s, 0.001, side, 3907.0341, 28);
    outward_walls("chamfered, the chamfer along y 15", &s, 0.001, above, 4352.1986, 28);
    outward_walls("chamfered, the side at y 15, thick", &s, 0.003, side, 13503.9402, 27);
    outward_walls("chamfered, the chamfer along y 15, thick", &s, 0.003, above, 14873.2202, 28);
    outward_walls("chamfered, the chamfer along y 15, thin", &s, 0.0003, above, 1245.9570, 28);
    let s = fillet(&ell, &top, 0.001).unwrap().shape;
    outward_walls("rounded, the round along y 15", &s, 0.001, above, 4391.0675, 30);
}

/// A 40 x 30 x 20 mm block with a 3 mm chamfer on its top edge at y 0 and a round boss, 6 mm in radius and 10 mm high.
fn boss_by_a_chamfer() -> Shape {
    let block = fuse(&bx([0.0; 3], [0.04, 0.03, 0.02]), &cyl_z(0.02, 0.015, 0.02, 0.006, 0.01)).unwrap().shape;
    chamfer(&block, &edges_where(&block, |i| i.start.z > 0.019 && i.end.z > 0.019 && i.start.y < 1e-6 && i.end.y < 1e-6), ChamferSpec::Equal(0.003), &[]).unwrap().shape
}

/// The floor about a round post opened: the post's own wall runs on down to it.
#[test]
fn a_floor_about_a_post_opens_outwards() {
    outward_walls("the floor", &boss_by_a_chamfer(), 0.001, |c| (c.z - 0.02).abs() < 1e-9, 4825.9330, 18);
}

/// A round boss on a block with a chamfered top edge is hollow like the block. (The Shell said Ok and left it solid: the
/// ring grown about it came back without its hole.)
#[test]
fn a_boss_beside_a_chamfered_edge_is_hollow() {
    let s = boss_by_a_chamfer();
    full_walls("the bottom", &s, ShellSide::Inside, |c| c.z.abs() < 1e-9, 4060.3153, 17);
    full_walls("the side at y 0", &s, ShellSide::Inside, |c| c.y.abs() < 1e-9, 4551.0554, 17);
}

/// Inwards the notch was at a corner that turns in: between two rounds the walls' mitre there ends smooth. Live's volumes
/// and faces for the L with 3 mm rounds.
#[test]
fn rounds_that_meet_at_a_corner_that_turns_in_have_full_inward_walls() {
    let pi = std::f64::consts::PI;
    // The walls (mm) of a part on a right-angled outline of `area` and length `round`, its top edges rounded by `r`: the
    // part less the hollow 1 mm inside it. (Four corners more turn out than in.)
    let walls = |area: f64, round: f64, r: f64| {
        let solid = |area: f64, round: f64, h: f64, r: f64| area * h - round * r * r * (1.0 - pi / 4.0) + 4.0 * r.powi(3) * (5.0 / 3.0 - pi / 2.0);
        solid(area, round, 20.0, r) - solid(area - round + 4.0, round - 8.0, 18.0, r - 1.0)
    };
    let side = |c: DVec3| c.y.abs() < 1e-9;
    let bottom = |c: DVec3| c.z.abs() < 1e-9;
    for r in [2.0, 3.0, 5.0] {
        let ell = rounded_ell(r);
        let all = walls(825.0, 140.0, r);
        full_walls(&format!("L, {r} mm, the side at y 0"), &ell, ShellSide::Inside, side, all - 38.0 * (19.0 - r), 28);
        full_walls(&format!("L, {r} mm, the bottom"), &ell, ShellSide::Inside, bottom, all - 689.0, 27);
    }
    let u = rounded_outline(&[[0.0, 0.0], [50.0, 0.0], [50.0, 30.0], [36.0, 30.0], [36.0, 12.0], [15.0, 12.0], [15.0, 34.0], [0.0, 34.0]], 3.0);
    full_walls("U, the side at y 0", &u, ShellSide::Inside, side, walls(1182.0, 204.0, 3.0) - 48.0 * 16.0, 36);
}

/// Rounds as wide as the wall, top and bottom, one of them opened: its walls run sharp inside, and no filler belongs at the
/// corner that turns in (one built inside out made this an error).
#[test]
fn an_ell_with_rounds_as_wide_as_its_wall_opens_by_a_round() {
    let pi = std::f64::consts::PI;
    let ell = rounded_ell(1.0);
    let ell = fillet(&ell, &edges_where(&ell, |i| i.start.z < 1e-9 && i.end.z < 1e-9), 0.001).unwrap().shape;
    let solid = 825.0 * 20.0 - 2.0 * (140.0 * (1.0 - pi / 4.0) - 4.0 * (5.0 / 3.0 - pi / 2.0));
    let want = solid - 689.0 * 18.0 - 38.0 * pi / 4.0;
    full_walls("a round at y 0", &ell, ShellSide::Inside, |c| c.y < 0.0005 && c.z > 0.019, want, 33);
}

/// The sheets of these two openings give one cell of all the space about the part and no wall: the grid that measures
/// walls had no end there.
#[test]
fn an_ell_opened_at_a_round_by_its_inner_corner_comes_to_an_end() {
    let s = rounded_top_ell();
    let (along, corner) = round_wall(3.0);
    let rest = (42.0 * 17.0 + 17.0 * 15.0) * 18.0 - 825.0 * 17.0 + 34.0 * 9.0 + 9.0 * 15.0 + 4.0 * corner;
    rounded_top_walls("the round along y 15", &s, |c| c.z > 0.0171 && c.z < 0.0199 && c.y > 0.0121 && c.y < 0.0149 && c.x > 0.02, rest + (116.0 - 25.0) * along, 30);
    rounded_top_walls("the round along x 15", &s, |c| c.z > 0.0171 && c.z < 0.0199 && c.x > 0.0121 && c.x < 0.0149 && c.y > 0.018, rest + (116.0 - 15.0) * along, 30);
}

/// A plate with rounded edges and twelve holes, `dimples` cut in it, and its bottom's faces: an outward Shell opened
/// there has its walls go on past the opening.
fn dimpled_plate(dimples: &[&Shape]) -> (Shape, Vec<Shape>) {
    let b = bx([0.0; 3], [0.12, 0.08, 0.012]);
    let round = fillet(&b, &edges_where(&b, |i| (i.start.z - i.end.z).abs() > 0.005), 0.003).unwrap().shape;
    let mut s = fillet(&round, &edges_where(&round, |i| i.start.z.abs() < 1e-9 && i.end.z.abs() < 1e-9), 0.003).unwrap().shape;
    for k in 0..12 {
        let (i, j) = ((k % 4) as f64, (k / 4) as f64);
        s = cut(&s, &cyl_z(0.008 + 0.026 * (i + 0.5), 0.008 + 0.064 / 3.0 * (j + 0.5), -0.001, 0.002, 0.014)).unwrap().shape;
    }
    for d in dimples {
        s = cut(&s, d).unwrap().shape;
    }
    let bottom = faces_where(&s, |c| c.z.abs() < 1e-9);
    (s, bottom)
}

/// An outward wall fills a dimple or a hole narrower than itself: its offset ends in a cone's tip, or is nowhere on the
/// wall's outer side (a ball's, a narrow cylinder's). The volumes are worked out by hand; the slabs' wall ended in the
/// opening's plane, 4 % short.
#[test]
fn an_outward_wall_fills_a_dimple_narrower_than_itself() {
    let turn = std::f64::consts::TAU;
    let top = DVec3::new(0.06, 0.04, 0.012);
    let cone = make_cone(&Plane::from_normal(top - DVec3::Z * 0.0015, DVec3::Z), 0.0, 0.003, 0.003, turn).unwrap();
    let ball = make_sphere(&Plane::from_normal(top, DVec3::Z), 0.0008, turn).unwrap();
    let hole = cyl_z(0.06, 0.04, -0.001, 0.0008, 0.014);
    let rim = make_cone(&Plane::from_normal(top - DVec3::Z * 0.0002, DVec3::Z), 0.0008, 0.0012, 0.0004, turn).unwrap();
    let groove = make_cylinder(&Plane::from_normal(DVec3::new(-0.001, 0.03915, 0.0123), DVec3::X), 0.0005, 0.122, turn).unwrap();
    let cases: [(&str, &[&Shape], f64); 4] =
        [("cone", &[&cone], 17038.5091), ("ball", &[&ball], 17037.3876), ("hole", &[&hole], 17060.4427), ("grooved rim", &[&hole, &rim, &groove], 17072.0814)];
    set_working_scale(1000.0).unwrap();
    for (name, dimples, want) in cases {
        let (s, bottom) = dimpled_plate(dimples);
        let r = shell_solid(&s, &bottom, 0.001, ShellSide::Outside, ShellMethod::Auto).unwrap().shape;
        assert!(r.is_valid(), "{name}");
        let v = vol(&r) * 1e9;
        assert!((v - want).abs() < 0.01, "{name}: {v}");
    }
}

/// A dimple with no offset at its bottom: the faces' offsets make no body, and trying them first costs only a little
/// before the slabs' turn. (Their body is in two pieces, which no Part Studio takes: whether they finish it isn't asked.)
#[test]
fn an_outward_wall_whose_offsets_fail_is_left_to_the_slabs_soon() {
    set_working_scale(1000.0).unwrap();
    let top = DVec3::new(0.06, 0.04, 0.012);
    let ball = make_sphere(&Plane::from_normal(top, DVec3::Z), 0.0015, std::f64::consts::TAU).unwrap();
    let deep = transform(&ball, &Transform::ScaleXyz { center: top, factors: DVec3::new(1.0, 1.0, 2.0) }, true).unwrap().shape;
    let (s, bottom) = dimpled_plate(&[&deep]);
    let _ = shell_solid(&s, &bottom, 0.001, ShellSide::Outside, ShellMethod::Auto);
    assert!(last_shell_ways().contains("slabs"), "{}", last_shell_ways());
    let steps = last_sheet_work();
    assert!((1..15_000).contains(&steps), "{steps} steps");
}

/// Three walls meet up to 1.73 times their thickness from a corner: no sign of a wall too thick, whose body then came from
/// the slabs, cut off at the opening's smooth edge (396 mm³ short). The volume is worked out by hand.
#[test]
fn an_outward_walls_corners_are_no_wall_too_thick() {
    let mut s = bx([0.0; 3], [0.04; 3]);
    for x in [0.05, 0.1] {
        s = fuse(&s, &bx([x - 0.01, 0.0185, 0.0185], [x, 0.0215, 0.0215])).unwrap().shape;
        s = fuse(&s, &bx([x, 0.0, 0.0], [x + 0.04, 0.04, 0.04])).unwrap().shape;
    }
    let upright = edges_where(&s, |i| [i.start, i.end].iter().all(|p| p.x.abs() < 1e-9 && p.y.abs() < 1e-9));
    let s = fillet(&s, &upright, 0.01).unwrap().shape;
    let r = shell_solid(&s, &faces_where(&s, |c| c.x.abs() < 1e-9), 0.002, ShellSide::Outside, ShellMethod::Auto).unwrap().shape;
    assert!(r.is_valid());
    let v = vol(&r) * 1e9;
    assert!((v - 60_642.690).abs() < 1e-2, "{v}");
    assert_eq!(r.count(ShapeType::Face), 54);
}

/// Outwards the walls of a hole narrower than two of them fill it, but not the hollow its chamfered mouth leaves in front
/// of it: a point there is further off every face than the wall is thick.
#[test]
fn an_outward_wall_leaves_a_chamfered_holes_mouth_open() {
    let b = bx([0.0; 3], [0.06, 0.04, 0.02]);
    let b = fillet(&b, &edges_where(&b, |i| i.start.z.abs() < 1e-9 && i.end.z.abs() < 1e-9), 0.003).unwrap().shape;
    let hole = make_cylinder(&Plane::from_normal(DVec3::new(0.03, -0.01, 0.012), DVec3::Y), 0.00175, 0.06, std::f64::consts::TAU).unwrap();
    let b = cut(&b, &hole).unwrap().shape;
    let mouth = edges_where(&b, |i| i.start.y.abs() < 1e-9 && i.end.y.abs() < 1e-9 && (i.start - DVec3::new(0.03, 0.0, 0.012)).length() < 0.002);
    assert_eq!(mouth.len(), 1);
    let part = chamfer(&b, &mouth, ChamferSpec::Equal(0.00015), &[]).unwrap().shape;
    // (However the part lies: turned 30 degrees, or mirrored, the space outside once counted as inside the hole's mouth.)
    let turned = Transform::Rotate { origin: DVec3::ZERO, axis: DVec3::Z, angle: std::f64::consts::FRAC_PI_6 };
    let mirrored = Transform::Mirror(Plane::from_normal(DVec3::ZERO, DVec3::X));
    chamfered_mouth_open(&part, "as made", |p| p);
    for (how, by) in [("turned", turned), ("mirrored", mirrored)] {
        chamfered_mouth_open(&part.transformed(&by).unwrap(), how, |p| by.matrix().transform_point3(p));
    }
}

fn chamfered_mouth_open(part: &Shape, how: &str, lies: impl Fn(DVec3) -> DVec3) {
    let r = shell_solid(part, &faces_where(part, |c| c.z.abs() < 1e-9), 0.002, ShellSide::Outside, ShellMethod::Auto).unwrap().shape;
    assert!(r.is_valid(), "{how}");
    let at = |x: f64, y: f64| r.classify_point(lies(DVec3::new(x, y, 0.012)), 1e-7).unwrap();
    assert!(matches!(at(0.034, -0.0016), PointClass::Inside), "{how}");
    assert!(matches!(at(0.03, -0.0016), PointClass::Outside), "{how}");
    for y in [-0.0007, 0.001, 0.02, 0.041] {
        assert!(matches!(at(0.03, y), PointClass::Inside), "{how}: the hole is filled at {y}");
    }
    let mm3 = r.volume().unwrap() * 1e9;
    assert!((mm3 - 15560.70).abs() < 0.5, "{how}: {mm3}");
}

/// A plate whose far end is a spline, tighter than the wall there: the end's offset crosses itself and is cut where it does
/// (live, shell-wavy-end-1226: 9 mm, 34138.3808 mm³, 12 faces; by hand the same).
#[test]
fn an_end_tighter_than_the_wall_is_hollowed_as_far_as_the_wall_leaves_room() {
    let mm = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    let poles = vec![mm(0.0, 60.0), mm(3.402986, 62.46458), mm(10.428755, 67.552924), mm(19.489521, 53.703392), mm(26.588929, 57.956499), mm(30.0, 60.0)];
    let end = Segment2d::BSpline { poles, weights: None, knots: vec![0.0, 0.327960348369133, 0.67710340432501, 1.0], mults: vec![4, 1, 1, 4], degree: 3, periodic: false };
    let line = |a: DVec2, b: DVec2| Segment2d::Line { a, b };
    let outline = [line(mm(0.0, 0.0), mm(0.0, 60.0)), end, line(mm(30.0, 60.0), mm(30.0, 0.0)), line(mm(30.0, 0.0), mm(0.0, 0.0))];
    let plate = extrude(&make_face_2d(&Plane::xy(), &outline, &[]).unwrap(), DVec3::Z * 0.02).unwrap().shape;
    let part = cut(&plate, &cyl_z(0.006, 0.008, -0.001, 0.002, 0.03)).unwrap().shape;
    let open = faces_where(&part, |c| c.y.abs() < 1e-7 || (c.x - 0.03).abs() < 1e-7);
    assert_eq!(open.len(), 2);
    let r = shell_solid(&part, &open, 0.009, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    assert!(r.is_valid());
    let mm3 = r.volume().unwrap() * 1e9;
    assert!((mm3 - 34138.38).abs() < 0.1, "{mm3}");
    assert_eq!(r.faces().len(), 12);
}

/// A flat boss over a block's rounded side leaves a crack below it: the hollow reaches up into the boss, and the offset
/// sheets, none of which bounds it by the crack's tip, leave it to the other ways (cli-72L-died's: left solid there).
#[test]
fn a_boss_over_a_rounded_side_is_hollowed_too() {
    let block = bx([0.0; 3], [0.06, 0.04, 0.02]);
    let round = fillet(&block, &edges_where(&block, |i| i.start.x.abs() + i.end.x.abs() < 1e-9 && i.start.z > 0.019 && i.end.z > 0.019), 0.008).unwrap().shape;
    let boss = make_cylinder(&Plane::from_normal(DVec3::new(0.018, 0.02, 0.02), DVec3::Z), 0.012, 0.001, std::f64::consts::TAU).unwrap();
    let part = boolean(BooleanOp::Fuse, &[round], &[boss], &BooleanOptions::default()).unwrap().shape;
    let bottom: Vec<Shape> = part.faces().into_iter().filter(|f| f.centroid().is_ok_and(|c| c.z.abs() < 1e-9)).collect();
    assert_eq!(bottom.len(), 1);
    assert!(shell_solid(&part, &bottom, 0.001, ShellSide::Inside, ShellMethod::Sheets).is_err());
    let r = shell_solid(&part, &bottom, 0.001, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    assert!(r.is_valid());
    assert_eq!(r.classify_point(DVec3::new(0.018, 0.02, 0.0195), 1e-7).unwrap(), PointClass::Outside);
}

/// A tray opened by the inside of one wall, by its offset faces: that wall is hollow, and the floor's own ends flat in the
/// opened face's plane (draft-pool-hang-2133's: taken for a wall too thin, refused).
#[test]
fn a_wall_ends_flat_at_an_opening_inside_the_part() {
    let tray = boolean(BooleanOp::Cut, &[bx([0.0; 3], [0.04, 0.04, 0.02])], &[bx([0.003; 3], [0.037, 0.037, 0.03])], &BooleanOptions::default()).unwrap().shape;
    let inside: Vec<Shape> = tray.faces().into_iter().filter(|f| f.centroid().is_ok_and(|c| (c.y - 0.037).abs() < 1e-9)).collect();
    assert_eq!(inside.len(), 1);
    let hollow = 38.0 * 38.0 * 18.0 - 36.0 * 35.0 * 17.0;
    for method in [ShellMethod::Sheets, ShellMethod::Auto] {
        let r = shell_solid(&tray, &inside, 0.001, ShellSide::Inside, method).unwrap().shape;
        assert!(r.is_valid());
        let v = volume_properties(&r).unwrap().mass * 1e9;
        assert!((v - (32000.0 - 34.0 * 34.0 * 17.0 - hollow)).abs() < 1e-3, "{method:?}: {v}");
    }
}

/// SHELL-INWARD-WALL-STOPS-SHORT: a stepped ring and a stepped bar, chamfered along the opened side, whose walls fill
/// them: the chamfer's wall runs on to the opened face (a cylinder, a cone either way, a plane), never a groove under it.
#[test]
fn a_chamfers_wall_runs_on_to_an_opened_outer_face() {
    set_working_scale(1000.0).unwrap();
    for (foot, walls) in [(15.3, [766.7234, 185.2457]), (15.8, [823.1806, 197.6921]), (15.0, [735.0140, 178.0649])] {
        let outline = [(13.0, 0.0), (foot, 0.0), (15.3, 4.0), (14.3, 5.0), (12.5, 5.0), (12.5, 1.8), (13.0, 1.5)];
        let outline: Vec<DVec3> = outline.iter().map(|&(x, z)| DVec3::new(x, 0.0, z) * 1e-3).collect();
        let section = make_face_from_wire(&make_polyline(&outline, true).unwrap(), true).unwrap();
        let ring = revolve(&section, DVec3::ZERO, DVec3::Z, std::f64::consts::TAU).unwrap().shape;
        let bar = extrude(&section, DVec3::Y * 0.02).unwrap().shape;
        for (name, part, walls) in [("ring", &ring, walls[0]), ("bar", &bar, walls[1])] {
            // (The opened side is the only face with all its corners at 15 mm or more from the axis.)
            let side: Vec<Shape> = part.faces().into_iter().filter(|f| {
                let ends: Vec<DVec3> = f.edges().iter().filter_map(|e| e.edge_info().ok()).flat_map(|i| [i.start, i.end]).collect();
                let out = |p: &DVec3| if name == "ring" { p.x.hypot(p.y) } else { p.x };
                ends.iter().all(|p| out(p) > 0.01499)
            }).collect();
            assert_eq!(side.len(), 1, "{name} {foot}");
            let r = shell_solid(part, &side, 2e-3, ShellSide::Inside, ShellMethod::Auto);
            assert!(r.is_err(), "{name} {foot}: {} mm³", vol(&r.unwrap().shape) * 1e9);
            let r = shell_solid(part, &side, 1e-3, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
            assert!(r.is_valid() && (vol(&r) * 1e9 - walls).abs() < 0.01, "{name} {foot}: {} not {walls} mm³", vol(&r) * 1e9);
        }
    }
}

/// A rod of oval section (20 x 6 mm) bent 90 degrees round 30 mm, its side in two halves that run smoothly into each other,
/// opened at one half: the walls from the smooth edges need a fit of their own, made only after the offset and the slabs (on a
/// lofted shell the slabs build, trying it first took as long again).
#[test]
fn a_bent_oval_rod_opens_at_half_its_side_after_the_slabs() {
    set_working_scale(1000.0).unwrap();
    let part = read_brep(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell/bent-oval-rod.brep")).unwrap();
    let r = shell_solid(&part, &[part.faces()[1].clone()], 1e-3, ShellSide::Inside, ShellMethod::Auto);
    let ways = last_shell_ways();
    let r = r.unwrap_or_else(|e| panic!("{e} by {ways}")).shape;
    let v = vol(&r) * 1e9;
    assert!(r.is_valid() && (v - 1062.55).abs() < 0.05, "{v} mm3 by {ways}");
    assert!(ways.ends_with("slabs sheets"), "by {ways}");
}

/// A lens-shaped tube of one free-form side with a sharp corner inside the face, 30 mm across: walls of 16 mm leave
/// nothing to hollow, and a creased face has no offset, so the refusal comes before the offset and the slabs are tried.
#[test]
fn a_creased_tube_too_narrow_to_hollow_is_refused_at_once() {
    set_working_scale(1000.0).unwrap();
    let ring = |z: f64| [(0.02, 0.0), (0.0, 0.03), (-0.02, 0.0), (0.0, -0.03), (0.02, 0.0)].map(|(x, y)| DVec3::new(x, y, z));
    let rows = [ring(0.0), ring(0.03), ring(0.06)];
    let surface = BSplineSurfaceData {
        poles: (0..5).flat_map(|i| rows.map(|r| r[i])).collect(),
        nu: 5,
        nv: 3,
        weights: None,
        u_knots: vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0],
        v_knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        u_degree: 2,
        v_degree: 2,
        u_periodic: false,
        v_periodic: false,
    };
    let end = |poles: [DVec3; 5]| {
        let edge = make_bspline(&poles, None, &[0.0, 0.5, 1.0], &[3, 2, 3], 2, false).unwrap();
        make_face_from_wire(&make_wire(&[edge]).unwrap(), true).unwrap()
    };
    let part = sew(&[make_bspline_surface(&surface, &[], false).unwrap(), end(rows[0]), end(rows[2])], 1e-6, true).unwrap().shape;
    let top = faces_where(&part, |c| c.z > 0.0599);
    assert_eq!((part.solids().len(), part.faces().len(), top.len()), (1, 3, 1));
    assert!((vol(&part) * 1e9 - 48000.0).abs() < 1e-3);
    assert!(shell_solid(&part, &top, 0.016, ShellSide::Inside, ShellMethod::Auto).is_err());
    let ways = last_shell_ways();
    assert!(!ways.contains("offset") && !ways.contains("slabs"), "seen only after {ways}");
}

/// Two blocks on a neck too thin to be hollow, the first opened by its round corner or its flat bottom: both are hollowed,
/// the second with nothing joining it to the opening (the offset sheets leave it solid, the slabs take it out).
#[test]
fn a_block_nothing_joins_to_the_opening_is_hollowed_too() {
    // (The blocks' widths along x, a neck between each two; the last one's hollow 0.08 and 0.12 of the opened one's.)
    let row = |widths: &[f64]| {
        let (mut s, mut x) = (bx([0.0; 3], [0.04; 3]), 0.04);
        for w in widths {
            for part in [bx([x, 0.0185, 0.0185], [x + 0.01, 0.0215, 0.0215]), bx([x + 0.01, 0.0, 0.0], [x + 0.01 + w, 0.04, 0.04])] {
                s = boolean(BooleanOp::Fuse, &[s], &[part], &BooleanOptions::default()).unwrap().shape;
            }
            x += 0.01 + w;
        }
        let upright = |s: &Shape, x: f64| edges_where(s, |i| (i.start.z - i.end.z).abs() > 0.03 && (i.start.x - x).abs() < 1e-9 && i.start.y.abs() < 1e-9);
        let s = fillet(&s, &upright(&s, 0.0), 0.01).unwrap().shape;
        fillet(&s, &upright(&s, x), 0.001).unwrap().shape
    };
    let by_flat = 36.0 * 36.0 * 38.0 - (64.0 - 16.0 * std::f64::consts::PI) * 38.0;
    for widths in [&[0.04][..], &[0.007], &[0.0085], &[0.04, 0.04]] {
        let s = row(widths);
        let round = faces_where(&s, |c| c.x < 0.009 && c.y < 0.009);
        let flat = faces_where(&s, |c| c.x < 0.04 && c.z.abs() < 1e-9);
        assert_eq!((round.len(), flat.len()), (1, 1));
        let others: f64 = widths.iter().map(|w| 36.0 * 36.0 * (w * 1e3 - 4.0)).sum();
        for (opened, first) in [(round, 47179.4334), (flat, by_flat)] {
            let r = shell_solid(&s, &opened, 0.002, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
            assert!(r.is_valid());
            assert_eq!(r.solids()[0].count(ShapeType::Shell), 1 + widths.len());
            let hollow = (vol(&s) - vol(&r)) * 1e9;
            assert!((hollow - first - others).abs() < 0.1, "{widths:?}: {hollow}, not {first} and {others}");
        }
    }
}

/// A wall built from the faces' offset sheets keeps no edge inside a face where another sheet ended (nothing is bounded
/// by it, it shows in the view, and OCCT's point-in-solid test goes wrong by it).
#[test]
fn a_shell_from_its_faces_sheets_has_no_edge_inside_a_face() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell/hollows");
    let part = read_brep(&dir.join("blocks-on-a-web.brep")).unwrap();
    let r = shell_solid(&part, &part.faces()[..1], 1e-3, ShellSide::Outside, ShellMethod::Sheets).unwrap().shape;
    assert_eq!(last_shell_path(), "sheets");
    let inside: usize = r.faces().iter().map(|f| f.edges().iter().filter(|e| matches!(f.edge_orientation_in(e).unwrap(), Orientation::Internal | Orientation::External)).count()).sum();
    assert_eq!(inside, 0);
    assert!(r.is_valid() && (vol(&r) * 1e9 - 10391.57).abs() < 0.05, "{:.4} mm3", vol(&r) * 1e9);
}

/// The box with a cone on its side, opened there, 2 mm outward: OCCT's cut drops the wall, and the first turned frame's
/// cut has it all but isn't a valid body. (The volume is made_up_shells_keep_their_hollows'.)
#[test]
fn a_turned_cut_of_an_outward_wall_is_a_valid_body() {
    let part = read_brep(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell/hollows/cone-side-p.brep")).unwrap();
    let r = shell_solid(&part, &part.faces()[6..=6], 2e-3, ShellSide::Outside, ShellMethod::Auto).unwrap().shape;
    assert!(r.is_valid() && (vol(&r) * 1e9 - 8783.85).abs() < 0.05, "{:.4} mm3", vol(&r) * 1e9);
}

/// An extruded spline's wall runs on along the curve's end tangents to its neighbours' walls (it ended with the face, the
/// block's wall never closed, and the Shell was an error).
#[test]
fn an_extruded_splines_wall_runs_on_past_its_ends() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell/hollows");
    let part = read_brep(&dir.join("neck-to-a-folding-block.brep")).unwrap();
    let r = shell_solid(&part, &part.faces()[..1], 1e-3, ShellSide::Outside, ShellMethod::Auto).unwrap().shape;
    assert_eq!(last_shell_path(), "sheets");
    // (Its whole wall is 20,925.82 mm3, the opening's part of it 42 x 31 x 1.)
    assert!(r.is_valid() && (vol(&r) * 1e9 - 19623.82).abs() < 0.05, "{:.4} mm3", vol(&r) * 1e9);
}

/// An arch over an extruded spline that runs smoothly into its sides and curves tighter (1.58 mm) than a 2 mm wall: its
/// offset folds in a place narrower than the steps folds were looked for in, and the Shell was an error.
#[test]
fn a_spline_tighter_than_the_wall_shells() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell/hollows");
    let part = read_brep(&dir.join("smooth-spline-arch.brep")).unwrap();
    let foot = faces_where(&part, |c| c.y.abs() < 1e-9);
    let r = shell_solid(&part, &foot, 2e-3, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    assert_eq!((last_shell_path().as_str(), r.faces().len()), ("sheets", 12));
    assert!(r.is_valid() && (vol(&r) * 1e9 - 11349.74).abs() < 0.05, "{:.4} mm3", vol(&r) * 1e9);
}

type ShellPick = (std::path::PathBuf, usize, ShellSide, u32, String);

fn shell_case(body: &std::path::Path, face: usize, side: ShellSide, mm: u32) -> String {
    format!("{} face {face} {side:?} {mm} mm", body.file_stem().unwrap().to_string_lossy())
}

fn shell_told(body: &std::path::Path, face: usize, side: ShellSide, mm: u32) -> String {
    let part = read_brep(body).unwrap();
    match shell_solid(&part, &part.faces()[face..=face], mm as f64 * 1e-3, side, ShellMethod::Auto) {
        Ok(r) => format!("{:.2} mm3 {} bodies {} shells {} faces", vol(&r.shape) * 1e9, r.shape.solids().len(), r.shape.count(ShapeType::Shell), r.shape.faces().len()),
        Err(_) => "error".into(),
    }
}

/// Single picks on bodies too slow for each of their faces (tests/data/shell/picks/expected.tsv), with the faces counted.
fn shell_picks() -> Vec<ShellPick> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell/picks");
    std::fs::read_to_string(dir.join("expected.tsv"))
        .unwrap()
        .lines()
        .map(|l| {
            let (name, told) = l.split_once('\t').unwrap();
            let [body, _, face, side, mm, _] = name.split(' ').collect::<Vec<_>>()[..] else { panic!("{name}") };
            let side = if side == "Inside" { ShellSide::Inside } else { ShellSide::Outside };
            (dir.join(format!("{body}.brep")), face.parse().unwrap(), side, mm.parse().unwrap(), told.to_string())
        })
        .collect()
}

/// A ring whose floor's hole is a full half round, opened at its top: the floor's wall runs flat to the opening's plane (it
/// was refused, "the walls fill the part"; its body is the part less the top's 1 mm). A bent sheet's hem 1 mm in: no
/// face is left in two pieces (it had 8 more).
#[test]
fn half_rounds_and_hems_shell() {
    let picks: Vec<_> = shell_picks().into_iter().filter(|(b, ..)| !b.ends_with("fluted-cap.brep")).collect();
    assert_eq!(picks.len(), 4);
    for (b, f, side, mm, told) in picks {
        assert_eq!(shell_told(&b, f, side, mm), told, "{}", shell_case(&b, f, side, mm));
    }
}

/// `walls <case> <thin points> <points> <the thinnest, in walls> at (x, y, z)`, for tools/bool/gate-host.py: lead 12-30,
/// twenty outward Shells with a notch down to the hollow at a corner had passed every other check.
fn say_walls(case: &str, part: &Shape, removed: &[Shape], t: f64, result: &Shape) {
    let (thin, thick, of) = wrong_walls(part, removed, t, result, 100);
    for (what, wrong) in [("walls", thin), ("blocks", thick)] {
        let (at, worst) = wrong.iter().copied().reduce(|a, b| if (b.1 - t).abs() > (a.1 - t).abs() { b } else { a }).unwrap_or((DVec3::ZERO, t));
        println!("{what} {case} {} {of} {:.3} at ({:.6}, {:.6}, {:.6})", wrong.len(), worst / t, at.x, at.y, at.z);
    }
}

/// How far `p` lies from the face's surface, run on past the face where it is a plane or a quadric.
fn off_surface(f: &Shape, p: DVec3) -> f64 {
    let from_axis = |o: DVec3, a: DVec3| {
        let h = (p - o).dot(a);
        (h, (p - o - a * h).length())
    };
    match f.face_surface() {
        Ok(Surface::Plane(pl)) => (p - pl.origin).dot(pl.normal).abs(),
        Ok(Surface::Cylinder { origin, axis, radius, .. }) => (from_axis(origin, axis).1 - radius).abs(),
        Ok(Surface::Sphere { center, radius, .. }) => (p.distance(center) - radius).abs(),
        Ok(Surface::Cone { origin, axis, ref_radius, half_angle, .. }) => {
            let (h, r) = from_axis(origin, axis);
            ((r - ref_radius) * half_angle.cos() - h * half_angle.sin()).abs()
        }
        Ok(Surface::Torus { center, axis, major_radius, minor_radius }) => {
            let (h, r) = from_axis(center, axis);
            (h.hypot(r - major_radius) - minor_radius).abs()
        }
        _ => f.project_point(p).map_or(f64::INFINITY, |on| on.distance),
    }
}

/// How deep `p`, `d` from the kept faces, lies in the wall: less than `d` in a mitred corner, under all the kept faces
/// of an edge or a corner nearby run on.
fn mitred_depth(ends: &[(Shape, BoundingBox, Vec<Shape>)], p: DVec3, d: f64, t: f64) -> f64 {
    let reach = (5.0 * t).max(1.3 * d);
    let near = ends.iter().filter(|(_, b, _)| p.distance(p.clamp(b.min, b.max)) < reach);
    near.fold(d, |m, (e, _, faces)| {
        let under = faces.iter().fold(0.0, |h: f64, f| if h < m { h.max(off_surface(f, p)) } else { h });
        if under < m && point_distances(&[p], e).is_ok_and(|x| x[0] < reach) { under } else { m }
    })
}

/// Whether `p`, a thick wall by the distances to the part's faces, has a kept face's plane or quadric over it within
/// the wall after all: the part ends there (the distances miss a face whose boundary crosses itself), or the face runs
/// on there past the opening beside `p`.
fn under_a_wall(part: &Shape, kept: &[Shape], p: DVec3, opening: f64, t: f64) -> bool {
    kept.iter().any(|f| {
        let quadric = matches!(f.face_surface(), Ok(Surface::Plane(_) | Surface::Cylinder { .. } | Surface::Cone { .. } | Surface::Sphere { .. } | Surface::Torus { .. }));
        let d = if quadric { off_surface(f, p) } else { f64::INFINITY };
        if d > 1.02 * t {
            return false;
        }
        let h = 1e-3 * t;
        let slope = DVec3::AXES.map(|a| (off_surface(f, p + a * h) - off_surface(f, p - a * h)) / (2.0 * h));
        let up = DVec3::from_array(slope).normalize_or_zero();
        let side = |k: f64| part.classify_point(p - up * (d + k * t), 1e-4 * t).unwrap();
        match (side(0.01), side(-0.01)) {
            (PointClass::Inside, PointClass::Outside) | (PointClass::Outside, PointClass::Inside) => true,
            (PointClass::Outside, PointClass::Outside) => opening < 1.02 * t,
            _ => false,
        }
    })
}

/// The points of a Shell's result under a kept face by less than 98 % of its wall and those by more than 102 % (its
/// faces' corners and edges, and `per` points spread over each), with how far under they lie, and how many were measured.
/// Those on the kept faces and on the removed ones' surfaces aren't walls; those within 1.6 walls of an opening may be thinner.
fn wrong_walls(part: &Shape, removed: &[Shape], t: f64, result: &Shape, per: usize) -> (Vec<(DVec3, f64)>, Vec<(DVec3, f64)>, usize) {
    let kept: Vec<Shape> = part.faces().into_iter().filter(|f| !removed.iter().any(|r| r.is_same(f))).collect();
    let mut points = Vec::new();
    for f in result.faces() {
        let mut on = Vec::new();
        for e in f.edges() {
            let Ok(i) = e.edge_info() else { continue };
            if !i.degenerated {
                on.extend([i.start, i.end]);
                on.extend([0.03, 0.25, 0.5, 0.75, 0.97].iter().filter_map(|k| e.point_at(i.first_param + (i.last_param - i.first_param) * k).ok()));
            }
        }
        let [u0, u1, v0, v1] = f.uv_bounds().unwrap();
        // (The plastic number's sequence: any first few of its points lie spread over the face.)
        let spread = (1..20 * per).map(|k| (u0 + (u1 - u0) * (0.5 + 0.754_877_666_246_692_7 * k as f64).fract(), v0 + (v1 - v0) * (0.5 + 0.569_840_290_998_053_2 * k as f64).fract()));
        let inside = spread.filter(|&(u, v)| f.contains_uv(u, v, 1e-9).unwrap_or(false)).filter_map(|(u, v)| f.point_at_uv(u, v).ok());
        points.extend(on.into_iter().chain(inside.take(per)));
    }
    let deep = point_distances(&points, &Shape::compound(&kept)).unwrap();
    let opening = if removed.is_empty() { vec![f64::INFINITY; points.len()] } else { point_distances(&points, &Shape::compound(removed)).unwrap() };
    let on_removed = |p: DVec3| {
        removed.iter().any(|r| match r.face_surface() {
            Ok(Surface::Plane(pl)) => (p - pl.origin).dot(pl.normal).abs() < 1e-3 * t,
            Ok(Surface::Cylinder { origin, axis, radius, .. }) => ((p - origin).reject_from(axis).length() - radius).abs() < 1e-3 * t,
            _ => r.project_point(p).is_ok_and(|on| on.distance < 1e-3 * t),
        })
    };
    let ends: Vec<(Shape, BoundingBox, Vec<Shape>)> = part.edges().into_iter().chain(part.vertices()).filter_map(|e| {
        let of = |f: &Shape| f.edges().iter().chain(&f.vertices()).any(|x| x.is_same(&e));
        let faces: Vec<Shape> = kept.iter().filter(|f| of(f)).cloned().collect();
        let around = e.bounding_box(false).ok()?;
        (!faces.is_empty()).then_some((e, around, faces))
    }).collect();
    // (OCCT now and then misses the face a point lies on, and gives the way to its edge: a hair beside it's found.)
    let measured = |p: DVec3, d: f64| {
        let beside: Vec<DVec3> = [DVec3::X, DVec3::Y, DVec3::Z].iter().flat_map(|&a| [p + a * 8e-3 * t, p - a * 8e-3 * t]).collect();
        let near = point_distances(&beside, &Shape::compound(&kept)).unwrap().into_iter().fold(d, f64::min);
        if d - near > 2e-2 * t { near } else { d }
    };
    let (mut thin, mut thick) = (Vec::new(), Vec::new());
    for ((&p, d), o) in points.iter().zip(deep).zip(opening) {
        if d > 1e-2 * t && d < 0.98 * t && o > 1.6 * t && !on_removed(p) {
            let d = measured(p, d);
            if d > 1e-2 * t {
                thin.push((p, d));
            }
        } else if d > 1.02 * t && !on_removed(p) {
            let m = mitred_depth(&ends, p, d, t);
            if m > 1.02 * t && !under_a_wall(part, &kept, p, o, t) && measured(p, d) > 1.02 * t {
                thick.push((p, m));
            }
        }
    }
    (thin, thick, points.len())
}

/// Made-up bodies (blocks joined by necks and webs, with voids, a rounded hole, cones on and in a plate, thin bodies whose walls touch; tests/data/shell/hollows), each opened
/// at each of its faces, 1 and 2 mm in and out: every Shell's volume and shells as in expected.tsv, so that none leaves
/// a hollow solid unseen. Run by tools/bool/gate-host.py. A line is changed there only once its new body is known right;
/// one that isn't yet names its ticket.
#[test]
#[ignore = "T2: some 1,070 Shells"]
fn made_up_shells_keep_their_hollows() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell/hollows");
    let table = std::fs::read_to_string(dir.join("expected.tsv")).unwrap_or_default();
    let expected: std::collections::HashMap<&str, &str> = table.lines().filter_map(|l| l.split_once('\t')).collect();
    let mut bodies: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|x| x == "brep")).collect();
    bodies.sort();
    let mut cases: Vec<_> = bodies
        .iter()
        .flat_map(|b| {
            let faces = read_brep(b).unwrap().faces().len();
            (0..faces).flat_map(move |f| [(ShellSide::Inside, 1), (ShellSide::Inside, 2), (ShellSide::Outside, 1), (ShellSide::Outside, 2)].map(|(side, mm)| (b, f, side, mm)))
        })
        .collect();
    let picks: Vec<_> = shell_picks();
    cases.extend(picks.iter().map(|(b, f, side, mm, _)| (b, *f, *side, *mm)));
    let expected: std::collections::HashMap<String, &str> = expected.into_iter().map(|(k, v)| (k.to_string(), v)).chain(picks.iter().map(|(b, f, side, mm, told)| (shell_case(b, *f, *side, *mm), told.as_str()))).collect();
    let (next, wrong) = (std::sync::atomic::AtomicUsize::new(0), std::sync::Mutex::new(0));
    std::thread::scope(|s| {
        for _ in 0..3 {
            s.spawn(|| {
                while let Some(&(b, f, side, mm)) = cases.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    let name = shell_case(b, f, side, mm);
                    let mut ours = shell_told(b, f, side, mm);
                    let told = expected.get(name.as_str()).copied().unwrap_or("nothing").split(" not right yet: ").next().unwrap();
                    if !told.ends_with(" faces") {
                        ours = ours.rsplit_once(" shells").map_or(ours.clone(), |(o, _)| format!("{o} shells"));
                    }
                    let volume = |t: &str| t.split_once(" mm3 ").and_then(|(v, rest)| Some((v.parse::<f64>().ok()?, rest.to_string())));
                    let same = match (volume(told), volume(&ours)) {
                        (Some((a, x)), Some((b, y))) => x == y && (a - b).abs() < 0.05,
                        _ => told == ours,
                    };
                    if !same {
                        *wrong.lock().unwrap() += 1;
                        println!("HOLLOWS\t{name}\t{ours}\t(expected {told})");
                    }
                }
            });
        }
    });
    let wrong = wrong.into_inner().unwrap();
    println!("HOLLOWS {} Shells, {wrong} not as expected", cases.len());
    assert!(cases.len() >= 1000 && expected.len() == cases.len() && wrong == 0);
}

/// Spheres, tori and free-form faces taken directly: the tub's, the rounded pocket's and the free-form corner's Shell
/// by each path, best of 5.
#[test]
#[ignore = "T2 bench: tools/tiers/perf.sh"]
fn direct_shell_time() {
    let (t, p, m) = (tub(), round_pocket(), mixed_corner());
    for (name, s, rm) in [
        ("tub, top removed, 1 mm", &t, top(&t, 10.0)),
        ("rounded pocket, bottom removed, 1 mm", &p, faces_where(&p, |c| c.z.abs() < 1e-9)),
        ("free-form corner, top removed, 1 mm", &m, top(&m, 10.0)),
    ] {
        let best = |m: ShellMethod| {
            (0..5)
                .map(|_| {
                    let t0 = std::time::Instant::now();
                    shell_solid(s, &rm, 1.0, ShellSide::Inside, m).unwrap();
                    t0.elapsed().as_secs_f64() * 1e3
                })
                .fold(f64::INFINITY, f64::min)
        };
        let auto = best(ShellMethod::Auto);
        let path = last_shell_path();
        let (direct, offset, slabs) = (best(ShellMethod::Quadrics), best(ShellMethod::Offset), best(ShellMethod::Slabs));
        println!("timing {name}: direct {direct:.1} ms, OCCT's offset {offset:.1} ms, slabs {slabs:.1} ms; Auto ({path}) {auto:.1} ms");
    }
}

/// CLI fuzz part 82ac (metres), shelled 0.5 mm inward with its top and one sloped face removed, against live's body
/// (live 1758 / 1759, its Parasolid export): its r 6 / r 7 tubes are 2t walls, a boss half sunk in the part; one half
/// of the boss's split cylinder came out invalid, had no slab, and the slabs hollowed that half of the wall (570.5 mm³
/// short). Now the same solid as live's both ways, 70 faces, the two sliver voids live has too.
#[test]
fn a_sunk_boss_keeps_its_wall_as_live() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let s = read_brep(&dir.join("82ac-input.brep")).unwrap();
    let rm: Vec<Shape> = s
        .faces()
        .into_iter()
        .filter(|f| {
            let c = f.centroid().unwrap() * 1e3;
            let a = f.area().unwrap() * 1e6;
            ((c.z - 20.0).abs() < 1e-6 && (a - 4781.6514).abs() < 1e-3) || ((c - DVec3::new(34.378, 38.044, 17.870)).length() < 1e-2 && (a - 222.2683).abs() < 1e-3)
        })
        .collect();
    assert_eq!(rm.len(), 2);
    let r = shell_solid(&s, &rm, 0.5e-3, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    let live = read_parasolid(&dir.join("82ac-live-shelled.x_t"), LengthUnit::Meter).unwrap();
    let (a, b) = (vol(&cut(&live, &r).unwrap().shape) * 1e9, vol(&cut(&r, &live).unwrap().shape) * 1e9);
    assert!(a < 1e-3 && b < 1e-3, "live - ours {a} mm³, ours - live {b} mm³ (ours {} mm³)", vol(&r) * 1e9);
    assert_eq!(r.count(ShapeType::Face), 70);
    assert_eq!(r.solids()[0].count(ShapeType::Shell), 3);
}

/// Fuzz shell 34128ac8 as its STEP imports (live 12-20, shell-fuzz-live: 83 faces, 3174.773 mm³): a 2.855 mm² plane
/// strip whose outer loop touches the r 6 bore's at two points comes in as two faces meeting only there (core's import,
/// as live's), and the bore's B-spline neighbour periodic. Shelled 0.1 mm inward without its slope: the walls are built
/// on the strip as one face, its two pieces kept, live's 83 faces (it failed after 35 s).
#[test]
fn a_plane_split_where_its_loops_touch_keeps_its_pieces_when_shelled() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let imp = read_step(&dir.join("corpus-3412-input.step"), LengthUnit::Meter).unwrap();
    let s = imp[0].shape.solids()[0].clone();
    assert_eq!(s.faces().len(), 42);
    let rm: Vec<Shape> = s
        .faces()
        .into_iter()
        .filter(|f| (f.centroid().unwrap() * 1e3 - DVec3::new(34.378, 38.0435, 17.8704)).length() < 1e-2 && (f.area().unwrap() * 1e6 - 222.2683).abs() < 1e-3)
        .collect();
    assert_eq!(rm.len(), 1);
    let r = shell_solid(&s, &rm, 0.1e-3, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    assert!(r.is_valid());
    assert_eq!(r.count(ShapeType::Face), 83);
    assert!((vol(&r) * 1e9 - 3174.773).abs() < 0.5, "{} mm³", vol(&r) * 1e9);
    let halves = r.faces().iter().filter(|f| (f.area().unwrap() * 1e6 - 1.4275).abs() < 1e-3).count();
    assert_eq!(halves, 2);
}

/// Shell corpus case bdf2d677 (faces 5 and 9 removed, 8 mm inward) as its STEP imports: the slabs' fuse widens a vertex
/// to 0.073 mm, and with it put back to the STEP's tighter tolerance the common came back empty. Built as the case
/// itself is: 46151.070 mm³, 23 faces.
#[test]
fn a_shell_whose_slab_fuse_widens_a_vertex_builds_after_a_step_round_trip() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let s = read_brep(&dir.join("corpus-bdf2-input.brep")).unwrap();
    set_working_scale(1000.0).unwrap();
    let step = std::env::temp_dir().join(format!("bdf2-rt-{}-{:?}.step", std::process::id(), std::thread::current().id()));
    write_step_shapes(&step, std::slice::from_ref(&s), LengthUnit::Meter).unwrap();
    let imp = read_step(&step, LengthUnit::Meter);
    let _ = std::fs::remove_file(&step);
    let solid = imp.unwrap()[0].shape.solids()[0].clone();
    let all = solid.faces();
    let rm: Vec<Shape> = [5, 9]
        .iter()
        .map(|&i| {
            let c = s.faces()[i].centroid().unwrap();
            all.iter().min_by(|a, b| (a.centroid().unwrap() - c).length().total_cmp(&(b.centroid().unwrap() - c).length())).unwrap().clone()
        })
        .collect();
    let r = shell_solid(&solid, &rm, 0.008, ShellSide::Inside, ShellMethod::Auto).expect("the shell").shape;
    assert!(r.is_valid());
    assert_eq!(r.count(ShapeType::Face), 23);
    assert!((vol(&r) * 1e9 - 46151.07).abs() < 0.05, "{} mm³", vol(&r) * 1e9);
}

/// SHELL-IMPORTED-SLOT-OUTWARD: a block's elliptic hole, opened, 2 mm outward, and the same block read back from STEP,
/// where the hole's wall is a B-spline closed around: its rim runs on past the wall's own ends, in both the direct
/// builder's body.
#[test]
fn an_imported_slots_wall_goes_on_past_its_ends() {
    set_working_scale(1000.0).unwrap();
    let ell = Segment2d::Ellipse { center: DVec2::ZERO, major_radius: 6e-3, minor_radius: 4e-3, rotation: 0.0 };
    let foot = Plane::from_normal(DVec3::new(0.0, 0.0, -0.01), DVec3::Z);
    let tool = extrude(&make_face(&foot, &make_wire_2d(&foot, &[ell]).unwrap(), &[]).unwrap(), DVec3::Z * 0.04).unwrap().shape;
    let own = cut(&bx([-0.02, -0.015, 0.0], [0.02, 0.015, 0.02]), &tool).unwrap().shape.solids()[0].clone();
    let step = std::env::temp_dir().join(format!("slot-rt-{}-{:?}.step", std::process::id(), std::thread::current().id()));
    write_step_shapes(&step, std::slice::from_ref(&own), LengthUnit::Meter).unwrap();
    let read = read_step(&step, LengthUnit::Meter);
    let _ = std::fs::remove_file(&step);
    let read = read.unwrap()[0].shape.solids()[0].clone();
    for s in [own, read] {
        let hole = faces_where(&s, |c| c.x.abs() + c.y.abs() < 1e-6 && (c.z - 0.01).abs() < 1e-6);
        assert_eq!(hole.len(), 1);
        let r = shell_solid(&s, &hole, 2e-3, ShellSide::Outside, ShellMethod::Auto).expect("the shell").shape;
        assert_eq!(last_shell_path(), "quadrics");
        assert!(r.is_valid());
        assert_eq!((r.count(ShapeType::Face), r.count(ShapeType::Edge)), (14, 30));
        assert!((vol(&r) * 1e9 - 11602.41).abs() < 0.05, "{} mm³", vol(&r) * 1e9);
    }
}

/// SHELL-POINTED-CONE: a cone up to its tip, opened at its base, has its offset's own tip inside (live hollows it up to
/// its fill, 17.8885 mm for Ø40 x 40): the volumes are the difference of the two cones.
#[test]
fn a_pointed_cone_opened_at_its_base_is_hollowed_up_to_its_fill() {
    let _ = set_working_scale(1000.0);
    let cone = make_cone(&Plane::from_normal(DVec3::ZERO, DVec3::Z), 0.02, 0.0, 0.04, std::f64::consts::TAU).unwrap();
    let base = faces_where(&cone, |c| c.z.abs() < 1e-9);
    let slant = (0.02f64 / 0.04).atan();
    let volume = |h: f64| std::f64::consts::PI / 3.0 * (h * slant.tan()).powi(2) * h * 1e9;
    for (t, side) in [(1e-3, ShellSide::Inside), (17.5e-3, ShellSide::Inside), (17.878e-3, ShellSide::Inside), (2e-3, ShellSide::Outside)] {
        let r = shell_solid(&cone, &base, t, side, ShellMethod::Auto).unwrap().shape;
        let want = match side {
            ShellSide::Outside => volume(0.04 + t / slant.sin()) - volume(0.04),
            _ => volume(0.04) - volume(0.04 - t / slant.sin()),
        };
        assert_eq!((last_shell_path().as_str(), r.count(ShapeType::Face), r.is_valid()), ("quadrics", 3, true), "{t}");
        assert!((vol(&r) * 1e9 - want).abs() < 1e-3, "{t}: {} not {want} mm³", vol(&r) * 1e9);
    }
    assert!(shell_solid(&cone, &base, 18e-3, ShellSide::Inside, ShellMethod::Auto).is_err());
}

/// Fuzz shell f815832c (live 12-10, shell-gate-1210): a block's R6 hole, removed, runs out through a 45° slope and the
/// floor below it, shelled 0.5 mm inward. The slope's wall reaches the hole's own cylinder: live's 16 faces, the hole's
/// band one face of 25.282 mm² (its exact area; it was 7 faces, the slope's slab leaning off the hole, 0.64 mm³ short),
/// and a volume OCCT reads as on live's part, 2720.0511 mm³ (Onshape shows 2720.10; a loose ellipse's curve on the band
/// read 2719.86).
#[test]
fn a_hole_through_a_slope_keeps_its_cylinder_as_the_walls_rim() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let s = read_brep(&dir.join("fuzz-f815832c-input.brep")).unwrap();
    let is_cylinder = |f: &Shape| matches!(f.face_surface(), Ok(Surface::Cylinder { .. }));
    let rm: Vec<Shape> = s.faces().into_iter().filter(|f| is_cylinder(f)).collect();
    assert_eq!(rm.len(), 1);
    let r = shell_solid(&s, &rm, 0.5e-3, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    assert_eq!(r.count(ShapeType::Face), 16);
    assert!((vol(&r) * 1e9 - 2720.0511).abs() < 0.01, "{} mm³", vol(&r) * 1e9);
    let bands: Vec<f64> = r.faces().iter().filter(|f| is_cylinder(f)).map(|f| surface_properties(f).unwrap().mass * 1e6).collect();
    assert!(bands.iter().any(|a| (a - 25.2820).abs() < 1e-3), "{bands:?}");
}

/// Fuzz shell 1b21da33 (live 12-17, shell-fuzz-1217: 49 faces, 18598.695 mm³): 96 slabs, built again from outside
/// their faces within the retry's work bound (shell.cpp SLAB_WORK, 4.5 M steps) at a working scale of 1, 1.51 M steps
/// (Mac); at the app's 1000 the first try builds it (0 steps). A change that pushes it towards the bound fails here
/// rather than refusing the user's Shell.
#[test]
#[ignore = "T2: 96-slab Shell, 8-32 s"]
fn a_96_slab_fuzz_shell_stays_well_inside_the_slab_work_bound() {
    set_working_scale(1000.0).unwrap();
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/brep");
    let s = read_brep(&dir.join("touching-loops-1b21da33.brep")).unwrap();
    let faces = s.faces();
    let rm = vec![faces[11].clone(), faces[12].clone()];
    let areas: Vec<f64> = rm.iter().map(|f| surface_properties(f).unwrap().mass * 1e6).collect();
    assert!((areas[0] - 34.0637).abs() < 1e-3 && (areas[1] - 222.2683).abs() < 1e-3, "{areas:?}");
    // The sheets build it first, its cavity's floor one face with the step's own (live reads the sliver as two: 49).
    let r = with_blend_budget(600.0, || shell_solid(&s, &rm, 1e-3, ShellSide::Inside, ShellMethod::Auto)).unwrap().shape;
    assert_eq!((last_shell_path().as_str(), r.faces().len()), ("sheets", 48));
    assert!((vol(&r) * 1e9 - 18598.7154).abs() < 0.01, "{} mm³", vol(&r) * 1e9);
    let r = with_blend_budget(600.0, || shell_solid(&s, &rm, 1e-3, ShellSide::Inside, ShellMethod::Slabs)).unwrap().shape;
    let steps = last_slab_work();
    assert!(steps <= 1_656_000, "{steps} steps");
    // The lip behind the removed faces (SHELL-LIP-BEHIND-REMOVED-FACES) keeps it 17 mm³ above live's.
    assert!((vol(&r) * 1e9 - 18598.695).abs() < 0.001 * 18598.695, "{} mm³", vol(&r) * 1e9);
}

/// A boss rising off a sloped opening (shell-hang Shell 5's bosses): its walls run on down to the opening's plane, as
/// live's and OCCT's offset's do.
#[test]
fn a_boss_on_a_sloped_opening_keeps_its_walls_to_the_openings_plane() {
    let slope = Transform::Rotate { origin: DVec3::new(0.0, 0.0, 20.0), axis: DVec3::X, angle: -0.25 };
    let wedge = cut(&bx([0.0; 3], [40.0, 40.0, 30.0]), &bx([-10.0, -40.0, 20.0], [50.0, 80.0, 60.0]).transformed(&slope).unwrap()).unwrap().shape;
    let p = fuse(&wedge, &bx([15.0, 15.0, 0.0], [25.0, 25.0, 32.0])).unwrap().shape;
    let rm = faces_where(&p, |c| c.z > 1.0 && c.z < 20.5 && c.x > 1.0 && c.x < 39.0 && c.y > 1.0 && c.y < 39.0);
    assert_eq!(rm.len(), 1, "the slope");
    let (o, vo) = shelled(&p, &rm, 2.0, ShellSide::Inside, ShellMethod::Offset).expect("OCCT's offset");
    let (s, vs) = shelled(&p, &rm, 2.0, ShellSide::Inside, ShellMethod::Slabs).expect("the slabs");
    println!("offset {vo:.6} ({} faces), slabs {vs:.6} ({} faces)", o.faces().len(), s.faces().len());
    assert!(close(vs, vo), "slabs {vs} against the offset's {vo}");
    assert_eq!(s.faces().len(), o.faces().len());
}

/// shell-hang Shell 5 on our Part 2 after Shell 3 (faces 5 and 20 removed, 3 mm in): 128 slabs, the cavity cut one slab
/// at a time; live's part (live 11-29: 172908.326 mm³, 47 planes and 12 cylinders).
#[test]
#[ignore = "T2: 26 s"]
fn shellhang_shell5_is_lives_part() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let s = read_brep(&dir.join("shellhang-shell5-part2-input.brep")).unwrap();
    let all = s.faces();
    let _ = set_working_scale(1000.0);
    let r = shell_solid(&s, &[all[5].clone(), all[20].clone()], 0.003, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    let live = read_step(&dir.join("shellhang-shell5-part2-live.step"), LengthUnit::Meter).unwrap().remove(0).shape;
    let (a, b) = (vol(&cut(&live, &r).unwrap().shape) * 1e9, vol(&cut(&r, &live).unwrap().shape) * 1e9);
    assert!(a < 1e-3 && b < 1e-3, "live - ours {a} mm³, ours - live {b} mm³ (ours {} mm³)", vol(&r) * 1e9);
    assert_eq!(r.count(ShapeType::Face), 59);
}

/// shell-hang Shell 5 in the document: our Part 2 after Shell 3 as by_quadrics builds it now (faces 18 and 31 removed,
/// 3 mm in). OCCT's offset collapses to 3.5e-16 mm³ (was taken, the Shell failing); the slabs' cuts leave the cavity
/// touching itself along an edge, which ours declines until later slabs cut it away (7.7 -> 2.7 s on a Mac). Live's
/// part and faces (two walls' pieces our Boolean left 4.5e-12 rad apart merged).
#[test]
#[ignore = "T2: 20 s"]
fn shellhang_shell5_after_our_shell3_is_lives_part() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let s = read_brep(&dir.join("shellhang-shell5-after-shell3-input.brep")).unwrap();
    let all = s.faces();
    let _ = set_working_scale(1000.0);
    let r = shell_solid(&s, &[all[18].clone(), all[31].clone()], 0.003, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    let live = read_step(&dir.join("shellhang-shell5-part2-live.step"), LengthUnit::Meter).unwrap().remove(0).shape;
    let (a, b) = (vol(&cut(&live, &r).unwrap().shape) * 1e9, vol(&cut(&r, &live).unwrap().shape) * 1e9);
    assert!(a < 1e-3 && b < 1e-3, "live - ours {a} mm³, ours - live {b} mm³ (ours {} mm³)", vol(&r) * 1e9);
    assert_eq!(r.count(ShapeType::Face), 59);
}

/// A user's twisted hexagon vase (11-02): a loft through five regular hexagons on parallel planes, circumradii
/// 35 / 45 / 40 / 28 / 35 mm at z 0 / 30 / 60 / 90 / 120, each turned 15° more; six B-spline sides with sharp edges
/// between them, the two hexagon caps.
fn vase() -> Shape {
    let sections: Vec<Shape> = [(0.0, 35.0), (30.0, 45.0), (60.0, 40.0), (90.0, 28.0), (120.0, 35.0)]
        .iter()
        .enumerate()
        .map(|(k, &(z, r))| {
            let pts: Vec<DVec3> = (0..6).map(|i| {
                let a = (15.0 * k as f64 + 60.0 * i as f64).to_radians();
                DVec3::new(r * a.cos(), r * a.sin(), z)
            }).collect();
            make_polyline(&pts, true).unwrap()
        })
        .collect();
    loft(&sections, &LoftOptions { solid: true, ruled: false, closed: false, ..Default::default() }).unwrap().shape
}

/// A user's twisted hexagon vase (11-02), every Shell failing: our loft left ThruSections' 3.1 mm tolerances on its
/// side edges (their old curves on the replaced surfaces) and triple knots at the sections (C0 to OCCT though the
/// spline is C2). Live's loft (.x_t) shelled 1.6 mm, top removed, is live's shell both ways (live 1769: 47868.386 mm³,
/// 15 faces); ours shells outward (2 mm, the case that ran for minutes), 15 faces.
#[test]
fn a_twisted_vase_shells_as_live() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let s = read_parasolid(&dir.join("vase-live-loft.x_t"), LengthUnit::Millimeter).unwrap();
    let live = read_parasolid(&dir.join("vase-live-shelled.x_t"), LengthUnit::Millimeter).unwrap();
    let r = shell_solid(&s, &top(&s, 120.0), 1.6, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    // (Volume, area and faces: a Boolean against live's coincident offset walls takes 16-26 s.)
    let area = |x: &Shape| surface_properties(x).unwrap().mass;
    assert!((vol(&r) - vol(&live)).abs() < 0.05 && (area(&r) - area(&live)).abs() < 1e-5 * area(&live) && r.count(ShapeType::Face) == 15, "{} mm³ (live {}), {} mm² (live {}), {} faces", vol(&r), vol(&live), area(&r), area(&live), r.count(ShapeType::Face));
    // Outward the foot's corner lies past the sides, which run on as their own polynomials (live 1799's body).
    let out = read_parasolid(&dir.join("vase-shell2-outward-live.x_t"), LengthUnit::Millimeter).unwrap();
    let r = shell_solid(&s, &top(&s, 120.0), 2.0, ShellSide::Outside, ShellMethod::Auto).unwrap().shape;
    assert!((vol(&r) - vol(&out)).abs() < 0.1 && r.count(ShapeType::Face) == 15, "2 mm outward: {} mm³ (live {}), {} faces", vol(&r), vol(&out), r.count(ShapeType::Face));
    let v = vase();
    let r = shell_solid(&v, &top(&v, 120.0), 2.0, ShellSide::Outside, ShellMethod::Auto).unwrap_or_else(|e| panic!("2 mm outward: {e}")).shape;
    assert!(r.is_valid() && r.count(ShapeType::Face) == 15, "2 mm outward");
}

/// The vase with every section's corners rounded R5 (each hexagon offset 5 mm in, then 5 mm out with arcs): 12 sides,
/// line faces between arc faces.
fn smooth_vase() -> Shape {
    let sections: Vec<Shape> = [(0.0, 35.0), (30.0, 45.0), (60.0, 40.0), (90.0, 28.0), (120.0, 35.0)]
        .iter()
        .enumerate()
        .map(|(k, &(z, r))| {
            let pts: Vec<DVec3> = (0..6).map(|i| {
                let a = (15.0 * k as f64 + 60.0 * i as f64).to_radians();
                DVec3::new(r * a.cos(), r * a.sin(), z)
            }).collect();
            let hex = make_polyline(&pts, true).unwrap();
            let inner = offset_wire_2d(&hex, -5.0, JoinType::Intersection, false).unwrap();
            offset_wire_2d(&inner, 5.0, JoinType::Arc, false).unwrap()
        })
        .collect();
    loft(&sections, &LoftOptions { solid: true, ruled: false, closed: false, ..Default::default() }).unwrap().shape
}

/// The user's vase with rounded corners (11-02): every Shell failed after 30 s. Our loft gave each side face its own
/// chord-length parameters, so the line and arc faces met in different curves at up to 1.8°; and the direct path
/// placed a corner on a curved tangent edge along a straight line, fitted that edge's offset off both offsets, and
/// built no outward walls (the faces' offsets end where the vase's foot flares out). Now the loft's sides are tangent
/// and both ways build directly.
#[test]
fn a_smooth_twisted_vase_shells() {
    // Steps, not the 30 s of CPU, which a slow Windows runner ran into. Linux and the Mac take 76,415 outward (651 to
    // 689 inward), MSVC's build more than 115,000: a guard against a hang, not a count to hold.
    const SMOOTH_VASE_WORK: u64 = 1_000_000;
    // Each section's line and arc faces tangent along their edges: one side face, as live's (live 1782: 3 faces).
    let s = smooth_vase();
    assert_eq!(s.count(ShapeType::Face), 3);
    let faces = s.faces();
    let ef = s.edge_faces().unwrap();
    for (i, e) in s.edges().iter().enumerate() {
        let inf = e.edge_info().unwrap();
        if ef[i].len() != 2 || (inf.start.z - inf.end.z).abs() < 1.0 {
            continue; // a section's edge
        }
        for k in 0..=24 {
            let p = e.point_at(inf.first_param + (inf.last_param - inf.first_param) * k as f64 / 24.0).unwrap();
            let (a, b) = (faces[ef[i][0] as usize].normal_at_point(p).unwrap(), faces[ef[i][1] as usize].normal_at_point(p).unwrap());
            assert!(a.angle_between(b) < 1e-6, "sides meet at {} rad at z {}", a.angle_between(b), p.z);
        }
    }
    // Live 1782's Shells, 2 mm: inward 58695.0522, outward 63461.6237 mm³ (ours 0.66 / 2.40 off: our loft is 43 mm³ off
    // live's, which has one side face, LOFT-ONE-FACE; inward OCCT's offset, where it builds, agrees with ours to 1e-4).
    for (side, live) in [(ShellSide::Inside, 58695.0522), (ShellSide::Outside, 63461.6237)] {
        let shelled = || shell_solid(&s, &top(&s, 120.0), 2.0, side, ShellMethod::Auto);
        let (r, steps) = with_blend_budget(600.0, || with_work_counted("the smooth vase's Shell", SMOOTH_VASE_WORK, shelled));
        // Straight to stderr, which a passing test shows too: Windows' count is wanted.
        let _ = std::io::Write::write_all(&mut std::io::stderr(), format!("the smooth vase's Shell, {side:?}: {steps} steps\n").as_bytes());
        assert!(steps <= SMOOTH_VASE_WORK, "2 mm {side:?}: {steps} steps");
        let r = r.unwrap_or_else(|e| panic!("2 mm {side:?}: {e} ({steps} steps)")).shape;
        assert!(r.is_valid() && r.count(ShapeType::Face) == 5, "{side:?}: {} faces", r.count(ShapeType::Face));
        assert!((vol(&r) - live).abs() < 5e-5 * live, "{side:?}: {} mm³, live {live}", vol(&r));
    }
}

/// Every way of building the smooth vase's Shell, inward and outward (SWEEP_M = offset / quadrics, SWEEP_T = 1.6,2,...).
#[test]
#[ignore = "T2: probe"]
fn smooth_vase_sweep_probe() {
    // (SWEEP_VASE=sharp: the hexagons' vase.)
    let s = if std::env::var("SWEEP_VASE").is_ok_and(|v| v == "sharp") { vase() } else { smooth_vase() };
    for (m, method) in [("offset", ShellMethod::Offset), ("quadrics", ShellMethod::Quadrics)].into_iter().filter(|(m, _)| std::env::var("SWEEP_M").map(|x| x == *m).unwrap_or(true)) {
        for t in std::env::var("SWEEP_T").map(|v| v.split(',').map(|x| x.parse().unwrap()).collect::<Vec<f64>>()).unwrap_or(vec![1.0, 1.6, 1.8, 1.9, 2.0, 2.2, 2.5, 3.0]) {
            for side in [ShellSide::Inside, ShellSide::Outside] {
                let t0 = std::time::Instant::now();
                match shell_solid(&s, &top(&s, 120.0), t, side, method) {
                    Ok(r) => println!("{m} {t} {side:?}: {:.6} mm3, {} faces, valid {}, {:.0} ms", vol(&r.shape), r.shape.count(ShapeType::Face), r.shape.is_valid(), t0.elapsed().as_secs_f64() * 1e3),
                    Err(e) => println!("{m} {t} {side:?}: {e} ({:.0} ms)", t0.elapsed().as_secs_f64() * 1e3),
                }
            }
        }
    }
}

#[test]
#[ignore = "T2: probe"]
fn smooth_vase_live_loft_probe() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let s = read_parasolid(&dir.join("vase-smooth-live-loft.x_t"), LengthUnit::Millimeter).unwrap();
    let live = read_parasolid(&dir.join("vase-smooth-live-shelled.x_t"), LengthUnit::Millimeter).unwrap();
    println!("live loft {} faces {} edges, {:.6} mm3, valid {}; live shell {:.6} mm3, {} faces", s.count(ShapeType::Face), s.count(ShapeType::Edge), vol(&s), s.is_valid(), vol(&live), live.count(ShapeType::Face));
    for (t, side) in [(1.6, ShellSide::Inside), (2.0, ShellSide::Inside), (2.0, ShellSide::Outside)] {
        let t0 = std::time::Instant::now();
        match shell_solid(&s, &top(&s, 120.0), t, side, ShellMethod::Auto) {
            Ok(r) => {
                let diff = |a: &Shape, b: &Shape| cut(a, b).map_or_else(|e| format!("({e})"), |c| format!("{:.6}", vol(&c.shape)));
                let d = if t == 1.6 { format!(", live - ours {}, ours - live {}", diff(&live, &r.shape), diff(&r.shape, &live)) } else { String::new() };
                println!("{t} {side:?}: {:.6} mm3, {} faces, valid {}, {:.0} ms via {}{d}", vol(&r.shape), r.shape.count(ShapeType::Face), r.shape.is_valid(), t0.elapsed().as_secs_f64() * 1e3, last_shell_path())
            }
            Err(e) => println!("{t} {side:?}: {e} ({:.0} ms)", t0.elapsed().as_secs_f64() * 1e3),
        }
    }
}

#[test]
#[ignore = "T2: probe"]
fn smooth_vase_loft_probe() {
    let s = smooth_vase();
    println!("smooth vase loft: {} faces, {} edges, {:.4} mm3 (live 437833.2291, {:+.4}), valid {}", s.count(ShapeType::Face), s.count(ShapeType::Edge), vol(&s), vol(&s) - 437833.2291, s.is_valid());
}

/// The shell corpus's 1814db9f (a fuzz part, its cylindrical face removed, 25 mm inward): live fails it ("Could not
/// shell part with selections.", 2 ms; live REQUESTS 12:40), and so does ours, before any route: its walls fill the
/// part (the slab route took 4 s to shave 296 mm³ off it).
#[test]
fn a_fuzz_shell_live_refuses_fails() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let s = read_brep(&dir.join("corpus-1814-input.brep")).unwrap();
    set_working_scale(1000.0).unwrap();
    let Err(e) = shell_solid(&s, &[s.faces()[5].clone()], 0.025, ShellSide::Inside, ShellMethod::Auto) else { panic!("built") };
    assert!(e.to_string().contains("the walls fill the part"), "{e}");
}

/// The shell corpus's 2ada6f43 (live2's fuzz Shells 12-17, its top removed, 5 mm inward): live 27198.756 mm³ in 21 faces
/// from its import of 42670.893 mm³, ours 42669.852 (1.04 less) with its hole's 1 mm rim round in two halves (live one
/// face). The round and the part's 5 mm round under the opening vanish in the wall; the slab route failed.
#[test]
fn a_hole_rims_round_vanishes_in_a_thicker_wall() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let s = read_brep(&dir.join("corpus-2ada-input.brep")).unwrap();
    set_working_scale(1000.0).unwrap();
    let r = shell_solid(&s, &[s.faces()[7].clone()], 0.005, ShellSide::Inside, ShellMethod::Auto).expect("the shell").shape;
    assert!(r.is_valid());
    let v = vol(&r) * 1e9;
    assert!((v - (27198.756 - 1.041)).abs() < 0.05, "{v} mm³");
    assert_eq!(r.count(ShapeType::Face), 22);
    // The rim's circle is one arc there, not two with nothing else at their joint (SHELL-TWO-VALENT-VERTEX).
    let joint = DVec3::new(0.009, 0.0199, 0.02);
    assert!(!r.vertices().iter().any(|v| v.vertex_point().unwrap().distance(joint) < 2e-5), "the rim's arc is in two pieces");
}

/// The shell corpus's ae90ae72 (live2's fuzz Shells, face 4 removed, 0.1 mm inward): live 2501.403 mm³ (evVolume) in 54
/// faces. Where a groove reaches the chamfer under the top, its corner's five planes (two of them one plane) have offsets
/// meeting in no point: three corners on the top's offset, two short edges between them. The slab route failed.
#[test]
fn a_grooves_corner_at_a_chamfer_offsets_to_three_corners() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let s = read_brep(&dir.join("corpus-ae90-input.brep")).unwrap();
    set_working_scale(1000.0).unwrap();
    let r = shell_solid(&s, &[s.faces()[4].clone()], 0.0001, ShellSide::Inside, ShellMethod::Auto).expect("the shell").shape;
    assert!(r.is_valid());
    let v = vol(&r) * 1e9;
    assert!((v - 2501.403).abs() < 0.05, "{v} mm³");
    assert_eq!(r.count(ShapeType::Face), 54);
}

/// Bool sweep seed 1420: two fused cylinders, hollowed 2.3622 mm outward. Unify threw on the cylinders put on one
/// frame; the shell is built from the unframed fuse, as OCCT's offset builds it (21824.262 mm³, 12 faces).
#[test]
fn two_fused_cylinders_hollowed_outward_shell() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let s = read_brep(&dir.join("sweep-1420-input.brep")).unwrap();
    set_working_scale(1000.0).unwrap();
    let r = shell_solid(&s, &[], 0.0023622, ShellSide::Outside, ShellMethod::Auto).expect("the hollow").shape;
    assert!(r.is_valid());
    let v = vol(&r) * 1e9;
    assert!((v - 21824.262).abs() < 0.01, "{v} mm³");
    assert_eq!(r.count(ShapeType::Face), 12);
}

/// Outward with a hole's whole wall removed: the walls stop at the hole's own cylinder, a flat ring at each end (box
/// 44 x 44 x 9 less the plate, both with the Ø16 hole).
#[test]
fn an_outward_shell_opens_a_holes_whole_wall() {
    let s = cut(&bx([0.0; 3], [40.0, 40.0, 5.0]), &cyl_z(20.0, 20.0, -1.0, 8.0, 7.0)).unwrap().shape;
    let hole: Vec<Shape> = s.faces().into_iter().filter(|f| matches!(f.face_surface(), Ok(Surface::Cylinder { .. }))).collect();
    let want = 44.0 * 44.0 * 9.0 - 40.0 * 40.0 * 5.0 - std::f64::consts::PI * 64.0 * 4.0;
    for m in [ShellMethod::Quadrics, ShellMethod::Auto] {
        let (r, v) = shelled(&s, &hole, 2.0, ShellSide::Outside, m).expect("the shell");
        assert!(close(v, want), "{m:?}: {v}, {want} by hand");
        assert_eq!(r.count(ShapeType::Face), 14, "{m:?}");
    }
}

/// motor-mount-jack outward, the round face at (0, -11.7571, 25) mm removed: Linux ran 30 s into "no solid" where the
/// Mac had OCCT's offset (32192.330, 14589.336 and 6894.206 mm³). A rim marched on a cylinder and a cone, and a
/// circle that crosses its surfaces' seams. (The part as Linux makes it, the tube's seam 45 degrees from the opened bore:
/// at 2 mm the bore's opening is wider than that, and the wall's seam goes elsewhere.)
#[test]
fn a_motor_mounts_round_face_opened_outward() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let s = read_brep(&dir.join("motor-mount-jack-input.brep")).unwrap();
    set_working_scale(1000.0).unwrap();
    let rm = [s.faces()[11].clone()];
    for (t, want) in [(2.0, 32192.33), (1.0, 14589.34), (0.5, 6894.21)] {
        let (r, v) = shelled(&s, &rm, t * 1e-3, ShellSide::Outside, ShellMethod::Quadrics).expect("the shell");
        let v = v * 1e9;
        assert!((v - want).abs() < 0.05, "{t} mm: {v} mm³, {want} by OCCT's offset");
        assert_eq!(r.count(ShapeType::Face), 32, "{t} mm");
    }
}

/// shell-hang's Shell 3 (live 1761: 177929.974087 mm³, 42 faces, one shell, no face meeting itself).
#[test]
#[ignore = "T2: probe"]
fn shellhang_shell3_probe() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let s = read_step(&dir.join("shellhang-shell3-input.step"), LengthUnit::Millimeter).unwrap().remove(0).shape;
    let rm = faces_where(&s, |c| (c - DVec3::new(0.5316, 24.7526, -20.0)).length() < 0.01);
    println!("input {:.6} mm3, {} faces; removing {}", vol(&s), s.count(ShapeType::Face), rm.len());
    let t0 = std::time::Instant::now();
    let r = shell_solid(&s, &rm, 5.0, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    let ef = r.edge_faces().unwrap();
    let slits: Vec<usize> = (0..ef.len()).filter(|&i| ef[i].len() == 2 && ef[i][0] == ef[i][1] && matches!(r.faces()[ef[i][0] as usize].face_surface(), Ok(Surface::Plane(_)))).collect();
    println!("{:.6} mm3 (live 177929.974087), {} faces, {} shells, valid {}, {:.0} ms via {}; slit edges {:?}", vol(&r), r.count(ShapeType::Face), r.count(ShapeType::Shell), r.is_valid(), t0.elapsed().as_secs_f64() * 1e3, last_shell_path(), slits);
}

/// Live 1794 (qa SHELL-INNER-OFFSET-DELTA): a fuzz part of 0.1-0.2 mm slabs, the face removed the bottom of one: every
/// inward Shell fails in Parasolid (nothing behind the opening to hollow), outward 3 mm builds. Ours built a wall.
#[test]
fn an_opening_with_nothing_behind_it_fails_as_live() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let s = read_step(&dir.join("sid-shell2-input.step"), LengthUnit::Millimeter).unwrap().remove(0).shape;
    let rm = faces_where(&s, |c| (c - DVec3::new(30.515171, 20.052576, -19.4)).length() < 1e-3);
    assert_eq!(rm.len(), 1);
    for t in [3.0, 0.5] {
        assert!(shell_solid(&s, &rm, t, ShellSide::Inside, ShellMethod::Auto).is_err(), "{t} mm inward built");
    }
    assert!(shell_solid(&s, &rm, 3.0, ShellSide::Outside, ShellMethod::Auto).is_ok(), "outward");
}

/// Bool sweep seed 2115 (a can with a pocket in its side; OCCT's copy of the part and ours, which orders its faces
/// differently): the pocket's floor and one side removed, 2.54 mm inward. The slabs' one fuse dropped the filler at the
/// pocket's concave corner (a hole in the wall, 73 mm³ less). Then the clip that keeps a kept face's wall out of an
/// opening took the can's whole cylinder for concave to the pocket's side (the cylinder's centroid, on its axis, in
/// front of it) and cut 68.3 mm³ of the can's wall behind it; they meet along a convex edge. Live (shell sweep 12-12):
/// 22780.185 mm³ in 22 faces.
#[test]
fn a_shell_keeps_the_filler_at_a_pockets_corner() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    set_working_scale(1000.0).unwrap();
    for (input, picks) in [("sweep-2115-input.brep", [3, 8]), ("seed2115-ours-input.brep", [8, 9])] {
        let s = read_brep(&dir.join(input)).unwrap();
        let fs = s.faces();
        let r = shell_solid(&s, &[fs[picks[0]].clone(), fs[picks[1]].clone()], 0.00254, ShellSide::Inside, ShellMethod::Auto).expect("the shell").shape;
        assert!(r.is_valid(), "{input}");
        let v = vol(&r) * 1e9;
        assert!((v - 22780.185).abs() < 0.01 && r.count(ShapeType::Face) == 22, "{input}: {v} mm³, {} faces", r.count(ShapeType::Face));
    }
}

/// Bool sweep seed 2262: a chamfered sliver shelled 0.5 mm outward. A wall's section comes in Bézier pieces, shown as
/// one edge as its B-spline pieces are (76/179/105, as the same Shell of OCCT's copy of the part shows).
#[test]
fn a_shells_section_in_bezier_pieces_shows_as_one_edge() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let s = read_brep(&dir.join("sweep-2262-input.brep")).unwrap();
    set_working_scale(1000.0).unwrap();
    let r = shell_solid(&s, &[s.faces()[0].clone()], 0.0005, ShellSide::Outside, ShellMethod::Auto).expect("the shell").shape;
    let t = r.shown_topology().unwrap();
    assert_eq!((t.face_count(), t.edge_count(), t.vertex_count()), (76, 179, 105));
}

/// Bool sweep seed 2294: a thin D-shaped plate shelled hollow 0.5 mm outward. Unify broke the slabs' result with its
/// cylinder faces put on one frame, and the 53 split faces stayed; unframed it gives OCCT's 8 (8/12/8, 434.653 mm³).
#[test]
fn a_hollow_shell_of_a_d_shaped_plate_keeps_eight_faces() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let s = read_brep(&dir.join("sweep-2294-input.brep")).unwrap();
    set_working_scale(1000.0).unwrap();
    let r = shell_solid(&s, &[], 0.0005, ShellSide::Outside, ShellMethod::Auto).expect("the shell").shape;
    assert!(r.is_valid());
    assert!((vol(&r) * 1e9 - 434.653).abs() < 0.01, "{}", vol(&r) * 1e9);
    let t = r.shown_topology().unwrap();
    assert_eq!((t.face_count(), t.edge_count(), t.vertex_count()), (8, 12, 8));
}

/// Bool sweep seed 1479: a plate with a slot shelled hollow 0.8 mm outward. OCCT's offset came out with 1 mm vertex
/// tolerances, the 0.33 mm slot's corners run together (22/53/32); the slabs keep its 12 edges and 8 corners.
#[test]
fn a_hollow_shell_keeps_a_narrow_slots_corners() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let s = read_brep(&dir.join("sweep-1479-input.brep")).unwrap();
    set_working_scale(1000.0).unwrap();
    let r = shell_solid(&s, &[], 0.0008, ShellSide::Outside, ShellMethod::Auto).expect("the shell").shape;
    assert!(r.is_valid());
    assert!((vol(&r) * 1e9 - 765.312).abs() < 0.01, "{}", vol(&r) * 1e9);
    let t = r.shown_topology().unwrap();
    assert_eq!((t.face_count(), t.edge_count(), t.vertex_count()), (22, 54, 36));
}

/// shell-hang's Shell 5 (live 1795: OK in 0.3 s, 175040.1025 mm³, 52 faces, one body).
#[test]
#[ignore = "T2: probe"]
fn shellhang_shell5_probe() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let s = read_step(&dir.join("shellhang-shell5-input.step"), LengthUnit::Millimeter).unwrap().remove(0).shape;
    let only2 = std::env::var_os("SHELL5_ONLY2").is_some();
    let rm = faces_where(&s, |c| (!only2 && (c - DVec3::new(-57.5, -37.0, 0.0)).length() < 1e-3) || (c - DVec3::new(2.509939, -4.556823, 9.985755)).length() < 1e-3);
    let live = read_parasolid(&dir.join("shellhang-shell5-live.x_t"), LengthUnit::Millimeter).unwrap();
    println!("input {:.4} mm3 {} faces; removing {}; live {:.4} mm3 {} faces", vol(&s), s.count(ShapeType::Face), rm.len(), vol(&live), live.count(ShapeType::Face));
    let t0 = std::time::Instant::now();
    match shell_solid(&s, &rm, 3.0, ShellSide::Inside, ShellMethod::Auto) {
        Ok(r) => {
            println!("ours {:.4} mm3, {} faces, valid {}, {:.0} ms via {}; live - ours {:.4}, ours - live {:.4}", vol(&r.shape), r.shape.count(ShapeType::Face), r.shape.is_valid(), t0.elapsed().as_secs_f64() * 1e3, last_shell_path(), vol(&cut(&live, &r.shape).unwrap().shape), vol(&cut(&r.shape, &live).unwrap().shape));
            let inp: Vec<(DVec3, f64)> = s.faces().iter().map(|f| (f.centroid().unwrap(), surface_properties(f).unwrap().mass)).collect();
            for f in r.shape.faces() {
                let (c, a) = (f.centroid().unwrap(), surface_properties(&f).unwrap().mass);
                if !inp.iter().any(|(c2, a2)| (c - *c2).length() < 1e-4 && (a - a2).abs() < 1e-4) {
                    let b = f.bounding_box(true).unwrap();
                    println!("NEW {} area {a:.4} centre ({:.3}, {:.3}, {:.3}) normal {:.4?} box {:.3?} .. {:.3?}", format!("{:?}", f.face_surface().ok()).chars().take(9).collect::<String>(), c.x, c.y, c.z, f.normal_at_point(c).ok(), b.min, b.max);
                }
            }
            for d in [cut(&r.shape, &live).unwrap().shape, cut(&live, &r.shape).unwrap().shape] {
                for p in d.solids() {
                    let b = p.bounding_box(true).unwrap();
                    println!("diff piece {:.4} mm3 in {:?} .. {:?}", vol(&p), b.min, b.max);
                }
                println!("--");
            }
        }
        Err(e) => println!("ours: {e} ({:.0} ms)", t0.elapsed().as_secs_f64() * 1e3),
    }
}

#[test]
#[ignore = "T2: probe"]
fn twisted_vase_cut_time_probe() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let s = read_parasolid(&dir.join("vase-live-loft.x_t"), LengthUnit::Millimeter).unwrap();
    let live = read_parasolid(&dir.join("vase-live-shelled.x_t"), LengthUnit::Millimeter).unwrap();
    for (m, method) in [("offset", ShellMethod::Offset), ("quadrics", ShellMethod::Quadrics)] {
        let t0 = std::time::Instant::now();
        let r = shell_solid(&s, &top(&s, 120.0), 1.6, ShellSide::Inside, method).unwrap().shape;
        let t1 = std::time::Instant::now();
        let a = vol(&cut(&live, &r).unwrap().shape);
        let t2 = std::time::Instant::now();
        let b = vol(&cut(&r, &live).unwrap().shape);
        let t3 = std::time::Instant::now();
        println!("{m}: shell {:.0} ms, live - ours {a:.4} in {:.0} ms, ours - live {b:.4} in {:.0} ms, kinds {:?}", (t1 - t0).as_secs_f64() * 1e3, (t2 - t1).as_secs_f64() * 1e3, (t3 - t2).as_secs_f64() * 1e3, r.faces().iter().map(|f| format!("{:?}", f.face_surface().ok()).chars().take(10).collect::<String>()).collect::<Vec<_>>());
    }
}

/// Live 1799: the sharp vase's 2 mm Shells as live's bodies (live's loft shelled here, each way).
#[test]
#[ignore = "T2: probe"]
fn sharp_vase_2mm_probe() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let s = read_parasolid(&dir.join("vase-live-loft.x_t"), LengthUnit::Millimeter).unwrap();
    for (side, file) in [(ShellSide::Outside, "vase-shell2-outward-live.x_t"), (ShellSide::Inside, "vase-shell2-inward-live.x_t")] {
        let live = read_parasolid(&dir.join(file), LengthUnit::Millimeter).unwrap();
        for (m, method) in [("auto", ShellMethod::Auto), ("offset", ShellMethod::Offset), ("quadrics", ShellMethod::Quadrics)] {
            match shell_solid(&s, &top(&s, 120.0), 2.0, side, method) {
                Ok(r) => println!("{side:?} {m}: {:.4} mm3 (live {:.4}, {:+.4}), {} faces", vol(&r.shape), vol(&live), vol(&r.shape) - vol(&live), r.shape.count(ShapeType::Face)),
                Err(e) => println!("{side:?} {m}: {e}"),
            }
        }
    }
}

/// SHELL-HANG-5: live's result face by face against the input (which faces stay, which are new).
#[test]
#[ignore = "T2: probe"]
fn shellhang_shell5_faces_probe() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let s = read_step(&dir.join("shellhang-shell5-input.step"), LengthUnit::Millimeter).unwrap().remove(0).shape;
    let live = read_parasolid(&dir.join("shellhang-shell5-live.x_t"), LengthUnit::Millimeter).unwrap();
    let desc = |f: &Shape| {
        let c = f.centroid().unwrap();
        let a = surface_properties(f).unwrap().mass;
        let k: String = format!("{:?}", f.face_surface().ok()).chars().take(9).collect();
        (c, a, k)
    };
    let inp: Vec<_> = s.faces().iter().map(desc).collect();
    println!("input {} faces, live {} faces, {} solids, {} shells", inp.len(), live.count(ShapeType::Face), live.count(ShapeType::Solid), live.count(ShapeType::Shell));
    for f in live.faces() {
        let (c, a, k) = desc(&f);
        let same = inp.iter().any(|(c2, a2, _)| (c - *c2).length() < 1e-4 && (a - a2).abs() < 1e-4);
        if same {
            println!("kept {k} area {a:.4} centre ({:.3}, {:.3}, {:.3})", c.x, c.y, c.z);
        } else {
            let b = f.bounding_box(true).unwrap();
            println!("NEW  {k} area {a:.4} centre ({:.3}, {:.3}, {:.3}) normal {:?} box {:?} .. {:?}", c.x, c.y, c.z, f.normal_at_point(c).ok(), b.min, b.max);
        }
    }
    for (c, a, k) in &inp {
        if !live.faces().iter().any(|f| { let (c2, a2, _) = desc(f); (*c - c2).length() < 1e-4 && (a - a2).abs() < 1e-4 }) {
            println!("input face gone or changed: {k} area {a:.4} centre ({:.3}, {:.3}, {:.3})", c.x, c.y, c.z);
        }
    }
}

/// SHELL-HANG-5: the input faces over the strip where our pocket's ceiling differs from live's.
#[test]
#[ignore = "T2: probe"]
fn shellhang_shell5_strip_probe() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let s = read_step(&dir.join("shellhang-shell5-input.step"), LengthUnit::Millimeter).unwrap().remove(0).shape;
    for f in s.faces() {
        let b = f.bounding_box(true).unwrap();
        if b.max.y < -13.0 || b.min.y > -8.0 || b.max.z < 13.0 {
            continue;
        }
        let c = f.centroid().unwrap();
        let n = f.normal_at_point(c).ok();
        println!("{} area {:.4} centre ({:.3}, {:.3}, {:.3}) normal {n:?} box {:?} .. {:?}", format!("{:?}", f.face_surface().ok()).chars().take(9).collect::<String>(), surface_properties(&f).unwrap().mass, c.x, c.y, c.z, b.min, b.max);
    }
}

/// The fuzz Shell corpus (SHELL_CORPUS=<dir> of <case>.brep + <case>.txt: "face <n>" lines from 0, then "shell
/// thickness <t> outward <0|1> method <m>"): each case's volume, faces, time, path, edges, vertices and history digest,
/// one line per case, on 4 threads (or SHELL_THREADS; tools/bool/gate-host.py's Shell check: ours against NOSHAPE_BOOL_RUST=0). SHELL_RESULTS=<dir>
/// also writes each result there; SHELL_WALLS=1 measures each result's walls (say_walls); SHELL_SCALE=<k> sets the working
/// scale, SHELL_SECONDS=<s> how long a Shell may take. SHELL_BUILT=<dir> only measures the walls of the results in there.
#[test]
#[ignore = "T2: corpus probe"]
fn shell_corpus_probe() {
    let Some(dir) = std::env::var_os("SHELL_CORPUS") else { return };
    let mut cases: Vec<std::path::PathBuf> = std::fs::read_dir(&dir).unwrap().filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "txt")).collect();
    cases.sort();
    assert!(!cases.is_empty(), "no cases in {}", dir.display());
    println!(); // (libtest leaves its own line open on one processor)
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..std::env::var("SHELL_THREADS").ok().and_then(|n| n.parse().ok()).unwrap_or(4) {
            s.spawn(|| loop {
                if let Some(k) = std::env::var("SHELL_SCALE").ok().and_then(|k| k.parse().ok()) {
                    set_working_scale(k).unwrap();
                }
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(txt) = cases.get(i) else { break };
                let spec = std::fs::read_to_string(txt).unwrap();
                let Ok(solid) = read_brep(&txt.with_extension("brep")) else { continue };
                let faces = solid.faces();
                let rm: Vec<Shape> = spec.lines().filter_map(|l| l.strip_prefix("face ")).filter_map(|n| n.trim().parse::<usize>().ok()).filter_map(|n| faces.get(n).cloned()).collect();
                let Some(head) = spec.lines().find(|l| l.starts_with("shell ")) else { continue };
                let w: Vec<&str> = head.split_whitespace().collect();
                let (t, out) = (w[2].parse::<f64>().unwrap(), w[4] == "1");
                if let Some(built) = std::env::var_os("SHELL_BUILT") {
                    let name = txt.file_stem().unwrap().to_string_lossy().to_string();
                    say_walls(&name, &solid, &rm, t, &read_brep(&std::path::Path::new(&built).join(format!("{name}.brep"))).unwrap());
                    continue;
                }
                let t0 = std::time::Instant::now();
                let shelled = || shell_solid(&solid, &rm, t, if out { ShellSide::Outside } else { ShellSide::Inside }, if std::env::var_os("SHELL_SHEETS").is_some() { ShellMethod::Sheets } else { ShellMethod::Auto });
                let r = match std::env::var("SHELL_SECONDS").ok().and_then(|n| n.parse().ok()) {
                    Some(seconds) => with_blend_budget(seconds, shelled),
                    None => shelled(),
                };
                let ms = t0.elapsed().as_secs_f64() * 1e3;
                let name = txt.file_stem().unwrap().to_string_lossy().to_string();
                match r {
                    Ok(r) => {
                        // (Its history as one digest, each record's output named by its box to 1 um, not its index:
                        // two results alike but for their shapes' order give the same.)
                        let at = |k: ShapeType, i: u32| -> String {
                            let Some(Ok(b)) = r.shape.sub_shapes(k).get(i as usize).map(|x| x.bounding_box(true)) else { return format!("{k:?} {i}") };
                            let q = |x: f64| (x * 1e6).round() as i64;
                            format!("{k:?} {} {} {} {} {} {}", q(b.min.x), q(b.min.y), q(b.min.z), q(b.max.x), q(b.max.y), q(b.max.z))
                        };
                        let mut recs: Vec<String> = r.history.records.iter().map(|x| format!("{} {:?} {} {:?} {}", x.arg, x.input_kind, x.input_index, x.relation, at(x.output_kind, x.output_index))).collect();
                        recs.sort();
                        let mut h = std::collections::hash_map::DefaultHasher::new();
                        std::hash::Hash::hash(&recs, &mut h);
                        if let Some(dir) = std::env::var_os("SHELL_RESULTS") {
                            write_brep(&r.shape, &std::path::Path::new(&dir).join(format!("{name}.brep"))).unwrap();
                            std::fs::write(std::path::Path::new(&dir).join(format!("{name}.history")), recs.join("\n")).unwrap();
                        }
                        if std::env::var_os("SHELL_WALLS").is_some() {
                            say_walls(&name, &solid, &rm, t, &r.shape);
                        }
                        let n = |k| r.shape.count(k);
                        println!("case {name} ok {:.9e} {} {ms:.0} path {} edges {} vertices {} history {:016x}", vol(&r.shape), n(ShapeType::Face), last_shell_path(), n(ShapeType::Edge), n(ShapeType::Vertex), std::hash::Hasher::finish(&h))
                    }
                    Err(e) => println!("case {name} err {} {ms:.0}", e.to_string().chars().take(60).collect::<String>()),
                }
            });
        }
    });
}

/// Each body of the results in SHELL_BODIES=<dir> (shell_corpus_probe's SHELL_RESULTS): `body <case> <i> <volume> <shells>`,
/// for tools/bool/gate-host.py's check that no Shell takes less out than main's.
#[test]
#[ignore = "T2: corpus probe"]
fn shell_bodies_probe() {
    let Some(dir) = std::env::var_os("SHELL_BODIES") else { return };
    let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "brep")).collect();
    files.sort();
    for f in &files {
        for (i, b) in read_brep(f).unwrap().solids().iter().enumerate() {
            println!("body {} {i} {:.9e} {}", f.file_stem().unwrap().to_string_lossy(), vol(b), b.count(ShapeType::Shell));
        }
    }
}

/// One corpus case (SHELL_CASE=<dir>/<case>) as STEP (SHELL_EXPORT=<file>, millimetres) with its removed faces and
/// both Shells (with and without the opening clip), for asking live.
#[test]
#[ignore = "T2: corpus probe"]
fn shell_corpus_case_probe() {
    let Some(case) = std::env::var_os("SHELL_CASE") else { return };
    let case = std::path::PathBuf::from(case);
    let spec = std::fs::read_to_string(case.with_extension("txt")).unwrap();
    let solid = read_brep(&case.with_extension("brep")).unwrap();
    let faces = solid.faces();
    let rm: Vec<Shape> = spec.lines().filter_map(|l| l.strip_prefix("face ")).filter_map(|n| n.trim().parse::<usize>().ok()).filter_map(|n| faces.get(n).cloned()).collect();
    let head = spec.lines().find(|l| l.starts_with("shell ")).unwrap();
    let t: f64 = head.split_whitespace().nth(2).unwrap().parse().unwrap();
    println!("solid {:.6} mm3, {} faces, thickness {} mm", vol(&solid) * 1e9, faces.len(), t * 1e3);
    for f in &rm {
        let c = f.centroid().unwrap();
        println!("removed: centre {:?} mm, normal {:?}, area {:.6} mm2", c * 1e3, f.normal_at_point(c).ok(), f.area().unwrap() * 1e6);
    }
    if let Some(out) = std::env::var_os("SHELL_EXPORT") {
        write_step(std::path::Path::new(&out), &[ExportShape { shape: solid.clone(), name: Some("case".into()), color: None }], LengthUnit::Meter).unwrap();
    }
    for clip in [true, false] {
        // SAFETY: the probe runs alone (T2, one test).
        unsafe {
            if clip { std::env::remove_var("NOSHAPE_SHELL_NO_OPENING_CLIP") } else { std::env::set_var("NOSHAPE_SHELL_NO_OPENING_CLIP", "1") }
        }
        let t0 = std::time::Instant::now();
        let r = shell_solid(&solid, &rm, t, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
        println!("clip {clip}: {:.6} mm3, {} faces, {:.0} ms", vol(&r) * 1e9, r.count(ShapeType::Face), t0.elapsed().as_secs_f64() * 1e3);
    }
}

/// SHELL-SLOW: everyday parts with concave edges (a step, a pocket, a boss): each Shell's path and time.
#[test]
#[ignore = "T2: timing probe"]
fn everyday_concave_shell_times_probe() {
    let step = cut(&bx([0.0; 3], [60.0, 40.0, 20.0]), &bx([30.0, -1.0, 10.0], [61.0, 41.0, 21.0])).unwrap().shape;
    let pocket = cut(&bx([0.0; 3], [80.0, 50.0, 10.0]), &bx([20.0, 15.0, 5.0], [60.0, 35.0, 11.0])).unwrap().shape;
    let rounded = {
        let v = edges_where(&pocket, |i| (i.start.z - i.end.z).abs() > 1e-6 && i.start.x > 1.0 && i.start.x < 79.0 && i.start.y > 1.0 && i.start.y < 49.0);
        fillet(&pocket, &v, 3.0).unwrap().shape
    };
    let boss = fuse(&bx([0.0; 3], [80.0, 50.0, 10.0]), &cyl_z(40.0, 25.0, 10.0, 8.0, 10.0)).unwrap().shape;
    let step_round = {
        let e = edges_where(&step, |i| (i.start.x - 30.0).abs() < 1e-6 && (i.end.x - 30.0).abs() < 1e-6 && (i.start.z - 10.0).abs() < 1e-6 && (i.end.z - 10.0).abs() < 1e-6);
        fillet(&step, &e, 2.0).unwrap().shape
    };
    let bottom = |s: &Shape| faces_where(s, |c| c.z.abs() < 1e-6);
    let cases: Vec<(&str, Shape, Vec<Shape>, f64)> = vec![
        ("step, top removed", step.clone(), faces_where(&step, |c| (c.z - 20.0).abs() < 1e-6), 2.0),
        ("step, bottom removed", step.clone(), bottom(&step), 2.0),
        ("pocket plate, bottom removed", pocket.clone(), bottom(&pocket), 1.5),
        ("pocket R3 corners, bottom removed", rounded.clone(), bottom(&rounded), 1.5),
        ("boss plate, bottom removed", boss.clone(), bottom(&boss), 2.0),
        ("step R2 concave edge, top removed", step_round.clone(), faces_where(&step_round, |c| (c.z - 20.0).abs() < 1e-6), 2.0),
    ];
    for (name, s, rm, t) in cases {
        let t0 = std::time::Instant::now();
        let r = shell_solid(&s, &rm, t, ShellSide::Inside, ShellMethod::Auto);
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        match r {
            Ok(r) => println!("{name}: {:.6} mm3, {} faces, {ms:.0} ms via {}", vol(&r.shape), r.shape.count(ShapeType::Face), last_shell_path()),
            Err(e) => println!("{name}: {e} ({ms:.0} ms)"),
        }
    }
}

/// The smooth vase's loft against live's (.x_t): the volume in each 5 mm slab, ours - live, to see where the lofts
/// part between the sections (z 0 / 30 / 60 / 90 / 120).
#[test]
#[ignore = "T2: probe"]
fn smooth_vase_loft_slabs_probe() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let live = read_parasolid(&dir.join("vase-smooth-live-loft.x_t"), LengthUnit::Millimeter).unwrap();
    let ours = smooth_vase();
    println!("ours {:.4} mm3, live {:.4} mm3, ours - live {:+.4}", vol(&ours), vol(&live), vol(&ours) - vol(&live));
    for k in 0..24 {
        let z = 5.0 * k as f64;
        let slab = bx([-60.0, -60.0, z], [60.0, 60.0, z + 5.0]);
        let (a, b) = (vol(&common(&ours, &slab).unwrap().shape), vol(&common(&live, &slab).unwrap().shape));
        println!("z {z:5.1} .. {:5.1}: ours {a:.4}, live {b:.4}, ours - live {:+.4}", z + 5.0, a - b);
    }
}

/// The smooth vase loft's side face, ours and live's: degrees and knots (the section parameters along the loft).
#[test]
#[ignore = "T2: probe"]
fn smooth_vase_loft_knots_probe() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let live = read_parasolid(&dir.join("vase-smooth-live-loft.x_t"), LengthUnit::Millimeter).unwrap();
    for (who, s) in [("live", live), ("ours", smooth_vase())] {
        for f in s.faces() {
            let Ok(b) = f.face_bspline() else { continue };
            let distinct = |k: &[f64]| { let mut d: Vec<f64> = k.to_vec(); d.dedup_by(|a, b| (*a - *b).abs() < 1e-12); d };
            println!("{who}: degrees {} x {}, poles {} x {}, rational {}, periodic {} {}\n  u knots {:.6?}\n  v knots {:.6?}", b.u_degree, b.v_degree, b.nu, b.nv, b.weights.is_some(), b.u_periodic, b.v_periodic, distinct(&b.u_knots), distinct(&b.v_knots));
        }
    }
}

/// shell-hang's Shell 5 on its input as the document has it (NOSHAPE_DUMP_OPS: metres, faces 1 and 25 removed, 3 mm
/// in; tests/data/shell/shellhang-shell5-doc-input.brep). The STEP copy (shellhang_shell5_probe) builds; this one
/// failed after 31 s in the document (perf.sh bench_profdocs 11-03).
#[test]
#[ignore = "T2: probe"]
fn shellhang_shell5_doc_probe() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let s = read_brep(&dir.join("shellhang-shell5-doc-input.brep")).unwrap();
    let faces = s.faces();
    let rm = vec![faces[1].clone(), faces[25].clone()];
    let live = read_parasolid(&dir.join("shellhang-shell5-live.x_t"), LengthUnit::Meter).unwrap();
    println!("input {:.6} mm3, {} faces; live {:.4} mm3", vol(&s) * 1e9, faces.len(), vol(&live) * 1e9);
    for f in &rm {
        println!("removed: centre {:?} mm, area {:.6} mm2", f.centroid().unwrap() * 1e3, f.area().unwrap() * 1e6);
    }
    let t0 = std::time::Instant::now();
    match shell_solid(&s, &rm, 0.003, ShellSide::Inside, ShellMethod::Auto) {
        Ok(r) => println!("ours {:.4} mm3, {} faces, valid {}, {:.0} ms via {}", vol(&r.shape) * 1e9, r.shape.count(ShapeType::Face), r.shape.is_valid(), t0.elapsed().as_secs_f64() * 1e3, last_shell_path()),
        Err(e) => println!("ours: {e} ({:.0} ms)", t0.elapsed().as_secs_f64() * 1e3),
    }
    // The same input in millimetres (the STEP copy's scale).
    let mm = s.transformed(&Transform::Scale { center: DVec3::ZERO, factor: 1000.0 }).unwrap();
    let faces = mm.faces();
    let t0 = std::time::Instant::now();
    match shell_solid(&mm, &[faces[1].clone(), faces[25].clone()], 3.0, ShellSide::Inside, ShellMethod::Auto) {
        Ok(r) => println!("in mm: {:.4} mm3, {} faces, valid {}, {:.0} ms via {}", vol(&r.shape), r.shape.count(ShapeType::Face), r.shape.is_valid(), t0.elapsed().as_secs_f64() * 1e3, last_shell_path()),
        Err(e) => println!("in mm: {e} ({:.0} ms)", t0.elapsed().as_secs_f64() * 1e3),
    }
}

/// shell-hang Shell 5's slabs (NOSHAPE_SHELL_DUMP_TOOLS=<dir> on shellhang_shell5_doc_probe; SHELL5_TOOLS=<dir> here):
/// fused, then halves fused, down to the smallest set whose fuse comes out broken (a volume under the largest
/// slab's, or not positive).
#[test]
#[ignore = "T2: probe"]
fn shellhang_shell5_slab_bisect_probe() {
    let Some(dir) = std::env::var_os("SHELL5_TOOLS") else { return };
    let mut tools: Vec<(usize, Shape)> = (0..128).filter_map(|k| read_brep(&std::path::Path::new(&dir).join(format!("tool{k}.brep"))).ok().map(|s| (k, s))).collect();
    println!("{} slabs", tools.len());
    let broken = |set: &[(usize, Shape)]| -> bool {
        let shapes: Vec<Shape> = set.iter().map(|(_, s)| s.clone()).collect();
        let biggest = shapes.iter().map(vol).fold(0.0, f64::max);
        match fuse_all(&shapes, &BooleanOptions::default()) {
            Ok(r) => { let v = vol(&r.shape); v.is_nan() || v <= 0.0 || v < biggest * (1.0 - 1e-9) }
            Err(_) => true,
        }
    };
    println!("all: broken {}", broken(&tools));
    // Drop slabs one half at a time while the rest stays broken.
    let mut step = tools.len() / 2;
    while step >= 1 {
        let mut i = 0;
        while i < tools.len() {
            let mut rest = tools.clone();
            rest.drain(i..(i + step).min(rest.len()));
            if rest.len() >= 2 && broken(&rest) {
                tools = rest;
            } else {
                i += step;
            }
        }
        step /= 2;
    }
    println!("smallest broken set: {:?}", tools.iter().map(|(k, _)| *k).collect::<Vec<_>>());
    for (k, s) in &tools {
        let b = s.bounding_box(true).unwrap();
        println!("  tool{k}: {:.9e} m3, {} faces, box {:?} .. {:?}", vol(s), s.count(ShapeType::Face), b.min, b.max);
    }
}

/// The 18 slabs whose fuse breaks (shellhang_shell5_slab_bisect_probe): the union's solids and volumes, exact and fuzzy.
#[test]
#[ignore = "T2: probe"]
fn shellhang_shell5_broken_fuse_probe() {
    let Some(dir) = std::env::var_os("SHELL5_TOOLS") else { return };
    let set = [0, 1, 4, 5, 6, 7, 16, 17, 18, 19, 24, 25, 26, 27, 44, 45, 46, 47];
    let tools: Vec<Shape> = set.iter().map(|k| read_brep(&std::path::Path::new(&dir).join(format!("tool{k}.brep"))).unwrap()).collect();
    for fuzzy in [0.0, 1e-7, 1e-6, 1e-5, 1e-4] {
        let r = fuse_all(&tools, &BooleanOptions { fuzzy, ..Default::default() }).unwrap();
        let vols: Vec<String> = r.shape.solids().iter().map(|s| format!("{:.4}", vol(s))).collect();
        println!("fuzzy {fuzzy:e}: {:.4} mm3, {} solids {:?}, {} shells, valid {}", vol(&r.shape), r.shape.count(ShapeType::Solid), vols, r.shape.count(ShapeType::Shell), r.shape.is_valid());
    }
}

/// Fuzz corpus case 32fd (live 1816 / 1819: 1 mm inward, two faces removed; live 6572.907658 mm³, 25 faces): ours
/// against live's body (corpus-32fd-live.x_t), the pieces where they differ.
#[test]
#[ignore = "T2: probe"]
fn corpus_32fd_against_live_probe() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let s = read_brep(&dir.join("corpus-32fd-input.brep")).unwrap();
    let live = read_parasolid(&dir.join("corpus-32fd-live.x_t"), LengthUnit::Meter).unwrap();
    let faces = s.faces();
    let rm: Vec<Shape> = faces.iter().filter(|f| (f.area().unwrap() * 1e6 - 815.670158).abs() < 1e-3 || (f.area().unwrap() * 1e6 - 2149.248454).abs() < 1e-3).cloned().collect();
    assert_eq!(rm.len(), 2);
    let r = shell_solid(&s, &rm, 0.001, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    println!("ours {:.6} mm3 {} faces, live {:.6} mm3 {} faces", vol(&r) * 1e9, r.count(ShapeType::Face), vol(&live) * 1e9, live.count(ShapeType::Face));
    for (what, d) in [("ours - live", cut(&r, &live).unwrap().shape), ("live - ours", cut(&live, &r).unwrap().shape)] {
        for p in d.solids() {
            let b = p.bounding_box(true).unwrap();
            println!("{what}: {:.6} mm3 in {:.4?} .. {:.4?}", vol(&p) * 1e9, b.min * 1e3, b.max * 1e3);
        }
    }
}

/// A shell's slab fuse that OCCT spends seconds on (NOSHAPE_FUSE_DIR: the `tool<k>.brep` NOSHAPE_SHELL_DUMP_TOOLS
/// wrote, NOSHAPE_FUSE_N of them): the whole fuse timed, then every pair's.
#[test]
#[ignore = "T2 probe: NOSHAPE_FUSE_DIR"]
fn slab_fuse_probe() {
    let Ok(dir) = std::env::var("NOSHAPE_FUSE_DIR") else { return };
    let n: usize = std::env::var("NOSHAPE_FUSE_N").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let tools: Vec<Shape> = (0..n).map(|k| read_brep(std::path::Path::new(&format!("{dir}/tool{k}.brep"))).unwrap()).collect();
    for (k, t) in tools.iter().enumerate() {
        let kinds: Vec<String> = t.faces().iter().map(|f| format!("{:?}", f.face_surface().ok()).chars().take(8).collect()).collect();
        println!("tool {k}: {:.6} mm3, {} faces {:?}", vol(t) * 1e9, t.faces().len(), kinds);
    }
    set_working_scale(1000.0).unwrap();
    let opts = BooleanOptions::default();
    let t = std::time::Instant::now();
    let all = fuse_all(&tools, &opts);
    println!("all {n}: {:.0} ms, {:?}", t.elapsed().as_secs_f64() * 1e3, all.as_ref().map(|r| vol(&r.shape) * 1e9).map_err(|e| e.to_string()));
    // (NOSHAPE_FUSE_SOLID: the part the slabs came from; their union's common with it, and each slab's.)
    if let (Ok(solid), Ok(all)) = (std::env::var("NOSHAPE_FUSE_SOLID"), all.as_ref()) {
        let solid = read_brep(std::path::Path::new(&solid)).unwrap();
        let report = |what: &str, t: std::time::Instant, r: &Result<OpResult>| println!("{what}: {:.0} ms, {:?}", t.elapsed().as_secs_f64() * 1e3, r.as_ref().map(|r| (vol(&r.shape) * 1e9, r.shape.is_valid(), r.shape.faces().len())).map_err(|e| e.to_string()));
        let t = std::time::Instant::now();
        report("common", t, &boolean(BooleanOp::Common, std::slice::from_ref(&solid), std::slice::from_ref(&all.shape), &opts));
        for (k, x) in tools.iter().enumerate() {
            let t = std::time::Instant::now();
            report(&format!("tool {k} ({:.6} mm3)'s common", vol(x) * 1e9), t, &boolean(BooleanOp::Common, std::slice::from_ref(&solid), std::slice::from_ref(x), &opts));
        }
    }
    for i in 0..n {
        for j in i + 1..n {
            let t = std::time::Instant::now();
            let r = fuse_all(&[tools[i].clone(), tools[j].clone()], &opts);
            let ms = t.elapsed().as_secs_f64() * 1e3;
            if ms > 200.0 || r.is_err() {
                println!("pair {i} {j}: {ms:.0} ms, {:?}", r.as_ref().map(|r| vol(&r.shape) * 1e9).map_err(|e| e.to_string()));
            }
        }
    }
}

/// A dumped shell's input (NOSHAPE_DUMP_OPS's `shell-<n>.brep`, NOSHAPE_SHELL_CASE = its path without `.brep`; the face
/// index and thickness from its `.txt`) shelled and timed, written as STEP (`<case>.step`, mm) with the removed face
/// described, for rebuilding it in live.
#[test]
#[ignore = "T2 probe: NOSHAPE_SHELL_CASE"]
fn dumped_shell_probe() {
    let Ok(case) = std::env::var("NOSHAPE_SHELL_CASE") else { return };
    // (A directory: each case in it, its time and result only.)
    if std::path::Path::new(&case).is_dir() {
        let mut cases: Vec<String> = std::fs::read_dir(&case).unwrap().filter_map(|e| e.ok()).map(|e| e.path().to_string_lossy().to_string()).filter(|p| p.ends_with(".brep")).map(|p| p.trim_end_matches(".brep").to_string()).collect();
        cases.sort();
        set_working_scale(1000.0).unwrap();
        for c in cases {
            let Ok(s) = read_brep(std::path::Path::new(&format!("{c}.brep"))) else { continue };
            let Ok(txt) = std::fs::read_to_string(format!("{c}.txt")) else { continue };
            let faces: Vec<usize> = txt.lines().filter_map(|l| l.strip_prefix("face ")).filter_map(|v| v.parse().ok()).collect();
            let Some(t) = txt.split("thickness ").nth(1).and_then(|r| r.split(' ').next()).and_then(|v| v.parse::<f64>().ok()) else { continue };
            let outward = txt.contains("outward 1");
            let all = s.faces();
            let removed: Vec<Shape> = faces.iter().filter_map(|&i| all.get(i).cloned()).collect();
            let t0 = std::time::Instant::now();
            let r = shell_solid(&s, &removed, t, if outward { ShellSide::Outside } else { ShellSide::Inside }, ShellMethod::Auto);
            eprintln!("case {} {:.0} ms {} {:.6}", c.rsplit('/').next().unwrap_or(""), t0.elapsed().as_secs_f64() * 1e3, if r.is_ok() { "ok" } else { "failed" }, r.as_ref().map(|r| vol(&r.shape) * 1e9).unwrap_or(0.0));
        }
        return;
    }
    let s = read_brep(std::path::Path::new(&format!("{case}.brep"))).unwrap();
    let txt = std::fs::read_to_string(format!("{case}.txt")).unwrap();
    let faces: Vec<usize> = txt.lines().filter_map(|l| l.strip_prefix("face ")).map(|v| v.parse().unwrap()).collect();
    let t: f64 = txt.split("thickness ").nth(1).and_then(|r| r.split(' ').next()).unwrap().parse().unwrap();
    let all = s.faces();
    println!("input: {:.6} mm3, {} faces, valid {}; thickness {} mm", vol(&s) * 1e9, all.len(), s.is_valid(), t * 1e3);
    for (i, f) in all.iter().enumerate().filter(|_| std::env::var_os("NOSHAPE_SHELL_FACES").is_some()) {
        let c = f.centroid().unwrap();
        println!("face {i}: {}, area {:.4} mm2, centroid ({:.4}, {:.4}, {:.4}) mm", format!("{:?}", f.face_surface().ok()).chars().take(24).collect::<String>(), f.area().unwrap() * 1e6, c.x * 1e3, c.y * 1e3, c.z * 1e3);
    }
    for &i in &faces {
        let f = &all[i];
        let c = f.centroid().unwrap();
        println!("removed face {i}: {:?}, area {:.4} mm2, centroid ({:.4}, {:.4}, {:.4}) mm, normal {:.4?}", format!("{:?}", f.face_surface().ok()).chars().take(30).collect::<String>(), f.area().unwrap() * 1e6, c.x * 1e3, c.y * 1e3, c.z * 1e3, f.normal_at_point(c).ok());
    }
    write_step_shapes(std::path::Path::new(&format!("{case}.step")), std::slice::from_ref(&s), LengthUnit::Meter).unwrap();
    set_working_scale(1000.0).unwrap();
    let removed: Vec<Shape> = faces.iter().map(|&i| all[i].clone()).collect();
    let t0 = std::time::Instant::now();
    // (NOSHAPE_SHELL_DIRECT: our direct builder alone, or the offset sheets, none of the ways after it.)
    let method = match std::env::var("NOSHAPE_SHELL_DIRECT").as_deref() { Ok("sheets") => ShellMethod::Sheets, Ok(_) => ShellMethod::Quadrics, _ => ShellMethod::Auto };
    let r = shell_solid(&s, &removed, t, ShellSide::Inside, method);
    println!("shell: {:.0} ms, {:?}", t0.elapsed().as_secs_f64() * 1e3, r.map(|r| (vol(&r.shape) * 1e9, r.shape.faces().len())).map_err(|e| e.to_string()));
}

/// A dumped sweep (NOSHAPE_DUMP_OPS's `sweep-<n>.brep`: the profile, then the path; NOSHAPE_SWEEP_CASE = its path
/// without `.brep`): its path, then each frame mode's sweep, its faces and a 1 mm inward shell without its caps
/// (NOSHAPE_SHELL_DEBUG shows the path the shell takes).
#[test]
#[ignore = "T2 probe: NOSHAPE_SWEEP_CASE"]
fn dumped_sweep_shell_probe() {
    let Ok(case) = std::env::var("NOSHAPE_SWEEP_CASE") else { return };
    let c = read_brep(std::path::Path::new(&format!("{case}.brep"))).unwrap();
    let parts = c.children();
    let (profile, path) = (parts[0].clone(), parts[parts.len() - 1].clone());
    for e in path.edges() {
        let i = e.edge_info().unwrap();
        println!("path {} {:.4?} -> {:.4?} len {:.4}", format!("{:?}", i.curve).chars().take(12).collect::<String>(), i.start * 1e3, i.end * 1e3, i.length * 1e3);
        for f in [0.0, 0.001, 0.01, 0.99, 0.999, 1.0] {
            let t = i.first_param + (i.last_param - i.first_param) * f;
            println!("    at {f}: {:.6?} tangent {:.6?}", e.point_at(t).unwrap() * 1e3, e.tangent_at(t).unwrap().normalize());
        }
    }
    set_working_scale(1000.0).unwrap();
    for mode in [SweepMode::CorrectedFrenet, SweepMode::Frenet, SweepMode::Discrete] {
        let t0 = std::time::Instant::now();
        let Ok(r) = sweep(&profile, &path, &SweepOptions { solid: true, mode, ..Default::default() }) else {
            println!("{mode:?}: failed");
            continue;
        };
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        let caps: Vec<Shape> = r.shape.faces().into_iter().filter(|f| matches!(f.face_surface(), Ok(Surface::Plane(_)))).collect();
        println!("{mode:?}: {ms:.0} ms, {} faces, valid {}, {:.6} mm3, {} caps", r.shape.faces().len(), r.shape.is_valid(), vol(&r.shape) * 1e9, caps.len());
        let t0 = std::time::Instant::now();
        let s = shell_solid(&r.shape, &caps, 0.001, ShellSide::Inside, ShellMethod::Auto);
        println!("  shell {:.0} ms {:?}", t0.elapsed().as_secs_f64() * 1e3, s.as_ref().map(|s| vol(&s.shape) * 1e9).map_err(|e| e.to_string()));
        // Each face's display mesh time (NOSHAPE_SWEEP_MESH=<linear deflection, m>).
        if let (Ok(s), Some(d)) = (&s, std::env::var("NOSHAPE_SWEEP_MESH").ok().and_then(|d| d.parse::<f64>().ok())) {
            for (i, f) in s.shape.faces().iter().enumerate() {
                let t0 = std::time::Instant::now();
                let n = tessellate(f, d, 0.35, false).map(|t| t.indices.len() / 3).unwrap_or(0);
                println!("  face {i} {} mesh {:.0} ms, {n} triangles", format!("{:?}", f.face_surface().ok()).chars().take(16).collect::<String>(), t0.elapsed().as_secs_f64() * 1e3);
            }
        }
    }
}

/// A round rod of radius `r` swept along a smooth spline.
fn bent_rod(r: f64) -> Shape {
    let mm = |x: f64, y: f64, z: f64| DVec3::new(x, y, z) * 1e-3;
    let path = make_wire(&[make_interpolated_spline(&[mm(0.0, 0.0, 0.0), mm(40.0, 10.0, 5.0), mm(80.0, -10.0, 20.0), mm(120.0, 0.0, 0.0)], &[], false).unwrap()]).unwrap();
    let e = &path.edges()[0];
    let i = e.edge_info().unwrap();
    let start = e.point_at(i.first_param).unwrap();
    let dir = e.tangent_at(i.first_param).unwrap().normalize();
    let profile = make_face_from_wire(&make_wire(&[make_circle(start, dir, r).unwrap()]).unwrap(), true).unwrap();
    sweep(&profile, &path, &SweepOptions { solid: true, mode: SweepMode::Discrete, ..Default::default() }).unwrap().shape
}

fn flat_faces(s: &Shape) -> Vec<Shape> {
    s.faces().into_iter().filter(|f| matches!(f.face_surface(), Ok(Surface::Plane(_)))).collect()
}

/// PARITY-SPEED (cf-hose-routing): a Ø6 tube swept along a smooth spline, shelled 1 mm in without its end caps: the
/// smooth walls' path (OCCT's offset spent 30 s and failed, live 0.1 s): the wall 5/9 of the tube, its inner faces
/// B-splines.
#[test]
fn a_tube_shells_by_its_smooth_offset() {
    set_working_scale(1000.0).unwrap();
    let tube = bent_rod(0.003);
    let caps = flat_faces(&tube);
    assert_eq!(caps.len(), 2);
    let r = shell_solid(&tube, &caps, 0.001, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    assert_eq!(last_shell_path(), "smooth");
    assert!(r.is_valid());
    assert_eq!(r.faces().len(), 2 * (tube.faces().len() - 2) + 2);
    let want = vol(&tube) * 5.0 / 9.0;
    assert!((vol(&r) - want).abs() < 1e-5 * want, "{} mm3, want {}", vol(&r) * 1e9, want * 1e9);
}

/// The same tube with a Ø2 bore, 0.5 mm in: a wall along each, half of the pipe together. The two sides touch nowhere, and
/// asking the outside's offset for the bore's edges ended the Shell.
#[test]
fn a_bent_pipe_open_at_both_ends_has_a_wall_along_each_side() {
    set_working_scale(1000.0).unwrap();
    let pipe = cut(&bent_rod(0.003), &bent_rod(0.001)).unwrap().shape;
    let ends = flat_faces(&pipe);
    assert_eq!(ends.len(), 2);
    let r = shell_solid(&pipe, &ends, 0.0005, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    assert_eq!(last_shell_path(), "smooth");
    assert!(r.is_valid());
    let want = vol(&pipe) / 2.0;
    assert!((vol(&r) - want).abs() < 1e-5 * want, "{} mm3, want {}", vol(&r) * 1e9, want * 1e9);
}

/// SHELL-JACK-THIN-SPOTS: a cup whose outer foot is rounded by just the wall, opened at its outside: the rounding's offset is
/// a circle, where its neighbours' meet (live: 7,979.051 mm3, 9 faces).
#[test]
fn a_cup_whose_foot_is_as_round_as_its_wall_is_thick_shells_by_its_faces_offsets() {
    let cup = cut(&cyl_z(0.0, 0.0, 0.0, 14.35, 40.0), &cyl_z(0.0, 0.0, 3.0, 12.1, 40.0)).unwrap().shape;
    let foot = edges_where(&cup, |i| i.start.z.abs() < 1e-9 && i.end.z.abs() < 1e-9);
    let cup = fillet(&cup, &foot, 2.0).unwrap().shape;
    let outside: Vec<Shape> = cup.faces().into_iter().filter(|f| matches!(f.face_surface(), Ok(Surface::Cylinder { radius, .. }) if (radius - 14.35).abs() < 1e-9)).collect();
    assert_eq!(outside.len(), 1);
    let r = shell_solid(&cup, &outside, 2.0, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    assert_eq!(last_shell_path(), "sheets");
    assert!(r.is_valid() && (vol(&r) - 7979.0505).abs() < 1e-3, "{}", vol(&r));
    assert_eq!(r.faces().len(), 9);
}

/// A plate opened at a round notch: two pockets beside its hole, 1.5 mm deep and out of the opening's reach, are hollows
/// too, though the rounded corner's offset folds. The volume by integration.
#[test]
fn a_plate_open_at_a_round_notch_keeps_its_shallow_pockets_hollow() {
    let plate = cut(&bx([0.0; 3], [60.0, 40.0, 20.0]), &cyl_z(20.0, 20.0, -1.0, 7.5, 22.0)).unwrap().shape;
    let plate = cut(&plate, &cyl_z(60.0, 40.0, -1.0, 16.0, 22.0)).unwrap().shape;
    let corner = edges_where(&plate, |i| [i.start, i.end].iter().all(|p| (p.x - 60.0).abs() < 1e-9 && p.y.abs() < 1e-9));
    let plate = fillet(&plate, &corner, 5.0).unwrap().shape;
    let notch: Vec<Shape> = plate.faces().into_iter().filter(|f| matches!(f.face_surface(), Ok(Surface::Cylinder { radius, .. }) if (radius - 16.0).abs() < 1e-9)).collect();
    assert_eq!((corner.len(), notch.len()), (1, 1));
    let r = shell_solid(&plate, &notch, 8.0, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    assert!(r.is_valid() && (vol(&r) - 38649.7768).abs() < 1e-2, "{}", vol(&r));
}

/// A dumped body's faces (NOSHAPE_FACES_CASE = its `.brep`): index, surface, area (mm²), centroid (mm): to write a
/// probe's `.txt`.
#[test]
#[ignore = "T2 probe: NOSHAPE_FACES_CASE"]
fn dumped_body_faces_probe() {
    let Ok(case) = std::env::var("NOSHAPE_FACES_CASE") else { return };
    let s = read_brep(std::path::Path::new(&case)).unwrap();
    for (i, f) in s.faces().iter().enumerate() {
        let c = f.centroid().unwrap() * 1e3;
        println!("face {i} {} area {:.4} at ({:.4}, {:.4}, {:.4})", format!("{:?}", f.face_surface().ok()).chars().take(12).collect::<String>(), f.area().unwrap() * 1e6, c.x, c.y, c.z);
    }
    if std::env::var_os("NOSHAPE_FACES_EDGES").is_some() {
        for (i, e) in s.edges().iter().enumerate() {
            let x = e.edge_info().unwrap();
            println!("edge {i} {} {:.4?} -> {:.4?} len {:.4}", format!("{:?}", x.curve).chars().take(10).collect::<String>(), x.start * 1e3, x.end * 1e3, x.length * 1e3);
        }
    }
}

/// A tapered boss halfway into a block's side, its underside 2 mm above the block's, opened there, and its mirrored twin:
/// 1 mm outwards the slabs left 35 mm3 too much, and the twin was an error. Exact volumes.
#[test]
fn a_boss_on_a_side_opened_at_its_underside_shells_directly_and_so_does_its_twin() {
    let at = Plane::from_normal(DVec3::new(18.0, 1.0, 2.0), DVec3::Z);
    let block = bx([-20.0, -15.0, 0.0], [20.0, 15.0, 10.0]);
    let part = fuse(&block, &make_cone(&at, 9.0, 6.0, 14.0, std::f64::consts::TAU).unwrap()).unwrap().shape;
    let twin = part.transformed(&Transform::Mirror(Plane::from_normal(DVec3::ZERO, DVec3::X))).unwrap();
    for (name, part) in [("as drawn", &part), ("mirrored", &twin)] {
        let under = faces_where(part, |c| (c.z - 2.0).abs() < 1e-6);
        assert_eq!(under.len(), 1, "{name}");
        for (side, want) in [(ShellSide::Outside, 4448.7666), (ShellSide::Inside, 3780.9748)] {
            let r = shell_solid(part, &under, 1.0, side, ShellMethod::Auto).unwrap().shape;
            assert_eq!(last_shell_path(), "quadrics", "{name} {side:?}");
            assert!(r.is_valid() && (vol(&r) - want).abs() < 1e-3, "{name} {side:?}: {} for {want}", vol(&r));
        }
    }
}

/// A step (an L, 40 x 30 x 20 mm, its tread at 10 and its riser at y 15) opened at faces side by side, 2 mm in and out: the
/// edge between the tread and an opened side ends at the riser, whose wall's corner lies past that end. Exact volumes.
#[test]
fn a_step_opened_at_its_tread_and_a_side_shells_directly() {
    let outline = [[0.0, 0.0], [30.0, 0.0], [30.0, 20.0], [15.0, 20.0], [15.0, 10.0], [0.0, 10.0]].map(|[y, z]| DVec3::new(0.0, y, z));
    let step = extrude(&make_face_from_wire(&make_polyline(&outline, true).unwrap(), true).unwrap(), DVec3::new(40.0, 0.0, 0.0)).unwrap().shape;
    let face = |name: &str| {
        let f = faces_where(&step, |c| match name {
            "tread" => (c.z - 10.0).abs() < 1e-6 && (c.y - 7.5).abs() < 1e-6,
            "riser" => (c.y - 15.0).abs() < 1e-6 && (c.z - 15.0).abs() < 1e-6,
            "top" => (c.z - 20.0).abs() < 1e-6,
            "front" => c.y.abs() < 1e-6,
            "side" => c.x.abs() < 1e-6,
            _ => (c.x - 40.0).abs() < 1e-6,
        });
        assert_eq!(f.len(), 1, "{name}");
        f[0].clone()
    };
    use ShellSide::{Inside, Outside};
    for (side, open, want) in [
        (Inside, &["tread", "front"][..], 6768.0),
        (Inside, &["tread", "side"], 6752.0),
        (Inside, &["tread", "side", "front"], 6144.0),
        (Inside, &["tread", "side", "other side"], 6160.0),
        (Inside, &["riser", "side"], 7132.0),
        (Inside, &["top", "side"], 7056.0),
        (Inside, &["side", "riser", "top"], 6144.0),
        (Outside, &["tread"], 9984.0),
        (Outside, &["tread", "front"], 8928.0),
        (Outside, &["tread", "side"], 8712.0),
        (Outside, &["tread", "side", "front"], 7704.0),
        (Outside, &["tread", "side", "other side"], 7440.0),
        (Outside, &["riser", "side"], 9132.0),
        (Outside, &["top", "side"], 8376.0),
        (Outside, &["top", "riser"], 8928.0),
        (Outside, &["tread", "riser"], 8928.0),
        (Outside, &["side", "riser", "top"], 7704.0),
    ] {
        let removed: Vec<Shape> = open.iter().map(|n| face(n)).collect();
        let r = shell_solid(&step, &removed, 2.0, side, ShellMethod::Auto).unwrap().shape;
        assert_eq!(last_shell_path(), "quadrics", "{side:?} {open:?}");
        assert!(r.is_valid(), "{side:?} {open:?}");
        assert!((vol(&r) - want).abs() < 1e-6, "{side:?} {open:?}: {} for {want}", vol(&r));
    }
}

/// SHELL-SLOW's Shell 4 (qa's 5267: a block with a B-spline ramp round a Ø12 hole, the ramp's foot on a 0.1 mm skirt),
/// 1 mm in without its sloped face: live builds it, 13661.1 mm³ [13635.2, 13687.1], in 627 ms. Ours by quadrics: a
/// corner of four faces split in two (the ramp tangent to a fillet tangent to the top, ending on the hole), the skirt
/// gone inside (the rounds' offsets meet the floor's), the ramp's edge round the hole marched. It failed after 10.8 s.
#[test]
fn shell4_ramp_round_a_hole_on_a_skirt_shells_as_live() {
    set_working_scale(1000.0).unwrap();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell/shell4-input.brep");
    let body = read_brep(&path).unwrap();
    let faces = body.faces();
    let r = shell_solid(&body, &[faces[1].clone()], 0.001, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    assert_eq!(last_shell_path(), "quadrics");
    assert!(r.is_valid());
    let v = vol(&r) * 1e9;
    assert!((13635.2..=13687.1).contains(&v), "{v} mm3");
}

/// A 40 x 20 x 10 block with a chamfer narrower than the wall on one vertical edge, shelled 2 mm from the top: the
/// chamfer's offset vanishes between its neighbours', which meet in the cavity's sharp corner (the cavity a 36 x 16 x 8
/// block).
#[test]
fn shell_where_a_narrow_chamfers_offset_vanishes() {
    let s = bx([0.0; 3], [40.0, 20.0, 10.0]);
    let corner = edges_where(&s, |i| (i.start.z - i.end.z).abs() > 1e-6 && i.start.x.abs() < 1e-6 && i.start.y.abs() < 1e-6);
    let s = chamfer_checked(&s, &corner, ChamferSpec::Equal(0.5), &[]).unwrap().shape;
    let top = top(&s, 10.0);
    let want = 40.0 * 20.0 * 10.0 - 0.5 * 0.5 / 2.0 * 10.0 - 36.0 * 16.0 * 8.0;
    for m in [ShellMethod::Auto, ShellMethod::Quadrics] {
        let r = shell_solid(&s, &top, 2.0, ShellSide::Inside, m).unwrap().shape;
        assert!(r.is_valid(), "{m:?}");
        assert!((vol(&r) - want).abs() < 1e-6 * want, "{m:?}: {} vs {want}", vol(&r));
        assert_eq!(r.count(ShapeType::Face), 7 + 5, "{m:?}");
    }
}

/// A 20 mm ridge (triangle 10 wide, 3 high) on a base sloping up 1 in 10, shelled 1 mm from the base: past x = 18.34
/// its sides' offsets cross below the base (the ridge is thinner than the wall there), so the crease's offset leaves
/// through the opening and the end's offset is no part of the wall (c2-rings-loft's band). Direct as the slabs.
#[test]
fn shell_where_the_offsets_pinch_off_at_the_opening() {
    // (The ridge: a triangle from (0, 0, 0) and (0, 10, 0) up to (0, 5, 3), 20 long in x.)
    let tri = make_face_from_wire(&make_polyline(&[DVec3::new(0.0, 0.0, 0.0), DVec3::new(0.0, 10.0, 0.0), DVec3::new(0.0, 5.0, 3.0)], true).unwrap(), true).unwrap();
    let ridge = extrude(&tri, DVec3::new(20.0, 0.0, 0.0)).unwrap().shape;
    let below = make_face_from_wire(&make_polyline(&[DVec3::new(-1.0, -1.0, -5.0), DVec3::new(21.0, -1.0, -5.0), DVec3::new(21.0, -1.0, 2.1), DVec3::new(-1.0, -1.0, -0.1)], true).unwrap(), true).unwrap();
    let tool = extrude(&below, DVec3::new(0.0, 12.0, 0.0)).unwrap().shape;
    let s = cut(&ridge, &tool).unwrap().shape;
    assert_eq!(s.count(ShapeType::Face), 5);
    let base = faces_where(&s, |c| (c.y - 5.0).abs() < 0.1 && c.x > 1.0 && c.x < 19.0);
    assert_eq!(base.len(), 1);
    let (_, slabs) = shelled(&s, &base, 1.0, ShellSide::Inside, ShellMethod::Slabs).unwrap();
    let (r, direct) = shelled(&s, &base, 1.0, ShellSide::Inside, ShellMethod::Quadrics).unwrap();
    assert!(close(direct, slabs), "{direct} vs {slabs}");
    let _ = r;
}

/// The ridge on a base bulging up in the middle (a 50 mm radius cylinder, 2 mm under the crest there, 1 mm at the
/// ends): the wall pinches the cavity off in the middle, two openings in the base's rim (c2-rings-loft's bottom).
/// Direct as the slabs.
#[test]
fn shell_where_the_cavity_pinches_in_two() {
    let tri = make_face_from_wire(&make_polyline(&[DVec3::new(0.0, 0.0, 0.0), DVec3::new(0.0, 10.0, 0.0), DVec3::new(0.0, 5.0, 3.0)], true).unwrap(), true).unwrap();
    let ridge = extrude(&tri, DVec3::new(20.0, 0.0, 0.0)).unwrap().shape;
    let drum = make_cylinder(&Plane::from_normal(DVec3::new(10.0, -1.0, 2.0 - 50.0), DVec3::Y), 50.0, 12.0, std::f64::consts::TAU).unwrap();
    let s = cut(&ridge, &drum).unwrap().shape;
    assert_eq!(s.count(ShapeType::Face), 5);
    let base = faces_where(&s, |c| (c.y - 5.0).abs() < 0.1 && c.x > 1.0 && c.x < 19.0);
    assert_eq!(base.len(), 1);
    let (_, slabs) = shelled(&s, &base, 1.0, ShellSide::Inside, ShellMethod::Slabs).unwrap();
    let (r, direct) = shelled(&s, &base, 1.0, ShellSide::Inside, ShellMethod::Quadrics).unwrap();
    assert!(close(direct, slabs), "{direct} vs {slabs}");
    let wires: Vec<usize> = r.faces().iter().map(|f| f.sub_shapes(ShapeType::Wire).len()).collect();
    assert_eq!(wires.iter().filter(|&&n| n == 3).count(), 1, "the rim with two openings: {wires:?}");
    assert_eq!(r.count(ShapeType::Face), 5 + 6, "{wires:?}");
}

/// A 40 x 20 x 10 block, its corner at the origin cut by a facet narrowing down to 0.1 mm at the floor (x + y - 0.1 z
/// = 0.1), shelled 1 mm from the top: up to z = 4.82 the facet's offset vanishes and the two sides' offsets meet in a
/// new edge, from the floor's offset up to the facet's (c2-rings-loft's signet strips). Direct as the slabs.
#[test]
fn shell_where_a_narrowing_facets_offset_vanishes_partway() {
    let s = bx([0.0; 3], [40.0, 20.0, 10.0]);
    // (The facet's half-space x + y - 0.1 z < 0.1 as a prism under it.)
    let pts = [DVec3::new(0.1, 0.0, 0.0), DVec3::new(0.0, 0.1, 0.0), DVec3::new(0.0, 1.1, 10.0), DVec3::new(1.1, 0.0, 10.0)];
    let facet = make_face_from_wire(&make_polyline(&pts, true).unwrap(), true).unwrap();
    let tool = extrude(&facet, DVec3::new(-5.0, -5.0, 0.0)).unwrap().shape;
    let s = cut(&s, &tool).unwrap().shape;
    assert_eq!(s.count(ShapeType::Face), 7);
    let top = top(&s, 10.0);
    let (_, slabs) = shelled(&s, &top, 1.0, ShellSide::Inside, ShellMethod::Slabs).unwrap();
    let (_, direct) = shelled(&s, &top, 1.0, ShellSide::Inside, ShellMethod::Quadrics).unwrap();
    assert!(close(direct, slabs), "{direct} vs {slabs}");
}

/// c2-rings-loft's Shell 1 (metres): its band and top removed, 1 mm in. The ring is thinner than the wall at the
/// bottom (the crease's offset leaves through the band, the cavity in two there) and by the signet (its four strips'
/// offsets vanish partway, the bore's comes in three); its loft sides are closed round a seam their pieces now cross.
/// Live's 44 faces, 475.1428 mm³ (its band 471.266-479.019), 1086.4116 mm².
#[test]
fn a_ring_thinner_than_its_wall_shells_as_live() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell/rings-loft-shell1-input.brep");
    let s = read_brep(&path).unwrap();
    let faces = s.faces();
    let r = shell_solid(&s, &[faces[0].clone(), faces[11].clone()], 1e-3, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    assert!(r.is_valid());
    let (v, a) = (vol(&r) * 1e9, surface_properties(&r).unwrap().mass * 1e6);
    assert_eq!(r.count(ShapeType::Face), 44, "{v} mm³, {a} mm²");
    assert!((471.266..479.019).contains(&v), "{v} mm³");
    assert!((a - 1086.4116).abs() < 1.0, "{a} mm²");
}

/// The same Shell with Extrude 1 at 9.6 and 10.4 mm (our Fillet 1's 21-face input there; live's has 17): the fillet's
/// tangent edges end on the removed band (split corners on a removed wall, 10-55 µm bridges), an offset curve crosses
/// onto a tangent neighbour 2.3 µm off its edge, and the bore band's pieces cross where its parameter wraps. Built
/// directly, valid, every wall 1 mm within 3 µm (measured), 51 faces.
#[test]
fn a_ring_with_a_deeper_band_shells_directly() {
    for (depth, want) in [("9.6", 587.5996), ("10.4", 635.1738)] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/data/shell/rings-loft-shell1-{depth}-input.brep"));
        let s = read_brep(&path).unwrap();
        let faces = s.faces();
        assert_eq!(faces.len(), 21, "{depth} mm");
        let r = shell_solid(&s, &[faces[2].clone(), faces[13].clone()], 1e-3, ShellSide::Inside, ShellMethod::Quadrics).unwrap().shape;
        assert!(r.is_valid(), "{depth} mm");
        let v = vol(&r) * 1e9;
        assert_eq!(r.count(ShapeType::Face), 51, "{depth} mm: {v} mm³");
        assert!((v / want - 1.0).abs() < 1e-4, "{depth} mm: {v} mm³");
    }
}

/// c2-impeller-loft's Shell Gehäuse (3 mm inward, both planar faces removed) on live's loft (REQUESTS 2228: two
/// B-spline faces from a circle to a D, the inlet's tangent to the D's plane at x = 10): live's 6 faces, 16 edges and
/// 12 vertices. The inlet's wall runs on past its edge until it meets the opening's plane (its own polynomials curl
/// short of it), the offset of its surface extended linearly in its own parameters, S(u, 1) + (v - 1) S_v(u, 1), as
/// live's (2482; GeomLib's tangent extension put the rim's corners 34 µm off), and the offsets of the circle's three
/// arcs and of the D's three edges are one edge each. The rim's corners on the opening within 1 µm of live's (2275);
/// volume within 2e-4 of live's 45,272.92 mm³.
#[test]
fn an_impeller_lofts_shell_as_live() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell/impeller-loft-live.step");
    let s = read_step(&path, LengthUnit::Meter).unwrap().remove(0).shape;
    let planar = |f: &Shape| matches!(f.face_surface(), Ok(Surface::Plane(_)));
    let removed: Vec<Shape> = s.faces().iter().filter(|f| planar(f)).cloned().collect();
    assert_eq!(removed.len(), 2);
    let r = shell_solid(&s, &removed, 3e-3, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    assert!(r.is_valid());
    let v = vol(&r) * 1e9;
    assert_eq!((r.faces().len(), r.count(ShapeType::Edge), r.count(ShapeType::Vertex)), (6, 16, 12), "path {}, {v} mm³", last_shell_path());
    assert!((v / 45_272.92 - 1.0).abs() < 2e-4, "{v} mm³");
    // Its box what the faces hold (live's top z 0): the inlet's wall runs on past its edge and is trimmed back, and its
    // surface's whole parameter rectangle reached 6.2 mm above the part.
    let bb = r.bounding_box(true).unwrap();
    assert!(bb.max.z < 1e-6, "box top {} mm", bb.max.z * 1e3);
    for live in [DVec3::new(14.44767691, 26.6655098, 0.0), DVec3::new(14.447851953, -26.664326982, 0.0)] {
        let near = r.vertices().iter().filter_map(|v| v.vertex_point().ok()).map(|p| (p * 1e3 - live).length()).fold(f64::INFINITY, f64::min);
        assert!(near < 1e-3, "the rim's corner by live's {live:?}: {near} mm off");
    }
}

/// qa's weld-fillet document (SHELL-AFTER-WELD-FILLET), Part 3 before Shell 3 (its input as live's export, 342822.058
/// mm3): 5 mm inward without its 45.96 mm2 chamfer face. One solid: on Linux the slabs also left a -0.001 mm3
/// inside-out sliver beside the wall and the feature failed ("Could not shell part with selections."); live builds it.
/// (Live's volume is 183072.3 mm3; ours is 30.6 mm3 under it, a gap of its own.)
#[test]
fn a_weld_fillet_part_shells_to_one_solid_without_its_inverted_sliver() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let s = read_brep(&dir.join("weld-fillet-part3-input.brep")).unwrap();
    set_working_scale(1000.0).unwrap();
    let rm: Vec<Shape> = s.faces().into_iter().filter(|f| (f.area().unwrap() * 1e6 - 45.9619).abs() < 1e-3 && f.centroid().unwrap().distance(DVec3::new(59.5026, -22.7487, -19.4974) * 1e-3) < 1e-6).collect();
    assert_eq!(rm.len(), 1);
    let r = shell_solid(&s, &rm, 0.005, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    assert_eq!(r.count(ShapeType::Solid), 1);
    let v = vol(&r) * 1e9;
    assert!(r.is_valid() && (v - 183072.3).abs() < 2e-4 * 183072.3, "{v} mm3");
}

/// The same Shell where its R20 round meets the two 45-degree faces of its groove (concave edges between a cylinder and
/// planes): the wall there runs to where the offsets themselves meet, not their tangent planes. Live's r15 offsets
/// (102.952 mm2 the round's, 109.060 and 706.858); no sliver voids or faceted strips (the fillers were 34-face fans, the cavity 141 faces in 7
/// shells, 30.6 mm3 short of live's 183072.272). At the groove's pointed end the offsets of its side and end walls run on
/// to the bottom's (live's 71.719 / 143.224 / 143.439 mm2 and the bottom's 4212.547; were capped there by two 5.572 mm2
/// triangles, 13.3 mm3 short).
#[test]
fn a_weld_fillet_parts_round_meets_its_groove_on_the_offsets() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let s = read_brep(&dir.join("weld-fillet-part3-input.brep")).unwrap();
    set_working_scale(1000.0).unwrap();
    let rm: Vec<Shape> = s.faces().into_iter().filter(|f| (f.area().unwrap() * 1e6 - 45.9619).abs() < 1e-3).collect();
    assert_eq!(rm.len(), 1);
    let r = shell_solid(&s, &rm, 0.005, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    assert!(r.is_valid());
    assert_eq!((r.count(ShapeType::Solid), r.count(ShapeType::Shell)), (1, 2));
    let small: Vec<(f64, DVec3)> = r.faces().iter().map(|f| (f.area().unwrap() * 1e6, f.centroid().unwrap() * 1e3)).filter(|x| x.0 <= 1.0).collect();
    assert!(small.is_empty(), "slivers or strips: {small:?}");
    let mut r15 = r.faces().into_iter().filter(|f| matches!(f.face_surface(), Ok(Surface::Cylinder { radius, .. }) if (radius - 0.015).abs() < 1e-9)).map(|f| f.area().unwrap() * 1e6).collect::<Vec<_>>();
    r15.sort_by(f64::total_cmp);
    assert!(r15.len() == 3 && r15.iter().zip([102.952, 109.060, 706.858]).all(|(a, b)| (a - b).abs() < 1e-3), "{r15:?}");
    let areas: Vec<f64> = r.faces().iter().map(|f| f.area().unwrap() * 1e6).collect();
    for a in [71.719, 143.224, 143.439, 4212.547] {
        assert!(areas.iter().any(|x| (x - a).abs() < 2e-3), "no {a} mm2 face: {areas:?}");
    }
    let v = vol(&r) * 1e9;
    assert!((v - 183072.272).abs() < 1e-6 * 183072.272, "{v} mm3");
}

/// A 60 x 40 x 20 mm block with a 12 mm hole through its top (the hole's x axis -X) and a 2 mm boss on its x = 60 side
/// dipping below its bottom (shell 8eebe1e2's part).
fn ell_part() -> Shape {
    let block = bx([0.0; 3], [0.06, 0.04, 0.02]);
    let hole = make_cylinder(&Plane::new(DVec3::new(0.02, 0.02, 0.02), DVec3::NEG_Z, DVec3::NEG_X), 0.006, 0.02, std::f64::consts::TAU).unwrap();
    let boss = make_cylinder(&Plane::new(DVec3::new(0.062, 0.028713917968643, 0.0051101299311225555), DVec3::NEG_X, DVec3::NEG_Z), 0.00950941878315557, 0.002, std::f64::consts::TAU).unwrap();
    let p = cut(&block, &hole).unwrap().shape;
    unify_same_domain(&fuse(&p, &boss).unwrap().shape).unwrap().shape
}

/// Shell 8eebe1e2's part, each face removed in turn: ours and OCCT's slab Booleans give the same faces and volume, on
/// x86 as on aarch64; with face 3 removed the hole's wall stays one face (OCCT's six pieces of it, four of one area,
/// were left six faces on x86 when the last bits of their areas chose the frame they were put on).
#[test]
fn a_shell_by_slabs_has_the_same_faces_with_our_booleans_as_with_occts() {
    let part = ell_part();
    let mut report = String::new();
    for (i, f) in part.faces().iter().enumerate() {
        let mut got = Vec::new();
        for rust in [true, false] {
            set_rust_boolean(Some(rust));
            let r = shell_solid(&part, std::slice::from_ref(f), 0.008, ShellSide::Inside, ShellMethod::Slabs).ok();
            if i == 3 {
                let walls = r.as_ref().map(|r| r.shape.faces().iter().filter(|g| matches!(g.face_surface(), Ok(Surface::Cylinder { radius, .. }) if (radius - 0.006).abs() < 1e-9)).count());
                assert_eq!(walls, Some(1), "the hole's wall after the bottom's shell, rust {rust}");
            }
            got.push(r.map(|r| (r.shape.faces().len(), vol(&r.shape))));
        }
        set_rust_boolean(None);
        let same = match (got[0], got[1]) {
            (Some(a), Some(b)) => a.0 == b.0 && close(a.1, b.1),
            (a, b) => a.is_none() && b.is_none(),
        };
        if !same {
            report += &format!("face {i}: ours {:?} vs OCCT's {:?}\n", got[0], got[1]);
        }
    }
    assert!(report.is_empty(), "{report}");
}

/// A part whose top, bottom and sides are each two coplanar faces (cli-chamfer-hang-pre's y 40 split at x ±0.1): its
/// planes' cavity is still one box, so the shell is built directly, as live's (106127.199 mm3 there, slabs' 104327.2).
#[test]
fn coplanar_faces_keep_the_direct_shell() {
    let mm = 1e-3;
    let halves = [bx([0.0; 3], [10.0 * mm, 20.0 * mm, 10.0 * mm]), bx([10.0 * mm, 0.0, 0.0], [20.0 * mm, 20.0 * mm, 10.0 * mm])];
    let s = fuse_all(&halves, &BooleanOptions { unify: false, ..Default::default() }).unwrap().shape;
    assert_eq!(s.count(ShapeType::Face), 10);
    let end = faces_where(&s, |c| (c.x - 20.0 * mm).abs() < 1e-9);
    let (r, v) = shelled(&s, &end, mm, ShellSide::Inside, ShellMethod::Auto).expect("the shell");
    assert_eq!(last_shell_path(), "regions");
    assert!(r.is_valid());
    assert!(close(v * 1e9, 4000.0 - 19.0 * 18.0 * 8.0), "{}", v * 1e9);
}

/// Sweep seeds 599 and 1930: the same part from our Boolean and from OCCT's (only the order of its faces and its
/// cylinder's seam differ), shelled. One order split the cylinder into an invalid half that the piece fix never saw
/// (the slab's simple offset had widened its edges' tolerances first): no slab, a wall missing (599 ours 7099.0 mm³,
/// 1930 OCCT's 14091.8). Now both orders give the same shell, and 599's is live's, 10633.0324 mm³ (shell-sweep-1212):
/// the half was fixed by ShapeFix_Shape, its rim rebuilt as a 1e-5 approximation and its wall 0.25 mm³ off; now only
/// its edges' parameters and tolerances are fixed.
#[test]
fn a_closed_faces_invalid_half_keeps_its_wall_in_either_face_order() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    for (seed, picks, t, want, within) in [("599", [1, 1], 2.5e-3, 10633.0324, 0.005), ("1930", [3, 4], 3.7846e-3, 18249.7, 0.5)] {
        for (input, pick) in ["ours", "occt"].into_iter().zip(picks) {
            let s = read_brep(&dir.join(format!("seed{seed}-{input}-input.brep"))).unwrap();
            let f = s.faces()[pick].clone();
            let r = shell_solid(&s, &[f], t, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
            assert!(r.is_valid(), "{seed} {input}");
            let v = vol(&r) * 1e9;
            assert!((v - want).abs() < within, "{seed} {input}: {v} mm³, want {want}");
        }
    }
}

/// Fuzz shell 8b2df1c3 (live 12-10, shell-gate-1210), 2 mm in from face 4: the countersink's offset wall meets the
/// hole's at one rim circle, one edge in live (43 faces, 26985.69 mm³). The countersink's two halves' slabs were
/// revolved on frames half a turn apart, and whichever half unify took first set the wall's seam: opposite the hole's
/// on ours, the rim split in two (105 edges, 63 vertices with seams). Both Booleans now keep the cone's own frame.
/// (Two of the edges it had then, 2 mm each, stood inside faces and bounded nothing: 101 and 59 without them.)
#[test]
fn a_countersinks_offset_wall_keeps_its_seam_on_the_holes() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let s = read_brep(&dir.join("fuzz-8b2df1c3-input.brep")).unwrap();
    let r = shell_solid(&s, &[s.faces()[3].clone()], 2e-3, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    assert!(r.is_valid());
    assert_eq!((r.count(ShapeType::Face), r.count(ShapeType::Edge), r.count(ShapeType::Vertex)), (43, 101, 59));
    assert!((vol(&r) * 1e9 - 26985.69).abs() < 0.01, "{} mm³", vol(&r) * 1e9);
}

/// compat-pattern's part shelled 1 mm outward from its side: Ok in 9 of 10 runs on 12 threads, else refused. Whether
/// our Boolean's fuse of the slabs declined hung on which of its pieces was looked at first, and unify threw on that
/// fuse. The same body whichever comes first.
#[test]
fn an_outward_shell_is_the_same_whichever_thread_ends_first() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let s = read_brep(&dir.join("compat-pattern-input.brep")).unwrap();
    for backwards in [false, true] {
        noshape_brep::set_backwards(backwards);
        let r = shell_solid(&s, &[s.faces()[21].clone()], 1e-3, ShellSide::Outside, ShellMethod::Auto);
        noshape_brep::set_backwards(false);
        let r = r.unwrap_or_else(|e| panic!("backwards {backwards}: {e}")).shape;
        let v = vol(&r) * 1e9;
        assert!(r.is_valid() && r.count(ShapeType::Face) == 43 && (v - 11562.252).abs() < 0.01, "backwards {backwards}: {} faces, {v} mm3", r.count(ShapeType::Face));
    }
}

/// Sweep seed 1223's part (tests/data/shell/seed1223-ours-input.brep, NOSHAPE_DUMP_OPS: metres), shelled 1.5 mm in
/// from face 3. OCCT's fuse of the slabs widened a vertex to 0.38 mm, which the part kept and its next Shell failed on.
/// Live (live/bool/shell-1223-1209): 1904.1012 mm3 in 18 faces; the boss over the block's edge keeps its wall below the
/// opening (ours cut it 1.5 mm past the block's outline: 1891.88 mm3, 28 faces), and the boss's concave corners follow
/// its round inner wall (they stayed on flat tangent planes: 0.22 mm3 short, two faces too many).
#[test]
fn shell_on_sweep_seed_1223_keeps_its_edges_tight() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let s = read_brep(&dir.join("seed1223-ours-input.brep")).unwrap();
    let r = shell_solid(&s, &[s.faces()[3].clone()], 0.0015, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    let v = vol(&r) * 1e9;
    assert!(r.is_valid(), "invalid, {v} mm3");
    assert!((v - 1904.1012).abs() < 0.01, "{v} mm3");
    assert_eq!(r.faces().len(), 18, "{v} mm3");
    assert!(r.max_edge_tolerance() < 1e-4, "edge tolerance {}", r.max_edge_tolerance());
}


/// cli-shell-gpf's Shell 3 (faces 40 and 47 removed, 2 mm in) on its input with the merged cylinder (20f13cf5e1): 214
/// slabs, one whose cut OCCT's fails on the cavity until later slabs cut it, and a 1.4 mm³ piece left between two slabs
/// whose cut alone turns the solid inside out. (Its floor's edges lie up to 26 um off their planes: the same part reads
/// 53628.3 to 53641 mm³ by the origin its volume is taken about, so the band is half a mm³; built at a working scale of
/// 1, not the app's 1000, it reads 53628.55.)
#[test]
#[ignore = "T2: 15 s"]
fn cli_shell_gpf_shell3_on_the_merged_cylinder() {
    set_working_scale(1000.0).unwrap();
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let s = read_brep(&dir.join("gpf-shell3-input.brep")).unwrap();
    let all = s.faces();
    let r = shell_solid(&s, &[all[39].clone(), all[46].clone()], 0.002, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    assert!(r.is_valid());
    assert!((vol(&r) * 1e9 - 53629.43).abs() < 0.5, "{} mm³", vol(&r) * 1e9);
}

/// Bool sweep seed 3020: a filleted bracket with holes shelled hollow 3.96 mm outward. OCCT's unify left a hole's wall
/// in two pieces on one cylinder (36 faces, OCCT's run 35 with another pair apart); the kernel's unify joins them.
/// (It was 47226.990 mm³, 34 faces: at four outer corners the walls didn't meet, 0.04 mm of 3.96 left. Our own number, not live's.)
#[test]
fn a_hollow_shell_joins_a_holes_wall_left_in_two() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let s = read_brep(&dir.join("sweep-3020-input.brep")).unwrap();
    set_working_scale(1000.0).unwrap();
    let r = shell_solid(&s, &[], 0.0039624, ShellSide::Outside, ShellMethod::Auto).expect("the shell").shape;
    assert!(r.is_valid());
    assert!((vol(&r) * 1e9 - 47303.262).abs() < 0.01, "{}", vol(&r) * 1e9);
    let t = r.shown_topology().unwrap();
    assert_eq!((t.face_count(), t.edge_count(), t.vertex_count()), (32, 81, 53));
    let thin = wrong_walls(&s, &[], 0.0039624, &r, 20).0;
    assert!(thin.is_empty(), "{} thin, first {:?}", thin.len(), thin.first());
}

/// The half-space on the side of `n` of the plane through `p` (a 0.2 box).
fn half_space(p: DVec3, n: DVec3) -> Shape {
    let n = n.normalize();
    let x = (DVec3::X - n * n.x).normalize();
    make_box(&Plane::new(p - 0.1 * x - 0.1 * n.cross(x), n, x), 0.2, 0.2, 0.2).unwrap()
}

/// A 60 × 60 × 20 block with a Ø12 hole: `tube` in a Ø14 tube standing in a Ø24 pocket, the tube's top tilted 30°
/// (1b21da33's holes); otherwise with a Ø14 counterbore down to a step tilted 30°.
fn tilted_counterbore(tube: bool) -> Shape {
    let (c, n) = (DVec3::new(0.03, 0.03, 0.012), DVec3::new(0.0, 0.5, 0.75f64.sqrt()));
    let p = bx([0.0; 3], [0.06, 0.06, 0.02]);
    let p = if tube {
        let p = cut(&p, &cyl_z(0.03, 0.03, 0.005, 0.012, 0.02)).unwrap().shape;
        fuse(&p, &common(&cyl_z(0.03, 0.03, 0.005, 0.007, 0.02), &half_space(c, -n)).unwrap().shape).unwrap().shape
    } else {
        cut(&p, &common(&cyl_z(0.03, 0.03, 0.005, 0.007, 0.02), &half_space(c, n)).unwrap().shape).unwrap().shape
    };
    unify_same_domain(&cut(&p, &cyl_z(0.03, 0.03, -0.001, 0.006, 0.022)).unwrap().shape).unwrap().shape
}

/// A step tilted 30° meets the hole's cylinders in ellipses, whose curves on the offset cylinders GeomProjLib's
/// approximation put 3 µm off (past the wall's tolerance: the wall invalid at every thickness). Shelled 0.4 mm in, the
/// top removed: built directly, as OCCT's offset (the counterbore) or the slabs (the tube, which OCCT's offset fails).
#[test]
fn a_tilted_counterbore_step_shells_directly() {
    for tube in [false, true] {
        let s = tilted_counterbore(tube);
        let rm = top(&s, 0.02);
        let (_, v) = shelled(&s, &rm, 0.0004, ShellSide::Inside, ShellMethod::Quadrics).expect("built directly");
        let other = if tube { ShellMethod::Slabs } else { ShellMethod::Offset };
        let (_, w) = shelled(&s, &rm, 0.0004, ShellSide::Inside, other).unwrap();
        assert!((v - w).abs() < 1e-6 * w, "tube {tube}: {} mm³, {other:?} {} mm³", v * 1e9, w * 1e9);
    }
}

/// A step's lower top removed, its riser kept: the edge between them concave, the riser's offset lands past the removed
/// face's end and its rim's loops crossed (the wall invalid; 1b21da33's strip). Built directly: the rim less the offset
/// loop, and the riser's wall's end facing the cavity, as OCCT's offset.
#[test]
fn a_removed_face_meeting_a_kept_one_concavely_shells_directly() {
    let s = unify_same_domain(&fuse(&bx([0.0; 3], [0.04, 0.02, 0.01]), &bx([0.0; 3], [0.02, 0.02, 0.02])).unwrap().shape).unwrap().shape;
    let rm = faces_where(&s, |c| (c.z - 0.01).abs() < 1e-9);
    for t in [0.0004, 0.001] {
        let (q, v) = shelled(&s, &rm, t, ShellSide::Inside, ShellMethod::Quadrics).expect("built directly");
        let (o, w) = shelled(&s, &rm, t, ShellSide::Inside, ShellMethod::Offset).unwrap();
        assert!((v - w).abs() < 1e-6 * w, "t {t}: {} mm³, OCCT's offset {} mm³", v * 1e9, w * 1e9);
        assert_eq!(q.count(ShapeType::Face), o.count(ShapeType::Face));
    }
}

/// A 60 × 60 × 20 block with a Ø12 hole whose upper part is a near-cylindrical cone: the step between them a tilted
/// plane ring `a` wide at +y, `a + 6.93 k` at -y. `t` > 0: the cavity of its shell `t` in with the top removed, from the
/// offset primitives (the bore, the cone and the plane each moved `t` in).
fn thin_tilted_ring(a: f64, k: f64, t: f64) -> Shape {
    let (c, n) = (DVec3::new(0.03, 0.03, 0.012), DVec3::new(0.0, 0.5, 0.75f64.sqrt()));
    let zl = 0.012 - 0.006 / 3f64.sqrt();
    let d = t * (1.0 + k * k).sqrt();
    let r = |z: f64| 0.006 + a + k * (z - zl) + d;
    let cone = make_cone(&Plane::from_normal(DVec3::new(0.03, 0.03, 0.004), DVec3::Z), r(0.004), r(0.021), 0.017, std::f64::consts::TAU).unwrap();
    let b = bx([t, t, t], [0.06 - t, 0.06 - t, if t > 0.0 { 0.021 } else { 0.02 }]);
    let p = cut(&b, &common(&cone, &half_space(c - t * n, n)).unwrap().shape).unwrap().shape;
    unify_same_domain(&cut(&p, &cyl_z(0.03, 0.03, -0.001, 0.006 + t, 0.022)).unwrap().shape).unwrap().shape
}

/// A tilted step ring a micrometre wide at +y between a bore and a near-coaxial cone (1b21da33's hole (20, -20)): shelled
/// 0.1 mm in, the ring's offset vanishes round +y, where the cone's and the bore's offsets meet at a grazing angle.
/// Built directly: the ring's offset kept where it stays, the solid of the offset primitives.
#[test]
fn a_partly_vanishing_tilted_ring_shells_directly() {
    let s = thin_tilted_ring(1e-6, 0.0114, 0.0);
    let rm = top(&s, 0.02);
    for t in [0.0001, 0.0004] {
        let e = cut(&s, &thin_tilted_ring(1e-6, 0.0114, t)).unwrap().shape;
        let (q, v) = shelled(&s, &rm, t, ShellSide::Inside, ShellMethod::Quadrics).expect("built directly");
        let w = vol(&e);
        assert!((v - w).abs() < 1e-4 * w, "t {t}: {} mm³, the offset primitives' {} mm³", v * 1e9, w * 1e9);
        for d in [cut(&q, &e).unwrap().shape, cut(&e, &q).unwrap().shape] {
            assert!(vol(&d) < 1e-6 * w, "t {t}: {} mm³ apart", vol(&d) * 1e9);
        }
        assert_eq!(q.count(ShapeType::Face), 18, "t {t}");
    }
}

/// Fuzz shell 1b21da33 with only its 222 mm² tilted step removed, 0.1 mm in (live 12-17 case B, 34128: 83 faces,
/// 3174.773 mm³ by massproperties): the step ring at the hole (20, -20) vanishes but for a 5 mm arc, the cone's and the
/// bore's offsets meeting past it, their seams run on to that edge. Built directly.
#[test]
fn a_fuzz_shell_with_a_partly_vanishing_step_ring_builds_directly() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/brep");
    let s = read_brep(&dir.join("touching-loops-1b21da33.brep")).unwrap();
    let rm = vec![s.faces()[22].clone()];
    assert!((surface_properties(&rm[0]).unwrap().mass * 1e6 - 222.2683).abs() < 1e-3);
    let r = shell_solid(&s, &rm, 1e-4, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    assert_eq!(last_shell_path(), "quadrics");
    assert!(r.is_valid());
    assert!((vol(&r) * 1e9 - 3174.773).abs() < 2e-4 * 3174.773, "{} mm³", vol(&r) * 1e9);
}

/// Probe: corpus cases (NOSHAPE_STEP_SHELL = a case's path without `.brep`, or a directory of them) written as STEP and
/// read back as an import is (its faces as the import makes them), shelled with the faces nearest the removed ones'
/// centroids; where the import's faces differ or the shell fails, the case as it is too.
#[test]
#[ignore = "T2 probe: NOSHAPE_STEP_SHELL"]
fn step_round_trip_shell_probe() {
    let Ok(case) = std::env::var("NOSHAPE_STEP_SHELL") else { return };
    let mut cases = vec![case.clone()];
    if std::path::Path::new(&case).is_dir() {
        cases = std::fs::read_dir(&case).unwrap().filter_map(|e| e.ok()).map(|e| e.path().to_string_lossy().to_string()).filter(|p| p.ends_with(".brep")).map(|p| p.trim_end_matches(".brep").to_string()).collect();
        cases.sort();
    }
    let scratch = std::env::var("NOSHAPE_STEP_SCRATCH").unwrap_or_else(|_| std::env::temp_dir().to_string_lossy().to_string());
    set_working_scale(1000.0).unwrap();
    for c in cases {
        let name = c.rsplit('/').next().unwrap_or("").to_string();
        let Ok(s) = read_brep(std::path::Path::new(&format!("{c}.brep"))) else { continue };
        let Ok(txt) = std::fs::read_to_string(format!("{c}.txt")) else { continue };
        let faces: Vec<usize> = txt.lines().filter_map(|l| l.strip_prefix("face ")).filter_map(|v| v.parse().ok()).collect();
        let Some(t) = txt.split("thickness ").nth(1).and_then(|r| r.split(' ').next()).and_then(|v| v.parse::<f64>().ok()) else { continue };
        let side = if txt.contains("outward 1") { ShellSide::Outside } else { ShellSide::Inside };
        let step = format!("{scratch}/{name}.rt.step");
        if write_step_shapes(std::path::Path::new(&step), std::slice::from_ref(&s), LengthUnit::Meter).is_err() {
            eprintln!("case {name} step-write-failed");
            continue;
        }
        let imp = read_step(std::path::Path::new(&step), LengthUnit::Meter);
        let _ = std::fs::remove_file(&step);
        let Some(solid) = imp.ok().and_then(|i| i.into_iter().next()).map(|i| i.shape.solids().into_iter().next().unwrap_or(i.shape)) else {
            eprintln!("case {name} import-failed");
            continue;
        };
        let all = solid.faces();
        let removed: Vec<Shape> = faces
            .iter()
            .filter_map(|&i| s.faces().get(i).and_then(|f| f.centroid().ok()))
            .filter_map(|c| all.iter().min_by(|a, b| (a.centroid().map(|p| (p - c).length()).unwrap_or(1e9)).total_cmp(&b.centroid().map(|p| (p - c).length()).unwrap_or(1e9))).cloned())
            .collect();
        let t0 = std::time::Instant::now();
        let r = shell_solid(&solid, &removed, t, side, ShellMethod::Auto);
        let rt = format!("{:.0} ms {} {:.6} {}", t0.elapsed().as_secs_f64() * 1e3, if r.is_ok() { "ok" } else { "failed" }, r.as_ref().map(|r| vol(&r.shape) * 1e9).unwrap_or(0.0), r.as_ref().map(|r| r.shape.faces().len()).unwrap_or(0));
        let n0 = s.faces().len();
        let mut direct = String::new();
        if all.len() != n0 || r.is_err() {
            let orig: Vec<Shape> = faces.iter().filter_map(|&i| s.faces().get(i).cloned()).collect();
            let t1 = std::time::Instant::now();
            let d = shell_solid(&s, &orig, t, side, ShellMethod::Auto);
            direct = format!(" | direct {:.0} ms {} {:.6} {}", t1.elapsed().as_secs_f64() * 1e3, if d.is_ok() { "ok" } else { "failed" }, d.as_ref().map(|r| vol(&r.shape) * 1e9).unwrap_or(0.0), d.as_ref().map(|r| r.shape.faces().len()).unwrap_or(0));
        }
        eprintln!("case {name} faces {n0} -> {} rt {rt}{direct}", all.len());
    }
}

/// A shelled fixture of live2 SHELL-FOLD (12-22): the face removed, the thickness (mm), the wall.
fn fold_case(name: &str, removed: usize, t: f64) -> noshape_kernel::Result<(f64, usize)> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    set_working_scale(1000.0).unwrap();
    let s = read_brep(&dir.join(format!("{name}.brep"))).unwrap();
    let all = s.faces();
    let r = shell_solid(&s, &all[removed..=removed], t * 1e-3, ShellSide::Inside, ShellMethod::Auto)?;
    assert_eq!(last_shell_path(), "sheets", "{name} at {t} mm");
    // (Counted, not timed: behind the slabs the cup with a hose took 27 s and more, over a Shell's 30 on a busy machine.)
    let (ways, work) = (last_shell_ways(), last_sheet_work());
    eprintln!("{name} at {t} mm: {ways}, {work} steps");
    assert!(!ways.contains("slabs") && work < 4_000_000, "{name} at {t} mm: {ways}, {work} steps");
    assert!(r.shape.is_valid(), "{name} at {t} mm");
    // (Each face kept on the outside still has its record, each new one's a kept face made it.)
    let made: usize = (0..all.len()).map(|i| r.history.generated(0, ShapeType::Face, i as u32).len()).sum();
    assert!(made > 0, "{name} at {t} mm: no inner face has a source");
    Ok((vol(&r.shape) * 1e9, r.shape.count(ShapeType::Face)))
}

/// A 40 × 30 × 20 box, its top edge filleted 2 mm / 1 mm: walls as thick as the fillet's smaller radius and more, whose
/// offset folds. Live's volumes (SHELL-FILLET-LOST: at 2.5 mm the fillet was lost).
#[test]
fn a_shell_thicker_than_its_fillets_drops_what_folds() {
    for (t, live, faces) in [(0.8, 3140.1566, 22), (1.5, 5555.7408, 22), (2.5, 8629.1409, 15)] {
        let (v, n) = fold_case("fold-box", 4, t).unwrap();
        assert!((v - live).abs() < 1e-4 * live, "{t} mm: {v} for live's {live}");
        assert_eq!(n, faces, "{t} mm");
    }
}

/// The same box with a round hole and with a tapered one from below, 5 mm deep, as built and mirrored (a cone's frame is
/// left-handed then). Both holes' walls were lost, and the box's fillets with them (at 1.5 mm no Shell came at all).
/// Live's walls without the hole, less the hole, and what the offset of its side and end fills above the floor.
#[test]
fn a_hole_in_a_part_whose_fillets_fold_keeps_its_wall() {
    set_working_scale(1000.0).unwrap();
    let s = read_brep(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell/fold-box.brep")).unwrap();
    let at = |z: f64| Plane::from_normal(DVec3::new(0.02, 0.015, z), DVec3::Z);
    let turn = std::f64::consts::TAU;
    let holes = [
        ("round", make_cylinder(&at(-1e-3), 3e-3, 6e-3, turn).unwrap(), 3.0, 3.0),
        ("tapered", make_cone(&at(0.0), 6e-3, 3e-3, 5e-3, turn).unwrap(), 6.0, 3.0),
    ];
    let mirror = Transform::Mirror(Plane::from_normal(DVec3::ZERO, DVec3::X));
    // (A round piece's volume between two radii.)
    let piece = |a: f64, b: f64, h: f64| std::f64::consts::PI * h / 3.0 * (a * a + a * b + b * b);
    for (name, hole, r0, r1) in &holes {
        let part = cut(&s, hole).unwrap().shape;
        for (t, live) in [(1.5, 5555.7408), (2.5, 8629.1409)] {
            let slope: f64 = (r0 - r1) / 5.0;
            // (The side's offset at the floor's top and at the hole's end's offset.)
            let off = |z: f64| r0 - slope * z + t * (1.0 + slope * slope).sqrt();
            let want = live - piece(*r0, *r1, 5.0) + piece(off(t), off(5.0 + t), 5.0);
            for mirrored in [false, true] {
                let part = if mirrored { part.transformed(&mirror).unwrap() } else { part.clone() };
                let all = part.faces();
                let top = all.iter().position(|f| (f.centroid().unwrap().z - 0.02).abs() < 1e-7).unwrap();
                let r = shell_solid(&part, &all[top..=top], t * 1e-3, ShellSide::Inside, ShellMethod::Auto).unwrap();
                let v = vol(&r.shape) * 1e9;
                assert_eq!(last_shell_path(), "sheets", "{name} hole at {t} mm, mirrored {mirrored}");
                assert!(r.shape.is_valid(), "{name} hole at {t} mm, mirrored {mirrored}");
                assert!((v - want).abs() < 1e-4 * want, "{name} hole at {t} mm, mirrored {mirrored}: {v} for {want}");
            }
        }
    }
}

/// The sheets' steps are counted on every thread: as many on a busy machine as on an idle one, so that no load can bring a
/// Shell nearer to its limit.
#[test]
fn a_shells_steps_are_the_same_at_any_load() {
    let steps = || fold_case("fold-box", 4, 2.5).map(|_| last_sheet_work()).unwrap();
    let idle = steps();
    let done = std::sync::atomic::AtomicBool::new(false);
    let busy: Vec<u64> = std::thread::scope(|s| {
        for _ in 0..2 * std::thread::available_parallelism().map_or(4, |n| n.get()) {
            s.spawn(|| while !done.load(std::sync::atomic::Ordering::Relaxed) { std::hint::spin_loop() });
        }
        let busy = std::panic::catch_unwind(|| (0..3).map(|_| steps()).collect());
        done.store(true, std::sync::atomic::Ordering::Relaxed);
        busy.unwrap_or_else(|e| std::panic::resume_unwind(e))
    });
    assert!(idle > 0 && busy.iter().all(|&n| n == idle), "{idle} steps idle, {busy:?} busy");
}

/// USER-FLOW-3's lower half with its fillet and without: a cup with a hose bent tighter than the wall. Live's volumes of
/// this import.
#[test]
fn a_cup_with_a_bent_hose_shells_as_live() {
    for (name, removed, t, live) in [("fold-hose-fillet", 17, 1.4, 3968.3351), ("fold-hose", 16, 1.4, 3958.0337)] {
        let (v, _) = fold_case(name, removed, t).unwrap();
        assert!((v - live).abs() < 3e-4 * live, "{name} at {t} mm: {v} for live's {live}");
    }
}

/// The wall's check measures a hose's free-form faces the same on all threads as on one (they shared one adaptor, whose
/// span one changed under another: 3 % of the distances were wrong, by up to 0.26 mm).
#[test]
fn a_walls_check_measures_the_same_on_all_threads() {
    let s = read_brep(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell/fold-hose.brep")).unwrap();
    let mut measured = 0;
    for f in s.faces().iter().filter(|f| matches!(f.face_surface(), Ok(Surface::BSpline { .. }))) {
        let bb = f.bounding_box(false).unwrap();
        let (lo, size) = (bb.min - DVec3::splat(1e-3), bb.max - bb.min + DVec3::splat(2e-3));
        // (In no order: points next to one another read the same span.)
        let at = |i: usize| lo + size * DVec3::new(i as f64 * 0.754_877_666 % 1.0, i as f64 * 0.569_840_291 % 1.0, i as f64 * 0.438_579_145 % 1.0);
        let points: Vec<DVec3> = (0..5_000).map(at).collect();
        let (one, all) = (shell_wall_distances(f, &points, false).unwrap(), shell_wall_distances(f, &points, true).unwrap());
        let off = one.iter().zip(&all).filter(|(a, b)| (*a - *b).abs() > 1e-9).count();
        assert_eq!(off, 0, "of {} distances, the first {} m", one.len(), one[0]);
        measured += 1;
    }
    assert!(measured > 0);
}

/// On a machine too slow for the blends' time budget it shells all the same (main's CI on Windows ran out of its 30 s): the
/// sheets are bounded by their work, and their time isn't on the budget.
#[test]
fn a_cup_with_a_bent_hose_shells_on_a_slow_machine() {
    let (v, _) = with_blend_budget(0.5, || fold_case("fold-hose", 16, 1.4)).unwrap();
    assert!((v - 3958.0337).abs() < 3e-4 * 3958.0337, "{v}");
}

/// The same at 2.5 mm, where the hose's offset folds from end to end. Live takes out a hollow of 7.197 mm³ in the hose
/// that nothing joins to the opening; ours stays solid there.
#[test]
fn a_cup_with_a_hose_too_bent_for_its_wall_shells() {
    for (name, removed, live) in [("fold-hose-fillet", 17, 5839.1578), ("fold-hose", 16, 5831.3879)] {
        let (v, _) = fold_case(name, removed, 2.5).unwrap();
        assert!((v - 7.197 - live).abs() < 3e-4 * live, "{name}: {v} for live's {live}");
    }
}

/// At 3 mm and more live has no wall. The hose is too thin to be hollow but for a sliver at its joint, sealed off, which
/// stays solid; ours takes the pocket out, 267 mm³ at 3 mm on a grid of points.
#[test]
fn a_cup_with_a_hose_too_thin_for_its_wall_has_its_pocket() {
    let (v, _) = fold_case("fold-hose", 16, 3.0).unwrap();
    assert!((6219.0 - v - 267.0).abs() < 4.0, "{v}");
    let (v, _) = fold_case("fold-hose-fillet", 17, 3.5).unwrap();
    assert!((v - 6029.97).abs() < 0.5, "{v}");
}

/// A bar of a diamond section on a web 2 mm thick between two plates 1 mm thick, in a frame of an hourglass section, with two
/// sleeves 1 mm thick through it, their faces' seams at `seam` degrees. Metres.
fn bar_in_a_frame(seam: f64) -> Shape {
    let mm = 1e-3;
    let prism = |p: &[(f64, f64)]| {
        let p: Vec<DVec3> = p.iter().map(|p| DVec3::new(0.0, p.0, p.1) * mm).collect();
        extrude(&make_face_from_wire(&make_polyline(&p, true).unwrap(), true).unwrap(), DVec3::new(60.0 * mm, 0.0, 0.0)).unwrap().shape
    };
    let block = |a: [f64; 3], b: [f64; 3]| bx(a.map(|x| x * mm), b.map(|x| x * mm));
    let round = |y: f64, r: f64| {
        let turn = Transform::Rotate { origin: DVec3::new(20.0, y, 0.0) * mm, axis: DVec3::Z, angle: seam.to_radians() };
        cyl_z(20.0 * mm, y * mm, -21.0 * mm, r * mm, 42.0 * mm).transformed(&turn).unwrap()
    };
    let (c, slope) = (30f64.to_radians().cos(), 30f64.to_radians().tan());
    let (y, z) = (10.0 / c, (10.0 - c) * 2.0);
    let (waist, waist_z) = (10.43, 1.93);
    let edge = waist + (20.0 - waist_z) / slope;
    let hourglass = prism(&[(-edge, -20.0), (edge, -20.0), (waist, -waist_z), (waist, waist_z), (edge, 20.0), (-edge, 20.0), (-waist, waist_z), (-waist, -waist_z)]);
    let mut s = hourglass.clone();
    for side in [-1.0, 1.0] {
        let (a, b) = (f64::min(side, 39.0 * side), f64::max(side, 39.0 * side));
        s = cut(&s, &block([-1.0, a, -19.0], [59.0, b, 19.0])).unwrap().shape;
        s = fuse(&s, &common(&round(20.0 * side, 7.0), &hourglass).unwrap().shape).unwrap().shape;
        s = cut(&s, &round(20.0 * side, 6.0)).unwrap().shape;
    }
    s = fuse(&s, &prism(&[(1.0, -z), (y, 0.0), (1.0, z), (-1.0, z), (-y, 0.0), (-1.0, -z)])).unwrap().shape;
    unify_same_domain(&s).unwrap().shape
}

/// A bar of a diamond section on a web twice the wall thick, in a frame of an hourglass section, shelled from one of its
/// sloping faces: the web's two walls fill it, so the hollow ends where the web begins (it once went on to the plate,
/// 0.02 mm from the web's side).
#[test]
fn a_bar_on_a_thin_web_is_hollow_down_to_the_web() {
    set_working_scale(1000.0).unwrap();
    let (s, mm) = (bar_in_a_frame(0.0), 1e-3);
    let open = faces_where(&s, |p| p.y > 2.0 * mm && p.y < 10.0 * mm && p.z < -2.0 * mm && p.z > -17.0 * mm && p.x < 31.0 * mm && p.x > 28.0 * mm);
    assert_eq!(open.len(), 1);
    let r = shell_solid(&s, &open, mm, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    // (The section 1 mm in from its three kept sides, up to the removed one, above the web; 58 mm long.)
    let hollow = (vol(&s) - vol(&r)) * 1e9;
    assert!((hollow - 22886.6946).abs() < 3.0, "{hollow} by {} of {} faces {}", last_shell_path(), vol(&s) * 1e9, s.faces().len());
}

/// The same part shelled from its frame's lower slope and the edge above it: its sleeves are as thick as the wall, so both
/// stay whole (one once vanished, its outer and inner faces' slabs the same solid, lost in their fuse).
#[test]
fn sleeves_one_wall_thick_stay_whole() {
    set_working_scale(1000.0).unwrap();
    let mm = 1e-3;
    let seams: Vec<f64> = std::env::var("SEAMS").map(|v| v.split(',').map(|x| x.parse().unwrap()).collect()).unwrap_or(vec![0.0, 180.0]);
    for seam in seams {
        let s = bar_in_a_frame(seam);
        let slope = 30f64.to_radians().tan();
        let mut open = faces_where(&s, |p| p.y > 10.5 * mm && p.z < -2.0 * mm && (p.z + (1.93 + (p.y / mm - 10.43) * slope) * mm).abs() < 1e-6);
        open.retain(|f| f.bounding_box(true).unwrap().max.x > 59.9 * mm);
        open.extend(faces_where(&s, |p| (p.y - 39.0 * mm).abs() < 1e-6 && p.z < -18.0 * mm));
        assert_eq!(open.len(), 2);
        let r = shell_solid(&s, &open, mm, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
        for y in [-20.0, 20.0] {
            let rod = |r: f64| cyl_z(20.0 * mm, y * mm, -18.0 * mm, r * mm, 6.0 * mm);
            let ring = cut(&rod(7.0), &rod(6.0)).unwrap().shape;
            let (all, left) = (vol(&ring) * 1e9, vol(&common(&r, &ring).unwrap().shape) * 1e9);
            println!("seam {seam} sleeve {y}: {left:.4} of {all:.4} mm3, {:.4} by {}", vol(&r) * 1e9, last_shell_path());
            assert!(std::env::var_os("SEAMS").is_some() || (left - all).abs() < 1e-6 * all, "seam {seam} sleeve {y}: {left} of {all} mm3");
        }
    }
}

/// A square lofted to a circle, and its Shell with the circle's face removed (loft-mirror-shelled.brep: right, of v0.4.111's
/// volume).
fn lofted_and_shelled() -> (Shape, Vec<Shape>, Shape) {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    let read = |name: &str| read_brep(&dir.join(name)).unwrap();
    let part = read("loft-mirror.brep");
    let top = faces_where(&part, |c| (c - DVec3::new(8e-3, 10e-3, 20e-3)).length() < 1e-6);
    assert_eq!(top.len(), 1);
    (part, top, read("loft-mirror-shelled.brep"))
}

/// Shell's check for a wall under each kept face lets a right body through and refuses one without a wall, on free-form
/// faces (OCCT's classifier took the middle of the loft's wall for outside, and Shell gave an error) and on a sleeve
/// (which once vanished).
#[test]
fn a_shells_wall_check_refuses_only_a_missing_wall() {
    set_working_scale(1000.0).unwrap();
    let mm = 1e-3;
    let keeps = |part: &Shape, removed: &[Shape], result: &Shape| shell_keeps_its_wall(part, removed, result, mm, ShellSide::Inside).unwrap();
    let (loft, top, shelled) = lofted_and_shelled();
    assert!((vol(&shelled) * 1e9 - 1548.3638).abs() < 1e-3);
    assert!(keeps(&loft, &top, &shelled), "the loft's Shell is right");
    let holed = cut(&shelled, &bx([5.0 * mm, -mm, 6.0 * mm], [14.0 * mm, 4.0 * mm, 15.0 * mm])).unwrap().shape;
    assert!(vol(&holed) < vol(&shelled) - 50e-9);
    assert!(!keeps(&loft, &top, &holed), "a piece of the loft's wall is missing");

    let block = |a: f64, z: [f64; 2]| bx([-a * mm, -a * mm, z[0] * mm], [a * mm, a * mm, z[1] * mm]);
    let sleeve = cut(&cyl_z(0.0, 0.0, 19.0 * mm, 7.0 * mm, 16.0 * mm), &cyl_z(0.0, 0.0, 20.0 * mm, 6.0 * mm, 16.0 * mm)).unwrap().shape;
    let part = fuse(&block(20.0, [0.0, 20.0]), &sleeve).unwrap().shape;
    let bottom = faces_where(&part, |c| c.z.abs() < 1e-9);
    assert_eq!(bottom.len(), 1);
    let without = cut(&block(20.0, [0.0, 20.0]), &block(19.0, [-1.0, 19.0])).unwrap().shape;
    assert!(!keeps(&part, &bottom, &without), "the sleeve is missing");
    assert!(keeps(&part, &bottom, &fuse(&without, &sleeve).unwrap().shape), "the sleeve is there");
}

/// A plate and a cup thinner than two of the Shell's walls, opened at a face the walls meet behind: an error, not the part
/// back (motor-mount-jack at 2 mm came back less a sliver). The check behind it sees the narrowest opening, on a plane and
/// on a cylinder.
#[test]
fn a_shell_that_opens_nothing_is_an_error() {
    set_working_scale(1000.0).unwrap();
    let mm = 1e-3;
    let b = |a: [f64; 3], b: [f64; 3]| bx(a.map(|x| x * mm), b.map(|x| x * mm));
    let c = |z: f64, r: f64, h: f64| cyl_z(0.0, 0.0, z * mm, r * mm, h * mm);
    let plate = b([0.0; 3], [60.0, 40.0, 3.0]);
    let front = faces_where(&plate, |c| c.y.abs() < 1e-9);
    let cup = cut(&c(0.0, 14.35, 40.0), &c(2.25, 12.1, 40.0)).unwrap().shape;
    let rim = faces_where(&cup, |c| (c.z - 40.0 * mm).abs() < 1e-9);
    for (name, part, open) in [("plate", &plate, &front), ("cup", &cup, &rim)] {
        assert_eq!(open.len(), 1, "{name}");
        let r = shell_solid(part, open, 2.0 * mm, ShellSide::Inside, ShellMethod::Auto);
        let ways = last_shell_ways();
        assert!(r.as_ref().is_err_and(|e| e.to_string().contains("the walls fill the part") || name == "cup" && e.to_string().contains("blind hole")), "{name}: {:?} mm3 of {} by {ways}", r.map(|r| vol(&r.shape) * 1e9), vol(part) * 1e9);
        assert!(!ways.contains("slabs"), "{name}: seen only after {ways}");
        assert!(!shell_opens_somewhere(part, open, part, 2.0 * mm).unwrap(), "{name}: the part itself");
    }
    let (cube, square, oblong, rod) = (b([0.0; 3], [40.0; 3]), b([0.0; 3], [40.0, 40.0, 60.0]), b([0.0; 3], [40.0, 30.0, 60.0]), c(0.0, 20.0, 60.0));
    let top = |s: &Shape, h: f64| faces_where(s, |c| (c.z - h * mm).abs() < 1e-9);
    let plate_top = top(&plate, 3.0);
    let disc = c(0.0, 14.0, 8.0);
    let disc_top = top(&disc, 8.0);
    let (cube_top, square_top, oblong_top, rod_top) = (top(&cube, 40.0), top(&square, 60.0), top(&oblong, 60.0), top(&rod, 60.0));
    // (Walls that just touch along a sheet: the part as it was; along a line, or any thicker, an error. Live
    // shell-walls-fill-1224, shell-walls-touch-1224 and shell-floor-reaches-1225.)
    for (name, part, open, t, ok) in [
        ("plate", &plate, &front, 1.5, true), ("plate", &plate, &front, 1.51, false), ("plate", &plate, &front, 4.0, false),
        ("plate from its top", &plate, &plate_top, 3.0, true), ("plate from its top", &plate, &plate_top, 3.01, false), ("plate from its top", &plate, &plate_top, 4.0, false),
        ("disc", &disc, &disc_top, 8.0, true), ("disc", &disc, &disc_top, 8.01, false),
        ("cup", &cup, &rim, 1.125, true), ("cup", &cup, &rim, 1.14, false),
        ("box 40 x 30", &oblong, &oblong_top, 15.0, true), ("box 40 x 30", &oblong, &oblong_top, 15.01, false),
        ("cube", &cube, &cube_top, 20.0, false), ("box 40 x 40", &square, &square_top, 20.0, false), ("cylinder", &rod, &rod_top, 20.0, false),
    ] {
        let r = shell_solid(part, open, t * mm, ShellSide::Inside, ShellMethod::Auto);
        let got = r.as_ref().map(|r| (r.shape.faces().len(), (vol(&r.shape) - vol(part)).abs() * 1e9 < 1e-3)).ok();
        assert_eq!(got, ok.then_some((part.faces().len(), true)), "{name} {t} mm by {}", last_shell_ways());
    }
    for (name, part, open, hollow) in [("cube", &cube, &cube_top, 0.008), ("box 40 x 40", &square, &square_top, 0.016), ("cylinder", &rod, &rod_top, 0.01257)] {
        let r = shell_solid(part, open, 19.99 * mm, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
        let got = (vol(part) - vol(&r)) * 1e9;
        assert!((got - hollow).abs() < 1e-3, "{name} 19.99 mm: {got} by {}", last_shell_ways());
    }
    // (A floor 0.01 mm short of the opened face: a hollow as shallow.)
    for (name, part, open, t, want, faces) in [("plate from its top", &plate, &plate_top, 2.99, 7181.6224, 11), ("disc", &disc, &disc_top, 7.99, 4924.8825, 5)] {
        let r = shell_solid(part, open, t * mm, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
        let got = vol(&r) * 1e9;
        assert!((got - want).abs() < 1e-3 && r.faces().len() == faces, "{name} {t} mm: {got} mm3, {} faces by {}", r.faces().len(), last_shell_ways());
    }
    // (Thicker than two walls by a little: a hollow as narrow.)
    for gap in [0.02, 0.5] {
        let plate = b([0.0; 3], [60.0, 40.0, 4.0 + gap]);
        let front = faces_where(&plate, |c| c.y.abs() < 1e-9);
        let r = shell_solid(&plate, &front, 2.0 * mm, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
        let hollow = (vol(&plate) - vol(&r)) * 1e9;
        assert!((hollow - 56.0 * 38.0 * gap).abs() < 1e-3, "{gap}: {hollow}");
    }
    let elsewhere = cut(&plate, &b([10.0, 10.0, 1.4], [20.0, 30.0, 1.6])).unwrap().shape;
    assert!(!shell_opens_somewhere(&plate, &front, &elsewhere, 2.0 * mm).unwrap(), "a hollow that isn't at the opening");
    let slit = cut(&plate, &b([7.0, -1.0, 1.4], [7.3, 30.0, 1.41])).unwrap().shape;
    assert!(shell_opens_somewhere(&plate, &front, &slit, 2.0 * mm).unwrap(), "a slit in the front");
    let side = faces_where(&cup, |c| (c.z - 20.0 * mm).abs() < 1e-9);
    assert_eq!(side.len(), 1);
    assert!(!shell_opens_somewhere(&cup, &side, &cup, 2.0 * mm).unwrap(), "the cup's side");
    let hole = cut(&cup, &b([14.0, 0.1, 7.0], [15.0, 0.2, 7.1])).unwrap().shape;
    assert!(shell_opens_somewhere(&cup, &side, &hole, 2.0 * mm).unwrap(), "a hole in the cup's side");
    assert!(shell_opens_somewhere(&plate, &[&faces_where(&plate, |c| (c.y - 40.0 * mm).abs() < 1e-9)[..], &front].concat(), &slit, 2.0 * mm).unwrap(), "one of two faces");
}

/// Walls that touch along a sheet all over a part far larger than they are thick: the part as it was, as on a small one; any
/// thicker an error (points a part of a wall apart gave up on these, and the slabs had nothing to leave).
#[test]
fn walls_that_touch_all_over_a_large_part_leave_it_as_it_is() {
    set_working_scale(1000.0).unwrap();
    let mm = 1e-3;
    let b = |a: [f64; 3], b: [f64; 3]| bx(a.map(|x| x * mm), b.map(|x| x * mm));
    let c = |x: f64, y: f64, z: f64, r: f64, h: f64| cyl_z(x * mm, y * mm, z * mm, r * mm, h * mm);
    let plate = b([0.0; 3], [200.0, 150.0, 4.0]);
    let holed = cut(&cut(&plate, &c(60.0, 60.0, -1.0, 20.0, 10.0)).unwrap().shape, &c(140.0, 90.0, -1.0, 5.0, 10.0)).unwrap().shape;
    let cup = cut(&c(0.0, 0.0, 0.0, 50.0, 100.0), &c(0.0, 0.0, 2.0, 48.0, 100.0)).unwrap().shape;
    let tray = cut(&b([0.0; 3], [200.0, 150.0, 100.0]), &b([4.0; 3], [196.0, 146.0, 200.0])).unwrap().shape;
    let front = |s: &Shape| faces_where(s, |c| c.y.abs() < 1e-9);
    let top = |s: &Shape, z: f64| faces_where(s, |c| (c.z - z * mm).abs() < 1e-9);
    for (name, part, open, t) in [("plate", &plate, front(&plate), 2.0), ("plate from its top", &plate, top(&plate, 4.0), 4.0),
        ("plate with holes", &holed, front(&holed), 2.0), ("cup", &cup, top(&cup, 100.0), 1.0), ("tray", &tray, top(&tray, 100.0), 2.0)] {
        assert_eq!(open.len(), 1, "{name}");
        let r = shell_solid(part, &open, t * mm, ShellSide::Inside, ShellMethod::Auto);
        let same = r.as_ref().is_ok_and(|r| r.shape.faces().len() == part.faces().len() && (vol(&r.shape) - vol(part)).abs() * 1e9 < 1e-3);
        assert!(same, "{name} {t} mm by {}", last_shell_ways());
        assert!(shell_solid(part, &open, (t + 0.01) * mm, ShellSide::Inside, ShellMethod::Auto).is_err(), "{name} a little thicker by {}", last_shell_ways());
    }
}

/// Walls that meet in a single point only are an error, as along a line (live
/// shell-walls-touch-1224: cones and a half ball opened at their flat base).
#[test]
fn a_shell_whose_walls_meet_in_a_point_is_an_error() {
    set_working_scale(1000.0).unwrap();
    let mm = 1e-3;
    let cone = |r: f64, h: f64| make_cone(&Plane::from_normal(DVec3::ZERO, DVec3::Z), r * mm, 0.0, h * mm, std::f64::consts::TAU).unwrap();
    let ball = make_sphere(&Plane::from_normal(DVec3::ZERO, DVec3::Z), 20.0 * mm, std::f64::consts::TAU).unwrap();
    let half = cut(&ball, &bx([-30.0 * mm, -30.0 * mm, -30.0 * mm], [30.0 * mm, 30.0 * mm, 0.0])).unwrap().shape;
    for (name, part, touch) in [("cone 40 x 40", cone(20.0, 40.0), 40.0 / 5f64.sqrt()), ("cone 60 x 40", cone(30.0, 40.0), 24.0), ("half ball", half, 20.0)] {
        let base = faces_where(&part, |c| c.z.abs() < 1e-9);
        assert_eq!(base.len(), 1, "{name}");
        let r = shell_solid(&part, &base, touch * mm, ShellSide::Inside, ShellMethod::Auto);
        assert!(r.is_err(), "{name} {touch} mm by {}", last_shell_ways());
    }
}

/// A face so narrow that the walls beside it cover it all: what lies deeper is hollow, though that face doesn't open
/// (motor-mount-jack at 1 mm, opened at a cone 0.7 mm wide; the block under a sleeve is the same).
#[test]
fn a_shell_opened_at_a_narrow_chamfer_is_hollow_and_closed() {
    set_working_scale(1000.0).unwrap();
    let mm = 1e-3;
    let block = bx([-20.0 * mm, -20.0 * mm, 0.0], [20.0 * mm, 20.0 * mm, 20.0 * mm]);
    let bored = cut(&block, &cyl_z(0.0, 0.0, -mm, 3.0 * mm, 22.0 * mm)).unwrap().shape;
    let sink = make_cone(&Plane::from_normal(DVec3::new(0.0, 0.0, 19.3 * mm), DVec3::Z), 3.0 * mm, 3.7 * mm, 0.7 * mm, std::f64::consts::TAU).unwrap();
    let part = cut(&bored, &sink).unwrap().shape;
    let cone: Vec<Shape> = part.faces().into_iter().filter(|f| matches!(f.face_surface(), Ok(Surface::Cone { .. }))).collect();
    assert_eq!(cone.len(), 1);
    let r = shell_solid(&part, &cone, 1.0 * mm, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    let hollow = (vol(&part) - vol(&r)) * 1e9;
    let right = 18.0 * (38.0 * 38.0 - std::f64::consts::PI * 16.0);
    assert!((hollow - right).abs() < 1e-3, "{hollow} mm3 of {right} by {}", last_shell_ways());
    assert!(!shell_opens_somewhere(&part, &cone, &r, 1.0 * mm).unwrap());
}

/// The check behind it sees a ring a hundredth of a wall wide in a plane, a cylinder, a cone and a loft's face, between the
/// points it looks at, and none where the ring is filled.
#[test]
fn a_shells_opening_check_sees_a_thin_ring() {
    set_working_scale(1000.0).unwrap();
    let mm = 1e-3;
    let block = bx([-20.0 * mm, -20.0 * mm, 0.0], [20.0 * mm, 20.0 * mm, 20.0 * mm]);
    let rod = cyl_z(0.0, 0.0, 0.0, 10.0 * mm, 30.0 * mm);
    let cone = make_cone(&Plane::from_normal(DVec3::ZERO, DVec3::Z), 10.0 * mm, 5.0 * mm, 30.0 * mm, std::f64::consts::TAU).unwrap();
    let (loft, top, _) = lofted_and_shelled();
    let ring = |z: f64, h: f64, r: f64, w: f64| cut(&cyl_z(0.0, 0.0, z * mm, (r + w) * mm, h * mm), &cyl_z(0.0, 0.0, (z - 1.0) * mm, r * mm, (h + 2.0) * mm)).unwrap().shape;
    let side = |s: &Shape| faces_where(s, |c| c.z > 1.0 * mm && c.z < 29.0 * mm && c.x.abs() < 1e-6 && c.y.abs() < 1e-6);
    let (flat, round, slanted) = (faces_where(&block, |c| (c.z - 20.0 * mm).abs() < 1e-9), side(&rod), side(&cone));
    // (Of the loft: its four sides, a slit across them.)
    let sides: Vec<Shape> = loft.faces().into_iter().filter(|f| !matches!(f.face_surface(), Ok(Surface::Plane(_)))).collect();
    let across = bx([-50.0 * mm, -50.0 * mm, 11.3 * mm], [50.0 * mm, 50.0 * mm, 11.31 * mm]);
    let inner = make_cylinder(&Plane::from_normal(DVec3::new(8.0 * mm, 10.0 * mm, 0.0), DVec3::Z), 2.0 * mm, 20.0 * mm, std::f64::consts::TAU).unwrap();
    for (name, part, open, tool) in [
        ("plane", &block, &flat, ring(15.0, 10.0, 7.3, 0.01)),
        ("cylinder", &rod, &round, ring(11.3, 0.01, 8.0, 5.0)),
        ("cone", &cone, &slanted, ring(11.3, 0.01, 4.0, 9.0)),
        ("loft", &loft, &sides, cut(&across, &inner).unwrap().shape),
    ] {
        assert!(!open.is_empty() && top.len() == 1, "{name}");
        let r = cut(part, &tool).unwrap().shape;
        assert!(vol(&r) < vol(part), "{name}");
        assert!(shell_opens_somewhere(part, open, &r, mm).unwrap(), "{name}: a ring");
        assert!(!shell_opens_somewhere(part, open, part, mm).unwrap(), "{name}: the part");
    }
}

/// The same loft shelled as a user does, by the slabs (7 s on a Mac, up to 33 s of CPU on a server).
#[test]
#[ignore = "T2: 7 to 33 s"]
fn a_lofts_shell_isnt_refused_for_its_wall() {
    set_working_scale(1000.0).unwrap();
    let (loft, top, _) = lofted_and_shelled();
    let r = with_blend_budget(200.0, || shell_solid(&loft, &top, 1e-3, ShellSide::Inside, ShellMethod::Auto)).unwrap().shape;
    assert!(r.is_valid() && (vol(&r) * 1e9 - 1548.3638).abs() < 0.01, "{} mm3 by {}", vol(&r) * 1e9, last_shell_path());
}

/// qa's cli-chamfer-hang-pre, its Shell 3: a cavity closed all round, as live's (31 faces, 106127.199 mm³), its walls
/// thinner behind recesses 3 and 0.1 mm deep. Refused as hollowing nothing, the slabs' opened body came instead.
#[test]
fn a_closed_cavity_behind_shallow_recesses_is_kept() {
    set_working_scale(1000.0).unwrap();
    let part = read_brep(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell/chamfer-hang-pre-shell3-input.brep")).unwrap();
    let r = shell_solid(&part, &[part.faces()[22].clone()], 5e-3, ShellSide::Inside, ShellMethod::Auto).unwrap();
    assert_eq!(r.shape.faces().len(), 31, "by {}", last_shell_path());
    assert!((vol(&r.shape) * 1e9 - 106127.199).abs() < 0.01, "{} mm³ by {}", vol(&r.shape) * 1e9, last_shell_path());
}

/// A coiled wire as thick as one wall, its axis just half a wall deep: told before the slabs, seconds on a spring. A box of
/// walls a tenth as thick, too many points to tell before: by its slabs, no other way after them.
#[test]
fn a_thin_wire_and_a_thin_walled_box_are_refused_early() {
    set_working_scale(1000.0).unwrap();
    let mm = 1e-3;
    let coil: Vec<DVec3> = (0..=20).map(|k| f64::from(k) * std::f64::consts::TAU / 16.0).map(|a| DVec3::new(4.0 * a.cos(), 4.0 * a.sin(), 2.0 * a / std::f64::consts::TAU) * mm).collect();
    let path = make_wire(&[make_interpolated_spline(&coil, &[], false).unwrap()]).unwrap();
    let round = make_wire(&[make_circle(coil[0], DVec3::new(0.0, 4.0, 1.0 / std::f64::consts::PI).normalize(), 0.5 * mm).unwrap()]).unwrap();
    let wire = sweep_pipe(&make_face_from_wire(&round, true).unwrap(), &path).unwrap().shape;
    let end = faces_where(&wire, |c| c.distance(coil[0]) < 0.01 * mm);
    let block = bx([0.0; 3], [60.0 * mm, 40.0 * mm, 20.0 * mm]);
    let thin = shell_solid(&block, &faces_where(&block, |c| (c.y - 40.0 * mm).abs() < 1e-9), 0.1 * mm, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
    // (A rib one and a half walls thick is all that stands a wall's depth behind the bottom.)
    let ribbed = fuse(&thin, &bx([29.25 * mm, 0.05 * mm, 0.05 * mm], [30.75 * mm, 39.0 * mm, 19.95 * mm])).unwrap().shape;
    let bottom = faces_where(&ribbed, |c| c.z.abs() < 1e-9);
    for (name, part, open, before) in [("wire", &wire, &end, true), ("thin box", &ribbed, &bottom, false)] {
        assert_eq!(open.len(), 1, "{name}");
        let r = shell_solid(part, open, mm, ShellSide::Inside, ShellMethod::Auto);
        let ways = last_shell_ways();
        assert!(r.as_ref().is_err_and(|e| e.to_string().contains("the walls fill the part")), "{name}: {:?} by {ways}", r.map(|r| vol(&r.shape) * 1e9));
        assert!(if before { !ways.contains("offset") } else { ways.ends_with("slabs") }, "{name}: seen only after {ways}");
    }
}

/// A drafted housing (qa's c2-housing-draft) opened at its bottom: its 60 slabs' edges run along one another, no union of
/// them builds, and its faces' offset sheets leave walls up to 1.5 mm thick beside its four lugs where 1 mm was asked (3.1 mm3
/// a lug): refused until those hollows are cut too (SHELL-DRAFTED-HOUSING-LUGS). A build of 12-28 said 1,125.1279 mm3.
#[test]
#[ignore = "T2: ~45 s"]
fn a_drafted_housing_isnt_opened_at_its_bottom_with_walls_too_thick() {
    const HOUSING_WORK: u64 = 2_600_000;
    set_working_scale(1000.0).unwrap();
    let part = read_brep(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell/housing-draft-input.brep")).unwrap();
    let open = [part.faces()[6].clone()];
    let shelled = || shell_solid(&part, &open, 1e-3, ShellSide::Inside, ShellMethod::Auto);
    let (r, steps) = with_blend_budget(600.0, || with_work_counted("the housing's Shell", HOUSING_WORK, shelled));
    let ways = last_shell_ways();
    if let Ok(r) = r {
        panic!("{} mm3 by {ways}: look at the walls beside its lugs", vol(&r.shape) * 1e9);
    }
    assert!(ways.contains("slabs") && steps <= HOUSING_WORK, "{steps} steps by {ways}");
}

/// The same housing opened at its lug's side: the lug's cones have left-handed frames, and OCCT offsets those to the wrong side.
/// Its other lugs' undersides run smoothly into the ring's: the slits over them, under 1 mm high, are hollow too.
#[test]
#[ignore = "T2: ~30 s"]
fn a_housing_whose_cones_are_left_handed_opens_at_its_lug() {
    set_working_scale(1000.0).unwrap();
    let part = read_brep(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell/housing-draft-input.brep")).unwrap();
    let open = [part.faces()[20].clone()];
    let r = with_blend_budget(600.0, || shell_solid(&part, &open, 1e-3, ShellSide::Inside, ShellMethod::Auto));
    let r = r.unwrap_or_else(|e| panic!("{e} by {}", last_shell_ways())).shape;
    let v = vol(&r) * 1e9;
    assert!(r.is_valid() && (v - 1138.0002).abs() < 0.02, "{v} mm3 by {}", last_shell_ways());
    let (thin, thick, of) = wrong_walls(&part, &open, 1e-3, &r, 100);
    assert!(thin.is_empty() && thick.is_empty(), "of {of} points {} thin, {} thick: {:?}", thin.len(), thick.len(), thin.iter().chain(&thick).next());
}

/// A made-up drafted housing opened at the side of one of its four lugs (0-based face 3), and at its bottom (0), against
/// live's volumes and faces (12-30): the lug's hollow runs into the ring's beside the ring's wall, and where the lugs are
/// solid (1.6 mm) the opened side stays shut.
#[test]
#[ignore = "T2: ~40 s each"]
fn a_made_up_housing_opens_at_its_lugs_side_as_live() {
    let part = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell/housing-lugs-input.brep");
    let live = [(3, 1.0, 4016.666, 46), (3, 1.2, 4724.744, 46), (3, 1.45, 5524.948, 53), (3, 1.6, 5941.371, 37), (0, 0.5, 1519.055, 46), (0, 1.0, 2952.121, 46)];
    let wrong: Vec<String> = std::thread::scope(|s| {
        let runs = live.map(|(face, mm, volume, faces)| {
            let part = &part;
            s.spawn(move || {
                set_working_scale(1000.0).unwrap();
                let part = read_brep(part).unwrap();
                let (open, t) = ([part.faces()[face].clone()], mm * 1e-3);
                let r = match with_blend_budget(600.0, || shell_solid(&part, &open, t, ShellSide::Inside, ShellMethod::Auto)) {
                    Ok(r) => r.shape,
                    Err(e) => return Some(format!("face {face} {mm} mm: {e} by {}", last_shell_ways())),
                };
                let v = vol(&r) * 1e9;
                let (thin, thick, _) = wrong_walls(&part, &open, t, &r, 100);
                let right = r.is_valid() && (v - volume).abs() < 0.15 && r.faces().len() == faces && thin.is_empty() && thick.is_empty();
                (!right).then(|| format!("face {face} {mm} mm: {v:.3} mm3, {} faces, live {volume}, {faces}; {} thin, {} thick", r.faces().len(), thin.len(), thick.len()))
            })
        });
        runs.into_iter().filter_map(|h| h.join().unwrap()).collect()
    });
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A sprocket opened at one of its teeth's sides, 1 mm walls: a face that stays gets no slab, and its wall comes from its
/// neighbours' slabs. Refused for that in a build of 12-27; only an outward Shell may be.
#[test]
#[ignore = "T2: ~10 s"]
fn a_face_without_a_slab_of_its_own_is_no_reason_to_refuse_an_inward_shell() {
    set_working_scale(1000.0).unwrap();
    let part = read_brep(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell/sprocket-input.brep")).unwrap();
    let r = with_blend_budget(300.0, || shell_solid(&part, &[part.faces()[10].clone()], 1e-3, ShellSide::Inside, ShellMethod::Auto));
    let r = r.unwrap_or_else(|e| panic!("{e} by {}", last_shell_ways())).shape;
    let v = vol(&r) * 1e9;
    assert!(r.is_valid() && (v - 2498.4547).abs() < 0.05, "{v} mm3 by {}", last_shell_ways());
}

/// A plate 20 mm thick with a hole and a free-form end, two sides opened: 20 mm walls are an error, no point is deeper than
/// 10 mm (a jack like it came back damaged as Ok). 9 mm walls leave a hollow 2 mm high, which stays Ok.
#[test]
fn a_part_thinner_than_the_wall_everywhere_is_refused_and_a_small_hollow_stays() {
    set_working_scale(1000.0).unwrap();
    let mm = 1e-3;
    let end: Vec<DVec3> = [(0.0, 0.0), (10.0, 1.0), (20.0, -0.75), (30.0, 0.0)].map(|(x, y)| DVec3::new(x, 60.0 + y, 0.0) * mm).to_vec();
    let at = |x: f64, y: f64| DVec3::new(x, y, 0.0) * mm;
    let sides = [(at(30.0, 60.0), at(30.0, 0.0)), (at(30.0, 0.0), at(0.0, 0.0)), (at(0.0, 0.0), at(0.0, 60.0))];
    let mut edges = vec![make_interpolated_spline(&end, &[], false).unwrap()];
    edges.extend(sides.map(|(a, b)| make_line(a, b).unwrap()));
    let plate = extrude(&make_face_from_wire(&make_wire(&edges).unwrap(), true).unwrap(), DVec3::Z * 20.0 * mm).unwrap().shape;
    let part = cut(&plate, &cyl_z(6.0 * mm, 8.0 * mm, -mm, 2.0 * mm, 22.0 * mm)).unwrap().shape;
    let open = faces_where(&part, |c| c.y.abs() < 1e-9 || (c.x - 30.0 * mm).abs() < 1e-9);
    assert_eq!(open.len(), 2);

    let r = shell_solid(&part, &open, 20.0 * mm, ShellSide::Inside, ShellMethod::Auto);
    assert!(r.as_ref().is_err_and(|e| e.to_string().contains("the walls fill the part")), "{:?} by {}", r.map(|r| vol(&r.shape) * 1e9), last_shell_ways());

    let r = shell_solid(&part, &open, 9.0 * mm, ShellSide::Inside, ShellMethod::Auto);
    let r = r.unwrap_or_else(|e| panic!("the small hollow: {e} by {}", last_shell_ways())).shape;
    // (Every point more than 9 mm from the faces that stay, counted on a 0.02 mm grid.)
    let taken = (vol(&part) - vol(&r)) * 1e9;
    assert!(r.is_valid() && (1889.0..1893.0).contains(&taken), "{taken} mm3 taken by {}", last_shell_ways());
}

/// A shallow recess counts as no wall before anything is built: a cavity may pass it by, so only what was built tells. A
/// block as thin without one is told at once.
#[test]
fn a_shallow_recess_is_no_proof_that_the_walls_fill_the_part() {
    set_working_scale(1000.0).unwrap();
    let b = |a: [f64; 3], b: [f64; 3]| bx(a.map(|x| x * 1e-3), b.map(|x| x * 1e-3));
    let recessed = |floor: f64| cut(&b([0.0; 3], [60.0, 40.0, floor + 3.0]), &b([2.0, 2.0, floor], [58.0, 38.0, 50.0])).unwrap().shape;
    for (name, part, told, left) in [("plain", b([0.0; 3], [60.0, 40.0, 9.0]), true, None), ("floor 9", recessed(9.0), false, None), ("floor 12", recessed(12.0), false, Some(26_452.0))] {
        let front = faces_where(&part, |c| c.y.abs() < 1e-9);
        assert_eq!(front.len(), 1, "{name}");
        let r = shell_solid(&part, &front, 5e-3, ShellSide::Inside, ShellMethod::Auto);
        assert_eq!(last_shell_ways().is_empty(), told, "{name}: told before anything is built");
        assert_eq!(r.as_ref().ok().map(|r| (vol(&r.shape) * 1e9).round()), left, "{name}: {:?}", r.err());
    }
}

/// A block with a sleeve on it, its hole ending on the block or going through: the sleeve stays solid where it is one
/// wall thick as where it is thicker (live's volumes: live/bool/sleeve-shell-1223).
#[test]
fn a_sleeve_on_a_block_stays_solid_as_live() {
    set_working_scale(1000.0).unwrap();
    let mm = 1e-3;
    let on_block = fuse(&bx([-20.0 * mm, -20.0 * mm, 0.0], [20.0 * mm, 20.0 * mm, 20.0 * mm]), &cyl_z(0.0, 0.0, 19.0 * mm, 7.0 * mm, 16.0 * mm)).unwrap().shape;
    let hole = |from: f64| cut(&on_block, &cyl_z(0.0, 0.0, from * mm, 6.0 * mm, (36.0 - from) * mm)).unwrap().shape;
    let (blind, through) = (hole(20.0), hole(-1.0));
    let mut wrong = Vec::new();
    for (name, part, t, open, live) in [
        ("blind", &blind, 1.0, "rim bottom", 5176.611), ("blind", &blind, 0.9, "rim bottom", 4741.127),
        ("blind", &blind, 1.0, "bottom side", 4454.611), ("blind", &blind, 0.9, "bottom side", 4084.469),
        ("blind", &blind, 1.0, "rim floor", 6507.513), ("blind", &blind, 0.9, "rim floor", 5949.234),
        ("blind", &blind, 1.0, "floor bottom", 5063.513), ("blind", &blind, 0.9, "floor bottom", 4635.918),
        ("blind", &blind, 1.0, "rim", 6620.611), ("blind", &blind, 0.9, "rim", 6054.443),
        ("blind", &blind, 1.0, "bottom", 5176.611), ("blind", &blind, 0.9, "bottom", 4741.127),
        ("through", &through, 1.0, "rim bottom", 5839.487), ("through", &through, 0.9, "rim bottom", 5335.990),
        ("through", &through, 1.0, "rim top", 5839.487), ("through", &through, 0.9, "rim top", 5335.990),
        ("through", &through, 1.0, "bottom side", 5117.487), ("through", &through, 0.9, "bottom side", 4679.332),
        ("through", &through, 1.0, "rim", 7129.549), ("through", &through, 0.9, "rim", 6514.692),
    ] {
        let mut faces = Vec::new();
        for face in open.split(' ') {
            let found: Vec<Shape> = part.faces().into_iter().filter(|f| {
                let (c, b) = (f.centroid().unwrap() / mm, f.bounding_box(true).unwrap());
                let (up, wide) = ((b.max.z - b.min.z) / mm < 1e-3, (b.max.x - b.min.x) / mm > 39.0);
                match face {
                    "rim" => up && (c.z - 35.0).abs() < 1e-6,
                    "bottom" => up && c.z.abs() < 1e-6,
                    "side" => (c.x - 20.0).abs() < 1e-6,
                    "floor" => up && !wide && (c.z - 20.0).abs() < 1e-6,
                    _ => up && wide && (c.z - 20.0).abs() < 1e-6,
                }
            }).collect();
            assert_eq!(found.len(), 1, "{name} {face}");
            faces.extend(found);
        }
        let got = shell_solid(part, &faces, t * mm, ShellSide::Inside, ShellMethod::Auto).map(|r| vol(&r.shape) * 1e9);
        println!("{name} {t} {open}: {got:?} for {live} by {}", last_shell_path());
        if !got.as_ref().is_ok_and(|v| (v - live).abs() < 1e-6 * live) {
            wrong.push(format!("{name} {t} {open}: {got:?} for {live}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// At 1.5 mm live has no wall. Ours leaves what the part's points at least that far from every kept face leave (within
/// the 1 % their grid reads).
#[test]
fn a_cup_with_a_bent_hose_shells_where_live_does_not() {
    for (name, removed, wall) in [("fold-hose-fillet", 17, 4170.2), ("fold-hose", 16, 4150.9)] {
        let (v, _) = fold_case(name, removed, 1.5).unwrap();
        assert!((v - wall).abs() < 1e-2 * wall, "{name}: {v} for {wall}");
    }
}

/// The folding hose's faces are whole, as live's: a closed face stays one, and a fillet's offset goes on past its fold in
/// the same face. (Live's 35 at 2.5 mm have the five of the hollow it takes out.)
#[test]
fn a_cup_with_a_bent_hose_has_lives_faces() {
    for (name, removed, t, live) in [("fold-hose-fillet", 17, 1.4, 41), ("fold-hose", 16, 1.4, 33), ("fold-hose-fillet", 17, 2.5, 30)] {
        let (_, n) = fold_case(name, removed, t).unwrap();
        assert_eq!(n, live, "{name} at {t} mm");
    }
}

/// A moved part with a free-form corner and through holes, shelled over and over: Shell's threads made a moved
/// cylinder's surface at the same time (since v0.4.90), a crash about once in 25 of these. In a process of its own.
#[test]
#[ignore = "T2: 200 Shells to meet a race, ~10 s"]
fn a_moved_parts_shell_is_free_of_races() {
    const NAME: &str = "shell::a_moved_parts_shell_is_free_of_races";
    if std::env::var_os("NOSHAPE_TEST_SHELL_RACE").is_none() {
        let status = std::process::Command::new(std::env::current_exe().unwrap()).args([NAME, "--exact", "--ignored", "--nocapture"]).env("NOSHAPE_TEST_SHELL_RACE", "1").status().unwrap();
        assert!(status.success(), "{status}");
        return;
    }
    let mut part = mixed_corner();
    for i in 0..15 {
        part = cut(&part, &cyl_z(7.0 + 6.0 * (i % 5) as f64, 6.0 + 5.0 * (i / 5) as f64, -1.0, 0.9, 20.0)).unwrap().shape;
    }
    let turn = Transform::Rotate { origin: DVec3::new(3.0, 1.0, 2.0), axis: DVec3::new(0.2, 0.3, 1.0), angle: 0.7 };
    // (Not copied: the faces keep the move as their location.)
    let part = transform(&part, &turn, false).unwrap().shape;
    let up = turn.matrix().transform_vector3(DVec3::Z);
    let height = |f: &Shape| f.centroid().unwrap().dot(up);
    let far = part.faces().iter().map(height).fold(f64::MIN, f64::max);
    let top: Vec<Shape> = part.faces().into_iter().filter(|f| height(f) > far - 1e-6).collect();
    assert_eq!(top.len(), 1);
    let first = vol(&shell_solid(&part, &top, 1.0, ShellSide::Inside, ShellMethod::Quadrics).unwrap().shape);
    for _ in 1..200 {
        let v = vol(&shell_solid(&part, &top, 1.0, ShellSide::Inside, ShellMethod::Quadrics).unwrap().shape);
        assert!(close(v, first), "{v} after {first}");
    }
}

/// Two blocks joined by a bar thinner than two walls: the one the opening can't reach gets a closed hollow (live, REST
/// 12-27: 8054 to 4470 and 6325.5968 to 3510.7298 at 2 mm; at 1 mm the bar is hollow through, 2538 and 1993.3405).
#[test]
fn a_block_behind_a_thin_bar_is_hollowed_too() {
    set_working_scale(1000.0).unwrap();
    let bx = |a: f64, z0: f64, z1: f64| make_box_corners(DVec3::new(-a, -a, z0) * 1e-3, DVec3::new(a, a, z1) * 1e-3).unwrap();
    let cy = |r: f64, z0: f64, z1: f64| make_cylinder(&Plane::from_normal(DVec3::new(0.0, 0.0, z0 * 1e-3), DVec3::Z), r * 1e-3, (z1 - z0) * 1e-3, std::f64::consts::TAU).unwrap();
    let join = |a: Shape, b: Shape, c: Shape| fuse(&fuse(&a, &b).unwrap().shape, &c).unwrap().shape;
    let square = join(bx(10.0, 0.0, 10.0), bx(1.5, 10.0, 16.0), bx(10.0, 16.0, 26.0));
    let round = join(cy(10.0, 0.0, 10.0), cy(1.5, 10.0, 16.0), cy(10.0, 16.0, 26.0));
    for (name, part, t, live) in [("square", &square, 2.0, 4470.0), ("square", &square, 1.0, 2538.0), ("round", &round, 2.0, 3510.7298), ("round", &round, 1.0, 1993.3405)] {
        let all = part.faces();
        let top = all.iter().position(|f| (f.centroid().unwrap().z - 0.026).abs() < 1e-7).unwrap();
        let r = shell_solid(part, &all[top..=top], t * 1e-3, ShellSide::Inside, ShellMethod::Auto).unwrap();
        let v = vol(&r.shape) * 1e9;
        assert!((v - live).abs() < 1e-3, "{name} {t} mm: {v}, live {live}");
    }
}

/// The same with 1 mm fillets: round the lower block's upper rim, where the offsets fold, the sealed block's hollow is the
/// plain cylinder still; at the bar's feet, whose offsets would cross its axis, too (live, REST 12-27: 6330.2443 to 3515.3773).
#[test]
fn a_filleted_block_behind_a_thin_bar_is_hollowed_too() {
    set_working_scale(1000.0).unwrap();
    let cy = |r: f64, z0: f64, z1: f64| make_cylinder(&Plane::from_normal(DVec3::new(0.0, 0.0, z0 * 1e-3), DVec3::Z), r * 1e-3, (z1 - z0) * 1e-3, std::f64::consts::TAU).unwrap();
    let plain = fuse(&fuse(&cy(10.0, 0.0, 10.0), &cy(1.5, 10.0, 16.0)).unwrap().shape, &cy(10.0, 16.0, 26.0)).unwrap().shape;
    for (name, at, many, left) in [("rim", 0.010, 1, 3497.5471), ("feet", 0.0015, 2, 3515.3773)] {
        let round = |e: &EdgeInfo, z: f64| (e.start.z - z).abs() < 1e-7 && (e.end.z - z).abs() < 1e-7 && (e.start.truncate().length() - at).abs() < 1e-7;
        let edges = edges_where(&plain, |e| round(e, 0.010) || (many == 2 && round(e, 0.016)));
        assert_eq!(edges.len(), many, "{name}");
        let part = fillet(&plain, &edges, 1e-3).unwrap().shape;
        let all = part.faces();
        let top = all.iter().position(|f| (f.centroid().unwrap().z - 0.026).abs() < 1e-7).unwrap();
        let v = vol(&shell_solid(&part, &all[top..=top], 2e-3, ShellSide::Inside, ShellMethod::Auto).unwrap().shape) * 1e9;
        assert!((v - left).abs() < 1e-2, "{name}: {v} for {left}");
    }
}

/// A sculpted loft with rounded corners, its flat bottom taken off, its top edge sharp and rounded. Live's volumes and its
/// wall where it meets the opening (at x = 0): its own surface goes on to there.
#[test]
fn a_sculpted_parts_wall_goes_on_to_its_opening_as_live() {
    let sharp = (&include_bytes!("data/shell/smooth-sculpt.bin")[..], 1);
    let round = (&include_bytes!("data/shell/smooth-sculpt-round.bin")[..], 3);
    let (inner, outer) = ([-0.024813934, 0.024282368], [-0.028880988, 0.028418791]);
    for ((data, bottom), side, volume, walls) in [
        (sharp, ShellSide::Inside, 27544.347, inner),
        (round, ShellSide::Inside, 27373.365, inner),
        (sharp, ShellSide::Outside, 30192.167, outer),
        (round, ShellSide::Outside, 29903.627, outer),
    ] {
        let part = Shape::from_bin_bytes(data).unwrap();
        let r = shell_solid(&part, &[part.faces()[bottom].clone()], 0.002, side, ShellMethod::Auto).unwrap().shape;
        assert_eq!(last_shell_path(), "smooth");
        assert!(r.is_valid());
        let mm3 = 1e9 * r.volume().unwrap();
        assert!((mm3 / volume - 1.0).abs() < 1e-4, "{mm3} against live's {volume}");
        let across = section_plane(&r, &Plane::new(DVec3::ZERO, DVec3::X, DVec3::Y)).unwrap();
        let ends: Vec<DVec3> = across.vertices().iter().map(|v| v.vertex_point().unwrap()).filter(|p| p.z.abs() < 1e-8).collect();
        for y in walls.into_iter().chain([-0.026847951, 0.026352001]) {
            assert!(ends.iter().any(|p| (p.y - y).abs() < 1e-7), "no wall at y = {y}: {ends:?}");
        }
    }
}

/// Mouths a smooth wall's offset doesn't end at: a bowl leaning out at its rim, the same bowl under a dome, and cut by a
/// plane that meets its rim. The openings take no wall, so the last two are the bowl's wall within the same sphere and box.
#[test]
fn a_smooth_wall_goes_on_past_curved_and_adjoining_openings() {
    let mm3 = |s: &Shape| 1e9 * s.volume().unwrap();
    let hollowed = |data: &[u8], open: &[usize], inner: usize| {
        let part = Shape::from_bin_bytes(data).unwrap();
        let open: Vec<Shape> = open.iter().map(|&i| part.faces()[i].clone()).collect();
        let r = shell_solid(&part, &open, 0.002, ShellSide::Inside, ShellMethod::Auto).unwrap();
        assert_eq!(last_shell_path(), "smooth");
        assert!(r.shape.is_valid());
        assert_eq!(r.shape.faces().len(), part.faces().len() + inner);
        r.shape
    };
    let bowl = hollowed(include_bytes!("data/shell/smooth-bowl.bin"), &[1], 1);
    // (The profile's own offset, revolved: 15367.14.)
    assert!((mm3(&bowl) - 15367.14).abs() < 0.5, "{}", mm3(&bowl));
    let dome = hollowed(include_bytes!("data/shell/smooth-dome.bin"), &[1], 2);
    let sphere = make_sphere(&Plane::new(DVec3::new(0.005, 0.0, -0.05), DVec3::Z, DVec3::X), 0.078, std::f64::consts::TAU).unwrap();
    let within = mm3(&common(&bowl, &sphere).unwrap().shape);
    assert!((mm3(&dome) - within).abs() < 0.5, "{} against {within}", mm3(&dome));
    let slice = hollowed(include_bytes!("data/shell/smooth-slice.bin"), &[2, 1], 3);
    // (The same between the two profiles, cut at x = 14 mm.)
    assert!((mm3(&slice) - 10747.12).abs() < 0.5, "{}", mm3(&slice));
}

/// SHELL-OUTWARD-CONE-STEP: a ring whose bore narrows by a small cone, opened at that cone, 1 and 2 mm outward: the
/// lower bore's wall runs on up to the cone and stops there, on the part and on its mirror image (there the wall once
/// closed the opening). The volumes are worked out by hand.
#[test]
fn a_ring_opened_at_its_bores_step_stays_open() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/shell");
    for name in ["cone-ring-m", "cone-ring-p"] {
        let part = read_brep(&dir.join(format!("{name}.brep"))).unwrap();
        for (t, want) in [(1e-3, 1580.3343), (2e-3, 3826.0140)] {
            let r = shell_solid(&part, &part.faces()[6..=6], t, ShellSide::Outside, ShellMethod::Auto).unwrap().shape;
            assert!(r.is_valid() && (vol(&r) * 1e9 - want).abs() < 0.01, "{name} {t}: {} not {want} mm³", vol(&r) * 1e9);
        }
    }
}

/// SHELL-OFFSET-STOPPED (a sprocket's Shell was lost to a crash): OCCT's offset stopped at its work bound, wherever that
/// falls, is a refusal the other ways come after, never a crash on an intersection left half done.
#[test]
fn an_offset_stopped_at_its_bound_only_refuses() {
    set_working_scale(1000.0).unwrap();
    let block = make_box_corners(DVec3::ZERO, DVec3::new(0.04, 0.03, 0.02)).unwrap();
    let boss = make_cylinder(&Plane::new(DVec3::new(0.02, 0.015, 0.01), DVec3::Z, DVec3::X), 0.008, 0.025, std::f64::consts::TAU).unwrap();
    let part = fuse(&block, &boss).unwrap().shape;
    let bottom: Vec<Shape> = part.faces().into_iter().filter(|f| f.centroid().unwrap().z < 1e-6).collect();
    let by_offset = |steps: u64| {
        set_offset_work(steps);
        let r = shell_solid(&part, &bottom, 2e-3, ShellSide::Inside, ShellMethod::Offset);
        set_offset_work(0);
        r.map(|r| r.shape)
    };
    let whole = by_offset(0).unwrap();
    let mut stopped = 0;
    for steps in (0..40).map(|n| (1.4f64.powi(n)) as u64) {
        match by_offset(steps) {
            Ok(r) => assert!(r.is_valid() && (vol(&r) - vol(&whole)).abs() < 1e-15, "{steps} steps: {} mm³", vol(&r) * 1e9),
            Err(_) => stopped += 1,
        }
    }
    assert!((10..40).contains(&stopped), "{stopped} of 40 stopped");
}

/// A tube on a floor (28 mm across, its bore 20 mm), `holes` holes of `r` mm round it, their edges on the cylinder of `at` mm rounded.
fn tube_with_rounded_windows(holes: usize, first: f64, r: f64, at: f64, rounding: f64) -> Shape {
    let mm = 1e-3;
    let mut s = cut(&cyl_z(0.0, 0.0, 0.0, 14.0 * mm, 40.0 * mm), &cyl_z(0.0, 0.0, 4.0 * mm, 10.0 * mm, 40.0 * mm)).unwrap().shape;
    for i in 0..holes {
        let a = first.to_radians() + std::f64::consts::TAU * i as f64 / holes as f64;
        let way = DVec3::new(a.cos(), a.sin(), 0.0);
        let hole = make_cylinder(&Plane::from_normal(DVec3::new(0.0, 0.0, 20.0 * mm), way), r * mm, 40.0 * mm, std::f64::consts::TAU).unwrap();
        s = cut(&s, &hole).unwrap().shape;
    }
    // (A hole's own seam and the tube's cut its rim in pieces.)
    let on_rim = |p: DVec3| (p.truncate().length() - at * mm).abs() < 0.01 * mm && (p.z - 20.0 * mm).abs() < 1.01 * r * mm;
    let rims = edges_where(&s, |e| on_rim(e.start) && on_rim(e.end));
    assert!((holes..=holes + 2).contains(&rims.len()), "{} rims", rims.len());
    fillet(&s, &rims, rounding * mm).unwrap().shape
}

/// A tube with rounded windows shelled from its top (once "shell failed" at every rounding: a window's ring goes round its
/// rounding but not round the wall, and it is saddle-shaped). Less than the wall, as much as it and more, and in the bore; by
/// the sheets and by the slabs the same.
#[test]
fn a_tube_with_rounded_windows_is_hollow() {
    set_working_scale(1000.0).unwrap();
    let cases = [
        (4, 0.0, 5.0, 14.0, 0.5, 6317.105),
        (1, 90.0, 5.0, 14.0, 1.5, 6565.138),
        (2, 90.0, 5.0, 14.0, 1.5, 6451.250),
        (4, 0.0, 5.0, 14.0, 1.0, 6278.982),
        (4, 0.0, 5.0, 14.0, 2.0, 6163.394),
        (4, 0.0, 4.0, 10.0, 1.5, 6478.443),
    ];
    for (holes, first, r, at, rounding, want) in cases {
        let s = tube_with_rounded_windows(holes, first, r, at, rounding);
        let top = faces_where(&s, |p| p.z > 39.999e-3);
        assert_eq!(top.len(), 1);
        let r = shell_solid(&s, &top, 1e-3, ShellSide::Inside, ShellMethod::Auto).unwrap().shape;
        let v = vol(&r) * 1e9;
        assert!((v - want).abs() < 0.1, "{holes} windows, {rounding} mm at {at}: {v} for {want} by {}", last_shell_path());
    }
}

/// Outside a turned block with a waist the wall's corner runs on along the hollow side's own offset, not straight: 3.5 mm
/// out for a wall of 1, where the slabs alone stopped at 2.3.
#[test]
fn an_outward_shells_corner_follows_a_hollow_side() {
    set_working_scale(1000.0).unwrap();
    let ring = make_torus(&Plane::from_normal(DVec3::new(0.0, 0.0, 5e-3), DVec3::Z), 15.25e-3, 7.25e-3, std::f64::consts::TAU).unwrap();
    let s = cut(&cyl_z(0.0, 0.0, 0.0, 10e-3, 10e-3), &ring).unwrap().shape;
    let top = faces_where(&s, |p| p.z > 9.999e-3);
    assert_eq!(top.len(), 1);
    let r = shell_solid(&s, &top, 1e-3, ShellSide::Outside, ShellMethod::Auto).unwrap().shape;
    let v = vol(&r) * 1e9;
    assert!((v - 1136.668).abs() < 0.05, "{v} by {}", last_shell_path());
}

/// Outward walls meet at every corner, right down to the part's own: a plate opened in one of its two slots (the other
/// slot's corner piece was cut off in the opening's plane), a tray opened at its floor (its rounds' mitres end where they
/// run smooth into its rim, where no piece could be swept) and a branch on a wider block (two edges of its corner are hollow). Each
/// had a notch down to the hollow there and said Ok.
#[test]
fn an_outward_shells_walls_meet_at_every_corner() {
    set_working_scale(1000.0).unwrap();
    let mm = 1e-3;
    let block = |a: [f64; 3], b: [f64; 3]| bx(a.map(|x| x * mm), b.map(|x| x * mm));
    let near = |s: &Shape, p: [f64; 3]| faces_where(s, |c| c.distance(DVec3::from(p) * mm) < 0.3 * mm);

    let mut plate = cut(&block([-26.0, 0.0, 0.0], [26.0, 18.0, 9.0]), &block([-2.5, -1.0, -1.0], [2.5, 4.0, 10.0])).unwrap().shape;
    plate = cut(&plate, &block([-2.5, 14.0, -1.0], [2.5, 19.0, 10.0])).unwrap().shape;
    let boss = cyl_z(0.0, 9.0 * mm, 8.0 * mm, 3.2 * mm, 5.0 * mm);
    plate = fuse(&plate, &boss).unwrap().shape;
    let back = edges_where(&plate, |e| [e.start, e.end].iter().all(|p| p.x < -2.4 * mm && p.y > 17.9 * mm && p.z > 8.9 * mm));
    plate = fillet(&plate, &back, 1.4 * mm).unwrap().shape;

    let mut tray = cut(&block([-36.0, -22.0, 0.0], [36.0, 22.0, 11.0]), &block([-32.0, -18.0, 3.0], [32.0, 18.0, 12.0])).unwrap().shape;
    let rim = edges_where(&tray, |e| [e.start, e.end].iter().all(|p| p.z > 10.9 * mm && (p.x.abs() > 35.9 * mm && p.y.abs() > 21.9 * mm)));
    tray = fillet(&tray, &rim, 2.5 * mm).unwrap().shape;

    let mut branch = fuse(&block([-70.0, -30.0, 0.0], [-25.0, 40.0, 45.0]), &block([-26.0, -12.0, 0.0], [0.0, 12.0, 10.0])).unwrap().shape;
    branch = unify_same_domain(&branch).unwrap().shape;

    // (Its corner at (-30, -12, 10): the branch's side and end below, two sloping faces above, one of its four edges hollow.)
    let mut hood = block([-50.0, -12.0, 10.0], [0.0, 30.0, 30.0]);
    for n in [DVec3::new(0.0, -0.6, 0.8), DVec3::new(-0.6, 0.0, -0.8)] {
        hood = cut(&hood, &half_space(DVec3::new(-30.0, -12.0, 10.0) * mm, n)).unwrap().shape;
    }
    hood = unify_same_domain(&fuse(&hood, &block([-30.0, -12.0, 0.0], [0.0, 12.0, 10.0])).unwrap().shape).unwrap().shape;

    // (A 0.5 mm plate, its 1 mm rounded rim ending sharp at the underside: the wall there ends where the rounding's offset
    // meets the underside's, its volume by hand. Its corners' tangent mitre stood 0.7 mm out.)
    let mut lip = block([-20.0, -15.0, -4.0], [20.0, 15.0, 1.0]);
    let upright = edges_where(&lip, |e| (e.start.z - e.end.z).abs() > 4.9 * mm);
    lip = fillet(&lip, &upright, 6.0 * mm).unwrap().shape;
    let top = edges_where(&lip, |e| e.start.z > 0.9 * mm && e.end.z > 0.9 * mm);
    lip = fillet(&lip, &top, 1.0 * mm).unwrap().shape;
    lip = cut(&lip, &block([-30.0, -30.0, -9.0], [30.0, 30.0, 0.5])).unwrap().shape;

    // (Two bars: the kink of one is level with its opening, 5 mm off, and it runs on past; the other's top edge only crosses
    // the plane of an opening far below. Both lost pieces of wall in that plane.)
    let bar = |at: &[[f64; 2]]| {
        let p = |i: usize| DVec2::from(at[i % at.len()]) * mm;
        let outline: Vec<_> = (0..at.len()).map(|i| Segment2d::Line { a: p(i), b: p(i + 1) }).collect();
        extrude(&make_face_2d(&Plane::from_normal(DVec3::ZERO, DVec3::Z), &outline, &[]).unwrap(), DVec3::Z * 12.0 * mm).unwrap().shape
    };
    let kink = bar(&[[0.0, 0.0], [30.0, 0.0], [30.0, 20.0], [18.0, 20.0], [15.0, 10.0], [18.0, 3.0], [10.0, 3.0], [10.0, 10.0], [0.0, 10.0]]);
    let stand = bar(&[[0.0, 0.0], [32.0, 0.0], [2.6, 39.2], [0.2, 37.4], [26.0, 3.0], [2.5, 3.0], [2.5, 18.0], [0.0, 18.0]]);

    let cases = [
        ("kink", &kink, [5.0, 10.0, 6.0], 2.0, 5021.583),
        ("stand", &stand, [2.5, 10.5, 6.0], 2.0, 6778.0),
        ("plate", &plate, [-2.5, 2.0, 4.5], 2.0, 7896.778),
        ("tray", &tray, [0.0, 0.0, 3.0], 1.0, 8554.694),
        ("branch", &branch, [-12.5, 12.0, 5.0], 1.0, 18798.0),
        ("hood", &hood, [-15.0, 12.0, 5.0], 1.0, 6970.848),
        ("lip", &lip, [0.0, 0.0, 1.0], 1.0, 1379.897),
    ];
    // (The slabs end the lip's wall in the opening's plane. It goes on over the rounding's whole quarter, as live's: half a
    // circle's segment more all round, along 92 mm and four corners.)
    let segment = 2.0 * (std::f64::consts::FRAC_PI_3 - 0.75f64.sqrt() / 2.0);
    let over = 92.0 * segment + std::f64::consts::TAU * (5.0 * segment + 5.0 / 6.0);
    for (name, s, at, t, volume) in cases {
        let open = near(s, at);
        assert_eq!(open.len(), 1, "{name}");
        for (method, over) in [(ShellMethod::Auto, if name == "lip" { over } else { 0.0 }), (ShellMethod::Slabs, 0.0)] {
            let r = shell_solid(s, &open, t * mm, ShellSide::Outside, method).unwrap_or_else(|e| panic!("{name} {method:?}: {e}")).shape;
            let v = vol(&r) * 1e9;
            println!("{name} {method:?}: {v:.3} mm3 {} faces by {}", r.faces().len(), last_shell_path());
            let (thin, thick, points) = wrong_walls(s, &open, t * mm, &r, 100);
            assert!(points > 1000 && thin.is_empty() && thick.is_empty(), "{name} {method:?}: {points} points, thin {thin:?}, thick {thick:?}");
            assert!((v - volume - over).abs() < 0.01, "{name} {method:?}: {v}");
        }
    }
}

/// The floor of a step 1 mm wide that runs aslant opens as an upright one does (live, hm1229-shell-step, with the same volumes on its block with three
/// steps; here by hand). None of the 49 points the face was tried at lay on it, so it counted as one with nothing behind.
#[test]
fn a_narrow_floor_aslant_opens() {
    set_working_scale(1000.0).unwrap();
    let mm = |x: f64, y: f64| DVec2::new(x, y) * 1e-3;
    let prism = |z: f64, h: f64, at: &[DVec2]| {
        let outline: Vec<_> = (0..at.len()).map(|i| Segment2d::Line { a: at[i], b: at[(i + 1) % at.len()] }).collect();
        extrude(&make_face_2d(&Plane::from_normal(DVec3::Z * z, DVec3::Z), &outline, &[]).unwrap(), DVec3::Z * h).unwrap().shape
    };
    let block = prism(0.0, 0.015, &[mm(0.0, 0.0), mm(34.641016, 20.0), mm(34.641016, 33.0), mm(11.547005, 33.0), mm(0.0, 13.0)]);
    let along = (mm(11.547005, 33.0) - mm(0.0, 13.0)).normalize();
    let inner = [mm(0.0, 13.0) - along * 0.01, mm(11.547005, 33.0) + along * 0.01];
    let wide = DVec2::new(along.y, -along.x) * 1e-3;
    let s = cut(&block, &prism(0.01, 0.01, &[inner[0] - wide, inner[0] + wide, inner[1] + wide, inner[1] - wide])).unwrap().shape;
    let floor = faces_where(&s, |c| (c.z - 0.01).abs() < 1e-7);
    assert_eq!(floor.len(), 1);
    for (t, by_hand) in [(0.5e-3, 1438.022), (0.95e-3, 2615.191)] {
        let v = vol(&shell_solid(&s, &floor, t, ShellSide::Inside, ShellMethod::Auto).unwrap().shape) * 1e9;
        assert!((v - by_hand).abs() < 0.01, "{t}: {v} by {}", last_shell_path());
    }
    // (Its walls cover it whole: live refuses.)
    assert!(shell_solid(&s, &floor, 2.5e-3, ShellSide::Inside, ShellMethod::Auto).is_err());
}
