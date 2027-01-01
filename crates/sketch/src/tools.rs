//! Sketch editing tools: trim, extend, split, offset, fillet, mirror, linear
//! and circular patterns, transform and use/convert (external geometry).
//!
//! Tools keep constraints consistent where reasonable: new endpoints created
//! at intersections are constrained onto the cutting curve (or share the
//! cutting curve's endpoint), dimensions that no longer make sense on a
//! trimmed curve (length, arc angle, midpoint, symmetric, fix, equal length)
//! are removed, and split pieces stay related (collinear / equal radius).

use crate::constraints::{reflect, ConstraintKind};
use crate::entities::{EntityKind, Geometry};
use crate::geom::{ccw_sweep, norm_angle, BBox, Curve2};
use crate::ids::{ConstraintId, EntityId};
use crate::intersect::intersect;
use crate::nurbs::Nurbs;
use crate::offset::{Link, RunOn};
use crate::offset_room::{Room, room};
use crate::sketch::{Result, Sketch, SketchError};
use glam::DVec2;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};

/// What an editing operation changed.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditResult {
    pub created: Vec<EntityId>,
    pub removed: Vec<EntityId>,
    pub modified: Vec<EntityId>,
    pub constraints_added: Vec<ConstraintId>,
    pub constraints_removed: Vec<ConstraintId>,
}

/// Rigid / similarity transforms for [`Sketch::transform`].
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Transform {
    Translate(DVec2),
    Rotate { center: DVec2, angle: f64 },
    Scale { center: DVec2, factor: f64 },
}

impl Transform {
    pub fn apply(&self, p: DVec2) -> DVec2 {
        match *self {
            Transform::Translate(d) => p + d,
            Transform::Rotate { center, angle } => center + DVec2::from_angle(angle).rotate(p - center),
            Transform::Scale { center, factor } => center + (p - center) * factor,
        }
    }
    /// Applies the linear part to a vector.
    pub fn apply_vec(&self, v: DVec2) -> DVec2 {
        match *self {
            Transform::Translate(_) => v,
            Transform::Rotate { angle, .. } => DVec2::from_angle(angle).rotate(v),
            Transform::Scale { factor, .. } => v * factor,
        }
    }
    fn scale(&self) -> f64 {
        match *self {
            Transform::Scale { factor, .. } => factor.abs(),
            _ => 1.0,
        }
    }
}

/// (point map, entity map) produced when copying entities.
type CopyMaps = (BTreeMap<EntityId, EntityId>, Vec<(EntityId, EntityId)>);

#[derive(Clone, Copy, Debug)]
struct Cut {
    t: f64,
    p: DVec2,
    other: EntityId,
    at_point: Option<EntityId>,
}

impl EditResult {
    /// Adds what a following operation changed.
    pub fn absorb(&mut self, other: EditResult) {
        self.created.extend(other.created);
        self.removed.extend(other.removed);
        self.modified.extend(other.modified);
        self.constraints_added.extend(other.constraints_added);
        self.constraints_removed.extend(other.constraints_removed);
        self.created.retain(|c| !self.removed.contains(c));
    }

    fn merge_removed(&mut self, ids: Vec<EntityId>) {
        for id in ids {
            if !self.removed.contains(&id) {
                self.removed.push(id);
            }
        }
        self.created.retain(|c| !self.removed.contains(c));
    }
}

impl Sketch {
    pub(crate) fn tool_tol(&self) -> f64 {
        1e-9 * self.bbox().size().max_element().max(1.0)
    }

    fn curve_ids(&self) -> Vec<EntityId> {
        self.entities().filter(|e| e.kind() != EntityKind::Point).map(|e| e.id).collect()
    }

    /// Intersections of entity `id` with every other curve (sorted by parameter); none within `corner` of a chain's
    /// corner (where two other curves end: live sktools-1118, a line passing ~1 px by one doesn't cross there).
    fn cuts(&self, id: EntityId, corner: f64) -> Vec<Cut> {
        let tol = self.tool_tol();
        let Some(c) = self.curve(id) else { return Vec::new() };
        let bb = c.bbox().expanded(tol);
        let mut out: Vec<Cut> = Vec::new();
        for other in self.curve_ids() {
            // (Nor a spline's handle arms: live2 ev1214-sketch-trim-spline s30 trims a spline whose start arm touches it.)
            if other == id || self.entity(other).is_some_and(|e| e.handle_of.is_some()) {
                continue;
            }
            let Some(oc) = self.curve(other) else { continue };
            if !oc.bbox().expanded(tol).intersects(&bb) {
                continue;
            }
            for x in intersect(&c, &oc, tol) {
                let at_point = self.endpoints(other).and_then(|(s, e)| {
                    [s, e].into_iter().find(|p| self.point(*p).is_some_and(|q| (q - x.point).length() <= 4.0 * tol))
                });
                out.push(Cut { t: x.t1, p: x.point, other, at_point });
            }
            // Live (skasm circle-trim-cons-1125): a circle's or arc's centre lying on the curve is a boundary too.
            let round = matches!(self.kind(other), Some(EntityKind::Circle | EntityKind::Arc));
            if let Some(centre) = self.entity(other).filter(|_| round).and_then(|e| e.center())
                && let Some(q) = self.point(centre) {
                    let (t, p, d) = c.closest(q);
                    if d <= 4.0 * tol {
                        out.push(Cut { t, p, other, at_point: Some(centre) });
                    }
                }
        }
        if corner > 0.0 {
            // (curve, end) of every other curve; a corner is where two of them end, the curve passing within `corner`.
            let ends: Vec<(EntityId, DVec2)> = self.curve_ids().into_iter().filter(|o| *o != id).filter_map(|o| Some((o, self.endpoints(o)?))).flat_map(|(o, (a, b))| [(o, a), (o, b)]).filter_map(|(o, p)| Some((o, self.point(p)?))).collect();
            let near = |q: DVec2| ends.iter().filter(|(_, e)| (*e - q).length() <= 4.0 * tol).map(|(o, _)| *o).collect::<Vec<_>>();
            let corners: Vec<(DVec2, Vec<EntityId>)> = ends.iter().map(|(_, e)| (*e, near(*e))).filter(|(e, at)| at.len() >= 2 && c.closest(*e).2 <= corner).collect();
            // (Its crossings with those curves near the corner: a shallow pass meets them a few px away.)
            out.retain(|x| !corners.iter().any(|(q, at)| at.contains(&x.other) && (*q - x.p).length() <= 20.0 * corner));
        }
        out.sort_by(|a, b| a.t.total_cmp(&b.t));
        let mut dedup: Vec<Cut> = Vec::new();
        for x in out {
            if let Some(last) = dedup.last()
                && (last.p - x.p).length() <= 4.0 * tol {
                    continue;
                }
            dedup.push(x);
        }
        dedup
    }

    pub(crate) fn add_c(&mut self, res: &mut EditResult, k: ConstraintKind) {
        if let Ok(id) = self.add_constraint(k) {
            res.constraints_added.push(id);
        }
    }

    /// Point entity at a cut: the cutting curve's endpoint if it is there, otherwise a new point on the cutting curve's
    /// midpoint point, or on the curve itself.
    fn point_at_cut(&mut self, cut: &Cut, res: &mut EditResult) -> EntityId {
        if let Some(p) = cut.at_point {
            return p;
        }
        let p = self.add_point(cut.p);
        res.created.push(p);
        let on = self.midpoint_at(cut).unwrap_or(cut.other);
        self.add_c(res, ConstraintKind::Coincident { a: p, b: on });
        p
    }

    /// The midpoint point of the cutting curve, when the cut is there: the new end is tied to it, not to the curve (live2
    /// hm1223-arcscorner--t2: an upright level with two sides' midpoints, trimmed at both, can't slide along them).
    fn midpoint_at(&self, cut: &Cut) -> Option<EntityId> {
        let tol = 4.0 * self.tool_tol();
        self.constraints().find_map(|c| match c.kind {
            ConstraintKind::Midpoint { point, curve } if curve == cut.other && self.point(point).is_some_and(|q| (q - cut.p).length() <= tol) => Some(point),
            _ => None,
        })
    }

    /// Marks the Coincident [`Self::point_at_cut`] gave a fit spline's new end `p` as [`crate::constraints::Hints::trim_snap`].
    fn mark_trim_snap(&mut self, id: EntityId, p: EntityId, cut: &Cut, res: &EditResult) {
        if cut.at_point.is_some() || !matches!(self.entity(id).map(|e| &e.geometry), Some(Geometry::FitSpline { handles: Some(_), .. })) {
            return;
        }
        let made = res.constraints_added.iter().copied().find(|c| self.constraint(*c).is_some_and(|c| c.kind == ConstraintKind::Coincident { a: p, b: cut.other }));
        if let Some(c) = made.and_then(|c| self.constraint_mut_silent(c)) {
            c.hints.trim_snap = true;
        }
    }

    /// Marks the Coincident [`Self::point_at_cut`] gave a line's new end `p` as [`crate::constraints::Hints::on_cutter`].
    fn mark_on_cutter(&mut self, id: EntityId, p: EntityId, cut: &Cut, res: &EditResult) {
        if cut.at_point.is_some() || self.kind(id) != Some(EntityKind::Line) {
            return;
        }
        let made = res.constraints_added.iter().copied().find(|c| self.constraint(*c).is_some_and(|c| c.kind == ConstraintKind::Coincident { a: p, b: cut.other }));
        if let Some(c) = made.and_then(|c| self.constraint_mut_silent(c)) {
            c.hints.on_cutter = true;
        }
    }

    /// Removes constraints that no longer make sense after an entity was
    /// shortened/extended.
    fn drop_shape_constraints(&mut self, id: EntityId, res: &mut EditResult) {
        let is_line = self.kind(id) == Some(EntityKind::Line);
        let ids: Vec<ConstraintId> = self
            .constraints()
            .filter(|c| c.kind.entities().contains(&id))
            .filter(|c| match c.kind {
                ConstraintKind::Length { .. }
                | ConstraintKind::ArcAngle { .. }
                | ConstraintKind::Midpoint { .. }
                | ConstraintKind::Fix { .. } => true,
                ConstraintKind::Symmetric { .. } => !is_line,
                ConstraintKind::Equal { .. } => is_line,
                _ => false,
            })
            .map(|c| c.id)
            .collect();
        for cid in ids {
            if self.remove_constraint(cid).is_ok() {
                res.constraints_removed.push(cid);
            }
        }
        // A trimmed line stays the mirror image of its copy, its ends free (live2 hm1224-ses-arcprofile s151).
        let mirrored: Vec<ConstraintId> = self.constraints().filter(|c| is_line && matches!(c.kind, ConstraintKind::Symmetric { a, b, .. } if a == id || b == id)).map(|c| c.id).collect();
        for cid in mirrored {
            if let Some(c) = self.constraint_mut_silent(cid) {
                c.hints.lines_only = true;
            }
        }
    }

    /// Removes the given points if no entity references them anymore.
    fn remove_orphans(&mut self, pts: &[EntityId], res: &mut EditResult) {
        for p in pts {
            if self.kind(*p) == Some(EntityKind::Point) && self.users_of_point(*p).is_empty() {
                // keep standalone points that the user created on purpose only
                // if they carry no relation to the removed geometry: a removed
                // curve endpoint is always dropped here.
                let before: Vec<ConstraintId> = self.constraints_on(*p);
                let removed = self.remove_entities(&[*p]);
                res.constraints_removed.extend(before);
                res.merge_removed(removed);
            }
        }
    }

    /// Geometry of the part `[t0, t1]` of entity `id` with endpoints `p0`, `p1`.
    fn piece_geometry(&mut self, id: EntityId, t0: f64, t1: f64, p0: EntityId, p1: EntityId, res: &mut EditResult) -> Result<Geometry> {
        let e = self.entity(id).ok_or(SketchError::UnknownEntity(id))?.clone();
        let curve = self.curve(id).ok_or(SketchError::UnknownEntity(id))?;
        Ok(match &e.geometry {
            Geometry::Line { .. } => Geometry::Line { start: p0, end: p1 },
            Geometry::Arc { center, .. } | Geometry::Circle { center, .. } => Geometry::Arc { center: *center, start: p0, end: p1 },
            Geometry::Ellipse { center, major, minor } | Geometry::EllipticalArc { center, major, minor, .. } => {
                Geometry::EllipticalArc { center: *center, major: *major, minor: *minor, start: p0, end: p1 }
            }
            Geometry::Conic { .. } => {
                let Curve2::Nurbs(n) = &curve else { unreachable!() };
                let sub = n.sub_curve(t0, t1);
                let w = sub.weights.clone().unwrap_or(vec![1.0; 3]);
                let wn = w[1] / (w[0] * w[2]).sqrt();
                let ctrl = self.add_point(sub.ctrl[1]);
                res.created.push(ctrl);
                Geometry::Conic { start: p0, control: ctrl, end: p1, rho: wn / (1.0 + wn) }
            }
            // A fit spline with end handles stays one, through its piece's ends and the fit points between, its handles
            // giving it the piece's end tangents (live2 ev1214-sketch-trim-spline s30: a spline from the cut to its old
            // end, its derivatives the piece's).
            Geometry::FitSpline { points, handles: Some(_) } => {
                let Curve2::Nurbs(n) = &curve else { unreachable!() };
                let old: Vec<DVec2> = points.iter().map(|p| self.point(*p).ok_or(SketchError::UnknownEntity(*p))).collect::<Result<_>>()?;
                let (ub, _) = crate::nurbs::fit_params(&old);
                let eps = 1e-9;
                let inner: Vec<(EntityId, f64)> = points.iter().zip(&ub).filter(|(_, u)| **u > t0 + eps && **u < t1 - eps).map(|(p, u)| (*p, *u)).collect();
                let ids: Vec<EntityId> = std::iter::once(p0).chain(inner.iter().map(|(p, _)| *p)).chain(std::iter::once(p1)).collect();
                let pts: Vec<DVec2> = std::iter::once(n.point(t0)).chain(inner.iter().map(|(p, _)| self.point(*p).unwrap_or_default())).chain(std::iter::once(n.point(t1))).collect();
                let ts: Vec<f64> = std::iter::once(t0).chain(inner.iter().map(|(_, u)| *u)).chain(std::iter::once(t1)).collect();
                // (Per unit of the new 0-1 parameter: the old one's run over an end span against the new one's.)
                let (nu, _) = crate::nurbs::fit_params(&pts);
                let k = pts.len() - 1;
                let d0 = n.eval_ders(t0)[1] * ((ts[1] - ts[0]) / nu[1].max(1e-12));
                let d1 = n.eval_ders(t1)[1] * ((ts[k] - ts[k - 1]) / (1.0 - nu[k - 1]).max(1e-12));
                let (hp0, hp1) = crate::nurbs::handles_for_ends(&pts, d0, d1);
                let (h0, h1) = (self.add_point(hp0), self.add_point(hp1));
                res.created.extend([h0, h1]);
                Geometry::FitSpline { points: ids, handles: Some((h0, h1)) }
            }
            Geometry::BSpline { .. } | Geometry::FitSpline { .. } => {
                let Curve2::Nurbs(n) = &curve else { unreachable!() };
                let sub = n.sub_curve(t0, t1);
                let m = sub.ctrl.len();
                let mut control = vec![p0];
                for q in &sub.ctrl[1..m - 1] {
                    let pid = self.add_point(*q);
                    res.created.push(pid);
                    control.push(pid);
                }
                control.push(p1);
                Geometry::BSpline { control, degree: sub.degree, knots: sub.knots, weights: sub.weights }
            }
            Geometry::Point { .. } => return Err(SketchError::InvalidGeometry("points cannot be trimmed".into())),
        })
    }

    /// Replaces entity `id` by its part `[t0, t1]`.
    fn apply_interval(&mut self, id: EntityId, t0: f64, t1: f64, p0: EntityId, p1: EntityId, res: &mut EditResult) -> Result<()> {
        let old_refs = self.entity(id).ok_or(SketchError::UnknownEntity(id))?.point_refs();
        let g = self.piece_geometry(id, t0, t1, p0, p1, res)?;
        self.replace_geometry(id, g);
        res.modified.push(id);
        // The piece's handles are new: the old arms go with the old handles (left, they held the old end and handle
        // tips onto the piece and pulled it and the cutting line off: live2 ev1214-sketch-trim-spline s30).
        let arms = self.release_handle_arms(id);
        if !arms.is_empty() {
            let removed = self.remove_entities(&arms);
            res.merge_removed(removed);
            self.add_handle_arms(id);
        }
        self.keep_midpoint_of_ends(id, &old_refs);
        self.drop_shape_constraints(id, res);
        let kept = self.hand_over_trimmed_ends(&old_refs, id, res);
        let gone: Vec<EntityId> = old_refs.into_iter().filter(|p| !kept.contains(p)).collect();
        self.remove_orphans(&gone, res);
        Ok(())
    }

    /// A point at a line's midpoint stays halfway between the ends the line had before a trim (live
    /// ev1214-sketch-trim-horizontal-first-cross-left-part-13-click s30: Midpoint kept, the old end left as a Point on the
    /// trimmed line; an arc's goes, -trim-arc-right-part-cut-by-line s42).
    fn keep_midpoint_of_ends(&mut self, id: EntityId, ends: &[EntityId]) {
        let (Some(EntityKind::Line), &[s, e]) = (self.kind(id), ends) else { return };
        let mids: Vec<(ConstraintId, EntityId)> = self.constraints().filter_map(|c| match c.kind {
            ConstraintKind::Midpoint { point, curve } if curve == id => Some((c.id, point)),
            _ => None,
        }).collect();
        for (c, point) in mids {
            let _ = self.retarget_constraint(c, ConstraintKind::MidpointOf { point, a: s, b: e });
        }
    }

    /// Live (rq-1128 trim of a rectangle's edge, sketchToolType TRIM): a trimmed-off end's corner stays Coincident on
    /// the trimmed curve. A corner point shared with another curve does so itself; a separate end passes it to the point
    /// it was Coincident with, the end's other point Coincidents (the origin's) moving onto that point. An end held by
    /// another relation (Horizontal to the origin) stays a Point, Coincident on the trimmed curve (live te150g-p2b);
    /// those are returned.
    fn hand_over_trimmed_ends(&mut self, ends: &[EntityId], id: EntityId, res: &mut EditResult) -> Vec<EntityId> {
        let kept = self.entity(id).map(|e| e.point_refs()).unwrap_or_default();
        let mut stay = Vec::new();
        // (A spline doesn't run on past its new end: the corner would pull its other curves there.)
        let ends_there = matches!(self.kind(id), Some(EntityKind::BSpline | EntityKind::FitSpline | EntityKind::Conic));
        for s in ends.iter().filter(|s| !kept.contains(s)) {
            if self.kind(*s) != Some(EntityKind::Point) {
                continue;
            }
            let users = self.users_of_point(*s);
            // (A trimmed middle's far piece takes the end over, its corner too: the pieces are related as a whole, live2
            // hm1223-feel-bracket s54.)
            // (Two pieces of one offset, cut at a tight bend, have no corner there.)
            if !users.is_empty() && !ends_there && !users.iter().any(|u| res.created.contains(u) || self.same_offset(*u, id)) {
                self.add_c(res, ConstraintKind::Coincident { a: *s, b: id });
            }
            if !users.is_empty() {
                continue;
            }
            let is_point = |sk: &Self, e: EntityId| sk.kind(e) == Some(EntityKind::Point);
            let partners: Vec<(ConstraintId, EntityId)> = self.constraints_on(*s).into_iter().filter_map(|c| match self.constraint(c)?.kind {
                ConstraintKind::Coincident { a, b } if a == *s && is_point(self, b) => Some((c, b)),
                ConstraintKind::Coincident { a, b } if b == *s && is_point(self, a) => Some((c, a)),
                _ => None,
            }).collect();
            let held = self.constraints_on(*s).into_iter().any(|c| self.constraint(c).is_some_and(|k| !matches!(k.kind, ConstraintKind::Coincident { .. })));
            if partners.is_empty() && held {
                self.add_c(res, ConstraintKind::Coincident { a: *s, b: id });
                stay.push(*s);
                continue;
            }
            let Some(&(corner, heir)) = partners.iter().find(|(_, q)| self.entity(*q).is_some_and(|e| !e.external)) else { continue };
            if self.retarget_constraint(corner, ConstraintKind::Coincident { a: heir, b: id }).is_err() {
                continue;
            }
            for (c, q) in partners.into_iter().filter(|(c, _)| *c != corner) {
                let _ = self.retarget_constraint(c, ConstraintKind::Coincident { a: q, b: heir });
            }
            // (A mirrored end's Symmetric and a line's Midpoint too, live2 hm1224-ses-arcprofile s151.)
            for c in self.constraints_on(*s) {
                let moved = |p: EntityId| if p == *s { heir } else { p };
                let kind = match self.constraint(c).map(|k| k.kind.clone()) {
                    Some(ConstraintKind::Symmetric { a, b, axis }) => ConstraintKind::Symmetric { a: moved(a), b: moved(b), axis },
                    Some(ConstraintKind::MidpointOf { point, a, b }) => ConstraintKind::MidpointOf { point, a: moved(a), b: moved(b) },
                    _ => continue,
                };
                let _ = self.retarget_constraint(c, kind);
            }
        }
        stay
    }

    /// A curve trimmed away whole leaves each end that is Horizontal or Vertical with another point as a Point, one level
    /// with the curve's own centre now with the point the centre was on (live ea167-trim, ea167-trim-line-first).
    fn remove_trimmed_whole(&mut self, id: EntityId, ends: [EntityId; 2]) -> Vec<EntityId> {
        let own = self.entity(id).map(|e| e.point_refs()).unwrap_or_default();
        let goes = |sk: &Self, p: EntityId| own.contains(&p) && sk.users_of_point(p).iter().all(|u| *u == id);
        let mut stay = Vec::new();
        for (c, kind) in self.constraints().map(|c| (c.id, c.kind.clone())).collect::<Vec<_>>() {
            let (ConstraintKind::Horizontal { a, b: Some(b) } | ConstraintKind::Vertical { a, b: Some(b) }) = kind else { continue };
            let Some((end, other)) = [(a, b), (b, a)].into_iter().find(|(p, _)| ends.contains(p)) else { continue };
            let heir = if !goes(self, other) { other } else if ends.contains(&other) { continue } else {
                let on = self.constraints().find_map(|k| match k.kind {
                    ConstraintKind::Coincident { a, b } if a == other => Some(b),
                    ConstraintKind::Coincident { a, b } if b == other => Some(a),
                    _ => None,
                });
                let Some(on) = on.filter(|p| self.kind(*p) == Some(EntityKind::Point)) else { continue };
                on
            };
            let level = if matches!(kind, ConstraintKind::Horizontal { .. }) { ConstraintKind::Horizontal { a: end, b: Some(heir) } } else { ConstraintKind::Vertical { a: end, b: Some(heir) } };
            if heir == other || self.retarget_constraint(c, level).is_ok() {
                stay.push(end);
            }
        }
        self.remove_entities_but(&[id], &stay)
    }

    /// Creates a new entity for the part `[t0, t1]` of `id`.
    fn new_piece(&mut self, id: EntityId, t0: f64, t1: f64, p0: EntityId, p1: EntityId, res: &mut EditResult) -> Result<EntityId> {
        let construction = self.entity(id).ok_or(SketchError::UnknownEntity(id))?.construction;
        let g = self.piece_geometry(id, t0, t1, p0, p1, res)?;
        let nid = self.add_entity(g, construction, false)?;
        res.created.push(nid);
        Ok(nid)
    }

    /// Live (behaviours "skb (10-25) sketch trim constraints"): the two
    /// pieces of a curve trimmed in its middle are Coincident curve to curve.
    fn relate_pieces(&mut self, a: EntityId, b: EntityId, res: &mut EditResult) {
        match self.kind(a) {
            Some(EntityKind::Line) | Some(EntityKind::Arc) => self.add_c(res, ConstraintKind::Coincident { a, b }),
            Some(EntityKind::EllipticalArc) => self.add_c(res, ConstraintKind::Equal { a, b }),
            _ => {}
        }
    }

    /// The parameter interval [`Sketch::trim`] would remove at `pick` (for
    /// periodic curves `t1` may pass the period end): the Trim tool's hover
    /// highlights only that piece (live, qa5 sketch tools).
    pub fn trim_span(&self, id: EntityId, pick: DVec2) -> Option<(f64, f64)> {
        self.trim_span_near(id, pick, 0.0)
    }

    /// [`Sketch::trim_span`] with crossings within `corner` of a chain's corner not counted.
    pub fn trim_span_near(&self, id: EntityId, pick: DVec2, corner: f64) -> Option<(f64, f64)> {
        let c = self.curve(id)?;
        let tp = c.closest(pick).0;
        let (a, b) = c.domain();
        let cuts = self.cuts(id, corner);
        if c.is_periodic() {
            let period = b - a;
            let mut ts: Vec<f64> = cuts.iter().map(|x| a + (x.t - a).rem_euclid(period)).collect();
            ts.sort_by(f64::total_cmp);
            if ts.len() < 2 {
                return Some((a, b));
            }
            let lo = ts.iter().rev().find(|t| **t < tp).copied().unwrap_or(*ts.last()?);
            let hi = ts.iter().find(|t| **t > tp).copied().unwrap_or(ts[0]);
            return Some(if lo < hi { (lo, hi) } else { (lo, hi + period) });
        }
        let eps = 1e-9 * (b - a);
        let inner: Vec<f64> = cuts.iter().map(|x| x.t).filter(|t| *t > a + eps && *t < b - eps).collect();
        let lo = inner.iter().rev().find(|t| **t < tp).copied().unwrap_or(a);
        let hi = inner.iter().find(|t| **t > tp).copied().unwrap_or(b);
        Some((lo, hi))
    }

    /// Whether no other curve meets curve `id`: Trim deletes it whole, and its hover lights nothing (live2
    /// sketch-hover-state-gaps-1211 cell 3: a lone arc).
    pub fn meets_nothing(&self, id: EntityId) -> bool {
        self.cuts(id, 0.0).is_empty()
    }

    /// Trim: removes the piece of `id` between the intersections around the
    /// picked point (deletes the whole entity if it has no intersections).
    pub fn trim(&mut self, id: EntityId, pick: DVec2) -> Result<EditResult> {
        self.trim_near(id, pick, 0.0)
    }

    /// [`Sketch::trim`] with crossings within `corner` of a chain's corner not counted (the Trim tool: ~1 px).
    pub fn trim_near(&mut self, id: EntityId, pick: DVec2, corner: f64) -> Result<EditResult> {
        let c = self.curve(id).ok_or(SketchError::UnknownEntity(id))?;
        let mut res = EditResult::default();
        let tp = c.closest(pick).0;
        let cuts = self.cuts(id, corner);
        let (a, b) = c.domain();
        if c.is_periodic() {
            let period = b - a;
            let mut cs: Vec<Cut> = cuts.into_iter().map(|mut x| {
                x.t = a + (x.t - a).rem_euclid(period);
                x
            }).collect();
            cs.sort_by(|x, y| x.t.total_cmp(&y.t));
            if cs.len() < 2 {
                let removed = self.remove_entities(&[id]);
                res.merge_removed(removed);
                return Ok(res);
            }
            let lo = cs.iter().rev().find(|x| x.t < tp).copied().unwrap_or(*cs.last().unwrap());
            let hi = cs.iter().find(|x| x.t > tp).copied().unwrap_or(cs[0]);
            let p_hi = self.point_at_cut(&hi, &mut res);
            let p_lo = self.point_at_cut(&lo, &mut res);
            let t1 = if lo.t > hi.t { lo.t } else { lo.t + period };
            self.apply_interval(id, hi.t, t1, p_hi, p_lo, &mut res)?;
            self.drop_own_end_coincidents(id, &mut res);
            return Ok(res);
        }
        let eps = 1e-9 * (b - a);
        let (s, e) = self.endpoints(id).ok_or_else(|| SketchError::InvalidGeometry("curve has no endpoints".into()))?;
        // (Nor where the curve meets its neighbour at their corner, a hair inside it: a piece of no length would stay.)
        let (corners, tol) = ([c.start_point(), c.end_point()], 4.0 * self.tool_tol());
        let inner: Vec<Cut> = cuts.into_iter().filter(|x| x.t > a + eps && x.t < b - eps && corners.iter().all(|q| q.distance(x.p) > tol)).collect();
        let lo = inner.iter().rev().find(|x| x.t < tp).copied();
        let hi = inner.iter().find(|x| x.t > tp).copied();
        match (lo, hi) {
            (None, None) => {
                let removed = self.remove_trimmed_whole(id, [s, e]);
                res.merge_removed(removed);
            }
            (None, Some(h)) => {
                let p = self.point_at_cut(&h, &mut res);
                self.apply_interval(id, h.t, b, p, e, &mut res)?;
                self.mark_trim_snap(id, p, &h, &res);
                self.mark_on_cutter(id, p, &h, &res);
            }
            (Some(l), None) => {
                let p = self.point_at_cut(&l, &mut res);
                self.apply_interval(id, a, l.t, s, p, &mut res)?;
                self.mark_trim_snap(id, p, &l, &res);
                self.mark_on_cutter(id, p, &l, &res);
            }
            (Some(l), Some(h)) => {
                let pl = self.point_at_cut(&l, &mut res);
                let ph = self.point_at_cut(&h, &mut res);
                let nid = self.new_piece(id, h.t, b, ph, e, &mut res)?;
                self.apply_interval(id, a, l.t, s, pl, &mut res)?;
                self.relate_pieces(id, nid, &mut res);
                // (Not the far piece's: live te150-trim-twice, te151-trim-again, a press beside its cutter's one tile.)
                self.mark_on_cutter(id, pl, &l, &res);
            }
        }
        self.drop_own_end_coincidents(id, &mut res);
        Ok(res)
    }

    /// A cut that lands on another curve's end shares that point: its Coincident on the trimmed curve (an earlier trim's)
    /// now ties a curve to its own end, and goes (live2 hm1219-sktools-trim s196: the shared end stands for live's
    /// coinc1, which replaces trimCoi).
    fn drop_own_end_coincidents(&mut self, id: EntityId, res: &mut EditResult) {
        let curves: Vec<EntityId> = std::iter::once(id).chain(res.created.iter().copied()).filter(|c| self.curve(*c).is_some()).collect();
        let own_end = |sk: &Self, p: EntityId, c: EntityId| curves.contains(&c) && sk.endpoints(c).is_some_and(|(s, e)| p == s || p == e);
        let ids: Vec<ConstraintId> = self
            .constraints()
            .filter(|c| match c.kind {
                ConstraintKind::Coincident { a, b } => own_end(self, a, b) || own_end(self, b, a),
                _ => false,
            })
            .map(|c| c.id)
            .collect();
        for cid in ids {
            if self.remove_constraint(cid).is_ok() {
                res.constraints_removed.push(cid);
            }
        }
    }

    /// Splits an open curve at the point closest to `at`. Both pieces share
    /// the new point.
    pub fn split(&mut self, id: EntityId, at: DVec2) -> Result<EditResult> {
        let c = self.curve(id).ok_or(SketchError::UnknownEntity(id))?;
        if c.is_periodic() {
            return Err(SketchError::OperationFailed("closed curves must be trimmed or split at two points".into()));
        }
        let (a, b) = c.domain();
        let (t, q, _) = c.closest(at);
        if t <= a + 1e-9 * (b - a) || t >= b - 1e-9 * (b - a) {
            return Err(SketchError::OperationFailed("split point is at an end of the curve".into()));
        }
        let (s, e) = self.endpoints(id).unwrap();
        let mut res = EditResult::default();
        let p = self.add_point(q);
        res.created.push(p);
        let nid = self.new_piece(id, t, b, p, e, &mut res)?;
        let old_refs = self.entity(id).unwrap().point_refs();
        let g = self.piece_geometry(id, a, t, s, p, &mut res)?;
        self.replace_geometry(id, g);
        res.modified.push(id);
        // keep only length-type constraints dropped
        self.drop_shape_constraints(id, &mut res);
        self.remove_orphans(&old_refs, &mut res);
        self.relate_pieces(id, nid, &mut res);
        Ok(res)
    }

    /// Splits a closed curve at the points closest to `p` and `q` (live: Split on a circle asks for a second point)
    /// into two pieces that share both new points; an open curve splits at `p` alone.
    pub fn split_closed(&mut self, id: EntityId, p: DVec2, q: DVec2) -> Result<EditResult> {
        let c = self.curve(id).ok_or(SketchError::UnknownEntity(id))?;
        if !c.is_periodic() {
            return self.split(id, p);
        }
        let (a, b) = c.domain();
        let period = b - a;
        let (mut first, mut second) = (c.closest(p), c.closest(q));
        let gap = (second.0 - first.0).rem_euclid(period);
        if gap < 1e-9 * period || gap > period * (1.0 - 1e-9) {
            return Err(SketchError::OperationFailed("the two split points are the same".into()));
        }
        if second.0 < first.0 {
            std::mem::swap(&mut first, &mut second);
        }
        let mut res = EditResult::default();
        let (p0, p1) = (self.add_point(first.1), self.add_point(second.1));
        res.created.extend([p0, p1]);
        let nid = self.new_piece(id, first.0, second.0, p0, p1, &mut res)?;
        self.apply_interval(id, second.0, first.0 + period, p1, p0, &mut res)?;
        self.relate_pieces(id, nid, &mut res);
        Ok(res)
    }

    /// The Extend tool (live: two picks): extends the line or arc `id` to
    /// `boundary`, taken whole (a line as its infinite line, an arc as its
    /// circle), from whichever end reaches it first.
    pub fn extend(&mut self, id: EntityId, boundary: EntityId) -> Result<EditResult> {
        let tol = self.tool_tol();
        let e = self.entity(id).ok_or(SketchError::UnknownEntity(id))?.clone();
        let (s, en) = e.endpoints().ok_or_else(|| SketchError::OperationFailed("cannot extend a closed curve".into()))?;
        let (ps, pe) = (self.point(s).unwrap(), self.point(en).unwrap());
        let extent = self.bbox().size().max_element().max(1.0) * 100.0;
        let whole = match self.curve(boundary).ok_or(SketchError::UnknownEntity(boundary))? {
            Curve2::Line { a, b } => {
                let d = (b - a).normalize();
                Curve2::Line { a: a - d * extent, b: b + d * extent }
            }
            Curve2::Arc { center, radius, .. } => Curve2::Circle { center, radius },
            Curve2::EllipticalArc { center, major, minor, .. } => Curve2::Ellipse { center, major, minor },
            c => c,
        };
        // (score, point, moving end)
        let mut best: Option<(f64, DVec2, EntityId)> = None;
        let mut consider = |probe: &Curve2, moving: EntityId, score: &dyn Fn(f64) -> Option<f64>| {
            for x in intersect(probe, &whole, tol) {
                if let Some(sc) = score(x.t1)
                    && best.is_none_or(|b| sc < b.0)
                {
                    best = Some((sc, x.point, moving));
                }
            }
        };
        match &e.geometry {
            Geometry::Line { .. } => {
                for (from, dir, moving) in [(pe, (pe - ps).normalize(), en), (ps, (ps - pe).normalize(), s)] {
                    let probe = Curve2::Line { a: from, b: from + dir * extent };
                    consider(&probe, moving, &|t| (t * extent > tol * 10.0).then_some(t * extent));
                }
            }
            Geometry::Arc { .. } => {
                let Some(Curve2::Arc { center, radius, start_angle, end_angle }) = self.curve(id) else { unreachable!() };
                let probe = Curve2::Circle { center, radius };
                let eps = 10.0 * tol / radius;
                let max_ext = TAU - (end_angle - start_angle);
                consider(&probe, en, &|t| {
                    let d = norm_angle(t - end_angle);
                    (d > eps && d < max_ext - eps).then_some(d * radius)
                });
                consider(&probe, s, &|t| {
                    let d = norm_angle(start_angle - t);
                    (d > eps && d < max_ext - eps).then_some(d * radius)
                });
            }
            _ => return Err(SketchError::OperationFailed("extend supports lines and arcs".into())),
        }
        let (_, p, moving) = best.ok_or_else(|| SketchError::OperationFailed("nothing to extend to".into()))?;
        let at_point = self.endpoints(boundary).and_then(|(a, b)| [a, b].into_iter().find(|q| self.point(*q).is_some_and(|q| (q - p).length() <= 4.0 * tol)));
        let mut res = EditResult::default();
        let cut = Cut { t: 0.0, p, other: boundary, at_point };
        let np = self.point_at_cut(&cut, &mut res);
        if let Some(ent) = self.entity_mut(id) {
            ent.replace_point(moving, np);
        }
        res.modified.push(id);
        self.drop_shape_constraints(id, &mut res);
        self.remove_orphans(&[moving], &mut res);
        Ok(res)
    }

    /// Sketch fillet between two lines/arcs that share an endpoint. Both
    /// curves are trimmed back to the tangent points and a tangent arc with
    /// a radius dimension is inserted.
    pub fn fillet(&mut self, a: EntityId, b: EntityId, radius: f64) -> Result<EditResult> {
        if radius <= 0.0 {
            return Err(SketchError::OperationFailed("fillet radius must be positive".into()));
        }
        let tol = self.tool_tol();
        let (ea, eb) = (self.endpoints(a), self.endpoints(b));
        let ((sa, fa), (sb, fb)) = match (ea, eb) {
            (Some(x), Some(y)) => (x, y),
            _ => return Err(SketchError::OperationFailed("fillet needs two open curves".into())),
        };
        // find the shared corner (same point or coincident positions)
        let mut corner: Option<(EntityId, EntityId)> = None;
        for pa in [sa, fa] {
            for pb in [sb, fb] {
                let same = pa == pb || (self.point(pa).unwrap() - self.point(pb).unwrap()).length() <= 4.0 * tol;
                if same && corner.is_none() {
                    corner = Some((pa, pb));
                }
            }
        }
        let (ca, cb) = corner.ok_or_else(|| SketchError::OperationFailed("curves do not share an endpoint".into()))?;
        let v = self.point(ca).unwrap();
        let (cva, cvb) = (self.curve(a).unwrap(), self.curve(b).unwrap());
        let offsets = |c: &Curve2| -> Vec<Curve2> {
            match c {
                Curve2::Line { a, b } => {
                    let d = (*b - *a).normalize();
                    let n = d.perp() * radius;
                    let far = 1e4 * ((*b - *a).length() + radius);
                    [n, -n].iter().map(|o| Curve2::Line { a: *a + *o - d * far, b: *b + *o + d * far }).collect()
                }
                Curve2::Arc { center, radius: r, .. } => {
                    let mut v = vec![Curve2::Circle { center: *center, radius: r + radius }];
                    if *r - radius > 1e-12 {
                        v.push(Curve2::Circle { center: *center, radius: r - radius });
                    }
                    v
                }
                _ => Vec::new(),
            }
        };
        let (oa, ob) = (offsets(&cva), offsets(&cvb));
        if oa.is_empty() || ob.is_empty() {
            return Err(SketchError::OperationFailed("fillet supports lines and arcs".into()));
        }
        let foot = |c: &Curve2, p: DVec2| -> (f64, DVec2, bool) {
            match c {
                Curve2::Line { a, b } => {
                    let d = *b - *a;
                    let t = (p - *a).dot(d) / d.length_squared();
                    (t, *a + d * t, (-1e-9..=1.0 + 1e-9).contains(&t))
                }
                Curve2::Arc { center, radius: r, start_angle, end_angle } => {
                    let ang = (p - *center).to_angle();
                    let q = *center + (p - *center).normalize_or(DVec2::X) * *r;
                    let inr = crate::geom::angle_in_range(ang, *start_angle, end_angle - start_angle, 1e-9);
                    (inr.unwrap_or(ang), q, inr.is_some())
                }
                _ => (0.0, p, false),
            }
        };
        let mut best: Option<(f64, DVec2, DVec2, DVec2)> = None;
        for x in &oa {
            for y in &ob {
                for ip in intersect(x, y, tol) {
                    let center = ip.point;
                    let (_, ta, oka) = foot(&cva, center);
                    let (_, tb, okb) = foot(&cvb, center);
                    if !oka || !okb {
                        continue;
                    }
                    let score = (center - v).length();
                    if best.is_none_or(|bb| score < bb.0) {
                        best = Some((score, center, ta, tb));
                    }
                }
            }
        }
        let (_, center, ta, tb) = best.ok_or_else(|| SketchError::OperationFailed("fillet radius too large".into()))?;
        let mut res = EditResult::default();
        // Length dimensions of trimmed lines are kept by re-targeting them to
        // the "virtual sharp" (the old corner point, kept as a construction
        // point on both lines), so the design intent survives the fillet.
        for (id, corner) in [(a, ca), (b, cb)] {
            if self.kind(id) != Some(EntityKind::Line) {
                continue;
            }
            let Some((s, e)) = self.endpoints(id) else { continue };
            let far = if s == corner { e } else { s };
            let lens: Vec<(ConstraintId, f64)> = self
                .constraints()
                .filter_map(|c| match c.kind {
                    ConstraintKind::Length { curve, value } if curve == id => Some((c.id, value)),
                    _ => None,
                })
                .collect();
            for (cid, value) in lens {
                let _ = self.retarget_constraint(cid, ConstraintKind::Distance { a: far, b: ca, value, mode: crate::constraints::DistanceMode::Center });
            }
        }
        let pa = self.add_point(ta);
        let pb = self.add_point(tb);
        let pc = self.add_point(center);
        res.created.extend([pa, pb, pc]);
        for (id, old, new) in [(a, ca, pa), (b, cb, pb)] {
            let dir = self.endpoints(id).filter(|_| self.kind(id) == Some(EntityKind::Line)).and_then(|(s, e)| Some(self.point(e)? - self.point(s)?));
            if let Some(ent) = self.entity_mut(id) {
                ent.replace_point(old, new);
            }
            // A line the fillet consumed stays at zero length, keeping its direction (live: c2-fan-blade-sweep's
            // Sketch 2, a side of twice the radius filleted at both ends).
            if let Some(dir) = dir
                && self.endpoints(id).and_then(|(s, e)| Some((self.point(e)? - self.point(s)?).length())).is_some_and(|l| l < crate::entities::HELD_LENGTH)
            {
                let _ = self.keep_direction(id, dir);
            }
            res.modified.push(id);
            self.drop_shape_constraints(id, &mut res);
        }
        // fillet arc on the short side
        let (aa, ab) = ((ta - center).to_angle(), (tb - center).to_angle());
        let arc = if ccw_sweep(aa, ab) <= PI { self.add_arc_between(pc, pa, pb)? } else { self.add_arc_between(pc, pb, pa)? };
        res.created.push(arc);
        self.add_c(&mut res, ConstraintKind::Tangent { a, b: arc });
        self.add_c(&mut res, ConstraintKind::Tangent { a: b, b: arc });
        self.add_c(&mut res, ConstraintKind::Radius { curve: arc, value: radius });
        let mut olds: Vec<EntityId> = if ca == cb { vec![ca] } else { vec![ca, cb] };
        // The old corner stays as Onshape's `visualSharp`: a point coincident with both curves (behaviours "skb (1)
        // sketch fillet", ui-parity sketch-fillet-corner-value), whatever refers to it; dimensions to the corner keep it.
        if self.users_of_point(ca).is_empty() {
            olds.retain(|p| *p != ca);
            for id in [a, b] {
                self.add_c(&mut res, ConstraintKind::Coincident { a: ca, b: id });
            }
            res.modified.push(ca);
        }
        self.remove_orphans(&olds, &mut res);
        Ok(res)
    }

    /// Fillet at a corner point shared by exactly two curves.
    pub fn fillet_corner(&mut self, point: EntityId, radius: f64) -> Result<EditResult> {
        let ends_on = |on: &dyn Fn(EntityId) -> bool| -> Vec<EntityId> {
            self.entities().filter(|e| e.endpoints().is_some_and(|(s, en)| on(s) || on(en))).map(|e| e.id).collect()
        };
        let mut users = ends_on(&|q| q == point);
        // A curve ending on its own point there joins it (a used face loop's corner, live us189-fillet-corner).
        if users.len() == 1 {
            let (at, tol) = (self.point(point), 4.0 * self.tool_tol());
            users = ends_on(&|q| q == point || at.zip(self.point(q)).is_some_and(|(a, b)| (a - b).length() <= tol));
        }
        if users.len() != 2 {
            return Err(SketchError::OperationFailed("corner must join exactly two curves".into()));
        }
        if self.smooth_corner(point) {
            return Err(SketchError::OperationFailed("the curves run on smoothly there".into()));
        }
        self.fillet(users[0], users[1], radius)
    }

    /// Whether the two curves ending on `point` run on smoothly there (tangent, turning back neither way): no corner
    /// to round (live ev1214-sketch-fillet-line-arc-corner: a line into a half circle tangent to it, Enter makes nothing).
    pub fn smooth_corner(&self, point: EntityId) -> bool {
        let away: Vec<DVec2> = self
            .entities()
            .filter_map(|e| {
                let (s, en) = e.endpoints()?;
                if s != point && en != point {
                    return None;
                }
                let c = self.curve(e.id)?;
                let (t0, t1) = c.domain();
                if s == point { c.tangent(t0) } else { -c.tangent(t1) }.try_normalize()
            })
            .collect();
        away.len() == 2 && away[0].perp_dot(away[1]).abs() < 1e-6 && away[0].dot(away[1]) < 0.0
    }

    /// Sketch chamfer between two lines sharing a corner: both lines are cut
    /// back by `d1` / `d2` from the corner and joined by a new line. The
    /// corner stays as a construction "virtual sharp", joined to the chamfer's
    /// ends by two construction lines carrying the distances.
    pub fn chamfer(&mut self, a: EntityId, b: EntityId, d1: f64, d2: f64) -> Result<EditResult> {
        if d1 <= 0.0 || d2 <= 0.0 {
            return Err(SketchError::OperationFailed("chamfer distances must be positive".into()));
        }
        // Two lines, or a line and an arc (live ev1214-sketch-chamfer-line-arc-right-angle: the arc's end 5 mm from the
        // corner, measured straight).
        let line = |e: EntityId| self.kind(e) == Some(EntityKind::Line);
        let arc = |e: EntityId| self.kind(e) == Some(EntityKind::Arc);
        if !(line(a) && line(b) || line(a) && arc(b) || arc(a) && line(b)) {
            return Err(SketchError::OperationFailed("sketch chamfer needs two lines".into()));
        }
        // The chamfer line and its legs run from the line stored first to the other, each distance kept on its line
        // (live chamfer-dir-fillet-mc-1129: a rectangle's bottom or top to its left or right at all four corners,
        // `distanceAId` on the bottom or top).
        if b < a {
            return self.chamfer(b, a, d2, d1);
        }
        let ((sa, fa), (sb, fb)) = (self.endpoints(a).unwrap(), self.endpoints(b).unwrap());
        let corner = [sa, fa].into_iter().find(|p| *p == sb || *p == fb).ok_or_else(|| SketchError::OperationFailed("lines do not share a corner".into()))?;
        let far_a = if sa == corner { fa } else { sa };
        let far_b = if sb == corner { fb } else { sb };
        let v = self.point(corner).unwrap();
        // The chamfer's end on a curve `d` from the corner: along a line; on an arc, the point of it that far straight
        // from the corner, toward its other end.
        let too_large = || SketchError::OperationFailed("chamfer is too large for the corner".into());
        let end_on = |id: EntityId, far: EntityId, d: f64| -> Result<DVec2> {
            let q = self.point(far).unwrap();
            match self.curve(id) {
                Some(Curve2::Arc { center, radius, start_angle, end_angle }) => {
                    if d >= 2.0 * radius {
                        return Err(too_large());
                    }
                    let turn = 2.0 * (d / (2.0 * radius)).asin();
                    if turn >= ccw_sweep(start_angle, end_angle) - 1e-12 {
                        return Err(too_large());
                    }
                    let from_start = self.endpoints(id).is_some_and(|(s, _)| s != far);
                    let at = (v - center).to_angle() + if from_start { turn } else { -turn };
                    Ok(center + DVec2::from_angle(at) * radius)
                }
                _ if d >= (q - v).length() - 1e-12 => Err(too_large()),
                _ => Ok(v + (q - v).normalize_or_zero() * d),
            }
        };
        let (ea, eb) = (end_on(a, far_a, d1)?, end_on(b, far_b, d2)?);
        let (ua, ub) = ((ea - v).normalize_or_zero(), (eb - v).normalize_or_zero());
        if ua.perp_dot(ub).abs() < 1e-9 {
            return Err(SketchError::OperationFailed("cannot chamfer parallel lines".into()));
        }
        let mut res = EditResult::default();
        let pa = self.add_point(ea);
        let pb = self.add_point(eb);
        res.created.extend([pa, pb]);
        for (id, new) in [(a, pa), (b, pb)] {
            if let Some(ent) = self.entity_mut(id) {
                ent.replace_point(corner, new);
            }
            res.modified.push(id);
            self.drop_shape_constraints(id, &mut res);
        }
        let line = self.add_line_between(pa, pb)?;
        res.created.push(line);
        // The old corner stays as the virtual sharp, a point (live sketch-chamfer-too-large: kind "point").
        if self.users_of_point(corner).is_empty() {
            self.add_c(&mut res, ConstraintKind::Coincident { a: corner, b: a });
            self.add_c(&mut res, ConstraintKind::Coincident { a: corner, b });
            res.modified.push(corner);
        }
        // Live (behaviours "qa5 sketch tools" (4)): `distanceAId` / `distanceBId`, construction lines from the virtual
        // sharp to the chamfer's ends, each with its LENGTH.
        // Each leg starts on its own point, coincident with the sharp and with the other leg's start (live
        // rq-chamfer-too-large-constraints: 9 CHAMFER COINCIDENTs, 13 on a rectangle's corner).
        let mut starts = Vec::new();
        for (end, d) in [(pa, d1), (pb, d2)] {
            let start = self.add_point(v);
            let leg = self.add_line_between(start, end)?;
            let _ = self.set_construction(leg, true);
            res.created.extend([start, leg]);
            self.add_c(&mut res, ConstraintKind::Coincident { a: start, b: corner });
            self.add_c(&mut res, ConstraintKind::Length { curve: leg, value: d });
            starts.push(start);
        }
        self.add_c(&mut res, ConstraintKind::Coincident { a: starts[0], b: starts[1] });
        Ok(res)
    }

    /// Fillet of two picked curves. Lines that cross or fall short of each other are first cut (or extended) at
    /// their crossing, each keeping the side of its pick point (live sketch-tools-1123: the fillet goes in the
    /// quadrant of the picks, no visualSharp point), when the arc touches both within their old ends (live2
    /// hm1219-sktools-fillet s240: else nothing; ev1214-sketch-fillet-separate-lines: 5 mm short of the crossing, R5).
    pub fn fillet_picked(&mut self, a: (EntityId, DVec2), b: (EntityId, DVec2), radius: f64) -> Result<EditResult> {
        let before = self.clone();
        let made = self.cut_at_crossing(a, b).and_then(|(mut res, corner)| {
            let sharp = corner.and_then(|c| self.point(c));
            let mut r = self.fillet(a.0, b.0, radius)?;
            let on_old = |id: EntityId| match (before.curve(id), self.curve(id), sharp) {
                (Some(Curve2::Line { a: p, b: q }), Some(Curve2::Line { a, b }), Some(x)) => {
                    let touch = if a.distance(x) < b.distance(x) { a } else { b };
                    let d = q - p;
                    let t = (touch - p).dot(d) / d.length_squared();
                    let slack = 1e-6;
                    (-slack..=1.0 + slack).contains(&t)
                }
                _ => true,
            };
            if !on_old(a.0) || !on_old(b.0) {
                return Err(SketchError::FilletOffLines);
            }
            if let Some(c) = corner.filter(|c| self.entity(*c).is_some()) {
                let on = self.constraints_on(c);
                r.constraints_added.retain(|x| !on.contains(x));
                r.modified.retain(|x| *x != c);
                self.remove_entities(&[c]);
                res.created.retain(|x| *x != c);
            }
            res.absorb(r);
            Ok(res)
        });
        if made.is_err() {
            *self = before;
        }
        made
    }

    /// Chamfer of two picked lines, cut or extended at their crossing like [`Sketch::fillet_picked`]: no point at the
    /// sharp, only its legs' starts coincident (live sk28-chamfer-two-lines s24: 5 entities, 6 coincidents).
    pub fn chamfer_picked(&mut self, a: (EntityId, DVec2), b: (EntityId, DVec2), d1: f64, d2: f64) -> Result<EditResult> {
        let before = self.clone();
        let made = self.cut_at_crossing(a, b).and_then(|(mut res, corner)| {
            let mut r = self.chamfer(a.0, b.0, d1, d2)?;
            if let Some(c) = corner.filter(|c| self.entity(*c).is_some()) {
                let on = self.constraints_on(c);
                r.constraints_added.retain(|x| !on.contains(x));
                r.modified.retain(|x| *x != c);
                self.remove_entities(&[c]);
                res.created.retain(|x| *x != c);
            }
            res.absorb(r);
            Ok(res)
        });
        if made.is_err() {
            *self = before;
        }
        made
    }

    /// Two lines that share no end: each loses its end on the far side of their crossing from its pick point and
    /// both meet at a new point there (returned). Curves that already meet, or aren't two lines, are left alone.
    fn cut_at_crossing(&mut self, (a, pick_a): (EntityId, DVec2), (b, pick_b): (EntityId, DVec2)) -> Result<(EditResult, Option<EntityId>)> {
        let mut res = EditResult::default();
        let (Some((sa, ea)), Some((sb, eb))) = (self.endpoints(a), self.endpoints(b)) else { return Ok((res, None)) };
        let tol = 4.0 * self.tool_tol();
        let pos = |sk: &Sketch, p: EntityId| sk.point(p).unwrap_or_default();
        let meet = [sa, ea].iter().any(|p| [sb, eb].iter().any(|q| p == q || (pos(self, *p) - pos(self, *q)).length() <= tol));
        if meet || self.kind(a) != Some(EntityKind::Line) || self.kind(b) != Some(EntityKind::Line) {
            return Ok((res, None));
        }
        let (a0, b0) = (pos(self, sa), pos(self, sb));
        let (da, db) = (pos(self, ea) - a0, pos(self, eb) - b0);
        let den = da.perp_dot(db);
        if den.abs() <= 1e-12 * da.length() * db.length() {
            return Err(SketchError::OperationFailed("the lines are parallel".into()));
        }
        let x = a0 + da * ((b0 - a0).perp_dot(db) / den);
        let corner = self.add_point(x);
        res.created.push(corner);
        for (id, s, e, d, pick) in [(a, sa, ea, da, pick_a), (b, sb, eb, db, pick_b)] {
            let s0 = pos(self, s);
            let drop = if (pick - s0).dot(d) < (x - s0).dot(d) { e } else { s };
            if let Some(ent) = self.entity_mut(id) {
                ent.replace_point(drop, corner);
            }
            res.modified.push(id);
            self.remove_orphans(&[drop], &mut res);
        }
        Ok((res, Some(corner)))
    }

    /// Chamfer at a corner point shared by exactly two lines.
    pub fn chamfer_corner(&mut self, point: EntityId, d1: f64, d2: f64) -> Result<EditResult> {
        let users: Vec<EntityId> = self
            .entities()
            .filter(|e| e.endpoints().is_some_and(|(s, en)| s == point || en == point))
            .map(|e| e.id)
            .collect();
        if users.len() != 2 {
            return Err(SketchError::OperationFailed("corner must join exactly two lines".into()));
        }
        self.chamfer(users[0], users[1], d1, d2)
    }

    /// Copies entities, mapping every defining point through `f` (shared
    /// points stay shared). Returns the point map and created entities.
    fn copy_entities(
        &mut self,
        ids: &[EntityId],
        f: &dyn Fn(DVec2) -> DVec2,
        vecf: &dyn Fn(DVec2) -> DVec2,
        reverse_arcs: bool,
        keep_point: &dyn Fn(DVec2) -> bool,
        res: &mut EditResult,
    ) -> Result<CopyMaps> {
        let mut pmap: BTreeMap<EntityId, EntityId> = BTreeMap::new();
        let mut emap: Vec<(EntityId, EntityId)> = Vec::new();
        let mut map_pt = |sk: &mut Sketch, p: EntityId, res: &mut EditResult| -> EntityId {
            if let Some(q) = pmap.get(&p) {
                return *q;
            }
            let pos = sk.point(p).unwrap();
            let q = if keep_point(pos) {
                p
            } else {
                let q = sk.add_point(f(pos));
                res.created.push(q);
                q
            };
            pmap.insert(p, q);
            q
        };
        for &id in ids {
            let e = self.entity(id).ok_or(SketchError::UnknownEntity(id))?.clone();
            let g = match &e.geometry {
                Geometry::Point { .. } => {
                    let q = map_pt(self, id, res);
                    emap.push((id, q));
                    continue;
                }
                Geometry::Line { start, end } => Geometry::Line { start: map_pt(self, *start, res), end: map_pt(self, *end, res) },
                Geometry::Circle { center, radius } => {
                    let s = vecf(DVec2::new(*radius, 0.0)).length();
                    Geometry::Circle { center: map_pt(self, *center, res), radius: s }
                }
                Geometry::Arc { center, start, end } => {
                    let c = map_pt(self, *center, res);
                    let (s, en) = (map_pt(self, *start, res), map_pt(self, *end, res));
                    if reverse_arcs { Geometry::Arc { center: c, start: en, end: s } } else { Geometry::Arc { center: c, start: s, end: en } }
                }
                Geometry::Ellipse { center, major, minor } => {
                    let m = vecf(*major);
                    Geometry::Ellipse { center: map_pt(self, *center, res), major: m, minor: minor * m.length() / major.length().max(1e-300) }
                }
                Geometry::EllipticalArc { center, major, minor, start, end } => {
                    let m = vecf(*major);
                    let c = map_pt(self, *center, res);
                    let (s, en) = (map_pt(self, *start, res), map_pt(self, *end, res));
                    let minor = minor * m.length() / major.length().max(1e-300);
                    if reverse_arcs {
                        Geometry::EllipticalArc { center: c, major: m, minor, start: en, end: s }
                    } else {
                        Geometry::EllipticalArc { center: c, major: m, minor, start: s, end: en }
                    }
                }
                Geometry::BSpline { control, degree, knots, weights } => Geometry::BSpline {
                    control: control.iter().map(|p| map_pt(self, *p, res)).collect(),
                    degree: *degree,
                    knots: knots.clone(),
                    weights: weights.clone(),
                },
                Geometry::FitSpline { points, handles } => Geometry::FitSpline {
                    points: points.iter().map(|p| map_pt(self, *p, res)).collect(),
                    handles: handles.map(|(a, b)| (map_pt(self, a, res), map_pt(self, b, res))),
                },
                Geometry::Conic { start, control, end, rho } => Geometry::Conic {
                    start: map_pt(self, *start, res),
                    control: map_pt(self, *control, res),
                    end: map_pt(self, *end, res),
                    rho: *rho,
                },
            };
            let nid = self.add_entity(g, e.construction, false)?;
            // A reflected circle or arc turns the other way.
            let turned = reverse_arcs && matches!(e.geometry, Geometry::Circle { .. } | Geometry::Arc { .. });
            self.set_clockwise(nid, e.clockwise != turned);
            res.created.push(nid);
            emap.push((id, nid));
        }
        Ok((pmap, emap))
    }

    /// Mirrors entities about line `axis` as Onshape's sketch Mirror (live/feel/mirror.json): each copy tied to its
    /// source by a mirror (symmetric) constraint of its own (a line, an arc, a circle, a spline) and a segment's ends
    /// by one each (Onshape's `.begCons` / `.endCons`; a circle's or an arc's centre, a spline's inner points only
    /// through its curve's); a point by one; an ellipse by its points and EQUAL. A point on the axis is copied too, tied by
    /// its own (live workflows-1122 22 s35: a line ending on the axis, 3 SYMMETRIC); an entity mirrored before makes
    /// a second, coincident copy (live sketch-tools-1123, DECISIONS 11-23).
    pub fn mirror(&mut self, ids: &[EntityId], axis: EntityId) -> Result<EditResult> {
        let (a, b) = self.line_pts(axis).ok_or_else(|| SketchError::OperationFailed("mirror axis must be a line".into()))?;
        let d = (b - a).normalize_or_zero();
        if d == DVec2::ZERO {
            return Err(SketchError::OperationFailed("degenerate mirror axis".into()));
        }
        let f = move |p: DVec2| reflect(p, a, b);
        let ids: Vec<EntityId> = ids.iter().copied().filter(|i| *i != axis).collect();
        let mut res = EditResult::default();
        let vf = move |v: DVec2| d * (2.0 * v.dot(d)) - v;
        let (pmap, emap) = self.copy_entities(&ids, &f, &vf, true, &|_| false, &mut res)?;
        let curve_pair = |sk: &Sketch, e: EntityId| {
            matches!(sk.kind(e), Some(EntityKind::Line | EntityKind::Arc | EntityKind::Circle | EntityKind::BSpline | EntityKind::FitSpline | EntityKind::Conic))
        };
        for (src, dst) in &emap {
            if curve_pair(self, *src) {
                self.add_c(&mut res, ConstraintKind::Symmetric { a: *src, b: *dst, axis });
            }
        }
        // Points held through their curve's pair: a circle's or an arc's centre, a spline's inner and handle points.
        let mut held: Vec<EntityId> = Vec::new();
        for (src, _) in &emap {
            let Some(e) = self.entity(*src) else { continue };
            match &e.geometry {
                Geometry::Arc { center, .. } | Geometry::Circle { center, .. } => held.push(*center),
                Geometry::BSpline { control: pts, .. } | Geometry::FitSpline { points: pts, .. } => {
                    held.extend(pts.iter().skip(1).take(pts.len().saturating_sub(2)));
                    if let Geometry::FitSpline { handles: Some((h0, h1)), .. } = &e.geometry {
                        held.extend([*h0, *h1]);
                    }
                }
                Geometry::Conic { control, .. } => held.push(*control),
                _ => {}
            }
        }
        held.retain(|p| !ids.contains(p));
        for (p, q) in &pmap {
            if p != q && !held.contains(p) {
                self.add_c(&mut res, ConstraintKind::Symmetric { a: *p, b: *q, axis });
            }
        }
        for (src, dst) in emap {
            if matches!(self.kind(src), Some(EntityKind::Ellipse | EntityKind::EllipticalArc)) {
                self.add_c(&mut res, ConstraintKind::Equal { a: src, b: dst });
            }
        }
        Ok(res)
    }

    /// Linear pattern: `count - 1` copies, each offset by `step`.
    pub fn linear_pattern(&mut self, ids: &[EntityId], step: DVec2, count: usize) -> Result<EditResult> {
        let mut res = EditResult::default();
        for g in self.linear_pattern_groups(ids, step, count)? {
            res.created.extend(g);
        }
        Ok(res)
    }

    /// Linear pattern returning the created entities of each instance.
    pub fn linear_pattern_groups(&mut self, ids: &[EntityId], step: DVec2, count: usize) -> Result<Vec<Vec<EntityId>>> {
        let mut out = Vec::new();
        for k in 1..count {
            let off = step * k as f64;
            let mut res = EditResult::default();
            let (points, _) = self.copy_entities(ids, &move |p| p + off, &|v| v, false, &|_| false, &mut res)?;
            // Ends joined by COINCIDENT stay joined in each copy (live2 hm1221-userflow4 s497: a slot's four corners).
            let copy = |p: &EntityId| points.get(p).copied();
            let joints: Vec<_> = self.constraints().filter_map(|c| if let ConstraintKind::Coincident { a, b } = &c.kind { copy(a).zip(copy(b)) } else { None }).collect();
            for (a, b) in joints {
                self.add_c(&mut res, ConstraintKind::Coincident { a, b });
            }
            out.push(res.created);
        }
        Ok(out)
    }

    /// Circular pattern: `count` instances spread over `total_angle` (use 2pi
    /// for a full circle) around `center`.
    pub fn circular_pattern(&mut self, ids: &[EntityId], center: DVec2, count: usize, total_angle: f64) -> Result<EditResult> {
        let mut res = EditResult::default();
        for g in self.circular_pattern_groups(ids, center, count, total_angle)? {
            res.created.extend(g);
        }
        Ok(res)
    }

    /// Circular pattern returning the created entities of each instance.
    pub fn circular_pattern_groups(&mut self, ids: &[EntityId], center: DVec2, count: usize, total_angle: f64) -> Result<Vec<Vec<EntityId>>> {
        self.circular_pattern_groups_impl(ids, center, count, total_angle, false)
    }

    /// Circular pattern whose instances remain linked to their seeds. The
    /// shared construction center belongs to the first group for deletion
    /// and pattern editing. It can be constrained or dragged like any point.
    pub fn circular_pattern_linked_groups(&mut self, ids: &[EntityId], center: DVec2, count: usize, total_angle: f64) -> Result<Vec<Vec<EntityId>>> {
        self.circular_pattern_groups_impl(ids, center, count, total_angle, true)
    }

    fn circular_pattern_groups_impl(&mut self, ids: &[EntityId], center: DVec2, count: usize, total_angle: f64, linked: bool) -> Result<Vec<Vec<EntityId>>> {
        let mut out = Vec::new();
        if count < 2 || ids.is_empty() {
            return Ok(out);
        }
        // Validate before adding the center or making any copies.
        for id in ids {
            self.entity(*id).ok_or(SketchError::UnknownEntity(*id))?;
        }
        let center_id = if linked {
            let id = self.add_point(center);
            self.set_construction(id, true)?;
            Some(id)
        } else { None };
        let full = (total_angle.abs() - TAU).abs() < 1e-9;
        let step = if full { total_angle / count as f64 } else { total_angle / (count - 1) as f64 };
        for k in 1..count {
            let mut created = self.turned_copy(ids, center, step * k as f64, center_id)?;
            created.extend(center_id.filter(|_| k == 1));
            out.push(created);
        }
        Ok(out)
    }

    /// One more instance of a circular pattern about its centre point, `angle` from the seeds and linked to them.
    pub fn circular_pattern_copy(&mut self, ids: &[EntityId], center: EntityId, angle: f64) -> Result<Vec<EntityId>> {
        let about = self.point(center).ok_or(SketchError::UnknownEntity(center))?;
        self.turned_copy(ids, about, angle, Some(center))
    }

    fn turned_copy(&mut self, ids: &[EntityId], about: DVec2, angle: f64, linked_to: Option<EntityId>) -> Result<Vec<EntityId>> {
        let t = Transform::Rotate { center: about, angle };
        let mut res = EditResult::default();
        let (points, entities) = self.copy_entities(ids, &move |p| t.apply(p), &move |v| t.apply_vec(v), false, &|_| false, &mut res)?;
        let _ = self.mark_use_copies(&entities);
        let Some(center) = linked_to else { return Ok(res.created) };
        for (seed, inst) in points {
            self.add_c(&mut res, ConstraintKind::CircularPatternLink { seed, inst, center, angle });
        }
        for (seed, inst) in entities {
            if matches!(self.kind(seed), Some(EntityKind::Circle | EntityKind::Ellipse | EntityKind::EllipticalArc)) {
                self.add_c(&mut res, ConstraintKind::CircularPatternLink { seed, inst, center, angle });
            }
        }
        Ok(res.created)
    }

    /// Flags each (seed, copy) pair's copy [`Entity::use_copy`] when its seed is Use'd or such a copy: a circular
    /// pattern's copies reach other ends as the Use'd curve does (live 11-21 use-rule). Whether any flag changed.
    pub fn mark_use_copies(&mut self, pairs: &[(EntityId, EntityId)]) -> bool {
        let mut changed = false;
        for &(seed, copy) in pairs {
            let from_use = self.entity(seed).is_some_and(|e| e.use_copy) || self.is_used_curve(seed);
            if let Some(e) = self.entity_mut(copy).filter(|e| e.kind() != EntityKind::Point && e.use_copy != from_use) {
                e.use_copy = from_use;
                changed = true;
            }
        }
        changed
    }

    /// Transforms entities in place (external geometry is not moved). Fix
    /// anchors of moved entities are updated.
    pub fn transform(&mut self, ids: &[EntityId], t: Transform) -> Result<EditResult> {
        let mut res = EditResult::default();
        let mut pts: Vec<EntityId> = Vec::new();
        for &id in ids {
            let e = self.entity(id).ok_or(SketchError::UnknownEntity(id))?;
            if e.kind() == EntityKind::Point {
                pts.push(id);
            } else {
                pts.extend(e.point_refs());
            }
        }
        pts.sort();
        pts.dedup();
        for p in &pts {
            let ext = self.entity(*p).is_some_and(|e| e.external);
            if !ext {
                let q = t.apply(self.point(*p).unwrap());
                self.set_point(*p, q)?;
                res.modified.push(*p);
            }
        }
        for &id in ids {
            let Some(e) = self.entity_mut_silent(id) else { continue };
            if e.external {
                continue;
            }
            match &mut e.geometry {
                Geometry::Circle { radius, .. } => *radius *= t.scale(),
                Geometry::Ellipse { major, minor, .. } | Geometry::EllipticalArc { major, minor, .. } => {
                    *major = t.apply_vec(*major);
                    *minor *= t.scale();
                }
                _ => {}
            }
            res.modified.push(id);
        }
        let touched: Vec<EntityId> = res.modified.clone();
        let fixes: Vec<ConstraintId> = self
            .constraints()
            .filter(|c| matches!(c.kind, ConstraintKind::Fix { entity } if touched.contains(&entity) || self.entity(entity).is_some_and(|e| e.point_refs().iter().any(|p| touched.contains(p)))))
            .map(|c| c.id)
            .collect();
        for f in fixes {
            self.recompute_hints(f)?;
        }
        self.touch();
        Ok(res)
    }

    /// "Use" / "Convert": adds fixed external geometry (e.g. projected model
    /// edges). The new entities are regular (non-construction) curves so they
    /// can bound regions.
    pub fn use_external(&mut self, curve: &Curve2) -> Result<EditResult> {
        let mut res = EditResult::default();
        let pt = |sk: &mut Sketch, p: DVec2, res: &mut EditResult| -> EntityId {
            let id = sk.add_entity(Geometry::Point { pos: p }, false, true).unwrap();
            res.created.push(id);
            id
        };
        // Live (behaviours "skb (10-25) sketch Use on a face sketch"): a used
        // circle's centre point is construction (still drawn as a dot).
        let centre = |sk: &mut Sketch, p: DVec2, res: &mut EditResult| -> EntityId {
            let id = sk.add_entity(Geometry::Point { pos: p }, true, true).unwrap();
            res.created.push(id);
            id
        };
        let g = match curve {
            Curve2::Line { a, b } => Geometry::Line { start: pt(self, *a, &mut res), end: pt(self, *b, &mut res) },
            Curve2::Circle { center, radius } => Geometry::Circle { center: centre(self, *center, &mut res), radius: *radius },
            Curve2::Arc { center, radius, start_angle, end_angle } => {
                let c = centre(self, *center, &mut res);
                let s = pt(self, *center + DVec2::from_angle(*start_angle) * *radius, &mut res);
                let e = pt(self, *center + DVec2::from_angle(*end_angle) * *radius, &mut res);
                Geometry::Arc { center: c, start: s, end: e }
            }
            Curve2::Ellipse { center, major, minor } => Geometry::Ellipse { center: pt(self, *center, &mut res), major: *major, minor: *minor },
            Curve2::EllipticalArc { center, major, minor, start_param, end_param } => {
                let c = pt(self, *center, &mut res);
                let s = pt(self, curve.point(*start_param), &mut res);
                let e = pt(self, curve.point(*end_param), &mut res);
                Geometry::EllipticalArc { center: c, major: *major, minor: *minor, start: s, end: e }
            }
            Curve2::Nurbs(n) => {
                let control = n.ctrl.iter().map(|p| pt(self, *p, &mut res)).collect();
                Geometry::BSpline { control, degree: n.degree, knots: n.knots.clone(), weights: n.weights.clone() }
            }
        };
        let id = self.add_entity(g, false, true)?;
        res.created.push(id);
        Ok(res)
    }

    /// Adds a fixed external point (projected vertex).
    pub fn use_external_point(&mut self, p: DVec2) -> EntityId {
        self.add_entity(Geometry::Point { pos: p }, false, true).unwrap()
    }

    /// Offsets curves (chains are detected through shared endpoints) by
    /// `distance` to the left of each chain's direction (a lone circle or
    /// ellipse: positive = inward). Outer corners get arcs centered on the
    /// original vertex; inner corners are trimmed to the intersection.
    pub fn offset(&mut self, ids: &[EntityId], distance: f64) -> Result<EditResult> {
        self.offset_rounding(ids, distance, false)
    }

    /// [`Self::offset`]; with `round`, two lines' outer corner gets an arc too (a slot round a chain, live2
    /// hm1219-sktools2-slot s193: its outer corner rounded), not the Offset tool's sharp corner.
    fn offset_rounding(&mut self, ids: &[EntityId], distance: f64, round: bool) -> Result<EditResult> {
        if distance == 0.0 {
            return Err(SketchError::OperationFailed("offset distance must be non-zero".into()));
        }
        let mut res = EditResult::default();
        let before = self.clone();
        for chain in self.chains(ids) {
            if let Err(e) = self.offset_chain(&chain.0, chain.1, ids, distance, round, &mut res) {
                *self = before;
                return Err(e);
            }
        }
        if !round && res.constraints_added.iter().any(|c| self.copies_stray(*c)) {
            *self = before;
            return Err(SketchError::OperationFailed("The curve bends too sharply to be offset by this distance.".into()));
        }
        self.mark_new_copies(&res.constraints_added);
        Ok(res)
    }

    /// The curves of `ids` by the slot they make, each slot's in the order picked, the slot picked first first.
    pub fn slot_paths(&self, ids: &[EntityId]) -> Vec<Vec<EntityId>> {
        let place = |id: EntityId| ids.iter().position(|p| *p == id);
        let mut paths: Vec<Vec<EntityId>> = self.chains(ids).into_iter().map(|(items, _)| items.into_iter().map(|i| i.0).collect()).collect();
        for path in &mut paths {
            path.sort_by_key(|id| place(*id));
        }
        paths.sort_by_key(|path| path.first().and_then(|id| place(*id)));
        paths
    }

    /// Every curve of the slots made in one go OFFSET from the first one's cap with the width (live2 hm0101-sk-slotapart: one
    /// Ø20, 3 within the first slot, 4 to the second). Returns the caps left to take a width.
    fn one_cap_for_all(&mut self, caps: Vec<EntityId>) -> Vec<EntityId> {
        let from = |sk: &Self, cap: EntityId| -> Vec<(ConstraintId, ConstraintKind)> {
            sk.constraints().filter(|c| matches!(c.kind, ConstraintKind::Offset { reference, .. } if reference == cap)).map(|c| (c.id, c.kind.clone())).collect()
        };
        // (A closed path's has no end.)
        let end_of = |sk: &Self, own: &[(ConstraintId, ConstraintKind)]| {
            own.iter().find_map(|(_, k)| if let ConstraintKind::Offset { master_ref, .. } = k { Some(*master_ref) } else { None }).filter(|e| sk.kind(*e) == Some(EntityKind::Point))
        };
        let Some((lead, lead_end)) = caps.iter().find_map(|c| Some((*c, end_of(self, &from(self, *c))?))) else { return caps };
        let mut left = Vec::new();
        for cap in caps {
            let own = from(self, cap);
            let Some(end) = end_of(self, &own).filter(|_| cap != lead) else {
                left.push(cap);
                continue;
            };
            let _ = self.add_constraint(ConstraintKind::Offset { reference: lead, curve: cap, master_ref: lead_end, master: end, side: 1.0, by_param: false });
            for (id, kind) in own {
                let ConstraintKind::Offset { curve, master, side, by_param, .. } = kind else { continue };
                let _ = self.remove_constraint(id);
                let _ = self.add_constraint(ConstraintKind::Offset { reference: lead, curve, master_ref: lead_end, master, side, by_param });
            }
        }
        left
    }

    /// Slots around connected chains of centerline curves (Onshape Slot on a
    /// chain selection): both sides are offsets of the chain by half the
    /// width, joined at open ends by semicircular caps centered on the chain
    /// ends. Curves not connected to others get their own slot. Returns the
    /// created curves and the caps (for the shared width dimension).
    pub fn slot_chains(&mut self, ids: &[EntityId], width: f64) -> Result<(Vec<EntityId>, Vec<EntityId>)> {
        if width <= 0.0 {
            return Err(SketchError::InvalidGeometry("slot width must be positive".into()));
        }
        let h = width * 0.5;
        let mut curves = Vec::new();
        let mut caps = Vec::new();
        let mut chains = self.chains(ids);
        chains.sort_by_key(|(items, _)| ids.iter().position(|id| items.iter().any(|i| i.0 == *id)));
        for (items, closed) in chains {
            if items.len() == 1 && !closed {
                let s = self.slot_around(items[0].0, width)?;
                // Live: only the end cap is dimensioned (the offsets tie the rest).
                caps.push(s.curves[1]);
                curves.extend(s.curves);
                continue;
            }
            if !closed && items.iter().all(|(id, _)| matches!(self.kind(*id), Some(EntityKind::Line | EntityKind::Arc))) {
                let (made, end_cap) = self.line_arc_chain_slot(items, ids, h)?;
                caps.push(end_cap);
                curves.extend(made);
                continue;
            }
            let chain: Vec<EntityId> = items.iter().map(|x| x.0).collect();
            let left = self.offset_rounding(&chain, h, true)?;
            let right = self.offset_rounding(&chain, -h, true)?;
            let mut made: Vec<EntityId> = left.created.iter().chain(right.created.iter()).copied().filter(|e| self.kind(*e).is_some_and(|k| k != EntityKind::Point)).collect();
            if closed {
                self.one_width_across(&left, &right, width);
            } else {
                // Live, as for one line: the end cap's Ø sets the width, the
                // offsets follow it; their own distances would over-define
                // the slot (SKETCH-REDUNDANT-SOLVES).
                for c in left.constraints_added.iter().chain(&right.constraints_added) {
                    if self.constraint(*c).is_some_and(|k| matches!(k.kind, ConstraintKind::Distance { .. })) {
                        let _ = self.remove_constraint(*c);
                    }
                }
                // Chain end points in traversal order.
                let (first, ffwd) = items[0];
                let (last, lfwd) = items[items.len() - 1];
                let (fs, fe) = self.endpoints(first).unwrap();
                let (ls, le) = self.endpoints(last).unwrap();
                let start = if ffwd { fs } else { fe };
                let end = if lfwd { le } else { ls };
                for (centre, at_start) in [(start, true), (end, false)] {
                    let c = self.point(centre).unwrap();
                    // the two offset curve ends nearest to this chain end
                    let mut ends: Vec<(f64, EntityId)> = made
                        .iter()
                        .filter_map(|e| self.endpoints(*e))
                        .flat_map(|(a, b)| [a, b])
                        .filter_map(|p| self.point(p).map(|q| (((q - c).length() - h).abs(), p)))
                        .filter(|(d, _)| *d <= h * 1e-6 + 1e-9)
                        .collect();
                    ends.sort_by(|a, b| a.0.total_cmp(&b.0));
                    ends.dedup_by_key(|e| e.1);
                    if ends.len() < 2 {
                        continue;
                    }
                    let (p, q) = (ends[0].1, ends[1].1);
                    // Cap bulges away from the chain.
                    let run = {
                        let (id, fwd) = if at_start { items[0] } else { items[items.len() - 1] };
                        self.run_direction(id, fwd, !at_start)
                    };
                    let out_dir = if at_start { -run } else { run };
                    let (pp, qq) = (self.point(p).unwrap(), self.point(q).unwrap());
                    let mid_ccw = {
                        let a0 = (pp - c).to_angle();
                        let sw = crate::geom::ccw_sweep(a0, (qq - c).to_angle());
                        DVec2::from_angle(a0 + sw * 0.5)
                    };
                    let cap = if mid_ccw.dot(out_dir) >= 0.0 { self.add_arc_between(centre, p, q)? } else { self.add_arc_between(centre, q, p)? };
                    // A line's or arc's side ends where the cap runs into it; a spline's is held by its offset.
                    for side in made.clone() {
                        let joined = self.endpoints(side).is_some_and(|(a, b)| [a, b].iter().any(|e| *e == p || *e == q));
                        if joined && matches!(self.kind(side), Some(EntityKind::Line | EntityKind::Arc)) && !caps.contains(&side) {
                            let _ = self.add_constraint(ConstraintKind::Tangent { a: cap, b: side });
                        }
                    }
                    made.push(cap);
                    caps.push(cap);
                }
                if caps.len() >= 2 {
                    let n = caps.len();
                    let _ = self.add_constraint(ConstraintKind::Equal { a: caps[n - 2], b: caps[n - 1] });
                }
            }
            // Live Onshape: the picked centerline stays a normal (solid)
            // line, like the single-curve slot (sketch/307–308).
            curves.extend(made);
        }
        Ok((curves, self.one_cap_for_all(caps)))
    }

    /// A closed path's two outlines on one width (live2 hm1228-sk-slotclosed): the DISTANCE from the first picked curve's
    /// left copy to its right one, every other copy OFFSET from that left one.
    fn one_width_across(&mut self, left: &EditResult, right: &EditResult, width: f64) {
        let mut own: Vec<ConstraintId> = Vec::new();
        let [lefts, rights] = [left, right].map(|side| {
            let mut pairs: Vec<(EntityId, EntityId)> = Vec::new();
            for c in side.constraints_added.iter().filter_map(|c| self.constraint(*c)) {
                let (ConstraintKind::Distance { a: source, b: copy, .. } | ConstraintKind::OffsetPair { source, copy, .. }) = c.kind else { continue };
                own.push(c.id);
                if !pairs.contains(&(source, copy)) {
                    pairs.push((source, copy));
                }
            }
            pairs
        });
        let (Some(&(first, a)), Some(&(_, b))) = (lefts.first(), rights.first()) else { return };
        if !matches!(self.kind(a), Some(EntityKind::Line | EntityKind::Arc | EntityKind::Circle)) {
            return;
        }
        for c in own {
            let _ = self.remove_constraint(c);
        }
        let _ = self.add_constraint(ConstraintKind::Distance { a, b, value: width, mode: crate::constraints::DistanceMode::Minimum });
        let _ = self.link_offset_pair(first, b, first, a);
        for (l, r) in lefts.iter().zip(&rights).skip(1) {
            for (source, copy) in [l, r] {
                let _ = self.link_offset_pair(*source, *copy, first, a);
            }
        }
    }

    /// Groups curves into chains: (items (id, forward), closed).
    fn chains(&self, ids: &[EntityId]) -> Vec<(Vec<(EntityId, bool)>, bool)> {
        let tol = self.tool_tol() * 4.0;
        let mut out = Vec::new();
        let mut open: Vec<EntityId> = Vec::new();
        for &id in ids {
            match self.curve(id) {
                Some(c) if c.is_periodic() => out.push((vec![(id, true)], true)),
                Some(_) => open.push(id),
                None => {}
            }
        }
        let ends: Vec<(DVec2, DVec2)> = open.iter().map(|id| {
            let c = self.curve(*id).unwrap();
            (c.start_point(), c.end_point())
        }).collect();
        let mut used = vec![false; open.len()];
        let find_next = |p: DVec2, used: &[bool]| -> Option<(usize, bool)> {
            for (k, (s, e)) in ends.iter().enumerate() {
                if used[k] {
                    continue;
                }
                if (*s - p).length() <= tol {
                    return Some((k, true));
                }
                if (*e - p).length() <= tol {
                    return Some((k, false));
                }
            }
            None
        };
        for start in 0..open.len() {
            if used[start] {
                continue;
            }
            used[start] = true;
            let mut items: std::collections::VecDeque<(usize, bool)> = std::collections::VecDeque::new();
            items.push_back((start, true));
            // extend forward
            let mut tail = ends[start].1;
            while let Some((k, fwd)) = find_next(tail, &used) {
                used[k] = true;
                items.push_back((k, fwd));
                tail = if fwd { ends[k].1 } else { ends[k].0 };
            }
            // extend backward
            let mut head = ends[start].0;
            while let Some((k, fwd_at_start)) = find_next(head, &used) {
                used[k] = true;
                // k's start touches head -> traverse k reversed
                let fwd = !fwd_at_start;
                items.push_front((k, fwd));
                head = if fwd { ends[k].0 } else { ends[k].1 };
            }
            let closed = items.len() > 1 && (head - tail).length() <= tol;
            out.push((items.into_iter().map(|(k, f)| (open[k], f)).collect(), closed));
        }
        out
    }

    /// The direction a chain running along `id` (from its start when `fwd`) has at the piece's end (`at_end`) or start.
    fn run_direction(&self, id: EntityId, fwd: bool, at_end: bool) -> DVec2 {
        let Some(c) = self.curve(id) else { return DVec2::ZERO };
        let (lo, hi) = c.domain();
        let d = c.tangent(if at_end == fwd { hi } else { lo });
        (if fwd { d } else { -d }).normalize_or_zero()
    }

    /// A slot round an open chain of lines and arcs, built piece by piece in the order `picked` (live2
    /// hm1219-sktools2-slot s193, two lines: +10 COINCIDENT +6 TANGENT +6 OFFSET; hm1228-sk-slots, two tangent arcs: +8,
    /// +4, +5): each curve on its own points, its joints COINCIDENT, the inner sides meeting where they cross, an arc
    /// round each outer corner, the sides, the corner arcs and the other cap OFFSET from the chain by the end cap's
    /// radius. The end cap, which takes the width, is the one on the first picked piece with a free end, be it the
    /// piece's end (two arcs from their joint) or its start (hm1228-sk-slotuser2, a line and the arc from its end).
    /// Returns the curves and the end cap.
    fn line_arc_chain_slot(&mut self, mut items: Vec<(EntityId, bool)>, picked: &[EntityId], h: f64) -> Result<(Vec<EntityId>, EntityId)> {
        let n = items.len();
        let place = |id: EntityId| picked.iter().position(|p| *p == id);
        // A clockwise arc runs from its stored end to its start.
        let along = |sk: &Self, (id, fwd): (EntityId, bool)| fwd != sk.entity(id).is_some_and(|e| e.clockwise);
        if place(items[0].0) < place(items[n - 1].0) {
            items = items.into_iter().rev().map(|(id, fwd)| (id, !fwd)).collect();
        }
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by_key(|k| place(items[*k].0));
        // The side of the run that is each piece's own left.
        let own_left: Vec<usize> = items.iter().map(|i| if along(self, *i) { 0 } else { 1 }).collect();
        // The chain's points in traversal order.
        let mut pts: Vec<EntityId> = Vec::new();
        for (k, &(id, fwd)) in items.iter().enumerate() {
            let (s, e) = self.endpoints(id).ok_or(SketchError::UnknownEntity(id))?;
            let (s, e) = if fwd { (s, e) } else { (e, s) };
            if k == 0 {
                pts.push(s);
            }
            pts.push(e);
        }
        let at = |sk: &Self, p: EntityId| sk.point(p).unwrap_or_default();
        // The run's direction at each piece's start and end.
        let dirs: Vec<(DVec2, DVec2)> = items.iter().map(|&(id, fwd)| (self.run_direction(id, fwd, false), self.run_direction(id, fwd, true))).collect();
        if dirs.iter().any(|(a, b)| *a == DVec2::ZERO || *b == DVec2::ZERO) {
            return Err(SketchError::InvalidGeometry("degenerate slot centerline".into()));
        }
        // Each side's curves along the run (0 left of the chain, 1 right).
        let mut sides: [Vec<SlotSide>; 2] = [Vec::new(), Vec::new()];
        for (k, &(id, fwd)) in items.iter().enumerate() {
            let (a, b) = (at(self, pts[k]), at(self, pts[k + 1]));
            for (s, side) in sides.iter_mut().enumerate() {
                let left = if s == 0 { h } else { -h };
                let arc = match self.curve(id) {
                    Some(Curve2::Arc { center, radius, .. }) => {
                        // Left of a counter-clockwise run is towards its centre.
                        let r = if fwd { radius - left } else { radius + left };
                        if r <= self.tool_tol() {
                            return Err(SketchError::InvalidGeometry("slot is wider than the arc".into()));
                        }
                        Some((center, r))
                    }
                    _ => None,
                };
                side.push(SlotSide { a: a + dirs[k].0.perp() * left, b: b + dirs[k].1.perp() * left, arc, ccw: fwd });
            }
        }
        // The inner side of a corner trimmed where its curves cross.
        let mut outer_at: Vec<Option<usize>> = vec![None; n];
        for k in 1..n {
            let (d0, d1) = (dirs[k - 1].1, dirs[k].0);
            let turn = d0.perp_dot(d1);
            let straight = sides[0][k - 1].arc.is_none() && sides[0][k].arc.is_none();
            if turn.abs() < if straight { 1e-9 } else { 1e-6 } && (straight || d0.dot(d1) > 0.0) {
                continue;
            }
            let inner = if turn > 0.0 { 0 } else { 1 };
            let x = sides[inner][k - 1].crossing(&sides[inner][k], at(self, pts[k]));
            let x = x.ok_or_else(|| SketchError::InvalidGeometry("slot is too wide for a corner of its centerline".into()))?;
            sides[inner][k - 1].b = x;
            sides[inner][k].a = x;
            outer_at[k] = Some(1 - inner);
        }
        let vertices: Vec<DVec2> = pts.iter().map(|p| at(self, *p)).collect();
        let path: Vec<Curve2> = items.iter().filter_map(|i| self.curve(i.0)).collect();
        let outline = SlotOutline::new(&sides, &vertices, &outer_at, &path, h);
        let (start_vertex, end_vertex) = (pts[0], pts[n]);
        let vertex_of = |part: SlotPart| match part {
            SlotPart::Cap(0) => start_vertex,
            SlotPart::Corner(k) => pts[k],
            _ => end_vertex,
        };
        // Caps and corners run counter-clockwise round the chain, stored clockwise (as live, as round a line; live2
        // hm1219-sktools2-slot s193: a corner's arc listed from the next line's start).
        let round = |sk: &mut Self, run: &SlotRun| -> Result<(EntityId, EntityId, EntityId)> {
            let c = sk.add_point(at(sk, vertex_of(run.part)));
            let (a, b) = (sk.add_point(run.from), sk.add_point(run.to));
            let id = sk.add_arc_between(c, a, b)?;
            sk.set_clockwise(id, true);
            Ok((id, a, b))
        };
        let mut curves = Vec::new();
        // Per run of the outline: its curve and its points where the outline comes into it and leaves it.
        let mut made = vec![(end_vertex, end_vertex, end_vertex); outline.runs.len()];
        for &k in &order {
            for end in [0, 1].into_iter().filter(|e| k == e * (n - 1)) {
                for i in outline.of(SlotPart::Cap(end), true) {
                    made[i] = round(self, &outline.runs[i])?;
                    curves.push(made[i].0);
                }
            }
            for s in [own_left[k], 1 - own_left[k]] {
                let piece = &sides[s][k];
                for i in outline.of(SlotPart::Side(s, k), (own_left[k] == 0) != (s == 1)) {
                    // (The outline runs round the slot: along its right side, back on its left.)
                    let (a, b) = if s == 1 { (outline.runs[i].from, outline.runs[i].to) } else { (outline.runs[i].to, outline.runs[i].from) };
                    let (pa, pb) = (self.add_point(a), self.add_point(b));
                    let c = match piece.arc {
                        None if own_left[k] == 0 => self.add_line_between(pa, pb)?,
                        None => self.add_line_between(pb, pa)?,
                        Some((center, _)) => {
                            let c = self.add_point(center);
                            let arc = if piece.ccw { self.add_arc_between(c, pa, pb)? } else { self.add_arc_between(c, pb, pa)? };
                            // The sides run as the arc does, as round one arc.
                            let clockwise = self.entity(items[k].0).is_some_and(|e| e.clockwise);
                            self.set_clockwise(arc, clockwise);
                            arc
                        }
                    };
                    made[i] = if s == 1 { (c, pa, pb) } else { (c, pb, pa) };
                    curves.push(c);
                }
            }
        }
        for k in 1..n {
            for i in outline.of(SlotPart::Corner(k), true) {
                made[i] = round(self, &outline.runs[i])?;
                curves.push(made[i].0);
            }
        }
        // (The first picked piece's cap takes the width, the other one where only that is on the outline; an arc that is
        // whole before one that is cut: live2 hm1230-sk-slotloopsized, both caps cut, the Ø on the first corner.)
        let corners_picked = order.iter().flat_map(|k| [*k, *k + 1]).filter(|k| (1..n).contains(k)).map(SlotPart::Corner);
        let rounds: Vec<usize> = [SlotPart::Cap(1), SlotPart::Cap(0)].into_iter().chain(corners_picked).filter_map(|p| outline.of(p, true).first().copied()).collect();
        let Some(main) = rounds.iter().find(|i| !outline.runs[**i].cut).or(rounds.first()).copied() else {
            return Err(SketchError::InvalidGeometry("degenerate slot centerline".into()));
        };
        let main_cap = made[main].0;
        // Two pieces that meet at their own ends: each one's curve and its point there.
        let joint = |a: SlotPart, b: SlotPart| outline.joints.iter().find_map(|&(i, j)| {
            let (before, after) = ((made[i].0, made[i].2), (made[j].0, made[j].1));
            let pair = (outline.runs[i].part, outline.runs[j].part);
            if pair == (a, b) { Some((before, after)) } else { (pair == (b, a)).then_some((after, before)) }
        });
        let coincident = |((_, a), (_, b)): ((EntityId, EntityId), (EntityId, EntityId))| ConstraintKind::Coincident { a, b };
        let tangent = |((a, _), (b, _)): ((EntityId, EntityId), (EntityId, EntityId))| ConstraintKind::Tangent { a, b };
        let centre = |sk: &Self, i: usize| sk.entity(made[i].0).and_then(|e| e.center());
        let mut cons = Vec::new();
        for &k in &order {
            for end in [0, 1].into_iter().filter(|e| k == e * (n - 1)) {
                let cap = SlotPart::Cap(end);
                let Some(c) = outline.of(cap, true).first().and_then(|i| centre(self, *i)) else { continue };
                cons.push(ConstraintKind::Coincident { a: c, b: vertex_of(cap) });
                cons.extend([1 - end, end].into_iter().filter_map(|s| joint(cap, SlotPart::Side(s, k))).map(coincident));
                cons.extend([own_left[k], 1 - own_left[k]].into_iter().filter_map(|s| joint(cap, SlotPart::Side(s, k))).map(tangent));
            }
        }
        for k in 1..n {
            let Some(outer) = outer_at[k] else {
                // The piece drawn first names its left side's joint first.
                let (x, y) = if items[k - 1].0 < items[k].0 { (k - 1, k) } else { (k, k - 1) };
                let side = own_left[x];
                cons.extend(joint(SlotPart::Side(side, x), SlotPart::Side(side, y)).map(coincident));
                let (a, b) = if own_left[y] == side { (x, y) } else { (y, x) };
                cons.extend(joint(SlotPart::Side(1 - side, a), SlotPart::Side(1 - side, b)).map(coincident));
                continue;
            };
            let inner = 1 - outer;
            cons.extend(joint(SlotPart::Side(inner, k - 1), SlotPart::Side(inner, k)).map(coincident));
            let corner = SlotPart::Corner(k);
            let Some(c) = outline.of(corner, true).first().and_then(|i| centre(self, *i)) else { continue };
            cons.push(ConstraintKind::Coincident { a: c, b: pts[k] });
            let beside = [k - 1, k].map(|j| joint(corner, SlotPart::Side(outer, j)));
            cons.extend(beside.into_iter().flatten().map(coincident));
            cons.extend(beside.into_iter().flatten().map(tangent));
        }
        cons.extend(outline.crossings.iter().map(|&(i, j)| ConstraintKind::Coincident { a: made[i].2, b: made[j].1 }));
        // The other half of a piece cut in two lies on the first (live2 hm1230-sk-slothooksized, -slotloopsized).
        for (i, first) in outline.halves(&own_left) {
            if let (Some(a), Some(b)) = (centre(self, i), centre(self, first)) {
                cons.push(ConstraintKind::Coincident { a, b });
            }
            cons.push(ConstraintKind::Coincident { a: made[i].0, b: made[first].0 });
        }
        let main_vertex = vertex_of(outline.runs[main].part);
        let offset = |i: usize, master: EntityId, side: f64| ConstraintKind::Offset { reference: main_cap, curve: made[i].0, master_ref: main_vertex, master, side, by_param: false };
        let rounds_of = |part: SlotPart| outline.of(part, true).into_iter().filter(move |i| *i != main).map(move |i| (i, vertex_of(part)));
        for &k in &order {
            for end in [0, 1].into_iter().filter(|e| k == e * (n - 1)) {
                cons.extend(rounds_of(SlotPart::Cap(end)).map(|(i, v)| offset(i, v, 1.0)));
            }
            for s in [own_left[k], 1 - own_left[k]] {
                // Left of the chain is left of a line run forward and inside an arc run counter-clockwise.
                let left = if items[k].1 == (s == 0) { 1.0 } else { -1.0 };
                let side = if sides[s][k].arc.is_some() { -left } else { left };
                cons.extend(outline.of(SlotPart::Side(s, k), true).into_iter().map(|i| offset(i, items[k].0, side)));
            }
        }
        cons.extend((1..n).flat_map(|k| rounds_of(SlotPart::Corner(k))).map(|(i, v)| offset(i, v, 1.0)));
        for c in cons {
            let _ = self.add_constraint(c);
        }
        Ok((curves, main_cap))
    }

    /// The chain turns from `a` into `b` toward the side `d` offsets to (an inner corner).
    fn turns_toward(&self, a: (EntityId, bool), b: (EntityId, bool), d: f64) -> bool {
        self.run_direction(a.0, a.1, true).perp_dot(self.run_direction(b.0, b.1, false)) * d > 1e-12
    }

    /// Which curves of a chain of lines and arcs get a copy at `d`.
    fn chain_room(&self, items: &[(EntityId, bool)], closed: bool, round: bool, d: f64) -> Room {
        let chain: Option<Vec<Link>> = items.iter().map(|&(id, forward)| Some(Link { id, curve: self.curve(id)?, forward })).collect();
        chain.map_or(Room::Whole, |chain| room(&chain, closed, round, d))
    }

    /// An outline of lines with nothing left at `d`: live copies the first line picked alone, cut where the copy of the
    /// line at its own start would meet it, whatever the pick order (hm1228-sk-ofsstepdragin, rectthin, rectthinrev, rectthintop).
    fn offset_first_line(&mut self, items: &[(EntityId, bool)], d: f64, res: &mut EditResult) -> Result<()> {
        let along = |(id, forward): (EntityId, bool)| match self.curve(id) {
            Some(Curve2::Line { a, b }) => {
                let (from, to) = if forward { (a, b) } else { (b, a) };
                let aside = (to - from).normalize().perp() * d;
                Some((from + aside, to + aside))
            }
            _ => None,
        };
        let first = items[0];
        let before = if first.1 { items[items.len() - 1] } else { items[1] };
        let (Some((from, to)), Some((p, q))) = (along(first), along(before)) else {
            return Err(SketchError::OperationFailed("Nothing of the outline is left at this distance.".into()));
        };
        let (own_start, own_end) = if first.1 { (from, to) } else { (to, from) };
        let run = own_end - own_start;
        let turn = run.perp_dot(q - p);
        let cut = if turn.abs() > 1e-9 * run.length() * (q - p).length() { own_start + run * ((p - own_start).perp_dot(q - p) / turn) } else { own_start };
        let (start, end) = (self.add_point(cut), self.add_point(own_end));
        let copy = self.add_line_between(start, end)?;
        res.created.extend([start, end, copy]);
        self.link_offset_copies(&[(first.0, copy)], &[], d, res);
        Ok(())
    }

    fn offset_chain(&mut self, items: &[(EntityId, bool)], closed: bool, picked: &[EntityId], d: f64, round: bool, res: &mut EditResult) -> Result<()> {
        let tol = self.tool_tol();
        #[derive(Clone)]
        enum Off {
            Line { a: DVec2, b: DVec2 },
            /// Arc traversed from `s` to `e` around `center` (`ccw` traversal).
            Arc { center_pt: EntityId, center: DVec2, r: f64, s: DVec2, e: DVec2, ccw: bool },
            Fit { pts: Vec<DVec2> },
            /// Conic approximation of a conic's offset: start, control, end, rho.
            Conic { s: DVec2, c: DVec2, e: DVec2, rho: f64 },
            /// Least-squares cubic B-spline fit of the offset (few control points).
            Spline { n: Nurbs },
        }
        if !round && self.offset_cut_chain(items, closed, picked, d, res)? {
            return Ok(());
        }
        // lone closed curves
        if items.len() == 1 {
            let id = items[0].0;
            let c = self.curve(id).unwrap();
            if c.is_periodic() {
                match (&c, &self.entity(id).unwrap().geometry) {
                    (Curve2::Circle { radius, .. }, Geometry::Circle { center, .. }) => {
                        let r = radius - d;
                        if r <= tol {
                            return Err(SketchError::OperationFailed("Nothing of the circle is left at this distance.".into()));
                        }
                        let center = *center;
                        let nid = self.add_circle_at(center, r)?;
                        res.created.push(nid);
                        // Live: DISTANCE + one OFFSET on the circle pair.
                        self.add_c(res, ConstraintKind::Distance { a: id, b: nid, value: d.abs(), mode: crate::constraints::DistanceMode::Minimum });
                        self.add_c(res, ConstraintKind::OffsetPair { source: id, copy: nid, master_source: id, master_copy: nid, side: 1.0 });
                    }
                    _ => {
                        // ellipse: closed interpolating spline through offset samples
                        let pts = self.offset_samples(&c, true, d);
                        let mut ids: Vec<EntityId> = pts.iter().map(|q| self.add_point(*q)).collect();
                        res.created.extend(ids.iter().copied());
                        ids.push(ids[0]);
                        let nid = self.add_entity(Geometry::FitSpline { points: ids, handles: None }, false, false)?;
                        res.created.push(nid);
                        // Live om190-offset-ellipse: the spline copy gets OFFSET and DISTANCE too.
                        self.link_spline_offset(res, id, nid, d);
                    }
                }
                return Ok(());
            }
        }
        let room = match self.chain_room(items, closed, round, d) {
            Room::Whole => None,
            Room::Part(part) => Some(part),
            Room::Nothing => return self.offset_first_line(items, d, res),
        };
        let with_copy: Vec<(EntityId, bool)> = room.as_ref().map_or_else(|| items.to_vec(), |r| r.left.iter().map(|&k| items[k]).collect());
        let items = &with_copy[..];
        let mut offs: Vec<(EntityId, Off, DVec2, DVec2)> = Vec::new(); // (src, geometry, start, end)
        let mut verts: Vec<Option<EntityId>> = Vec::new(); // original vertex point between item k and k+1
        for (k, &(id, fwd)) in items.iter().enumerate() {
            let c = self.curve(id).unwrap();
            let e = self.entity(id).unwrap().clone();
            let off = match (&c, &e.geometry) {
                (Curve2::Line { a, b }, _) => {
                    let (p, q) = if fwd { (*a, *b) } else { (*b, *a) };
                    let n = (q - p).normalize().perp() * d;
                    Off::Line { a: p + n, b: q + n }
                }
                (Curve2::Arc { center, radius, start_angle, end_angle }, Geometry::Arc { center: cp, .. }) => {
                    // left of CCW traversal = toward the center
                    let r = if fwd { radius - d } else { radius + d };
                    if r <= tol {
                        return Err(SketchError::OperationFailed("An arc is too small to be offset by this distance.".into()));
                    }
                    let (a0, a1) = if fwd { (*start_angle, *end_angle) } else { (*end_angle, *start_angle) };
                    Off::Arc { center_pt: *cp, center: *center, r, s: *center + DVec2::from_angle(a0) * r, e: *center + DVec2::from_angle(a1) * r, ccw: fwd }
                }
                (_, Geometry::Conic { .. }) => match conic_offset(&c, fwd, d) {
                    Some((s, cc, e, rho)) => Off::Conic { s, c: cc, e, rho },
                    None => match greville_offset(&c, &e.geometry, fwd, d).or_else(|| fit_offset(&c, fwd, d)) {
                        Some(n) => Off::Spline { n },
                        None => Off::Fit { pts: self.offset_samples(&c, fwd, d) },
                    },
                },
                _ => match greville_offset(&c, &e.geometry, fwd, d).or_else(|| fit_offset(&c, fwd, d)) {
                    Some(n) => Off::Spline { n },
                    None => Off::Fit { pts: self.offset_samples(&c, fwd, d) },
                },
            };
            let (s, en) = match &off {
                Off::Line { a, b } => (*a, *b),
                Off::Arc { s, e, .. } => (*s, *e),
                Off::Fit { pts } => (pts[0], *pts.last().unwrap()),
                Off::Conic { s, e, .. } => (*s, *e),
                Off::Spline { n } => (n.ctrl[0], *n.ctrl.last().unwrap()),
            };
            offs.push((id, off, s, en));
            // shared original vertex with the next item
            let next = if k + 1 < items.len() { Some(k + 1) } else if closed { Some(0) } else { None };
            verts.push(next.and_then(|nk| {
                let (a_s, a_e) = self.endpoints(id)?;
                let my_end = if fwd { a_e } else { a_s };
                let (nid, nfwd) = items[nk];
                let (b_s, b_e) = self.endpoints(nid)?;
                let their_start = if nfwd { b_s } else { b_e };
                let _ = their_start;
                Some(my_end)
            }));
        }
        let n = offs.len();
        // junction points between consecutive offset curves
        let mut start_pt: Vec<Option<EntityId>> = vec![None; n];
        let mut end_pt: Vec<Option<EntityId>> = vec![None; n];
        let mut joint_arcs: Vec<(usize, EntityId, EntityId, EntityId)> = Vec::new(); // (after k, center, from, to)
        let joints = if closed { n } else { n.saturating_sub(1) };
        for k in 0..joints {
            let k2 = (k + 1) % n;
            let (e_k, s_k2) = (offs[k].3, offs[k2].2);
            let mut corner: Option<DVec2> = room.as_ref().and_then(|r| r.corners[k]);
            if corner.is_none() && (e_k - s_k2).length() <= 4.0 * tol {
                let p = self.add_point(e_k);
                res.created.push(p);
                end_pt[k] = Some(p);
                start_pt[k2] = Some(p);
                continue;
            }
            let vpt = verts[k].unwrap();
            let v = self.point(vpt).unwrap();
            // (The sources' directions: a copy cut at its other corner may have no length left.)
            let (t1, t2) = (self.run_direction(items[k].0, items[k].1, true), self.run_direction(items[k2].0, items[k2].1, false));
            // Two lines (live, qa4 OFF-CORNER): extended to meet at a sharp
            // corner, outside or inside alike (rounded outside with `round`).
            if let (Off::Line { a: a1, .. }, Off::Line { a: a2, .. }) = (&offs[k].1, &offs[k2].1)
                && (!round || self.turns_toward(items[k], items[k2], d))
                && corner.is_none()
            {
                let den = t1.perp_dot(t2);
                if den.abs() > 1e-12 {
                    let x = *a1 + t1 * ((*a2 - *a1).perp_dot(t2) / den);
                    let p = self.add_point(x);
                    res.created.push(p);
                    end_pt[k] = Some(p);
                    start_pt[k2] = Some(p);
                    offs[k].3 = x;
                    offs[k2].2 = x;
                    if let Off::Line { b, .. } = &mut offs[k].1 {
                        *b = x;
                    }
                    if let Off::Line { a, .. } = &mut offs[k2].1 {
                        *a = x;
                    }
                    continue;
                }
            }
            // inner corner: offsets cross near the vertex; an outer one: where the two run on meet
            let ext = |o: &Off, dd: DVec2| -> Option<Curve2> {
                match o {
                    Off::Line { a, b } => {
                        let far = 1e3 * ((*b - *a).length() + d.abs());
                        Some(Curve2::Line { a: *a - dd * far, b: *b + dd * far })
                    }
                    Off::Arc { center, r, .. } => Some(Curve2::Circle { center: *center, radius: *r }),
                    _ => None,
                }
            };
            if corner.is_none()
                && let (Some(c1), Some(c2)) = (ext(&offs[k].1, t1), ext(&offs[k2].1, t2))
            {
                let mut best: Option<(f64, DVec2)> = None;
                for x in intersect(&c1, &c2, tol) {
                    let dist = (x.point - v).length();
                    if dist <= 2.0 * d.abs() * (1.0 + 1e-6) + 10.0 * d.abs() && best.is_none_or(|b| dist < b.0) {
                        best = Some((dist, x.point));
                    }
                }
                // inner corner: the chain turns toward the offset side
                if let Some((_, x)) = best
                    && t1.perp_dot(t2) * d > 1e-12
                {
                    corner = Some(x);
                }
            }
            if !round && corner.is_none() && t1.perp_dot(t2) * d < -1e-12 {
                let on = |o: &(EntityId, Off, DVec2, DVec2), from: DVec2, ahead: DVec2| match &o.1 {
                    Off::Line { .. } => Some(RunOn::straight(from, ahead)),
                    Off::Arc { center, r, ccw, .. } => {
                        let (a, b) = ((o.2 - *center).to_angle(), (o.3 - *center).to_angle());
                        Some(RunOn::round(from, ahead, *center, r * if *ccw { ccw_sweep(a, b) } else { ccw_sweep(b, a) }))
                    }
                    _ => None,
                };
                corner = on(&offs[k], e_k, t1).zip(on(&offs[k2], s_k2, -t2)).and_then(|(a, b)| a.meets(&b));
            }
            if let Some(x) = corner {
                let p = self.add_point(x);
                res.created.push(p);
                end_pt[k] = Some(p);
                start_pt[k2] = Some(p);
                // update geometry ends
                offs[k].3 = x;
                offs[k2].2 = x;
                if let Off::Line { b, .. } = &mut offs[k].1 {
                    *b = x;
                }
                if let Off::Line { a, .. } = &mut offs[k2].1 {
                    *a = x;
                }
            } else {
                let p1 = self.add_point(e_k);
                let p2 = self.add_point(s_k2);
                res.created.extend([p1, p2]);
                end_pt[k] = Some(p1);
                start_pt[k2] = Some(p2);
                joint_arcs.push((k, vpt, p1, p2));
            }
        }
        // create offset curves
        let mut new_ids: Vec<EntityId> = Vec::new();
        for k in 0..n {
            let sp = match start_pt[k] {
                Some(p) => p,
                None => {
                    let p = self.add_point(offs[k].2);
                    res.created.push(p);
                    p
                }
            };
            let ep = match end_pt[k] {
                Some(p) => p,
                None => {
                    let p = self.add_point(offs[k].3);
                    res.created.push(p);
                    p
                }
            };
            let off = offs[k].1.clone();
            let id = match off {
                Off::Line { .. } => {
                    // (Offset's copy runs the way its line does: live2 hm1223-feel-hook s325, 73 copied lines of 73.)
                    let (a, b) = if items[k].1 || round { (sp, ep) } else { (ep, sp) };
                    let id = self.add_line_between(a, b)?;
                    res.created.push(id);
                    id
                }
                Off::Arc { center_pt, ccw, .. } => {
                    let id = if ccw { self.add_arc_between(center_pt, sp, ep)? } else { self.add_arc_between(center_pt, ep, sp)? };
                    self.set_clockwise(id, self.entity(offs[k].0).is_some_and(|e| e.clockwise));
                    res.created.push(id);
                    id
                }
                Off::Spline { n } => {
                    let mut control = vec![sp];
                    for q in &n.ctrl[1..n.ctrl.len() - 1] {
                        let p = self.add_point(*q);
                        res.created.push(p);
                        control.push(p);
                    }
                    control.push(ep);
                    let id = self.add_entity(Geometry::BSpline { control, degree: n.degree, knots: n.knots, weights: None }, false, false)?;
                    res.created.push(id);
                    id
                }
                Off::Conic { c, rho, .. } => {
                    let cp = self.add_point(c);
                    res.created.push(cp);
                    let id = self.add_entity(Geometry::Conic { start: sp, control: cp, end: ep, rho }, false, false)?;
                    res.created.push(id);
                    id
                }
                Off::Fit { pts } => {
                    let mut ids = vec![sp];
                    for q in &pts[1..pts.len() - 1] {
                        let p = self.add_point(*q);
                        res.created.push(p);
                        ids.push(p);
                    }
                    ids.push(ep);
                    let id = self.add_entity(Geometry::FitSpline { points: ids, handles: None }, false, false)?;
                    res.created.push(id);
                    id
                }
            };
            new_ids.push(id);
        }
        for (k, vpt, p1, p2) in joint_arcs {
            let v = self.point(vpt).unwrap();
            let (a1, a2) = ((self.point(p1).unwrap() - v).to_angle(), (self.point(p2).unwrap() - v).to_angle());
            let arc = if ccw_sweep(a1, a2) <= PI { self.add_arc_between(vpt, p1, p2)? } else { self.add_arc_between(vpt, p2, p1)? };
            res.created.push(arc);
            if let Some(&prev) = new_ids.get(k) {
                self.add_c(res, ConstraintKind::Tangent { a: prev, b: arc });
            }
            if let Some(&next) = new_ids.get((k + 1) % n) {
                self.add_c(res, ConstraintKind::Tangent { a: next, b: arc });
            }
        }
        // Live (behaviours "psb (10-24 j) sketch offset constraints"): the
        // first line / arc pair gets the offset DISTANCE dimension, every
        // other one an OFFSET constraint tied to that pair (a lone pair, one
        // OFFSET on itself), so the copy follows its source and the distance
        // stays editable.
        if n == 1 && matches!(offs[0].1, Off::Spline { .. } | Off::Fit { .. }) {
            // A lone spline or conic (live om190-offset-spline, om204-offset-conic): OFFSET and DISTANCE on it and its copy.
            self.link_spline_offset(res, offs[0].0, new_ids[0], d);
            return Ok(());
        }
        let copies: Vec<(EntityId, EntityId)> = offs.iter().map(|o| o.0).zip(new_ids).collect();
        self.link_offset_copies(&copies, picked, d, res);
        Ok(())
    }

    /// The line or arc of `copies` (source, copy) `picked` first (live2 hm1228-sk-ofsagainst; else their first) gets the DISTANCE, every other one an OFFSET tied to that pair (a lone
    /// pair, one OFFSET on itself); without one, the first spline does and the others of its source are tied to it.
    pub(crate) fn link_offset_copies(&mut self, copies: &[(EntityId, EntityId)], picked: &[EntityId], d: f64, res: &mut EditResult) {
        let mut linked: Vec<(EntityId, EntityId)> = copies.iter().copied().filter(|&(s, _)| self.kind(s).is_some_and(|k| k == EntityKind::Line || k.is_circular())).collect();
        if let Some(at) = picked.iter().find_map(|id| linked.iter().position(|(s, _)| s == id)) {
            linked[..=at].rotate_right(1);
        }
        let Some(&(ms, mc)) = linked.first() else {
            let Some(&(source, first)) = copies.first() else { return };
            self.link_spline_offset(res, source, first, d);
            for &(from, copy) in &copies[1..] {
                self.add_c(res, ConstraintKind::OffsetPair { source: from, copy, master_source: source, master_copy: first, side: 1.0 });
            }
            return;
        };
        self.add_c(res, ConstraintKind::Distance { a: ms, b: mc, value: d.abs(), mode: crate::constraints::DistanceMode::Minimum });
        let master = self.signed_offset(ms, mc);
        if linked.len() == 1 {
            // A lone pair: one OFFSET on it alone (live, a single line).
            self.add_c(res, ConstraintKind::OffsetPair { source: ms, copy: mc, master_source: ms, master_copy: mc, side: 1.0 });
        }
        for &(source, copy) in &linked[1..] {
            if let (Some(sm), Some(sk)) = (master, self.signed_offset(source, copy))
                && sm.abs() > self.tool_tol()
            {
                self.add_c(res, ConstraintKind::OffsetPair { source, copy, master_source: ms, master_copy: mc, side: (sk / sm).signum() });
            }
        }
        for &(source, copy) in copies.iter().filter(|c| !linked.contains(c)) {
            self.add_c(res, ConstraintKind::OffsetPair { source, copy, master_source: ms, master_copy: mc, side: 1.0 });
        }
    }

    /// A spline of a chain `picked` first gets the DISTANCE, every other copy an OFFSET tied to that pair (live2
    /// hm1228-sk-ofssplline, -ofsorigbez, -ofssplclosed, -ofsorigloop). False when another curve was.
    pub(crate) fn link_from_spline(&mut self, copies: &[(EntityId, EntityId)], picked: &[EntityId], d: f64, res: &mut EditResult) -> bool {
        let Some(&(ms, mc)) = picked.iter().find_map(|id| copies.iter().find(|(s, _)| s == id)) else { return false };
        if !matches!(self.kind(ms), Some(EntityKind::BSpline | EntityKind::FitSpline)) {
            return false;
        }
        self.link_spline_offset(res, ms, mc, d);
        for &(source, copy) in copies.iter().filter(|c| c.1 != mc) {
            let side = self.signed_offset(source, copy).map_or(1.0, f64::signum);
            self.add_c(res, ConstraintKind::OffsetPair { source, copy, master_source: ms, master_copy: mc, side });
        }
        true
    }

    /// A spline, conic or ellipse and its spline copy `d` from it: one OFFSET on the pair, then their DISTANCE, which holds the
    /// copy at that offset (the solver's spline offset needs the OFFSET to find the pair).
    fn link_spline_offset(&mut self, res: &mut EditResult, source: EntityId, copy: EntityId, d: f64) {
        self.add_c(res, ConstraintKind::OffsetPair { source, copy, master_source: source, master_copy: copy, side: 1.0 });
        self.add_c(res, ConstraintKind::Distance { a: source, b: copy, value: d.abs(), mode: crate::constraints::DistanceMode::Minimum });
    }

    /// An offset copy already in the sketch linked to its source as the Offset tool links its copies (a translated
    /// sketch: live's OFFSET, its first pair `master_source` / `master_copy`), the pairs' sense as they lie.
    pub fn link_offset_pair(&mut self, source: EntityId, copy: EntityId, master_source: EntityId, master_copy: EntityId) -> Result<ConstraintId> {
        let side = if (source, copy) == (master_source, master_copy) {
            1.0
        } else {
            let (sk, sm) = (self.signed_offset(source, copy), self.signed_offset(master_source, master_copy));
            match (sk, sm) {
                (Some(sk), Some(sm)) if sm.abs() > 1e-12 && sk.abs() > 1e-12 => (sk / sm).signum(),
                _ => return Err(SketchError::InvalidGeometry("an offset pair: a line or an arc and its copy, apart".into())),
            }
        };
        self.add_constraint(ConstraintKind::OffsetPair { source, copy, master_source, master_copy, side })
    }

    /// A copy's signed offset from its source, as the solver's OffsetPair
    /// measures it: lines, the copy's start from the source line (left of
    /// its start → end positive); arcs, the radius difference.
    pub(crate) fn signed_offset(&self, source: EntityId, copy: EntityId) -> Option<f64> {
        // A point's offset: the radius of the arc round it.
        if self.kind(source) == Some(EntityKind::Point) {
            return match self.curve(copy)? {
                Curve2::Arc { radius, .. } | Curve2::Circle { radius, .. } => Some(radius),
                _ => None,
            };
        }
        match (self.curve(source)?, self.curve(copy)?) {
            (Curve2::Line { .. }, Curve2::Line { .. }) => {
                let (s0, s1) = self.endpoints(source)?;
                let (c0, _) = self.endpoints(copy)?;
                let (a, b, p) = (self.point(s0)?, self.point(s1)?, self.point(c0)?);
                Some((b - a).perp_dot(p - a) / (b - a).length())
            }
            (Curve2::Arc { radius: rs, .. } | Curve2::Circle { radius: rs, .. }, Curve2::Arc { radius: rc, .. } | Curve2::Circle { radius: rc, .. }) => Some(rc - rs),
            _ => None,
        }
    }

    /// Points of the offset of `c` for an interpolating spline: as few as
    /// needed for the spline through them to stay within a small tolerance
    /// of the true offset (avoids dense splines when offsetting conics,
    /// ellipses and splines).
    fn offset_samples(&self, c: &Curve2, fwd: bool, d: f64) -> Vec<DVec2> {
        let (a, b) = c.domain();
        let periodic = c.is_periodic();
        let offset_at = |t: f64| -> DVec2 {
            let der = c.ders(t);
            let dir = if fwd { der[1] } else { -der[1] };
            der[0] + dir.normalize_or_zero().perp() * d
        };
        // Arc-length parametrization of the offset curve (samples spread
        // evenly along it, not along the source parameter).
        const DENSE: usize = 256;
        let ts: Vec<f64> = (0..=DENSE).map(|i| a + (b - a) * i as f64 / DENSE as f64).collect();
        let mut acc = vec![0.0];
        let mut prev = offset_at(a);
        for t in &ts[1..] {
            let q = offset_at(*t);
            acc.push(acc.last().unwrap() + (q - prev).length());
            prev = q;
        }
        let total = *acc.last().unwrap();
        let param_at = |s: f64| -> f64 {
            if total <= 1e-300 {
                return a + (b - a) * s;
            }
            let target = s * total;
            let k = acc.partition_point(|x| *x < target).clamp(1, DENSE);
            let (l0, l1) = (acc[k - 1], acc[k]);
            let f = if l1 > l0 { (target - l0) / (l1 - l0) } else { 0.0 };
            ts[k - 1] + (ts[k] - ts[k - 1]) * f
        };
        let sample = |n: usize| -> Vec<DVec2> {
            let mut pts: Vec<DVec2> = (0..=n).map(|i| offset_at(param_at(i as f64 / n as f64))).collect();
            if !fwd {
                pts.reverse();
            }
            if periodic {
                pts.pop();
            }
            pts
        };
        let tol = ((c.size() + d.abs()) * 2e-4).max(1e-9);
        let mut n = if periodic { 6 } else { 3 };
        loop {
            let pts = sample(n);
            if n >= 64 {
                return pts;
            }
            let mut fit = pts.clone();
            if periodic {
                fit.push(fit[0]);
            }
            if let Some(nb) = Nurbs::interpolate(&fit) {
                let cv = Curve2::Nurbs(nb);
                let ok = (0..2 * n).all(|i| cv.distance(offset_at(param_at((i as f64 + 0.5) / (2 * n) as f64))) <= tol);
                if ok {
                    return pts;
                }
            }
            n += (n / 2).max(1);
        }
    }

    /// Bounding box of a set of entities.
    pub fn entities_bbox(&self, ids: &[EntityId]) -> BBox {
        ids.iter().filter_map(|i| self.entity_bbox(*i)).fold(BBox::EMPTY, |a, b| a.union(&b))
    }

}

/// One curve of a slot's side along the run: from `a` to `b`, round `arc`'s centre at its radius (`ccw` or not) or
/// straight.
struct SlotSide {
    a: DVec2,
    b: DVec2,
    arc: Option<(DVec2, f64)>,
    ccw: bool,
}

/// A piece of a slot's outline: the cap on the chain's start (0) or end (1), the side (0 left, 1 right) of its k-th curve,
/// the arc round the corner before its k-th curve.
#[derive(Clone, Copy, PartialEq, Debug)]
enum SlotPart {
    Cap(usize),
    Side(usize, usize),
    Corner(usize),
}

/// A stretch of a slot's outline: the piece it is of, how far along that piece it starts, where the outline comes into it
/// and leaves it, and whether a crossing cuts the piece.
struct SlotRun {
    part: SlotPart,
    start: f64,
    from: DVec2,
    to: DVec2,
    cut: bool,
}

/// A slot's outline, counter-clockwise. Where its path comes back so close to itself that the outline would cross itself,
/// only the edge of all of it is left (live2 hm1228-sk-slotfree s167, -slotbreak2 t2 s77, s185: two tangent arcs, the open
/// ends 9 and 15 mm apart, 20 wide: no cap on the first picked, no inner sides). A ring inside stays where one of its
/// pieces is cut in two and the other half is on the rest of the outline (hm1230-sk-slothooksized, -slotloopsized: lines).
struct SlotOutline {
    runs: Vec<SlotRun>,
    /// The runs that follow each other at their pieces' own ends, and those that do at a crossing.
    joints: Vec<(usize, usize)>,
    crossings: Vec<(usize, usize)>,
}

impl SlotOutline {
    fn new(sides: &[Vec<SlotSide>; 2], vertices: &[DVec2], outer_at: &[Option<usize>], path: &[Curve2], h: f64) -> Self {
        let n = sides[0].len();
        let round = |c: DVec2, a: DVec2, b: DVec2| SlotSide { a, b, arc: Some((c, h)), ccw: true };
        let mut whole = vec![(SlotPart::Cap(0), round(vertices[0], sides[0][0].a, sides[1][0].a))];
        for (s, ks) in [(1, (0..n).collect::<Vec<_>>()), (0, (0..n).rev().collect())] {
            for k in ks {
                let side = &sides[s][k];
                let corner = |k: usize| (k > 0 && k < n && outer_at[k] == Some(s)).then_some(k);
                if s == 1 {
                    if let Some(k) = corner(k) {
                        whole.push((SlotPart::Corner(k), round(vertices[k], sides[1][k - 1].b, side.a)));
                    }
                    whole.push((SlotPart::Side(s, k), SlotSide { a: side.a, b: side.b, arc: side.arc, ccw: side.ccw }));
                    continue;
                }
                if let Some(j) = corner(k + 1) {
                    whole.push((SlotPart::Corner(j), round(vertices[j], sides[0][j].a, side.b)));
                }
                whole.push((SlotPart::Side(s, k), SlotSide { a: side.b, b: side.a, arc: side.arc, ccw: !side.ccw }));
            }
            if s == 1 {
                whole.push((SlotPart::Cap(1), round(vertices[n], sides[1][n - 1].b, sides[0][n - 1].b)));
            }
        }
        // The width sits on a cap or a corner: an outline without one stays as it is.
        Self::outside(&whole, path, h).filter(|o| o.runs.iter().any(|r| !matches!(r.part, SlotPart::Side(..)))).unwrap_or_else(|| Self {
            runs: whole.iter().map(|(part, c)| SlotRun { part: *part, start: 0.0, from: c.a, to: c.b, cut: false }).collect(),
            joints: (0..whole.len()).map(|i| (i, (i + 1) % whole.len())).collect(),
            crossings: Vec::new(),
        })
    }

    /// What is left of an outline that crosses itself; none where it doesn't.
    fn outside(whole: &[(SlotPart, SlotSide)], path: &[Curve2], h: f64) -> Option<Self> {
        let n = whole.len();
        let near = h * 1e-4;
        // Each piece's crossings: how far along it, the other piece, how far along that.
        let mut hits: Vec<Vec<(f64, usize, f64)>> = vec![Vec::new(); n];
        for i in 0..n {
            for j in i + 1..n {
                let (a, b) = (&whole[i].1, &whole[j].1);
                for x in a.meets(b) {
                    let joint = [(a.b, b.a, j == i + 1), (b.b, a.a, (j + 1) % n == i)].iter().any(|(p, q, next)| *next && p.distance(x) < near && q.distance(x) < near);
                    let (Some(t), Some(u)) = (a.along(x), b.along(x)) else { continue };
                    if !joint {
                        hits[i].push((t, j, u));
                        hits[j].push((u, i, t));
                    }
                }
            }
        }
        if hits.iter().all(Vec::is_empty) {
            return None;
        }
        // The stretches between the crossings that no other piece covers: half the width from the whole path.
        let mut left: Vec<(usize, f64, f64)> = Vec::new();
        for (i, (_, piece)) in whole.iter().enumerate() {
            let mut cuts: Vec<f64> = hits[i].iter().map(|h| h.0).chain([0.0, 1.0]).collect();
            cuts.sort_by(f64::total_cmp);
            let free = |a: f64, b: f64| path.iter().all(|c| c.distance(piece.at((a + b) / 2.0)) > h - near);
            left.extend(cuts.windows(2).map(|w| (i, w[0], w[1])).filter(|&(_, a, b)| b - a > 1e-9 && free(a, b)));
        }
        let from = |(i, t): (usize, f64)| left.iter().position(|r| r.0 == i && r.1 == t);
        let to = |(i, t): (usize, f64)| left.iter().position(|r| r.0 == i && r.2 == t);
        // Which stretch follows each one, and whether it does at a crossing.
        let mut next: Vec<Option<(usize, bool)>> = vec![None; left.len()];
        for (i, hits) in hits.iter().enumerate() {
            if let (Some(a), Some(b)) = (to((i, 1.0)), from(((i + 1) % n, 0.0))) {
                next[a] = Some((b, false));
            }
            for &(t, j, u) in hits {
                if let (Some(a), Some(b)) = (to((i, t)), from((j, u))) {
                    next[a] = Some((b, true));
                }
            }
        }
        let ring = |first: usize| -> Option<Vec<usize>> {
            let mut ring = vec![first];
            while ring.len() <= left.len() {
                let k = next[ring[ring.len() - 1]]?.0;
                if k == first {
                    return Some(ring);
                }
                ring.push(k);
            }
            None
        };
        // The point furthest right is outside.
        let (piece, t) = (0..n).filter_map(|i| whole[i].1.rightmost().map(|(t, x)| (i, t, x))).max_by(|a, b| a.2.total_cmp(&b.2)).map(|(i, t, _)| (i, t))?;
        let mut kept = ring(left.iter().position(|r| r.0 == piece && (r.1..=r.2).contains(&t))?)?;
        while let Some(k) = (0..left.len()).find(|k| !kept.contains(k) && kept.iter().any(|j| left[*j].0 == left[*k].0)) {
            kept.extend(ring(k)?);
        }
        let links = |crossing: bool| kept.iter().enumerate().filter_map(|(a, i)| {
            let (j, at_crossing) = next[*i]?;
            let b = kept.iter().position(|k| *k == j)?;
            (at_crossing == crossing).then_some((a, b))
        }).collect();
        let runs = kept.iter().map(|k| left[*k]).map(|(i, a, b)| SlotRun { part: whole[i].0, start: a, from: whole[i].1.at(a), to: whole[i].1.at(b), cut: b - a < 1.0 });
        Some(Self { runs: runs.collect(), joints: links(false), crossings: links(true) })
    }

    /// The runs that are left of a part, in the outline's direction or, `back`, against it.
    fn of(&self, part: SlotPart, back: bool) -> Vec<usize> {
        let mut runs: Vec<usize> = (0..self.runs.len()).filter(|i| self.runs[*i].part == part).collect();
        runs.sort_by(|a, b| self.runs[*a].start.total_cmp(&self.runs[*b].start));
        if back {
            runs.reverse();
        }
        runs
    }

    /// The further runs of the parts that are cut in two, each with its part's first one as drawn.
    fn halves(&self, own_left: &[usize]) -> Vec<(usize, usize)> {
        let mut halves = Vec::new();
        for i in 0..self.runs.len() {
            let part = self.runs[i].part;
            let back = if let SlotPart::Side(s, k) = part { (own_left[k] == 0) != (s == 1) } else { true };
            let first = self.of(part, back)[0];
            if first != i {
                halves.push((i, first));
            }
        }
        halves
    }
}

impl SlotSide {
    /// How far along the curve `p` on it is, 0 to 1; none past its ends.
    fn along(&self, p: DVec2) -> Option<f64> {
        let t = match self.arc {
            None => (p - self.a).dot(self.b - self.a) / (self.b - self.a).length_squared(),
            Some((c, _)) => {
                let [a, b, p] = [self.a, self.b, p].map(|q| (q - c).to_angle());
                if self.ccw { ccw_sweep(a, p) / ccw_sweep(a, b) } else { ccw_sweep(p, a) / ccw_sweep(b, a) }
            }
        };
        (0.0..=1.0).contains(&t).then_some(t)
    }

    fn at(&self, t: f64) -> DVec2 {
        if t <= 0.0 || t >= 1.0 {
            return if t <= 0.0 { self.a } else { self.b };
        }
        let Some((c, r)) = self.arc else { return self.a.lerp(self.b, t) };
        let [a, b] = [self.a, self.b].map(|q| (q - c).to_angle());
        c + DVec2::from_angle(if self.ccw { a + ccw_sweep(a, b) * t } else { a - ccw_sweep(b, a) * t }) * r
    }

    /// Its point furthest right: how far along, and its x.
    fn rightmost(&self) -> Option<(f64, f64)> {
        let top = self.arc.and_then(|(c, r)| self.along(c + DVec2::X * r).map(|t| (t, c.x + r)));
        [Some((0.0, self.a.x)), Some((1.0, self.b.x)), top].into_iter().flatten().max_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// Where the lines or circles of the two cross (not where they touch).
    fn meets(&self, other: &SlotSide) -> Vec<DVec2> {
        self.crossings(other).into_iter().filter(|x| {
            let run = |s: &SlotSide| s.arc.map_or(s.b - s.a, |(c, _)| (*x - c).perp()).normalize_or_zero();
            run(self).perp_dot(run(other)).abs() > 1e-6
        }).collect()
    }

    /// Where this curve, run on past its end, crosses `next` run back, nearest `near`; none when a crossing would leave
    /// an arc less than nothing.
    fn crossing(&self, next: &SlotSide, near: DVec2) -> Option<DVec2> {
        let x = self.crossings(next).into_iter().min_by(|p, q| (*p - near).length_squared().total_cmp(&(*q - near).length_squared()))?;
        let left = |s: &SlotSide, a: DVec2, b: DVec2| {
            let Some((c, _)) = s.arc else { return 0.0 };
            let (a, b) = ((a - c).to_angle(), (b - c).to_angle());
            if s.ccw { ccw_sweep(a, b) } else { ccw_sweep(b, a) }
        };
        (left(self, self.a, x) <= left(self, self.a, self.b) && left(next, x, next.b) <= left(next, next.a, next.b)).then_some(x)
    }

    /// Where the whole lines or circles of the two cross.
    fn crossings(&self, next: &SlotSide) -> Vec<DVec2> {
        let on_line = |l: &SlotSide, (c, r): (DVec2, f64)| -> Vec<DVec2> {
            let d = (l.b - l.a).normalize_or_zero();
            let foot = l.a + d * (c - l.a).dot(d);
            let q = r * r - (c - foot).length_squared();
            if q < 0.0 { Vec::new() } else { vec![foot + d * q.sqrt(), foot - d * q.sqrt()] }
        };
        match (self.arc, next.arc) {
            (None, None) => {
                let (d1, d2) = (self.b - self.a, next.b - next.a);
                vec![self.a + d1 * ((next.a - self.a).perp_dot(d2) / d1.perp_dot(d2))]
            }
            (None, Some(c)) => on_line(self, c),
            (Some(c), None) => on_line(next, c),
            (Some((c1, r1)), Some((c2, r2))) => {
                let (d, l) = ((c2 - c1).normalize_or_zero(), (c2 - c1).length());
                let x = (l * l + r1 * r1 - r2 * r2) / (2.0 * l);
                let q = r1 * r1 - x * x;
                if l < 1e-12 || q < 0.0 { Vec::new() } else { vec![c1 + d * x + d.perp() * q.sqrt(), c1 + d * x - d.perp() * q.sqrt()] }
            }
        }
    }
}

/// Offset of a conic approximated by a conic: the ends move along their
/// normals, the control point is where the offset end tangents meet and rho
/// puts the shoulder on the true offset. Exact for circular conics; `None`
/// when it leaves the true offset by more than a fit may (the caller then
/// fits a spline). Returns (start, control, end, rho) in traversal order.
fn conic_offset(c: &Curve2, fwd: bool, d: f64) -> Option<(DVec2, DVec2, DVec2, f64)> {
    let (a, b) = c.domain();
    let off = |t: f64| -> (DVec2, DVec2) {
        let der = c.ders(t);
        let tan = der[1].normalize_or_zero();
        let dir = if fwd { tan } else { -tan };
        (der[0] + dir.perp() * d, tan)
    };
    let ((s, ts), (e, te)) = (off(a), off(b));
    let den = ts.perp_dot(te);
    if den.abs() < 1e-9 {
        return None;
    }
    let k = (e - s).perp_dot(te) / den;
    let ctrl = s + ts * k;
    let m = (s + e) * 0.5;
    let (shoulder, _) = off((a + b) * 0.5);
    let mc = ctrl - m;
    let rho = (shoulder - m).dot(mc) / mc.length_squared().max(1e-300);
    if !(0.01..=0.99).contains(&rho) {
        return None;
    }
    let approx = Curve2::Nurbs(Nurbs::conic(s, ctrl, e, rho));
    let ok = (1..32).all(|i| approx.distance(off(a + (b - a) * i as f64 / 32.0).0) <= crate::offset::fit_tol(d));
    if !ok {
        return None;
    }
    Some(if fwd { (s, ctrl, e, rho) } else { (e, ctrl, s, rho) })
}

/// Offset of an open spline or conic as live builds it (live om190-offset-spline, om204-slot-spline, om204-offset-conic: its poles to 1e-4 mm): a
/// clamped cubic over the source's parameter through the true offset at its Greville points, its spans halved till it
/// keeps within [`crate::offset::fit_tol`] of the offset ([`crate::offset::MAX_SPANS`] at most). Returned in traversal order.
fn greville_offset(c: &Curve2, g: &Geometry, fwd: bool, d: f64) -> Option<Nurbs> {
    if !matches!(g, Geometry::BSpline { .. } | Geometry::FitSpline { .. } | Geometry::Conic { .. } | Geometry::EllipticalArc { .. }) || c.is_periodic() {
        return None;
    }
    let (a, b) = c.domain();
    let off = |u: f64| -> DVec2 {
        let der = c.ders(a + (b - a) * u);
        der[0] + der[1].normalize_or_zero().perp() * d * if fwd { 1.0 } else { -1.0 }
    };
    let mut breaks = vec![0.0, 1.0];
    loop {
        let fit = interpolate_at_greville(&breaks, &off)?;
        let strays: Vec<bool> = breaks
            .windows(2)
            .map(|w| (1..32).any(|i| {
                let u = w[0] + (w[1] - w[0]) * f64::from(i) / 32.0;
                fit.point(u).distance(off(u)) > crate::offset::fit_tol(d)
            }))
            .collect();
        if !strays.contains(&true) || breaks.len() > crate::offset::MAX_SPANS {
            return Some(if fwd { fit } else { reversed(fit) });
        }
        let mut next = Vec::with_capacity(breaks.len() * 2);
        for (w, s) in breaks.windows(2).zip(&strays) {
            next.push(w[0]);
            if *s {
                next.push(0.5 * (w[0] + w[1]));
            }
        }
        next.push(1.0);
        breaks = next;
    }
}

/// The clamped cubic on `breaks` (0..1) through `f` at its Greville points.
pub(crate) fn interpolate_at_greville(breaks: &[f64], f: &dyn Fn(f64) -> DVec2) -> Option<Nurbs> {
    let knots: Vec<f64> = [0.0; 3].into_iter().chain(breaks.iter().copied()).chain([1.0; 3]).collect();
    let n = knots.len() - 4;
    let mut fit = Nurbs { degree: 3, knots, ctrl: vec![DVec2::ZERO; n], weights: None };
    // Row `i`'s columns `i - 3` to `i + 3`: at its Greville point only those are not zero, and it needs no pivoting.
    let mut rows = vec![[0.0f64; 7]; n];
    let mut rhs = vec![DVec2::ZERO; n];
    for i in 0..n {
        let u = (fit.knots[i + 1] + fit.knots[i + 2] + fit.knots[i + 3]) / 3.0;
        if i == n - 1 {
            rows[i][3] = 1.0;
        } else {
            let span = fit.find_span(u);
            for (j, v) in fit.basis_ders(span, u, 0)[0].iter().enumerate().filter(|(_, v)| **v != 0.0) {
                *rows[i].get_mut((span + j).checked_sub(i)?)? = *v;
            }
        }
        rhs[i] = f(u);
    }
    for i in 0..n {
        let (row, own) = (rows[i], rhs[i]);
        for below in i + 1..n.min(i + 4) {
            let by = rows[below][3 + i - below] / row[3];
            for col in 0..4 {
                rows[below][3 + i + col - below] -= by * row[3 + col];
            }
            rhs[below] -= own * by;
        }
    }
    for i in (0..n).rev() {
        let known: DVec2 = (1..4).filter(|j| i + j < n).map(|j| rhs[i + j] * rows[i][3 + j]).sum();
        rhs[i] = (rhs[i] - known) / rows[i][3];
    }
    if !rhs.iter().all(|p| p.is_finite()) {
        return None;
    }
    fit.ctrl = rhs;
    Some(fit)
}

fn reversed(mut n: Nurbs) -> Nurbs {
    n.ctrl.reverse();
    n.knots = n.knots.iter().rev().map(|k| 1.0 - k).collect();
    n
}

/// Offset of an open curve as a least-squares cubic B-spline with as few
/// control points as keep it within tolerance of the true offset. Returned
/// in traversal order.
fn fit_offset(c: &Curve2, fwd: bool, d: f64) -> Option<Nurbs> {
    if c.is_periodic() {
        return None;
    }
    let (a, b) = c.domain();
    let off = |t: f64| -> DVec2 {
        let der = c.ders(t);
        let dir = if fwd { der[1] } else { -der[1] };
        der[0] + dir.normalize_or_zero().perp() * d
    };
    const M: usize = 160;
    let mut pts: Vec<DVec2> = (0..=M).map(|i| off(a + (b - a) * i as f64 / M as f64)).collect();
    if !fwd {
        pts.reverse();
    }
    let tol = ((c.size() + d.abs()) * 2e-4).max(1e-9);
    for n in 4..=24 {
        let Some(fit) = Nurbs::fit_least_squares(&pts, n) else { continue };
        let cv = Curve2::Nurbs(fit.clone());
        if pts.iter().all(|q| cv.distance(*q) <= tol) {
            return Some(fit);
        }
    }
    None
}
