//! A sketch's curves split as finely as the view shows them: their displayed points are taken for the sketch's size, so
//! close up their sides would show. Only what is drawn changes; picks and snaps measure to the displayed points.

use glam::{DVec2, DVec3};
use noshape_model::display::{PlaneFrame, SketchDisplay, SketchRegionDisplay};
use noshape_render::{Camera, camera::Projection};
use noshape_sketch::BBox;
use rayon::prelude::*;

/// How far a drawn curve may be off, in logical px (0.1 px of a double-density screen).
pub const CURVE_SAG_PX: f64 = 0.05;
/// How far a region's fill may be off: its boundary's line covers it.
const FILL_SAG_PX: f64 = 0.5;
/// The zoom in a split is made for, and the zoom in it is made again at: a split under way is still fine enough.
const ZOOM_AHEAD: f64 = 2.0;
const ZOOM_AGAIN: f64 = 1.4;
/// With more curves than this in view an edit draws them as displayed (each is small there), so it isn't held up; they
/// are split after it, off the UI thread, at a drag's steps only once it pauses.
const MANY: usize = 400;
/// A plane seen this close to its edge (the sine) shows no curve.
const EDGE_ON: f64 = 0.02;
/// How far a perspective view is followed over a plane, in distances to its target.
const FAR: f64 = 100.0;

/// Where a sketch's curves are split, and what for.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum SplitFor {
    /// On the UI thread, for the view as it is.
    #[default]
    Edit,
    /// Off it, for the view as it is.
    Still,
    /// Off it, for a view that moves: ahead of it.
    Moving,
}

/// The part of a sketch's plane a view shows, and the size of a px there (its nearest).
struct Seen {
    area: BBox,
    px: f64,
}

fn seen(frame: &PlaneFrame, camera: &Camera, size: DVec2) -> Option<Seen> {
    let forward = camera.forward();
    if size.x < 1.0 || size.y < 1.0 || (camera.projection == Projection::Orthographic && forward.dot(frame.normal).abs() < EDGE_ON) {
        return None;
    }
    let mut area = BBox::EMPTY;
    let mut nearest: f64 = 1.0;
    for corner in [DVec2::ZERO, DVec2::new(size.x, 0.0), size, DVec2::new(0.0, size.y)] {
        let (from, along) = camera.ray(corner, size);
        let hit = frame.intersect_ray(from, along);
        let point: DVec3 = match camera.projection {
            Projection::Orthographic => hit?,
            Projection::Perspective => {
                let far = camera.distance * FAR;
                let point = hit.filter(|p| (*p - from).dot(along) > 0.0 && p.distance(from) < far).unwrap_or(from + along * far);
                nearest = nearest.min(((point - from).dot(forward) / camera.distance).max(0.01));
                point
            }
        };
        area.add(frame.to_local(point));
    }
    Some(Seen { area, px: camera.world_per_pixel(size.y) * nearest })
}

/// What a sketch's curves are split for.
#[derive(Clone, Debug)]
pub struct SplitView {
    frame: PlaneFrame,
    /// How far its displayed points are off, and the box they lie in.
    tolerance: f64,
    bounds: BBox,
    /// Where they are split finer, and to what.
    near: BBox,
    sag: f64,
    /// The views it serves: the smallest px, and how far past their edges the split has to go.
    least_px: f64,
    margin: f64,
}

impl SplitView {
    /// `ahead`: for a view that may move, more of the plane and finer.
    fn of(sk: &SketchDisplay, camera: &Camera, size: DVec2, ahead: bool) -> Self {
        let bounds = BBox::from_points(sk.curves.iter().flat_map(|c| &c.points).map(|p| sk.frame.to_local(glam::Vec3::from(*p).as_dvec3()))).expanded(sk.tolerance);
        let (around, zoom, least, margin) = if ahead { (1.0, ZOOM_AHEAD, 1.0 / ZOOM_AGAIN, 0.25) } else { (0.05, 1.0, 0.999, 0.0) };
        let (near, sag, least_px) = match seen(&sk.frame, camera, size) {
            Some(s) => (grown(&s.area, around), s.px * CURVE_SAG_PX / zoom, s.px * least),
            None => (BBox::EMPTY, f64::INFINITY, f64::INFINITY),
        };
        SplitView { frame: sk.frame, tolerance: sk.tolerance, bounds, near, sag, least_px, margin }
    }

    /// Whether what was split for this view is fine enough for another.
    pub fn serves(&self, camera: &Camera, size: DVec2) -> bool {
        let Some(s) = seen(&self.frame, camera, size) else { return true };
        let area = grown(&s.area, self.margin);
        let area = BBox { min: area.min.max(self.bounds.min), max: area.max.min(self.bounds.max) };
        let split = |a: &BBox| self.near.contains(a.min) && self.near.contains(a.max);
        s.px * CURVE_SAG_PX >= self.tolerance || area.is_empty() || (split(&area) && s.px >= self.least_px)
    }

    /// A region's triangles for its highlight, its boundary drawn as a curve is.
    pub fn region(sk: &SketchDisplay, r: &SketchRegionDisplay, camera: &Camera, size: DVec2) -> Option<(Self, SketchRegionDisplay)> {
        r.shape.as_ref()?;
        let view = Self::of(sk, camera, size, true);
        let (positions, indices) = sk.region_near(r, &view.near, view.sag)?;
        Some((view, SketchRegionDisplay { positions, indices, ..r.clone() }))
    }
}

/// A box with `by` of its size more on each side.
fn grown(b: &BBox, by: f64) -> BBox {
    let more = b.size() * by;
    BBox { min: b.min - more, max: b.max + more }
}

/// How many of a sketch's curves lie in `near`.
fn shown(sk: &SketchDisplay, near: &BBox) -> usize {
    let local = |p: &[f32; 3]| sk.frame.to_local(glam::Vec3::from(*p).as_dvec3());
    sk.curves.par_iter().with_min_len(64).filter(|c| c.curve.is_some() && BBox::from_points(c.points.iter().map(local)).intersects(near)).count()
}

/// A fill's points and triangles.
type Fill = (Vec<[f32; 3]>, Vec<u32>);

/// A sketch as it is drawn for a view: its displayed points where they are fine enough.
pub struct SplitSketch<'a> {
    sketch: &'a SketchDisplay,
    /// The curves and fills split finer, by their place in the sketch.
    curves: Vec<Option<Vec<[f32; 3]>>>,
    fills: Vec<Option<Fill>>,
    view: Option<SplitView>,
}

impl<'a> SplitSketch<'a> {
    /// `dragging`: its regions aren't filled.
    pub fn of(sk: &'a SketchDisplay, seen_by: Option<(Camera, DVec2)>, dragging: bool, to: SplitFor) -> Self {
        let curved = sk.curves.iter().filter(|c| c.curve.is_some()).count();
        let mut split = SplitSketch { sketch: sk, curves: Vec::new(), fills: Vec::new(), view: None };
        let Some((camera, size)) = seen_by.filter(|_| curved > 0) else { return split };
        let mut view = SplitView::of(sk, &camera, size, to == SplitFor::Moving);
        if to == SplitFor::Edit && curved > MANY && view.sag < sk.tolerance && shown(sk, &view.near) > MANY {
            // (Too coarse for any view that shows it: split next.)
            (view.near, view.least_px) = (BBox::EMPTY, f64::INFINITY);
            split.view = Some(view);
            return split;
        }
        if view.sag < sk.tolerance {
            split.curves = sk.curves.par_iter().with_min_len(32).map(|c| sk.curve_near(c, &view.near, view.sag)).collect();
            if !dragging {
                split.fills = sk.regions.par_iter().with_min_len(8).map(|r| sk.region_near(r, &view.near, view.sag * FILL_SAG_PX / CURVE_SAG_PX)).collect();
            }
        }
        split.view = Some(view);
        split
    }

    /// The points curve `k` of the sketch is drawn through.
    pub fn curve(&self, k: usize) -> &[[f32; 3]] {
        self.curves.get(k).and_then(|c| c.as_deref()).unwrap_or(&self.sketch.curves[k].points)
    }

    /// The triangles its region `k` is filled with.
    pub fn fill(&self, k: usize) -> (&[[f32; 3]], &[u32]) {
        let own = &self.sketch.regions[k];
        self.fills.get(k).and_then(|f| f.as_ref()).map_or((&own.positions, &own.indices), |(p, i)| (p, i))
    }

    pub fn view(&self) -> Option<SplitView> {
        self.view.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use noshape_model::display::{SketchCurveDisplay, SketchEntityState};
    use noshape_model::reference::FeatureId;
    use std::sync::Arc;

    const R: f64 = 0.05;
    const SIZE: DVec2 = DVec2::new(1500.0, 900.0);

    /// A Top sketch of one circle, displayed as a regeneration does.
    fn circle() -> SketchDisplay {
        let mut sk = noshape_sketch::Sketch::new();
        let id = sk.add_circle(DVec2::ZERO, R);
        let shape = Arc::new(sk.regions().remove(0));
        let frame = PlaneFrame { origin: DVec3::ZERO, x: DVec3::X, y: DVec3::Y, normal: DVec3::Z };
        let (tolerance, curve) = (3e-5, sk.curve(id).unwrap());
        let points = curve.tessellate(tolerance).into_iter().map(|p| [p.x as f32, p.y as f32, 0.0]).collect();
        let curve = SketchCurveDisplay { entity: id.0, points, construction: false, external: false, state: SketchEntityState::Under, handle: false, curve: Some(curve) };
        let mut region = SketchRegionDisplay { key: vec![0], positions: Vec::new(), indices: Vec::new(), area: shape.area(), imprinted: false, inner: false, shape: Some(shape) };
        let mut d = SketchDisplay { feature: FeatureId(1), name: String::new(), frame, tolerance, curves: vec![curve], points: Vec::new(), regions: Vec::new(), dimensions: Vec::new(), glyphs: Vec::new(), hidden: false, on_flat: false, on_face: false, dof: 0, color: None, images: Vec::new() };
        (region.positions, region.indices) = d.region_near(&region, &BBox { min: DVec2::splat(-1.0), max: DVec2::splat(1.0) }, tolerance * 0.999).unwrap();
        d.regions.push(region);
        d
    }

    /// The most px a polyline is off the circle where `camera` shows it.
    fn off_px(points: impl IntoIterator<Item = [[f32; 3]; 2]>, camera: &Camera) -> f64 {
        let mut most: f64 = 0.0;
        for [a, b] in points {
            let (a, b) = (glam::Vec3::from(a).as_dvec3(), glam::Vec3::from(b).as_dvec3());
            for k in 0..=8 {
                let p = a.lerp(b, f64::from(k) / 8.0);
                let (Some(on), Some(q)) = (camera.project(p, SIZE, 1.0), camera.project(p.normalize() * R, SIZE, 1.0)) else { continue };
                if on.min_element() >= 0.0 && on.x <= SIZE.x && on.y <= SIZE.y {
                    most = most.max(on.distance(q));
                }
            }
        }
        most
    }

    fn sides(points: &[[f32; 3]]) -> impl Iterator<Item = [[f32; 3]; 2]> + '_ {
        points.windows(2).map(|w| [w[0], w[1]])
    }

    /// Cameras on the circle's rightmost point: the whole circle in view, then closer and closer, straight on and at an angle.
    fn cameras() -> Vec<Camera> {
        let mut out = Vec::new();
        for projection in [Projection::Orthographic, Projection::Perspective] {
            for turn in [0.0, 0.9] {
                for closer in [1.0, 7.0, 60.0, 500.0] {
                    let rotation = glam::DQuat::from_rotation_x(turn);
                    out.push(Camera { rotation, target: DVec3::X * R, distance: 0.4 / closer, projection, ..Camera::default() });
                }
            }
        }
        out
    }

    #[test]
    fn a_curve_is_drawn_smooth_at_any_zoom() {
        let sk = circle();
        for c in cameras() {
            let split = SplitSketch::of(&sk, Some((c, SIZE)), false, SplitFor::Edit);
            let off = off_px(sides(split.curve(0)), &c);
            assert!(off <= CURVE_SAG_PX * 1.05, "{:?} at {}: {off} px off", c.projection, c.distance);
            let points = split.curve(0).len();
            assert!(points < 3000, "{points} points");
            let (at, fill) = split.fill(0);
            let edge = |i: &[u32; 3]| [(i[0], i[1]), (i[1], i[2]), (i[2], i[0])];
            let sides: Vec<(u32, u32)> = fill.as_chunks::<3>().0.iter().flat_map(edge).collect();
            let outline = sides.iter().filter(|(a, b)| !sides.contains(&(*b, *a))).map(|(a, b)| [at[*a as usize], at[*b as usize]]);
            let off = off_px(outline, &c);
            assert!(off <= FILL_SAG_PX * 1.05, "{:?} at {}: the fill {off} px off", c.projection, c.distance);
        }
        let close = cameras()[2];
        assert!(off_px(sides(&sk.curves[0].points), &close) > 1.0);
    }

    #[test]
    fn a_split_serves_the_views_near_it() {
        let sk = circle();
        let c = Camera { target: DVec3::X * R, distance: 0.01, projection: Projection::Orthographic, ..Camera::default() };
        let view = SplitSketch::of(&sk, Some((c, SIZE)), false, SplitFor::Moving).view().unwrap();
        let at = |f: &dyn Fn(&mut Camera)| {
            let mut c = c;
            f(&mut c);
            view.serves(&c, SIZE)
        };
        assert!(at(&|_| ()));
        assert!(at(&|c| c.distance /= 1.3) && !at(&|c| c.distance /= 1.6));
        let wide = 2.0 * c.half_height() * SIZE.x / SIZE.y;
        // (An isometric view shows about 1.5 of its width of the plane along y, and what is split is that much more.)
        assert!(at(&|c| c.target.y += wide * 0.2) && !at(&|c| c.target.y += wide * 1.5));
        // Away from the sketch, or so far out that its own points do.
        assert!(at(&|c| c.target.x += 1.0) && at(&|c| c.distance = 2.0));
        assert!(!view.serves(&c, SIZE * 2.0));
        // Until the view moves: for that view alone, as smooth.
        let split = SplitSketch::of(&sk, Some((c, SIZE)), false, SplitFor::Edit);
        assert!(split.view().unwrap().serves(&c, SIZE) && !split.view().unwrap().serves(&Camera { distance: c.distance / 1.1, ..c }, SIZE));
        assert!(off_px(sides(split.curve(0)), &c) <= CURVE_SAG_PX * 1.05);
        assert!(split.curve(0).len() < SplitSketch::of(&sk, Some((c, SIZE)), false, SplitFor::Moving).curve(0).len());
        // Not laid out yet: made again as soon as it is.
        assert!(!SplitSketch::of(&sk, Some((c, DVec2::ZERO)), false, SplitFor::Edit).view().unwrap().serves(&c, SIZE));
    }

    #[test]
    fn an_edit_splits_no_more_curves_than_it_can_draw_in_time() {
        let mut sk = circle();
        let c = Camera { target: DVec3::X * R, distance: 0.01, projection: Projection::Orthographic, ..Camera::default() };
        let own = sk.curves[0].points.len();
        let split = |sk: &SketchDisplay, dragging: bool, to: SplitFor| {
            let s = SplitSketch::of(sk, Some((c, SIZE)), dragging, to);
            (s.curve(0).len() > own, s.view().is_none_or(|v| v.serves(&c, SIZE)))
        };
        assert_eq!(split(&sk, true, SplitFor::Edit), (true, true));
        sk.curves = vec![sk.curves[0].clone(); MANY + 1];
        // As displayed, at a drag's step and let go, and then split off the UI thread.
        assert_eq!(split(&sk, true, SplitFor::Edit), (false, false));
        assert_eq!(split(&sk, false, SplitFor::Edit), (false, false));
        assert_eq!(split(&sk, true, SplitFor::Still), (true, true));
        assert_eq!(split(&sk, false, SplitFor::Still), (true, true));
        // Those out of view don't count.
        for c in &mut sk.curves[1..] {
            c.points.iter_mut().for_each(|p| p[0] += 1.0);
            c.curve = Some(noshape_sketch::Curve2::Circle { center: DVec2::X, radius: R });
        }
        assert_eq!(split(&sk, true, SplitFor::Edit), (true, true));
    }
}
