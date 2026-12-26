//! The feature list at scale (docs/TESTS.md "UI benches"): the pointer swept over the rows of 200 features, their
//! tooltips warm: the hover and the frame after it, which redraw the row left, the row entered and the tooltip.

use super::*;
use noshape_ui_test_support::bench;

#[test]
#[ignore = "T2: bench, the feature list of 200 features under the pointer"]
fn a_sweep_over_200_features_fits_a_frame() {
    bench::run(|cx| {
        let plane = |n: u32| serde_json::json!({ "type": "cPlane", "name": format!("Plane {n}"), "params": { "entities": ["plane:top"], "cplaneType": "OFFSET", "offset": format!("{n} mm") } });
        let doc = serde_json::json!({ "units": "mm", "features": (1..=200).map(plane).collect::<Vec<_>>() });
        let (window, view) = part_studio_from(cx, "list-bench", Some(doc));
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        draw(cx, window);
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        // (By their pitch: a release build records no element's place.)
        let rows: Vec<_> = (0..14).map(|n| gpui_kit::point(px(100.), px(200. + 26. * n as f32))).collect();
        vcx.simulate_mouse_move(rows[0], None, Modifiers::default());
        cx.executor().advance_clock(std::time::Duration::from_millis(500));
        draw(cx, window);
        let mut next = rows.iter().chain(rows.iter().rev()).cycle().skip(1);
        let t = bench::time(60, || {
            let p = *next.next().unwrap();
            cx.update_window(window, |_, w, cx| {
                w.dispatch_event(gpui_kit::PlatformInput::MouseMove(gpui_kit::MouseMoveEvent { position: p, pressed_button: None, modifiers: Modifiers::default() }), cx);
                w.draw(cx).clear(cx);
            })
            .unwrap();
        });
        let tip = cx.update_window(window, |_, w, _| w.tooltip_shown()).unwrap();
        assert!(tip, "the tooltip follows");
        assert!(bench::report("feature list, 200 features", "a hover in a sweep, its tooltip and the frame", &t), "a hover takes longer than a frame");
    });
}

/// The pointer across a plate with 900 holes while Shell's field for faces is active: near each edge the face at the
/// pointer's exact point is found among the part's triangles.
#[test]
#[ignore = "T2: bench, the pointer over a heavy part in a field for faces"]
fn a_sweep_over_a_heavy_part_in_a_face_field_fits_a_frame() {
    bench::run(|cx| {
        let Some(_gpu) = super::feel::gpu_pointer() else { return };
        RENDERING.set(true);
        let holes: Vec<_> = (0..900).map(|n| {
            let (x, y) = (2. + 4. * f64::from(n % 30), 2. + 4. * f64::from(n / 30));
            serde_json::json!({ "circle": [[x, y], [x + 1.2, y]] })
        }).collect();
        let regions: Vec<_> = (0..900).map(|n| format!("Sketch 2 region {n}")).collect();
        let doc = serde_json::json!({ "units": "mm", "features": [
            { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [120, 120]] }] },
            { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } },
            { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": holes },
            { "type": "extrude", "name": "Extrude 2", "params": { "entities": regions, "endBound": "BLIND", "depth": "10 mm", "operationType": "REMOVE", "oppositeDirection": false, "defaultScope": true } },
        ] });
        let (window, view) = part_studio_from(cx, "face-field-bench", Some(doc));
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 1);
        let (faces, triangles) = cx.update(|cx| {
            let b = &view.read(cx).display.bodies[0];
            (b.face_refs.len(), b.mesh.indices.len() / 3)
        });
        assert!(faces > 900, "the holes: {faces} faces");
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("shell", w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).ui.preview_before.is_some());
        cx.update(|cx| view.update(cx, |v, cx| v.viewport.update(cx, |vp, cx| {
            vp.camera.set_view(noshape_render::StandardView::Isometric);
            let size = vp.size();
            vp.camera.zoom_at(0.4, size / 2., size);
            vp.request_frame(cx);
        })));
        draw(cx, window);
        let pointer = super::feel::Pointer::new(cx, window, &view);
        let ends = [glam::DVec3::new(0.045, 0.05, 0.01), glam::DVec3::new(0.075, 0.068, 0.01)].map(|p| cx.update(|cx| view.read(cx).viewport.read(cx).project(p).expect("on screen")));
        println!("the sweep's length: {:.0} px over 35 mm", ends[0].distance(ends[1]));
        let (mut moves, mut hovers, mut lit) = (Vec::new(), Vec::new(), std::collections::HashSet::new());
        for k in 0..150 {
            let at = ends[0].lerp(ends[1], f64::from(k) / 150.);
            let position = pointer.window_point(cx, at);
            let t = std::time::Instant::now();
            cx.update_window(window, |_, w, cx| {
                w.dispatch_event(gpui_kit::PlatformInput::MouseMove(gpui_kit::MouseMoveEvent { position, pressed_button: None, modifiers: Modifiers::default() }), cx);
            })
            .unwrap();
            moves.push(t.elapsed().as_secs_f64() * 1e3);
            pointer.hover_back(cx, &view);
            let t = std::time::Instant::now();
            cx.update(|cx| view.update(cx, |v, cx| v.rehover(cx)));
            hovers.push(t.elapsed().as_secs_f64() * 1e3);
            lit.extend(cx.update(|cx| view.read(cx).highlighted_hover(cx)));
        }
        let case = format!("a plate of {faces} faces, {triangles} triangles, Shell open");
        println!("{} faces lit", lit.len());
        for (step, times) in [("a pointer move", moves), ("what the hover names", hovers)] {
            let slowest = times.iter().copied().fold(0., f64::max);
            bench::report(&case, step, &bench::Times::from_ms(times));
            println!("BENCH {case} | {step}: slowest {slowest:.2} ms");
            assert!(slowest <= bench::FRAME_MS || cfg!(debug_assertions), "{step}: {slowest:.2} ms, longer than a frame");
        }
        assert!(lit.len() > 5, "the sweep lights the top and the holes: {}", lit.len());
    });
}
