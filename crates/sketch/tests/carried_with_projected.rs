//! What hangs on projected points that move together goes along with them (live2 01-02, snaph-madeup).
use noshape_sketch::*;

const MM: f64 = 1e-3;
const NAMES: [&str; 14] = ["seam", "gap", "root", "inner", "webend", "webstart", "tip", "lip", "hookstart", "hookend", "webmid", "hookmid", "webcorner", "hookcorner"];

fn v(x: f64, y: f64) -> DVec2 {
    DVec2::new(x, y) * MM
}

/// A snap's section drawn from two projected points, its web and hook rounded: its points, its overhang and its lead's angle.
fn hook() -> (Sketch, [EntityId; 14], [ConstraintId; 2]) {
    let mut sk = Sketch::new();
    let p = [
        (9.0, 0.0),
        (6.4, 0.0),
        (9.0, -3.0),
        (6.4, -3.5),
        (10.433374196, -2.798552394),
        (10.778530463, -3.331210609),
        (7.588855187, -8.413136586),
        (7.129228521, -8.02746402),
        (7.84413891, -4.384640037),
        (7.630677075, -3.99227083),
        (10.482084781, -3.145146218),
        (7.500690338, -4.317237672),
        (11.178589751, -2.693819178),
        (7.9, -4.1),
    ]
    .map(|(x, y)| sk.add_point(v(x, y)));
    let [seam, gap, root, inner, web_end, web_start, tip, lip, hook_start, hook_end, web_mid, hook_mid, web_corner, hook_corner] = p;
    for e in [seam, gap] {
        sk.set_external(e, true).unwrap();
    }
    let [base, web, lead, _, barb, under, stem, _] = [(root, inner), (root, web_end), (web_start, tip), (tip, lip), (lip, hook_start), (hook_end, inner), (root, seam), (gap, inner)].map(|(a, b)| sk.add_line_between(a, b).unwrap());
    let [web_arc, hook_arc] = [(web_mid, web_start, web_end), (hook_mid, hook_start, hook_end)].map(|(c, a, b)| sk.add_arc_between(c, a, b).unwrap());
    use ConstraintKind::*;
    for kind in [
        Vertical { a: stem, b: None },
        Tangent { a: web_arc, b: lead },
        Tangent { a: web, b: web_arc },
        Tangent { a: hook_arc, b: barb },
        Tangent { a: under, b: hook_arc },
        Coincident { a: web_corner, b: lead },
        Coincident { a: web_corner, b: web },
        Coincident { a: hook_corner, b: under },
        Coincident { a: hook_corner, b: barb },
        Radius { curve: web_arc, value: 0.35 * MM },
        Radius { curve: hook_arc, value: 0.35 * MM },
    ] {
        sk.add_constraint(kind).unwrap();
    }
    let sizes = [HorizontalDistance { a: web_start, b: root, value: 1.778530463 * MM }, Angle { a: base, b: lead, value: 47f64.to_radians() }].map(|kind| sk.add_constraint(kind).unwrap());
    (sk, p, sizes)
}

#[test]
fn a_hook_goes_along_with_the_points_it_hangs_on() {
    let (mut drawn, p, [across, angle]) = hook();
    let o = SolveOptions { constructive: true, ..Default::default() };
    assert!(drawn.solve_with(&o).is_solved());
    let web: &[&str] = &["webstart", "webend", "webcorner", "webmid", "tip"];
    let barb: &[&str] = &["inner", "lip", "hookstart", "hookend", "hookmid", "hookcorner"];
    let arm: &[&str] = &["root", "inner", "lip", "hookstart", "hookend", "hookmid", "hookcorner"];
    let mut off = vec![];
    let (wide, steep) = ((across, 2.05 * MM), (angle, 53f64.to_radians()));
    for (what, to, sizes, parts) in [
        ("the points", 2.4, vec![], vec![]),
        ("and the overhang", 2.4, vec![wide], vec![(arm, v(0.0, -0.0382)), (web, v(0.2715, 0.0))]),
        ("and the angle", 2.4, vec![steep], vec![(barb, v(-0.038, 0.2745))]),
        ("and both", 2.4, vec![wide, steep], vec![(&["root"], v(0.0, -0.0382)), (barb, v(-0.038, 0.2364)), (web, v(0.2715, 0.0))]),
        ("the other way", -2.4, vec![wide, steep], vec![(&["root"], v(0.0, -0.0382)), (barb, v(-0.038, 0.2364)), (web, v(0.2715, 0.0))]),
    ] {
        let to = v(to, 0.0);
        let mut sk = drawn.clone();
        for e in &p[..2] {
            sk.set_point(*e, drawn.point(*e).unwrap() + to).unwrap();
        }
        sk.carry_with_projected(&drawn);
        for (c, value) in sizes {
            sk.set_dimension_value(c, value).unwrap();
        }
        let r = sk.solve_with(&o);
        if !r.is_solved() {
            off.push(format!("{what}: {:?}", r.status));
            continue;
        }
        for (e, name) in p.iter().zip(NAMES) {
            let live = drawn.point(*e).unwrap() + to + parts.iter().find(|(of, _)| of.contains(&name)).map_or(DVec2::ZERO, |(_, d)| *d);
            let ours = sk.point(*e).unwrap();
            if ours.distance(live) > 1.5e-4 * MM {
                off.push(format!("{what}: {name} {:.4}, live {:.4}", ours / MM, live / MM));
            }
        }
    }
    assert!(off.is_empty(), "{}", off.join("\n"));
}
