//! What a box selection takes (Onshape `Viewer.performBoxSelection`): it
//! picks the rectangle over and over, hiding what it found each time (back
//! faces picked too), until nothing new turns up, so the box reaches
//! entities behind others as well. A window box first hides whatever
//! crosses its border, so it takes only what lies wholly inside; a crossing
//! box everything drawn in it. Here the same from the display geometry
//! projected to the screen: faces by their triangles, edges and sketch
//! curves by their polylines, sketch points, sketch regions by their
//! triangles. Default planes are never taken (live "nav2 selection"), nor
//! part vertices (live 10-27: a window round a block takes its 6 faces and
//! 12 edges).

use super::PartStudioView;
use glam::{DVec2, DVec3};
use gpui_kit::*;
use noshape_model::reference::Reference;

/// A screen rectangle (viewport-local pixels).
#[derive(Clone, Copy, Debug)]
struct Rect {
    lo: DVec2,
    hi: DVec2,
}

impl Rect {
    fn contains(&self, p: DVec2) -> bool {
        p.x >= self.lo.x && p.x <= self.hi.x && p.y >= self.lo.y && p.y <= self.hi.y
    }

    /// Whether the segment (a, b) passes through the rectangle (Liang–Barsky).
    fn hits_segment(&self, a: DVec2, b: DVec2) -> bool {
        self.clip(a, b).is_some()
    }

    /// The part of the segment (a, b) inside the rectangle, as parameters along it (Liang–Barsky).
    fn clip(&self, a: DVec2, b: DVec2) -> Option<(f64, f64)> {
        let d = b - a;
        let (mut t0, mut t1) = (0.0f64, 1.0f64);
        for (p, q) in [(-d.x, a.x - self.lo.x), (d.x, self.hi.x - a.x), (-d.y, a.y - self.lo.y), (d.y, self.hi.y - a.y)] {
            if p == 0.0 {
                if q < 0.0 {
                    return None;
                }
            } else {
                let t = q / p;
                if p < 0.0 {
                    t0 = t0.max(t);
                } else {
                    t1 = t1.min(t);
                }
                if t0 > t1 {
                    return None;
                }
            }
        }
        Some((t0, t1))
    }

    /// Whether the segment (a, b) crosses the rectangle's border only at its lower right corner, or not at all: live's
    /// window hides what its border's pick finds, and a line leaving through that very corner misses the border's rows
    /// and columns. Not at the upper left one (live gd457-drag-wide-lr s9: a hidden edge leaving there isn't taken).
    fn leaves_at_end_corner(&self, a: DVec2, b: DVec2) -> bool {
        let Some((t0, t1)) = self.clip(a, b) else { return true };
        let at_corner = |p: DVec2| (p - self.hi).abs().max_element() <= CORNER_PX;
        (self.contains(a) || at_corner(a + (b - a) * t0)) && (self.contains(b) || at_corner(a + (b - a) * t1))
    }

    /// Whether the triangle overlaps the rectangle.
    fn hits_triangle(&self, t: [DVec2; 3]) -> bool {
        if t.iter().any(|p| self.contains(*p)) || (0..3).any(|i| self.hits_segment(t[i], t[(i + 1) % 3])) {
            return true;
        }
        // The rectangle inside the triangle: its centre is.
        let c = (self.lo + self.hi) * 0.5;
        let side = |a: DVec2, b: DVec2| (b - a).perp_dot(c - a);
        let s = [side(t[0], t[1]), side(t[1], t[2]), side(t[2], t[0])];
        s.iter().all(|v| *v >= 0.0) || s.iter().all(|v| *v <= 0.0)
    }
}

/// How far outside a crossing box a line is still taken, px: within its pixel up to 100 x 100 px (live2 hm1225-boxout-ps
/// s34: a 60 x 60 box leaves an edge 1.2 px beyond it), a little more for a larger box, which live picks at a coarser
/// scale (live2 boxpoint.json).
fn line_reach(size: DVec2) -> f64 {
    const MAX_SMALL_BOX_PX2: f64 = 10_000.0;
    if (size.x * size.y).round() > MAX_SMALL_BOX_PX2 { 1.5 } else { 0.5 }
}

/// How near a window's lower right corner a line may leave it and still be taken: within the corner's pixel (live2
/// hm1218-boxwin-corner: the end corner on a hidden edge takes it, 4 px off any way doesn't).
const CORNER_PX: f64 = 1.0;

/// How an entity covers the box: crossing takes it when any of its pieces
/// is drawn in the box, window when all of its points are inside.
struct Shape {
    points: Vec<DVec2>,
    segments: Vec<(DVec2, DVec2)>,
    triangles: Vec<[DVec2; 3]>,
}

impl Shape {
    fn taken(&self, r: &Rect, crossing: bool) -> bool {
        if self.points.is_empty() {
            return false;
        }
        if !crossing {
            if self.points.iter().all(|p| r.contains(*p)) {
                return true;
            }
            // (With an end inside: a line along the window's diagonal through both corners isn't taken, live
            // gd457-fillet-drag s7-s13.)
            return self.triangles.is_empty()
                && self.points.iter().any(|p| r.contains(*p))
                && self.segments.iter().all(|(a, b)| r.leaves_at_end_corner(*a, *b));
        }
        // (A 5 px box dragged from an edge takes that edge, not the face beside it: live fl221-two-edges-drag.)
        let reach = DVec2::splat(line_reach(r.hi - r.lo));
        let wide = Rect { lo: r.lo - reach, hi: r.hi + reach };
        self.points.iter().any(|p| r.contains(*p)) || self.segments.iter().any(|(a, b)| wide.hits_segment(*a, *b)) || self.triangles.iter().any(|t| r.hits_triangle(*t))
    }
}

impl PartStudioView {
    /// Pick ids of what a box from `a` to `b` (viewport-local pixels) takes.
    pub(super) fn box_ids(&self, (a, b): (DVec2, DVec2), crossing: bool, cx: &App) -> Vec<u32> {
        let Some(built) = &self.built else { return Vec::new() };
        // In a browser's whole pixels a straight up-and-down (or sideways) drag is no box: it takes nothing (live
        // pl230-drag-from-face s15, sh225-drag-escape s11).
        let (lo, hi) = (a.min(b), a.max(b));
        if lo.x.round() == hi.x.round() || lo.y.round() == hi.y.round() {
            return Vec::new();
        }
        let vp = self.viewport.read(cx);
        let rect = Rect { lo, hi };
        let s = |p: DVec3| vp.project(p);
        let p3 = |a: &[f32; 3]| DVec3::new(a[0] as f64, a[1] as f64, a[2] as f64);
        // A polyline and a triangle list in world space.
        let shape = |pts: &[DVec3], tris: &[[DVec3; 3]]| -> Option<Shape> {
            let points: Option<Vec<DVec2>> = pts.iter().map(|p| s(*p)).collect();
            let points = points?;
            let segments: Vec<(DVec2, DVec2)> = points.windows(2).map(|w| (w[0], w[1])).collect();
            let triangles: Option<Vec<[DVec2; 3]>> = tris.iter().map(|t| Some([s(t[0])?, s(t[1])?, s(t[2])?])).collect();
            let mut points = points;
            let triangles = triangles?;
            points.extend(triangles.iter().flatten());
            Some(Shape { points, segments, triangles })
        };
        let keep = |r: &Reference, sh: Option<Shape>, out: &mut Vec<Reference>| {
            if sh.is_some_and(|sh| sh.taken(&rect, crossing)) {
                out.push(r.clone());
            }
        };
        let mut out: Vec<Reference> = Vec::new();
        let tris_of = |positions: &[[f32; 3]], indices: &[u32]| -> Vec<[DVec3; 3]> {
            indices.as_chunks::<3>().0.iter().filter_map(|t| Some([p3(positions.get(t[0] as usize)?), p3(positions.get(t[1] as usize)?), p3(positions.get(t[2] as usize)?)])).collect()
        };
        for body in self.display.bodies.iter().filter(|b| !b.hidden) {
            let m = &body.mesh;
            for (fi, r) in body.face_refs.iter().enumerate() {
                let Some(&(first, count)) = m.face_ranges.get(fi) else { continue };
                let Some(idx) = m.indices.get(first as usize..(first + count) as usize) else { continue };
                keep(r, shape(&[], &tris_of(&m.positions, idx)), &mut out);
            }
            for (ei, r) in body.edge_refs.iter().enumerate() {
                let pts: Vec<DVec3> = m.edges.get(ei).map(|e| e.iter().map(p3).collect()).unwrap_or_default();
                keep(r, shape(&pts, &[]), &mut out);
            }
        }
        for sk in self.display.sketches.iter().filter(|s| !s.hidden) {
            for c in &sk.curves {
                let pts: Vec<DVec3> = c.points.iter().map(p3).collect();
                keep(&Reference::SketchEntity { sketch: sk.feature, entity: c.entity }, shape(&pts, &[]), &mut out);
            }
            for r in super::sketch_points(sk) {
                if let Some(p) = built.picks.ids_for(&r).iter().find_map(|id| built.picks.get(*id)?.anchor) {
                    keep(&r, shape(&[p], &[]), &mut out);
                }
            }
            for g in &sk.regions {
                let r = Reference::SketchRegion { sketch: sk.feature, key: g.key.clone() };
                keep(&r, shape(&[], &tris_of(&g.positions, &g.indices)), &mut out);
            }
        }
        let mut ids: Vec<u32> = out.iter().flat_map(|r| built.picks.ids_for(r).iter().copied()).collect();
        ids.sort_unstable();
        ids.dedup();
        ids
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Rect {
        Rect { lo: DVec2::new(x0, y0), hi: DVec2::new(x1, y1) }
    }

    #[::core::prelude::v1::test]
    fn segments_and_triangles_against_the_box() {
        let r = rect(0.0, 0.0, 10.0, 10.0);
        let v = |x: f64, y: f64| DVec2::new(x, y);
        // Through the box without an end inside.
        assert!(r.hits_segment(v(-5.0, 5.0), v(15.0, 5.0)));
        assert!(!r.hits_segment(v(-5.0, 15.0), v(15.0, 15.0)));
        assert!(r.hits_segment(v(-5.0, -5.0), v(15.0, 15.0)));
        // A triangle around the whole box.
        assert!(r.hits_triangle([v(-50.0, -50.0), v(100.0, -50.0), v(-50.0, 100.0)]));
        assert!(!r.hits_triangle([v(20.0, 20.0), v(30.0, 20.0), v(20.0, 30.0)]));
    }

    #[::core::prelude::v1::test]
    fn window_takes_only_what_is_wholly_inside() {
        let r = rect(0.0, 0.0, 10.0, 10.0);
        let v = |x: f64, y: f64| DVec2::new(x, y);
        let inside = Shape { points: vec![v(1.0, 1.0), v(9.0, 9.0)], segments: vec![(v(1.0, 1.0), v(9.0, 9.0))], triangles: Vec::new() };
        let across = Shape { points: vec![v(5.0, 5.0), v(15.0, 5.0)], segments: vec![(v(5.0, 5.0), v(15.0, 5.0))], triangles: Vec::new() };
        let over = Shape { points: vec![v(-5.0, 5.0), v(15.0, 5.0)], segments: vec![(v(-5.0, 5.0), v(15.0, 5.0))], triangles: Vec::new() };
        assert!(inside.taken(&r, false) && inside.taken(&r, true));
        assert!(!across.taken(&r, false) && across.taken(&r, true));
        assert!(!over.taken(&r, false) && over.taken(&r, true));
    }

    /// Live2 hm1225-boxout-ps s34 (t1 = t2): a crossing box round a block's lowest corner takes the three edges that meet
    /// there; the two at the corner above it, 1.2 px beyond the box, stay out.
    #[::core::prelude::v1::test]
    fn a_small_crossing_box_leaves_an_edge_just_beyond_it() {
        let r = rect(1188.0, 525.0, 1248.0, 585.0);
        let line = |a: (f64, f64), b: (f64, f64)| {
            let (a, b) = (DVec2::new(a.0, a.1), DVec2::new(b.0, b.1));
            Shape { points: vec![a, b], segments: vec![(a, b)], triangles: Vec::new() }
        };
        let (low, high) = ((1208.4, 555.2), (1208.4, 523.8));
        for (to, name) in [(high, "upright"), ((1082.6, 518.9), "bottom left"), ((1262.9, 508.1), "bottom right")] {
            assert!(line(low, to).taken(&r, true), "{name}");
        }
        for (to, name) in [((1082.6, 487.4), "top left"), ((1262.9, 476.6), "top right")] {
            assert!(!line(high, to).taken(&r, true), "{name}");
        }
        assert!(line(high, (1082.6, 487.4)).taken(&rect(1108.0, 525.0, 1248.0, 625.0), true), "a larger box reaches it");
    }

    /// Live2 hm1218-boxwin-corner (t1 = t2): a window whose end corner lies on a hidden edge's projection takes the edge;
    /// with the corner 4 px up, down, left or right it doesn't.
    #[::core::prelude::v1::test]
    fn a_window_takes_a_line_leaving_through_its_very_corner() {
        let v = |x: f64, y: f64| DVec2::new(x, y);
        let edge = Shape { points: vec![v(50.0, 70.0), v(150.0, 130.0)], segments: vec![(v(50.0, 70.0), v(150.0, 130.0))], triangles: Vec::new() };
        // (100, 100) lies on the edge.
        assert!(edge.taken(&rect(0.0, 0.0, 100.0, 100.0), false), "corner on the edge");
        assert!(edge.taken(&rect(0.0, 0.0, 100.3, 99.9), false), "within the corner's pixel");
        for (x, y) in [(100.0, 96.0), (100.0, 104.0), (96.0, 100.0), (104.0, 100.0)] {
            assert!(!edge.taken(&rect(0.0, 0.0, x, y), false), "corner at ({x}, {y})");
        }
        assert!(!edge.taken(&rect(100.0, 100.0, 200.0, 200.0), false), "leaving through the upper left corner");
        let through = Shape { points: vec![v(-50.0, -50.0), v(150.0, 150.0)], segments: vec![(v(-50.0, -50.0), v(150.0, 150.0))], triangles: Vec::new() };
        assert!(!through.taken(&rect(0.0, 0.0, 100.0, 100.0), false), "through both corners, no end inside");
        let face = Shape { points: vec![v(50.0, 70.0), v(150.0, 130.0), v(50.0, 130.0)], segments: Vec::new(), triangles: vec![[v(50.0, 70.0), v(150.0, 130.0), v(50.0, 130.0)]] };
        assert!(!face.taken(&rect(0.0, 0.0, 100.0, 100.0), false), "a face is taken only wholly inside");
    }

    #[::core::prelude::v1::test]
    fn a_crossing_box_reaches_a_line_within_its_pixel() {
        let r = rect(0.0, 0.0, 5.0, 4.0);
        let v = |x: f64, y: f64| DVec2::new(x, y);
        let line = |y: f64| Shape { points: vec![v(-20.0, y), v(20.0, y)], segments: vec![(v(-20.0, y), v(20.0, y))], triangles: Vec::new() };
        // (Dragged from an edge, the box starts within the pixel's rounding of it.)
        assert!(line(4.4).taken(&r, true));
        assert!(!line(5.2).taken(&r, true));
        assert!(!line(4.4).taken(&r, false));
    }
}
