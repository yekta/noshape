//! The local document library's entries (the start window's documents list, the drawing Insert view picker's Other
//! documents): what a scan of the `.noshape` files reports. The scan itself is `start_library`.

use gpui_kit::RenderImage;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub use noshape_ops::doc_library::EXT;

#[derive(Clone)]
pub struct DocEntry {
    pub path: PathBuf,
    /// Display name (store metadata name, else the file stem).
    pub name: String,
    /// Last change (unix ms): the store's `modified`, else the file mtime.
    pub modified: i64,
    /// When it was made (unix ms, its first change; 0 if unknown).
    pub created: i64,
    /// Author of the latest change ("Modified by").
    pub modified_by: String,
    /// Author of the first change ("Owned by").
    pub owner: String,
    /// Document description (the "Description" column).
    pub description: String,
    /// The workspace it opens in (the row's "⚲ Main" chip).
    pub workspace: String,
    pub thumbnail: Option<Arc<RenderImage>>,
    /// Half as large, for rows and cards: drawn four times smaller, `thumbnail` has jagged edges.
    pub thumbnail_small: Option<Arc<RenderImage>>,
    /// Position in the recent list.
    pub recent_rank: Option<usize>,
    /// Could not be read as a noshape document.
    pub broken: bool,
    /// In the Trash (`path` is the trashed copy).
    pub trashed: bool,
}

impl DocEntry {
    pub fn folder(&self) -> &Path {
        self.path.parent().unwrap_or(Path::new(""))
    }
}

/// A decoded thumbnail at half its size, smoothed.
pub fn small_thumbnail(full: &RenderImage) -> Option<Arc<RenderImage>> {
    let size = full.size(0);
    let (w, h) = (u32::try_from(size.width.0).ok()?, u32::try_from(size.height.0).ok()?);
    let mut whole = image::RgbaImage::from_raw(w, h, full.as_bytes(0)?.to_vec())?;
    // Averaged with each colour by its share of alpha.
    for px in whole.as_chunks_mut::<4>().0 {
        let alpha = u32::from(px[3]);
        for c in &mut px[..3] {
            *c = (u32::from(*c) * alpha / 255) as u8;
        }
    }
    let mut half = image::imageops::resize(&whole, w / 2, h / 2, image::imageops::FilterType::Triangle);
    for px in half.as_chunks_mut::<4>().0 {
        let alpha = u32::from(px[3]);
        if alpha > 0 {
            for c in &mut px[..3] {
                *c = (u32::from(*c) * 255 / alpha).min(255) as u8;
            }
        }
    }
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(half)])))
}

/// A document's PNG thumbnail as a GPUI image (the white background transparent, as Onshape's rows).
pub fn decode_thumbnail(png: &[u8]) -> Option<Arc<RenderImage>> {
    let img = image::load_from_memory_with_format(png, image::ImageFormat::Png).ok()?;
    let mut rgba = img.to_rgba8();
    // GPUI render images are BGRA. The white background becomes
    // transparent so thumbnails sit on hovered and selected rows like
    // Onshape's.
    for px in rgba.as_chunks_mut::<4>().0 {
        px.swap(0, 2);
    }
    if noshape_ui::floating() {
        clear_ground(&mut rgba);
        soften_edge(&mut rgba);
    } else {
        for px in rgba.pixels_mut().filter(|px| white(px)) {
            *px = image::Rgba([0; 4]);
        }
    }
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(rgba)])))
}

fn white(px: &image::Rgba<u8>) -> bool {
    px[0] >= 250 && px[1] >= 250 && px[2] >= 250
}

/// Clears the white round a picture and seen through its holes, but not a highlight on the part: that is never a whole
/// 5 x 5 block of white.
fn clear_ground(img: &mut image::RgbaImage) {
    let (w, h) = img.dimensions();
    let block = |img: &image::RgbaImage, x: u32, y: u32| (y.saturating_sub(2)..=(y + 2).min(h - 1)).all(|ny| (x.saturating_sub(2)..=(x + 2).min(w - 1)).all(|nx| white(img.get_pixel(nx, ny))));
    let mut todo: Vec<(u32, u32)> = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).filter(|&(x, y)| white(img.get_pixel(x, y)) && block(img, x, y)).collect();
    while let Some((x, y)) = todo.pop() {
        if !white(img.get_pixel(x, y)) {
            continue;
        }
        img.put_pixel(x, y, image::Rgba([0; 4]));
        todo.extend([(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)].into_iter().filter(|&(x, y)| x < w && y < h));
    }
}

/// Takes the white out of the pixels along the cleared background, so no light rim shows on a dark ground: each gets the
/// darkest colour next to it, and the alpha that gives its own colour on white.
fn soften_edge(img: &mut image::RgbaImage) {
    let (w, h) = img.dimensions();
    let before = img.clone();
    let light = |px: &image::Rgba<u8>| u32::from(px[0]) + u32::from(px[1]) + u32::from(px[2]);
    for (x, y, px) in img.enumerate_pixels_mut() {
        if px[3] == 0 {
            continue;
        }
        let near = (y.saturating_sub(1)..=(y + 1).min(h - 1)).flat_map(|ny| (x.saturating_sub(1)..=(x + 1).min(w - 1)).map(move |nx| (nx, ny)));
        let near = near.map(|(nx, ny)| before.get_pixel(nx, ny));
        if near.clone().all(|n| n[3] > 0) {
            continue;
        }
        let Some(dark) = near.filter(|n| n[3] > 0).min_by_key(|n| light(n)) else { continue };
        let alpha = (765 - light(px)) * 255 / (765 - light(dark)).max(1);
        *px = image::Rgba([dark[0], dark[1], dark[2], alpha.min(255) as u8]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A gray part with a white highlight on a white ground: only the ground goes, and the part's blended rim keeps no white.
    #[test]
    fn a_previews_ground_goes_and_its_highlight_stays() {
        let mut img = image::RgbaImage::from_pixel(40, 40, image::Rgba([255; 4]));
        for (x, y, px) in img.enumerate_pixels_mut() {
            let (dx, dy) = (x.abs_diff(20), y.abs_diff(20));
            if dx <= 10 && dy <= 10 && !(dx <= 4 && dy <= 1) {
                *px = image::Rgba(if dx.max(dy) == 10 { [178, 178, 178, 255] } else { [100, 100, 100, 255] });
            }
        }
        clear_ground(&mut img);
        soften_edge(&mut img);
        assert_eq!(img.get_pixel(2, 2)[3], 0);
        assert_eq!(*img.get_pixel(20, 20), image::Rgba([255; 4]));
        assert_eq!(*img.get_pixel(12, 20), image::Rgba([100, 100, 100, 255]));
        let rim = img.get_pixel(10, 20);
        assert_eq!((rim[0], rim[3]), (100, 126));
    }
}
