//! Tabs' pictures at the thumbnail size (moved from the app's `tab_manager`): a Part Studio's or an Assembly's
//! shaded render and a drawing's first sheet, as the Tab manager, the Feature Studio Import panel, version
//! properties and the release dialogs show them.

use gpui_kit::RenderImage;
use noshape_model::document::{TabContent, TabId};

/// A Part Studio's (or Assembly's) shaded picture at the thumbnail size, as
/// the Tab manager and the Feature Studio Import panel show them. Runs the
/// evaluation; call it off the UI thread.
pub async fn tab_thumbnail(
    doc: &noshape_model::Document,
    tab: TabId,
    assembly: bool,
    evaluator: &parking_lot::Mutex<noshape_model::assembly::eval::AssemblyEvaluator>,
    gpu: &crate::gpu::Gpu,
) -> Option<std::sync::Arc<RenderImage>> {
    let scene = if assembly {
        let Some(TabContent::Assembly(a)) = doc.tab(tab).map(|t| &t.content) else { return None };
        let result = evaluator.lock().evaluate(doc, a, &Default::default(), None);
        noshape_scene::asm_scene::build(&result, &Default::default(), &mut Default::default(), gpu.uploader()).scene
    } else {
        let result = evaluator.lock().studio(doc, tab, &Default::default())?;
        let opts = crate::scene_builder::SceneOptions { show_planes: false, show_sketches: false, show_origin: false, ..Default::default() };
        crate::scene_builder::build(&result.display, &opts, &mut Default::default(), gpu.uploader()).scene
    };
    let (lo, hi) = scene.bounds()?;
    let (w, h) = crate::gpu::THUMBNAIL_SIZE;
    let camera = crate::start_thumbnail::fit_camera(lo.as_dvec3(), hi.as_dvec3(), w as f64 / h as f64);
    let (scene, style) = (std::sync::Arc::new(scene), crate::start_thumbnail::thumbnail_style());
    if noshape_ui::floating() {
        let png = gpu.render_png_supersampled(scene, camera, style, (w * 2 * CUT, h * 2 * CUT), 1, CUT as f32).await.ok()?;
        return Some(shown(cut_out(&image::load_from_memory_with_format(&png, image::ImageFormat::Png).ok()?.to_rgba8())));
    }
    let png = gpu.render_thumbnail(scene, camera, style).await.ok()?;
    decode(&png)
}

/// Each part's picture alone at the thumbnail size (several parts' Properties list), in `parts`' order.
pub async fn part_thumbnails(display: &noshape_model::display::StudioDisplay, parts: &[noshape_model::reference::BodyId], gpu: &crate::gpu::Gpu) -> Vec<Option<std::sync::Arc<RenderImage>>> {
    let mut out = Vec::with_capacity(parts.len());
    for p in parts {
        let mut d = display.clone();
        for b in &mut d.bodies {
            b.hidden = &b.id != p;
        }
        let opts = crate::scene_builder::SceneOptions { show_planes: false, show_sketches: false, show_origin: false, ..Default::default() };
        let scene = crate::scene_builder::build(&d, &opts, &mut Default::default(), gpu.uploader()).scene;
        let Some((lo, hi)) = scene.bounds() else {
            out.push(None);
            continue;
        };
        let (w, h) = crate::gpu::THUMBNAIL_SIZE;
        let camera = crate::start_thumbnail::fit_camera(lo.as_dvec3(), hi.as_dvec3(), w as f64 / h as f64);
        let png = gpu.render_thumbnail(std::sync::Arc::new(scene), camera, crate::start_thumbnail::thumbnail_style()).await.ok();
        out.push(png.as_deref().and_then(decode));
    }
    out
}

/// How many pixels of the drawn part make one side of a pixel of its picture.
const CUT: u32 = 4;

/// The part in `drawn` on nothing, `CUT` times smaller, its edge as smooth as a line on screen: the white ground is cut away
/// with the pixels that mixed with it.
pub(crate) fn cut_out(drawn: &image::RgbaImage) -> image::RgbaImage {
    let ground = |x: u32, y: u32| drawn.get_pixel(x, y).0[..3].iter().all(|c| *c >= 250);
    let (w, h) = drawn.dimensions();
    let kept = |x: u32, y: u32| (x.saturating_sub(1)..=(x + 1).min(w - 1)).all(|x| (y.saturating_sub(1)..=(y + 1).min(h - 1)).all(|y| !ground(x, y)));
    image::RgbaImage::from_fn(w / CUT, h / CUT, |x, y| {
        let (mut sum, mut n) = ([0u32; 3], 0);
        for (x, y) in (0..CUT * CUT).map(|i| (x * CUT + i % CUT, y * CUT + i / CUT)).filter(|(x, y)| kept(*x, *y)) {
            let p = drawn.get_pixel(x, y).0;
            (0..3).for_each(|c| sum[c] += p[c] as u32);
            n += 1;
        }
        let [r, g, b] = sum.map(|s| (s / n.max(1)) as u8);
        image::Rgba([r, g, b, (n * 255 / (CUT * CUT)) as u8])
    })
}

/// An image as GPUI draws it (BGRA).
fn shown(mut img: image::RgbaImage) -> std::sync::Arc<RenderImage> {
    img.pixels_mut().for_each(|p| p.0.swap(0, 2));
    std::sync::Arc::new(RenderImage::new(vec![image::Frame::new(img)]))
}

/// PNG -> GPUI image (BGRA); the white background becomes transparent so the
/// pictures sit on selected rows and the gray preview.
pub fn decode(png: &[u8]) -> Option<std::sync::Arc<RenderImage>> {
    let img = image::load_from_memory_with_format(png, image::ImageFormat::Png).ok()?;
    let mut rgba = img.to_rgba8();
    for px in rgba.as_chunks_mut::<4>().0 {
        px.swap(0, 2);
        if px[0] >= 250 && px[1] >= 250 && px[2] >= 250 {
            *px = [0; 4];
        }
    }
    Some(std::sync::Arc::new(RenderImage::new(vec![image::Frame::new(rgba)])))
}

/// A drawing's first sheet, rasterized (paper white, ink black) to the
/// thumbnail size: Onshape shows drawings as their sheet in the Tab manager.
/// `versions`: the documents at the versions pinned views show.
pub fn drawing_thumbnail(doc: &noshape_model::Document, versions: &std::collections::HashMap<String, noshape_model::Document>, drawing: &noshape_model::drawing::Drawing, name: String) -> Option<std::sync::Arc<RenderImage>> {
    use noshape_model::drawing::{build, font, occurrences, sheet::LineStyle, views};
    use tiny_skia::{Color, FillRule, Paint, PathBuilder, Pixmap, Stroke, Transform};
    let sources = views::regenerate_sources_with(doc, drawing, &|id| versions.get(id).cloned());
    let mut drawing = drawing.clone();
    occurrences::name_shown(&mut drawing, &sources);
    let info = build::SheetInfo { doc_name: String::new(), drawing_name: name, ..Default::default() };
    let g = build::render_sheet_with(&drawing, 0, &sources, &views::ViewCache::new(), false, &info)?.geometry;
    let (w, h) = crate::gpu::THUMBNAIL_SIZE;
    let mut pm = Pixmap::new(w, h)?;
    // Fit the sheet with a small margin; sheet y points up.
    let k = ((w as f64 - 8.) / g.width).min((h as f64 - 8.) / g.height);
    let (ox, oy) = ((w as f64 - g.width * k) * 0.5, (h as f64 + g.height * k) * 0.5);
    let to = |p: [f64; 2]| ((ox + p[0] * k) as f32, (oy - p[1] * k) as f32);
    let mut paper = PathBuilder::new();
    let (x0, y0) = to([0., g.height]);
    paper.push_rect(tiny_skia::Rect::from_xywh(x0, y0, (g.width * k) as f32, (g.height * k) as f32)?);
    let paper = paper.finish()?;
    let mut white = Paint::default();
    white.set_color(Color::WHITE);
    pm.fill_path(&paper, &white, FillRule::Winding, Transform::identity(), None);
    let mut ink = Paint::default();
    ink.set_color(Color::BLACK);
    ink.anti_alias = true;
    let fill = |pts: &[[f64; 2]], pm: &mut Pixmap| {
        let mut pb = PathBuilder::new();
        for (i, p) in pts.iter().enumerate() {
            let (x, y) = to(*p);
            if i == 0 { pb.move_to(x, y) } else { pb.line_to(x, y) }
        }
        pb.close();
        if let Some(path) = pb.finish() {
            pm.fill_path(&path, &ink, FillRule::Winding, Transform::identity(), None);
        }
    };
    for f in &g.fills {
        fill(&f.points, &mut pm);
    }
    for t in g.texts.iter().flat_map(|t| font::text_pieces(t, None)) {
        if font::fill_supported(&t.text) {
            let (pts, idx) = font::text_fill(&t);
            for tri in idx.chunks(3).filter(|c| c.len() == 3) {
                fill(&[pts[tri[0] as usize], pts[tri[1] as usize], pts[tri[2] as usize]], &mut pm);
            }
        }
    }
    for l in g.lines.iter().filter(|l| l.style != LineStyle::Hidden && l.points.len() >= 2) {
        let mut pb = PathBuilder::new();
        for (i, p) in l.points.iter().enumerate() {
            let (x, y) = to(*p);
            if i == 0 { pb.move_to(x, y) } else { pb.line_to(x, y) }
        }
        if l.closed {
            pb.close();
        }
        let Some(path) = pb.finish() else { continue };
        let stroke = Stroke { width: ((l.style.width_mm() * k) as f32).max(0.6), ..Default::default() };
        pm.stroke_path(&path, &ink, &stroke, Transform::identity(), None);
    }
    // Premultiplied RGBA → the BGRA frame GPUI draws.
    let mut rgba = image::RgbaImage::from_raw(w, h, pm.take())?;
    for px in rgba.as_chunks_mut::<4>().0 {
        px.swap(0, 2);
    }
    Some(std::sync::Arc::new(RenderImage::new(vec![image::Frame::new(rgba)])))
}

#[cfg(test)]
mod tests {
    use super::cut_out;

    /// A part whose edge crosses a pixel leaves it partly clear and in the part's own colour, never lighter.
    #[test]
    fn a_cut_out_parts_edge_is_clear_not_light() {
        let part = [200, 100, 50, 255];
        let drawn = image::RgbaImage::from_fn(16, 8, |x, _| image::Rgba(match x {
            0..5 => [255; 4],
            5 => [228, 178, 153, 255],
            _ => part,
        }));
        let cut = cut_out(&drawn);
        assert_eq!(cut.dimensions(), (4, 2));
        for y in 0..2 {
            let row: Vec<[u8; 4]> = (0..4).map(|x| cut.get_pixel(x, y).0).collect();
            assert_eq!(row, [[0; 4], [200, 100, 50, 127], part, part]);
        }
    }
}
