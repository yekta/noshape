//! Drawing tool feedback drawn over the sheet (from
//! `crates/app/src/drawing_scene.rs`).

use noshape_render::{LineData, LineSegment, PointData, PointSprite};

/// Tool feedback drawn on top: rubber bands, circles and snap markers.
#[derive(Default, Clone)]
pub struct Overlay {
    pub lines: Vec<(Vec<[f64; 2]>, bool)>,
    pub points: Vec<[f64; 2]>,
    /// Placement inference lines (live request 1662: light magenta
    /// rgb(255,198,255), 2 px, dotted, running across the whole canvas).
    pub infer: Vec<([f64; 2], [f64; 2])>,
    /// Red ✕ marks (centre, half size mm): the pointer on an inference
    /// line (live request 1662: 10 × 10 px, rgb(255,0,0)).
    pub crosses: Vec<([f64; 2], f64)>,
    /// Snap point markers: (point, kind, size mm; a disc is a fixed 10 px).
    pub marks: Vec<([f64; 2], SnapMark, f64)>,
    /// Polylines with their own color and width (px), e.g. table cell
    /// selections.
    pub tinted: Vec<(Vec<[f64; 2]>, [u8; 4], f32)>,
    /// Points with their own color (e.g. a pending crop profile's points).
    pub dots: Vec<([f64; 2], [u8; 4])>,
}

/// Shape of a marker: a snap point's is Onshape's filled disc for every kind of point (live D21: endpoint, centre,
/// midpoint and quadrant alike, 10 px rgb(216,165,102)); the outlines mark other points (a section's jogs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapMark {
    Disc,
    /// The point tools' vertex (2 point linear, Point to line, 3 point angular: live drw-dims-1123 INDEX): a saturated
    /// disc rgb(255,110,32) in a light rim rgb(255,234,223).
    VividDisc,
    /// A picked point, a hole table's origin (live2 hm1222-holeorigin: 10 px in the selected orange #cc925c).
    PickedDisc,
    /// The Note tool's frame round a point (live C11 (a): hollow, ~15 px, rgb(255,130,63)).
    Box,
    /// The Note tool's leader anchor on a line (a view edge, a centerline, the sheet's frame): an hourglass ⧗, ~15 px,
    /// rgb(255,89,0) (live drw-hover-1122 tN-edge / tN-centerline / tN-border).
    Hourglass,
    Square,
    Triangle,
    Diamond,
    Circle,
}

/// A snap point's disc (live D21).
pub const SNAP_DISC_PX: f32 = 10.0;

impl Overlay {
    pub fn is_empty(&self) -> bool {
        self.lines.is_empty() && self.points.is_empty() && self.infer.is_empty() && self.crosses.is_empty() && self.marks.is_empty() && self.tinted.is_empty() && self.dots.is_empty()
    }
    pub fn circle(&mut self, c: [f64; 2], r: f64, dashed: bool) {
        let pts = (0..=72).map(|i| {
            let t = i as f64 / 72.0 * std::f64::consts::TAU;
            [c[0] + r * t.cos(), c[1] + r * t.sin()]
        });
        self.lines.push((pts.collect(), dashed));
    }
    pub fn rect(&mut self, a: [f64; 2], b: [f64; 2], dashed: bool) {
        self.lines.push((vec![a, [b[0], a[1]], b, [a[0], b[1]], a], dashed));
    }

    pub fn to_render(&self, color: [u8; 4]) -> (LineData, PointData) {
        let look = &crate::palette::view().sheet;
        let mut l = LineData::default();
        for (pts, dashed) in &self.lines {
            for w in pts.windows(2) {
                l.segments.push(LineSegment {
                    a: [w[0][0] as f32, w[0][1] as f32, 0.5],
                    b: [w[1][0] as f32, w[1][1] as f32, 0.5],
                    color,
                    pick_id: 0,
                    width: 1.5,
                    style: LineSegment::ON_TOP | if *dashed { LineSegment::DASHED } else { 0 },
                    dash_from: 0.0,
                });
            }
        }
        for (pts, color, width) in &self.tinted {
            for w in pts.windows(2) {
                l.segments.push(LineSegment { a: [w[0][0] as f32, w[0][1] as f32, 0.5], b: [w[1][0] as f32, w[1][1] as f32, 0.5], color: *color, pick_id: 0, width: *width, style: LineSegment::ON_TOP, dash_from: 0.0 });
            }
        }
        for (a, b) in &self.infer {
            // Across the canvas: 10 m past both ends.
            let d = [b[0] - a[0], b[1] - a[1]];
            let len = d[0].hypot(d[1]);
            let (a, b) = if len > 1e-9 {
                let k = 1.0e4 / len;
                ([a[0] - d[0] * k, a[1] - d[1] * k], [b[0] + d[0] * k, b[1] + d[1] * k])
            } else {
                (*a, *b)
            };
            l.segments.push(LineSegment { a: [a[0] as f32, a[1] as f32, 0.5], b: [b[0] as f32, b[1] as f32, 0.5], color: look.guide.rgb8(), pick_id: 0, width: 2.0, style: LineSegment::ON_TOP | LineSegment::DASHED, dash_from: 0.0 });
        }
        for &(c, h) in &self.crosses {
            for (p, q) in [([c[0] - h, c[1] - h], [c[0] + h, c[1] + h]), ([c[0] - h, c[1] + h], [c[0] + h, c[1] - h])] {
                l.segments.push(LineSegment { a: [p[0] as f32, p[1] as f32, 0.5], b: [q[0] as f32, q[1] as f32, 0.5], color: look.guide_cross.rgb8(), pick_id: 0, width: 1.5, style: LineSegment::ON_TOP, dash_from: 0.0 });
            }
        }
        let mut discs = Vec::new();
        let mut vivid = Vec::new();
        for &(c, kind, s) in &self.marks {
            let h = s * 0.5;
            let pts: Vec<[f64; 2]> = match kind {
                SnapMark::Disc => {
                    discs.push((c, look.snap.rgb8()));
                    continue;
                }
                SnapMark::PickedDisc => {
                    discs.push((c, look.selected.rgb8()));
                    continue;
                }
                SnapMark::VividDisc => {
                    vivid.push(c);
                    continue;
                }
                SnapMark::Hourglass => {
                    let g = [[c[0] - h, c[1] + h], [c[0] + h, c[1] + h], [c[0] - h, c[1] - h], [c[0] + h, c[1] - h], [c[0] - h, c[1] + h]];
                    for w in g.windows(2) {
                        l.segments.push(LineSegment { a: [w[0][0] as f32, w[0][1] as f32, 0.5], b: [w[1][0] as f32, w[1][1] as f32, 0.5], color: look.on_line.rgb8(), pick_id: 0, width: 1.5, style: LineSegment::ON_TOP, dash_from: 0.0 });
                    }
                    continue;
                }
                SnapMark::Box => {
                    let sq = [[c[0] - h, c[1] - h], [c[0] + h, c[1] - h], [c[0] + h, c[1] + h], [c[0] - h, c[1] + h], [c[0] - h, c[1] - h]];
                    for w in sq.windows(2) {
                        l.segments.push(LineSegment { a: [w[0][0] as f32, w[0][1] as f32, 0.5], b: [w[1][0] as f32, w[1][1] as f32, 0.5], color: look.anchor.rgb8(), pick_id: 0, width: 2.0, style: LineSegment::ON_TOP, dash_from: 0.0 });
                    }
                    continue;
                }
                SnapMark::Square => vec![[c[0] - h, c[1] - h], [c[0] + h, c[1] - h], [c[0] + h, c[1] + h], [c[0] - h, c[1] + h], [c[0] - h, c[1] - h]],
                SnapMark::Triangle => vec![[c[0] - h, c[1] - h * 0.8], [c[0] + h, c[1] - h * 0.8], [c[0], c[1] + h], [c[0] - h, c[1] - h * 0.8]],
                SnapMark::Diamond => vec![[c[0], c[1] - h], [c[0] + h, c[1]], [c[0], c[1] + h], [c[0] - h, c[1]], [c[0], c[1] - h]],
                SnapMark::Circle => (0..=24).map(|i| {
                    let t = i as f64 / 24.0 * std::f64::consts::TAU;
                    [c[0] + h * t.cos(), c[1] + h * t.sin()]
                }).collect(),
            };
            for w in pts.windows(2) {
                l.segments.push(LineSegment { a: [w[0][0] as f32, w[0][1] as f32, 0.5], b: [w[1][0] as f32, w[1][1] as f32, 0.5], color: look.mark.rgb8(), pick_id: 0, width: 2.0, style: LineSegment::ON_TOP, dash_from: 0.0 });
            }
        }
        let mut p = PointData::default();
        for (c, color) in discs {
            p.points.push(PointSprite { position: [c[0] as f32, c[1] as f32, 0.5], color, pick_id: 0, size: SNAP_DISC_PX, style: 2, _pad: 0 });
        }
        for c in vivid {
            p.points.push(PointSprite { position: [c[0] as f32, c[1] as f32, 0.5], color: look.point_rim.rgb8(), pick_id: 0, size: SNAP_DISC_PX + 4.0, style: 2, _pad: 0 });
            p.points.push(PointSprite { position: [c[0] as f32, c[1] as f32, 0.5], color: look.point.rgb8(), pick_id: 0, size: SNAP_DISC_PX, style: 2, _pad: 0 });
        }
        for q in &self.points {
            p.points.push(PointSprite { position: [q[0] as f32, q[1] as f32, 0.5], color: look.mark.rgb8(), pick_id: 0, size: 9.0, style: 2, _pad: 0 });
        }
        for (q, color) in &self.dots {
            p.points.push(PointSprite { position: [q[0] as f32, q[1] as f32, 0.5], color: *color, pick_id: 0, size: 9.0, style: 2, _pad: 0 });
        }
        (l, p)
    }
}

#[cfg(test)]
mod vivid_tests {
    use super::*;

    /// The point tools' vertex is a disc in a wider rim; other tools' is a plain disc, and a picked one has a colour of its own.
    #[test]
    fn only_a_vivid_disc_has_a_rim_in_both_looks() {
        if !crate::in_classic::in_both_looks(module_path!(), "only_a_vivid_disc_has_a_rim_in_both_looks") {
            return;
        }
        let sheet = &crate::palette::view().sheet;
        let discs = |mark| {
            let o = Overlay { marks: vec![([1.0, 2.0], mark, 0.0)], ..Default::default() };
            o.to_render([0, 0, 0, 255]).1.points.iter().map(|q| (q.color, q.size)).collect::<Vec<_>>()
        };
        let (vivid, plain, picked) = (discs(SnapMark::VividDisc), discs(SnapMark::Disc), discs(SnapMark::PickedDisc));
        assert_eq!(vivid.iter().map(|d| d.0).collect::<Vec<_>>(), [sheet.point_rim.rgb8(), sheet.point.rgb8()], "the rim under the disc");
        assert!(vivid[0].1 > vivid[1].1, "the rim shows round the disc: {vivid:?}");
        assert_eq!((&plain[..], &picked[..]), (&[(sheet.snap.rgb8(), SNAP_DISC_PX)][..], &[(sheet.selected.rgb8(), SNAP_DISC_PX)][..]));
        assert_ne!(sheet.snap.rgb8(), sheet.selected.rgb8(), "a picked disc beside a plain one");
    }

    /// Live drw-dims-1123 INDEX: the point tools' vertex is a saturated disc in a light rim, other tools' the D21 disc.
    #[test]
    fn a_vivid_disc_is_saturated_in_a_light_rim() {
        if !crate::in_classic::in_classic(module_path!(), "a_vivid_disc_is_saturated_in_a_light_rim") {
            return;
        }
        let o = Overlay { marks: vec![([1.0, 2.0], SnapMark::VividDisc, 0.0), ([3.0, 4.0], SnapMark::Disc, 0.0), ([5.0, 6.0], SnapMark::PickedDisc, 0.0)], ..Default::default() };
        let (_, p) = o.to_render([0, 0, 0, 255]);
        let colours: Vec<([u8; 4], f32)> = p.points.iter().map(|q| (q.color, q.size)).collect();
        assert!(colours.contains(&([216, 165, 102, 255], SNAP_DISC_PX)) && colours.contains(&([0xcc, 0x92, 0x5c, 255], 10.0)), "{colours:?}");
        assert!(colours.contains(&([255, 110, 32, 255], SNAP_DISC_PX)) && colours.iter().any(|(c, s)| *c == [255, 234, 223, 255] && *s > SNAP_DISC_PX), "{colours:?}");
    }
}
