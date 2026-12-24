//! GPU time per frame of the NIST assembly, offscreen, while it turns: what a change of the 3D view's look costs
//! (docs/VIEW3D-LOOK.md). Its pass times come from Metal, so it runs on a Mac:
//! `NOSHAPE_PERF=1 NOSHAPE_PERF_PASSES=1 cargo test -p noshape-ops --test all frame_gpu_perf:: -- --ignored --nocapture`

use noshape_model::document::TabContent;
use noshape_ops::Ctx;
use noshape_render::renderer::{FrameRequest, Present};
use noshape_render::{Camera, Drawable, Scene, perf};
use noshape_scene::GraphicsPrefs;
use noshape_scene::builder::{self, DisplayMode, SceneOptions};
use noshape_scene::palette;
use noshape_scene::png::viewport_style;
use noshape_scene::view_look;
use std::sync::Arc;

fn light_look() -> noshape_render::Look {
    palette::set_current(palette::shipped("light").unwrap());
    let look = view_look::look();
    palette::set_current(palette::shipped("classic-light").unwrap());
    look
}

const PASSES: [&str; 4] = ["r.pass.ground-shadow", "r.pass.sil-cull", "r.pass.color", "r.pass.ao"];
const FRAMES: u64 = 150;

fn percentile(sorted: &[f32], p: f64) -> f32 {
    sorted.get(((sorted.len().saturating_sub(1)) as f64 * p) as usize).copied().unwrap_or(f32::NAN)
}

#[test]
#[ignore = "bench: prints the frame times, run by hand with NOSHAPE_PERF=1 on a machine with a GPU"]
fn nist_assembly_turning() {
    assert!(perf::enabled(), "run with NOSHAPE_PERF=1");
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/perf/nist-mtc-crada-assembly.noshape");
    let copy = std::env::temp_dir().join(format!("noshape-frame-gpu-{}.noshape", std::process::id()));
    std::fs::copy(file, &copy).unwrap();
    let mut ctx = Ctx::new();
    let od = ctx.doc(copy.to_str()).unwrap();
    // One Part Studio of about 400 imported parts.
    let studio = od.doc().tabs.iter().find(|t| matches!(t.content, TabContent::PartStudio(_))).expect("a Part Studio").id;
    let model = od.regenerate(studio, None).unwrap();
    let _gpu = noshape_ops::doc::gpu_lock();
    let Ok(off) = ctx.offscreen() else { return eprintln!("no GPU") };
    let up = off.renderer.uploader();
    let options = SceneOptions { display_mode: DisplayMode::ShadedWithEdges, ..Default::default() };
    let built = builder::build(&model.display, &options, &mut off.cache, &up);
    let scene: Arc<Scene> = Arc::new(built.scene);
    // One part a little aside: shown in turn with `scene`, the ground shadow is made again every frame, as in a drag.
    let aside = Arc::new({
        let mut moved = (*scene).clone();
        let part = moved.instances.iter_mut().find(|i| matches!(i.drawable, Drawable::Mesh(_))).expect("a part");
        part.transform = glam::Mat4::from_translation(glam::Vec3::X * 1e-3) * part.transform;
        moved
    });
    let (lo, hi) = scene.bounds().expect("something to draw");
    let triangles: usize = model.display.bodies.iter().map(|b| b.mesh.indices.len() / 3).sum();
    eprintln!("BENCH scene: {} bodies, {triangles} triangles, {} instances", model.display.bodies.len(), scene.instances.len());
    for round in 0..3 {
        for (width, height, dpr) in [(1600, 1000, 1.0), (3200, 2000, 2.0)] {
            let (classic, new) = (Default::default(), light_look());
            for (name, look, occlusion, moving) in [
                ("classic", classic, 0.0, false),
                ("new", new, 0.0, false),
                ("classic, a part moving", classic, 0.0, true),
                ("new, a part moving", new, 0.0, true),
                ("classic", classic, 0.375, false),
                ("new", new, 0.375, false),
            ] {
                let mut style = viewport_style(&GraphicsPrefs { ambient_occlusion: occlusion, ..Default::default() });
                style.look = look;
                let mut camera = Camera::default();
                camera.fit_box(lo.as_dvec3(), hi.as_dvec3(), f64::from(width) / f64::from(height));
                off.renderer.set_present(1, Present::Texture);
                let mut turn = |frames: u64| {
                    for i in 0..frames {
                        let mut camera = camera;
                        camera.rotation = glam::DQuat::from_rotation_z(i as f64 * 0.02) * camera.rotation;
                        let request = FrameRequest { scene: if moving && i % 2 == 1 { aside.clone() } else { scene.clone() }, camera, width, height, device_pixel_ratio: dpr, style, invalidate_pick: false };
                        off.renderer.submit_frame(1, i, request).unwrap();
                        while off.renderer.has_pending() {
                            off.renderer.wait_oldest();
                            drop(off.renderer.collect());
                        }
                    }
                };
                turn(20);
                PASSES.iter().for_each(|s| perf::series_start(s));
                turn(FRAMES);
                let mut total = 0.0;
                let times = PASSES.map(|s| {
                    let mut v = perf::series_take(s);
                    v.sort_by(f32::total_cmp);
                    total += v.iter().sum::<f32>() / FRAMES as f32;
                    format!("{s} {:.2} / {:.2} ({})", percentile(&v, 0.5), percentile(&v, 0.95), v.len())
                });
                eprintln!("BENCH round {round} {width}x{height} {name} occlusion {occlusion}: {total:.2} ms a frame; median / p95 ms: {}", times.join(", "));
            }
        }
    }
    drop(std::fs::remove_file(&copy));
}
