//! Every pixel of a form is one row's: the space between two rows goes to the nearer one (docs/DESIGN.md "No dead space
//! between neighbours").

use super::*;
use gpui_kit::{MouseButton, Pixels, VisualTestContext, point};
use noshape_ui_test_support::rows::{Row, down};

fn both_looks(test: &str) -> bool {
    noshape_ui_test_support::run_in_both_looks(module_path!(), test, crate::theme::set_dark)
}

const KINDS: [&str; 7] = ["Checkbox", "Checkbox", "List", "Variable", "Checkbox", "List", "Text"];

/// A Configurations box with a row of every kind, and its rows as the pointer meets them going down at the switches'
/// (Classic: the boxes') place.
fn configurations(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<PartStudioView>, Vec<String>, Vec<Row>, Pixels) {
    let (window, view, _, _) = block_part(cx, name);
    let ids = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let mut ids = Vec::new();
            v.edit_config("Configure", cx, |ps| {
                for (kind, name) in KINDS.iter().zip(["Feet", "Wide", "Size", "High", "Lids", "Wood", "Text"]) {
                    ids.push(match *kind {
                        "Checkbox" => noshape_ops::config::add_checkbox_input(ps, name, false),
                        "Variable" => noshape_ops::config::add_variable_input(ps, name, "LENGTH", "25 mm", None),
                        "Text" => noshape_ops::config::add_named_input(&mut ps.configuration.inputs, name, noshape_model::configuration::ConfigInputKind::Text { default: "abc".into() }),
                        _ => {
                            let id = noshape_ops::config::add_input(ps, "List");
                            noshape_ops::config::rename_input(ps, &id, name.into());
                            id
                        }
                    });
                }
            });
            v.ui.cfg_box.height = Some(400.);
            ids
        })
    });
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    draw(cx, window);
    draw(cx, window);
    let mut vcx = VisualTestContext::from_window(window, cx);
    let mut at = |name: String| vcx.debug_bounds(Box::leak(name.clone().into_boxed_str())).unwrap_or_else(|| panic!("{name} drawn"));
    let (top, switch, end) = (at("cfgbox-title".into()).bottom(), at(format!("cfgbox-cb-{}", ids[0])), at(format!("cfgbox-field-{}", ids[6])).bottom());
    let x = if noshape_ui::floating() { switch.right() - px(20.) } else { switch.center().x };
    let (rows, faults) = down(&mut vcx, x, switch.top().max(top), end);
    assert!(faults.is_empty(), "dead or shared places: {faults:?} in {rows:?}");
    assert_eq!(rows.len(), KINDS.len(), "{rows:?}");
    (window, view, ids, rows, x)
}

/// What a press on a row does: a switch turns over, a dropdown opens, a field takes the keyboard.
fn answer(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>, kind: &str, id: &str) -> bool {
    cx.update_window(window, |_, w, cx| {
        let v = view.read(cx);
        match kind {
            "Checkbox" => v.config_values.0.get(id).is_some_and(|on| on == "true"),
            "List" => v.ui.cfg_selects.get(id).is_some_and(|(list, _)| list.read(cx).is_open()),
            _ => v.ui.cfg_fields.state(id, cx).is_some_and(|field| field.read(cx).focus_handle(cx).is_focused(w)),
        }
    })
    .unwrap()
}

/// User 01-02: between the toggles of the Configurations panel, and between them and the dropdowns and fields, a click did
/// nothing. Every pixel there is the nearer row's, which answers as on its own place.
#[gpui::test]
fn a_click_between_two_rows_of_the_configurations_box_is_the_nearer_ones(cx: &mut TestAppContext) {
    if !both_looks("a_click_between_two_rows_of_the_configurations_box_is_the_nearer_ones") {
        return;
    }
    let (window, view, ids, rows, x) = configurations(cx, "row-space-clicks");
    // Classic's dropdowns reach past their rows' ends, to the panel's side: one row answers there too.
    let side = rows.iter().map(|row| row.place.right()).fold(px(0.), |a, b| a.max(b)) - px(1.);
    let (_, mut faults) = down(&mut VisualTestContext::from_window(window, cx), side, rows[0].first, rows[6].last);
    faults.retain(|fault| !fault.starts_with("0 "));
    assert!(faults.is_empty(), "at the panel's side, {side:?}: {faults:?}");
    for ((kind, id), row) in KINDS.iter().zip(&ids).zip(&rows) {
        for y in [row.first, row.last] {
            let before = answer(cx, window, &view, kind, id);
            VisualTestContext::from_window(window, cx).simulate_click(point(x, y), Modifiers::default());
            draw(cx, window);
            assert_ne!(answer(cx, window, &view, kind, id), before, "a click at {y:?} on the {kind} at {:?}", row.place);
            // Closes the list, leaves the field.
            cx.update_window(window, |_, w, cx| {
                if let Some(list) = view.read(cx).ui.cfg_selects.get(id).map(|(list, _)| list.clone()) {
                    list.update(cx, |list, cx| list.close(w, cx));
                }
                w.blur(cx);
            })
            .unwrap();
            draw(cx, window);
        }
    }
}

/// A row is its name too: a click on it does what one in the row's field does, to the text in it as well.
#[gpui::test]
fn a_click_on_a_rows_name_is_one_on_its_control(cx: &mut TestAppContext) {
    if !both_looks("a_click_on_a_rows_name_is_one_on_its_control") {
        return;
    }
    let (window, view, ids, rows, x) = configurations(cx, "row-space-names");
    for ((kind, id), row) in KINDS.iter().zip(&ids).zip(&rows) {
        let name: &'static str = Box::leak(format!("cfgbox-label-{id}").into_boxed_str());
        let name = VisualTestContext::from_window(window, cx).debug_bounds(name).expect("the row's name").center();
        let mut after = Vec::new();
        for place in [point(x, row.place.center().y), name] {
            let before = answer(cx, window, &view, kind, id);
            VisualTestContext::from_window(window, cx).simulate_click(place, Modifiers::default());
            draw(cx, window);
            let took = cx.update_window(window, |_, w, _| w.row_controls_at(place)).unwrap();
            assert_ne!(answer(cx, window, &view, kind, id), before, "a click at {place:?} on the {kind} at {:?}, taken by {took:?}", row.place);
            after.push(cx.update(|cx| view.read(cx).ui.cfg_fields.state(id, cx).map(|field| field.read(cx).selected_range().len())));
            cx.update_window(window, |_, w, cx| {
                if let Some(list) = view.read(cx).ui.cfg_selects.get(id).map(|(list, _)| list.clone()) {
                    list.update(cx, |list, cx| list.close(w, cx));
                }
                w.blur(cx);
            })
            .unwrap();
            draw(cx, window);
        }
        assert_eq!(after[0], after[1], "what is selected in the {kind} by a click in it and on its name");
    }
}

/// The space shows what it does: over it the row looks as with the pointer on it, with the same pointer.
#[gpui::test]
fn the_space_around_a_row_looks_pointed_at_as_the_row(cx: &mut TestAppContext) {
    if !both_looks("the_space_around_a_row_looks_pointed_at_as_the_row") {
        return;
    }
    let (window, _, _, rows, x) = configurations(cx, "row-space-hover");
    cx.update(|cx| cx.set_reduce_motion(true));
    let mut shown = |y: Pixels| {
        VisualTestContext::from_window(window, cx).simulate_mouse_move(point(x, y), None, Modifiers::default());
        draw(cx, window);
        let mut vcx = VisualTestContext::from_window(window, cx);
        (vcx.update(|w, _| w.hovered_cursor_style()), vcx.filled_shapes())
    };
    for row in &rows {
        let on = shown(row.place.center().y);
        assert!(shown(row.first) == on, "over {row:?}, above it");
        assert!(shown(row.last) == on, "over {row:?}, below it");
    }
}

/// A press in the space around a field with the keyboard that becomes a drag does what a click there does: it places the
/// caret and selects nothing.
#[gpui::test]
fn a_drag_from_the_space_around_a_field_is_a_click(cx: &mut TestAppContext) {
    if !both_looks("a_drag_from_the_space_around_a_field_is_a_click") {
        return;
    }
    let (window, view, ids, rows, x) = configurations(cx, "row-space-drag");
    for i in [3, 6] {
        let (row, id) = (rows[i], &ids[i]);
        let mut selected = |y: Pixels, drag: &[f32]| {
            let mut vcx = VisualTestContext::from_window(window, cx);
            // The first press selects the whole text: only in a field with the keyboard does a drag select.
            vcx.simulate_click(row.place.center(), Modifiers::default());
            draw(cx, window);
            let mut vcx = VisualTestContext::from_window(window, cx);
            vcx.simulate_mouse_down(point(x, y), MouseButton::Left, Modifiers::default());
            for left in drag {
                vcx.simulate_mouse_move(point(x + px(*left), y), Some(MouseButton::Left), Modifiers::default());
            }
            vcx.simulate_mouse_up(point(x + px(drag.last().copied().unwrap_or(0.)), y), MouseButton::Left, Modifiers::default());
            draw(cx, window);
            assert!(answer(cx, window, &view, KINDS[i], id), "the field has the keyboard");
            let range = cx.update(|cx| view.read(cx).ui.cfg_fields.state(id, cx).unwrap().read(cx).selected_range());
            cx.update_window(window, |_, w, cx| w.blur(cx)).unwrap();
            draw(cx, window);
            range
        };
        // Over the text: to its start from a caret in it or behind it, else to its end.
        let caret = selected(row.place.center().y, &[]);
        let end = if caret.start > 0 { row.place.left() + px(2.) } else { row.place.right() - px(2.) };
        let over = [f32::from(end - x) / 2., f32::from(end - x)];
        let inside = selected(row.place.center().y, &over);
        assert!(!inside.is_empty(), "a drag in {KINDS:?} {i} itself selects: {inside:?}");
        let around: Vec<Pixels> = [row.first, row.last].into_iter().filter(|y| *y < row.place.top() || *y > row.place.bottom()).collect();
        assert!(!around.is_empty(), "no space around {row:?}");
        for y in around {
            let (click, drag) = (selected(y, &[]), selected(y, &over));
            assert!(click.is_empty() && drag == click, "from {y:?}, {KINDS:?} {i}: {drag:?}, a click {click:?}");
        }
    }
}

/// A half-typed value is kept by a click in the space beside its field, as by one on the next row itself.
#[gpui::test]
fn a_click_in_the_space_beside_a_field_keeps_what_is_typed(cx: &mut TestAppContext) {
    if !both_looks("a_click_in_the_space_beside_a_field_keeps_what_is_typed") {
        return;
    }
    let (window, view, ids, rows, x) = configurations(cx, "row-space-typed");
    let (field, switch) = (3, 4);
    for (typed, y) in [("31", rows[switch].place.center().y), ("32", rows[switch].first)] {
        let mut vcx = VisualTestContext::from_window(window, cx);
        vcx.simulate_click(rows[field].place.center(), Modifiers::default());
        vcx.simulate_keystrokes("secondary-a");
        vcx.simulate_input(typed);
        draw(cx, window);
        let on = answer(cx, window, &view, "Checkbox", &ids[switch]);
        VisualTestContext::from_window(window, cx).simulate_click(point(x, y), Modifiers::default());
        draw(cx, window);
        let kept = cx.update(|cx| view.read(cx).config_values.0.get(&ids[field]).cloned()).unwrap_or_default();
        assert!(kept.contains(typed), "{typed} typed, then a click at {y:?}: {kept:?}");
        assert_ne!(answer(cx, window, &view, "Checkbox", &ids[switch]), on, "a click at {y:?} is the switch's too");
    }
}

/// The press that closes an open list does no more than that in the space around the list's neighbours, and its own.
#[gpui::test]
fn a_press_beside_an_open_list_only_closes_it(cx: &mut TestAppContext) {
    if !both_looks("a_press_beside_an_open_list_only_closes_it") {
        return;
    }
    let (window, view, ids, rows, x) = configurations(cx, "row-space-open");
    let list = 2;
    let (above, own) = (rows[list - 1], rows[list]);
    for y in [above.last, own.first].into_iter().filter(|y| *y > above.place.bottom() && *y < own.place.top()) {
        VisualTestContext::from_window(window, cx).simulate_click(own.place.center(), Modifiers::default());
        draw(cx, window);
        assert!(answer(cx, window, &view, "List", &ids[list]), "the list is open");
        VisualTestContext::from_window(window, cx).simulate_click(point(x, y), Modifiers::default());
        draw(cx, window);
        assert!(!answer(cx, window, &view, "List", &ids[list]), "a click at {y:?} closes the list");
        assert!(!answer(cx, window, &view, "Checkbox", &ids[list - 1]), "a click at {y:?} leaves the switch over it");
    }
}

/// The rows under an open list lie behind it: none of them is pointed at there, and a click is the list's.
#[gpui::test]
fn the_rows_under_an_open_list_do_not_answer(cx: &mut TestAppContext) {
    if !both_looks("the_rows_under_an_open_list_do_not_answer") {
        return;
    }
    let (window, view, ids, rows, x) = configurations(cx, "row-space-under");
    let (list, switch) = (2, 4);
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            v.edit_config("Configure", cx, |ps| {
                for name in ["Small", "Large", "Huge"] {
                    noshape_ops::config::add_option(ps, &ids[list], name.into());
                }
            })
        })
    });
    draw(cx, window);
    for y in [rows[switch].first, rows[switch].place.center().y] {
        VisualTestContext::from_window(window, cx).simulate_click(point(x, rows[list].place.center().y), Modifiers::default());
        draw(cx, window);
        assert!(answer(cx, window, &view, "List", &ids[list]), "the list is open");
        let mut vcx = VisualTestContext::from_window(window, cx);
        let open = vcx.debug_bounds("os-select-list").expect("the open list");
        assert!(open.contains(&point(x, y)), "{open:?} covers the switch at {:?}", rows[switch]);
        // Inside its border every place is one entry's.
        let (entries, faults) = down(&mut vcx, x, open.top() + px(1.), open.bottom() - px(1.));
        let tall = entries.iter().fold(px(0.), |sum, row| sum + row.place.size.height);
        assert!(faults.is_empty() && (tall - open.size.height).abs() <= px(2.), "the open list {open:?}: {faults:?} in {entries:?}");
        vcx.simulate_click(point(x, y), Modifiers::default());
        draw(cx, window);
        assert!(!answer(cx, window, &view, "List", &ids[list]), "a click at {y:?} takes an entry of the list");
        assert!(!answer(cx, window, &view, "Checkbox", &ids[switch]), "a click at {y:?} leaves the switch under the list");
    }
}

/// A feature dialog, with its switches, dropdowns, value fields and selection boxes, from its first row to its last.
#[gpui::test]
fn every_pixel_of_a_feature_dialog_is_one_rows(cx: &mut TestAppContext) {
    if !both_looks("every_pixel_of_a_feature_dialog_is_one_rows") {
        return;
    }
    let (window, view, _, _) = block_part(cx, "row-space-dialog");
    let mut found = Vec::new();
    for feature in ["extrude", "hole", "fillet"] {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature(feature, w, cx))).unwrap();
        draw(cx, window);
        draw(cx, window);
        let mut vcx = VisualTestContext::from_window(window, cx);
        let body = vcx.debug_bounds("dialog-body").expect("the dialog");
        let (rows, mut faults) = down(&mut vcx, body.center().x, body.top(), body.bottom());
        assert!(rows.len() > 3, "the rows of {feature}: {rows:?}");
        // Classic's boxes stand at the left and are as wide as their names.
        if !noshape_ui::floating() {
            let (_, left) = down(&mut vcx, body.left() + px(40.), body.top(), body.bottom());
            faults.retain(|fault| !fault.starts_with("0 ") || left.contains(fault));
            faults.extend(left.into_iter().filter(|fault| !fault.starts_with("0 ")));
        }
        if !faults.is_empty() {
            found.push(format!("{feature} {body:?}: {faults:?} in {rows:?}"));
        }
        let cancel = vcx.debug_bounds("dialog-cancel").expect("✕").center();
        vcx.simulate_click(cancel, Modifiers::default());
        draw(cx, window);
    }
    assert!(found.is_empty(), "dead or shared places: {found:#?}");
}

/// Every name beside or over a field of a feature dialog is part of its row: a click on it goes to that field.
#[gpui::test]
fn a_click_on_a_fields_name_in_a_feature_dialog_goes_to_the_field(cx: &mut TestAppContext) {
    use noshape_model::params::ParamKind;
    if !both_looks("a_click_on_a_fields_name_in_a_feature_dialog_goes_to_the_field") {
        return;
    }
    let (window, view, _, _) = block_part(cx, "row-space-field-names");
    let (mut clicked, mut wrong) = (0, Vec::new());
    for feature in ["extrude", "revolve", "fillet", "chamfer", "hole", "linearPattern", "helix", "thicken", "shell", "externalThread"] {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature(feature, w, cx))).unwrap();
        draw(cx, window);
        draw(cx, window);
        let dialog = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
        let names: Vec<&str> = cx.update(|cx| {
            let d = dialog.read(cx);
            let named = d.ty.params.iter().filter(|s| matches!(s.kind, ParamKind::Num(_) | ParamKind::Text { .. } | ParamKind::Enum { .. } | ParamKind::Query { .. }) && s.is_visible(&d.feature.params));
            named.map(|s| s.label).collect()
        });
        let body = VisualTestContext::from_window(window, cx).debug_bounds("dialog-body").expect("the dialog");
        let painted = cx.update_window(window, |_, w, _| w.painted_in_order()).unwrap();
        let drawn = painted.iter().filter_map(|item| match item {
            gpui_kit::PaintedItem::Text { text, bounds, .. } if body.contains(&bounds.center()) => names.iter().find(|name| *name == text).map(|name| (*name, bounds.center())),
            _ => None,
        });
        for (name, at) in drawn {
            VisualTestContext::from_window(window, cx).simulate_click(at, Modifiers::default());
            draw(cx, window);
            let taken = cx
                .update_window(window, |_, w, cx| {
                    dialog.update(cx, |d, cx| {
                        let labelled = |path: &str| d.ty.params.iter().any(|s| s.id == path && s.label == name);
                        // A click on the name over a list opens it; the name may be that of what is chosen in it.
                        let open = d.ty.params.iter().filter_map(|s| d.select(s.id).map(|list| (s, list))).find(|(_, list)| list.read(cx).is_open());
                        let chosen = |s: &noshape_model::params::ParamSpec| matches!(&s.kind, ParamKind::Enum { options, .. } if options.iter().any(|(_, text)| *text == name));
                        let on = d.focused_control(w, cx);
                        let right = on.as_deref().is_some_and(|on| on.split_once(':').is_some_and(|(_, path)| labelled(path))) || d.active_query.as_deref().is_some_and(labelled) || open.as_ref().is_some_and(|(s, _)| s.label == name || chosen(s));
                        if let Some((_, list)) = open {
                            list.update(cx, |list, cx| list.close(w, cx));
                        }
                        d.active_query = None;
                        w.blur(cx);
                        right.then_some(()).ok_or(on)
                    })
                })
                .unwrap();
            draw(cx, window);
            clicked += 1;
            if let Err(on) = taken {
                wrong.push(format!("{feature}: {name} at {at:?} went to {on:?}"));
            }
        }
        let cancel = VisualTestContext::from_window(window, cx).debug_bounds("dialog-cancel").expect("✕").center();
        VisualTestContext::from_window(window, cx).simulate_click(cancel, Modifiers::default());
        draw(cx, window);
    }
    assert!(clicked > 20, "{clicked} names");
    assert!(wrong.is_empty(), "{wrong:#?}");
}
