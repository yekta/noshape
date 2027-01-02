//! Compound creation tools (Onshape toolbar): rectangles, polygons, slots,
//! arcs and circles, built from primitive entities plus constraints.

use crate::constraints::ConstraintKind;
use crate::entities::{EntityKind, Geometry};
use crate::solver::DragHandle;
use crate::ids::{ConstraintId, EntityId};
use crate::sketch::{Result, Sketch, SketchError};
use glam::DVec2;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashSet};
use std::f64::consts::PI;

/// Entities and constraints created by a shape tool.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ShapeIds {
    /// Defining points (corners, centers, ...).
    pub points: Vec<EntityId>,
    /// Regular (profile) curves, in loop order.
    pub curves: Vec<EntityId>,
    /// Construction entities (diagonals, construction circles, center lines).
    pub construction: Vec<EntityId>,
    pub constraints: Vec<ConstraintId>,
}

/// Circle through three points: (center, radius).
pub fn circle_through(p1: DVec2, p2: DVec2, p3: DVec2) -> Option<(DVec2, f64)> {
    let a = p2 - p1;
    let b = p3 - p1;
    let d = 2.0 * a.perp_dot(b);
    if d.abs() < 1e-14 * a.length_squared().max(b.length_squared()).max(1e-300) {
        return None;
    }
    let (a2, b2) = (a.length_squared(), b.length_squared());
    let c = DVec2::new(b.y * a2 - a.y * b2, a.x * b2 - b.x * a2) / d;
    Some((p1 + c, c.length()))
}

impl Sketch {
    fn closed_polyline(&mut self, pts: &[EntityId]) -> Vec<EntityId> {
        let n = pts.len();
        (0..n).map(|k| self.add_line_between(pts[k], pts[(k + 1) % n]).unwrap()).collect()
    }

    fn c(&mut self, out: &mut ShapeIds, k: ConstraintKind) {
        if let Ok(id) = self.add_constraint(k) {
            out.constraints.push(id);
        }
    }

    /// Axis-aligned rectangle from two opposite corners. Live Onshape (REST,
    /// qa5 sketch tools; behaviours "spec: skasm sketch tools"): Perpendicular
    /// top / left, Parallel bottom / top and left / right, Horizontal top,
    /// where "top" is the edge at `p1`'s y and "left" the one at `p0`'s x. Each edge runs from `p0`'s side to `p1`'s
    /// (live: a revolve about the left edge of a rectangle drawn up from the origin has its cylinder's z down).
    pub fn corner_rectangle(&mut self, p0: DVec2, p1: DVec2) -> ShapeIds {
        let pts: Vec<EntityId> = [p0, DVec2::new(p1.x, p0.y), p1, DVec2::new(p0.x, p1.y)].iter().map(|p| self.add_point(*p)).collect();
        // The edges at p0's y, p1's y, p0's x and p1's x, stored in live's order (chamfer-dir-fillet-mc-1129: bottom,
        // top, left, right); listed bottom, right, top, left.
        let made: Vec<EntityId> = [(0, 1), (3, 2), (0, 3), (1, 2)].iter().map(|&(a, b)| self.add_line_between(pts[a], pts[b]).unwrap()).collect();
        let (bottom, top, left, right) = (made[0], made[1], made[2], made[3]);
        let mut out = ShapeIds { points: pts, curves: vec![bottom, right, top, left], ..Default::default() };
        self.c(&mut out, ConstraintKind::Perpendicular { a: top, b: left });
        self.c(&mut out, ConstraintKind::Parallel { a: bottom, b: top });
        self.c(&mut out, ConstraintKind::Parallel { a: left, b: right });
        self.c(&mut out, ConstraintKind::Horizontal { a: top, b: None });
        out
    }

    /// Axis-aligned rectangle from its center and a corner. Live (behaviours
    /// "spec: skasm sketch tools"): the corner rectangle's lines and
    /// constraints plus a construction point at the centre, the Midpoint of
    /// both diagonals' corners (no diagonal lines).
    pub fn center_rectangle(&mut self, center: DVec2, corner: DVec2) -> ShapeIds {
        // Live: the clicked corner is the first ("bottom" / "left" there).
        let mut out = self.corner_rectangle(corner, center * 2.0 - corner);
        let cp = self.add_point(center);
        let _ = self.set_construction(cp, true);
        let p = out.points.clone();
        self.c(&mut out, ConstraintKind::MidpointOf { point: cp, a: p[2], b: p[0] });
        self.c(&mut out, ConstraintKind::MidpointOf { point: cp, a: p[3], b: p[1] });
        out.construction.push(cp);
        out.points.push(cp);
        out
    }

    /// Rectangle whose first edge runs from `p0` to `p1`; `p2` sets the width
    /// (projected onto the edge normal). Free rotation.
    pub fn three_point_rectangle(&mut self, p0: DVec2, p1: DVec2, p2: DVec2) -> Result<ShapeIds> {
        let d = p1 - p0;
        if d.length() < 1e-12 {
            return Err(SketchError::InvalidGeometry("degenerate rectangle edge".into()));
        }
        let n = d.normalize().perp();
        let h = (p2 - p0).dot(n);
        if h.abs() < 1e-12 {
            return Err(SketchError::InvalidGeometry("degenerate rectangle width".into()));
        }
        let corners = [p0, p1, p1 + n * h, p0 + n * h];
        let corners = if h > 0.0 { corners } else { [corners[0], corners[3], corners[2], corners[1]] };
        let pts: Vec<EntityId> = corners.iter().map(|p| self.add_point(*p)).collect();
        let l = self.closed_polyline(&pts);
        let mut out = ShapeIds { points: pts, curves: l.clone(), ..Default::default() };
        self.c(&mut out, ConstraintKind::Perpendicular { a: l[0], b: l[1] });
        self.c(&mut out, ConstraintKind::Parallel { a: l[0], b: l[2] });
        self.c(&mut out, ConstraintKind::Parallel { a: l[1], b: l[3] });
        Ok(out)
    }

    /// Rotated rectangle centered at `center`, with its first axis pointing at
    /// `axis_point`; `corner` gives the half extents in that frame.
    pub fn aligned_rectangle(&mut self, center: DVec2, axis_point: DVec2, corner: DVec2) -> Result<ShapeIds> {
        let u = (axis_point - center).normalize_or_zero();
        if u == DVec2::ZERO {
            return Err(SketchError::InvalidGeometry("degenerate rectangle axis".into()));
        }
        let v = u.perp();
        let rel = corner - center;
        let (a, b) = (rel.dot(u).abs(), rel.dot(v).abs());
        if a < 1e-12 || b < 1e-12 {
            return Err(SketchError::InvalidGeometry("degenerate rectangle".into()));
        }
        let corners = [center - u * a - v * b, center + u * a - v * b, center + u * a + v * b, center - u * a + v * b];
        let pts: Vec<EntityId> = corners.iter().map(|p| self.add_point(*p)).collect();
        let l = self.closed_polyline(&pts);
        let mut out = ShapeIds { points: pts.clone(), curves: l.clone(), ..Default::default() };
        self.c(&mut out, ConstraintKind::Perpendicular { a: l[0], b: l[1] });
        self.c(&mut out, ConstraintKind::Parallel { a: l[0], b: l[2] });
        self.c(&mut out, ConstraintKind::Parallel { a: l[1], b: l[3] });
        let diag = self.add_line_between(pts[0], pts[2]).unwrap();
        self.set_construction(diag, true).unwrap();
        let cp = self.add_point(center);
        self.c(&mut out, ConstraintKind::Midpoint { point: cp, curve: diag });
        out.construction.push(diag);
        out.points.push(cp);
        Ok(out)
    }

    /// Regular polygon with `n` sides, as live Onshape builds it (behaviours
    /// "skasm (2026-10-26) Sketch polygon commits"): a construction circle
    /// about the centre, one seed edge at the click and a circular pattern
    /// of it about the circle's centre (each copy's ends linked to the
    /// seed's; the first copy's start Coincident with the seed's end and the
    /// second's with the first's, the pattern holds the other joints). `on_vertex` (Circumscribed polygon):
    /// `click` is a vertex, the seed ends there and lies on the circle.
    /// Otherwise (Inscribed polygon) `click` is the middle of the seed, a
    /// construction point there is its Midpoint and the circle is Tangent to
    /// it. `points[0]` is the point at the click, the last the centre.
    pub fn polygon(&mut self, center: DVec2, click: DVec2, n: usize, on_vertex: bool) -> Result<ShapeIds> {
        if n < 3 {
            return Err(SketchError::InvalidGeometry("polygon needs at least 3 sides".into()));
        }
        let r = (click - center).length();
        if r < 1e-12 {
            return Err(SketchError::InvalidGeometry("degenerate polygon".into()));
        }
        let a0 = (click - center).to_angle();
        let half = PI / n as f64;
        // The seed runs counter-clockwise: ending at the clicked vertex, or through the click.
        let (s0, s1) = if on_vertex {
            (center + DVec2::from_angle(a0 - 2.0 * half) * r, click)
        } else {
            let big_r = r / half.cos();
            (center + DVec2::from_angle(a0 - half) * big_r, center + DVec2::from_angle(a0 + half) * big_r)
        };
        let cp = self.add_point(center);
        let circle = self.add_circle_at(cp, r)?;
        self.set_construction(circle, true)?;
        let (p0, p1) = (self.add_point(s0), self.add_point(s1));
        let seed = self.add_line_between(p0, p1)?;
        let mut out = ShapeIds { curves: vec![seed], construction: vec![circle], ..Default::default() };
        let mut corners = vec![p0, p1];
        for [line, q0, q1] in self.polygon_sides(seed, cp, n, 1, &mut out)? {
            out.curves.push(line);
            corners.extend([q0, q1]);
        }
        let at_click = if on_vertex {
            self.c(&mut out, ConstraintKind::Coincident { a: p1, b: circle });
            p1
        } else {
            let m = self.add_point(click);
            self.set_construction(m, true)?;
            out.construction.push(m);
            self.c(&mut out, ConstraintKind::Tangent { a: seed, b: circle });
            self.c(&mut out, ConstraintKind::Midpoint { point: m, curve: seed });
            m
        };
        out.points = std::iter::once(at_click).chain(corners.into_iter().filter(|p| *p != at_click)).chain(std::iter::once(cp)).collect();
        Ok(out)
    }

    /// A polygon's first side made the side of a regular `n`-gon before its other sides are made again: its ends on
    /// the circle they are on, either side of the line from centre `cp` through its middle, its middle point and its
    /// construction circle with them (live sk39-polygon-count-label-6: 44 -> 6 keeps the vertices' circle, r 9.94).
    pub fn regular_polygon_seed(&mut self, seed: EntityId, cp: EntityId, n: usize) -> Result<()> {
        let (p0, p1) = self.entity(seed).and_then(|e| e.endpoints()).ok_or(SketchError::UnknownEntity(seed))?;
        let at = |id: EntityId| self.point(id).ok_or(SketchError::UnknownEntity(id));
        let (c, a, b) = (at(cp)?, at(p0)?, at(p1)?);
        let (big, mid) = ((a - c).length().max((b - c).length()), (a + b) * 0.5);
        if n < 3 || big < 1e-12 || (mid - c).length() < 1e-12 {
            return Err(SketchError::InvalidGeometry("degenerate polygon".into()));
        }
        let (axis, half) = ((mid - c).to_angle(), PI / n as f64);
        let turn = if (a - c).perp_dot(b - c) >= 0.0 { half } else { -half };
        let (a, b) = (c + DVec2::from_angle(axis - turn) * big, c + DVec2::from_angle(axis + turn) * big);
        self.set_point(p0, a)?;
        self.set_point(p1, b)?;
        let touching: Vec<EntityId> = self.constraints().filter_map(|k| match k.kind {
            ConstraintKind::Tangent { a: x, b: y } if x == seed => Some(y),
            ConstraintKind::Tangent { a: x, b: y } if y == seed => Some(x),
            _ => None,
        }).collect();
        let middles: Vec<EntityId> = self.constraints().filter_map(|k| match k.kind {
            ConstraintKind::Midpoint { point, curve } if curve == seed => Some(point),
            _ => None,
        }).collect();
        for m in middles {
            self.set_point(m, (a + b) * 0.5)?;
        }
        let circles: Vec<EntityId> = self.entities().filter(|e| matches!(e.geometry, Geometry::Circle { center, .. } if center == cp)).map(|e| e.id).collect();
        for e in circles {
            let r = if touching.contains(&e) { big * half.cos() } else { big };
            if let Some(Geometry::Circle { radius, .. }) = self.entity_mut(e).map(|x| &mut x.geometry) {
                *radius = r;
            }
        }
        Ok(())
    }

    /// The polygon about centre `cp` (the polygon tool's circular pattern and construction circle), if it is held by
    /// nothing but its own relations, or (`pinned`) by those and its centre on an external point or Fixed.
    fn polygon_parts(&self, cp: EntityId) -> Option<PolygonParts> {
        let links: Vec<(EntityId, EntityId, f64)> = self.constraints().filter_map(|c| match c.kind {
            ConstraintKind::CircularPatternLink { seed, inst, center, angle } if center == cp => Some((seed, inst, angle)),
            _ => None,
        }).collect();
        let circles: Vec<EntityId> = self.entities().filter(|e| e.construction && matches!(e.geometry, Geometry::Circle { center, .. } if center == cp)).map(|e| e.id).collect();
        if links.is_empty() || circles.is_empty() {
            return None;
        }
        let mut points: HashSet<EntityId> = links.iter().flat_map(|&(s, i, _)| [s, i]).collect();
        let lines: Vec<EntityId> = self.entities().filter(|e| e.endpoints().is_some_and(|(a, b)| points.contains(&a) && points.contains(&b))).map(|e| e.id).collect();
        let seeds: HashSet<EntityId> = links.iter().map(|l| l.0).collect();
        let (v0, v1) = lines.iter().filter_map(|l| self.endpoints(*l)).find(|(a, b)| seeds.contains(a) && seeds.contains(b))?;
        let v2 = links.iter().filter(|l| l.0 == v1).min_by(|a, b| a.2.total_cmp(&b.2)).map(|l| l.1)?;
        let middles: Vec<EntityId> = self.constraints().filter_map(|c| match c.kind {
            ConstraintKind::Midpoint { point, curve } if lines.contains(&curve) => Some(point),
            _ => None,
        }).collect();
        points.extend(&middles);
        let own: HashSet<EntityId> = points.iter().chain(&lines).chain(&circles).copied().chain([cp]).collect();
        let anchor = |e: &EntityId| self.entity(*e).is_some_and(|x| x.external && x.kind() == EntityKind::Point);
        let mut pinned = false;
        for c in self.constraints() {
            let es = c.kind.entities();
            if !es.iter().any(|e| own.contains(e)) {
                continue;
            }
            match c.kind {
                ConstraintKind::Fix { entity } if entity == cp => pinned = true,
                ConstraintKind::Coincident { a, b } if (a == cp && anchor(&b)) || (b == cp && anchor(&a)) => pinned = true,
                ConstraintKind::CircularPatternLink { .. } | ConstraintKind::Coincident { .. } | ConstraintKind::Tangent { .. } | ConstraintKind::Midpoint { .. } | ConstraintKind::Horizontal { .. } | ConstraintKind::Vertical { .. }
                    if es.iter().all(|e| own.contains(e)) => {}
                _ => return None,
            }
        }
        Some(PolygonParts { cp, points, lines, circles, middles, v0, v2, pinned })
    }

    /// The polygon turned and scaled about its centre by the complex number `k`, the centre put at `to`; the geometry
    /// replaced, to put back.
    fn place_polygon(&mut self, p: &PolygonParts, to: DVec2, k: DVec2) -> Option<Replaced> {
        let c = self.point(p.cp)?;
        if !k.is_finite() || k.length() < 1e-9 {
            return None;
        }
        let mut before = Vec::new();
        for id in p.points.iter().chain(&p.circles).copied().chain([p.cp]) {
            let Some(e) = self.entity_mut_silent(id) else { continue };
            before.push((id, e.geometry.clone()));
            match &mut e.geometry {
                Geometry::Point { pos } => *pos = to + k.rotate(*pos - c),
                Geometry::Circle { radius, .. } => *radius *= k.length(),
                _ => {}
            }
        }
        Some(before)
    }

    /// A free polygon's centre `cp` dragged to `to`, as live places it (live2 pg164-centre-drag-1211, 9 takes and the
    /// 12-01 octagon): the centre at the pointer, the rotation kept, the circumradius the new centre's distance to the
    /// old third vertex (the end of the first patterned side), whatever the path. With nothing of its own level or plumb it
    /// turns too, that vertex staying (live2 hm1225-poly-drag s25). The geometry replaced, to put back.
    pub fn place_polygon_about(&mut self, cp: EntityId, to: DVec2) -> Option<Replaced> {
        let p = self.polygon_parts(cp).filter(|p| !p.pinned)?;
        let (c, v0, v2) = (self.point(cp)?, self.point(p.v0)?, self.point(p.v2)?);
        let own = |e: &EntityId| p.points.contains(e) || p.lines.contains(e) || *e == cp;
        let level = self.constraints().any(|k| matches!(k.kind, ConstraintKind::Horizontal { .. } | ConstraintKind::Vertical { .. }) && k.kind.entities().iter().any(own));
        let k = if level {
            DVec2::new((v2 - to).length() / (v0 - c).length(), 0.0)
        } else {
            let arm = v2 - c;
            DVec2::new(arm.dot(v2 - to), arm.perp_dot(v2 - to)) / arm.length_squared()
        };
        self.place_polygon(&p, to, k)
    }

    /// Two lines held by nothing but the distance between them, an end of one dragged to `to`: of the other three ends the
    /// one farthest from the dragged one stays, and the other two move straight onto their lines (live2 hm1223-distpar,
    /// hm1224-lineorder-a to -g, 48 drags). The geometry replaced.
    pub(crate) fn place_lines_apart(&mut self, handle: DragHandle, to: DVec2) -> Option<Replaced> {
        let DragHandle::Point(p) = handle else { return None };
        let mine = self.entities().find(|e| e.kind() == EntityKind::Line && e.point_refs().contains(&p))?.id;
        let (distance, a, b) = self.constraints().find_map(|c| match c.kind {
            ConstraintKind::Distance { a, b, .. } if c.driving && (a == mine || b == mine) => Some((c.id, a, b)),
            _ => None,
        })?;
        let (first, second) = (EntityId(a.0.min(b.0)), EntityId(a.0.max(b.0)));
        let ((s, e), (o, q)) = (self.endpoints(first)?, self.endpoints(second)?);
        if first == second || [first, second].iter().any(|l| self.kind(*l) != Some(EntityKind::Line)) {
            return None;
        }
        let ends = [s, e, o, q];
        let own = [first, second, s, e, o, q];
        let tied = self.constraints().any(|k| k.id != distance && k.kind.entities().iter().any(|x| own.contains(x)))
            || self.entities().any(|x| if own.contains(&x.id) { x.external } else { x.point_refs().iter().any(|r| ends.contains(r)) });
        if tied {
            return None;
        }
        let at = [self.point(s)?, self.point(e)?, self.point(o)?, self.point(q)?];
        let dir = (at[1] - at[0]).try_normalize()?;
        // (The second line lies this far to the left of the first.)
        let apart = dir.perp_dot(at[2] - at[0]);
        let side = |k: usize| if k < 2 { 0.0 } else { apart };
        let d = ends.iter().position(|x| *x == p)?;
        let h = (0..4).filter(|k| *k != d).max_by(|i, j| at[*i].distance(at[d]).total_cmp(&at[*j].distance(at[d])))?;
        // Along the lines from the held end to the dragged one, `rise` to the left of it.
        let (run, rise) = (to - at[h], side(d) - side(h));
        let along = (run.length_squared() - rise * rise).max(0.0).sqrt();
        if along <= 1e-9 {
            return None;
        }
        let along = along.copysign(dir.dot(run));
        let u = run.rotate(DVec2::new(along, -rise)).try_normalize()?;
        let moved: Vec<(EntityId, DVec2)> = (0..4).filter(|k| *k != h).map(|k| {
            let base = at[h] + u.perp() * (side(k) - side(h));
            (ends[k], if k == d { to } else { base + u * (at[k] - base).dot(u) })
        }).collect();
        let before = moved.iter().filter_map(|(id, _)| Some((*id, self.entity(*id)?.geometry.clone()))).collect();
        for (id, q) in moved {
            self.set_point(id, q).ok()?;
        }
        Some(before)
    }

    /// A point dragged to `to` that one Horizontal or Vertical ties to an end of a line held by nothing else: that end
    /// slides along its own line, whose far end stays (live2 hm1225-levelpull, four slopes, both ties, a line's end or a
    /// lone point pulled; live sk546-drag-horizontal-points s45). The geometry replaced.
    pub(crate) fn place_tied_end(&mut self, handle: DragHandle, to: DVec2) -> Option<Replaced> {
        let DragHandle::Point(p) = handle else { return None };
        let ties: Vec<_> = self.constraints().filter(|c| c.kind.entities().contains(&p)).collect();
        let [tie] = ties[..] else { return None };
        let (tie, q, level) = match tie.kind {
            ConstraintKind::Horizontal { a, b: Some(b) } => (tie.id, if a == p { b } else { a }, true),
            ConstraintKind::Vertical { a, b: Some(b) } => (tie.id, if a == p { b } else { a }, false),
            _ => return None,
        };
        let users = |id: EntityId| self.users_of_point(id);
        let [line] = users(q)[..] else { return None };
        if self.entity(line)?.external || self.kind(line) != Some(EntityKind::Line) || users(p).contains(&line) {
            return None;
        }
        let (start, end) = self.endpoints(line)?;
        let far = if start == q { end } else { start };
        if users(far).len() != 1 || self.constraints().any(|c| c.id != tie && c.kind.entities().iter().any(|e| [line, q, far].contains(e))) {
            return None;
        }
        let (at, from) = (self.point(q)?, self.point(far)?);
        let run = at - from;
        let (rise, wanted) = if level { (run.y, to.y - from.y) } else { (run.x, to.x - from.x) };
        // (Along the tie's own direction it can't slide there; on the far end's level nothing would be left of it.)
        if rise.abs() <= 1e-3 * run.length() || wanted.abs() < 1e-9 {
            return None;
        }
        let before = vec![(q, self.entity(q)?.geometry.clone())];
        self.set_point(q, from + run * (wanted / rise)).ok()?;
        Some(before)
    }

    fn free_polygon(&self, handle: DragHandle) -> Option<PolygonParts> {
        let centres: BTreeSet<EntityId> = self.constraints().filter_map(|c| match c.kind {
            ConstraintKind::CircularPatternLink { center, .. } => Some(center),
            _ => None,
        }).collect();
        centres.into_iter().filter_map(|cp| self.polygon_parts(cp)).find(|p| match handle {
            DragHandle::Point(id) => p.points.contains(&id),
            DragHandle::Entity { id, .. } => p.lines.contains(&id),
        }).filter(|p| !p.pinned)
    }

    /// Whether `p` is the side's middle a polygon held by nothing else was drawn to: dragged, it moves nothing.
    pub fn free_polygon_middle(&self, p: EntityId) -> bool {
        self.free_polygon(DragHandle::Point(p)).is_some_and(|g| g.middles.contains(&p))
    }

    /// A polygon held by nothing else, dragged to `to` (live2 hm1225-poly-drag, -drag2, two takes each). Inscribed (drawn
    /// to a side's middle): a corner takes its size and turn along about the centre, the middle drawn to moves nothing.
    /// Circumscribed (drawn to a corner): it moves whole, a corner to the pointer, a side straight out or in. The handle
    /// and where the drag then holds it, and the geometry replaced.
    pub fn place_free_polygon(&mut self, handle: DragHandle, to: DVec2) -> Option<((DragHandle, DVec2), Replaced)> {
        let p = self.free_polygon(handle)?;
        let c = self.point(p.cp)?;
        let still = DVec2::X;
        match handle {
            DragHandle::Point(id) if p.middles.contains(&id) => {
                let m = self.point(id)?;
                Some(((handle, m), self.place_polygon(&p, c, still)?))
            }
            DragHandle::Point(id) => {
                let v = self.point(id)?;
                let before = if p.middles.is_empty() {
                    self.place_polygon(&p, c + (to - v), still)?
                } else {
                    let arm = v - c;
                    self.place_polygon(&p, c, DVec2::new(arm.dot(to - c), arm.perp_dot(to - c)) / arm.length_squared())?
                };
                Some(((handle, to), before))
            }
            DragHandle::Entity { id, grab } if p.middles.is_empty() => {
                let (a, b) = self.endpoints(id).and_then(|(a, b)| Some((self.point(a)?, self.point(b)?)))?;
                let out = (b - a).try_normalize()?.perp();
                let step = out * (to - grab).dot(out);
                Some(((DragHandle::Entity { id, grab: grab + step }, grab + step), self.place_polygon(&p, c + step, still)?))
            }
            DragHandle::Entity { .. } => None,
        }
    }

    /// A polygon pinned at its centre, dragged by a side (or the seed's middle point) to `to`: it grows about the
    /// centre, the side moving out by as much as the pointer did from the press (live pg164-ipoly-drag-side pressed
    /// 41.0294, released 50.1165: 40.2033 -> 49.2904; -drag-corner 10.1885 -> 15.1451). The handle and where the
    /// drag then holds it, and the geometry replaced.
    pub fn place_polygon_by_side(&mut self, handle: DragHandle, to: DVec2) -> Option<((DragHandle, DVec2), Replaced)> {
        let id = match handle {
            DragHandle::Point(id) | DragHandle::Entity { id, .. } => id,
        };
        let centres: BTreeSet<EntityId> = self.constraints().filter_map(|c| match c.kind {
            ConstraintKind::CircularPatternLink { center, .. } => Some(center),
            _ => None,
        }).collect();
        let p = centres.into_iter().filter_map(|cp| self.polygon_parts(cp)).find(|p| match handle {
            DragHandle::Point(_) => p.middles.contains(&id),
            DragHandle::Entity { .. } => p.lines.contains(&id),
        }).filter(|p| p.pinned)?;
        let c = self.point(p.cp)?;
        let foot = match handle {
            DragHandle::Point(m) => self.point(m)?,
            DragHandle::Entity { .. } => {
                let (a, b) = self.endpoints(id).and_then(|(a, b)| Some((self.point(a)?, self.point(b)?)))?;
                let d = (b - a).try_normalize()?;
                a + d * (c - a).dot(d)
            }
        };
        let n = (foot - c).try_normalize()?;
        let pressed = match handle {
            DragHandle::Point(_) => foot,
            DragHandle::Entity { grab, .. } => grab,
        };
        let k = 1.0 + (to - pressed).dot(n) / (foot - c).length();
        let held = match handle {
            DragHandle::Point(m) => (DragHandle::Point(m), c + (foot - c) * k),
            DragHandle::Entity { grab, .. } => (DragHandle::Entity { id, grab: c + (grab - c) * k }, c + (grab - c) * k),
        };
        Some((held, self.place_polygon(&p, c, DVec2::new(k, 0.0))?))
    }

    /// A polygon's sides after its `seed` from the `first` one on, `n` in all: the seed turned about centre point `cp` in equal steps, each
    /// linked to it as a circular pattern, the first two joints explicit and the pattern holding the rest (live: snap1,
    /// snap2). Each side's line and its ends.
    pub fn polygon_sides(&mut self, seed: EntityId, cp: EntityId, n: usize, first: usize, out: &mut ShapeIds) -> Result<Vec<[EntityId; 3]>> {
        let (p0, p1) = self.entity(seed).and_then(|e| e.endpoints()).ok_or(SketchError::UnknownEntity(seed))?;
        let at = |id: EntityId| self.point(id).ok_or(SketchError::UnknownEntity(id));
        let (center, s0, s1) = (at(cp)?, at(p0)?, at(p1)?);
        let mut sides: Vec<[EntityId; 3]> = Vec::new();
        for k in first..n {
            let angle = 2.0 * (PI / n as f64) * k as f64;
            let turn = |p: DVec2| center + DVec2::from_angle(angle).rotate(p - center);
            let (q0, q1) = (self.add_point(turn(s0)), self.add_point(turn(s1)));
            let line = self.add_line_between(q0, q1)?;
            self.c(out, ConstraintKind::CircularPatternLink { seed: p0, inst: q0, center: cp, angle });
            self.c(out, ConstraintKind::CircularPatternLink { seed: p1, inst: q1, center: cp, angle });
            match sides.last() {
                None if k == 1 => self.c(out, ConstraintKind::Coincident { a: q0, b: p1 }),
                Some(prev) if k == 2 => self.c(out, ConstraintKind::Coincident { a: q0, b: prev[2] }),
                _ => {}
            }
            sides.push([line, q0, q1]);
        }
        Ok(sides)
    }

    /// Straight slot between centers `p0` and `p1` with total `width`.
    pub fn straight_slot(&mut self, p0: DVec2, p1: DVec2, width: f64) -> Result<ShapeIds> {
        let d = p1 - p0;
        if d.length() < 1e-12 || width <= 0.0 {
            return Err(SketchError::InvalidGeometry("degenerate slot".into()));
        }
        let n = d.normalize().perp() * (width * 0.5);
        let c0 = self.add_point(p0);
        let c1 = self.add_point(p1);
        let b0 = self.add_point(p0 - n);
        let b1 = self.add_point(p1 - n);
        let a1 = self.add_point(p1 + n);
        let a0 = self.add_point(p0 + n);
        let bottom = self.add_line_between(b0, b1)?;
        let arc1 = self.add_arc_between(c1, b1, a1)?;
        let top = self.add_line_between(a1, a0)?;
        let arc0 = self.add_arc_between(c0, a0, b0)?;
        // Live stores a slot's caps clockwise (sketch-slot-typed-width: the start cap from its right side to its left).
        self.set_clockwise(arc0, true);
        self.set_clockwise(arc1, true);
        let axis = self.add_line_between(c0, c1)?;
        self.set_construction(axis, true)?;
        let mut out = ShapeIds {
            points: vec![c0, c1, b0, b1, a1, a0],
            curves: vec![bottom, arc1, top, arc0],
            construction: vec![axis],
            constraints: Vec::new(),
        };
        self.c(&mut out, ConstraintKind::Tangent { a: bottom, b: arc1 });
        self.c(&mut out, ConstraintKind::Tangent { a: top, b: arc1 });
        self.c(&mut out, ConstraintKind::Tangent { a: top, b: arc0 });
        self.c(&mut out, ConstraintKind::Tangent { a: bottom, b: arc0 });
        self.c(&mut out, ConstraintKind::Equal { a: arc0, b: arc1 });
        Ok(out)
    }

    /// Arc from `start` through `mid` to `end`.
    pub fn three_point_arc(&mut self, start: DVec2, mid: DVec2, end: DVec2) -> Result<EntityId> {
        let (c, _) = circle_through(start, mid, end).ok_or_else(|| SketchError::InvalidGeometry("collinear points".into()))?;
        // CCW from start to end passes through mid?
        let a0 = (start - c).to_angle();
        let sweep_end = crate::geom::ccw_sweep(a0, (end - c).to_angle());
        let sweep_mid = crate::geom::ccw_sweep(a0, (mid - c).to_angle());
        if sweep_mid < sweep_end {
            Ok(self.add_arc(c, start, end))
        } else {
            Ok(self.add_arc(c, end, start))
        }
    }

    /// Arc around `center` starting at `start`, ending in the direction of
    /// `end` (projected onto the radius), counter-clockwise if `ccw`.
    pub fn center_point_arc(&mut self, center: DVec2, start: DVec2, end: DVec2, ccw: bool) -> EntityId {
        if ccw { self.add_arc(center, start, end) } else {
            let r = (start - center).length();
            let e = center + (end - center).normalize_or(DVec2::X) * r;
            let arc = self.add_arc(center, e, start);
            self.set_clockwise(arc, true);
            arc
        }
    }

    /// Circle through three points.
    pub fn three_point_circle(&mut self, p1: DVec2, p2: DVec2, p3: DVec2) -> Result<EntityId> {
        let (c, r) = circle_through(p1, p2, p3).ok_or_else(|| SketchError::InvalidGeometry("collinear points".into()))?;
        Ok(self.add_circle(c, r))
    }

    /// Live's 3 point circle tool (behaviours "spec: skasm sketch tools"):
    /// the circle plus a construction point at each click, Coincident with
    /// it. `points` are the three, in click order.
    pub fn three_point_circle_points(&mut self, p1: DVec2, p2: DVec2, p3: DVec2) -> Result<ShapeIds> {
        let circle = self.three_point_circle(p1, p2, p3)?;
        let mut out = ShapeIds { curves: vec![circle], ..Default::default() };
        for p in [p1, p2, p3] {
            let q = self.add_point(p);
            self.set_construction(q, true)?;
            self.c(&mut out, ConstraintKind::Coincident { a: q, b: circle });
            out.construction.push(q);
            out.points.push(q);
        }
        Ok(out)
    }

    /// Arc tangent to the curve ending at point `from`, from that point to
    /// `end`. Adds the tangent constraint and shares the start point.
    pub fn tangent_arc(&mut self, from: EntityId, end: DVec2) -> Result<ShapeIds> {
        let p = self.point(from).ok_or(SketchError::UnknownEntity(from))?;
        let owner = self
            .entities()
            .find(|e| e.endpoints().is_some_and(|(s, en)| s == from || en == from))
            .map(|e| e.id)
            .ok_or_else(|| SketchError::InvalidGeometry("point is not a curve endpoint".into()))?;
        let curve = self.curve(owner).unwrap();
        let (s, _) = self.endpoints(owner).unwrap();
        let (a, b) = curve.domain();
        // outgoing direction continuing past the endpoint
        let t = if s == from { -curve.tangent(a) } else { curve.tangent(b) };
        let t = t.normalize_or_zero();
        let n = t.perp();
        let w = end - p;
        let nd = n.dot(w);
        if t == DVec2::ZERO || nd.abs() < 1e-12 * w.length().max(1e-300) {
            return Err(SketchError::InvalidGeometry("tangent arc would be straight".into()));
        }
        let sdist = w.length_squared() / (2.0 * nd);
        let c = p + n * sdist;
        let cp = self.add_point(c);
        let ep = self.add_point(end);
        let arc = if sdist > 0.0 { self.add_arc_between(cp, from, ep)? } else { self.add_arc_between(cp, ep, from)? };
        // Swept clockwise, it is stored so, from its start (live sketch-tangent-arc-from-line-start s10).
        self.set_clockwise(arc, sdist < 0.0);
        let mut out = ShapeIds { points: vec![cp, ep], curves: vec![arc], ..Default::default() };
        self.c(&mut out, ConstraintKind::Tangent { a: owner, b: arc });
        Ok(out)
    }

    /// Slot of total `width` around a line or arc centerline (Onshape's Slot
    /// tool): two side curves joined by semicircular end caps centered on
    /// the centerline's end points. The centerline stays a normal (solid)
    /// curve, as in live Onshape; the end caps are equal so one dimension
    /// sets the width.
    pub fn slot_around(&mut self, id: EntityId, width: f64) -> Result<ShapeIds> {
        if width <= 0.0 {
            return Err(SketchError::InvalidGeometry("slot width must be positive".into()));
        }
        let h = width * 0.5;
        let e = self.entity(id).ok_or(SketchError::UnknownEntity(id))?.clone();
        let mut out = ShapeIds::default();
        match e.geometry {
            crate::entities::Geometry::Line { start, end } => {
                // Live (REST, qa5 sketch tools): end caps on their own centre
                // points, each joint a COINCIDENT, 4 TANGENT, 3 OFFSET from the
                // centerline (both sides and the start cap, by the end cap's
                // radius); the width dimension goes on the end cap.
                let (p0, p1) = (self.point(start).unwrap(), self.point(end).unwrap());
                let d = p1 - p0;
                if d.length() < 1e-12 {
                    return Err(SketchError::InvalidGeometry("degenerate slot centerline".into()));
                }
                let n = d.normalize().perp() * h;
                let c0 = self.add_point(p0);
                let c1 = self.add_point(p1);
                let (sa, sb) = (self.add_point(p0 + n), self.add_point(p0 - n));
                let (eb, ea) = (self.add_point(p1 - n), self.add_point(p1 + n));
                let (la, lb) = (self.add_point(p0 + n), self.add_point(p1 + n));
                let (ra, rb) = (self.add_point(p0 - n), self.add_point(p1 - n));
                // Caps run CCW: the start cap from the left side round the back (stored clockwise, as live).
                let start_cap = self.add_arc_between(c0, sa, sb)?;
                let end_cap = self.add_arc_between(c1, eb, ea)?;
                self.set_clockwise(start_cap, true);
                self.set_clockwise(end_cap, true);
                let left = self.add_line_between(la, lb)?;
                let right = self.add_line_between(ra, rb)?;
                out.points = vec![c0, c1, sa, sb, eb, ea, la, lb, ra, rb];
                out.curves = vec![right, end_cap, left, start_cap];
                for (a, b) in [(c0, start), (c1, end), (sa, la), (sb, ra), (eb, rb), (ea, lb)] {
                    self.c(&mut out, ConstraintKind::Coincident { a, b });
                }
                for (l, c) in [(left, start_cap), (right, start_cap), (left, end_cap), (right, end_cap)] {
                    self.c(&mut out, ConstraintKind::Tangent { a: c, b: l });
                }
                for (curve, master_ref, master, side) in [(left, end, id, 1.0), (right, end, id, -1.0), (start_cap, end, start, 1.0)] {
                    self.c(&mut out, ConstraintKind::Offset { reference: end_cap, curve, master_ref, master, side, by_param: false });
                }
            }
            crate::entities::Geometry::Arc { center, start, end } => {
                // Live slot-on-arc: as on a line: the caps on their own centre points, each joint a COINCIDENT, 4
                // TANGENT, 3 OFFSET from the arc (both sides and the start cap, by the end cap's radius).
                let (c, s, en) = (self.point(center).unwrap(), self.point(start).unwrap(), self.point(end).unwrap());
                let r = (s - c).length();
                if r - h <= 1e-12 {
                    return Err(SketchError::InvalidGeometry("slot is wider than the arc".into()));
                }
                let (us, ue) = ((s - c).normalize(), (en - c).normalize());
                let (c0, c1, oc, ic) = (self.add_point(s), self.add_point(en), self.add_point(c), self.add_point(c));
                let (os, is) = (self.add_point(c + us * (r + h)), self.add_point(c + us * (r - h)));
                let (oe, ie) = (self.add_point(c + ue * (r + h)), self.add_point(c + ue * (r - h)));
                let (cos, cis) = (self.add_point(c + us * (r + h)), self.add_point(c + us * (r - h)));
                let (coe, cie) = (self.add_point(c + ue * (r + h)), self.add_point(c + ue * (r - h)));
                let outer = self.add_arc_between(oc, os, oe)?;
                let inner = self.add_arc_between(ic, is, ie)?;
                // The sides run as the arc does: clockwise ones off a clockwise arc (live sl468-arc-center-2 s38).
                self.set_clockwise(outer, e.clockwise);
                self.set_clockwise(inner, e.clockwise);
                // Caps run CCW round their centres, bulging away from the arc.
                let cap_s = self.add_arc_between(c0, cis, cos)?;
                let cap_e = self.add_arc_between(c1, coe, cie)?;
                self.set_clockwise(cap_s, true);
                self.set_clockwise(cap_e, true);
                out.points = vec![c0, c1, oc, ic, os, is, oe, ie, cos, cis, coe, cie];
                // The width goes on the cap where the arc was drawn to (live2 hm1228-sk-slotone, -slotone2).
                let ((end_cap, run_end), (start_cap, run_start)) = if e.clockwise { ((cap_s, start), (cap_e, end)) } else { ((cap_e, end), (cap_s, start)) };
                out.curves = vec![outer, end_cap, inner, start_cap];
                for (a, b) in [(c0, start), (c1, end), (cos, os), (cis, is), (coe, oe), (cie, ie)] {
                    self.c(&mut out, ConstraintKind::Coincident { a, b });
                }
                for (a, b) in [(outer, cap_s), (inner, cap_s), (outer, cap_e), (inner, cap_e)] {
                    self.c(&mut out, ConstraintKind::Tangent { a, b });
                }
                for (curve, master, side) in [(outer, id, 1.0), (inner, id, -1.0), (start_cap, run_start, 1.0)] {
                    self.c(&mut out, ConstraintKind::Offset { reference: end_cap, curve, master_ref: run_end, master, side, by_param: false });
                }
            }
            crate::entities::Geometry::FitSpline { .. } | crate::entities::Geometry::BSpline { .. } => {
                // Live slot-on-spline: as on a line, the sides the spline's offsets, the caps on its ends.
                let (start, end) = self.endpoints(id).ok_or(SketchError::InvalidGeometry("slots follow open curves".into()))?;
                let curve = self.curve(id).ok_or(SketchError::UnknownEntity(id))?;
                let (a, b) = curve.domain();
                let (p0, p1) = (self.point(start).unwrap(), self.point(end).unwrap());
                let normal = |t: f64| curve.tangent(t).try_normalize().map(|d| d.perp() * h).ok_or(SketchError::InvalidGeometry("degenerate slot centerline".into()));
                let (n0, n1) = (normal(a)?, normal(b)?);
                let mut side = |sk: &mut Self, d: f64| -> Result<EntityId> {
                    let r = sk.offset(&[id], d)?;
                    // The slot holds its sides by its own OFFSETs, not the Offset tool's OFFSET and DISTANCE.
                    for c in &r.constraints_added {
                        sk.remove_constraint(*c)?;
                    }
                    out.points.extend(r.created.iter().copied().filter(|e| sk.kind(*e) == Some(EntityKind::Point)));
                    r.created.into_iter().find(|e| sk.kind(*e).is_some_and(|k| k != EntityKind::Point)).ok_or(SketchError::InvalidGeometry("slot is wider than the spline allows".into()))
                };
                let left = side(self, h)?;
                let right = side(self, -h)?;
                // Each side's end at the spline's start first.
                let ends = |sk: &Self, c: EntityId, at: DVec2| -> Option<(EntityId, EntityId)> {
                    let (x, y) = sk.endpoints(c)?;
                    Some(if (sk.point(x)? - at).length() <= (sk.point(y)? - at).length() { (x, y) } else { (y, x) })
                };
                let (la, lb) = ends(self, left, p0 + n0).ok_or(SketchError::UnknownEntity(left))?;
                let (ra, rb) = ends(self, right, p0 - n0).ok_or(SketchError::UnknownEntity(right))?;
                let (c0, c1) = (self.add_point(p0), self.add_point(p1));
                let (sa, sb) = (self.add_point(p0 + n0), self.add_point(p0 - n0));
                let (eb, ea) = (self.add_point(p1 - n1), self.add_point(p1 + n1));
                let start_cap = self.add_arc_between(c0, sa, sb)?;
                let end_cap = self.add_arc_between(c1, eb, ea)?;
                self.set_clockwise(start_cap, true);
                self.set_clockwise(end_cap, true);
                out.points.extend([c0, c1, sa, sb, eb, ea]);
                out.curves = vec![right, end_cap, left, start_cap];
                for (a, b) in [(c0, start), (c1, end), (sa, la), (sb, ra), (eb, rb), (ea, lb)] {
                    self.c(&mut out, ConstraintKind::Coincident { a, b });
                }
                for (l, c) in [(left, start_cap), (right, start_cap), (left, end_cap), (right, end_cap)] {
                    self.c(&mut out, ConstraintKind::Tangent { a: c, b: l });
                }
                for (curve, master, side) in [(left, id, 1.0), (right, id, -1.0), (start_cap, start, 1.0)] {
                    self.c(&mut out, ConstraintKind::Offset { reference: end_cap, curve, master_ref: end, master, side, by_param: true });
                }
            }
            _ => return Err(SketchError::InvalidGeometry("slots follow lines, arcs and splines".into())),
        }
        Ok(out)
    }

    /// Adds a defining point to a spline at `at` (Spline control point tool):
    /// a fit point for fit splines (their end derivatives kept), a control point on the control polygon
    /// for Bezier curves (raising their degree, at most 15).
    pub fn insert_spline_point(&mut self, id: EntityId, at: DVec2) -> Result<EntityId> {
        let e = self.entity(id).ok_or(SketchError::UnknownEntity(id))?.clone();
        match e.geometry {
            crate::entities::Geometry::FitSpline { mut points, handles } => {
                let curve = self.curve(id).ok_or(SketchError::UnknownEntity(id))?;
                let (t, q, _) = curve.closest(at);
                // fit points are interpolated in order: insert before the first one past t
                let params: Vec<f64> = points.iter().map(|p| curve.closest(self.point(*p).unwrap()).0).collect();
                let k = params.iter().position(|pt| *pt > t).unwrap_or(points.len() - 1).max(1);
                let np = self.add_point(q);
                points.insert(k, np);
                // The end derivatives stay; the handles move for them (live sp466-point-add: the tips move in).
                let ends = self.fit_spline_end_derivatives(id);
                self.replace_geometry(id, crate::entities::Geometry::FitSpline { points, handles });
                if let Some((a, b)) = ends {
                    self.set_fit_spline_end_derivatives(id, a, b)?;
                }
                Ok(np)
            }
            crate::entities::Geometry::BSpline { mut control, weights: None, .. } => {
                if control.len() >= 16 {
                    return Err(SketchError::InvalidGeometry("The maximum bezier degree (15) has been reached.".into()));
                }
                let pts: Vec<DVec2> = control.iter().map(|p| self.point(*p).unwrap()).collect();
                let mut best = (f64::INFINITY, 1, at);
                for k in 0..pts.len() - 1 {
                    let (a, b) = (pts[k], pts[k + 1]);
                    let d = b - a;
                    let t = if d.length_squared() < 1e-30 { 0.0 } else { ((at - a).dot(d) / d.length_squared()).clamp(0.0, 1.0) };
                    let q = a + d * t;
                    if (q - at).length() < best.0 {
                        best = ((q - at).length(), k + 1, q);
                    }
                }
                let np = self.add_point(best.2);
                control.insert(best.1, np);
                let degree = control.len() - 1;
                let knots = crate::nurbs::clamped_uniform_knots(control.len(), degree);
                self.replace_geometry(id, crate::entities::Geometry::BSpline { control, degree, knots, weights: None });
                Ok(np)
            }
            _ => Err(SketchError::InvalidGeometry("click a spline or a bezier curve".into())),
        }
    }

    /// Degree of a Bezier curve (a single-segment B-spline), if it is one.
    pub fn bezier_degree(&self, id: EntityId) -> Option<usize> {
        match &self.entity(id)?.geometry {
            crate::entities::Geometry::BSpline { control, degree, weights: None, .. } if *degree + 1 == control.len() => Some(*degree),
            _ => None,
        }
    }

    /// Changes a Bezier curve's degree (1..=15). Raising the degree keeps
    /// the shape exactly (degree elevation); lowering it approximates the
    /// curve by least squares with the end points kept.
    pub fn set_bezier_degree(&mut self, id: EntityId, degree: usize) -> Result<()> {
        let Some(cur) = self.bezier_degree(id) else { return Err(SketchError::InvalidGeometry("not a bezier curve".into())) };
        if !(1..=15).contains(&degree) {
            return Err(SketchError::InvalidGeometry("The maximum bezier degree (15) has been reached.".into()));
        }
        if degree == cur {
            return Ok(());
        }
        let crate::entities::Geometry::BSpline { control, .. } = self.entity(id).unwrap().geometry.clone() else { unreachable!() };
        let pts: Vec<DVec2> = control.iter().map(|p| self.point(*p).unwrap()).collect();
        let bez = |c: &[DVec2], t: f64| -> DVec2 {
            let mut v = c.to_vec();
            while v.len() > 1 {
                for i in 0..v.len() - 1 {
                    v[i] = v[i].lerp(v[i + 1], t);
                }
                v.pop();
            }
            v[0]
        };
        let new_pts: Vec<DVec2> = if degree > cur {
            let mut c = pts.clone();
            while c.len() < degree + 1 {
                let n = c.len() - 1;
                let mut e = Vec::with_capacity(c.len() + 1);
                e.push(c[0]);
                for i in 1..=n {
                    let a = i as f64 / (n + 1) as f64;
                    e.push(c[i - 1] * a + c[i] * (1.0 - a));
                }
                e.push(c[n]);
                c = e;
            }
            c
        } else {
            // Least squares with fixed ends on Bernstein polynomials.
            let m = 64;
            let samples: Vec<(f64, DVec2)> = (0..=m).map(|k| {
                let t = k as f64 / m as f64;
                (t, bez(&pts, t))
            }).collect();
            let d = degree;
            let binom = |n: usize, k: usize| -> f64 { (0..k).fold(1.0, |acc, i| acc * (n - i) as f64 / (i + 1) as f64) };
            let b = |i: usize, t: f64| binom(d, i) * t.powi(i as i32) * (1.0 - t).powi((d - i) as i32);
            let (p0, pn) = (pts[0], pts[pts.len() - 1]);
            let inner = d.saturating_sub(1);
            let mut c = vec![p0];
            if inner > 0 {
                let mut a = nalgebra::DMatrix::<f64>::zeros(samples.len(), inner);
                let mut rx = nalgebra::DVector::<f64>::zeros(samples.len());
                let mut ry = nalgebra::DVector::<f64>::zeros(samples.len());
                for (r, (t, q)) in samples.iter().enumerate() {
                    for j in 0..inner {
                        a[(r, j)] = b(j + 1, *t);
                    }
                    let rest = *q - p0 * b(0, *t) - pn * b(d, *t);
                    rx[r] = rest.x;
                    ry[r] = rest.y;
                }
                let at = a.transpose();
                let ata = &at * &a;
                let lu = ata.lu();
                let x = lu.solve(&(&at * rx)).ok_or_else(|| SketchError::OperationFailed("degree reduction failed".into()))?;
                let y = lu.solve(&(&at * ry)).ok_or_else(|| SketchError::OperationFailed("degree reduction failed".into()))?;
                c.extend((0..inner).map(|j| DVec2::new(x[j], y[j])));
            }
            c.push(pn);
            c
        };
        // Keep the end points (and their constraints); rebuild the interior.
        let (first, last) = (control[0], control[control.len() - 1]);
        let mut ids = vec![first];
        for p in &new_pts[1..new_pts.len() - 1] {
            ids.push(self.add_point(*p));
        }
        ids.push(last);
        let old_inner: Vec<EntityId> = control[1..control.len() - 1].to_vec();
        let knots = crate::nurbs::clamped_uniform_knots(ids.len(), degree);
        self.replace_geometry(id, crate::entities::Geometry::BSpline { control: ids, degree, knots, weights: None });
        let orphans: Vec<EntityId> = old_inner.into_iter().filter(|p| self.users_of_point(*p).is_empty()).collect();
        self.remove_entities(&orphans);
        Ok(())
    }

    /// Circle by center and radius (convenience alias used by the UI).
    pub fn center_circle(&mut self, center: DVec2, radius: f64) -> EntityId {
        self.add_circle(center, radius)
    }

    /// Ellipse by its centre, its major axis' end and a point on it (live2 hm1224-rare-snap s127: a click a third of the way
    /// along the axis, 18.46 mm across, makes a 19.58 mm minor radius; rare-level s55: beyond the axis' end, refused).
    pub fn ellipse_3pt(&mut self, center: DVec2, major_end: DVec2, minor_point: DVec2) -> Result<EntityId> {
        let m = major_end - center;
        if m.length() < 1e-12 {
            return Err(SketchError::InvalidGeometry("degenerate ellipse".into()));
        }
        let b = ellipse_minor_through(m, minor_point - center).ok_or_else(|| SketchError::InvalidGeometry("no ellipse through the point".into()))?;
        Ok(self.add_ellipse(center, m, b))
    }

}

/// The other radius of the ellipse of half axis `major` through `p`, both from its centre: none past the axis' ends or on it.
pub fn ellipse_minor_through(major: DVec2, p: DVec2) -> Option<f64> {
    let (u, across) = (p.dot(major) / major.length_squared(), p.perp_dot(major).abs() / major.length());
    (across > 1e-12 && u.abs() < 1.0).then(|| across / (1.0 - u * u).sqrt())
}

/// The geometry an edit replaced, to put back.
pub type Replaced = Vec<(EntityId, Geometry)>;

/// A polygon tool's polygon: its points (the corners and the seed's middle), sides, construction circles, the seed's
/// start and the third corner; `pinned`: its centre held on an external point or Fixed.
struct PolygonParts {
    cp: EntityId,
    points: HashSet<EntityId>,
    lines: Vec<EntityId>,
    circles: Vec<EntityId>,
    middles: Vec<EntityId>,
    v0: EntityId,
    v2: EntityId,
    pinned: bool,
}
