//! An offset chain whose copies have points of their own, as an imported one's (live2 01-02, chainarca; the take's made-up sizes).
use noshape_sketch::*;
use ConstraintKind::*;

const MM: f64 = 1e-3;

fn v(x: f64, y: f64) -> DVec2 {
    DVec2::new(x, y) * MM
}

/// A line up from a fixed point and an arc of 12 on it, both offset by 5 outwards, the ends free: the sketch, the arcs' centres,
/// the offset and the arc's radius.
fn chain(arc_first: bool, length: bool, level: bool) -> (Sketch, [EntityId; 2], [ConstraintId; 2]) {
    let mut sk = Sketch::new();
    let [a, b, c, d] = [(0.0, 0.0), (0.0, 29.0), (12.0, 29.0), (12.0, 41.0)].map(|(x, y)| sk.add_point(v(x, y)));
    let [a2, b2, c2, d2] = [(-5.0, 0.0), (-5.0, 29.0), (12.0, 29.0), (12.0, 46.0)].map(|(x, y)| sk.add_point(v(x, y)));
    let (line, line2) = (sk.add_line_between(a, b).unwrap(), sk.add_line_between(a2, b2).unwrap());
    let (arc, arc2) = (sk.add_arc_between(c, d, b).unwrap(), sk.add_arc_between(c2, d2, b2).unwrap());
    let (from, to, mode) = if arc_first { (arc, arc2, DistanceMode::Minimum) } else { (line, line2, DistanceMode::Center) };
    let pair = |source, copy| OffsetPair { source, copy, master_source: from, master_copy: to, side: 1.0 };
    for kind in [Fix { entity: a }, Vertical { a: line, b: None }, Tangent { a: line, b: arc }, pair(line, line2), pair(arc, arc2)] {
        sk.add_constraint(kind).unwrap();
    }
    let offset = sk.add_constraint(Distance { a: from, b: to, value: 5.0 * MM, mode }).unwrap();
    let radius = sk.add_constraint(Radius { curve: arc, value: 12.0 * MM }).unwrap();
    if length {
        sk.add_constraint(Length { curve: line, value: 29.0 * MM }).unwrap();
    }
    if level {
        let (o, top) = (sk.add_point(v(0.0, 0.0)), sk.add_line(v(-9.0, 46.0), v(20.0, 46.0)));
        for kind in [Fix { entity: o }, Horizontal { a: top, b: None }, Tangent { a: top, b: arc2 }, Distance { a: o, b: top, value: 46.0 * MM, mode: DistanceMode::Center }] {
            sk.add_constraint(kind).unwrap();
        }
    }
    (sk, [c, c2], [offset, radius])
}

#[test]
fn an_offset_arc_keeps_its_sources_centre() {
    let mut off = vec![];
    for arc_first in [false, true] {
        for (length, level) in [(true, false), (false, true)] {
            for (which, to, x) in [(0, 7.0, 12.0), (1, 16.0, 16.0)] {
                let (mut sk, centers, sizes) = chain(arc_first, length, level);
                let drawn = sk.solve().status;
                sk.set_dimension_value(sizes[which], to * MM).unwrap();
                let now = sk.solve_with(&SolveOptions { constructive: true, ..Default::default() }).status;
                let y = if length { 29.0 } else { 46.0 - 5.0 - 12.0 - (to - [5.0, 12.0][which]) };
                let at = centers.map(|e| sk.point(e).unwrap());
                if drawn != SolveStatus::Solved || now != SolveStatus::Solved || at.iter().any(|p| p.distance(v(x, y)) > 1e-5 * MM) {
                    off.push(format!("arc first {arc_first}, length {length}, {which} to {to}: {now:?}, centres {:.4} {:.4}, not ({x}, {y})", at[0] / MM, at[1] / MM));
                }
            }
        }
    }
    assert!(off.is_empty(), "{}", off.join("\n"));
}

#[test]
fn a_size_only_its_own_centre_could_meet_is_one_too_many() {
    let (mut sk, centers, sizes) = chain(false, true, true);
    sk.solve();
    sk.set_dimension_value(sizes[0], 7.0 * MM).unwrap();
    assert!(!sk.solve_with(&SolveOptions { constructive: true, ..Default::default() }).is_solved());
    assert!(centers.iter().all(|e| sk.point(*e).unwrap().distance(v(12.0, 29.0)) < 1e-5 * MM));
}
