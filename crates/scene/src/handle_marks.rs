//! An assembly's drag handles: hollow strokes, an outline round a middle. Classic draws each stroke whole, one after the
//! other; the new look draws one outline round all that touch and fills the small marks. The pointer hits the strokes in
//! their Classic order either way.

use glam::DVec3;
use noshape_render::renderer::Uploader;
use noshape_render::{Drawable, Instance, LineData, LineSegment};

/// Strokes across a small mark, close enough to fill it with the thinnest middle (1.5 px over 16 px).
const ACROSS: usize = 12;

/// The inside of the circle round `c` through `c + u r` and `c + v r`.
pub fn disc(c: DVec3, u: DVec3, v: DVec3, r: f64) -> impl Iterator<Item = [DVec3; 2]> {
    (1..ACROSS).map(move |i| {
        let t = 2.0 * i as f64 / ACROSS as f64 - 1.0;
        let (at, half) = (c + u * (r * t), v * (r * (1.0 - t * t).sqrt()));
        [at - half, at + half]
    })
}

/// The inside of an arrowhead with its base from `l` to `r`.
pub fn head(l: DVec3, tip: DVec3, r: DVec3) -> impl Iterator<Item = [DVec3; 2]> {
    (1..ACROSS).map(move |i| [l.lerp(r, i as f64 / ACROSS as f64), tip])
}

/// How a handle's strokes are drawn: (colour, width) from the outline inwards.
#[derive(Clone, Copy)]
pub struct Pen<'a> {
    pub styles: &'a [([u8; 4], f32)],
    pub pick_id: u32,
    /// Hovered or dragged: over the others.
    pub lit: bool,
}

pub struct HandleMarks {
    new_look: bool,
    /// Classic: everything as drawn. The new look: what the pointer hits.
    strokes: LineData,
    /// The new look's: washes, then outlines and middles of the handles at rest, then of the lit one.
    shown: [Vec<LineSegment>; 5],
}

const WASH: usize = 0;

impl HandleMarks {
    pub fn new(new_look: bool) -> Self {
        Self { new_look, strokes: LineData::default(), shown: Default::default() }
    }

    pub fn stroke(&mut self, pen: Pen, pts: &[DVec3], closed: bool) {
        let n = pts.len();
        let count = if closed { n } else { n.saturating_sub(1) };
        for (k, &(color, width)) in pen.styles.iter().enumerate() {
            for i in 0..count {
                let s = segment(pts[i], pts[(i + 1) % n], color, width);
                self.strokes.segments.push(LineSegment { pick_id: pen.pick_id, ..s });
                if self.new_look {
                    self.shown[layer(pen, k)].push(s);
                }
            }
        }
    }

    /// The new look: a small mark filled with its middle. A faded one stays hollow, its strokes would add up.
    pub fn fill(&mut self, pen: Pen, inside: impl Iterator<Item = [DVec3; 2]>) {
        let Some(&(color, width)) = pen.styles.last().filter(|s| self.new_look && s.0[3] == 255) else { return };
        self.shown[layer(pen, pen.styles.len() - 1)].extend(inside.map(|[a, b]| segment(a, b, color, width)));
    }

    /// A faint wash the pointer hits, under every handle in the new look.
    pub fn wash(&mut self, a: DVec3, b: DVec3, color: [u8; 4], width: f32, pick_id: u32) {
        let s = segment(a, b, color, width);
        self.strokes.segments.push(LineSegment { pick_id, ..s });
        if self.new_look {
            self.shown[WASH].push(s);
        }
    }

    /// `lines` (drawn before the handles) and the handles, in one layer.
    pub fn instances(self, mut lines: LineData, up: &Uploader, layer: i32) -> Vec<Instance> {
        let of = |l: &LineData| Instance::new(Drawable::Lines(up.upload_lines(l))).per_primitive_color().ignore_clip().layer(layer);
        let (shown, mut strokes) = (LineData { segments: self.shown.concat() }, self.strokes);
        if shown.segments.is_empty() {
            lines.segments.append(&mut strokes.segments);
        }
        let mut out = Vec::new();
        if !lines.segments.is_empty() {
            out.push(of(&lines));
        }
        if !shown.segments.is_empty() {
            out.push(of(&strokes).pick_only());
            out.push(of(&shown).unpickable());
        }
        out
    }
}

/// The outlines lie under all the middles; a stroke of one colour counts as a middle.
fn layer(pen: Pen, style: usize) -> usize {
    WASH + 1 + 2 * usize::from(pen.lit) + usize::from(style + 1 == pen.styles.len())
}

fn segment(a: DVec3, b: DVec3, color: [u8; 4], width: f32) -> LineSegment {
    LineSegment { a: a.as_vec3().into(), b: b.as_vec3().into(), color, pick_id: 0, width, style: LineSegment::ON_TOP, dash_from: 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REST: [([u8; 4], f32); 2] = [([90, 90, 90, 255], 4.0), ([255, 255, 255, 255], 2.0)];
    const LIT: [([u8; 4], f32); 2] = [([0, 0, 90, 255], 4.0), ([90, 90, 255, 255], 2.0)];

    /// An arrow with a ring and a bar at its tip, the arrow lit.
    fn arrow(new_look: bool) -> HandleMarks {
        let mut m = HandleMarks::new(new_look);
        let (arrow, ring) = (Pen { styles: &LIT, pick_id: 7, lit: true }, Pen { styles: &REST, pick_id: 8, lit: false });
        m.stroke(arrow, &[DVec3::ZERO, DVec3::X * 60.0], false);
        m.stroke(ring, &[DVec3::new(68.0, -20.0, 0.0), DVec3::new(68.0, 20.0, 0.0)], false);
        m.fill(ring, disc(DVec3::X * 68.0, DVec3::X, DVec3::Y, 8.0));
        m.wash(DVec3::ZERO, DVec3::Y, [1, 1, 1, 9], 4.0, 9);
        m
    }

    #[test]
    fn the_new_look_is_hit_where_classic_is() {
        let (classic, new) = (arrow(false), arrow(true));
        assert_eq!(classic.strokes.segments, new.strokes.segments);
        assert!(classic.shown.concat().is_empty() && !new.shown.concat().is_empty());
    }

    #[test]
    fn one_outline_runs_round_all_that_touch() {
        let shown = arrow(true).shown;
        let colors = |k: usize| shown[k].iter().map(|s| s.color).collect::<std::collections::BTreeSet<_>>().into_iter().collect::<Vec<_>>();
        assert_eq!([1, 2, 3, 4].map(colors), [vec![REST[0].0], vec![REST[1].0], vec![LIT[0].0], vec![LIT[1].0]]);
    }

    #[test]
    fn a_fill_stays_inside_its_mark_and_leaves_no_gap() {
        let ends: Vec<_> = disc(DVec3::ZERO, DVec3::X, DVec3::Y, 8.0).collect();
        assert!(ends.iter().flatten().all(|p| p.length() < 8.0 + 1e-9));
        assert!(ends.windows(2).all(|w| w[1][0].x - w[0][0].x < 1.5));
        let across: Vec<_> = head(DVec3::Y * 8.0, DVec3::X * 20.0, DVec3::Y * -8.0).map(|l| l[0].y).collect();
        assert!(across.windows(2).all(|w| w[0] - w[1] < 1.5) && across.iter().all(|y| y.abs() < 8.0));
    }
}
