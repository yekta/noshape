//! GPU time per frame of the NIST assembly, offscreen, while it turns: what a change of the 3D view's look costs
//! (docs/VIEW3D-LOOK.md). Its pass times come from Metal, so it runs on a Mac:
//! `NOSHAPE_PERF=1 NOSHAPE_PERF_PASSES=1 cargo test -p noshape-ops --test all frame_gpu_perf:: -- --ignored --nocapture`

use noshape_model::document::TabContent;
use noshape_ops::Ctx;
use noshape_render::renderer::{FrameRequest, Present};
use noshape_render::scene::state;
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
    // Every part hovered: the outline band's own work at its most.
    let hovered = Arc::new({
        let mut hovered = (*scene).clone();
        for id in 1..hovered.states.len() as u32 {
            hovered.set_state(id, state::HOVER | state::OUTLINE);
        }
        hovered.hover_outline = true;
        hovered
    });
    let (lo, hi) = scene.bounds().expect("something to draw");
    let triangles: usize = model.display.bodies.iter().map(|b| b.mesh.indices.len() / 3).sum();
    eprintln!("BENCH scene: {} bodies, {triangles} triangles, {} instances", model.display.bodies.len(), scene.instances.len());
    for round in 0..3 {
        for (width, height, dpr) in [(1600, 1000, 1.0), (3200, 2000, 2.0)] {
            let (classic, new) = (noshape_render::Look::default(), light_look());
            let hard = noshape_render::Look { solid_marks: false, ..new };
            let (still, drag, hover) = ([&scene, &scene], [&scene, &aside], [&hovered, &hovered]);
            for (name, look, occlusion, shown) in [
                ("classic", classic, 0.0, still),
                ("new", new, 0.0, still),
                ("classic, a part moving", classic, 0.0, drag),
                ("new, a part moving", new, 0.0, drag),
                ("classic, hovered", classic, 0.0, hover),
                ("new, hovered, hard outline", hard, 0.0, hover),
                ("new, hovered", new, 0.0, hover),
                ("classic", classic, 0.375, still),
                ("new", new, 0.375, still),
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
                        let request = FrameRequest { scene: shown[i as usize % 2].clone(), camera, width, height, device_pixel_ratio: dpr, style, invalidate_pick: false };
                        off.renderer.submit_frame(1, i, request).unwrap();
                        while off.renderer.has_pending() {
                            off.renderer.wait_oldest();
                            drop(off.renderer.collect());
                        }
                    }
                };
                turn(20);
                PASSES.iter().for_each(|s| perf::series_start(s));
                let start = std::time::Instant::now();
                turn(FRAMES);
                let wall = start.elapsed().as_secs_f32() * 1e3 / FRAMES as f32;
                let mut total = 0.0;
                let times = PASSES.map(|s| {
                    let mut v = perf::series_take(s);
                    v.sort_by(f32::total_cmp);
                    total += v.iter().sum::<f32>() / FRAMES as f32;
                    format!("{s} {:.2} / {:.2} ({}, {:.3} a frame)", percentile(&v, 0.5), percentile(&v, 0.95), v.len(), v.iter().sum::<f32>() / FRAMES as f32)
                });
                eprintln!("BENCH round {round} {width}x{height} {name} occlusion {occlusion}: {total:.2} ms a frame, {wall:.2} with the wait; median / p95 ms: {}", times.join(", "));
            }
        }
    }
    drop(std::fs::remove_file(&copy));
}

/// Every thread's processor time so far, ms: on a software renderer, what the frames drawn since cost, whatever else runs
/// on the machine.
fn processor_ms() -> f64 {
    let stat = std::fs::read_to_string("/proc/self/stat").unwrap_or_default();
    let fields: Vec<&str> = stat.rsplit(')').next().unwrap_or_default().split_whitespace().collect();
    let ticks = |i: usize| fields.get(i).and_then(|v| v.parse::<f64>().ok()).unwrap_or(f64::NAN);
    (ticks(11) + ticks(12)) * 10.0
}

/// What each part of the new look costs beside Classic, drawn in turns, on a renderer without a graphics card too:
/// `cargo test -p noshape-ops --test all frame_gpu_perf::each_part_of_the_look -- --ignored --nocapture`
/// (NOSHAPE_PARTS picks the cases whose name holds it, NOSHAPE_MSAA the samples, NOSHAPE_CLOSER brings the model nearer).
#[test]
#[ignore = "bench: prints the frame times, run by hand"]
fn each_part_of_the_look_small() {
    parts_of_the_look("live-30-features");
}

#[test]
#[ignore = "bench: prints the frame times, run by hand"]
fn each_part_of_the_look_large() {
    parts_of_the_look("nist-mtc-crada-assembly");
}

fn parts_of_the_look(file: &str) {
    use noshape_render::Margin;
    {
        let copy = std::env::temp_dir().join(format!("noshape-frame-parts-{}.noshape", std::process::id()));
        std::fs::copy(format!("{}/../../tests/perf/{file}.noshape", env!("CARGO_MANIFEST_DIR")), &copy).unwrap();
        let mut ctx = Ctx::new();
        let od = ctx.doc(copy.to_str()).unwrap();
        let studio = od.doc().tabs.iter().find(|t| matches!(t.content, TabContent::PartStudio(_))).expect("a Part Studio").id;
        let model = od.regenerate(studio, None).unwrap();
        let _gpu = noshape_ops::doc::gpu_lock();
        let Ok(off) = ctx.offscreen() else { return eprintln!("no GPU") };
        let up = off.renderer.uploader();
        let options = SceneOptions { display_mode: DisplayMode::ShadedWithEdges, ..Default::default() };
        let mut build = |theme: &str| {
            view_look::set_new_look(theme != "classic-light");
            palette::set_current(palette::shipped(theme).unwrap());
            let scene = builder::build(&model.display, &options, &mut off.cache, &up).scene;
            let look = view_look::look();
            (Arc::new(scene), look)
        };
        let (new_scene, new) = build("light");
        let (scene, classic) = build("classic-light");
        view_look::set_new_look(false);
        let only = |of: &Arc<Scene>, keep: fn(&Drawable) -> bool| {
            Arc::new({
                let mut s = (**of).clone();
                s.instances.retain(|i| keep(&i.drawable));
                s
            })
        };
        let empty = only(&scene, |_| false);
        let faces = only(&scene, |d| matches!(d, Drawable::Mesh(_)));
        let lines = only(&scene, |d| matches!(d, Drawable::Lines(_)));
        let new_lines = only(&new_scene, |d| matches!(d, Drawable::Lines(_)));
        let lit = noshape_render::Look { light: new.light, soft_light: new.soft_light, ..classic };
        let edged = noshape_render::Look { edge_width: new.edge_width, edge_ink: new.edge_ink, solid_marks: new.solid_marks, ..classic };
        let whole = Margin { left: 300, top: 54, right: 60, bottom: 12, foot: 0 };
        // The ground and the planes' fills under the strip of tabs too.
        let under = Margin { bottom: 60, foot: 48, ..whole };
        let hover = |of: &Arc<Scene>| {
            Arc::new({
                let mut s = (**of).clone();
                (1..s.states.len() as u32).for_each(|id| s.set_state(id, state::HOVER | state::OUTLINE));
                s.hover_outline = true;
                s
            })
        };
        let (hovered, new_hovered) = (hover(&scene), hover(&new_scene));
        let view = Margin::default();
        // The toolbar's and the list's cards, within their round corners.
        let cards = noshape_render::Hidden([[16, 4, 1584, 40], [16, 58, 284, 890], [0; 4], [0; 4], [0; 4], [0; 4]]);
        let cases = [
            ("nothing", &empty, classic, 0.0, view),
            ("nothing, larger picture", &empty, classic, 0.0, whole),
            ("faces", &faces, classic, 0.0, view),
            ("faces, larger picture", &faces, classic, 0.0, whole),
            ("faces, larger picture, cards hide", &faces, classic, 0.0, whole),
            ("faces, new light", &faces, lit, 0.0, view),
            ("faces, new light, larger picture", &faces, lit, 0.0, whole),
            ("lines", &lines, classic, 0.0, view),
            ("lines, larger picture", &lines, classic, 0.0, whole),
            ("lines, new", &new_lines, edged, 0.0, view),
            ("lines, new, larger picture", &new_lines, edged, 0.0, whole),
            ("lines, new, larger picture, cards hide", &new_lines, edged, 0.0, whole),
            ("all", &scene, classic, 0.0, view),
            ("all, larger picture", &scene, classic, 0.0, whole),
            ("all, new", &new_scene, new, 0.0, view),
            ("all, new, larger picture", &new_scene, new, 0.0, whole),
            ("all + occlusion", &scene, classic, 0.375, view),
            ("all + occlusion, larger picture", &scene, classic, 0.375, whole),
            ("all + occlusion, new", &new_scene, new, 0.375, view),
            ("all + occlusion, new, larger picture", &new_scene, new, 0.375, whole),
            ("all + occlusion, new, larger picture, cards hide", &new_scene, new, 0.375, whole),
            ("all + occlusion, new, under the tabs, cards hide", &new_scene, new, 0.375, under),
            ("hovered + occlusion", &hovered, classic, 0.375, view),
            ("hovered + occlusion, new", &new_hovered, new, 0.375, view),
            ("hovered + occlusion, new, larger picture", &new_hovered, new, 0.375, whole),
            ("hovered + occlusion, new, larger picture, cards hide", &new_hovered, new, 0.375, whole),
            ("hovered + occlusion, new, under the tabs, cards hide", &new_hovered, new, 0.375, under),
        ];
        let wanted = std::env::var("NOSHAPE_PARTS").unwrap_or_default();
        let cases: Vec<_> = cases.into_iter().filter(|(name, ..)| name.contains(&wanted)).collect();
        let samples = std::env::var("NOSHAPE_MSAA").ok().and_then(|v| v.parse::<u32>().ok());
        let (lo, hi) = scene.bounds().expect("something to draw");
        let software = off.renderer.is_software();
        let (width, height) = (1240, 840);
        let rounds = std::env::var("NOSHAPE_ROUNDS").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(4);
        let closer = std::env::var("NOSHAPE_CLOSER").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(1.0);
        for msaa in [1, 4].into_iter().filter(|m| samples.is_none_or(|s| s == *m)) {
            let mut spent = vec![(Vec::new(), Vec::new()); cases.len()];
            for round in 0..=rounds {
                for (i, (name, scene, look, occlusion, margin)) in cases.iter().enumerate() {
                    let mut style = viewport_style(&GraphicsPrefs { ambient_occlusion: *occlusion, ..Default::default() });
                    (style.look, style.margin, style.msaa, style.software) = (*look, *margin, msaa, software);
                    style.hidden = if name.ends_with("cards hide") { cards } else { Default::default() };
                    let mut camera = Camera::default();
                    camera.fit_box(lo.as_dvec3(), hi.as_dvec3(), f64::from(width) / f64::from(height));
                    camera.distance /= closer;
                    let target = 100 + i as u64;
                    off.renderer.set_present(target, Present::Texture);
                    let (cpu, wall) = (processor_ms(), std::time::Instant::now());
                    const TURNS: u64 = 3;
                    for turn in 0..TURNS {
                        camera.rotation = glam::DQuat::from_rotation_z((round * TURNS + turn) as f64 * 0.2) * camera.rotation;
                        let request = FrameRequest { scene: (*scene).clone(), camera, width, height, device_pixel_ratio: 1.0, style, invalidate_pick: false };
                        off.renderer.submit_frame(target, round * TURNS + turn, request).unwrap();
                        while off.renderer.has_pending() {
                            off.renderer.wait_oldest();
                            drop(off.renderer.collect());
                        }
                    }
                    // The first round makes textures and pipelines.
                    if round > 0 {
                        spent[i].0.push(((processor_ms() - cpu) / TURNS as f64) as f32);
                        spent[i].1.push(wall.elapsed().as_secs_f32() * 1e3 / TURNS as f32);
                    }
                }
            }
            for ((name, ..), (mut cpu, mut wall)) in cases.iter().zip(spent) {
                cpu.sort_by(f32::total_cmp);
                wall.sort_by(f32::total_cmp);
                eprintln!("PARTS {file} {msaa}x | {name} | {:.0} | {:.0}", percentile(&cpu, 0.5), percentile(&wall, 0.5));
            }
        }
        drop(std::fs::remove_file(&copy));
    }
}

/// The first pictures of a view in each look, every pair on a renderer of its own: what a software renderer compiles while
/// drawing them. Run with MESA_SHADER_CACHE_DISABLE=true.
#[test]
#[ignore = "bench: prints the frame times, run by hand"]
fn the_first_pictures_of_each_look() {
    let copy = std::env::temp_dir().join(format!("noshape-first-pictures-{}.noshape", std::process::id()));
    std::fs::copy(format!("{}/../../tests/perf/live-30-features.noshape", env!("CARGO_MANIFEST_DIR")), &copy).unwrap();
    for round in 0..3 {
        for theme in ["classic-light", "light"] {
            let mut ctx = Ctx::new();
            let od = ctx.doc(copy.to_str()).unwrap();
            let studio = od.doc().tabs.iter().find(|t| matches!(t.content, TabContent::PartStudio(_))).expect("a Part Studio").id;
            let model = od.regenerate(studio, None).unwrap();
            let _gpu = noshape_ops::doc::gpu_lock();
            let Ok(off) = ctx.offscreen() else { return eprintln!("no GPU") };
            view_look::set_new_look(theme != "classic-light");
            palette::set_current(palette::shipped(theme).unwrap());
            let up = off.renderer.uploader();
            let options = SceneOptions { display_mode: DisplayMode::ShadedWithEdges, ..Default::default() };
            let scene = Arc::new(builder::build(&model.display, &options, &mut off.cache, &up).scene);
            let look = view_look::look();
            view_look::set_new_look(false);
            let hovered = Arc::new({
                let mut s = (*scene).clone();
                (1..s.states.len() as u32).for_each(|id| s.set_state(id, state::HOVER | state::OUTLINE));
                s.hover_outline = true;
                s
            });
            let (lo, hi) = scene.bounds().expect("something to draw");
            let mut camera = Camera::default();
            camera.fit_box(lo.as_dvec3(), hi.as_dvec3(), 1240.0 / 840.0);
            off.renderer.set_present(1, Present::Texture);
            let mut times = Vec::new();
            for (seq, (scene, msaa)) in [(&scene, 1), (&scene, 1), (&hovered, 1), (&hovered, 1), (&scene, 4), (&scene, 4), (&hovered, 4), (&hovered, 4)].into_iter().enumerate() {
                let mut style = viewport_style(&GraphicsPrefs { ambient_occlusion: 0.375, ..Default::default() });
                (style.look, style.msaa, style.software) = (look, msaa, true);
                let start = std::time::Instant::now();
                let request = FrameRequest { scene: scene.clone(), camera, width: 1240, height: 840, device_pixel_ratio: 1.0, style, invalidate_pick: false };
                off.renderer.submit_frame(1, seq as u64, request).unwrap();
                while off.renderer.has_pending() {
                    off.renderer.wait_oldest();
                    drop(off.renderer.collect());
                }
                times.push(format!("{:.0}", start.elapsed().as_secs_f32() * 1e3));
            }
            eprintln!("PARTS first {round} {theme} | 1x, again, hovered, again, 4x, again, hovered, again | {}", times.join(" "));
        }
    }
    drop(std::fs::remove_file(&copy));
}
