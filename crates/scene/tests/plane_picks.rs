//! What the pointer takes through a datum plane and beside its corners, in Classic and in the new themes: the look is
//! the process's (`NOSHAPE_THEME`), so each of the new ones has a run of its own.

use glam::{DVec2, DVec3};
use noshape_model::display::{PlaneDisplay, PlaneFrame, StudioDisplay};
use noshape_model::reference::{DatumPlane, Reference};
use noshape_render::renderer::{RenderParams, Renderer};
use noshape_scene::builder::{self, DisplayMode, GpuCache, PickKind, SceneOptions};
use noshape_scene::palette;

/// A 0.4 × 0.3 plane over the plate's (0.3 × 0.2) at a height, `east` of its middle.
fn plane(name: DatumPlane, z: f64, east: f64) -> PlaneDisplay {
    let frame = PlaneFrame { origin: DVec3::new(0.15 + east, 0.1, z), x: DVec3::X, y: DVec3::Y, normal: DVec3::Z };
    PlaneDisplay { reference: Reference::Plane(name), name: "Plane".into(), frame, half_width: 0.2, half_height: 0.15, center: DVec2::ZERO, hidden: false }
}

fn studio() -> StudioDisplay {
    let mut display = super::edge_looks::block();
    // The near one's corner (0.1, 0.25) is over the far one, clear of the plate.
    display.planes = vec![plane(DatumPlane::Top, 0.02, 0.15), plane(DatumPlane::Front, -0.02, 0.0)];
    display
}

#[test]
fn a_plane_leaves_the_part_behind_it_to_the_pointer() {
    const THEME: &str = "NOSHAPE_THEME";
    let look = std::env::var(THEME).ok();
    if look.is_none() {
        for theme in ["light", "dark"] {
            let run = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["plane_picks::a_plane_leaves_the_part_behind_it_to_the_pointer", "--exact", "--nocapture"])
                .env(THEME, theme)
                .output()
                .unwrap();
            assert!(run.status.success(), "{theme}: {}", String::from_utf8_lossy(&run.stderr));
        }
    }
    let rounded = look.is_some();
    if let Some(theme) = &look {
        palette::set_current(palette::shipped(theme).unwrap());
    }
    assert_eq!(noshape_scene::view_look::new_look(), rounded);
    let Some(mut r) = noshape_render::gpu_or_skip(Renderer::new()) else { return };
    let display = studio();
    let up = r.uploader();
    let options = SceneOptions { display_mode: DisplayMode::ShadedWithEdges, show_planes: true, show_origin: false, show_sketches: false, ..Default::default() };
    let built = builder::build(&display, &options, &mut GpuCache::default(), &up);
    let (w, h) = (1200u32, 900u32);
    let mut cam = noshape_render::Camera { rotation: noshape_render::Camera::look_rotation(-DVec3::Z, DVec3::Y), ..Default::default() };
    cam.fit_box(DVec3::new(-0.1, -0.1, -0.02), DVec3::new(0.5, 0.3, 0.02), w as f64 / h as f64);
    let style = noshape_scene::png::viewport_style(&noshape_scene::GraphicsPrefs::default());
    let priority = built.picks.priority_fn();
    let mut pick = |cam: &noshape_render::Camera, p: DVec3| {
        let frame = r.render(RenderParams { scene: &built.scene, camera: cam, width: w, height: h, device_pixel_ratio: 1.0, style: &style, pick: true }).unwrap();
        let s = cam.project(p, DVec2::new(w as f64, h as f64), 1.0).unwrap();
        let id = frame.pick.unwrap().pick(s.x as i32, s.y as i32, 5, |id| priority(id)).filter(|&id| id != 0)?;
        built.picks.get(id).map(|t| (t.kind, t.reference.clone()))
    };
    let mut at = |p: DVec3| pick(&cam, p);
    let kind = |hit: Option<(PickKind, Reference)>| hit.map(|(k, _)| k);
    let (near, far) = (Some((PickKind::Plane, Reference::Plane(DatumPlane::Top))), Some((PickKind::Plane, Reference::Plane(DatumPlane::Front))));
    let top = super::edge_looks::THICK as f64;

    assert_eq!(kind(at(DVec3::new(0.2, 0.1, top))), Some(PickKind::Face), "the part's face through the near plane");
    assert_eq!(kind(at(DVec3::new(0.1, 0.1, top))), Some(PickKind::Face), "the face under the near plane's border");
    assert_eq!(kind(at(DVec3::new(0.2, 0.0, top))), Some(PickKind::Edge), "the part's edge through the plane");
    assert_eq!(kind(at(DVec3::new(0.3, 0.0, top))), Some(PickKind::Vertex), "the part's corner through the plane");
    assert_eq!(at(DVec3::new(0.4, 0.1, 0.02)), near, "the near plane beside the part");
    assert_eq!(at(DVec3::new(0.2, 0.225, 0.02)), near, "the near plane over the far one");
    assert_eq!(at(DVec3::new(0.0, 0.225, -0.02)), far, "the far plane beside the near one");

    // From close by: 0.1 mm inside a corner whose round border (radius 4.5 mm) passes 1.9 mm from it, past the pick square.
    let mut corner = |x: f64| {
        let p = DVec3::new(x, 0.2499, 0.02);
        let mut close = cam;
        close.fit_box(p - DVec3::splat(0.01), p + DVec3::splat(0.01), w as f64 / h as f64);
        pick(&close, p)
    };
    let (over_far, over_nothing) = (corner(0.1001), corner(0.4999));
    match rounded {
        true => assert_eq!((over_far, over_nothing), (far, None), "a cut-off corner takes nothing"),
        false => assert_eq!((over_far, over_nothing), (near.clone(), near), "Classic's corners are the plane's"),
    }
}
