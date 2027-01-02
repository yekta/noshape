//! An offset of used (projected) model edges follows them however far the model moves.
use glam::DVec2;
use noshape_sketch::*;

const MM: f64 = 1e-3;

/// The outline of a `w` x `d` rectangle with corners of radius `r` (mm), counter-clockwise from the bottom line.
fn rounded(w: f64, d: f64, r: f64) -> Vec<Curve2> {
    let (x, y) = (w / 2.0 - r, d / 2.0 - r);
    let p = |x: f64, y: f64| DVec2::new(x, y) * MM;
    let line = |a: DVec2, b: DVec2| Curve2::Line { a, b };
    let arc = |cx: f64, cy: f64, q: f64| Curve2::Arc { center: p(cx, cy), radius: r * MM, start_angle: q * std::f64::consts::FRAC_PI_2, end_angle: (q + 1.0) * std::f64::consts::FRAC_PI_2 };
    vec![
        line(p(-x, -y - r), p(x, -y - r)),
        arc(x, -y, 3.0),
        line(p(x + r, -y), p(x + r, y)),
        arc(x, y, 0.0),
        line(p(x, y + r), p(-x, y + r)),
        arc(-x, y, 1.0),
        line(p(-x - r, y), p(-x - r, -y)),
        arc(-x, -y, 2.0),
    ]
}

/// (left, right, bottom, top) in mm of the copies' lines and arc ends.
fn bounds(sk: &Sketch, ids: &[EntityId]) -> [f64; 4] {
    let pts: Vec<DVec2> = ids.iter().filter_map(|id| sk.curve(*id)).flat_map(|c| [c.start_point(), c.end_point()]).map(|p| p / MM).collect();
    let by = |f: fn(f64, f64) -> f64, v: fn(&DVec2) -> f64| pts.iter().map(v).reduce(f).unwrap();
    [by(f64::min, |p| p.x), by(f64::max, |p| p.x), by(f64::min, |p| p.y), by(f64::max, |p| p.y)]
}

/// Moves the used outline to `to` as a regeneration does, every curve by its points.
fn project(sk: &mut Sketch, used: &[EntityId], to: &[Curve2]) {
    for (id, c) in used.iter().zip(to) {
        let pts = match &sk.entity(*id).unwrap().geometry {
            Geometry::Line { start, end } => vec![(*start, c.start_point()), (*end, c.end_point())],
            Geometry::Arc { center, start, end, .. } => {
                let Curve2::Arc { center: m, .. } = c else { unreachable!() };
                vec![(*center, *m), (*start, c.start_point()), (*end, c.end_point())]
            }
            g => unreachable!("{g:?}"),
        };
        for (p, at) in pts {
            sk.set_point(p, at).unwrap();
        }
    }
}

/// Checks an offset of `outline` at 70 x 50, picked from its curve `first` on, as the model takes other sizes.
fn follows(outline: impl Fn(f64, f64) -> Vec<Curve2>, first: usize) {
    for distance in [3.0, -3.0] {
        let mut sk = Sketch::new();
        let used: Vec<EntityId> = outline(70.0, 50.0).iter().map(|c| *sk.use_external(c).unwrap().created.last().unwrap()).collect();
        let mut picked = used.clone();
        picked.rotate_left(first);
        let made = sk.offset(&picked, distance * MM).unwrap().created;
        let copies: Vec<EntityId> = made.into_iter().filter(|id| matches!(sk.kind(*id), Some(EntityKind::Line | EntityKind::Arc))).collect();
        assert!(sk.solve().is_solved());
        let out = { let [l, r, ..] = bounds(&sk, &copies); (r - l - 70.0) / 2.0 };
        assert!((out.abs() - 3.0).abs() < 1e-6, "{out}");
        for (w, d) in [(40.0, 50.0), (80.0, 50.0), (90.0, 50.0), (110.7, 50.0), (200.0, 50.0), (500.0, 50.0), (70.0, 30.0), (70.0, 150.0), (200.0, 160.0), (30.0, 120.0)] {
            let mut at = sk.clone();
            project(&mut at, &used, &outline(w, d));
            let rep = at.solve();
            assert!(rep.is_solved(), "{distance} from {first} at {w} x {d}: {:?}", rep.status);
            let (x, y) = (w / 2.0 + out, d / 2.0 + out);
            let got = bounds(&at, &copies);
            for (g, e) in got.into_iter().zip([-x, x, -y, y]) {
                assert!((g - e).abs() < 1e-6, "{distance} from {first} at {w} x {d}: {got:?}");
            }
        }
    }
}

#[test]
fn an_offset_of_a_used_rounded_outline_follows_it_at_any_size() {
    for first in 0..3 {
        follows(|w, d| rounded(w, d, 8.0), first);
    }
}

#[test]
fn an_offset_of_a_used_rectangle_follows_it_at_any_size() {
    let sides = |w, d| rounded(w, d, 0.0).into_iter().step_by(2).collect();
    for first in 0..2 {
        follows(sides, first);
    }
}
