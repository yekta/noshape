//! A line held at 0 mm by its Length keeps its direction for the constraints on it (live 01-02, behaviours.md, "A line
//! whose Length goes to 0 and back").
use noshape_sketch::*;

fn mm(x: f64, y: f64) -> DVec2 {
    DVec2::new(x * 1e-3, y * 1e-3)
}

struct Case {
    sk: Sketch,
    line: EntityId,
    other: EntityId,
    length: ConstraintId,
    point: EntityId,
}

/// Line L from (13,7), `long` mm at `slope` degrees, a fixed line M along (3,2), and a point at (21,24).
fn case(slope: f64, long: f64) -> Case {
    let mut sk = Sketch::new();
    let start = mm(13.0, 7.0);
    let line = sk.add_line(start, start + DVec2::from_angle(slope.to_radians()) * long * 1e-3);
    let other = sk.add_line(mm(40.0, 0.0), mm(46.0, 4.0));
    let (a, b) = sk.endpoints(other).unwrap();
    for entity in [sk.endpoints(line).unwrap().0, a, b] {
        sk.add_constraint(ConstraintKind::Fix { entity }).unwrap();
    }
    let length = sk.add_constraint(ConstraintKind::Length { curve: line, value: long * 1e-3 }).unwrap();
    let point = sk.add_point(mm(21.0, 24.0));
    Case { sk, line, other, length, point }
}

fn set(c: &mut Case, value: f64) -> SolveReport {
    c.sk.set_dimension_value(c.length, value * 1e-3).unwrap();
    let o = c.sk.dimension_edit_options(c.length);
    c.sk.solve_with(&o)
}

fn assert_at(c: &Case, e: EntityId, (x, y): (f64, f64), what: &str) {
    let p = c.sk.point(e).unwrap();
    assert!(p.distance(mm(x, y)) < 1e-8, "{what}: at ({:.5}, {:.5}), expected ({x}, {y})", p.x * 1e3, p.y * 1e3);
}

/// Solves `c` at 11, at 0 and back at 11: the point at `at`, then at `at_zero`, then at `at` again.
fn there_and_back(mut c: Case, name: &str, free: usize, at: (f64, f64), at_zero: (f64, f64)) {
    let r = c.sk.solve();
    assert!(r.is_solved(), "{name}: {:?}", r.status);
    let (start, end) = c.sk.endpoints(c.line).unwrap();
    let drawn = c.sk.point(end).unwrap() * 1e3;
    for (value, there) in [(0.0, at_zero), (11.0, at), (0.0, at_zero), (11.0, at)] {
        let r = set(&mut c, value);
        let what = format!("{name} at {value}");
        assert!(r.is_solved(), "{what}: {:?}", r.status);
        assert_eq!(r.dof, Some(free), "{what}: degrees of freedom");
        assert_at(&c, start, (13.0, 7.0), &what);
        assert_at(&c, end, if value == 0.0 { (13.0, 7.0) } else { (drawn.x, drawn.y) }, &what);
        assert_at(&c, c.point, there, &what);
    }
}

fn on_line(c: &mut Case) {
    c.sk.add_constraint(ConstraintKind::Coincident { a: c.point, b: c.line }).unwrap();
}

#[test]
fn a_point_on_a_line_of_no_length_stays_on_its_direction() {
    let m = 2f64.atan2(3.0).to_degrees();
    let along = |c: &Case, kind: &str| match kind {
        "vertical" => Some(ConstraintKind::Vertical { a: c.line, b: None }),
        "horizontal" => Some(ConstraintKind::Horizontal { a: c.line, b: None }),
        "parallel" => Some(ConstraintKind::Parallel { a: c.line, b: c.other }),
        "perpendicular" => Some(ConstraintKind::Perpendicular { a: c.line, b: c.other }),
        "angle" => Some(ConstraintKind::Angle { a: c.line, b: c.other, value: 35f64.to_radians() }),
        _ => None,
    };
    for (kind, slope, free, at) in [
        ("vertical", 90.0, 1, (13.0, 24.0)),
        ("horizontal", 0.0, 1, (21.0, 7.0)),
        ("parallel", m, 1, (13.0 + 174.0 / 13.0, 7.0 + 116.0 / 13.0)),
        ("perpendicular", m + 90.0, 1, (13.0 - 70.0 / 13.0, 7.0 + 105.0 / 13.0)),
        ("angle", m + 35.0, 1, (19.812169, 24.463350)),
        ("no direction", 90.0, 2, (13.0, 24.0)),
    ] {
        let mut c = case(slope, 11.0);
        if let Some(k) = along(&c, kind) {
            c.sk.add_constraint(k).unwrap();
        }
        on_line(&mut c);
        there_and_back(c, kind, free, at, at);
    }
}

#[test]
fn a_distance_to_a_line_of_no_length_is_measured_from_its_direction() {
    let mut c = case(90.0, 11.0);
    c.sk.add_constraint(ConstraintKind::Vertical { a: c.line, b: None }).unwrap();
    c.sk.add_constraint(ConstraintKind::Distance { a: c.point, b: c.line, value: 6e-3, mode: DistanceMode::Minimum }).unwrap();
    there_and_back(c, "distance", 1, (19.0, 24.0), (19.0, 24.0));
}

/// Live lets the middle point go along the line while the line has no length.
#[test]
fn a_middle_point_of_a_line_of_no_length_is_only_on_its_direction() {
    let mut c = case(90.0, 11.0);
    c.sk.add_constraint(ConstraintKind::Vertical { a: c.line, b: None }).unwrap();
    c.sk.add_constraint(ConstraintKind::Midpoint { point: c.point, curve: c.line }).unwrap();
    assert!(c.sk.solve().is_solved());
    assert_at(&c, c.point, (13.0, 12.5), "at 11");
    let mut zero = c.sk.clone();
    zero.set_point(c.point, mm(21.0, 24.0)).unwrap();
    c.sk = zero;
    let r = set(&mut c, 0.0);
    assert!(r.is_solved() && r.dof == Some(1), "{:?} {:?}", r.status, r.dof);
    assert_at(&c, c.point, (13.0, 24.0), "at 0");
    let r = set(&mut c, 11.0);
    assert!(r.is_solved() && r.dof == Some(0), "{:?} {:?}", r.status, r.dof);
    assert_at(&c, c.point, (13.0, 12.5), "back at 11");
}

/// The user's case: the Length is 0 before the point is put on the line.
#[test]
fn a_line_given_no_length_first_still_holds_a_point_on_its_direction() {
    for (kind, free, at) in [("vertical", 1, (13.0, 24.0)), ("horizontal", 1, (21.0, 7.0))] {
        let mut c = case(if kind == "vertical" { 90.0 } else { 0.0 }, 11.0);
        c.sk.add_constraint(if kind == "vertical" { ConstraintKind::Vertical { a: c.line, b: None } } else { ConstraintKind::Horizontal { a: c.line, b: None } }).unwrap();
        assert!(set(&mut c, 0.0).is_solved());
        on_line(&mut c);
        let r = c.sk.solve();
        assert!(r.is_solved() && r.dof == Some(free), "{kind}: {:?} {:?}", r.status, r.dof);
        assert_at(&c, c.point, at, kind);
    }
}
