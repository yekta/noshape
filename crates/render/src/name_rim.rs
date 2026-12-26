//! When a plane's name gets its rim ([`Instance::over_parts`]): only while the name crosses a part on screen.
use crate::ground_shadow::Outer;
use glam::{Mat4, Vec2, Vec3, Vec4Swizzles};

/// Whether the rectangle `(lo, hi)` (in its own plane, placed by `place`) meets a part on screen, each given by its
/// outermost points and its place. Both places end in clip space; `size` is the view's, in pixels.
pub(crate) fn crosses<'a>((lo, hi): (Vec3, Vec3), place: Mat4, mut parts: impl Iterator<Item = (&'a Outer, Mat4)>, size: Vec2) -> bool {
    let project = |m: &Mat4, p: Vec3| {
        let c = *m * p.extend(1.0);
        (c.w > 1e-6).then(|| c.xy() / c.w * size * 0.5)
    };
    let corners = [lo, Vec3::new(hi.x, lo.y, lo.z), hi, Vec3::new(lo.x, hi.y, lo.z)].map(|p| project(&place, p));
    let [Some(a), Some(b), Some(c), Some(d)] = corners else { return false };
    let name = [a, b, c, d];
    parts.any(|(outer, at)| {
        let mut points = [Vec2::ZERO; 26];
        for (to, &p) in points.iter_mut().zip(outer) {
            let Some(q) = project(&at, p) else { return true };
            *to = q;
        }
        !apart(&name, &points, Vec2::X) && !apart(&name, &points, Vec2::Y) && {
            let around = hull(&mut points);
            ![&name[..], &around[..]].into_iter().any(|ring| (0..ring.len()).any(|k| apart(&name, &around, (ring[(k + 1) % ring.len()] - ring[k]).perp())))
        }
    })
}

/// Whether the two lie apart along `axis`.
fn apart(a: &[Vec2], b: &[Vec2], axis: Vec2) -> bool {
    let span = |s: &[Vec2]| s.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), p| (lo.min(p.dot(axis)), hi.max(p.dot(axis))));
    let ((a0, a1), (b0, b1)) = (span(a), span(b));
    a1 < b0 || b1 < a0
}

/// The convex ring around the points.
fn hull(points: &mut [Vec2]) -> Vec<Vec2> {
    points.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let mut ring: Vec<Vec2> = Vec::with_capacity(points.len() + 1);
    let mut side = |points: &mut dyn Iterator<Item = &Vec2>| {
        let from = ring.len();
        for &p in points {
            while ring.len() >= from + 2 && (ring[ring.len() - 1] - ring[ring.len() - 2]).perp_dot(p - ring[ring.len() - 2]) <= 0.0 {
                ring.pop();
            }
            ring.push(p);
        }
        ring.pop();
    };
    side(&mut points.iter());
    side(&mut points.iter().rev());
    ring
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_crosses_only_what_it_lies_on() {
        let slab = crate::ground_shadow::outer(&[[0.0, 0.0, 0.0], [40.0, 0.0, 0.0], [40.0, 4.0, 0.0], [0.0, 4.0, 0.0], [0.0, 0.0, 1.0], [40.0, 4.0, 1.0]]);
        let to_view = Mat4::from_scale(Vec3::new(0.02, 0.02, 0.0));
        let slanted = to_view * Mat4::from_rotation_z(std::f32::consts::FRAC_PI_4);
        let crosses = |x: f32, y: f32, at: Mat4| super::crosses((Vec3::ZERO, Vec3::new(6.0, 3.0, 0.0)), to_view * Mat4::from_translation(Vec3::new(x, y, 0.0)), [(&slab, at)].into_iter(), Vec2::splat(100.0));
        assert!(crosses(10.0, 2.0, to_view) && !crosses(10.0, 5.0, to_view) && !crosses(-7.0, 0.0, to_view));
        assert!(crosses(14.0, 14.0, slanted));
        // Inside the slanted slab's box, beside the slab.
        assert!(!crosses(20.0, 2.0, slanted) && !crosses(1.0, 20.0, slanted));
    }
}
