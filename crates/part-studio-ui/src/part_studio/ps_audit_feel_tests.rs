//! Part Studio feel specs from live's behaviours.md that no other test covered (docs/parity/ps-feel-audit.md): one test
//! per spec, acted out on a fresh Part Studio.

use super::*;

/// Two blocks and a Loft with nothing picked (it fails): Origin, the three planes and five features.
fn blocks_and_a_failing_loft(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<PartStudioView>) {
    let rect = |n: u32, x: f64| serde_json::json!({ "type": "newSketch", "name": format!("Sketch {n}"), "plane": "Top", "shapes": [{ "corner_rectangle": [[x, 0.0], [x + 20.0, 20.0]] }] });
    let extrude = |n: u32| serde_json::json!({ "type": "extrude", "name": format!("Extrude {n}"), "params": { "entities": [format!("Sketch {n} region 0")], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } });
    let loft = serde_json::json!({ "type": "loft", "name": "Loft 1", "params": {} });
    let doc = serde_json::json!({ "units": "mm", "features": [rect(1, 0.0), extrude(1), rect(2, 40.0), extrude(2), loft] });
    let (window, view) = part_studio_from(cx, name, Some(doc));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 2);
    draw(cx, window);
    (window, view)
}

fn has(cx: &mut TestAppContext, window: AnyWindowHandle, sel: &str) -> bool {
    draw(cx, window);
    gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(Box::leak(sel.to_string().into_boxed_str())).is_some()
}

/// Live 10-27 (spec: psui part-studio.md 6.10 / 6.11): a filter keeps the features whose name or type holds the text
/// (case-insensitive), the title reads "Features (M of N)", and the red error icon goes while the filter is on, though a
/// feature still fails; an incomplete command (":type") filters nothing; clearing the box brings it all back.
#[gpui::test]
fn the_feature_filter_counts_in_the_title_and_hides_the_error_icon(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "the_feature_filter_counts_in_the_title_and_hides_the_error_icon", crate::theme::set_dark) {
        return;
    }
    let (window, view) = blocks_and_a_failing_loft(cx, "audit-filter");
    let state = |cx: &mut TestAppContext, q: &str| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.set_filter(q, w, cx))).unwrap();
        let title = ["Features …", "Features (9)", "Features (2 of 9)", "Features (0 of 9)", "Features (1 of 9)"].into_iter().find(|t| has(cx, window, &format!("features-title {t}")));
        let rows: Vec<&str> = ["Sketch 1", "Extrude 1", "Extrude 2", "Loft 1"].into_iter().filter(|r| has(cx, window, &format!("feature:{r}"))).collect();
        (title, has(cx, window, "feature-errors"), rows.join(", "))
    };
    let got = [
        ("", state(cx, "")),
        ("EXTRU", state(cx, "EXTRU")),
        (":type extrude", state(cx, ":type extrude")),
        ("xyz", state(cx, "xyz")),
        ("loft", state(cx, "loft")),
        (":type", state(cx, ":type")),
        ("cleared", state(cx, "")),
    ];
    // The count is cut where the title has no room for it.
    let all = if noshape_ui::floating() { "Features (9)" } else { "Features …" };
    let want = [
        (Some(all), true, "Sketch 1, Extrude 1, Extrude 2, Loft 1"),
        (Some("Features (2 of 9)"), false, "Extrude 1, Extrude 2"),
        (Some("Features (2 of 9)"), false, "Extrude 1, Extrude 2"),
        (Some("Features (0 of 9)"), false, ""),
        (Some("Features (1 of 9)"), false, "Loft 1"),
        (Some(all), true, "Sketch 1, Extrude 1, Extrude 2, Loft 1"),
        (Some(all), true, "Sketch 1, Extrude 1, Extrude 2, Loft 1"),
    ];
    let wrong: Vec<String> = got.iter().zip(want).filter(|((_, g), w)| (g.0, g.1, g.2.as_str()) != *w).map(|((q, g), w)| format!("{q:?}: {g:?}, want {w:?}")).collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert!(click_on(cx, window, "feature-errors"));
    let rows: Vec<&str> = ["Sketch 1", "Extrude 1", "Extrude 2", "Loft 1"].into_iter().filter(|r| has(cx, window, &format!("feature:{r}"))).collect();
    assert_eq!(rows, ["Loft 1"], "a click on the icon leaves the failing feature");
}

fn dialog_state(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>) -> (Option<String>, Option<String>) {
    draw(cx, window);
    let s = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    let d = &s["dialog"];
    (d["ok"].as_str().map(str::to_string), d["titleState"].as_str().map(str::to_string))
}

fn click_on(cx: &mut TestAppContext, window: AnyWindowHandle, sel: &'static str) -> bool {
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let Some(b) = vcx.debug_bounds(sel) else { return false };
    vcx.simulate_click(b.center(), Modifiers::default());
    draw(cx, window);
    true
}

/// Live 10-28 (requests 1574, 1575): a new Fillet's ✓ is disabled only until something is picked; with the field
/// emptied again by its chip's × the title is red once more but the ✓ stays enabled, and a click on it commits a failing
/// "Fillet 1".
#[gpui::test]
fn a_fillets_ok_is_off_until_a_pick_and_stays_on_after_the_chip_goes(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "audit-ok-state");
    let edge = cx.update(|cx| {
        let v = view.read(cx);
        let b = &v.context.as_ref().expect("the part").bodies[0];
        Reference::Edge((*b.edges[0]).clone())
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    let opened = dialog_state(cx, window, &view);
    cx.update(|cx| d.update(cx, |d, cx| { d.add_pick(edge, cx); }));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let picked = dialog_state(cx, window, &view);
    assert!(click_on(cx, window, "chipx-entities-0"), "no × on the chip");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let emptied = dialog_state(cx, window, &view);
    let s = |a: &str, b: &str| (Some(a.to_string()), Some(b.to_string()));
    assert_eq!([opened, picked, emptied], [s("disabled", "error"), s("enabled", "ok"), s("enabled", "error")], "(✓, title): opened, one pick, its chip removed");
    assert!(click_on(cx, window, "dialog-ok"), "no ✓");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let failing = cx.update(|cx| {
        let v = view.read(cx);
        v.edit.is_none() && v.studio(cx).expect("the studio").features.iter().find(|f| f.name == "Fillet 1").is_some_and(|f| v.display.feature_state(f.id).is_some_and(|s| s.shown_status() == noshape_model::display::FeatureStatus::Error))
    });
    assert!(failing, "✓ commits a failing Fillet 1");
}

/// Live (psb 10-21 e): a feature dialog's ✓ and ✕ have no tooltip.
#[gpui::test]
fn a_dialogs_ok_and_cancel_have_no_tooltip(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "audit-ok-tip");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let tip = |cx: &mut TestAppContext, sel: &'static str| {
        draw(cx, window);
        let b = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(sel).unwrap_or_else(|| panic!("no {sel}"));
        crate::ui_script::clear_tooltip();
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseMoveEvent { position: b.center(), pressed_button: None, modifiers: Modifiers::default() });
        for _ in 0..150 {
            cx.executor().advance_clock(std::time::Duration::from_millis(10));
            draw(cx, window);
        }
        crate::ui_script::shown_tooltip()
    };
    assert_eq!((tip(cx, "dialog-ok"), tip(cx, "dialog-cancel")), (None, None), "(✓, ✕) tooltips");
}

/// Live tip296-delete-face (c): a dialog checkbox shows its label as a tooltip, over the label and its box.
#[gpui::test]
fn a_dialog_checkbox_shows_its_label_as_a_tooltip(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "audit-checkbox-tip");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let label = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("cbl-symmetric").expect("Symmetric's label");
    let tip = |cx: &mut TestAppContext, at: gpui_kit::Point<gpui_kit::Pixels>| {
        crate::ui_script::clear_tooltip();
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() });
        for _ in 0..41 {
            cx.executor().advance_clock(std::time::Duration::from_millis(10));
            draw(cx, window);
        }
        crate::ui_script::shown_tooltip()
    };
    let on_label = tip(cx, label.center());
    let away = tip(cx, gpui_kit::point(px(5.), px(5.)));
    let on_box = tip(cx, gpui_kit::point(label.origin.x - px(8.), label.center().y));
    assert_eq!((on_label.as_deref(), on_box.as_deref()), (Some("Symmetric"), Some("Symmetric")), "(label, box) tooltips after 410 ms; between them {away:?}");
}

/// Live 11-03 (request 1910): an edge selected off its midpoint carries into a new Fillet's "Entities to fillet" (still
/// lit, as its pick); selected at its midpoint (an implicit point: Fillet takes no points) the Fillet opens empty and
/// nothing stays lit.
#[gpui::test]
fn a_preselected_edge_carries_into_fillet_its_midpoint_does_not(cx: &mut TestAppContext) {
    let mut got = Vec::new();
    for mid in [false, true] {
        let (window, view, _, _) = block_part(cx, if mid { "audit-presel-mid" } else { "audit-presel-edge" });
        let edge = cx.update(|cx| {
            let v = view.read(cx);
            let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part");
            b.edge_refs.iter().find(|e| v.edge_midpoint(e).is_some()).expect("an edge with ends").clone()
        });
        let pick = if mid { Reference::Implicit { on: Box::new(edge.clone()), inference: noshape_model::reference::Inference::Midpoint } } else { edge.clone() };
        view.update(cx, |v, _| v.selection = vec![pick]);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
        let lit = cx.update(|cx| d.read(cx).active_refs().contains(&edge));
        got.push((picks(cx, &d, "entities") == [edge.clone()], lit));
    }
    assert_eq!(got, [(true, true), (false, false)], "(edge in Entities to fillet, edge still lit): edge picked off its midpoint, at it");
}

/// Live2 hover-dialog-1209 / fillet580-preselect-recheck: a face, an edge and a vertex preselected, Fillet's Entities to
/// fillet keeps the face and the edge (the vertex drops), Extrude's Faces and sketch regions only the face.
#[gpui::test]
fn fillet_keeps_preselected_faces_and_edges_extrude_faces(cx: &mut TestAppContext) {
    let mut wrong = Vec::new();
    for tool in ["fillet", "extrude"] {
        let (window, view, _, _) = block_part(cx, &format!("presel-mixed-{tool}"));
        let (face, edge, vertex) = cx.update(|cx| {
            let v = view.read(cx);
            let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part");
            let edge = b.edge_refs.iter().find(|e| v.edge_midpoint(e).is_some()).expect("an edge with ends").clone();
            (b.face_refs[0].clone(), edge, b.vertex_refs[0].clone())
        });
        view.update(cx, |v, _| v.selection = vec![face.clone(), edge.clone(), vertex.clone()]);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature(tool, w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
        let want = if tool == "fillet" { vec![face.clone(), edge.clone()] } else { vec![face.clone()] };
        let got = picks(cx, &d, "entities");
        if got != want {
            wrong.push(format!("{tool}: {got:?}, want {want:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live dr549-presel-face / sh549-presel-two-faces: a preselected face goes into Draft's Neutral plane (Entities to
/// draft stays empty, the face no longer lit); two go into Shell's Faces to remove and stay lit as its picks.
#[gpui::test]
fn preselected_faces_fill_drafts_neutral_plane_and_shells_faces_to_remove(cx: &mut TestAppContext) {
    let mut got = Vec::new();
    for (feature, n) in [("draft", 1), ("shell", 2)] {
        let (window, view, _, _) = block_part(cx, &format!("audit-presel-{feature}"));
        let faces = cx.update(|cx| {
            let v = view.read(cx);
            let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part");
            b.face_refs[..n].to_vec()
        });
        view.update(cx, |v, _| v.selection = faces.clone());
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature(feature, w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
        let lit = cx.update(|cx| faces.iter().filter(|f| d.read(cx).active_refs().contains(f)).count());
        got.push(match feature {
            "draft" => (picks(cx, &d, "neutralPlane") == faces && picks(cx, &d, "draftFaces").is_empty(), lit == 0),
            _ => (picks(cx, &d, "entities") == faces, lit == 2),
        });
    }
    assert_eq!(got, [(true, true), (true, true)], "(fields as live, lit as live): Draft, Shell");
}

/// Live cs62-preselect: a vertex selected before Constrained surface opens it as the Vertices' one entry, ✓ enabled
/// (a preselection is an edit) while the field is still red.
#[gpui::test]
fn a_preselected_vertex_fills_constrained_surface_vertices(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "audit-presel-vertex");
    let vertex = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part");
        b.vertex_refs.first().expect("a vertex").clone()
    });
    view.update(cx, |v, _| v.selection = vec![vertex.clone()]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("constrainedSurface", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    let entries: Vec<Vec<Reference>> = cx.update(|cx| d.read(cx).feature.params.array("vertices").iter().map(|e| e.query("vertex").to_vec()).collect());
    assert_eq!(entries, [vec![vertex]], "Vertices' entries");
    assert_eq!(dialog_state(cx, window, &view).0.as_deref(), Some("enabled"), "✓");
}

/// Live ft63-preselect: Part 1 selected before Frame trim leaves its Frame groups empty (an array of groups takes no
/// preselection; one of single vertices does, above).
#[gpui::test]
fn a_preselected_part_stays_out_of_frame_trims_groups(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "audit-presel-frame-trim");
    let part = cx.update(|cx| {
        let b = view.read(cx).display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part");
        Reference::Body(b.id.clone())
    });
    view.update(cx, |v, _| v.selection = vec![part]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("frameTrim", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    let groups = cx.update(|cx| d.read(cx).feature.params.array("frameGroups").iter().map(|e| e.query("frames").len()).sum::<usize>());
    assert_eq!(groups, 0, "parts in Frame groups");
}

/// Live drag16-ps-transform-x-arrow: a face selected, Transform (whose fields take no faces) opens with the face's part
/// in "Entities to transform or copy"; Fillet still takes an edge itself.
#[gpui::test]
fn a_selected_face_preselects_its_part_in_transform(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "audit-presel-transform");
    let (face, part) = cx.update(|cx| {
        let b = view.read(cx).display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part");
        (b.face_refs[0].clone(), Reference::Body(b.id.clone()))
    });
    view.update(cx, |v, _| v.selection = vec![face.clone()]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("transform", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    assert_eq!(picks(cx, &d, "entities"), [part], "Entities to transform or copy: the face's part");
}

/// Live feat20-linear-preselect: a face selected, Linear pattern opens with the face's part in Entities to pattern
/// (the first field, which takes parts), not the face in Direction.
#[gpui::test]
fn a_selected_face_preselects_its_part_before_a_later_field(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "audit-presel-linear");
    let (face, part) = cx.update(|cx| {
        let b = view.read(cx).display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part");
        (b.face_refs[0].clone(), Reference::Body(b.id.clone()))
    });
    view.update(cx, |v, _| v.selection = vec![face]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("linearPattern", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    assert_eq!((picks(cx, &d, "entities"), picks(cx, &d, "directionOne")), (vec![part], vec![]), "Entities to pattern, Direction");
}

/// Live 10-26 (psui m-0*): a Mirror's picked part is lit (outlined, its Parts row selected) only while "Entities to mirror" is the active field; with Mirror
/// plane active it isn't, and back in Entities it is again.
#[gpui::test]
fn a_mirrors_part_is_lit_only_while_its_field_is_active(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "audit-active-picks");
    let part = cx.update(|cx| Reference::Body(view.read(cx).display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part").id.clone()));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("mirror", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    let first = active(cx, &d).unwrap_or_default();
    cx.update(|cx| d.update(cx, |d, cx| { d.add_pick(part.clone(), cx); }));
    let lit = |cx: &mut TestAppContext| {
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        draw(cx, window);
        cx.update(|cx| d.read(cx).active_refs().contains(&part))
    };
    let mut got = vec![(first.clone(), lit(cx))];
    for field in ["mirrorPlane", first.as_str()] {
        // As a click on the field: its tab stop takes the keyboard, which makes it the active field.
        let h = cx.update(|cx| d.read(cx).tab_stop_handle(&format!("q:{field}"))).unwrap_or_else(|| panic!("no tab stop for {field}"));
        cx.update_window(window, |_, w, cx| w.focus(&h, cx)).unwrap();
        let l = lit(cx);
        got.push((active(cx, &d).unwrap_or_default(), l));
    }
    assert_eq!(got, [(first.clone(), true), ("mirrorPlane".to_string(), false), (first, true)], "(active field, part lit)");
}

/// Live 10-27 (PANEL-BLEED): Shift+D or Shift+C over an open feature dialog, new or edited, opens the analysis panel
/// beside it and leaves the dialog as it is; the first Esc closes only the panel, the second cancels the dialog.
#[gpui::test]
fn an_analysis_key_over_a_feature_dialog_keeps_it_and_esc_closes_the_panel_first(cx: &mut TestAppContext) {
    let mut got = Vec::new();
    for key in ["shift-d", "shift-c"] {
        let (window, view, _, _) = block_part(cx, &format!("audit-panel-bleed-{key}"));
        let count = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).studio(cx).expect("the studio").features.len());
        let before = count(cx);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("revolve", w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        let open = |cx: &mut TestAppContext| {
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            draw(cx, window);
            cx.update(|cx| (view.read(cx).edit.is_some(), view.read(cx).ui.analysis_tool.is_some()))
        };
        keys(cx, window, &[key]);
        let after_key = open(cx);
        keys(cx, window, &["escape"]);
        let after_esc = open(cx);
        keys(cx, window, &["escape"]);
        let after_esc2 = open(cx);
        got.push((key, after_key, after_esc, after_esc2, count(cx) == before));
    }
    let want = |k| (k, (true, true), (true, false), (false, false), true);
    assert_eq!(got, [want("shift-d"), want("shift-c")], "(key, (dialog, panel) after the key, one Esc, two, the feature list unchanged)");
}

/// Live 10-27 (spec: psui part-studio.md 8.8 / 8.10): the empty-space menu leads with the mode that's on: "Exit isolate",
/// "Exit make transparent", the section view's "Turn off section view" after Show all, and a feature dialog's "Confirm
/// <feature>" and "Cancel".
#[gpui::test]
fn the_empty_space_menu_leads_with_the_active_mode(cx: &mut TestAppContext) {
    let mut wrong = Vec::new();
    let cases: [(&str, &[&str], &[&str]); 5] = [
        ("nothing", &[], &["Show all", "Select", "Zoom to fit", "Isometric"]),
        ("isolate", &["shift-i"], &["Exit isolate", "Show all", "Select", "Zoom to fit", "Isometric"]),
        ("transparent", &["shift-t"], &["Exit make transparent", "Show all", "Select", "Zoom to fit", "Isometric"]),
        ("section", &["shift-x"], &["Show all", "Turn off section view", "Zoom to fit", "Isometric"]),
        ("extrude", &["shift-e"], &["Confirm Extrude 2", "Cancel", "Show all", "Curve/surface analysis…", "Select", "Zoom to fit", "Isometric"]),
    ];
    for (name, keys_in, want) in cases {
        let (window, view, _, _) = block_part(cx, &format!("audit-mode-menu-{name}"));
        let part = cx.update(|cx| Reference::Body(view.read(cx).display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part").id.clone()));
        // Live hid the sketch as its Extrude does; isolate and transparent act on the selected part.
        cx.update(|cx| view.update(cx, |v, _| v.selection = if keys_in.is_empty() || name == "section" || name == "extrude" { vec![] } else { vec![part.clone()] }));
        keys(cx, window, keys_in);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        cx.update(|cx| view.update(cx, |v, _| v.selection.clear()));
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_context_menu(None, gpui_kit::point(px(600.), px(400.)), w, cx))).unwrap();
        draw(cx, window);
        let labels: Vec<String> = cx.update(|cx| view.read(cx).context_menu.as_ref().map(|(_, m, _)| m.read(cx).labels()).unwrap_or_default()).into_iter().filter(|l| !l.starts_with('—')).collect();
        if labels != want {
            wrong.push(format!("{name}: {labels:?}, live {want:?}"));
        }
        if cx.update(|cx| crate::os_menu::is_open(cx)) {
            keys(cx, window, &["escape"]);
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Live ev1213-extrude-region-picked-mod-click-it s31, ev1213-bool-union-cylinder-mod-click-picked-part2 s67: in a
/// feature dialog the active field's picks are a selection: the menu offers Clear selection (live fillet-edge-menu-confirm,
/// nothing picked: none), and it empties the field.
#[gpui::test]
fn a_dialogs_picks_offer_clear_selection(cx: &mut TestAppContext) {
    let (window, view, top, _) = block_part(cx, "audit-dialog-clear-selection");
    cx.update(|cx| view.update(cx, |v, _| v.selection.clear()));
    keys(cx, window, &["shift-e"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_some());
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    let menu = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_context_menu(None, gpui_kit::point(px(600.), px(400.)), w, cx))).unwrap();
        draw(cx, window);
        let has = cx.update(|cx| view.read(cx).context_menu.as_ref().is_some_and(|(_, m, _)| m.read(cx).labels().iter().any(|l| l == "Clear selection")));
        if cx.update(|cx| crate::os_menu::is_open(cx)) {
            keys(cx, window, &["escape"]);
        }
        has
    };
    let before = menu(cx);
    cx.update(|cx| d.update(cx, |d, cx| { d.add_pick(top.clone(), cx); }));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let picked = menu(cx);
    let still_open = cx.update(|cx| view.read(cx).edit.is_some());
    cx.update(|cx| view.update(cx, |v, cx| v.clear_selection_from_menu(cx)));
    let left = cx.update(|cx| d.read(cx).active_refs().len());
    assert_eq!((before, picked, still_open, left), (false, true, true, 0), "(Clear selection with nothing picked, with the face picked, dialog open after the menu, picks left after it)");
}

/// Live 10-26 (psui loft entries): a Loft profile's › opens the item under its row and makes its own field the active
/// one; a second item opens too (more than one stays open); its ⌄ closes it again.
#[gpui::test]
fn a_loft_profiles_expander_opens_its_field_as_the_active_one(cx: &mut TestAppContext) {
    // (The second profile on Front: the entries' expanders don't need the Loft to succeed.)
    let doc = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[-10, -10], [10, 10]] }] },
        { "type": "newSketch", "name": "Sketch 2", "plane": "Front", "shapes": [{ "circle": [[0, 30], [10, 30]] }] }
    ] });
    let (window, view) = part_studio_from(cx, "audit-loft-expander", Some(doc));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.sketches.len() == 2);
    let regions: Vec<Reference> = cx.update(|cx| view.read(cx).display.sketches.iter().filter_map(|s| s.regions.first().map(|r| Reference::SketchRegion { sketch: s.feature, key: r.key.clone() })).collect());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("loft", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    for r in regions {
        cx.update(|cx| d.update(cx, |d, cx| { d.add_pick(r, cx); }));
    }
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let profiles = cx.update(|cx| d.read(cx).feature.params.array("sheetProfilesArray").len());
    let mut got = Vec::new();
    for sel in ["dqe-sheetProfilesArray-0", "dqe-sheetProfilesArray-1", "dqe-sheetProfilesArray-0"] {
        assert!(click_on(cx, window, Box::leak(sel.to_string().into_boxed_str())), "no {sel}");
        got.push((active(cx, &d), cx.update(|cx| d.read(cx).open_items_len())));
    }
    let item = |k: usize| Some(format!("sheetProfilesArray.{k}.sheetProfileEntities"));
    assert_eq!((profiles, got), (2, vec![(item(0), 1), (item(1), 2), (item(1), 1)]), "(profiles, (active field, items open) after › on 1, › on 2, ⌄ on 1)");
}

/// Live ahc68-bnd-u s16, s22: with a U profile's edges apart, U profiles, the open entry's own list and its edges are in
/// error, and no other entry's; with one edge a profile all are ok.
#[gpui::test]
fn a_profile_of_edges_that_do_not_join_marks_its_own_list(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "audit-bsurf-apart", Some(starts["block"].clone()));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    // The block's edges along X: none touches another.
    let along_x: Vec<Reference> = cx.update(|cx| {
        let b = view.read(cx).display.bodies[0].clone();
        let along = |pl: &[[f32; 3]]| matches!((pl.first(), pl.last()), (Some(a), Some(z)) if (a[0] - z[0]).abs() > 1e-3 && (a[1] - z[1]).abs() < 1e-6 && (a[2] - z[2]).abs() < 1e-6);
        b.edge_refs.iter().zip(&b.mesh.edges).filter(|(_, pl)| along(pl.as_slice())).map(|(r, _)| r.clone()).collect()
    });
    assert_eq!(along_x.len(), 4);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("boundarySurface", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    for r in &along_x[..2] {
        cx.update(|cx| d.update(cx, |d, cx| { d.add_pick(r.clone(), cx); }));
    }
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    for sel in ["dqe-uProfilesArray-0", "dqe-uProfilesArray-1"] {
        assert!(click_on(cx, window, sel), "no {sel}");
    }
    let states = |cx: &mut TestAppContext| {
        let fields = cx.update_window(window, |_, w, cx| d.read(cx).ui_state(w, cx)["fields"].clone()).unwrap();
        let of = |label: &str| fields.as_array().unwrap().iter().filter(|f| f["label"] == label).map(|f| f["state"].as_str().unwrap_or_default().to_string()).collect::<Vec<_>>();
        let red: Vec<bool> = cx.update(|cx| (0..2).map(|k| d.read(cx).entry_failing(&format!("uProfilesArray.{k}.uProfileEntities"), &along_x[k])).collect());
        (of("U profiles"), of("Edges, curves and sketches"), red)
    };
    let list = |s: &[&str]| s.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(states(cx), (list(&["ok"]), list(&["ok", "ok"]), vec![false, false]), "one edge a profile");
    let apart = noshape_model::params::ParamValue::Query(vec![along_x[0].clone(), along_x[2].clone()]);
    cx.update(|cx| d.update(cx, |d, cx| d.set_value("uProfilesArray.0.uProfileEntities", apart, cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !d.read(cx).faulty.is_empty());
    draw(cx, window);
    assert_eq!(states(cx), (list(&["error"]), list(&["error", "ok"]), vec![true, false]), "two edges apart in the first");
}

/// Live ahc68-loft-profiles / ahc68-bnd-below (request array-heading-click-1201): a click on a collapsed array's heading
/// opens its first entry with the array active, the next one makes that entry's field active; a click on another
/// entry's title opens it, the array active again. The recorder then reads the array as a selection of the titles, an
/// open entry's chips after its title, and the open entries' fields after it.
#[gpui::test]
fn a_collapsed_array_heading_click_opens_its_first_entry(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "a_collapsed_array_heading_click_opens_its_first_entry", crate::theme::set_dark) {
        return;
    }
    let doc = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[-10, -10], [10, 10]] }] },
        { "type": "newSketch", "name": "Sketch 2", "plane": "Front", "shapes": [{ "circle": [[0, 30], [10, 30]] }] }
    ] });
    let (window, view) = part_studio_from(cx, "audit-loft-heading", Some(doc));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.sketches.len() == 2);
    let regions: Vec<Reference> = cx.update(|cx| view.read(cx).display.sketches.iter().filter_map(|s| s.regions.first().map(|r| Reference::SketchRegion { sketch: s.feature, key: r.key.clone() })).collect());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("loft", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    for r in regions {
        cx.update(|cx| d.update(cx, |d, cx| { d.add_pick(r, cx); }));
    }
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    // Live ahc68-bnd-below s16, -loft-below s16: the titles 31 px apart; the second entry reaches 80 px down the box.
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let mut top = |sel: &'static str| f32::from(vcx.debug_bounds(sel).unwrap_or_else(|| panic!("no {sel}")).center().y);
    let (title, first, second) = (top("qh-sheetProfilesArray"), top("dqt-sheetProfilesArray-0"), top("dqt-sheetProfilesArray-1"));
    let apart = if noshape_ui::floating() { 45.0 } else { 31.0 };
    assert_eq!((second - first, (first - title).round()), (apart, 30.0), "the entries under the title");
    let mut got = Vec::new();
    for sel in ["qh-sheetProfilesArray", "qh-sheetProfilesArray", "dqt-sheetProfilesArray-1"] {
        assert!(click_on(cx, window, sel), "no {sel}");
        got.push((active(cx, &d), cx.update(|cx| d.read(cx).open_items_len())));
    }
    let arr = Some("sheetProfilesArray".to_string());
    assert_eq!(got, vec![(arr.clone(), 1), (Some("sheetProfilesArray.0.sheetProfileEntities".into()), 1), (arr, 2)], "(active field, entries open) after the heading, the heading, the second title");
    let fields = cx.update_window(window, |_, w, cx| d.read(cx).ui_state(w, cx)["fields"].clone()).unwrap();
    let kinds: Vec<(String, String)> = fields.as_array().into_iter().flatten().take(3).map(|f| (f["label"].as_str().unwrap_or("").into(), f["kind"].as_str().unwrap_or("").into())).collect();
    let pair = |l: &str, k: &str| (l.to_string(), k.to_string());
    assert_eq!(kinds, vec![pair("Profiles", "query"), pair("Faces and sketch regions", "query"), pair("Faces and sketch regions", "query")], "{fields:#}");
    assert_eq!(fields[0]["items"].as_array().map(Vec::len), Some(4), "both titles, each open entry's chip: {fields:#}");
}

/// Live 10-28 (request 1562): with Sketch 1, the Top plane and the part hidden, the empty-space menu's Show all brings
/// back all three; Show all parts (from the same setup) brings back only the part.
#[gpui::test]
fn show_all_shows_sketches_planes_and_parts_show_all_parts_only_the_parts(cx: &mut TestAppContext) {
    let mut got = Vec::new();
    for item in ["Show all", "Show all parts"] {
        let (window, view, _, _) = block_part(cx, &format!("audit-show-all-{}", item.len()));
        let refs = cx.update(|cx| {
            let d = &view.read(cx).display;
            let sketch = Reference::Feature(d.sketches.iter().find(|s| s.name == "Sketch 1").expect("Sketch 1").feature);
            let top = d.planes.iter().find(|p| p.name == "Top").expect("Top").reference.clone();
            let part = Reference::Body(d.bodies.first().expect("the part").id.clone());
            vec![sketch, top, part]
        });
        cx.update(|cx| view.update(cx, |v, cx| v.set_visibility(&refs, true, cx)));
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.first().is_some_and(|b| b.hidden));
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_context_menu(None, gpui_kit::point(px(600.), px(400.)), w, cx))).unwrap();
        let sel: &'static str = Box::leak(format!("menu:{item}").into_boxed_str());
        assert!(click_on(cx, window, sel), "no {item} row");
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.first().is_some_and(|b| !b.hidden));
        draw(cx, window);
        let shown = cx.update(|cx| {
            let v = view.read(cx);
            let d = &v.display;
            let sketch = d.sketches.iter().find(|s| s.name == "Sketch 1").is_some_and(|s| !s.hidden) && v.opts.show_sketches;
            let top = d.planes.iter().find(|p| p.name == "Top").is_some_and(|p| !p.hidden) && v.opts.show_planes;
            let part = d.bodies.first().is_some_and(|b| !b.hidden);
            (sketch, top, part)
        });
        got.push((item, shown));
    }
    assert_eq!(got, vec![("Show all", (true, true, true)), ("Show all parts", (false, false, true))], "(Sketch 1, Top, Part 1) shown after each");
}

/// Live 10-27 (MENU-TRUNCATE, request 1509): with Extrude 1 renamed "Linear pattern with a very long name 1", an
/// edge menu is at most 250 px wide and the rows naming it (Edit, Show dependencies of, Delete) stay one 22 px line,
/// cut with "…", never wrapped.
#[gpui::test]
fn a_long_feature_name_keeps_its_menu_250_px_wide_with_one_line_rows(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "a_long_feature_name_keeps_its_menu_250_px_wide_with_one_line_rows", crate::theme::set_dark) {
        return;
    }
    let long = "Linear pattern with a very long name 1";
    let doc = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0.0, 0.0], [20.0, 20.0]] }] },
        { "type": "extrude", "name": long, "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } },
    ] });
    let (window, view) = part_studio_from(cx, "audit-menu-truncate", Some(doc));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 1);
    draw(cx, window);
    let edge = cx.update(|cx| view.read(cx).display.bodies.first().and_then(|b| b.edge_refs.first().cloned())).expect("an edge of the part");
    let target = noshape_scene::builder::PickTarget { reference: edge, kind: noshape_scene::builder::PickKind::Edge, anchor: None };
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_context_menu(Some(target), gpui_kit::point(px(600.), px(400.)), w, cx))).unwrap();
    draw(cx, window);
    let labels = cx.update(|cx| view.read(cx).context_menu.as_ref().map(|(_, m, _)| m.read(cx).labels()).unwrap_or_default());
    let naming: Vec<&String> = labels.iter().filter(|l| l.contains(long)).collect();
    assert!(naming.len() >= 3, "rows naming the feature: {labels:?}");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    // (label, row width, row height): the rows fill the menu less its 1 px borders (live 248 in 250).
    let rows: Vec<(String, f32, f32)> = naming.iter().map(|l| {
        let b = vcx.debug_bounds(Box::leak(format!("menu:{l}").into_boxed_str()));
        ((*l).clone(), b.map_or(0., |b| f32::from(b.size.width)), b.map_or(0., |b| f32::from(b.size.height)))
    }).collect();
    let (widest, line) = if noshape_ui::floating() { (352., 32.) } else { (248., 22.) };
    assert!(rows.iter().all(|(_, w, h)| *w > 0. && *w <= widest + 0.5 && (*h - line).abs() < 0.5), "rows {rows:?}, at most {widest} wide (live 248 in a menu of 250), {line} high (one line)");
}

/// Live 2212 (11-07): the view cube's Camera menu has no greyed row, Previous view included, in a freshly opened Part
/// Studio (no view change yet) and with a part selected.
#[gpui::test]
fn the_camera_menu_greys_no_row_not_even_previous_view_at_a_start(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "audit-camera-menu");
    let part = cx.update(|cx| Reference::Body(view.read(cx).display.bodies.first().expect("the part").id.clone()));
    let mut wrong = Vec::new();
    for (case, selection) in [("at a start", vec![]), ("a part selected", vec![part])] {
        cx.update(|cx| view.update(cx, |v, _| v.selection = selection));
        assert!(click_on(cx, window, "camera-menu"), "no camera menu button");
        let state = cx.update(|cx| crate::os_menu::ui_state(cx)).expect("the camera menu open");
        let rows: Vec<String> = serde_json::from_value(state["rows"].clone()).unwrap_or_default();
        let flags: Vec<bool> = serde_json::from_value(state["disabled"].clone()).unwrap_or_default();
        let greyed: Vec<&String> = rows.iter().zip(&flags).filter(|(_, d)| **d).map(|(r, _)| r).collect();
        if !rows.iter().any(|r| r == "Previous view") || !greyed.is_empty() {
            wrong.push(format!("{case}: greyed {greyed:?} of {rows:?}"));
        }
        keys(cx, window, &["escape"]);
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Live2 hm1218-transp-c: with Make transparent open, a click on the view cube's menu opens it and leaves the part
/// transparent; one Esc closes both, and the part is opaque again.
#[gpui::test]
fn one_escape_closes_the_camera_menu_and_make_transparent(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "camera-menu-transparent");
    let part = cx.update(|cx| Reference::Body(view.read(cx).display.bodies.first().expect("the part").id.clone()));
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.selection = vec![part];
            v.isolate(crate::part_studio::behaviors::IsolateMode::Transparent, w, cx);
        })
    })
    .unwrap();
    assert!(click_on(cx, window, "camera-menu"), "no camera menu button");
    let open = |cx: &mut TestAppContext| cx.update(|cx| (crate::os_menu::ui_state(cx).is_some(), view.read(cx).ui.isolate.is_some()));
    assert_eq!(open(cx), (true, true), "(the camera menu, Make transparent) after the click");
    keys(cx, window, &["escape"]);
    assert_eq!(open(cx), (false, false), "(the camera menu, Make transparent) after one Esc");
}

/// Live 10-27 (PANEL-BLEED follow-up): over a new Revolve at its default place, Shift+D's Dihedral panel opens at the
/// same top-left corner and width (220), 226 high (empty), shorter than the dialog, so the Revolve's bottom rows stay visible.
#[gpui::test]
fn the_analysis_panel_opens_on_the_feature_dialogs_corner(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "the_analysis_panel_opens_on_the_feature_dialogs_corner", crate::theme::set_dark) {
        return;
    }
    let (window, view, _, _) = block_part(cx, "audit-panel-corner");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("revolve", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    keys(cx, window, &["shift-d"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let dialog = vcx.debug_bounds("feature-dialog").expect("the Revolve dialog");
    let panel = vcx.debug_bounds("analysis-tool").expect("the Dihedral panel");
    let corner = |b: Bounds<gpui_kit::Pixels>| (f32::from(b.origin.x).round(), f32::from(b.origin.y).round());
    assert_eq!(corner(panel), corner(dialog), "(x, y) of the panel and the dialog");
    if !noshape_ui::floating() {
        assert_eq!(panel.size.width, dialog.size.width, "as wide as the dialog");
        assert_eq!((f32::from(panel.size.width).round(), f32::from(panel.size.height).round()), (220., 226.), "the empty Dihedral panel's size");
    }
}

/// Live 10-21 (ui, "Input behaviour outside feature dialogs"): Zebra's Stripe count takes a bare integer only ("20"
/// stays "20"; "1 in", "1+1" and "abc" are invalid); Draft analysis's Minimum draft angle appends its unit ("5" ->
/// "5 deg", "1+1" -> "(1+1) deg"), keeps another unit as typed ("0.1 rad") and marks "abc" invalid.
#[gpui::test]
fn analysis_panel_number_fields_commit_as_live(cx: &mut TestAppContext) {
    use crate::part_studio::analysis_tools::ToolKind;
    let (window, view, _, _) = block_part(cx, "audit-panel-fields");
    let commit = |cx: &mut TestAppContext, field: &Entity<crate::quantity_field::QuantityInput>, text: &str| {
        cx.update_window(window, |_, w, cx| {
            field.update(cx, |q, cx| {
                q.state().update(cx, |s, cx| s.set_value(text.to_string(), w, cx));
                q.commit_now(w, cx);
            })
        })
        .unwrap();
        cx.update(|cx| (field.read(cx).text().to_string(), field.read(cx).value().is_some()))
    };
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.toggle_analysis_tool(ToolKind::Zebra, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let stripes = cx.update(|cx| view.read(cx).ui.analysis_tool.as_ref().and_then(|t| t.inputs().first().cloned())).expect("Stripe count");
    let mut got = Vec::new();
    for text in ["20", "1 in", "1+1", "abc"] {
        got.push(("Stripe count", text, commit(cx, &stripes, text)));
    }
    keys(cx, window, &["escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_draft(w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let angle = cx.update(|cx| view.read(cx).ui.draft.as_ref().map(|d| d.angle_input().clone())).expect("Minimum draft angle");
    for text in ["5", "0.1 rad", "1+1", "abc"] {
        got.push(("Minimum draft angle", text, commit(cx, &angle, text)));
    }
    let s = |t: &str| t.to_string();
    let want = vec![
        ("Stripe count", "20", (s("20"), true)),
        ("Stripe count", "1 in", (s("1 in"), false)),
        ("Stripe count", "1+1", (s("1+1"), false)),
        ("Stripe count", "abc", (s("abc"), false)),
        ("Minimum draft angle", "5", (s("5 deg"), true)),
        ("Minimum draft angle", "0.1 rad", (s("0.1 rad"), true)),
        ("Minimum draft angle", "1+1", (s("(1+1) deg"), true)),
        ("Minimum draft angle", "abc", (s("abc"), false)),
    ];
    assert_eq!(got, want, "(field, typed, (text after Enter, valid))");
}

/// Live 10-21 (ui, "Panels vs feature dialogs at the top-left"): Isolate is a mode panel, it stays open under a new
/// Sketch's dialog and after its cancel; Mass properties and Named views are tool panels, starting the sketch closes them
/// and they don't come back after the cancel.
#[gpui::test]
fn a_new_sketch_keeps_the_isolate_panel_and_closes_tool_panels(cx: &mut TestAppContext) {
    let mut got = Vec::new();
    for panel in ["Isolate", "Mass properties", "Named views"] {
        let (window, view, _, _) = block_part(cx, &format!("audit-panels-{}", panel.len()));
        let part = cx.update(|cx| Reference::Body(view.read(cx).display.bodies.first().expect("the part").id.clone()));
        cx.update(|cx| view.update(cx, |v, _| v.selection = vec![part.clone()]));
        match panel {
            "Isolate" => keys(cx, window, &["shift-i"]),
            "Mass properties" => cx.update(|cx| view.update(cx, |v, cx| v.open_mass(cx))),
            _ => cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_named_views(w, cx))).unwrap(),
        }
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        let open = |cx: &mut TestAppContext| {
            draw(cx, window);
            cx.update(|cx| {
                let v = view.read(cx);
                match panel {
                    "Isolate" => v.ui.isolate.is_some(),
                    "Mass properties" => v.show_mass,
                    _ => v.named_views.is_some(),
                }
            })
        };
        let before = open(cx);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            v.selection.clear();
            v.start_feature("sketch", w, cx);
        }))
        .unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        let sketching = open(cx);
        cx.update(|cx| view.update(cx, |v, cx| v.sketch_cancel(cx)));
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).sketch.is_none());
        got.push((panel, before, sketching, open(cx)));
    }
    assert_eq!(got, [("Isolate", true, true, true), ("Mass properties", true, false, false), ("Named views", true, false, false)], "(panel, open before, during the new sketch, after its cancel)");
}

// A dialog checkbox row (live 10-27 p1dlg-checkbox-label-widths): the label starts 20 px in from the dialog's left
// edge (x 266 against Entities to fillet's list at 250..462 of a 246..466 dialog), a group header's (after its 20 px
// expander column) 20 px further, and a label too long for the row (Derived's "Preserve active sheet metal models",
// 209 px of text) is cut at 174 px: up to 26 px short of the dialog's right edge.
#[gpui::test]
fn checkbox_labels_start_20_px_in_and_cut_at_174_px(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "checkbox_labels_start_20_px_in_and_cut_at_174_px", crate::theme::set_dark) {
        return;
    }
    let (window, view, _, _) = block_part(cx, "audit-cb-labels");
    let mut got = Vec::new();
    for (feature, rows) in [
        ("fillet", &[("Tangent propagation", "cbl-tangentPropagation"), ("Partial fillet", "cbl-isPartial"), ("Allow edge overflow", "cbl-allowEdgeOverflow"), ("Smooth fillet corners", "cbl-smoothCorners")][..]),
        ("importDerived", &[("Preserve active sheet metal models", "cbl-preserveActiveSheetMetal")][..]),
    ] {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature(feature, w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        draw(cx, window);
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let dialog = vcx.debug_bounds("feature-dialog").map(|b| f32::from(b.left())).expect("the dialog");
        for &(name, sel) in rows {
            let b = vcx.debug_bounds(sel).unwrap_or_else(|| panic!("{name} not drawn"));
            let half = |x: f32| (x * 2.).round() / 2.;
            let width = (feature == "importDerived").then(|| half(f32::from(b.size.width)));
            got.push((name, half(f32::from(b.left()) - dialog), width));
        }
        keys(cx, window, &["escape"]);
        wait_until(cx, window, |cx| view.read(cx).edit.is_none());
    }
    // (New: a switch ends the row, so every label starts at the dialog's edge.)
    let (label, nested, cut) = if noshape_ui::floating() { (16., 16., 204.) } else { (20., 40., 174.) };
    let want = [
        ("Tangent propagation", label, None),
        ("Partial fillet", nested, None),
        ("Allow edge overflow", nested, None),
        ("Smooth fillet corners", nested, None),
        ("Preserve active sheet metal models", label, Some(cut)),
    ];
    assert_eq!(got, want, "(label, px in from the dialog's left, the cut label's width)");
}

/// Live tg65-basic / tg65-edge (qa TAG-PROFILE-FACE): Tag's Sketch profile takes whole sketches (std tag.fs: a
/// FeatureList); a click on a region of Sketch 1, or on one of its lines, puts "Sketch 1" in it and the Tag is OK.
#[gpui::test]
fn a_tags_sketch_profile_takes_the_sketch_of_a_clicked_region_or_line(cx: &mut TestAppContext) {
    let doc = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [60, 40]] }] }
    ] });
    let mut got = Vec::new();
    for (i, kind) in [noshape_scene::builder::PickKind::SketchRegion, noshape_scene::builder::PickKind::SketchCurve].into_iter().enumerate() {
        let (window, view) = part_studio_from(cx, &format!("audit-tag-region-{i}"), Some(doc.clone()));
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.sketches.len() == 1);
        let (sketch, target) = cx.update(|cx| {
            let s = &view.read(cx).display.sketches[0];
            let r = match kind {
                noshape_scene::builder::PickKind::SketchRegion => Reference::SketchRegion { sketch: s.feature, key: s.regions[0].key.clone() },
                _ => Reference::SketchEntity { sketch: s.feature, entity: s.curves[0].entity },
            };
            (s.feature, r)
        });
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("tag", w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
        cx.update(|cx| view.update(cx, |v, cx| v.pick(noshape_scene::builder::PickTarget { reference: target, kind, anchor: None }, cx)));
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        let picked = cx.update(|cx| d.read(cx).feature.params.query("sketch").to_vec());
        let state = cx.update_window(window, |_, w, cx| d.read(cx).ui_state(w, cx)).unwrap();
        got.push((picked == vec![Reference::Sketch(sketch)], state["fields"][1]["items"].clone(), state["titleState"].clone()));
    }
    let want = (true, serde_json::json!(["Sketch 1"]), serde_json::json!("ok"));
    assert_eq!(got, vec![want.clone(), want], "(the sketch picked, Sketch profile's chips, title state) for a region, a line");
}

/// Live tg110-align-point s9 (qa TAG-PROFILE-VERTEX-CLICK): with Sketch 1 in Tag's Sketch profile, a click on its corner
/// (60, 40, 0) stands for the sketch too and toggles it off: the field empty, Tag 1 red.
#[gpui::test]
fn a_tags_sketch_profile_toggles_its_sketch_off_on_a_corner_click(cx: &mut TestAppContext) {
    use noshape_scene::builder::{PickKind, PickTarget};
    let doc = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [60, 40]] }] }
    ] });
    let (window, view) = part_studio_from(cx, "audit-tag-corner", Some(doc));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.sketches.len() == 1);
    let (sketch, region, corner) = cx.update(|cx| {
        let s = &view.read(cx).display.sketches[0];
        let p = s.points.iter().find(|p| (p.position[0] - 60.0e-3).abs() < 1e-6 && (p.position[1] - 40.0e-3).abs() < 1e-6).expect("the corner");
        (s.feature, Reference::SketchRegion { sketch: s.feature, key: s.regions[0].key.clone() }, Reference::SketchEntity { sketch: s.feature, entity: p.entity })
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("tag", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    cx.update(|cx| view.update(cx, |v, cx| v.pick(PickTarget { reference: region, kind: PickKind::SketchRegion, anchor: None }, cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(cx.update(|cx| d.read(cx).feature.params.query("sketch").to_vec()), vec![Reference::Sketch(sketch)]);
    let kinds = cx.update(|cx| view.read(cx).pick_kinds(cx)).unwrap_or_default();
    assert!(kinds.contains(&PickKind::SketchPoint), "a corner is pickable: {kinds:?}");
    cx.update(|cx| view.update(cx, |v, cx| v.pick(PickTarget { reference: corner, kind: PickKind::SketchPoint, anchor: None }, cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let picked = cx.update(|cx| d.read(cx).feature.params.query("sketch").to_vec());
    let state = cx.update_window(window, |_, w, cx| d.read(cx).ui_state(w, cx)).unwrap();
    assert_eq!((picked, state["fields"][1]["items"].clone()), (vec![], serde_json::json!([])), "the corner toggles Sketch 1 off");
}

/// Live tg219-presel-part s5: Part 1 selected, then Tag opening on Form (the last purpose): the selection is cleared and
/// Part to add stays empty.
#[gpui::test]
fn a_form_tag_takes_no_preselection(cx: &mut TestAppContext) {
    let doc = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } }
    ] });
    let (window, view) = part_studio_from(cx, "audit-tag-form-presel", Some(doc));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 1);
    cx.update(|cx| view.update(cx, |v, _| {
        let form = std::collections::BTreeMap::from([("tagPurpose".to_string(), noshape_model::ParamValue::Enum("FORM".into()))]);
        v.ui.remembered.insert("tag".into(), std::collections::BTreeMap::from([(String::new(), form)]));
        v.selection = vec![Reference::Body(v.display.bodies[0].id.clone())];
    }));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("tag", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    let (purpose, part, selected) = cx.update(|cx| {
        let f = &d.read(cx).feature;
        (f.params.is("tagPurpose", "FORM"), f.params.query("positivePart").to_vec(), view.read(cx).selection.len())
    });
    assert_eq!((purpose, part, selected), (true, vec![], 0), "(Form, Part to add, selected)");
}

/// Live tg219-switch-purpose s14: a Form Tag with Part 1 in Part to add, switched to Frame (Sketch profile active) and
/// back to Form, has Part to add active again, filled as it is, not the empty Part to remove after it.
#[gpui::test]
fn a_tag_back_on_form_has_part_to_add_active(cx: &mut TestAppContext) {
    let doc = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } }
    ] });
    let (window, view) = part_studio_from(cx, "audit-tag-back-on-form", Some(doc));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 1);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("tag", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    let part = cx.update(|cx| Reference::Body(view.read(cx).display.bodies[0].id.clone()));
    let purpose = |cx: &mut TestAppContext, p: &str| cx.update(|cx| d.update(cx, |d, cx| d.set_value("tagPurpose", noshape_model::ParamValue::Enum(p.into()), cx)));
    purpose(cx, "FORM");
    cx.update(|cx| d.update(cx, |d, cx| d.set_value("positivePart", noshape_model::ParamValue::Query(vec![part]), cx)));
    purpose(cx, "FRAME");
    let on_frame = cx.update(|cx| d.read(cx).active_field().map(str::to_owned));
    purpose(cx, "FORM");
    let on_form = cx.update(|cx| d.read(cx).active_field().map(str::to_owned));
    assert_eq!((on_frame, on_form), (Some("sketch".to_owned()), Some("positivePart".to_owned())), "(active on Frame, back on Form)");
    // Part 1 kept through Frame lights Extrude 1 as well as the Tag (live s14), as a part the Tag opened with.
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let extrude = cx.update(|cx| view.read(cx).display.bodies[0].id.feature);
    assert!(cx.update(|cx| view.read(cx).related_features(cx).contains(&extrude)), "Extrude 1 lit back on Form");
}

/// Live tg110-form-add s10 (qa TAG-EDITED-ROW-RELATED): a Form Tag whose part lies away from the origin warns "Form
/// origin mate connector is outside…" with that field empty, and the Tag 1 row is lit as related; a Form Tag around the
/// origin (no warning) lights it too, by its Part to add (live tg166-form-part).
#[gpui::test]
fn a_form_tags_origin_warning_lights_its_own_row(cx: &mut TestAppContext) {
    let mut got = Vec::new();
    for (i, x) in [70, 0].into_iter().enumerate() {
        let doc = serde_json::json!({ "units": "mm", "features": [
            { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "circle": [[x, 10], [x + 15, 10]] }] },
            { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } }
        ] });
        let (window, view) = part_studio_from(cx, &format!("audit-tag-form-{i}"), Some(doc));
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 1);
        let part = cx.update(|cx| Reference::Body(view.read(cx).display.bodies[0].id.clone()));
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("tag", w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
        cx.update(|cx| d.update(cx, |d, cx| d.set_value("tagPurpose", noshape_model::ParamValue::Enum("FORM".into()), cx)));
        cx.update(|cx| d.update(cx, |d, cx| d.set_value("positivePart", noshape_model::ParamValue::Query(vec![part.clone()]), cx)));
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && if i == 0 { d.read(cx).status.is_some() } else { view.read(cx).ui.preview_before.is_some() });
        let id = cx.update(|cx| d.read(cx).feature.id);
        got.push(cx.update(|cx| (d.read(cx).status.as_ref().map(|s| s.0), view.read(cx).related_features(cx).contains(&id))));
    }
    assert_eq!(got, vec![(Some(noshape_model::display::FeatureStatus::Warning), true), (None, true)], "(the Tag's status, its row related) for a part away from the origin, one round it");
}

/// Live tg216-form-mc s14-s16: a Form Tag's row is lit with its origin field active and empty, and unlit once a mate
/// connector on a part's vertex is picked into it.
#[gpui::test]
fn a_form_tags_row_unlit_once_its_origin_mate_connector_is_picked(cx: &mut TestAppContext) {
    let doc = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } }
    ] });
    let (window, view) = part_studio_from(cx, "audit-tag-form-mc", Some(doc));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 1);
    let (part, vertex) = cx.update(|cx| {
        let b = &view.read(cx).display.bodies[0];
        (Reference::Body(b.id.clone()), b.vertex_refs[0].clone())
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("tag", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    cx.update(|cx| d.update(cx, |d, cx| d.set_value("tagPurpose", noshape_model::ParamValue::Enum("FORM".into()), cx)));
    cx.update(|cx| d.update(cx, |d, cx| d.set_value("positivePart", noshape_model::ParamValue::Query(vec![part]), cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update(|cx| d.update(cx, |d, _| d.user_focus_query("cSysMateConnector")));
    let id = cx.update(|cx| d.read(cx).feature.id);
    let empty = cx.update(|cx| view.read(cx).related_features(cx).contains(&id));
    let mc = Reference::Implicit { on: Box::new(vertex), inference: noshape_model::reference::Inference::Vertex };
    cx.update(|cx| d.update(cx, |d, cx| d.set_value("cSysMateConnector", noshape_model::ParamValue::Query(vec![mc]), cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let picked = cx.update(|cx| (d.read(cx).active_field().map(str::to_string), view.read(cx).related_features(cx).contains(&id)));
    assert_eq!((empty, picked), (true, (Some("cSysMateConnector".to_string()), false)), "Tag 1 lit with the field empty; the field active and Tag 1 unlit once picked");
}

/// Live tg110-form-add-flat s16: a Form Tag's Sketch for flat view takes any number of sketches (std: a FeatureList
/// with no MaxNumberOfPicks), so Sketch 2 picked keeps it active; Form origin mate connector isn't made active.
#[gpui::test]
fn a_form_tags_flat_view_sketch_stays_active_once_picked(cx: &mut TestAppContext) {
    use noshape_scene::builder::{PickKind, PickTarget};
    let doc = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "circle": [[0, 10], [15, 10]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "corner_rectangle": [[60, 0], [80, 20]] }] }
    ] });
    let (window, view) = part_studio_from(cx, "audit-tag-form-flat", Some(doc));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 1);
    let (part, flat) = cx.update(|cx| {
        let v = view.read(cx);
        let id = v.studio(cx).and_then(|s| s.features.iter().find(|f| f.name == "Sketch 2")).map(|f| f.id).expect("Sketch 2");
        let s = v.display.sketches.iter().find(|s| s.feature == id).expect("Sketch 2 shown");
        (Reference::Body(v.display.bodies[0].id.clone()), (id, Reference::SketchRegion { sketch: id, key: s.regions[0].key.clone() }))
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("tag", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    cx.update(|cx| d.update(cx, |d, cx| d.set_value("tagPurpose", noshape_model::ParamValue::Enum("FORM".into()), cx)));
    cx.update(|cx| d.update(cx, |d, cx| d.set_value("positivePart", noshape_model::ParamValue::Query(vec![part]), cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update(|cx| d.update(cx, |d, _| d.user_focus_query("flatFormSketch")));
    cx.update(|cx| view.update(cx, |v, cx| v.pick(PickTarget { reference: flat.1, kind: PickKind::SketchRegion, anchor: None }, cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let got = cx.update(|cx| (d.read(cx).feature.params.query("flatFormSketch").to_vec(), d.read(cx).active_field().map(str::to_string)));
    assert_eq!(got, (vec![Reference::Sketch(flat.0)], Some("flatFormSketch".to_string())), "Sketch 2 in, the field still active");
}

/// Live2 filled-field-row-1223 (hm1222-fieldrow-tag, -tag2): a Tag's Sketch for flat view holding Sketch 2, clicked
/// while Part to add is active: Sketch 2's row is drawn selected; the pointer away, it is related. Clicked again after
/// another field, it stays selected with the pointer away.
#[gpui::test]
fn a_filled_field_clicked_draws_its_features_row_selected(cx: &mut TestAppContext) {
    let doc = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "circle": [[0, 10], [15, 10]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "corner_rectangle": [[60, 0], [80, 20]] }] }
    ] });
    let (window, view) = part_studio_from(cx, "audit-tag-filled-field", Some(doc));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 1);
    let (part, flat) = cx.update(|cx| {
        let v = view.read(cx);
        let id = v.studio(cx).and_then(|s| s.features.iter().find(|f| f.name == "Sketch 2")).map(|f| f.id).expect("Sketch 2");
        (Reference::Body(v.display.bodies[0].id.clone()), id)
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("tag", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    cx.update(|cx| d.update(cx, |d, cx| {
        d.set_value("tagPurpose", noshape_model::ParamValue::Enum("FORM".into()), cx);
        d.set_value("positivePart", noshape_model::ParamValue::Query(vec![part]), cx);
        d.set_value("flatFormSketch", noshape_model::ParamValue::Query(vec![Reference::Sketch(flat)]), cx);
        d.active_query = Some("positivePart".into());
    }));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let mut got = Vec::new();
    for (field, away) in [("flatFormSketch", false), ("flatFormSketch", true), ("positivePart", false), ("flatFormSketch", false), ("flatFormSketch", true)] {
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let at = vcx.debug_bounds(if field == "positivePart" { "q-positivePart" } else { "q-flatFormSketch" }).expect(field);
        let at = at.origin + gpui_kit::point(at.size.width - px(12.), px(8.));
        if away {
            vcx.simulate_mouse_move(gpui_kit::point(px(900.), px(600.)), None, gpui_kit::Modifiers::default());
        } else {
            vcx.simulate_mouse_move(at, None, gpui_kit::Modifiers::default());
            vcx.simulate_click(at, gpui_kit::Modifiers::default());
        }
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        got.push(cx.update(|cx| (view.read(cx).picked_features(cx).contains(&flat), view.read(cx).related_features(cx).contains(&flat))));
    }
    assert_eq!(got, [(true, false), (false, true), (false, false), (true, false), (true, false)], "Sketch 2's row (selected, related): clicked, away, Part to add, clicked again, away");
}

/// Live tg166-tag-reedit (TAG-FORM-RELATED-ROW): Tag 1 reopened with Part 1 in Part to add relates Extrude 1 and Tag 1;
/// Part 1 taken out relates nothing; picked again it relates Tag 1 only.
#[gpui::test]
fn a_reopened_form_tag_relates_its_parts_creator_till_the_part_is_repicked(cx: &mut TestAppContext) {
    let (window, view) = part_studio_from(cx, "audit-tag-reedit", Some(serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } }
    ] })));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 1);
    let part = cx.update(|cx| Reference::Body(view.read(cx).display.bodies[0].id.clone()));
    let extrude = cx.update(|cx| view.read(cx).display.bodies[0].id.feature);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("tag", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    let tag = cx.update(|cx| d.read(cx).feature.id);
    cx.update(|cx| d.update(cx, |d, cx| d.set_value("tagPurpose", noshape_model::ParamValue::Enum("FORM".into()), cx)));
    cx.update(|cx| d.update(cx, |d, cx| d.set_value("positivePart", noshape_model::ParamValue::Query(vec![part.clone()]), cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(tag, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    let lit = |cx: &mut TestAppContext| cx.update(|cx| { let r = view.read(cx).related_features(cx); (r.contains(&extrude), r.contains(&tag)) });
    let mut got = vec![lit(cx)];
    for q in [vec![], vec![part.clone()]] {
        cx.update(|cx| d.update(cx, |d, cx| d.set_value("positivePart", noshape_model::ParamValue::Query(q), cx)));
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        got.push(lit(cx));
    }
    assert_eq!(got, vec![(true, true), (false, false), (false, true)], "(Extrude 1, Tag 1) related: on open, Part 1 taken out, picked again");
}

/// Live tg166-tag-reedit s42: in the reopened Tag, Part 1 clicked off in the graphics then on again moves the focus on
/// to Part to remove (rule 6's held advance is for fields the dialog opened empty).
#[gpui::test]
fn a_reopened_tags_part_clicked_off_and_on_advances(cx: &mut TestAppContext) {
    let (window, view) = part_studio_from(cx, "audit-tag-repick", Some(serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } }
    ] })));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 1);
    let part = cx.update(|cx| Reference::Body(view.read(cx).display.bodies[0].id.clone()));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("tag", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    let tag = cx.update(|cx| d.read(cx).feature.id);
    cx.update(|cx| d.update(cx, |d, cx| d.set_value("tagPurpose", noshape_model::ParamValue::Enum("FORM".into()), cx)));
    cx.update(|cx| d.update(cx, |d, cx| d.set_value("positivePart", noshape_model::ParamValue::Query(vec![part.clone()]), cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
    // The keyboard left the field with the click, or stayed in it (live tg166-tag-reedit s39).
    for keyboard_left in [false, true] {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(tag, w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
        let mut active = Vec::new();
        for _ in 0..2 {
            cx.update(|cx| d.update(cx, |d, cx| {
                d.keyboard_left = keyboard_left;
                d.add_picks([part.clone()], cx);
            }));
            active.push(cx.update(|cx| d.read(cx).active_query.clone()));
        }
        assert_eq!(active, vec![Some("positivePart".to_string()), Some("negativePart".to_string())], "active field after Part 1 off, on (keyboard left: {keyboard_left})");
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
    }
}

/// Live tg110-frame-face / tg110-align-point (qa TAG-FRAME-PROFILE-FACE): with Tag's Sketch profile active, a sketch's
/// regions and a part's faces are pickable, and a face of Extrude 1 puts "Extrude 1" in the field.
#[gpui::test]
fn a_tags_sketch_profile_takes_the_feature_of_a_clicked_face(cx: &mut TestAppContext) {
    use noshape_scene::builder::{PickKind, PickTarget};
    let doc = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 40]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "20 mm", "operationType": "NEW" } }
    ] });
    let (window, view) = part_studio_from(cx, "audit-tag-face", Some(doc));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 1);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("tag", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let kinds = cx.update(|cx| view.read(cx).pick_kinds(cx)).unwrap_or_default();
    assert!(kinds.contains(&PickKind::SketchRegion) && kinds.contains(&PickKind::Face), "{kinds:?}");
    let (d, face, extrude) = cx.update(|cx| {
        let v = view.read(cx);
        let extrude = v.studio(cx).and_then(|s| s.features.iter().find(|f| f.name == "Extrude 1").map(|f| f.id)).expect("Extrude 1");
        (v.edit.as_ref().expect("the dialog").dialog.clone(), v.display.bodies[0].face_refs[0].clone(), extrude)
    });
    cx.update(|cx| view.update(cx, |v, cx| v.pick(PickTarget { reference: face, kind: PickKind::Face, anchor: None }, cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let picked = cx.update(|cx| d.read(cx).feature.params.query("sketch").to_vec());
    let state = cx.update_window(window, |_, w, cx| d.read(cx).ui_state(w, cx)).unwrap();
    assert_eq!((picked, state["fields"][1]["items"].clone()), (vec![Reference::Feature(extrude)], serde_json::json!(["Extrude 1"])));
}

/// Live cs62-mesh-face (qa CONSTRAINED-SURFACE-MESH-FACE): Constrained surface's Mesh bodies or faces takes meshes
/// only (std's `!AllowMeshGeometry.NO`): a block's face is neither taken nor stands for its part there; a face field
/// without the mesh flag takes it.
#[gpui::test]
fn a_mesh_only_field_leaves_a_blocks_face_out(cx: &mut TestAppContext) {
    use noshape_model::params::QueryFilter;
    let doc = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } }
    ] });
    let (window, view) = part_studio_from(cx, "audit-mesh-only", Some(doc));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    let mesh = QueryFilter::ANY_FACE | QueryFilter::BODY | QueryFilter::MESH_ONLY;
    let got = cx.update(|cx| {
        let v = view.read(cx);
        let face = v.display.bodies[0].face_refs[0].clone();
        (v.face_fits(&face, mesh), v.part_for_field(&face, mesh).is_some(), v.face_fits(&face, QueryFilter::ANY_FACE | QueryFilter::BODY))
    });
    assert_eq!(got, (false, false, true), "(mesh field takes the face, its part; a face field takes it)");
}

fn click_row(cx: &mut TestAppContext, window: AnyWindowHandle, sel: &str) {
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let b = vcx.debug_bounds(Box::leak(sel.to_string().into_boxed_str())).unwrap_or_else(|| panic!("no {sel}"));
    vcx.simulate_click(b.center(), Modifiers::default());
}

fn focus_kind(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>) -> serde_json::Value {
    draw(cx, window);
    cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["focus"].clone()).unwrap()
}

/// Live cs105-feature-list s14: a part from the parts list that Constrained surface's Vertices refuses leaves the dialog
/// without the keyboard, as a refused feature row does.
#[gpui::test]
fn a_part_row_the_field_refuses_takes_the_keyboard_off_it(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "audit-part-row-refused");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("constrainedSurface", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let part = cx.update(|cx| view.read(cx).display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).map(|b| b.name.clone()).expect("the part"));
    click_row(cx, window, &format!("part:{part}"));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let f = focus_kind(cx, window, &view);
    assert_eq!(f["kind"], "none", "{f}");
}

/// Live bs101-magnitude s26: a selection-driven array is a Tab stop like a selection list (Tab from U profiles'
/// Magnitude goes to V profiles): Shift+Tab from Tolerance gives Vertices the keyboard, and reads it focused.
#[gpui::test]
fn a_driven_array_is_a_tab_stop(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "audit-array-tab");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("constrainedSurface", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    cx.update_window(window, |_, w, cx| d.update(cx, |d, cx| d.focus_field_selected("tolerance", w, cx))).unwrap();
    draw(cx, window);
    cx.update_window(window, |_, w, cx| w.dispatch_keystroke(gpui_kit::Keystroke::parse("shift-tab").unwrap(), cx)).unwrap();
    let f = focus_kind(cx, window, &view);
    let got = cx.update_window(window, |_, w, cx| d.read(cx).focused_control(w, cx)).unwrap();
    assert_eq!((got.as_deref(), f["label"].as_str()), (Some("q:vertices"), Some("Vertices")), "{f}");
}

/// Live tr96-line s15: a point on an edge the regeneration couldn't resolve reads "Missing " and its label, as a
/// missing edge does.
#[gpui::test]
fn an_unresolved_edge_point_reads_missing(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "audit-missing-point");
    let edge = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part");
        b.edge_refs.iter().find(|e| v.edge_midpoint(e).is_some()).expect("an edge with ends").clone()
    });
    let point = Reference::Implicit { on: Box::new(edge), inference: noshape_model::reference::Inference::Midpoint };
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("transform", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    d.update(cx, |d, cx| {
        d.user_focus_query("transformLine");
        d.add_pick(point.clone(), cx);
    });
    let plain = cx.update(|cx| d.read(cx).chip_labels("transformLine"));
    d.update(cx, |d, _| d.unresolved = vec![point.clone()]);
    let missing = cx.update(|cx| d.read(cx).chip_labels("transformLine"));
    assert_eq!(missing, plain.iter().map(|l| format!("Missing {l}")).collect::<Vec<_>>(), "{plain:?}");
    assert_eq!(plain.len(), 1);
}

/// Live mt102-plane s18: a default plane's row the field refuses takes the keyboard off it too.
#[gpui::test]
fn a_default_plane_row_the_field_refuses_takes_the_keyboard_off_it(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "audit-plane-row-refused");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("constrainedSurface", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    d.update(cx, |d, _| d.keyboard_left = false);
    assert_eq!(focus_kind(cx, window, &view)["kind"], "field");
    click_row(cx, window, "feature:Top");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let f = focus_kind(cx, window, &view);
    assert_eq!(f["kind"], "none", "{f}");
}

/// Live pc104-ts-sketch1 s10: with the keyboard out of the dialog, a sketch row the active field takes gives it back.
#[gpui::test]
fn a_feature_row_the_field_takes_gives_it_the_keyboard(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "audit-feature-row-taken");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    // The keyboard out of the dialog, as a press in the graphics leaves it.
    d.update(cx, |d, _| d.keyboard_left = true);
    cx.update_window(window, |_, w, cx| {
        let h = view.read(cx).focus.clone();
        w.focus(&h, cx);
    })
    .unwrap();
    assert_eq!(focus_kind(cx, window, &view)["kind"], "none");
    click_row(cx, window, "feature:Sketch 1");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let f = focus_kind(cx, window, &view);
    assert_eq!((f["kind"].as_str(), cx.update(|cx| d.read(cx).feature.params.query("entities").is_empty())), (Some("field"), false), "{f}");
}

/// Live cs105-front-face s10: the Origin picked into a dialog reads "Vertex of Origin", a VERTEX of "Origin".
#[gpui::test]
fn the_origin_in_a_dialog_is_a_vertex_of_origin(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "audit-origin-chip");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("constrainedSurface", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    d.update(cx, |d, cx| d.add_pick(Reference::Origin, cx));
    view.update(cx, |v, _| v.selection = vec![Reference::Origin]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let st = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    let chips = st["dialog"]["fields"][0]["text"].clone();
    let picked = st["selection"]["items"].clone();
    assert_eq!((chips, picked[0]["kind"].clone(), picked[0]["owner"].clone()), (serde_json::json!("Vertices Vertex of Origin ×"), serde_json::json!("VERTEX"), serde_json::json!("Origin")), "{st}");
}

/// cs62-tolerance: the rows under a list of picks round from the same fraction of a pixel with picks as without.
#[gpui::test]
fn a_pick_leaves_the_rows_below_as_high(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "a_pick_leaves_the_rows_below_as_high", crate::theme::set_dark) {
        return;
    }
    let (window, view, _, _) = block_part(cx, "audit-rows-below-picks");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("constrainedSurface", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let row = |cx: &mut TestAppContext| {
        draw(cx, window);
        gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("cbr-computeDeviation").expect("Deviation").size.height
    };
    let empty = row(cx);
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    d.update(cx, |d, cx| d.add_pick(Reference::Origin, cx));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let high = px(if noshape_ui::floating() { 34. } else { 28. });
    assert_eq!((empty, row(cx)), (high, high));
}

/// Live os74-part s7: a solid from the parts list goes nowhere in Offset surface's faces, which take sheets.
#[gpui::test]
fn a_solid_part_row_stays_out_of_a_field_of_sheets(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "audit-part-row-sheets");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("offsetSurface", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    let part = cx.update(|cx| view.read(cx).display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).map(|b| b.name.clone()).expect("the part"));
    click_row(cx, window, &format!("part:{part}"));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(cx.update(|cx| d.read(cx).feature.params.query("surfacesAndFaces").len()), 0, "picks in Faces, surfaces, and sketch regions");
}

/// Live tg166-frame-pick s4: a new Tag's purpose dropdown picking Frame, the option shown, leaves ✓ off; another
/// purpose is an edit and turns it on.
#[gpui::test]
fn a_tags_purpose_picked_again_leaves_ok_off(cx: &mut TestAppContext) {
    let doc = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [60, 40]] }] }
    ] });
    let (window, view) = part_studio_from(cx, "audit-tag-purpose-again", Some(doc));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("tag", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    draw(cx, window);
    let mut got = Vec::new();
    for extra in [&[][..], &["down"][..]] {
        let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("os-select:sel-tagPurpose").expect("Tag purpose").center();
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
        draw(cx, window);
        keys(cx, window, extra);
        keys(cx, window, &["enter"]);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        let state = cx.update_window(window, |_, w, cx| d.read(cx).ui_state(w, cx)).unwrap();
        got.push((state["fields"][0]["text"].clone(), state["ok"].clone()));
    }
    let s = |t: &str, ok: &str| (serde_json::json!(t), serde_json::json!(ok));
    assert_eq!(got, vec![s("Frame", "disabled"), s("Form", "enabled")], "(purpose, ✓) after Frame picked again, after Form");
}

/// Live tg166-frame-pick s10: with Sketch 1 in Tag's Sketch profile, a face of Extrude 1 joins it (std's one pick isn't
/// applied to the feature list) and Tag 1 turns red.
#[gpui::test]
fn a_tags_sketch_profile_takes_a_faces_feature_beside_its_sketch(cx: &mut TestAppContext) {
    use noshape_scene::builder::{PickKind, PickTarget};
    let doc = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 40]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "20 mm", "operationType": "NEW" } }
    ] });
    let (window, view) = part_studio_from(cx, "audit-tag-face-beside", Some(doc));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 1);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("tag", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.sketches.len() == 1);
    let (d, region, face, sketch, extrude) = cx.update(|cx| {
        let v = view.read(cx);
        let s = &v.display.sketches[0];
        let region = Reference::SketchRegion { sketch: s.feature, key: s.regions[0].key.clone() };
        let extrude = v.studio(cx).and_then(|st| st.features.iter().find(|f| f.name == "Extrude 1").map(|f| f.id)).expect("Extrude 1");
        (v.edit.as_ref().expect("the dialog").dialog.clone(), region, v.display.bodies[0].face_refs[0].clone(), s.feature, extrude)
    });
    for (reference, kind) in [(region, PickKind::SketchRegion), (face, PickKind::Face)] {
        cx.update(|cx| view.update(cx, |v, cx| v.pick(PickTarget { reference, kind, anchor: None }, cx)));
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    }
    let picked = cx.update(|cx| d.read(cx).feature.params.query("sketch").to_vec());
    let state = cx.update_window(window, |_, w, cx| d.read(cx).ui_state(w, cx)).unwrap();
    assert_eq!(
        (picked, state["fields"][1]["items"].clone(), state["titleState"].clone()),
        (vec![Reference::Sketch(sketch), Reference::Feature(extrude)], serde_json::json!(["Sketch 1", "Extrude 1"]), serde_json::json!("error"))
    );
}

/// Live pl383-rename-dblclick s7 and pl383-material-search s6: S over the Parts list opens the shortcut toolbar at the
/// pointer (over the toolbar above the graphics it doesn't), and with the Material dialog open Shift+S opens it too
/// instead of a sketch; Escape closes the dialog and the toolbar together.
#[gpui::test]
fn s_opens_the_shortcut_toolbar_over_the_lists_and_in_the_material_dialog(cx: &mut TestAppContext) {
    let doc = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } }
    ] });
    let (window, view) = part_studio_from(cx, "audit-s-toolbar-lists", Some(doc));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 1);
    draw(cx, window);
    let origin = cx.update(|cx| view.read(cx).viewport.read(cx).origin());
    let key = |cx: &mut TestAppContext, at: gpui_kit::Point<gpui_kit::Pixels>, action: Box<dyn gpui_kit::Action>| {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(at, None, Modifiers::default());
        cx.update_window(window, |_, w, cx| {
            let focus = view.read(cx).focus.clone();
            w.focus(&focus, cx);
            w.dispatch_action(action, cx);
        })
        .unwrap();
        draw(cx, window);
        cx.update(|cx| (view.read(cx).ui.mini_toolbar, view.read(cx).edit.is_some()))
    };
    let above = key(cx, gpui_kit::point(origin.x + px(200.), origin.y - px(5.)), Box::new(crate::actions::ShortcutToolbar));
    assert_eq!(above, (None, false), "S over the toolbar above the graphics");
    let (bar, _) = key(cx, gpui_kit::point(origin.x - px(60.), origin.y + px(300.)), Box::new(crate::actions::ShortcutToolbar));
    assert!(bar.is_some_and(|at| at.x < 0. && (at.y - 300.).abs() < 1.), "S over the list opens it at the pointer: {bar:?}");
    // Live2 ev1214-fl-f2-on-selected-extrude-row: "Boss" typed over the list, its second s keeps the toolbar open.
    let (again, _) = key(cx, gpui_kit::point(origin.x - px(60.), origin.y + px(300.)), Box::new(crate::actions::ShortcutToolbar));
    assert_eq!(again, bar, "a second S keeps the toolbar open where it was");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.ui.mini_toolbar = None;
        let body = v.display.bodies[0].id.clone();
        v.open_material_panel(vec![body], w, cx);
    }))
    .unwrap();
    let (bar, sketch) = key(cx, gpui_kit::point(origin.x + px(300.), origin.y + px(300.)), Box::new(crate::actions::NewSketch));
    assert_eq!((bar.is_some(), sketch), (true, false), "Shift+S with the Material dialog open: (toolbar, sketch)");
    // Live pl383-material-search s15: Escape closes the Material dialog and the S toolbar with it.
    let (bar, _) = key(cx, gpui_kit::point(origin.x + px(300.), origin.y + px(300.)), Box::new(crate::actions::Cancel));
    let panel = cx.update(|cx| view.read(cx).ui.material_panel.is_some());
    assert_eq!((panel, bar.is_some()), (false, false), "Escape: (Material dialog, toolbar)");
}

/// Live ks585-s-toolbar-pointer (live2 12-10): S with Fillet open shows the toolbar at the pointer (left x + 10, top
/// y - 30, kept inside the view) and selects nothing; one Escape closes the toolbar and Fillet together.
#[gpui::test]
fn s_opens_the_shortcut_toolbar_in_fillet_and_one_escape_closes_both(cx: &mut TestAppContext) {
    let doc = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } }
    ] });
    let (window, view) = part_studio_from(cx, "audit-s-toolbar-fillet", Some(doc));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 1);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let (origin, size) = cx.update(|cx| (view.read(cx).viewport.read(cx).origin(), view.read(cx).viewport.read(cx).size()));
    let key = |cx: &mut TestAppContext, at: gpui_kit::Point<gpui_kit::Pixels>, action: Box<dyn gpui_kit::Action>| {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(at, None, Modifiers::default());
        cx.update_window(window, |_, w, cx| {
            let focus = view.read(cx).focus.clone();
            w.focus(&focus, cx);
            w.dispatch_action(action, cx);
        })
        .unwrap();
        draw(cx, window);
    };
    key(cx, gpui_kit::point(origin.x + px(40.), origin.y + px(60.)), Box::new(crate::actions::ShortcutToolbar));
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let bounds = vcx.debug_bounds("mini-toolbar").expect("the S toolbar with Fillet open");
    assert_eq!((bounds.origin.x - origin.x, bounds.origin.y - origin.y), (px(50.), px(30.)), "at the pointer + (10, -30)");
    assert!(cx.update(|cx| view.read(cx).selection.is_empty()), "S selects nothing");
    key(cx, gpui_kit::point(origin.x + px(size.x as f32 - 20.), origin.y + px(size.y as f32 - 10.)), Box::new(crate::actions::ShortcutToolbar));
    key(cx, gpui_kit::point(origin.x + px(size.x as f32 - 20.), origin.y + px(size.y as f32 - 10.)), Box::new(crate::actions::ShortcutToolbar));
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let b = vcx.debug_bounds("mini-toolbar").expect("the S toolbar at the corner");
    let (right, bottom) = (origin.x + px(size.x as f32), origin.y + px(size.y as f32));
    assert!(b.origin.x + b.size.width <= right + px(0.5) && b.origin.y + b.size.height <= bottom + px(0.5), "kept inside the view: {b:?}, view to {right:?}, {bottom:?}");
    key(cx, gpui_kit::point(origin.x + px(40.), origin.y + px(60.)), Box::new(crate::actions::Cancel));
    let (bar, fillet) = cx.update(|cx| (view.read(cx).ui.mini_toolbar.is_some(), view.read(cx).edit.is_some()));
    assert_eq!((bar, fillet), (false, false), "one Escape: (toolbar, Fillet)");
}

/// Live tg216-form-remove-same s12, tg219-switch-purpose s11, tg219-two-tags s25: the edited Tag's row isn't lit when
/// its part is also in Part to remove (an error), when it went back to Frame, or when an earlier Tag forms that part.
#[gpui::test]
fn a_form_tag_row_isnt_lit_on_an_error_on_frame_or_as_the_parts_second_tag(cx: &mut TestAppContext) {
    use noshape_model::ParamValue;
    let doc = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "circle": [[0, 10], [15, 10]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } }
    ] });
    let (window, view) = part_studio_from(cx, "audit-tag-form-unlit", Some(doc));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 1);
    let part = cx.update(|cx| Reference::Body(view.read(cx).display.bodies[0].id.clone()));
    let open = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("tag", w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
        cx.update(|cx| d.update(cx, |d, cx| d.set_value("tagPurpose", ParamValue::Enum("FORM".into()), cx)));
        cx.update(|cx| d.update(cx, |d, cx| d.set_value("positivePart", ParamValue::Query(vec![part.clone()]), cx)));
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        d
    };
    let lit = |cx: &mut TestAppContext, d: &Entity<crate::feature_dialog::FeatureDialog>| {
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        cx.update(|cx| view.read(cx).related_features(cx).contains(&d.read(cx).feature.id))
    };
    let d = open(cx);
    let mut got = vec![lit(cx, &d)];
    cx.update(|cx| d.update(cx, |d, cx| d.set_value("negativePart", ParamValue::Query(vec![part.clone()]), cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && d.read(cx).status.as_ref().is_some_and(|s| s.0 == noshape_model::display::FeatureStatus::Error));
    got.push(lit(cx, &d));
    cx.update(|cx| d.update(cx, |d, cx| d.set_value("negativePart", ParamValue::Query(vec![]), cx)));
    cx.update(|cx| d.update(cx, |d, cx| d.set_value("tagPurpose", ParamValue::Enum("FRAME".into()), cx)));
    got.push(lit(cx, &d));
    cx.update(|cx| d.update(cx, |d, cx| d.set_value("tagPurpose", ParamValue::Enum("FORM".into()), cx)));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
    let d2 = open(cx);
    got.push(lit(cx, &d2));
    assert_eq!(got, vec![true, false, false, false], "(Form with Part 1, the same part in Part to remove, Frame, a second Tag) lit");
}

/// Live vi214-tab-delete-confirm s22: Extrude 1's Depth "#height" from Variable Studio 1; that tab deleted, Extrude 1
/// fails at once.
#[gpui::test]
fn deleting_the_variable_studio_fails_the_feature_using_it(cx: &mut TestAppContext) {
    let doc = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] }
    ] });
    let (window, view) = part_studio_from(cx, "audit-vs-tab-delete", Some(doc));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let model = cx.update(|cx| view.read(cx).doc.clone());
    let mut vs_tab = None;
    cx.update(|cx| model.update(cx, |d, cx| d.edit_document_not_undoable("Insert tab", cx, |doc| {
        let height = noshape_model::variables::VariableDef { name: "height".into(), expr: noshape_units::ExprValue::new("30 mm"), kind: Some(noshape_model::variables::VarKind::Length), description: String::new(), description_expr: false, import: None, other_values: Default::default() };
        let vs = noshape_model::variables::VariableStudio { variables: vec![height], insert_into_all: true, ..Default::default() };
        vs_tab = Some(doc.add_tab("Variable Studio 1", noshape_model::document::TabContent::VariableStudio(vs)));
    })));
    let region = cx.update(|cx| {
        let v = view.read(cx);
        let s = &v.display.sketches[0];
        Reference::SketchRegion { sketch: s.feature, key: s.regions[0].key.clone() }
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    cx.update(|cx| d.update(cx, |d, cx| {
        d.set_value("entities", noshape_model::ParamValue::Query(vec![region]), cx);
        d.set_value("depth", noshape_model::ParamValue::Expr(noshape_units::ExprValue::new("#height")), cx);
    }));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_edit(false, w, cx))).unwrap();
    let failed = |cx: &mut TestAppContext| {
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        cx.update(|cx| {
            let v = view.read(cx);
            let f = v.studio(cx).expect("the studio").features.iter().find(|f| f.type_id == "extrude").map(|f| f.id).expect("Extrude 1");
            (v.display.feature_state(f).is_some_and(|s| s.shown_status() == noshape_model::display::FeatureStatus::Error), v.display.bodies.len())
        })
    };
    assert_eq!(failed(cx), (false, 1), "(Extrude 1 failing, parts) with #height");
    let vs_tab = vs_tab.expect("Variable Studio 1");
    cx.update(|cx| model.update(cx, |d, cx| d.edit_document_not_undoable("Delete tab : Variable Studio 1", cx, |doc| {
        doc.remove_tab(vs_tab);
    })));
    assert_eq!(failed(cx), (true, 0), "(Extrude 1 failing, parts) once Variable Studio 1 is deleted");
}

/// Live vd469-delete-used-feature s25: an Extrude whose Depth names a deleted Variable (`#width`) opens with Depth red,
/// and its hover says "Variable not found, is suppressed, or has not been set.".
#[gpui::test]
fn a_depth_naming_a_deleted_variable_says_so_on_hover(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "audit-var-gone-tip");
    let ext = cx.update(|cx| {
        let v = view.read(cx);
        let (doc, tab) = (v.doc.clone(), v.tab);
        let id = v.studio(cx).unwrap().features.iter().find(|f| f.type_id == "extrude").unwrap().id;
        doc.update(cx, |d, cx| {
            d.edit_studio(tab, "Depth", cx, |ps| {
                let f = ps.features.iter_mut().find(|f| f.id == id).unwrap();
                f.params.set("depth", noshape_model::ParamValue::Expr(noshape_units::ExprValue::new("#width")));
            });
        });
        id
    });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(ext, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    for _ in 0..20 {
        cx.executor().advance_clock(std::time::Duration::from_millis(50));
        draw(cx, window);
    }
    let b = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("numf-depth").expect("the Depth field");
    crate::ui_script::clear_tooltip();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseMoveEvent { position: b.center(), pressed_button: None, modifiers: Modifiers::default() });
    for _ in 0..150 {
        cx.executor().advance_clock(std::time::Duration::from_millis(10));
        draw(cx, window);
    }
    let state = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.read(cx).shown_text("depth", cx)));
    assert_eq!(crate::ui_script::shown_tooltip().as_deref(), Some("Variable not found, is suppressed, or has not been set."), "Depth shows {state:?}");
}

/// Live section-view-front s2, section-view-two-planes: a plane's row clicked with Section view open goes into Section
/// planes and leaves no field with the keyboard; the Items field clicked takes it back.
#[gpui::test]
fn a_plane_row_in_section_view_takes_the_keyboard_off_its_field(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "audit-section-plane-row");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_section_dialog(w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let f = focus_kind(cx, window, &view);
    assert_eq!((f["kind"].as_str(), f["label"].as_str()), (Some("field"), Some("Section planes")), "{f}");
    click_row(cx, window, "feature:Front");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let (f, planes) = (focus_kind(cx, window, &view), cx.update(|cx| view.read(cx).ui.section.len()));
    assert_eq!((f["kind"].as_str(), planes), (Some("none"), 1), "{f}");
}

/// Live2 cm1216-vertex s30 and ev1213-selected-face-empty-click: an empty click clears whatever is selected, a part's
/// vertex and an edge's midpoint too (ev1213-selected-vertex-empty-click-twice's clicks were on the Point readout).
#[gpui::test]
fn an_empty_click_clears_a_vertex_or_a_midpoint_too(cx: &mut TestAppContext) {
    let block = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm" } }
    ] });
    let (window, view) = part_studio_from(cx, "audit-empty-click-vertex", Some(block));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    let (vertex, edge, face) = cx.update(|cx| {
        let b = &view.read(cx).display.bodies[0];
        (b.vertex_refs[0].clone(), b.edge_refs[0].clone(), b.face_refs[0].clone())
    });
    let midpoint = Reference::Implicit { on: Box::new(edge.clone()), inference: noshape_model::reference::Inference::Midpoint };
    let mut got = Vec::new();
    for picked in [vec![vertex.clone()], vec![midpoint], vec![face.clone()], vec![edge.clone()], vec![face, vertex, edge]] {
        let mut after = Vec::new();
        cx.update(|cx| view.update(cx, |v, _| v.selection = picked));
        for _ in 0..2 {
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
                let vp = v.viewport.clone();
                v.on_viewport_event(&vp, &ViewportEvent::Click { pick: None, position: glam::DVec2::new(40., 40.), modifiers: Modifiers::default() }, w, cx);
            }))
            .unwrap();
            after.push(cx.update(|cx| view.read(cx).selection.clone()));
        }
        got.push(after);
    }
    let want: [Vec<Vec<Reference>>; 5] = std::array::from_fn(|_| vec![vec![]; 2]);
    assert_eq!(got, want, "the selection after each of two empty clicks");
}

/// Live2 639ffcbf (ev1213-*-rclick-*-section-view-name): with a face of the block selected, an edge's Section view…
/// cuts through that face: the top face selected gives "Section plane 1 (Top)", the front face "(Front)", and the
/// viewport selection is used up.
#[gpui::test]
fn an_edges_section_view_cuts_through_the_selected_face(cx: &mut TestAppContext) {
    let block = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm" } }
    ] });
    let mut got = Vec::new();
    for (n, normal) in [("Top", glam::DVec3::Z), ("Front", -glam::DVec3::Y)] {
        let (window, view) = part_studio_from(cx, &format!("audit-edge-section-{n}"), Some(block.clone()));
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
        draw(cx, window);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let b = v.display.bodies.first().expect("the block");
            let face = b.face_refs.iter().find(|r| v.frame_of_ref(r).is_some_and(|f| f.normal.dot(normal) > 0.999)).expect("the face").clone();
            let (edge, _) = b.edge_refs.iter().zip(&b.mesh.edges).find(|(_, pl)| pl.iter().all(|q| q[1].abs() < 1e-6 && (q[2] - 0.01).abs() < 1e-6)).expect("the front top edge");
            let pick = v.built.as_ref().and_then(|p| p.picks.ids_for(edge).first().copied()).expect("the edge's pick");
            let at = v.viewport.read(cx).project(glam::DVec3::new(0.01, 0.0, 0.01)).expect("on screen");
            let position = v.viewport.read(cx).origin() + gpui_kit::point(px(at.x as f32), px(at.y as f32));
            v.selection = vec![face];
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::ContextMenu { pick: Some(pick), position }, w, cx);
        }))
        .unwrap();
        assert!(click_on(cx, window, "menu:Section view…"), "{n}: no Section view… row");
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        got.push(cx.update(|cx| (view.read(cx).section_chips(), view.read(cx).selection.len())));
    }
    assert_eq!(got, [(vec![(1, "Top".to_string())], 0), (vec![(1, "Front".to_string())], 0)], "(the section planes, the selection left)");
}

/// Live2 025282271e/0c4773f94e (relay 12-14 items 2, 8): the block's front top corner right-clicked with nothing selected
/// has no Section view…, Curve/surface analysis…, Clear selection or Zoom to selection; with the top face selected it
/// offers Section view… right after Make transparent…, which cuts "Section plane 1 (Top)".
#[gpui::test]
fn a_vertexs_section_view_needs_a_selected_face(cx: &mut TestAppContext) {
    let block = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "10 mm" } }
    ] });
    let mut got = Vec::new();
    for selected in [false, true] {
        let (window, view) = part_studio_from(cx, &format!("audit-vertex-section-{selected}"), Some(block.clone()));
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
        draw(cx, window);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let b = v.display.bodies.first().expect("the block");
            let face = b.face_refs.iter().find(|r| v.frame_of_ref(r).is_some_and(|f| f.normal.dot(glam::DVec3::Z) > 0.999)).expect("the top face").clone();
            let (vertex, _) = b.vertex_refs.iter().zip(&b.mesh.vertices).find(|(_, q)| q[0].abs() < 1e-6 && q[1].abs() < 1e-6 && (q[2] - 0.01).abs() < 1e-6).expect("the corner");
            let pick = v.built.as_ref().and_then(|p| p.picks.ids_for(vertex).first().copied()).expect("the vertex's pick");
            let at = v.viewport.read(cx).project(glam::DVec3::new(0.0, 0.0, 0.01)).expect("on screen");
            let position = v.viewport.read(cx).origin() + gpui_kit::point(px(at.x as f32), px(at.y as f32));
            v.selection = if selected { vec![face] } else { vec![] };
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::ContextMenu { pick: Some(pick), position }, w, cx);
        }))
        .unwrap();
        let labels = cx.update(|cx| view.read(cx).context_menu.as_ref().map(|(_, m, _)| m.read(cx).labels()).unwrap_or_default());
        let rows: Vec<bool> = ["Section view…", "Curve/surface analysis…", "Clear selection", "Zoom to selection"].iter().map(|l| labels.iter().any(|m| m == l)).collect();
        let after = labels.iter().position(|l| l == "Make transparent…").and_then(|i| labels.get(i + 1)).cloned().unwrap_or_default();
        let mut chips = Vec::new();
        if selected {
            assert!(click_on(cx, window, "menu:Section view…"), "no Section view… row: {labels:?}");
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            chips = cx.update(|cx| view.read(cx).section_chips());
        }
        got.push((rows, after, chips));
    }
    assert_eq!(
        got,
        [
            (vec![false; 4], "———".to_string(), vec![]),
            (vec![true, true, true, true], "Section view…".to_string(), vec![(1, "Top".to_string())])
        ],
        "(Section view…, Curve/surface analysis…, Clear selection, Zoom to selection; the row after Make transparent…; the section planes)"
    );
}

/// Live2 ev1214-key-shift-c/x-top-face-selected: a face selected, Shift+C opens Curve/surface analysis with the face in
/// its field and kept selected (the toolbar's drops it, analysis-curve-surface); Shift+X takes it as the section plane
/// and nothing stays selected.
#[gpui::test]
fn shift_c_takes_a_selected_face_and_shift_x_clears_it(cx: &mut TestAppContext) {
    let (window, view, _, _) = block_part(cx, "audit-shift-c-x-face");
    let face = cx.update(|cx| view.read(cx).display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part").face_refs[0].clone());
    view.update(cx, |v, _| v.selection = vec![face.clone()]);
    keys(cx, window, &["shift-c"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let c = cx.update(|cx| {
        let v = view.read(cx);
        (v.ui.analysis_tool.as_ref().map(|t| t.selection.len()), v.selection.len())
    });
    assert_eq!(c, (Some(1), 1), "Shift+C: (the field's picks, selected)");
    keys(cx, window, &["escape"]);
    view.update(cx, |v, _| v.selection = vec![face.clone()]);
    keys(cx, window, &["shift-x"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let x = cx.update(|cx| {
        let v = view.read(cx);
        (v.ui.section_dialog.is_some(), v.ui.section.len(), v.selection.len())
    });
    assert_eq!(x, (true, 1, 0), "Shift+X: (Section view open, its planes, selected)");
}
