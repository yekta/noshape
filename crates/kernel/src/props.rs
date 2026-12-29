//! Mass properties and measurement.

use glam::{DMat3, DVec3};
use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::ffi::ffi;
use crate::geom::v3;
use crate::shape::{Shape, ck};

/// Global properties of a shape (GProp / BRepGProp).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MassProperties {
    /// Volume (solids), area (faces) or length (edges), depending on the query.
    pub mass: f64,
    /// Center of mass (centroid).
    pub center: DVec3,
    /// Inertia tensor about the center of mass (unit density).
    pub inertia: DMat3,
}

fn conv(p: ffi::PropsF) -> MassProperties {
    let m = p.inertia;
    MassProperties {
        mass: p.mass,
        center: v3(p.center),
        // Row-major from C++ -> column-major glam (tensor is symmetric anyway).
        inertia: DMat3::from_cols_array(&m).transpose(),
    }
}

/// Volume properties of solids (mass = volume).
pub fn volume_properties(shape: &Shape) -> Result<MassProperties> {
    Ok(conv(ck(ffi::props_volume(shape.raw()))?))
}

/// A solid's centre by plain Gauss integration: within a hair of [`volume_properties`]' centre and much faster on
/// free-form faces; for placing a piece (which side of a tool, in what order), never for mass properties shown.
pub fn volume_centre_estimate(shape: &Shape) -> Result<DVec3> {
    Ok(v3(ck(ffi::props_volume_centre_estimate(shape.raw()))?))
}

/// A solid's volume by plain Gauss integration (as [`volume_centre_estimate`]): for telling a part from nothing,
/// never for the volume shown.
pub fn volume_estimate(shape: &Shape) -> Result<f64> {
    ck(ffi::props_volume_estimate(shape.raw()))
}

/// The area of a shape's faces by plain Gauss integration (as [`volume_estimate`]): for telling a film from a part,
/// never for the area shown.
pub fn area_estimate(shape: &Shape) -> Result<f64> {
    ck(ffi::props_area_estimate(shape.raw()))
}

/// What `shape`'s faces add to a volume, measured from `o` (as [`Tessellation::volume_about`](crate::Tessellation) of
/// their mesh).
pub fn faces_volume_about(shape: &Shape, o: DVec3) -> Result<f64> {
    ck(ffi::faces_volume_about(shape.raw(), o.x, o.y, o.z))
}

/// The volume `b` has more than `a`, from the faces they don't share only (exact where a Boolean left most faces as
/// they were, and fast there).
pub fn volume_change(a: &Shape, b: &Shape) -> Result<f64> {
    ck(ffi::volume_change(a.raw(), b.raw()))
}

/// [`volume_change`] with each face's term to `eps` of itself, and what the sum can be off by; None past `most` changed
/// faces.
pub fn volume_change_within(a: &Shape, b: &Shape, eps: f64, most: usize) -> Result<Option<(f64, f64)>> {
    Ok(<[f64; 2]>::try_from(ck(ffi::volume_change_within(a.raw(), b.raw(), eps, most))?).ok().map(|[change, error]| (change, error)))
}

/// How far the faces `b` has for `a`'s are from closing it, as a volume (0 where they close): quick, no mesh.
pub fn closing_error(a: &Shape, b: &Shape, fine: i32) -> Result<f64> {
    ck(ffi::closing_error(a.raw(), b.raw(), fine))
}

/// [`volume_change`] by plain Gauss integration: loose on B-spline faces, quick where every face is new (a whole
/// part's exact integral can take seconds on offset surfaces).
pub fn volume_change_estimate(a: &Shape, b: &Shape) -> Result<f64> {
    ck(ffi::volume_change_estimate(a.raw(), b.raw()))
}

/// [`volume_properties`] with the centre of mass and inertia integrated
/// tighter (the mass properties shown; slower, not cached).
pub fn mass_properties(shape: &Shape) -> Result<MassProperties> {
    Ok(conv(ck(ffi::props_volume_precise(shape.raw()))?))
}

/// Surface properties (mass = area) of faces/shells/solids.
pub fn surface_properties(shape: &Shape) -> Result<MassProperties> {
    Ok(conv(ck(ffi::props_surface(shape.raw()))?))
}

/// Which mass properties [`mass_property_bounds`] bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropsKind {
    /// [`mass_properties`] (solids: volume).
    Volume = 0,
    /// [`surface_properties`] (area).
    Surface = 1,
    /// [`linear_properties`] (length).
    Linear = 2,
}

/// The calculation variance of the mass properties of `kind` (Mass properties › Show calculation variance): for each
/// value (mass, centre components, inertia entries) a bound on its error, from a second, coarser integration.
/// Costs about two integrations.
pub fn mass_property_bounds(shape: &Shape, kind: PropsKind) -> Result<MassProperties> {
    Ok(conv(ck(ffi::props_bounds(shape.raw(), kind as u8))?))
}

/// Linear properties (mass = length) of edges/wires.
pub fn linear_properties(shape: &Shape) -> Result<MassProperties> {
    Ok(conv(ck(ffi::props_linear(shape.raw()))?))
}

impl Shape {
    /// Volume of the solids in the shape.
    pub fn volume(&self) -> Result<f64> {
        Ok(volume_properties(self)?.mass)
    }
}

/// Minimum distance between two shapes.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Distance {
    pub distance: f64,
    /// Closest point on the first shape.
    pub point_a: DVec3,
    /// Closest point on the second shape.
    pub point_b: DVec3,
    /// Number of solutions found (the first is returned).
    pub solutions: u32,
}

/// Minimum distance with closest points (BRepExtrema_DistShapeShape).
pub fn distance(a: &Shape, b: &Shape) -> Result<Distance> {
    let d = ck(ffi::min_distance(a.raw(), b.raw()))?;
    Ok(Distance { distance: d.distance, point_a: v3(d.p1), point_b: v3(d.p2), solutions: d.count.max(0) as u32 })
}

/// Whether a face lies on the faces of `on` within `tol`, facing the same way: its outline's points on their edges, and
/// inside it the same B-spline, or the middle of each of its knot spans on them. `false` where that can't be shown
/// (another B-spline of more than 32 spans a direction).
pub fn face_lies_on(f: &Shape, on: &Shape, tol: f64) -> Result<bool> {
    ck(ffi::face_lies_on(f.raw(), on.raw(), tol))
}

/// Distances from points to a shape, each as [`distance`]'s from a vertex there, its faces' and edges' extrema built
/// once for all of them.
pub fn point_distances(points: &[DVec3], s: &Shape) -> Result<Vec<f64>> {
    let xyz: Vec<f64> = points.iter().flat_map(|p| [p.x, p.y, p.z]).collect();
    ck(ffi::point_distances(s.raw(), &xyz))
}

/// The minimum distance between two parts with closest points, as [`distance`]'s within its tolerance, without measuring
/// every pair of their faces (Measure: two bodies of many free-form faces).
pub fn part_distance(a: &Shape, b: &Shape) -> Result<Distance> {
    let d = ck(ffi::part_distance(a.raw(), b.raw()))?;
    Ok(Distance { distance: d.distance, point_a: v3(d.p1), point_b: v3(d.p2), solutions: d.count.max(0) as u32 })
}

/// Whether two shapes come within `tol` of each other (only the faces whose boxes meet are measured, until the
/// first that does): a contact test that stays quick on parts far apart in most places.
pub fn touching(a: &Shape, b: &Shape, tol: f64) -> Result<bool> {
    ck(ffi::shapes_touch(a.raw(), b.raw(), tol))
}

/// A copy of `s` (sharing its geometry) whose faces carry meshes of `deflection`, for [`touching_meshed`] against many
/// shapes without meshing `s` again each time.
pub fn touch_mesh(s: &Shape, deflection: f64) -> Result<Shape> {
    Shape::from_res(ffi::touch_mesh(s.raw(), deflection))
}

/// [`touching`] of `meshed` (from [`touch_mesh`] with `deflection`) and `b`.
pub fn touching_meshed(meshed: &Shape, deflection: f64, b: &Shape, tol: f64) -> Result<bool> {
    ck(ffi::shapes_touch_meshed(meshed.raw(), deflection, b.raw(), tol))
}

/// Angle (radians, 0..π) between planar faces (normals) and/or linear edges
/// (directions). For a plane and a line, the angle between line and plane.
pub fn angle_between(a: &Shape, b: &Shape) -> Result<f64> {
    ck(ffi::angle_between(a.raw(), b.raw()))
}
