use noshape_sketch::*;
use std::f64::consts::PI;

fn v(x: f64, y: f64) -> DVec2 {
    DVec2::new(x, y)
}

fn rect(sk: &mut Sketch, x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<EntityId> {
    let p = [sk.add_point(v(x0, y0)), sk.add_point(v(x1, y0)), sk.add_point(v(x1, y1)), sk.add_point(v(x0, y1))];
    (0..4).map(|k| sk.add_line_between(p[k], p[(k + 1) % 4]).unwrap()).collect()
}

fn assert_close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol, "{a} != {b}");
}

#[test]
fn single_circle() {
    let mut sk = Sketch::new();
    sk.add_circle(v(1.0, 1.0), 2.0);
    let r = sk.regions();
    assert_eq!(r.len(), 1);
    assert_close(r[0].area(), PI * 4.0, 1e-9);
    assert!(r[0].contains(v(1.0, 1.0)));
    assert!(!r[0].contains(v(3.5, 1.0)));
}

#[test]
fn two_overlapping_circles() {
    let mut sk = Sketch::new();
    sk.add_circle(v(0.0, 0.0), 1.0);
    sk.add_circle(v(1.0, 0.0), 1.0);
    let r = sk.regions();
    assert_eq!(r.len(), 3);
    let total: f64 = r.iter().map(|x| x.area()).sum();
    // union area of two unit circles at distance 1
    let lens = 2.0 * (0.5f64).acos() - 0.5 * (3.0f64).sqrt();
    assert_close(total, 2.0 * PI - lens, 1e-9);
    let mut areas: Vec<f64> = r.iter().map(|x| x.area()).collect();
    areas.sort_by(f64::total_cmp);
    assert_close(areas[0], lens, 1e-9);
    assert_close(areas[1], PI - lens, 1e-9);
    // ids are unique
    let mut ids: Vec<_> = r.iter().map(|x| x.id.clone()).collect();
    ids.dedup();
    assert_eq!(ids.len(), 3);
    for reg in &r {
        assert!(reg.outer.signed_area() > 0.0);
        assert!(reg.contains(reg.interior_point()));
    }
}

#[test]
fn rectangle_with_circle_hole() {
    let mut sk = Sketch::new();
    rect(&mut sk, 0.0, 0.0, 4.0, 3.0);
    sk.add_circle(v(2.0, 1.5), 1.0);
    let r = sk.regions();
    assert_eq!(r.len(), 2);
    let outer = r.iter().find(|x| !x.holes.is_empty()).expect("region with hole");
    assert_eq!(outer.holes.len(), 1);
    assert!(outer.holes[0].signed_area() < 0.0);
    assert_close(outer.area(), 12.0 - PI, 1e-9);
    assert!(!outer.contains(v(2.0, 1.5)));
    assert!(outer.contains(v(0.2, 0.2)));
    let inner = r.iter().find(|x| x.holes.is_empty()).unwrap();
    assert_close(inner.area(), PI, 1e-9);
}

#[test]
fn intersecting_rectangles_and_dangling_line() {
    let mut sk = Sketch::new();
    rect(&mut sk, 0.0, 0.0, 2.0, 2.0);
    rect(&mut sk, 1.0, 1.0, 3.0, 3.0);
    // dangling line sticking into the first rectangle
    sk.add_line(v(-1.0, 0.5), v(0.5, 0.5));
    let r = sk.regions();
    assert_eq!(r.len(), 3);
    let total: f64 = r.iter().map(|x| x.area()).sum();
    assert_close(total, 7.0, 1e-9);
}

#[test]
fn line_splits_circle_and_construction_ignored() {
    let mut sk = Sketch::new();
    sk.add_circle(v(0.0, 0.0), 1.0);
    sk.add_line(v(-2.0, 0.0), v(2.0, 0.0));
    let c = sk.add_line(v(0.0, -2.0), v(0.0, 2.0));
    sk.set_construction(c, true).unwrap();
    let r = sk.regions();
    assert_eq!(r.len(), 2);
    for reg in &r {
        assert_close(reg.area(), PI / 2.0, 1e-9);
    }
}

#[test]
fn tangent_circles_and_arcs_slot() {
    // two circles tangent internally + a slot made of lines and arcs
    let mut sk = Sketch::new();
    sk.add_circle(v(0.0, 0.0), 2.0);
    sk.add_circle(v(1.0, 0.0), 1.0);
    let r = sk.regions();
    assert_eq!(r.len(), 2);
    let mut a: Vec<f64> = r.iter().map(|x| x.area()).collect();
    a.sort_by(f64::total_cmp);
    assert_close(a[0], PI, 1e-9);
    assert_close(a[1], 3.0 * PI, 1e-9);

    let mut sk = Sketch::new();
    let p = [sk.add_point(v(0.0, -1.0)), sk.add_point(v(4.0, -1.0)), sk.add_point(v(4.0, 1.0)), sk.add_point(v(0.0, 1.0))];
    let c0 = sk.add_point(v(0.0, 0.0));
    let c1 = sk.add_point(v(4.0, 0.0));
    sk.add_line_between(p[0], p[1]).unwrap();
    sk.add_arc_between(c1, p[1], p[2]).unwrap();
    sk.add_line_between(p[2], p[3]).unwrap();
    sk.add_arc_between(c0, p[3], p[0]).unwrap();
    let r = sk.regions();
    assert_eq!(r.len(), 1);
    assert_close(r[0].area(), 8.0 + PI, 1e-9);
}

#[test]
fn ellipse_and_spline_regions() {
    let mut sk = Sketch::new();
    sk.add_ellipse(v(0.0, 0.0), v(2.0, 0.0), 1.0);
    sk.add_line(v(-3.0, 0.0), v(3.0, 0.0));
    let r = sk.regions();
    assert_eq!(r.len(), 2);
    for reg in &r {
        assert_close(reg.area(), PI, 1e-8);
    }
    // closed region bounded by a spline and a line
    let mut sk = Sketch::new();
    let s = sk.add_bspline(&[v(0.0, 0.0), v(0.0, 2.0), v(3.0, 2.0), v(3.0, 0.0)], 3).unwrap();
    let (a, b) = sk.endpoints(s).unwrap();
    sk.add_line_between(b, a).unwrap();
    let r = sk.regions();
    assert_eq!(r.len(), 1);
    // area under cubic Bezier: 3/20*(...) computed via formula = 3.6
    assert_close(r[0].area(), 3.6, 1e-9);
}

#[test]
fn nested_holes_and_islands() {
    let mut sk = Sketch::new();
    rect(&mut sk, 0.0, 0.0, 10.0, 10.0);
    rect(&mut sk, 2.0, 2.0, 8.0, 8.0);
    rect(&mut sk, 4.0, 4.0, 6.0, 6.0);
    let r = sk.regions();
    assert_eq!(r.len(), 3);
    let mut a: Vec<f64> = r.iter().map(|x| x.area()).collect();
    a.sort_by(f64::total_cmp);
    assert_close(a[0], 4.0, 1e-9);
    assert_close(a[1], 32.0, 1e-9);
    assert_close(a[2], 64.0, 1e-9);
    let ring = r.iter().find(|x| (x.area() - 32.0).abs() < 1e-6).unwrap();
    assert_eq!(ring.holes.len(), 1);
    assert!(ring.contains(v(3.0, 3.0)));
    assert!(!ring.contains(v(5.0, 5.0)));
    let picked = sk.region_at(v(5.0, 5.0)).unwrap();
    assert_close(picked.area(), 4.0, 1e-9);
}

#[test]
fn region_id_is_stable_across_edits() {
    let mut sk = Sketch::new();
    sk.add_circle(v(0.0, 0.0), 1.0);
    sk.add_circle(v(1.0, 0.0), 1.0);
    let r = sk.regions();
    let lens = r.iter().min_by(|a, b| a.area().total_cmp(&b.area())).unwrap().id.clone();
    // unrelated geometry added far away
    sk.add_line(v(10.0, 10.0), v(11.0, 11.0));
    sk.add_circle(v(20.0, 0.0), 1.0);
    let found = sk.find_region(&lens).unwrap();
    assert_eq!(found.id, lens);
    assert!(found.contains(v(0.5, 0.0)));
}

#[test]
fn region_id_with_its_curves_turned_round() {
    let mut sk = Sketch::new();
    rect(&mut sk, 0.0, 0.0, 10.0, 10.0);
    sk.add_line(v(4.0, 0.0), v(4.0, 10.0));
    let left = sk.region_at(v(1.0, 5.0)).unwrap();
    assert_close(left.area(), 40.0, 1e-9);
    let turned = RegionId { boundary: left.id.boundary.iter().map(|s| SegmentSource { entity: s.entity, forward: !s.forward }).collect(), ordinal: left.id.ordinal };
    assert_ne!(turned, left.id);
    let found = sk.find_region(&turned).unwrap();
    assert_eq!(found.id, left.id);
}

#[test]
fn wires_open_and_closed() {
    let mut sk = Sketch::new();
    let a = sk.add_point(v(0.0, 0.0));
    let b = sk.add_point(v(1.0, 0.0));
    let c = sk.add_point(v(1.0, 1.0));
    let d = sk.add_point(v(2.0, 1.0));
    sk.add_line_between(a, b).unwrap();
    sk.add_line_between(b, c).unwrap();
    sk.add_line_between(c, d).unwrap();
    sk.add_circle(v(5.0, 5.0), 1.0);
    let w = sk.wires();
    assert_eq!(w.len(), 2);
    let open = w.iter().find(|x| !x.closed).unwrap();
    assert_eq!(open.segments.len(), 3);
    for k in 0..2 {
        assert!((open.segments[k].end() - open.segments[k + 1].start()).length() < 1e-12);
    }
}

/// An ellipse split along its major axis, both halves picked: one region bounded by the whole ellipse again (live
/// motor-mount-jack's slot: one wall face); a region beside them stays apart.
#[test]
fn touching_regions_unite_without_their_shared_line() {
    let mut sk = Sketch::new();
    sk.add_ellipse(v(0.0, 0.0), v(2.0, 0.0), 1.0);
    sk.add_line(v(-2.0, 0.0), v(2.0, 0.0));
    rect(&mut sk, 5.0, 0.0, 6.0, 1.0);
    let regions = sk.regions();
    assert_eq!(regions.len(), 3);
    let total: f64 = regions.iter().map(|r| r.area()).sum();
    let united = regions::union_touching(&regions);
    assert_eq!(united.iter().filter(|u| u.is_some()).count(), 2);
    let ellipse = united.iter().flatten().find(|r| r.area() > 2.0).unwrap();
    assert_close(ellipse.area(), 2.0 * PI, 1e-9);
    assert_eq!(ellipse.outer.segments.len(), 1);
    let regions::ProfileSegment::EllipseArc { start_param, end_param, .. } = ellipse.outer.segments[0] else { panic!("{:?}", ellipse.outer) };
    assert_close((end_param - start_param).abs(), 2.0 * PI, 1e-12);
    assert!(ellipse.holes.is_empty());
    assert_close(united.iter().flatten().map(|r| r.area()).sum(), total, 1e-9);
}

/// A spline closed by a line, cut in two by a line across both, both halves picked: the united region's spline and
/// line are whole again, one segment each (c2-hex-bookcase-derived's glyphs over its face's edges: one wall per curve).
#[test]
fn united_pieces_of_one_curve_are_one_segment() {
    let mut sk = Sketch::new();
    let ctrl = [v(0.0, 0.0), v(1.0, 3.0), v(3.0, 4.0), v(5.0, 2.0), v(6.0, 0.0)];
    sk.add_bspline(&ctrl, 3).unwrap();
    sk.add_line(v(6.0, 0.0), v(0.0, 0.0));
    sk.add_line(v(2.5, -1.0), v(3.5, 5.0));
    let regions: Vec<_> = sk.regions().into_iter().filter(|r| r.area() > 0.0).collect();
    assert_eq!(regions.len(), 2);
    let united: Vec<_> = regions::union_touching(&regions).into_iter().flatten().collect();
    assert_eq!(united.len(), 1);
    let outer = &united[0].outer;
    assert_eq!(outer.segments.len(), 2, "{outer:?}");
    let whole = regions::ProfileSegment::Spline { control_points: ctrl.to_vec(), knots: noshape_sketch::nurbs::clamped_uniform_knots(5, 3), degree: 3, weights: None };
    let spline = outer.segments.iter().find(|s| matches!(s, regions::ProfileSegment::Spline { .. })).unwrap();
    let spline = if (spline.start() - v(0.0, 0.0)).length() < 1e-12 { spline.clone() } else { spline.reversed() };
    let regions::ProfileSegment::Spline { control_points, knots, .. } = &spline else { unreachable!() };
    assert_eq!(control_points.len(), 5);
    assert_eq!(knots.len(), 9);
    for i in 0..=20 {
        let s = i as f64 / 20.0;
        assert!((spline.point_at(s) - whole.point_at(s)).length() < 1e-9);
    }
}

/// A disc filling a ring's hole unites with it (a whole loop shared); a lens and the crescents beside it, which share
/// only arcs of their circles, stay apart.
#[test]
fn regions_unite_across_a_whole_loop_not_an_arc() {
    let mut sk = Sketch::new();
    sk.add_circle(v(0.0, 0.0), 1.0);
    sk.add_circle(v(0.0, 0.0), 3.0);
    let regions = sk.regions();
    assert_eq!(regions.len(), 2);
    let united: Vec<_> = regions::union_touching(&regions).into_iter().flatten().collect();
    assert_eq!(united.len(), 1);
    assert!(united[0].holes.is_empty());
    assert_close(united[0].area(), 9.0 * PI, 1e-9);
    let mut sk = Sketch::new();
    sk.add_circle(v(0.0, 0.0), 2.0);
    sk.add_circle(v(2.0, 0.0), 2.0);
    let regions = sk.regions();
    assert_eq!(regions.len(), 3);
    assert!(regions::union_touching(&regions).iter().all(|u| u.is_some()));
}

/// Holes that lie on one arc drawn between them (the region around them runs along the arc and back), all regions
/// picked: the plain square (INFENTO-EXTRUDE-51-SLIT-ARC).
#[test]
fn regions_around_holes_on_one_arc_unite() {
    let polar = |r: f64, deg: f64| DVec2::from_angle(deg.to_radians()) * r;
    let mut teeth = Sketch::new();
    teeth.add_arc(v(0.0, 0.0), polar(20.0, 30.0), polar(20.0, 150.0));
    for (from, to) in [(30.0, 50.0), (80.0, 100.0), (130.0, 150.0)] {
        teeth.add_line(polar(20.0, from), polar(35.0, from));
        teeth.add_line(polar(20.0, to), polar(35.0, to));
        teeth.add_arc(v(0.0, 0.0), polar(35.0, from), polar(35.0, to));
    }
    let cut_off = |radius: f64, above: f64, half: f64| {
        let mut sk = Sketch::new();
        let x = (radius * radius - above * above).sqrt();
        sk.add_arc(v(0.0, 0.0), v(-x, above), v(x, above));
        for x in [-x, x] {
            sk.add_line(v(x, -half), v(x, half));
        }
        sk
    };
    for (mut sk, count) in [(teeth, 4), (cut_off(3.5, 0.1408, 1.0), 3), (cut_off(20.0, 10.0, 20.0), 3)] {
        rect(&mut sk, -50.0, -50.0, 50.0, 50.0);
        let regions = sk.regions();
        assert_eq!(regions.len(), count);
        let united: Vec<_> = regions::union_touching(&regions).into_iter().flatten().collect();
        assert_eq!(united.len(), 1);
        assert!(united[0].holes.is_empty(), "{:?}", united[0].holes);
        assert_eq!(united[0].outer.segments.len(), 4);
        assert_close(united[0].area(), 10000.0, 1e-6);
    }
}

/// A ring and the disc inside it but for a sliver between the circle and a chord unite, the sliver left as a hole
/// (live 1dc32b's Extrude 51, 94 of them between a rim and its web).
#[test]
fn regions_apart_by_slivers_unite() {
    let mut sk = Sketch::new();
    sk.add_circle(v(0.0, 0.0), 10.0);
    sk.add_circle(v(0.0, 0.0), 30.0);
    let half = 0.02f64;
    sk.add_line(DVec2::from_angle(-half) * 10.0, DVec2::from_angle(half) * 10.0);
    let sliver = 100.0 * (half - half.sin() * half.cos());
    let regions: Vec<_> = sk.regions().into_iter().filter(|r| r.area() > 1.0).collect();
    assert_eq!(regions.len(), 2);
    let united: Vec<_> = regions::union_touching(&regions).into_iter().flatten().collect();
    assert_eq!(united.len(), 1);
    assert_eq!(united[0].holes.iter().map(|h| h.segments.len()).collect::<Vec<_>>(), [2]);
    assert_close(united[0].area(), 900.0 * PI - sliver, 1e-9);
}

/// A spline's handle arms (Onshape's spline handles): construction lines from its ends to the handle tips that take
/// line constraints and dimensions, can't be deleted alone, and go with the spline.
#[test]
fn a_splines_handle_arms_are_lines() {
    let mut sk = Sketch::new();
    let s = sk.add_fit_spline_with_handles(&[v(0.0, 0.0), v(30.0, 20.0), v(60.0, 0.0)]).unwrap();
    let [Some(a0), Some(a1)] = sk.handle_arms(s)[..] else { panic!("no arms") };
    assert_eq!((sk.kind(a0), sk.arm_of(a0), sk.arm_of(a1)), (Some(EntityKind::Line), Some((s, 0)), Some((s, 1))));
    assert!(sk.entity(a0).unwrap().construction);
    // (Construction: no region.)
    assert!(sk.regions().is_empty());
    let line = sk.add_line(v(0.0, -20.0), v(40.0, -20.0));
    sk.add_constraint(ConstraintKind::Horizontal { a: a0, b: None }).unwrap();
    sk.add_constraint(ConstraintKind::Length { curve: a0, value: 15.0 }).unwrap();
    sk.add_constraint(ConstraintKind::Angle { a: a1, b: line, value: 30f64.to_radians() }).unwrap();
    sk.solve();
    let (h0, h1) = sk.entity(s).unwrap().spline_handles().unwrap();
    let (e0, e1) = sk.entity(s).unwrap().endpoints().unwrap();
    let tip = sk.point(h0).unwrap() - sk.point(e0).unwrap();
    assert!(tip.y.abs() < 1e-9 && (tip.length() - 15.0).abs() < 1e-9, "{tip}");
    let end = sk.point(h1).unwrap() - sk.point(e1).unwrap();
    let (la, lb) = sk.entity(line).unwrap().endpoints().unwrap();
    let dir = sk.point(lb).unwrap() - sk.point(la).unwrap();
    let a = dir.angle_to(end).abs();
    let angle = a.min(std::f64::consts::PI - a);
    assert!((angle - 30f64.to_radians()).abs() < 1e-9, "{}", angle.to_degrees());
    // Deleted alone: it stays; with its spline: gone.
    sk.remove_entities(&[a0]);
    assert!(sk.entity(a0).is_some());
    let removed = sk.remove_entities(&[s]);
    assert!(removed.contains(&a0) && removed.contains(&a1) && sk.entity(h0).is_none());
}

/// A triangle of a 10 mm line from the origin, Use'd when `used`, and two plain lines, the last ending `gap` beyond
/// the first line's start (live use-rule's test); `copy`: the triangle on a circular pattern's copy of that line.
fn triangle_on_line(gap: f64, used: bool, copy: bool) -> Sketch {
    let mut sk = Sketch::new();
    let (a, b) = (sk.add_point(v(0.0, 0.0)), sk.add_point(v(0.01, 0.0)));
    let mut base = sk.add_entity(Geometry::Line { start: a, end: b }, false, used).unwrap();
    if copy {
        let groups = sk.circular_pattern_groups(&[base], v(0.0, -0.02), 2, 2.0 * PI).unwrap();
        base = *groups[0].iter().find(|e| sk.entity(**e).is_some_and(|x| x.kind() == EntityKind::Line)).unwrap();
    }
    let c = sk.curve(base).unwrap();
    let (s, e) = (c.start_point(), c.end_point());
    let apex = (s + e) * 0.5 + (e - s).perp() * 0.8;
    sk.add_line(e, apex);
    sk.add_line(apex, s - (e - s).normalize() * gap);
    sk
}

/// A plain end joins a Use'd curve's end (or a circular pattern copy's of one) within 20 µm, plain ends only within
/// 0.2 µm (live 11-21 use-rule: 19.71 µm joined, 20.49 not; asm-infento a3f7a1 Sketch 1's teeth, 9.16 µm).
#[test]
fn ends_join_a_used_curves_end_within_20_um() {
    for copy in [false, true] {
        let r = triangle_on_line(19.7e-6, true, copy).regions();
        assert_eq!(r.len(), 1, "copy {copy}");
        assert_close(r[0].area(), 0.5 * 0.01 * 0.008, 1e-12);
        let segs = &r[0].outer.segments;
        for (k, s) in segs.iter().enumerate() {
            assert!((s.end() - segs[(k + 1) % segs.len()].start()).length() < 1e-12, "the loop is open after segment {k}");
        }
        assert!(triangle_on_line(20.5e-6, true, copy).regions().is_empty(), "copy {copy}");
    }
    assert!(triangle_on_line(9.16e-6, false, false).regions().is_empty());
}

/// A 10 mm square of fixed lines, sharing its corner points (a text outline's contour) or each with its own (Use'd),
/// and a plain diagonal from one corner stopping 9.2 µm short of the opposite one.
fn square_and_short_diagonal(shared: bool) -> Sketch {
    let mut sk = Sketch::new();
    let q = [v(0.0, 0.0), v(0.01, 0.0), v(0.01, 0.01), v(0.0, 0.01)];
    let pt = |sk: &mut Sketch, k: usize| sk.add_entity(Geometry::Point { pos: q[k % 4] }, false, true).unwrap();
    let corners: Vec<_> = (0..4).map(|k| pt(&mut sk, k)).collect();
    for k in 0..4 {
        let (a, b) = if shared { (corners[k], corners[(k + 1) % 4]) } else { (pt(&mut sk, k), pt(&mut sk, k + 1)) };
        sk.add_entity(Geometry::Line { start: a, end: b }, false, true).unwrap();
    }
    sk.add_line(q[0], q[2] - DVec2::splat(6.5e-6));
    sk
}

/// A text outline is fixed geometry but not a Use'd curve: its curves share their end points along a contour and
/// reach no farther than plain ends (PEM nuts' marking text lost 3 planar faces when they did).
#[test]
fn fixed_curves_sharing_their_ends_reach_as_plain_ones() {
    assert_eq!(square_and_short_diagonal(true).regions().len(), 1);
    assert_eq!(square_and_short_diagonal(false).regions().len(), 2);
}

/// Live sketch-gap-1121: free ends close a region within 0.2 µm, absolute (the same at ×100 and ×0.01): a rectangle
/// whose last side stops 0.2 µm short of its start bounds one; 0.3 µm short, none. A line's end short of another's
/// middle joins it at 0.01 µm, not 0.02.
#[test]
fn free_ends_close_regions_within_0_2_um() {
    let rect = |scale: f64, gap: f64| {
        let mut sk = Sketch::new();
        let (w, h) = (0.04 * scale, 0.03 * scale);
        sk.add_line(v(0.0, 0.0), v(w, 0.0));
        sk.add_line(v(w, 0.0), v(w, h));
        sk.add_line(v(w, h), v(0.0, h));
        sk.add_line(v(0.0, h), v(0.0, gap));
        sk.regions().len()
    };
    for scale in [1.0, 100.0, 0.01] {
        assert_eq!((rect(scale, 0.2e-6), rect(scale, 0.3e-6)), (1, 0), "×{scale}");
    }
    let tee = |gap: f64| {
        let mut sk = Sketch::new();
        for (a, b) in [(v(0.0, 0.0), v(0.04, 0.0)), (v(0.04, 0.0), v(0.04, 0.03)), (v(0.04, 0.03), v(0.0, 0.03)), (v(0.0, 0.03), v(0.0, 0.0))] {
            sk.add_line(a, b);
        }
        sk.add_line(v(0.02, 0.0), v(0.02, 0.03 - gap));
        sk.regions().len()
    };
    assert_eq!((tee(0.01e-6), tee(0.02e-6)), (2, 1), "a T-end joins the line at 0.01 µm, not 0.02");
}

#[test]
fn crossings_0_2_um_apart_on_a_curve_leave_its_loops_closed() {
    // Two lines cross a 10 mm circle 0.2 µm apart near its top: one vertex there, and every loop closes on it
    // (a04711 Sketch 1: an arc crossed twice by a near-tangent face edge left a 0.24 µm gap, Extrude failed).
    let mut sk = Sketch::new();
    sk.add_circle(v(0.0, 0.0), 0.01);
    sk.add_line(v(0.0, -0.02), v(0.0, 0.02));
    let e = 0.2e-6 / 0.01;
    let p = v(0.01 * (PI / 2.0 - e).cos(), 0.01 * (PI / 2.0 - e).sin());
    let d = v(1.0, 1.0).normalize() * 0.02;
    sk.add_line(p - d, p + d);
    let r = sk.regions();
    assert_eq!(r.len(), 3, "both lines run from the one top vertex");
    for g in &r {
        for lp in std::iter::once(&g.outer).chain(&g.holes) {
            let n = lp.segments.len();
            for i in 0..n {
                let gap = (lp.segments[i].end() - lp.segments[(i + 1) % n].start()).length();
                assert!(gap < 1e-9, "a {} m gap after segment {i} of {:?}", gap, lp.sources[i]);
            }
        }
    }
    assert_close(r.iter().map(|g| g.area()).sum::<f64>(), PI * 1e-4, 1e-12);
}

/// A circle inside another, crossing it twice 0.2 µm apart at the top, both cut by a line: the crescent's left part
/// pinches at the top, so it and the disc's left part unite across their shared arc (a04711 Extrude 1: prisms meeting
/// along tangent faces didn't fuse); the right parts, sharing an arc with no cusp, stay apart.
#[test]
fn regions_sharing_an_arc_at_a_cusp_unite() {
    let mut sk = Sketch::new();
    sk.add_circle(v(0.0, 0.0), 0.01);
    let (r2, x) = (0.008, 1e-7);
    let inner = sk.add_circle(v(0.0, 0.01 - r2 + x * x * (1.0 / r2 - 1.0 / 0.01) / 2.0), r2);
    sk.add_line(v(0.003, -0.02), v(0.003, 0.02));
    let r = sk.regions();
    assert_eq!(r.len(), 5, "the crescent in three: pinch to line, line to line, line to pinch");
    let at = |p| r.iter().find(|g| g.contains(p)).unwrap().clone();
    let left = [at(v(-0.009, 0.0)), at(v(-0.001, 0.002))];
    let united: Vec<_> = regions::union_touching(&left).into_iter().flatten().collect();
    assert_eq!(united.len(), 1);
    assert!(united[0].holes.is_empty());
    assert_eq!(united[0].outer.sources.iter().filter(|s| s.entity == inner).count(), 1, "the shared arc gone, its top piece kept");
    assert_close(united[0].area(), left[0].area() + left[1].area(), 1e-12);
    let right = [at(v(0.009, 0.0)), at(v(0.004, 0.002))];
    assert_eq!(regions::union_touching(&right).into_iter().flatten().count(), 2);
}

/// Live a04711 Sketch 1: where a sketch arc runs over an imprinted face ellipse, the face's edge bounds the region
/// there (arc 20 on the face's ellipse from vertex II for 1.71 mm; Extrude 1 makes that piece the ellipse's face).
#[test]
fn an_imprinted_face_edge_of_another_kind_keeps_the_piece_a_sketch_curve_shares() {
    let mut sk = Sketch::new();
    let circle = sk.add_circle(v(0.0, 0.0), 0.01);
    let face = EntityId(1 << 30);
    let quarter = Curve2::EllipticalArc { center: v(0.0, 0.0), major: v(0.01, 0.0), minor: 0.01, start_param: 0.0, end_param: PI / 2.0 };
    let regions = sk.regions_with(&[(face, quarter)], true);
    assert_eq!(regions.len(), 1);
    let r = &regions[0];
    let on = |id: EntityId| r.id.boundary.iter().filter(|s| s.entity == id).count();
    assert_eq!((on(face), on(circle)), (1, 1), "the first quarter is the face's edge, the rest the circle: {:?}", r.id);
}

/// Live c2-impeller-loft's Sketch Stroemungskanal: a sketch circle over a face's circular edge in four arcs leaves the
/// face's arcs bounding the region, one piece each (Extrude impellerraum's ring: four outer side faces).
#[test]
fn a_sketch_circle_over_a_faces_arcs_of_its_circle_keeps_each_arc() {
    let mut sk = Sketch::new();
    let circle = sk.add_circle(v(0.0, 0.0), 0.01);
    let faces: Vec<(EntityId, Curve2)> = (0..4)
        .map(|k| (EntityId((1 << 30) + k), Curve2::Arc { center: v(0.0, 0.0), radius: 0.01, start_angle: 0.3 + k as f64 * PI / 2.0, end_angle: 0.3 + (k + 1) as f64 * PI / 2.0 }))
        .collect();
    let regions = sk.regions_with(&faces, true);
    assert_eq!(regions.len(), 1);
    let r = &regions[0];
    let on = |id: EntityId| r.id.boundary.iter().filter(|s| s.entity == id).count();
    assert_eq!(faces.iter().map(|(id, _)| on(*id)).collect::<Vec<_>>(), [1, 1, 1, 1], "{:?}", r.id);
    assert_eq!(on(circle), 0, "{:?}", r.id);
    // A studio saved before keeps the circle's.
    let regions = sk.regions_with(&faces, false);
    assert_eq!(regions.len(), 1);
    let r = &regions[0];
    let on = |id: EntityId| r.id.boundary.iter().filter(|s| s.entity == id).count();
    assert_eq!(faces.iter().map(|(id, _)| on(*id)).collect::<Vec<_>>(), [0, 0, 0, 0], "{:?}", r.id);
    assert_eq!(on(circle), 1, "{:?}", r.id);
}

/// c2-sm-jog-panel Sketch 2: a sketch line over a straight face edge keeps the piece they share, so Extrude 1 finds
/// its region by the sketch's lines.
#[test]
fn a_sketch_line_keeps_the_piece_it_shares_with_a_face_line() {
    let mut sk = Sketch::new();
    let sides = rect(&mut sk, 0.0, 0.0, 0.04, 0.03);
    let face = EntityId(1 << 30);
    let regions = sk.regions_with(&[(face, Curve2::Line { a: v(-0.01, 0.0), b: v(0.02, 0.0) })], true);
    assert_eq!(regions.len(), 1);
    let r = &regions[0];
    let on = |id: EntityId| r.id.boundary.iter().filter(|s| s.entity == id).count();
    assert_eq!(on(face), 0, "the bottom is the sketch's line: {:?}", r.id);
    assert!(on(sides[0]) >= 1, "{:?}", r.id);
}

/// Live a04711 Sketch 1: the face's ellipse passes through vertex II and crosses line 4 0.71 µm from it; live's
/// profile has the one vertex there, no 0.71 µm side (Extrude 1: 9 faces, not 10).
#[test]
fn an_imprinted_face_edges_piece_under_a_micron_is_a_vertex() {
    let mut sk = Sketch::new();
    let sides = rect(&mut sk, 0.0, 0.0, 0.04, 0.03);
    let face = EntityId(1 << 30);
    let regions = sk.regions_with(&[(face, Curve2::Line { a: v(-0.01, (0.01 + 0.7e-6) / 700.0), b: v(0.02, -(0.02 - 0.7e-6) / 700.0) })], true);
    assert_eq!(regions.len(), 1);
    let r = &regions[0];
    let on = |id: EntityId| r.id.boundary.iter().filter(|s| s.entity == id).count();
    assert_eq!((on(face), on(sides[0]), r.id.boundary.len()), (0, 1, 4), "the rectangle's four sides: {:?}", r.id);
}
