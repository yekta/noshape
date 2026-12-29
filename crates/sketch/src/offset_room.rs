//! Which curves of a chain of lines and arcs still have a copy at an offset's distance. As in live (hm1228-sk-ofsnotchout),
//! that is settled when the offset is made: a curve its neighbours leave no room gets none, and those two meet instead.

use std::f64::consts::PI;

use glam::DVec2;

use crate::Curve2;
use crate::offset::{JOINT, Link, run_on_crossings};

/// How finely the chain is walked from its own place to the distance: the curves go in the order they run out of room.
const STEPS: usize = 256;

/// What an offset has room for.
pub(crate) enum Room {
    /// Every curve has a copy, or too little is left to say.
    Whole,
    Part(Part),
    /// Nothing is left of an outline of lines.
    Nothing,
}

/// The curves with a copy, in the chain's order, and the corner each ends in where the next ones have none.
pub(crate) struct Part {
    pub left: Vec<usize>,
    pub corners: Vec<Option<DVec2>>,
}

#[derive(Clone, Copy)]
enum Track {
    Line { from: DVec2, dir: DVec2 },
    /// `turn` is 1 run counter-clockwise, -1 clockwise.
    Arc { center: DVec2, radius: f64, turn: f64 },
}

impl Track {
    fn of(link: &Link) -> Option<Track> {
        match link.curve {
            Curve2::Line { a, b } => {
                let (from, to) = if link.forward { (a, b) } else { (b, a) };
                Some(Track::Line { from, dir: (to - from).try_normalize()? })
            }
            Curve2::Arc { center, radius, .. } => Some(Track::Arc { center, radius, turn: if link.forward { 1.0 } else { -1.0 } }),
            _ => None,
        }
    }

    fn radius(self, by: f64) -> f64 {
        match self {
            Track::Line { .. } => f64::INFINITY,
            Track::Arc { radius, turn, .. } => radius - turn * by,
        }
    }

    fn whole(self, by: f64) -> Curve2 {
        match self {
            Track::Line { from, dir } => Curve2::Line { a: from + dir.perp() * by, b: from + dir.perp() * by + dir },
            Track::Arc { center, .. } => Curve2::Circle { center, radius: self.radius(by) },
        }
    }

    /// The way it runs at `p` on it.
    fn ahead(self, p: DVec2) -> DVec2 {
        match self {
            Track::Line { dir, .. } => dir,
            Track::Arc { center, turn, .. } => (p - center).perp().normalize_or_zero() * turn,
        }
    }

    /// How far it runs from `a` to `b`, nearest to `before`.
    fn run(self, a: DVec2, b: DVec2, by: f64, before: f64) -> f64 {
        match self {
            Track::Line { dir, .. } => (b - a).dot(dir),
            Track::Arc { center, turn, .. } => {
                let turned = (a - center).angle_to(b - center) * turn;
                let last = before / self.radius(by);
                (turned + ((last - turned) / (2.0 * PI)).round() * 2.0 * PI) * self.radius(by)
            }
        }
    }
}

/// The joint after a curve that still has a copy.
#[derive(Clone, Copy)]
struct Joint {
    /// Where the chain itself has it, while the two are neighbours there.
    vertex: Option<DVec2>,
    /// The curve last taken out between the two.
    gone: Option<usize>,
    at: Ends,
}

/// The end of the curve before a joint and the start of the one after it.
type Ends = (DVec2, DVec2);

struct Walk<'a> {
    tracks: &'a [Track],
    closed: bool,
    /// An arc round every outer corner instead of a sharp one.
    round: bool,
    left: Vec<usize>,
    joints: Vec<Joint>,
    runs: Vec<f64>,
}

impl Walk<'_> {
    fn crossing(&self, a: usize, b: usize, by: f64, near: DVec2) -> Option<DVec2> {
        let found = run_on_crossings(&self.tracks[a].whole(by), &self.tracks[b].whole(by));
        found.into_iter().min_by(|p, q| p.distance_squared(near).total_cmp(&q.distance_squared(near)))
    }

    /// Joint `k` at the distance `by`; none when two lines run back beside each other.
    fn joint(&self, k: usize, by: f64) -> Option<Ends> {
        let (a, b) = (self.left[k], self.left[(k + 1) % self.left.len()]);
        let j = self.joints[k];
        let own = |t: usize, v: DVec2| v + self.tracks[t].ahead(v).perp() * by;
        if let Some(v) = j.vertex {
            let (t1, t2) = (self.tracks[a].ahead(v), self.tracks[b].ahead(v));
            let apart = (own(a, v), own(b, v));
            let turn = t1.perp_dot(t2);
            if turn.abs() < 1e-9 || (self.round && turn * by < 0.0) {
                return Some(apart);
            }
            return Some(self.crossing(a, b, by, (j.at.0 + j.at.1) / 2.0).map_or(apart, |p| (p, p)));
        }
        if let Some(p) = self.crossing(a, b, by, j.at.0) {
            return Some((p, p));
        }
        let (Track::Line { from: p, dir: u }, Track::Line { from: q, dir: v }) = (self.tracks[a], self.tracks[b]) else { return Some(j.at) };
        if u.dot(v) < 0.0 || (q - p).perp_dot(u).abs() > JOINT {
            return None;
        }
        let p = self.crossing(a, j.gone?, by, j.at.0)?;
        Some((p, p))
    }

    fn joints(&self) -> usize {
        if self.closed { self.left.len() } else { self.left.len() - 1 }
    }

    /// Takes the `k`th curve out; the two beside it have a joint from now on.
    fn take_out(&mut self, k: usize) {
        let before = (k + self.left.len() - 1) % self.left.len();
        self.joints[before] = Joint { vertex: None, gone: Some(self.left[k]), at: (self.joints[before].at.0, self.joints[k].at.1) };
        self.left.remove(k);
        self.joints.remove(k);
        self.runs.remove(k);
    }

    /// What goes where two lines run back beside each other after joint `k`: the second one, but at an open chain's end the
    /// shorter one, with the other unless that is over twice as long.
    fn beside(&self, k: usize) -> Vec<usize> {
        let n = self.left.len();
        let next = (k + 1) % n;
        if self.closed || (k > 0 && next + 1 < n) {
            return vec![if next == 0 { k } else { next }];
        }
        let (short, long) = if self.runs[k] < self.runs[next] { (k, next) } else { (next, k) };
        if self.runs[long] > 2.0 * self.runs[short] { vec![short] } else { vec![next, k] }
    }

    /// Moves every joint to `by`. The curves that run out of room first on the way, if any do, the last one first.
    fn step(&self, by: f64) -> Result<(Vec<Ends>, Vec<f64>), Vec<usize>> {
        let n = self.left.len();
        let mut at = Vec::with_capacity(n);
        for k in 0..self.joints() {
            let Some(p) = self.joint(k, by) else { return Err(self.beside(k)) };
            at.push(p);
        }
        if !self.closed {
            let j = self.joints[n - 1].at;
            at.push(j);
        }
        let mut runs = Vec::with_capacity(n);
        let mut first: Option<(f64, usize)> = None;
        for (k, &t) in self.left.iter().enumerate() {
            if !self.closed && (k == 0 || k + 1 == n) {
                runs.push(self.runs[k]);
                continue;
            }
            let run = if self.tracks[t].radius(by) > JOINT { self.tracks[t].run(at[(k + n - 1) % n].1, at[k].0, by, self.runs[k]) } else { 0.0 };
            if run <= JOINT {
                let share = self.runs[k] / (self.runs[k] - run).max(JOINT);
                first = first.filter(|f| f.0 <= share).or(Some((share, k)));
            }
            runs.push(run);
        }
        match first {
            Some((_, k)) => Err(vec![k]),
            None => Ok((at, runs)),
        }
    }
}

/// What is left of `chain` offset to the left by `d`.
pub(crate) fn room(chain: &[Link], closed: bool, round: bool, d: f64) -> Room {
    let Some(tracks) = chain.iter().map(Track::of).collect::<Option<Vec<_>>>() else { return Room::Whole };
    let ends: Vec<Ends> = chain.iter().map(|l| if l.forward { (l.curve.start_point(), l.curve.end_point()) } else { (l.curve.end_point(), l.curve.start_point()) }).collect();
    if chain.len() < 3 {
        return Room::Whole;
    }
    let joints = ends.iter().map(|e| Joint { vertex: Some(e.1), gone: None, at: (e.1, e.1) }).collect();
    let mut walk = Walk { tracks: &tracks, closed, round, left: (0..chain.len()).collect(), joints, runs: chain.iter().map(|l| l.curve.length()).collect() };
    for step in 1..=STEPS {
        let by = d * step as f64 / STEPS as f64;
        loop {
            match walk.step(by) {
                Ok((at, runs)) => {
                    for (j, at) in walk.joints.iter_mut().zip(at) {
                        j.at = at;
                    }
                    walk.runs = runs;
                    break;
                }
                Err(out) if walk.left.len() > if closed { 3 } else { out.len() } => out.into_iter().for_each(|k| walk.take_out(k)),
                Err(_) if closed && !round && tracks.iter().all(|t| matches!(t, Track::Line { .. })) => return Room::Nothing,
                Err(_) => return Room::Whole,
            }
        }
    }
    if walk.left.len() == chain.len() {
        return Room::Whole;
    }
    let corners = walk.joints.iter().map(|j| j.vertex.is_none().then_some(j.at.0)).collect();
    Room::Part(Part { left: walk.left, corners })
}
