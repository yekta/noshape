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

/// Live2 hm1229-use-undo-tool s79-s88: an edge used, then undo: the used line goes and Use is off, so a click on the edge
/// selects it. Redo waits through the click.
#[gpui::test]
fn undo_with_use_on_ends_it(cx: &mut TestAppContext) {
    let (window, view, edge, pick, a, b) = sketch_on_top_face(cx, "use-undo-tool", Tool::Use);
    let along = on_screen(cx, &view, a * 0.2 + b * 0.8);
    let click_edge = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            vp.update(cx, |vp, _| vp.place_pointer(along));
            let modifiers = Modifiers::default();
            for ev in [
                ViewportEvent::PointerMove { position: along, modifiers },
                ViewportEvent::Hover(Some(pick)),
                ViewportEvent::ToolDown { position: along, modifiers, click_count: 1 },
                ViewportEvent::ToolUp { position: along, modifiers },
            ] {
                v.on_viewport_event(&vp, &ev, w, cx);
            }
        }))
        .unwrap();
        draw(cx, window);
    };
    let got = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().expect("sketch mode");
        let used = v.sketch_data(cx).unwrap().sketch.entities().filter(|e| e.external && e.kind() == noshape_sketch::EntityKind::Line).count();
        (ed.tool, used, ed.model_selection.iter().chain(&v.selection).cloned().collect::<Vec<_>>())
    });
    let before = got(cx).1;
    click_edge(cx);
    assert_eq!(got(cx), (Tool::Use, before + 1, vec![]), "the edge used, Use still on");
    keys(cx, window, &["secondary-z"]);
    assert_eq!(got(cx), (Tool::Select, before, vec![]), "undo: the used line gone, Use off");
    click_edge(cx);
    assert_eq!(got(cx), (Tool::Select, before, vec![edge]), "the click selects the edge and uses nothing");
    assert!(history(cx, &view).1, "redo still there");
    redo(cx, window, &view);
    assert_eq!(got(cx).1, before + 1, "redo: the used line back");
}

/// Live2 hm1229-use-undo-tool s102-s118: a dimension placed and its box closed with Enter is one undo step; undo takes it
/// off and ends Dimension, so a click on the line selects it and one beside it places nothing. Redo waits through both.
#[gpui::test]
fn undo_with_dimension_on_ends_it(cx: &mut TestAppContext) {
    let (window, view, _, _) = dimensioned_line(cx, "dimension-undo-tool");
    keys(cx, window, &["secondary-z"]);
    assert_eq!((state(cx, &view), dimensions(cx, &view).len()), ((Tool::Select, 1, 0), 0), "one undo: no dimension, no tool");
    for (at, selected) in [((15., 5.), 1), ((15., 12.), 0)] {
        let p = sk(cx, &view, at.0, at.1);
        click(cx, window, &view, p);
        let (tool, lines, picked) = state(cx, &view);
        assert_eq!((tool, lines, dimensions(cx, &view).len()), (Tool::Select, 1, 0), "a click at {at:?} places nothing");
        assert!(picked >= selected, "the line is selected by a click on it");
        assert!(history(cx, &view).1, "redo still there");
    }
    redo(cx, window, &view);
    assert_eq!(dimensions(cx, &view).len(), 1, "redo: the dimension back");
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

/// Live2 hm1221-userflow4 s321, s525: a label double-clicked, its value typed and Enter: the dimension goes dark under the
/// still pointer, and lights again on the next move over it. s376: with something picked for a dimension another one's
/// label under the pointer doesn't light.
#[gpui::test]
fn a_dimensions_label_goes_dark_with_enter_and_while_one_is_placed(cx: &mut TestAppContext) {
    let (window, view, cid, at) = dimensioned_line(cx, "dim-label-dark");
    let over = |cx: &mut TestAppContext, on: bool| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::LabelHover(on.then(|| super::super::dim_label_hit(cid))), w, cx);
        })).unwrap();
    };
    let lit = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().hover_constraint);
    keys(cx, window, &["escape"]);
    over(cx, true);
    assert_eq!(lit(cx), Some(cid), "hovered");
    press_label(cx, window, &view, cid, at, 1);
    press_label(cx, window, &view, cid, at, 2);
    keys(cx, window, &["2", "5", "enter"]);
    assert_eq!((lit(cx), dimensions(cx, &view).len()), (None, 1), "the value taken");
    over(cx, true);
    assert_eq!(lit(cx), Some(cid), "moved over it");
    over(cx, false);
    keys(cx, window, &["d"]);
    let p = sk(cx, &view, 22., 5.);
    click(cx, window, &view, p);
    assert_eq!(cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().tool_picks().len()), 1, "the line picked");
    over(cx, true);
    assert_eq!(lit(cx), None, "placing");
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

/// Live2 ev1212-sketch-dimensioned-line-drag-endpoint s27: with the Dimension tool still on, the dimensioned line
/// pressed and dragged picks nothing (no selection, no Length readout) and moves nothing.
#[gpui::test]
fn a_drag_on_a_line_with_dimension_on_picks_nothing(cx: &mut TestAppContext) {
    let (window, view, _, _) = dimensioned_line(cx, "dim-on-line-drag");
    let before = dimensions(cx, &view);
    let (from, to) = (sk(cx, &view, 15., 5.), sk(cx, &view, 10., 10.));
    drag(cx, window, &view, from, to, 25);
    let picks = cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| (ed.tool, ed.tool_picks(), ed.selection.len())).unwrap());
    assert_eq!(picks, (Tool::Dimension, vec![], 0), "nothing picked, the tool on");
    assert_eq!(dimensions(cx, &view), before, "the length kept");
}

/// A click carrying `modifiers`.
fn click_with(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>, at: (f64, f64), modifiers: Modifiers) {
    let at = DVec2::new(at.0, at.1);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        let vp = v.viewport.clone();
        vp.update(cx, |vp, _| vp.place_pointer(at));
        for ev in [
            ViewportEvent::PointerMove { position: at, modifiers },
            ViewportEvent::ToolDown { position: at, modifiers, click_count: 1 },
            ViewportEvent::ToolUp { position: at, modifiers },
        ] {
            v.on_viewport_event(&vp, &ev, w, cx);
        }
    })).unwrap();
    draw(cx, window);
}

/// Live2 ev1212-sketch-rect-first-click-then-undo, -arc-two-clicks-then-undo: undo with a rectangle or an arc only
/// partly placed takes the last finished shape (the line) off and ends the tool; redo brings the line back.
#[gpui::test]
fn undo_with_a_shape_half_placed_takes_the_last_shape_off(cx: &mut TestAppContext) {
    for (key, pts) in [("g", vec![(10., 10.)]), ("a", vec![(10., 10.), (30., 10.)])] {
        let (window, view) = line(cx, &format!("undo-half-{key}"));
        keys(cx, window, &[key]);
        for (x, y) in pts {
            let p = sk(cx, &view, x, y);
            click(cx, window, &view, p);
        }
        assert_eq!(state(cx, &view).1, 1, "{key}: only the line so far");
        keys(cx, window, &["secondary-z"]);
        assert_eq!(state(cx, &view), (Tool::Select, 0, 0), "{key}: undo takes the line off and ends the tool");
        redo(cx, window, &view);
        assert_eq!(state(cx, &view), (Tool::Select, 1, 0), "{key}: redo brings the line back");
    }
}

/// Live2 ev1212-sketch-chain-tool-on-backspace, -line-tool-on-delete-nothing-selected: Backspace or Delete with Line
/// on (nothing selected) removes nothing, adds no undo step, and the tool stays.
#[gpui::test]
fn backspace_or_delete_with_line_on_removes_nothing(cx: &mut TestAppContext) {
    for key in ["backspace", "delete"] {
        let (window, view) = sketch_with(cx, &format!("line-on-{key}"), Tool::Line);
        for (x, y) in [(10., 5.), (30., 5.), (30., 20.)] {
            let p = sk(cx, &view, x, y);
            click(cx, window, &view, p);
        }
        assert_eq!(state(cx, &view), (Tool::Line, 2, 0), "two lines, Line on");
        keys(cx, window, &[key]);
        assert_eq!(state(cx, &view), (Tool::Line, 2, 0), "{key}: nothing removed, the tool stays");
        keys(cx, window, &["escape", "escape", "secondary-z"]);
        assert_eq!(state(cx, &view), (Tool::Select, 1, 0), "{key}: undo takes the second line off: {key} was no step");
    }
}

/// Live2 ev1212-sketch-line-first-click-then-enter: Enter after a line's first click keeps it pending (Line on); the
/// next click completes the line.
#[gpui::test]
fn enter_after_a_lines_first_click_keeps_it_pending(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "line-enter-pending", Tool::Line);
    let p = sk(cx, &view, 10., 5.);
    click(cx, window, &view, p);
    keys(cx, window, &["enter"]);
    assert_eq!(state(cx, &view), (Tool::Line, 0, 0), "still pending, Line on");
    let p = sk(cx, &view, 30., 5.);
    click(cx, window, &view, p);
    assert_eq!(state(cx, &view), (Tool::Line, 1, 0), "the next click completes the line");
}

/// Live2 ev1212-sketch-line-click-then-shift-click-circle-and-line, -mod-click-: with the line selected, Shift-click
/// adds the circle and Shift-click on the line takes it out; Control-click changes nothing (live's "mod" there is
/// Control: it opens the context menu, as a right-click).
#[gpui::test]
fn shift_click_toggles_and_control_click_does_nothing(cx: &mut TestAppContext) {
    for (name, mods, counts) in [("shift", Modifiers::shift(), [2, 1]), ("control", Modifiers { control: true, ..Modifiers::default() }, [1, 1])] {
        let (window, view) = line(cx, &format!("{name}-click-toggle"));
        keys(cx, window, &["c"]);
        for (x, y) in [(20., 15.), (25., 15.)] {
            let p = sk(cx, &view, x, y);
            click(cx, window, &view, p);
        }
        keys(cx, window, &["escape"]);
        let line_at = sk(cx, &view, 20., 5.);
        click(cx, window, &view, line_at);
        assert_eq!(state(cx, &view), (Tool::Select, 2, 1), "{name}: the line selected");
        let rim = sk(cx, &view, 25., 15.);
        click_with(cx, window, &view, rim, mods);
        assert_eq!(state(cx, &view).2, counts[0], "{name}-click on the circle");
        click_with(cx, window, &view, line_at, mods);
        assert_eq!(state(cx, &view).2, counts[1], "{name}-click on the line");
    }
}

/// The keys that type `text` (a space as "space").
fn type_text(cx: &mut TestAppContext, window: AnyWindowHandle, text: &str) {
    let ks: Vec<String> = text.chars().map(|c| if c == ' ' { "space".to_string() } else { c.to_string() }).collect();
    keys(cx, window, &ks.iter().map(String::as_str).collect::<Vec<_>>());
}

/// The sketch's one dimension and its stored text.
fn the_dimension(cx: &mut TestAppContext, view: &Entity<PartStudioView>) -> Option<(noshape_sketch::ConstraintId, String)> {
    cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).expect("sketch data");
        let c = d.sketch.constraints().find(|c| c.value().is_some())?.id;
        Some((c, d.dimension_exprs.get(&c.0).map(|e| e.text.clone()).unwrap_or_default()))
    })
}

/// Live2 ev1212-sketch-dimension-dblclick-retyped-*, -circle-dimension-dblclick-retyped-*: a sketch dimension's box
/// follows the typed-text undo rule. "30 mm" stored: "30" or "30 mm" typed again is no undo step (the next undo goes past
/// the value); "3 cm", an expression or "30.0" is one step each (the next undo gives "30 mm" back). The same for a
/// circle's diameter.
#[gpui::test]
fn a_dimension_retyped_makes_a_step_only_for_new_text(cx: &mut TestAppContext) {
    let line_cases = [("30", false), ("30 mm", false), ("3 cm", true), ("60/2", true), ("30.0", true)];
    let circle_cases = [("10", false), ("10 mm", false), ("1 cm", true)];
    for (circle, cases) in [(false, &line_cases[..]), (true, &circle_cases[..])] {
        for (k, (typed, step)) in cases.iter().enumerate() {
            let (window, view) = if circle {
                let (window, view) = sketch_with(cx, &format!("retype-circle-{k}"), Tool::Circle);
                for (x, y) in [(20., 15.), (25., 15.)] {
                    let p = sk(cx, &view, x, y);
                    click(cx, window, &view, p);
                }
                keys(cx, window, &["escape", "escape", "d"]);
                for (x, y) in [(25., 15.), (32., 22.)] {
                    let p = sk(cx, &view, x, y);
                    click(cx, window, &view, p);
                }
                (window, view)
            } else {
                let (window, view) = line(cx, &format!("retype-line-{k}"));
                keys(cx, window, &["d"]);
                for (x, y) in [(15., 5.), (15., 12.)] {
                    let p = sk(cx, &view, x, y);
                    click(cx, window, &view, p);
                }
                (window, view)
            };
            let stored = if circle { "10 mm" } else { "30 mm" };
            type_text(cx, window, stored.trim_end_matches(" mm"));
            keys(cx, window, &["enter", "escape"]);
            let (cid, text) = the_dimension(cx, &view).expect("the dimension");
            assert_eq!(text, stored, "circle {circle}: the typed value stored with its unit");
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_dim_edit(cid, w, cx))).unwrap();
            draw(cx, window);
            type_text(cx, window, typed);
            keys(cx, window, &["enter"]);
            assert!(cx.update(|cx| view.read(cx).dim_input.is_none()), "{typed:?}: Enter closes the box");
            keys(cx, window, &["secondary-z"]);
            let back = the_dimension(cx, &view).map(|(_, t)| t);
            assert_eq!(back.as_deref() == Some(stored), *step, "{typed:?} over {stored:?}: one undo gives {back:?}");
        }
    }
}

/// The sketch's constraint kinds, upper case and sorted (live's names).
fn kinds(cx: &mut TestAppContext, view: &Entity<PartStudioView>) -> Vec<String> {
    cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).expect("sketch data");
        let mut k: Vec<String> = d.sketch.constraints().map(|c| format!("{:?}", c.kind).split([' ', '{', '(']).next().unwrap_or_default().to_uppercase()).collect();
        k.sort();
        k
    })
}

/// Live2 ev1212-sketch-line-starts-on-line-middle, -line-from-circle-centre, -arc-ends-on-line-endpoints: a line started
/// on another line's middle is MIDPOINT + PERPENDICULAR to it; on a circle's centre, COINCIDENT; a 3 point arc on both
/// ends of a line, two COINCIDENTs (shared points here). (A start a few px from a line's end: scene line_strokes_after_a_line_match_live2_takes.)
#[gpui::test]
fn shapes_started_on_sketch_points_take_live_constraints(cx: &mut TestAppContext) {
    type Case = (&'static str, Tool, Vec<(f64, f64)>, &'static str, Vec<(f64, f64)>, Vec<&'static str>);
    let line_first = vec![(10., 5.), (30., 5.)];
    let cases: Vec<Case> = vec![
        ("middle", Tool::Line, line_first.clone(), "l", vec![(20., 5.), (20., 15.)], vec!["HORIZONTAL", "MIDPOINT", "PERPENDICULAR"]),
        ("centre", Tool::Circle, vec![(20., 15.), (25., 15.)], "l", vec![(20., 15.), (35., 15.)], vec!["COINCIDENT", "HORIZONTAL"]),
        // (The third point well off the semicircle and the middle at this zoom, as live's (20,12) at 3.6 px/mm; the ends shared are
        // live's 2 COINCIDENT.)
        ("arc", Tool::Line, line_first, "a", vec![(10., 5.), (30., 5.), (20., 25.)], vec!["HORIZONTAL"]),
    ];
    for (name, first, pts, key, then, want) in cases {
        let (window, view) = sketch_with(cx, &format!("starts-{name}"), first);
        for (x, y) in pts {
            let p = sk(cx, &view, x, y);
            click(cx, window, &view, p);
        }
        keys(cx, window, &["escape", key]);
        for (x, y) in then {
            let p = sk(cx, &view, x, y);
            click(cx, window, &view, p);
        }
        assert_eq!(kinds(cx, &view), want, "{name}");
    }
}

/// A chain case: name, clicks, the last click's x offset in px, the constraints expected.
type ChainCase = (&'static str, Vec<(f64, f64)>, f64, Vec<&'static str>);

/// Live2 0d7bf4d745 ev1213-sketch-chain-*: inside one Line chain no point aligns with an earlier one: (10,5), (30,5),
/// (30,20), then (10,20) over the first point or 1 px off it: only the segments' own 2 HORIZONTAL + 1 VERTICAL (the
/// 2 COINCIDENT are shared points here); a slanted last segment ending over the first point: 1 HORIZONTAL; (10,5),
/// (20,15), (30,5): no HORIZONTAL, the second segment PERPENDICULAR. Each undo takes the last segment only.
#[gpui::test]
fn a_line_chain_takes_no_point_alignment_within_it(cx: &mut TestAppContext) {
    let cases: [ChainCase; 7] = [
        ("over", vec![(10., 5.), (30., 5.), (30., 20.), (10., 20.)], 0.0, vec!["HORIZONTAL", "HORIZONTAL", "VERTICAL"]),
        // Live2 e6ca3bf75b ev1213-sketch-chain-third-point-at-first-x, -fourth-point-at-second-x-no-right-angles (the
        // right angle as drawn; the last point at y 0 level with the origin), -fourth-point-at-second-y (both turns
        // snap square).
        ("third-at-first-x", vec![(10., 5.), (25., 15.), (10., 25.)], 0.0, vec![]),
        ("fourth-at-second-x", vec![(10., 5.), (20., 20.), (35., 10.), (20., 0.)], 0.0, vec!["HORIZONTAL", "PERPENDICULAR"]),
        ("fourth-at-second-y", vec![(10., 10.), (20., 20.), (30., 12.), (40., 20.)], 0.0, vec!["PERPENDICULAR", "PERPENDICULAR"]),
        ("1px", vec![(10., 5.), (30., 5.), (30., 20.), (10., 20.)], 1.0, vec!["HORIZONTAL", "HORIZONTAL", "VERTICAL"]),
        ("slanted", vec![(10., 5.), (30., 5.), (20., 20.), (10., 25.)], 0.0, vec!["HORIZONTAL"]),
        ("level", vec![(10., 5.), (20., 15.), (30., 5.)], 0.0, vec!["PERPENDICULAR"]),
    ];
    for (name, pts, nudge, want) in cases {
        let (window, view) = sketch_with(cx, &format!("chain-{name}"), Tool::Line);
        let last = pts.len() - 1;
        for (i, (x, y)) in pts.into_iter().enumerate() {
            let p = sk(cx, &view, x, y);
            click(cx, window, &view, if i == last { (p.0 + nudge, p.1) } else { p });
        }
        assert_eq!(kinds(cx, &view), want, "{name}");
        let segs = last;
        keys(cx, window, &["escape", "secondary-z"]);
        assert_eq!(state(cx, &view), (Tool::Select, segs - 1, 0), "{name}: undo takes the last segment only");
    }
}

/// Live2 0d7bf4d745 ev1213-sketch-chain-closes-on-first-point: (10,5), (30,5), (30,20), back on (10,5): the triangle
/// closes on 3 shared points (live's 3 COINCIDENT), HORIZONTAL, VERTICAL; the tool stays on and the next click adds
/// nothing; Escape, then undo takes the closing segment only and redo brings it back.
#[gpui::test]
fn a_chain_closed_on_its_first_point_keeps_the_tool(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "chain-closes", Tool::Line);
    for (x, y) in [(10., 5.), (30., 5.), (30., 20.), (10., 5.)] {
        let p = sk(cx, &view, x, y);
        click(cx, window, &view, p);
    }
    let points = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch_data(cx).expect("sketch data").sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Point).count());
    assert_eq!(state(cx, &view), (Tool::Line, 3, 0), "closed, the tool on");
    assert_eq!(points(cx), 3, "the corners shared");
    assert_eq!(kinds(cx, &view), ["HORIZONTAL", "VERTICAL"]);
    let p = sk(cx, &view, 20., 30.);
    click(cx, window, &view, p);
    assert_eq!(state(cx, &view), (Tool::Line, 3, 0), "the next click adds nothing");
    keys(cx, window, &["escape", "secondary-z"]);
    assert_eq!(state(cx, &view), (Tool::Select, 2, 0), "undo takes the closing segment only");
    redo(cx, window, &view);
    assert_eq!(state(cx, &view).1, 3, "redo brings it back");
}
