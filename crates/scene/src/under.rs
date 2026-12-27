//! Which part shows at a place of the view: what a text drawn over the scene lies on.

use glam::{DVec2, DVec3};
use noshape_model::display::{BodyDisplay, MeshBuffers};
use noshape_render::{Camera, Projection};
use rayon::prelude::*;

/// Triangles looked at in one go.
const CHUNK: usize = 8192;

/// Per place (px of a `size` view), which of `bodies` shows there: the nearest shaded one, without what `cut` takes away.
pub fn bodies_at(bodies: &[BodyDisplay], camera: &Camera, size: DVec2, places: &[DVec2], cut: &(dyn Fn(DVec3) -> bool + Sync)) -> Vec<Option<usize>> {
    let mut nearest = vec![(f64::INFINITY, None); places.len()];
    if places.is_empty() || size.min_element() <= 0.0 {
        return vec![None; places.len()];
    }
    for (i, b) in bodies.iter().enumerate().filter(|(_, b)| !b.hidden && b.color[3] >= 0.999) {
        let near = places_near(b, camera, size, places);
        if near.is_empty() {
            continue;
        }
        for (k, along) in hits(&b.mesh, camera, size, &near, cut) {
            if along < nearest[k].0 {
                nearest[k] = (along, Some(i));
            }
        }
    }
    nearest.into_iter().map(|(_, b)| b).collect()
}

/// The places a body's box may cover.
fn places_near(b: &BodyDisplay, camera: &Camera, size: DVec2, places: &[DVec2]) -> Vec<(usize, DVec2)> {
    let all = || places.iter().copied().enumerate().collect::<Vec<_>>();
    let Some((lo, hi)) = b.bounds else { return all() };
    let radius = (hi - lo).length();
    let corners = (0..8).map(|k| DVec3::new([lo.x, hi.x][k & 1], [lo.y, hi.y][k >> 1 & 1], [lo.z, hi.z][k >> 2]));
    let Some(seen) = corners.map(|c| camera.project(c, size, radius)).collect::<Option<Vec<_>>>() else { return all() };
    let (a, z) = seen.iter().fold((seen[0], seen[0]), |(a, z), p| (a.min(*p), z.max(*p)));
    places.iter().copied().enumerate().filter(|(_, p)| p.cmpge(a - 1.0).all() && p.cmple(z + 1.0).all()).collect()
}

/// Per place met, how far along its ray the mesh is first.
fn hits(mesh: &MeshBuffers, camera: &Camera, size: DVec2, places: &[(usize, DVec2)], cut: &(dyn Fn(DVec3) -> bool + Sync)) -> Vec<(usize, f64)> {
    let (right, up, forward, eye) = (camera.right(), camera.up(), camera.forward(), camera.eye());
    let flat = camera.projection == Projection::Orthographic;
    // Across the view, per unit of depth in perspective: where a triangle and a ray meet or can't.
    let across = |v: DVec3| {
        let w = if flat { 1.0 } else { v.dot(forward) };
        (w > 0.0).then(|| DVec2::new(v.dot(right), v.dot(up)) / w)
    };
    // From left to right, so that a triangle meets only those it spans.
    let mut rays: Vec<(DVec2, usize, DVec3, DVec3)> = places
        .iter()
        .map(|(k, p)| (*k, camera.ray(*p, size)))
        .filter_map(|(k, (o, d))| Some((across(if flat { o - eye } else { d })?, k, o, d)))
        .collect();
    rays.sort_by(|a, b| a.0.x.total_cmp(&b.0.x));
    let corner = |i: u32| mesh.positions.get(i as usize).map(|p| glam::Vec3::from(*p).as_dvec3());
    mesh.indices
        .par_chunks(CHUNK * 3)
        .map(|part| {
            let mut first = vec![f64::INFINITY; rays.len()];
            for [a, b, c] in part.as_chunks::<3>().0 {
                let (Some(a), Some(b), Some(c)) = (corner(*a), corner(*b), corner(*c)) else { continue };
                // One with a corner behind the eye may show anywhere.
                let bounds = across(a - eye).zip(across(b - eye)).zip(across(c - eye)).map(|((a, b), c)| (a.min(b).min(c), a.max(b).max(c)));
                let from = bounds.map_or(0, |(lo, _)| rays.partition_point(|r| r.0.x < lo.x));
                for (k, (at, _, o, d)) in rays.iter().enumerate().skip(from) {
                    if bounds.is_some_and(|(_, hi)| at.x > hi.x) {
                        break;
                    }
                    if bounds.is_some_and(|(lo, hi)| at.y < lo.y || at.y > hi.y) {
                        continue;
                    }
                    if let Some(t) = crate::camera_ops::ray_triangle(*o, *d, a, b, c).filter(|t| *t < first[k] && !cut(*o + *d * *t)) {
                        first[k] = t;
                    }
                }
            }
            first
        })
        .reduce(|| vec![f64::INFINITY; rays.len()], |a, b| a.iter().zip(&b).map(|(a, b)| a.min(*b)).collect())
        .into_iter()
        .zip(&rays)
        .filter(|(t, _)| t.is_finite())
        .map(|(t, ray)| (ray.1, t))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use noshape_model::display::BodyKind;
    use noshape_model::reference::{BodyId, FeatureId};
    use std::sync::Arc;

    const SIZE: DVec2 = DVec2::new(400.0, 400.0);

    /// A square of `half` round the z axis at height `z`, looked down on by the default test camera.
    fn square(half: f32, z: f32) -> BodyDisplay {
        let positions = vec![[-half, -half, z], [half, -half, z], [half, half, z], [-half, half, z]];
        let mesh = MeshBuffers { normals: vec![[0.0, 0.0, 1.0]; 4], positions, indices: vec![0, 1, 2, 0, 2, 3], face_ranges: vec![(0, 6)], ..Default::default() };
        let (h, z) = (f64::from(half), f64::from(z));
        BodyDisplay {
            id: BodyId { feature: FeatureId(1), index: 0 },
            name: String::new(),
            kind: BodyKind::Solid,
            color: [0.5, 0.5, 0.5, 1.0],
            hidden: false,
            mesh: Arc::new(mesh),
            coarser: Vec::new(),
            levels_from: 0,
            face_refs: Vec::new(),
            edge_refs: Vec::new(),
            vertex_refs: Vec::new(),
            bounds: Some((DVec3::new(-h, -h, z), DVec3::new(h, h, z))),
            composite: None,
            is_mesh: false,
            face_colors: Vec::new(),
        }
    }

    #[test]
    fn the_nearest_shown_part_lies_under_a_place() {
        let bodies = [square(0.03, 0.0), square(0.01, 0.01)];
        for projection in [Projection::Orthographic, Projection::Perspective] {
            let camera = Camera { target: DVec3::ZERO, rotation: glam::DQuat::IDENTITY, distance: 0.2, projection, ..Camera::default() };
            let place = |x: f64, z: f64| camera.project(DVec3::new(x, 0.001, z), SIZE, 0.1).unwrap();
            let places = [place(0.0, 0.01), place(0.02, 0.0), place(0.05, 0.0), DVec2::NAN];
            let under = |bodies: &[BodyDisplay], cut: &(dyn Fn(DVec3) -> bool + Sync)| bodies_at(bodies, &camera, SIZE, &places, cut);
            assert_eq!(under(&bodies, &|_| false), [Some(1), Some(0), None, None], "{projection:?}");
            assert_eq!(under(&bodies, &|p| p.z > 0.005), [Some(0), Some(0), None, None], "{projection:?}: the upper one cut away");
            let mut hidden = bodies.clone();
            hidden[1].hidden = true;
            hidden[0].color[3] = 0.3;
            assert_eq!(under(&hidden, &|_| false), [None; 4], "{projection:?}: neither a hidden part nor one seen through");
        }
    }
}
