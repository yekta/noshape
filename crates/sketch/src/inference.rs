//! Snapping / inference for interactive sketching (pure functions).
//!
//! Given the cursor position, the active tool and the existing geometry,
//! [`infer`] returns ranked candidates (endpoint, midpoint, center,
//! quadrant, on-curve, horizontal/vertical alignment, and anchor-relative
//! horizontal / vertical / perpendicular / parallel / tangent hints), each
//! with the constraints that should be auto-created if the user clicks.

use crate::constraints::ConstraintKind;
use crate::entities::{EntityKind, Geometry};
use crate::geom::Curve2;
use crate::ids::EntityId;
use crate::sketch::Sketch;
use glam::DVec2;
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

/// The active sketch tool (affects which anchor-relative hints are offered).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SketchTool {
    #[default]
    Select,
    Point,
    Line,
    Rectangle,
    Circle,
    Arc,
    TangentArc,
    Spline,
    Other,
}

/// Inference query parameters.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InferenceContext {
    pub tool: SketchTool,
    /// Previous click of the current tool (e.g. line start), if any.
    pub anchor: Option<DVec2>,
    /// Existing point entity at the anchor (e.g. the end of the previous
    /// line when chaining), used for perpendicular/tangent hints.
    pub anchor_point: Option<EntityId>,
    /// Snap radius in sketch units (pixels / zoom).
    pub snap_radius: f64,
    /// Angular tolerance for horizontal/vertical/parallel/perpendicular hints.
    pub angle_tolerance: f64,
    /// How near a point's x or y aligns with another's (None: the snap radius). Set for places given exactly, not clicked.
    #[serde(default)]
    pub align_radius: Option<f64>,
    /// Entities to ignore (the geometry being created or dragged).
    pub exclude: Vec<EntityId>,
    /// Offer the sketch origin as a snap point and for horizontal /
    /// vertical alignment (Onshape's always-on origin inferences). Its
    /// constraints reference [`ORIGIN`], which the caller replaces with a
    /// real (fixed) point when the click is placed.
    #[serde(default)]
    pub origin: bool,
    /// The pointer snapped onto the origin since the tool started: it then wins an exact alignment tie with a point
    /// (live qa5 (10-25 p1): approached from the origin, a second point level with the first is Horizontal with the
    /// Origin), which it otherwise loses (live2 hm1221-ptcircref2 180°: Horizontal with the 0° point).
    #[serde(default)]
    pub origin_woken: bool,
    /// "Woken" entities: curves and points the cursor recently passed over.
    /// Lines give parallel / perpendicular hints for the line being drawn
    /// even when they don't touch it; points give horizontal / vertical
    /// alignment, which other points don't (Onshape's wake-up inferences,
    /// behaviours "skb (10-25) sketch inference").
    #[serde(default)]
    pub woken: Vec<EntityId>,
    /// Woken points outside the sketch (a woken model edge's ends, live2 wake-parallel): horizontal / vertical
    /// alignment as a woken point's, under a placeholder id the caller replaces when the click is placed.
    #[serde(default)]
    pub woken_at: Vec<(EntityId, DVec2)>,
    /// The lines the pointer passed on its way to the line's start (not since): a level line across one drawn downward is
    /// Perpendicular to it, else Horizontal (live2 hm1225-lowpath).
    #[serde(default)]
    pub passed: Vec<EntityId>,
    /// "Show constraints" is on: a level line across an upright one ending level with the Origin stays Horizontal (live2
    /// hm1225-lowicons).
    #[serde(default)]
    pub constraints_shown: bool,
    /// The view's projection of the plane: reach measured on screen (live's), not in the sketch. None: in the sketch
    /// (the agent API's headless editor, tests).
    #[serde(default)]
    pub screen: Option<crate::geom::ScreenMetric>,
    /// Entities with ids below this were in the sketch when it was opened (a re-entered sketch): unless woken since,
    /// a line of theirs gives no Perpendicular to a start near it (live sk36-trim-rect-top-dims s58: Vertical 28 px
    /// off a rectangle's bottom midpoint).
    #[serde(default)]
    pub opened_below: Option<u32>,
    /// A line's start took a Horizontal / Vertical with a point: square to a line beside it, the line is Vertical
    /// (live ev1211-trim-held-drag-undo-redo s17: from (15.1, 0) level with the origin, 5.1 mm under a line).
    #[serde(default)]
    pub start_aligned: bool,
    /// Lines the pointer was on just before its move to the line's start: square to one, the line is Perpendicular to
    /// it farther off than the usual reach (live2 hm1217-preach s7-s12: 7 to 12 mm, 26 to 44 px; s10-hov: after a rest
    /// elsewhere, Vertical).
    #[serde(default)]
    pub came_from: Vec<EntityId>,
    /// Lines the pointer was on as Line started that its first move headed steeply off: started off one, the line
    /// isn't Perpendicular to it by the usual reach (live2 hm1219-p26h: 23.7 px off at 26 deg, Vertical).
    #[serde(default)]
    pub veered_from: Vec<EntityId>,
    /// The pointer came to the line's start, a line's midpoint, from off that line (live2 levelpar midspan).
    #[serde(default)]
    pub start_from_off: bool,
}

/// Placeholder id for the sketch origin in inference constraints.
pub const ORIGIN: EntityId = EntityId(u32::MAX);

impl Default for InferenceContext {
    fn default() -> Self {
        InferenceContext {
            tool: SketchTool::Select,
            anchor: None,
            anchor_point: None,
            snap_radius: 1e-3,
            angle_tolerance: 3f64.to_radians(),
            align_radius: None,
            exclude: Vec::new(),
            origin: false,
            origin_woken: false,
            woken: Vec::new(),
            woken_at: Vec::new(),
            passed: Vec::new(),
            constraints_shown: false,
            screen: None,
            opened_below: None,
            start_aligned: false,
            came_from: Vec::new(),
            veered_from: Vec::new(),
            start_from_off: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InferenceKind {
    /// Existing point (curve endpoint or standalone point).
    Endpoint,
    Midpoint,
    Center,
    Quadrant,
    OnCurve,
    /// Horizontally aligned with an existing point (dotted guide).
    AlignHorizontal,
    /// Vertically aligned with an existing point.
    AlignVertical,
    /// Aligned both horizontally and vertically with existing points.
    AlignBoth,
    /// New line from the anchor is horizontal.
    Horizontal,
    Vertical,
    Perpendicular,
    Parallel,
    Tangent,
}

/// A constraint to create when the candidate is accepted. "New point" is
/// the point being placed; "new curve" is the curve being drawn from the
/// anchor (if any).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum AutoConstraint {
    /// New point coincident with (merged into) an existing point.
    CoincidentPoint(EntityId),
    /// New point on a curve.
    OnCurve(EntityId),
    /// New point at the midpoint of a line/arc.
    MidpointOf(EntityId),
    /// New point horizontally aligned with a point.
    HorizontalWith(EntityId),
    VerticalWith(EntityId),
    /// The new curve (line) is horizontal / vertical.
    HorizontalLine,
    VerticalLine,
    PerpendicularTo(EntityId),
    ParallelTo(EntityId),
    TangentTo(EntityId),
    /// New point at an end of an ellipse's major (`true`) or minor axis.
    QuadrantOf(EntityId, bool),
    /// New point at a circle's centre (live: a circular model edge's centre is a CONCENTRIC point).
    ConcentricTo(EntityId),
}

impl AutoConstraint {
    /// Concrete constraint for the given new point / new curve.
    pub fn to_constraint(&self, new_point: EntityId, new_curve: Option<EntityId>) -> Option<ConstraintKind> {
        use AutoConstraint::*;
        Some(match *self {
            CoincidentPoint(p) => ConstraintKind::Coincident { a: new_point, b: p },
            OnCurve(c) => ConstraintKind::Coincident { a: new_point, b: c },
            MidpointOf(c) => ConstraintKind::Midpoint { point: new_point, curve: c },
            HorizontalWith(p) => ConstraintKind::Horizontal { a: new_point, b: Some(p) },
            VerticalWith(p) => ConstraintKind::Vertical { a: new_point, b: Some(p) },
            HorizontalLine => ConstraintKind::Horizontal { a: new_curve?, b: None },
            VerticalLine => ConstraintKind::Vertical { a: new_curve?, b: None },
            PerpendicularTo(l) => ConstraintKind::Perpendicular { a: new_curve?, b: l },
            ParallelTo(l) => ConstraintKind::Parallel { a: new_curve?, b: l },
            TangentTo(c) => ConstraintKind::Tangent { a: new_curve?, b: c },
            QuadrantOf(e, major) => ConstraintKind::Quadrant { point: new_point, ellipse: e, major },
            ConcentricTo(c) => ConstraintKind::Concentric { a: new_point, b: c },
        })
    }

    /// The sketch entity the constraint ties to, if any.
    pub fn target(&self) -> Option<EntityId> {
        use AutoConstraint::*;
        match *self {
            CoincidentPoint(e) | OnCurve(e) | MidpointOf(e) | HorizontalWith(e) | VerticalWith(e) | PerpendicularTo(e) | ParallelTo(e) | TangentTo(e) | QuadrantOf(e, _) | ConcentricTo(e) => Some(e),
            HorizontalLine | VerticalLine => None,
        }
    }
}

/// A snapping candidate.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Inference {
    pub kind: InferenceKind,
    /// Snapped position for the new point.
    pub position: DVec2,
    /// Entity the inference refers to.
    pub entity: Option<EntityId>,
    /// Reference location for drawing guides (aligned point, line start, ...).
    pub reference: Option<DVec2>,
    pub constraints: Vec<AutoConstraint>,
    /// Distance from the cursor to the snapped position.
    pub distance: f64,
    /// Lower is better.
    pub priority: u8,
}

impl Inference {
    /// The entities the inference snaps to: its own and those of its constraints (a crossing has both curves'), as
    /// live's getTargets.
    pub fn targets(&self) -> impl Iterator<Item = EntityId> + '_ {
        self.entity.into_iter().chain(self.constraints.iter().filter_map(AutoConstraint::target))
    }
}

/// Whether a constraint holds line `l`'s direction: its own Horizontal / Vertical or Fix, or a Parallel /
/// Perpendicular to a line so held (a rectangle's sides); an external line's is held too.
pub(crate) fn direction_held(sk: &Sketch, l: EntityId) -> bool {
    let mut seen = vec![l];
    let mut i = 0;
    while let Some(&x) = seen.get(i) {
        i += 1;
        if sk.entity(x).is_some_and(|e| e.external) {
            return true;
        }
        for c in sk.constraints() {
            match c.kind {
                ConstraintKind::Horizontal { a, b: None } | ConstraintKind::Vertical { a, b: None } | ConstraintKind::Fix { entity: a } if a == x => return true,
                ConstraintKind::Parallel { a, b } | ConstraintKind::Perpendicular { a, b } if a == x || b == x => {
                    let o = if a == x { b } else { a };
                    if !seen.contains(&o) {
                        seen.push(o);
                    }
                }
                _ => {}
            }
        }
    }
    false
}

/// Whether a line drawn on from the end `at` of the quarter `arc` is TANGENT where it could be level or upright as well: at
/// the arc's right, and at its bottom drawn counter-clockwise (live2 hm1230-sk-arccentre s102, -arccentre2 s48, -arccentre3
/// s50, s98, s146, -arccentre4 s50, s98); not where the arc is held TANGENT (hm1228-sk-ofschain s40, s141).
fn leaves_quarter_by_tangent(sk: &Sketch, arc: EntityId, at: EntityId) -> bool {
    let (Some((s, e)), Some(Curve2::Arc { center, radius, .. })) = (sk.endpoints(arc), sk.curve(arc)) else { return false };
    let out = |p: EntityId| sk.point(p).map(|p| (p - center) / radius);
    let (Some(first), Some(last)) = (out(s), out(e)) else { return false };
    if first.distance(last.perp() * -1.0) > AXIS_SLOP || sk.constraints().any(|c| matches!(c.kind, ConstraintKind::Tangent { a, b } if a == arc || b == arc)) {
        return false;
    }
    let from = if at == s { first } else { last };
    from.distance(DVec2::X) < AXIS_SLOP || (at == e && from.distance(DVec2::NEG_Y) < AXIS_SLOP)
}

fn excluded(sk: &Sketch, ctx: &InferenceContext, id: EntityId) -> bool {
    // (A spline's handle arm: no inference to or along it.)
    if ctx.exclude.contains(&id) || sk.entity(id).is_some_and(|e| e.handle_of.is_some()) {
        return true;
    }
    // points of excluded curves
    ctx.exclude.iter().any(|e| sk.entity(*e).is_some_and(|x| x.point_refs().contains(&id)))
}

/// Without a view (the headless editor): how far a point / a midpoint reaches next to a curve's
/// [`InferenceContext::snap_radius`]. On screen a point is live's square instead (see [`infer`]).
pub const POINT_REACH: f64 = 8.5 / 7.5;
pub const MIDPOINT_REACH: f64 = 6.0 / 7.5;
/// A lone sketch Point's square on screen next to a curve's point's, half 9 px (live2 sk1216-inf-vtx-point, -line-point:
/// 8.4 px off snaps, 9.6 doesn't; a Point 8.4 px off beats a model vertex 6 px off).
const LONE_POINT_SQUARE: f64 = 9.0 / 7.5;
/// On screen a midpoint is a square of 7.5 px each way round a point (0.55, 0.45) px right of and below the pointer, whatever
/// its curve's direction, the one a pointer lights points in (live2 hm1227-midreach30, -45, -60, two takes each, the pointer
/// from the middle: 8 px left snaps, 9 doesn't; 7 below snaps, 7.25 doesn't; 7.75 above snaps, 8.75 doesn't; 6 right does,
/// 7 doesn't; sk28-trim-drag-through-undo s23: 8.62 left and 7.42 below doesn't).
const MIDPOINT_SQUARE_AT: DVec2 = DVec2::new(0.55 / 7.5, 0.45 / 7.5);

/// Whether the pointer at `v` on screen from the middle of a curve running along `along` wakes that middle, the snap radius
/// `r`: a box along the curve, narrower than the one a click snaps in (live2 ev1215-probe-wake-stop-vs-walk-a-stop-quarter-*:
/// a stop 4 px left and 6.5 px below a steep line's middle, 7.6 px along it, wakes nothing; ev1213-...-then-end-above-it
/// s24: nor does a walk 8.3 px across; sk28-trim-drag-through-undo s23: 5.9 px across does).
pub fn wakes_middle(v: DVec2, along: DVec2, r: f64) -> bool {
    const ACROSS: f64 = 7.75 / 7.5;
    let t = along.normalize_or_zero();
    v.dot(t).abs() < r && v.perp_dot(t).abs() < r * ACROSS && left_within(-v, r - POINTER_RIGHT_SHORT_PX * r / SNAP_RADIUS_PX)
}
/// On screen the Origin takes a point 6 px off, not 6.5, from its pixel's centre, in the default view and normal to the
/// sketch alike (live2 sk1216-inf-mid-origin, 5 takes: 6 px right of it, a line's middle 8 px the other way;
/// hm1219-snapk2: 6.5 px above it isn't taken; te152-origin: 6 px right is, 7 is Vertical or Horizontal with it).
pub const ORIGIN_SCREEN_REACH: f64 = 6.25 / 7.5;
/// Horizontal and vertical (with the line's start or a point): live's inference lines are 15 px wide, ±7.5 px at the
/// pointer, as a curve's (live/feel/sketch-snaps.json "pickShapes"; measured 7–8 px each side).
pub const HORIZONTAL_REACH: f64 = 1.0;
pub const VERTICAL_REACH: f64 = 1.0;

/// Square to the chain's last line: the new line's end within this many px of the perpendicular, whatever its length
/// (live2 zz-line-perp-reach-jump-L200 / -L100: 8 px off snaps at 200 and 100 px, 10, 13 and 16 px off at 200 don't).
const CHAIN_PERPENDICULAR_REACH_PX: f64 = 9.0;
/// The most a line can be off a woken line's direction and take PARALLEL (a short line's reach: live2 7048979df9, a 40
/// px line about 10 deg off a 40 px one takes it, 15.4 deg doesn't).
const PARALLEL_REACH_DEG: f64 = 15.0;
/// How much less than the snap radius a point reaches to the pointer's left, in px.
pub const POINTER_RIGHT_SHORT_PX: f64 = 1.5;
/// Whether `v` on screen (a target from the pointer) is no farther than `left` to the pointer's left, the edge in.
pub fn left_within(v: DVec2, left: f64) -> bool {
    v.x >= -left * (1.0 + 1e-9)
}
/// The snap radius `InferenceContext::snap_radius` stands for, in px (the editor's).
const SNAP_RADIUS_PX: f64 = 7.5;
/// How far off the Origin's plumb a line's midpoint still makes a line up from it Vertical (live: 12.5 px, not 54).
const MIDPOINT_OVER_ORIGIN_PX: f64 = 13.0;
/// Whether curve `c` is within snap reach `r` of the pointer at `p`. Live measures a circle, an arc or a line beside it from
/// half a pixel right of and below it (live2 hm1222-ptcdist: a level line 7.33 px below is taken, 7.33 above not; a plumb
/// one 7.83 px right is, 7.83 left not, 6.66 is; ev1213-sketch-line-end-{1p5,1p75}-outside-circle-rim: a rim 6.02 px left
/// is, 7.01 not). Past a line's end, from the pointer (live 590: an end 7 px left is taken, 8 not); past an arc's,
/// from a pixel right of it (live2 hm1222-arcend: an end 6 px left, 7 above or 8 right is taken, 7 left or 8 above not).
pub fn curve_in_reach(c: &Curve2, p: DVec2, screen: Option<&crate::geom::ScreenMetric>, r: f64) -> bool {
    let Some(m) = screen else { return c.closest(p).2 <= r };
    let from = p + m.0.inverse() * DVec2::splat(0.5 * r / SNAP_RADIUS_PX);
    if let Curve2::Line { a, b } = c {
        let q = m.closest_on_segment(*a, *b, p);
        let beside = q != *a && q != *b;
        return if beside { m.len(m.closest_on_segment(*a, *b, from) - from) <= r } else { m.len(q - p) <= r };
    }
    if let Some(end) = c.arc_end_at(p) {
        return (m.0 * (end - p) - DVec2::X * (r / SNAP_RADIUS_PX)).length() <= r;
    }
    c.chord_distance(from, m).unwrap_or_else(|| m.len(c.closest(p).1 - p)) <= r
}
/// Whether a line running `d` from its start takes PARALLEL to a woken one along `dir`: its end within snap reach `r` of
/// that direction, measured as a line beside the pointer is (`curve_in_reach`), whatever the woken line's length, and
/// PARALLEL_REACH_DEG off it at most. (Live2, lines up to the right, px off: 8.0 above taken, 9.0 not,
/// ev1213-sketch-second-line-{7,8}deg-off-parallel; 5.6 below taken, 6.9 not, hm1222-wakejump t-5 / t-6.)
pub fn parallel_in_reach(d: DVec2, dir: DVec2, screen: &crate::geom::ScreenMetric, r: f64) -> bool {
    let from = d + screen.0.inverse() * DVec2::splat(0.5 * r / SNAP_RADIUS_PX);
    let off = d.perp_dot(dir).abs().atan2(d.dot(dir).abs());
    screen.off_line(from, dir) <= r && off <= PARALLEL_REACH_DEG.to_radians()
}
/// A line started this near a held line square to it (px), or this near its midpoint, is Perpendicular to it (live
/// behaviours "Reach brackets", 11-21: Perpendicular at 20.1 px from the line, Vertical at 24.2 px; at 28.8 px from
/// the midpoint, Vertical at 31.2 px). Beside the segment, not past an end, the line's reach is 24.1 px (live
/// te150-trim-middle: Perpendicular at 24.0 px); past an end it is shorter (live sketch-coincident-constraint: 19.2 px
/// from the end, Perpendicular; ev1214-sketch-fillet-separate-lines s18: 21.1 px from it, 11 px off the line, Vertical).
pub const PERPENDICULAR_LINE_REACH_PX: f64 = 20.2;
pub const PERPENDICULAR_BESIDE_REACH_PX: f64 = 24.1;
const PERPENDICULAR_MID_REACH_PX: f64 = 30.0;
/// How far a line's direction may be off an axis, by a solve's rounding, and still be level or upright (rev591-spline-down
/// s105: 1.2e-9 off after the spline's solve).
const AXIS_SLOP: f64 = 1e-6;
/// The reach of a line the pointer came straight from ([`InferenceContext::came_from`]): live2 hm1220-zreach preach-53
/// is Perpendicular 52.6 px off at every zoom and window size; nothing farther is recorded.
const PERPENDICULAR_CAME_FROM_REACH_PX: f64 = 54.0;
/// How far outside a circle's rim a line may pass to take TANGENT to it unwoken, on screen (live2
/// ev1213-sketch-near-tangent-line-without-hover: 0.3 mm, 1 px, out takes it; -line-45deg-{1,2}mm-outside-tangency-no-hover:
/// 3.6 px doesn't).
const NEAR_TANGENT_PX: f64 = 2.5;

/// Computes inference candidates, best first.
pub fn infer(sk: &Sketch, cursor: DVec2, ctx: &InferenceContext) -> Vec<Inference> {
    let r = ctx.snap_radius.max(1e-15);
    let (r_point, r_mid) = (r * POINT_REACH, r * MIDPOINT_REACH);
    // (The band's edges count: live2 ev1212-sketch-two-crossing-lines s9, ev1214-session-hover-on-selected s29.)
    let (ra_h, ra_v) = match ctx.align_radius {
        Some(a) => (a, a),
        None => (r * HORIZONTAL_REACH, r * VERTICAL_REACH),
    };
    let (ra_h, ra_v) = (ra_h * (1.0 + 1e-9), ra_v * (1.0 + 1e-9));
    // Lengths on screen when the view is known: live draws each inference (a point, the horizontal or vertical
    // through one) into a pick pass and picks the pointer's pixel, so its reach is the pointer's distance on screen to
    // what is drawn (ui-parity sketch-horizontal-key / -vertical-key on Top: Horizontal 5.7 px off level, no Vertical
    // 7.9 px off plumb). `off_x` / `off_y`: from the vertical / horizontal through a point.
    let seen = |v: DVec2| ctx.screen.map_or(v.length(), |m| m.len(v));
    let off = |v: DVec2, along: DVec2| match ctx.screen {
        Some(m) => m.off_line(v, along),
        None => v.perp_dot(along).abs(),
    };
    let off_x = |v: DVec2| off(v, DVec2::Y);
    // Seen plumb or level, the band a pixel's click falls in stands a pixel left of the vertical and half a pixel above the
    // level, 15 px across: 8 px left of a start's vertical or a lit corner's takes it, 8.6 and 9 don't, 6.4 px right does, 7
    // doesn't; 7.97 px above a level does, 8 doesn't, 7 below does, 7.97 doesn't (live2 hm1224-axisreach s13-s134,
    // hm1223-tanv s164, hm1229-sk-plumbcorner6 and 7, ev1213-sketch-hover-first-line-start-then-end-*).
    let px = r / SNAP_RADIUS_PX;
    let in_v = |v: DVec2, reach: f64| {
        let plumb = ctx.screen.map(|m| (m.0 * v, m.0 * DVec2::Y)).filter(|(_, up)| up.x.abs() <= 1e-9 * up.length());
        plumb.map_or(off_x(v), |(w, _)| (w.x + px).abs()) <= reach
    };
    let off_y = |v: DVec2| off(v, DVec2::X);
    let in_h = |v: DVec2, reach: f64| {
        let level = ctx.screen.map(|m| (m.0 * v, m.0 * DVec2::X)).filter(|(_, along)| along.y.abs() <= 1e-9 * along.length());
        let shifted = level.map_or(off_y(v), |(w, _)| w.y + 0.5 * px);
        shifted <= reach && shifted > -reach * (1.0 - 2e-9)
    };
    // A point (an end, a centre, a midpoint, the origin) is a 15 px square on screen round it, the pointer's pixel in
    // it (live/feel/sketch-snaps.json: INFERENCE_POINT_SIZE_PX 15; 7 px straight out, 9–10 diagonally, not 8 / 11).
    // (Less with the pointer to its right: a target reaches 6 px to the pointer's left, live2 bc5d877260, 33962d4c,
    // 2398c1a3: a circle's centre 7.3 px left, 7 above, 7 below, 5.8 right of the pointer's snaps, 6.95 px right of it
    // doesn't; hm1218-snapprio s2199: a line's end 6 px left of it stays, the edge in. Curves: `curve_in_reach`.)
    let left_ok = |v: DVec2| ctx.screen.is_none_or(|m| left_within(m.0 * v, r - POINTER_RIGHT_SHORT_PX * r / SNAP_RADIUS_PX));
    let in_point = |v: DVec2, headless: f64| match ctx.screen {
        Some(m) => m.box_len(v) < r && left_ok(v),
        None => v.length() <= headless,
    };
    let lone_in_point = |v: DVec2| match ctx.screen {
        Some(m) => m.box_len(v) < r * LONE_POINT_SQUARE && left_ok(v),
        None => v.length() <= r_point,
    };
    // A curve's middle: a box on screen (`MIDPOINT_SQUARE_AT`).
    let in_mid = |v: DVec2| match ctx.screen {
        Some(m) => {
            let w = m.0 * v - MIDPOINT_SQUARE_AT * r;
            w.abs().max_element() < r && left_ok(v)
        }
        None => v.length() <= r_mid,
    };
    let mut out: Vec<Inference> = Vec::new();
    let push = |out: &mut Vec<Inference>, kind, position: DVec2, entity, reference, constraints: Vec<AutoConstraint>, priority| {
        out.push(Inference { kind, position, entity, reference, constraints, distance: seen(position - cursor), priority });
    };
    // role of points (center vs endpoint)
    let mut centers: Vec<EntityId> = Vec::new();
    let mut owned: Vec<EntityId> = Vec::new();
    for e in sk.entities() {
        if let Some(c) = e.center() {
            centers.push(c);
        }
        owned.extend(e.point_refs());
    }
    let mut best_h: Option<(f64, EntityId, DVec2)> = None;
    let mut best_v: Option<(f64, EntityId, DVec2)> = None;
    // (A used spline's poles aren't drawn: nothing snaps to them.)
    let hidden = sk.hidden_poles();
    let inside_copies = if ctx.woken.is_empty() { Default::default() } else { sk.inside_offset_copies() };
    for e in sk.entities() {
        if excluded(sk, ctx, e.id) || hidden.contains(&e.id) {
            continue;
        }
        match &e.geometry {
            Geometry::Point { pos } => {
                // (The Origin's own point, there once something is held to it, reaches as far as the Origin does without
                // it, below: live2 hm1224-rimend s520, 7.6 px under the pointer it isn't taken.)
                let origin_point = ctx.origin && e.external && e.reference_only && pos.length() < 1e-12 && !owned.contains(&e.id);
                let on_point = match ctx.screen {
                    Some(m) if origin_point => m.box_len(*pos - cursor) < r * ORIGIN_SCREEN_REACH,
                    _ if owned.contains(&e.id) => in_point(*pos - cursor, r_point),
                    _ => lone_in_point(*pos - cursor),
                };
                if on_point {
                    let kind = if centers.contains(&e.id) { InferenceKind::Center } else { InferenceKind::Endpoint };
                    push(&mut out, kind, *pos, Some(e.id), None, vec![AutoConstraint::CoincidentPoint(e.id)], 0);
                }
                // Alignment: woken points and a point on the (always-on) origin.
                // (None with a point inside an offset's spline, hovered or not: live2 hm1230-sk-copyinner.)
                let woken = ctx.woken.contains(&e.id) && !inside_copies.contains(&e.id);
                if !(woken || (ctx.origin && pos.length() < 1e-12)) {
                    continue;
                }
                let dx = off_x(cursor - *pos);
                let dy = off_y(cursor - *pos);
                // A woken point on the Origin is aligned with rather than the Origin (live2 hm1217-midorg-b s38: its level
                // beats a line's midpoint walked onto, the Origin's doesn't); any other point on it gives way to the Origin
                // (live2 hm1219-sktools-trim s172: the VERTICAL stays when Trim takes off the line's start there).
                let on_origin_rank = |id: EntityId| if ctx.woken.contains(&id) { 2 } else { sk.entity(id).is_some_and(|o| o.external && o.reference_only) as u8 };
                let beats = |d: f64, b: (f64, EntityId, DVec2)| {
                    if pos.length() < 1e-12 && b.2.length() < 1e-12 {
                        return on_origin_rank(e.id) > on_origin_rank(b.1);
                    }
                    d < b.0 || (d == b.0 && ctx.woken.contains(&e.id) && !ctx.woken.contains(&b.1)) || (ctx.origin_woken && pos.length() < 1e-12 && d <= b.0 + 1e-9)
                };
                if in_v(cursor - *pos, ra_v) && !on_point && best_v.is_none_or(|b| beats(dx, b)) {
                    best_v = Some((dx, e.id, *pos));
                }
                if in_h(cursor - *pos, ra_h) && !on_point && best_h.is_none_or(|b| beats(dy, b)) {
                    best_h = Some((dy, e.id, *pos));
                }
            }
            _ => {
                let Some(c) = sk.curve(e.id) else { continue };
                // (`curve_in_reach` measures from half a pixel off the pointer on both axes.)
                let widest = (1.0 + MIDPOINT_SQUARE_AT.max_element()).max(1.0 + std::f64::consts::FRAC_1_SQRT_2 / SNAP_RADIUS_PX);
                if !c.bbox().expanded(ctx.screen.map_or(r, |m| m.reach(r * widest))).contains(cursor) {
                    continue;
                }
                // midpoints
                match &c {
                    Curve2::Line { a, b } => {
                        let m = (*a + *b) * 0.5;
                        if in_mid(m - cursor) {
                            push(&mut out, InferenceKind::Midpoint, m, Some(e.id), None, vec![AutoConstraint::MidpointOf(e.id)], 1);
                        }
                    }
                    Curve2::Arc { start_angle, end_angle, .. } => {
                        let mid = 0.5 * (start_angle + end_angle);
                        let m = c.point(mid);
                        if in_mid(m - cursor) {
                            push(&mut out, InferenceKind::Midpoint, m, Some(e.id), None, vec![AutoConstraint::MidpointOf(e.id)], 1);
                        }
                    }
                    _ => {}
                }
                // Circles and arcs have no quadrant snaps (live "skb (10-25)
                // sketch inference": 1.9 px off the top or left quadrant the
                // end stays where it is, on the curve). Ellipse quadrants
                // (axis end points) are Onshape's QUADRANT constraint.
                if let (Some(a), SketchTool::Line, Curve2::Circle { center, radius } | Curve2::Arc { center, radius, .. }) = (ctx.anchor, ctx.tool, &c) {
                    // A line ending on a circle or arc near the tangent point from its start: ends there, Coincident +
                    // Tangent (live2 feel (sketch) (1): within 6 px along the circle of the true tangent point, 10 px
                    // only Coincident; no Horizontal). The tangent point is a snap point, in the snap radius.
                    let (_, q, _) = c.closest(cursor);
                    let to_a = a - *center;
                    let dist = to_a.length();
                    if curve_in_reach(&c, cursor, ctx.screen.as_ref(), r) && dist > *radius * (1.0 + 1e-9) {
                        let turn = (*radius / dist).acos();
                        let toward = to_a / dist * *radius;
                        let tangent_points = [DVec2::from_angle(turn).rotate(toward), DVec2::from_angle(-turn).rotate(toward)].map(|v| *center + v);
                        if let Some(t) = tangent_points.into_iter().filter(|t| c.closest(*t).2 < 1e-9 * (1.0 + radius)).find(|t| seen(*t - q) <= r) {
                            push(&mut out, InferenceKind::Tangent, t, Some(e.id), Some(a), vec![AutoConstraint::OnCurve(e.id), AutoConstraint::TangentTo(e.id)], 1);
                        }
                    }
                }
                // ellipse quadrants (axis end points)
                if let Curve2::Ellipse { center, major, minor } | Curve2::EllipticalArc { center, major, minor, .. } = &c {
                    let n = major.normalize_or_zero().perp() * *minor;
                    for (q, is_major) in [(*center + *major, true), (*center - *major, true), (*center + n, false), (*center - n, false)] {
                        if seen(q - cursor) <= r && c.closest(q).2 < 1e-9 * (1.0 + major.length()) {
                            push(&mut out, InferenceKind::Quadrant, q, Some(e.id), Some(*center), vec![AutoConstraint::QuadrantOf(e.id, is_major)], 1);
                        }
                    }
                }
                // on curve (a line's point nearest on screen)
                let q = match (&c, ctx.screen) {
                    (Curve2::Line { a, b }, Some(m)) => m.closest_on_segment(*a, *b, cursor),
                    _ => c.closest(cursor).1,
                };
                if curve_in_reach(&c, cursor, ctx.screen.as_ref(), r) {
                    // (A circle's: where live's chords have it; a place given exactly stays.)
                    let on = if ctx.align_radius.is_some() { q } else { c.closest_on_chords(cursor).unwrap_or(q) };
                    out.push(Inference { kind: InferenceKind::OnCurve, position: on, entity: Some(e.id), reference: None, constraints: vec![AutoConstraint::OnCurve(e.id)], distance: seen(q - cursor), priority: 3 });
                }
            }
        }
    }
    // Where two curves cross within a point's square of the pointer: on both (live2 sk1216-inf-isect-end: a Line started
    // on two lines' crossing lights both and takes COINCIDENT twice), below a midpoint in reach (live sketch-gaps 1a).
    let near: Vec<(EntityId, Curve2)> = out.iter().filter(|i| i.kind == InferenceKind::OnCurve).filter_map(|i| Some((i.entity?, sk.curve(i.entity?)?))).collect();
    for (k, (ea, ca)) in near.iter().enumerate() {
        for (eb, cb) in &near[k + 1..] {
            for x in crate::intersect::intersect(ca, cb, 1e-12) {
                if in_point(x.point - cursor, r_point) {
                    push(&mut out, InferenceKind::OnCurve, x.point, Some(*ea), None, vec![AutoConstraint::OnCurve(*ea), AutoConstraint::OnCurve(*eb)], 2);
                }
            }
        }
    }
    // (A sketch point level with one of these wins the tie: live2 dim-arc-1210, an arc's end level with a line's end
    // and its woken midpoint is HORIZONTAL to the end.)
    let tie = |b: &(f64, EntityId, DVec2), reach: f64| if sk.entity(b.1).is_some() { reach * 1e-6 } else { 0.0 };
    for &(id, pos) in &ctx.woken_at {
        let (dx, dy) = (off_x(cursor - pos), off_y(cursor - pos));
        if in_v(cursor - pos, ra_v) && best_v.is_none_or(|b| dx < b.0 - tie(&b, ra_v)) {
            best_v = Some((dx, id, pos));
        }
        if in_h(cursor - pos, ra_h) && best_h.is_none_or(|b| dy < b.0 - tie(&b, ra_h)) {
            best_h = Some((dy, id, pos));
        }
    }
    // the sketch origin (unless a point already sits on it)
    if ctx.origin && !sk.entities().any(|e| matches!(e.geometry, Geometry::Point { pos } if pos.length() < 1e-12)) {
        let on_origin = match ctx.screen {
            Some(m) => m.box_len(cursor) < r * ORIGIN_SCREEN_REACH,
            None => cursor.length() <= r_point,
        };
        if on_origin {
            push(&mut out, InferenceKind::Endpoint, DVec2::ZERO, Some(ORIGIN), None, vec![AutoConstraint::CoincidentPoint(ORIGIN)], 0);
        } else {
            let (dx, dy) = (off_x(cursor), off_y(cursor));
            let beats = |d: f64, b: f64| d < b || (ctx.origin_woken && d <= b + 1e-9);
            if in_v(cursor, ra_v) && best_v.is_none_or(|b| beats(dx, b.0)) {
                best_v = Some((dx, ORIGIN, DVec2::ZERO));
            }
            if in_h(cursor, ra_h) && best_h.is_none_or(|b| beats(dy, b.0)) {
                best_h = Some((dy, ORIGIN, DVec2::ZERO));
            }
        }
    }
    // alignment with existing points
    match (best_h, best_v) {
        (Some((_, hp, hpos)), Some((_, vp, vpos))) if hp != vp => {
            let p = DVec2::new(vpos.x, hpos.y);
            push(
                &mut out,
                InferenceKind::AlignBoth,
                p,
                None,
                Some(hpos),
                vec![AutoConstraint::HorizontalWith(hp), AutoConstraint::VerticalWith(vp)],
                4,
            );
            push(&mut out, InferenceKind::AlignHorizontal, DVec2::new(cursor.x, hpos.y), Some(hp), Some(hpos), vec![AutoConstraint::HorizontalWith(hp)], 5);
            push(&mut out, InferenceKind::AlignVertical, DVec2::new(vpos.x, cursor.y), Some(vp), Some(vpos), vec![AutoConstraint::VerticalWith(vp)], 5);
        }
        (Some((_, hp, hpos)), _) => {
            push(&mut out, InferenceKind::AlignHorizontal, DVec2::new(cursor.x, hpos.y), Some(hp), Some(hpos), vec![AutoConstraint::HorizontalWith(hp)], 5);
        }
        (_, Some((_, vp, vpos))) => {
            push(&mut out, InferenceKind::AlignVertical, DVec2::new(vpos.x, cursor.y), Some(vp), Some(vpos), vec![AutoConstraint::VerticalWith(vp)], 5);
        }
        _ => {}
    }
    // anchor-relative hints for line-like tools
    if let (Some(a), true) = (ctx.anchor, matches!(ctx.tool, SketchTool::Line | SketchTool::Spline | SketchTool::Other)) {
        let d = cursor - a;
        let len = d.length();
        if len > 1e-15 {
            let ang = d.y.atan2(d.x);
            let near_within = |x: f64, target: f64, tol: f64| {
                let diff = (x - target).rem_euclid(PI);
                diff.min(PI - diff) <= tol
            };
            // A perpendicular or tangent through the start takes the end within the snap radius of it, whatever the line's
            // length, measured from the pixel's middle as a curve beside the pointer is (`curve_in_reach`; live2
            // hm1223-perpreach2, 80 to 600 px long, hm1223-tanr, 60 to 300: 7.49 px yes, 7.58 no); the headless editor
            // keeps its angle.
            let along = |dir: DVec2| match ctx.screen {
                Some(m) => m.off_line(d + m.0.inverse() * DVec2::splat(0.5 * r / SNAP_RADIUS_PX), dir) <= r,
                None => near_within(ang, dir.y.atan2(dir.x), ctx.angle_tolerance),
            };
            let parallel_to = |dir: DVec2| match ctx.screen {
                Some(m) => parallel_in_reach(d, dir, &m, r),
                None => near_within(ang, dir.y.atan2(dir.x), ctx.angle_tolerance),
            };
            // A woken line the new line starts on (its midpoint or a point inside it): live2 "feel (sketch)" (1)
            // infers perpendicular only from a line the start is on, never to one elsewhere, and parallel never.
            let starts_on = |w: EntityId| sk.curve(w).is_some_and(|c| c.closest(a).2 <= 1e-9 * (1.0 + a.length()));
            // Started near a held line, square to it: Perpendicular to it when the start is within reach of the line or
            // of its midpoint on screen, the end anywhere (live "Reach brackets" 11-21, sketch-line-from-midpoint).
            // From its end as a chain: Vertical, as on a free one (live sketch-line-chain); started on it off the
            // midpoint, Perpendicular (live inference-1866 (d) 11-26).
            let px = r / SNAP_RADIUS_PX;
            // Live perp-reach-vertical-1123: off a held vertical line, from 9 px out to its exact midpoint, a
            // horizontal line stays Horizontal; it takes Perpendicular only started on the line off its midpoint.
            // Started on the line itself, off its midpoint and ends (live ue470 s95: on a used upright edge 4 mm off its
            // midpoint, a horizontal line takes Perpendicular).
            let on_inside = |w: EntityId, la: DVec2, lb: DVec2| {
                let on = 1e-9 * (1.0 + a.length());
                starts_on(w) && [la, lb, (la + lb) * 0.5].iter().all(|&p| (p - a).length() > on)
            };
            let square_near = |horizontal: bool| {
                if ctx.tool == SketchTool::Spline {
                    return None;
                }
                sk.entities().map(|e| e.id).find(|&w| {
                    let Some(Curve2::Line { a: la, b: lb }) = sk.curve(w) else { return false };
                    let t = (lb - la).normalize_or_zero();
                    let across = if horizontal { t.y.abs() } else { t.x.abs() };
                    if excluded(sk, ctx, w) || across <= 1.0 - 1e-12 || !direction_held(sk, w) {
                        return false;
                    }
                    // Started on the Origin, which it runs through: Horizontal (live2 hm1221-userflow2 s52, a construction line
                    // up the Origin's vertical).
                    if ctx.origin && a.length() <= 1e-12 {
                        return false;
                    }
                    // From the end of a vertical line, turned with the chain rule below: Perpendicular from the end of a line
                    // drawn downward with that end at +y (live2 hm1219-cornerturn pd; pu, nd, nu: Horizontal).
                    if horizontal {
                        if ctx.tool != SketchTool::Line {
                            return false;
                        }
                        if (lb - a).length() <= 1e-9 * (1.0 + a.length()) {
                            return lb.y > 0.0 && la.y > lb.y;
                        }
                        // Drawn across one drawn downward, or toward it without reaching it, that the pointer passed on its way to
                        // the start: Perpendicular, however low or high (live2 hm1225-lowpath, hm1225-lowgrid, -lowgrid2,
                        // hm1224-crossway, hm1224-ses-slotplate s58). Horizontal across one it didn't pass, or passed only after
                        // the start, across one drawn upward (te150e to te150i, te455), and across one ending level with the
                        // Origin while "Show constraints" is on (hm1225-lowicons, hm1224-lowlevel).
                        let within = lb.y < a.y && a.y < la.y;
                        let crosses = (a.x - la.x) * (cursor.x - la.x) < 0.0;
                        let toward = a.x < cursor.x && cursor.x <= la.x;
                        return on_inside(w, la, lb) || within && (crosses || toward) && ctx.passed.contains(&w) && !(ctx.constraints_shown && lb.y.abs() <= 1e-9);
                    }
                    // Started on it plumb over or level with a point (the Origin), Vertical (live sketch-line-on-line-mid-iv s14,
                    // pi193-int-line-coincident s61: an Intersection line).
                    if ctx.start_aligned {
                        return false;
                    }
                    // A used (projected) line: Vertical when started on its midpoint or off it within its span (live
                    // us172-line-snap, us172-trim-top), Perpendicular from past its end, however far (live
                    // us201-mirror-the-used: 10 mm past it, 15 mm below).
                    // One that only stands for a model edge a constraint names: from past its end, Vertical (live2 hm1218-vperp
                    // s211, s245, s387).
                    if let Some(e) = sk.entity(w).filter(|e| e.external) {
                        if on_inside(w, la, lb) || e.reference_only {
                            return on_inside(w, la, lb);
                        }
                        let along = (a - la).dot(t);
                        let slack = 1e-9 * (1.0 + a.length());
                        return along < -slack || along > (lb - la).length() + slack;
                    }
                    if ctx.opened_below.is_some_and(|n| w.0 < n) && !ctx.woken.contains(&w) && !starts_on(w) {
                        return false;
                    }
                    let on = 1e-9 * (1.0 + a.length());
                    let mid = (la + lb) * 0.5 - a;
                    // From its midpoint: Perpendicular, whatever was drawn after it (live2 levelpar gs, hs, userflow4 s69),
                    // reached along the line; reached from off it, Vertical (midspan s80 / s80direct, gsway / gsone);
                    // but Vertical with the midpoint about plumb over the Origin (live sketch-line-on-line-mid i-v, 0.5 px off;
                    // live2 levelpar m0, m4, m12: 1, 4.5 and 12.5 px off).
                    if mid.length() <= on {
                        return !ctx.start_from_off && !(ctx.origin && off_x(a) <= MIDPOINT_OVER_ORIGIN_PX * r / SNAP_RADIUS_PX);
                    }
                    // From its end (a chain): Vertical (live sketch-line-chain), but Perpendicular from the end of a line drawn
                    // rightward with that end at -x (live2 hm1219-chaincorner a-c, f1, f3, f4; leftward f2 or at +x e1-e4: Vertical).
                    if (la - a).length() <= on {
                        return false;
                    }
                    if (lb - a).length() <= on {
                        return lb.x < 0.0 && la.x < lb.x;
                    }
                    // From a point off it (a chain's end 15 px over a held edge): Vertical (live hist25-chain-in-sketch).
                    if ctx.anchor_point.is_some() && !starts_on(w) {
                        return false;
                    }
                    // To the segment: started 5 mm past its end, square to it, a line is Vertical (live
                    // sketch-coincident-constraint, 12 px off the line, 25 px off its end); started on it anywhere,
                    // Perpendicular (live inference-1866 (d): 3, 6 and 12 mm off the midpoint).
                    let to_segment = la + t * (a - la).dot(t).clamp(0.0, (lb - la).length()) - a;
                    // Started on a point off it (a chain's joint), Vertical (live hist25-chain-in-sketch s6: 18 px off).
                    if ctx.anchor_point.is_some() && to_segment.length() > on {
                        return false;
                    }
                    // A second line Perpendicular to it gets Vertical, whatever came between, unless started on it (live te150d-perp P2,
                    // P4: after (10, -10)-(10, 10) took Perpendicular to (0, 0)-(40, 0), (30, -10)-(30, 10) is Vertical; P3: an
                    // unrelated line between changes nothing). A rectangle's Vertical sides don't count (live sk28-trim-rect-side s15).
                    let squared = sk.constraints().any(|c| match c.kind {
                        ConstraintKind::Perpendicular { a: p, b: q } => (p == w || q == w) && !excluded(sk, ctx, if p == w { q } else { p }),
                        _ => false,
                    });
                    // Beside the segment (not past an end) the reach is a little longer (live te150-trim-middle: 24.0 px
                    // off it, Perpendicular; "Reach brackets" x3-s12: 24.2 px, Vertical).
                    let along = (a - la).dot(t);
                    let reach = if (0.0..=(lb - la).length()).contains(&along) { PERPENDICULAR_BESIDE_REACH_PX } else { PERPENDICULAR_LINE_REACH_PX };
                    // In a view normal to the sketch a second one started within that reach is Perpendicular too (live
                    // ev1212-zprobe-perp b, d: 18 px off; a: 36 px off, Vertical; c, iso: Vertical).
                    let square_view = ctx.screen.is_none_or(|m| {
                        let (x, y) = (m.0.x_axis, m.0.y_axis);
                        (x.length() - y.length()).abs() <= 0.01 * x.length() && x.dot(y).abs() <= 0.01 * x.length_squared()
                    });
                    if squared && !starts_on(w) && !(square_view && seen(to_segment) / px <= reach) {
                        return false;
                    }
                    // (A line the pointer veered off has no midpoint reach either: live2 hm1220-zreach start-out, a jump
                    // 100 px under its middle, then up to 26 px under it, Vertical.)
                    let veered = ctx.veered_from.contains(&w) && !starts_on(w);
                    let (reach, mid_reach) = if veered { (0.0, 0.0) } else { (reach, PERPENDICULAR_MID_REACH_PX) };
                    seen(to_segment) / px <= reach || seen(mid) / px <= mid_reach || (ctx.came_from.contains(&w) && seen(to_segment) / px <= PERPENDICULAR_CAME_FROM_REACH_PX)
                })
            };
            let line_kind = |horizontal: bool| match square_near(horizontal) {
                Some(w) => (InferenceKind::Perpendicular, Some(w), AutoConstraint::PerpendicularTo(w)),
                None if horizontal => (InferenceKind::Horizontal, None, AutoConstraint::HorizontalLine),
                None => (InferenceKind::Vertical, None, AutoConstraint::VerticalLine),
            };
            // Live (ui-parity sketch-horizontal-key: (0, 0) to (30, 3) snaps level): a line turns horizontal or vertical
            // while the pointer is within the inference reach of the horizontal / vertical through its start, a
            // distance on screen, not an angle.
            let (reach_h, reach_v) = (ra_h, ra_v);
            let (to_h, to_v) = (off_y(d), off_x(d));
            let near_axis = |horizontal: bool| if horizontal { in_h(d, reach_h) && to_h < to_v } else { in_v(d, reach_v) && to_v <= to_h };
            // A horizontal / vertical line ending on another curve takes both (live feel/sketch.json, interaction-feel.md
            // "Two at once"): where the line through the start meets a curve within a point's reach of the pointer (not 8.2 px
            // off: live2 hm1218-vperp2 s429, two takes).
            let axis_hits = |horizontal: bool| -> Vec<(EntityId, DVec2)> {
                let span = (sk.bbox().size().max_element() + d.length()).max(1e-3) * 4.0;
                let along = if horizontal { DVec2::X } else { DVec2::Y } * span;
                let axis = Curve2::Line { a: a - along, b: a + along };
                sk.entities()
                    .filter(|e| e.kind() != EntityKind::Point && !excluded(sk, ctx, e.id))
                    .filter_map(|e| Some((e.id, sk.curve(e.id)?)))
                    .flat_map(|(id, c)| crate::intersect::intersect(&axis, &c, 1e-12).into_iter().map(move |x| (id, x.point)))
                    .filter(|(_, p)| in_point(*p - cursor, r_point) && (*p - a).length() > 1e-12)
                    .collect()
            };
            if near_axis(true) {
                let (kind, on, c) = line_kind(true);
                push(&mut out, kind, DVec2::new(cursor.x, a.y), on, Some(a), vec![c], 2);
                for (e, p) in axis_hits(true) {
                    push(&mut out, InferenceKind::OnCurve, p, Some(e), Some(a), vec![c, AutoConstraint::OnCurve(e)], 1);
                }
                // A horizontal line ending in vertical alignment with a woken
                // point takes both (live: Horizontal + Vertical with it).
                if let Some((_, vp, vpos)) = best_v {
                    push(&mut out, InferenceKind::AlignVertical, DVec2::new(vpos.x, a.y), Some(vp), Some(vpos), vec![c, AutoConstraint::VerticalWith(vp)], 1);
                }
            }
            if near_axis(false) {
                let (kind, on, c) = line_kind(false);
                push(&mut out, kind, DVec2::new(a.x, cursor.y), on, Some(a), vec![c], 2);
                for (e, p) in axis_hits(false) {
                    push(&mut out, InferenceKind::OnCurve, p, Some(e), Some(a), vec![c, AutoConstraint::OnCurve(e)], 1);
                }
                if let Some((_, hp, hpos)) = best_h {
                    push(&mut out, InferenceKind::AlignHorizontal, DVec2::new(a.x, hpos.y), Some(hp), Some(hpos), vec![c, AutoConstraint::HorizontalWith(hp)], 1);
                }
            }
            // A spline's point is level or upright with the one before it and takes no line's or curve's direction (live2
            // SPLINE-CHORD-DIRECTION: beside an arc, a circle and a slanted line; none in 171 splines drawn in live).
            if ctx.tool == SketchTool::Spline {
                out.sort_by(|x, y| x.priority.cmp(&y.priority).then(x.distance.total_cmp(&y.distance)));
                return out;
            }
            // The tangent of a circle the line passes close by (live2 fb48cd75 ev1213-sketch-near-tangent-line-without-hover:
            // a 45 deg line 0.3 mm, 1 px, outside tangency, no hover: TANGENT, its end moved): the touch point between the
            // start and the pointer, the line clear of the circle by NEAR_TANGENT_PX at most. (Crossing it, the end near
            // the rim takes the tangent point only within its own reach, above.)
            let len = d.length();
            let passes_by = |center: DVec2, radius: f64| {
                let to_c = center - a;
                let (dist, along) = (to_c.length(), to_c.dot(d / len));
                let side = to_c - d / len * along;
                if len < 1e-12 || dist <= radius * (1.0 + 1e-9) || along <= 0.0 || along >= len || side.length() < radius {
                    return None;
                }
                let gap = side * (1.0 - radius / side.length());
                if seen(gap) > NEAR_TANGENT_PX * r / SNAP_RADIUS_PX {
                    return None;
                }
                // (The tangent on the line's side of the centre: the nearer of the two in angle.)
                let (base, off) = (to_c.y.atan2(to_c.x), (radius / dist).asin());
                let u = [base - off, base + off].map(|t| DVec2::new(t.cos(), t.sin())).into_iter().fold(DVec2::ZERO, |best, u| if u.dot(d) > best.dot(d) { u } else { best });
                (u.dot(d) > 0.0).then_some(u)
            };
            // A woken line (snapped onto in this tool session; not one joined at the anchor): parallel and
            // perpendicular through the start (live/feel/sketch-snaps.json "wakeSummary": a sketch line → PARALLEL +
            // PERPENDICULAR through the start; not offered until it is woken).
            // (An arc is woken from its missing span too, the pointer in reach of its full circle there: live
            // ev1214-probe-below-profile-hover s46, ev1215-probe-below-profile-end-*: 0.6 to 5.9 px off it, 10 of 10.)
            let on_missing_span = |e: EntityId| match sk.curve(e) {
                Some(c @ Curve2::Arc { center, radius, .. }) => {
                    let rim = center + (cursor - center).normalize_or_zero() * radius;
                    seen(rim - cursor) <= r && c.closest(rim).2 > r
                }
                _ => false,
            };
            let missing = sk.entities().map(|e| e.id).filter(|e| !ctx.woken.contains(e) && on_missing_span(*e));
            for w in ctx.woken.iter().copied().chain(missing) {
                if excluded(sk, ctx, w) {
                    continue;
                }
                // A woken circle or arc: the two lines from the start tangent to it ("wakeSummary": circle / arc rim →
                // 2 TANGENT lines from the start); the end lands on the line, the line tangent to the circle.
                if let Some(Curve2::Circle { center, radius } | Curve2::Arc { center, radius, .. }) = sk.curve(w)
                    && ctx.anchor_point.is_none_or(|ap| sk.entity(w).and_then(|e| e.endpoints()).is_none_or(|(s, e)| s != ap && e != ap))
                {
                    let to_c = center - a;
                    let dist = to_c.length();
                    // The one with the circle on the line's right, whatever the pointer (live2 LINE-TANGENT-WHICH-SIDE: from
                    // (5,5) at clicks 7°-45° the 43° tangent, mirrored the -11° one); leading away from the circle that is the
                    // other tangent, backwards (live2 hm1224-rimtangent-edge s60-s96). (Ending at the touching point is the
                    // snap above, on either side.) A line already past the circle and close by it keeps its own side (live
                    // ev1213-sketch-hovered-circle-then-near-tangent-line s18).
                    if dist > radius * (1.0 + 1e-9) {
                        let (base, off) = (to_c.y.atan2(to_c.x), (radius / dist).asin());
                        let own = if matches!(sk.curve(w), Some(Curve2::Circle { .. })) { passes_by(center, radius) } else { None };
                        let u = own.unwrap_or_else(|| {
                            let (ahead, away) = (DVec2::from_angle(base + off), -DVec2::from_angle(base - off));
                            if away.dot(d) > ahead.dot(d) { away } else { ahead }
                        });
                        if d.dot(u) > 0.0 && [base + off, base - off].iter().any(|&t| along(DVec2::from_angle(t))) {
                            push(&mut out, InferenceKind::Tangent, a + u * d.dot(u), Some(w), Some(a), vec![AutoConstraint::TangentTo(w)], 2);
                            // Ending level with a woken point takes both, as a chain's tangent does (live
                            // ev1214-session-sketch-heavy s47: TANGENT to the woken arc + HORIZONTAL with a midpoint;
                            // sketch_mode ranks it over a nearer PERPENDICULAR + HORIZONTAL).
                            let ahead = |q: DVec2| seen(q - cursor) <= r && (q - a).dot(d) > 0.0;
                            if let Some((_, hp, hpos)) = best_h.filter(|_| u.y.abs() > 1e-6)
                                && let q = a + u * ((hpos.y - a.y) / u.y)
                                && ahead(q)
                            {
                                push(&mut out, InferenceKind::AlignHorizontal, q, Some(hp), Some(hpos), vec![AutoConstraint::TangentTo(w), AutoConstraint::HorizontalWith(hp)], 1);
                            }
                            if let Some((_, vp, vpos)) = best_v.filter(|_| u.x.abs() > 1e-6)
                                && let q = a + u * ((vpos.x - a.x) / u.x)
                                && ahead(q)
                            {
                                push(&mut out, InferenceKind::AlignVertical, q, Some(vp), Some(vpos), vec![AutoConstraint::TangentTo(w), AutoConstraint::VerticalWith(vp)], 1);
                            }
                        }
                    }
                    continue;
                }
                if sk.kind(w) != Some(EntityKind::Line) {
                    continue;
                }
                if ctx.anchor_point.is_some_and(|ap| sk.entity(w).and_then(|e| e.endpoints()).is_some_and(|(s, e)| s == ap || e == ap)) {
                    continue;
                }
                let Some(Curve2::Line { a: la, b: lb }) = sk.curve(w) else { continue };
                let dir = (lb - la).normalize_or_zero();
                if dir == DVec2::ZERO {
                    continue;
                }
                // horizontal / vertical woken lines add nothing over the H/V hints
                if dir.x.abs() < AXIS_SLOP || dir.y.abs() < AXIS_SLOP {
                    continue;
                }
                let proj_on = |u: DVec2| a + u * d.dot(u);
                let perp = dir.perp();
                if along(perp) {
                    let u = if d.dot(perp) < 0.0 { -perp } else { perp };
                    push(&mut out, InferenceKind::Perpendicular, proj_on(u), Some(w), Some(a), vec![AutoConstraint::PerpendicularTo(w)], 2);
                } else if parallel_to(dir) && !starts_on(w) {
                    // (Along the line it starts on, the end is on that line: no parallel to itself.)
                    let u = if d.dot(dir) < 0.0 { -dir } else { dir };
                    push(&mut out, InferenceKind::Parallel, proj_on(u), Some(w), Some(a), vec![AutoConstraint::ParallelTo(w)], 2);
                }
            }
            // Started on a circle's or arc's rim: its tangent there, before level and upright (live2 hm1224-rimup, up from a
            // circle's rightmost point and level from its topmost, the pointer up to 4 px beside, hovered and by a jump).
            for e in sk.entities().filter(|e| !excluded(sk, ctx, e.id) && starts_on(e.id)) {
                let Some(Curve2::Circle { center, .. } | Curve2::Arc { center, .. }) = sk.curve(e.id) else { continue };
                if ctx.anchor_point.is_some_and(|ap| e.endpoints().is_some_and(|(s, e)| s == ap || e == ap)) {
                    continue;
                }
                let u = (center - a).perp().normalize_or_zero();
                if !along(u) {
                    continue;
                }
                if u.x.abs() < AXIS_SLOP || u.y.abs() < AXIS_SLOP {
                    out.retain(|i| !matches!(i.constraints[..], [AutoConstraint::HorizontalLine | AutoConstraint::VerticalLine]));
                }
                push(&mut out, InferenceKind::Tangent, a + u * d.dot(u), Some(e.id), Some(a), vec![AutoConstraint::TangentTo(e.id)], 2);
            }
            for e in sk.entities() {
                if ctx.woken.contains(&e.id) || excluded(sk, ctx, e.id) {
                    continue;
                }
                let Some(Curve2::Circle { center, radius }) = sk.curve(e.id) else { continue };
                if let Some(u) = passes_by(center, radius) {
                    push(&mut out, InferenceKind::Tangent, a + u * d.dot(u), Some(e.id), Some(a), vec![AutoConstraint::TangentTo(e.id)], 2);
                }
            }
            if let Some(ap) = ctx.anchor_point {
                // Arcs from whose end the line leaves along a slanted tangent.
                let mut slanted: Vec<EntityId> = Vec::new();
                // Arcs from whose end it leaves level or upright: that direction and the tangent are one.
                let mut straight: Vec<EntityId> = Vec::new();
                let mut quarter = false;
                for e in sk.entities() {
                    if excluded(sk, ctx, e.id) {
                        continue;
                    }
                    let Some((s, en)) = e.endpoints() else { continue };
                    if s != ap && en != ap {
                        continue;
                    }
                    let Some(c) = sk.curve(e.id) else { continue };
                    let (t0, t1) = c.domain();
                    // direction of the existing curve at the anchor, pointing away from it
                    let dir = if s == ap { c.tangent(t0) } else { -c.tangent(t1) };
                    let dir = dir.normalize_or_zero();
                    if dir == DVec2::ZERO {
                        continue;
                    }
                    let proj_on = |u: DVec2| a + u * d.dot(u);
                    match e.kind() {
                        // (Live2: a chain's fold-back or a collinear continuation gives nothing: no parallel.)
                        // Square to a horizontal / vertical segment, the H/V hint (live msr397-revolve-spline s13: the
                        // chain's corner after a vertical stored HORIZONTAL).
                        EntityKind::Line => {
                            let perp = dir.perp();
                            let tol = match ctx.screen {
                                Some(_) => (CHAIN_PERPENDICULAR_REACH_PX * r / SNAP_RADIUS_PX / seen(d)).min(1.0).asin(),
                                None => ctx.angle_tolerance,
                            };
                            if dir.x.abs() > AXIS_SLOP && dir.y.abs() > AXIS_SLOP && near_within(ang, perp.y.atan2(perp.x), tol) {
                                push(&mut out, InferenceKind::Perpendicular, proj_on(perp), Some(e.id), Some(a), vec![AutoConstraint::PerpendicularTo(e.id)], 2);
                            }
                        }
                        k if k.is_circular() || k.is_spline() || k.is_elliptical() => {
                            let tangent = along(dir);
                            if tangent {
                                if k.is_circular() {
                                    if dir.x.abs() > AXIS_SLOP && dir.y.abs() > AXIS_SLOP {
                                        slanted.push(e.id);
                                    } else if leaves_quarter_by_tangent(sk, e.id, ap) {
                                        quarter = true;
                                    } else {
                                        straight.push(e.id);
                                    }
                                }
                                push(&mut out, InferenceKind::Tangent, proj_on(dir), Some(e.id), Some(a), vec![AutoConstraint::TangentTo(e.id)], 2);
                            }
                            // Ending in line with a woken point takes both, as a horizontal line does, within a point's
                            // reach of the pointer even past the direction's reach; the nearer of the two wins (live
                            // sketch-used-select-equal-circle s27: TANGENT + VERTICAL with the origin, the pointer
                            // 1.2 px off the tangent, 2 px off the horizontal).
                            {
                                let ahead = |q: DVec2| seen(q - cursor) <= r && (q - a).dot(d) > 0.0;
                                if let Some((_, vp, vpos)) = best_v.filter(|b| dir.x.abs() > 1e-6 && Some(b.1) != ctx.anchor_point)
                                    && let q = a + dir * ((vpos.x - a.x) / dir.x)
                                    && ahead(q)
                                {
                                    push(&mut out, InferenceKind::AlignVertical, q, Some(vp), Some(vpos), vec![AutoConstraint::TangentTo(e.id), AutoConstraint::VerticalWith(vp)], 1);
                                }
                                if let Some((_, hp, hpos)) = best_h.filter(|b| dir.y.abs() > 1e-6 && Some(b.1) != ctx.anchor_point)
                                    && let q = a + dir * ((hpos.y - a.y) / dir.y)
                                    && ahead(q)
                                {
                                    push(&mut out, InferenceKind::AlignHorizontal, q, Some(hp), Some(hpos), vec![AutoConstraint::TangentTo(e.id), AutoConstraint::HorizontalWith(hp)], 1);
                                }
                            }
                        }
                        _ => {}
                    }
                }
                // Level or upright, not TANGENT, where the arc's own end is (live2 hm1229-sk-arclevel s34, s67; hm1218-arcs s95;
                // hm1224-ses-arcprofile s32; hm1228-sk-ofschain s40).
                let axis = |i: &Inference| i.constraints.iter().any(|c| matches!(c, AutoConstraint::HorizontalLine | AutoConstraint::VerticalLine));
                if ctx.screen.is_some() && !straight.is_empty() && out.iter().any(axis) {
                    out.retain(|i| !i.constraints.iter().any(|c| matches!(c, AutoConstraint::TangentTo(e) if straight.contains(e))));
                }
                if ctx.screen.is_some() && quarter && straight.is_empty() {
                    out.retain(|i| !axis(i));
                }
                // Where the line could be level or upright too, upright wins over the tangent and the tangent over level,
                // whichever is nearer (live2 hm1223-tanh, -tanv, an arc's tangent 2 degrees off the axis, the pointer 55 px off
                // straight along it: TANGENT by the level one, VERTICAL by the upright one; hm1223-feel-hookP s46, s111, s138).
                if ctx.screen.is_some() && !slanted.is_empty() {
                    let along = |i: &Inference| i.constraints.iter().any(|c| matches!(c, AutoConstraint::TangentTo(e) if slanted.contains(e)));
                    if out.iter().any(|i| i.constraints.contains(&AutoConstraint::VerticalLine)) {
                        out.retain(|i| !along(i));
                    } else {
                        // (Level with its own start is level: hm1223-feel-hook s111, the end plumb over another point too.)
                        let own_level = ctx.anchor_point.map(AutoConstraint::HorizontalWith);
                        out.retain(|i| !i.constraints.iter().any(|c| *c == AutoConstraint::HorizontalLine || Some(*c) == own_level));
                    }
                }
            }
        }
    }
    out.sort_by(|x, y| x.priority.cmp(&y.priority).then(x.distance.total_cmp(&y.distance)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(x: f64, y: f64) -> DVec2 {
        DVec2::new(x, y)
    }

    /// A line square to a held line (the Line tool's Horizontal): drawn across it from far off or going on from its
    /// end as a chain, Vertical, as on a free line (live sketch-tools-1119, its cross retake, live2's sketch-line-chain
    /// variants 11-19 17:xx); started on it, at its midpoint or off it, Perpendicular to it (live
    /// sketch-line-from-midpoint, inference-1866 (d) 11-26).
    #[test]
    fn square_to_a_held_line_from_its_midpoint_is_perpendicular() {
        let mut sk = Sketch::new();
        let held = sk.add_line(v(0.0, 0.0), v(4.0, 0.0));
        sk.add_constraint(ConstraintKind::Horizontal { a: held, b: None }).unwrap();
        let free = sk.add_line(v(0.0, 2.0), v(4.0, 2.0));
        let up = |sk: &Sketch, base: EntityId, x: f64, y: f64| {
            let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(v(x, y)), snap_radius: 0.05, woken: vec![base], ..Default::default() };
            infer(sk, v(x + 0.01, y + 1.5), &ctx).into_iter().next().unwrap()
        };
        // Started on it, off or at its midpoint: Perpendicular; on a free line's midpoint: Vertical.
        assert_eq!(up(&sk, held, 1.0, 0.0).kind, InferenceKind::Perpendicular);
        let r = up(&sk, held, 2.0, 0.0);
        assert_eq!((r.kind, r.constraints), (InferenceKind::Perpendicular, vec![AutoConstraint::PerpendicularTo(held)]));
        assert_eq!(up(&sk, free, 2.0, 2.0).kind, InferenceKind::Vertical);
        // From the held line's end, as a chain: Vertical (live sketch-line-chain, retaken 11-19), at its square.
        let (_, end) = sk.endpoints(held).unwrap();
        let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(v(4.0, 0.0)), anchor_point: Some(end), snap_radius: 0.05, woken: vec![held], ..Default::default() };
        let r = infer(&sk, v(4.01, 1.5), &ctx).into_iter().next().unwrap();
        assert_eq!((r.kind, r.constraints.clone()), (InferenceKind::Vertical, vec![AutoConstraint::VerticalLine]));
        assert!((r.position.x - 4.0).abs() < 1e-12);
        // Across it, woken on the way or not, through its midpoint too: Vertical.
        let across = InferenceContext { tool: SketchTool::Line, anchor: Some(v(1.0, -1.0)), snap_radius: 0.05, woken: vec![held], ..Default::default() };
        assert_eq!(infer(&sk, v(1.01, 1.0), &across)[0].constraints, vec![AutoConstraint::VerticalLine]);
        let unwoken = InferenceContext { woken: Vec::new(), ..across.clone() };
        assert_eq!(infer(&sk, v(1.01, 1.0), &unwoken)[0].kind, InferenceKind::Vertical);
        let mid = InferenceContext { anchor: Some(v(2.0, -1.0)), ..across };
        assert_eq!(infer(&sk, v(2.01, 1.0), &mid)[0].constraints, vec![AutoConstraint::VerticalLine]);
    }

    /// A used (projected) line: a line square to it started on its midpoint or across its span is Vertical (live
    /// us172-line-snap, us172-trim-top); started past its end, Perpendicular to it (live us201-mirror-the-used).
    #[test]
    fn square_to_a_used_line_is_perpendicular_only_from_past_its_end() {
        let mut sk = Sketch::new();
        let used = sk.add_line(v(-1.0, -0.5), v(3.0, -0.5));
        sk.entity_mut(used).unwrap().external = true;
        let up = |x: f64, y: f64| {
            let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(v(x, y)), snap_radius: 0.05, ..Default::default() };
            infer(&sk, v(x + 0.01, y + 3.0), &ctx).into_iter().next().unwrap().constraints
        };
        assert_eq!(up(1.0, -0.5), vec![AutoConstraint::VerticalLine]);
        assert_eq!(up(0.0, -1.5), vec![AutoConstraint::VerticalLine]);
        assert_eq!(up(4.0, -2.0), vec![AutoConstraint::PerpendicularTo(used)]);
    }

    /// Live ue470 s95: a horizontal line started on a used upright line 4 mm off its midpoint is Perpendicular to it;
    /// from its midpoint, Horizontal (live perp-reach-vertical-1123).
    #[test]
    fn level_from_a_used_upright_line_off_its_midpoint_is_perpendicular() {
        let mut sk = Sketch::new();
        let used = sk.add_line(v(30.0, -20.0), v(30.0, 20.0));
        sk.entity_mut(used).unwrap().external = true;
        let left = |y: f64| {
            let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(v(30.0, y)), snap_radius: 0.5, ..Default::default() };
            infer(&sk, v(20.0, y + 0.01), &ctx).into_iter().next().unwrap().constraints
        };
        assert_eq!(left(-4.0), vec![AutoConstraint::PerpendicularTo(used)]);
        assert_eq!(left(0.0), vec![AutoConstraint::HorizontalLine]);
    }

    /// Live rev591-spline-down s105: a line from a point 18 px under a level line a solve left 1.2e-9 off level is Vertical.
    #[test]
    fn a_level_line_a_solve_left_a_hair_off_is_level() {
        let mut sk = Sketch::new();
        let level = sk.add_line(v(0.0, 0.5), v(2.0, 0.5 + 2.4e-9));
        let start = sk.add_point(v(0.0, 0.0));
        let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(v(0.0, 0.0)), anchor_point: Some(start), snap_radius: 0.05, woken: vec![level], ..Default::default() };
        assert_eq!(infer(&sk, v(0.001, 4.0), &ctx)[0].constraints, vec![AutoConstraint::VerticalLine]);
    }

    /// Live hist25-chain-in-sketch: a chain's second line, started at the first one's end 15 px over a held edge and
    /// drawn square to it, is Vertical; started at the same spot on no point, Perpendicular to the edge.
    #[test]
    fn a_chain_near_a_held_line_is_vertical() {
        let mut sk = Sketch::new();
        let held = sk.add_line(v(0.0, 0.0), v(4.0, 0.0));
        sk.add_constraint(ConstraintKind::Horizontal { a: held, b: None }).unwrap();
        let first = sk.add_line(v(0.5, 0.1), v(1.5, 0.1));
        let (_, end) = sk.endpoints(first).unwrap();
        let free = InferenceContext { tool: SketchTool::Line, anchor: Some(v(1.5, 0.1)), snap_radius: 0.05, woken: vec![held], ..Default::default() };
        assert_eq!(infer(&sk, v(1.51, 1.5), &free)[0].kind, InferenceKind::Perpendicular);
        let chain = InferenceContext { anchor_point: Some(end), ..free };
        assert_eq!(infer(&sk, v(1.51, 1.5), &chain)[0].constraints, vec![AutoConstraint::VerticalLine]);
    }

    /// A held line with a rectangle drawn after it: a line started on its midpoint plumb over the Origin is Vertical
    /// (live sketch-line-on-line-mid i-v), away from it Perpendicular (live2 levelpar gs, hs), as is one started on it
    /// off the midpoint (-off-midpoint-1mm, -3mm) or on the rectangle's edge midpoint, a later vertical line
    /// notwithstanding.
    #[test]
    fn square_to_an_older_held_line_from_its_midpoint_is_vertical_only_over_the_origin() {
        let mut sk = Sketch::new();
        let held = sk.add_line(v(-2.0, 1.0), v(2.0, 1.0));
        sk.add_constraint(ConstraintKind::Horizontal { a: held, b: None }).unwrap();
        let top = sk.add_line(v(-2.0, -1.0), v(2.0, -1.0));
        let side = sk.add_line(v(2.0, -3.0), v(2.0, -1.0));
        let bottom = sk.add_line(v(-2.0, -3.0), v(2.0, -3.0));
        sk.add_constraint(ConstraintKind::Horizontal { a: bottom, b: None }).unwrap();
        sk.add_constraint(ConstraintKind::Parallel { a: top, b: bottom }).unwrap();
        sk.add_constraint(ConstraintKind::Perpendicular { a: side, b: bottom }).unwrap();
        let up = |sk: &Sketch, base: EntityId, x: f64, y: f64| {
            let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(v(x, y)), snap_radius: 0.05, woken: vec![base], ..Default::default() };
            infer(sk, v(x + 0.01, y + 1.5), &ctx).into_iter().next().unwrap()
        };
        let over_origin = InferenceContext { tool: SketchTool::Line, anchor: Some(v(0.0, 1.0)), snap_radius: 0.05, woken: vec![held], origin: true, ..Default::default() };
        assert_eq!(infer(&sk, v(0.01, 2.5), &over_origin)[0].constraints, vec![AutoConstraint::VerticalLine]);
        for (px, vertical) in [(1.0, true), (4.5, true), (12.5, true), (54.0, false)] {
            let mut sk = Sketch::new();
            let x = px * 0.05 / SNAP_RADIUS_PX;
            let held = sk.add_line(v(x - 0.5, 1.0), v(x + 0.5, 1.0));
            sk.add_constraint(ConstraintKind::Horizontal { a: held, b: None }).unwrap();
            let ctx = InferenceContext { anchor: Some(v(x, 1.0)), woken: vec![held], ..over_origin.clone() };
            let want = if vertical { AutoConstraint::VerticalLine } else { AutoConstraint::PerpendicularTo(held) };
            assert_eq!(infer(&sk, v(x, 1.5), &ctx)[0].constraints, vec![want], "{px} px off the Origin's plumb");
        }
        assert_eq!(up(&sk, held, 0.0, 1.0).constraints, vec![AutoConstraint::PerpendicularTo(held)]);
        assert_eq!(up(&sk, held, -0.3, 1.0).constraints, vec![AutoConstraint::PerpendicularTo(held)]);
        let later = sk.add_line(v(0.0, 1.0), v(0.0, 2.5));
        sk.add_constraint(ConstraintKind::Vertical { a: later, b: None }).unwrap();
        assert_eq!(up(&sk, top, 0.0, -1.0).constraints, vec![AutoConstraint::PerpendicularTo(top)]);
    }

    /// Live te150d-perp (P1-P4): the first line square to a held line takes Perpendicular, a second one Vertical
    /// whatever came between (a Vertical line square to it is no first one); an unrelated line between changes nothing. 1 px = 1 unit here.
    #[test]
    fn a_second_line_square_to_a_held_line_is_vertical() {
        let mut sk = Sketch::new();
        let held = sk.add_line(v(0.0, 0.0), v(120.0, 0.0));
        sk.add_constraint(ConstraintKind::Horizontal { a: held, b: None }).unwrap();
        let up = |sk: &Sketch| {
            let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(v(90.0, -20.0)), snap_radius: 7.5, woken: vec![held], ..Default::default() };
            infer(sk, v(90.01, 70.0), &ctx).into_iter().next().unwrap().kind
        };
        assert_eq!(up(&sk), InferenceKind::Perpendicular, "the first");
        sk.add_line(v(150.0, 60.0), v(180.0, 90.0));
        assert_eq!(up(&sk), InferenceKind::Perpendicular, "after an unrelated line");
        // A rectangle's side, Vertical on its end, is no Perpendicular one (live sk28-trim-rect-side s15).
        let side = sk.add_line(v(120.0, 0.0), v(120.0, 90.0));
        sk.add_constraint(ConstraintKind::Vertical { a: side, b: None }).unwrap();
        assert_eq!(up(&sk), InferenceKind::Perpendicular, "after a Vertical side");
        let first = sk.add_line(v(30.0, -20.0), v(30.0, 70.0));
        sk.add_constraint(ConstraintKind::Perpendicular { a: first, b: held }).unwrap();
        // (te150d is an iso view: the plane foreshortened along y.)
        let iso = crate::geom::ScreenMetric(glam::DMat2::from_cols(v(0.9, 0.1), v(-0.3, 0.6)));
        let in_view = |sk: &Sketch, screen: Option<crate::geom::ScreenMetric>, y: f64| {
            let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(v(90.0, y)), snap_radius: 7.5, woken: vec![held], screen, ..Default::default() };
            infer(sk, v(90.01, 70.0), &ctx).into_iter().next().unwrap().kind
        };
        assert_eq!(in_view(&sk, Some(iso), -20.0), InferenceKind::Vertical, "the second, iso");
        // Live ev1212-zprobe-perp b, d (normal to the sketch): started 18 px off, Perpendicular; a: 36 px off, Vertical.
        assert_eq!(in_view(&sk, None, -18.0), InferenceKind::Perpendicular, "the second, 18 px off, normal to it");
        assert_eq!(in_view(&sk, None, -36.0), InferenceKind::Vertical, "the second, 36 px off, normal to it");
    }

    /// Live's "Reach brackets" (11-21): started within 22.5 px of a held line, or within 30 px of its midpoint, a line
    /// square to it is Perpendicular to it, wherever it ends; else Vertical. 1 px = 1 unit here.
    #[test]
    fn square_to_a_held_line_from_near_it_is_perpendicular() {
        let mut sk = Sketch::new();
        let held = sk.add_line(v(0.0, 0.0), v(120.0, 0.0));
        sk.add_constraint(ConstraintKind::Horizontal { a: held, b: None }).unwrap();
        let up = |x: f64, y: f64| {
            let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(v(x, y)), snap_radius: 7.5, woken: vec![held], ..Default::default() };
            infer(&sk, v(x + 0.01, y + 70.0), &ctx).into_iter().next().unwrap().kind
        };
        // (Each take's start: px from the line / from the midpoint.)
        for (take, x, y, kind) in [
            ("x5 20.1/50.1", 14.1, -20.1, InferenceKind::Perpendicular),
            ("x15-s12 24.2/28.8", 44.4, -24.2, InferenceKind::Perpendicular),
            ("x21-s12 24.2/24.5", 64.7, -24.2, InferenceKind::Perpendicular),
            ("x3-s12 24.2/60.1", 5.0, -24.2, InferenceKind::Vertical),
            ("x9-s12 24.2/42.8", 24.7, -24.2, InferenceKind::Vertical),
            ("x15-s13 26.2/31.2", 43.1, -26.2, InferenceKind::Vertical),
            ("mid-e5 40.3/48", 60.0, -40.3, InferenceKind::Vertical),
            // Live sketch-coincident-constraint: 12 px off the line but 25 px past its end.
            ("past-end 12/23.3", 140.0, -12.0, InferenceKind::Vertical),
            ("past-end 12/19.2", 135.0, -12.0, InferenceKind::Perpendicular),
            // Live ev1214-sketch-fillet-separate-lines s18: 11 px off the line, 21.1 px past its end.
            ("past-end 11/21.1", 138.0, -11.0, InferenceKind::Vertical),
            // Live te150-trim-middle: beside it, 24.0 px off.
            ("beside 24.0/55.5", 10.0, -24.0, InferenceKind::Perpendicular),
        ] {
            assert_eq!(up(x, y), kind, "{take}");
        }
        // Live sk36-trim-rect-top-dims s58: in a re-entered sketch, a line from before it was opened gives Vertical 28 px
        // off its midpoint until woken.
        let reentered = |woken: Vec<EntityId>| {
            let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(v(60.5, -28.0)), snap_radius: 7.5, woken, opened_below: Some(held.0 + 1), ..Default::default() };
            infer(&sk, v(60.51, 70.0), &ctx).into_iter().next().unwrap().kind
        };
        assert_eq!(reentered(Vec::new()), InferenceKind::Vertical);
        assert_eq!(reentered(vec![held]), InferenceKind::Perpendicular);
        // Live workflows-1122 22 s10: across a held vertical line, started 15.5 px off it and 27.7 px off its
        // midpoint: Horizontal.
        let mut sk = Sketch::new();
        let held = sk.add_line(v(0.0, -40.0), v(0.0, 120.0));
        sk.add_constraint(ConstraintKind::Vertical { a: held, b: None }).unwrap();
        let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(v(-15.5, 22.0)), snap_radius: 7.5, woken: vec![held], ..Default::default() };
        let r = infer(&sk, v(100.0, 22.01), &ctx).into_iter().next().unwrap();
        assert_eq!((r.kind, r.constraints), (InferenceKind::Horizontal, vec![AutoConstraint::HorizontalLine]));
        // From its exact midpoint too (live perp-reach-vertical-1123 "mid": MIDPOINT + HORIZONTAL).
        let ctx = InferenceContext { anchor: Some(v(0.0, 40.0)), ..ctx };
        let r = infer(&sk, v(100.0, 40.01), &ctx).into_iter().next().unwrap();
        assert_eq!((r.kind, r.constraints), (InferenceKind::Horizontal, vec![AutoConstraint::HorizontalLine]));
    }

    /// Live2 hm1222-ptcdist (the Point tool), ev1213-sketch-line-end-{1p5,1p75}-outside-circle-rim, px: which lines and
    /// circles near the pointer take the click.
    #[test]
    fn a_curve_reaches_as_live2_hm1222_ptcdist() {
        let screen = Some(crate::geom::ScreenMetric(glam::DMat2::from_diagonal(v(1.0, -1.0))));
        let ctx = InferenceContext { snap_radius: 7.5, screen, ..Default::default() };
        // The pointer on the origin: a line's nearest point from it (y up), or a circle's centre and radius.
        let line = |at: DVec2| {
            let mut sk = Sketch::new();
            let along = at.normalize().perp() * 200.0;
            sk.add_line(at - along, at + along * 1.7);
            sk
        };
        for (at, taken) in [
            (v(0.0, -7.332), true),
            (v(0.0, -8.169), false),
            (v(0.0, 5.502), true),
            (v(0.0, 7.333), false),
            (v(-6.664, 0.0), true),
            (v(-7.832, 0.0), false),
            (v(7.831, 0.0), true),
            (v(-1.0, -1.0) * 4.666, true),
            (v(-1.0, -1.0) * 5.582, false),
            (v(1.0, 1.0) * 4.667, true),
            (v(1.0, 1.0) * 5.582, false),
        ] {
            assert_eq!(!infer(&line(at), DVec2::ZERO, &ctx).is_empty(), taken, "a line at {at:?}");
        }
        // Live 590: a level line's end, the pointer past it along the line.
        // (-7.001: a + (b - a) misses b by a rounding.)
        for (x, taken) in [(-7.0, true), (-7.001, true), (-8.0, false)] {
            let mut sk = Sketch::new();
            sk.add_line(v(x - 100.0, 0.0), v(x, 0.0));
            assert_eq!(!infer(&sk, DVec2::ZERO, &ctx).is_empty(), taken, "a line's end {x}");
        }
        // Live2 hm1222-arcend: a half circle over the top, the pointer right of or below its right end, left of its left one.
        for (right, at, taken) in [
            (true, v(-5.0, 0.0), true),
            (true, v(-6.0, 0.0), true),
            (true, v(-7.0, 0.0), false),
            (true, v(-8.0, 0.0), false),
            (true, v(0.0, 5.0), true),
            (true, v(0.0, 6.0), true),
            (true, v(0.0, 7.0), true),
            (true, v(0.0, 8.0), false),
            (false, v(5.0, 0.0), true),
            (false, v(6.0, 0.0), true),
            (false, v(7.0, 0.0), true),
            (false, v(8.0, 0.0), true),
        ] {
            let mut sk = Sketch::new();
            let radius = 36.5;
            let centre = at + v(if right { -radius } else { radius }, 0.0);
            sk.add_arc_angles(centre, radius, 0.0, std::f64::consts::PI);
            let i = infer(&sk, DVec2::ZERO, &ctx).into_iter().find(|i| i.position.distance(at) < 1e-9);
            assert_eq!(i.is_some(), taken, "an arc's end at {at:?}");
        }
        for (to, radius, taken) in [
            (v(-24.0, -1.0), 18.0, true),
            (v(-25.0, -1.0), 18.0, false),
            (v(-22.5, 36.5), 36.451, true),
            (v(-40.5, 16.5), 36.888, false),
        ] {
            let mut sk = Sketch::new();
            sk.add_circle(to, radius);
            assert_eq!(!infer(&sk, DVec2::ZERO, &ctx).is_empty(), taken, "a circle at {to:?}");
        }
    }

    /// Live2 hm1219-hooksnap s120, s126, s460, hm1219-boxclick s119, s145, s148, ev1213-sketch-line-end-1p5-outside / -inside
    /// and -line-ended-near-circle-rim (mm; pointer, where the Point or the Line's end went): up to 7.3 px off the curve.
    #[test]
    fn a_click_on_a_circle_or_arc_lands_by_its_5_degree_chords() {
        let slot = (v(40.2033, 45.0222), 10.0, Some((v(40.2033, 55.0222), v(40.2033, 35.0222))));
        let wide = (v(-24.9205, -9.8), 17.9238, Some((v(-9.9131, 0.0), v(-39.9279, 0.0))));
        let small = (v(25.0582, -19.964), 4.9566, None);
        let rim = (v(20.1017, 15.0074), 4.9566, None);
        for ((center, radius, ends), px, at, live) in [
            (slot, 0.275365, v(30.0148, 50.2541), v(31.2488, 49.4738)),
            (slot, 0.275365, v(30.5655, 52.1817), v(32.3523, 51.2158)),
            (slot, 0.189643, v(33.1875, 40.0001), v(32.0984, 39.1647)),
            (wide, 0.275365, v(-15.6958, 5.645), v(-15.7281, 5.587)),
            (small, 0.177765, v(22.0429, -16.7988), v(21.6475, -16.3675)),
            (small, 0.177765, v(19.5541, -17.6876), v(20.4206, -18.2146)),
            (rim, 0.275365, v(26.7104, 15.2828), v(25.0579, 14.9467)),
            (rim, 0.275365, v(23.6814, 15.2828), v(25.0469, 15.3425)),
            (rim, 0.275365, v(20.1017, 15.0074) + DVec2::splat(14.0 * 0.275365), v(23.6217, 18.4969)),
            (rim, 0.275365, v(20.1017, 15.0074) + DVec2::splat(8.0 * 0.275365), v(23.6628, 18.455)),
            (rim, 0.275365, v(20.1017 + 15.0 * 0.275365, 15.0074), v(25.0581, 15.0434)),
        ] {
            let mut sk = Sketch::new();
            let c = match ends {
                Some((s, e)) => sk.add_arc(center, s, e),
                None => sk.add_circle(center, radius),
            };
            let ctx = InferenceContext { snap_radius: 7.5 * px, ..Default::default() };
            let on = infer(&sk, at, &ctx).into_iter().find(|i| i.kind == InferenceKind::OnCurve && i.entity == Some(c)).unwrap();
            assert!((on.position - live).length() < 3e-4, "{at:?}: {:?}, live {live:?}", on.position);
        }
        // Past an arc's end: the end, no chord's line run on.
        let mut sk = Sketch::new();
        let c = sk.add_arc(v(0.0, 0.0), v(10.0, 0.0), v(0.0, 10.0));
        assert_eq!(sk.curve(c).unwrap().closest_on_chords(v(10.0, -0.1)), None);
    }

    #[test]
    fn snaps() {
        let mut sk = Sketch::new();
        let l = sk.add_line(v(0.0, 0.0), v(2.0, 0.0));
        let c = sk.add_circle(v(5.0, 0.0), 1.0);
        let ctx = InferenceContext { snap_radius: 0.1, ..Default::default() };
        let (s, _) = sk.endpoints(l).unwrap();
        let r = infer(&sk, v(0.05, 0.02), &ctx);
        assert_eq!(r[0].kind, InferenceKind::Endpoint);
        assert_eq!(r[0].constraints, vec![AutoConstraint::CoincidentPoint(s)]);
        let r = infer(&sk, v(1.02, 0.03), &ctx);
        assert_eq!(r[0].kind, InferenceKind::Midpoint);
        // no circle quadrants: on the curve where the cursor is
        let r = infer(&sk, v(5.03, 0.98), &ctx);
        assert_eq!(r[0].kind, InferenceKind::OnCurve);
        assert!((r[0].position - v(5.0, 1.0)).length() > 1e-3, "{:?}", r[0].position);
        let r = infer(&sk, v(5.02, -0.05), &ctx);
        assert_eq!(r[0].kind, InferenceKind::Center);
        let r = infer(&sk, v(1.5, 0.05), &ctx);
        assert_eq!(r[0].kind, InferenceKind::OnCurve);
        assert!((r[0].position - v(1.5, 0.0)).length() < 1e-12);
        let r = infer(&sk, v(5.6, 0.85), &ctx);
        assert!(r.iter().any(|x| x.kind == InferenceKind::OnCurve && x.entity == Some(c)));
        // alignment: only with a woken point (live: one the cursor passed over)
        let (_, le) = sk.endpoints(l).unwrap();
        assert!(infer(&sk, v(2.05, 3.0), &ctx).is_empty());
        let r = infer(&sk, v(2.05, 3.0), &InferenceContext { woken: vec![le], ..ctx.clone() });
        assert_eq!(r[0].kind, InferenceKind::AlignVertical);
        assert!((r[0].position.x - 2.0).abs() < 1e-12);
        // line tool: horizontal from an endpoint; square to the chain's level segment, Vertical, never Perpendicular to
        // it (live sketch-line-chain, retaken 11-19)
        let (_, e) = sk.endpoints(l).unwrap();
        let ctx2 = InferenceContext { tool: SketchTool::Line, anchor: Some(v(2.0, 0.0)), anchor_point: Some(e), snap_radius: 0.1, ..Default::default() };
        let r = infer(&sk, v(2.02, 3.0), &ctx2);
        assert_eq!(r[0].kind, InferenceKind::Vertical, "{r:?}");
        assert!(!r.iter().any(|x| x.kind == InferenceKind::Perpendicular), "{r:?}");
        // Square to a vertical one, Horizontal (live msr397-revolve-spline s13: (30, 0) -> (20, 0) -> (20, 30) -> (30, 30)).
        let up = sk.add_line(v(2.0, 0.0), v(2.0, 3.0));
        let (_, top) = sk.endpoints(up).unwrap();
        let ctx3 = InferenceContext { anchor: Some(v(2.0, 3.0)), anchor_point: Some(top), ..ctx2.clone() };
        for y in [3.0 - 1e-7, 3.0, 3.0 + 1e-7] {
            let r = infer(&sk, v(3.0, y), &ctx3);
            assert_eq!(r[0].kind, InferenceKind::Horizontal, "{r:?}");
            assert!(!r.iter().any(|x| x.kind == InferenceKind::Perpendicular), "{r:?}");
        }
        let r = infer(&sk, v(3.0, 3.0 * 0.01), &ctx2);
        assert!(r.iter().any(|x| x.kind == InferenceKind::Horizontal));
        let k = AutoConstraint::HorizontalLine.to_constraint(EntityId(99), Some(l)).unwrap();
        assert_eq!(k, ConstraintKind::Horizontal { a: l, b: None });
    }

    /// Live ("skb (10-25) sketch inference"): a horizontal line ending under
    /// a woken point gets Horizontal + Vertical with that point.
    #[test]
    fn horizontal_line_and_woken_point_alignment_combine() {
        let mut sk = Sketch::new();
        let p = sk.add_point(v(2.0, 3.0));
        let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(v(4.0, 6.0)), snap_radius: 0.1, woken: vec![p], ..Default::default() };
        let r = infer(&sk, v(2.03, 6.03), &ctx);
        assert_eq!(r[0].constraints, vec![AutoConstraint::HorizontalLine, AutoConstraint::VerticalWith(p)]);
        assert!((r[0].position - v(2.0, 6.0)).length() < 1e-12);
        let r = infer(&sk, v(2.03, 6.03), &InferenceContext { woken: vec![], ..ctx });
        assert_eq!(r[0].constraints, vec![AutoConstraint::HorizontalLine]);
    }

    /// Live2 hm1230-sk-copyinner (two takes): a line ends level or upright with a hovered point of a spline and with its
    /// offset's end, never with the points inside the offset.
    #[test]
    fn no_line_goes_level_with_a_point_inside_an_offsets_spline() {
        let mut sk = Sketch::new();
        let s = sk.add_fit_spline(&[v(-49.978, 0.0), v(-29.949, 12.06), v(-14.898, 10.091), v(0.0, 0.0)].map(|p| p * 1e-3)).unwrap();
        let copy = sk.offset(&[s], 3e-3).unwrap().created.into_iter().find(|e| sk.curve(*e).is_some()).unwrap();
        let points = |id: EntityId| match &sk.entity(id).unwrap().geometry {
            Geometry::FitSpline { points: p, .. } | Geometry::BSpline { control: p, .. } => p.clone(),
            g => panic!("a spline: {g:?}"),
        };
        let level = |p: EntityId, upright: bool| {
            let at = sk.point(p).unwrap();
            let off = if upright { v(0.2e-3, 9e-3) } else { v(9e-3, 0.2e-3) };
            let anchor = at + off + v(7e-3, 21e-3);
            let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(anchor), snap_radius: 1e-3, woken: vec![p], ..Default::default() };
            let with = if upright { AutoConstraint::VerticalWith(p) } else { AutoConstraint::HorizontalWith(p) };
            infer(&sk, at + off, &ctx).iter().any(|i| i.constraints.contains(&with))
        };
        let inside = points(copy);
        assert!(inside.len() > 3, "{}", inside.len());
        for upright in [false, true] {
            for p in points(s).into_iter().chain([inside[0], inside[inside.len() - 1]]) {
                assert!(level(p, upright), "{p:?}, upright {upright}");
            }
            for p in &inside[1..inside.len() - 1] {
                assert!(!level(*p, upright), "inside, {p:?}, upright {upright}");
            }
        }
    }

    /// Live2 wake-parallel: a woken model edge's end aligns as a woken point does (its placeholder id), with sketch
    /// points too.
    #[test]
    fn a_woken_point_outside_the_sketch_aligns() {
        let mut sk = Sketch::new();
        let p = sk.add_point(v(-5.0, 3.0));
        let end = EntityId(u32::MAX - 2);
        let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(v(-8.0, -4.0)), snap_radius: 0.1, woken: vec![p], woken_at: vec![(end, v(2.0, 1.0))], ..Default::default() };
        let r = infer(&sk, v(2.04, 7.0), &ctx);
        assert_eq!(r[0].constraints, vec![AutoConstraint::VerticalWith(end)]);
        assert!((r[0].position - v(2.0, 7.0)).length() < 1e-12);
        let r = infer(&sk, v(2.04, 3.03), &ctx);
        assert_eq!(r[0].constraints, vec![AutoConstraint::HorizontalWith(p), AutoConstraint::VerticalWith(end)]);
    }

    /// Live2 dim-arc-1210: level with a line's end and its woken midpoint alike (the midpoint a rounding nearer), the
    /// end is the one aligned with.
    #[test]
    fn a_sketch_point_wins_a_level_tie_with_a_woken_midpoint() {
        let mut sk = Sketch::new();
        let end = sk.add_point(v(14.0, 4.0));
        let mid = EntityId(u32::MAX - 5);
        let ctx = InferenceContext { tool: SketchTool::Arc, snap_radius: 0.1, woken: vec![end], woken_at: vec![(mid, v(9.0, 4.0 + 1e-13))], ..Default::default() };
        let r = infer(&sk, v(28.0, 4.03), &ctx);
        assert_eq!(r[0].constraints, vec![AutoConstraint::HorizontalWith(end)]);
    }

    /// Live (feel/sketch.json, interaction-feel.md "Two at once"): a line's end both horizontal and on a line gets
    /// both; a point snap beats horizontal; a point beats the line it ends.
    #[test]
    fn two_inferences_at_once_as_live() {
        let mut sk = Sketch::new();
        let wall = sk.add_line(v(3.0, -1.0), v(3.0, 3.0));
        let line = SketchTool::Line;
        let ctx = InferenceContext { tool: line, anchor: Some(v(0.0, 0.0)), snap_radius: 0.1, ..Default::default() };
        let r = infer(&sk, v(3.02, 0.03), &ctx);
        assert!(r[0].constraints.contains(&AutoConstraint::HorizontalLine) && r[0].constraints.contains(&AutoConstraint::OnCurve(wall)), "{:?}", r[0]);
        let p = sk.add_point(v(6.0, 0.06));
        let r = infer(&sk, v(6.02, 0.02), &ctx);
        assert_eq!((r[0].kind, r[0].constraints.first().cloned()), (InferenceKind::Endpoint, Some(AutoConstraint::CoincidentPoint(p))), "{:?}", r[0]);
        let (_, top) = sk.endpoints(wall).unwrap();
        let r = infer(&sk, v(3.03, 2.98), &InferenceContext { anchor: Some(v(0.0, 6.0)), ..ctx });
        assert_eq!(r[0].constraints.first().cloned(), Some(AutoConstraint::CoincidentPoint(top)), "{:?}", r[0]);
    }

    #[test]
    fn tangent_hint_from_arc_end() {
        let mut sk = Sketch::new();
        let a = sk.add_arc(v(0.0, 0.0), v(1.0, 0.0), v(0.0, 1.0));
        let (_, e) = sk.endpoints(a).unwrap();
        let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(v(0.0, 1.0)), anchor_point: Some(e), snap_radius: 0.05, ..Default::default() };
        // tangent direction at the arc end (CCW) continues toward -x
        let r = infer(&sk, v(-2.0, 1.02), &ctx);
        let t = r.iter().find(|x| x.kind == InferenceKind::Tangent).expect("tangent hint");
        assert_eq!(t.constraints, vec![AutoConstraint::TangentTo(a)]);
        assert!((t.position - v(-2.0, 1.0)).length() < 1e-9);
    }

    /// Live sn187-arc-end s27: a line from a slanted arc's end, its other end 7 px beside the arc's radius, ends at the
    /// pointer (no recording has a line snapped along the radius).
    #[test]
    fn a_line_off_an_arcs_end_takes_nothing_along_its_radius() {
        let screen = Some(crate::geom::ScreenMetric(glam::DMat2::from_diagonal(v(1.0, -1.0))));
        let mut sk = Sketch::new();
        let at = |d: f64| DVec2::from_angle(d.to_radians()) * 40.0;
        let arc = sk.add_arc(v(0.0, 0.0), at(27.1), at(152.9));
        let (end, _) = sk.endpoints(arc).unwrap();
        let start = sk.point(end).unwrap();
        let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(start), anchor_point: Some(end), snap_radius: 7.5, screen, ..Default::default() };
        let out = start.normalize();
        assert!(infer(&sk, start + out * 66.0 + out.perp() * 7.0, &ctx).is_empty());
    }

    /// Live2 hm1223-tanh, -tanv, -tanr and hm1223-feel-hookP (s46, s111, s138): a line from an arc's end, its tangent 2 degrees off the
    /// axis: TANGENT where it could be level too, VERTICAL where it could be upright; the tangent reaches 7.5 px
    /// from the middle of the pointer's pixel at any length. (px here: 1.)
    #[test]
    fn a_line_off_an_arcs_end_is_upright_before_tangent_and_tangent_before_level() {
        let screen = Some(crate::geom::ScreenMetric(glam::DMat2::from_diagonal(v(1.0, -1.0))));
        for (degrees, axis) in [(88.0f64, v(1.0, 0.0)), (-2.0, v(0.0, 1.0))] {
            let mut sk = Sketch::new();
            let at = |d: f64| DVec2::from_angle(d.to_radians()) * 90.0;
            let arc = sk.add_arc(v(0.0, 0.0), at(degrees), at(degrees + 100.0));
            let (end, _) = sk.endpoints(arc).unwrap();
            let start = sk.point(end).unwrap();
            let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(start), anchor_point: Some(end), snap_radius: 7.5, screen, ..Default::default() };
            let upright = axis.y > 0.0;
            let along = start.perp().normalize() * if upright { 1.0 } else { -1.0 };
            let first = |q: DVec2| infer(&sk, q, &ctx).first().map(|i| i.constraints.clone());
            let (tangent, plumb) = (Some(vec![AutoConstraint::TangentTo(arc)]), Some(vec![AutoConstraint::VerticalLine]));
            for len in [55.0, 110.0] {
                assert_eq!(first(start + axis * len), if upright { plumb.clone() } else { tangent.clone() }, "{len} px straight along the axis, upright {upright}");
            }
            if !upright {
                // The start and a point plumb under the end awake, the pointer 1 px under level (hm1223-feel-hook s111).
                let mut with = sk.clone();
                let under = with.add_point(start + v(109.0, -77.0));
                let ctx = InferenceContext { woken: vec![end, under], ..ctx.clone() };
                let all = infer(&with, start + v(110.0, -1.0), &ctx);
                assert!(all.iter().any(|i| i.constraints == [AutoConstraint::TangentTo(arc)]), "{all:?}");
                assert!(!all.iter().any(|i| i.constraints.iter().any(|c| matches!(c, AutoConstraint::HorizontalLine | AutoConstraint::HorizontalWith(_)))), "{all:?}");
            }
            for len in [145.0, 300.0] {
                let middle = v(0.5, -0.5);
                for side in [-1.0, 1.0] {
                    let far = |px: f64| start + along * len + along.perp() * side * px - middle;
                    let tangent_at = |px: f64| first(far(px)) == tangent;
                    assert!(tangent_at(7.4) || (upright && side > 0.0), "7.4 px off at {len} px, upright {upright}, side {side}");
                    assert!(!tangent_at(7.6), "7.6 px off at {len} px, upright {upright}, side {side}");
                }
            }
        }
    }

    /// Live2 (mm, 0.1459 a pixel): a line drawn on from the end of a Center point arc's quarter is TANGENT at the arc's
    /// right and at its bottom drawn counter-clockwise, else HORIZONTAL or VERTICAL. A quarter held TANGENT at its other end
    /// (hm1228-sk-ofschain s40) is not.
    #[test]
    fn a_line_on_from_a_centre_point_quarter_is_tangent_at_its_right_and_bottom() {
        let screen = Some(crate::geom::ScreenMetric(glam::DMat2::from_diagonal(v(1.0, -1.0) / 0.1459)));
        let (level, upright) = (Some(AutoConstraint::HorizontalLine), Some(AutoConstraint::VerticalLine));
        // The arc's centre, where it was drawn from and to, the line's end; None: TANGENT.
        for (name, centre, from, to, end, want) in [
            ("arccentre s102", v(29.0057, 28.0018), v(-1.0, 0.0), v(0.0, -1.0), v(54.0953, 16.0405), None),
            ("arccentre2 s48", v(-40.8658, 16.6239), v(-1.0, 0.0), v(0.0, -1.0), v(-15.9221, 4.5168), None),
            ("arccentre4 s50", v(-51.9519, 20.1248), v(0.0, -1.0), v(1.0, 0.0), v(-39.8448, 32.0861), None),
            ("arccentre4 s98", v(-13.88, 20.1248), v(0.0, 1.0), v(1.0, 0.0), v(-1.9187, 8.0176), None),
            ("arccentre s53", v(-40.8658, 18.0826), v(-1.0, 0.0), v(0.0, 1.0), v(-15.9221, 30.1898), level),
            ("arccentre2 s144", v(-28.9045, -18.9682), v(1.0, 0.0), v(0.0, 1.0), v(-53.9941, -7.0069), level),
            ("arccentre2 s192", v(43.0092, -19.9893), v(1.0, 0.0), v(0.0, -1.0), v(18.0655, -32.0965), level),
            ("arccentre4 s146", v(50.0109, 20.1248), v(0.0, -1.0), v(-1.0, 0.0), v(37.9037, 32.0861), upright),
            ("arccentre4 s194", v(-27.8835, -21.8856), v(0.0, 1.0), v(-1.0, 0.0), v(-39.8448, -33.9928), upright),
        ] {
            let mut sk = Sketch::new();
            let radius = if to.x == 0.0 { (end.y - centre.y).abs() } else { (end.x - centre.x).abs() };
            let counter_clockwise = from.perp_dot(to) > 0.0;
            let (a, b) = if counter_clockwise { (from, to) } else { (to, from) };
            let arc = sk.add_arc(centre, centre + a * radius, centre + b * radius);
            let (first, last) = sk.endpoints(arc).unwrap();
            let leaving = if counter_clockwise { last } else { first };
            let start = sk.point(leaving).unwrap();
            let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(start), anchor_point: Some(leaving), snap_radius: 7.5, screen, ..Default::default() };
            let across = (end - start).perp().normalize() * 0.1459;
            let want = want.unwrap_or(AutoConstraint::TangentTo(arc));
            for side in [-1.0, 0.0, 1.0] {
                let all = infer(&sk, end + across * side, &ctx);
                assert_eq!(all.first().map(|i| i.constraints.clone()), Some(vec![want]), "{name}, {side} px beside: {all:?}");
            }
        }
    }

    /// Live2 (mm, 0.2754 a pixel): a line drawn on from an arc's end that is level or upright itself is HORIZONTAL or
    /// VERTICAL, not TANGENT, exactly along it or a pixel beside: hm1229-sk-arclevel s34, s67, hm1218-arcs s95,
    /// hm1224-ses-arcprofile s32, hm1228-sk-ofschain s40, s141.
    #[test]
    fn a_line_on_from_an_arcs_level_or_upright_end_is_level_or_upright() {
        let screen = Some(crate::geom::ScreenMetric(glam::DMat2::from_diagonal(v(1.0, -1.0) / 0.2754)));
        for (name, centre, from, to, end) in [
            ("arclevel s34", v(0.0, 0.0), v(20.1127, 0.0), v(0.0, 20.1127), v(-39.8502, 20.1127)),
            ("arclevel s67", v(0.0, -79.9492), v(0.0, -99.7309), v(0.0, -60.1675), v(-39.8502, -60.1675)),
            ("arcs s95", v(30.0148, 10.1197), v(30.0148, 0.0001), v(30.0148, 20.2393), v(10.1885, 20.2393)),
            ("arcprofile s32", v(-19.8263, -14.8697), v(-19.8263, -39.7902), v(-19.8263, 10.0508), v(-89.769, 10.0508)),
            ("ofschain s40", v(-49.8411, -19.964), v(-49.8411, -29.8772), v(-39.9279, -19.964), v(-39.9279, 10.0508)),
            ("ofschain s141", v(70.2181, -19.964), v(70.2181, -29.8772), v(80.1313, -19.964), v(80.1313, 10.0508)),
        ] {
            let mut sk = Sketch::new();
            let arc = sk.add_arc(centre, from, to);
            if name.starts_with("ofschain") {
                let before = sk.add_line(from - v(20.0, 0.0), from);
                sk.add_constraint(ConstraintKind::Tangent { a: before, b: arc }).unwrap();
            }
            let (_, last) = sk.endpoints(arc).unwrap();
            let start = sk.point(last).unwrap();
            let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(start), anchor_point: Some(last), snap_radius: 7.5, screen, ..Default::default() };
            let level = (end - start).y.abs() < 1e-3;
            let (across, want) = if level { (v(0.0, 0.2754), AutoConstraint::HorizontalLine) } else { (v(0.2754, 0.0), AutoConstraint::VerticalLine) };
            for side in [-1.0, 0.0, 1.0] {
                let all = infer(&sk, end + across * side, &ctx);
                assert_eq!(all.first().map(|i| i.constraints.clone()), Some(vec![want]), "{name}, {side} px beside: {all:?}");
                assert!(!all.iter().any(|i| i.constraints.contains(&AutoConstraint::TangentTo(arc))), "{name}, {side} px beside: {all:?}");
            }
        }
    }

    /// Live2 feel (sketch) (1): a line ending on a circle within 6 px along it of the true tangent point from the line's
    /// start ends there, Tangent + Coincident; 10 px off, only on the circle. (px here: 0.01; snap radius 7.5 px.)
    #[test]
    fn a_line_ends_tangent_on_a_circle_near_the_tangent_point() {
        let mut sk = Sketch::new();
        let c = sk.add_circle(v(0.0, 0.0), 1.0);
        let start = v(-3.0, 0.0);
        let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(start), snap_radius: 0.075, ..Default::default() };
        // The tangent point from (-3, 0) on the upper side.
        let t = v(-1.0 / 3.0, (8.0f64).sqrt() / 3.0);
        let along = |px: f64| {
            let a = t.y.atan2(t.x) - px * 0.01;
            v(a.cos(), a.sin())
        };
        let tangent = |q: DVec2| infer(&sk, q, &ctx).into_iter().find(|i| i.kind == InferenceKind::Tangent);
        let lit = tangent(along(6.0)).expect("6 px along the circle: tangent");
        assert_eq!(lit.constraints, vec![AutoConstraint::OnCurve(c), AutoConstraint::TangentTo(c)]);
        assert!((lit.position - t).length() < 1e-12, "at the tangent point: {}", lit.position);
        assert!(tangent(along(-6.0)).is_some(), "either side of it");
        assert!(tangent(along(10.0)).is_none(), "10 px: only on the circle");
        assert!(infer(&sk, along(10.0), &ctx).iter().any(|i| i.kind == InferenceKind::OnCurve));
    }

    /// Live2 hm1224-rimtangent-edge s60, s84, s96 (t1 = t2; mm): a line leading away from a hovered circle is tangent
    /// to it backwards, the circle on its right, its end beside the pointer.
    #[test]
    fn a_line_leading_away_from_a_hovered_circle_is_tangent_to_it_backwards() {
        let mut sk = Sketch::new();
        let c = sk.add_circle(v(60.0296, 5.3696), 20.1017);
        for (start, pointer, end) in [
            (v(34.4206, 10.0508), v(-7.4349, 81.0951), v(-5.6607, 82.0822)),
            (v(68.5659, 29.8771), v(145.6682, 60.1673), v(146.3707, 58.2401)),
            (v(83.1603, 17.4857), v(114.2766, 6.7465), v(113.4678, 4.8124)),
        ] {
            let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(start), snap_radius: 7.5 / 3.63154, woken: vec![c], screen: Some(crate::geom::ScreenMetric(glam::DMat2::from_diagonal(v(1.0, -1.0)))), ..Default::default() };
            let got = infer(&sk, pointer, &ctx).into_iter().next().expect("lit");
            assert_eq!((got.kind, got.constraints.clone()), (InferenceKind::Tangent, vec![AutoConstraint::TangentTo(c)]), "{end}");
            assert!((got.position - end).length() < 2e-3, "{} for {end}", got.position);
        }
    }

    /// Live2 hm1218-vperp2 s429 (t1 = t2, mm): an upright line ending 8.2 px short of an edge stays free of it; at 7 px it
    /// ends on it.
    #[test]
    fn an_upright_line_ends_on_an_edge_within_a_points_reach_only() {
        const PX: f64 = 0.27363;
        for (px, on_edge) in [(8.18, false), (7.0, true)] {
            let mut sk = Sketch::new();
            let edge = sk.add_line(v(0.0, 0.0), v(60.0, 0.0));
            let ctx = InferenceContext {
                tool: SketchTool::Line,
                anchor: Some(v(20.0, 40.0)),
                snap_radius: 7.5 * PX,
                screen: Some(crate::geom::ScreenMetric(glam::DMat2::from_diagonal(v(1.0, -1.0)))),
                ..Default::default()
            };
            let got = infer(&sk, v(20.0, px * PX), &ctx);
            assert_eq!(got[0].constraints.contains(&AutoConstraint::OnCurve(edge)), on_edge, "{px} px: {:?}", got[0]);
        }
    }

    /// Live2 hm1225-lowpath, hm1225-lowgrid (t1 = t2), hm1224-crossway, hm1224-crosslevel, te150g-p2b (mm): a level line drawn
    /// across an upright one, either way, is Perpendicular to one drawn downward that the pointer passed on its way to the
    /// start, however low; Horizontal across one it didn't pass and across one drawn upward.
    #[test]
    fn a_level_line_across_an_upright_one_drawn_downward_is_perpendicular_when_that_was_passed_before() {
        let down = [
            (v(-139.89, 33.18), v(-139.89, -6.75), v(-149.80, 13.08), v(-129.97, 13.08)),
            (v(140.16, 33.18), v(140.16, -6.75), v(130.25, 8.95), v(150.07, 8.95)),
            (v(20.1, 90.18), v(20.1, 50.25), v(30.01, 72.28), v(10.19, 72.28)),
            (v(-97.75, 40.07), v(-97.75, 0.0), v(-107.94, 22.44), v(-87.84, 22.44)),
            (v(72.15, 40.07), v(72.15, 0.0), v(82.06, 22.44), v(62.23, 22.44)),
            (v(-59.75, 40.07), v(-59.75, 0.0), v(-71.87, 5.09), v(-47.91, 5.09)),
            (v(-59.75, 40.07), v(-59.75, 0.0), v(-71.87, 30.15), v(-47.91, 30.15)),
        ];
        let up = down.map(|(a, b, s, e)| (b, a, s, e));
        for (upright, lines) in [("down", down), ("up", up)] {
            for (from, to, start, end) in lines {
                for passed in [true, false] {
                    let mut sk = Sketch::new();
                    let l = sk.add_line(from, to);
                    sk.add_constraint(ConstraintKind::Vertical { a: l, b: None }).unwrap();
                    let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(start), snap_radius: 7.5 / 3.63154, passed: if passed { vec![l] } else { vec![] }, ..Default::default() };
                    let got = infer(&sk, end, &ctx).into_iter().find(|i| matches!(i.kind, InferenceKind::Perpendicular | InferenceKind::Horizontal)).expect("lit");
                    let want = if passed && upright == "down" { InferenceKind::Perpendicular } else { InferenceKind::Horizontal };
                    assert_eq!(got.kind, want, "{from} to {to}, drawn from {start}, passed {passed}");
                }
            }
        }
    }

    /// Live2 hm1225-lowicons, hm1224-lowlevel (t1 = t2, mm): with "Show constraints" on, a level line across an upright one
    /// drawn downward to the Origin's level is Horizontal, passed before or not; across one ending elsewhere Perpendicular.
    #[test]
    fn a_level_line_across_an_upright_one_ending_level_with_the_origin_goes_by_the_shown_constraints() {
        for (bottom, shown, want) in [(0.0, false, InferenceKind::Perpendicular), (0.0, true, InferenceKind::Horizontal), (7.02, true, InferenceKind::Perpendicular)] {
            let mut sk = Sketch::new();
            let l = sk.add_line(v(-59.75, bottom + 40.07), v(-59.75, bottom));
            sk.add_constraint(ConstraintKind::Vertical { a: l, b: None }).unwrap();
            let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(v(-71.87, 22.17)), snap_radius: 7.5 / 3.63154, passed: vec![l], constraints_shown: shown, ..Default::default() };
            let got = infer(&sk, v(-47.91, 22.17), &ctx).into_iter().find(|i| matches!(i.kind, InferenceKind::Perpendicular | InferenceKind::Horizontal)).expect("lit");
            assert_eq!(got.kind, want, "ending at {bottom}, constraints shown {shown}");
        }
    }

    /// Live2 hm1224-ses-slotplate s58 (three takes), s83 (mm): a level line drawn toward an upright one drawn downward, 145 px
    /// short of it, is Perpendicular to it when the pointer woke that on its way to the start, else Horizontal.
    #[test]
    fn a_level_line_toward_a_woken_upright_one_drawn_downward_is_perpendicular() {
        for (woke, want) in [(true, InferenceKind::Perpendicular), (false, InferenceKind::Horizontal)] {
            let mut sk = Sketch::new();
            let l = sk.add_line(v(80.0, 55.0), v(80.0, -55.0));
            sk.add_constraint(ConstraintKind::Vertical { a: l, b: None }).unwrap();
            let ctx = InferenceContext {
                tool: SketchTool::Line,
                anchor: Some(v(-39.93, 15.01)),
                snap_radius: 7.5 / 3.63154,
                passed: if woke { vec![l] } else { vec![] },
                ..Default::default()
            };
            let got = infer(&sk, v(40.2, 15.01), &ctx).into_iter().find(|i| matches!(i.kind, InferenceKind::Perpendicular | InferenceKind::Horizontal)).expect("lit");
            assert_eq!(got.kind, want, "woken: {woke}");
        }
    }

    /// Live2 hm1218-vperp s211, s387 (t1 = t2), us201-mirror-the-used (mm): an upright line begun past the end of a level
    /// used line is Perpendicular to it, past the end of a model edge that a constraint names, Vertical.
    #[test]
    fn an_upright_line_past_a_named_model_edge_is_vertical_past_a_used_line_perpendicular() {
        for (named, want) in [(false, InferenceKind::Perpendicular), (true, InferenceKind::Vertical)] {
            let mut sk = Sketch::new();
            let l = sk.add_line(v(0.0, 40.0), v(60.0, 40.0));
            sk.set_external(l, true).unwrap();
            sk.set_reference_only(l, named).unwrap();
            let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(v(92.67, 12.99)), snap_radius: 7.5 / 3.63154, ..Default::default() };
            assert_eq!(infer(&sk, v(92.67, 21.24), &ctx)[0].kind, want, "named {named}");
        }
    }

    /// Live sn200-tangent-end s24: a line from (0, 10.6) ending 0.5 mm right of a circle's bottom tangent point (about 2
    /// px at 3.6 px/mm) ends tangent there, not level on the circle 1.9 mm further right.
    #[test]
    fn a_line_near_a_circles_tangent_point_takes_it_over_level_on_the_circle() {
        let mut sk = Sketch::new();
        let c = sk.add_circle(v(20.1017, 20.2393), 9.9131);
        let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(v(0.0, 10.6016)), snap_radius: 7.5 / 3.6, ..Default::default() };
        let r = infer(&sk, v(20.5, 10.6016), &ctx);
        assert_eq!(r[0].constraints, vec![AutoConstraint::OnCurve(c), AutoConstraint::TangentTo(c)], "{r:?}");
    }

    /// Live te152-origin and live2 sk1216-inf-mid-origin (normal to): a Line start 6 px right of the Origin lands on it, a
    /// line's middle 8 px past the pointer or not; 7 px right is horizontal with it.
    #[test]
    fn the_origin_takes_a_point_within_6_px_on_screen() {
        let mut sk = Sketch::new();
        let ctx = InferenceContext { tool: SketchTool::Line, snap_radius: 7.5, origin: true, screen: Some(crate::geom::ScreenMetric(glam::DMat2::IDENTITY)), ..Default::default() };
        let got = |sk: &Sketch, x: f64, y: f64| infer(sk, v(x, y), &ctx).first().map(|i| i.constraints.clone());
        let on_it = Some(vec![AutoConstraint::CoincidentPoint(ORIGIN)]);
        assert_eq!(got(&sk, 5.0, 0.0), on_it);
        assert_eq!(got(&sk, 6.0, 0.0), on_it);
        assert_ne!(got(&sk, 6.0, 6.5), on_it);
        assert_eq!(got(&sk, 7.0, 0.0), Some(vec![AutoConstraint::HorizontalWith(ORIGIN)]));
        let upright = sk.add_line(v(14.0, 30.0), v(14.0, -30.0));
        assert_eq!(got(&sk, 6.0, 0.0), on_it);
        assert_eq!(got(&sk, 8.0, 0.0), Some(vec![AutoConstraint::MidpointOf(upright)]));
    }

    /// Live2 sk1216-inf-isect-end: a Line started on two lines' crossing is on both.
    #[test]
    fn a_start_on_two_lines_crossing_is_on_both() {
        let mut sk = Sketch::new();
        let h = sk.add_line(v(-60.0, 0.0), v(100.0, 0.0));
        let u = sk.add_line(v(0.0, -40.0), v(0.0, 100.0));
        let ctx = InferenceContext { tool: SketchTool::Line, snap_radius: 7.5, screen: Some(crate::geom::ScreenMetric(glam::DMat2::IDENTITY)), ..Default::default() };
        let first = infer(&sk, v(2.0, -1.0), &ctx).into_iter().next().expect("a snap");
        assert_eq!(first.position, v(0.0, 0.0), "{first:?}");
        assert!(first.constraints.contains(&AutoConstraint::OnCurve(h)) && first.constraints.contains(&AutoConstraint::OnCurve(u)), "{first:?}");
    }

    /// Live2 sk1216-inf-vtx-point / -line-point: a lone sketch Point snaps 8.4 px off (to the pointer's right), 9.6 doesn't; a
    /// line's end keeps its 7.5 px square.
    #[test]
    fn a_lone_point_reaches_9_px_a_lines_end_7p5() {
        let mut sk = Sketch::new();
        let p = sk.add_point(v(100.0, 0.0));
        let l = sk.add_line(v(200.0, 0.0), v(300.0, 50.0));
        let ctx = InferenceContext { tool: SketchTool::Line, snap_radius: 7.5, screen: Some(crate::geom::ScreenMetric(glam::DMat2::IDENTITY)), ..Default::default() };
        let got = |at: DVec2| infer(&sk, at, &ctx).first().map(|i| i.constraints.clone());
        assert_eq!(got(v(91.6, 0.0)), Some(vec![AutoConstraint::CoincidentPoint(p)]), "8.4 px left of the Point");
        assert_eq!(got(v(100.0, 8.4)), Some(vec![AutoConstraint::CoincidentPoint(p)]), "8.4 px below it");
        assert_ne!(got(v(90.4, 0.0)), Some(vec![AutoConstraint::CoincidentPoint(p)]), "9.6 px off");
        let (s, _) = sk.entity(l).and_then(|e| e.endpoints()).unwrap();
        assert_ne!(got(v(200.0, 8.4)), Some(vec![AutoConstraint::CoincidentPoint(s)]), "a line's end 8.4 px off");
    }

    /// A middle's box is square to the screen, whatever the line's direction, and lies to the pointer's right: live2
    /// 12-27, lines at 30, 45 and 60 deg clicked round their middle, and sk28-trim-drag-through-undo s23 in the isometric view. The offsets are the pointer's from the middle, in
    /// px, x right, y down.
    #[test]
    fn a_lines_middle_is_a_box_square_to_the_screen() {
        let screen = Some(crate::geom::ScreenMetric(glam::DMat2::from_diagonal(v(1.0, -1.0))));
        let ctx = InferenceContext { tool: SketchTool::Line, snap_radius: 7.5, origin: false, screen, ..Default::default() };
        for (deg, right, down, takes) in [
            (45.0, 6.0, -7.0, true), (45.0, 7.0, -7.0, false), (45.0, -7.0, 7.0, true), (45.0, -7.0, 8.0, false),
            (30.0, 6.0, -3.0, true), (30.0, 7.0, -4.0, false), (30.0, -8.0, 4.0, true), (30.0, -9.0, 5.0, false),
            (60.0, 5.0, -7.75, true), (60.0, 5.0, -8.75, false), (60.0, -4.0, 6.25, true), (60.0, -4.0, 7.25, false),
            (-16.1, -8.62, 7.42, false), (0.0, 6.0, 0.0, true), (0.0, 7.0, 0.0, false),
        ] {
            let mut sk = Sketch::new();
            let half = DVec2::from_angle(f64::to_radians(deg)) * 100.0;
            let l = sk.add_line(-half, half);
            let found = infer(&sk, v(right, -down), &ctx);
            assert_eq!(found.iter().any(|i| i.kind == InferenceKind::Midpoint && i.entity == Some(l)), takes, "{deg} deg, {right} right, {down} down");
        }
    }

    #[test]
    fn origin_snap_and_alignment() {
        let sk = Sketch::new();
        let ctx = InferenceContext { origin: true, snap_radius: 0.1, ..Default::default() };
        let r = infer(&sk, v(0.03, -0.04), &ctx);
        assert_eq!(r[0].kind, InferenceKind::Endpoint);
        assert_eq!(r[0].constraints, vec![AutoConstraint::CoincidentPoint(ORIGIN)]);
        assert_eq!(r[0].position, DVec2::ZERO);
        // directly above the origin: vertical alignment with it
        let r = infer(&sk, v(0.05, 2.0), &ctx);
        assert_eq!(r[0].kind, InferenceKind::AlignVertical);
        assert_eq!(r[0].constraints, vec![AutoConstraint::VerticalWith(ORIGIN)]);
        assert!((r[0].position - v(0.0, 2.0)).length() < 1e-12);
        // without the flag nothing is offered
        assert!(infer(&sk, v(0.03, -0.04), &InferenceContext { snap_radius: 0.1, ..Default::default() }).is_empty());
        // an existing point on the origin replaces the virtual one
        let mut sk2 = Sketch::new();
        let p = sk2.add_point(DVec2::ZERO);
        let r = infer(&sk2, v(0.03, -0.04), &ctx);
        assert_eq!(r[0].constraints, vec![AutoConstraint::CoincidentPoint(p)]);
        assert_eq!(r.iter().filter(|x| x.kind == InferenceKind::Endpoint).count(), 1);
    }

    /// Live2 ev1212-sketch-two-crossing-lines s9: a Line's end clicked plumb below its start 7.5 px above the origin's
    /// level lands on that level, Vertical and Horizontal with the origin. 1 px = 1 unit here.
    #[test]
    fn a_plumb_end_7p5_px_off_the_origins_level_takes_it() {
        let sk = Sketch::new();
        let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(v(73.0, 54.5)), snap_radius: 7.5, origin: true, screen: Some(crate::geom::ScreenMetric(glam::DMat2::from_diagonal(v(1.0, -1.0)))), ..Default::default() };
        let r = infer(&sk, v(73.0, 7.4998), &ctx);
        let first = r.first().expect("an inference");
        assert!((first.position - v(73.0, 0.0)).length() < 1e-9, "{r:?}");
        assert!(first.constraints.contains(&AutoConstraint::HorizontalWith(ORIGIN)), "{:?}", first.constraints);
    }

    /// Live2 hm1229-sk-plumbcorner6 and 7 (two takes each), ev1213-sketch-hover-first-line-start-then-end-*: how far beside
    /// a woken corner's vertical and level a click still takes it, in px from the corner to the point as live placed it.
    #[test]
    fn a_woken_points_vertical_reaches_a_pixel_farther_left_than_right_and_its_level_higher_than_lower() {
        let sk = Sketch::new();
        let (corner, at) = (EntityId(u32::MAX - 6), v(72.6, -54.5));
        let screen = Some(crate::geom::ScreenMetric(glam::DMat2::from_diagonal(v(1.0, -1.0))));
        let ctx = InferenceContext { tool: SketchTool::Point, snap_radius: 7.5, screen, woken_at: vec![(corner, at)], ..Default::default() };
        let takes = |off: DVec2, c: AutoConstraint| infer(&sk, at + off, &ctx).iter().any(|i| i.constraints.contains(&c));
        for (x, taken) in [(-9.0, false), (-8.63, false), (-7.63, true), (-7.37, true), (6.0, true), (6.37, true), (7.0, false), (7.37, false), (7.63, false)] {
            assert_eq!(takes(v(x, -46.0), AutoConstraint::VerticalWith(corner)), taken, "{x} px right of its vertical");
        }
        for (y, taken) in [(8.03, false), (8.0, false), (7.97, true), (6.0, true), (-6.03, true), (-7.0, true), (-7.97, false), (-8.03, false)] {
            assert_eq!(takes(v(-90.0, y), AutoConstraint::HorizontalWith(corner)), taken, "{y} px above its level");
        }
    }

    /// Live2 ev1215-probe-wake-stop-vs-walk a-d, ev1213-sketch-hover-line-middle-then-end-above-it s26 (Top): a Line's end
    /// a whole 7.5 px below a woken midpoint's half-pixel level stays free; 7.5 px above it, as above the Origin's
    /// (ev1212 s9), it levels. 1 px = 1 unit, the screen's y down.
    #[test]
    fn a_levels_band_takes_its_top_edge_not_its_bottom_edge() {
        let sk = Sketch::new();
        let mid = EntityId(u32::MAX - 6);
        let screen = Some(crate::geom::ScreenMetric(glam::DMat2::from_diagonal(v(1.0, -1.0))));
        let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(v(-60.0, 40.0)), snap_radius: 7.5, screen, woken_at: vec![(mid, v(80.0, 24.5))], ..Default::default() };
        let level = |y: f64| infer(&sk, v(20.0, y), &ctx).iter().any(|i| i.constraints.contains(&AutoConstraint::HorizontalWith(mid)));
        assert!(!level(24.5 - 7.5), "below");
        assert!(level(24.5 - 7.0), "7 px below");
        assert!(level(24.5 + 7.5), "above");
        assert!(!level(24.5 + 8.5), "8.5 px above");
        let ctx = InferenceContext { origin: true, woken_at: Vec::new(), ..ctx };
        let origin = |y: f64| infer(&sk, v(20.0, y), &ctx).iter().any(|i| i.constraints.contains(&AutoConstraint::HorizontalWith(ORIGIN)));
        assert!(origin(7.5) && !origin(-7.5));
    }

    /// Live's inference zones (live/feel/sketch-snaps.json, measured 7–8 px each way): the horizontal / vertical
    /// through the start 15 px wide; a point a 15 px square on screen, so 7 px straight out and 10 diagonally take it,
    /// 8 and 11 don't (a pixel less to the pointer's right).
    #[test]
    fn lines_are_15_px_bands_and_points_15_px_squares() {
        let mut sk = Sketch::new();
        // One unit a pixel: the snap radius is the 7.5 px inference reach.
        let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(v(0.0, 0.0)), snap_radius: 7.5, origin: false, screen: Some(crate::geom::ScreenMetric(glam::DMat2::IDENTITY)), ..Default::default() };
        let kind = |sk: &Sketch, p: DVec2| infer(sk, p, &ctx).first().map(|i| i.kind);
        for len in [150.0, 300.0] {
            assert_eq!(kind(&sk, v(len, 7.0)), Some(InferenceKind::Horizontal), "{len}: 7 px off level");
            assert_eq!(kind(&sk, v(len, 8.0)), None, "{len}: 8 px off level");
            // (live2 hm1224-axisreach: 8 px to the left, 6 to the right, drawn up and down alike.)
            for y in [len, -len] {
                assert_eq!(kind(&sk, v(-8.0, y)), Some(InferenceKind::Vertical), "{y}: 8 px left of plumb");
                assert_eq!(kind(&sk, v(-9.0, y)), None, "{y}: 9 px left of plumb");
                assert_eq!(kind(&sk, v(6.0, y)), Some(InferenceKind::Vertical), "{y}: 6 px right of plumb");
                assert_eq!(kind(&sk, v(7.0, y)), None, "{y}: 7 px right of plumb");
            }
        }
        // (A line's end, as measured; a lone Point reaches further: `a_lone_point_reaches_9_px_a_lines_end_7p5`.)
        let l = sk.add_line(v(100.0, 60.0), v(160.0, -80.0));
        let (p, _) = sk.entity(l).and_then(|e| e.endpoints()).unwrap();
        let on = |sk: &Sketch, d: DVec2| infer(sk, v(100.0, 60.0) + d, &ctx).first().is_some_and(|i| i.entity == Some(p));
        assert!(on(&sk, v(-7.0, 0.0)) && !on(&sk, v(-8.0, 0.0)), "straight out: 7 px, not 8");
        assert!(on(&sk, v(0.0, 7.0)) && on(&sk, v(0.0, -7.0)) && !on(&sk, v(0.0, 8.0)), "up and down: 7 px, not 8");
        // (Less to the right, 6 px: live2 bc5d877260, 2398c1a3, 5.8 px right yes, 6.95 no, 7.3 left yes.)
        assert!(on(&sk, v(5.75, 0.0)) && !on(&sk, v(6.3, 0.0)), "to the right: 5.75 px, not 6.3");
        let diag = |d: f64| v(-d, d) * std::f64::consts::FRAC_1_SQRT_2;
        assert!(on(&sk, diag(10.0)) && !on(&sk, diag(11.0)), "diagonally: 10 px, not 11");
    }

    /// Live2 zz-line-perp-reach-jump-L200 / -L100: square to the chain's last line, the new line's end 8 px off the
    /// perpendicular snaps at 200 and at 100 px long (3 and 5 px too), 10, 13 and 16 px off at 200 px don't; live2
    /// e6ca3bf75b ev1213-sketch-chain-fourth-point-at-second-y: 5.1 px off at 46 px (6.3 deg) snaps.
    #[test]
    fn a_chain_corner_is_square_within_9_px_of_the_end_at_any_length() {
        let mut sk = Sketch::new();
        let dir = DVec2::from_angle(30f64.to_radians());
        let start = sk.add_point(-dir * 150.0);
        let joint = sk.add_point(v(0.0, 0.0));
        sk.add_line_between(start, joint).unwrap();
        let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(v(0.0, 0.0)), anchor_point: Some(joint), snap_radius: 7.5, origin: false, screen: Some(crate::geom::ScreenMetric(glam::DMat2::IDENTITY)), ..Default::default() };
        let square = |len: f64, off: f64| infer(&sk, dir.perp() * len + dir * off, &ctx).iter().any(|i| i.kind == InferenceKind::Perpendicular);
        for (len, off, takes) in [(200.0, 8.0, true), (200.0, 10.0, false), (200.0, 13.0, false), (200.0, 16.0, false), (100.0, 3.0, true), (100.0, 5.0, true), (100.0, 8.0, true), (46.0, 5.1, true)] {
            assert_eq!(square(len, off), takes, "{len} px long, {off} px off");
        }
    }

    /// Live2's catalogue ("wakeSummary"): a woken sketch line gives PARALLEL and PERPENDICULAR through the start,
    /// wherever the start is; along the line the start is on, no parallel to itself.
    #[test]
    fn a_woken_line_gives_parallel_and_perpendicular_through_the_start() {
        let mut sk = Sketch::new();
        let l = sk.add_line(v(0.0, 0.0), v(1.0, 1.0));
        let elsewhere = InferenceContext { tool: SketchTool::Line, anchor: Some(v(5.0, 0.0)), snap_radius: 0.05, woken: vec![l], ..Default::default() };
        let r = infer(&sk, v(7.0, 2.01), &elsewhere);
        assert_eq!(r.iter().find(|x| x.kind == InferenceKind::Parallel).map(|x| x.constraints.clone()), Some(vec![AutoConstraint::ParallelTo(l)]), "{r:?}");
        let r = infer(&sk, v(3.0, 2.02), &elsewhere);
        assert_eq!(r.iter().find(|x| x.kind == InferenceKind::Perpendicular).map(|x| x.constraints.clone()), Some(vec![AutoConstraint::PerpendicularTo(l)]), "{r:?}");
        // Not woken: neither.
        let asleep = InferenceContext { woken: vec![], ..elsewhere.clone() };
        assert!(!infer(&sk, v(7.0, 2.01), &asleep).iter().any(|x| matches!(x.kind, InferenceKind::Parallel | InferenceKind::Perpendicular)));
        // Started on it (at (0.5, 0.5)): perpendicular, and no parallel along it.
        let on = InferenceContext { anchor: Some(v(0.5, 0.5)), ..elsewhere };
        let r = infer(&sk, v(-0.5, 1.51), &on);
        assert!(r.iter().any(|x| x.kind == InferenceKind::Perpendicular), "{r:?}");
        assert!(!infer(&sk, v(1.5, 1.51), &on).iter().any(|x| x.kind == InferenceKind::Parallel));
    }

    /// Live2 LINE-TANGENT-WHICH-SIDE (ev1211-coincident-point-on-circle s15): from a start beside a woken circle, the
    /// tangent with the circle on the line's right, the pointer nearer the other one too; mirrored, the other side.
    #[test]
    fn a_woken_circles_tangent_puts_the_circle_on_the_lines_right() {
        for flip in [1.0, -1.0] {
            let mut sk = Sketch::new();
            let c = sk.add_circle(v(24.87, 15.31 * flip), 6.19);
            let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(v(5.0, 5.11 * flip)), snap_radius: 0.05, angle_tolerance: 12f64.to_radians(), woken: vec![c], ..Default::default() };
            for y in [6.0, 8.0] {
                let r = infer(&sk, v(12.0, y * flip), &ctx);
                let t = r.iter().find(|x| x.kind == InferenceKind::Tangent).unwrap_or_else(|| panic!("{r:?}"));
                let d = t.position - v(5.0, 5.11 * flip);
                let deg = d.y.atan2(d.x).to_degrees();
                let want = if flip > 0.0 { 43.3 } else { -11.1 };
                assert!((deg - want).abs() < 0.5, "click y {y} flip {flip}: {deg:.1}°");
            }
        }
    }

    /// Live ev1213-sketch-hovered-circle-then-near-tangent-line s18: drawn past a woken circle, 1 px clear of it with the
    /// circle on the line's left, the line keeps that side.
    #[test]
    fn a_line_past_a_woken_circle_keeps_its_side() {
        let mut sk = Sketch::new();
        let c = sk.add_circle(v(20.1017, 15.0074), 4.9565);
        let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(v(30.8409, 11.703)), snap_radius: 2.12, angle_tolerance: 12f64.to_radians(), woken: vec![c], ..Default::default() };
        let r = infer(&sk, v(16.79, 26.02), &ctx);
        let t = r.iter().find(|x| x.kind == InferenceKind::Tangent).unwrap_or_else(|| panic!("{r:?}"));
        assert!((t.position - v(16.2508, 25.44)).length() < 0.6, "{:?}", t.position);
    }

    /// Live ev1214-session-sketch-heavy s47: a near-vertical line from below a woken arc's tangent, ending level with a
    /// woken midpoint, takes TANGENT + HORIZONTAL with it (end x 19.9917), not VERTICAL + HORIZONTAL (x 20.1017).
    #[test]
    fn a_line_along_a_woken_arcs_tangent_level_with_a_woken_point_takes_both() {
        let mut sk = Sketch::new();
        let c = v(30.0148, 10.1197);
        let arc = sk.add_arc_angles(c, 10.1197, -90f64.to_radians(), 90f64.to_radians());
        let bottom = sk.add_line(v(0.0, 0.0), v(30.0148, 0.0));
        let mid = EntityId(u32::MAX - 5);
        let a = v(20.1017, -4.8189);
        let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(a), snap_radius: 7.5 / 3.632, angle_tolerance: 12f64.to_radians(), woken: vec![arc, bottom], woken_at: vec![(mid, v(47.6382, 3.0979))], ..Default::default() };
        let r = infer(&sk, v(20.0, 5.0), &ctx);
        assert_eq!(r[0].constraints, vec![AutoConstraint::TangentTo(arc), AutoConstraint::HorizontalWith(mid)], "{r:?}");
        assert!((r[0].position - v(19.9917, 3.0979)).length() < 1e-3, "{r:?}");
    }

    /// Live2 ev1215-sketch-line-tangent-from-outside-circle-{upper,lower}: from (-29.7394, 0) to a circle at the origin,
    /// r 10.1894, the end near either touching point lands on it, COINCIDENT + TANGENT (live's ends (-3.4911, ±9.5727)).
    #[test]
    fn a_line_from_outside_a_woken_circle_ends_on_the_touching_point_the_pointer_is_near() {
        let mut sk = Sketch::new();
        let a = v(-29.7394, 0.0);
        let circle = sk.add_circle(DVec2::ZERO, 10.1894);
        let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(a), snap_radius: 7.5 / 3.632, angle_tolerance: 12f64.to_radians(), woken: vec![circle], ..Default::default() };
        for side in [1.0, -1.0] {
            let touch = v(-3.4911, 9.5727 * side);
            let r = infer(&sk, touch + v(0.4, 0.3 * side), &ctx);
            assert_eq!(r[0].constraints, vec![AutoConstraint::OnCurve(circle), AutoConstraint::TangentTo(circle)], "side {side}: {r:?}");
            assert!((r[0].position - touch).length() < 1e-3, "side {side}: {r:?}");
        }
    }

    /// Live sketch-used-select-equal-circle s27: a line leaving an arc's end along its tangent, ending in line with the
    /// origin, takes TANGENT + VERTICAL when the pointer is nearer the tangent than the horizontal, else HORIZONTAL +
    /// VERTICAL.
    #[test]
    fn a_line_along_an_arcs_tangent_in_line_with_a_point_takes_both() {
        let mut sk = Sketch::new();
        let (c, th) = (v(4.0, 3.0), 90.6f64.to_radians());
        let arc = sk.add_arc_angles(c, 1.0, 0.0, th);
        let (_, end) = sk.endpoints(arc).unwrap();
        let a = c + v(th.cos(), th.sin());
        let t = v(-th.sin(), th.cos());
        let ctx = InferenceContext { tool: SketchTool::Line, anchor: Some(a), anchor_point: Some(end), snap_radius: 0.05, origin: true, ..Default::default() };
        let on_tangent = a + t * ((0.002 - a.x) / t.x);
        let r = infer(&sk, on_tangent, &ctx);
        assert_eq!(r[0].constraints, vec![AutoConstraint::TangentTo(arc), AutoConstraint::VerticalWith(ORIGIN)], "{r:?}");
        assert!(r[0].position.x.abs() < 1e-12);
        let r = infer(&sk, v(0.002, a.y - 0.005), &ctx);
        assert_eq!(r[0].constraints, vec![AutoConstraint::HorizontalLine, AutoConstraint::VerticalWith(ORIGIN)], "{r:?}");
    }
}
