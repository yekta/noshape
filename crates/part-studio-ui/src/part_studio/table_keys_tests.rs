//! The keyboard on a selected cell of the tables at the right (live2's hm1231-ps-varkeys1..3, -cfgkeys, -cfgkeys2): the
//! arrows go round in the row and the column, Tab and Shift+Tab from cell to cell, Enter and Space edit, Escape keeps the
//! cell.

use super::*;
use crate::part_studio::config_panel::RightPanel;
use gpui_kit::App;
use noshape_model::configuration::{ConfigInputKind, SUPPRESSED_PARAM};
use noshape_model::params::ParamValue;

type Studio = (AnyWindowHandle, Entity<PartStudioView>);

/// The keys, each after a frame, and the cell selected after each (`read`).
fn walk(cx: &mut TestAppContext, studio: &Studio, steps: &[(&str, &str)], read: fn(&PartStudioView, &Window, &App) -> String) {
    for (n, (key, cell)) in steps.iter().enumerate() {
        keys(cx, studio.0, &[key]);
        draw(cx, studio.0);
        let now = cx.update_window(studio.0, |_, window, cx| read(studio.1.read(cx), window, cx)).unwrap();
        assert_eq!(now, *cell, "after {key}, step {n}");
    }
}

/// The text of `cell`'s edit, which has the keyboard.
fn edited(v: &PartStudioView, cell: &str, window: &Window, cx: &App) -> String {
    let (st, _) = &v.panel_inputs[cell];
    assert!(st.read(cx).focus_handle(cx).is_focused(window), "the edit of {cell} has the keyboard");
    st.read(cx).value().to_string()
}

fn new_row_has_keys(v: &PartStudioView, start: &str, window: &Window, cx: &App) -> bool {
    v.panel_inputs.iter().any(|(k, (st, _))| k.starts_with(start) && st.read(cx).focus_handle(cx).is_focused(window))
}

#[gpui::test]
fn arrows_and_tab_go_through_the_variable_tables_cells(cx: &mut TestAppContext) {
    let studio = studio_with_variables(cx, "variable-keys", &[("width", "30 mm"), ("gap", "2 mm")]);
    let (window, view) = studio.clone();
    let width = cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let ids: Vec<_> = v.studio(cx).map(noshape_model::variable_table::rows).unwrap_or_default().into_iter().map(|r| r.feature).collect();
            let units = v.doc.read(cx).session.doc.settings.units;
            v.edit_variables("Edit variable", cx, |ps| noshape_model::variable_table::set_kind(ps, ids[1], "MEASURED", &units));
            v.right_panel = Some(RightPanel::Variables);
            v.ui.pvar_cell = Some((format!("pvar-name-{}", ids[0]), false));
            w.focus(&v.panel_row_focus, cx);
            cx.notify();
            ids[0]
        })
    });
    assert!(width.is_ok());
    draw(cx, window);
    fn read(v: &PartStudioView, window: &Window, cx: &App) -> String {
        if new_row_has_keys(v, "pvar-new-", window, cx) {
            return "new".into();
        }
        let rows = v.variable_rows(cx);
        let Some((key, edits)) = v.ui.pvar_cell.as_ref().filter(|(_, edits)| *edits || v.panel_row_focus.is_focused(window)) else { return "none".into() };
        let row = rows.iter().find(|r| key.ends_with(&r.feature.to_string())).expect("the cell's row");
        let cell = format!("{} {}", row.name, key.trim_start_matches("pvar-").split('-').next().unwrap());
        if *edits { format!("{cell} '{}'", edited(v, key, window, cx)) } else { cell }
    }
    let steps = [
        ("left", "width desc"),
        ("right", "width name"),
        ("right", "width kind"),
        ("tab", "width value"),
        ("tab", "width desc"),
        ("tab", "gap name"),
        ("shift-tab", "width desc"),
        ("tab", "gap name"),
        ("left", "gap desc"),
        // A value that isn't typed here has its place in the row too.
        ("left", "gap shown"),
        ("tab", "gap desc"),
        ("tab", "new"),
        ("shift-tab", "gap desc"),
    ];
    walk(cx, &studio, &steps, read);
    let steps = [
        ("left", "gap shown"),
        ("left", "gap kind"),
        ("left", "gap name"),
        // The empty row is left out.
        ("down", "width name"),
        ("up", "gap name"),
        ("up", "width name"),
        ("enter", "width name 'width'"),
        ("enter", "gap name"),
        ("enter", "gap name 'gap'"),
        ("enter", "gap name"),
        ("up", "width name"),
        ("tab", "width kind"),
        ("tab", "width value"),
        ("space", "width value '30 mm'"),
        ("escape", "width value"),
        ("escape", "width value"),
        ("backspace", "width value ''"),
        ("escape", "width value"),
        ("delete", "width value"),
        ("enter", "width value '30 mm'"),
        ("shift-tab", "width kind"),
        ("tab", "width value"),
        ("4", "width value '4'"),
        ("5", "width value '45'"),
        ("tab", "width desc"),
        ("shift-tab", "width value"),
    ];
    walk(cx, &studio, &steps, read);
    let value = cx.update(|cx| view.read(cx).variable_rows(cx)[0].value.clone());
    assert!(value.starts_with("45"), "Tab keeps what was typed: {value}");
    walk(cx, &studio, &[("7", "width value '7'"), ("escape", "width value")], read);
    assert_eq!(cx.update(|cx| view.read(cx).variable_rows(cx)[0].value.clone()), value, "Escape doesn't");
    // The selected cell stays a cell one types in.
    walk(cx, &studio, &[("left", "width kind"), ("left", "width name")], read);
    keys(cx, window, &["x"]);
    draw(cx, window);
    assert!(cx.update(|cx| view.read(cx).ui.pvar_cell.as_ref().is_some_and(|(k, editing)| *editing && k.starts_with("pvar-name-"))));
}

#[gpui::test]
fn arrows_and_tab_go_through_a_configuration_tables_cells(cx: &mut TestAppContext) {
    let studio = studio_with_variables(cx, "option-keys", &[("width", "30 mm")]);
    let (window, view) = studio.clone();
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let id = v.studio(cx).and_then(|s| s.features.iter().find(|f| f.type_id == "assignVariable")).map(|f| f.id).expect("the variable");
            v.edit_config("Configure", cx, |ps| {
                let input = noshape_ops::config::add_input(ps, "List");
                noshape_ops::config::add_option(ps, &input, "A".into());
                // Its column stands behind the value's, though it was configured first.
                noshape_ops::config::configure_parameter(ps, id, SUPPRESSED_PARAM, &input);
                noshape_ops::config::configure_parameter(ps, id, "lengthValue", &input);
            });
            v.right_panel = Some(RightPanel::Configurations);
            let input = v.studio(cx).and_then(|s| s.configuration.inputs.first()).expect("the list").clone();
            let ConfigInputKind::List { options, .. } = &input.kind else { panic!("a list") };
            let f = cx.focus_handle();
            w.focus(&f, cx);
            v.ui.cfg_framed = Some((format!("opt-{}-{}", input.id, options[0].id), f));
            cx.notify();
        })
    })
    .unwrap();
    draw(cx, window);
    fn read(v: &PartStudioView, window: &Window, cx: &App) -> String {
        if new_row_has_keys(v, "opt-new-", window, cx) {
            return "new".into();
        }
        let input = v.studio(cx).and_then(|s| s.configuration.inputs.first()).expect("the list");
        let ConfigInputKind::List { options, .. } = &input.kind else { panic!("a list") };
        let framed = v.ui.cfg_framed.as_ref().filter(|(_, f)| f.is_focused(window)).map(|(k, _)| k);
        let Some(key) = v.ui.cfg_editing.as_ref().or(framed) else { return "none".into() };
        let row = options.iter().position(|o| key.ends_with(&format!("-{}", o.id))).expect("the cell's row");
        let column = ["cp-1-", "cp-0-"].iter().position(|c| key.starts_with(c)).map_or("name", |c| ["value", "on"][c]);
        if v.ui.cfg_editing.is_some() { format!("{row} {column} '{}'", edited(v, key, window, cx)) } else { format!("{row} {column}") }
    }
    let steps = [
        ("left", "0 on"),
        ("right", "0 name"),
        ("tab", "0 value"),
        ("tab", "0 on"),
        ("down", "1 on"),
        ("up", "0 on"),
        ("tab", "1 name"),
        ("shift-tab", "0 on"),
        ("tab", "1 name"),
        ("tab", "1 value"),
        ("tab", "1 on"),
        ("tab", "new"),
        ("tab", "0 name"),
        ("shift-tab", "new"),
        ("shift-tab", "1 on"),
        ("escape", "1 on"),
    ];
    walk(cx, &studio, &steps, read);
    let boxes = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let studio = view.read(cx).studio(cx).expect("the studio");
            let ConfigInputKind::List { options, .. } = &studio.configuration.inputs[0].kind else { panic!("a list") };
            let values = &studio.configuration.configured[0].values;
            options.iter().map(|o| matches!(values.get(&o.id), Some(ParamValue::Bool(true)))).collect::<Vec<_>>()
        })
    };
    let before = boxes(cx);
    for (key, switched) in [("space", true), ("enter", false)] {
        walk(cx, &studio, &[(key, "1 on")], read);
        assert_eq!(boxes(cx), [before[0], before[1] ^ switched], "{key} switches the selected box");
    }
    let steps = [
        ("shift-tab", "1 value"),
        ("enter", "1 value '30 mm'"),
        ("escape", "1 value"),
        ("up", "0 value"),
        ("up", "1 value"),
        ("down", "0 value"),
        ("space", "0 value '30 mm'"),
        ("enter", "1 value"),
        ("backspace", "1 value ''"),
        ("escape", "1 value"),
        ("delete", "1 value"),
        ("enter", "1 value '30 mm'"),
        ("tab", "1 on"),
        ("shift-tab", "1 value"),
        ("enter", "1 value '30 mm'"),
        ("shift-tab", "1 name"),
        ("space", "1 name 'A'"),
        ("escape", "1 name"),
        ("down", "new"),
    ];
    walk(cx, &studio, &steps, read);
}

/// Live hm1231-ps-cfgkeys-check3: a Checkbox's own state is a stop too, and Tab goes from the last cell to the first.
#[gpui::test]
fn arrows_and_tab_go_through_a_checkbox_tables_cells(cx: &mut TestAppContext) {
    const TEST: &str = "arrows_and_tab_go_through_a_checkbox_tables_cells";
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), TEST, crate::theme::set_dark) {
        return;
    }
    let studio = studio_with_variables(cx, "checkbox-keys", &[("width", "30 mm")]);
    let (window, view) = studio.clone();
    let input = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let id = v.studio(cx).and_then(|s| s.features.iter().find(|f| f.type_id == "assignVariable")).map(|f| f.id).expect("the variable");
            v.edit_config("Configure", cx, |ps| {
                let input = noshape_ops::config::add_input(ps, "Checkbox");
                noshape_ops::config::configure_parameter(ps, id, SUPPRESSED_PARAM, &input);
            });
            v.right_panel = Some(RightPanel::Configurations);
            cx.notify();
            v.studio(cx).expect("the studio").configuration.inputs[0].id.clone()
        })
    });
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let row = vcx.debug_bounds(Box::leak(format!("cfg-row {input} false").into_boxed_str())).expect("the row of false");
    vcx.simulate_click(row.origin + gpui_kit::point(px(60.), px(12.)), Default::default());
    fn read(v: &PartStudioView, window: &Window, cx: &App) -> String {
        assert_eq!(v.ui.cfg_editing, None, "nothing is typed in this table");
        let Some((key, _)) = v.ui.cfg_framed.as_ref().filter(|(_, f)| f.is_focused(window)) else { return "none".into() };
        let on = &v.studio(cx).expect("the studio").configuration.configured[0].values;
        let ticked = ["false", "true"].map(|row| if matches!(on.get(row), Some(ParamValue::Bool(true))) { 'x' } else { '-' });
        let column = if key.starts_with("cp-0-") { "on" } else { "value" };
        format!("{} {column} {}{}", key.rsplit('-').next().expect("a row"), ticked[0], ticked[1])
    }
    let first = cx.update_window(window, |_, window, cx| read(view.read(cx), window, cx)).unwrap();
    let (start, was) = first.rsplit_once(' ').expect("a selected cell");
    assert_eq!(start, "false value", "a click selects the row's own state");
    let was: Vec<char> = was.chars().collect();
    let other = if was[0] == 'x' { '-' } else { 'x' };
    for (key, cell, switched) in [
        // Space and Enter go to the row below and stay on the last (hm1231-ps-cfgkeys4).
        ("space", "true value", false),
        ("space", "true value", false),
        ("enter", "true value", false),
        ("up", "false value", false),
        ("enter", "true value", false),
        ("7", "true value", false),
        ("backspace", "true value", false),
        ("up", "false value", false),
        ("7", "false value", false),
        ("backspace", "false value", false),
        ("right", "false on", false),
        ("right", "false value", false),
        ("left", "false on", false),
        ("down", "true on", false),
        ("down", "false on", false),
        ("up", "true on", false),
        ("tab", "false value", false),
        ("shift-tab", "true on", false),
        ("shift-tab", "true value", false),
        ("shift-tab", "false on", false),
        ("space", "false on", true),
        ("enter", "false on", false),
        ("enter", "false on", true),
        ("tab", "true value", true),
    ] {
        walk(cx, &studio, &[(key, &format!("{cell} {}{}", if switched { other } else { was[0] }, was[1]))], read);
    }
    // A click beside the box only selects its cell, also the second one; on the box it switches as well (live
    // hm1231-cfg-besidebox-ps, -ps2).
    let now = |cx: &mut TestAppContext| cx.update_window(window, |_, window, cx| read(view.read(cx), window, cx)).unwrap();
    let click = |cx: &mut TestAppContext, at| {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Default::default());
        draw(cx, window);
    };
    let ticks = now(cx).rsplit_once(' ').expect("a selected cell").1.to_string();
    for row in ["false", "true"] {
        let bounds = |name: String| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(Box::leak(name.clone().into_boxed_str())).unwrap_or_else(|| panic!("{name} is drawn"));
        let (cell, tick) = (bounds(format!("cpv-cell-0-{row}")), bounds(format!("cpv-0-{row}")));
        let beside = [tick.left() - px(6.), tick.right() + px(6.)].into_iter().filter(|x| *x > cell.left() && *x < cell.right());
        let beside: Vec<_> = beside.map(|x| gpui_kit::point(x, cell.center().y)).collect();
        assert!(!beside.is_empty(), "the cell is wider than its box");
        for at in beside {
            for _ in 0..2 {
                click(cx, at);
                assert_eq!(now(cx), format!("{row} on {ticks}"), "a click beside the box of {row}");
            }
        }
        click(cx, tick.center());
        let switched: String = ticks.chars().zip(["false", "true"]).map(|(t, r)| if r != row { t } else if t == 'x' { '-' } else { 'x' }).collect();
        assert_eq!(now(cx), format!("{row} on {switched}"), "a click on the box of {row}");
        click(cx, tick.center());
        assert_eq!(now(cx), format!("{row} on {ticks}"), "and back");
    }
}
