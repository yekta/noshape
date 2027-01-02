//! A C rail whose sizes all change: the side without a length keeps its own, so the sized one takes the change, and held nowhere
//! the rail keeps its lowest corner (live 01-02, behaviours.md "A rail whose inner lip lines would cross").
use noshape_sketch::*;
type K = ConstraintKind;
const MM: f64 = 1e-3;

/// The rail's corners round from the lowest left one: `base` and `side` long, `lip` wide, its ends `end` high, `wall` and `floor` thick.
fn corners([base, side, lip, end, wall, floor]: [f64; 6], left: f64) -> [DVec2; 12] {
    [(0.0, 0.0), (base, 0.0), (base, side), (base - lip, side), (base - lip, side - end), (base - wall, side - end), (base - wall, floor), (wall, floor),
        (wall, left - end), (lip, left - end), (lip, left), (0.0, left)].map(|(x, y)| DVec2::new(x, y))
}

#[test]
fn a_rails_side_without_a_length_keeps_its_own() {
    let drawn = [83.0, 46.0, 11.0, 4.0, 4.0, 4.0];
    let full = [89.0, 41.0, 12.0, 7.0, 15.0, 6.0];
    for (from, tied) in [(DVec2::ZERO, true), (DVec2::new(-37.0, 22.0), false)] {
        let mut sk = Sketch::new();
        let p = corners(drawn, 46.0).map(|q| sk.add_point((from + q) * MM));
        let l: Vec<EntityId> = (0..12).map(|i| sk.add_line_between(p[i], p[(i + 1) % 12]).unwrap()).collect();
        for (i, e) in l.iter().enumerate() {
            sk.add_constraint(if i % 2 == 0 { K::Horizontal { a: *e, b: None } } else { K::Vertical { a: *e, b: None } }).unwrap();
        }
        if tied {
            let origin = sk.add_point(DVec2::ZERO);
            sk.set_external(origin, true).unwrap();
            sk.add_constraint(K::Coincident { a: p[0], b: origin }).unwrap();
        }
        let sizes: Vec<(ConstraintId, usize)> = [(0, 0), (1, 1), (2, 2), (10, 2), (3, 3), (9, 3)].map(|(line, n)| (sk.add_constraint(K::Length { curve: l[line], value: drawn[n] * MM }).unwrap(), n)).into_iter()
            .chain([(1, 5, 4), (11, 7, 4), (0, 6, 5)].map(|(a, b, n)| (sk.add_constraint(K::Distance { a: l[a], b: l[b], value: drawn[n] * MM, mode: DistanceMode::Center }).unwrap(), n))).collect();
        assert!(sk.solve().is_solved());
        for t in [0.5, 1.0, 0.0, 1.0] {
            let now: [f64; 6] = std::array::from_fn(|n| drawn[n] + (full[n] - drawn[n]) * t);
            for (c, n) in &sizes {
                sk.set_dimension_value(*c, now[*n] * MM).unwrap();
            }
            let r = sk.solve_with(&SolveOptions { analyze: false, constructive: true, ..Default::default() });
            assert!(r.is_solved(), "tied {tied}, {t}: {:?}", r.status);
            for (i, (q, e)) in corners(now, 46.0).iter().zip(&p).enumerate() {
                let at = sk.point(*e).unwrap() / MM;
                assert!(at.distance(from + *q) < 1e-6, "tied {tied}, {t}, corner {i}: {at} not {}", from + *q);
            }
        }
    }
}
