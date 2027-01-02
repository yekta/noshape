//! The fields matrix (docs/parity/interaction-feel.md "Fields"): live2's feel/fields.json "numericFields" rows (what a
//! number field shows after Enter, blurred and refocused, invalid and negative input, the arrow keys and the wheel,
//! the autocomplete list) on the block start's Extrude 1. A row ours doesn't match yet is a gap; the test fails when a
//! row's status moves either way.

use super::*;
use gpui_kit::{MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent};

/// Extrude 1 of the block opened for editing; its window, view and dialog.
fn edit_extrude(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<PartStudioView>, Entity<crate::feature_dialog::FeatureDialog>) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, name, Some(starts["block"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    let id = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Extrude 1").unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Extrude dialog").dialog.clone());
    (window, view, dialog)
}

/// A field of the dialog as its state reads it (its shown text, "ok" / "error"); "Draft angle" is the unlabelled
/// number on Draft's row.
fn field(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>, label: &str) -> Option<(String, String)> {
    draw(cx, window);
    let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    let fields = state["dialog"]["fields"].as_array()?.clone();
    let f = match label {
        "Draft angle" => {
            let at = fields.iter().position(|f| f["label"] == "Draft")?;
            fields[at + 1..].iter().find(|f| f["kind"] == "number")?.clone()
        }
        _ => fields.iter().find(|f| f["label"] == label)?.clone(),
    };
    Some((f["text"].as_str()?.to_string(), f["state"].as_str()?.to_string()))
}

/// `path`'s field focused with its text selected, `typed` typed over it, then `then` pressed.
fn type_in(cx: &mut TestAppContext, window: AnyWindowHandle, dialog: &Entity<crate::feature_dialog::FeatureDialog>, path: &str, typed: &str, then: &[&str]) {
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected(path, w, cx))).unwrap();
    draw(cx, window);
    let chars: Vec<String> = typed.chars().map(|c| if c == ' ' { "space".to_string() } else { c.to_string() }).collect();
    let mut all: Vec<&str> = chars.iter().map(String::as_str).collect();
    all.extend_from_slice(then);
    keys(cx, window, &all);
}

/// The keyboard off the dialog's fields (a click on the graphics' empty space blurs them, live).
fn blur(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>) {
    cx.update_window(window, |_, w, cx| {
        let focus = view.read(cx).focus.clone();
        w.focus(&focus, cx);
    })
    .unwrap();
    draw(cx, window);
}

fn depth(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>) -> String {
    field(cx, window, view, "Depth").map(|f| f.0).unwrap_or_default()
}

fn expect<T: PartialEq + std::fmt::Debug>(got: T, want: T, what: &str) -> Result<(), String> {
    if got == want { Ok(()) } else { Err(format!("{what}: ours {got:?}, live {want:?}")) }
}

type Check = fn(&mut TestAppContext) -> Result<(), String>;

struct Row {
    id: &'static str,
    live: &'static str,
    check: Check,
    gap: bool,
}

fn rows() -> Vec<Row> {
    vec![
        Row { id: "Enter: the expression, its unit added", live: "'10+5' -> '(10+5) mm', '10.123456' -> '10.123456 mm', '1 in' stays", gap: false, check: |cx| {
            let (window, view, dialog) = edit_extrude(cx, "fl-enter");
            let mut got = Vec::new();
            for typed in ["10+5", "10.123456", "1 in"] {
                type_in(cx, window, &dialog, "depth", typed, &["enter"]);
                got.push(depth(cx, window, &view));
            }
            expect(got, vec!["(10+5) mm".to_string(), "10.123456 mm".into(), "1 in".into()], "Depth after Enter")
        } },
        Row { id: "blurred: the value in the document unit, 3 decimals", live: "'(10+5) mm' -> '15 mm', '1 in' -> '25.4 mm', '10.123456' -> '10.123 mm'", gap: false, check: |cx| {
            let (window, view, dialog) = edit_extrude(cx, "fl-blur");
            let mut got = Vec::new();
            for typed in ["10+5", "1 in", "10.123456"] {
                type_in(cx, window, &dialog, "depth", typed, &["enter"]);
                blur(cx, window, &view);
                got.push(depth(cx, window, &view));
            }
            expect(got, vec!["15 mm".to_string(), "25.4 mm".into(), "10.123 mm".into()], "Depth blurred")
        } },
        Row { id: "Tab: the typed expression applied, its value shown", live: "live2 ev1212-extrude-depth-expression / -inch: '10+5' + Tab -> '15 mm', '1 in' + Tab -> '25.4 mm'", gap: false, check: |cx| {
            let (window, view, dialog) = edit_extrude(cx, "fl-tab");
            let mut got = Vec::new();
            for typed in ["10+5", "1 in"] {
                type_in(cx, window, &dialog, "depth", typed, &["tab"]);
                got.push(depth(cx, window, &view));
            }
            expect(got, vec!["15 mm".to_string(), "25.4 mm".into()], "Depth after Tab")
        } },
        Row { id: "Tab, then Ctrl+Z: the typed depth undone", live: "live2 ev1212-extrude-edit-undo-in-dialog s13-14: '20' + Tab onto Depth's tolerance button, Ctrl+Z -> '10 mm', Undo off, Redo on", gap: false, check: |cx| {
            let (window, view, dialog) = edit_extrude(cx, "fl-tab-undo");
            type_in(cx, window, &dialog, "depth", "20", &["tab"]);
            let typed = depth(cx, window, &view);
            let on = cx.update_window(window, |_, w, cx| dialog.read(cx).focused_control(w, cx)).unwrap();
            keys(cx, window, &["secondary-z"]);
            expect((typed, on, depth(cx, window, &view)), ("20 mm".to_string(), Some("tol:depth".to_string()), "10 mm".to_string()), "(Depth after Tab, the control with the keyboard, Depth after Ctrl+Z)")
        } },
        Row { id: "refocused: the expression again", live: "the field shows the typed expression ('(10+5) mm'): the value shown blurred is display only", gap: false, check: |cx| {
            let (window, view, dialog) = edit_extrude(cx, "fl-refocus");
            type_in(cx, window, &dialog, "depth", "10+5", &["enter"]);
            blur(cx, window, &view);
            cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
            expect(depth(cx, window, &view), "(10+5) mm".to_string(), "Depth refocused")
        } },
        Row { id: "invalid: on Enter, kept, ✓ off", live: "'abc' + Enter: the field pink (invalid), the text kept, the title red, ✓ disabled, nothing to undo (number-field-invalid)", gap: false, check: |cx| {
            let (window, view, dialog) = edit_extrude(cx, "fl-invalid");
            type_in(cx, window, &dialog, "depth", "abc", &["enter"]);
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            let f = field(cx, window, &view, "Depth").ok_or("no Depth")?;
            let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
            let d = &state["dialog"];
            let undo = state["undo"]["undo"].as_bool();
            expect((f.0.as_str(), f.1.as_str(), d["titleState"].as_str(), d["ok"].as_str(), undo), ("abc", "error", Some("error"), Some("disabled"), Some(false)), "(text, field, title, ✓, undo)")
        } },
        Row { id: "negative length: accepted", live: "'-5' in Depth: '-5 mm', not red (the extrude goes the other way)", gap: false, check: |cx| {
            let (window, view, dialog) = edit_extrude(cx, "fl-negative");
            type_in(cx, window, &dialog, "depth", "-5", &["enter"]);
            let f = field(cx, window, &view, "Depth").ok_or("no Depth")?;
            expect((f.0.as_str(), f.1.as_str()), ("-5 mm", "ok"), "Depth")
        } },
        Row { id: "angle: unitless gets deg; negative refused", live: "'5' in Draft angle -> '5 deg'; '-5' -> '-5 deg' invalid", gap: false, check: |cx| {
            let (window, view, dialog) = edit_extrude(cx, "fl-angle");
            cx.update(|cx| dialog.update(cx, |d, cx| d.set_value("hasDraft", noshape_model::params::ParamValue::Bool(true), cx)));
            draw(cx, window);
            type_in(cx, window, &dialog, "draftAngle", "5", &["enter"]);
            let five = field(cx, window, &view, "Draft angle").ok_or("no Draft angle")?;
            type_in(cx, window, &dialog, "draftAngle", "-5", &["enter"]);
            let minus = field(cx, window, &view, "Draft angle").ok_or("no Draft angle")?;
            expect((five.0.as_str(), minus.0.as_str(), minus.1.as_str()), ("5 deg", "-5 deg", "error"), "'5', then '-5' (its state)")
        } },
        Row { id: "arrow keys step the value", live: "Up +1 unit, Down −1, Shift+Up +10, Alt+Up +1 (10 mm -> 11 mm …), the text selected after each", gap: false, check: |cx| {
            let (window, view, dialog) = edit_extrude(cx, "fl-arrows");
            let mut got = Vec::new();
            for key in ["up", "down", "shift-up", "alt-up"] {
                type_in(cx, window, &dialog, "depth", "10", &["enter", key]);
                got.push(depth(cx, window, &view));
            }
            expect(got, vec!["11 mm".to_string(), "9 mm".into(), "20 mm".into(), "11 mm".into()], "Depth after Up, Down, Shift+Up, Alt+Up from 10")
        } },
        Row { id: "arrow keys: Ctrl a tenth, another unit stepped in the workspace's, typed text not at all", live: "10 mm Ctrl+Up 10.1 mm; a committed '1 in' Up '26.4 mm'; '1 in' typed, not Entered: Up changes nothing (live2 dialog-keys-1118)", gap: false, check: |cx| {
            let (window, view, dialog) = edit_extrude(cx, "fl-arrows-units");
            type_in(cx, window, &dialog, "depth", "10", &["enter", "ctrl-up"]);
            let tenth = depth(cx, window, &view);
            type_in(cx, window, &dialog, "depth", "1 in", &["enter", "up"]);
            let inch = depth(cx, window, &view);
            type_in(cx, window, &dialog, "depth", "1 in", &["up"]);
            let typed = depth(cx, window, &view);
            expect((tenth.as_str(), inch.as_str(), typed.as_str()), ("10.1 mm", "26.4 mm", "1 in"), "(10 Ctrl+Up, '1 in' Enter Up, '1 in' Up)")
        } },
        Row { id: "invalid: '5+' fine while typed, pink with a red title on Enter", live: "no error while typing '5+'; Enter: the box pink, the title red, so after blur too (live2 dialog-keys-1118 a1-a2)", gap: false, check: |cx| {
            let (window, view, dialog) = edit_extrude(cx, "fl-five-plus");
            type_in(cx, window, &dialog, "depth", "5+", &[]);
            let typing = field(cx, window, &view, "Depth").ok_or("no Depth")?.1;
            keys(cx, window, &["enter"]);
            let title = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap()["dialog"]["titleState"].as_str().map(str::to_string);
            let entered = (field(cx, window, &view, "Depth").ok_or("no Depth")?.1, title(cx));
            blur(cx, window, &view);
            let blurred = (field(cx, window, &view, "Depth").ok_or("no Depth")?.1, title(cx));
            let error = ("error".to_string(), Some("error".to_string()));
            expect((typing.as_str(), entered, blurred), ("ok", error.clone(), error), "(the field while typing, (field, title) after Enter, after blur)")
        } },
        Row { id: "unknown variable: '#zz' + Enter opens Create variable", live: "'#zz' (no such variable) + Enter opens the Create variable popup (live2 dialog-keys-1118 a3)", gap: false, check: |cx| {
            let (window, _view, dialog) = edit_extrude(cx, "fl-unknown-var");
            type_in(cx, window, &dialog, "depth", "#zz", &["enter"]);
            draw(cx, window);
            expect(gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("create-variable").is_some(), true, "Create variable open")
        } },
        Row { id: "autocomplete: units and functions by what's typed", live: "Depth '1 m': m, max( x , y ), min( x , y ), mm; '1 i': in, isInteger( x ); '#': New variable…; Draft angle '5 m': max, min", gap: false, check: |cx| {
            let (window, _view, dialog) = edit_extrude(cx, "fl-complete");
            let list = |cx: &mut TestAppContext| cx.update(|cx| dialog.read(cx).ui_list()).map(|l| l["detail"].as_array().map(|r| r.iter().filter_map(|x| x.as_str().map(str::to_string)).collect::<Vec<_>>()).unwrap_or_default()).unwrap_or_default();
            type_in(cx, window, &dialog, "depth", "1 m", &[]);
            let m = list(cx);
            type_in(cx, window, &dialog, "depth", "1 i", &[]);
            let i = list(cx);
            expect((m, i), (vec!["m".to_string(), "max( x , y )".into(), "min( x , y )".into(), "mm".into()], vec!["in".to_string(), "isInteger( x )".into()]), "'1 m', '1 i'")
        } },
        Row { id: "autocomplete: Esc closes the list only", live: "Esc closes the menu; the dialog stays open", gap: false, check: |cx| {
            let (window, view, dialog) = edit_extrude(cx, "fl-complete-esc");
            type_in(cx, window, &dialog, "depth", "1 m", &["escape"]);
            let open = cx.update(|cx| dialog.read(cx).ui_list().is_some());
            expect((open, cx.update(|cx| view.read(cx).edit.is_some())), (false, true), "(list open, dialog open)")
        } },
        Row { id: "autocomplete: the open list moves nothing, under the field's right end", live: "live2 ac-menu (11-15): the '#' and 'asin' lists overlay the rows below, which keep their rects; the list's top is the input's bottom, its right edge the input's",  gap: false, check: |cx| {
            let (window, _view, dialog) = edit_extrude(cx, "fl-complete-still");
            let bounds = |cx: &mut TestAppContext| {
                draw(cx, window);
                let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
                ["row-symmetric", "row-hasDraft", "feature-dialog"].map(|s| vcx.debug_bounds(s).map(|b| format!("{s} {:?} {:?}", b.origin, b.size)).unwrap_or_else(|| format!("no {s}")))
            };
            type_in(cx, window, &dialog, "depth", "1", &[]);
            let closed = bounds(cx);
            let mut open = Vec::new();
            let mut placed = Vec::new();
            for typed in ["#", "asin"] {
                type_in(cx, window, &dialog, "depth", typed, &[]);
                if cx.update(|cx| dialog.read(cx).ui_list().is_none()) {
                    return Err(format!("no list after '{typed}'"));
                }
                open.push(bounds(cx));
                let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
                let (Some(f), Some(l)) = (vcx.debug_bounds("numf-depth"), vcx.debug_bounds("var-complete")) else { return Err("no Depth field or list".into()) };
                placed.push((l.top() - f.bottom(), l.right() - f.right()));
            }
            expect((open, placed), (vec![closed.clone(), closed], vec![(px(by_look(0., 4.)), px(0.)); 2]), "(row and dialog bounds, list top − field bottom and right − right) with the '#' and 'asin' lists open")
        } },
        Row { id: "the wheel over the focused field steps it", live: "live fields-gaps (11-16): +1 mm per notch up, −1 down, Shift ×10, Ctrl ×0.1 (10 -> 11 -> 12 -> 11 -> 21 -> 21.1 mm)", gap: false, check: |cx| {
            let (window, view, dialog) = edit_extrude(cx, "fl-wheel");
            type_in(cx, window, &dialog, "depth", "10", &["enter"]);
            let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("numf-depth").ok_or("no Depth field")?.center();
            let mut got = Vec::new();
            for (up, shift, control) in [(true, false, false), (true, false, false), (false, false, false), (true, true, false), (true, false, true)] {
                let modifiers = Modifiers { shift, control, ..Modifiers::none() };
                let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
                vcx.simulate_event(gpui_kit::ScrollWheelEvent { position: at, delta: gpui_kit::ScrollDelta::Lines(gpui_kit::point(0., if up { 1. } else { -1. })), modifiers, wheel_ticks: Some(gpui_kit::point(0., if up { 1. } else { -1. })), ..Default::default() });
                got.push(depth(cx, window, &view));
            }
            expect(got, vec!["11 mm".to_string(), "12 mm".into(), "11 mm".into(), "21 mm".into(), "21.1 mm".into()], "Depth after wheel up, up, down, Shift+up, Ctrl+up from 10")
        } },
        Row { id: "autocomplete: Tab after a bare # takes nothing", live: "live fields-gaps (11-16): no variables, '#' lists only New variable…, nothing highlighted; Tab closes the list, the field keeps '#', the keyboard moves on", gap: false, check: |cx| {
            let (window, view, dialog) = edit_extrude(cx, "fl-hash-tab");
            type_in(cx, window, &dialog, "depth", "#", &[]);
            let highlighted = cx.update(|cx| dialog.read(cx).ui_list()).map(|l| l["highlighted"].clone());
            keys(cx, window, &["tab"]);
            draw(cx, window);
            let list = cx.update(|cx| dialog.read(cx).ui_list().is_some());
            let popover = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("create-variable").is_some();
            let text = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap()["dialog"]["fields"].as_array().and_then(|f| f.iter().find(|f| f["label"] == "Depth").map(|f| f["text"].clone()));
            expect((highlighted, list, popover, text), (Some(serde_json::Value::Null), false, false, Some(serde_json::json!("#"))), "(highlighted row, list open, Create variable open, Depth's text) after '#' then Tab")
        } },
        Row { id: "autocomplete: Tab after a whole unit moves on", live: "live cs62-tolerance (12-01): Tolerance '1 mm' + Tab keeps '1 mm' and focuses the next control (Optimize)", gap: false, check: |cx| {
            let (window, view, dialog) = edit_extrude(cx, "fl-unit-tab");
            type_in(cx, window, &dialog, "depth", "1 mm", &[]);
            let listed = cx.update(|cx| dialog.read(cx).ui_list().is_some());
            keys(cx, window, &["tab"]);
            let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
            let text = state["dialog"]["fields"].as_array().and_then(|f| f.iter().find(|f| f["label"] == "Depth").map(|f| f["text"].clone()));
            let (list, focused) = cx.update_window(window, |_, w, cx| (dialog.read(cx).ui_list().is_some(), dialog.read(cx).focused_control(w, cx))).unwrap();
            expect((listed, list, text, focused.as_deref() == Some("in:depth")), (true, false, Some(serde_json::json!("1 mm")), false), "(list open after '1 mm', list open after Tab, Depth's text, Depth's input still focused)")
        } },
        Row { id: "New variable…: Create variable beside the field", live: "live fields-gaps (11-16): its top-left ~4 px right of the field's right end, its top level with the field's", gap: false, check: |cx| {
            let (window, _view, dialog) = edit_extrude(cx, "fl-new-variable");
            type_in(cx, window, &dialog, "depth", "#", &["enter"]);
            draw(cx, window);
            let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
            let (Some(f), Some(p)) = (vcx.debug_bounds("numf-depth"), vcx.debug_bounds("create-variable")) else { return Err("no Depth field or Create variable".into()) };
            expect((p.left() - f.right(), p.top() - f.top()), (px(4.), px(0.)), "(popover left − field right, popover top − field top)")
        } },
        Row { id: "right press: no menu, the field takes the keyboard; one Esc cancels", live: "live2 11-15 (dialog-number-rclick-menu): no menu, Chrome's or Onshape's; Depth focused, all selected; Esc closes the dialog", gap: false, check: |cx| {
            let (window, view, _dialog) = edit_extrude(cx, "fl-rpress");
            draw(cx, window);
            let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("numf-depth").ok_or("no Depth field")?.center();
            let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
            vcx.simulate_event(gpui_kit::MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::none() });
            vcx.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Right, position: at, modifiers: Modifiers::none(), click_count: 1, first_mouse: false });
            vcx.simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Right, position: at, modifiers: Modifiers::none(), click_count: 1 });
            draw(cx, window);
            let menu = cx.update(|cx| crate::os_menu::is_open(cx));
            keys(cx, window, &["escape"]);
            expect((menu, cx.update(|cx| view.read(cx).edit.is_some())), (false, false), "(menu open, dialog open after Esc)")
        } },
    ]
}

#[gpui::test]
fn the_fields_matrix_matches_live(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "the_fields_matrix_matches_live", crate::theme::set_dark) {
        return;
    }
    let rows = rows();
    let mut report = Vec::new();
    let mut moved = Vec::new();
    for r in &rows {
        let res = (r.check)(cx);
        let ok = res.is_ok();
        report.push(format!("{} {} (live: {}){}", if ok { "=" } else { "≠" }, r.id, r.live, res.err().map(|e| format!("\n    {e}")).unwrap_or_default()));
        if ok == r.gap {
            moved.push(r.id);
        }
    }
    let matched = report.iter().filter(|l| l.starts_with('=')).count();
    eprintln!("fields matrix: {matched} / {} rows match live\n{}", report.len(), report.join("\n"));
    assert!(moved.is_empty(), "rows whose status moved (update interaction-feel.md and the row's gap): {moved:?}");
}

/// Live field-errors-1124: which typed values each feature's number field rejects (pink field, red title, ✓ off, as
/// Extrude's "abc") and which it accepts, on a 40×30×20 block; a rejected field stays so while the next value is typed.
#[gpui::test]
fn feature_fields_reject_what_live_rejects(cx: &mut TestAppContext) {
    let edge = serde_json::json!(["edge through [20, 0, 20]"]);
    // (the feature, its field's path and label, values rejected, values accepted)
    type Case<'a> = (serde_json::Value, &'a str, &'a str, &'a [&'a str], &'a [&'a str]);
    let cases: Vec<Case> = vec![
        (serde_json::json!({ "type": "fillet", "name": "F", "params": { "entities": edge, "radius": "2 mm" } }), "radius", "Radius", &["0", "-2", "0.001", "5 deg"], &["2"]),
        (serde_json::json!({ "type": "chamfer", "name": "F", "params": { "entities": edge, "width": "2 mm" } }), "width", "Distance", &["0", "-2", "5 deg"], &["2"]),
        (serde_json::json!({ "type": "shell", "name": "F", "params": { "entities": ["face through [20, 15, 20]"], "thickness": "2 mm" } }), "thickness", "Shell thickness", &["0", "-2", "5 deg"], &["2", "20"]),
        (serde_json::json!({ "type": "linearPattern", "name": "F", "params": { "patternType": "PART", "entities": ["part 0"], "directionOne": edge, "distance": "60 mm", "instanceCount": "2", "operationType": "NEW" } }), "distance", "Distance", &["-3", "5 deg"], &["0", "1", "2.5", "60"]),
        (serde_json::json!({ "type": "linearPattern", "name": "F", "params": { "patternType": "PART", "entities": ["part 0"], "directionOne": edge, "distance": "60 mm", "instanceCount": "2", "operationType": "NEW" } }), "instanceCount", "Instance count", &["0", "-3", "2.5", "5 deg"], &["1", "60"]),
        (serde_json::json!({ "type": "circularPattern", "name": "F", "params": { "patternType": "PART", "entities": ["part 0"], "axis": ["edge through [40, 0, 10]"], "angle": "360 deg", "instanceCount": "4", "operationType": "NEW" } }), "angle", "Angle", &[], &["0", "-90", "400", "360", "1", "2.5"]),
        (serde_json::json!({ "type": "circularPattern", "name": "F", "params": { "patternType": "PART", "entities": ["part 0"], "axis": ["edge through [40, 0, 10]"], "angle": "360 deg", "instanceCount": "4", "operationType": "NEW" } }), "instanceCount", "Instance count", &["0", "-90", "2.5", "5 mm"], &["1", "360", "400", "90"]),
    ];
    let mut wrong = Vec::new();
    for (n, (feature, path, label, rejected, accepted)) in cases.into_iter().enumerate() {
        let start = serde_json::json!({ "units": "mm", "features": [
            { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
            { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "depth": "20 mm", "operationType": "NEW" } },
            feature
        ] });
        let (window, view) = part_studio_from(cx, &format!("fe-{n}"), Some(start));
        cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
        let id = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "F").unwrap().id);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
        draw(cx, window);
        let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
        let look = |cx: &mut TestAppContext| {
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            let f = field(cx, window, &view, label).map(|f| f.1).unwrap_or_else(|| "missing".into());
            let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
            let d = &state["dialog"];
            (f, d["titleState"].as_str().unwrap_or("").to_string(), d["ok"].as_str().unwrap_or("").to_string())
        };
        for (typed, rejects) in rejected.iter().map(|t| (*t, true)).chain(accepted.iter().map(|t| (*t, false))) {
            type_in(cx, window, &dialog, path, typed, &["enter"]);
            let (f, title, ok) = look(cx);
            // An accepted value may still fail the feature (Shell 20 mm on the block: the title red, ✓ enabled).
            let got = (f == "error", title == "error" && rejects, ok == "disabled");
            if got != (rejects, rejects, rejects) {
                wrong.push(format!("{label} {typed:?}: ours field {f} title {title} ✓ {ok}, live {}", if rejects { "rejected" } else { "accepted" }));
            }
        }
        // Rejected, then a good value typed without Enter: still rejected until the Enter.
        if let (Some(bad), Some(good)) = (rejected.first(), accepted.first()) {
            type_in(cx, window, &dialog, path, bad, &["enter"]);
            type_in(cx, window, &dialog, path, good, &[]);
            let (f, title, _) = look(cx);
            if (f.as_str(), title.as_str()) != ("error", "error") {
                wrong.push(format!("{label} {bad:?} then {good:?} typed: ours field {f} title {title}, live still rejected"));
            }
        }
    }
    assert!(wrong.is_empty(), "fields unlike live field-errors-1124:\n{}", wrong.join("\n"));
}

/// Create variable reaches over the edge of a dialog of its own colour: a line around it parts the two.
#[gpui::test]
fn in_the_new_look_a_line_parts_create_variable_from_its_dialog(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_a_line_parts_create_variable_from_its_dialog", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    let (window, _view, dialog) = edit_extrude(cx, "fl-cv-outline");
    type_in(cx, window, &dialog, "depth", "#", &["enter"]);
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let popup = vcx.debug_bounds("create-variable");
    assert!(popup.is_some(), "Create variable open");
    assert_eq!(vcx.debug_bounds("form-outline"), popup);
}

/// Live vs45-errors s47: Esc in the Create variable popup closes the popup only; the Extrude dialog stays, the Depth
/// field focused with its text selected, pink with a red title (no variable #a).
#[gpui::test]
fn escape_in_create_variable_closes_only_the_popup(cx: &mut TestAppContext) {
    let (window, view, dialog) = edit_extrude(cx, "fl-cv-escape");
    let before = field(cx, window, &view, "Depth").map(|f| f.0);
    type_in(cx, window, &dialog, "depth", "#a", &["enter"]);
    draw(cx, window);
    assert!(gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("create-variable").is_some(), "Create variable open");
    keys(cx, window, &["escape"]);
    draw(cx, window);
    assert!(gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("create-variable").is_none(), "the popup closed");
    assert!(cx.update(|cx| view.read(cx).edit.is_some()), "the Extrude dialog stays");
    let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    assert_eq!((state["focus"]["label"].as_str(), state["focus"]["all"].as_bool()), (Some("Depth"), Some(true)), "{}", state["focus"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog_state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap()["dialog"].clone();
    assert_eq!((field(cx, window, &view, "Depth").map(|f| f.1), dialog_state["titleState"].as_str()), (Some("error".to_string()), Some("error")), "Depth '#a' fails the feature");
    assert_eq!(dialog_state["fields"][0]["active"], false, "no query field active (live vs45-errors s46)");
    // Live s48: a second Esc gives Depth its text from before and the keyboard back to the view; the dialog stays.
    keys(cx, window, &["escape"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    assert!(cx.update(|cx| view.read(cx).edit.is_some()), "the Extrude dialog stays after the second Esc");
    assert_eq!((field(cx, window, &view, "Depth"), state["focus"]["kind"].as_str(), state["dialog"]["titleState"].as_str()), (before.map(|t| (t, "ok".to_string())), Some("none"), Some("ok")), "(Depth, focus, title)");
}

/// Live vf465-bad-expr s30: "#nope" + Tab after "5 kg" (a mass in a length) opens Create variable with Value the
/// Depth's last valid text, not the "5 kg" before it.
#[gpui::test]
fn create_variable_after_a_bad_value_takes_the_last_valid_one(cx: &mut TestAppContext) {
    let (window, view, dialog) = edit_extrude(cx, "fl-cv-bad");
    let before = field(cx, window, &view, "Depth").map(|f| f.0).expect("Depth");
    type_in(cx, window, &dialog, "depth", "5 kg", &["tab"]);
    draw(cx, window);
    type_in(cx, window, &dialog, "depth", "#nope", &["tab"]);
    draw(cx, window);
    let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    assert_eq!((state["focus"]["label"].as_str(), state["focus"]["text"].as_str()), (Some("Value"), Some(before.as_str())), "{}", state["focus"]);
    // Live s36, s41: Depth clicked under the popup reads as itself, and Tab there moves on to its row's button.
    let focus = |cx: &mut TestAppContext| {
        let f = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap()["focus"].clone();
        (f["kind"].as_str().map(str::to_string), f["label"].as_str().map(str::to_string))
    };
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
    draw(cx, window);
    let depth = (Some("field".to_string()), Some("Depth".to_string()));
    assert_eq!(focus(cx), depth, "Depth clicked under the popup");
    keys(cx, window, &["tab"]);
    assert_eq!(focus(cx), depth, "Tab under the popup");
    let title = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap()["dialog"]["title"].clone();
    assert_eq!(title, serde_json::json!("Create variable"), "the popup stays");
}

/// Live2 ev1214-session-variables s148: "#nosuch" + Tab in a Depth of "#wall_thickness * 4" opens Create variable with
/// Value "#wall_thickness * 4", the expression as typed (not its value).
#[gpui::test]
fn create_variable_keeps_a_variable_expression_as_typed(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "fl-cv-expr", Some(starts["vars"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    let id = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Extrude 1").unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Extrude dialog").dialog.clone());
    type_in(cx, window, &dialog, "depth", "#wall_thickness * 4", &["tab"]);
    draw(cx, window);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    type_in(cx, window, &dialog, "depth", "#nosuch", &["tab"]);
    draw(cx, window);
    let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    assert_eq!(
        (state["dialog"]["title"].as_str(), state["focus"]["label"].as_str(), state["focus"]["text"].as_str()),
        (Some("Create variable"), Some("Value"), Some("#wall_thickness * 4")),
        "{}",
        state["focus"]
    );
}

/// Live2 ev1214-session-variables s154-s157: Depth clicked under the Create variable popup has the keyboard in the
/// Extrude dialog, the popup's Value then reading its value ("#t * 4": "25.4 mm"); Tab moves on to Depth's button, the
/// popup open.
#[gpui::test]
fn depth_under_create_variable_reads_its_dialog_and_tabs_on(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "fl-cv-under", Some(starts["vars"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    let id = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Extrude 1").unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Extrude dialog").dialog.clone());
    type_in(cx, window, &dialog, "depth", "#wall_thickness * 4", &["tab"]);
    draw(cx, window);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    type_in(cx, window, &dialog, "depth", "#nosuch", &["tab"]);
    draw(cx, window);
    type_in(cx, window, &dialog, "depth", "#width/4 + 1 mm", &[]);
    draw(cx, window);
    let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    assert_eq!(
        (state["focus"]["label"].as_str(), state["focus"]["dialog"].as_str(), state["dialog"]["fields"][1]["text"].as_str()),
        (Some("Depth"), Some("Extrude 1"), Some("8 mm")),
        "{}",
        state["focus"]
    );
    keys(cx, window, &["tab"]);
    draw(cx, window);
    let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    assert_eq!(
        (state["focus"]["label"].as_str(), state["focus"]["text"].as_str(), state["dialog"]["title"].as_str()),
        (Some("Depth"), None, Some("Create variable")),
        "{}",
        state["focus"]
    );
}

/// Live2 (ww): Extrude's ✓ under the open Create variable popup does nothing; a feature row double-clicked next commits
/// both, the variable above the Extrude.
#[gpui::test]
fn ok_under_create_variable_waits_for_the_next_click_outside(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "fl-cv-ok", Some(starts["vars"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    let id = |cx: &mut TestAppContext, name: &str| cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == name).unwrap().id);
    let extrude = id(cx, "Extrude 1");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(extrude, w, cx))).unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Extrude dialog").dialog.clone());
    type_in(cx, window, &dialog, "depth", "#wall_thickness * 4", &["tab"]);
    draw(cx, window);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    type_in(cx, window, &dialog, "depth", "#nosuch", &["tab"]);
    draw(cx, window);
    type_in(cx, window, &dialog, "depth", "#width/4 + 1 mm", &["tab"]);
    draw(cx, window);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let ok = vcx.debug_bounds("dialog-ok").expect("no ✓").center();
    vcx.simulate_click(ok, Modifiers::default());
    draw(cx, window);
    let names = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().map(|f| match f.params.text("name") { "" => f.name.clone(), n => n.to_string() }).collect::<Vec<_>>());
    let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    assert_eq!(state["dialog"]["title"].as_str(), Some("Create variable"), "✓ closed the popup");
    assert!(cx.update(|cx| view.read(cx).edit.is_some()), "✓ closed the Extrude");
    assert_eq!(names(cx), ["wall_thickness", "width", "Sketch 1", "Extrude 1"]);
    let sketch = id(cx, "Sketch 1");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(sketch, w, cx))).unwrap();
    draw(cx, window);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(names(cx), ["wall_thickness", "width", "Sketch 1", "nosuch", "Extrude 1"]);
    let depth = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Extrude 1").unwrap().params.expr("depth").map(|e| e.text.clone()));
    assert_eq!(depth.as_deref(), Some("#width/4 + 1 mm"));
}

/// Live2 ww-variables-depth-expr-under-popup-ok s154 (ev1214-session-variables s154, vf465-bad-expr s36 alike): Depth clicked
/// while its Create variable popup is open takes the keyboard with the caret at the start, nothing selected, the popup
/// still open.
#[gpui::test]
fn a_field_clicked_under_its_create_variable_popup_has_the_caret_at_the_start(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "fl-cv-caret", Some(starts["vars"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    let extrude = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Extrude 1").unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(extrude, w, cx))).unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Extrude dialog").dialog.clone());
    type_in(cx, window, &dialog, "depth", "#nosuch", &["tab"]);
    draw(cx, window);
    let st = cx.update(|cx| dialog.read(cx).field_state("depth").expect("Depth"));
    cx.update_window(window, |_, w, cx| w.focus(&st.read(cx).focus_handle(cx), cx)).unwrap();
    draw(cx, window);
    assert_eq!(cx.update(|cx| (st.read(cx).value().to_string(), st.read(cx).selected_range())), ("#nosuch".to_string(), 0..0));
    let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    assert_eq!(state["dialog"]["title"].as_str(), Some("Create variable"), "the popup stays open");
}

/// Live2 ev1214-session-variables s166, s177: with #a's dialog open, the Variables below it read as typed ("#t = 0.25 in",
/// "#h = #a * 2"), the ones above and every row once it closes read their values.
#[gpui::test]
fn variables_below_the_edited_one_read_as_typed(cx: &mut TestAppContext) {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "assignVariable", "params": { "mode": "ASSIGNED", "variableType": "LENGTH", "name": "w", "lengthValue": "40 mm" } },
        { "type": "assignVariable", "params": { "mode": "ASSIGNED", "variableType": "LENGTH", "name": "a", "lengthValue": "0.25 in" } },
        { "type": "assignVariable", "params": { "mode": "ASSIGNED", "variableType": "LENGTH", "name": "t", "lengthValue": "0.25 in" } },
        { "type": "assignVariable", "params": { "mode": "ASSIGNED", "variableType": "LENGTH", "name": "h", "lengthValue": "#a * 2" } }
    ] });
    let (window, view) = part_studio_from(cx, "fl-var-typed", Some(start));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let names = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        v.studio(cx).unwrap().features.iter().map(|f| v.shown_feature_name(f, cx)).collect::<Vec<_>>()
    });
    let closed = ["#w = 40 mm", "#a = 6.35 mm", "#t = 6.35 mm", "#h = 12.7 mm"].map(String::from).to_vec();
    assert_eq!(names(cx), closed, "closed");
    let a = cx.update(|cx| view.read(cx).studio(cx).unwrap().features[1].id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(a, w, cx))).unwrap();
    draw(cx, window);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_some());
    assert_eq!(names(cx), ["#w = 40 mm", "#a = 6.35 mm", "#t = 0.25 in", "#h = #a * 2"].map(String::from).to_vec(), "#a open");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
    assert_eq!(names(cx), closed, "closed again");
}

/// Live2 ev1213-material-variable-tab-type-length-variable (vars): Material › Variable, "#" lists the variables with
/// their values (no "New variable…"), "wid" leaves "#width", Tab closes the list keeping the text; ✓ does nothing
/// (a length variable is no material), Esc closes the panel, nothing assigned.
#[gpui::test]
fn material_variable_field_lists_the_variables(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "mat-var-list", Some(starts["vars"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        let b = v.display.bodies.first().map(|b| b.id.clone()).unwrap();
        v.open_material_panel(vec![b], w, cx);
    }))
    .unwrap();
    draw(cx, window);
    let tab = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("mat-tab-var").expect("the Variable tab").center();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(tab, gpui_kit::Modifiers::default());
    draw(cx, window);
    let field = cx.update(|cx| view.read(cx).ui.material_panel.as_ref().unwrap().var_field.clone());
    cx.update_window(window, |_, w, cx| field.update(cx, |s, cx| s.focus(w, cx))).unwrap();
    draw(cx, window);
    let list = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap()["list"].clone();
    keys(cx, window, &["#"]);
    draw(cx, window);
    let hash = list(cx);
    keys(cx, window, &["w", "i", "d"]);
    draw(cx, window);
    let wid = list(cx);
    assert_eq!(
        (hash["rows"].clone(), hash["detail"].clone(), wid["rows"].clone(), wid["detail"].clone()),
        (serde_json::json!(["#wall_thickness", "#width"]), serde_json::json!(["#wall_thickness 2 mm", "#width 30 mm"]), serde_json::json!(["#width"]), serde_json::json!(["#width 30 mm"])),
        "the list after # and after #wid"
    );
    keys(cx, window, &["t", "h", "tab"]);
    draw(cx, window);
    let text = cx.update(|cx| field.read(cx).value().to_string());
    assert_eq!((list(cx), text.as_str()), (serde_json::Value::Null, "#width"), "Tab: the list closed, the text kept");
    let ok = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("mat-ok").expect("✓").center();
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(ok, gpui_kit::Modifiers::default());
    draw(cx, window);
    let open = cx.update(|cx| view.read(cx).ui.material_panel.is_some());
    keys(cx, window, &["escape"]);
    let (closed, assigned) = cx.update(|cx| {
        let v = view.read(cx);
        (v.ui.material_panel.is_none(), v.studio(cx).is_some_and(|s| s.part_properties.values().any(|p| p.material.is_some())))
    });
    assert_eq!((open, closed, assigned), (true, true, false), "✓ leaves the panel open; Esc closes it; nothing assigned");
}

/// Live (ev1213-extrude-depth-focused-hover-regions s31, and every dialog field click): the press that focuses Depth
/// selects all its text at once, before the next frame (psui vibe2 replay 12-13: under load the field read with the
/// caret at the start until then); the release keeps it.
#[gpui::test]
fn a_press_on_an_unfocused_field_selects_all_at_once(cx: &mut TestAppContext) {
    let (window, view, dialog) = edit_extrude(cx, "fl-press-selects");
    blur(cx, window, &view);
    let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("numf-depth").expect("the Depth field").center();
    let st = cx.update(|cx| dialog.read(cx).field_state("depth")).expect("Depth's input");
    let read = |cx: &mut TestAppContext| cx.update(|cx| (st.read(cx).value().len(), st.read(cx).selected_range()));
    // The press and the read in one update: no frame, so no focus event, comes between them.
    let pressed = cx.update_window(window, |_, w, cx| {
        let down = gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: Default::default(), click_count: 1, first_mouse: false };
        w.dispatch_event(gpui_kit::PlatformInput::MouseDown(down), cx);
        st.read(cx).selected_range()
    }).unwrap();
    let (len, _) = read(cx);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_up(at, gpui_kit::MouseButton::Left, gpui_kit::Modifiers::default());
    draw(cx, window);
    let (_, released) = read(cx);
    assert!(len > 0, "Depth holds its value");
    assert_eq!((pressed, released), (0..len, 0..len), "Depth's selection on the press (no frame yet) and after the release");
}

/// Live vf465-autocomplete s13: "#w" + Tab takes #wall_thickness as typed text, the caret after it in Depth, and Undo
/// stays off.
#[gpui::test]
fn tab_takes_a_listed_variable_and_keeps_the_field(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "fl-var-tab", Some(starts["vars"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    let id = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Extrude 1").unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Extrude dialog").dialog.clone());
    type_in(cx, window, &dialog, "depth", "#w", &["tab"]);
    draw(cx, window);
    let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    let focus = (state["focus"]["label"].as_str(), state["focus"]["text"].as_str(), state["focus"]["selection"].clone());
    assert_eq!(focus, (Some("Depth"), Some("#wall_thickness"), serde_json::json!([15, 15])), "{}", state["focus"]);
    assert_eq!(state["undo"]["undo"], serde_json::json!(false), "{}", state["undo"]);
}

/// Live vf465-autocomplete s35: "#wi" + Enter takes #width as typed text; Esc puts Depth back to its committed value,
/// the keyboard off it and the dialog open.
#[gpui::test]
fn escape_after_an_entered_variable_reverts_the_field(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "fl-var-esc", Some(starts["vars"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    let id = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.iter().find(|f| f.name == "Extrude 1").unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(id, w, cx))).unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Extrude dialog").dialog.clone());
    let before = dialog.update(cx, |d, cx| d.field_text("depth", cx));
    type_in(cx, window, &dialog, "depth", "#wi", &["enter"]);
    draw(cx, window);
    assert_eq!(dialog.update(cx, |d, cx| d.field_text("depth", cx)).as_deref(), Some("#width"));
    keys(cx, window, &["escape"]);
    draw(cx, window);
    let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    assert_eq!(state["dialog"]["title"], serde_json::json!("Extrude 1"), "the dialog stays");
    assert_eq!(state["focus"]["kind"], serde_json::json!("none"), "{}", state["focus"]);
    assert_eq!(dialog.update(cx, |d, cx| d.field_text("depth", cx)), before);
}

/// Live var45-create-from-field s10: the Create variable popup's ✓ gives Depth the keyboard back with the caret at the
/// end of "#h", nothing selected.
#[gpui::test]
fn accepting_create_variable_leaves_the_caret_at_the_end(cx: &mut TestAppContext) {
    let (window, view, dialog) = edit_extrude(cx, "fl-cv-accept");
    type_in(cx, window, &dialog, "depth", "#h", &["enter"]);
    draw(cx, window);
    assert!(gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("create-variable").is_some(), "Create variable open");
    keys(cx, window, &["enter"]);
    draw(cx, window);
    assert!(gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("create-variable").is_none(), "the popup closed");
    let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    assert_eq!((state["focus"]["label"].as_str(), state["focus"]["text"].as_str(), state["focus"]["selection"].clone()), (Some("Depth"), Some("#h"), serde_json::json!([2, 2])), "{}", state["focus"]);
    assert_eq!((state["dialog"]["fields"][0]["active"].clone(), state["selection"]["count"].clone()), (serde_json::json!(false), serde_json::json!(1)), "no query field active, its region still selected (live s9)");
}

/// Live var45-undefined-selfref s14: with the Create variable popup open and nothing focused (the Extrude ✓ clicked),
/// Esc closes the popup only and gives Depth the keyboard back, its text selected.
#[gpui::test]
fn escape_unfocused_closes_only_the_create_variable_popup(cx: &mut TestAppContext) {
    let (window, view, dialog) = edit_extrude(cx, "fl-cv-escape-unfocused");
    type_in(cx, window, &dialog, "depth", "#nosuch", &["enter"]);
    draw(cx, window);
    blur(cx, window, &view);
    keys(cx, window, &["escape"]);
    draw(cx, window);
    assert!(gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("create-variable").is_none(), "the popup closed");
    assert!(cx.update(|cx| view.read(cx).edit.is_some()), "the Extrude dialog stays");
    let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    assert_eq!((state["focus"]["label"].as_str(), state["focus"]["all"].as_bool()), (Some("Depth"), Some(true)), "{}", state["focus"]);
}

/// Live rh439-rib-thickness-zero, -helix-pitch-zero s16: Esc in a box whose applied value fails the feature (Shell's
/// Thickness 0, the box and title red, the box still focused) puts its last good value back and blurs it; the dialog
/// stays, its title as before (a Shell without faces fails anyway).
#[gpui::test]
fn escape_in_a_failing_box_puts_its_good_value_back(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "fl-esc-failing", Some(starts["block"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("shell", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Shell dialog").dialog.clone());
    let before = field(cx, window, &view, "Shell thickness").map(|f| f.0);
    let title = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap()["dialog"]["titleState"].clone();
    type_in(cx, window, &dialog, "thickness", "0", &["enter"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    assert_eq!((state["focus"]["label"].as_str(), state["dialog"]["titleState"].as_str(), field(cx, window, &view, "Shell thickness").map(|f| f.1)), (Some("Shell thickness"), Some("error"), Some("error".to_string())), "Thickness 0 fails, its box focused and red");
    keys(cx, window, &["escape"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert!(cx.update(|cx| view.read(cx).edit.is_some()), "the Shell dialog stays");
    let state = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
    assert_eq!((field(cx, window, &view, "Shell thickness"), state["focus"]["kind"].as_str(), state["dialog"]["titleState"].clone()), (before.map(|t| (t, "ok".to_string())), Some("none"), title), "(Thickness, focus, title as before)");
}

/// Live gd457-fillet-drag s7-s13 (DEPTH-0404-FILLET-FOCUS): in a new Fillet, a press on the block's top face dragged
/// 10 mm across it, held and released, picks nothing and leaves Entities to fillet the keyboard.
#[gpui::test]
fn a_drag_across_a_face_keeps_the_fillet_field(cx: &mut TestAppContext) {
    let Some(_gpu) = super::feel::gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "fl-fillet-drag", Some(starts["block"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
    // No camera animation left to move the view under the drag (a loaded host's load fit), and the press rules on a
    // test clock: the hold is the test's, not the host's.
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).viewport.read(cx).animating());
    let clock = std::rc::Rc::new(std::cell::Cell::new(std::time::Instant::now()));
    let c = clock.clone();
    view.update(cx, |v, cx| {
        v.viewport.update(cx, |vp, cx| {
            vp.set_clock(move || c.get());
            let size = vp.size();
            vp.camera.fit_sphere(glam::DVec3::new(0.020, 0.015, 0.005), 0.040, size.x / size.y);
            vp.request_frame(cx);
        })
    });
    draw(cx, window);
    let focus = |cx: &mut TestAppContext| {
        let s = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
        ((s["focus"]["kind"].as_str().map(str::to_string), s["selection"]["count"].as_u64()), s["selection"].to_string())
    };
    let (now, picked) = focus(cx);
    assert_eq!(now, (Some("field".to_string()), Some(0)), "Entities to fillet active at the opening ({picked})");
    let pointer = super::feel::Pointer::new(cx, window, &view);
    let at = |cx: &mut TestAppContext, p: glam::DVec3| {
        let local = cx.update(|cx| view.read(cx).viewport.read(cx).project(p).unwrap());
        pointer.window_point(cx, local)
    };
    let (from, to) = (at(cx, glam::DVec3::new(0.015, 0.015, 0.010)), at(cx, glam::DVec3::new(0.025, 0.015, 0.010)));
    let local = cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(0.015, 0.015, 0.010)).unwrap());
    pointer.move_to(cx, &view, local);
    assert!(matches!(cx.update(|cx| view.read(cx).hover.clone()), Some(Reference::Face(_))), "the top face under the press");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_event(MouseMoveEvent { position: from, pressed_button: None, modifiers: Modifiers::default() });
    vcx.simulate_event(MouseDownEvent { button: MouseButton::Left, position: from, modifiers: Modifiers::default(), click_count: 1, first_mouse: false });
    // Held past the viewport's 50 ms before moving, as live's press was: moves all sent within it stay a click.
    clock.set(clock.get() + std::time::Duration::from_millis(60));
    for k in 1..=15 {
        let p = from + (to - from) * (k as f32 / 15.);
        vcx.simulate_event(MouseMoveEvent { position: p, pressed_button: Some(MouseButton::Left), modifiers: Modifiers::default() });
    }
    vcx.simulate_event(MouseUpEvent { button: MouseButton::Left, position: to, modifiers: Modifiers::default(), click_count: 1 });
    draw(cx, window);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let (now, picked) = focus(cx);
    assert_eq!(now, (Some("field".to_string()), Some(0)), "the drag picks nothing and the field keeps the keyboard ({picked})");
}

/// Live sel27-clear-in-dialog s10: an edge picked in a new Fillet and the keyboard out of the dialog, Space empties
/// Entities to fillet, which takes the keyboard back.
#[gpui::test]
fn space_empties_the_active_field_with_the_keyboard_out_of_the_dialog(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "fl-fillet-space", Some(starts["block"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().unwrap().dialog.clone());
    let edge = cx.update(|cx| view.read(cx).display.bodies[0].edge_refs[0].clone());
    dialog.update(cx, |d, cx| d.add_pick(edge, cx));
    // As a click in the graphics leaves it.
    dialog.update(cx, |d, _| d.keyboard_left = true);
    cx.update_window(window, |_, w, cx| { let f = view.read(cx).focus.clone(); w.focus(&f, cx); }).unwrap();
    draw(cx, window);
    let state = |cx: &mut TestAppContext| {
        let s = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
        (cx.update(|cx| dialog.read(cx).active_refs().len()), s["focus"]["kind"].as_str().map(str::to_string))
    };
    assert_eq!(state(cx), (1, Some("none".to_string())), "an edge in, the keyboard out");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("space");
    draw(cx, window);
    assert_eq!(state(cx), (0, Some("field".to_string())), "Space empties the field, which has the keyboard");
}

/// Live fields-helix-end-point-profiles-3 s5: a press on a computed, greyed value (Helix's Computed revolutions) takes
/// the keyboard from the dialog's field; nothing is focused.
#[gpui::test]
fn a_press_on_a_computed_value_leaves_nothing_focused(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "fl-helix-computed", Some(starts["block"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("helix", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().unwrap().dialog.clone());
    dialog.update(cx, |d, cx| d.set_value("endType", noshape_model::params::ParamValue::Enum("END_POINT".into()), cx));
    draw(cx, window);
    let focus = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)["focus"]["kind"].as_str().map(str::to_string)).unwrap();
    assert_eq!(focus(cx).as_deref(), Some("field"), "a selection field has the keyboard");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let at = vcx.debug_bounds("ro-actualRevolutions").expect("Computed revolutions shown").center();
    vcx.simulate_click(at, Modifiers::default());
    draw(cx, window);
    assert_eq!(focus(cx).as_deref(), Some("none"), "nothing after a press on the computed value");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("tab");
    draw(cx, window);
    let on = cx.update_window(window, |_, w, cx| dialog.read(cx).focused_control(w, cx)).unwrap();
    assert_eq!(on.as_deref(), Some("flip:roundUpTurns"), "Tab goes on from the value to the control after it");
}

/// A box leaves the dialog's active field the keyboard, whether it picks nothing (live gd457-extrude-drag s11) or the
/// block's edges (live ev1214-ps-fillet-box-select-left-to-right and -right-to-left s5).
#[gpui::test]
fn a_box_keeps_the_query_fields_keyboard(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "fl-box-keyboard", Some(starts["block"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("fillet", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let focus = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap()["focus"]["kind"].as_str().map(str::to_string);
    let boxed = |cx: &mut TestAppContext, rect: (DVec2, DVec2)| {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let vp = v.viewport.clone();
                v.on_viewport_event(&vp, &ViewportEvent::BoxSelect { ids: Vec::new(), modifiers: Modifiers::default(), crossing: false, rect }, w, cx);
            })
        })
        .unwrap();
        draw(cx, window);
    };
    assert_eq!(focus(cx).as_deref(), Some("field"), "Entities to fillet active at the opening");
    boxed(cx, (DVec2::new(5.0, 5.0), DVec2::new(15.0, 15.0)));
    assert_eq!(focus(cx).as_deref(), Some("field"), "an empty box");
    boxed(cx, (DVec2::new(0.0, 0.0), DVec2::new(2000.0, 2000.0)));
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Fillet dialog").dialog.clone());
    assert_eq!(cx.update(|cx| dialog.read(cx).feature.params.query("entities").len()), 12, "the block's edges");
    assert_eq!(focus(cx).as_deref(), Some("field"), "a box round the block");
}

/// Live lp226-type-then-drag s32: a box that picks nothing leaves a dialog's typed-in field its focus (ours gave it to
/// the dialog's query field, Direction).
#[gpui::test]
fn an_empty_box_leaves_a_number_field_focused(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "lp-empty-box", Some(starts["block"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("linearPattern", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Linear pattern dialog").dialog.clone());
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("instanceCount", w, cx))).unwrap();
    draw(cx, window);
    let label = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap()["focus"]["label"].as_str().map(str::to_string);
    assert_eq!(label(cx).as_deref(), Some("Instance count"));
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            let rect = (DVec2::new(5.0, 5.0), DVec2::new(15.0, 15.0));
            v.on_viewport_event(&vp, &ViewportEvent::BoxSelect { ids: Vec::new(), modifiers: Modifiers::default(), crossing: false, rect }, w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    assert_eq!(label(cx).as_deref(), Some("Instance count"), "the empty box keeps the field's focus");
}

/// Live cp227-drag-past-zero s31: a drag through empty graphics leaves the tabbed-to flip toggle its focus (ours left
/// none at the release).
#[gpui::test]
fn an_empty_drag_leaves_a_tabbed_toggle_focused(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "an_empty_drag_leaves_a_tabbed_toggle_focused", crate::theme::set_dark) {
        return;
    }
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "cp-empty-drag", Some(starts["block"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("circularPattern", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Circular pattern dialog").dialog.clone());
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("instanceCount", w, cx))).unwrap();
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_keystrokes("tab");
    draw(cx, window);
    let focus = |cx: &mut TestAppContext| {
        let s = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
        (s["focus"]["kind"].as_str().map(str::to_string), s["focus"]["label"].as_str().map(str::to_string))
    };
    let tabbed = focus(cx);
    assert_eq!(tabbed.0.as_deref(), Some("field"), "Tab from Instance count: the flip toggle");
    let pointer = super::feel::Pointer::new(cx, window, &view);
    // Live's drag starts 40 px into the graphics, which the new look's dialog covers.
    let right = if noshape_ui::floating() { 300.0 } else { 0.0 };
    let (from, to) = (pointer.window_point(cx, DVec2::new(right + 40.0, 40.0)), pointer.window_point(cx, DVec2::new(right + 57.0, 154.0)));
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_event(MouseMoveEvent { position: from, pressed_button: None, modifiers: Modifiers::default() });
    vcx.simulate_event(MouseDownEvent { button: MouseButton::Left, position: from, modifiers: Modifiers::default(), click_count: 1, first_mouse: false });
    for k in 1..=15 {
        let p = from + (to - from) * (k as f32 / 15.);
        vcx.simulate_event(MouseMoveEvent { position: p, pressed_button: Some(MouseButton::Left), modifiers: Modifiers::default() });
    }
    draw(cx, window);
    assert_eq!(focus(cx), tabbed, "held");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_event(MouseUpEvent { button: MouseButton::Left, position: to, modifiers: Modifiers::default(), click_count: 1 });
    draw(cx, window);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(focus(cx), tabbed, "released: the toggle keeps the focus");
}

/// Live cp227-drag-past-zero s31: a box dragged from the copy down past Part 1 (patterns have no handle) changes
/// nothing and leaves the tabbed-to flip toggle its focus (ours left none at the release).
#[gpui::test]
fn a_pattern_dragged_past_zero_leaves_a_tabbed_toggle_focused(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "cp-past-zero", Some(starts["block"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    let (body, axis) = cx.update(|cx| {
        let b = &view.read(cx).display.bodies[0];
        let on = |p: &[f32; 3]| (f64::from(p[0]) - 0.04).abs() < 1e-6 && (f64::from(p[2]) - 0.01).abs() < 1e-6;
        let edge = b.edge_refs.iter().zip(&b.mesh.edges).find(|(_, pl)| pl.len() > 1 && pl.iter().all(on)).map(|(r, _)| r.clone());
        (Reference::Body(b.id.clone()), edge.expect("the block's top edge at x = 40"))
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("circularPattern", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let dialog = view.update(cx, |v, _| v.edit.as_ref().expect("the Circular pattern dialog").dialog.clone());
    cx.update(|cx| dialog.update(cx, |d, cx| { d.add_pick(body.clone(), cx); }));
    cx.update(|cx| dialog.update(cx, |d, _| d.user_focus_query("axis")));
    cx.update(|cx| dialog.update(cx, |d, cx| { d.add_pick(axis.clone(), cx); }));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    for (path, keys) in [("angle", "9 0 tab"), ("instanceCount", "2 tab")] {
        cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected(path, w, cx))).unwrap();
        draw(cx, window);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes(keys);
        draw(cx, window);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    }
    draw(cx, window);
    let focus = |cx: &mut TestAppContext| {
        let s = cx.update_window(window, |_, w, cx| view.read(cx).ui_state(w, cx)).unwrap();
        (s["focus"]["kind"].as_str().map(str::to_string), s["focus"]["label"].as_str().map(str::to_string))
    };
    let tabbed = focus(cx);
    assert_eq!(tabbed, (Some("field".into()), None), "Tab from Instance count: the flip toggle");
    let at = |cx: &mut TestAppContext, mm: [f64; 3]| {
        let p = cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::from(mm) * 1e-3).expect("on screen"));
        super::feel::Pointer::new(cx, window, &view).window_point(cx, p)
    };
    let (from, to) = (at(cx, [35.0, 15.0, 30.0]), at(cx, [29.39, 15.0, -7.68]));
    let angle = |cx: &mut TestAppContext| cx.update(|cx| format!("{:?}", dialog.read(cx).feature.params));
    let before = angle(cx);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_event(MouseMoveEvent { position: from, pressed_button: None, modifiers: Modifiers::default() });
    vcx.simulate_event(MouseDownEvent { button: MouseButton::Left, position: from, modifiers: Modifiers::default(), click_count: 1, first_mouse: false });
    for k in 1..=15 {
        let p = from + (to - from) * (k as f32 / 15.);
        vcx.simulate_event(MouseMoveEvent { position: p, pressed_button: Some(MouseButton::Left), modifiers: Modifiers::default() });
    }
    draw(cx, window);
    assert_eq!(focus(cx), tabbed, "held");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_event(MouseUpEvent { button: MouseButton::Left, position: to, modifiers: Modifiers::default(), click_count: 1 });
    draw(cx, window);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    assert_eq!(angle(cx), before, "no drag from the copy changes anything (live cp227)");
    assert_eq!(focus(cx), tabbed, "released: the toggle keeps the focus");
}

/// Live docs-import-feel-1118: Derived opens without its Select Part Studio panel (that opens on a click on the field), so
/// the first Esc cancels the dialog (ours had focused the field's undrawn input: Esc reached nothing).
#[gpui::test]
fn an_esc_cancels_a_fresh_derived_dialog(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "derived-esc", Some(starts["block"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("importDerived", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    assert!(cx.update(|cx| view.read(cx).edit.is_some()), "the Derived dialog open");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
    draw(cx, window);
    assert!(cx.update(|cx| view.read(cx).edit.is_none()), "the first Esc closed the dialog");
}

/// Live2 chips-expr-1118: "#" opens the variable list on the next frame. A bare "#" changes no value, so the dialog
/// itself asks for the frame (ours waited ~0.7 s for the caret's blink, qa FEEL-HASH-LIST-DELAY).
#[gpui::test]
fn a_bare_hash_asks_for_the_frame_that_shows_the_list(cx: &mut TestAppContext) {
    let (window, _view, dialog) = edit_extrude(cx, "fl-hash-frame");
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("depth", w, cx))).unwrap();
    draw(cx, window);
    let notified = std::rc::Rc::new(std::cell::Cell::new(0));
    let n = notified.clone();
    let _watch = cx.update(|cx| cx.observe(&dialog, move |_, _| n.set(n.get() + 1)));
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("#");
    cx.run_until_parked();
    let listed = cx.update(|cx| dialog.read(cx).ui_list().is_some());
    assert_eq!((listed, notified.get() > 0), (true, true), "(list open, the dialog asked for a frame) after '#'");
}

/// Live hd569-restore s13: a tapped Hole's Depth typed (25 mm, no Enter yet) leaves Tap clearance as it reads (12.5);
/// Enter moves it (22.5).
#[gpui::test]
fn a_typed_depth_moves_the_tap_clearance_only_on_enter(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "fields-hole-tapped", Some(starts["hole-sketch"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    // Live's account remembered a Drilled 6 hole, Blind 17 mm, tapped 7 mm.
    cx.update(|cx| view.update(cx, |v, _| {
        use noshape_model::ParamValue;
        let len = |t: &str| ParamValue::Expr(noshape_units::ExprValue::new(t));
        let plain = std::collections::BTreeMap::from([
            ("unitsSystem".to_string(), ParamValue::Enum("METRIC".into())),
            ("isoHoleTableEx".to_string(), ParamValue::Lookup(vec!["Drilled".into(), "6".into()])),
            ("endStyleV2".to_string(), ParamValue::Enum("BLIND".into())),
        ]);
        let lengths = std::collections::BTreeMap::from([
            ("holeDiameterV3".to_string(), len("6 mm")),
            ("holeDepthV3".to_string(), len("17 mm")),
            ("tapDrillDiameterV3".to_string(), len("4.2 mm")),
            ("tappedDepthV3".to_string(), len("7 mm")),
        ]);
        v.ui.remembered.insert("hole".into(), std::collections::BTreeMap::from([(String::new(), plain), ("length:Millimeter".to_string(), lengths)]));
    }));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("hole", w, cx))).unwrap();
    draw(cx, window);
    let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the Hole dialog").dialog.clone());
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update(|cx| dialog.update(cx, |d, cx| d.set_lookup("isoHoleTableEx", vec!["Tapped".into()], cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let clearance = |cx: &mut TestAppContext| cx.update(|cx| dialog.read(cx).field_text("tapClearance", cx));
    let tapped = clearance(cx);
    type_in(cx, window, &dialog, "holeDepthV3", "25 mm", &[]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let typed = clearance(cx);
    keys(cx, window, &["enter"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!((tapped.as_deref(), typed.as_deref(), clearance(cx).as_deref()), (Some("12.5"), Some("12.5"), Some("22.5")), "Tap clearance: tapped, 25 mm typed, after Enter");
    // Focused, every digit std wrote (live hole-tapped-blind-ok s12).
    cx.update_window(window, |_, w, cx| dialog.update(cx, |d, cx| d.focus_field_selected("tapClearance", w, cx))).unwrap();
    draw(cx, window);
    let full = cx.update(|cx| dialog.read(cx).feature.params.expr("tapClearance").map(|e| e.text.clone()));
    assert_eq!(clearance(cx), full, "Tap clearance focused");
}

/// Live 1987 (lead 12-14, the ev1213/ev1214 Hole seeds: live's account opened every new Hole as its last one, M5x0.80
/// tapped, Diameter 4.2 mm): a committed tapped Hole's settings open the next new Hole with the same rows and values,
/// the rows its table brings (Thread class, Tapped depth) as well.
#[gpui::test]
fn a_committed_tapped_hole_opens_the_next_hole_as_it_was(cx: &mut TestAppContext) {
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "fields-hole-remembered", Some(starts["hole-sketch"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
    let open = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("hole", w, cx))).unwrap();
        draw(cx, window);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        cx.update(|cx| view.read(cx).edit.as_ref().expect("the Hole dialog").dialog.clone())
    };
    let rows = |cx: &mut TestAppContext, dialog: &Entity<crate::feature_dialog::FeatureDialog>| {
        draw(cx, window);
        cx.update_window(window, |_, w, cx| {
            let state = dialog.read(cx).ui_state(w, cx);
            state["fields"].as_array().into_iter().flatten().map(|f| format!("{} {} {} {}", f["label"], f["kind"], f["text"], f["checked"])).collect::<Vec<_>>()
        })
        .unwrap()
    };
    let first = open(cx);
    cx.update(|cx| first.update(cx, |d, cx| d.set_value("unitsSystem", noshape_model::ParamValue::Enum("METRIC".into()), cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update(|cx| first.update(cx, |d, cx| d.set_lookup("isoHoleTableEx", vec!["Tapped".into(), "Straight tap".into(), "M5".into()], cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let made = rows(cx, &first);
    let units = cx.update(|cx| view.read(cx).doc.read(cx).session.doc.settings.units);
    let feature = cx.update(|cx| first.read(cx).feature.clone());
    cx.update(|cx| view.update(cx, |v, _| v.remember_values(&feature, &units)));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).edit.is_none());
    let next = open(cx);
    let reopened = rows(cx, &next);
    assert!(made.iter().any(|r| r.contains("\"M5\"")) && made.iter().any(|r| r.contains("\"4.2 mm\"")), "the M5 tapped Hole's rows: {made:?}");
    assert_eq!(reopened, made, "the next new Hole opens as the committed one");
}

/// The names a number field offers lie over the dialog's next rows.
#[gpui::test]
fn a_fields_list_of_names_keeps_the_pointer(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "a_fields_list_of_names_keeps_the_pointer", crate::theme::set_dark) {
        return;
    }
    let (window, _view, dialog) = edit_extrude(cx, "fl-names-over-rows");
    type_in(cx, window, &dialog, "depth", "#", &[]);
    draw(cx, window);
    noshape_ui_test_support::assert_keeps_the_pointer(&mut gpui_kit::VisualTestContext::from_window(window, cx), "var-complete");
}
