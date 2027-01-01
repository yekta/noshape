//! Variables made in the Variable table while a sketch or a feature is edited (user P0 12-29): each goes right above the
//! edited feature, in the order made, is computed at once, and the open sketch or dialog stays as it was.

use super::*;
use noshape_model::reference::FeatureId;
use noshape_model::ParamValue;
use gpui_kit::{MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, point};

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

/// `text` typed in a variable's `column` cell (name or value), and Enter.
fn set_cell(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>, column: &str, name: &str, text: &str) {
    let id = row(cx, view, name);
    let cell = format!("pvar-cell:pvar-{column}-{id}");
    let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(cell.clone().leak()).expect(&cell).center();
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

pub(super) fn cancel(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>) {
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

pub(super) fn doc_undo(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>, redo: bool) {
    cx.update(|cx| {
        let doc = view.read(cx).doc.clone();
        doc.update(cx, |d, cx| if redo { d.redo(cx) } else { d.undo(cx) });
    });
    settle(cx, window, view);
}

pub(super) fn failed(cx: &mut TestAppContext, view: &Entity<PartStudioView>) -> Vec<String> {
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

/// The list and the variables' values, undone one step at a time until `#gap` and `#gap_2` are gone.
fn undone(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>) -> Vec<(Option<f64>, Option<f64>)> {
    (0..9)
        .map_while(|_| {
            if cx.update(|cx| value(view.read(cx), "gap").is_none()) {
                return None;
            }
            doc_undo(cx, window, view, false);
            Some(cx.update(|cx| (value(view.read(cx), "gap"), value(view.read(cx), "gap_2"))))
        })
        .collect()
}

/// `#gap` = 4 mm and `#gap_2` = 8 mm made in the table while `open` is edited, nothing else changed.
fn two_rows_with_open(cx: &mut TestAppContext, name: &str, open: &str) -> (AnyWindowHandle, Entity<PartStudioView>) {
    let (window, view) = table_open(cx, name);
    edit(cx, window, &view, open);
    for (name, text) in [("gap", "4 mm"), ("gap_2", "#gap+#gap")] {
        add_row(cx, window, &view, name);
        set_value(cx, window, &view, name, text);
    }
    (window, view)
}

/// Live hm1229-var-insketch-b s98 to s113: the typed row is lit; a click in the empty row's Name cell takes the light away
/// at once, and the variable typed there is lit after Enter: its row is under the pointer.
#[gpui::test]
fn a_click_in_the_empty_row_takes_the_selected_variables_light_away(cx: &mut TestAppContext) {
    let (window, view) = table_open(cx, "vte-unlit");
    edit(cx, window, &view, "Sketch 1");
    add_row(cx, window, &view, "gap");
    set_value(cx, window, &view, "gap", "4 mm");
    let gap = row(cx, &view, "gap");
    let lit = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).related_features(cx));
    assert!(lit(cx).contains(&gap), "lit after Enter in its Value");
    let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("pvar-new").expect("the empty row").center();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
    draw(cx, window);
    assert!(lit(cx).is_empty(), "unlit by the click in the empty row");
    keys(cx, window, &["w", "enter"]);
    settle(cx, window, &view);
    assert_eq!(lit(cx), [row(cx, &view, "w")].into(), "the new variable lit");
    assert_eq!(list(cx, &view).matches('#').count(), 3, "pitch, gap and w");
}

/// Live hm1231-ps-varmark: a variable's row in the list is lit while the pointer is over its row in the table, whether a
/// cell is hovered, selected, opened or was typed in, and by nothing else: the cell keeps the keyboard, unlit.
#[gpui::test]
fn a_variable_is_lit_only_while_the_pointer_is_over_its_table_row(cx: &mut TestAppContext) {
    for open in [None, Some("Sketch 1"), Some("Extrude 1")] {
        let (window, view) = table_open(cx, "vte-lit-hover");
        if let Some(open) = open {
            edit(cx, window, &view, open);
        }
        for (name, value) in [("gap", "4 mm"), ("w", "6 mm")] {
            add_row(cx, window, &view, name);
            set_value(cx, window, &view, name, value);
        }
        let (gap, w) = (row(cx, &view, "gap"), row(cx, &view, "w"));
        let lit = |cx: &mut TestAppContext| cx.update(|cx| [gap, w].map(|f| view.read(cx).related_features(cx).contains(&f)));
        let cell = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui.pvar_cell.clone());
        let at = |cx: &mut TestAppContext, column: &str, f: FeatureId| {
            let cell = format!("pvar-cell:pvar-{column}-{f}");
            gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(cell.clone().leak()).expect(&cell).center()
        };
        let over_view = cx.update(|cx| view.read(cx).viewport.read(cx).view_bounds()).center();
        let go = |cx: &mut TestAppContext, to| {
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(to, None, Modifiers::default());
            draw(cx, window);
        };
        let press = |cx: &mut TestAppContext, to| {
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(to, Modifiers::default());
            draw(cx, window);
        };
        assert_eq!(lit(cx), [false, true], "{open:?}: after Enter in its Value");
        let typed = cell(cx);
        go(cx, over_view);
        assert_eq!((lit(cx), cell(cx)), ([false, false], typed), "{open:?}: typed, over the view, the cell still selected");
        let (gap_value, w_value) = (at(cx, "value", gap), at(cx, "value", w));
        go(cx, gap_value);
        assert_eq!(lit(cx), [true, false], "{open:?}: hovered");
        go(cx, w_value);
        assert_eq!(lit(cx), [false, true], "{open:?}: down to the next row");
        go(cx, gap_value);
        assert_eq!(lit(cx), [true, false], "{open:?}: and up again");
        for column in ["value", "name"] {
            let to = at(cx, column, gap);
            press(cx, to);
            assert_eq!(lit(cx), [true, false], "{open:?}: its {column} selected");
            go(cx, over_view);
            assert_eq!((lit(cx), cell(cx)), ([false, false], Some((format!("pvar-{column}-{gap}"), false))), "{open:?}: its {column} selected, over the view");
            go(cx, to);
            assert_eq!(lit(cx), [true, false], "{open:?}: back on its {column}");
        }
        press(cx, w_value);
        assert_eq!(lit(cx), [false, true], "{open:?}: another variable's cell");
        double_click_at(cx, window, gap_value);
        draw(cx, window);
        assert_eq!((lit(cx), cell(cx)), ([true, false], Some((format!("pvar-value-{gap}"), true))), "{open:?}: opened");
        go(cx, over_view);
        assert_eq!(lit(cx), [false, false], "{open:?}: opened, over the view");
    }
}

const ROW_BY_ROW: [(Option<f64>, Option<f64>); 4] = [(Some(4.), Some(0.)), (Some(4.), None), (Some(0.), None), (None, None)];

/// Live hm1229-var-insketch: after ✓ the first Undo is the sketch's, then each row's value and the row itself.
#[gpui::test]
fn undo_after_a_sketch_is_accepted_walks_back_through_the_variables_made_in_it(cx: &mut TestAppContext) {
    let (window, view) = two_rows_with_open(cx, "vte-walk-ok", "Sketch 1");
    accept(cx, window, &view);
    let mut steps = vec![(Some(4.), Some(8.))];
    steps.extend(ROW_BY_ROW);
    assert_eq!(undone(cx, window, &view), steps);
    assert_eq!(list(cx, &view), "#pitch, Sketch 1, Extrude 1, Sketch 2, Extrude 2");
}

/// Live hm1229-var-insketch-cancel: ✗ keeps the rows, and is no step: the first Undo takes the last value back.
#[gpui::test]
fn undo_after_a_sketch_is_cancelled_takes_the_last_variable_edit_back(cx: &mut TestAppContext) {
    let (window, view) = two_rows_with_open(cx, "vte-walk-cancel", "Sketch 1");
    cancel(cx, window, &view);
    assert_eq!(list(cx, &view), "#pitch, #gap, #gap_2, Sketch 1, Extrude 1, Sketch 2, Extrude 2");
    assert_eq!(undone(cx, window, &view), ROW_BY_ROW);
}

/// Live hm1229-var-insketch-cancel: Undo and Redo straight after a value and Enter stay in its cell.
#[gpui::test]
fn undo_keys_right_after_a_value_leave_the_variables_alone(cx: &mut TestAppContext) {
    let (window, view) = two_rows_with_open(cx, "vte-cell-keys", "Sketch 1");
    let made = list(cx, &view);
    for key in ["secondary-z", "secondary-z", "secondary-y", "secondary-y"] {
        keys(cx, window, &[key]);
        settle(cx, window, &view);
        assert_eq!(list(cx, &view), made, "{key}");
        assert_eq!(cx.update(|cx| (value(view.read(cx), "gap"), value(view.read(cx), "gap_2"))), (Some(4.), Some(8.)), "{key}");
    }
}

/// Live hm1229-var-inextrude: the same with a feature's dialog, its Depth taking one of the rows; ✗ is no step here too.
#[gpui::test]
fn undo_after_an_extrude_walks_back_through_the_variables_made_in_it(cx: &mut TestAppContext) {
    let (window, view) = two_rows_with_open(cx, "vte-walk-extrude", "Extrude 1");
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).expect("Extrude 1's dialog");
    cx.update(|cx| dialog.update(cx, |d, cx| d.set_value("depth", ParamValue::Expr(noshape_units::ExprValue::new("#gap_2")), cx)));
    settle(cx, window, &view);
    accept(cx, window, &view);
    assert_eq!(list(cx, &view), "#pitch, Sketch 1, #gap, #gap_2, Extrude 1, Sketch 2, Extrude 2");
    let mut steps = vec![(Some(4.), Some(8.))];
    steps.extend(ROW_BY_ROW);
    assert_eq!(undone(cx, window, &view), steps);
    assert_eq!(list(cx, &view), "#pitch, Sketch 1, Extrude 1, Sketch 2, Extrude 2");
    assert_eq!(failed(cx, &view), Vec::<String>::new());
    edit(cx, window, &view, "Extrude 1");
    add_row(cx, window, &view, "gap");
    set_value(cx, window, &view, "gap", "3 mm");
    cancel(cx, window, &view);
    assert_eq!(list(cx, &view), "#pitch, Sketch 1, #gap, Extrude 1, Sketch 2, Extrude 2");
    assert_eq!(undone(cx, window, &view), [(Some(0.), None), (None, None)]);
}

/// Live hm1229-var-insketch-cancel-b: in the open sketch Undo takes the same steps, Redo brings each back, a dimension
/// uses the last; ✗ then takes the dimension only.
#[gpui::test]
fn undo_and_redo_in_the_open_sketch_walk_through_the_variables(cx: &mut TestAppContext) {
    let (window, view) = two_rows_with_open(cx, "vte-walk-open", "Sketch 1");
    let before = lines(cx, &view);
    let made = list(cx, &view);
    let walk = |cx: &mut TestAppContext, redo: bool| {
        [(); 4].map(|_| {
            draft_undo(cx, window, &view, redo);
            assert_eq!(lines(cx, &view), before, "the sketch stays open");
            cx.update(|cx| (value(view.read(cx), "gap"), value(view.read(cx), "gap_2")))
        })
    };
    assert_eq!(walk(cx, false), ROW_BY_ROW);
    assert_eq!(walk(cx, true), [(Some(0.), None), (Some(4.), None), (Some(4.), Some(0.)), (Some(4.), Some(8.))]);
    assert_eq!(list(cx, &view), made);
    draw_line(cx, window, &view, (300., 200.), &["=", "#", "g", "a", "p", "_", "2", "enter"]);
    assert!(dimensions(cx, &view).iter().any(|d| (d - 0.008).abs() < 1e-9), "{:?}", dimensions(cx, &view));
    cancel(cx, window, &view);
    assert_eq!(list(cx, &view), made);
    assert_eq!(undone(cx, window, &view), ROW_BY_ROW);
}

/// Live hm1229-var-innew: a new sketch's ✓ is one step after its variables'; ✗ leaves the row and is none.
#[gpui::test]
fn undo_after_a_new_sketch_walks_back_through_the_variables_made_in_it(cx: &mut TestAppContext) {
    let (window, view) = table_open(cx, "vte-walk-new");
    sketch_in(cx, window, view.clone(), Tool::Line);
    for (name, text) in [("gap", "4 mm"), ("gap_2", "#gap+#gap")] {
        add_row(cx, window, &view, name);
        set_value(cx, window, &view, name, text);
    }
    draw_line(cx, window, &view, (300., 200.), &["=", "#", "g", "a", "p", "_", "2", "enter"]);
    accept(cx, window, &view);
    let bare = "#pitch, Sketch 1, Extrude 1, Sketch 2, Extrude 2";
    assert_eq!(list(cx, &view), format!("{bare}, #gap, #gap_2, Sketch 3"));
    doc_undo(cx, window, &view, false);
    assert_eq!(list(cx, &view), format!("{bare}, #gap, #gap_2"), "the sketch goes in one step");
    assert_eq!(undone(cx, window, &view), ROW_BY_ROW);
    assert_eq!(list(cx, &view), bare);
    sketch_in(cx, window, view.clone(), Tool::Line);
    add_row(cx, window, &view, "gap");
    set_value(cx, window, &view, "gap", "3 mm");
    cancel(cx, window, &view);
    assert_eq!(list(cx, &view), format!("{bare}, #gap"));
    assert_eq!(undone(cx, window, &view), [(Some(0.), None), (None, None)]);
}

/// The focused box: its label, text and selection.
fn focused(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>) -> String {
    let f = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap()["focus"].clone();
    format!("{} {} {}", f["label"].as_str().unwrap_or("-"), f["text"].as_str().unwrap_or("-"), f["selection"])
}

/// `#name` typed in the focused box opens Create variable with `shown` selected; the first Enter after `typed` takes the
/// value over, the second makes the variable, the keyboard back in the box (live hm1229-var-infield).
fn create_in_field(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>, name: &str, shown: &str, typed: &str) {
    let type_text = |cx: &mut TestAppContext, text: &str| {
        let letters: Vec<String> = text.chars().map(|c| if c == ' ' { "space".into() } else { c.to_string() }).collect();
        keys(cx, window, &letters.iter().map(String::as_str).collect::<Vec<_>>());
    };
    let before = list(cx, view);
    type_text(cx, &format!("#{name}"));
    keys(cx, window, &["enter"]);
    settle(cx, window, view);
    assert_eq!(focused(cx, window, view), format!("Value {shown} [0,{}]", shown.len()), "#{name}: the popup opens");
    type_text(cx, typed);
    keys(cx, window, &["enter"]);
    settle(cx, window, view);
    assert_eq!(focused(cx, window, view), format!("Value {typed} [0,{}]", typed.len()), "#{name}: the first Enter");
    assert_eq!(list(cx, view), before, "#{name}: nothing made yet");
    keys(cx, window, &["enter"]);
    settle(cx, window, view);
    let end = name.len() + 1;
    let box_now = focused(cx, window, view);
    assert!(box_now.ends_with(&format!(" #{name} [{end},{end}]")), "#{name}: back in the box: {box_now}");
    assert!(cx.update(|cx| view.read(cx).edit.is_some()), "#{name}: the dialog stays open");
}

/// The open sketch's newest dimension opened for editing, its text selected.
fn open_dimension(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>) {
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let units = v.doc.read(cx).session.doc.settings.units;
            let d = v.sketch_data(cx).expect("the open sketch");
            let id = d.sketch.constraints().map(|c| c.id).filter(|id| crate::sketch_mode::dimension_edit_text(&d, *id, &units).is_some()).last().expect("a dimension");
            v.open_dim_edit(id, w, cx);
        })
    })
    .unwrap();
    settle(cx, window, view);
}

/// Live hm1229-var-infield: a variable made from a field goes right before the open feature too, and is one Undo step with
/// its value, after the feature's own.
#[gpui::test]
fn a_variable_made_from_a_field_goes_right_above_the_open_feature_in_one_step(cx: &mut TestAppContext) {
    let (window, view) = table_open(cx, "vte-field");
    edit(cx, window, &view, "Sketch 1");
    draw_line(cx, window, &view, (300., 200.), &["7", "enter"]);
    open_dimension(cx, window, &view);
    create_in_field(cx, window, &view, "gap", "7 mm", "44 mm");
    assert_eq!(list(cx, &view), "#pitch, #gap, Sketch 1, Extrude 1, Sketch 2, Extrude 2");
    keys(cx, window, &["enter"]);
    accept(cx, window, &view);
    edit(cx, window, &view, "Extrude 1");
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).expect("Extrude 1's dialog");
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
    draw(cx, window);
    create_in_field(cx, window, &view, "deep", "10 mm", "5 mm");
    accept(cx, window, &view);
    sketch_in(cx, window, view.clone(), Tool::Line);
    draw_line(cx, window, &view, (300., 200.), &["9", "enter"]);
    open_dimension(cx, window, &view);
    create_in_field(cx, window, &view, "rim", "9 mm", "25 mm");
    keys(cx, window, &["enter"]);
    accept(cx, window, &view);
    let all = "#pitch, #gap, Sketch 1, #deep, Extrude 1, Sketch 2, Extrude 2";
    assert_eq!(list(cx, &view), format!("{all}, #rim, Sketch 3"));
    assert_eq!(cx.update(|cx| ["gap", "deep", "rim"].map(|n| value(view.read(cx), n))), [Some(44.), Some(5.), Some(25.)]);
    assert_eq!(failed(cx, &view), Vec::<String>::new());
    let depth = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Extrude 1").and_then(|f| f.params.expr("depth")).map(|e| e.text.clone())).unwrap();
    assert_eq!(depth(cx), "#deep");
    let mut walk = Vec::new();
    for _ in 0..6 {
        doc_undo(cx, window, &view, false);
        walk.push((list(cx, &view), depth(cx)));
    }
    let step = |l: &str, d: &str| (l.to_string(), d.to_string());
    let before = [
        step(&format!("{all}, #rim"), "#deep"),
        step(all, "#deep"),
        step(all, "10 mm"),
        step("#pitch, #gap, Sketch 1, Extrude 1, Sketch 2, Extrude 2", "10 mm"),
        step("#pitch, #gap, Sketch 1, Extrude 1, Sketch 2, Extrude 2", "10 mm"),
        step("#pitch, Sketch 1, Extrude 1, Sketch 2, Extrude 2", "10 mm"),
    ];
    assert_eq!(walk, before);
}

/// Live hm1229-var-undomix: lines and variables made in turns in an open sketch are undone in the order made, back to the
/// sketch as it was opened and no further; Redo brings them back one by one, all of them.
#[gpui::test]
fn undo_in_the_open_sketch_takes_lines_and_variables_in_the_order_made(cx: &mut TestAppContext) {
    let (window, view) = table_open(cx, "vte-mixed");
    edit(cx, window, &view, "Sketch 1");
    let state = |cx: &mut TestAppContext| (lines(cx, &view), cx.update(|cx| ["pitch", "gap", "gapsum"].map(|n| value(view.read(cx), n))));
    let mut made = vec![state(cx)];
    draw_line(cx, window, &view, (300., 200.), &[]);
    made.push(state(cx));
    add_row(cx, window, &view, "gap");
    made.push(state(cx));
    set_value(cx, window, &view, "gap", "4 mm");
    made.push(state(cx));
    draw_line(cx, window, &view, (560., 420.), &[]);
    made.push(state(cx));
    add_row(cx, window, &view, "gapsum");
    made.push(state(cx));
    set_value(cx, window, &view, "gapsum", "#gap+#pitch");
    made.push(state(cx));
    let n = made[0].0;
    assert_eq!(made.iter().map(|s| s.0 - n).collect::<Vec<_>>(), [0, 1, 1, 1, 2, 2, 2]);
    assert_eq!(made[6].1, [Some(31.), Some(4.), Some(35.)]);
    let mut undone: Vec<_> = (0..7).map(|_| { draft_undo(cx, window, &view, false); state(cx) }).collect();
    assert_eq!(undone.pop(), Some(made[0]), "the seventh Undo changes nothing");
    undone.reverse();
    assert_eq!(undone, made[..6]);
    let redone: Vec<_> = (0..6).map(|_| { draft_undo(cx, window, &view, true); state(cx) }).collect();
    assert_eq!(redone, made[1..]);
}

/// The document's own Undo, from another tab, closes the open sketch; it is no ✗, so Redo brings the value back.
#[gpui::test]
fn an_undo_from_elsewhere_that_closes_the_sketch_can_be_redone(cx: &mut TestAppContext) {
    let (window, view) = two_rows_with_open(cx, "vte-undo-elsewhere", "Sketch 1");
    let gap_2 = |cx: &mut TestAppContext| cx.update(|cx| value(view.read(cx), "gap_2"));
    doc_undo(cx, window, &view, false);
    assert!(cx.update(|cx| view.read(cx).edit.is_none()), "the sketch is closed");
    assert_eq!(gap_2(cx), Some(0.), "undone");
    doc_undo(cx, window, &view, true);
    assert_eq!(gap_2(cx), Some(8.), "redone");
}

/// Live hm1229-var-undocancel: ✗ after a partial Undo in an open sketch keeps the variable that wasn't undone, with its
/// value; what was undone and the sketch's lines are gone, and nothing can be redone. Undo first takes a step that changes nothing for each variable edit undone in the
/// sketch, then the value back.
#[gpui::test]
fn a_sketch_cancelled_after_some_undo_keeps_the_variables_not_undone(cx: &mut TestAppContext) {
    let (window, view) = table_open(cx, "vte-undocancel");
    let state = |cx: &mut TestAppContext| (list(cx, &view), cx.update(|cx| ["pitch", "gap", "gapsum"].map(|n| value(view.read(cx), n))));
    edit(cx, window, &view, "Sketch 1");
    let opened = lines(cx, &view);
    draw_line(cx, window, &view, (300., 200.), &[]);
    add_row(cx, window, &view, "gap");
    set_value(cx, window, &view, "gap", "4 mm");
    draw_line(cx, window, &view, (560., 420.), &[]);
    add_row(cx, window, &view, "gapsum");
    set_value(cx, window, &view, "gapsum", "#gap+#pitch");
    for _ in 0..3 {
        draft_undo(cx, window, &view, false);
    }
    cancel(cx, window, &view);
    let kept = state(cx);
    assert_eq!(kept.1, [Some(31.), Some(4.), None], "{}", kept.0);
    doc_undo(cx, window, &view, true);
    assert_eq!(state(cx), kept, "nothing to redo after the cancel");
    let values = |cx: &mut TestAppContext, redo: bool| -> Vec<_> { (0..3).map(|_| { doc_undo(cx, window, &view, redo); state(cx).1[1] }).collect() };
    assert_eq!(values(cx, false), [Some(4.), Some(4.), Some(0.)], "a step that changes nothing for each variable edit undone in the sketch, then the last value");
    assert_eq!(values(cx, true), [Some(4.); 3], "Redo takes the same three steps");
    assert_eq!(state(cx), kept);
    assert!(!cx.update(|cx| view.read(cx).doc.read(cx).session.can_redo()), "nothing more to redo");
    edit(cx, window, &view, "Sketch 1");
    assert_eq!(lines(cx, &view), opened, "the lines are gone");
}

/// Each tab has its own Redo (live2 hm1218-vars-a s118): an edit undone in a Variable Studio can be redone there whatever
/// was done in a sketch of a Part Studio since, and however the sketch was closed.
#[gpui::test]
fn closing_a_sketch_leaves_the_redo_of_other_tabs(cx: &mut TestAppContext) {
    use noshape_model::document::TabContent;
    let (window, view) = table_open(cx, "vte-other-redo");
    let (doc, own) = cx.update(|cx| (view.read(cx).doc.clone(), view.read(cx).tab));
    let mut studio = None;
    cx.update(|cx| {
        doc.update(cx, |d, cx| {
            d.edit_document_not_undoable("Insert tab", cx, |doc| {
                let len = noshape_model::variables::VariableDef {
                    name: "len".into(),
                    expr: noshape_units::ExprValue::new("20 mm"),
                    kind: Some(noshape_model::variables::VarKind::Length),
                    description: String::new(),
                    description_expr: false,
                    import: None,
                    other_values: Default::default(),
                };
                let vs = noshape_model::variables::VariableStudio { variables: vec![len], insert_into_all: true, ..Default::default() };
                studio = Some(doc.add_tab("Variable Studio 1", TabContent::VariableStudio(vs)));
            })
        })
    });
    let studio = studio.unwrap();
    let len = |cx: &mut TestAppContext| cx.update(|cx| match &doc.read(cx).session.doc.tab(studio).unwrap().content {
        TabContent::VariableStudio(vs) => vs.variables[0].expr.text.clone(),
        _ => unreachable!(),
    });
    let go_to = |cx: &mut TestAppContext, tab| cx.update(|cx| doc.update(cx, |d, _| d.session.active_tab = Some(tab)));
    let mut lost = Vec::new();
    for (i, done) in ["nothing", "a line", "a variable", "a variable undone"].into_iter().enumerate() {
        for ok in [false, true] {
            go_to(cx, studio);
            let typed = format!("{} mm", 30 + 2 * i + usize::from(ok));
            cx.update(|cx| doc.update(cx, |d, cx| d.edit_tab(studio, "Edit variable", cx, |c| {
                let TabContent::VariableStudio(vs) = c else { return };
                vs.variables[0].expr = noshape_units::ExprValue::new(&typed);
            })));
            doc_undo(cx, window, &view, false);
            assert_ne!(len(cx), typed, "undone in the Variable Studio");
            go_to(cx, own);
            edit(cx, window, &view, "Sketch 1");
            if done == "a line" {
                draw_line(cx, window, &view, (300., 200.), &[]);
            }
            if done.starts_with("a variable") {
                let name = format!("gap_{i}{}", usize::from(ok));
                add_row(cx, window, &view, &name);
                set_value(cx, window, &view, &name, "4 mm");
            }
            if done.ends_with("undone") {
                draft_undo(cx, window, &view, false);
            }
            if ok { accept(cx, window, &view) } else { cancel(cx, window, &view) }
            go_to(cx, studio);
            doc_undo(cx, window, &view, true);
            if len(cx) != typed {
                lost.push(format!("{done}, {}", if ok { "ok" } else { "cancel" }));
            }
        }
    }
    assert!(lost.is_empty(), "the Variable Studio's Redo is gone after: {lost:?}");
}

/// Live hm0101-sk-tabredo-cancel: a sketch with a line cancelled leaves the tab's own Redo too: what was undone before it
/// comes back. While the sketch is open, its own Undo is on and its Redo off.
#[gpui::test]
fn a_cancelled_sketch_leaves_its_own_tabs_redo(cx: &mut TestAppContext) {
    let (window, view) = table_open(cx, "vte-own-redo");
    let (doc, tab) = cx.update(|cx| (view.read(cx).doc.clone(), view.read(cx).tab));
    let before = list(cx, &view);
    cx.update(|cx| doc.update(cx, |d, cx| d.edit_studio(tab, "Rename", cx, |ps| ps.features.last_mut().unwrap().name = "Plate".into())));
    let renamed = list(cx, &view);
    assert_ne!(renamed, before);
    for new in [true, false] {
        doc_undo(cx, window, &view, false);
        assert_eq!(list(cx, &view), before, "undone");
        if new {
            sketch_in(cx, window, view.clone(), Tool::Line);
        } else {
            edit(cx, window, &view, "Sketch 1");
        }
        draw_line(cx, window, &view, (300., 200.), &[]);
        assert_eq!(cx.update(|cx| view.read(cx).draft_history_state()), (true, false), "the sketch's own Undo and Redo, new: {new}");
        cancel(cx, window, &view);
        assert_eq!(list(cx, &view), before, "the cancelled sketch is gone");
        assert!(cx.update(|cx| doc.read(cx).session.can_redo()), "Redo waits through the cancelled sketch, new: {new}");
        doc_undo(cx, window, &view, true);
        assert_eq!(list(cx, &view), renamed, "redone, new: {new}");
    }
}

/// Live hm1229-var-insketch, hm1229-var-insketch-cancel, hm1226-ptvert2 s42/s64: planes hidden with P in an open sketch
/// are the sketch's: Undo and Redo in it walk through them, ✗ shows them again and leaves no step, ✓ is one step with
/// them. A variable made meanwhile stays, its own step without the planes.
#[gpui::test]
fn planes_hidden_in_an_open_sketch_go_with_it(cx: &mut TestAppContext) {
    let (window, view) = table_open(cx, "vte-planes");
    let planes = [DatumPlane::Top, DatumPlane::Front, DatumPlane::Right].map(Reference::Plane);
    let hidden = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            let stored = v.studio(cx).map_or(0, |s| planes.iter().filter(|p| s.hidden_defaults.contains(p)).count());
            (stored, v.display.planes.iter().filter(|p| p.hidden && planes.contains(&p.reference)).count())
        })
    };
    let steps = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).doc.read(cx).session.undo_len());
    let press_p = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| {
            let focus = view.read(cx).focus.clone();
            w.focus(&focus, cx);
        })
        .unwrap();
        keys(cx, window, &["p"]);
        settle(cx, window, &view);
    };
    assert_eq!(hidden(cx), (0, 0), "(in the studio, drawn)");
    let before = steps(cx);
    edit(cx, window, &view, "Sketch 1");
    press_p(cx);
    assert_eq!((hidden(cx), steps(cx)), ((3, 3), before), "hidden, no step of the document's");
    draft_undo(cx, window, &view, false);
    assert_eq!(hidden(cx), (0, 0), "Undo in the sketch");
    draft_undo(cx, window, &view, true);
    assert_eq!(hidden(cx), (3, 3), "Redo in the sketch");
    add_row(cx, window, &view, "gap");
    set_value(cx, window, &view, "gap", "4 mm");
    assert_eq!(hidden(cx), (3, 3), "still hidden after a variable is made");
    cancel(cx, window, &view);
    assert_eq!((hidden(cx), steps(cx)), ((0, 0), before + 2), "shown again after the cancel, the variable's two steps left");
    assert_eq!(cx.update(|cx| value(view.read(cx), "gap")), Some(4.));
    doc_undo(cx, window, &view, false);
    assert_eq!((hidden(cx), cx.update(|cx| value(view.read(cx), "gap"))), ((0, 0), Some(0.)), "the first Undo is the value's");
    let before = steps(cx);
    edit(cx, window, &view, "Sketch 1");
    let opened = lines(cx, &view);
    press_p(cx);
    draw_line(cx, window, &view, (300., 200.), &[]);
    accept(cx, window, &view);
    assert_eq!((hidden(cx), steps(cx)), ((3, 3), before + 1), "accepted: one step");
    doc_undo(cx, window, &view, false);
    assert_eq!(hidden(cx), (0, 0), "that step undone shows them");
    doc_undo(cx, window, &view, true);
    assert_eq!(hidden(cx), (3, 3));
    edit(cx, window, &view, "Sketch 1");
    assert_eq!(lines(cx, &view), opened + 1);
}

/// Sketch 1 (open), Extrude 1 on it and Sketch 2, unused: a row's `hidden` in the list.
fn sketch_below_the_open_one(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<PartStudioView>) {
    let mut start: serde_json::Value = serde_json::from_str(START).unwrap();
    start["features"].as_array_mut().unwrap().truncate(3);
    let (window, view) = part_studio_from(cx, name, Some(start));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    settle(cx, window, &view);
    wait_until(cx, window, |cx| view.read(cx).display.bodies.len() == 1);
    edit(cx, window, &view, "Sketch 1");
    (window, view)
}

fn row_hidden(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>, name: &str) -> bool {
    let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    state["features"]["rows"].as_array().unwrap().iter().find(|r| r["name"] == name).expect(name)["hidden"].as_bool().unwrap()
}

/// Live hm1230-hideopen-sk1: Hide other sketches on a sketch below the open one hides the open one, a step of its
/// dialog: Undo shows it, Redo hides it, and after ✗ the next Undo takes the step before the dialog.
#[gpui::test]
fn sketches_hidden_in_an_open_sketch_are_a_step_of_it(cx: &mut TestAppContext) {
    let (window, view) = sketch_below_the_open_one(cx, "hide-others-open");
    let other = feature(cx, &view, "Sketch 2");
    let steps = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).doc.read(cx).session.undo_len());
    let rows = |cx: &mut TestAppContext| (row_hidden(cx, window, &view, "Sketch 1"), row_hidden(cx, window, &view, "Sketch 2"));
    let hide = |cx: &mut TestAppContext, keep| {
        cx.update(|cx| view.update(cx, |v, cx| v.hide_sketches(keep, cx)));
        settle(cx, window, &view);
    };
    let before = steps(cx);
    assert_eq!(rows(cx), (false, false));
    // Live's list says "Parts (0)": Extrude 1 comes after the open sketch.
    wait_until(cx, window, |cx| view.read(cx).display.bodies.is_empty());
    hide(cx, Some(other));
    assert_eq!((rows(cx), steps(cx)), ((true, false), before), "the open one, no step of the document's");
    draft_undo(cx, window, &view, false);
    assert_eq!(rows(cx), (false, false), "Undo in the sketch");
    draft_undo(cx, window, &view, true);
    assert_eq!(rows(cx), (true, false), "Redo in the sketch");
    // Hide all sketches takes the other one too, and hidden ones are no step again.
    hide(cx, None);
    hide(cx, None);
    draft_undo(cx, window, &view, false);
    assert_eq!(rows(cx), (true, false), "Undo of Hide all sketches");
    draft_undo(cx, window, &view, true);
    assert_eq!((rows(cx), steps(cx)), ((true, true), before));
    cancel(cx, window, &view);
    assert_eq!((rows(cx), steps(cx)), ((true, false), before), "as before the dialog: Sketch 1, used, hidden");
    edit(cx, window, &view, "Sketch 1");
    hide(cx, None);
    accept(cx, window, &view);
    assert_eq!((rows(cx), steps(cx)), ((true, true), before + 1), "one step with the sketch");
    doc_undo(cx, window, &view, false);
    assert_eq!(rows(cx), (true, false));
}

/// A press and release on a list row's name.
fn press_row(cx: &mut TestAppContext, window: AnyWindowHandle, name: &str, button: MouseButton) {
    press_named_row(cx, window, format!("feature:{name}"), button);
}

fn press_named_row(cx: &mut TestAppContext, window: AnyWindowHandle, name: String, button: MouseButton) {
    let name: &'static str = name.leak();
    let row = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(name).unwrap_or_else(|| panic!("the row {name}"));
    let position = point(row.origin.x + px(40.), row.center().y);
    let mut on = gpui_kit::VisualTestContext::from_window(window, cx);
    on.simulate_event(MouseMoveEvent { position, pressed_button: None, modifiers: Modifiers::default() });
    on.simulate_event(MouseDownEvent { button, position, modifiers: Modifiers::default(), click_count: 1, first_mouse: false });
    draw(cx, window);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(MouseUpEvent { button, position, modifiers: Modifiers::default(), click_count: 1 });
    draw(cx, window);
}

/// Live hm1230-hideopen-sk2: Hide in a plane's row menu, a sketch open, is the sketch's as P is.
#[gpui::test]
fn a_plane_hidden_by_its_row_in_an_open_sketch_goes_with_it(cx: &mut TestAppContext) {
    let (window, view) = sketch_below_the_open_one(cx, "hide-front-open");
    let steps = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).doc.read(cx).session.undo_len());
    let front = Reference::Plane(DatumPlane::Front);
    let hidden = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).display.planes.iter().find(|p| p.reference == front).expect("Front").hidden);
    let hide = |cx: &mut TestAppContext| {
        press_row(cx, window, "Front", MouseButton::Right);
        cx.update_window(window, |_, w, cx| {
            let menu = crate::os_menu::open_menu(cx).expect("Front's menu");
            assert!(menu.update(cx, |m, cx| m.choose("Hide", w, cx)), "Hide in {:?}", menu.read(cx).labels());
        })
        .unwrap();
        settle(cx, window, &view);
    };
    let before = steps(cx);
    hide(cx);
    assert_eq!((hidden(cx), steps(cx)), (true, before), "no step of the document's");
    draft_undo(cx, window, &view, false);
    assert!(!hidden(cx), "Undo in the sketch");
    draft_undo(cx, window, &view, true);
    assert!(hidden(cx), "Redo in the sketch");
    cancel(cx, window, &view);
    assert_eq!((hidden(cx), steps(cx)), (false, before), "shown again after the cancel");
    edit(cx, window, &view, "Sketch 1");
    hide(cx);
    accept(cx, window, &view);
    assert_eq!((hidden(cx), steps(cx)), (true, before + 1), "accepted: one step");
    doc_undo(cx, window, &view, false);
    assert!(!hidden(cx));
}

/// Live hm1230-hideopen-sk2: a sketch's row below the open sketch has no eye, one above it has.
#[gpui::test]
fn a_sketch_row_below_the_open_sketch_has_no_eye(cx: &mut TestAppContext) {
    let (window, view) = sketch_below_the_open_one(cx, "eye-below-open");
    let eye = |cx: &mut TestAppContext, name: &str| {
        let eye = format!("feat-eye-{:?}", feature(cx, &view, name));
        gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(eye.leak()).is_some()
    };
    assert_eq!((eye(cx, "Sketch 1"), eye(cx, "Sketch 2")), (true, false), "Sketch 1 open");
    cancel(cx, window, &view);
    edit(cx, window, &view, "Sketch 2");
    assert_eq!((eye(cx, "Sketch 1"), eye(cx, "Sketch 2")), (true, true), "Sketch 2 open");
}

/// Live hm1230-hideopen-ex2: with Extrude 1 open, neither Sketch 2's row below it nor Part 1's has an eye.
#[gpui::test]
fn rows_below_an_open_feature_and_the_parts_have_no_eye(cx: &mut TestAppContext) {
    let (window, view) = extrude_open(cx, "eye-extrude-open");
    let eyes = |cx: &mut TestAppContext| {
        settle(cx, window, &view);
        let part = cx.update(|cx| view.read(cx).display.bodies[0].id.clone());
        let sketches = ["Sketch 1", "Sketch 2"].map(|name| format!("feat-eye-{:?}", feature(cx, &view, name)));
        let [first, second] = sketches;
        let mut window = gpui_kit::VisualTestContext::from_window(window, cx);
        [first, second, format!("part-eye-{part}")].map(|eye| window.debug_bounds(eye.leak()).is_some())
    };
    assert_eq!(eyes(cx), [true, false, false], "Extrude 1 open: Sketch 1, Sketch 2, Part 1");
    let picks = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.read(cx).selected_refs());
    let before = picks(cx);
    assert!(!before.is_empty(), "the Extrude's region");
    press_row(cx, window, "Sketch 2", MouseButton::Left);
    press_named_row(cx, window, "part:Part 1".to_string(), MouseButton::Left);
    settle(cx, window, &view);
    assert_eq!(picks(cx), before, "a click on either row leaves the dialog's picks");
    cancel(cx, window, &view);
    assert_eq!(eyes(cx), [true, true, true], "closed");
    edit(cx, window, &view, "Sketch 2");
    assert_eq!(eyes(cx), [true, true, true], "Sketch 2 open");
}

fn part_eye(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>) -> Option<gpui_kit::Bounds<gpui_kit::Pixels>> {
    settle(cx, window, view);
    let part = cx.update(|cx| view.read(cx).display.bodies[0].id.clone());
    gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(format!("part-eye-{part}").leak())
}

fn press_part_eye(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>) {
    let position = part_eye(cx, window, view).expect("Part 1's eye").center();
    let mut on = gpui_kit::VisualTestContext::from_window(window, cx);
    on.simulate_event(MouseMoveEvent { position, pressed_button: None, modifiers: Modifiers::default() });
    on.simulate_click(position, Modifiers::default());
    settle(cx, window, view);
}

/// Live hm0101-parteye-open: a hidden part shows, with no eye, while the feature that makes it is open.
#[gpui::test]
fn a_hidden_part_shows_while_its_feature_is_open(cx: &mut TestAppContext) {
    let (window, view) = extrude_open(cx, "hidden-part-open");
    cancel(cx, window, &view);
    let steps = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).doc.read(cx).session.undo_len());
    let hidden = |cx: &mut TestAppContext| {
        settle(cx, window, &view);
        cx.update(|cx| view.read(cx).display.bodies[0].hidden)
    };
    press_part_eye(cx, window, &view);
    assert!(hidden(cx));
    let before = steps(cx);
    for close in [cancel, accept] {
        edit(cx, window, &view, "Extrude 1");
        wait_until(cx, window, |cx| !view.read(cx).display.bodies[0].hidden);
        assert_eq!((hidden(cx), part_eye(cx, window, &view)), (false, None), "open");
        close(cx, window, &view);
        wait_until(cx, window, |cx| view.read(cx).display.bodies[0].hidden);
        assert_eq!((hidden(cx), part_eye(cx, window, &view).is_some(), steps(cx)), (true, true, before), "closed");
        doc_undo(cx, window, &view, false);
        assert!(!hidden(cx), "Undo takes the Hide");
        doc_undo(cx, window, &view, true);
        assert!(hidden(cx));
    }
}

/// Live hm0101-parteye-other: a hidden part that the open feature doesn't make, or only changes, stays hidden with its
/// eye; the eye is a step of the dialog.
#[gpui::test]
fn a_hidden_part_of_another_feature_keeps_its_eye(cx: &mut TestAppContext) {
    let mut start: serde_json::Value = serde_json::from_str(START).unwrap();
    let fillet = serde_json::json!({ "type": "fillet", "name": "Fillet 1", "params": { "entities": ["edge through [20, 0, 10]"], "radius": "2 mm" } });
    start["features"].as_array_mut().unwrap().push(fillet);
    let (window, view) = part_studio_from(cx, "hidden-other-part", Some(start));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    settle(cx, window, &view);
    wait_until(cx, window, |cx| view.read(cx).display.bodies.len() == 2);
    let steps = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).doc.read(cx).session.undo_len());
    let hidden = |cx: &mut TestAppContext| {
        settle(cx, window, &view);
        cx.update(|cx| {
            let part = &view.read(cx).display.bodies[0];
            assert_eq!(part.name, "Part 1");
            part.hidden
        })
    };
    press_part_eye(cx, window, &view);
    assert!(hidden(cx));
    let before = steps(cx);
    for open in ["Extrude 2", "Fillet 1"] {
        edit(cx, window, &view, open);
        assert!(hidden(cx), "{open} open");
        press_part_eye(cx, window, &view);
        assert_eq!((hidden(cx), steps(cx)), (false, before), "{open}: its eye, no step of the document's");
        draft_undo(cx, window, &view, false);
        assert!(hidden(cx), "{open}: Undo");
        draft_undo(cx, window, &view, true);
        assert!(!hidden(cx), "{open}: Redo");
        cancel(cx, window, &view);
        assert_eq!((hidden(cx), steps(cx)), (true, before), "{open} cancelled");
        doc_undo(cx, window, &view, false);
        assert!(!hidden(cx), "{open}: Undo takes the Hide made before");
        doc_undo(cx, window, &view, true);
        assert!(hidden(cx));
    }
    // Live hm0101-parteye-ok.
    for open in ["Fillet 1", "Extrude 2"] {
        edit(cx, window, &view, open);
        press_part_eye(cx, window, &view);
        accept(cx, window, &view);
        assert_eq!((hidden(cx), steps(cx)), (false, before + 1), "{open}: one step with the dialog");
        doc_undo(cx, window, &view, false);
        assert!(hidden(cx), "{open}: Undo takes the dialog's Show");
        doc_undo(cx, window, &view, false);
        assert!(!hidden(cx), "{open}: and then the Hide made before");
        doc_undo(cx, window, &view, true);
        assert!(hidden(cx), "{open}: Redo hides it again");
    }
}

/// Live hm0101-parteye-open: a part's eye in an open sketch is a step of its dialog.
#[gpui::test]
fn a_parts_eye_in_an_open_sketch_is_a_step_of_it(cx: &mut TestAppContext) {
    let (window, view) = extrude_open(cx, "part-eye-sketch");
    cancel(cx, window, &view);
    let steps = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).doc.read(cx).session.undo_len());
    let hidden = |cx: &mut TestAppContext| {
        settle(cx, window, &view);
        cx.update(|cx| view.read(cx).display.bodies[0].hidden)
    };
    let before = steps(cx);
    edit(cx, window, &view, "Sketch 2");
    press_part_eye(cx, window, &view);
    assert_eq!((hidden(cx), steps(cx)), (true, before), "no step of the document's");
    draft_undo(cx, window, &view, false);
    assert!(!hidden(cx), "Undo");
    draft_undo(cx, window, &view, true);
    assert!(hidden(cx), "Redo");
    cancel(cx, window, &view);
    assert_eq!((hidden(cx), steps(cx)), (false, before), "shown again after the cancel");

    edit(cx, window, &view, "Sketch 2");
    press_part_eye(cx, window, &view);
    accept(cx, window, &view);
    assert_eq!((hidden(cx), steps(cx)), (true, before + 1), "one step with the sketch");
    doc_undo(cx, window, &view, false);
    assert!(!hidden(cx));
    doc_undo(cx, window, &view, true);
    assert!(hidden(cx));
}

/// Live hm0101-sketch-y: Y over a part while a sketch is open is a step of the sketch, as are the other ways to hide and
/// show; a click on the part's row chooses nothing, so Y over empty space then does nothing.
#[gpui::test]
fn hiding_in_an_open_sketch_is_a_step_of_it(cx: &mut TestAppContext) {
    let (window, view) = extrude_open(cx, "sketch-y");
    cancel(cx, window, &view);
    let steps = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).doc.read(cx).session.undo_len());
    let hidden = |cx: &mut TestAppContext| {
        settle(cx, window, &view);
        cx.update(|cx| {
            let d = &view.read(cx).display;
            (d.bodies[0].hidden, d.planes.iter().filter(|p| p.hidden).count())
        })
    };
    let y = |cx: &mut TestAppContext| {
        cx.update(|cx| view.update(cx, |v, _| v.hover = Some(Reference::Body(v.display.bodies[0].id.clone()))));
        keys(cx, window, &["y"]);
    };
    let planes = |cx: &mut TestAppContext| cx.update(|cx| view.update(cx, |v, cx| v.hide_planes(None, cx)));
    let all = |cx: &mut TestAppContext| cx.update(|cx| view.update(cx, |v, cx| v.show_everything(cx)));
    let can = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).draft_history_state());

    type Press<'a> = &'a dyn Fn(&mut TestAppContext);
    let ways: [(&str, Press, (bool, usize)); 2] = [("Hide all planes", &planes, (false, 3)), ("Y", &y, (true, 0))];
    let document = |cx: &mut TestAppContext| cx.update(|cx| { let d = view.read(cx).doc.read(cx); (d.can_undo(), d.can_redo()) });
    for (name, press, after) in ways {
        let before = steps(cx);
        // The first way's Undo leaves a Redo waiting for the second.
        let waiting = document(cx);
        assert_eq!(waiting.1, name == "Y", "{name}: a Redo waiting");
        edit(cx, window, &view, "Sketch 2");
        assert_eq!((hidden(cx), can(cx)), ((false, 0), (false, false)), "{name}: as opened");
        press(cx);
        assert_eq!((hidden(cx), steps(cx)), (after, before), "{name}: no step of the document's");
        draft_undo(cx, window, &view, false);
        assert_eq!(hidden(cx), (false, 0), "{name}: Undo");
        draft_undo(cx, window, &view, true);
        assert_eq!(hidden(cx), after, "{name}: Redo");
        cancel(cx, window, &view);
        assert_eq!((hidden(cx), steps(cx)), ((false, 0), before), "{name}: the sketch cancelled");
        assert_eq!(document(cx), waiting, "{name}: Undo and Redo as before the sketch");

        edit(cx, window, &view, "Sketch 2");
        press(cx);
        accept(cx, window, &view);
        assert_eq!((hidden(cx), steps(cx)), (after, before + 1), "{name}: one step with the sketch");

        edit(cx, window, &view, "Sketch 2");
        all(cx);
        assert_eq!((hidden(cx), steps(cx)), ((false, 0), before + 1), "{name}: Show all");
        draft_undo(cx, window, &view, false);
        assert_eq!(hidden(cx), after, "{name}: Undo after Show all");
        cancel(cx, window, &view);
        assert_eq!((hidden(cx), steps(cx)), (after, before + 1), "{name}: Show all cancelled");

        doc_undo(cx, window, &view, false);
        assert_eq!(hidden(cx), (false, 0), "{name}: one Undo");
    }

    edit(cx, window, &view, "Sketch 2");
    let part = cx.update(|cx| view.read(cx).display.bodies[0].id.clone());
    let row = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(format!("part-row-{part}").leak()).expect("Part 1's row").center();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(row, Modifiers::default());
    settle(cx, window, &view);
    assert!(cx.update(|cx| view.read(cx).selection.is_empty()), "the row chooses nothing");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(row, None, Modifiers::default());
    keys(cx, window, &["y"]);
    assert_eq!((hidden(cx), can(cx)), ((false, 0), (false, false)), "Y over the part's row (live hm0101-sk1menu)");
    cx.update(|cx| view.update(cx, |v, _| v.hover = None));
    keys(cx, window, &["y"]);
    assert_eq!((hidden(cx), can(cx)), ((false, 0), (false, false)), "Y over empty space");
}

/// The labels of a row's menu (Add comment left out: cloud), closed again.
fn row_menu(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>, name: &str) -> Vec<String> {
    press_row(cx, window, name, MouseButton::Right);
    let menu = cx.update(|cx| crate::os_menu::open_menu(cx)).unwrap_or_else(|| panic!("{name}'s menu"));
    let labels = cx.update(|cx| menu.read(cx).labels()).into_iter().filter(|l| l != "———").collect();
    cx.update(|cx| menu.update(cx, |_, cx| cx.emit(gpui_kit::DismissEvent)));
    settle(cx, window, view);
    labels
}

fn choose_in_row_menu(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>, name: &str, label: &str) {
    press_row(cx, window, name, MouseButton::Right);
    cx.update_window(window, |_, w, cx| {
        let menu = crate::os_menu::open_menu(cx).unwrap_or_else(|| panic!("{name}'s menu"));
        assert!(menu.update(cx, |m, cx| m.choose(label, w, cx)), "{label} in {:?}", menu.read(cx).labels());
    })
    .unwrap();
    settle(cx, window, view);
}

/// Live hm1230-hideopen-sk1, hm1231-hideopen-menus: the menus of the rows below the open sketch; a hidden sketch's has no
/// Show.
#[gpui::test]
fn the_rows_below_the_open_sketch_have_lives_menus(cx: &mut TestAppContext) {
    let (window, view) = sketch_below_the_open_one(cx, "menu-below-open");
    assert_eq!(row_menu(cx, window, &view, "Extrude 1"), ["Rename", "Suppress", "Dynamic suppression"]);
    assert_eq!(row_menu(cx, window, &view, "Sketch 2"), ["Rename", "Hide other sketches", "Hide all sketches", "Section view…", "Suppress", "Dynamic suppression"]);
    choose_in_row_menu(cx, window, &view, "Sketch 2", "Hide all sketches");
    assert_eq!(row_menu(cx, window, &view, "Sketch 2"), ["Rename", "Show all sketches", "Section view…", "Suppress", "Dynamic suppression"], "hidden");
    choose_in_row_menu(cx, window, &view, "Sketch 2", "Suppress");
    assert_eq!(row_menu(cx, window, &view, "Sketch 2"), ["Rename", "Show all sketches", "Section view…", "Unsuppress", "Dynamic suppression"], "hidden and suppressed");
}

/// Live hm0101-sk1menu: a sketch that only its use hides reads shown while a feature above it is open, for its user is
/// rolled back, and its menu hides sketches.
#[gpui::test]
fn a_used_sketch_below_the_open_feature_reads_shown(cx: &mut TestAppContext) {
    let (window, view) = part_studio_from(cx, "used-below-open", Some(serde_json::from_str(START).unwrap()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    settle(cx, window, &view);
    wait_until(cx, window, |cx| view.read(cx).display.bodies.len() == 2);
    let rows = |cx: &mut TestAppContext| (row_hidden(cx, window, &view, "Sketch 1"), row_hidden(cx, window, &view, "Sketch 2"));
    assert_eq!(rows(cx), (true, true), "by their use");
    for open in ["Sketch 1", "Extrude 1"] {
        edit(cx, window, &view, open);
        assert!(!rows(cx).1, "{open} open");
        let all = row_menu(cx, window, &view, "Sketch 2");
        assert!(all.contains(&"Hide all sketches".to_string()) && !all.contains(&"Show all sketches".to_string()), "{open} open: {all:?}");
        cancel(cx, window, &view);
        assert_eq!(rows(cx), (true, true), "{open} cancelled");
    }
    edit(cx, window, &view, "Sketch 1");
    choose_in_row_menu(cx, window, &view, "Sketch 2", "Hide all sketches");
    assert_eq!(rows(cx), (true, true), "Hide all sketches");
    draft_undo(cx, window, &view, false);
    assert_eq!(rows(cx), (false, false), "Undo");
    draft_undo(cx, window, &view, true);
    assert_eq!(rows(cx), (true, true), "Redo");
    cancel(cx, window, &view);
    edit(cx, window, &view, "Sketch 1");
    assert_eq!(rows(cx), (false, false), "nothing left of it after the cancel");
}

/// Live hm1231-hideopen-menus: Hide all sketches in the open sketch is one step of its dialog, the open sketch with it.
#[gpui::test]
fn hide_all_sketches_in_an_open_sketch_is_one_step(cx: &mut TestAppContext) {
    let (window, view) = sketch_below_the_open_one(cx, "hide-all-open");
    let steps = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).doc.read(cx).session.undo_len());
    let rows = |cx: &mut TestAppContext| (row_hidden(cx, window, &view, "Sketch 1"), row_hidden(cx, window, &view, "Sketch 2"));
    let before = steps(cx);
    choose_in_row_menu(cx, window, &view, "Sketch 2", "Hide all sketches");
    assert_eq!((rows(cx), steps(cx)), ((true, true), before), "no step of the document's");
    draft_undo(cx, window, &view, false);
    assert_eq!(rows(cx), (false, false), "Undo shows both");
    draft_undo(cx, window, &view, true);
    assert_eq!(rows(cx), (true, true), "Redo hides both");
    cancel(cx, window, &view);
    assert_eq!((rows(cx).1, steps(cx)), (false, before), "Sketch 2 shown again after the cancel");
    edit(cx, window, &view, "Sketch 1");
    choose_in_row_menu(cx, window, &view, "Sketch 2", "Hide all sketches");
    accept(cx, window, &view);
    assert_eq!((rows(cx).1, steps(cx)), (true, before + 1), "one step with the sketch");
    doc_undo(cx, window, &view, false);
    assert!(!rows(cx).1);
    doc_undo(cx, window, &view, true);
    assert!(rows(cx).1);
}

/// Live hm1231-hideopen-show: Show all sketches in the open sketch is one step of its dialog, the open sketch with it,
/// whether its use hid it (its row reads shown while open) or Hide all sketches did (its row reads hidden).
#[gpui::test]
fn show_all_sketches_in_an_open_sketch_is_one_step(cx: &mut TestAppContext) {
    let (window, view) = sketch_below_the_open_one(cx, "show-all-open");
    cancel(cx, window, &view);
    let steps = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).doc.read(cx).session.undo_len());
    let rows = |cx: &mut TestAppContext| (row_hidden(cx, window, &view, "Sketch 1"), row_hidden(cx, window, &view, "Sketch 2"));
    choose_in_row_menu(cx, window, &view, "Sketch 2", "Hide");
    assert_eq!(rows(cx), (true, true), "Sketch 1 by its use");
    let before = steps(cx);

    edit(cx, window, &view, "Sketch 1");
    assert_eq!(rows(cx), (false, true));
    choose_in_row_menu(cx, window, &view, "Sketch 2", "Show all sketches");
    assert_eq!((rows(cx), steps(cx)), ((false, false), before), "no step of the document's");
    accept(cx, window, &view);
    assert_eq!((rows(cx), steps(cx)), ((false, false), before + 1), "one step with the sketch");
    doc_undo(cx, window, &view, false);
    assert_eq!(rows(cx), (true, true));
    doc_undo(cx, window, &view, true);
    assert_eq!(rows(cx), (false, false));

    choose_in_row_menu(cx, window, &view, "Sketch 2", "Hide all sketches");
    let before = steps(cx);
    edit(cx, window, &view, "Sketch 1");
    assert_eq!(rows(cx), (true, true), "hidden by hand, it stays so as it opens");
    choose_in_row_menu(cx, window, &view, "Sketch 2", "Show all sketches");
    assert_eq!((rows(cx), steps(cx)), ((false, false), before));
    draft_undo(cx, window, &view, false);
    assert_eq!(rows(cx), (true, true), "Undo hides both");
    draft_undo(cx, window, &view, true);
    assert_eq!(rows(cx), (false, false), "Redo shows both");
    choose_in_row_menu(cx, window, &view, "Sketch 2", "Hide all sketches");
    assert_eq!(rows(cx), (true, true), "hidden beside the open dialog");
    choose_in_row_menu(cx, window, &view, "Sketch 2", "Show all sketches");
    assert_eq!((rows(cx), steps(cx)), ((false, false), before), "the open one too");
    cancel(cx, window, &view);
    assert_eq!((rows(cx), steps(cx)), ((true, true), before), "hidden again after the cancel");
    doc_undo(cx, window, &view, false);
    assert_eq!(rows(cx), (false, false), "the step before the dialog");
}

/// Live hm0101-sk2hides: in an open sketch Shift+H shows the sketch its use hid, K hides the mate connector, Hide all
/// planes the three planes, and Show all shows a part, a plane and a sketch at once, each one step that Undo, Redo and
/// the cancel take along.
#[gpui::test]
fn shift_h_k_and_show_all_in_an_open_sketch_are_one_step_each(cx: &mut TestAppContext) {
    let mut start: serde_json::Value = serde_json::from_str(START).unwrap();
    let rows = start["features"].as_array_mut().unwrap();
    rows.truncate(3);
    rows.insert(2, serde_json::json!({ "type": "mateConnector", "name": "Mate connector 1", "params": { "originQuery": ["vertex through [40, 20, 10]"] } }));
    let (window, view) = part_studio_from(cx, "sk2-hides", Some(start));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    settle(cx, window, &view);
    wait_until(cx, window, |cx| view.read(cx).display.bodies.len() == 1);
    let steps = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).doc.read(cx).session.undo_len());
    let front = Reference::Plane(DatumPlane::Front);
    // Hidden: Sketch 1, Mate connector 1, how many planes, Part 1.
    let hidden = |cx: &mut TestAppContext| {
        settle(cx, window, &view);
        let rows = (row_hidden(cx, window, &view, "Sketch 1"), row_hidden(cx, window, &view, "Mate connector 1"));
        cx.update(|cx| {
            let d = &view.read(cx).display;
            (rows.0, rows.1, d.planes.iter().filter(|p| p.hidden).count(), d.bodies[0].hidden)
        })
    };
    let press = |cx: &mut TestAppContext, key: &str| {
        cx.update_window(window, |_, w, cx| {
            let focus = view.read(cx).focus.clone();
            w.focus(&focus, cx);
        })
        .unwrap();
        keys(cx, window, &[key]);
    };
    let show_all = |cx: &mut TestAppContext| cx.update(|cx| view.update(cx, |v, cx| v.show_everything(cx)));
    type Press<'a> = &'a dyn Fn(&mut TestAppContext);
    type Hidden = (bool, bool, usize, bool);
    let hide_planes = |cx: &mut TestAppContext| cx.update(|cx| view.update(cx, |v, cx| v.hide_planes(None, cx)));
    let ways: [(&str, Press, [Hidden; 2]); 4] = [
        ("Shift+H", &|cx| press(cx, "shift-h"), [(true, false, 0, false), (false, false, 0, false)]),
        ("K", &|cx| press(cx, "k"), [(true, false, 0, false), (true, true, 0, false)]),
        ("Hide all planes", &hide_planes, [(true, false, 0, false), (true, false, 3, false)]),
        ("Show all", &show_all, [(true, false, 1, true), (false, false, 0, false)]),
    ];
    for (name, way, [opened, after]) in ways {
        if name == "Show all" {
            cx.update(|cx| view.update(cx, |v, cx| v.set_visibility(&[front.clone(), Reference::Body(v.display.bodies[0].id.clone())], true, cx)));
        }
        let before = steps(cx);
        edit(cx, window, &view, "Sketch 2");
        assert_eq!(hidden(cx), opened, "{name}: as opened");
        way(cx);
        assert_eq!((hidden(cx), steps(cx)), (after, before), "{name}: no step of the document's");
        draft_undo(cx, window, &view, false);
        assert_eq!(hidden(cx), opened, "{name}: Undo");
        draft_undo(cx, window, &view, true);
        assert_eq!(hidden(cx), after, "{name}: Redo");
        cancel(cx, window, &view);
        assert_eq!((hidden(cx), steps(cx)), (opened, before), "{name}: cancelled, no step left behind");
    }
}

fn extrude_open(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<PartStudioView>) {
    let (window, view) = sketch_below_the_open_one(cx, name);
    cancel(cx, window, &view);
    edit(cx, window, &view, "Extrude 1");
    wait_until(cx, window, |cx| view.read(cx).display.bodies.len() == 1);
    (window, view)
}

/// Live hm0101-ex2y and -ex2yb: Y in a reopened Extrude hides the sketch its active field holds, not the part under the
/// pointer, as a step of the dialog, also where its use had hidden it; a second Y does nothing.
#[gpui::test]
fn y_in_a_reopened_extrude_hides_its_sketch_not_the_part_under_the_pointer(cx: &mut TestAppContext) {
    let (window, view) = extrude_open(cx, "extrude-y");
    let sketch = cx.update(|cx| view.read(cx).edit.as_ref().unwrap().dialog.read(cx).active_refs()).into_iter().find_map(|r| match r {
        Reference::SketchRegion { sketch, .. } | Reference::Sketch(sketch) => Some(sketch),
        _ => None,
    });
    let sketch = sketch.expect("the active field holds the sketch's region");
    let name = cx.update(|cx| view.read(cx).studio(cx).unwrap().feature(sketch).expect("the sketch").name.clone());
    cancel(cx, window, &view);
    let steps = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).doc.read(cx).session.undo_len());
    let hidden = |cx: &mut TestAppContext| {
        settle(cx, window, &view);
        (row_hidden(cx, window, &view, &name), cx.update(|cx| view.read(cx).display.bodies[0].hidden))
    };
    let y = |cx: &mut TestAppContext| {
        cx.update(|cx| view.update(cx, |v, _| v.hover = Some(Reference::Body(v.display.bodies[0].id.clone()))));
        keys(cx, window, &["y"]);
    };
    let can = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).draft_history_state());

    for by_its_use in [true, false] {
        if !by_its_use {
            cx.update(|cx| view.update(cx, |v, cx| v.set_visibility(&[Reference::Sketch(sketch)], false, cx)));
        }
        let before = steps(cx);
        assert_eq!(hidden(cx), (by_its_use, false), "no dialog");
        edit(cx, window, &view, "Extrude 1");
        assert_eq!((hidden(cx), can(cx)), ((false, false), (false, false)), "as opened, hidden by its use {by_its_use}");
        y(cx);
        assert_eq!((hidden(cx), steps(cx)), ((true, false), before), "Y: the sketch, not the part");
        assert!(!cx.update(|cx| view.read(cx).edit.as_ref().unwrap().dialog.read(cx).active_refs().is_empty()), "the field keeps its region");
        y(cx);
        assert_eq!(hidden(cx), (true, false), "a second Y");
        draft_undo(cx, window, &view, false);
        assert_eq!((hidden(cx), can(cx)), ((false, false), (false, true)), "one Undo");
        draft_undo(cx, window, &view, true);
        assert_eq!(hidden(cx), (true, false), "Redo");
        cancel(cx, window, &view);
        assert_eq!((hidden(cx), steps(cx)), ((by_its_use, false), before), "cancelled");
    }

    let before = steps(cx);
    edit(cx, window, &view, "Extrude 1");
    y(cx);
    accept(cx, window, &view);
    assert_eq!((hidden(cx), steps(cx)), ((true, false), before + 1), "one step with the dialog");
    doc_undo(cx, window, &view, false);
    assert_eq!(hidden(cx), (false, false), "one Undo after it");
}

/// Live hm0101-ex2yb: in a new, empty Extrude Y hides the part under the pointer as a step of the dialog, but does nothing
/// with the pointer on the part's row.
#[gpui::test]
fn y_in_a_new_extrude_hides_the_part_under_the_pointer_but_not_from_its_row(cx: &mut TestAppContext) {
    let (window, view) = extrude_open(cx, "extrude-new-y");
    cancel(cx, window, &view);
    let steps = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).doc.read(cx).session.undo_len());
    let hidden = |cx: &mut TestAppContext| {
        settle(cx, window, &view);
        cx.update(|cx| (view.read(cx).display.bodies[0].hidden, view.read(cx).draft_history_state()))
    };
    let before = steps(cx);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    assert_eq!(hidden(cx), (false, (false, false)), "as opened");
    let part = cx.update(|cx| view.read(cx).display.bodies[0].id.clone());

    let row = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(format!("part-row-{part}").leak()).expect("Part 1's row").center();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(row, None, Modifiers::default());
    assert_eq!(cx.update(|cx| view.read(cx).hover.clone()), Some(Reference::Body(part.clone())), "the row is pointed at");
    keys(cx, window, &["y"]);
    assert_eq!(hidden(cx), (false, (false, false)), "Y over the row");

    // (A default plane's and the Origin's row the same: live hm0101-yrows.)
    for r in [Reference::Plane(DatumPlane::Right), Reference::Origin] {
        cx.update(|cx| view.update(cx, |v, cx| v.hover_from_row(&r, true, cx)));
        keys(cx, window, &["y"]);
        assert_eq!((hidden(cx), defaults_hidden(cx, &view)), ((false, (false, false)), vec![]), "Y over the row of {r:?}");
        cx.update(|cx| view.update(cx, |v, cx| v.hover_from_row(&r, false, cx)));
    }

    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(gpui_kit::point(gpui_kit::px(1.0), gpui_kit::px(1.0)), None, Modifiers::default());
    cx.update(|cx| view.update(cx, |v, _| v.hover = Some(Reference::Body(part))));
    keys(cx, window, &["y"]);
    assert_eq!(hidden(cx), (true, (true, false)), "Y over the part");
    draft_undo(cx, window, &view, false);
    assert_eq!(hidden(cx), (false, (false, true)), "Undo");
    draft_undo(cx, window, &view, true);
    assert_eq!(hidden(cx), (true, (true, false)), "Redo");
    cancel(cx, window, &view);
    assert_eq!((hidden(cx).0, steps(cx)), (false, before), "cancelled");
}

/// Live hm0101-yrows: with a sketch open Y over a default plane's or the Origin's row hides it, a step of the sketch that
/// its ✗ takes back.
#[gpui::test]
fn y_over_a_default_planes_row_hides_it_in_an_open_sketch(cx: &mut TestAppContext) {
    let (window, view) = extrude_open(cx, "sketch-y-rows");
    cancel(cx, window, &view);
    let rows = [Reference::Plane(DatumPlane::Right), Reference::Origin];
    edit(cx, window, &view, "Sketch 1");
    for (n, r) in rows.iter().enumerate() {
        cx.update(|cx| view.update(cx, |v, cx| v.hover_from_row(r, true, cx)));
        keys(cx, window, &["y"]);
        settle(cx, window, &view);
        assert_eq!(defaults_hidden(cx, &view), rows[..=n], "Y over the row of {r:?}");
        assert_eq!(cx.update(|cx| view.read(cx).draft_history_state()), (true, false), "a step of the sketch");
        cx.update(|cx| view.update(cx, |v, cx| v.hover_from_row(r, false, cx)));
    }
    draft_undo(cx, window, &view, false);
    assert_eq!(defaults_hidden(cx, &view), rows[..1], "one Undo");
    cancel(cx, window, &view);
    settle(cx, window, &view);
    assert_eq!(defaults_hidden(cx, &view), [], "cancelled");
}

/// Live hm0101-yrows: with its region taken out of a reopened Extrude, Y hides the sketch whose region is under the
/// pointer; ✗ brings everything back.
#[gpui::test]
fn y_in_an_extrude_emptied_of_its_region_hides_the_sketch_under_the_pointer(cx: &mut TestAppContext) {
    let (window, view) = extrude_open(cx, "extrude-emptied-y");
    let refs = cx.update(|cx| view.read(cx).edit.as_ref().unwrap().dialog.read(cx).active_refs());
    let region = refs.iter().find(|r| matches!(r, Reference::SketchRegion { .. })).expect("the sketch's region").clone();
    let Reference::SketchRegion { sketch, .. } = region else { unreachable!() };
    let name = cx.update(|cx| view.read(cx).studio(cx).unwrap().feature(sketch).expect("the sketch").name.clone());
    let hidden = |cx: &mut TestAppContext| {
        settle(cx, window, &view);
        row_hidden(cx, window, &view, &name)
    };
    cx.update(|cx| {
        let dialog = view.read(cx).edit.as_ref().unwrap().dialog.clone();
        dialog.update(cx, |d, cx| {
            let field = d.active_field().expect("its field").to_string();
            d.remove_picks(&field, &(0..refs.len()).collect::<Vec<_>>());
            cx.notify();
        });
    });
    assert!(cx.update(|cx| view.read(cx).edit.as_ref().unwrap().dialog.read(cx).active_refs().is_empty()), "the field is empty");
    assert!(!hidden(cx), "shown by the dialog");
    cx.update(|cx| view.update(cx, |v, _| v.hover = Some(region)));
    keys(cx, window, &["y"]);
    assert!(hidden(cx), "Y over the region");
    cancel(cx, window, &view);
    wait_until(cx, window, |cx| !view.read(cx).display.bodies.is_empty());
    assert_eq!(cx.update(|cx| view.read(cx).display.bodies.iter().filter(|b| !b.hidden).count()), 1, "cancelled: the part is back");
}

fn defaults_hidden(cx: &mut TestAppContext, view: &Entity<PartStudioView>) -> Vec<Reference> {
    cx.update(|cx| view.read(cx).studio(cx).unwrap().hidden_defaults.clone())
}

/// Live hm0101-ysel: with a part selected Y and Shift+Y go by the selection, whatever is under the pointer; each is one
/// step and clears the selection, which Undo doesn't bring back. What the pointer rests on stays lit.
#[gpui::test]
fn y_and_shift_y_go_by_the_selected_part_not_the_one_under_the_pointer(cx: &mut TestAppContext) {
    let (window, view) = part_studio_from(cx, "y-selected", Some(serde_json::from_str(START).unwrap()));
    wait_until(cx, window, |cx| view.read(cx).display.bodies.len() == 2);
    settle(cx, window, &view);
    let parts: Vec<_> = cx.update(|cx| view.read(cx).display.bodies.iter().map(|b| b.id.clone()).collect());
    let (one, two) = (Reference::Body(parts[0].clone()), Reference::Body(parts[1].clone()));
    let steps = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).doc.read(cx).session.undo_len());
    let hidden = |cx: &mut TestAppContext| {
        settle(cx, window, &view);
        cx.update(|cx| parts.iter().map(|p| view.read(cx).display.bodies.iter().find(|b| b.id == *p).expect("the part").hidden).collect::<Vec<_>>())
    };
    let row = |cx: &mut TestAppContext, part: usize| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(format!("part-row-{}", parts[part]).leak()).expect("the part's row").center();
    let point_at = |cx: &mut TestAppContext, at: gpui_kit::Point<gpui_kit::Pixels>| gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(at, None, Modifiers::default());
    let nothing = gpui_kit::point(gpui_kit::px(1.0), gpui_kit::px(1.0));
    let choose = |cx: &mut TestAppContext, part: usize| {
        let at = row(cx, part);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
        cx.executor().advance_clock(std::time::Duration::from_secs(1));
        settle(cx, window, &view);
    };
    let selected = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).selection.clone());
    let hover = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).hover.clone());

    for over in ["Part 2's row", "Part 2 in the view", "empty space"] {
        let before = steps(cx);
        choose(cx, 0);
        assert_eq!(selected(cx).as_slice(), std::slice::from_ref(&one), "{over}: Part 1 chosen");
        let at = if over == "Part 2's row" { row(cx, 1) } else { nothing };
        point_at(cx, at);
        if over == "Part 2 in the view" {
            cx.update(|cx| view.update(cx, |v, _| v.hover = Some(two.clone())));
        }
        let pointed = (over != "empty space").then(|| two.clone());
        assert_eq!(hover(cx), pointed, "{over}: under the pointer");
        keys(cx, window, &["y"]);
        assert_eq!((selected(cx), hover(cx)), (Vec::new(), pointed), "{over}: selected and lit after Y");
        assert_eq!((hidden(cx), steps(cx)), (vec![true, false], before + 1), "{over}: Y");
        doc_undo(cx, window, &view, false);
        assert_eq!((hidden(cx), selected(cx)), (vec![false, false], Vec::new()), "{over}: Undo");
    }

    cx.update(|cx| view.update(cx, |v, cx| v.set_visibility(std::slice::from_ref(&two), true, cx)));
    assert_eq!(hidden(cx), [false, true]);
    let before = steps(cx);
    choose(cx, 0);
    let at = row(cx, 1);
    point_at(cx, at);
    keys(cx, window, &["shift-y"]);
    assert_eq!((hidden(cx), selected(cx), steps(cx)), (vec![false, true], Vec::new(), before + 1), "Shift+Y: Part 2 stays hidden, a step all the same");
    doc_undo(cx, window, &view, false);
    assert_eq!(hidden(cx), [false, true], "its Undo changes nothing to see");
}

/// Live hm1230-hideopen-ex1: P with a feature's dialog open is a step of the dialog, as in an open sketch.
#[gpui::test]
fn planes_hidden_with_a_feature_open_go_with_its_dialog(cx: &mut TestAppContext) {
    let (window, view) = extrude_open(cx, "planes-extrude-open");
    let steps = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).doc.read(cx).session.undo_len());
    let hidden = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).display.planes.iter().filter(|p| p.hidden).count());
    let press_p = |cx: &mut TestAppContext| {
        cx.update(|cx| view.update(cx, |v, cx| v.toggle_default_planes(cx)));
        settle(cx, window, &view);
    };
    let before = steps(cx);
    press_p(cx);
    assert_eq!((hidden(cx), steps(cx)), (3, before), "no step of the document's");
    draft_undo(cx, window, &view, false);
    assert_eq!(hidden(cx), 0, "Undo in the dialog");
    draft_undo(cx, window, &view, true);
    assert_eq!(hidden(cx), 3, "Redo in the dialog");
    cancel(cx, window, &view);
    assert_eq!((hidden(cx), steps(cx)), (0, before), "shown again after the cancel");
    edit(cx, window, &view, "Extrude 1");
    press_p(cx);
    accept(cx, window, &view);
    assert_eq!((hidden(cx), steps(cx)), (3, before + 1), "accepted: one step");
    doc_undo(cx, window, &view, false);
    assert_eq!(hidden(cx), 0);
    doc_undo(cx, window, &view, true);
    assert_eq!(hidden(cx), 3);
}

/// Live hm0101-hidenew: P in a new Extrude's dialog goes with its cancel, and accepted one Undo takes both back.
#[gpui::test]
fn planes_hidden_in_a_new_features_dialog_are_one_step_with_it(cx: &mut TestAppContext) {
    let (window, view) = sketch_below_the_open_one(cx, "planes-new-extrude");
    cancel(cx, window, &view);
    let state = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            (v.display.planes.iter().filter(|p| p.hidden).count(), v.studio(cx).unwrap().features.len(), v.doc.read(cx).session.undo_len())
        })
    };
    let open = |cx: &mut TestAppContext| {
        let sketch = feature(cx, &view, "Sketch 1");
        view.update(cx, |v, _| v.selected_features = vec![sketch]);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
        settle(cx, window, &view);
        cx.update(|cx| view.update(cx, |v, cx| v.toggle_default_planes(cx)));
        settle(cx, window, &view);
    };
    let (_, features, steps) = state(cx);
    open(cx);
    assert_eq!((state(cx).0, state(cx).2), (3, steps), "no step of the document's");
    draft_undo(cx, window, &view, false);
    assert_eq!(state(cx).0, 0, "Undo in the dialog");
    draft_undo(cx, window, &view, true);
    assert_eq!(state(cx).0, 3, "Redo in the dialog");
    cancel(cx, window, &view);
    assert_eq!(state(cx), (0, features, steps), "cancelled");
    open(cx);
    accept(cx, window, &view);
    assert_eq!(state(cx), (3, features + 1, steps + 1), "accepted: one step");
    doc_undo(cx, window, &view, false);
    assert_eq!((state(cx).0, state(cx).1), (0, features), "one Undo takes both back");
    doc_undo(cx, window, &view, true);
    assert_eq!((state(cx).0, state(cx).1), (3, features + 1), "and one Redo brings both");
    doc_undo(cx, window, &view, false);
    let sketch = feature(cx, &view, "Sketch 1");
    view.update(cx, |v, _| v.selected_features = vec![sketch]);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| v.start_feature("extrude", w, cx));
    })
    .unwrap();
    settle(cx, window, &view);
    cx.update_window(window, |_, w, cx| {
        let dialog = view.read(cx).edit.as_ref().expect("the dialog").dialog.clone();
        dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx));
    })
    .unwrap();
    settle(cx, window, &view);
    keys(cx, window, &["p"]);
    settle(cx, window, &view);
    let depth = focused(cx, window, &view);
    assert!(depth.contains(" p ["), "P is typed into Depth: {depth}");
    assert_eq!(state(cx).0, 0, "and hides nothing (live hm1231-hideopen-show s206)");
}

/// Live hm0101-hidenew s109, hm1231-hideopen-show s158: the Escape that closes a row's menu closes the feature's dialog
/// too; an open sketch stays (hm1231-hideopen-menus s81).
#[gpui::test]
fn escape_in_a_rows_menu_closes_the_features_dialog_too(cx: &mut TestAppContext) {
    let (window, view) = extrude_open(cx, "escape-row-menu");
    let part = cx.update(|cx| view.read(cx).display.bodies[0].name.clone());
    for row in ["feature:Sketch 2".to_string(), "feature:Front".into(), format!("part:{part}")] {
        if cx.update(|cx| view.read(cx).edit.is_none()) {
            edit(cx, window, &view, "Extrude 1");
        }
        press_named_row(cx, window, row.clone(), MouseButton::Right);
        assert!(cx.update(|cx| crate::os_menu::open_menu(cx).is_some() && view.read(cx).edit.is_some()), "{row}'s menu beside the dialog");
        keys(cx, window, &["escape"]);
        settle(cx, window, &view);
        assert_eq!(cx.update(|cx| (crate::os_menu::open_menu(cx).is_some(), view.read(cx).edit.is_some())), (false, false), "{row}: (menu, dialog)");
    }
    edit(cx, window, &view, "Sketch 1");
    press_row(cx, window, "Sketch 2", MouseButton::Right);
    assert!(cx.update(|cx| crate::os_menu::open_menu(cx).is_some()), "the menu in the sketch");
    keys(cx, window, &["escape"]);
    settle(cx, window, &view);
    assert_eq!(cx.update(|cx| (crate::os_menu::open_menu(cx).is_some(), view.read(cx).sketch.is_some())), (false, true), "(menu, sketch)");
}

/// Live hm0101-rowesc s83-s87: a right-click on the open feature's own row opens no menu and changes nothing but the
/// keyboard, which leaves the fields; Escape then closes the dialog.
#[gpui::test]
fn the_open_features_own_row_has_no_menu(cx: &mut TestAppContext) {
    let (window, view) = extrude_open(cx, "own-row-menu");
    let focus = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["focus"]["kind"].clone()).unwrap();
    assert_eq!(focus(cx), "field", "a field of the dialog has the keyboard");
    let before = field_texts(cx, &view, "Extrude 1", "depth");
    press_row(cx, window, "Extrude 1", MouseButton::Right);
    settle(cx, window, &view);
    assert_eq!(cx.update(|cx| (crate::os_menu::open_menu(cx).is_some(), view.read(cx).edit.is_some())), (false, true), "(menu, dialog)");
    assert_eq!((focus(cx), field_texts(cx, &view, "Extrude 1", "depth")), ("none".into(), before), "the keyboard, the Depth");
    keys(cx, window, &["escape"]);
    settle(cx, window, &view);
    assert!(cx.update(|cx| view.read(cx).edit.is_none()), "Escape closes the dialog");
    press_row(cx, window, "Extrude 1", MouseButton::Right);
    assert!(cx.update(|cx| crate::os_menu::open_menu(cx).is_some()), "with no dialog the row has its menu");
}

/// Live hm0101-rowown: nor has the row of a new Extrude, of a reopened sketch or of a new one. One Escape then closes the
/// Extrude; the sketches stay open.
#[gpui::test]
fn the_row_of_a_new_feature_or_an_open_sketch_has_no_menu(cx: &mut TestAppContext) {
    let (window, view) = sketch_below_the_open_one(cx, "own-row-others");
    let state = |cx: &mut TestAppContext| cx.update(|cx| (crate::os_menu::open_menu(cx).is_some(), view.read(cx).edit.is_some(), view.read(cx).sketch.is_some()));
    let press_then_escape = |cx: &mut TestAppContext, name: &str| {
        press_row(cx, window, name, MouseButton::Right);
        settle(cx, window, &view);
        let pressed = state(cx);
        keys(cx, window, &["escape"]);
        settle(cx, window, &view);
        (pressed, state(cx))
    };
    let stays = ((false, true, true), (false, true, true));
    assert_eq!(press_then_escape(cx, "Sketch 1"), stays, "the reopened sketch: (menu, dialog, sketch) after the press, after Escape");
    cancel(cx, window, &view);
    let start = |cx: &mut TestAppContext, tool: &'static str| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature(tool, w, cx))).unwrap();
        settle(cx, window, &view);
    };
    start(cx, "extrude");
    assert_eq!(press_then_escape(cx, "new"), ((false, true, false), (false, false, false)), "a new Extrude");
    cx.update(|cx| view.update(cx, |v, _| v.selection = vec![Reference::Plane(DatumPlane::Right)]));
    start(cx, "sketch");
    wait_until(cx, window, |cx| view.read(cx).sketch.is_some() && !view.read(cx).ui_busy());
    assert_eq!(press_then_escape(cx, "new"), stays, "a new sketch");
}

/// Live (behaviours "Right-click inside an open Extrude dialog"): the Escape that closes a field's menu cancels the
/// dialog too; the press that closes it leaves the dialog open.
#[gpui::test]
fn escape_in_a_fields_menu_closes_the_dialog_too(cx: &mut TestAppContext) {
    let (window, view) = extrude_open(cx, "escape-field-menu");
    for (field, first) in [("cbl-hasDraft", "Convert to expression"), ("chip-entities-0", "Clear all")] {
        if cx.update(|cx| view.read(cx).edit.is_none()) {
            edit(cx, window, &view, "Extrude 1");
        }
        let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(field).unwrap_or_else(|| panic!("no {field}")).center();
        let press = |cx: &mut TestAppContext, button: MouseButton, at: gpui_kit::Point<gpui_kit::Pixels>| {
            let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
            vcx.simulate_mouse_move(at, None, Modifiers::default());
            vcx.simulate_mouse_down(at, button, Modifiers::default());
            vcx.simulate_mouse_up(at, button, Modifiers::default());
            draw(cx, window);
        };
        let state = |cx: &mut TestAppContext| cx.update(|cx| (crate::os_menu::open_menu(cx).is_some(), view.read(cx).edit.is_some()));
        press(cx, MouseButton::Right, at);
        let labels = cx.update(|cx| crate::os_menu::open_labels(cx));
        assert_eq!(labels.first().map(String::as_str), Some(first), "{field}'s menu");
        press(cx, MouseButton::Left, point(px(900.), px(700.)));
        settle(cx, window, &view);
        assert_eq!(state(cx), (false, true), "{field}, a press beside: (menu, dialog)");
        press(cx, MouseButton::Right, at);
        assert_eq!(state(cx), (true, true), "{field}'s menu again");
        keys(cx, window, &["escape"]);
        settle(cx, window, &view);
        assert_eq!(state(cx), (false, false), "{field}, Escape: (menu, dialog)");
    }
}

/// Live hm1230-hideopen-ex2: Hide in Front's row menu with a feature's dialog open is a step of the dialog too.
#[gpui::test]
fn a_plane_hidden_by_its_row_with_a_feature_open_goes_with_its_dialog(cx: &mut TestAppContext) {
    let (window, view) = extrude_open(cx, "plane-row-extrude-open");
    let steps = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).doc.read(cx).session.undo_len());
    let hidden = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).display.planes.iter().filter(|p| p.hidden).count());
    let before = steps(cx);
    choose_in_row_menu(cx, window, &view, "Front", "Hide");
    assert_eq!((hidden(cx), steps(cx)), (1, before), "no step of the document's");
    draft_undo(cx, window, &view, false);
    assert_eq!(hidden(cx), 0, "Undo in the dialog");
    draft_undo(cx, window, &view, true);
    assert_eq!(hidden(cx), 1, "Redo in the dialog");
    cancel(cx, window, &view);
    assert_eq!((hidden(cx), steps(cx)), (0, before), "shown again after the cancel");
    edit(cx, window, &view, "Extrude 1");
    choose_in_row_menu(cx, window, &view, "Front", "Hide");
    accept(cx, window, &view);
    assert_eq!((hidden(cx), steps(cx)), (1, before + 1), "accepted: one step");
    doc_undo(cx, window, &view, false);
    assert_eq!(hidden(cx), 0);
}

/// Live hm1230-hideopen-ex1: the open extrude's own sketch, shown for it, is hidden by Hide other sketches as a step of the
/// dialog; the next dialog shows it again.
#[gpui::test]
fn hide_other_sketches_takes_the_open_features_own_sketch(cx: &mut TestAppContext) {
    let (window, view) = extrude_open(cx, "own-sketch-extrude-open");
    let steps = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).doc.read(cx).session.undo_len());
    let rows = |cx: &mut TestAppContext| (row_hidden(cx, window, &view, "Sketch 1"), row_hidden(cx, window, &view, "Sketch 2"));
    let before = steps(cx);
    assert_eq!(rows(cx), (false, false));
    choose_in_row_menu(cx, window, &view, "Sketch 2", "Hide other sketches");
    assert_eq!((rows(cx), steps(cx)), ((true, false), before), "no step of the document's");
    draft_undo(cx, window, &view, false);
    assert_eq!(rows(cx), (false, false), "Undo in the dialog");
    draft_undo(cx, window, &view, true);
    assert_eq!(rows(cx), (true, false), "Redo in the dialog");
    choose_in_row_menu(cx, window, &view, "Sketch 2", "Hide all sketches");
    assert_eq!(rows(cx), (true, true), "the one below too");
    draft_undo(cx, window, &view, false);
    assert_eq!(rows(cx), (true, false));
    cancel(cx, window, &view);
    assert_eq!((rows(cx), steps(cx)), ((true, false), before), "Sketch 1, used, is hidden with no dialog open");
    edit(cx, window, &view, "Extrude 1");
    assert_eq!(rows(cx), (false, false), "shown for the next dialog");
    choose_in_row_menu(cx, window, &view, "Sketch 2", "Hide other sketches");
    accept(cx, window, &view);
    assert_eq!((rows(cx), steps(cx)), ((true, false), before + 1));
    doc_undo(cx, window, &view, false);
    assert_eq!(rows(cx), (true, false), "one step with nothing to see");
    edit(cx, window, &view, "Extrude 1");
    assert_eq!(rows(cx), (false, false));
}

/// Live hm1230-hideopen-ex1: the menus of a part's row and of the sketch below, Extrude 1 open.
#[gpui::test]
fn the_rows_with_a_feature_open_have_lives_menus(cx: &mut TestAppContext) {
    let (window, view) = extrude_open(cx, "menus-extrude-open");
    assert_eq!(row_menu(cx, window, &view, "Sketch 2"), ["Rename", "Hide other sketches", "Hide all sketches", "Suppress", "Dynamic suppression", "Zoom to selection", "Clear selection"]);
    let part = cx.update(|cx| view.read(cx).display.bodies[0].name.clone());
    press_named_row(cx, window, format!("part:{part}"), MouseButton::Right);
    let labels: Vec<String> = cx.update(|cx| crate::os_menu::open_labels(cx)).into_iter().filter(|l| l != "———").collect();
    assert_eq!(labels, ["Where used…", "Zoom to selection"]);
}

/// Live hm1229-var-insketch s129, mistake-var-circular-self s10: a variable whose new value doesn't evaluate keeps the
/// last good one in its red row.
#[gpui::test]
fn a_variable_that_stops_evaluating_keeps_its_last_value_in_its_row(cx: &mut TestAppContext) {
    let (window, view) = table_open(cx, "vte-last-good");
    let name = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            let f = v.studio(cx).unwrap().features.iter().find(|f| f.params.text("name") == "gapsum").cloned().expect("#gapsum");
            v.shown_feature_name(&f, cx)
        })
    };
    edit(cx, window, &view, "Sketch 1");
    add_row(cx, window, &view, "gapsum");
    set_value(cx, window, &view, "gapsum", "#pitch+4 mm");
    assert_eq!((name(cx), failed(cx, &view).len()), ("#gapsum = 35 mm".into(), 0));
    set_value(cx, window, &view, "gapsum", "d");
    assert_eq!((name(cx), failed(cx, &view).len()), ("#gapsum = 35 mm".into(), 1), "red, the last good value");
    set_value(cx, window, &view, "gapsum", "5 mm");
    assert_eq!((name(cx), failed(cx, &view).len()), ("#gapsum = 5 mm".into(), 0));
}

/// Live hm1229-var-infield s106/s108: Value in Create variable lists units and functions for what is typed, as a
/// feature's own field; Escape closes only the list, and with nothing to insert Enter takes the value over.
#[gpui::test]
fn create_variables_value_lists_units_and_functions(cx: &mut TestAppContext) {
    let (window, view) = table_open(cx, "vte-value-list");
    edit(cx, window, &view, "Extrude 1");
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).expect("Extrude 1's dialog");
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["#", "d", "e", "e", "p", "enter"]);
    settle(cx, window, &view);
    let offered = |cx: &mut TestAppContext| cx.update(|cx| dialog.read(cx).ui_list().map(|l| l["rows"].clone()));
    assert_eq!(offered(cx), None, "no list before anything is typed");
    keys(cx, window, &["4", "4", "space", "m", "m"]);
    assert_eq!(offered(cx), Some(serde_json::json!(["mm", "max(", "min("])));
    keys(cx, window, &["escape"]);
    assert_eq!((offered(cx), focused(cx, window, &view)), (None, "Value 44 mm [5,5]".into()), "Escape closes only the list");
    keys(cx, window, &["secondary-a", "4", "4", "space", "m", "m", "enter"]);
    settle(cx, window, &view);
    assert_eq!((offered(cx), focused(cx, window, &view)), (None, "Value 44 mm [0,5]".into()), "Enter takes the value over");
    keys(cx, window, &["4", "4", "space", "m", "m", "down", "enter"]);
    settle(cx, window, &view);
    assert!(focused(cx, window, &view).starts_with("Value 44 max("), "the list's second row: {}", focused(cx, window, &view));
    assert_eq!(list(cx, &view), "#pitch, Sketch 1, Extrude 1, Sketch 2, Extrude 2", "nothing made yet");
    keys(cx, window, &["secondary-a", "5", "space", "m", "m", "enter", "enter"]);
    settle(cx, window, &view);
    assert_eq!(list(cx, &view), "#pitch, Sketch 1, #deep, Extrude 1, Sketch 2, Extrude 2");
}

/// The open draft's text in `field` and in the dialog's box for it, then the document's own.
fn field_texts(cx: &mut TestAppContext, view: &Entity<PartStudioView>, name: &str, field: &str) -> [String; 3] {
    cx.update(|cx| {
        let v = view.read(cx);
        let d = v.edit.as_ref().expect("the dialog").dialog.read(cx);
        let text = |f: &noshape_model::partstudio::Feature| f.params.expr(field).map(|e| e.text.clone()).unwrap_or_default();
        let stored = v.studio(cx).unwrap().features.iter().find(|f| f.name == name).map(text).unwrap_or_default();
        [text(&d.feature), d.shown_text(field, cx).unwrap_or_default(), stored]
    })
}

fn set_field(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>, field: &str, text: &str) {
    cx.update_window(window, |_, w, cx| {
        let dialog = view.read(cx).edit.as_ref().expect("the dialog").dialog.clone();
        dialog.update(cx, |d, cx| d.set_expr_text(field, text, w, cx));
    })
    .unwrap();
    settle(cx, window, view);
}

/// Whether the open dialog's title is red, and whether its ✓ is off.
fn title_and_ok(cx: &mut TestAppContext, view: &Entity<PartStudioView>) -> (bool, bool) {
    cx.update(|cx| {
        let d = view.read(cx).edit.as_ref().expect("the dialog").dialog.read(cx);
        (d.title_red(), d.ok_blocked())
    })
}

fn bodies(cx: &mut TestAppContext, view: &Entity<PartStudioView>) -> usize {
    cx.update(|cx| view.read(cx).display.bodies.len())
}

/// Live hm1229-var-renopen, -undo: a new Extrude keeps the "#a" typed in it when the table renames a: an error, no part, ✓
/// off. Undo takes the rename back, then the depth; Redo the other way.
#[gpui::test]
fn a_new_extrude_keeps_the_typed_name_of_a_renamed_variable(cx: &mut TestAppContext) {
    let (window, view) = table_open(cx, "vte-rename-new");
    let like = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Extrude 2").unwrap().params.clone());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    settle(cx, window, &view);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).expect("the dialog");
    for id in ["entities", "operationType"] {
        cx.update(|cx| dialog.update(cx, |d, cx| d.set_value(id, like.get(id).expect(id).clone(), cx)));
        settle(cx, window, &view);
    }
    set_field(cx, window, &view, "depth", "25 mm");
    assert_eq!((bodies(cx, &view), title_and_ok(cx, &view)), (3, (false, false)));
    set_field(cx, window, &view, "depth", "#pitch");
    let seen = |cx: &mut TestAppContext| (field_texts(cx, &view, "", "depth")[..2].to_vec(), bodies(cx, &view), title_and_ok(cx, &view));
    let (typed, before) = (vec!["#pitch".to_string(); 2], vec!["25 mm".to_string(); 2]);
    assert_eq!(seen(cx), (typed.clone(), 3, (false, false)));
    set_cell(cx, window, &view, "name", "pitch", "gap");
    let broken = (typed.clone(), 2, (true, true));
    assert_eq!(seen(cx), broken, "renamed");
    draft_undo(cx, window, &view, false);
    assert_eq!(seen(cx), (typed.clone(), 3, (false, false)), "the rename undone");
    assert!(cx.update(|cx| value(view.read(cx), "pitch").is_some()));
    draft_undo(cx, window, &view, false);
    assert_eq!(seen(cx), (before, 3, (false, false)), "the depth undone");
    draft_undo(cx, window, &view, true);
    assert_eq!(seen(cx), (typed, 3, (false, false)), "the depth again");
    draft_undo(cx, window, &view, true);
    assert_eq!(seen(cx), broken, "the rename again");
}

/// Live hm1229-var-renopened, -2: an accepted "#a", its dialog open and the field untouched, follows the rename and ✓ keeps
/// it; "#b/2" typed there breaks at the next rename, and ✗ leaves the stored one healthy.
#[gpui::test]
fn an_untouched_field_follows_a_rename_and_a_typed_one_does_not(cx: &mut TestAppContext) {
    let (window, view) = table_open(cx, "vte-rename-edit");
    edit(cx, window, &view, "Extrude 1");
    set_field(cx, window, &view, "depth", "#pitch");
    accept(cx, window, &view);
    edit(cx, window, &view, "Extrude 1");
    let seen = |cx: &mut TestAppContext| (field_texts(cx, &view, "Extrude 1", "depth"), title_and_ok(cx, &view));
    let all = |t: &str| [t; 3].map(str::to_string);
    set_cell(cx, window, &view, "name", "pitch", "gap");
    assert_eq!(seen(cx), (all("#gap"), (false, false)));
    draft_undo(cx, window, &view, false);
    assert_eq!(seen(cx), (all("#pitch"), (false, false)), "the rename undone");
    draft_undo(cx, window, &view, true);
    assert_eq!(seen(cx), (all("#gap"), (false, false)), "and again");
    accept(cx, window, &view);
    assert_eq!(failed(cx, &view), Vec::<String>::new());
    edit(cx, window, &view, "Extrude 1");
    assert_eq!(seen(cx), (all("#gap"), (false, false)), "✓ kept the new name");
    let shown = bodies(cx, &view);
    set_field(cx, window, &view, "depth", "#gap/2");
    set_cell(cx, window, &view, "name", "gap", "rim");
    assert_eq!(seen(cx), (["#gap/2", "#gap/2", "#rim"].map(str::to_string), (true, true)));
    assert_eq!(bodies(cx, &view), shown - 1, "its part is gone");
    cancel(cx, window, &view);
    assert_eq!((failed(cx, &view), bodies(cx, &view)), (Vec::new(), 2));
    edit(cx, window, &view, "Extrude 1");
    assert_eq!(seen(cx), (all("#rim"), (false, false)));
}

/// "#a" stored, its dialog opened and a renamed b: every unchanged way out keeps "#b" and its size (live
/// hm1231-var-renopened stores the dead "#a" once Depth was clicked and left) and is no Undo step: one Undo takes the rename back.
#[gpui::test]
fn an_unchanged_dialog_keeps_a_variables_new_name_and_is_no_undo_step(cx: &mut TestAppContext) {
    let (window, view) = table_open(cx, "vte-rename-unchanged");
    let top = |cx: &mut TestAppContext| {
        let tops = |v: &PartStudioView| v.display.bodies.iter().filter_map(|b| b.bounds).map(|(_, hi)| (hi.z * 1e6).round() as i64).max();
        cx.update(|cx| tops(view.read(cx))).expect("a body")
    };
    let steps = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).doc.read(cx).session.undo_len());
    let texts = |cx: &mut TestAppContext| field_texts(cx, &view, "Extrude 1", "depth");
    let all = |t: &str| [t; 3].map(str::to_string);
    let low = top(cx);
    edit(cx, window, &view, "Extrude 1");
    set_field(cx, window, &view, "depth", "#pitch");
    accept(cx, window, &view);
    let (high, before) = (top(cx), steps(cx));
    assert!(high > low, "{low} -> {high}: the depth is the variable's");
    for (way, clicked, kept) in [("✓", false, true), ("✓ after a click in Depth and Tab", true, true), ("✗", false, false), ("✗ after a click in Depth and Tab", true, false)] {
        edit(cx, window, &view, "Extrude 1");
        set_cell(cx, window, &view, "name", "pitch", "gap");
        assert_eq!((texts(cx), steps(cx)), (all("#gap"), before + 1), "{way}: renamed");
        if clicked {
            let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone())).expect("the dialog");
            cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
            draw(cx, window);
            keys(cx, window, &["tab"]);
            settle(cx, window, &view);
            assert_eq!((texts(cx), title_and_ok(cx, &view)), (all("#gap"), (false, false)), "{way}: left");
        }
        if kept { accept(cx, window, &view) } else { cancel(cx, window, &view) }
        assert_eq!((failed(cx, &view), top(cx), steps(cx)), (Vec::new(), high, before + 1), "{way}: closed");
        edit(cx, window, &view, "Extrude 1");
        assert_eq!(texts(cx), all("#gap"), "{way}: stored");
        cancel(cx, window, &view);
        doc_undo(cx, window, &view, false);
        assert_eq!((failed(cx, &view), top(cx), steps(cx)), (Vec::new(), high, before), "{way}: undone");
        assert!(cx.update(|cx| value(view.read(cx), "pitch").is_some()), "{way}: the rename is taken back");
        edit(cx, window, &view, "Extrude 1");
        assert_eq!(texts(cx), all("#pitch"), "{way}: the old name again");
        cancel(cx, window, &view);
    }
}

/// Live hm1231-var-renopen-sketch2: the open sketch's new dimension keeps "#a" and its size, red with the title, and says
/// why; Undo and Redo walk through the rename and the value; ✓ stores it as it is.
#[gpui::test]
fn a_new_dimension_keeps_the_typed_name_of_a_renamed_variable(cx: &mut TestAppContext) {
    let (window, view) = table_open(cx, "vte-rename-sketch");
    edit(cx, window, &view, "Sketch 1");
    draw_line(cx, window, &view, (300., 200.), &["7", "enter"]);
    open_dimension(cx, window, &view);
    keys(cx, window, &["secondary-a", "#", "p", "i", "t", "c", "h", "enter"]);
    settle(cx, window, &view);
    const WHY: &str = "Some dimension expressions could not be evaluated.";
    // The last dimension's text and mm, whether it is drawn red, the message, the title's red.
    let seen = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            let d = v.sketch_data(cx).expect("the open sketch");
            let c = d.sketch.constraints().filter(|c| d.dimension_exprs.contains_key(&c.id.0)).last().expect("a dimension");
            let red = v.sketch.as_ref().is_some_and(|ed| ed.conflicting == [c.id]);
            let title = v.edit.as_ref().expect("the dialog").dialog.read(cx).title_red();
            let mm = c.value().map(|v| (v * 1e6).round() / 1e3);
            (d.dimension_exprs[&c.id.0].text.clone(), mm, red, v.message.as_ref().map(|(_, m)| m.clone()), title)
        })
    };
    let healthy = ("#pitch".to_string(), Some(31.), false, None, false);
    let broken = ("#pitch".to_string(), Some(31.), true, Some(WHY.to_string()), true);
    assert_eq!(seen(cx), healthy);
    set_cell(cx, window, &view, "name", "pitch", "gap");
    assert_eq!(seen(cx), broken, "renamed");
    draft_undo(cx, window, &view, false);
    assert_eq!(seen(cx), healthy, "the rename undone");
    draft_undo(cx, window, &view, false);
    let first = seen(cx);
    assert_eq!((first.1, first.2, first.3, first.4), (Some(7.), false, None, false), "the value undone");
    draft_undo(cx, window, &view, true);
    assert_eq!(seen(cx), healthy, "the value again");
    draft_undo(cx, window, &view, true);
    assert_eq!(seen(cx), broken, "the rename again");
    assert!(!title_and_ok(cx, &view).1, "✓ stays on");
    accept(cx, window, &view);
    assert_eq!(cx.update(|cx| view.read(cx).message.as_ref().map(|(_, m)| m.clone())), None, "the message goes with the sketch");
    edit(cx, window, &view, "Sketch 1");
    assert_eq!(seen(cx), broken, "stored as it is");
    cancel(cx, window, &view);
}

/// Live hm1231-var-renopen-sketch3: a dimension stored with "#a" takes the new name at once in the reopened sketch, also
/// beside a line drawn before the rename.
#[gpui::test]
fn a_stored_dimension_follows_a_rename_in_the_open_sketch(cx: &mut TestAppContext) {
    let (window, view) = table_open(cx, "vte-rename-stored-dim");
    edit(cx, window, &view, "Sketch 1");
    draw_line(cx, window, &view, (300., 200.), &["7", "enter"]);
    open_dimension(cx, window, &view);
    keys(cx, window, &["secondary-a", "#", "p", "i", "t", "c", "h", "enter"]);
    accept(cx, window, &view);
    // The named dimension's text and mm, whether anything is drawn red, a message other than the rename's own, the title's red.
    let seen = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            let d = v.sketch_data(cx).expect("the open sketch");
            let named = |id| d.dimension_exprs.get(&id).filter(|e| e.text.starts_with('#'));
            let (text, mm) = d.sketch.constraints().find_map(|c| Some((named(c.id.0)?.text.clone(), c.value().map(|v| (v * 1e6).round() / 1e3)))).expect("the named dimension");
            let red = v.sketch.as_ref().is_some_and(|ed| !ed.conflicting.is_empty());
            let message = v.message.clone().map(|m| m.1).filter(|m| !m.starts_with("Renamed variable '"));
            (text, mm, red, message, v.edit.as_ref().expect("the dialog").dialog.read(cx).title_red())
        })
    };
    let healthy = |name: &str| (name.to_string(), Some(31.), false, None, false);
    edit(cx, window, &view, "Sketch 1");
    assert_eq!(seen(cx), healthy("#pitch"));
    set_cell(cx, window, &view, "name", "pitch", "gap");
    assert_eq!(seen(cx), healthy("#gap"), "nothing else changed");
    draw_line(cx, window, &view, (300., 300.), &["9", "enter"]);
    set_cell(cx, window, &view, "name", "gap", "rim");
    assert_eq!(seen(cx), healthy("#rim"), "beside a new line");
    accept(cx, window, &view);
    assert_eq!(failed(cx, &view), Vec::<String>::new());
    edit(cx, window, &view, "Sketch 1");
    assert_eq!(seen(cx), healthy("#rim"), "stored");
    cancel(cx, window, &view);
}

/// The variable's own dialog open while the table renames it: an untouched Name follows, and ✓ doesn't bring the old one
/// back.
#[gpui::test]
fn a_variable_renamed_beside_its_own_dialog_keeps_the_new_name_after_ok(cx: &mut TestAppContext) {
    let (window, view) = table_open(cx, "vte-rename-self");
    edit(cx, window, &view, "Extrude 1");
    set_field(cx, window, &view, "depth", "#pitch");
    accept(cx, window, &view);
    let id = row(cx, &view, "pitch");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    settle(cx, window, &view);
    set_cell(cx, window, &view, "name", "pitch", "gap");
    accept(cx, window, &view);
    assert_eq!(list(cx, &view), "#gap, Sketch 1, Extrude 1, Sketch 2, Extrude 2");
    assert_eq!(failed(cx, &view), Vec::<String>::new());
}

/// A Variable Studio's variable renamed in its own tab, a dialog open here: the untouched field follows.
#[gpui::test]
fn a_variable_studios_rename_reaches_an_open_dialog(cx: &mut TestAppContext) {
    use noshape_model::document::TabContent;
    let (window, view) = table_open(cx, "vte-rename-studio");
    let doc = cx.update(|cx| view.read(cx).doc.clone());
    let var = |name: &str| noshape_model::variables::VariableDef { name: name.into(), expr: noshape_units::ExprValue::new("20 mm"), kind: Some(noshape_model::variables::VarKind::Length), description: String::new(), description_expr: false, import: None, other_values: Default::default() };
    let mut studio = None;
    cx.update(|cx| {
        doc.update(cx, |d, cx| {
            let vs = noshape_model::variables::VariableStudio { variables: vec![var("len"), var("wide")], insert_into_all: true, ..Default::default() };
            d.edit_document("Insert tab", cx, |doc| studio = Some(doc.add_tab("Variable Studio 1", TabContent::VariableStudio(vs))));
        })
    });
    let studio = studio.expect("the Variable Studio");
    settle(cx, window, &view);
    edit(cx, window, &view, "Extrude 1");
    set_field(cx, window, &view, "depth", "#len+#pitch");
    accept(cx, window, &view);
    edit(cx, window, &view, "Extrude 1");
    cx.update(|cx| {
        doc.update(cx, |d, cx| {
            d.edit_document("Add variable", cx, |doc| {
                let Some(TabContent::VariableStudio(s)) = doc.tab_mut(studio).map(|t| &mut t.content) else { panic!("the studio") };
                s.variables.insert(0, var("first"));
            })
        })
    });
    settle(cx, window, &view);
    assert_eq!(field_texts(cx, &view, "Extrude 1", "depth")[0], "#len+#pitch");
    cx.update(|cx| {
        doc.update(cx, |d, cx| {
            d.edit_document("Rename variable", cx, |doc| {
                noshape_ops::variable_studio::rename_everywhere(doc, studio, 1, "span").expect("renamed");
            })
        })
    });
    settle(cx, window, &view);
    assert_eq!(field_texts(cx, &view, "Extrude 1", "depth"), ["#span+#pitch"; 3]);
    accept(cx, window, &view);
    assert_eq!(failed(cx, &view), Vec::<String>::new());
}

/// Live hm0101-rowbelow: rows below an open Feature pattern or mirror go into its field, in the list's order, and aren't
/// copied; alone they leave the field red and no copy.
#[gpui::test]
fn features_below_an_open_pattern_are_taken_but_not_copied(cx: &mut TestAppContext) {
    let patterns = [
        serde_json::json!({ "type": "linearPattern", "name": "Pattern", "params": { "patternType": "FEATURE", "instanceFunction": ["Extrude 1"], "directionOne": ["edge through [20, 0, 10]"], "distance": "100 mm", "instanceCount": "2" } }),
        serde_json::json!({ "type": "mirror", "name": "Pattern", "params": { "patternType": "FEATURE", "instanceFunction": ["Extrude 1"], "mirrorPlane": ["face through [0, 10, 5]"] } }),
    ];
    for (i, pattern) in patterns.into_iter().enumerate() {
        let mut start: serde_json::Value = serde_json::from_str(START).unwrap();
        start["features"].as_array_mut().unwrap().insert(2, pattern);
        let (window, view) = part_studio_from(cx, &format!("pattern-below-{i}"), Some(start));
        cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
        settle(cx, window, &view);
        let bodies = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).display.bodies.len());
        wait_until(cx, window, |cx| view.read(cx).display.bodies.len() == 3);
        assert_eq!((bodies(cx), failed(cx, &view)), (3, Vec::new()));
        edit(cx, window, &view, "Pattern");
        let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
        cx.update(|cx| dialog.update(cx, |d, _| d.user_focus_query("instanceFunction")));
        draw(cx, window);
        let click = |cx: &mut TestAppContext, row: &str| {
            // (Not the second click of a double click.)
            cx.executor().advance_clock(std::time::Duration::from_secs(1));
            press_row(cx, window, row, MouseButton::Left);
            settle(cx, window, &view);
            cx.update(|cx| {
                let d = dialog.read(cx);
                let list = &view.read(cx).studio(cx).expect("the studio").features;
                let name = |r: &Reference| list.iter().find(|f| *r == Reference::Feature(f.id)).map_or_else(|| format!("{r:?}"), |f| f.name.clone());
                (d.feature.params.query("instanceFunction").iter().map(name).collect::<Vec<_>>().join(", "), d.faulty.contains(&"instanceFunction".to_string()))
            })
        };
        assert_eq!(click(cx, "Extrude 2"), ("Extrude 1, Extrude 2".to_string(), false));
        assert_eq!(click(cx, "Sketch 2"), ("Extrude 1, Sketch 2, Extrude 2".to_string(), false));
        assert_eq!(bodies(cx), 2, "Extrude 1 and its copy");
        assert_eq!(click(cx, "Extrude 1"), ("Sketch 2, Extrude 2".to_string(), true));
        assert_eq!(bodies(cx), 1, "no copy");
        assert_eq!(click(cx, "Extrude 1"), ("Extrude 1, Sketch 2, Extrude 2".to_string(), false));
        assert_eq!(bodies(cx), 2);
        accept(cx, window, &view);
        wait_until(cx, window, |cx| view.read(cx).display.bodies.len() == 3);
        assert_eq!((bodies(cx), failed(cx, &view)), (3, Vec::new()), "accepted");
    }
}

/// Live's studio of 01-01: a pattern with Reapply on put in above Extrude 2 gives its copy the second colour, and
/// Extrude 2 keeps its own, also through Undo and Redo and in the file. ✓ without a change stays no step.
#[gpui_kit::test]
fn a_part_keeps_its_colour_when_a_pattern_goes_in_above_it(cx: &mut TestAppContext) {
    let (window, view) = part_studio_from(cx, "part-colour-kept", Some(serde_json::from_str(START).unwrap()));
    settle(cx, window, &view);
    wait_until(cx, window, |cx| view.read(cx).display.bodies.len() == 2);
    let colours = |cx: &mut TestAppContext| -> Vec<Option<usize>> {
        cx.update(|cx| view.read(cx).display.bodies.iter().map(|b| noshape_model::regen::PART_COLORS.iter().position(|c| *c == b.color)).collect())
    };
    assert_eq!(colours(cx), [Some(0), Some(1)]);
    let (first, second) = (feature(cx, &view, "Extrude 1"), feature(cx, &view, "Extrude 2"));
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            let (tab, units) = (v.tab, v.doc.read(cx).session.doc.settings.units);
            v.doc.update(cx, |d, cx| {
                d.edit_studio(tab, "Add Linear pattern 1", cx, |ps| {
                    let mut f = ps.new_feature("linearPattern", &units).unwrap();
                    f.params.set("patternType", ParamValue::Enum("FEATURE".into()));
                    f.params.set("instanceFunction", ParamValue::Query(vec![Reference::Feature(first)]));
                    f.params.set("directionOne", ParamValue::Query(vec![Reference::Plane(DatumPlane::Front)]));
                    f.params.set("distance", ParamValue::Expr(noshape_units::ExprValue::new("50 mm")));
                    f.params.set("fullFeaturePattern", ParamValue::Bool(true));
                    ps.features.insert(2, f);
                })
            });
        })
    });
    settle(cx, window, &view);
    wait_until(cx, window, |cx| view.read(cx).display.bodies.len() == 3);
    assert_eq!(colours(cx), [Some(0), Some(1), Some(1)], "the copy, then Extrude 2");

    doc_undo(cx, window, &view, false);
    wait_until(cx, window, |cx| view.read(cx).display.bodies.len() == 2);
    assert_eq!(colours(cx), [Some(0), Some(1)]);
    doc_undo(cx, window, &view, true);
    wait_until(cx, window, |cx| view.read(cx).display.bodies.len() == 3);
    assert_eq!(colours(cx), [Some(0), Some(1), Some(1)]);

    let steps = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).doc.read(cx).session.undo_len());
    let before = steps(cx);
    edit(cx, window, &view, "Linear pattern 1");
    accept(cx, window, &view);
    assert_eq!(steps(cx), before, "✓ without a change is no step");

    let path = cx.update(|cx| view.read(cx).doc.read(cx).session.path.clone());
    let tab = cx.update(|cx| view.read(cx).tab);
    let saved = noshape_ops::session::Session::open(&path).unwrap();
    assert_eq!(noshape_ops::doc::studio(&saved.doc, tab).unwrap().part_colour(second), Some(1));
}

/// Live hm0101-rowredtip: a pattern or mirror whose field holds only a feature below it is red, in its title and its row,
/// and says what to select; the field isn't marked and its item is grey, not red. An empty field is marked.
#[gpui_kit::test]
fn a_pattern_of_only_a_later_feature_is_red_but_not_its_field(cx: &mut TestAppContext) {
    for (kind, field, name, label, says) in [
        ("linearPattern", "directionOne", "Linear pattern 1", "Features to pattern", "Select features to pattern."),
        ("mirror", "mirrorPlane", "Mirror 1", "Features to mirror", "Select features to mirror."),
    ] {
        let (window, view) = part_studio_from(cx, &format!("later-only-{kind}"), Some(serde_json::from_str(START).unwrap()));
        settle(cx, window, &view);
        let later = feature(cx, &view, "Extrude 2");
        let id = cx.update(|cx| {
            view.update(cx, |v, cx| {
                let (tab, units) = (v.tab, v.doc.read(cx).session.doc.settings.units);
                v.doc.update(cx, |d, cx| {
                    d.edit_studio(tab, "Add feature", cx, |ps| {
                        let mut f = ps.new_feature(kind, &units).unwrap();
                        f.params.set("patternType", ParamValue::Enum("FEATURE".into()));
                        f.params.set(field, ParamValue::Query(vec![Reference::Plane(DatumPlane::Right)]));
                        let id = f.id;
                        ps.features.insert(2, f);
                        id
                    })
                })
            })
            .unwrap()
        });
        settle(cx, window, &view);
        for (picks, reapply, state) in [(vec![], false, "error"), (vec![later], false, "ok"), (vec![later], true, "ok")] {
            let items: Vec<&str> = picks.iter().map(|_| "Extrude 2").collect();
            cx.update(|cx| {
                view.update(cx, |v, cx| {
                    let tab = v.tab;
                    let picks = picks.iter().map(|f| Reference::Feature(*f)).collect();
                    v.doc.update(cx, |d, cx| d.edit_studio(tab, "Edit feature", cx, |ps| {
                        let params = &mut ps.feature_mut(id).unwrap().params;
                        params.set("instanceFunction", ParamValue::Query(picks));
                        params.set("fullFeaturePattern", ParamValue::Bool(reapply));
                    }))
                })
            });
            settle(cx, window, &view);
            edit(cx, window, &view, name);
            let dialog = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["dialog"].clone()).unwrap();
            let shown = dialog["fields"].as_array().unwrap().iter().find(|f| f["label"] == label).unwrap_or_else(|| panic!("no {label}: {dialog}"));
            assert_eq!(dialog["titleState"], "error", "{name}, {items:?}, Reapply {reapply}");
            assert_eq!((shown["state"].as_str(), &shown["items"], &shown["redItems"]), (Some(state), &serde_json::json!(items), &serde_json::json!([])), "{name}, {items:?}, Reapply {reapply}");
            let told = cx.update(|cx| {
                let d = view.read(cx).edit.as_ref().unwrap().dialog.read(cx);
                d.query_field_error("instanceFunction", d.feature.params.query("instanceFunction"))
            });
            assert_eq!(told.as_deref(), Some(says), "{name}: the field's tooltip");
            let failed = format!("{name} did not regenerate properly: {says}");
            let row = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).row_tip_text(id, cx)).map(|t| t.to_string());
            assert_eq!(row(cx).as_ref(), Some(&failed), "the row beside the open dialog");
            cancel(cx, window, &view);
            assert_eq!(row(cx), Some(failed), "the row");
        }
    }
}
