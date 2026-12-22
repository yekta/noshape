//! A fit spline's handle dragged with the spline or one of its points selected, or its arm dragged whole.

use crate::constraints::ConstraintKind;
use crate::entities::Geometry;
use crate::ids::EntityId;
use crate::nurbs::span_weight;
use crate::shapes::Replaced;
use crate::sketch::Sketch;
use crate::solver::{DragHandle, SolveReport};
use glam::DVec2;
use std::f64::consts::TAU;

struct Spline {
    points: Vec<DVec2>,
    /// The end derivatives' length and angle.
    ends: [DVec2; 2],
}

impl Spline {
    /// The handle tip at end `e` (0 the start) and its derivatives by each point, by the derivative's length and angle.
    fn tip(&self, e: usize) -> (DVec2, Vec<[DVec2; 2]>, [DVec2; 2]) {
        let p = &self.points;
        let spans: Vec<(f64, DVec2)> = p.windows(2).map(|w| {
            let (d, weight) = (w[1] - w[0], span_weight(w[1] - w[0]));
            (weight, d.normalize_or_zero() / (2.0 * weight))
        }).collect();
        let total: f64 = spans.iter().map(|s| s.0).sum();
        let own = if e == 0 { 0 } else { spans.len() - 1 };
        let (at, sign) = if e == 0 { (0, 1.0) } else { (p.len() - 1, -1.0) };
        let k = spans[own].0 / (3.0 * total);
        let unit = DVec2::from_angle(self.ends[e].y) * sign;
        let arm = unit * self.ends[e].x;
        let mut by_point = vec![[DVec2::ZERO; 2]; p.len()];
        for (i, (_, slope)) in spans.iter().enumerate() {
            let share = if i == own { total - spans[own].0 } else { -spans[own].0 };
            let change = *slope * (share / (3.0 * total * total));
            for (q, s) in [(i, -1.0), (i + 1, 1.0)] {
                by_point[q][0] += arm * (change.x * s);
                by_point[q][1] += arm * (change.y * s);
            }
        }
        by_point[at][0].x += 1.0;
        by_point[at][1].y += 1.0;
        (p[at] + arm * k, by_point, [unit * k, arm.perp() * k])
    }

    /// The tips in `targets` brought to their places by the least change of the free coordinates and the end
    /// derivatives: a derivative's length counts as a point's move, a full turn of it as `size`.
    fn reach(&mut self, targets: &[(usize, DVec2)], free: &[[bool; 2]], size: f64) -> Option<()> {
        let turn = (TAU / size).powi(2);
        let m = targets.len() * 2;
        for _ in 0..12 {
            let mut rows: Vec<Vec<f64>> = vec![Vec::new(); m];
            let mut miss = nalgebra::DVector::zeros(m);
            for (t, (e, to)) in targets.iter().enumerate() {
                let (tip, by_point, by_end) = self.tip(*e);
                for c in 0..2 {
                    miss[2 * t + c] = to[c] - tip[c];
                    let row = &mut rows[2 * t + c];
                    row.extend(by_point.iter().flatten().map(|d| d[c]));
                    row.extend((0..2).flat_map(|o| by_end.map(|d| if o == *e { d[c] } else { 0.0 })));
                }
            }
            if miss.amax() < 1e-13 {
                return Some(());
            }
            let weights: Vec<f64> = free.iter().flatten().map(|f| if *f { 1.0 } else { 0.0 }).chain([1.0, turn, 1.0, turn]).collect();
            let normal = nalgebra::DMatrix::from_fn(m, m, |a, b| rows[a].iter().zip(&rows[b]).zip(&weights).map(|((x, y), w)| x * y * w).sum());
            let pull = normal.lu().solve(&miss)?;
            let step = |v: usize| weights[v] * (0..m).map(|r| rows[r][v] * pull[r]).sum::<f64>();
            let n = self.points.len();
            for (i, p) in self.points.iter_mut().enumerate() {
                *p += DVec2::new(step(2 * i), step(2 * i + 1));
            }
            for (e, d) in self.ends.iter_mut().enumerate() {
                *d += DVec2::new(step(2 * (n + e)), step(2 * (n + e) + 1));
            }
        }
        let missed = targets.iter().map(|(e, to)| (self.tip(*e).0 - *to).length()).fold(0.0, f64::max);
        (missed < 1e-9 && self.points.iter().all(|p| p.is_finite())).then_some(())
    }
}

impl Sketch {
    /// A fit spline's handle tip dragged with the spline or some of its points selected, or its arm dragged by its line,
    /// solved as live does (live2 splarmpath: 11 drags to 5e-5 mm; armdrag2): the dragged and the selected points move
    /// by the drag, the rest of the spline gives way by the least change, its other end derivative kept. Live solves
    /// each pointer move from the last one's result: `start` is the sketch at the press. `None`, nothing changed,
    /// where the drag isn't one of these or more than a level or plumb line on the spline's points holds it.
    pub fn drag_spline_handle(&mut self, start: Option<&Sketch>, handles: &[(DragHandle, DVec2)]) -> Option<SolveReport> {
        let (held, before) = self.place_spline_by_handle(start, handles)?;
        let report = self.drag_from_here(&held);
        if !report.drag_solved {
            self.put_back(before);
            return None;
        }
        Some(report)
    }

    /// True for a fit spline's handle, its tip or its arm.
    pub fn is_spline_handle(&self, handle: DragHandle) -> bool {
        match handle {
            DragHandle::Point(p) => self.entities().filter_map(|e| e.spline_handles()).any(|(a, b)| p == a || p == b),
            DragHandle::Entity { id, .. } => self.is_spline_arm(id),
        }
    }

    /// The spline's points where [`Self::drag_spline_handle`] puts them, and the geometry replaced.
    fn place_spline_by_handle(&mut self, start: Option<&Sketch>, handles: &[(DragHandle, DVec2)]) -> Option<(Vec<(DragHandle, DVec2)>, Replaced)> {
        let start = start.unwrap_or(self);
        let (&(first, to), along) = handles.split_first()?;
        let (pressed, grab) = match first {
            DragHandle::Point(p) => (p, None),
            DragHandle::Entity { id, grab } => (id, Some(grab)),
        };
        let (spline, points, tips) = self.entities().find_map(|e| match &e.geometry {
            Geometry::FitSpline { points, handles: Some((a, b)) } if !e.external && points.len() > 1 && points.first() != points.last() => {
                let own = if grab.is_some() { self.handle_arms(e.id).contains(&Some(pressed)) } else { [*a, *b].contains(&pressed) };
                own.then(|| (e.id, points.clone(), [*a, *b]))
            }
            _ => None,
        })?;
        if grab.is_none() && along.is_empty() {
            return None;
        }
        let end = match grab {
            None => usize::from(pressed == tips[1]),
            Some(_) => usize::from(self.endpoints(pressed)?.1 == tips[1]),
        };
        let mut moved: Vec<(EntityId, DVec2)> = match grab {
            None => vec![(pressed, to)],
            Some(grab) => {
                let p = if end == 0 { points[0] } else { points[points.len() - 1] };
                [p, tips[end]].into_iter().map(|q| Some((q, start.point(q)? + to - grab))).collect::<Option<_>>()?
            }
        };
        for (h, at) in along {
            match *h {
                DragHandle::Entity { id, .. } if id == spline => {}
                DragHandle::Point(q) if (points.contains(&q) || tips.contains(&q)) && at.is_finite() => {
                    if !moved.iter().any(|(m, _)| *m == q) {
                        moved.push((q, *at));
                    }
                }
                _ => return None,
            }
        }
        let arms: Vec<EntityId> = self.handle_arms(spline).into_iter().flatten().collect();
        let fixed: Vec<EntityId> = tips.iter().chain(&arms).chain([&spline]).copied().collect();
        if self.constraints().any(|c| c.driving && c.kind.entities().iter().any(|e| fixed.contains(e))) {
            return None;
        }
        let mut free = Vec::new();
        for p in &points {
            let held = self.held_axes(*p, &fixed)?;
            let to = moved.iter().find(|(m, _)| m == p).map(|m| m.1);
            if let Some(to) = to {
                let by = to - self.point(*p)?;
                if (0..2).any(|c| held[c] && by[c].abs() > 1e-12) {
                    return None;
                }
            }
            free.push(held.map(|h| !h && to.is_none()));
        }
        let now: Vec<DVec2> = points.iter().map(|p| self.point(*p)).collect::<Option<_>>()?;
        let (d0, d1) = self.fit_spline_end_derivatives(spline)?;
        let polar = |d: DVec2| DVec2::new(d.length(), d.to_angle());
        let mut s = Spline { points: now.clone(), ends: [polar(d0), polar(d1)] };
        let size = (start.point(points[points.len() - 1])? - start.point(points[0])?).length();
        if size < 1e-9 || now.windows(2).any(|w| w[0] == w[1]) || s.ends.iter().any(|d| d.x < 1e-12) {
            return None;
        }
        let to = |id: EntityId| moved.iter().find(|(m, _)| *m == id).map(|(_, to)| *to);
        for (p, at) in points.iter().zip(&mut s.points) {
            *at = to(*p).unwrap_or(*at);
        }
        let targets: Vec<(usize, DVec2)> = (0..2).filter_map(|e| Some((e, to(tips[e])?))).collect();
        s.reach(&targets, &free, size)?;
        let placed: Vec<(EntityId, DVec2)> = points.iter().copied().zip(s.points.iter().copied()).chain([(tips[0], s.tip(0).0), (tips[1], s.tip(1).0)]).collect();
        let before: Replaced = placed.iter().filter_map(|(id, _)| Some((*id, self.entity(*id)?.geometry.clone()))).collect();
        for (id, at) in &placed {
            self.set_point(*id, *at).ok()?;
        }
        Some((placed.into_iter().map(|(id, at)| (DragHandle::Point(id), at)).collect(), before))
    }

    /// The coordinates level and plumb relations hold a spline's point `p` at; `None` where anything else is on it.
    fn held_axes(&self, p: EntityId, own: &[EntityId]) -> Option<[bool; 2]> {
        let mut at = self.coincident_class(p);
        at.push(p);
        let mut held = [at.iter().any(|q| self.entity(*q).is_some_and(|e| e.external)); 2];
        let lines: Vec<EntityId> = self.entities().filter(|e| !own.contains(&e.id) && e.point_refs().iter().any(|q| at.contains(q))).map(|e| e.id).collect();
        if lines.iter().any(|l| !matches!(self.entity(*l).map(|e| &e.geometry), Some(Geometry::Line { .. }))) {
            return None;
        }
        for c in self.constraints().filter(|c| c.driving) {
            let on = c.kind.entities();
            if !on.iter().any(|e| at.contains(e) || lines.contains(e)) {
                continue;
            }
            match c.kind {
                ConstraintKind::Horizontal { .. } => held[1] = true,
                ConstraintKind::Vertical { .. } => held[0] = true,
                ConstraintKind::Coincident { a, b } if at.contains(&a) == at.contains(&b) && !lines.contains(&a) && !lines.contains(&b) => {}
                _ => return None,
            }
        }
        Some(held)
    }
}
