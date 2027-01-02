//! Slots round chains with arcs in them (SKETCH-SLOT-CAP-FOLDS-IN, the user's document of 2026-12-28).

use noshape_sketch::{ConstraintId, ConstraintKind, Curve2, DVec2, DragHandle, EntityId, EntityKind, Geometry, Sketch, SolveOptions};
use std::f64::consts::PI;

fn v(x: f64, y: f64) -> DVec2 {
    DVec2::new(x, y)
}

const MM: f64 = 0.001;

/// A piece of the centerline, drawn from `a` to `b` (counter-clockwise round `centre` for an arc).
#[derive(Clone, Copy)]
enum Piece {
    Line(DVec2, DVec2),
    Arc { centre: DVec2, a: DVec2, b: DVec2, clockwise: bool },
}

/// Ends this close (m) are drawn as one: live's places come with four decimals of a mm.
const JOINED: f64 = 1e-6;

/// The pieces with their joints Coincident, and Tangent where `tangent`; the first held.
fn draw(pieces: &[Piece], tangent: bool) -> (Sketch, Vec<EntityId>) {
    let mut sk = Sketch::new();
    let ids: Vec<EntityId> = pieces
        .iter()
        .map(|p| match *p {
            Piece::Line(a, b) => sk.add_line(a * MM, b * MM),
            Piece::Arc { centre, a, b, clockwise } => {
                let id = sk.add_arc(centre * MM, a * MM, b * MM);
                sk.set_clockwise(id, clockwise);
                id
            }
        })
        .collect();
    let ends = |sk: &Sketch, id: EntityId| <[EntityId; 2]>::from(sk.endpoints(id).unwrap());
    for i in 0..ids.len() {
        for j in i + 1..ids.len() {
            for a in ends(&sk, ids[i]) {
                for b in ends(&sk, ids[j]) {
                    if (sk.point(a).unwrap() - sk.point(b).unwrap()).length() < JOINED {
                        sk.add_constraint(ConstraintKind::Coincident { a, b }).unwrap();
                        if tangent {
                            sk.add_constraint(ConstraintKind::Tangent { a: ids[i], b: ids[j] }).unwrap();
                        }
                    }
                }
            }
        }
    }
    (sk, ids)
}

/// `p`, read off to a thousandth, on the circle round `centre` through `other`: an arc's end that closes up with the next's.
fn on_round(centre: DVec2, p: DVec2, other: DVec2) -> DVec2 {
    centre + (p - centre).normalize() * centre.distance(other)
}

/// The centerline's length and its two open ends, each with the direction out of the chain there.
fn path(sk: &Sketch, ids: &[EntityId]) -> (f64, Vec<(DVec2, DVec2)>) {
    let mut ends: Vec<(DVec2, DVec2)> = Vec::new();
    let mut length = 0.0;
    for id in ids {
        let c = sk.curve(*id).unwrap();
        let (lo, hi) = c.domain();
        length += c.length();
        ends.push((c.point(lo), -c.tangent(lo).normalize()));
        ends.push((c.point(hi), c.tangent(hi).normalize()));
    }
    let open = ends.iter().filter(|e| ends.iter().filter(|f| (f.0 - e.0).length() < 1e-7).count() == 1).copied().collect();
    (length, open)
}

/// Both caps are the outer half circles on the chain's ends, and the slot is one closed outline of `length * width` and
/// a circle (`corner`: what a corner in the chain adds to that).
fn check(sk: &Sketch, ids: &[EntityId], curves: &[EntityId], width: f64, corner: f64, what: &str) {
    let (length, ends) = path(sk, ids);
    assert_eq!(ends.len(), 2, "{what}: an open chain");
    let h = width / 2.0;
    for (at, out) in ends {
        let cap = curves.iter().find_map(|c| match sk.entity(*c)?.geometry {
            Geometry::Arc { center, .. } if (sk.point(center)? - at).length() < 1e-8 => sk.curve(*c),
            _ => None,
        });
        let cap = cap.unwrap_or_else(|| panic!("{what}: no cap on {at}"));
        let (lo, hi) = cap.domain();
        let tip = cap.point((lo + hi) / 2.0);
        assert!((tip - (at + out * h)).length() < width * 1e-4, "{what}: the cap on {at} has its tip at {tip}, not {} (out {out})", at + out * h);
        for (t, side) in [(lo, -1.0), (hi, 1.0)] {
            let e = cap.point(t);
            assert!((e - (at + out.perp() * h * side)).length() < width * 1e-4, "{what}: a cap end at {e}, not beside {at}");
        }
    }
    let regions = sk.regions();
    assert_eq!(regions.len(), 1, "{what}: one closed outline");
    let (area, want) = (regions[0].area(), length * width + PI * h * h + corner);
    assert!((area - want).abs() < want * 1e-5, "{what}: area {area}, not {want}");
}

/// The path's own points: ends and centres.
fn points(sk: &Sketch, ids: &[EntityId]) -> Vec<DVec2> {
    let of = |id: &EntityId| {
        let (a, b) = sk.endpoints(*id).unwrap();
        [Some(a), Some(b), sk.entity(*id).unwrap().center()]
    };
    ids.iter().flat_map(of).flatten().map(|p| sk.point(p).unwrap()).collect()
}

/// Slot, then its Ø small to large and back, twice: the path stays where it was drawn.
fn slot_and_resize(sk: &mut Sketch, ids: &[EntityId], widths: &[f64], corner: impl Fn(f64) -> f64, what: &str) {
    let drawn = points(sk, ids);
    let (curves, caps) = sk.slot_chains(ids, widths[0] * MM).unwrap_or_else(|e| panic!("{what}: {e}"));
    assert_eq!(caps.len(), 1, "{what}: only the end cap takes the width");
    check(sk, ids, &curves, widths[0] * MM, corner(widths[0] * MM), &format!("{what}, as made"));
    // On the first picked piece with a free end (live2 hm1228-sk-slots, -slotuser2: that piece's end or its start).
    let dimensioned = sk.point(sk.entity(caps[0]).unwrap().center().unwrap()).unwrap();
    let open = path(sk, ids).1;
    let own = |id: &EntityId| path(sk, &[*id]).1.into_iter().map(|e| e.0).find(|e| open.iter().any(|o| o.0.distance(*e) < 1e-7));
    if ids.len() > 1 {
        assert!(dimensioned.distance(ids.iter().find_map(own).unwrap()) < 1e-7, "{what}: the Ø's cap on {}", dimensioned / MM);
    }
    let d = sk.add_constraint(ConstraintKind::Diameter { curve: caps[0], value: widths[0] * MM }).unwrap();
    for w in widths.iter().chain(widths) {
        sk.set_dimension_value(d, w * MM).unwrap();
        assert!(sk.solve().is_solved(), "{what} at {w}");
        check(sk, ids, &curves, w * MM, corner(w * MM), &format!("{what} at {w}"));
        let moved = points(sk, ids).iter().zip(&drawn).map(|(a, b)| a.distance(*b)).fold(0.0, f64::max);
        assert!(moved < 1e-7, "{what} at {w}: the path moved by {} mm", moved / MM);
    }
}

fn at(centre: DVec2, r: f64, deg: f64) -> DVec2 {
    centre + DVec2::from_angle(deg.to_radians()) * r
}

/// The user's path: an upper arc of exactly 180° and a lower one of 207°, tangent at the right.
fn two_arcs(cw_upper: bool, cw_lower: bool) -> [Piece; 2] {
    let o = v(0.0, 0.0);
    let c = v(-2.5, 0.0);
    [
        Piece::Arc { centre: o, a: v(30.0, 0.0), b: v(-30.0, 0.0), clockwise: cw_upper },
        Piece::Arc { centre: c, a: at(c, 32.5, 153.0), b: v(30.0, 0.0), clockwise: cw_lower },
    ]
}

#[test]
fn two_tangent_arcs_get_both_caps_outside() {
    for k in 0..8 {
        let (mut pieces, back) = (two_arcs(k & 1 != 0, k & 2 != 0).to_vec(), k & 4 != 0);
        if back {
            pieces.reverse();
        }
        let (mut sk, ids) = draw(&pieces, true);
        slot_and_resize(&mut sk, &ids, &[0.8, 0.4, 3.0, 4.0, 1.2], |_| 0.0, &format!("two arcs, case {k}"));
    }
}

/// Live2 hm1228-sk-slots (two tangent arcs that both start at their joint, picked either way round): 8 COINCIDENT, 4
/// TANGENT (none between the sides), 5 OFFSET by the first picked arc's cap, which takes the Ø; the sides run as their
/// arc does, the caps are stored clockwise; the sketch is as free as its path is.
#[test]
fn two_tangent_arcs_are_held_as_live() {
    let (c1, c2, joint) = (v(-54.5373, 65.8948), v(-13.4357, 83.3643), v(-34.9714, 74.2109));
    let r = |c: DVec2, p: DVec2| c + (p - c).normalize() * (joint - c).length();
    for pick in [[0, 1], [1, 0]] {
        let arc = |c: DVec2, to: DVec2| Piece::Arc { centre: c, a: joint, b: r(c, to), clockwise: false };
        // (Tangent at the joint: the second centre on the line through the first and the joint.)
        let c2 = joint + (joint - c1).normalize() * (c2 - joint).length();
        let (mut sk, ids) = draw(&[arc(c1, v(-74.8993, 72.008)), arc(c2, v(5.2319, 69.2543))], true);
        let free = sk.solve().dof;
        let before = sk.constraints().count();
        let picked = pick.map(|i| ids[i]);
        let (curves, caps) = sk.slot_chains(&picked, 20.0 * MM).unwrap();
        let added: Vec<ConstraintKind> = sk.constraints().skip(before).map(|c| c.kind.clone()).collect();
        let n = |f: fn(&ConstraintKind) -> bool| added.iter().filter(|k| f(k)).count();
        let counts = [n(|k| matches!(k, ConstraintKind::Coincident { .. })), n(|k| matches!(k, ConstraintKind::Tangent { .. })), n(|k| matches!(k, ConstraintKind::Offset { .. }))];
        assert_eq!((counts, added.len()), ([8, 4, 5], 17), "picked {pick:?}");
        let end = sk.endpoints(picked[0]).unwrap().1;
        assert!(added.iter().all(|k| !matches!(k, ConstraintKind::Offset { reference, master_ref, .. } if *reference != caps[0] || *master_ref != end)), "picked {pick:?}: all by the first arc's cap");
        let centre = |id: EntityId| sk.point(sk.entity(id).unwrap().center().unwrap()).unwrap();
        assert!((centre(caps[0]) - sk.point(end).unwrap()).length() < 1e-9, "picked {pick:?}: the Ø's cap on the first arc's end");
        // Cap, left, right of each arc in the order picked.
        let clockwise: Vec<bool> = curves.iter().map(|c| sk.entity(*c).unwrap().clockwise).collect();
        assert_eq!(clockwise, [true, false, false, true, false, false], "picked {pick:?}");
        let radius = |id: EntityId| (centre(id) - sk.point(sk.endpoints(id).unwrap().0).unwrap()).length() / MM;
        let own = (centre(picked[0]) - sk.point(end).unwrap()).length() / MM;
        assert!((radius(curves[1]) - (own - 10.0)).abs() < 1e-6 && (radius(curves[2]) - (own + 10.0)).abs() < 1e-6, "left, then right");
        let width = sk.add_constraint(ConstraintKind::Diameter { curve: caps[0], value: 20.0 * MM }).unwrap();
        let report = sk.solve();
        assert!(report.is_solved() && !report.redundant.contains(&width), "picked {pick:?}: {:?}", report.redundant);
        assert_eq!(report.dof, free, "picked {pick:?}: the slot adds no freedom");
    }
}

/// Two tangent arcs whose open ends are nearer than the width: the outline is cut where it would cross itself, so the inner
/// sides and the cap inside are gone, and the Ø is on the cap that is left (live2 hm1228-sk-slotbreak2 t2 s77, s185: the
/// ends 14.7 mm apart, the arc picked last has the cap; hm1228-sk-slotfree s167: 9.2 mm). It stays so at any width.
#[test]
fn a_slot_whose_ends_overlap_is_only_its_outside() {
    let far = |a: DVec2, b: DVec2| (a / MM).distance(b);
    // The path's arcs from their joint, the first counter-clockwise; where the outer side meets the cap; the cap's other end.
    let cases = [
        ((v(-39.9279, -4.8189), v(-69.9427, -4.8189)), (v(-42.3507, -4.8189), v(-71.3196, 9.7755)), v(-9.9131, -4.8189), v(-71.4934, 19.774), v(-80.2502, 14.2747)),
        ((v(75.2441, -4.8189), v(45.2441, -4.8189)), (v(72.7441, -4.8189), v(43.721, 9.8067)), v(105.2441, -4.8189), v(43.7231, 19.8067), v(34.7908, 14.3069)),
        ((v(48.1889, 24.0945), v(33.3192, 24.0945)), (v(45.1162, 24.0945), v(29.1887, 32.3554)), v(63.0586, 24.0945), v(31.1071, 42.1697), v(20.3117, 36.9596)),
    ];
    for (upper, lower, joint, cut, tip) in cases {
        for pick in [[0, 1], [1, 0]] {
            let what = format!("round {joint}, picked {pick:?}");
            let arcs = [Piece::Arc { centre: upper.0, a: joint, b: upper.1, clockwise: false }, Piece::Arc { centre: lower.0, a: lower.1, b: joint, clockwise: false }];
            let (mut sk, ids) = draw(&arcs, true);
            assert!(sk.solve().is_solved(), "{what}");
            let before = sk.constraints().count();
            let (curves, caps) = sk.slot_chains(&pick.map(|i| ids[i]), 20.0 * MM).unwrap();
            assert_eq!((curves.len(), caps.len()), (3, 1), "{what}: the outer sides and one cap");
            let added: Vec<ConstraintKind> = sk.constraints().skip(before).map(|c| c.kind.clone()).collect();
            let n = |f: fn(&ConstraintKind) -> bool| added.iter().filter(|k| f(k)).count();
            let counts = [n(|k| matches!(k, ConstraintKind::Coincident { .. })), n(|k| matches!(k, ConstraintKind::Tangent { .. })), n(|k| matches!(k, ConstraintKind::Offset { .. }))];
            assert_eq!((counts, added.len()), ([4, 1, 2], 7), "{what}");
            let ends = |sk: &Sketch, id: EntityId| {
                let (a, b) = sk.endpoints(id).unwrap();
                [sk.point(a).unwrap(), sk.point(b).unwrap()]
            };
            let cap = ends(&sk, caps[0]);
            for want in [cut, tip] {
                assert!(cap.iter().any(|p| far(*p, want) < 2e-3), "{what}: the cap ends at {:?}, live's at {want}", cap.map(|p| p / MM));
            }
            let width = sk.add_constraint(ConstraintKind::Diameter { curve: caps[0], value: 20.0 * MM }).unwrap();
            for w in [20.0, 1.2, 4.0, 20.0] {
                sk.set_dimension_value(width, w * MM).unwrap();
                sk.scale_for_edit(width);
                assert!(sk.solve_with(&sk.dimension_edit_options(width)).is_solved(), "{what} at {w}");
                let end = ends(&sk, ids[1]).into_iter().max_by(|a, b| a.y.total_cmp(&b.y)).unwrap();
                let radius = |id: EntityId| (ends(&sk, id)[0] - centre_of(&sk, id)).length() / MM;
                assert!(far(centre_of(&sk, caps[0]), end / MM) < 1e-6 && (radius(caps[0]) - w / 2.0).abs() < 1e-6, "{what} at {w}: the cap round the path's end");
                let mut sides: Vec<f64> = curves.iter().filter(|c| **c != caps[0]).map(|c| radius(*c)).collect();
                sides.sort_by(f64::total_cmp);
                let own = [radius(ids[0]), radius(ids[1])];
                assert!((sides[0] - own[0].min(own[1]) - w / 2.0).abs() < 1e-6 && (sides[1] - own[0].max(own[1]) - w / 2.0).abs() < 1e-6, "{what} at {w}: both sides outside of the path");
                assert_eq!(sk.regions().len(), 1, "{what} at {w}: one closed outline");
            }
        }
    }
}

/// The same slots in a sketch with another size, 20 to 1.2 mm wide: the cap no longer reaches the other side, so the free
/// path moves, as little as it can with its capped end where it is (live2 hm1228-sk-slotbreak2 t2 s92, -slotfree s182; within
/// 1.1 mm of live's, which goes a little further).
#[test]
fn a_free_path_moves_from_its_capped_end_for_an_overlapping_slots_width() {
    let far = |a: DVec2, b: DVec2| (a / MM).distance(b);
    // The two arcs; live's centres, joint and the first one's open end after the narrowing.
    let cases = [
        ((v(-39.928, -4.819), v(-69.943, -4.819)), (v(-42.351, -4.819), v(-71.32, 9.775)), v(-9.913, -4.819), [v(-41.679, -4.163), v(-42.304, -4.151), v(-10.126, -4.751), v(-73.238, -4.163)]),
        ((v(48.189, 24.095), v(33.319, 24.095)), (v(45.116, 24.095), v(29.189, 32.355)), v(63.059, 24.095), [v(45.824, 25.02), v(45.208, 25.045), v(62.802, 24.315), v(28.832, 25.02)]),
    ];
    for (upper, lower, joint, live) in cases {
        let arcs = [Piece::Arc { centre: upper.0, a: joint, b: upper.1, clockwise: false }, Piece::Arc { centre: lower.0, a: on_round(lower.0, lower.1, joint), b: joint, clockwise: false }];
        let (mut sk, ids) = draw(&arcs, true);
        let line = sk.add_line(v(-34.87, 88.254) * MM, v(5.13, 88.254) * MM);
        sk.add_constraint(ConstraintKind::Length { curve: line, value: 40.0 * MM }).unwrap();
        assert!(sk.solve().is_solved());
        let (curves, caps) = sk.slot_chains(&ids, 20.0 * MM).unwrap();
        assert_eq!((curves.len(), caps.len()), (3, 1), "round {joint}: the outer sides and one cap");
        let width = sk.add_constraint(ConstraintKind::Diameter { curve: caps[0], value: 20.0 * MM }).unwrap();
        assert!(sk.solve().is_solved());
        sk.set_dimension_value(width, 1.2 * MM).unwrap();
        sk.scale_for_edit(width);
        assert!(sk.solve_with(&sk.dimension_edit_options(width)).is_solved());
        let end = |id: EntityId, first: bool| {
            let (a, b) = sk.endpoints(id).unwrap();
            sk.point(if first { a } else { b }).unwrap()
        };
        let ours = [centre_of(&sk, ids[0]), centre_of(&sk, ids[1]), end(ids[0], true), end(ids[0], false)];
        let off: Vec<f64> = ours.iter().zip(live).map(|(p, q)| far(*p, q)).collect();
        assert!(far(end(ids[1], true), lower.1) < 2e-3 && off.iter().all(|d| *d < 1.1), "round {joint}: {off:?}");
    }
}

/// The same slot round two arcs of set radius, typed too narrow for its cap to reach the other side: nothing moves and the
/// sketch isn't solved, and a width that reaches again is taken (live2 hm1228-sk-slotpick s267: 20 to 1.2 wide).
#[test]
fn a_sized_path_never_moves_for_an_overlapping_slots_width() {
    let joint = v(105.2441, -4.8189);
    let outer = (Piece::Arc { centre: v(72.7441, -4.8189), a: v(43.721, 9.8067), b: joint, clockwise: true }, 32.5);
    let inner = (Piece::Arc { centre: v(75.2441, -4.8189), a: joint, b: v(45.2441, -4.8189), clockwise: false }, 30.0);
    let mut wrong = Vec::new();
    for (drawn, picked_back) in [([inner, outer], false), ([inner, outer], true), ([outer, inner], false), ([outer, inner], true)] {
        let (mut sk, ids) = draw(&drawn.map(|(piece, _)| piece), true);
        for (id, (_, r)) in ids.iter().zip(drawn) {
            sk.add_constraint(ConstraintKind::Radius { curve: *id, value: r * MM }).unwrap();
        }
        assert!(sk.solve().is_solved());
        let picked: Vec<EntityId> = if picked_back { ids.iter().rev().copied().collect() } else { ids.clone() };
        let (_, caps) = sk.slot_chains(&picked, 20.0 * MM).unwrap();
        let width = sk.add_constraint(ConstraintKind::Diameter { curve: caps[0], value: 20.0 * MM }).unwrap();
        assert!(sk.solve().is_solved());
        let before = points(&sk, &ids);
        for (w, solved) in [(1.2, false), (18.0, true), (20.0, true)] {
            let solved_before = sk.clone();
            sk.set_dimension_value(width, w * MM).unwrap();
            sk.scale_for_edit(width);
            let edited = sk.solve_with(&sk.dimension_edit_options(width)).is_solved();
            // As the editor does: the last solved shape with the new value, which the regeneration solves again.
            if !edited {
                sk = solved_before;
                sk.set_dimension_value(width, w * MM).unwrap();
            }
            let again = sk.solve_with(&SolveOptions { constructive: true, analyze: false, ..Default::default() }).is_solved();
            let moved = points(&sk, &ids).iter().zip(&before).map(|(a, b)| a.distance(*b)).fold(0.0, f64::max);
            if (edited, again) != (solved, solved) || moved > 1e-7 {
                wrong.push(format!("first {}, picked back {picked_back}, {w} wide: solved {edited}, again {again}, moved {} mm", drawn[0].1, moved / MM));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A line of 40 mm beside, so that the slot's Ø isn't the sketch's first dimension, and a path of level and upright lines
/// from the Origin.
fn upright_path(corners: &[DVec2]) -> (Sketch, Vec<EntityId>) {
    let (sk, ids, _) = held_path(corners, false);
    (sk, ids)
}

/// The path with its start fixed, or on the sketch's Origin as the app holds it, and the point that holds it.
fn held_path(corners: &[DVec2], on_origin: bool) -> (Sketch, Vec<EntityId>, EntityId) {
    let lines: Vec<Piece> = corners.windows(2).map(|w| Piece::Line(w[0], w[1])).collect();
    let (mut sk, ids) = draw(&lines, false);
    let beside = sk.add_line(v(-34.8697, 88.2545) * MM, v(5.1303, 88.2545) * MM);
    sk.add_constraint(ConstraintKind::Horizontal { a: beside, b: None }).unwrap();
    sk.add_constraint(ConstraintKind::Length { curve: beside, value: 40.0 * MM }).unwrap();
    for (i, id) in ids.iter().enumerate() {
        sk.add_constraint(if i % 2 == 0 { ConstraintKind::Horizontal { a: *id, b: None } } else { ConstraintKind::Vertical { a: *id, b: None } }).unwrap();
    }
    let start = sk.endpoints(ids[0]).unwrap().0;
    if !on_origin {
        sk.add_constraint(ConstraintKind::Fix { entity: start }).unwrap();
        return (sk, ids, start);
    }
    let origin = sk.use_external_point(DVec2::ZERO);
    sk.add_constraint(ConstraintKind::Coincident { a: origin, b: start }).unwrap();
    (sk, ids, origin)
}

/// The slot's curves end where live's do (x and y of both ends of each, mm). Two caps that only just touch at `touching`
/// cross up to 0.25 mm beside it when their centres are 0.01 mm nearer.
fn ends_as_live(sk: &Sketch, curves: &[EntityId], live: &[[f64; 4]], touching: Option<DVec2>, what: &str) {
    assert_eq!(curves.len(), live.len(), "{what}: how many curves");
    let mut ours: Vec<[DVec2; 2]> = curves.iter().map(|c| <[EntityId; 2]>::from(sk.endpoints(*c).unwrap()).map(|p| sk.point(p).unwrap() / MM)).collect();
    for l in live {
        let (a, b) = (v(l[0], l[1]), v(l[2], l[3]));
        let off = |p: DVec2, l: DVec2| {
            let beside = touching.is_some_and(|t| l.distance(t) < 0.01) && (p.x - l.x).abs() < 0.25;
            if beside { (p.y - l.y).abs() } else { p.distance(l) }
        };
        let near = |c: &[DVec2; 2]| (off(c[0], a) + off(c[1], b)).min(off(c[0], b) + off(c[1], a));
        let best = (0..ours.len()).min_by(|i, j| near(&ours[*i]).total_cmp(&near(&ours[*j]))).unwrap();
        assert!(near(&ours[best]) < 0.01, "{what}: none of ours runs from {a} to {b}: {ours:?}");
        ours.swap_remove(best);
    }
}

const HOOK: [DVec2; 5] = [DVec2::ZERO, DVec2::new(60.0296, 0.0), DVec2::new(60.0296, 30.1525), DVec2::new(30.0148, 30.1525), DVec2::new(30.0148, 8.1233)];
const LOOP: [DVec2; 5] = [DVec2::ZERO, DVec2::new(60.0296, 0.0), DVec2::new(60.0296, 40.0656), DVec2::new(0.0, 40.0656), DVec2::new(0.0, 12.2538)];

/// A path of lines whose end comes back into its own slot: the outline is the edge of all of it, and the ring inside stays,
/// since a side (the hook's first) or a cap (the loop's last) is cut in two between the two; the halves lie on each other
/// (live2 hm1230-sk-slothooksized, hm1230-sk-slotloopsized). A width typed later keeps these curves.
#[test]
fn a_slot_of_lines_that_comes_back_into_itself_is_cut_as_live() {
    let hook: [&[[f64; 4]]; 1] = [&[
        [0.0, -10.0, 0.0, 10.0],
        [0.0, 10.0, 20.0148, 10.0],
        [0.0, -10.0, 60.0296, -10.0],
        [70.0296, 0.0, 60.0296, -10.0],
        [70.0296, 0.0, 70.0296, 30.1525],
        [60.0296, 40.1525, 30.0148, 40.1525],
        [20.0148, 30.1525, 30.0148, 40.1525],
        [20.0148, 30.1525, 20.0148, 10.0],
        [50.0296, 10.0, 50.0296, 20.1525],
        [40.0148, 10.0, 50.0296, 10.0],
        [40.0148, 20.1525, 40.0148, 10.0],
        [60.0296, 40.1525, 70.0296, 30.1525],
        [50.0296, 20.1525, 40.0148, 20.1525],
    ]];
    let gap: [&[[f64; 4]]; 2] = [&[
        [0.0, -10.0, -7.9033, 6.1269],
        [0.0, -10.0, 60.0296, -10.0],
        [70.0296, 0.0, 70.0296, 40.0656],
        [60.0296, 50.0656, 70.0296, 40.0656],
        [60.0296, 50.0656, 0.0, 50.0656],
        [10.0, 12.2538, 9.7427, 10.0],
        [-10.0, 40.0656, -10.0, 12.2538],
        [10.0, 30.0656, 10.0, 12.2538],
        [70.0296, 0.0, 60.0296, -10.0],
        [-7.9033, 6.1269, -10.0, 12.2538],
        [50.0296, 30.0656, 10.0, 30.0656],
        [50.0296, 10.0, 50.0296, 30.0656],
        [9.7427, 10.0, 50.0296, 10.0],
        [-10.0, 40.0656, 0.0, 50.0656],
    ], &[
        [0.0, -3.0, -0.0033, 3.0],
        [0.0, -3.0, 60.0296, -3.0],
        [63.0296, 0.0, 63.0296, 40.0656],
        [60.0296, 43.0656, 63.0296, 40.0656],
        [60.0296, 43.0656, 0.0, 43.0656],
        [3.0, 6.0, 0.0, 3.0],
        [-3.0, 40.0656, -3.0, 6.0],
        [3.0, 37.0656, 3.0, 6.0],
        [63.0296, 0.0, 60.0296, -3.0],
        [-0.0033, 3.0, -3.0, 6.0],
        [57.0296, 37.0656, 3.0, 37.0656],
        [57.0296, 3.0, 57.0296, 37.0656],
        [0.0, 3.0, 57.0296, 3.0],
        [-3.0, 40.0656, 0.0, 43.0656],
    ]];
    // The Ø: the hook's start cap; the loop's first corner, both its caps being cut.
    struct Case<'a> {
        what: &'a str,
        corners: [DVec2; 5],
        live: &'a [&'a [[f64; 4]]],
        main: DVec2,
        counts: [usize; 3],
    }
    let cases = [
        Case { what: "hook", corners: HOOK, live: &hook, main: v(0.0, 0.0), counts: [18, 8, 12] },
        Case { what: "loop", corners: LOOP, live: &gap, main: v(60.0296, 0.0), counts: [21, 9, 13] },
    ];
    for Case { what, corners, live, main, counts } in cases {
        let (mut sk, ids) = upright_path(&corners);
        if what == "loop" {
            // Drawn plumb with the Origin, which the third line's end is then tied to.
            sk.add_constraint(ConstraintKind::Vertical { a: sk.endpoints(ids[0]).unwrap().0, b: Some(sk.endpoints(ids[2]).unwrap().1) }).unwrap();
        }
        assert!(sk.solve().is_solved(), "{what}");
        let before = sk.constraints().count();
        let (curves, caps) = sk.slot_chains(&ids, 20.0 * MM).unwrap();
        ends_as_live(&sk, &curves, live[0], None, what);
        assert!((centre_of(&sk, caps[0]) / MM).distance(main) < 1e-3, "{what}: the Ø round {}", centre_of(&sk, caps[0]) / MM);
        let added: Vec<ConstraintKind> = sk.constraints().skip(before).map(|c| c.kind.clone()).collect();
        let n = |f: fn(&ConstraintKind) -> bool| added.iter().filter(|k| f(k)).count();
        assert_eq!([n(|k| matches!(k, ConstraintKind::Coincident { .. })), n(|k| matches!(k, ConstraintKind::Tangent { .. })), n(|k| matches!(k, ConstraintKind::Offset { .. }))], counts, "{what}");
        let width = sk.add_constraint(ConstraintKind::Diameter { curve: caps[0], value: 20.0 * MM }).unwrap();
        assert!(sk.solve().is_solved(), "{what}: with its Ø");
        ends_as_live(&sk, &curves, live[0], None, what);
        sk.set_dimension_value(width, 6.0 * MM).unwrap();
        sk.scale_for_edit(width);
        assert!(sk.solve_with(&sk.dimension_edit_options(width)).is_solved(), "{what} at 6");
        // (At 6 live moves the hook's last line too, ours keeps it: SKETCH-SLOT-HOOK-NARROWED-MOVES-LINE.)
        if let Some(narrow) = live.get(1) {
            ends_as_live(&sk, &curves, narrow, Some(v(0.0, 3.0)), &format!("{what} at 6"));
        }
    }
}

/// The loop's two caps cross at 20 mm and can't at 6: its end comes to where they just touch, exactly one width from its start,
/// and nothing else of the path moves; at 20 again it goes out to 20 (live2 hm1230-sk-slotloopsized s90, s104, both takes).
#[test]
fn caps_that_can_no_longer_cross_just_touch() {
    for on_origin in [false, true] {
        let (mut sk, ids, start) = held_path(&LOOP, on_origin);
        sk.add_constraint(ConstraintKind::Vertical { a: start, b: Some(sk.endpoints(ids[2]).unwrap().1) }).unwrap();
        assert!(sk.solve().is_solved());
        let (curves, caps) = sk.slot_chains(&ids, 20.0 * MM).unwrap();
        let width = sk.add_constraint(ConstraintKind::Diameter { curve: caps[0], value: 20.0 * MM }).unwrap();
        assert!(sk.solve().is_solved());
        for wide in [6.0, 20.0] {
            sk.set_dimension_value(width, wide * MM).unwrap();
            sk.scale_for_edit(width);
            assert!(sk.solve_with(&sk.dimension_edit_options(width)).is_solved(), "on the Origin {on_origin}, at {wide}");
            let corners = LOOP[..4].iter().copied().chain([v(0.0, wide)]).collect::<Vec<_>>();
            for (id, to) in ids.iter().zip(corners.windows(2)) {
                let (a, b) = sk.endpoints(*id).unwrap();
                for (p, to) in [(a, to[0]), (b, to[1])] {
                    let at = sk.point(p).unwrap() / MM;
                    assert!(at.distance(to) < 1e-4, "on the Origin {on_origin}, at {wide}: a corner of the path at {at}, live's at {to}");
                }
            }
            let touch = v(0.0, wide / 2.0);
            let meet = curves.iter().flat_map(|c| <[EntityId; 2]>::from(sk.endpoints(*c).unwrap())).filter(|p| (sk.point(*p).unwrap() / MM).distance(touch) < 1e-3).count();
            assert_eq!(meet, 4, "on the Origin {on_origin}, at {wide}: curve ends where the caps touch");
        }
    }
}

/// The Slot tool's selection in either order is one slot.
#[test]
fn a_chain_picked_out_of_order_is_one_slot() {
    let c = v(20.0, 20.0);
    let pieces = [Piece::Line(v(-40.0, 0.0), v(20.0, 0.0)), Piece::Arc { centre: c, a: v(20.0, 0.0), b: v(40.0, 20.0), clockwise: false }, Piece::Line(v(40.0, 60.0), v(40.0, 20.0))];
    for order in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
        let (mut sk, ids) = draw(&pieces, true);
        let picked: Vec<EntityId> = order.iter().map(|i| ids[*i]).collect();
        slot_and_resize(&mut sk, &picked, &[6.0, 1.0, 16.0], |_| 0.0, &format!("picked {order:?}"));
    }
}

#[test]
fn one_arc_under_at_and_over_half_a_turn() {
    for sweep in [40.0, 90.0, 179.999, 180.0, 180.001, 207.0, 300.0] {
        for clockwise in [false, true] {
            for from in [0.0, 153.0] {
                let o = v(3.0, -2.0);
                let (mut sk, ids) = draw(&[Piece::Arc { centre: o, a: at(o, 30.0, from), b: at(o, 30.0, from + sweep), clockwise }], false);
                slot_and_resize(&mut sk, &ids, &[0.8, 3.0, 12.0], |_| 0.0, &format!("{sweep}° from {from}, clockwise {clockwise}"));
            }
        }
    }
}

/// A line and an arc, tangent, each drawn either way and picked first or last, the arc turning left or right.
#[test]
fn a_line_and_an_arc_get_both_caps_outside() {
    for k in 0..16 {
        let (turn, back, first, clockwise) = (k & 1 != 0, k & 2 != 0, k & 4 != 0, k & 8 != 0);
        let (p, q) = (v(-40.0, 0.0), v(0.0, 0.0));
        let line = if back { Piece::Line(q, p) } else { Piece::Line(p, q) };
        let arc = if turn {
            Piece::Arc { centre: v(0.0, 20.0), a: q, b: v(20.0, 20.0), clockwise }
        } else {
            Piece::Arc { centre: v(0.0, -20.0), a: v(20.0, -20.0), b: q, clockwise }
        };
        let (mut sk, ids) = draw(&if first { [arc, line] } else { [line, arc] }, true);
        slot_and_resize(&mut sk, &ids, &[6.0, 0.5, 16.0], |_| 0.0, &format!("line and arc, case {k}"));
    }
}

/// A line meeting an arc at a corner: the outer side rounded round the vertex, the inner one trimmed where it crosses.
#[test]
fn a_corner_with_an_arc_is_rounded_outside_and_trimmed_inside() {
    let c = v(20.0, 0.0);
    for (line, arc) in [
        (Piece::Line(v(-40.0, 0.0), v(0.0, 0.0)), Piece::Arc { centre: c, a: v(20.0, 20.0), b: v(0.0, 0.0), clockwise: true }),
        (Piece::Line(v(0.0, 0.0), v(-40.0, 0.0)), Piece::Arc { centre: c, a: v(0.0, 0.0), b: v(20.0, -20.0), clockwise: false }),
    ] {
        let (mut sk, ids) = draw(&[line, arc], false);
        for id in &ids {
            sk.add_constraint(ConstraintKind::Fix { entity: *id }).unwrap();
        }
        // The quarter disc round the vertex more, the part both bands cover on the inner side less.
        let corner = |w: f64| {
            let (h, r, n) = (w / 2.0, 20.0 * MM, 2000);
            let covered_twice: f64 = (0..n).map(|i| h * (i as f64 + 0.5) / n as f64).map(|y| (((r + h).powi(2) - y * y).sqrt() - r) * h / n as f64).sum();
            PI * h * h / 4.0 - covered_twice
        };
        slot_and_resize(&mut sk, &ids, &[6.0, 1.0, 10.0], corner, "a corner");
    }
}

/// Two arcs that meet at a bend (live2 hm1228: 9.83° and 35°), the second turning on or back: round the vertex outside,
/// trimmed inside. (By a hair too, two arcs drawn by hand: live leaves only pieces of the outline there, hm1228-sk-slotends4.)
#[test]
fn a_bend_between_two_arcs_is_rounded_outside_and_trimmed_inside() {
    for (bend, turn, clockwise) in [(9.83, 1.0, false), (9.83, -1.0, true), (-9.83, 1.0, true), (35.0, 1.0, true), (35.0, -1.0, false), (-35.0, -1.0, true),
        (0.106, 1.0, false), (-0.106, 1.0, true), (0.395, -1.0, true), (-0.395, -1.0, false)] {
        let (joint, sweep) = (v(30.0, 0.0), 100.0_f64);
        let on = DVec2::from_angle((-90.0_f64 + bend).to_radians());
        let c = joint + on.perp() * 20.0 * turn;
        let end = c + DVec2::from_angle((sweep * turn).to_radians()).rotate(joint - c);
        let (a, b) = if turn > 0.0 { (joint, end) } else { (end, joint) };
        let pieces = [Piece::Arc { centre: DVec2::ZERO, a: joint, b: at(DVec2::ZERO, 30.0, sweep), clockwise }, Piece::Arc { centre: c, a, b, clockwise: !clockwise }];
        let (mut sk, ids) = draw(&pieces, false);
        for id in &ids {
            sk.add_constraint(ConstraintKind::Fix { entity: *id }).unwrap();
        }
        // The outer wedge round the vertex more, the part both bands cover on the inner side less.
        let covers = |centre: DVec2, from: DVec2, p: DVec2, h: f64| {
            let (r, d) = ((from - centre).length(), p - centre);
            let turned = (from - centre).angle_to(d).rem_euclid(2.0 * PI);
            (d.length() - r).abs() < h && turned < sweep.to_radians()
        };
        let corner = |w: f64| {
            let (h, n) = (w / 2.0 / MM, 600);
            // (The part covered twice is as flat as the bend is small.)
            let size = v(2.6 * h, 2.6 * h * f64::abs(2.0 * bend).to_radians().min(1.0));
            let both = (0..n * n).filter(|i| {
                let p = joint + (v((i % n) as f64 + 0.5, (i / n) as f64 + 0.5) / n as f64 - DVec2::splat(0.5)) * size;
                covers(DVec2::ZERO, joint, p, h) && covers(c, a, p, h)
            });
            (h * h * f64::abs(bend).to_radians() / 2.0 - both.count() as f64 / (n * n) as f64 * size.x * size.y) * MM * MM
        };
        slot_and_resize(&mut sk, &ids, &[6.0, 1.0, 10.0], corner, &format!("a bend of {bend}°, turning {turn}"));
    }
}

/// qa's S of two arcs, drawn either way, its joint tangent or only joined: slotted at 20 mm and made narrow, the path
/// stays put.
#[test]
fn an_s_of_two_arcs_stays_where_it_is() {
    for k in 0..8 {
        let first = Piece::Arc { centre: DVec2::ZERO, a: v(15.0, 0.0), b: v(0.0, 15.0), clockwise: k & 1 != 0 };
        let second = Piece::Arc { centre: v(30.0, 0.0), a: v(15.0, 0.0), b: v(30.0, -15.0), clockwise: k & 2 != 0 };
        let (mut sk, ids) = draw(&[first, second], k & 4 != 0);
        slot_and_resize(&mut sk, &ids, &[20.0, 1.2, 0.3, 4.0, 0.8], |_| 0.0, &format!("an S, case {k}"));
    }
}

/// Live2 hm1228-sk-slotends5: an S of two half circles that both end at the joint, with no TANGENT: whole, its sides
/// joined crosswise there by two COINCIDENT and nothing else.
#[test]
fn an_s_whose_arcs_both_end_at_the_joint_is_whole() {
    let (joint, r) = (v(-49.8411, 42.2686), 19.964);
    let half = |centre: DVec2, start: DVec2| Piece::Arc { centre, a: start, b: joint, clockwise: false };
    let pieces = [half(joint - v(r, 0.0), joint - v(2.0 * r, 0.0)), half(joint + v(r, 0.0), joint + v(2.0 * r, 0.0))];
    let (mut sk, ids) = draw(&pieces, false);
    slot_and_resize(&mut sk, &ids, &[20.0, 6.0, 0.8], |_| 0.0, "both arcs end at the joint");
    let (mut sk, ids) = draw(&pieces, false);
    let (curves, _) = sk.slot_chains(&ids, 20.0 * MM).unwrap();
    assert_eq!(curves.len(), 6);
    let at_joint = |p: &EntityId| sk.kind(*p) == Some(EntityKind::Point) && sk.point(*p).is_some_and(|p| (p.distance(joint * MM) - 10.0 * MM).abs() < 1e-8 && (p.y - joint.y * MM).abs() < 1e-8);
    let held: Vec<_> = sk.constraints().filter(|c| c.kind.entities().iter().any(at_joint)).map(|c| matches!(c.kind, ConstraintKind::Coincident { .. })).collect();
    assert_eq!(held, [true, true]);
}

/// A closed path makes no caps: two loops round it.
#[test]
fn a_closed_path_with_arcs_has_no_caps() {
    let pieces = [
        Piece::Line(v(-20.0, -10.0), v(20.0, -10.0)),
        Piece::Arc { centre: v(20.0, 0.0), a: v(20.0, -10.0), b: v(20.0, 10.0), clockwise: true },
        Piece::Line(v(-20.0, 10.0), v(20.0, 10.0)),
        Piece::Arc { centre: v(-20.0, 0.0), a: v(-20.0, 10.0), b: v(-20.0, -10.0), clockwise: false },
    ];
    let (mut sk, ids) = draw(&pieces, true);
    let (curves, caps) = sk.slot_chains(&ids, 4.0 * MM).unwrap();
    assert!(caps.is_empty());
    assert_eq!(curves.len(), 8);
    assert!(sk.solve().is_solved());
    for id in &ids {
        sk.set_construction(*id, true).unwrap();
    }
    let area: f64 = sk.regions().iter().map(|r| r.area()).fold(f64::INFINITY, f64::min);
    let length = path(&sk, &ids).0;
    assert!((area - length * 4.0 * MM).abs() < 1e-9, "the band round the path {area}");
}

/// Live2 hm1228-sk-slotclosed, -slotclosedw2: one distance of the full width, between the two copies of the curve picked
/// first; typed anew, both outlines end half of it from the path, held or not.
#[test]
fn a_closed_paths_slot_has_one_width() {
    let pieces = [
        Piece::Line(v(-79.8559, 20.2393), v(-39.6526, 20.2393)),
        Piece::Arc { centre: v(-39.6526, 0.41305), a: v(-39.6526, -19.4132), b: v(-39.6526, 20.2393), clockwise: true },
        Piece::Line(v(-79.8559, -19.4132), v(-39.6526, -19.4132)),
        Piece::Arc { centre: v(-79.8559, 0.41305), a: v(-79.8559, 20.2393), b: v(-79.8559, -19.4132), clockwise: false },
    ];
    for (first, held) in [(0, true), (0, false), (1, true), (1, false)] {
        let (mut sk, mut ids) = draw(&pieces, true);
        if held {
            for id in &ids {
                sk.add_constraint(ConstraintKind::Fix { entity: *id }).unwrap();
            }
        }
        ids.rotate_left(first);
        let (curves, caps) = sk.slot_chains(&ids, 20.0 * MM).unwrap();
        assert!(caps.is_empty() && curves.len() == 8);
        let widths: Vec<_> = sk.constraints().filter_map(|c| if let ConstraintKind::Distance { a, b, value, .. } = c.kind { Some((c.id, a, b, value)) } else { None }).collect();
        let [(width, a, b, value)] = widths[..] else { panic!("one distance: {widths:?}") };
        assert!((value - 20.0 * MM).abs() < 1e-12 && curves.contains(&a) && curves.contains(&b));
        assert_eq!([a, b].map(|c| sk.kind(c)), [sk.kind(ids[0]); 2], "both copies of the curve picked first");
        for w in [20.0, 30.0, 6.0, 20.0] {
            sk.set_dimension_value(width, w * MM).unwrap();
            assert!(sk.solve().is_solved(), "{w} mm");
            let apart = |c: EntityId, of: EntityId| match (sk.curve(c).unwrap(), sk.curve(of).unwrap()) {
                (Curve2::Line { a, .. }, Curve2::Line { a: p, b: q }) => (q - p).normalize().perp_dot(a - p) / MM,
                (Curve2::Arc { center: c, radius: r, .. }, Curve2::Arc { center: o, radius: s, .. }) if c.distance(o) < 1e-9 => (r - s) / MM,
                _ => f64::NAN,
            };
            for id in &ids {
                let mut off: Vec<f64> = curves.iter().map(|c| apart(*c, *id)).filter(|d| (d.abs() - w / 2.0).abs() < 1e-5).collect();
                off.sort_by(f64::total_cmp);
                assert!(off.len() == 2 && off[0] < 0.0 && off[1] > 0.0, "{w} mm, picked {first}, held {held}: {off:?}");
            }
        }
    }
}

/// Live2 hm1228-sk-slotcirc: round one circle two more on its centre, one OFFSET and one DISTANCE of the full width.
#[test]
fn a_circles_slot_has_one_width() {
    let mut sk = Sketch::new();
    let path = sk.add_circle(v(-109.8707, 10.0508) * MM, 30.0148 * MM);
    let before = sk.constraints().count();
    let (curves, caps) = sk.slot_chains(&[path], 20.0 * MM).unwrap();
    assert!(caps.is_empty());
    let [left, right] = curves[..] else { panic!("two circles: {curves:?}") };
    let made: Vec<_> = sk.constraints().skip(before).map(|c| (c.id, c.kind.clone())).collect();
    assert_eq!(made.len(), 2, "{made:?}");
    let width = made.iter().find_map(|(id, k)| matches!(k, ConstraintKind::Distance { a, b, .. } if (*a, *b) == (left, right)).then_some(*id)).unwrap();
    assert!(made.iter().any(|(_, k)| matches!(k, ConstraintKind::OffsetPair { .. })));
    let circle = |sk: &Sketch, id: EntityId| match sk.curve(id) {
        Some(Curve2::Circle { center, radius }) => (center / MM, radius / MM),
        other => panic!("{other:?}"),
    };
    for w in [20.0, 6.0, 30.0] {
        sk.set_dimension_value(width, w * MM).unwrap();
        assert!(sk.solve().is_solved(), "{w} mm");
        let (centre, r) = circle(&sk, path);
        for (id, off) in [(left, -w / 2.0), (right, w / 2.0)] {
            let (c, own) = circle(&sk, id);
            assert!(c.distance(centre) < 1e-6 && (own - r - off).abs() < 1e-6, "{w} mm: r {own} round {r}");
        }
    }
}

/// A new width typed: a sized circle (live2 hm1228-sk-slotfree) and a sized stadium (-slotclosedw3) stay where they are, a
/// circle without a size grows with the width about its centre (-slotcirc).
#[test]
fn a_closed_paths_new_width_moves_only_a_free_circle() {
    let typed = |sk: &mut Sketch, width: ConstraintId, w: f64| {
        sk.set_dimension_value(width, w * MM).unwrap();
        sk.scale_for_edit(width);
        assert!(sk.solve_with(&sk.dimension_edit_options(width)).is_solved(), "{w} mm");
    };
    let width_of = |sk: &Sketch| sk.constraints().find(|c| matches!(c.kind, ConstraintKind::Distance { .. })).unwrap().id;
    for (sized, others) in [(true, true), (true, false), (false, true), (false, false)] {
        let mut sk = Sketch::new();
        if others {
            let line = sk.add_line(v(0.0, 80.0) * MM, v(40.0, 80.0) * MM);
            sk.add_constraint(ConstraintKind::Length { curve: line, value: 40.0 * MM }).unwrap();
        }
        let (at, r) = (v(-109.8707, 10.0508), if sized { 25.0 } else { 30.0148 });
        let path = sk.add_circle(at * MM, r * MM);
        if sized {
            sk.add_constraint(ConstraintKind::Diameter { curve: path, value: 2.0 * r * MM }).unwrap();
        }
        let (curves, _) = sk.slot_chains(&[path], 20.0 * MM).unwrap();
        let width = width_of(&sk);
        for w in [10.0, 30.0, 6.0, 20.0] {
            typed(&mut sk, width, w);
            let grown = if sized { r } else { r * w / 20.0 };
            for (id, want) in [(path, grown), (curves[0], grown - w / 2.0), (curves[1], grown + w / 2.0)] {
                let Some(Curve2::Circle { center, radius }) = sk.curve(id) else { panic!() };
                assert!(center.distance(at * MM) < 1e-9 && (radius / MM - want).abs() < 1e-6, "sized {sized}, others {others}, {w} mm: r {}, not {want}", radius / MM);
            }
        }
    }
    let pieces = [
        Piece::Line(v(-79.8559, 20.2393), v(-39.6526, 20.2393)),
        Piece::Arc { centre: v(-39.6526, 0.41305), a: v(-39.6526, -19.4132), b: v(-39.6526, 20.2393), clockwise: true },
        Piece::Line(v(-79.8559, -19.4132), v(-39.6526, -19.4132)),
        Piece::Arc { centre: v(-79.8559, 0.41305), a: v(-79.8559, 20.2393), b: v(-79.8559, -19.4132), clockwise: false },
    ];
    let (mut sk, ids) = draw(&pieces, true);
    sk.slot_chains(&ids, 20.0 * MM).unwrap();
    let width = width_of(&sk);
    sk.add_constraint(ConstraintKind::Length { curve: ids[0], value: 40.2033 * MM }).unwrap();
    sk.add_constraint(ConstraintKind::Radius { curve: ids[1], value: 19.82625 * MM }).unwrap();
    assert!(sk.solve().is_solved());
    let places = |sk: &Sketch| -> Vec<DVec2> { ids.iter().flat_map(|i| sk.entity(*i).unwrap().point_refs()).map(|p| sk.point(p).unwrap()).collect() };
    let drawn = places(&sk);
    for w in [10.0, 30.0, 20.0] {
        typed(&mut sk, width, w);
        let off = drawn.iter().zip(places(&sk)).map(|(a, b)| a.distance(b)).fold(0.0, f64::max);
        assert!(off < 1e-9, "{w} mm: the stadium moved by {} mm", off / MM);
    }
}

/// A slot saved before 0.4.123 has half its width on each outline: both typed anew at once (a variable), a sized path
/// stays (qa's stadium, 12-28; live2 hm1229-sk-closedstay B; at 70, -210 mm it stayed before, too).
#[test]
fn a_closed_path_with_two_half_widths_stays() {
    for at in [v(30.0, -70.0), v(70.0, -210.0)] {
        let p = |x: f64, y: f64| at + v(x, y);
        let pieces = [
            Piece::Line(p(0.0, 0.0), p(20.0, 0.0)),
            Piece::Arc { centre: p(20.0, 14.0), a: p(20.0, 0.0), b: p(20.0, 28.0), clockwise: false },
            Piece::Line(p(20.0, 28.0), p(0.0, 28.0)),
            Piece::Arc { centre: p(0.0, 14.0), a: p(0.0, 28.0), b: p(0.0, 0.0), clockwise: false },
        ];
        let (mut sk, ids) = draw(&pieces, true);
        let sides = [0.6, -0.6].map(|d| sk.offset(&ids, d * MM).unwrap());
        let sizes = [ConstraintKind::Length { curve: ids[0], value: 20.0 * MM }, ConstraintKind::Radius { curve: ids[1], value: 14.0 * MM }].map(|k| sk.add_constraint(k).unwrap());
        assert!(sk.solve().is_solved());
        let halves: Vec<ConstraintId> = sk.constraints().filter(|c| matches!(c.kind, ConstraintKind::Distance { .. }) && !sizes.contains(&c.id)).map(|c| c.id).collect();
        assert_eq!(halves.len(), 2);
        let drawn = points(&sk, &ids);
        for w in [0.3, 0.8, 4.0, 1.2] {
            for id in &halves {
                sk.set_dimension_value(*id, w / 2.0 * MM).unwrap();
            }
            assert!(sk.solve_with(&sk.slot_widths_options(&halves).expect("a slot's halves")).is_solved(), "{w} mm");
            let moved = points(&sk, &ids).iter().zip(&drawn).map(|(a, b)| a.distance(*b)).fold(0.0, f64::max);
            assert!(moved < 1e-9, "{w} mm at {at}: the path moved by {} mm", moved / MM);
            for (side, out) in sides.iter().zip([1.0, -1.0]) {
                let radii: Vec<f64> = side.created.iter().filter_map(|c| if let Some(Curve2::Arc { radius, .. }) = sk.curve(*c) { Some(radius / MM) } else { None }).collect();
                assert!(radii.len() == 2 && radii.iter().all(|r| ((r - 14.0).abs() - w / 2.0).abs() < 1e-6), "{w} mm, side {out}: {radii:?}");
            }
        }
    }
}

/// A slot's width and the path's length with new values at once, as a regeneration solves them: the slot round the stadium
/// has both, saved with one width or with two halves.
#[test]
fn a_slots_width_and_its_paths_length_change_at_once() {
    for halves in [false, true] {
        let pieces = [
            Piece::Line(v(30.0, -70.0), v(50.0, -70.0)),
            Piece::Arc { centre: v(50.0, -56.0), a: v(50.0, -70.0), b: v(50.0, -42.0), clockwise: false },
            Piece::Line(v(50.0, -42.0), v(30.0, -42.0)),
            Piece::Arc { centre: v(30.0, -56.0), a: v(30.0, -42.0), b: v(30.0, -70.0), clockwise: false },
        ];
        let (mut sk, ids) = draw(&pieces, true);
        let sides: Vec<EntityId> = if halves { [0.6, -0.6].iter().flat_map(|d| sk.offset(&ids, d * MM).unwrap().created).collect() } else { sk.slot_chains(&ids, 1.2 * MM).unwrap().0 };
        let widths: Vec<ConstraintId> = sk.constraints().filter(|c| matches!(c.kind, ConstraintKind::Distance { .. })).map(|c| c.id).collect();
        assert_eq!(widths.len(), if halves { 2 } else { 1 });
        let length = sk.add_constraint(ConstraintKind::Length { curve: ids[0], value: 20.0 * MM }).unwrap();
        sk.add_constraint(ConstraintKind::Radius { curve: ids[1], value: 14.0 * MM }).unwrap();
        assert!(sk.solve().is_solved());
        let changed: Vec<ConstraintId> = widths.iter().copied().chain([length]).collect();
        for (w, l) in [(3.0, 30.0), (0.8, 12.0), (6.0, 45.0), (1.2, 20.0)] {
            for id in &widths {
                sk.set_dimension_value(*id, if halves { w / 2.0 } else { w } * MM).unwrap();
            }
            sk.set_dimension_value(length, l * MM).unwrap();
            if let Some(opts) = sk.slot_widths_options(&changed) {
                sk.solve_with(&opts);
            }
            assert!(sk.solve_with(&SolveOptions { constructive: true, ..Default::default() }).is_solved(), "halves {halves}, {w} by {l} mm");
            let line = |id: EntityId| sk.endpoints(id).map(|(a, b)| sk.point(b).unwrap() - sk.point(a).unwrap()).unwrap() / MM;
            assert!((line(ids[0]) - v(l, 0.0)).length() < 1e-5, "halves {halves}, {w} by {l} mm: {}", line(ids[0]));
            let mut radii: Vec<f64> = sides.iter().filter_map(|c| if let Some(Curve2::Arc { radius, .. }) = sk.curve(*c) { Some(radius / MM) } else { None }).collect();
            radii.sort_by(f64::total_cmp);
            let want = [14.0 - w / 2.0, 14.0 - w / 2.0, 14.0 + w / 2.0, 14.0 + w / 2.0];
            assert!(radii.len() == 4 && radii.iter().zip(want).all(|(r, w)| (r - w).abs() < 1e-5), "halves {halves}, {w} by {l} mm: {radii:?}");
        }
    }
}

/// The path pulled about: the caps follow its ends.
#[test]
fn a_dragged_path_keeps_its_caps_outside() {
    let (mut sk, ids) = draw(&two_arcs(true, true), true);
    sk.add_constraint(ConstraintKind::Fix { entity: ids[0] }).unwrap();
    let (curves, caps) = sk.slot_chains(&ids, 0.8 * MM).unwrap();
    sk.add_constraint(ConstraintKind::Diameter { curve: caps[0], value: 0.8 * MM }).unwrap();
    assert!(sk.solve().is_solved());
    let Geometry::Arc { start: free, .. } = sk.entity(ids[1]).unwrap().geometry else { panic!() };
    let mut at = sk.point(free).unwrap();
    for (x, y) in [(-34.0, 8.0), (-28.0, 20.0), (-36.0, -4.0), (-31.0, 14.0)] {
        let to = v(x, y) * MM;
        for i in 1..=20 {
            sk.drag(&[(DragHandle::Point(free), at.lerp(to, f64::from(i) / 20.0))]);
        }
        at = sk.point(free).unwrap();
        let report = sk.solve();
        assert!(report.is_solved() && at.distance(to) < 1e-5, "dragged to {x}, {y}: {:?}, at {}", report.status, at / MM);
        check(&sk, &ids, &curves, 0.8 * MM, 0.0, &format!("dragged to {x}, {y}"));
    }
}

/// Live2 hm1228-sk-slotuser3: slotted at 20 mm while the second arc is short, made narrow, the arc's end then dragged on
/// to 207°: both caps stay on the path's ends and outwards at every width, with the constraints the slot was made with.
#[test]
fn a_slotted_arc_dragged_longer_keeps_its_caps_outside() {
    let c = v(-2.5, 0.0);
    let [upper, _] = two_arcs(true, true);
    let lower = Piece::Arc { centre: c, a: at(c, 32.5, 260.0), b: v(30.0, 0.0), clockwise: true };
    let (mut sk, ids) = draw(&[upper, lower], true);
    sk.add_constraint(ConstraintKind::Fix { entity: ids[0] }).unwrap();
    let (curves, caps) = sk.slot_chains(&ids, 20.0 * MM).unwrap();
    let width = sk.add_constraint(ConstraintKind::Diameter { curve: caps[0], value: 20.0 * MM }).unwrap();
    assert!(sk.solve().is_solved());
    check(&sk, &ids, &curves, 20.0 * MM, 0.0, "as made");
    let count = sk.constraints().count();
    let set = |sk: &mut Sketch, w: f64, what: &str| {
        sk.set_dimension_value(width, w * MM).unwrap();
        assert!(sk.solve().is_solved(), "{what} at {w}");
        check(sk, &ids, &curves, w * MM, 0.0, &format!("{what} at {w}"));
    };
    set(&mut sk, 0.8, "short");
    let free = sk.endpoints(ids[1]).unwrap().0;
    for deg in (153..=255).rev().step_by(3) {
        sk.drag(&[(DragHandle::Point(free), at(c, 32.5, f64::from(deg)) * MM)]);
    }
    assert!(sk.point(free).unwrap().distance(at(c, 32.5, 153.0) * MM) < 1e-5, "the end came to {}", sk.point(free).unwrap() / MM);
    for w in [0.8, 4.0, 0.8, 1.2, 3.0] {
        set(&mut sk, w, "207°");
    }
    assert_eq!(sk.constraints().count(), count);
}

/// Live2 hm1228-sk-slotdrag and -slotuser3: both radii dimensioned, the second arc's end pulled straight across the inside
/// of its circle in 30 moves and let go on the way: it comes to the circle's point towards the pointer, the rest stays.
/// The path alone, slotted, and with a slot on that arc only (-slotone2), and the same end jumped to in one move.
#[test]
fn a_slotted_arcs_end_dragged_across_its_circle_stays_on_it() {
    let c = v(-2.5, 0.0);
    let releases = [
        (v(-5.502, -20.319), v(-6.8475, -32.2079)),
        (v(-14.154, -8.627), v(-28.7804, -19.1204)),
        (v(-22.806, 3.064), v(-34.6032, 5.0628)),
        (v(-31.458, 14.755), v(-31.3412, 14.9812)),
    ];
    for (k, (to, live)) in releases.into_iter().cycle().take(32).enumerate() {
        let (moves, (width, first)) = ([30, 1][k / 4 % 2], [(0.0, 0), (0.8, 0), (4.0, 0), (0.8, 1)][k / 8]);
        let [upper, _] = two_arcs(false, true);
        let lower = Piece::Arc { centre: c, a: at(c, 32.5, -80.018), b: v(30.0, 0.0), clockwise: true };
        let (mut sk, ids) = draw(&[upper, lower], true);
        sk.add_constraint(ConstraintKind::Fix { entity: ids[0] }).unwrap();
        sk.add_constraint(ConstraintKind::Radius { curve: ids[1], value: 32.5 * MM }).unwrap();
        let mut curves = Vec::new();
        if width > 0.0 {
            let (made, caps) = sk.slot_chains(&ids[first..], width * MM).unwrap();
            curves = made;
            sk.add_constraint(ConstraintKind::Diameter { curve: caps[0], value: width * MM }).unwrap();
        }
        assert!(sk.solve().is_solved());
        let free = sk.endpoints(ids[1]).unwrap().0;
        let from = sk.point(free).unwrap();
        for i in 1..=moves {
            sk.drag(&[(DragHandle::Point(free), from.lerp(to * MM, f64::from(i) / f64::from(moves)))]);
        }
        let what = format!("{width} mm on {} arcs in {moves} moves to {to}", 2 - first);
        let end = sk.point(free).unwrap() / MM;
        // (Live's pointer is on whole pixels.)
        assert!(end.distance(c + (to - c).normalize() * 32.5) < 1e-4 && end.distance(live) < 0.45 && sk.solve().is_solved(), "{what}: the end at {end}");
        let centre = sk.point(sk.entity(ids[1]).unwrap().center().unwrap()).unwrap();
        assert!(centre.distance(c * MM) < 1e-8, "{what}: the centre at {}", centre / MM);
        if width > 0.0 {
            check(&sk, &ids[first..], &curves, width * MM, 0.0, &what);
        }
    }
}

/// The same drag by a corner of the slot, or its cap's centre: the arc's end comes to the pointer's side of the circle,
/// never to the opposite one.
#[test]
fn a_slots_corner_dragged_across_its_circle_comes_to_the_pointers_side() {
    let c = v(-2.5, 0.0);
    let mut wrong = Vec::new();
    for (k, to) in [v(-5.502, -20.319), v(-14.154, -8.627), v(-22.806, 3.064), v(-31.458, 14.755)].into_iter().cycle().take(8).enumerate() {
        let [upper, _] = two_arcs(false, true);
        let lower = Piece::Arc { centre: c, a: at(c, 32.5, -80.018), b: v(30.0, 0.0), clockwise: true };
        let (mut made, ids) = draw(&[upper, lower], true);
        made.add_constraint(ConstraintKind::Fix { entity: ids[0] }).unwrap();
        made.add_constraint(ConstraintKind::Radius { curve: ids[1], value: 32.5 * MM }).unwrap();
        let (_, caps) = made.slot_chains(&ids[k / 4..], 0.8 * MM).unwrap();
        made.add_constraint(ConstraintKind::Diameter { curve: caps[0], value: 0.8 * MM }).unwrap();
        assert!(made.solve().is_solved());
        let free = made.endpoints(ids[1]).unwrap().0;
        let from = made.point(free).unwrap();
        let beside: Vec<EntityId> = made.entities().map(|e| e.id).filter(|id| *id != free && made.point(*id).is_some_and(|q| q.distance(from) < 0.5 * MM)).collect();
        assert!(beside.len() >= 3, "{beside:?}");
        for grabbed in beside {
            let mut sk = made.clone();
            let start = sk.point(grabbed).unwrap();
            for i in 1..=30 {
                sk.drag(&[(DragHandle::Point(grabbed), start.lerp(to * MM, f64::from(i) / 30.0))]);
            }
            let end = sk.point(free).unwrap() / MM;
            if (end - c).normalize().dot((to - c).normalize()) < 0.99 {
                wrong.push(format!("{} arcs, {grabbed:?} to {to}: the end at {end}", 2 - k / 4));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A free arc's slot, its end or its outer side's end dragged across the circle in 30 moves (live2 hm1230-sk-slotgrabdrag):
/// what is grabbed comes to the pointer, the radius stays and the arc's middle hardly moves.
#[test]
fn a_free_slotted_arcs_end_or_corner_dragged_across_as_in_live() {
    let to = v(5.2319, -26.8481);
    // What is grabbed; then where the arc's ends, its centre and the two sides' ends at the pointer come to.
    let cases = [
        (v(35.2845, 3.1667), [v(5.2319, -26.8481), v(5.2179, 33.2195), v(4.163, 3.1855), v(5.2462, -27.2478), v(5.2177, -26.4483)]),
        (v(35.6845, 3.1667), [v(5.1841, -26.451), v(5.1841, 33.2222), v(1.5873, 3.3856), v(5.2319, -26.8481), v(5.1362, -26.0538)]),
    ];
    let mut wrong = Vec::new();
    for (grab, live) in cases {
        let arc = Piece::Arc { centre: v(5.2319, 3.1667), a: v(35.2845, 3.1667), b: v(5.2319, 33.2193), clockwise: false };
        let (mut sk, ids) = draw(&[arc], true);
        let (_, caps) = sk.slot_chains(&ids, 0.8 * MM).unwrap();
        sk.add_constraint(ConstraintKind::Diameter { curve: caps[0], value: 0.8 * MM }).unwrap();
        assert!(sk.solve().is_solved());
        let all = |sk: &Sketch| sk.entities().filter_map(|e| Some((e.id, sk.point(e.id)? / MM))).collect::<Vec<_>>();
        let grabbed: Vec<EntityId> = all(&sk).into_iter().filter(|(_, p)| p.distance(grab) < 1e-3).map(|(id, _)| id).collect();
        assert!(!grabbed.is_empty(), "nothing at {grab}");
        for id in grabbed {
            let mut sk = sk.clone();
            let start = sk.point(id).unwrap();
            for i in 1..=30 {
                sk.drag(&[(DragHandle::Point(id), start.lerp(to * MM, f64::from(i) / 30.0))]);
            }
            let points = all(&sk);
            for (k, want) in live.into_iter().enumerate() {
                // Live's far end creeps by 1.3 % of the centre's way (0.014 and 0.048 mm); ours stays.
                let band = if k == 1 { 0.05 } else { 0.02 };
                let near = points.iter().map(|(_, p)| *p).min_by(|a, b| a.distance(want).total_cmp(&b.distance(want))).unwrap();
                if near.distance(want) > band {
                    wrong.push(format!("{id:?} at {grab}: live {want}, nearest {near}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Where nothing sizes the slot's width, a corner pulled outward widens the slot.
#[test]
fn a_corner_of_a_slot_without_a_size_widens_it() {
    let arc = Piece::Arc { centre: v(5.2319, 3.1667), a: v(35.2845, 3.1667), b: v(5.2319, 33.2193), clockwise: false };
    let (mut sk, ids) = draw(&[arc], true);
    let (_, caps) = sk.slot_chains(&ids, 0.8 * MM).unwrap();
    let corner = sk.entities().map(|e| e.id).find(|id| sk.point(*id).is_some_and(|p| p.distance(v(35.6845, 3.1667) * MM) < 1e-9)).unwrap();
    let start = sk.point(corner).unwrap();
    let to = v(36.6845, 3.1667) * MM;
    for i in 1..=10 {
        sk.drag(&[(DragHandle::Point(corner), start.lerp(to, f64::from(i) / 10.0))]);
    }
    let Some(Curve2::Arc { radius, .. }) = sk.curve(caps[0]) else { panic!("no cap") };
    let at = sk.point(corner).unwrap();
    assert!(at.distance(to) < 0.02 * MM && radius > 0.5 * MM, "the corner at {}, the cap's radius {}", at / MM, radius / MM);
}

#[test]
fn a_slot_wider_than_its_arc_is_refused() {
    let (mut sk, ids) = draw(&[Piece::Line(v(-40.0, 0.0), v(0.0, 0.0)), Piece::Arc { centre: v(0.0, 5.0), a: v(0.0, 0.0), b: v(5.0, 5.0), clockwise: false }], true);
    assert!(sk.slot_chains(&ids, 12.0 * MM).is_err());
}

/// A chain with a spline: its end cap too bulges outwards, whichever way the pieces run.
#[test]
fn a_chain_with_a_spline_gets_both_caps_outside() {
    for k in 0..4 {
        let mut through = [v(0.0, 0.0), v(15.0, 0.0), v(30.0, 12.0), v(45.0, 12.0)].map(|p| p * MM);
        if k & 1 != 0 {
            through.reverse();
        }
        let mut sk = Sketch::new();
        let (p, q) = (v(-30.0, 0.0) * MM, v(0.0, 0.0));
        let line = if k & 2 != 0 { sk.add_line(q, p) } else { sk.add_line(p, q) };
        let spline = sk.add_fit_spline(&through).unwrap();
        let ids = [line, spline];
        let (curves, _) = sk.slot_chains(&ids, 2.0 * MM).unwrap();
        for (at, out) in path(&sk, &ids).1 {
            let tip = curves.iter().filter(|c| sk.kind(**c) == Some(EntityKind::Arc)).filter_map(|c| sk.curve(*c)).find(|c| (c.point(c.domain().0) - at).length() < 1.01 * MM).map(|c| c.point((c.domain().0 + c.domain().1) / 2.0));
            assert!(tip.is_some_and(|t| (t - at).dot(out) > 0.99 * MM), "case {k}: the cap on {at} has its tip at {tip:?}");
        }
    }
}

/// The sketch as the Slot tool saved it until 0.4.121: offsets held in pairs, both caps EQUAL to each other, the end cap
/// the inner half circle.
fn saved_folded() -> (Sketch, [EntityId; 2]) {
    let (mut sk, ids) = draw(&two_arcs(true, true), true);
    for id in &ids {
        sk.set_construction(*id, true).unwrap();
    }
    let (upper, lower) = (ids[0], ids[1]);
    let sides: Vec<[EntityId; 2]> = [0.4, -0.4]
        .iter()
        .map(|d| {
            let made = sk.offset(&[lower, upper], d * MM).unwrap();
            for c in &made.constraints_added {
                if sk.constraint(*c).is_some_and(|k| matches!(k.kind, ConstraintKind::Distance { .. })) {
                    sk.remove_constraint(*c).unwrap();
                }
            }
            [lower, upper].map(|source| {
                let centre = sk.entity(source).unwrap().center().unwrap();
                made.created.iter().copied().find(|e| sk.kind(*e) == Some(EntityKind::Arc) && sk.entity(*e).unwrap().center().is_some_and(|c| (sk.point(c).unwrap() - sk.point(centre).unwrap()).length() < 1e-9)).unwrap()
            })
        })
        .collect();
    let of = |sk: &Sketch, id: EntityId| match sk.entity(id).unwrap().geometry {
        Geometry::Arc { start, end, .. } => (start, end),
        _ => unreachable!(),
    };
    // (Counter-clockwise: the lower arc starts at its free end, the upper one ends there.)
    let (free, end) = (of(&sk, lower).0, of(&sk, upper).1);
    let (inner, outer) = (sides[0], sides[1]);
    let start_cap = sk.add_arc_between(free, of(&sk, inner[0]).0, of(&sk, outer[0]).0).unwrap();
    let end_cap = sk.add_arc_between(end, of(&sk, inner[1]).1, of(&sk, outer[1]).1).unwrap();
    sk.add_constraint(ConstraintKind::Equal { a: start_cap, b: end_cap }).unwrap();
    sk.add_constraint(ConstraintKind::Equal { a: end_cap, b: start_cap }).unwrap();
    sk.add_constraint(ConstraintKind::Diameter { curve: end_cap, value: 0.8 * MM }).unwrap();
    (sk, [start_cap, end_cap])
}

fn tip(sk: &Sketch, cap: EntityId) -> DVec2 {
    let c = sk.curve(cap).unwrap();
    c.point((c.domain().0 + c.domain().1) / 2.0)
}

fn reopened(sk: &Sketch) -> Sketch {
    serde_json::from_str(&serde_json::to_string(sk).unwrap()).unwrap()
}

#[test]
fn a_saved_folded_cap_is_put_right_on_opening() {
    let (sk, [start_cap, end_cap]) = saved_folded();
    assert!((tip(&sk, end_cap) - v(-30.0, 0.4) * MM).length() < 1e-7, "saved folded: {}", tip(&sk, end_cap) / MM);
    let start_tip = tip(&sk, start_cap);
    let mut open = reopened(&sk);
    assert!((tip(&open, end_cap) - v(-30.0, -0.4) * MM).length() < 1e-7, "outside: {}", tip(&open, end_cap) / MM);
    assert!((tip(&open, start_cap) - start_tip).length() < 1e-12, "the good cap as it was");
    assert!(open.solve().is_solved());
    assert!((tip(&open, end_cap) - v(-30.0, -0.4) * MM).length() < 1e-7, "still outside once solved");
    // The region picked before is found again, now with the rounded end.
    let (before, after) = (sk.regions(), open.regions());
    assert_eq!((before.len(), after.len()), (1, 1));
    let found = open.find_region(&before[0].id).unwrap();
    assert!((found.area() - before[0].area() - PI * (0.4 * MM).powi(2)).abs() < 1e-10);
    // Opened again nothing turns back.
    assert!((tip(&reopened(&open), end_cap) - v(-30.0, -0.4) * MM).length() < 1e-7);
}

/// A saved slot takes new widths as one made now: the path stays, both caps lie outside, the sides half the width off.
#[test]
fn a_saved_slot_over_arcs_takes_new_widths_as_one_made_now() {
    let (sk, caps) = saved_folded();
    let path: Vec<EntityId> = sk.entities().filter(|e| matches!(e.geometry, Geometry::Arc { .. })).map(|e| e.id).take(2).collect();
    let mut open = reopened(&sk);
    let width = open.constraints().find(|c| matches!(c.kind, ConstraintKind::Diameter { .. })).unwrap().id;
    for w in [20.0, 0.8, 6.0, 2.0, 9.0] {
        open.set_dimension_value(width, w * MM).unwrap();
        assert!(open.solve_with(&open.dimension_edit_options(width)).is_solved(), "{w}");
        for id in &path {
            let ends = |s: &Sketch| s.endpoints(*id).map(|(a, b)| [s.point(a).unwrap(), s.point(b).unwrap()]).unwrap();
            assert!(ends(&open).iter().zip(ends(&sk)).all(|(a, b)| a.distance(b) < 1e-7), "{w}: the path moved");
        }
        assert!((tip(&open, caps[1]) - v(-30.0, -w / 2.0) * MM).length() < 1e-7, "{w}: {}", tip(&open, caps[1]) / MM);
        let free = open.point(open.entity(caps[0]).unwrap().center().unwrap()).unwrap();
        assert!((tip(&open, caps[0]).distance(free) - w / 2.0 * MM).abs() < 1e-7);
    }
    assert_eq!(reopened(&open).constraints().count(), open.constraints().count(), "renewed once");
}

/// The same cap askew, as that app left it once a new width had moved the path (0.8 to 6 mm: 24° off): outside as well.
#[test]
fn a_saved_folded_cap_left_askew_is_put_right_too() {
    let (mut sk, [_, end_cap]) = saved_folded();
    let Geometry::Arc { center, start, end } = sk.entity(end_cap).unwrap().geometry else { panic!("the cap") };
    let c = sk.point(center).unwrap();
    for p in [start, end] {
        let turned = c + DVec2::from_angle(24f64.to_radians()).rotate(sk.point(p).unwrap() - c);
        sk.set_point(p, turned).unwrap();
    }
    let folded = tip(&sk, end_cap) - c;
    assert!((tip(&reopened(&sk), end_cap) - c + folded).length() < 1e-9, "outside: {}", tip(&reopened(&sk), end_cap) / MM);
}

/// A half circle the user drew inwards on purpose stays.
#[test]
fn a_cap_of_the_users_own_is_left_alone() {
    let (sk, [start_cap, end_cap]) = saved_folded();
    let one_way: Vec<_> = sk.constraints().filter(|c| matches!(c.kind, ConstraintKind::Equal { a, .. } if a == end_cap)).map(|c| c.id).collect();
    let mut own = sk.clone();
    for c in one_way {
        own.remove_constraint(c).unwrap();
    }
    assert!((tip(&reopened(&own), end_cap) - tip(&sk, end_cap)).length() < 1e-12);
    assert!((tip(&reopened(&own), start_cap) - tip(&sk, start_cap)).length() < 1e-12);
}

/// The outer side of the saved slot as that app left it once the path had another radius: `way` (mm) off the path on the
/// same circle all along, its ends still 0.4 mm from the path's.
fn outer_side_left_at(sk: &mut Sketch, way: f64, turn: f64) {
    let arcs: Vec<EntityId> = sk.entities().filter(|e| matches!(e.geometry, Geometry::Arc { .. })).map(|e| e.id).collect();
    let centre = |sk: &Sketch, id: EntityId| sk.point(sk.entity(id).unwrap().center().unwrap()).unwrap();
    let radius = |sk: &Sketch, id: EntityId| (sk.point(sk.endpoints(id).unwrap().0).unwrap() - centre(sk, id)).length();
    let mut moved = 0;
    for source in &arcs[..2] {
        let (c, r) = (centre(sk, *source), radius(sk, *source));
        let to = r + way * MM;
        let side = *arcs[2..].iter().find(|a| centre(sk, **a).distance(c) < 1e-9 && (radius(sk, **a) - r - 0.4 * MM).abs() < 1e-9).unwrap();
        let round = ((r * r + to * to - (0.4 * MM).powi(2)) / (2.0 * r * to)).acos() * turn;
        let ends = |sk: &Sketch, id: EntityId| <[EntityId; 2]>::from(sk.endpoints(id).unwrap());
        for (p, q) in ends(sk, *source).into_iter().zip(ends(sk, side)) {
            let dir = (sk.point(p).unwrap() - c).normalize();
            sk.set_point(q, c + DVec2::from_angle(round).rotate(dir) * to).unwrap();
            moved += 1;
        }
    }
    assert_eq!(moved, 4);
}

/// SLOT-SAVED-ASKEW-BY-A-NEW-RADIUS: v0.4.120's path R 30 typed to 25 left the outer side 0.362 mm off instead of 0.4, typed
/// to 40 0.262 mm off inwards, beside the inner side. Both open as their width all along, and take new ones.
#[test]
fn a_saved_slot_left_askew_by_a_new_radius_is_put_right() {
    for (way, turn) in [(0.36216, 1.0), (0.36216, -1.0), (-0.262396, 1.0), (-0.262396, -1.0)] {
        let (mut sk, _) = saved_folded();
        outer_side_left_at(&mut sk, way, turn);
        let what = format!("{way} mm off, turned {turn}");
        let arcs = |s: &Sketch| s.entities().filter(|e| matches!(e.geometry, Geometry::Arc { .. })).map(|e| e.id).collect::<Vec<_>>();
        let path = arcs(&sk)[..2].to_vec();
        let mut open = reopened(&sk);
        let slot: Vec<EntityId> = arcs(&open).into_iter().filter(|a| !path.contains(a)).collect();
        check(&open, &path, &slot, 0.8 * MM, 0.0, &what);
        let width = open.constraints().find(|c| matches!(c.kind, ConstraintKind::Diameter { .. })).unwrap().id;
        for w in [3.0, 0.8, 4.0] {
            open.set_dimension_value(width, w * MM).unwrap();
            assert!(open.solve_with(&open.dimension_edit_options(width)).is_solved(), "{what} at {w}");
            check(&open, &path, &slot, w * MM, 0.0, &format!("{what} at {w}"));
            let moved = points(&open, &path).iter().zip(points(&sk, &path)).map(|(a, b)| a.distance(b)).fold(0.0, f64::max);
            assert!(moved < 1e-7, "{what} at {w}: the path moved by {} mm", moved / MM);
        }
    }
}

/// Several such slots in one sketch, put right one after the other: each one's free path stays where it was saved (one
/// solve for the whole sketch moved it up to 0.14 mm while another slot was still askew).
#[test]
fn saved_slots_left_askew_beside_each_other_keep_their_paths() {
    let (mut sk, _) = saved_folded();
    outer_side_left_at(&mut sk, 0.36216, 1.0);
    let (mut other, _) = saved_folded();
    outer_side_left_at(&mut other, -0.262396, 1.0);
    sk.paste(&other, v(100.0, 0.0) * MM);
    let open = reopened(&sk);
    let arcs: Vec<EntityId> = open.entities().filter(|e| matches!(e.geometry, Geometry::Arc { .. })).map(|e| e.id).collect();
    assert_eq!(arcs.len(), 16);
    let near = |right: bool| arcs.iter().copied().filter(|a| (centre_of(&sk, *a).x > 50.0 * MM) == right).collect::<Vec<_>>();
    for right in [false, true] {
        let all = near(right);
        let moved = points(&open, &all[..2]).iter().zip(points(&sk, &all[..2])).map(|(a, b)| a.distance(b)).fold(0.0, f64::max);
        assert!(moved < 1e-9, "right {right}: the path moved by {} mm", moved / MM);
        for (at, out) in path(&open, &all[..2]).1 {
            let cap = all[2..].iter().copied().find(|c| centre_of(&open, *c).distance(at) < 1e-8).unwrap();
            assert!((tip(&open, cap) - (at + out * 0.4 * MM)).length() < 1e-7, "right {right}: a cap's tip at {}", tip(&open, cap) / MM);
        }
        let radii: Vec<f64> = all.iter().map(|a| (open.point(open.endpoints(*a).unwrap().0).unwrap() - centre_of(&open, *a)).length() / MM).collect();
        for want in [29.6, 30.4, 32.1, 32.9] {
            assert!(radii.iter().any(|r| (r - want).abs() < 1e-6), "right {right}: no side of R {want} in {radii:?}");
        }
    }
}

fn centre_of(sk: &Sketch, arc: EntityId) -> DVec2 {
    sk.point(sk.entity(arc).unwrap().center().unwrap()).unwrap()
}

/// SLOT-WIDTH-FAR-ABOVE-SAVED: a distance from one cap to the slot's far end moves the path with the width, and a much
/// larger one typed in one go didn't solve (0.8 to 18 mm and more).
#[test]
fn a_much_larger_width_is_taken_in_one_go() {
    for w in [12.0, 18.0, 20.0, 30.0, 40.0] {
        let (mut sk, ids) = draw(&two_arcs(true, true), true);
        let upper = ids[0];
        let of = |sk: &Sketch, id: EntityId| (sk.endpoints(id).unwrap(), sk.entity(id).unwrap().center().unwrap());
        let ((joint, near), centre) = of(&sk, upper);
        sk.add_constraint(ConstraintKind::Fix { entity: centre }).unwrap();
        sk.add_constraint(ConstraintKind::Horizontal { a: centre, b: Some(near) }).unwrap();
        sk.add_constraint(ConstraintKind::Horizontal { a: centre, b: Some(joint) }).unwrap();
        sk.add_constraint(ConstraintKind::Radius { curve: upper, value: 30.0 * MM }).unwrap();
        let (curves, caps) = sk.slot_chains(&ids, 0.8 * MM).unwrap();
        let width = sk.add_constraint(ConstraintKind::Diameter { curve: caps[0], value: 0.8 * MM }).unwrap();
        // The near cap's outer end, and the inner side's far end.
        let far = at(v(-2.5, 0.0), 32.1, 153.0) * MM;
        let point_at = |sk: &Sketch, p: DVec2| curves.iter().flat_map(|c| <[EntityId; 2]>::from(sk.endpoints(*c).unwrap())).find(|q| sk.point(*q).unwrap().distance(p) < 1e-6).unwrap();
        let (a, b) = (point_at(&sk, far), point_at(&sk, v(-30.4, 0.0) * MM));
        sk.add_constraint(ConstraintKind::HorizontalDistance { a, b, value: (far.x + 30.4 * MM).abs() }).unwrap();
        assert!(sk.solve().is_solved());
        check(&sk, &ids, &curves, 0.8 * MM, 0.0, "as made");
        sk.set_dimension_value(width, w * MM).unwrap();
        assert!(sk.solve_with(&sk.dimension_edit_options(width)).is_solved(), "{w}");
        check(&sk, &ids, &curves, w * MM, 0.0, &format!("{w}"));
        assert!((points(&sk, &[upper])[2] - v(0.0, 0.0)).length() < 1e-9, "{w}");
    }
}

/// A level distance from the near cap to the far one (live2 hm1228-sk-slotpin2, -slotwide2): the path's free end slides along
/// its circle to meet it, at every width it can; the lower arc's centre and radius stay.
#[test]
fn a_distance_between_two_caps_slides_the_free_end() {
    let cases = [
        (30.0, -2.5301, 32.5301, v(-31.3916, 15.0074), 2.4, vec![(1.6, v(-29.0522, 18.8357)), (1.0, v(-28.4992, 19.5913)), (2.0, v(-29.4268, 18.2969)), (1.6, v(-29.0522, 18.8357))]),
        (15.0, -1.6109, 16.6109, v(-17.055, 6.1156), -1.2, vec![(0.8, v(-16.9699, 6.3263))]),
    ];
    for (big, cx, r, far, level, ends) in cases {
        let c = v(cx, 0.0);
        let far = c + (far - c).normalize() * r;
        let pieces = [Piece::Arc { centre: v(0.0, 0.0), a: v(big, 0.0), b: v(-big, 0.0), clockwise: true }, Piece::Arc { centre: c, a: far, b: v(big, 0.0), clockwise: true }];
        let (mut sk, ids) = draw(&pieces, true);
        let ((joint, near), centre) = (sk.endpoints(ids[0]).unwrap(), sk.entity(ids[0]).unwrap().center().unwrap());
        for k in [
            ConstraintKind::Fix { entity: centre },
            ConstraintKind::Horizontal { a: centre, b: Some(near) },
            ConstraintKind::Horizontal { a: centre, b: Some(joint) },
            ConstraintKind::Radius { curve: ids[0], value: big * MM },
        ] {
            sk.add_constraint(k).unwrap();
        }
        let w = ends[0].0;
        let (curves, caps) = sk.slot_chains(&ids, w * MM).unwrap();
        assert_eq!((curves.len(), caps.len()), (6, 1));
        let width = sk.add_constraint(ConstraintKind::Diameter { curve: caps[0], value: w * MM }).unwrap();
        let corner = |p: DVec2| curves.iter().flat_map(|c| <[EntityId; 2]>::from(sk.endpoints(*c).unwrap())).min_by(|a, b| sk.point(*a).unwrap().distance(p * MM).total_cmp(&sk.point(*b).unwrap().distance(p * MM))).unwrap();
        let (a, b) = (corner(v(-big - w / 2.0, 0.0)), corner(c + (far - c).normalize() * (r - w / 2.0)));
        let gap = sk.add_constraint(ConstraintKind::HorizontalDistance { a, b, value: f64::abs(level) * MM }).unwrap();
        for (i, (w, end)) in ends.into_iter().enumerate() {
            let edited = if i == 0 { gap } else { width };
            if i > 0 {
                sk.set_dimension_value(width, w * MM).unwrap();
            }
            assert!(sk.solve_with(&sk.dimension_edit_options(edited)).is_solved(), "{w} mm");
            let (centre, end_at) = (sk.point(sk.entity(ids[1]).unwrap().center().unwrap()).unwrap() / MM, points(&sk, &ids[1..]).into_iter().map(|p| p / MM).find(|p| p.x < c.x - 1.0).unwrap());
            assert!(centre.distance(c) < 1e-6 && (end_at.distance(centre) - r).abs() < 1e-6, "{w} mm: the lower arc moved to {centre}, r {}", end_at.distance(centre));
            assert!(end_at.distance(end) < 2e-3, "{w} mm: its end at {end_at}, live's {end}");
            let read = (sk.point(b).unwrap().x - sk.point(a).unwrap().x) / MM;
            assert!((read - level).abs() < 1e-6, "{w} mm: the distance reads {read}");
        }
    }
}

/// An unsized closed path, its lower line picked first, a new width typed (live2 hm1229-sk-closedstay A): the radii go with
/// the width, the lines keep their length, the first one stays; with no other dimension in the sketch everything scales
/// (hm1228-sk-slotclosedw2, 20 to 30).
#[test]
fn an_unsized_closed_path_scales_its_arcs_with_the_width() {
    let r = 13.9059;
    let (x0, x1, y) = (30.2902, 50.1165, -69.8051);
    for other in [true, false] {
        let mut pieces = vec![
            Piece::Line(v(x0, y), v(x1, y)),
            Piece::Arc { centre: v(x1, y + r), a: v(x1, y), b: v(x1, y + 2.0 * r), clockwise: false },
            Piece::Line(v(x1, y + 2.0 * r), v(x0, y + 2.0 * r)),
            Piece::Arc { centre: v(x0, y + r), a: v(x0, y + 2.0 * r), b: v(x0, y), clockwise: false },
        ];
        if other {
            pieces.push(Piece::Line(v(-100.0, 90.0), v(-60.0, 90.0)));
        }
        let (mut sk, ids) = draw(&pieces, true);
        if other {
            sk.add_constraint(ConstraintKind::Length { curve: ids[4], value: 40.0 * MM }).unwrap();
        }
        let ids = &ids[..4];
        let (curves, _) = sk.slot_chains(ids, 20.0 * MM).unwrap();
        let width = sk.constraints().find(|c| matches!(c.kind, ConstraintKind::Distance { .. })).unwrap().id;
        let (drawn, outlines) = (points(&sk, ids), points(&sk, &curves));
        for w in if other { vec![1.2, 0.3, 0.8, 4.0, 1.2, 30.0, 20.0] } else { vec![30.0, 20.0] } {
            sk.set_dimension_value(width, w * MM).unwrap();
            assert!(sk.scale_for_edit(width), "{w} mm");
            assert!(sk.solve_with(&sk.dimension_edit_options(width)).is_solved(), "{w} mm");
            let k = w / 20.0;
            let mid = v((x0 + x1) / 2.0, y + r) * MM;
            let want = |p: DVec2| if other { v(p.x / MM, y + (p.y / MM - y) * k) * MM } else { mid + (p - mid) * k };
            for (p, q) in points(&sk, ids).into_iter().zip(&drawn) {
                assert!(p.distance(want(*q)) < 1e-9, "other {other}, {w} mm: {} for {}", p / MM, want(*q) / MM);
            }
            for (p, q) in points(&sk, &curves).into_iter().zip(&outlines) {
                assert!(p.distance(want(*q)) < 1e-9, "other {other}, {w} mm, an outline: {} for {}", p / MM, want(*q) / MM);
            }
        }
    }
}

/// Live2 hm1228-sk-slotclosedw2 s199: the same with an arc picked first: the outer outline's lower line stays and the path
/// moves up. Ours kept the arcs' radii.
#[test]
fn an_unsized_closed_path_picked_by_an_arc_keeps_its_outlines_lower_line() {
    let r = 19.8263;
    let (x0, x1, c) = (-79.8562, -39.6531, 0.4129);
    let pieces = [
        Piece::Arc { centre: v(x0, c), a: v(x0, c + r), b: v(x0, c - r), clockwise: false },
        Piece::Line(v(x0, c - r), v(x1, c - r)),
        Piece::Arc { centre: v(x1, c), a: v(x1, c - r), b: v(x1, c + r), clockwise: false },
        Piece::Line(v(x1, c + r), v(x0, c + r)),
        Piece::Line(v(-100.0, 90.0), v(-60.0, 90.0)),
    ];
    let (mut sk, ids) = draw(&pieces, true);
    sk.add_constraint(ConstraintKind::Length { curve: ids[4], value: 40.0 * MM }).unwrap();
    let ids = &ids[..4];
    let (curves, _) = sk.slot_chains(ids, 20.0 * MM).unwrap();
    let width = sk.constraints().find(|c| matches!(c.kind, ConstraintKind::Distance { .. })).unwrap().id;
    let (drawn, outlines) = (points(&sk, ids), points(&sk, &curves));
    let low = c - r - 10.0;
    for w in [30.0, 20.0, 4.0, 20.0] {
        sk.set_dimension_value(width, w * MM).unwrap();
        assert!(sk.scale_for_edit(width), "{w} mm");
        assert!(sk.solve_with(&sk.dimension_edit_options(width)).is_solved(), "{w} mm");
        let want = |p: DVec2| v(p.x / MM, low + (p.y / MM - low) * w / 20.0) * MM;
        for (p, q) in points(&sk, ids).into_iter().chain(points(&sk, &curves)).zip(drawn.iter().chain(&outlines)) {
            assert!(p.distance(want(*q)) < 1e-9, "{w} mm: {} for {}", p / MM, want(*q) / MM);
        }
    }
}

/// The same path as the Line and arc tools draw it (each line Horizontal, each half circle's centre the midpoint of its
/// ends, no Tangent): it grows with its slot's width too (live2 hm1228-sk-slotclosedw2 s199), also with the first half
/// circle's ends Vertical (hm1230-sk-slotvar).
#[test]
fn a_drawn_unsized_closed_path_picked_by_an_arc_grows_with_its_slots_width() {
    let (x0, x1, c, r) = (-79.8562, -39.6531, 0.4129, 19.8263);
    let pieces = [
        Piece::Arc { centre: v(x1, c), a: v(x1, c - r), b: v(x1, c + r), clockwise: false },
        Piece::Line(v(x1, c + r), v(x0, c + r)),
        Piece::Arc { centre: v(x0, c), a: v(x0, c + r), b: v(x0, c - r), clockwise: false },
        Piece::Line(v(x0, c - r), v(x1, c - r)),
        Piece::Line(v(-100.0, 90.0), v(-60.0, 90.0)),
    ];
    for plumb in [false, true] {
        let (mut sk, ids) = draw(&pieces, false);
        sk.add_constraint(ConstraintKind::Length { curve: ids[4], value: 40.0 * MM }).unwrap();
        for line in [ids[1], ids[3]] {
            sk.add_constraint(ConstraintKind::Horizontal { a: line, b: None }).unwrap();
        }
        for arc in [ids[0], ids[2]] {
            let (point, (a, b)) = (sk.entity(arc).unwrap().center().unwrap(), sk.endpoints(arc).unwrap());
            sk.add_constraint(ConstraintKind::MidpointOf { point, a, b }).unwrap();
        }
        if plumb {
            let (a, b) = sk.endpoints(ids[0]).unwrap();
            sk.add_constraint(ConstraintKind::Vertical { a, b: Some(b) }).unwrap();
        }
        sk.slot_chains(&ids[..4], 20.0 * MM).unwrap();
        let width = sk.constraints().find(|c| matches!(c.kind, ConstraintKind::Distance { .. })).unwrap().id;
        sk.set_dimension_value(width, 30.0 * MM).unwrap();
        assert!(sk.scale_for_edit(width));
        assert!(sk.solve_with(&sk.dimension_edit_options(width)).is_solved());
        for (id, live) in [(ids[1], 45.07), (ids[3], -14.41)] {
            let (a, b) = sk.endpoints(id).unwrap();
            for y in [sk.point(a).unwrap().y / MM, sk.point(b).unwrap().y / MM] {
                assert!((y - live).abs() < 0.02, "line at {y}, live {live}");
            }
        }
    }
}

/// Live2 hm1228-sk-slotside, -slotside2, -slotside3: a slotted line that nothing holds in place, beside a sized one, its
/// width typed 20 to 6 mm and back: the side further left stays, of a level line the lower one; the line moves by half the change.
#[test]
fn a_free_lines_slot_keeps_its_left_side() {
    // From, to, where the line goes at 6 mm; the ones live drew with Horizontal or Vertical have it.
    let lines = [
        ((-119.8199, 45.0222), (-79.8199, 45.0222), (0.0, -7.0)),
        ((-59.8559, -19.964), (-99.8559, -19.964), (0.0, -7.0)),
        ((-29.7394, -69.8771), (-29.7394, -29.8771), (-7.0, 0.0)),
        ((25.0582, 75.1091), (25.0582, 35.1091), (-7.0, 0.0)),
        ((55.0154, -69.8483), (87.0154, -45.8483), (-4.2, 5.6)),
        ((129.2039, 29.0943), (97.2039, 5.0943), (-4.2, 5.6)),
    ];
    let slopes = [(8.35, (-1.0171, 6.9257)), (-7.91, (-0.963, -6.9334)), (-36.87, (-4.2, -5.6)), (-82.04, (-6.9325, -0.9696)), (82.09, (-6.9335, 0.963))];
    let sloped = slopes.map(|(angle, by): (f64, (f64, f64))| {
        let run = DVec2::from_angle(angle.to_radians()) * 40.0;
        ((10.0, 20.0), (10.0 + run.x, 20.0 + run.y), by)
    });
    for (from, to, by) in lines.into_iter().chain(sloped) {
        for held in [false, true] {
            let mut sk = Sketch::new();
            let beside = sk.add_line(v(-100.0, 150.0) * MM, v(-60.0, 150.0) * MM);
            sk.add_constraint(ConstraintKind::Length { curve: beside, value: 40.0 * MM }).unwrap();
            let line = sk.add_line(v(from.0, from.1) * MM, v(to.0, to.1) * MM);
            if from.1 == to.1 {
                sk.add_constraint(ConstraintKind::Horizontal { a: line, b: None }).unwrap();
            }
            if from.0 == to.0 {
                sk.add_constraint(ConstraintKind::Vertical { a: line, b: None }).unwrap();
            }
            sk.add_constraint(ConstraintKind::Length { curve: line, value: v(from.0, from.1).distance(v(to.0, to.1)) * MM }).unwrap();
            let ends = |sk: &Sketch, id| sk.endpoints(id).map(|(a, b)| [sk.point(a).unwrap() / MM, sk.point(b).unwrap() / MM]).unwrap();
            if held {
                let (start, _) = sk.endpoints(line).unwrap();
                sk.add_constraint(ConstraintKind::Fix { entity: start }).unwrap();
            }
            let (curves, caps) = sk.slot_chains(&[line], 20.0 * MM).unwrap();
            let width = sk.add_constraint(ConstraintKind::Diameter { curve: caps[0], value: 20.0 * MM }).unwrap();
            assert!(sk.solve().is_solved());
            let by = if held { DVec2::ZERO } else { DVec2::new(by.0, by.1) };
            for (w, by) in [(6.0, by), (20.0, DVec2::ZERO)] {
                sk.set_dimension_value(width, w * MM).unwrap();
                sk.scale_for_edit(width);
                assert!(sk.solve_with(&sk.dimension_edit_options(width)).is_solved(), "{from:?} at {w}");
                let want = [DVec2::new(from.0, from.1) + by, DVec2::new(to.0, to.1) + by];
                let at = ends(&sk, line);
                assert!((0..2).all(|i| at[i].distance(want[i]) < 1e-3), "{from:?} to {to:?} at {w} mm, held {held}: {at:?}, live's {want:?}");
                let across = (at[1] - at[0]).normalize().perp();
                let mut off: Vec<f64> = curves.iter().filter(|c| sk.kind(**c) == Some(EntityKind::Line)).map(|c| (ends(&sk, *c)[0] - at[0]).dot(across)).collect();
                off.sort_by(f64::total_cmp);
                assert!(off.len() == 2 && (off[0] + w / 2.0).abs() < 1e-6 && (off[1] - w / 2.0).abs() < 1e-6, "{from:?} at {w} mm: sides {off:?} off");
            }
        }
    }
}

/// Live2 hm1228-sk-slotpick: a slotted line with one end above the Origin (Vertical), its width typed 20 to 1.2 to 4 mm: the
/// line stays at every width. Ours went half the change up on the way to 4.
#[test]
fn a_line_with_an_end_above_the_origin_stays_in_its_slot() {
    let mut sk = Sketch::new();
    let beside = sk.add_line(v(-34.8697, 88.2545) * MM, v(5.1303, 88.2545) * MM);
    sk.add_constraint(ConstraintKind::Length { curve: beside, value: 40.0 * MM }).unwrap();
    let origin = sk.add_point(DVec2::ZERO);
    sk.add_constraint(ConstraintKind::Fix { entity: origin }).unwrap();
    let line = sk.add_line(v(-40.0, -44.75) * MM, v(0.0, -44.75) * MM);
    let (start, end) = sk.endpoints(line).unwrap();
    sk.add_constraint(ConstraintKind::Horizontal { a: line, b: None }).unwrap();
    sk.add_constraint(ConstraintKind::Vertical { a: end, b: Some(origin) }).unwrap();
    sk.add_constraint(ConstraintKind::Length { curve: line, value: 40.0 * MM }).unwrap();
    let (curves, caps) = sk.slot_chains(&[line], 20.0 * MM).unwrap();
    let width = sk.add_constraint(ConstraintKind::Diameter { curve: caps[0], value: 20.0 * MM }).unwrap();
    assert!(sk.solve().is_solved());
    for w in [1.2, 4.0, 20.0, 0.8, 30.0] {
        sk.set_dimension_value(width, w * MM).unwrap();
        sk.scale_for_edit(width);
        assert!(sk.solve_with(&sk.dimension_edit_options(width)).is_solved(), "{w} mm");
        let at = [start, end].map(|p| sk.point(p).unwrap() / MM);
        assert!(at[0].distance(v(-40.0, -44.75)) < 1e-6 && at[1].distance(v(0.0, -44.75)) < 1e-6, "{w} mm: {at:?}");
        let mut sides: Vec<f64> = curves.iter().filter(|c| sk.kind(**c) == Some(EntityKind::Line)).map(|c| sk.point(sk.endpoints(*c).unwrap().0).unwrap().y / MM).collect();
        sides.sort_by(f64::total_cmp);
        assert!(sides.len() == 2 && (sides[0] + 44.75 + w / 2.0).abs() < 1e-6 && (sides[1] + 44.75 - w / 2.0).abs() < 1e-6, "{w} mm: sides {sides:?}");
    }
}

/// Live2 hm1228-sk-slotturnsized s60, s190 and -slotbreak4 t2 s159: a radius typed on an arc on from a line whose length is
/// set: the arc's centre stays and the line moves along whole, upright, sloped and level. Ours kept the line.
#[test]
fn a_radius_typed_on_from_a_sized_line_keeps_its_centre() {
    let arc = |c: (f64, f64), a: (f64, f64), b: (f64, f64)| Piece::Arc { centre: v(c.0, c.1), a: v(a.0, a.1), b: v(b.0, b.1), clockwise: false };
    type Case = (&'static str, [Piece; 2], Option<bool>, DVec2);
    let cases: [Case; 3] = [
        ("upright", [Piece::Line(v(-39.8628, -4.9721), v(-39.8628, 15.0279)), arc((-55.1428, 15.0279), (-39.8628, 15.0279), (-54.8628, 30.3053))], Some(false), v(1.0, 0.0)),
        ("sloped", [Piece::Line(v(74.9982, 11.6045), v(60.8561, 25.7466)), arc((50.2546, 15.1451), (60.8561, 25.7466), (39.6531, 25.7466))], None, v(1.0, 1.0)),
        ("level", [Piece::Line(v(40.0296, -2.8906), v(60.0296, -2.8906)), arc((60.0296, 12.2545), (60.0296, -2.8906), (75.1747, 12.2545))], Some(true), v(0.0, -1.0)),
    ];
    for (what, pieces, level, out) in cases {
        let Piece::Arc { centre, a, .. } = pieces[1] else { unreachable!() };
        let Piece::Line(from, to) = pieces[0] else { unreachable!() };
        let mut all = pieces.to_vec();
        all.push(Piece::Line(v(-34.8697, 88.2545), v(5.1303, 88.2545)));
        let (mut sk, ids) = draw(&all, true);
        sk.add_constraint(ConstraintKind::Length { curve: ids[2], value: 40.0 * MM }).unwrap();
        match level {
            Some(true) => sk.add_constraint(ConstraintKind::Horizontal { a: ids[0], b: None }).map(|_| ()).unwrap(),
            Some(false) => sk.add_constraint(ConstraintKind::Vertical { a: ids[0], b: None }).map(|_| ()).unwrap(),
            None => {}
        }
        sk.add_constraint(ConstraintKind::Length { curve: ids[0], value: (to - from).length() * MM }).unwrap();
        let was = (a - centre).length();
        let radius = sk.add_constraint(ConstraintKind::Radius { curve: ids[1], value: was * MM }).unwrap();
        assert!(sk.solve().is_solved(), "{what}");
        for r in [15.0, 25.0] {
            sk.set_dimension_value(radius, r * MM).unwrap();
            assert!(sk.solve_with(&sk.dimension_edit_options(radius)).is_solved(), "{what} R {r}");
            let by = out.normalize() * (r - was);
            let (s, e) = sk.endpoints(ids[0]).unwrap();
            let Some(Geometry::Arc { center, .. }) = sk.entity(ids[1]).map(|e| e.geometry.clone()) else { unreachable!() };
            for (p, want) in [(center, centre), (s, from + by), (e, to + by)] {
                let at = sk.point(p).unwrap() / MM;
                assert!(at.distance(want) < 1e-2, "{what} R {r}: {at:.4?}, live {want:.4?}");
            }
        }
    }
}

/// Live2's free open paths, each slotted at 20 mm beside a sized line, then 1.2 and 4 mm: where each piece's ends come to.
/// An arc without a size gives way (hm1228-sk-slotbreak1 and -slotwhy: an upright line and an arc; -slotbreak3: one of them
/// sized; -slotfree2: an S, and a C with its joint level with the Origin; -slotorder, -slotpick2, -slotpick3: two arcs, the
/// upper picked first).
#[test]
fn a_free_open_path_moves_with_the_slots_width_as_live() {
    // Drawn from `a` to `b`; a clockwise arc runs counter-clockwise from `b`.
    let arc = |c: (f64, f64), a: (f64, f64), b: (f64, f64), clockwise: bool| {
        let (a, b) = if clockwise { (b, a) } else { (a, b) };
        Piece::Arc { centre: v(c.0, c.1), a: v(a.0, a.1), b: v(b.0, b.1), clockwise }
    };
    let line = |a: (f64, f64), b: (f64, f64)| Piece::Line(v(a.0, a.1), v(b.0, b.1));
    let upper = arc((-39.9279, -4.8189), (-9.9131, -4.8189), (-69.9427, -4.8189), false);
    let lower = arc((-42.3679, -4.8189), (-9.9131, -4.8189), (-36.6236, -36.7612), true);
    let cases = [
        ("line, arc", vec![line((-44.8845, -4.8189), (-44.8845, 15.0074)), arc((-60.0321, 15.0074), (-44.8845, 15.0074), (-59.7542, 30.1525), false)], false,
            vec![(1.2, vec![(-54.2845, -4.8189), (-54.2845, 15.0074), (-54.2845, 15.0074), (-59.9267, 20.7541)]), (4.0, vec![(-52.8845, -4.8189), (-52.8845, 15.0074), (-52.8845, 15.0074), (-59.9010, 22.1538)])]),
        ("sized line, arc", vec![line((-39.9279, -4.9926), (-39.9279, 15.0074)), arc((-55.0756, 15.0074), (-39.9279, 15.0074), (-54.7977, 30.1525), false)], false,
            vec![(1.2, vec![(-49.3279, -4.9926), (-49.3279, 15.0074), (-49.3279, 15.0074), (-54.9701, 20.7541)]), (4.0, vec![(-47.9279, -4.9926), (-47.9279, 15.0074), (-47.9279, 15.0074), (-54.9444, 22.1538)])]),
        ("line, sized arc", vec![line((75.1747, -4.8189), (75.1747, 15.0074)), arc((60.1747, 15.0074), (75.1747, 15.0074), (60.1747, 30.0074), false)], false,
            vec![(1.2, vec![(75.1747, -4.8189), (75.1747, 15.0074), (75.1747, 15.0074), (60.1747, 30.0074)])]),
        ("an S", vec![arc((-59.8575, 20.1017), (-44.8845, -5.9203), (-31.667, 30.4279), false), arc((2.0326, 42.772), (-31.667, 30.4279), (-20.9277, 70.3558), true)], false,
            vec![(1.2, vec![(-49.5726, 2.2272), (-40.4935, 27.1947), (-40.4935, 27.1947), (-29.7542, 67.1227)])]),
        ("a C", vec![arc((61.0942, -10.1694), (79.3052, -32.9061), (88.3922, 0.0), false), arc((44.5713, -16.3247), (88.3922, 0.0), (64.9862, 25.7466), false)], true,
            vec![(1.2, vec![(70.1871, -35.4646), (78.1792, 0.0), (78.1792, 0.0), (60.8825, 17.2897)])]),
        ("upper arc first", vec![upper, lower], false,
            vec![(1.2, vec![(-9.9131, -4.8189), (-69.9427, -4.8189), (-9.9131, -4.8189), (-28.8873, -27.5096)]), (4.0, vec![(-9.9131, -4.8189), (-69.9427, -4.8189), (-9.9131, -4.8189), (-30.0395, -28.8875)])]),
        ("lower arc first", vec![lower, upper], false,
            vec![(1.2, vec![(-9.9131, -4.8189), (-36.6236, -36.7612), (-9.9131, -4.8189), (-69.9427, -4.8189)])]),
        ("tilted arcs", vec![arc((-49.8411, -4.8189), (-21.7538, 5.3696), (-55.0648, 24.599), false), arc((-52.3299, -5.7217), (-21.7538, 5.3696), (-35.7975, -33.7322), true)], false,
            vec![(1.2, vec![(-21.7538, 5.3696), (-55.0648, 24.599), (-21.7538, 5.3696), (-31.7388, -22.4317)])]),
        ("tilted line, arc", vec![line((-36.6236, -2.0652), (-40.2033, 17.7611)), arc((-54.9705, 15.0948), (-40.2033, 17.7611), (-57.5513, 29.8771), false)], false,
            vec![(1.2, vec![(-36.6236, -2.0652), (-40.2033, 17.7611), (-40.2033, 17.7611), (-57.5513, 29.8771)])]),
        // (Live2 hm1230-sk-slotgrab: its centre is furthest left; hm1228-sk-slotfree, -slotbreak1: its end is.)
        ("a quarter arc", vec![arc((5.2320, 3.1667), (44.8845, 3.1667), (5.2320, 42.8193), false)], false,
            vec![(0.8, vec![(35.2845, 3.1667), (5.2320, 33.2193)])]),
        ("an arc past a quarter", vec![arc((-60.0321, 15.0074), (-44.9882, 15.1833), (-60.1345, 30.0518), false)], false,
            vec![(1.2, vec![(-44.9882, 15.1833), (-60.1345, 30.0518)]), (4.0, vec![(-44.9882, 15.1833), (-60.1345, 30.0518)])]),
    ];
    for (what, pieces, level, widths) in cases {
        let own = pieces.len();
        let mut pieces = pieces;
        pieces.push(line((-100.0, 90.0), (-60.0, 90.0)));
        let (mut sk, ids) = draw(&pieces, true);
        sk.add_constraint(ConstraintKind::Length { curve: ids[own], value: 40.0 * MM }).unwrap();
        if matches!(what, "line, arc" | "sized line, arc" | "line, sized arc") {
            sk.add_constraint(ConstraintKind::Vertical { a: ids[0], b: None }).unwrap();
        }
        if what == "sized line, arc" {
            sk.add_constraint(ConstraintKind::Length { curve: ids[0], value: 20.0 * MM }).unwrap();
        }
        if what == "line, sized arc" {
            sk.add_constraint(ConstraintKind::Radius { curve: ids[1], value: 15.0 * MM }).unwrap();
        }
        if level {
            let origin = sk.use_external_point(DVec2::ZERO);
            let joint = sk.endpoints(ids[0]).unwrap();
            let joint = [joint.0, joint.1].into_iter().find(|p| sk.point(*p).unwrap().y.abs() < 1e-7).unwrap();
            sk.add_constraint(ConstraintKind::Horizontal { a: joint, b: Some(origin) }).unwrap();
        }
        assert!(sk.solve().is_solved(), "{what}");
        let ids = &ids[..own];
        let (_, caps) = sk.slot_chains(ids, 20.0 * MM).unwrap();
        let width = sk.add_constraint(ConstraintKind::Diameter { curve: caps[0], value: 20.0 * MM }).unwrap();
        let drawn = pieces[..own].iter().flat_map(|p| match *p {
            Piece::Arc { a, b, clockwise: true, .. } => [(b.x, b.y), (a.x, a.y)],
            Piece::Line(a, b) | Piece::Arc { a, b, .. } => [(a.x, a.y), (b.x, b.y)],
        });
        let back = (20.0, drawn.collect::<Vec<_>>());
        for (w, want) in widths.iter().chain([&back]) {
            sk.set_dimension_value(width, w * MM).unwrap();
            sk.scale_for_edit(width);
            assert!(sk.solve_with(&sk.dimension_edit_options(width)).is_solved(), "{what} at {w}");
            let ends = ids.iter().zip(&pieces).flat_map(|(id, piece)| {
                let (a, b) = sk.endpoints(*id).unwrap();
                let (a, b) = (sk.point(a).unwrap() / MM, sk.point(b).unwrap() / MM);
                if matches!(piece, Piece::Arc { clockwise: true, .. }) { [b, a] } else { [a, b] }
            });
            for (at, to) in ends.zip(want) {
                assert!(at.distance(v(to.0, to.1)) < 2e-3, "{what} at {w} mm: an end at {at}, live's at {to:?}");
            }
        }
    }
}

/// Live2's open paths beside a sized line, slotted at 20 mm and given a narrower width: the side that reaches furthest left
/// (then lowest) stays. A line's takes the path with it (hm1231-sk-slotup-novert, -right, -arcfirst, -norad; hm1230-sk-slotties
/// free, and plumb: its start is above the Origin and stays); an arc's, or the path itself, leaves it (-slotup-mirout), as a
/// line does that is level with the Origin (-slotlevel) or has an end that is (-slotties mirror).
#[test]
fn a_slots_furthest_left_side_stays_at_a_new_width() {
    let arc = |c: (f64, f64), a: (f64, f64), b: (f64, f64), clockwise: bool| {
        let (a, b) = if clockwise { (b, a) } else { (a, b) };
        Piece::Arc { centre: v(c.0, c.1), a: v(a.0, a.1), b: v(b.0, b.1), clockwise }
    };
    let line = |a: (f64, f64), b: (f64, f64)| Piece::Line(v(a.0, a.1), v(b.0, b.1));
    let level_line = line((-72.6792, 50.1673), (-32.6792, 50.1673));
    let up_arc = arc((-32.6792, 70.1673), (-32.6792, 50.1673), (-12.6792, 70.1673), false);
    // What is tied to the Origin: a piece's start, its end, above it or level with it.
    enum Tie {
        None,
        Above(usize, bool),
        Level(usize, bool),
    }
    // The path, which pieces are sized, which line is level or upright, the tie; the narrower width and the path's points there.
    type Case = (&'static str, Vec<Piece>, Vec<usize>, Option<(usize, bool)>, Tie, f64, Vec<(f64, f64)>);
    let cases: Vec<Case> = vec![
        ("line, arc", vec![level_line, up_arc], vec![0, 1], Some((0, true)), Tie::None, 6.0, vec![(-72.6792, 43.1673), (-32.6792, 43.1673), (-32.6792, 43.1673), (-12.6792, 63.1673)]),
        ("arc, line", vec![up_arc, level_line], vec![0, 1], Some((1, true)), Tie::None, 6.0, vec![(-32.6792, 43.1673), (-12.6792, 63.1673), (-72.6792, 43.1673), (-32.6792, 43.1673)]),
        ("an arc without a size", vec![line((-59.8621, 50.3448), (-19.8621, 50.3448)), arc((-19.8621, 70.2069), (-19.8621, 50.3448), (0.0, 70.2069), false)], vec![0], Some((0, true)), Tie::Above(1, true), 6.0,
            vec![(-59.8621, 43.3448), (-19.8621, 43.3448), (-19.8621, 43.3448), (0.0, 63.2069)]),
        ("line, arc, line", vec![line((110.1461, 5.0943), (110.1461, 27.1235)), arc((95.001, 27.1235), (110.1461, 27.1235), (95.001, 42.2686), false), line((95.001, 42.2686), (75.1747, 42.2686))], vec![], None, Tie::None, 1.2,
            vec![(110.1461, -4.3057), (110.1461, 17.7235), (110.1461, 17.7235), (95.001, 32.8686), (95.001, 32.8686), (75.1747, 32.8686)]),
        ("its start above the Origin", vec![line((0.0, 10.0508), (0.0, 32.08)), arc((-15.1476, 32.08), (0.0, 32.08), (-14.8697, 47.2251), false), line((-14.8697, 47.2251), (-34.9646, 47.5939))], vec![], Some((0, false)), Tie::Above(0, false), 1.2,
            vec![(0.0, 10.0508), (0.0, 22.6785), (0.0, 22.6785), (-14.8697, 37.8235), (-14.8697, 37.8235), (-35.1371, 38.1955)]),
        ("the arc left of the line", vec![line((20.2914, 50.1673), (60.2914, 50.1673)), arc((20.2914, 70.1673), (20.2914, 50.1673), (0.2914, 70.1673), true)], vec![0, 1], Some((0, true)), Tie::None, 6.0,
            vec![(20.2914, 50.1673), (60.2914, 50.1673), (20.2914, 50.1673), (0.2914, 70.1673)]),
        ("level with the Origin", vec![line((-74.8993, 0.0), (-54.7977, 0.0)), arc((-54.7977, 14.8703), (-54.7977, 0.0), (-39.9279, 15.0074), false)], vec![], Some((0, true)), Tie::Level(0, false), 1.2,
            vec![(-74.8993, 0.0), (-54.7977, 0.0), (-54.7977, 0.0), (-39.9279, 15.0074)]),
        ("its start level with the Origin", vec![line((-109.8707, 0.0), (-109.8707, 22.1669)), arc((-94.9985, 22.1669), (-109.8707, 22.1669), (-94.7256, 37.0366), true), line((-94.7256, 37.0366), (-74.906, 36.6729))], vec![], Some((0, false)), Tie::Level(0, false), 1.2,
            vec![(-109.8707, 0.0), (-109.8707, 22.1669), (-109.8707, 22.1669), (-94.7256, 37.0366), (-94.7256, 37.0366), (-74.906, 36.6729)]),
    ];
    for (what, pieces, sized, level, tie, narrow, want) in cases {
        let own = pieces.len();
        let mut all = pieces.clone();
        all.push(line((-100.0, 190.0), (-60.0, 190.0)));
        let (mut sk, ids) = draw(&all, true);
        sk.add_constraint(ConstraintKind::Length { curve: ids[own], value: 40.0 * MM }).unwrap();
        match level {
            Some((i, true)) => drop(sk.add_constraint(ConstraintKind::Horizontal { a: ids[i], b: None }).unwrap()),
            Some((i, false)) => drop(sk.add_constraint(ConstraintKind::Vertical { a: ids[i], b: None }).unwrap()),
            None => {}
        }
        for i in sized {
            let kind = match pieces[i] {
                Piece::Line(a, b) => ConstraintKind::Length { curve: ids[i], value: a.distance(b) * MM },
                Piece::Arc { centre, a, .. } => ConstraintKind::Radius { curve: ids[i], value: a.distance(centre) * MM },
            };
            sk.add_constraint(kind).unwrap();
        }
        let origin = sk.use_external_point(DVec2::ZERO);
        let end = |sk: &Sketch, i: usize, last: bool| sk.endpoints(ids[i]).map(|(a, b)| if last { b } else { a }).unwrap();
        match tie {
            Tie::Above(i, last) => drop(sk.add_constraint(ConstraintKind::Vertical { a: end(&sk, i, last), b: Some(origin) }).unwrap()),
            Tie::Level(i, last) => drop(sk.add_constraint(ConstraintKind::Horizontal { a: end(&sk, i, last), b: Some(origin) }).unwrap()),
            Tie::None => {}
        }
        assert!(sk.solve().is_solved(), "{what}");
        let ids = &ids[..own];
        let (_, caps) = sk.slot_chains(ids, 20.0 * MM).unwrap();
        let width = sk.add_constraint(ConstraintKind::Diameter { curve: caps[0], value: 20.0 * MM }).unwrap();
        let drawn: Vec<(f64, f64)> = pieces.iter().flat_map(|p| match *p {
            Piece::Arc { a, b, clockwise: true, .. } => [(b.x, b.y), (a.x, a.y)],
            Piece::Line(a, b) | Piece::Arc { a, b, .. } => [(a.x, a.y), (b.x, b.y)],
        }).collect();
        for (w, want) in [(narrow, &want), (20.0, &drawn)] {
            sk.set_dimension_value(width, w * MM).unwrap();
            sk.scale_for_edit(width);
            assert!(sk.solve_with(&sk.dimension_edit_options(width)).is_solved(), "{what} at {w}");
            let at: Vec<DVec2> = ids.iter().zip(&pieces).flat_map(|(id, piece)| {
                let (a, b) = sk.endpoints(*id).unwrap();
                let (a, b) = (sk.point(a).unwrap() / MM, sk.point(b).unwrap() / MM);
                if matches!(piece, Piece::Arc { clockwise: true, .. }) { [b, a] } else { [a, b] }
            }).collect();
            for (at, to) in at.iter().zip(want) {
                assert!(at.distance(v(to.0, to.1)) < 2e-3, "{what} at {w} mm: an end at {at:.4}, live's at {to:?}; all {at:.3?}");
            }
        }
    }
}

/// Live2 hm1228-sk-slotorder and -slotbreak2 (a radius typed on an arc joined to one of 30: the typed arc's centre stays,
/// the other moves along whole), -slotbreak3 (a length typed on an upright standing free on an arc: the arc stays; a radius
/// typed on an arc beside a vertical line: the line stays).
#[test]
fn a_size_typed_beside_an_arc_moves_what_live_moves() {
    let arc = |c: (f64, f64), a: (f64, f64), b: (f64, f64)| Piece::Arc { centre: v(c.0, c.1), a: v(a.0, a.1), b: v(b.0, b.1), clockwise: false };
    let sized = arc((75.1747, -4.8189), (105.1747, -4.8189), (45.1747, -4.8189));
    let below = arc((72.7742, -4.8189), (78.2037, -36.7612), (105.1747, -4.8189));
    let upright = |x: f64, low: f64| Piece::Line(v(x, low), v(x, 15.0074));
    // The pieces, whether the first has a radius of 30, the piece a size is typed on, the size, the points after it.
    type Case = (&'static str, Vec<Piece>, bool, usize, f64, Vec<(f64, f64)>);
    let cases: Vec<Case> = vec![
        ("slotorder", vec![sized, below], true, 1, 32.5, vec![(105.2742, -4.8189), (45.2742, -4.8189), (78.2204, -36.8593), (105.2742, -4.8189)]),
        ("slotbreak2", vec![sized, arc((72.7441, -4.8189), (105.1747, -4.8189), (43.7831, 9.7755))], true, 1, 32.5,
            vec![(105.2441, -4.8189), (45.2441, -4.8189), (105.2441, -4.8189), (43.721, 9.8067)]),
        ("slotbreak3, the line", vec![upright(-39.9279, -4.8189), arc((-55.0756, 15.0074), (-39.9279, 15.0074), (-54.7977, 30.1525))], false, 0, 20.0,
            vec![(-39.9279, -4.9926), (-39.9279, 15.0074), (-39.9279, 15.0074), (-54.7977, 30.1525)]),
        ("slotbreak3, the arc", vec![upright(75.1747, -4.8189), arc((60.0296, 15.0074), (75.1747, 15.0074), (60.0296, 30.1525))], false, 1, 15.0,
            vec![(75.1747, -4.8189), (75.1747, 15.0074), (75.1747, 15.0074), (60.1747, 30.0074)]),
    ];
    for (what, mut pieces, first_sized, typed, size, want) in cases {
        let own = pieces.len();
        pieces.push(Piece::Line(v(-34.8697, 88.2545), v(5.1303, 88.2545)));
        let (mut sk, ids) = draw(&pieces, true);
        sk.add_constraint(ConstraintKind::Length { curve: ids[own], value: 40.0 * MM }).unwrap();
        if first_sized {
            sk.add_constraint(ConstraintKind::Radius { curve: ids[0], value: 30.0 * MM }).unwrap();
        } else {
            sk.add_constraint(ConstraintKind::Vertical { a: ids[0], b: None }).unwrap();
        }
        let kind = match pieces[typed] {
            Piece::Line(a, b) => ConstraintKind::Length { curve: ids[typed], value: (b - a).length() * MM },
            Piece::Arc { centre, a, .. } => ConstraintKind::Radius { curve: ids[typed], value: (a - centre).length() * MM },
        };
        let d = sk.add_constraint(kind).unwrap();
        assert!(sk.solve().is_solved(), "{what}");
        sk.set_dimension_value(d, size * MM).unwrap();
        assert!(sk.solve_with(&sk.dimension_edit_options(d)).is_solved(), "{what}");
        let at: Vec<DVec2> = ids[..own].iter().flat_map(|c| <[EntityId; 2]>::from(sk.endpoints(*c).unwrap())).map(|p| sk.point(p).unwrap() / MM).collect();
        for (p, w) in at.iter().zip(&want) {
            assert!((*p - v(w.0, w.1)).length() < 1e-3, "{what}: {at:.4?}, live {want:?}");
        }
    }
}

/// Four lines round a plate of 60 x 40, the last ending 12 short of the first: a gap narrower than the slot
/// (live2 hm1230-sk-slotloopgap).
const GAP_LOOP: [(f64, f64); 5] = [(0.0, 0.0), (60.0, 0.0), (60.0, 40.0), (0.0, 40.0), (0.0, 12.0)];

/// That chain with a slot of 20 and its Ø; `lengths`: the lines' lengths are given too.
fn gap_loop(pick: [usize; 4], lengths: bool) -> (Sketch, Vec<EntityId>, ConstraintId) {
    let lines: Vec<Piece> = GAP_LOOP.windows(2).map(|w| Piece::Line(v(w[0].0, w[0].1), v(w[1].0, w[1].1))).collect();
    let (mut sk, ids) = draw(&lines, false);
    for (i, a) in ids.iter().copied().enumerate() {
        sk.add_constraint(if i % 2 == 0 { ConstraintKind::Horizontal { a, b: None } } else { ConstraintKind::Vertical { a, b: None } }).unwrap();
        if lengths {
            let value = sk.curve(a).unwrap().length();
            sk.add_constraint(ConstraintKind::Length { curve: a, value }).unwrap();
        }
    }
    assert!(sk.solve().is_solved());
    let (curves, caps) = sk.slot_chains(&pick.map(|i| ids[i]), 20.0 * MM).unwrap();
    assert_eq!(curves.len(), 14, "picked {pick:?}: four outer and four inner sides, three corners, a cap and the other cap's two ends");
    let width = sk.add_constraint(ConstraintKind::Diameter { curve: caps[0], value: 20.0 * MM }).unwrap();
    assert!(sk.solve().is_solved());
    (sk, ids, width)
}

/// Every line of the chain has a side on either hand, half the width away; with the gap closed by the slot, the plate inside
/// the inner ones is no part of the frame.
fn check_gap_loop(sk: &Sketch, ids: &[EntityId], width: f64, what: &str) {
    let ends = |id: EntityId| <[EntityId; 2]>::from(sk.endpoints(id).unwrap()).map(|p| sk.point(p).unwrap() / MM);
    let lines: Vec<[DVec2; 2]> = sk.entities().filter(|e| e.kind() == EntityKind::Line && !ids.contains(&e.id)).map(|e| ends(e.id)).collect();
    assert_eq!(lines.len(), 8, "{what}: the sides");
    for id in ids {
        let [a, b] = ends(*id);
        let left = (b - a).normalize().perp();
        for side in [1.0, -1.0] {
            let on = |p: DVec2| ((p - a).dot(left) - side * width / 2.0).abs() < 1e-6;
            assert_eq!(lines.iter().filter(|l| l.iter().all(|p| on(*p))).count(), 1, "{what}: {a}..{b} has its side on hand {side}");
        }
    }
    let ([a, _], [c, _], [_, last]) = (ends(ids[0]), ends(ids[2]), ends(ids[3]));
    if a.distance(last) > width - 1e-6 {
        return;
    }
    let middle = (a + c) / 2.0;
    let regions = sk.regions();
    let inside = regions.iter().find(|r| r.contains(middle * MM)).unwrap_or_else(|| panic!("{what}: nothing closed round the middle"));
    let size = (c - a).abs() - DVec2::splat(width);
    assert!((inside.area() / (MM * MM) - size.x * size.y).abs() < 0.05 * size.x * size.y, "{what}: the plate inside is {} mm2", inside.area() / (MM * MM));
}

/// The same, and the caps are cut where live cuts them (hm1231-sk-slotloopfix2 at 20, -slotloop14 at 14).
fn check_gap_loop_and_caps(sk: &Sketch, ids: &[EntityId], width: f64, what: &str) {
    check_gap_loop(sk, ids, width, what);
    let ends = |id: EntityId| <[EntityId; 2]>::from(sk.endpoints(id).unwrap()).map(|p| sk.point(p).unwrap() / MM);
    let (first, last) = (ends(ids[0])[0], ends(ids[3])[1]);
    let (gap, r) = (last.y - first.y, width / 2.0);
    if gap > width - 1e-6 {
        return;
    }
    let caps_cross = first + v(-(r * r - gap * gap / 4.0).sqrt(), gap / 2.0);
    let cap_meets_side = first + v((r * r - (gap - r).powi(2)).sqrt(), r);
    let slot = sk.entities().filter(|e| matches!(e.kind(), EntityKind::Line | EntityKind::Arc) && !ids.contains(&e.id));
    let slot_ends: Vec<DVec2> = slot.flat_map(|e| ends(e.id)).collect();
    for cut in [caps_cross, cap_meets_side] {
        assert_eq!(slot_ends.iter().filter(|p| p.distance(cut) < 1e-4).count(), 2, "{what}: two curves end at {cut}, where a cap is cut");
    }
}

fn resize_gap_loop(sk: &mut Sketch, ids: &[EntityId], width: ConstraintId, what: &str, check: fn(&Sketch, &[EntityId], f64, &str)) {
    for w in [6.0, 8.0, 20.0, 12.0, 16.0, 20.0] {
        sk.set_dimension_value(width, w * MM).unwrap();
        sk.scale_for_edit(width);
        assert!(sk.solve_with(&sk.dimension_edit_options(width)).is_solved(), "{what} at {w}");
        check(sk, ids, w, &format!("{what} at {w}"));
    }
}

#[test]
fn a_slot_wider_than_its_chains_gap_keeps_its_inner_wall() {
    for lengths in [false, true] {
        for pick in [[0, 1, 2, 3], [3, 2, 1, 0], [1, 3, 0, 2]] {
            let what = format!("picked {pick:?}, lengths {lengths}");
            let (mut sk, ids, width) = gap_loop(pick, lengths);
            check_gap_loop_and_caps(&sk, &ids, 20.0, &what);
            resize_gap_loop(&mut sk, &ids, width, &what, check_gap_loop_and_caps);
        }
    }
}

/// The same slot as 0.4.124 saved it, its caps whole, with the lines' lengths free and given.
#[test]
fn a_saved_slot_wider_than_its_chains_gap_keeps_its_inner_wall() {
    for (what, saved) in [("free", include_str!("fixtures/slot_gap_free_0124.json")), ("lengths given", include_str!("fixtures/slot_gap_lengths_0124.json"))] {
        let mut sk: Sketch = serde_json::from_str(saved).unwrap();
        let ids: Vec<EntityId> = sk.entities().filter(|e| e.kind() == EntityKind::Line).map(|e| e.id).take(4).collect();
        let width = sk.constraints().find(|c| matches!(c.kind, ConstraintKind::Diameter { .. })).unwrap().id;
        check_gap_loop(&sk, &ids, 20.0, what);
        resize_gap_loop(&mut sk, &ids, width, what, check_gap_loop);
    }
}

/// The saved slot with the lengths of three of its lines given afterwards, and not where they were drawn: at 6 its left side
/// stays left of the path, so the plate inside is whole at 20 again.
#[test]
fn a_saved_slots_side_stays_on_its_side_of_the_path() {
    let mut sk: Sketch = serde_json::from_str(include_str!("fixtures/slot_gap_drawn_0124.json")).unwrap();
    let ids: Vec<EntityId> = sk.entities().filter(|e| e.kind() == EntityKind::Line).map(|e| e.id).take(4).collect();
    for (i, length) in [(0, 60.0), (1, 40.0), (3, 28.0)] {
        let given = sk.add_constraint(ConstraintKind::Length { curve: ids[i], value: length * MM }).unwrap();
        sk.scale_for_edit(given);
        assert!(sk.solve_with(&sk.dimension_edit_options(given)).is_solved(), "line {i}");
    }
    let width = sk.constraints().find(|c| matches!(c.kind, ConstraintKind::Diameter { .. })).unwrap().id;
    check_gap_loop(&sk, &ids, 20.0, "lengths given");
    resize_gap_loop(&mut sk, &ids, width, "lengths given", check_gap_loop);
}

/// A U whose 12 wide middle the slot of 20 covers whole: a plate, with no hole left in it.
#[test]
fn a_slot_wider_than_its_us_middle_is_a_full_plate() {
    let u = [(0.0, 40.0), (0.0, 0.0), (12.0, 0.0), (12.0, 40.0)];
    let lines: Vec<Piece> = u.windows(2).map(|w| Piece::Line(v(w[0].0, w[0].1), v(w[1].0, w[1].1))).collect();
    let (mut sk, ids) = draw(&lines, false);
    let (_, caps) = sk.slot_chains(&ids, 20.0 * MM).unwrap();
    sk.add_constraint(ConstraintKind::Diameter { curve: caps[0], value: 20.0 * MM }).unwrap();
    assert!(sk.solve().is_solved());
    let [whole] = &sk.regions()[..] else { panic!("{} regions", sk.regions().len()) };
    assert!(whole.contains(v(6.0, 20.0) * MM) && whole.contains(v(0.0, 20.0) * MM), "the middle is filled");
}

/// The two caps of a loop with given lengths cross at 20 and can't at 6: each is whole there, and cut again at 20. All of the
/// slot stays held, every end of it on one other.
#[test]
fn caps_that_cannot_cross_are_whole_until_they_do_again() {
    let arc_last = [Piece::Line(v(0.0, 0.0), v(60.0, 0.0)), Piece::Line(v(60.0, 0.0), v(60.0, 40.0)), Piece::Line(v(60.0, 40.0), v(28.0, 40.0)), Piece::Arc { centre: v(28.0, 12.0), a: v(28.0, 40.0), b: v(0.0, 12.0), clockwise: false }];
    let lines: Vec<Piece> = GAP_LOOP.windows(2).map(|w| Piece::Line(v(w[0].0, w[0].1), v(w[1].0, w[1].1))).collect();
    for (what, path) in [("lines", &lines[..]), ("an arc last", &arc_last[..])] {
        for back in [false, true] {
            let what = format!("{what}, picked back: {back}");
            let (mut sk, ids) = draw(path, false);
            for (i, a) in ids.iter().copied().enumerate() {
                let value = sk.curve(a).unwrap().length();
                match sk.kind(a) {
                    Some(EntityKind::Line) => {
                        sk.add_constraint(if i % 2 == 0 { ConstraintKind::Horizontal { a, b: None } } else { ConstraintKind::Vertical { a, b: None } }).unwrap();
                        sk.add_constraint(ConstraintKind::Length { curve: a, value }).unwrap();
                    }
                    _ => {
                        sk.add_constraint(ConstraintKind::Tangent { a: ids[i - 1], b: a }).unwrap();
                        sk.add_constraint(ConstraintKind::Radius { curve: a, value: 28.0 * MM }).unwrap();
                    }
                }
            }
            sk.add_constraint(ConstraintKind::Fix { entity: sk.endpoints(ids[0]).unwrap().0 }).unwrap();
            let picked: Vec<EntityId> = if back { ids.iter().rev().copied().collect() } else { ids.clone() };
            let (curves, caps) = sk.slot_chains(&picked, 20.0 * MM).unwrap();
            let width = sk.add_constraint(ConstraintKind::Diameter { curve: caps[0], value: 20.0 * MM }).unwrap();
            let first = sk.solve();
            assert!(first.is_solved(), "{what}");
            let drawn = |sk: &Sketch| curves.iter().map(|c| <[EntityId; 2]>::from(sk.endpoints(*c).unwrap()).map(|p| sk.point(p).unwrap() / MM)).collect::<Vec<_>>();
            let (at_20, ties) = (drawn(&sk), sk.constraints().count());
            for w in [6.0, 9.0, 20.0, 11.9, 12.1, 20.0] {
                sk.set_dimension_value(width, w * MM).unwrap();
                sk.scale_for_edit(width);
                let report = sk.solve_with(&sk.dimension_edit_options(width));
                assert!(report.is_solved(), "{what} at {w}");
                // (Where the halves of a cap round an arc's end meet is free.)
                let loose = usize::from(w < 12.0 && sk.kind(ids[3]) == Some(EntityKind::Arc));
                assert_eq!(report.dof, first.dof.map(|d| d + loose), "{what} at {w}: what is left free");
                let ends: Vec<DVec2> = drawn(&sk).concat();
                for e in &ends {
                    assert_eq!(ends.iter().filter(|f| f.distance(*e) < 1e-4).count(), 2, "{what} at {w}: ends at {e}");
                }
                if w == 20.0 {
                    assert_eq!(sk.constraints().count(), ties, "{what}");
                    for (now, then) in drawn(&sk).concat().iter().zip(at_20.concat()) {
                        assert!(now.distance(then) < 1e-4, "{what}: {now} was {then}");
                    }
                }
            }
        }
    }
}

/// SKETCH-SLOT-END-TIED-TO-OWN-CORNER: what a dragged end or corner is never tied to, for every kind of slot; the copies the
/// Offset tool makes on both sides aren't one, nor is a line beside the slot.
#[test]
fn a_slot_is_its_path_its_sides_and_its_caps() {
    let with_points = |sk: &Sketch, curves: &[EntityId]| curves.iter().flat_map(|c| sk.entity(*c).unwrap().point_refs().into_iter().chain([*c])).collect::<std::collections::BTreeSet<_>>();
    let line = |ax, ay, bx, by| Piece::Line(v(ax, ay), v(bx, by));
    let bent = Piece::Arc { centre: v(40.0, 10.0), a: v(40.0, 0.0), b: v(50.0, 10.0), clockwise: false };
    let triangle = [line(0.0, 0.0, 60.0, 0.0), line(60.0, 0.0, 30.0, 50.0), line(30.0, 50.0, 0.0, 0.0)];
    let spline = || {
        let mut sk = Sketch::new();
        let id = sk.add_fit_spline(&[v(0.0, 0.0), v(0.03, 0.02), v(0.06, 0.0)]).unwrap();
        (sk, vec![id])
    };
    let paths = [
        ("a line", draw(&[line(0.0, 0.0, 40.0, 0.0)], false)),
        ("an arc", draw(&[bent], false)),
        ("two lines", draw(&[line(0.0, 0.0, 40.0, 0.0), line(40.0, 0.0, 60.0, 30.0)], false)),
        ("a line and an arc", draw(&[line(0.0, 0.0, 40.0, 0.0), bent], true)),
        ("a spline", spline()),
        ("a triangle", draw(&triangle, false)),
    ];
    for (what, (mut sk, path)) in paths {
        let beside = sk.add_line(v(0.0, -0.05), v(0.04, -0.05));
        let (curves, _) = sk.slot_chains(&path, 4.0 * MM).unwrap();
        let own = with_points(&sk, &[path.clone(), curves].concat());
        for p in own.iter().filter(|e| sk.kind(**e) == Some(EntityKind::Point)) {
            assert_eq!(sk.own_slots(*p), own, "{what}");
        }
        assert!(with_points(&sk, &[beside]).iter().all(|p| sk.own_slots(*p).is_empty()), "{what}");
    }
    let (mut sk, path) = draw(&triangle, false);
    let copies = [2.0, -2.0].map(|d| sk.offset(&path, d * MM).unwrap().created);
    assert!(with_points(&sk, &path).iter().all(|p| sk.own_slots(*p).is_empty()), "two offsets: {copies:?}");
}
