//! A rectangle of Perpendicular and Parallel between two projected corners goes wherever its corners go, however far that
//! is beyond its sides (live 01-02: the same rectangle of Horizontals and Verticals solves at every size).
use noshape_sketch::*;

/// Tilts the whole drawing, so that no side is level.
fn at(x: f64, y: f64, tilt: f64) -> DVec2 {
    DVec2::from_angle(tilt.to_radians()).rotate(DVec2::new(x, y) * 1e-3)
}

/// 60 x 45 mm, drawn from the projected point at its upper right to the origin.
fn rectangle(tilt: f64) -> (Sketch, [EntityId; 4], [EntityId; 4]) {
    let mut sk = Sketch::new();
    let places = [(0.0, 0.0), (60.0, 0.0), (60.0, 45.0), (0.0, 45.0)];
    let projected = places.map(|(x, y)| sk.add_point(at(x, y, tilt)));
    let along = [(0.0, -9.0), (20.0, -9.0)].map(|(x, y)| sk.add_point(at(x, y, tilt)));
    let edge = sk.add_line_between(along[0], along[1]).unwrap();
    for e in projected.into_iter().chain(along).chain([edge]) {
        sk.set_external(e, true).unwrap();
    }
    let corners = places.map(|(x, y)| sk.add_point(at(x, y, tilt)));
    let [top, bottom, right, left] = [[2, 3], [1, 0], [2, 1], [3, 0]].map(|[s, e]| sk.add_line_between(corners[s], corners[e]).unwrap());
    use ConstraintKind::*;
    let level = if tilt == 0.0 { Horizontal { a: bottom, b: None } } else { Parallel { a: bottom, b: edge } };
    for kind in [
        Perpendicular { a: bottom, b: right },
        Parallel { a: top, b: bottom },
        Parallel { a: right, b: left },
        level,
        Coincident { a: corners[2], b: projected[2] },
        Coincident { a: corners[0], b: projected[0] },
    ] {
        sk.add_constraint(kind).unwrap();
    }
    (sk, projected, corners)
}

fn goes_everywhere(tilt: f64) {
    let (mut drawn, projected, corners) = rectangle(tilt);
    let o = SolveOptions { constructive: true, ..Default::default() };
    assert!(drawn.solve_with(&o).is_solved(), "as drawn");
    // The last digits of a place computed by the kernel are not those of the number typed.
    let sizes = [(300.0, 45.0), (449.999999999, 45.0), (457.9, 45.0), (999.999999998, 45.0), (5000.0, 45.0), (300.0, 4500.0), (60.0, 1000.0), (2.0, 45.0), (-30.0, 45.0), (-30.0, -20.0)];
    for (w, h) in sizes {
        let mut sk = drawn.clone();
        let places = [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)];
        for (e, (x, y)) in projected.into_iter().zip(places) {
            sk.set_point(e, at(x, y, tilt)).unwrap();
        }
        let r = sk.solve_with(&o);
        let what = format!("{w} x {h}, tilted {tilt}");
        assert!(r.is_solved(), "{what}: {:?}", r.status);
        assert_eq!(r.dof, Some(0), "{what}");
        for (e, (x, y)) in corners.into_iter().zip(places) {
            let (p, q) = (sk.point(e).unwrap(), at(x, y, tilt));
            assert!(p.distance(q) < 5e-9, "{what}: a corner at {:.6}, expected {:.6}", p * 1e3, q * 1e3);
        }
    }
}

#[test]
fn a_rectangle_of_perpendiculars_follows_its_projected_corner() {
    goes_everywhere(0.0);
}

#[test]
fn a_leaning_rectangle_follows_its_projected_corner() {
    goes_everywhere(23.0);
}
