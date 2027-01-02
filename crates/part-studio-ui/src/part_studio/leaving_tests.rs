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

/// What a new document left that way from inside a sketch holds, and the steps its history got by it, newest first.
fn left(cx: &mut TestAppContext, name: &str, way: Way, sketch: impl Fn(&mut TestAppContext, AnyWindowHandle, &Entity<PartStudioView>)) -> (Vec<Feature>, Vec<String>) {
    left_from(cx, name, None, way, |cx, window, view| {
        sketch(cx, window, view);
        assert!(cx.update(|cx| view.read(cx).sketch.is_some()), "{name}: in the sketch");
    })
}

fn left_from(cx: &mut TestAppContext, name: &str, start: Option<serde_json::Value>, way: Way, act: impl Fn(&mut TestAppContext, AnyWindowHandle, &Entity<PartStudioView>)) -> (Vec<Feature>, Vec<String>) {
    let (window, view) = part_studio_from(cx, &format!("leave-{name}-{way:?}"), start);
    act(cx, window, &view);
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

/// No plane picked yet: the sketch stays, as an error (live2 hm0102 OS5), here with the documents page in front.
#[gpui::test]
fn a_new_sketch_without_a_plane_is_kept_as_an_error(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "leave-planeless");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("sketch", w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).edit.is_some() && !view.read(cx).ui_busy());
    assert!(cx.update(|cx| view.read(cx).sketch.is_none()), "no plane yet");
    cx.update_window(window, |_, w, cx| noshape_app_core::quit::leave(w, cx)).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let (open, kept, steps) = view.read_with(cx, |v, cx| {
        let kept = v.studio(cx).unwrap().features.iter().map(|f| (f.name.clone(), v.display.feature_state(f.id).map(|s| s.status))).collect::<Vec<_>>();
        (v.edit.is_some(), kept, steps(&v.doc.read(cx).session))
    });
    assert!(!open, "its dialog is closed");
    assert_eq!(kept, [("Sketch 1".to_string(), Some(noshape_model::display::FeatureStatus::Error))]);
    assert_eq!(steps.first().map(String::as_str), Some(LEFT));
}

/// A block under the Top plane and a circle on its top.
fn block_and_circle() -> Option<serde_json::Value> {
    Some(serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 40]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW", "oppositeDirection": true } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "circle": [[20, 20], [25, 20]] }] }
    ] }))
}

fn settle(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>) {
    super::late_arrow::wait_a_bit(cx, window);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
}

fn extrude_the_circle(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>) {
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    settle(cx, window, view);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let s = v.display.sketches.last().expect("Sketch 2");
            v.selection = vec![Reference::SketchRegion { sketch: s.feature, key: s.regions[0].key.clone() }];
            v.start_feature("extrude", w, cx);
        })
    })
    .unwrap();
}

fn edit_the_extrude(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>) {
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    settle(cx, window, view);
    let id = view.read_with(cx, |v, cx| v.studio(cx).unwrap().features[1].id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    settle(cx, window, view);
}

/// The depth the open dialog holds: a new Extrude's default is the one last used.
fn open_depth(cx: &mut TestAppContext, view: &Entity<PartStudioView>) -> String {
    view.read_with(cx, |v, cx| v.edit.as_ref().expect("the dialog").dialog.read(cx).feature.params.expr("depth").unwrap().text.clone())
}

fn type_depth(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>, typed: &[&str]) {
    let dialog = view.read_with(cx, |v, _| v.edit.as_ref().expect("the dialog").dialog.clone());
    draw(cx, window);
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, typed);
    settle(cx, window, view);
}

fn depths(features: &[Feature]) -> Vec<(&str, &str)> {
    features.iter().filter(|f| f.type_id == "extrude").map(|f| (f.name.as_str(), f.params.expr("depth").map_or("", |e| e.text.as_str()))).collect()
}

/// Live2 hm0102 OS3: a new Extrude with its depth typed, not accepted, is there as the tick stores it, in one step; text
/// neither applied nor left is not in it.
#[gpui::test]
fn a_new_extrude_left_open_is_kept(cx: &mut TestAppContext) {
    let opened = std::cell::RefCell::new(String::new());
    let act = |typed: &'static [&'static str]| {
        let opened = &opened;
        move |cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>| {
            extrude_the_circle(cx, window, view);
            settle(cx, window, view);
            opened.replace(open_depth(cx, view));
            type_depth(cx, window, view, typed);
        }
    };
    let ticked = left_from(&mut cx.new_app(), "extrude", block_and_circle(), Way::Tick, act(&["1", "7", "enter"])).0;
    assert_eq!(depths(&ticked), [("Extrude 1", "10 mm"), ("Extrude 2", "17 mm")]);
    let others = |f: &[Feature]| f[3].params.0.iter().filter(|(_, v)| !matches!(v, noshape_model::ParamValue::Query(_))).map(|(k, v)| (k.clone(), v.clone())).collect::<Vec<_>>();
    for way in [Way::Quit, Way::CloseWindow] {
        let (features, steps) = left_from(&mut cx.new_app(), "extrude", block_and_circle(), way, act(&["1", "7", "enter"]));
        assert_eq!((others(&features), steps), (others(&ticked), vec![LEFT.to_string()]), "{way:?}");
        for (typed, depth) in [(&["1", "4"] as &[&str], None), (&["1", "7", "enter", "3"], Some("17 mm")), (&["0", "enter"], Some("0 mm"))] {
            let (features, steps) = left_from(&mut cx.new_app(), "extrude", block_and_circle(), way, act(typed));
            let before = opened.borrow().clone();
            assert!(!before.starts_with("14") && before != "0 mm", "the last one's value isn't the next one's default: {before}");
            assert_eq!((depths(&features), steps), (vec![("Extrude 1", "10 mm"), ("Extrude 2", depth.unwrap_or(&before))], vec![LEFT.to_string()]), "{way:?}, {typed:?}");
        }
    }
}

#[gpui::test]
fn a_change_to_an_extrude_left_open_is_kept(cx: &mut TestAppContext) {
    for way in [Way::Quit, Way::CloseWindow] {
        for (typed, depth) in [(&["2", "3", "enter"] as &[&str], "23 mm"), (&["0", "enter"], "0 mm")] {
            let (features, steps) = left_from(&mut cx.new_app(), "extrude-edit", block_and_circle(), way, |cx, window, view| {
                edit_the_extrude(cx, window, view);
                type_depth(cx, window, view, typed);
            });
            assert_eq!((depths(&features), steps), (vec![("Extrude 1", depth)], vec![LEFT.to_string()]), "{way:?}");
        }
    }
}

/// Live2 hm0102 OS3: a new Extrude with nothing picked stays, with its default depth; red, as a depth of 0 is.
#[gpui::test]
fn what_the_tick_would_refuse_is_kept_as_an_error(cx: &mut TestAppContext) {
    for typed in [None, Some(&["0", "enter"] as &[&str])] {
        let (window, view) = part_studio_from(cx, "leave-refused", block_and_circle());
        if let Some(typed) = typed {
            extrude_the_circle(cx, window, &view);
            settle(cx, window, &view);
            type_depth(cx, window, &view, typed);
        } else {
            settle(cx, window, &view);
            cx.update_window(window, |_, w, cx| {
                view.update(cx, |v, cx| {
                    v.selection.clear();
                    v.start_feature("extrude", w, cx);
                })
            })
            .unwrap();
            settle(cx, window, &view);
        }
        let depth = open_depth(cx, &view);
        cx.update_window(window, |_, w, cx| noshape_app_core::quit::leave(w, cx)).unwrap();
        settle(cx, window, &view);
        let (open, kept) = view.read_with(cx, |v, cx| {
            let f = v.studio(cx).unwrap().features.get(3).cloned();
            (v.edit.is_some(), f.map(|f| (depths(std::slice::from_ref(&f)).iter().map(|d| d.1.to_string()).collect::<String>(), v.display.feature_state(f.id).map(|s| s.status))))
        });
        assert!(typed.is_none() || depth == "0 mm", "{depth}");
        assert_eq!((open, kept), (false, Some((depth, Some(noshape_model::display::FeatureStatus::Error)))), "{typed:?}");
    }
}

#[gpui::test]
fn an_extrude_only_looked_at_leaves_no_step(cx: &mut TestAppContext) {
    for way in [Way::Quit, Way::CloseWindow] {
        let (features, steps) = left_from(&mut cx.new_app(), "extrude-looked-at", block_and_circle(), way, edit_the_extrude);
        assert_eq!((depths(&features), steps.len()), (vec![("Extrude 1", "10 mm")], 0), "{way:?}");
    }
}

/// An Extrude just opened on the block's top: that it adds to the block is worked out after it is stored, and the quit
/// waits for it.
#[gpui::test]
fn a_quit_waits_for_what_a_kept_feature_still_works_out(cx: &mut TestAppContext) {
    let (window, view) = part_studio_from(cx, "leave-late", block_and_circle());
    extrude_the_circle(cx, window, &view);
    let operation = |cx: &mut TestAppContext| view.read_with(cx, |v, cx| v.studio(cx).unwrap().features.get(3).and_then(|f| f.params.get("operationType").cloned()));
    assert_eq!(operation(cx), None, "not stored yet");
    let quits = std::rc::Rc::new(std::cell::Cell::new(false));
    let q = quits.clone();
    cx.update(|cx| noshape_app_core::quit::when_stored(cx, move |_| q.set(true)));
    assert!(operation(cx).is_some() && !quits.get(), "stored, and the quit waits");
    wait_until(cx, window, |_| quits.get());
    assert_eq!(operation(cx), Some(noshape_model::ParamValue::Enum("ADD".into())));
}

/// What a crash now would leave of the document at `path`: each feature open in it, as it is kept.
fn kept_for_a_crash(path: &std::path::Path) -> Vec<noshape_ops::open_work::OpenWork> {
    noshape_ops::open_work::flush();
    let path = noshape_ops::doc_library::canonical(path);
    let folders = std::fs::read_dir(noshape_ops::open_work::dir()).into_iter().flatten().flatten();
    let files = folders.flat_map(|f| std::fs::read_dir(f.path()).into_iter().flatten().flatten());
    files.filter_map(|f| serde_json::from_slice::<noshape_ops::open_work::OpenWork>(&std::fs::read(f.path()).ok()?).ok()).filter(|w| w.document == path).collect()
}

/// Live2 hm0102-ps-leavecut2: a break keeps all that was drawn before it. What is open is kept after every step of the
/// sketch, Undo too, and goes with ✓ and Escape.
#[gpui::test]
fn an_open_sketch_is_kept_for_a_crash(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "crash-sketch");
    let path = view.read_with(cx, |v, cx| v.doc.read(cx).session.path.clone());
    sketch_in(cx, window, view.clone(), Tool::Select);
    let count = |cx: &mut TestAppContext| {
        wait_until(cx, window, |cx| !view.read(cx).sketch_solving());
        let kept: Vec<Feature> = kept_for_a_crash(&path).into_iter().map(|w| w.feature).collect();
        lines(&kept).into_iter().map(|(_, n)| n).collect::<Vec<_>>()
    };
    assert_eq!(count(cx), [0], "the plane alone");
    rectangle(cx, window, &view, (500., 400.), (640., 300.));
    assert_eq!(count(cx), [4]);
    rectangle(cx, window, &view, (700., 500.), (800., 440.));
    assert_eq!(count(cx), [8]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.draft_undo(false, w, cx))).unwrap();
    assert_eq!(count(cx), [4], "one undone");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_open_dialog(w, cx))).unwrap();
    assert!(kept_for_a_crash(&path).is_empty(), "accepted");

    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let id = view.read_with(cx, |v, cx| v.studio(cx).unwrap().features[0].id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some() && !view.read(cx).ui_busy());
    assert!(kept_for_a_crash(&path).is_empty(), "only looked at");
    rectangle(cx, window, &view, (700., 500.), (800., 440.));
    assert_eq!(count(cx), [8]);
    assert!(!kept_for_a_crash(&path)[0].is_new);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
    assert!(kept_for_a_crash(&path).is_empty(), "cancelled");
}
