//! Surfacing helpers: wrap / unwrap faces between developable surfaces,
//! isocline curves on faces and B-spline surface fitting to points.
//!
//! **Developments.** Planes, cylinders and cones are developable: each has an
//! isometric map to a flat 2D plane ("flat" coordinates). A wrap maps a face
//! from one surface to another by going through both developments with a 2D
//! rigid motion ([`Placement2d`]) in between, so lengths and areas are
//! preserved. Flat coordinates:
//!
//! * plane: `((p - o)·x, (p - o)·y)` with `y = axis × x`;
//! * cylinder: `(R·φ, h)` with `φ` the angle around the axis from `x` and
//!   `h = (p - o)·axis`;
//! * cone: polar development around the apex, `ρ·(cos ψ, sin ψ)` with `ρ` the
//!   slant distance from the apex and `ψ = φ·sin(half_angle)`.
//!
//! Angles around the axis are taken within ±π of a reference angle (the
//! anchor), so a wrapped region must stay within one turn.

use glam::{DMat2, DQuat, DVec2, DVec3};

use crate::error::{KernelError, Result};
use crate::ffi::ffi;
use crate::geom::{Plane, Surface, p3};
use crate::history::OpResult;
use crate::shape::{Shape, ck, list_to_vec, vec_to_list};

fn wrap_pi(mut a: f64) -> f64 {
    use std::f64::consts::PI;
    while a > PI {
        a -= 2.0 * PI;
    }
    while a <= -PI {
        a += 2.0 * PI;
    }
    a
}

/// A developable surface (wrap source or target).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Developable {
    Plane { origin: DVec3, x_dir: DVec3, normal: DVec3 },
    Cylinder { origin: DVec3, axis: DVec3, x_dir: DVec3, radius: f64 },
    /// `radius` is the radius at `origin` (h = 0); it grows along `axis`
    /// (`half_angle` in (0, π/2)).
    Cone { origin: DVec3, axis: DVec3, x_dir: DVec3, radius: f64, half_angle: f64 },
}

impl Developable {
    /// The developable surface a face lies on (plane, cylinder or cone).
    pub fn of_face(face: &Shape) -> Result<Developable> {
        Ok(match face.face_surface()? {
            Surface::Plane(p) => Developable::Plane { origin: p.origin, x_dir: p.unit_x(), normal: p.unit_normal() },
            Surface::Cylinder { origin, axis, x_dir, radius } => Developable::Cylinder { origin, axis: axis.normalize(), x_dir, radius },
            Surface::Cone { origin, axis, x_dir, ref_radius, half_angle, .. } => {
                let (axis, half_angle) = if half_angle < 0.0 { (-axis.normalize(), -half_angle) } else { (axis.normalize(), half_angle) };
                Developable::Cone { origin, axis, x_dir, radius: ref_radius, half_angle }
            }
            _ => return Err(KernelError::invalid("the face is not planar, cylindrical or conical")),
        })
    }

    fn frame(&self) -> (DVec3, DVec3, DVec3, DVec3) {
        let (o, z, x) = match *self {
            Developable::Plane { origin, x_dir, normal } => (origin, normal, x_dir),
            Developable::Cylinder { origin, axis, x_dir, .. } | Developable::Cone { origin, axis, x_dir, .. } => (origin, axis, x_dir),
        };
        let z = z.normalize_or_zero();
        let x = (x - z * x.dot(z)).normalize_or_zero();
        (o, x, z.cross(x), z)
    }

    /// Angle of a point around the axis, within ±π of `ref_angle` (0 for planes).
    pub fn angle_of(&self, p: DVec3, ref_angle: f64) -> f64 {
        if matches!(self, Developable::Plane { .. }) {
            return 0.0;
        }
        let (o, x, y, _) = self.frame();
        let d = p - o;
        ref_angle + wrap_pi(d.dot(y).atan2(d.dot(x)) - ref_angle)
    }

    /// Flat (development) coordinates of a point on (or near) the surface.
    pub fn flat(&self, p: DVec3, ref_angle: f64) -> DVec2 {
        let (o, x, y, z) = self.frame();
        let d = p - o;
        match *self {
            Developable::Plane { .. } => DVec2::new(d.dot(x), d.dot(y)),
            Developable::Cylinder { radius, .. } => DVec2::new(radius * self.angle_of(p, ref_angle), d.dot(z)),
            Developable::Cone { radius, half_angle, .. } => {
                let h = d.dot(z);
                let rr = radius + h * half_angle.tan();
                let rho = rr / half_angle.sin();
                let psi = self.angle_of(p, ref_angle) * half_angle.sin();
                DVec2::new(rho * psi.cos(), rho * psi.sin())
            }
        }
    }

    /// Point on the surface at flat coordinates.
    pub fn point(&self, f: DVec2, ref_angle: f64) -> DVec3 {
        let (o, x, y, z) = self.frame();
        match *self {
            Developable::Plane { .. } => o + x * f.x + y * f.y,
            Developable::Cylinder { radius, .. } => {
                let phi = f.x / radius;
                o + (x * phi.cos() + y * phi.sin()) * radius + z * f.y
            }
            Developable::Cone { radius, half_angle, .. } => {
                let sa = half_angle.sin();
                let rho = f.length();
                let psi_ref = ref_angle * sa;
                let psi = psi_ref + wrap_pi(f.y.atan2(f.x) - psi_ref);
                let phi = psi / sa;
                let rr = rho * sa;
                let h = (rr - radius) / half_angle.tan();
                o + (x * phi.cos() + y * phi.sin()) * rr + z * h
            }
        }
    }

    /// 3D unit directions of the flat X and Y axes at a flat point, and
    /// their cross product (the surface normal of the development's
    /// orientation).
    pub fn flat_axes(&self, f: DVec2, ref_angle: f64) -> (DVec3, DVec3, DVec3) {
        let (_, x, y, z) = self.frame();
        let (ax, ay) = match *self {
            Developable::Plane { .. } => (x, y),
            Developable::Cylinder { radius, .. } => {
                let phi = f.x / radius;
                (-x * phi.sin() + y * phi.cos(), z)
            }
            Developable::Cone { half_angle, .. } => {
                let p = self.point(f, ref_angle);
                let phi = self.angle_of(p, ref_angle);
                let radial = x * phi.cos() + y * phi.sin();
                let circ = -x * phi.sin() + y * phi.cos();
                let genr = radial * half_angle.sin() + z * half_angle.cos();
                let psi = f.y.atan2(f.x);
                (genr * psi.cos() - circ * psi.sin(), genr * psi.sin() + circ * psi.cos())
            }
        };
        (ax, ay, ax.cross(ay))
    }

    /// Flat coordinates of the closest point of the surface to `p`.
    pub fn project(&self, p: DVec3, ref_angle: f64) -> DVec2 {
        match *self {
            Developable::Plane { .. } | Developable::Cylinder { .. } => self.flat(p, ref_angle),
            Developable::Cone { half_angle, .. } => {
                // Closest point on the generator through p's angle.
                let (_, x, y, z) = self.frame();
                let phi = self.angle_of(p, ref_angle);
                let radial = x * phi.cos() + y * phi.sin();
                let genr = radial * half_angle.sin() + z * half_angle.cos();
                let apex = self.apex();
                let s = (p - apex).dot(genr).max(0.0);
                self.flat(apex + genr * s, ref_angle)
            }
        }
    }

    /// Cone apex (the origin for planes and cylinders).
    pub fn apex(&self) -> DVec3 {
        let (o, _, _, z) = self.frame();
        match *self {
            Developable::Cone { radius, half_angle, .. } => o - z * (radius / half_angle.tan()),
            _ => o,
        }
    }

    fn ffi(&self, ref_angle: f64) -> ffi::DevSurf {
        let (o, x, _, z) = self.frame();
        let (kind, radius, half_angle) = match *self {
            Developable::Plane { .. } => (0, 0.0, 0.0),
            Developable::Cylinder { radius, .. } => (1, radius, 0.0),
            Developable::Cone { radius, half_angle, .. } => (2, radius, half_angle),
        };
        ffi::DevSurf { kind, origin: p3(o), axis: p3(z), xdir: p3(x), radius, half_angle, ref_angle }
    }
}

/// 2D rigid motion or reflection between developments: `p' = m·p + t`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement2d {
    pub m: DMat2,
    pub t: DVec2,
}

impl Placement2d {
    pub const IDENTITY: Placement2d = Placement2d { m: DMat2::IDENTITY, t: DVec2::ZERO };

    pub fn apply(&self, p: DVec2) -> DVec2 {
        self.m * p + self.t
    }

    /// The motion taking point `from` with direction `from_dir` to `to` with
    /// direction `to_dir`; a reflection (about `to_dir`) when `mirror`.
    pub fn align(from: DVec2, from_dir: DVec2, to: DVec2, to_dir: DVec2, mirror: bool) -> Placement2d {
        let a = from_dir.normalize_or(DVec2::X);
        let b = to_dir.normalize_or(DVec2::X);
        let rot = |d: DVec2| DMat2::from_cols(d, d.perp());
        let flip = if mirror { DMat2::from_diagonal(DVec2::new(1.0, -1.0)) } else { DMat2::IDENTITY };
        let m = rot(b) * flip * rot(a).transpose();
        Placement2d { m, t: to - m * from }
    }

    /// Rotate by `angle` around `center` after this placement, then translate.
    pub fn then_rotate_shift(&self, center: DVec2, angle: f64, shift: DVec2) -> Placement2d {
        let r = DMat2::from_angle(angle);
        let m = r * self.m;
        let t = r * (self.t - center) + center + shift;
        Placement2d { m, t }
    }
}

/// Map faces lying on `src` onto `dst` through the developments with a 2D
/// placement (see the module doc). `src_ref` / `dst_ref` are the reference
/// angles of the two surfaces (results stay within ±π of `dst_ref`). Plane
/// and cylinder combinations map edges exactly; cones are approximated within
/// `tolerance`. Every result face lies on the exact target surface.
///
/// History: arg 0 = compound of the input faces; each input face and edge
/// `Generated` its image. Output: the face, or a compound of faces in input
/// order.
pub fn wrap_faces(faces: &[Shape], src: &Developable, src_ref: f64, dst: &Developable, dst_ref: f64, placement: &Placement2d, tolerance: f64) -> Result<OpResult> {
    if faces.is_empty() {
        return Err(KernelError::invalid("wrap needs at least one face"));
    }
    let l = vec_to_list(faces);
    let m = placement.m;
    let xf = [m.x_axis.x, m.y_axis.x, m.x_axis.y, m.y_axis.y, placement.t.x, placement.t.y];
    Ok(OpResult::from_ffi(ck(ffi::op_wrap_faces(&l, &src.ffi(src_ref), &dst.ffi(dst_ref), &xf, tolerance))?))
}

/// Isocline curves of a face: where the angle between the face (oriented
/// outward) and `direction` equals `angle`, i.e. `normal·direction =
/// sin(angle)` (a draft angle). Returns edges lying on the face's surface,
/// clipped to the face; with `extend_past_boundary` the curve ends overshoot
/// the face boundary slightly (for splitting the face with [`crate::imprint`]).
pub fn isocline_curves(face: &Shape, direction: DVec3, angle: f64, extend_past_boundary: bool) -> Result<Vec<Shape>> {
    let l = ck(ffi::isocline_edges(face.raw(), p3(direction), angle, extend_past_boundary))?;
    Ok(list_to_vec(&l))
}

/// A B-spline surface as FeatureScript's `BSplineSurface` gives it (std's
/// `bSplineSurface` has already padded the knots and overlapped the control
/// points): `poles[i * nv + j]` is row `i` (along u), column `j` (along v);
/// full knot vectors, repeats written out (`nu + u_degree + 1` and
/// `nv + v_degree + 1` knots); a periodic direction includes its `degree`
/// overlapping rows or columns.
#[derive(Debug, Clone, PartialEq)]
pub struct BSplineSurfaceData {
    pub poles: Vec<DVec3>,
    pub nu: usize,
    pub nv: usize,
    pub weights: Option<Vec<f64>>,
    pub u_knots: Vec<f64>,
    pub v_knots: Vec<f64>,
    pub u_degree: u32,
    pub v_degree: u32,
    pub u_periodic: bool,
    pub v_periodic: bool,
}

/// A curve in a surface's parameter space (FeatureScript's `BSplineCurve` of
/// dimension 2): full knot vector, overlapping poles when periodic.
#[derive(Debug, Clone, PartialEq)]
pub struct BSplineCurve2dData {
    pub poles: Vec<DVec2>,
    pub weights: Option<Vec<f64>>,
    pub knots: Vec<f64>,
    pub degree: u32,
    pub periodic: bool,
}

/// FeatureScript's `opCreateBSplineSurface`: a sheet of the surface, over its
/// whole parameter range, or inside `boundary` (2D curves in its (u, v) space
/// forming one closed loop); with `make_solid`, a solid instead when the sheet
/// encloses a region.
pub fn make_bspline_surface(surface: &BSplineSurfaceData, boundary: &[BSplineCurve2dData], make_solid: bool) -> Result<Shape> {
    let s = ffi::BSplineSurfF {
        poles: surface.poles.iter().flat_map(|p| [p.x, p.y, p.z]).collect(),
        weights: surface.weights.clone().unwrap_or_default(),
        nu: surface.nu as u32,
        nv: surface.nv as u32,
        u_knots: surface.u_knots.clone(),
        v_knots: surface.v_knots.clone(),
        u_degree: surface.u_degree as i32,
        v_degree: surface.v_degree as i32,
        u_periodic: surface.u_periodic,
        v_periodic: surface.v_periodic,
    };
    let b: Vec<ffi::BSpline2dF> = boundary
        .iter()
        .map(|c| ffi::BSpline2dF {
            poles: c.poles.iter().flat_map(|p| [p.x, p.y]).collect(),
            weights: c.weights.clone().unwrap_or_default(),
            knots: c.knots.clone(),
            degree: c.degree as i32,
            periodic: c.periodic,
        })
        .collect();
    Shape::from_res(ffi::bspline_surface_face(&s, &b, make_solid))
}

/// B-spline face approximating a height grid over `frame`:
/// `heights[i * ny + j]` is the height (along the frame normal) at plane
/// coordinates `(x0 + i·dx, y0 + j·dy)`. The face spans the grid.
#[allow(clippy::too_many_arguments)]
pub fn bspline_surface_from_grid(frame: &Plane, x0: f64, dx: f64, y0: f64, dy: f64, heights: &[f64], nx: usize, ny: usize, max_degree: u32, tolerance: f64) -> Result<Shape> {
    grid_face(frame, x0, dx, y0, dy, heights, nx, ny, max_degree, tolerance, &[])
}

#[allow(clippy::too_many_arguments)]
fn grid_face(frame: &Plane, x0: f64, dx: f64, y0: f64, dy: f64, heights: &[f64], nx: usize, ny: usize, max_degree: u32, tolerance: f64, bounds: &[f64]) -> Result<Shape> {
    Shape::from_res(ffi::bspline_grid_face(&frame.ffi(), x0, dx, y0, dy, heights, nx as u32, ny as u32, max_degree as i32, tolerance, bounds))
}

/// Largest distance from the points to the face's surface (within its
/// parameter range).
pub fn max_deviation(face: &Shape, points: &[DVec3]) -> Result<f64> {
    let flat: Vec<f64> = points.iter().flat_map(|p| [p.x, p.y, p.z]).collect();
    ck(ffi::face_max_deviation(face.raw(), &flat))
}

/// Options for [`fit_surface`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SurfaceFitOptions {
    /// Approximation tolerance of the B-spline (meters).
    pub tolerance: f64,
    /// Pass through the points exactly (thin-plate interpolation) instead of
    /// a smoothing local least-squares fit.
    pub interpolate: bool,
    /// Denser grid and higher continuity (smoother, slower).
    pub smooth: bool,
}

impl Default for SurfaceFitOptions {
    fn default() -> Self {
        Self { tolerance: 1e-5, interpolate: true, smooth: false }
    }
}

/// Result of [`fit_surface`].
#[derive(Debug, Clone)]
pub struct SurfaceFit {
    pub face: Shape,
    /// Largest distance from the input points to the surface.
    pub max_deviation: f64,
}

/// Fit a B-spline surface to scattered points (e.g. mesh vertices). The
/// surface is a height field over the points' best-fit plane, spanning
/// their extent. `normals` (point index, normal) constrain the surface's
/// tangent plane at those points (interpolation mode) and orient the result.
pub fn fit_surface(points: &[DVec3], normals: &[(usize, DVec3)], opts: &SurfaceFitOptions) -> Result<SurfaceFit> {
    if points.len() < 3 {
        return Err(KernelError::invalid("at least three points are needed to fit a surface"));
    }
    let n = points.len() as f64;
    let c = points.iter().copied().sum::<DVec3>() / n;
    let mut cov = [[0.0f64; 3]; 3];
    for p in points {
        let d = *p - c;
        let v = [d.x, d.y, d.z];
        for i in 0..3 {
            for j in 0..3 {
                cov[i][j] += v[i] * v[j];
            }
        }
    }
    let (vals, vecs) = jacobi3(cov);
    let mut order = [0usize, 1, 2];
    order.sort_by(|&a, &b| vals[b].total_cmp(&vals[a]));
    let col = |k: usize| DVec3::new(vecs[0][k], vecs[1][k], vecs[2][k]);
    let mut x = col(order[0]).normalize_or_zero();
    let mut z = col(order[2]).normalize_or_zero();
    if vals[order[1]] <= 1e-18 * vals[order[0]].max(1e-300) || x.length() < 0.5 || z.length() < 0.5 {
        return Err(KernelError::invalid("the points are collinear"));
    }
    let avg_n: DVec3 = normals.iter().map(|(_, v)| v.normalize_or_zero()).sum();
    let winding: DVec3 = points.iter().zip(points.iter().cycle().skip(1)).map(|(p, q)| (*p - c).cross(*q - c)).sum();
    let side = if normals.is_empty() || avg_n.dot(z).abs() > 1e-9 * avg_n.length() { avg_n } else { winding };
    if side.dot(z) < 0.0 {
        z = -z;
        x = -x;
    }
    // Live lays the surface's box along the longest side of the points' outline (three of a block's corners: along
    // their long side, 1207.41 mm²; cs-bspline-vary-1203 z5), 5 tolerances wider all round (0.05 mm at 0.01 mm).
    if opts.interpolate {
        x = longest_outline_side(points, &Plane::new(c, z, x)).unwrap_or(x);
    }
    let margin = if opts.interpolate { 5.0 * opts.tolerance } else { 0.0 };
    let frame = Plane::new(c, z, x);
    let local: Vec<(DVec2, f64)> = points.iter().map(|p| (frame.to_local(*p), frame.signed_distance(*p))).collect();
    let (mut lo, mut hi) = (DVec2::splat(f64::INFINITY), DVec2::splat(f64::NEG_INFINITY));
    for (q, _) in &local {
        lo = lo.min(*q);
        hi = hi.max(*q);
    }
    let size = hi - lo;
    if size.x < 1e-12 || size.y < 1e-12 {
        return Err(KernelError::invalid("the points do not span an area"));
    }
    let (lo, hi, size) = (lo - DVec2::splat(margin), hi + DVec2::splat(margin), size + DVec2::splat(2.0 * margin));
    let base = match (opts.interpolate, opts.smooth) {
        (true, true) => 81.0,
        (true, false) => 49.0,
        (false, true) => 41.0,
        (false, false) => 25.0,
    };
    let aspect = size.x / size.y;
    let nx = ((base * aspect.sqrt()).round() as usize).clamp(5, 120);
    let ny = ((base / aspect.sqrt()).round() as usize).clamp(5, 120);
    // One extra cell around the face keeps spline end effects outside it.
    let bounds = [lo.x, hi.x, lo.y, hi.y];
    let (dx, dy) = (size.x / (nx - 3) as f64, size.y / (ny - 3) as f64);
    let lo = lo - DVec2::new(dx, dy);
    let in_plane = normals.iter().any(|(_, v)| v.normalize_or_zero().dot(z).abs() < 0.1);
    if opts.interpolate
        && in_plane
        && points.len() + 2 * normals.len() <= 12
        && let Some(face) = energy_patch(points, normals, &frame, DVec2::new(bounds[0], bounds[2]), DVec2::new(bounds[1], bounds[3]))
    {
        let face = face?;
        let max_deviation = max_deviation(&face, points)?;
        return Ok(SurfaceFit { face, max_deviation });
    }
    if opts.interpolate && points.len() <= 800 && in_plane {
        let xyz = thin_plate_grid3(points, normals, &frame, lo, dx, dy, nx, ny)?;
        let (w, h) = (dx * (nx - 1) as f64, dy * (ny - 1) as f64);
        let fractions = [(bounds[0] - lo.x) / w, (bounds[1] - lo.x) / w, (bounds[2] - lo.y) / h, (bounds[3] - lo.y) / h];
        let face = Shape::from_res(ffi::bspline_grid_face3(&xyz, nx as u32, ny as u32, &fractions))?;
        let max_deviation = max_deviation(&face, points)?;
        return Ok(SurfaceFit { face, max_deviation });
    }
    if opts.interpolate && points.len() <= 800 {
        return fit_thin_plate(&local, normals, points, &frame, lo, dx, dy, nx, ny, opts.tolerance, &bounds);
    }
    let heights = least_squares_grid(&local, lo, dx, dy, nx, ny);
    let face = grid_face(&frame, lo.x, dx, lo.y, dy, &heights, nx, ny, if opts.smooth { 5 } else { 8 }, opts.tolerance.max(1e-9), &bounds)?;
    let max_deviation = max_deviation(&face, points)?;
    Ok(SurfaceFit { face, max_deviation })
}

/// Direction of the longest side of the points' convex outline in the plane of `frame` (the first of equal ones).
fn longest_outline_side(points: &[DVec3], frame: &Plane) -> Option<DVec3> {
    let mut flat: Vec<DVec2> = points.iter().map(|p| frame.to_local(*p)).collect();
    flat.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let half = |on: &mut dyn Iterator<Item = &DVec2>| {
        let mut chain: Vec<DVec2> = Vec::new();
        for p in on {
            while let [.., a, b] = chain.as_slice()
                && (*b - *a).perp_dot(*p - *b) <= 0.0
            {
                chain.pop();
            }
            chain.push(*p);
        }
        chain
    };
    let (lower, upper) = (half(&mut flat.iter()), half(&mut flat.iter().rev()));
    let mut longest: Option<DVec2> = None;
    for side in lower.windows(2).chain(upper.windows(2)).map(|w| w[1] - w[0]) {
        if longest.is_none_or(|l| side.length() > l.length() * (1.0 + 1e-9)) {
            longest = Some(side);
        }
    }
    let side = longest?.try_normalize()?;
    let side = if side.x < 0.0 { -side } else { side };
    Some(frame.unit_x() * side.x + frame.unit_y() * side.y)
}

/// Eigen decomposition of a symmetric 3x3 matrix (cyclic Jacobi). Returns
/// (eigenvalues, eigenvectors as columns).
#[allow(clippy::needless_range_loop)]
fn jacobi3(mut a: [[f64; 3]; 3]) -> ([f64; 3], [[f64; 3]; 3]) {
    let mut v = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..50 {
        let off = a[0][1].abs() + a[0][2].abs() + a[1][2].abs();
        if off < 1e-30 {
            break;
        }
        for (p, q) in [(0, 1), (0, 2), (1, 2)] {
            if a[p][q].abs() < 1e-300 {
                continue;
            }
            let theta = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
            let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
            let t = if theta == 0.0 { 1.0 } else { t };
            let cs = 1.0 / (t * t + 1.0).sqrt();
            let sn = t * cs;
            for k in 0..3 {
                let akp = a[k][p];
                let akq = a[k][q];
                a[k][p] = cs * akp - sn * akq;
                a[k][q] = sn * akp + cs * akq;
            }
            for k in 0..3 {
                let apk = a[p][k];
                let aqk = a[q][k];
                a[p][k] = cs * apk - sn * aqk;
                a[q][k] = sn * apk + cs * aqk;
            }
            for row in v.iter_mut() {
                let vkp = row[p];
                let vkq = row[q];
                row[p] = cs * vkp - sn * vkq;
                row[q] = sn * vkp + cs * vkq;
            }
        }
    }
    ([a[0][0], a[1][1], a[2][2]], v)
}

/// Thin-plate height field through the points, interpolated on the grid. The cubic through the grid nodes misses
/// the thin plate between them; the misses at the sites are fitted and added back until the points are within
/// `tolerance` (live cs105-limit: 3e-4 mm).
#[allow(clippy::too_many_arguments)]
fn fit_thin_plate(local: &[(DVec2, f64)], normals: &[(usize, DVec3)], points: &[DVec3], frame: &Plane, lo: DVec2, dx: f64, dy: f64, nx: usize, ny: usize, tolerance: f64, bounds: &[f64]) -> Result<SurfaceFit> {
    let extent = DVec2::new(dx * (nx - 1) as f64, dy * (ny - 1) as f64).length();
    let (pos, vals): (Vec<DVec2>, Vec<f64>) = thin_plate_sites(local, normals, frame, extent)?.into_iter().unzip();
    let [mut heights] = thin_plate(&pos, [vals.clone()], extent, lo, dx, dy, nx, ny)?;
    let build = |heights: &[f64]| grid_face(frame, lo.x, dx, lo.y, dy, heights, nx, ny, 8, tolerance, bounds);
    let mut face = build(&heights)?;
    let mut dev = max_deviation(&face, points)?;
    for _ in 0..4 {
        if dev <= tolerance * 0.1 {
            break;
        }
        let miss: Vec<f64> = pos.iter().zip(&vals).map(|(q, h)| Ok(h - frame.signed_distance(face.point_at_uv(q.x, q.y)?))).collect::<Result<_>>()?;
        let [fix] = thin_plate(&pos, [miss], extent, lo, dx, dy, nx, ny)?;
        let next: Vec<f64> = heights.iter().zip(&fix).map(|(h, d)| h + d).collect();
        let next_face = build(&next)?;
        let next_dev = max_deviation(&next_face, points)?;
        if next_dev >= dev {
            break;
        }
        (heights, face, dev) = (next, next_face, next_dev);
    }
    Ok(SurfaceFit { face, max_deviation: dev })
}

/// The thin plate's sites: the points plus tangent-plane helper points for normal constraints.
fn thin_plate_sites(local: &[(DVec2, f64)], normals: &[(usize, DVec3)], frame: &Plane, extent: f64) -> Result<Vec<(DVec2, f64)>> {
    let mut sites: Vec<(DVec2, f64)> = local.to_vec();
    let eps = extent * 0.01;
    let z = frame.unit_normal();
    let (ex, ey) = (frame.unit_x(), frame.unit_y());
    for &(i, nrm) in normals {
        let Some(&(q, h)) = local.get(i) else { continue };
        let nz = nrm.dot(z);
        if nz.abs() < 1e-6 {
            return Err(KernelError::invalid("a point normal is parallel to the fitted surface"));
        }
        let (gx, gy) = (-nrm.dot(ex) / nz, -nrm.dot(ey) / nz);
        for (ox, oy) in [(eps, 0.0), (-eps, 0.0), (0.0, eps), (0.0, -eps)] {
            sites.push((q + DVec2::new(ox, oy), h + gx * ox + gy * oy));
        }
    }
    Ok(sites)
}

/// Parametric thin-plate fit: each coordinate in the frame is its own spline
/// over the points' plane coordinates, so a point normal may lie in the plane.
/// The tangent plane at a normal's point is the frame plane turned onto it.
#[allow(clippy::too_many_arguments)]
fn thin_plate_grid3(points: &[DVec3], normals: &[(usize, DVec3)], frame: &Plane, lo: DVec2, dx: f64, dy: f64, nx: usize, ny: usize) -> Result<Vec<f64>> {
    let (ex, ey, ez) = (frame.unit_x(), frame.unit_y(), frame.unit_normal());
    let mut sites: Vec<(DVec2, DVec3)> = points.iter().map(|p| (frame.to_local(*p), frame.to_local(*p).extend(frame.signed_distance(*p)))).collect();
    let extent = DVec2::new(dx * (nx - 1) as f64, dy * (ny - 1) as f64).length();
    let eps = extent * 0.01;
    for &(i, nrm) in normals {
        let Some(&(q, l)) = sites.get(i) else { continue };
        let n = DVec3::new(nrm.dot(ex), nrm.dot(ey), nrm.dot(ez)).normalize_or_zero();
        let turn = if n.z < -1.0 + 1e-12 { DQuat::from_rotation_x(std::f64::consts::PI) } else { DQuat::from_rotation_arc(DVec3::Z, n) };
        for o in [DVec2::new(eps, 0.0), DVec2::new(-eps, 0.0), DVec2::new(0.0, eps), DVec2::new(0.0, -eps)] {
            sites.push((q + o, l + turn * o.extend(0.0)));
        }
    }
    let (pos, vals): (Vec<DVec2>, Vec<DVec3>) = sites.into_iter().unzip();
    let cols = [vals.iter().map(|v| v.x).collect(), vals.iter().map(|v| v.y).collect(), vals.iter().map(|v| v.z).collect()];
    let [x, y, z] = thin_plate(&pos, cols, extent, lo, dx, dy, nx, ny)?;
    Ok((0..x.len()).map(|k| frame.to_world(DVec2::new(x[k], y[k])) + ez * z[k]).flat_map(|p| [p.x, p.y, p.z]).collect())
}

/// PROVISIONAL (lead 12-03; live's rule unknown): (μ, |Su|, |Sv|) fitted to live's cs-bspline-1203 and
/// cs-bspline-vary-1203 takes. With r the points' extent along the Normals over their extent across them, the
/// bending weight is 1.5241 r^0.7596 and the tangent turned off the plane 2.1465 r^0.3575 long (the other 1.005);
/// two or more Normals scale both by the two-Normal take. Within 2.2 % of live's area on all six takes.
fn provisional_energy_fit(normals: &[DVec3], size: DVec2) -> (f64, f64, f64) {
    let count = normals.len().max(1) as f64;
    let (nx2, ny2) = normals.iter().fold((0.0, 0.0), |(x, y), n| (x + n.x * n.x / count, y + n.y * n.y / count));
    let w = nx2 - ny2;
    let r = (size.x.max(1e-9) / size.y.max(1e-9)).powf(w);
    let several = normals.len() > 1;
    let mu = 1.5241 * r.powf(0.7596) * if several { 0.78699 } else { 1.0 };
    let turned = 2.1465 * r.powf(0.3575) * if several { 0.86212 } else { 1.0 };
    (mu.powf(w), 1.005 + (turned - 1.005) * nx2, 1.005 + (turned - 1.005) * ny2)
}

/// Live's Constrained surface with a Normal in the points' plane: one bicubic 5 x 5 patch over the surface's box,
/// the minimiser of ∫|Suu|² + μ|Suv|² + μ²|Svv|²
/// through the points, with Su and Sv fixed at each Normal's point (the frame turned onto the Normal).
/// `None` when the system is singular.
fn energy_patch(points: &[DVec3], normals: &[(usize, DVec3)], frame: &Plane, lo: DVec2, hi: DVec2) -> Option<Result<Shape>> {
    const N: usize = 5;
    let (ex, ey, ez) = (frame.unit_x(), frame.unit_y(), frame.unit_normal());
    let in_plane_normals: Vec<DVec3> = normals.iter().map(|(_, n)| DVec3::new(n.dot(ex), n.dot(ey), n.dot(ez)).normalize_or_zero()).collect();
    let (mu, su, sv) = provisional_energy_fit(&in_plane_normals, hi - lo);
    let knots = |a: f64, b: f64| vec![a, a, a, a, (a + b) / 2.0, b, b, b, b];
    let (ku, kv) = (knots(lo.x, hi.x), knots(lo.y, hi.y));
    let row = |q: DVec2, du: usize, dv: usize| -> [f64; N * N] {
        let (bu, bv) = (bspline_basis(&ku, q.x, du), bspline_basis(&kv, q.y, dv));
        std::array::from_fn(|k| bu[k / N] * bv[k % N])
    };
    let mut cons: Vec<([f64; N * N], DVec3)> = Vec::new();
    let local = |p: DVec3| frame.to_local(p);
    for p in points {
        cons.push((row(local(*p), 0, 0), local(*p).extend(frame.signed_distance(*p))));
    }
    for &(i, nrm) in normals {
        let Some(p) = points.get(i) else { continue };
        let n = DVec3::new(nrm.dot(ex), nrm.dot(ey), nrm.dot(ez)).normalize_or_zero();
        let turn = if n.z < -1.0 + 1e-12 { DQuat::from_rotation_x(std::f64::consts::PI) } else { DQuat::from_rotation_arc(DVec3::Z, n) };
        cons.push((row(local(*p), 1, 0), turn * DVec3::X * su));
        cons.push((row(local(*p), 0, 1), turn * DVec3::Y * sv));
    }
    let gauss = [(-0.861_136_311_594_052_6, 0.347_854_845_137_453_9), (-0.339_981_043_584_856_3, 0.652_145_154_862_546_1), (0.339_981_043_584_856_3, 0.652_145_154_862_546_1), (0.861_136_311_594_052_6, 0.347_854_845_137_453_9)];
    let spans = |a: f64, b: f64| [(a, (a + b) / 2.0), ((a + b) / 2.0, b)];
    let size = N * N + cons.len();
    let mut k = vec![0.0; size * size];
    for (u0, u1) in spans(lo.x, hi.x) {
        for (v0, v1) in spans(lo.y, hi.y) {
            for (gu, wu) in gauss {
                for (gv, wv) in gauss {
                    let q = DVec2::new((u0 + u1) / 2.0 + (u1 - u0) / 2.0 * gu, (v0 + v1) / 2.0 + (v1 - v0) / 2.0 * gv);
                    let w = wu * wv * (u1 - u0) * (v1 - v0) / 4.0;
                    for (du, dv, c) in [(2, 0, 1.0), (1, 1, mu), (0, 2, mu * mu)] {
                        let r = row(q, du, dv);
                        for a in 0..N * N {
                            for b in 0..N * N {
                                k[a * size + b] += w * c * r[a] * r[b];
                            }
                        }
                    }
                }
            }
        }
    }
    for (m, (r, _)) in cons.iter().enumerate() {
        for a in 0..N * N {
            k[a * size + N * N + m] = r[a];
            k[(N * N + m) * size + a] = r[a];
        }
    }
    let coord = |f: fn(DVec3) -> f64| {
        let mut b = vec![0.0; size];
        for (m, (_, v)) in cons.iter().enumerate() {
            b[N * N + m] = f(*v);
        }
        solve_dense(&mut k.clone(), &mut b, size)
    };
    let (x, y, h) = (coord(|v| v.x)?, coord(|v| v.y)?, coord(|v| v.z)?);
    let poles = (0..N * N).map(|q| frame.to_world(DVec2::new(x[q], y[q])) + ez * h[q]).collect();
    let surface = BSplineSurfaceData { poles, nu: N, nv: N, weights: None, u_knots: ku.clone(), v_knots: kv.clone(), u_degree: 3, v_degree: 3, u_periodic: false, v_periodic: false };
    Some(make_bspline_surface(&surface, &[], false))
}

/// The `deriv`-th derivative of every basis function of an open knot vector (degree = knots - poles - 1 = 3 here) at `t`.
fn bspline_basis(knots: &[f64], t: f64, deriv: usize) -> Vec<f64> {
    fn n(k: &[f64], i: usize, p: usize, r: usize, t: f64) -> f64 {
        if p == 0 {
            if r > 0 {
                return 0.0;
            }
            let last = k[i + 1] == k[k.len() - 1] && k[i] < k[i + 1] && t >= k[i + 1];
            return if (k[i] <= t && t < k[i + 1]) || last { 1.0 } else { 0.0 };
        }
        let left = |a: f64, b: f64| if b - a > 0.0 { 1.0 / (b - a) } else { 0.0 };
        if r == 0 {
            let a = if k[i + p] > k[i] { (t - k[i]) / (k[i + p] - k[i]) } else { 0.0 };
            let b = if k[i + p + 1] > k[i + 1] { (k[i + p + 1] - t) / (k[i + p + 1] - k[i + 1]) } else { 0.0 };
            return a * n(k, i, p - 1, 0, t) + b * n(k, i + 1, p - 1, 0, t);
        }
        p as f64 * (left(k[i], k[i + p]) * n(k, i, p - 1, r - 1, t) - left(k[i + 1], k[i + p + 1]) * n(k, i + 1, p - 1, r - 1, t))
    }
    (0..knots.len() - 4).map(|i| n(knots, i, 3, deriv, t)).collect()
}

/// Thin-plate splines through `values` at the sites (coincident sites keep
/// the first), sampled on the grid, one per value column.
#[allow(clippy::too_many_arguments)]
fn thin_plate<const K: usize>(pos: &[DVec2], values: [Vec<f64>; K], extent: f64, lo: DVec2, dx: f64, dy: f64, nx: usize, ny: usize) -> Result<[Vec<f64>; K]> {
    let mut uniq: Vec<usize> = Vec::new();
    for (k, p) in pos.iter().enumerate() {
        if !uniq.iter().any(|&u| (pos[u] - *p).length() < extent * 1e-9) {
            uniq.push(k);
        }
    }
    let n = uniq.len();
    let phi = |r: f64| if r < 1e-300 { 0.0 } else { r * r * r.ln() };
    let m = n + 3;
    let mut a = vec![0.0f64; m * m];
    for (i, &si) in uniq.iter().enumerate() {
        for (j, &sj) in uniq.iter().enumerate() {
            a[i * m + j] = phi((pos[si] - pos[sj]).length());
        }
        for (k, v) in [1.0, pos[si].x, pos[si].y].into_iter().enumerate() {
            a[i * m + n + k] = v;
            a[(n + k) * m + i] = v;
        }
    }
    let solve = |col: &Vec<f64>| -> Result<Vec<f64>> {
        let mut b = vec![0.0f64; m];
        for (i, &si) in uniq.iter().enumerate() {
            b[i] = col[si];
        }
        let w = solve_dense(&mut a.clone(), &mut b, m).ok_or_else(|| KernelError::invalid("the points cannot be interpolated (duplicates or degenerate layout)"))?;
        let mut out = Vec::with_capacity(nx * ny);
        for i in 0..nx {
            for j in 0..ny {
                let q = lo + DVec2::new(dx * i as f64, dy * j as f64);
                let mut h = w[n] + w[n + 1] * q.x + w[n + 2] * q.y;
                for (k, &s) in uniq.iter().enumerate() {
                    h += w[k] * phi((q - pos[s]).length());
                }
                out.push(h);
            }
        }
        Ok(out)
    };
    let mut out: [Vec<f64>; K] = std::array::from_fn(|_| Vec::new());
    for (o, col) in out.iter_mut().zip(&values) {
        *o = solve(col)?;
    }
    Ok(out)
}

/// Gaussian elimination with partial pivoting (in place); `None` if singular.
fn solve_dense(a: &mut [f64], b: &mut [f64], n: usize) -> Option<Vec<f64>> {
    let scale = a.iter().fold(0.0f64, |s, v| s.max(v.abs())).max(1e-300);
    for col in 0..n {
        let piv = (col..n).max_by(|&i, &j| a[i * n + col].abs().total_cmp(&a[j * n + col].abs()))?;
        if a[piv * n + col].abs() < scale * 1e-14 {
            return None;
        }
        if piv != col {
            for k in 0..n {
                a.swap(col * n + k, piv * n + k);
            }
            b.swap(col, piv);
        }
        let d = a[col * n + col];
        for r in col + 1..n {
            let f = a[r * n + col] / d;
            if f == 0.0 {
                continue;
            }
            for k in col..n {
                a[r * n + k] -= f * a[col * n + k];
            }
            b[r] -= f * b[col];
        }
    }
    let mut x = vec![0.0; n];
    for r in (0..n).rev() {
        let mut s = b[r];
        for k in r + 1..n {
            s -= a[r * n + k] * x[k];
        }
        x[r] = s / a[r * n + r];
    }
    x.iter().all(|v| v.is_finite()).then_some(x)
}

/// Local weighted least-squares plane fit at every grid node (smooths noise;
/// suited to dense mesh vertices).
fn least_squares_grid(local: &[(DVec2, f64)], lo: DVec2, dx: f64, dy: f64, nx: usize, ny: usize) -> Vec<f64> {
    let cell = dx.max(dy);
    // Bucket the points.
    let bx = nx + 1;
    let by = ny + 1;
    let mut buckets: Vec<Vec<usize>> = vec![Vec::new(); bx * by];
    let key = |q: DVec2| {
        let i = (((q.x - lo.x) / dx).floor().max(0.0) as usize).min(bx - 1);
        let j = (((q.y - lo.y) / dy).floor().max(0.0) as usize).min(by - 1);
        (i, j)
    };
    for (k, (q, _)) in local.iter().enumerate() {
        let (i, j) = key(*q);
        buckets[i * by + j].push(k);
    }
    let mut out = Vec::with_capacity(nx * ny);
    for i in 0..nx {
        for j in 0..ny {
            let q = lo + DVec2::new(dx * i as f64, dy * j as f64);
            let mut reach = 2usize;
            let h = loop {
                let radius = cell * reach as f64;
                let sigma = radius * 0.5;
                // Weighted normal equations for h = a + b*x + c*y (x, y relative to q).
                let mut m = [[0.0f64; 3]; 3];
                let mut r = [0.0f64; 3];
                let mut count = 0;
                let (ci, cj) = key(q);
                for bi in ci.saturating_sub(reach)..=(ci + reach).min(bx - 1) {
                    for bj in cj.saturating_sub(reach)..=(cj + reach).min(by - 1) {
                        for &k in &buckets[bi * by + bj] {
                            let (p, hp) = local[k];
                            let d = p - q;
                            let dist = d.length();
                            if dist > radius {
                                continue;
                            }
                            let w = (-(dist * dist) / (2.0 * sigma * sigma)).exp();
                            let v = [1.0, d.x, d.y];
                            for a in 0..3 {
                                for b in 0..3 {
                                    m[a][b] += w * v[a] * v[b];
                                }
                                r[a] += w * v[a] * hp;
                            }
                            count += 1;
                        }
                    }
                }
                if count >= 3 {
                    let mut a = vec![m[0][0], m[0][1], m[0][2], m[1][0], m[1][1], m[1][2], m[2][0], m[2][1], m[2][2]];
                    let mut b = r.to_vec();
                    if let Some(x) = solve_dense(&mut a, &mut b, 3) {
                        break x[0];
                    }
                    if m[0][0] > 0.0 {
                        break r[0] / m[0][0];
                    }
                }
                if reach > nx.max(ny) * 2 {
                    break 0.0;
                }
                reach *= 2;
            };
            out.push(h);
        }
    }
    out
}
