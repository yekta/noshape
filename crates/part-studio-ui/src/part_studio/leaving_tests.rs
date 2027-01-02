//! A document left with a sketch open (live2 hm0102-ps-leaveopen): nobody is asked and nothing is lost; what is stored
//! is what ✓ stores, as one step of the history.

use super::*;
use noshape_model::Feature;

#[derive(Clone, Copy, Debug)]
enum Way {
    /// ✓, then the app quits.
    Tick,
    Quit,
    CloseWindow,
}

/// What a document left that way holds, and the steps its history got by it, newest first.
fn left(cx: &mut TestAppContext, name: &str, way: Way, sketch: impl Fn(&mut TestAppContext, AnyWindowHandle, &Entity<PartStudioView>)) -> (Vec<Feature>, Vec<String>) {
    let (window, view) = part_studio(cx, &format!("leave-{name}-{way:?}"));
    sketch(cx, window, &view);
    assert!(cx.update(|cx| view.read(cx).sketch.is_some()), "{name}: in the sketch");
    let (path, before) = cx.update(|cx| {
        let session = &view.read(cx).doc.read(cx).session;
        (session.path.clone(), steps(session).len())
    });
    if let Way::Tick = way {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_open_dialog(w, cx))).unwrap();
    }
    drop(view);
    match way {
        Way::Tick | Way::Quit => cx.quit(),
        Way::CloseWindow => {
            cx.update_window(window, |_, w, _| w.remove_window()).unwrap();
            cx.run_until_parked();
        }
    }
    let session = crate::session::Session::open(&path).unwrap();
    let features = session.doc.tabs.iter().find_map(|t| match &t.content {
        noshape_model::TabContent::PartStudio(ps) => Some(ps.features.clone()),
        _ => None,
    });
    let mut after = steps(&session);
    after.truncate(after.len() - before);
    (features.expect("the Part Studio"), after)
}

fn steps(session: &crate::session::Session) -> Vec<String> {
    session.store.history(session.branch).unwrap().into_iter().map(|m| m.description).collect()
}

const LEFT: &str = "Part Studio 1 :: Changes saved when Noshape closed.";

/// The lines of each sketch.
fn lines(features: &[Feature]) -> Vec<(&str, usize)> {
    let count = |f: &Feature| match f.params.get("sketch") {
        Some(noshape_model::ParamValue::Sketch(d)) => d.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line).count(),
        other => panic!("{other:?}"),
    };
    features.iter().map(|f| (f.name.as_str(), count(f))).collect()
}

/// A new sketch on Top with `draw_in` done in it: left open, the file has one step more and what ✓ stores.
fn kept_as_ticked(cx: &mut TestAppContext, name: &str, count: usize, draw_in: impl Fn(&mut TestAppContext, AnyWindowHandle, &Entity<PartStudioView>)) {
    let sketch = |cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>| {
        sketch_in(cx, window, view.clone(), Tool::Select);
        draw_in(cx, window, view);
    };
    // The app's end is the test's: each way has an app of its own.
    let ticked = left(&mut cx.new_app(), name, Way::Tick, sketch).0;
    for way in [Way::Quit, Way::CloseWindow] {
        let (mut features, steps) = left(&mut cx.new_app(), name, way, sketch);
        assert_eq!(lines(&features), [("Sketch 1", count)], "{name}, {way:?}");
        assert_eq!(steps, [LEFT], "{name}, {way:?}");
        // Each document gives its features ids of its own.
        features[0].id = ticked[0].id;
        assert!(features == ticked, "{name}, {way:?}: not what the tick stores");
    }
}

fn rectangle(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>, from: (f64, f64), to: (f64, f64)) {
    sketch_in_tool(cx, window, view.clone(), Tool::CornerRect);
    click(cx, window, view, from);
    click(cx, window, view, to);
    draw(cx, window);
}

/// Sketch 1 with a rectangle, accepted and opened again.
fn reopened(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>) {
    sketch_in(cx, window, view.clone(), Tool::Select);
    rectangle(cx, window, view, (500., 400.), (640., 300.));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_open_dialog(w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_none() && !view.read(cx).ui_busy());
    let id = view.read_with(cx, |v, cx| v.studio(cx).unwrap().features[0].id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some() && !view.read(cx).ui_busy());
}

/// Live2 hm0102 OS2: the rectangle added to an accepted sketch stays, in one step.
#[gpui::test]
fn a_change_to_a_sketch_left_open_is_kept(cx: &mut TestAppContext) {
    for way in [Way::Quit, Way::CloseWindow] {
        let (features, steps) = left(&mut cx.new_app(), "edited", way, |cx, window, view| {
            reopened(cx, window, view);
            rectangle(cx, window, view, (700., 500.), (800., 440.));
        });
        assert_eq!(lines(&features), [("Sketch 1", 8)], "{way:?}");
        assert_eq!(steps, [LEFT], "{way:?}");
    }
}

#[gpui::test]
fn a_sketch_only_looked_at_leaves_no_step(cx: &mut TestAppContext) {
    for way in [Way::Quit, Way::CloseWindow] {
        let (features, steps) = left(&mut cx.new_app(), "looked-at", way, reopened);
        assert_eq!((lines(&features), steps.len()), (vec![("Sketch 1", 4)], 0), "{way:?}");
    }
}

#[gpui::test]
fn a_new_sketch_left_open_is_kept_as_drawn(cx: &mut TestAppContext) {
    kept_as_ticked(cx, "rect", 4, |cx, window, view| {
        rectangle(cx, window, view, (500., 400.), (640., 300.));
    });
}

#[gpui::test]
fn an_empty_new_sketch_left_open_is_kept(cx: &mut TestAppContext) {
    kept_as_ticked(cx, "empty", 0, |_, _, _| {});
}

/// Show constraints ticked in a sketch left open: the next sketch opens without, as only ✓ saves the dialog's options.
#[gpui::test]
fn a_sketch_left_open_saves_none_of_its_options(cx: &mut TestAppContext) {
    for way in [Way::Quit, Way::CloseWindow] {
        let (features, _) = left(&mut cx.new_app(), "options", way, |cx, window, view| {
            sketch_in(cx, window, view.clone(), Tool::Select);
            rectangle(cx, window, view, (500., 400.), (640., 300.));
            cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().set_show_constraints(true)));
        });
        assert_eq!(lines(&features), [("Sketch 1", 4)], "{way:?}");
        assert!(!crate::sketch_mode::sketch_options().show_constraints, "{way:?}");
    }
}

/// A Line tool between its clicks: the lines drawn stay, the one under way goes.
#[gpui::test]
fn a_sketch_left_half_way_through_a_line_keeps_the_lines_before(cx: &mut TestAppContext) {
    kept_as_ticked(cx, "half", 1, |cx, window, view| {
        sketch_in_tool(cx, window, view.clone(), Tool::Line);
        click(cx, window, view, (500., 400.));
        click(cx, window, view, (640., 360.));
        let at = DVec2::new(700., 300.);
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let vp = v.viewport.clone();
                v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: at, modifiers: Modifiers::default() }, w, cx);
            })
        })
        .unwrap();
        draw(cx, window);
    });
}

/// A slanted line fixed and then made horizontal: "Sketch could not be solved."
#[gpui::test]
fn a_sketch_that_cant_be_solved_is_kept_when_left_open(cx: &mut TestAppContext) {
    kept_as_ticked(cx, "unsolved", 1, |cx, window, view| {
        sketch_in_tool(cx, window, view.clone(), Tool::Line);
        click(cx, window, view, (500., 400.));
        click(cx, window, view, (640., 360.));
        sketch_in_tool(cx, window, view.clone(), Tool::Select);
        for c in [ConstraintTool::Fix, ConstraintTool::Horizontal] {
            cx.update_window(window, |_, w, cx| {
                view.update(cx, |v, cx| {
                    let line = v.sketch_data(cx).unwrap().sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line).map(|e| e.id).unwrap();
                    v.sketch.as_mut().unwrap().selection = vec![line];
                    v.constraint(c, w, cx);
                })
            })
            .unwrap();
            draw(cx, window);
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        }
        let status = cx.update(|cx| {
            let v = view.read(cx);
            v.display.feature_state(v.sketch.as_ref().unwrap().feature).map(|s| s.status)
        });
        assert_eq!(status, Some(noshape_model::display::FeatureStatus::Error), "it can't be solved");
    });
}

/// Nothing to keep: no plane picked yet, so there is no sketch.
#[gpui::test]
fn a_sketch_without_a_plane_leaves_nothing(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "leave-planeless");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("sketch", w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).edit.is_some());
    draw(cx, window);
    assert!(cx.update(|cx| view.read(cx).sketch.is_none()));
    let doc = view.read_with(cx, |v, _| v.doc.clone());
    drop(view);
    cx.quit();
    assert_eq!(doc.read_with(cx, |d, _| d.session.undo_len()), 0);
}
