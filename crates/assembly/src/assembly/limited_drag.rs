//! A drag past a mate's limits: the pose inside them that brings the held point nearest the pointer on screen, turned the
//! least (live hm1228-asm-draglim-planar, -pinlim: the mate point stops at the limit, then the part turns about it).

use super::MateType;
use super::solver::{Frame, SolverMate, mate_values};
use glam::{DMat3, DQuat, DVec2, DVec3};
use nalgebra::{Matrix2x3, Vector2, Vector3};
use std::f64::consts::PI;

const STEP: f64 = PI / 180.0;
const LANDED: f64 = 1e-7;
/// A slide seen this near end on (its length on screen per unit) doesn't follow the pointer.
const END_ON: f64 = 0.05;
const UNDER_POINTER_FIRST: f64 = 1e3;

/// The one dragged part, held to a fixed one by `m` alone.
pub(super) struct LimitedDrag {
    /// Between body 0, the fixed one, and body 1, the dragged one.
    pub m: SolverMate,
    /// Both at the drag's start.
    pub poses: [Frame; 2],
    /// The held point at the start and where the pointer has it now.
    pub held: DVec3,
    pub target: DVec3,
    pub view: DVec3,
}

struct Reach {
    miss: f64,
    slid: f64,
    values: DVec3,
    pose: Frame,
}

/// What the mate leaves free: its turn from the start and its slides, each within the limits.
struct Free {
    turns: bool,
    slides: [bool; 3],
    start: DVec3,
    range: (f64, f64),
    bounds: [(f64, f64); 3],
}

impl LimitedDrag {
    /// `None`: the mate has no numeric limit, or a type or part this doesn't cover.
    fn free(&self) -> Option<Free> {
        let (turns, slides): (bool, [bool; 3]) = match self.m.kind {
            MateType::Revolute => (true, [false; 3]),
            MateType::Slider => (false, [false, false, true]),
            MateType::Cylindrical => (true, [false, false, true]),
            MateType::PinSlot => (true, [true, false, false]),
            MateType::Planar => (true, [true, true, false]),
            MateType::Parallel => (true, [true; 3]),
            _ => return None,
        };
        if !self.m.hold.is_empty() || !self.m.extra.is_empty() || !self.m.limits.iter().any(|l| l.0 < 4) {
            return None;
        }
        let start = mate_values(&self.poses, &self.m);
        let limit = |i: usize| {
            let l = self.m.limits.iter().find(|l| l.0 == i);
            let (lo, hi) = (l.and_then(|l| l.1).unwrap_or(f64::NEG_INFINITY), l.and_then(|l| l.2).unwrap_or(f64::INFINITY));
            (lo.min(start[i]), hi.max(start[i]))
        };
        let bounds: [(f64, f64); 3] = std::array::from_fn(|i| if slides[i] { limit(i + 1) } else { (start[i + 1], start[i + 1]) });
        let range = if turns { self.turn_range(start[0], limit(0)) } else { (0.0, 0.0) };
        Some(Free { turns, slides, start: DVec3::new(start[1], start[2], start[3]), range, bounds })
    }

    /// `None`: the mate has no numeric limit, or the nearest pose isn't at one.
    pub fn nearest(&self) -> Option<Frame> {
        let Free { turns, slides, start, range, bounds } = self.free()?;
        let at = |turn: f64| self.reach(turn, start, &bounds);
        let turn = descend(|t| at(t).miss, range);
        let best = at(turn);
        let stopped = |v: f64, (lo, hi): (f64, f64)| (v - lo).abs() < 1e-9 || (v - hi).abs() < 1e-9;
        let turn_stopped = turns && self.m.limits.iter().any(|l| l.0 == 0) && stopped(turn, range);
        let slide_stopped = (0..3).any(|i| slides[i] && stopped(best.values[i], bounds[i]));
        (turn_stopped || slide_stopped).then_some(best.pose)
    }

    /// The part moved on from `poses` by `slide`, in the plane of the screen: its mate point goes as near there as the
    /// limits and the held point under the pointer let it, the turn free (live hm1228-asm-draglim-parallel).
    pub fn slid_on(&self, slide: DVec3) -> Option<Frame> {
        let Free { range, bounds, .. } = self.free()?;
        let at = |turn: f64| {
            let pose = self.turned(turn).0;
            let v = self.values(Frame::new(pose.origin + slide, pose.rotation));
            self.reach(turn, DVec3::new(v[1], v[2], v[3]), &bounds)
        };
        let turn = descend(|t| { let r = at(t); r.slid + UNDER_POINTER_FIRST * r.miss }, range);
        Some(at(turn).pose)
    }

    fn turned(&self, turn: f64) -> (Frame, DVec3) {
        let own = if self.m.a == 1 { &self.m.a_local } else { &self.m.b_local };
        let start = self.poses[1];
        let mate = start.mul(own);
        let q = DQuat::from_axis_angle(mate.rotation * DVec3::Z, turn);
        let about = |p: DVec3| mate.origin + q * (p - mate.origin);
        (Frame::new(about(start.origin), q * start.rotation), about(self.held))
    }

    fn values(&self, pose: Frame) -> [f64; 4] {
        mate_values(&[self.poses[0], pose], &self.m)
    }

    /// The turns from the start that keep the mate's angle, `angle` there, within its limits.
    fn turn_range(&self, angle: f64, (lo, hi): (f64, f64)) -> (f64, f64) {
        let ahead = self.values(self.turned(1e-3).0)[0] - angle;
        let with = (ahead > 0.0) == (ahead.abs() < 1.0);
        let (from, to) = if with { (lo - angle, hi - angle) } else { (angle - hi, angle - lo) };
        (from.max(-PI), to.min(PI))
    }

    /// The part turned by `turn`, slid within `bounds` to the pointer or as near it as they allow, from `start` the least.
    fn reach(&self, turn: f64, start: DVec3, bounds: &[(f64, f64); 3]) -> Reach {
        let (pose, held) = self.turned(turn);
        let slid = |by: DVec3| {
            let v = self.values(Frame::new(pose.origin + by, pose.rotation));
            DVec3::new(v[1], v[2], v[3])
        };
        let base = slid(DVec3::ZERO);
        // The mate's slides are linear in the part's: a unit move along each axis tells them.
        let per_value = DMat3::from_cols(slid(DVec3::X) - base, slid(DVec3::Y) - base, slid(DVec3::Z) - base).inverse();
        let n = self.view.normalize();
        let right = n.any_orthonormal_vector();
        let up = n.cross(right);
        let on_screen = |v: DVec3| DVec2::new(v.dot(right), v.dot(up));
        let off = on_screen(held + per_value * (start - base) - self.target);
        let along: [DVec2; 3] = std::array::from_fn(|i| on_screen(per_value.col(i)));
        let mut best: Option<(f64, f64, DVec3)> = None;
        for case in 0..27 {
            let ends = [case % 3, case / 3 % 3, case / 9];
            let Some(by) = slide_to(off, &along, start, bounds, ends) else { continue };
            let miss = (off + along[0] * by.x + along[1] * by.y + along[2] * by.z).length();
            if best.is_none_or(|(m, far, _)| miss < m - 1e-10 || (miss < m + 1e-10 && by.length() < far)) {
                best = Some((miss, by.length(), by));
            }
        }
        let (miss, slid, by) = best.unwrap_or((off.length(), 0.0, DVec3::ZERO));
        let values = start + by;
        Reach { miss, slid, values, pose: Frame::new(pose.origin + per_value * (values - base), pose.rotation) }
    }
}

/// The least slides from `start` that undo `off`, each held at its lower end (1), its upper one (2) or free (0); `None`
/// when an end is open or a free one leaves its bounds.
fn slide_to(off: DVec2, along: &[DVec2; 3], start: DVec3, bounds: &[(f64, f64); 3], ends: [usize; 3]) -> Option<DVec3> {
    let mut by = DVec3::ZERO;
    let mut left = -off;
    let mut free = Matrix2x3::zeros();
    for i in 0..3 {
        let (lo, hi) = bounds[i];
        match ends[i] {
            0 if lo == hi => return None,
            0 => free.set_column(i, &Vector2::new(along[i].x, along[i].y)),
            end => {
                by[i] = (if end == 1 { lo } else { hi }) - start[i];
                left -= along[i] * by[i];
            }
        }
    }
    if !by.is_finite() {
        return None;
    }
    let slid: Vector3<f64> = free.pseudo_inverse(END_ON).ok()? * Vector2::new(left.x, left.y);
    for i in (0..3).filter(|&i| ends[i] == 0) {
        by[i] = slid[i];
        let at = start[i] + by[i];
        if at < bounds[i].0 - 1e-12 || at > bounds[i].1 + 1e-12 {
            return None;
        }
    }
    Some(by)
}

/// The turn nearest 0 in `range` where `miss` is zero, or its first low going down from 0.
fn descend(miss: impl Fn(f64) -> f64, range: (f64, f64)) -> f64 {
    let step = |t: f64, by: f64| (t + by).clamp(range.0, range.1);
    let (mut turn, mut now) = (0.0, miss(0.0));
    if now <= LANDED {
        return turn;
    }
    let by = if miss(step(0.0, STEP)) < miss(step(0.0, -STEP)) { STEP } else { -STEP };
    loop {
        let next = step(turn, by);
        let m = miss(next);
        if m <= LANDED {
            return first_zero(&miss, turn, next);
        }
        if m >= now {
            break;
        }
        (turn, now) = (next, m);
    }
    let (mut a, mut b) = (step(turn, -STEP), step(turn, STEP));
    for _ in 0..40 {
        let (p, q) = (a + (b - a) / 3.0, b - (b - a) / 3.0);
        if miss(p) <= miss(q) { b = q } else { a = p }
    }
    let low = (a + b) / 2.0;
    [range.0, range.1, turn].into_iter().filter(|t| (t - low).abs() < STEP).fold(low, |l, t| if miss(t) <= miss(l) { t } else { l })
}

fn first_zero(miss: &impl Fn(f64) -> f64, mut off: f64, mut on: f64) -> f64 {
    for _ in 0..40 {
        let mid = (off + on) / 2.0;
        if miss(mid) <= LANDED { on = mid } else { off = mid }
    }
    on
}

#[cfg(test)]
mod tests {
    use super::*;

    const MM: f64 = 1e-3;
    const PIXEL: f64 = 0.064755 * MM;

    /// The pointer's whole pixels from the press, the mate point's move in mm and the turn in degrees, as live had them.
    type Seen = (i32, i32, f64, f64, f64, f64);

    /// Drags a block turned over on a Parallel mate, X and Y within 0 to 10 mm (its Y runs down), picked first in it, by a point beside its mate's axis.
    fn assert_follows(steps: &[Seen], turn_within: f64) {
        let view = DVec3::new(-0.75f64.sqrt() / 2.0, 0.75, -0.5);
        let up = DVec3::new(-0.25, 0.75f64.sqrt() / 2.0, 0.75f64.sqrt());
        let right = view.cross(up);
        let m = SolverMate {
            kind: MateType::Parallel,
            a: 1,
            b: 0,
            limits: vec![(1, Some(0.0), Some(10.0 * MM)), (2, Some(0.0), Some(10.0 * MM))],
            ..Default::default()
        };
        let over = Frame::new(DVec3::ZERO, DQuat::from_rotation_x(PI));
        let grabbed = DVec3::new(-1.07, 1.91, 0.0) * MM;
        let mut drag = LimitedDrag { m, poses: [Frame::default(), over], held: grabbed, target: grabbed, view };
        let mut asked = DVec3::ZERO;
        for &(px, py, x, y, z, turn) in steps {
            let to = (right * f64::from(px) - up * f64::from(py)) * PIXEL;
            drag.held = drag.poses[1].transform_point(over.inverse().transform_point(grabbed));
            drag.target = grabbed + to;
            let part = drag.slid_on(to - asked).expect("the mate has limits");
            let off = (part.origin / MM - DVec3::new(x, y, z)).length();
            assert!(off < 0.3, "{px}, {py}: the mate point is {off:.2} mm from live's, at {} mm", part.origin / MM);
            let ahead = part.rotation * DVec3::X;
            let turned = ahead.y.atan2(ahead.x).to_degrees();
            assert!((turned - turn).abs() < turn_within, "{px}, {py}: turned {turned:.1} deg, live {turn}");
            (drag.poses[1], asked) = (part, to);
        }
    }

    /// Live hm1228-asm-draglim-parallel t1 s48 to s66: Y stays at its limit, the part turns, then stops at X's too.
    #[test]
    fn a_parallel_drag_slides_along_its_limit_and_turns_as_live() {
        assert_follows(&[
            (27, 8, 1.60, 0.00, -0.12, -10.0), (36, 10, 2.11, 0.00, -0.10, -13.0), (45, 13, 2.65, 0.00, -0.15, -17.0), (54, 16, 3.18, 0.00, -0.20, -20.0),
            (63, 18, 3.75, 0.00, -0.16, -22.0), (72, 21, 4.30, 0.00, -0.20, -26.0), (82, 23, 4.88, 0.00, -0.14, -30.0), (91, 26, 5.42, 0.00, -0.16, -33.0),
            (100, 29, 5.96, 0.00, -0.18, -37.0), (109, 31, 6.48, 0.00, -0.12, -41.0), (118, 34, 7.02, 0.00, -0.12, -46.0), (127, 37, 7.72, 0.00, -0.16, -45.0),
            (136, 39, 8.29, 0.00, -0.08, -49.0), (145, 42, 8.87, 0.00, -0.09, -52.0), (154, 45, 9.47, 0.00, -0.09, -55.0), (164, 47, 10.00, 0.00, 0.11, -64.0),
            (173, 50, 10.00, 0.00, 0.41, -89.0), (182, 52, 10.00, 0.00, 0.26, -89.0), (191, 55, 10.00, 0.00, -0.13, -89.0),
        ], 4.0);
    }

    /// The same take's s124 to s128: X at its limit. Live's own turn jumps about there, by up to 12 deg a step.
    #[test]
    fn a_parallel_drag_the_other_way_leaves_the_limit_as_live() {
        assert_follows(&[
            (-25, -7, 0.00, -0.43, 1.02, 40.0), (-33, -10, 0.00, -0.60, 1.60, 56.0), (-42, -12, 0.00, -1.03, 2.51, 83.0), (-50, -14, 0.00, -2.29, 3.03, 71.0),
            (-58, -17, 0.00, -3.11, 3.91, 83.0),
        ], 13.0);
    }

    /// Inside the limits it slides without turning (the same take's s158, s162).
    #[test]
    fn a_parallel_drag_inside_its_limits_only_slides() {
        assert_follows(&[(12, 27, 1.10, -0.35, -1.53, 0.0), (28, 63, 2.52, -0.83, -3.54, 0.0)], 0.01);
    }
}
