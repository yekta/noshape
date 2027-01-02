//! Assembly mate solver.
//!
//! Every instance is a rigid body with a world pose. A mate relates two mate
//! connector frames `Fa = Pa * La` and `Fb = Pb * Lb` (instance pose times the
//! connector's local frame). With `M = Fa⁻¹ · Fb` (frame B seen from frame A)
//! and `R0` the base alignment (Z axes opposed, X axes aligned — face-to-face
//! contact; `flip_primary` makes the Z axes agree), each mate type constrains
//! some components of `M`:
//!
//! | type        | locked                                     | free DOF          |
//! |-------------|--------------------------------------------|-------------------|
//! | Fastened    | rotation, translation                      | –                 |
//! | Revolute    | Z alignment, translation                   | rot Z             |
//! | Slider      | rotation, translation X/Y                  | trans Z           |
//! | Cylindrical | Z alignment, translation X/Y               | rot Z, trans Z    |
//! | Pin slot    | Z alignment, translation Y/Z               | rot Z, trans X    |
//! | Planar      | Z alignment, translation Z                 | trans X/Y, rot Z  |
//! | Ball        | translation                                | all rotations     |
//! | Parallel    | Z alignment                                | translations, rot Z |
//!
//! Offsets (along/around A's axes) are folded into the target. All mates are
//! solved together with Levenberg–Marquardt over 6 parameters per free body
//! (translation + rotation vector increment) using a finite-difference
//! Jacobian. Dragging adds weak residuals pulling a body point toward a
//! target. Relations (gear, rack & pinion, screw, linear) couple the free
//! values of two mates. DOF analysis uses the Jacobian rank.

use crate::assembly::MateType;
use glam::{DMat3, DQuat, DVec3};
use nalgebra::{DMatrix, DVector};
use std::collections::HashMap;

/// Rigid frame: rotation + translation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub rotation: DQuat,
    pub origin: DVec3,
}

impl Default for Frame {
    fn default() -> Self {
        Self { rotation: DQuat::IDENTITY, origin: DVec3::ZERO }
    }
}

impl Frame {
    pub fn new(origin: DVec3, rotation: DQuat) -> Self {
        Self { rotation, origin }
    }
    /// Frame from origin and Z/X axes (X is orthogonalized against Z).
    pub fn from_axes(origin: DVec3, z: DVec3, x: DVec3) -> Self {
        let z = z.normalize();
        let mut x = x - z * x.dot(z);
        if x.length_squared() < 1e-18 {
            x = z.any_orthonormal_vector();
        }
        let x = x.normalize();
        let y = z.cross(x);
        Self { origin, rotation: DQuat::from_mat3(&DMat3::from_cols(x, y, z)).normalize() }
    }
    pub fn mul(&self, o: &Frame) -> Frame {
        Frame { rotation: (self.rotation * o.rotation).normalize(), origin: self.origin + self.rotation * o.origin }
    }
    pub fn inverse(&self) -> Frame {
        let r = self.rotation.inverse();
        Frame { rotation: r, origin: -(r * self.origin) }
    }
    pub fn transform_point(&self, p: DVec3) -> DVec3 {
        self.origin + self.rotation * p
    }
    pub fn x(&self) -> DVec3 {
        self.rotation * DVec3::X
    }
    pub fn y(&self) -> DVec3 {
        self.rotation * DVec3::Y
    }
    pub fn z(&self) -> DVec3 {
        self.rotation * DVec3::Z
    }
}

#[derive(Clone, Debug)]
pub struct SolverBody {
    pub pose: Frame,
    pub fixed: bool,
}

#[derive(Clone, Debug)]
pub struct SolverMate {
    pub kind: MateType,
    pub a: usize,
    pub a_local: Frame,
    pub b: usize,
    pub b_local: Frame,
    pub flip_primary: bool,
    /// Secondary axis reorientation in 90° steps.
    pub reorient: u8,
    pub offset: DVec3,
    /// Rotation offset about Z (radians), for Fastened/Revolute... targets.
    pub rotation: f64,
    /// Limits on the free values: (value index, min, max).
    pub limits: Vec<(usize, Option<f64>, Option<f64>)>,
    /// Additional connectors (body, local frame): Width uses
    /// `[width 2]` or `[width 2, tab 2]` (`a` = tab 1, `b` = width 1).
    pub extra: Vec<(usize, Frame)>,
    /// Tangent: contact geometry on `a` and `b` (body-local coordinates).
    pub geom: Option<TangentPair>,
    /// Pattern / mirror follower: `b` (instance frame `b_local`) is placed
    /// relative to `a` (instance frame `a_local`) by a transform about an axis frame.
    pub follow: Option<Follow>,
    /// Free values held at targets (value index, target): animation drives
    /// one degree of freedom, Apply limit position moves one to a limit.
    pub hold: Vec<(usize, f64)>,
    /// [`super::Mate::xy_on_second`].
    pub xy_on_second: bool,
}

impl Default for SolverMate {
    fn default() -> Self {
        Self {
            kind: MateType::Fastened,
            a: 0,
            a_local: Frame::default(),
            b: 0,
            b_local: Frame::default(),
            flip_primary: false,
            reorient: 0,
            offset: DVec3::ZERO,
            rotation: 0.0,
            limits: vec![],
            extra: vec![],
            geom: None,
            follow: None,
            hold: vec![],
            xy_on_second: true,
        }
    }
}

impl SolverMate {
    /// The turn from the first connector's axes to those X and Y run along, the mate turned by `angle` ([`mate_values`]'s
    /// sense): in live the second's for Pin slot, Planar and Parallel, the slot too (hm1225-asm-planar-limits,
    /// -parallel-limits2, -pinslot-limits2: a turned part's drags stop at the limits measured there).
    pub fn xy_turn(&self, angle: f64) -> DQuat {
        let on_second = self.xy_on_second && matches!(self.kind, MateType::PinSlot | MateType::Planar | MateType::Parallel);
        if on_second { DQuat::from_rotation_z(angle) } else { DQuat::IDENTITY }
    }

    pub fn new(kind: MateType, a: usize, a_local: Frame, b: usize, b_local: Frame) -> Self {
        Self { kind, a, a_local, b, b_local, ..Default::default() }
    }
}

/// Analytic contact geometry for tangent mates (body-local coordinates).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TangentGeom {
    /// Plane through `point` with outward `normal`.
    Plane { point: DVec3, normal: DVec3 },
    /// Cylinder (radius 0: a line / straight edge).
    Cylinder { point: DVec3, axis: DVec3, radius: f64 },
    /// Sphere (radius 0: a point / vertex).
    Sphere { center: DVec3, radius: f64 },
    /// Cone with its apex, unit axis pointing into the cone and half angle.
    Cone { apex: DVec3, axis: DVec3, half_angle: f64 },
    /// Torus (minor radius 0: a circular edge).
    Torus { center: DVec3, axis: DVec3, major: f64, minor: f64 },
}

impl TangentGeom {
    pub fn transformed(&self, f: &Frame) -> TangentGeom {
        match *self {
            TangentGeom::Plane { point, normal } => TangentGeom::Plane { point: f.transform_point(point), normal: f.rotation * normal },
            TangentGeom::Cylinder { point, axis, radius } => TangentGeom::Cylinder { point: f.transform_point(point), axis: f.rotation * axis, radius },
            TangentGeom::Sphere { center, radius } => TangentGeom::Sphere { center: f.transform_point(center), radius },
            TangentGeom::Cone { apex, axis, half_angle } => TangentGeom::Cone { apex: f.transform_point(apex), axis: f.rotation * axis, half_angle },
            TangentGeom::Torus { center, axis, major, minor } => TangentGeom::Torus { center: f.transform_point(center), axis: f.rotation * axis, major, minor },
        }
    }

    /// Signed distance of a point to the surface (positive outside: on the
    /// normal side of a plane, outside spheres, cylinders, cones and tori).
    pub fn signed_distance(&self, q: DVec3) -> f64 {
        match *self {
            TangentGeom::Plane { point, normal } => (q - point).dot(normal),
            TangentGeom::Sphere { center, radius } => (q - center).length() - radius,
            TangentGeom::Cylinder { point, axis, radius } => {
                let d = q - point;
                (d - axis * d.dot(axis)).length() - radius
            }
            TangentGeom::Cone { apex, axis, half_angle } => {
                let d = q - apex;
                let h = d.dot(axis);
                let rho = (d - axis * h).length();
                rho * half_angle.cos() - h * half_angle.sin()
            }
            TangentGeom::Torus { center, axis, major, minor } => {
                let d = q - center;
                let h = d.dot(axis);
                let rho = (d - axis * h).length();
                ((rho - major).powi(2) + h * h).sqrt() - minor
            }
        }
    }

    /// Closest point of the (unbounded) surface to `q`.
    pub fn closest_point(&self, q: DVec3) -> DVec3 {
        let perp_dir = |d: DVec3, axis: DVec3| {
            let p = d - axis * d.dot(axis);
            if p.length_squared() > 1e-24 { p.normalize() } else { axis.any_orthonormal_vector() }
        };
        match *self {
            TangentGeom::Plane { point, normal } => q - normal * (q - point).dot(normal),
            TangentGeom::Sphere { center, radius } => {
                let d = q - center;
                center + if d.length_squared() > 1e-24 { d.normalize() * radius } else { DVec3::X * radius }
            }
            TangentGeom::Cylinder { point, axis, radius } => {
                let d = q - point;
                point + axis * d.dot(axis) + perp_dir(d, axis) * radius
            }
            TangentGeom::Cone { apex, axis, half_angle } => {
                let d = q - apex;
                let u = perp_dir(d, axis);
                let g = axis * half_angle.cos() + u * half_angle.sin();
                apex + g * d.dot(g).max(0.0)
            }
            TangentGeom::Torus { center, axis, major, minor } => {
                let d = q - center;
                let c = center + perp_dir(d, axis) * major;
                let e = q - c;
                c + if e.length_squared() > 1e-24 { e.normalize() * minor } else { axis * minor }
            }
        }
    }
}

/// Whether a tangent mate between two geometry kinds is supported.
pub fn tangent_supported(a: &TangentGeom, b: &TangentGeom) -> bool {
    use TangentGeom::*;
    matches!(
        (a, b),
        (Plane { .. } | Sphere { .. } | Cylinder { .. }, Plane { .. } | Sphere { .. } | Cylinder { .. }) | (Cone { .. } | Torus { .. }, Plane { .. } | Sphere { .. }) | (Plane { .. } | Sphere { .. }, Cone { .. } | Torus { .. })
    )
}

/// One face of a tangent-propagation chain (body-local coordinates).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TangentFace {
    pub geom: TangentGeom,
    /// Face bounds and centroid.
    pub lo: DVec3,
    pub hi: DVec3,
    pub centroid: DVec3,
    /// Concave curved face (hole, fillet groove): contact with it is internal.
    pub concave: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TangentPair {
    pub a: TangentGeom,
    pub b: TangentGeom,
    /// Internal contact (one curved surface inside the other) for
    /// cylinder/sphere pairs; decided from the initial positions.
    pub internal: bool,
    /// Tangent propagation: faces tangent-connected to the selected ones
    /// (including them). When either is non-empty the contact uses the face
    /// pair whose contact point lies on both faces.
    pub chain_a: Vec<TangentFace>,
    pub chain_b: Vec<TangentFace>,
    /// A whole outer cylinder's against a plane: the point of its rim that keeps its place as the pin is laid, in its
    /// body.
    pub seam: Option<DVec3>,
    /// The plane counts as looking the other way when a standing pin is laid on it.
    pub turned: bool,
}

impl TangentPair {
    pub fn new(a: TangentGeom, b: TangentGeom, internal: bool) -> Self {
        Self { a, b, internal, chain_a: vec![], chain_b: vec![], seam: None, turned: false }
    }
}

/// Transform of a pattern / mirror follower relative to its axis frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FollowXform {
    /// `E = A · X · A⁻¹ · S` (linear: translation along Z; circular: rotation about Z).
    Rigid(Frame),
    /// Mirror across the axis frame's XY plane combined with a reflection in
    /// the seed's local symmetry plane (point, normal in seed instance coordinates),
    /// which composes to a proper rigid motion.
    Mirror { local_point: DVec3, local_normal: DVec3 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Follow {
    pub axis_body: usize,
    pub axis_local: Frame,
    pub xform: FollowXform,
}

/// Reflection matrix across the plane through `p` with unit normal `n`.
pub fn reflection(p: DVec3, n: DVec3) -> glam::DMat4 {
    let n = n.normalize_or_zero();
    let m3 = glam::DMat3::IDENTITY - 2.0 * glam::DMat3::from_cols(n * n.x, n * n.y, n * n.z);
    let t = 2.0 * p.dot(n) * n;
    glam::DMat4::from_cols(m3.x_axis.extend(0.0), m3.y_axis.extend(0.0), m3.z_axis.extend(0.0), t.extend(1.0))
}

fn frame_mat(f: &Frame) -> glam::DMat4 {
    glam::DMat4::from_rotation_translation(f.rotation, f.origin)
}

impl Follow {
    /// Expected world frame of the follower instance given the seed instance frame.
    pub fn expected(&self, bodies: &[Frame], seed: &Frame) -> Frame {
        let a = bodies[self.axis_body].mul(&self.axis_local);
        match self.xform {
            FollowXform::Rigid(x) => a.mul(&x).mul(&a.inverse()).mul(seed),
            FollowXform::Mirror { local_point, local_normal } => {
                let am = frame_mat(&a);
                let mw = am * reflection(DVec3::ZERO, DVec3::Z) * am.inverse();
                let m = mw * frame_mat(seed) * reflection(local_point, local_normal);
                let (_, r, t) = m.to_scale_rotation_translation();
                // A reflection pair is a proper rotation; strip any numerical scale sign.
                Frame::new(t, r.normalize())
            }
        }
    }
}

impl Follow {
    /// [`Follow::expected`] the other way: where the seed (at `seed` now, `m`'s first body) stands for its copy at `copy`.
    fn seed_of(&self, bodies: &[Frame], m: &SolverMate, copy: &Frame) -> Frame {
        let seed = bodies[m.a].mul(&m.a_local);
        // (The direction on the seed itself turns with it.)
        if self.axis_body == m.a {
            return copy.mul(&self.expected(bodies, &seed).inverse()).mul(&seed);
        }
        match self.xform {
            FollowXform::Rigid(x) => Follow { xform: FollowXform::Rigid(x.inverse()), ..*self }.expected(bodies, copy),
            FollowXform::Mirror { .. } => self.expected(bodies, copy),
        }
    }
}

/// The patterns' and mirrors' copies of a solve: where a copy is placed by its seed, moving it is moving the seed.
struct Copies(std::collections::BTreeMap<usize, usize>);

impl Copies {
    fn new(bodies: &[SolverBody], mates: &[SolverMate]) -> Self {
        let mut by_copy = std::collections::BTreeMap::new();
        for (i, m) in mates.iter().enumerate().filter(|(_, m)| m.follow.is_some() && m.a != m.b && !bodies[m.b].fixed) {
            by_copy.entry(m.b).or_insert(i);
        }
        Self(by_copy)
    }

    /// The body that `b` moves with: itself, or a copy's seed.
    fn seed(&self, mates: &[SolverMate], b: usize) -> usize {
        let mut at = b;
        for _ in 0..=self.0.len() {
            let Some(&i) = self.0.get(&at) else { break };
            at = mates[i].a;
        }
        at
    }

    fn place_all(&self, bodies: &mut [SolverBody], poses: &mut [Frame], mates: &[SolverMate]) {
        if self.0.is_empty() {
            return;
        }
        for _ in 0..2 {
            for m in mates {
                let Some(f) = &m.follow else { continue };
                if bodies[m.b].fixed {
                    continue;
                }
                bodies[m.b].pose = f.expected(poses, &poses[m.a].mul(&m.a_local)).mul(&m.b_local.inverse());
                poses[m.b] = bodies[m.b].pose;
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RelationKind {
    /// value_b = -ratio * value_a (gears turn opposite unless reversed)
    Gear,
    /// translation_b = ratio * rotation_a (ratio = pitch radius)
    RackAndPinion,
    /// translation = ratio * rotation (lead per radian) on one cylindrical mate pair
    Screw,
    /// value_b = ratio * value_a
    Linear,
}

#[derive(Clone, Debug)]
pub struct SolverRelation {
    pub kind: RelationKind,
    pub mate_a: usize,
    pub mate_b: usize,
    pub ratio: f64,
    pub reverse: bool,
    /// Free values at the time the relation was established (reference).
    pub base_a: f64,
    pub base_b: f64,
    /// Which free value of each mate is coupled (see [`mate_values`]:
    /// 0 = rotation about Z, 1..3 = translation X/Y/Z).
    pub value_a: usize,
    pub value_b: usize,
    /// Set by each solve from where it starts (a pose holds an angle, not whole turns): the driver's rotation then,
    /// and its whole turns since the base, so the solve counts the driver's angle on from there.
    pub a_start: f64,
    pub turns: f64,
}

#[derive(Clone, Debug)]
pub struct DragTarget {
    pub body: usize,
    /// Point in body-local coordinates.
    pub local_point: DVec3,
    pub target: DVec3,
    /// The pointer's ray direction: the point is drawn to the ray, not to a
    /// depth on it (live asm drag probes d6: a Ball-held block tips toward
    /// the vertical ray of a Top-view drag). None: to the target point.
    pub along: Option<DVec3>,
}

impl DragTarget {
    /// Where the dragged point is from its target, the ray's own direction
    /// left out.
    fn miss(&self, at: DVec3) -> DVec3 {
        let w = at - self.target;
        match self.along.and_then(|a| a.try_normalize()) {
            Some(a) => w - a * w.dot(a),
            None => w,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct SolveResult {
    pub converged: bool,
    pub iterations: usize,
    pub max_residual: f64,
    /// Per-mate satisfied flag.
    pub mate_ok: Vec<bool>,
    /// Mates in a conflict that already failed before the solve (the mate
    /// its group can't take); empty when no group conflicts.
    pub mate_unheld: Vec<bool>,
    /// The free bodies of groups in conflict, left where they started.
    pub held_back: Vec<usize>,
    /// Remaining degrees of freedom of the whole assembly.
    pub dof: usize,
    /// Per-body remaining DOF (0 = fully constrained).
    pub body_dof: Vec<usize>,
}

/// Base alignment between connector frames.
fn base_rotation(flip_primary: bool, reorient: u8) -> DQuat {
    // The quarter turns' sense follows the Z alignment, as live's raw connector frames over the corpus's OK Fastened
    // mates show (Z opposed, our flip off = live's primaryAxisAlignment true: PLUS_Y +90°, 45 mates; Z aligned: PLUS_Y
    // −90°, 8) and live's Q on pin-block's edited Revolute (mate-keys-1118: the pin −90° about world Z, its Z −Z).
    let quarter = std::f64::consts::FRAC_PI_2 * reorient as f64;
    if flip_primary { DQuat::from_rotation_z(-quarter) } else { DQuat::from_rotation_z(quarter) * DQuat::from_rotation_x(std::f64::consts::PI) }
}

/// Relative transform `Fa⁻¹ Fb` expressed after removing the base alignment.
fn relative(bodies: &[Frame], m: &SolverMate) -> Frame {
    let fa = bodies[m.a].mul(&m.a_local);
    let fb = bodies[m.b].mul(&m.b_local);
    let rel = fa.inverse().mul(&fb);
    // Remove base alignment: rel = Rel' * R0  =>  Rel' = rel * R0⁻¹ (rotation only)
    let r0 = base_rotation(m.flip_primary, m.reorient);
    Frame { rotation: (rel.rotation * r0.inverse()).normalize(), origin: rel.origin }
}

/// Rotation vector (axis * angle) of a quaternion, shortest path.
fn log_rot(q: DQuat) -> DVec3 {
    let q = if q.w < 0.0 { -q } else { q };
    let v = DVec3::new(q.x, q.y, q.z);
    let s = v.length();
    if s < 1e-12 {
        return v * 2.0;
    }
    let angle = 2.0 * s.atan2(q.w);
    v / s * angle
}

/// [`SolverMate::hold`]'s index for a Ball's whole turn: its connectors' axes held in line.
pub const BALL_TURN: usize = 4;

/// Free values of a mate (rotation about Z, translations) as currently posed:
/// live's sense, the first connector relative to the second, so `relative`
/// (the second seen from the first) negated (oracle_asm S1: B's bottom 15 mm
/// above A's top reads −15 mm; S2's limits 0..10 mm then seat it on A, R2's
/// 0..45° turn a pin started at 90° back to 0°).
pub fn mate_values(bodies: &[Frame], m: &SolverMate) -> [f64; 4] {
    let r = relative(bodies, m);
    let angle = turn_of(&r);
    let d = m.xy_turn(angle) * r.origin;
    [angle, -d.x, -d.y, -d.z]
}

/// The mate's angle, `r` its [`relative`].
fn turn_of(r: &Frame) -> f64 {
    let x = r.rotation * DVec3::X;
    -x.y.atan2(x.x)
}

/// A Width mate's connectors grouped by part (api benchmark F19: the
/// block's two faces given first, the base's two after, placed the block
/// right but read as conflicting): the tab pair is the connectors on the
/// first one's part, the width pair the two on the other part, in whatever
/// order they were picked (live solves every order). Layout: `a` tab 1, `b`
/// width 1, `extra` [width 2, tab 2?].
pub fn pair_width_connectors(m: &mut SolverMate) {
    let mut all = vec![(m.a, m.a_local), (m.b, m.b_local)];
    all.extend(m.extra.iter().copied());
    let first = all[0].0;
    let (tabs, widths): (Vec<_>, Vec<_>) = all.into_iter().partition(|c| c.0 == first);
    if widths.len() != 2 || widths[0].0 != widths[1].0 || !(1..=2).contains(&tabs.len()) {
        return;
    }
    (m.a, m.a_local) = tabs[0];
    (m.b, m.b_local) = widths[0];
    m.extra = std::iter::once(widths[1]).chain(tabs.get(1).copied()).collect();
}

/// `m` as a Fastened mate holding the free values `v` ([`mate_values`]'s
/// sense): the turn `-v[0]` and the offset that puts the first connector at
/// `v[1..]` from the second (Apply limit position, named positions, locks).
pub fn fasten_at(m: &mut SolverMate, v: [f64; 4]) {
    m.offset = m.xy_turn(v[0]).inverse() * DVec3::new(v[1], v[2], v[3]);
    m.kind = MateType::Fastened;
    m.rotation = v[0];
    m.limits.clear();
}

/// The offset along Z that holds a slider at `value` ([`mate_values`]'s sense).
pub fn slider_offset_z(_m: &SolverMate, value: f64) -> f64 {
    value
}

fn tangent_residuals(ga: TangentGeom, gb: TangentGeom, flip: bool, internal: bool, out: &mut Vec<f64>) {
    use TangentGeom::*;
    let sgn = if flip { -1.0 } else { 1.0 };
    let curved = |r1: f64, r2: f64| if internal { (r1 - r2).abs() } else { r1 + r2 };
    match (ga, gb) {
        (Plane { point, normal }, Cone { apex, axis, half_angle }) | (Cone { apex, axis, half_angle }, Plane { point, normal }) => {
            // The cone lies on the plane along a generator: apex on the plane,
            // axis tilted by the half angle away from it.
            out.push((apex - point).dot(normal));
            out.push(axis.dot(normal) - sgn * half_angle.sin());
        }
        (Plane { point, normal }, Torus { center, axis, major, minor }) | (Torus { center, axis, major, minor }, Plane { point, normal }) => {
            let n_perp = (normal - axis * axis.dot(normal)).length();
            out.push((center - point).dot(normal) - sgn * (major * n_perp + minor));
        }
        (g @ (Cone { .. } | Torus { .. }), Sphere { center, radius }) | (Sphere { center, radius }, g @ (Cone { .. } | Torus { .. })) => {
            let d = g.signed_distance(center);
            out.push(if internal { d + radius } else { d - radius });
        }
        (Cone { .. } | Torus { .. }, _) | (_, Cone { .. } | Torus { .. }) => {
            // Unsupported pair (rejected when the mate is prepared).
            out.push(0.0);
        }
        (Plane { point: pa, normal: na }, Plane { point: pb, normal: nb }) => {
            // Faces touch: normals opposed (agree when flipped), coplanar.
            let e = nb + na * sgn;
            out.extend_from_slice(&[e.x, e.y, e.z, (pb - pa).dot(na)]);
        }
        (Plane { point, normal }, Cylinder { point: c, axis, radius }) | (Cylinder { point: c, axis, radius }, Plane { point, normal }) => {
            out.push(axis.dot(normal));
            out.push((c - point).dot(normal) - sgn * radius);
        }
        (Plane { point, normal }, Sphere { center, radius }) | (Sphere { center, radius }, Plane { point, normal }) => {
            out.push((center - point).dot(normal) - sgn * radius);
        }
        (Cylinder { point: c1, axis: a1, radius: r1 }, Cylinder { point: c2, axis: a2, radius: r2 }) => {
            let x = a1.cross(a2);
            let d = c2 - c1;
            let perp = d - a1 * d.dot(a1);
            out.extend_from_slice(&[x.x, x.y, x.z, perp.length() - curved(r1, r2)]);
        }
        (Cylinder { point: c1, axis, radius: r1 }, Sphere { center, radius: r2 }) | (Sphere { center, radius: r2 }, Cylinder { point: c1, axis, radius: r1 }) => {
            let d = center - c1;
            let perp = d - axis * d.dot(axis);
            out.push(perp.length() - curved(r1, r2));
        }
        (Sphere { center: c1, radius: r1 }, Sphere { center: c2, radius: r2 }) => out.push((c2 - c1).length() - curved(r1, r2)),
    }
}

/// Number of residual rows of a propagated tangent mate (fixed so the
/// Jacobian keeps its shape when the contact moves to another face pair).
const CHAIN_ROWS: usize = 4;

/// Distance of a point outside an axis-aligned box (0 inside).
fn box_excess(p: DVec3, lo: DVec3, hi: DVec3) -> f64 {
    (lo - p).max(p - hi).max(DVec3::ZERO).length()
}

/// Approximate contact point between two surfaces (alternating projections
/// starting from a point near the first face).
pub fn contact_point(a: &TangentGeom, b: &TangentGeom, start: DVec3) -> DVec3 {
    let mut x = a.closest_point(start);
    let mut y = b.closest_point(x);
    for _ in 0..3 {
        x = a.closest_point(y);
        y = b.closest_point(x);
    }
    (x + y) * 0.5
}

/// Residuals of a tangent mate with propagation: among all supported face
/// pairs of the two chains, the pair whose contact point lies on both faces
/// (else the one closest to doing so) with the smallest residual.
fn chain_residuals(pa: &Frame, pb: &Frame, g: &TangentPair, flip: bool, out: &mut Vec<f64>) {
    let single_a = [TangentFace { geom: g.a, lo: DVec3::splat(-1e30), hi: DVec3::splat(1e30), centroid: DVec3::ZERO, concave: false }];
    let single_b = [TangentFace { geom: g.b, lo: DVec3::splat(-1e30), hi: DVec3::splat(1e30), centroid: DVec3::ZERO, concave: false }];
    let ca: &[TangentFace] = if g.chain_a.is_empty() { &single_a } else { &g.chain_a };
    let cb: &[TangentFace] = if g.chain_b.is_empty() { &single_b } else { &g.chain_b };
    let (ia, ib) = (pa.inverse(), pb.inverse());
    let mut best: Option<(f64, f64, Vec<f64>)> = None;
    let mut rows = Vec::with_capacity(CHAIN_ROWS);
    for fa in ca {
        for fb in cb {
            if !tangent_supported(&fa.geom, &fb.geom) {
                continue;
            }
            let ga = fa.geom.transformed(pa);
            let gb = fb.geom.transformed(pb);
            let internal = if g.chain_a.is_empty() && g.chain_b.is_empty() { g.internal } else { fa.concave || fb.concave || (g.internal && fa.geom == g.a && fb.geom == g.b) };
            let start = if g.chain_a.is_empty() { pb.transform_point(fb.centroid) } else { pa.transform_point(fa.centroid) };
            let cp = contact_point(&ga, &gb, start);
            let size = ((fa.hi - fa.lo).length() + (fb.hi - fb.lo).length()).clamp(1e-6, 1e6);
            let tol = 1e-6 + 1e-3 * size;
            let out_a = (box_excess(ia.transform_point(cp), fa.lo, fa.hi) - tol).max(0.0);
            let out_b = (box_excess(ib.transform_point(cp), fb.lo, fb.hi) - tol).max(0.0);
            rows.clear();
            tangent_residuals(ga, gb, flip, internal, &mut rows);
            let norm: f64 = rows.iter().map(|v| v * v).sum::<f64>().sqrt();
            let outside = out_a + out_b;
            let better = match &best {
                None => true,
                Some((o, n, _)) => outside < *o - 1e-12 || ((outside - *o).abs() <= 1e-12 && norm < *n),
            };
            if better {
                best = Some((outside, norm, rows.clone()));
            }
        }
    }
    let mut r = best.map(|b| b.2).unwrap_or_default();
    r.resize(CHAIN_ROWS, 0.0);
    out.extend_from_slice(&r);
}

fn mate_residuals(bodies: &[Frame], m: &SolverMate, out: &mut Vec<f64>) {
    if let Some(f) = &m.follow {
        let seed = bodies[m.a].mul(&m.a_local);
        let e = f.expected(bodies, &seed);
        let cur = bodies[m.b].mul(&m.b_local);
        let r = log_rot(e.rotation.inverse() * cur.rotation);
        let t = cur.origin - e.origin;
        out.extend_from_slice(&[r.x, r.y, r.z, t.x, t.y, t.z]);
        return;
    }
    if m.kind == MateType::Tangent
        && let Some(g) = &m.geom
    {
        if !g.chain_a.is_empty() || !g.chain_b.is_empty() {
            chain_residuals(&bodies[m.a], &bodies[m.b], g, m.flip_primary, out);
            return;
        }
        let ga = g.a.transformed(&bodies[m.a]);
        let gb = g.b.transformed(&bodies[m.b]);
        tangent_residuals(ga, gb, m.flip_primary, g.internal, out);
        return;
    }
    if m.kind == MateType::Width && !m.extra.is_empty() {
        // Tab connector(s) centered between the two width connectors' XY planes.
        let t1 = bodies[m.a].mul(&m.a_local);
        let w1 = bodies[m.b].mul(&m.b_local);
        let (wb, wl) = m.extra[0];
        let w2 = bodies[wb].mul(&wl);
        let c = (w1.origin + w2.origin) * 0.5;
        let n = w1.z();
        let (mid, tabs) = match m.extra.get(1) {
            Some((tb, tl)) => {
                let t2 = bodies[*tb].mul(tl);
                ((t1.origin + t2.origin) * 0.5, vec![t1.z(), t2.z()])
            }
            None => (t1.origin, vec![t1.z()]),
        };
        out.push((mid - c).dot(n));
        for z in tabs {
            let x = z.cross(n);
            out.extend_from_slice(&[x.x, x.y, x.z]);
        }
        return;
    }
    let r = relative(bodies, m);
    let z = r.rotation * DVec3::Z;
    // Offset and rotation move the first connector along and about its own
    // Z, relative to the second: rel.origin = -offset in the first's frame,
    // rel = Rz(-rotation) (live assembly/740–748: the plate picked first ends
    // 10 mm above the other, both Z up; live oracle_asm F2: a block fastened
    // bottom on top with offset 5 / 90° sinks 5 mm into the other and turns
    // −90° about world z, its connector's Z pointing down).
    let t = r.origin + m.offset;
    let rot_target = DQuat::from_rotation_z(-m.rotation);
    match m.kind {
        MateType::Fastened => {
            let e = log_rot(rot_target.inverse() * r.rotation);
            out.extend_from_slice(&[e.x, e.y, e.z, t.x, t.y, t.z]);
        }
        MateType::Revolute => out.extend_from_slice(&[z.x, z.y, t.x, t.y, t.z]),
        MateType::Slider => {
            let e = log_rot(rot_target.inverse() * r.rotation);
            out.extend_from_slice(&[e.x, e.y, e.z, t.x, t.y]);
        }
        MateType::Cylindrical => out.extend_from_slice(&[z.x, z.y, t.x, t.y]),
        MateType::PinSlot => out.extend_from_slice(&[z.x, z.y, (m.xy_turn(turn_of(&r)) * t).y, t.z]),
        MateType::Planar => out.extend_from_slice(&[z.x, z.y, t.z]),
        MateType::Ball => out.extend_from_slice(&[t.x, t.y, t.z]),
        MateType::Parallel => out.extend_from_slice(&[z.x, z.y]),
        // Without contact geometry / width connectors (not resolvable):
        // point-on-plane fallback between the two connectors.
        MateType::Tangent => out.push(t.z),
        MateType::Width => out.push(t.z),
    }
    // Limits: penalize violation of free values.
    let vals = mate_values(bodies, m);
    for &(i, lo, hi) in &m.limits {
        // Index 4: cone angle between the connectors' Z axes (Ball mate limit).
        let v = if i == 4 { (relative(bodies, m).rotation * DVec3::Z).z.clamp(-1.0, 1.0).acos() } else { vals[i.min(3)] };
        let mut e = 0.0;
        if let Some(lo) = lo
            && v < lo
        {
            e = v - lo;
        }
        if let Some(hi) = hi
            && v > hi
        {
            e = v - hi;
        }
        out.push(e);
    }
}

fn wrap_angle(a: f64) -> f64 {
    let mut a = a % std::f64::consts::TAU;
    if a > std::f64::consts::PI {
        a -= std::f64::consts::TAU;
    }
    if a < -std::f64::consts::PI {
        a += std::f64::consts::TAU;
    }
    a
}

fn relation_residual(bodies: &[Frame], mates: &[SolverMate], r: &SolverRelation) -> f64 {
    let va = mate_values(bodies, &mates[r.mate_a]);
    let vb = mate_values(bodies, &mates[r.mate_b]);
    let sign = if r.reverse { -1.0 } else { 1.0 };
    let db = if r.value_b == 0 { wrap_angle(vb[0] - r.base_b) } else { vb[r.value_b.min(3)] - r.base_b };
    let da = if r.value_a == 0 { turned_from_base(r, va[0]) } else { va[r.value_a.min(3)] - r.base_a };
    // Live 2204: in identically oriented mate frames the follower goes the opposite way (B = −ratio·A), Reverse
    // direction flips it; the values are live's (`mate_values`).
    match r.kind {
        RelationKind::Gear => wrap_angle(db + sign * r.ratio * da),
        RelationKind::Linear | RelationKind::RackAndPinion | RelationKind::Screw => db + sign * r.ratio * da,
    }
}

/// How far a rotational driver at angle `a`, under half a turn from `a_start`, has turned from its base, whole turns too.
fn turned_from_base(r: &SolverRelation, a: f64) -> f64 {
    wrap_angle(r.a_start - r.base_a) + std::f64::consts::TAU * r.turns + wrap_angle(a - r.a_start)
}

/// Counts a rotational driver's turns on from `poses`, under half a turn from where they were counted last.
fn count_on(r: &mut SolverRelation, mates: &[SolverMate], poses: &[Frame]) {
    if r.value_a != 0 {
        return;
    }
    let a = mate_values(poses, &mates[r.mate_a])[0];
    r.turns = ((turned_from_base(r, a) - wrap_angle(a - r.base_a)) / std::f64::consts::TAU).round();
    r.a_start = a;
}

/// The relations as a solve from `poses` takes them: each rotational driver's whole turns read from where the driven
/// side is (a screw's or rack's travel holds them; a gear's driven angle, nearest), so the solve carries the driver on
/// past ±180° (a drag starts each solve from the last positions).
fn started(poses: &[Frame], mates: &[SolverMate], relations: &[SolverRelation]) -> Vec<SolverRelation> {
    let turn = std::f64::consts::TAU;
    relations
        .iter()
        .map(|r| {
            let mut r = r.clone();
            if r.value_a != 0 || r.mate_a >= mates.len() || r.mate_b >= mates.len() {
                return r;
            }
            let a = mate_values(poses, &mates[r.mate_a])[0];
            let vb = mate_values(poses, &mates[r.mate_b]);
            let sign = if r.reverse { -1.0 } else { 1.0 };
            let da = wrap_angle(a - r.base_a);
            let db = if r.value_b == 0 { wrap_angle(vb[0] - r.base_b) } else { vb[r.value_b.min(3)] - r.base_b };
            r.a_start = a;
            r.turns = match r.kind {
                RelationKind::Gear => (-8..=8).map(f64::from).min_by(|x, y| wrap_angle(db + sign * r.ratio * (da + turn * x)).abs().total_cmp(&wrap_angle(db + sign * r.ratio * (da + turn * y)).abs())).unwrap_or(0.0),
                RelationKind::RackAndPinion | RelationKind::Screw if r.ratio.abs() > 1e-12 => ((-db / (sign * r.ratio) - da) / turn).round(),
                _ => 0.0,
            };
            r
        })
        .collect()
}

pub struct Problem<'a> {
    pub bodies: &'a [SolverBody],
    pub mates: &'a [SolverMate],
    pub relations: &'a [SolverRelation],
    pub drags: &'a [DragTarget],
    /// Pattern copies placed from their seeds (not unknowns).
    driven: &'a Driven,
    /// The residual terms solved together (one group of connected bodies).
    terms: Vec<Term>,
    /// Characteristic length (rotation residuals in length units).
    scale: f64,
}

const DRAG_WEIGHT: f64 = 1e-2;
/// Pull of an undragged body toward its pose before the drag step (least
/// change): 10⁴× weaker than the drag, so a linkage the drag must move still
/// follows it to a fraction of a micrometre (near-straight chains move many
/// links far for a little end motion), but it
/// pins the free directions the drag doesn't ask for (qa4 DRAG-RUNAWAY: a
/// Planar stack's cubes flung millions of mm away).
const STAY_WEIGHT: f64 = 1e-6;

/// One block of residual rows: a mate (with its held values), a relation or
/// a drag, in the order `residuals` writes them.
#[derive(Clone, Copy)]
enum Term {
    Mate(usize),
    Relation(usize),
    Drag(usize),
    /// A body's change from its pose at the start of a drag step.
    Stay(usize),
}

fn all_terms(mates: &[SolverMate], relations: &[SolverRelation], drags: &[DragTarget]) -> impl Iterator<Item = Term> {
    (0..mates.len()).map(Term::Mate).chain((0..relations.len()).map(Term::Relation)).chain((0..drags.len()).map(Term::Drag))
}

fn terms<'p>(p: &'p Problem) -> impl Iterator<Item = Term> + 'p {
    p.terms.iter().copied()
}

/// The bodies whose poses a mate's rows read.
fn mate_bodies(m: &SolverMate) -> impl Iterator<Item = usize> + '_ {
    [m.a, m.b].into_iter().chain(m.extra.iter().map(|(b, _)| *b)).chain(m.follow.map(|f| f.axis_body))
}

fn term_bodies(p: &Problem, t: Term) -> Vec<usize> {
    match t {
        Term::Mate(i) => mate_bodies(&p.mates[i]).collect(),
        Term::Relation(i) => mate_bodies(&p.mates[p.relations[i].mate_a]).chain(mate_bodies(&p.mates[p.relations[i].mate_b])).collect(),
        Term::Drag(i) => vec![p.drags[i].body],
        Term::Stay(b) => vec![b],
    }
}

fn term_residuals(p: &Problem, poses: &[Frame], t: Term, out: &mut Vec<f64>) {
    match t {
        Term::Mate(i) => {
            let m = &p.mates[i];
            mate_residuals(poses, m, out);
            if !m.hold.is_empty() {
                let v = mate_values(poses, m);
                for (i, target) in &m.hold {
                    if *i == BALL_TURN {
                        let e = log_rot(relative(poses, m).rotation);
                        out.extend_from_slice(&[e.x, e.y, e.z]);
                        continue;
                    }
                    out.push(if *i == 0 { wrap_angle(v[0] - target) } else { v[(*i).min(3)] - target });
                }
            }
        }
        Term::Relation(i) => out.push(relation_residual(poses, p.mates, &p.relations[i])),
        Term::Drag(i) => {
            let d = &p.drags[i];
            let w = d.miss(poses[d.body].transform_point(d.local_point));
            out.extend_from_slice(&[w.x * DRAG_WEIGHT, w.y * DRAG_WEIGHT, w.z * DRAG_WEIGHT]);
        }
        Term::Stay(b) => {
            let (s, c) = (p.bodies[b].pose, poses[b]);
            let t = (c.origin - s.origin) * STAY_WEIGHT;
            let r = log_rot(s.rotation.inverse() * c.rotation) * (STAY_WEIGHT * p.scale);
            out.extend_from_slice(&[t.x, t.y, t.z, r.x, r.y, r.z]);
        }
    }
}

/// Pattern copies (live 1754): a follower mate's second body has no freedom
/// of its own: its pose follows from its seed's and the pattern axis'
/// (copies of a flexible subassembly: each child from the seed's child).
/// Copies aren't unknowns of the solve: their poses are set from their
/// drivers wherever poses change, and their mates constrain the drivers (a
/// mate on a copy moves the seed and the whole pattern; the a1000 pattern's
/// 600 unknowns are the seed's 60).
#[derive(Default)]
struct Driven {
    /// (copy body, follower mate), drivers before the bodies they drive.
    order: Vec<(usize, usize)>,
    is_driven: Vec<bool>,
    /// The follower mate placing each driven body.
    placer: Vec<Option<usize>>,
    /// Each driven body's free drivers, transitively (the bodies it moves with).
    roots: Vec<Vec<usize>>,
    /// Each free body's copies (the driven bodies it moves).
    dependents: Vec<Vec<usize>>,
}

impl Driven {
    fn new(bodies: &[SolverBody], mates: &[SolverMate]) -> Self {
        let n = bodies.len();
        let mut d = Driven { order: Vec::new(), is_driven: vec![false; n], placer: vec![None; n], roots: vec![Vec::new(); n], dependents: vec![Vec::new(); n] };
        let pending: Vec<usize> = (0..mates.len()).filter(|&i| mates[i].follow.is_some() && !bodies[mates[i].b].fixed && mates[i].a != mates[i].b).collect();
        // A body driven twice keeps its first follower (the rest stay mates).
        let mut by_body: HashMap<usize, usize> = HashMap::new();
        for &i in &pending {
            by_body.entry(mates[i].b).or_insert(i);
        }
        for &b in by_body.keys() {
            d.is_driven[b] = true;
        }
        // Order drivers first; a loop of followers leaves its members as mates.
        let mut placed = vec![false; n];
        let mut left: Vec<(usize, usize)> = by_body.into_iter().collect();
        left.sort_unstable();
        loop {
            let before = left.len();
            left.retain(|&(b, i)| {
                let m = &mates[i];
                let inputs = [m.a, m.follow.map(|f| f.axis_body).unwrap_or(m.a)];
                if inputs.iter().any(|&x| d.is_driven[x] && !placed[x]) {
                    return true;
                }
                let mut roots = Vec::new();
                for x in inputs {
                    if d.is_driven[x] {
                        roots.extend(d.roots[x].iter().copied());
                    } else if !bodies[x].fixed {
                        roots.push(x);
                    }
                }
                roots.sort_unstable();
                roots.dedup();
                d.roots[b] = roots;
                d.order.push((b, i));
                placed[b] = true;
                false
            });
            if left.is_empty() || left.len() == before {
                break;
            }
        }
        for (b, _) in left {
            d.is_driven[b] = false;
        }
        for &(b, i) in &d.order {
            d.placer[b] = Some(i);
            for &r in &d.roots[b] {
                d.dependents[r].push(b);
            }
        }
        d
    }

    /// Whether mate `i` is the follower placing its copy.
    fn places(&self, mates: &[SolverMate], i: usize) -> bool {
        self.placer.get(mates[i].b).copied().flatten() == Some(i)
    }

    /// The free bodies `b` stands for: itself, or a copy's drivers.
    fn free_roots(&self, bodies: &[SolverBody], b: usize) -> Vec<usize> {
        let mut out = Vec::new();
        self.push_free_roots(bodies, b, &mut out);
        out
    }

    /// [`Driven::free_roots`] appended to `out`.
    fn push_free_roots(&self, bodies: &[SolverBody], b: usize, out: &mut Vec<usize>) {
        if self.is_driven.get(b).copied().unwrap_or(false) {
            out.extend_from_slice(&self.roots[b]);
        } else if !bodies[b].fixed {
            out.push(b);
        }
    }

    /// Place every copy from its drivers (`only`: the copies of that body).
    fn place(&self, mates: &[SolverMate], poses: &mut [Frame], only: Option<usize>) {
        for &(b, i) in &self.order {
            if only.is_some_and(|o| !self.roots[b].contains(&o)) {
                continue;
            }
            let m = &mates[i];
            let Some(f) = &m.follow else { continue };
            let seed = poses[m.a].mul(&m.a_local);
            let e = f.expected(poses, &seed);
            poses[b] = e.mul(&m.b_local.inverse());
        }
    }
}

fn residuals(p: &Problem, poses: &[Frame], out: &mut Vec<f64>) {
    out.clear();
    for t in terms(p) {
        term_residuals(p, poses, t, out);
    }
}

/// Finite-difference Jacobian of `residuals` (value `r` at `poses`) over the
/// free bodies' 6 pose parameters each. A body's columns re-evaluate only
/// the terms that read it (a 20-link chain: 2 of 19 mates per body).
fn jacobian(p: &Problem, poses: &[Frame], free: &[usize], r: &[f64], scale: f64, eps: f64) -> DMatrix<f64> {
    jacobian_rows(p, poses, free, &[], r, scale, eps).0
}

/// [`jacobian`] and, for each free body, the row spans (start, length) its columns can fill. `about`: the point each free
/// body's turns are taken about, in its own frame (empty: its origin).
fn jacobian_rows(p: &Problem, poses: &[Frame], free: &[usize], about: &[DVec3], r: &[f64], scale: f64, eps: f64) -> (DMatrix<f64>, Vec<Vec<(usize, usize)>>) {
    let mut spans = Vec::new();
    let mut by_body: Vec<Vec<usize>> = vec![Vec::new(); poses.len()];
    let mut row = 0;
    let mut buf = Vec::new();
    for (ti, t) in terms(p).enumerate() {
        buf.clear();
        term_residuals(p, poses, t, &mut buf);
        spans.push((t, row, buf.len()));
        row += buf.len();
        for b in term_bodies(p, t) {
            // A copy's terms move with its drivers.
            let readers: Vec<usize> = if p.driven.is_driven.get(b).copied().unwrap_or(false) { p.driven.roots[b].clone() } else { vec![b] };
            for x in readers {
                if let Some(v) = by_body.get_mut(x)
                    && v.last() != Some(&ti)
                {
                    v.push(ti);
                }
            }
        }
    }
    debug_assert_eq!(row, r.len());
    let mut jac = DMatrix::<f64>::zeros(r.len(), free.len() * 6);
    let mut work = poses.to_vec();
    for (k, &bi) in free.iter().enumerate() {
        for j in 0..6 {
            let mut d = [0.0; 6];
            d[j] = if j < 3 { eps * scale } else { eps };
            work[bi] = apply_delta_about(&poses[bi], &d, about.get(k).copied().unwrap_or(DVec3::ZERO));
            let copies = &p.driven.dependents[bi];
            if !copies.is_empty() {
                p.driven.place(p.mates, &mut work, Some(bi));
            }
            for &ti in &by_body[bi] {
                let (t, start, len) = spans[ti];
                buf.clear();
                term_residuals(p, &work, t, &mut buf);
                // A term whose row count changed with the step (none should):
                // leave its column entries at zero rather than misalign rows.
                if buf.len() != len {
                    continue;
                }
                for (i, v) in buf.iter().enumerate() {
                    jac[(start + i, k * 6 + j)] = (v - r[start + i]) / eps;
                }
            }
            work[bi] = poses[bi];
            for &c in copies {
                work[c] = poses[c];
            }
        }
    }
    let rows = free.iter().map(|&bi| by_body[bi].iter().map(|&ti| (spans[ti].1, spans[ti].2)).collect()).collect();
    (jac, rows)
}

/// JᵀJ and Jᵀr over each row's bodies (`rows`: [`jacobian_rows`]' spans, a body's 6 columns each): a row reads one or
/// two bodies (a mate, a stay), so a 93-part group's 546 columns cost a few 6×6 products a row, not a dense product.
fn normal_equations(jac: &DMatrix<f64>, rows: &[Vec<(usize, usize)>], r: &[f64]) -> (DMatrix<f64>, DVector<f64>) {
    let (m, n) = (jac.nrows(), rows.len() * 6);
    // Each row's bodies, ascending (rows compressed).
    let mut start = vec![0usize; m + 1];
    for spans in rows {
        for &(s, len) in spans {
            for i in s..s + len {
                start[i + 1] += 1;
            }
        }
    }
    for i in 0..m {
        start[i + 1] += start[i];
    }
    let mut at = start.clone();
    let mut of_row = vec![0usize; start[m]];
    for (k, spans) in rows.iter().enumerate() {
        for &(s, len) in spans {
            for i in s..s + len {
                of_row[at[i]] = k;
                at[i] += 1;
            }
        }
    }
    let (mut jtj, mut g) = (DMatrix::<f64>::zeros(n, n), DVector::<f64>::zeros(n));
    let part = |i: usize, k: usize| -> [f64; 6] { std::array::from_fn(|c| jac[(i, k * 6 + c)]) };
    for (i, ri) in r.iter().enumerate() {
        let bodies = &of_row[start[i]..start[i + 1]];
        for (x, &k) in bodies.iter().enumerate() {
            let jk = part(i, k);
            for c in 0..6 {
                g[k * 6 + c] += jk[c] * ri;
            }
            for &l in &bodies[..=x] {
                let jl = if l == k { jk } else { part(i, l) };
                for (a, va) in jk.iter().enumerate() {
                    for (b, vb) in jl.iter().enumerate() {
                        jtj[(l * 6 + b, k * 6 + a)] += va * vb;
                    }
                }
            }
        }
    }
    jtj.fill_lower_triangle_with_upper_triangle();
    (jtj, g)
}

/// Jᵀv over each body's row spans ([`jacobian_rows`]).
fn jt_mul(jac: &DMatrix<f64>, rows: &[Vec<(usize, usize)>], v: &[f64]) -> DVector<f64> {
    let mut out = DVector::<f64>::zeros(rows.len() * 6);
    for (k, spans) in rows.iter().enumerate() {
        for c in 0..6 {
            let col = jac.column(k * 6 + c);
            out[k * 6 + c] = spans.iter().map(|&(s, len)| (s..s + len).map(|i| col[i] * v[i]).sum::<f64>()).sum();
        }
    }
    out
}

/// Solves `m x = b` for a symmetric positive definite `m` made of 6×6 body blocks, most of them zero (two bodies share
/// a block only through a mate): a block Cholesky in minimum degree order, over the blocks that are or become nonzero
/// (a 93-part group: a few blocks a column instead of a dense 558² factorization). None if `m` isn't positive definite.
fn solve_spd_blocks(m: DMatrix<f64>, b: &DVector<f64>) -> Option<DVector<f64>> {
    BlockCholesky::new(m)?.solve(b)
}

/// [`solve_spd_blocks`]'s factor, kept for more right-hand sides.
struct BlockCholesky {
    /// L's blocks below the diagonal, in place of `m`'s (named by their own indices).
    m: DMatrix<f64>,
    order: Vec<usize>,
    /// Each eliminated block's later neighbours (its column of L).
    below: Vec<Vec<usize>>,
    diag: Vec<nalgebra::Matrix6<f64>>,
}

impl BlockCholesky {
    fn new(mut m: DMatrix<f64>) -> Option<Self> {
        let nb = m.nrows() / 6;
        // The block graph, then the elimination order: the fewest neighbours first, each eliminated block's neighbours
        // joined (the fill).
        let mut adj = vec![false; nb * nb];
        for j in 0..nb {
            for i in j + 1..nb {
                if m.fixed_view::<6, 6>(i * 6, j * 6).iter().any(|v| *v != 0.0) {
                    adj[i * nb + j] = true;
                    adj[j * nb + i] = true;
                }
            }
        }
        let mut degree: Vec<usize> = (0..nb).map(|i| (0..nb).filter(|&j| adj[i * nb + j]).count()).collect();
        let mut done = vec![false; nb];
        let mut order = Vec::with_capacity(nb);
        let mut below: Vec<Vec<usize>> = Vec::with_capacity(nb);
        for _ in 0..nb {
            let k = (0..nb).filter(|&i| !done[i]).min_by_key(|&i| degree[i])?;
            let nbrs: Vec<usize> = (0..nb).filter(|&j| !done[j] && adj[k * nb + j]).collect();
            for (x, &i) in nbrs.iter().enumerate() {
                degree[i] -= 1;
                for &j in &nbrs[x + 1..] {
                    if !adj[i * nb + j] {
                        adj[i * nb + j] = true;
                        adj[j * nb + i] = true;
                        degree[i] += 1;
                        degree[j] += 1;
                    }
                }
            }
            done[k] = true;
            order.push(k);
            below.push(nbrs);
        }
        // Right-looking block Cholesky in that order, in place.
        let mut diag = Vec::with_capacity(nb);
        for (&k, nbrs) in order.iter().zip(&below) {
            let l = nalgebra::Cholesky::new(block6(&m, k, k))?.l();
            let mut cols = Vec::with_capacity(nbrs.len());
            for &i in nbrs {
                // L_ik = A_ik L_kk⁻ᵀ.
                let lik = l.solve_lower_triangular(&block6(&m, i, k).transpose())?.transpose();
                m.fixed_view_mut::<6, 6>(i * 6, k * 6).copy_from(&lik);
                cols.push(lik);
            }
            for (x, &i) in nbrs.iter().enumerate() {
                for (y, &j) in nbrs.iter().enumerate().take(x + 1) {
                    let upd = cols[x] * cols[y].transpose();
                    let mut v = m.fixed_view_mut::<6, 6>(i * 6, j * 6);
                    v -= upd;
                    if i != j {
                        let mut w = m.fixed_view_mut::<6, 6>(j * 6, i * 6);
                        w -= upd.transpose();
                    }
                }
            }
            diag.push(l);
        }
        Some(BlockCholesky { m, order, below, diag })
    }

    /// L y = b, then Lᵀ x = y.
    fn solve(&self, b: &DVector<f64>) -> Option<DVector<f64>> {
        type V6 = nalgebra::Vector6<f64>;
        let mut x = b.clone();
        let seg = |x: &DVector<f64>, i: usize| -> V6 { x.fixed_rows::<6>(i * 6).into_owned() };
        for (p, &k) in self.order.iter().enumerate() {
            let yk = self.diag[p].solve_lower_triangular(&seg(&x, k))?;
            x.fixed_rows_mut::<6>(k * 6).copy_from(&yk);
            for &i in &self.below[p] {
                let d = block6(&self.m, i, k) * yk;
                let mut xi = x.fixed_rows_mut::<6>(i * 6);
                xi -= d;
            }
        }
        for (p, &k) in self.order.iter().enumerate().rev() {
            let mut xk = seg(&x, k);
            for &i in &self.below[p] {
                xk -= block6(&self.m, i, k).transpose() * seg(&x, i);
            }
            let xk = self.diag[p].transpose().solve_upper_triangular(&xk)?;
            x.fixed_rows_mut::<6>(k * 6).copy_from(&xk);
        }
        Some(x)
    }
}

fn block6(m: &DMatrix<f64>, i: usize, j: usize) -> nalgebra::Matrix6<f64> {
    m.fixed_view::<6, 6>(i * 6, j * 6).into_owned()
}

fn apply_delta(pose: &Frame, d: &[f64]) -> Frame {
    apply_delta_about(pose, d, DVec3::ZERO)
}

/// The pose moved by `d`'s first three and turned by its last three about its own point `about`.
fn apply_delta_about(pose: &Frame, d: &[f64], about: DVec3) -> Frame {
    let dt = DVec3::new(d[0], d[1], d[2]);
    let dr = DVec3::new(d[3], d[4], d[5]);
    let angle = dr.length();
    let q = if angle > 1e-15 { DQuat::from_axis_angle(dr / angle, angle) } else { DQuat::IDENTITY };
    let arm = pose.rotation * about;
    Frame { rotation: (q * pose.rotation).normalize(), origin: pose.origin + dt + (arm - q * arm) }
}

/// Solve in place. Returns convergence info.
pub fn solve(bodies: &mut [SolverBody], mates: &[SolverMate], relations: &[SolverRelation], drags: &[DragTarget]) -> SolveResult {
    solve_with(bodies, mates, relations, drags, true)
}

/// What each mate's residual and free values were at the poses of the
/// bodies it reads, kept between solves of one prepared assembly: a drag step
/// recomputes only the mates whose bodies moved (a1000: the other 2370 of
/// 2380 mates were a third of every step). Entries are reused only for the
/// very same poses, so the results are the same.
#[derive(Default)]
pub struct MateMemo {
    residuals: Vec<MemoSlot<(f64, bool)>>,
    values: Vec<MemoSlot<[f64; 4]>>,
}

/// A memo entry: the poses of the mate's bodies, and what was found there.
type MemoSlot<T> = Option<(Vec<Frame>, T)>;

/// The largest residual of `m` (NaNs left out, as `f64::max` does) and
/// whether one is NaN.
fn residual_max(poses: &[Frame], m: &SolverMate, buf: &mut Vec<f64>) -> (f64, bool) {
    buf.clear();
    mate_residuals(poses, m, buf);
    (buf.iter().fold(0.0f64, |a, x| a.max(x.abs())), buf.iter().any(|x| x.is_nan()))
}

fn memo_hit<T: Copy>(slot: Option<&MemoSlot<T>>, m: &SolverMate, poses: &[Frame]) -> Option<T> {
    let (key, v) = slot?.as_ref()?;
    let mut n = 0;
    for b in mate_bodies(m) {
        if key.get(n) != Some(&poses[b]) {
            return None;
        }
        n += 1;
    }
    (n == key.len()).then_some(*v)
}

impl MateMemo {
    /// The largest residual of mate `i` (`m`) at `poses` and whether one is NaN.
    fn max_residual(&mut self, i: usize, m: &SolverMate, poses: &[Frame], buf: &mut Vec<f64>) -> (f64, bool) {
        if let Some(v) = memo_hit(self.residuals.get(i), m, poses) {
            return v;
        }
        let v = residual_max(poses, m, buf);
        if self.residuals.len() <= i {
            self.residuals.resize_with(i + 1, || None);
        }
        self.residuals[i] = Some((mate_bodies(m).map(|b| poses[b]).collect(), v));
        v
    }

    /// [`mate_values`] of mate `i` (`m`) at `poses`.
    pub fn values(&mut self, i: usize, m: &SolverMate, poses: &[Frame]) -> [f64; 4] {
        if let Some(v) = memo_hit(self.values.get(i), m, poses) {
            return v;
        }
        let v = mate_values(poses, m);
        if self.values.len() <= i {
            self.values.resize_with(i + 1, || None);
        }
        self.values[i] = Some((mate_bodies(m).map(|b| poses[b]).collect(), v));
        v
    }
}

/// [`solve`], with the degrees-of-freedom analysis optional (`dof` false:
/// `dof` and `body_dof` are left at zero, e.g. for each step of a drag).
pub fn solve_with(bodies: &mut [SolverBody], mates: &[SolverMate], relations: &[SolverRelation], drags: &[DragTarget], dof: bool) -> SolveResult {
    solve_with_memo(bodies, mates, relations, drags, dof, None)
}

/// [`solve_with`] reusing (and keeping) mates' residuals in `memo`; `mates`
/// must be the list the memo was kept for.
pub fn solve_with_memo(bodies: &mut [SolverBody], mates: &[SolverMate], relations: &[SolverRelation], drags: &[DragTarget], dof: bool, memo: Option<&std::cell::RefCell<MateMemo>>) -> SolveResult {
    let relations = &started(&bodies.iter().map(|b| b.pose).collect::<Vec<_>>(), mates, relations);
    // A group in conflict moves nothing, not even the orientation pass's
    // half-turns below (live 1764 (3)).
    let given: Vec<Frame> = bodies.iter().map(|b| b.pose).collect();
    let mut r = solve_oriented(bodies, mates, relations, drags, dof, memo);
    if r.held_back.is_empty() {
        return r;
    }
    for &b in &r.held_back {
        bodies[b].pose = given[b];
    }
    // An axial mate whose axis is opposed to the part's other axial mates
    // still takes the part where its flipped self would (live probes 1786
    // cb1 / cb2, fuzz f50: a Revolute opposed to the Cylindrical holding a
    // plate slides it onto its connector; both stay red). A Fastened
    // conflict moves nothing (cb3).
    let axial = |m: &SolverMate| matches!(m.kind, MateType::Revolute | MateType::Cylindrical | MateType::PinSlot | MateType::Slider);
    let opposed: Vec<usize> = mates.iter().enumerate().filter(|(_, m)| mate_bodies(m).any(|b| r.held_back.contains(&b)) && axial(m) && axis_disagrees(&given, m)).map(|(i, _)| i).collect();
    let others_axial = mates.iter().filter(|m| mate_bodies(m).any(|b| r.held_back.contains(&b))).all(axial);
    if !opposed.is_empty() && others_axial {
        let mut flipped: Vec<SolverMate> = mates.to_vec();
        for &i in &opposed {
            flipped[i].flip_primary = !flipped[i].flip_primary;
        }
        let mut trial: Vec<SolverBody> = bodies.to_vec();
        let r2 = solve_oriented(&mut trial, &flipped, relations, drags, false, None);
        if r2.held_back.is_empty() && r2.mate_ok.iter().all(|ok| *ok) {
            for &b in &r.held_back {
                bodies[b].pose = trial[b].pose;
            }
        }
    }
    let given: Vec<Frame> = bodies.iter().map(|b| b.pose).collect();
    // Their mates as they stand there: the one the group can't take fails
    // (a disagreeing Parallel the orientation pass had turned the part for).
    let bound = 1e-5 * characteristic_length(&given, mates).max(1e-3).max(1.0);
    let mut buf = Vec::new();
    let pair = |m: &SolverMate| {
        let mut b: Vec<usize> = mate_bodies(m).collect();
        b.sort_unstable();
        b.dedup();
        b
    };
    let mut fought: Vec<Vec<usize>> = Vec::new();
    for (i, m) in mates.iter().enumerate() {
        if !mate_bodies(m).any(|b| r.held_back.contains(&b)) {
            continue;
        }
        let (res, nan) = residual_max(&given, m, &mut buf);
        let unheld = nan || res >= bound || axis_disagrees(&given, m);
        r.mate_unheld[i] = unheld;
        r.mate_ok[i] &= !unheld;
        if unheld {
            fought.push(pair(m));
        }
    }
    // A mate between the same two parts as one that can't hold reads red with it (live errors-1123: a Tangent on
    // tops already flush the same way up turns the Revolute on them red too; fuzz f16 / f80: the part's mates to
    // other parts stay OK).
    for (i, m) in mates.iter().enumerate() {
        if mate_bodies(m).any(|b| r.held_back.contains(&b)) && fought.contains(&pair(m)) {
            r.mate_ok[i] = false;
        }
    }
    r
}

/// [`solve_with_memo`] from the orientation pass on.
fn solve_oriented(bodies: &mut [SolverBody], mates: &[SolverMate], relations: &[SolverRelation], drags: &[DragTarget], dof: bool, memo: Option<&std::cell::RefCell<MateMemo>>) -> SolveResult {
    // Followers (pattern / mirror copies) start at their expected pose (one
    // list of poses kept in step: a copy per follower was most of an a1000
    // drag step once a flexible copy's children follow too).
    if mates.iter().any(|m| m.follow.is_some()) {
        let mut poses: Vec<Frame> = bodies.iter().map(|b| b.pose).collect();
        Copies::new(bodies, mates).place_all(bodies, &mut poses, mates);
    }
    if drags.is_empty() {
        lay_tangent_pins(bodies, mates);
    }
    let stays = orient_axial_mates(bodies, mates);
    seat_cone_limits(bodies, mates);
    // Live (behaviours "skasm (2026-10-27): oracle_asm R3 rule"): after an
    // exact flip with nothing fixed only the turned part moves; the other
    // keeps its transform exactly. Solve with it held first.
    if !stays.is_empty() && drags.is_empty() {
        let mut trial: Vec<SolverBody> = bodies.iter().enumerate().map(|(i, b)| SolverBody { pose: b.pose, fixed: b.fixed || stays.contains(&i) }).collect();
        let r = solve_inner(&mut trial, mates, relations, &[], false, true, memo);
        if r.converged && r.mate_ok.iter().all(|ok| *ok) {
            for (b, t) in bodies.iter_mut().zip(&trial) {
                b.pose = t.pose;
            }
        }
    }
    if !drags.is_empty()
        && let Some(r) = drag_free_group(bodies, mates, relations, drags, dof, memo)
    {
        return r;
    }
    if !drags.is_empty()
        && let Some(r) = solve_dragged_only(bodies, mates, relations, drags, dof, memo)
    {
        return r;
    }
    if !drags.is_empty() {
        // Phase 1: follow the drag (soft); phase 2: project back onto the
        // constraint manifold exactly, starting from the dragged pose.
        // Phase 1 needs no DOF analysis (phase 2 does it at the final poses).
        solve_inner(bodies, mates, relations, drags, false, false, None);
        let relations = &started(&bodies.iter().map(|b| b.pose).collect::<Vec<_>>(), mates, relations);
        return solve_inner(bodies, mates, relations, &[], dof, true, memo);
    }
    solve_inner(bodies, mates, relations, drags, dof, true, memo)
}

/// Bodies set to a requested pose (`placed`: Transform's typed values, the triad's move and rotation): held there and
/// the others solved round them (mated followers come along, ASM-TRANSFORM-FOLLOWERS); when that can't hold, the placed
/// bodies alone projected onto their mates, every other body held (a pin under a fixed plate moved along the mated Z
/// stays); else the whole assembly from the requested poses. Either way the least change from the request
/// ([`least_change`]): live keeps a typed in-plane value of a Planar-mated part exactly.
pub fn solve_placed(bodies: &mut [SolverBody], mates: &[SolverMate], relations: &[SolverRelation], placed: &[usize], dof: bool) -> SolveResult {
    let mut follow: Vec<SolverBody> = bodies.iter().enumerate().map(|(i, b)| SolverBody { pose: b.pose, fixed: b.fixed || placed.contains(&i) }).collect();
    let r = solve_with(&mut follow, mates, relations, &[], false);
    let (r, trial) = if r.converged && r.mate_ok.iter().all(|ok| *ok) {
        (r, follow)
    } else {
        let mut trial: Vec<SolverBody> = bodies.iter().enumerate().map(|(i, b)| SolverBody { pose: b.pose, fixed: b.fixed || !placed.contains(&i) }).collect();
        let r = solve_with(&mut trial, mates, relations, &[], false);
        let held = if relations.is_empty() { mates.iter().enumerate().filter(|(_, m)| mate_bodies(m).any(|b| placed.contains(&b))).all(|(i, _)| r.mate_ok[i]) } else { r.converged };
        if !held {
            return solve_with(bodies, mates, relations, &[], dof);
        }
        (r, trial)
    };
    for (b, t) in bodies.iter_mut().zip(&trial) {
        if !b.fixed {
            b.pose = t.pose;
        }
    }
    if dof { solve_with(bodies, mates, relations, &[], true) } else { r }
}

/// A drag whose part's mated group holds nothing fixed (live asm/feel-1117 d2): the group moves without turning, the
/// dragged part following the pointer and every other part moving the least its mates allow: a Fastened partner the
/// whole way, a part on a Slider all but the slide's own direction. A mated copy moves by its seed. A fixed part
/// anywhere in the group or several drags: None (the drag moves only along the part's own freedom, live's drag probes
/// with A fixed).
fn drag_free_group(bodies: &mut [SolverBody], mates: &[SolverMate], relations: &[SolverRelation], drags: &[DragTarget], dof: bool, memo: Option<&std::cell::RefCell<MateMemo>>) -> Option<SolveResult> {
    if drags.len() != 1 {
        return None;
    }
    let driven = Driven::new(bodies, mates);
    let (groups, _) = group_terms(bodies, mates, relations, drags, false, &driven);
    let (free, terms) = groups.into_iter().find(|(_, ts)| ts.iter().any(|t| matches!(t, Term::Drag(_))))?;
    let held = |t: &Term| matches!(t, Term::Mate(_) | Term::Relation(_));
    let probe = Problem { bodies, mates, relations, drags, driven: &driven, terms: Vec::new(), scale: 1.0 };
    if !terms.iter().any(held) || terms.iter().filter(|t| held(t)).any(|t| term_bodies(&probe, *t).iter().any(|&b| bodies[b].fixed)) {
        return None;
    }
    let moved = moved_only(bodies, mates, relations, drags, &driven, &free, terms)?;
    for (b, pose) in bodies.iter_mut().zip(moved) {
        b.pose = pose;
    }
    Some(solve_inner(bodies, mates, relations, &[], dof, true, memo))
}

/// The poses after the least move of the bodies `free`, none of them turned, that brings the one dragged point to its
/// target (or nearest it) and keeps the rows of `terms`' mates and relations as they are. `terms` ends with the drag.
fn moved_only(bodies: &[SolverBody], mates: &[SolverMate], relations: &[SolverRelation], drags: &[DragTarget], driven: &Driven, free: &[usize], terms: Vec<Term>) -> Option<Vec<Frame>> {
    let mut poses: Vec<Frame> = bodies.iter().map(|b| b.pose).collect();
    let scale = characteristic_length(&poses, mates).max(1e-3);
    let problem = Problem { bodies, mates, relations, drags, driven, terms, scale };
    let mut res = Vec::new();
    residuals(&problem, &poses, &mut res);
    let jac = jacobian(&problem, &poses, free, &res, scale, 1e-7);
    // Moves only (each body's first three columns): among the moves that keep the mates' rows as they are (their null
    // space), the least one that reaches the drag (or comes nearest it).
    let cols: Vec<usize> = (0..free.len()).flat_map(|k| k * 6..k * 6 + 3).collect();
    let j = jac.select_columns(cols.iter());
    let drag_rows = res.len() - 3;
    let (jm, jd) = (j.rows(0, drag_rows), j.rows(drag_rows, 3) / DRAG_WEIGHT);
    let rd = DVector::from_column_slice(&res[drag_rows..]) / DRAG_WEIGHT;
    let eig = (jm.transpose() * jm).symmetric_eigen();
    let top = eig.eigenvalues.iter().fold(0.0f64, |m, v| m.max(v.abs())).max(1e-30);
    let keep: Vec<usize> = (0..eig.eigenvalues.len()).filter(|&i| eig.eigenvalues[i].abs() <= 1e-10 * top).collect();
    if keep.is_empty() {
        return None;
    }
    let null = eig.eigenvectors.select_columns(keep.iter());
    // Along the line of sight the drag asks nothing: its rows there are only the Jacobian's rounding, never a move.
    let reach = &jd * &null;
    let small = 1e-5 * reach.norm();
    let y = reach.pseudo_inverse(small).ok()? * (-rd);
    let x = null * y;
    for (k, &b) in free.iter().enumerate() {
        poses[b].origin += DVec3::new(x[3 * k], x[3 * k + 1], x[3 * k + 2]) * scale;
    }
    driven.place(mates, &mut poses, None);
    // Its mates as they were (a mate whose residual isn't linear in the moves, a Tangent, or a limit passed: the
    // general path).
    let mut after = Vec::new();
    residuals(&problem, &poses, &mut after);
    let kept = after[..drag_rows].iter().zip(&res[..drag_rows]).all(|(a, b)| (a - b).abs() <= 1e-9);
    kept.then_some(poses)
}

/// The dragged body `moving` moved, not turned, to where the drag wants it while its mates hold: live never turns a part
/// a move alone takes there (a Parallel or Planar mate: live drag16-asm-parallel, -planar, hm1224-asm-ctrlbox2; a pattern's
/// seed or copy: live asm42-linear-pattern-drag s29, s37). Every body's pose then, a copy with its seed. None when it takes
/// a turn, or a slide of ten times the drag (a plane seen edge on).
fn drag_moves_only(bodies: &[SolverBody], mates: &[SolverMate], relations: &[SolverRelation], drags: &[DragTarget], driven: &Driven, moving: usize) -> Option<Vec<Frame>> {
    let [drag] = drags else { return None };
    let (groups, _) = group_terms(bodies, mates, relations, drags, false, driven);
    let (free, terms) = groups.into_iter().find(|(_, ts)| ts.iter().any(|t| matches!(t, Term::Drag(_))))?;
    let patterned = !driven.dependents[moving].is_empty();
    if free != [moving] || driven.free_roots(bodies, drag.body) != [moving] || !matches!(terms.last(), Some(Term::Drag(_))) || (terms.len() < 2 && !patterned) {
        return None;
    }
    let far = drag.miss(bodies[drag.body].pose.transform_point(drag.local_point)).length();
    let poses = moved_only(bodies, mates, relations, drags, driven, &free, terms)?;
    let reached = drag.miss(poses[drag.body].transform_point(drag.local_point)).length() < 1e-7;
    (reached && poses[moving].origin.distance(bodies[moving].pose.origin) <= 10.0 * far).then_some(poses)
}

/// Least change first (live DRAG-RUNAWAY: dragging the top cube of a Planar
/// stack moves only that cube; Onshape answers each step in ≈20 ms whatever
/// the stack's size): the dragged bodies alone are solved, every other body
/// held. Taken when the mates hold and the drag points reach their targets;
/// otherwise (a linkage the drag has to move) the whole group is solved.
fn solve_dragged_only(bodies: &mut [SolverBody], mates: &[SolverMate], relations: &[SolverRelation], drags: &[DragTarget], dof: bool, memo: Option<&std::cell::RefCell<MateMemo>>) -> Option<SolveResult> {
    // A dragged copy moves its seed (live 1754); copies of what moves follow.
    let driven = Driven::new(bodies, mates);
    let mut moving: Vec<usize> = drags.iter().flat_map(|d| driven.free_roots(bodies, d.body)).collect();
    moving.sort_unstable();
    moving.dedup();
    if moving.is_empty() {
        return None;
    }
    let follows: Vec<usize> = moving.iter().flat_map(|&b| driven.dependents[b].iter().copied()).collect();
    let mut trial: Vec<SolverBody> = bodies.iter().enumerate().map(|(i, b)| SolverBody { pose: b.pose, fixed: b.fixed || !(moving.contains(&i) || follows.contains(&i)) }).collect();
    let trial_driven = Driven::new(&trial, mates);
    let moved = match moving[..] {
        [b] => drag_moves_only(&trial, mates, relations, drags, &trial_driven, b),
        _ => None,
    };
    match moved {
        Some(poses) => trial.iter_mut().zip(poses).for_each(|(b, pose)| b.pose = pose),
        None => {
            solve_driven(&mut trial, mates, relations, drags, false, false, None, &trial_driven);
        }
    }
    // (A drag can take a relation's driver past half a turn: its turns read where the drag left it.)
    let relations = &started(&trial.iter().map(|b| b.pose).collect::<Vec<_>>(), mates, relations);
    let r = solve_driven(&mut trial, mates, relations, &[], false, true, memo, &trial_driven);
    let reached = drags.iter().all(|d| d.miss(trial[d.body].pose.transform_point(d.local_point)).length() < 1e-7);
    // A dragged part that moved on its own keeps that: live moves only
    // along the dragged part's own freedom (asm drag probes d4: in a
    // two-link arm only the dragged link turns, the inner joint stays); its
    // group moves only when it can't move alone (a linkage).
    let moved_alone = moving.iter().any(|&b| {
        let (a, c) = (bodies[b].pose, trial[b].pose);
        a.origin.distance(c.origin) > 1e-9 || log_rot(a.rotation.inverse() * c.rotation).length() > 1e-9
    });
    // The dragged bodies' mates must hold (a failing mate elsewhere isn't
    // this step's business); with relations, everything must.
    let held = if relations.is_empty() { mates.iter().enumerate().filter(|(_, m)| mate_bodies(m).any(|b| moving.contains(&b) || follows.contains(&b))).all(|(i, _)| r.mate_ok[i]) } else { r.converged };
    if !held {
        return None;
    }
    // A target off what the dragged bodies alone can reach (the usual case:
    // the pointer moves in the view plane) is still their answer unless
    // moving the rest of their group gets the drag closer: one damped
    // Gauss-Newton step on the whole group must find (almost) nothing.
    if !reached && !moved_alone {
        let poses: Vec<Frame> = trial.iter().map(|b| b.pose).collect();
        let scale = characteristic_length(&poses, mates).max(1e-3);
        let held_bodies: &[SolverBody] = bodies;
        let relations = &started(&poses, mates, relations);
        let (groups, _) = group_terms(held_bodies, mates, relations, drags, false, &driven);
        for (free, terms) in groups.iter().filter(|(_, ts)| ts.iter().any(|t| matches!(t, Term::Drag(_)))) {
            let problem = Problem { bodies: held_bodies, mates, relations, drags, driven: &driven, terms: terms.clone(), scale };
            let mut res = Vec::new();
            residuals(&problem, &poses, &mut res);
            // The mates near rigid (the drag rows a further 1000× softer: a
            // soft mate would let the step "help" the drag by bending every
            // mate a little, a gain growing with the group), and a constant,
            // tiny damping: relative damping would smother a coupled motion
            // the mates make stiff on the diagonal (a gear).
            let (mut jac, rows) = jacobian_rows(&problem, &poses, free, &[], &res, scale, 1e-7);
            let drag_rows = 3 * terms.iter().filter(|t| matches!(t, Term::Drag(_))).count();
            for row in res.len() - drag_rows..res.len() {
                res[row] *= 1e-3;
                for c in 0..jac.ncols() {
                    jac[(row, c)] *= 1e-3;
                }
            }
            let cost: f64 = res.iter().map(|v| v * v).sum();
            // Predicted cost drop of one Gauss-Newton step over the bodies `ks` (indices into `free`).
            let gain = |ks: &[usize]| -> Option<f64> {
                let cols: Vec<usize> = ks.iter().flat_map(|&k| k * 6..k * 6 + 6).collect();
                let sub: Vec<Vec<(usize, usize)>> = ks.iter().map(|&k| rows[k].clone()).collect();
                let (mut a, g) = normal_equations(&jac.select_columns(cols.iter()), &sub, &res);
                for i in 0..a.nrows() {
                    a[(i, i)] += 1e-16;
                }
                let delta = solve_spd_blocks(a, &(-&g))?;
                Some(-g.dot(&delta))
            };
            let all: Vec<usize> = (0..free.len()).collect();
            let own: Vec<usize> = free.iter().enumerate().filter(|(_, b)| moving.contains(b)).map(|(k, _)| k).collect();
            let (Some(g_all), Some(g_own)) = (gain(&all), gain(&own)) else { return None };
            if g_all - g_own > 1e-3 * cost {
                return None;
            }
            // The damped step misses a drag pressed on a coupled part's axis (its lever a pixel's rounding: qa
            // MATE-GEAR-DRAG-TURNS-NOTHING, live turns both gears): a small group's reach, scale-free.
            // The share left is the square of the angle still to turn when the pointer is far off a coupled part's lever:
            // 1e-3 is 1.8 deg (a gear held 2 mm from its axis stopped 0.6 deg short of live: asm42-gear-typed).
            let least = if terms.iter().any(|t| matches!(t, Term::Relation(_))) { 1e-8 } else { 1e-3 };
            if free.len() <= 16 && drag_reach(&jac, res.len() - drag_rows, &all, &res) - drag_reach(&jac, res.len() - drag_rows, &own, &res) > least {
                return None;
            }
        }
    }
    for (b, t) in bodies.iter_mut().zip(&trial) {
        if !b.fixed {
            b.pose = t.pose;
        }
    }
    // The degrees of freedom are the whole assembly's (nothing held).
    Some(if dof { solve_inner(bodies, mates, relations, &[], true, true, memo) } else { r })
}

/// The share of the drag rows' residual (rows `mate_rows..`) that moves of the bodies `ks` (indices into the group's
/// free bodies) keeping the mates' rows as they are (their null space) can take out: 0 none, 1 all.
fn drag_reach(jac: &DMatrix<f64>, mate_rows: usize, ks: &[usize], res: &[f64]) -> f64 {
    let cols: Vec<usize> = ks.iter().flat_map(|&k| k * 6..k * 6 + 6).collect();
    let j = jac.select_columns(cols.iter());
    let (jm, jd) = (j.rows(0, mate_rows), j.rows(mate_rows, j.nrows() - mate_rows));
    let rd = DVector::from_column_slice(&res[mate_rows..]);
    let eig = (jm.transpose() * jm).symmetric_eigen();
    let top = eig.eigenvalues.iter().fold(0.0f64, |m, v| m.max(v.abs())).max(1e-30);
    let keep: Vec<usize> = (0..eig.eigenvalues.len()).filter(|&i| eig.eigenvalues[i].abs() <= 1e-10 * top).collect();
    if keep.is_empty() || rd.norm_squared() == 0.0 {
        return 0.0;
    }
    let svd = (jd * eig.eigenvectors.select_columns(keep.iter())).svd(true, false);
    let Some(u) = svd.u else { return 0.0 };
    let floor = (1e-10 * svd.singular_values.max()).max(1e-12 * jd.norm());
    let taken: f64 = svd.singular_values.iter().enumerate().filter(|(_, s)| **s > floor).map(|(i, _)| u.column(i).dot(&rd).powi(2)).sum();
    taken / rd.norm_squared()
}

/// Mates that align the Z axes only as lines (Revolute, Cylindrical, Pin
/// slot, Planar, Parallel: their residual is Z's x and y, which an opposed Z
/// meets too) start on the requested side: a moving body whose connector Z
/// points the wrong way is turned the shortest way onto the alignment (fuzz
/// f11, f43). Exactly opposed axes (Flip primary axis; any
/// half-turn would do) turn as live does: about the world axis Z × w, Z the
/// moving connector's axis, w the constant [`HALF_TURN_W`] (behaviours
/// "skasm (2026-10-27): oracle_asm R3 rule for a flipped part": the part's
/// own turn about the axis carries through).
/// Returns the free bodies an exact flip left unturned (their partner
/// turned), which live keeps in place.
fn orient_axial_mates(bodies: &mut [SolverBody], mates: &[SolverMate]) -> Vec<usize> {
    let mut stays = Vec::new();
    // The bodies' poses, kept in step with the turns below (a copy per mate
    // was 5 ms of every a1000 drag step).
    let mut poses: Vec<Frame> = bodies.iter().map(|b| b.pose).collect();
    let copies = Copies::new(bodies, mates);
    for m in mates {
        if m.follow.is_some() || !matches!(m.kind, MateType::Revolute | MateType::Cylindrical | MateType::PinSlot | MateType::Planar | MateType::Parallel | MateType::Slider) {
            continue;
        }
        // (Two copies of one seed keep their turn to each other.)
        if copies.seed(mates, m.a) == copies.seed(mates, m.b) {
            continue;
        }
        let fixed = |bodies: &[SolverBody], b: usize| bodies[copies.seed(mates, b)].fixed;
        // A Slider started turned: one turn onto its alignment about an
        // axis through a point of the slide axis, the point chosen so the
        // connector lands on that axis; no slide after (live probes 1786
        // sa1–sa6, exact: the connector moves along the axis by tan(θ/2) ×
        // its offset from it; 1776 b1–b5 the quarter-turn case; fuzz f40).
        if m.kind == MateType::Slider {
            if log_rot(relative(&poses, m).rotation).length() > 1e-9 {
                let (fa, fb) = (poses[m.a].mul(&m.a_local), poses[m.b].mul(&m.b_local));
                let r0 = base_rotation(m.flip_primary, m.reorient);
                let (moving, c, o, axis, turn) = if !fixed(bodies, m.a) {
                    (m.a, fa.origin, fb.origin, fb.z(), fb.rotation * r0.inverse() * fa.rotation.inverse())
                } else if !fixed(bodies, m.b) {
                    (m.b, fb.origin, fa.origin, fa.z(), fa.rotation * r0 * fb.rotation.inverse())
                } else {
                    continue;
                };
                let turn = turn.normalize();
                // The pivot o + p·axis: least squares of the connector's
                // drop off the axis after the turn (zero when it can be).
                let perp = |v: DVec3| v - axis * v.dot(axis);
                let (w0, w1) = (perp(turn * (c - o)), perp(axis - turn * axis));
                let p = if w1.length_squared() > 1e-18 { -w0.dot(w1) / w1.length_squared() } else { (c - o).dot(axis) };
                let pivot = o + axis * p;
                let other = if moving == m.a { m.b } else { m.a };
                turn_carrying(bodies, &mut poses, mates, &copies, moving, other, pivot, turn);
            }
            continue;
        }
        let z_rel = (relative(&poses, m).rotation * DVec3::Z).z;
        if z_rel >= 1e-6 {
            continue;
        }
        // A Slider's residual holds its whole turn: only a perpendicular
        // start is turned here (about its foot on the axis, below).
        if m.kind == MateType::Slider && z_rel <= -1e-6 {
            continue;
        }
        // Perpendicular axes (a part inserted square to its mate: a pin's
        // axis onto a block's side face): the residual is as flat towards
        // the alignment as against it, so the solve would end either way
        // round (fuzz f11: a Parallel came out reversed). The moving part is
        // turned the shortest way onto the alignment first.
        // So does one started more than a quarter turn off, short of an
        // exact flip (fuzz f43: a block 153° off a Revolute's axis turns
        // about the vertical and stays upright, not over about its X).
        if z_rel > -1.0 + 1e-9 {
            let (fa, fb) = (poses[m.a].mul(&m.a_local), poses[m.b].mul(&m.b_local));
            let (za, zb) = (fa.rotation * DVec3::Z, fb.rotation * (base_rotation(m.flip_primary, m.reorient).inverse() * DVec3::Z));
            let (moving, c, turn) = if !fixed(bodies, m.a) {
                (m.a, fa.origin, DQuat::from_rotation_arc(za, zb))
            } else if !fixed(bodies, m.b) {
                (m.b, fb.origin, DQuat::from_rotation_arc(zb, za))
            } else {
                continue;
            };
            // A Slider turns the part about its connector's foot on the other
            // connector's axis line (live probes b1–b5: the slide value after
            // a quarter turn is the connector's start position along that
            // axis less its drop onto it); a Cylindrical, about the connector
            // (fuzz f2 / f3 / f4 / f9 match that way).
            let c = if m.kind == MateType::Slider {
                let (o, axis) = if moving == m.a { (fb.origin, zb) } else { (fa.origin, za) };
                o + axis * (c - o).dot(axis)
            } else {
                c
            };
            let other = if moving == m.a { m.b } else { m.a };
            turn_carrying(bodies, &mut poses, mates, &copies, moving, other, c, turn);
            continue;
        }
        let exact = z_rel < -1.0 + 1e-9;
        // Live (behaviours "skasm (2026-10-27): oracle_asm R3 rule", 14 runs,
        // nothing fixed): in an exact flip the first connector's part turns
        // when the connectors' common Z points to the negative side (its
        // first non-zero coordinate, x then y then z, is negative), else the
        // second's.
        // A part held by other mates stays and the free one turns (fuzz f16:
        // a pin Parallel to a pin that another Parallel holds, live turned
        // the new pin); between two free parts, or two held ones, the R3 rule.
        // Not a Ball (it leaves the turn free), nor a Fastened to a part
        // nothing else holds (fuzz asm batch 3 f53: a plate on a Ball,
        // Fastened to a free block, turns over; the pin on its Revolute
        // stays).
        let holds_turn = |o: &SolverMate, b: usize| {
            if o.kind == MateType::Ball {
                return false;
            }
            if o.kind == MateType::Fastened {
                let other = if o.a == b { o.b } else { o.a };
                return bodies[other].fixed || mates.iter().any(|q| !std::ptr::eq(q, o) && !std::ptr::eq(q, m) && q.follow.is_none() && mate_bodies(q).any(|x| x == other));
            }
            true
        };
        // (A copy is held by what holds its seed or another copy.)
        let others = |b: usize| {
            let seed = copies.seed(mates, b);
            mates.iter().filter(|o| !std::ptr::eq(*o, m) && o.follow.is_none() && mate_bodies(o).any(|x| copies.seed(mates, x) == seed && holds_turn(o, x))).count()
        };
        let (held_a, held_b) = (others(m.a) > 0, others(m.b) > 0);
        let first_turns = if exact && held_a != held_b { held_b } else { !exact || first_nonzero(bodies[m.a].pose.mul(&m.a_local).rotation * DVec3::Z) < 0.0 };
        let (moving, local) = if !fixed(bodies, m.a) && (first_turns || fixed(bodies, m.b)) {
            (m.a, m.a_local)
        } else if !fixed(bodies, m.b) {
            (m.b, m.b_local)
        } else {
            continue;
        };
        let other = if moving == m.a { m.b } else { m.a };
        if exact && !fixed(bodies, other) {
            stays.push(other);
        }
        let c = bodies[moving].pose.mul(&local);
        let axis = exact.then(|| (c.rotation * DVec3::Z).cross(HALF_TURN_W).try_normalize()).flatten().unwrap_or(c.rotation * DVec3::X);
        let turn = DQuat::from_axis_angle(axis, std::f64::consts::PI);
        turn_carrying(bodies, &mut poses, mates, &copies, moving, other, c.origin, turn);
    }
    stays
}

/// Turns body `moving` by `turn` about `pivot`, and with it every free body
/// Fastened to it (directly or through others), not `other` (live asm batch
/// 3 f80: a plate turned onto its Slider takes the block Fastened to it; the
/// block left behind read the Fastened as failing). A copy turns by its seed, and the seed's other copies with it.
fn turn_carrying(bodies: &mut [SolverBody], poses: &mut [Frame], mates: &[SolverMate], copies: &Copies, moving: usize, other: usize, pivot: DVec3, turn: DQuat) {
    let motion = Frame::new(pivot - turn * pivot, turn.normalize());
    let moved = carried(bodies, poses, mates, copies, moving, motion, Some(other)).or_else(|| carried(bodies, poses, mates, copies, moving, motion, None));
    for (b, pose) in moved.into_iter().flatten() {
        bodies[b].pose = pose;
        poses[b] = pose;
    }
}

/// Where `moving` and all it takes along by Fastened mates stand after `motion`; None: `other` is among them. Without
/// `other`: what moves with it as its seed or copies alone.
fn carried(bodies: &[SolverBody], poses: &[Frame], mates: &[SolverMate], copies: &Copies, moving: usize, motion: Frame, other: Option<usize>) -> Option<Vec<(usize, Frame)>> {
    let mut at = poses.to_vec();
    let mut done = vec![moving];
    let mut todo = vec![(moving, motion)];
    while let Some((b, motion)) = todo.pop() {
        at[b] = motion.mul(&poses[b]);
        at[b].rotation = at[b].rotation.normalize();
        if let Some(m) = copies.0.get(&b).map(|&i| &mates[i])
            && let Some(f) = m.follow.as_ref().filter(|_| !done.contains(&m.a))
        {
            let seed = f.seed_of(poses, m, &at[b].mul(&m.b_local)).mul(&m.a_local.inverse());
            done.push(m.a);
            todo.push((m.a, seed.mul(&poses[m.a].inverse())));
        }
        for (&copy, &i) in copies.0.iter().filter(|(_, i)| mates[**i].a == b) {
            let Some(f) = mates[i].follow.filter(|_| !done.contains(&copy)) else { continue };
            let pose = f.expected(&at, &at[b].mul(&mates[i].a_local)).mul(&mates[i].b_local.inverse());
            done.push(copy);
            todo.push((copy, pose.mul(&poses[copy].inverse())));
        }
        let fastened = mates.iter().filter(|q| other.is_some() && q.kind == MateType::Fastened && q.follow.is_none());
        for next in fastened.filter_map(|q| if q.a == b { Some(q.b) } else if q.b == b { Some(q.a) } else { None }) {
            if Some(next) != other && !bodies[copies.seed(mates, next)].fixed && !done.contains(&next) {
                done.push(next);
                todo.push((next, motion));
            }
        }
    }
    (other.is_none() || !done.iter().any(|b| Some(*b) == other)).then(|| done.into_iter().map(|b| (b, at[b])).collect())
}

/// Whether an axial mate's connectors' Z axes point the other way from its
/// alignment: its residual can't tell (a half-turn is as flat as none), the
/// orientation pass ([`orient_axial_mates`]) turns each such mate's part over
/// and a later mate turning it back leaves an earlier one so (live 1764 (3):
/// a Parallel disagreeing with a Planar overdefines both).
fn axis_disagrees(poses: &[Frame], m: &SolverMate) -> bool {
    m.follow.is_none() && matches!(m.kind, MateType::Revolute | MateType::Cylindrical | MateType::PinSlot | MateType::Planar | MateType::Parallel) && (relative(poses, m).rotation * DVec3::Z).z < 0.0
}

/// The first coordinate of `v` (x, then y, then z) that isn't zero.
fn first_nonzero(v: DVec3) -> f64 {
    v.to_array().into_iter().find(|c| c.abs() > 1e-9).unwrap_or(0.0)
}

/// A free part whose only mate is a Tangent of its cylinder and a fixed plane is laid on the plane as live, to its
/// digits (hm1228-asm-tangent-*): its axis falls the short way (from square, onto normal x [`HALF_TURN_W`], the other
/// way on a turned face: hm0101-asm-tangent-*), and its seam's end keeps its place over the plane. It's turned half about
/// its axis when that end has to change sides (hm1228-asm-tangent-tilted*, -walls2); from square, when its seam looks out
/// of the face (flipped, when it doesn't). A pin that lies along the plane already is turned half about its axis when it
/// has to change sides (hm1228-asm-tangent-walls*).
fn lay_tangent_pins(bodies: &mut [SolverBody], mates: &[SolverMate]) {
    for m in mates.iter().filter(|m| m.follow.is_none()) {
        let Some((g, seam)) = m.geom.as_ref().and_then(|g| Some((g, g.seam?))) else { continue };
        let (round, flat) = match (g.a, g.b) {
            (TangentGeom::Cylinder { .. }, TangentGeom::Plane { .. }) => ((m.a, g.a), (m.b, g.b)),
            (TangentGeom::Plane { .. }, TangentGeom::Cylinder { .. }) => ((m.b, g.b), (m.a, g.a)),
            _ => continue,
        };
        if bodies[round.0].fixed || !bodies[flat.0].fixed || mates.iter().filter(|o| mate_bodies(o).any(|b| b == round.0)).count() != 1 {
            continue;
        }
        let pose = bodies[round.0].pose;
        let (TangentGeom::Cylinder { point: centre, axis, radius }, TangentGeom::Plane { point: on, normal }) =
            (round.1.transformed(&pose), flat.1.transformed(&bodies[flat.0].pose))
        else {
            continue;
        };
        let height = if m.flip_primary { -radius } else { radius };
        if axis.dot(normal).abs() < TANGENT_LIES {
            let from = (centre - on).dot(normal);
            if from * height < 0.0 {
                let turn = DQuat::from_axis_angle(axis, std::f64::consts::PI);
                let to = centre + normal * (height - from);
                bodies[round.0].pose = Frame { origin: to + turn * (pose.origin - centre), rotation: (turn * pose.rotation).normalize() };
            }
            continue;
        }
        let seam = pose.transform_point(seam);
        // (The axis points to the seam's end, whichever way the kernel stores it.)
        let axis = if (seam - centre).dot(axis) < 0.0 { -axis } else { axis };
        let along = (seam - centre).dot(axis);
        let lying = (axis - normal * axis.dot(normal)).length();
        let square = if g.turned { HALF_TURN_W.cross(normal) } else { normal.cross(HALF_TURN_W) };
        let laid = if lying > TANGENT_LIES { axis - normal * axis.dot(normal) } else { square };
        let (Some(laid), Some(out)) = (laid.try_normalize(), (seam - centre - axis * along).try_normalize()) else { continue };
        let turn = DQuat::from_rotation_arc(axis, laid);
        let turns_half = if lying > TANGENT_LIES { (seam - on).dot(normal) * height < 0.0 } else { ((turn * out).dot(normal) > -1e-9) == m.flip_primary };
        let turn_half = if turns_half { DQuat::from_axis_angle(laid, std::f64::consts::PI) } else { DQuat::IDENTITY };
        let to = seam - laid * along - turn * out * radius;
        let to = to + normal * (height - (to - on).dot(normal));
        let turn = turn_half * turn;
        bodies[round.0].pose = Frame { origin: to + turn * (pose.origin - centre), rotation: (turn * pose.rotation).normalize() };
    }
}

/// A cylinder's axis less than this out of a plane (sine) lies on it.
pub(super) const TANGENT_LIES: f64 = 1e-5;

/// Live's world vector for exact half-turns (fitted over 14 runs to 3e-16;
/// y / x from the R3 transform's full digits).
const HALF_TURN_W: DVec3 = DVec3::new(0.94143788, 0.187_457_292_343_560_82, 0.28027574);

/// A Ball mate's cone limit broken at the start is met by the least turn
/// (live oracle_asm B2: a block started upright on a 30° cone about the
/// face-to-face direction turns 150° about y): the moving connector's
/// axis turns toward the cone's centre by the excess, about their cross
/// product, about its own Y when they are exactly opposed (the limit
/// residual has no direction there), around the connector's origin.
fn seat_cone_limits(bodies: &mut [SolverBody], mates: &[SolverMate]) {
    for m in mates {
        if m.kind != MateType::Ball || m.follow.is_some() {
            continue;
        }
        let Some(max) = m.limits.iter().find(|l| l.0 == 4).and_then(|l| l.2) else { continue };
        let poses: Vec<Frame> = bodies.iter().map(|b| b.pose).collect();
        let (fa, fb) = (poses[m.a].mul(&m.a_local), poses[m.b].mul(&m.b_local));
        // The cone value is the angle between `a`'s Z and `b`'s Z with the
        // base alignment taken out.
        let za = fa.z();
        let ub = fb.rotation * (base_rotation(m.flip_primary, m.reorient).inverse() * DVec3::Z);
        let angle = za.dot(ub).clamp(-1.0, 1.0).acos();
        if angle <= max + 1e-12 {
            continue;
        }
        let (moving, conn, from, to) = if !bodies[m.a].fixed {
            (m.a, fa, za, ub)
        } else if !bodies[m.b].fixed {
            (m.b, fb, ub, za)
        } else {
            continue;
        };
        let cross = from.cross(to);
        let axis = if cross.length() > 1e-9 { cross.normalize() } else { conn.y() };
        let turn = DQuat::from_axis_angle(axis, angle - max);
        let p = bodies[moving].pose;
        bodies[moving].pose = Frame { origin: conn.origin + turn * (p.origin - conn.origin), rotation: (turn * p.rotation).normalize() };
    }
}

/// Free bodies linked by a term (fixed bodies link nothing: they don't move)
/// form groups solved one by one: a drag moves only its group, and the dense
/// linear algebra scales with the group, not the assembly. With `stays`
/// (following a drag) every other free body also gets its stay term. Returns
/// the groups (free bodies, terms in residual order: mates, relations, drags,
/// stays) and the free bodies no term reads.
/// A group: its free bodies and its terms.
type Group = (Vec<usize>, Vec<Term>);

fn group_terms(bodies: &[SolverBody], mates: &[SolverMate], relations: &[SolverRelation], drags: &[DragTarget], stays: bool, driven: &Driven) -> (Vec<Group>, Vec<usize>) {
    let mut parent: Vec<usize> = (0..bodies.len()).collect();
    fn root(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    let probe = Problem { bodies, mates, relations, drags, driven, terms: Vec::new(), scale: 1.0 };
    let mut groups: Vec<Group> = Vec::new();
    let mut term_root: Vec<(Term, Option<usize>)> = Vec::new();
    let stay_terms: Vec<Term> = if stays && !drags.is_empty() { (0..bodies.len()).filter(|&b| !bodies[b].fixed && !driven.is_driven[b] && !drags.iter().any(|d| d.body == b)).map(Term::Stay).collect() } else { Vec::new() };
    for t in all_terms(mates, relations, drags).chain(stay_terms) {
        // A copy's placing follower holds by construction; its other terms
        // belong to its drivers.
        if let Term::Mate(i) = t
            && driven.places(mates, i)
        {
            continue;
        }
        let mut free: Vec<usize> = Vec::new();
        for b in term_bodies(&probe, t) {
            driven.push_free_roots(bodies, b, &mut free);
        }
        free.dedup();
        for w in free.windows(2) {
            let (a, b) = (root(&mut parent, w[0]), root(&mut parent, w[1]));
            parent[a] = b;
        }
        term_root.push((t, free.first().copied()));
    }
    let mut group_of: HashMap<usize, usize> = HashMap::new();
    for (t, b) in term_root {
        let Some(b) = b else { continue };
        let g = *group_of.entry(root(&mut parent, b)).or_insert_with(|| {
            groups.push((Vec::new(), Vec::new()));
            groups.len() - 1
        });
        groups[g].1.push(t);
    }
    let mut loose = Vec::new();
    for (i, b) in bodies.iter().enumerate() {
        if b.fixed || driven.is_driven[i] {
            continue;
        }
        match group_of.get(&root(&mut parent, i)) {
            Some(&g) => groups[g].0.push(i),
            None => loose.push(i),
        }
    }
    (groups, loose)
}

fn solve_inner(bodies: &mut [SolverBody], mates: &[SolverMate], relations: &[SolverRelation], drags: &[DragTarget], dof: bool, status: bool, memo: Option<&std::cell::RefCell<MateMemo>>) -> SolveResult {
    let driven = Driven::new(bodies, mates);
    solve_driven(bodies, mates, relations, drags, dof, status, memo, &driven)
}

/// A group's free bodies in placing order from the fixed parts, each with
/// its mates to the bodies placed before it: next is always the body those
/// mates hold most (residual rows), so a tree goes parent before child and a
/// stack closed by consistent redundant mates (a Parallel to the base) pin
/// by pin. Only for two-body mates without relations, drags, stays or pattern
/// copies, every free body reached; None otherwise. A loop the bodies can't
/// close one at a time (a linkage) fails in [`place_tree`] instead.
fn tree_order(p: &Problem, poses: &[Frame], free: &[usize]) -> Option<Vec<(usize, Vec<usize>)>> {
    let ix: HashMap<usize, usize> = free.iter().enumerate().map(|(k, &b)| (b, k)).collect();
    // Per free body: (other body, mate, rows).
    let mut links: Vec<Vec<(usize, usize, usize)>> = vec![Vec::new(); free.len()];
    let mut weight = vec![0usize; free.len()];
    let mut buf = Vec::new();
    for t in &p.terms {
        let Term::Mate(i) = *t else { return None };
        let m = &p.mates[i];
        if !m.extra.is_empty() || m.follow.is_some() || [m.a, m.b].iter().any(|&b| p.driven.is_driven.get(b).copied().unwrap_or(false) || !p.driven.dependents.get(b).is_none_or(|d| d.is_empty())) {
            return None;
        }
        buf.clear();
        mate_residuals(poses, m, &mut buf);
        let rows = buf.len().max(1);
        match (ix.get(&m.a), ix.get(&m.b)) {
            (Some(&ka), Some(&kb)) if ka != kb => {
                links[ka].push((m.b, i, rows));
                links[kb].push((m.a, i, rows));
            }
            (Some(&k), None) if p.bodies[m.b].fixed => weight[k] += rows,
            (None, Some(&k)) if p.bodies[m.a].fixed => weight[k] += rows,
            _ => return None,
        }
    }
    let mut placed = vec![false; free.len()];
    let mut order = Vec::with_capacity(free.len());
    for _ in 0..free.len() {
        let k = (0..free.len()).filter(|&k| !placed[k] && weight[k] > 0).max_by_key(|&k| (weight[k], std::cmp::Reverse(free[k])))?;
        placed[k] = true;
        let b = free[k];
        // Its mates to the fixed parts and to the bodies placed so far.
        let mut ms: Vec<usize> = p.terms.iter().filter_map(|t| if let Term::Mate(i) = t { Some(*i) } else { None }).filter(|&i| {
            let m = &p.mates[i];
            let other = if m.a == b { m.b } else if m.b == b { m.a } else { return false };
            ix.get(&other).is_none_or(|&o| placed[o] && o != k)
        }).collect();
        ms.sort_unstable();
        for &(other, _, rows) in &links[k] {
            if let Some(&o) = ix.get(&other).filter(|&&o| !placed[o]) {
                weight[o] += rows;
            }
        }
        order.push((b, ms));
    }
    Some(order)
}

/// Each body of `order` ([`tree_order`]) solved alone against its parent's
/// mates (Levenberg-Marquardt, then the least change from its start), in
/// order. None when a body can't hold its mates that way.
fn place_tree(p: &Problem, poses: &mut Vec<Frame>, order: &[(usize, Vec<usize>)], free: &[usize], anchors: &[DVec3], scale: f64) -> Option<usize> {
    let mut iterations = 0;
    let bound = 1e-5 * scale.max(1.0);
    let mut buf = Vec::new();
    for (b, ms) in order {
        let sub = Problem { bodies: p.bodies, mates: p.mates, relations: p.relations, drags: p.drags, driven: p.driven, terms: ms.iter().map(|&i| Term::Mate(i)).collect(), scale };
        let one = [*b];
        iterations = iterations.max(levenberg_marquardt(&sub, poses, &one, scale, false));
        if poses[*b] != p.bodies[*b].pose {
            let k = free.iter().position(|f| f == b)?;
            least_change(&sub, poses, &one, scale, &anchors[k..k + 1]);
        }
        if ms.iter().any(|&i| {
            let (r, nan) = residual_max(poses, &p.mates[i], &mut buf);
            nan || r >= bound
        }) {
            return None;
        }
    }
    Some(iterations)
}

/// The group's mates by biconnected block ([`term_blocks`]), placed from the fixed parts out, each block's bodies not
/// yet placed together (Levenberg-Marquardt, then the least change from their start): for a loop [`place_tree`] can't
/// close one body at a time (a saved isaac-ball, whose parts' renumbering moved its mates: its 96 bodies' dense solve
/// took 0.8 s, its biggest loop has 33). The blocks follow from the mates alone, whatever the bodies' order. None as
/// for [`tree_order`], or when a block can't hold its mates.
fn place_blocks(p: &Problem, poses: &mut Vec<Frame>, free: &[usize], anchors: &[DVec3], scale: f64) -> Option<usize> {
    let ix: HashMap<usize, usize> = free.iter().enumerate().map(|(k, &b)| (b, k)).collect();
    let term_block = term_blocks(p);
    // Per block: its mates, its free bodies, and whether it holds to a fixed part.
    let mut blocks: Vec<(Vec<usize>, Vec<usize>, bool)> = Vec::new();
    for (t, term) in p.terms.iter().enumerate() {
        let Term::Mate(i) = *term else { return None };
        let m = &p.mates[i];
        if !m.extra.is_empty() || m.follow.is_some() || [m.a, m.b].iter().any(|&b| p.driven.is_driven.get(b).copied().unwrap_or(false) || !p.driven.dependents.get(b).is_none_or(|d| d.is_empty())) {
            return None;
        }
        let (Some(&k), true) = (term_block[t].first(), [m.a, m.b].iter().all(|b| ix.contains_key(b) || p.bodies[*b].fixed)) else { return None };
        if blocks.len() <= k {
            blocks.resize_with(k + 1, Default::default);
        }
        let block = &mut blocks[k];
        block.0.push(i);
        for b in [m.a, m.b] {
            if ix.contains_key(&b) {
                block.1.push(b);
            } else {
                block.2 = true;
            }
        }
    }
    for b in &mut blocks {
        b.1.sort_unstable();
        b.1.dedup();
    }
    let bound = 1e-5 * scale.max(1.0);
    let (mut placed, mut done) = (vec![false; free.len()], vec![false; blocks.len()]);
    let mut iterations = 0;
    let mut buf = Vec::new();
    // A block is next once it holds to a fixed part or a placed body (one of its bodies: the rest hang from it).
    while let Some(k) = (0..blocks.len()).find(|&k| !done[k] && (blocks[k].2 || blocks[k].1.iter().any(|b| placed[ix[b]]))) {
        done[k] = true;
        let (ms, bodies, _) = &blocks[k];
        let todo: Vec<usize> = bodies.iter().copied().filter(|b| !placed[ix[b]]).collect();
        let sub = Problem { bodies: p.bodies, mates: p.mates, relations: p.relations, drags: p.drags, driven: p.driven, terms: ms.iter().map(|&i| Term::Mate(i)).collect(), scale };
        iterations = iterations.max(levenberg_marquardt(&sub, poses, &todo, scale, false));
        if todo.iter().any(|&b| poses[b] != p.bodies[b].pose) {
            let at: Vec<DVec3> = todo.iter().map(|b| anchors[ix[b]]).collect();
            least_change(&sub, poses, &todo, scale, &at);
        }
        if ms.iter().any(|&i| {
            let (r, nan) = residual_max(poses, &p.mates[i], &mut buf);
            nan || r >= bound
        }) {
            return None;
        }
        for b in todo {
            placed[ix[&b]] = true;
        }
    }
    placed.iter().all(|&x| x).then_some(iterations)
}

/// A group's solve: its free bodies' new poses, the iterations, and when it
/// can't hold its mates ([`group_conflict`]) the mates in error, with
/// whether each already failed before the solve.
type GroupSolved = (Vec<(usize, Frame)>, usize, Vec<(usize, bool)>);

/// When a group's solution (`local`) fails some of its mates: those mates,
/// each with whether it fails at the start poses too (`start`: the mate the
/// group can't take, as opposed to the ones it fights), and the follower
/// placing each pattern copy among their bodies. Empty when every mate holds.
///
/// Live moves nothing then (1764 (3)–(5), 1754 (C), 1559: the poses stay as
/// they were before the conflicting mate) and puts every mate it fights in
/// error: the compromise's failing mates are those (1764 (5): the Fastened and
/// both Planars of the chain; (3): the Planar and the Parallel).
fn group_conflict(problem: &Problem, start: &[Frame], local: &[Frame], scale: f64) -> Vec<(usize, bool)> {
    let bound = 1e-5 * scale.max(1.0);
    let mut buf = Vec::new();
    let mut fails = |poses: &[Frame], i: usize| {
        let (r, nan) = residual_max(poses, &problem.mates[i], &mut buf);
        nan || r >= bound || axis_disagrees(poses, &problem.mates[i])
    };
    let failing: Vec<usize> = problem.terms.iter().filter_map(|t| if let Term::Mate(i) = t { Some(*i) } else { None }).filter(|&i| fails(local, i)).collect();
    if failing.is_empty() {
        return Vec::new();
    }
    let mut out: Vec<(usize, bool)> = failing.iter().map(|&i| (i, fails(start, i))).collect();
    // Only a mate on a loop through one that can't hold fights it: one hanging off the loop holds by moving its
    // side (live 1764 (5): the chain's loop in error, nothing else).
    if out.iter().any(|&(_, unheld)| unheld) {
        let blocks = term_blocks(problem);
        let term_of = |i: usize| problem.terms.iter().position(|t| matches!(t, Term::Mate(m) if *m == i));
        let culprits: Vec<usize> = out.iter().filter(|&&(_, unheld)| unheld).filter_map(|&(i, _)| term_of(i)).flat_map(|t| blocks[t].iter().copied()).collect();
        out.retain(|&(i, unheld)| unheld || term_of(i).is_none_or(|t| blocks[t].iter().any(|b| culprits.contains(b))));
    }
    // A loop through a Slider spares the Fastened links that held (live
    // probes 1798 a1 / f80: the Slider(s) and the closing mate red, the
    // Fastened between the moving parts OK); a loop of Fastened / Revolute
    // links reads red throughout (a2, a3, f79).
    if out.iter().any(|&(i, _)| problem.mates[i].kind == MateType::Slider) {
        out.retain(|&(i, unheld)| unheld || problem.mates[i].kind != MateType::Fastened);
    }
    let copies: Vec<usize> = failing.iter().flat_map(|&i| mate_bodies(&problem.mates[i])).filter(|&b| problem.driven.is_driven.get(b).copied().unwrap_or(false)).collect();
    out.extend(copies.iter().filter_map(|&b| problem.driven.placer[b]).map(|i| (i, false)));
    out.sort_unstable();
    out.dedup_by_key(|(i, _)| *i);
    out
}

/// The biconnected blocks each of `p`'s terms lies in, over the graph of its free bodies (a copy stands for its free
/// drivers, fixed parts are one node) with a term of more than two bodies a star from a node of its own.
fn term_blocks(p: &Problem) -> Vec<Vec<usize>> {
    let mut node: HashMap<usize, usize> = HashMap::new();
    let mut edges: Vec<(usize, usize, usize)> = Vec::new();
    let mut nodes = 1;
    for (k, t) in p.terms.iter().enumerate() {
        let mut free = Vec::new();
        let mut ground = false;
        for b in term_bodies(p, *t) {
            let before = free.len();
            p.driven.push_free_roots(p.bodies, b, &mut free);
            ground |= free.len() == before;
        }
        let mut ends: Vec<usize> = free.into_iter().map(|b| *node.entry(b).or_insert_with(|| { nodes += 1; nodes - 1 })).collect();
        if ground {
            ends.push(0);
        }
        ends.sort_unstable();
        ends.dedup();
        match ends.len() {
            0 | 1 => {}
            2 => edges.push((ends[0], ends[1], k)),
            _ => {
                let hub = nodes;
                nodes += 1;
                edges.extend(ends.iter().map(|&e| (hub, e, k)));
            }
        }
    }
    let mut adj: Vec<Vec<(usize, usize)>> = vec![Vec::new(); nodes];
    for (e, &(a, b, _)) in edges.iter().enumerate() {
        adj[a].push((b, e));
        adj[b].push((a, e));
    }
    // Tarjan's blocks, iteratively: each edge's block from the edge stack popped at an articulation.
    let mut disc = vec![usize::MAX; nodes];
    let mut low = vec![0; nodes];
    let mut block_of = vec![usize::MAX; edges.len()];
    let (mut time, mut blocks) = (0, 0);
    let mut stack: Vec<usize> = Vec::new();
    for root in 0..nodes {
        if disc[root] != usize::MAX {
            continue;
        }
        disc[root] = time;
        low[root] = time;
        time += 1;
        let mut walk: Vec<(usize, usize, usize)> = vec![(root, usize::MAX, 0)];
        while let Some(top) = walk.last_mut() {
            let (v, via) = (top.0, top.1);
            if let Some(&(w, e)) = adj[v].get(top.2) {
                top.2 += 1;
                if e == via {
                    continue;
                }
                if disc[w] == usize::MAX {
                    stack.push(e);
                    disc[w] = time;
                    low[w] = time;
                    time += 1;
                    walk.push((w, e, 0));
                } else if disc[w] < disc[v] {
                    stack.push(e);
                    low[v] = low[v].min(disc[w]);
                }
                continue;
            }
            walk.pop();
            let Some(&(u, _, _)) = walk.last() else { continue };
            low[u] = low[u].min(low[v]);
            if low[v] >= disc[u] {
                while let Some(e) = stack.pop() {
                    block_of[e] = blocks;
                    if e == via {
                        break;
                    }
                }
                blocks += 1;
            }
        }
    }
    let mut out = vec![Vec::new(); p.terms.len()];
    for (e, &(_, _, k)) in edges.iter().enumerate() {
        if !out[k].contains(&block_of[e]) {
            out[k].push(block_of[e]);
        }
    }
    out
}

/// [`solve_inner`] with the copies' [`Driven`] already built for `bodies`
/// (a drag step's two passes share one).
#[allow(clippy::too_many_arguments)]
fn solve_driven(bodies: &mut [SolverBody], mates: &[SolverMate], relations: &[SolverRelation], drags: &[DragTarget], dof: bool, status: bool, memo: Option<&std::cell::RefCell<MateMemo>>, driven: &Driven) -> SolveResult {
    let mut poses: Vec<Frame> = bodies.iter().map(|b| b.pose).collect();
    driven.place(mates, &mut poses, None);
    let scale = characteristic_length(&poses, mates).max(1e-3);
    let mut result = SolveResult { mate_ok: vec![false; mates.len()], body_dof: vec![0; bodies.len()], ..Default::default() };
    let (groups, loose) = group_terms(bodies, mates, relations, drags, true, driven);
    if dof {
        // Unconstrained and not dragged: free in all 6 directions.
        for i in loose {
            result.dof += 6;
            result.body_dof[i] = 6;
        }
    }

    let eps = 1e-7;
    let mut conflicts: Vec<(usize, bool)> = Vec::new();
    let mut conflict_bodies: Vec<usize> = Vec::new();
    // Groups share no free body (a term's bodies are one group's or fixed),
    // so each is solved on its own copy of the poses, in parallel: the same
    // arithmetic as one after the other, the results bit for bit the same.
    {
        use rayon::prelude::*;
        let start = &poses;
        let solved: Vec<(GroupSolved, &Vec<usize>)> = groups
            .par_iter()
            .filter_map(|(free, terms)| {
                let problem = Problem { bodies, mates, relations, drags, driven, terms: terms.clone(), scale };
                let dragged = terms.iter().any(|t| matches!(t, Term::Drag(_)));
                // Already solved (a drag's untouched groups, held by their
                // stays): Levenberg-Marquardt would stop at once without a
                // move, so nothing else runs either; skip the copy of every pose.
                let mut r = Vec::new();
                residuals(&problem, start, &mut r);
                if r.is_empty() || r.iter().map(|v| v * v).sum::<f64>().sqrt() < 1e-10 {
                    return None;
                }
                let mut local = start.clone();
                let anchors: Vec<DVec3> = free.iter().map(|&b| anchor(&problem, b)).collect();
                // A tree of mates hanging from fixed parts: each body placed
                // from its parent alone (live 1763: the instance whose geometry
                // changed absorbs the change, the rest stay), and a stack's
                // small solves in place of one dense one.
                // (A loop it can't close body by body: its blocks, each loop solved on its own.)
                let tree = if dragged { None } else { tree_order(&problem, start, free) };
                let placed = tree.and_then(|order| place_tree(&problem, &mut local, &order, free, &anchors, scale)).or_else(|| {
                    local.clone_from(start);
                    if dragged { None } else { place_blocks(&problem, &mut local, free, &anchors, scale) }
                });
                let iterations = match placed {
                    Some(iterations) => iterations,
                    None => {
                        local.clone_from(start);
                        let iterations = levenberg_marquardt(&problem, &mut local, free, scale, dragged);
                        // (Not for mates that can't all hold: nothing moves then. Its eigendecompositions of a
                        // big group's Jacobian took most of infento-subs' 18 s solve.)
                        // Nor when no part moved more than 1e-6 of the scale: the least change can't differ by more
                        // (asm-infento-subs' open: a 1e-6 rad Parallel in live's saved poses, LM's 1e-7 m moves, and
                        // 12 rounds of a 114-part group's eigendecomposition, 11-15 s).
                        let moved = |k: usize, b: usize| {
                            let (s, c) = (bodies[b].pose, local[b]);
                            ((s.transform_point(anchors[k]) - c.transform_point(anchors[k])).length() / scale).max(log_rot(s.rotation * c.rotation.inverse()).length())
                        };
                        if !dragged && free.iter().enumerate().any(|(k, &b)| moved(k, b) > 1e-6) && group_conflict(&problem, start, &local, scale).is_empty() {
                            least_change(&problem, &mut local, free, scale, &anchors);
                        }
                        iterations
                    }
                };
                // Mates that can't all hold: nothing moves, the mates fought
                // over (and a copy's pattern) are in error.
                let conflict = if dragged { Vec::new() } else { group_conflict(&problem, start, &local, scale) };
                if !conflict.is_empty() {
                    return Some(((Vec::new(), iterations, conflict), free));
                }
                Some(((free.iter().map(|&b| (b, local[b])).collect(), iterations, Vec::new()), free))
            })
            .collect();
        for ((moved, iterations, failed), free) in solved {
            for (b, p) in moved {
                poses[b] = p;
            }
            result.iterations = result.iterations.max(iterations);
            if !failed.is_empty() {
                conflicts.extend(failed);
                conflict_bodies.extend_from_slice(free);
            }
        }
    }
    // The copies from their solved drivers.
    driven.place(mates, &mut poses, None);

    // Mate residuals only (exclude drag terms) decide convergence, and each
    // mate's status (one residual pass for both). Not wanted (`status`
    // false): a drag's first phase, whose result is set aside.
    if status {
        let status_scale = characteristic_length(&poses, mates).max(1e-3);
        let mut max_r = 0.0f64;
        let mut r = Vec::new();
        let mut memo = memo.map(|m| m.borrow_mut());
        for (i, m) in mates.iter().enumerate() {
            // (All under the bound ⇔ the largest under it and none NaN.)
            let (mr, nan) = match memo.as_mut() {
                Some(mm) => mm.max_residual(i, m, &poses, &mut r),
                None => residual_max(&poses, m, &mut r),
            };
            max_r = max_r.max(mr);
            result.mate_ok[i] = !nan && mr < 1e-5 * status_scale.max(1.0);
        }
        for rel in &started(&poses, mates, relations) {
            max_r = max_r.max(relation_residual(&poses, mates, rel).abs());
        }
        result.mate_unheld = vec![false; mates.len()];
        result.held_back.clone_from(&conflict_bodies);
        for &(i, unheld) in &conflicts {
            result.mate_ok[i] = false;
            result.mate_unheld[i] = unheld;
        }
        result.max_residual = if conflicts.is_empty() { max_r } else { f64::INFINITY };
        result.converged = result.max_residual < 1e-6 * scale.max(1.0);
    }

    // DOF analysis on each group's constraint Jacobian (without drag rows),
    // evaluated at the final poses: null space of JᵀJ via a symmetric
    // eigendecomposition.
    // Each group's analysis on its own (in parallel, merged in order).
    let analysed: Vec<(usize, Vec<(usize, usize)>)> = {
        use rayon::prelude::*;
        let poses = &poses;
        groups
            .par_iter()
            .filter(|_| dof)
            .map(|(free, terms)| {
                let mut nodrag = Problem { bodies, mates, relations, drags, driven, terms: terms.iter().copied().filter(|t| !matches!(t, Term::Drag(_) | Term::Stay(_))).collect(), scale };
                // The group's own length scale, so the analysis (and its cache key)
                // doesn't change when an instance far away is inserted or moved.
                nodrag.scale = group_length(&nodrag, poses);
                let n = free.len() * 6;
                if nodrag.terms.is_empty() {
                    return (n, free.iter().map(|&bi| (bi, 6)).collect());
                }
                let (key, ids) = dof_key(&nodrag, poses, free);
                if let Some((d, ranks)) = DOF_CACHE.get_or_init(Default::default).lock().ok().and_then(|c| c.get(&key).cloned()) {
                    return (d, free.iter().map(|&bi| (bi, ranks[ids[&bi]])).collect());
                }
                let mut base = Vec::new();
                residuals(&nodrag, poses, &mut base);
                let j = jacobian(&nodrag, poses, free, &base, nodrag.scale, eps);
                let jtj = j.transpose() * &j;
                let eig = jtj.symmetric_eigen();
                let maxv = eig.eigenvalues.iter().fold(0.0f64, |a, v| a.max(v.abs()));
                let tol = 1e-8 * maxv.max(1.0);
                let null: Vec<usize> = (0..n).filter(|&i| eig.eigenvalues[i].abs() <= tol).collect();
                let body_dof: Vec<(usize, usize)> = free
                    .iter()
                    .enumerate()
                    .map(|(k, &bi)| {
                        // Rank of the null space restricted to this body's 6 columns.
                        let mut m = DMatrix::<f64>::zeros(6, null.len());
                        for (c, &ni) in null.iter().enumerate() {
                            for r in 0..6 {
                                m[(r, c)] = eig.eigenvectors[(k * 6 + r, ni)];
                            }
                        }
                        let rank = if null.is_empty() { 0 } else { m.svd(false, false).singular_values.iter().filter(|s| **s > 1e-6).count() };
                        (bi, rank.min(6))
                    })
                    .collect();
                if let Ok(mut c) = DOF_CACHE.get_or_init(Default::default).lock() {
                    if c.len() > 4096 {
                        c.clear();
                    }
                    let mut ranks = vec![0; ids.len()];
                    for &(bi, r) in &body_dof {
                        ranks[ids[&bi]] = r;
                    }
                    c.insert(key, (null.len(), ranks));
                }
                (null.len(), body_dof)
            })
            .collect()
    };
    for (d, body_dof) in analysed {
        // A group in conflict shows no degrees of freedom (live 1764 (3), (4')).
        if body_dof.iter().any(|(bi, _)| conflict_bodies.contains(bi)) {
            continue;
        }
        result.dof += d;
        for (bi, r) in body_dof {
            result.body_dof[bi] = r;
        }
    }

    for (b, p) in bodies.iter_mut().zip(poses) {
        if !b.fixed {
            b.pose = p;
        }
    }
    result
}

/// DOF analyses of mate groups (degrees of freedom; each body's, by its
/// number in [`dof_key`]) by an exact key of what decides them: an evaluation after adding one mate
/// re-analyses only the groups it changed (200 pins in 20 stacks spent ~40 ms
/// of eigen-decompositions on every evaluation).
type DofCache = std::sync::Mutex<HashMap<u64, (usize, Vec<usize>)>>;
static DOF_CACHE: std::sync::OnceLock<DofCache> = std::sync::OnceLock::new();

/// Forget every cached DOF analysis (a process starting afresh: benches
/// timing a document's first open).
pub fn clear_dof_cache() {
    if let Ok(mut c) = DOF_CACHE.get_or_init(Default::default).lock() {
        c.clear();
    }
}

/// The group's terms (every field of their mates and relations), the poses
/// of the bodies they read and which are fixed, the free bodies, how their
/// copies follow and the scale, hashed exactly (`Debug` writes floats round-trip). Bodies are
/// numbered by first use in the terms, so the key survives a renumbering
/// (an instance inserted elsewhere); returns the key and each body's number.
fn dof_key(p: &Problem, poses: &[Frame], free: &[usize]) -> (u64, HashMap<usize, usize>) {
    use std::fmt::Write;
    use std::hash::{Hash, Hasher};
    let mut ids: HashMap<usize, usize> = HashMap::new();
    let number = |ids: &mut HashMap<usize, usize>, b: usize| {
        let n = ids.len();
        ids.entry(b).or_insert(n);
    };
    for &t in &p.terms {
        for b in term_bodies(p, t) {
            number(&mut ids, b);
        }
    }
    // A mated copy moves with its seed and axis, which may have no mate of their own.
    let mut followers = Vec::new();
    for &(b, i) in p.driven.order.iter().rev() {
        if ids.contains_key(&b) {
            mate_bodies(&p.mates[i]).for_each(|b| number(&mut ids, b));
            followers.push(i);
        }
    }
    free.iter().for_each(|&b| number(&mut ids, b));
    let canon = |m: &SolverMate| {
        let mut m = m.clone();
        m.a = ids[&m.a];
        m.b = ids[&m.b];
        for e in &mut m.extra {
            e.0 = ids[&e.0];
        }
        if let Some(f) = &mut m.follow {
            f.axis_body = ids[&f.axis_body];
        }
        m
    };
    let mut s = String::new();
    let _ = write!(s, "{:?}|", p.scale);
    for &t in &p.terms {
        match t {
            Term::Mate(i) => {
                let _ = write!(s, "M{:?}", canon(&p.mates[i]));
            }
            Term::Relation(i) => {
                let r = SolverRelation { mate_a: 0, mate_b: 0, ..p.relations[i].clone() };
                let _ = write!(s, "R{r:?}{:?}{:?}", canon(&p.mates[p.relations[i].mate_a]), canon(&p.mates[p.relations[i].mate_b]));
            }
            Term::Drag(_) | Term::Stay(_) => {}
        }
    }
    for i in followers {
        let _ = write!(s, "F{:?}", canon(&p.mates[i]));
    }
    let mut by_id: Vec<(usize, usize)> = ids.iter().map(|(&b, &n)| (n, b)).collect();
    by_id.sort_unstable();
    for (n, b) in by_id {
        let _ = write!(s, "B{n}{:?}{}{}", poses[b], p.bodies[b].fixed, free.contains(&b));
    }
    let mut h = std::collections::hash_map::DefaultHasher::new();
    s.hash(&mut h);
    (h.finish(), ids)
}

/// Damped Gauss-Newton on one group's terms over its free bodies' poses (in
/// place). Returns the iterations used.
fn levenberg_marquardt(problem: &Problem, poses: &mut Vec<Frame>, free: &[usize], scale: f64, dragged: bool) -> usize {
    let n = free.len() * 6;
    let eps = 1e-7;
    let mut r = Vec::new();
    residuals(problem, poses, &mut r);
    if n == 0 || r.is_empty() {
        return 0;
    }
    // Damping adds lambda·(1 + diag) per variable; along the mates' free
    // directions the only curvature is the drag term's (DRAG_WEIGHT² = 1e-4),
    // so a drag starts nearly undamped (else each step follows ~10 % of it).
    let mut lambda = if dragged { 1e-9 } else { 1e-3 };
    // A dragged group with a relation turns each body about its mates' connectors: about an origin 70 mm off its axis a
    // turn swings the origin along an arc, which its steps follow at a creep (a screw stopped at 152 of live's 400 deg, a
    // rack's slider 0.1 mm short: asm42-screw-typed, asm42-rack-drag-slider-reverse).
    let related = dragged && problem.terms.iter().any(|t| matches!(t, Term::Relation(_)));
    // (Its drivers' turns are counted on from step to step, so one solve can take them past half a turn.)
    let mut relations = if related { problem.relations.to_vec() } else { Vec::new() };
    let about: Vec<DVec3> = if related { free.iter().map(|&b| anchor(problem, b)).collect() } else { Vec::new() };
    let mut cost: f64 = r.iter().map(|v| v * v).sum();
    // The stay rows (last in a group's terms) aren't progress: stalling is
    // judged on the drag and mate rows alone.
    let stay_rows = 6 * problem.terms.iter().filter(|t| matches!(t, Term::Stay(_))).count();
    let core = |v: &[f64]| v[..v.len() - stay_rows].iter().map(|x| x * x).sum::<f64>();
    let mut iterations = 0;
    let mut r2 = Vec::new();
    // Mates that can't all hold creep toward their least-squares compromise for the whole budget (infento-subs: 79
    // steps of a 92-part group, 18 s): once five steps gain under 1 % above the bound a conflict is judged by
    // (`group_conflict`), it stops: that group ends in conflict, its poses unused.
    let bound = 1e-5 * scale.max(1.0);
    let mut history: Vec<f64> = Vec::new();
    for it in 0..100 {
        iterations = it + 1;
        if cost.sqrt() < 1e-10 {
            break;
        }
        relations.iter_mut().for_each(|r| count_on(r, problem.mates, poses));
        let counted = Problem { relations: if related { &relations } else { problem.relations }, terms: problem.terms.clone(), ..*problem };
        let problem = &counted;
        history.push(cost);
        if !dragged && history.len() > 5 && cost.sqrt() > bound && cost > 0.99 * history[history.len() - 6] {
            break;
        }
        let (jac, rows) = jacobian_rows(problem, poses, free, &about, &r, scale, eps);
        let (jtj, g) = normal_equations(&jac, &rows, &r);
        let mut improved = false;
        let mut stalled = false;
        for _ in 0..12 {
            let mut a = jtj.clone();
            for i in 0..n {
                a[(i, i)] += lambda * (1.0 + jtj[(i, i)]);
            }
            let factor = BlockCholesky::new(a);
            let solved = factor.as_ref().and_then(|f| f.solve(&(-&g)));
            let (Some(factor), Some(delta)) = (factor, solved) else {
                lambda *= 10.0;
                continue;
            };
            let step = |from: &[Frame], delta: &DVector<f64>| -> Vec<Frame> {
                let mut to = from.to_vec();
                for (k, &bi) in free.iter().enumerate() {
                    let mut d = [0.0; 6];
                    for j in 0..6 {
                        d[j] = delta[k * 6 + j] * if j < 3 { scale } else { 1.0 };
                    }
                    to[bi] = apply_delta_about(&from[bi], &d, about.get(k).copied().unwrap_or(DVec3::ZERO));
                }
                problem.driven.place(problem.mates, &mut to, None);
                to
            };
            let mut trial = step(poses, &delta);
            residuals(problem, &trial, &mut r2);
            let mut c2: f64 = r2.iter().map(|v| v * v).sum();
            // Following a drag, a step along curved mates leaves them by its square, which the soft drag term can't
            // pay for (the damping then shrinks every step to a creep): the same Jacobian's steps from the trial
            // take the mates back (a second-order correction: one more back substitution each, no new Jacobian).
            if dragged {
                let mut r3 = Vec::new();
                for _ in 0..4 {
                    let g2 = jt_mul(&jac, &rows, &r2);
                    let Some(d2) = factor.solve(&(-g2)) else { break };
                    let t2 = step(&trial, &d2);
                    residuals(problem, &t2, &mut r3);
                    let c3: f64 = r3.iter().map(|v| v * v).sum();
                    if c3 >= c2 {
                        break;
                    }
                    trial = t2;
                    std::mem::swap(&mut r2, &mut r3);
                    c2 = c3;
                }
            }
            if c2 < cost {
                // Following a drag, the soft target may be out of reach
                // (Gauss-Newton then converges only linearly): stop once a
                // step gains less than 1e-6 of the cost.
                let (c0, c1) = (core(&r), core(&r2));
                stalled = dragged && c0 - c1 < 1e-6 * c0;
                *poses = trial;
                std::mem::swap(&mut r, &mut r2);
                cost = c2;
                lambda = (lambda * 0.3).max(1e-12);
                improved = true;
                break;
            }
            lambda *= 10.0;
        }
        if !improved || stalled {
            break;
        }
    }
    iterations
}

/// Least change, exactly (live: Transform keeps the coordinates the mates
/// leave free; api benchmark F9: a Planar-mated part moved to [30, 5, 40] mm
/// ends at exactly [30, 5, 12]; oracle_asm M2: a part turning on a Revolute
/// keeps its start turn while the part under it is fastened back from 30°).
/// Levenberg-Marquardt's damped path drifts along the free directions; from
/// its solution, Gauss-Newton steps `δ = N Nᵀ Δ − J⁺ r`: along the mates'
/// free directions `N` (the null space of the Jacobian) back toward the start
/// poses `Δ`, and the minimum-norm correction of what's left of the mate
/// rows. A body with no free direction isn't pulled at all (its pull back to
/// a far start would leak into the others' free directions through the
/// finite-difference Jacobian). Kept only when the mates hold as well as
/// before.
fn least_change(problem: &Problem, poses: &mut [Frame], free: &[usize], scale: f64, anchors: &[DVec3]) {
    least_change_by(problem, poses, free, scale, anchors, free.len() <= DENSE_BODIES);
}

fn least_change_by(problem: &Problem, poses: &mut [Frame], free: &[usize], scale: f64, anchors: &[DVec3], dense: bool) {
    let n = free.len() * 6;
    let mut r = Vec::new();
    residuals(problem, poses, &mut r);
    let cost = |r: &[f64]| r.iter().map(|v| v * v).sum::<f64>().sqrt();
    let before = cost(&r).max(1e-10);
    let mut trial = poses.to_vec();
    let mut last = f64::INFINITY;
    let mut last_proj = f64::INFINITY;
    // About 10× closer each step (oracle R1: 0.1 rad → 2e-8 after 6); the
    // fine difference step keeps the null space exact enough to go on.
    for _ in 0..12 {
        if !dense {
            let Some(step) = least_change_step(problem, &trial, free, scale, anchors, &r) else { break };
            // The mates hold and the last round brought it no closer: the rest is the finite differences' noise.
            if cost(&r) < 1e-10 && step.pull > 0.5 * last_proj {
                break;
            }
            last_proj = step.pull;
            for (k, &bi) in free.iter().enumerate() {
                trial[bi] = apply_delta(&trial[bi], &step.delta.as_slice()[k * 6..k * 6 + 6]);
            }
            problem.driven.place(problem.mates, &mut trial, None);
            residuals(problem, &trial, &mut r);
            continue;
        }
        let jac = jacobian(problem, &trial, free, &r, scale, 1e-9);
        let eig = (jac.transpose() * &jac).symmetric_eigen();
        let maxv = eig.eigenvalues.iter().fold(0.0f64, |a, v| a.max(v.abs()));
        let null: Vec<usize> = (0..n).filter(|&i| eig.eigenvalues[i].abs() <= 1e-8 * maxv.max(1.0)).collect();
        let mut basis = DMatrix::<f64>::from_fn(n, null.len(), |row, c| eig.eigenvectors[(row, null[c])]);
        // The change is measured at each body's mate connectors (their mean),
        // not at its part origin (oracle_asm R1: a pin on a Revolute keeps
        // its turn, where pulling its far part origin back turned it −6°):
        // in coordinates (anchor move, turn), anchor move = t + w × lever.
        let levers: Vec<DVec3> = free.iter().zip(anchors).map(|(&bi, a)| trial[bi].rotation * *a / scale).collect();
        let to_anchor = |v: &mut DMatrix<f64>, sign: f64| {
            for (k, l) in levers.iter().enumerate() {
                for c in 0..v.ncols() {
                    let w = DVec3::new(v[(k * 6 + 3, c)], v[(k * 6 + 4, c)], v[(k * 6 + 5, c)]);
                    let m = w.cross(*l) * sign;
                    for j in 0..3 {
                        v[(k * 6 + j, c)] += m[j];
                    }
                }
            }
        };
        to_anchor(&mut basis, 1.0);
        let basis = if null.is_empty() { basis } else { basis.qr().q().columns(0, null.len()).into_owned() };
        let mut back = DMatrix::<f64>::zeros(n, 1);
        for (k, &bi) in free.iter().enumerate() {
            if (0..6).all(|j| (0..null.len()).all(|c| basis[(k * 6 + j, c)].abs() < 1e-6)) {
                continue;
            }
            let (s, c) = (problem.bodies[bi].pose, trial[bi]);
            let a = anchors[k];
            let t = (s.transform_point(a) - c.transform_point(a)) / scale;
            let w = log_rot(s.rotation * c.rotation.inverse());
            for (j, v) in [t.x, t.y, t.z, w.x, w.y, w.z].into_iter().enumerate() {
                back[(k * 6 + j, 0)] = v;
            }
        }
        let proj = basis.transpose() * &back;
        // What's left along the free directions is the null basis's tilt
        // (finite differences) leaking the pull-back's mated part: ~1e-8 of
        // it. Below that, with the mates held, the rounds only chase that
        // (a1000 regenerate: 11 of 12 rounds at ×0.66 each, 1e-8 → 5e-10). Nor below that noise itself, 1e-8 of the
        // scale, once the mates hold or stop getting closer (asm-clamp-pattern: 24 parts chasing 2e-8, a tree's part a
        // residual it can't take, all 12 rounds of every solve).
        let now = cost(&r);
        if (proj.norm() < 1e-8 * back.norm() || proj.norm() < 1e-8) && (r.iter().all(|v| v.abs() < 1e-12) || now >= last) {
            break;
        }
        last = now;
        let mut along = &basis * proj;
        to_anchor(&mut along, -1.0);
        let along = DVector::from_column_slice(along.as_slice());
        // The correction −J⁺r, through the same eigendecomposition (JᵀJ's eigenvalues are J's singular values
        // squared; an SVD of its own took two thirds of each round). It inverts no direction the null space above
        // takes for free (σ ≤ 1e-4 σmax): a 1e-8 residual read along a free turn undid it by 23° and the rounds
        // diverged (live asm batch 3 f52: a pin on a Revolute keeps its turn).
        let jtr = jac.transpose() * DVector::from_column_slice(&r);
        let mut fix = DVector::<f64>::zeros(n);
        for (i, &l) in eig.eigenvalues.iter().enumerate() {
            if l > 1e-8 * maxv {
                let v = eig.eigenvectors.column(i);
                fix -= v * (v.dot(&jtr) / l);
            }
        }
        let delta = along + fix;
        for (k, &bi) in free.iter().enumerate() {
            let d: Vec<f64> = (0..6).map(|j| delta[k * 6 + j] * if j < 3 { scale } else { 1.0 }).collect();
            trial[bi] = apply_delta(&trial[bi], &d);
        }
        problem.driven.place(problem.mates, &mut trial, None);
        residuals(problem, &trial, &mut r);
        // The finite-difference Jacobian's noise floor: rounds after the
        // first move ~1e-13 back and forth (200-instance bench: 4–12 rounds
        // of those, two thirds of every evaluation's solve).
        if delta.amax() < 1e-12 {
            break;
        }
    }
    // A body whose mates leave it free to turn about its anchor (a Ball): its start turn exactly, the anchor where the
    // rounds put it, when the mates hold as well (live fuzz f5: the rounds' finite differences left the pin ~2e-6 rad
    // off its turn, live keeps it).
    for (k, &bi) in free.iter().enumerate() {
        let (s, c) = (problem.bodies[bi].pose, trial[bi]);
        if s.rotation == c.rotation {
            continue;
        }
        let a = anchors[k];
        let kept = Frame { rotation: s.rotation, origin: c.transform_point(a) - s.rotation * a };
        let mut turned = trial.clone();
        turned[bi] = kept;
        problem.driven.place(problem.mates, &mut turned, None);
        let mut rt = Vec::new();
        residuals(problem, &turned, &mut rt);
        if cost(&rt) <= cost(&r).max(1e-12) {
            trial = turned;
            r = rt;
        }
    }
    if cost(&r) <= before {
        poses.copy_from_slice(&trial);
    }
}

/// Free bodies up to which [`least_change`] takes its null space from a dense eigendecomposition: that grows with the cube
/// of their number (0.1 s a round at 92, twelve rounds a solve, four solves a pointer move: 5 s).
const DENSE_BODIES: usize = 8;

struct LeastChangeStep {
    /// The bodies' moves (as [`apply_delta`] takes them, translations in metres).
    delta: DVector<f64>,
    /// How far they go along the mates' free directions (over the scale).
    pull: f64,
}

/// [`least_change`]'s step for a long linkage: δ = Δ − J⁺(JΔ + r), the same step without the null space, J⁺ through the
/// block factor of JᵀJ + μ (refined: each pass leaves μ/σ² of what the last one left). None when it can't be factored.
fn least_change_step(problem: &Problem, poses: &[Frame], free: &[usize], scale: f64, anchors: &[DVec3], r: &[f64]) -> Option<LeastChangeStep> {
    let (mut jac, rows) = jacobian_rows(problem, poses, free, &[], r, scale, 1e-9);
    let levers: Vec<DVec3> = free.iter().zip(anchors).map(|(&bi, a)| poses[bi].rotation * *a / scale).collect();
    let mut back = DVector::<f64>::zeros(free.len() * 6);
    for (k, &bi) in free.iter().enumerate() {
        // Columns in (anchor move, turn): a turn alone keeps the anchor.
        for j in 0..3 {
            let m = DVec3::AXES[j].cross(levers[k]);
            for &(at, len) in &rows[k] {
                for i in at..at + len {
                    let moved: f64 = (0..3).map(|c| jac[(i, k * 6 + c)] * m[c]).sum();
                    jac[(i, k * 6 + 3 + j)] -= moved;
                }
            }
        }
        let (s, c) = (problem.bodies[bi].pose, poses[bi]);
        let t = (s.transform_point(anchors[k]) - c.transform_point(anchors[k])) / scale;
        let w = log_rot(s.rotation * c.rotation.inverse());
        back.as_mut_slice()[k * 6..k * 6 + 6].copy_from_slice(&[t.x, t.y, t.z, w.x, w.y, w.z]);
    }
    let times = |v: &DVector<f64>| -> Vec<f64> {
        let mut out = vec![0.0; r.len()];
        for (k, spans) in rows.iter().enumerate() {
            for c in k * 6..k * 6 + 6 {
                for &(at, len) in spans {
                    for i in at..at + len {
                        out[i] += jac[(i, c)] * v[c];
                    }
                }
            }
        }
        out
    };
    let (mut a, _) = normal_equations(&jac, &rows, r);
    let mu = 1e-10 * a.diagonal().max().max(1.0);
    for i in 0..a.nrows() {
        a[(i, i)] += mu;
    }
    let factor = BlockCholesky::new(a)?;
    // J⁺v, least squares.
    let solve = |v: &[f64]| -> Option<DVector<f64>> {
        let mut x = DVector::<f64>::zeros(back.len());
        for _ in 0..3 {
            let left: Vec<f64> = v.iter().zip(times(&x)).map(|(v, w)| v - w).collect();
            x += factor.solve(&jt_mul(&jac, &rows, &left))?;
        }
        Some(x)
    };
    let along = &back - solve(&times(&back))?;
    let mut delta = &along - solve(r)?;
    for (k, l) in levers.iter().enumerate() {
        let m = DVec3::new(delta[k * 6 + 3], delta[k * 6 + 4], delta[k * 6 + 5]).cross(*l);
        for j in 0..3 {
            delta[k * 6 + j] = (delta[k * 6 + j] - m[j]) * scale;
        }
    }
    Some(LeastChangeStep { delta, pull: along.norm() })
}

/// Body-local point where [`least_change`] measures `body`'s move: the mean
/// origin of its connectors in the problem's mates (the part origin when it
/// has none).
fn anchor(p: &Problem, body: usize) -> DVec3 {
    let (mut sum, mut n) = (DVec3::ZERO, 0.0);
    let mut add = |m: &SolverMate| {
        for (b, f) in [(m.a, &m.a_local), (m.b, &m.b_local)].into_iter().chain(m.extra.iter().map(|(b, f)| (*b, f))) {
            if b == body {
                sum += f.origin;
                n += 1.0;
            }
        }
    };
    for &t in &p.terms {
        match t {
            Term::Mate(i) => add(&p.mates[i]),
            Term::Relation(i) => {
                add(&p.mates[p.relations[i].mate_a]);
                add(&p.mates[p.relations[i].mate_b]);
            }
            Term::Drag(_) | Term::Stay(_) => {}
        }
    }
    if n > 0.0 { sum / n } else { DVec3::ZERO }
}


/// [`characteristic_length`] of one group: the poses of the bodies its terms
/// read and the frames of its mates.
fn group_length(p: &Problem, poses: &[Frame]) -> f64 {
    let mut m: f64 = 0.0;
    let mut mate = |mt: &SolverMate| {
        for b in mate_bodies(mt) {
            m = m.max(poses[b].origin.length());
        }
        m = m.max(mt.a_local.origin.length()).max(mt.b_local.origin.length());
        for (_, f) in &mt.extra {
            m = m.max(f.origin.length());
        }
    };
    for &t in &p.terms {
        match t {
            Term::Mate(i) => mate(&p.mates[i]),
            Term::Relation(i) => {
                mate(&p.mates[p.relations[i].mate_a]);
                mate(&p.mates[p.relations[i].mate_b]);
            }
            Term::Drag(_) | Term::Stay(_) => {}
        }
    }
    m.max(0.01)
}

fn characteristic_length(poses: &[Frame], mates: &[SolverMate]) -> f64 {
    let mut m: f64 = 0.0;
    for p in poses {
        m = m.max(p.origin.length());
    }
    for mt in mates {
        m = m.max(mt.a_local.origin.length()).max(mt.b_local.origin.length());
        for (_, f) in &mt.extra {
            m = m.max(f.origin.length());
        }
    }
    m.max(0.01)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(origin: DVec3, fixed: bool) -> SolverBody {
        SolverBody { pose: Frame::new(origin, DQuat::IDENTITY), fixed }
    }

    fn mate(kind: MateType, a: usize, la: Frame, b: usize, lb: Frame) -> SolverMate {
        SolverMate::new(kind, a, la, b, lb)
    }

    /// Where live's drags of a turned part end against the limits (hm1225-asm-planar-limits t1 s46–s82, both 0..10 mm;
    /// hm1225-asm-pinslot-limits2 t1 s34, X 0..10 mm): X and Y, and the slot, run along the second part's axes. A mate
    /// of an older file measures them along the first's. Either way a lock at the values holds the part where it is.
    #[test]
    fn x_and_y_run_along_the_second_parts_axes_as_the_first_turns() {
        let at = |c: f64, s: f64, x: f64, y: f64, z: f64| {
            // The first part upside down: [c s 0; s -c 0; 0 0 -1].
            let r = glam::DMat3::from_cols(DVec3::new(c, s, 0.0), DVec3::new(s, -c, 0.0), DVec3::NEG_Z);
            Frame::new(DVec3::new(x, y, z) * 1e-3, DQuat::from_mat3(&r).normalize())
        };
        let on = |x: f64, y: f64, z: f64| Frame::new(DVec3::new(x, y, z) * 1e-3, DQuat::IDENTITY);
        let planar = mate(MateType::Planar, 0, on(70.0, 10.0, 10.0), 1, on(20.0, 20.0, 20.0));
        let slot = mate(MateType::PinSlot, 0, on(60.0, 0.0, 30.0), 1, on(0.0, 0.0, 20.0));
        let cases = [
            (&planar, at(0.616, -0.788, -5.233, 81.307, 30.0), [10.0, 0.0]),
            (&planar, at(0.854, 0.52, -44.981, -17.882, 30.0), [0.0, 10.0]),
            (&planar, at(-1.0, -0.026, 95.116, 1.97, 30.0), [4.9, 9.9]),
            (&planar, at(-0.995, -0.102, 91.316, 17.187, 30.0), [0.6, 0.0]),
            (&planar, at(0.148, 0.989, 9.743, -57.747, 30.0), [10.0, 10.0]),
            (&slot, at(0.288, 0.958, -7.257, -57.465, 50.0), [10.0, 0.0]),
        ];
        for (n, (m, pose, want)) in cases.into_iter().enumerate() {
            let bodies = [pose, Frame::default()];
            let v = mate_values(&bodies, m);
            assert!((v[1] * 1e3 - want[0]).abs() < 0.1 && (v[2] * 1e3 - want[1]).abs() < 0.1, "case {n}: {} {} for {want:?}", v[1] * 1e3, v[2] * 1e3);
            let older = SolverMate { xy_on_second: false, ..m.clone() };
            let (sin, cos) = v[0].sin_cos();
            let o = mate_values(&bodies, &older);
            assert!((cos * o[1] - sin * o[2] - v[1]).abs() < 1e-12 && (sin * o[1] + cos * o[2] - v[2]).abs() < 1e-12, "case {n}: an older file's {o:?} for {v:?}");
            for mut held in [m.clone(), older] {
                let values = mate_values(&bodies, &held);
                fasten_at(&mut held, values);
                let mut off = Vec::new();
                mate_residuals(&bodies, &held, &mut off);
                assert!(off.iter().all(|e| e.abs() < 1e-3), "case {n}: held at its values it moves by {off:?}");
            }
        }
        let mut off = Vec::new();
        mate_residuals(&[at(0.288, 0.958, -7.257, -57.465, 50.0), Frame::default()], &slot, &mut off);
        assert!(off.iter().all(|e| e.abs() < 1e-4), "the pin is on the slot: {off:?}");
    }

    #[test]
    fn fastened_stacks_blocks_face_to_face() {
        // Block A fixed; top face connector at z=0.01 (normal +Z).
        // Block B: bottom face connector at its local z=0 with normal -Z.
        let mut bodies = vec![body(DVec3::ZERO, true), body(DVec3::new(0.05, 0.03, -0.02), false)];
        let la = Frame::from_axes(DVec3::new(0.0, 0.0, 0.01), DVec3::Z, DVec3::X);
        let lb = Frame::from_axes(DVec3::ZERO, DVec3::NEG_Z, DVec3::X);
        let mates = vec![mate(MateType::Fastened, 0, la, 1, lb)];
        let r = solve(&mut bodies, &mates, &[], &[]);
        assert!(r.converged, "{r:?}");
        let p = bodies[1].pose;
        assert!((p.origin - DVec3::new(0.0, 0.0, 0.01)).length() < 1e-7, "{:?}", p.origin);
        // B keeps its orientation (bottom face down).
        assert!((p.z() - DVec3::Z).length() < 1e-6);
        assert_eq!(r.dof, 0);
    }

    /// A conflict's mates are those on its loop: ground-B-C-ground is one block, the mate hanging D off C another, and
    /// D-E twice (a loop of its own) a third; the two fixed parts are one node.
    #[test]
    fn term_blocks_split_loops_from_what_hangs_off_them() {
        let bodies: Vec<SolverBody> = [true, false, false, false, false, true].iter().map(|&f| body(DVec3::ZERO, f)).collect();
        let m = |a: usize, b: usize| mate(MateType::Fastened, a, Frame::default(), b, Frame::default());
        let mates = vec![m(0, 1), m(1, 2), m(2, 5), m(2, 3), m(3, 4), m(3, 4)];
        let driven = Driven::new(&bodies, &mates);
        let p = Problem { bodies: &bodies, mates: &mates, relations: &[], drags: &[], driven: &driven, terms: (0..mates.len()).map(Term::Mate).collect(), scale: 1.0 };
        let b = term_blocks(&p);
        assert!(b.iter().all(|x| x.len() == 1), "{b:?}");
        assert!(b[0] == b[1] && b[1] == b[2], "{b:?}");
        assert!(b[3] != b[0] && b[4] == b[5] && b[4] != b[3] && b[4] != b[0], "{b:?}");
    }

    /// Live 1763: along a mate chain the instance whose geometry changed
    /// absorbs the change. Base fixed, P Planar on it, C Fastened on P, D
    /// Fastened on C; C's part moved 10 mm in +X in its own coordinates (its
    /// connectors with it): only C's transform changes (−10 mm), P (free to
    /// slide on its Planar) and D stay where they were.
    #[test]
    fn a_regenerate_moves_only_the_changed_instance_along_a_chain() {
        let up = |o: DVec3| Frame::from_axes(o, DVec3::Z, DVec3::X);
        let down = |o: DVec3| Frame::from_axes(o, DVec3::NEG_Z, DVec3::X);
        let start = [DVec3::ZERO, DVec3::new(0.0, 0.0, 0.01), DVec3::new(0.0, 0.0, 0.02), DVec3::new(0.0, 0.0, 0.03)];
        let mut bodies: Vec<SolverBody> = start.iter().enumerate().map(|(i, o)| body(*o, i == 0)).collect();
        let c = DVec3::new(0.01, 0.0, 0.0);
        let mates = vec![
            mate(MateType::Planar, 0, up(DVec3::new(0.03, 0.03, 0.01)), 1, down(DVec3::new(0.01, 0.01, 0.0))),
            mate(MateType::Fastened, 1, up(DVec3::new(0.01, 0.01, 0.01)), 2, down(DVec3::new(0.01, 0.01, 0.0) + c)),
            mate(MateType::Fastened, 2, up(DVec3::new(0.01, 0.01, 0.01) + c), 3, down(DVec3::new(0.01, 0.01, 0.0))),
        ];
        let r = solve(&mut bodies, &mates, &[], &[]);
        assert!(r.converged, "{r:?}");
        let want = [start[0], start[1], start[2] - c, start[3]];
        for (b, w) in bodies.iter().zip(want) {
            assert!((b.pose.origin - w).length() < 1e-9 && b.pose.rotation.angle_between(DQuat::IDENTITY) < 1e-9, "{:?} vs {w:?}", b.pose);
        }
    }

    /// Live 1768: the same chain with P's geometry changed instead. P's
    /// sketch +10 mm in X keeps its Planar satisfied, so P stays and C and D
    /// follow its moved top +10 mm; P 5 mm taller lifts C and D 5 mm.
    #[test]
    fn a_parents_geometry_change_carries_the_chain_above_it() {
        let up = |o: DVec3| Frame::from_axes(o, DVec3::Z, DVec3::X);
        let down = |o: DVec3| Frame::from_axes(o, DVec3::NEG_Z, DVec3::X);
        let start = [DVec3::ZERO, DVec3::new(0.0, 0.0, 0.01), DVec3::new(0.0, 0.0, 0.02), DVec3::new(0.0, 0.0, 0.03)];
        for (bottom, top) in [(DVec3::new(0.01, 0.0, 0.0), DVec3::new(0.01, 0.0, 0.0)), (DVec3::ZERO, DVec3::new(0.0, 0.0, 0.005))] {
            let mut bodies: Vec<SolverBody> = start.iter().enumerate().map(|(i, o)| body(*o, i == 0)).collect();
            let mates = vec![
                mate(MateType::Planar, 0, up(DVec3::new(0.03, 0.03, 0.01)), 1, down(DVec3::new(0.01, 0.01, 0.0) + bottom)),
                mate(MateType::Fastened, 1, up(DVec3::new(0.01, 0.01, 0.01) + top), 2, down(DVec3::new(0.01, 0.01, 0.0))),
                mate(MateType::Fastened, 2, up(DVec3::new(0.01, 0.01, 0.01)), 3, down(DVec3::new(0.01, 0.01, 0.0))),
            ];
            let r = solve(&mut bodies, &mates, &[], &[]);
            assert!(r.converged, "{r:?}");
            let want = [start[0], start[1], start[2] + top, start[3] + top];
            for (b, w) in bodies.iter().zip(want) {
                assert!((b.pose.origin - w).length() < 1e-9 && b.pose.rotation.angle_between(DQuat::IDENTITY) < 1e-9, "{top:?}: {:?} vs {w:?}", b.pose);
            }
        }
    }

    /// Fuzz f11 / f8 / f19: an axial mate whose connectors start exactly
    /// perpendicular ends aligned as the mate says, not reversed (the
    /// residual is flat both ways there), with no conflict.
    #[test]
    fn a_perpendicular_start_ends_aligned() {
        for kind in [MateType::Parallel, MateType::Revolute, MateType::Planar, MateType::Cylindrical] {
            for flip in [false, true] {
                let mut bodies = vec![body(DVec3::ZERO, true), body(DVec3::new(0.05, 0.02, 0.01), false)];
                let la = Frame::from_axes(DVec3::new(0.0, 0.01, 0.005), DVec3::X, DVec3::Y);
                let lb = Frame::from_axes(DVec3::new(0.04, 0.02, 0.01), DVec3::Z, DVec3::X);
                let mut m = mate(kind, 0, la, 1, lb);
                m.flip_primary = flip;
                let mates = vec![m];
                let r = solve(&mut bodies, &mates, &[], &[]);
                let poses: Vec<Frame> = bodies.iter().map(|b| b.pose).collect();
                assert!(r.converged && r.mate_ok[0], "{kind:?} flip {flip}: {r:?}");
                assert!(!axis_disagrees(&poses, &mates[0]), "{kind:?} flip {flip}: reversed");
            }
        }
    }

    #[test]
    fn revolute_leaves_one_dof() {
        let mut bodies = vec![body(DVec3::ZERO, true), body(DVec3::new(0.01, 0.0, 0.0), false)];
        let la = Frame::from_axes(DVec3::ZERO, DVec3::Z, DVec3::X);
        let lb = Frame::from_axes(DVec3::ZERO, DVec3::NEG_Z, DVec3::X);
        let mates = vec![mate(MateType::Revolute, 0, la, 1, lb)];
        let r = solve(&mut bodies, &mates, &[], &[]);
        assert!(r.converged);
        assert_eq!(r.dof, 1);
        assert_eq!(r.body_dof[1], 1);
    }

    #[test]
    fn slider_with_drag_moves_along_axis_only() {
        let mut bodies = vec![body(DVec3::ZERO, true), body(DVec3::ZERO, false)];
        let la = Frame::from_axes(DVec3::ZERO, DVec3::Z, DVec3::X);
        let lb = Frame::from_axes(DVec3::ZERO, DVec3::NEG_Z, DVec3::X);
        let mates = vec![mate(MateType::Slider, 0, la, 1, lb)];
        let drags = vec![DragTarget { body: 1, local_point: DVec3::ZERO, target: DVec3::new(0.02, 0.0, 0.05), along: None }];
        let r = solve(&mut bodies, &mates, &[], &drags);
        assert!(r.converged);
        let o = bodies[1].pose.origin;
        assert!(o.x.abs() < 1e-6 && o.y.abs() < 1e-6, "{o:?}");
        assert!((o.z - 0.05).abs() < 1e-3, "{o:?}");
    }

    /// Live asm/feel-1117 d2, nothing fixed: Part 3 Fastened to Part 1, Part 2 on a Slider along Y on Part 1. Dragging
    /// Part 2 by (9.1, 7.7, 3.6) mm slides it 7.7 along Y and carries Parts 1 and 3 (9.1, 0, 3.6); dragging Part 3 by
    /// (−9.2, −9.2, −5.8) carries Part 1 the whole way and Part 2 all but the slide's Y. Nothing turns.
    #[test]
    fn a_drag_with_nothing_fixed_moves_the_mated_group_without_turning() {
        let mm = 1e-3;
        let setup = || {
            let bodies = vec![body(DVec3::ZERO, false), body(DVec3::new(0.0, 10.0 * mm, 0.0), false), body(DVec3::new(30.0 * mm, 0.0, 10.0 * mm), false)];
            let along_y = Frame::from_axes(DVec3::ZERO, DVec3::Y, DVec3::X);
            let mates = vec![
                mate(MateType::Fastened, 2, Frame::from_axes(DVec3::ZERO, DVec3::NEG_Z, DVec3::X), 0, Frame::from_axes(DVec3::new(30.0 * mm, 0.0, 10.0 * mm), DVec3::Z, DVec3::X)),
                mate(MateType::Slider, 1, along_y, 0, along_y),
            ];
            (bodies, mates)
        };
        for (dragged, by, moves) in [
            (1, DVec3::new(9.1, 7.7, 3.6), [DVec3::new(9.1, 0.0, 3.6), DVec3::new(9.1, 7.7, 3.6), DVec3::new(9.1, 0.0, 3.6)]),
            (2, DVec3::new(-9.2, -9.2, -5.8), [DVec3::new(-9.2, -9.2, -5.8), DVec3::new(-9.2, 0.0, -5.8), DVec3::new(-9.2, -9.2, -5.8)]),
        ] {
            let (mut bodies, mates) = setup();
            assert!(solve(&mut bodies, &mates, &[], &[]).converged);
            let before: Vec<Frame> = bodies.iter().map(|b| b.pose).collect();
            let lp = DVec3::new(1.0, 2.0, 3.0) * mm;
            let drags = vec![DragTarget { body: dragged, local_point: lp, target: before[dragged].transform_point(lp) + by * mm, along: None }];
            assert!(solve_with(&mut bodies, &mates, &[], &drags, false).converged);
            for (i, m) in moves.iter().enumerate() {
                let moved = bodies[i].pose.origin - before[i].origin;
                assert!((moved - *m * mm).length() < 1e-6, "drag of {dragged}: body {i} moved {:?} mm, live {m:?}", moved / mm);
                assert!(bodies[i].pose.rotation.angle_between(before[i].rotation) < 1e-9, "drag of {dragged}: body {i} turned");
            }
        }
    }

    /// Live never turns a part that a move alone takes to the pointer: hm1224-asm-ctrlbox2 s23 (Parallel, gripped 61 mm
    /// off its connector; both takes the same), drag16-asm-planar. A Revolute part still turns.
    #[test]
    fn a_drag_a_move_can_follow_turns_nothing() {
        let mm = 1e-3;
        let up = Frame::from_axes(DVec3::ZERO, DVec3::Z, DVec3::X);
        let grip = DVec3::new(61.0, 1.0, 30.0) * mm;
        let view = DVec3::new(-0.433013, 0.75, -0.5);
        for (kind, by, along) in [
            (MateType::Parallel, DVec3::new(46.96, 22.70, -6.62), Some(view)),
            (MateType::Parallel, DVec3::new(46.96, 22.70, -6.62), None),
            (MateType::Planar, DVec3::new(30.0, 12.0, 0.0), Some(view)),
            (MateType::Planar, DVec3::new(30.0, 12.0, 0.0), None),
        ] {
            let mut bodies = vec![body(DVec3::ZERO, true), body(DVec3::ZERO, false)];
            let mates = vec![mate(kind, 1, up, 0, up)];
            assert!(solve(&mut bodies, &mates, &[], &[]).converged);
            let before = bodies[1].pose;
            let drags = vec![DragTarget { body: 1, local_point: grip, target: before.transform_point(grip) + by * mm, along }];
            assert!(solve_with(&mut bodies, &mates, &[], &drags, false).converged);
            let turned = bodies[1].pose.rotation.angle_between(before.rotation);
            assert!(turned < 1e-7, "{kind:?} {along:?}: turned {turned} rad");
            let off = drags[0].miss(bodies[1].pose.transform_point(grip)).length();
            assert!(off < 1e-6, "{kind:?} {along:?}: {off} m off the pointer");
            let moved = (bodies[1].pose.origin - before.origin) / mm;
            assert!((moved - by).length() < 0.05, "{kind:?} {along:?}: moved {moved:?} mm, live {by:?}");
        }
        let mut bodies = vec![body(DVec3::ZERO, true), body(DVec3::ZERO, false)];
        let mates = vec![mate(MateType::Revolute, 1, up, 0, up)];
        let drags = vec![DragTarget { body: 1, local_point: grip, target: grip + DVec3::new(0.0, 20.0, 0.0) * mm, along: None }];
        assert!(solve_with(&mut bodies, &mates, &[], &drags, false).converged);
        assert!(bodies[1].pose.rotation.angle_between(glam::DQuat::IDENTITY) > 0.2, "a Revolute part turns");
    }

    /// Live asm42-linear-pattern-drag s29, s37: a linear pattern's copy or its unmated seed dragged moves both, turning
    /// neither.
    #[test]
    fn a_patterns_copy_or_seed_dragged_turns_nothing() {
        let mm = 1e-3;
        let view = DVec3::new(-0.433013, 0.75, -0.5);
        let step = DVec3::new(30.0, 0.0, 0.0) * mm;
        let by = DVec3::new(5.758, 5.568, 3.365) * mm;
        let along_x = Follow { axis_body: 0, axis_local: Frame::default(), xform: FollowXform::Rigid(Frame::new(step, glam::DQuat::IDENTITY)) };
        for (dragged, grip) in [(2, DVec3::new(70.0, 10.0, 10.0) * mm), (1, DVec3::new(80.0, 10.0, 5.0) * mm)] {
            let mut bodies = vec![body(DVec3::ZERO, true), body(DVec3::ZERO, false), body(step, false)];
            let mates = vec![SolverMate { follow: Some(along_x), ..mate(MateType::Fastened, 1, Frame::default(), 2, Frame::default()) }];
            let target = bodies[dragged].pose.transform_point(grip) + by;
            assert!(solve_with(&mut bodies, &mates, &[], &[DragTarget { body: dragged, local_point: grip, target, along: Some(view) }], false).converged);
            for (b, from) in [(1, DVec3::ZERO), (2, step)] {
                let turned = bodies[b].pose.rotation.angle_between(glam::DQuat::IDENTITY);
                assert!(turned < 1e-7, "{dragged} dragged: {b} turned {turned} rad");
                let off = (bodies[b].pose.origin - from - by).cross(view).length() / mm;
                assert!(off < 0.01, "{dragged} dragged: {b} is {off} mm off live's place");
            }
        }
    }

    /// A loose part Fastened to a pattern's copy, either of them or the seed dragged by a corner: all of them move, none
    /// turns (as a pair without a pattern).
    #[test]
    fn a_part_on_a_mated_copy_dragged_turns_nothing() {
        let step = DVec3::new(0.03, 0.0, 0.0);
        let up = Frame::from_axes(DVec3::new(0.01, 0.01, 0.02), DVec3::Z, DVec3::X);
        let under = Frame::from_axes(DVec3::new(0.01, 0.01, 0.0), DVec3::NEG_Z, DVec3::X);
        for xform in [Frame::new(step, glam::DQuat::IDENTITY), Frame::new(DVec3::ZERO, glam::DQuat::from_rotation_z(0.7))] {
            let follow = Follow { axis_body: 0, axis_local: Frame::default(), xform: FollowXform::Rigid(xform) };
            for dragged in [1, 2, 3] {
                let seed = Frame { origin: DVec3::Y * 0.1, ..Frame::default() };
                let copy = follow.expected(&[Frame::default()], &seed);
                let on_top = copy.mul(&up).mul(&Frame::new(DVec3::ZERO, base_rotation(false, 0))).mul(&under.inverse());
                let mut bodies = vec![body(DVec3::ZERO, true), body(seed.origin, false), SolverBody { pose: copy, fixed: false }, SolverBody { pose: on_top, fixed: false }];
                let mates = [SolverMate { follow: Some(follow), ..mate(MateType::Fastened, 1, Frame::default(), 2, Frame::default()) }, mate(MateType::Fastened, 2, up, 3, under)];
                solve(&mut bodies, &mates, &[], &[]);
                let before = bodies.clone();
                let corner = DVec3::new(0.02, 0.02, 0.02);
                let target = bodies[dragged].pose.transform_point(corner) + DVec3::new(0.01, 0.02, 0.005);
                let r = solve(&mut bodies, &mates, &[], &[DragTarget { body: dragged, local_point: corner, target, along: None }]);
                assert!(r.converged && (bodies[dragged].pose.transform_point(corner) - target).length() < 1e-7, "{dragged}");
                for (b, (now, was)) in bodies.iter().zip(&before).enumerate() {
                    assert!(now.pose.rotation.angle_between(was.pose.rotation) < 1e-9, "{b} turned as {dragged} was dragged, {xform:?}");
                }
            }
        }
    }

    /// A mate on a pattern's copy whose seed has none of its own holds the seed and the whole pattern.
    #[test]
    fn a_mate_on_a_copy_of_an_unmated_seed_solves() {
        let step = DVec3::new(0.03, 0.0, 0.0);
        let up = Frame::from_axes(DVec3::ZERO, DVec3::Z, DVec3::X);
        let follow = Follow { axis_body: 0, axis_local: Frame::default(), xform: FollowXform::Rigid(Frame::new(step, glam::DQuat::IDENTITY)) };
        let copy_of = |f: Follow| SolverMate { follow: Some(f), ..mate(MateType::Fastened, 1, Frame::default(), 2, Frame::default()) };
        for (other, dof) in [(3, 6), (0, 0)] {
            let mut bodies = vec![body(DVec3::ZERO, true), body(DVec3::Y * 0.1, false), body(DVec3::Y * 0.1 + step, false), body(DVec3::ZERO, false)];
            let r = solve(&mut bodies, &[copy_of(follow), mate(MateType::Fastened, 2, up, other, up)], &[], &[]);
            assert!(r.converged, "{other}");
            assert!((bodies[2].pose.origin - bodies[other].pose.origin).length() < 1e-9 && (bodies[2].pose.origin - bodies[1].pose.origin - step).length() < 1e-9, "{other}");
            assert_eq!(r.body_dof[1], dof, "the seed moves as its copy does: {other}");
        }
    }

    /// The seed and its copies move as the mated copy would by itself: every mate type on a linear, a turned and a mirrored
    /// copy, to a fixed and to a free part.
    #[test]
    fn a_mate_on_a_copy_leaves_the_freedom_it_leaves_a_part() {
        let (z, x) = (Frame::from_axes(DVec3::new(0.01, 0.0, 0.0), DVec3::Z, DVec3::X), Frame::from_axes(DVec3::new(0.01, 0.0, 0.0), DVec3::X, DVec3::Y));
        let turn = Frame::new(DVec3::ZERO, glam::DQuat::from_rotation_z(1.1));
        let kinds = [
            (x, FollowXform::Rigid(Frame::new(DVec3::new(0.0, 0.0, 0.03), glam::DQuat::IDENTITY))),
            (z, FollowXform::Rigid(turn)),
            (x, FollowXform::Mirror { local_point: DVec3::new(0.005, 0.002, 0.0), local_normal: DVec3::X }),
        ];
        let (la, lb) = (Frame::from_axes(DVec3::new(0.004, 0.0, 0.01), DVec3::Z, DVec3::X), Frame::from_axes(DVec3::new(0.0, 0.05, 0.0), DVec3::NEG_Z, DVec3::X));
        for kind in MateType::ALL.into_iter().filter(|k| *k != MateType::Width) {
            for fixed in [true, false] {
                let mut plain = vec![body(DVec3::ZERO, true), body(DVec3::ZERO, fixed), body(DVec3::ZERO, false)];
                let by_itself = solve(&mut plain, &[mate(kind, 2, la, 1, lb)], &[], &[]);
                assert!(by_itself.converged, "{kind:?}");
                for (axis_local, xform) in kinds {
                    let follow = Follow { axis_body: 0, axis_local, xform };
                    let start = follow.expected(&[Frame::default()], &Frame::default());
                    let mut bodies = vec![body(DVec3::ZERO, true), body(DVec3::ZERO, fixed), SolverBody { pose: start, fixed: false }, body(DVec3::ZERO, false)];
                    let copied = SolverMate { follow: Some(follow), ..mate(MateType::Fastened, 3, Frame::default(), 2, Frame::default()) };
                    let r = solve(&mut bodies, &[copied, mate(kind, 2, la, 1, lb)], &[], &[]);
                    assert!(r.converged && r.mate_ok.iter().all(|ok| *ok), "{kind:?} {xform:?} {fixed}");
                    assert_eq!((r.dof, r.body_dof[3], r.body_dof[1]), (by_itself.dof, by_itself.body_dof[2], by_itself.body_dof[1]), "{kind:?} {xform:?} {fixed}");
                    let want = follow.expected(&[Frame::default()], &bodies[3].pose);
                    assert!((want.origin - bodies[2].pose.origin).length() < 1e-9 && want.rotation.angle_between(bodies[2].pose.rotation) < 1e-7, "{kind:?} {xform:?}: the copy left its seed");
                }
            }
        }
    }

    /// A mate that has to turn a copy over (Flip primary axis) turns its seed and the seed's other copies with it: to a
    /// fixed and to a free part, and what is Fastened to the seed comes along.
    #[test]
    fn a_flipped_mate_turns_a_copy_over_by_its_seed() {
        let turn = Frame::new(DVec3::ZERO, glam::DQuat::from_rotation_z(1.1));
        let along = Frame::from_axes(DVec3::new(0.01, 0.0, 0.0), DVec3::X, DVec3::Y);
        let about = Frame::from_axes(DVec3::new(0.01, 0.0, 0.0), DVec3::Z, DVec3::X);
        let slide = |d: f64| FollowXform::Rigid(Frame::new(DVec3::new(0.0, 0.0, d), glam::DQuat::IDENTITY));
        let kinds = [
            (along, slide(0.03), slide(0.06)),
            (about, FollowXform::Rigid(turn), FollowXform::Rigid(turn.mul(&turn))),
            (along, FollowXform::Mirror { local_point: DVec3::new(0.005, 0.002, 0.0), local_normal: DVec3::X }, slide(0.03)),
        ];
        let (la, lb) = (Frame::from_axes(DVec3::new(0.004, 0.0, 0.01), DVec3::Z, DVec3::X), Frame::from_axes(DVec3::new(0.0, 0.05, 0.0), DVec3::NEG_Z, DVec3::X));
        for kind in [MateType::Revolute, MateType::Cylindrical, MateType::PinSlot, MateType::Planar, MateType::Parallel, MateType::Slider, MateType::Fastened] {
            for (fixed, flip_primary) in [(true, true), (true, false), (false, true), (false, false)] {
                for (axis_local, first, second) in kinds {
                    let what = format!("{kind:?} {first:?} fixed {fixed} flip {flip_primary}");
                    let follow = |xform| Follow { axis_body: 0, axis_local, xform };
                    let copied = |b: usize, xform| SolverMate { follow: Some(follow(xform)), ..mate(MateType::Fastened, 3, Frame::default(), b, Frame::default()) };
                    let on_seed = Frame::from_axes(DVec3::new(0.0, 0.0, 0.01), DVec3::Z, DVec3::X);
                    let mut bodies = vec![body(DVec3::ZERO, true), body(DVec3::ZERO, fixed), body(DVec3::ZERO, false), body(DVec3::ZERO, false), body(DVec3::ZERO, false), body(DVec3::ZERO, false)];
                    bodies[2].pose = follow(first).expected(&[Frame::default()], &Frame::default());
                    bodies[4].pose = follow(second).expected(&[Frame::default()], &Frame::default());
                    let flipped = SolverMate { flip_primary, ..mate(kind, 2, la, 1, lb) };
                    let r = solve(&mut bodies, &[copied(2, first), copied(4, second), mate(MateType::Fastened, 5, on_seed, 3, on_seed), flipped], &[], &[]);
                    assert!(r.converged && r.mate_ok.iter().all(|ok| *ok), "{what}: {:?}", r.mate_ok);
                    for (b, xform) in [(2, first), (4, second)] {
                        let want = follow(xform).expected(&[Frame::default()], &bodies[3].pose);
                        assert!((want.origin - bodies[b].pose.origin).length() < 1e-9 && want.rotation.angle_between(bodies[b].pose.rotation) < 1e-7, "{what}: copy {b} left its seed");
                    }
                }
            }
        }
    }

    /// A copy whose seed is held stays, and the free part turns over.
    #[test]
    fn a_flipped_mate_turns_the_free_part_when_the_copys_seed_is_held() {
        let (la, lb) = (Frame::from_axes(DVec3::ZERO, DVec3::Z, DVec3::X), Frame::from_axes(DVec3::new(0.0, 0.05, 0.0), DVec3::NEG_Z, DVec3::X));
        let step = DVec3::new(0.03, 0.0, 0.0);
        let follow = Follow { axis_body: 0, axis_local: Frame::default(), xform: FollowXform::Rigid(Frame::new(step, glam::DQuat::IDENTITY)) };
        for (first, second) in [((1, la), (3, lb)), ((3, lb), (1, la))] {
            for flip_primary in [true, false] {
                // The seed 2 is Fastened to the fixed part; 1 is its copy.
                let mut bodies = vec![body(DVec3::ZERO, true), body(step, false), body(DVec3::ZERO, false), body(DVec3::ZERO, false)];
                let copied = SolverMate { follow: Some(follow), ..mate(MateType::Fastened, 2, Frame::default(), 1, Frame::default()) };
                let held = mate(MateType::Fastened, 2, la, 0, Frame::from_axes(DVec3::ZERO, DVec3::NEG_Z, DVec3::X));
                let r = solve(&mut bodies, &[copied, held, SolverMate { flip_primary, ..mate(MateType::Revolute, first.0, first.1, second.0, second.1) }], &[], &[]);
                assert!(r.converged && r.mate_ok.iter().all(|ok| *ok), "{first:?} flip {flip_primary}: {:?}", r.mate_ok);
            }
        }
    }

    /// Two patterns alike but for the part their direction is on: 4 slides, 3 also turns (and the seed about its copy with it).
    #[test]
    fn a_mated_copys_freedom_is_its_own_directions() {
        let step = DVec3::new(0.03, 0.0, 0.0);
        let (up, down) = (Frame::from_axes(DVec3::ZERO, DVec3::Z, DVec3::X), Frame::from_axes(DVec3::ZERO, DVec3::NEG_Z, DVec3::X));
        let follow = Follow { axis_body: 0, axis_local: Frame::default(), xform: FollowXform::Rigid(Frame::new(step, glam::DQuat::IDENTITY)) };
        let copy_of = |f: Follow| SolverMate { follow: Some(f), ..mate(MateType::Fastened, 1, Frame::default(), 2, Frame::default()) };
        for (axis, dof) in [(3, 1), (4, 0), (3, 1)] {
            let mut bodies = vec![body(DVec3::ZERO, true), body(DVec3::ZERO, false), body(step, false), body(DVec3::ZERO, false), body(DVec3::ZERO, false)];
            let (along_x, back) = (Frame::from_axes(DVec3::ZERO, DVec3::X, DVec3::Y), Frame::from_axes(DVec3::ZERO, DVec3::NEG_X, DVec3::Y));
            let held = mate(MateType::Fastened, 2, up, 0, Frame { origin: step, ..down });
            let mates = [copy_of(Follow { axis_body: axis, ..follow }), held, mate(MateType::Slider, 4, along_x, 0, back), mate(MateType::Revolute, 3, up, 4, down)];
            let r = solve(&mut bodies, &mates, &[], &[]);
            assert!(r.converged, "{axis}");
            assert_eq!(r.body_dof[1], dof, "direction on {axis}");
        }
    }

    /// The six everyday mates (Onshape: Fastened 0 DOF; Revolute rotate Z;
    /// Slider translate Z; Cylindrical translate + rotate Z; Planar translate
    /// X, Y + rotate Z; Ball rotate X, Y, Z): their DOF and which way a drag
    /// of the moving part's origin can carry it.
    #[test]
    fn core_mates_leave_their_degrees_of_freedom() {
        // (mate, DOF, which of the dragged x, y, z the origin follows)
        let cases = [
            (MateType::Fastened, 0, [false, false, false]),
            (MateType::Revolute, 1, [false, false, false]),
            (MateType::Slider, 1, [false, false, true]),
            (MateType::Cylindrical, 2, [false, false, true]),
            (MateType::Planar, 3, [true, true, false]),
            (MateType::Ball, 3, [false, false, false]),
        ];
        let la = Frame::from_axes(DVec3::ZERO, DVec3::Z, DVec3::X);
        let lb = Frame::from_axes(DVec3::ZERO, DVec3::NEG_Z, DVec3::X);
        let target = DVec3::new(0.02, -0.03, 0.05);
        for (kind, dof, follows) in cases {
            let mut bodies = vec![body(DVec3::ZERO, true), body(DVec3::ZERO, false)];
            let mates = vec![mate(kind, 0, la, 1, lb)];
            let r = solve(&mut bodies, &mates, &[], &[]);
            assert!(r.converged, "{kind:?}");
            assert_eq!(r.dof, dof, "{kind:?} DOF");
            assert_eq!(r.body_dof[1], dof, "{kind:?} body DOF");
            let drags = vec![DragTarget { body: 1, local_point: DVec3::ZERO, target, along: None }];
            let r = solve(&mut bodies, &mates, &[], &drags);
            assert!(r.converged, "{kind:?} drag");
            let o = bodies[1].pose.origin;
            for (k, f) in follows.iter().enumerate() {
                let want = if *f { target[k] } else { 0.0 };
                assert!((o[k] - want).abs() < 1e-3, "{kind:?}: origin {o:?}, axis {k} should be {want}");
            }
        }
        // Ball: dragging a point off the centre turns the part about it.
        let mut bodies = vec![body(DVec3::ZERO, true), body(DVec3::ZERO, false)];
        let mates = vec![mate(MateType::Ball, 0, la, 1, lb)];
        let drags = vec![DragTarget { body: 1, local_point: DVec3::new(0.01, 0.0, 0.0), target: DVec3::new(0.0, 0.0, 0.01), along: None }];
        let r = solve(&mut bodies, &mates, &[], &drags);
        assert!(r.converged);
        let p = bodies[1].pose;
        assert!(p.origin.length() < 1e-6, "{:?}", p.origin);
        assert!((p.transform_point(DVec3::new(0.01, 0.0, 0.0)) - DVec3::new(0.0, 0.0, 0.01)).length() < 1e-3);
    }

    /// Live's drags of a part held by a Pin slot mate (hm1228-asm-turnpin2, eight drags to four places, two takes): the
    /// pressed ray's point at the depth of the part's centre comes under the pointer by turn and slide together.
    #[test]
    fn a_part_on_a_pin_slot_turns_and_slides_to_the_pointer() {
        let on = |x: f64, y: f64, z: f64| Frame::new(DVec3::new(x, y, z) * 1e-3, DQuat::IDENTITY);
        let slot = mate(MateType::PinSlot, 0, on(60.0, 0.0, 30.0), 1, on(0.0, 0.0, 20.0));
        let start = Frame::from_axes(DVec3::new(0.06, 0.0, 0.05), DVec3::NEG_Z, DVec3::X);
        let (look, up) = (DVec3::new(-0.433013, 0.75, -0.5), DVec3::new(-0.25, 0.433013, 0.866025));
        let (right, pixel) = (look.cross(up), 0.0765e-3);
        let pressed = DVec3::new(0.08, 0.0, 0.04);
        let held = pressed + look * (DVec3::new(0.06, 0.0, 0.04) - pressed).dot(look);
        let local_point = start.rotation.inverse() * (held - start.origin);
        for ([x, y], [turn, slide]) in [([60.0, -30.0], [18.30, 4.80]), ([-120.0, 80.0], [-53.92, -0.76]), ([-120.0, 0.0], [-37.02, -10.80]), ([0.0, -80.0], [40.28, 2.57])] {
            let mut bodies = vec![body(DVec3::ZERO, true), body(DVec3::ZERO, false)];
            bodies[1].pose = start;
            let target = held + (right * x - up * y) * pixel;
            solve(&mut bodies, std::slice::from_ref(&slot), &[], &[DragTarget { body: 1, local_point, target, along: Some(look) }]);
            let along = bodies[1].pose.rotation * DVec3::X;
            let turned = along.y.atan2(along.x).to_degrees();
            let slid = (bodies[1].pose.origin - start.origin).dot(along) * 1e3;
            assert!((turned - turn).abs() < 0.3 && (slid - slide).abs() < 0.1, "{x}, {y} px: {turned:.2} deg {slid:.2} mm (live {turn} deg, {slide} mm)");
        }
    }

    /// Qa MATE-GEAR-DRAG-TURNS-NOTHING (live workflows-1122 25 s32): a geared Revolute part pressed on its axis (the
    /// lever a pixel's rounding) and dragged away turns toward the pointer, and its gear with it, as live's.
    #[test]
    fn a_geared_part_grabbed_on_its_axis_turns_toward_the_pointer() {
        let za = Frame::from_axes(DVec3::ZERO, DVec3::Z, DVec3::X);
        let zb = Frame::from_axes(DVec3::new(0.03, 0.0, 0.0), DVec3::Z, DVec3::X);
        let down = Frame::from_axes(DVec3::ZERO, DVec3::NEG_Z, DVec3::X);
        for dragged in [1, 2] {
            for lever in [1e-5, 1e-3] {
                let mut bodies = vec![body(DVec3::ZERO, true), body(DVec3::ZERO, false), body(DVec3::new(0.03, 0.0, 0.0), false)];
                let mates = vec![mate(MateType::Revolute, 0, za, 1, down), mate(MateType::Revolute, 0, zb, 2, down)];
                let poses0: Vec<Frame> = bodies.iter().map(|b| b.pose).collect();
                let (base_a, base_b) = (mate_values(&poses0, &mates[0])[0], mate_values(&poses0, &mates[1])[0]);
                let rel = vec![SolverRelation { kind: RelationKind::Gear, mate_a: 0, mate_b: 1, ratio: 1.0, reverse: false, base_a, base_b, value_a: 0, value_b: 0, a_start: 0.0, turns: 0.0 }];
                let centre = poses0[dragged].origin;
                let drags = vec![DragTarget { body: dragged, local_point: DVec3::new(lever, 0.0, 0.0), target: centre + DVec3::new(0.0, 0.05, 0.0), along: Some(DVec3::Z) }];
                solve(&mut bodies, &mates, &rel, &drags);
                let at = bodies[dragged].pose.transform_point(DVec3::new(lever, 0.0, 0.0)) - centre;
                let angle = at.y.atan2(at.x).to_degrees();
                assert!((angle - 90.0).abs() < 2.0, "body {dragged}, lever {lever}: the grab point turned {angle:.3} deg (toward the pointer: 90)");
                let other = 3 - dragged;
                let turned = (bodies[other].pose.rotation * DVec3::X).y.atan2((bodies[other].pose.rotation * DVec3::X).x).to_degrees().abs();
                assert!((turned - 90.0).abs() < 2.0, "body {dragged}, lever {lever}: its gear turned {turned:.3} deg");
            }
        }
    }

    /// Live workflows-1122 25 s32: Revolute 1 limited to ±45°, a 2:1 Gear to Revolute 2; Part 2 <2> (Revolute 2)
    /// dragged on its axis past where the limit lets it go turns as far as the limit allows, and Part 2 <1> to its limit.
    #[test]
    fn a_geared_drag_past_a_limit_turns_to_the_limit() {
        let za = Frame::from_axes(DVec3::ZERO, DVec3::Z, DVec3::X);
        let zb = Frame::from_axes(DVec3::new(0.03, 0.0, 0.0), DVec3::Z, DVec3::X);
        let down = Frame::from_axes(DVec3::ZERO, DVec3::NEG_Z, DVec3::X);
        let mut bodies = vec![body(DVec3::ZERO, true), body(DVec3::ZERO, false), body(DVec3::new(0.03, 0.0, 0.0), false)];
        let mut limited = mate(MateType::Revolute, 0, za, 1, down);
        limited.limits = vec![(0, Some(-45f64.to_radians()), Some(45f64.to_radians()))];
        let mates = vec![limited, mate(MateType::Revolute, 0, zb, 2, down)];
        let poses0: Vec<Frame> = bodies.iter().map(|b| b.pose).collect();
        let (base_a, base_b) = (mate_values(&poses0, &mates[0])[0], mate_values(&poses0, &mates[1])[0]);
        let rel = vec![SolverRelation { kind: RelationKind::Gear, mate_a: 0, mate_b: 1, ratio: 2.0, reverse: false, base_a, base_b, value_a: 0, value_b: 0, a_start: 0.0, turns: 0.0 }];
        let centre = poses0[2].origin;
        let target = centre + DQuat::from_rotation_z(150f64.to_radians()) * DVec3::new(0.05, 0.0, 0.0);
        let drags = vec![DragTarget { body: 2, local_point: DVec3::new(1e-5, 0.0, 0.0), target, along: Some(DVec3::Z) }];
        solve(&mut bodies, &mates, &rel, &drags);
        let turned = |b: &SolverBody| {
            let x = b.pose.rotation * DVec3::X;
            x.y.atan2(x.x).to_degrees().abs()
        };
        let (a, b) = (turned(&bodies[1]), turned(&bodies[2]));
        assert!((a - 45.0).abs() < 1.0 && (b - 90.0).abs() < 2.0, "Part 2 <1> turned {a:.2} deg (to its limit: 45), Part 2 <2> {b:.2} (90)");
    }

    /// A loop of 30 Fastened links closed by a mate it can't hold (live 1798 a2: every link red, nothing moves):
    /// the solve stops short of its 100-step budget and leaves every part where it was.
    #[test]
    fn a_loop_that_cannot_close_stops_early_and_moves_nothing() {
        let n = 30;
        let right = Frame::from_axes(DVec3::new(0.005, 0.0, 0.0), DVec3::X, DVec3::Y);
        let left = Frame::from_axes(DVec3::new(-0.005, 0.0, 0.0), DVec3::NEG_X, DVec3::Y);
        let mut bodies: Vec<SolverBody> = (0..n).map(|i| body(DVec3::new(0.01 * i as f64, 0.001 * (i % 3) as f64, 0.0), i == 0)).collect();
        let start: Vec<Frame> = bodies.iter().map(|b| b.pose).collect();
        let mut mates: Vec<SolverMate> = (0..n - 1).map(|i| mate(MateType::Fastened, i, right, i + 1, left)).collect();
        mates.push(mate(MateType::Fastened, n - 1, right, 0, left));
        let r = solve(&mut bodies, &mates, &[], &[]);
        assert!(r.iterations < 100, "{} steps", r.iterations);
        assert!(!r.mate_ok[n - 1], "the closing mate fails");
        assert!(bodies.iter().zip(&start).all(|(b, s)| b.pose == *s), "nothing moves");
    }

    /// Live (behaviours "qa4 round 5 s3 mate flip"): a Ø10×40 pin's top-face
    /// connector on a fixed plate's top face (z 10). Aligned Z axes (live's
    /// default) hang the pin through the plate, t (0,0,−30); Flip primary axis
    /// stands it upside down, t (0,0,50), Z (0,0,−1), for Revolute,
    /// Cylindrical and Planar alike.
    #[test]
    fn flip_primary_turns_axial_mates_over() {
        let mm = 1e-3;
        let pin_top = Frame::from_axes(DVec3::new(0.0, 0.0, 40.0 * mm), DVec3::Z, DVec3::X);
        let plate_top = Frame::from_axes(DVec3::new(0.0, 0.0, 10.0 * mm), DVec3::Z, DVec3::X);
        for kind in [MateType::Revolute, MateType::Cylindrical, MateType::Planar] {
            // Internal flip_primary true = Z axes aligned (live primaryAxisAlignment false).
            for (aligned, z, tz) in [(true, 1.0, -30.0), (false, -1.0, 50.0)] {
                let mut bodies = vec![body(DVec3::ZERO, true), body(DVec3::new(0.0, 0.0, -30.0 * mm), false)];
                let mut m = mate(kind, 1, pin_top, 0, plate_top);
                m.flip_primary = aligned;
                let r = solve(&mut bodies, &[m], &[], &[]);
                assert!(r.converged, "{kind:?} aligned={aligned}");
                let p = bodies[1].pose;
                assert!(((p.rotation * DVec3::Z).z - z).abs() < 1e-6, "{kind:?} aligned={aligned}: Z {:?}", p.rotation * DVec3::Z);
                assert!((p.origin.z - tz * mm).abs() < 1e-6, "{kind:?} aligned={aligned}: t {:?}", p.origin);
            }
        }
    }

    /// Live's exact flips with nothing fixed (behaviours "skasm (2026-10-27):
    /// oracle_asm R3 rule", runs rz0 and e4–e10): the first connector's part
    /// turns over when the common Z's first non-zero coordinate is negative,
    /// else the second's.
    #[test]
    fn exact_flip_turns_the_part_live_turns() {
        let s = std::f64::consts::FRAC_1_SQRT_2;
        for (z, first) in [(DVec3::NEG_Z, true), (DVec3::NEG_X, true), (DVec3::X, false), (DVec3::Y, false), (DVec3::NEG_Y, true), (DVec3::Z, false), (DVec3::new(-s, 0.0, -s), true), (DVec3::new(0.0, 0.5, -0.75f64.sqrt()), false)] {
            let mut bodies = vec![body(DVec3::new(0.05, 0.02, 0.0), false), body(DVec3::new(-0.03, 0.01, 0.04), false)];
            let local = Frame::from_axes(DVec3::ZERO, z, z.any_orthonormal_vector());
            let m = mate(MateType::Revolute, 0, local, 1, local);
            assert!(solve(&mut bodies, &[m], &[], &[]).converged, "{z:?}");
            let turned = |b: &SolverBody| b.pose.rotation.angle_between(DQuat::IDENTITY) > 3.0;
            assert_eq!((turned(&bodies[0]), turned(&bodies[1])), (first, !first), "{z:?}");
            // ... and only it moves: the other keeps its place exactly.
            let (stay, start) = if first { (1, DVec3::new(-0.03, 0.01, 0.04)) } else { (0, DVec3::new(0.05, 0.02, 0.0)) };
            assert!((bodies[stay].pose.origin - start).length() < 1e-12, "{z:?}: {:?}", bodies[stay].pose.origin);
        }
    }

    /// 20 links (60 mm, holes 44 mm apart) chained by revolutes, link 0 fixed.
    fn chain(n: usize) -> (Vec<SolverBody>, Vec<SolverMate>) {
        let mm = 1e-3;
        let bodies: Vec<SolverBody> = (0..n).map(|i| body(DVec3::new(44.0 * i as f64 * mm, 0.0, 5.0 * i as f64 * mm), i == 0)).collect();
        let top = Frame::from_axes(DVec3::new(52.0 * mm, 6.0 * mm, 5.0 * mm), DVec3::Z, DVec3::X);
        let bot = Frame::from_axes(DVec3::new(8.0 * mm, 6.0 * mm, 0.0), DVec3::NEG_Z, DVec3::X);
        let mates = (1..n).map(|i| mate(MateType::Revolute, i, bot, i - 1, top)).collect();
        (bodies, mates)
    }

    /// qa4 DRAG-RUNAWAY (round 5 v3 session 10): 19 cubes (20 mm) stacked by
    /// Planar mates on a fixed plate; dragging the top one must leave the
    /// others where they are (least change: their in-plane freedom isn't
    /// the drag's business), not fling them away.
    #[test]
    fn planar_stack_drag_moves_only_the_dragged_cube() {
        let mm = 1e-3;
        let n = 19;
        let mut bodies = vec![body(DVec3::ZERO, true)];
        bodies.extend((0..n).map(|i| body(DVec3::new(0.0, 0.0, (10.0 + 20.0 * i as f64) * mm), false)));
        let top = |z: f64| Frame::from_axes(DVec3::new(10.0 * mm, 10.0 * mm, z * mm), DVec3::Z, DVec3::X);
        let bot = Frame::from_axes(DVec3::new(10.0 * mm, 10.0 * mm, 0.0), DVec3::NEG_Z, DVec3::X);
        let mates: Vec<SolverMate> = (1..=n).map(|i| mate(MateType::Planar, i, bot, i - 1, if i == 1 { top(10.0) } else { top(20.0) })).collect();
        assert!(solve(&mut bodies, &mates, &[], &[]).converged);
        let before: Vec<Frame> = bodies.iter().map(|b| b.pose).collect();
        let lp = DVec3::new(10.0 * mm, 10.0 * mm, 20.0 * mm);
        for step in 1..=10 {
            let target = before[n].transform_point(lp) + DVec3::new(5.0, 3.0, 0.0) * mm * step as f64;
            let drags = vec![DragTarget { body: n, local_point: lp, target, along: None }];
            let r = solve_with(&mut bodies, &mates, &[], &drags, false);
            assert!(r.converged);
        }
        for i in 1..n {
            let d = bodies[i].pose.origin.distance(before[i].origin);
            let a = bodies[i].pose.rotation.angle_between(before[i].rotation);
            assert!(d < 1e-6 && a < 1e-6, "cube {i} moved {d} m, turned {a} rad");
        }
        let moved = bodies[n].pose.transform_point(lp).distance(before[n].transform_point(lp) + DVec3::new(50.0, 30.0, 0.0) * mm);
        assert!(moved < 1e-6, "dragged cube off its target by {moved} m");
        // A target off the cube's plane can't be reached by the cube alone, so
        // the whole stack is solved: the others still stay put.
        let start: Vec<Frame> = bodies.iter().map(|b| b.pose).collect();
        for step in 1..=5 {
            let target = start[n].transform_point(lp) + DVec3::new(-4.0, 2.0, 3.0) * mm * step as f64;
            let drags = vec![DragTarget { body: n, local_point: lp, target, along: None }];
            assert!(solve_with(&mut bodies, &mates, &[], &drags, false).converged);
        }
        for i in 1..n {
            let d = bodies[i].pose.origin.distance(start[i].origin);
            assert!(d < 1e-6, "cube {i} moved {d} m on the out-of-plane drag");
        }
        let moved = bodies[n].pose.transform_point(lp) - start[n].transform_point(lp);
        assert!((moved - DVec3::new(-20.0, 10.0, 0.0) * mm).length() < 1e-6, "dragged cube moved {moved:?}");
    }

    /// A 3-link revolute chain, its end link dragged, while 10 cubes ride
    /// Planar-stacked on that link: only the dragged link turns, about its
    /// own joint (live asm drag probes d4: the inner joints stay); the
    /// cubes on it don't move (their plane keeps its height).
    #[test]
    fn coupled_drag_leaves_free_bodies_put() {
        let mm = 1e-3;
        let (mut bodies, mut mates) = chain(4);
        let cube0 = bodies.len();
        let top = |z: f64| Frame::from_axes(DVec3::new(30.0 * mm, 6.0 * mm, z * mm), DVec3::Z, DVec3::X);
        let bot = Frame::from_axes(DVec3::new(10.0 * mm, 10.0 * mm, 0.0), DVec3::NEG_Z, DVec3::X);
        for i in 0..10 {
            let link_top = bodies[3].pose.origin.z / mm + 5.0;
            bodies.push(body(DVec3::new(bodies[3].pose.origin.x + 20.0 * mm, bodies[3].pose.origin.y - 4.0 * mm, (link_top + 20.0 * i as f64) * mm), false));
            let below = if i == 0 { 3 } else { cube0 + i - 1 };
            mates.push(mate(MateType::Planar, cube0 + i, bot, below, if i == 0 { top(5.0) } else { Frame::from_axes(DVec3::new(10.0 * mm, 10.0 * mm, 20.0 * mm), DVec3::Z, DVec3::X) }));
        }
        assert!(solve(&mut bodies, &mates, &[], &[]).converged);
        let before: Vec<Frame> = bodies.iter().map(|b| b.pose).collect();
        let lp = DVec3::new(0.03, 0.006, 0.0);
        for step in 1..=5 {
            let target = before[3].transform_point(lp) + DVec3::new(-1.0, 2.0, 0.0) * mm * step as f64;
            let drags = vec![DragTarget { body: 3, local_point: lp, target, along: None }];
            assert!(solve_with(&mut bodies, &mates, &[], &drags, false).converged);
        }
        for i in 1..3 {
            assert!(bodies[i].pose.origin.distance(before[i].origin) < 1e-9, "inner link {i} moved");
        }
        assert!(log_rot(before[3].rotation.inverse() * bodies[3].pose.rotation).length() > 1e-3, "the dragged link turns");
        // The links turn about Z, so the plane the cubes sit on keeps its
        // height: nothing asks them to move at all.
        for i in cube0..bodies.len() {
            let d = bodies[i].pose.origin.distance(before[i].origin);
            assert!(d < 1e-6, "cube {} moved {d} m", i - cube0);
        }
    }

    /// Dragging the free end of a 20-link revolute chain: only the end link
    /// turns, about its own joint (live asm drag probes d4), and the drag
    /// phase starts nearly undamped (it took 111 iterations over these 5
    /// steps with the old damping, when the whole chain followed).
    #[test]
    fn chain_drag_follows_in_few_iterations() {
        let (mut bodies, mates) = chain(20);
        assert!(solve(&mut bodies, &mates, &[], &[]).converged);
        let before: Vec<Frame> = bodies.iter().map(|b| b.pose).collect();
        let lp = DVec3::new(0.03, 0.006, 0.0);
        // The whole chain's drag phase (what a linkage's drag runs), its
        // end following the pointer, on its own copy.
        let mut follow = bodies.clone();
        let mut iterations = 0;
        for _ in 0..5 {
            let target = follow[19].pose.transform_point(lp) + DVec3::new(-0.002, 0.001, 0.0);
            let drags = vec![DragTarget { body: 19, local_point: lp, target, along: None }];
            iterations += solve_inner(&mut follow, &mates, &[], &drags, false, false, None).iterations;
        }
        for _ in 0..5 {
            let target = bodies[19].pose.transform_point(lp) + DVec3::new(-0.002, 0.001, 0.0);
            let drags = vec![DragTarget { body: 19, local_point: lp, target, along: None }];
            let r = solve(&mut bodies, &mates, &[], &drags);
            assert!(r.converged);
            assert_eq!(r.dof, 19);
        }
        for i in 1..19 {
            assert!(bodies[i].pose.origin.distance(before[i].origin) < 1e-9, "link {i} moved");
        }
        assert!(log_rot(before[19].rotation.inverse() * bodies[19].pose.rotation).length() > 1e-3, "the end link turns");
        assert!(iterations <= 80, "{iterations} drag-phase iterations");
    }

    /// A revolute pair among 18 unconstrained parts (20 in all): each part is
    /// its own group, so the unrelated parts keep 6 DOF each and a drag of the
    /// pin leaves them where they are.
    #[test]
    fn drag_moves_only_its_group() {
        let mut bodies = vec![body(DVec3::ZERO, true), body(DVec3::ZERO, false)];
        bodies.extend((0..18).map(|i| body(DVec3::new(0.1 * i as f64, 0.2, 0.0), false)));
        let la = Frame::from_axes(DVec3::ZERO, DVec3::Z, DVec3::X);
        let lb = Frame::from_axes(DVec3::ZERO, DVec3::NEG_Z, DVec3::X);
        let mates = vec![mate(MateType::Revolute, 1, la, 0, lb)];
        let r = solve(&mut bodies, &mates, &[], &[]);
        assert!(r.converged);
        assert_eq!(r.dof, 1 + 18 * 6);
        assert_eq!(r.body_dof[1], 1);
        assert!(r.body_dof[2..].iter().all(|d| *d == 6));
        let before: Vec<DVec3> = bodies.iter().map(|b| b.pose.origin).collect();
        let drags = vec![DragTarget { body: 1, local_point: DVec3::X * 0.01, target: DVec3::Y * 0.01, along: None }];
        let r = solve(&mut bodies, &mates, &[], &drags);
        assert!(r.converged);
        assert!((bodies[1].pose.transform_point(DVec3::X * 0.01) - DVec3::Y * 0.01).length() < 1e-6);
        assert!(bodies[2..].iter().zip(&before[2..]).all(|(b, o)| b.pose.origin == *o && b.pose.rotation == DQuat::IDENTITY));
    }

    #[test]
    fn tangent_sphere_on_plane_and_sphere_on_sphere() {
        // Ball (r = 10 mm) on a fixed plane z = 0 (normal +Z): center at z = 10 mm, 5 DOF left.
        let mut bodies = vec![body(DVec3::ZERO, true), body(DVec3::new(0.03, 0.01, 0.05), false)];
        let mut m = mate(MateType::Tangent, 0, Frame::default(), 1, Frame::default());
        m.geom = Some(TangentPair::new(TangentGeom::Plane { point: DVec3::ZERO, normal: DVec3::Z }, TangentGeom::Sphere { center: DVec3::ZERO, radius: 0.01 }, false));
        let r = solve(&mut bodies, &[m.clone()], &[], &[]);
        assert!(r.converged, "{r:?}");
        assert!((bodies[1].pose.origin.z - 0.01).abs() < 1e-8, "{:?}", bodies[1].pose.origin);
        assert_eq!(r.body_dof[1], 5);
        // Flip puts the ball below the plane.
        m.flip_primary = true;
        let r = solve(&mut bodies, &[m], &[], &[]);
        assert!(r.converged);
        assert!((bodies[1].pose.origin.z + 0.01).abs() < 1e-8);
        // Two balls (10 mm and 5 mm) touching externally: centers 15 mm apart.
        let mut bodies = vec![body(DVec3::ZERO, true), body(DVec3::new(0.05, 0.0, 0.0), false)];
        let mut m = mate(MateType::Tangent, 0, Frame::default(), 1, Frame::default());
        m.geom = Some(TangentPair::new(TangentGeom::Sphere { center: DVec3::ZERO, radius: 0.01 }, TangentGeom::Sphere { center: DVec3::ZERO, radius: 0.005 }, false));
        let r = solve(&mut bodies, &[m], &[], &[]);
        assert!(r.converged);
        assert!((bodies[1].pose.origin.length() - 0.015).abs() < 1e-8);
    }

    #[test]
    fn a_tangent_lays_a_pin_as_live() {
        // Live hm1228-asm-tangent-*: a pin 10 across and 30 tall beside a fixed block (its top at z 20), stood up, turned
        // or tilted first: its centre (mm), axis and seam's direction before and after.
        let cases = [
            ("upright", false, [60.0, 0.0, 15.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [57.261, 13.754, 15.0], [0.1953, -0.9807, 0.0], [0.9619, 0.1915, -0.1953]),
            ("upright, flipped", true, [60.0, 0.0, 15.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [57.261, 13.754, 25.0], [0.1953, -0.9807, 0.0], [-0.9619, -0.1915, 0.1953]),
            ("turned 20", false, [58.959, -1.393, 15.0], [0.0, 0.0, 1.0], [0.9397, 0.342, 0.0], [55.882, 14.064, 15.0], [0.1953, -0.9807, 0.0], [-0.9694, -0.193, -0.1519]),
            ("tilted 20", false, [60.0, -0.268, 16.239], [0.0, -0.342, 0.9397], [1.0, 0.0, 0.0], [60.0, 9.601, 15.0], [0.0, -1.0, 0.0], [-1.0, 0.0, 0.0]),
            ("tilted -25", false, [60.0, -0.282, 13.445], [0.0, 0.4226, 0.9063], [1.0, 0.0, 0.0], [60.0, -8.943, 15.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]),
            ("tilted 2", false, [60.0, -0.007, 15.127], [0.0, -0.0349, 0.9994], [1.0, 0.0, 0.0], [60.0, 14.469, 15.0], [0.0, -1.0, 0.0], [-1.0, 0.0, 0.0]),
            ("tilted 20, all of it under the top", false, [60.0, -0.3181, 1.243], [0.0, -0.342, 0.9397], [1.0, 0.0, 0.0], [60.0, 9.552, 15.0], [0.0, -1.0, 0.0], [1.0, 0.0, 0.0]),
            ("upside down", false, [60.0, -7.295, 14.717], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0], [57.261, 6.459, 15.0], [0.1953, -0.9807, 0.0], [-0.9619, -0.1915, -0.1953]),
        ];
        for (name, flipped, centre, axis, seam, to_centre, to_axis, to_seam) in cases {
            let (z, x) = (DVec3::from(axis).normalize(), DVec3::from(seam).normalize());
            let rotation = DQuat::from_mat3(&glam::DMat3::from_cols(x, z.cross(x), z)).normalize();
            let mut bodies = vec![body(DVec3::ZERO, true), body(DVec3::ZERO, false)];
            bodies[1].pose = Frame { origin: DVec3::from(centre) * 1e-3 - rotation * DVec3::Z * 0.015, rotation };
            let mut m = mate(MateType::Tangent, 1, Frame::default(), 0, Frame::default());
            m.flip_primary = !flipped;
            let pin = TangentGeom::Cylinder { point: DVec3::Z * 0.015, axis: DVec3::Z, radius: 0.005 };
            let mut geom = TangentPair::new(pin, TangentGeom::Plane { point: DVec3::Z * 0.02, normal: DVec3::Z }, false);
            geom.seam = Some(DVec3::new(0.005, 0.0, 0.03));
            geom.turned = true;
            m.geom = Some(geom);
            let r = solve(&mut bodies, &[m], &[], &[]);
            assert!(r.converged, "{name}: {r:?}");
            let pose = bodies[1].pose;
            let centre = pose.transform_point(DVec3::Z * 0.015) * 1e3;
            assert!((centre - DVec3::from(to_centre)).length() < 3e-3, "{name}: {centre:?}");
            assert!((pose.rotation * DVec3::Z - DVec3::from(to_axis)).length() < 2e-4, "{name}: {:?}", pose.rotation * DVec3::Z);
            assert!((pose.rotation * DVec3::X - DVec3::from(to_seam)).length() < 2e-4, "{name}: {:?}", pose.rotation * DVec3::X);
        }
    }

    #[test]
    fn a_tangent_turns_an_upright_pin_that_changes_sides() {
        // Live hm1228-asm-tangent-walls, -walls3: a pin 10 across stands beside a block 40 wide; the wall's side and
        // direction, the pin's centre before and after (mm), and whether it turns half about its axis.
        let cases = [
            ("+X, in front", DVec3::X, [60.0, 0.0], [25.0, 0.0], false),
            ("-X, behind", DVec3::NEG_X, [60.0, 0.0], [-25.0, 0.0], true),
            ("+Y, behind", DVec3::Y, [60.0, 0.0], [60.0, 25.0], true),
            ("+Y, in front", DVec3::Y, [60.0, 60.0], [60.0, 25.0], false),
            ("-Y, behind", DVec3::NEG_Y, [60.0, 60.0], [60.0, -25.0], true),
            ("-X, behind, further back", DVec3::NEG_X, [60.0, 60.0], [-25.0, 60.0], true),
        ];
        for (name, normal, [x, y], [to_x, to_y], turned) in cases {
            let mut bodies = vec![body(DVec3::ZERO, true), body(DVec3::new(x, y, 0.0) * 1e-3, false)];
            let mut m = mate(MateType::Tangent, 1, Frame::default(), 0, Frame::default());
            let pin = TangentGeom::Cylinder { point: DVec3::Z * 0.015, axis: DVec3::Z, radius: 0.005 };
            let mut geom = TangentPair::new(pin, TangentGeom::Plane { point: normal * 0.02, normal }, false);
            geom.seam = Some(DVec3::new(0.005, 0.0, 0.03));
            m.geom = Some(geom);
            let r = solve(&mut bodies, &[m], &[], &[]);
            assert!(r.converged, "{name}: {r:?}");
            let pose = bodies[1].pose;
            assert!((pose.origin * 1e3 - DVec3::new(to_x, to_y, 0.0)).length() < 1e-6, "{name}: {:?}", pose.origin);
            let seam = if turned { DVec3::NEG_X } else { DVec3::X };
            assert!((pose.rotation * DVec3::X - seam).length() < 1e-9, "{name}: {:?}", pose.rotation * DVec3::X);
        }
    }

    #[test]
    fn a_tangent_rights_a_tilted_pin_beside_a_wall_as_live() {
        // Live hm1228-asm-tangent-walls2: a pin 10 across and 30 tall in front of a block's +X wall, turned about Y at its
        // middle first; then the pin stands along the wall the short way, without a half turn about its axis.
        for (degrees, up) in [(30.0_f64, 1.0), (-30.0, 1.0), (150.0, -1.0), (-150.0, -1.0), (180.0, -1.0)] {
            let rotation = DQuat::from_rotation_y(degrees.to_radians());
            let middle = DVec3::new(0.06, 0.0, 0.015);
            let mut bodies = vec![body(DVec3::ZERO, true), body(DVec3::ZERO, false)];
            bodies[1].pose = Frame { origin: middle - rotation * DVec3::Z * 0.015, rotation };
            let end = DVec3::new(0.005, 0.0, 0.03);
            let height = bodies[1].pose.transform_point(end).z;
            let mut m = mate(MateType::Tangent, 1, Frame::default(), 0, Frame::default());
            let pin = TangentGeom::Cylinder { point: DVec3::Z * 0.015, axis: DVec3::Z, radius: 0.005 };
            let mut geom = TangentPair::new(pin, TangentGeom::Plane { point: DVec3::X * 0.02, normal: DVec3::X }, false);
            geom.seam = Some(end);
            m.geom = Some(geom);
            let r = solve(&mut bodies, &[m], &[], &[]);
            assert!(r.converged, "{degrees}: {r:?}");
            let pose = bodies[1].pose;
            let centre = pose.transform_point(DVec3::Z * 0.015);
            assert!((centre - DVec3::new(0.025, 0.0, centre.z)).length() < 1e-8, "{degrees}: {centre:?}");
            assert!((pose.transform_point(end).z - height).abs() < 1e-8, "{degrees}: the end keeps its height");
            assert!((pose.rotation * DVec3::Z - DVec3::Z * up).length() < 1e-8, "{degrees}: {:?}", pose.rotation * DVec3::Z);
            assert!((pose.rotation * DVec3::X - DVec3::X * up).length() < 1e-8, "{degrees}: {:?}", pose.rotation * DVec3::X);
        }
    }

    #[test]
    fn a_tangent_rights_a_pin_tilted_either_way_before_the_far_wall_as_live() {
        // Live hm0101-asm-tangent-tiltleft, -tiltleft2: the same pin in front of the block's -X wall, leaning to it and away.
        for (degrees, from, to) in [(30.0_f64, [-118.886, 0.0, 33.633], [-85.0, 0.0, -2.886]), (-30.0, [-104.148, 0.0, -29.684], [-85.0, 0.0, -1.203])] {
            let mut bodies = vec![body(DVec3::ZERO, true), body(DVec3::ZERO, false)];
            bodies[1].pose = Frame { origin: DVec3::from(from) * 1e-3, rotation: DQuat::from_rotation_y(degrees.to_radians()) };
            let mut m = mate(MateType::Tangent, 1, Frame::default(), 0, Frame::default());
            let pin = TangentGeom::Cylinder { point: DVec3::new(0.06, 0.0, 0.015), axis: DVec3::Z, radius: 0.005 };
            let mut geom = TangentPair::new(pin, TangentGeom::Plane { point: DVec3::X * -0.02, normal: -DVec3::X }, false);
            geom.seam = Some(DVec3::new(0.065, 0.0, 0.03));
            m.geom = Some(geom);
            let r = solve(&mut bodies, &[m], &[], &[]);
            assert!(r.converged, "{degrees}: {r:?}");
            let pose = bodies[1].pose;
            assert!((pose.origin * 1e3 - DVec3::from(to)).length() < 2e-3, "{degrees}: {:?}", pose.origin * 1e3);
            assert!((pose.rotation * DVec3::Z - DVec3::Z).length() < 1e-8 && (pose.rotation * DVec3::X - DVec3::X).length() < 1e-8, "{degrees}: {:?}", pose.rotation);
        }
    }

    #[test]
    fn tangent_cone_and_torus_residuals() {
        // Cone (half angle 30°) lying on the plane z = 0: apex on the plane,
        // axis tilted 30° up; 4 DOF left.
        let mut bodies = vec![body(DVec3::ZERO, true), body(DVec3::new(0.01, 0.0, 0.03), false)];
        let mut m = mate(MateType::Tangent, 0, Frame::default(), 1, Frame::default());
        let half = 30f64.to_radians();
        m.geom = Some(TangentPair::new(TangentGeom::Plane { point: DVec3::ZERO, normal: DVec3::Z }, TangentGeom::Cone { apex: DVec3::ZERO, axis: DVec3::new(1.0, 0.0, 1.0).normalize(), half_angle: half }, false));
        let r = solve(&mut bodies, &[m], &[], &[]);
        assert!(r.converged, "{r:?}");
        let p = bodies[1].pose;
        assert!(p.origin.z.abs() < 1e-8);
        let axis = p.rotation * DVec3::new(1.0, 0.0, 1.0).normalize();
        assert!((axis.z - half.sin()).abs() < 1e-7, "{axis:?}");
        assert_eq!(r.body_dof[1], 4);
        // Torus (R 10 mm, r 2 mm) lying flat on the plane: center 2 mm up; tilted: R sinθ + r.
        let mut bodies = vec![body(DVec3::ZERO, true), body(DVec3::new(0.0, 0.0, 0.05), false)];
        let mut m = mate(MateType::Tangent, 0, Frame::default(), 1, Frame::default());
        m.geom = Some(TangentPair::new(TangentGeom::Plane { point: DVec3::ZERO, normal: DVec3::Z }, TangentGeom::Torus { center: DVec3::ZERO, axis: DVec3::new(0.0, 0.6, 0.8), major: 0.01, minor: 0.002 }, false));
        let r = solve(&mut bodies, &[m], &[], &[]);
        assert!(r.converged, "{r:?}");
        let a = bodies[1].pose.rotation * DVec3::new(0.0, 0.6, 0.8);
        let expect = 0.01 * (1.0 - a.z * a.z).sqrt() + 0.002;
        assert!((bodies[1].pose.origin.z - expect).abs() < 1e-8);
        // Ball (r 3 mm) in a circular edge (torus with minor 0, R 2 mm): seated 2.236 mm above.
        let mut bodies = vec![body(DVec3::ZERO, true), body(DVec3::new(0.0, 0.0, 0.01), false)];
        let mut m = mate(MateType::Tangent, 0, Frame::default(), 1, Frame::default());
        m.geom = Some(TangentPair::new(TangentGeom::Torus { center: DVec3::ZERO, axis: DVec3::Z, major: 0.002, minor: 0.0 }, TangentGeom::Sphere { center: DVec3::ZERO, radius: 0.003 }, false));
        let r = solve(&mut bodies, &[m], &[], &[]);
        assert!(r.converged);
        let o = bodies[1].pose.origin;
        let g = TangentGeom::Torus { center: DVec3::ZERO, axis: DVec3::Z, major: 0.002, minor: 0.0 };
        assert!((g.signed_distance(o) - 0.003).abs() < 1e-9);
        // Unsupported pairs.
        assert!(!tangent_supported(&TangentGeom::Cone { apex: DVec3::ZERO, axis: DVec3::Z, half_angle: 0.3 }, &TangentGeom::Cylinder { point: DVec3::ZERO, axis: DVec3::Z, radius: 0.01 }));
    }

    #[test]
    fn closest_points_lie_on_surfaces() {
        let q = DVec3::new(0.3, -0.2, 0.5);
        for g in [
            TangentGeom::Plane { point: DVec3::new(0.0, 0.0, 0.1), normal: DVec3::Z },
            TangentGeom::Sphere { center: DVec3::X, radius: 0.2 },
            TangentGeom::Cylinder { point: DVec3::ZERO, axis: DVec3::Y, radius: 0.1 },
            TangentGeom::Cone { apex: DVec3::ZERO, axis: DVec3::Z, half_angle: 0.4 },
            TangentGeom::Torus { center: DVec3::ZERO, axis: DVec3::Z, major: 0.3, minor: 0.05 },
        ] {
            let c = g.closest_point(q);
            assert!(g.signed_distance(c).abs() < 1e-9, "{g:?}: {}", g.signed_distance(c));
        }
    }

    /// Moving a Planar-mated part to a pose (Transform, agent
    /// `assembly_transform`) projects the pose onto the mate's free
    /// directions exactly: live keeps the requested X and Y (and the turn
    /// about the normal) and fixes only Z (api benchmark F9: [30, 5, 40] mm
    /// ended at [30.00172, 5.000287, 12]).
    #[test]
    fn planar_transform_keeps_the_free_coordinates() {
        let mm = 1e-3;
        // A 100×60×12 plate (fixed) and a 50×50×30 cup on it, the cup's
        // bottom face picked first.
        let top = Frame::from_axes(DVec3::new(50.0, 30.0, 12.0) * mm, DVec3::Z, DVec3::X);
        let bottom = Frame::from_axes(DVec3::new(25.0, 25.0, 0.0) * mm, DVec3::NEG_Z, DVec3::X);
        let mates = vec![mate(MateType::Planar, 1, bottom, 0, top)];
        for turn in [0.0, 0.5, -2.0] {
            let mut bodies = vec![body(DVec3::ZERO, true), body(DVec3::new(0.0, 0.0, 30.0) * mm, false)];
            assert!(solve(&mut bodies, &mates, &[], &[]).converged);
            let rotation = DQuat::from_rotation_z(turn);
            bodies[1].pose = Frame::new(DVec3::new(30.0, 5.0, 40.0) * mm, rotation);
            let r = solve(&mut bodies, &mates, &[], &[]);
            assert!(r.converged, "{r:?}");
            let p = bodies[1].pose;
            let o = p.origin / mm;
            assert!((o - DVec3::new(30.0, 5.0, 12.0)).abs().max_element() < 1e-9, "turn {turn}: at {o:?} mm");
            // The turn from the vector part (angle_between's acos reads one ulp as 3e-8).
            let turned = 2.0 * (p.rotation * rotation.inverse()).xyz().length();
            assert!(turned < 1e-12, "turn {turn}: turned {turned}");
        }
    }

    /// oracle_asm M2 (live): B fastened on A from a turned start, C on a
    /// Revolute on B's top: C keeps its start turn exactly (unturned).
    #[test]
    fn revolute_on_a_fastened_part_keeps_its_turn() {
        let mm = 1e-3;
        let top = Frame::from_axes(DVec3::new(20.0, 10.0, 10.0) * mm, DVec3::Z, DVec3::X);
        let bottom = Frame::from_axes(DVec3::new(20.0, 10.0, 0.0) * mm, DVec3::NEG_Z, DVec3::X);
        let mut bodies = vec![
            body(DVec3::ZERO, true),
            SolverBody { pose: Frame::new(DVec3::new(100.0, 50.0, 30.0) * mm, DQuat::from_rotation_z(30f64.to_radians())), fixed: false },
            body(DVec3::new(0.0, 0.0, 40.0) * mm, false),
        ];
        let mates = vec![mate(MateType::Fastened, 1, bottom, 0, top), mate(MateType::Revolute, 2, bottom, 1, top)];
        let r = solve(&mut bodies, &mates, &[], &[]);
        assert!(r.converged, "{r:?}");
        let c = bodies[2].pose;
        assert!(c.rotation.angle_between(DQuat::IDENTITY) < 1e-12, "C turned {}", c.rotation.angle_between(DQuat::IDENTITY));
        assert!((c.origin / mm - DVec3::new(0.0, 0.0, 20.0)).length() < 1e-9, "{:?}", c.origin / mm);
    }

    #[test]
    fn gear_relation_couples_rotations() {
        // Two revolute mates to ground, with a 2:1 gear relation.
        let mut bodies = vec![body(DVec3::ZERO, true), body(DVec3::ZERO, false), body(DVec3::new(0.03, 0.0, 0.0), false)];
        let za = Frame::from_axes(DVec3::ZERO, DVec3::Z, DVec3::X);
        let zb = Frame::from_axes(DVec3::new(0.03, 0.0, 0.0), DVec3::Z, DVec3::X);
        let down = Frame::from_axes(DVec3::ZERO, DVec3::NEG_Z, DVec3::X);
        let mates = vec![mate(MateType::Revolute, 0, za, 1, down), mate(MateType::Revolute, 0, zb, 2, down)];
        let poses0: Vec<Frame> = bodies.iter().map(|b| b.pose).collect();
        let base_a = mate_values(&poses0, &mates[0])[0];
        let base_b = mate_values(&poses0, &mates[1])[0];
        let rel = vec![SolverRelation { kind: RelationKind::Gear, mate_a: 0, mate_b: 1, ratio: 2.0, reverse: false, base_a, base_b, value_a: 0, value_b: 0, a_start: 0.0, turns: 0.0 }];
        // Drag body 1 to rotate it by pulling a point.
        let drags = vec![DragTarget { body: 1, local_point: DVec3::new(0.01, 0.0, 0.0), target: DVec3::new(0.0, 0.01, 0.0), along: None }];
        let r = solve(&mut bodies, &mates, &rel, &drags);
        assert!(r.converged, "{r:?}");
        let poses: Vec<Frame> = bodies.iter().map(|b| b.pose).collect();
        let a = wrap_angle(mate_values(&poses, &mates[0])[0] - base_a);
        let b = wrap_angle(mate_values(&poses, &mates[1])[0] - base_b);
        assert!(a.abs() > 0.5, "driver should rotate: {a}");
        assert!((b + 2.0 * a).abs() < 1e-4 || (wrap_angle(b + 2.0 * a)).abs() < 1e-4, "a={a} b={b}");
    }

    /// Turns `body` about the world Z axis by about `step` with a drag (its point 10 mm out on X pulled round), `n`
    /// times, each solve from the last positions as the app's drag steps; returns the angle turned in all.
    fn turn_by_drags(bodies: &mut [SolverBody], mates: &[SolverMate], rel: &[SolverRelation], body: usize, step: f64, n: usize) -> f64 {
        let angle = |b: &[SolverBody]| {
            let x = b[body].pose.rotation * DVec3::X;
            x.y.atan2(x.x)
        };
        let mut turned = 0.0;
        for _ in 0..n {
            let p = bodies[body].pose;
            let at = p.origin + p.rotation * DVec3::new(0.01, 0.0, 0.0);
            let target = p.origin + DQuat::from_rotation_z(step) * (at - p.origin);
            let drags = vec![DragTarget { body, local_point: DVec3::new(0.01, 0.0, 0.0), target, along: None }];
            let before = angle(bodies);
            let r = solve(bodies, mates, rel, &drags);
            assert!(r.converged, "{r:?}");
            turned += wrap_angle(angle(bodies) - before);
        }
        turned
    }

    /// Onshape's Screw relation holds over many turns (live: Animate up to 36000°): a 2 mm pitch screw dragged round
    /// more than a turn and a half travels 2 mm a turn (the turns used to be lost past ±180°, the travel stopping at
    /// ±1 mm).
    #[test]
    fn a_screw_relation_keeps_its_turns() {
        let mut bodies = vec![body(DVec3::ZERO, true), body(DVec3::ZERO, false)];
        let z = Frame::from_axes(DVec3::ZERO, DVec3::Z, DVec3::X);
        // Its connectors the same way, as mated: a first solve that flips the part has no turn to count from.
        let mates = vec![SolverMate { flip_primary: true, ..mate(MateType::Cylindrical, 0, z, 1, z) }];
        let poses0: Vec<Frame> = bodies.iter().map(|b| b.pose).collect();
        let v0 = mate_values(&poses0, &mates[0]);
        let pitch = 0.002;
        let rel = vec![SolverRelation { kind: RelationKind::Screw, mate_a: 0, mate_b: 0, ratio: pitch / std::f64::consts::TAU, reverse: false, base_a: v0[0], base_b: v0[3], value_a: 0, value_b: 3, a_start: 0.0, turns: 0.0 }];
        let turned = turn_by_drags(&mut bodies, &mates, &rel, 1, 30f64.to_radians(), 40);
        let turns = turned.abs() / std::f64::consts::TAU;
        let travel = (bodies[1].pose.origin.z - poses0[1].origin.z).abs();
        assert!(turns > 1.5, "{turns} turns");
        assert!((travel - turns * pitch).abs() < 1e-6, "travel {} mm after {turns} turns", travel * 1e3);
    }

    /// Live's drags of parts in a relation, the grabbed point nearest the pointer on screen at the turn found from the
    /// start (asm42-screw-typed s41: 400.43 deg up a 10 mm screw; asm42-rack-drag-slider-reverse s60: 9.158 mm of a
    /// 20 mm a turn rack; asm42-gear-typed s62, asm43-gear-ratio1 s64 and s80), however far the part's origin lies from
    /// its axis (70 mm in the takes).
    #[test]
    fn a_related_drag_lands_as_live_with_the_origin_far_off_the_axis() {
        let view = DVec3::new(-0.433013, 0.75, -0.5).normalize();
        let up = DVec3::new(-0.25, 0.433013, 0.866025).normalize();
        let right = view.cross(up);
        let px = 0.064755e-3;
        for off in [DVec3::ZERO, DVec3::new(-0.07, 0.01, 0.01), DVec3::new(-0.35, 0.05, 0.05)] {
            let local = |x: DVec3, z: DVec3| Frame::from_axes(-off, z, x);
            let fixed = |x: DVec3, z: DVec3| Frame::from_axes(DVec3::ZERO, z, x);
            let start = || vec![body(DVec3::ZERO, true), body(off, false), body(off, false)];
            let (x, y, z) = (DVec3::X, DVec3::Y, DVec3::Z);
            // The parts start as mated, their connectors' axes the same way.
            let mate = |kind, la, b, lb| SolverMate { flip_primary: true, ..mate(kind, 0, la, b, lb) };
            // Drags body 1 in the app's four substeps; how far it moved along `x` and `z` and turned about `z`.
            let drag = |mates: &[SolverMate], rel: SolverRelation, held: DVec3, way: (f64, f64)| {
                let mut bodies = start();
                bodies.truncate(1 + mates.len());
                let (mut turned, mut last) = ([0.0; 2], [0.0; 2]);
                for k in 1..=4 {
                    let target = held + (right * way.0 - up * way.1) * px * (k as f64 / 4.0);
                    solve(&mut bodies, mates, std::slice::from_ref(&rel), &[DragTarget { body: 1, local_point: held - off, target, along: Some(view) }]);
                    for (i, b) in bodies[1..].iter().enumerate() {
                        let v = b.pose.rotation * DVec3::X;
                        let a = v.y.atan2(v.x);
                        turned[i] += wrap_angle(a - last[i]);
                        last[i] = a;
                    }
                }
                let at = bodies[1].pose.transform_point(-off);
                (at * 1e3, turned.map(f64::to_degrees))
            };
            let relation = |kind, ratio, mate_b, value_b, reverse, base: (f64, f64)| SolverRelation { kind, mate_a: 0, mate_b, ratio, reverse, base_a: base.0, base_b: base.1, value_a: 0, value_b, a_start: base.0, turns: 0.0 };
            let values = |mates: &[SolverMate]| {
                let poses: Vec<Frame> = start().iter().map(|b| b.pose).collect();
                mates.iter().map(|m| mate_values(&poses, m)).collect::<Vec<_>>()
            };

            // The screw, right-handed the other way: a turn of -1 lifts.
            let mates = [mate(MateType::Cylindrical, fixed(x, z), 1, local(x, z))];
            let v = values(&mates)[0];
            let pitch = 0.01 / std::f64::consts::TAU;
            let lifts = |reverse: bool| {
                let turned = Frame { rotation: DQuat::from_rotation_z(-0.1), origin: DQuat::from_rotation_z(-0.1) * off + z * 0.1 * pitch };
                relation_residual(&[start()[0].pose, turned], &mates, &relation(RelationKind::Screw, pitch, 0, 3, reverse, (v[0], v[3]))).abs() < 1e-9
            };
            let reverse = [false, true].into_iter().find(|r| lifts(*r)).expect("one way lifts");
            let (at, _) = drag(&mates, relation(RelationKind::Screw, pitch, 0, 3, reverse, (v[0], v[3])), DVec3::new(-1.073, 1.9197, 0.0) * 1e-3, (0.0, -200.0));
            assert!((at.z - 11.123).abs() < 0.005, "origin {off}: the screw went up {:.3} mm", at.z);

            // The rack's slider, held anywhere: body 2 turns with it.
            let mates = [mate(MateType::Slider, fixed(y, x), 1, local(y, x)), mate(MateType::Revolute, fixed(x, z), 2, local(x, z))];
            let v = values(&mates);
            let rack = SolverRelation { mate_a: 1, ..relation(RelationKind::RackAndPinion, 0.02 / std::f64::consts::TAU, 0, 3, false, (v[1][0], v[0][3])) };
            let (at, turned) = drag(&mates, rack, DVec3::ZERO, (150.0, -60.0));
            assert!((at.x - 9.158).abs() < 0.002 && (turned[1].abs() - 164.838).abs() < 0.05, "origin {off}: the slider went {:.3} mm, its pinion {:.2} deg", at.x, turned[1]);

            // The gears.
            let mates = [mate(MateType::Revolute, fixed(x, z), 1, local(x, z)), mate(MateType::Revolute, fixed(x, z), 2, local(x, z))];
            let v = values(&mates);
            let (corner, end) = (DVec3::new(1.3591, 1.3335, 0.8232) * 1e-3, DVec3::new(-6.6435, -1.6418, 3.2907) * 1e-3);
            for (ratio, held, way, live) in [(2.0, corner, (200.0, -60.0), -5.696), (1.0, corner, (-200.0, 60.0), 176.193), (1.0, end, (0.0, 150.0), 68.165)] {
                let (_, turned) = drag(&mates, relation(RelationKind::Gear, ratio, 1, 0, false, (v[0][0], v[1][0])), held, way);
                // (Live's readings are within a turn.)
                let off_live = |a: f64, live: f64| wrap_angle((a - live).to_radians()).to_degrees().abs();
                assert!(off_live(turned[0], live) < 0.1 && off_live(turned[1], -ratio * live) < 0.2, "origin {off}: the gear turned {:.3} deg, live {live}; its partner {:.3}", turned[0], turned[1]);
            }
        }
    }

    /// A long drag up a screw (600 px, over three turns) lands as high in one solve or the app's four steps from its
    /// start as in forty short ones: each takes the part past half a turn.
    #[test]
    fn a_long_drag_up_a_screw_lands_as_many_short_ones_do() {
        let view = DVec3::new(-0.433013, 0.75, -0.5).normalize();
        let up = DVec3::new(-0.25, 0.433013, 0.866025).normalize();
        let z = |o: DVec3| Frame::from_axes(o, DVec3::Z, DVec3::X);
        for off in [DVec3::ZERO, DVec3::new(-0.07, 0.01, 0.01)] {
            let mates = [SolverMate { flip_primary: true, ..mate(MateType::Cylindrical, 0, z(DVec3::ZERO), 1, z(-off)) }];
            let v = mate_values(&[Frame::default(), Frame::new(off, DQuat::IDENTITY)], &mates[0]);
            let screw = SolverRelation { kind: RelationKind::Screw, mate_a: 0, mate_b: 0, ratio: 0.01 / std::f64::consts::TAU, reverse: false, base_a: v[0], base_b: v[3], value_a: 0, value_b: 3, a_start: v[0], turns: 0.0 };
            let held = DVec3::new(0.0002, 0.0001, 0.0);
            let rise = |steps: usize| {
                let mut bodies = vec![body(DVec3::ZERO, true), body(off, false)];
                for k in 1..=steps {
                    let target = held + up * 0.03885 * (k as f64 / steps as f64);
                    solve(&mut bodies, &mates, std::slice::from_ref(&screw), &[DragTarget { body: 1, local_point: held - off, target, along: Some(view) }]);
                }
                bodies[1].pose.transform_point(-off).z * 1e3
            };
            let short = rise(40);
            assert!(short > 40.0, "origin {off}: forty steps rose {short:.3} mm");
            for steps in [1, 4] {
                let long = rise(steps);
                assert!((long - short).abs() < 0.005, "origin {off}: {steps} steps rose {long:.3} mm, forty {short:.3}");
            }
        }
    }

    /// How much longer the nightly's test build (opt-level 1, debug assertions) may take than a release build.
    const TEST_BUILD: f64 = 4.0;

    /// This thread's processor time so far (the clock's time where the system doesn't say).
    fn thread_time() -> std::time::Duration {
        #[cfg(unix)]
        {
            let mut ts = libc::timespec { tv_sec: 0, tv_nsec: 0 };
            // SAFETY: `ts` is a valid, writable timespec.
            if unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut ts) } == 0 {
                return std::time::Duration::new(ts.tv_sec as u64, ts.tv_nsec as u32);
            }
        }
        static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
        START.get_or_init(std::time::Instant::now).elapsed()
    }

    /// A pointer move's drag of parts in a relation (the app's four substeps from the drag's start), however far the pointer is:
    /// within a frame for a gear pair, a screw and a train of 16 gears; linkages of 12 and 92 links, with a gear as without one, in a few.
    /// Processor time of the one thread that solves, so other tests and a busy host don't count; the nightly's test build gets [`TEST_BUILD`] times the limits.
    #[test]
    #[ignore = "T2: timing"]
    fn a_related_drag_with_the_pointer_far_off_stays_within_a_frame() {
        let view = DVec3::new(-0.433013, 0.75, -0.5).normalize();
        let way = view.cross(DVec3::new(-0.25, 0.433013, 0.866025)).normalize();
        let z = |o: DVec3| Frame::from_axes(o, DVec3::Z, DVec3::X);
        let related = |bodies: &[SolverBody], mates: &[SolverMate], kind, (mate_a, mate_b): (usize, usize), value_b: usize, ratio: f64| {
            let poses: Vec<Frame> = bodies.iter().map(|b| b.pose).collect();
            let (a, b) = (mate_values(&poses, &mates[mate_a])[0], mate_values(&poses, &mates[mate_b])[value_b]);
            SolverRelation { kind, mate_a, mate_b, ratio, reverse: false, base_a: a, base_b: b, value_a: 0, value_b, a_start: a, turns: 0.0 }
        };
        let train = |n: usize, off: DVec3| {
            let at = |i: usize| DVec3::X * 0.02 * i as f64;
            let mut bodies = vec![body(DVec3::ZERO, true)];
            bodies.extend((0..n).map(|i| body(at(i) + off, false)));
            let mates: Vec<SolverMate> = (0..n).map(|i| SolverMate { flip_primary: true, ..mate(MateType::Revolute, 0, z(at(i)), i + 1, z(-off)) }).collect();
            let relations: Vec<SolverRelation> = (1..n).map(|i| related(&bodies, &mates, RelationKind::Gear, (i - 1, i), 0, 1.0)).collect();
            (bodies, mates, relations)
        };
        let mut cases = Vec::new();
        for (name, off) in [("origin on the axis", DVec3::ZERO), ("origin 360 mm off", DVec3::new(-0.35, 0.05, 0.05))] {
            for n in [2, 8, 16] {
                let (bodies, mates, relations) = train(n, off);
                cases.push((format!("{n} gears, {name}"), bodies, mates, relations, 1, DVec3::new(0.002, 0.001, 0.0) - off, 16.0));
            }
            let bodies = vec![body(DVec3::ZERO, true), body(off, false)];
            let mates = vec![SolverMate { flip_primary: true, ..mate(MateType::Cylindrical, 0, z(DVec3::ZERO), 1, z(-off)) }];
            let relations = vec![related(&bodies, &mates, RelationKind::Screw, (0, 0), 3, 0.01 / std::f64::consts::TAU)];
            cases.push((format!("screw, {name}"), bodies, mates, relations, 1, DVec3::new(0.002, 0.001, 0.0) - off, 16.0));
        }
        for (n, most) in [(12, 50.0), (92, 300.0)] {
            let (bodies, mates) = zigzag_linkage(n);
            let relations = vec![related(&bodies, &mates, RelationKind::Gear, (0, 1), 0, 1.0)];
            cases.push((format!("linkage of {n}, no relation"), bodies.clone(), mates.clone(), Vec::new(), n / 2, DVec3::new(0.01, 0.0, 0.0), most));
            cases.push((format!("linkage of {n}, a gear"), bodies, mates, relations, n / 2, DVec3::new(0.01, 0.0, 0.0), most));
        }
        let pool = rayon::ThreadPoolBuilder::new().num_threads(1).build().expect("a thread");
        let mut slow = Vec::new();
        for (name, start, mates, relations, dragged, local, most) in &cases {
            let most = if cfg!(debug_assertions) { most * TEST_BUILD } else { *most };
            let grab = start[*dragged].pose.transform_point(*local);
            for far in [0.01, 0.1, 1.0, 10.0, 1000.0] {
                let mut times: Vec<f64> = (0..8)
                    .map(|i| {
                        let to = DQuat::from_axis_angle(view, i as f64 * std::f64::consts::TAU / 8.0) * way * far;
                        let mut bodies = start.clone();
                        pool.install(|| {
                            let t = thread_time();
                            for k in 1..=4 {
                                let target = grab + to * (k as f64 / 4.0);
                                solve_with(&mut bodies, mates, relations, &[DragTarget { body: *dragged, local_point: *local, target, along: Some(view) }], false);
                            }
                            (thread_time() - t).as_secs_f64() * 1e3
                        })
                    })
                    .collect();
                times.sort_by(f64::total_cmp);
                println!("move: {name}, pointer {far} m off: median {:.2} ms, worst {:.2} ms", times[4], times[7]);
                if times[7] > most {
                    slow.push(format!("{name}, pointer {far} m off: {:.1} ms", times[7]));
                }
            }
        }
        assert!(slow.is_empty(), "{slow:#?}");
    }

    /// A 1:2 gear (ratio 0.5) driven most of a turn has turned half as far, not back to where it started.
    #[test]
    fn a_half_ratio_gear_follows_its_driver_round() {
        let mut bodies = vec![body(DVec3::ZERO, true), body(DVec3::ZERO, false), body(DVec3::new(0.03, 0.0, 0.0), false)];
        let za = Frame::from_axes(DVec3::ZERO, DVec3::Z, DVec3::X);
        let zb = Frame::from_axes(DVec3::new(0.03, 0.0, 0.0), DVec3::Z, DVec3::X);
        let down = Frame::from_axes(DVec3::ZERO, DVec3::NEG_Z, DVec3::X);
        let mates = vec![mate(MateType::Revolute, 0, za, 1, down), mate(MateType::Revolute, 0, zb, 2, down)];
        let poses0: Vec<Frame> = bodies.iter().map(|b| b.pose).collect();
        let (base_a, base_b) = (mate_values(&poses0, &mates[0])[0], mate_values(&poses0, &mates[1])[0]);
        let rel = vec![SolverRelation { kind: RelationKind::Gear, mate_a: 0, mate_b: 1, ratio: 0.5, reverse: false, base_a, base_b, value_a: 0, value_b: 0, a_start: 0.0, turns: 0.0 }];
        let turned = turn_by_drags(&mut bodies, &mates, &rel, 1, 15f64.to_radians(), 24);
        let poses: Vec<Frame> = bodies.iter().map(|b| b.pose).collect();
        let b = wrap_angle(mate_values(&poses, &mates[1])[0] - base_b);
        let want = wrap_angle(0.5 * turned);
        assert!(turned.abs() > std::f64::consts::PI * 1.5, "the driver turned {}°", turned.to_degrees());
        assert!(wrap_angle(b.abs() - want.abs()).abs() < 1e-3, "the driver turned {}°, the driven gear is at {}°", turned.to_degrees(), b.to_degrees());
    }

    /// The block solver gives the dense Cholesky's answer on a loop of 12 bodies with a chord (fill), and refuses a
    /// matrix that isn't positive definite.
    #[test]
    fn the_block_solver_matches_the_dense_one() {
        let nb = 12;
        let n = nb * 6;
        let mut seed = 7u64;
        let mut rnd = move || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 11) as f64 / (1u64 << 53) as f64 - 0.5
        };
        let pairs: Vec<(usize, usize)> = (0..nb).map(|i| (i, (i + 1) % nb)).chain([(0, 6), (3, 9)]).collect();
        let mut j = DMatrix::<f64>::zeros(pairs.len() * 6 + n, n);
        for (r, &(a, b)) in pairs.iter().enumerate() {
            for row in r * 6..r * 6 + 6 {
                for c in 0..6 {
                    j[(row, a * 6 + c)] = rnd();
                    j[(row, b * 6 + c)] = rnd();
                }
            }
        }
        for i in 0..n {
            j[(pairs.len() * 6 + i, i)] = 1e-3;
        }
        let a = j.transpose() * &j;
        let b = DVector::from_fn(n, |_, _| rnd());
        let dense = a.clone().cholesky().unwrap().solve(&b);
        let ours = solve_spd_blocks(a.clone(), &b).unwrap();
        assert!((&ours - &dense).amax() < 1e-9 * dense.amax(), "{}", (&ours - &dense).amax());
        let mut bad = a.clone();
        bad[(10, 10)] = -1.0;
        assert!(solve_spd_blocks(bad, &b).is_none());
    }

    /// The normal equations over the rows' bodies are the dense JᵀJ and Jᵀr: rows of one body, of two, and a body's
    /// span listed for rows it leaves zero.
    #[test]
    fn the_normal_equations_match_the_dense_ones() {
        let mut seed = 11u64;
        let mut rnd = move || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 11) as f64 / (1u64 << 53) as f64 - 0.5
        };
        // Bodies 0..4; terms (rows 6 each): 0-1, 1-2, 2-3, 3-0, stay 2, and 1-3 with body 3's columns zero.
        let terms: [(&[usize], usize); 6] = [(&[0, 1], 6), (&[1, 2], 6), (&[2, 3], 6), (&[3, 0], 6), (&[2], 6), (&[1, 3], 3)];
        let m: usize = terms.iter().map(|t| t.1).sum();
        let mut jac = DMatrix::<f64>::zeros(m, 24);
        let mut rows: Vec<Vec<(usize, usize)>> = vec![Vec::new(); 4];
        let mut at = 0;
        for (t, (bodies, len)) in terms.iter().enumerate() {
            for &b in *bodies {
                rows[b].push((at, *len));
                if t == 5 && b == 3 {
                    continue;
                }
                for i in at..at + len {
                    for c in 0..6 {
                        jac[(i, b * 6 + c)] = rnd();
                    }
                }
            }
            at += len;
        }
        let r: Vec<f64> = (0..m).map(|_| rnd()).collect();
        let (jtj, g) = normal_equations(&jac, &rows, &r);
        let dense = jac.transpose() * &jac;
        let dg = jac.transpose() * DVector::from_column_slice(&r);
        assert!((&jtj - &dense).amax() < 1e-12, "{}", (&jtj - &dense).amax());
        assert!((&g - &dg).amax() < 1e-12, "{}", (&g - &dg).amax());
    }

    /// A closed planar linkage: ground, then `n` links of 20 mm zig-zagging ±30°, each Revolute (Z) to the next at its
    /// ends, the last back to ground. A middle link can't move alone (its two joints hold it); its group can.
    fn zigzag_linkage(n: usize) -> (Vec<SolverBody>, Vec<SolverMate>) {
        let l = 0.02;
        let z = |o: DVec3| Frame::from_axes(o, DVec3::Z, DVec3::X);
        let mut bodies = vec![body(DVec3::ZERO, true)];
        let mut p = DVec3::ZERO;
        let mut mates = Vec::new();
        for i in 0..n {
            let a = if i % 2 == 0 { 30f64 } else { -30.0 }.to_radians();
            bodies.push(SolverBody { pose: Frame::new(p, DQuat::from_rotation_z(a)), fixed: false });
            let (prev, at) = if i == 0 { (0, z(DVec3::ZERO)) } else { (i, z(DVec3::new(l, 0.0, 0.0))) };
            mates.push(SolverMate { flip_primary: true, ..mate(MateType::Revolute, prev, at, i + 1, z(DVec3::ZERO)) });
            p += DVec3::new(a.cos(), a.sin(), 0.0) * l;
        }
        mates.push(SolverMate { flip_primary: true, ..mate(MateType::Revolute, n, z(DVec3::new(l, 0.0, 0.0)), 0, z(p)) });
        (bodies, mates)
    }

    /// A linkage off its mates goes back by the same least change whichever way its steps are solved.
    #[test]
    fn a_long_linkages_least_change_is_the_dense_one() {
        let (mut bodies, mates) = zigzag_linkage(20);
        for (i, b) in bodies.iter_mut().enumerate().skip(1) {
            let at = |k: usize| ((i * 7 + k * 13) as f64).sin();
            b.pose.origin += DVec3::new(at(0), at(1), at(2)) * 2e-3;
            b.pose.rotation = DQuat::from_scaled_axis(DVec3::new(at(3), at(4), at(5)) * 0.05) * b.pose.rotation;
        }
        let driven = Driven::new(&bodies, &mates);
        let start: Vec<Frame> = bodies.iter().map(|b| b.pose).collect();
        let scale = characteristic_length(&start, &mates);
        let free: Vec<usize> = (1..bodies.len()).collect();
        let terms = (0..mates.len()).map(Term::Mate).collect();
        let problem = Problem { bodies: &bodies, mates: &mates, relations: &[], drags: &[], driven: &driven, terms, scale };
        let anchors: Vec<DVec3> = free.iter().map(|&b| anchor(&problem, b)).collect();
        let mut held = start.clone();
        levenberg_marquardt(&problem, &mut held, &free, scale, false);
        let least = |dense: bool| {
            let mut poses = held.clone();
            least_change_by(&problem, &mut poses, &free, scale, &anchors, dense);
            poses
        };
        let (dense, sparse) = (least(true), least(false));
        let off = |a: &[Frame], b: &[Frame]| {
            a.iter().zip(b).map(|(a, b)| a.origin.distance(b.origin).max(log_rot(a.rotation * b.rotation.inverse()).length())).fold(0.0, f64::max)
        };
        println!("held to least {:.2e}, dense to sparse {:.2e}", off(&held, &dense), off(&dense, &sparse));
        assert!(off(&held, &dense) > 1e-5, "nothing to take back: {:.2e}", off(&held, &dense));
        assert!(off(&dense, &sparse) < 1e-6, "the two end {:.2e} apart", off(&dense, &sparse));
        let mut r = Vec::new();
        residuals(&problem, &sparse, &mut r);
        assert!(r.iter().all(|v| v.abs() < 1e-9), "the mates don't hold");
    }

    /// A drag step of a 92-link closed linkage (the whole group moves) in 300 ms at most (isaac's 93-part group, lead
    /// 11-20); `NOSHAPE_LINKAGE_N` sets the links.
    #[test]
    #[ignore = "T2: timing, release build"]
    fn a_linkage_drag_step_takes_300_ms_at_most() {
        let n: usize = std::env::var("NOSHAPE_LINKAGE_N").ok().and_then(|v| v.parse().ok()).unwrap_or(92);
        let (start, mates) = zigzag_linkage(n);
        let mid = n / 2;
        let local = DVec3::new(0.01, 0.0, 0.0);
        let grab = start[mid].pose.transform_point(local);
        let mut times = Vec::new();
        for i in 1..=20 {
            let target = grab + DVec3::new(0.0, 0.5e-3, 0.0) * i as f64;
            let mut bodies = start.clone();
            let t = std::time::Instant::now();
            let r = solve_with(&mut bodies, &mates, &[], &[DragTarget { body: mid, local_point: local, target, along: Some(DVec3::Z) }], false);
            times.push(t.elapsed().as_secs_f64() * 1e3);
            let got = bodies[mid].pose.transform_point(local);
            println!("step {i}: {:.1} ms, moved {:.3} mm of {:.3}, converged {}", times[i - 1], (got - grab).length() * 1e3, (target - grab).length() * 1e3, r.converged);
        }
        times.sort_by(f64::total_cmp);
        println!("linkage {n}: median {:.1} ms, worst {:.1} ms", times[times.len() / 2], times[times.len() - 1]);
        assert!(times[times.len() / 2] <= 300.0, "a drag step takes {:.0} ms", times[times.len() / 2]);
    }

    /// A loop [`place_tree`] can't close body by body (a saved isaac-ball): Q slides on the ground (a redundant
    /// Parallel makes it placed early), P is Fastened to the ground 1 mm off, X is Fastened to P with a Ball to Q.
    /// Placed in turn, P moves back and X can't follow it and stay on Q; as one block, Q slides back with them.
    #[test]
    fn a_loop_placed_body_by_body_fails_is_solved_as_one_block() {
        let o = |x: f64, y: f64| Frame::new(DVec3::new(x, y, 0.0), DQuat::IDENTITY);
        let along_x = Frame::from_axes(DVec3::ZERO, DVec3::X, DVec3::Y);
        // (A mate's connectors face each other.)
        let facing = |f: Frame| Frame::from_axes(f.origin, -f.z(), f.x());
        let mut bodies = vec![body(DVec3::ZERO, true), body(DVec3::new(0.001, 0.0, 0.0), false), body(DVec3::new(0.001, 0.02, 0.0), false), body(DVec3::new(0.001, 0.0, 0.0), false)];
        let mates = vec![
            mate(MateType::Slider, 0, along_x, 1, facing(along_x)),
            mate(MateType::Parallel, 0, along_x, 1, facing(along_x)),
            mate(MateType::Fastened, 0, o(0.0, 0.02), 2, facing(Frame::default())),
            mate(MateType::Fastened, 2, o(0.0, -0.02), 3, facing(Frame::default())),
            mate(MateType::Ball, 3, Frame::default(), 1, Frame::default()),
        ];
        let driven = Driven::new(&bodies, &mates);
        let (groups, _) = group_terms(&bodies, &mates, &[], &[], true, &driven);
        let (free, terms) = &groups[0];
        let poses: Vec<Frame> = bodies.iter().map(|b| b.pose).collect();
        let problem = Problem { bodies: &bodies, mates: &mates, relations: &[], drags: &[], driven: &driven, terms: terms.clone(), scale: 0.02 };
        let anchors: Vec<DVec3> = free.iter().map(|&b| anchor(&problem, b)).collect();
        let order = tree_order(&problem, &poses, free).expect("a tree order");
        assert!(place_tree(&problem, &mut poses.clone(), &order, free, &anchors, 0.02).is_none(), "placed body by body");
        let mut placed = poses.clone();
        assert!(place_blocks(&problem, &mut placed, free, &anchors, 0.02).is_some(), "placed by block");
        assert!(placed[1..].iter().all(|p| p.origin.length() < 0.021 && p.origin.x.abs() < 1e-7), "{:?}", &placed[1..]);
        let r = solve_with(&mut bodies, &mates, &[], &[], false);
        assert!(r.converged && r.mate_ok.iter().all(|ok| *ok), "{:?}", r.mate_ok);
        assert!(bodies[1..].iter().all(|b| b.pose.origin.x.abs() < 1e-7), "{:?}", bodies.iter().map(|b| b.pose.origin).collect::<Vec<_>>());
    }
}
