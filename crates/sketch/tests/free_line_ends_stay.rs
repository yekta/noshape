//! A line's free end that nothing moves stays where it was drawn, whatever the sizes around it do.
use noshape_sketch::*;
type K = ConstraintKind;
const MM: f64 = 1e-3;

/// An upright from the Origin with a free lower end, at an angle to a centre line, and two rounded bars mirrored about that one.
fn bars_about_a_slant() -> (Sketch, [EntityId; 2], ConstraintId) {
    let mut sk = Sketch::new();
    let origin = sk.add_point(DVec2::ZERO);
    sk.set_external(origin, true).unwrap();
    // (Along the centre line, and to its left.)
    let u = std::f64::consts::FRAC_1_SQRT_2;
    let at = |along: f64, left: f64| DVec2::new(along - left, along + left) * u * MM;
    let mut line = |a: DVec2, b: DVec2| { let (a, b) = (sk.add_point(a), sk.add_point(b)); (sk.add_line_between(a, b).unwrap(), a, b) };
    let (upright, top, low) = line(DVec2::ZERO, DVec2::new(0.0, -38.0) * MM);
    let (axis, ..) = line(at(-27.0, 0.0), at(27.0, 0.0));
    let (inner, _, inner_end) = line(at(-22.0, 9.0), at(24.0, 9.0));
    let (outer, ..) = line(at(-22.0, 14.0), at(5.0, 14.0));
    let (tip, _, tip_end) = line(at(9.0, 14.0), at(24.0, 14.0));
    let (inner2, foot, head) = line(at(-22.0, -9.0), at(24.0, -9.0));
    let (tip2, _, tip2_end) = line(at(9.0, -14.0), at(24.0, -14.0));
    let (stop, stop_end, _) = line(at(9.0, -31.0), at(9.0, -14.0));
    let mut arc = |middle: DVec2, from: Result<EntityId, DVec2>, to: Result<EntityId, DVec2>| {
        let [from, to] = [from, to].map(|p| p.unwrap_or_else(|p| sk.add_point(p)));
        let middle = sk.add_point(middle);
        sk.add_arc_between(middle, from, to).unwrap()
    };
    let round = arc(at(24.0, 11.5), Ok(inner_end), Ok(tip_end));
    arc(at(24.0, -11.5), Ok(tip2_end), Ok(head));
    arc(at(-22.0, -11.5), Ok(foot), Err(at(-22.0, -14.0)));
    arc(at(9.0, -33.5), Err(at(9.0, -36.0)), Ok(stop_end));
    for k in [K::Coincident { a: top, b: origin }, K::Vertical { a: upright, b: None }, K::Perpendicular { a: tip2, b: stop }, K::Tangent { a: inner, b: round }, K::Tangent { a: outer, b: round },
        K::Coincident { a: outer, b: tip }, K::Symmetric { a: inner, b: inner2, axis }, K::Symmetric { a: tip, b: tip2, axis }] { sk.add_constraint(k).unwrap(); }
    let angle = sk.add_constraint(K::Angle { a: upright, b: axis, value: 45f64.to_radians() }).unwrap();
    (sk, [top, low], angle)
}

#[test]
fn a_free_end_stays_when_an_angle_to_its_line_changes() {
    for deg in [45.0, 41.0, 41.0 + 1e-12, 37.5, 33.0, 52.0] {
        let (mut sk, [top, low], angle) = bars_about_a_slant();
        assert!(sk.solve().is_solved());
        let was = [top, low].map(|p| sk.point(p).unwrap());
        sk.set_dimension_value(angle, f64::to_radians(deg)).unwrap();
        let r = sk.solve_with(&SolveOptions { analyze: false, constructive: true, ..Default::default() });
        let now = [top, low].map(|p| sk.point(p).unwrap());
        assert!(r.is_solved() && was.iter().zip(&now).all(|(p, q)| p.distance(*q) < 1e-9), "{deg}: {:?} to {:?}", was.map(|p| p / MM), now.map(|p| p / MM));
    }
}
