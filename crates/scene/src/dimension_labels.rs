//! Sketch dimension labels that go with their geometry, as live's: it keeps a label by where it sits in its dimension
//! (labelRatio, labelDistance, labelAngle), not by a place on the plane.

use glam::{DMat2, DVec2};
use noshape_model::sketch_feature::SketchData;
use noshape_sketch::{ConstraintId, ConstraintKind, Curve2, DistanceMode, EntityId, EntityKind, Sketch};

use crate::sketch_mode::{line_of, offset_gap, rep_point};

/// What a label is placed by: it sits at `at` + `axes` × its own two numbers, which stay as the geometry changes, then
/// as much further from `at` as `reach` has grown.
#[derive(Clone, Copy, Debug)]
struct Frame {
    at: DVec2,
    axes: DMat2,
    reach: f64,
}

impl Frame {
    /// A linear dimension: the ratio along `span`, the distance across it (live2 hm1222-dimfollow: a LENGTH of 30 typed 60
    /// keeps its label a quarter along and 10 mm above).
    fn linear(at: DVec2, span: DVec2, across: DVec2) -> Self {
        Self { at, axes: DMat2::from_cols(span, across), reach: 0.0 }
    }

    /// Round `centre`: the angle from `ray`, the distance in lengths of `ray`.
    fn round(centre: DVec2, ray: DVec2) -> Self {
        Self::linear(centre, ray, ray.perp())
    }

    /// `flips`: an angle's lines measured backwards ([`Sketch::angle_flips`]).
    fn of(sk: &Sketch, k: &ConstraintKind, flips: (bool, bool)) -> Option<Self> {
        let along = |a: DVec2, b: DVec2| Some(Self::linear(a, b - a, (b - a).try_normalize()?.perp()));
        match *k {
            ConstraintKind::Distance { a, b, mode: DistanceMode::Centerline, .. } => {
                let axis_last = sk.kind(b) == Some(EntityKind::Line) && sk.entity(b).is_some_and(|e| e.construction);
                let (other, axis) = if axis_last { (a, b) } else { (b, a) };
                let (q, (l0, l1)) = (rep_point(sk, other)?, line_of(sk, axis)?);
                Some(Self::linear(q, noshape_sketch::reflect(q, l0, l1) - q, (l1 - l0).try_normalize()?))
            }
            ConstraintKind::Distance { a, b, mode, .. } => {
                if let Some((p, q, along)) = offset_gap(sk, a, b) {
                    return Some(Self::linear(p, q - p, along));
                }
                let (mut at, mut span) = between(sk, a, b)?;
                let across = match line_of(sk, a).or_else(|| line_of(sk, b)) {
                    Some((l0, l1)) => {
                        let d = (l1 - l0).try_normalize()?;
                        span = d.perp() * span.dot(d.perp());
                        d
                    }
                    None => span.try_normalize()?.perp(),
                };
                // Measured to the circles' rims.
                let (sa, sb) = match mode {
                    DistanceMode::Minimum => (1.0, 1.0),
                    DistanceMode::Maximum => (-1.0, -1.0),
                    DistanceMode::NearFar => (1.0, -1.0),
                    _ => (0.0, 0.0),
                };
                let u = span.try_normalize()?;
                at += u * radius(sk, a) * sa;
                span -= u * (radius(sk, a) * sa + radius(sk, b) * sb);
                Some(Self::linear(at, span, across))
            }
            // Its height from the first point (live2 hm1222-dimfollow: the second one dragged up leaves it).
            ConstraintKind::HorizontalDistance { a, b, .. } => between(sk, a, b).map(|(at, d)| Self::linear(at, DVec2::new(d.x, 0.0), DVec2::Y)),
            ConstraintKind::VerticalDistance { a, b, .. } => between(sk, a, b).map(|(at, d)| Self::linear(at, DVec2::new(0.0, d.y), DVec2::X)),
            ConstraintKind::Length { curve, .. } | ConstraintKind::Rho { conic: curve, .. } => match sk.curve(curve)? {
                Curve2::Line { a, b } => along(a, b),
                // Its distance from the centre in mm, whatever the radius (live2 hm1222-dimfollow3: r 10.13 typed 20
                // leaves it 20 mm from the centre, 50 deg past the arc's start).
                Curve2::Arc { center, start_angle, .. } => Some(Self::round(center, DVec2::from_angle(start_angle))),
                c => {
                    let (t0, t1) = c.domain();
                    along(c.point(t0), c.point(t1))
                }
            },
            // The angle round the centre, the distance in radii (live2 hm1221-userflow4 s321: 3.855 mm typed 5 takes the
            // label from 30.3 to 39.5 px).
            ConstraintKind::Radius { curve, .. } | ConstraintKind::Diameter { curve, .. } => match sk.curve(curve)? {
                Curve2::Circle { center, radius } | Curve2::Arc { center, radius, .. } => Some(Self::round(center, DVec2::X * radius)),
                _ => None,
            },
            ConstraintKind::EllipseRadius { ellipse, major: is_major, .. } => match sk.curve(ellipse)? {
                Curve2::Ellipse { center, major, minor } | Curve2::EllipticalArc { center, major, minor, .. } => {
                    along(center, center + if is_major { major } else { major.try_normalize()?.perp() * minor })
                }
                _ => None,
            },
            ConstraintKind::ArcAngle { arc, .. } => match sk.curve(arc)? {
                Curve2::Arc { center, start_angle, .. } => Some(Self::round(center, DVec2::from_angle(start_angle))),
                _ => None,
            },
            // The angle from the first line, the distance from the vertex less the mean of the lines' midpoints' (live2
            // hm1222-dimfollow3: a line of 40.2 dragged to 56.8 takes the label from 25.1 to 29.3; a typed angle leaves it),
            // a midpoint behind the vertex as the angle measures its line counting less (hm1229-dim-behindcorner).
            ConstraintKind::Angle { a, b, .. } => {
                let ((a0, a1), (b0, b1)) = (line_of(sk, a)?, line_of(sk, b)?);
                let (da, db) = ((a1 - a0).try_normalize()?, (b1 - b0).try_normalize()?);
                let den = da.perp_dot(db);
                (den.abs() > 1e-9).then(|| {
                    let corner = a0 + da * ((b0 - a0).perp_dot(db) / den);
                    let out = |mid: DVec2, d: DVec2, flip: bool| if flip { (corner - mid).dot(d) } else { (mid - corner).dot(d) };
                    let reach = (out((a0 + a1) / 2.0, da, flips.0) + out((b0 + b1) / 2.0, db, flips.1)) / 2.0;
                    Self { reach, ..Self::round(corner, da) }
                })
            }
            _ => None,
        }
    }

    /// Where a label that was at `label` here goes with the dimension as `now`.
    fn carried(&self, now: &Self, label: DVec2) -> Option<DVec2> {
        // (Of no size, it has no ratio to keep.)
        let own = self.axes.inverse() * (label - self.at);
        let out = now.axes * own;
        let to = now.at + out + out.normalize_or_zero() * (now.reach - self.reach);
        (self.axes.determinant().abs() > 1e-15 && to.is_finite()).then_some(to)
    }
}

/// From the first entity's place to the second's, a line's its midpoint (the distance across is measured from the first:
/// live2 hm1222-dimfollow3, the second of two parallel lines dragged at an end leaves the label, the first one's end
/// dragged 11 mm takes it 5.5).
fn between(sk: &Sketch, a: EntityId, b: EntityId) -> Option<(DVec2, DVec2)> {
    let place = |e: EntityId| line_of(sk, e).map(|(l0, l1)| (l0 + l1) / 2.0).or_else(|| rep_point(sk, e));
    let at = place(a)?;
    Some((at, place(b)? - at))
}

fn radius(sk: &Sketch, e: EntityId) -> f64 {
    match sk.curve(e) {
        Some(Curve2::Circle { radius, .. } | Curve2::Arc { radius, .. }) => radius,
        _ => 0.0,
    }
}

/// The placed labels of a sketch and the dimensions they sit on, before an edit.
#[derive(Clone, Debug, Default)]
pub struct LabelPlaces(Vec<Place>);

#[derive(Clone, Debug)]
struct Place {
    dimension: ConstraintId,
    label: [f64; 2],
    /// [`Frame::of`]'s.
    flips: (bool, bool),
    frame: Frame,
}

impl LabelPlaces {
    pub fn of(data: &SketchData) -> Self {
        let sk = &data.sketch;
        let place = |(id, l): (&u32, &[f64; 2])| {
            let c = sk.constraint(ConstraintId(*id))?;
            let set = (c.hints.flip_a, c.hints.flip_b);
            let flips = if c.hints.sector { set } else { sk.angle_flips(c.id, DVec2::from_array(*l)).unwrap_or(set) };
            Some(Place { dimension: c.id, label: *l, flips, frame: Frame::of(sk, &c.kind, flips)? })
        };
        Self(data.dimension_labels.iter().filter_map(place).collect())
    }

    /// Moves each label with its dimension, now as in `data`. One moved since (dragged, or carried already) stays.
    pub fn carry(&self, data: &mut SketchData) {
        for Place { dimension: id, label: was, flips, frame: before } in &self.0 {
            let Some(now) = data.sketch.constraint(*id).and_then(|c| Frame::of(&data.sketch, &c.kind, *flips)) else { continue };
            if now.at == before.at && now.axes == before.axes && now.reach == before.reach {
                continue;
            }
            if let Some(l) = data.dimension_labels.get_mut(&id.0)
                && l == was
                && let Some(to) = before.carried(&now, DVec2::from_array(*was))
            {
                *l = to.to_array();
            }
        }
    }
}

/// `edit` with the labels going along with what it moves.
pub fn carrying_labels<R>(data: &mut SketchData, edit: impl FnOnce(&mut SketchData) -> R) -> R {
    let labels = LabelPlaces::of(data);
    let r = edit(data);
    labels.carry(data);
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    const MM: f64 = 1e-3;

    fn v(x: f64, y: f64) -> DVec2 {
        DVec2::new(x, y) * MM
    }

    /// A sketch with a dimension labelled at `label` (mm), and its constraint.
    fn labelled(build: impl FnOnce(&mut Sketch) -> ConstraintKind, label: DVec2) -> (SketchData, ConstraintId) {
        let mut d = SketchData::default();
        let kind = build(&mut d.sketch);
        let cid = d.sketch.add_constraint(kind).unwrap();
        d.dimension_labels.insert(cid.0, label.to_array());
        (d, cid)
    }

    /// The label (mm) once `points` (now, then) moved.
    fn after(d: &mut SketchData, cid: ConstraintId, points: &[(DVec2, DVec2)]) -> DVec2 {
        carrying_labels(d, |d| {
            let moves: Vec<_> = points.iter().flat_map(|(p, q)| {
                let ids: Vec<_> = d.sketch.entities().filter(|e| e.kind() == EntityKind::Point && d.sketch.point(e.id).is_some_and(|x| x.distance(*p) < 1e-9)).map(|e| e.id).collect();
                assert!(!ids.is_empty(), "a point at {p:?}");
                ids.into_iter().map(|id| (id, *q))
            }).collect();
            for (id, q) in moves {
                d.sketch.set_point(id, q).unwrap();
            }
        });
        DVec2::from_array(d.dimension_labels[&cid.0]) / MM
    }

    fn near(a: DVec2, x: f64, y: f64) {
        assert!(a.distance(DVec2::new(x, y)) < 1e-6, "{a:?}, not {x} {y}");
    }

    /// Live2 hm1222-dimfollow: 30 typed 60, the free end moving out; then the line dragged whole.
    #[test]
    fn a_lengths_label_keeps_its_ratio_along_and_its_distance_across() {
        let (mut d, cid) = labelled(|s| ConstraintKind::Length { curve: s.add_line(v(-70.0, 25.0), v(-40.0, 25.0)), value: 0.03 }, v(-62.5, 35.0));
        near(after(&mut d, cid, &[(v(-70.0, 25.0), v(-100.0, 25.0))]), -85.0, 35.0);
        near(after(&mut d, cid, &[(v(-100.0, 25.0), v(-87.0, 41.0)), (v(-40.0, 25.0), v(-27.0, 41.0))]), -72.0, 51.0);
        // Turned a quarter, it turns along.
        near(after(&mut d, cid, &[(v(-27.0, 41.0), v(-87.0, 101.0))]), -97.0, 56.0);
    }

    /// The same take: the points' horizontal distance typed 60, the second point dragged up.
    #[test]
    fn a_horizontal_distances_label_keeps_its_height_from_the_first_point() {
        let build = |s: &mut Sketch| ConstraintKind::HorizontalDistance { a: s.add_point(v(-70.0, -35.0)), b: s.add_point(v(-40.0, -25.0)), value: 0.03 };
        let (mut d, cid) = labelled(build, v(-62.5, -47.0));
        near(after(&mut d, cid, &[(v(-70.0, -35.0), v(-100.0, -35.0))]), -85.0, -47.0);
        near(after(&mut d, cid, &[(v(-100.0, -35.0), v(-92.0, -35.0)), (v(-40.0, -25.0), v(-32.0, -13.0))]), -77.0, -47.0);
    }

    /// The same take: two parallel lines' distance typed 30, then the second line dragged, the first held level with it.
    #[test]
    fn a_label_between_parallel_lines_goes_across_with_them_and_along_with_the_first() {
        let build = |s: &mut Sketch| {
            let (a, b) = (s.add_line(v(20.0, 20.0), v(50.0, 20.0)), s.add_line(v(20.0, 35.0), v(50.0, 35.0)));
            ConstraintKind::Distance { a, b, value: 0.015, mode: DistanceMode::Center }
        };
        let (mut d, cid) = labelled(build, v(58.0, 24.0));
        near(after(&mut d, cid, &[(v(20.0, 35.0), v(20.0, 50.0)), (v(50.0, 35.0), v(50.0, 50.0))]), 58.0, 28.0);
        let moved = [(v(20.0, 20.0), v(20.0, 32.0)), (v(50.0, 20.0), v(50.0, 32.0)), (v(20.0, 50.0), v(31.0, 62.0)), (v(50.0, 50.0), v(61.0, 62.0))];
        near(after(&mut d, cid, &moved), 58.0, 40.0);
    }

    /// Live2 hm1222-dimfollow3: along two parallel lines the label is kept in mm from the first one's midpoint.
    #[test]
    fn a_label_between_parallel_lines_follows_the_first_ones_midpoint() {
        let build = |s: &mut Sketch| {
            let (a, b) = (s.add_line(v(0.0, 0.0), v(40.0, 0.0)), s.add_line(v(0.0, 20.0), v(40.0, 20.0)));
            ConstraintKind::Distance { a, b, value: 0.02, mode: DistanceMode::Center }
        };
        let (mut d, cid) = labelled(build, v(25.0, 10.0));
        near(after(&mut d, cid, &[(v(0.0, 0.0), v(-13.8, 0.0))]), 18.1, 10.0);
        near(after(&mut d, cid, &[(v(40.0, 0.0), v(29.0, 0.0))]), 12.6, 10.0);
        near(after(&mut d, cid, &[(v(0.0, 20.0), v(-13.8, 20.0)), (v(40.0, 20.0), v(29.0, 20.0))]), 12.6, 10.0);
    }

    /// Live2 hm1222-dimfollow3: an angle's label keeps its angle from the first line, and its distance from the corner
    /// less the mean of the two lines' midpoints'.
    #[test]
    fn an_angles_label_keeps_its_angle_and_goes_out_as_its_lines_grow() {
        let build = |s: &mut Sketch| {
            let (a, b) = (s.add_line(v(0.0, 0.0), v(40.0, 0.0)), s.add_line(v(0.0, 0.0), v(0.0, 30.0)));
            ConstraintKind::Angle { a, b, value: std::f64::consts::FRAC_PI_2 }
        };
        let (mut d, cid) = labelled(build, v(12.0, 5.0));
        // The second line turned, as long as it was; then the first one 16 longer, and turned a quarter.
        near(after(&mut d, cid, &[(v(0.0, 30.0), v(18.0, 24.0))]), 12.0, 5.0);
        near(after(&mut d, cid, &[(v(40.0, 0.0), v(56.0, 0.0))]), 12.0 * 17.0 / 13.0, 5.0 * 17.0 / 13.0);
        near(after(&mut d, cid, &[(v(56.0, 0.0), v(0.0, 56.0))]), -5.0 * 17.0 / 13.0, 12.0 * 17.0 / 13.0);
    }

    /// Live2 hm1229-dim-behindcorner: the first line of 40 typed 70 and 15 scales the second (35.4) along; then the second
    /// alone pulled to 63.6. Inside the corner and behind it (315) both midpoints count out, beside it the one of the
    /// line measured past its end counts in.
    #[test]
    fn an_angles_label_beside_its_corner_goes_in_as_the_line_behind_grows() {
        let from_first = |deg: f64| DVec2::from_angle((deg - 90.0).to_radians());
        let end = |mid: f64| (DVec2::new(1.0, -1.0) * std::f64::consts::FRAC_1_SQRT_2 * mid * 2.0 + DVec2::new(0.0, 40.0)) * MM;
        for (corner, measured, deg, at, places) in [
            ("inside", 45.0, 22.58, 27.96, [42.10, 16.19, 35.02]),
            ("right", 135.0, 112.66, 28.05, [27.18, 28.77, 35.11]),
            ("behind", 315.0, 201.96, 27.98, [42.11, 16.20, 35.04]),
            ("left", 135.0, -67.37, 27.74, [28.61, 27.02, 20.68]),
        ] {
            let build = |s: &mut Sketch| {
                let (a, b) = (s.add_line(v(0.0, 40.0), v(0.0, 0.0)), s.add_line(v(0.0, 40.0), end(17.69)));
                ConstraintKind::Angle { a, b, value: f64::to_radians(measured) }
            };
            let vertex = DVec2::new(0.0, 40.0);
            let place = vertex + from_first(deg) * at;
            for ((first, second), want) in [(35.0, 30.96), (7.5, 6.63), (20.0, 31.81)].into_iter().zip(places) {
                let (mut d, cid) = labelled(build, place * MM);
                d.sketch.orient_angle_sector(cid, place * MM);
                let to = after(&mut d, cid, &[(v(0.0, 0.0), v(0.0, 40.0 - 2.0 * first)), (end(17.69), end(second))]) - vertex;
                assert!(to.distance(from_first(deg) * want) < 0.03, "{corner}: {} mm out, not {want}", to.length());
            }
        }
    }

    /// Live2 hm1222-dimfollow3: an arc length's label keeps its angle from the arc's start and its mm from the centre.
    #[test]
    fn an_arc_lengths_label_keeps_its_distance_from_the_centre() {
        let build = |s: &mut Sketch| {
            let curve = s.add_arc(v(0.0, 0.0), v(10.0, 0.0), v(0.0, 10.0));
            ConstraintKind::Length { curve, value: 0.0157 }
        };
        let (mut d, cid) = labelled(build, v(12.0, 16.0));
        // Twice the radius, the start turned a quarter.
        near(after(&mut d, cid, &[(v(10.0, 0.0), v(0.0, 20.0)), (v(0.0, 10.0), v(-20.0, 0.0))]), -16.0, 12.0);
    }

    /// A point's distance to a line of none has no ratio: the label stays, and one placed by hand since is left alone.
    #[test]
    fn a_label_stays_without_a_size_or_once_moved_by_hand() {
        let build = |s: &mut Sketch| {
            let (a, b) = (s.add_point(v(10.0, 0.0)), s.add_line(v(0.0, 0.0), v(40.0, 0.0)));
            ConstraintKind::Distance { a, b, value: 0.0, mode: DistanceMode::Center }
        };
        let (mut d, cid) = labelled(build, v(15.0, 5.0));
        near(after(&mut d, cid, &[(v(10.0, 0.0), v(10.0, 20.0))]), 15.0, 5.0);
        let labels = LabelPlaces::of(&d);
        d.dimension_labels.insert(cid.0, v(1.0, 2.0).to_array());
        let p = d.sketch.entities().find(|e| d.sketch.point(e.id).is_some_and(|x| x.distance(v(10.0, 20.0)) < 1e-9)).unwrap().id;
        d.sketch.set_point(p, v(10.0, 30.0)).unwrap();
        labels.carry(&mut d);
        near(DVec2::from_array(d.dimension_labels[&cid.0]) / MM, 1.0, 2.0);
    }
}
