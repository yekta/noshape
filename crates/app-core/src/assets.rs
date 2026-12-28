//! Embedded application assets (noshape's CAD icons) layered over GPUI Kit's
//! component icons.

use crate::icon_roles;
use gpui_kit::{AssetSource, Result, SharedString};
use std::borrow::Cow;

#[derive(rust_embed::RustEmbed)]
#[folder = "../app/assets"]
#[include = "icons/*.svg"]
struct AppIcons;

pub struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some(f) = AppIcons::get(path) {
            // Shown as a mask: only the strength of each shape counts.
            return Ok(Some(if path.starts_with("icons/flat/") { icon_roles::inked(&f.data, 0).into() } else { f.data }));
        }
        gpui_kit::assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut v: Vec<SharedString> = AppIcons::iter().filter(|p| p.starts_with(path) && !p.starts_with("icons/dark/") && !p.starts_with("icons/flat/")).map(|p| p.to_string().into()).collect();
        v.extend(gpui_kit::assets::Assets.list(path)?);
        Ok(v)
    }
}

/// Whether an app icon with this name exists.
pub fn has_icon(name: &str) -> bool {
    AppIcons::get(&format!("icons/{name}.svg")).is_some()
}

/// The new look's art for an icon, where it shows and is drawn.
fn flat_icon(name: &str) -> Option<Cow<'static, [u8]>> {
    icon_roles::new_look().then(|| AppIcons::get(&format!("icons/flat/{name}.svg")))?.map(|f| f.data)
}

/// Whether the new look shows and draws this icon.
pub fn has_flat_icon(name: &str) -> bool {
    flat_icon(name).is_some()
}

/// Asset path of an app icon, falling back to a generic icon.
pub fn icon_path(name: &str) -> SharedString {
    if flat_icon(name).is_some() {
        return format!("icons/flat/{name}.svg").into();
    }
    if has_icon(name) {
        format!("icons/{name}.svg").into()
    } else {
        "icons/part.svg".into()
    }
}

// ------------------------------------------------------------------ icons
//
// noshape's icons are multi-color (Onshape style: gray line art with blue,
// green, red and yellow accents). GPUI's `svg()` / `Icon` render an SVG as
// a single-color mask, so full-color icons go through `img()` instead. The
// SVG is rasterized once per (icon, device pixel size) at exactly the size
// it is shown at, so 20 px toolbar icons stay crisp, and cached for the
// lifetime of the process.

use gpui_kit::{App, ImageSource, IntoElement, RenderImage, Styled, SvgRenderer, img, px};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, LazyLock, Mutex};

/// Rasterized icons by (name, pixel size, theme: its address, as a theme once shown is kept; the [`Cut`]'s bits).
type IconCache = HashMap<(String, u32, usize, Option<[u32; 3]>), Arc<RenderImage>>;

static ICON_CACHE: LazyLock<Mutex<IconCache>> = LazyLock::new(|| Mutex::new(HashMap::new()));
/// Device scale factor of the most recently rendered window, x100.
static SCALE_X100: AtomicU32 = AtomicU32::new(100);

/// Record the window's scale factor (called by the document and start windows).
pub fn set_scale_factor(scale: f32) {
    SCALE_X100.store((scale * 100.0).round().max(100.0) as u32, Ordering::Relaxed);
}

/// Lets go of the pictures made for `theme`: one of the user's own whose file has changed since.
pub fn forget_icons(theme: &'static noshape_theme::Theme, cx: &mut App) {
    let theme = std::ptr::from_ref(theme).addr();
    let gone: Vec<_> = ICON_CACHE.lock().map(|mut cache| cache.extract_if(|key, _| key.2 == theme).map(|(_, image)| image).collect()).unwrap_or_default();
    for image in gone {
        cx.drop_image(image, None);
    }
}

fn icon_image(name: &str, size: f32, cx: &App) -> Option<Arc<RenderImage>> {
    icon_image_inked(name, size, None, None, cx)
}

/// A round piece left out of an icon for the mark at its lower right, so the mark stands clear of it on any fill: how
/// far in from the icon's right and bottom the mark's box ends, and the box's side.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cut {
    pub right: f32,
    pub bottom: f32,
    pub side: f32,
}

impl Cut {
    /// Clears the piece out of `pixels`, two to a device pixel; the mark's box stands on whole device pixels.
    fn clear(self, pixels: &mut [u8], width: usize, scale: f32) {
        let height = pixels.len() / 4 / width;
        let radius = (self.side * scale).round();
        let inner = |inset: f32| (inset * scale + 0.5).floor() * 2. + radius;
        let (x, y) = (width as f32 - inner(self.right), height as f32 - inner(self.bottom));
        for (at, pixel) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let (dx, dy) = ((at % width) as f32 + 0.5 - x, (at / width) as f32 + 0.5 - y);
            let kept = (dx.hypot(dy) - radius + 0.5).clamp(0., 1.);
            pixel[3] = (f32::from(pixel[3]) * kept).round() as u8;
        }
    }
}

fn icon_image_inked(name: &str, size: f32, ink: Option<u32>, cut: Option<Cut>, cx: &App) -> Option<Arc<RenderImage>> {
    // Accept both "extrude" and the asset path "icons/extrude.svg".
    let name = name.trim_start_matches("icons/").trim_start_matches("flat/").trim_end_matches(".svg");
    let scale = SCALE_X100.load(Ordering::Relaxed) as f32 / 100.0;
    let device_px = (size * scale).round().max(1.0) as u32;
    // Theming › Dark mode (not inside the drawing editor, which stays light).
    let dark = gpui_kit::hex_theme_active();
    let theme = if dark { noshape_theme::current() } else { noshape_theme::light_part() };
    let key = (ink.map_or_else(|| name.to_string(), |c| format!("{name}@{c:06x}")), device_px, std::ptr::from_ref(theme).addr(), cut.map(|c| [c.right, c.bottom, c.side].map(f32::to_bits)));
    if let Some(img) = ICON_CACHE.lock().ok()?.get(&key) {
        return Some(img.clone());
    }
    let data = match (flat_icon(name), ink) {
        (Some(flat), Some(c)) => icon_roles::inked(&flat, c).into(),
        (Some(flat), None) => icon_roles::themed(&flat, &theme.icon).into(),
        (None, _) => classic_icon(name, ink, dark)?,
    };
    // The icons are drawn on a 24-unit canvas; render it at the target size.
    let image = icon_picture(&cx.svg_renderer(), &data, device_px, cut.map(|cut| (cut, scale)))?;
    ICON_CACHE.lock().ok()?.insert(key, image.clone());
    Some(image)
}

/// `svg` at twice `device_px` (its pixels are averaged in fours when shown).
fn icon_picture(renderer: &SvgRenderer, svg: &[u8], device_px: u32, cut: Option<(Cut, f32)>) -> Option<Arc<RenderImage>> {
    let image = renderer.render_single_frame(svg, device_px as f32 / 24.0).ok()?;
    let size = image.size(0);
    let (width, height) = (size.width.0 as u32, size.height.0 as u32);
    let mut pixels = image.as_bytes(0)?.to_vec();
    if let Some((cut, scale)) = cut {
        cut.clear(&mut pixels, width as usize, scale);
    }
    share_colours(&mut pixels, width as usize);
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(image::RgbaImage::from_raw(width, height, pixels)?)])))
}

/// Gives the four pixels shown as one their common colour, weighted by alpha: colour and alpha are averaged apart, so an
/// empty pixel's black would darken a shape's edge.
fn share_colours(pixels: &mut [u8], width: usize) {
    for rows in pixels.chunks_exact_mut(width * 8) {
        for left in (0..width / 2).map(|x| x * 8) {
            let four = [left, left + 4, left + width * 4, left + width * 4 + 4];
            let alphas = four.map(|at| u32::from(rows[at + 3]));
            let all: u32 = alphas.iter().sum();
            if all == 0 || alphas.iter().all(|a| *a == alphas[0]) {
                continue;
            }
            for channel in 0..3 {
                let sum: u32 = four.iter().zip(alphas).map(|(at, a)| u32::from(rows[at + channel]) * a).sum();
                four.iter().for_each(|at| rows[at + channel] = ((sum + all / 2) / all) as u8);
            }
        }
    }
}

fn classic_icon(name: &str, ink: Option<u32>, dark: bool) -> Option<Cow<'static, [u8]>> {
    let (name, file) = match AppIcons::get(&format!("icons/{name}.svg")) {
        Some(f) => (name, f),
        None => ("part", AppIcons::get("icons/part.svg")?),
    };
    Some(match ink {
        // The light art's ink and accent in one colour (masks keep theirs).
        Some(c) => Cow::Owned(recolor(&file.data, |hex| matches!(hex, b"333" | b"333333" | b"000" | b"000000" | b"1651b0").then(|| format!("{c:06x}").into_bytes()))),
        None if dark => dark_icon(name, file.data),
        None => file.data,
    })
}

/// The dark theme's art for an icon: `icons/dark/<name>.svg` where one is
/// drawn, else the light art with Onshape's themed icon colours flipped
/// (`--os-icon-outline-primary` #333 → #fff, `--os-icon-accent-primary`
/// #1651b0 → #3e94ff; live dom/icons2-dark-icon-fills.json). Icons whose
/// Onshape symbol uses the `--static` colours keep light faces in dark,
/// which only drawn art gives.
fn dark_icon(name: &str, light: Cow<'static, [u8]>) -> Cow<'static, [u8]> {
    if let Some(f) = AppIcons::get(&format!("icons/dark/{name}.svg")) {
        return f.data;
    }
    // Opaque white faces (`data-face`): Onshape's `--os-icon-fill-primary--static` keeps the whole light art in dark;
    // the themed `--os-icon-fill-primary` (`data-face="themed"`) turns #333 with the outlines flipped.
    if contains(&light, br#"data-face="themed""#) {
        return Cow::Owned(themed_faces_dark(&flip_themed_colors(&light)));
    }
    if contains(&light, b"data-face") {
        return light;
    }
    Cow::Owned(flip_themed_colors(&light))
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

/// `svg`'s themed white faces (`fill="#fff" … data-face="themed"`) in the dark theme's #333.
fn themed_faces_dark(svg: &[u8]) -> Vec<u8> {
    String::from_utf8_lossy(svg).replace(r##"fill="#fff" stroke="none" data-face="themed""##, r##"fill="#333333" stroke="none" data-face="themed""##).into_bytes()
}

/// `svg` with the hex colours Onshape themes replaced by their dark values.
/// `<mask>` contents keep theirs: their black is "cut out", not ink.
fn flip_themed_colors(svg: &[u8]) -> Vec<u8> {
    recolor(svg, |hex| match hex {
        b"333" | b"333333" | b"000" | b"000000" => Some(b"ffffff".to_vec()),
        b"1651b0" => Some(b"3e94ff".to_vec()),
        _ => None,
    })
}

/// `svg` with each hex colour `to` maps (lower case, without `#`) replaced,
/// outside `<mask>` contents.
fn recolor(svg: &[u8], to: impl Fn(&[u8]) -> Option<Vec<u8>>) -> Vec<u8> {
    let mut out = Vec::with_capacity(svg.len());
    let mut i = 0;
    let mut in_mask = false;
    while i < svg.len() {
        if svg[i..].starts_with(b"<mask") {
            in_mask = true;
        } else if svg[i..].starts_with(b"</mask>") {
            in_mask = false;
        }
        if svg[i] == b'#' && !in_mask {
            let n = svg[i + 1..].iter().take_while(|c| c.is_ascii_hexdigit()).count();
            if let Some(to) = to(svg[i + 1..i + 1 + n].to_ascii_lowercase().as_slice()) {
                out.push(b'#');
                out.extend_from_slice(&to);
                i += 1 + n;
                continue;
            }
        }
        out.push(svg[i]);
        i += 1;
    }
    out
}

/// A full-color app icon at `size` logical pixels. `name` is an icon name
/// ("extrude") or an asset path from [`icon_path`].
pub fn icon(name: &str, size: f32, cx: &App) -> gpui_kit::AnyElement {
    if crate::ui::shared_help_icon(name) {
        return crate::ui::glyph("help-dot", size, noshape_ui::role::icon_help()).into_any_element();
    }
    let side = crate::ui::close_mark(name, size);
    match icon_image(name, side, cx) {
        Some(image) => img(ImageSource::Render(image)).size(px(side)).m(px((size - side).max(0.) / 2.)).flex_none().into_any_element(),
        None => gpui_kit::div().size(px(size)).flex_none().into_any_element(),
    }
}

/// [`icon`] with a piece left out for the mark that stands there; `ink` as in [`icon_inked`].
pub fn icon_cut(name: &str, size: f32, ink: Option<u32>, cut: Cut, cx: &App) -> gpui_kit::AnyElement {
    match icon_image_inked(name, size, ink, Some(cut), cx) {
        Some(image) => img(ImageSource::Render(image)).size(px(size)).flex_none().into_any_element(),
        None => gpui_kit::div().size(px(size)).flex_none().into_any_element(),
    }
}

/// [`icon`] with its ink (#333 / #000) and accent (#1651b0) drawn in `ink`
/// (`0xrrggbb`): an active rail button's icon (live: blue, #90cef1 in dark).
pub fn icon_inked(name: &str, size: f32, ink: u32, cx: &App) -> gpui_kit::AnyElement {
    match icon_image_inked(name, size, Some(ink), None, cx) {
        Some(image) => img(ImageSource::Render(image)).size(px(size)).flex_none().into_any_element(),
        None => gpui_kit::div().size(px(size)).flex_none().into_any_element(),
    }
}

#[cfg(test)]
mod tests {
    /// Every icon given Onshape's opaque white faces (`data-face`) shows nothing through inside its outline: drawn at
    /// 80 px, no see-through pixel is enclosed by the art (the user's 11-16 P1: a pressed or highlighted button's
    /// yellow showed through the Chamfer icon's faces). The faces are white in dark mode too unless themed.
    #[test]
    fn icons_with_faces_are_opaque_inside() {
        use gpui_kit::{DevicePixels, SvgRenderer, SvgSize, size};
        // Live leaves these insides see-through too (a sketch shape's inside, a table's cells, a mate's gaps, a hole
        // through a part), or their art isn't closed there.
        const SEE_THROUGH: [&str; 19] = [
            "aligned-rectangle", "bezier", "center-rectangle", "circle", "configuration-visibiliity", "cylindrical",
            "drawing-cutlist-table", "drawing-hole-table", "drawing-polygon", "ellipse", "featurescript-table", "frame-trim",
            "hole-diameter", "hole-table", "hole-tap-clearance", "hole-tapped-depth", "realign-mate-dialog", "revolute",
            "sheet-metal-make-joint",
        ];
        let r = SvgRenderer::new(std::sync::Arc::new(super::AppAssets));
        let mut checked = 0;
        let mut leaks = Vec::new();
        for file in super::AppIcons::iter() {
            let svg = super::AppIcons::get(&file).unwrap().data;
            if !super::contains(&svg, b"data-face") || SEE_THROUGH.iter().any(|n| file == format!("icons/{n}.svg")) {
                continue;
            }
            let tree = r.parse_svg(&svg).unwrap();
            let image = r.render_parsed(&tree, SvgSize::ExactSize(size(DevicePixels(80), DevicePixels(80)))).unwrap();
            let px = image.as_bytes(0).unwrap();
            let clear = |x: usize, y: usize| px[(y * 80 + x) * 4 + 3] < 40;
            // The see-through pixels reached from the border are outside; any other is a hole in a face.
            let mut out = vec![false; 80 * 80];
            let mut todo: Vec<(usize, usize)> = (0..80).flat_map(|i| [(i, 0), (i, 79), (0, i), (79, i)]).filter(|&(x, y)| clear(x, y)).collect();
            while let Some((x, y)) = todo.pop() {
                if std::mem::replace(&mut out[y * 80 + x], true) {
                    continue;
                }
                for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                    let (a, b) = (x as i32 + dx, y as i32 + dy);
                    if (0..80).contains(&a) && (0..80).contains(&b) && clear(a as usize, b as usize) && !out[b as usize * 80 + a as usize] {
                        todo.push((a as usize, b as usize));
                    }
                }
            }
            let holes = (0..80 * 80).filter(|&i| clear(i % 80, i / 80) && !out[i]).count();
            if holes > 24 {
                leaks.push(format!("{file}: {holes} px"));
            }
            checked += 1;
        }
        assert!(checked >= 75, "only {checked} icons carry faces");
        assert!(leaks.is_empty(), "see-through inside: {leaks:?}");
    }

    /// A pale disc on white shows no pixel darker than itself, and a white one on black none that isn't grey, at the sizes
    /// icons have on normal and dense displays: the four pixels averaged to one bring no black in from outside the shape.
    #[test]
    fn a_shapes_edge_is_never_darker_than_the_shape() {
        let renderer = gpui_kit::SvgRenderer::new(std::sync::Arc::new(super::AppAssets));
        for (side, shape, ground) in [16, 20, 25, 40].into_iter().flat_map(|side| [(side, 209u8, 255u8), (side, 255, 0)]) {
            let svg = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"><circle cx="12" cy="12" r="9.3" fill="#{shape:02x}{shape:02x}{shape:02x}"/></svg>"##);
            let image = super::icon_picture(&renderer, svg.as_bytes(), side, None).unwrap();
            assert_eq!(image.size(0).width.0 as u32, side * 2);
            let pixel = |x: usize, y: usize| &image.as_bytes(0).unwrap()[(y * side as usize * 2 + x) * 4..][..4];
            let mut edges = 0;
            for (x, y) in (0..side as usize).flat_map(|y| (0..side as usize).map(move |x| (x * 2, y * 2))) {
                let four = [pixel(x, y), pixel(x + 1, y), pixel(x, y + 1), pixel(x + 1, y + 1)];
                let mean = |channel: usize| four.iter().map(|p| f32::from(p[channel])).sum::<f32>() / 4.0;
                let cover = mean(3) / 255.0;
                let shown = mean(0) * cover + f32::from(ground) * (1.0 - cover);
                let right = f32::from(shape) * cover + f32::from(ground) * (1.0 - cover);
                assert!((shown - right).abs() <= 1.5, "{shape} on {ground}, {side} px, ({x}, {y}): {shown}, not {right}");
                edges += usize::from((0.05..0.95).contains(&cover));
            }
            assert!(edges >= side as usize, "{edges} edge pixels");
        }
    }

    /// The dots of the sketch icons are discs on dark too: white on black, every pixel of a dot, on the side its line leaves
    /// free, is as bright as the share of it the disc covers.
    #[test]
    fn the_dots_of_an_icon_are_round_in_dark() {
        let renderer = gpui_kit::SvgRenderer::new(std::sync::Arc::new(super::AppAssets));
        // Icon, the dot's middle in the icon's 24 units, the way out from its line (none: free all round).
        let dots = [
            ("line", 5.0f32, 19.0f32, -1.0f32, 1.0f32),
            ("line", 19.0, 5.0, 1.0, -1.0),
            ("circle", 12.0, 12.0, 0.0, 0.0),
            ("spline", 5.0, 17.0, 0.0, 1.0),
            ("spline", 19.0, 7.0, 0.0, -1.0),
            ("sketch-linear-pattern", 12.0, 7.0, 0.0, 0.0),
        ];
        let mut edges = 0;
        for (side, (name, cx, cy, ox, oy)) in [20usize, 25, 40].into_iter().flat_map(|side| dots.map(|dot| (side, dot))) {
            let flat = super::AppIcons::get(&format!("icons/flat/{name}.svg")).unwrap();
            let svg = super::icon_roles::inked(&flat.data, 0xffffff);
            let image = super::icon_picture(&renderer, svg.as_ref(), side as u32, None).unwrap();
            let bytes = image.as_bytes(0).unwrap();
            let unit = side as f32 / 24.0;
            let (cx, cy, r) = (cx * unit, cy * unit, 2.25 * unit);
            for (x, y) in (0..side).flat_map(|y| (0..side).map(move |x| (x, y))) {
                let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                if dx.hypot(dy) > r + 1.0 || (ox, oy) != (0.0, 0.0) && dx * ox + dy * oy < 0.6 * r {
                    continue;
                }
                let mean = |channel: usize| {
                    let at = |i: usize| f32::from(bytes[((y * 2 + i / 2) * side * 2 + x * 2 + i % 2) * 4 + channel]);
                    (0..4).map(at).sum::<f32>() / 4.0 / 255.0
                };
                let inside = |i: usize| (dx + (i % 16) as f32 / 16.0 - 15.0 / 32.0).hypot(dy + (i / 16) as f32 / 16.0 - 15.0 / 32.0) <= r;
                let cover = (0..256).filter(|&i| inside(i)).count() as f32 / 256.0;
                let shown = mean(0) * mean(3);
                assert!((shown - cover).abs() <= 0.08, "{name}, {side} px, ({x}, {y}): {shown:.2} of white, the disc covers {cover:.2}");
                edges += usize::from((0.1..0.9).contains(&cover));
            }
        }
        assert!(edges > 100, "{edges} edge pixels");
    }

    /// An icon under a mark ends an even gap before the mark's disc and is whole beside it, on every display's density.
    #[test]
    fn an_icon_leaves_an_even_gap_around_its_mark() {
        let renderer = gpui_kit::SvgRenderer::new(std::sync::Arc::new(super::AppAssets));
        let full = r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"><path d="M0 0H24V24H0Z" fill="#333"/></svg>"##;
        for scale in [1.0f32, 1.25, 1.5, 2.0] {
            let (side, cut) = ((17.0 * scale).round(), super::Cut { right: -1.5, bottom: 0.0, side: 10.0 });
            let image = super::icon_picture(&renderer, full.as_bytes(), side as u32, Some((cut, scale))).unwrap();
            let across = (cut.side * scale).round();
            // The mark's middle, from whole device pixels: a mark at 1.5 px out stands 1 or 2 out on a plain display.
            let (x, y) = (side + (1.5 * scale - 0.5).ceil() - across / 2.0, side - across / 2.0);
            let (mut gone, mut kept) = (0, 0);
            for (at, pixel) in image.as_bytes(0).unwrap().as_chunks::<4>().0.iter().enumerate() {
                let wide = side as usize * 2;
                let (px, py) = (((at % wide) as f32 + 0.5) / 2.0, ((at / wide) as f32 + 0.5) / 2.0);
                let far = (px - x).hypot(py - y) - across / 2.0;
                if far < -0.3 {
                    assert_eq!(pixel[3], 0, "at {scale}: ({px}, {py}) is under the mark");
                    gone += 1;
                } else if far > 0.3 {
                    assert_eq!(pixel[3], 255, "at {scale}: ({px}, {py}) is beside the mark");
                    kept += 1;
                }
            }
            assert!(gone > 0 && kept > gone, "at {scale}: {gone} gone, {kept} kept");
        }
    }

    /// The new look's icons name roles, never colours, replace an icon of the same name (`page-*` replace glyphs of the Documents page), and draw something. Only those that show a solid (`solid.txt`) have a pale tone.
    #[test]
    fn flat_icons_hold_roles_only() {
        use gpui_kit::{DevicePixels, SvgRenderer, SvgSize, size};
        let renderer = SvgRenderer::new(std::sync::Arc::new(super::AppAssets));
        let solid: std::collections::HashSet<&str> = include_str!("../../../tools/icongen/solid.txt").split_whitespace().collect();
        let mut wrong = Vec::new();
        let mut checked = 0;
        for file in super::AppIcons::iter().filter(|f| f.starts_with("icons/flat/")) {
            let svg = String::from_utf8(super::AppIcons::get(&file).unwrap().data.into_owned()).unwrap();
            if !file.starts_with("icons/flat/page-") && super::AppIcons::get(&file.replace("flat/", "")).is_none() {
                wrong.push(format!("{file}: no icon has this name"));
            }
            let name = file.trim_start_matches("icons/flat/").trim_end_matches(".svg");
            if svg.contains("var(--secondary") != solid.contains(name) {
                wrong.push(format!("{file}: a solid has two tones and is in tools/icongen/solid.txt, anything flat has one"));
            }
            for paint in ["fill=\"", "stroke=\""] {
                wrong.extend(svg.split(paint).skip(1).map(|v| v.split('"').next().unwrap()).filter(|v| *v != "none" && !v.starts_with("var(--")).map(|v| format!("{file}: {paint}{v}\" is not a role")));
            }
            let themed = super::icon_roles::themed(svg.as_bytes(), &noshape_theme::shipped("light").unwrap().icon);
            if super::contains(&themed, b"var(") {
                wrong.push(format!("{file}: a role without a colour"));
                continue;
            }
            let alpha = |svg: &[u8]| {
                let tree = renderer.parse_svg(svg).unwrap();
                let image = renderer.render_parsed(&tree, SvgSize::ExactSize(size(DevicePixels(48), DevicePixels(48)))).unwrap();
                image.as_bytes(0).unwrap().as_chunks::<4>().0.iter().map(|p| p[3]).collect::<Vec<u8>>()
            };
            if alpha(&themed).iter().map(|a| u32::from(*a)).sum::<u32>() < 255 * 48 * 48 / 64 {
                wrong.push(format!("{file}: nearly empty"));
            }
            let mask = alpha(&super::icon_roles::inked(svg.as_bytes(), 0));
            for (role, pale) in super::icon_roles::PALE_ALPHAS {
                if svg.contains(&format!("--{role})")) && !mask.iter().any(|a| a.abs_diff(pale) <= 2) {
                    wrong.push(format!("{file}: its {role} shapes aren't fainter in a mask"));
                }
            }
            checked += 1;
        }
        assert!(checked >= 782, "only {checked} icons");
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn flip_themed_colors_maps_only_whole_themed_hex() {
        let svg = br##"<path fill="#333" stroke="#333333"/><path fill="#1651B0" stroke="#3333aa"/><g fill="#999"/>"##;
        let out = String::from_utf8(super::flip_themed_colors(svg)).unwrap();
        assert_eq!(out, r##"<path fill="#ffffff" stroke="#ffffff"/><path fill="#3e94ff" stroke="#3333aa"/><g fill="#999"/>"##);
    }

    #[test]
    fn flip_themed_colors_keeps_mask_cutouts() {
        let svg = br##"<mask id="m"><rect fill="#fff"/><path fill="#000"/></mask><circle fill="#333" mask="url(#m)"/>"##;
        let out = String::from_utf8(super::flip_themed_colors(svg)).unwrap();
        assert_eq!(out, r##"<mask id="m"><rect fill="#fff"/><path fill="#000"/></mask><circle fill="#ffffff" mask="url(#m)"/>"##);
    }
}
