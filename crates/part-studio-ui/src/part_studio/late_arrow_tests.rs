//! ✓, the next feature, a Delete and a closed document right after a std feature's arrow is let go or clicked, before
//! its change function answers: the value the arrow was let go at is kept, for each arrow of Helix, a partial Fillet, a
//! parting line Draft, Face blend and Mutual trim.

use super::*;
use gpui_kit::Context;
use noshape_model::display::FeatureManipulator;
use noshape_model::params::{ParamValue, ParamValues};
use noshape_model::reference::FeatureId;

const START: &str = r#"{ "units": "mm", "features": [
  { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "circle": [[-40, 0], [-30, 0]] }] },
  { "type": "helix", "name": "Helix 1", "params": { "axisType": "CIRCLE", "edge": ["Sketch 1 edges"], "pathType": "PITCH", "endType": "HEIGHT", "height": "20 mm", "helicalPitch": "5 mm" } },
  { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 20]] }] },
  { "type": "extrude", "name": "Extrude 2", "params": { "entities": ["Sketch 2 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } },
  { "type": "fillet", "name": "Fillet 1", "params": { "entities": ["edge through [20, 0, 10]"], "radius": "2 mm", "isPartial": true, "startPartialType": "OFFSET", "startPartialOffset": "10 mm" } },
  { "type": "newSketch", "name": "Sketch 3", "plane": "Top", "shapes": [{ "corner_rectangle": [[60, 0], [100, 20]] }] },
  { "type": "extrude", "name": "Extrude 3", "params": { "entities": ["Sketch 3 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } },
  { "type": "draft", "name": "Draft 1", "params": { "draftFeatureType": "PARTING_LINE", "pullDirectionEntity": ["Top"], "partingEdges": ["edge through [80, 0, 0]"], "angle": "5 deg" } },
  { "type": "newSketch", "name": "Sketch 4", "plane": "Top", "shapes": [{ "corner_rectangle": [[120, 0], [160, 20]] }] },
  { "type": "extrude", "name": "Extrude 4", "params": { "entities": ["Sketch 4 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } },
  { "type": "faceBlend", "name": "Face blend 1", "params": { "side1": ["face through [140, 10, 10]"], "side2": ["face through [140, 0, 5]"], "radius": "4 mm" } },
  { "type": "newSketch", "name": "Sketch 5", "plane": "Front", "shapes": [{ "line": [[-20, 60], [20, 60]] }] },
  { "type": "extrude", "name": "Extrude 5", "params": { "bodyType": "SURFACE", "surfaceEntities": ["Sketch 5 edges"], "endBound": "BLIND", "depth": "40 mm", "symmetric": true } },
  { "type": "newSketch", "name": "Sketch 6", "plane": "Right", "shapes": [{ "line": [[0, 50], [0, 70]] }] },
  { "type": "extrude", "name": "Extrude 6", "params": { "bodyType": "SURFACE", "surfaceEntities": ["Sketch 6 edges"], "endBound": "BLIND", "depth": "40 mm", "symmetric": true } },
  { "type": "mutualTrim", "name": "Mutual trim 1", "params": { "body1": ["Surface 1"], "body2": ["Surface 2"] } }
] }"#;

struct Arrows {
    window: AnyWindowHandle,
    view: Entity<PartStudioView>,
    path: std::path::PathBuf,
    feature: FeatureId,
}

/// A value an arrow changes: its parameter, as stored and as the arrow leaves it.
type Change = (String, Option<ParamValue>, ParamValue);

impl Arrows {
    fn open(cx: &mut TestAppContext, scratch: &str, feature: &str) -> Self {
        let mut path = std::path::PathBuf::new();
        let (window, view) = part_studio_with(cx, scratch, |p| {
            path = p.to_path_buf();
            let start: serde_json::Value = serde_json::from_str(START).unwrap();
            noshape_ops::ui_parity::build_start(&mut noshape_ops::Ctx::new(), p, &start).unwrap();
            crate::session::Session::open(p).unwrap()
        });
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
        let feature = cx.update(|cx| view.read(cx).studio(cx).and_then(|s| s.features.iter().find(|f| f.name == feature).map(|f| f.id))).expect("the feature");
        Self { window, view, path, feature }
    }

    fn act<R>(&self, cx: &mut TestAppContext, f: impl FnOnce(&mut PartStudioView, &mut Window, &mut Context<PartStudioView>) -> R) -> R {
        cx.update_window(self.window, |_, w, cx| self.view.update(cx, |v, cx| f(v, w, cx))).unwrap()
    }

    fn settle(&self, cx: &mut TestAppContext) {
        wait_until(cx, self.window, |cx| !self.view.read(cx).ui_busy());
    }

    fn edit(&self, cx: &mut TestAppContext) {
        self.act(cx, |v, w, cx| v.edit_feature(self.feature, w, cx));
        wait_until(cx, self.window, |cx| {
            let v = self.view.read(cx);
            !v.ui_busy() && v.ui.before_context.is_some() && !v.feature_manipulators(cx).is_empty()
        });
    }

    fn stored(&self, cx: &mut TestAppContext) -> Option<ParamValues> {
        cx.update(|cx| self.view.read(cx).studio(cx).and_then(|s| s.feature(self.feature).map(|f| f.params.clone())))
    }

    fn undo(&self, cx: &mut TestAppContext, undo: bool) {
        self.act(cx, |v, _, cx| v.doc.update(cx, |d, cx| if undo { d.undo(cx) } else { d.redo(cx) }));
        self.settle(cx);
    }

    fn undo_steps(&self, cx: &mut TestAppContext) -> usize {
        cx.update(|cx| self.view.read(cx).doc.read(cx).session.undo_len())
    }

    fn history_rows(&self, cx: &mut TestAppContext) -> usize {
        cx.update(|cx| {
            let session = &self.view.read(cx).doc.read(cx).session;
            session.store.history(session.branch).unwrap().len()
        })
    }

    /// The feature's values changed to what its arrow left, once its change function had time to answer.
    fn has(&self, cx: &mut TestAppContext, changes: &[Change]) -> Result<(), String> {
        let t = std::time::Instant::now();
        loop {
            let stored = self.stored(cx).ok_or("the feature is gone")?;
            let lost: Vec<_> = changes.iter().filter(|(k, _, to)| stored.get(k) != Some(to)).map(|(k, _, to)| format!("{k} is {:?}, not {to:?}", stored.get(k))).collect();
            if lost.is_empty() {
                return Ok(());
            }
            if t.elapsed().as_secs() >= 5 {
                return Err(lost.join(", "));
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
            cx.executor().advance_clock(std::time::Duration::from_millis(20));
            draw(cx, self.window);
        }
    }
}

/// Arrow `i` dragged 3 mm (3° for a turn) or clicked, then let go.
fn pull(v: &mut PartStudioView, i: usize, w: &mut Window, cx: &mut Context<PartStudioView>) {
    let (_, mut moved) = v.feature_manipulators(cx).swap_remove(i);
    match &mut moved {
        FeatureManipulator::Linear { offset, max, .. } => *offset += if *offset + 0.003 <= *max { 0.003 } else { -0.003 },
        FeatureManipulator::Angular { angle, max, .. } => *angle += if *angle + 0.0524 <= *max { 0.0524 } else { -0.0524 },
        FeatureManipulator::Flip { flipped, .. } => *flipped = !*flipped,
        other => panic!("no arrow: {other:?}"),
    }
    v.std_manip_change(i, moved, cx);
    v.std_manip_end(None, w, cx);
}

/// Every way of leaving the dialog of `feature` before its arrow's answer, for each of its `arrows` arrows.
fn every_arrow_is_kept(cx: &mut TestAppContext, scratch: &str, feature: &str, arrows: usize) {
    let a = Arrows::open(cx, scratch, feature);
    let mut lost = Vec::new();
    for i in 0..arrows {
        // What the arrow changes, its answer waited for.
        a.edit(cx);
        let count = a.act(cx, |v, _, cx| v.feature_manipulators(cx).len());
        assert_eq!(count, arrows, "{feature}'s arrows");
        let dialog = |cx: &mut TestAppContext| cx.update(|cx| a.view.read(cx).edit.as_ref().expect("the dialog").dialog.read(cx).feature.params.clone());
        let at_open = dialog(cx);
        a.act(cx, |v, w, cx| pull(v, i, w, cx));
        let t = std::time::Instant::now();
        while dialog(cx) == at_open {
            assert!(t.elapsed().as_secs() < 20, "{feature}'s arrow {i} changes nothing");
            wait_a_bit(cx, a.window);
        }
        a.settle(cx);
        let changes: Vec<Change> = dialog(cx).0.iter().filter(|(k, v)| at_open.get(k) != Some(v)).map(|(k, v)| (k.clone(), at_open.get(k).cloned(), v.clone())).collect();
        a.act(cx, |v, w, cx| v.cancel_edit(w, cx));
        a.settle(cx);
        let before = a.stored(cx).expect("the feature");
        let mut note = |what: &str, r: Result<(), String>| if let Err(e) = r { lost.push(format!("{feature}, arrow {i}, {what}: {e}")) };

        // ✓ at once: the same value, one undo step, one row in the history.
        let (rows, steps) = (a.history_rows(cx), a.undo_steps(cx));
        a.edit(cx);
        a.act(cx, |v, w, cx| { pull(v, i, w, cx); v.accept_edit(false, w, cx) });
        let r = a.has(cx, &changes);
        let kept = r.is_ok();
        note("✓", r);
        a.settle(cx);
        if kept {
            assert_eq!(a.history_rows(cx), rows + 1, "{feature}, arrow {i}: one row in the history");
            assert_eq!(a.undo_steps(cx), steps + 1, "{feature}, arrow {i}: one undo step");
            a.undo(cx, true);
            assert_eq!(a.stored(cx).as_ref(), Some(&before), "{feature}, arrow {i}: undone");
            a.undo(cx, false);
            note("Redo", a.has(cx, &changes));
            a.undo(cx, true);
        }

        // ✓ and the next feature at once, then the next feature without ✓: both stay.
        for tick in [true, false] {
            a.edit(cx);
            a.act(cx, |v, w, cx| {
                pull(v, i, w, cx);
                if tick {
                    v.accept_edit(false, w, cx);
                }
                v.start_feature("extrude", w, cx);
            });
            let r = a.has(cx, &changes);
            let kept = r.is_ok();
            note(if tick { "✓ and the next feature" } else { "the next feature" }, r);
            a.settle(cx);
            let open = cx.update(|cx| a.view.read(cx).edit.as_ref().map(|e| (e.is_new, e.dialog.read(cx).feature.type_id.clone())));
            assert_eq!(open, Some((true, "extrude".to_string())), "{feature}, arrow {i}: the next feature's dialog stays open");
            a.act(cx, |v, w, cx| v.cancel_edit(w, cx));
            a.settle(cx);
            if kept {
                a.undo(cx, true);
            }
            assert_eq!(a.stored(cx).as_ref(), Some(&before), "{feature}, arrow {i}: undone after the next feature");
        }

        if !lost.is_empty() {
            continue;
        }

        // Undone at once: nothing comes back, Redo brings the arrow's value, and the step before it stays, if there is one.
        for older in [false, true] {
            if older {
                a.act(cx, |v, _, cx| {
                    let tab = v.tab;
                    v.doc.update(cx, |d, cx| d.edit_studio(tab, "Rename", cx, |ps| ps.features[0].name = "Renamed".to_string()));
                });
                a.settle(cx);
            }
            let steps = a.undo_steps(cx);
            a.edit(cx);
            a.act(cx, |v, w, cx| {
                pull(v, i, w, cx);
                v.accept_edit(false, w, cx);
                v.doc.update(cx, |d, cx| d.undo(cx));
            });
            for _ in 0..50 {
                wait_a_bit(cx, a.window);
            }
            a.settle(cx);
            assert_eq!(a.stored(cx).as_ref(), Some(&before), "{feature}, arrow {i}: undone at once");
            assert_eq!(a.undo_steps(cx), steps, "{feature}, arrow {i}: the step before it stays");
            a.act(cx, |v, _, cx| v.doc.update(cx, |d, cx| d.redo(cx)));
            a.has(cx, &changes).unwrap_or_else(|e| panic!("{feature}, arrow {i}, Redo after an Undo at once: {e}"));
            a.settle(cx);
            assert_eq!(a.undo_steps(cx), steps + 1, "{feature}, arrow {i}: one undo step again");
            a.undo(cx, true);
            assert_eq!(a.stored(cx).as_ref(), Some(&before), "{feature}, arrow {i}: undone again");
            assert_eq!(a.undo_steps(cx), steps, "{feature}, arrow {i}: undone again in one step");
            if older {
                a.undo(cx, true);
                assert_eq!(a.undo_steps(cx), steps - 1, "{feature}, arrow {i}: the next Undo takes the step before it");
            }
        }

        // Undone and redone before the answer comes.
        a.edit(cx);
        a.act(cx, |v, w, cx| {
            pull(v, i, w, cx);
            v.accept_edit(false, w, cx);
            v.doc.update(cx, |d, cx| { d.undo(cx); d.redo(cx) });
        });
        a.has(cx, &changes).unwrap_or_else(|e| panic!("{feature}, arrow {i}, Undo and Redo at once: {e}"));
        a.settle(cx);
        a.undo(cx, true);
        assert_eq!(a.stored(cx).as_ref(), Some(&before), "{feature}, arrow {i}: undone after Undo and Redo at once");

        // Deleted at once: it stays deleted, and one Undo brings it back.
        a.edit(cx);
        a.act(cx, |v, w, cx| {
            pull(v, i, w, cx);
            v.accept_edit(false, w, cx);
            let tab = v.tab;
            v.doc.update(cx, |d, cx| d.edit_studio(tab, "Delete", cx, |ps| noshape_ops::studio::delete_features(ps, &[a.feature])));
        });
        for _ in 0..50 {
            wait_a_bit(cx, a.window);
        }
        a.settle(cx);
        assert_eq!(a.stored(cx), None, "{feature}, arrow {i}: stays deleted");
        a.undo(cx, true);
        assert_eq!(a.stored(cx).as_ref(), Some(&before), "{feature}, arrow {i}: the Delete undone");
    }
    assert!(lost.is_empty(), "lost:\n{}", lost.join("\n"));
}

pub(super) fn wait_a_bit(cx: &mut TestAppContext, window: AnyWindowHandle) {
    std::thread::sleep(std::time::Duration::from_millis(10));
    cx.executor().advance_clock(std::time::Duration::from_millis(20));
    draw(cx, window);
}

#[gpui::test]
fn helix_height_is_kept(cx: &mut TestAppContext) {
    every_arrow_is_kept(cx, "late-helix", "Helix 1", 1);
}

#[gpui::test]
fn partial_fillet_offset_is_kept(cx: &mut TestAppContext) {
    every_arrow_is_kept(cx, "late-fillet", "Fillet 1", 1);
}

#[gpui::test]
fn draft_flip_and_angle_are_kept(cx: &mut TestAppContext) {
    every_arrow_is_kept(cx, "late-draft", "Draft 1", 2);
}

#[gpui::test]
fn face_blend_flips_are_kept(cx: &mut TestAppContext) {
    every_arrow_is_kept(cx, "late-blend", "Face blend 1", 2);
}

#[gpui::test]
fn mutual_trim_flips_are_kept(cx: &mut TestAppContext) {
    every_arrow_is_kept(cx, "late-trim", "Mutual trim 1", 2);
}

/// A value typed and the arrow dragged, then ✓ and Undo at once: Redo brings both back in one step.
#[gpui::test]
fn redo_brings_the_typed_and_the_dragged_value(cx: &mut TestAppContext) {
    let a = Arrows::open(cx, "late-redo", "Helix 1");
    let (before, steps) = (a.stored(cx).expect("the feature"), a.undo_steps(cx));
    a.edit(cx);
    a.act(cx, |v, w, cx| {
        let dialog = v.edit.as_ref().expect("the dialog").dialog.clone();
        dialog.update(cx, |d, cx| d.set_value("helicalPitch", ParamValue::Expr(noshape_units::ExprValue::new("6 mm")), cx));
        pull(v, 0, w, cx);
        v.accept_edit(false, w, cx);
        v.doc.update(cx, |d, cx| d.undo(cx));
    });
    for _ in 0..50 {
        wait_a_bit(cx, a.window);
    }
    a.settle(cx);
    assert_eq!(a.stored(cx).as_ref(), Some(&before), "undone");
    a.undo(cx, false);
    let texts = |p: &ParamValues| ["helicalPitch", "height"].map(|k| p.expr(k).map(|e| e.text.clone()));
    assert_eq!(texts(&a.stored(cx).expect("the feature")), [Some("6 mm".to_string()), Some("23 mm".to_string())]);
    assert_eq!(a.undo_steps(cx), steps + 1, "one undo step");
    a.undo(cx, true);
    assert_eq!(a.stored(cx).as_ref(), Some(&before), "undone again");
}

/// The app quit right after ✓: it waits for the arrow's value, and the file has it.
#[gpui::test]
fn quitting_right_after_the_tick_keeps_the_arrows_value(cx: &mut TestAppContext) {
    let a = Arrows::open(cx, "late-quit", "Helix 1");
    a.edit(cx);
    a.act(cx, |v, w, cx| {
        pull(v, 0, w, cx);
        v.accept_edit(false, w, cx);
    });
    let quits = std::rc::Rc::new(std::cell::Cell::new(false));
    let q = quits.clone();
    let waits = cx.update(|cx| {
        noshape_app_core::quit::when_stored(cx, move |_| q.set(true));
        noshape_app_core::quit::waiting(cx).is_some()
    });
    assert!(waits && !quits.get(), "the value is still being worked out");
    wait_until(cx, a.window, |_| quits.get());
    let (path, id) = (a.path.clone(), a.feature);
    cx.quit();
    let session = crate::session::Session::open(&path).unwrap();
    let height = session.doc.tabs.iter().find_map(|t| match &t.content {
        noshape_model::document::TabContent::PartStudio(ps) => ps.feature(id).and_then(|f| f.params.expr("height").map(|e| e.text.clone())),
        _ => None,
    });
    assert_eq!(height.as_deref(), Some("23 mm"));
}

/// The document closed right after ✓: nothing hangs, and the file has the dialog's value and the one the arrow was let go at.
#[gpui::test]
fn closing_right_after_the_tick_keeps_the_arrows_value(cx: &mut TestAppContext) {
    let a = Arrows::open(cx, "late-close", "Helix 1");
    a.edit(cx);
    let (path, id) = (a.path.clone(), a.feature);
    a.act(cx, |v, w, cx| {
        let dialog = v.edit.as_ref().expect("the dialog").dialog.clone();
        dialog.update(cx, |d, cx| d.set_value("helicalPitch", ParamValue::Expr(noshape_units::ExprValue::new("6 mm")), cx));
        pull(v, 0, w, cx);
        v.accept_edit(false, w, cx);
        w.remove_window();
    });
    drop(a);
    let t = std::time::Instant::now();
    cx.run_until_parked();
    assert!(t.elapsed().as_secs() < 5, "closed at once");
    let session = crate::session::Session::open(&path).unwrap();
    let params = session.doc.tabs.iter().find_map(|t| match &t.content {
        noshape_model::document::TabContent::PartStudio(ps) => ps.feature(id).map(|f| f.params.clone()),
        _ => None,
    });
    let text = |k: &str| params.as_ref().and_then(|p| p.expr(k)).map(|e| e.text.clone());
    assert_eq!((text("helicalPitch").as_deref(), text("height").as_deref()), (Some("6 mm"), Some("23 mm")));
}
