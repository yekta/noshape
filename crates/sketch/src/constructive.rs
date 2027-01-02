//! Live's least change for geometry its constraints don't hold yet (a
//! regeneration with new dimension values, a sketch posted unsolved).
//!
//! Live (fuzz probes 1–2, behaviours "skasm fuzz"): nothing is split between
//! entities. A dimensioned lone line keeps its endpoint with the smaller x
//! and moves the other; a line whose end is tied to an arc moves its free
//! start instead; what hangs on a moved point is carried rigidly (an L's
//! second line translates whole, a rectangle's right side moves and its left
//! stays); a relation changes the member with the larger value (Equal
//! shrinks the longer line, Parallel turns the line at the larger angle about
//! its start, Concentric moves the circle at larger coordinates).
//!
//! So, per connected component whose constraints don't hold: entities are
//! placed one at a time, the most constrained first (ties: the member a
//! relation keeps), each solved alone against the placed ones, after being
//! carried onto a placed point it shares, keeping its lower point. The
//! caller keeps the result only when every constraint then holds.

use crate::constraints::ConstraintKind;
use crate::geom::Curve2;
use crate::entities::{EntityKind, Geometry};
use crate::ids::EntityId;
use crate::sketch::Sketch;
use crate::solver::SolveOptions;
use glam::DVec2;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// Components larger than this keep the weighted minimum norm.
const MAX_UNITS: usize = 60;


/// Smaller x first, then smaller y. Two x within a solve's noise (1e-9 m) are one: an upright line's lower end comes first.
fn leftmost_first(p: DVec2, q: DVec2) -> std::cmp::Ordering {
    if (p.x - q.x).abs() <= 1e-9 { p.y.total_cmp(&q.y) } else { p.x.total_cmp(&q.x) }
}

/// A free arc's start and end carriers and the points joined to its ends (0 start, 1 end).
type FreeArcCarriers = (crate::geom::Curve2, crate::geom::Curve2, Vec<(usize, EntityId)>);

impl Sketch {
    /// Places the entities of every component whose constraints don't hold
    /// (see the module docs). Returns the entities of the components that
    /// can't be placed that way (an entity alone can't meet its constraints
    /// to the placed ones): those are left as they were, for the least
    /// change (live fuzz s464: a hexagon the pass can't close beside a
    /// rounded rectangle it places as live).
    pub(crate) fn place_constructively(&mut self, unheld: &HashSet<crate::ids::ConstraintId>) -> Vec<EntityId> {
        // Curves sharing a point entity (the tools' rectangles, polylines)
        // are placed as if joined by a Coincident: on a copy whose shared
        // points are split, the positions copied back (a rectangle drawn
        // with the tool keeps its lower-left corner as one posted does).
        // (Placed directly: no second split, so no recursion, whatever the
        // copy still shares; qa SKETCH-CONSTRUCTIVE-RECURSION.)
        if let Some(mut split) = self.split_shared_points() {
            let unheld = split.unheld_constraints(1e-9);
            let left = split.place_split(&unheld);
            for e in self.entities().map(|e| e.id).collect::<Vec<_>>() {
                if let Some(g) = split.entity(e).map(|x| x.geometry.clone())
                    && let Some(mine) = self.entity_mut_silent(e)
                    && !mine.external
                {
                    match (&mut mine.geometry, g) {
                        (Geometry::Point { pos }, Geometry::Point { pos: q }) => *pos = q,
                        (Geometry::Circle { radius, .. }, Geometry::Circle { radius: r, .. }) => *radius = r,
                        _ => {}
                    }
                }
            }
            self.touch();
            return left.into_iter().filter(|e| self.entity(*e).is_some()).collect();
        }
        self.place_split(unheld)
    }

    /// This sketch with every point entity shared by several curves given
    /// one copy per further curve, joined to it by a Coincident; None when
    /// no point is shared.
    fn split_shared_points(&self) -> Option<Sketch> {
        let mut users: BTreeMap<EntityId, Vec<EntityId>> = BTreeMap::new();
        for e in self.entities().filter(|e| e.kind() != EntityKind::Point) {
            for p in e.point_refs() {
                // Each curve once (a closed spline lists its first point
                // again: not shared, and its swap would move both).
                let us = users.entry(p).or_default();
                if !us.contains(&e.id) {
                    us.push(e.id);
                }
            }
        }
        // (A projected point stays itself: a drawn curve through it always gets a copy.)
        for (p, us) in &mut users {
            if self.entity(*p).is_some_and(|e| e.external) {
                us.retain(|u| self.entity(*u).is_some_and(|e| !e.external));
                us.insert(0, *p);
            }
        }
        let shared: Vec<(EntityId, Vec<EntityId>)> = users.into_iter().filter(|(_, us)| us.len() > 1).collect();
        if shared.is_empty() {
            return None;
        }
        let mut out = self.clone();
        for (p, us) in shared {
            let pos = self.point(p)?;
            for &curve in &us[1..] {
                let q = out.add_point(pos);
                let e = out.entity_mut_silent(curve)?;
                let swap = |x: &mut EntityId| {
                    if *x == p {
                        *x = q;
                    }
                };
                match &mut e.geometry {
                    Geometry::Line { start, end } => {
                        swap(start);
                        swap(end);
                    }
                    Geometry::Arc { center, start, end } | Geometry::EllipticalArc { center, start, end, .. } => {
                        swap(center);
                        swap(start);
                        swap(end);
                    }
                    Geometry::Circle { center, .. } | Geometry::Ellipse { center, .. } => swap(center),
                    Geometry::Conic { start, control, end, .. } => {
                        swap(start);
                        swap(control);
                        swap(end);
                    }
                    Geometry::BSpline { control, .. } => control.iter_mut().for_each(swap),
                    Geometry::FitSpline { points, handles } => {
                        points.iter_mut().for_each(swap);
                        if let Some((a, b)) = handles {
                            swap(a);
                            swap(b);
                        }
                    }
                    Geometry::Point { .. } => {}
                }
                out.add_constraint(ConstraintKind::Coincident { a: p, b: q }).ok()?;
            }
        }
        out.touch();
        Some(out)
    }

    /// A free four-sided outline with a Length on every side and a size on one diagonal, or a free line with a Length, as
    /// live places them (DECISIONS SKETCH-DIAGONAL-LEADS): the diagonal keeps its direction and its left end (upright: the
    /// lower one), and each other corner its side of it. A side held Horizontal leads instead, and the diagonal turns.
    fn led_by_a_line(&mut self, comp: &[EntityId], cons: &[(crate::ids::ConstraintId, Vec<EntityId>)]) -> bool {
        if !matches!(comp.len(), 1 | 4 | 5) || comp.iter().any(|u| self.kind(*u) != Some(EntityKind::Line)) {
            return false;
        }
        let mut ends: BTreeSet<EntityId> = BTreeSet::new();
        for (a, b) in comp.iter().filter_map(|u| self.endpoints(*u)) {
            ends.extend([a, b]);
        }
        let corner = |p: EntityId| {
            let mut same = BTreeSet::from([p]);
            let mut next = vec![p];
            while let Some(q) = next.pop() {
                next.extend(self.coincident_with(q).into_iter().filter(|r| same.insert(*r)));
            }
            same.first().copied().unwrap_or(p)
        };
        let mut sized: Vec<(EntityId, EntityId, f64)> = Vec::new();
        let mut level = None;
        for c in cons.iter().filter_map(|(c, _)| self.constraint(*c)) {
            match c.kind {
                ConstraintKind::Coincident { a, b } if ends.contains(&a) && ends.contains(&b) => {}
                ConstraintKind::Length { curve, value } => {
                    let Some((a, b)) = self.endpoints(curve) else { return false };
                    sized.push((corner(a), corner(b), value));
                }
                ConstraintKind::Distance { a, b, value, .. } if ends.contains(&a) && ends.contains(&b) => sized.push((corner(a), corner(b), value)),
                ConstraintKind::Horizontal { a, b: None } if level.is_none() => level = self.endpoints(a).map(|(p, q)| (corner(p), corner(q))),
                _ => return false,
            }
        }
        let corners: BTreeSet<EntityId> = ends.iter().map(|p| corner(*p)).collect();
        let size = |a: EntityId, b: EntityId| sized.iter().find(|(p, q, _)| (*p, *q) == (a, b) || (*p, *q) == (b, a)).map(|s| s.2);
        let pairs: BTreeSet<(EntityId, EntityId)> = sized.iter().map(|(a, b, _)| (*a.min(b), *a.max(b))).collect();
        let whole = if comp.len() == 1 { corners.len() == 2 && sized.len() == 1 } else { corners.len() == 4 && sized.len() == 5 };
        if !whole || pairs.len() != sized.len() || pairs.iter().any(|(a, b)| a == b) {
            return false;
        }
        // (Five of the six pairs of four corners: the diagonal's ends are on three of them each.)
        let meets = |v: EntityId| pairs.iter().filter(|(a, b)| *a == v || *b == v).count();
        let across: Vec<EntityId> = corners.iter().copied().filter(|v| meets(*v) == 3).collect();
        let lead = match (comp.len(), level, across.as_slice()) {
            (1, None, _) => pairs.first().copied(),
            (_, Some(side), &[d, e]) if (side != (d, e)) && side != (e, d) => Some(side),
            (_, None, &[d, e]) => Some((d, e)),
            _ => None,
        };
        let Some((a, b)) = lead else { return false };
        let was: HashMap<EntityId, DVec2> = corners.iter().filter_map(|v| Some((*v, self.point(*v)?))).collect();
        let (pa, pb) = (was[&a], was[&b]);
        let (stays, goes) = if (pa.x - pb.x).abs() <= 1e-9 { if pa.y < pb.y { (a, b) } else { (b, a) } } else if pa.x < pb.x { (a, b) } else { (b, a) };
        let (Some(dir), Some(long)) = ((was[&goes] - was[&stays]).try_normalize(), size(a, b)) else { return false };
        let dir = if level.is_some() { DVec2::new(dir.x.signum(), 0.0) } else { dir };
        let mut now = BTreeMap::from([(stays, was[&stays]), (goes, was[&stays] + dir * long)]);
        while now.len() < corners.len() {
            let next = corners.iter().filter(|v| !now.contains_key(v)).find_map(|v| {
                let tied: Vec<EntityId> = now.keys().copied().filter(|w| size(*v, *w).is_some()).collect();
                let &[p, q] = tied.as_slice() else { return None };
                let (rp, rq) = (size(*v, p)?, size(*v, q)?);
                let (d, u) = ((now[&q] - now[&p]).length(), (now[&q] - now[&p]).try_normalize()?);
                let x = (d * d + rp * rp - rq * rq) / (2.0 * d);
                let high = rp * rp - x * x;
                let side = (was[&q] - was[&p]).perp_dot(was[v] - was[&p]);
                (high > 0.0 && side != 0.0).then(|| (*v, now[&p] + u * x + u.perp() * (high.sqrt() * side.signum())))
            });
            let Some((v, at)) = next else { return false };
            now.insert(v, at);
        }
        let places: Vec<(EntityId, DVec2)> = ends.iter().map(|p| (*p, now[&corner(*p)])).collect();
        for (p, at) in places {
            let _ = self.set_point(p, at);
        }
        self.touch();
        true
    }

    /// A bent sheet held nowhere (a level line, an arc and a second straight line, an upright at the level line's other end,
    /// all offset once, the thickness a Distance between a line and its copy), its sizes changed, as live places it
    /// (DECISIONS SKETCH-BENT-SHEET-FOLLOWS). Written with the corner at zero, the level line to +x, the upright to +y.
    fn bent_sheet(&mut self, comp: &[EntityId], cons: &[(crate::ids::ConstraintId, Vec<EntityId>)]) -> bool {
        if comp.len() != 8 || comp.iter().filter(|u| self.kind(**u) == Some(EntityKind::Arc)).count() != 2 {
            return false;
        }
        let (mut up, mut level, mut thick, mut bend, mut turn) = (None, None, None, None, None);
        let (mut tangent, mut copies, mut lengths) = (Vec::new(), Vec::new(), HashMap::new());
        for c in cons.iter().filter_map(|(c, _)| self.constraint(*c)) {
            match c.kind {
                ConstraintKind::Coincident { .. } => {}
                ConstraintKind::Vertical { a, b: None } if up.is_none() => up = Some(a),
                ConstraintKind::Horizontal { a, b: None } if level.is_none() => level = Some(a),
                ConstraintKind::Tangent { a, b } => tangent.push((a, b)),
                ConstraintKind::OffsetPair { source, copy, master_source, master_copy, .. } => copies.extend([(master_source, master_copy), (source, copy)]),
                ConstraintKind::Distance { a, b, value, .. } if thick.is_none() => thick = Some((a, b, value)),
                ConstraintKind::Length { curve, value } if !lengths.contains_key(&curve) => {
                    lengths.insert(curve, value);
                }
                ConstraintKind::Radius { curve, value } if bend.is_none() => bend = Some((curve, value)),
                ConstraintKind::Angle { a, b, value } if turn.is_none() => turn = Some((a, b, value, c.hints.flip_a != c.hints.flip_b)),
                _ => return false,
            }
        }
        let (Some(up), Some(level), Some((ta, tb, th)), Some((arc, r)), Some((aa, ab, angle, flipped))) = (up, level, thick, bend, turn) else { return false };
        let slant = if aa == level { ab } else { aa };
        let copy = |u: EntityId| copies.iter().find(|(s, _)| *s == u).map(|(_, c)| *c);
        let (Some(o_up), Some(o_level), Some(o_arc), Some(o_slant)) = (copy(up), copy(level), copy(arc), copy(slant)) else { return false };
        let whole: BTreeSet<EntityId> = [up, level, arc, slant, o_up, o_level, o_arc, o_slant].into();
        let pair = |a: EntityId, b: EntityId, x: EntityId, y: EntityId| (a, b) == (x, y) || (a, b) == (y, x);
        let tied = |a: EntityId, b: EntityId| tangent.iter().any(|(x, y)| pair(*x, *y, a, b));
        let at_the_level = pair(ta, tb, level, o_level);
        if whole.len() != 8
            || comp.iter().any(|u| !whole.contains(u))
            || tangent.len() != 2
            || !tied(level, arc)
            || !tied(arc, slant)
            || !pair(aa, ab, level, slant)
            || !(at_the_level || pair(ta, tb, up, o_up))
            || lengths.keys().any(|u| ![up, o_up, level].contains(u))
        {
            return false;
        }
        // (Each line with its near end first, seen from the corner along the sheet.)
        let met = |a: EntityId, b: EntityId| {
            let ends = [self.endpoints(a)?, self.endpoints(b)?].map(|(s, e)| [s, e]);
            ends[0].iter().flat_map(|p| ends[1].iter().map(move |q| (*p, *q))).find(|(p, q)| p == q || self.coincident_with(*p).contains(q))
        };
        let far = |u: EntityId, near: EntityId| self.endpoints(u).map(|(s, e)| if s == near { e } else { s });
        let chain = |u: EntityId, l: EntityId, a: EntityId, s: EntityId| {
            let ((u1, l0), (l1, a0), (a1, s0)) = (met(u, l)?, met(l, a)?, met(a, s)?);
            let Geometry::Arc { center, .. } = self.entity(a)?.geometry else { return None };
            Some([far(u, u1)?, u1, l0, l1, a0, a1, s0, far(s, s0)?, center])
        };
        let (Some(own), Some(off)) = (chain(up, level, arc, slant), chain(o_up, o_level, o_arc, o_slant)) else { return false };
        let ends: BTreeSet<EntityId> = own.iter().chain(&off).copied().collect();
        let outside = cons.iter().filter_map(|(c, _)| self.constraint(*c)).any(|c| matches!(c.kind, ConstraintKind::Coincident { a, b } if !ends.contains(&a) || !ends.contains(&b)));
        if outside || ends.len() != 18 {
            return false;
        }
        let was: HashMap<EntityId, DVec2> = ends.iter().filter_map(|p| Some((*p, self.point(*p)?))).collect();
        let corner = was[&own[1]];
        let m = DVec2::new((was[&own[3]].x - corner.x).signum(), (was[&own[0]].y - corner.y).signum());
        let f = |p: EntityId| (was[&p] - corner) * m;
        let (slants, o_slants) = (f(own[7]) - f(own[6]), f(off[7]) - f(off[6]));
        let (old_angle, old_r) = (slants.y.atan2(slants.x), (f(own[3]) - f(own[8])).length());
        let along = |u: EntityId, [p, q]: [EntityId; 2]| self.endpoints(u) == Some((p, q));
        // (The size is the turn itself, or what it leaves of a half turn.)
        let same_way = along(level, [own[2], own[3]]) == along(slant, [own[6], own[7]]);
        let angle = if same_way == flipped { std::f64::consts::PI - angle } else { angle };
        let o = f(off[1]).x;
        let th = th * o.signum();
        let o_r = r - th;
        let turns = 1e-6..std::f64::consts::PI - 1e-6;
        // (One bend to the upright's side, drawn as its sizes were: nothing else has been measured.)
        if f(own[3]).x <= 1e-9 || f(own[0]).y <= 1e-9 || o.abs() <= 1e-9 || (f(off[1]).y - o).abs() > 1e-6 || f(own[8]).y <= 0.0 || r <= 0.0 || o_r <= 0.0 || !turns.contains(&angle) || !turns.contains(&old_angle) {
            return false;
        }
        let setback = |r: f64, a: f64| r * (a / 2.0).tan();
        let gone = setback(r, angle) - setback(old_r, old_angle);
        let slant_leads = !at_the_level && m.x < 0.0;
        if slant_leads && lengths.contains_key(&level) {
            return false;
        }
        let (far_x, o_moves) = (f(own[3]).x, at_the_level && m.x * o > 0.0);
        let (x, o_x) = if o_moves { (0.0, th) } else { (o - th, o) };
        let y = if at_the_level { o - th } else if slant_leads { -gone * angle.sin() } else { 0.0 };
        let bend_x = match lengths.get(&level) {
            Some(long) => x + long,
            None if slant_leads => far_x + setback(old_r, old_angle) - gone * angle.cos() - setback(r, angle),
            None => far_x,
        };
        let o_y = if at_the_level { o } else { y + th };
        let top = lengths.get(&up).map(|long| y + long).unwrap_or(f(own[0]).y + if o_moves { 0.0 } else { y });
        let o_top = lengths.get(&o_up).map(|long| o_y + long).unwrap_or(f(off[0]).y + if o_moves { y } else { 0.0 });
        let centre = DVec2::new(bend_x, y + r);
        let (out, to) = (DVec2::new(angle.sin(), -angle.cos()), DVec2::new(angle.cos(), angle.sin()));
        let (near, o_near) = (centre + out * r, centre + out * o_r);
        let (foot, o_foot) = (DVec2::new(bend_x, y), DVec2::new(bend_x, o_y));
        let places = [
            DVec2::new(x, top), DVec2::new(x, y), DVec2::new(x, y), foot, foot, near, near, near + to * slants.length(), centre,
            DVec2::new(o_x, o_top), DVec2::new(o_x, o_y), DVec2::new(o_x, o_y), o_foot, o_foot, o_near, o_near, o_near + to * o_slants.length(), centre,
        ];
        for (p, at) in own.into_iter().chain(off).zip(places) {
            let _ = self.set_point(p, corner + at * m);
        }
        self.touch();
        true
    }

    /// [`Sketch::place_constructively`] on a sketch whose curves share no
    /// point entity.
    fn place_split(&mut self, unheld: &HashSet<crate::ids::ConstraintId>) -> Vec<EntityId> {
        // Units: each curve with its points; points of no curve on their own.
        let mut unit_of: HashMap<EntityId, EntityId> = HashMap::new();
        let mut units: Vec<EntityId> = Vec::new();
        for e in self.entities().filter(|e| e.kind() != EntityKind::Point && !e.external) {
            units.push(e.id);
            unit_of.insert(e.id, e.id);
            for p in e.point_refs() {
                unit_of.entry(p).or_insert(e.id);
            }
        }
        for e in self.entities().filter(|e| e.kind() == EntityKind::Point && !e.external) {
            if let std::collections::hash_map::Entry::Vacant(v) = unit_of.entry(e.id) {
                v.insert(e.id);
                units.push(e.id);
            }
        }
        // A point's units: its own, and those of the points it coincides
        // with.
        let mut point_units: HashMap<EntityId, BTreeSet<EntityId>> = HashMap::new();
        for c in self.constraints().filter(|c| c.driving) {
            if let ConstraintKind::Coincident { a, b } = c.kind
                && self.kind(a) == Some(EntityKind::Point)
                && self.kind(b) == Some(EntityKind::Point)
            {
                for (p, q) in [(a, b), (b, a)] {
                    if let Some(u) = unit_of.get(&q) {
                        point_units.entry(p).or_default().insert(*u);
                    }
                }
            }
        }
        // Each driving constraint's units (external geometry is fixed). One
        // between points of a single unit (through shared points) is that
        // unit's own (live fuzz s17: a slot arc's chord dimensioned between
        // its start and the next line's start shrinks the arc about its
        // center).
        let cons: Vec<(crate::ids::ConstraintId, Vec<EntityId>)> = self
            .constraints()
            .filter(|c| c.driving)
            .map(|c| {
                let ents = c.kind.entities();
                if ents.len() >= 2 && !matches!(c.kind, ConstraintKind::Coincident { .. }) && ents.iter().all(|e| self.kind(*e) == Some(EntityKind::Point)) {
                    let sets: Vec<BTreeSet<EntityId>> = ents.iter().map(|e| {
                        let mut set = point_units.get(e).cloned().unwrap_or_default();
                        set.extend(unit_of.get(e).copied());
                        set
                    }).collect();
                    if let Some(u) = sets[0].iter().find(|u| sets[1..].iter().all(|s| s.contains(u))) {
                        return (c.id, vec![*u]);
                    }
                }
                let mut us: Vec<EntityId> = ents.iter().filter_map(|e| unit_of.get(e).copied()).collect();
                us.sort_unstable();
                us.dedup();
                (c.id, us)
            })
            .collect();
        // Components of units joined by constraints.
        let mut parent: HashMap<EntityId, EntityId> = units.iter().map(|u| (*u, *u)).collect();
        fn root(p: &mut HashMap<EntityId, EntityId>, mut x: EntityId) -> EntityId {
            while p[&x] != x {
                let up = p[&p[&x]];
                p.insert(x, up);
                x = up;
            }
            x
        }
        for (_, us) in &cons {
            for w in us.windows(2) {
                let (a, b) = (root(&mut parent, w[0]), root(&mut parent, w[1]));
                if a != b {
                    parent.insert(a, b);
                }
            }
        }
        let mut comps: HashMap<EntityId, Vec<EntityId>> = HashMap::new();
        for &u in &units {
            let r = root(&mut parent, u);
            comps.entry(r).or_default().push(u);
        }
        let mut comps: Vec<Vec<EntityId>> = comps.into_values().collect();
        comps.sort_by_key(|c| c[0]);
        let mut left = Vec::new();
        for comp in comps {
            // Each entity solved on its own: kept to everyday sizes.
            if comp.len() > MAX_UNITS {
                continue;
            }
            let set: BTreeSet<EntityId> = comp.iter().copied().collect();
            let comp_cons: Vec<(crate::ids::ConstraintId, Vec<EntityId>)> = cons.iter().filter(|(_, us)| us.iter().any(|u| set.contains(u))).cloned().collect();
            if !comp_cons.iter().any(|(c, _)| unheld.contains(c)) {
                continue;
            }
            let own: Vec<EntityId> = comp.iter().flat_map(|u| std::iter::once(*u).chain(self.entity(*u).map(|e| e.point_refs()).unwrap_or_default())).collect();
            let was: Vec<(EntityId, Geometry)> = own.iter().filter_map(|e| self.entity(*e).map(|x| (*e, x.geometry.clone()))).collect();
            let before: HashMap<EntityId, Geometry> = was.iter().cloned().collect();
            if self.bent_sheet(&comp, &comp_cons) || self.carry_the_corners(&comp, &comp_cons) {
                continue;
            }
            let mut settled = self.led_by_a_line(&comp, &comp_cons) || self.place_component(&comp, &comp_cons, &unit_of);
            if !settled {
                self.put_back(was.clone());
                settled = self.hold_the_base(&comp, &comp_cons);
                if !settled || self.resized_a_free_round(&comp, &before) {
                    let other = settled.then(|| self.clone());
                    self.put_back(was.clone());
                    if self.carry_the_rounds(&comp, &comp_cons) {
                        continue;
                    }
                    if let Some(other) = other {
                        *self = other;
                    }
                }
                // (live2 narrow: the line into the shoulder keeps its slant, and nothing above it moves.)
                if settled && self.turned_a_line(&comp, &self.as_it_was(&was), true) {
                    let other = self.clone();
                    self.put_back(was.clone());
                    let held = self.hold_the_lines(&comp, &comp_cons, false) && !self.turned_a_line(&comp, &self.as_it_was(&was), false);
                    if !held || self.spoils(&self.as_it_was(&was)) || self.resized_a_free_round(&comp, &before) {
                        *self = other;
                    }
                }
            }
            if !settled || self.resized_a_free_round(&comp, &before) {
                let other = settled.then(|| self.clone());
                self.put_back(was.clone());
                // (Where a free round has to change anyway, it's as placed.)
                if self.hold_the_lines(&comp, &comp_cons, true) && !self.spoils(&self.as_it_was(&was)) && other.as_ref().is_none_or(|o| !self.resized_a_free_round(&comp, &before) && !self.moved_a_line_left_by(o, &comp, &before)) {
                    continue;
                }
                if let Some(other) = other {
                    *self = other;
                } else {
                    // (A line may turn round on its own slope: live2 gearr1, narrow.)
                    let held = (self.hold_the_lines(&comp, &comp_cons, false)).then(|| self.clone());
                    if held.is_none() || self.folded_over(&self.as_it_was(&was)) {
                        self.put_back(was);
                        match held.filter(|k| !k.spoils(self)).or_else(|| self.least_change(&comp_cons).filter(|k| !k.spoils(self))) {
                            Some(k) => self.take_places(&k, &comp),
                            None => left.extend(own),
                        }
                        continue;
                    }
                }
            }
            if self.carry_splines(&comp, &comp_cons, &before) {
                continue;
            }
            if self.flung(&was, &comp_cons) {
                left.extend(own);
                continue;
            }
            self.refit_free_arcs(&comp, &|p| match before.get(&p) {
                Some(Geometry::Point { pos }) => Some(*pos),
                _ => None,
            });
        }
        left
    }

    /// Whether projected geometry isn't where `before` has it: nothing in a sketch moves it.
    pub(crate) fn moved_projected(&self, before: &Sketch) -> bool {
        self.entities().filter(|e| e.external).any(|e| before.entity(e.id).is_some_and(|b| b.geometry != e.geometry))
    }

    /// Whether a point or a radius here is off where nothing of `before` comes near: what meets its constraints only out there
    /// doesn't meet them (two lines tangent to an arc as good as straight).
    pub(crate) fn far_beyond(&self, before: &Sketch) -> bool {
        let (lo, hi) = before.entities().filter_map(|e| before.point(e.id)).fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(lo, hi), p| (lo.min(p), hi.max(p)));
        let reach = 1000.0 * (hi - lo).length();
        self.entities().filter(|e| !e.external).any(|e| match e.kind() {
            EntityKind::Point => self.point(e.id).is_some_and(|p| (p - 0.5 * (lo + hi)).length() > reach),
            EntityKind::Circle | EntityKind::Arc => self.size(e.id) > reach,
            _ => false,
        })
    }

    /// Whether a line of `before` is next to nothing here, an arc gone past a half turn, or a point off far beyond it.
    fn spoils(&self, before: &Sketch) -> bool {
        use std::f64::consts::PI;
        self.far_beyond(before)
            || before.entities().filter(|e| !e.external).any(|e| match (before.curve(e.id), self.curve(e.id)) {
                (Some(Curve2::Line { a, b }), Some(Curve2::Line { a: from, b: to })) => (to - from).length() < 1e-3 * (b - a).length(),
                (Some(Curve2::Arc { start_angle: a, end_angle: b, .. }), Some(Curve2::Arc { start_angle: from, end_angle: to, .. })) => (b - a < PI) != (to - from < PI) && (b - a - to + from).abs() > 0.3,
                _ => false,
            })
    }

    /// This sketch with the part that began as `was` back there.
    fn as_it_was(&self, was: &[(EntityId, Geometry)]) -> Sketch {
        let mut before = self.clone();
        before.put_back(was.to_vec());
        before
    }

    /// Whether placing the part that began as `was` sent it away or turned a line of it end for end, though what it is held by
    /// is met with hardly a move that turns none (qa's snap-v2: a hook went 102 mm, or 4 mm over to its other side; 0.3 do).
    /// It's back at `was` then.
    fn flung(&mut self, was: &[(EntityId, Geometry)], cons: &[(crate::ids::ConstraintId, Vec<EntityId>)]) -> bool {
        let points: HashMap<EntityId, DVec2> = was.iter().filter_map(|(e, g)| if let Geometry::Point { pos } = g { Some((*e, *pos)) } else { None }).collect();
        let went = |s: &Sketch| points.iter().filter_map(|(e, was)| Some(s.point(*e)?.distance(*was))).fold(0.0, f64::max);
        let turned = |s: &Sketch| {
            was.iter().any(|(e, g)| {
                // (A construction line may turn round: live2 gearr1.)
                let Geometry::Line { start, end } = g else { return false };
                if s.entity(*e).is_some_and(|x| x.construction) {
                    return false;
                }
                let (Some(a), Some(b), Some(from), Some(to)) = (points.get(start), points.get(end), s.point(*start), s.point(*end)) else { return false };
                (*b - *a).dot(to - from) < 0.0
            })
        };
        let (far, over) = (went(self), turned(self));
        let (lo, hi) = points.values().fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
        if !over && 10.0 * far <= (hi - lo).max(DVec2::ZERO).length() {
            return false;
        }
        let placed = self.clone();
        self.put_back(was.to_vec());
        let flung = self.least_change(cons).is_some_and(|k| 10.0 * went(&k) < far || over && !turned(&k));
        if !flung {
            *self = placed;
        }
        flung
    }

    /// A spline running Tangent out of a line goes along whole with its one point in between (live, behaviours "Spline whose
    /// neighbours' sizes follow a variable"): its ends slide along their lines as far as that point went with their
    /// handles as they were, and the lines grow. Only when everything then holds; whether any did.
    fn carry_splines(&mut self, comp: &[EntityId], cons: &[(crate::ids::ConstraintId, Vec<EntityId>)], before: &HashMap<EntityId, Geometry>) -> bool {
        let drawn = |p: EntityId| match before.get(&p) {
            Some(Geometry::Point { pos }) => Some(*pos),
            _ => None,
        };
        let mut carried = false;
        for &u in comp {
            let Some(Geometry::FitSpline { points, handles: Some((h0, h1)) }) = self.entity(u).map(|e| e.geometry.clone()) else { continue };
            let &[first, mid, last] = points.as_slice() else { continue };
            let tangent = |l: EntityId| self.constraints().any(|c| c.driving && matches!(c.kind, ConstraintKind::Tangent { a, b } if (a, b) == (u, l) || (a, b) == (l, u)));
            let Some(by) = self.point(mid).zip(drawn(mid)).map(|(now, was)| now - was) else { continue };
            let mut to = HashMap::new();
            let (mut lines, mut tangents) = (0, 0);
            for (end, tip) in [(first, h0), (last, h1)] {
                let class = self.coincident_class(end);
                let Some(line) = comp.iter().copied().find(|l| {
                    self.entity(*l).is_some_and(|e| e.handle_of.is_none() && matches!(e.geometry, Geometry::Line { start, end } if class.contains(&start) || class.contains(&end)))
                }) else { continue };
                let Some(along) = self.curve(line).and_then(|c| if let crate::geom::Curve2::Line { a, b } = c { (b - a).try_normalize() } else { None }) else { continue };
                lines += 1;
                tangents += usize::from(tangent(line));
                let (Some(was), Some(tip_was), Some(at)) = (drawn(end), drawn(tip), self.point(end)) else { continue };
                let Some(Geometry::Line { start: a, end: b }) = self.entity(line).map(|e| e.geometry.clone()) else { continue };
                let at = at + along * (by - (at - was)).dot(along);
                // (Turned as the line is with its end there: placed, it may point the other way.)
                let far = if class.contains(&a) { b } else { a };
                let runs = |from: Option<DVec2>, to: DVec2| from.and_then(|f| (to - f).try_normalize());
                let Some(turn) = runs(drawn(far), was).zip(runs(self.point(far), at)).map(|(d, now)| DVec2::new(d.dot(now), d.perp_dot(now))) else { continue };
                for (p, x) in [(end, at), (tip, at + turn.rotate(tip_was - was))] {
                    to.extend(self.coincident_class(p).into_iter().chain([p]).map(|q| (q, x)));
                }
            }
            carried |= lines == 2 && tangents > 0 && self.put_if_held(&to, cons);
        }
        carried
    }

    /// This sketch with only `cons`, solved from where it stands with nothing held, in steps where one solve doesn't do (a
    /// rounding of 0.2 mm to 0.35).
    fn least_change(&self, cons: &[(crate::ids::ConstraintId, Vec<EntityId>)]) -> Option<Sketch> {
        let mut sub = self.sub_sketch(&[], cons, &|_| true, &BTreeSet::new())?;
        let (before, opts) = (sub.clone(), SolveOptions { analyze: false, constructive: false, ..Default::default() });
        (sub.solve_inner(&opts).is_solved() && sub.collapsed_beyond(&before, &opts).is_empty()).then_some(sub)
    }

    /// Whether constraint `c` joins geometry by position (a shared point, a
    /// tangency, a point on a curve…) rather than relating sizes or
    /// directions.
    fn connective(&self, c: crate::ids::ConstraintId) -> bool {
        matches!(
            self.constraint(c).map(|c| &c.kind),
            Some(
                ConstraintKind::Coincident { .. }
                    | ConstraintKind::Concentric { .. }
                    | ConstraintKind::Tangent { .. }
                    | ConstraintKind::Midpoint { .. }
                    | ConstraintKind::MidpointOf { .. }
                    | ConstraintKind::Pierce { .. }
                    | ConstraintKind::Collinear { .. }
                    | ConstraintKind::Symmetric { .. }
            )
        )
    }

    /// [`Sketch::sub_sketch`] with a filter that sees each constraint's id.
    fn sub_sketch_by(&self, cons: &[(crate::ids::ConstraintId, Vec<EntityId>)], keep: &dyn Fn(crate::ids::ConstraintId, &[EntityId]) -> bool, placed: &BTreeSet<EntityId>) -> Option<Sketch> {
        let wanted: Vec<(crate::ids::ConstraintId, Vec<EntityId>)> = cons.iter().filter(|(c, us)| keep(*c, us)).cloned().collect();
        self.sub_sketch(&[], &wanted, &|_| true, placed)
    }

    /// This sketch with only the constraints `keep` allows (of `cons`) and
    /// the placed units fixed.
    fn sub_sketch(&self, _comp: &[EntityId], cons: &[(crate::ids::ConstraintId, Vec<EntityId>)], keep: &dyn Fn(&[EntityId]) -> bool, placed: &BTreeSet<EntityId>) -> Option<Sketch> {
        let mut sub = self.clone();
        let mut wanted: HashSet<crate::ids::ConstraintId> = cons.iter().filter(|(_, us)| keep(us)).map(|(c, _)| *c).collect();
        // A kept constraint between points brings the points they coincide
        // with (one a unit owns through a shared point).
        let between_points: HashSet<EntityId> = self
            .constraints()
            .filter(|c| wanted.contains(&c.id))
            .map(|c| c.kind.entities())
            .filter(|es| es.len() >= 2 && es.iter().all(|e| self.kind(*e) == Some(EntityKind::Point)))
            .flatten()
            .collect();
        for c in self.constraints().filter(|c| c.driving) {
            if let ConstraintKind::Coincident { a, b } = c.kind
                && (between_points.contains(&a) || between_points.contains(&b))
                && self.kind(a) == Some(EntityKind::Point)
                && self.kind(b) == Some(EntityKind::Point)
            {
                wanted.insert(c.id);
            }
        }
        sub.retain_constraints(|c| wanted.contains(&c.id));
        // Placed geometry fixed: its points (a circle whole, for its radius);
        // fixing a line and its points too would be redundant.
        for &u in placed {
            let e = self.entity(u)?;
            if e.kind() == EntityKind::Circle || e.kind() == EntityKind::Point {
                sub.add_constraint(ConstraintKind::Fix { entity: u }).ok()?;
            } else {
                for p in e.point_refs() {
                    sub.add_constraint(ConstraintKind::Fix { entity: p }).ok()?;
                }
            }
        }
        Some(sub)
    }

    /// Two lines a point-to-line Distance spans, one with a new Length: the
    /// Distance (holding) and the side it keeps ([`Sketch::kept_first_in`]).
    fn kept_across(&self, cons: &[(crate::ids::ConstraintId, Vec<EntityId>)]) -> Option<(crate::ids::ConstraintId, EntityId)> {
        let unheld = self.unheld_constraints(1e-9);
        let resizes = |u: EntityId| cons.iter().any(|(c, us)| us.as_slice() == [u] && unheld.contains(c) && matches!(self.constraint(*c).map(|k| &k.kind), Some(ConstraintKind::Length { .. })));
        cons.iter().find_map(|(c, us)| {
            let spans = us.len() == 2
                && !unheld.contains(c)
                && us.iter().all(|u| self.kind(*u) == Some(EntityKind::Line))
                && us.iter().any(|u| resizes(*u))
                && matches!(self.constraint(*c).map(|k| &k.kind), Some(ConstraintKind::Distance { a, b, .. }) if self.kind(*a) == Some(EntityKind::Point) && self.kind(*b) == Some(EntityKind::Line));
            spans.then(|| (*c, self.kept_first_in(us, cons, Some(*c))))
        })
    }

    /// The units of `comp` that meet all their constraints as they are, lowest first.
    fn steady_lowest_first(&self, comp: &[EntityId], cons: &[(crate::ids::ConstraintId, Vec<EntityId>)]) -> Vec<EntityId> {
        let unheld = self.unheld_constraints(1e-9);
        let steady = |u: EntityId| !cons.iter().any(|(c, us)| us.contains(&u) && unheld.contains(c));
        self.lowest_first(comp.iter().copied().filter(|u| steady(*u)).collect())
    }

    /// `units` by their lowest points, level ones from the left.
    fn lowest_first(&self, mut units: Vec<EntityId>) -> Vec<EntityId> {
        let low = |u: EntityId| self.anchor(u).and_then(|p| self.point(p)).unwrap_or(DVec2::splat(f64::MAX));
        // Lowest first: each unit's lowest point; level ones (within 1e-9 m: a solve's noise) leftmost first
        // (live s993: a chamfered rectangle's growing bottom keeps its left end).
        let bottom = |u: EntityId| -> DVec2 {
            let pts: Vec<DVec2> = match self.entity(u).map(|e| &e.geometry) {
                Some(Geometry::Line { .. }) => self.entity(u).map(|e| e.point_refs().into_iter().filter_map(|p| self.point(p)).collect()).unwrap_or_default(),
                _ => Vec::new(),
            };
            pts.into_iter().min_by(|a, b| if (a.y - b.y).abs() <= 1e-9 { a.x.total_cmp(&b.x) } else { a.y.total_cmp(&b.y) }).unwrap_or_else(|| low(u))
        };
        units.sort_by(|a, b| {
            let (pa, pb) = (bottom(*a), bottom(*b));
            if (pa.y - pb.y).abs() <= 1e-9 { pa.x.total_cmp(&pb.x) } else { pa.y.total_cmp(&pb.y) }
        });
        units
    }

    /// A component the pass couldn't place: its unchanged units held,
    /// lowest first, each while the rest still solves, then the rest at
    /// least change (live fuzz s653 / s725: a T's wider top and thinner
    /// flange keep the whole stem; the Equal overhangs centre the top on it).
    fn hold_the_base(&mut self, comp: &[EntityId], cons: &[(crate::ids::ConstraintId, Vec<EntityId>)]) -> bool {
        let unheld = self.unheld_constraints(1e-9);
        let base = self.steady_lowest_first(comp, cons);
        let opts = SolveOptions { analyze: false, constructive: false, ..Default::default() };
        let mut held: BTreeSet<EntityId> = BTreeSet::new();
        let mut done = None;
        // The side a Distance keeps, held first; resized, from its lowest
        // point (live probes 14 q3: a trapezoid's growing shorter top keeps
        // its left end), or from the Distance's point when that is its own
        // and the other side resizes too (fuzz s713: the top grows, the base
        // shrinks, the top keeps the corner its height is dimensioned from).
        if let Some((c, k)) = self.kept_across(cons) {
            let other_resizes = cons.iter().find(|(x, _)| *x == c).is_some_and(|(_, us)| {
                us.iter().any(|u| *u != k && cons.iter().any(|(x, xs)| xs.as_slice() == [*u] && unheld.contains(x) && matches!(self.constraint(*x).map(|o| &o.kind), Some(ConstraintKind::Length { .. }))))
            });
            let was: Vec<(EntityId, Geometry)> = self.entity(k).map(|e| e.point_refs()).unwrap_or_default().into_iter().filter_map(|p| self.entity(p).map(|x| (p, x.geometry.clone()))).collect();
            let length = cons.iter().filter(|(x, us)| us.as_slice() == [k] && unheld.contains(x)).find_map(|(x, _)| match self.constraint(*x).map(|o| &o.kind) {
                Some(ConstraintKind::Length { value, .. }) => Some(*value),
                _ => None,
            });
            if let (Some(len), Some((s0, e0))) = (length, self.endpoints(k)) {
                let own = |p: EntityId| p == s0 || p == e0 || self.coincident_with(p).iter().any(|q| *q == s0 || *q == e0);
                let point = match self.constraint(c).map(|o| &o.kind) {
                    Some(ConstraintKind::Distance { a, .. }) if other_resizes && own(*a) => [s0, e0].into_iter().find(|q| *q == *a || self.coincident_with(*a).contains(q)),
                    _ => None,
                }
                .or_else(|| self.anchor(k));
                if let (Some(stay), Some(a), Some(b)) = (point, self.point(s0), self.point(e0)) {
                    let (from, other) = if stay == s0 { (a, e0) } else { (b, s0) };
                    let dir = if stay == s0 { b - a } else { a - b };
                    let _ = self.set_point(other, from + dir.normalize_or_zero() * len);
                }
            }
            held.insert(k);
            match self.sub_sketch(comp, cons, &|_| true, &held).map(|mut sub| (sub.solve_trial(&opts), sub)) {
                Some((true, sub)) => done = Some(sub),
                _ => {
                    for (p, g) in was {
                        if let Some(x) = self.entity_mut_silent(p) {
                            x.geometry = g;
                        }
                    }
                    return false;
                }
            }
        }
        // Lines with new Lengths of their own sharing their lowest point (a
        // rounded-corner rectangle made wider and taller): that corner stays
        // first (live probes 19 rr3 / rr6, fuzz s830 / s893).
        if held.is_empty() {
            let resized: Vec<EntityId> = comp.iter().copied().filter(|u| self.kind(*u) == Some(EntityKind::Line) && cons.iter().any(|(c, us)| us.as_slice() == [*u] && unheld.contains(c) && matches!(self.constraint(*c).map(|k| &k.kind), Some(ConstraintKind::Length { .. })))).collect();
            let anchors: Vec<EntityId> = resized.iter().filter_map(|u| self.anchor(*u)).collect();
            // One such line when a corner radius changes too (fuzz s996: a rounded plate's growing side keeps its
            // lowest point while its arcs shrink).
            let radius_changes = cons.iter().any(|(c, _)| unheld.contains(c) && matches!(self.constraint(*c).map(|k| &k.kind), Some(ConstraintKind::Radius { .. } | ConstraintKind::Diameter { .. })));
            let enough = anchors.len() >= 2 || (anchors.len() == 1 && radius_changes);
            let shared = enough && anchors.iter().all(|a| *a == anchors[0] || self.coincident_class(anchors[0]).contains(a));
            if shared
                && let Some(mut sub) = self.sub_sketch(comp, cons, &|_| true, &BTreeSet::from([anchors[0]]))
                && sub.solve_trial(&opts)
            {
                held.insert(anchors[0]);
                done = Some(sub);
            }
        }
        // A T's resized stem: its corner at the side whose height is
        // dimensioned stays first (live probes 17 u1-u5).
        if held.is_empty() {
            let unit_of: HashMap<EntityId, EntityId> = comp.iter().flat_map(|u| self.entity(*u).map(|e| e.point_refs()).unwrap_or_default().into_iter().map(move |p| (p, *u))).collect();
            let holds: HashMap<crate::ids::ConstraintId, bool> = cons.iter().map(|(c, _)| (*c, !unheld.contains(c))).collect();
            if let Some(p) = comp.iter().find_map(|u| self.stem_anchor(*u, cons, &unit_of, &holds))
                && let Some(mut sub) = self.sub_sketch(comp, cons, &|_| true, &BTreeSet::from([p]))
                && sub.solve_trial(&opts)
            {
                held.insert(p);
                done = Some(sub);
            }
        }
        // Holding units only adds equations: a component that fails with none held fails with any (fuzz fz211:
        // an over-defined piece's 40 failed trials, 250 ms on every edit).
        // (A line collapsing doesn't count: a held unit may keep it.)
        let converges = SolveOptions { allow_collapse: true, ..opts.clone() };
        if held.is_empty() && !self.sub_sketch(comp, cons, &|_| true, &held).is_some_and(|mut sub| sub.solve_trial(&converges)) {
            return false;
        }
        let base: Vec<EntityId> = base.into_iter().filter(|u| !held.contains(u)).collect();
        for u in base {
            let mut with = held.clone();
            with.insert(u);
            let Some(mut sub) = self.sub_sketch(comp, cons, &|_| true, &with) else { continue };
            if sub.solve_trial(&opts) && !sub.turned_round(comp, self) {
                held = with;
                done = Some(sub);
            }
        }
        // With nothing to hold whole and no line free to turn the lowest point that can stay does; then the lines without a length of their own keep
        // theirs, lowest first, so the sized ones take the change (live2 six24).
        let turns = |u: EntityId| self.kind(u) == Some(EntityKind::Line) && self.lines_turning_with(u).is_some();
        if held.is_empty() && !comp.iter().any(|u| turns(*u)) {
            for p in self.lowest_first(comp.to_vec()).into_iter().filter_map(|u| self.anchor(u)) {
                let with = BTreeSet::from([p]);
                let Some(mut sub) = self.sub_sketch(comp, cons, &|_| true, &with) else { continue };
                if sub.solve_trial(&opts) {
                    done = Some(self.free_lengths_kept(comp, cons, &with, sub, &opts));
                    break;
                }
            }
        }
        let Some(sub) = done else { return false };
        for &u in comp {
            let Some(e) = self.entity(u) else { continue };
            for p in e.point_refs().into_iter().chain(std::iter::once(u)) {
                if let Some(x) = sub.entity(p).map(|x| x.geometry.clone())
                    && let Some(mine) = self.entity_mut_silent(p)
                {
                    mine.geometry = x;
                }
            }
        }
        self.touch();
        true
    }

    /// `solved`, with `held` held, or what the lines of `comp` without a length of their own keep theirs in, lowest first.
    fn free_lengths_kept(&self, comp: &[EntityId], cons: &[(crate::ids::ConstraintId, Vec<EntityId>)], held: &BTreeSet<EntityId>, mut solved: Sketch, opts: &SolveOptions) -> Sketch {
        let mut kept: Vec<EntityId> = Vec::new();
        for u in self.lowest_first(comp.iter().copied().filter(|u| self.kind(*u) == Some(EntityKind::Line) && !self.size_is_given(*u)).collect()) {
            if (solved.size(u) - self.size(u)).abs() <= 1e-9 {
                continue;
            }
            let Some(mut sub) = self.sub_sketch(comp, cons, &|_| true, held) else { continue };
            if kept.iter().chain([&u]).all(|x| self.hold_size(&mut sub, *x)) && sub.solve_trial(opts) {
                kept.push(u);
                solved = sub;
            }
        }
        solved
    }

    /// Whether an arc or circle of `comp` that nothing gives a size has another radius than in `before`.
    fn resized_a_free_round(&self, comp: &[EntityId], before: &HashMap<EntityId, Geometry>) -> bool {
        let point = |p: &EntityId| match before.get(p) {
            Some(Geometry::Point { pos }) => Some(*pos),
            _ => None,
        };
        comp.iter().any(|u| {
            let was = match before.get(u) {
                Some(Geometry::Circle { radius, .. }) => Some(*radius),
                Some(Geometry::Arc { center, start, .. }) => point(center).zip(point(start)).map(|(c, s)| (s - c).length()),
                _ => None,
            };
            was.is_some_and(|was| (self.size(*u) - was).abs() > 1e-9) && !self.size_is_given(*u)
        })
    }

    /// Whether a line of `comp`, or with `free` one that runs on into an arc and that nothing gives a direction, has another
    /// direction than in `before`.
    fn turned_a_line(&self, comp: &[EntityId], before: &Sketch, free: bool) -> bool {
        let along = |s: &Sketch, u: EntityId| s.end_places(u).and_then(|(p, q)| (q - p).try_normalize());
        let counts = |u: EntityId| before.kind(u) == Some(EntityKind::Line) && (!free || before.lines_turning_with(u).is_some() && before.runs_on_into_an_arc(u));
        comp.iter().filter(|u| counts(**u)).any(|u| along(before, *u).zip(along(self, *u)).is_some_and(|(was, now)| was.perp_dot(now).abs() > 1e-7 || was.dot(now) < 0.0))
    }

    /// Whether a line of `comp` runs the other way than in `before`.
    fn turned_round(&self, comp: &[EntityId], before: &Sketch) -> bool {
        let along = |s: &Sketch, u: EntityId| s.end_places(u).and_then(|(p, q)| (q - p).try_normalize());
        comp.iter().filter(|u| before.kind(**u) == Some(EntityKind::Line)).any(|u| along(before, *u).zip(along(self, *u)).is_some_and(|(was, now)| was.dot(now) < -0.999))
    }

    /// Whether a line of `comp` lies elsewhere than in `before` that `other` leaves where it was (live2 quartd: a floor keeps its
    /// height, the free arc it ends on takes another radius).
    fn moved_a_line_left_by(&self, other: &Sketch, comp: &[EntityId], before: &HashMap<EntityId, Geometry>) -> bool {
        let was = |p: EntityId| if let Some(Geometry::Point { pos }) = before.get(&p) { Some(*pos) } else { None };
        comp.iter().filter_map(|u| self.endpoints(*u).filter(|_| self.kind(*u) == Some(EntityKind::Line))).any(|(a, b)| {
            let Some((p, q)) = was(a).zip(was(b)) else { return false };
            let off = |s: &Sketch| [a, b].iter().filter_map(|x| s.point(*x)).map(|x| (q - p).normalize_or_zero().perp_dot(x - p).abs()).fold(0.0, f64::max);
            off(other) < 1e-9 && off(self) > 1e-9
        })
    }

    /// Solves `comp` with its lines keeping their directions, and the level and upright ones no distance places their
    /// place where the rest allows it (live2 bottle-madeup: a free shoulder arc comes down with a shorter neck, the line
    /// between them keeps its slant, the neck its place across), and with `rounds` its arcs and circles without a size
    /// theirs, even where a line then runs backwards (live2 01-01, a free S). False, and as it was, where one has to give.
    fn hold_the_lines(&mut self, comp: &[EntityId], cons: &[(crate::ids::ConstraintId, Vec<EntityId>)], rounds: bool) -> bool {
        let lines: Vec<EntityId> = comp.iter().copied().filter(|u| self.kind(*u) == Some(EntityKind::Line)).collect();
        // (One of several that are only parallel or perpendicular to each other holds them all.)
        let mut slanted: Vec<EntityId> = Vec::new();
        for &u in &lines {
            let tied = self.lines_turning_with(u);
            if tied.is_some_and(|tied| !tied.iter().any(|t| slanted.contains(t))) {
                slanted.push(u);
            }
        }
        // (Not one that the other lines turn whatever the rounds do: a rectangle's diagonal with new sides.)
        if slanted.len() > 1 || rounds {
            let straight = self.sub_sketch(comp, cons, &|us| us.iter().all(|u| matches!(self.kind(*u), Some(EntityKind::Line | EntityKind::Point))), &BTreeSet::new());
            let quick = SolveOptions { analyze: false, constructive: false, ..Default::default() };
            slanted.retain(|u| straight.clone().is_none_or(|mut sub| !self.hold_direction(&mut sub, *u) || sub.solve_trial(&quick)));
        }
        // (Of several rounds that are always as large as each other, one holds them all too.)
        let mut free: Vec<EntityId> = Vec::new();
        for u in comp.iter().copied().filter(|u| rounds && matches!(self.kind(*u), Some(EntityKind::Circle | EntityKind::Arc)) && !self.size_is_given(*u)) {
            if !self.as_large_as(u).iter().any(|v| free.contains(v)) {
                free.push(u);
            }
        }
        // (Without the rounds' sizes only where such a line runs on into an arc, as the bottle's shoulder.)
        let worth_holding = if rounds { !free.is_empty() } else { slanted.iter().any(|u| self.runs_on_into_an_arc(*u)) };
        if !worth_holding {
            return false;
        }
        let opts = SolveOptions { analyze: false, constructive: false, ..Default::default() };
        let holding = |still: &BTreeSet<EntityId>, sized: &[EntityId]| {
            let mut base = self.sub_sketch(comp, cons, &|_| true, still)?;
            let all = slanted.iter().filter(|u| !still.contains(u)).all(|u| self.hold_direction(&mut base, *u)) && sized.iter().filter(|u| !still.contains(u)).all(|u| self.hold_size(&mut base, *u));
            all.then_some(base)
        };
        let Some(mut base) = holding(&BTreeSet::new(), &free) else { return false };
        // (Walked there where one step doesn't reach it: live's bottle at 160 %. Not with many rounds, a pattern's: that many
        // walks take seconds.)
        let solve = |from: &Sketch| {
            let mut sub = from.clone();
            if sub.solve_trial(&opts) {
                return Some(sub);
            }
            if free.len() > 6 {
                return None;
            }
            #[cfg(test)]
            tests::WALKS.with(|w| w.set(w.get() + 1));
            let mut sub = from.clone();
            let rep = sub.solve_inner(&opts);
            (rep.is_solved() && sub.collapsed_beyond(from, &opts).is_empty()).then_some(sub)
        };
        let mut sized = free.clone();
        let mut given: Vec<EntityId> = Vec::new();
        let mut done = match solve(&base) {
            Some(sub) => sub,
            None if rounds => {
                // Where one has to give it's the last one outwards from what changes (live2 ringa to ringc: a top rounded at
                // both corners, its two corner arcs each side come along, the arc between them takes another radius).
                let last_first: Vec<EntityId> = self.outwards(&free, cons).into_iter().rev().collect();
                let sets = last_first.iter().map(|u| vec![*u]).chain((2..last_first.len()).map(|n| last_first[..n].to_vec()));
                let Some((gives, held, sub)) = sets.filter(|g| g.len() < free.len()).find_map(|gives| {
                    let kept: Vec<EntityId> = free.iter().copied().filter(|u| !gives.contains(u)).collect();
                    let held = holding(&BTreeSet::new(), &kept)?;
                    let sub = solve(&held)?;
                    Some((gives, held, sub))
                }) else { return false };
                sized.retain(|u| !gives.contains(u));
                (given, base) = (gives, held);
                sub
            }
            None => return false,
        };
        // What needn't move stays, lowest first, as in `hold_the_base` (live's S: its first line and arc stay, the next line
        // gives).
        if rounds && given.is_empty() {
            let mut still = BTreeSet::new();
            for u in self.steady_lowest_first(comp, cons) {
                let mut with = still.clone();
                with.insert(u);
                if let Some(held) = holding(&with, &sized)
                    && let Some(sub) = solve(&held)
                {
                    (still, base, done) = (with, held, sub);
                }
            }
        }
        if !given.is_empty() {
            // (The ones that keep their size keep the way to where they meet too, the one that gives its center.)
            let ends = |u: EntityId| self.endpoints(u).map(|(a, b)| [a, b]).into_iter().flatten().collect::<Vec<_>>();
            let all: Vec<EntityId> = sized.iter().flat_map(|u| self.as_large_as(*u)).collect();
            for &u in &all {
                let Some((c, at)) = self.entity(u).and_then(|e| e.center()).and_then(|c| Some((c, self.point(c)?))) else { continue };
                for p in ends(u) {
                    let meets = all.iter().any(|v| *v != u && ends(*v).iter().any(|q| *q == p || self.coincident_class(p).contains(q)));
                    let Some(to) = self.point(p).filter(|_| meets) else { continue };
                    let mut held = base.clone();
                    let Ok(spoke) = held.add_line_between(c, p) else { continue };
                    let was = held.add_line(at, to);
                    let _ = (held.set_construction(spoke, true), held.set_construction(was, true));
                    if held.add_constraint(ConstraintKind::Fix { entity: was }).is_err() || held.add_constraint(ConstraintKind::Parallel { a: spoke, b: was }).is_err() {
                        continue;
                    }
                    if let Some(sub) = solve(&held) {
                        (base, done) = (held, sub);
                    }
                }
            }
            for c in given.iter().flat_map(|u| self.as_large_as(*u)).filter_map(|u| self.entity(u)?.center()) {
                let mut held = base.clone();
                if held.add_constraint(ConstraintKind::Fix { entity: c }).is_ok()
                    && let Some(sub) = solve(&held)
                {
                    (base, done) = (held, sub);
                }
            }
        }
        for &u in lines.iter().filter(|u| !slanted.contains(u)) {
            let (Some((a, b)), Some((p, q))) = (self.endpoints(u), self.endpoints(u).and_then(|(a, b)| self.point(a).zip(self.point(b)))) else { continue };
            let across = |x: DVec2| (q - p).normalize_or_zero().perp_dot(x - p).abs();
            if [a, b].iter().filter_map(|e| done.point(*e)).all(|x| across(x) < 1e-12) {
                continue;
            }
            // (A line that has yet to turn has no place across to keep.)
            let turned = done.point(a).zip(done.point(b)).is_none_or(|(x, y)| (y - x).normalize_or_zero().perp_dot((q - p).normalize_or_zero()).abs() > 1e-9);
            if turned {
                continue;
            }
            let mut held = base.clone();
            let rail = held.add_line(p, q);
            let _ = held.set_construction(rail, true);
            if held.add_constraint(ConstraintKind::Fix { entity: rail }).is_err() || held.add_constraint(ConstraintKind::Coincident { a, b: rail }).is_err() {
                continue;
            }
            if let Some(sub) = solve(&held) {
                (base, done) = (held, sub);
            }
        }
        self.take_places(&done, comp);
        true
    }

    /// This sketch with only the constraints of `cons` that are on no arc or circle. (Lines joined through an arc's point there
    /// are still joined.)
    fn without_rounds(&self, comp: &[EntityId], cons: &[(crate::ids::ConstraintId, Vec<EntityId>)]) -> Option<Sketch> {
        let round = |u: &EntityId| matches!(self.kind(*u), Some(EntityKind::Circle | EntityKind::Arc));
        let points: BTreeSet<EntityId> = comp.iter().filter(|u| !round(u)).filter_map(|u| self.entity(*u)).flat_map(|e| e.point_refs()).collect();
        let of_lines = |e: EntityId| !round(&e) && (self.kind(e) != Some(EntityKind::Point) || self.coincident_class(e).iter().any(|q| points.contains(q) || comp.contains(q)));
        let mut sub = self.sub_sketch_by(cons, &|c, us| !us.iter().any(round) || self.constraint(c).is_some_and(|c| c.kind.entities().into_iter().all(of_lines)), &BTreeSet::new())?;
        for &p in &points {
            let first = self.coincident_class(p).into_iter().filter(|q| points.contains(q)).min();
            if let Some(q) = first.filter(|q| *q != p && !sub.coincident_class(p).contains(q)) {
                sub.add_constraint(ConstraintKind::Coincident { a: q, b: p }).ok()?;
            }
        }
        Some(sub)
    }

    /// Places `comp`'s lines as if they were alone, then lets its arcs and circles come along from there outwards, each whole
    /// with what it joins while the rest still meets it (live2 ringa to ringc: a top rounded at both corners, its two corner
    /// arcs each side move with the corner, the arc between them takes another radius). False, and as it was, where the lines
    /// don't stand on their own or the rounds don't reach them there.
    fn carry_the_rounds(&mut self, comp: &[EntityId], cons: &[(crate::ids::ConstraintId, Vec<EntityId>)]) -> bool {
        let round = |u: &EntityId| matches!(self.kind(*u), Some(EntityKind::Circle | EntityKind::Arc));
        let unheld = self.unheld_constraints(1e-9);
        let changed: Vec<&Vec<EntityId>> = cons.iter().filter(|(c, _)| unheld.contains(c)).map(|(_, us)| us).collect();
        if !comp.iter().any(round) || changed.iter().any(|us| us.iter().any(round)) {
            return false;
        }
        let opts = SolveOptions { analyze: false, constructive: false, ..Default::default() };
        let Some(mut lines) = self.without_rounds(comp, cons) else { return false; };
        if !lines.solve_inner(&SolveOptions { constructive: true, ..opts.clone() }).is_solved() {
            return false;
        }
        let mut at = self.clone();
        at.take_places(&lines, comp);
        let rounds: Vec<EntityId> = self.outwards(comp, cons).into_iter().filter(round).collect();
        let points: HashMap<EntityId, Vec<EntityId>> = rounds.iter().map(|u| (*u, self.entity(*u).map(|e| e.point_refs()).unwrap_or_default().to_vec())).collect();
        let center = |u: EntityId| self.entity(u).and_then(|e| e.center());
        // Where the points of what's placed came to, and how far a round that joins them comes along.
        let of_lines = comp.iter().filter(|u| !round(u)).flat_map(|u| self.entity(*u).map(|e| e.point_refs()).unwrap_or_default().into_iter().chain([*u]));
        let mut came: HashMap<EntityId, DVec2> = of_lines.filter_map(|p| Some((p, at.point(p)?))).collect();
        let joint = |u: EntityId, came: &HashMap<EntityId, DVec2>| {
            points[&u].iter().find_map(|p| {
                let (q, to) = self.coincident_class(*p).into_iter().find_map(|q| Some((q, *came.get(&q)?)))?;
                Some((*p, to - self.point(q)?))
            })
        };
        let carry = |u: EntityId, by: DVec2, came: &mut HashMap<EntityId, DVec2>| came.extend(points[&u].iter().filter_map(|p| Some((*p, self.point(*p)? + by))));
        if !rounds.iter().any(|u| joint(*u, &came).is_some()) {
            return false;
        }
        // To start from: every round carried as far as it goes, and where that leaves a gap the two meet between their centers,
        // as drawn or beyond.
        let starts: Vec<Sketch> = {
            let mut all = came.clone();
            for &u in &rounds {
                if let Some((p, by)) = joint(u, &all) {
                    let agree = points[&u].iter().all(|q| *q == p || self.coincident_class(*q).iter().find_map(|r| Some(*all.get(r)? - self.point(*r)?)).is_none_or(|d| d.distance(by) < 1e-9));
                    if agree {
                        carry(u, by, &mut all);
                    }
                }
            }
            let mut start = at.clone();
            for (p, x) in &all {
                let _ = start.set_point(*p, *x);
            }
            let meets = |side: f64| {
                let mut start = start.clone();
                for &u in rounds.iter().filter(|u| points[*u].iter().any(|p| all.contains_key(p))) {
                    for &v in rounds.iter().filter(|v| !points[*v].iter().any(|p| all.contains_key(p))) {
                        for &p in &points[&u] {
                            let Some(q) = self.coincident_class(p).into_iter().find(|q| points[&v].contains(q)) else { continue };
                            let (Some(cu), Some(cv)) = (center(u), center(v)) else { continue };
                            let (Some(a), Some(b), Some(was)) = (start.point(cu), start.point(cv), self.point(cu).zip(self.point(cv)).zip(self.point(p))) else { continue };
                            let ((a0, b0), p0) = was;
                            let x = a + (b - a).normalize_or_zero() * (p0 - a0).length() * (p0 - a0).dot(b0 - a0).signum() * side;
                            let _ = (start.set_point(p, x), start.set_point(q, x));
                        }
                    }
                }
                start
            };
            vec![meets(1.0), meets(-1.0)]
        };
        let mut still: BTreeSet<EntityId> = comp.iter().copied().filter(|u| !round(u)).collect();
        let mut sized: Vec<EntityId> = Vec::new();
        // With `held` too, each where it came to, and the sizes of `sized`: what nears `of` its own size most.
        let solve = |held: &[EntityId], came: &HashMap<EntityId, DVec2>, still: &BTreeSet<EntityId>, sized: &[EntityId], done: Option<&Sketch>, of: Option<EntityId>| {
            // (With no size to near: what moves the rest least, so nothing where nothing has to.)
            let off = |s: &Sketch| match of {
                Some(u) => (s.size(u) - self.size(u)).abs(),
                None => points.values().flatten().filter_map(|p| Some(s.point(*p)?.distance(at.point(*p)?))).sum(),
            };
            // (Before that, the side on which it meets its neighbours: as they come nearer its radius runs on through zero, from
            // touching outside to touching inside, and never jumps to the large circle around them: live2 ringm, ringb.)
            let crossed = |s: &Sketch| of.is_some_and(|u| {
                let side = |s: &Sketch, v: EntityId, p: EntityId| Some((s.point(center(u)?)? - s.point(center(v)?)?).dot(s.point(p)? - s.point(center(v)?)?) < 0.0);
                rounds.iter().filter(|v| **v != u).any(|v| points[v].iter().any(|p| self.coincident_class(*p).iter().any(|q| points[&u].contains(q)) && side(s, *v, *p) != side(self, *v, *p)))
            });
            let found = starts.iter().chain([&at]).chain(done).filter_map(|start| {
                let mut with = at.clone();
                with.take_places(start, comp);
                for p in still.iter().chain(held) {
                    if let Some(x) = came.get(p) {
                        let _ = with.set_point(*p, *x);
                    }
                }
                let fixed: BTreeSet<EntityId> = still.iter().chain(held).copied().collect();
                let mut sub = with.sub_sketch(comp, cons, &|_| true, &fixed)?;
                (sized.iter().all(|u| self.hold_size(&mut sub, *u)) && sub.solve_trial(&opts) && !sub.far_beyond(self)).then_some(sub)
            });
            found.min_by(|a, b| crossed(a).cmp(&crossed(b)).then(off(a).total_cmp(&off(b))))
        };
        let Some(mut done) = solve(&[], &came, &still, &sized, None, None) else { return false; };
        for &u in &rounds {
            let Some(c) = center(u) else { continue };
            if let Some((p, by)) = joint(u, &came) {
                // (Its center and where it joins what's placed: its other end is where the next one meets it.)
                let mut with = came.clone();
                carry(u, by, &mut with);
                let held = if self.kind(u) == Some(EntityKind::Circle) { vec![u] } else { vec![c, p] };
                if let Some(sub) = solve(&held, &with, &still, &sized, Some(&done), None) {
                    (came, done) = (with, sub);
                    still.extend(held);
                    continue;
                }
            } else {
                // (One that only touches the rest keeps its size.)
                sized.push(u);
                if let Some(sub) = solve(&[], &came, &still, &sized, Some(&done), None) {
                    done = sub;
                    continue;
                }
                sized.pop();
            }
            // (One that can't come whole stays where its center is and takes the size nearest to its own.)
            let Some(x) = self.point(c) else { continue };
            let mut with = came.clone();
            with.insert(c, x);
            if let Some(sub) = solve(&[c], &with, &still, &sized, Some(&done), Some(u)) {
                (came, done) = (with, sub);
                still.insert(c);
            }
        }
        self.take_places(&done, comp);
        true
    }

    /// The corner arcs of `comp`, each with the two lines it runs on into and the point where those meet, when every round of
    /// it is one: a given radius, Tangent to both, and a point on both (what sketch Fillet leaves).
    fn rounded_corners(&self, comp: &[EntityId]) -> Option<Vec<(EntityId, [EntityId; 2], EntityId)>> {
        let on = |p: EntityId, l: EntityId| self.constraints().any(|c| c.driving && matches!(c.kind, ConstraintKind::Coincident { a, b } if (a, b) == (p, l) || (a, b) == (l, p)));
        let mut out = Vec::new();
        for &u in comp {
            match self.kind(u) {
                Some(EntityKind::Line | EntityKind::Point) => {}
                Some(EntityKind::Arc) if self.size_is_given(u) => {
                    let lines: Vec<EntityId> = self.constraints().filter(|c| c.driving).filter_map(|c| match c.kind {
                        ConstraintKind::Tangent { a, b } if a == u => Some(b),
                        ConstraintKind::Tangent { a, b } if b == u => Some(a),
                        _ => None,
                    }).collect();
                    let &[a, b] = lines.as_slice() else { return None };
                    let corner = comp.iter().copied().find(|p| self.kind(*p) == Some(EntityKind::Point) && on(*p, a) && on(*p, b))?;
                    out.push((u, [a, b], corner));
                }
                _ => return None,
            }
        }
        (!out.is_empty()).then_some(out)
    }

    /// Places a part whose only rounds are such corners (live2 01-02, a hook on a web: snapa to snapg): its lowest point stays,
    /// or goes only the way it has to. A line that something gives a direction keeps it and its length, of two at a new Angle
    /// the second. Where a corner's radius changes, the line beyond it comes along whole, or where it can't turns about the
    /// corner, which stays where it was on the line before. Lines that only join two points give. False, and as it was, where
    /// that doesn't solve.
    fn carry_the_corners(&mut self, comp: &[EntityId], cons: &[(crate::ids::ConstraintId, Vec<EntityId>)]) -> bool {
        let unheld = self.unheld_constraints(1e-9);
        let changed: Vec<ConstraintKind> = cons.iter().filter(|(c, _)| unheld.contains(c)).filter_map(|(c, _)| Some(self.constraint(*c)?.kind.clone())).collect();
        let places = |k: &ConstraintKind| matches!(k, ConstraintKind::Angle { .. } | ConstraintKind::HorizontalDistance { .. } | ConstraintKind::VerticalDistance { .. } | ConstraintKind::Radius { .. });
        if !changed.iter().all(places) {
            return false;
        }
        let Some(corners) = self.rounded_corners(comp) else { return false };
        let held: Vec<EntityId> = comp.iter().copied().filter(|u| {
            self.kind(*u) == Some(EntityKind::Line) && self.constraints().any(|c| c.driving && !matches!(c.kind, ConstraintKind::Coincident { .. }) && c.kind.entities().contains(u))
        }).collect();
        // (Without a line that gives, its sizes say where everything goes.)
        if !comp.iter().any(|u| self.kind(*u) == Some(EntityKind::Line) && !held.contains(u)) {
            return false;
        }
        let ends = |u: EntityId| self.endpoints(u).map(|(a, b)| [a, b]).into_iter().flatten();
        let low = held.iter().flat_map(|u| ends(*u)).filter_map(|p| Some((p, self.point(p)?))).min_by(|a, b| a.1.y.total_cmp(&b.1.y).then(a.1.x.total_cmp(&b.1.x)));
        let Some((low, at)) = low else { return false };
        // From the lowest line on, over the lines that are held.
        let mut order: Vec<EntityId> = held.iter().copied().filter(|u| ends(*u).any(|p| p == low)).collect();
        let mut i = 0;
        while i < order.len() {
            let u = order[i];
            i += 1;
            for (_, us) in cons.iter().filter(|(_, us)| us.contains(&u)) {
                let next: Vec<EntityId> = us.iter().copied().filter(|v| !order.contains(v) && (held.contains(v) || self.kind(*v) != Some(EntityKind::Line))).collect();
                order.extend(next);
            }
        }
        let place = |u: &EntityId| order.iter().position(|v| v == u).unwrap_or(usize::MAX);
        let opts = SolveOptions { analyze: false, constructive: false, ..Default::default() };
        let solve = |from: &Sketch| {
            let mut sub = from.clone();
            if sub.solve_trial(&opts) {
                return Some(sub);
            }
            let mut sub = from.clone();
            (sub.solve_inner(&opts).is_solved() && sub.collapsed_beyond(from, &opts).is_empty()).then_some(sub)
        };
        let Some(mut base) = self.sub_sketch(comp, cons, &|_| true, &BTreeSet::new()) else { return false };
        let with = |base: &Sketch, kind: ConstraintKind| {
            let mut sub = base.clone();
            sub.add_constraint(kind).ok()?;
            Some(sub)
        };
        let turns = |u: EntityId| changed.iter().any(|k| matches!(k, ConstraintKind::Angle { a, .. } if *a == u));
        let resized = |u: EntityId| changed.iter().any(|k| matches!(k, ConstraintKind::Radius { curve, .. } if *curve == u));
        let beyond: Vec<(EntityId, EntityId, EntityId)> = corners.iter().filter(|(u, ..)| resized(*u)).map(|(_, [a, b], p)| if place(a) <= place(b) { (*a, *b, *p) } else { (*b, *a, *p) }).collect();
        for &u in held.iter().filter(|u| !turns(**u) && !beyond.iter().any(|(_, b, _)| b == *u)) {
            if !self.hold_direction(&mut base, u) {
                return false;
            }
        }
        if solve(&base).is_none() {
            return false;
        }
        // (The lowest line goes as a whole, its length before its place.)
        if let Some(&u) = order.first().filter(|u| !beyond.iter().any(|(_, b, _)| b == *u)) {
            let mut sized = base.clone();
            if self.hold_size(&mut sized, u) && solve(&sized).is_some() {
                base = sized;
            }
        }
        let origin = base.add_point(at);
        if base.add_constraint(ConstraintKind::Fix { entity: origin }).is_err() {
            return false;
        }
        let across = [ConstraintKind::HorizontalDistance { a: origin, b: low, value: 0.0 }, ConstraintKind::VerticalDistance { a: origin, b: low, value: 0.0 }];
        let mut stays = 0;
        for kind in across {
            if let Some(sub) = with(&base, kind).filter(|sub| solve(sub).is_some()) {
                base = sub;
                stays += 1;
            }
        }
        if stays == 0 {
            return false;
        }
        for (first, next, corner) in beyond {
            let mut whole = base.clone();
            if self.hold_direction(&mut whole, next) && self.hold_size(&mut whole, next) && solve(&whole).is_some() {
                base = whole;
                continue;
            }
            let near = ends(first).filter_map(|p| Some((p, self.point(p)?.distance(self.point(corner)?)))).min_by(|a, b| a.1.total_cmp(&b.1));
            let Some(about) = near.and_then(|(p, d)| with(&base, ConstraintKind::Distance { a: p, b: corner, value: d, mode: Default::default() })).filter(|sub| solve(sub).is_some()) else { return false };
            base = about;
        }
        let mut done = solve(&base);
        for &u in order.iter().filter(|u| held.contains(u)) {
            let mut sized = base.clone();
            if self.hold_size(&mut sized, u)
                && let Some(sub) = solve(&sized)
            {
                (base, done) = (sized, Some(sub));
            }
        }
        let Some(done) = done.filter(|sub| !sub.spoils(self)) else { return false };
        self.take_places(&done, comp);
        true
    }

    /// `u` and the arcs and circles that are its size by being Equal to it or its mirror image, one after another.
    fn as_large_as(&self, u: EntityId) -> Vec<EntityId> {
        let mut out = vec![u];
        let mut i = 0;
        while i < out.len() {
            let v = out[i];
            i += 1;
            for c in self.constraints().filter(|c| c.driving) {
                if let ConstraintKind::Equal { a, b } | ConstraintKind::Symmetric { a, b, .. } = c.kind
                    && (a == v || b == v)
                    && matches!(self.kind(a), Some(EntityKind::Circle | EntityKind::Arc))
                {
                    let w = if a == v { b } else { a };
                    if !out.contains(&w) {
                        out.push(w);
                    }
                }
            }
        }
        out
    }

    /// `units` by how many joints away from what changes they are, then as they were drawn. (What's mirrored moves its mirror
    /// image, not the axis.)
    fn outwards(&self, units: &[EntityId], cons: &[(crate::ids::ConstraintId, Vec<EntityId>)]) -> Vec<EntityId> {
        let unheld = self.unheld_constraints(1e-9);
        let mut steps: HashMap<EntityId, usize> = cons.iter().filter(|(c, _)| unheld.contains(c)).flat_map(|(_, us)| us).map(|u| (*u, 0)).collect();
        let mut n = 0;
        loop {
            n += 1;
            let mut next: Vec<EntityId> = Vec::new();
            for (c, us) in cons {
                let axis = match self.constraint(*c).map(|k| &k.kind) {
                    Some(ConstraintKind::Symmetric { axis, .. }) => Some(*axis),
                    _ => None,
                };
                let moves = |u: &&EntityId| Some(**u) != axis;
                if us.iter().filter(moves).any(|u| steps.contains_key(u)) {
                    next.extend(us.iter().filter(moves).filter(|u| !steps.contains_key(u)));
                }
            }
            if next.is_empty() {
                break;
            }
            steps.extend(next.into_iter().map(|u| (u, n)));
        }
        let mut out = units.to_vec();
        out.sort_by_key(|u| (steps.get(u).copied().unwrap_or(usize::MAX), *u));
        out
    }

    /// The units of `comp` and their points as they are in `from`.
    fn take_places(&mut self, from: &Sketch, comp: &[EntityId]) {
        for p in comp.iter().filter_map(|u| self.entity(*u)).flat_map(|e| e.point_refs().into_iter().chain([e.id])).collect::<Vec<_>>() {
            if let (Some(x), Some(mine)) = (from.entity(p).map(|x| x.geometry.clone()), self.entity_mut_silent(p)) {
                mine.geometry = x;
            }
        }
        self.touch();
    }

    /// Places `comp`'s units from what changes outwards (module docs).
    fn place_component(&mut self, comp: &[EntityId], cons: &[(crate::ids::ConstraintId, Vec<EntityId>)], unit_of: &HashMap<EntityId, EntityId>) -> bool {
        if self.scale_for_chord(comp, cons) || self.scale_for_circle(comp, cons) || self.resize_arc_carrying(cons, unit_of) || self.resize_arc_with_copies(cons, unit_of) || self.turn_v_about_circle(comp, cons) || self.turn_tied_line(comp, cons) {
            return true;
        }
        // Lines a point-to-line Distance spans, one resizing: the side the
        // Distance keeps fixes the rest (`hold_the_base`).
        if self.kept_across(cons).is_some() {
            return false;
        }
        let mut placed: BTreeSet<EntityId> = BTreeSet::new();
        // Sizes and directions to keep are as the pass found them (a side
        // sharing a point with one placed before has already been pulled:
        // a corner rectangle's right side after its bottom stretched).
        let orig = self.clone();
        let unheld = self.unheld_constraints(1e-9);
        let mut holds: HashMap<crate::ids::ConstraintId, bool> = cons.iter().map(|(c, _)| (*c, !unheld.contains(c))).collect();
        self.shift_loops_for_distances(cons, &placed);
        // Loops placed round from an anchor: their units next to placed
        // geometry go first.
        let mut anchored: BTreeSet<EntityId> = BTreeSet::new();
        let mut kept: BTreeSet<EntityId> = BTreeSet::new();
        for a in self.loop_anchors(comp, cons, &holds) {
            placed.insert(a);
            kept.insert(a);
            anchored.extend(self.loop_of(a, cons));
        }
        // A closed loop whose only change is a Distance between two of its
        // own points, with no size or Fix of its own, scales about that
        // Distance's first point and stays (live fuzz s240: a rectangle's
        // new diagonal keeps the corner it starts from).
        for &u in comp {
            if placed.contains(&u) {
                continue;
            }
            let ring = self.ring_of(u, cons);
            if ring.len() < 3 || !self.closed(&ring) || ring.iter().any(|x| placed.contains(x)) {
                continue;
            }
            let touching: Vec<&(crate::ids::ConstraintId, Vec<EntityId>)> = cons.iter().filter(|(_, us)| us.iter().any(|x| ring.contains(x))).collect();
            let broken: Vec<&&(crate::ids::ConstraintId, Vec<EntityId>)> = touching.iter().filter(|(c, _)| !holds[c]).collect();
            let [(cid, us)] = broken.as_slice() else { continue };
            if !us.iter().all(|x| ring.contains(x)) {
                continue;
            }
            let Some(ConstraintKind::Distance { a, b, value, .. }) = self.constraint(*cid).map(|k| k.kind.clone()) else { continue };
            let (Some(pa), Some(pb)) = (self.point(a), self.point(b)) else { continue };
            let sized = touching.iter().any(|(c, us)| *c != *cid && us.iter().all(|x| ring.contains(x)) && self.constraint(*c).is_some_and(|k| k.kind.is_dimension() || matches!(k.kind, ConstraintKind::Fix { .. })));
            // (Not the two ends of one curve: that's its length, fuzz s5.)
            let class = |p: EntityId| -> Vec<EntityId> { std::iter::once(p).chain(self.coincident_class(p)).collect() };
            let (ca, cb) = (class(a), class(b));
            let one_curve = ring.iter().filter_map(|x| self.entity(*x)).any(|e| {
                let r = e.point_refs();
                r.iter().any(|p| ca.contains(p)) && r.iter().any(|p| cb.contains(p))
            });
            let now = (pb - pa).length();
            if one_curve || sized || now < 1e-12 || value <= 0.0 || self.kind(a) != Some(EntityKind::Point) || self.kind(b) != Some(EntityKind::Point) {
                continue;
            }
            let k = value / now;
            let pts: BTreeSet<EntityId> = ring.iter().filter_map(|x| self.entity(*x)).flat_map(|e| e.point_refs()).collect();
            for p in pts {
                if let Some(x) = self.point(p) {
                    let _ = self.set_point(p, pa + (x - pa) * k);
                }
            }
            for x in &ring {
                if let Some(e) = self.entity_mut_silent(*x)
                    && let Geometry::Circle { radius, .. } = &mut e.geometry
                {
                    *radius *= k;
                }
            }
            placed.extend(ring.iter().copied());
            kept.extend(ring.iter().copied());
            let unheld = self.unheld_constraints(1e-9);
            for (c, _) in cons {
                holds.insert(*c, !unheld.contains(c));
            }
        }
        for &u in comp {
            if placed.contains(&u) {
                continue;
            }
            if let Some(ring) = self.grow_slot(u, cons, &holds) {
                placed.extend(ring.iter().copied());
                kept.extend(ring.iter().copied());
                let unheld = self.unheld_constraints(1e-9);
                for (c, _) in cons {
                    holds.insert(*c, !unheld.contains(c));
                }
            }
        }
        for &u in comp {
            if placed.contains(&u) {
                continue;
            }
            if let Some(ring) = self.turn_loop_whole(u, cons, &holds, &placed).or_else(|| self.place_quad(u, cons, &holds, &placed)) {
                placed.extend(ring.iter().copied());
                kept.extend(ring.iter().copied());
                let unheld = self.unheld_constraints(1e-9);
                for (c, _) in cons {
                    holds.insert(*c, !unheld.contains(c));
                }
            }
        }
        let (mut followed, mut taken_along): (BTreeSet<EntityId>, BTreeSet<EntityId>) = Default::default();
        while placed.len() < comp.len() {
            // Next: a unit with a constraint to placed units (or of its own)
            // that doesn't hold, the one with most of them; with none, a
            // unit of a constraint that doesn't hold (the member it keeps
            // first); with none at all, everything left stays.
            // (An own Horizontal / Vertical reads unheld when an end's
            // Coincident partner moved, through the solver's aliasing: not a
            // reason of its own, fuzz s343; a shared point moved is one.)
            let own_relation = |c: crate::ids::ConstraintId, us: &[EntityId]| us.len() == 1 && self.constraint(c).is_some_and(|k| !k.kind.is_dimension()) && self.aliased(c);
            let pending = |u: EntityId| cons.iter().filter(|(c, us)| us.contains(&u) && us.iter().all(|x| *x == u || placed.contains(x)) && !holds[c] && !own_relation(*c, us)).count();
            let open: Vec<EntityId> = comp.iter().copied().filter(|u| !placed.contains(u)).collect();
            // Then the unit most joined (shared points, its own
            // constraints; relations to others don't count: probe t4, a
            // rectangle side Perpendicular to a separate line isn't first).
            let joined = |u: EntityId| cons.iter().filter(|(c, us)| us.contains(&u) && (us.len() == 1 || self.connective(*c))).count();
            let adjacent = |u: EntityId| usize::from(anchored.contains(&u) && cons.iter().any(|(c, us)| us.contains(&u) && self.connective(*c) && us.iter().any(|x| placed.contains(x))));
            // In a loop placed round from its anchor, a curve whose Equal
            // partner's dimension resizes it is pending too.
            let chained_change = |u: EntityId| usize::from(anchored.contains(&u) && self.chained_size(u, cons).is_some_and(|k| (k.value().unwrap_or(0.0) - self.size(u)).abs() > 1e-9));
            // A construction line with a new Length of its own goes first:
            // the profile hangs on it (live fuzz s811: a lever's centre
            // distance keeps its start, the small arc's centre comes in
            // before that arc is placed).
            let skeleton = |u: EntityId| {
                usize::from(self.entity(u).is_some_and(|e| e.construction && e.kind() == EntityKind::Line) && cons.iter().any(|(c, us)| us.as_slice() == [u] && !holds[c] && matches!(self.constraint(*c).map(|k| &k.kind), Some(ConstraintKind::Length { .. }))))
            };
            // Then the arcs and circles centred on a placed one's ends.
            let on_skeleton = |u: EntityId| {
                let centre = self.entity(u).filter(|e| matches!(e.kind(), EntityKind::Arc | EntityKind::Circle)).and_then(|e| e.center());
                usize::from(centre.is_some_and(|c| {
                    placed.iter().filter(|x| self.entity(**x).is_some_and(|e| e.construction && e.kind() == EntityKind::Line)).filter_map(|x| self.endpoints(*x)).any(|(a, b)| [a, b].iter().any(|p| *p == c || self.coincident_class(c).contains(p)))
                }))
            };
            // On a tie, a line with a new Length of its own before a curve
            // (live probes 17 v3: an L-bracket's thinner foot comes down
            // before its rounded inner corner grows).
            let own_change = |u: EntityId, radius: bool| cons.iter().any(|(c, us)| us.as_slice() == [u] && !holds[c] && matches!((radius, self.constraint(*c).map(|k| &k.kind)), (false, Some(ConstraintKind::Length { .. })) | (true, Some(ConstraintKind::Radius { .. } | ConstraintKind::Diameter { .. }))));
            let joined_to = |u: EntityId| -> Vec<EntityId> { cons.iter().filter(|(c, us)| us.contains(&u) && self.connective(*c)).flat_map(|(_, us)| us.iter().copied()).filter(|x| *x != u).collect() };
            let resized_line = |u: EntityId| {
                usize::from(self.kind(u) == Some(EntityKind::Line) && own_change(u, false) && joined_to(u).into_iter().filter(|n| self.kind(*n) == Some(EntityKind::Line)).any(|n| joined_to(n).into_iter().any(|a| a != u && matches!(self.kind(a), Some(EntityKind::Arc)) && own_change(a, true))))
            };
            let rank = |u: EntityId| (pending(u) + chained_change(u) + 100 * skeleton(u) + 50 * on_skeleton(u), adjacent(u), resized_line(u), joined(u));
            let best = open.iter().map(|u| rank(*u)).max().unwrap();
            // First, a relation between units that doesn't hold, none of
            // them placed: the member it keeps stays as it is (if its own
            // constraints hold), so the others come to it (fuzz s8: the
            // dimensioned circle of a concentric pair moves onto the other).
            let own_hold = |u: EntityId| cons.iter().filter(|(_, us)| us.as_slice() == [u]).all(|(c, _)| holds[c]);
            let keep = cons.iter().filter(|(c, us)| us.len() >= 2 && !holds[c] && !(self.connective(*c) && self.aliased(*c)) && !us.iter().any(|x| placed.contains(x)) && !self.chained_to_change(*c, cons, &holds)).find_map(|(c, us)| {
                let k = self.kept_first_in(us, cons, Some(*c));
                let resized = anchored.contains(&k) && self.chained_size(k, cons).is_some_and(|x| (x.value().unwrap_or(0.0) - self.size(k)).abs() > 1e-9);
                // Not one with a relation to placed geometry that doesn't
                // hold (fuzz s218: a side whose end must come onto a kept
                // line can't stay; the pass then closes, s215 / s219 nearer
                // live too).
                let tied = cons.iter().any(|(x, xs)| xs.len() >= 2 && xs.contains(&k) && !holds[x] && xs.iter().any(|y| *y != k && placed.contains(y)));
                // Nor one joined to a line whose own Length changes: that
                // change carries it first (live fuzz s892: a Z's narrower
                // flange keeps its outer end and takes the web along, the
                // web's new thickness after).
                let carried = matches!(self.constraint(*c).map(|o| &o.kind), Some(ConstraintKind::Distance { .. }))
                    && cons.iter().filter(|(x, xs)| xs.contains(&k) && xs.len() >= 2 && self.connective(*x)).flat_map(|(_, xs)| xs.iter().copied()).filter(|y| *y != k).any(|y| {
                        self.kind(y) == Some(EntityKind::Line) && cons.iter().any(|(x, xs)| xs.as_slice() == [y] && !holds[x] && matches!(self.constraint(*x).map(|o| &o.kind), Some(ConstraintKind::Length { .. })))
                    });
                (own_hold(k) && !resized && !tied && !carried && self.class_keeps(*c, k, cons) && self.direction_agrees(k, cons)).then_some(k)
            });
            // An arc or circle so kept whose Equal chain gives it a new size
            // keeps the end it shares with a neighbour instead: that
            // neighbour stays and the arc is placed next, from it (live
            // fuzz s303 / s354: a slot with a new radius and a new centre
            // distance keeps its free top line and its left arc's centre x).
            let mut forced = None;
            let mut stays = None;
            if let Some(k) = keep {
                let round = matches!(self.kind(k), Some(EntityKind::Arc | EntityKind::Circle));
                let grows = round && self.chained_size(k, cons).is_some_and(|x| (x.value().unwrap_or(0.0) - self.size(k)).abs() > 1e-9);
                let neighbours: BTreeSet<EntityId> = cons.iter().filter(|(c, us)| us.contains(&k) && self.connective(*c)).flat_map(|(_, us)| us.iter().copied()).filter(|x| *x != k && !placed.contains(x)).collect();
                match grows.then(|| self.lower_shared(k, &neighbours)).flatten() {
                    Some((v, _)) => {
                        stays = Some(v);
                        forced = Some(k);
                    }
                    None => {
                        placed.insert(k);
                        kept.insert(k);
                        continue;
                    }
                }
            }
            // A Concentric's kept circle with a new size of its own is placed
            // next (its centre stays), the other comes onto it (live fuzz
            // s386 / s400: washers, the circle at larger coordinates moves).
            // (A pair tied to nothing else: s213's circles, with a distance
            // to a slot, go the loops' way.)
            let alone = |us: &[EntityId]| cons.iter().all(|(_, xs)| xs.iter().all(|x| us.contains(x)) || !xs.iter().any(|x| us.contains(x)));
            let concentric_first = cons.iter().filter(|(c, us)| us.len() == 2 && !holds[c] && !us.iter().any(|x| placed.contains(x)) && alone(us) && matches!(self.constraint(*c).map(|k| &k.kind), Some(ConstraintKind::Concentric { .. }))).find_map(|(c, us)| {
                let k = self.kept_first_in(us, cons, Some(*c));
                (!own_hold(k)).then_some(k)
            });
            // Of several lines with new Lengths of their own, the lowest first where it stands on a line that can stay as it is
            // (live2 train-madeup: an upright grows from its foot and carries a level line up before that one grows; six1:
            // a rectangle's bottom resizes with its top, so the side doesn't stand on it), unless placed geometry already
            // pulls one along.
            let pulled = |u: EntityId| cons.iter().any(|(c, us)| us.len() > 1 && us.contains(&u) && !holds[c] && us.iter().all(|x| *x == u || placed.contains(x)));
            let lowest_resized = if best.0 == 0 || open.iter().any(|u| pulled(*u)) {
                None
            } else {
                let ends = |u: EntityId| self.endpoints(u).and_then(|(a, b)| self.point(a).zip(self.point(b)));
                let foot = |(a, b): (DVec2, DVec2)| if (a.y - b.y).abs() <= 1e-9 { (a.y, a.x.min(b.x)) } else if a.y < b.y { (a.y, a.x) } else { (b.y, b.x) };
                let as_good = |u: EntityId| { let r = rank(u); (r.0, r.1, r.2) == (best.0, best.1, best.2) };
                let own: Vec<(EntityId, (f64, f64))> = open.iter().copied().filter(|u| as_good(*u) && self.kind(*u) == Some(EntityKind::Line) && own_change(*u, false)).filter_map(|u| Some((u, foot(ends(u)?)))).collect();
                let lowest = own.iter().min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal)).map(|(u, _)| *u);
                let stands = |u: EntityId| {
                    let Some((a, b)) = self.endpoints(u) else { return false };
                    let Some((pa, pb)) = self.point(a).zip(self.point(b)) else { return false };
                    let v = if (pa.y - pb.y).abs() <= 1e-9 { if pa.x < pb.x { a } else { b } } else if pa.y < pb.y { a } else { b };
                    let at: Vec<EntityId> = std::iter::once(v).chain(self.coincident_with(v)).collect();
                    let opts = SolveOptions { analyze: false, constructive: false, ..Default::default() };
                    open.iter().copied().filter(|w| *w != u && self.kind(*w) == Some(EntityKind::Line) && self.endpoints(*w).is_some_and(|(s, e)| at.contains(&s) || at.contains(&e))).any(|w| {
                        let held: BTreeSet<EntityId> = placed.iter().copied().chain([w]).collect();
                        self.sub_sketch(comp, cons, &|_| true, &held).is_some_and(|mut sub| sub.solve_trial(&opts))
                    })
                };
                lowest.filter(|u| own.len() > 1 && self.direction_bound(*u) && stands(*u))
            };
            let u = if let Some(k) = forced {
                k
            } else if let Some(k) = concentric_first {
                k
            } else if let Some(k) = lowest_resized {
                k
            } else if best.0 > 0 {
                // Ties: the member a relation keeps, else the lower one
                // (probe t4: a rectangle's bottom before its right side).
                let tied: Vec<EntityId> = open.iter().copied().filter(|u| rank(*u) == best).collect();
                // One joined to placed geometry before one that isn't (live
                // fuzz s11: the quad's side at the kept side's corner grows
                // to its Equal before the side Equal to the triangle).
                let touching: Vec<EntityId> = tied.iter().copied().filter(|u| cons.iter().any(|(c, us)| us.contains(u) && self.connective(*c) && us.iter().any(|x| placed.contains(x)))).collect();
                let tied = if !touching.is_empty() && touching.len() < tied.len() { touching } else { tied };
                // One whose own size changes before one only carried (live
                // fuzz s556: a rounded-corner rectangle's new height goes up
                // from the bottom before the right side is carried out).
                let resizing: Vec<EntityId> = tied.iter().copied().filter(|u| cons.iter().any(|(c, us)| us.as_slice() == [*u] && !holds[c] && matches!(self.constraint(*c).map(|k| &k.kind), Some(ConstraintKind::Length { .. } | ConstraintKind::Radius { .. } | ConstraintKind::Diameter { .. })))).collect();
                let tied = if !resizing.is_empty() && resizing.len() < tied.len() { resizing } else { tied };
                // With nothing placed yet, one standing on a fixed point, the Origin, before one held by nothing (live2
                // hm1230-sk-wildq: an outline's upright, further left, was placed first and then taken along).
                let standing: Vec<EntityId> = if placed.is_empty() { tied.iter().copied().filter(|u| self.endpoints(*u).is_some_and(|(a, b)| self.on_fixed(a) || self.on_fixed(b))).collect() } else { Vec::new() };
                let tied = if !standing.is_empty() && standing.len() < tied.len() { standing } else { tied };
                // One that can be placed keeping its whole shape goes first
                // (fuzz s336: an L-bracket's riser shifts whole before the
                // inner side, which then shortens).
                let whole: Vec<EntityId> = if tied.len() > 1 { tied.iter().copied().filter(|u| self.can_keep_shape(*u, &placed, cons, unit_of)).collect() } else { Vec::new() };
                let pick: Vec<EntityId> = if !whole.is_empty() && whole.len() < tied.len() { whole } else { tied };
                // Then the one placed geometry pulls furthest (fuzz s343: an
                // L-bracket's riser, its top carried 23 mm out, before the
                // inner side its short leg lifts 0.08 mm).
                let pull = |u: EntityId| self.pulled_by(u, &placed, unit_of);
                let far = pick.iter().map(|u| pull(*u)).fold(0.0, f64::max);
                let pick: Vec<EntityId> = if far > 1e-9 && pick.len() > 1 { pick.iter().copied().filter(|u| (pull(*u) - far).abs() <= 1e-9).collect() } else { pick };
                self.kept_first(&pick, cons)
            } else {
                let broken: Vec<EntityId> = open.iter().copied().filter(|u| cons.iter().any(|(c, us)| us.contains(u) && !holds[c])).collect();
                if broken.is_empty() {
                    break;
                }
                // The relation's own rule picks, not the constraint count
                // (probe p8: the dimensioned circle of a concentric pair
                // still moves onto the lower one).
                self.kept_first(&broken, cons)
            };
            if let Some(v) = stays {
                placed.insert(v);
                kept.insert(v);
            }
            if followed.insert(u) && let Some(along) = self.follow_its_point(&orig, u, &placed, cons) {
                taken_along.extend(along);
                let unheld = self.unheld_constraints(1e-9);
                for (c, _) in cons {
                    holds.insert(*c, !unheld.contains(c));
                }
                continue;
            }
            let before: HashMap<EntityId, DVec2> = self.entity(u).map(|e| e.point_refs()).into_iter().flatten().filter_map(|p| self.point(p).map(|q| (p, q))).collect();
            if taken_along.contains(&u) && self.chained_size(u, cons).is_none() && self.end_slides(u, &placed, cons, unit_of) {
                placed.insert(u);
                let unheld = self.unheld_constraints(1e-9);
                for (c, _) in cons {
                    holds.insert(*c, !unheld.contains(c));
                }
                continue;
            }
            let carried_at = self.carry_onto_placed(u, &placed, unit_of);
            // A line moved at its end keeps its start and turns (live as a
            // line's (start, direction, length): probes 5 u8, fuzz s8); one
            // moved at its start is carried whole first.
            let end_carried = self.kind(u) == Some(EntityKind::Line) && carried_at.is_some() && self.endpoints(u).map(|(_, e)| e) == carried_at;
            // Turned onto a Perpendicular to a placed line: about the two
            // lines' intersection (live probes 5 u4–u6, u8: even off the
            // segment, its length kept); a line's least change then starts
            // there.
            let mut start = before.clone();
            if let Some(turned) = self.turn_perpendicular(u, &placed, cons, &holds) {
                start = turned;
            }
            // Neighbours joined to u (a shared point, a tangency) hanging on
            // u alone follow it; the others are held. Relations to unplaced
            // units (Equal, Parallel, …) wait for those units (fuzz s10: an
            // Equal to the next line didn't hold the line being dimensioned;
            // that line follows the Equal when its turn comes).
            let neighbours: BTreeSet<EntityId> = cons.iter().filter(|(c, us)| us.contains(&u) && self.connective(*c)).flat_map(|(_, us)| us.iter().copied()).filter(|x| *x != u && !placed.contains(x)).collect();
            let held: BTreeSet<EntityId> = neighbours.iter().copied().filter(|v| cons.iter().any(|(_, us)| us.contains(v) && !us.contains(&u))).collect();
            // (The first line placed stands on its end at a fixed point, the Origin, whichever end that is: an L profile left
            // of it, live2 hm1226-lprof-lieneg.)
            let based = self.endpoints(u).filter(|_| placed.is_empty()).and_then(|(s0, s1)| [s0, s1].into_iter().find(|p| self.on_fixed(*p)));
            // (Else a line standing free on an arc keeps the arc: its free end takes the change, live2 hm1228-sk-slotbreak3.)
            let on_arc = if placed.is_empty() && held.is_empty() { self.end_on_an_arc(u, &neighbours) } else { None };
            // (One lying apart keeps the end another curve is dimensioned from: live2 hm1229-dim-behindpp.)
            let measured = if placed.is_empty() && neighbours.is_empty() { self.end_dimensioned_from(u, cons) } else { None };
            let anchor = if end_carried { self.endpoints(u).map(|(s0, _)| s0) } else { based.or(on_arc).or(measured).or_else(|| self.anchor(u)) };
            let mut done = None;
            // Least change in its own terms: its length and direction kept,
            // then its length only (Parallel turns it, probe p11), then
            // neither; tied neighbours held first, released after (fuzz s5:
            // a side carried by a distance translates, it doesn't tilt).
            // An arc or circle may keep the end it shares with one held
            // neighbour (`lower_shared`; live probes 5 u1 / u3: a slot arc's
            // new radius keeps the bottom line, the top comes down).
            let chained = self.chained_size(u, cons);
            let round = matches!(self.kind(u), Some(EntityKind::Arc | EntityKind::Circle));
            // Not a neighbouring arc held by nothing but its own size, nor such a line on an arc's one joined end: that one
            // moves along whole, u keeps its centre (live2 hm1228-sk-slotorder: 32.5 typed on an arc joined to one of 30;
            // -slotturnsized: 15 typed on an arc on from a line of 20).
            let held = if round { held.into_iter().filter(|v| !self.only_sized(*v, u, cons)).collect() } else { held };
            let lower_held = if round { self.lower_shared(u, &held) } else { None };
            // (neighbours held: 0 none, 1 all, 2 the lower one, 3 lines
            // sliding: each keeps its far end and direction, the end it
            // shares with u slides along it; shape)
            // A line carried at its end that its Equal chain resizes keeps
            // its direction, its free start taking the change (live fuzz
            // s11: the quad's side follows its moved corner whole and grows
            // to the triangle's side).
            let resized = chained.as_ref().is_some_and(|k| (k.value().unwrap_or(0.0) - self.size(u)).abs() > 1e-9);
            // An arc between two H / V lines (a rectangle's rounded corner)
            // slides them before it's moved whole (live fuzz s547: a new
            // radius keeps both straight sides).
            let hv = |x: EntityId| self.kind(x) == Some(EntityKind::Line) && cons.iter().any(|(c, us)| us.as_slice() == [x] && matches!(self.constraint(*c).map(|k| &k.kind), Some(ConstraintKind::Horizontal { b: None, .. } | ConstraintKind::Vertical { b: None, .. })));
            let lines_beside: BTreeSet<EntityId> = cons.iter().filter(|(c, us)| us.contains(&u) && self.connective(*c)).flat_map(|(_, us)| us.iter().copied()).filter(|x| *x != u).collect();
            let corner = round && lines_beside.len() == 2 && lines_beside.iter().all(|x| hv(*x));
            let joined_both_ends = self.endpoints(u).is_some_and(|(a, b)| !self.coincident_class(a).is_empty() && !self.coincident_class(b).is_empty());
            // An H / V line joined to a line a changed line-to-line Distance moved, its H / V chain leading on to
            // the Distance's other line, is carried whole: the chain's line on that other line takes the change
            // (live qa hobbyist-1125 phone stand: a thinner base takes the lip down whole, its outer side shortens).
            let carried_between = hv(u) && {
                let class = |q: EntityId| {
                    let mut v = self.coincident_class(q);
                    v.push(q);
                    v
                };
                let next = |x: EntityId, q: EntityId| {
                    let mut v: Vec<EntityId> = class(q).into_iter().filter_map(|r| unit_of.get(&r).copied()).filter(|y| *y != x).collect();
                    v.sort_unstable();
                    v.dedup();
                    (v.len() == 1).then(|| v[0])
                };
                let far = |y: EntityId, q: EntityId| self.endpoints(y).and_then(|(a, b)| if class(a).contains(&q) { Some(b) } else if class(b).contains(&q) { Some(a) } else { None });
                let moved = |y: EntityId| self.endpoints(y).is_some_and(|(a, b)| [a, b].iter().any(|p| matches!((orig.point(*p), self.point(*p)), (Some(x), Some(z)) if (x - z).length() > 1e-9)));
                let was_unheld = orig.unheld_constraints(1e-9);
                let pairs: Vec<(EntityId, EntityId)> = cons
                    .iter()
                    .filter(|(c, _)| was_unheld.contains(c))
                    .filter_map(|(c, _)| match self.constraint(*c).map(|k| &k.kind) {
                        Some(ConstraintKind::Distance { a, b, .. }) if self.kind(*a) == Some(EntityKind::Line) && self.kind(*b) == Some(EntityKind::Line) => Some((*a, *b)),
                        _ => None,
                    })
                    .collect();
                // From u out through its end q over H / V lines: the first other unit and the lines passed on the way.
                let walk = |q: EntityId, stop: [EntityId; 2]| {
                    let (mut cur, mut at, mut n) = (u, q, 0);
                    for _ in 0..64 {
                        let y = next(cur, at)?;
                        if stop.contains(&y) || !hv(y) {
                            return Some((y, n));
                        }
                        at = far(y, at)?;
                        cur = y;
                        n += 1;
                    }
                    None
                };
                self.endpoints(u).is_some_and(|(s0, s1)| {
                    pairs.iter().any(|&(a, b)| {
                        let ends = [walk(s0, [a, b]), walk(s1, [a, b])];
                        [(a, b), (b, a)].iter().any(|&(m, k)| moved(m) && placed.contains(&m) && ends.contains(&Some((m, 0))) && ends.iter().any(|e| matches!(e, Some((x, n)) if *x == k && *n >= 1)))
                    })
                })
            };
            // An L profile's inner upright, moved at one end by a changed height: whole, the step with it, when it is left of
            // the upright beyond the step, which then takes the change; right of it, it takes it itself (live2
            // hm1226-lprof-low, -mid19, -mid21, -high, -lowrev, -mir, -neg). Lying, a changed width: its level lines the
            // same, the one further left whole (-lieslow, -lieshigh, -lierev, -liemir, -lieneg).
            // (A line drawn square to a level or upright one is Perpendicular to it instead: -lowrev, -lieneg.)
            let straight = |x: EntityId| hv(x) || cons.iter().any(|(c, us)| {
                us.len() == 2 && us.contains(&x) && us.iter().any(|y| *y != x && hv(*y))
                    && matches!(self.constraint(*c).map(|k| &k.kind), Some(ConstraintKind::Perpendicular { .. } | ConstraintKind::Parallel { .. }))
            });
            let on_left: Option<bool> = if !straight(u) { None } else {
                let sized = |x: EntityId| cons.iter().any(|(c, us)| us.contains(&x) && matches!(self.constraint(*c).map(|k| &k.kind), Some(ConstraintKind::Length { .. } | ConstraintKind::Distance { .. } | ConstraintKind::Equal { .. })));
                let beyond = |x: EntityId, q: EntityId| {
                    let mut class = self.coincident_class(q);
                    class.push(q);
                    let mut on: Vec<EntityId> = class.iter().filter_map(|r| unit_of.get(r).copied()).filter(|y| *y != x).collect();
                    on.sort_unstable();
                    on.dedup();
                    let &[y] = &on[..] else { return None };
                    let (a, b) = self.endpoints(y).filter(|_| straight(y) && !sized(y) && !placed.contains(&y))?;
                    Some((y, if class.contains(&a) { b } else { a }))
                };
                // (Whether it is level, and how far left it reaches.)
                let side_at = |x: EntityId| match self.curve(x) {
                    Some(crate::geom::Curve2::Line { a, b }) if (b.x - a.x).abs() < 1e-9 && (b.y - a.y).abs() > 1e-12 => Some((false, a.x)),
                    Some(crate::geom::Curve2::Line { a, b }) if (b.y - a.y).abs() < 1e-9 && (b.x - a.x).abs() > 1e-12 => Some((true, a.x.min(b.x))),
                    _ => None,
                };
                let ends = self.endpoints(u).filter(|_| !sized(u)).map(|(s0, s1)| [s0, s1]);
                ends.into_iter().flatten().filter_map(|q| beyond(u, q)).filter_map(|(step, q)| beyond(step, q)).find_map(|(w, _)| {
                    let (mine, other) = side_at(u).zip(side_at(w)).filter(|(m, o)| m.0 == o.0 && (m.1 - o.1).abs() > 1e-9)?;
                    Some(mine.1 < other.1)
                })
            };
            let (left_side, right_side) = (on_left == Some(true), on_left == Some(false));
            let loose_end = hv(u) && chained.is_none() && self.loose_end_stays(u, &before, cons);
            let ladder: &[(u8, u8)] = if loose_end {
                &[(1, 1), (0, 1), (1, 3), (0, 3), (1, 2), (1, 0), (0, 2), (0, 0)]
            } else if corner {
                &[(1, 3), (3, 1), (0, 3), (1, 2), (1, 1), (1, 0), (2, 1), (2, 0), (0, 2), (0, 1), (0, 0)]
            } else if end_carried && resized {
                &[(1, 1), (0, 1), (1, 2), (1, 0), (0, 2), (0, 0)]
            } else if lower_held.is_some() {
                &[(1, 3), (0, 3), (1, 2), (1, 1), (1, 0), (2, 1), (2, 0), (0, 2), (0, 1), (3, 1), (0, 0)]
            } else if hv(u) && chained.is_none() && joined_both_ends && !carried_between && !left_side && !cons.iter().any(|(c, us)| us.as_slice() == [u] && matches!(self.constraint(*c).map(|k| &k.kind), Some(ConstraintKind::Length { .. }))) {
                // An H / V line joined at both ends with no size of its own
                // takes the change, its neighbours staying (live fuzz s622:
                // a T's thinner flange keeps the other underside's level).
                &[(1, 3), (1, 1), (0, 3), (1, 2), (1, 0), (4, 0), (0, 2), (0, 1), (3, 1), (0, 0)]
            } else {
                &[(1, 3), (0, 3), (1, 2), (1, 1), (1, 0), (4, 0), (0, 2), (0, 1), (3, 1), (0, 0)]
            };
            // The lines that slide: the held neighbours, and placed ones
            // joined to u that no Length fixes (live fuzz s548: a rounded
            // corner's new radius shortens the side placed before it).
            let placed_lines: Vec<EntityId> = cons.iter().filter(|(c, us)| us.contains(&u) && self.connective(*c)).flat_map(|(_, us)| us.iter().copied()).filter(|x| *x != u && placed.contains(x) && self.kind(*x) == Some(EntityKind::Line) && !cons.iter().any(|(c, xs)| xs.as_slice() == [*x] && matches!(self.constraint(*c).map(|k| &k.kind), Some(ConstraintKind::Length { .. })))).collect::<BTreeSet<_>>().into_iter().collect();
            let sliding: Vec<EntityId> = held.iter().copied().chain(placed_lines.iter().copied()).collect();
            // Each sliding line's end away from u (none: no slide).
            let far_ends: Option<Vec<(EntityId, EntityId)>> = sliding.iter().map(|n| {
                let (s0, e0) = self.endpoints(*n).filter(|_| self.kind(*n) == Some(EntityKind::Line))?;
                let mine = self.entity(u).map(|e| e.point_refs()).unwrap_or_default();
                let near = |p: EntityId| mine.contains(&p) || self.coincident_class(p).iter().any(|q| mine.contains(q));
                match (near(s0), near(e0)) {
                    (true, false) => Some((*n, e0)),
                    (false, true) => Some((*n, s0)),
                    _ => None,
                }
            }).collect();
            let mut slid: Vec<EntityId> = Vec::new();
            // Slid on a rail (their far end on a resizing partner): moved,
            // not placed: the partner places them.
            let mut rails: Vec<EntityId> = Vec::new();
            // (4: an Equal partner joined to u comes along, the other
            // neighbours held: live fuzz s555, an isosceles triangle's new leg
            // length keeps the base, the apex goes straight up.)
            let partners: Vec<EntityId> = held.iter().copied().filter(|x| cons.iter().any(|(c, us)| us.len() == 2 && us.contains(&u) && us.contains(x) && matches!(self.constraint(*c).map(|k| &k.kind), Some(ConstraintKind::Equal { .. })))).collect();
            // Only a change of its own size slides (live fuzz s465: a 45°
            // chamfer's new length; s466 / s489: a parallelogram side with
            // a new angle turns about its start instead).
            let size_dim = |c: crate::ids::ConstraintId| matches!(self.constraint(c).map(|k| &k.kind), Some(ConstraintKind::Length { .. } | ConstraintKind::Radius { .. } | ConstraintKind::Diameter { .. }));
            let unheld_mine: Vec<&(crate::ids::ConstraintId, Vec<EntityId>)> = cons.iter().filter(|(c, us)| us.contains(&u) && !holds[c]).collect();
            // (A joint to a sliding line may read broken: the slide closes it.)
            let own_size_only = unheld_mine.iter().any(|(c, us)| us.as_slice() == [u] && size_dim(*c))
                && unheld_mine.iter().all(|(c, us)| (us.as_slice() == [u] && size_dim(*c)) || (self.connective(*c) && us.iter().any(|x| placed_lines.contains(x))));
            // (A Concentric's kept circle doesn't hold the other: it comes.)
            // Two such lines meeting, each pulled by placed geometry, are
            // placed together (live fuzz s633: a stepped shaft's step and
            // shoulder both follow their resized neighbours, their corner
            // where those put it).
            let absorbs = |x: EntityId| hv(x) && self.chained_size(x, cons).is_none() && self.endpoints(x).is_some_and(|(a, b)| !self.coincident_class(a).is_empty() && !self.coincident_class(b).is_empty()) && !cons.iter().any(|(c, us)| us.as_slice() == [x] && matches!(self.constraint(*c).map(|k| &k.kind), Some(ConstraintKind::Length { .. })));
            let pulled = |x: EntityId| cons.iter().any(|(c, us)| us.contains(&x) && us.len() > 1 && self.connective(*c) && us.iter().all(|y| *y == x || placed.contains(y)) && !holds[c]);
            let paired = absorbs(u) && pulled(u) && lines_beside.iter().any(|x| !placed.contains(x) && absorbs(*x) && pulled(*x));
            'attempts: for &(hold, shape) in ladder.iter().filter(|(h, _)| (concentric_first.is_none() || *h == 0) && !paired) {
                let hold_neighbours = hold == 1;
                let slide = hold == 3;
                let pair = hold == 4;
                if pair && (partners.is_empty() || !held.iter().any(|x| !partners.contains(x) && cons.iter().any(|(_, us)| us.as_slice() == [*x])) || !cons.iter().any(|(c, us)| us.as_slice() == [u] && !holds[c] && size_dim(*c))) {
                    continue;
                }
                if slide && (sliding.is_empty() || far_ends.is_none() || !own_size_only) {
                    continue;
                }
                let mut fixed = placed.clone();
                if slide {
                    fixed.retain(|x| !placed_lines.contains(x));
                }
                if hold_neighbours {
                    fixed.extend(held.iter().copied());
                }
                if pair {
                    fixed.extend(held.iter().copied().filter(|x| !partners.contains(x)));
                }
                if hold == 2 {
                    fixed.extend(lower_held.map(|(v, _)| v));
                }
                let mut with = fixed.clone();
                with.insert(u);
                if slide {
                    with.extend(sliding.iter().copied());
                }
                if pair {
                    with.extend(partners.iter().copied());
                }
                let keep = |c: crate::ids::ConstraintId, us: &[EntityId]| {
                    us.iter().all(|x| with.contains(x))
                        && if pair { us.iter().any(|x| *x == u || partners.contains(x)) } else { us.contains(&u) && (us.iter().all(|x| *x == u || placed.contains(x)) || self.connective(c)) }
                };
                let Some(mut sub) = self.sub_sketch_by(cons, &keep, &fixed) else { return false };
                if shape == 3 && !carried_between && (right_side || end_carried && !left_side) {
                    continue;
                }
                // An Equal partner of a dimension that changes takes its new
                // value as the size it keeps (fuzz s321: a filleted
                // rectangle's other corners grow with the dimensioned one).
                let keeps_size = shape == 3 || shape == 2;
                if keeps_size
                    && !match &chained {
                        Some(kind) => sub.add_constraint(kind.clone()).is_ok(),
                        None => orig.hold_size(&mut sub, u),
                    }
                {
                    continue;
                }
                if (shape == 3 || shape == 1) && !orig.hold_direction(&mut sub, u) {
                    continue;
                }
                // Carried whole when it keeps its shape; else a line's least
                // change from where it was (probe t1: a rectangle's top,
                // raised and stretched, keeps its far end's x).
                if shape < 3 && self.kind(u) == Some(EntityKind::Line) {
                    for (p, q) in &start {
                        let _ = sub.set_point(*p, *q);
                    }
                }
                let still = if hold == 2 { lower_held.map(|(_, q)| q) } else { anchor };
                let mut light = vec![u];
                if pair {
                    light.extend(partners.iter().copied());
                }
                let mut railed = Vec::new();
                if slide {
                    for &(n, far) in far_ends.iter().flatten() {
                        // (A far end joined to placed geometry is where that is.)
                        if let Some(q) = self.coincident_class(far).into_iter().find(|q| unit_of.get(q).is_some_and(|x| placed.contains(x))).and_then(|q| self.point(q)) {
                            let _ = sub.set_point(far, q);
                        }
                        // A far end on an unplaced Equal partner of u, which
                        // resizes too, keeps only its level: it slides along a
                        // fixed line (live fuzz s769: a rectangle's two rounded
                        // top corners grow, the top shrinks from both ends).
                        let partner_end = self.coincident_class(far).into_iter().any(|q| {
                            unit_of.get(&q).is_some_and(|x| *x != u && !placed.contains(x) && cons.iter().any(|(c, us)| us.len() == 2 && us.contains(x) && us.contains(&u) && matches!(self.constraint(*c).map(|k| &k.kind), Some(ConstraintKind::Equal { .. }))))
                        });
                        if partner_end {
                            railed.push(n);
                        }
                        let held_far = match (partner_end, sub.curve(n), sub.point(far)) {
                            (true, Some(crate::geom::Curve2::Line { a, b }), Some(q)) => {
                                let d = (b - a).normalize_or_zero();
                                let rail = sub.add_line(q - d, q + d);
                                let _ = sub.set_construction(rail, true);
                                sub.add_constraint(ConstraintKind::Fix { entity: rail }).is_ok() && sub.add_constraint(ConstraintKind::Coincident { a: far, b: rail }).is_ok()
                            }
                            _ => sub.add_constraint(ConstraintKind::Fix { entity: far }).is_ok(),
                        };
                        if !held_far || !orig.hold_direction(&mut sub, n) {
                            continue 'attempts;
                        }
                        light.push(n);
                    }
                }
                // A line whose ends mirror each other about an axis not
                // placed yet, the axis joined to other geometry, resizes about
                // it, held where it is (live fuzz s1043: a keyway narrows
                // about the shaft's axis, from the shaft's centre; a free
                // axis moves instead, s653 / s547).
                if let Some((s0, s1)) = self.endpoints(u).filter(|_| self.kind(u) == Some(EntityKind::Line)) {
                    let class = |p: EntityId| {
                        let mut v = self.coincident_class(p);
                        v.push(p);
                        v
                    };
                    let (c0, c1) = (class(s0), class(s1));
                    let axes: Vec<EntityId> = self
                        .constraints()
                        .filter_map(|c| match c.kind {
                            ConstraintKind::Symmetric { a, b, axis } if !placed.contains(&axis) && ((c0.contains(&a) && c1.contains(&b)) || (c0.contains(&b) && c1.contains(&a))) && self.endpoints(axis).is_some_and(|(p, q)| !self.coincident_class(p).is_empty() || !self.coincident_class(q).is_empty()) => Some(axis),
                            _ => None,
                        })
                        .collect();
                    for axis in axes {
                        let Some(crate::geom::Curve2::Line { a, b }) = self.curve(axis) else { continue };
                        let held_axis = sub.add_line(a, b);
                        let _ = sub.set_construction(held_axis, true);
                        let _ = sub.add_constraint(ConstraintKind::Fix { entity: held_axis });
                        let _ = sub.add_constraint(ConstraintKind::Symmetric { a: s0, b: s1, axis: held_axis });
                    }
                }
                // An arc placed before its neighbours, its ends on two parallel
                // unplaced lines of fixed direction that aren't tangent to it:
                // the ends slide along those lines (live fuzz s1057: a keyed
                // shaft's circle shrinks, its ends going down the keyway's
                // walls, the centre kept).
                if self.kind(u) == Some(EntityKind::Arc)
                    && let Some((s0, s1)) = self.endpoints(u)
                {
                    let tangent = |w: EntityId| self.constraints().any(|c| matches!(c.kind, ConstraintKind::Tangent { a, b, .. } if (a == u && b == w) || (a == w && b == u)));
                    let wall = |end: EntityId| {
                        self.coincident_class(end).into_iter().filter_map(|q| unit_of.get(&q).copied()).find(|x| *x != u && !placed.contains(x) && self.kind(*x) == Some(EntityKind::Line) && self.direction_bound(*x) && !tangent(*x))
                    };
                    let line = |w: Option<EntityId>| match w.and_then(|w| self.curve(w)) {
                        Some(crate::geom::Curve2::Line { a, b }) => Some((a, b)),
                        _ => None,
                    };
                    if let (Some((a0, b0)), Some((a1, b1))) = (line(wall(s0)), line(wall(s1)))
                        && (b0 - a0).normalize_or_zero().perp_dot((b1 - a1).normalize_or_zero()).abs() < 1e-9
                    {
                        for (end, (a, b)) in [(s0, (a0, b0)), (s1, (a1, b1))] {
                            let d = (b - a).normalize_or_zero();
                            let rail = sub.add_line(a - d, b + d);
                            let _ = sub.set_construction(rail, true);
                            let _ = sub.add_constraint(ConstraintKind::Fix { entity: rail });
                            let _ = sub.add_constraint(ConstraintKind::Coincident { a: end, b: rail });
                        }
                    }
                }
                let opts = SolveOptions { light, still: still.into_iter().collect(), analyze: false, constructive: false, ..Default::default() };
                let mut solved = sub.solve_trial(&opts);
                // A sized line whose moved end passed its other end comes along whole, it doesn't turn round (a
                // rectangle's side, its bottom moved up by more than its height: live2 hm1230-sk-dimsignvar).
                if shape < 3 && !slide && !pair && (chained.is_some() || self.own_length(u))
                    && let Some(whole) = self.moved_whole(&orig, &sub, u, solved, &opts)
                {
                    (sub, solved) = (whole, true);
                }
                // With its neighbours let go: only when each of them can
                // follow, stretching along itself or carried by a neighbour
                // that can (live fuzz s5: a rectangle's right side moves out
                // whole, the top stretches; s8: a triangle side tied to a
                // turned line turns too, its other end stays; probe t1: the
                // top doesn't move sideways, the left side couldn't follow).
                if hold == 0 && shape >= 1 && solved && !held.is_empty() && !self.neighbours_follow(&sub, u, &held, &before, &placed, cons) {
                    continue;
                }
                if solved {
                    done = Some(sub);
                    if slide {
                        slid = sliding.clone();
                        rails = railed;
                    }
                    if pair {
                        slid = partners.clone();
                    }
                    break 'attempts;
                }
            }
            // A loop one unit can't close: u with its unplaced neighbours
            // (placed geometry still fixed), then with its placed ones too;
            // the change is shared within the group.
            let mut group: Vec<EntityId> = std::iter::once(u).chain(slid).collect();
            if done.is_none() {
                let pin = self.lowest_point(cons.iter().filter(|(c, us)| us.contains(&u) && !holds[c]).filter_map(|(c, _)| self.constraint(*c)).flat_map(|c| c.kind.entities()));
                // An unplaced Equal partner stays out: it comes later, its
                // size from the group's (live fuzz s11: the triangle side
                // Equal to the quad's l7 closes the triangle; l7 is carried
                // by the quad's corner afterwards).
                let size_only = |c: crate::ids::ConstraintId, us: &[EntityId]| matches!(self.constraint(c).map(|k| &k.kind), Some(ConstraintKind::Equal { .. })) && us.iter().any(|x| *x != u && !placed.contains(x));
                let all_neighbours: Vec<EntityId> = cons.iter().filter(|(c, us)| us.contains(&u) && !size_only(*c, us)).flat_map(|(_, us)| us.iter().copied()).filter(|x| *x != u).collect();
                // Placed neighbours without constraints of their own go
                // before the rest (live fuzz s11: an equilateral triangle
                // keeps its dimensioned side and closes on the other two).
                let own = |x: EntityId| cons.iter().any(|(_, us)| us.as_slice() == [x]);
                // A closed loop tied to another loop's placed curve gives way
                // whole first, the other loop staying (live probes 10
                // r6-k26 / r6-k29: a rectangle comes onto the kept one by a
                // point on its top line, an Equal height and a distance),
                // unless the pass kept one of its curves as it was.
                let ring = self.ring_of(u, cons);
                let ring_first = all_neighbours.iter().any(|x| placed.contains(x) && !ring.contains(x)) && self.closed(&ring) && ring.iter().all(|x| !kept.contains(x));
                // (Last without those the pass kept, where one of them left its line: live2 chainarca, a free plate's base stays
                // while its height and a corner radius change.)
                for release in 0..5 {
                    if release == 4 && done.is_none() {
                        break;
                    }
                    if release == 1 && !ring_first {
                        continue;
                    }
                    let mut g: BTreeSet<EntityId> = if release == 1 {
                        ring.iter().copied().filter(|x| comp.contains(x)).collect()
                    } else {
                        all_neighbours.iter().copied().filter(|x| !placed.contains(x) || release == 3 || (release == 2 && !own(*x)) || (release == 4 && !kept.contains(x))).collect()
                    };
                    if (release == 1 || release == 2) && g.iter().all(|x| !placed.contains(x)) {
                        continue;
                    }
                    g.insert(u);
                    let fixed: BTreeSet<EntityId> = placed.iter().copied().filter(|x| !g.contains(x)).collect();
                    let mut with = fixed.clone();
                    with.extend(g.iter().copied());
                    let keep = |us: &[EntityId]| us.iter().any(|x| g.contains(x)) && us.iter().all(|x| with.contains(x));
                    let Some(mut sub) = self.sub_sketch(comp, cons, &keep, &fixed) else { return false };
                    // The change's lower point pinned, least change for the
                    // rest (live fuzz s104: a rectangle's diagonal scales it
                    // about its lower-left corner).
                    let still: Vec<EntityId> = match pin {
                        Some(p) => vec![p],
                        None => g.iter().filter_map(|x| self.anchor(*x)).collect(),
                    };
                    let opts = SolveOptions { light: g.iter().copied().collect(), still, analyze: false, constructive: false, ..Default::default() };
                    if sub.solve_trial(&opts) {
                        let left = release == 3 && g.iter().any(|x| kept.contains(x) && self.off_its_line(&sub, *x));
                        done = Some(sub);
                        group = g.into_iter().collect();
                        if !left {
                            break;
                        }
                    }
                }
            }
            let Some(mut sub) = done else {
                return false;
            };
            // A neighbour the solve moved that still fits where it was stays there (live fuzz s222: a second
            // outline tied to the slot only by Parallel / Perpendicular doesn't move).
            for &g in group.iter().filter(|g| **g != u) {
                let Some(e) = self.entity(g) else { continue };
                let refs: Vec<EntityId> = e.point_refs().into_iter().chain(std::iter::once(g)).collect();
                let solved: Vec<(EntityId, Geometry)> = refs.iter().filter_map(|p| Some((*p, sub.entity(*p)?.geometry.clone()))).collect();
                for p in &refs {
                    if let (Some(x), Some(s)) = (self.entity(*p).map(|x| x.geometry.clone()), sub.entity_mut_silent(*p)) {
                        s.geometry = x;
                    }
                }
                if !sub.unheld_constraints(1e-9).is_empty() {
                    for (p, x) in solved {
                        if let Some(s) = sub.entity_mut_silent(p) {
                            s.geometry = x;
                        }
                    }
                }
            }
            // The group's points (and a circle's radius) back.
            for &g in &group {
                let Some(e) = self.entity(g) else { return false };
                let points = e.point_refs();
                for p in points.iter().chain(std::iter::once(&g)) {
                    if let Some(x) = sub.entity(*p).map(|x| x.geometry.clone())
                        && let Some(mine) = self.entity_mut_silent(*p)
                    {
                        mine.geometry = x;
                    }
                }
                if !rails.contains(&g) {
                    placed.insert(g);
                }
            }
            self.shift_loops_for_distances(cons, &placed);
            let unheld = self.unheld_constraints(1e-9);
            for (c, _) in cons {
                holds.insert(*c, !unheld.contains(c));
            }
        }
        self.touch();
        true
    }

    /// Whether line `u` lies beside its place here in `solved` (one that only grows along itself doesn't).
    fn off_its_line(&self, solved: &Sketch, u: EntityId) -> bool {
        let Some((a, b)) = self.end_places(u).filter(|_| self.kind(u) == Some(EntityKind::Line)) else { return false };
        let along = (b - a).normalize_or_zero();
        solved.end_places(u).is_some_and(|(p, q)| [p, q].iter().any(|x| along.perp_dot(*x - a).abs() > 1e-9))
    }

    /// Whether constraint `c` only reads as not holding because a point of
    /// its curves has moved off a point it coincides with (the evaluation
    /// merges coincident points: fuzz s368, a Tangent next to a moved
    /// corner, isn't a reason to keep the arc as it is; a Perpendicular
    /// read that way still is, fuzz s238).
    fn aliased(&self, c: crate::ids::ConstraintId) -> bool {
        let Some(k) = self.constraint(c) else { return false };
        if matches!(k.kind, ConstraintKind::Coincident { .. }) {
            return false;
        }
        k.kind.entities().iter().flat_map(|e| {
            let mut v: Vec<EntityId> = self.entity(*e).map(|x| x.point_refs().into_iter().collect()).unwrap_or_default();
            v.push(*e);
            v
        }).any(|p| self.coincident_class(p).iter().any(|q| match (self.point(p), self.point(*q)) {
            (Some(a), Some(b)) => (a - b).length() > 1e-9,
            _ => false,
        }))
    }

    /// The points `p` coincides with, through chains of Coincidents (the
    /// solver merges them all: live fuzz s485, a diagonal's end on the top
    /// line's start on the moved side's end).
    pub(crate) fn coincident_class(&self, p: EntityId) -> Vec<EntityId> {
        let mut out = vec![p];
        let mut i = 0;
        while i < out.len() {
            for q in self.coincident_with(out[i]) {
                if !out.contains(&q) {
                    out.push(q);
                }
            }
            i += 1;
        }
        out.remove(0);
        out
    }

    /// Whether point `p` is a fixed point, the Origin say, or stands on one.
    fn on_fixed(&self, p: EntityId) -> bool {
        let mut class = self.coincident_class(p);
        class.push(p);
        self.constraints().any(|c| matches!(c.kind, ConstraintKind::Fix { entity } if class.contains(&entity)))
    }

    /// Whether the line `u`, its joined end moved along it (from `before`), keeps its other end: nothing else is there and
    /// the line has no size (live2 hm1231-sk-slotloop14, hm1231-sk-slotloopfix2).
    fn loose_end_stays(&self, u: EntityId, before: &HashMap<EntityId, DVec2>, cons: &[(crate::ids::ConstraintId, Vec<EntityId>)]) -> bool {
        let Some((a, b)) = self.endpoints(u) else { return false };
        let (joint, free) = match (self.coincident_class(a).is_empty(), self.coincident_class(b).is_empty()) {
            (false, true) => (a, b),
            (true, false) => (b, a),
            _ => return false,
        };
        let (Some(from), Some(to), Some(end)) = (before.get(&joint), self.point(joint), before.get(&free)) else { return false };
        let (moved, line) = (to - *from, *end - *from);
        let along = moved.length() > 1e-9 && moved.perp_dot(line).abs() <= 1e-9 * line.length() && moved.dot(line) < line.length_squared();
        let sized = |k: &ConstraintKind| matches!(k, ConstraintKind::Length { .. } | ConstraintKind::Distance { .. } | ConstraintKind::Equal { .. });
        along && !self.constraints().any(|c| c.kind.entities().contains(&free)) && !cons.iter().any(|(c, us)| us.contains(&u) && self.constraint(*c).is_some_and(|k| sized(&k.kind)))
    }

    /// How far a placed unit's shared point is from `u`'s (the move
    /// carrying `u` onto placed geometry would take).
    fn pulled_by(&self, u: EntityId, placed: &BTreeSet<EntityId>, unit_of: &HashMap<EntityId, EntityId>) -> f64 {
        let Some(own) = self.entity(u).map(|e| e.point_refs()) else { return 0.0 };
        let mut far: f64 = 0.0;
        for &p in own.iter() {
            for q in self.coincident_with(p) {
                if unit_of.get(&q).is_some_and(|x| placed.contains(x))
                    && let (Some(a), Some(b)) = (self.point(p), self.point(q))
                {
                    far = far.max((a - b).length());
                }
            }
        }
        far
    }

    /// Whether `u` could be placed now carried whole (its size and
    /// direction kept) with its neighbours able to follow.
    fn can_keep_shape(&self, u: EntityId, placed: &BTreeSet<EntityId>, cons: &[(crate::ids::ConstraintId, Vec<EntityId>)], unit_of: &HashMap<EntityId, EntityId>) -> bool {
        let mut probe = self.clone();
        let before: HashMap<EntityId, DVec2> = self.entity(u).map(|e| e.point_refs()).into_iter().flatten().filter_map(|p| self.point(p).map(|q| (p, q))).collect();
        probe.carry_onto_placed(u, placed, unit_of);
        let mut with = placed.clone();
        with.insert(u);
        let keep = |c: crate::ids::ConstraintId, us: &[EntityId]| us.contains(&u) && us.iter().all(|x| with.contains(x)) && (us.iter().all(|x| *x == u || placed.contains(x)) || probe.connective(c));
        let Some(mut sub) = probe.sub_sketch_by(cons, &keep, placed) else { return false };
        if !self.hold_size(&mut sub, u) || !self.hold_direction(&mut sub, u) {
            return false;
        }
        let opts = SolveOptions { light: vec![u], still: probe.anchor(u).into_iter().collect(), analyze: false, constructive: false, ..Default::default() };
        if !sub.solve_trial(&opts) {
            return false;
        }
        let neighbours: BTreeSet<EntityId> = cons.iter().filter(|(c, us)| us.contains(&u) && self.connective(*c)).flat_map(|(_, us)| us.iter().copied()).filter(|x| *x != u && !placed.contains(x)).collect();
        let held: BTreeSet<EntityId> = neighbours.iter().copied().filter(|v| cons.iter().any(|(_, us)| us.contains(v) && !us.contains(&u))).collect();
        probe.neighbours_follow(&sub, u, &held, &before, placed, cons)
    }

    /// Whether each unit of `held` sharing a point `u` moved (from `before`
    /// to `sub`) can follow it: the move runs along its line, or it can be
    /// carried across itself because each other unit at its other points is
    /// unplaced and runs along that part of the move.
    fn neighbours_follow(&self, sub: &Sketch, u: EntityId, held: &BTreeSet<EntityId>, before: &HashMap<EntityId, DVec2>, placed: &BTreeSet<EntityId>, cons: &[(crate::ids::ConstraintId, Vec<EntityId>)]) -> bool {
        let Some(own) = self.entity(u).map(|e| e.point_refs()) else { return false };
        let unit_of_placed = |r: EntityId| placed.iter().any(|x| self.entity(*x).is_some_and(|e| e.point_refs().contains(&r) || e.id == r));
        // A line with a length of its own can't stretch (fuzz s330: an
        // L-bracket's dimensioned short leg doesn't take the riser's move).
        let sized = |v: EntityId| self.constraints().any(|c| c.driving && matches!(c.kind, ConstraintKind::Length { curve, .. } if curve == v));
        let along = |v: EntityId, d: DVec2| d.length() <= 1e-9 || (!sized(v) && self.placing_line_dir(v).filter(|x| x.length() > 0.0).is_some_and(|dir| dir.normalize().perp_dot(d).abs() <= 1e-9));
        // A line of no size and no direction comes along whole, unless a length and a distance leave the line before it
        // nothing but its place across: that one stays (live2 hm1231-sk-wildc1 to -wildc3 against -wildqb).
        let loose = |w: EntityId| !sized(w) && !self.direction_bound(w);
        let set_along = |v: EntityId| {
            let mut its: Vec<EntityId> = self.entity(v).into_iter().flat_map(|e| e.point_refs()).flat_map(|p| std::iter::once(p).chain(self.coincident_class(p))).collect();
            its.push(v);
            sized(v) && self.constraints().any(|c| c.driving && c.kind.is_dimension() && !matches!(c.kind, ConstraintKind::Length { .. }) && c.kind.entities().iter().any(|x| its.contains(x)))
        };
        // The units sharing point p (through a Coincident), but `not`.
        let sharing = |p: EntityId, not: EntityId| -> Vec<(EntityId, EntityId)> {
            self.constraints()
                .filter(|c| c.driving)
                .filter_map(|c| match c.kind {
                    ConstraintKind::Coincident { a, b } if a == p => Some(b),
                    ConstraintKind::Coincident { a, b } if b == p => Some(a),
                    _ => None,
                })
                .filter_map(|q| self.entities().find(|e| e.id != not && e.point_refs().contains(&q)).map(|e| (e.id, q)))
                .collect()
        };
        // Whether line `x` is placed, or something placed or fixed keeps it from being moved by `t`.
        let held_across = |x: EntityId, t: DVec2| {
            if placed.contains(&x) {
                return true;
            }
            let mut moved = self.clone();
            for p in self.entity(x).into_iter().flat_map(|e| e.point_refs()) {
                if let Some(at) = self.point(p) {
                    let _ = moved.set_point(p, at + t);
                }
            }
            let (was, now) = (self.unheld_constraints(1e-9), moved.unheld_constraints(1e-9));
            cons.iter().any(|(c, us)| us.contains(&x) && us.iter().all(|y| *y == x || placed.contains(y)) && now.contains(c) && !was.contains(c))
        };
        // (Not when its other end is on `u` and takes another move: live2 01-01, six2 and six8, a rectangle with a diagonal
        // keeps its left side. Nor when that end is on a line held across the move: it would leave the line.)
        let carried = |w: EntityId, near: EntityId, t: DVec2| {
            let far = self.entity(w).into_iter().flat_map(|e| e.point_refs()).filter(|r| *r != near);
            far.flat_map(|r| sharing(r, w)).all(|(x, r)| {
                if x == u {
                    return before.get(&r).zip(sub.point(r)).is_some_and(|(from, to)| (to - *from - t).length() <= 1e-9);
                }
                self.placing_line_dir(x).filter(|d| d.length() > 0.0).is_none_or(|d| d.normalize().perp_dot(t).abs() <= 1e-9) || !held_across(x, t)
            })
        };
        for &mine in own.iter() {
            let (Some(p0), Some(p1)) = (before.get(&mine).copied(), sub.point(mine)) else { return false };
            let d = p1 - p0;
            if d.length() <= 1e-9 {
                continue;
            }
            for (v, theirs) in sharing(mine, u) {
                // Free in direction, it follows by turning (probes 5 u8).
                if !held.contains(&v) || along(v, d) || (self.kind(v) == Some(EntityKind::Line) && !self.direction_bound(v)) {
                    continue;
                }
                // Carried across itself (it stretches along): its other
                // points' units stretch along that.
                // An arc or circle follows its own way (live fuzz s17's
                // slot), unless its other end is on placed geometry (fuzz
                // s368: a filleted rectangle's top-left arc on the kept left
                // side: the top stretches, it isn't carried whole).
                let Some(dir) = self.placing_line_dir(v).filter(|x| x.length() > 0.0).map(|x| x.normalize()) else {
                    let pinned = self.entity(v).is_some_and(|e| e.point_refs().iter().filter(|q| **q != theirs).any(|q| self.coincident_with(*q).iter().any(|r| unit_of_placed(*r))));
                    // (One whose size gives way still follows: probes 5 u1,
                    // the left arc shrinks with its Equal partner.)
                    let sized_still = self.constraints().any(|c| c.driving && matches!(c.kind, ConstraintKind::Radius { curve, .. } | ConstraintKind::Diameter { curve, .. } if curve == v))
                        || cons.iter().any(|(c, us)| us.len() == 2 && us.contains(&v) && matches!(self.constraint(*c).map(|k| &k.kind), Some(ConstraintKind::Equal { .. })) && us.iter().any(|w| *w != v && placed.contains(w) && (self.size(*w) - self.size(v)).abs() <= 1e-9));
                    if pinned && sized_still {
                        return false;
                    }
                    continue;
                };
                let t = d - dir * dir.dot(d);
                let Some(vp) = self.entity(v).map(|e| e.point_refs()) else { return false };
                let n = dir.perp();
                for q in vp.iter().copied().filter(|q| *q != theirs) {
                    for (w, wq) in sharing(q, v) {
                        let follows = if w == u {
                            false
                        } else if placed.contains(&w) {
                            // Placed: it already took its end the same way
                            // across (live fuzz s14: a slot's side between
                            // two shrunk arcs).
                            let (Some(a), Some(b)) = (self.point(wq), self.point(q)) else { return false };
                            ((a - b) - t).dot(n).abs() <= 1e-9
                        } else {
                            self.kind(w) != Some(EntityKind::Line) || along(w, t) || (loose(w) && !set_along(v) && carried(w, wq, t))
                        };
                        if !follows {
                            return false;
                        }
                    }
                }
            }
        }
        true
    }

    /// Whether `k`, the member relation `c` keeps, is the one its whole
    /// class keeps (units joined by Equal, or by Parallel / Perpendicular):
    /// the shortest, the smallest angle in [0°, 180°) (live fuzz s14:
    /// l2 = l4 = l3 all take l3's length, the shortest).
    fn class_keeps(&self, c: crate::ids::ConstraintId, k: EntityId, cons: &[(crate::ids::ConstraintId, Vec<EntityId>)]) -> bool {
        let group = |id: crate::ids::ConstraintId| match self.constraint(id).map(|x| &x.kind) {
            Some(ConstraintKind::Equal { .. }) => 1,
            Some(ConstraintKind::Parallel { .. } | ConstraintKind::Perpendicular { .. }) => 2,
            _ => 0,
        };
        let g = group(c);
        if g == 0 {
            return true;
        }
        let mut class: BTreeSet<EntityId> = BTreeSet::from([k]);
        let mut todo = vec![k];
        while let Some(u) = todo.pop() {
            for (x, us) in cons {
                if us.len() == 2 && us.contains(&u) && group(*x) == g {
                    for v in us {
                        if class.insert(*v) {
                            todo.push(*v);
                        }
                    }
                }
            }
        }
        let key = |u: EntityId| if g == 1 { self.equal_key(u) } else { self.axis_off(u) };
        let kk = key(k);
        !kk.is_finite() || class.iter().all(|u| *u == k || key(*u).partial_cmp(&kk) != Some(std::cmp::Ordering::Less))
    }

    /// Whether line `k`'s direction already agrees with the member its
    /// Parallel / Perpendicular class keeps (the smallest angle in
    /// [0°, 180°), offset 90° per Perpendicular on the way); true off any
    /// such class (live fuzz s14: l3, the shortest of its Equal class, still
    /// turns Parallel to the vertical l8, so it isn't kept as it is).
    fn direction_agrees(&self, k: EntityId, cons: &[(crate::ids::ConstraintId, Vec<EntityId>)]) -> bool {
        use std::f64::consts::{FRAC_PI_2, PI};
        let angle = |u: EntityId| self.placing_line_dir(u).filter(|d| d.length() > 0.0).map(|d| d.y.atan2(d.x).rem_euclid(PI));
        let Some(ak) = angle(k) else { return true };
        let mut class: BTreeMap<EntityId, f64> = BTreeMap::from([(k, 0.0)]);
        let mut todo = vec![k];
        while let Some(u) = todo.pop() {
            for (x, us) in cons {
                let off = match self.constraint(*x).map(|c| &c.kind) {
                    Some(ConstraintKind::Parallel { .. }) => 0.0,
                    Some(ConstraintKind::Perpendicular { .. }) => FRAC_PI_2,
                    _ => continue,
                };
                if us.len() != 2 || !us.contains(&u) {
                    continue;
                }
                let v = if us[0] == u { us[1] } else { us[0] };
                let at = class[&u] + off;
                if let std::collections::btree_map::Entry::Vacant(e) = class.entry(v) {
                    e.insert(at);
                    todo.push(v);
                }
            }
        }
        let Some((best, off, _)) = class.iter().filter_map(|(u, off)| angle(*u).map(|a| (a, *off, self.axis_off(*u)))).min_by(|a, b| a.2.total_cmp(&b.2)) else { return true };
        let d = (ak - (best - off)).rem_euclid(PI);
        d.min(PI - d) <= 1e-9
    }

    /// Whether relation `c` reaches, through relations of its kind (Equal
    /// to Equal…), a unit with a constraint of its own that doesn't hold:
    /// its members' values come from there, so neither is kept as it is
    /// (live fuzz s11: l7 = l2 = l1, l1 dimensioned).
    fn chained_to_change(&self, c: crate::ids::ConstraintId, cons: &[(crate::ids::ConstraintId, Vec<EntityId>)], holds: &HashMap<crate::ids::ConstraintId, bool>) -> bool {
        let Some(kind) = self.constraint(c).map(|k| std::mem::discriminant(&k.kind)) else { return false };
        let same = |x: crate::ids::ConstraintId| self.constraint(x).is_some_and(|k| std::mem::discriminant(&k.kind) == kind);
        let Some(start) = cons.iter().find(|(x, _)| *x == c).map(|(_, us)| us.clone()) else { return false };
        let mut seen: BTreeSet<EntityId> = start.iter().copied().collect();
        let members = seen.clone();
        let mut todo = start;
        while let Some(u) = todo.pop() {
            if !members.contains(&u) && cons.iter().any(|(x, us)| us.as_slice() == [u] && !holds[x]) {
                return true;
            }
            for (x, us) in cons {
                if *x != c && us.contains(&u) && us.len() == 2 && same(*x) {
                    for v in us {
                        if seen.insert(*v) {
                            todo.push(*v);
                        }
                    }
                }
            }
        }
        false
    }

    /// Of `held`, the unit an arc or circle `u` keeps its shared end with
    /// (through a Coincident), and that point of u's: one with a dimension
    /// of its own first, then one without a Horizontal / Vertical of its
    /// own, then the lower point (smaller y, then x). Live: fuzz s223 keeps
    /// the end on the dimensioned line; s303 / s307 / s377 a slot's free
    /// top over its Horizontal bottom; s234 (both lines dimensioned), probes
    /// 5 u1 / u3 and s215 (neither) the lower end.
    fn lower_shared(&self, u: EntityId, held: &BTreeSet<EntityId>) -> Option<(EntityId, EntityId)> {
        let own = self.entity(u)?.point_refs();
        let dimensioned = |v: EntityId| self.constraints().any(|c| c.driving && c.kind.is_dimension() && c.kind.entities().as_slice() == [v]);
        let bound = |v: EntityId| self.constraints().any(|c| c.driving && matches!(c.kind, ConstraintKind::Horizontal { a, b: None } | ConstraintKind::Vertical { a, b: None } if a == v));
        let mut ends: Vec<(EntityId, EntityId, DVec2, bool, bool)> = own
            .iter()
            .flat_map(|p| self.coincident_with(*p).into_iter().map(move |q| (*p, q)))
            .filter_map(|(p, q)| held.iter().find(|v| self.entity(**v).is_some_and(|e| e.point_refs().contains(&q))).map(|v| (*v, p)))
            .filter_map(|(v, p)| self.point(p).map(|x| (v, p, x, dimensioned(v), bound(v))))
            .collect();
        ends.sort_by(|a, b| b.3.cmp(&a.3).then(a.4.cmp(&b.4)).then(if (a.2.y - b.2.y).abs() > 1e-9 { a.2.y.total_cmp(&b.2.y) } else { a.2.x.total_cmp(&b.2.x) }));
        // Two alike at one level: neither (live fuzz s710: a U bend's arc
        // grows about its centre, both legs move out).
        if let [a, b, ..] = ends.as_slice()
            && a.0 != b.0
            && (a.3, a.4) == (b.3, b.4)
            && (a.2.y - b.2.y).abs() <= 1e-9
        {
            return None;
        }
        ends.first().map(|(v, p, _, _, _)| (*v, *p))
    }

    /// Whether an arc `v` has nothing but sizes of its own besides what joins it to `u`, or a line `v` a length and at most
    /// its own Horizontal or Vertical, on one end of the arc `u` whose other end is free.
    fn only_sized(&self, v: EntityId, u: EntityId, cons: &[(crate::ids::ConstraintId, Vec<EntityId>)]) -> bool {
        let own: Vec<_> = cons.iter().filter(|(_, us)| us.contains(&v) && !us.contains(&u)).collect();
        if own.iter().any(|(_, us)| us.as_slice() != [v]) {
            return false;
        }
        let kinds = || own.iter().filter_map(|(c, _)| self.constraint(*c)).map(|k| &k.kind);
        match self.kind(v) {
            Some(EntityKind::Arc) => kinds().all(ConstraintKind::is_dimension),
            Some(EntityKind::Line) => {
                let free_end = self.endpoints(u).is_some_and(|(a, b)| self.coincident_class(a).is_empty() || self.coincident_class(b).is_empty());
                free_end
                    && kinds().any(|k| matches!(k, ConstraintKind::Length { .. }))
                    && kinds().all(|k| matches!(k, ConstraintKind::Length { .. } | ConstraintKind::Horizontal { b: None, .. } | ConstraintKind::Vertical { b: None, .. }))
            }
            _ => false,
        }
    }

    /// The end a line shares with an arc, its other end free.
    fn end_on_an_arc(&self, u: EntityId, neighbours: &BTreeSet<EntityId>) -> Option<EntityId> {
        if self.kind(u) != Some(EntityKind::Line) {
            return None;
        }
        let [only] = neighbours.iter().copied().collect::<Vec<_>>()[..] else { return None };
        if self.kind(only) != Some(EntityKind::Arc) {
            return None;
        }
        let (a, b) = self.endpoints(u)?;
        match (self.coincident_class(a).is_empty(), self.coincident_class(b).is_empty()) {
            (false, true) => Some(a),
            (true, false) => Some(b),
            _ => None,
        }
    }

    /// The one end of a line that a distance to other geometry starts at, its other end free.
    fn end_dimensioned_from(&self, u: EntityId, cons: &[(crate::ids::ConstraintId, Vec<EntityId>)]) -> Option<EntityId> {
        if self.kind(u) != Some(EntityKind::Line) {
            return None;
        }
        let (a, b) = self.endpoints(u)?;
        let measured = |p: EntityId| cons.iter().filter(|(_, us)| us.len() > 1).any(|(c, _)| matches!(self.constraint(*c).map(|k| &k.kind), Some(ConstraintKind::Distance { a, b, .. }) if *a == p || *b == p));
        match (measured(a), measured(b)) {
            (true, false) => Some(a),
            (false, true) => Some(b),
            _ => None,
        }
    }

    /// A free component whose one change is the distance between an arc's
    /// own ends (its chord): scaled whole about the arc's center (live
    /// probes 5 u2, fuzz s17: a slot by 0.8 about the right arc's center),
    /// where a radius would only resize it. Only when nothing else in it is
    /// a dimension or fixed (everything else holds at any scale).
    fn scale_for_chord(&mut self, comp: &[EntityId], cons: &[(crate::ids::ConstraintId, Vec<EntityId>)]) -> bool {
        let unheld = self.unheld_constraints(1e-9);
        let changes: Vec<&(crate::ids::ConstraintId, Vec<EntityId>)> = cons.iter().filter(|(c, _)| unheld.contains(c)).collect();
        let [(cid, us)] = changes.as_slice() else { return false };
        let ([u], Some(c)) = (us.as_slice(), self.constraint(*cid)) else { return false };
        let ConstraintKind::Distance { a, b, value, .. } = c.kind else { return false };
        if self.kind(*u) != Some(EntityKind::Arc) {
            return false;
        }
        let (Some(center), Some(pa), Some(pb)) = (self.entity(*u).and_then(|e| e.center()), self.point(a), self.point(b)) else { return false };
        let Some(o) = self.point(center) else { return false };
        let now = (pb - pa).length();
        if now < 1e-12 || value <= 0.0 {
            return false;
        }
        let set: BTreeSet<EntityId> = comp.iter().copied().collect();
        let fixed_or_sized = self.constraints().filter(|k| k.driving && k.id != *cid).any(|k| {
            let touches = cons.iter().any(|(x, us)| *x == k.id && us.iter().any(|v| set.contains(v)));
            touches && (k.kind.is_dimension() || matches!(k.kind, ConstraintKind::Fix { .. }))
        });
        if fixed_or_sized || comp.iter().any(|v| self.entity(*v).is_some_and(|e| e.external)) {
            return false;
        }
        let k = value / now;
        let mut pts: BTreeSet<EntityId> = BTreeSet::new();
        for v in comp {
            let Some(e) = self.entity(*v) else { return false };
            let refs: Vec<EntityId> = e.point_refs().into_iter().collect();
            if refs.is_empty() && e.kind() == EntityKind::Point {
                pts.insert(*v);
            }
            pts.extend(refs);
        }
        for p in pts {
            if let Some(x) = self.point(p) {
                let _ = self.set_point(p, o + (x - o) * k);
            }
        }
        for v in comp {
            if let Some(e) = self.entity_mut_silent(*v)
                && let Geometry::Circle { radius, .. } = &mut e.geometry
            {
                *radius *= k;
            }
        }
        self.touch();
        true
    }

    /// A free component whose one change is a circle's size, with more than
    /// the circle in it (a polygon on its construction circle): scaled whole
    /// about the circle's centre (live fuzz s875: the polygon tool's octagon
    /// keeps its centre and shape). Only when nothing else in it is a
    /// dimension or fixed.
    fn scale_for_circle(&mut self, comp: &[EntityId], cons: &[(crate::ids::ConstraintId, Vec<EntityId>)]) -> bool {
        let unheld = self.unheld_constraints(1e-9);
        let changes: Vec<&(crate::ids::ConstraintId, Vec<EntityId>)> = cons.iter().filter(|(c, _)| unheld.contains(c)).collect();
        let [(cid, us)] = changes.as_slice() else { return false };
        let ([u], Some(c)) = (us.as_slice(), self.constraint(*cid)) else { return false };
        let target = match c.kind {
            ConstraintKind::Radius { value, .. } => value,
            ConstraintKind::Diameter { value, .. } => value / 2.0,
            _ => return false,
        };
        let Some(Geometry::Circle { center, radius }) = self.entity(*u).map(|e| e.geometry.clone()) else { return false };
        let Some(o) = self.point(center) else { return false };
        if comp.len() < 2 || radius < 1e-12 || target <= 0.0 {
            return false;
        }
        let set: BTreeSet<EntityId> = comp.iter().copied().collect();
        let fixed_or_sized = self.constraints().filter(|k| k.driving && k.id != *cid).any(|k| {
            let touches = cons.iter().any(|(x, us)| *x == k.id && us.iter().any(|v| set.contains(v)));
            touches && (k.kind.is_dimension() || matches!(k.kind, ConstraintKind::Fix { .. }))
        });
        if fixed_or_sized || comp.iter().any(|v| self.entity(*v).is_some_and(|e| e.external)) {
            return false;
        }
        // Only what is held to its rim scales with it: a circle joined by its centre alone keeps its size (live
        // hm1217-flow s129: circle 1's diameter 9.863 -> 10 mm, the circle drawn on its centre stays r 17.0591).
        let on_rim = self.constraints().any(|k| k.driving && k.id != *cid && !matches!(k.kind, ConstraintKind::Concentric { .. }) && k.kind.entities().contains(u));
        if !on_rim {
            return false;
        }
        let k = target / radius;
        let mut pts: BTreeSet<EntityId> = BTreeSet::new();
        for v in comp {
            let Some(e) = self.entity(*v) else { return false };
            let refs: Vec<EntityId> = e.point_refs().into_iter().collect();
            if refs.is_empty() && e.kind() == EntityKind::Point {
                pts.insert(*v);
            }
            pts.extend(refs);
        }
        for p in pts {
            if let Some(x) = self.point(p) {
                let _ = self.set_point(p, o + (x - o) * k);
            }
        }
        for v in comp {
            if let Some(e) = self.entity_mut_silent(*v)
                && let Geometry::Circle { radius, .. } = &mut e.geometry
            {
                *radius *= k;
            }
        }
        self.touch();
        true
    }

    /// The arc whose size is the one change, its centre and ends, and the radius it gets.
    fn arc_resized(&self, cons: &[(crate::ids::ConstraintId, Vec<EntityId>)]) -> Option<(EntityId, [EntityId; 3], f64)> {
        let unheld = self.unheld_constraints(1e-9);
        let changes: Vec<&(crate::ids::ConstraintId, Vec<EntityId>)> = cons.iter().filter(|(c, _)| unheld.contains(c)).collect();
        let [(cid, us)] = changes.as_slice() else { return None };
        let &[u] = us.as_slice() else { return None };
        let target = match self.constraint(*cid)?.kind {
            ConstraintKind::Radius { value, .. } => value,
            ConstraintKind::Diameter { value, .. } => value / 2.0,
            _ => return None,
        };
        let Geometry::Arc { center, start, end } = self.entity(u)?.geometry else { return None };
        (target > 0.0).then_some((u, [center, start, end], target))
    }

    fn joined_to_fixed(&self, p: EntityId) -> bool {
        let class: Vec<EntityId> = std::iter::once(p).chain(self.coincident_class(p)).collect();
        class.iter().any(|q| self.entity(*q).is_some_and(|e| e.external)) || self.constraints().any(|k| matches!(k.kind, ConstraintKind::Fix { entity } if class.contains(&entity)))
    }

    /// Moves the points there; back again when `cons` don't all hold then.
    fn put_if_held(&mut self, to: &HashMap<EntityId, DVec2>, cons: &[(crate::ids::ConstraintId, Vec<EntityId>)]) -> bool {
        let was: Vec<(EntityId, DVec2)> = to.keys().filter_map(|p| self.point(*p).map(|x| (*p, x))).collect();
        for (p, x) in to {
            let _ = self.set_point(*p, *x);
        }
        let unheld = self.unheld_constraints(1e-9);
        if !cons.iter().any(|(c, _)| unheld.contains(c)) {
            return true;
        }
        for (p, x) in was {
            let _ = self.set_point(p, x);
        }
        false
    }

    /// An arc round a fixed point (the Origin) whose one change is its size: its ends move out or in from that point, and
    /// what hangs on an end goes along whole; a line from a fixed point only follows with its other end (live2
    /// hm1229-dim-behindmain s149, s159: a second arc stays outside the first). Only when everything then holds.
    fn resize_arc_carrying(&mut self, cons: &[(crate::ids::ConstraintId, Vec<EntityId>)], unit_of: &HashMap<EntityId, EntityId>) -> bool {
        let Some((u, [center, start, end], target)) = self.arc_resized(cons) else { return false };
        let Some(o) = self.point(center).filter(|_| self.joined_to_fixed(center)) else { return false };
        let mut moves: HashMap<EntityId, (EntityId, DVec2)> = HashMap::new();
        for end in [start, end] {
            let Some(p) = self.point(end) else { return false };
            let Some(out) = (p - o).try_normalize() else { return false };
            let by = o + out * target - p;
            let mut next = vec![end];
            while let Some(q) = next.pop() {
                match moves.get(&q) {
                    Some((from, _)) if *from == end => continue,
                    Some(_) => return false,
                    None => moves.insert(q, (end, by)),
                };
                next.extend(self.coincident_class(q));
                let points = unit_of.get(&q).filter(|w| **w != u).and_then(|w| self.entity(*w)).map(|e| e.point_refs()).unwrap_or_default();
                if !points.iter().any(|x| self.joined_to_fixed(*x)) {
                    next.extend(points);
                }
            }
        }
        if moves.len() < 3 || moves.contains_key(&center) || moves.keys().any(|p| self.joined_to_fixed(*p)) {
            return false;
        }
        let to = moves.iter().filter_map(|(p, (_, by))| self.point(*p).map(|x| (*p, x + *by))).collect();
        self.put_if_held(&to, cons)
    }

    /// An arc with offset copies, all joined at one end only, whose one change is its size: the joined ends stay, the shared
    /// centre moves and the free ends keep their angles (live2 hm1228-sk-ofstwice s104). Only when everything then holds.
    fn resize_arc_with_copies(&mut self, cons: &[(crate::ids::ConstraintId, Vec<EntityId>)], unit_of: &HashMap<EntityId, EntityId>) -> bool {
        let Some((_, [center, start, end], target)) = self.arc_resized(cons) else { return false };
        let centres: Vec<EntityId> = std::iter::once(center).chain(self.coincident_class(center)).collect();
        let arcs: Vec<(EntityId, [EntityId; 2])> = centres
            .iter()
            .filter_map(|c| unit_of.get(c).copied())
            .filter_map(|a| match self.entity(a)?.geometry {
                Geometry::Arc { center, start, end } if centres.contains(&center) => Some((a, [start, end])),
                _ => None,
            })
            .collect();
        let copied = |a: EntityId| self.constraints().any(|k| matches!(k.kind, ConstraintKind::OffsetPair { source, copy, .. } if source == a || copy == a));
        if arcs.len() < 2 || arcs.len() != centres.len() || !arcs.iter().all(|(a, _)| copied(*a)) || self.joined_to_fixed(center) {
            return false;
        }
        let free = |p: EntityId| self.coincident_class(p).is_empty();
        let joint = match (free(start), free(end)) {
            (false, true) => start,
            (true, false) => end,
            _ => return false,
        };
        let (Some(o), Some(p)) = (self.point(center), self.point(joint)) else { return false };
        let grows = target - p.distance(o);
        let Some(out) = (p - o).try_normalize() else { return false };
        let moved = o - out * grows;
        let mut to: HashMap<EntityId, DVec2> = centres.iter().map(|c| (*c, moved)).collect();
        for (_, ends) in &arcs {
            for q in ends.iter().filter(|q| free(**q)) {
                let Some(from) = self.point(*q).map(|x| x - o) else { return false };
                let radius = from.length() + grows;
                if radius <= 0.0 {
                    return false;
                }
                to.insert(*q, moved + from.normalize_or_zero() * radius);
            }
        }
        self.put_if_held(&to, cons)
    }

    /// A V (two lines from one point, one of them Horizontal / Vertical) with a
    /// circle Tangent to both, its one change the Angle between the lines: the
    /// other line turns about the old corner, the circle keeps its contact on
    /// it at the old distance from that corner, the Horizontal / Vertical line
    /// moves to stay tangent, both lines keep their lengths (live probes 17 w1,
    /// fuzz s845 / s877 / s904: the corner slides along the turned line).
    fn turn_v_about_circle(&mut self, comp: &[EntityId], cons: &[(crate::ids::ConstraintId, Vec<EntityId>)]) -> bool {
        let unheld = self.unheld_constraints(1e-9);
        let changes: Vec<&(crate::ids::ConstraintId, Vec<EntityId>)> = cons.iter().filter(|(c, _)| unheld.contains(c)).collect();
        // The Angle, and maybe the two lines' own Lengths.
        let angles: Vec<(EntityId, EntityId, f64)> = changes.iter().filter_map(|(c, _)| match self.constraint(*c).map(|k| &k.kind) {
            Some(ConstraintKind::Angle { a, b, value }) => Some((*a, *b, *value)),
            _ => None,
        }).collect();
        let new_length = |x: EntityId| changes.iter().find(|(_, us)| us.as_slice() == [x]).and_then(|(c, _)| match self.constraint(*c).map(|k| &k.kind) {
            Some(ConstraintKind::Length { value, .. }) => Some(*value),
            _ => None,
        });
        // A new radius (live probes 17 w2: the circle keeps its contact on the
        // slanted leg too).
        let radii: Vec<(EntityId, f64)> = changes.iter().filter_map(|(c, us)| match (us.as_slice(), self.constraint(*c).map(|k| &k.kind)) {
            ([u], Some(ConstraintKind::Radius { value, .. })) => Some((*u, *value)),
            ([u], Some(ConstraintKind::Diameter { value, .. })) => Some((*u, value / 2.0)),
            _ => None,
        }).collect();
        // The lines: the changed Angle's, else the one Angle between two lines.
        let (a, b, value) = match angles.as_slice() {
            [x] => *x,
            [] if radii.len() == 1 => match cons.iter().find_map(|(c, _)| match self.constraint(*c).map(|k| &k.kind) {
                Some(ConstraintKind::Angle { a, b, value }) => Some((*a, *b, *value)),
                _ => None,
            }) {
                Some(x) => x,
                None => return false,
            },
            _ => return false,
        };
        if radii.len() > 1 || changes.len() != angles.len() + radii.len() + [a, b].iter().filter(|x| new_length(**x).is_some()).count() {
            return false;
        }
        let fixed_dir = |x: EntityId| cons.iter().any(|(c, us)| us.as_slice() == [x] && matches!(self.constraint(*c).map(|k| &k.kind), Some(ConstraintKind::Horizontal { b: None, .. } | ConstraintKind::Vertical { b: None, .. })));
        let (kept, turned) = match (fixed_dir(a), fixed_dir(b)) {
            (true, false) => (a, b),
            (false, true) => (b, a),
            _ => return false,
        };
        let circle = comp.iter().copied().find(|c| {
            self.kind(*c) == Some(EntityKind::Circle)
                && [kept, turned].iter().all(|l| cons.iter().any(|(k, us)| us.len() == 2 && us.contains(c) && us.contains(l) && matches!(self.constraint(*k).map(|o| &o.kind), Some(ConstraintKind::Tangent { .. }))))
        });
        let (Some(circle), Some((ks, ke)), Some((ts, te))) = (circle, self.endpoints(kept), self.endpoints(turned)) else { return false };
        // The two lines start at their shared corner.
        let joined = |p: EntityId, q: EntityId| p == q || self.coincident_class(p).contains(&q);
        if !joined(ks, ts) || comp.len() != 3 {
            return false;
        }
        let (Some(corner), Some(k_end), Some(t_end)) = (self.point(ks), self.point(ke), self.point(te)) else { return false };
        let Some(Geometry::Circle { center, radius }) = self.entity(circle).map(|e| e.geometry.clone()) else { return false };
        if radii.first().is_some_and(|(u, _)| *u != circle) {
            return false;
        }
        let radius = radii.first().map_or(radius, |(_, r)| *r);
        let Some(c0) = self.point(center) else { return false };
        let (kd, td) = ((k_end - corner).normalize_or_zero(), (t_end - corner).normalize_or_zero());
        if kd == DVec2::ZERO || td == DVec2::ZERO {
            return false;
        }
        // The turned line's new direction: the same sense about the kept one.
        let sense = kd.perp_dot(td).signum();
        let u = DVec2::from_angle(kd.to_angle() + sense * value);
        // The old contact's distance from the corner along the turned line.
        let t0 = (c0 - corner).dot(td);
        let contact = corner + u * t0;
        // The circle on the kept line's side of the turned line.
        let n = DVec2::new(-u.y, u.x) * -sense;
        let c1 = contact + n * radius;
        // The kept line moves parallel to itself, tangent to the circle on its old side.
        let kn = DVec2::new(-kd.y, kd.x);
        let side = (c0 - corner).dot(kn).signum();
        let on_kept = c1 - kn * side * radius;
        // The new corner: where the kept line meets the turned line.
        let denom = kd.perp_dot(u);
        if denom.abs() < 1e-12 {
            return false;
        }
        let s = (contact - on_kept).perp_dot(u) / denom;
        let corner1 = on_kept + kd * s;
        let (lk, lt) = (new_length(kept).unwrap_or((k_end - corner).length()), new_length(turned).unwrap_or((t_end - corner).length()));
        for (p, q) in [(ks, corner1), (ts, corner1), (ke, corner1 + kd * lk), (te, corner1 + u * lt), (center, c1)] {
            let _ = self.set_point(p, q);
        }
        for q in self.coincident_class(ks) {
            let _ = self.set_point(q, corner1);
        }
        if let Some(e) = self.entity_mut_silent(circle)
            && let Geometry::Circle { radius: r, .. } = &mut e.geometry
        {
            *r = radius;
        }
        self.touch();
        true
    }

    /// A new Perpendicular between a line tied to nothing else and a later one whose end is on a third line: the first
    /// stays, the later one turns with its length kept (live2 hm1226-tie-perpadd, -perpthird, -perpfar). About that end,
    /// the third line still, when the two are joined end to end or the third line is itself tied to the first; else about
    /// the crossing, the third line turning with it, or sliding along level or upright when it is Horizontal or Vertical.
    fn turn_tied_line(&mut self, comp: &[EntityId], cons: &[(crate::ids::ConstraintId, Vec<EntityId>)]) -> bool {
        if comp.len() != 3 || comp.iter().any(|u| self.kind(*u) != Some(EntityKind::Line)) {
            return false;
        }
        let unheld = self.unheld_constraints(1e-9);
        let mut changes = cons.iter().filter(|(c, _)| unheld.contains(c));
        let (Some((new, _)), None) = (changes.next(), changes.next()) else { return false };
        let Some(ConstraintKind::Perpendicular { a, b }) = self.constraint(*new).map(|k| k.kind.clone()) else { return false };
        let (still, turned) = (a.min(b), a.max(b));
        let Some(third) = comp.iter().copied().find(|u| *u != still && *u != turned) else { return false };
        let (Some((s, e)), Some((ts, te))) = (self.endpoints(turned), self.endpoints(third)) else { return false };
        let (mut foot, mut end_to_end, mut slides, mut tied_to_still) = (None, false, false, false);
        for (c, us) in cons.iter().filter(|(c, _)| c != new) {
            let Some(kind) = self.constraint(*c).map(|k| k.kind.clone()) else { return false };
            let has = |u: EntityId| us.contains(&u);
            match kind {
                ConstraintKind::Horizontal { b: None, .. } | ConstraintKind::Vertical { b: None, .. } if us.as_slice() == [third] => slides = true,
                ConstraintKind::Horizontal { b: None, .. } | ConstraintKind::Vertical { b: None, .. } if us.as_slice() == [still] => {}
                ConstraintKind::Coincident { a, b } | ConstraintKind::Midpoint { point: a, curve: b } if us.len() == 2 && has(turned) && has(third) => {
                    let (p, on) = if [s, e].contains(&a) { (a, b) } else { (b, a) };
                    if ![s, e].contains(&p) || ![third, ts, te].contains(&on) || foot.is_some_and(|f| f != p) {
                        return false;
                    }
                    foot = Some(p);
                    end_to_end |= on != third;
                }
                _ if us.len() == 2 && has(third) && has(still) && self.connective(*c) => tied_to_still = true,
                _ => return false,
            }
        }
        // (A chain's joint is one point of both lines.)
        for p in [ts, te].into_iter().filter(|p| [s, e].contains(p)) {
            if foot.is_some_and(|f| f != p) {
                return false;
            }
            foot = Some(p);
            end_to_end = true;
        }
        tied_to_still |= self.endpoints(still).is_some_and(|(a, b)| [ts, te].contains(&a) || [ts, te].contains(&b));
        let Some(foot) = foot else { return false };
        let Some((crossing, rot)) = self.quarter_turn(turned, still) else { return false };
        let about_foot = end_to_end || tied_to_still;
        if about_foot && slides {
            return false;
        }
        let Some(f0) = self.point(foot) else { return false };
        let pivot = if about_foot { f0 } else { crossing };
        let turn = |x: DVec2| pivot + rot.rotate(x - pivot);
        let shift = turn(f0) - f0;
        let mut to = Vec::new();
        for p in [s, e] {
            let Some(x) = self.point(p) else { return false };
            to.push((p, turn(x)));
        }
        if !about_foot {
            for p in [ts, te] {
                let Some(x) = self.point(p) else { return false };
                to.push((p, if slides { x + shift } else { turn(x) }));
            }
        }
        for (p, x) in to {
            let _ = self.set_point(p, x);
        }
        self.touch();
        true
    }

    /// [`Self::turn_tied_line`] for the lines `a` and `b` alone, right after a tool made them Perpendicular.
    pub fn turn_onto_new_perpendicular(&mut self, a: EntityId, b: EntityId) -> bool {
        let line_of = |x: EntityId| match self.kind(x) {
            Some(EntityKind::Point) => self.entities().find(|e| e.kind() == EntityKind::Line && e.point_refs().contains(&x)).map_or(x, |e| e.id),
            _ => x,
        };
        let units: Vec<(crate::ids::ConstraintId, Vec<EntityId>)> = self
            .constraints()
            .filter(|c| c.driving)
            .map(|c| {
                let set: BTreeSet<EntityId> = c.kind.entities().into_iter().map(line_of).collect();
                (c.id, set.into_iter().collect())
            })
            .collect();
        let mut comp = BTreeSet::from([a, b]);
        while comp.len() <= 3 {
            let n = comp.len();
            for (_, us) in units.iter().filter(|(_, us)| us.iter().any(|u| comp.contains(u))).cloned().collect::<Vec<_>>() {
                comp.extend(us);
            }
            let ends: BTreeSet<EntityId> = comp.iter().filter_map(|u| self.endpoints(*u)).flat_map(|(a, b)| [a, b]).collect();
            comp.extend(self.entities().filter(|x| x.kind() != EntityKind::Point && x.point_refs().iter().any(|p| ends.contains(p))).map(|x| x.id));
            if comp.len() == n {
                break;
            }
        }
        let cons: Vec<_> = units.into_iter().filter(|(_, us)| us.iter().any(|u| comp.contains(u))).collect();
        self.turn_tied_line(&comp.into_iter().collect::<Vec<_>>(), &cons)
    }

    /// The crossing of line `u`'s line with line `w`'s, and the shortest turn that puts `u` square to `w`.
    fn quarter_turn(&self, u: EntityId, w: EntityId) -> Option<(DVec2, DVec2)> {
        let ((s0, e0), (ws, we)) = (self.endpoints(u)?, self.endpoints(w)?);
        let (p, wp) = (self.point(s0)?, self.point(ws)?);
        let (d, wd) = (self.point(e0)? - p, self.point(we)? - wp);
        let den = d.perp_dot(wd);
        if den.abs() < 1e-12 * d.length() * wd.length() {
            return None;
        }
        let pivot = p + d * ((wp - p).perp_dot(wd) / den);
        let n = wd.perp();
        let a = d.y.atan2(d.x);
        let turn = [n, -n].iter().map(|m| (m.y.atan2(m.x) - a + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI).min_by(|x, y| x.abs().total_cmp(&y.abs()))?;
        Some((pivot, DVec2::from_angle(turn)))
    }

    /// Whether a driving constraint fixes `v`'s direction (Horizontal,
    /// Vertical, Fix, Angle, Parallel, Perpendicular).
    fn direction_bound(&self, v: EntityId) -> bool {
        self.constraints().filter(|c| c.driving).any(|c| match c.kind {
            ConstraintKind::Horizontal { a, b: None } | ConstraintKind::Vertical { a, b: None } | ConstraintKind::Fix { entity: a } => a == v,
            ConstraintKind::Angle { a, b, .. } | ConstraintKind::Parallel { a, b } | ConstraintKind::Perpendicular { a, b } => a == v || b == v,
            _ => false,
        })
    }

    /// Whether a dimension gives `u` its size, its own or that of a curve it is Equal to.
    pub(crate) fn size_is_given(&self, u: EntityId) -> bool {
        let mut equal = vec![u];
        let mut i = 0;
        while i < equal.len() {
            let v = equal[i];
            i += 1;
            for c in self.constraints().filter(|c| c.driving) {
                match c.kind {
                    ConstraintKind::Equal { a, b } if a == v || b == v => {
                        let w = if a == v { b } else { a };
                        if !equal.contains(&w) {
                            equal.push(w);
                        }
                    }
                    _ if c.kind.is_dimension() && c.kind.entities().as_slice() == [v] => return true,
                    _ => {}
                }
            }
        }
        false
    }

    /// `u` and the lines parallel or perpendicular to it, one after another; None where something else gives one of them
    /// its direction (level, upright, fixed, at an Angle).
    pub(crate) fn lines_turning_with(&self, u: EntityId) -> Option<Vec<EntityId>> {
        let mut tied = vec![u];
        let mut i = 0;
        while i < tied.len() {
            let v = tied[i];
            i += 1;
            if self.entity(v).is_none_or(|e| e.external) {
                return None;
            }
            for c in self.constraints().filter(|c| c.driving) {
                match c.kind {
                    ConstraintKind::Horizontal { a, b: None } | ConstraintKind::Vertical { a, b: None } | ConstraintKind::Fix { entity: a } if a == v => return None,
                    ConstraintKind::Angle { a, b, .. } if a == v || b == v => return None,
                    ConstraintKind::Parallel { a, b } | ConstraintKind::Perpendicular { a, b } | ConstraintKind::Coincident { a, b }
                        if (a == v || b == v) && self.kind(a) == self.kind(b) =>
                    {
                        let w = if a == v { b } else { a };
                        if !tied.contains(&w) {
                            tied.push(w);
                        }
                    }
                    _ => {}
                }
            }
        }
        Some(tied)
    }

    /// Turns line `u` about the intersection of its line with a placed
    /// line it must be Perpendicular to (a pending one that doesn't hold),
    /// the shortest way; its points' new positions, or None.
    fn turn_perpendicular(&mut self, u: EntityId, placed: &BTreeSet<EntityId>, cons: &[(crate::ids::ConstraintId, Vec<EntityId>)], holds: &HashMap<crate::ids::ConstraintId, bool>) -> Option<HashMap<EntityId, DVec2>> {
        let (s0, e0) = self.endpoints(u)?;
        if self.kind(u) != Some(EntityKind::Line) {
            return None;
        }
        let w = cons.iter().find_map(|(c, us)| {
            if holds[c] || us.len() != 2 || !us.contains(&u) {
                return None;
            }
            let ConstraintKind::Perpendicular { a, b } = self.constraint(*c)?.kind else { return None };
            let w = if a == u { b } else { a };
            (placed.contains(&w) && self.kind(w) == Some(EntityKind::Line)).then_some(w)
        })?;
        let (pivot, rot) = self.quarter_turn(u, w)?;
        let mut out = HashMap::new();
        for pt in [s0, e0] {
            let x = pivot + rot.rotate(self.point(pt)? - pivot);
            self.set_point(pt, x).ok()?;
            out.insert(pt, x);
        }
        Some(out)
    }

    /// Holds a line's direction in `sub` (parallel to a fixed construction
    /// line along it); false for other curves.
    pub(crate) fn hold_direction(&self, sub: &mut Sketch, u: EntityId) -> bool {
        // An arc: the directions from its center to its ends (live fuzz
        // s104: a dimensioned quarter arc stays a quarter arc, scaled about
        // the end it shares).
        if let Some(Geometry::Arc { center, start, end, .. }) = self.entity(u).map(|e| e.geometry.clone()) {
            let Some(c) = self.point(center) else { return false };
            for p in [start, end] {
                let Some(q) = self.point(p).filter(|q| (*q - c).length() > 0.0) else { return false };
                let Ok(spoke) = sub.add_line_between(center, p) else { return false };
                let r = sub.add_line(c, q);
                let _ = sub.set_construction(spoke, true);
                let _ = sub.set_construction(r, true);
                if sub.add_constraint(ConstraintKind::Fix { entity: r }).is_err() || sub.add_constraint(ConstraintKind::Parallel { a: spoke, b: r }).is_err() {
                    return false;
                }
            }
            return true;
        }
        let Some(d) = self.placing_line_dir(u).filter(|d| d.length() > 0.0) else { return false };
        let Some((s0, _)) = self.endpoints(u) else { return false };
        let Some(a) = self.point(s0) else { return false };
        let r = sub.add_line(a, a + d);
        let _ = sub.set_construction(r, true);
        sub.add_constraint(ConstraintKind::Fix { entity: r }).is_ok() && sub.add_constraint(ConstraintKind::Parallel { a: u, b: r }).is_ok()
    }

    /// Holds `u`'s size in `sub` (a line's length, a circle's or arc's
    /// radius) as a constraint at its current value; false for a point.
    /// A free arc (no dimension, no tangency; its ends only on circles / ellipses or their arcs' ends, its points only
    /// mirrored) keeps its radius when those curves change: each end goes to its nearest point on its curve and the
    /// centre follows on its side of the chord (live, behaviours "skasm free arc re-solve on a resized curve"). Those of
    /// `arcs` whose ends moved from where `was` puts them are refitted; whether any was.
    pub(crate) fn refit_free_arcs(&mut self, arcs: &[EntityId], was: &dyn Fn(EntityId) -> Option<DVec2>) -> bool {
        let mut any = false;
        for &u in arcs {
            let Some(Geometry::Arc { center, start, end }) = self.entity(u).map(|e| e.geometry.clone()) else { continue };
            let (Some(c0), Some(s0), Some(e0)) = (was(center), was(start), was(end)) else { continue };
            let r = (s0 - c0).length();
            let moved = |p: EntityId, q: DVec2| self.point(p).is_some_and(|now| (now - q).length() > 1e-12);
            if !moved(start, s0) && !moved(end, e0) {
                continue;
            }
            let Some((cs, ce, joined)) = self.free_arc_carriers(u, [center, start, end]) else { continue };
            let (s1, e1) = (cs.closest(s0).1, ce.closest(e0).1);
            let half = (e1 - s1).length() * 0.5;
            if half < 1e-12 || half >= r {
                continue;
            }
            let side = (c0 - (s0 + e0) * 0.5).dot((e0 - s0).perp()).signum();
            let c1 = (s1 + e1) * 0.5 + (e1 - s1).perp().normalize() * side * (r * r - half * half).sqrt();
            let _ = self.set_point(center, c1);
            let _ = self.set_point(start, s1);
            let _ = self.set_point(end, e1);
            for (i, p) in joined {
                let _ = self.set_point(p, if i == 0 { s1 } else { e1 });
            }
            any = true;
        }
        any
    }

    /// The curves free arc `u`'s start and end lie on (shared or Coincident), and the points joined to its ends; None
    /// when anything else holds it.
    fn free_arc_carriers(&self, u: EntityId, [center, start, end]: [EntityId; 3]) -> Option<FreeArcCarriers> {
        let mut carriers: [Option<crate::geom::Curve2>; 2] = [None, None];
        for (i, p) in [start, end].into_iter().enumerate() {
            for e in self.entities().filter(|e| e.id != u && e.kind() != EntityKind::Point && e.point_refs().contains(&p)) {
                if e.endpoints().is_none_or(|(s, f)| s != p && f != p) {
                    return None;
                }
                carriers[i] = Some(self.round_carrier(e.id, u)?);
            }
        }
        let mut joined = Vec::new();
        let mine = [u, center, start, end];
        for c in self.constraints().filter(|c| c.driving && c.kind.entities().iter().any(|e| mine.contains(e))) {
            match c.kind {
                ConstraintKind::Symmetric { .. } => {}
                ConstraintKind::Coincident { a, b } => {
                    let (i, other) = match (a, b) {
                        (p, o) | (o, p) if p == start || p == end => (usize::from(p == end), o),
                        _ => return None,
                    };
                    carriers[i] = Some(self.round_carrier(other, u)?);
                    if self.kind(other) == Some(EntityKind::Point) {
                        joined.push((i, other));
                    }
                }
                _ => return None,
            }
        }
        let [Some(cs), Some(ce)] = carriers else { return None };
        Some((cs, ce, joined))
    }

    /// The whole circle or ellipse that `e` lies on: a circle / ellipse, an arc of one, or a point ending such an arc
    /// (other than `not`).
    fn round_carrier(&self, e: EntityId, not: EntityId) -> Option<crate::geom::Curve2> {
        use crate::geom::Curve2;
        let curve = if self.kind(e) == Some(EntityKind::Point) {
            self.entities().find(|x| x.id != not && x.endpoints().is_some_and(|(s, f)| s == e || f == e)).and_then(|x| self.curve(x.id))?
        } else {
            self.curve(e)?
        };
        match curve {
            Curve2::Circle { .. } | Curve2::Ellipse { .. } => Some(curve),
            Curve2::Arc { center, radius, .. } => Some(Curve2::Circle { center, radius }),
            Curve2::EllipticalArc { center, major, minor, .. } => Some(Curve2::Ellipse { center, major, minor }),
            _ => None,
        }
    }

    fn hold_size(&self, sub: &mut Sketch, u: EntityId) -> bool {
        // An ellipse keeps both radii (live coincident.json: moved onto a fixed point, it translates).
        if let Some(Geometry::Ellipse { major, minor, .. }) = self.entity(u).map(|e| e.geometry.clone()) {
            return [(true, major.length()), (false, minor)].into_iter().all(|(m, value)| sub.add_constraint(ConstraintKind::EllipseRadius { ellipse: u, major: m, value }).is_ok());
        }
        let size = self.size(u);
        let kind = match self.kind(u) {
            Some(EntityKind::Line) => ConstraintKind::Length { curve: u, value: size },
            Some(EntityKind::Circle | EntityKind::Arc) => ConstraintKind::Radius { curve: u, value: size },
            _ => return false,
        };
        size.is_finite() && sub.add_constraint(kind).is_ok()
    }

    /// For each loop of `comp` that changes only within itself (its sizes,
    /// relations between its own curves): its leftmost unit that doesn't
    /// change, kept as it is (live fuzz s321: a filleted rectangle keeps
    /// its left side and grows round from it).
    fn loop_anchors(&self, comp: &[EntityId], cons: &[(crate::ids::ConstraintId, Vec<EntityId>)], holds: &HashMap<crate::ids::ConstraintId, bool>) -> Vec<EntityId> {
        let mut seen: BTreeSet<EntityId> = BTreeSet::new();
        let mut out = Vec::new();
        for &u in comp {
            if seen.contains(&u) {
                continue;
            }
            let lp = self.loop_of(u, cons);
            seen.extend(lp.iter().copied());
            // Closed (an open chain keeps its usual order: fuzz s223).
            let closed = self.closed(&lp);
            // With arcs (a plain rectangle keeps its lower-left corner as
            // before: fuzz s319's corner rectangle, only its top Horizontal).
            let rounded = lp.iter().any(|v| self.kind(*v) == Some(EntityKind::Arc));
            if lp.len() < 3 || !closed || !rounded {
                continue;
            }
            let touching: Vec<&(crate::ids::ConstraintId, Vec<EntityId>)> = cons.iter().filter(|(_, us)| us.iter().any(|x| lp.contains(x))).collect();
            if !touching.iter().any(|(c, _)| !holds[c]) || touching.iter().any(|(c, us)| !holds[c] && us.iter().any(|x| !lp.contains(x))) {
                continue;
            }
            // Not a line running like one whose length changes (probe r5:
            // a rectangle's bottom must lengthen with its dimensioned top).
            let hv = |v: EntityId| self.constraints().find_map(|c| match c.kind {
                ConstraintKind::Horizontal { a, b: None } if a == v => Some(0),
                ConstraintKind::Vertical { a, b: None } if a == v => Some(1),
                _ => None,
            });
            let resizing: Vec<EntityId> = lp.iter().copied().filter(|v| cons.iter().any(|(c, us)| us.as_slice() == [*v] && !holds[c] && matches!(self.constraint(*c).map(|k| &k.kind), Some(ConstraintKind::Length { .. })))).collect();
            let own_length = |v: EntityId| cons.iter().any(|(c, us)| us.as_slice() == [v] && matches!(self.constraint(*c).map(|k| &k.kind), Some(ConstraintKind::Length { .. })));
            let alongside = |v: EntityId| !own_length(v) && hv(v).is_some_and(|k| resizing.iter().any(|w| *w != v && hv(*w) == Some(k)))
                || cons.iter().any(|(c, us)| us.len() == 2 && us.contains(&v) && matches!(self.constraint(*c).map(|k| &k.kind), Some(ConstraintKind::Parallel { .. })) && us.iter().any(|w| *w != v && resizing.contains(w)));
            // A Vertical line (fuzz s222: a slot's free top line isn't
            // kept; s377: nor a slot's Horizontal bottom, its free top is).
            let steady = |v: EntityId| hv(v) == Some(1) && cons.iter().filter(|(_, us)| us.contains(&v)).all(|(c, _)| holds[c]) && self.chained_size(v, cons).is_none() && !alongside(v);
            let lower = |v: EntityId| self.anchor(v).and_then(|p| self.point(p)).unwrap_or(DVec2::splat(f64::MAX));
            // Only the leftmost Vertical line: when it resizes, the loop keeps
            // its lower-left corner as a plain one does (live fuzz s662 /
            // s680: an L-bracket with a filleted inner corner, its height
            // and width changed, didn't keep the short right side).
            let leftmost = lp.iter().copied().filter(|v| hv(*v) == Some(1)).min_by(|a, b| leftmost_first(lower(*a), lower(*b)));
            if leftmost.is_some_and(|v| !steady(v)) {
                continue;
            }
            if let Some(a) = lp.iter().copied().filter(|v| steady(*v)).min_by(|a, b| leftmost_first(lower(*a), lower(*b))) {
                out.push(a);
            }
        }
        out
    }

    /// Line `u`, turned round in `sub` about the end that others moved, moved along with that end instead. (Not solved, it
    /// would have had to turn: a dimension to the line itself, its side counted along the line, refuses that.)
    fn moved_whole(&self, orig: &Sketch, sub: &Sketch, u: EntityId, solved: bool, opts: &SolveOptions) -> Option<Sketch> {
        let (s0, s1) = self.endpoints(u)?;
        let was = orig.point(s1)? - orig.point(s0)?;
        let turned = |s: &Sketch| s.point(s0).zip(s.point(s1)).is_none_or(|(a, b)| (b - a).dot(was) < 0.0);
        if solved && !turned(sub) {
            return None;
        }
        let (by, out) = [(s0, -1.0), (s1, 1.0)].into_iter().find_map(|(q, out)| {
            let (now, at) = (sub.point(q)?, self.point(q)?);
            (now.distance(at) < 1e-9).then_some((now - orig.point(q)?, out))
        })?;
        if !solved && (was + by * out).dot(was) >= 0.0 {
            return None;
        }
        let mut whole = sub.clone();
        for q in [s0, s1] {
            whole.set_point(q, orig.point(q)? + by).ok()?;
        }
        (whole.solve_trial(opts) && !turned(&whole)).then_some(whole)
    }

    /// Whether line `u` has a driving Length of its own.
    fn own_length(&self, u: EntityId) -> bool {
        self.constraints().any(|c| c.driving && matches!(c.kind, ConstraintKind::Length { curve, .. } if curve == u))
    }

    /// The size `u` takes from a dimension on a curve it is Equal to
    /// (through Equal relations), as a constraint on `u`: a line's Length,
    /// an arc's or circle's Radius.
    fn chained_size(&self, u: EntityId, cons: &[(crate::ids::ConstraintId, Vec<EntityId>)]) -> Option<ConstraintKind> {
        let mut seen: BTreeSet<EntityId> = BTreeSet::from([u]);
        let mut todo = vec![u];
        while let Some(x) = todo.pop() {
            if x != u {
                for (c, us) in cons {
                    if us.as_slice() != [x] {
                        continue;
                    }
                    let value = match self.constraint(*c).map(|k| &k.kind) {
                        Some(ConstraintKind::Length { value, .. }) => *value,
                        Some(ConstraintKind::Radius { value, .. }) => *value,
                        Some(ConstraintKind::Diameter { value, .. }) => *value / 2.0,
                        _ => continue,
                    };
                    return match self.kind(u) {
                        Some(EntityKind::Line) if self.kind(x) == Some(EntityKind::Line) => Some(ConstraintKind::Length { curve: u, value }),
                        Some(EntityKind::Arc | EntityKind::Circle) if matches!(self.kind(x), Some(EntityKind::Arc | EntityKind::Circle)) => Some(ConstraintKind::Radius { curve: u, value }),
                        _ => None,
                    };
                }
            }
            for (c, us) in cons {
                if us.len() == 2 && us.contains(&x) && matches!(self.constraint(*c).map(|k| &k.kind), Some(ConstraintKind::Equal { .. })) {
                    for v in us {
                        if seen.insert(*v) {
                            todo.push(*v);
                        }
                    }
                }
            }
        }
        None
    }

    /// Of tied units, the one a relation between two of them keeps (Equal:
    /// see `equal_key`; Parallel / Perpendicular: the smaller angle in [0°, 180°);
    /// Concentric: the lower center); else the one with the lower point.
    fn kept_first(&self, tied: &[EntityId], cons: &[(crate::ids::ConstraintId, Vec<EntityId>)]) -> EntityId {
        self.kept_first_in(tied, cons, None)
    }

    /// [`Sketch::kept_first`] decided by relation `only` alone (then the
    /// lower point), when given (fuzz s309: a slot's centre distance keeps
    /// the left arc, not the one the arcs' Equal would keep).
    fn kept_first_in(&self, tied: &[EntityId], cons: &[(crate::ids::ConstraintId, Vec<EntityId>)], only: Option<crate::ids::ConstraintId>) -> EntityId {
        let lower = |u: EntityId| self.anchor(u).and_then(|p| self.point(p)).unwrap_or(DVec2::splat(f64::MAX));
        for (cid, us) in cons {
            if us.len() != 2 || !us.iter().all(|u| tied.contains(u)) || only.is_some_and(|o| o != *cid) {
                continue;
            }
            let Some(c) = self.constraint(*cid) else { continue };
            let key = |u: EntityId| -> f64 {
                match c.kind {
                    ConstraintKind::Equal { .. } => self.equal_key(u),
                    // The angle in [0°, 180°) (live fuzz s14: a vertical line
                    // stays, the one at 97° turns).
                    ConstraintKind::Parallel { .. } | ConstraintKind::Perpendicular { .. } => self.axis_off(u),
                    _ => f64::NAN,
                }
            };
            let (a, b) = (us[0], us[1]);
            // A member whose own constraints fix what the relation relates
            // stays (live fuzz s8: a line Parallel to a Vertical one turns).
            let fixes = |u: EntityId| {
                self.constraints().filter(|o| o.driving && o.id != *cid).any(|o| match (&c.kind, &o.kind) {
                    (ConstraintKind::Parallel { .. } | ConstraintKind::Perpendicular { .. }, ConstraintKind::Horizontal { a, b: None } | ConstraintKind::Vertical { a, b: None }) => *a == u,
                    (ConstraintKind::Equal { .. }, ConstraintKind::Length { curve, .. } | ConstraintKind::Radius { curve, .. } | ConstraintKind::Diameter { curve, .. }) => *curve == u,
                    (_, ConstraintKind::Fix { entity }) => *entity == u,
                    _ => false,
                })
            };
            let (fa, fb) = (fixes(a), fixes(b));
            if fa != fb {
                return if fa { a } else { b };
            }
            // A distance between points of two separate loops: the loop
            // with more points stays; between equal ones, the one at the
            // smaller coordinate along the distance (live probes 6 w1–w10:
            // a lone line moves before a square on either side, the right /
            // upper of two squares moves; fuzz s226, s236, s215).
            if let ConstraintKind::Distance { a: pa, b: pb, .. } = c.kind
                && self.kind(pa) == Some(EntityKind::Point)
                && self.kind(pb) == Some(EntityKind::Point)
                && !self.joined_by_points(a, b, cons)
                && let (Some(qa), Some(qb)) = (self.point(pa), self.point(pb))
            {
                let owns = |u: EntityId, p: EntityId| self.entity(u).is_some_and(|e| e.point_refs().contains(&p)) || self.coincident_with(p).iter().any(|q| self.entity(u).is_some_and(|e| e.point_refs().contains(q)));
                if owns(a, pa) != owns(a, pb) {
                    let (na, nb) = (self.loop_points(a, cons), self.loop_points(b, cons));
                    if na != nb {
                        return if na > nb { a } else { b };
                    }
                    // Then the one more tied to other loops (fuzz s328: a
                    // bolt circle's big circle, three centre distances,
                    // stays; its holes move out).
                    let ties = |u: EntityId| {
                        let lp = self.loop_of(u, cons);
                        cons.iter().filter(|(_, us)| us.len() >= 2 && us.iter().any(|x| lp.contains(x)) && us.iter().any(|x| !lp.contains(x))).count()
                    };
                    let (ra, rb) = (ties(a), ties(b));
                    if ra != rb {
                        return if ra > rb { a } else { b };
                    }
                    // Along the distance: a's point against b's.
                    let (qa_own, qb_own) = if owns(a, pa) { (qa, qb) } else { (qb, qa) };
                    let d = qb_own - qa_own;
                    let along = if d.x.abs() >= d.y.abs() { d.x } else { d.y };
                    if along.abs() > 1e-12 {
                        return if along > 0.0 { a } else { b };
                    }
                }
            }
            // A distance from a point of one to the other line within one
            // loop: the point's member stays (live fuzz s711 / s713: an isosceles
            // trapezoid's new height, dimensioned from its top, keeps the
            // top; s240 scales about the Distance's first point too).
            if let ConstraintKind::Distance { a: pa, b: pb, .. } = c.kind
                && self.kind(pa) == Some(EntityKind::Point)
                && self.kind(pb) == Some(EntityKind::Line)
                && self.joined_by_points(a, b, cons)
            {
                // The member with a Length of its own stays first (live
                // probes 14 q5 / q6 / q8, fuzz s747: a C channel's new web
                // keeps the dimensioned outer side, whichever way the
                // Distance runs; a rectangle's height its dimensioned bottom).
                let sized = |u: EntityId| self.constraints().any(|o| o.driving && matches!(o.kind, ConstraintKind::Length { curve, .. } if curve == u));
                if sized(a) != sized(b) {
                    return if sized(a) { a } else { b };
                }
                // Then the shorter line (live probes 15: a trapezoid keeps
                // its shorter side, upright or inverted, drawn either way
                // round, whichever way the Distance runs).
                let (la, lb) = (self.size(a), self.size(b));
                if self.kind(a) == Some(EntityKind::Line) && self.kind(b) == Some(EntityKind::Line) && (la - lb).abs() > 1e-9 {
                    return if la < lb { a } else { b };
                }
                let owns = |u: EntityId| self.entity(u).is_some_and(|e| e.point_refs().contains(&pa)) || self.coincident_with(pa).iter().any(|q| self.entity(u).is_some_and(|e| e.point_refs().contains(q)));
                if owns(a) != owns(b) {
                    return if owns(a) { a } else { b };
                }
            }
            // A lone point put on a curve comes onto it, the curve stays
            // (live coincident.json 11-17: a free point onto a circle or an
            // ellipse's rim).
            if matches!(c.kind, ConstraintKind::Coincident { .. } | ConstraintKind::Pierce { .. }) {
                let lone = |u: EntityId| self.kind(u) == Some(EntityKind::Point);
                if lone(a) != lone(b) {
                    return if lone(a) { b } else { a };
                }
            }
            // Structure first: the member with more of its points tied to
            // other geometry stays (fuzz s1: a rectangle's side kept, the lone
            // line with a free end lengthened to it).
            let (ta, tb) = (self.tied_points(a, cons), self.tied_points(b, cons));
            if ta != tb {
                return if ta > tb { a } else { b };
            }
            let (ka, kb) = (key(a), key(b));
            if ka.is_finite() && kb.is_finite() && ka != kb {
                return if ka < kb { a } else { b };
            }
        }
        let mut best = tied[0];
        for &u in &tied[1..] {
            let (p, q) = (lower(u), lower(best));
            if leftmost_first(p, q).is_lt() {
                best = u;
            }
        }
        best
    }

    /// How many of `u`'s points a joining constraint ties to other units
    /// (a shared point, a concentric center, a point on a curve).
    fn tied_points(&self, u: EntityId, cons: &[(crate::ids::ConstraintId, Vec<EntityId>)]) -> usize {
        let Some(e) = self.entity(u) else { return 0 };
        let own: Vec<EntityId> = e.point_refs().into_iter().collect();
        let center = e.center();
        let mut tied: BTreeSet<EntityId> = BTreeSet::new();
        for (c, us) in cons {
            if us.len() < 2 || !us.contains(&u) || !self.connective(*c) {
                continue;
            }
            let Some(k) = self.constraint(*c).map(|c| c.kind.clone()) else { continue };
            if matches!(k, ConstraintKind::Concentric { .. }) {
                tied.extend(center);
                continue;
            }
            tied.extend(k.entities().into_iter().filter(|x| own.contains(x)));
        }
        tied.len()
    }

    /// A T's stem bottom with a new Length (its sides lead on to Equal
    /// overhangs): it keeps the end at the side whose height is dimensioned
    /// (live probes 17 u1-u5, fuzz s838 / s841 / s857); None otherwise.
    fn stem_anchor(&self, u: EntityId, cons: &[(crate::ids::ConstraintId, Vec<EntityId>)], unit_of: &HashMap<EntityId, EntityId>, holds: &HashMap<crate::ids::ConstraintId, bool>) -> Option<EntityId> {
        let length_of = |x: EntityId| cons.iter().find(|(c, us)| us.as_slice() == [x] && matches!(self.constraint(*c).map(|k| &k.kind), Some(ConstraintKind::Length { .. }))).map(|(c, _)| *c);
        if self.kind(u) != Some(EntityKind::Line) || length_of(u).is_none_or(|c| holds[&c]) {
            return None;
        }
        let (s0, e0) = self.endpoints(u)?;
        let next = |p: EntityId, not: EntityId| -> Option<(EntityId, EntityId)> {
            let n = self.coincident_class(p).into_iter().find_map(|q| unit_of.get(&q).copied().filter(|x| *x != not && self.kind(*x) == Some(EntityKind::Line)))?;
            let (a, b) = self.endpoints(n)?;
            let far = if self.coincident_class(p).contains(&a) || a == p { b } else { a };
            Some((n, far))
        };
        let (ns, fs) = next(s0, u)?;
        let (ne, fe) = next(e0, u)?;
        let (os, os_far) = next(fs, ns)?;
        let (oe, oe_far) = next(fe, ne)?;
        let equal = cons.iter().any(|(c, us)| us.len() == 2 && us.contains(&os) && us.contains(&oe) && matches!(self.constraint(*c).map(|k| &k.kind), Some(ConstraintKind::Equal { .. })));
        // The overhangs point away from the stem (a flange's top has them
        // pointing back under it).
        let (a, b) = (self.point(s0)?, self.point(e0)?);
        let (mid, dir) = ((a + b) / 2.0, (b - a).normalize_or_zero());
        let along = |p: EntityId| self.point(p).map(|q| (q - mid).dot(dir).abs());
        let outward = |joint: EntityId, tip: EntityId| along(tip).zip(along(joint)).is_some_and(|(t, j)| t > j + 1e-9);
        if !equal || !outward(fs, os_far) || !outward(fe, oe_far) {
            return None;
        }
        match (length_of(ns).is_some(), length_of(ne).is_some()) {
            (true, false) => Some(s0),
            (false, true) => Some(e0),
            _ => None,
        }
    }

    /// A unit's point kept when it alone takes a change: its lowest point
    /// (smaller x, then y); a circle's or arc's center.
    fn anchor(&self, u: EntityId) -> Option<EntityId> {
        match &self.entity(u)?.geometry {
            Geometry::Point { .. } => Some(u),
            Geometry::Circle { center, .. } | Geometry::Arc { center, .. } => Some(*center),
            // A line, a conic, a spline: its lowest defining point (live
            // fuzz s116: a conic closed by a dimensioned line kept its start).
            g => {
                let _ = g;
                let e = self.entity(u)?;
                e.point_refs().into_iter().filter_map(|p| self.point(p).map(|q| (p, q))).min_by(|a, b| leftmost_first(a.1, b.1)).map(|(p, _)| p)
            }
        }
    }

    /// Of these entities' points (a curve: its anchor), the lowest
    /// (smaller x, then y).
    fn lowest_point(&self, ids: impl Iterator<Item = EntityId>) -> Option<EntityId> {
        ids.filter_map(|id| if self.kind(id) == Some(EntityKind::Point) { Some(id) } else { self.anchor(id) })
            .filter_map(|p| self.point(p).map(|q| (p, q)))
            .min_by(|a, b| leftmost_first(a.1, b.1))
            .map(|(p, _)| p)
    }

    /// How far line `u` is turned from the nearest axis (0 to 45°): of
    /// lines related by Parallel / Perpendicular the one nearer an axis
    /// stays (live: fuzz s102 turns the side 10.8° off horizontal, not the
    /// one 7.2° off vertical; s14 keeps a vertical line; probes 2 q7 / q8,
    /// 5 u6).
    /// Ties (both on an axis: fuzz s238) go to the smaller angle in
    /// [0°, 180°).
    fn axis_off(&self, u: EntityId) -> f64 {
        use std::f64::consts::{FRAC_PI_2, PI};
        self.placing_line_dir(u).filter(|d| d.length() > 0.0).map_or(f64::MAX, |d| {
            let raw = d.y.atan2(d.x).rem_euclid(PI);
            let a = raw.rem_euclid(FRAC_PI_2);
            (a.min(FRAC_PI_2 - a) * 1e9).round() * 1e-6 + raw
        })
    }

    /// Of Equal members, the one with the smaller key stays: a line's
    /// largest x (its end that would move: live probes 1–2 shrink the 20 mm
    /// line ending further right, probes 5 u9 / u10 grow the shorter side of
    /// a quad whose free end is further right, fuzz s14's chain keeps its
    /// leftmost side); other curves their size.
    fn equal_key(&self, u: EntityId) -> f64 {
        match self.kind(u) {
            Some(EntityKind::Line) => self.entity(u).map_or(f64::NAN, |e| e.point_refs().iter().filter_map(|p| self.point(*p)).map(|q| q.x).fold(f64::NEG_INFINITY, f64::max)),
            _ => self.size(u),
        }
    }

    /// A distance between points of two separate loops that doesn't hold
    /// moves the loop `kept_first` doesn't keep, whole, along the distance
    /// (live probes 6: the upper square shifts up, it doesn't stretch; w6:
    /// shifted first, its own new size after). Not a loop with fixed or
    /// external geometry, nor one other distances tie elsewhere. Called
    /// before and after each placement (`placed`).
    fn shift_loops_for_distances(&mut self, cons: &[(crate::ids::ConstraintId, Vec<EntityId>)], placed: &BTreeSet<EntityId>) {
        let unheld = self.unheld_constraints(1e-9);
        for (cid, us) in cons {
            let [a, b] = us.as_slice() else { continue };
            if !unheld.contains(cid) {
                continue;
            }
            let Some(ConstraintKind::Distance { a: pa, b: pb, value, .. }) = self.constraint(*cid).map(|c| c.kind.clone()) else { continue };
            if self.kind(pa) != Some(EntityKind::Point) || self.kind(pb) != Some(EntityKind::Point) || self.joined_by_points(*a, *b, cons) {
                continue;
            }
            let kept = self.kept_first(&[*a, *b], cons);
            let moving = if kept == *a { *b } else { *a };
            let group = self.loop_of(moving, cons);
            // Once the kept loop is settled (all placed, or nothing in it
            // to change) and before any of the moving one is placed (live
            // probes 6 w7: the left square grows first, the right one then
            // shifts to the distance from its new corner).
            let kept_loop = self.loop_of(kept, cons);
            let settled = kept_loop.iter().all(|u| placed.contains(u)) || !cons.iter().any(|(x, xs)| x != cid && unheld.contains(x) && xs.iter().any(|u| kept_loop.contains(u)));
            if !(settled || placed.is_empty()) || group.iter().any(|u| placed.contains(u)) {
                continue;
            }
            let owns = |s: &Sketch, p: EntityId| group.iter().any(|u| s.entity(*u).is_some_and(|e| e.point_refs().contains(&p)) || s.coincident_with(p).iter().any(|q| s.entity(*u).is_some_and(|e| e.point_refs().contains(q))));
            let (mine, theirs) = if owns(self, pa) && !owns(self, pb) { (pa, pb) } else if owns(self, pb) && !owns(self, pa) { (pb, pa) } else { continue };
            // Nothing fixed in it; other relations out of it only to the
            // kept loop: then it is placed rigidly onto all of them (live
            // fuzz s215: a triangle with two distances and an angle to a
            // slot turns and shifts whole), else shifted.
            let fixed = self.constraints().filter(|c| c.driving).any(|c| matches!(c.kind, ConstraintKind::Fix { .. }) && c.kind.entities().iter().any(|e| owns(self, *e) || group.contains(e)));
            if fixed || group.iter().any(|u| self.entity(*u).is_some_and(|e| e.external)) {
                continue;
            }
            let outward: Vec<(crate::ids::ConstraintId, Vec<EntityId>)> = cons.iter().filter(|(x, xs)| x != cid && xs.iter().any(|u| group.contains(u)) && xs.iter().any(|u| !group.contains(u))).cloned().collect();
            let elsewhere = |o: &(crate::ids::ConstraintId, Vec<EntityId>)| o.1.iter().any(|u| !group.contains(u) && !kept_loop.contains(u));
            let is_distance = |o: &(crate::ids::ConstraintId, Vec<EntityId>)| matches!(self.constraint(o.0).map(|k| &k.kind), Some(ConstraintKind::Distance { .. } | ConstraintKind::HorizontalDistance { .. } | ConstraintKind::VerticalDistance { .. }));
            if outward.iter().any(|o| elsewhere(o) && is_distance(o)) {
                continue;
            }
            // (Not one whose own Horizontal / Vertical holds its turn: it shifts, the kept loop turns to it, live
            // probes 11 r226-k15.)
            let oriented = self.constraints().filter(|c| c.driving).any(|c| matches!(c.kind, ConstraintKind::Horizontal { a, b: None } | ConstraintKind::Vertical { a, b: None } if group.contains(&a)));
            if !outward.is_empty() && !outward.iter().any(elsewhere) && !oriented {
                self.place_loop_rigidly(&group, &kept_loop, cons);
                continue;
            }
            if outward.iter().any(|o| !elsewhere(o) && is_distance(o)) {
                continue;
            }
            let (Some(m), Some(t)) = (self.point(mine), self.point(theirs)) else { continue };
            let d = m - t;
            if d.length() < 1e-12 || value <= 0.0 {
                continue;
            }
            let shift = d.normalize() * (value - d.length());
            let pts: BTreeSet<EntityId> = group.iter().flat_map(|u| {
                let mut ps: Vec<EntityId> = self.entity(*u).map(|e| e.point_refs().into_iter().collect()).unwrap_or_default();
                if ps.is_empty() {
                    ps.push(*u);
                }
                ps
            }).collect();
            for p in pts {
                if let Some(x) = self.point(p) {
                    let _ = self.set_point(p, x + shift);
                }
            }
        }
    }

    /// Moves loop `group` as one rigid piece (its shape held by distances
    /// from two of its vertices) onto its relations to the fixed loop
    /// `kept`; left as it was when that doesn't solve.
    fn place_loop_rigidly(&mut self, group: &BTreeSet<EntityId>, kept: &BTreeSet<EntityId>, cons: &[(crate::ids::ConstraintId, Vec<EntityId>)]) {
        let mut sub = self.clone();
        let points_of = |s: &Sketch, us: &BTreeSet<EntityId>| -> Vec<EntityId> {
            let mut v: Vec<EntityId> = us.iter().flat_map(|u| {
                let mut ps: Vec<EntityId> = s.entity(*u).map(|e| e.point_refs().into_iter().collect()).unwrap_or_default();
                if ps.is_empty() {
                    ps.push(*u);
                }
                ps
            }).collect();
            v.sort_unstable();
            v.dedup();
            v
        };
        // Relations between the two loops, the loop's shared points.
        let keep: HashSet<crate::ids::ConstraintId> = cons
            .iter()
            .filter(|(c, xs)| {
                let inter = xs.iter().any(|u| group.contains(u)) && xs.iter().all(|u| group.contains(u) || kept.contains(u)) && !xs.iter().all(|u| group.contains(u));
                let joint = xs.iter().all(|u| group.contains(u)) && matches!(self.constraint(*c).map(|k| &k.kind), Some(ConstraintKind::Coincident { .. }));
                inter || joint
            })
            .map(|(c, _)| *c)
            .collect();
        let drop: Vec<crate::ids::ConstraintId> = sub.constraints().map(|c| c.id).filter(|c| !keep.contains(c)).collect();
        for c in drop {
            let _ = sub.remove_constraint(c);
        }
        for p in points_of(self, kept) {
            let _ = sub.add_constraint(ConstraintKind::Fix { entity: p });
        }
        // The loop held rigid: its distinct vertices at their distances from
        // two of them (and circles their radii).
        let mut reps: Vec<(EntityId, DVec2)> = Vec::new();
        for p in points_of(self, group) {
            let Some(x) = self.point(p) else { continue };
            if self.kind(p) == Some(EntityKind::Point) && !reps.iter().any(|(_, y)| (*y - x).length() < 1e-9) {
                reps.push((p, x));
            }
        }
        for u in group {
            if self.kind(*u) == Some(EntityKind::Circle) && !self.hold_size(&mut sub, *u) {
                return;
            }
        }
        if reps.len() >= 2 {
            let (a0, x0) = reps[0];
            let Some(&(a1, x1)) = reps.iter().max_by(|a, b| (a.1 - x0).length().total_cmp(&(b.1 - x0).length())) else { return };
            let dist = |s: &mut Sketch, p: EntityId, q: EntityId, d: f64| s.add_constraint(ConstraintKind::Distance { a: p, b: q, value: d, mode: crate::constraints::DistanceMode::Center }).is_ok();
            if !dist(&mut sub, a0, a1, (x1 - x0).length()) {
                return;
            }
            for &(v, x) in &reps {
                if v != a0 && v != a1 && !(dist(&mut sub, a0, v, (x - x0).length()) && dist(&mut sub, a1, v, (x - x1).length())) {
                    return;
                }
            }
        }
        let opts = SolveOptions { light: group.iter().copied().collect(), analyze: false, constructive: false, ..Default::default() };
        if !sub.solve_trial(&opts) {
            return;
        }
        for p in points_of(self, group) {
            if let Some(x) = sub.point(p) {
                let _ = self.set_point(p, x);
            }
        }
    }

    /// Whether units `a` and `b` are in one loop / chain of shared points
    /// (joined through joining constraints within `cons`).
    fn joined_by_points(&self, a: EntityId, b: EntityId, cons: &[(crate::ids::ConstraintId, Vec<EntityId>)]) -> bool {
        self.loop_of(a, cons).contains(&b)
    }

    /// The units joined to `u` by shared points (joining constraints).
    fn loop_of(&self, u: EntityId, cons: &[(crate::ids::ConstraintId, Vec<EntityId>)]) -> BTreeSet<EntityId> {
        let mut seen: BTreeSet<EntityId> = BTreeSet::from([u]);
        let mut todo = vec![u];
        while let Some(x) = todo.pop() {
            for (c, us) in cons {
                if us.contains(&x) && self.connective(*c) {
                    for v in us {
                        if seen.insert(*v) {
                            todo.push(*v);
                        }
                    }
                }
            }
        }
        seen
    }

    /// A free slot (two lines, two tangent arcs, end to end) whose only change is its arcs' new size: the side with
    /// fewer Tangents stays (the first drawn on a tie), the arcs grow away from it, their centres moving straight
    /// out (live probes 20, fuzz s228: the bottom line stays; without a top Tangent the top). A side with a
    /// Horizontal or Vertical of its own leaves it to the pass (s320 / s422: those slots keep their top). Returns
    /// the slot's curves when placed.
    fn grow_slot(&mut self, u: EntityId, cons: &[(crate::ids::ConstraintId, Vec<EntityId>)], holds: &HashMap<crate::ids::ConstraintId, bool>) -> Option<BTreeSet<EntityId>> {
        let ring = self.ring_of(u, cons);
        let kinds: Vec<EntityKind> = ring.iter().filter_map(|x| self.kind(*x)).collect();
        if ring.len() != 4 || kinds.iter().filter(|k| **k == EntityKind::Line).count() != 2 || kinds.iter().filter(|k| **k == EntityKind::Arc).count() != 2 || !self.closed(&ring) {
            return None;
        }
        let lines: Vec<EntityId> = ring.iter().copied().filter(|x| self.kind(*x) == Some(EntityKind::Line)).collect();
        let arcs: Vec<EntityId> = ring.iter().copied().filter(|x| self.kind(*x) == Some(EntityKind::Arc)).collect();
        let kind = |c: crate::ids::ConstraintId| self.constraint(c).map(|k| k.kind.clone());
        let tangents = |l: EntityId| cons.iter().filter(|(c, us)| us.contains(&l) && matches!(kind(*c), Some(ConstraintKind::Tangent { .. }))).count();

        if lines.iter().any(|l| cons.iter().any(|(c, us)| us.as_slice() == [*l] && matches!(kind(*c), Some(ConstraintKind::Horizontal { .. } | ConstraintKind::Vertical { .. })))) {
            return None;
        }
        // The new radius: the one size that doesn't hold, the arcs Equal (or both sized).
        let mut radius = None;
        for (c, us) in cons.iter().filter(|(c, _)| !holds[c]) {
            let inside = us.iter().all(|x| ring.contains(x));
            match kind(*c) {
                Some(ConstraintKind::Radius { curve, value }) if ring.contains(&curve) => radius = Some(value),
                Some(ConstraintKind::Diameter { curve, value }) if ring.contains(&curve) => radius = Some(value / 2.0),
                Some(ConstraintKind::Equal { a, b }) if arcs.contains(&a) && arcs.contains(&b) => {}
                // Relations to other geometry (a Parallel to a turned rectangle) come to the slot afterwards.
                Some(k) if !inside && !k.is_dimension() && us.iter().any(|x| ring.contains(x)) => {}
                _ if us.iter().all(|x| !ring.contains(x)) => {}
                _ => return None,
            }
        }
        let r = radius.filter(|r| *r > 0.0)?;
        let tangent = |a: EntityId, l: EntityId| cons.iter().any(|(c, us)| us.contains(&a) && us.contains(&l) && matches!(kind(*c), Some(ConstraintKind::Tangent { .. })));
        if arcs.iter().any(|a| lines.iter().all(|l| !tangent(*a, *l))) {
            return None;
        }
        // Both arcs one size: Equal, or each tangent to both sides (live probes 20 k18).
        let equal = cons.iter().any(|(c, us)| arcs.iter().all(|a| us.contains(a)) && matches!(kind(*c), Some(ConstraintKind::Equal { .. })));
        if !equal && !arcs.iter().all(|a| lines.iter().all(|l| tangent(*a, *l))) {
            return None;
        }
        let keep = *lines.iter().min_by_key(|l| (tangents(**l), l.0))?;
        let (ka, kb) = self.line_pts(keep)?;
        let d = (kb - ka).normalize_or_zero();
        if d == DVec2::ZERO {
            return None;
        }
        let class = |p: EntityId| -> Vec<EntityId> { std::iter::once(p).chain(self.coincident_class(p)).collect() };
        let (k0, k1) = self.endpoints(keep)?;
        let on_keep: Vec<EntityId> = class(k0).into_iter().chain(class(k1)).collect();
        let mut moves: Vec<(EntityId, DVec2)> = Vec::new();
        for &a in &arcs {
            let (s0, s1) = self.endpoints(a)?;
            let c = self.entity(a)?.center()?;
            let (near, far) = if on_keep.contains(&s0) { (s0, s1) } else if on_keep.contains(&s1) { (s1, s0) } else { return None };
            let pk = self.point(near)?;
            let cc = self.point(c)?;
            let n = {
                let w = cc - pk;
                let v = w - d * w.dot(d);
                if v.length() < 1e-12 { return None }
                v.normalize()
            };
            moves.push((c, pk + n * r));
            for q in class(far) {
                moves.push((q, pk + n * (2.0 * r)));
            }
        }
        for (p, at) in moves {
            let _ = self.set_point(p, at);
        }
        Some(ring)
    }

    /// A closed loop of lines that only has to turn (its own Horizontal / Vertical, a Parallel or Perpendicular to
    /// placed geometry; no size of its own changes) turns whole about its first line's start (live probes 20 k21: a
    /// tilted rectangle squares to the slot's sides about its first side's start, its sides keeping their lengths).
    fn turn_loop_whole(&mut self, u: EntityId, cons: &[(crate::ids::ConstraintId, Vec<EntityId>)], holds: &HashMap<crate::ids::ConstraintId, bool>, placed: &BTreeSet<EntityId>) -> Option<BTreeSet<EntityId>> {
        let ring = self.ring_of(u, cons);
        if ring.len() < 3 || ring.iter().any(|x| self.kind(*x) != Some(EntityKind::Line) || placed.contains(x)) || !self.closed(&ring) {
            return None;
        }
        let angle = |x: EntityId| self.line_pts(x).map(|(a, b)| (b - a).to_angle());
        // The turn each unheld relation asks for (about π: a line's sense doesn't matter).
        let wrap = |t: f64| (t + std::f64::consts::FRAC_PI_2).rem_euclid(std::f64::consts::PI) - std::f64::consts::FRAC_PI_2;
        let mut turn: Option<f64> = None;
        for (c, us) in cons.iter().filter(|(c, us)| !holds[c] && us.iter().any(|x| ring.contains(x))) {
            let k = self.constraint(*c)?.kind.clone();
            let want = match k {
                ConstraintKind::Horizontal { a, b: None } if ring.contains(&a) => -angle(a)?,
                ConstraintKind::Vertical { a, b: None } if ring.contains(&a) => std::f64::consts::FRAC_PI_2 - angle(a)?,
                ConstraintKind::Parallel { a, b } | ConstraintKind::Perpendicular { a, b } => {
                    let (mine, other) = if ring.contains(&a) && placed.contains(&b) { (a, b) } else if ring.contains(&b) && placed.contains(&a) { (b, a) } else { return None };
                    let quarter = if matches!(k, ConstraintKind::Perpendicular { .. }) { std::f64::consts::FRAC_PI_2 } else { 0.0 };
                    angle(other)? + quarter - angle(mine)?
                }
                _ => return None,
            };
            turn.get_or_insert(wrap(want));
            let _ = us;
        }
        let t = turn?;
        let first = *ring.iter().min()?;
        let (start, _) = self.endpoints(first)?;
        let pivot = self.point(start)?;
        let pts: BTreeSet<EntityId> = ring.iter().filter_map(|x| self.entity(*x)).flat_map(|e| e.point_refs()).collect();
        let was: Vec<(EntityId, DVec2)> = pts.iter().filter_map(|p| Some((*p, self.point(*p)?))).collect();
        let rot = DVec2::from_angle(t);
        for (p, at) in &was {
            let _ = self.set_point(*p, pivot + rot.rotate(*at - pivot));
        }
        let unheld = self.unheld_constraints(1e-9);
        if cons.iter().any(|(c, us)| us.iter().any(|x| ring.contains(x)) && unheld.contains(c)) {
            for (p, at) in was {
                let _ = self.set_point(p, at);
            }
            return None;
        }
        Some(ring)
    }

    /// A four-sided loop of lines that turns to placed geometry or its own Horizontal / Vertical, one side perhaps
    /// with a new Length (live probes 20 k13 / k14 / k17 / k19): from its anchor (the first side's start when placed
    /// geometry turns that side, else the corner between its Horizontal and Vertical sides, else the first side's
    /// start) two sides are placed, each with its new direction (or its own) and its new length (or its own): the
    /// two at the anchor when the resized side is one of them, else the one leading to it and that side; the other
    /// two close the loop where their directions meet.
    fn place_quad(&mut self, u: EntityId, cons: &[(crate::ids::ConstraintId, Vec<EntityId>)], holds: &HashMap<crate::ids::ConstraintId, bool>, placed: &BTreeSet<EntityId>) -> Option<BTreeSet<EntityId>> {
        let ring = self.ring_of(u, cons);
        if ring.len() != 4 || ring.iter().any(|x| self.kind(*x) != Some(EntityKind::Line) || placed.contains(x)) || !self.closed(&ring) {
            return None;
        }
        let rule = |c: crate::ids::ConstraintId| self.constraint(c).map(|k| (k.kind.clone(), k.hints.reverse));
        // Each side's new direction (from its own H / V or a relation to placed geometry, carried round the loop by
        // the relations between its sides) and new length (its Length, or that of a side it is Equal to).
        let mut dir: HashMap<EntityId, DVec2> = HashMap::new();
        let mut length: HashMap<EntityId, f64> = HashMap::new();
        let mut by_placed: BTreeSet<EntityId> = BTreeSet::new();
        let (mut horizontal, mut vertical) = (BTreeSet::new(), BTreeSet::new());
        let own = |x: EntityId| self.line_pts(x).map(|(a, b)| b - a);
        // Placed geometry, or a line outside the loop that stays: all its relations not to the loop hold.
        let fixed = |x: EntityId| placed.contains(&x) || (self.kind(x) == Some(EntityKind::Line) && cons.iter().filter(|(_, us)| us.contains(&x) && !us.iter().any(|y| ring.contains(y))).all(|(c, _)| holds[c]));
        // (a, b, the turn from a's line to b's) between two sides; Equal pairs of sides.
        let mut turns: Vec<(EntityId, EntityId, f64)> = Vec::new();
        let mut equal: Vec<(EntityId, EntityId)> = Vec::new();
        let mut outside: HashSet<crate::ids::ConstraintId> = HashSet::new();
        // Sides an Angle to outside geometry turns: one at most (two or three: live keeps other sides, fuzz s225).
        let mut angled = 0;
        for (c, us) in cons.iter().filter(|(_, us)| us.iter().any(|x| ring.contains(x))) {
            let (k, reverse) = rule(*c)?;
            let turn = match k {
                ConstraintKind::Parallel { a, b } => Some((a, b, 0.0)),
                ConstraintKind::Perpendicular { a, b } => Some((a, b, std::f64::consts::FRAC_PI_2)),
                ConstraintKind::Angle { a, b, value } => Some((a, b, if reverse { -value } else { value })),
                _ => None,
            };
            if let Some((a, b, t)) = turn {
                if ring.contains(&a) && ring.contains(&b) {
                    turns.push((a, b, t));
                    continue;
                }
                if holds[c] {
                    continue;
                }
                let (mine, d) = if ring.contains(&a) && fixed(b) {
                    (a, DVec2::from_angle(-t).rotate(own(b)?))
                } else if ring.contains(&b) && fixed(a) {
                    (b, DVec2::from_angle(t).rotate(own(a)?))
                } else {
                    return None;
                };
                dir.insert(mine, d.normalize_or_zero());
                by_placed.insert(mine);
                angled += usize::from(matches!(k, ConstraintKind::Angle { .. }));
                continue;
            }
            if let ConstraintKind::Equal { a, b } = k
                && ring.contains(&a)
                && ring.contains(&b)
            {
                equal.push((a, b));
                continue;
            }
            if holds[c] {
                continue;
            }
            match k {
                ConstraintKind::Horizontal { a, b: None } if ring.contains(&a) => {
                    dir.insert(a, DVec2::X);
                    horizontal.insert(a);
                }
                ConstraintKind::Vertical { a, b: None } if ring.contains(&a) => {
                    dir.insert(a, DVec2::Y);
                    vertical.insert(a);
                }
                ConstraintKind::Length { curve, value } if ring.contains(&curve) => {
                    length.insert(curve, value);
                }
                ConstraintKind::Equal { a, b } => {
                    let (mine, other) = if ring.contains(&a) && fixed(b) { (a, b) } else if ring.contains(&b) && fixed(a) { (b, a) } else { return None };
                    length.insert(mine, own(other)?.length());
                }
                // A Distance to geometry outside the loop not placed yet: that geometry follows the loop (r226-k15).
                ConstraintKind::Distance { .. } if us.iter().any(|x| !ring.contains(x)) && !us.iter().any(|x| placed.contains(x)) => {
                    outside.insert(*c);
                }
                _ => return None,
            }
        }
        for _ in 0..4 {
            for &(a, b, t) in &turns {
                match (dir.get(&a).copied(), dir.get(&b).copied()) {
                    (Some(d), None) => {
                        dir.insert(b, DVec2::from_angle(t).rotate(d));
                    }
                    (None, Some(d)) => {
                        dir.insert(a, DVec2::from_angle(-t).rotate(d));
                    }
                    _ => {}
                }
            }
            for &(a, b) in &equal {
                match (length.get(&a).copied(), length.get(&b).copied()) {
                    (Some(l), None) => {
                        length.insert(b, l);
                    }
                    (None, Some(l)) => {
                        length.insert(a, l);
                    }
                    _ => {}
                }
            }
        }
        // Equal sides neither sized: the first takes the second's length (live probes 11 r226-k15).
        for &(a, b) in &equal {
            let (la, lb) = (own(a)?.length(), own(b)?.length());
            if !length.contains_key(&a) && !length.contains_key(&b) && (la - lb).abs() > 1e-9 {
                length.insert(a, lb);
                length.insert(b, lb);
            }
        }
        // Only a loop that has to turn.
        if dir.is_empty() || angled > 1 {
            return None;
        }
        // Every side keeps its sense; one with no new direction keeps its own.
        for &x in &ring {
            let o = own(x)?;
            let d = dir.get(&x).copied().unwrap_or(o).normalize_or_zero();
            if d == DVec2::ZERO {
                return None;
            }
            dir.insert(x, if d.dot(o) < 0.0 { -d } else { d });
        }
        // The sides in order round the loop from the first: each one's end meets the next one's start.
        let class = |p: EntityId| -> Vec<EntityId> { std::iter::once(p).chain(self.coincident_class(p)).collect() };
        let first = *ring.iter().min()?;
        let mut order = vec![first];
        while order.len() < 4 {
            let (_, e) = self.endpoints(*order.last()?)?;
            let next = ring.iter().copied().find(|y| !order.contains(y) && self.endpoints(*y).is_some_and(|(s, _)| class(e).contains(&s)))?;
            order.push(next);
        }
        let side = |i: usize| order[i % 4];
        // The anchor: a corner, as the index of the side starting there.
        let hv_corner = (0..4).find(|&i| {
            let (a, b) = (side(i + 3), side(i));
            (horizontal.contains(&a) && vertical.contains(&b)) || (vertical.contains(&a) && horizontal.contains(&b))
        });
        let at = if by_placed.contains(&first) { 0 } else { hv_corner.unwrap_or(0) };
        let sized: Vec<usize> = (0..4).filter(|i| length.contains_key(&side(*i))).collect();
        let within = |pair: [usize; 2]| sized.iter().all(|k| pair.contains(k));
        // The two sides placed, as a walk from the anchor: both at it, forward (the side starting there and the next)
        // or backward; the resized sides among them.
        let forward = if within([at, (at + 3) % 4]) {
            None
        } else if within([at, (at + 1) % 4]) {
            Some(true)
        } else if within([(at + 3) % 4, (at + 2) % 4]) {
            Some(false)
        } else {
            return None;
        };
        let (s0, _) = self.endpoints(side(at))?;
        let anchor = self.point(s0)?;
        let len = |x: EntityId| length.get(&x).copied().or_else(|| own(x).map(|v| v.length()));
        // Corner positions: corner i is where side i starts.
        let mut corner: [Option<DVec2>; 4] = [None; 4];
        corner[at] = Some(anchor);
        // Both resized sides away from the anchor: the side before them stays whole, they follow it with their new
        // directions and lengths, and the last side closes the loop back (live fuzz s210).
        let whole = forward == Some(false) && sized.len() == 2;
        if whole {
            let (s1, _) = self.endpoints(side(at + 1))?;
            corner = [None; 4];
            corner[(at + 1) % 4] = Some(self.point(s1)?);
            for k in 1..4 {
                corner[(at + k + 1) % 4] = Some(corner[(at + k) % 4]? + dir[&side(at + k)] * len(side(at + k))?);
            }
        }
        match forward {
            _ if whole => {}
            None => {
                corner[(at + 1) % 4] = Some(anchor + dir[&side(at)] * len(side(at))?);
                corner[(at + 3) % 4] = Some(anchor - dir[&side(at + 3)] * len(side(at + 3))?);
            }
            Some(true) => {
                corner[(at + 1) % 4] = Some(anchor + dir[&side(at)] * len(side(at))?);
                corner[(at + 2) % 4] = Some(corner[(at + 1) % 4]? + dir[&side(at + 1)] * len(side(at + 1))?);
            }
            Some(false) => {
                corner[(at + 3) % 4] = Some(anchor - dir[&side(at + 3)] * len(side(at + 3))?);
                corner[(at + 2) % 4] = Some(corner[(at + 3) % 4]? - dir[&side(at + 2)] * len(side(at + 2))?);
            }
        }
        // The open corner: where the two closing sides' lines meet.
        if let Some(open) = (0..4).find(|i| corner[*i].is_none()) {
            let (pa, da) = (corner[(open + 3) % 4]?, dir[&side(open + 3)]);
            let (pb, db) = (corner[(open + 1) % 4]?, dir[&side(open)]);
            let den = da.perp_dot(db);
            if den.abs() < 1e-9 {
                return None;
            }
            let t = (pb - pa).perp_dot(db) / den;
            corner[open] = Some(pa + da * t);
        }
        let pts: BTreeSet<EntityId> = ring.iter().filter_map(|x| self.entity(*x)).flat_map(|e| e.point_refs()).collect();
        let was: Vec<(EntityId, DVec2)> = pts.iter().filter_map(|p| Some((*p, self.point(*p)?))).collect();
        let mut moves: Vec<(EntityId, DVec2)> = Vec::new();
        for (i, at) in corner.iter().enumerate() {
            let (s, _) = self.endpoints(side(i))?;
            let (_, e) = self.endpoints(side(i + 3))?;
            let at = (*at)?;
            moves.extend(class(s).into_iter().chain(class(e)).filter(|p| pts.contains(p)).map(|p| (p, at)));
        }
        for (p, at) in moves {
            let _ = self.set_point(p, at);
        }
        let unheld = self.unheld_constraints(1e-9);
        if cons.iter().any(|(c, us)| us.iter().any(|x| ring.contains(x)) && unheld.contains(c) && !outside.contains(c)) {
            for (p, at) in was {
                let _ = self.set_point(p, at);
            }
            return None;
        }
        Some(ring)
    }

    /// Whether every curve end of `lp` is shared with another of its curves.
    fn closed(&self, lp: &BTreeSet<EntityId>) -> bool {
        lp.iter().all(|v| match self.endpoints(*v) {
            Some((a, b)) => [a, b].iter().all(|p| self.coincident_with(*p).iter().any(|q| lp.iter().any(|w| *w != *v && self.entity(*w).is_some_and(|e| e.point_refs().contains(q))))),
            None => false,
        })
    }

    /// The curves joined to `u` end to end (point-to-point Coincidents
    /// only: a point on another loop's line doesn't join the loops).
    fn ring_of(&self, u: EntityId, cons: &[(crate::ids::ConstraintId, Vec<EntityId>)]) -> BTreeSet<EntityId> {
        let ends = |c: crate::ids::ConstraintId| matches!(self.constraint(c).map(|k| &k.kind), Some(ConstraintKind::Coincident { a, b }) if self.kind(*a) == Some(EntityKind::Point) && self.kind(*b) == Some(EntityKind::Point));
        let mut seen: BTreeSet<EntityId> = BTreeSet::from([u]);
        let mut todo = vec![u];
        while let Some(x) = todo.pop() {
            for (c, us) in cons {
                if us.contains(&x) && ends(*c) {
                    for v in us {
                        if seen.insert(*v) {
                            todo.push(*v);
                        }
                    }
                }
            }
        }
        seen
    }

    /// How many vertices the loop of `u` has (each curve's ends, a circle
    /// or point one; a spline's fit points don't count: fuzz s210's spline
    /// loop moves before a quad).
    fn loop_points(&self, u: EntityId, cons: &[(crate::ids::ConstraintId, Vec<EntityId>)]) -> usize {
        self.loop_of(u, cons).iter().map(|v| if self.endpoints(*v).is_some() { 2 } else { 1 }).sum()
    }

    /// The points a driving Coincident joins to point `p`.
    pub(crate) fn coincident_with(&self, p: EntityId) -> Vec<EntityId> {
        self.constraints()
            .filter(|c| c.driving)
            .filter_map(|c| match c.kind {
                ConstraintKind::Coincident { a, b } if a == p => Some(b),
                ConstraintKind::Coincident { a, b } if b == p => Some(a),
                _ => None,
            })
            .collect()
    }

    fn size(&self, u: EntityId) -> f64 {
        match &self.entity(u).map(|e| e.geometry.clone()) {
            Some(Geometry::Line { start, end }) => (self.point(*end).unwrap_or_default() - self.point(*start).unwrap_or_default()).length(),
            Some(Geometry::Circle { radius, .. }) => *radius,
            Some(Geometry::Arc { center, start, .. }) => (self.point(*start).unwrap_or_default() - self.point(*center).unwrap_or_default()).length(),
            _ => f64::NAN,
        }
    }

    fn placing_line_dir(&self, u: EntityId) -> Option<DVec2> {
        match self.entity(u)?.geometry {
            Geometry::Line { start, end } => Some(self.point(end)? - self.point(start)?),
            _ => None,
        }
    }

    /// A line without a size of its own, taken along before, one end now carried on along the line itself by placed geometry:
    /// that end goes there, the other stays, even where the line turns round by it.
    fn end_slides(&mut self, u: EntityId, placed: &BTreeSet<EntityId>, cons: &[(crate::ids::ConstraintId, Vec<EntityId>)], unit_of: &HashMap<EntityId, EntityId>) -> bool {
        let Some((s0, s1)) = self.endpoints(u).filter(|_| self.kind(u) == Some(EntityKind::Line)) else { return false };
        if cons.iter().any(|(c, us)| us.as_slice() == [u] && self.constraint(*c).is_some_and(|k| k.kind.is_dimension())) {
            return false;
        }
        let target = |p: EntityId| self.coincident_class(p).into_iter().find(|q| unit_of.get(q).is_some_and(|x| placed.contains(x))).and_then(|q| self.point(q));
        let (end, other, to) = match (target(s0), target(s1)) {
            (Some(q), None) => (s0, s1, q),
            (None, Some(q)) => (s1, s0, q),
            _ => return false,
        };
        let (Some(was), Some(far)) = (self.point(end), self.point(other)) else { return false };
        let (along, by) = (far - was, to - was);
        if by.length() < 1e-9 || along.length() < 1e-9 || along.perp_dot(by).abs() > 1e-9 * along.length() || (far - to).length() < 1e-9 {
            return false;
        }
        let _ = self.set_point(end, to);
        // (Its direction as it was: a rounding of the ends turns a line that gets short.)
        let dir = along.normalize();
        let _ = self.set_point(other, to + dir * (far - to).dot(dir));
        let unheld = self.unheld_constraints(1e-9);
        if cons.iter().filter(|(_, us)| us.contains(&u) && us.iter().all(|x| *x == u || placed.contains(x))).all(|(c, _)| !unheld.contains(c)) {
            return true;
        }
        let _ = self.set_point(end, was);
        let _ = self.set_point(other, far);
        false
    }

    /// A placed point moved off a line it lies on takes the line with it, whole, and all that is joined to the line: the
    /// same move, no turn: what went. Not when that would break a constraint that holds.
    fn follow_its_point(&mut self, orig: &Sketch, u: EntityId, placed: &BTreeSet<EntityId>, cons: &[(crate::ids::ConstraintId, Vec<EntityId>)]) -> Option<BTreeSet<EntityId>> {
        if self.kind(u) != Some(EntityKind::Line) {
            return None;
        }
        let before = self.unheld_constraints(1e-9);
        let moves: Vec<DVec2> = self
            .constraints()
            .filter(|c| c.driving && before.contains(&c.id))
            .filter_map(|c| match c.kind {
                ConstraintKind::Coincident { a, b } if a == u => Some(b),
                ConstraintKind::Coincident { a, b } if b == u => Some(a),
                _ => None,
            })
            .filter(|p| placed.contains(p) && self.kind(*p) == Some(EntityKind::Point))
            .filter_map(|p| Some(self.point(p)? - orig.point(p)?))
            .collect();
        let [by] = moves[..] else { return None };
        if by.length() < 1e-9 {
            return None;
        }
        let mut group = BTreeSet::from([u]);
        loop {
            let more: Vec<EntityId> = cons.iter().filter(|(c, us)| self.connective(*c) && us.iter().any(|x| group.contains(x))).flat_map(|(_, us)| us.iter().copied()).filter(|x| !group.contains(x) && !placed.contains(x)).collect();
            if more.is_empty() {
                break;
            }
            group.extend(more);
        }
        let points: BTreeSet<EntityId> = group.iter().flat_map(|g| self.entity(*g).map(|e| e.point_refs().into_iter().collect::<Vec<_>>()).filter(|r| !r.is_empty()).unwrap_or_else(|| vec![*g])).collect();
        let was: Vec<(EntityId, DVec2)> = points.iter().filter_map(|p| Some((*p, self.point(*p)?))).collect();
        for &(p, q) in &was {
            let _ = self.set_point(p, q + by);
        }
        if self.unheld_constraints(1e-9).iter().all(|c| before.contains(c)) {
            return Some(group);
        }
        for (p, q) in was {
            let _ = self.set_point(p, q);
        }
        None
    }

    /// Moves `u` rigidly so a point it shares (Coincident, Concentric) with
    /// a placed unit is where that one is; that point of u's, if it moved.
    fn carry_onto_placed(&mut self, u: EntityId, placed: &BTreeSet<EntityId>, unit_of: &HashMap<EntityId, EntityId>) -> Option<EntityId> {
        let own = self.entity(u).map(|e| {
            let mut v: Vec<EntityId> = e.point_refs().into_iter().collect();
            v.push(u);
            v
        })?;
        let center = |s: &Sketch, id: EntityId| -> Option<EntityId> {
            let e = s.entity(id)?;
            if e.kind() == EntityKind::Point { Some(id) } else { e.center() }
        };
        let mut shift = None;
        let mut at = None;
        for c in self.constraints().filter(|c| c.driving) {
            // (A point on a circle is on its rim, not at its centre: only a Concentric carries a centre.)
            let (Some(pa), Some(pb)) = (match c.kind {
                ConstraintKind::Coincident { a, b } if self.kind(a) == Some(EntityKind::Point) && self.kind(b) == Some(EntityKind::Point) => (Some(a), Some(b)),
                ConstraintKind::Concentric { a, b } => (center(self, a), center(self, b)),
                _ => continue,
            }) else {
                continue;
            };
            let (mine, theirs) = if own.contains(&pa) && unit_of.get(&pb).is_some_and(|x| placed.contains(x)) {
                (pa, pb)
            } else if own.contains(&pb) && unit_of.get(&pa).is_some_and(|x| placed.contains(x)) {
                (pb, pa)
            } else {
                continue;
            };
            if let (Some(m), Some(t)) = (self.point(mine), self.point(theirs)) {
                shift = Some(t - m);
                at = Some(mine);
                break;
            }
        }
        let d = shift?;
        if d.length() <= 1e-12 {
            return None;
        }
        let points = self.entity(u).map(|e| e.point_refs())?;
        let points: Vec<EntityId> = if points.is_empty() { vec![u] } else { points.into_iter().collect() };
        for p in points {
            if let Some(x) = self.point(p) {
                let _ = self.set_point(p, x + d);
            }
        }
        at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    thread_local! {
        /// How often [`Sketch::hold_the_lines`] walked a sketch there in steps.
        pub(super) static WALKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }

    /// A row of half rounds sized half as long again, no radius given: a few are tried in steps with their sizes held, a
    /// pattern's many aren't (each walk takes as long as the sketch is large), and both take the new length.
    #[test]
    fn many_free_rounds_arent_walked_one_by_one() {
        for (count, walked) in [(4, true), (6, true), (8, false), (24, false)] {
            let mut sk = Sketch::new();
            let ends: Vec<EntityId> = (0..=count).map(|i| sk.add_point(DVec2::new(0.01 * i as f64, 0.0))).collect();
            let base = sk.add_line_between(ends[0], ends[count]).unwrap();
            sk.add_constraint(ConstraintKind::Horizontal { a: base, b: None }).unwrap();
            for (i, e) in ends.windows(2).enumerate() {
                let center = sk.add_point(DVec2::new(0.01 * i as f64 + 0.005, 0.0));
                sk.add_arc_between(center, e[1], e[0]).unwrap();
                sk.add_constraint(ConstraintKind::Coincident { a: center, b: base }).unwrap();
            }
            for e in &ends[1..count] {
                sk.add_constraint(ConstraintKind::Coincident { a: *e, b: base }).unwrap();
            }
            let long = sk.add_constraint(ConstraintKind::Length { curve: base, value: 0.01 * count as f64 }).unwrap();
            sk.set_dimension_value(long, 0.015 * count as f64).unwrap();
            WALKS.with(|w| w.set(0));
            let rep = sk.solve_with(&SolveOptions { constructive: true, ..Default::default() });
            assert!(rep.is_solved(), "{count}: {rep:?}");
            assert_eq!(WALKS.with(|w| w.get()) > 0, walked, "{count} rounds: {} walks", WALKS.with(|w| w.get()));
        }
    }

    /// A 3 mm line with its length given, placed `by` from where it stood: sent away without turning it goes back; near, or
    /// where its constraints ask for the way, it stays.
    #[test]
    fn a_part_sent_away_without_turning_goes_back() {
        let way = DVec2::new(0.102, 0.0);
        for (by, asked, back) in [(way, false, true), (DVec2::new(0.0002, 0.0), false, false), (way, true, false)] {
            let mut sk = Sketch::new();
            let line = sk.add_line(DVec2::ZERO, DVec2::new(0.003, 0.0));
            let (a, b) = sk.endpoints(line).unwrap();
            let mut cons = vec![(sk.add_constraint(ConstraintKind::Length { curve: line, value: 0.003 }).unwrap(), vec![line])];
            let was: Vec<_> = [line, a, b].into_iter().map(|e| (e, sk.entity(e).unwrap().geometry.clone())).collect();
            if asked {
                let wall = sk.add_point(DVec2::new(0.202, 0.0));
                cons.push((sk.add_constraint(ConstraintKind::HorizontalDistance { a: b, b: wall, value: 0.097 }).unwrap(), vec![line, wall]));
            }
            for p in [a, b] {
                let to = sk.point(p).unwrap() + by;
                sk.set_point(p, to).unwrap();
            }
            assert_eq!(sk.flung(&was, &cons), back, "moved {by:?}, its constraints asking for it: {asked}");
            assert_eq!(sk.point(a).unwrap(), if back { DVec2::ZERO } else { by });
        }
    }
}
