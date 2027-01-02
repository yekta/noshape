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
