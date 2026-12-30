//! Evaluation helpers for drawing and picking: tessellation, closest point,
//! distance and bounding boxes of entities.

use crate::entities::{Entity, EntityKind};
use crate::geom::{BBox, Curve2, ScreenMetric};
use crate::ids::EntityId;
use crate::sketch::Sketch;
use crate::solver::{ConstraintState, SolveReport};
use glam::DVec2;

/// How much farther than a line a circle may be and still be picked over it, of the pick's reach (about 2 of 7.8 px).
const CIRCLE_OVER_LINE: f64 = 0.25;

/// The part of a click's reach within which a line and a circle are equally near.
const AS_NEAR: f64 = 0.02;

impl Sketch {
    /// Polyline approximation of an entity with chordal deviation `<= tol`
    /// (a point yields a single vertex).
    pub fn tessellate(&self, id: EntityId, tol: f64) -> Vec<DVec2> {
        if let Some(p) = self.point(id) {
            return vec![p];
        }
        self.curve(id).map(|c| c.tessellate(tol)).unwrap_or_default()
    }

    /// Closest point on an entity to `p` and its distance.
    pub fn closest_point(&self, id: EntityId, p: DVec2) -> Option<(DVec2, f64)> {
        if let Some(q) = self.point(id) {
            return Some((q, (q - p).length()));
        }
        let (_, q, d) = self.curve(id)?.closest(p);
        Some((q, d))
    }

    /// Distance from `p` to an entity.
    pub fn distance_to(&self, id: EntityId, p: DVec2) -> Option<f64> {
        self.closest_point(id, p).map(|x| x.1)
    }

    /// Bounding box of an entity.
    pub fn entity_bbox(&self, id: EntityId) -> Option<BBox> {
        if let Some(q) = self.point(id) {
            return Some(BBox { min: q, max: q });
        }
        Some(self.curve(id)?.bbox())
    }

    /// Hover picking: the entity nearest to `p` within `radius`. Points win
    /// over curves when both are within the radius.
    pub fn pick(&self, p: DVec2, radius: f64) -> Option<EntityId> {
        self.pick_impl(p, radius, None, None, None)
    }

    /// [`Self::pick`] with `radius` measured on screen (`screen`: the view's [`ScreenMetric`]; none, in the sketch).
    pub fn pick_on_screen(&self, p: DVec2, radius: f64, screen: Option<&ScreenMetric>) -> Option<EntityId> {
        self.pick_impl(p, radius, None, screen, None)
    }

    /// Sketch selection prefers movable points to fully constrained points
    /// when both fall within the pick radius. Curves still follow points.
    pub fn pick_with_report(&self, p: DVec2, radius: f64, report: &SolveReport) -> Option<EntityId> {
        self.pick_impl(p, radius, Some(report), None, None)
    }

    /// [`Self::pick_with_report`] with `radius` measured on screen.
    pub fn pick_with_report_on_screen(&self, p: DVec2, radius: f64, report: &SolveReport, screen: Option<&ScreenMetric>) -> Option<EntityId> {
        self.pick_impl(p, radius, Some(report), screen, None)
    }

    /// [`Self::pick_with_report_on_screen`] with a point reached where `point_in` holds for it (live's pick square)
    /// instead of within `radius`; curves as before.
    pub fn pick_on_screen_in(&self, p: DVec2, radius: f64, report: Option<&SolveReport>, screen: Option<&ScreenMetric>, point_in: &dyn Fn(DVec2) -> bool) -> Option<EntityId> {
        self.pick_impl(p, radius, report, screen, Some(point_in))
    }

    /// How far entity `id` is from `p` on screen: points and lines exactly, other curves from their point nearest
    /// `p` in the sketch.
    pub fn screen_distance_to(&self, id: EntityId, p: DVec2, screen: &ScreenMetric) -> Option<f64> {
        if let Some(q) = self.point(id) {
            return Some(screen.len(q - p));
        }
        match self.curve(id)? {
            Curve2::Line { a, b } => Some(screen.len(screen.closest_on_segment(a, b, p) - p)),
            c => Some(screen.len(c.closest(p).1 - p)),
        }
    }

    /// How far entity `id` is from `p` by live's pick, the smallest square round `p` on screen that reaches it (its
    /// half side): points and lines exactly, other curves through a polyline within 1% of their distance (a spline
    /// square-near but not nearest straight out: qa mmq-14's 5.9 px off is 5.5 px by the square).
    pub fn screen_box_distance_to(&self, id: EntityId, p: DVec2, screen: &ScreenMetric) -> Option<f64> {
        if let Some(q) = self.point(id) {
            return Some(screen.box_len(q - p));
        }
        match self.curve(id)? {
            Curve2::Line { a, b } => Some(screen.box_distance_to_segment(a, b, p)),
            c => {
                let (_, q, d) = c.closest(p);
                let tol = (d * 0.01).max(c.size() * 1e-4);
                Some(c.tessellate(tol).windows(2).fold(screen.box_len(q - p), |m, w| m.min(screen.box_distance_to_segment(w[0], w[1], p))))
            }
        }
    }

    fn pick_impl(&self, p: DVec2, radius: f64, report: Option<&SolveReport>, screen: Option<&ScreenMetric>, point_in: Option<&dyn Fn(DVec2) -> bool>) -> Option<EntityId> {
        let mut best: Option<(u8, f64, EntityId)> = None;
        let mut near: Vec<(f64, &Entity)> = Vec::new();
        let reach = screen.map_or(radius, |s| s.reach(radius));
        // (A used spline's poles aren't drawn: a click 1 mm from one took it, not the spline lit.)
        let hidden = self.hidden_poles();
        for e in self.entities().filter(|e| !hidden.contains(&e.id)) {
            let square = point_in.zip(self.point(e.id));
            if square.is_some_and(|(f, q)| !f(q)) {
                continue;
            }
            let Some(bb) = self.entity_bbox(e.id) else { continue };
            if square.is_none() && !bb.expanded(reach).contains(p) {
                continue;
            }
            let d = match screen {
                Some(s) => self.screen_distance_to(e.id, p, s),
                None => self.distance_to(e.id, p),
            };
            let Some(d) = d else { continue };
            if square.is_none() && d > radius {
                continue;
            }
            let pri = if e.kind() == EntityKind::Point {
                u8::from(report.is_some_and(|r| r.state(e.id) == Some(ConstraintState::FullyConstrained)))
            } else { 2 };
            if matches!(e.kind(), EntityKind::Circle | EntityKind::Line) {
                near.push((d, e));
            }
            // (At the same distance a real curve wins over a construction one under it: live2
            // ev1214-sketch-hover-state-matrix s377, a line lying on a construction line, the click on both takes the line.)
            let tie = |b: &(u8, f64, EntityId)| (d - b.1).abs() <= radius * 1e-6;
            let real_over = |b: &(u8, f64, EntityId)| pri == b.0 && tie(b) && !e.construction && self.entity(b.2).is_some_and(|x| x.construction);
            // (Of drawn points joined at one place the first drawn, not the one a rounding error nearer: live2
            // hm1223-feel-hook s237, a line's end under the arc drawn on from it; 25 more takes' joints.)
            if let Some(b) = best.as_mut()
                && let Some((q, o)) = self.point(e.id).zip(self.point(b.2))
                && q.distance(o) <= radius * 1e-4
                && self.entity(b.2).is_some_and(|x| x.construction == e.construction && x.external == e.external)
            {
                b.0 = b.0.min(pri);
                continue;
            }
            let nearer = |b: &(u8, f64, EntityId)| (pri, d) < (b.0, b.1) && !(pri == b.0 && tie(b) && e.construction && self.entity(b.2).is_some_and(|x| !x.construction));
            if best.is_none_or(|b| nearer(&b) || real_over(&b)) {
                best = Some((pri, d, e.id));
            }
        }
        let (_, d, id) = best?;
        Some(self.of_circle_and_line(id, d, radius, &near))
    }

    /// Of a circle and a line about as near a click the construction one, else the circle, though the line is nearer (live2
    /// hm1223-circleoverside2, 32 of 34 clicks at a polygon side's middle: 1.6 px between them). `taken` is `d` off, `near`
    /// the circles and lines in reach.
    fn of_circle_and_line(&self, taken: EntityId, d: f64, radius: f64, near: &[(f64, &Entity)]) -> EntityId {
        let Some(t) = self.entity(taken).filter(|t| matches!(t.kind(), EntityKind::Circle | EntityKind::Line)) else { return taken };
        let rank = |e: &Entity| (e.construction, e.kind() == EntityKind::Circle);
        let over = |(x, e): &&(f64, &Entity)| e.kind() != t.kind() && !(e.construction && t.construction) && x - d <= radius * CIRCLE_OVER_LINE && rank(e) > rank(t);
        near.iter().filter(over).min_by(|a, b| a.0.total_cmp(&b.0)).map_or(taken, |(_, e)| e.id)
    }

    /// Of `curves`, all in reach of Offset's click on a point, the one it takes by their distances `off`: the nearest, a
    /// line over a circle as near, but a construction circle over a line it is about as near as (live
    /// ev1215-probe-offset-click-space-c: by a polygon side's middle the side once its circle is a normal one). `radius` is
    /// the click's reach.
    pub fn curve_taken(&self, curves: impl IntoIterator<Item = EntityId>, radius: f64, off: impl Fn(EntityId) -> Option<f64>) -> Option<EntityId> {
        let near: Vec<(f64, &Entity)> = curves.into_iter().filter_map(|e| Some((off(e)?, self.entity(e)?))).collect();
        let nearest = |of: &dyn Fn(&Entity) -> bool| near.iter().filter(|(_, e)| of(e)).min_by(|a, b| a.0.total_cmp(&b.0)).copied();
        let (d, e) = nearest(&|_| true)?;
        let line = nearest(&|e| e.kind() == EntityKind::Line).filter(|(x, _)| x - d <= radius * AS_NEAR);
        let (d, e) = line.filter(|_| e.kind() == EntityKind::Circle).unwrap_or((d, e));
        let circle = nearest(&|e| e.kind() == EntityKind::Circle && e.construction).filter(|(x, _)| x - d <= radius * CIRCLE_OVER_LINE);
        Some(circle.filter(|_| e.kind() == EntityKind::Line && !e.construction).map_or(e.id, |(_, c)| c.id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Live2 hm1223-feel-hook s237: a click at the joint of a line and the arc drawn on from its end takes the line's end,
    /// drawn first, also where the arc's own end lies a rounding error nearer; the Origin's point gives way to a drawn one.
    #[test]
    fn of_joined_points_the_first_drawn_is_picked() {
        for off in [0.0, 1e-9, -1e-9] {
            let mut sk = Sketch::new();
            let line = sk.add_line(DVec2::new(100.0, 20.0), DVec2::new(35.0, 20.0));
            let arc = sk.add_arc(DVec2::new(35.0, 45.0), DVec2::new(35.0 + off, 20.0), DVec2::new(35.0, 70.0));
            let (first, own) = (sk.endpoints(line).unwrap().1, sk.endpoints(arc).unwrap().0);
            for p in [DVec2::new(34.8, 20.3), DVec2::new(35.2, 20.3), DVec2::new(35.0, 19.6)] {
                let got = sk.pick(p, 2.5);
                assert_eq!(got, Some(first), "{off} {p}: the arc's own is {own:?}");
            }
        }
        let mut sk = Sketch::new();
        let origin = sk.use_external_point(DVec2::ZERO);
        sk.set_construction(origin, true).unwrap();
        let line = sk.add_line(DVec2::ZERO, DVec2::new(40.0, 0.0));
        assert_eq!(sk.pick(DVec2::new(0.2, 0.3), 2.5), Some(sk.endpoints(line).unwrap().0));
    }

    /// Live2 hm1223-circleoverside2 (3.63 px/mm): a circle touching a line at its middle, clicked 11 px along it, from 1 px
    /// outside to 3 px beyond the line: a construction curve over a solid one, a solid circle over a solid line; farther
    /// off (4.9 px between them) the nearer.
    #[test]
    fn a_circle_wins_over_a_line_it_touches_unless_the_line_is_construction() {
        for (circle_cons, line_cons, circle_first, circle_wins) in [(true, false, true, true), (false, false, true, true), (false, false, false, true), (false, true, true, false)] {
            let mut sk = Sketch::new();
            let mut circle = None;
            if circle_first {
                circle = Some(sk.add_circle(DVec2::ZERO, 38.0));
            }
            let line = sk.add_line(DVec2::new(38.0, -60.0), DVec2::new(38.0, 60.0));
            let circle = circle.unwrap_or_else(|| sk.add_circle(DVec2::ZERO, 38.0));
            sk.set_construction(circle, circle_cons).unwrap();
            sk.set_construction(line, line_cons).unwrap();
            for x in [-1.0, 0.0, 1.0, 2.0, 3.0] {
                assert_eq!(sk.pick(DVec2::new(38.0 + x, 11.0), 7.8), Some(if circle_wins { circle } else { line }), "{circle_cons} {line_cons} {x}");
            }
            assert_eq!(sk.pick(DVec2::new(38.0, 20.0), 7.8), Some(line), "4.9 px off the circle, on the line");
        }
    }

    /// Offset's click on a point: a construction circle over the polygon's side the pointer is on (live
    /// ev1214-probe-sketch-offset-how s41: 0.7 px off the circle), the side with its circle farther off; with the circle a
    /// normal one the side where both are as near (live ev1215-probe-offset-click-space-c-polygon-circle-plain s43), else the
    /// nearer.
    #[test]
    fn of_the_curves_at_a_point_only_a_construction_circle_is_taken_over_a_line() {
        let mut sk = Sketch::new();
        let made = sk.polygon(DVec2::new(-29.7394, -19.964), DVec2::new(-19.8263, -19.964), 6, false).unwrap();
        let (side, circle) = (made.curves[0], made.construction[0]);
        let px = 0.275365;
        for construction in [true, false] {
            sk.set_construction(circle, construction).unwrap();
            let by_kind = if construction { circle } else { side };
            for (x, y, taken) in [(-20.0, -20.0, by_kind), (-19.6, -20.0, by_kind), (-19.8263, -22.0, by_kind), (-19.8263, -24.5, side), (-20.4, -22.5, circle)] {
                let p = DVec2::new(x, y);
                for curves in [[side, circle], [circle, side]] {
                    assert_eq!(sk.curve_taken(curves, 10.0 * px, |e| sk.distance_to(e, p)), Some(taken), "construction {construction} {p}");
                }
            }
        }
    }

    /// A line that ends on a circle, clicked at its end: the line where both are as near, also beside the end the nearer;
    /// a construction circle is taken over it.
    #[test]
    fn a_line_that_ends_on_a_circle_is_taken_at_its_end() {
        let mut sk = Sketch::new();
        let circle = sk.add_circle(DVec2::ZERO, 20.0);
        let line = sk.add_line(DVec2::new(50.0, 0.0), DVec2::new(20.0, 0.0));
        let at = |sk: &Sketch, x: f64, y: f64| sk.curve_taken([circle, line], 2.0, |e| sk.distance_to(e, DVec2::new(x, y))).unwrap();
        for (x, y, taken) in [(20.0, 0.0, line), (20.3, 0.0, line), (19.7, 0.0, line), (20.4, 0.1, line), (20.0, 0.5, circle)] {
            assert_eq!(at(&sk, x, y), taken, "{x} {y}");
        }
        sk.set_construction(circle, true).unwrap();
        assert_eq!(at(&sk, 20.3, 0.0), circle);
    }
}
