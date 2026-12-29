//! What GPUI draws in a window (vendor/gpui-pre-wgpu's shaders, on Windows vendor/gpui-pre-windows'), without a screen.
#![cfg(any(target_os = "linux", target_os = "windows"))]

use gpui::{Bounds, ContentMask, Corners, DevicePixels, Edges, Hsla, PlatformHeadlessRenderer as _, Point, Quad, ScaledPixels, Scene, Shadow, Size};
#[cfg(target_os = "linux")]
use gpui_wgpu::WgpuHeadlessRenderer as HeadlessRenderer;
#[cfg(target_os = "windows")]
use gpui_windows::DirectXHeadlessRenderer as HeadlessRenderer;

type Rect = [f32; 4];

fn bounds([x, y, w, h]: Rect) -> Bounds<ScaledPixels> {
    Bounds { origin: Point { x: x.into(), y: y.into() }, size: Size { width: w.into(), height: h.into() } }
}

fn window(w: i32, h: i32) -> Size<DevicePixels> {
    Size { width: DevicePixels(w), height: DevicePixels(h) }
}

fn quad(rect: Rect, color: Hsla, radius: f32, border: f32) -> Quad {
    Quad {
        order: 0,
        border_style: gpui::BorderStyle::Solid,
        bounds: bounds(rect),
        content_mask: ContentMask { bounds: bounds(rect) },
        background: color.into(),
        border_color: gpui::hsla(0., 0., 0.8, 1.),
        corner_radii: Corners::all(radius.into()),
        border_widths: Edges::all(border.into()),
    }
}

fn sprite(rect: Rect, tile: gpui::AtlasTile) -> gpui::PolychromeSprite {
    let bounds = bounds(rect);
    gpui::PolychromeSprite { order: 0, pad: 0, grayscale: false.into(), opacity: 1., bounds, content_mask: ContentMask { bounds }, corner_radii: Default::default(), tile }
}

#[derive(Clone, Copy)]
struct Cast {
    under: Rect,
    radii: [f32; 4],
    down: f32,
    blur: f32,
    spread: f32,
    alpha: f32,
}

impl Cast {
    fn rect(&self) -> Rect {
        let ([x, y, w, h], s) = (self.under, self.spread);
        [x - s, y - s + self.down, w + 2. * s, h + 2. * s]
    }

    fn shadow(&self, all: Rect) -> Shadow {
        let [a, b, c, d] = self.radii.map(ScaledPixels::from);
        let radii = Corners { top_left: a, top_right: b, bottom_right: c, bottom_left: d };
        Shadow {
            order: 0,
            blur_radius: self.blur.into(),
            bounds: bounds(self.rect()),
            corner_radii: radii,
            content_mask: ContentMask { bounds: bounds(all) },
            color: gpui::hsla(0., 0., 0., self.alpha),
            element_bounds: bounds(self.under),
            element_corner_radii: radii,
            inset: 0,
            pad: 0,
        }
    }

    /// How much of the shadow's colour a pixel gets (fs_shadow's sum).
    fn cover(&self, px: f32, py: f32) -> f32 {
        let sdf = |[x, y, w, h]: Rect| {
            let r = self.radius([x, y, w, h], px, py);
            let (cx, cy) = ((px - x - w / 2.).abs() - w / 2. + r, (py - y - h / 2.).abs() - h / 2. + r);
            cx.max(0.).hypot(cy.max(0.)) + cx.max(cy).min(0.) - r
        };
        let rect = self.rect();
        let outside = (0.5 + sdf(self.under)).clamp(0., 1.);
        if self.blur == 0. {
            return (0.5 - sdf(rect)).clamp(0., 1.) * outside;
        }
        let ([x, y, w, h], blur) = (rect, self.blur);
        if px < x - 3. * blur || px > x + w + 3. * blur || py < y - 3. * blur || py > y + h + 3. * blur {
            return 0.;
        }
        let (dx, dy, hw, hh) = (px - x - w / 2., py - y - h / 2., w / 2., h / 2.);
        let (from, to) = ((-3. * blur).clamp(dy - hh, dy + hh), (3. * blur).clamp(dy - hh, dy + hh));
        let (step, r) = ((to - from) / 4., self.radius(rect, px, py));
        let erf = |v: f32| {
            let a = v.abs();
            let q = 1. + (0.278393 + (0.230389 + (0.000972 + 0.078108 * a) * a) * a) * a;
            v.signum() - v.signum() / q.powi(4)
        };
        let sum: f32 = (0..4).map(|i| {
            let at = from + step * (i as f32 + 0.5);
            let delta = (hh - r - (dy - at).abs()).min(0.);
            let curved = hw - r + (r * r - delta * delta).max(0.).sqrt();
            let along = 0.5 * (erf((dx + curved) * 0.5f32.sqrt() / blur) - erf((dx - curved) * 0.5f32.sqrt() / blur));
            along * (-at * at / (2. * blur * blur)).exp() / ((2. * std::f32::consts::PI).sqrt() * blur) * step
        }).sum();
        sum * outside
    }

    fn radius(&self, [x, y, w, h]: Rect, px: f32, py: f32) -> f32 {
        let [tl, tr, br, bl] = self.radii;
        match (px < x + w / 2., py < y + h / 2.) {
            (true, true) => tl,
            (true, false) => bl,
            (false, true) => tr,
            (false, false) => br,
        }
    }
}

const SOFT: Cast = Cast { under: [60.5, 50.25, 120., 90.], radii: [12.; 4], down: 8., blur: 12., spread: 0., alpha: 0.6 };

#[test]
fn a_shadow_is_the_same_all_round_what_casts_it() {
    let cases = [
        ("soft", SOFT),
        ("each corner of its own", Cast { radii: [0., 30., 45., 6.], ..SOFT }),
        ("a pill", Cast { under: [60., 60., 120., 30.], radii: [15.; 4], ..SOFT }),
        ("hard, below", Cast { under: [60., 50., 120., 90.], down: 10., blur: 0., ..SOFT }),
        ("far below", Cast { under: [60., 30., 120., 40.], down: 80., blur: 4., ..SOFT }),
        ("drawn in", Cast { spread: -14., down: 20., blur: 3., ..SOFT }),
        ("a speck", Cast { under: [100., 80., 3., 2.], radii: [1.; 4], down: 4., blur: 3., ..SOFT }),
    ];
    let Some(mut renderer) = noshape_render::gpu_or_skip(HeadlessRenderer::new()) else { return };
    let (w, h) = (240, 200);
    let all = [0., 0., w as f32, h as f32];
    for (name, cast) in cases {
        let mut scene = Scene::default();
        scene.insert_primitive(quad(all, gpui::white(), 0., 0.));
        scene.insert_primitive(cast.shadow(all));
        scene.finish();
        let image = renderer.render_scene_to_image(&scene, window(w, h)).expect("a picture");
        let mut drawn = 0;
        for (x, y, pixel) in image.enumerate_pixels() {
            let cover = cast.cover(x as f32 + 0.5, y as f32 + 0.5) * cast.alpha;
            let want = 255. * (1. - cover);
            assert!((f32::from(pixel.0[0]) - want).abs() <= 2., "{name}: ({x}, {y}) is {}, not {want:.1}", pixel.0[0]);
            drawn += usize::from(cover > 0.02);
        }
        assert!(drawn > 50, "{name}: a shadow shows");
    }
}

/// What each part of a window costs: the cards of the new look, their shadows, Classic's flat panels.
#[test]
#[ignore = "T2: a timing, printed"]
fn each_part_of_the_window() {
    let (w, h) = (1440, 900);
    let all = [0., 0., w as f32, h as f32];
    let Some(mut renderer) = noshape_render::gpu_or_skip(HeadlessRenderer::new()) else { return };
    let picture = |w: i32, h: i32| {
        let key = gpui::RenderImageParams { image_id: gpui::ImageId(w as usize), frame_index: 0 };
        let mut pixels = || Ok(Some((window(w, h), vec![200u8; (w * h * 4) as usize].into())));
        renderer.sprite_atlas().get_or_insert_with(key.into(), &mut pixels).expect("an atlas").expect("a tile")
    };
    let (behind, between) = (picture(1440, 900), picture(818, 794));
    let cards: [Rect; 4] = [[8., 8., 1424., 44.], [8., 60., 300., 790.], [1130., 60., 302., 500.], [8., 858., 1424., 34.]];
    let panel = |under: Rect| [(1., 2., 0.04), (4., 16., 0.05)].map(|(down, blur, alpha)| Cast { under, radii: [10.; 4], down, blur, spread: 0., alpha });
    let popup = |under: Rect| [(1., 3., 0.08), (8., 24., 0.12)].map(|(down, blur, alpha)| Cast { under, radii: [10.; 4], down, blur, spread: 0., alpha });
    type Fill = Box<dyn Fn(&mut Scene)>;
    let parts: Vec<(&str, Fill)> = vec![
        ("nothing", Box::new(|_| {})),
        ("the view's picture, behind the cards", Box::new(move |s| s.insert_primitive(sprite(all, behind)))),
        ("the view's picture, between Classic's panels", Box::new(move |s| s.insert_primitive(sprite([310., 58., 818., 794.], between)))),
        ("flat panels", Box::new(move |s| cards.iter().for_each(|c| s.insert_primitive(quad(*c, gpui::white(), 0., 0.))))),
        ("flat panels, a border", Box::new(move |s| cards.iter().for_each(|c| s.insert_primitive(quad(*c, gpui::white(), 0., 1.))))),
        ("cards", Box::new(move |s| cards.iter().for_each(|c| s.insert_primitive(quad(*c, gpui::white(), 10., 1.))))),
        ("shadows of the cards", Box::new(move |s| cards.iter().flat_map(|c| panel(*c)).for_each(|c| s.insert_primitive(c.shadow(all))))),
        ("shadow of a dialog", Box::new(move |s| popup([320., 60., 320., 560.]).iter().for_each(|c| s.insert_primitive(c.shadow(all))))),
    ];
    let mut times = vec![Vec::new(); parts.len()];
    for round in 0..24 {
        for (i, (_, fill)) in parts.iter().enumerate() {
            let mut scene = Scene::default();
            scene.insert_primitive(quad(all, gpui::hsla(0., 0., 0.95, 1.), 0., 0.));
            fill(&mut scene);
            scene.finish();
            let t = std::time::Instant::now();
            renderer.render_scene_to_image(&scene, window(w, h)).expect("a picture");
            if round >= 4 {
                times[i].push(t.elapsed().as_secs_f64() * 1e3);
            }
        }
    }
    let base = noshape_ui_test_support::bench::Times::from_ms(times[0].clone()).median();
    for ((name, _), t) in parts.iter().zip(times) {
        let median = noshape_ui_test_support::bench::Times::from_ms(t).median();
        println!("{name}: {median:.1} ms, {:.1} over an empty window", median - base);
    }
}
