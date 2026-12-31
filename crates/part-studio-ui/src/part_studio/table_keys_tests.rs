//! The keyboard on a selected cell of the tables at the right (live2's hm1231-ps-narrowvar and -narrowcfg): ← and →
//! go round in the row, Tab and Shift+Tab go on to the next and the last cell, from row to row.

use super::*;
use crate::part_studio::config_panel::RightPanel;
use gpui_kit::App;
use noshape_model::configuration::{ConfigInputKind, SUPPRESSED_PARAM};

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
        let Some((key, false)) = v.ui.pvar_cell.as_ref().filter(|_| v.panel_row_focus.is_focused(window)) else { return "none".into() };
        let row = rows.iter().find(|r| key.ends_with(&r.feature.to_string())).expect("the cell's row");
        format!("{} {}", row.name, key.trim_start_matches("pvar-").split('-').next().unwrap())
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
    // The selected cell stays a cell one types in.
    walk(cx, &studio, &[("left", "gap shown"), ("left", "gap kind"), ("left", "gap name")], read);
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
        let Some((key, _)) = v.ui.cfg_framed.as_ref().filter(|(_, f)| f.is_focused(window)) else { return "none".into() };
        let row = options.iter().position(|o| key.ends_with(&format!("-{}", o.id))).expect("the cell's row");
        let column = ["cp-1-", "cp-0-"].iter().position(|c| key.starts_with(c)).map_or("name", |c| ["value", "on"][c]);
        format!("{row} {column}")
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
        ("escape", "none"),
    ];
    walk(cx, &studio, &steps, read);
}
