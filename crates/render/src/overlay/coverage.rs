//! Small letters with exact edges: how much of each device pixel an outline covers, instead of 4 samples.

use super::{OverlayDraw, Rgba};
use glam::DVec2;

impl OverlayDraw {
    /// Fills contours (device px, holes wound the other way round) with `color`, each pixel by the area covered.
    pub(super) fn fill_exact(&mut self, contours: &[Vec<DVec2>], color: Rgba) {
        let mut points = contours.iter().flatten();
        let Some(first) = points.next() else { return };
        let (lo, hi) = points.fold((*first, *first), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
        let (lo, size) = (lo.floor(), (hi.ceil() - lo.floor()).as_uvec2());
        // One column more than the pixels: what an edge at the right side leaves for the pixels after it.
        let (width, height) = (size.x as usize + 2, size.y as usize);
        let mut deltas = vec![0.0f32; width * height];
        for contour in contours {
            for (i, a) in contour.iter().enumerate() {
                add_edge(&mut deltas, width, height, *a - lo, contour[(i + 1) % contour.len()] - lo);
            }
        }
        for (y, row) in deltas.chunks_exact(width).enumerate() {
            let (mut sum, mut run) = (0.0f32, (0usize, 0.0f32));
            for (x, delta) in row[..width - 1].iter().enumerate() {
                if *delta == 0.0 && x != width - 2 {
                    continue;
                }
                sum += delta;
                let covered = if x == width - 2 { 0.0 } else { (sum.abs().min(1.0) * 255.0).round() / 255.0 };
                if covered != run.1 {
                    self.span(lo, y, run.0..x, color, run.1);
                    run = (x, covered);
                }
            }
        }
    }

    fn span(&mut self, lo: DVec2, y: usize, x: std::ops::Range<usize>, [r, g, b, a]: Rgba, covered: f32) {
        if covered > 0.0 {
            let at = |x: usize, y: usize| [lo.x as f32 + x as f32, lo.y as f32 + y as f32];
            let ([x0, y0], [x1, y1]) = (at(x.start, y), at(x.end, y + 1));
            self.rect([x0, y0, x1, y1], [r, g, b, a * covered]);
        }
    }
}

/// Adds the signed area right of the edge a-b, as each pixel's change from the one before it in its row.
fn add_edge(deltas: &mut [f32], width: usize, height: usize, a: DVec2, b: DVec2) {
    if a.y == b.y {
        return;
    }
    let (sign, top, bottom) = if a.y < b.y { (1.0, a, b) } else { (-1.0, b, a) };
    let slope = (bottom.x - top.x) / (bottom.y - top.y);
    for y in top.y as usize..(bottom.y.ceil() as usize).min(height) {
        let (y0, y1) = (top.y.max(y as f64), bottom.y.min((y + 1) as f64));
        let (xa, xb) = (top.x + (y0 - top.y) * slope, top.x + (y1 - top.y) * slope);
        let (x0, x1, tall) = (xa.min(xb), xa.max(xb), (y1 - y0) * sign);
        let row = &mut deltas[y * width..(y + 1) * width];
        // The area right of the edge inside the pixels up to `x`, per height.
        let right_of = |x: f64| match () {
            () if x <= x0 => 0.0,
            () if x >= x1 => x - (x0 + x1) * 0.5,
            () => (x - x0) * (x - x0) / (2.0 * (x1 - x0)),
        };
        let mut before = 0.0;
        let (first, end) = (x0 as usize, (x1.ceil() as usize + 1).min(width - 1));
        for (x, delta) in row[..end].iter_mut().enumerate().skip(first) {
            let area = right_of((x + 1) as f64) - right_of(x as f64);
            *delta += ((area - before) * tall) as f32;
            before = area;
        }
        row[end] += ((1.0 - before) * tall) as f32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INK: Rgba = [0.0, 0.0, 0.0, 1.0];

    fn covered(draw: &OverlayDraw) -> f64 {
        draw.indices.as_chunks::<6>().0.iter().map(|q| {
            let (a, c) = (&draw.vertices[q[0] as usize], &draw.vertices[q[2] as usize]);
            f64::from((c.position[0] - a.position[0]) * (c.position[1] - a.position[1]) * a.color[3])
        }).sum()
    }

    fn polygon(center: DVec2, r: f64, n: usize, turn: f64) -> Vec<DVec2> {
        (0..n).map(|i| center + DVec2::from_angle(turn * (i as f64 + 0.3) / n as f64) * r).collect()
    }

    /// A ring covers its own area, wherever it lies between the pixels, and no pixel outside it.
    #[test]
    fn a_ring_covers_its_area() {
        let area = |r: f64, n: usize| 0.5 * n as f64 * r * r * (std::f64::consts::TAU / n as f64).sin();
        for (at, n) in [(DVec2::new(20.0, 20.0), 40), (DVec2::new(-3.3, 8.77), 7), (DVec2::new(100.51, 0.49), 4)] {
            let mut draw = OverlayDraw::default();
            draw.fill_exact(&[polygon(at, 5.0, n, std::f64::consts::TAU), polygon(at, 3.0, n, -std::f64::consts::TAU)], INK);
            let want = area(5.0, n) - area(3.0, n);
            assert!((covered(&draw) - want).abs() < 0.3, "{} for {want}", covered(&draw));
            let [x0, y0, x1, y1] = draw.bounds.unwrap();
            assert!(f64::from(x0) >= at.x - 6.0 && f64::from(y0) >= at.y - 6.0 && f64::from(x1) <= at.x + 6.0 && f64::from(y1) <= at.y + 6.0);
        }
    }

    /// A stem half a pixel wide is one column at half strength.
    #[test]
    fn a_thin_stem_is_faint_but_whole() {
        let mut draw = OverlayDraw::default();
        let stem = |x: f64| vec![DVec2::new(x, 2.0), DVec2::new(x + 0.5, 2.0), DVec2::new(x + 0.5, 6.0), DVec2::new(x, 6.0)];
        draw.fill_exact(&[stem(3.25)], INK);
        assert_eq!(draw.vertices.len(), 16);
        assert!(draw.vertices.iter().all(|v| (v.color[3] - 0.5).abs() < 0.01 && (3.0..=4.0).contains(&v.position[0])));
    }
}
