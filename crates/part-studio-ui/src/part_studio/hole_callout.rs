//! The hole callout Onshape draws in the graphics area while a Hole dialog
//! is open (live dialogs/hole-30, hole-35): text lying in the plane of the
//! hole's start face, on a shelf at the end of a leader whose arrow touches
//! the first hole's rim ("Ø6.35 THRU", "Ø6.350 H7 +0.015/−0.000 THRU").

use super::PartStudioView;
use crate::theme;
use glam::DVec3;
use gpui_kit::App;
use noshape_model::drawing::font;
use noshape_model::drawing::format::split_stacked;
use noshape_model::drawing::sheet::{Anchor, Text2};
use noshape_render::{Drawable, Instance, LineData, LineSegment, MeshData};

/// Screen sizes (px), live hole-callout-1119: face-on "Ø6.35 THRU" a 12 px cap and 95–96 px long at any zoom, from
/// 6 px past the knee, its baseline 8 px over the 108 px underline (6 px past the text); in another view the same
/// size lying in the face's plane.
const CAP_PX: f64 = 12.0;
/// From the hole's rim to the knee.
const LEADER_PX: f64 = 14.0;
const ARROW_PX: f64 = 10.0;
const TEXT_X_PX: f64 = 6.0;
const TEXT_Y_PX: f64 = 8.0;
/// The rim round text and leader (new look): wide enough to cover a part's edge between two letters.
const RIM_PX: f64 = 2.0;

impl PartStudioView {
    pub(super) fn hole_callout_overlay(&self, cx: &App) -> Vec<Instance> {
        let Some(e) = &self.edit else { return Vec::new() };
        let d = e.dialog.read(cx);
        if d.feature.type_id != "hole" {
            return Vec::new();
        }
        let Some(ctx) = &self.context else { return Vec::new() };
        let units = self.doc.read(cx).session.doc.settings.units;
        let Some((h, lines)) = noshape_model::interaction::hole_callout_3d(&ctx.holes, d.feature.id, &units) else { return Vec::new() };
        // The start face's plane: text runs along the model X axis seen in
        // it (live: along the block's long edge), up = normal × that.
        let n = -h.dir.normalize_or_zero();
        let mut u = DVec3::X - n * n.x;
        if u.length() < 1e-6 {
            u = DVec3::Y - n * n.y;
        }
        let u = u.normalize_or_zero();
        let v = n.cross(u);
        let vp = self.viewport.read(cx);
        let right = vp.camera.right();
        let (Some(p0), Some(p1)) = (vp.project(h.start), vp.project(h.start + right * 1e-3)) else { return Vec::new() };
        let wpp = 1e-3 / (p1 - p0).length().max(1e-9);
        // Leader up and to the right of the hole, the arrow on its rim.
        let w = (u * 0.385 + v * 0.923).normalize_or_zero();
        let r = h.diameter * 0.5;
        let tip = h.start + w * r;
        // Live (pattern-hole-1118 h1-p0 / h1-depth5 / h1-cbore): a short leader, the knee just past the arrowhead
        // by the hole, the text on the face beside it (was: run out to the part's edge, part-studio/433).
        let reach = r + LEADER_PX * wpp;
        let knee = h.start + w * reach;
        let cap = CAP_PX * wpp;
        let lift = n * (0.5 * wpp);
        let at = |o: DVec3, x: f64, y: f64| o + u * x + v * y + lift;
        let f32v = |p: DVec3| [p.x as f32, p.y as f32, p.z as f32];
        let mut mesh = MeshData::default();
        let mut strokes = LineData::default();
        let text = noshape_scene::palette::view().callout.text;
        let ink = theme::rgb8(text.hex());
        // A run of text from `x` on the baseline `y`; returns its width.
        let run = |mesh: &mut MeshData, strokes: &mut LineData, text: &str, x: f64, y: f64, height: f64| -> f64 {
            let mut x0 = x;
            // Filled where the sans font has the glyphs, stroked otherwise (↧ ⌴ ⌵).
            let mut chunks: Vec<(bool, String)> = Vec::new();
            for c in text.chars() {
                let fill = font::fill_supported(&c.to_string());
                match chunks.last_mut() {
                    Some((f, s)) if *f == fill => s.push(c),
                    _ => chunks.push((fill, c.to_string())),
                }
            }
            for (fill, s) in chunks {
                let t = Text2 { pos: [x0, y], height, text: s.clone(), angle: 0.0, anchor: Anchor::BottomLeft, pick: 0 };
                if fill {
                    let (pts, idx) = font::text_fill(&t);
                    let base = mesh.positions.len() as u32;
                    for p in &pts {
                        mesh.positions.push(f32v(at(knee, p[0], p[1])));
                        mesh.normals.push(f32v(n));
                        mesh.pick_ids.push(0);
                    }
                    mesh.indices.extend(idx.iter().map(|i| base + i));
                } else {
                    for pl in font::text_strokes(&t) {
                        let pts: Vec<[f32; 3]> = pl.iter().map(|p| f32v(at(knee, p[0], p[1]))).collect();
                        strokes.push_polyline(&pts, ink, 0, 1.2, LineSegment::ON_TOP);
                    }
                }
                x0 += font::text_width(&s, height) + height * 0.2;
            }
            x0 - x
        };
        // Lines stack upwards from the shelf, the first line on top.
        let mut width: f64 = 0.0;
        let line_h = cap * 1.6;
        for (i, line) in lines.iter().enumerate() {
            let y = TEXT_Y_PX * wpp + line_h * (lines.len() - 1 - i) as f64;
            let x = TEXT_X_PX * wpp;
            let w_line = match split_stacked(line) {
                (a, Some((up, lo)), b) => {
                    let mut x1 = x + run(&mut mesh, &mut strokes, a, x, y, cap);
                    let small = cap * 0.62;
                    let wu = run(&mut mesh, &mut strokes, up, x1, y + small * 0.95, small);
                    let wl = run(&mut mesh, &mut strokes, lo, x1, y - small * 0.25, small);
                    x1 += wu.max(wl) + cap * 0.3;
                    x1 + run(&mut mesh, &mut strokes, b.trim_start(), x1, y, cap) - x
                }
                (a, None, _) => run(&mut mesh, &mut strokes, a, x, y, cap),
            };
            width = width.max(w_line);
        }
        let shelf = knee + u * (width + 2.0 * TEXT_X_PX * wpp);
        let mut lines_data = LineData::default();
        lines_data.push_polyline(&[f32v(tip + lift), f32v(knee + lift), f32v(shelf + lift)], ink, 0, 1.0, LineSegment::ON_TOP);
        // Filled arrowhead on the rim, pointing at the hole.
        let side = n.cross(w).normalize_or_zero();
        let back = tip + w * ARROW_PX * wpp;
        let head = [tip + lift, back + side * (ARROW_PX * 0.3 * wpp) + lift, back - side * (ARROW_PX * 0.3 * wpp) + lift];
        let base = mesh.positions.len() as u32;
        for p in head {
            mesh.positions.push(f32v(p));
            mesh.normals.push(f32v(n));
            mesh.pick_ids.push(0);
        }
        mesh.indices.extend([base, base + 1, base + 2]);
        let up = self.gpu.uploader();
        let mut out = Vec::new();
        if let Some(rim) = noshape_scene::view_look::label_rim() {
            let rim_px = theme::rgb8(rim);
            let mut wide = LineData::default();
            for l in [&lines_data, &strokes] {
                wide.segments.extend(l.segments.iter().map(|s| LineSegment { color: rim_px, width: s.width + 2.0 * RIM_PX as f32, ..*s }));
            }
            out.push(Instance::new(Drawable::Lines(up.upload_lines(&wide))).per_primitive_color().unpickable().ignore_clip().layer(28));
            // The glyphs again, moved out all round.
            let mut round = MeshData::default();
            for k in 0..8 {
                let (sin, cos) = (k as f64 * std::f64::consts::FRAC_PI_4).sin_cos();
                let off = f32v((u * cos + v * sin) * (RIM_PX * wpp));
                let base = round.positions.len() as u32;
                round.positions.extend(mesh.positions.iter().map(|p| [p[0] + off[0], p[1] + off[1], p[2] + off[2]]));
                round.normals.extend(&mesh.normals);
                round.pick_ids.extend(&mesh.pick_ids);
                round.indices.extend(mesh.indices.iter().map(|i| base + i));
            }
            out.push(Instance::new(Drawable::Mesh(up.upload_mesh(&round))).with_color(theme::lin(rim)).unlit().unpickable().ignore_clip().on_top().layer(28));
        }
        out.push(Instance::new(Drawable::Lines(up.upload_lines(&lines_data))).per_primitive_color().unpickable().ignore_clip().layer(30));
        if !strokes.segments.is_empty() {
            out.push(Instance::new(Drawable::Lines(up.upload_lines(&strokes))).per_primitive_color().unpickable().ignore_clip().layer(30));
        }
        if !mesh.indices.is_empty() {
            // Through everything as its leader, not depth-tested half a pixel over the face: there it lost most of
            // its fill and read pale and hollow (live's glyphs solid black).
            out.push(Instance::new(Drawable::Mesh(up.upload_mesh(&mesh))).with_color(theme::linear(text)).unlit().unpickable().ignore_clip().on_top().layer(30));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Live hole-callout-1119: face-on "Ø6.35 THRU" is 95–96 px long at its 12 px cap, its underline 108 px.
    #[test]
    fn the_callout_text_is_lives_length() {
        let text = "Ø6.35 THRU";
        assert!(font::fill_supported(text), "drawn in one filled run");
        let long = font::text_width(text, CAP_PX);
        assert!((92.0..=99.0).contains(&long), "{text}: {long} px (live 95–96)");
        let underline = long + 2.0 * TEXT_X_PX;
        assert!((104.0..=111.0).contains(&underline), "underline {underline} px (live 108)");
    }
}
