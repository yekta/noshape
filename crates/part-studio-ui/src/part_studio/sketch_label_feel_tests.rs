//! A dimension's label dragged with the real pointer (live2 behaviours "Part 2b, constraints from a selection and
//! dimension label drags"): no tool, nothing selected first; a press on the label and a slow drag keep the text centred
//! on the pointer at every step, with no snap, and the dimension never enters the selection.

use super::feel::{Pointer, gpu_pointer};
use super::*;

/// The width's value 20 mm under the rectangle's bottom line, clear of that line's own tile.
fn value_clear_of_tiles(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>) {
    cx.update(|cx| view.update(cx, |v, cx| {
        v.with_sketch(cx, |_, d| {
            let width = d.sketch.constraints().find(|c| c.kind.value().is_some()).expect("the width").id;
            d.dimension_labels.insert(width.0, [0.05, -0.012]);
        });
        cx.notify();
    }));
    draw(cx, window);
}

/// The sketch's one dimension label, its centre in viewport px.
fn label_at(cx: &mut TestAppContext, view: &Entity<PartStudioView>) -> Option<DVec2> {
    cx.update(|cx| {
        let v = view.read(cx);
        let data = v.sketch_data(cx)?;
        v.placed_dimension_labels(&data, cx).into_iter().next().map(|d| DVec2::new(d.at.0 as f64, d.at.1 as f64))
    })
}

/// Live2 dim-label-box-iso-1211: a value drawn in the sketch's plane takes the pointer over a plate in that plane, 23.5 px
/// under its middle and 16 over it. In ss-sketch-mid-constraint-dim-edits s134 a "36" is opened 15 px left of its middle.
#[gpui::test]
fn a_values_plate_lies_in_the_sketchs_plane_in_a_tilted_view(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "label-plate-tilted", Tool::Line);
    let at = |cx: &mut TestAppContext, x: f64, y: f64| { let p = on_screen(cx, &view, DVec2::new(x, y)); (p.x, p.y) };
    let (a, b) = (at(cx, 0.01, 0.03), at(cx, 0.046, 0.03));
    click(cx, window, &view, a);
    click(cx, window, &view, b);
    keys(cx, window, &["escape", "d"]);
    let (line, place) = (at(cx, 0.03, 0.03), at(cx, 0.03, 0.005));
    click(cx, window, &view, line);
    click(cx, window, &view, place);
    keys(cx, window, &["enter", "escape", "escape"]);
    draw(cx, window);
    let (cid, middle, px, half) = cx.update(|cx| {
        let v = view.read(cx);
        let (ed, data) = (v.sketch.as_ref().unwrap(), v.sketch_data(cx).unwrap());
        assert!(v.sketch_dims_in_plane(cx), "the view is tilted");
        let label = v.placed_dimension_labels(&data, cx).into_iter().next().expect("the length's value");
        let id = super::super::dim_label_hit(label.cid);
        (id, ed.frame.to_local(label.anchor), ed.world_per_px, v.viewport.read(cx).label_middle(id).expect("its box").1.x)
    });
    let mut finds = |x: f64, y: f64| {
        let p = on_screen(cx, &view, middle + DVec2::new(x, y) * px);
        cx.update(|cx| view.read(cx).viewport.read(cx).label_at(p)) == Some(cid)
    };
    for (x, y) in [(0.0, 0.0), (0.0, 15.5), (0.0, -23.0), (half + 3.5, -11.3), (-half - 3.5, -11.3), (half + 3.5, 15.5)] {
        assert!(finds(x, y), "the value takes the pointer at {x}, {y}");
    }
    for (x, y) in [(0.0, 16.5), (0.0, -24.0), (half + 4.5, 0.0), (-half - 4.5, 0.0)] {
        assert!(!finds(x, y), "nothing of the value at {x}, {y}");
    }
}

#[gpui::test]
fn a_dimension_label_follows_the_pointer_without_a_selection(cx: &mut TestAppContext) {
    // (The labels' hit areas come with the viewport's drawn frame.)
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = line_then_dimension_tool(cx, "label-drag");
    // The line's length: the line, then the label's place below it, then Enter in the value box.
    click(cx, window, &view, (570., 380.));
    click(cx, window, &view, (570., 440.));
    keys(cx, window, &["enter"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let start = label_at(cx, &view).expect("the length's label");
    let pointer = Pointer::new(cx, window, &view);
    pointer.move_to(cx, &view, start);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_mouse_move(pointer.window_point(cx, start), None, Modifiers::default());
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_mouse_down(pointer.window_point(cx, start), gpui_kit::MouseButton::Left, Modifiers::default());
    draw(cx, window);
    let mut off = Vec::new();
    // Live's slow drag: 40 px across the line, 60 px along it, then back to 2 px from the press (live sketch-drag-1125:
    // a drag starts by 4 px from the press; from then on the label goes wherever the pointer goes).
    let out: Vec<DVec2> = (1..=10).map(|i| DVec2::new(0.0, 4.0 * i as f64)).chain((1..=10).map(|i| DVec2::new(-6.0 * i as f64, 40.0))).collect();
    let back: Vec<DVec2> = (1..=10).map(|i| DVec2::new(-60.0, 40.0) * (1.0 - i as f64 / 10.0) + DVec2::new(0.0, 2.0) * (i as f64 / 10.0)).collect();
    for d in out.into_iter().chain(back) {
        let at = start + d;
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        vcx.simulate_mouse_move(pointer.window_point(cx, at), Some(gpui_kit::MouseButton::Left), Modifiers::default());
        pointer.frames(cx, &view);
        let got = label_at(cx, &view).expect("the label");
        let want = at;
        if (got - want).length() > 1.5 {
            off.push(format!("pointer at {d:?} from the press: label {:.1} px off ({got:?} vs {want:?})", (got - want).length()));
        }
    }
    let end = start + DVec2::new(0.0, 2.0);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_mouse_up(pointer.window_point(cx, end), gpui_kit::MouseButton::Left, Modifiers::default());
    draw(cx, window);
    let (selected, constraints) = cx.update(|cx| {
        let ed = view.read(cx).sketch.as_ref().unwrap();
        (ed.selection.len(), ed.selected_constraints.len())
    });
    assert!(off.is_empty(), "the text centred on the pointer at every step:\n{}", off.join("\n"));
    assert_eq!((selected, constraints), (0, 0), "a label drag selects nothing");
}

/// Live2 Part 2 (behaviours "USER P0, 11-17 12:2x"): with no tool, the pointer on a dimension's label lights it tan,
/// a click selects it (orange), a double-click opens its value box.
#[gpui::test]
fn a_dimension_label_hovers_tan_selects_on_a_click_and_opens_on_a_double_click(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = line_then_dimension_tool(cx, "label-click");
    click(cx, window, &view, (570., 380.));
    click(cx, window, &view, (570., 440.));
    keys(cx, window, &["enter"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let at = label_at(cx, &view).expect("the length's label");
    let pointer = Pointer::new(cx, window, &view);
    pointer.move_to(cx, &view, at + DVec2::new(0.0, 60.0));
    pointer.move_to(cx, &view, at);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_mouse_move(pointer.window_point(cx, at), None, Modifiers::default());
    draw(cx, window);
    let hovered = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().hover_constraint);
    assert!(hovered.is_some(), "the label lit (tan) under the pointer");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_click(pointer.window_point(cx, at), Modifiers::default());
    draw(cx, window);
    let selected = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().selected_constraints.clone());
    assert_eq!(selected.to_vec(), vec![hovered.unwrap()], "a click selects the dimension (orange)");
    let p = pointer.window_point(cx, at);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    for count in [1, 2] {
        vcx.simulate_event(gpui_kit::MouseDownEvent { position: p, modifiers: Modifiers::default(), button: gpui_kit::MouseButton::Left, click_count: count, first_mouse: false });
        vcx.simulate_event(gpui_kit::MouseUpEvent { position: p, modifiers: Modifiers::default(), button: gpui_kit::MouseButton::Left, click_count: count });
    }
    draw(cx, window);
    let editing = cx.update(|cx| view.read(cx).dim_input.as_ref().map(|(c, _, _)| *c));
    assert_eq!(editing, hovered, "a double-click opens its value box");
    // (Live dimbox-1118, recheck b5b664aa: its value selected and lit blue; ours paints a selection only while the
    // field has the keyboard.)
    let lit = cx.update_window(window, |_, w, cx| view.read(cx).dim_input.as_ref().is_some_and(|(_, st, _)| st.read(cx).focus_handle(cx).is_focused(w) && !st.read(cx).selected_range().is_empty())).unwrap();
    assert!(lit, "the box has the keyboard, its value selected");
}

/// Live sk-hover-matrix-1123 (TL column): with the Line tool on a dimension doesn't light under the pointer (what is
/// behind it does); with no tool it does, and with Dimension on too (live2 ev1213-sketch-dimension-tool-hover-label-and-line
/// s44: a fresh Dimension tool, the label and its line lit), which also takes a press (ev1212-sketch-dimension-select-delete).
#[gpui::test]
fn a_dimension_label_takes_no_hover_with_line_on(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = line_then_dimension_tool(cx, "label-tools");
    click(cx, window, &view, (570., 380.));
    click(cx, window, &view, (570., 440.));
    keys(cx, window, &["enter"]);
    let pointer = Pointer::new(cx, window, &view);
    let mut got = Vec::new();
    for tool in [Tool::Select, Tool::Line, Tool::Dimension] {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(tool, w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        let at = label_at(cx, &view).expect("the length's label");
        pointer.move_to(cx, &view, at + DVec2::new(0.0, 30.0));
        pointer.move_to(cx, &view, at);
        pointer.frames(cx, &view);
        let lit = cx.update(|cx| (view.read(cx).viewport.read(cx).label_at(at).is_some(), view.read(cx).sketch.as_ref().is_some_and(|ed| ed.hover_constraint.is_some())));
        got.push((tool, lit));
    }
    assert_eq!(got, vec![(Tool::Select, (true, true)), (Tool::Line, (false, false)), (Tool::Dimension, (true, true))], "tool, (label hit, dimension lit)");
}

/// Live behaviours "cursors" (sketch, no tool): a dimension's value hovered shows `move`, also while it is dragged; a
/// constraint glyph hovered keeps the default arrow, and with a tool on its crosshair (glyphs hover with any tool, live
/// sk-hover-matrix-1123 H column).
#[gpui::test]
fn a_dimension_value_shows_move_and_a_glyph_keeps_the_tools_cursor(cx: &mut TestAppContext) {
    use crate::cursor::AppCursor;
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, _) = rect_dimensioned(cx, "cursor-label-glyph");
    cx.update(|cx| view.update(cx, |v, cx| {
        v.sketch.as_mut().unwrap().set_show_constraints(true);
        cx.notify();
    }));
    let cursors = |cx: &mut TestAppContext| cx.update(|cx| { let v = view.read(cx); (v.viewport_overlay_cursor(), v.viewport_tool_cursor()) });
    let pointer = Pointer::new(cx, window, &view);
    // A glyph of a side, as drawn (viewport px).
    let selector: &'static str = cx.update(|cx| {
        let v = view.read(cx);
        let data = v.sketch_data(cx).unwrap();
        let g = v.sketch.as_ref().unwrap().constraint_glyphs(&data).into_iter().find(|g| !g.on_point).expect("a side's glyph");
        &*Box::leak(format!("glyph-{}-{}", g.constraint.0, g.entity.0).into_boxed_str())
    });
    let origin = cx.update(|cx| view.read(cx).viewport.read(cx).origin());
    let tile = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(selector).expect("the glyph shown").center();
    let glyph = DVec2::new(f32::from(tile.x - origin.x) as f64, f32::from(tile.y - origin.y) as f64);
    let mut got = Vec::new();
    for tool in [Tool::Select, Tool::Line] {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(tool, w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        pointer.move_to(cx, &view, glyph + DVec2::new(0.0, 40.0));
        pointer.move_to(cx, &view, glyph);
        pointer.frames(cx, &view);
        let lit = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().hover_constraint.is_some());
        got.push((tool, lit, cursors(cx)));
    }
    assert_eq!(got, vec![(Tool::Select, true, (None, None)), (Tool::Line, true, (None, Some(AppCursor::Crosshair)))], "over a glyph: (tool, lit, (overlay, tool cursor))");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update(|cx| view.update(cx, |v, cx| {
        v.sketch.as_mut().unwrap().set_show_constraints(false);
        cx.notify();
    }));
    draw(cx, window);
    let start = label_at(cx, &view).expect("the width's label");
    pointer.move_to(cx, &view, start + DVec2::new(0.0, -40.0));
    pointer.move_to(cx, &view, start);
    pointer.frames(cx, &view);
    assert_eq!(cursors(cx).0, Some(AppCursor::Move), "over the value");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_mouse_down(pointer.window_point(cx, start), gpui_kit::MouseButton::Left, Modifiers::default());
    draw(cx, window);
    for i in 1..=6 {
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        vcx.simulate_mouse_move(pointer.window_point(cx, start + DVec2::new(-5.0 * i as f64, -4.0 * i as f64)), Some(gpui_kit::MouseButton::Left), Modifiers::default());
        pointer.frames(cx, &view);
    }
    assert_eq!(cursors(cx).0, Some(AppCursor::Move), "while the value is dragged");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_mouse_up(pointer.window_point(cx, start + DVec2::new(-30.0, -24.0)), gpui_kit::MouseButton::Left, Modifiers::default());
    draw(cx, window);
}

/// Where `rect_dimensioned`'s rectangle is on screen (viewport px): its corner (90, 58) mm and its sides' middles.
struct Spots {
    corner: DVec2,
    top: DVec2,
    right: DVec2,
    bottom: DVec2,
    left: DVec2,
}

/// The rectangle (10, 8)-(90, 58) mm with its width dimensioned below it (`rect_with_width`), the Select tool on.
fn rect_dimensioned(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<PartStudioView>, Spots) {
    let RectWithWidth { window, view, press, .. } = super::rect_with_width(cx, name);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let mut at = |x: f64, y: f64| on_screen(cx, &view, DVec2::new(x, y));
    let spots = Spots { corner: press, top: at(0.05, 0.058), right: at(0.09, 0.033), bottom: at(0.05, 0.008), left: at(0.01, 0.033) };
    (window, view, spots)
}

/// Live sk-hover-combined-1201 1, 2: while a line's end or its body is dragged every dimension (value and lines) is
/// gone; they come back on the release.
#[gpui::test]
fn dimensions_go_while_geometry_is_dragged(cx: &mut TestAppContext) {
    let (window, view, spots) = rect_dimensioned(cx, "dims-drag-hidden");
    let shown = |cx: &mut TestAppContext| {
        draw(cx, window);
        cx.update(|cx| {
            let v = view.read(cx);
            let data = v.sketch_data(cx).unwrap();
            (v.placed_dimension_labels(&data, cx).len(), v.sketch.as_ref().unwrap().dimension_graphics(&data, &Default::default()).len())
        })
    };
    let event = |ev: ViewportEvent, cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ev, w, cx);
        }))
        .unwrap();
    };
    assert_eq!(shown(cx), (1, 1), "(values, dimension graphics) at rest");
    let mut got = Vec::new();
    // (The corner drag moves the top line; the bottom one stays.)
    for (what, at) in [("corner", spots.corner), ("body", spots.bottom)] {
        pointer_at(cx, window, &view, at);
        event(ViewportEvent::ToolDown { position: at, modifiers: Modifiers::default(), click_count: 1 }, cx);
        for k in 1..=4 {
            event(ViewportEvent::ToolDrag { position: at + DVec2::new(5.0, 3.0) * k as f64 }, cx);
        }
        let dragging = shown(cx);
        event(ViewportEvent::ToolUp { position: at + DVec2::new(20.0, 12.0), modifiers: Modifiers::default() }, cx);
        got.push((what, dragging, shown(cx)));
    }
    assert_eq!(got, vec![("corner", (0, 0), (1, 1)), ("body", (0, 0), (1, 1))], "(dragged, (values, graphics) mid-drag, after)");
}

/// Live sk-hover-combined-1201 4: a constraint glyph tile dragged away stays where it is dropped and is no undo step
/// (Undo then takes back the dimension made before it).
#[gpui::test]
fn a_dropped_glyph_tile_stays_and_is_no_undo_step(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, _) = rect_dimensioned(cx, "glyph-drop-no-undo");
    cx.update(|cx| view.update(cx, |v, cx| {
        v.sketch.as_mut().unwrap().set_show_constraints(true);
        cx.notify();
    }));
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    let selector: &'static str = cx.update(|cx| {
        let v = view.read(cx);
        let data = v.sketch_data(cx).unwrap();
        let g = v.sketch.as_ref().unwrap().constraint_glyphs(&data).into_iter().find(|g| !g.on_point).expect("a side's glyph");
        &*Box::leak(format!("glyph-{}-{}", g.constraint.0, g.entity.0).into_boxed_str())
    });
    let origin = cx.update(|cx| view.read(cx).viewport.read(cx).origin());
    let tile = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(selector).expect("the glyph shown").center();
    let glyph = DVec2::new(f32::from(tile.x - origin.x) as f64, f32::from(tile.y - origin.y) as f64);
    pointer.move_to(cx, &view, glyph + DVec2::new(0.0, 40.0));
    pointer.move_to(cx, &view, glyph);
    pointer.frames(cx, &view);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_mouse_down(pointer.window_point(cx, glyph), gpui_kit::MouseButton::Left, Modifiers::default());
    draw(cx, window);
    for i in 1..=6 {
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        vcx.simulate_mouse_move(pointer.window_point(cx, glyph + DVec2::new(8.0 * i as f64, 5.0 * i as f64)), Some(gpui_kit::MouseButton::Left), Modifiers::default());
        pointer.frames(cx, &view);
    }
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_mouse_up(pointer.window_point(cx, glyph + DVec2::new(48.0, 30.0)), gpui_kit::MouseButton::Left, Modifiers::default());
    draw(cx, window);
    let state = |cx: &mut TestAppContext| cx.update(|cx| {
        let data = view.read(cx).sketch_data(cx).unwrap();
        (data.glyph_offsets.len(), data.sketch.constraints().filter(|c| c.kind.value().is_some()).count())
    });
    assert_eq!(state(cx), (1, 1), "(moved tiles, dimensions) after the drop");
    keys(cx, window, &["secondary-z"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(state(cx).1, 0, "one Undo takes back the dimension, not the tile's move");
}

fn pointer_at(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>, at: DVec2) {
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        let vp = v.viewport.clone();
        vp.update(cx, |vp, _| vp.place_pointer(at));
        v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: at, modifiers: Modifiers::default() }, w, cx);
        v.on_viewport_event(&vp, &ViewportEvent::Hover(None), w, cx);
    }))
    .unwrap();
    draw(cx, window);
}

/// Live sk-hover-combined-1201 5: with a dimension's value box open the sketch still hovers; a click on a line selects
/// it and the box loses focus, its value unchanged.
#[gpui::test]
fn with_a_value_box_open_lines_hover_and_a_click_selects_one(cx: &mut TestAppContext) {
    let (window, view, spots) = rect_dimensioned(cx, "dim-box-open-hover");
    let cid = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.constraints().find(|c| c.value().is_some()).unwrap().id);
    let value = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.constraints().find(|c| c.id == cid).and_then(|c| c.value()));
    let before = value(cx);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_dim_edit(cid, w, cx))).unwrap();
    draw(cx, window);
    let focused = |cx: &mut TestAppContext| cx.update_window(window, |_, w, cx| view.read(cx).dim_input.as_ref().map(|d| d.1.read(cx).focus_handle(cx).is_focused(w))).unwrap();
    assert_eq!(focused(cx), Some(true), "the box open and focused");
    let lines = cx.update(|cx| {
        let data = view.read(cx).sketch_data(cx).unwrap();
        data.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line).map(|e| e.id).collect::<Vec<_>>()
    });
    let hover = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().hover);
    pointer_at(cx, window, &view, spots.top);
    let lit = hover(cx);
    assert!(lit.is_some_and(|e| lines.contains(&e)), "the top line lit under the pointer: {lit:?}");
    // The line the box's dimension measures doesn't light (live2 ev1213-sketch-dimension-value-box-open-hover-other-line s35).
    let measured = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.constraint(cid).unwrap().kind.entities().to_vec());
    assert!(measured.iter().any(|e| lines.contains(e)), "the width measures a line: {measured:?}");
    pointer_at(cx, window, &view, spots.bottom);
    let lit = hover(cx);
    assert!(lit.is_none_or(|e| !measured.contains(&e)), "the measured line unlit: {lit:?}");
    pointer_at(cx, window, &view, spots.top);
    assert!(hover(cx).is_some_and(|e| lines.contains(&e)), "the top line lit again");
    click(cx, window, &view, (spots.left.x, spots.left.y));
    let selected = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().selection.clone());
    assert!(selected.len() == 1 && lines.contains(&selected[0]), "the left line selected: {selected:?}");
    assert_ne!(focused(cx), Some(true), "the box lost its focus");
    assert_eq!(value(cx), before, "the value unchanged");
}

/// Live2 hm1224-ses-editlate s133-s153: a rectangle's width double-clicked and edited, then another side clicked and
/// deleted: the dimension stays.
#[gpui::test]
fn a_dimension_edited_by_double_click_outlives_a_line_deleted_next(cx: &mut TestAppContext) {
    let (window, view, spots) = rect_dimensioned(cx, "dim-edit-then-delete");
    let data = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.clone());
    let cid = data(cx).constraints().find(|c| c.value().is_some()).unwrap().id;
    let lines = |cx: &mut TestAppContext| data(cx).entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line).count();
    // The double-click's first click selects it.
    cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().selected_constraints = vec![cid]));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_dim_edit(cid, w, cx))).unwrap();
    draw(cx, window);
    keys(cx, window, &["enter"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let before = lines(cx);
    click(cx, window, &view, (spots.left.x, spots.left.y));
    keys(cx, window, &["delete"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(lines(cx), before - 1, "the left side deleted");
    assert!(data(cx).constraint(cid).is_some(), "the edited dimension stays");
}

/// Live sk-hover-combined-1201 6: a selected constraint glyph stays selected while its lines (and the others) light
/// under the pointer.
#[gpui::test]
fn a_selected_glyph_keeps_its_lines_hovering(cx: &mut TestAppContext) {
    let (window, view, spots) = rect_dimensioned(cx, "glyph-selected-hover");
    let picked = cx.update(|cx| view.update(cx, |v, cx| {
        let data = v.sketch_data(cx).unwrap();
        let ed = v.sketch.as_mut().unwrap();
        ed.set_show_constraints(true);
        let c = ed.constraint_glyphs(&data).into_iter().find(|g| !g.on_point).expect("a side's glyph").constraint;
        ed.selected_constraints = vec![c];
        cx.notify();
        c
    }));
    draw(cx, window);
    let mut got = Vec::new();
    for at in [spots.top, spots.right, spots.bottom, spots.left] {
        pointer_at(cx, window, &view, at);
        got.push(cx.update(|cx| {
            let ed = view.read(cx).sketch.as_ref().unwrap();
            (ed.hover.is_some(), ed.selected_constraints.clone())
        }));
    }
    assert_eq!(got, vec![(true, vec![picked]); 4], "(a side lit, the selected glyphs) over each side");
}

/// Live2 hm1230-sk-valtileh, -valtileo (hover and click 14 px off the tile's middle, not 21): where a constraint's tile and
/// a dimension's value lie on one spot the tile lights and a click takes it.
#[gpui::test]
fn a_constraint_tile_on_a_dimension_value_takes_the_hover_and_the_click(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, _) = rect_dimensioned(cx, "glyph-under-value");
    cx.update(|cx| view.update(cx, |v, cx| {
        v.sketch.as_mut().unwrap().set_show_constraints(true);
        cx.notify();
    }));
    draw(cx, window);
    value_clear_of_tiles(cx, window, &view);
    let pointer = Pointer::new(cx, window, &view);
    let (selector, glyph_cid, glyph_on, dim): (&'static str, _, _, _) = cx.update(|cx| {
        let v = view.read(cx);
        let data = v.sketch_data(cx).unwrap();
        let g = v.sketch.as_ref().unwrap().constraint_glyphs(&data).into_iter().find(|g| !g.on_point).expect("a side's glyph");
        let dim = data.sketch.constraints().find(|c| c.kind.value().is_some()).expect("the width").id;
        (&*Box::leak(format!("glyph-{}-{}", g.constraint.0, g.entity.0).into_boxed_str()), g.constraint, g.entity, dim)
    });
    // The other tiles out of the way, as in live's sketch of one line.
    cx.update(|cx| view.update(cx, |v, cx| {
        let glyphs = v.sketch.as_ref().unwrap().constraint_glyphs(&v.sketch_data(cx).unwrap());
        v.with_sketch(cx, |_, d| {
            for g in glyphs.iter().filter(|g| (g.constraint, g.entity) != (glyph_cid, glyph_on)) {
                d.glyph_offsets.insert(noshape_scene::sketch_mode::glyph_key(g.constraint, g.entity), [0.0, 2.0]);
            }
        });
        cx.notify();
    }));
    draw(cx, window);
    let origin = cx.update(|cx| view.read(cx).viewport.read(cx).origin());
    let tile = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(selector).expect("the glyph shown").center();
    let glyph = DVec2::new(f32::from(tile.x - origin.x) as f64, f32::from(tile.y - origin.y) as f64);
    let value = label_at(cx, &view).expect("the width's value");
    let beside = value - DVec2::new(15.0, 0.0);
    pointer.move_to(cx, &view, glyph + DVec2::new(0.0, 40.0));
    pointer.move_to(cx, &view, glyph);
    pointer.frames(cx, &view);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_mouse_down(pointer.window_point(cx, glyph), gpui_kit::MouseButton::Left, Modifiers::default());
    draw(cx, window);
    for i in 1..=32 {
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        vcx.simulate_mouse_move(pointer.window_point(cx, glyph + (beside - glyph) * (i as f64 / 32.0)), Some(gpui_kit::MouseButton::Left), Modifiers::default());
        pointer.frames(cx, &view);
    }
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_mouse_up(pointer.window_point(cx, beside), gpui_kit::MouseButton::Left, Modifiers::default());
    draw(cx, window);
    let moved = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(selector).expect("the glyph dropped").center();
    let moved = DVec2::new(f32::from(moved.x - origin.x) as f64, f32::from(moved.y - origin.y) as f64);
    assert!((moved - beside).length() < 3.0, "the tile dropped over the value's left side: {moved:?} vs {value:?}");
    let mut wrong = Vec::new();
    for (off, takes) in [(0.0, glyph_cid), (14.0, glyph_cid), (21.0, dim)] {
        let at = moved + DVec2::new(off, 0.0);
        pointer.move_to(cx, &view, value + DVec2::new(0.0, 60.0));
        pointer.move_to(cx, &view, at);
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        vcx.simulate_mouse_move(pointer.window_point(cx, at), None, Modifiers::default());
        draw(cx, window);
        let hovered = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().hover_constraint);
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        vcx.simulate_click(pointer.window_point(cx, at), Modifiers::default());
        draw(cx, window);
        let selected = cx.update(|cx| view.update(cx, |v, cx| {
            cx.notify();
            std::mem::take(&mut v.sketch.as_mut().unwrap().selected_constraints).to_vec()
        }));
        if (hovered, selected.as_slice()) != (Some(takes), &[takes]) {
            wrong.push(format!("{off} px right of the tile's middle: lit {hovered:?}, clicked {selected:?} (live {takes:?})"));
        }
    }
    // A double-click goes to the one that has the pointer (live2 hm1231-sk-valdbl2).
    for (off, opens) in [(0.0, None), (14.0, None), (21.0, Some(dim)), (28.0, Some(dim))] {
        let at = moved + DVec2::new(off, 0.0);
        pointer.move_to(cx, &view, value + DVec2::new(0.0, 60.0));
        pointer.move_to(cx, &view, at);
        let spot = pointer.window_point(cx, at);
        double_click_drawn(cx, window, spot);
        let (open, picked) = cx.update(|cx| {
            let v = view.read(cx);
            (v.dim_input.as_ref().map(|(c, _, _)| *c), v.sketch.as_ref().unwrap().selected_constraints.to_vec())
        });
        if open != opens || (opens.is_none() && !picked.is_empty()) {
            wrong.push(format!("{off} px right of the tile's middle, double-clicked: the box of {open:?} open, {picked:?} selected (live {opens:?})"));
        }
        if open.is_some() {
            keys(cx, window, &["escape"]);
        }
    }
    assert!(wrong.is_empty(), "tile {glyph_cid:?}, width {dim:?}:\n{}", wrong.join("\n"));
}

/// A double-click with a frame drawn after each click.
fn double_click_drawn(cx: &mut TestAppContext, window: AnyWindowHandle, position: gpui_kit::Point<gpui_kit::Pixels>) {
    for click_count in [1, 2] {
        let (button, modifiers) = (gpui_kit::MouseButton::Left, Modifiers::default());
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        vcx.simulate_event(gpui_kit::MouseDownEvent { position, modifiers, button, click_count, first_mouse: false });
        vcx.simulate_event(gpui_kit::MouseUpEvent { position, modifiers, button, click_count });
        draw(cx, window);
    }
}

/// Live2 hm1231-sk-ofsloopdbl (t1, t2, four double-clicks each): the pointer, walked (30, 60) onto a spline whose offset's
/// value lies there, lights the spline, its Offset tile stands 44 px off to the right of the walk, and a double-click
/// opens the value.
#[gpui::test]
fn a_hovered_splines_tile_stands_clear_of_the_value_beside_it(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "spline-tile-value", Tool::Select);
    cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, cx| {
        vp.camera.set_view(noshape_render::StandardView::Top);
        vp.request_frame(cx);
    });
    draw(cx, window);
    let (spline, value) = cx
        .update(|cx| view.update(cx, |v, cx| v.with_sketch(cx, |_, data| {
            let sk = &mut data.sketch;
            let v = DVec2::new;
            let spline = sk.add_fit_spline(&[v(-0.060, 0.017), v(-0.050, 0.042), v(-0.025, 0.047), v(0.0, 0.017)]).unwrap();
            let (from, to) = sk.endpoints(spline).unwrap();
            let line = sk.add_line_between(to, from).unwrap();
            sk.offset(&[spline, line], 0.008).or_else(|_| sk.offset(&[spline, line], -0.008)).unwrap();
            (spline, sk.constraints().find(|c| c.kind.value().is_some()).expect("the offset's value").id)
        })))
        .expect("in a sketch");
    let anchor = cx.update(|cx| {
        let v = view.read(cx);
        let data = v.sketch_data(cx).unwrap();
        let ed = v.sketch.as_ref().unwrap();
        ed.focus_glyphs(&data, ed.constraint_glyphs(&data), &[spline]).into_iter().find(|g| g.entity == spline && g.icon == "offset").expect("the spline's Offset").anchor
    });
    let at = on_screen(cx, &view, anchor) + DVec2::new(3.0, 3.0);
    cx.update(|cx| view.update(cx, |v, cx| {
        let px = v.sketch.as_ref().unwrap().world_per_px;
        v.with_sketch(cx, |_, d| d.dimension_labels.insert(value.0, [anchor.x - 11.0 * px, anchor.y - 13.0 * px]));
        cx.notify();
    }));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.regen_sync(w, cx))).unwrap();
    cx.run_until_parked();
    draw(cx, window);
    wait_until(cx, window, |cx| {
        let v = view.read(cx);
        let on = Reference::SketchEntity { sketch: v.sketch.as_ref().unwrap().feature, entity: spline.0 };
        !v.ui_busy() && v.built.as_ref().is_some_and(|b| !b.picks.ids_for(&on).is_empty())
    });
    let middle = label_at(cx, &view).expect("the offset's value");
    assert!((at - middle - DVec2::new(14.0, -10.0)).abs().max_element() <= 2.0, "the pointer up and right of the value's middle, as live's: {at:?}, {middle:?}");
    let pointer = Pointer::new(cx, window, &view);
    let tile = |cx: &mut TestAppContext| {
        draw(cx, window);
        cx.update(|cx| {
            let v = view.read(cx);
            assert_eq!(v.sketch.as_ref().unwrap().hover, Some(spline), "the spline lights");
            let lit = v.sketch_data(cx).unwrap().sketch.closest_point(spline, v.ui.glyph_row_places[&spline]).unwrap().0;
            let lit = v.viewport.read(cx).project(v.sketch.as_ref().unwrap().frame.to_world(lit)).unwrap();
            let b = v.ui.glyph_boxes.iter().find(|b| b.1 == spline).expect("its tile");
            DVec2::new(f64::from(b.2) + 10.0, f64::from(b.3) + 10.0) - lit
        })
    };
    // (Live's four stood 36 to 42 px right and 16 to 23 up.)
    let near = |d: DVec2, live: DVec2, what: &str| assert!((d - live).abs().max_element() <= 3.0, "{what}: the tile {d:?} off the curve, live {live:?}");
    pointer.move_to(cx, &view, at - DVec2::new(30.0, 60.0));
    // (Whole pixels: the tile stands across the last step.)
    for i in 1..=10 {
        pointer.move_to(cx, &view, at - DVec2::new(3.0, 6.0) * f64::from(10 - i));
    }
    near(tile(cx), DVec2::new(37.5, -17.4), "walked in");
    let spot = pointer.window_point(cx, at);
    double_click_drawn(cx, window, spot);
    let (open, state) = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        (v.dim_input.as_ref().map(|(c, _, _)| *c), format!("hover {:?}, selected {:?} and {:?}, tiles {:?}", ed.hover, ed.selection, ed.selected_constraints, v.ui.glyph_boxes))
    });
    assert_eq!(open, Some(value), "the value's box opens, pointer {at:?}: {state}");
}

/// Live2 sketch-feel-1211: a constraint tile hovers #FCDA7F whatever is selected and with the Line tool on; a
/// dimension's label hovers tan #D5BD9E with a line selected (with the Line tool it takes no hover).
#[gpui::test]
fn a_glyph_tile_and_a_dimension_label_hover_alike_under_a_selection_or_a_tool(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "a_glyph_tile_and_a_dimension_label_hover_alike_under_a_selection_or_a_tool", crate::theme::set_dark) {
        return;
    }
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, spots) = rect_dimensioned(cx, "glyph-dim-hover-states");
    cx.update(|cx| view.update(cx, |v, cx| {
        v.sketch.as_mut().unwrap().set_show_constraints(true);
        cx.notify();
    }));
    draw(cx, window);
    value_clear_of_tiles(cx, window, &view);
    let pointer = Pointer::new(cx, window, &view);
    let (selector, glyph, dim): (&'static str, _, _) = cx.update(|cx| {
        let v = view.read(cx);
        let data = v.sketch_data(cx).unwrap();
        let g = v.sketch.as_ref().unwrap().constraint_glyphs(&data).into_iter().find(|g| !g.on_point).expect("a side's glyph");
        let dim = data.sketch.constraints().find(|c| c.kind.value().is_some()).expect("the width").id;
        (&*Box::leak(format!("glyph-{}-{}", g.constraint.0, g.entity.0).into_boxed_str()), g.constraint, dim)
    });
    let hover = |cx: &mut TestAppContext, at: DVec2| {
        pointer.move_to(cx, &view, at + DVec2::new(0.0, 40.0));
        pointer.move_to(cx, &view, at);
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        vcx.simulate_mouse_move(pointer.window_point(cx, at), None, Modifiers::default());
        pointer.frames(cx, &view);
        cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().hover_constraint)
    };
    let tile = |cx: &mut TestAppContext| {
        let origin = cx.update(|cx| view.read(cx).viewport.read(cx).origin());
        let t = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(selector).expect("the glyph shown").center();
        DVec2::new(f32::from(t.x - origin.x) as f64, f32::from(t.y - origin.y) as f64)
    };
    let mut got = Vec::new();
    for state in ["none", "line selected", "Line tool"] {
        match state {
            "line selected" => click(cx, window, &view, (spots.left.x, spots.left.y)),
            "Line tool" => cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Line, w, cx))).unwrap(),
            _ => {}
        }
        draw(cx, window);
        let selected = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().selection.len());
        let at = tile(cx);
        let on_tile = hover(cx, at) == Some(glyph);
        let label = label_at(cx, &view).expect("the width's value");
        let on_label = hover(cx, label) == Some(dim);
        let colour = cx.update(|cx| {
            let ed = view.read(cx).sketch.as_ref().unwrap();
            crate::part_studio::sketch::constraint_glyph_colors(false, false, ed.selected_constraints.contains(&glyph), true).0
        });
        got.push((state, selected, on_tile, colour, on_label));
    }
    let lit = crate::theme::view().tile.hover.fill.hex();
    assert_eq!(
        got,
        vec![("none", 0, true, lit, true), ("line selected", 1, true, lit, true), ("Line tool", 0, true, lit, false)],
        "(state, selected, the tile lit, its colour, the label lit)"
    );
}

/// Live2 hm1223-arctile, hm1223-arctile2: a Dimension click on a shown Fix tile selects the tile and starts no dimension.
#[gpui::test]
fn a_dimension_click_on_a_fix_tile_takes_the_tile(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, _) = rect_dimensioned(cx, "dimension-fix-tile");
    let fix = cx.update(|cx| view.update(cx, |v, cx| {
        v.sketch.as_mut().unwrap().set_show_constraints(true);
        v.with_sketch(cx, |_, d| {
            let line = d.sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line).unwrap().id;
            d.sketch.add_constraint(noshape_sketch::ConstraintKind::Fix { entity: line }).unwrap()
        }).unwrap()
    }));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.regen_sync(w, cx);
        v.activate_tool(Tool::Dimension, w, cx);
    })).unwrap();
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    let selector: &'static str = cx.update(|cx| {
        let v = view.read(cx);
        let data = v.sketch_data(cx).unwrap();
        let g = v.sketch.as_ref().unwrap().constraint_glyphs(&data).into_iter().find(|g| g.constraint == fix).expect("the Fix glyph");
        &*Box::leak(format!("glyph-{}-{}", g.constraint.0, g.entity.0).into_boxed_str())
    });
    let origin = cx.update(|cx| view.read(cx).viewport.read(cx).origin());
    let tile = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(selector).expect("the tile shown").center();
    let at = DVec2::new(f32::from(tile.x - origin.x) as f64, f32::from(tile.y - origin.y) as f64);
    pointer.move_to(cx, &view, at + DVec2::new(0.0, 40.0));
    pointer.move_to(cx, &view, at);
    pointer.frames(cx, &view);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_click(pointer.window_point(cx, at), Modifiers::default());
    draw(cx, window);
    let got = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        let dims = v.sketch_data(cx).unwrap().sketch.constraints().filter(|c| c.kind.value().is_some()).count();
        (ed.selected_constraints.to_vec(), ed.tool_picks().len(), dims)
    });
    assert_eq!(got, (vec![fix], 0, 1), "the tile selected, nothing picked, only the width");
}

/// Live2 12-23 DIM-VALUE-HIT-BOX (square on to the sketch, "Ø12", two takes alike): the value lights over 52 x 38 px round
/// its text; a line seen past the plate it lies on (40 x 26 px) takes the pointer over its whole reach, one under the
/// plate never does. The lines' places are from the text's middle.
#[gpui::test]
fn a_dimensions_value_gives_way_to_a_line_past_its_plate(cx: &mut TestAppContext) {
    if !in_classics_view_in_both_looks(module_path!(), "a_dimensions_value_gives_way_to_a_line_past_its_plate") {
        return;
    }
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "value-plate", Tool::Line);
    cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, cx| {
        vp.camera.set_view(noshape_render::StandardView::Top);
        vp.request_frame(cx);
    });
    draw(cx, window);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (700., 400.));
    keys(cx, window, &["escape", "escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Dimension, w, cx))).unwrap();
    draw(cx, window);
    click(cx, window, &view, (570., 400.));
    click(cx, window, &view, (600., 500.));
    keys(cx, window, &["enter", "escape", "escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.activate_tool(Tool::Select, w, cx);
        v.sketch.as_mut().unwrap().set_show_constraints(false);
    }))
    .unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let pointer = Pointer::new(cx, window, &view);
    let middle = label_at(cx, &view).expect("the length's value");
    let cid = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.constraints().find(|c| c.kind.is_dimension()).map(|c| c.id)).expect("the length");
    let lit = |cx: &mut TestAppContext, off: DVec2| {
        pointer.move_to(cx, &view, middle + off);
        cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| (ed.hover, ed.hover_constraint == Some(cid))).unwrap())
    };
    let mut wrong = Vec::new();
    // Alone: its box. (Its dimension line runs level through it, so only up and down is read past it.)
    let half = cx.update(|cx| view.read(cx).viewport.read(cx).label_middle(crate::part_studio::sketch::dim_label_hit(cid))).expect("its box").1.x + 7.0;
    for (off, on) in [((0., 0.), true), ((0., -17.), true), ((0., 18.), true), ((0., -21.), false), ((0., 21.), false), ((half - 2., -15.), true), ((half + 3., -15.), false), ((-half + 2., 15.), true), ((-half - 3., 15.), false)] {
        let got = lit(cx, DVec2::new(off.0, off.1)).1;
        if got != on {
            wrong.push(format!("alone, {off:?}: the value lit {got} (live {on})"));
        }
    }
    // A line beside it: (its place, upright or level, a pointer place, whether the line takes it).
    let side = half - 6.5;
    let mut beside = Vec::new();
    for (at, upright, off, line_wins) in [
        (-11., false, (0., -11.), true),
        (-11., false, (0., -7.), true),
        (-11., false, (0., 0.), false),
        (-16., false, (0., -12.), true),
        (-8., false, (0., -8.), false),
        (-8., false, (0., -14.), false),
        (13., false, (0., 13.), false),
        (18., false, (0., 15.), true),
        (14., false, (0., 10.), false),
        (14.5, false, (0., 10.), true),
        (16.5, false, (0., 10.), false),
        (17.5, false, (0., 10.), false),
        (-side - 2., true, (-side, 0.), true),
        (side + 2., true, (side, 0.), true),
        (-side + 3., true, (-side + 1., 0.), false),
        (side - 3., true, (side - 1., 0.), false),
        (0., true, (0., 0.), false),
        (0., true, (0., -14.), true),
        (0., true, (4., -14.), true),
    ] {
        let (across, along) = if upright { (DVec2::X, DVec2::Y) } else { (DVec2::Y, DVec2::X) };
        beside.push((across * at - along * 60.0, across * at + along * 60.0, DVec2::new(off.0, off.1), line_wins, line_wins, false));
    }
    // A line's end (live2 hm1223-underlabel s292, hm1223-undermid): past the plate it takes the pointer 7 px off, 11 px
    // off or at the value's middle it doesn't.
    for (end, off, wins) in [((16., 14.), (9., 10.), true), ((16., 14.), (5., 6.), false), ((0., 0.), (0., 0.), false)] {
        let end = DVec2::new(end.0, end.1);
        beside.push((end, end + DVec2::new(128., 23.), DVec2::new(off.0, off.1), wins, wins, true));
    }
    // Level with the text neither an end 7 px off nor a line 4.5 px off takes the pointer (live2 hm1224-dimfil).
    beside.push((DVec2::new(-side - 4., 0.), DVec2::new(-side - 4., 80.), DVec2::new(-side + 3., 4.), false, false, true));
    beside.push((DVec2::new(-side - 1.1, -60.), DVec2::new(-side - 1.1, 60.), DVec2::new(-side + 3.4, 4.), false, false, false));
    // A slanted line past the plate's corner: 5.5 px off it lights and takes the drag, 6.4 px off it lights and the drag
    // takes the value (live2 hm1224-dimown-radius, -dimown-diameter), farther off the value lights.
    for (far, wins, takes_press) in [(5.5, true, true), (6.4, true, false), (9., false, false)] {
        let (off, out, along) = (DVec2::new(side - 2., 10.), DVec2::ONE.normalize(), DVec2::new(1., -1.).normalize() * 60.);
        beside.push((off + out * far - along, off + out * far + along, off, wins, takes_press, false));
    }
    for (a, b, off, wins, takes_press, end) in beside {
        let line = cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let (ed, vp) = (v.sketch.as_ref().unwrap(), v.viewport.read(cx));
            let local = |p: DVec2| {
                let (eye, along) = vp.ray(p);
                ed.frame.to_local(eye + along * ((ed.frame.origin - eye).dot(ed.frame.normal) / along.dot(ed.frame.normal)))
            };
            let (a, b) = (local(middle + a), local(middle + b));
            let dialog = v.edit.as_ref().unwrap().dialog.clone();
            let line = dialog.update(cx, |d, _| d.sketch_data_mut().unwrap().sketch.add_line(a, b));
            v.regen_sync(w, cx);
            line
        }))
        .unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        pointer.move_to(cx, &view, middle + DVec2::new(150.0, 90.0));
        let (hover, value) = lit(cx, off);
        let taken = if end { cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.endpoints(line).map(|(a, _)| a)) } else { Some(line) };
        if (hover.is_some() && hover == taken, value) != (wins, !wins) {
            wrong.push(format!("a line from {a:?} to {b:?}, the pointer at {off:?}: hover {hover:?}, the value lit {value} (live the {})", if wins { "line" } else { "value" }));
        }
        let [pressed, twice] = [1, 2].map(|clicks| cx.update(|cx| {
            let v = view.read(cx);
            v.dim_label_yields(crate::part_studio::sketch::dim_label_hit(cid), middle + off, clicks, v.viewport.read(cx), cx)
        }));
        if twice {
            wrong.push(format!("a line from {a:?} to {b:?}, double-clicked at {off:?}: the value gives way"));
        }
        if pressed != takes_press {
            wrong.push(format!("a line from {a:?} to {b:?}, pressed at {off:?}: the value gives way {pressed}"));
        }
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let dialog = v.edit.as_ref().unwrap().dialog.clone();
            dialog.update(cx, |d, _| d.sketch_data_mut().unwrap().sketch.remove_entity(line));
            v.regen_sync(w, cx);
        }))
        .unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live2 hm1219-pointpick s272, hm1219-boxhist-pp1 (two takes each): a click where a sketch point stands on a circle's
/// centre takes the point, not the centre.
#[gpui::test]
fn a_click_on_a_point_at_a_circles_centre_takes_the_point(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "point-on-centre", Tool::Circle);
    cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, cx| {
        vp.camera.set_view(noshape_render::StandardView::Top);
        vp.request_frame(cx);
    });
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    pointer.click(cx, &view, DVec2::new(600., 300.));
    pointer.click(cx, &view, DVec2::new(680., 300.));
    keys(cx, window, &["escape", "escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Point, w, cx))).unwrap();
    draw(cx, window);
    pointer.click(cx, &view, DVec2::new(600., 300.));
    keys(cx, window, &["escape", "escape"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let (centre, point) = cx.update(|cx| {
        let sk = &view.read(cx).sketch_data(cx).unwrap().sketch;
        let centre = sk.entities().find_map(|e| e.center()).expect("the circle's centre");
        let at = sk.point(centre).unwrap();
        let point = sk.entities().find(|e| e.id != centre && !e.external && sk.point(e.id).is_some_and(|q| (q - at).length() < 1e-9)).expect("the point on it").id;
        (centre, point)
    });
    pointer.move_to(cx, &view, DVec2::new(500., 420.));
    pointer.move_to(cx, &view, DVec2::new(601., 301.));
    assert_eq!(cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().hover), Some(point), "the hover; the centre is {centre:?}");
    pointer.click(cx, &view, DVec2::new(601., 301.));
    assert_eq!(cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().selection.clone()), vec![point], "the click; the centre is {centre:?}");
}

/// Live2 hm1223-feel-states s130 (two takes): a drag begun 15 px below a dimension value's middle, in the rim round its
/// plate, draws a box and takes what it holds; a click there takes the dimension, a drag from the value moves it.
#[gpui::test]
fn a_drag_from_the_rim_round_a_dimensions_value_draws_a_box(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "value-rim", Tool::Line);
    cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, cx| {
        vp.camera.set_view(noshape_render::StandardView::Top);
        vp.request_frame(cx);
    });
    draw(cx, window);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (700., 400.));
    keys(cx, window, &["escape", "escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Circle, w, cx))).unwrap();
    draw(cx, window);
    click(cx, window, &view, (650., 560.));
    click(cx, window, &view, (662., 560.));
    keys(cx, window, &["escape", "escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Dimension, w, cx))).unwrap();
    draw(cx, window);
    click(cx, window, &view, (570., 400.));
    click(cx, window, &view, (600., 500.));
    keys(cx, window, &["enter", "escape", "escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.activate_tool(Tool::Select, w, cx);
        v.sketch.as_mut().unwrap().set_show_constraints(false);
    }))
    .unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let pointer = Pointer::new(cx, window, &view);
    let middle = label_at(cx, &view).expect("the length's value");
    let (cid, circle) = cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        let circle = d.sketch.entities().find(|e| matches!(d.sketch.curve(e.id), Some(noshape_sketch::Curve2::Circle { .. }))).map(|e| e.id);
        (d.sketch.constraints().find(|c| c.kind.is_dimension()).map(|c| c.id).expect("the length"), circle.expect("the circle"))
    });
    let state = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            let ed = v.sketch.as_ref().unwrap();
            (ed.selection.clone(), ed.selected_constraints.clone(), v.sketch_data(cx).unwrap().dimension_labels.get(&cid.0).copied())
        })
    };
    let placed = state(cx).2;
    let rim = middle + DVec2::new(0.0, 15.0);
    pointer.click(cx, &view, rim);
    assert_eq!(state(cx), (vec![], vec![cid], placed), "a click in the rim");
    pointer.click(cx, &view, middle + DVec2::new(-150.0, 90.0));
    super::sketch_box::drag(cx, window, &view, &pointer, rim, middle + DVec2::new(95.0, 100.0));
    assert_eq!(state(cx), (vec![circle], vec![], placed), "a drag from the rim");
    pointer.click(cx, &view, middle + DVec2::new(-150.0, 90.0));
    super::sketch_box::drag(cx, window, &view, &pointer, middle + DVec2::new(0.0, 8.0), middle + DVec2::new(40.0, 48.0));
    assert_ne!(state(cx).2, placed, "a drag from the value moves it");
}

/// Live tr185-dim-line: Transform's square 15 px above a length's middle, in the rim round its value, is dragged and
/// moves the line; no box is drawn.
#[gpui::test]
fn transforms_square_over_a_dimensions_value_drags(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "value-under-square", Tool::Line);
    cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, cx| {
        vp.camera.set_view(noshape_render::StandardView::Top);
        vp.request_frame(cx);
    });
    draw(cx, window);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (700., 400.));
    keys(cx, window, &["escape", "escape"]);
    let line = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Line).map(|e| e.id).unwrap());
    let transform = |cx: &mut TestAppContext| {
        cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().selection = vec![line]));
        sketch_in_tool(cx, window, view.clone(), Tool::Transform);
        draw(cx, window);
        let q = cx.update(|cx| {
            let v = view.read(cx);
            let d = v.sketch_data(cx).unwrap();
            v.sketch.as_ref().unwrap().pattern_handles(&d.sketch).into_iter().find(|x| x.0 == crate::sketch_mode::PatternHandle::Move).map(|x| x.1).expect("the square")
        });
        on_screen(cx, &view, q)
    };
    let square = transform(cx);
    keys(cx, window, &["escape", "escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Dimension, w, cx))).unwrap();
    draw(cx, window);
    click(cx, window, &view, (600., 400.));
    click(cx, window, &view, (square.x, square.y + 15.0));
    keys(cx, window, &["enter", "escape", "escape"]);
    let square = transform(cx);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let off = label_at(cx, &view).expect("the length's value") - square;
    assert!(off.x.abs() < 4.0 && (off.y - 15.0).abs() < 4.0, "the value under the square: {off}");
    let pointer = Pointer::new(cx, window, &view);
    super::sketch_box::drag(cx, window, &view, &pointer, square, square + DVec2::new(60.0, -30.0));
    let (moved, selection) = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        (ed.xf_offset / ed.world_per_px, ed.selection.clone())
    });
    assert!((moved - DVec2::new(60.0, 30.0)).length() < 6.0 && selection == vec![line], "{moved} {selection:?}");
}

/// Qa sketch-hover-face s21 (a spline's first click lost): a drawing tool's first click starts it right after the tool is
/// chosen, with no move before it, whatever lies there that the pointer hasn't lit: a side's constraint icon (live
/// ui-parity revolve-dialog-axis), a dimension's value (live: with Line on it never lights), or a value box still open.
#[gpui::test]
fn a_drawing_tools_first_click_starts_it_over_icons_values_and_an_open_box(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, spots) = rect_dimensioned(cx, "first-click-after-tool");
    cx.update(|cx| view.update(cx, |v, cx| {
        v.sketch.as_mut().unwrap().set_show_constraints(true);
        cx.notify();
    }));
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    let away = spots.corner + DVec2::new(60.0, -60.0);
    let mut lost = Vec::new();
    for tool in [Tool::Spline, Tool::Line, Tool::CornerRect, Tool::Circle, Tool::Arc3, Tool::Polygon] {
        for place in ["empty", "icon", "value", "box open"] {
            pointer.move_to(cx, &view, away);
            if place == "box open" {
                let dim = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.constraints().find(|c| c.kind.value().is_some()).unwrap().id);
                cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_dim_edit(dim, w, cx))).unwrap();
                draw(cx, window);
            }
            let at = match place {
                "icon" => cx.update(|cx| view.read(cx).ui.glyph_boxes.first().map(|b| DVec2::new(f64::from(b.2) + 10.0, f64::from(b.3) + 10.0))).expect("an icon shown"),
                "value" => label_at(cx, &view).expect("the width's value"),
                _ => away + DVec2::new(-20.0, 10.0),
            };
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(tool, w, cx))).unwrap();
            pointer.click(cx, &view, at);
            let started = cx.update(|cx| view.read(cx).sketch.as_ref().is_some_and(|ed| ed.tool == tool && ed.mid_draw()));
            if !started {
                lost.push((tool, place));
            }
            keys(cx, window, &["escape", "escape"]);
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
            draw(cx, window);
        }
    }
    assert_eq!(lost, Vec::new(), "the first clicks that started nothing");
}

/// Qa sketch-hover-face s20 to s23 (a sketch on the block's top seen in the start view): a spline clicked over the face
/// right after its tool starts there and takes each further click.
#[gpui::test]
fn a_splines_clicks_over_the_sketchs_own_face_all_count(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, _, _, a, b) = super::sketch_on_top_face(cx, "spline-over-face", Tool::Select);
    let pointer = Pointer::new(cx, window, &view);
    let middle = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        let across = (b - a).perp() * 0.25;
        let inside = |s: f64| v.viewport.read(cx).project(ed.frame.to_world((a + b) / 2.0 + across * s));
        let own = |s: f64| inside(s).filter(|p| v.reference_at(*p, cx).is_some_and(|r| matches!(r, Reference::Face(_))));
        own(1.0).or_else(|| own(-1.0)).expect("a place on the face")
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Spline, w, cx))).unwrap();
    for (dx, dy) in [(0.0, 0.0), (24.0, -2.0), (32.0, 9.0)] {
        pointer.click(cx, &view, middle + DVec2::new(dx, dy));
        assert!(cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().mid_draw()), "the spline goes on after the click at ({dx}, {dy})");
    }
    keys(cx, window, &["enter", "escape", "escape"]);
    let points = cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).unwrap();
        d.sketch.entities().find_map(|e| match &e.geometry {
            noshape_sketch::Geometry::FitSpline { points, .. } => Some(points.len()),
            _ => None,
        })
    });
    assert_eq!(points, Some(3), "a spline through the three clicks");
}

/// Live2 hm1228-sk-ofsstep s96: a double-click in a value's box opens it though the first click took the line past its
/// plate (189 double-clicks of 189 in live's takes).
#[gpui::test]
fn a_double_click_beside_a_line_opens_the_value(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "value-double", Tool::Line);
    cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, cx| {
        vp.camera.set_view(noshape_render::StandardView::Top);
        vp.request_frame(cx);
    });
    draw(cx, window);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (700., 400.));
    keys(cx, window, &["escape", "escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Dimension, w, cx))).unwrap();
    draw(cx, window);
    click(cx, window, &view, (570., 400.));
    click(cx, window, &view, (600., 500.));
    keys(cx, window, &["enter", "escape", "escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Line, w, cx))).unwrap();
    draw(cx, window);
    let middle = label_at(cx, &view).expect("the length's value");
    let cid = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.constraints().find(|c| c.kind.is_dimension()).map(|c| c.id)).expect("the length");
    click(cx, window, &view, (middle.x - 60., middle.y + 18.));
    click(cx, window, &view, (middle.x + 60., middle.y + 18.));
    keys(cx, window, &["escape", "escape"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let pointer = Pointer::new(cx, window, &view);
    let at = middle + DVec2::new(0., 15.);
    pointer.move_to(cx, &view, at);
    assert!(cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().hover).is_some(), "the line lights there");
    let p = pointer.window_point(cx, at);
    for count in [1, 2] {
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        vcx.simulate_event(gpui_kit::MouseDownEvent { position: p, modifiers: Modifiers::default(), button: gpui_kit::MouseButton::Left, click_count: count, first_mouse: false });
        vcx.simulate_event(gpui_kit::MouseUpEvent { position: p, modifiers: Modifiers::default(), button: gpui_kit::MouseButton::Left, click_count: count });
        draw(cx, window);
        let open = cx.update(|cx| view.read(cx).dim_input.as_ref().map(|(c, _, _)| *c));
        assert_eq!(open, (count == 2).then_some(cid), "after click {count}");
    }
}
