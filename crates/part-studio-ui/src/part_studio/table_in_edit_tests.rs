//! Variables made in the Variable table while a sketch or a feature is edited (user P0 12-29): each goes right above the
//! edited feature, in the order made, is computed at once, and the open sketch or dialog stays as it was.

use super::*;
use noshape_model::reference::FeatureId;
use noshape_model::ParamValue;

const START: &str = r#"{ "units": "mm", "features": [
  { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 20]] }] },
  { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "10 mm", "operationType": "NEW" } },
  { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "corner_rectangle": [[60, 0], [90, 20]] }] },
  { "type": "extrude", "name": "Extrude 2", "params": { "entities": ["Sketch 2 region 0"], "endBound": "BLIND", "depth": "5 mm", "operationType": "NEW" } }
] }"#;

/// [`START`] under a variable `pitch` (31 mm), the Variable table open.
fn table_open(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<PartStudioView>) {
    let (window, view) = part_studio_from(cx, name, Some(serde_json::from_str(START).unwrap()));
    cx.update_window(window, |_, w, cx| {
        w.activate_window();
        view.update(cx, |v, cx| {
            let (tab, units) = (v.tab, v.doc.read(cx).session.doc.settings.units);
            v.doc.update(cx, |d, cx| {
                d.edit_studio(tab, "Add variable", cx, |ps| {
                    noshape_model::variable_table::create(ps, "pitch", "LENGTH", "31 mm", "", Some(0), &units).unwrap();
                })
            });
            v.right_panel = Some(crate::part_studio::config_panel::RightPanel::Variables);
            cx.notify();
        })
    })
    .unwrap();
    settle(cx, window, &view);
    wait_until(cx, window, |cx| view.read(cx).display.bodies.len() == 2 && value(view.read(cx), "pitch") == Some(31.));
    (window, view)
}

fn settle(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>) {
    draw(cx, window);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
}

/// A variable's computed value in mm.
pub(super) fn value(v: &PartStudioView, name: &str) -> Option<f64> {
    v.display.variables.get(name).map(|q| (q.value * 1e6).round() / 1e3)
}

/// The feature list from the top, a variable as `#name`, the rollback bar as `|`.
pub(super) fn list(cx: &mut TestAppContext, view: &Entity<PartStudioView>) -> String {
    cx.update(|cx| {
        let ps = view.read(cx).studio(cx).expect("the studio");
        let mut names: Vec<String> =
            ps.features.iter().map(|f| if f.type_id == "assignVariable" { format!("#{}", f.params.text("name")) } else { f.name.clone() }).collect();
        if let Some(bar) = ps.rollback {
            names.insert(bar, "|".into());
        }
        names.join(", ")
    })
}

fn row(cx: &mut TestAppContext, view: &Entity<PartStudioView>, name: &str) -> FeatureId {
    cx.update(|cx| view.read(cx).studio(cx).map(noshape_model::variable_table::rows).unwrap_or_default().into_iter().find(|r| r.name == name).map(|r| r.feature)).expect(name)
}

fn feature(cx: &mut TestAppContext, view: &Entity<PartStudioView>, name: &str) -> FeatureId {
    cx.update(|cx| view.read(cx).studio(cx).and_then(|s| s.features.iter().find(|f| f.name == name).map(|f| f.id))).expect(name)
}

/// `name` typed in the table's add row, and Enter.
pub(super) fn add_row(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>, name: &str) {
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            v.ui.var_focus_new = true;
            cx.notify();
        })
    });
    draw(cx, window);
    let letters: Vec<String> = name.chars().map(String::from).collect();
    keys(cx, window, &letters.iter().map(String::as_str).collect::<Vec<_>>());
    keys(cx, window, &["enter"]);
    settle(cx, window, view);
}

/// `text` typed in a variable's Value cell, and Enter.
pub(super) fn set_value(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>, name: &str, text: &str) {
    let id = row(cx, view, name);
    let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(format!("pvar-cell:pvar-value-{id}").leak()).expect("the Value cell").center();
    double_click_at(cx, window, at);
    keys(cx, window, &["secondary-a"]);
    let letters: Vec<String> = text.chars().map(|c| if c == ' ' { "space".into() } else { c.to_string() }).collect();
    keys(cx, window, &letters.iter().map(String::as_str).collect::<Vec<_>>());
    keys(cx, window, &["enter"]);
    settle(cx, window, view);
}

fn edit(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>, name: &str) {
    let id = feature(cx, view, name);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    settle(cx, window, view);
}

fn accept(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>) {
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.accept_open_dialog(w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).edit.is_none() && !view.read(cx).ui_busy());
    draw(cx, window);
}

fn cancel(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>) {
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).edit.is_none() && !view.read(cx).ui_busy());
    draw(cx, window);
}

/// The open sketch's lines.
fn lines(cx: &mut TestAppContext, view: &Entity<PartStudioView>) -> usize {
    cx.update(|cx| view.read(cx).sketch_data(cx).expect("the sketch is open").sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line).count())
}

/// A line drawn in the open sketch from `from`, `typed` in its value box, the chain ended.
fn draw_line(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>, from: (f64, f64), typed: &[&str]) {
    if !cx.update(|cx| view.read(cx).sketch.as_ref().is_some_and(|ed| ed.tool == Tool::Line)) {
        sketch_in_tool(cx, window, view.clone(), Tool::Line);
    }
    cx.update_window(window, |_, w, cx| {
        let focus = view.read(cx).focus.clone();
        w.focus(&focus, cx);
    })
    .unwrap();
    click(cx, window, view, from);
    click(cx, window, view, (from.0 + 80., from.1 - 50.));
    keys(cx, window, typed);
    keys(cx, window, &["escape"]);
    settle(cx, window, view);
}

fn draft_undo(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>, redo: bool) {
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.draft_undo(redo, w, cx))).unwrap();
    settle(cx, window, view);
}

fn doc_undo(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>, redo: bool) {
    cx.update(|cx| {
        let doc = view.read(cx).doc.clone();
        doc.update(cx, |d, cx| if redo { d.redo(cx) } else { d.undo(cx) });
    });
    settle(cx, window, view);
}

fn failed(cx: &mut TestAppContext, view: &Entity<PartStudioView>) -> Vec<String> {
    cx.update(|cx| view.read(cx).display.features.iter().filter(|f| f.status == noshape_model::display::FeatureStatus::Error).map(|f| format!("{f:?}")).collect())
}

#[gpui::test]
fn variables_made_while_a_sketch_is_edited_go_right_above_it(cx: &mut TestAppContext) {
    let (window, view) = table_open(cx, "vte-sketch");
    edit(cx, window, &view, "Sketch 1");
    let before = lines(cx, &view);
    draw_line(cx, window, &view, (300., 200.), &[]);
    let drawn = lines(cx, &view);
    assert!(drawn > before, "a line was drawn");
    add_row(cx, window, &view, "gap");
    add_row(cx, window, &view, "gap_2");
    let made = "#pitch, #gap, #gap_2, Sketch 1, Extrude 1, Sketch 2, Extrude 2";
    assert_eq!(list(cx, &view), made);
    assert_eq!(lines(cx, &view), drawn, "the sketch stays open with its line");
    set_value(cx, window, &view, "gap", "3 mm");
    set_value(cx, window, &view, "gap_2", "#pitch+#gap");
    let seen = |cx: &mut TestAppContext| cx.update(|cx| (value(view.read(cx), "gap"), value(view.read(cx), "gap_2")));
    assert_eq!(seen(cx), (Some(3.), Some(34.)), "computed with the sketch open");
    assert_eq!(lines(cx, &view), drawn);
    draw_line(cx, window, &view, (330., 330.), &["=", "#", "g", "a", "p", "_", "2", "enter"]);
    assert!(dimensions(cx, &view).iter().any(|d| (d - 0.034).abs() < 1e-9), "a dimension takes it: {:?}", dimensions(cx, &view));
    set_value(cx, window, &view, "gap", "4 mm");
    assert!(dimensions(cx, &view).iter().any(|d| (d - 0.035).abs() < 1e-9), "and follows it: {:?}", dimensions(cx, &view));
    accept(cx, window, &view);
    assert_eq!(list(cx, &view), made);
    assert_eq!(failed(cx, &view), Vec::<String>::new());
    assert_eq!(cx.update(|cx| view.read(cx).display.bodies.len()), 2);
    // Undo takes the sketch's change back, Redo brings it again; the variables stay above it. So they do in the file.
    doc_undo(cx, window, &view, false);
    assert_eq!(list(cx, &view), made);
    doc_undo(cx, window, &view, true);
    assert_eq!(list(cx, &view), made);
    let path = cx.update(|cx| view.read(cx).doc.read(cx).session.path.clone());
    let stored = crate::session::Session::open(&path).unwrap();
    let tab = cx.update(|cx| view.read(cx).tab);
    let Some(noshape_model::TabContent::PartStudio(ps)) = stored.doc.tab(tab).map(|t| &t.content) else { panic!("the studio") };
    assert_eq!(noshape_model::variable_table::rows(ps).into_iter().map(|r| (r.name, r.value)).collect::<Vec<_>>(), [
        ("pitch".to_string(), "31 mm".to_string()),
        ("gap".into(), "4 mm".into()),
        ("gap_2".into(), "#pitch+#gap".into())
    ]);
    assert_eq!(ps.features.iter().position(|f| f.name == "Sketch 1"), Some(3));
}

/// In the open sketch a made variable is one Undo step, between the lines drawn before and after it.
#[gpui::test]
fn undo_in_an_open_sketch_takes_a_made_variable_back(cx: &mut TestAppContext) {
    let (window, view) = table_open(cx, "vte-undo");
    edit(cx, window, &view, "Sketch 1");
    draw_line(cx, window, &view, (300., 200.), &[]);
    let drawn = lines(cx, &view);
    add_row(cx, window, &view, "gap");
    draft_undo(cx, window, &view, false);
    assert_eq!(list(cx, &view), "#pitch, Sketch 1, Extrude 1, Sketch 2, Extrude 2");
    assert_eq!(lines(cx, &view), drawn, "the sketch is open, its line there");
    draft_undo(cx, window, &view, true);
    assert_eq!(list(cx, &view), "#pitch, #gap, Sketch 1, Extrude 1, Sketch 2, Extrude 2");
    assert_eq!(lines(cx, &view), drawn);
    cancel(cx, window, &view);
    assert_eq!(list(cx, &view), "#pitch, #gap, Sketch 1, Extrude 1, Sketch 2, Extrude 2", "the variable stays");
    assert_eq!(failed(cx, &view), Vec::<String>::new());
}

/// A new sketch and a new feature stand at the rollback bar: a variable made then is above both.
#[gpui::test]
fn variables_made_while_a_new_feature_is_open_go_right_above_it(cx: &mut TestAppContext) {
    let (window, view) = table_open(cx, "vte-new");
    cx.update(|cx| {
        let (doc, tab) = (view.read(cx).doc.clone(), view.read(cx).tab);
        doc.update(cx, |d, cx| {
            d.edit_studio(tab, "Roll", cx, |ps| ps.rollback = Some(3));
        });
    });
    settle(cx, window, &view);
    sketch_in(cx, window, view.clone(), Tool::Line);
    draw_line(cx, window, &view, (300., 200.), &[]);
    add_row(cx, window, &view, "gap");
    set_value(cx, window, &view, "gap", "3 mm");
    assert_eq!(cx.update(|cx| value(view.read(cx), "gap")), Some(3.));
    assert_eq!(list(cx, &view), "#pitch, Sketch 1, Extrude 1, #gap, |, Sketch 2, Extrude 2");
    assert!(lines(cx, &view) > 0, "the new sketch stays open with its line");
    accept(cx, window, &view);
    assert_eq!(list(cx, &view), "#pitch, Sketch 1, Extrude 1, #gap, Sketch 3, |, Sketch 2, Extrude 2");
    // A new Extrude, its Depth from a variable made with its dialog open.
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    settle(cx, window, &view);
    add_row(cx, window, &view, "tall");
    set_value(cx, window, &view, "tall", "7 mm");
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).expect("the dialog stays open");
    assert_eq!(cx.update(|cx| view.read(cx).scope_variables(view.read(cx).edit.as_ref().map(|e| e.index), cx).get("tall").map(|q| (q.value * 1e6).round())), Some(7000.));
    cx.update(|cx| dialog.update(cx, |d, cx| d.set_value("depth", ParamValue::Expr(noshape_units::ExprValue::new("#tall")), cx)));
    settle(cx, window, &view);
    cancel(cx, window, &view);
    assert_eq!(list(cx, &view), "#pitch, Sketch 1, Extrude 1, #gap, Sketch 3, #tall, |, Sketch 2, Extrude 2", "the variables stay above the bar");
}

/// The same under an existing feature's dialog: the second variable uses the first, the Depth takes it at once, and one
/// Undo takes one variable.
#[gpui::test]
fn variables_made_while_a_feature_is_edited_go_right_above_it(cx: &mut TestAppContext) {
    let (window, view) = table_open(cx, "vte-feature");
    edit(cx, window, &view, "Extrude 1");
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).expect("Extrude 1's dialog");
    add_row(cx, window, &view, "gap");
    set_value(cx, window, &view, "gap", "4 mm");
    add_row(cx, window, &view, "gap_2");
    let made = "#pitch, Sketch 1, #gap, #gap_2, Extrude 1, Sketch 2, Extrude 2";
    assert_eq!(list(cx, &view), made);
    draft_undo(cx, window, &view, false);
    assert_eq!(list(cx, &view), "#pitch, Sketch 1, #gap, Extrude 1, Sketch 2, Extrude 2", "one Undo, one variable");
    draft_undo(cx, window, &view, true);
    assert_eq!(list(cx, &view), made);
    set_value(cx, window, &view, "gap_2", "#gap+#gap");
    assert_eq!(cx.update(|cx| (value(view.read(cx), "gap"), value(view.read(cx), "gap_2"))), (Some(4.), Some(8.)));
    assert_eq!(cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.entity_id())), Some(dialog.entity_id()), "the dialog stays open");
    cx.update(|cx| dialog.update(cx, |d, cx| d.set_value("depth", ParamValue::Expr(noshape_units::ExprValue::new("#gap_2")), cx)));
    settle(cx, window, &view);
    accept(cx, window, &view);
    assert_eq!(list(cx, &view), made);
    assert_eq!(failed(cx, &view), Vec::<String>::new());
    let top = cx.update(|cx| view.read(cx).display.bodies.iter().flat_map(|b| b.mesh.positions.iter().map(|p| f64::from(p[2]))).fold(0., f64::max));
    assert!((top - 0.008).abs() < 1e-6, "Extrude 1 is 8 mm tall: {top}");
}

/// The rows above an open dialog's feature deleted: ✓ still changes that feature. Its own row deleted: the dialog closes.
#[gpui::test]
fn a_row_deleted_under_an_open_dialog_leaves_the_other_features_alone(cx: &mut TestAppContext) {
    let (window, view) = table_open(cx, "vte-delete");
    edit(cx, window, &view, "Extrude 1");
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).expect("Extrude 1's dialog");
    cx.update(|cx| dialog.update(cx, |d, cx| d.set_value("depth", ParamValue::Expr(noshape_units::ExprValue::new("12 mm")), cx)));
    settle(cx, window, &view);
    let delete = |cx: &mut TestAppContext, name: &str| {
        let id = row(cx, &view, name);
        cx.update(|cx| view.update(cx, |v, cx| v.edit_config("Delete variable", cx, |ps| ps.features.retain(|f| f.id != id))));
        settle(cx, window, &view);
    };
    delete(cx, "pitch");
    accept(cx, window, &view);
    assert_eq!(list(cx, &view), "Sketch 1, Extrude 1, Sketch 2, Extrude 2");
    let depths = cx.update(|cx| {
        let ps = view.read(cx).studio(cx).unwrap();
        ps.features.iter().filter(|f| f.type_id == "extrude").map(|f| format!("{:?}", f.params.get("depth"))).collect::<Vec<_>>()
    });
    assert!(depths.len() == 2 && depths[0].contains("12 mm") && depths[1].contains("5 mm"), "{depths:?}");
    // Its own row.
    add_row(cx, window, &view, "gap");
    let gap = row(cx, &view, "gap");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(gap, w, cx))).unwrap();
    settle(cx, window, &view);
    delete(cx, "gap");
    assert!(cx.update(|cx| view.read(cx).edit.is_none()), "its dialog closes");
    assert_eq!(list(cx, &view), "Sketch 1, Extrude 1, Sketch 2, Extrude 2");
}

/// Nothing open: at the rollback bar, as before.
#[gpui::test]
fn a_variable_made_with_nothing_open_goes_to_the_bar(cx: &mut TestAppContext) {
    let (window, view) = table_open(cx, "vte-bar");
    add_row(cx, window, &view, "gap");
    assert_eq!(list(cx, &view), "#pitch, Sketch 1, Extrude 1, Sketch 2, Extrude 2, #gap");
    cx.update(|cx| {
        let (doc, tab) = (view.read(cx).doc.clone(), view.read(cx).tab);
        doc.update(cx, |d, cx| {
            d.edit_studio(tab, "Roll", cx, |ps| ps.rollback = Some(3));
        });
    });
    settle(cx, window, &view);
    add_row(cx, window, &view, "wall");
    assert_eq!(list(cx, &view), "#pitch, Sketch 1, Extrude 1, #wall, |, Sketch 2, Extrude 2, #gap");
}
