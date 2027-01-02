//! A crash in an assembly's evaluation (a bug of ours) becomes an error of the item behind it: the rest still solves.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use super::super::{Assembly, InstanceId, MateId, SubassemblyLock};
use super::{AssemblyEvaluator, AssemblyResult, Frame, InstanceNode, LeafInstance, Prepared, SolveOptions, Solved, frame_to_placement, placement_to_frame};
use crate::document::Document;

pub const CRASHED: &str = "Internal error while solving this assembly";

/// How many items may be left out before the evaluation gives up.
const MOST: usize = 16;

/// What can be left out of an evaluation, each after what it rests on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Item {
    Instance(InstanceId),
    /// The subassembly's own mates in this solve (left out: it is rigid).
    Flexible(InstanceId),
    Group(MateId),
    Connector(MateId),
    Pattern(MateId),
    Mate(MateId),
    Relation(MateId),
}

fn items(asm: &Assembly) -> Vec<Item> {
    let on = asm.instances.iter().filter(|i| !i.suppressed);
    let mut out: Vec<Item> = on.clone().map(|i| Item::Instance(i.id)).collect();
    out.extend(on.filter(|i| i.lock.is_flexible() && matches!(i.source, super::super::InstanceSource::Assembly { .. })).map(|i| Item::Flexible(i.id)));
    out.extend(asm.groups.iter().filter(|g| !g.suppressed).map(|g| Item::Group(g.id)));
    out.extend(asm.connectors.iter().filter(|c| !c.suppressed).map(|c| Item::Connector(c.id)));
    out.extend(asm.patterns.iter().filter(|p| !p.suppressed).map(|p| Item::Pattern(p.id)));
    out.extend(asm.mates.iter().filter(|m| !m.suppressed).map(|m| Item::Mate(m.id)));
    out.extend(asm.relations.iter().filter(|r| !r.suppressed).map(|r| Item::Relation(r.id)));
    out
}

fn without(asm: &Assembly, off: &[Item]) -> Assembly {
    let mut a = asm.clone();
    for i in &mut a.instances {
        i.suppressed |= off.contains(&Item::Instance(i.id));
        if off.contains(&Item::Flexible(i.id)) {
            i.lock = SubassemblyLock::Current;
        }
    }
    a.groups.iter_mut().for_each(|g| g.suppressed |= off.contains(&Item::Group(g.id)));
    a.connectors.iter_mut().for_each(|c| c.suppressed |= off.contains(&Item::Connector(c.id)));
    a.patterns.iter_mut().for_each(|p| p.suppressed |= off.contains(&Item::Pattern(p.id)));
    a.mates.iter_mut().for_each(|m| m.suppressed |= off.contains(&Item::Mate(m.id)));
    a.relations.iter_mut().for_each(|r| r.suppressed |= off.contains(&Item::Relation(r.id)));
    a
}

/// The items to leave out so that `crashes` no longer does: each the last of the shortest run that crashes. `None`: it
/// crashes with nothing in, or with too many.
fn behind(all: &[Item], known: &[Item], mut crashes: impl FnMut(&[Item]) -> bool) -> Option<Vec<Item>> {
    let known: Vec<Item> = known.iter().filter(|i| all.contains(i)).copied().collect();
    if !known.is_empty() && !crashes(&known) {
        return Some(known);
    }
    let mut off: Vec<Item> = Vec::new();
    while off.len() < MOST {
        let rest: Vec<Item> = all.iter().filter(|i| !off.contains(i)).copied().collect();
        let mut first = |k: usize| crashes(&[&off[..], &rest[k..]].concat());
        if first(0) {
            return None;
        }
        let (mut fine, mut bad) = (0, rest.len());
        while bad - fine > 1 {
            let mid = (fine + bad) / 2;
            if first(mid) { bad = mid } else { fine = mid }
        }
        off.push(*rest.get(bad.checked_sub(1)?)?);
        if !crashes(&off) {
            return Some(off);
        }
    }
    None
}

pub(super) type Flattened = (Vec<LeafInstance>, Vec<InstanceNode>, Prepared);

impl Prepared {
    /// Solve from the stored (or `opts.start`) placements. A crash leaves every part where it started.
    pub fn solve(&self, opts: &SolveOptions) -> Solved {
        catch_unwind(AssertUnwindSafe(|| {
            assert!(!self.faulty, "a crash made on purpose");
            self.solve_from(opts)
        }))
        .unwrap_or_else(|_| self.unsolved(opts))
    }

    fn unsolved(&self, opts: &SolveOptions) -> Solved {
        let top = |id: InstanceId| self.start_of(id, opts).unwrap_or_default();
        let mut poses: Vec<Frame> = self.reps.iter().map(|id| top(*id)).collect();
        for (b, key, q) in &self.nested_bodies {
            let q = opts.nested_start.as_ref().and_then(|n| n.get(key)).map(placement_to_frame).unwrap_or(*q);
            poses[*b] = top(key[0]).mul(&q);
        }
        let in_sub = |key: &[InstanceId], b: usize, off: &Frame| frame_to_placement(&top(key[0]).inverse().mul(&poses[b].mul(off)));
        Solved {
            placements: self.instances.iter().map(|(id, p)| (*id, opts.start.as_ref().and_then(|s| s.get(id)).copied().unwrap_or(*p))).collect(),
            nested: self.nested_body_of.iter().map(|(key, (b, off))| (key.clone(), in_sub(key, *b, off))).collect(),
            crashed: true,
            ..Default::default()
        }
    }

    /// The items left out after a crash, in error.
    fn mark(&mut self, nodes: &mut [InstanceNode], asm: &Assembly, off: &[Item]) {
        let mut error = |ids: &[InstanceId]| nodes.iter_mut().filter(|n| ids.contains(&n.path[0])).for_each(|n| n.error = Some(CRASHED.into()));
        for item in off {
            match *item {
                Item::Instance(id) => {
                    self.inactive_instances.remove(&id);
                    error(&[id]);
                }
                Item::Flexible(id) => error(&[id]),
                Item::Group(id) => error(&asm.groups.iter().filter(|g| g.id == id).flat_map(|g| g.instances.clone()).collect::<Vec<_>>()),
                Item::Connector(id) => self.failed_connectors.push((id, CRASHED.into())),
                Item::Pattern(id) => self.failed_patterns.push((id, CRASHED.into())),
                Item::Mate(id) => {
                    self.inactive_mates.remove(&id);
                    self.failed_mates.push((id, CRASHED.into()));
                }
                Item::Relation(id) => self.failed_relations.push((id, CRASHED.into())),
            }
        }
    }
}

impl AssemblyEvaluator {
    /// Full evaluation: prepare, solve, build display.
    pub fn evaluate(&mut self, doc: &Document, assembly: &Assembly, opts: &SolveOptions, explode: Option<usize>) -> AssemblyResult {
        let whole = catch_unwind(AssertUnwindSafe(|| {
            crash_if_asked(Stage::Whole, assembly);
            self.evaluate_inner(doc, assembly, opts, explode)
        }));
        whole.unwrap_or_else(|_| {
            self.evaluating = false;
            self.forget_evaluation();
            AssemblyResult { crashed: true, ..Default::default() }
        })
    }

    fn try_prepare(&mut self, doc: &Document, asm: &Assembly, visited: &mut Vec<u64>) -> Option<Flattened> {
        let (deep, depth) = (self.deep.clone(), visited.len());
        let made = catch_unwind(AssertUnwindSafe(|| {
            crash_if_asked(Stage::Prepare, asm);
            let mut made = self.prepare_inner(doc, asm, visited);
            made.2.faulty = faulty(Stage::Solve, asm);
            made
        }));
        if made.is_err() {
            self.deep = deep;
            visited.truncate(depth);
        }
        made.ok()
    }

    /// [`Self::prepare_inner`], what crashes it left out and in error.
    pub(super) fn prepare(&mut self, doc: &Document, asm: &Assembly, visited: &mut Vec<u64>) -> Flattened {
        if let Some(made) = self.try_prepare(doc, asm, visited) {
            return made;
        }
        let known = self.crashers.clone();
        let off = behind(&items(asm), &known, |off| self.try_prepare(doc, &without(asm, off), visited).is_none());
        self.left_out(doc, asm, off, visited)
    }

    /// [`Self::prepare`] and its solve, what crashes either left out and in error.
    pub(super) fn prepare_and_solve(&mut self, doc: &Document, asm: &Assembly, opts: &SolveOptions) -> (Flattened, Solved) {
        let mut visited = Vec::new();
        let made = self.prepare(doc, asm, &mut visited);
        let solved = made.2.solve(opts);
        if !solved.crashed {
            return (made, solved);
        }
        let known = self.crashers.clone();
        let off = behind(&items(asm), &known, |off| self.try_prepare(doc, &without(asm, off), &mut visited).is_none_or(|m| m.2.solve(opts).crashed));
        let made = self.left_out(doc, asm, off, &mut visited);
        let solved = made.2.solve(opts);
        (made, solved)
    }

    fn left_out(&mut self, doc: &Document, asm: &Assembly, off: Option<Vec<Item>>, visited: &mut Vec<u64>) -> Flattened {
        let off = off.unwrap_or_else(|| items(asm).into_iter().filter(|i| !matches!(i, Item::Instance(_))).collect());
        log::error!("an assembly's evaluation crashed; left out: {off:?}");
        let (leaves, mut nodes, mut prepared) = self.prepare_inner(doc, &without(asm, &off), visited);
        prepared.mark(&mut nodes, asm, &off);
        prepared.left_out = true;
        off.iter().filter(|i| !self.crashers.contains(i)).copied().collect::<Vec<_>>().into_iter().for_each(|i| self.crashers.push(i));
        (leaves, nodes, prepared)
    }
}

/// Where a test makes an evaluation crash.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Prepare,
    Solve,
    /// Past what leaving items out can cure.
    Whole,
    /// The bill of materials.
    Table,
}

static FAULTY: AtomicBool = AtomicBool::new(false);
static FAULTS: Mutex<Vec<(Stage, String)>> = Mutex::new(Vec::new());

/// Tests only: every evaluation with a mate, pattern or instance called `name` in it crashes.
#[doc(hidden)]
pub fn crash_on_purpose(stage: Stage, name: &str) {
    FAULTS.lock().unwrap_or_else(|e| e.into_inner()).push((stage, name.into()));
    FAULTY.store(true, Ordering::Release);
}

pub(in crate::assembly) fn crash_if_asked(stage: Stage, asm: &Assembly) {
    assert!(!faulty(stage, asm), "a crash made on purpose");
}

fn faulty(stage: Stage, asm: &Assembly) -> bool {
    if !FAULTY.load(Ordering::Acquire) {
        return false;
    }
    let faults = FAULTS.lock().unwrap_or_else(|e| e.into_inner());
    let hit = |suppressed: bool, name: &String| !suppressed && faults.iter().any(|(s, n)| *s == stage && n == name);
    asm.mates.iter().any(|m| hit(m.suppressed, &m.name))
        || asm.patterns.iter().any(|p| hit(p.suppressed, &p.name))
        || asm.instances.iter().any(|i| hit(i.suppressed, &i.name))
}
