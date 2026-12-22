//! Undo / Redo as live batch 25 (hist25-*, behaviours.md "Depth batch 25"): in dialogs, on the rollback bar, after a
//! restore or a workspace switch.

use super::*;

fn block_fillet(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<PartStudioView>) {
    started(cx, name, "block-fillet")
}

/// The ui-parity start `start`, focused, its model shown.
fn started(cx: &mut TestAppContext, name: &str, start: &str) -> (AnyWindowHandle, Entity<PartStudioView>) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, name, Some(starts[start].clone()));
    cx.update_window(window, |_, w, cx| {
        w.activate_window();
        let focus = view.read(cx).focus.clone();
        w.focus(&focus, cx);
    })
    .unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    (window, view)
}

fn feature(cx: &mut TestAppContext, view: &Entity<PartStudioView>, name: &str) -> noshape_model::reference::FeatureId {
    cx.update(|cx| view.read(cx).studio(cx).and_then(|s| s.features.iter().find(|f| f.name == name).map(|f| f.id))).expect(name)
}

fn depth(cx: &mut TestAppContext, view: &Entity<PartStudioView>) -> String {
    cx.update(|cx| {
        let s = view.read(cx).studio(cx).expect("the studio");
        let f = s.features.iter().find(|f| f.name == "Extrude 1").expect("Extrude 1");
        format!("{:?}", f.params.get("depth"))
    })
}

/// Extrude 1's Depth set to `text` and committed.
fn commit_depth(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>, text: &str) {
    let ex = feature(cx, view, "Extrude 1");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(ex, w, cx))).unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).expect("Extrude 1's dialog");
    cx.update(|cx| dialog.update(cx, |d, cx| d.set_value("depth", noshape_model::ParamValue::Expr(noshape_units::ExprValue::new(text)), cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
}

/// Live2 ev1212 pattern edits (count 3→5→3, a flip twice, Symmetric on then off): ✓ on an edit changed and changed back
/// is an undo step; ✓ with nothing changed is none.
#[gpui::test]
fn an_edit_changed_and_changed_back_is_an_undo_step(cx: &mut TestAppContext) {
    let (window, view) = block_fillet(cx, "hist-changed-back");
    let ex = feature(cx, &view, "Extrude 1");
    let stored = cx.update(|cx| view.read(cx).studio(cx).and_then(|s| s.feature(ex).and_then(|f| f.params.get("depth").cloned()))).expect("Depth");
    let before = cx.update(|cx| view.read(cx).undo_redo_state(cx));
    let edit = |cx: &mut TestAppContext, values: &[noshape_model::ParamValue]| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(ex, w, cx))).unwrap();
        draw(cx, window);
        let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).expect("Extrude 1's dialog");
        for value in values {
            cx.update(|cx| dialog.update(cx, |d, cx| d.set_value("depth", value.clone(), cx)));
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        }
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
        cx.update(|cx| view.read(cx).undo_redo_state(cx))
    };
    assert_eq!(edit(cx, &[]), before, "✓ with no change");
    let other = noshape_model::ParamValue::Expr(noshape_units::ExprValue::new("20 mm"));
    assert_eq!(edit(cx, &[other, stored.clone()]), (true, false), "20 mm and back, ✓");
    let now = cx.update(|cx| view.read(cx).studio(cx).and_then(|s| s.feature(ex).and_then(|f| f.params.get("depth").cloned())));
    assert_eq!(now, Some(stored), "the Depth as stored");
    // Its undo turns Redo on: a step of its own.
    cx.update_window(window, |_, w, cx| w.dispatch_action(Box::new(crate::actions::Undo), cx)).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(cx.update(|cx| view.read(cx).undo_redo_state(cx)), (before.0, true), "undone");
}

/// Live hist25-dlg-undo-button-state: with Fillet 1's edit dialog open and nothing changed, the toolbar's Undo and Redo
/// are off and Undo does nothing (the committed Depth edit stays); after ✗ Undo is on again.
#[gpui::test]
fn an_edit_dialog_with_no_change_turns_undo_and_redo_off(cx: &mut TestAppContext) {
    let (window, view) = block_fillet(cx, "hist-dlg-undo-off");
    commit_depth(cx, window, &view, "20 mm");
    let committed = depth(cx, &view);
    assert_eq!(cx.update(|cx| view.read(cx).undo_redo_state(cx)), (true, false), "the Depth edit to undo");
    let fillet = feature(cx, &view, "Fillet 1");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(fillet, w, cx))).unwrap();
    draw(cx, window);
    assert_eq!(cx.update(|cx| view.read(cx).undo_redo_state(cx)), (false, false), "both off in the dialog");
    cx.update_window(window, |_, w, cx| w.dispatch_action(Box::new(crate::actions::Undo), cx)).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert!(cx.update(|cx| view.read(cx).edit.is_some()), "the dialog stays");
    assert_eq!(depth(cx, &view), committed, "the Depth edit stays");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
    assert_eq!(cx.update(|cx| view.read(cx).undo_redo_state(cx)), (true, false), "on again after ✗");
}

/// live2 hm1218-vars-a s154: with a dialog open in the Part Studio, an edit made in a Variable Studio's own tab doesn't
/// turn the dialog's Undo on when the Part Studio is back; the Variable Studio's tab can still undo it.
#[gpui::test]
fn an_edit_of_another_tab_leaves_a_dialogs_undo_off(cx: &mut TestAppContext) {
    let (window, view) = block_fillet(cx, "hist-dlg-undo-other-tab");
    let (ps, vs) = cx.update(|cx| {
        let doc = view.read(cx).doc.clone();
        doc.update(cx, |d, cx| {
            let w = noshape_model::variables::VariableDef { name: "w".into(), expr: noshape_units::ExprValue::new("85 mm"), kind: Some(noshape_model::variables::VarKind::Length), description: String::new(), description_expr: false, import: None, other_values: Default::default() };
            let vs = noshape_model::variables::VariableStudio { variables: vec![w], ..Default::default() };
            let ps = d.session.doc.tabs[0].id;
            let mut vs_tab = None;
            d.edit_document_not_undoable("Insert tab", cx, |doc| vs_tab = Some(doc.add_tab("Variable Studio 1", noshape_model::document::TabContent::VariableStudio(vs))));
            (ps, vs_tab.expect("the Variable Studio"))
        })
    });
    commit_depth(cx, window, &view, "20 mm");
    let ex = feature(cx, &view, "Extrude 1");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(ex, w, cx))).unwrap();
    draw(cx, window);
    let doc = cx.update(|cx| view.read(cx).doc.clone());
    cx.update(|cx| doc.update(cx, |d, _| d.session.active_tab = Some(ps)));
    assert_eq!(cx.update(|cx| view.read(cx).undo_redo_state(cx)), (false, false), "the dialog opens with both off");
    cx.update(|cx| {
        doc.update(cx, |d, cx| {
            d.session.active_tab = Some(vs);
            d.edit_tab(vs, "Variable Studio 1 :: Edit #w", cx, |t| {
                if let noshape_model::document::TabContent::VariableStudio(s) = t {
                    s.variables[0].expr = noshape_units::ExprValue::new("90 mm");
                }
            });
            d.session.active_tab = Some(ps);
        })
    });
    draw(cx, window);
    assert_eq!(cx.update(|cx| view.read(cx).undo_redo_state(cx)), (false, false), "the dialog's own history");
    cx.update(|cx| doc.update(cx, |d, _| d.session.active_tab = Some(vs)));
    assert!(cx.update(|cx| doc.read(cx).can_undo()), "the Variable Studio undoes it");
}

/// Live hist25-dlg-undo-field: with Extrude 1's Depth typed 25 mm (Enter, the field keeps the keyboard), mod+z and
/// mod+y change nothing: the field stays 25 mm, the dialog stays open.
#[gpui::test]
fn undo_in_a_focused_dialog_field_leaves_it(cx: &mut TestAppContext) {
    let (window, view) = block_fillet(cx, "hist-dlg-undo-field");
    let ex = feature(cx, &view, "Extrude 1");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(ex, w, cx))).unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).expect("Extrude 1's dialog");
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["2", "5", "enter"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let text = |cx: &mut TestAppContext| cx.update(|cx| dialog.read(cx).input_text("depth", cx).map(|t| t.0));
    assert_eq!(text(cx).as_deref(), Some("25 mm"), "typed");
    keys(cx, window, &["secondary-z"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    keys(cx, window, &["secondary-y"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert!(cx.update(|cx| view.read(cx).edit.is_some()), "the dialog stays");
    assert_eq!(text(cx).as_deref(), Some("25 mm"), "the field stays 25 mm");
}

/// Live ev1212-fillet-edit-radius-zero-undo-redo (qa EV1212-FILLET-DIALOG-UNDO-KEEPS-ERRORED-FIELD): Fillet 1 edited to
/// Radius 0 mm, ✓ refused; mod+z then mod+y leave the dialog as it was (Radius 0 mm in error, Undo and Redo off).
#[gpui::test]
fn undo_leaves_a_refused_value_in_an_edit_dialog(cx: &mut TestAppContext) {
    let (window, view) = block_fillet(cx, "hist-dlg-undo-refused");
    let fillet = feature(cx, &view, "Fillet 1");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(fillet, w, cx))).unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).expect("Fillet 1's dialog");
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("radius", w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["0", "tab"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert!(cx.update(|cx| view.read(cx).edit.is_some()), "✓ refused");
    cx.update_window(window, |_, w, cx| {
        let focus = view.read(cx).focus.clone();
        w.focus(&focus, cx);
    })
    .unwrap();
    let text = |cx: &mut TestAppContext| cx.update(|cx| dialog.read(cx).input_text("radius", cx).map(|t| t.0));
    for key in ["secondary-z", "secondary-y"] {
        keys(cx, window, &[key]);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        assert!(cx.update(|cx| view.read(cx).edit.is_some()), "{key}: the dialog stays");
        assert_eq!(text(cx).as_deref(), Some("0 mm"), "{key}: Radius stays 0 mm");
        assert_eq!(cx.update(|cx| view.read(cx).draft_history_state()), (false, false), "{key}: nothing to undo or redo");
    }
}

/// Live hist25-dlg-undo-pick: in a new Fillet with the back top edge picked, mod+z undoes the pick (Entities to fillet
/// empty, Undo off, Redo on) and the dialog stays.
#[gpui::test]
fn undo_in_a_new_feature_dialog_takes_the_last_pick_back(cx: &mut TestAppContext) {
    let (window, view) = block_fillet(cx, "hist-dlg-undo-pick");
    let edge = cx.update(|cx| view.read(cx).display.bodies[0].edge_refs[0].clone());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    cx.update(|cx| d.update(cx, |d, cx| { d.add_pick(edge.clone(), cx); }));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let picks = |cx: &mut TestAppContext| cx.update(|cx| d.read(cx).active_refs().len());
    assert_eq!((picks(cx), cx.update(|cx| view.read(cx).undo_redo_state(cx))), (1, (true, false)), "(picks, undo/redo) picked");
    keys(cx, window, &["secondary-z"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert!(cx.update(|cx| view.read(cx).edit.is_some()), "the dialog stays");
    assert_eq!((picks(cx), cx.update(|cx| view.read(cx).undo_redo_state(cx))), (0, (false, true)), "(picks, undo/redo) undone");
}

/// Live mc-undo2-1207 (qa mc232-undo-in-dialog s9): a Mate connector's face pick, Owner entity and Attachment filled by
/// its editing logic, is two undo steps: the first takes it all back with Undo still on, the second changes nothing and
/// turns Undo off; redo once changes nothing, twice restores the pick.
#[gpui::test]
fn a_mate_connector_pick_is_two_undo_steps(cx: &mut TestAppContext) {
    let (window, view) = block_fillet(cx, "hist-mc-undo2");
    let face = cx.update(|cx| view.read(cx).display.bodies[0].face_refs[0].clone());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("mateConnector", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    cx.update(|cx| d.update(cx, |d, cx| { d.add_pick(face.clone(), cx); }));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let state = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let f = &d.read(cx).feature;
            let n = |p: &str| match f.params.get(p) { Some(noshape_model::ParamValue::Query(q)) => q.len(), _ => 0 };
            (n("originQuery"), n("ownerPart"), view.read(cx).undo_redo_state(cx))
        })
    };
    assert_eq!(state(cx), (1, 1, (true, false)), "(origin, owner, undo/redo) picked");
    let press = |cx: &mut TestAppContext, key: &str| {
        keys(cx, window, &[key]);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        state(cx)
    };
    assert_eq!(press(cx, "secondary-z"), (0, 0, (true, true)), "first undo");
    assert_eq!(press(cx, "secondary-z"), (0, 0, (false, true)), "second undo");
    assert_eq!(press(cx, "ctrl-y"), (0, 0, (true, true)), "first redo");
    assert_eq!(press(cx, "ctrl-y"), (1, 1, (true, false)), "second redo");
}

/// Live hist25-branch-undo-per-workspace: Extrude 2 (New, a pin standing in the box) edited to Depth 5, wholly inside
/// the box, stays New: std's New → Add is a new feature's only.
#[gpui::test]
fn an_edited_extrude_keeps_its_operation(cx: &mut TestAppContext) {
    let (window, view) = started(cx, "hist-edit-keeps-new", "doc-versions");
    let ex = feature(cx, &view, "Extrude 2");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(ex, w, cx))).unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).expect("Extrude 2's dialog");
    let op = |cx: &mut TestAppContext| cx.update(|cx| format!("{:?}", dialog.read(cx).feature.params.get("operationType")));
    let new = op(cx);
    assert!(new.contains("NEW"), "{new}");
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["5", "enter"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(cx.update(|cx| dialog.read(cx).input_text("depth", cx).map(|t| t.0)).as_deref(), Some("5 mm"), "typed");
    assert_eq!(op(cx), new, "still New");
}

/// Live cp47-copy-paste-sketch s19: Paste sketch leaves the pasted lines selected; Undo takes the sketch away and the
/// selection with it.
#[gpui::test]
fn undoing_a_paste_sketch_drops_its_selected_lines(cx: &mut TestAppContext) {
    let (window, view) = block_fillet(cx, "hist-undo-paste-sketch");
    let sketch = feature(cx, &view, "Sketch 1");
    let count = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).studio(cx).map(|s| s.features.len()));
    let before = count(cx);
    cx.update(|cx| view.update(cx, |v, cx| v.copy_sketch(sketch, cx)));
    let top = Reference::Plane(noshape_model::reference::DatumPlane::Top);
    cx.update(|cx| view.update(cx, |v, cx| v.paste_sketch_onto(top, cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(cx.update(|cx| view.read(cx).selection.len()), 4, "the pasted rectangle's lines");
    cx.update_window(window, |_, w, cx| w.dispatch_action(Box::new(crate::actions::Undo), cx)).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(count(cx), before, "the paste undone");
    assert!(cx.update(|cx| view.read(cx).selection.is_empty()), "nothing selected");
}

/// Live exp377-sketch-dxf s3: a sketch's Export as DXF/DWG opens with its File name focused, all selected.
#[gpui::test]
fn a_sketchs_dxf_export_opens_with_its_file_name_selected(cx: &mut TestAppContext) {
    let (window, view) = block_fillet(cx, "hist-dxf-sketch-name");
    let sketch = feature(cx, &view, "Sketch 1");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_cad_export(crate::part_studio::flat_export::CadSource::Sketch(sketch), w, cx))).unwrap();
    draw(cx, window);
    let file = cx.update(|cx| view.read(cx).ui.cad_export_file.as_ref().and_then(|f| f.upgrade())).expect("the File name");
    let focused = cx.update_window(window, |_, w, cx| file.read(cx).focus_handle(cx).is_focused(w)).unwrap();
    let (range, len) = cx.update(|cx| (file.read(cx).selected_range(), file.read(cx).value().len()));
    assert!(focused && len > 0, "the File name has the keyboard");
    assert_eq!(range, 0..len, "its whole text selected");
}

/// Live2 fields-exp377-face-dxf-3 s3-s7: a face's Export as DXF/DWG opens with the modal itself focused, not the File
/// name; a click on the File name gives it the keyboard, a click on a checkbox ticks it and takes the keyboard back; Esc
/// still closes the modal.
#[gpui::test]
fn a_dxf_export_checkbox_click_takes_the_keyboard_from_the_file_name(cx: &mut TestAppContext) {
    let (window, view) = block_fillet(cx, "hist-dxf-check-focus");
    let face = cx.update(|cx| view.read(cx).display.bodies[0].face_refs[0].clone());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_cad_export(crate::part_studio::flat_export::CadSource::Face(face), w, cx))).unwrap();
    draw(cx, window);
    let file_focused = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| view.read(cx).ui.cad_export_file.as_ref().and_then(|f| f.upgrade()).is_some_and(|f| f.read(cx).focus_handle(cx).is_focused(w))).unwrap()
    };
    assert!(!file_focused(cx), "the modal, not the File name, has the keyboard on opening");
    let shown = cx.update_window(window, |_, w, cx| gpui_kit::component::WindowExt::has_active_dialog(w, cx)).unwrap();
    assert!(shown, "the modal open");
    let file = cx.update(|cx| view.read(cx).ui.cad_export_file.as_ref().and_then(|f| f.upgrade())).expect("the File name");
    cx.update_window(window, |_, w, cx| file.update(cx, |f, cx| f.focus(w, cx))).unwrap();
    draw(cx, window);
    assert!(file_focused(cx), "the File name takes the keyboard");
    let b = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("fx-splines").expect("Export splines as polylines");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(b.center(), Modifiers::default());
    draw(cx, window);
    assert!(!file_focused(cx), "the checkbox took the keyboard");
    keys(cx, window, &["escape"]);
    let shown = cx.update_window(window, |_, w, cx| gpui_kit::component::WindowExt::has_active_dialog(w, cx)).unwrap();
    assert!(!shown, "Esc closes the modal");
}

/// Live2 fields-exp377-face-dxf-3 s7: a click in the DXF export's File name, right of its text, puts the caret at the
/// end (22 of "Part Studio 1 - Part 1"), as the Export dialog's: nothing selected.
#[gpui::test]
fn a_click_in_the_dxf_file_name_places_the_caret(cx: &mut TestAppContext) {
    let (window, view) = block_fillet(cx, "hist-dxf-file-caret");
    let sketch = feature(cx, &view, "Sketch 1");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_cad_export(crate::part_studio::flat_export::CadSource::Sketch(sketch), w, cx))).unwrap();
    draw(cx, window);
    let b = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("fx-file").expect("the File name");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(gpui_kit::point(b.right() - px(8.), b.center().y), Modifiers::default());
    draw(cx, window);
    let file = cx.update(|cx| view.read(cx).ui.cad_export_file.as_ref().and_then(|f| f.upgrade())).expect("the File name");
    let (range, len) = cx.update(|cx| (file.read(cx).selected_range(), file.read(cx).value().len()));
    assert_eq!(range, len..len, "the caret at the end, nothing selected");
}

/// Live2 fields-exp377-face-dxf-3 s19-s23: Esc with Version's list open closes the list, the modal stays.
#[gpui::test]
fn esc_on_the_dxf_export_version_list_keeps_the_modal(cx: &mut TestAppContext) {
    let (window, view) = block_fillet(cx, "hist-dxf-version-esc");
    let sketch = feature(cx, &view, "Sketch 1");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_cad_export(crate::part_studio::flat_export::CadSource::Sketch(sketch), w, cx))).unwrap();
    draw(cx, window);
    let b = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("fx-version").expect("Version");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(b.center(), Modifiers::default());
    draw(cx, window);
    assert!(cx.update(|cx| crate::os_menu::is_open(cx)), "Version's list open");
    keys(cx, window, &["escape"]);
    assert!(!cx.update(|cx| crate::os_menu::is_open(cx)), "Esc closes the list");
    let shown = cx.update_window(window, |_, w, cx| gpui_kit::component::WindowExt::has_active_dialog(w, cx)).unwrap();
    assert!(shown, "the modal stays");
}

/// Live2 fields-exp377-face-dxf-3 s9-s11: Options clicked while Format's list is open only closes the list (Chrome
/// swallows the click); the next click opens Options'.
#[gpui::test]
fn a_click_on_another_dxf_select_with_a_list_open_only_closes_it(cx: &mut TestAppContext) {
    let (window, view) = block_fillet(cx, "hist-dxf-swallow");
    let sketch = feature(cx, &view, "Sketch 1");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_cad_export(crate::part_studio::flat_export::CadSource::Sketch(sketch), w, cx))).unwrap();
    draw(cx, window);
    let click = |cx: &mut TestAppContext, id: &'static str| {
        let b = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id).expect(id);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(b.center(), Modifiers::default());
        draw(cx, window);
    };
    click(cx, "fx-format");
    assert!(cx.update(|cx| crate::os_menu::is_open(cx)), "Format's list open");
    click(cx, "fx-options");
    assert!(!cx.update(|cx| crate::os_menu::is_open(cx)), "the click only closed Format's list");
    click(cx, "fx-options");
    assert!(cx.update(|cx| crate::os_menu::is_open(cx)), "the next click opens Options' list");
}

/// Live fields-exp377-face-dxf-3 s14: a click on the grayed Units unticks "Use workspace units" (no list opens); the
/// next click opens Units' list.
#[gpui::test]
fn a_click_on_the_grayed_dxf_units_unticks_workspace_units(cx: &mut TestAppContext) {
    let (window, view) = block_fillet(cx, "hist-dxf-units-off");
    let sketch = feature(cx, &view, "Sketch 1");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_cad_export(crate::part_studio::flat_export::CadSource::Sketch(sketch), w, cx))).unwrap();
    draw(cx, window);
    let click = |cx: &mut TestAppContext| {
        let b = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("fx-units").expect("fx-units");
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(b.center(), Modifiers::default());
        draw(cx, window);
        cx.update(|cx| crate::os_menu::is_open(cx))
    };
    assert!(!click(cx), "the grayed Units opens no list");
    assert!(click(cx), "Units, now on, opens its list");
}

/// Live var45-ps-use-edit s54: Extrude 1 double-clicked while Sketch 1 is open closes the sketch (as ✓) and opens
/// Extrude 1.
#[gpui::test]
fn editing_another_feature_from_a_sketch_closes_the_sketch(cx: &mut TestAppContext) {
    let (window, view) = block_fillet(cx, "hist-sketch-then-extrude");
    let (sketch, extrude) = (feature(cx, &view, "Sketch 1"), feature(cx, &view, "Extrude 1"));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(sketch, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert!(cx.update(|cx| view.read(cx).sketch.is_some()), "Sketch 1 open");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(extrude, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let open = cx.update(|cx| (view.read(cx).sketch.is_some(), view.read(cx).edit.as_ref().map(|e| e.dialog.read(cx).feature.id)));
    assert_eq!(open, (false, Some(extrude)), "(sketch open, the dialog's feature)");
}

/// A new Fillet on the block's first edge, its dialog.
fn fillet_on_an_edge(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<PartStudioView>, Entity<crate::feature_dialog::FeatureDialog>) {
    let (window, view) = block_fillet(cx, name);
    let edge = cx.update(|cx| view.read(cx).display.bodies[0].edge_refs[0].clone());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    cx.update(|cx| d.update(cx, |d, cx| { d.add_pick(edge, cx); }));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    (window, view, d)
}

/// Live fv51-curvature-magnitude s24: Enter on a Magnitude out of its range (2) is no step: Undo stays as it was.
#[gpui::test]
fn an_out_of_range_value_entered_is_no_undo_step(cx: &mut TestAppContext) {
    use noshape_model::params::ParamValue;
    let (window, view, d) = fillet_on_an_edge(cx, "hist-range-no-step");
    cx.update(|cx| d.update(cx, |d, cx| d.set_value("crossSection", ParamValue::Enum("CURVATURE".into()), cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let steps = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.history.undo.len()));
    let before = steps(cx);
    cx.update_window(window, |_, w, cx| d.update(cx, |d, cx| d.focus_field_selected("magnitude", w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["2", "enter"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(cx.update(|cx| d.read(cx).range_error()), Some("magnitude"), "2 is out of Magnitude's range");
    assert_eq!(steps(cx), before, "no undo step");
}

/// Live fv51-focus-g, -h (s17, s20): Measurement Width → Radius brings up "› ☑ Allow edge overflow", folded: its empty
/// Edges to keep becomes the active field unseen, so none reads active and the keyboard stays put; Radius → Width hides
/// it and Entities to fillet takes the activation and the keyboard.
#[gpui::test]
fn a_field_in_a_folded_group_is_active_unseen(cx: &mut TestAppContext) {
    use noshape_model::params::ParamValue;
    let (window, view, d) = fillet_on_an_edge(cx, "hist-folded-no-focus");
    let pick = |cx: &mut TestAppContext, v: &str| {
        // The Measurement dropdown clicked takes the keyboard from the field.
        let select = cx.update(|cx| d.read(cx).select("blendControlType")).expect("Measurement");
        cx.update_window(window, |_, w, cx| {
            let h = select.update(cx, |s, cx| s.focus_handle(cx));
            w.focus(&h, cx);
        })
        .unwrap();
        cx.update(|cx| d.update(cx, |d, cx| d.set_value("blendControlType", ParamValue::Enum(v.into()), cx)));
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        draw(cx, window);
        let state = cx.update_window(window, |_, w, cx| d.read(cx).ui_state(w, cx)).unwrap();
        let active: Vec<String> = state["fields"].as_array().into_iter().flatten().filter(|f| f["active"] == true).filter_map(|f| f["label"].as_str().map(str::to_string)).collect();
        let focus = cx.update_window(window, |_, w, cx| d.read(cx).ui_focus(w, cx)).unwrap().and_then(|f| f["label"].as_str().map(str::to_string));
        (cx.update(|cx| d.read(cx).active_query.clone()), active, focus)
    };
    pick(cx, "WIDTH");
    let (query, active, focus) = pick(cx, "RADIUS");
    assert_eq!((query.as_deref(), active.len()), (Some("keepEdges"), 0), "Width -> Radius");
    assert_ne!(focus.as_deref(), Some("Edges to keep"), "Width -> Radius");
    let (query, active, focus) = pick(cx, "WIDTH");
    assert_eq!((query.as_deref(), active, focus.as_deref()), (Some("entities"), vec!["Entities to fillet".to_string()], Some("Entities to fillet")), "Radius -> Width");
}

/// Live2 ev1212-fillet-edit-edge-overflow-off-then-on s24-28: "› ☑ Allow edge overflow" unticked and ticked again stays
/// folded: Edges to keep isn't shown and the keyboard stays on the checkbox.
#[gpui::test]
fn a_folded_group_ticked_again_stays_folded(cx: &mut TestAppContext) {
    let (window, view, d) = fillet_on_an_edge(cx, "hist-folded-retick");
    let click = |cx: &mut TestAppContext| {
        let cb = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("cbl-allowEdgeOverflow").expect("Allow edge overflow");
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(cb.center(), gpui_kit::Modifiers::default());
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        draw(cx, window);
        let state = cx.update_window(window, |_, w, cx| d.read(cx).ui_state(w, cx)).unwrap();
        let labels: Vec<String> = state["fields"].as_array().into_iter().flatten().filter_map(|f| f["label"].as_str().map(str::to_string)).collect();
        let focus = cx.update_window(window, |_, w, cx| d.read(cx).ui_focus(w, cx)).unwrap().and_then(|f| f["label"].as_str().map(str::to_string));
        (cx.update(|cx| d.read(cx).feature.params.bool("allowEdgeOverflow")), labels.contains(&"Edges to keep".to_string()), focus)
    };
    draw(cx, window);
    assert_eq!(click(cx), (false, false, Some("Allow edge overflow".to_string())), "unticked");
    assert_eq!(click(cx), (true, false, Some("Allow edge overflow".to_string())), "ticked again, still folded");
}

/// Live fv51-variable-point-on-edge s17: Add point on edge makes the new point's Edge active and gives it the keyboard.
#[gpui::test]
fn add_point_on_edge_focuses_the_new_edge_field(cx: &mut TestAppContext) {
    use noshape_model::params::ParamValue;
    let (window, view, d) = fillet_on_an_edge(cx, "hist-add-point-focus");
    cx.update(|cx| d.update(cx, |d, cx| d.set_value("isVariable", ParamValue::Bool(true), cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let add = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("add-pointOnEdgeSettings").expect("Add point on edge");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(add.center(), gpui_kit::Modifiers::default());
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let focus = cx.update_window(window, |_, w, cx| d.read(cx).ui_focus(w, cx)).unwrap();
    assert_eq!(focus.as_ref().and_then(|f| f["label"].as_str()), Some("Edge"), "{focus:?}");
}
