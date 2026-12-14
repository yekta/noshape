//! Evaluation helpers for drawing and picking: tessellation, closest point,
//! distance and bounding boxes of entities.

use crate::entities::EntityKind;
use crate::geom::{BBox, Curve2, ScreenMetric};
use crate::ids::EntityId;
use crate::sketch::Sketch;
use crate::solver::{ConstraintState, SolveReport};
use glam::DVec2;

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
            // (At the same distance a real curve wins over a construction one under it: live2
            // ev1214-sketch-hover-state-matrix s377, a line lying on a construction line, the click on both takes the line.)
            let tie = |b: &(u8, f64, EntityId)| (d - b.1).abs() <= radius * 1e-6;
            let real_over = |b: &(u8, f64, EntityId)| pri == b.0 && tie(b) && !e.construction && self.entity(b.2).is_some_and(|x| x.construction);
            let nearer = |b: &(u8, f64, EntityId)| (pri, d) < (b.0, b.1) && !(pri == b.0 && tie(b) && e.construction && self.entity(b.2).is_some_and(|x| !x.construction));
            if best.is_none_or(|b| nearer(&b) || real_over(&b)) {
                best = Some((pri, d, e.id));
            }
        }
        best.map(|b| b.2)
    }
}
