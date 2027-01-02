//! Projected geometry never moves, whatever is drawn on it and whichever sizes change.
use noshape_sketch::*;

const MM: f64 = 1e-3;

fn at(x: f64, y: f64) -> DVec2 {
    DVec2::new(x, y) * MM
}

/// What a sketch projects, and a point of it to draw from.
fn projected(sk: &mut Sketch, kind: &str) -> (EntityId, EntityId) {
    let (made, from) = match kind {
        "origin" | "point" => {
            let p = sk.add_point(if kind == "origin" { DVec2::ZERO } else { at(-7.0, 3.0) });
            (p, p)
        }
        "line" => {
            let (a, b) = (sk.add_point(at(-9.0, -4.0)), sk.add_point(at(-9.0, 22.0)));
            (sk.add_line_between(a, b).unwrap(), a)
        }
        "arc" => {
            let (c, a, b) = (sk.add_point(at(-14.0, 6.0)), sk.add_point(at(-9.0, 6.0)), sk.add_point(at(-14.0, 11.0)));
            (sk.add_arc_between(c, a, b).unwrap(), a)
        }
        _ => {
            let c = sk.add_point(at(-14.0, 6.0));
            (sk.add_entity(Geometry::Circle { center: c, radius: 5.0 * MM }, false, false).unwrap(), c)
        }
    };
    for e in sk.entities().map(|e| e.id).collect::<Vec<_>>() {
        sk.set_external(e, true).unwrap();
    }
    (made, from)
}

/// A rectangle with its two sizes and a construction diagonal, all free to move.
fn rectangle(sk: &mut Sketch) -> (Vec<EntityId>, Vec<EntityId>, [ConstraintId; 2]) {
    let p: Vec<EntityId> = [(2.0, 1.0), (17.0, 1.0), (17.0, 21.0), (2.0, 21.0)].iter().map(|(x, y)| sk.add_point(at(*x, *y))).collect();
    let l: Vec<EntityId> = (0..4).map(|i| sk.add_line_between(p[i], p[(i + 1) % 4]).unwrap()).collect();
    for (i, e) in l.iter().enumerate() {
        sk.add_constraint(if i % 2 == 0 { ConstraintKind::Horizontal { a: *e, b: None } } else { ConstraintKind::Vertical { a: *e, b: None } }).unwrap();
    }
    let w = sk.add_constraint(ConstraintKind::Length { curve: l[0], value: 15.0 * MM }).unwrap();
    let h = sk.add_constraint(ConstraintKind::Length { curve: l[1], value: 20.0 * MM }).unwrap();
    (p, l, [w, h])
}

#[test]
fn projected_geometry_stays_whatever_is_drawn_on_it() {
    let mut wrong = vec![];
    for kind in ["origin", "point", "line", "arc", "circle"] {
        for tie in ["line from it", "line from it to a free line", "coincident", "distance", "distance to the edge", "tangent", "midpoint"] {
            let mut sk = Sketch::new();
            let (made, from) = projected(&mut sk, kind);
            let (p, l, sizes) = rectangle(&mut sk);
            let curve = !matches!(kind, "origin" | "point");
            match tie {
                "line from it" => {
                    let e = sk.add_line_between(p[0], from).unwrap();
                    sk.set_construction(e, true).unwrap();
                }
                "line from it to a free line" => {
                    let (a, b) = (sk.add_point(at(3.0, 4.0)), sk.add_point(at(16.0, 18.0)));
                    let diagonal = sk.add_line_between(a, b).unwrap();
                    let middle = sk.add_point(at(9.5, 11.0));
                    let corners = sk.add_line_between(p[0], p[2]).unwrap();
                    sk.add_constraint(ConstraintKind::Midpoint { point: middle, curve: diagonal }).unwrap();
                    sk.add_constraint(ConstraintKind::Midpoint { point: middle, curve: corners }).unwrap();
                    sk.add_line_between(b, from).unwrap();
                }
                "coincident" => drop(sk.add_constraint(ConstraintKind::Coincident { a: p[0], b: made }).unwrap()),
                "distance" => drop(sk.add_constraint(ConstraintKind::Distance { a: l[3], b: from, value: 11.0 * MM, mode: DistanceMode::default() }).unwrap()),
                "distance to the edge" if curve => drop(sk.add_constraint(ConstraintKind::Distance { a: p[3], b: made, value: 13.0 * MM, mode: DistanceMode::default() }).unwrap()),
                "tangent" if curve && kind != "line" => drop(sk.add_constraint(ConstraintKind::Tangent { a: l[3], b: made }).unwrap()),
                "midpoint" if curve && kind != "circle" => drop(sk.add_constraint(ConstraintKind::Midpoint { point: p[3], curve: made }).unwrap()),
                _ => continue,
            }
            // (An edge projected after the lines were drawn, through the same point.)
            let end = sk.add_point(at(-20.0, -15.0));
            let late = sk.add_line_between(from, end).unwrap();
            sk.set_external(end, true).unwrap();
            sk.set_external(late, true).unwrap();
            let r = sk.solve_with(&SolveOptions { constructive: true, ..Default::default() });
            assert!(r.is_solved(), "{kind}, {tie}: {r:?}");
            for values in [[24.0, 20.0], [15.0, 9.0], [33.0, 16.0], [6.0, 31.0]] {
                let mut new = sk.clone();
                for (c, v) in sizes.iter().zip(values) {
                    new.set_dimension_value(*c, v * MM).unwrap();
                }
                let r = new.solve_with(&SolveOptions { constructive: true, ..Default::default() });
                let moved = new.entities().any(|e| e.external && sk.entity(e.id).unwrap().geometry != e.geometry);
                if !r.is_solved() || moved {
                    wrong.push(format!("{kind}, {tie}, {values:?}: {} {moved}", r.is_solved()));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A hook's outline between two projected points, held there by an upright line and a slanted one, neither with a length. Its
/// sizes: two radii, a distance along and an angle.
fn hook(points: &[(f64, f64)], radii: [f64; 2]) -> (Sketch, [EntityId; 2], Vec<EntityId>, [ConstraintId; 4]) {
    let mut sk = Sketch::new();
    let on: Vec<EntityId> = [(20.0, 0.0), (12.0, 0.0)].iter().map(|(x, y)| sk.add_point(at(*x, *y))).collect();
    for e in &on {
        sk.set_external(*e, true).unwrap();
    }
    let p: Vec<EntityId> = points.iter().map(|(x, y)| sk.add_point(at(*x, *y))).collect();
    // (0, 1 on the projected points; 2, 3 the upper edge; 4, 5 the nose's arc; 6, 7 the lower end; 8, 9 the notch's arc; 10, 11 centres.)
    let [upright, _, upper, under, slant, _, rise, back] = [(2, 0), (1, 3), (2, 3), (2, 4), (5, 6), (6, 7), (7, 8), (9, 3)].map(|(a, b)| sk.add_line_between(p[a], p[b]).unwrap());
    let nose = sk.add_arc_between(p[10], p[5], p[4]).unwrap();
    let notch = sk.add_arc_between(p[11], p[8], p[9]).unwrap();
    for (a, b) in [(p[0], on[0]), (p[1], on[1])] {
        sk.add_constraint(ConstraintKind::Pierce { point: a, target: b }).unwrap();
    }
    sk.add_constraint(ConstraintKind::Vertical { a: upright, b: None }).unwrap();
    for (a, b) in [(nose, slant), (under, nose), (notch, rise), (back, notch)] {
        sk.add_constraint(ConstraintKind::Tangent { a, b }).unwrap();
    }
    let sizes = [
        sk.add_constraint(ConstraintKind::Radius { curve: nose, value: radii[0] * MM }).unwrap(),
        sk.add_constraint(ConstraintKind::Radius { curve: notch, value: radii[1] * MM }).unwrap(),
        sk.add_constraint(ConstraintKind::HorizontalDistance { a: p[5], b: p[2], value: 3.818019 * MM }).unwrap(),
        sk.add_constraint(ConstraintKind::Angle { a: upper, b: slant, value: 0.632749 }).unwrap(),
    ];
    (sk, [on[0], on[1]], p, sizes)
}

#[test]
fn an_outline_goes_along_with_the_projected_points_it_hangs_from() {
    let drawn = [(20.0, 0.0), (12.0, 0.0), (20.0, -6.0), (13.5, -7.0), (22.545227, -5.636396), (23.818019, -8.181981), (14.0, -18.0), (13.0, -16.5), (16.620565, -9.258869), (16.220159, -8.165782), (22.757359, -7.12132), (15.905024, -8.901098)];
    let (mut sk, on, p, sizes) = hook(&drawn, [1.5, 0.8]);
    let r = sk.solve_with(&SolveOptions { constructive: true, ..Default::default() });
    assert!(r.is_solved(), "{r:?}");
    let mut wrong = vec![];
    for dx in [30.0, 60.0, 120.0, -40.0] {
        for (gap, k, angle) in [(4.0, 0.5, 0.55), (8.0, 1.4, 0.75), (2.0, 0.7, 0.9)] {
            let mut new = sk.clone();
            new.set_point(on[0], at(20.0 + dx, 0.0)).unwrap();
            new.set_point(on[1], at(20.0 + dx - gap, 0.0)).unwrap();
            for (c, v) in sizes.iter().zip([1.5 * k * MM, 0.8 * k * MM, 3.818019 * k * MM, angle]) {
                new.set_dimension_value(*c, v).unwrap();
            }
            let r = new.solve_with(&SolveOptions { constructive: true, ..Default::default() });
            // (Its own shape changes by a few mm.)
            let off = p[2..].iter().map(|e| (new.point(*e).unwrap() - sk.point(*e).unwrap() - at(dx, 0.0)).length() / MM).fold(0.0, f64::max);
            if !r.is_solved() || off > 9.0 {
                wrong.push(format!("{dx} {gap} {k}: solved {}, off {off:.1} mm", r.is_solved()));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
