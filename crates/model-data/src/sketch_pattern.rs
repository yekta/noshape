//! The copies of a sketch's patterns as their counts change: copies past a count go, missing ones are made and linked
//! as the pattern tool makes them, the rest keep their ids.

use crate::sketch_feature::{HiddenCopies, PatternTexts, SketchData, SketchPattern};
use glam::DVec2;
use noshape_sketch::{ConstraintId, ConstraintKind, Curve2, EntityId, EntityKind, ShapeIds, Sketch, Transform};
use noshape_sketch::sketch::Result;
use noshape_units::{Dim, ExprValue, UnitPrefs, VariableScope};
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::{PI, TAU};

/// The counts a pattern's label and the agent API take.
pub const LINEAR_COUNTS: std::ops::RangeInclusive<usize> = 1..=2500;
pub const CIRCULAR_COUNTS: std::ops::RangeInclusive<usize> = 2..=2500;
pub const POLYGON_SIDES: std::ops::RangeInclusive<usize> = 3..=1000;
/// The most instances a linear pattern's two directions make together.
const GRID_INSTANCES: usize = 10_000;

/// The counts a linear pattern takes along one direction beside `other` along the other.
pub fn linear_counts(other: usize) -> std::ops::RangeInclusive<usize> {
    1..=(GRID_INSTANCES / other.max(1)).clamp(1, *LINEAR_COUNTS.end())
}

/// The count a value stands for, a whole number in its range.
pub fn whole_count(v: f64, range: &std::ops::RangeInclusive<usize>) -> Option<usize> {
    ((v - v.round()).abs() <= 1e-9 && (*range.start() as f64..=*range.end() as f64).contains(&v.round())).then_some(v.round() as usize)
}

/// What to keep of a count's typed text: nothing of a plain number, the count itself says it.
pub fn count_text(text: &str) -> Option<ExprValue> {
    let text = text.trim();
    (!text.is_empty() && text.parse::<usize>().is_err()).then(|| ExprValue::new(text))
}

/// What a linear pattern's links measure a direction by: a point and its first copy.
#[derive(Clone, Copy, PartialEq)]
struct Step {
    from: EntityId,
    to: EntityId,
}

/// A direction copies are made along.
struct Direction {
    step: DVec2,
    by: Option<Step>,
    /// Its first copies: they get live's `direction1` / `direction2` line.
    begins: bool,
    second: bool,
    gap: f64,
}

/// A linear pattern's cells, row by row, the seeds first.
type Grid = Vec<Vec<Vec<EntityId>>>;

fn is_point(sk: &Sketch, id: EntityId) -> bool {
    sk.kind(id) == Some(EntityKind::Point)
}

/// The sketch's own (not external) points of `ids` and of their curves, each once.
fn own_points(sk: &Sketch, ids: &[EntityId]) -> Vec<EntityId> {
    let mut out = Vec::new();
    for e in ids {
        let refs = if is_point(sk, *e) { vec![*e] } else { sk.entity(*e).map(|x| x.point_refs().to_vec()).unwrap_or_default() };
        for p in refs {
            if !out.contains(&p) && sk.entity(p).is_some_and(|x| !x.external) {
                out.push(p);
            }
        }
    }
    out
}

fn leftmost(sk: &Sketch, points: impl Iterator<Item = EntityId>) -> Option<(EntityId, DVec2)> {
    points.filter_map(|p| Some((p, sk.point(p)?))).reduce(|a, b| if b.1.x < a.1.x - 1e-9 || (b.1.x <= a.1.x + 1e-9 && b.1.y < a.1.y) { b } else { a })
}

/// The point a linear pattern of `seeds` starts from: their leftmost, the lowest of a tie (live2 hm1218-patdir 1-6,
/// patclick a-g).
pub fn leading_point(sk: &Sketch, seeds: &[EntityId]) -> Option<DVec2> {
    leftmost(sk, own_points(sk, seeds).into_iter()).map(|p| p.1)
}

/// The side of a linear pattern's direction its spacing stands on, in the tool and once made (live sketch-gaps3,
/// sk38-linear-spacing-edit-later s43).
pub fn spacing_side(dir: DVec2, second: bool) -> DVec2 {
    if second { dir.perp() } else { -dir.perp() }
}

fn tolerance(step: DVec2) -> f64 {
    step.length().max(1e-9) * 1e-7
}

fn point_at(sk: &Sketch, ids: &[EntityId], at: DVec2, tol: f64) -> Option<EntityId> {
    ids.iter().copied().find(|e| is_point(sk, *e) && sk.point(*e).is_some_and(|q| (q - at).length() <= tol))
}

fn vector(sk: &Sketch, s: Step) -> Option<DVec2> {
    Some(sk.point(s.to)? - sk.point(s.from)?)
}

fn typed_in(p: &mut SketchPattern) -> impl Iterator<Item = &mut ExprValue> {
    let PatternTexts { count, second_count, distance, second_distance } = &mut p.texts;
    [count, second_count, distance, second_distance].into_iter().flatten().chain(p.hidden.iter_mut().flat_map(|h| h.exprs.values_mut()))
}

/// The constraint a moved glyph's key names.
fn glyph_constraint(key: &str) -> Option<u32> {
    key.split(':').next()?.parse().ok()
}

/// The angle from one instance of a circular pattern to the next, `total` the angle of them all.
fn turn_of(total: f64, count: usize) -> f64 {
    let full = (total.abs() - TAU).abs() < 1e-9;
    total / if full { count } else { count - 1 } as f64
}

impl SketchPattern {
    /// The count's range along a direction (`second`: a linear pattern's other one).
    pub fn counts(&self, second: bool) -> std::ops::RangeInclusive<usize> {
        match (self.polygon, self.circular) {
            (true, _) => POLYGON_SIDES,
            (_, true) => CIRCULAR_COUNTS,
            _ => linear_counts(if second { self.count } else { self.second_count }),
        }
    }

    fn takes(&self, first: usize, second: usize) -> bool {
        match (self.polygon, self.circular) {
            (true, _) => POLYGON_SIDES.contains(&first),
            (_, true) => CIRCULAR_COUNTS.contains(&first),
            _ => LINEAR_COUNTS.contains(&second) && linear_counts(second).contains(&first),
        }
    }

    fn step(&self, second: bool) -> DVec2 {
        let (distance, angle) = match (second, self.second_distance > 0.0) {
            (false, _) => (self.distance, self.angle),
            (true, true) => (self.second_distance, self.second_angle),
            (true, false) => (self.distance, self.angle + PI * 0.5),
        };
        DVec2::from_angle(angle) * distance
    }

    fn set_step(&mut self, second: bool, d: DVec2) {
        let (distance, angle) = if second { (&mut self.second_distance, &mut self.second_angle) } else { (&mut self.distance, &mut self.angle) };
        *distance = d.length();
        // A whole turn more or less is the same direction: the angle stays as it is written.
        if (DVec2::from_angle(*angle) - d.normalize_or_zero()).length() > 1e-9 {
            *angle = d.to_angle();
        }
    }
}

impl SketchData {
    /// A linear pattern's copies of `seeds`, `x` and `y` its directions' steps and counts: its cells but the seeds', row
    /// by row, a direction's line with its first copy. `gap`: how far beside its direction a spacing stands.
    pub fn make_linear_pattern(&mut self, seeds: &[EntityId], x: (DVec2, usize), y: (DVec2, usize), gap: f64) -> Result<Vec<Vec<EntityId>>> {
        let mut grid: Grid = vec![vec![seeds.to_vec()]];
        self.add_columns(&mut grid, x, None, None, gap)?;
        self.add_rows(&mut grid, y, None, gap)?;
        Ok(grid.into_iter().flatten().skip(1).collect())
    }

    /// Pattern `id` with `first` instances along its first direction (round its centre, a polygon's sides) and `second`
    /// along the other; copies a typed count hid are the pattern's again first. Whether its copies changed; the caller
    /// solves.
    pub fn set_pattern_counts(&mut self, id: u32, first: usize, second: usize, gap: f64) -> bool {
        let Some(p) = self.patterns.iter().find(|p| p.id == id) else { return false };
        if !p.takes(first, second) || (p.count, p.second_count) == (first, if p.circular { p.second_count } else { second }) {
            return false;
        }
        let before = p.hidden.is_some().then(|| self.clone());
        self.show_hidden(id);
        let done = self.make_counts(id, first, second, gap);
        if let Some(before) = before.filter(|_| !done) {
            *self = before;
        }
        done
    }

    fn make_counts(&mut self, id: u32, first: usize, second: usize, gap: f64) -> bool {
        let Some(at) = self.patterns.iter().position(|p| p.id == id) else { return false };
        let mut p = self.patterns[at].clone();
        let done = match (p.polygon, p.circular) {
            (true, _) => self.set_sides(&mut p, first),
            (_, true) => self.set_turned_copies(&mut p, first),
            _ => self.set_cells(&mut p, first, second, gap),
        };
        if done.is_none() {
            return false;
        }
        self.patterns[at] = p;
        let live: BTreeSet<u32> = self.sketch.constraints().map(|c| c.id.0).collect();
        self.dimension_exprs.retain(|k, _| live.contains(k));
        self.dimension_labels.retain(|k, _| live.contains(k));
        true
    }

    /// Pattern `id` with the copies a typed count hid, under their old ids, and what was on them.
    fn show_hidden(&mut self, id: u32) {
        let Some(at) = self.patterns.iter().position(|p| p.id == id) else { return };
        let Some(h) = self.patterns[at].hidden.take() else { return };
        let mut p = self.patterns[at].clone();
        if p.circular && !p.polygon {
            self.turn_cells(&p, h.count);
        }
        self.sketch.rejoin(&h.parted);
        let held = |c: &u32| self.sketch.constraint(ConstraintId(*c)).is_some();
        self.dimension_exprs.extend(h.exprs.into_iter().filter(|(c, _)| held(c)));
        self.dimension_labels.extend(h.labels.into_iter().filter(|(c, _)| held(c)));
        self.dimension_tolerances.extend(h.tolerances.into_iter().filter(|(c, _)| held(c)));
        self.glyph_offsets.extend(h.glyph_offsets.into_iter().filter(|(k, _)| glyph_constraint(k).is_some_and(|c| held(&c))));
        (p.count, p.second_count, p.instances) = (h.count, h.second_count, h.instances);
        if !p.circular && let Some(grid) = self.cells(&p) {
            for (made, text) in [(grid[0].get(1), &mut p.texts.distance), (grid.get(1).and_then(|row| row.first()), &mut p.texts.second_distance)] {
                if let Some(first) = made {
                    self.put_spacing_text(first, text.take());
                }
            }
        }
        self.patterns[at] = p;
    }

    /// Pattern `id` with the counts its texts come to: the copies that go for it are kept aside with what is on them, for
    /// when the counts grow again (live patmid: a dimension and a fillet on the last copy are there again).
    fn follow_count(&mut self, id: u32, first: usize, second: usize, gap: f64) {
        let before = self.clone();
        self.show_hidden(id);
        let whole = self.clone();
        if !self.make_counts(id, first, second, gap) {
            *self = before;
            return;
        }
        let parted = self.sketch.parted_from(&whole.sketch);
        let (Some(was), Some(p)) = (whole.patterns.iter().find(|p| p.id == id), self.patterns.iter_mut().find(|p| p.id == id)) else { return };
        if parted.is_empty() {
            return;
        }
        let taken: BTreeSet<u32> = parted.constraints().map(|c| c.0).collect();
        p.hidden = Some(Box::new(HiddenCopies {
            count: was.count,
            second_count: was.second_count,
            instances: was.instances.clone(),
            exprs: whole.dimension_exprs.iter().filter(|(c, _)| taken.contains(c)).map(|(c, e)| (*c, e.clone())).collect(),
            labels: whole.dimension_labels.iter().filter(|(c, at)| self.dimension_labels.get(c) != Some(at)).map(|(c, at)| (*c, *at)).collect(),
            tolerances: whole.dimension_tolerances.iter().filter(|(c, _)| taken.contains(c)).map(|(c, t)| (*c, *t)).collect(),
            glyph_offsets: whole.glyph_offsets.iter().filter(|(k, _)| glyph_constraint(k).is_some_and(|c| taken.contains(&c))).map(|(k, at)| (k.clone(), *at)).collect(),
            parted,
        }));
        self.dimension_tolerances.retain(|c, _| !taken.contains(c));
        self.glyph_offsets.retain(|k, _| glyph_constraint(k).is_none_or(|c| !taken.contains(&c)));
    }

    /// What constraints on hidden copies refer to: to stay, though nothing in the sketch uses it meanwhile.
    pub fn awaited_by_hidden_copies(&self) -> BTreeSet<EntityId> {
        self.patterns.iter().filter_map(|p| p.hidden.as_ref()).flat_map(|h| h.parted.awaited()).collect()
    }

    /// The patterns whose typed counts now come out other than made (id, instances along each direction), by what `value`
    /// makes of a text. And whether one gives no count: that pattern stays.
    pub fn counts_to_follow(&self, value: impl Fn(&ExprValue) -> Option<f64>) -> (Vec<(u32, usize, usize)>, bool) {
        let (mut out, mut failed) = (Vec::new(), false);
        for p in &self.patterns {
            let count = |text: &Option<ExprValue>, now: usize| match text {
                Some(text) => value(text).and_then(|v| whole_count(v, &LINEAR_COUNTS)),
                None => Some(now),
            };
            match (count(&p.texts.count, p.count), count(&p.texts.second_count, p.second_count)) {
                (Some(first), Some(second)) if (first, second) == (p.count, p.second_count) => {}
                (Some(first), Some(second)) if p.takes(first, second) => out.push((p.id, first, second)),
                _ => failed = true,
            }
        }
        (out, failed)
    }

    /// Those patterns with the counts told. The caller solves.
    pub fn follow_counts(&mut self, counts: &[(u32, usize, usize)]) {
        for &(id, first, second) in counts {
            let gap = self.patterns.iter().find(|p| p.id == id).map_or(0.0, |p| p.distance);
            self.follow_count(id, first, second, gap);
        }
    }

    /// The patterns as their typed counts come out now, solved. False when they are already.
    pub fn follow_count_texts(&mut self, units: &UnitPrefs, variables: &dyn VariableScope) -> bool {
        let (counts, _) = self.counts_to_follow(|text| noshape_units::evaluate_as(&text.text, Dim::UNITLESS, units, variables).ok().map(|q| q.value));
        if counts.is_empty() {
            return false;
        }
        self.follow_counts(&counts);
        self.sketch.solve();
        true
    }

    /// The point the circular pattern that made `copies` turns about.
    pub fn pattern_centre_point(&self, copies: &[EntityId]) -> Option<EntityId> {
        self.sketch.constraints().find_map(|c| match c.kind {
            ConstraintKind::CircularPatternLink { inst, center, .. } if copies.contains(&inst) => Some(center),
            _ => None,
        })
    }

    /// The entities of `ids` still in the sketch.
    fn present(&self, ids: &[u32]) -> Vec<EntityId> {
        ids.iter().map(|e| EntityId(*e)).filter(|e| self.sketch.entity(*e).is_some()).collect()
    }

    fn set_cells(&mut self, p: &mut SketchPattern, nx: usize, ny: usize, gap: f64) -> Option<()> {
        let mut grid = self.cells(p)?;
        if grid[0][0].is_empty() {
            return None;
        }
        let mut steps = [self.step_to(&grid[0][1..].concat()), self.step_to(&grid[1..].concat().concat())];
        for (k, s) in steps.iter().enumerate() {
            if let Some(d) = s.and_then(|s| vector(&self.sketch, s)) {
                p.set_step(k == 1, d);
            }
        }
        if ny < grid.len() {
            if ny == 1 {
                p.texts.second_distance = self.spacing_text(steps[1].take());
            }
            let gone = grid.split_off(ny).concat().concat();
            self.sketch.remove_entities(&gone);
        }
        if nx < grid[0].len() {
            if nx == 1 {
                p.texts.distance = self.spacing_text(steps[0].take());
            }
            let gone: Vec<EntityId> = grid.iter_mut().flat_map(|row| row.split_off(nx)).flatten().collect();
            if let Some(s) = steps[1].filter(|s| gone.contains(&s.from)) {
                steps[1] = self.measure_from(s, &grid[0].concat());
            }
            self.sketch.remove_entities(&gone);
        }
        let (x, y) = (p.step(false), p.step(true));
        let (wide, high) = (grid[0].len() == 1 && nx > 1, grid.len() == 1 && ny > 1);
        // (One at a time: a copy has the same ids whether others follow it or not.)
        for n in grid[0].len() + 1..=nx {
            let along = steps[0].or_else(|| self.step_to(&grid[0][1..].concat()));
            self.add_columns(&mut grid, (x, n), along, steps[1], gap).ok()?;
        }
        for n in grid.len() + 1..=ny {
            let along = steps[1].or_else(|| self.step_to(&grid[1..].concat().concat()));
            self.add_rows(&mut grid, (y, n), along, gap).ok()?;
        }
        if wide {
            self.put_spacing_text(&grid[0][1], p.texts.distance.take());
        }
        if high {
            self.put_spacing_text(&grid[1][0], p.texts.second_distance.take());
        }
        p.instances = grid.into_iter().flatten().skip(1).map(|g| g.into_iter().map(|e| e.0).collect()).collect();
        (p.count, p.second_count) = (nx, ny);
        Some(())
    }

    /// A linear pattern's cells. A pattern of both directions made by an older version keeps each later row in one
    /// piece: its links tell the columns.
    fn cells(&self, p: &SketchPattern) -> Option<Grid> {
        let (nx, ny) = (p.count.max(1), p.second_count.max(1));
        let seeds = self.present(&p.seeds);
        if p.instances.len() == nx * ny - 1 {
            let mut all = std::iter::once(seeds).chain(p.instances.iter().map(|g| self.present(g)));
            return Some((0..ny).map(|_| all.by_ref().take(nx).collect()).collect());
        }
        if p.instances.len() != nx - 1 + ny - 1 {
            return None;
        }
        let mut grid: Grid = vec![std::iter::once(seeds).chain(p.instances[..nx - 1].iter().map(|g| self.present(g))).collect()];
        let sk = &self.sketch;
        let mut copied: BTreeMap<EntityId, EntityId> = BTreeMap::new();
        for c in sk.constraints() {
            if let ConstraintKind::PatternLink { seed, inst, ref_seed, ref_inst, .. } = c.kind {
                copied.insert(inst, seed);
                copied.entry(ref_inst).or_insert(ref_seed);
            }
        }
        let first: BTreeMap<EntityId, usize> = grid[0].iter().enumerate().flat_map(|(i, cell)| own_points(sk, cell).into_iter().chain(cell.iter().copied()).map(move |e| (e, i))).collect();
        let column = |e: EntityId| {
            let of = |e: &EntityId| copied.get(e).and_then(|s| first.get(s)).copied();
            of(&e).or_else(|| sk.entity(e)?.point_refs().iter().find_map(of))
        };
        for row in &p.instances[nx - 1..] {
            let ids = self.present(row);
            let along = self.step_to(&ids).and_then(|s| self.direction_line(s));
            let ends: Vec<EntityId> = along.into_iter().chain(along.and_then(|l| sk.endpoints(l)).map(|(a, b)| [a, b]).into_iter().flatten()).collect();
            let mut cells = vec![Vec::new(); nx];
            for e in ids {
                let i = if ends.contains(&e) { 0 } else { column(e)? };
                cells[i].push(e);
            }
            grid.push(cells);
        }
        Some(grid)
    }

    /// The step the links of `copies` are measured by, else (one point copied once has no link) their direction line's.
    fn step_to(&self, copies: &[EntityId]) -> Option<Step> {
        let sk = &self.sketch;
        let linked = sk.constraints().find_map(|c| match c.kind {
            ConstraintKind::PatternLink { inst, ref_seed, ref_inst, .. } if copies.contains(&inst) || copies.contains(&ref_inst) => Some(Step { from: ref_seed, to: ref_inst }),
            _ => None,
        });
        let on = |p: EntityId| sk.constraints().find_map(|c| match c.kind {
            ConstraintKind::Coincident { a, b } if a == p => Some(b),
            _ => None,
        });
        linked.or_else(|| {
            let lines = sk.constraints().filter_map(|c| if let ConstraintKind::Length { curve, .. } = c.kind { Some(curve) } else { None });
            lines.filter(|l| copies.contains(l) && sk.entity(*l).is_some_and(|e| e.construction)).find_map(|l| {
                let (a, b) = sk.endpoints(l)?;
                let s = Step { from: on(a)?, to: on(b)? };
                (copies.contains(&s.to) && !copies.contains(&s.from)).then_some(s)
            })
        })
    }

    /// The construction line along `s`, its ends on the step's two points.
    fn direction_line(&self, s: Step) -> Option<EntityId> {
        let sk = &self.sketch;
        let joined = |p: EntityId, q: EntityId| {
            sk.constraints().any(|c| matches!(c.kind, ConstraintKind::Coincident { a, b } if (a, b) == (p, q) || (a, b) == (q, p)))
        };
        sk.constraints().filter_map(|c| if let ConstraintKind::Length { curve, .. } = c.kind { Some(curve) } else { None })
            .find(|l| sk.endpoints(*l).is_some_and(|(a, b)| joined(a, s.from) && joined(b, s.to)))
    }

    fn length_of(&self, line: EntityId) -> Option<ConstraintId> {
        self.sketch.constraints().find(|c| matches!(c.kind, ConstraintKind::Length { curve, .. } if curve == line)).map(|c| c.id)
    }

    /// The text of the spacing that goes with the only copy along `s`.
    fn spacing_text(&mut self, s: Option<Step>) -> Option<ExprValue> {
        let c = s.and_then(|s| self.direction_line(s)).and_then(|l| self.length_of(l))?;
        self.dimension_exprs.remove(&c.0)
    }

    fn put_spacing_text(&mut self, first_copy: &[EntityId], text: Option<ExprValue>) {
        let Some(text) = text else { return };
        if let Some(c) = first_copy.iter().find_map(|e| self.length_of(*e)) {
            self.dimension_exprs.insert(c.0, text);
        }
    }

    /// The second direction measured from a point of `row`, which stays, instead of from `old`.
    fn measure_from(&mut self, old: Step, row: &[EntityId]) -> Option<Step> {
        let staying = own_points(&self.sketch, row);
        let links: Vec<(ConstraintId, EntityId, EntityId, f64)> = self.sketch.constraints().filter_map(|c| match c.kind {
            ConstraintKind::PatternLink { seed, inst, ref_seed, ref_inst, k } if (ref_seed, ref_inst) == (old.from, old.to) => Some((c.id, seed, inst, k)),
            _ => None,
        }).collect();
        let first: BTreeMap<EntityId, EntityId> = links.iter().filter(|l| l.3 == 1.0 && staying.contains(&l.1)).map(|l| (l.1, l.2)).collect();
        let (from, at) = leftmost(&self.sketch, first.keys().copied())?;
        let new = Step { from, to: first[&from] };
        let line = self.direction_line(old);
        for (c, seed, inst, k) in links {
            if (seed, inst) == (new.from, new.to) {
                let _ = self.sketch.remove_constraint(c);
            } else {
                let _ = self.sketch.retarget_constraint(c, ConstraintKind::PatternLink { seed, inst, ref_seed: new.from, ref_inst: new.to, k });
            }
        }
        let moved = at - self.sketch.point(old.from)?;
        if let Some((line, (a, b))) = line.and_then(|l| Some((l, self.sketch.endpoints(l)?))) {
            for (end, to) in [(a, new.from), (b, new.to)] {
                let at = self.sketch.point(to)?;
                let _ = self.sketch.set_point(end, at);
                let _ = self.sketch.add_constraint(ConstraintKind::Coincident { a: end, b: to });
            }
            if let Some(l) = self.length_of(line).and_then(|c| self.dimension_labels.get_mut(&c.0)) {
                *l = [l[0] + moved.x, l[1] + moved.y];
            }
        }
        Some(new)
    }

    /// The copies missing along the first direction, in every row. `across`: the rows' step.
    fn add_columns(&mut self, grid: &mut Grid, (step, count): (DVec2, usize), along: Option<Step>, across: Option<Step>, gap: f64) -> Result<()> {
        let had = grid[0].len();
        let seeds = grid[0][0].clone();
        for i in had..count {
            let cell = self.sketch.linear_pattern_groups(&seeds, step * i as f64, 2)?.concat();
            grid[0].push(cell);
        }
        let made: Vec<(usize, Vec<EntityId>)> = (had..count).map(|i| (i, grid[0][i].clone())).collect();
        let line = self.link_copies(&seeds, &made, &Direction { step, by: along, begins: had == 1, second: false, gap });
        let down = across.and_then(|s| vector(&self.sketch, s));
        for (_, cell) in &made {
            for (j, row) in grid.iter_mut().enumerate().skip(1) {
                let Some(down) = down else { continue };
                let copy = self.sketch.linear_pattern_groups(cell, down * j as f64, 2)?.concat();
                self.link_copies(cell, &[(j, copy.clone())], &Direction { step: down, by: across, begins: false, second: true, gap });
                row.push(copy);
            }
        }
        if let Some(first) = made.first() {
            grid[0][first.0].extend(line);
        }
        Ok(())
    }

    /// The rows missing along the second direction, each of every copy in the first.
    fn add_rows(&mut self, grid: &mut Grid, (step, count): (DVec2, usize), along: Option<Step>, gap: f64) -> Result<()> {
        let had = grid.len();
        let line = grid[0].get(1).and_then(|c| self.step_to(c)).and_then(|s| self.direction_line(s));
        let mut not_copied: Vec<EntityId> = line.into_iter().collect();
        not_copied.extend(line.and_then(|l| self.sketch.endpoints(l)).map(|(a, b)| [a, b]).into_iter().flatten());
        let bases: Vec<Vec<EntityId>> = grid[0].iter().map(|c| c.iter().copied().filter(|e| !not_copied.contains(e)).collect()).collect();
        for j in had..count {
            let mut row = Vec::new();
            for base in &bases {
                row.push(self.sketch.linear_pattern_groups(base, step * j as f64, 2)?.concat());
            }
            grid.push(row);
        }
        let made: Vec<(usize, Vec<EntityId>)> = (had..count).map(|j| (j, grid[j].concat())).collect();
        let line = self.link_copies(&bases.concat(), &made, &Direction { step, by: along, begins: had == 1, second: true, gap });
        if had < count {
            grid[had][0].extend(line);
        }
        Ok(())
    }

    /// Copies just made of `from`, each `step` times its number away, held to it (Onshape's linear pattern constraint):
    /// every copied point its seed's plus the step as often, a circle its seed's radius. The first copies along a direction
    /// (`begins`) also get live's `direction1` / `direction2`: a construction line from the leading point to its copy,
    /// horizontal or vertical along an axis, its length the spacing. The line and its ends.
    fn link_copies(&mut self, from: &[EntityId], made: &[(usize, Vec<EntityId>)], along: &Direction) -> Vec<EntityId> {
        let Direction { step, by, begins, second, gap } = *along;
        let tol = tolerance(step);
        let sk = &mut self.sketch;
        let mut points = own_points(sk, from);
        let begun = || {
            let (lead, at) = leftmost(sk, points.iter().copied())?;
            Some(Step { from: lead, to: point_at(sk, &made.first()?.1, at + step, tol)? })
        };
        let Some(s) = (if begins { begun() } else { by }) else { return Vec::new() };
        if let Some(lead) = points.iter().position(|p| *p == s.from) {
            points.swap(0, lead);
        }
        let circles: Vec<EntityId> = from.iter().copied().filter(|e| sk.kind(*e) == Some(EntityKind::Circle)).collect();
        for (k, copy) in made {
            let off = step * *k as f64;
            let link = |seed, inst| ConstraintKind::PatternLink { seed, inst, ref_seed: s.from, ref_inst: s.to, k: *k as f64 };
            for seed in &points {
                let Some(inst) = sk.point(*seed).and_then(|p| point_at(sk, copy, p + off, tol)) else { continue };
                if (*seed, inst) != (s.from, s.to) {
                    let _ = sk.add_constraint(link(*seed, inst));
                }
            }
            for seed in &circles {
                let Some(Curve2::Circle { center, .. }) = sk.curve(*seed) else { continue };
                let inst = copy.iter().copied().find(|e| matches!(sk.curve(*e), Some(Curve2::Circle { center: c, .. }) if (c - center - off).length() <= tol));
                if let Some(inst) = inst {
                    let _ = sk.add_constraint(link(*seed, inst));
                }
            }
        }
        if !begins {
            return Vec::new();
        }
        let Some(p0) = sk.point(s.from) else { return Vec::new() };
        let line = sk.add_line(p0, p0 + step);
        let _ = sk.set_construction(line, true);
        let Some((a, b)) = sk.endpoints(line) else { return Vec::new() };
        let _ = sk.add_constraint(ConstraintKind::Coincident { a, b: s.from });
        let _ = sk.add_constraint(ConstraintKind::Coincident { a: b, b: s.to });
        if step.y.abs() < 1e-12 {
            let _ = sk.add_constraint(ConstraintKind::Horizontal { a: line, b: None });
        } else if step.x.abs() < 1e-12 {
            let _ = sk.add_constraint(ConstraintKind::Vertical { a: line, b: None });
        }
        if let Ok(c) = sk.add_reference(ConstraintKind::Length { curve: line, value: step.length() }) {
            let _ = sk.set_driving(c, true);
            let label = p0 + step * 0.5 + spacing_side(step.try_normalize().unwrap_or(DVec2::X), second) * gap;
            self.dimension_labels.insert(c.0, [label.x, label.y]);
        }
        vec![line, a, b]
    }

    fn set_turned_copies(&mut self, p: &mut SketchPattern, count: usize) -> Option<()> {
        let seeds = self.present(&p.seeds);
        let mut cells: Vec<Vec<EntityId>> = p.instances.iter().map(|g| self.present(g)).collect();
        let centre = self.pattern_centre_point(&cells.concat())?;
        let about = self.sketch.point(centre)?;
        if seeds.is_empty() {
            return None;
        }
        let gone: Vec<EntityId> = cells.split_off((count - 1).min(cells.len())).concat();
        self.sketch.remove_entities(&gone);
        self.turn_cells(p, count)?;
        let new = turn_of(p.angle, count);
        for k in cells.len() + 1..count {
            cells.push(self.sketch.circular_pattern_copy(&seeds, centre, new * k as f64).ok()?);
        }
        p.instances = cells.into_iter().map(|g| g.into_iter().map(|e| e.0).collect()).collect();
        p.center = [about.x, about.y];
        p.count = count;
        Some(())
    }

    /// A circular pattern's copies turned to where they stand when it has `count`.
    fn turn_cells(&mut self, p: &SketchPattern, count: usize) -> Option<()> {
        let centre = self.pattern_centre_point(&self.present(&p.instances.concat()))?;
        let about = self.sketch.point(centre)?;
        let (old, new) = (turn_of(p.angle, p.count.max(2)), turn_of(p.angle, count));
        for (k, cell) in p.instances.iter().enumerate() {
            let k = (k + 1) as f64;
            let turned: Vec<EntityId> = self.present(cell).into_iter().filter(|e| *e != centre).collect();
            if turned.is_empty() {
                continue;
            }
            self.sketch.transform(&turned, Transform::Rotate { center: about, angle: (new - old) * k }).ok()?;
            self.turn_links(&turned, centre, new * k);
        }
        Some(())
    }

    /// The links of `copies` about `centre` at `turn` from their seeds.
    fn turn_links(&mut self, copies: &[EntityId], centre: EntityId, turn: f64) {
        let links: Vec<(ConstraintId, EntityId, EntityId)> = self.sketch.constraints().filter_map(|c| match c.kind {
            ConstraintKind::CircularPatternLink { seed, inst, center, .. } if center == centre && copies.contains(&inst) => Some((c.id, seed, inst)),
            _ => None,
        }).collect();
        for (c, seed, inst) in links {
            let _ = self.sketch.retarget_constraint(c, ConstraintKind::CircularPatternLink { seed, inst, center: centre, angle: turn });
        }
    }

    /// A polygon closed again with `n` sides about its centre (live sk39-polygon-count-label-6 s37: 44 -> 6, the vertices
    /// kept on their circle).
    fn set_sides(&mut self, p: &mut SketchPattern, n: usize) -> Option<()> {
        let seed = *self.present(&p.seeds).first()?;
        let mut sides: Vec<Vec<EntityId>> = p.instances.iter().map(|g| self.present(g)).collect();
        let centre = self.pattern_centre_point(&sides.concat())?;
        let whole = sides.len() + 1 == p.count && sides.iter().all(|s| matches!(s[..], [line, a, b] if self.sketch.endpoints(line) == Some((a, b))));
        let gone: Vec<EntityId> = sides.split_off(if whole { (n - 1).min(sides.len()) } else { 0 }).concat();
        self.sketch.remove_entities(&gone);
        self.sketch.regular_polygon_seed(seed, centre, n).ok()?;
        let about = self.sketch.point(centre)?;
        let (s0, s1) = self.sketch.endpoints(seed)?;
        let ends = [self.sketch.point(s0)?, self.sketch.point(s1)?];
        for (k, side) in sides.iter().enumerate() {
            let turn = TAU / n as f64 * (k + 1) as f64;
            for (q, p) in side[1..].iter().zip(ends) {
                self.sketch.set_point(*q, about + DVec2::from_angle(turn).rotate(p - about)).ok()?;
            }
            self.turn_links(side, centre, turn);
        }
        let construction = self.sketch.entity(seed).is_some_and(|e| e.construction);
        for side in self.sketch.polygon_sides(seed, centre, n, sides.len() + 1, &mut ShapeIds::default()).ok()? {
            if construction {
                self.sketch.set_construction(side[0], true).ok()?;
            }
            sides.push(side.to_vec());
        }
        p.instances = sides.into_iter().map(|s| s.into_iter().map(|e| e.0).collect()).collect();
        p.count = n;
        Some(())
    }
}

impl PatternTexts {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

impl SketchData {
    /// Every expression typed in the sketch: its dimensions', its patterns' counts and spacings.
    pub fn expressions(&self) -> impl Iterator<Item = &ExprValue> {
        let texts = self.patterns.iter().flat_map(|p| [&p.texts.count, &p.texts.second_count, &p.texts.distance, &p.texts.second_distance]);
        let hidden = self.patterns.iter().filter_map(|p| p.hidden.as_ref()).flat_map(|h| h.exprs.values());
        self.dimension_exprs.values().chain(texts.flatten()).chain(hidden)
    }

    pub fn expressions_mut(&mut self) -> impl Iterator<Item = &mut ExprValue> {
        self.dimension_exprs.values_mut().chain(self.patterns.iter_mut().flat_map(typed_in))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: DVec2 = DVec2::new(0.01, 0.0);
    const ACROSS: DVec2 = DVec2::new(0.0, 0.02);

    /// A circle patterned `nx` by `ny`.
    fn patterned(nx: usize, ny: usize) -> SketchData {
        let mut d = SketchData::default();
        let c = d.sketch.add_circle(DVec2::ZERO, 0.002);
        let centre = d.sketch.entity(c).unwrap().point_refs()[0];
        let seeds = vec![c, centre];
        let copies = d.make_linear_pattern(&seeds, (STEP, nx), (ACROSS, ny), 0.005).unwrap();
        let ids = |g: &[EntityId]| g.iter().map(|e| e.0).collect::<Vec<_>>();
        d.patterns.push(SketchPattern {
            id: 1,
            circular: false,
            seeds: ids(&seeds),
            instances: copies.iter().map(|g| ids(g)).collect(),
            count: nx,
            distance: STEP.length(),
            angle: 0.0,
            center: [0.0; 2],
            second_count: ny,
            second_distance: ACROSS.length(),
            second_angle: PI * 0.5,
            polygon: false,
            texts: PatternTexts::default(),
            hidden: None,
        });
        d.sketch.solve();
        d
    }

    /// The circles by where they stand, in steps of the pattern.
    fn circles(d: &SketchData) -> BTreeMap<(i64, i64), EntityId> {
        d.sketch.entities().filter_map(|e| match d.sketch.curve(e.id) {
            Some(Curve2::Circle { center, .. }) => Some((((center.x / STEP.x).round() as i64, (center.y / ACROSS.y).round() as i64), e.id)),
            _ => None,
        }).collect()
    }

    /// The first circle stays where it is, whatever the solver would rather move.
    fn pin(d: &mut SketchData) {
        let centre = EntityId(d.patterns[0].seeds[1]);
        d.sketch.add_constraint(ConstraintKind::Fix { entity: centre }).unwrap();
    }

    fn grid(nx: i64, ny: i64) -> Vec<(i64, i64)> {
        (0..nx).flat_map(|i| (0..ny).map(move |j| (i, j))).collect()
    }

    #[test]
    fn copies_that_stay_keep_their_ids_as_the_counts_change() {
        let mut d = patterned(3, 2);
        let was = circles(&d);
        assert_eq!(was.keys().copied().collect::<Vec<_>>(), grid(3, 2));
        let free = d.sketch.solve().dof;
        for (nx, ny) in [(5, 2), (5, 4), (2, 4), (4, 1), (1, 3), (3, 2)] {
            let before = circles(&d);
            assert!(d.set_pattern_counts(1, nx, ny, 0.005), "{nx} x {ny}");
            let report = d.sketch.solve();
            assert_eq!((report.status, report.dof), (noshape_sketch::SolveStatus::Solved, free), "{nx} x {ny}: no copy is loose");
            let now = circles(&d);
            assert_eq!(now.keys().copied().collect::<Vec<_>>(), grid(nx as i64, ny as i64), "{nx} x {ny}");
            assert!(now.iter().all(|(at, id)| before.get(at).is_none_or(|b| b == id)), "{nx} x {ny}: {before:?} {now:?}");
            assert_eq!(d.patterns[0].instances.len(), nx * ny - 1);
        }
        assert!(!d.set_pattern_counts(1, 3, 2, 0.005), "the same counts change nothing");
        assert!(!d.set_pattern_counts(1, 0, 2, 0.005) && !d.set_pattern_counts(1, 2501, 2, 0.005), "no such count");
    }

    /// The copies follow the first one: its spacing changed, copies made later stand as far apart.
    #[test]
    fn copies_made_later_stand_by_the_spacing_as_it_is() {
        let mut d = patterned(2, 1);
        pin(&mut d);
        let c = d.sketch.constraints().find(|c| matches!(c.kind, ConstraintKind::Length { .. })).unwrap().id;
        d.sketch.set_dimension_value(c, 0.03).unwrap();
        d.dimension_exprs.insert(c.0, ExprValue::new("#gap"));
        d.sketch.solve();
        assert!(d.set_pattern_counts(1, 4, 1, 0.005));
        d.sketch.solve();
        assert_eq!(circles(&d).keys().copied().collect::<Vec<_>>(), [(0, 0), (3, 0), (6, 0), (9, 0)]);
        // With one instance left there is no dimension: the text waits for the next copy.
        assert!(d.set_pattern_counts(1, 1, 1, 0.005));
        assert!(d.dimension_exprs.is_empty());
        assert_eq!(d.patterns[0].texts.distance, Some(ExprValue::new("#gap")));
        assert!(d.set_pattern_counts(1, 2, 1, 0.005));
        d.sketch.solve();
        assert_eq!(circles(&d).keys().copied().collect::<Vec<_>>(), [(0, 0), (3, 0)]);
        assert_eq!(d.dimension_exprs.values().cloned().collect::<Vec<_>>(), [ExprValue::new("#gap")]);
        assert!(d.patterns[0].texts.is_empty());
    }

    /// Patterns of both directions made by an older version hold each later row in one piece.
    #[test]
    fn an_older_versions_rows_come_apart_into_their_cells() {
        let mut d = patterned(3, 3);
        let was = circles(&d);
        let p = &mut d.patterns[0];
        let rows: Vec<Vec<u32>> = p.instances[2..].chunks(3).map(|row| row.concat()).collect();
        p.instances.truncate(2);
        p.instances.extend(rows);
        assert!(d.set_pattern_counts(1, 2, 3, 0.005));
        d.sketch.solve();
        let now = circles(&d);
        assert_eq!(now.keys().copied().collect::<Vec<_>>(), grid(2, 3));
        assert!(now.iter().all(|(at, id)| was[at] == *id));
    }

    #[test]
    fn typed_counts_are_followed_when_they_give_a_count() {
        let mut d = patterned(3, 1);
        assert_eq!((count_text(" 4 "), count_text("#n")), (None, Some(ExprValue::new("#n"))));
        d.patterns[0].texts.count = count_text("#n");
        let units = UnitPrefs::default();
        let scope = |v: f64| BTreeMap::from([("n".to_string(), noshape_units::Quantity::new(v, Dim::UNITLESS))]);
        for bad in [0.0, 2.5, 2501.0] {
            assert!(!d.follow_count_texts(&units, &scope(bad)), "{bad}");
            assert!(d.counts_to_follow(|_| Some(bad)).1, "{bad} gives no count");
        }
        assert!(!d.follow_count_texts(&units, &scope(3.0)), "as made");
        assert!(d.follow_count_texts(&units, &scope(5.0)));
        assert_eq!(circles(&d).len(), 5);
        assert_eq!(d.expressions().map(|e| e.text.as_str()).collect::<Vec<_>>(), ["#n"]);
        let back: SketchData = serde_json::from_str(&serde_json::to_string(&d).unwrap()).unwrap();
        assert_eq!(back.patterns, d.patterns);
        assert!(!serde_json::to_string(&patterned(3, 1)).unwrap().contains("texts\":{"), "nothing stored where nothing was typed");
    }

    fn following(d: &mut SketchData, n: f64) {
        let scope = BTreeMap::from([("n".to_string(), noshape_units::Quantity::new(n, Dim::UNITLESS))]);
        assert!(d.follow_count_texts(&UnitPrefs::default(), &scope), "{n}");
    }

    /// A pattern of four with a dimension from its last circle to a line beside it.
    fn dimensioned() -> (SketchData, EntityId, ConstraintId) {
        let mut d = patterned(4, 1);
        pin(&mut d);
        d.patterns[0].texts.count = count_text("#n");
        let wall = d.sketch.add_line(DVec2::new(0.05, -0.01), DVec2::new(0.05, 0.01));
        let last = circles(&d)[&(3, 0)];
        let centre = d.sketch.entity(last).unwrap().point_refs()[0];
        let c = d.sketch.add_constraint(ConstraintKind::Distance { a: centre, b: wall, value: 0.02, mode: noshape_sketch::DistanceMode::Center }).unwrap();
        d.dimension_exprs.insert(c.0, ExprValue::new("#gap"));
        d.dimension_labels.insert(c.0, [0.04, 0.005]);
        d.dimension_tolerances.insert(c.0, crate::sketch_feature::DimTolerance { upper: 0.001, ..Default::default() });
        d.glyph_offsets.insert(format!("{}:{}", c.0, wall.0), [0.001, 0.0]);
        d.sketch.solve();
        (d, wall, c)
    }

    /// Live patmid: a dimension on the last copy waits while the variable is smaller, its sketch accepted meanwhile.
    #[test]
    fn copies_a_smaller_value_hides_come_back_with_what_was_on_them() {
        let (mut d, _, c) = dimensioned();
        let was = d.clone();
        following(&mut d, 2.0);
        assert_eq!((circles(&d).len(), d.dimension_exprs.len(), d.dimension_tolerances.len(), d.glyph_offsets.len()), (2, 0, 0, 0));
        assert!(d.expressions().any(|e| e.text == "#gap") && d.expressions_mut().any(|e| e.text == "#gap"), "a rename reaches it");
        let mut d: SketchData = serde_json::from_str(&serde_json::to_string(&d).unwrap()).unwrap();
        following(&mut d, 1.0);
        following(&mut d, 3.0);
        assert_eq!(circles(&d), circles(&was).into_iter().filter(|(at, _)| at.0 < 3).collect());
        following(&mut d, 4.0);
        assert_eq!(circles(&d), circles(&was));
        assert_eq!(d.sketch.constraint(c).map(|c| &c.kind), was.sketch.constraint(c).map(|c| &c.kind));
        assert_eq!((&d.dimension_exprs, &d.dimension_labels, &d.dimension_tolerances, &d.glyph_offsets, &d.patterns), (&was.dimension_exprs, &was.dimension_labels, &was.dimension_tolerances, &was.glyph_offsets, &was.patterns));
        assert!(d.sketch.entities().map(|e| e.id).eq(was.sketch.entities().map(|e| e.id)) && d.sketch.constraints().map(|c| c.id).eq(was.sketch.constraints().map(|c| c.id)));
        // A larger value first: the two it adds go with the rest, and one hidden set holds them all.
        following(&mut d, 6.0);
        let six = circles(&d);
        following(&mut d, 2.0);
        following(&mut d, 6.0);
        assert_eq!((circles(&d), d.sketch.constraint(c).is_some()), (six, true));
    }

    #[test]
    fn hidden_copies_follow_what_changed_meanwhile() {
        let (mut d, wall, c) = dimensioned();
        let was = circles(&d);
        following(&mut d, 2.0);
        let spacing = d.sketch.constraints().find(|c| matches!(c.kind, ConstraintKind::Length { .. })).unwrap().id;
        d.sketch.set_dimension_value(spacing, 0.02).unwrap();
        d.sketch.solve();
        d.sketch.remove_entities(&[wall]);
        following(&mut d, 4.0);
        let now = circles(&d);
        assert_eq!(now.keys().copied().collect::<Vec<_>>(), [(0, 0), (2, 0), (4, 0), (6, 0)], "the spacing typed meanwhile");
        assert!(now.values().eq(was.values()));
        assert!(d.sketch.constraint(c).is_none() && d.dimension_exprs.is_empty(), "the line it went to is gone");
        // A count typed over the expression: the copies past it go for good.
        following(&mut d, 2.0);
        assert!(d.set_pattern_counts(1, 3, 1, 0.005));
        d.sketch.solve();
        assert_eq!((circles(&d)[&(4, 0)], d.patterns[0].hidden.is_none()), (was[&(2, 0)], true));
    }

    #[test]
    fn the_count_and_the_spacing_change_in_one_solve() {
        let mut d = patterned(3, 1);
        pin(&mut d);
        d.patterns[0].texts.count = count_text("#n");
        d.sketch.solve();
        let spacing = d.sketch.constraints().find(|c| matches!(c.kind, ConstraintKind::Length { .. })).unwrap().id;
        for (n, step) in [(6, 2), (2, 3), (5, 1), (3, 4), (6, 1), (2, 1), (4, 3)] {
            d.sketch.set_dimension_value(spacing, step as f64 * STEP.x).unwrap();
            following(&mut d, n as f64);
            assert_eq!(d.sketch.solve().status, noshape_sketch::SolveStatus::Solved, "{n} at {step}");
            assert_eq!(circles(&d).into_keys().collect::<Vec<_>>(), (0..n).map(|i| (i * step, 0)).collect::<Vec<_>>(), "{n} at {step}");
        }
    }

    #[test]
    fn a_circular_patterns_hidden_copies_come_back_to_their_places() {
        let mut d = SketchData::default();
        let c = d.sketch.add_circle(DVec2::new(0.02, 0.0), 0.002);
        let groups = d.sketch.circular_pattern_linked_groups(&[c], DVec2::ZERO, 4, TAU).unwrap();
        let instances = groups.iter().map(|g| g.iter().map(|e| e.0).collect()).collect();
        d.patterns.push(SketchPattern {
            id: 1, circular: true, seeds: vec![c.0], instances, count: 4, distance: 0.0, angle: TAU, center: [0.0; 2], second_count: 1,
            second_distance: 0.0, second_angle: 0.0, polygon: false, hidden: None,
            texts: PatternTexts { count: count_text("#n"), ..Default::default() },
        });
        d.sketch.solve();
        let places = |d: &SketchData| d.sketch.entities().filter_map(|e| match d.sketch.curve(e.id) {
            Some(Curve2::Circle { center, .. }) => Some((e.id, ((center.x * 1e6).round(), (center.y * 1e6).round()))),
            _ => None,
        }).collect::<Vec<_>>();
        let was = places(&d);
        for n in [2.0, 3.0, 2.0] {
            following(&mut d, n);
            let now = places(&d);
            assert_eq!(now.len(), n as usize);
            assert!(now.iter().zip(&was).all(|(a, b)| a.0 == b.0), "{n}: {now:?} {was:?}");
        }
        following(&mut d, 4.0);
        assert_eq!(places(&d), was);
    }

    /// A later value's copies are the same ones, whether others follow them or not.
    #[test]
    fn a_copy_made_has_the_same_id_at_every_larger_count() {
        let made = |nx: usize, ny: usize| {
            let mut d = patterned(3, 2);
            assert!(d.set_pattern_counts(1, nx, ny, 0.005));
            d.sketch.solve();
            circles(&d)
        };
        let (wide, high) = (made(6, 2), made(3, 5));
        assert!(made(4, 2).iter().all(|(at, id)| wide[at] == *id) && made(3, 3).iter().all(|(at, id)| high[at] == *id));
    }
}
