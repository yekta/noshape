//! A bent sheet held nowhere (an upright, a level line, an arc and a slanted line, all offset once) whose sizes change, as
//! live2's blind shapes (six16; mm, what each point moves by at half and at the whole change).
use noshape_sketch::*;

const MM: f64 = 1e-3;
type At = (f64, f64);

struct Sheet {
    name: &'static str,
    /// The level line runs to the left of the corner.
    mirrored: bool,
    /// How far the copy lies inside the corner (outside: below zero).
    o: f64,
    at_the_level: bool,
    angle: f64,
    /// The upright's, the level line's and the slanted line's ends, the arc's centre, then the copy's.
    moved: [[At; 14]; 2],
}

const SHEETS: &[Sheet] = &[
    Sheet { name: "mirror", mirrored: true, o: 3.0, at_the_level: false, angle: 49.0, moved: [[(0.35, -2.365902), (0.35, 0.134098), (0.35, 0.134098), (-0.33612, 0.134098), (-0.252711, -0.241918), (-4.273, -4.090508), (-0.33612, 0.784098), (0.0, 0.0), (0.0, 0.484098), (0.0, 0.484098), (-0.33612, 0.484098), (-0.210851, 0.219909), (-4.231141, -3.628681), (-0.33612, 0.784098)], [(0.7, -4.726915), (0.7, 0.273085), (0.7, 0.273085), (-0.793096, 0.273085), (-0.481071, -0.506943), (-8.134271, -8.571733), (-0.793096, 1.573085), (0.0, 0.0), (0.0, 0.973085), (0.0, 0.973085), (-0.793096, 0.973085), (-0.467252, 0.44052), (-8.120452, -7.62427), (-0.793096, 1.573085)]] },
    Sheet { name: "outmirror", mirrored: true, o: -3.0, at_the_level: false, angle: 49.0, moved: [[(-0.35, -2.365902), (-0.35, 0.134098), (-0.35, 0.134098), (-0.33612, 0.134098), (-0.252711, -0.241918), (-4.273, -4.090508), (-0.33612, 0.784098), (0.0, 0.0), (0.0, -0.215902), (0.0, -0.215902), (-0.33612, -0.215902), (-0.29457, -0.703745), (-4.314859, -4.552335), (-0.33612, 0.784098)], [(-0.7, -4.726915), (-0.7, 0.273085), (-0.7, 0.273085), (-0.793096, 0.273085), (-0.481071, -0.506943), (-8.134271, -8.571733), (-0.793096, 1.573085), (0.0, 0.0), (0.0, -0.426915), (0.0, -0.426915), (-0.793096, -0.426915), (-0.49489, -1.454406), (-8.14809, -9.519196), (-0.793096, 1.573085)]] },
    Sheet { name: "outmirrorlevel", mirrored: true, o: -3.0, at_the_level: true, angle: 49.0, moved: [[(0.0, -2.15), (0.0, 0.35), (0.0, 0.35), (0.0, 0.35), (0.08341, -0.026016), (-3.93688, -3.874606), (0.0, 1.0), (0.35, 0.35), (0.35, 0.0), (0.35, 0.0), (0.0, 0.0), (0.04155, -0.487843), (-3.978739, -4.336433), (0.0, 1.0)], [(0.0, -4.3), (0.0, 0.7), (0.0, 0.7), (0.0, 0.7), (0.312025, -0.080028), (-7.341175, -8.144818), (0.0, 2.0), (0.7, 0.7), (0.7, 0.0), (0.7, 0.0), (0.0, 0.0), (0.298206, -1.02749), (-7.354994, -9.092281), (0.0, 2.0)]] },
    Sheet { name: "obtuse", mirrored: false, o: 3.0, at_the_level: false, angle: 112.0, moved: [[(-0.35, -2.5), (-0.35, 0.0), (-0.35, 0.0), (0.0, 0.0), (0.87632, 0.10988), (6.130612, 1.944761), (0.0, 0.65), (0.0, 0.0), (0.0, 0.35), (0.0, 0.35), (0.0, 0.35), (0.445825, 0.282248), (5.700118, 2.117129), (0.0, 0.65)], [(-0.7, -5.0), (-0.7, 0.0), (-0.7, 0.0), (0.0, 0.0), (1.711662, 0.077671), (12.371923, 3.235384), (0.0, 1.3), (0.0, 0.0), (0.0, 0.7), (0.0, 0.7), (0.0, 0.7), (0.861193, 0.495497), (11.521454, 3.65321), (0.0, 1.3)]] },
    Sheet { name: "obtusemirror", mirrored: true, o: 3.0, at_the_level: false, angle: 112.0, moved: [[(0.35, -2.234663), (0.35, 0.265337), (0.35, 0.265337), (-0.198137, 0.265337), (-1.074456, 0.375217), (-6.328749, 2.210098), (-0.198137, 0.915337), (0.0, 0.0), (0.0, 0.615337), (0.0, 0.615337), (-0.198137, 0.615337), (-0.643962, 0.547585), (-5.898254, 2.382466), (-0.198137, 0.915337)], [(0.7, -4.431946), (0.7, 0.568054), (0.7, 0.568054), (-0.468267, 0.568054), (-2.179929, 0.645724), (-12.84019, 3.803438), (-0.468267, 1.868054), (0.0, 0.0), (0.0, 1.268054), (0.0, 1.268054), (-0.468267, 1.268054), (-1.32946, 1.063551), (-11.989721, 4.221264), (-0.468267, 1.868054)]] },
    Sheet { name: "obtusemirrorlevel", mirrored: true, o: 3.0, at_the_level: true, angle: 112.0, moved: [[(0.35, -2.85), (0.35, -0.35), (0.35, -0.35), (0.0, -0.35), (-0.87632, -0.24012), (-6.130612, 1.594761), (0.0, 0.3), (0.0, 0.0), (0.0, 0.0), (0.0, 0.0), (0.0, 0.0), (-0.445825, -0.067752), (-5.700118, 1.767129), (0.0, 0.3)], [(0.7, -5.7), (0.7, -0.7), (0.7, -0.7), (0.0, -0.7), (-1.711662, -0.622329), (-12.371923, 2.535384), (0.0, 0.6), (0.0, 0.0), (0.0, 0.0), (0.0, 0.0), (0.0, 0.0), (-0.861193, -0.204503), (-11.521454, 2.95321), (0.0, 0.6)]] },
];

const CORNER: At = (21.0, -17.0);
const UPRIGHT: f64 = 27.0;
const LEVEL: f64 = 39.0;
const RADIUS: f64 = 8.0;
const SLANT: f64 = 58.0;

fn chain(sk: &mut Sketch, at: [At; 7], mirrored: bool) -> ([EntityId; 4], Vec<EntityId>) {
    let p: Vec<EntityId> = at.iter().map(|p| sk.add_point(DVec2::new(p.0, p.1) * MM)).collect();
    let level_end = sk.add_point(DVec2::new(at[3].0, at[3].1) * MM);
    let slant_start = sk.add_point(DVec2::new(at[4].0, at[4].1) * MM);
    let up = sk.add_line_between(p[0], p[1]).unwrap();
    let level = sk.add_line_between(p[2], p[3]).unwrap();
    let arc = if mirrored { sk.add_arc_between(p[6], slant_start, level_end) } else { sk.add_arc_between(p[6], level_end, slant_start) }.unwrap();
    let slant = sk.add_line_between(p[4], p[5]).unwrap();
    for (a, b) in [(p[1], p[2]), (p[3], level_end), (slant_start, p[4])] {
        sk.add_constraint(ConstraintKind::Coincident { a, b }).unwrap();
    }
    ([up, level, arc, slant], p)
}

#[test]
fn a_bent_sheet_held_nowhere_follows_the_line_that_leads() {
    for s in SHEETS {
        let mut sk = Sketch::new();
        let (sin, cos) = s.angle.to_radians().sin_cos();
        let m = if s.mirrored { -1.0 } else { 1.0 };
        let at = |x: f64, y: f64| (CORNER.0 + m * x, CORNER.1 + y);
        let drawn = |o: f64| {
            let r = RADIUS - o;
            let near = (LEVEL + sin * r, RADIUS - cos * r);
            [at(o, UPRIGHT), at(o, o), at(o, o), at(LEVEL, o), at(near.0, near.1), at(near.0 + cos * SLANT, near.1 + sin * SLANT), at(LEVEL, RADIUS)]
        };
        let (own, mut points) = chain(&mut sk, drawn(0.0), s.mirrored);
        let (copy, copied) = chain(&mut sk, drawn(s.o), s.mirrored);
        points.extend(copied);
        let was: Vec<DVec2> = points.iter().map(|p| sk.point(*p).unwrap()).collect();
        let [up, level, arc, slant] = own;
        for kind in [
            ConstraintKind::Vertical { a: up, b: None },
            ConstraintKind::Horizontal { a: level, b: None },
            ConstraintKind::Tangent { a: level, b: arc },
            ConstraintKind::Tangent { a: arc, b: slant },
        ] {
            sk.add_constraint(kind).unwrap();
        }
        // The upright runs to the corner, so its copy inside lies left of it, mirrored right; the arc's inside is the
        // smaller radius either way.
        for (i, side) in [(1, 1.0), (2, -m), (3, 1.0)] {
            sk.add_constraint(ConstraintKind::OffsetPair { source: own[i], copy: copy[i], master_source: up, master_copy: copy[0], side }).unwrap();
        }
        let (a, b) = if s.at_the_level { (level, copy[1]) } else { (up, copy[0]) };
        let sizes = [
            (ConstraintKind::Distance { a, b, value: s.o.abs() * MM, mode: DistanceMode::Center }, 0.7 * MM),
            (ConstraintKind::Length { curve: up, value: UPRIGHT * MM }, -5.0 * MM),
            (ConstraintKind::Radius { curve: arc, value: RADIUS * MM }, 1.3 * MM),
            (ConstraintKind::Angle { a: level, b: slant, value: s.angle.to_radians() }, -11f64.to_radians()),
        ];
        let sizes: Vec<(ConstraintId, f64)> = sizes.into_iter().map(|(kind, by)| (sk.add_constraint(kind).unwrap(), by)).collect();
        assert_eq!(sk.solve().status, SolveStatus::Solved, "{}", s.name);
        for (p, was) in points.iter().zip(&was) {
            assert!(sk.point(*p).unwrap().distance(*was) < 1e-9, "{}: drawn as it is solved", s.name);
        }
        for (share, live) in [0.5, 1.0].into_iter().zip(s.moved) {
            let mut sk = sk.clone();
            for (size, by) in &sizes {
                let drawn = sk.measure(*size).unwrap();
                sk.set_dimension_value(*size, drawn + by * share).unwrap();
            }
            let report = sk.solve_with(&SolveOptions { constructive: true, ..Default::default() });
            assert_eq!(report.status, SolveStatus::Solved, "{} at {share}", s.name);
            for (i, (p, live)) in points.iter().zip(live).enumerate() {
                let moved = (sk.point(*p).unwrap() - was[i]) / MM;
                assert!(moved.distance(DVec2::new(live.0, live.1)) < 2e-3, "{} at {share}, point {i}: {moved} (live {live:?})", s.name);
            }
        }
    }
}
