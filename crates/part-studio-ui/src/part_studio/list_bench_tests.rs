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
