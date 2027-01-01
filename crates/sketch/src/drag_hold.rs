//! A drag that keeps far geometry whole (live drag probes 9 g6: a bolt
//! circle's dragged hole swings the pattern centre about the next hole,
//! which stays, and the last hole follows radially; the dimension hold of
//! `Sketch::drag_weights` kept the centre instead).

use crate::constraints::ConstraintKind;
use crate::entities::{EntityKind, Geometry};
use crate::ids::EntityId;
use crate::sketch::Sketch;
use crate::solver::{run, solve_held, DragHandle, DragTarget, SolveOptions, SolveReport};
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::sync::Arc;

/// Dragged components larger than this keep the weighted solve alone.
const MAX_UNITS: usize = 60;
/// Holds tried per drag step.
const MAX_TRIES: usize = 4;
/// Two ends of a Parallel pair whose distances (m) from the pulled one differ by less are equally far from it.
const TIE: f64 = 1e-5;
/// Most units in a dragged component whose points give way one at a time.
const MAX_HOLD_UNITS: usize = 4;

/// Units (a curve with its points, a point of no curve) joined by the
/// relations that place them, per sketch revision.
#[derive(Debug, Default)]
pub(crate) struct DragGraph {
    units_of: HashMap<EntityId, Vec<EntityId>>,
    adj: HashMap<EntityId, Vec<EntityId>>,
    /// `adj` without Parallel and Perpendicular, which only turn.
    placed: HashMap<EntityId, Vec<EntityId>>,
    comp_size: HashMap<EntityId, usize>,
    /// Lines the rest only turns: ends of their own, tied by nothing but Parallel, Perpendicular, Horizontal or Vertical.
    loose_lines: Vec<(EntityId, [EntityId; 2])>,
}

/// See [`Sketch::rim_along_lines`]: the arc pulled, what stays about its centre, and its ends that slide along a line.
pub(crate) struct RimPull {
    arc: EntityId,
    held: Vec<(DragHandle, glam::DVec2)>,
    slides: Vec<(DragHandle, glam::DVec2)>,
    /// Where the circle crosses each one's line on the other side.
    across: Vec<glam::DVec2>,
}

impl RimPull {
    pub(crate) fn all(&self) -> Vec<(DragHandle, glam::DVec2)> {
        self.held.iter().chain(&self.slides).copied().collect()
    }
}

/// See [`Sketch::level_middles`]: the level pair, held along `axis`, and where the line's ends are along it.
pub(crate) struct LevelMiddle {
    held: [EntityId; 2],
    ends: Vec<f64>,
    axis: u8,
}

impl LevelMiddle {
    /// Whether a point at `q` is level with one of the line's ends along `axis`, so moves with it.
    pub(crate) fn gives_way(&self, q: glam::DVec2, axis: u8) -> bool {
        axis == self.axis && self.ends.iter().any(|e| (q[axis as usize] - e).abs() < 1e-9)
    }
}

impl Sketch {
    /// Built once per revision (`drag` builds it before taking its start
    /// copy, so the copies keep it).
    pub(crate) fn drag_graph(&mut self) -> Arc<DragGraph> {
        if let Some((rev, g)) = &self.cache.drag_graph
            && *rev == self.cache.revision
        {
            return g.clone();
        }
        let mut g = DragGraph::default();
        for e in self.entities().filter(|e| e.kind() != EntityKind::Point && !e.external) {
            g.units_of.entry(e.id).or_default().push(e.id);
            for p in e.point_refs() {
                let us = g.units_of.entry(p).or_default();
                if !us.contains(&e.id) {
                    us.push(e.id);
                }
            }
        }
        for e in self.entities().filter(|e| e.kind() == EntityKind::Point && !e.external) {
            g.units_of.entry(e.id).or_insert_with(|| vec![e.id]);
        }
        let link = |g: &mut DragGraph, a: EntityId, b: EntityId, places: bool| {
            if a == b {
                return;
            }
            for adj in [Some(&mut g.adj), places.then_some(&mut g.placed)].into_iter().flatten() {
                adj.entry(a).or_default().push(b);
                adj.entry(b).or_default().push(a);
            }
        };
        for us in g.units_of.values().filter(|us| us.len() > 1).cloned().collect::<Vec<_>>() {
            for w in us.windows(2) {
                link(&mut g, w[0], w[1], true);
            }
        }
        // Equal relates sizes, not places.
        for c in self.constraints().filter(|c| c.driving && !matches!(c.kind, ConstraintKind::Equal { .. })) {
            let us: Vec<EntityId> = c.kind.entities().iter().filter_map(|e| g.units_of.get(e)).flatten().copied().collect();
            let places = !matches!(c.kind, ConstraintKind::Parallel { .. } | ConstraintKind::Perpendicular { .. });
            for w in us.windows(2) {
                link(&mut g, w[0], w[1], places);
            }
        }
        let mut held = HashSet::new();
        let mut turned = HashSet::new();
        for c in self.constraints().filter(|c| c.driving) {
            match c.kind {
                ConstraintKind::Parallel { a, b } | ConstraintKind::Perpendicular { a, b } => turned.extend([a, b]),
                ConstraintKind::Horizontal { b: None, .. } | ConstraintKind::Vertical { b: None, .. } => {}
                _ => held.extend(c.kind.entities()),
            }
        }
        g.loose_lines = self
            .entities()
            .filter(|e| !e.external && turned.contains(&e.id) && !held.contains(&e.id))
            .filter_map(|e| match e.geometry {
                Geometry::Line { start, end } => Some((e.id, [start, end])),
                _ => None,
            })
            .filter(|(_, ends)| ends.iter().all(|p| !held.contains(p) && g.units_of.get(p).is_some_and(|us| us.len() == 1)))
            .collect();
        let units: Vec<EntityId> = g.units_of.values().flatten().copied().collect();
        for u in units {
            if g.comp_size.contains_key(&u) {
                continue;
            }
            let comp = g.reach(&[u]);
            let n = comp.len();
            for (v, _) in comp {
                g.comp_size.insert(v, n);
            }
        }
        let g = Arc::new(g);
        self.cache.drag_graph = Some((self.cache.revision, g.clone()));
        g
    }

    /// The shapes a line of its own is Perpendicular to, held where they lie while an end of it is dragged: it slides level
    /// with itself, they neither turn nor stretch, with or without a HORIZONTAL (live2 hm1225-unturned, hm1226-tieend).
    pub(crate) fn square_shapes(&mut self, handles: &[(DragHandle, glam::DVec2)]) -> Vec<(DragHandle, glam::DVec2)> {
        let Some((line, _)) = self.loose_line_dragged_by_an_end(handles) else { return Vec::new() };
        let parallel = self.parallel_partners(handles);
        let g = self.drag_graph();
        let square = self.constraints().filter(|c| c.driving).filter_map(|c| match c.kind {
            ConstraintKind::Perpendicular { a, b } if a == line => Some(b),
            ConstraintKind::Perpendicular { a, b } if b == line => Some(a),
            _ => None,
        });
        let square: Vec<_> = square.chain(parallel.into_iter().filter(|(_, gives)| gives.is_none()).map(|(l, _)| l)).collect();
        let shapes = walk(&g.placed, &square);
        if shapes.len() > MAX_UNITS {
            return Vec::new();
        }
        let points: HashSet<EntityId> = shapes.keys().filter_map(|u| self.entity(*u)).filter(|e| !e.external).flat_map(|e| e.point_refs().into_iter().chain((e.kind() == EntityKind::Point).then_some(e.id))).collect();
        let mut points: Vec<EntityId> = points.into_iter().collect();
        points.sort();
        points.into_iter().filter_map(|q| Some((DragHandle::Point(q), self.point(q)?))).collect()
    }

    /// The lines a line pulled by an end is Parallel to, each with its end that gives way: of the three ends not pulled the
    /// nearest to the pulled one, where they lie before the pull. None when that is the pulled line's own other end: the
    /// partner stays, the line slides level; equally far, the partner's gives; a fixed end is passed over (live2
    /// hm1226-tie-parfree, -paron, -pardist, -parpast, -equal, -both, -block: 90 of 90 pulls).
    pub(crate) fn parallel_partners(&mut self, handles: &[(DragHandle, glam::DVec2)]) -> Vec<(EntityId, Option<EntityId>)> {
        let Some((line, [other, end])) = self.loose_line_dragged_by_an_end(handles) else { return Vec::new() };
        let partners = self.constraints().filter(|c| c.driving).filter_map(|c| match c.kind {
            ConstraintKind::Parallel { a, b } if a == line => Some(b),
            ConstraintKind::Parallel { a, b } if b == line => Some(a),
            _ => None,
        });
        partners
            .filter_map(|l| {
                let (a, b) = self.endpoints(l).filter(|_| self.kind(l) == Some(EntityKind::Line))?;
                Some((l, self.end_that_gives(end, other, [a, b]).filter(|p| *p != other)))
            })
            .collect()
    }

    /// Of a Parallel pair's ends besides the `pulled` one, the one that gives way: the nearest to it that isn't fixed; of
    /// the line's own `other` and one of the `partner`'s equally far the partner's, of the partner's two the right one
    /// (live2 hm1226-tie-both, -equal: 8 of 8).
    fn end_that_gives(&self, pulled: EntityId, other: EntityId, partner: [EntityId; 2]) -> Option<EntityId> {
        let from = self.point(pulled)?;
        let fixed = |p: EntityId| self.constraints().any(|c| matches!(c.kind, ConstraintKind::Fix { entity } if entity == p));
        let far = |p: EntityId| self.point(p).map_or(f64::MAX, |q| q.distance(from));
        let x = |p: EntityId| self.point(p).map_or(0.0, |q| q.x);
        let near = |a: EntityId, b: EntityId| match far(b) - far(a) {
            d if d.abs() < TIE => if x(b) > x(a) { b } else { a },
            d if d < 0.0 => b,
            _ => a,
        };
        let partners = partner.into_iter().filter(|p| !fixed(*p)).reduce(near);
        match partners {
            Some(p) if fixed(other) || far(p) < far(other) + TIE => Some(p),
            _ => Some(other).filter(|p| !fixed(*p)),
        }
    }

    /// Beside a line pulled by an end, what a Parallel partner tied to more geometry leaves in place: all of it but the end
    /// that gives, and the pulled line's own other end (live2 hm1226-tie-paron: the end slides along the line it is on).
    pub(crate) fn tied_partners(&mut self, handles: &[(DragHandle, glam::DVec2)]) -> Vec<(DragHandle, glam::DVec2)> {
        let g = self.drag_graph();
        let giving: Vec<_> = self.parallel_partners(handles).into_iter().filter_map(|(l, gives)| Some((l, gives?))).collect();
        let tied = |l: &EntityId| !g.loose_lines.iter().any(|(line, _)| line == l);
        let lines: Vec<EntityId> = giving.iter().map(|(l, _)| *l).filter(tied).collect();
        let Some((_, [other, _])) = self.loose_line_dragged_by_an_end(handles).filter(|_| !lines.is_empty()) else { return Vec::new() };
        let shapes = walk(&g.placed, &lines);
        if shapes.len() > MAX_UNITS {
            return Vec::new();
        }
        let points: HashSet<EntityId> = shapes.keys().filter_map(|u| self.entity(*u)).filter(|e| !e.external).flat_map(|e| e.point_refs()).chain([other]).collect();
        let mut points: Vec<EntityId> = points.into_iter().filter(|p| !giving.iter().any(|(_, g)| g == p)).collect();
        points.sort();
        points.into_iter().filter_map(|q| Some((DragHandle::Point(q), self.point(q)?))).collect()
    }

    /// A dragged level or upright line's targets without the place along it of its one filleted end: the fillet goes where
    /// its corner puts it (live2 hm1224-ses-arcprofile s174: the bottom's plain end 6 mm to the right, the filleted one
    /// 5.4). None for any other drag.
    pub(crate) fn filleted_end_free(&self, handles: &[(DragHandle, glam::DVec2)], targets: &[DragTarget]) -> Option<Vec<DragTarget>> {
        let [(DragHandle::Entity { id, .. }, _)] = *handles else { return None };
        let (a, b) = self.endpoints(id)?;
        let along = self.constraints().find_map(|k| match k.kind {
            ConstraintKind::Horizontal { a, b: None } if a == id => Some(0),
            ConstraintKind::Vertical { a, b: None } if a == id => Some(1),
            _ => None,
        })?;
        let filleted = |p: EntityId| self.users_of_point(p).into_iter().any(|arc| {
            self.kind(arc) == Some(EntityKind::Arc)
                && self.constraints().any(|k| matches!(k.kind, ConstraintKind::Tangent { .. }) && [id, arc].iter().all(|e| k.kind.entities().contains(e)))
                && self.radius_dimensioned(arc)
        });
        let end = match (filleted(a), filleted(b)) {
            (true, false) => a,
            (false, true) => b,
            _ => return None,
        };
        Some(targets.iter().filter(|t| !matches!(t, DragTarget::Coord { point, comp, .. } if *point == end && *comp == along)).cloned().collect())
    }

    /// Where an arc pulled by its rim goes when an end of it lies on a level or upright line it isn't tangent to: its centre
    /// stays and that end slides along the line, which keeps its place (live2 hm1224-ses-arcprofile s169: the half circle
    /// closing a profile, r24.9 -> 32, its top end 21 mm along the top side). None where no end does, or the circle doesn't
    /// reach the line.
    pub(crate) fn rim_along_lines(&self, handles: &[(DragHandle, glam::DVec2)]) -> Option<RimPull> {
        let [(DragHandle::Entity { id, .. }, to)] = *handles else { return None };
        // (A mirrored copy's lines have no Horizontal of their own: its pull is its original's, reflected.)
        self.rim_pulled(id, to).or_else(|| self.constraints().find_map(|k| match k.kind {
            ConstraintKind::Symmetric { a, b, axis } if a == id || b == id => {
                let (from, along) = self.endpoints(axis)?;
                let there = crate::constraints::reflect(to, self.point(from)?, self.point(along)?);
                self.rim_pulled(if a == id { b } else { a }, there)
            }
            _ => None,
        }))
    }

    fn rim_pulled(&self, id: EntityId, to: glam::DVec2) -> Option<RimPull> {
        let Geometry::Arc { center, start, end } = self.entity(id)?.geometry else { return None };
        if self.radius_dimensioned(id) {
            return None;
        }
        let c = self.point(center)?;
        let r = (to - c).length();
        let on_line = |p: EntityId| {
            let tied = self.constraints().filter_map(|k| match k.kind {
                ConstraintKind::Coincident { a, b } if a == p => Some(b),
                ConstraintKind::Coincident { a, b } if b == p => Some(a),
                _ => None,
            });
            let level = |l: &EntityId| {
                self.kind(*l) == Some(EntityKind::Line) && self.constraints().any(|k| match k.kind {
                    ConstraintKind::Horizontal { a, b: None } | ConstraintKind::Vertical { a, b: None } => a == *l,
                    _ => false,
                })
            };
            let tangent = |l: &EntityId| self.constraints().any(|k| matches!(k.kind, ConstraintKind::Tangent { .. }) && [id, *l].iter().all(|e| k.kind.entities().contains(e)));
            self.users_of_point(p).into_iter().chain(tied).find(|l| level(l) && !tangent(l))
        };
        let (mut held, mut slides, mut across) = (vec![(DragHandle::Point(center), c)], Vec::new(), Vec::new());
        for p in [start, end] {
            let q = self.point(p)?;
            let Some(line) = on_line(p) else {
                held.push((DragHandle::Point(p), c + (q - c).normalize_or(glam::DVec2::X) * r));
                continue;
            };
            let (a, b) = self.endpoints(line)?;
            let (a, b) = (self.point(a)?, self.point(b)?);
            let along = (b - a).try_normalize()?;
            let foot = a + along * (c - a).dot(along);
            let half = (r * r - foot.distance_squared(c)).max(0.0).sqrt();
            if half < 1e-6 * r {
                return None;
            }
            let (one, two) = (foot + along * half, foot - along * half);
            let nearer = |x: glam::DVec2| x.distance(q);
            let middle = (a + b) * 0.5;
            // At the line's own height above the centre both are as near: the one on the line's side.
            let first = if (nearer(one) - nearer(two)).abs() < 1e-3 * r { one.distance(middle) < two.distance(middle) } else { nearer(one) < nearer(two) };
            let (to, other) = if first { (one, two) } else { (two, one) };
            slides.push((DragHandle::Point(p), to));
            across.push(other);
        }
        (!slides.is_empty()).then_some(RimPull { arc: id, held, slides, across })
    }

    /// The pull of [`Self::rim_along_lines`] once more, a free arc it moved at one end keeping its other end and its
    /// radius, or the least one that still reaches (live2 hm1224-ses-arcprofile s170 and s200). `slid`: the pull without.
    pub(crate) fn rim_keeping_free_arc(&self, pull: &RimPull, slid: &Sketch) -> Option<(Sketch, SolveReport)> {
        let near = |a: glam::DVec2, b: glam::DVec2| a.distance(b) < 1e-7;
        let mut free = self.entities().filter(|e| e.id != pull.arc && !e.external).filter_map(|e| {
            let Geometry::Arc { center, start, end } = e.geometry else { return None };
            let copied = self.constraints().any(|k| matches!(k.kind, ConstraintKind::Symmetric { .. }) && k.kind.entities().contains(&e.id));
            if copied || self.radius_dimensioned(e.id) || near(self.point(center)?, slid.point(center)?) {
                return None;
            }
            let went = |p: EntityId| Some(self.point(p)?.distance(slid.point(p)?));
            let (stays, goes) = if went(start)? < went(end)? { (start, end) } else { (end, start) };
            Some((e.id, center, stays, goes))
        });
        let (arc, center, stays, goes) = free.next().filter(|_| free.next().is_none())?;
        // (Cut back by a fillet, the arc still runs through the corner.)
        let was = self.point(goes)?;
        let corner = self.constraints().filter_map(|k| match k.kind {
            ConstraintKind::Coincident { a, b } if a == arc => Some(b),
            ConstraintKind::Coincident { a, b } if b == arc => Some(a),
            _ => None,
        }).filter(|p| self.kind(*p) == Some(EntityKind::Point) && self.point(*p).zip(self.point(stays)).is_some_and(|(p, s)| p.distance(was) < p.distance(s)));
        let through = slid.point(corner.min_by(|a, b| {
            let far = |p: &EntityId| self.point(*p).map_or(f64::INFINITY, |p| p.distance(was));
            far(a).total_cmp(&far(b))
        }).unwrap_or(goes))?;
        let (at, before) = (self.point(stays)?, self.point(center)?);
        let half = (through - at) * 0.5;
        let r = self.radius_of(arc)?.max(half.length());
        let side = (was - at).perp_dot(before - at).signum();
        let c = at + half + half.perp().normalize_or_zero() * side * (r * r - half.length_squared()).max(0.0).sqrt();
        let keep: Vec<_> = pull.held.iter().copied().chain([(DragHandle::Point(stays), at), (DragHandle::Point(center), c)]).collect();
        // (From where the drag began its end may land on the other side of the circle: from where it slid to, then.)
        [self, slid].into_iter().find_map(|start| {
            let mut kept = start.clone();
            let report = kept.drag_leaving_lines(&keep);
            let there = |p: EntityId, to: glam::DVec2| kept.point(p).is_some_and(|q| q.distance(to) < 1e-3 * r);
            let same_side = pull.slides.iter().zip(&pull.across).all(|((handle, to), other)| {
                matches!(handle, DragHandle::Point(p) if kept.point(*p).is_some_and(|q| q.distance(*to) < q.distance(*other)))
            });
            (report.is_solved() && report.drag_solved && there(stays, at) && there(center, c) && same_side).then_some((kept, report))
        })
    }

    /// The pull of a free arc by its rim when its corner with a level or upright line lies a set length from the line's
    /// other end, which a second free arc leaves tangent: the centre stays, the corner slides along the line and takes that
    /// arc along whole, whose far end goes straight onto its moved circle (live2 hm1224-ses-arcprofile s185, two takes).
    pub(crate) fn rim_carrying_arc(&self, handles: &[(DragHandle, glam::DVec2)]) -> Option<(Sketch, SolveReport)> {
        let [(DragHandle::Entity { id, .. }, to)] = *handles else { return None };
        let Geometry::Arc { center, .. } = self.entity(id)?.geometry else { return None };
        if self.radius_dimensioned(id) {
            return None;
        }
        let c = self.point(center)?;
        let r = to.distance(c);
        let has = |one: EntityId, two: EntityId, kind: fn(&ConstraintKind) -> bool| {
            self.constraints().any(|k| k.driving && kind(&k.kind) && [one, two].iter().all(|e| k.kind.entities().contains(e)))
        };
        let tangent = |k: &ConstraintKind| matches!(k, ConstraintKind::Tangent { .. });
        let sized = |k: &ConstraintKind| matches!(k, ConstraintKind::Distance { .. } | ConstraintKind::HorizontalDistance { .. } | ConstraintKind::VerticalDistance { .. });
        let mut carried = self.constraints().filter_map(|k| {
            let ConstraintKind::Coincident { a, b } = k.kind else { return None };
            let corner = if a == id { b } else { (b == id).then_some(a)? };
            let at = self.point(corner)?;
            let line = self.constraints().find_map(|k| match k.kind {
                ConstraintKind::Horizontal { a, b: None } | ConstraintKind::Vertical { a, b: None } if has(corner, a, |k| matches!(k, ConstraintKind::Coincident { .. })) => Some(a),
                _ => None,
            })?;
            let (p, q) = self.endpoints(line)?;
            let far = [p, q].into_iter().find(|e| has(corner, *e, sized))?;
            let arc = self.users_of_point(far).into_iter().find(|e| *e != id && *e != line && has(*e, line, tangent) && !self.radius_dimensioned(*e))?;
            let Geometry::Arc { center, start, end } = self.entity(arc)?.geometry else { return None };
            let along = (self.point(far)? - at).try_normalize()?;
            let foot = at + along * (c - at).dot(along);
            let half = (r * r - foot.distance_squared(c)).max(0.0).sqrt();
            let goes = foot + along * half * (at - foot).dot(along).signum();
            let middle = self.point(center)? + goes - at;
            let free = if start == far { end } else { start };
            let top = middle + (self.point(free)? - middle).try_normalize()? * self.radius_of(arc)?;
            (half > 1e-6 * r).then_some([(corner, goes), (center, middle), (free, top)])
        });
        let goes = carried.next().filter(|_| carried.next().is_none())?;
        let held: Vec<_> = goes.iter().chain([&(center, c)]).map(|(p, to)| (DragHandle::Point(*p), *to)).collect();
        let mut kept = self.clone();
        let report = kept.drag_leaving_lines(&held);
        let there = goes.iter().all(|(p, to)| kept.point(*p).is_some_and(|q| q.distance(*to) < 1e-3 * r));
        (report.is_solved() && report.drag_solved && there).then_some((kept, report))
    }

    /// Where the ends of a Parallel pair and of a line joined to it go when one is pulled and the end that gives way
    /// ([`Self::parallel_partners`]) is joined to that third line's end: along the third line, which keeps its direction and
    /// its far end (live2 hm1226-tie-block, both takes' cells of it). None where anything else ties the three.
    pub(crate) fn slide_on_joined_line(&self, handles: &[(DragHandle, glam::DVec2)]) -> Option<Vec<(DragHandle, glam::DVec2)>> {
        let [(DragHandle::Point(pulled), to)] = handles else { return None };
        let [line] = self.users_of_point(*pulled)[..] else { return None };
        let [only] = self.constraints_on(line)[..] else { return None };
        let partner = match self.constraint(only).filter(|c| c.driving)?.kind {
            ConstraintKind::Parallel { a, b } if a == line => b,
            ConstraintKind::Parallel { a, b } if b == line => a,
            _ => return None,
        };
        let is_line = |l: EntityId| self.kind(l) == Some(EntityKind::Line) && self.entity(l).is_some_and(|e| !e.external);
        if !is_line(line) || !is_line(partner) || self.constraints_on(partner).len() != 1 || !self.constraints_on(*pulled).is_empty() {
            return None;
        }
        let (start, end) = self.endpoints(line)?;
        let other = if start == *pulled { end } else { start };
        let (a, b) = self.endpoints(partner)?;
        let from = self.point(*pulled)?;
        let gives = self.end_that_gives(*pulled, other, [a, b])?;
        let (joint, far) = self.only_joined_line(gives, if gives == other { line } else { partner })?;
        let (at, away) = (self.point(gives)?, self.point(far)?);
        let (still, along) = match gives == other {
            true => (vec![a, b], self.point(b)? - self.point(a)?),
            false => (vec![other, if gives == a { b } else { a }], *to - self.point(other)?),
        };
        let pivot = if gives == other { *to } else { self.point(still[1])? };
        let rail = at - away;
        let cross = along.perp_dot(rail);
        if cross.abs() < 1e-6 * along.length() * rail.length() {
            return None;
        }
        let slid = away + rail * (along.perp_dot(pivot - away) / cross);
        // (Neither line turned over.)
        let was = at - if gives == other { from } else { pivot };
        if (slid - pivot).dot(was) <= 0.0 || (slid - away).dot(rail) <= 0.0 {
            return None;
        }
        let stay = still.into_iter().chain([far]).map(|p| Some((DragHandle::Point(p), self.point(p)?)));
        let mut held = stay.collect::<Option<Vec<_>>>()?;
        held.extend([(DragHandle::Point(*pulled), *to), (DragHandle::Point(gives), slid)]);
        if joint != gives {
            held.push((DragHandle::Point(joint), slid));
        }
        Some(held)
    }

    /// The one line whose end is joined to the end `p` of the line `own`, or is that point itself, and nothing else is, as
    /// (that end, its far end); the line itself Horizontal or Vertical at most.
    fn only_joined_line(&self, p: EntityId, own: EntityId) -> Option<(EntityId, EntityId)> {
        let joint = match self.constraints_on(p)[..] {
            [] => p,
            [c] => match self.constraint(c)?.kind {
                ConstraintKind::Coincident { a, b } if a == p => b,
                ConstraintKind::Coincident { a, b } if b == p => a,
                _ => return None,
            },
            _ => return None,
        };
        let users: Vec<EntityId> = self.users_of_point(joint).into_iter().filter(|l| *l != own).collect();
        let [line] = users[..] else { return None };
        if joint != p && (self.constraints_on(joint).len() != 1 || self.users_of_point(p).len() != 1) {
            return None;
        }
        let upright = |c| self.constraint(c).is_some_and(|c| matches!(c.kind, ConstraintKind::Horizontal { b: None, .. } | ConstraintKind::Vertical { b: None, .. }));
        if self.kind(line) != Some(EntityKind::Line) || !self.constraints_on(line).into_iter().all(upright) {
            return None;
        }
        let (a, b) = self.endpoints(line)?;
        Some((joint, if a == joint { b } else { a }))
    }

    /// The giving end of a tied Parallel partner, on nothing itself and the line not dimensioned: at the foot of the
    /// perpendicular from where it was `before` onto the line's new direction (live2 hm1226-tie-paron).
    pub(crate) fn drop_giving_ends(&mut self, before: &mut Sketch, handles: &[(DragHandle, glam::DVec2)]) {
        for (line, gives) in before.parallel_partners(handles) {
            let (Some(gives), Some((a, b))) = (gives, self.endpoints(line)) else { continue };
            let bound = !self.constraints_on(gives).is_empty()
                || self.constraints_on(line).len() > 1
                || self.entities().filter(|e| e.point_refs().contains(&gives)).count() > 1;
            let stays = if a == gives { b } else { a };
            let (Some(was), Some(from), Some(at), Some(now)) = (before.point(gives), before.point(stays), self.point(stays), self.point(gives)) else { continue };
            if bound || at.distance(from) > 1e-9 {
                continue;
            }
            let foot = at + (was - at).project_onto(now - at);
            if (foot - at).dot(now - at) > 1e-12 {
                let _ = self.set_point(gives, foot);
            }
        }
    }

    /// The other end of a line pulled by an end, level with itself: at the foot of the perpendicular from where it was
    /// `before` onto the line's new place (live sk546-drag-perpendicular-end); the solve left it 1.5 mm further along.
    pub(crate) fn slide_level(&mut self, before: &Sketch, handles: &[(DragHandle, glam::DVec2)]) {
        let Some((_, [other, end])) = self.loose_line_dragged_by_an_end(handles) else { return };
        let (Some(was), Some(now), Some(at)) = (before.point(other), self.point(other), self.point(end)) else { return };
        let foot = at + (was - at).project_onto(now - at);
        // (Pulled past that foot the line would turn over: the solve's place then.)
        if (foot - at).dot(now - at) > 1e-12 {
            let _ = self.set_point(other, foot);
        }
    }

    /// The loose line one dragged point is an end of, and its ends, the one that stays first.
    fn loose_line_dragged_by_an_end(&mut self, handles: &[(DragHandle, glam::DVec2)]) -> Option<(EntityId, [EntityId; 2])> {
        let [(DragHandle::Point(p), _)] = handles else { return None };
        let g = self.drag_graph();
        g.loose_lines.iter().find(|(_, ends)| ends.contains(p)).map(|(line, [a, b])| (*line, if a == p { [*b, *a] } else { [*a, *b] }))
    }

    /// The loose lines a drag of `handles` doesn't take hold of, with where they lie.
    pub(crate) fn lines_only_turned(&mut self, handles: &[(DragHandle, glam::DVec2)]) -> Vec<([EntityId; 2], [glam::DVec2; 2])> {
        let graph = self.drag_graph();
        let taken = |id: EntityId| handles.iter().any(|(h, _)| matches!(h, DragHandle::Point(q) | DragHandle::Entity { id: q, .. } if *q == id));
        let loose = graph.loose_lines.iter().filter(|(line, ends)| !taken(*line) && !ends.iter().any(|p| taken(*p)));
        loose.filter_map(|(_, ends)| Some((*ends, [self.point(ends[0])?, self.point(ends[1])?]))).collect()
    }

    /// A loose line that ends the drag turned as it was before hasn't moved at all (live sk31-busy-drag-free-rect s46:
    /// the line perpendicular to the level one dragged; the solve's way there stretched it by a sixth). The ends put back, each with its place.
    pub(crate) fn leave_unturned_lines(&mut self, handles: &[(DragHandle, glam::DVec2)], lines: Vec<([EntityId; 2], [glam::DVec2; 2])>, giving: &[EntityId]) -> Vec<(DragHandle, glam::DVec2)> {
        let mut back = Vec::new();
        let pulled = self.loose_line_dragged_by_an_end(handles).and_then(|(_, [stays, end])| Some(self.point(end)? - self.point(stays)?));
        for (ends, was) in lines {
            let (Some(a), Some(b)) = (self.point(ends[0]), self.point(ends[1])) else { continue };
            let (now, before) = (b - a, was[1] - was[0]);
            if now.dot(before) <= 0.0 {
                continue;
            }
            // Turned beside a line pulled by an end, one end gives (`giving`, else the one on the pulled end's side): it goes to
            // the foot of the perpendicular from its old place onto the new direction, the other stays (live2 hm1226-tieend).
            let turned = now.perp_dot(before).abs() > 1e-9 * now.length() * before.length();
            let to = match pulled {
                _ if !turned => was,
                Some(along) if giving.contains(&ends[1]) || (!giving.contains(&ends[0]) && now.dot(along) > 0.0) => [was[0], was[0] + before.project_onto(now)],
                Some(_) => [was[1] - before.project_onto(now), was[1]],
                None => continue,
            };
            let moved = a.distance(to[0]).max(b.distance(to[1])) > 1e-12;
            for (p, at) in ends.into_iter().zip(to) {
                let _ = self.set_point(p, at);
                if moved {
                    back.push((DragHandle::Point(p), at));
                }
            }
        }
        back
    }

    /// When the dimension hold can't bring the dragged geometry to the
    /// pointer: geometry two relations or more from it is held and the
    /// dragged geometry and its neighbours take the move from `start`; while
    /// that can't reach the pointer, the nearest held ring gives way one
    /// curve at a time, the latest drawn first. True with the sketch at the
    /// first hold that reaches it; else the sketch is left as it was.
    pub(crate) fn keep_far(&mut self, start: &Sketch, handles: &[(DragHandle, glam::DVec2)], opts: &SolveOptions, targets: &[DragTarget]) -> bool {
        let g = self.drag_graph();
        let Some(dragged) = g.dragged(handles) else { return false };
        let dist = g.reach(&dragged);
        let near: Vec<EntityId> = dist.iter().filter(|(_, d)| **d <= 1).map(|(u, _)| *u).collect();
        let mut far: Vec<(usize, EntityId)> = dist.iter().filter(|(_, d)| **d >= 2).map(|(u, d)| (*d, *u)).collect();
        if far.is_empty() {
            return false;
        }
        far.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)));
        let was = self.clone();
        for k in 0..MAX_TRIES.min(far.len()) {
            let light: Vec<EntityId> = near.iter().copied().chain(far[..k].iter().map(|(_, u)| *u)).collect();
            let still: Vec<EntityId> = far[k..].iter().filter_map(|(_, u)| start.entity(*u)).flat_map(|e| e.point_refs()).collect();
            let hold = SolveOptions { light, still, ..opts.clone() };
            *self = start.clone();
            if solve_held(self, &hold, targets) && self.targets_met(targets) {
                if k > 0 {
                    self.place_released(start, &far[..k], &hold.still);
                }
                return true;
            }
        }
        *self = was;
        false
    }

    /// For one point dragged in a small undimensioned component of lines and circles: its other points in the order
    /// they give way, the latest drawn first, those placed with the dragged geometry before those only sized by it
    /// (an Equal). None where the component is larger or holds other curves or a dimension.
    pub(crate) fn hold_order(&mut self, handles: &[(DragHandle, glam::DVec2)]) -> Option<Vec<EntityId>> {
        let [(DragHandle::Point(p), _)] = handles else { return None };
        let g = self.drag_graph();
        let mut comp: Vec<EntityId> = g.units_of.get(p)?.clone();
        let cons: Vec<Vec<EntityId>> = self.constraints().filter(|c| c.driving).map(|c| c.kind.entities().to_vec()).collect();
        let units = |e: &EntityId| g.units_of.get(e).cloned().unwrap_or_default();
        let mut grew = true;
        while grew {
            grew = false;
            for es in &cons {
                let us: Vec<EntityId> = es.iter().flat_map(units).collect();
                if us.iter().any(|u| comp.contains(u)) && us.iter().any(|u| !comp.contains(u)) {
                    let new: BTreeSet<EntityId> = us.into_iter().filter(|u| !comp.contains(u)).collect();
                    comp.extend(new);
                    grew = true;
                }
            }
            if comp.len() > MAX_HOLD_UNITS {
                return None;
            }
        }
        let simple = |u: &EntityId| self.entity(*u).is_some_and(|e| matches!(e.kind(), EntityKind::Line | EntityKind::Arc | EntityKind::Circle | EntityKind::Point));
        if comp.len() < 2 || !comp.iter().all(simple) {
            return None;
        }
        let touches = |es: &[EntityId]| es.iter().flat_map(units).any(|u| comp.contains(&u));
        if self.constraints().any(|c| c.kind.is_dimension() && touches(&c.kind.entities())) {
            return None;
        }
        let placed = g.reach(&units(p));
        let mut points: Vec<EntityId> = comp.iter().filter_map(|u| self.entity(*u)).flat_map(|e| e.point_refs().into_iter().chain((e.kind() == EntityKind::Point).then_some(e.id))).collect::<HashSet<_>>().into_iter().filter(|q| q != p).collect();
        // A point coincident with the dragged one goes with it.
        points.retain(|q| !self.constraints().any(|c| c.driving && matches!(c.kind, ConstraintKind::Coincident { a, b } if (a, b) == (*p, *q) || (a, b) == (*q, *p))));
        let sized_only = |q: &EntityId| !units(q).iter().any(|u| placed.contains_key(u));
        // Of two lines tied only by a Parallel the other one turns, whichever was drawn first (live sk546-drag-parallel-end,
        // ev1213-sketch-drag-free-end-onto-other-line-end, -onto-line-interior); a Perpendicular one's dragged line slides
        // (sk546-drag-perpendicular-end).
        let ties = || self.constraints().filter(|c| c.driving && { let us: HashSet<EntityId> = c.kind.entities().iter().flat_map(units).collect(); comp.iter().all(|u| us.contains(u)) });
        let own = units(p);
        let own_last = comp.len() == 2 && own.len() == 1 && ties().next().is_some() && ties().all(|c| matches!(c.kind, ConstraintKind::Parallel { .. }));
        let last = |q: &EntityId| own_last && units(q).iter().any(|u| own.contains(u));
        points.sort_by(|a, b| sized_only(a).cmp(&sized_only(b)).then(last(a).cmp(&last(b))).then(b.cmp(a)));
        Some(points)
    }

    /// The points of the mirrored geometry on the side of each Symmetric pair that has none of `dragged`.
    fn mirror_copies(&self, dragged: &[EntityId]) -> HashSet<EntityId> {
        let ends = |e: EntityId| self.entity(e).map(|x| x.point_refs()).unwrap_or_default().into_iter().chain([e]).collect::<Vec<_>>();
        let mut out = HashSet::new();
        for c in self.constraints().filter(|c| c.driving) {
            let ConstraintKind::Symmetric { a, b, .. } = c.kind else { continue };
            let (ea, eb) = (ends(a), ends(b));
            let side = if eb.iter().any(|e| dragged.contains(e)) { ea } else { eb };
            out.extend(side.into_iter().filter(|e| !dragged.contains(e)));
        }
        out
    }

    /// The points of Horizontal / Vertical
    /// lines away from the dragged geometry, held in their level (live drag
    /// probes 9 g4: an undimensioned slot's top dragged, its Horizontal
    /// bottom stays and its end slides out as the arcs grow).
    pub(crate) fn drag_levels(&mut self, handles: &[(DragHandle, glam::DVec2)]) -> Vec<(EntityId, u8)> {
        let g = self.drag_graph();
        let Some(dragged) = g.dragged(handles) else { return Vec::new() };
        let ids: Vec<EntityId> = handles.iter().map(|(h, _)| match *h {
            DragHandle::Point(id) | DragHandle::Entity { id, .. } => id,
        }).collect();
        let units = g.reach(&dragged);
        // Level lines: Horizontal / Vertical ones, and the lines Parallel or Perpendicular to them (live
        // drag16-sk-rect-corner: a corner rectangle's one HORIZONTAL is on the dragged corner, its opposite sides
        // level through PARALLEL / PERPENDICULAR).
        let mut level: HashMap<EntityId, u8> = HashMap::new();
        for c in self.constraints().filter(|c| c.driving) {
            match c.kind {
                ConstraintKind::Horizontal { a, b: None } => level.insert(a, 1),
                ConstraintKind::Vertical { a, b: None } => level.insert(a, 0),
                _ => continue,
            };
        }
        let pairs: Vec<(EntityId, EntityId, bool)> = self.constraints().filter(|c| c.driving).filter_map(|c| match c.kind {
            ConstraintKind::Parallel { a, b } => Some((a, b, false)),
            ConstraintKind::Perpendicular { a, b } => Some((a, b, true)),
            _ => None,
        }).collect();
        while !level.is_empty() {
            let before = level.len();
            for &(a, b, turn) in &pairs {
                for (from, to) in [(a, b), (b, a)] {
                    if let Some(&k) = level.get(&from) && !level.contains_key(&to) {
                        level.insert(to, if turn { 1 - k } else { k });
                    }
                }
            }
            if level.len() == before {
                break;
            }
        }
        let mut out = Vec::new();
        for (&a, &k) in &level {
            let Some(e) = self.entity(a).filter(|e| e.kind() == EntityKind::Line && units.contains_key(&e.id)) else { continue };
            if !ids.contains(&e.id) && !e.point_refs().iter().any(|p| ids.contains(p)) {
                out.extend(e.point_refs().into_iter().map(|p| (p, k)));
            }
        }
        // A mirror's axis stays where it is while its sides move (live sk36-mirror-rect-then-drag s57).
        for c in self.constraints().filter(|c| c.driving) {
            let ConstraintKind::Symmetric { a, b, axis } = c.kind else { continue };
            let ends = self.entity(axis).map(|e| e.point_refs()).unwrap_or_default();
            if (units.contains_key(&a) || units.contains_key(&b)) && !ids.contains(&axis) && !ends.iter().any(|p| ids.contains(p)) {
                out.extend(ends.into_iter().flat_map(|p| [(p, 0), (p, 1)]));
            }
        }
        let middles = self.level_middles(handles);
        out.sort();
        out.dedup();
        if out.is_empty() && middles.is_empty() {
            return out;
        }
        // The point farthest from the dragged one stays too (g4: the slot's
        // lower-left corner, so its left side keeps its x).
        let from = handles.first().and_then(|(h, _)| match *h {
            DragHandle::Point(id) => self.point(id),
            DragHandle::Entity { grab, .. } => Some(grab),
        });
        // (Not a mirror's copy, which follows its source: live sk36-mirror-rect-then-drag s57, the source rectangle's far
        // corner stays.)
        let copies = self.mirror_copies(&ids);
        let far = from.and_then(|f| {
            units.keys().filter_map(|u| self.entity(*u)).flat_map(|e| e.point_refs()).filter(|p| !ids.contains(p) && !copies.contains(p)).filter_map(|p| self.point(p).map(|q| (p, (q - f).length()))).max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
        });
        if let Some((p, _)) = far {
            out.extend([(p, 0), (p, 1)]);
        }
        for m in middles {
            out.retain(|&(p, k)| !self.point(p).is_some_and(|q| m.gives_way(q, k)));
            out.extend(m.held.map(|p| (p, m.axis)));
        }
        out
    }

    /// The middles of lines the drag moves that are level (or upright) with a point apart: both stay, and the line's
    /// other end gives way by as much as the dragged one goes (live2 hm1223-levcirc-b, -e, -f, -g: a circle or a Point,
    /// drawn before or after the rectangle, either corner dragged).
    pub(crate) fn level_middles(&mut self, handles: &[(DragHandle, glam::DVec2)]) -> Vec<LevelMiddle> {
        let ids: Vec<EntityId> = handles.iter().filter_map(|(h, _)| match *h {
            DragHandle::Point(p) => Some(p),
            DragHandle::Entity { .. } => None,
        }).collect();
        if ids.len() < handles.len() {
            return Vec::new();
        }
        let g = self.drag_graph();
        let Some(dragged) = g.dragged(handles) else { return Vec::new() };
        let units = g.reach(&dragged);
        let line_of = |m: EntityId| {
            self.constraints().filter(|c| c.driving).find_map(|c| match c.kind {
                ConstraintKind::Midpoint { point, curve } if point == m && units.contains_key(&curve) => self.entity(curve).filter(|e| e.kind() == EntityKind::Line).map(|e| e.point_refs()),
                _ => None,
            })
        };
        let mut out = Vec::new();
        for c in self.constraints().filter(|c| c.driving) {
            let (a, b, axis) = match c.kind {
                ConstraintKind::Horizontal { a, b: Some(b) } => (a, b, 1u8),
                ConstraintKind::Vertical { a, b: Some(b) } => (a, b, 0u8),
                _ => continue,
            };
            if ids.contains(&a) || ids.contains(&b) {
                continue;
            }
            let Some(ends) = line_of(a).or_else(|| line_of(b)) else { continue };
            let ends = ends.iter().filter_map(|&p| self.point(p)).map(|q| q[axis as usize]).collect();
            out.push(LevelMiddle { held: [a, b], ends, axis });
        }
        out
    }

    /// The geometry a hold released, placed last by least change from where
    /// it was, everything else held (g6: the last hole goes radially onto
    /// its circle about the moved centre). No drag targets: the solve then
    /// takes its components apart from the dragged one's.
    fn place_released(&mut self, start: &Sketch, released: &[(usize, EntityId)], held: &[EntityId]) {
        let solved = self.clone();
        let units: Vec<EntityId> = released.iter().map(|(_, u)| *u).collect();
        let others: HashSet<EntityId> = self
            .entities()
            .filter(|e| e.kind() != EntityKind::Point && !units.contains(&e.id))
            .flat_map(|e| e.point_refs())
            .chain(held.iter().copied())
            .collect();
        for &u in &units {
            let pts = self.entity(u).map(|e| e.point_refs()).unwrap_or_default();
            for id in std::iter::once(u).chain(pts.into_iter().filter(|p| !others.contains(p))) {
                if let (Some(e), Some(was)) = (self.entity_mut_silent(id), start.entity(id)) {
                    e.geometry = was.geometry.clone();
                }
            }
        }
        let alone = SolveOptions { light: units, still: others.into_iter().collect(), ..SolveOptions::default() };
        if !solve_held(self, &alone, &[]) {
            *self = solved;
        }
    }

    /// A plain drag that falls short of its pointer (the constraints don't reach it) settles from the start onto where
    /// it got by least change, when that moves the rest less (live sk28-split-point-drag s22: a split line's point
    /// dragged off its axis, the far end stays).
    pub(crate) fn settle_short_drag(&mut self, start: &Sketch, opts: &SolveOptions, targets: &[DragTarget], report: SolveReport) -> SolveReport {
        if !report.drag_solved || self.targets_met(targets) {
            return report;
        }
        let near: Option<Vec<DragTarget>> = targets.iter().map(|t| match *t {
            DragTarget::Coord { point, comp, .. } => self.point(point).map(|p| DragTarget::Coord { point, comp, value: if comp == 0 { p.x } else { p.y } }),
            DragTarget::Own { .. } => None,
        }).collect();
        let Some(near) = near else { return report };
        let mut settled = start.clone();
        let r = run(&mut settled, opts, &near);
        if !(r.drag_solved && settled.targets_met(&near)) {
            return report;
        }
        let moved = |x: &Sketch| x.entities().filter(|e| e.kind() == EntityKind::Point).filter_map(|e| Some((x.point(e.id)? - start.point(e.id)?).length())).sum::<f64>();
        if moved(&settled) + 1e-9 < moved(self) {
            *self = settled;
            return r;
        }
        report
    }

    pub(crate) fn targets_met(&self, targets: &[DragTarget]) -> bool {
        targets.iter().all(|t| match *t {
            DragTarget::Coord { point, comp, value } => {
                self.point(point).is_some_and(|p| (if comp == 0 { p.x } else { p.y } - value).abs() <= 1e-9)
            }
            DragTarget::Own { entity, value, .. } => match self.curve(entity) {
                Some(crate::geom::Curve2::Circle { radius, .. }) => (radius - value).abs() <= 1e-9,
                _ => true,
            },
        })
    }
}

impl DragGraph {
    /// The dragged units, when their components are small enough.
    pub(crate) fn dragged(&self, handles: &[(DragHandle, glam::DVec2)]) -> Option<Vec<EntityId>> {
        let mut dragged: Vec<EntityId> = Vec::new();
        for (h, _) in handles {
            let id = match *h {
                DragHandle::Point(id) | DragHandle::Entity { id, .. } => id,
            };
            dragged.extend(self.units_of.get(&id).into_iter().flatten().copied());
        }
        (!dragged.is_empty() && dragged.iter().all(|u| self.comp_size.get(u).is_some_and(|n| *n <= MAX_UNITS))).then_some(dragged)
    }

    /// Units reached from `from` with their distance in relations.
    fn reach(&self, from: &[EntityId]) -> HashMap<EntityId, usize> {
        walk(&self.adj, from)
    }
}

/// Units reached from `from` over `adj` with their distance.
fn walk(adj: &HashMap<EntityId, Vec<EntityId>>, from: &[EntityId]) -> HashMap<EntityId, usize> {
    let mut dist: HashMap<EntityId, usize> = from.iter().map(|u| (*u, 0)).collect();
    let mut queue: VecDeque<EntityId> = from.iter().copied().collect();
    while let Some(u) = queue.pop_front() {
        let d = dist[&u];
        for v in adj.get(&u).into_iter().flatten() {
            if !dist.contains_key(v) {
                dist.insert(*v, d + 1);
                queue.push_back(*v);
            }
        }
    }
    dist
}
