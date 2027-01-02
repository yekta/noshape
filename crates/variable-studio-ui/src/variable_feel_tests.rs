//! Variable Studio editing feel through real keystrokes (live vs-fs-feel-1117; qa VSFEEL-*, user P0 11-17).

use super::{VariableStudioView, foreign_length, invalid_name, value_at_rest};
use crate::doc_model::DocModel;
use gpui_kit::{AnyWindowHandle, AppContext as _, Bounds, Entity, IntoElement, Keystroke, ParentElement as _, Point, Render, Styled as _, TestAppContext, Window, WindowBounds, WindowOptions, div, px, size};
use serde_json::json;

struct Host(Entity<VariableStudioView>);

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut gpui_kit::Context<Self>) -> impl IntoElement {
        div().size_full().flex().flex_col().child(self.0.clone())
    }
}

fn draw(cx: &mut TestAppContext, window: AnyWindowHandle) {
    cx.update_window(window, |_, w, cx| w.draw(cx).clear(cx)).unwrap();
    cx.run_until_parked();
}

fn keys(cx: &mut TestAppContext, window: AnyWindowHandle, keys: &[&str]) {
    for key in keys {
        cx.update_window(window, |_, w, cx| {
            let mut ks = Keystroke::parse(key).unwrap();
            if key.len() == 1 {
                ks.key_char = Some((*key).into());
            }
            w.dispatch_keystroke(ks, cx);
        })
        .unwrap();
        draw(cx, window);
    }
}

/// A Variable Studio with one variable `w`, its add row's Name focused.
fn studio(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<VariableStudioView>) {
    studio_with(cx, name, &[("w", "LENGTH", "10 mm")])
}

/// A studio of `rows` (name, kind, value).
fn studio_with(cx: &mut TestAppContext, name: &str, rows: &[(&str, &str, &str)]) -> (AnyWindowHandle, Entity<VariableStudioView>) {
    cx.update(gpui_kit::init);
    let dir = noshape_ui_test_support::test_dir(&format!("noshape-variables-feel-{name}"));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("variables.noshape");
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
    {
        let mut ctx = noshape_ops::Ctx::new();
        let mut call = |tool: &str, args: serde_json::Value| noshape_ops::registry::run(&mut ctx, noshape_ops::registry::by_tool_name(tool).unwrap(), &args).unwrap_or_else(|e| panic!("{tool}: {e:?}")).value;
        call("document_create", json!({ "path": path.to_str().unwrap() }));
        let tab = call("tab_create", json!({ "kind": "variablestudio" }));
        let tab = tab["tab"]["name"].as_str().unwrap().to_string();
        for (name, kind, value) in rows {
            call("variable_create", json!({ "tab": tab, "name": name, "kind": kind, "value": value }));
        }
    }
    let session = crate::session::Session::open(&path).unwrap();
    let tab = session.doc.tabs.iter().find(|t| matches!(t.content, noshape_model::TabContent::VariableStudio(_))).unwrap().id;
    let (window, view) = cx.update(|cx| {
        let doc = cx.new(|_| DocModel::new(session));
        let bounds = Bounds { origin: Point::default(), size: size(px(1200.), px(800.)) };
        let mut view = None;
        let (w, _) = gpui_kit::open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, cx, |window, cx| {
            let v = cx.new(|cx| VariableStudioView::new(doc, tab, window, cx));
            view = Some(v.clone());
            cx.new(|_| Host(v))
        })
        .unwrap();
        (w, view.unwrap())
    });
    draw(cx, window);
    draw(cx, window);
    cx.update_window(window, |_, w, cx| {
        let st = view.read(cx).inputs.get("new").map(|(st, _)| st.clone()).expect("the add row");
        st.update(cx, |s, cx| s.focus(w, cx));
    })
    .unwrap();
    draw(cx, window);
    (window, view)
}

fn add_row_text(cx: &mut TestAppContext, view: &Entity<VariableStudioView>) -> String {
    cx.update(|cx| view.read(cx).inputs.get("new").map(|(st, _)| st.read(cx).value().to_string()).unwrap_or_default())
}

fn names(cx: &mut TestAppContext, view: &Entity<VariableStudioView>) -> Vec<String> {
    cx.update(|cx| view.read(cx).studio(cx).map(|s| s.variables.iter().map(|v| v.name.clone()).collect()).unwrap_or_default())
}

/// Live fsvs-feel-1118 (lead 11-18): an invalid name isn't marked while it is typed; Enter adds nothing, keeps the text,
/// and 526 ms later the cell turns pink; typing on or Esc (which throws the text away) unmarks it.
#[gpui::test]
fn an_invalid_name_turns_pink_526_ms_after_enter_not_while_typed(cx: &mut TestAppContext) {
    for (typed, bad) in [("10", true), ("1x", true), ("10 +", true), ("w2", false), ("#w2", false), ("", false)] {
        assert_eq!(invalid_name(typed), bad, "{typed:?}");
    }
    let (window, view) = studio(cx, "name-pink");
    let marked = |cx: &mut TestAppContext| {
        let text = add_row_text(cx, &view);
        cx.update(|cx| view.read(cx).name_error.clone().is_some_and(|t| t == text))
    };
    keys(cx, window, &["1", "2"]);
    assert_eq!(add_row_text(cx, &view), "12");
    assert!(!marked(cx), "not while typed");
    keys(cx, window, &["enter"]);
    assert_eq!(names(cx, &view), ["w"], "Enter adds nothing");
    assert_eq!(add_row_text(cx, &view), "12", "the text stays in the cell");
    cx.executor().advance_clock(std::time::Duration::from_millis(400));
    draw(cx, window);
    assert!(!marked(cx), "400 ms after Enter: not yet");
    cx.executor().advance_clock(std::time::Duration::from_millis(200));
    draw(cx, window);
    assert!(marked(cx), "600 ms after Enter: pink");
    keys(cx, window, &["escape"]);
    assert_eq!(add_row_text(cx, &view), "", "Esc throws the text away");
    assert!(!marked(cx));
    assert_eq!(names(cx, &view), ["w"]);
}

/// Live vs-fs-feel-1117 (qa VSFEEL-UNITS): a length written in another unit shows in the document's: "2 in" in a
/// millimetre document reads 50.8 mm; one in the document's unit, an angle or an expression shows as it is.
#[test]
fn a_length_in_another_unit_shows_in_the_documents() {
    let mm = noshape_units::UnitPrefs::default();
    for (text, foreign) in [("2 in", true), ("1 m", true), ("10 mm", false), ("10", false), ("10 deg", false), ("#w * 2", false), ("2 in + 1 mm", false)] {
        assert_eq!(foreign_length(text, &mm), foreign, "{text:?}");
    }
    let q = noshape_units::evaluate("2 in", &noshape_units::EmptyScope).expect("2 in");
    assert_eq!(noshape_units::format_quantity(q, &mm), "50.8 mm");
    let inch = noshape_units::UnitPrefs { length: noshape_units::LengthUnit::Inch, ..mm };
    assert!(!foreign_length("2 in", &inch) && foreign_length("10 mm", &inch));
}

/// Live vs418 (vs-vars: width 40 mm, height 30 mm, count 4): a Length given a unitless expression keeps it with the unit
/// around it, "(#count * 10) mm", failing (count is below it); "1 in + #width" reads its result in the document's unit,
/// 65.4 mm; a Number given "4 mm" keeps the text and fails.
#[gpui::test]
fn a_length_cells_unitless_expression_gets_the_unit_and_results_read_in_the_documents(cx: &mut TestAppContext) {
    let (window, view) = studio_with(cx, "vs418", &[("width", "LENGTH", "40 mm"), ("height", "LENGTH", "30 mm"), ("count", "NUMBER", "4")]);
    let commit = |cx: &mut TestAppContext, key: &str, text: &str| {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                v.start_cell_edit(key, None, w, cx);
                let st = v.inputs.get(key).map(|(st, _)| st.clone()).expect("the value cell");
                st.update(cx, |s, cx| s.set_value(text.to_string(), w, cx));
            })
        })
        .unwrap();
        draw(cx, window);
        keys(cx, window, &["enter"]);
        draw(cx, window);
    };
    let row = |cx: &mut TestAppContext, i: usize| {
        cx.update(|cx| {
            let v = view.read(cx);
            let doc = &v.doc.read(cx).session.doc;
            let eval = noshape_model::variables::studio_evaluation(doc, v.tab);
            let text = v.studio(cx).map(|s| s.variables[i].expr.text.clone()).unwrap_or_default();
            let result = eval.results[i].as_ref().ok().copied();
            (text.clone(), value_at_rest(&text, result, &doc.settings.units), result.is_some())
        })
    };
    commit(cx, "e0", "#count * 10");
    assert_eq!(row(cx, 0), ("(#count * 10) mm".to_string(), None, false), "the unit around it; it fails, count is below");
    commit(cx, "e1", "1 in + #width");
    let (_, shown, ok) = row(cx, 1);
    assert!(!ok, "width fails, so height does too");
    commit(cx, "e0", "40 mm");
    assert_eq!(row(cx, 1), ("1 in + #width".to_string(), Some("65.4 mm".to_string()), true), "the document's unit (was {shown:?})");
    commit(cx, "e2", "4 mm");
    assert_eq!(row(cx, 2), ("4 mm".to_string(), None, false), "a Number keeps a length and fails");
}

/// Live vs-fs-feel-1117 v2-06 (qa VSFEEL): a value cell's tooltip ("10 mm", or "Error regenerating.") is centred over
/// the cell, 4 px above it on the column header, not at the pointer.
#[gpui::test]
fn a_value_cells_tooltip_sits_over_the_cell(cx: &mut TestAppContext) {
    let (window, _view) = studio(cx, "value-tip");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let cell = vcx.debug_bounds("vs-val-0").expect("the value cell");
    vcx.simulate_mouse_move(gpui_kit::point(cell.left() + px(10.), cell.center().y), None, gpui_kit::Modifiers::default());
    for _ in 0..4 {
        vcx.executor().advance_clock(std::time::Duration::from_millis(300));
        draw(&mut vcx, window);
    }
    assert_eq!(crate::ui_script::shown_tooltip().as_deref(), Some("10 mm"));
    let tip = vcx.debug_bounds("placed-tooltip").expect("the tooltip");
    assert!((tip.bottom() - (cell.top() - px(4.))).abs() < px(1.), "4 px above the cell: {tip:?} {cell:?}");
    assert!((tip.center().x - cell.center().x).abs() < px(1.), "centred on it, not on the pointer: {tip:?} {cell:?}");
}

/// Live vsm-1 v10 (qa FEEL-VS-CHIP-ON-CLICK): a value cell's chip stays when the cell is clicked with the pointer kept
/// there.
#[gpui::test]
fn a_value_cells_tooltip_stays_on_a_click(cx: &mut TestAppContext) {
    let (window, _view) = studio(cx, "value-tip-click");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let cell = vcx.debug_bounds("vs-val-0").expect("the value cell");
    let at = gpui_kit::point(cell.left() + px(10.), cell.center().y);
    vcx.simulate_mouse_move(at, None, gpui_kit::Modifiers::default());
    for _ in 0..4 {
        vcx.executor().advance_clock(std::time::Duration::from_millis(300));
        draw(&mut vcx, window);
    }
    assert!(vcx.debug_bounds("placed-tooltip").is_some(), "shown on hover");
    vcx.simulate_click(at, gpui_kit::Modifiers::default());
    for _ in 0..3 {
        vcx.executor().advance_clock(std::time::Duration::from_millis(300));
        draw(&mut vcx, window);
    }
    assert!(vcx.debug_bounds("vs-val-0").is_some());
    assert!(vcx.debug_bounds("placed-tooltip").is_some(), "kept after the click");
}

/// Live behaviours "feel coverage (11-20)" V2: while a value cell is edited, its old value sits in a grey chip over the
/// row above (26 px, 2 px above the cell, its right 46 px in from the cell's), whatever is typed; gone after the edit.
#[gpui::test]
fn an_edited_value_shows_its_old_value_in_a_chip(cx: &mut TestAppContext) {
    let (window, view) = studio(cx, "old-value");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let cell = vcx.debug_bounds("vs-val-0").expect("the value cell");
    assert!(vcx.debug_bounds("vs-old-value").is_none(), "no chip at rest");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_cell_edit("e0", None, w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["#"]);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let chip = vcx.debug_bounds("vs-old-value").expect("the chip while editing");
    assert!((chip.size.height - px(26.)).abs() < px(0.5) && (chip.bottom() - (cell.top() - px(2.))).abs() < px(1.), "{chip:?} {cell:?}");
    assert!((chip.right() - (cell.right() - px(46.))).abs() < px(1.5), "{chip:?} {cell:?}");
    keys(cx, window, &["escape", "escape"]);
    assert!(gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("vs-old-value").is_none(), "gone after the edit");
}

/// Live2 errors-1118: Enter on a value that fails ("1 +") keeps that cell selected with its red border; a good value
/// moves down a row as before.
#[gpui::test]
fn enter_on_a_failing_value_keeps_its_cell_selected(cx: &mut TestAppContext) {
    let (window, view) = studio(cx, "enter-failing");
    keys(cx, window, &["h", "enter"]);
    assert_eq!(names(cx, &view), ["w", "h"], "a second row");
    let enter_value = |cx: &mut TestAppContext, text: &str| {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                v.start_cell_edit("e0", None, w, cx);
                let st = v.inputs.get("e0").map(|(st, _)| st.clone()).expect("the value cell");
                st.update(cx, |s, cx| s.set_value(text.to_string(), w, cx));
            })
        })
        .unwrap();
        draw(cx, window);
        keys(cx, window, &["enter"]);
        cx.update(|cx| view.read(cx).cell_selected.clone())
    };
    assert_eq!(enter_value(cx, "1 +").as_deref(), Some("e0"), "the failing cell stays selected");
    assert_eq!(enter_value(cx, "12 mm").as_deref(), Some("e1"), "a good value moves down a row");
}

/// Live2 session-studio-1119 (step 2): a name typed in the add row then Tab adds the variable (Length, 0) as Enter does
/// and the keyboard stays in the next empty Name, so the next typing starts a new name (ours kept "depth" and made
/// "depth20").
#[gpui::test]
fn tab_after_a_new_name_adds_the_variable(cx: &mut TestAppContext) {
    let (window, view) = studio(cx, "tab-adds");
    cx.update(super::bind_keys);
    keys(cx, window, &["d", "tab"]);
    assert_eq!(names(cx, &view), ["w", "d"], "Tab added d");
    keys(cx, window, &["h", "enter"]);
    assert_eq!(names(cx, &view), ["w", "d", "h"], "the next typing was a new name");
}

/// A press and release at `at` as the `count`-th click.
fn click_at(cx: &mut TestAppContext, window: AnyWindowHandle, at: Point<gpui_kit::Pixels>, count: usize) {
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let none = gpui_kit::Modifiers::default();
    vcx.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: none, click_count: count, first_mouse: false });
    vcx.simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: none, click_count: count });
    draw(cx, window);
}

/// Live feel cov-1120 V1: a double-click on a Value cell edits it with its whole text selected; Esc reverts and keeps
/// the cell selected; an edit is committed by a click on another cell; a second single click on the selected cell
/// doesn't edit.
#[gpui::test]
fn a_double_clicked_value_edits_all_selected_esc_reverts_a_click_away_commits(cx: &mut TestAppContext) {
    let (window, view) = studio(cx, "value-dblclick");
    // (An active window: a click away blurs the editor, which commits it.)
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    keys(cx, window, &["h", "enter"]);
    let cell = |cx: &mut TestAppContext, i: usize| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(["vs-val-0", "vs-val-1"][i]).expect("the value cell").center();
    let state = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            let input = v.inputs.get("e0").map(|(st, _)| (st.read(cx).value().to_string(), st.read(cx).selected_range()));
            (v.cell_editing.clone(), v.cell_selected.clone(), input)
        })
    };
    let w = cell(cx, 0);
    click_at(cx, window, w, 1);
    click_at(cx, window, w, 2);
    assert_eq!(state(cx), (Some("e0".into()), Some("e0".into()), Some(("10 mm".into(), 0..5))), "(editing, selected, (text, selection)) after the double-click");
    keys(cx, window, &["2"]);
    keys(cx, window, &["escape"]);
    let (editing, selected, input) = state(cx);
    assert_eq!((editing, selected, input.map(|i| i.0)), (None, Some("e0".into()), Some("10 mm".into())), "(editing, selected, text) after Esc");
    // (h's edit, the row below: the unit list opened under it covers no cell above.)
    let text = |cx: &mut TestAppContext, i: usize| cx.update(|cx| view.read(cx).studio(cx).and_then(|s| s.variables.get(i).map(|v| v.expr.text.clone())));
    let h_was = text(cx, 1).expect("h's value");
    let h = cell(cx, 1);
    click_at(cx, window, h, 1);
    click_at(cx, window, h, 2);
    keys(cx, window, &["end", " ", "+", " ", "1", " ", "m", "m"]);
    let w = cell(cx, 0);
    click_at(cx, window, w, 1);
    assert_eq!((text(cx, 1), state(cx).0), (Some(format!("{h_was} + 1 mm")), None), "(h, editing) after a click on w's value");
    cx.executor().advance_clock(std::time::Duration::from_millis(900));
    let w = cell(cx, 0);
    click_at(cx, window, w, 1);
    assert_eq!(state(cx).0, None, "a second single click on the selected cell edits it");
}

/// docs/DESIGN.md: what one click picks lights up under the pointer, a table's cells too.
#[gpui::test]
fn in_the_new_look_the_tables_cells_answer_the_pointer(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_the_tables_cells_answer_the_pointer", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (window, _) = studio(cx, "cells-answer");
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    noshape_ui_test_support::assert_answers_the_pointer(&mut vcx, &["vs-cell-n0", "vs-cell-t0", "vs-val-0", "vs-cell-d0"], gpui_kit::point(px(2.), px(2.)), |cx| draw(cx, window));
}

/// Live fv-1121 vs1-click / vs3-enter: the column header over the focused cell turns grey, and stays grey while it's
/// edited; no header is grey once nothing in the table has the keyboard.
#[gpui::test]
fn the_focused_cells_column_header_turns_grey(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "the_focused_cells_column_header_turns_grey", crate::theme::set_dark) {
        return;
    }
    let (window, view) = studio(cx, "header-focus");
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    let active = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.read(cx).active_column(w)).unwrap();
    // The headers drawn in the focused column's fill (a header's size, not a line in the same colour).
    let filled = |cx: &mut TestAppContext| {
        let on = gpui_kit::Background::from(noshape_ui::role::surface_table_head_on());
        let shapes = gpui_kit::VisualTestContext::from_window(window, cx).filled_shapes();
        shapes.into_iter().filter(|(b, fill)| *fill == on && b.size.height > px(12.) && b.size.width > px(30.)).map(|s| s.0).collect::<Vec<_>>()
    };
    assert!(filled(cx).is_empty(), "{:?}", filled(cx));
    assert_eq!(active(cx), None, "nothing focused");
    let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("vs-val-0").expect("the value cell").center();
    click_at(cx, window, at, 1);
    assert_eq!(active(cx), Some(2), "a click on w's value: the Value header");
    let value = filled(cx);
    assert!(value.len() == 1 && value[0].left() < at.x && at.x < value[0].right() && value[0].bottom() < at.y, "filled over the cell: {value:?} {at:?}");
    keys(cx, window, &["enter"]);
    assert_eq!(cx.update(|cx| view.read(cx).cell_editing.clone()), Some("e0".into()), "Enter edits it");
    assert_eq!(active(cx), Some(2), "still the Value header while edited");
    assert_eq!(filled(cx), value);
    keys(cx, window, &["escape", "left"]);
    assert_eq!(active(cx), Some(1), "the left arrow: the Variable type header");
    let kind = filled(cx);
    assert!(kind.len() == 1 && kind[0].right() <= value[0].left() + px(1.), "{kind:?} left of {value:?}");
    if !noshape_ui::floating() {
        assert_eq!(noshape_ui::role::surface_table_head_on(), gpui_kit::rgb(0xd7d7d7), "live's grey");
    }
}

/// Live shortcuts-1123 vsfoc: a letter typed in a focused Value cell starts its edit with the list open ("a": abs(x)).
#[gpui::test]
fn a_letter_in_a_focused_value_cell_opens_the_list(cx: &mut TestAppContext) {
    let (window, view) = studio(cx, "value-letter");
    keys(cx, window, &["h", "enter"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_cell_edit("e0", Some("a".into()), w, cx))).unwrap();
    draw(cx, window);
    let got = cx.update(|cx| {
        let v = view.read(cx);
        let abs = v.completion.as_ref().is_some_and(|c| c.entries.iter().any(|e| matches!(e, crate::var_complete::Entry::Function("abs", _))));
        (v.cell_editing.clone(), abs)
    });
    assert_eq!(got, (Some("e0".to_string()), true), "editing, abs( listed");
}

/// Live feel cov-1120 V2: "#" in a Value cell lists only the variables above its row, with no "New variable…".
#[gpui::test]
fn the_value_cells_hash_list_holds_the_variables_above_only(cx: &mut TestAppContext) {
    let (window, view) = studio(cx, "value-hash");
    keys(cx, window, &["h", "enter"]);
    keys(cx, window, &["d", "enter"]);
    let list = |cx: &mut TestAppContext, key: &str| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_cell_edit(key, None, w, cx))).unwrap();
        draw(cx, window);
        keys(cx, window, &["backspace", "#"]);
        let got = cx.update(|cx| {
            view.read(cx).completion.as_ref().map(|c| {
                let vars: Vec<String> = c.entries.iter().filter_map(|e| match e {
                    crate::var_complete::Entry::Variable(n) => Some(n.clone()),
                    _ => None,
                }).collect();
                // (Live's take, "#a" over "#b", doesn't tell the table's order from the alphabet's.)
                let mut vars = vars;
                vars.sort();
                (vars, c.new_variable.clone())
            })
        });
        keys(cx, window, &["escape"]);
        got
    };
    assert_eq!(list(cx, "e1"), Some((vec!["w".to_string()], None)), "h's row: (variables, New variable…)");
    assert_eq!(list(cx, "e2"), Some((vec!["h".to_string(), "w".to_string()], None)), "d's row: (variables, New variable…)");
}

/// qa workflow 15 (VS-NAME-FOCUS-BOX): the add row's empty Name cell is outlined blue while it has the focus, after
/// the click and again after Enter adds the variable.
#[gpui::test]
fn the_focused_add_row_name_is_outlined(cx: &mut TestAppContext) {
    let (window, view) = studio(cx, "name-outline");
    let outlined = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.read(cx).add_name_focused(w, cx)).unwrap();
    assert!(outlined(cx), "focused: outlined");
    keys(cx, window, &["d", "enter"]);
    assert_eq!(names(cx, &view), ["w", "d"], "Enter adds it");
    assert!(outlined(cx), "after Enter: outlined again");
}

/// Live vs-rowdrag-1122: a row drags from 6 px (not 5) as a pill with its full name 10 px right of the pointer and 5 px
/// below; Esc drops the drag (the release moves nothing); released over the first row's top, the row goes first.
#[gpui::test]
fn a_row_drags_from_6_px_as_a_named_pill_and_esc_cancels(cx: &mut TestAppContext) {
    use gpui_kit::{Modifiers, MouseButton};
    let (window, view) = studio(cx, "row-drag");
    keys(cx, window, &["d", "enter"]);
    assert_eq!(names(cx, &view), ["w", "d"]);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let (first, last) = (vcx.debug_bounds("vs-val-0").expect("row w"), vcx.debug_bounds("vs-val-1").expect("row d"));
    let start = gpui_kit::point(last.left() - px(30.), last.center().y);
    let top = gpui_kit::point(start.x, first.top() + px(2.));
    let drag = |vcx: &mut gpui_kit::VisualTestContext, esc: bool| {
        vcx.simulate_mouse_down(start, MouseButton::Left, Modifiers::default());
        vcx.simulate_mouse_move(start + gpui_kit::point(px(0.), px(-5.)), Some(MouseButton::Left), Modifiers::default());
        vcx.run_until_parked();
        assert!(vcx.debug_bounds("vs-row-ghost").is_none(), "5 px: no drag yet");
        vcx.simulate_mouse_move(start + gpui_kit::point(px(0.), px(-6.)), Some(MouseButton::Left), Modifiers::default());
        vcx.simulate_mouse_move(top, Some(MouseButton::Left), Modifiers::default());
        vcx.run_until_parked();
        let ghost = vcx.debug_bounds("vs-row-ghost").expect("the ghost from 6 px");
        assert!((ghost.left() - (top.x + noshape_ui::spaced(10.))).abs() < px(1.) && (ghost.top() - (top.y + noshape_ui::pill_below(5.))).abs() < px(1.), "beside the pointer: {ghost:?} {top:?}");
        assert!((ghost.size.height - noshape_ui::sm(31.)).abs() < px(0.5), "a row's height: {ghost:?}");
        if esc {
            vcx.simulate_keystrokes("escape");
            assert!(vcx.debug_bounds("vs-row-ghost").is_none(), "Esc: the ghost gone");
        }
        vcx.simulate_mouse_up(top, MouseButton::Left, Modifiers::default());
        vcx.run_until_parked();
    };
    drag(&mut vcx, true);
    assert_eq!(names(cx, &view), ["w", "d"], "after Esc the release moves nothing");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.executor().advance_clock(std::time::Duration::from_millis(600));
    drag(&mut vcx, false);
    assert_eq!(names(cx, &view), ["d", "w"], "dropped over the first row's top");
}

/// Live drw-matrix-1121 vsm-1, shortcuts-1123, fv-1121: a click selects one cell; a Shift- or Ctrl-click on another
/// moves the selection there (no range, no multi-select); Esc keeps it; Space starts its edit as Enter does; Tab
/// commits and moves right, Shift+Tab left.
#[gpui::test]
fn a_cell_selection_moves_on_shift_or_ctrl_click_and_space_edits(cx: &mut TestAppContext) {
    let (window, view) = studio(cx, "cell-select-keys");
    cx.update(super::bind_keys);
    keys(cx, window, &["d", "enter"]);
    assert_eq!(names(cx, &view), ["w", "d"]);
    let selected = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).cell_selected.clone());
    let editing = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).cell_editing.clone());
    let cell = |cx: &mut TestAppContext, i: usize| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(Box::leak(format!("vs-val-{i}").into_boxed_str())).expect("the value cell").center();
    let (v0, v1) = (cell(cx, 0), cell(cx, 1));
    click_at(cx, window, v0, 1);
    assert_eq!(selected(cx), Some("e0".into()), "a click selects w's value");
    for m in [gpui_kit::Modifiers::shift(), gpui_kit::Modifiers::secondary_key()] {
        let to = if selected(cx).as_deref() == Some("e0") { v1 } else { v0 };
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(to, m);
        draw(cx, window);
        assert_eq!(selected(cx), Some(if to == v1 { "e1".into() } else { "e0".into() }), "{m:?}-click moves the selection");
    }
    assert_eq!(selected(cx), Some("e0".into()));
    keys(cx, window, &["escape"]);
    assert_eq!((selected(cx), editing(cx)), (Some("e0".into()), None), "Esc keeps the selected cell");
    keys(cx, window, &["space"]);
    assert_eq!(editing(cx), Some("e0".into()), "Space edits it");
    keys(cx, window, &["tab"]);
    assert_eq!((editing(cx), selected(cx)), (None, Some("d0".into())), "Tab commits and moves right");
    keys(cx, window, &["shift-tab"]);
    assert_eq!(selected(cx), Some("e0".into()), "Shift+Tab moves left");
}

/// Every item of the Variable Studio, its Configuration panel and its two dialogs has one of the five sizes
/// (docs/DESIGN.md).
#[gpui::test]
fn every_box_of_the_variable_studio_stands_on_the_scale(cx: &mut TestAppContext) {
    use crate::variable_insert::InsertTarget;
    use gpui_kit::component::WindowExt as _;
    use noshape_ops::vs_config as vsc;
    if !noshape_ui_test_support::run_in_every_look(module_path!(), "every_box_of_the_variable_studio_stands_on_the_scale", crate::theme::set_dark) {
        return;
    }
    let (window, view) = studio(cx, "new-look-scale");
    cx.update(|cx| gpui_kit::component::Theme::global_mut(cx).menu = Some(noshape_ui::popup_menu_look()));
    let mut ruler = noshape_ui_test_support::ruler::Ruler::new(noshape_ui::steps(), noshape_ui::t().size.item_gap, noshape_ui::t().menu.inset, noshape_ui::typed_sides()).main_buttons(noshape_ui::main_fills()).fields(noshape_ui::field_fills(), noshape_ui::label_ink()).standing(noshape_ui::standing_fills()).above_tabs(px(noshape_ui::page_end()));
    ruler.measure_hovered(cx, window, "the table", draw);
    crate::ui::RightPane::Model.set_width(300.); // kept while the ruler makes the window small and large again
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            v.config_open = true;
            v.cfg_edit("Inputs", cx, |c| {
                let list = vsc::add_list_input(c);
                vsc::add_row(c, &list, "Long");
            });
        })
    });
    draw(cx, window);
    ruler.measure_hovered(cx, window, "the Configuration panel", draw);
    ruler.measure_menus(cx, window, draw);
    let (doc, tab) = cx.update(|cx| (view.read(cx).doc.clone(), view.read(cx).tab));
    let closed = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| w.close_all_dialogs(cx)).unwrap();
        draw(cx, window);
    };
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let input = v.studio(cx).unwrap().configuration.inputs[0].id.clone();
            v.open_internal_ids(&input, w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    ruler.measure_hovered(cx, window, "Edit internal IDs", draw);
    closed(cx);
    cx.update_window(window, |_, w, cx| crate::variable_import::open(doc.clone(), tab, 0, w, cx)).unwrap();
    draw(cx, window);
    ruler.measure_hovered(cx, window, "Import variable", draw);
    closed(cx);
    cx.update_window(window, |_, w, cx| crate::variable_insert::open(doc.clone(), InsertTarget::Studio(tab), w, cx)).unwrap();
    draw(cx, window);
    ruler.measure_hovered(cx, window, "Insert Variable Studio", draw);
    ruler.measure_sources(cx, window, "Insert Variable Studio", draw);
    closed(cx);
    cx.update_window(window, |_, w, cx| crate::file_tab_view::pick_file(doc.clone(), "Select CSV file", &[noshape_model::file_tab::FileKind::Csv], &["csv"], w, cx, |_, _, _| {})).unwrap();
    draw(cx, window);
    ruler.measure_sources(cx, window, "Select CSV file", draw);
    closed(cx);
    ruler.assert_on_scale();
}

/// The Configuration panel's button ends at the open panel's edge in every window, and closes the panel again.
#[gpui::test]
fn the_configuration_button_stands_at_the_panels_edge(cx: &mut TestAppContext) {
    const TEST: &str = "the_configuration_button_stands_at_the_panels_edge";
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), TEST, crate::theme::set_dark) {
        return;
    }
    let (window, _view) = studio(cx, "config-button-edge");
    let mut cx = gpui_kit::VisualTestContext::from_window(window, cx);
    for room in [gpui_kit::size(px(1600.), px(900.)), noshape_ui::length::least_window()] {
        cx.simulate_resize(room);
        draw(&mut cx, window);
        for open in [true, false] {
            let button = cx.debug_bounds("vs-config-tab").expect("the button");
            cx.simulate_click(button.center(), gpui_kit::Modifiers::default());
            draw(&mut cx, window);
            let (button, panel) = (cx.debug_bounds("vs-config-tab").expect("the button"), cx.debug_bounds("vs-config-panel"));
            assert_eq!(panel.is_some(), open, "in {room:?}");
            let Some(panel) = panel else { continue };
            assert!((f32::from(panel.left() - button.right())).abs() <= 1.5 && button.left() > px(0.) && panel.right() <= room.width, "{button:?} at {panel:?} in {room:?}");
            let [page, foot] = ["vs-foot", "vs-config-foot"].map(|id| cx.debug_bounds(id).unwrap_or_else(|| panic!("{id}")));
            assert_eq!((foot.top(), foot.bottom()), (page.top(), page.bottom()), "the two bars stand in one line in {room:?}");
        }
    }
}

/// A dialog of a Variable Studio lies on a page of its own colour: a line around the whole dialog parts them.
#[gpui::test]
fn in_the_new_look_a_line_parts_the_dialogs_from_the_page(cx: &mut TestAppContext) {
    use crate::variable_insert::InsertTarget;
    use gpui_kit::component::WindowExt as _;
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_a_line_parts_the_dialogs_from_the_page", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (window, view) = studio(cx, "dialog-outline");
    let (doc, tab) = cx.update(|cx| (view.read(cx).doc.clone(), view.read(cx).tab));
    for dialog in ["Import variable", "Insert Variable Studio"] {
        cx.update_window(window, |_, w, cx| match dialog {
            "Import variable" => crate::variable_import::open(doc.clone(), tab, 0, w, cx),
            _ => crate::variable_insert::open(doc.clone(), InsertTarget::Studio(tab), w, cx),
        })
        .unwrap();
        draw(cx, window);
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let line = vcx.debug_bounds("form-outline").unwrap_or_else(|| panic!("{dialog}: no line"));
        assert_eq!(line, vcx.debug_bounds("dialog-0").expect("the dialog"), "{dialog}");
        let ink = vcx.update(|w, _| {
            let scale = w.scale_factor();
            w.painted_in_order().into_iter().rev().find_map(|item| match item {
                gpui_kit::PaintedItem::Quad(q) if (q.bounds.left().0 / scale - f32::from(line.left())).abs() < 1. && (q.bounds.size.width.0 / scale - f32::from(line.size.width)).abs() < 1. && q.border_widths.top.0 > 0. => Some(q.border_color),
                _ => None,
            })
        });
        let (ink, page) = (gpui_kit::Rgba::from(ink.expect("the line is painted")), noshape_ui::role::surface_panel());
        let apart = [ink.r - page.r, ink.g - page.g, ink.b - page.b].map(f32::abs).into_iter().fold(0., f32::max) * 255.;
        assert!(ink.a == 1. && apart >= 10., "{dialog}: the line is {apart} levels from the page");
        cx.update_window(window, |_, w, cx| w.close_all_dialogs(cx)).unwrap();
        draw(cx, window);
    }
}

/// Checkbox / Configuration variable input: the fields' names stand in line with the title.
#[gpui::test]
fn in_the_new_look_an_inputs_names_stand_in_line_with_its_title(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_an_inputs_names_stand_in_line_with_its_title", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (window, view) = studio(cx, "input-names");
    for (variable, names) in [(false, &["vci-name-name"][..]), (true, &["vci-name-name", "vci-default-name", "vci-min-name", "vci-max-name"][..])] {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_input_dialog(variable, w, cx))).unwrap();
        draw(cx, window);
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let mut left = |id: &'static str| vcx.debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn")).left();
        let title = left("vci-title");
        for name in names {
            assert_eq!(left(name), title, "{name}");
        }
        let dialog = vcx.debug_bounds("vs-input-dialog");
        assert!(dialog.is_some() && vcx.debug_bounds("form-outline") == dialog, "a line parts it from the page of its colour");
    }
}

/// The panel's title stands 8 px inside the message box under it.
#[gpui::test]
fn in_the_new_look_the_configurations_title_stands_inside_the_message(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_the_configurations_title_stands_inside_the_message", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (window, view) = studio(cx, "config-title");
    // The message is a studio's that is inserted everywhere.
    cx.update(|cx| {
        let (doc, tab) = view.read_with(cx, |v, _| (v.doc.clone(), v.tab));
        doc.update(cx, |d, cx| {
            d.edit_tab_not_undoable(tab, "Insert into all", cx, |c| {
                if let noshape_model::TabContent::VariableStudio(v) = c {
                    v.insert_into_all = true;
                }
            })
        });
    });
    let mut cx = gpui_kit::VisualTestContext::from_window(window, cx);
    draw(&mut cx, window);
    if cx.debug_bounds("vs-config-panel").is_none() {
        let button = cx.debug_bounds("vs-config-tab").expect("the button");
        cx.simulate_click(button.center(), gpui_kit::Modifiers::default());
        draw(&mut cx, window);
    }
    let title = cx.debug_bounds("vs-config-title").expect("the title");
    let message = cx.named_areas().into_iter().find(|(name, at)| name.starts_with("note-box-") && at.top() >= title.bottom()).expect("the message").1;
    assert_eq!(title.left() - message.left(), px(noshape_ui::t().space.sm), "{title:?} over {message:?}");
}

/// A name in the Configurations box keeps the names' room to its field, a long one by being cut (user 12-30); the
/// field gives way no further than its smallest width, and still ends in line.
#[gpui::test]
fn names_in_the_configurations_box_keep_their_room_to_the_fields(cx: &mut TestAppContext) {
    use noshape_model::configuration::ConfigInputKind;
    use noshape_ops::vs_config as vsc;
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "names_in_the_configurations_box_keep_their_room_to_the_fields", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (window, view) = studio(cx, "config-names");
    let ids = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let mut ids = Vec::new();
            v.cfg_edit("Configure", cx, |c| {
                for name in ["Case size", "The material of the case and of its lid"] {
                    let id = vsc::add_list_input(c);
                    vsc::rename_input(c, &id, name);
                    ids.push(id);
                }
                for name in ["Height", "The distance from the wall to the case"] {
                    ids.push(vsc::add_named_input(c, name, ConfigInputKind::Text { default: "25 mm".into() }));
                }
            });
            ids
        })
    });
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let mut at = |name: String| vcx.debug_bounds(Box::leak(name.clone().into_boxed_str())).unwrap_or_else(|| panic!("{name} drawn"));
    let split = at("vcfg-box-split".into());
    for id in &ids {
        let (name, field) = (at(format!("vcfg-box-label-{id}")), at(format!("vcfg-box-field-{id}")));
        assert!(field.left() - name.right() > px(11.9), "the name {name:?} too close to its field {field:?}");
        assert!(field.size.width > noshape_ui::length::field_md() - px(0.5), "the field {field:?} too narrow");
        assert!((field.right() - split.right()).abs() < px(0.5), "the field {field:?} ends elsewhere than the split button {split:?}");
        assert!(name.size.width > px(30.), "the name {name:?} squeezed away");
    }
}

/// Beside the Configuration panel in a small window the table has less room than it is wide: it starts at its left edge and
/// scrolls sideways to its last column. In a wide window it stands in the middle. A long #name leaves its input's ⋯ in the
/// panel, and in the new look the Configurations box's names, its switch's too, start on one line.
#[gpui::test]
fn a_table_wider_than_its_room_scrolls_sideways(cx: &mut TestAppContext) {
    use gpui_kit::{Modifiers, ScrollDelta, ScrollWheelEvent, point, size};
    use noshape_model::configuration::{ConfigInputKind, VariableKind};
    use noshape_ops::vs_config as vsc;
    use noshape_units::ExprValue;
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "a_table_wider_than_its_room_scrolls_sideways", crate::theme::set_dark) {
        return;
    }
    let (window, view) = studio(cx, "table-narrow");
    let [long, switch] = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let mut ids = [String::new(), String::new()];
            v.cfg_edit("Configure", cx, |c| {
                let kind = ConfigInputKind::Variable { kind: VariableKind::Length, default: ExprValue::new("25 mm"), min: None, max: None };
                ids[0] = vsc::add_named_input(c, "distanceFromTheWallToTheOuterEdgeOfThePlate", kind);
                ids[1] = vsc::add_named_input(c, "Ribs", ConfigInputKind::Checkbox { default: true });
            });
            ids
        })
    });
    let mut cx = gpui_kit::VisualTestContext::from_window(window, cx);
    let at = |cx: &mut gpui_kit::VisualTestContext, name: String| cx.debug_bounds(Box::leak(name.clone().into_boxed_str())).unwrap_or_else(|| panic!("{name} drawn"));
    cx.simulate_resize(size(px(1919.), px(900.)));
    draw(&mut cx, window);
    let (room, first, last) = (at(&mut cx, "vs-rows".into()), at(&mut cx, "vs-cell-n0".into()), at(&mut cx, "vs-cell-d0".into()));
    assert!(((first.left() - room.left()) - (room.right() - last.right())).abs() < px(3.), "{first:?} to {last:?} in the middle of {room:?}");
    let button = at(&mut cx, "vs-config-tab".into());
    cx.simulate_click(button.center(), Modifiers::default());
    cx.simulate_resize(size(px(1000.), px(700.)));
    draw(&mut cx, window);
    draw(&mut cx, window);
    let (room, first, last) = (at(&mut cx, "vs-rows".into()), at(&mut cx, "vs-cell-n0".into()), at(&mut cx, "vs-cell-d0".into()));
    assert!(last.right() - first.left() > room.size.width, "{first:?} to {last:?} are wider than {room:?}");
    assert!(first.left() >= room.left() && first.left() < room.left() + px(20.), "the table starts at the left edge of {room:?}: {first:?}");
    cx.simulate_event(ScrollWheelEvent { position: first.center(), delta: ScrollDelta::Pixels(point(px(-2000.), px(0.))), ..Default::default() });
    draw(&mut cx, window);
    let last = at(&mut cx, "vs-cell-d0".into());
    assert!(last.right() <= room.right() + px(0.5) && last.right() > room.right() - px(20.), "scrolled to the last column: {last:?} in {room:?}");
    let (panel, id, more) = (at(&mut cx, "vs-config-panel".into()), at(&mut cx, format!("vcfg-id-{long}")), at(&mut cx, format!("vcfg-more-{long}")));
    assert!(more.right() <= panel.right() && id.right() <= more.left() && id.size.width > px(20.), "{id:?} and {more:?} in {panel:?}");
    if noshape_ui::floating() {
        let inset = noshape_ui::text_inset();
        let (title, name, switch) = (at(&mut cx, "vcfg-box-title".into()), at(&mut cx, format!("vcfg-box-name-{long}")), at(&mut cx, format!("vcfg-box-{switch}")));
        assert!((name.left() - title.left() - inset).abs() < px(0.5) && (name.left() - switch.left() - inset).abs() < px(0.5), "{name:?} starts with the title {title:?} and the switch's name in {switch:?}");
    }
}

/// The Configuration panel is dragged between 235 px and all but the table's 160; a narrower window takes from it, a
/// wider one gives to the table (live hm1230-panelw-vs). The button stays at its edge.
#[gpui::test]
fn the_configuration_panel_is_dragged(cx: &mut TestAppContext) {
    use gpui_kit::{Modifiers, MouseButton, point, size};
    const TEST: &str = "the_configuration_panel_is_dragged";
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), TEST, crate::theme::set_dark) {
        return;
    }
    let (window, _view) = studio(cx, "config-panel-dragged");
    let mut cx = gpui_kit::VisualTestContext::from_window(window, cx);
    let near = |a: f32, b: f32| (a - b).abs() <= 1.5;
    let gap = noshape_ui::pane_margin() + noshape_ui::sheet_pad();
    let beside = |cx: &mut gpui_kit::VisualTestContext, at: &str| {
        draw(cx, window);
        let [button, panel] = ["vs-config-tab", "vs-config-panel"].map(|id| cx.debug_bounds(id).unwrap_or_else(|| panic!("{at}: {id}")));
        let edge = cx.update(|w, _| w.viewport_size().width);
        assert!(near(f32::from(panel.left()), f32::from(button.right())) && button.left() > px(0.), "{at}: {button:?} at {panel:?}");
        assert!(near(f32::from(edge - panel.right()), gap), "{at}: {panel:?} in a window {edge} wide");
        f32::from(panel.size.width)
    };
    cx.simulate_resize(size(px(1919.), px(900.)));
    draw(&mut cx, window);
    let button = cx.debug_bounds("vs-config-tab").expect("the button");
    cx.simulate_click(button.center(), Modifiers::default());
    beside(&mut cx, "opened");
    // (The row beside the app's rail, which this window doesn't have.)
    let row = noshape_ui::studio_room;
    let widest = row(1919.) - noshape_ui::sheet_sides() - 160.;
    noshape_ui_test_support::assert_edge_is_taken_everywhere(&mut cx, "vs-config-panel", |cx| draw(cx, window));
    // The edge taken inside and 3 px outside, above the button.
    for (x, grab, width) in [(1910., -3., 235.), (1919. - gap - 600., 2., 600.), (3., -3., widest)] {
        let from = cx.debug_bounds("vs-config-panel").expect("the panel");
        let (grip, y) = (f32::from(from.left()) + grab, f32::from(from.top() + from.size.height * 0.25));
        cx.simulate_mouse_move(point(px(grip), px(y)), None, Modifiers::default());
        cx.simulate_mouse_down(point(px(grip), px(y)), MouseButton::Left, Modifiers::default());
        let mut last = 0.;
        for step in 0..=4 {
            let to = point(px(grip + 4. + (x - grip - 4.) * step as f32 / 4.), px(y));
            cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::default());
            last = beside(&mut cx, &format!("dragged to {to:?}"));
        }
        cx.simulate_mouse_up(point(px(x), px(y)), MouseButton::Left, Modifiers::default());
        assert!(near(last, width), "dragged to {x}: {last} px wide, not {width}");
        for lang in ["en", "de"] {
            crate::i18n::set_current(lang);
            cx.update(|window, _| window.refresh());
            draw(&mut cx, window);
            let lines = noshape_ui_test_support::assert_empty_words_stand_inside(&mut cx, "vs-config-panel", &format!("{lang}, {width} px"));
            // (In the 400 px the words have at most, the link just fits in the app's fonts, not in the wider one of tests.)
            assert!(width >= 300. || lines > 1, "{lang}, {width} px: {lines} lines");
        }
        crate::i18n::set_current("en");
    }
    let mut widths = Vec::new();
    for room in [size(px(1200.), px(800.)), noshape_ui::length::least_window(), size(px(1919.), px(900.))] {
        cx.simulate_resize(room);
        widths.push((f32::from(room.width), beside(&mut cx, &format!("{room:?}"))));
    }
    assert!(widths[..2].iter().all(|(room, w)| near(row(*room) - w - noshape_ui::sheet_sides(), 160.)) && near(widths[2].1, widths[1].1), "{widths:?}");
}

/// `view`'s table as a panel `width` px wide shows it.
fn in_a_panel(cx: &mut TestAppContext, view: &Entity<VariableStudioView>, width: f32) -> (AnyWindowHandle, Entity<VariableStudioView>) {
    use gpui_kit::{InteractiveElement as _, StatefulInteractiveElement as _};
    struct Panel(Entity<VariableStudioView>, f32);
    impl Render for Panel {
        fn render(&mut self, _: &mut Window, _: &mut gpui_kit::Context<Self>) -> impl IntoElement {
            let rows = noshape_ui::pane_tables(div().id("rows").size_full().overflow_y_scroll().restrict_scroll_to_axis(), 0.).child(self.0.clone());
            div().size_full().flex().child(div().debug_selector(|| "panel".into()).w(px(self.1)).h_full().child(rows))
        }
    }
    let shown = cx.update(|cx| {
        let (doc, tab) = {
            let v = view.read(cx);
            (v.doc.clone(), v.tab)
        };
        let mut table = None;
        let window = gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
            let v = cx.new(|cx| VariableStudioView::new_in_panel(doc, tab, tab, window, cx));
            table = Some(v.clone());
            cx.new(|_| Panel(v, width))
        })
        .unwrap()
        .0;
        (window, table.unwrap())
    });
    draw(cx, shown.0);
    shown
}

/// A panel's variable table is wider than a narrow panel: as far from its right side as from its left, there its columns
/// scroll sideways.
#[gpui::test]
fn a_panels_table_keeps_its_room_on_both_sides(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "a_panels_table_keeps_its_room_on_both_sides", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let names: Vec<String> = (0..20).map(|n| format!("width_{n}")).collect();
    let (_, view) = studio_with(cx, "panel-room", &names.iter().map(|n| (n.as_str(), "LENGTH", "10 mm")).collect::<Vec<_>>());
    let (window, _) = in_a_panel(cx, &view, 300.);
    let mut cx = gpui_kit::VisualTestContext::from_window(window, cx);
    let form = &noshape_ui::t().form;
    noshape_ui_test_support::WideTable { panel: "panel", table: "vs-grid", row: "vs-grid", names: &[], room: form.pad, text: form.pad + form.text_inset }.check(&mut cx, "vs-grid");
}

/// In a narrow panel a cell the arrows select outside the table comes to its middle, Name staying where it is; back at
/// Name the table keeps its scroll (live hm1231-ps-narrowvar).
#[gpui::test]
fn a_narrow_panels_selected_cell_comes_into_view(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "a_narrow_panels_selected_cell_comes_into_view", crate::theme::set_dark) {
        return;
    }
    let (_, view) = studio_with(cx, "narrow-panel", &[("width", "LENGTH", "10 mm"), ("depth", "LENGTH", "20 mm")]);
    let (window, table) = in_a_panel(cx, &view, 246.);
    cx.update_window(window, |_, w, cx| table.update(cx, |t, cx| t.select_cell("n1", w, cx))).unwrap();
    draw(cx, window);
    let at = |cx: &mut TestAppContext| {
        let mut cx = gpui_kit::VisualTestContext::from_window(window, cx);
        ["wide-table", "vs-cell-n1", "vs-cell-t1", "vs-cell-e1", "vs-cell-d1"].map(|id| cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} drawn")))
    };
    let start = at(cx);
    let [shown, name, kind, value, _] = start;
    assert!(kind.left() < shown.right() && value.left() >= shown.right(), "Value starts outside: {start:?}");
    let mut press = |key: &str, cell: &str| {
        keys(cx, window, &[key]);
        draw(cx, window);
        assert_eq!(cx.read(|cx| table.read(cx).cell_selected.clone()).as_deref(), Some(cell), "{key}");
        let now = at(cx);
        assert_eq!((now[0], now[1]), (shown, name), "{key}: Name stays in place");
        now
    };
    assert_eq!(press("right", "t1"), start, "a cell partly in view moves nothing");
    let at_value = press("right", "e1");
    assert!((at_value[3].center().x - shown.center().x).abs() <= px(1.), "Value in the middle: {at_value:?}");
    assert_eq!(press("left", "t1"), at_value, "back on a cell partly in view");
    press("right", "e1");
    let at_desc = press("right", "d1");
    assert!(at_desc[4].left() < shown.right() && at_desc[4].right() > name.right(), "Description in view: {at_desc:?}");
    for (key, cell) in [("left", "e1"), ("left", "t1"), ("left", "n1")] {
        press(key, cell);
    }
}

/// The table of another document's variables in a narrow panel: its last column can be reached, Name staying in place.
#[gpui::test]
fn a_narrow_panels_readonly_table_scrolls_beside_its_name(cx: &mut TestAppContext) {
    use gpui_kit::InteractiveElement as _;
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "a_narrow_panels_readonly_table_scrolls_beside_its_name", crate::theme::set_dark) {
        return;
    }
    struct Panel(Entity<DocModel>, noshape_model::variables::StudioRef);
    impl Render for Panel {
        fn render(&mut self, window: &mut Window, cx: &mut gpui_kit::Context<Self>) -> impl IntoElement {
            let table = crate::variable_insert::readonly_table(&self.0, crate::variable_insert::InsertTarget::Studio(self.1.studio), &self.1, 0, 1, window, cx);
            div().size_full().flex().child(noshape_ui::pane_tables(div().w(px(246.)), 0.).debug_selector(|| "panel".into()).children(table))
        }
    }
    let (_, view) = studio_with(cx, "readonly-panel", &[("width", "LENGTH", "10 mm")]);
    let window = cx.update(|cx| {
        let (doc, studio) = (view.read(cx).doc.clone(), view.read(cx).tab);
        let r = noshape_model::variables::StudioRef { studio, variables: None, external: None, config: Default::default() };
        gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| cx.new(|_| Panel(doc, r))).unwrap().0
    });
    draw(cx, window);
    let at = |cx: &mut TestAppContext| {
        let mut cx = gpui_kit::VisualTestContext::from_window(window, cx);
        ["wide-table", "ro-head-0", "ro-head-3"].map(|id| cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} drawn")))
    };
    let [table, name, last] = at(cx);
    assert!(last.left() > table.right(), "Description starts outside: {last:?} in {table:?}");
    let wheel = gpui_kit::ScrollWheelEvent { position: table.center(), delta: gpui_kit::ScrollDelta::Pixels(gpui_kit::point(px(-2000.), px(0.))), ..Default::default() };
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(wheel);
    draw(cx, window);
    let [_, name_now, last] = at(cx);
    assert_eq!(name_now, name, "Name stays in place");
    assert!((last.right() - table.right()).abs() <= px(1.5), "Description ends with the table: {last:?} in {table:?}");
}

/// A window made taller in one go (maximised) shows the variables that came into view at once.
#[gpui::test]
fn a_taller_window_shows_the_variables_that_came_into_view(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "a_taller_window_shows_the_variables_that_came_into_view", crate::theme::set_dark) {
        return;
    }
    let names: Vec<String> = (0..100).map(|n| format!("v{n}")).collect();
    let variables: Vec<_> = names.iter().map(|n| (n.as_str(), "LENGTH", "1 mm")).collect();
    let (window, _view) = studio_with(cx, "taller", &variables);
    let rows: Vec<String> = (0..100).map(|n| format!("vs-val-{n}")).collect();
    noshape_ui_test_support::assert_a_taller_list_shows_its_rows(&mut gpui_kit::VisualTestContext::from_window(window, cx), "vs-rows", &rows, [700., 1700.].map(|h| size(px(1200.), px(h))));
}
