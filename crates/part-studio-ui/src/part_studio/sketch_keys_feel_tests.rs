//! Sketch keys pressed mid-tool (live2 L2 batch 91, ui-parity ev1212-sketch-*): a tool's key again drops what it was
//! drawing and turns it off; undo with a drawing tool on takes its last shape off and ends the tool; Delete on an arc's
//! end removes nothing; q twice on a line makes it construction, then regular again, each an undo step.

use super::*;

type Picked = (Tool, usize, usize);

fn sk(cx: &mut TestAppContext, view: &Entity<PartStudioView>, x: f64, y: f64) -> (f64, f64) {
    let p = on_screen(cx, view, DVec2::new(x, y) * 1e-3);
    (p.x, p.y)
}

/// The tool, the sketch's curves (no points) and the selection's size.
fn state(cx: &mut TestAppContext, view: &Entity<PartStudioView>) -> Picked {
    cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().expect("sketch mode");
        let d = v.sketch_data(cx).expect("sketch data");
        (ed.tool, d.sketch.entities().filter(|e| e.kind() != noshape_sketch::EntityKind::Point).count(), ed.selection.len())
    })
}

fn history(cx: &mut TestAppContext, view: &Entity<PartStudioView>) -> (bool, bool) {
    cx.update(|cx| view.read(cx).draft_history_state())
}

/// Redo (its key is the platform's: ctrl-y, cmd-shift-z).
fn redo(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>) {
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.draft_undo(true, w, cx))).unwrap();
    draw(cx, window);
}

/// A line from (10, 5) to (30, 5) mm, the Line tool ended.
fn line(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<PartStudioView>) {
    let (window, view) = sketch_with(cx, name, Tool::Line);
    for (x, y) in [(10., 5.), (30., 5.)] {
        let p = sk(cx, &view, x, y);
        click(cx, window, &view, p);
    }
    keys(cx, window, &["escape", "escape"]);
    assert_eq!(state(cx, &view), (Tool::Select, 1, 0), "a line, no tool");
    (window, view)
}

/// Live ev1212-sketch-line-first-click-then-l-again: l after the line's first click turns Line off with nothing drawn;
/// a click after it draws nothing.
#[gpui::test]
fn l_after_a_lines_first_click_drops_it_and_ends_the_tool(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "l-again-pending", Tool::Line);
    let p = sk(cx, &view, 10., 5.);
    click(cx, window, &view, p);
    keys(cx, window, &["l"]);
    assert_eq!(state(cx, &view), (Tool::Select, 0, 0), "no tool, no line");
    let p = sk(cx, &view, 30., 5.);
    click(cx, window, &view, p);
    assert_eq!(state(cx, &view), (Tool::Select, 0, 0), "the click draws nothing");
}

/// Live ev1212-sketch-dimension-pending-then-d-again: d with a dimension pending on a line (the line picked) turns
/// Dimension off: no dimension, nothing selected.
#[gpui::test]
fn d_with_a_pending_dimension_drops_it_and_clears_the_selection(cx: &mut TestAppContext) {
    let (window, view) = line(cx, "d-again-pending");
    keys(cx, window, &["d"]);
    let p = sk(cx, &view, 20., 5.);
    click(cx, window, &view, p);
    assert_eq!(state(cx, &view).0, Tool::Dimension, "Dimension on");
    keys(cx, window, &["d"]);
    assert_eq!((state(cx, &view), dimensions(cx, &view).len()), ((Tool::Select, 1, 0), 0), "no tool, no dimension, nothing selected");
}

/// Live ev1212-sketch-circle-tool-on-c-again-after-circle: c after a finished circle turns Circle off; the circle stays.
#[gpui::test]
fn c_after_a_finished_circle_ends_the_tool(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "c-again-circle", Tool::Circle);
    for (x, y) in [(20., 15.), (25., 15.)] {
        let p = sk(cx, &view, x, y);
        click(cx, window, &view, p);
    }
    assert_eq!(state(cx, &view), (Tool::Circle, 1, 0), "a circle, Circle on");
    keys(cx, window, &["c"]);
    assert_eq!(state(cx, &view), (Tool::Select, 1, 0), "Circle off, the circle kept");
}

/// Live ev1212-sketch-rect-tool-on-undo, -arc-tool-on-undo: undo with Corner rectangle or 3 point arc still on takes
/// the shape off and ends the tool; redo brings it back with no tool.
#[gpui::test]
fn undo_with_the_rectangle_or_arc_tool_on_ends_it(cx: &mut TestAppContext) {
    for (tool, pts, curves) in [(Tool::CornerRect, vec![(10., 5.), (30., 15.)], 4), (Tool::Arc3, vec![(10., 5.), (30., 5.), (20., 12.)], 1)] {
        let (window, view) = sketch_with(cx, &format!("undo-tool-on-{curves}"), tool);
        for (x, y) in pts {
            let p = sk(cx, &view, x, y);
            click(cx, window, &view, p);
        }
        assert_eq!(state(cx, &view), (tool, curves, 0), "{tool:?} drew its shape and stays on");
        keys(cx, window, &["secondary-z"]);
        assert_eq!(state(cx, &view), (Tool::Select, 0, 0), "{tool:?}: undo takes the shape off and ends the tool");
        redo(cx, window, &view);
        assert_eq!(state(cx, &view), (Tool::Select, curves, 0), "{tool:?}: redo brings it back");
    }
}

/// Live ev1212-sketch-arc-endpoint-delete: Delete with an arc's end picked removes nothing, drops the pick and adds no
/// undo step (the next undo takes the arc off).
#[gpui::test]
fn delete_on_an_arcs_end_removes_nothing(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "arc-end-delete", Tool::Arc3);
    for (x, y) in [(10., 5.), (30., 5.), (20., 12.)] {
        let p = sk(cx, &view, x, y);
        click(cx, window, &view, p);
    }
    keys(cx, window, &["escape"]);
    let p = sk(cx, &view, 10., 5.);
    click(cx, window, &view, p);
    assert_eq!(state(cx, &view), (Tool::Select, 1, 1), "the arc's end picked");
    keys(cx, window, &["delete"]);
    assert_eq!(state(cx, &view), (Tool::Select, 1, 0), "the arc stays, the pick dropped");
    keys(cx, window, &["secondary-z"]);
    assert_eq!(state(cx, &view), (Tool::Select, 0, 0), "undo takes the arc off: Delete was no step");
}

/// Live ev1212-sketch-construction-line-q-again: q on a picked line makes it construction, q again regular; each is an
/// undo step (undo makes it construction again) and the line stays picked.
#[gpui::test]
fn q_twice_on_a_line_makes_it_construction_then_regular(cx: &mut TestAppContext) {
    let (window, view) = line(cx, "q-twice-line");
    let p = sk(cx, &view, 20., 5.);
    click(cx, window, &view, p);
    let construction = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line).unwrap().construction);
    keys(cx, window, &["q"]);
    assert!(construction(cx), "q: construction");
    keys(cx, window, &["q"]);
    assert!(!construction(cx), "q again: regular");
    assert_eq!(state(cx, &view), (Tool::Select, 1, 1), "the line stays picked");
    keys(cx, window, &["secondary-z"]);
    assert!(construction(cx), "undo: construction again");
    assert_eq!(history(cx, &view), (true, true));
    redo(cx, window, &view);
    assert!(!construction(cx), "redo: regular");
}

fn construction_shown(cx: &mut TestAppContext, view: &Entity<PartStudioView>) -> bool {
    cx.update(|cx| {
        let v = view.read(cx);
        v.sketch.as_ref().unwrap().construction_shown(&v.sketch_data(cx).unwrap())
    })
}

/// Live ev1212-sketch-construction-line-q-again s25: q twice on a picked line, Escape, undo: the line construction
/// again and still picked, Construction off (the second q turned it off).
#[gpui::test]
fn undo_after_q_twice_on_a_line_leaves_construction_off(cx: &mut TestAppContext) {
    let (window, view) = line(cx, "q-twice-undo-shown");
    let p = sk(cx, &view, 20., 5.);
    click(cx, window, &view, p);
    keys(cx, window, &["q"]);
    assert!(construction_shown(cx, &view), "q: Construction on");
    keys(cx, window, &["q", "escape", "secondary-z"]);
    let construction = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.entities().any(|e| e.kind() == noshape_sketch::EntityKind::Line && e.construction));
    assert_eq!((construction, state(cx, &view).2, construction_shown(cx, &view)), (true, 1, false), "the line construction and picked, Construction off");
}

/// Live ev1212-sketch-construction-mode-then-click-line s17-s23: q with nothing selected turns Construction on; a line
/// clicked after it is picked and Construction goes off, still off once undo took the line away.
#[gpui::test]
fn a_line_clicked_in_construction_mode_turns_construction_off(cx: &mut TestAppContext) {
    let (window, view) = line(cx, "q-mode-click-line");
    keys(cx, window, &["q"]);
    assert!(construction_shown(cx, &view), "q: Construction on");
    let p = sk(cx, &view, 20., 5.);
    click(cx, window, &view, p);
    assert_eq!((state(cx, &view).2, construction_shown(cx, &view)), (1, false), "the line picked, Construction off");
    keys(cx, window, &["escape", "secondary-z"]);
    assert_eq!((state(cx, &view), construction_shown(cx, &view)), ((Tool::Select, 0, 0), false), "undo takes the line: still off");
}

/// Live ev1212-sketch-line-first-click-then-l-again s20-s23: undo on the empty sketch goes back to the plane-less
/// dialog (its plane field active); redo puts Top back and the field goes inactive again, nothing selected.
#[gpui::test]
fn redo_back_to_the_plane_leaves_its_field_inactive(cx: &mut TestAppContext) {
    let (window, view) = part_studio(cx, "redo-plane-field");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.selection.clear();
            v.start_feature("sketch", w, cx);
        });
    })
    .unwrap();
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    draw(cx, window);
    cx.update_window(window, |_, _, cx| {
        let dialog = view.read(cx).edit.as_ref().unwrap().dialog.clone();
        dialog.update(cx, |d, cx| d.add_pick(Reference::Plane(DatumPlane::Top), cx));
    })
    .unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some());
    let field = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| {
            let v = view.read(cx);
            let d = v.edit.as_ref().unwrap().dialog.read(cx);
            (d.feature.params.query("sketchPlane").len(), d.active_query.clone(), v.ui_state(w, cx)["selection"]["count"].clone())
        })
        .unwrap()
    };
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.draft_undo(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_none());
    assert_eq!(field(cx), (0, Some("sketchPlane".to_string()), serde_json::json!(0)), "undo: no plane, its field active");
    redo(cx, window, &view);
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some());
    assert_eq!(field(cx), (1, None, serde_json::json!(0)), "redo: Top back, the field inactive, nothing selected");
}

/// A line's length placed with the Dimension tool, its box closed with Enter and the tool still on: the dimension and
/// where its label is on screen.
fn dimensioned_line(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<PartStudioView>, noshape_sketch::ConstraintId, DVec2) {
    let (window, view) = line(cx, name);
    keys(cx, window, &["d"]);
    for (x, y) in [(15., 5.), (15., 12.)] {
        let p = sk(cx, &view, x, y);
        click(cx, window, &view, p);
    }
    keys(cx, window, &["enter"]);
    let (cid, at) = cx.update(|cx| {
        let v = view.read(cx);
        let data = v.sketch_data(cx).expect("sketch data");
        let d = v.placed_dimension_labels(&data, cx).into_iter().next().expect("the length's label");
        (d.cid, DVec2::new(f64::from(d.at.0), f64::from(d.at.1)))
    });
    assert_eq!(state(cx, &view).0, Tool::Dimension, "the tool stays on");
    (window, view, cid, at)
}

/// A press on the dimension's label as the viewport gives it: the label's own event, then the tool's.
fn press_label(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>, cid: noshape_sketch::ConstraintId, at: DVec2, click_count: usize) {
    let event = |cx: &mut TestAppContext, ev: ViewportEvent| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            vp.update(cx, |vp, _| vp.place_pointer(at));
            v.on_viewport_event(&vp, &ev, w, cx);
        })).unwrap();
        draw(cx, window);
    };
    event(cx, ViewportEvent::LabelDown { id: super::super::dim_label_hit(cid), button: gpui_kit::MouseButton::Left, click_count, modifiers: Modifiers::default() });
    event(cx, ViewportEvent::ToolDown { position: at, modifiers: Modifiers::default(), click_count });
    event(cx, ViewportEvent::ToolUp { position: at, modifiers: Modifiers::default() });
}

/// Live2 ev1212-sketch-dimension-select-delete: with the Dimension tool still on after a length is typed, a click on
/// its label selects it and Delete removes it.
#[gpui::test]
fn a_click_on_a_label_with_dimension_on_selects_it_for_delete(cx: &mut TestAppContext) {
    let (window, view, cid, at) = dimensioned_line(cx, "dim-on-label-click");
    press_label(cx, window, &view, cid, at, 1);
    let picked = cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| (ed.tool, ed.selection.len(), ed.selected_constraints.clone())).unwrap());
    assert_eq!(picked, (Tool::Dimension, 0, vec![cid]), "the dimension selected, the tool on");
    keys(cx, window, &["delete"]);
    assert!(dimensions(cx, &view).is_empty(), "Delete removes it: {:?}", dimensions(cx, &view));
}

/// Live2 ev1212-sketch-dimension-dblclick-edit-value: with the Dimension tool on, a double-click on a label opens its
/// value box.
#[gpui::test]
fn a_double_click_on_a_label_with_dimension_on_opens_its_box(cx: &mut TestAppContext) {
    let (window, view, cid, at) = dimensioned_line(cx, "dim-on-label-dblclick");
    assert!(cx.update(|cx| view.read(cx).dim_input.is_none()), "the box closed");
    press_label(cx, window, &view, cid, at, 1);
    press_label(cx, window, &view, cid, at, 2);
    assert!(cx.update(|cx| view.read(cx).dim_input.as_ref().is_some_and(|(c, _, _)| *c == cid)), "its box opens");
}
