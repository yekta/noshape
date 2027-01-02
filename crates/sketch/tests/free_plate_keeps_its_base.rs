//! A free level plate with round corners, symmetric about its centre line: its height and a corner radius change, the bottom
//! side stays (live 01-02, behaviours.md "An offset chain with free ends, a free centre point rectangle, a free level plate").
use noshape_sketch::*;
type K = ConstraintKind;
fn v(x: f64, y: f64) -> DVec2 { DVec2::new(x * 1e-3, y * 1e-3) }
fn set(sk: &mut Sketch, ds: &[(ConstraintId, f64)]) -> SolveStatus {
    for (d, x) in ds { sk.set_dimension_value(*d, *x * 1e-3).unwrap(); }
    let o = sk.dimension_edit_options(ds[0].0);
    sk.solve_with(&o).status
}
#[test]
fn a_free_plates_base_stays_while_its_height_and_a_corner_radius_change() {
    for top_first in [true, false] { for (t, r) in [(5.0, 1.8), (5.0, 1.6)] { for configured in [false, true] {
        let mut sk = Sketch::new();
        let (y0, y1, x0, x1) = (52.0, 56.4, 31.0, 41.0);
        let (q, ym) = (1.6, 54.2);
        let a = sk.add_point(v(x1, y1)); let b = sk.add_point(v(x0, y1)); let c = sk.add_point(v(x0, y0)); let e = sk.add_point(v(x1, y0));
        let top = sk.add_line_between(a, b).unwrap(); let bot = sk.add_line_between(c, e).unwrap();
        let mut side = |x: f64, s: f64, hi: EntityId, lo: EntityId| {
            let (ph, pl) = (sk.add_point(v(x + s * q, y1 - q)), sk.add_point(v(x + s * q, y0 + q)));
            let ln = sk.add_line_between(ph, pl).unwrap();
            let (ch, cl) = (sk.add_point(v(x, y1 - q)), sk.add_point(v(x, y0 + q)));
            let (h, l) = if s > 0.0 { (sk.add_arc_between(ch, ph, hi), sk.add_arc_between(cl, lo, pl)) } else { (sk.add_arc_between(ch, hi, ph), sk.add_arc_between(cl, pl, lo)) };
            let (h, l) = (h.unwrap(), l.unwrap());
            (ln, h, l)
        };
        let (rl, rh, rlo) = side(x1, 1.0, a, e); let (ll, lh, llo) = side(x0, -1.0, b, c);
        let (ma, mb) = (sk.add_point(v(x1 + q, ym)), sk.add_point(v(x0 - q, ym)));
        let cl = sk.add_line_between(ma, mb).unwrap(); sk.set_construction(cl, true).unwrap();
        for k in [K::Horizontal { a: top, b: None }, K::Horizontal { a: bot, b: None }, K::Equal { a: top, b: bot }, K::Vertical { a: rl, b: None }, K::Vertical { a: ll, b: None },
            K::Tangent { a: top, b: rh }, K::Tangent { a: bot, b: rlo }, K::Tangent { a: top, b: lh }, K::Tangent { a: bot, b: llo }, K::Tangent { a: rl, b: rh }, K::Tangent { a: rl, b: rlo }, K::Tangent { a: ll, b: lh }, K::Tangent { a: ll, b: llo },
            K::Midpoint { point: ma, curve: rl }, K::Midpoint { point: mb, curve: ll }, K::Symmetric { a: top, b: bot, axis: cl }, K::Symmetric { a: rh, b: rlo, axis: cl }, K::Symmetric { a: lh, b: llo, axis: cl }] { sk.add_constraint(k).unwrap(); }
        let dt = sk.add_constraint(if top_first { K::Distance { a: top, b: bot, value: 4.4e-3, mode: DistanceMode::Center } } else { K::Distance { a: bot, b: top, value: 4.4e-3, mode: DistanceMode::Center } }).unwrap();
        sk.add_constraint(K::Radius { curve: lh, value: 1.6e-3 }).unwrap();
        let dr = sk.add_constraint(K::Radius { curve: rh, value: 1.6e-3 }).unwrap();
        sk.add_constraint(K::Length { curve: top, value: 10e-3 }).unwrap();
        let s0 = sk.solve().status;
        let s = if configured { sk.set_dimension_value(dt, t * 1e-3).unwrap(); sk.set_dimension_value(dr, r * 1e-3).unwrap(); sk.solve_with(&SolveOptions { analyze: false, constructive: true, ..Default::default() }).status } else { set(&mut sk, &[(dt, t), (dr, r)]) };
        assert_eq!((s0, s), (SolveStatus::Solved, SolveStatus::Solved));
        let out = r - 1.6;
        for (p, x, y) in [(c, 31.0, 52.0), (e, 41.0, 52.0), (a, 41.0, 57.0), (b, 31.0, 57.0), (ma, 42.6 + out, 54.5), (mb, 29.4, 54.5)] {
            let at = sk.point(p).unwrap();
            assert!(at.distance(v(x, y)) < 1e-9, "top first {top_first}, radius {r}, configured {configured}: {at} not ({x}, {y})");
        }
    } } }
}
