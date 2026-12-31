//! Converts an assembled drawing sheet into GPU render data: the paper as a
//! white quad, every polyline (dashed on the CPU with true ISO patterns in
//! sheet millimeters) and text (stroke font) as screen-space line segments,
//! and arrowheads as filled triangles. Sheet millimeters are world units on
//! the z = 0 plane, seen by an orthographic top camera.

use crate::drawing_view::sheet_marks;
use noshape_model::drawing::build::BuiltSheet;
use noshape_model::drawing::font;
use noshape_model::drawing::sheet::{LineStyle, SheetGeometry, Text2, dash};
use noshape_render::{LineData, LineSegment, MeshData};
use std::borrow::Cow;
use std::collections::HashSet;

// Onshape draws sheet ink pure black.
const INK: [u8; 4] = [0, 0, 0, 255];
/// The paper's outline in the editor (live: about rgb 89 on the 1 px edge).
const PAPER_EDGE: [u8; 4] = [89, 89, 89, 255];
const TANGENT_INK: [u8; 4] = [70, 70, 78, 255];


pub fn px_width(style: LineStyle, zoom: f64) -> f32 {
    pen_px(style, style.width_mm(), zoom)
}

/// Pixel width of a `width_mm` pen on a `style` line at a zoom: screen
/// pixels per pen millimetre per zoom calibrated on visible edges (0.5625
/// for their 0.40 mm pen, as 0.45 was for the 0.5 mm they had); the
/// other styles keep 0.45 until their pens are live's too.
pub fn pen_px(style: LineStyle, width_mm: f64, zoom: f64) -> f32 {
    let k = if matches!(style, LineStyle::Visible | LineStyle::Hidden | LineStyle::Tangent | LineStyle::Phantom) { 0.5625 } else { 0.45 };
    (width_mm * zoom * k).clamp(1.0, 7.0) as f32
}

fn push(lines: &mut LineData, pts: &[[f64; 2]], color: [u8; 4], pick: u32, width: f32) {
    for w in pts.windows(2) {
        lines.segments.push(LineSegment {
            a: [w[0][0] as f32, w[0][1] as f32, 0.0],
            b: [w[1][0] as f32, w[1][1] as f32, 0.0],
            color,
            pick_id: pick,
            width,
            style: 0,
            dash_from: 0.0,
        });
    }
}

/// All sheet polylines as line segments, plus texts the filled font
/// can't draw (the others: [`sheet_text`]).
/// `skip`: line ranges drawn separately (shaded views' edges); `ghost`: the picks drawn grey (a view being placed, its
/// edges and hatch, live2 place-1118).
pub fn sheet_lines(built: &BuiltSheet, zoom: f64, dangling_picks: &HashSet<u32>, skip: &[std::ops::Range<usize>], ghost: (&HashSet<u32>, [u8; 4]), paper: bool) -> LineData {
    let (ghost, ghost_ink) = ghost;
    let g = &built.geometry;
    let mut lines = LineData::default();
    lines.segments.reserve(g.lines.len() * 4);
    // The paper's outline, on screen only (live asb 10-24 "template frames"
    // (a): a thin grey line at the paper edge; the exports have none).
    if paper {
        let (w, h) = (g.width, g.height);
        push(&mut lines, &[[0.0, 0.0], [w, 0.0], [w, h], [0.0, h], [0.0, 0.0]], PAPER_EDGE, 0, 1.0);
    }
    for li in 0..g.lines.len() {
        if !skip.iter().any(|r| r.contains(&li)) {
            let ink = g.lines.get(li).filter(|l| ghost.contains(&l.pick)).map(|_| ghost_ink);
            push_sheet_line(&mut lines, built, li, zoom, dangling_picks, ink, true);
        }
    }
    // Drawing properties › Dimensions › Underline overridden dimensions.
    if g.style.underline_overridden {
        for &i in &g.overridden {
            let Some(t) = g.texts.get(i) else { continue };
            let b = font::text_box(t);
            let color = g.text_color(i).map(|c| [c[0], c[1], c[2], 255]).unwrap_or(INK);
            push(&mut lines, &[b[0], b[1]], color, t.pick, px_width(LineStyle::Thin, zoom));
        }
    }
    // Texts with symbols the filled font lacks (GD&T) stay stroked, and SHX
    // shape fonts are single strokes.
    for (ti, t) in text_pieces(g).filter(|(ti, t)| font::text_is_stroked(t, g.text_font(*ti))) {
        let color = if dangling_picks.contains(&t.pick) { sheet_marks().dangling.rgb8() } else { g.text_color(ti).map(|c| [c[0], c[1], c[2], 255]).unwrap_or(INK) };
        let width = (t.height * 0.07 * zoom).clamp(1.0, 4.0) as f32;
        for s in font::text_strokes_font(&t, g.text_font(ti)) {
            push(&mut lines, &s, color, t.pick, width);
        }
    }
    lines
}

/// The sheet's texts in the pieces they are drawn in ([`font::text_pieces`]), each with its text's index.
fn text_pieces(g: &SheetGeometry) -> impl Iterator<Item = (usize, Cow<'_, Text2>)> {
    g.texts.iter().enumerate().flat_map(|(ti, t)| font::text_pieces(t, g.text_font(ti)).into_iter().map(move |p| (ti, p)))
}

/// The lines `range` of the sheet (with their pick ids, or none).
pub fn range_lines(built: &BuiltSheet, range: std::ops::Range<usize>, zoom: f64, picked: bool) -> LineData {
    let mut lines = LineData::default();
    for li in range {
        push_sheet_line(&mut lines, built, li, zoom, &HashSet::new(), None, picked);
    }
    lines
}

fn push_sheet_line(lines: &mut LineData, built: &BuiltSheet, li: usize, zoom: f64, dangling_picks: &HashSet<u32>, ghost: Option<[u8; 4]>, picked: bool) {
    let g = &built.geometry;
    let Some(l) = g.lines.get(li).filter(|l| l.points.len() >= 2) else { return };
    let color = if let Some(ink) = ghost {
        ink
    } else if dangling_picks.contains(&l.pick) {
        sheet_marks().dangling.rgb8()
    } else if let Some(c) = g.line_color(li) {
        [c[0], c[1], c[2], 255]
    } else if matches!(l.style, LineStyle::Tangent | LineStyle::Phantom) {
        TANGENT_INK
    } else {
        INK
    };
    // Adjust linestyle pens override the style's width and dashes.
    let (width_mm, dashes) = g.line_pen(li);
    let width = pen_px(l.style, width_mm, zoom);
    let capped;
    let points = match l.points[..] {
        [a, b] if zoom > 0.0 && g.square_caps.binary_search(&li).is_ok() => {
            capped = run_on(a, b, width as f64 / zoom / 2.0);
            &capped[..]
        }
        _ => &l.points[..],
    };
    for piece in dash(points, l.closed, &dashes, g.line_dash_phase(li)) {
        push(lines, &piece, color, if picked { l.pick } else { 0 }, width);
    }
}

/// The line `a`–`b` run on `d` (mm) past both ends.
fn run_on(a: [f64; 2], b: [f64; 2], d: f64) -> [[f64; 2]; 2] {
    let len = (b[0] - a[0]).hypot(b[1] - a[1]);
    if len < 1e-9 {
        return [a, b];
    }
    let u = [(b[0] - a[0]) / len * d, (b[1] - a[1]) / len * d];
    [[a[0] - u[0], a[1] - u[1]], [b[0] + u[0], b[1] + u[1]]]
}

/// Sheet texts as filled glyphs (Onshape's sheet text is a filled sans
/// font): (ink, dangling) meshes, picked with the text's pick id; the texts of the `hidden` picks left out.
pub fn sheet_text(built: &BuiltSheet, dangling_picks: &HashSet<u32>, hidden: &HashSet<u32>) -> (MeshData, MeshData) {
    let (mut ink, mut red) = (MeshData::default(), MeshData::default());
    for (ti, t) in text_pieces(&built.geometry).filter(|(_, t)| !hidden.contains(&t.pick)) {
        // Colored texts go to [`sheet_colored`].
        if t.text.trim().is_empty() || font::text_is_stroked(&t, built.geometry.text_font(ti)) || built.geometry.text_color(ti).is_some() {
            continue;
        }
        let (pts, idx) = font::text_fill_font(&t, built.geometry.text_font(ti));
        let m = if dangling_picks.contains(&t.pick) { &mut red } else { &mut ink };
        let base = m.positions.len() as u32;
        for p in pts {
            m.positions.push([p[0] as f32, p[1] as f32, 0.0]);
            m.normals.push([0.0, 0.0, 1.0]);
            m.pick_ids.push(t.pick);
        }
        m.indices.extend(idx.into_iter().map(|i| base + i));
    }
    (ink, red)
}

/// Arrowheads and other fills as triangles. The renderer shades meshes, so
/// the ink color is chosen (slightly negative) such that a face pointing at
/// the top camera comes out black.
pub fn sheet_fills(built: &BuiltSheet) -> MeshData {
    let mut m = MeshData::default();
    for (fi, f) in built.geometry.fills.iter().enumerate() {
        if f.points.len() < 3 || built.geometry.fill_color(fi).is_some() {
            continue;
        }
        let base = m.positions.len() as u32;
        for p in &f.points {
            m.positions.push([p[0] as f32, p[1] as f32, 0.0]);
            m.normals.push([0.0, 0.0, 1.0]);
            m.pick_ids.push(0);
        }
        for i in 1..f.points.len() as u32 - 1 {
            m.indices.extend_from_slice(&[base, base + i, base + i + 1]);
        }
    }
    m
}

/// Onshape's grey behind property fields in title blocks and notes.
const PROPERTY_BACKGROUND: [u8; 3] = [0xe6, 0xe6, 0xe6];

/// Backdrops (colored areas under all the ink), one mesh per color.
pub fn sheet_backdrops(built: &BuiltSheet) -> ColoredMeshes {
    let mut out: ColoredMeshes = Vec::new();
    // Property fields' grey background (screen only) under the rest.
    let fields = built.geometry.field_backdrops.iter().map(|p| (p, &PROPERTY_BACKGROUND));
    for (pts, c) in fields.chain(built.geometry.backdrops.iter().map(|(p, c)| (p, c))) {
        if pts.len() < 3 {
            continue;
        }
        let i = match out.iter().position(|x| x.1 == *c) {
            Some(i) => i,
            None => {
                out.push((MeshData::default(), *c));
                out.len() - 1
            }
        };
        let m = &mut out[i].0;
        let base = m.positions.len() as u32;
        for p in pts {
            m.positions.push([p[0] as f32, p[1] as f32, 0.0]);
            m.normals.push([0.0, 0.0, 1.0]);
            m.pick_ids.push(0);
        }
        for k in 1..pts.len() as u32 - 1 {
            m.indices.extend_from_slice(&[base, base + k, base + k + 1]);
        }
    }
    out
}

/// Colored fills and filled texts, one mesh per color: (fills, texts).
/// Meshes by color.
pub type ColoredMeshes = Vec<(MeshData, [u8; 3])>;

pub fn sheet_colored(built: &BuiltSheet) -> (ColoredMeshes, ColoredMeshes) {
    let g = &built.geometry;
    let mut fills: ColoredMeshes = Vec::new();
    let mut texts: ColoredMeshes = Vec::new();
    let slot = |v: &mut ColoredMeshes, c: [u8; 3]| -> usize {
        match v.iter().position(|x| x.1 == c) {
            Some(i) => i,
            None => {
                v.push((MeshData::default(), c));
                v.len() - 1
            }
        }
    };
    let add = |m: &mut MeshData, pts: &[[f64; 2]], idx: &[u32], pick: u32| {
        let base = m.positions.len() as u32;
        for p in pts {
            m.positions.push([p[0] as f32, p[1] as f32, 0.0]);
            m.normals.push([0.0, 0.0, 1.0]);
            m.pick_ids.push(pick);
        }
        m.indices.extend(idx.iter().map(|i| base + i));
    };
    for (fi, f) in g.fills.iter().enumerate() {
        let Some(c) = g.fill_color(fi) else { continue };
        if f.points.len() < 3 {
            continue;
        }
        let idx: Vec<u32> = (1..f.points.len() as u32 - 1).flat_map(|i| [0, i, i + 1]).collect();
        let i = slot(&mut fills, c);
        add(&mut fills[i].0, &f.points, &idx, 0);
    }
    for (ti, t) in text_pieces(g) {
        let Some(c) = g.text_color(ti) else { continue };
        if t.text.trim().is_empty() || font::text_is_stroked(&t, g.text_font(ti)) {
            continue;
        }
        let (pts, idx) = font::text_fill_font(&t, g.text_font(ti));
        let i = slot(&mut texts, c);
        add(&mut texts[i].0, &pts, &idx, t.pick);
    }
    (fills, texts)
}

/// Linear ink color for meshes (see [`sheet_fills`]).
pub const FILL_COLOR: [f32; 4] = [-0.07, -0.07, -0.07, 1.0];

/// A rectangle as a mesh at depth `z`.
pub fn quad(x0: f64, y0: f64, x1: f64, y1: f64, z: f32) -> MeshData {
    let p = |x: f64, y: f64| [x as f32, y as f32, z];
    MeshData {
        positions: vec![p(x0, y0), p(x1, y0), p(x1, y1), p(x0, y1)],
        normals: vec![[0.0, 0.0, 1.0]; 4],
        pick_ids: vec![0; 4],
        indices: vec![0, 1, 2, 0, 2, 3],
    }
}

// The tool overlay is GUI-free (shared with the agent API).
pub use noshape_scene::drawing_tools::{Overlay, SnapMark, SNAP_DISC_PX};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dashes_follow_pattern() {
        let d = dash(&[[0.0, 0.0], [10.0, 0.0]], false, &[3.0, 1.5], 0.0);
        assert_eq!(d.len(), 3);
        assert!((d[0][1][0] - 3.0).abs() < 1e-9);
        assert!((d[1][0][0] - 4.5).abs() < 1e-9);
        assert_eq!(dash(&[[0.0, 0.0], [1.0, 0.0]], false, &[], 0.0).len(), 1);
        // Live's 40 mm Dashed edge: 4.125, gap, 3 × (6.35, gap), 4.125.
        let ph = noshape_model::drawing::sheet::centered_phase(40.0, &[6.35, 3.175]);
        let d = dash(&[[0.0, 0.0], [40.0, 0.0]], false, &[6.35, 3.175], ph);
        let lens: Vec<f64> = d.iter().map(|p| p[p.len() - 1][0] - p[0][0]).collect();
        assert_eq!(lens.len(), 5, "{lens:?}");
        assert!((lens[0] - 4.125).abs() < 1e-9 && (lens[4] - 4.125).abs() < 1e-9 && (lens[2] - 6.35).abs() < 1e-9, "{lens:?}");
    }

    /// DRW-CALLOUT-FONT-AND-ARROW: a line with a ⌀ was all thin strokes; only a symbol the font lacks still is.
    #[test]
    fn a_diameter_sign_keeps_its_line_filled() {
        use noshape_model::drawing::{Annotation, AnnotationKind, Drawing, Sheet, build::render_sheet, views::{Sources, ViewCache}};
        let strokes_of = |text: &str| {
            let kind = AnnotationKind::Note { text: text.into(), height_mm: 3.0, style: Default::default() };
            let drawing = Drawing { sheets: vec![Sheet { annotations: vec![Annotation { id: 7, kind, position: [80.0, 100.0], ..Default::default() }], ..Default::default() }], ..Default::default() };
            let built = render_sheet(&drawing, 0, &Sources::new(), &ViewCache::new(), false).unwrap();
            let pick = built.geometry.texts.iter().find(|t| t.text.contains("THRU")).expect("the note").pick;
            let none = HashSet::new();
            let filled = sheet_text(&built, &none, &none).0.pick_ids.iter().filter(|p| **p == pick).count();
            (sheet_lines(&built, 4.0, &none, &[], (&none, INK), false).segments.iter().filter(|s| s.pick_id == pick).count(), filled)
        };
        let (plain, words) = strokes_of("THRU");
        let (diameter, more) = strokes_of("⌀.197 THRU");
        assert!(plain == 0 && diameter == 0 && more > words && words > 0, "{plain} {diameter} strokes, {words} {more} filled");
        let (depth, letters) = strokes_of("↧ THRU");
        assert!(depth > 0 && letters == words, "the ↧ alone in strokes: {depth}, {letters} filled");
    }
}

#[cfg(test)]
mod dangling_tests {
    #[::core::prelude::v1::test]
    fn dangling_annotations_are_live_orange_red() {
        assert_eq!(super::sheet_marks().dangling.rgb8(), [0xdd, 0x52, 0x28, 255]);
    }
}
