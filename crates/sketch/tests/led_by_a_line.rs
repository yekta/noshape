//! A free outline of four sides with a size on every side and on one diagonal, and a free line with a Length: one line leads,
//! as live2's made-up shapes (six4, six9, six12, six14, six19; mm, each corner at half and at the whole change).
use noshape_sketch::*;

const MM: f64 = 1e-3;
type At = (f64, f64);

struct Outline {
    name: &'static str,
    drawn: [At; 4],
    /// What each side's Length changes by, from its corner to the next one.
    by: [f64; 4],
    /// Its two corners and what its size changes by.
    diagonal: (usize, usize, f64),
    /// The diagonal is a construction line with a Length, or only a Distance between the corners.
    line: bool,
    /// The side held Horizontal.
    level: Option<usize>,
    live: [[At; 4]; 2],
}

const OUTLINES: &[Outline] = &[
    Outline { name: "line", drawn: [(44.0, -118.0), (-37.0, -246.0), (447.0, -498.0), (408.0, -287.0)], by: [-16.0, 22.0, -11.0, 63.0], diagonal: (2, 0, 39.0), line: true, level: None, live: [[(44.0, -118.0), (-26.499, -242.961), (461.187, -511.378), (434.828, -303.972)], [(44.0, -118.0), (-15.536, -239.6934), (475.375, -524.756), (461.265, -321.671)]] },
    Outline { name: "dist", drawn: [(44.0, -118.0), (-37.0, -246.0), (447.0, -498.0), (408.0, -287.0)], by: [-16.0, 22.0, -11.0, 63.0], diagonal: (2, 0, 39.0), line: false, level: None, live: [[(44.0, -118.0), (-26.499, -242.961), (461.187, -511.378), (434.828, -303.972)], [(44.0, -118.0), (-15.536, -239.6934), (475.375, -524.756), (461.265, -321.671)]] },
    Outline { name: "diagrev", drawn: [(44.0, -118.0), (-37.0, -246.0), (447.0, -498.0), (408.0, -287.0)], by: [-16.0, 22.0, -11.0, 63.0], diagonal: (0, 2, 39.0), line: true, level: None, live: [[(44.0, -118.0), (-26.499, -242.961), (461.187, -511.378), (434.828, -303.972)], [(44.0, -118.0), (-15.536, -239.6934), (475.375, -524.756), (461.265, -321.671)]] },
    Outline { name: "mirror", drawn: [(366.0, -118.0), (447.0, -246.0), (-37.0, -498.0), (2.0, -287.0)], by: [-16.0, 22.0, -11.0, 63.0], diagonal: (2, 0, 39.0), line: true, level: None, live: [[(380.187, -104.622), (450.6866, -229.583), (-37.0, -498.0), (-10.641, -290.5943)], [(394.375, -91.244), (453.9106, -212.938), (-37.0, -498.0), (-22.89, -294.9156)]] },
    Outline { name: "steep", drawn: [(198.65419, -57.091106), (54.327776, -103.078999), (263.110809, -607.231401), (368.863261, -420.527307)], by: [-16.0, 22.0, -11.0, 63.0], diagonal: (2, 0, 39.0), line: true, level: None, live: [[(198.65419, -57.091106), (64.325276, -107.500799), (265.380009, -626.599401), (378.505461, -450.773307)], [(198.65419, -57.091106), (74.824776, -112.044899), (267.649209, -645.966401), (387.380261, -481.325307)]] },
    Outline { name: "steep2", drawn: [(261.739866, -63.725609), (110.428713, -70.792078), (181.613393, -611.802929), (332.084993, -458.831371)], by: [-16.0, 22.0, -11.0, 63.0], diagonal: (2, 0, 39.0), line: true, level: None, live: [[(264.560666, -44.430609), (121.761713, -58.356078), (181.613393, -611.802929), (336.391193, -471.247371)], [(267.381566, -25.135609), (133.547713, -46.167078), (181.613393, -611.802929), (339.877393, -483.760371)]] },
    Outline { name: "upside", drawn: [(44.0, -498.0), (-37.0, -370.0), (447.0, -118.0), (408.0, -329.0)], by: [-16.0, 22.0, -11.0, 63.0], diagonal: (2, 0, 39.0), line: true, level: None, live: [[(44.0, -498.0), (-26.499, -373.039), (461.187, -104.622), (434.828, -312.028)], [(44.0, -498.0), (-15.536, -376.3066), (475.375, -91.244), (461.265, -294.329)]] },
    Outline { name: "otherdiag", drawn: [(44.0, -118.0), (-37.0, -246.0), (447.0, -498.0), (408.0, -287.0)], by: [-16.0, 22.0, -11.0, 63.0], diagonal: (1, 3, 30.0), line: true, level: None, live: [[(25.546, -116.8745), (-37.0, -246.0), (461.442, -493.8738), (422.937, -288.3762)], [(6.596, -117.73005), (-37.0, -246.0), (475.66, -489.7887), (437.873, -289.7524)]] },
    Outline { name: "upright", drawn: [(226.964118, -58.002939), (78.266715, -86.883425), (226.964118, -611.90636), (353.724483, -438.776901)], by: [-16.0, 22.0, -11.0, 63.0], diagonal: (2, 0, 39.0), line: true, level: None, live: [[(226.964118, -38.502939), (87.681815, -72.938425), (226.964118, -611.90636), (359.781483, -450.439901)], [(226.964118, -19.002939), (97.580715, -59.173425), (226.964118, -611.90636), (365.041483, -462.316901)]] },
    Outline { name: "uprightrev", drawn: [(226.964118, -58.002939), (78.266715, -86.883425), (226.964118, -611.90636), (353.724483, -438.776901)], by: [-16.0, 22.0, -11.0, 63.0], diagonal: (0, 2, 39.0), line: true, level: None, live: [[(226.964118, -38.502939), (87.681815, -72.938425), (226.964118, -611.90636), (359.781483, -450.439901)], [(226.964118, -19.002939), (97.580715, -59.173425), (226.964118, -611.90636), (365.041483, -462.316901)]] },
    Outline { name: "free", drawn: [(-62.0, 18.0), (-9.0, 18.0), (58.0, 2.0), (31.0, -71.0)], by: [6.0, 7.0, -3.0, 4.0], diagonal: (1, 3, -5.0), line: true, level: Some(0), live: [[(-62.0, 18.0), (-6.0, 18.0), (65.1936, 4.9268), (37.8708, -66.3488)], [(-62.0, 18.0), (-3.0, 18.0), (72.185, 7.7218), (44.157, -61.6645)]] },
    Outline { name: "right", drawn: [(-55.0, -31.0), (38.0, -31.0), (57.0, 39.0), (-20.0, 52.0)], by: [-8.0, 9.0, -4.0, 5.0], diagonal: (3, 1, 6.0), line: true, level: Some(0), live: [[(-55.0, -31.0), (34.0, -31.0), (51.7135, 43.9685), (-23.4152, 56.0232)], [(-55.0, -31.0), (30.0, -31.0), (46.277, 48.8914), (-26.9959, 59.8601)]] },
    Outline { name: "beyond", drawn: [(69.0, 37.0), (13.0, 37.0), (-38.0, 28.0), (-33.0, -52.0)], by: [7.0, -4.0, 5.0, 3.0], diagonal: (3, 1, -6.0), line: true, level: Some(0), live: [[(72.5, 37.0), (13.0, 37.0), (-36.7594, 35.3131), (-35.3044, -47.3302)], [(76.0, 37.0), (13.0, 37.0), (-34.4896, 42.332), (-37.0511, -42.7852)]] },
];

fn v(p: At) -> DVec2 {
    DVec2::new(p.0, p.1) * MM
}

fn solve(sk: &mut Sketch) -> SolveReport {
    sk.solve_with(&SolveOptions { constructive: true, ..Default::default() })
}

#[test]
fn a_sized_outline_turns_about_its_diagonal_or_its_level_side() {
    for o in OUTLINES {
        let mut sk = Sketch::new();
        let sides: Vec<EntityId> = (0..4).map(|i| sk.add_line(v(o.drawn[i]), v(o.drawn[(i + 1) % 4]))).collect();
        let ends: Vec<(EntityId, EntityId)> = sides.iter().map(|s| sk.endpoints(*s).unwrap()).collect();
        for i in 0..4 {
            sk.add_constraint(ConstraintKind::Coincident { a: ends[i].1, b: ends[(i + 1) % 4].0 }).unwrap();
        }
        let mut sizes: Vec<(ConstraintId, f64)> = Vec::new();
        for (i, s) in sides.iter().enumerate() {
            let long = v(o.drawn[i]).distance(v(o.drawn[(i + 1) % 4]));
            sizes.push((sk.add_constraint(ConstraintKind::Length { curve: *s, value: long }).unwrap(), o.by[i]));
        }
        let (a, b, by) = o.diagonal;
        let (from, to) = (v(o.drawn[a]), v(o.drawn[b]));
        let across = if o.line {
            let d = sk.add_line(from, to);
            let (s, e) = sk.endpoints(d).unwrap();
            sk.add_constraint(ConstraintKind::Coincident { a: s, b: ends[a].0 }).unwrap();
            sk.add_constraint(ConstraintKind::Coincident { a: e, b: ends[b].0 }).unwrap();
            ConstraintKind::Length { curve: d, value: from.distance(to) }
        } else {
            ConstraintKind::Distance { a: ends[a].0, b: ends[b].0, value: from.distance(to), mode: DistanceMode::Center }
        };
        sizes.push((sk.add_constraint(across).unwrap(), by));
        if let Some(i) = o.level {
            sk.add_constraint(ConstraintKind::Horizontal { a: sides[i], b: None }).unwrap();
        }
        for (t, live) in [0.5, 1.0].into_iter().zip(o.live) {
            let mut sk = sk.clone();
            for (c, by) in &sizes {
                let drawn = sk.constraint(*c).unwrap().value().unwrap();
                sk.set_dimension_value(*c, drawn + by * t * MM).unwrap();
            }
            assert!(solve(&mut sk).is_solved(), "{} at {t}", o.name);
            for (i, live) in live.into_iter().enumerate() {
                let at = sk.point(ends[i].0).unwrap() / MM;
                assert!(at.distance(DVec2::new(live.0, live.1)) < 2e-3, "{} at {t}, corner {i}: {at}, live {live:?}", o.name);
            }
        }
    }
}

/// Six14: the left end stays, of an upright line the lower one, whichever way it was drawn.
#[test]
fn a_free_line_grows_away_from_its_left_end() {
    for (stays, goes) in [((14.0, 23.0), (51.0, 23.0)), ((14.0, 23.0), (14.0, 51.0)), ((14.0, 51.0), (39.0, 17.0))] {
        for turned in [false, true] {
            let mut sk = Sketch::new();
            let line = if turned { sk.add_line(v(goes), v(stays)) } else { sk.add_line(v(stays), v(goes)) };
            let long = v(stays).distance(v(goes));
            let c = sk.add_constraint(ConstraintKind::Length { curve: line, value: long }).unwrap();
            sk.set_dimension_value(c, long + 7.0 * MM).unwrap();
            assert!(solve(&mut sk).is_solved());
            let (a, b) = sk.endpoints(line).unwrap();
            let (a, b) = if turned { (b, a) } else { (a, b) };
            let end = v(stays) + (v(goes) - v(stays)) / long * (long + 7.0 * MM);
            assert!(sk.point(a).unwrap().distance(v(stays)) < 1e-9, "{stays:?} stays, turned {turned}: {}", sk.point(a).unwrap() / MM);
            assert!(sk.point(b).unwrap().distance(end) < 1e-9, "{goes:?} goes, turned {turned}: {}", sk.point(b).unwrap() / MM);
        }
    }
}
