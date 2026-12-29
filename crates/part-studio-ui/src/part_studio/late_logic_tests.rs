//! ✓ before std's editing logic has answered: the feature is stored as one whose dialog stood open a moment longer.

use super::late_arrow::wait_a_bit;
use super::*;
use gpui_kit::Context;
use noshape_model::params::{ParamValue, ParamValues};

/// A block under the Top plane and a circle on its top.
const START: &str = r#"{ "units": "mm", "features": [
  { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 40]] }] },
  { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW", "oppositeDirection": true } },
  { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "circle": [[20, 20], [25, 20]] }] }
] }"#;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Tick {
    /// Once everything the dialog started is in.
    Settled,
    /// Right after the last value, the dialog open for a while.
    AfterTheValue,
    /// With the dialog just opened.
    AtOnce,
}

struct Studio {
    window: AnyWindowHandle,
    view: Entity<PartStudioView>,
}

impl Studio {
    fn act<R>(&self, cx: &mut TestAppContext, f: impl FnOnce(&mut PartStudioView, &mut Window, &mut Context<PartStudioView>) -> R) -> R {
        cx.update_window(self.window, |_, w, cx| self.view.update(cx, |v, cx| f(v, w, cx))).unwrap()
    }

    fn settle(&self, cx: &mut TestAppContext) {
        wait_a_bit(cx, self.window);
        wait_until(cx, self.window, |cx| !self.view.read(cx).ui_busy());
    }

    /// The studio's last feature, when it was made after the two sketches and the block.
    fn made(&self, cx: &mut TestAppContext) -> Option<ParamValues> {
        cx.update(|cx| self.view.read(cx).studio(cx).and_then(|s| s.features.get(3).map(|f| f.params.clone())))
    }

    fn undo_steps(&self, cx: &mut TestAppContext) -> usize {
        cx.update(|cx| self.view.read(cx).doc.read(cx).session.undo_len())
    }

    /// The circle picked, Extrude, `value` if there is one, and ✓.
    fn extrude(&self, cx: &mut TestAppContext, value: Option<(&str, &str)>, tick: Tick) {
        self.act(cx, |v, w, cx| {
            let s = v.display.sketches.last().expect("Sketch 2");
            v.selection = vec![Reference::SketchRegion { sketch: s.feature, key: s.regions[0].key.clone() }];
            v.start_feature("extrude", w, cx);
        });
        if tick != Tick::AtOnce {
            self.settle(cx);
        }
        self.act(cx, |v, _, cx| {
            if let Some((k, to)) = value {
                v.edit.as_ref().expect("the dialog").dialog.clone().update(cx, |d, cx| d.set_value(k, ParamValue::Enum(to.into()), cx));
            }
        });
        if tick == Tick::Settled {
            self.settle(cx);
        }
        self.act(cx, |v, w, cx| v.accept_edit(false, w, cx));
    }
}

fn same_as_waited_for(cx: &mut TestAppContext, scratch: &str, value: Option<(&str, &str)>, changed: &str) {
    let (window, view) = part_studio_with(cx, scratch, |p| {
        let start: serde_json::Value = serde_json::from_str(START).unwrap();
        noshape_ops::ui_parity::build_start(&mut noshape_ops::Ctx::new(), p, &start).unwrap();
        crate::session::Session::open(p).unwrap()
    });
    let a = Studio { window, view };
    a.settle(cx);
    let steps = a.undo_steps(cx);

    a.extrude(cx, value, Tick::Settled);
    a.settle(cx);
    let waited = a.made(cx).expect("the Extrude");
    a.act(cx, |v, _, cx| v.doc.update(cx, |d, cx| d.undo(cx)));
    a.settle(cx);
    assert_eq!(a.made(cx), None, "undone");

    let mut wrong = Vec::new();
    for tick in [Tick::AfterTheValue, Tick::AtOnce] {
        a.extrude(cx, value, tick);
        let at_tick = a.made(cx).expect("stored at once");
        a.settle(cx);
        let stored = a.made(cx).expect("the Extrude");
        for (k, v) in waited.0.iter().filter(|(k, v)| stored.get(k) != Some(v)) {
            wrong.push(format!("{tick:?}: {k} is {:?}, not {v:?}", stored.get(k)));
        }
        if tick == Tick::AtOnce {
            assert_ne!(at_tick.get(changed), waited.get(changed), "{changed} is what the logic changes");
        }
        assert_eq!(a.undo_steps(cx), steps + 1, "{tick:?}: one undo step");
        a.act(cx, |v, _, cx| v.doc.update(cx, |d, cx| d.undo(cx)));
        a.settle(cx);
        assert_eq!(a.made(cx), None, "{tick:?}: undone in one step");
        a.act(cx, |v, _, cx| v.doc.update(cx, |d, cx| d.redo(cx)));
        a.settle(cx);
        assert_eq!(a.made(cx).as_ref(), Some(&stored), "{tick:?}: redone in one step");
        a.act(cx, |v, _, cx| v.doc.update(cx, |d, cx| d.undo(cx)));
        a.settle(cx);

        // Undone before the answer: nothing comes back, and Redo brings what the logic makes of it.
        a.extrude(cx, value, tick);
        a.act(cx, |v, _, cx| v.doc.update(cx, |d, cx| d.undo(cx)));
        a.settle(cx);
        assert_eq!(a.made(cx), None, "{tick:?}: undone at once");
        assert_eq!(a.undo_steps(cx), steps, "{tick:?}: undone at once, nothing left");
        a.act(cx, |v, _, cx| v.doc.update(cx, |d, cx| d.redo(cx)));
        a.settle(cx);
        if a.made(cx).as_ref() != Some(&stored) {
            wrong.push(format!("{tick:?}: Redo after an Undo at once brings {:?}", a.made(cx).and_then(|p| p.get(changed).cloned())));
        }
        a.act(cx, |v, _, cx| v.doc.update(cx, |d, cx| d.undo(cx)));
        a.settle(cx);
        assert_eq!(a.undo_steps(cx), steps, "{tick:?}: back to the start");
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[gpui::test]
fn a_quick_tick_on_a_parts_face_adds(cx: &mut TestAppContext) {
    same_as_waited_for(cx, "late-logic-add", None, "operationType");
}

#[gpui::test]
fn a_quick_tick_after_remove_cuts_into_the_part(cx: &mut TestAppContext) {
    same_as_waited_for(cx, "late-logic-remove", Some(("operationType", "REMOVE")), "oppositeDirection");
}

/// A value of Extrude 1 changed and undone in the dialog, then ✓: no step of its own, whatever its logic is still doing.
#[gpui::test]
fn a_quick_tick_that_changes_nothing_leaves_undo_and_redo_as_they_were(cx: &mut TestAppContext) {
    let (window, view) = part_studio_with(cx, "late-logic-unchanged", |p| {
        let start: serde_json::Value = serde_json::from_str(START).unwrap();
        noshape_ops::ui_parity::build_start(&mut noshape_ops::Ctx::new(), p, &start).unwrap();
        crate::session::Session::open(p).unwrap()
    });
    let a = Studio { window, view };
    a.settle(cx);
    let steps = a.undo_steps(cx);
    a.extrude(cx, None, Tick::Settled);
    a.settle(cx);
    let made = a.made(cx).expect("the Extrude");
    let block = cx.update(|cx| a.view.read(cx).studio(cx).unwrap().features[1].id);
    let open_and_tick = |cx: &mut TestAppContext| {
        a.act(cx, |v, w, cx| v.edit_feature(block, w, cx));
        a.settle(cx);
        a.act(cx, |v, _, cx| {
            let dialog = v.edit.as_ref().expect("the dialog").dialog.clone();
            dialog.update(cx, |d, cx| d.set_value("operationType", ParamValue::Enum("ADD".into()), cx));
        });
        a.act(cx, |v, w, cx| v.draft_undo(false, w, cx));
        let before = a.undo_steps(cx);
        a.act(cx, |v, w, cx| {
            v.accept_edit(false, w, cx);
            assert!(!v.ui.late_changes.is_empty(), "its logic still runs");
        });
        assert_eq!(a.undo_steps(cx), before, "✓ stores no step");
    };

    open_and_tick(cx);
    a.act(cx, |v, _, cx| v.doc.update(cx, |d, cx| d.undo(cx)));
    a.settle(cx);
    assert_eq!((a.made(cx), a.undo_steps(cx)), (None, steps), "one Undo takes the step before");

    open_and_tick(cx);
    a.settle(cx);
    a.act(cx, |v, _, cx| v.doc.update(cx, |d, cx| d.redo(cx)));
    a.settle(cx);
    assert_eq!((a.made(cx), a.undo_steps(cx)), (Some(made), steps + 1), "Redo is still there");
}
