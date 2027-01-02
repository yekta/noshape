//! Corners and free ends at new values, against live's points (made-up sketches, `fixtures/solve/corners-0101.json`).
use noshape_sketch::*;
use std::collections::HashMap;

const MM: f64 = 1e-3;

struct Case {
    name: String,
    sk: Sketch,
    id: HashMap<String, EntityId>,
    /// The sizes, each as drawn and at 1 (metres, radians).
    sizes: Vec<(ConstraintId, f64, f64)>,
    live: Vec<serde_json::Value>,
}

impl Case {
    fn at(&self, t: f64) -> Sketch {
        let mut sk = self.sk.clone();
        for (c, drawn, new) in &self.sizes {
            sk.set_dimension_value(*c, drawn + (new - drawn) * t).unwrap();
        }
        let r = sk.solve_with(&SolveOptions { constructive: true, ..Default::default() });
        assert!(r.is_solved(), "{} at {t}: {r:?}", self.name);
        sk
    }

    fn radius(&self, sk: &Sketch, n: &str) -> f64 {
        match sk.curve(self.id[n]) {
            Some(Curve2::Arc { radius, .. } | Curve2::Circle { radius, .. }) => radius / MM,
            o => panic!("{n}: {o:?}"),
        }
    }
}

fn cases() -> Vec<Case> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/solve/corners-0101.json");
    let all: Vec<serde_json::Value> = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    all.iter().map(read).collect()
}

fn read(d: &serde_json::Value) -> Case {
    let (list, num, text) = (|k: &str| d[k].as_array().unwrap().iter(), |v: &serde_json::Value| v.as_f64().unwrap() * MM, |v: &serde_json::Value| v.as_str().unwrap().to_string());
    let mut sk = Sketch::new();
    let origin = sk.add_point(DVec2::ZERO);
    sk.set_external(origin, true).unwrap();
    let mut id = HashMap::from([("origin".to_string(), origin)]);
    for p in list("points") {
        id.insert(text(&p[0]), sk.add_point(DVec2::new(num(&p[1]), num(&p[2]))));
    }
    for c in list("curves") {
        let p: Vec<EntityId> = c[2].as_array().unwrap().iter().map(|n| id[n.as_str().unwrap()]).collect();
        let made = match c[1].as_str().unwrap() {
            "line" => sk.add_line_between(p[0], p[1]).unwrap(),
            "arc" => sk.add_arc_between(p[0], p[1], p[2]).unwrap(),
            _ => sk.add_entity(Geometry::Circle { center: p[0], radius: num(&c[3]) }, false, false).unwrap(),
        };
        sk.set_construction(made, c[4] == true).unwrap();
        id.insert(text(&c[0]), made);
    }
    let mut sizes = vec![];
    for c in list("constraints") {
        let of: Vec<EntityId> = c[1].as_array().unwrap().iter().map(|n| id[n.as_str().unwrap()]).collect();
        let unit = if c[0] == "Angle" { 1f64.to_radians() } else { MM };
        let (a, second, value) = (of[0], of.get(1).copied(), c[2].as_f64().map(|v| v * unit));
        let b = || second.unwrap();
        let kind = match (c[0].as_str().unwrap(), value) {
            ("Fix", _) => ConstraintKind::Fix { entity: a },
            ("Horizontal", _) => ConstraintKind::Horizontal { a, b: second },
            ("Vertical", _) => ConstraintKind::Vertical { a, b: second },
            ("Coincident", _) => ConstraintKind::Coincident { a, b: b() },
            ("Perpendicular", _) => ConstraintKind::Perpendicular { a, b: b() },
            ("Parallel", _) => ConstraintKind::Parallel { a, b: b() },
            ("Tangent", _) => ConstraintKind::Tangent { a, b: b() },
            ("Midpoint", _) => ConstraintKind::Midpoint { point: a, curve: b() },
            ("Symmetric", _) => ConstraintKind::Symmetric { a, b: b(), axis: of[2] },
            ("Equal", _) => ConstraintKind::Equal { a, b: b() },
            ("Distance", Some(value)) => ConstraintKind::Distance { a, b: b(), value, mode: DistanceMode::default() },
            ("Length", Some(value)) => ConstraintKind::Length { curve: a, value },
            ("Radius", Some(value)) => ConstraintKind::Radius { curve: a, value },
            ("Diameter", Some(value)) => ConstraintKind::Diameter { curve: a, value },
            ("HorizontalDistance", Some(value)) => ConstraintKind::HorizontalDistance { a, b: b(), value },
            ("VerticalDistance", Some(value)) => ConstraintKind::VerticalDistance { a, b: b(), value },
            ("Angle", Some(value)) => ConstraintKind::Angle { a, b: b(), value },
            o => panic!("{o:?}"),
        };
        let n = sk.add_constraint(kind).unwrap();
        match (value, c[3].as_f64()) {
            (Some(drawn), Some(new)) => sizes.push((n, drawn, new * unit)),
            (Some(_), None) => sk.set_driving(n, false).unwrap(),
            _ => {}
        }
    }
    Case { name: text(&d["name"]), sk, id, sizes, live: list("live").cloned().collect() }
}

/// Live, one value at a time: what belongs to a corner goes with it whole, its arcs with their radii, and the arc that
/// no corner holds takes up the rest; a floor keeps its height and the arc over it its free radius.
#[test]
fn corners_keep_their_arcs_and_floors_their_height() {
    let mut off = vec![];
    for c in cases() {
        for live in &c.live {
            let t = live["t"].as_f64().unwrap();
            let sk = c.at(t);
            for (n, p) in live["points"].as_object().unwrap() {
                let (now, want) = (sk.point(c.id[n]).unwrap() / MM, DVec2::new(p[0].as_f64().unwrap(), p[1].as_f64().unwrap()));
                if now.distance(want) > 1.5e-4 {
                    off.push(format!("{} at {t}: {n} is at {now:.4}, live has {want:.4}", c.name));
                }
            }
            for (n, r) in live["radii"].as_object().unwrap() {
                let now = c.radius(&sk, n);
                if (now - r.as_f64().unwrap()).abs() > 1.5e-4 {
                    off.push(format!("{} at {t}: {n}'s radius is {now:.4}, live has {r}", c.name));
                }
            }
        }
    }
    assert!(off.is_empty(), "{}", off.join("\n"));
}

/// Live: a free line through a point that moves goes with it at every value, its other end and what hangs on it too.
#[test]
fn a_free_line_goes_with_the_point_on_it_at_every_value() {
    for c in cases().iter().filter(|c| c.name.starts_with("gear")) {
        for t in [0.2, 0.5, 0.8, 1.0] {
            let sk = c.at(t);
            let by = |n: &str| sk.point(c.id[n]).unwrap() - c.sk.point(c.id[n]).unwrap();
            for n in ["e", "f", "t"] {
                assert!(by(n).distance(by("P")) < 1e-5 * MM, "{} at {t}: {n} goes {:.5}, the point on the line {:.5}", c.name, by(n) / MM, by("P") / MM);
            }
        }
    }
}

/// Back at the drawn values every sketch is as it was drawn.
#[test]
fn corners_at_the_drawn_values_are_as_drawn() {
    for c in cases() {
        let sk = c.at(0.0);
        for (n, e) in &c.id {
            let (Some(a), Some(b)) = (c.sk.point(*e), sk.point(*e)) else { continue };
            assert!(a.distance(b) < 1e-5 * MM, "{}: {n} went {:.7} mm", c.name, a.distance(b) / MM);
        }
    }
}
