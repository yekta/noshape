//! Pictures of the 3D view in Classic and in the new light and dark looks (docs/VIEW3D-LOOK.md), to judge them and to
//! prove Classic unchanged: `NOSHAPE_TEST_OUT=<folder> cargo test -p noshape-ops --test all view_look_pictures:: -- --ignored`

use glam::DVec3;
use noshape_model::display::StudioDisplay;
use noshape_model::document::TabContent;
use noshape_model::reference::Reference;
use noshape_ops::Ctx;
use noshape_render::{Camera, RenderParams};
use noshape_scene::builder::{self, DisplayMode, Highlighting, SceneOptions};
use noshape_scene::{GraphicsPrefs, palette, png, view_look};

const FILES: [&str; 3] = ["live-30-features", "big-plate", "nist-mtc-crada-assembly"];

#[test]
#[ignore = "review aid: writes pictures to NOSHAPE_TEST_OUT, run by hand"]
fn pictures() {
    let out = std::env::var("NOSHAPE_TEST_OUT").expect("NOSHAPE_TEST_OUT: the folder to write to");
    std::fs::create_dir_all(&out).unwrap();
    for file in FILES {
        let copy = std::env::temp_dir().join(format!("noshape-look-{}-{file}.noshape", std::process::id()));
        std::fs::copy(format!("{}/../../tests/perf/{file}.noshape", env!("CARGO_MANIFEST_DIR")), &copy).unwrap();
        let mut ctx = Ctx::new();
        let od = ctx.doc(copy.to_str()).unwrap();
        let studio = od.doc().tabs.iter().find(|t| matches!(t.content, TabContent::PartStudio(_))).expect("a Part Studio").id;
        let model = od.regenerate(studio, None).unwrap();
        let _gpu = noshape_ops::doc::gpu_lock();
        let Ok(off) = ctx.offscreen() else { return eprintln!("no GPU") };
        for look in ["classic", "light", "dark"] {
            palette::set_current(palette::shipped(if look == "classic" { "classic-light" } else { look }).unwrap());
            view_look::set_new_look(look != "classic");
            let up = off.renderer.uploader();
            let options = SceneOptions { display_mode: DisplayMode::ShadedWithEdges, show_planes: file == FILES[0], ..Default::default() };
            let built = builder::build(&model.display, &options, &mut off.cache, &up);
            let plane: Vec<_> = model.display.planes.iter().take(1).map(|p| p.reference.clone()).collect();
            let picked = builder::with_highlights(&built, &model.display, &plane, None, &[], Vec::new(), Highlighting::default(), &up);
            // Its sketches shown, to light what is in them.
            let mut shown = StudioDisplay::clone(&model.display);
            for sketch in &mut shown.sketches {
                sketch.hidden = false;
            }
            let with_sketches = builder::build(&shown, &options, &mut off.cache, &up);
            let lit = builder::with_highlights(&with_sketches, &shown, &one_of_each(&shown), None, &[], Vec::new(), Highlighting::default(), &up);
            let faces = model.display.bodies.iter().filter(|b| !b.hidden).max_by_key(|b| b.face_refs.len()).map(|b| b.face_refs.clone()).unwrap_or_default();
            let chosen: Vec<_> = faces.iter().step_by(7).take(3).cloned().collect();
            let chosen = builder::with_highlights(&built, &model.display, &chosen, faces.get(3), &[], Vec::new(), Highlighting::default(), &up);
            let mut scene = built.scene;
            let mut style = png::viewport_style(&GraphicsPrefs::default());
            style.background_top = match look {
                "classic" => palette::background(),
                "light" => palette::lin(0xf1f1f3),
                _ => palette::lin(0x161618),
            };
            style.background_bottom = style.background_top;
            let (w, h) = (1600, 1000);
            let (lo, hi) = scene.bounds().expect("something to draw");
            let cut = noshape_render::ClipPlane { normal: glam::Vec3::X, d: (lo.x + hi.x) * 0.5, center: (lo + hi) * 0.5, tangent: glam::Vec3::Y };
            for (view, down, clip) in [("", -0.8, None), ("-low", -0.12, None), ("-cut", -0.8, Some(cut)), ("-plane", -0.8, None), ("-lit", -0.8, None), ("-faces", -0.8, None)] {
                if matches!(view, "-plane" | "-lit" | "-faces") && file != FILES[0] {
                    continue;
                }
                scene.clip = clip;
                let scene = match view {
                    "-plane" => &picked,
                    "-lit" => &lit,
                    "-faces" => &chosen,
                    _ => &scene,
                };
                let mut camera = Camera { rotation: Camera::look_rotation(DVec3::new(-1.0, 1.0, down).normalize(), DVec3::Z), ..Default::default() };
                camera.fit_box(lo.as_dvec3(), hi.as_dvec3(), f64::from(w) / f64::from(h));
                for (scale, end) in [(1, ""), (2, "@2x")] {
                    let (w, h) = (w * scale, h * scale);
                    let frame = off.renderer.render(RenderParams { scene, camera: &camera, width: w, height: h, device_pixel_ratio: scale as f32, style: &style, pick: false }).unwrap();
                    std::fs::write(format!("{out}/{file}{view}-{look}{end}.png"), png::encode_png(frame.bgra, w, h, w, h).unwrap()).unwrap();
                }
            }
        }
        palette::set_current(palette::shipped("classic-light").unwrap());
        view_look::set_new_look(false);
        drop(std::fs::remove_file(&copy));
    }
}

/// Sketch curves, points and a region, and a part's edge and vertex.
fn one_of_each(display: &StudioDisplay) -> Vec<Reference> {
    let of_sketches = display.sketches.iter().flat_map(|s| {
        let (sketch, entity) = (s.feature, |entity| Reference::SketchEntity { sketch: s.feature, entity });
        let regions = s.regions.iter().take(1).map(move |r| Reference::SketchRegion { sketch, key: r.key.clone() });
        s.curves.iter().step_by(2).map(move |c| entity(c.entity)).chain(s.points.iter().step_by(3).map(move |p| entity(p.entity))).chain(regions)
    });
    let of_parts = display.bodies.iter().filter(|b| !b.hidden).flat_map(|b| b.edge_refs.iter().step_by(5).chain(b.vertex_refs.iter().step_by(4)).cloned());
    of_sketches.chain(of_parts).collect()
}
