//! Drawing interaction feel through real pointer events (docs/parity/interaction-feel.md "Drawings"; user P0 11-17):
//! what lights at live's reach, what a click takes, and when a press becomes a drag.

use super::*;
use gpui_kit::{Focusable as _, MouseButton, VisualTestContext};
use noshape_scene::drawing_tools::{Sel, Tool};
use crate::drawing_view::Panel;

/// The window point of sheet point `s` (mm).
fn at_window(cx: &mut TestAppContext, editor: &Entity<DrawingEditor>, s: [f64; 2]) -> Point<gpui_kit::Pixels> {
    cx.update(|cx| {
        let e = editor.read(cx);
        let l = e.sheet_to_local(s);
        e.bounds.origin + Point::new(px(l[0] as f32), px(l[1] as f32))
    })
}

/// The pointer moved to `s`: what lights there.
fn lit_at(cx: &mut TestAppContext, window: AnyWindowHandle, editor: &Entity<DrawingEditor>, s: [f64; 2]) -> Option<Sel> {
    let p = at_window(cx, editor, s);
    VisualTestContext::from_window(window, cx).simulate_mouse_move(p, None, Modifiers::default());
    draw(cx, window);
    cx.update(|cx| {
        let e = editor.read(cx);
        e.hover.and_then(|h| e.sel_of_pick(h))
    })
}

/// A click at `s` (each one apart from the last: never the second of a double-click): the selection after it.
fn click_at(cx: &mut TestAppContext, window: AnyWindowHandle, editor: &Entity<DrawingEditor>, s: [f64; 2], mods: Modifiers) -> Vec<Sel> {
    let p = at_window(cx, editor, s);
    cx.executor().advance_clock(std::time::Duration::from_millis(600));
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_mouse_move(p, None, mods);
    v.simulate_click(p, mods);
    draw(cx, window);
    cx.update(|cx| editor.read(cx).selection.clone())
}

/// A view as Sel (its edges stand for it in Select).
fn view_of(s: &Option<Sel>) -> Option<noshape_model::drawing::ViewId> {
    match s {
        Some(Sel::View(v) | Sel::Edge(v, _)) => Some(*v),
        _ => None,
    }
}

/// Live drw-hover-1122 (reach-px-1119 alike): in Select a view lights and takes a click out to about 4 px past its box
/// (a reach in sheet mm); beyond it nothing lights and a click takes nothing.
#[gpui::test]
fn a_view_lights_and_is_taken_within_its_reach_in_sheet_mm(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-view-reach");
    real_sheet(cx, window, &editor);
    let reach = noshape_scene::drawing_tools::VIEW_REACH_MM;
    // The topmost view, approached from the free sheet above it (the left panel covers the sheet's left margin).
    let pl = cx.update(|cx| editor.read(cx).built.as_ref().and_then(|b| b.placements.iter().max_by(|a, b| a.max[1].total_cmp(&b.max[1])).copied())).expect("a view");
    let x = (pl.min[0] + pl.max[0]) / 2.0;
    let top = noshape_scene::drawing_tools::view_frame_box(pl.min, pl.max).1[1];
    for zoom_by in [1.0, 2.5] {
        // (Zoomed about the approach, which stays where it is on screen.)
        let zoom = cx.update(|cx| editor.update(cx, |e, cx| {
            let l = e.sheet_to_local([x, top + reach]);
            e.zoom_by(zoom_by, [l[0], l[1]], cx);
            e.zoom
        }));
        draw(cx, window);
        for (px_off, lights) in [(-0.5, true), (0.5, false)] {
            let s = [x, top + reach + px_off / zoom];
            let lit = lit_at(cx, window, &editor, s);
            assert_eq!(view_of(&lit) == Some(pl.id), lights, "zoom {zoom}: {px_off} px past the reach, lit {lit:?}");
            cx.update(|cx| editor.update(cx, |e, _| e.selection.clear()));
            let sel = click_at(cx, window, &editor, s, Modifiers::default());
            assert_eq!(sel.iter().any(|x| view_of(&Some(*x)) == Some(pl.id)), lights, "zoom {zoom}: {px_off} px past the reach, the click takes what lit: {sel:?}");
        }
    }
}

/// Live2 feel/drawing.json D1 and drw-hover-1122: a dimension's line lights from 7 px, not 8, its text from 8 px
/// outside the text's box, not 10 (ours 9); a click there selects the dimension.
#[gpui::test]
fn a_dimensions_line_and_text_light_at_lives_reach(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    DIMENSIONED.set(true);
    let (window, editor) = drawing(cx, "feel-dim-reach");
    DIMENSIONED.set(false);
    real_sheet(cx, window, &editor);
    let id = cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().find(|a| a.kind.is_dimension()).map(|a| a.id)).expect("a dimension");
    // Its dimension line (the longest straight line of its picks) a sixth along, away from the text, and its text's
    // box top.
    let (line, text_top, text_mid_x, zoom) = cx.update(|cx| {
        let e = editor.read(cx);
        let (b, picks) = (e.built.clone().expect("built"), e.picks_of(Sel::Annotation(id)));
        let len = |l: &noshape_model::drawing::sheet::Polyline2| (l.points[1][0] - l.points[0][0]).hypot(l.points[1][1] - l.points[0][1]);
        let l = b.geometry.lines.iter().filter(|l| picks.contains(&l.pick) && l.points.len() == 2 && (l.points[1][1] - l.points[0][1]).abs() < 1e-6).max_by(|a, b| len(a).total_cmp(&len(b))).expect("a level dimension line").clone();
        let t = b.geometry.texts.iter().find(|t| picks.contains(&t.pick)).expect("its text");
        let q = noshape_model::drawing::font::text_box(t);
        let top = q.iter().map(|p| p[1]).fold(f64::MIN, f64::max);
        let mid = q.iter().map(|p| p[0]).sum::<f64>() / 4.0;
        (l, top, mid, e.zoom)
    });
    let (a, b) = (line.points[0], line.points[1]);
    let on = [a[0] + (b[0] - a[0]) / 6.0, a[1]];
    // Below the line: away from the text above it.
    for (off, lights) in [(7.0, true), (8.0, false)] {
        let s = [on[0], on[1] - off / zoom];
        let lit = lit_at(cx, window, &editor, s);
        assert_eq!(lit == Some(Sel::Annotation(id)), lights, "{off} px from the dimension line: lit {lit:?}");
    }
    for (off, lights) in [(8.0, true), (10.0, false)] {
        let s = [text_mid_x, text_top + off / zoom];
        let lit = lit_at(cx, window, &editor, s);
        assert_eq!(lit == Some(Sel::Annotation(id)), lights, "{off} px above the text's box: lit {lit:?}");
    }
    cx.update(|cx| editor.update(cx, |e, _| e.selection.clear()));
    let sel = click_at(cx, window, &editor, [on[0], on[1] - 6.0 / zoom], Modifiers::default());
    assert_eq!(sel, vec![Sel::Annotation(id)], "the click takes the lit dimension");
}

/// Live drw-hover-1122: in Select the sheet border lights from 8 px inside the frame, not 9, and a click there takes it.
#[gpui::test]
fn the_sheet_border_lights_at_lives_reach(cx: &mut TestAppContext) {
    let (window, editor) = drawing(cx, "feel-border-reach");
    cx.update_window(window, |_, _, cx| editor.update(cx, |e, cx| e.edit("Formats", cx, |d| d.props.formats_locked = false))).unwrap();
    real_sheet(cx, window, &editor);
    let ([fx0, fy0, _, fy1], zoom) = cx.update(|cx| (editor.read(cx).current_sheet().size.frame_rect(), editor.read(cx).zoom));
    let key = noshape_model::drawing::format_line_key([fx0, fy0], [fx0, fy1]);
    // Off the zone ticks (one sits at the middle).
    let y = (fy0 + fy1) / 2.0 + 10.0;
    for (off, lights) in [(8.0, true), (9.0, false)] {
        let lit = lit_at(cx, window, &editor, [fx0 + off / zoom, y]);
        assert_eq!(lit == Some(Sel::FormatLine(key)), lights, "{off} px inside the border: lit {lit:?}");
    }
    let sel = click_at(cx, window, &editor, [fx0 + 8.0 / zoom, y], Modifiers::default());
    assert_eq!(sel, vec![Sel::FormatLine(key)], "the click takes the lit border");
}

/// Live2 feel/drawing.json D6: a click, a Ctrl + click and a Shift + click each toggle what they land on: add it when
/// unselected, take it out when selected; the others stay.
#[gpui::test]
fn click_ctrl_click_and_shift_click_toggle(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-toggle");
    real_sheet(cx, window, &editor);
    let pls = cx.update(|cx| editor.read(cx).built.as_ref().map(|b| b.placements.clone()).unwrap_or_default());
    let mid = |pl: &noshape_model::drawing::build::ViewPlacement| [(pl.min[0] + pl.max[0]) / 2.0, (pl.min[1] + pl.max[1]) / 2.0];
    let (a, b) = (pls[0], pls[1]);
    let ctrl = Modifiers::secondary_key();
    let shift = Modifiers { shift: true, ..Default::default() };
    for mods in [Modifiers::default(), ctrl, shift] {
        cx.update(|cx| editor.update(cx, |e, _| e.selection.clear()));
        let views = |sel: Vec<Sel>| sel.iter().filter_map(|s| view_of(&Some(*s))).collect::<Vec<_>>();
        assert_eq!(views(click_at(cx, window, &editor, mid(&a), mods)), vec![a.id], "{mods:?}: the first view added");
        assert_eq!(views(click_at(cx, window, &editor, mid(&b), mods)), vec![a.id, b.id], "{mods:?}: the second added");
        assert_eq!(views(click_at(cx, window, &editor, mid(&a), mods)), vec![b.id], "{mods:?}: the first taken out again");
    }
}

/// Live2 feel/drawing.json D5: a press on a view becomes a drag past 4 px (5 px moves it, 4 px is a click that selects
/// it, the view where it was).
#[gpui::test]
fn a_view_moves_from_5_px_and_4_px_is_a_click(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-drag");
    real_sheet(cx, window, &editor);
    let pl = cx.update(|cx| editor.read(cx).built.as_ref().and_then(|b| b.placements.first().copied())).expect("a view");
    let start = [(pl.min[0] + pl.max[0]) / 2.0, (pl.min[1] + pl.max[1]) / 2.0];
    for (dx, moves) in [(4.0, false), (5.0, true)] {
        cx.update(|cx| editor.update(cx, |e, _| e.selection.clear()));
        cx.executor().advance_clock(std::time::Duration::from_millis(600));
        let before = cx.update(|cx| editor.read(cx).current_sheet().view(pl.id).map(|v| v.position)).expect("the view");
        let p = at_window(cx, &editor, start);
        let q = p + Point::new(px(dx), px(0.));
        let mut v = VisualTestContext::from_window(window, cx);
        v.simulate_mouse_move(p, None, Modifiers::default());
        v.simulate_mouse_down(p, MouseButton::Left, Modifiers::default());
        v.simulate_mouse_move(q, Some(MouseButton::Left), Modifiers::default());
        v.simulate_mouse_up(q, MouseButton::Left, Modifiers::default());
        draw(cx, window);
        let (after, sel) = cx.update(|cx| (editor.read(cx).current_sheet().view(pl.id).map(|v| v.position).expect("the view"), editor.read(cx).selection.clone()));
        assert_eq!(after != before, moves, "{dx} px: moved {before:?} -> {after:?}");
        if !moves {
            assert!(sel.iter().any(|s| view_of(&Some(*s)) == Some(pl.id)), "{dx} px: a click, the view selected: {sel:?}");
        }
        if moves {
            cx.update(|cx| editor.update(cx, |e, cx| e.doc.update(cx, |d, cx| d.undo(cx))));
            draw(cx, window);
        }
    }
}

/// Live2 feel/drawing.json D2: a centerline laid on a view's edge lights the view there and a click takes the view; a
/// centerline inside the view (3 px from any edge) lights and is taken itself.
#[gpui::test]
fn a_centerline_on_a_view_edge_gives_way_to_the_view(cx: &mut TestAppContext) {
    use noshape_model::drawing::{Annotation, AnnotationKind};
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-centerline-edge");
    real_sheet(cx, window, &editor);
    // The first view's longest straight edge (view coordinates), and a line across the view's middle.
    let (view, on_edge, inside, zoom) = cx.update(|cx| {
        let e = editor.read(cx);
        let pl = e.built.as_ref().and_then(|b| b.placements.first().copied()).expect("a view");
        let g = e.geoms.get(&pl.id).expect("its geometry");
        let len = |p: &[[f64; 2]]| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]);
        let edge = g.edges.iter().filter(|x| x.visible && x.points.len() == 2).max_by(|a, b| len(&a.points).total_cmp(&len(&b.points))).expect("a straight edge");
        let (a, b) = (edge.points[0], edge.points[1]);
        let lerp = |t: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        let lo = g.edges.iter().flat_map(|x| x.points.iter()).fold([f64::MAX; 2], |m, p| [m[0].min(p[0]), m[1].min(p[1])]);
        let hi = g.edges.iter().flat_map(|x| x.points.iter()).fold([f64::MIN; 2], |m, p| [m[0].max(p[0]), m[1].max(p[1])]);
        let mid_y = (lo[1] + hi[1]) / 2.0;
        (pl.id, (lerp(0.2), lerp(0.8)), ([lo[0] + (hi[0] - lo[0]) * 0.2, mid_y], [lo[0] + (hi[0] - lo[0]) * 0.8, mid_y]), e.zoom)
    });
    let (id_edge, id_inside) = cx.update(|cx| editor.update(cx, |e, cx| {
        let first = e.current_sheet().next_annotation_id();
        e.edit_sheet("Centerline", cx, |s| {
            s.annotations.push(Annotation { id: first, kind: AnnotationKind::Centerline { view, a: on_edge.0, b: on_edge.1, tips: [0.0; 2] }, ..Default::default() });
            s.annotations.push(Annotation { id: first + 1, kind: AnnotationKind::Centerline { view, a: inside.0, b: inside.1, tips: [0.0; 2] }, ..Default::default() });
        });
        (first, first + 1)
    }));
    real_sheet(cx, window, &editor);
    let sheet_of = |cx: &mut TestAppContext, p: [f64; 2]| cx.update(|cx| editor.read(cx).placement(view).map(|pl| pl.to_sheet(p))).expect("placed");
    let mid = |l: ([f64; 2], [f64; 2])| [(l.0[0] + l.1[0]) / 2.0, (l.0[1] + l.1[1]) / 2.0];
    let at_edge = sheet_of(cx, mid(on_edge));
    let lit = lit_at(cx, window, &editor, at_edge);
    assert_eq!(view_of(&lit), Some(view), "on the edge: the view lights, not centerline {id_edge}: {lit:?}");
    cx.update(|cx| editor.update(cx, |e, _| e.selection.clear()));
    let sel = click_at(cx, window, &editor, at_edge, Modifiers::default());
    assert!(sel.iter().any(|s| view_of(&Some(*s)) == Some(view)) && !sel.contains(&Sel::Annotation(id_edge)), "on the edge the click takes the view: {sel:?}");
    let at_inside = sheet_of(cx, mid(inside));
    let lit = lit_at(cx, window, &editor, [at_inside[0], at_inside[1] + 1.0 / zoom]);
    assert_eq!(lit, Some(Sel::Annotation(id_inside)), "inside the view: the centerline");
}

/// Live2 feel/drawing.json D5: a press on a note becomes a drag only past 7 px (8 px moves it, 6 px is a click that
/// selects it).
#[gpui::test]
fn a_note_moves_from_8_px_and_6_px_is_a_click(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    SETUP.set(Some(|ctx, dw| {
        call(ctx, "drawing_note", json!({ "drawing": dw, "text": "BREAK ALL SHARP EDGES", "position": [30, 40] }));
    }));
    let (window, editor) = drawing(cx, "feel-note-drag");
    real_sheet(cx, window, &editor);
    let (id, at) = cx.update(|cx| {
        let e = editor.read(cx);
        let a = e.current_sheet().annotations.iter().find(|a| matches!(a.kind, noshape_model::drawing::AnnotationKind::Note { .. })).expect("the note");
        let (b, picks) = (e.built.clone().expect("built"), e.picks_of(Sel::Annotation(a.id)));
        let t = b.geometry.texts.iter().find(|t| picks.contains(&t.pick)).expect("its text");
        let q = noshape_model::drawing::font::text_box(t);
        (a.id, [q.iter().map(|p| p[0]).sum::<f64>() / 4.0, q.iter().map(|p| p[1]).sum::<f64>() / 4.0])
    });
    for (dx, moves) in [(6.0, false), (8.0, true)] {
        cx.update(|cx| editor.update(cx, |e, _| e.selection.clear()));
        cx.executor().advance_clock(std::time::Duration::from_millis(600));
        let before = cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().find(|a| a.id == id).map(|a| a.position)).expect("the note");
        let p = at_window(cx, &editor, at);
        let q = p + Point::new(px(dx), px(0.));
        let mut v = VisualTestContext::from_window(window, cx);
        v.simulate_mouse_move(p, None, Modifiers::default());
        v.simulate_mouse_down(p, MouseButton::Left, Modifiers::default());
        v.simulate_mouse_move(q, Some(MouseButton::Left), Modifiers::default());
        v.simulate_mouse_up(q, MouseButton::Left, Modifiers::default());
        draw(cx, window);
        let (after, sel) = cx.update(|cx| (editor.read(cx).current_sheet().annotations.iter().find(|a| a.id == id).map(|a| a.position).expect("the note"), editor.read(cx).selection.clone()));
        assert_eq!(after != before, moves, "{dx} px: moved {before:?} -> {after:?}");
        if !moves {
            assert!(sel.contains(&Sel::Annotation(id)), "{dx} px: a click, the note selected: {sel:?}");
        } else {
            cx.update(|cx| editor.update(cx, |e, cx| e.doc.update(cx, |d, cx| d.undo(cx))));
            draw(cx, window);
        }
    }
}

/// Live2 feel/drawing.json D4: placing a note, the pointer lines up with another annotation from 7 px, not 9 (ours
/// 8): the pink dotted line shows and the point jumps onto the alignment.
#[gpui::test]
fn placing_a_note_lines_up_with_another_within_8_px(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    SETUP.set(Some(|ctx, dw| {
        call(ctx, "drawing_note", json!({ "drawing": dw, "text": "NOTE", "position": [30, 40] }));
    }));
    let (window, editor) = drawing(cx, "feel-infer");
    real_sheet(cx, window, &editor);
    let (note, zoom) = cx.update(|cx| editor.update(cx, |e, _| {
        e.tool = noshape_scene::drawing_tools::Tool::Note;
        let a = e.current_sheet().annotations.iter().find(|a| matches!(a.kind, noshape_model::drawing::AnnotationKind::Note { .. })).expect("the note");
        (a.position, e.zoom)
    }));
    // Straight above the note, 60 mm up: off to the side by 7 and by 9 px.
    for (off, lines_up) in [(7.0, true), (9.0, false)] {
        let s = [note[0] + off / zoom, note[1] + 60.0];
        let p = at_window(cx, &editor, s);
        VisualTestContext::from_window(window, cx).simulate_mouse_move(p, None, Modifiers::default());
        draw(cx, window);
        let (shown, x) = cx.update(|cx| {
            let e = editor.read(cx);
            (e.infer_lines.iter().any(|(from, _)| (from[0] - note[0]).abs() < 1e-9), e.cursor[0])
        });
        assert_eq!(shown, lines_up, "{off} px off the note's x: the alignment line");
        assert_eq!((x - note[0]).abs() < 1e-9, lines_up, "{off} px off: the point on the note's x ({x} for {})", note[0]);
    }
}

/// Live fc-1121 (1): placing a dimension, a pink dotted line to another annotation's line shows within ~7 px of it, but
/// the dimension doesn't snap onto it (a note does, above).
#[gpui::test]
fn placing_a_dimension_shows_the_alignment_line_without_snapping(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::DimTool;
    SUGGESTED.set(true);
    SETUP.set(Some(|ctx, dw| {
        call(ctx, "drawing_note", json!({ "drawing": dw, "text": "NOTE", "position": [30, 40] }));
    }));
    let (window, editor) = drawing(cx, "feel-dim-cue");
    real_sheet(cx, window, &editor);
    let (note, zoom, mid) = cx.update(|cx| {
        let e = editor.read(cx);
        let a = e.current_sheet().annotations.iter().find(|a| matches!(a.kind, noshape_model::drawing::AnnotationKind::Note { .. })).expect("the note");
        let pl = e.built.as_ref().expect("built").placements.first().cloned().expect("a view");
        let g = e.geoms.get(&pl.id).cloned().expect("geometry");
        let len = |p: &[[f64; 2]]| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]);
        let edge = g.edges.iter().filter(|x| x.visible && x.points.len() == 2).max_by(|a, b| len(&a.points).total_cmp(&len(&b.points))).expect("a straight edge");
        let (p, q) = (pl.to_sheet(edge.points[0]), pl.to_sheet(edge.points[1]));
        (a.position, e.zoom, [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0])
    });
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Dimension { kind: DimTool::Linear, picks: vec![] }, cx)));
    draw(cx, window);
    click_at(cx, window, &editor, mid, Modifiers::default());
    assert!(cx.update(|cx| editor.read(cx).pending_annotation().is_some()), "a dimension being placed");
    for (off, cue) in [(5.0, true), (12.0, false)] {
        let s = [mid[0] + 3.0, note[1] + off / zoom];
        VisualTestContext::from_window(window, cx).simulate_mouse_move(at_window(cx, &editor, s), None, Modifiers::default());
        draw(cx, window);
        let (shown, y) = cx.update(|cx| {
            let e = editor.read(cx);
            (e.infer_lines.iter().any(|(from, to)| (from[1] - note[1]).abs() < 1e-9 && (to[1] - note[1]).abs() < 1e-9), e.cursor[1])
        });
        assert_eq!(shown, cue, "{off} px off the note's line: the alignment line");
        assert!((y - s[1]).abs() < 1e-3, "{off} px off: the pointer not moved onto it ({y} for {})", s[1]);
    }
}

/// Live dr441-dim-two-views: with an edge of one view picked, a click on an edge of another view is not taken (the pick
/// stays alone, nothing placed); the next click on the sheet places the first edge's length.
#[gpui::test]
fn the_dimension_tool_ignores_a_second_pick_in_another_view(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::{DimTool, Pick, Tool};
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-dim-two-views");
    real_sheet(cx, window, &editor);
    let (mids, empty) = cx.update(|cx| {
        let e = editor.read(cx);
        let pls = e.built.as_ref().expect("built").placements.clone();
        let len = |p: &[[f64; 2]]| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]);
        let mids: Vec<[f64; 2]> = pls.iter().take(2).map(|pl| {
            let g = e.geoms.get(&pl.id).cloned().expect("geometry");
            let edge = g.edges.iter().filter(|x| x.visible && x.points.len() == 2).max_by(|a, b| len(&a.points).total_cmp(&len(&b.points))).expect("a straight edge");
            let (p, q) = (pl.to_sheet(edge.points[0]), pl.to_sheet(edge.points[1]));
            [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0]
        }).collect();
        let free = |c: [f64; 2]| pls.iter().all(|pl| c[0] < pl.min[0] - 10.0 || c[0] > pl.max[0] + 10.0 || c[1] < pl.min[1] - 10.0 || c[1] > pl.max[1] + 10.0);
        let empty = (1..20).flat_map(|i| (1..14).map(move |j| [i as f64 * 20.0, j as f64 * 20.0])).find(|c| free(*c)).expect("an empty spot");
        (mids, empty)
    });
    let state = |cx: &mut TestAppContext| cx.update(|cx| {
        let e = editor.read(cx);
        let picks = match &e.tool { Tool::Dimension { picks, .. } => picks.iter().map(|p| matches!(p, Pick::Line { .. })).collect::<Vec<_>>(), _ => vec![] };
        (picks, e.drawing_sheet().annotations.iter().filter(|a| a.kind.is_dimension()).count())
    });
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Dimension { kind: DimTool::Linear, picks: vec![] }, cx)));
    draw(cx, window);
    let (_, n) = state(cx);
    click_at(cx, window, &editor, mids[0], Modifiers::default());
    assert_eq!(state(cx), (vec![true], n), "the first view's edge picked");
    click_at(cx, window, &editor, mids[1], Modifiers::default());
    assert_eq!(state(cx), (vec![true], n), "the other view's edge is not taken");
    click_at(cx, window, &editor, empty, Modifiers::default());
    assert_eq!(state(cx).1, n + 1, "the sheet click places the dimension");
}

/// Live fc-1121 (3): a double-click on a note opens its editor with the caret at the click, the nearest character
/// boundary ("N|OTE A" for a click in the O), not at the end.
#[gpui::test]
fn a_double_clicked_note_puts_the_caret_at_the_click(cx: &mut TestAppContext) {
    use gpui_kit::{MouseDownEvent, MouseUpEvent};
    use noshape_model::drawing::build::PickTarget;
    SUGGESTED.set(true);
    SETUP.set(Some(|ctx, dw| {
        call(ctx, "drawing_note", json!({ "drawing": dw, "text": "NOTE A", "position": [30, 40] }));
    }));
    let (window, editor) = drawing(cx, "feel-note-caret");
    real_sheet(cx, window, &editor);
    // The note's drawn text box: (left, right, middle height).
    let (x0, x1, y) = cx.update(|cx| {
        let e = editor.read(cx);
        let id = e.current_sheet().annotations.iter().find(|a| matches!(a.kind, noshape_model::drawing::AnnotationKind::Note { .. })).map(|a| a.id).expect("the note");
        let b = e.built.as_ref().expect("built");
        let quads: Vec<[[f64; 2]; 4]> = b.geometry.texts.iter().filter(|t| b.picks.get(t.pick as usize) == Some(&PickTarget::Annotation(id))).map(noshape_model::drawing::font::text_box).collect();
        let xs = quads.iter().flatten().map(|p| p[0]);
        let ys: Vec<f64> = quads.iter().flatten().map(|p| p[1]).collect();
        (xs.clone().fold(f64::MAX, f64::min), xs.fold(f64::MIN, f64::max), (ys.iter().copied().fold(f64::MAX, f64::min) + ys.iter().copied().fold(f64::MIN, f64::max)) / 2.0)
    });
    for (frac, want) in [(0.2, 1), (0.95, 6)] {
        let at = at_window(cx, &editor, [x0 + (x1 - x0) * frac, y]);
        cx.executor().advance_clock(std::time::Duration::from_millis(600));
        cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
            e.on_mouse_move(&gpui_kit::MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() }, w, cx);
            for n in 1..=2 {
                e.on_mouse_down(&MouseDownEvent { button: MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: n, first_mouse: false }, w, cx);
                e.on_mouse_up(&MouseUpEvent { button: MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: n }, w, cx);
            }
        }))
        .unwrap();
        draw(cx, window);
        let caret = cx.update(|cx| match &editor.read(cx).panel {
            Some(crate::drawing_view::Panel::Note { input, .. }) => Some(input.read(cx).cursor_position()),
            _ => None,
        });
        let caret = caret.expect("the note editor open");
        assert_eq!((caret.line, caret.character), (0, want), "a double-click {frac} of the way along \"NOTE A\"");
        // In the editor a double-click selects the whole text, not the word.
        let mut v = VisualTestContext::from_window(window, cx);
        for n in 1..=2 {
            v.simulate_event(MouseDownEvent { button: MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: n, first_mouse: false });
            v.simulate_event(MouseUpEvent { button: MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: n });
        }
        draw(cx, window);
        let range = cx.update(|cx| match &editor.read(cx).panel {
            Some(crate::drawing_view::Panel::Note { input, .. }) => Some(input.read(cx).selected_range()),
            _ => None,
        });
        assert_eq!(range, Some(0..6), "the double-click in the editor selects \"NOTE A\"");
        cx.update(|cx| editor.update(cx, |e, cx| {
            e.discard_inplace(cx);
            e.selection.clear();
        }));
        draw(cx, window);
    }
}

/// Live fc-1121 (6): Esc with the pointer resting on a selected view (no move): it turns into the hovered view at once,
/// the tan frame.
#[gpui::test]
fn esc_on_a_selected_view_under_the_pointer_leaves_its_hover_frame(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-esc-hover");
    real_sheet(cx, window, &editor);
    let (view, inside) = cx.update(|cx| {
        let pl = editor.read(cx).built.as_ref().expect("built").placements.first().cloned().expect("a view");
        (pl.id, [(pl.min[0] * 3.0 + pl.max[0]) / 4.0, (pl.min[1] + pl.max[1]) / 2.0])
    });
    assert_eq!(view_of(&lit_at(cx, window, &editor, inside)), Some(view), "the view under the pointer");
    let sel = click_at(cx, window, &editor, inside, Modifiers::default());
    assert_eq!(sel, vec![Sel::View(view)]);
    cx.update_window(window, |_, w, cx| {
        let focus = editor.read(cx).focus.clone();
        w.focus(&focus, cx);
        w.dispatch_action(Box::new(crate::actions::Cancel), cx);
    })
    .unwrap();
    draw(cx, window);
    let (sel, frames) = cx.update(|cx| (editor.read(cx).selection.clone(), editor.read(cx).view_frames()));
    assert!(sel.is_empty(), "Esc drops the selection");
    assert_eq!(frames, vec![(view, crate::drawing_view::sheet_marks().hover.hex())], "the tan hover frame at once");
}

/// qa 11-19 walk: after a Table's ✓ its placement's alignment line and ✕ went on being drawn, the pointer elsewhere.
#[gpui::test]
fn a_tables_alignment_line_goes_with_its_check_mark(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::TableTool;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-table-infer");
    real_sheet(cx, window, &editor);
    let (frame, zoom) = cx.update(|cx| editor.update(cx, |e, cx| {
        e.set_tool(Tool::Table { kind: TableTool::General, view: None, origin: None }, cx);
        (e.current_sheet().size.frame_rect(), e.zoom)
    }));
    draw(cx, window);
    let mid = (frame[1] + frame[3]) / 2.0;
    click_at(cx, window, &editor, [frame[0] + 40.0, mid], Modifiers::default());
    // 3 px off the frame's left side: the table lines up with it.
    VisualTestContext::from_window(window, cx).simulate_mouse_move(at_window(cx, &editor, [frame[0] + 3.0 / zoom, mid]), None, Modifiers::default());
    draw(cx, window);
    assert!(cx.update(|cx| !editor.read(cx).infer_lines.is_empty()), "the table lines up with the frame while placed");
    window.update(cx, |_, w, cx| editor.update(cx, |e, cx| e.close_table_tool(true, w, cx))).unwrap();
    draw(cx, window);
    let e = cx.update(|cx| (editor.read(cx).infer_lines.len(), editor.read(cx).current_sheet().tables.len()));
    assert_eq!(e, (0, 1), "✓: the table placed, no alignment line left");
}

/// Live2 feel/drawing.json F4: a dragged view lands exactly where it is released, with no snap to another view's
/// centre line at 12, 9, 5 or 3 px from it (and no guide line). The isometric view is dragged level with Top's centre.
#[gpui::test]
fn a_dragged_view_lands_where_released_with_no_alignment_snap_or_line(cx: &mut TestAppContext) {
    use noshape_model::drawing::ViewKind;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-view-align");
    real_sheet(cx, window, &editor);
    let (iso, top_y) = cx.update(|cx| {
        let s = editor.read(cx).current_sheet();
        let iso = s.views.iter().find(|v| matches!(v.kind, ViewKind::Projected { direction: Some(d), .. } if d[0] != 0.0 && d[1] != 0.0)).expect("the isometric view");
        let top = s.views.iter().filter(|v| matches!(v.kind, ViewKind::Projected { direction: Some(d), .. } if d[0] == 0.0)).max_by(|a, b| a.position[1].total_cmp(&b.position[1])).expect("Top");
        (iso.id, top.position[1])
    });
    let mm_per_px = cx.update(|cx| {
        let e = editor.read(cx);
        let (a, b) = (e.sheet_to_local([0.0, 0.0]), e.sheet_to_local([100.0, 0.0]));
        100.0 / (b[0] - a[0]).abs()
    });
    // Drags the view's centre to sheet height `y` (from inside its geometry, in steps).
    let drag_to = |cx: &mut TestAppContext, y: f64| {
        cx.update(|cx| editor.update(cx, |e, _| e.selection.clear()));
        cx.executor().advance_clock(std::time::Duration::from_millis(600));
        let from = cx.update(|cx| editor.read(cx).current_sheet().view(iso).map(|v| v.position)).expect("the view");
        let grab = cx.update(|cx| editor.read(cx).built.as_ref().and_then(|b| b.placements.iter().find(|p| p.id == iso).copied())).expect("placed");
        let g = [(grab.min[0] + grab.max[0]) / 2.0, (grab.min[1] + grab.max[1]) / 2.0];
        let to = [g[0], g[1] + (y - from[1])];
        let p = at_window(cx, &editor, g);
        let mut v = VisualTestContext::from_window(window, cx);
        v.simulate_mouse_move(p, None, Modifiers::default());
        v.simulate_mouse_down(p, MouseButton::Left, Modifiers::default());
        for k in 1..=6 {
            let t = f64::from(k) / 6.0;
            let m = at_window(cx, &editor, [g[0] + (to[0] - g[0]) * t, g[1] + (to[1] - g[1]) * t]);
            VisualTestContext::from_window(window, cx).simulate_mouse_move(m, Some(MouseButton::Left), Modifiers::default());
            // No dashed alignment lines at any distance either (live2 drw-feel-1118: none from 60 px to 0).
            draw(cx, window);
            assert!(cx.update(|cx| editor.read(cx).infer_lines.is_empty()), "no alignment line while a view is dragged");
        }
        let q = at_window(cx, &editor, to);
        VisualTestContext::from_window(window, cx).simulate_mouse_up(q, MouseButton::Left, Modifiers::default());
        draw(cx, window);
        cx.update(|cx| editor.read(cx).current_sheet().view(iso).map(|v| v.position)).expect("the view")
    };
    // Down well clear of Top's line first (the view starts level with it: a 3 px drag would be a click).
    drag_to(cx, top_y - 40.0 * mm_per_px);
    for off_px in [12.0, 9.0, 5.0, 3.0, 1.0] {
        let after = drag_to(cx, top_y + off_px * mm_per_px);
        assert!(((after[1] - top_y) / mm_per_px - off_px).abs() < 0.6, "{off_px} px from Top's centre line: landed {:.2} px from it", (after[1] - top_y) / mm_per_px);
        drag_to(cx, top_y - 40.0 * mm_per_px);
    }
}

/// Live2 feel/drawing.json D3: the Dimension tool snaps to a view's vertex from 7 px (not 9; ours 8) and marks it;
/// Select puts no snap marker on it.
#[gpui::test]
fn the_dimension_tool_snaps_to_a_vertex_within_its_reach_and_select_marks_none(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::DimTool;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-snap-mark");
    real_sheet(cx, window, &editor);
    // A view's vertex with no other snap point near it: the corner farthest down-left.
    let (corner, mm_per_px) = cx.update(|cx| {
        let e = editor.read(cx);
        let pl = e.built.as_ref().expect("built").placements.first().cloned().expect("a view");
        let g = e.geoms.get(&pl.id).cloned().expect("geometry");
        let corner = g.snaps.iter().map(|s| pl.to_sheet(s.p)).min_by(|a, b| (a[0] + a[1]).total_cmp(&(b[0] + b[1]))).expect("a vertex");
        let (a, b) = (e.sheet_to_local([0.0, 0.0]), e.sheet_to_local([100.0, 0.0]));
        (corner, 100.0 / (b[0] - a[0]).abs())
    });
    let snapped = |cx: &mut TestAppContext, d_px: f64| {
        // Straight out from the corner, away from the view.
        let at = [corner[0] - d_px * mm_per_px, corner[1]];
        lit_at(cx, window, &editor, at);
        cx.update(|cx| editor.read(cx).hover_snap)
    };
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Dimension { kind: DimTool::Linear, picks: vec![] }, cx)));
    draw(cx, window);
    for d in [0.0, 4.0, 7.0] {
        let s = snapped(cx, d).unwrap_or_else(|| panic!("{d} px from the vertex: snapped"));
        assert!((s[0] - corner[0]).abs() < 1e-6 && (s[1] - corner[1]).abs() < 1e-6, "{d} px: onto the vertex, {s:?} vs {corner:?}");
    }
    assert!(snapped(cx, 10.0).is_none(), "10 px from the vertex: no snap");
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Select, cx)));
    draw(cx, window);
    assert!(snapped(cx, 2.0).is_none(), "Select: no snap marker");
}

/// Live2 batch 1 (11-18 16:15): with the Dimension tool a circle's centre snaps from 9 px on the diagonal, not from 11
/// (a vertex stays 7 / 9).
#[gpui::test]
fn the_dimension_tool_snaps_to_a_circle_centre_within_9_px(cx: &mut TestAppContext) {
    use noshape_model::drawing::views::SnapKind;
    use noshape_scene::drawing_tools::DimTool;
    SUGGESTED.set(true);
    HOLED.set(true);
    let (window, editor) = drawing(cx, "feel-centre-snap");
    HOLED.set(false);
    real_sheet(cx, window, &editor);
    let (centre, mm_per_px) = cx.update(|cx| {
        let e = editor.read(cx);
        let built = e.built.as_ref().expect("built");
        let centre = built.placements.iter().find_map(|pl| e.geoms.get(&pl.id)?.snaps.iter().find(|s| s.kind == SnapKind::Center).map(|s| pl.to_sheet(s.p))).expect("a circle centre");
        let (a, b) = (e.sheet_to_local([0.0, 0.0]), e.sheet_to_local([100.0, 0.0]));
        (centre, 100.0 / (b[0] - a[0]).abs())
    });
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Dimension { kind: DimTool::Linear, picks: vec![] }, cx)));
    draw(cx, window);
    let on_centre = |cx: &mut TestAppContext, d_px: f64| {
        let k = d_px * mm_per_px / std::f64::consts::SQRT_2;
        lit_at(cx, window, &editor, [centre[0] - k, centre[1] - k]);
        cx.update(|cx| editor.read(cx).hover_snap).is_some_and(|s| (s[0] - centre[0]).abs() < 1e-6 && (s[1] - centre[1]).abs() < 1e-6)
    };
    for d in [0.0, 5.0, 9.0] {
        assert!(on_centre(cx, d), "{d} px from the centre on the diagonal: snapped");
    }
    assert!(!on_centre(cx, 11.0), "11 px from the centre: no snap");
}

/// Live2 batch 1 (11-18 16:15): a note's leader lights the note to 8 px off its stroke, not at 10 (11-13 had 10 / 12).
#[gpui::test]
fn a_note_leader_lights_its_note_within_8_px(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    SETUP.set(Some(|ctx, dw| {
        // The leader to a view's lowest-left vertex, the note down and left of it on the empty sheet.
        let g = call(ctx, "drawing_get", json!({ "drawing": dw }));
        let num = |v: &Value| v.as_f64().unwrap_or(0.0);
        let mut corner = [f64::MAX, f64::MAX];
        for v in g["views"].as_array().cloned().unwrap_or_default() {
            for e in v["edges"].as_array().cloned().unwrap_or_default().iter().filter(|e| e["type"] == "line") {
                for k in ["a", "b"] {
                    let p = [num(&e[k][0]), num(&e[k][1])];
                    if p[0] + p[1] < corner[0] + corner[1] {
                        corner = p;
                    }
                }
            }
        }
        let at = [(corner[0] - 40.0).max(25.0), (corner[1] - 40.0).max(25.0)];
        call(ctx, "drawing_note", json!({ "drawing": dw, "text": "DEBURR", "position": at, "leader": corner }));
    }));
    let (window, editor) = drawing(cx, "feel-leader-reach");
    real_sheet(cx, window, &editor);
    let (id, mid, n, mm_per_px) = cx.update(|cx| {
        let e = editor.read(cx);
        let a = e.current_sheet().annotations.iter().find(|a| matches!(a.kind, noshape_model::drawing::AnnotationKind::Note { .. })).expect("the note");
        let paths = noshape_scene::drawing_tools::annotation_edit::leader_paths(e.built.as_deref(), a);
        let pts = &paths.first().expect("its leader").1.points;
        let (p, q) = (pts[pts.len() - 2], pts[pts.len() - 1]);
        let l = (q[0] - p[0]).hypot(q[1] - p[1]);
        let (a2, b2) = (e.sheet_to_local([0.0, 0.0]), e.sheet_to_local([100.0, 0.0]));
        (a.id, [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0], [-(q[1] - p[1]) / l, (q[0] - p[0]) / l], 100.0 / (b2[0] - a2[0]).abs())
    });
    for (d, lit) in [(0.0, true), (6.0, true), (8.0, true), (10.0, false)] {
        for side in [1.0, -1.0] {
            let at = [mid[0] + side * n[0] * d * mm_per_px, mid[1] + side * n[1] * d * mm_per_px];
            let got = lit_at(cx, window, &editor, at);
            assert_eq!(got == Some(Sel::Annotation(id)), lit, "{d} px off the leader ({side}): {got:?}");
        }
    }
}

/// Live2 feel/drawing.json "colours", D1, live 2068: a view under the pointer gets a tan rgb(204,178,146) frame ~8 px
/// outside its geometry, its edges as they are; a click turns its edges orange rgb(204,146,92) (and frames it in that
/// orange once the pointer leaves); the pointer gone, nothing is tan.
#[gpui::test]
fn a_hovered_view_is_framed_in_tan_and_a_click_turns_its_edges_orange(cx: &mut TestAppContext) {
    use noshape_render::state;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-colours");
    real_sheet(cx, window, &editor);
    let classic = &noshape_scene::palette::shipped("classic-light").expect("Classic").view3d.sheet;
    assert_eq!((classic.hover.hex(), classic.selected.hex(), classic.related.hex()), (0xccb292, 0xcc925c, 0x90cef1), "live's tan, orange and light blue");
    let pl = cx.update(|cx| editor.read(cx).built.as_ref().and_then(|b| b.placements.first().copied())).expect("a view");
    let inside = [(pl.min[0] + pl.max[0]) / 2.0, (pl.min[1] + pl.max[1]) / 2.0];
    let flags = |cx: &mut TestAppContext, flag: u32| {
        cx.update(|cx| {
            let e = editor.read(cx);
            let scene = e.build_scene();
            // (Its label stays black: qa workflows-1123 08.)
            let label = |p: &u32| matches!(e.built.as_ref().and_then(|b| b.picks.get(*p as usize)), Some(noshape_model::drawing::build::PickTarget::ViewLabel(_)));
            let picks: Vec<u32> = e.picks_of(Sel::View(pl.id)).into_iter().filter(|p| !label(p)).collect();
            (picks.iter().filter(|p| scene.states.get(**p as usize).is_some_and(|s| s & flag != 0)).count(), picks.len())
        })
    };
    let lit = lit_at(cx, window, &editor, inside);
    assert_eq!(view_of(&lit), Some(pl.id), "the view lights: {lit:?}");
    let (hovered, all) = flags(cx, state::HOVER);
    assert!(all > 0 && hovered == 0, "the hovered view's edges stay as they are (its frame shows): {hovered} of {all}");
    let frames = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).view_frames());
    assert_eq!(frames(cx), vec![(pl.id, crate::drawing_view::sheet_marks().hover.hex())], "the hovered view framed in tan");
    let sel = click_at(cx, window, &editor, inside, Modifiers::default());
    assert!(sel.iter().any(|s| view_of(&Some(*s)) == Some(pl.id)), "the click selects the view: {sel:?}");
    let (selected, all) = flags(cx, state::SELECTED);
    assert_eq!(selected, all, "every edge of the view in the selection colour");
    // Live's reader: VIEW right after the click (the selection frame), EDGE once the pointer moves on it (tan).
    assert_eq!(frames(cx), vec![(pl.id, crate::drawing_view::sheet_marks().selected.hex())], "the pointer still where it clicked: the selection frame");
    lit_at(cx, window, &editor, [inside[0] + 0.5, inside[1]]);
    assert_eq!(frames(cx), vec![(pl.id, crate::drawing_view::sheet_marks().hover.hex())], "moved on the selected view: framed in tan");
    lit_at(cx, window, &editor, [5.0, 5.0]);
    assert_eq!(flags(cx, state::HOVER).0, 0, "off the view: nothing lit");
    assert_eq!(frames(cx), vec![(pl.id, crate::drawing_view::sheet_marks().selected.hex())], "off it, the selected view framed in orange");
    cx.update(|cx| editor.update(cx, |e, _| e.selection.clear()));
    assert!(frames(cx).is_empty(), "nothing selected or hovered: no frame");
    // Clicked on one of its edges (live drw-edge-view-hover-matrix e1, EDGE): the edge stays hovered, the frame tan.
    let on_edge = (0..400).map(|i| [inside[0] - i as f64 * 0.25, inside[1]]).find(|p| matches!(lit_at(cx, window, &editor, *p), Some(Sel::Edge(v, _)) if v == pl.id)).expect("an edge left of the centre");
    click_at(cx, window, &editor, on_edge, Modifiers::default());
    assert_eq!(frames(cx), vec![(pl.id, crate::drawing_view::sheet_marks().hover.hex())], "clicked on an edge: the hover frame");
    // (Live drw-hover-1122 s-edge: the edge's click selects the whole view, framed in orange once the pointer leaves.)
    let (selected, all) = flags(cx, state::SELECTED);
    assert_eq!(selected, all, "an edge's click: every edge of the view selected");
    lit_at(cx, window, &editor, [5.0, 5.0]);
    assert_eq!(frames(cx), vec![(pl.id, crate::drawing_view::sheet_marks().selected.hex())], "the pointer gone: framed in orange");
}

/// Live drw/dact-aa-d3, behaviours "drawing Dimension tool": with the Dimension tool a view's edge lights alone, in
/// orange, 2 px solid and antialiased as every highlighted drawing line (live dh0, dsel3); Select keeps tan.
#[gpui::test]
fn the_dimension_tool_lights_a_hovered_edge_alone_in_orange(cx: &mut TestAppContext) {
    use noshape_render::state;
    use noshape_scene::drawing_tools::{DimTool, Tool};
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-tool-edge");
    real_sheet(cx, window, &editor);
    // The middle of a view's longest visible straight edge.
    let mid = cx.update(|cx| {
        let e = editor.read(cx);
        let pl = e.built.as_ref().expect("built").placements.first().cloned().expect("a view");
        let g = e.geoms.get(&pl.id).cloned().expect("geometry");
        let len = |p: &[[f64; 2]]| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]);
        let edge = g.edges.iter().filter(|x| x.visible && x.points.len() == 2).max_by(|a, b| len(&a.points).total_cmp(&len(&b.points))).expect("a straight edge");
        let (a, b) = (pl.to_sheet(edge.points[0]), pl.to_sheet(edge.points[1]));
        [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]
    });
    let look = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let e = editor.read(cx);
            (e.build_scene().states.iter().filter(|s| **s & state::HOVER != 0).count(), e.render_style())
        })
    };
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Dimension { kind: DimTool::Linear, picks: vec![] }, cx)));
    draw(cx, window);
    let lit = lit_at(cx, window, &editor, mid);
    assert!(matches!(lit, Some(Sel::Edge(..))), "the Dimension tool lights the edge: {lit:?}");
    let (hovered, style) = look(cx);
    assert_eq!(hovered, 1, "the edge alone, not its view");
    assert_eq!(style.hover_color, crate::theme::lin(crate::drawing_view::sheet_marks().selected.hex()), "in orange");
    assert_eq!(style.lit_line_px, 3.0, "2 px solid with an antialiased pixel each side");
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Select, cx)));
    draw(cx, window);
    let lit = lit_at(cx, window, &editor, mid);
    assert!(view_of(&lit).is_some(), "Select: the edge stands for its view: {lit:?}");
    let (hovered, style) = look(cx);
    assert_eq!((hovered, style.hover_color), (0, crate::theme::lin(crate::drawing_view::sheet_marks().hover.hex())), "Select: the view's tan frame, its edges as they are");
}

/// Live2 place-1118: placing a one-edge dimension (ANSI), its value follows the pointer along the line, inside the
/// extension lines too; against an extension line both arrows flip outside, pointing in; past an end the line is carried
/// out under the value, arrows inside.
#[gpui::test]
fn a_placed_dimensions_value_follows_the_pointer_and_crowds_its_arrows_out(cx: &mut TestAppContext) {
    use noshape_model::drawing::build::PickTarget;
    use noshape_scene::drawing_tools::DimTool;
    SUGGESTED.set(true);
    ANSI.set(true);
    let (window, editor) = drawing(cx, "feel-dim-follow");
    real_sheet(cx, window, &editor);
    let (l, r, y) = cx.update(|cx| {
        let e = editor.read(cx);
        let pl = e.built.as_ref().expect("built").placements.first().cloned().expect("a view");
        let g = e.geoms.get(&pl.id).cloned().expect("geometry");
        let ends = |x: &noshape_model::drawing::views::ViewEdge| (pl.to_sheet(x.points[0]), pl.to_sheet(x.points[1]));
        let top = g.edges.iter().filter(|x| x.visible && x.points.len() == 2).map(ends).filter(|(a, b)| (a[1] - b[1]).abs() < 1e-6).max_by(|a, b| (a.0[1] + (a.1[0] - a.0[0]).abs() * 1e-3).total_cmp(&(b.0[1] + (b.1[0] - b.0[0]).abs() * 1e-3))).expect("a horizontal edge");
        (top.0[0].min(top.1[0]), top.0[0].max(top.1[0]), top.0[1])
    });
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Dimension { kind: DimTool::Linear, picks: vec![] }, cx)));
    draw(cx, window);
    click_at(cx, window, &editor, [(l + r) / 2.0, y], Modifiers::default());
    // The value at x, the line 15 mm above the edge: (text along, the line's leftmost and rightmost x).
    let place = |cx: &mut TestAppContext, x: f64| {
        cx.update_window(window, |_, _, cx| {
            editor.update(cx, |e, cx| {
                e.cursor = [x, y + 15.0];
                e.update_preview(cx);
            })
        })
        .unwrap();
        draw(cx, window);
        cx.update(|cx| {
            let e = editor.read(cx);
            let a = e.preview.as_ref().and_then(|d| d.sheets.get(e.sheet)).and_then(|s| s.annotations.last()).cloned().expect("the dimension previewed");
            let b = e.built.as_ref().expect("built");
            let pick = b.picks.iter().position(|t| *t == PickTarget::Annotation(a.id)).expect("drawn") as u32;
            let xs: Vec<f64> = b.geometry.lines.iter().filter(|q| q.pick == pick && q.points.len() == 2 && (q.points[0][1] - q.points[1][1]).abs() < 1e-9).flat_map(|q| [q.points[0][0], q.points[1][0]]).collect();
            (a.text_along, xs.iter().copied().fold(f64::MAX, f64::min), xs.iter().copied().fold(f64::MIN, f64::max))
        })
    };
    let mid = (l + r) / 2.0;
    let (along, lo, _) = place(cx, mid + 8.0);
    assert!(along.is_some_and(|s| (s - 8.0).abs() < 1e-6), "inside, clear of the ends: at the pointer, {along:?}");
    assert!((lo - l).abs() < 1e-6, "arrows inside: the line starts at the extension line, {lo} vs {l}");
    let (along, lo, _) = place(cx, l + 2.0);
    assert!(along.is_some_and(|s| (s - (l + 2.0 - mid)).abs() < 1e-6), "against the left end: at the pointer, {along:?}");
    assert!(lo < l - 1.0, "arrows flipped outside: the line runs past the extension line, {lo} vs {l}");
    let (along, lo, hi) = place(cx, r + 15.0);
    assert!(along.is_some_and(|s| (s - (r + 15.0 - mid)).abs() < 1e-6), "past the right end: at the pointer, {along:?}");
    assert!((lo - l).abs() < 1e-6 && hi > r + 5.0, "arrows inside, the line carried out under the value: {lo}..{hi} vs {l}..{r}");
}

/// Live2 place-1118: a projected view being placed is drawn grey rgb(159,159,159) in a 1 px rgb(154,165,175) frame;
/// the views already there keep their ink.
#[gpui::test]
fn a_projected_views_preview_is_grey_in_a_thin_frame(cx: &mut TestAppContext) {
    use noshape_model::drawing::ViewKind;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-projected-ghost");
    real_sheet(cx, window, &editor);
    let (base, at) = cx.update(|cx| {
        let e = editor.read(cx);
        let s = e.current_sheet();
        let v = s.views.iter().find(|v| matches!(v.kind, ViewKind::Base { .. })).expect("a base view");
        (v.id, [v.position[0] + 90.0, v.position[1]])
    });
    cx.update_window(window, |_, _, cx| {
        editor.update(cx, |e, cx| {
            e.set_tool(Tool::Projected { parent: Some(base) }, cx);
            e.cursor = at;
            e.update_preview(cx);
        })
    })
    .unwrap();
    draw(cx, window);
    cx.update(|cx| {
        let e = editor.read(cx);
        let id = e.placing_view().expect("the projected view previewed");
        assert!(e.placement(id).is_some(), "its box framed");
        let b = e.built.as_ref().expect("built");
        let ghost = crate::drawing_view::ghost_picks(b, id);
        assert!(b.geometry.lines.iter().any(|l| ghost.contains(&l.pick)), "the preview has geometry");
        let lines = crate::drawing_scene::sheet_lines(b, e.zoom, &Default::default(), &[], (&ghost, [159, 159, 159, 255]), false);
        let grey = lines.segments.iter().filter(|s| s.color == [159, 159, 159, 255]).count();
        let ink = lines.segments.iter().filter(|s| s.color != [159, 159, 159, 255]).count();
        assert!(grey > 0 && ink > 0, "the preview grey ({grey}), the other views as they are ({ink})");
    });
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Select, cx)));
    draw(cx, window);
    assert!(cx.update(|cx| editor.read(cx).placing_view().is_none()), "no preview once the tool ends");
}

/// Live2 place-1118: Section view (Vertical): a click away from an inference point only picks the view (the cutting line
/// then follows the pointer), another such click does nothing, and a click on an edge's midpoint fixes the cut.
#[gpui::test]
fn a_vertical_sections_cut_is_fixed_only_on_an_inference_point(cx: &mut TestAppContext) {
    use noshape_model::drawing::ViewKind;
    use noshape_model::drawing::views::EdgeGeom;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-section-infer");
    real_sheet(cx, window, &editor);
    let (inside, mid) = cx.update(|cx| {
        let e = editor.read(cx);
        let v = e.current_sheet().views.iter().find(|v| matches!(v.kind, ViewKind::Base { .. })).map(|v| v.id).expect("a base view");
        let pl = e.placement(v).expect("placed");
        let g = e.geoms.get(&v).cloned().expect("geometry");
        let m = g.model_edges.iter().find_map(|me| match me.geom {
            EdgeGeom::Line { a, b } => Some(pl.to_sheet([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0])),
            _ => None,
        });
        ([(pl.min[0] + pl.max[0]) / 2.0, (pl.min[1] + pl.max[1]) / 2.0], m.expect("a straight edge"))
    });
    let right = cx.update(|cx| {
        let e = editor.read(cx);
        let v = e.current_sheet().views.iter().find(|v| matches!(v.kind, ViewKind::Base { .. })).map(|v| v.id).expect("a base view");
        let pl = e.placement(v).expect("placed");
        [pl.max[0] + 80.0, (pl.min[1] + pl.max[1]) / 2.0]
    });
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Section { parent: None, p0: None, line: None, partial: false, jogs: vec![] }, cx)));
    draw(cx, window);
    assert!(cx.update(|cx| editor.read(cx).section_axis().is_some()), "Vertical by default");
    let state = |cx: &mut TestAppContext| cx.update(|cx| match &editor.read(cx).tool {
        Tool::Section { parent, p0, line, .. } => (parent.is_some(), p0.is_some(), line.is_some()),
        _ => (false, false, false),
    });
    click_at(cx, window, &editor, inside, Modifiers::default());
    assert_eq!(state(cx), (true, false, false), "away from an inference point: the view picked, no cut");
    click_at(cx, window, &editor, [inside[0] + 1.0, inside[1]], Modifiers::default());
    assert_eq!(state(cx), (true, false, false), "again away from one: nothing");
    click_at(cx, window, &editor, mid, Modifiers::default());
    assert_eq!(state(cx), (true, true, true), "on an edge's midpoint: the cut fixed");
    // qa wf23-08 step 3 (live): the pointer still in the parent, only the cutting line, its arrows and the picked
    // point's dot; the view previews once the pointer leaves the parent.
    let shown = |cx: &mut TestAppContext| cx.update(|cx| {
        let e = editor.read(cx);
        let Tool::Section { parent: Some(pid), p0: Some(p0), .. } = &e.tool else { panic!("the cut fixed") };
        let at = e.placement(*pid).expect("placed").to_sheet(*p0);
        let dot = e.overlay.marks.iter().any(|(p, k, _)| *k == crate::drawing_scene::SnapMark::Disc && (p[0] - at[0]).hypot(p[1] - at[1]) < 1e-6);
        (e.section_in_parent(), dot, e.placing_view().is_some())
    });
    let move_to = |cx: &mut TestAppContext, at: [f64; 2]| {
        cx.update_window(window, |_, _, cx| {
            editor.update(cx, |e, cx| {
                e.cursor = at;
                e.update_preview(cx);
            })
        })
        .unwrap();
        draw(cx, window);
    };
    move_to(cx, inside);
    assert_eq!(shown(cx), (true, true, true), "in the parent: the view held back, the picked point's dot");
    move_to(cx, right);
    assert_eq!(shown(cx), (false, false, true), "out of the parent: the view previews");
}

/// Live2 place-1118: a projected view is the orthographic one within 22.5° of the parent's axes, locked to its row
/// (only the pointer's x moves it), and the isometric past that, on the pointer: dx 173 px: dy 60 locked, 80 iso; dx
/// 373 px: 140 locked, 160 iso.
#[gpui::test]
fn a_projected_view_locks_within_22_5_degrees_and_turns_isometric_past(cx: &mut TestAppContext) {
    use noshape_model::drawing::ViewKind;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-projected-lock");
    real_sheet(cx, window, &editor);
    let (base, centre, mm_per_px) = cx.update(|cx| {
        let e = editor.read(cx);
        let v = e.current_sheet().views.iter().find(|v| matches!(v.kind, ViewKind::Base { .. })).expect("a base view");
        let (a, b) = (e.sheet_to_local([0.0, 0.0]), e.sheet_to_local([100.0, 0.0]));
        (v.id, v.position, 100.0 / (b[0] - a[0]).abs())
    });
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Projected { parent: Some(base) }, cx)));
    let at = |cx: &mut TestAppContext, dx: f64, dy: f64| {
        let p = [centre[0] + dx * mm_per_px, centre[1] + dy * mm_per_px];
        cx.update_window(window, |_, _, cx| {
            editor.update(cx, |e, cx| {
                e.cursor = p;
                e.update_preview(cx);
            })
        })
        .unwrap();
        let v = cx.update(|cx| editor.read(cx).pending_view()).expect("the view previewed");
        let Some(dir) = (match v.kind {
            ViewKind::Projected { direction, .. } => direction,
            _ => None,
        }) else {
            panic!("a projected view")
        };
        (dir[0] != 0.0 && dir[1] != 0.0, v.position, p)
    };
    for (dx, dy, iso) in [(173.0, 60.0, false), (173.0, 80.0, true), (373.0, 140.0, false), (373.0, 160.0, true)] {
        let (got_iso, pos, p) = at(cx, dx, dy);
        assert_eq!(got_iso, iso, "dx {dx} px, dy {dy} px: isometric {got_iso}");
        if iso {
            assert!((pos[0] - p[0]).abs() < 1e-6 && (pos[1] - p[1]).abs() < 1e-6, "the isometric on the pointer: {pos:?} vs {p:?}");
        } else {
            assert!((pos[1] - centre[1]).abs() < 1e-6 && (pos[0] - p[0]).abs() < 1e-6, "locked to the parent's row, x on the pointer: {pos:?}");
        }
    }
}

/// Live2 place-1118: a detail view being placed is a grey preview with no label, its profile not yet on the parent,
/// where the overlay keeps the plain solid circle.
#[gpui::test]
fn a_detail_views_preview_is_grey_with_the_parents_circle_plain(cx: &mut TestAppContext) {
    use noshape_model::drawing::ViewKind;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-detail-ghost");
    real_sheet(cx, window, &editor);
    let (base, centre) = cx.update(|cx| {
        let e = editor.read(cx);
        let v = e.current_sheet().views.iter().find(|v| matches!(v.kind, ViewKind::Base { .. })).expect("a base view");
        (v.id, v.position)
    });
    cx.update_window(window, |_, w, cx| {
        editor.update(cx, |e, cx| {
            e.set_tool(Tool::Detail { parent: Some(base), center: Some([0.0, 0.0]), radius: Some(0.005) }, cx);
            // Connected (qa wf23-09).
            e.sync_detail_dlg(w, cx);
            if let Some(d) = e.detail_dlg.as_mut() {
                d.style = 1;
            }
            e.cursor = [centre[0] + 80.0, centre[1]];
            e.update_preview(cx);
        })
    })
    .unwrap();
    draw(cx, window);
    cx.update(|cx| {
        let e = editor.read(cx);
        let id = e.placing_view().expect("the detail previewed");
        let v = e.preview.as_ref().and_then(|d| d.sheets.get(e.sheet)).and_then(|s| s.view(id)).cloned().expect("in the preview");
        // qa wf23-09 step 7: its boundary circle drawn, no label or "SCALE" line.
        assert!(v.hide_label && !v.scale_label_shown() && !v.detail_hide_profile, "no label or scale, the boundary drawn");
        assert!(e.overlay.tinted.iter().any(|(pts, rgb, _)| pts.len() > 60 && *rgb == [0, 0, 0, 255]), "the parent's plain solid circle");
        // qa wf23-09 step 7: a Connected detail's dashed line isn't drawn while it's placed.
        assert_eq!(v.detail_style, 1, "Connected");
        let b = e.built.as_ref().expect("built");
        let dashed: Vec<usize> = b.geometry.lines.iter().enumerate()
            .filter(|(_, l)| l.points.len() == 2 && l.style == noshape_model::drawing::sheet::LineStyle::Hidden && b.picks.get(l.pick as usize) == Some(&noshape_model::drawing::build::PickTarget::DetailCircle(id)))
            .map(|(i, _)| i)
            .collect();
        let hidden = e.hidden_lines(b);
        assert!(!dashed.is_empty() && dashed.iter().all(|i| hidden.iter().any(|r| r.contains(i))), "the connector hidden: {dashed:?} vs {hidden:?}");
    });
}

/// Live drawing-sysvars.json: a tool picks within Graebert's PICKBOX, 7 px (ours had 5): the Dimension tool lights an
/// edge 6 px off it, not 9 px off.
#[gpui::test]
fn a_tool_picks_an_edge_within_7_px(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::DimTool;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-pickbox");
    real_sheet(cx, window, &editor);
    let (mid, normal) = cx.update(|cx| {
        let e = editor.read(cx);
        let pl = e.built.as_ref().expect("built").placements.first().cloned().expect("a view");
        let g = e.geoms.get(&pl.id).cloned().expect("geometry");
        let len = |p: &[[f64; 2]]| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]);
        let edge = g.edges.iter().filter(|x| x.visible && x.points.len() == 2).max_by(|a, b| len(&a.points).total_cmp(&len(&b.points))).expect("a straight edge");
        let (a, b) = (pl.to_sheet(edge.points[0]), pl.to_sheet(edge.points[1]));
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        ([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0], [-(b[1] - a[1]) / l, (b[0] - a[0]) / l])
    });
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Dimension { kind: DimTool::Linear, picks: vec![] }, cx)));
    draw(cx, window);
    let edge = lit_at(cx, window, &editor, mid);
    assert!(matches!(edge, Some(Sel::Edge(..))), "on the edge: {edge:?}");
    let off = |cx: &mut TestAppContext, px: f64| {
        let mm = cx.update(|cx| editor.read(cx).tol_mm(px));
        [mid[0] + normal[0] * mm, mid[1] + normal[1] * mm]
    };
    for (px, lights) in [(6.0, true), (9.0, false)] {
        for sign in [1.0, -1.0] {
            let at = off(cx, sign * px);
            let lit = lit_at(cx, window, &editor, at);
            assert_eq!(lit == edge, lights, "{} px off the edge: lit {lit:?}", sign * px);
        }
    }
    // The hole table's X direction pick is the same PICKBOX (getIntersected for every tool), it had 5 px.
    let view = cx.update(|cx| editor.read(cx).built.as_ref().and_then(|b| b.placements.first().map(|p| p.id))).expect("a view");
    for (px, picks) in [(6.0, true), (9.0, false)] {
        let at = off(cx, px);
        let dir = cx.update(|cx| {
            editor.update(cx, |e, _| {
                e.cursor = at;
                e.straight_edge_dir_near(view)
            })
        });
        assert_eq!(dir.is_some(), picks, "X direction {px} px off the edge");
    }
}

/// Live2 drw-inspection-table-iso-scrolled: in an ISO drawing a linear dimension's value (drawn above its line) is
/// placed with its centre on the pointer, the line under it.
#[gpui::test]
fn an_iso_dimensions_value_lands_centred_on_the_pointer(cx: &mut TestAppContext) {
    use noshape_model::drawing::build::PickTarget;
    use noshape_scene::drawing_tools::DimTool;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-iso-value");
    real_sheet(cx, window, &editor);
    assert!(cx.update(|cx| !editor.read(cx).drawing.is_ansi()), "an ISO drawing");
    let (mid, normal) = cx.update(|cx| {
        let e = editor.read(cx);
        let pl = e.built.as_ref().expect("built").placements.first().cloned().expect("a view");
        let g = e.geoms.get(&pl.id).cloned().expect("geometry");
        let len = |p: &[[f64; 2]]| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]);
        // The lowest long horizontal edge of the first view: the value placed under it, clear of other views.
        let edge = g.edges.iter().filter(|x| x.visible && x.points.len() == 2 && (x.points[0][1] - x.points[1][1]).abs() < 1e-9 && len(&[pl.to_sheet(x.points[0]), pl.to_sheet(x.points[1])]) > 5.0).min_by(|a, b| pl.to_sheet(a.points[0])[1].total_cmp(&pl.to_sheet(b.points[0])[1])).expect("a horizontal edge");
        let (a, b) = (pl.to_sheet(edge.points[0]), pl.to_sheet(edge.points[1]));
        ([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0], [0.0, -1.0])
    });
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Dimension { kind: DimTool::Linear, picks: vec![] }, cx)));
    draw(cx, window);
    click_at(cx, window, &editor, mid, Modifiers::default());
    let tool = cx.update(|cx| format!("{:?}", editor.read(cx).tool));
    assert!(tool.contains("Line"), "the edge picked: {tool}");
    let at = [mid[0], mid[1] + normal[1] * 8.0];
    click_at(cx, window, &editor, at, Modifiers::default());
    let centre = cx.update(|cx| {
        let e = editor.read(cx);
        let sheet = e.current_sheet();
        let id = sheet.annotations.iter().find(|a| a.kind.is_dimension()).expect("the dimension placed").id;
        let b = e.built.as_ref().expect("built");
        let pts: Vec<[f64; 2]> = b.geometry.texts.iter().filter(|t| matches!(b.picks.get(t.pick as usize), Some(PickTarget::Annotation(x)) if *x == id)).flat_map(noshape_model::drawing::font::text_box).collect();
        let (lo, hi) = pts.iter().fold((f64::MAX, f64::MIN), |(lo, hi), p| (lo.min(p[1]), hi.max(p[1])));
        (lo + hi) / 2.0
    });
    assert!((centre - at[1]).abs() < 0.05, "the value's centre {centre:.2} on the pointer {:.2}", at[1]);
}

/// Live tables-1118 (h-stack; behaviours 1482): a hovered table keeps its ink black (no hover tint on its lines or
/// text); its look is the grey rows, the hovered row or cell darker, and a tan frame.
#[gpui::test]
fn a_hovered_table_keeps_its_ink_and_shades_the_cell_under_the_pointer(cx: &mut TestAppContext) {
    use noshape_render::state;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-table-hover");
    real_sheet(cx, window, &editor);
    let id = cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let id = e.current_sheet().tables.iter().map(|t| t.id).max().unwrap_or(0) + 1;
            e.edit_sheet("Table", cx, |s| {
                s.tables.push(noshape_model::drawing::Table::new(id, noshape_model::drawing::TableKind::General { cells: vec![vec!["a".into(), "b".into()], vec!["c".into(), "d".into()]], title: None, header: false }, [60.0, 200.0]));
            });
            id
        })
    });
    draw(cx, window);
    let (centre, picks) = cx.update(|cx| {
        let e = editor.read(cx);
        let b = e.built.as_ref().expect("built");
        let l = b.table_layout(id).expect("the table laid out");
        let centre = [(l.xs[0] + l.xs[1]) / 2.0, (l.ys[0] + l.ys[1]) / 2.0];
        let picks: Vec<u32> = b.picks.iter().enumerate().filter(|(_, p)| matches!(p, noshape_model::drawing::build::PickTarget::Table(t) if *t == id)).map(|(i, _)| i as u32).collect();
        (centre, picks)
    });
    let lit = lit_at(cx, window, &editor, centre);
    assert_eq!(lit, Some(Sel::Table(id)), "the table is under the pointer");
    let (tinted, tables) = cx.update(|cx| {
        let e = editor.read(cx);
        let states = e.build_scene().states;
        (picks.iter().any(|p| states.get(*p as usize).is_some_and(|s| s & (state::HOVER | state::SELECTED) != 0)), e.lit_tables())
    });
    assert!(!tinted, "its ink keeps its colour");
    assert_eq!(tables, vec![(id, Some((0, 0)))], "the table and the cell under the pointer are shaded");
}

/// Live drwm-4b b1 / b2: a BOM's hovered header goes #e2e2e2 like a hovered row (the body #f1f1f1); a body row
/// hovered, the header stays #ebebeb.
#[gpui::test]
fn a_hovered_bom_header_shades_like_a_row(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-bom-header-hover");
    real_sheet(cx, window, &editor);
    let id = cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let id = e.current_sheet().tables.iter().map(|t| t.id).max().unwrap_or(0) + 1;
            let view = e.current_sheet().views[0].id;
            let kind = noshape_model::drawing::TableKind::Bom { view, structured: false, top_level: false, bottom_to_top: false, overrides: Vec::new(), default_template: true, source: None, config: None };
            e.edit_sheet("BOM table", cx, |s| s.tables.push(noshape_model::drawing::Table::new(id, kind, [60.0, 200.0])));
            id
        })
    });
    draw(cx, window);
    // A text of row `r`: its pick and middle (the pointer put there).
    let row = |cx: &mut TestAppContext, r: usize| {
        cx.update(|cx| {
            let b = editor.read(cx).built.clone().expect("built");
            let l = b.table_layout(id).expect("the BOM laid out");
            let r = l.title as usize + r;
            let (lo, hi) = (l.ys[r + 1].min(l.ys[r]), l.ys[r + 1].max(l.ys[r]));
            b.geometry
                .texts
                .iter()
                .filter(|t| matches!(b.picks.get(t.pick as usize), Some(noshape_model::drawing::build::PickTarget::Table(x)) if *x == id))
                .map(|t| {
                    let pts = noshape_model::drawing::font::text_box(t);
                    let n = pts.len().max(1) as f64;
                    (t.pick, [pts.iter().map(|p| p[0]).sum::<f64>() / n, pts.iter().map(|p| p[1]).sum::<f64>() / n])
                })
                .find(|(_, c)| (lo..=hi).contains(&c[1]))
                .expect("a text in the row")
        })
    };
    let fills = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let scene = editor.read(cx).build_scene();
            let has = |c: u32| scene.instances.iter().any(|i| i.layer == -1 && i.color == crate::theme::lin(c));
            (has(0xe2e2e2), has(0xebebeb), has(0xf1f1f1))
        })
    };
    let hover = |cx: &mut TestAppContext, at: Option<(u32, [f64; 2])>| {
        cx.update(|cx| editor.update(cx, |e, _| {
            e.hover = at.map(|(p, _)| p);
            if let Some((_, c)) = at {
                e.cursor = c;
            }
        }))
    };
    let header = row(cx, 0);
    hover(cx, Some(header));
    assert_eq!(fills(cx), (true, false, true), "the header hovered: it is the darker row, no #ebebeb header");
    let body = row(cx, 1);
    hover(cx, Some(body));
    assert_eq!(fills(cx), (true, true, false), "a body row hovered: it is darker, the header #ebebeb");
    // Selected with the pointer away: its frame, no fills (b5); a selected cell: no table look until hovered (b3, b4).
    cx.update(|cx| editor.update(cx, |e, _| e.selection = vec![Sel::Table(id)]));
    hover(cx, None);
    assert_eq!(fills(cx), (false, false, false), "selected, the pointer away: the rows white");
    // Its two middle grips are 10 x 10 px squares (qa DRW-TABLE-MID-HANDLES, workflow 10 s6-8).
    let grips = cx.update(|cx| {
        let e = editor.read(cx);
        let mut o = crate::drawing_scene::Overlay::default();
        e.table_grip_overlay(&mut o);
        let px = e.zoom;
        o.tinted.iter().map(|(pts, _, w)| (((pts[1][0] - pts[0][0]) * px).round(), *w)).collect::<Vec<_>>()
    });
    assert_eq!(grips, vec![(10.0, 10.0); 2], "two 10 x 10 squares");
    // On its corner dot just outside it (live workflows-1123 10 s6-7): white; its right-click menu open (s8): filled.
    let corner = cx.update(|cx| {
        let built = editor.read(cx).built.clone().expect("built");
        let l = built.table_layout(id).expect("laid out");
        [l.xs[l.xs.len() - 1] + 0.4, l.ys.iter().fold(f64::MIN, |a, y| a.max(*y)) + 0.4]
    });
    hover(cx, Some((header.0, corner)));
    assert_eq!(fills(cx), (false, false, false), "on the corner dot: the rows white");
    cx.update(|cx| editor.update(cx, |e, _| {
        e.hover = None;
        e.menu_table = Some(id);
        e.pointer_off = true;
    }));
    assert_eq!(fills(cx), (false, true, true), "its menu open: the table's fills");
    cx.update(|cx| editor.update(cx, |e, _| {
        e.menu_table = None;
        e.pointer_off = false;
    }));
    assert_eq!(cx.update(|cx| editor.read(cx).lit_tables()), vec![(id, None)]);
    cx.update(|cx| editor.update(cx, |e, _| e.cell_sel = Some(crate::drawing_cells::CellSel { table: id, a: (1, 0), b: (1, 0) })));
    assert_eq!(cx.update(|cx| editor.read(cx).lit_tables()), vec![], "a selected cell: no frame");
    hover(cx, Some(body));
    let lit = cx.update(|cx| editor.read(cx).lit_tables());
    assert!(matches!(lit.as_slice(), [(t, Some((1, _)))] if *t == id), "hovered again: its look is back: {lit:?}");
}

/// Live cferr-bomclk-1118 (b): one click on a BOM cell selects that cell (blue) and opens the floating Cell panel for
/// its formats, the table still selected; a double-click is the same, the cell not typed in.
#[gpui::test]
fn a_click_on_a_bom_cell_opens_the_cell_panel_and_a_double_click_adds_nothing(cx: &mut TestAppContext) {
    use gpui_kit::{MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent};
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-bom-cell");
    real_sheet(cx, window, &editor);
    let id = cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let id = e.current_sheet().tables.iter().map(|t| t.id).max().unwrap_or(0) + 1;
            let view = e.current_sheet().views[0].id;
            let kind = noshape_model::drawing::TableKind::Bom { view, structured: false, top_level: false, bottom_to_top: false, overrides: Vec::new(), default_template: true, source: None, config: None };
            e.edit_sheet("BOM table", cx, |s| s.tables.push(noshape_model::drawing::Table::new(id, kind, [60.0, 200.0])));
            id
        })
    });
    draw(cx, window);
    let cell = cx.update(|cx| {
        let l = editor.read(cx).built.as_ref().expect("built").table_layout(id).expect("the BOM laid out");
        let first = l.title as usize + 1;
        [(l.xs[0] + l.xs[1]) / 2.0, (l.ys[first] + l.ys[first + 1]) / 2.0]
    });
    let at = at_window(cx, &editor, cell);
    let press = |cx: &mut TestAppContext, counts: std::ops::RangeInclusive<usize>| {
        cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
            e.on_mouse_move(&MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() }, w, cx);
            for n in counts {
                e.on_mouse_down(&MouseDownEvent { button: MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: n, first_mouse: false }, w, cx);
                e.on_mouse_up(&MouseUpEvent { button: MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: n }, w, cx);
            }
        }))
        .unwrap();
        draw(cx, window);
        cx.update(|cx| {
            let e = editor.read(cx);
            (e.cell_sel.map(|c| (c.table, c.a, c.b)), e.selection.clone(), e.cell_panel.is_some(), e.panel.is_none())
        })
    };
    let one = press(cx, 1..=1);
    assert_eq!(one, (Some((id, (1, 0), (1, 0))), vec![Sel::Table(id)], true, true), "one click: the cell, the table, the Cell panel, no editor");
    // The pointer still on it: the table's tan hover frame with the blue cell (live cferr-bomclk-1118, drw-hover-1122
    // sh-tablecell); Esc drops the cell and the hover frame stays (cferr-bomclk-1118 b7).
    let lit = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).lit_tables().into_iter().map(|(t, _)| t).collect::<Vec<_>>());
    assert_eq!(lit(cx), vec![id], "clicked, the pointer on it: the table's hover look");
    cx.update(|cx| editor.update(cx, |e, cx| e.cancel(cx)));
    draw(cx, window);
    assert_eq!(cx.update(|cx| editor.read(cx).cell_sel.map(|c| c.table)), None, "Esc drops the cell");
    assert_eq!(lit(cx), vec![id], "after Esc, the pointer on it: the hover frame stays");
    cx.executor().advance_clock(std::time::Duration::from_millis(600));
    assert_eq!(press(cx, 1..=2), one, "a double-click: the same");
    // An empty click keeps the cell (live drwm-4b b7, drwm-6 c4c).
    cx.executor().advance_clock(std::time::Duration::from_millis(600));
    let away = cx.update(|cx| [editor.read(cx).current_sheet().size.size_mm().0 - 4.6, 19.0]);
    click_at(cx, window, &editor, away, Modifiers::default());
    assert_eq!(cx.update(|cx| editor.read(cx).cell_sel.map(|c| (c.table, c.a))), Some((id, (1, 0))), "an empty click keeps the cell");
}

/// Live drw-hover-1122 h-tablecell: a hovered table that isn't selected shows the selected one's grips (its anchor
/// corner black, the other corners tan, the resize squares); the pointer away, none.
#[gpui::test]
fn a_hovered_table_shows_its_grips(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-table-hover-grips");
    real_sheet(cx, window, &editor);
    let id = cx.update(|cx| editor.update(cx, |e, cx| {
        let id = e.current_sheet().tables.iter().map(|t| t.id).max().unwrap_or(0) + 1;
        let view = e.current_sheet().views[0].id;
        let kind = noshape_model::drawing::TableKind::Bom { view, structured: false, top_level: false, bottom_to_top: false, overrides: Vec::new(), default_template: true, source: None, config: None };
        e.edit_sheet("BOM table", cx, |s| s.tables.push(noshape_model::drawing::Table::new(id, kind, [60.0, 200.0])));
        e.selection.clear();
        id
    }));
    draw(cx, window);
    let cell = cx.update(|cx| {
        let l = editor.read(cx).built.as_ref().expect("built").table_layout(id).expect("the BOM laid out");
        let first = l.title as usize + 1;
        [(l.xs[0] + l.xs[1]) / 2.0, (l.ys[first] + l.ys[first + 1]) / 2.0]
    });
    let grips = |cx: &mut TestAppContext| cx.update(|cx| {
        let mut o = crate::drawing_scene::Overlay::default();
        editor.read(cx).table_grip_overlay(&mut o);
        (o.dots.iter().filter(|(_, c)| *c == [0, 0, 0, 255]).count(), o.dots.len(), o.tinted.len())
    });
    let hover = |cx: &mut TestAppContext, s: [f64; 2]| {
        use gpui_kit::MouseMoveEvent;
        let at = at_window(cx, &editor, s);
        cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.on_mouse_move(&MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() }, w, cx))).unwrap();
        draw(cx, window);
        cx.update(|cx| editor.read(cx).hovered_table())
    };
    assert_eq!(hover(cx, cell), Some(id), "the table lit");
    let (black, dots, squares) = grips(cx);
    assert_eq!((black, dots), (1, 4), "one black anchor dot, three tan corners");
    assert!(squares > 0, "its resize squares");
    let away = empty_sheet_point(cx, window, &editor);
    assert_eq!(hover(cx, away), None, "the pointer away");
    assert_eq!(grips(cx), (0, 0, 0), "the pointer away: none");
}

/// Live2 bomsel-1118 (tables-1118 d3): the BOM table tool places the table on one click (no ✓); the panel closes and
/// the table stays selected.
#[gpui::test]
fn the_bom_tool_places_on_one_click_and_keeps_the_table_selected(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-bom-place");
    real_sheet(cx, window, &editor);
    let empty = empty_sheet_point(cx, window, &editor);
    let placed = cx.update(|cx| {
        editor.update(cx, |e, cx| {
            // (The drawing's Part Studio stands in for an assembly: the tool lists assemblies only.)
            e.sources.values_mut().for_each(|s| s.assembly = true);
            e.tool = Tool::Table { kind: noshape_scene::drawing_tools::TableTool::Bom, view: None, origin: None };
            e.sync_table_dlg();
            assert!(e.table_dlg.is_some(), "the BOM table panel is open");
            e.cursor = empty;
            assert!(e.table_dlg_click(cx), "the click is the tool's");
            let id = e.current_sheet().tables.iter().map(|t| t.id).max().expect("a table placed");
            (id, e.selection.clone(), e.table_dlg.is_none(), matches!(e.tool, Tool::Select))
        })
    });
    assert_eq!(placed.1, vec![Sel::Table(placed.0)], "the placed table is selected");
    assert!(placed.2 && placed.3, "the panel closed and Select is back");
    let after_esc = cx.update(|cx| editor.update(cx, |e, cx| {
        e.cancel(cx);
        e.selection.clone()
    }));
    assert_eq!(after_esc, vec![Sel::Table(placed.0)], "Esc keeps it selected");
}

/// Live keys-1118 (hov-measure): the drawing's bottom right has a Measure button, "Measure ([)"; it turns Measure on
/// and off as `[` does.
#[gpui::test]
fn the_measure_button_turns_measure_on_and_off(cx: &mut TestAppContext) {
    let (window, editor) = drawing(cx, "feel-measure-button");
    real_sheet(cx, window, &editor);
    let on = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).measure.is_some());
    assert!(!on(cx));
    super::press(cx, window, "dr-measure");
    assert!(on(cx), "pressed: Measure on");
    super::press(cx, window, "dr-measure");
    assert!(!on(cx), "again: off");
}

/// Live hm1224-drw-dimdrag2 (two takes; 5 px in hm1224-drw-dimdrag too): a dimension's text moves from 8 px of drag (6 px
/// is a click, which selects it); no hold needed.
#[gpui::test]
fn a_dimension_moves_from_8_px_and_6_px_is_a_click(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    DIMENSIONED.set(true);
    let (window, editor) = drawing(cx, "feel-dim-drag");
    DIMENSIONED.set(false);
    real_sheet(cx, window, &editor);
    let id = cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().find(|a| a.kind.is_dimension()).map(|a| a.id)).expect("a dimension");
    let at = cx.update(|cx| {
        let e = editor.read(cx);
        let (b, picks) = (e.built.clone().expect("built"), e.picks_of(Sel::Annotation(id)));
        let t = b.geometry.texts.iter().find(|t| picks.contains(&t.pick)).expect("its text");
        let q = noshape_model::drawing::font::text_box(t);
        [q.iter().map(|p| p[0]).sum::<f64>() / 4.0, q.iter().map(|p| p[1]).sum::<f64>() / 4.0]
    });
    let state = |cx: &mut TestAppContext| cx.update(|cx| format!("{:?}", editor.read(cx).current_sheet().annotations.iter().find(|a| a.id == id).expect("the dimension")));
    for (dx, moves) in [(6.0, false), (8.0, true)] {
        cx.update(|cx| editor.update(cx, |e, _| e.selection.clear()));
        cx.executor().advance_clock(std::time::Duration::from_millis(600));
        let before = state(cx);
        let p = at_window(cx, &editor, at);
        let q = p + Point::new(px(0.), px(-dx));
        let mut v = VisualTestContext::from_window(window, cx);
        v.simulate_mouse_move(p, None, Modifiers::default());
        v.simulate_mouse_down(p, MouseButton::Left, Modifiers::default());
        v.simulate_mouse_move(q, Some(MouseButton::Left), Modifiers::default());
        v.simulate_mouse_up(q, MouseButton::Left, Modifiers::default());
        draw(cx, window);
        let (after, sel) = (state(cx), cx.update(|cx| editor.read(cx).selection.clone()));
        assert_eq!(after != before, moves, "{dx} px: moved");
        if moves {
            cx.update(|cx| editor.update(cx, |e, cx| e.doc.update(cx, |d, cx| d.undo(cx))));
            draw(cx, window);
        } else {
            assert_eq!(sel, vec![Sel::Annotation(id)], "{dx} px: a click, the dimension selected");
        }
    }
}

/// Live drw-styles-dimension s26-30 (behaviours "qa5 ADV4": Wt spinboxes ignore Esc): a value typed in the Styles
/// panel's Text gap is set on Enter, the field keeps the focus, and Esc after it leaves the dimension selected; leaving
/// the field after that adds no second undo step.
#[gpui::test]
fn a_styles_text_gap_is_set_on_enter_and_esc_after_it_keeps_the_dimension_selected(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    DIMENSIONED.set(true);
    let (window, editor) = drawing(cx, "feel-styles-gap");
    DIMENSIONED.set(false);
    real_sheet(cx, window, &editor);
    let id = cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().find(|a| a.kind.is_dimension()).map(|a| a.id)).expect("a dimension");
    cx.update(|cx| {
        editor.update(cx, |e, cx| {
            e.selection = vec![Sel::Annotation(id)];
            e.right_panel = Some(crate::drawing_panels::RightPanel::Styles);
            cx.notify();
        })
    });
    draw(cx, window);
    let field = cx.update(|cx| editor.read(cx).styles_gap[0].as_ref().map(|g| g.1.clone())).expect("the Text gap field");
    cx.update_window(window, |_, w, cx| w.focus(&field.focus_handle(cx), cx)).unwrap();
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_keystrokes("secondary-a");
    v.simulate_input("0.2");
    v.simulate_keystrokes("enter");
    draw(cx, window);
    let gap = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().find(|a| a.id == id).and_then(|a| a.style.as_ref()).and_then(|s| s.text_gap));
    let unit = cx.update(|cx| noshape_model::drawing::format::length_units(&editor.read(cx).drawing, &noshape_model::drawing::DimFormat::default()).meters() * 1000.0);
    assert!(gap(cx).is_some_and(|g| (g - 0.2 * unit).abs() < 1e-9), "Enter sets the gap: {:?}", gap(cx));
    assert!(cx.update_window(window, |_, w, cx| field.focus_handle(cx).is_focused(w)).unwrap(), "the field keeps the focus");
    VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
    draw(cx, window);
    assert_eq!(cx.update(|cx| editor.read(cx).selection.clone()), vec![Sel::Annotation(id)], "Esc keeps the dimension selected");
    cx.update_window(window, |_, w, cx| {
        let f = editor.read(cx).focus.clone();
        w.focus(&f, cx)
    })
    .unwrap();
    draw(cx, window);
    cx.update(|cx| editor.update(cx, |e, cx| e.doc.update(cx, |d, cx| d.undo(cx))));
    draw(cx, window);
    assert_eq!(gap(cx), None, "one undo takes the gap back: leaving the field added no step");
}

/// Live2 drw-hatch-panel-tips s14 (behaviours "studios (11-17, low)"): in Hatch region with Corner rectangle on, the
/// first Esc ends the profile tool and the panel stays; the second closes it.
#[gpui::test]
fn esc_in_hatch_region_ends_its_profile_tool_first_then_closes_the_panel(cx: &mut TestAppContext) {
    let (window, editor) = drawing(cx, "feel-hatch-esc");
    cx.update_window(window, |_, w, cx| {
        editor.update(cx, |e, cx| {
            e.open_hatch_dialog(None, w, cx);
            e.hatch_profile_tool(crate::drawing_sketch::SkTool::CornerRect, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    let state = |cx: &mut TestAppContext| cx.update(|cx| (editor.read(cx).hatch_dlg.is_some(), matches!(editor.read(cx).tool, Tool::Sketch { .. })));
    assert_eq!(state(cx), (true, true), "Hatch region open, Corner rectangle on");
    cx.update(|cx| editor.update(cx, |e, cx| e.cancel(cx)));
    assert_eq!(state(cx), (true, false), "the first Esc ends the tool, the panel stays");
    cx.update(|cx| editor.update(cx, |e, cx| e.cancel(cx)));
    assert_eq!(state(cx), (false, false), "the second closes the panel");
}

/// Live hm1227-drw-panelchain (seventeen tools one after the other, two takes): each click leaves exactly one panel, the
/// clicked tool's; here each tool after each other one. Hm1227-drw-panelown: the running tool's own button closes its panel
/// and leaves no tool.
#[gpui::test]
fn a_tool_started_over_anothers_panel_leaves_only_its_own(cx: &mut TestAppContext) {
    let (window, editor) = drawing(cx, "feel-panel-chain");
    const TOOLS: [(&str, &str); 18] = [
        ("Hatch region", "hatch"),
        ("Datum", "datum"),
        ("Geometric tolerance", "gdt"),
        ("Surface finish symbol", "finish"),
        ("Weld symbol", "weld"),
        ("Section view", "section"),
        ("Detail view", "detail"),
        ("Insert view", "insert"),
        ("Table", "table grid"),
        ("Hole table", "hole table"),
        ("Insert BOM", "table"),
        ("Custom table", "custom table"),
        ("Crop view", "crop"),
        ("Break view", "break"),
        ("Format painter", "painter"),
        ("Callout", "callout"),
        ("Inspection item", "inspection"),
        // (No panel before it is placed.)
        ("Note", ""),
    ];
    let start = |cx: &mut TestAppContext, tool: &str| {
        let run = crate::drawing_keys::SHORTCUT_CATALOGUE.iter().find(|t| t.0 == tool).unwrap_or_else(|| panic!("no {tool}")).2;
        cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| run(e, w, cx))).unwrap();
        draw(cx, window);
    };
    let panels = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let e = editor.read(cx);
            let all = [
                ("hatch", e.hatch_dlg.is_some()),
                ("datum", e.datum_dlg.is_some()),
                ("gdt", e.gdt_dlg.is_some()),
                ("finish", matches!(e.panel, Some(Panel::SurfaceFinish { .. }))),
                ("note", matches!(e.panel, Some(Panel::Note { .. }))),
                ("weld", e.weld_dlg.is_some()),
                ("section", e.section_dlg.is_some()),
                ("detail", e.detail_dlg.is_some()),
                ("insert", e.insert.panel),
                ("table grid", e.table_tool.is_some()),
                ("hole table", e.hole_dlg.is_some()),
                ("table", e.table_dlg.is_some()),
                ("custom table", e.custom_tables.dlg.is_some()),
                ("crop", e.crop_dlg.is_some()),
                ("break", e.break_dlg.is_some()),
                ("painter", e.painter.is_some()),
                ("callout", e.callout_dlg.is_some()),
                ("inspection", e.inspection.is_some()),
            ];
            all.into_iter().filter(|p| p.1).map(|p| p.0).collect::<Vec<_>>().join(" + ")
        })
    };
    let mut wrong = Vec::new();
    for (first, _) in TOOLS {
        for (second, own) in TOOLS.into_iter().filter(|t| t.0 != first) {
            start(cx, first);
            start(cx, second);
            let open = panels(cx);
            if open != own {
                wrong.push(format!("{second} after {first}: {open:?}"));
            }
            cx.update(|cx| (0..4).for_each(|_| editor.update(cx, |e, cx| e.cancel(cx))));
            draw(cx, window);
            assert_eq!(panels(cx), "", "{second} left with Escape");
        }
    }
    assert!(wrong.is_empty(), "{} of {} pairs: {wrong:#?}", wrong.len(), TOOLS.len() * (TOOLS.len() - 1));
    for (tool, _) in TOOLS.into_iter().filter(|t| ["Hatch region", "Callout", "Note", "Table", "Section view", "Datum"].contains(&t.0)) {
        start(cx, tool);
        start(cx, tool);
        assert_eq!(panels(cx), "", "{tool}'s own button again");
        assert!(cx.update(|cx| matches!(editor.read(cx).tool, Tool::Select)), "{tool}'s own button again leaves no tool");
    }
}

/// Live hm1227-drw-panelchain's rule for what the tool before had begun: a hatch with a region picked is made (Escape
/// drops it), a note typed but not placed is dropped.
#[gpui::test]
fn a_tool_started_over_another_makes_its_picked_hatch_and_drops_its_typed_note(cx: &mut TestAppContext) {
    SETUP.set(Some(|ctx, dw| {
        call(ctx, "drawing_sketch", json!({ "drawing": dw, "tool": "corner_rectangle", "picks": [[100, 240], [140, 270]] }));
    }));
    let (window, editor) = drawing(cx, "feel-panel-leave");
    let hatches = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).current_sheet().sketch.hatches.len());
    let pick_region = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| {
            editor.update(cx, |e, cx| {
                e.open_hatch_dialog(None, w, cx);
                e.cursor = [120.0, 255.0];
                e.hatch_click(w, cx);
                assert_eq!(e.hatch_dlg.as_ref().map(|d| d.profiles.len()), Some(1), "the rectangle picked");
            })
        })
        .unwrap();
        draw(cx, window);
    };
    pick_region(cx);
    cx.update(|cx| editor.update(cx, |e, cx| e.cancel(cx)));
    assert_eq!(hatches(cx), 0, "Escape drops it");
    pick_region(cx);
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Balloon { anchor: None }, cx)));
    draw(cx, window);
    assert_eq!(hatches(cx), 1, "Callout makes it");
    assert!(cx.update(|cx| editor.read(cx).hatch_dlg.is_none() && editor.read(cx).callout_dlg.is_some()), "only Callout's panel");
    pick_region(cx);
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_hatch_dialog(None, w, cx))).unwrap();
    draw(cx, window);
    assert_eq!(hatches(cx), 2, "its own button makes it too");
    assert!(cx.update(|cx| editor.read(cx).hatch_dlg.is_none() && matches!(editor.read(cx).tool, Tool::Select)), "and closes the panel");

    let before = cx.update(|cx| editor.read(cx).current_sheet().annotations.len());
    cx.update_window(window, |_, w, cx| {
        editor.update(cx, |e, cx| {
            e.set_tool(Tool::Note, cx);
            e.open_note_panel(None, [60.0, 40.0], w, cx);
            let Some(Panel::Note { input, .. }) = &e.panel else { panic!("no note editor") };
            input.clone().update(cx, |i, cx| i.set_value("MATRIX", w, cx));
        })
    })
    .unwrap();
    draw(cx, window);
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_hatch_dialog(None, w, cx))).unwrap();
    draw(cx, window);
    let left = cx.update(|cx| (editor.read(cx).panel.is_some(), editor.read(cx).hatch_dlg.is_some(), editor.read(cx).current_sheet().annotations.len()));
    assert_eq!(left, (false, true, before), "the note's editor and text gone, Hatch region's panel open");
}

/// Live hm1228-drw-panelsketch, -panelrect: the toolbar's Line and Corner rectangle close Hatch region as every other tool
/// does, a picked region made; the panel's own rectangle leaves it open.
#[gpui::test]
fn the_toolbars_sketch_tools_close_hatch_region_and_make_its_pick(cx: &mut TestAppContext) {
    SETUP.set(Some(|ctx, dw| {
        call(ctx, "drawing_sketch", json!({ "drawing": dw, "tool": "corner_rectangle", "picks": [[100, 240], [140, 270]] }));
    }));
    let (window, editor) = drawing(cx, "feel-hatch-toolbar-sketch");
    let state = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let e = editor.read(cx);
            (e.hatch_dlg.is_some(), matches!(e.tool, Tool::Sketch { .. }), e.current_sheet().sketch.hatches.len())
        })
    };
    let mut made = 0;
    for tool in ["Line", "Corner rectangle"] {
        let run = crate::drawing_keys::SHORTCUT_CATALOGUE.iter().find(|t| t.0 == tool).expect("the tool").2;
        for pick in [false, true] {
            cx.update_window(window, |_, w, cx| {
                editor.update(cx, |e, cx| {
                    e.open_hatch_dialog(None, w, cx);
                    if pick {
                        e.cursor = [120.0, 255.0];
                        e.hatch_click(w, cx);
                    }
                })
            })
            .unwrap();
            draw(cx, window);
            cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| run(e, w, cx))).unwrap();
            draw(cx, window);
            made += usize::from(pick);
            assert_eq!(state(cx), (false, true, made), "{tool}, a region picked: {pick}");
            cx.update(|cx| (0..3).for_each(|_| editor.update(cx, |e, cx| e.cancel(cx))));
            assert_eq!(state(cx), (false, false, made), "{tool} left with Escape, a region picked: {pick}");
        }
    }
}

/// Live hm1228-drw-paneledit3 and -paneleditsec: Callout clicked over an Edit panel closes it; a changed hatch and section
/// keep the change, a weld symbol drops it. Escape drops each. A panel with nothing changed leaves no step to undo.
#[gpui::test]
fn a_tool_started_over_an_edit_panel_keeps_a_hatchs_and_a_sections_change_and_drops_a_welds(cx: &mut TestAppContext) {
    use noshape_model::drawing::{AnnotationKind, ViewKind};
    SUGGESTED.set(true);
    SETUP.set(Some(|ctx, dw| {
        let g = call(ctx, "drawing_get", json!({ "drawing": dw }));
        let num = |v: &Value| v.as_f64().unwrap_or(0.0);
        let front = g["views"].as_array().and_then(|v| v.iter().find(|v| v["orientation"] == "front").cloned()).expect("Front");
        let (lo, hi) = (&front["bounds"]["min"], &front["bounds"]["max"]);
        let c = [(num(&lo[0]) + num(&hi[0])) / 2.0, (num(&lo[1]) + num(&hi[1])) / 2.0];
        call(ctx, "drawing_section_view", json!({ "drawing": dw, "parent": front["id"], "point": c, "position": [num(&hi[0]) + 60.0, c[1]] }));
        let corner = front["edges"].as_array().and_then(|e| e.iter().find(|e| e["type"] == "line").cloned()).expect("an edge")["b"].clone();
        let at = [num(&corner[0]) + 20.0, num(&corner[1]) + 25.0];
        call(ctx, "drawing_weld", json!({ "drawing": dw, "target": corner, "position": at, "spec": { "arrow": { "symbol": "fillet", "size": "5" } } }));
        call(ctx, "drawing_sketch", json!({ "drawing": dw, "tool": "corner_rectangle", "picks": [[100, 240], [140, 270]] }));
        call(ctx, "drawing_hatch_region", json!({ "drawing": dw, "points": [[120, 255]] }));
    }));
    let (window, editor) = drawing(cx, "feel-edit-panel-leave");
    let (section, weld, hatch) = cx.update(|cx| {
        let s = editor.read(cx).current_sheet().clone();
        (
            s.views.iter().find(|v| matches!(v.kind, ViewKind::Section { .. })).expect("the section").id,
            s.annotations.iter().find(|a| matches!(a.kind, AnnotationKind::Weld { .. })).expect("the weld symbol").id,
            s.sketch.hatches[0].id,
        )
    });
    // The hatch's scale, the section's Show cut geometry only, the weld symbol's All around.
    let kept = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let s = editor.read(cx).current_sheet();
            let around = s.annotations.iter().find(|a| a.id == weld).is_some_and(|a| matches!(&a.kind, AnnotationKind::Weld { spec, .. } if spec.all_around));
            (s.sketch.hatches[0].scale, s.view(section).expect("the section").cut_only, around)
        })
    };
    let head = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).doc.read(cx).session.head().expect("a head"));
    let edit = |cx: &mut TestAppContext, panel: usize, change: bool| {
        cx.update_window(window, |_, w, cx| {
            editor.update(cx, |e, cx| match panel {
                0 => {
                    e.open_hatch_dialog(Some(hatch), w, cx);
                    if change {
                        let scale = e.hatch_dlg.as_ref().expect("Edit hatch").scale.clone();
                        scale.update(cx, |i, cx| i.set_value("3", w, cx));
                    }
                }
                1 => {
                    e.open_section_edit(section, w, cx);
                    e.section_edit.as_mut().expect("Edit section").cut_only |= change;
                }
                _ => {
                    e.open_weld_edit(weld, w, cx);
                    e.weld_dlg.as_mut().expect("the weld symbol's panel").spec.all_around |= change;
                }
            })
        })
        .unwrap();
        draw(cx, window);
    };
    let callout = |cx: &mut TestAppContext| {
        cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Balloon { anchor: None }, cx)));
        draw(cx, window);
        cx.update(|cx| {
            let e = editor.read(cx);
            assert!(e.callout_dlg.is_some() && e.hatch_dlg.is_none() && e.section_edit.is_none() && e.weld_dlg.is_none(), "only Callout's panel");
        });
        cx.update(|cx| (0..3).for_each(|_| editor.update(cx, |e, cx| e.cancel(cx))));
        draw(cx, window);
    };
    let as_made = (1.0, false, false);
    assert_eq!(kept(cx), as_made);
    let start = head(cx);
    for panel in 0..3 {
        edit(cx, panel, false);
        callout(cx);
        assert!(head(cx) == start, "panel {panel} left unchanged: nothing to undo");
        edit(cx, panel, true);
        cx.update(|cx| (0..3).for_each(|_| editor.update(cx, |e, cx| e.cancel(cx))));
        draw(cx, window);
    }
    assert_eq!(kept(cx), as_made, "Escape drops each change");
    assert!(head(cx) == start, "nothing changed: nothing to undo");
    for (panel, after) in [(0, (3.0, false, false)), (1, (3.0, true, false)), (2, (3.0, true, false))] {
        edit(cx, panel, true);
        callout(cx);
        assert_eq!(kept(cx), after, "panel {panel} left for Callout");
    }
}

/// Live hm1228-drw-paneledit4: Callout clicked over Edit hatch section... with a region's Scale changed keeps the change
/// (a region only picked leaves no step to undo); over the panel of a weld symbol just placed, the symbol stays without
/// the All around ticked since.
#[gpui::test]
fn a_tool_started_over_a_sections_hatch_keeps_its_change_and_over_a_placed_weld_drops_the_tick(cx: &mut TestAppContext) {
    use noshape_model::drawing::{AnnotationKind, ViewKind, views};
    SUGGESTED.set(true);
    SETUP.set(Some(|ctx, dw| {
        let g = call(ctx, "drawing_get", json!({ "drawing": dw }));
        let num = |v: &Value| v.as_f64().unwrap_or(0.0);
        let front = g["views"].as_array().and_then(|v| v.iter().find(|v| v["orientation"] == "front").cloned()).expect("Front");
        let (lo, hi) = (&front["bounds"]["min"], &front["bounds"]["max"]);
        let c = [(num(&lo[0]) + num(&hi[0])) / 2.0, (num(&lo[1]) + num(&hi[1])) / 2.0];
        call(ctx, "drawing_section_view", json!({ "drawing": dw, "parent": front["id"], "point": c, "position": [num(&hi[0]) + 60.0, c[1]] }));
    }));
    let (window, editor) = drawing(cx, "feel-section-hatch-leave");
    let (section, region) = cx.update(|cx| {
        let e = editor.read(cx);
        let id = e.current_sheet().views.iter().find(|v| matches!(v.kind, ViewKind::Section { .. })).expect("the section").id;
        let regions = e.section_regions_of(id).expect("the cut's regions");
        let outer = &regions[0].0;
        let span = |k: usize| outer.iter().fold((f64::MAX, f64::MIN), |(lo, hi), p| (lo.min(p[k]), hi.max(p[k])));
        let ((x0, x1), (y0, y1)) = (span(0), span(1));
        let grid = (1..400).map(|i| [x0 + (x1 - x0) * (i % 20) as f64 / 20.0, y0 + (y1 - y0) * (i / 20) as f64 / 20.0]);
        let inside = grid.into_iter().find(|p| views::section_region_at(&regions, *p) == Some(0)).expect("a point in the cut");
        (id, e.placement(id).expect("the section's place").to_sheet(inside))
    });
    let head = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).doc.read(cx).session.head().expect("a head"));
    let pick_region = |cx: &mut TestAppContext, scale: Option<&'static str>| {
        cx.update_window(window, |_, w, cx| {
            editor.update(cx, |e, cx| {
                e.open_section_hatch_dialog(w, cx);
                e.cursor = region;
                assert!(e.hatch_click(w, cx));
                let d = e.hatch_dlg.as_ref().expect("Edit hatch");
                assert_eq!(d.sections.as_ref().map(Vec::len), Some(1), "the region is picked");
                let field = d.scale.clone();
                let shown = field.read(cx).value().to_string();
                if let Some(typed) = scale {
                    field.update(cx, |i, cx| i.set_value(typed, w, cx));
                }
                shown
            })
        })
        .unwrap()
    };
    let callout = |cx: &mut TestAppContext| {
        draw(cx, window);
        cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Balloon { anchor: None }, cx)));
        draw(cx, window);
        cx.update(|cx| {
            let e = editor.read(cx);
            assert!(e.callout_dlg.is_some() && e.hatch_dlg.is_none() && e.weld_dlg.is_none(), "only Callout's panel");
        });
        cx.update(|cx| (0..3).for_each(|_| editor.update(cx, |e, cx| e.cancel(cx))));
        draw(cx, window);
    };
    let scales = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).current_sheet().view(section).expect("the section").section_hatches.iter().map(|h| h.scale).collect::<Vec<_>>());

    let start = head(cx);
    assert_eq!(pick_region(cx, None), "Auto");
    callout(cx);
    assert!(head(cx) == start && scales(cx).is_empty(), "a region only picked: nothing to undo");
    pick_region(cx, Some("3"));
    callout(cx);
    assert_eq!(scales(cx), [3.0], "the change is kept");
    let changed = head(cx);
    assert_eq!(pick_region(cx, None), "3.0");
    callout(cx);
    assert!(head(cx) == changed && scales(cx) == [3.0], "picked again and left: nothing to undo");

    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Weld, cx)));
    draw(cx, window);
    cx.update(|cx| {
        editor.update(cx, |e, cx| {
            for at in [[60.0, 60.0], [80.0, 85.0]] {
                e.cursor = at;
                assert!(e.weld_click(cx));
            }
            e.weld_dlg.as_mut().expect("the panel stays on the placed symbol").spec.all_around = true;
        })
    });
    callout(cx);
    let around = cx.update(|cx| {
        let all = &editor.read(cx).current_sheet().annotations;
        all.iter().filter_map(|a| if let AnnotationKind::Weld { spec, .. } = &a.kind { Some(spec.all_around) } else { None }).collect::<Vec<_>>()
    });
    assert_eq!(around, [false], "the symbol stays, without the tick");
    let listed = cx.update(|cx| editor.read(cx).ui_drawing_state(cx)["annotations"].to_string());
    assert!(listed.contains("weldsymbol"), "a replay's state lists it: {listed}");
}

/// Live2 hatch-list-1118: the Pattern list opens 1 px under its field, 2 px wider, 30 px rows, as tall as its rows up to
/// 341 px and then scrolls (ANSI's 9 rows 272 px, General's 31 at 341).
#[gpui::test]
fn the_hatch_pattern_list_opens_under_its_field_and_scrolls_past_341_px(cx: &mut TestAppContext) {
    let new = noshape_ui::floating();
    let (gap, ansi, general) = if new { (4., 294., 345.) } else { (1., 272., 341.) };
    for (standard, height) in [(0, ansi), (2, general)] {
        let (window, editor) = drawing(cx, &format!("feel-hatch-list-{standard}"));
        cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_hatch_dialog(None, w, cx))).unwrap();
        cx.update(|cx| {
            editor.update(cx, |e, cx| {
                if let Some(d) = &mut e.hatch_dlg {
                    d.standard = standard;
                }
                cx.notify();
            })
        });
        draw(cx, window);
        let field = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("hd-pattern-field").expect("the Pattern field");
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(field.center(), Modifiers::default());
        draw(cx, window);
        // (The bounds inside its 1 px border.)
        let list = cx.update(|cx| crate::os_menu::open_bounds(cx)).expect("the list open").dilate(px(1.));
        // New: a list with no room under or over its field stands beside it.
        let (away, along) = if new && standard == 2 { (list.left() - field.right(), list.top() - field.top()) } else { (list.top() - field.bottom(), list.left() - field.left()) };
        assert!((f32::from(away) - gap).abs() < 0.5 && along.abs() < px(0.5), "{gap} px from the field: {list:?} / {field:?}");
        assert!((f32::from(list.size.width) - 190.).abs() < 0.5, "190 px wide: {list:?}");
        assert!((f32::from(list.size.height) - height).abs() < 0.5, "standard {standard}: {height} px tall: {list:?}");
    }
}

/// Live2 toolbar-help-1118: a toolbar tool's help shows about 3.1 s after the pointer rests on it, 400 px wide at the
/// editor's left edge just under the toolbar, and goes when the pointer leaves; Undo has none.
#[gpui::test]
fn a_toolbar_tools_help_shows_after_3_s_under_the_toolbar(cx: &mut TestAppContext) {
    let (window, editor) = drawing(cx, "feel-tool-help");
    let shown = |cx: &mut TestAppContext| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("tool-help");
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.tool_hover("Projected view (p)", true, w, cx))).unwrap();
    // Its title tooltip at 400 ms (docs/DESIGN.md "Tooltips"; live 0.45–0.69 s, median 0.47), read with the help's text as live's recorder does.
    let read = |cx: &mut TestAppContext| {
        crate::ui_script::clear_tooltip();
        cx.update_window(window, |_, w, _| w.refresh()).unwrap();
        draw(cx, window);
        crate::ui_script::shown_tooltip()
    };
    cx.executor().advance_clock(std::time::Duration::from_millis(390));
    assert_eq!(read(cx), None, "no tooltip at 390 ms");
    // The editor redraws when it shows (read on its next frame, not on some later one).
    let notified = std::rc::Rc::new(std::cell::Cell::new(false));
    let seen = notified.clone();
    let _watch = cx.update(|cx| cx.observe(&editor, move |_, _| seen.set(true)));
    cx.executor().advance_clock(std::time::Duration::from_millis(20));
    cx.run_until_parked();
    assert!(notified.get(), "redrawn at 400 ms");
    assert!(read(cx).is_some_and(|t| t.starts_with("Projected view (p) / Projected view (p) ")), "the tooltip at 410 ms");
    cx.executor().advance_clock(std::time::Duration::from_millis(2490));
    draw(cx, window);
    assert!(shown(cx).is_none(), "not yet at 2.9 s");
    cx.executor().advance_clock(std::time::Duration::from_millis(300));
    draw(cx, window);
    // (The editor fills the test window.)
    let b = shown(cx).expect("shown by 3.2 s");
    assert_eq!((b.left(), b.top(), b.size.width), (px(0.), px(crate::ui::toolbar_h() + 1.), px(400.)), "{b:?}");
    let h = crate::drawing_help::help("Projected view (p)").expect("Projected view's help");
    assert_eq!(h.steps.len(), 3, "live's three steps");
    assert_eq!(crate::ui_script::shown_tooltip(), Some(format!("Projected view (p) / Projected view (p) {} {}", h.intro, h.steps.join(" "))));
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.tool_hover("Projected view (p)", false, w, cx))).unwrap();
    draw(cx, window);
    assert!(shown(cx).is_none(), "gone when the pointer leaves");
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.tool_hover("Undo (ctrl+z)", true, w, cx))).unwrap();
    cx.executor().advance_clock(std::time::Duration::from_millis(4000));
    draw(cx, window);
    assert!(shown(cx).is_none(), "Undo has none");
}

/// Live hm1229-drw-toolhelp: a click on a toolbar tool takes its tooltip and help away, and neither comes back while the
/// pointer rests there, also when the tool is clicked at once; after leaving the tool they show again.
#[gpui::test]
fn a_clicked_tools_help_stays_away_until_the_pointer_leaves(cx: &mut TestAppContext) {
    let (window, _editor) = drawing(cx, "feel-tool-help-click");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_resize(gpui_kit::size(px(2000.), px(1000.)));
    draw(cx, window);
    let tool = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("dr-note").expect("the Note tool").center();
    let to = |cx: &mut TestAppContext, at| {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(at, None, Modifiers::default());
        draw(cx, window);
    };
    let after = |cx: &mut TestAppContext, ms: u64| {
        cx.executor().advance_clock(std::time::Duration::from_millis(ms));
        cx.run_until_parked();
        draw(cx, window);
        ["tool-help", "kit-tooltip"].map(|s| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(s).is_some())
    };
    let away = gpui_kit::point(px(600.), px(500.));
    for rested in [true, false] {
        to(cx, tool);
        if rested {
            assert!(after(cx, 3200)[0], "the help after a rest");
        }
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(tool, Modifiers::default());
        draw(cx, window);
        assert_eq!(after(cx, 500), [false; 2], "0.5 s after the click (rested: {rested})");
        to(cx, tool + gpui_kit::point(px(1.), px(1.)));
        assert_eq!(after(cx, 3500), [false; 2], "4 s after the click (rested: {rested})");
        to(cx, away);
        assert_eq!(after(cx, 500), [false; 2], "away (rested: {rested})");
    }
    to(cx, tool);
    assert!(after(cx, 3200)[0], "the help again after leaving");
}

/// docs/DESIGN.md "Tooltips" over the drawing's toolbar.
#[gpui::test]
fn a_sweep_over_the_toolbar_leaves_only_the_resting_ones_tooltip(cx: &mut TestAppContext) {
    let (window, _editor) = drawing(cx, "tip-sweep");
    // (Wide enough for every group's own tools.)
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_resize(gpui_kit::size(px(2000.), px(1000.)));
    draw(cx, window);
    let place = |id: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(id).map(|b| (b.center(), id.to_string()));
    let tools: Vec<_> = ["dr-insert", "dr-proj", "dr-aux", "dr-sect", "dr-detail", "dr-break", "dr-crop", "dr-dim", "dr-ord", "dr-note", "dr-balloon", "dr-table"].iter().filter_map(|t| place(t)).collect();
    assert!(tools.len() > 4, "the toolbar's tools: {tools:?}");
    noshape_ui_test_support::tips::sweep(cx, window, &tools, gpui_kit::point(px(600.), px(500.)), &noshape_ui_test_support::tips::by_place(window, "kit-tooltip", &tools));
}

/// The pressed boundary shape clicked again before anything is drawn un-presses it, as Esc: the panel asks for a
/// closed profile; another click presses it again (live drw-detail-boundary-shapes s3).
#[gpui::test]
fn the_pressed_detail_shape_clicked_again_asks_for_a_closed_profile(cx: &mut TestAppContext) {
    let (window, editor) = drawing(cx, "feel-detail-shape-toggle");
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Detail { parent: None, center: None, radius: None }, cx)));
    draw(cx, window);
    let state = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).detail_dlg.as_ref().map(|d| (d.shape, d.pick_region)));
    assert_eq!(state(cx), Some((0, false)), "Circle pressed");
    press(cx, window, "det-shape-0");
    assert_eq!(state(cx), Some((0, true)), "un-pressed: Select closed profile");
    press(cx, window, "det-shape-0");
    assert_eq!(state(cx), Some((0, false)), "pressed again");
    press(cx, window, "det-shape-1");
    assert_eq!(state(cx), Some((1, false)), "Rectangle");
}

/// Live2 drw-detail-id-profile-tips (s7–s19): Edit detail… reads no tool and lights the detail's circle in its parent;
/// the profile chip's × asks for a closed profile to pick ("Select closed profile", "No closed profile selected.", no
/// tool, the parent no longer lit), and Esc then closes the panel.
#[gpui::test]
fn edit_detail_clear_profile_picks_a_region_and_esc_closes(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    SETUP.set(Some(|ctx, dw| {
        let g = call(ctx, "drawing_get", json!({ "drawing": dw }));
        let front = g["views"].as_array().and_then(|v| v.iter().find(|v| v["orientation"] == "front").cloned()).expect("Front");
        call(ctx, "drawing_detail_view", json!({ "drawing": dw, "parent": front["id"], "center": [0, 0], "radius": 8, "position": [300, 200] }));
    }));
    let (window, editor) = drawing(cx, "feel-detail-edit-clear");
    let (detail, parent) = cx.update(|cx| {
        let s = editor.read(cx).current_sheet();
        s.views.iter().find_map(|v| match v.kind { noshape_model::drawing::ViewKind::Detail { parent, .. } => Some((v.id, parent)), _ => None }).expect("the detail")
    });
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_detail_edit(detail, w, cx))).unwrap();
    assert!(cx.update(|cx| editor.read(cx).detail_dlg.as_ref().is_some_and(|d| d.edit == Some(detail) && d.view == Some(parent))), "the panel open on the detail");
    draw(cx, window);
    let after = cx.update(|cx| editor.read(cx).detail_dlg.as_ref().map(|d| (d.edit, d.view, d.pick_region)));
    assert_eq!(after, Some((Some(detail), Some(parent), false)), "still open after a frame");
    let state = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).ui_state(cx));
    let parent_name = cx.update(|cx| editor.read(cx).ui_view_name(parent));
    let s = state(cx);
    assert_eq!(s["drawing"]["tool"], Value::Null, "no tool while editing");
    assert!(s["drawing"]["selection"].as_array().is_some_and(|a| a.iter().any(|x| x["kind"] == "EDGE" && x["owner"] == parent_name.as_str())), "the parent lit: {s}");
    press(cx, window, "dd-profile-clear");
    let s = state(cx);
    assert_eq!(s["drawing"]["tool"], Value::Null, "still no tool");
    assert_eq!(s["drawing"]["selection"], json!([]), "the parent no longer lit");
    assert!(cx.update(|cx| editor.read(cx).detail_dlg.as_ref().is_some_and(|d| d.pick_region)));
    cx.update(|cx| editor.update(cx, |e, cx| e.cancel(cx)));
    draw(cx, window);
    assert!(cx.update(|cx| editor.read(cx).detail_dlg.is_none()), "Esc closes the panel");
}

/// qa DRW-DETAIL-CONNECTED-OPTIONS (wf23-09 step 22): Edit detail… on a Connected detail hides its dashed line to the
/// view and shows the circle's centre and quadrant handles light blue; ✕ brings the line back, the handles go.
#[gpui::test]
fn edit_detail_hides_the_connected_line_and_shows_the_circles_handles(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    SETUP.set(Some(|ctx, dw| {
        let g = call(ctx, "drawing_get", json!({ "drawing": dw }));
        let front = g["views"].as_array().and_then(|v| v.iter().find(|v| v["orientation"] == "front").cloned()).expect("Front");
        call(ctx, "drawing_detail_view", json!({ "drawing": dw, "parent": front["id"], "center": [0, 0], "radius": 8, "position": [300, 200], "style": "connected" }));
    }));
    let (window, editor) = drawing(cx, "feel-detail-edit-connected");
    let detail = cx.update(|cx| editor.read(cx).current_sheet().views.iter().find(|v| matches!(v.kind, noshape_model::drawing::ViewKind::Detail { .. })).map(|v| v.id).expect("the detail"));
    let related_mark = crate::drawing_view::sheet_marks().related.rgb8();
    let look = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let e = editor.read(cx);
            let b = e.built.clone().expect("built");
            let mut o = crate::drawing_scene::Overlay::default();
            e.detail_circle_overlay(&mut o);
            (e.hidden_lines(&b).len(), o.dots.iter().filter(|(_, k)| *k == related_mark).count())
        })
    };
    draw(cx, window);
    assert_eq!(look(cx), (0, 0), "at rest: the line drawn, no handles");
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_detail_edit(detail, w, cx))).unwrap();
    draw(cx, window);
    assert_eq!(look(cx), (1, 5), "editing: the dashed line hidden, five light-blue handles");
    cx.update(|cx| editor.update(cx, |e, cx| e.close_detail_edit(false, cx)));
    draw(cx, window);
    assert_eq!(look(cx), (0, 0), "closed: the line back, no handles");
}

/// Live2 drw-centermark (behaviours "studios (11-17, P0 drawing feel)"): a hole's centre mark lights from its circle, its
/// centre or an arm (its view not framed), its circle light blue, its grips shown; hovering the view alone shows none;
/// with the view selected no grips, an orange dot at its centre and the circle the view's orange (live2 drw-tools-1119
/// centermark-sel); a press on the circle drags the view.
#[gpui::test]
fn a_holes_centre_mark_lights_from_its_circle_and_a_press_there_drags_the_view(cx: &mut TestAppContext) {
    use noshape_model::drawing::build::PickTarget;
    SUGGESTED.set(true);
    HOLED.set(true);
    let (window, editor) = drawing(cx, "feel-centermark");
    HOLED.set(false);
    real_sheet(cx, window, &editor);
    let (view, key, c, r, reach, mm_per_px, circle) = cx.update(|cx| {
        let e = editor.read(cx);
        let b = e.built.as_ref().expect("built");
        let (view, key) = b.picks.iter().find_map(|t| if let PickTarget::AutoCentermark { view, center } = t { Some((*view, *center)) } else { None }).expect("the hole's automatic centre mark");
        let pl = b.placement(view).copied().expect("its view");
        let c = pl.to_sheet([key[0] as f64 / 1e9, key[1] as f64 / 1e9]);
        let circle = e.pk().centermark_circle_picks(view, key);
        let l = b.geometry.lines.iter().find(|l| circle.contains(&l.pick)).expect("the hole's circle");
        let r = (l.points[0][0] - c[0]).hypot(l.points[0][1] - c[1]);
        let reach = b.geometry.grips.iter().filter(|g| b.picks.get(g.pick as usize) == Some(&PickTarget::AutoCentermark { view, center: key })).map(|g| (g.pos[0] - c[0]).hypot(g.pos[1] - c[1])).fold(0.0, f64::max);
        let (a, z) = (e.sheet_to_local([0.0, 0.0]), e.sheet_to_local([100.0, 0.0]));
        (view, key, c, r, reach, 100.0 / (z[0] - a[0]).abs(), circle)
    });
    assert!(reach > r, "grips at the arm ends, past the circle: {reach} vs {r}");
    let mark = Sel::AutoCentermark(view, key);
    let looks = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).centermark_looks());
    let frames = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).view_frames());
    let d = std::f64::consts::FRAC_1_SQRT_2;
    let on_circle = [c[0] + r * d, c[1] + r * d];
    let on_arm = [c[0] + (r + reach) / 2.0, c[1]];
    for (at, what) in [(on_circle, "its circle"), (c, "its centre"), (on_arm, "an arm")] {
        assert_eq!(lit_at(cx, window, &editor, at), Some(mark), "{what} lights the centre mark");
        let l = looks(cx);
        assert!(!l.grips.is_empty() && l.circles == circle, "{what}: its grips, its circle light blue ({l:?})");
        assert!(frames(cx).is_empty(), "{what}: the view not framed");
    }
    let blank = [c[0] + reach + 12.0 * mm_per_px, c[1] + reach + 12.0 * mm_per_px];
    assert_eq!(view_of(&lit_at(cx, window, &editor, blank)), Some(view), "the view's blank inside lights the view");
    assert_eq!(looks(cx), Default::default(), "the view hovered: no grips");
    assert_eq!(click_at(cx, window, &editor, on_arm, Modifiers::default()), vec![mark], "a click on an arm takes the centre mark");
    lit_at(cx, window, &editor, [5.0, 5.0]);
    let l = looks(cx);
    assert!(!l.grips.is_empty() && l.circles == circle, "selected: grips, the circle light blue");
    cx.update(|cx| editor.update(cx, |e, _| e.selection.clear()));
    assert_eq!(click_at(cx, window, &editor, on_circle, Modifiers::default()), vec![mark], "a click on the circle takes the centre mark too");
    cx.update(|cx| editor.update(cx, |e, _| e.selection.clear()));
    assert_eq!(click_at(cx, window, &editor, blank, Modifiers::default()), vec![Sel::View(view)], "a click inside takes the view");
    lit_at(cx, window, &editor, [5.0, 5.0]);
    let l = looks(cx);
    assert!(l.grips.is_empty() && !l.dots.is_empty() && l.circles.is_empty(), "the view selected: no grips, the centre dot, the circle the view's orange ({l:?})");
    let lit_arms = cx.update(|cx| {
        let e = editor.read(cx);
        let scene = e.build_scene();
        e.picks_of(mark).iter().filter(|p| scene.states.get(**p as usize).is_some_and(|s| *s & (noshape_render::state::SELECTED | noshape_render::state::HOVER) != 0)).count()
    });
    assert_eq!(lit_arms, 0, "the view selected: its centre mark's arms as they are");
    // The view selected and the centre mark hovered (live2 drw-centermark, last row): the circle stays the view's
    // orange, the arms tan, its 4 grips and blue dot, the view's orange frame.
    assert_eq!(lit_at(cx, window, &editor, on_arm), Some(mark), "the view selected: an arm still lights the centre mark");
    let l = looks(cx);
    assert!(!l.grips.is_empty() && l.circles.is_empty(), "hovered in the selected view: its grips, the circle the view's orange ({l:?})");
    let hovered_arms = cx.update(|cx| {
        let e = editor.read(cx);
        let scene = e.build_scene();
        e.picks_of(mark).iter().filter(|p| scene.states.get(**p as usize).is_some_and(|s| *s & noshape_render::state::HOVER != 0)).count()
    });
    assert!(hovered_arms > 0, "hovered in the selected view: the arms tan");
    assert_eq!(frames(cx), vec![(view, crate::drawing_view::sheet_marks().selected.hex())], "hovered in the selected view: the view's orange frame");
    assert_eq!(cx.update(|cx| editor.read(cx).selection.clone()), vec![Sel::View(view)], "the view stays selected");
    lit_at(cx, window, &editor, [5.0, 5.0]);
    cx.update(|cx| editor.update(cx, |e, _| e.selection.clear()));
    let position = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).current_sheet().view(view).map(|v| v.position).expect("the view"));
    let before = position(cx);
    cx.executor().advance_clock(std::time::Duration::from_millis(600));
    let (p, q) = (at_window(cx, &editor, on_circle), at_window(cx, &editor, [on_circle[0] + 20.0 * mm_per_px, on_circle[1]]));
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_mouse_move(p, None, Modifiers::default());
    v.simulate_mouse_down(p, MouseButton::Left, Modifiers::default());
    v.simulate_mouse_move(q, Some(MouseButton::Left), Modifiers::default());
    v.simulate_mouse_up(q, MouseButton::Left, Modifiers::default());
    draw(cx, window);
    let after = position(cx);
    assert!((after[0] - before[0] - 20.0 * mm_per_px).abs() < 0.01 && (after[1] - before[1]).abs() < 0.01, "a press on the circle drags the view: {before:?} -> {after:?}");
}

/// Live2 sheet-fit (A3-start, B-start; 11-15): a drawing opens at its Zoom to fit (camera_ops `a_sheet_fits_as_live`:
/// the paper about 47 px short of a 973 px canvas, 14.75 px below its centre); zoomed and panned, Zoom to fit puts it
/// back where it opened.
#[gpui::test]
fn a_drawing_opens_fitted_and_zoom_to_fit_puts_it_back(cx: &mut TestAppContext) {
    let (window, editor) = drawing(cx, "feel-fit");
    real_sheet(cx, window, &editor);
    let camera = |cx: &mut TestAppContext| cx.update(|cx| { let e = editor.read(cx); (e.zoom, e.center) });
    let opened = camera(cx);
    let fit = cx.update(|cx| { let e = editor.read(cx); noshape_scene::camera_ops::drawing_fit_sheet(e.size_px(), e.current_sheet()) });
    assert_eq!(opened, fit, "opened at the sheet's fit");
    cx.update(|cx| editor.update(cx, |e, cx| {
        e.zoom_by(2.5, [300.0, 200.0], cx);
        e.pan_step(1.0, -1.0, cx);
    }));
    draw(cx, window);
    assert_ne!(camera(cx), opened, "zoomed and panned");
    cx.update(|cx| editor.update(cx, |e, cx| e.zoom_to_fit(cx)));
    draw(cx, window);
    assert_eq!(camera(cx), opened, "Zoom to fit: back where it opened");
}

/// Live2 drw-window-resize: at its Zoom to fit the sheet is fitted again on a window resize; zoomed and panned it
/// keeps its width across the canvas (1879 -> 1400 px canvas: the sheet 1300 -> 969 px) and its place along it, and a
/// resize back restores it exactly.
#[gpui::test]
fn a_resized_window_refits_a_fitted_sheet_and_scales_a_zoomed_one_with_its_width(cx: &mut TestAppContext) {
    let (window, editor) = drawing(cx, "feel-resize");
    real_sheet(cx, window, &editor);
    let resize = |cx: &mut TestAppContext, w: f32, h: f32| {
        VisualTestContext::from_window(window, cx).simulate_resize(size(px(w), px(h)));
        draw(cx, window);
    };
    let state = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let e = editor.read(cx);
            let b = e.built.as_ref().expect("built");
            let (l, r) = (e.sheet_to_local([0.0, 0.0])[0], e.sheet_to_local([b.geometry.width, 0.0])[0]);
            let fit = noshape_scene::camera_ops::drawing_fit_sheet(e.size_px(), e.current_sheet());
            ((e.zoom, e.center), fit, r - l, (l + r) / 2.0 / e.size_px()[0], e.size_px()[0])
        })
    };
    resize(cx, 1919.0, 992.0);
    let (camera, fit, ..) = state(cx);
    assert_eq!(camera, fit, "at its fit: fitted again to the new canvas");
    resize(cx, 1400.0, 760.0);
    let (camera, fit, ..) = state(cx);
    assert_eq!(camera, fit, "and again");
    resize(cx, 1919.0, 992.0);
    cx.update(|cx| editor.update(cx, |e, cx| {
        e.zoom_by(1.7, [500.0, 300.0], cx);
        e.pan_step(1.0, 0.0, cx);
    }));
    draw(cx, window);
    let (camera, _, wide, place, canvas) = state(cx);
    resize(cx, 1400.0, 760.0);
    let (_, fit, wide2, place2, canvas2) = state(cx);
    assert!(canvas2 < canvas, "a narrower canvas");
    assert!((wide2 / wide - canvas2 / canvas).abs() < 1e-9, "the sheet scales with the canvas width: {wide} -> {wide2} px over {canvas} -> {canvas2}");
    assert!((place2 - place).abs() < 1e-9, "its place along the canvas kept: {place} -> {place2}");
    assert_ne!(state(cx).0, fit, "not refitted");
    resize(cx, 1919.0, 992.0);
    let (back, ..) = state(cx);
    assert!((back.0 - camera.0).abs() < 1e-9 && back.1 == camera.1, "resized back: as it was ({camera:?} vs {back:?})");
}

/// A press at `p` dragged to `q` (sheet mm), then released.
fn drag_sheet(cx: &mut TestAppContext, window: AnyWindowHandle, editor: &Entity<DrawingEditor>, p: [f64; 2], q: [f64; 2], mid: impl FnOnce(&mut TestAppContext)) {
    cx.executor().advance_clock(std::time::Duration::from_millis(600));
    let (a, b) = (at_window(cx, editor, p), at_window(cx, editor, q));
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_mouse_move(a, None, Modifiers::default());
    v.simulate_mouse_down(a, MouseButton::Left, Modifiers::default());
    v.simulate_mouse_move(b, Some(MouseButton::Left), Modifiers::default());
    draw(cx, window);
    mid(cx);
    VisualTestContext::from_window(window, cx).simulate_mouse_up(b, MouseButton::Left, Modifiers::default());
    draw(cx, window);
}

/// The automatic centre mark's centre and its +x arm end (sheet mm).
fn auto_mark(cx: &mut TestAppContext, editor: &Entity<DrawingEditor>) -> ([f64; 2], [f64; 2]) {
    use noshape_model::drawing::{build::PickTarget, sheet::GripKind};
    cx.update(|cx| {
        let e = editor.read(cx);
        let b = e.built.as_ref().expect("built");
        let pick = b.picks.iter().position(|t| matches!(t, PickTarget::AutoCentermark { .. })).expect("an automatic centre mark") as u32;
        let grips: Vec<_> = b.geometry.grips.iter().filter(|g| g.pick == pick).collect();
        let c = grips.iter().find(|g| g.kind == GripKind::Origin).expect("its centre").pos;
        let end = grips.iter().filter(|g| g.kind == GripKind::Jog).max_by(|a, b| a.pos[0].total_cmp(&b.pos[0])).expect("its arms").pos;
        (c, end)
    })
}

/// Live2 drw-centermark follow-up: a grip dragged from hover; an automatic mark's arms all grow, following the pointer,
/// and never get shorter than the default (a red ⊘, nothing changes); a Single mark's shorten below it too.
#[gpui::test]
fn a_centre_marks_grips_drag_from_hover_and_an_automatic_one_never_gets_shorter(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    HOLED.set(true);
    let (window, editor) = drawing(cx, "feel-cm-drag");
    HOLED.set(false);
    real_sheet(cx, window, &editor);
    let mm_per_px = cx.update(|cx| {
        let e = editor.read(cx);
        let (a, b) = (e.sheet_to_local([0.0, 0.0]), e.sheet_to_local([100.0, 0.0]));
        100.0 / (b[0] - a[0]).abs()
    });
    let (c, end) = auto_mark(cx, &editor);
    let base = end[0] - c[0];
    lit_at(cx, window, &editor, end);
    drag_sheet(cx, window, &editor, end, [end[0] + 30.0 * mm_per_px, end[1]], |_| {});
    let (_, longer) = auto_mark(cx, &editor);
    assert!((longer[0] - c[0] - (base + 30.0 * mm_per_px)).abs() < 0.5 * mm_per_px, "the arms follow the pointer out: {base} -> {}", longer[0] - c[0]);
    lit_at(cx, window, &editor, [5.0, 5.0]);
    let (_, end) = auto_mark(cx, &editor);
    lit_at(cx, window, &editor, end);
    let refused = std::cell::Cell::new(false);
    drag_sheet(cx, window, &editor, end, [c[0] + base - 9.0 * mm_per_px, end[1]], |cx| {
        refused.set(cx.update(|cx| matches!(editor.read(cx).drag, noshape_scene::drawing_tools::Drag::AutoCentermarkArm { refused: true, .. })));
    });
    assert!(refused.get(), "short of the default: refused (the red ⊘)");
    assert_eq!(auto_mark(cx, &editor).1, end, "nothing changed");
}

/// Live2 drw-centermark follow-up (3): a Single mark's grip dragged from hover shortens it below its default too.
#[gpui::test]
fn a_single_centre_marks_grip_shortens_it_from_hover(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    HOLED.set(true);
    SETUP.set(Some(|ctx, dw| {
        let g = call(ctx, "drawing_get", json!({ "drawing": dw }));
        let (view, circle) = g["views"].as_array().unwrap().iter().find_map(|v| v["edges"].as_array().unwrap().iter().find(|e| e["type"] == "circle").map(|e| (v["id"].clone(), e.clone()))).expect("the hole end-on");
        call(ctx, "drawing_view_display", json!({ "drawing": dw, "view": view, "auto_centermarks": false }));
        let (c, r) = ([circle["center"][0].as_f64().unwrap(), circle["center"][1].as_f64().unwrap()], circle["radius"].as_f64().unwrap());
        call(ctx, "drawing_centermark", json!({ "drawing": dw, "holes": [[c[0] + r, c[1]]] }));
    }));
    let (window, editor) = drawing(cx, "feel-cm-single");
    HOLED.set(false);
    real_sheet(cx, window, &editor);
    let arm = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let e = editor.read(cx);
            let id = e.current_sheet().annotations.iter().find(|a| matches!(a.kind, noshape_model::drawing::AnnotationKind::Centermark { .. })).expect("the Single mark").id;
            let pk = e.pk();
            let (c, dirs, lens) = pk.centermark_arms(&pk.resolved_annotation(id).expect("resolved")).expect("its arms");
            (c, [c[0] + dirs[0][0] * lens[0], c[1] + dirs[0][1] * lens[0]], lens[0])
        })
    };
    let mm_per_px = cx.update(|cx| {
        let e = editor.read(cx);
        let (a, b) = (e.sheet_to_local([0.0, 0.0]), e.sheet_to_local([100.0, 0.0]));
        100.0 / (b[0] - a[0]).abs()
    });
    let (c, end, before) = arm(cx);
    lit_at(cx, window, &editor, end);
    let to = [end[0] - (end[0] - c[0]) / before * 10.0 * mm_per_px, end[1] - (end[1] - c[1]) / before * 10.0 * mm_per_px];
    drag_sheet(cx, window, &editor, end, to, |_| {});
    let (_, _, after) = arm(cx);
    assert!((before - after - 10.0 * mm_per_px).abs() < 0.5 * mm_per_px, "10 px inward from hover: shorter than its default ({before} -> {after})");
}

/// Live2 12-15 (centerline grip drags; DRW-CENTERLINE-END-GRIPS): a selected 2 point centerline on the view's points has
/// a square at each tip and a blue dot on each picked point, none at its middle. A tip dragged out or in moves alone; a
/// dot dragged onto another point attaches there, its tip going along; the middle doesn't move.
#[gpui::test]
fn a_selected_centerlines_tips_and_points_drag_as_live(cx: &mut TestAppContext) {
    use noshape_model::drawing::{AnnotationKind, sheet::GripKind};
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-centerline-grips");
    real_sheet(cx, window, &editor);
    // Two corners of the first view as far apart as they come, and a third off their line.
    let (id, third) = cx.update(|cx| editor.update(cx, |e, cx| {
        let pl = e.built.as_ref().expect("built").placements.first().copied().expect("a view");
        let pts: Vec<_> = e.geoms.get(&pl.id).expect("geometry").snaps.iter().filter(|s| s.point.is_some()).map(|s| noshape_scene::drawing_tools::PickedPoint { view: pl.id, p: s.p, r: s.point.clone() }).collect();
        let d = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
        let a = pts.iter().min_by(|x, y| (x.p[0] + x.p[1]).total_cmp(&(y.p[0] + y.p[1]))).expect("a point").clone();
        let b = pts.iter().max_by(|x, y| d(x.p, a.p).total_cmp(&d(y.p, a.p))).expect("a second").clone();
        let c = pts.iter().max_by(|x, y| d(x.p, a.p).min(d(x.p, b.p)).total_cmp(&d(y.p, a.p).min(d(y.p, b.p)))).expect("a third").clone();
        let id = e.current_sheet().next_annotation_id();
        let line = noshape_scene::drawing_tools::centerline(id, &a, &b, [0.0; 2]);
        e.edit_sheet("Centerline", cx, |s| s.annotations.push(line));
        e.selection = vec![Sel::Annotation(id)];
        cx.notify();
        (id, pl.to_sheet(c.p))
    }));
    draw(cx, window);
    // Its tips and picked points, in order.
    let grips = |cx: &mut TestAppContext| cx.update(|cx| {
        let e = editor.read(cx);
        let picks = e.picks_of(Sel::Annotation(id));
        let of = |k: GripKind| e.built.as_ref().expect("built").geometry.grips.iter().filter(|g| picks.contains(&g.pick) && g.kind == k).map(|g| g.pos).collect::<Vec<_>>();
        assert!(of(GripKind::End).is_empty() && of(GripKind::Jog).is_empty(), "no other grips");
        (of(GripKind::Tip), of(GripKind::Origin))
    });
    let near = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]) < 0.05;
    let (tips, points) = grips(cx);
    assert_eq!((tips.len(), points.len()), (2, 2), "two tips, two picked points, no middle");
    let l = (points[1][0] - points[0][0]).hypot(points[1][1] - points[0][1]);
    let u = [(points[0][0] - points[1][0]) / l, (points[0][1] - points[1][1]) / l];
    let along = |p: [f64; 2], t: f64| [p[0] + u[0] * t, p[1] + u[1] * t];
    for (what, by) in [("out", 8.0), ("in, past the picked point", -16.0)] {
        let from = grips(cx).0[0];
        drag_sheet(cx, window, &editor, from, along(from, by), |_| {});
        let (t, p) = grips(cx);
        assert!(near(t[0], along(from, by)) && near(t[1], tips[1]) && near(p[0], points[0]) && near(p[1], points[1]), "tip dragged {what}: {t:?} {p:?}");
    }
    // The middle: nothing moves, and no edit is made.
    let (t0, _) = grips(cx);
    let mid = [(points[0][0] + points[1][0]) / 2.0, (points[0][1] + points[1][1]) / 2.0];
    drag_sheet(cx, window, &editor, mid, [mid[0] + 10.0, mid[1]], |_| {});
    cx.update(|cx| editor.update(cx, |e, cx| {
        e.selection = vec![Sel::Annotation(id)];
        cx.notify();
    }));
    draw(cx, window);
    let (t, p) = grips(cx);
    assert!(near(t[0], t0[0]) && near(t[1], t0[1]) && near(p[0], points[0]) && near(p[1], points[1]), "the middle dragged: {t:?} {p:?}");
    // The first picked point's dot onto the third point: attached there, the tip along.
    drag_sheet(cx, window, &editor, points[0], third, |_| {});
    let (t, p) = grips(cx);
    assert!(near(p[0], third) && near(p[1], points[1]) && !near(t[0], t0[0]), "the dot dragged onto another point: {t:?} {p:?} ({third:?})");
    let refs = cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().find(|a| a.id == id).map(|a| (a.refs.len(), matches!(a.kind, AnnotationKind::Centerline { .. }))));
    assert_eq!(refs, Some((2, true)), "both ends on model points");
}

/// Live2 drw-leader-add-node s10: a right-click on a note's leader selects the note and its menu takes the pointer, so
/// the leader shows selected (orange), not hovered (tan).
#[gpui::test]
fn a_right_click_on_a_leader_selects_its_note_and_drops_the_hover(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    SETUP.set(Some(|ctx, dw| {
        let g = call(ctx, "drawing_get", json!({ "drawing": dw }));
        let num = |v: &Value| v.as_f64().unwrap_or(0.0);
        let mut corner = [f64::MAX, f64::MAX];
        for v in g["views"].as_array().cloned().unwrap_or_default() {
            for e in v["edges"].as_array().cloned().unwrap_or_default().iter().filter(|e| e["type"] == "line") {
                for k in ["a", "b"] {
                    let p = [num(&e[k][0]), num(&e[k][1])];
                    if p[0] + p[1] < corner[0] + corner[1] {
                        corner = p;
                    }
                }
            }
        }
        let at = [(corner[0] - 40.0).max(25.0), (corner[1] - 40.0).max(25.0)];
        call(ctx, "drawing_note", json!({ "drawing": dw, "text": "TEMP", "position": at, "leader": corner }));
    }));
    let (window, editor) = drawing(cx, "feel-leader-rclick");
    real_sheet(cx, window, &editor);
    let (id, mid) = cx.update(|cx| {
        let e = editor.read(cx);
        let a = e.current_sheet().annotations.iter().find(|a| matches!(a.kind, noshape_model::drawing::AnnotationKind::Note { .. })).expect("the note");
        let (_, path) = e.leader_paths_of(a).into_iter().next().expect("its leader");
        let (p, q) = (path.bend(), *path.points.last().expect("the leader's end"));
        (a.id, [(p[0] + q[0]) * 0.5, (p[1] + q[1]) * 0.5])
    });
    assert_eq!(lit_at(cx, window, &editor, mid), Some(Sel::Annotation(id)), "the leader lights its note");
    let p = at_window(cx, &editor, mid);
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_mouse_down(p, MouseButton::Right, Modifiers::default());
    v.simulate_mouse_up(p, MouseButton::Right, Modifiers::default());
    draw(cx, window);
    let (sel, hover) = cx.update(|cx| (editor.read(cx).selection.clone(), editor.read(cx).hover));
    assert_eq!(sel, vec![Sel::Annotation(id)], "the note selected");
    assert_eq!(hover, None, "the menu has the pointer: nothing hovered on the sheet");
}

/// Live hm1224-drw-viewdrag s2-s4, s33-s36 (two takes): a view held reads selected, and no longer once its frame is pulled
/// clear of the place it had: live's reader looks there until the release.
#[gpui::test]
fn a_view_held_clear_of_its_place_reads_nothing(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-drag-clear");
    real_sheet(cx, window, &editor);
    let (id, name, min, max) = cx.update(|cx| {
        let e = editor.read(cx);
        let v = &e.current_sheet().views[0];
        let pl = e.placement(v.id).expect("the view placed");
        (v.id, e.ui_view_name(v.id), pl.min, pl.max)
    });
    let mid = [(min[0] + max[0]) / 2.0, (min[1] + max[1]) / 2.0];
    let reads = |cx: &mut TestAppContext| {
        let e = editor.read_with(cx, |e, cx| e.ui_drawing_state(cx)["selection"].clone());
        e.as_array().expect("a list").iter().any(|x| x["kind"] == "VIEW" && x["owner"] == name.as_str())
    };
    let (a, c) = noshape_scene::drawing_tools::view_frame_box(min, max);
    let (geometry, frame) = ([max[0] - min[0], max[1] - min[1]], [c[0] - a[0], c[1] - a[1]]);
    assert!(frame[1] > geometry[1] * 1.05, "the frame is higher than the view: {frame:?}, {geometry:?}");
    for (by, held) in [([geometry[0] * 0.5, 0.0], true), ([0.0, (geometry[1] + frame[1]) / 2.0], true), ([frame[0] * 1.1, 0.0], false), ([0.0, frame[1] * 1.1], false)] {
        let mut read = None;
        drag_sheet(cx, window, &editor, mid, [mid[0] + by[0], mid[1] + by[1]], |cx| {
            assert!(cx.update(|cx| editor.read(cx).dragged_views().contains(&id)), "held");
            read = Some(reads(cx));
        });
        assert_eq!(read, Some(held), "pulled by {by:?} mm");
        cx.update(|cx| editor.update(cx, |e, cx| e.doc.update(cx, |d, cx| d.undo(cx))));
        draw(cx, window);
    }
    // With another view selected the pulled one reads as an edge (live hm1224-drw-viewdrag2 s52-s54), the selected one as before.
    let other = cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let v = e.current_sheet().views.iter().map(|v| v.id).find(|v| *v != id).expect("a second view");
            e.selection = vec![Sel::View(v)];
            cx.notify();
            e.ui_view_name(v)
        })
    });
    draw(cx, window);
    let mut read = json!(null);
    drag_sheet(cx, window, &editor, mid, [mid[0] + geometry[0] * 0.5, mid[1]], |cx| read = editor.read_with(cx, |e, cx| e.ui_drawing_state(cx)["selection"].clone()));
    let has = |kind: &str, owner: &str| read.as_array().is_some_and(|l| l.iter().any(|x| x["kind"] == kind && x["owner"] == owner));
    assert!(has("EDGE", &name) && has("VIEW", &other), "{read}");
}

/// Live drawing-feel-1118 (drag2, C2): while a view is dragged only it moves, the views aligned with it follow on
/// release; Esc while dragging leaves the preview until the release, which puts the view back.
#[gpui::test]
fn a_dragged_view_moves_alone_until_release_and_esc_puts_it_back(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-drag-alone");
    real_sheet(cx, window, &editor);
    // The base view and a projected view aligned with it.
    let (base, child, start) = cx.update(|cx| {
        let e = editor.read(cx);
        let s = e.current_sheet();
        // A view whose drag takes another along (across both axes).
        let (base, child) = s
            .views
            .iter()
            .find_map(|v| noshape_model::drawing::dragged_view_positions(s, &[v.id], [30.0, 30.0]).into_iter().find(|(x, _)| *x != v.id).map(|(x, _)| (v.id, x)))
            .expect("a view with an aligned one");
        let pl = e.built.as_ref().and_then(|b| b.placements.iter().find(|p| p.id == base).copied()).expect("its parent placed");
        (base, child, [(pl.min[0] + pl.max[0]) / 2.0, (pl.min[1] + pl.max[1]) / 2.0])
    });
    let pos = |cx: &mut TestAppContext, id| cx.update(|cx| editor.read(cx).current_sheet().view(id).map(|v| v.position)).expect("the view");
    let shown = |cx: &mut TestAppContext, id| cx.update(|cx| {
        let e = editor.read(cx);
        e.preview.as_ref().and_then(|d| d.sheets.get(e.sheet)).and_then(|s| s.view(id)).map(|v| v.position)
    });
    let (b0, c0) = (pos(cx, base), pos(cx, child));
    let p = at_window(cx, &editor, start);
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_mouse_move(p, None, Modifiers::default());
    v.simulate_mouse_down(p, MouseButton::Left, Modifiers::default());
    // Across both axes, so whichever way the child is aligned it would follow.
    let q = p + Point::new(px(60.), px(60.));
    v.simulate_mouse_move(q, Some(MouseButton::Left), Modifiers::default());
    draw(cx, window);
    assert_ne!(shown(cx, base), Some(b0), "the dragged view follows the pointer");
    assert_eq!(shown(cx, child).unwrap_or(c0), c0, "the aligned view stays while the button is held");
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_mouse_up(q, MouseButton::Left, Modifiers::default());
    draw(cx, window);
    assert_ne!(pos(cx, base), b0);
    assert_ne!(pos(cx, child), c0, "the aligned view follows on release");
    assert!(cx.update(|cx| editor.read(cx).selection.is_empty()), "the dragged view ends unselected");
    cx.update(|cx| editor.update(cx, |e, cx| e.doc.update(cx, |d, cx| d.undo(cx))));
    draw(cx, window);
    assert_eq!((pos(cx, base), pos(cx, child)), (b0, c0), "one undo puts both back");
    // Esc while dragging.
    cx.executor().advance_clock(std::time::Duration::from_millis(600));
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_mouse_move(p, None, Modifiers::default());
    v.simulate_mouse_down(p, MouseButton::Left, Modifiers::default());
    v.simulate_mouse_move(q, Some(MouseButton::Left), Modifiers::default());
    // Esc through a key binding (the app's Cancel action), the button still held.
    cx.update(|cx| cx.bind_keys([gpui_kit::KeyBinding::new("escape", noshape_app_core::actions::Cancel, Some("Drawing && !Input"))]));
    draw(cx, window);
    let state = |cx: &mut TestAppContext| cx.update(|cx| (format!("{:?}", std::mem::discriminant(&editor.read(cx).drag)), editor.read(cx).view_drag_cancelled, cx.update_window(window, |_, w, cx| editor.read(cx).focus.is_focused(w)).unwrap_or(false)));
    let before = state(cx);
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_keystrokes("escape");
    let after = state(cx);
    assert!(after.1, "Esc marked the drag cancelled: before {before:?}, after {after:?}");
    draw(cx, window);
    assert_ne!(shown(cx, base), Some(b0), "the preview stays while the button is held");
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_mouse_up(q, MouseButton::Left, Modifiers::default());
    draw(cx, window);
    let rel = cx.update(|cx| { let e = editor.read(cx); (format!("{:?}", std::mem::discriminant(&e.drag)), e.preview.is_some(), e.view_drag_cancelled, e.drawing.sheets[e.sheet].view(base).map(|v| v.position)) });
    assert_eq!((pos(cx, base), pos(cx, child)), (b0, c0), "the release puts it back: before {before:?} after {after:?} release {rel:?}");
    assert_eq!(shown(cx, base), None, "no preview left");
    // Two views selected and one of them dragged, or only the other one selected: both move with the pointer while the
    // button is held, by the same amount, and the selection stays (live2 hm1224-drw-viewdrag s59-62, -viewdrag2 s51-54);
    // the undo puts them back unselected.
    let by = |a: Option<[f64; 2]>, from: [f64; 2]| a.map(|a| [((a[0] - from[0]) * 1e6).round(), ((a[1] - from[1]) * 1e6).round()]);
    for selected in [vec![Sel::View(child), Sel::View(base)], vec![Sel::View(child)]] {
        cx.update(|cx| editor.update(cx, |e, _| e.selection = selected.clone()));
        cx.executor().advance_clock(std::time::Duration::from_millis(600));
        let mut v = VisualTestContext::from_window(window, cx);
        v.simulate_mouse_move(p, None, Modifiers::default());
        v.simulate_mouse_down(p, MouseButton::Left, Modifiers::default());
        v.simulate_mouse_move(q, Some(MouseButton::Left), Modifiers::default());
        draw(cx, window);
        let held = by(shown(cx, base), b0);
        assert!(held.is_some_and(|m| m[0] != 0.0 && m[1] != 0.0), "{held:?}");
        assert_eq!(by(shown(cx, child), c0), held, "the other selected view moves too");
        let mut v = VisualTestContext::from_window(window, cx);
        v.simulate_mouse_up(q, MouseButton::Left, Modifiers::default());
        draw(cx, window);
        assert_eq!((by(Some(pos(cx, base)), b0), by(Some(pos(cx, child)), c0)), (held, held));
        assert_eq!(cx.update(|cx| editor.read(cx).selection.clone()), selected, "the selection stays");
        cx.update(|cx| editor.update(cx, |e, cx| e.doc.update(cx, |d, cx| d.undo(cx))));
        draw(cx, window);
        assert_eq!((pos(cx, base), pos(cx, child)), (b0, c0), "one undo puts both back");
        assert!(cx.update(|cx| editor.read(cx).selection.is_empty()), "unselected by the undo");
    }
    // What the undone step didn't touch is unselected too (live hm1224-drw-sectiondrag s64: a line of the Top view).
    cx.update(|cx| editor.update(cx, |e, cx| e.delete_view(child, cx)));
    draw(cx, window);
    cx.update(|cx| editor.update(cx, |e, _| e.selection = vec![Sel::View(base)]));
    cx.update(|cx| editor.update(cx, |e, cx| e.doc.update(cx, |d, cx| d.undo(cx))));
    draw(cx, window);
    assert_eq!((pos(cx, base), pos(cx, child)), (b0, c0), "the deleted view is back, the other where it was");
    assert!(cx.update(|cx| editor.read(cx).selection.is_empty()), "nothing selected after the undo");
}

/// Live hm1224-drw-box (s99-104): Esc while a box is dragged takes the box off at once and the release selects nothing;
/// a box over empty sheet keeps what was selected (drawing-feel-1118 F).
#[gpui::test]
fn esc_takes_a_dragged_box_off_and_an_empty_box_keeps_the_selection(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-box-esc");
    real_sheet(cx, window, &editor);
    let pl = cx.update(|cx| editor.read(cx).built.as_ref().and_then(|b| b.placements.first().copied())).expect("a view");
    let pad = 12.0;
    let (a, b) = ([pl.min[0] - pad, pl.min[1] - pad], [pl.max[0] + pad, pl.max[1] + pad]);
    let drag_box = |cx: &mut TestAppContext, a: [f64; 2], b: [f64; 2], esc: bool| {
        cx.executor().advance_clock(std::time::Duration::from_millis(600));
        let (p, q) = (at_window(cx, &editor, a), at_window(cx, &editor, b));
        let mut v = VisualTestContext::from_window(window, cx);
        v.simulate_mouse_move(p, None, Modifiers::default());
        v.simulate_mouse_down(p, MouseButton::Left, Modifiers::default());
        v.simulate_mouse_move(q, Some(MouseButton::Left), Modifiers::default());
        if esc {
            cx.update(|cx| editor.update(cx, |e, cx| e.cancel(cx)));
            assert!(cx.update(|cx| matches!(editor.read(cx).drag, noshape_scene::drawing_tools::Drag::None)), "no box left");
            VisualTestContext::from_window(window, cx).simulate_mouse_move(q + Point::new(px(5.), px(5.)), Some(MouseButton::Left), Modifiers::default());
        }
        let mut v = VisualTestContext::from_window(window, cx);
        v.simulate_mouse_up(q, MouseButton::Left, Modifiers::default());
        draw(cx, window);
        cx.update(|cx| editor.read(cx).selection.clone())
    };
    // Another view selected first: Esc mid-box doesn't clear it.
    let other = cx.update(|cx| editor.read(cx).built.as_ref().and_then(|b| b.placements.iter().find(|p| p.id != pl.id).map(|p| p.id))).expect("a second view");
    cx.update(|cx| editor.update(cx, |e, _| e.selection = vec![Sel::View(other)]));
    let sel = drag_box(cx, a, b, true);
    assert_eq!(sel, vec![Sel::View(other)], "Esc mid-box: the release selects nothing and clears nothing");
    let sel = drag_box(cx, a, b, false);
    assert!(sel.iter().any(|s| view_of(&Some(*s)) == Some(pl.id)), "the same box without Esc takes the view: {sel:?}");
    // A box well away from every view, on empty sheet.
    let far = cx.update(|cx| {
        let e = editor.read(cx);
        let ps = &e.built.as_ref().expect("built").placements;
        let top = ps.iter().map(|p| p.max[1]).fold(f64::MIN, f64::max);
        let left = ps.iter().map(|p| p.min[0]).fold(f64::MAX, f64::min);
        ([left, top + 8.0], [left + 10.0, top + 14.0])
    });
    let kept = drag_box(cx, far.0, far.1, false);
    assert_eq!(kept, sel, "an empty box keeps the selection");
}

/// Live2 place-1118: Auxiliary view: the view being placed is a grey preview in the thin frame with no letters and no
/// label, its fold line midway between the parent's edge and the preview's frame; with the pointer over the parent the
/// preview sits on it.
#[gpui::test]
fn an_auxiliary_views_preview_is_grey_framed_without_letters_and_shows_over_its_parent(cx: &mut TestAppContext) {
    use noshape_model::drawing::ViewKind;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-aux-ghost");
    real_sheet(cx, window, &editor);
    let (base, centre, edge) = cx.update(|cx| {
        let e = editor.read(cx);
        let v = e.current_sheet().views.iter().find(|v| matches!(v.kind, ViewKind::Base { .. })).expect("a base view");
        let g = e.geoms.get(&v.id).cloned().expect("geometry");
        (v.id, v.position, [g.max[0], (g.min[1] + g.max[1]) / 2.0])
    });
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Auxiliary { parent: None }, cx)));
    draw(cx, window);
    let place = |cx: &mut TestAppContext, at: [f64; 2]| {
        cx.update_window(window, |_, _, cx| {
            editor.update(cx, |e, cx| {
                if let Some(d) = &mut e.aux_dlg {
                    d.anchor = Some(edge);
                }
                e.tool = Tool::Auxiliary { parent: Some((base, [0.0, 1.0])) };
                e.cursor = at;
                e.update_preview(cx);
            })
        })
        .unwrap();
        draw(cx, window);
    };
    // Twice: the second preview takes the first one's box for its fold line.
    place(cx, [centre[0] + 90.0, centre[1]]);
    place(cx, [centre[0] + 90.0, centre[1]]);
    cx.update(|cx| {
        let e = editor.read(cx);
        let id = e.placing_view().expect("the auxiliary view previewed");
        let v = e.preview.as_ref().and_then(|d| d.sheets.get(e.sheet)).and_then(|s| s.view(id)).cloned().expect("in the preview");
        let a = v.aux_ref.clone().expect("its reference indicator");
        assert!(v.hide_label && a.letter.is_empty(), "no label, no letters");
        let (pl, ppl) = (e.placement(id).expect("framed"), e.placement(base).expect("the parent"));
        let (edge_x, frame_x) = (ppl.to_sheet(edge)[0], pl.min[0] - e.tol_mm(8.0));
        let off = a.offset.expect("the fold line placed");
        assert!((edge_x + off - (edge_x + frame_x) / 2.0).abs() < 0.05, "midway: edge {edge_x}, frame {frame_x}, line at {}", edge_x + off);
    });
    place(cx, centre);
    assert!(cx.update(|cx| editor.read(cx).placing_view().is_some()), "over the parent the preview shows");
}

/// Live2 place-1118: Break view: a zigzag break line at the pointer over the view (none off it), each click places
/// one, and after the second the view shows broken at once, before ✓.
#[gpui::test]
fn a_break_line_follows_the_pointer_and_two_clicks_break_the_view_at_once(cx: &mut TestAppContext) {
    use noshape_model::drawing::ViewKind;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-break-preview");
    real_sheet(cx, window, &editor);
    let (base, pl) = cx.update(|cx| {
        let e = editor.read(cx);
        let v = e.current_sheet().views.iter().find(|v| matches!(v.kind, ViewKind::Base { .. })).map(|v| v.id).expect("a base view");
        (v, e.placement(v).expect("placed"))
    });
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Break { parent: None, first: None, vertical: true }, cx)));
    draw(cx, window);
    let x = |t: f64| [pl.min[0] + (pl.max[0] - pl.min[0]) * t, (pl.min[1] + pl.max[1]) / 2.0];
    let zigzags = |cx: &mut TestAppContext, at: [f64; 2]| {
        cx.update_window(window, |_, _, cx| {
            editor.update(cx, |e, cx| {
                e.cursor = at;
                e.update_preview(cx);
            })
        })
        .unwrap();
        cx.update(|cx| editor.read(cx).overlay.tinted.iter().filter(|(pts, rgb, _)| pts.len() == 6 && *rgb == [0, 0, 0, 255]).count())
    };
    assert_eq!(zigzags(cx, x(0.3)), 1, "a zigzag at the pointer over the view");
    assert_eq!(zigzags(cx, [pl.max[0] + 30.0, pl.max[1] + 30.0]), 0, "none off it");
    click_sheet(cx, window, &editor, x(0.3));
    assert_eq!(zigzags(cx, x(0.7)), 2, "the first one placed and one at the pointer");
    click_sheet(cx, window, &editor, x(0.7));
    cx.update(|cx| {
        let e = editor.read(cx);
        assert!(e.drawing_sheet().view(base).is_some_and(|v| v.breaks.is_empty()), "not applied before ✓");
        let shown = e.preview.as_ref().and_then(|d| d.sheets.get(e.sheet)).and_then(|s| s.view(base)).map(|v| v.breaks.len());
        assert_eq!(shown, Some(1), "the view broken in the preview");
        assert_eq!(e.placement(base).map(|p| p.nbreaks), Some(1), "and drawn broken");
    });
}

/// Every symbol the drawing dialogs offer is drawn on the sheet, not as a missing glyph's box; the app's symbol font is
/// made from the same glyphs (GDT-SYMBOL-FONT).
#[test]
fn every_symbol_offered_has_a_glyph() {
    use noshape_model::drawing::font::{fill_supported, has_glyph};
    let offered = crate::drawing_gdt::PALETTE.iter().map(|s| s.0).chain(crate::drawing_gdt::GDT_TYPES.iter().map(|s| s.0)).chain(crate::drawing_callout::SYMBOLS.iter().map(|s| s.0)).chain(crate::drawing_note::SYMBOLS).chain(crate::drawing_palette::SYMBOLS);
    let missing: String = offered.flat_map(str::chars).filter(|c| !has_glyph(*c) && !fill_supported(&c.to_string())).collect();
    assert_eq!(missing, "");
}

/// Live hm1225-drw-breakdrag (two takes): one of a break's lines dragged moves alone. Held, only its orange ghost goes with
/// the pointer; let go, the view is narrower or wider by the pull round its middle, the gap as wide as before, nothing
/// selected; one undo step.
#[gpui::test]
fn a_break_line_dragged_moves_alone_and_the_view_keeps_its_middle(cx: &mut TestAppContext) {
    use noshape_model::drawing::{ViewBreak, ViewKind};
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-break-drag");
    real_sheet(cx, window, &editor);
    let view = cx.update(|cx| editor.read(cx).current_sheet().views.iter().find(|v| matches!(v.kind, ViewKind::Base { .. })).map(|v| v.id).expect("a base view"));
    cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let pl = e.placement(view).expect("placed");
            let at = |t: f64| pl.to_view([pl.min[0] + (pl.max[0] - pl.min[0]) * t, pl.position[1]])[0];
            let b = ViewBreak { vertical: true, a: at(0.3), b: at(0.7), gap_mm: 12.0, style: Default::default() };
            e.edit_sheet("Break", cx, |s| s.view_mut(view).expect("the view").breaks.push(b));
        })
    });
    draw(cx, window);
    // The view's two ends and its two break lines, across the sheet.
    let shape = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let e = editor.read(cx);
            let pl = e.placement(view).expect("placed");
            let lines = e.break_lines(view, 0).expect("its lines").map(|l| l[0][0]);
            [pl.min[0], lines[0], lines[1], pl.max[0]]
        })
    };
    let near = |p: [f64; 4], q: [f64; 4]| p.iter().zip(q).all(|(a, b)| (a - b).abs() < 0.4);
    let undos = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).doc.read(cx).session.undo_len());
    let away = [240.0, 150.0];
    let read = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).ui_drawing_state(cx)["selection"].as_array().map_or(0, Vec::len));
    let pull = |cx: &mut TestAppContext, second: usize, by: [f64; 2]| {
        let (was, steps) = (shape(cx), undos(cx));
        let p = cx.update(|cx| editor.read(cx).break_lines(view, 0).expect("its lines")[second][0]);
        let mut held = (was, Vec::new());
        drag_sheet(cx, window, &editor, p, [p[0] + by[0], p[1] + by[1]], |cx| {
            let ghosts = cx.update(|cx| editor.read(cx).overlay.tinted.iter().map(|(l, ..)| l[0][0]).collect::<Vec<_>>());
            held = (shape(cx), ghosts);
        });
        assert!(near(held.0, was), "held: the view as it was: {was:?} to {:?}", held.0);
        assert!(held.1.len() == 2 && (held.1[second] - p[0] - by[0]).abs() < 0.4 && (held.1[1 - second] - was[2 - second]).abs() < 0.4, "held: the ghost with the pointer, the other line in place: {:?}", held.1);
        assert_eq!((undos(cx), cx.update(|cx| editor.read(cx).selection.len())), (steps + 1, 0), "one step, nothing selected");
        let lit = cx.update(|cx| editor.read(cx).hover.and_then(|h| editor.read(cx).sel_of_pick(h)));
        assert_eq!((lit, read(cx)), (Some(Sel::Break(view, 0)), 1), "let go, the line stays lit");
        assert_ne!(lit_at(cx, window, &editor, away), Some(Sel::Break(view, 0)), "until the pointer moves");
        (was, shape(cx))
    };
    // Hovered, either line lights both with a grip in the middle of each, and reads as an edge of the view; Delete does
    // nothing then. Clicked, the break is selected, and Delete takes it away (live hm1226-drw-breakhover).
    let middles = cx.update(|cx| editor.read(cx).break_lines(view, 0).expect("its lines")).map(|l| (l[0], l[l.len() - 1])).map(|(a, b)| [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]);
    let state = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let e = editor.read(cx);
            let b = e.built.as_ref().expect("built");
            let lit = e.hover.and_then(|h| e.sel_of_pick(h));
            let of = e.picks_of(Sel::Break(view, 0));
            let mut grips: Vec<_> = b.geometry.grips.iter().filter(|g| of.contains(&g.pick)).map(|g| g.pos).collect();
            grips.sort_by(|p, q| p[0].total_cmp(&q[0]));
            (lit == Some(Sel::Break(view, 0)), grips, e.ui_drawing_state(cx)["selection"].as_array().map_or(0, Vec::len))
        })
    };
    for m in middles {
        let _ = lit_at(cx, window, &editor, m);
        let (lit, grips, read) = state(cx);
        assert!(lit && read == 1, "hovered at {m:?}: lit {lit}, {read} read as selected");
        assert!(grips.len() == 2 && grips.iter().zip(&middles).all(|(g, m)| (g[0] - m[0]).abs() + (g[1] - m[1]).abs() < 1e-6), "a grip in the middle of each: {grips:?}");
    }
    let breaks = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).current_sheet().view(view).expect("the view").breaks.len());
    let delete = |cx: &mut TestAppContext| {
        cx.update(|cx| editor.update(cx, |e, cx| e.delete_selection(cx)));
        draw(cx, window);
        breaks(cx)
    };
    assert_eq!(delete(cx), 1, "only hovered: Delete does nothing");
    assert_eq!(click_at(cx, window, &editor, middles[1], Modifiers::default()), [Sel::Break(view, 0)]);
    let _ = lit_at(cx, window, &editor, away);
    assert_eq!(read(cx), 1, "selected, it reads so with the pointer elsewhere");
    assert_eq!(delete(cx), 0, "selected: Delete takes the whole break");
    cx.update(|cx| editor.read(cx).doc.clone().update(cx, |d, cx| d.undo(cx)));
    draw(cx, window);
    assert_eq!((breaks(cx), cx.update(|cx| editor.read(cx).selection.len())), (1, 0), "one Undo brings it back, not selected");
    let half = 5.0 / 2.0;
    let (was, now) = pull(cx, 0, [-5.0, 0.0]);
    assert!(near(now, [was[0] + half, was[1] - half, was[2] - half, was[3] - half]), "the first line to the left: narrower: {was:?} to {now:?}");
    let (was, now) = pull(cx, 1, [5.0, 3.0]);
    assert!(near(now, [was[0] + half, was[1] + half, was[2] + half, was[3] - half]), "the second to the right: narrower: {was:?} to {now:?}");
    let (was, now) = pull(cx, 0, [8.0, 0.0]);
    assert!(near(now, [was[0] - 4.0, was[1] + 4.0, was[2] + 4.0, was[3] + 4.0]), "the first back to the right: wider: {was:?} to {now:?}");
}

/// Live2 place-1118 (pin-block-asm-drawing): placing a BOM table, its fixed corner (top right) snaps to the border
/// frame's corner with a hollow orange square from 5 and 8.6 px, not 12.8; the table under the pointer is not lit (live
/// draws it in black lines).
#[gpui::test]
fn a_placed_bom_tables_corner_snaps_to_the_frames_corner_within_10_px(cx: &mut TestAppContext) {
    use crate::drawing_scene::SnapMark;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-bom-corner");
    real_sheet(cx, window, &editor);
    let corner = cx.update(|cx| {
        editor.update(cx, |e, _| {
            e.sources.values_mut().for_each(|s| s.assembly = true);
            e.tool = Tool::Table { kind: noshape_scene::drawing_tools::TableTool::Bom, view: None, origin: None };
            e.sync_table_dlg();
            let [_, _, x1, y1] = e.current_sheet().size.frame_rect();
            [x1, y1]
        })
    });
    draw(cx, window);
    for (px_off, snaps) in [(5.0, true), (8.6, true), (12.8, false)] {
        let mm = cx.update(|cx| editor.read(cx).tol_mm(px_off)) / std::f64::consts::SQRT_2;
        let at = at_window(cx, &editor, [corner[0] - mm, corner[1] - mm]);
        VisualTestContext::from_window(window, cx).simulate_mouse_move(at, None, Modifiers::default());
        draw(cx, window);
        cx.update(|cx| {
            let e = editor.read(cx);
            assert!(e.table_dlg_preview().is_some(), "the table follows the pointer");
            let snapped = (e.cursor[0] - corner[0]).hypot(e.cursor[1] - corner[1]) < 1e-9;
            assert_eq!(snapped, snaps, "{px_off} px off the corner: at {:?}", e.cursor);
            let mark = e.overlay.marks.iter().any(|(p, k, _)| *k == SnapMark::Box && *p == corner);
            assert_eq!(mark, snaps, "{px_off} px: the orange square");
            let lit = e.hover.and_then(|h| e.built.as_ref().and_then(|b| b.picks.get(h as usize)).cloned());
            assert!(!matches!(lit, Some(noshape_model::drawing::build::PickTarget::Table(_))), "the table being placed is not lit: {lit:?}");
        });
    }
}

/// qa DRW-TABLE-PREVIEW-UNDER-PANEL (workflow 10 s3-5): placing a BOM table, live draws nothing while the pointer is on
/// the table's panel; back over the sheet the table follows it again.
#[gpui::test]
fn a_bom_table_being_placed_is_not_drawn_while_the_pointer_is_on_its_panel(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-bom-under-panel");
    real_sheet(cx, window, &editor);
    cx.update(|cx| {
        editor.update(cx, |e, _| {
            e.sources.values_mut().for_each(|s| s.assembly = true);
            e.tool = Tool::Table { kind: noshape_scene::drawing_tools::TableTool::Bom, view: None, origin: None };
            e.sync_table_dlg();
        })
    });
    draw(cx, window);
    let shown = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let e = editor.read(cx);
            let tables = |d: &noshape_model::drawing::Drawing| d.sheets.get(e.sheet).map_or(0, |s| s.tables.len());
            (e.preview.as_ref().map_or(0, tables) > tables(&e.drawing), e.infer_lines.len())
        })
    };
    let sheet = cx.update(|cx| {
        let [x0, y0, x1, y1] = editor.read(cx).current_sheet().size.frame_rect();
        [x0 + (x1 - x0) * 0.6, y0 + (y1 - y0) * 0.5]
    });
    let on_sheet = at_window(cx, &editor, sheet);
    VisualTestContext::from_window(window, cx).simulate_mouse_move(on_sheet, None, Modifiers::default());
    draw(cx, window);
    assert!(shown(cx).0, "over the sheet the table follows the pointer");
    let panel = VisualTestContext::from_window(window, cx).debug_bounds("dr-table-dlg").expect("the table panel");
    VisualTestContext::from_window(window, cx).simulate_mouse_move(panel.center(), None, Modifiers::default());
    draw(cx, window);
    assert_eq!(shown(cx), (false, 0), "on the panel: no table, no guide");
    VisualTestContext::from_window(window, cx).simulate_mouse_move(on_sheet, None, Modifiers::default());
    draw(cx, window);
    assert!(shown(cx).0, "back over the sheet it follows again");
}

/// Live2 place-1118: Crop view (Spline): the profile being drawn is black and open through the points to the pointer,
/// with a red ✕ and a pink inference line while the pointer is in line with the first point; it closes onto the first point at 5 and 3 px, not at 8,
/// and a click there ends it.
#[gpui::test]
fn a_crop_spline_is_drawn_open_and_closes_within_6_px_of_its_first_point(cx: &mut TestAppContext) {
    use noshape_model::drawing::ViewKind;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-crop-spline");
    real_sheet(cx, window, &editor);
    let pl = cx.update(|cx| {
        let e = editor.read(cx);
        let v = e.current_sheet().views.iter().find(|v| matches!(v.kind, ViewKind::Base { .. })).map(|v| v.id).expect("a base view");
        e.placement(v).expect("placed")
    });
    cx.update(|cx| editor.update(cx, |e, cx| e.start_crop(cx)));
    draw(cx, window);
    let at = |u: f64, v: f64| [pl.min[0] + (pl.max[0] - pl.min[0]) * u, pl.min[1] + (pl.max[1] - pl.min[1]) * v];
    let first = at(0.3, 0.6);
    for p in [first, at(0.7, 0.65), at(0.6, 0.3)] {
        click_sheet(cx, window, &editor, p);
    }
    let look = |cx: &mut TestAppContext, p: [f64; 2]| {
        cx.update_window(window, |_, _, cx| {
            editor.update(cx, |e, cx| {
                e.cursor = p;
                e.hover_snap = None;
                e.update_preview(cx);
            })
        })
        .unwrap();
        cx.update(|cx| {
            let e = editor.read(cx);
            let curve = e.overlay.tinted.iter().find(|(_, rgb, _)| *rgb == [0, 0, 0, 255]).map(|(pts, _, _)| pts.clone()).expect("the black profile");
            let (a, b) = (curve[0], curve[curve.len() - 1]);
            ((a[0] - b[0]).hypot(a[1] - b[1]) < 1e-9, !e.overlay.crosses.is_empty() && !e.overlay.infer.is_empty())
        })
    };
    let px = |cx: &mut TestAppContext, d: f64| {
        let mm = cx.update(|cx| editor.read(cx).tol_mm(d));
        [first[0] + mm, first[1]]
    };
    let far = at(0.4, 0.2);
    assert_eq!(look(cx, far), (false, false), "open to the pointer; out of line with the first point: no ✕, no line");
    // In line with the first point within 8 px (live2 wake-1118: 0–8 yes, 12 no): the line from it to a ✕ where the
    // pointer snaps onto it.
    for (d, inline) in [(8.0, true), (12.0, false)] {
        let mm = cx.update(|cx| editor.read(cx).tol_mm(d));
        let p = [far[0], first[1] + mm];
        assert_eq!(look(cx, p).1, inline, "{d} px off the first point's y");
        let end = cx.update(|cx| editor.read(cx).overlay.tinted.iter().find(|(_, rgb, _)| *rgb == [0, 0, 0, 255]).and_then(|(pts, _, _)| pts.last().copied()));
        assert_eq!(end.is_some_and(|q| (q[1] - first[1]).abs() < 1e-4), inline, "{d} px: the profile ends on the line: {end:?} for {first:?}");
    }
    for (d, closed) in [(12.0, false), (8.0, false), (5.0, true), (3.0, true)] {
        let p = px(cx, d);
        assert_eq!(look(cx, p).0, closed, "{d} px from the first point");
    }
    let p = px(cx, 3.0);
    click_sheet(cx, window, &editor, p);
    assert!(cx.update(|cx| editor.read(cx).crop_dlg.as_ref().is_some_and(|d| d.pending.is_some())), "the click on the first point ends it");
}

/// Live drw-hover-1122: a hovered or selected centerline keeps its dashes in tan / orange, as many pieces as drawn plain.
#[gpui::test]
fn a_lit_centerline_stays_dashed(cx: &mut TestAppContext) {
    use noshape_model::drawing::{Annotation, AnnotationKind};
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-centerline-dashed");
    real_sheet(cx, window, &editor);
    let id = cx.update(|cx| editor.update(cx, |e, cx| {
        let view = e.built.as_ref().and_then(|b| b.placements.first().copied()).expect("a view").id;
        let id = e.current_sheet().next_annotation_id();
        e.edit_sheet("Centerline", cx, |s| s.annotations.push(Annotation { id, kind: AnnotationKind::Centerline { view, a: [-20.0, 0.0], b: [20.0, 0.0], tips: [0.0; 2] }, ..Default::default() }));
        id
    }));
    real_sheet(cx, window, &editor);
    let (plain, hovered, selected) = cx.update(|cx| {
        let e = editor.read(cx);
        let b = e.built.clone().expect("built");
        let picks = e.picks_of(Sel::Annotation(id));
        let g = &b.geometry;
        let plain: usize = g.lines.iter().enumerate().filter(|(_, l)| picks.contains(&l.pick)).map(|(i, l)| noshape_model::drawing::sheet::dash(&l.points, l.closed, &g.line_pen(i).1, g.line_dash_phase(i)).len()).sum();
        (plain, e.tinted_pieces(&b, &picks, crate::drawing_view::sheet_marks().hover.hex()).len(), e.tinted_pieces(&b, &picks, crate::drawing_view::sheet_marks().selected.hex()).len())
    });
    assert!(plain > 2, "the centerline is dashed: {plain} pieces");
    assert_eq!(hovered, plain, "hovered: the same dashes");
    assert_eq!(selected, plain, "selected: the same dashes");
}

/// Live drw-hover-1122: a hovered or selected annotation's text sits on a box 0.5 h wider at each end and 0.4 h taller
/// above and below than its glyphs, turned with it.
#[test]
fn the_hover_box_pads_the_glyphs_as_live() {
    use noshape_model::drawing::font::text_width;
    use noshape_model::drawing::sheet::{Anchor, Text2};
    let t = Text2 { pos: [10.0, 20.0], height: 12.0, text: "NOTE".into(), angle: 0.0, anchor: Anchor::BottomLeft, pick: 0 };
    let b = crate::drawing_view::hover_box(&t);
    let w = text_width("NOTE", 12.0);
    let near = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).hypot(p[1] - q[1]) < 1e-9;
    assert!(near(b[0], [4.0, 15.2]) && near(b[2], [16.0 + w, 36.8]), "{b:?}");
    let r = crate::drawing_view::hover_box(&Text2 { angle: std::f64::consts::FRAC_PI_2, ..t });
    assert!(near(r[0], [14.8, 14.0]), "turned with the text: {r:?}");
}

/// Live drw-hover-1122: with the Dimension tool a centerline lights 8 px off it, not 10, and a click on it starts its
/// dimension.
#[gpui::test]
fn the_dimension_tool_lights_a_centerline_from_8_px(cx: &mut TestAppContext) {
    use noshape_model::drawing::{Annotation, AnnotationKind};
    use noshape_scene::drawing_tools::DimTool;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-centerline-dim");
    real_sheet(cx, window, &editor);
    // A line across the first view's middle.
    let (view, a, b) = cx.update(|cx| {
        let e = editor.read(cx);
        let pl = e.built.as_ref().and_then(|b| b.placements.first().copied()).expect("a view");
        let g = e.geoms.get(&pl.id).expect("its geometry");
        let lo = g.edges.iter().flat_map(|x| x.points.iter()).fold([f64::MAX; 2], |m, p| [m[0].min(p[0]), m[1].min(p[1])]);
        let hi = g.edges.iter().flat_map(|x| x.points.iter()).fold([f64::MIN; 2], |m, p| [m[0].max(p[0]), m[1].max(p[1])]);
        let mid_y = (lo[1] + hi[1]) / 2.0;
        (pl.id, [lo[0] + (hi[0] - lo[0]) * 0.3, mid_y], [lo[0] + (hi[0] - lo[0]) * 0.7, mid_y])
    });
    let id = cx.update(|cx| editor.update(cx, |e, cx| {
        let id = e.current_sheet().next_annotation_id();
        e.edit_sheet("Centerline", cx, |s| s.annotations.push(Annotation { id, kind: AnnotationKind::Centerline { view, a, b, tips: [0.0; 2] }, ..Default::default() }));
        e.set_tool(Tool::Dimension { kind: DimTool::Linear, picks: vec![] }, cx);
        id
    }));
    draw(cx, window);
    let (mid, k) = cx.update(|cx| {
        let e = editor.read(cx);
        let pl = e.placement(view).expect("placed");
        let (p, q) = (pl.to_sheet(a), pl.to_sheet(b));
        ([(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0], 1.0 / e.zoom)
    });
    assert_eq!(lit_at(cx, window, &editor, [mid[0], mid[1] + 8.0 * k]), Some(Sel::Annotation(id)), "8 px: the centerline");
    assert_ne!(lit_at(cx, window, &editor, [mid[0], mid[1] + 10.0 * k]), Some(Sel::Annotation(id)), "10 px: not the centerline");
    click_at(cx, window, &editor, [mid[0], mid[1] + 1.0 * k], Modifiers::default());
    assert!(cx.update(|cx| editor.read(cx).pending_annotation().is_some()), "a dimension of the centerline being placed");
}

/// Live2 ann-1118: the 2 point centerline frames a view's vertex in the Note tool's hollow orange square, lit 9 px off it
/// on the diagonal and not at 10; the Dimension tool keeps its disc and 8 px.
#[gpui::test]
fn the_two_point_centerline_frames_a_vertex_from_9_px(cx: &mut TestAppContext) {
    use crate::drawing_scene::SnapMark;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-centerline-snap");
    real_sheet(cx, window, &editor);
    let corner = cx.update(|cx| {
        let e = editor.read(cx);
        let pl = e.built.as_ref().expect("built").placements.first().cloned().expect("a view");
        let g = e.geoms.get(&pl.id).cloned().expect("geometry");
        g.snaps.iter().map(|s| pl.to_sheet(s.p)).min_by(|a, b| (a[0] + a[1]).total_cmp(&(b[0] + b[1]))).expect("a vertex")
    });
    let mark_at = |cx: &mut TestAppContext, tool: Tool, px: f64| {
        cx.update_window(window, |_, _, cx| {
            editor.update(cx, |e, cx| {
                e.tool = tool;
                let mm = e.tol_mm(px) * std::f64::consts::FRAC_1_SQRT_2;
                e.cursor = [corner[0] - mm, corner[1] - mm];
                e.update_preview(cx);
            })
        })
        .unwrap();
        cx.update(|cx| editor.read(cx).overlay.marks.iter().find(|(p, _, _)| (p[0] - corner[0]).hypot(p[1] - corner[1]) < 1e-9).map(|m| m.1))
    };
    let centerline = Tool::Centerline { first: None };
    assert_eq!(mark_at(cx, centerline.clone(), 9.0), Some(SnapMark::Box), "9 px: the square");
    assert_eq!(mark_at(cx, centerline, 10.0), None, "10 px: none");
    let dim = Tool::Dimension { kind: noshape_scene::drawing_tools::DimTool::Linear, picks: vec![] };
    assert_eq!(mark_at(cx, dim.clone(), 7.0), Some(SnapMark::Disc), "the Dimension tool's disc");
    assert_eq!(mark_at(cx, dim, 9.0), None, "within its 8 px only");
}

/// A base view's longest horizontal straight edge on the sheet (its ends) and the way out of the view from it.
fn horizontal_edge(cx: &mut TestAppContext, editor: &Entity<DrawingEditor>) -> ([f64; 2], [f64; 2], f64) {
    use noshape_model::drawing::ViewKind;
    use noshape_model::drawing::views::EdgeGeom;
    cx.update(|cx| {
        let e = editor.read(cx);
        let v = e.current_sheet().views.iter().find(|v| matches!(v.kind, ViewKind::Base { .. })).map(|v| v.id).expect("a base view");
        let pl = e.placement(v).expect("placed");
        let g = e.geoms.get(&v).cloned().expect("geometry");
        let (a, b) = g
            .model_edges
            .iter()
            .filter_map(|me| match me.geom {
                EdgeGeom::Line { a, b } => Some((pl.to_sheet(a), pl.to_sheet(b))),
                _ => None,
            })
            .filter(|(a, b)| (a[1] - b[1]).abs() < 1e-6)
            .max_by(|x, y| (x.1[0] - x.0[0]).abs().total_cmp(&(y.1[0] - y.0[0]).abs()))
            .expect("a horizontal edge");
        let (a, b) = if a[0] < b[0] { (a, b) } else { (b, a) };
        let out = if a[1] > (pl.min[1] + pl.max[1]) / 2.0 { 1.0 } else { -1.0 };
        (a, b, out)
    })
}

/// Live2 ann-1118: the Datum tool lights the hovered edge; after the edge click the box rides a leader square to the
/// edge, its foot under the pointer and kept within the edge's ends (no rubber band).
#[gpui::test]
fn a_datums_leader_stays_square_to_its_edge_within_the_edges_ends(cx: &mut TestAppContext) {
    use noshape_model::drawing::AnnotationKind;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-datum-square");
    real_sheet(cx, window, &editor);
    let (a, b, out) = horizontal_edge(cx, &editor);
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Datum { anchor: None }, cx)));
    draw(cx, window);
    let mid = [(a[0] + b[0]) / 2.0, a[1]];
    assert!(matches!(lit_at(cx, window, &editor, mid), Some(Sel::Edge(..))), "the hovered edge lit");
    click_sheet(cx, window, &editor, mid);
    let datum_at = |cx: &mut TestAppContext, p: [f64; 2]| {
        cx.update_window(window, |_, _, cx| {
            editor.update(cx, |e, cx| {
                e.cursor = p;
                e.update_preview(cx);
            })
        })
        .unwrap();
        cx.update(|cx| {
            let e = editor.read(cx);
            assert!(e.overlay.lines.is_empty(), "no rubber band");
            let ann = e.preview.as_ref().and_then(|d| d.sheets.get(e.sheet)).and_then(|s| s.annotations.last()).cloned().expect("the datum previewed");
            let AnnotationKind::Datum { anchor, .. } = ann.kind else { panic!("a datum: {:?}", ann.kind) };
            (anchor, ann.position)
        })
    };
    let near = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).hypot(p[1] - q[1]) < 1e-6;
    let over = [a[0] + (b[0] - a[0]) * 0.3, a[1] + out * 20.0];
    let (foot, box_at) = datum_at(cx, over);
    assert!(near(foot, [over[0], a[1]]) && near(box_at, over), "the foot under the pointer: {foot:?} / {box_at:?}");
    let past = [b[0] + 30.0, a[1] + out * 15.0];
    let (foot, box_at) = datum_at(cx, past);
    assert!(near(foot, b) && near(box_at, [b[0], past[1]]), "past the end: the edge's end, square to it: {foot:?} / {box_at:?}");
}

/// Live hm1225-drw-datumdrag: a placed datum's letter dragged by itself only slides along its leader, square to the edge:
/// sideways it stays, outwards it goes as far as the pointer does, and over the edge it stands on the other side.
#[gpui::test]
fn a_datums_letter_dragged_stays_square_to_its_edge(cx: &mut TestAppContext) {
    use noshape_model::drawing::AnnotationKind;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-datum-drag");
    real_sheet(cx, window, &editor);
    let (a, b, out) = horizontal_edge(cx, &editor);
    let mid = [(a[0] + b[0]) / 2.0, a[1]];
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Datum { anchor: None }, cx)));
    draw(cx, window);
    click_sheet(cx, window, &editor, mid);
    click_sheet(cx, window, &editor, [mid[0], mid[1] + out * 12.0]);
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Select, cx)));
    draw(cx, window);
    let datum = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let found = editor.read(cx).current_sheet().annotations.iter().find_map(|x| match x.kind {
                AnnotationKind::Datum { anchor, .. } => Some((anchor, x.position)),
                _ => None,
            });
            found.expect("the datum placed")
        })
    };
    let near = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).hypot(p[1] - q[1]) < 0.4;
    let (foot, first) = datum(cx);
    assert!(near(foot, mid) && near(first, [mid[0], mid[1] + out * 12.0]), "placed: {foot:?} / {first:?}");
    for (by, height) in [([10.0, 0.0], 12.0), ([10.0, 6.0], 18.0), ([30.0, -4.0], 14.0), ([0.0, -30.0], -16.0)] {
        let (_, at) = datum(cx);
        drag_sheet(cx, window, &editor, at, [at[0] + by[0], at[1] + out * by[1]], |_| {});
        let (still, now) = datum(cx);
        assert!(near(still, foot) && near(now, [foot[0], foot[1] + out * height]), "pulled by {by:?}: {at:?} to {now:?}, the foot {still:?}");
    }
}

/// Live2 ann-1118: the Surface finish tool previews the symbol at the pointer, standing on the hovered edge; a click
/// places it at once and the next preview follows the pointer.
#[gpui::test]
fn the_surface_finish_symbol_follows_the_pointer_before_and_after_a_click(cx: &mut TestAppContext) {
    use noshape_model::drawing::AnnotationKind;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-sf-preview");
    real_sheet(cx, window, &editor);
    let (a, b, out) = horizontal_edge(cx, &editor);
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::SurfaceFinish, cx)));
    draw(cx, window);
    let shown = |cx: &mut TestAppContext, p: [f64; 2]| {
        cx.update_window(window, |_, _, cx| {
            editor.update(cx, |e, cx| {
                e.cursor = p;
                e.update_hover(cx);
                e.update_preview(cx);
            })
        })
        .unwrap();
        cx.update(|cx| {
            let e = editor.read(cx);
            let have = e.drawing_sheet().annotations.len();
            let s = e.preview.as_ref().and_then(|d| d.sheets.get(e.sheet))?;
            (s.annotations.len() == have + 1).then(|| s.annotations.last().cloned()).flatten().and_then(|x| match x.kind {
                AnnotationKind::SurfaceFinish { on, .. } => Some((x.position, on.is_some())),
                _ => None,
            })
        })
    };
    let mid = [(a[0] + b[0]) / 2.0, a[1]];
    assert_eq!(shown(cx, mid), Some((mid, true)), "on the hovered edge, standing on it");
    let read = cx.update(|cx| editor.read(cx).ui_drawing_state(cx)["selection"].as_array().map_or(0, |a| a.iter().filter(|x| x["kind"] == "EDGE").count()));
    assert_eq!(read, 1, "the state names the lit edge's view (live2 hm1227-drw-symdrag3 s4)");
    click_sheet(cx, window, &editor, mid);
    let placed = cx.update(|cx| editor.read(cx).drawing_sheet().annotations.iter().filter(|x| matches!(x.kind, AnnotationKind::SurfaceFinish { .. })).count());
    assert_eq!(placed, 1, "placed at once");
    let free = [mid[0] + 25.0, a[1] + out * 25.0];
    assert_eq!(shown(cx, free).map(|s| s.0), Some(free), "the next symbol at the pointer");
}

/// Live hm1227-drw-symdrag2, -symdrag3: a finish symbol on an edge and a weld stay when dragged by their lines (the drag
/// is a click), their tips slide along the edge with the edge selected, and a finish symbol on the bare sheet follows the
/// pointer and isn't left selected.
#[gpui::test]
fn a_symbol_on_an_edge_moves_by_its_tip_only_and_a_free_one_follows_the_pointer(cx: &mut TestAppContext) {
    use noshape_model::drawing::{AnnotationKind, ViewKind, build::PickTarget, weld::WeldSpec};
    use noshape_scene::drawing_tools::{PICKBOX_PX, surface_finish, weld};
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-symbol-drag");
    real_sheet(cx, window, &editor);
    let (a, b, out) = horizontal_edge(cx, &editor);
    let edge = |t: f64| [a[0] + (b[0] - a[0]) * t, a[1]];
    let (view, on_edge, welded, free) = cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let view = e.current_sheet().views.iter().find(|v| matches!(v.kind, ViewKind::Base { .. })).map(|v| v.id).unwrap();
            let pl = e.placement(view).unwrap();
            let id = e.current_sheet().next_annotation_id();
            let mut stands = surface_finish(id, edge(0.25), "1.6".into(), Default::default());
            if let AnnotationKind::SurfaceFinish { on, .. } = &mut stands.kind {
                let (p, q) = (pl.to_view(a), pl.to_view(b));
                *on = Some((view, pl.to_view(edge(0.25)), [q[0] - p[0], q[1] - p[1]], false));
            }
            let arrow = weld(id + 1, Some(view), pl.to_view(edge(0.6)), WeldSpec::default(), [edge(0.75)[0], a[1] + out * 20.0]);
            let loose = surface_finish(id + 2, [edge(0.1)[0], a[1] + out * 30.0], "3.2".into(), Default::default());
            e.edit_sheet("Symbols", cx, |s| s.annotations.extend([stands, arrow, loose]));
            (view, id, id + 1, id + 2)
        })
    });
    draw(cx, window);
    let undos = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).doc.read(cx).session.undo_len());
    // The symbol's own place and its tip on the edge, on the sheet.
    let place = |cx: &mut TestAppContext, id: u64| {
        cx.update(|cx| {
            let e = editor.read(cx);
            let x = e.current_sheet().annotations.iter().find(|x| x.id == id).unwrap();
            let pl = e.placement(view).unwrap();
            match &x.kind {
                AnnotationKind::SurfaceFinish { anchor, on, .. } => (*anchor, on.map(|o| pl.to_sheet(o.1))),
                AnnotationKind::Weld { target, .. } => (x.position, Some(pl.to_sheet(*target))),
                k => panic!("{k:?}"),
            }
        })
    };
    // A point of the symbol's drawing well away from its tip.
    let body = |cx: &mut TestAppContext, id: u64, tip: [f64; 2]| {
        cx.update(|cx| {
            let e = editor.read(cx);
            let tol = e.pk().tol_mm(PICKBOX_PX);
            let far = |s: &[f64; 2]| (s[0] - tip[0]).hypot(s[1] - tip[1]) > 3.0 * tol;
            let takes = |s: &[f64; 2]| e.select_target(e.built.as_ref().unwrap().hit(*s, tol), *s) == Some(Sel::Annotation(id));
            (0..1600).map(|i| [tip[0] - 10.0 + (i % 40) as f64 * 0.5, tip[1] - 10.0 + (i / 40) as f64 * 0.5]).filter(far).find(takes).expect("the symbol's lines")
        })
    };
    let near = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).hypot(p[1] - q[1]) < 0.4;
    let picked = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).selection.clone());

    let lit_edges = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let e = editor.read(cx);
            let picks = &e.built.as_ref().unwrap().picks;
            e.related_annotations().iter().flat_map(|a| e.reference_edge_picks(*a)).map(|p| picks[p as usize].clone()).collect::<Vec<_>>()
        })
    };
    let stood_on = |cx: &mut TestAppContext, id: u64| {
        let tip = place(cx, id).1.unwrap();
        cx.update(|cx| editor.read(cx).pk().symbol_tip_at(tip).map(|(_, view, edge)| PickTarget::Edge { view, edge }).unwrap())
    };

    for (id, from) in [(on_edge, edge(0.25)), (welded, [edge(0.75)[0], a[1] + out * 20.0])] {
        for by in [[8.0, 0.0], [3.0, out * 9.0]] {
            let (was, steps, at) = (place(cx, id), undos(cx), body(cx, id, from));
            drag_sheet(cx, window, &editor, at, [at[0] + by[0], at[1] + by[1]], |_| {});
            assert_eq!((place(cx, id), undos(cx)), (was, steps), "{id} dragged by its lines by {by:?}");
            assert_eq!(picked(cx), [Sel::Annotation(id)], "{id}: the drag is a click");
            assert_eq!(lit_edges(cx), [stood_on(cx, id)], "{id} selected lights the edge it stands on");
            cx.update(|cx| editor.update(cx, |e, _| (e.selection, e.hover) = (Vec::new(), None)));
            lit_at(cx, window, &editor, at);
            assert_eq!(lit_edges(cx), [stood_on(cx, id)], "{id} hovered lights it too");
        }
    }
    for id in [on_edge, welded] {
        let ((own, tip), steps) = (place(cx, id), undos(cx));
        let tip = tip.unwrap();
        drag_sheet(cx, window, &editor, tip, [tip[0] + 8.0, tip[1] + out * 4.0], |_| {});
        let (own_now, now) = place(cx, id);
        assert!(near(now.unwrap(), [tip[0] + 8.0, tip[1]]) && own_now == own, "{id}: its tip from {tip:?} to {now:?}, its place {own:?} to {own_now:?}");
        assert_eq!(undos(cx), steps + 1, "{id}: one step");
        assert!(matches!(picked(cx)[..], [Sel::Edge(v, _)] if v == view), "{id}: the edge stays selected, {:?}", picked(cx));
    }
    for selected in [false, true] {
        let ((own, _), steps) = (place(cx, free), undos(cx));
        let at = body(cx, free, own);
        cx.update(|cx| editor.update(cx, |e, _| e.selection = if selected { vec![Sel::Annotation(free)] } else { Vec::new() }));
        // Onto the edge the second time: it stays free.
        let to = if selected { [at[0] + edge(0.4)[0] - own[0], at[1] + a[1] - own[1]] } else { [at[0] + 7.0, at[1] + out * 5.0] };
        drag_sheet(cx, window, &editor, at, to, |_| {});
        let (now, on) = place(cx, free);
        assert!(near(now, [own[0] + to[0] - at[0], own[1] + to[1] - at[1]]) && on.is_none(), "free, selected {selected}: {own:?} to {now:?}, {on:?}");
        assert_eq!((undos(cx), picked(cx)), (steps + 1, Vec::new()), "free, selected {selected}: one step, nothing selected");
    }
}

/// Live drw-dims-1123 gdt.md (gtol-1119 had recorded no leader): a click on the lit edge anchors a leader there, the
/// next click places the ⌖ frame with it at once, and the tool goes on.
#[gpui::test]
fn a_geometric_tolerance_clicked_on_an_edge_starts_a_leader_and_the_next_click_places_it(cx: &mut TestAppContext) {
    use noshape_model::drawing::AnnotationKind;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-gdt-edge");
    real_sheet(cx, window, &editor);
    let (a, b, out) = horizontal_edge(cx, &editor);
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Gdt, cx)));
    draw(cx, window);
    VisualTestContext::from_window(window, cx).simulate_input("0.1");
    draw(cx, window);
    let gdts = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).drawing_sheet().annotations.iter().filter(|x| matches!(x.kind, AnnotationKind::Gdt { .. })).cloned().collect::<Vec<_>>());
    let mid = [(a[0] + b[0]) / 2.0, a[1]];
    click_sheet(cx, window, &editor, mid);
    assert!(gdts(cx).is_empty(), "the edge click places nothing yet");
    assert!(cx.update(|cx| editor.read(cx).note_leader.is_some()), "a leader is anchored");
    let above = [mid[0], a[1] + out * 8.0];
    click_sheet(cx, window, &editor, above);
    let placed = gdts(cx);
    assert!(matches!(placed.as_slice(), [g] if matches!(&g.kind, AnnotationKind::Gdt { leaders, .. } if leaders.len() == 1)), "one frame with its leader: {placed:?}");
    assert!(cx.update(|cx| matches!(editor.read(cx).tool, Tool::Gdt) && editor.read(cx).note_leader.is_none()), "the tool goes on, the leader used");
}

/// Live2 errors-1118: a view whose part no longer resolves goes blank (no "No parts to show" box) and the sheet shows
/// Onshape's blue info notice "Failed to resolve part.".
#[gpui::test]
fn a_view_whose_part_is_gone_goes_blank_with_failed_to_resolve_part(cx: &mut TestAppContext) {
    use noshape_model::drawing::ViewKind;
    use noshape_model::reference::{BodyId, FeatureId};
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-part-gone");
    real_sheet(cx, window, &editor);
    let id = cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let id = e.drawing.sheets[e.sheet].views.iter().find(|v| matches!(v.kind, ViewKind::Base { .. })).map(|v| v.id).expect("a base view");
            let sheet = e.sheet;
            e.edit("Lose the part", cx, |d| {
                if let Some(ViewKind::Base { part, .. }) = d.sheets[sheet].view_mut(id).map(|v| &mut v.kind) {
                    *part = Some(BodyId { feature: FeatureId(u64::MAX - 7), index: 0 });
                }
            });
            e.sources.clear();
            e.ensure_sources(true, cx);
            id
        })
    });
    for _ in 0..600 {
        if cx.update(|cx| editor.read(cx).toast.is_some()) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        cx.executor().advance_clock(std::time::Duration::from_millis(50));
        draw(cx, window);
    }
    for _ in 0..100 {
        draw(cx, window);
        cx.executor().advance_clock(std::time::Duration::from_millis(50));
    }
    cx.update(|cx| {
        let e = editor.read(cx);
        assert_eq!(e.toast.as_deref(), Some("Failed to resolve part."), "the info notice");
        let b = e.built.as_ref().expect("built");
        let view_pick = b.picks.iter().position(|t| *t == noshape_model::drawing::build::PickTarget::View(id)).map(|i| i as u32);
        assert!(!b.geometry.texts.iter().any(|t| Some(t.pick) == view_pick), "no text in the blank view");
    });
}

/// Live2 errors-1118: a diameter dimension whose circle is lost keeps its value, red-orange, with the red-orange dot at
/// the lost circle's centre (not at its leader's end on the old circle).
#[gpui::test]
fn a_lost_diameters_dot_sits_at_the_circles_centre(cx: &mut TestAppContext) {
    use noshape_model::drawing::{Annotation, AnnotationKind, AnnotationRef, PointRef, ViewKind};
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-lost-diameter");
    real_sheet(cx, window, &editor);
    let (view, centre) = cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let view = e.drawing.sheets[e.sheet].views.iter().find(|v| matches!(v.kind, ViewKind::Base { .. })).map(|v| v.id).expect("a base view");
            let g = e.geoms.get(&view).cloned().expect("geometry");
            let mut gone = g.snaps.iter().find_map(|s| s.point.clone()).expect("a snap point");
            let (PointRef::Vertex { body, .. } | PointRef::Center { body, .. } | PointRef::Midpoint { body, .. } | PointRef::Quadrant { body, .. } | PointRef::Intersection { body, .. } | PointRef::Thread { body, .. }) = &mut gone;
            body.index += 1000;
            let center = [(g.min[0] + g.max[0]) / 2.0, (g.min[1] + g.max[1]) / 2.0];
            let sheet = e.sheet;
            e.edit("Lost diameter", cx, |d| {
                let s = &mut d.sheets[sheet];
                let id = s.next_annotation_id();
                s.annotations.push(Annotation {
                    id,
                    kind: AnnotationKind::RadialDimension { view, center, radius: 0.002, diameter: true, angle: 0.8, dim_line: false, knee: None },
                    refs: vec![AnnotationRef { slot: 0, point: gone }],
                    ..Default::default()
                });
            });
            (view, center)
        })
    });
    draw(cx, window);
    cx.update(|cx| {
        let e = editor.read(cx);
        let want = e.placement(view).expect("placed").to_sheet(centre);
        let dots = e.lost_dots();
        assert!(matches!(dots.as_slice(), [(p, rgb)] if (p[0] - want[0]).hypot(p[1] - want[1]) < 1e-9 && *rgb == [221, 82, 40, 255]), "at the centre: {dots:?} for {want:?}");
    });
}

/// Live dr441-insert-diagonal, -insert-above-below, drw-insert-view-projected-two: Insert view's continuation goes
/// isometric on a diagonal as P does; the view placed becomes the parent, and from it a click back past its own parent
/// or diagonal places nothing.
#[gpui::test]
fn insert_views_continuation_chains_from_the_view_placed(cx: &mut TestAppContext) {
    SUGGESTED.set(false);
    let (window, editor) = drawing(cx, "feel-insert-continuation");
    let studio = cx.update(|cx| editor.read(cx).doc.read(cx).session.doc.tabs.iter().find(|t| matches!(t.content, noshape_model::TabContent::PartStudio(_))).map(|t| t.id).expect("the Part Studio"));
    cx.update(|cx| editor.update(cx, |e, cx| e.choose_source(studio, None, cx)));
    for _ in 0..600 {
        if cx.update(|cx| editor.read(cx).pending_view().is_some()) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        cx.executor().advance_clock(std::time::Duration::from_millis(50));
        draw(cx, window);
    }
    let base = [150.0, 190.0];
    click_sheet(cx, window, &editor, base);
    let pending = |cx: &mut TestAppContext, at: [f64; 2]| {
        cx.update_window(window, |_, _, cx| {
            editor.update(cx, |e, cx| {
                e.cursor = at;
                e.update_preview(cx);
            })
        })
        .unwrap();
        cx.update(|cx| editor.read(cx).pending_view().is_some())
    };
    assert!(cx.update(|cx| matches!(editor.read(cx).tool, Tool::Projected { parent: Some(_) })), "the continuation");
    // Live dr441-insert-diagonal s9: the parent's edges lit, read as EDGE.
    let read = cx.update(|cx| editor.read(cx).ui_drawing_state(cx)["selection"].clone());
    assert_eq!(read, serde_json::json!([{ "kind": "EDGE", "owner": "Front" }]), "the parent read as its edges");
    assert!(pending(cx, [base[0] + 150.0, base[1] - 95.0]), "a diagonal: the isometric view");
    assert!(pending(cx, [base[0], base[1] - 90.0]), "below: a projected view");
    click_sheet(cx, window, &editor, [base[0], base[1] - 90.0]);
    let placed = cx.update(|cx| editor.read(cx).drawing_sheet().views.last().map(|v| v.id));
    assert_eq!(cx.update(|cx| editor.read(cx).drawing_sheet().views.len()), 2, "the projected view placed");
    assert!(cx.update(|cx| matches!(editor.read(cx).tool, Tool::Projected { parent } if parent == placed)), "it is the parent now");
    assert!(!pending(cx, [base[0], base[1] + 90.0]), "back past the base: nothing");
    assert!(!pending(cx, [base[0] + 120.0, base[1] - 170.0]), "a diagonal from it: nothing");
    // The same with P: isometric past 22.5°.
    real_sheet(cx, window, &editor);
    cx.update(|cx| editor.update(cx, |e, cx| {
        let parent = e.drawing_sheet().views.first().map(|v| v.id);
        e.set_tool(Tool::Select, cx);
        e.set_tool(Tool::Projected { parent }, cx);
    }));
    assert!(pending(cx, [base[0] + 150.0, base[1] - 95.0]), "P-started: the isometric view");
}

/// Live2 shortcuts-1118: Shift+arrows move the sheet as Ctrl+Shift+arrows (a tenth of the canvas width: Shift+Down
/// down, Shift+Left left); W shows no bubble; Shift+N with a view selected and the Sheets panel closed does nothing;
/// `[` opens the Measure panel at the top left and clears the selection, no bubble; Space clears the selection;
/// Ctrl+S opens the Sheets panel over the sheet, which stays where it is.
#[gpui::test]
fn drawing_keys_as_lives_shortcut_sweep(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-shortcuts-1118");
    real_sheet(cx, window, &editor);
    let act = |cx: &mut TestAppContext, a: Box<dyn gpui_kit::Action>| {
        cx.update_window(window, |_, w, cx| {
            let focus = editor.read(cx).focus.clone();
            w.focus(&focus, cx);
            w.dispatch_action(a, cx);
        })
        .unwrap();
        draw(cx, window);
    };
    // The sheet's origin in canvas pixels.
    let on_screen = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let e = editor.read(cx);
            let s = e.size_px();
            [s[0] / 2.0 - e.center[0] * e.zoom, s[1] / 2.0 + e.center[1] * e.zoom]
        })
    };
    let step = cx.update(|cx| editor.read(cx).size_px()[0] * 0.1);
    let p0 = on_screen(cx);
    act(cx, Box::new(crate::actions::RotateDown90));
    let p1 = on_screen(cx);
    assert!((p1[1] - p0[1] - step).abs() < 1e-6 && (p1[0] - p0[0]).abs() < 1e-6, "Shift+Down: down {step} px: {p0:?} → {p1:?}");
    act(cx, Box::new(crate::actions::RotateLeft90));
    let p2 = on_screen(cx);
    assert!((p1[0] - p2[0] - step).abs() < 1e-6, "Shift+Left: left {step} px: {p1:?} → {p2:?}");
    act(cx, Box::new(crate::actions::ZoomWindow));
    assert!(cx.update(|cx| editor.read(cx).zoom_window.is_some() && editor.read(cx).status.is_none()), "W: armed, no bubble");
    act(cx, Box::new(crate::actions::Cancel));
    let view = cx.update(|cx| editor.read(cx).current_sheet().views.first().map(|v| v.id)).expect("a view");
    let select = |cx: &mut TestAppContext| cx.update(|cx| editor.update(cx, |e, _| e.selection = vec![Sel::View(view)]));
    select(cx);
    act(cx, Box::new(crate::actions::RenameSelected));
    assert!(cx.update(|cx| editor.read(cx).view_props.is_none() && editor.read(cx).row_rename.is_none()), "Shift+N, panel closed: nothing");
    act(cx, Box::new(crate::actions::MeasureTool));
    cx.update(|cx| {
        let e = editor.read(cx);
        assert!(e.measure.is_some() && e.selection.is_empty() && e.status.is_none(), "[: Measure on, selection cleared, no bubble");
    });
    let panel = VisualTestContext::from_window(window, cx).debug_bounds("dr-measure-panel").expect("the Measure panel");
    let (canvas, left) = cx.update(|cx| (editor.read(cx).bounds, px(editor.read(cx).dialog_left())));
    assert!((panel.left() - canvas.left() - left).abs() < px(0.5) && (panel.top() - canvas.top()).abs() < px(0.5), "top left: {panel:?} in {canvas:?}");
    // Its readout (live2 wake-1118 mu-mm-edge-*.png): a 40 mm edge on a millimetre drawing reads "40.00 mm", "1.57 in"
    // in Inches; Show dual unit adds "[1.575 in]" to either; Feet reads a foot as "1.00 ft"; a line lists as "Line 1".
    cx.update(|cx| {
        editor.update(cx, |e, _| {
            let units_mm = e.drawing.units_mm;
            e.drawing.units_mm = true;
            assert_eq!(e.measure_text(0.04), "40.00 mm");
            e.measure_unit = Some(0);
            assert_eq!(e.measure_text(0.04), "1.57 in");
            e.measure_dual = true;
            assert_eq!(e.measure_text(0.04), "1.57 in [1.575 in]");
            e.measure_unit = None;
            assert_eq!(e.measure_text(0.04), "40.00 mm [1.575 in]");
            (e.measure_unit, e.measure_dual) = (Some(3), false);
            assert_eq!(e.measure_text(0.3048), "1.00 ft");
            (e.measure_unit, e.drawing.units_mm) = (None, units_mm);
            let end = |x: f64| noshape_scene::drawing_tools::PickedPoint { view: noshape_model::drawing::ViewId(1), p: [x, 0.0], r: None };
            let picks = e.measure.replace(vec![noshape_scene::drawing_tools::MeasurePick::Line(end(0.0), end(0.04))]);
            assert_eq!(e.measure_pick_names(), ["Line 1"]);
            e.measure = picks;
        })
    });
    act(cx, Box::new(crate::actions::MeasureTool));
    select(cx);
    act(cx, Box::new(crate::actions::ClearSelection));
    assert!(cx.update(|cx| editor.read(cx).selection.is_empty()), "Space clears the selection");
    let before = on_screen(cx);
    cx.update(|cx| editor.update(cx, |e, cx| e.toggle_sheets_panel(cx)));
    draw(cx, window);
    draw(cx, window);
    assert!(cx.update(|cx| editor.read(cx).sheets_open), "Ctrl+S: the Sheets panel");
    let after = on_screen(cx);
    assert!((after[0] - before[0]).abs() < 1e-6 && (after[1] - before[1]).abs() < 1e-6, "the sheet stays: {before:?} → {after:?}");
    assert_eq!(cx.update(|cx| editor.read(cx).bounds), canvas, "the canvas keeps its size");
}

/// Live2 wake-1118: placing a geometric tolerance, a view's vertex the pointer passed over wakes (a red ✕ stays on it);
/// from then on the frame lines up with it, a dotted line and the point held on its x, from 8 px off and not at 12. A
/// vertex not woken lines up nothing.
#[gpui::test]
fn a_gtol_lines_up_with_a_woken_vertex_within_8_px(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-gdt-wake");
    real_sheet(cx, window, &editor);
    let (_, b, out) = horizontal_edge(cx, &editor);
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Gdt, cx)));
    draw(cx, window);
    VisualTestContext::from_window(window, cx).simulate_input("0.1");
    draw(cx, window);
    let zoom = cx.update(|cx| editor.read(cx).zoom);
    let hover = |cx: &mut TestAppContext, s: [f64; 2]| {
        let p = at_window(cx, &editor, s);
        VisualTestContext::from_window(window, cx).simulate_mouse_move(p, None, Modifiers::default());
        draw(cx, window);
        cx.update(|cx| {
            let e = editor.read(cx);
            (e.infer_lines.iter().any(|(from, _)| (from[0] - b[0]).abs() < 1e-9), (e.cursor[0] - b[0]).abs() < 1e-9)
        })
    };
    let off = |d: f64| [b[0] + d / zoom, b[1] + out * 25.0];
    assert_eq!(hover(cx, off(6.0)), (false, false), "not woken: nothing lines up");
    hover(cx, b);
    cx.update(|cx| {
        let e = editor.read(cx);
        assert!(e.woken_points.iter().any(|w| (w[0] - b[0]).hypot(w[1] - b[1]) < 1e-9), "hovered: woken {:?}", e.woken_points);
    });
    for (d, lines_up) in [(1.0, true), (8.0, true), (12.0, false)] {
        assert_eq!(hover(cx, off(d)), (lines_up, lines_up), "{d} px off the woken vertex's x");
        let crossed = cx.update(|cx| editor.read(cx).overlay.crosses.iter().any(|(c, _)| (c[0] - b[0]).hypot(c[1] - b[1]) < 1e-9));
        assert!(crossed, "{d} px: the woken vertex keeps its ✕");
    }
}

/// Live2 errors-1119-asmdrw: Insert view's picker with a search that matches nothing reads "No parts or sketches match
/// current search." (bold 12 px #333); a search that matches shows its rows, no message.
#[gpui::test]
fn insert_views_search_with_no_match_says_so(cx: &mut TestAppContext) {
    let (window, editor) = drawing(cx, "feel-insert-no-match");
    real_sheet(cx, window, &editor);
    cx.update(|cx| editor.update(cx, |e, cx| e.open_insert_chooser(cx)));
    draw(cx, window);
    draw(cx, window);
    let search = |cx: &mut TestAppContext, text: &str| {
        cx.update_window(window, |_, w, cx| {
            let st = editor.read(cx).chooser.search.clone().expect("the picker's search");
            st.update(cx, |s, cx| s.set_value(text.to_string(), w, cx));
        })
        .unwrap();
        draw(cx, window);
        VisualTestContext::from_window(window, cx).debug_bounds("dr-ch-no-match").is_some()
    };
    assert!(search(cx, "zzzz-none"), "no match: the message");
    assert!(!search(cx, ""), "no search: no message");
}

/// Live2 errors-1119-asmdrw: the Dimension tool on a circle seen edge-on (a line in the view) gives a linear dimension
/// across it, not a diameter with a leader; a circle seen face-on keeps its diameter.
#[gpui::test]
fn dimensioning_a_circle_seen_edge_on_measures_it_as_a_line(cx: &mut TestAppContext) {
    use noshape_model::drawing::{build::PickTarget, views::EdgeGeom};
    use noshape_scene::drawing_tools::Pick;
    SUGGESTED.set(true);
    // A pin standing beside the block: its top circle is edge-on in Front.
    SETUP.set(Some(|ctx, dw| {
        let sk = call(ctx, "sketch_create", json!({ "tab": "Part Studio 1", "plane": "plane:top" }))["sketch"].clone();
        call(ctx, "sketch_draw", json!({ "sketch": sk, "tool": "circle", "points": [[70, 10], [75, 10]] }));
        let region = call(ctx, "sketch_get", json!({ "sketch": sk }))["regions"][0]["id"].clone();
        call(ctx, "feature_add", json!({ "tab": "Part Studio 1", "type": "extrude", "params": { "entities": [region], "depth": "15 mm", "operationType": "NEW" } }));
        call(ctx, "drawing_update", json!({ "drawing": dw }));
    }));
    let (window, editor) = drawing(cx, "feel-dim-edge-on-circle");
    real_sheet(cx, window, &editor);
    // A picked edge whose model edge is a circle, edge-on and face-on.
    let find = |cx: &mut TestAppContext, face_on: bool| {
        cx.update(|cx| {
            let e = editor.read(cx);
            let built = e.built.as_ref()?;
            built.picks.iter().enumerate().find_map(|(i, t)| {
                let PickTarget::Edge { view, edge } = t else { return None };
                let g = e.geoms.get(view)?;
                let me = g.model_edges.get(g.edges.get(*edge as usize)?.model? as usize)?;
                match me.geom {
                    EdgeGeom::Circle { face_on: f, radius, .. } if f == face_on && (face_on || me.conic.is_some()) => Some((i as u32, radius)),
                    _ => None,
                }
            })
        })
    };
    let pick_with = |cx: &mut TestAppContext, hover: u32| {
        cx.update(|cx| {
            editor.update(cx, |e, _| {
                e.tool = Tool::Dimension { kind: noshape_scene::drawing_tools::DimTool::Linear, picks: vec![] };
                e.hover = Some(hover);
                let pk = e.pk();
                (pk.circle_pick(e.cursor).filter(|p| matches!(p, Pick::Circle { .. }) && pk.hovered_edge().is_some_and(|(_, me)| matches!(me.geom, EdgeGeom::Circle { face_on: true, .. }))), pk.line_pick())
            })
        })
    };
    let (edge_on, radius) = find(cx, false).expect("an edge-on circle in a view");
    let (circle, line) = pick_with(cx, edge_on);
    assert!(circle.is_none(), "no diameter: {circle:?}");
    let Some(Pick::Line { a, b }) = line else { panic!("a line: {line:?}") };
    assert!(((b.p[0] - a.p[0]).hypot(b.p[1] - a.p[1]) - 2.0 * radius).abs() < 1e-9, "across its diameter");
    if let Some((face_on, _)) = find(cx, true) {
        assert!(matches!(pick_with(cx, face_on).0, Some(Pick::Circle { .. })), "face-on: its diameter");
    }
}

/// Live2 drw-tools-1119 (p2p.png, dt.png): the 2 point dimension tool on a vertex shows the disc alone (its edge not
/// lit), wakes no "+" marks along the edges without Shift+Q and no ✕ on the picks; the picked points keep their discs and
/// the value is bold while placing; once placed the dimension stays selected, bold; dragging it in Select draws it plain.
#[gpui::test]
fn the_dimension_tool_marks_its_picks_as_live_and_keeps_the_placed_one_selected(cx: &mut TestAppContext) {
    use noshape_model::drawing::build::PickTarget;
    use noshape_render::state;
    use noshape_scene::drawing_tools::{DimTool, SnapMark};
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-dim-p2p");
    real_sheet(cx, window, &editor);
    // Two vertices of the first view: its lower-left and lower-right corners; the middle of its bottom edge.
    let (a, b) = cx.update(|cx| {
        let e = editor.read(cx);
        let pl = e.built.as_ref().expect("built").placements.first().cloned().expect("a view");
        let g = e.geoms.get(&pl.id).cloned().expect("geometry");
        let pts: Vec<[f64; 2]> = g.snaps.iter().map(|s| pl.to_sheet(s.p)).collect();
        let a = pts.iter().copied().min_by(|p, q| (p[0] + p[1]).total_cmp(&(q[0] + q[1]))).expect("a vertex");
        let b = pts.iter().copied().filter(|p| (p[1] - a[1]).abs() < 1e-6 && p[0] > a[0] + 1.0).max_by(|p, q| p[0].total_cmp(&q[0])).expect("a vertex level with it");
        (a, b)
    });
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Dimension { kind: DimTool::Point2, picks: vec![] }, cx)));
    draw(cx, window);
    lit_at(cx, window, &editor, [(a[0] + b[0]) / 2.0, a[1]]);
    assert!(cx.update(|cx| editor.read(cx).woken_plus.is_empty()), "no + marks without Shift+Q");
    lit_at(cx, window, &editor, a);
    let (snap, lit) = cx.update(|cx| {
        let e = editor.read(cx);
        (e.hover_snap, e.build_scene().states.iter().filter(|s| **s & state::HOVER != 0).count())
    });
    assert!(snap.is_some() && lit == 0, "on the vertex: the disc, its edge not lit ({snap:?}, {lit} lit)");
    let picks = |cx: &mut TestAppContext| cx.update(|cx| match &editor.read(cx).tool {
        Tool::Dimension { picks, .. } => picks.len(),
        _ => 99,
    });
    click_at(cx, window, &editor, a, Modifiers::default());
    assert_eq!(picks(cx), 1, "the first vertex picked");
    click_at(cx, window, &editor, b, Modifiers::default());
    assert_eq!(picks(cx), 2, "the second vertex picked ({a:?}, {b:?})");
    lit_at(cx, window, &editor, [(a[0] + b[0]) / 2.0, a[1] - 12.0]);
    let bold = |cx: &mut TestAppContext, id: Option<u64>| {
        cx.update(|cx| {
            let e = editor.read(cx);
            let bt = e.built.as_ref().expect("built");
            let id = id.or_else(|| e.preview.as_ref().and_then(|d| d.sheets.get(e.sheet)).and_then(|s| s.annotations.last()).map(|a| a.id)).expect("a dimension");
            let texts: Vec<usize> = (0..bt.geometry.texts.len()).filter(|&i| bt.picks.get(bt.geometry.texts[i].pick as usize) == Some(&PickTarget::Annotation(id))).collect();
            !texts.is_empty() && texts.iter().all(|&i| bt.geometry.text_font(i).is_some_and(|f| f.bold))
        })
    };
    cx.update(|cx| {
        let e = editor.read(cx);
        assert!(e.overlay.crosses.is_empty(), "no ✕ on the picks");
        for p in [a, b] {
            assert!(e.overlay.marks.iter().any(|(m, k, _)| *k == SnapMark::Disc && (m[0] - p[0]).hypot(m[1] - p[1]) < 1e-6), "a disc on {p:?}");
        }
    });
    assert!(bold(cx, None), "the value bold while placing");
    let count = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).drawing.sheets[editor.read(cx).sheet].annotations.len());
    let before = count(cx);
    let sel = click_at(cx, window, &editor, [(a[0] + b[0]) / 2.0, a[1] - 12.0], Modifiers::default());
    assert_eq!(picks(cx), 0, "placed: the tool ready for the next");
    let placed = cx.update(|cx| editor.read(cx).current_sheet().annotations.last().map(|x| x.id)).expect("placed");
    assert_eq!(count(cx), before + 1, "one dimension placed");
    assert_eq!(sel, vec![Sel::Annotation(placed)], "placed: selected");
    assert!(bold(cx, Some(placed)), "placed: bold");
    // The pointer moved off before Esc: black at once, no box, no tint (live dimsel-1121 (d)).
    lit_at(cx, window, &editor, [5.0, 5.0]);
    let tinted = cx.update(|cx| {
        let e = editor.read(cx);
        let scene = e.build_scene();
        let boxed = scene.instances.iter().any(|i| i.layer == -4);
        (boxed, e.picks_of(Sel::Annotation(placed)).iter().any(|p| scene.states.get(*p as usize).is_some_and(|s| *s & (noshape_render::state::SELECTED | noshape_render::state::HOVER) != 0)))
    });
    assert_eq!(tinted, (false, false), "placed, the pointer off it: black");
    // Placed, the tool on: both points keep their discs (live drw-dimension-point-to-point-vertical s4); Esc takes them.
    let discs = |cx: &mut TestAppContext| cx.update(|cx| [a, b].iter().filter(|p| editor.read(cx).overlay.marks.iter().any(|(m, k, _)| *k == SnapMark::Disc && (m[0] - p[0]).hypot(m[1] - p[1]) < 1e-6)).count());
    assert_eq!(discs(cx), 2, "placed: both discs kept");
    cx.update(|cx| editor.update(cx, |e, cx| e.cancel(cx)));
    draw(cx, window);
    assert_eq!(discs(cx), 0, "Esc: the discs gone");
    // Select: a press-drag on its text draws it plain, no orange, no tan.
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Select, cx)));
    draw(cx, window);
    let text_at = cx.update(|cx| {
        let e = editor.read(cx);
        let bt = e.built.as_ref().expect("built");
        bt.geometry.texts.iter().find(|t| bt.picks.get(t.pick as usize) == Some(&PickTarget::Annotation(placed))).map(|t| t.pos).expect("its text")
    });
    click_at(cx, window, &editor, text_at, Modifiers::default());
    let p = at_window(cx, &editor, text_at);
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_mouse_move(p, None, Modifiers::default());
    v.simulate_mouse_down(p, MouseButton::Left, Modifiers::default());
    v.simulate_mouse_move(p + Point::new(px(40.), px(-16.)), Some(MouseButton::Left), Modifiers::default());
    draw(cx, window);
    let lit = cx.update(|cx| {
        let e = editor.read(cx);
        assert_eq!(e.dragging_annotation_id(), Some(placed), "dragging the dimension");
        e.build_scene().states.iter().filter(|s| **s & (state::HOVER | state::SELECTED) != 0).count()
    });
    assert_eq!(lit, 0, "dragged: drawn plain");
    VisualTestContext::from_window(window, cx).simulate_mouse_up(p + Point::new(px(40.), px(-16.)), MouseButton::Left, Modifiers::default());
}

/// Live2 rad-note plus-*.png (11-19 08:30): after a Dimension pick on an edge (not on hover, not after a vertex pick)
/// every dimension of the sheet shows orange + marks: a linear one at its value's centre and at its dimension line's end
/// on the second extension line; the placement snaps to them.
#[gpui::test]
fn a_dimension_pick_marks_every_dimensions_value_and_far_end(cx: &mut TestAppContext) {
    use noshape_model::drawing::build::PickTarget;
    use noshape_model::drawing::sheet::GripKind;
    use noshape_scene::drawing_tools::DimTool;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-dim-plus");
    real_sheet(cx, window, &editor);
    let (a, b) = cx.update(|cx| {
        let e = editor.read(cx);
        let pl = e.built.as_ref().expect("built").placements.first().cloned().expect("a view");
        let g = e.geoms.get(&pl.id).cloned().expect("geometry");
        let pts: Vec<[f64; 2]> = g.snaps.iter().map(|s| pl.to_sheet(s.p)).collect();
        let a = pts.iter().copied().min_by(|p, q| (p[0] + p[1]).total_cmp(&(q[0] + q[1]))).expect("a vertex");
        let b = pts.iter().copied().filter(|p| (p[1] - a[1]).abs() < 1e-6 && p[0] > a[0] + 1.0).max_by(|p, q| p[0].total_cmp(&q[0])).expect("a vertex level with it");
        (a, b)
    });
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Dimension { kind: DimTool::Point2, picks: vec![] }, cx)));
    draw(cx, window);
    click_at(cx, window, &editor, a, Modifiers::default());
    click_at(cx, window, &editor, b, Modifiers::default());
    click_at(cx, window, &editor, [(a[0] + b[0]) / 2.0, a[1] - 12.0], Modifiers::default());
    let placed = cx.update(|cx| editor.read(cx).current_sheet().annotations.last().map(|x| x.id)).expect("placed");
    let far_end = cx.update(|cx| {
        let e = editor.read(cx);
        let bt = e.built.as_ref().expect("built");
        bt.geometry.grips.iter().filter(|g| bt.picks.get(g.pick as usize) == Some(&PickTarget::Annotation(placed)) && g.kind == GripKind::End).nth(1).map(|g| g.pos).expect("its far end")
    });
    let marks = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).dimension_pick_marks());
    let edge = [(a[0] * 3.0 + b[0]) / 4.0, a[1]];
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Dimension { kind: DimTool::Linear, picks: vec![] }, cx)));
    draw(cx, window);
    lit_at(cx, window, &editor, edge);
    assert!(marks(cx).is_empty(), "none on hover");
    click_at(cx, window, &editor, edge, Modifiers::default());
    let m = marks(cx);
    assert_eq!(m.len(), 2, "the linear dimension's value and far end: {m:?}");
    assert!(m.iter().any(|p| (p[0] - far_end[0]).hypot(p[1] - far_end[1]) < 1e-9), "one at its far end {far_end:?}: {m:?}");
    // The placement snaps onto a mark within reach.
    let near = [far_end[0] + cx.update(|cx| editor.read(cx).tol_mm(2.0)), far_end[1] - cx.update(|cx| editor.read(cx).tol_mm(2.0))];
    lit_at(cx, window, &editor, near);
    let at = cx.update(|cx| editor.read(cx).cursor);
    assert!((at[0] - far_end[0]).hypot(at[1] - far_end[1]) < 1e-9, "the pointer held on the mark: {at:?} vs {far_end:?}");
    // A vertex pick shows none.
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Dimension { kind: DimTool::Point2, picks: vec![] }, cx)));
    draw(cx, window);
    click_at(cx, window, &editor, a, Modifiers::default());
    assert!(marks(cx).is_empty(), "none after a vertex pick");
}

/// Live drw-dimension-point-to-point-vertical s2-s3, -point-to-line-hole-centre s2: a point picked in the 2 point and
/// the point to line tools lights its view (its disc and the line to the pointer), as an edge pick does.
#[gpui::test]
fn a_point_picked_for_a_2_point_or_point_to_line_dimension_lights_its_view(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::DimTool;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-dim-point-lit");
    real_sheet(cx, window, &editor);
    let (a, name) = cx.update(|cx| {
        let e = editor.read(cx);
        let pl = e.built.as_ref().expect("built").placements.first().cloned().expect("a view");
        let g = e.geoms.get(&pl.id).cloned().expect("geometry");
        let a = g.snaps.iter().map(|s| pl.to_sheet(s.p)).min_by(|p, q| (p[0] + p[1]).total_cmp(&(q[0] + q[1]))).expect("a vertex");
        (a, e.ui_view_name(pl.id))
    });
    let lit = |cx: &mut TestAppContext| {
        let s = cx.update(|cx| editor.read(cx).ui_state(cx));
        s["drawing"]["selection"].as_array().is_some_and(|l| l.iter().any(|x| x["kind"] == "EDGE" && x["owner"] == name.as_str()))
    };
    for kind in [DimTool::Point2, DimTool::PointLine] {
        cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Dimension { kind, picks: vec![] }, cx)));
        draw(cx, window);
        assert!(!lit(cx), "{kind:?}: nothing lit before a pick");
        click_at(cx, window, &editor, a, Modifiers::default());
        assert!(lit(cx), "{kind:?}: the view lit after the point pick");
    }
}

/// Live2 drw-tools-1119 (sl.png), recheck-1119: a section's cutting line hovered in Select frames the section view light
/// blue, tan with its arrows and letters and grips; a click on its body selects the line itself; a press-drag there
/// moves nothing and selects the parent view, which keeps the line's grips while under the pointer.
#[gpui::test]
fn a_cutting_line_hovered_frames_its_section_blue_and_its_body_does_not_drag(cx: &mut TestAppContext) {
    use noshape_model::drawing::build::PickTarget;
    use noshape_model::drawing::views::EdgeGeom;
    use noshape_model::drawing::ViewKind;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-cut-line");
    real_sheet(cx, window, &editor);
    let (base, inside, mid, right) = cx.update(|cx| {
        let e = editor.read(cx);
        let v = e.current_sheet().views.iter().find(|v| matches!(v.kind, ViewKind::Base { .. })).map(|v| v.id).expect("a base view");
        let pl = e.placement(v).expect("placed");
        let g = e.geoms.get(&v).cloned().expect("geometry");
        let m = g.model_edges.iter().find_map(|me| match me.geom {
            EdgeGeom::Line { a, b } if (a[1] - b[1]).abs() < 1e-9 => Some(pl.to_sheet([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0])),
            _ => None,
        });
        (v, [(pl.min[0] + pl.max[0]) / 2.0, (pl.min[1] + pl.max[1]) / 2.0], m.expect("a horizontal edge"), pl.max[0])
    });
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Section { parent: None, p0: None, line: None, partial: false, jogs: vec![] }, cx)));
    draw(cx, window);
    click_at(cx, window, &editor, inside, Modifiers::default());
    click_at(cx, window, &editor, mid, Modifiers::default());
    click_at(cx, window, &editor, [right + 60.0, inside[1]], Modifiers::default());
    let section = cx.update(|cx| editor.read(cx).current_sheet().views.iter().find(|v| matches!(v.kind, ViewKind::Section { .. })).map(|v| v.id)).expect("the section placed");
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Select, cx)));
    draw(cx, window);
    // The section view hovered, then selected: its cutting line, arrows and letters light blue, no grips (qa
    // workflows-1123 08 s4-6).
    let centre = cx.update(|cx| editor.read(cx).placement(section).map(|pl| [(pl.min[0] + pl.max[0]) / 2.0, (pl.min[1] + pl.max[1]) / 2.0])).expect("placed");
    let related = |cx: &mut TestAppContext| cx.update(|cx| {
        let l = editor.read(cx).cut_line_looks();
        (l.related.len(), l.blue.indices.len(), l.lit.len(), l.grips.len())
    });
    assert_eq!(view_of(&lit_at(cx, window, &editor, centre)), Some(section), "the section under the pointer");
    let (lines, ink, lit, grips) = related(cx);
    assert!(lines > 0 && ink > 0 && lit == 0 && grips == 0, "hovered: blue line and arrows, no tan, no grips ({lines}, {ink}, {lit}, {grips})");
    click_at(cx, window, &editor, centre, Modifiers::default());
    lit_at(cx, window, &editor, [5.0, 5.0]);
    let (lines, ink, lit, grips) = related(cx);
    assert!(lines > 0 && ink > 0 && lit == 0 && grips == 0, "selected: the same ({lines}, {ink}, {lit}, {grips})");
    cx.update(|cx| editor.update(cx, |e, _| e.selection.clear()));
    // A point on the cutting line's longest stroke, a quarter along (clear of its cut point).
    let on_line = cx.update(|cx| {
        let e = editor.read(cx);
        let b = e.built.as_ref().expect("built");
        let l = b.geometry.lines.iter().filter(|l| b.picks.get(l.pick as usize) == Some(&PickTarget::SectionLine(section))).max_by(|l, m| {
            let len = |p: &[[f64; 2]]| p.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum::<f64>();
            len(&l.points).total_cmp(&len(&m.points))
        });
        let l = l.expect("the cutting line drawn");
        let (p, q) = (l.points[0], l.points[l.points.len() - 1]);
        [p[0] + (q[0] - p[0]) * 0.25, p[1] + (q[1] - p[1]) * 0.25]
    });
    lit_at(cx, window, &editor, on_line);
    let frames = cx.update(|cx| {
        let e = editor.read(cx);
        assert_eq!(e.hovered_cut_line(), Some(section), "the cutting line under the pointer");
        e.view_frames()
    });
    assert_eq!(frames, vec![(section, crate::drawing_view::sheet_marks().related.hex())], "its section framed light blue");
    // Live2 recheck-1119: tan grips at both ends of each arrow, a light-blue one on the line where it follows the
    // view, the arrows and letters tan; with the parent selected the grips alone.
    let related_mark = crate::drawing_view::sheet_marks().related.rgb8();
    let looks = |cx: &mut TestAppContext| cx.update(|cx| {
        let l = editor.read(cx).cut_line_looks();
        (l.lit.len(), l.grips.iter().filter(|g| g.1 != related_mark).count(), l.grips.iter().filter(|g| g.1 == related_mark).map(|g| g.0).collect::<Vec<_>>(), l.ink.indices.len())
    });
    let (lit, tan, blue, ink) = looks(cx);
    assert!(lit > 0 && ink > 0, "the line, its arrows and letters tan");
    assert_eq!(tan, 4, "a tan grip at both ends of each arrow");
    assert!(blue.len() == 1 && (blue[0][0] - mid[0]).abs() < 1e-6, "one light-blue grip on the point it follows: {blue:?} (line at x {})", mid[0]);
    // A plain click on its body selects the line itself: tan while the pointer is on it (centermark-sel case 2), orange with
    // its arrows and letters once it is gone (live2 hm1225-drw-sectmid, two takes alike).
    let orange = |cx: &mut TestAppContext| cx.update(|cx| {
        let l = editor.read(cx).cut_line_looks();
        let mark = crate::drawing_view::sheet_marks().selected.rgb8();
        (l.chosen.len(), l.chosen_ink.indices.len(), l.grips.iter().filter(|g| g.1 == mark).count())
    });
    let read = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).ui_drawing_state(cx)["selection"].as_array().map_or(9, Vec::len));
    let hovered = looks(cx);
    assert_eq!(click_at(cx, window, &editor, on_line, Modifiers::default()), vec![Sel::CutLine(section)], "a click selects the cutting line");
    assert_eq!((looks(cx), orange(cx), read(cx)), (hovered.clone(), (0, 0, 0), 0), "selected, the pointer on it: as hovered");
    lit_at(cx, window, &editor, [5.0, 5.0]);
    let (lit, _, blue, ink) = looks(cx);
    assert_eq!((lit, ink, blue.len()), (0, 0, 1), "the pointer gone: nothing tan, its anchor blue");
    assert_eq!((orange(cx), read(cx)), ((hovered.0, hovered.3, 4), 1), "the line, its arrows, letters and grips orange");
    lit_at(cx, window, &editor, on_line);
    assert_eq!((looks(cx), orange(cx)), (hovered, (0, 0, 0)), "the pointer back on it: tan again");
    cx.update(|cx| editor.update(cx, |e, _| e.selection.clear()));
    lit_at(cx, window, &editor, on_line);
    let points = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).current_sheet().section_points(section));
    let before = points(cx);
    // Live2 hm1225-drw-sectmid (two takes alike): dragged by its body it stays; nothing is lit while held, and the release
    // leaves the line selected as a click does, its section framed, the parent not.
    let picture = |cx: &mut TestAppContext| (looks(cx), orange(cx), cx.update(|cx| (editor.read(cx).view_frames(), editor.read(cx).selection.clone())));
    let undos = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).doc.read(cx).session.undo_len());
    let steps = undos(cx);
    click_at(cx, window, &editor, on_line, Modifiers::default());
    lit_at(cx, window, &editor, [5.0, 5.0]);
    let clicked = picture(cx);
    assert!(clicked.2.0.iter().any(|f| f.0 == section) && clicked.2.0.iter().all(|f| f.0 != base), "clicked: {:?}", clicked.2);
    let mm = cx.update(|cx| editor.read(cx).tol_mm(1.0));
    for by in [[-40.0 * mm, 0.0], [0.0, -20.0 * mm]] {
        let held = std::cell::Cell::new(None);
        drag_sheet(cx, window, &editor, on_line, [on_line[0] + by[0], on_line[1] + by[1]], |cx| held.set(Some((looks(cx).0 + orange(cx).0, cx.update(|cx| editor.read(cx).selection.len())))));
        assert_eq!(held.get(), Some((0, 0)), "nothing lit while held");
        assert_eq!((points(cx), undos(cx)), (before.clone(), steps), "the cut didn't move");
        lit_at(cx, window, &editor, [5.0, 5.0]);
        assert_eq!(picture(cx), clicked, "dragged by {by:?}: as after a click");
    }
    // Live2 drw-tools-1119 centermark-sel: with the pointer over the selected parent its cutting line's grips alone,
    // none once the pointer leaves it.
    cx.update(|cx| editor.update(cx, |e, _| e.selection = vec![Sel::View(base)]));
    lit_at(cx, window, &editor, [(inside[0] + right) / 2.0, inside[1]]);
    let (lit, tan, blue, ink) = looks(cx);
    assert_eq!((lit, tan, blue.len(), ink), (0, 4, 1, 0), "the parent selected, the pointer over it: the cutting line's grips alone");
    lit_at(cx, window, &editor, [5.0, 5.0]);
    assert_eq!(looks(cx).1, 0, "the pointer away: no grips");
    // Live hm1224-drw-sectline, -sectiondrag (two takes alike each): an arrow dragged by its shaft moves nothing and
    // selects the line; the line's end slides along it and stays there; dragged across it stays, with no undo step.
    let line = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).drawn_cut_line(section)).expect("the cutting line");
    let px_mm = cx.update(|cx| editor.read(cx).tol_mm(1.0));
    let l = line(cx);
    let (e, o) = (l[0], l[1]);
    let u = [(e[0] - o[0]).signum() * ((e[0] - o[0]).abs() > 1e-6) as i32 as f64, (e[1] - o[1]).signum() * ((e[1] - o[1]).abs() > 1e-6) as i32 as f64];
    let tip = cx.update(|cx| {
        let e2 = editor.read(cx);
        let b = e2.built.as_ref().expect("built");
        let near = |t: &&noshape_model::drawing::sheet::Text2| b.picks.get(t.pick as usize) == Some(&PickTarget::SectionLine(section));
        b.geometry.texts.iter().filter(near).map(|t| t.pos).min_by(|p, q| (p[0] - e[0]).hypot(p[1] - e[1]).total_cmp(&(q[0] - e[0]).hypot(q[1] - e[1]))).expect("a letter")
    });
    // (On the shaft, clear of the end's grip and of the letter.)
    let shaft = [e[0] + (tip[0] - e[0]) * 0.4, e[1] + (tip[1] - e[1]) * 0.4];
    drag_sheet(cx, window, &editor, shaft, [shaft[0] - 30.0 * px_mm, shaft[1] + 20.0 * px_mm], |_| {});
    assert_eq!((line(cx), cx.update(|cx| editor.read(cx).selection.clone())), (l.clone(), vec![Sel::CutLine(section)]), "the arrow dragged: the line stays, selected");
    let drawing_now = |cx: &mut TestAppContext| cx.update(|cx| format!("{:?}", editor.read(cx).current_sheet()));
    let whole = drawing_now(cx);
    let selected = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).selection.len());
    let held = std::cell::Cell::new(9);
    drag_sheet(cx, window, &editor, e, [e[0] + u[1].abs() * 40.0 * px_mm, e[1] + u[0].abs() * 40.0 * px_mm], |cx| held.set(selected(cx)));
    assert_eq!(drawing_now(cx), whole, "dragged across: nothing changes");
    assert_eq!((held.get(), selected(cx)), (0, 0), "nothing selected while the end is held, nor after");
    drag_sheet(cx, window, &editor, e, [e[0] + u[0] * 30.0 * px_mm, e[1] + u[1] * 30.0 * px_mm], |_| {});
    assert_eq!(selected(cx), 0, "nothing selected after the end moved");
    let m = line(cx);
    let along = (m[0][0] - e[0]) * u[0] + (m[0][1] - e[1]) * u[1];
    assert!((along - 30.0 * px_mm).abs() < 2.0 * px_mm, "pulled 30 px further out it stays there: {along} mm");
    assert!((m[1][0] - o[0]).hypot(m[1][1] - o[1]) < 1e-6, "the other end stays");
    // Live hm1224-drw-sectline2 (two takes alike): a letter dragged moves alone, also while held, and nothing is selected.
    let letters = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).cut_letters(section).iter().map(|l| l.0).collect::<Vec<_>>());
    let was = letters(cx);
    let by = [-30.0 * px_mm, 10.0 * px_mm];
    let held = std::cell::Cell::new(None);
    drag_sheet(cx, window, &editor, was[0], [was[0][0] + by[0], was[0][1] + by[1]], |cx| held.set(Some(cx.update(|cx| (editor.read(cx).cut_letters(section)[0].0, editor.read(cx).selection.len())))));
    let now = letters(cx);
    let off = |p: [f64; 2]| (p[0] - was[0][0] - by[0]).hypot(p[1] - was[0][1] - by[1]);
    assert!(off(now[0]) < 2.0 * px_mm && now[1] == was[1], "{was:?} -> {now:?}");
    assert!(held.get().is_some_and(|(p, n)| off(p) < 2.0 * px_mm && n == 0), "while held: {:?}", held.get());
    assert_eq!((line(cx), cx.update(|cx| editor.read(cx).selection.len())), (m, 0), "the line stays, nothing selected");
    // Its arrow is still drawn from the line, not towards the letter.
    lit_at(cx, window, &editor, [(e[0] + o[0]) / 2.0, (e[1] + o[1]) / 2.0]);
    let grips = cx.update(|cx| editor.read(cx).cut_line_looks().grips);
    let straight = grips.iter().filter(|g| ((g.0[0] - e[0]) * u[0] + (g.0[1] - e[1]) * u[1] - along).abs() < 0.01).count();
    assert_eq!(straight, 2, "the end's grip and its arrow tip's stand square to the line: {grips:?}");
}

/// Live dr463-balloon-second-pick s17-s22: with the BOM table placed, a callout on the pin's edge in the pin-block
/// assembly's Front view shows the pin's item ("2"), not "----": the click on the pin's top circle, seen edge-on, is
/// the leader's point (not a point a radius away, off the pin).
#[gpui::test]
fn a_callout_on_the_pins_edge_shows_its_item(cx: &mut TestAppContext) {
    use noshape_model::drawing::AnnotationKind;
    START.set(Some("pin-block-asm-drawing"));
    let (window, editor) = drawing(cx, "feel-callout-pin");
    real_sheet(cx, window, &editor);
    let at = |cx: &mut TestAppContext, p: [f64; 3]| cx.update(|cx| {
        let e = editor.read(cx);
        let id = e.view_named("Front").expect("a Front view");
        let frame = e.geoms.get(&id).and_then(|g| g.frame).expect("Front built");
        e.placement(id).expect("Front placed").to_sheet(frame.project(glam::DVec3::from(p) * 1e-3))
    });
    cx.update(|cx| editor.update(cx, |e, cx| {
        let id = e.current_sheet().tables.iter().map(|t| t.id).max().unwrap_or(0) + 1;
        let view = e.view_named("Front").expect("a Front view");
        let kind = noshape_model::drawing::TableKind::Bom { view, structured: false, top_level: false, bottom_to_top: false, overrides: Vec::new(), default_template: true, source: None, config: None };
        e.edit_sheet("BOM table", cx, |s| s.tables.push(noshape_model::drawing::Table::new(id, kind, [200.0, 190.0])));
        e.selection.clear();
        e.set_tool(Tool::Balloon { anchor: None }, cx);
    }));
    draw(cx, window);
    let mut shown = Vec::new();
    for (edge, to) in [([20.0, -20.0, 10.0], [40.0, -20.0, 30.0]), ([0.0, -5.0, 25.0], [-35.0, -5.0, 40.0])] {
        let (e, t) = (at(cx, edge), at(cx, to));
        // The pointer rests on the edge first: the pin's top circle, edge-on in Front, is the lit edge (s16 hover).
        let lit = lit_at(cx, window, &editor, e);
        assert!(lit.is_some(), "an edge lights at {edge:?}");
        click_at(cx, window, &editor, e, Modifiers::default());
        let anchor = cx.update(|cx| format!("{:?}", editor.read(cx).tool));
        click_at(cx, window, &editor, t, Modifiers::default());
        draw(cx, window);
        let got = cx.update(|cx| {
            let e = editor.read(cx);
            let a = e.current_sheet().annotations.iter().filter(|a| matches!(a.kind, AnnotationKind::Balloon { .. })).max_by_key(|a| a.id).cloned().expect("a callout placed");
            let rows: Vec<String> = e.sources.values().flat_map(|s| s.bom.iter().map(|r| format!("{}:{:?}", r.item, r.bodies))).collect();
            (noshape_model::drawing::build::callout_shown_text(&e.drawing, e.sheet, &e.sources, &e.info, &a), format!("anchor {anchor} refs {:?} kind {:?} rows {rows:?}", a.refs, a.kind))
        });
        shown.push(got);
    }
    let texts: Vec<Option<String>> = shown.iter().map(|s| s.0.clone()).collect();
    assert_eq!(texts, vec![Some("1".to_string()), Some("2".to_string())], "{:#?}", shown.iter().map(|s| &s.1).collect::<Vec<_>>());
}

/// Live hm1227-drw-calloutbare (two takes): a callout's arrow pulled off the part keeps its item number while held and
/// reads "----" once let go; pulled back on to the edge it reads "----" until let go, then the number again.
#[gpui::test]
fn a_callouts_number_changes_when_its_arrow_is_let_go(cx: &mut TestAppContext) {
    START.set(Some("pin-block-asm-drawing"));
    let (window, editor) = drawing(cx, "feel-callout-held");
    real_sheet(cx, window, &editor);
    let at = |cx: &mut TestAppContext, p: [f64; 3]| cx.update(|cx| {
        let e = editor.read(cx);
        let id = e.view_named("Front").expect("a Front view");
        let frame = e.geoms.get(&id).and_then(|g| g.frame).expect("Front built");
        e.placement(id).expect("Front placed").to_sheet(frame.project(glam::DVec3::from(p) * 1e-3))
    });
    cx.update(|cx| editor.update(cx, |e, cx| {
        let id = e.current_sheet().tables.iter().map(|t| t.id).max().unwrap_or(0) + 1;
        let view = e.view_named("Front").expect("a Front view");
        let kind = noshape_model::drawing::TableKind::Bom { view, structured: false, top_level: false, bottom_to_top: false, overrides: Vec::new(), default_template: true, source: None, config: None };
        e.edit_sheet("BOM table", cx, |s| s.tables.push(noshape_model::drawing::Table::new(id, kind, [200.0, 190.0])));
        e.selection.clear();
        e.set_tool(Tool::Balloon { anchor: None }, cx);
    }));
    draw(cx, window);
    let (edge, number, bare) = (at(cx, [20.0, -20.0, 10.0]), at(cx, [40.0, -20.0, 30.0]), at(cx, [30.0, -20.0, 12.0]));
    click_at(cx, window, &editor, edge, Modifiers::default());
    click_at(cx, window, &editor, number, Modifiers::default());
    cx.update(|cx| editor.update(cx, |e, cx| {
        e.selection.clear();
        e.set_tool(Tool::Select, cx);
    }));
    draw(cx, window);
    let text = |cx: &mut TestAppContext| cx.update(|cx| {
        let e = editor.read(cx);
        let id = e.current_sheet().annotations.iter().find(|a| matches!(a.kind, noshape_model::drawing::AnnotationKind::Balloon { .. })).expect("the callout").id;
        let b = e.built.as_ref().expect("built");
        let mine = |p: u32| matches!(b.picks.get(p as usize), Some(noshape_model::drawing::build::PickTarget::Annotation(a)) if *a == id);
        b.geometry.texts.iter().filter(|t| mine(t.pick)).map(|t| t.text.clone()).collect::<Vec<_>>().join(" ")
    });
    let mut seen = vec![text(cx)];
    for (from, to) in [(edge, bare), (bare, edge)] {
        let (p, q) = (at_window(cx, &editor, from), at_window(cx, &editor, to));
        let mut v = VisualTestContext::from_window(window, cx);
        v.simulate_mouse_move(p, None, Modifiers::default());
        v.simulate_mouse_down(p, MouseButton::Left, Modifiers::default());
        for k in [0.3, 0.6, 1.0] {
            v.simulate_mouse_move(p + (q - p) * k, Some(MouseButton::Left), Modifiers::default());
        }
        draw(cx, window);
        assert!(cx.update(|cx| matches!(editor.read(cx).drag, noshape_scene::drawing_tools::Drag::LeaderEnd { .. })), "the arrow is held");
        seen.push(text(cx));
        let mut v = VisualTestContext::from_window(window, cx);
        v.simulate_mouse_up(q, MouseButton::Left, Modifiers::default());
        draw(cx, window);
        seen.push(text(cx));
    }
    assert_eq!(seen, ["1", "1", "----", "----", "1"], "placed, held off the part, let go, held back on the edge, let go");
}

/// Live2 recheck-1119 callout: the Callout tool lights an edge from the other tools' reach (live 6 px from the edge, not
/// 7; the 11-19 "5 vs 4" row measured from a 1 px shifted edge): lit at 6 px, not at 7.
#[gpui::test]
fn the_callout_tool_lights_an_edge_within_the_pickbox(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-callout-reach");
    real_sheet(cx, window, &editor);
    let (mid, normal) = cx.update(|cx| {
        let e = editor.read(cx);
        let pl = e.built.as_ref().expect("built").placements.first().cloned().expect("a view");
        let g = e.geoms.get(&pl.id).cloned().expect("geometry");
        let len = |p: &[[f64; 2]]| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]);
        let edge = g.edges.iter().filter(|x| x.visible && x.points.len() == 2).max_by(|a, b| len(&a.points).total_cmp(&len(&b.points))).expect("a straight edge");
        let (a, b) = (pl.to_sheet(edge.points[0]), pl.to_sheet(edge.points[1]));
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        ([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0], [-(b[1] - a[1]) / l, (b[0] - a[0]) / l])
    });
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Balloon { anchor: None }, cx)));
    draw(cx, window);
    let edges_read = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).ui_drawing_state(cx)["selection"].as_array().map_or(0, |a| a.iter().filter(|x| x["kind"] == "EDGE").count()));
    let edge = lit_at(cx, window, &editor, mid);
    assert!(matches!(edge, Some(Sel::Edge(..))), "on the edge: {edge:?}");
    for (px, lights) in [(6.0, true), (7.0, false)] {
        for sign in [1.0, -1.0] {
            let mm = cx.update(|cx| editor.read(cx).tol_mm(px));
            let lit = lit_at(cx, window, &editor, [mid[0] + normal[0] * mm * sign, mid[1] + normal[1] * mm * sign]);
            assert_eq!(lit == edge, lights, "{} px off the edge: lit {lit:?}", sign * px);
            // (The state reads it as live's: live2 hm1225-drw-balloondrag s4, s10.)
            assert_eq!(edges_read(cx), usize::from(lights), "{} px off the edge", sign * px);
        }
    }
    // Placed with the pointer still on it: drawn lit (qa workflows-1123 10 s16); not once the pointer moves away.
    click_at(cx, window, &editor, mid, Modifiers::default());
    assert_eq!(edges_read(cx), 0, "clicked (s5)");
    let at = [mid[0] + 20.0, mid[1] + 20.0];
    click_at(cx, window, &editor, at, Modifiers::default());
    let placed = cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().find(|a| matches!(a.kind, noshape_model::drawing::AnnotationKind::Balloon { .. })).map(|a| a.id));
    assert!(placed.is_some(), "the callout placed");
    assert_eq!(cx.update(|cx| editor.read(cx).placed_callout_lit()), placed, "under the pointer: lit");
    lit_at(cx, window, &editor, [at[0] + 15.0, at[1]]);
    assert_eq!(cx.update(|cx| editor.read(cx).placed_callout_lit()), None, "the pointer away: plain");
    // A second one placed in line with it: the guide through both stays while the pointer does (s18).
    click_at(cx, window, &editor, mid, Modifiers::default());
    click_at(cx, window, &editor, [at[0], at[1] + 15.0], Modifiers::default());
    let guides = cx.update(|cx| editor.read(cx).infer_lines.clone());
    assert!(guides.iter().any(|(p, q)| (p[0] - q[0]).abs() < 1e-6 && (p[1] - q[1]).abs() > 5.0), "a vertical guide through both: {guides:?}");
}

/// qa DRW-CALLOUT-DIALOG-LOOK (live workflows-1123 10 s14-s16): the Callout dialog opens with "Table: Item No." in its
/// centre box, focused; the anchor click shows there the text the callout will show, unfocused; placing it brings the
/// token back, focused, and the callout keeps the item number (an empty text). Esc in the box ends the tool.
#[gpui::test]
fn the_callout_dialog_centre_holds_the_item_token_focused(cx: &mut TestAppContext) {
    use noshape_model::drawing::AnnotationKind;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-callout-dialog");
    real_sheet(cx, window, &editor);
    let mid = cx.update(|cx| {
        let e = editor.read(cx);
        let pl = e.built.as_ref().expect("built").placements.first().cloned().expect("a view");
        let g = e.geoms.get(&pl.id).cloned().expect("geometry");
        let len = |p: &[[f64; 2]]| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]);
        let edge = g.edges.iter().filter(|x| x.visible && x.points.len() == 2).max_by(|a, b| len(&a.points).total_cmp(&len(&b.points))).expect("a straight edge");
        let (a, b) = (pl.to_sheet(edge.points[0]), pl.to_sheet(edge.points[1]));
        [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]
    });
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Balloon { anchor: None }, cx)));
    draw(cx, window);
    let state = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).callout_centre_state(cx));
    assert_eq!(state(cx), Some(("{bom.item}".into(), Some(2), None)), "the token, focused");
    click_at(cx, window, &editor, mid, Modifiers::default());
    draw(cx, window);
    let (_, focus, shown) = state(cx).expect("the dialog stays");
    assert_eq!(focus, None, "the anchor click takes the focus");
    let shown = shown.expect("the callout's text shown");
    click_at(cx, window, &editor, [mid[0] + 20.0, mid[1] + 20.0], Modifiers::default());
    draw(cx, window);
    assert_eq!(state(cx), Some(("{bom.item}".into(), Some(2), None)), "placed: the token again, focused");
    let placed = cx.update(|cx| {
        let e = editor.read(cx);
        let a = e.current_sheet().annotations.iter().find(|a| matches!(a.kind, AnnotationKind::Balloon { .. })).cloned().expect("the callout placed");
        let AnnotationKind::Balloon { text, .. } = &a.kind else { unreachable!() };
        (text.clone(), noshape_model::drawing::build::callout_shown_text(&e.drawing, e.sheet, &e.sources, &e.info, &a))
    });
    assert_eq!(placed, (String::new(), Some(shown)), "the item number, as the box showed it");
    cx.update(|cx| cx.bind_keys(noshape_app_core::actions::default_key_bindings()));
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
    draw(cx, window);
    assert!(cx.update(|cx| matches!(editor.read(cx).tool, Tool::Select)), "Esc in the box ends the Callout tool");
}

/// ui-parity drw-copy-annotation-drag (qa 11-19 regression): Alt+drag on a selected note, pressed on its end where its
/// side grip is, leaves a copy and lands the dragged one where the pointer is released (live: 40.4 mm along; ours
/// resized the note from its grip).
#[gpui::test]
fn an_alt_drag_copies_a_note_and_lands_it_where_released(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    SETUP.set(Some(|ctx, dw| {
        call(ctx, "drawing_note", json!({ "drawing": dw, "text": "TEMP", "position": [60, 40] }));
    }));
    let (window, editor) = drawing(cx, "feel-note-alt-drag");
    real_sheet(cx, window, &editor);
    let at = cx.update(|cx| {
        let e = editor.read(cx);
        let a = e.current_sheet().annotations.iter().find(|a| matches!(a.kind, noshape_model::drawing::AnnotationKind::Note { .. })).expect("the note");
        let (b, picks) = (e.built.clone().expect("built"), e.picks_of(Sel::Annotation(a.id)));
        let t = b.geometry.texts.iter().find(|t| picks.contains(&t.pick)).expect("its text");
        let q = noshape_model::drawing::font::text_box(t);
        [q.iter().map(|p| p[0]).sum::<f64>() / 4.0, q.iter().map(|p| p[1]).sum::<f64>() / 4.0]
    });
    let before: Vec<[f64; 2]> = cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().map(|a| a.position).collect());
    // Selected, as after the take's Esc (a note stays selected).
    cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let id = e.current_sheet().annotations[0].id;
            e.selection = vec![Sel::Annotation(id)];
            cx.notify();
        })
    });
    draw(cx, window);
    // Pressed on its left end, where the selected note's side grip is (the take's press, at the note's anchor).
    let at = cx.update(|cx| editor.read(cx).note_grips().and_then(|(_, g)| g.into_iter().find(|g| g.0 == 0)).map(|g| g.1)).unwrap_or(at);
    let alt = Modifiers { alt: true, ..Default::default() };
    let p = at_window(cx, &editor, at);
    let q = at_window(cx, &editor, [at[0] + 40.0, at[1]]);
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_mouse_move(p, None, alt);
    v.simulate_mouse_down(p, MouseButton::Left, alt);
    for k in 1..=10 {
        let m = p + (q - p) * (k as f32 / 10.);
        VisualTestContext::from_window(window, cx).simulate_mouse_move(m, Some(MouseButton::Left), alt);
        draw(cx, window);
    }
    VisualTestContext::from_window(window, cx).simulate_mouse_up(q, MouseButton::Left, alt);
    draw(cx, window);
    let mut after: Vec<[f64; 2]> = cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().map(|a| a.position).collect());
    after.sort_by(|a, b| a[0].total_cmp(&b[0]));
    assert_eq!(after.len(), 2, "a copy: {before:?} -> {after:?}");
    assert!((after[0][0] - before[0][0]).abs() < 1e-6, "one stays: {before:?} -> {after:?}");
    assert!((after[1][0] - before[0][0] - 40.0).abs() < 1.0, "the other 40 mm along: {before:?} -> {after:?}");
}

/// Live measure-1119: while measuring, a click on empty sheet keeps the picks, and a pick in another view than the
/// first one's is ignored (no row, no message); a second pick in the first view is added.
#[gpui::test]
fn measure_keeps_its_picks_on_an_empty_click_and_ignores_another_view(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-measure-views");
    real_sheet(cx, window, &editor);
    let corners = cx.update(|cx| {
        let e = editor.read(cx);
        let b = e.built.as_ref().expect("built");
        b.placements.iter().take(2).map(|pl| {
            let g = e.geoms.get(&pl.id).expect("geometry");
            (pl.to_sheet(g.min), pl.to_sheet(g.max), pl.to_sheet([g.min[0], g.max[1]]))
        }).collect::<Vec<_>>()
    });
    assert_eq!(corners.len(), 2, "two views");
    cx.update(|cx| editor.update(cx, |e, cx| e.toggle_measure(cx)));
    draw(cx, window);
    let picks = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).measure_pick_names());
    click_at(cx, window, &editor, corners[0].0, Modifiers::default());
    assert_eq!(picks(cx), ["Point 1"], "a corner of the first view");
    click_at(cx, window, &editor, [8.0, 8.0], Modifiers::default());
    assert_eq!(picks(cx), ["Point 1"], "an empty click keeps it");
    click_at(cx, window, &editor, corners[1].0, Modifiers::default());
    assert_eq!(picks(cx), ["Point 1"], "a pick in another view is ignored");
    click_at(cx, window, &editor, corners[0].2, Modifiers::default());
    assert_eq!(picks(cx), ["Point 1", "Point 2"], "another corner of the first view");
}

/// Live studios place-1118 (ann-1118 mnote.png): N › click › type "AB" › a click on empty sheet commits "AB" and the
/// Note tool goes on, its "NOTE" preview at that click (no second editor); Esc then ends the tool and adds nothing.
#[gpui::test]
fn a_click_away_from_a_typed_note_commits_it_and_the_note_tool_goes_on(cx: &mut TestAppContext) {
    let (window, editor) = drawing(cx, "feel-note-commit");
    real_sheet(cx, window, &editor);
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Note, cx)));
    draw(cx, window);
    // (The second click below the note: the Note panel floats above it.)
    let (a, b) = ([30.0, 120.0], [30.0, 50.0]);
    click_at(cx, window, &editor, a, Modifiers::default());
    assert!(cx.update(|cx| matches!(editor.read(cx).panel, Some(crate::drawing_view::Panel::Note { .. }))), "the note editor opens");
    VisualTestContext::from_window(window, cx).simulate_keystrokes("a b");
    draw(cx, window);
    let typed = cx.update(|cx| match &editor.read(cx).panel {
        Some(crate::drawing_view::Panel::Note { input, .. }) => Some(input.read(cx).value().to_string()),
        _ => None,
    });
    assert_eq!(typed.as_deref(), Some("ab"), "typed into the note");
    let notes = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let e = editor.read(cx);
            e.drawing_sheet().annotations.iter().filter_map(|x| match &x.kind {
                noshape_model::drawing::AnnotationKind::Note { text, .. } => Some(text.clone()),
                _ => None,
            }).collect::<Vec<_>>()
        })
    };
    let before = notes(cx);
    click_at(cx, window, &editor, b, Modifiers::default());
    let after = notes(cx);
    assert_eq!(after.len(), before.len() + 1, "{after:?}");
    assert_eq!(after.last().map(String::as_str), Some("ab"));
    let (open, note_tool, at, preview) = cx.update(|cx| {
        let e = editor.read(cx);
        let preview = e.current_sheet().annotations.iter().any(|x| matches!(&x.kind, noshape_model::drawing::AnnotationKind::Note { text, .. } if text == "NOTE"));
        (e.panel.is_some(), matches!(e.tool, Tool::Note) && e.note_leader.is_none(), e.cursor, preview)
    });
    assert!(!open && note_tool, "no second editor; the Note tool goes on");
    assert!(preview, "the \"NOTE\" preview drawn");
    assert!((at[0] - b[0]).abs() < 0.5 && (at[1] - b[1]).abs() < 0.5, "its preview at the click: {at:?}");
    // (Esc's binding needs the workspace's key context: its action, as the other tests.)
    cx.update(|cx| editor.update(cx, |e, cx| e.cancel(cx)));
    draw(cx, window);
    assert!(cx.update(|cx| matches!(editor.read(cx).tool, Tool::Select)), "Esc ends the tool");
    assert_eq!(notes(cx), after, "Esc adds nothing");
    // Live drwm-3 (qa FEEL-DRW-NOTE-SELECTED-AFTER-PLACE): the placed note isn't left selected, so a click selects it.
    let (id, mid) = cx.update(|cx| {
        let e = editor.read(cx);
        let id = e.drawing_sheet().annotations.iter().rev().find(|x| matches!(&x.kind, noshape_model::drawing::AnnotationKind::Note { text, .. } if text == "ab")).map(|x| x.id).expect("the note");
        let b = e.built.clone().expect("built");
        let picks = e.picks_of(Sel::Annotation(id));
        let t = b.geometry.texts.iter().find(|t| picks.contains(&t.pick)).expect("its text");
        let q = noshape_model::drawing::font::text_box(t);
        (id, [(q[0][0] + q[2][0]) / 2.0, (q[0][1] + q[2][1]) / 2.0])
    });
    assert!(!cx.update(|cx| editor.read(cx).selection.contains(&Sel::Annotation(id))), "not selected after Esc");
    // Hovered: its grips show (live drwm-3 n1).
    assert_eq!(lit_at(cx, window, &editor, mid), Some(Sel::Annotation(id)));
    let grips = cx.update(|cx| {
        let mut o = crate::drawing_scene::Overlay::default();
        editor.read(cx).note_grip_overlay(&mut o);
        o.tinted.len()
    });
    assert!(grips > 0, "a hovered note shows its grips");
    assert_eq!(click_at(cx, window, &editor, mid, Modifiers::default()), vec![Sel::Annotation(id)], "a click selects it");
    // Selected: its text stays black on the box (n2), not tinted.
    let tinted = cx.update(|cx| {
        let e = editor.read(cx);
        let scene = e.build_scene();
        e.picks_of(Sel::Annotation(id)).iter().any(|p| scene.states.get(*p as usize).is_some_and(|s| s & noshape_render::state::SELECTED != 0))
    });
    assert!(!tinted, "a selected note's text isn't tinted");
}

/// Live drw-hcallout-fit 14: a panel over a view hides it from the pointer: nothing under the panel lights (ours lit
/// the view through the palette); off the panel the view lights again.
#[gpui::test]
fn nothing_lights_under_a_panel(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-under-panel");
    real_sheet(cx, window, &editor);
    let pl = cx.update(|cx| editor.read(cx).built.as_ref().and_then(|b| b.placements.first().copied())).expect("a view");
    let c = [(pl.min[0] + pl.max[0]) / 2.0, (pl.min[1] + pl.max[1]) / 2.0];
    assert_eq!(view_of(&lit_at(cx, window, &editor, c)), Some(pl.id), "the view lights with no panel");
    // Move to sheet opens where its menu was: just above and left of the view's centre, so the dialog covers it.
    cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let l = e.sheet_to_local(c);
            e.menu_at = [l[0] - 20.0, l[1] - 15.0];
            e.open_move_sheet(crate::drawing_move_sheet::MoveTarget::View(pl.id), cx);
        })
    });
    draw(cx, window);
    assert_eq!(lit_at(cx, window, &editor, c), None, "nothing lights under the dialog");
    cx.update(|cx| {
        editor.update(cx, |e, cx| {
            e.move_sheet = None;
            cx.notify();
        })
    });
    draw(cx, window);
    assert_eq!(view_of(&lit_at(cx, window, &editor, c)), Some(pl.id), "the view lights again once it closes");
}

/// qa DRW-DIALOG-FIRST-FOCUS (live drawing/1047, 1037): View properties opens with View orientation focused and Move
/// to sheet with Sheet focused (a 2 px blue underline); closing one gives the sheet its focus back.
#[gpui::test]
fn view_dialogs_open_with_their_first_select_focused(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-first-focus");
    real_sheet(cx, window, &editor);
    let view = cx.update(|cx| editor.read(cx).current_sheet().views.first().map(|v| v.id)).expect("a view");
    let state = |cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| {
            let e = editor.read(cx);
            (e.first_lit, e.first_field.is_focused(w), e.focus.is_focused(w))
        })
        .unwrap()
    };
    draw(cx, window);
    assert_eq!(state(cx), (false, false, true), "the sheet has the focus");
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_view_props(view, w, cx))).unwrap();
    draw(cx, window);
    draw(cx, window);
    assert_eq!(state(cx), (true, true, false), "View orientation focused");
    cx.update(|cx| editor.update(cx, |e, cx| {
        e.view_props = None;
        cx.notify();
    }));
    draw(cx, window);
    draw(cx, window);
    assert_eq!(state(cx), (false, false, true), "closed: the sheet's focus again");
    cx.update(|cx| editor.update(cx, |e, cx| e.open_move_sheet(crate::drawing_move_sheet::MoveTarget::View(view), cx)));
    draw(cx, window);
    draw(cx, window);
    assert_eq!(state(cx), (true, true, false), "Move to sheet's Sheet focused");
}

/// Live C11 (a), bm 26796: the Note tool frames a view's vertex under the pointer in the hollow orange square, about
/// 15 px, where the Dimension tool puts its disc.
#[gpui::test]
fn the_note_tool_frames_a_vertex_in_a_15_px_square(cx: &mut TestAppContext) {
    use crate::drawing_scene::SnapMark;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-note-square");
    real_sheet(cx, window, &editor);
    let corner = cx.update(|cx| {
        let e = editor.read(cx);
        let pl = e.built.as_ref().expect("built").placements.first().cloned().expect("a view");
        let g = e.geoms.get(&pl.id).cloned().expect("geometry");
        g.snaps.iter().map(|s| pl.to_sheet(s.p)).min_by(|a, b| (a[0] + a[1]).total_cmp(&(b[0] + b[1]))).expect("a vertex")
    });
    let mark = |cx: &mut TestAppContext, tool: Tool| {
        cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(tool, cx)));
        draw(cx, window);
        let mm = cx.update(|cx| editor.read(cx).tol_mm(4.0)) * std::f64::consts::FRAC_1_SQRT_2;
        lit_at(cx, window, &editor, [corner[0] - mm, corner[1] - mm]);
        cx.update(|cx| {
            let e = editor.read(cx);
            e.overlay.marks.iter().find(|(p, _, _)| (p[0] - corner[0]).hypot(p[1] - corner[1]) < 1e-9).map(|m| (m.1, m.2 / e.tol_mm(1.0)))
        })
    };
    let (kind, size_px) = mark(cx, Tool::Note).expect("the Note tool marks the vertex");
    assert_eq!(kind, SnapMark::Box);
    assert!((size_px - 15.0).abs() < 1e-6, "about 15 px: {size_px}");
    let dim = Tool::Dimension { kind: noshape_scene::drawing_tools::DimTool::Linear, picks: vec![] };
    assert_eq!(mark(cx, dim).map(|m| m.0), Some(SnapMark::Disc), "the Dimension tool's disc");
}

/// Live drw-hover-1122 tN-edge / tN-border: the Note tool marks where a click would hang its leader on a line, a view
/// edge or the sheet's frame (7 px in), with a ~15 px hourglass; the click there anchors the leader (on the frame, a
/// sheet point).
#[gpui::test]
fn the_note_tool_marks_a_leader_anchor_on_an_edge_or_the_frame_with_an_hourglass(cx: &mut TestAppContext) {
    use crate::drawing_scene::SnapMark;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-note-hourglass");
    real_sheet(cx, window, &editor);
    let (a, b, _) = horizontal_edge(cx, &editor);
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Note, cx)));
    draw(cx, window);
    let hourglass = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let e = editor.read(cx);
            e.overlay.marks.iter().find(|m| m.1 == SnapMark::Hourglass).map(|m| (m.0, m.2 / e.tol_mm(1.0)))
        })
    };
    let on_edge = [a[0] + (b[0] - a[0]) / 3.0, a[1]];
    lit_at(cx, window, &editor, on_edge);
    let (p, size_px) = hourglass(cx).expect("an hourglass on the edge");
    assert!((p[0] - on_edge[0]).hypot(p[1] - on_edge[1]) < 1e-6, "at the hotspot: {p:?} vs {on_edge:?}");
    assert!((size_px - 15.0).abs() < 1e-6, "about 15 px: {size_px}");
    let ([fx0, fy0, _, fy1], zoom) = cx.update(|cx| (editor.read(cx).current_sheet().size.frame_rect(), editor.read(cx).zoom));
    let y = (fy0 + fy1) / 2.0 + 10.0;
    lit_at(cx, window, &editor, [fx0 + 8.0 / zoom, y]);
    assert_eq!(hourglass(cx), None, "8 px inside the frame: nothing");
    lit_at(cx, window, &editor, [fx0 + 6.0 / zoom, y]);
    let (p, _) = hourglass(cx).expect("an hourglass on the frame 6 px in");
    assert!((p[0] - fx0).abs() < 1e-9 && (p[1] - y).abs() < 0.01, "on the frame line: {p:?}");
    click_at(cx, window, &editor, [fx0 + 6.0 / zoom, y], Modifiers::default());
    let leader = cx.update(|cx| editor.read(cx).note_leader.clone()).expect("the click anchors a leader");
    assert_eq!(leader.view, None, "a sheet point");
    assert!((leader.point[0] - fx0).abs() < 1e-9, "{:?}", leader.point);
    lit_at(cx, window, &editor, [fx0 + 5.0 / zoom, y]);
    assert_eq!(hourglass(cx), None, "no hourglass once the leader is anchored");
}

/// Live drw-hover-1122 tD-border and its reach table: the Dimension tool lights the sheet frame's whole line from 7 px,
/// and a click there takes it; with something picked the line doesn't light (live dim-frame-line-1123).
#[gpui::test]
fn the_dimension_tool_lights_the_sheets_frame_line_from_7_px_as_its_first_pick(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::{DimTool, Pick};
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-dim-frame-line");
    real_sheet(cx, window, &editor);
    let ([x, y0, _, y1], zoom) = cx.update(|cx| (editor.read(cx).current_sheet().size.frame_rect(), editor.read(cx).zoom));
    let y = (y0 + y1) / 2.0 + 10.0;
    let lit = |cx: &mut TestAppContext, px: f64| {
        lit_at(cx, window, &editor, [x + px / zoom, y]);
        cx.update(|cx| editor.read(cx).overlay.tinted.iter().filter(|t| t.1 == crate::drawing_view::sheet_marks().hover.rgb8()).map(|t| t.0.clone()).collect::<Vec<_>>())
    };
    assert!(lit(cx, 3.0).is_empty(), "no tool: the line is no pick");
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Dimension { kind: DimTool::Linear, picks: vec![] }, cx)));
    draw(cx, window);
    assert!(lit(cx, 8.0).is_empty(), "8 px inside the frame: nothing");
    let lines = lit(cx, 6.0);
    let [side] = lines.as_slice() else { panic!("one line lit 6 px in: {lines:?}") };
    let (low, high) = (side[0][1].min(side[1][1]), side[0][1].max(side[1][1]));
    assert!(side.iter().all(|p| (p[0] - x).abs() < 1e-6) && (low - y0).abs() < 1e-6 && (high - y1).abs() < 1e-6, "the whole left side: {side:?}");
    click_at(cx, window, &editor, [x + 6.0 / zoom, y], Modifiers::default());
    assert!(cx.update(|cx| matches!(&editor.read(cx).tool, Tool::Dimension { picks, .. } if matches!(picks.as_slice(), [Pick::Line { .. }]))), "the click takes it");
    assert!(lit(cx, 5.0).is_empty(), "picked: no second light");
}

/// Help D22: the Dimension tool snaps to an edge's midpoint only after Shift+Q (its status says so); a new tool starts
/// without them.
#[gpui::test]
fn midpoints_snap_only_after_shift_q(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::DimTool;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-shift-q");
    real_sheet(cx, window, &editor);
    let (a, b, _) = horizontal_edge(cx, &editor);
    let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
    let dim = || Tool::Dimension { kind: DimTool::Linear, picks: vec![] };
    let on_mid = |cx: &mut TestAppContext| {
        lit_at(cx, window, &editor, mid);
        cx.update(|cx| editor.read(cx).hover_snap).is_some_and(|s| (s[0] - mid[0]).hypot(s[1] - mid[1]) < 1e-6)
    };
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(dim(), cx)));
    draw(cx, window);
    assert!(!on_mid(cx), "no midpoint before Shift+Q");
    cx.update_window(window, |_, w, cx| w.focus(&editor.focus_handle(cx), cx)).unwrap();
    VisualTestContext::from_window(window, cx).simulate_keystrokes("shift-q");
    draw(cx, window);
    assert_eq!(cx.update(|cx| editor.read(cx).status.clone()).as_deref(), Some("Midpoints and quad points on"));
    assert!(on_mid(cx), "Shift+Q: the midpoint snaps");
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Select, cx)));
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(dim(), cx)));
    draw(cx, window);
    assert!(!on_mid(cx), "the next Dimension command starts without them");
}

/// bm 4092: with two snap points in reach the nearer one snaps, under one marker.
#[gpui::test]
fn of_two_points_in_reach_the_nearer_snaps_under_one_marker(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::DimTool;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-nearer");
    real_sheet(cx, window, &editor);
    let (a, b, _) = horizontal_edge(cx, &editor);
    // Zoomed out until the edge is 12 px long: both its ends within the 8 px reach of a point between them.
    cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let px_per_mm = 1.0 / e.tol_mm(1.0);
            e.zoom *= 12.0 / ((b[0] - a[0]) * px_per_mm);
            e.set_tool(Tool::Dimension { kind: DimTool::Linear, picks: vec![] }, cx);
        })
    });
    draw(cx, window);
    let len_px = cx.update(|cx| (b[0] - a[0]) / editor.read(cx).tol_mm(1.0));
    assert!((len_px - 12.0).abs() < 0.1, "the edge is {len_px} px");
    for (from_a_px, want) in [(4.0, a), (8.0, b)] {
        let mm = cx.update(|cx| editor.read(cx).tol_mm(from_a_px));
        lit_at(cx, window, &editor, [a[0] + mm, a[1]]);
        cx.update(|cx| {
            let e = editor.read(cx);
            let s = e.hover_snap.expect("a snap");
            assert!((s[0] - want[0]).hypot(s[1] - want[1]) < 1e-6, "{from_a_px} px from one end: {s:?}, not {want:?}");
            assert_eq!(e.overlay.marks.len(), 1, "one marker: {:?}", e.overlay.marks);
        });
    }
}

/// Live2 feel/drawing.json F3: a box dragged left to right is the window box (blue, solid), right to left the
/// crossing box (yellow, dashed).
#[gpui::test]
fn a_box_dragged_right_is_the_window_box_and_left_the_crossing_box(cx: &mut TestAppContext) {
    use crate::viewport::BoxStyle;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-box-look");
    real_sheet(cx, window, &editor);
    // An empty spot of the sheet: inside its frame, left of every view.
    let start = cx.update(|cx| {
        let e = editor.read(cx);
        let [x0, y0, _, _] = e.current_sheet().size.frame_rect();
        [x0 + 30.0, y0 + 20.0]
    });
    for (dx, want) in [(25.0, BoxStyle::Window), (-25.0, BoxStyle::Crossing)] {
        let from = at_window(cx, &editor, start);
        let mut v = VisualTestContext::from_window(window, cx);
        v.simulate_mouse_move(from, None, Modifiers::default());
        v.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
        let mm = cx.update(|cx| editor.read(cx).tol_mm(dx));
        let to = at_window(cx, &editor, [start[0] + mm, start[1] + mm.abs()]);
        VisualTestContext::from_window(window, cx).simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::default());
        draw(cx, window);
        assert_eq!(cx.update(|cx| editor.read(cx).select_box_style()), Some(want), "dragged {dx} px");
        VisualTestContext::from_window(window, cx).simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
        draw(cx, window);
    }
}

/// ui-parity drw-revision-table-delete: a revision table placed at (150, 150) over Top's box, Esc, then right-clicked
/// at (70, 130) on its Revision cell: the reader keeps reading Top's box (the table's orange there), never Front's.
#[gpui::test]
fn a_right_clicked_revision_table_reads_in_tops_box_not_fronts(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::TableTool;
    START.set(Some("block-drawing"));
    let (window, editor) = drawing(cx, "feel-revtable-rclick");
    real_sheet(cx, window, &editor);
    let read = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).ui_drawing_state(cx)["selection"].clone());
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Table { kind: TableTool::Revision, view: None, origin: None }, cx)));
    draw(cx, window);
    click_at(cx, window, &editor, [150.0, 150.0], Modifiers::default());
    cx.update(|cx| editor.update(cx, |e, cx| e.cancel(cx)));
    draw(cx, window);
    let p = at_window(cx, &editor, [70.0, 130.0]);
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_mouse_move(p, None, Modifiers::default());
    v.simulate_mouse_down(p, MouseButton::Right, Modifiers::default());
    v.simulate_mouse_up(p, MouseButton::Right, Modifiers::default());
    draw(cx, window);
    let sel = cx.update(|cx| editor.read(cx).selection.clone());
    assert!(matches!(sel[..], [Sel::Table(_)]), "the table taken by the right-click: {sel:?}");
    let s = read(cx);
    assert_eq!(s, json!([{ "kind": "EDGE", "owner": "Top" }]), "its orange read in Top's box alone");
}

/// ui-parity drw-inspection-diameter s13-s14: an inspection item's red-orange bubble inside Top's box reads EDGE Top
/// with nothing selected (live: Esc in the Inspection table left Top lit); above the box (drw-inspection-item: 1.575's
/// over Front) or with inspection items hidden, nothing.
#[gpui::test]
fn an_inspection_bubble_in_a_views_box_reads_lit_with_nothing_selected(cx: &mut TestAppContext) {
    use noshape_model::drawing::{Annotation, AnnotationKind};
    START.set(Some("block-drawing"));
    let (window, editor) = drawing(cx, "feel-inspection-bubble");
    real_sheet(cx, window, &editor);
    let read = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).ui_drawing_state(cx)["selection"].clone());
    let top = cx.update(|cx| { let e = editor.read(cx); e.current_sheet().views.iter().map(|v| v.id).find(|v| e.ui_view_name(*v) == "Top") }).expect("Top");
    let (centre, above) = cx.update(|cx| {
        let pl = editor.read(cx).placement(top).expect("placed");
        ([(pl.min[0] + pl.max[0]) / 2.0, (pl.min[1] + pl.max[1]) / 2.0], [(pl.min[0] + pl.max[0]) / 2.0, pl.max[1] + 30.0])
    });
    let put = |cx: &mut TestAppContext, at: [f64; 2]| {
        cx.update(|cx| editor.update(cx, |e, cx| {
            let sheet = e.sheet;
            e.edit("Note", cx, |d| {
                let s = &mut d.sheets[sheet];
                s.annotations.retain(|a| !matches!(a.kind, AnnotationKind::Note { .. }));
                let id = s.next_annotation_id();
                s.annotations.push(Annotation { id, kind: AnnotationKind::Note { text: "N".into(), height_mm: 3.0, style: Default::default() }, position: at, inspection: Some(1), ..Default::default() });
            });
            e.selection.clear();
        }));
        draw(cx, window);
    };
    put(cx, centre);
    assert_eq!(read(cx), json!([{ "kind": "EDGE", "owner": "Top" }]), "the bubble in Top's box");
    cx.update(|cx| editor.update(cx, |e, cx| e.edit("Hide", cx, |d| d.props.hide_inspection = true)));
    draw(cx, window);
    assert_eq!(read(cx), json!([]), "hidden: no bubble");
    cx.update(|cx| editor.update(cx, |e, cx| e.edit("Show", cx, |d| d.props.hide_inspection = false)));
    put(cx, above);
    assert_eq!(read(cx), json!([]), "above the box: nothing");
}

/// Live drw-custom-table-split s15 ("Escape doesn't clear the selection"), drw-custom-table-cell s21: a selected custom
/// table stays selected through Esc.
#[gpui::test]
fn esc_keeps_a_selected_custom_table(cx: &mut TestAppContext) {
    use noshape_model::drawing::Table;
    let (window, editor) = drawing(cx, "feel-custom-table-esc");
    real_sheet(cx, window, &editor);
    cx.update(|cx| editor.update(cx, |e, cx| {
        let doc = &e.doc.read(cx).session.doc;
        let tab = doc.ordered_tabs().into_iter().find(|t| matches!(t.content, noshape_model::TabContent::PartStudio(_))).unwrap().id;
        let kind = noshape_scene::drawing_tools::custom_table_kind(tab, None, tab, "t".into(), None, false, Default::default());
        let sheet = e.sheet;
        e.drawing.sheets[sheet].tables.push(Table::new(9102, kind, [200.0, 150.0]));
        e.selection = vec![Sel::Table(9102)];
    }));
    draw(cx, window);
    cx.update(|cx| editor.update(cx, |e, cx| e.cancel(cx)));
    assert_eq!(cx.update(|cx| editor.read(cx).selection.clone()), vec![Sel::Table(9102)], "still selected");
}

/// ui-parity drw-centerline-2-point s2 (recorder 11-07: nothing) and -cylinder-axis s2 (11-18.1: EDGE Front): a 2 point
/// centerline's first point reads EDGE of its view for the recorders from 11-14 on.
#[gpui::test]
fn a_centerlines_first_point_reads_for_the_newer_recorders(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::PickedPoint;
    START.set(Some("block-drawing"));
    let (window, editor) = drawing(cx, "feel-centerline-first");
    real_sheet(cx, window, &editor);
    let top = cx.update(|cx| { let e = editor.read(cx); e.current_sheet().views.iter().map(|v| v.id).find(|v| e.ui_view_name(*v) == "Top") }).expect("Top");
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Centerline { first: Some(PickedPoint { view: top, p: [0.0, 0.0], r: None }) }, cx)));
    draw(cx, window);
    let s = cx.update(|cx| editor.read(cx).ui_drawing_state(cx)["selection"].clone());
    assert_eq!(s, json!([{ "kind": "EDGE", "owner": "Top", "since": "2026-11-14.1" }]));
}

/// ui-parity drw-max-min-fillet-arc s2: Maximum / minimum takes Front's R4 fillet arc as its circle, but only the quarter
/// arc drawn lights (at live's 0.255 mm a pixel: under the reader's 60 px, nothing read; the whole circle would be).
#[gpui::test]
fn a_max_min_pick_on_an_arc_lights_only_the_arc(cx: &mut TestAppContext) {
    use noshape_model::drawing::views::EdgeGeom;
    use noshape_scene::drawing_tools::{DimTool, Pick};
    START.set(Some("chamfer-fillet-block-drawing"));
    let (window, editor) = drawing(cx, "feel-maxmin-arc");
    real_sheet(cx, window, &editor);
    let (front, center, radius) = cx.update(|cx| {
        let e = editor.read(cx);
        let front = e.current_sheet().views.iter().map(|v| v.id).find(|v| e.ui_view_name(*v) == "Front").expect("Front");
        let g = e.geoms.get(&front).expect("its geometry");
        let (c, r) = g.model_edges.iter().find_map(|me| match me.geom {
            EdgeGeom::Circle { center, radius, face_on: true, .. } => Some((center, radius)),
            _ => None,
        }).expect("the fillet's arc");
        (front, c, r)
    });
    cx.update(|cx| editor.update(cx, |e, cx| {
        e.zoom = 1.0 / 0.25539;
        e.set_tool(Tool::Dimension { kind: DimTool::MaxMin, picks: vec![Pick::CircleAt { view: front, center, radius, r: None, at: [center[0] + radius, center[1]] }] }, cx);
    }));
    draw(cx, window);
    let s = cx.update(|cx| editor.read(cx).ui_drawing_state(cx)["selection"].clone());
    assert_eq!(s, json!([]), "a quarter of an R4 arc: under 60 px");
    // The right side's edge picked next: both picks' orange together pass 60 px (live s3).
    let (a, b) = cx.update(|cx| {
        let g = editor.read(cx).geoms.get(&front).cloned().expect("its geometry");
        g.model_edges.iter().filter_map(|me| match me.geom {
            EdgeGeom::Line { a, b } if (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() > 1e-6 => Some((a, b)),
            _ => None,
        }).max_by(|x, y| x.0[0].total_cmp(&y.0[0])).expect("the right side")
    });
    let pt = |p: [f64; 2]| noshape_scene::drawing_tools::PickedPoint { view: front, p, r: None };
    cx.update(|cx| editor.update(cx, |e, cx| {
        let Tool::Dimension { picks, .. } = &e.tool else { panic!("the tool") };
        let mut picks = picks.clone();
        picks.push(Pick::Line { a: pt(a), b: pt(b) });
        e.tool = Tool::Dimension { kind: DimTool::MaxMin, picks };
        e.redraw(cx);
    }));
    draw(cx, window);
    let s = cx.update(|cx| editor.read(cx).ui_drawing_state(cx)["selection"].clone());
    assert_eq!(s, json!([{ "kind": "EDGE", "owner": "Front" }]), "the arc and the side's 6 mm edge");
}

/// Live dr454-balloon-after-bom s7-s11: a table just placed stays selected through Esc, and the next tool lets it go.
#[gpui::test]
fn a_just_placed_table_is_let_go_by_the_next_tool(cx: &mut TestAppContext) {
    START.set(Some("block-drawing-table"));
    SETUP.set(Some(|ctx, d| {
        call(ctx, "drawing_custom_table", json!({ "drawing": d, "table": "Part faces", "position": [150, 150] }));
    }));
    let (window, editor) = drawing(cx, "feel-placed-table-tool");
    real_sheet(cx, window, &editor);
    let id = cx.update(|cx| editor.read(cx).current_sheet().tables.first().map(|t| t.id)).expect("the table");
    let got = cx.update(|cx| editor.update(cx, |e, cx| {
        e.selection = vec![Sel::Table(id)];
        e.placed_table = Some(id);
        e.cancel(cx);
        let kept = e.selection.clone();
        e.set_tool(Tool::Balloon { anchor: None }, cx);
        (kept, e.selection.clone(), e.placed_table)
    }));
    assert_eq!(got, (vec![Sel::Table(id)], vec![], None), "(after Esc, after Callout, placed)");
}

/// Live drw-custom-table-properties s8-s13: the Part faces table placed at (150, 150) over Top's right edge reads EDGE
/// Top while selected: just placed, after a right-click, while its Custom table properties dialog is open, after Esc.
#[gpui::test]
fn a_custom_table_stays_read_selected_through_its_properties(cx: &mut TestAppContext) {
    START.set(Some("block-drawing-table"));
    SETUP.set(Some(|ctx, d| {
        call(ctx, "drawing_custom_table", json!({ "drawing": d, "table": "Part faces", "position": [150, 150] }));
    }));
    let (window, editor) = drawing(cx, "feel-custom-table-props");
    real_sheet(cx, window, &editor);
    let id = cx.update(|cx| editor.read(cx).current_sheet().tables.iter().find(|t| matches!(t.kind, noshape_model::drawing::TableKind::Custom { .. })).map(|t| t.id)).expect("the custom table");
    cx.update(|cx| editor.update(cx, |e, cx| {
        e.selection = vec![Sel::Table(id)];
        e.placed_table = Some(id);
        e.redraw(cx);
    }));
    draw(cx, window);
    let read = |cx: &mut TestAppContext| cx.update(|cx| { let e = editor.read(cx); (e.selection.clone(), e.ui_drawing_state(cx)["selection"].clone()) });
    let placed = read(cx);
    cx.update(|cx| editor.update(cx, |e, cx| { e.placed_table = None; e.redraw(cx) }));
    draw(cx, window);
    let before = read(cx);
    cx.update(|cx| editor.update(cx, |e, cx| e.open_custom_props(id, cx)));
    // Opened from the right-click menu, the menu leaves the selection alone while a dialog is open.
    assert!(cx.update(|cx| editor.read(cx).dialog_or_mode_open()), "the dialog counts as open");
    draw(cx, window);
    let open = read(cx);
    cx.update(|cx| editor.update(cx, |e, cx| e.cancel(cx)));
    draw(cx, window);
    let after = read(cx);
    let n = |r: &(Vec<Sel>, Value)| (r.0.clone(), r.1.as_array().map_or(0, |a| a.len()));
    let want = (vec![Sel::Table(id)], 1);
    assert_eq!((n(&placed), n(&before), n(&open), n(&after)), (want.clone(), want.clone(), want.clone(), want), "{placed:?} {before:?} {open:?} {after:?}");
}

/// Live drwm-1 (e7; e3, v3): a click in the title block keeps a selected view; it reads VIEW, under the pointer with the
/// `light` mark (its frame tan, its edges orange: older recorders said EDGE).
#[gpui::test]
fn a_title_block_click_keeps_a_selected_view(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-title-block-click");
    real_sheet(cx, window, &editor);
    let (v, centre, name) = cx.update(|cx| {
        let e = editor.read(cx);
        let v = e.current_sheet().views[0].id;
        let pl = e.placement(v).expect("placed");
        (v, [(pl.min[0] + pl.max[0]) / 2.0, (pl.min[1] + pl.max[1]) / 2.0], e.ui_view_name(v))
    });
    cx.update(|cx| editor.update(cx, |e, _| e.selection = vec![Sel::View(v)]));
    let sel = click_at(cx, window, &editor, [200.0, 30.0], Modifiers::default());
    assert!(sel.contains(&Sel::View(v)), "a title block click keeps the view: {sel:?}");
    let read = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).ui_state(cx))["drawing"]["selection"].clone();
    assert!(view_of(&lit_at(cx, window, &editor, centre)) == Some(v), "the view under the pointer");
    assert_eq!(read(cx), json!([{"kind": "VIEW", "owner": name, "light": true}]), "hovered: its frame tan");
    let away = cx.update(|cx| [editor.read(cx).current_sheet().size.size_mm().0 - 4.6, 19.0]);
    assert_eq!(lit_at(cx, window, &editor, away), None);
    assert_eq!(read(cx), json!([{"kind": "VIEW", "owner": name}]), "the pointer away: VIEW");
    // Its View properties open (a double-click), the pointer back on it: the selection frame, VIEW (live
    // drw-edge-view-hover-matrix v5).
    lit_at(cx, window, &editor, centre);
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_view_props(v, w, cx))).unwrap();
    draw(cx, window);
    assert_eq!(read(cx), json!([{"kind": "VIEW", "owner": name}]), "View properties open: VIEW");
}

/// qa workflow 09 (FEEL-DRW-VIEW-HOVER-AFTER-PLACE): the view Insert view just placed is drawn picked, its edges and
/// frame orange, the pointer still on it (live s05); the projected view placed next takes the tan hover frame with
/// the pointer on it, its edges plain, and the parent is no longer lit (live s06).
#[gpui::test]
fn a_just_placed_view_is_lit_under_the_pointer(cx: &mut TestAppContext) {
    use noshape_render::state;
    SUGGESTED.set(false);
    let (window, editor) = drawing(cx, "feel-place-lit");
    let studio = cx.update(|cx| editor.read(cx).doc.read(cx).session.doc.tabs.iter().find(|t| matches!(t.content, noshape_model::TabContent::PartStudio(_))).map(|t| t.id).expect("the Part Studio"));
    cx.update(|cx| editor.update(cx, |e, cx| e.choose_source(studio, None, cx)));
    for _ in 0..600 {
        if cx.update(|cx| editor.read(cx).pending_view().is_some()) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        cx.executor().advance_clock(std::time::Duration::from_millis(50));
        draw(cx, window);
    }
    let lit = |cx: &mut TestAppContext, v: noshape_model::drawing::ViewId, flag: u32| {
        cx.update(|cx| {
            let e = editor.read(cx);
            let scene = e.build_scene();
            // (Its label stays black: qa workflows-1123 08.)
            let label = |p: &u32| matches!(e.built.as_ref().and_then(|b| b.picks.get(*p as usize)), Some(noshape_model::drawing::build::PickTarget::ViewLabel(_)));
            let picks: Vec<u32> = e.picks_of(Sel::View(v)).into_iter().filter(|p| !label(p)).collect();
            (picks.iter().filter(|p| scene.states.get(**p as usize).is_some_and(|s| s & flag != 0)).count(), picks.len())
        })
    };
    let frames = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).view_frames());
    let drawn = |cx: &mut TestAppContext, n: usize| {
        for _ in 0..1500 {
            let ids = cx.update(|cx| {
                let e = editor.read(cx);
                let ids: Vec<_> = e.drawing_sheet().views.iter().map(|v| v.id).collect();
                (ids.len() == n && ids.iter().all(|v| e.placement(*v).is_some() && !e.picks_of(Sel::View(*v)).is_empty())).then_some(ids)
            });
            if let Some(ids) = ids {
                return ids;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
            cx.executor().advance_clock(std::time::Duration::from_millis(50));
            draw(cx, window);
        }
        panic!("{n} views not drawn");
    };
    let base_at = [150.0, 190.0];
    click_sheet(cx, window, &editor, base_at);
    let base = drawn(cx, 1)[0];
    assert!(cx.update(|cx| editor.read(cx).selection.is_empty()), "not selected");
    assert_eq!(frames(cx), vec![(base, crate::drawing_view::sheet_marks().selected.hex())], "the new view framed in orange under the pointer");
    let (on, all) = lit(cx, base, state::SELECTED);
    assert!(all > 0 && on == all, "its edges orange: {on} of {all}");
    let below = [base_at[0], base_at[1] - 90.0];
    click_sheet(cx, window, &editor, below);
    let projected = drawn(cx, 2).into_iter().find(|id| *id != base).expect("the projected view");
    assert_eq!(frames(cx), vec![(projected, crate::drawing_view::sheet_marks().hover.hex())], "the placed projected view framed in tan, the parent no longer");
    assert_eq!(lit(cx, projected, state::SELECTED | state::HOVER).0, 0, "its edges plain");
    assert_eq!(lit(cx, base, state::SELECTED | state::HOVER).0, 0, "the parent plain");
}

/// qa workflow 09 (FEEL-DRW-DIM-PLACE-DOTS): a dimension placed on a view's edge, the tool still on, is bold and
/// selected with no dots on the edge's ends (live s10); the 2 point one keeps its points' discs (the test above).
#[gpui::test]
fn a_dimension_placed_on_an_edge_leaves_no_dots_on_its_ends(cx: &mut TestAppContext) {
    use noshape_render::Drawable;
    use noshape_scene::drawing_tools::DimTool;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-dim-place-dots");
    real_sheet(cx, window, &editor);
    let mid = cx.update(|cx| {
        let e = editor.read(cx);
        let pl = e.built.as_ref().expect("built").placements.first().cloned().expect("a view");
        let g = e.geoms.get(&pl.id).cloned().expect("geometry");
        let len = |p: &[[f64; 2]]| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]);
        let edge = g.edges.iter().filter(|x| x.visible && x.points.len() == 2).max_by(|a, b| len(&a.points).total_cmp(&len(&b.points))).expect("a straight edge");
        let (p, q) = (pl.to_sheet(edge.points[0]), pl.to_sheet(edge.points[1]));
        [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0]
    });
    let points = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).build_scene().instances.iter().filter(|i| i.layer == 18 && matches!(i.drawable, Drawable::Points(_))).count());
    let before = points(cx);
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Dimension { kind: DimTool::Linear, picks: vec![] }, cx)));
    draw(cx, window);
    click_at(cx, window, &editor, mid, Modifiers::default());
    assert!(cx.update(|cx| editor.read(cx).pending_annotation().is_some()), "a dimension being placed");
    let sel = click_at(cx, window, &editor, [mid[0] + 2.0, mid[1] + 12.0], Modifiers::default());
    assert!(matches!(sel.as_slice(), [Sel::Annotation(_)]), "placed: selected ({sel:?})");
    assert!(cx.update(|cx| editor.read(cx).overlay.marks.is_empty()), "no discs on the edge's ends");
    assert_eq!(points(cx), before, "no dots drawn on the edge's ends");
}

/// Live workflow 23 step 24: a hovered balloon tints only itself (its ring and text box); its leader keeps its ink and
/// arrowhead, not the tan overlay.
#[gpui::test]
fn a_hovered_balloon_keeps_its_leader_black(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    SETUP.set(Some(|ctx, dw| {
        let g = call(ctx, "drawing_get", json!({ "drawing": dw }));
        let num = |v: &Value| v.as_f64().unwrap_or(0.0);
        let edge = g["views"][0]["edges"].as_array().and_then(|e| e.iter().find(|e| e["type"] == "line").cloned()).expect("a view edge");
        let mid = [(num(&edge["a"][0]) + num(&edge["b"][0])) / 2.0, (num(&edge["a"][1]) + num(&edge["b"][1])) / 2.0];
        call(ctx, "drawing_callout", json!({ "drawing": dw, "anchor": mid, "position": [mid[0] + 25.0, mid[1] + 25.0], "text": "1" }));
    }));
    let (window, editor) = drawing(cx, "feel-balloon-hover-leader");
    real_sheet(cx, window, &editor);
    let (hovered, selected, leader, ring) = cx.update(|cx| {
        let e = editor.read(cx);
        let a = e.current_sheet().annotations.iter().find(|a| matches!(a.kind, noshape_model::drawing::AnnotationKind::Balloon { .. })).expect("the balloon");
        let (b, picks) = (e.built.clone().expect("built"), e.picks_of(Sel::Annotation(a.id)));
        let leader: Vec<Vec<[f64; 2]>> = b.geometry.leader_paths.iter().filter(|(id, ..)| *id == a.id).map(|(_, _, p)| p.points.clone()).collect();
        let lines = |c: u32| e.tinted_lines(&b, &picks, c).into_iter().map(|(_, l)| l.points.clone()).collect::<Vec<_>>();
        let (hovered, selected) = (lines(crate::drawing_view::sheet_marks().hover.hex()), lines(crate::drawing_view::sheet_marks().selected.hex()));
        let ring = hovered.iter().any(|l| l.len() > 8);
        (hovered, selected, leader, ring)
    });
    assert_eq!(leader.len(), 1, "one leader");
    assert!(ring, "the ring tinted: {hovered:?}");
    assert!(!hovered.contains(&leader[0]), "hovered: the leader as it is");
    assert!(!selected.contains(&leader[0]), "selected: the leader black too (live workflows-1123 10 s20-22)");
    assert!(selected.iter().any(|l| l.len() > 8), "selected: the ring orange");
    let (edges, dots) = cx.update(|cx| {
        let e = editor.read(cx);
        let a = e.current_sheet().annotations.iter().find(|a| matches!(a.kind, noshape_model::drawing::AnnotationKind::Balloon { .. })).map(|a| a.id).expect("the balloon");
        let (edges, dots) = e.leader_touches(a);
        (edges.len(), dots.len())
    });
    assert!(edges > 0 && dots == 1, "the edge its leader is on lit blue with the anchor dot (live workflows-1123 10 s19-22): {edges}, {dots}");
    // Selected: its number black on an orange box (the selected dimension's look), not orange ink.
    let (boxed, text_lit) = cx.update(|cx| {
        editor.update(cx, |e, _| {
            let id = e.current_sheet().annotations.iter().find(|a| matches!(a.kind, noshape_model::drawing::AnnotationKind::Balloon { .. })).map(|a| a.id).expect("the balloon");
            e.selection = vec![Sel::Annotation(id)];
            e.hover = None;
            let b = e.built.clone().expect("built");
            let picks = e.picks_of(Sel::Annotation(id));
            let scene = e.build_scene();
            let texts: Vec<u32> = b.geometry.texts.iter().filter(|t| picks.contains(&t.pick)).map(|t| t.pick).collect();
            let lit = texts.iter().any(|p| scene.states.get(*p as usize).is_some_and(|s| s & noshape_render::scene::state::SELECTED != 0));
            (scene.instances.iter().any(|i| i.layer == -4 && i.color == crate::theme::lin(crate::drawing_view::sheet_marks().selected.hex())), lit)
        })
    });
    assert_eq!((boxed, text_lit), (true, false), "an orange box behind a black number");
}

/// A 2 × 2 general table with its top-left cell clicked (the Cell panel open) and right-clicked (the cells' menu open).
fn cell_menu_open(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<DrawingEditor>, u64) {
    use gpui_kit::{MouseDownEvent, MouseUpEvent};
    let (window, editor) = drawing(cx, name);
    real_sheet(cx, window, &editor);
    let id = cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let id = e.current_sheet().tables.iter().map(|t| t.id).max().unwrap_or(0) + 1;
            e.edit_sheet("Table", cx, |s| {
                s.tables.push(noshape_model::drawing::Table::new(id, noshape_model::drawing::TableKind::General { cells: vec![vec!["a".into(), "b".into()], vec!["c".into(), "d".into()]], title: None, header: false }, [60.0, 200.0]));
            });
            id
        })
    });
    draw(cx, window);
    let cell = cx.update(|cx| {
        let l = editor.read(cx).built.as_ref().and_then(|b| b.table_layout(id).cloned()).expect("the table laid out");
        [(l.xs[0] + l.xs[1]) / 2.0, (l.ys[0] + l.ys[1]) / 2.0]
    });
    click_at(cx, window, &editor, cell, Modifiers::default());
    assert!(cx.update(|cx| editor.read(cx).cell_panel.is_some()), "a clicked cell opens the Cell panel");
    let p = at_window(cx, &editor, cell);
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_event(MouseDownEvent { button: MouseButton::Right, position: p, modifiers: Modifiers::default(), click_count: 1, first_mouse: false });
    v.simulate_event(MouseUpEvent { button: MouseButton::Right, position: p, modifiers: Modifiers::default(), click_count: 1 });
    draw(cx, window);
    assert!(VisualTestContext::from_window(window, cx).debug_bounds("menu:Insert").is_some(), "the cells' menu with Insert ▸");
    (window, editor, id)
}

fn table_rows(cx: &mut TestAppContext, editor: &Entity<DrawingEditor>, id: u64) -> usize {
    cx.update(|cx| match editor.read(cx).current_sheet().table(id).map(|t| &t.kind) {
        Some(noshape_model::drawing::TableKind::General { cells, .. }) => cells.len(),
        _ => 0,
    })
}

/// Live drw-table-insert-row-1122 (entered sideways): the cells' menu's Insert ▸ Row Below adds the row, the Cell
/// panel stays open on the same cell.
#[gpui::test]
fn a_cells_insert_row_below_keeps_the_cell_panel(cx: &mut TestAppContext) {
    let (window, editor, id) = cell_menu_open(cx, "feel-cell-insert-row");
    let mut v = VisualTestContext::from_window(window, cx);
    let insert = v.debug_bounds("menu:Insert").expect("Insert ▸").center();
    v.simulate_mouse_move(insert, None, Modifiers::default());
    cx.executor().advance_clock(std::time::Duration::from_millis(600));
    draw(cx, window);
    let mut v = VisualTestContext::from_window(window, cx);
    let below = v.debug_bounds("menu:Row Below").expect("Insert ▸ Row Below").center();
    v.simulate_mouse_move(below, None, Modifiers::default());
    v.simulate_click(below, Modifiers::default());
    draw(cx, window);
    assert_eq!(table_rows(cx, &editor, id), 3, "a row added");
    cx.update(|cx| {
        let e = editor.read(cx);
        assert!(e.cell_panel.is_some(), "the Cell panel stays");
        assert_eq!(e.cell_sel.map(|c| (c.a, c.b)), Some(((0, 0), (0, 0))), "the same cell selected");
    });
    assert!(VisualTestContext::from_window(window, cx).debug_bounds("dr-cell-panel").is_some(), "the Cell panel drawn");
}

/// Live drw-table-insert-row-1122 (the straight move): a click on the sheet beside the cells' open menu closes it
/// and ends the cell's edit: the Cell panel closes, nothing selected, the table as it was.
#[gpui::test]
fn a_click_beside_a_cells_menu_ends_the_cell_edit(cx: &mut TestAppContext) {
    let (window, editor, id) = cell_menu_open(cx, "feel-cell-menu-click-away");
    let p = at_window(cx, &editor, [8.0, 8.0]);
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_mouse_move(p, None, Modifiers::default());
    v.simulate_click(p, Modifiers::default());
    draw(cx, window);
    assert!(VisualTestContext::from_window(window, cx).debug_bounds("menu:Insert").is_none(), "the menu closed");
    assert_eq!(table_rows(cx, &editor, id), 2, "nothing inserted");
    cx.update(|cx| {
        let e = editor.read(cx);
        assert!(e.cell_panel.is_none() && e.cell_sel.is_none(), "the Cell panel closes");
        assert!(e.selection.is_empty(), "nothing selected: {:?}", e.selection);
    });
}

/// Live drw-table-cell-menu s27: a right-click beside the cells' open menu only closes it (no menu opens, the Cell
/// panel stays).
#[gpui::test]
fn a_right_click_beside_a_cells_menu_only_closes_it(cx: &mut TestAppContext) {
    use gpui_kit::{MouseDownEvent, MouseUpEvent};
    let (window, editor, _) = cell_menu_open(cx, "feel-cell-menu-rclick-away");
    let p = at_window(cx, &editor, [8.0, 8.0]);
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_mouse_move(p, None, Modifiers::default());
    v.simulate_event(MouseDownEvent { button: MouseButton::Right, position: p, modifiers: Modifiers::default(), click_count: 1, first_mouse: false });
    v.simulate_event(MouseUpEvent { button: MouseButton::Right, position: p, modifiers: Modifiers::default(), click_count: 1 });
    draw(cx, window);
    assert!(cx.update(|cx| crate::os_menu::open_menu(cx).is_none()), "no menu open");
    assert!(cx.update(|cx| editor.read(cx).cell_panel.is_some()), "the Cell panel stays");
}

/// Live drw-title-block-dblclick s1: a double-click in the DWG NO. cell (sheet (240, 20) mm, 8 px under the cell's top
/// line) opens the field's Note editor, not the line.
#[gpui::test]
fn a_double_click_in_a_title_cell_by_its_line_edits_the_field(cx: &mut TestAppContext) {
    use gpui_kit::{MouseDownEvent, MouseUpEvent};
    START.set(Some("block-drawing"));
    let (window, editor) = drawing(cx, "feel-title-dblclick");
    real_sheet(cx, window, &editor);
    let mut lit = Vec::new();
    for z in [3.0, 3.5, 1084.0 / 279.4, 4.5, 5.0] {
        cx.update(|cx| editor.update(cx, |e, _| e.zoom = z));
        draw(cx, window);
        lit_at(cx, window, &editor, [240.0, 20.0]);
        lit.push(cx.update(|cx| {
            let e = editor.read(cx);
            e.hover.and_then(|h| e.built.as_ref().and_then(|b| b.picks.get(h as usize).cloned()))
        }));
    }
    let tip = lit.clone();
    cx.update(|cx| editor.update(cx, |e, _| e.zoom = 1084.0 / 279.4));
    lit_at(cx, window, &editor, [150.0, 8.0]);
    let at = at_window(cx, &editor, [240.0, 20.0]);
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_mouse_move(at, None, Modifiers::default());
    for n in 1..=2 {
        v.simulate_event(MouseDownEvent { button: MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: n, first_mouse: false });
        v.simulate_event(MouseUpEvent { button: MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: n });
    }
    draw(cx, window);
    let field = cx.update(|cx| match &editor.read(cx).panel {
        Some(crate::drawing_view::Panel::Note { field, .. }) => field.clone(),
        _ => None,
    });
    let sel = cx.update(|cx| editor.read(cx).selection.clone());
    assert!(!sel.iter().any(|s| matches!(s, Sel::FormatLine(_))), "the line above isn't taken: {sel:?}, lit {lit:?}");
    assert!(field.is_some(), "the field's Note editor: lit {lit:?} ({tip:?}), selection {sel:?}");
}

/// [`a_double_click_in_a_title_cell_by_its_line_edits_the_field`] at once after opening (ui-parity's first step): the
/// field's editor once the sheet is in, never the line above.
#[gpui::test]
fn a_double_click_in_a_title_cell_right_after_opening_edits_the_field(cx: &mut TestAppContext) {
    use gpui_kit::{MouseDownEvent, MouseUpEvent};
    START.set(Some("block-drawing"));
    let (window, editor) = drawing(cx, "feel-title-dblclick-early");
    cx.update(|cx| editor.update(cx, |e, _| e.zoom = 1084.0 / 279.4));
    draw(cx, window);
    let early = cx.update(|cx| editor.read(cx).real_sheet_in());
    let at = at_window(cx, &editor, [240.0, 20.0]);
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_mouse_move(at, None, Modifiers::default());
    for n in 1..=2 {
        v.simulate_event(MouseDownEvent { button: MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: n, first_mouse: false });
        v.simulate_event(MouseUpEvent { button: MouseButton::Left, position: at, modifiers: Modifiers::default(), click_count: n });
    }
    real_sheet(cx, window, &editor);
    draw(cx, window);
    let sel = cx.update(|cx| editor.read(cx).selection.clone());
    let field = cx.update(|cx| match &editor.read(cx).panel {
        Some(crate::drawing_view::Panel::Note { field, .. }) => field.clone(),
        _ => None,
    });
    assert!(!sel.iter().any(|s| matches!(s, Sel::FormatLine(_))), "the line above isn't taken: {sel:?} (real sheet in at the click: {early})");
    assert!(field.is_some(), "the field's Note editor (real sheet in at the click: {early}), selection {sel:?}");
}

/// Live drw-title-block-dblclick: about sheet (240, 20) (8 px under the DWG NO. row's top line, 1.2 px under the top of
/// the field's area) the cell is lit, never that line.
#[gpui::test]
fn the_dwg_no_title_cell_is_lit_8_px_under_its_line_not_the_line(cx: &mut TestAppContext) {
    START.set(Some("block-drawing"));
    let (window, editor) = drawing(cx, "feel-title-cell-sweep");
    real_sheet(cx, window, &editor);
    let z = 1084.0 / 279.4;
    cx.update(|cx| editor.update(cx, |e, _| e.zoom = z));
    draw(cx, window);
    let mut lines = Vec::new();
    for k in -8..=4 {
        let y = 20.0 + f64::from(k) * 0.25 / z;
        lit_at(cx, window, &editor, [240.0, y]);
        let pick = cx.update(|cx| {
            let e = editor.read(cx);
            e.hover.and_then(|h| e.built.as_ref().and_then(|b| b.picks.get(h as usize).cloned()))
        });
        if matches!(pick, Some(noshape_model::drawing::build::PickTarget::FormatLine(_))) {
            lines.push((f64::from(k) * 0.25, pick));
        }
    }
    assert!(lines.is_empty(), "the line lit at px offsets {lines:?}");
}

/// Live drw-drag-feel-1122 (T): while a placed dimension's text is dragged, a red ✕ sits on it and every other dimension
/// shows its + marks; in line with another item's height a pink inference line shows and the text holds on it; the
/// release clears them all.
#[gpui::test]
fn a_dragged_dimension_text_shows_its_x_the_others_marks_and_the_line_it_holds_on(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    DIMENSIONED.set(true);
    // A second dimension, on the first view's shortest straight edge.
    SETUP.set(Some(|ctx, dw| {
        let g = call(ctx, "drawing_get", json!({ "drawing": dw }));
        let num = |v: &Value| v.as_f64().unwrap_or(0.0);
        let len = |e: &Value| (num(&e["b"][0]) - num(&e["a"][0])).hypot(num(&e["b"][1]) - num(&e["a"][1]));
        let edges = g["views"][0]["edges"].as_array().cloned().unwrap_or_else(|| panic!("the first view's edges: {g}"));
        let short = edges.iter().filter(|e| e["type"] == "line").min_by(|a, b| len(a).total_cmp(&len(b))).expect("a straight edge");
        let mid = [(num(&short["a"][0]) + num(&short["b"][0])) / 2.0, (num(&short["a"][1]) + num(&short["b"][1])) / 2.0];
        call(ctx, "drawing_dimension", json!({ "drawing": dw, "picks": [mid], "place": [mid[0] + 25.0, mid[1]] }));
    }));
    let (window, editor) = drawing(cx, "feel-dim-drag-marks");
    DIMENSIONED.set(false);
    real_sheet(cx, window, &editor);
    let dims: Vec<u64> = cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().filter(|a| a.kind.is_dimension()).map(|a| a.id).collect());
    assert_eq!(dims.len(), 2, "two dimensions");
    // (The fixture's own, on the longest edge, came second: that one is dragged.)
    let dims = [dims[1], dims[0]];
    let text_mid = |cx: &mut TestAppContext, id: u64| {
        cx.update(|cx| {
            let e = editor.read(cx);
            let (b, picks) = (e.built.clone().expect("built"), e.picks_of(Sel::Annotation(id)));
            let t = b.geometry.texts.iter().find(|t| picks.contains(&t.pick)).expect("its text");
            let q = noshape_model::drawing::font::text_box(t);
            [q.iter().map(|p| p[0]).sum::<f64>() / 4.0, q.iter().map(|p| p[1]).sum::<f64>() / 4.0]
        })
    };
    let a = text_mid(cx, dims[0]);
    let other_pos = cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().find(|x| x.id == dims[1]).map(|x| x.position)).expect("the other");
    let p = at_window(cx, &editor, a);
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_mouse_move(p, None, Modifiers::default());
    v.simulate_mouse_down(p, MouseButton::Left, Modifiers::default());
    // Far from everything's x and y first: the ✕ and the others' marks, no line.
    let far = at_window(cx, &editor, [a[0] - 3.0, a[1] + 31.0]);
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_mouse_move(far, Some(MouseButton::Left), Modifiers::default());
    draw(cx, window);
    let tinted = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).overlay.tinted.len());
    cx.update(|cx| {
        let e = editor.read(cx);
        assert_eq!(e.overlay.crosses.len(), 1, "a red ✕ on the dragged text: {:?}", e.overlay.crosses);
    });
    assert!(tinted(cx) >= 3, "the other dimension's + marks");
    // Then its text 2 px off the other dimension's text height: held on it, its line shown.
    let other = text_mid(cx, dims[1]);
    let near = cx.update(|cx| {
        let e = editor.read(cx);
        let g = e.drag_grab.expect("the text's grab, taken on the first move");
        [other[0] + 60.0 - g[0], other[1] + e.tol_mm(2.0) - g[1]]
    });
    let q = at_window(cx, &editor, near);
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_mouse_move(q, Some(MouseButton::Left), Modifiers::default());
    draw(cx, window);
    cx.update(|cx| {
        let e = editor.read(cx);
        assert!(!e.overlay.infer.is_empty(), "the inference line");
        assert!(e.preview.is_some(), "previewed");
    });
    let moved = text_mid(cx, dims[0]);
    assert!((moved[1] - other[1]).abs() < 0.05, "its text held on the other's height: {moved:?} vs {other:?} (positions {other_pos:?})");
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_mouse_up(q, MouseButton::Left, Modifiers::default());
    draw(cx, window);
    cx.update(|cx| {
        let e = editor.read(cx);
        assert!(e.overlay.crosses.is_empty() && e.overlay.infer.is_empty() && e.overlay.tinted.is_empty(), "the release clears the marks");
    });
}

/// Live drw-drag-feel-1122 V: while a view is dragged its dimensions are drawn orange with it; after Esc they aren't.
#[gpui::test]
fn a_dragged_views_dimensions_are_orange_with_it(cx: &mut TestAppContext) {
    use noshape_render::scene::state;
    use noshape_scene::drawing_tools::Drag;
    SUGGESTED.set(true);
    DIMENSIONED.set(true);
    let (window, editor) = drawing(cx, "view-drag-dims");
    DIMENSIONED.set(false);
    real_sheet(cx, window, &editor);
    let lit = |cancelled: bool, cx: &mut TestAppContext| {
        cx.update(|cx| {
            editor.update(cx, |e, _| {
                let (id, view) = e.current_sheet().annotations.iter().find_map(|a| a.kind.view().filter(|_| a.kind.is_dimension()).map(|v| (a.id, v))).expect("a view's dimension");
                e.selection = vec![Sel::View(view)];
                e.hover = None;
                e.drag = Drag::MoveViews { start: [0.0, 0.0], views: vec![view], fresh: false };
                e.preview = Some(e.drawing.clone());
                e.view_drag_cancelled = cancelled;
                let picks = e.picks_of(Sel::Annotation(id));
                let scene = e.build_scene();
                e.drag = Drag::None;
                e.preview = None;
                e.view_drag_cancelled = false;
                !picks.is_empty() && picks.iter().all(|p| scene.states.get(*p as usize).is_some_and(|s| s & state::SELECTED != 0))
            })
        })
    };
    assert!(lit(false, cx), "dragged: its dimension orange");
    assert!(!lit(true, cx), "after Esc: not");
}

/// Live workflows-1123 08 s15-20, 09 s10-11: a selected detail view's label ("DETAIL A SCALE …") stays black under its
/// orange frame; its geometry is drawn selected.
#[gpui::test]
fn a_selected_views_label_stays_black(cx: &mut TestAppContext) {
    use noshape_model::drawing::build::PickTarget;
    use noshape_render::scene::state;
    SUGGESTED.set(true);
    SETUP.set(Some(|ctx, dw| {
        let g = call(ctx, "drawing_get", json!({ "drawing": dw }));
        let front = g["views"].as_array().and_then(|v| v.iter().find(|v| v["orientation"] == "front").cloned()).expect("Front");
        call(ctx, "drawing_detail_view", json!({ "drawing": dw, "parent": front["id"], "center": [0, 0], "radius": 8, "position": [300, 200] }));
    }));
    let (window, editor) = drawing(cx, "feel-selected-view-label");
    draw(cx, window);
    let (label, rest) = cx.update(|cx| {
        editor.update(cx, |e, _| {
            let detail = e.current_sheet().views.iter().find(|v| matches!(v.kind, noshape_model::drawing::ViewKind::Detail { .. })).map(|v| v.id).expect("the detail");
            e.selection = vec![Sel::View(detail)];
            e.hover = None;
            let b = e.built.clone().expect("built");
            let scene = e.build_scene();
            let lit = |p: u32| scene.states.get(p as usize).is_some_and(|s| s & state::SELECTED != 0);
            let picks = e.picks_of(Sel::View(detail));
            let (labels, others): (Vec<u32>, Vec<u32>) = picks.into_iter().partition(|p| matches!(b.picks.get(*p as usize), Some(PickTarget::ViewLabel(_))));
            assert!(!labels.is_empty(), "the detail has a label");
            (labels.iter().any(|p| lit(*p)), others.iter().any(|p| lit(*p)))
        })
    });
    assert_eq!((label, rest), (false, true), "the label black, the view selected");
    // Selected by its body: its circle and leader in the parent light blue, no grips (live asbv-14/15, qa workflows-1123
    // 09 s21); picked by the circle: the grips, not blue (asbv-8).
    let marks = |cx: &mut TestAppContext| cx.update(|cx| {
        let e = editor.read(cx);
        let mut o = crate::drawing_scene::Overlay::default();
        e.detail_circle_overlay(&mut o);
        (e.detail_marks_lit().len(), o.dots.len())
    });
    assert_eq!(marks(cx), (1, 0), "selected by its body: blue, no grips");
    cx.update(|cx| editor.update(cx, |e, _| {
        let detail = e.current_sheet().views.iter().find(|v| matches!(v.kind, noshape_model::drawing::ViewKind::Detail { .. })).map(|v| v.id);
        e.selection = detail.map(Sel::DetailCircle).into_iter().collect();
    }));
    assert_eq!(marks(cx), (0, 2), "picked by its circle: its grips");
}

/// Live hm1225-drw-detail3 (two takes alike): a detail's circle pressed on its rim and dragged moves nothing and ends up
/// selected; live asbv-10: with the circle selected its centre grip moves it.
#[gpui::test]
fn a_detail_circle_is_moved_by_its_centre_grip_only(cx: &mut TestAppContext) {
    use noshape_model::drawing::ViewKind;
    SUGGESTED.set(true);
    SETUP.set(Some(|ctx, dw| {
        let g = call(ctx, "drawing_get", json!({ "drawing": dw }));
        let front = g["views"].as_array().and_then(|v| v.iter().find(|v| v["orientation"] == "front").cloned()).expect("Front");
        call(ctx, "drawing_detail_view", json!({ "drawing": dw, "parent": front["id"], "center": front["position"], "radius": 8, "position": [300, 200] }));
    }));
    let (window, editor) = drawing(cx, "feel-detail-circle-drag");
    draw(cx, window);
    let circle = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = editor.read(cx).current_sheet().views.iter().find(|v| matches!(v.kind, ViewKind::Detail { .. })).cloned().expect("the detail");
        let ViewKind::Detail { center, radius, .. } = v.kind else { unreachable!() };
        (v.id, center, radius)
    });
    let before = circle(cx);
    let (c, r) = cx.update(|cx| editor.read(cx).detail_grip(before.0).map(|(c, r, _)| (c, r))).expect("the circle drawn");
    // Not selected yet, its centre holds the parent: nothing moves (live hm1225-drw-detail3 s95-100).
    let places = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).current_sheet().views.iter().map(|v| (v.id, v.position)).collect::<Vec<_>>());
    let stood = places(cx);
    drag_sheet(cx, window, &editor, c, [c[0] + 5.0, c[1] + 5.0], |_| {});
    assert_eq!((circle(cx), places(cx)), (before, stood), "pressed at its centre, not selected: nothing moves");
    assert_eq!(cx.update(|cx| editor.read(cx).selection.clone()), vec![], "and nothing is selected");
    let h = r * std::f64::consts::FRAC_1_SQRT_2;
    let rim = [c[0] - h, c[1] + h];
    lit_at(cx, window, &editor, rim);
    assert_eq!(cx.update(|cx| { let e = editor.read(cx); e.detail_circle_of(e.hover) }), Some(before.0), "the rim is lit");
    // While held nothing is lit; the release selects the circle, its view framed light blue beside it (live
    // hm1225-drw-detail3 s61, s79, hm1225-drw-detaillink, two takes alike).
    let shown = |cx: &mut TestAppContext| cx.update(|cx| {
        let e = editor.read(cx);
        (e.selection.clone(), e.view_frames(), e.hover.is_some())
    });
    let related = crate::drawing_view::sheet_marks().related.hex();
    let chosen = crate::drawing_view::sheet_marks().selected.hex();
    let linked = vec![(before.0, related)];
    assert_eq!(cx.update(|cx| editor.read(cx).view_frames()), linked, "the circle hovered: its view framed light blue");
    let away = [rim[0] - 12.0, rim[1] + 7.0];
    drag_sheet(cx, window, &editor, rim, away, |cx| assert_eq!(shown(cx), (vec![], vec![], false), "held: nothing lit"));
    lit_at(cx, window, &editor, [5.0, 5.0]);
    assert_eq!(circle(cx), before, "dragged by its rim: nothing moves");
    let circled = vec![Sel::DetailCircle(before.0)];
    assert_eq!(shown(cx), (circled.clone(), linked.clone(), false), "the circle selected");
    // A click does the same; with the view selected before, both are.
    cx.update(|cx| editor.update(cx, |e, _| e.selection.clear()));
    assert_eq!(click_at(cx, window, &editor, rim, Modifiers::default()), circled, "a click on the rim");
    let both = vec![Sel::View(before.0), Sel::DetailCircle(before.0)];
    cx.update(|cx| editor.update(cx, |e, _| e.selection = vec![Sel::View(before.0)]));
    drag_sheet(cx, window, &editor, rim, away, |cx| assert_eq!(shown(cx).0, vec![Sel::View(before.0)], "held: the view stays selected"));
    lit_at(cx, window, &editor, [5.0, 5.0]);
    assert_eq!(shown(cx), (both, vec![(before.0, chosen)], false), "the view and its circle");
    // The circle's Delete is its view's, one undo step.
    cx.update(|cx| editor.update(cx, |e, cx| {
        e.selection = circled.clone();
        e.delete_selection(cx);
        assert!(e.current_sheet().view(before.0).is_none(), "the detail view goes with its circle");
        e.doc.update(cx, |d, cx| d.undo(cx));
    }));
    draw(cx, window);
    assert_eq!(circle(cx), before, "one undo brings it back");
    cx.update(|cx| editor.update(cx, |e, _| e.selection = circled.clone()));
    drag_sheet(cx, window, &editor, c, [c[0] + 5.0, c[1]], |_| {});
    let after = circle(cx);
    assert!(after.1[0] > before.1[0] && after.2 == before.2, "dragged by its centre grip it moves: {before:?} -> {after:?}");
}

/// Live workflows-1123 09 s6: the Detail view tool lights the edge under the pointer until the centre is placed; then
/// nothing under it lights or snaps while the radius is set.
#[gpui::test]
fn after_the_detail_centre_nothing_under_the_pointer_lights(cx: &mut TestAppContext) {
    use noshape_model::drawing::build::PickTarget;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-detail-centre-unlit");
    draw(cx, window);
    let (view, on_edge) = cx.update(|cx| {
        let e = editor.read(cx);
        let b = e.built.as_ref().expect("built");
        b.geometry.lines.iter().find_map(|l| match b.picks.get(l.pick as usize) {
            Some(PickTarget::Edge { view, .. }) if l.points.len() >= 2 => Some((*view, l.points[0])),
            _ => None,
        }).expect("an edge")
    });
    let off = [on_edge[0] + 40.0, on_edge[1] + 40.0];
    cx.update(|cx| editor.update(cx, |e, _| e.tool = Tool::Detail { parent: Some(view), center: None, radius: None }));
    lit_at(cx, window, &editor, on_edge);
    assert!(cx.update(|cx| editor.read(cx).hover_snap.is_some()), "before the centre: the edge snaps");
    lit_at(cx, window, &editor, off);
    cx.update(|cx| editor.update(cx, |e, _| e.tool = Tool::Detail { parent: Some(view), center: Some(on_edge), radius: None }));
    assert_eq!(lit_at(cx, window, &editor, on_edge), None, "after it: nothing lit");
    assert!(cx.update(|cx| editor.read(cx).hover_snap.is_none()), "no snap disc");
}

/// Qa workflows-1123 10 s12: Table properties ✓ leaves nothing selected; ✕ keeps the table selected.
#[gpui::test]
fn table_properties_ok_clears_the_selection(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-table-props-ok");
    real_sheet(cx, window, &editor);
    let id = cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let id = e.current_sheet().tables.iter().map(|t| t.id).max().unwrap_or(0) + 1;
            let view = e.current_sheet().views[0].id;
            let kind = noshape_model::drawing::TableKind::Bom { view, structured: false, top_level: false, bottom_to_top: false, overrides: Vec::new(), default_template: true, source: None, config: None };
            e.edit_sheet("BOM table", cx, |s| s.tables.push(noshape_model::drawing::Table::new(id, kind, [60.0, 200.0])));
            id
        })
    });
    draw(cx, window);
    let close = |cx: &mut TestAppContext, ok: bool| cx.update(|cx| editor.update(cx, |e, cx| {
        e.selection = vec![Sel::Table(id)];
        e.open_table_props_corner(id, cx);
        e.close_table_props(ok, cx);
        e.selection.clone()
    }));
    assert_eq!(close(cx, false), vec![Sel::Table(id)], "✕: still selected");
    assert!(close(cx, true).is_empty(), "✓: nothing selected");
}

/// Qa workflows-1123 11 s13: a projected view moved to another sheet is apart from its parent (View properties: Suppress
/// alignment ticked and greyed, its rotation editable); one on its parent's sheet is not.
#[gpui::test]
fn a_view_moved_off_its_parents_sheet_is_apart_from_it(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-moved-view-apart");
    real_sheet(cx, window, &editor);
    let child = cx.update(|cx| {
        let e = editor.read(cx);
        e.current_sheet().views.iter().find(|v| matches!(v.kind, noshape_model::drawing::ViewKind::Projected { .. })).map(|v| v.id).expect("a projected view")
    });
    assert!(!cx.update(|cx| editor.read(cx).apart_from_parent(child)), "on its parent's sheet: aligned");
    // (The moved view is a new one, selected on the new sheet.)
    let moved = cx.update(|cx| editor.update(cx, |e, cx| {
        e.selection = vec![Sel::View(child)];
        e.move_selected_views(child, None, cx);
        e.selection.iter().find_map(|s| s.as_view())
    }));
    let moved = moved.expect("moved and selected");
    assert!(cx.update(|cx| editor.read(cx).apart_from_parent(moved)), "on another sheet: apart");
    // Its View orientation is a dropdown on its own orientation; another one makes it a base view.
    let shown = cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
        e.open_view_props(moved, w, cx);
        e.view_props.as_ref().and_then(|p| p.orientation)
    })).unwrap();
    let shown = shown.expect("an orientation choice");
    use noshape_model::drawing::ViewOrientation;
    let other = if shown == ViewOrientation::Front { ViewOrientation::Top } else { ViewOrientation::Front };
    let kind = cx.update(|cx| editor.update(cx, |e, cx| {
        if let Some(p) = e.view_props.as_mut() {
            p.orientation = Some(other);
        }
        e.apply_view_props(cx);
        e.current_sheet().view(moved).map(|v| v.kind.clone())
    }));
    assert!(matches!(kind, Some(noshape_model::drawing::ViewKind::Base { orientation, .. }) if orientation == other), "{kind:?}");
}

/// Live vp136: a projected view's View properties has a View orientation dropdown (another pick turns its base, the
/// family following, the view still projected); Name accepts another view's name; Rotation angle is a field that
/// takes no typing on a view with children.
#[gpui::test]
fn view_properties_orientation_name_and_rotation_as_live(cx: &mut TestAppContext) {
    use noshape_model::drawing::{ViewKind, ViewOrientation};
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-vp136");
    real_sheet(cx, window, &editor);
    let (base, child) = cx.update(|cx| {
        let s = editor.read(cx).current_sheet();
        let base = s.views.iter().find(|v| matches!(v.kind, ViewKind::Base { .. })).map(|v| v.id).expect("a base view");
        let child = s.views.iter().find(|v| matches!(v.kind, ViewKind::Projected { .. }) && noshape_model::drawing::views::standard_orientation(&editor.read(cx).drawing, s, v.id).is_some()).map(|v| v.id).expect("a projected view");
        (base, child)
    });
    let shown = cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
        e.open_view_props(child, w, cx);
        e.view_props.as_ref().and_then(|p| p.orientation)
    })).unwrap();
    let shown = shown.expect("a projected view's orientation is a choice");
    let other = if shown == ViewOrientation::Top { ViewOrientation::Bottom } else { ViewOrientation::Top };
    let base_name = cx.update(|cx| editor.read(cx).ui_view_name(base));
    let after = cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
        if let Some(p) = e.view_props.as_mut() {
            p.orientation = Some(other);
            p.name.update(cx, |s, cx| s.set_value(base_name.clone(), w, cx));
        }
        e.apply_view_props(cx);
        let s = e.current_sheet();
        (s.view(child).map(|v| matches!(v.kind, ViewKind::Projected { .. })), noshape_model::drawing::views::standard_orientation(&e.drawing, s, child))
    })).unwrap();
    assert_eq!(after, (Some(true), Some(other)), "still projected, showing {other:?}");
    let name = cx.update(|cx| editor.read(cx).ui_view_name(child));
    assert_eq!(name, base_name, "the base's name taken by its child");
    // The base, with children: typed 30 in Rotation angle, the field still reads its angle and OK keeps it.
    let rot = cx.update(|cx| editor.read(cx).current_sheet().view(base).map(|v| v.rotation));
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_view_props(base, w, cx))).unwrap();
    let field = cx.update(|cx| editor.read(cx).view_props.as_ref().map(|p| p.rotation.clone())).expect("open");
    let before = cx.update(|cx| field.read(cx).value().to_string());
    draw(cx, window);
    cx.update_window(window, |_, w, cx| w.focus(&field.focus_handle(cx), cx)).unwrap();
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_keystrokes("secondary-a");
    v.simulate_input("30");
    cx.run_until_parked();
    assert_eq!(cx.update(|cx| field.read(cx).value().to_string()), before, "the field takes no typing");
    cx.update(|cx| editor.update(cx, |e, cx| e.apply_view_props(cx)));
    assert_eq!(cx.update(|cx| editor.read(cx).current_sheet().view(base).map(|v| v.rotation)), rot);
}

/// NOTE A beside the view corner nearest the sheet's lower left, its leader on the corner.
fn note_led_to_a_corner(ctx: &mut Ctx, dw: &str) {
    let g = call(ctx, "drawing_get", json!({ "drawing": dw }));
    let num = |v: &Value| v.as_f64().unwrap_or(0.0);
    let mut corner = [f64::MAX, f64::MAX];
    for v in g["views"].as_array().cloned().unwrap_or_default() {
        for e in v["edges"].as_array().cloned().unwrap_or_default().iter().filter(|e| e["type"] == "line") {
            for k in ["a", "b"] {
                let p = [num(&e[k][0]), num(&e[k][1])];
                if p[0] + p[1] < corner[0] + corner[1] {
                    corner = p;
                }
            }
        }
    }
    let at = [(corner[0] - 40.0).max(25.0), (corner[1] - 40.0).max(25.0)];
    call(ctx, "drawing_note", json!({ "drawing": dw, "text": "NOTE A", "position": at, "leader": corner }));
}

/// Live hm1224-drw-leaderdrag (s41-44): a note's leader held by its middle moves nothing and nothing is lit; the release
/// selects the leader. The note's text moves the note.
#[gpui::test]
fn a_leader_dragged_by_its_line_moves_nothing_and_is_selected(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    SETUP.set(Some(note_led_to_a_corner));
    let (window, editor) = drawing(cx, "feel-leader-line-drag");
    real_sheet(cx, window, &editor);
    let note = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().find(|a| matches!(a.kind, noshape_model::drawing::AnnotationKind::Note { .. })).cloned()).expect("the note");
    let before = note(cx);
    let (leader, middle) = cx.update(|cx| {
        let (leader, path) = editor.read(cx).leader_paths_of(&before).into_iter().next().expect("its leader");
        let n = path.points.len();
        (leader, [(path.points[n - 2][0] + path.points[n - 1][0]) * 0.5, (path.points[n - 2][1] + path.points[n - 1][1]) * 0.5])
    });
    assert_eq!(lit_at(cx, window, &editor, middle), Some(Sel::Annotation(before.id)), "the leader hovered");
    let p = at_window(cx, &editor, middle);
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_mouse_move(p, None, Modifiers::default());
    v.simulate_mouse_down(p, MouseButton::Left, Modifiers::default());
    v.simulate_mouse_move(p + Point::new(px(20.), px(20.)), Some(MouseButton::Left), Modifiers::default());
    v.simulate_mouse_move(p + Point::new(px(40.), px(40.)), Some(MouseButton::Left), Modifiers::default());
    draw(cx, window);
    let held = cx.update(|cx| { let e = editor.read(cx); (e.preview.is_some(), e.hover, e.selection.clone()) });
    assert_eq!(held, (false, None, Vec::new()), "nothing moves, nothing lit");
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_mouse_up(p + Point::new(px(40.), px(40.)), MouseButton::Left, Modifiers::default());
    draw(cx, window);
    let after = cx.update(|cx| { let e = editor.read(cx); (e.selection.clone(), e.leader_sel) });
    assert_eq!(after, (vec![Sel::Annotation(before.id)], Some((before.id, leader))), "the release selects the leader");
    assert_eq!(note(cx), before);
}

/// Live hm1224-drw-leaderdrag2 (s39-44): the end of a leader whose note isn't selected follows the pointer, the leader
/// orange and its note's text plain; the release leaves the end there and nothing selected.
#[gpui::test]
fn the_end_of_an_unselected_notes_leader_is_dragged(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    SETUP.set(Some(note_led_to_a_corner));
    let (window, editor) = drawing(cx, "feel-leader-end-unselected");
    real_sheet(cx, window, &editor);
    let note = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().find(|a| matches!(a.kind, noshape_model::drawing::AnnotationKind::Note { .. })).cloned().expect("the note"));
    let path = |cx: &mut TestAppContext, a: &noshape_model::drawing::Annotation| cx.update(|cx| editor.read(cx).leader_paths_of(a).into_iter().next().expect("its leader").1.points);
    let before = note(cx);
    let points = path(cx, &before);
    let (end, knee) = (points[points.len() - 1], points[points.len() - 2]);
    // As live: just short of the tip, on the leader.
    let press = [end[0] + (knee[0] - end[0]) * 0.02, end[1] + (knee[1] - end[1]) * 0.02];
    assert_eq!(lit_at(cx, window, &editor, press), Some(Sel::Annotation(before.id)), "the leader hovered");
    let p = at_window(cx, &editor, press);
    let to = p + Point::new(px(-30.), px(30.));
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_mouse_move(p, None, Modifiers::default());
    v.simulate_mouse_down(p, MouseButton::Left, Modifiers::default());
    v.simulate_mouse_move(p + Point::new(px(-15.), px(15.)), Some(MouseButton::Left), Modifiers::default());
    v.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::default());
    draw(cx, window);
    let (held, boxes, orange) = cx.update(|cx| {
        let e = editor.read(cx);
        let scene = e.build_scene();
        let of = |layer: i32| scene.instances.iter().filter(|i| i.layer == layer).count();
        (matches!(e.drag, noshape_scene::drawing_tools::Drag::LeaderEnd { .. }) && e.selection.is_empty(), of(-4), e.held_leader())
    });
    assert!(held, "the press on the leader's end drags it, nothing selected");
    assert_eq!((boxes, orange), (0, Some(before.id)), "the leader orange, no box behind the note's text");
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
    draw(cx, window);
    let after = note(cx);
    let (tip, at) = (path(cx, &after).last().copied().expect("its end"), cx.update(|cx| editor.read(cx).cursor));
    assert!((tip[0] - at[0]).hypot(tip[1] - at[1]) < 1e-6 && (tip[0] - end[0]).hypot(tip[1] - end[1]) > 1.0, "the end is where it was dropped: {tip:?}, pointer {at:?}, was {end:?}");
    assert_eq!(after.position, before.position, "the note's text stays");
    assert_eq!(cx.update(|cx| editor.read(cx).selection.clone()), Vec::new(), "nothing selected");
}

/// Live hm1224-drw-leaderdrag2 (s51-58): a leader pressed on its level landing, beside the note's text, moves its bend
/// sideways at the text's height; the note and the tip stay, and the release leaves nothing selected.
#[gpui::test]
fn a_leader_dragged_by_its_landing_moves_the_bend_sideways(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    SETUP.set(Some(note_led_to_a_corner));
    let (window, editor) = drawing(cx, "feel-leader-landing-drag");
    real_sheet(cx, window, &editor);
    let note = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().find(|a| matches!(a.kind, noshape_model::drawing::AnnotationKind::Note { .. })).cloned().expect("the note"));
    let path = |cx: &mut TestAppContext, a: &noshape_model::drawing::Annotation| cx.update(|cx| editor.read(cx).leader_paths_of(a).into_iter().next().expect("its leader").1.points);
    let drag = |cx: &mut TestAppContext, from: [f64; 2], by: f32| {
        let p = at_window(cx, &editor, from);
        let mut v = VisualTestContext::from_window(window, cx);
        v.simulate_mouse_move(p, None, Modifiers::default());
        v.simulate_mouse_down(p, MouseButton::Left, Modifiers::default());
        for k in [0.5, 1.0] {
            v.simulate_mouse_move(p + Point::new(px(by * k), px(12. * k)), Some(MouseButton::Left), Modifiers::default());
        }
        v.simulate_mouse_up(p + Point::new(px(by), px(12.)), MouseButton::Left, Modifiers::default());
        draw(cx, window);
    };
    let before = note(cx);
    let points = path(cx, &before);
    // The bend first, by itself, so that the landing is long enough to press it away from the bend.
    let out = if points[1][0] >= points[0][0] { 60. } else { -60. };
    drag(cx, points[1], out);
    let long = note(cx);
    let points = path(cx, &long);
    let press = [points[0][0] + (points[1][0] - points[0][0]) * 0.3, points[0][1]];
    assert!(!cx.update(|cx| matches!(editor.read(cx).leader_hit(press), Some(crate::drawing_leaders::LeaderHit::Bend { .. }))), "pressed off the bend");
    drag(cx, press, out * 0.5);
    let after = note(cx);
    let moved = path(cx, &after);
    let step = cx.update(|cx| editor.read(cx).tol_mm(30.));
    assert!(((moved[1][0] - points[1][0]).abs() - step).abs() < step * 0.05 && (moved[1][1] - points[1][1]).abs() < 1e-9, "the bend by 30 px sideways: {points:?} to {moved:?}");
    assert_eq!((after.position, moved.last()), (before.position, points.last()), "the note and the tip stay");
    assert_eq!(cx.update(|cx| { let e = editor.read(cx); (e.selection.clone(), e.leader_sel) }), (Vec::new(), None), "nothing selected");
}

/// Live "asb dimension text position" (3): the palette's Reset text position puts a dragged value back in the middle;
/// on a radius or diameter it is greyed and moves nothing.
#[gpui::test]
fn reset_text_position_centres_a_dragged_value(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    SETUP.set(Some(|ctx, dw| {
        let g = call(ctx, "drawing_get", json!({ "drawing": dw }));
        let num = |v: &Value| v.as_f64().expect("a number");
        let edge = |i: usize, kind: &str| g["views"][i]["edges"].as_array().and_then(|e| e.iter().find(|e| e["type"] == kind)).cloned();
        let line = edge(0, "line").expect("a line on the first view");
        let mid = [(num(&line["a"][0]) + num(&line["b"][0])) / 2.0, (num(&line["a"][1]) + num(&line["b"][1])) / 2.0];
        let along = (num(&line["a"][0]) - num(&line["b"][0])).abs() > (num(&line["a"][1]) - num(&line["b"][1])).abs();
        let place = if along { [mid[0], mid[1] + 20.0] } else { [mid[0] + 20.0, mid[1]] };
        call(ctx, "drawing_dimension", json!({ "drawing": dw, "picks": [mid], "place": place }));
        let circle = (0..3).find_map(|i| edge(i, "circle")).expect("the hole in a view");
        let (c, r) = ([num(&circle["center"][0]), num(&circle["center"][1])], num(&circle["radius"]));
        call(ctx, "drawing_dimension", json!({ "drawing": dw, "picks": [[c[0] + r, c[1]]], "kind": "diameter", "place": [c[0] + r + 20.0, c[1] + 5.0] }));
    }));
    HOLED.set(true);
    let (window, editor) = drawing(cx, "feel-reset-text");
    HOLED.set(false);
    real_sheet(cx, window, &editor);
    let dims = cx.update(|cx| editor.read(cx).current_sheet().annotations.clone());
    let linear = dims.iter().find(|a| matches!(a.kind, noshape_model::drawing::AnnotationKind::LinearDimension { .. })).expect("the linear dimension").id;
    let diameter = dims.iter().find(|a| matches!(a.kind, noshape_model::drawing::AnnotationKind::RadialDimension { .. })).expect("the diameter").clone();
    let of = |cx: &mut TestAppContext, id: u64| cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().find(|a| a.id == id).cloned()).expect("the dimension");
    let reset = |cx: &mut TestAppContext, id: u64| {
        cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_dim_palette(id, w, cx))).unwrap();
        draw(cx, window);
        let mut v = VisualTestContext::from_window(window, cx);
        let b = v.debug_bounds("dp-reset").expect("Reset text position");
        v.simulate_click(b.center(), Modifiers::default());
        draw(cx, window);
        cx.update(|cx| editor.update(cx, |e, cx| e.close_palette(cx)));
        draw(cx, window);
    };
    cx.update(|cx| {
        editor.update(cx, |e, cx| {
            e.edit_sheet("Move annotation", cx, |s| {
                if let Some(a) = s.annotations.iter_mut().find(|a| a.id == linear) {
                    a.text_along = Some(7.0);
                }
            })
        })
    });
    draw(cx, window);
    reset(cx, linear);
    assert_eq!(of(cx, linear).text_along, None, "the value back in the middle");
    reset(cx, diameter.id);
    assert_eq!(of(cx, diameter.id), diameter, "a diameter: greyed, nothing moved");
}

/// Live hm1226-drw-notesel, -notesel3, -balloonsel: a note, with a leader or without, a balloon or a geometric tolerance
/// pulled by its text while unselected isn't selected afterwards; selected before, it stays so.
#[gpui::test]
fn a_text_dragged_unselected_stays_unselected(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    SETUP.set(Some(|ctx, dw| {
        note_led_to_a_corner(ctx, dw);
        let g = call(ctx, "drawing_get", json!({ "drawing": dw }));
        let edges = g["views"][1]["edges"].as_array().cloned().unwrap_or_default();
        let a = &edges.iter().find(|e| e["type"] == "line").expect("a view edge")["a"];
        let (x, y) = (a[0].as_f64().expect("x"), a[1].as_f64().expect("y"));
        call(ctx, "drawing_callout", json!({ "drawing": dw, "anchor": [x, y], "position": [x + 40.0, y + 30.0], "text": "1" }));
        call(ctx, "drawing_note", json!({ "drawing": dw, "text": "BARE", "position": [30, 40] }));
        call(ctx, "drawing_gdt", json!({ "drawing": dw, "position": [240, 120], "rows": [{ "symbol": "position", "tolerance": "0.1" }] }));
    }));
    let (window, editor) = drawing(cx, "feel-text-drag");
    real_sheet(cx, window, &editor);
    let ids: Vec<u64> = cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().map(|a| a.id).collect());
    assert_eq!(ids.len(), 4, "two notes, the balloon and the tolerance");
    for id in ids {
        let text = |cx: &mut TestAppContext| {
            cx.update(|cx| {
                let e = editor.read(cx);
                let picks = e.picks_of(Sel::Annotation(id));
                noshape_model::drawing::font::text_middle(e.built.as_ref().expect("built").geometry.texts.iter().find(|t| picks.contains(&t.pick)).expect("its text"))
            })
        };
        for before in [Vec::new(), vec![Sel::Annotation(id)]] {
            cx.update(|cx| editor.update(cx, |e, _| e.selection.clone_from(&before)));
            draw(cx, window);
            let at = text(cx);
            drag_sheet(cx, window, &editor, at, [at[0] + 8.0, at[1] + 6.0], |_| {});
            let now = text(cx);
            // (Near enough: a text on its own also lines up with what's beside it.)
            assert!((now[0] - at[0] - 8.0).abs() < 2.0 && (now[1] - at[1] - 6.0).abs() < 2.0, "{id} moved: {at:?} to {now:?}");
            assert_eq!(cx.update(|cx| editor.read(cx).selection.clone()), before, "{id}: selected as before the drag");
        }
    }
}

/// Live drw-drag-feel-1122 N and L: a hovered note with a leader keeps its text plain (no tan box); its leader's end
/// dragged over another view edge lights that edge orange (no view frame, the old edge not lit blue), and released on
/// the empty sheet leaves the note selected.
#[gpui::test]
fn a_dragged_leader_end_lights_the_edge_it_lands_on(cx: &mut TestAppContext) {
    use noshape_model::drawing::build::PickTarget;
    SUGGESTED.set(true);
    SETUP.set(Some(note_led_to_a_corner));
    let (window, editor) = drawing(cx, "feel-leader-end-drag");
    real_sheet(cx, window, &editor);
    let (id, text, end, target) = cx.update(|cx| {
        let e = editor.read(cx);
        let a = e.current_sheet().annotations.iter().find(|a| matches!(a.kind, noshape_model::drawing::AnnotationKind::Note { .. })).expect("the note");
        let (b, picks) = (e.built.clone().expect("built"), e.picks_of(Sel::Annotation(a.id)));
        let t = b.geometry.texts.iter().find(|t| picks.contains(&t.pick)).expect("its text");
        let q = noshape_model::drawing::font::text_box(t);
        let text = [q.iter().map(|p| p[0]).sum::<f64>() / 4.0, q.iter().map(|p| p[1]).sum::<f64>() / 4.0];
        let (_, path) = e.leader_paths_of(a).into_iter().next().expect("its leader");
        let end = *path.points.last().expect("the leader's end");
        // The middle of the view edge farthest from the leader's end.
        let mid = |l: &noshape_model::drawing::sheet::Polyline2| [(l.points[0][0] + l.points[1][0]) * 0.5, (l.points[0][1] + l.points[1][1]) * 0.5];
        let edge = b.geometry.lines.iter().filter(|l| l.points.len() == 2 && matches!(b.picks.get(l.pick as usize), Some(PickTarget::Edge { .. })) && (l.points[0][0] - l.points[1][0]).hypot(l.points[0][1] - l.points[1][1]) > 10.0);
        let target = edge.map(mid).max_by(|p, q| (p[0] - end[0]).hypot(p[1] - end[1]).total_cmp(&(q[0] - end[0]).hypot(q[1] - end[1]))).expect("a view edge");
        (a.id, text, end, target)
    });
    // N: the hovered note's text has no tan box behind it.
    assert_eq!(lit_at(cx, window, &editor, text), Some(Sel::Annotation(id)), "the text lights its note");
    let tan_box = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).build_scene().instances.iter().any(|i| i.layer == -4 && i.color == crate::theme::lin(crate::drawing_view::sheet_marks().hover.hex())));
    assert!(!tan_box(cx), "a hovered note with a leader: no tan box behind its text");
    assert_eq!(click_at(cx, window, &editor, text, Modifiers::default()), vec![Sel::Annotation(id)], "a click selects it");
    // L: its leader's end dragged onto another edge.
    let (p, q) = (at_window(cx, &editor, end), at_window(cx, &editor, target));
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_mouse_move(p, None, Modifiers::default());
    v.simulate_mouse_down(p, MouseButton::Left, Modifiers::default());
    v.simulate_mouse_move(p + Point::new(px(20.), px(20.)), Some(MouseButton::Left), Modifiers::default());
    v.simulate_mouse_move(q, Some(MouseButton::Left), Modifiers::default());
    draw(cx, window);
    let (dragging, lit, orange, frames) = cx.update(|cx| {
        let e = editor.read(cx);
        let scene = e.build_scene();
        let lit = e.hover.and_then(|h| e.sel_of_pick(h));
        let orange = e.hover.is_some_and(|h| scene.states.get(h as usize).is_some_and(|s| s & noshape_render::state::SELECTED != 0));
        (matches!(e.drag, noshape_scene::drawing_tools::Drag::LeaderEnd { .. }), lit, orange, e.view_frames())
    });
    assert!(dragging, "the press on the leader's end drags it");
    assert!(matches!(lit, Some(Sel::Edge(..))), "the edge under the pointer is the target: {lit:?}");
    assert!(orange, "the target edge lit orange");
    assert!(frames.is_empty(), "no view frame while dragging: {frames:?}");
    // (The leader's own line may cross another view on its way: that view is named too, live's isn't known.)
    let Some(Sel::Edge(over, _)) = lit else { unreachable!() };
    let edges_read = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let e = editor.read(cx);
            let view = e.ui_view_name(over);
            e.ui_drawing_state(cx)["selection"].as_array().map_or(0, |a| a.iter().filter(|x| x["kind"] == "EDGE" && x["owner"] == view.as_str()).count())
        })
    };
    assert_eq!(edges_read(cx), 1, "the state names the lit edge's view once (live2 hm1225-drw-balloondrag s54)");
    // Released on the empty sheet: the note stays selected.
    let free = at_window(cx, &editor, [text[0], text[1] + 12.0]);
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_mouse_move(free, Some(MouseButton::Left), Modifiers::default());
    draw(cx, window);
    assert_eq!(cx.update(|cx| editor.read(cx).hover), None, "over the empty sheet nothing lit");
    assert_eq!(edges_read(cx), 0, "over the empty sheet the state names none");
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_mouse_up(free, MouseButton::Left, Modifiers::default());
    draw(cx, window);
    assert_eq!(cx.update(|cx| editor.read(cx).selection.clone()), vec![Sel::Annotation(id)], "the note stays selected");
}

/// Live viewprops-scale-enter-1123: Enter in View properties' Scale redraws the view and the views following its scale
/// at once, the field reads "2:1", Scale label ticks itself and the view stays selected; the drawing changes only at
/// ✓. On a detail typed 1:1 Scale label unticks itself, and ✕ undoes the Enter.
#[gpui::test]
fn enter_in_view_properties_scale_previews_until_ok(cx: &mut TestAppContext) {
    use noshape_model::drawing::{ViewKind, sheet::format_scale, views::view_scale};
    SUGGESTED.set(true);
    SETUP.set(Some(|ctx, dw| {
        let g = call(ctx, "drawing_get", json!({ "drawing": dw }));
        let front = g["views"].as_array().and_then(|v| v.iter().find(|v| v["orientation"] == "front").cloned()).expect("Front");
        call(ctx, "drawing_detail_view", json!({ "drawing": dw, "parent": front["id"], "center": [0, 0], "radius": 8, "position": [300, 200] }));
    }));
    let (window, editor) = drawing(cx, "feel-viewprops-scale-enter");
    let (front, children, detail) = cx.update(|cx| {
        let sh = editor.read(cx).current_sheet();
        let detail = sh.views.iter().find(|v| matches!(v.kind, ViewKind::Detail { .. })).map(|v| v.id).expect("the detail");
        let front = sh.parent_of(detail).expect("the detail's parent");
        let children: Vec<_> = sh.views.iter().filter(|v| matches!(v.kind, ViewKind::Projected { .. }) && sh.parent_of(v.id) == Some(front)).map(|v| v.id).collect();
        (front, children, detail)
    });
    assert!(!children.is_empty(), "the Front view has projected children");
    let enter = |cx: &mut TestAppContext, view, text: &str| {
        cx.update_window(window, |_, w, cx| {
            editor.update(cx, |e, cx| {
                e.selection = vec![Sel::View(view)];
                e.open_view_props(view, w, cx);
            })
        })
        .unwrap();
        draw(cx, window);
        let field = cx.update(|cx| editor.read(cx).view_props.as_ref().map(|p| p.scale_state().0)).expect("View properties");
        cx.update_window(window, |_, w, cx| w.focus(&field.focus_handle(cx), cx)).unwrap();
        let mut v = VisualTestContext::from_window(window, cx);
        v.simulate_keystrokes("secondary-a");
        v.simulate_input(text);
        v.simulate_keystrokes("enter");
        draw(cx, window);
        cx.update(|cx| {
            let e = editor.read(cx);
            let (f, label) = e.view_props.as_ref().map(|p| p.scale_state()).expect("the dialog stays open");
            (f.read(cx).value().to_string(), label, e.selection.clone())
        })
    };
    let shown = |cx: &mut TestAppContext, preview: bool, v| cx.update(|cx| {
        let e = editor.read(cx);
        let d = if preview { e.preview.as_ref().expect("Enter's preview") } else { &e.drawing };
        let sh = &d.sheets[e.sheet];
        (view_scale(sh, v), sh.view(v).expect("the view").scale_label_shown())
    });
    // Twice the sheet's scale (the suggested views' sheet scale follows the part), then the sheet's own.
    let sheet = cx.update(|cx| editor.read(cx).current_sheet().scale);
    let (twice, own) = (format_scale(sheet * 2.0), format_scale(sheet));
    let before = shown(cx, false, front).0;
    let notes_before = cx.update(|cx| editor.read(cx).ui_drawing_state(cx)["annotations"].clone());
    assert_eq!(enter(cx, front, &twice), (twice.clone(), true, vec![Sel::View(front)]), "N:N, Scale label ticked, still selected");
    assert!((shown(cx, true, front).0 - sheet * 2.0).abs() < 1e-9, "redrawn at twice the scale at once");
    let at = |x: (f64, bool), scale: f64, label: bool| (x.0 - scale).abs() < 1e-9 && x.1 == label;
    assert!(children.iter().all(|c| at(shown(cx, true, *c), sheet * 2.0, true)), "its projected children follow, labelled");
    assert_eq!(shown(cx, false, front).0, before, "the drawing unchanged until ✓");
    let (states, name) = cx.update(|cx| (editor.read(cx).ui_drawing_state(cx)["views"].clone(), editor.read(cx).ui_view_name(front)));
    let front_scale = states.as_array().and_then(|a| a.iter().find(|v| v["name"] == name.as_str())).map(|v| v["scale"].clone());
    assert_eq!(front_scale, Some(json!(format_scale(before))), "live's recorder reads the data's scale till ✓ (vp136-scale-ratio)");
    let notes = cx.update(|cx| editor.read(cx).ui_drawing_state(cx)["annotations"].clone());
    assert_eq!(notes, notes_before, "nor the preview's scale labels");
    cx.update(|cx| editor.update(cx, |e, cx| e.apply_view_props(cx)));
    draw(cx, window);
    assert!(at(shown(cx, false, front), sheet * 2.0, true), "✓ keeps it");
    assert!(children.iter().all(|c| at(shown(cx, false, *c), sheet * 2.0, true)));
    assert!(cx.update(|cx| editor.read(cx).selection.is_empty() && editor.read(cx).preview.is_none()), "✓ deselects");
    let kept = shown(cx, false, detail);
    assert!(kept.1, "the detail shows its scale");
    assert_eq!(enter(cx, detail, &own), (own.clone(), false, vec![Sel::View(detail)]), "at the sheet's scale Scale label unticks itself");
    assert!(at(shown(cx, true, detail), sheet, false));
    cx.update(|cx| editor.update(cx, |e, cx| {
        e.drop_view_props(cx);
    }));
    draw(cx, window);
    assert!(cx.update(|cx| editor.read(cx).preview.is_none()), "✕ undoes the Enter");
    assert_eq!(shown(cx, false, detail), kept);
}

/// qa DRW-SECTION-DETAIL-VIEW-PROPS-ROWS (live workflows-1123 08 s16, 09 s11): a section's View properties open on
/// Scale with "1:1 (Parent)" selected, Name "Section"; a Connected detail's Name "Detail" with View label clear (only
/// its scale is drawn); neither has a View orientation row.
#[gpui::test]
fn section_and_detail_view_properties_open_as_live(cx: &mut TestAppContext) {
    use noshape_model::drawing::ViewKind;
    use noshape_scene::drawing_tools::view_edit::{props_view_label, props_view_name};
    SUGGESTED.set(true);
    SETUP.set(Some(|ctx, dw| {
        let g = call(ctx, "drawing_get", json!({ "drawing": dw }));
        let num = |v: &Value| v.as_f64().unwrap_or(0.0);
        let front = g["views"].as_array().and_then(|v| v.iter().find(|v| v["orientation"] == "front").cloned()).expect("Front");
        let (lo, hi) = (&front["bounds"]["min"], &front["bounds"]["max"]);
        let c = [(num(&lo[0]) + num(&hi[0])) / 2.0, (num(&lo[1]) + num(&hi[1])) / 2.0];
        call(ctx, "drawing_section_view", json!({ "drawing": dw, "parent": front["id"], "point": c, "position": [num(&hi[0]) + 60.0, c[1]] }));
        call(ctx, "drawing_detail_view", json!({ "drawing": dw, "parent": front["id"], "center": [0, 0], "radius": 8, "position": [300, 200], "style": "connected" }));
    }));
    let (window, editor) = drawing(cx, "feel-section-detail-props");
    let (section, detail) = cx.update(|cx| {
        let e = editor.read(cx);
        let id = |f: &dyn Fn(&ViewKind) -> bool| e.current_sheet().views.iter().find(|v| f(&v.kind)).map(|v| v.id);
        (id(&|k| matches!(k, ViewKind::Section { .. })).expect("the section"), id(&|k| matches!(k, ViewKind::Detail { .. })).expect("the detail"))
    });
    let named = |cx: &mut TestAppContext, v| cx.update(|cx| {
        let e = editor.read(cx);
        let x = e.current_sheet().view(v).expect("the view");
        (props_view_name(&e.drawing, e.current_sheet(), x), props_view_label(x))
    });
    assert_eq!(named(cx, section), ("Section".to_string(), true));
    assert_eq!(named(cx, detail), ("Detail".to_string(), false), "a Connected detail draws no label of its own");
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_view_props(section, w, cx))).unwrap();
    draw(cx, window);
    draw(cx, window);
    let (focused, value, selected, first) = cx
        .update_window(window, |_, w, cx| {
            let e = editor.read(cx);
            let s = e.view_props.as_ref().and_then(|p| p.scale_first()).expect("the dialog opens on Scale");
            let st = s.read(cx);
            (st.focus_handle(cx).is_focused(w), st.value().to_string(), st.selected_value().to_string(), e.first_field.is_focused(w))
        })
        .unwrap();
    assert!(focused && !first, "Scale focused, not the first select");
    assert!(value.ends_with("(Parent)"), "the parent's scale: {value}");
    assert_eq!(selected, value, "its text selected");
    assert!(cx.update(|cx| editor.read(cx).view_props.as_ref().is_some_and(|p| p.sync_breaks)), "Synchronize breaks from parent ticked");
    // Focus elsewhere, then back into Scale (a click): all of it selected again.
    cx.update_window(window, |_, w, cx| {
        let first = editor.read(cx).first_field.clone();
        w.focus(&first, cx);
    })
    .unwrap();
    draw(cx, window);
    cx.update_window(window, |_, w, cx| {
        let s = editor.read(cx).view_props.as_ref().and_then(|p| p.scale_first()).expect("Scale");
        let scale = s.read(cx).focus_handle(cx);
        w.focus(&scale, cx);
    })
    .unwrap();
    draw(cx, window);
    let (value, selected) = cx.update(|cx| {
        let st = editor.read(cx).view_props.as_ref().and_then(|p| p.scale_first()).expect("Scale").read(cx);
        (st.value().to_string(), st.selected_value().to_string())
    });
    assert_eq!(selected, value, "a click in Scale selects all of it");
    let editable = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).view_props.as_ref().is_some_and(|p| editor.read(cx).view_rotation_editable(p)));
    assert!(!editable(cx), "a section is aligned with its parent: no rotation");
    // qa DRW-DETAIL-ROTATION-ANGLE (workflow 09 s11): a detail's Rotation angle is editable.
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.open_view_props(detail, w, cx))).unwrap();
    draw(cx, window);
    assert!(editable(cx), "a detail turns on its own");
}

/// qa DRW-SHEETS-CHEVRON-STATE (workflow 11 s3) / DRW-SHEETS-EMPTY-CHEVRON (s4): Sheet1 keeps its open chevron while
/// its views are listed under it, whichever sheet is active; an empty sheet has none.
#[gpui::test]
fn a_sheet_listing_its_views_keeps_its_chevron_open(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (_window, editor) = drawing(cx, "feel-sheet-chevron");
    let (first, empty) = cx.update(|cx| {
        let d = &editor.read(cx).drawing;
        let mut empty = d.sheets[0].clone();
        empty.views.clear();
        (crate::drawing_extra::sheet_caret(&d.sheets[0]), crate::drawing_extra::sheet_caret(&empty))
    });
    assert_eq!(first, Some(true), "Sheet1 lists its views: open");
    assert_eq!(empty, None, "an empty sheet: no chevron");
}

/// qa DRW-MOVE-TO-SHEET-PREVIEW (workflow 11 s9): picking Sheet2 in Move to sheet shows Sheet2 at once with the view
/// there, selected; the drawing changes only at ✓. ✕ goes back to Sheet1 with the view selected where it was.
#[gpui::test]
fn move_to_sheet_shows_the_picked_sheet_before_ok(cx: &mut TestAppContext) {
    use crate::drawing_move_sheet::MoveTarget;
    use noshape_model::drawing::ViewKind;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-move-sheet-preview");
    let view = cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let mut d = e.drawing.clone();
            d.add_sheet(0);
            e.commit("Add sheet", d, cx);
            let view = e.current_sheet().views.iter().find(|v| matches!(v.kind, ViewKind::Projected { .. })).map(|v| v.id).expect("a projected view");
            e.selection = vec![Sel::View(view)];
            e.open_move_sheet(MoveTarget::View(view), cx);
            view
        })
    });
    draw(cx, window);
    let state = |cx: &mut TestAppContext| cx.update(|cx| {
        let e = editor.read(cx);
        let shown = e.preview.as_ref().is_some_and(|d| d.sheets[1].real_views().count() == 1);
        (e.sheet, e.drawing.sheets[1].real_views().count(), shown, e.selection.len())
    });
    assert_eq!(state(cx), (0, 0, false, 1));
    cx.update(|cx| editor.update(cx, |e, cx| e.pick_move_sheet(1, cx)));
    draw(cx, window);
    assert_eq!(state(cx), (1, 0, true, 1), "Sheet2 shown with the view there, selected; nothing moved yet");
    let moved = cx.update(|cx| editor.read(cx).selection.clone());
    assert_ne!(moved, vec![Sel::View(view)], "the moved view's own id on Sheet2");
    cx.update(|cx| editor.update(cx, |e, cx| {
        e.cancel_move_sheet(cx);
    }));
    draw(cx, window);
    assert_eq!(state(cx), (0, 0, false, 1), "✕: back on Sheet1");
    assert_eq!(cx.update(|cx| editor.read(cx).selection.clone()), vec![Sel::View(view)]);
    // Opened from the menu: its top-left at the item's click (live workflows-1123 11 s7), not the right-click's.
    let item = gpui_kit::point(gpui_kit::px(640.), gpui_kit::px(300.));
    let (at, want) = cx.update(|cx| editor.update(cx, |e, cx| {
        e.menu_at = [10.0, 10.0];
        e.open_move_sheet_at(item, MoveTarget::View(view), cx);
        (e.move_sheet.as_ref().map(|d| d.at), e.local(item))
    }));
    assert_eq!(at, Some(want));
    cx.update(|cx| editor.update(cx, |e, cx| {
        e.pick_move_sheet(1, cx);
        e.accept_move_sheet(cx);
    }));
    draw(cx, window);
    assert_eq!(state(cx), (1, 1, false, 0), "✓ moves it alone, stays on Sheet2 and clears the selection (live workflows-1123 11 s10)");
    cx.update(|cx| {
        let e = editor.read(cx);
        let (one, two) = (&e.drawing.sheets[0], &e.drawing.sheets[1]);
        assert!(one.view(view).is_none(), "the view left Sheet1");
        let moved = two.real_views().next().expect("the moved view");
        let mirror = two.parent_of(moved.id).expect("still linked to its parent");
        let (uid, pid) = mirror.link().expect("its parent stays on Sheet1, linked");
        assert_eq!(uid, one.uid);
        assert!(one.view(pid).is_some_and(|p| !p.id.is_ghost()), "the parent is a real view on Sheet1");
        let ids: Vec<_> = two.views.iter().map(|v| v.id).collect();
        assert_eq!(ids, vec![mirror, moved.id], "Sheet2 holds the moved view and its parent's undrawn mirror only");
    });
}

/// Live workflows-1123 10 s1 (DRW-BOM-DIALOG-INSERT-ROW): the BOM table dialog's Insert is a button that opens
/// "Select a BOM" on the Assemblies (no Part Studios); an assembly picked there is the table's.
#[gpui::test]
fn the_bom_dialogs_insert_opens_select_a_bom(cx: &mut TestAppContext) {
    START.set(Some("pin-block-asm-drawing"));
    let (window, editor) = drawing(cx, "feel-bom-insert");
    cx.update(|cx| {
        editor.update(cx, |e, _| {
            e.tool = Tool::Table { kind: noshape_scene::drawing_tools::TableTool::Bom, view: None, origin: None };
            e.sync_table_dlg();
        })
    });
    draw(cx, window);
    let insert = VisualTestContext::from_window(window, cx).debug_bounds("table-dlg-insert-bom").expect("an Insert button");
    VisualTestContext::from_window(window, cx).simulate_click(insert.center(), Modifiers::default());
    draw(cx, window);
    let open = cx.update(|cx| {
        let e = editor.read(cx);
        (e.chooser.bom, e.insert.chooser)
    });
    assert_eq!(open, (true, Some(1)), "Select a BOM, on its Assemblies");
    assert!(VisualTestContext::from_window(window, cx).debug_bounds("dr-ch-ps").is_none(), "no Part Studios tab");
    let asm = cx.update(|cx| {
        let e = editor.read(cx);
        e.doc.read(cx).session.doc.ordered_tabs().into_iter().find(|t| matches!(t.content, noshape_model::document::TabContent::Assembly(_))).map(|t| (t.id, t.name.clone()))
    });
    let (id, name) = asm.expect("the start's assembly");
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| e.pick_bom_tab(id, name, w, cx))).unwrap();
    let picked = cx.update(|cx| {
        let e = editor.read(cx);
        let d = e.table_dlg.as_ref().expect("the dialog stays");
        let tab = d.bom_source.as_ref().map(|s| s.tab).or_else(|| d.view.and_then(|v| noshape_model::drawing::views::view_source(e.current_sheet(), v).map(|(k, _)| k.tab)));
        (e.chooser.bom, e.insert.chooser, tab)
    });
    assert_eq!(picked, (false, None, Some(id)), "the chooser closes, the assembly is the table's");
}

/// Live drw-dims-1123 (linear.md): with a dimension tool on, a right-click on empty sheet does nothing; on a placed
/// dimension the tool ends and that dimension's menu opens (it is selected).
#[gpui::test]
fn a_right_click_in_a_dimension_tool_opens_only_a_placed_dimensions_menu(cx: &mut TestAppContext) {
    use noshape_model::drawing::build::PickTarget;
    use noshape_scene::drawing_tools::DimTool;
    SUGGESTED.set(true);
    DIMENSIONED.set(true);
    let (window, editor) = drawing(cx, "feel-dim-rclick");
    DIMENSIONED.set(false);
    real_sheet(cx, window, &editor);
    let (id, on) = cx.update(|cx| {
        let e = editor.read(cx);
        let b = e.built.as_ref().expect("built");
        e.current_sheet().annotations.iter().filter(|a| a.kind.is_dimension()).find_map(|a| {
            let l = b.geometry.lines.iter().find(|l| b.picks.get(l.pick as usize) == Some(&PickTarget::Annotation(a.id)) && l.points.len() >= 2)?;
            Some((a.id, [(l.points[0][0] + l.points[1][0]) / 2.0, (l.points[0][1] + l.points[1][1]) / 2.0]))
        }).expect("a dimension with a line")
    });
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Dimension { kind: DimTool::Linear, picks: Vec::new() }, cx)));
    let rclick = |cx: &mut TestAppContext, at: [f64; 2]| {
        let p = at_window(cx, &editor, at);
        let mut v = VisualTestContext::from_window(window, cx);
        v.simulate_mouse_move(p, None, Modifiers::default());
        v.simulate_mouse_down(p, MouseButton::Right, Modifiers::default());
        v.simulate_mouse_up(p, MouseButton::Right, Modifiers::default());
        draw(cx, window);
    };
    let empty = [30.0, 150.0];
    assert_eq!(lit_at(cx, window, &editor, empty), None, "nothing at the empty spot");
    rclick(cx, empty);
    assert!(cx.update(|cx| matches!(editor.read(cx).tool, Tool::Dimension { .. })), "empty sheet: the tool stays");
    rclick(cx, on);
    let (tool, sel) = cx.update(|cx| (editor.read(cx).tool.name(), editor.read(cx).selection.clone()));
    assert_eq!(tool, "Select", "the tool ends");
    assert_eq!(sel, vec![Sel::Annotation(id)], "its menu: the dimension selected");
}

/// Live drw-dims-1123 angular.md: Line to line angular refuses a parallel or repeated second line (the first pick
/// stays), takes a slanted one, and no third.
#[gpui::test]
fn line_to_line_angular_refuses_a_parallel_second_line(cx: &mut TestAppContext) {
    use noshape_model::drawing::build::PickTarget;
    use noshape_scene::drawing_tools::{DimTool, Pick, view_of};
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-angular-parallel");
    real_sheet(cx, window, &editor);
    // Every straight edge pick of the first view, with its direction.
    let lines: Vec<(u32, Pick, [f64; 2])> = cx.update(|cx| {
        editor.update(cx, |e, _| {
            e.tool = Tool::Dimension { kind: DimTool::Angle, picks: vec![] };
            let n = e.built.as_ref().map_or(0, |b| b.picks.len());
            let mut out = Vec::new();
            for i in 0..n as u32 {
                if !matches!(e.built.as_ref().and_then(|b| b.picks.get(i as usize)), Some(PickTarget::Edge { .. })) {
                    continue;
                }
                e.hover = Some(i);
                if let Some(p @ Pick::Line { .. }) = e.pk().line_pick() {
                    let Pick::Line { a, b } = &p else { unreachable!() };
                    let d = [b.p[0] - a.p[0], b.p[1] - a.p[1]];
                    let l = d[0].hypot(d[1]);
                    out.push((i, p.clone(), [d[0] / l, d[1] / l]));
                }
            }
            out
        })
    });
    let cross = |u: [f64; 2], v: [f64; 2]| (u[0] * v[1] - u[1] * v[0]).abs();
    let (h0, first, u) = lines.first().cloned().expect("a straight edge");
    let same_view = |p: &Pick| view_of(p) == view_of(&first);
    let parallel = lines.iter().find(|(h, p, v)| *h != h0 && same_view(p) && cross(u, *v) < 1e-6 && !noshape_scene::drawing_tools::same(p, &first)).map(|l| l.0).expect("a parallel edge");
    let slanted = lines.iter().find(|(_, p, v)| same_view(p) && cross(u, *v) > 1e-3).map(|l| l.0).expect("a non-parallel edge");
    let click = |cx: &mut TestAppContext, hover: u32, picks: &mut Vec<Pick>| {
        cx.update(|cx| editor.update(cx, |e, _| {
            e.hover = Some(hover);
            let c = e.cursor;
            e.pk().dimension_click(DimTool::Angle, c, picks);
        }))
    };
    let mut picks = vec![first.clone()];
    click(cx, parallel, &mut picks);
    assert_eq!(picks.len(), 1, "a parallel line isn't taken");
    click(cx, h0, &mut picks);
    assert_eq!(picks.len(), 1, "nor the same line again");
    click(cx, slanted, &mut picks);
    assert_eq!(picks.len(), 2, "a slanted one is");
    click(cx, parallel, &mut picks);
    assert_eq!(picks.len(), 2, "no third");
}

/// Live drw-dims-1123: picks a tool can't take don't light. With a first line picked, Line to line angular leaves a
/// parallel edge unlit and lights a slanted one; Line to line the other way round; Diameter never lights a straight edge.
#[gpui::test]
fn dimension_tools_dont_light_picks_they_refuse(cx: &mut TestAppContext) {
    use noshape_model::drawing::build::PickTarget;
    use noshape_model::drawing::views::EdgeGeom;
    use noshape_scene::drawing_tools::{DimTool, Pick, PickedPoint};
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-dims-invalid-hover");
    real_sheet(cx, window, &editor);
    // Lit at an edge's midpoint with this tool: the lit pick's straight-edge direction, or None when nothing lights.
    let lit_at = |cx: &mut TestAppContext, tool: Tool, h: u32| -> Option<Option<[f64; 2]>> {
        cx.update(|cx| editor.update(cx, |e, _| {
            let Some(PickTarget::Edge { view, edge }) = e.built.as_ref().and_then(|b| b.picks.get(h as usize)).cloned() else { return None };
            let Some(EdgeGeom::Line { a, b }) = e.pk().edge_geom(view, edge) else { return None };
            let pl = e.placement(view)?;
            e.cursor = pl.to_sheet([(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.]);
            e.tool = tool;
            let lit = e.pk().hover_at()?;
            let Some(PickTarget::Edge { view, edge }) = e.built.as_ref().and_then(|b| b.picks.get(lit as usize)).cloned() else { return Some(None) };
            Some(match e.pk().edge_geom(view, edge) {
                Some(EdgeGeom::Line { a, b }) => {
                    let d = [b[0] - a[0], b[1] - a[1]];
                    let l = d[0].hypot(d[1]);
                    Some([d[0] / l, d[1] / l])
                }
                _ => None,
            })
        }))
    };
    // Straight edges of the first view with lines in it: (pick, view, ends, direction).
    type EdgeLine = (u32, noshape_model::drawing::ViewId, [[f64; 2]; 2], [f64; 2]);
    let lines: Vec<EdgeLine> = cx.update(|cx| {
        editor.update(cx, |e, _| {
            let n = e.built.as_ref().map_or(0, |b| b.picks.len());
            (0..n as u32)
                .filter_map(|i| {
                    let Some(PickTarget::Edge { view, edge }) = e.built.as_ref().and_then(|b| b.picks.get(i as usize)).cloned() else { return None };
                    let Some(EdgeGeom::Line { a, b }) = e.pk().edge_geom(view, edge) else { return None };
                    let d = [b[0] - a[0], b[1] - a[1]];
                    let l = d[0].hypot(d[1]);
                    (l > 1e-6).then_some((i, view, [a, b], [d[0] / l, d[1] / l]))
                })
                .collect()
        })
    });
    let cross = |u: [f64; 2], v: [f64; 2]| (u[0] * v[1] - u[1] * v[0]).abs();
    let (h0, view, [a, b], u) = lines.first().cloned().expect("a straight edge");
    let same = |e: &[[f64; 2]; 2]| (e[0][0] - a[0]).hypot(e[0][1] - a[1]).min((e[0][0] - b[0]).hypot(e[0][1] - b[1])) < 1e-9 && (e[1][0] - a[0]).hypot(e[1][1] - a[1]).min((e[1][0] - b[0]).hypot(e[1][1] - b[1])) < 1e-9;
    let parallel = lines.iter().find(|(h, v, e, d)| *h != h0 && *v == view && cross(u, *d) < 1e-6 && !same(e)).map(|l| l.0).expect("a parallel edge");
    let slanted = lines.iter().find(|(_, v, _, d)| *v == view && cross(u, *d) > 1e-3).map(|l| l.0).expect("a non-parallel edge");
    let first = Pick::Line { a: PickedPoint { view, p: a, r: None }, b: PickedPoint { view, p: b, r: None } };
    let with = |kind: DimTool| Tool::Dimension { kind, picks: vec![first.clone()] };
    let unlit_or_crossing = |l: Option<Option<[f64; 2]>>| l.is_none_or(|d| d.is_some_and(|d| cross(u, d) > 1e-6));
    assert!(unlit_or_crossing(lit_at(cx, with(DimTool::Angle), parallel)), "Angular: a parallel 2nd line doesn't light");
    assert!(lit_at(cx, with(DimTool::Angle), slanted).flatten().is_some_and(|d| cross(u, d) > 1e-6), "Angular: a slanted 2nd line lights");
    assert!(lit_at(cx, with(DimTool::LineLine), slanted).is_none_or(|d| d.is_some_and(|d| cross(u, d) < 1e-6)), "Line to line: a slanted 2nd line doesn't light");
    assert!(lit_at(cx, with(DimTool::LineLine), parallel).flatten().is_some_and(|d| cross(u, d) < 1e-6), "Line to line: a parallel one lights");
    assert!(lit_at(cx, Tool::Dimension { kind: DimTool::Diameter, picks: vec![] }, slanted).is_none_or(|d| d.is_none()), "Diameter: no straight edge lights");
}

/// Live drw-dims-1123 hole-callout.md: Hole callout lights a hole's circle under the pointer, and no straight edge.
#[gpui::test]
fn hole_callout_lights_a_holes_circle_only(cx: &mut TestAppContext) {
    use noshape_model::drawing::build::PickTarget;
    use noshape_model::drawing::views::EdgeGeom;
    START.set(Some("holes-plate-drawing"));
    let (window, editor) = drawing(cx, "feel-hcallout-hover");
    real_sheet(cx, window, &editor);
    let (on_hole, on_line) = cx.update(|cx| {
        editor.update(cx, |e, _| {
            e.tool = Tool::HoleCallout { circle: None };
            let edge_geom = |e: &DrawingEditor, h: u32| match e.built.as_ref().and_then(|b| b.picks.get(h as usize)).cloned() {
                Some(PickTarget::Edge { view, edge }) => e.pk().edge_geom(view, edge).map(|g| (view, g)),
                _ => None,
            };
            let n = e.built.as_ref().map_or(0, |b| b.picks.len()) as u32;
            let bore = (0..n).find_map(|h| match edge_geom(e, h) {
                Some((view, EdgeGeom::Circle { face_on: true, bore: true, mid, .. })) => Some((view, mid)),
                _ => None,
            });
            let line = (0..n).find_map(|h| match edge_geom(e, h) {
                Some((view, EdgeGeom::Line { a, b })) => Some((view, [(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.])),
                _ => None,
            });
            let mut lit = |at: Option<(noshape_model::drawing::ViewId, [f64; 2])>| {
                let (view, p) = at.expect("an edge");
                e.cursor = e.placement(view).expect("placed").to_sheet(p);
                e.pk().hover_at().and_then(|h| edge_geom(e, h)).map(|(_, g)| g)
            };
            (lit(bore), lit(line))
        })
    });
    assert!(matches!(on_hole, Some(EdgeGeom::Circle { bore: true, .. })), "a hole's circle lights: {on_hole:?}");
    assert!(!matches!(on_line, Some(EdgeGeom::Line { .. })), "a straight edge doesn't: {on_line:?}");
}

/// Live drw-dims-1123 datum.md: a Datum click on empty sheet anchors nothing (no pick pending, nothing placed); an
/// edge click does, and the Datum target tab can't be chosen while it is pending.
#[gpui::test]
fn a_datum_click_on_empty_sheet_does_nothing(cx: &mut TestAppContext) {
    use noshape_model::drawing::AnnotationKind;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-datum-empty");
    real_sheet(cx, window, &editor);
    let (a, b, _) = horizontal_edge(cx, &editor);
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Datum { anchor: None }, cx)));
    draw(cx, window);
    click_sheet(cx, window, &editor, [30., 150.]);
    click_sheet(cx, window, &editor, [32., 152.]);
    cx.update(|cx| {
        let e = editor.read(cx);
        assert!(matches!(e.tool, Tool::Datum { anchor: None }), "no pick pending: {:?}", e.tool.name());
        assert!(!e.drawing_sheet().annotations.iter().any(|x| matches!(x.kind, AnnotationKind::Datum { .. })), "no datum placed");
    });
    click_sheet(cx, window, &editor, [(a[0] + b[0]) / 2.0, a[1]]);
    assert!(cx.update(|cx| matches!(editor.read(cx).tool, Tool::Datum { anchor: Some(_) })), "an edge click anchors one");
}

/// Live drw-dims-1123 linear.md: the same entity clicked twice keeps its pick (no dimension, no unpick).
#[gpui::test]
fn the_same_pick_twice_stays_picked(cx: &mut TestAppContext) {
    use noshape_model::drawing::build::PickTarget;
    use noshape_scene::drawing_tools::{DimTool, Pick};
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-dims-same-pick");
    real_sheet(cx, window, &editor);
    let picks = cx.update(|cx| {
        editor.update(cx, |e, _| {
            e.tool = Tool::Dimension { kind: DimTool::LineLine, picks: vec![] };
            let n = e.built.as_ref().map_or(0, |b| b.picks.len()) as u32;
            let h = (0..n).find(|h| {
                e.hover = Some(*h);
                matches!(e.built.as_ref().and_then(|b| b.picks.get(*h as usize)), Some(PickTarget::Edge { .. })) && matches!(e.pk().line_pick(), Some(Pick::Line { .. }))
            }).expect("a straight edge");
            e.hover = Some(h);
            let c = e.cursor;
            let mut picks = Vec::new();
            e.pk().dimension_click(DimTool::LineLine, c, &mut picks);
            e.pk().dimension_click(DimTool::LineLine, c, &mut picks);
            picks.len()
        })
    });
    assert_eq!(picks, 1, "the line stays picked");
}

/// Live drw-dims-1123 INDEX "Hover colours": Dimension (d), Diameter, Hole callout and GD&T light an edge orange;
/// Line to line angular, Point to line, Line to line and Radial tan, as Select does.
#[gpui::test]
fn edge_hover_colour_follows_the_tool(cx: &mut TestAppContext) {
    use noshape_scene::drawing_tools::DimTool;
    let (_window, editor) = drawing(cx, "feel-dims-hover-colour");
    let colour = |cx: &mut TestAppContext, tool: Tool| cx.update(|cx| editor.update(cx, |e, _| {
        e.tool = tool;
        e.edge_hover_colour()
    }));
    let dim = |kind| Tool::Dimension { kind, picks: vec![] };
    for kind in [DimTool::Linear, DimTool::Diameter, DimTool::Point2, DimTool::Angle3] {
        assert_eq!(colour(cx, dim(kind)), crate::drawing_view::sheet_marks().selected.hex(), "{kind:?} orange");
    }
    for kind in [DimTool::Angle, DimTool::PointLine, DimTool::LineLine, DimTool::Radius] {
        assert_eq!(colour(cx, dim(kind)), crate::drawing_view::sheet_marks().hover.hex(), "{kind:?} tan");
    }
    assert_eq!(colour(cx, Tool::HoleCallout { circle: None }), crate::drawing_view::sheet_marks().selected.hex(), "Hole callout orange");
    assert_eq!(colour(cx, Tool::Gdt), crate::drawing_view::sheet_marks().selected.hex(), "GD&T orange");
    assert_eq!(colour(cx, Tool::Select), crate::drawing_view::sheet_marks().hover.hex(), "Select tan");
}

/// Live drw-dims-1123 centerline.md: a 2 point circle centerline's click on a hole's circle takes the circle's top
/// quadrant (ModeQuad), not the point clicked.
#[gpui::test]
fn a_circle_centerline_click_takes_the_circles_top_quadrant(cx: &mut TestAppContext) {
    use noshape_model::drawing::PointRef;
    use noshape_model::drawing::views::EdgeGeom;
    START.set(Some("holes-plate-drawing"));
    let (window, editor) = drawing(cx, "feel-cl-quadrant");
    real_sheet(cx, window, &editor);
    let at = cx.update(|cx| {
        editor.update(cx, |e, _| {
            let (view, center, radius, mid) = e.built.as_ref()?.placements.iter().find_map(|pl| {
                let g = e.geoms.get(&pl.id)?;
                g.model_edges.iter().find_map(|m| match m.geom {
                    EdgeGeom::Circle { center, radius, face_on: true, bore: true, .. } => {
                        let k = std::f64::consts::FRAC_1_SQRT_2 * radius;
                        Some((pl.id, center, radius, [center[0] + k, center[1] + k]))
                    }
                    _ => None,
                })
            })?;
            let pl = e.placement(view)?;
            let quads = [[radius, 0.0], [0.0, radius], [-radius, 0.0]].map(|d| pl.to_sheet([center[0] + d[0], center[1] + d[1]]));
            Some((pl.to_sheet(mid), [center[0], center[1] + radius], quads))
        })
    }).expect("a hole's circle");
    let (at, top, quads) = (at.0, at.1, at.2);
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::CircleCenterline { three: false, points: vec![] }, cx)));
    draw(cx, window);
    click_sheet(cx, window, &editor, at);
    let first = cx.update(|cx| match &editor.read(cx).tool {
        Tool::CircleCenterline { points, .. } => points.first().cloned(),
        _ => None,
    }).expect("the click is taken");
    assert!((first.p[0] - top[0]).abs() < 1e-9 && (first.p[1] - top[1]).abs() < 1e-9, "the top quadrant {top:?}: {:?}", first.p);
    assert!(matches!(first.r, Some(PointRef::Quadrant { k: 1, .. })), "kept as the quadrant: {:?}", first.r);
    // Clicks on its right, top and left quadrant snaps take those: a 3 point circle centerline (live
    // drw-centerline-circle-3-point).
    let count = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().filter(|a| matches!(a.kind, noshape_model::drawing::AnnotationKind::CircleCenterline { .. })).count());
    let before = count(cx);
    // (Choosing the 3 point tool while the 2 point one is on switches to it.)
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::CircleCenterline { three: true, points: vec![] }, cx)));
    assert!(cx.update(|cx| matches!(editor.read(cx).tool, Tool::CircleCenterline { three: true, .. })), "the 3 point tool");
    draw(cx, window);
    for q in quads {
        click_sheet(cx, window, &editor, q);
    }
    assert_eq!(count(cx), before + 1, "a circle through the three quadrants");
}

/// Live dr443-centerline-same-edge-twice: Edge to edge centerline's second pick on the first edge drops it, nothing made.
#[gpui::test]
fn edge_to_edge_centerline_drops_a_first_edge_picked_again(cx: &mut TestAppContext) {
    use noshape_model::drawing::build::PickTarget;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-centerline-same-edge");
    real_sheet(cx, window, &editor);
    let mid = cx.update(|cx| {
        let b = editor.read(cx).built.clone().expect("built");
        let l = b.geometry.lines.iter().find(|l| matches!(b.picks.get(l.pick as usize), Some(PickTarget::Edge { .. })) && l.points.len() == 2 && (l.points[0][0] - l.points[1][0]).hypot(l.points[0][1] - l.points[1][1]) > 10.0).expect("a view's straight edge");
        [(l.points[0][0] + l.points[1][0]) / 2.0, (l.points[0][1] + l.points[1][1]) / 2.0]
    });
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::EdgeCenterline { first: None }, cx)));
    let count = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).current_sheet().annotations.len());
    let before = count(cx);
    click_at(cx, window, &editor, mid, Modifiers::default());
    assert!(cx.update(|cx| matches!(editor.read(cx).tool, Tool::EdgeCenterline { first: Some(_) })), "the first edge picked");
    click_at(cx, window, &editor, mid, Modifiers::default());
    assert_eq!(count(cx), before, "no centerline");
    assert!(cx.update(|cx| matches!(editor.read(cx).tool, Tool::EdgeCenterline { first: None })), "the first edge dropped");
}

/// Live dr443-centerline-delete-undo s10: a centerline clicked, the pointer still on it, is drawn hover-tan: live's reader
/// reads nothing.
#[gpui::test]
fn a_clicked_centerline_under_the_pointer_reads_nothing(cx: &mut TestAppContext) {
    use noshape_model::drawing::build::PickTarget;
    use noshape_model::drawing::{Annotation, AnnotationKind};
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-centerline-hovered");
    real_sheet(cx, window, &editor);
    let id = cx.update(|cx| editor.update(cx, |e, cx| {
        let view = e.built.as_ref().and_then(|b| b.placements.first().copied()).expect("a view").id;
        let g = e.geoms.get(&view).expect("its geometry");
        let lo = g.edges.iter().flat_map(|x| x.points.iter()).fold([f64::MAX; 2], |m, p| [m[0].min(p[0]), m[1].min(p[1])]);
        let hi = g.edges.iter().flat_map(|x| x.points.iter()).fold([f64::MIN; 2], |m, p| [m[0].max(p[0]), m[1].max(p[1])]);
        let (y, w) = ((lo[1] + hi[1]) / 2.0, hi[0] - lo[0]);
        let id = e.current_sheet().next_annotation_id();
        e.edit_sheet("Centerline", cx, |s| s.annotations.push(Annotation { id, kind: AnnotationKind::Centerline { view, a: [lo[0] + w * 0.2, y], b: [lo[0] + w * 0.8, y], tips: [0.0; 2] }, ..Default::default() }));
        id
    }));
    real_sheet(cx, window, &editor);
    let on = cx.update(|cx| {
        let b = editor.read(cx).built.clone().expect("built");
        let l = b.geometry.lines.iter().find(|l| b.picks.get(l.pick as usize) == Some(&PickTarget::Annotation(id))).expect("the centerline");
        let (a, z) = (l.points[0], l.points[l.points.len() - 1]);
        [(a[0] + z[0]) / 2.0, (a[1] + z[1]) / 2.0]
    });
    assert_eq!(click_at(cx, window, &editor, on, Modifiers::default()), vec![Sel::Annotation(id)]);
    draw(cx, window);
    let read = cx.update(|cx| editor.read(cx).ui_drawing_state(cx)["selection"].clone());
    assert_eq!(read, json!([]), "hovered: nothing read");
}

/// Live dr443-centermark-delete-undo: Delete on a clicked automatic centre mark changes nothing; it stays selected.
#[gpui::test]
fn delete_keeps_an_automatic_centre_mark(cx: &mut TestAppContext) {
    use noshape_model::drawing::build::PickTarget;
    SUGGESTED.set(true);
    HOLED.set(true);
    let (window, editor) = drawing(cx, "feel-centermark-delete");
    HOLED.set(false);
    real_sheet(cx, window, &editor);
    let marks = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).built.as_ref().map_or(0, |b| b.picks.iter().filter(|t| matches!(t, PickTarget::AutoCentermark { .. })).count()));
    let (mark, c) = cx.update(|cx| {
        let b = editor.read(cx).built.clone().expect("built");
        let (view, key) = b.picks.iter().find_map(|t| if let PickTarget::AutoCentermark { view, center } = t { Some((*view, *center)) } else { None }).expect("the hole's automatic centre mark");
        let pl = b.placement(view).copied().expect("its view");
        (Sel::AutoCentermark(view, key), pl.to_sheet([key[0] as f64 / 1e9, key[1] as f64 / 1e9]))
    });
    let before = marks(cx);
    assert_eq!(click_at(cx, window, &editor, c, Modifiers::default()), vec![mark]);
    cx.update(|cx| editor.update(cx, |e, cx| e.delete_selection(cx)));
    real_sheet(cx, window, &editor);
    assert_eq!(marks(cx), before, "the centre mark stays");
    assert_eq!(cx.update(|cx| editor.read(cx).selection.clone()), vec![mark], "still selected");
}

mod states;

/// Live (live2 drwrows-1222; drawing/1033, 1042, 767, drw-shiftN-view): the Sheets panel's rows are 26 px apart and
/// filled the full 26 px, from their own indent; the hover is 25 px, from the arrow column's end, a reference's whole.
#[gpui::test]
fn the_sheets_panels_rows_fill_as_lives(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::in_classic(module_path!(), "the_sheets_panels_rows_fill_as_lives", crate::theme::set_dark) {
        return;
    }
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "sheets-row-fill");
    real_sheet(cx, window, &editor);
    cx.update(|cx| editor.update(cx, |e, cx| e.toggle_sheets_panel(cx)));
    draw(cx, window);
    let view = cx.update(|cx| editor.read(cx).current_sheet().real_views().find(|v| editor.read(cx).current_sheet().parent_of(v.id).is_none()).expect("a view").id);
    let (sheet, reference, view_row) = ("dr-sheet-tab-0".to_string(), "dr-sheet-ref-0-0".to_string(), format!("dr-view-0-{}", view.0));
    // (left, width, height) in the panel.
    let at = |cx: &mut TestAppContext, id: String| {
        let mut vcx = VisualTestContext::from_window(window, cx);
        let panel = vcx.debug_bounds("sheets-panel").expect("the panel");
        vcx.debug_bounds(Box::leak(id.into_boxed_str())).map(|b| (f32::from(b.left() - panel.left()), f32::from(b.size.width), f32::from(b.size.height)))
    };
    assert_eq!(at(cx, format!("sheets-tinted:{sheet}")), Some((2., 256., 26.)), "the open sheet");
    assert_eq!(at(cx, format!("sheets-hover:{sheet}")), Some((32., 226., 25.)));
    assert_eq!(at(cx, format!("sheets-hover:{reference}")), Some((22., 236., 26.)));
    assert_eq!(at(cx, format!("sheets-tinted:{reference}")), None);
    assert_eq!(at(cx, format!("sheets-hover:{view_row}")), Some((72., 186., 25.)));
    // A click on the view: its row filled, its reference tinted.
    press(cx, window, &format!("sheets-hover:{view_row}"));
    assert_eq!(at(cx, format!("sheets-selected:{view_row}")), Some((42., 216., 26.)));
    assert_eq!(at(cx, format!("sheets-tinted:{reference}")), Some((22., 236., 26.)));
    // The open sheet clicked: the selected fill instead of its tint.
    press(cx, window, &format!("sheets-hover:{sheet}"));
    assert_eq!((at(cx, format!("sheets-selected:{sheet}")), at(cx, format!("sheets-tinted:{sheet}"))), (Some((2., 256., 26.)), None));
}

/// Live drw-sheet-ref-change-config s2-s5: the right press on a reference row fills it as selected, its menu open and
/// after it; Escape drops it. A left click fills it as well, without the Reference manager, and a view clicked on the
/// sheet is selected beside it (live2 hm1222-closedref).
#[gpui::test]
fn a_right_clicked_reference_row_stays_filled_until_escape(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "ref-row-selected");
    real_sheet(cx, window, &editor);
    cx.update(|cx| editor.update(cx, |e, cx| e.toggle_sheets_panel(cx)));
    draw(cx, window);
    let filled = |cx: &mut TestAppContext| VisualTestContext::from_window(window, cx).debug_bounds("sheets-selected:dr-sheet-ref-0-0").is_some();
    let before = filled(cx);
    let mut vcx = VisualTestContext::from_window(window, cx);
    let at = vcx.debug_bounds("sheets-hover:dr-sheet-ref-0-0").expect("the reference's row").center();
    vcx.simulate_mouse_down(at, MouseButton::Right, Modifiers::default());
    vcx.simulate_mouse_up(at, MouseButton::Right, Modifiers::default());
    draw(cx, window);
    let pressed = filled(cx);
    // One Escape closes the menu, the next is the drawing's.
    cx.update(|cx| cx.bind_keys([gpui_kit::KeyBinding::new("escape", noshape_app_core::actions::Cancel, Some("Drawing && !Input"))]));
    for menu_before in [true, false] {
        assert_eq!(cx.update(|cx| crate::os_menu::is_open(cx)), menu_before);
        VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
        draw(cx, window);
    }
    assert_eq!((before, pressed, filled(cx)), (false, true, false), "filled before, after the right press, after Escape");
    press(cx, window, "sheets-hover:dr-sheet-ref-0-0");
    assert_eq!((filled(cx), cx.update(|cx| editor.read(cx).ref_manager.is_some())), (true, false), "after a click: filled, no manager");
}

/// Live (live2 hm1222-drwlooks): a click on a view under a sheet that isn't open selects it, its sheet's and its
/// reference's rows tinted; the open sheet stays open and tinted. Escape clears it.
#[gpui::test]
fn a_view_under_a_closed_sheet_is_selected_by_a_click(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "closed-sheet-view");
    real_sheet(cx, window, &editor);
    let view = cx.update(|cx| editor.read(cx).current_sheet().real_views().next().expect("a view").id);
    cx.update(|cx| editor.update(cx, |e, cx| e.toggle_sheets_panel(cx)));
    cx.update(|cx| editor.update(cx, |e, cx| e.add_sheet_after(0, cx)));
    draw(cx, window);
    let shown = |cx: &mut TestAppContext, id: &str| VisualTestContext::from_window(window, cx).debug_bounds(Box::leak(id.to_string().into_boxed_str())).is_some();
    let looks = |cx: &mut TestAppContext| (shown(cx, &format!("sheets-selected:dr-view-0-{}", view.0)), shown(cx, "sheets-tinted:dr-sheet-tab-0"), shown(cx, "sheets-tinted:dr-sheet-ref-0-0"), shown(cx, "sheets-tinted:dr-sheet-tab-1"));
    assert_eq!(cx.update(|cx| editor.read(cx).sheet), 1, "the new sheet is open");
    assert_eq!(looks(cx), (false, false, false, true));
    press(cx, window, &format!("sheets-hover:dr-view-0-{}", view.0));
    assert_eq!(looks(cx), (true, true, true, true));
    assert_eq!(cx.update(|cx| editor.read(cx).sheet), 1, "the sheet stays closed");
    cx.update(|cx| editor.update(cx, |e, cx| e.cancel(cx)));
    draw(cx, window);
    assert_eq!(looks(cx), (false, false, false, true));
    // Its reference's row clicked tints the sheet's too; two views clicked are both selected, and Delete takes them
    // (live2 hm1222-closedref).
    press(cx, window, "sheets-hover:dr-sheet-ref-0-0");
    assert_eq!((shown(cx, "sheets-selected:dr-sheet-ref-0-0"), shown(cx, "sheets-tinted:dr-sheet-tab-0")), (true, true));
    cx.update(|cx| editor.update(cx, |e, cx| e.cancel(cx)));
    draw(cx, window);
    let views = cx.update(|cx| editor.read(cx).drawing.sheets[0].real_views().map(|v| v.id).collect::<Vec<_>>());
    for v in &views[..2] {
        press(cx, window, &format!("sheets-hover:dr-view-0-{}", v.0));
    }
    assert_eq!(cx.update(|cx| editor.read(cx).closed_views.len()), 2);
    cx.update(|cx| editor.update(cx, |e, cx| e.delete_selection(cx)));
    let left = cx.update(|cx| (editor.read(cx).drawing.sheets[0].real_views().map(|v| v.id).collect::<Vec<_>>(), editor.read(cx).closed_views.len()));
    assert_eq!(left, (views[2..].to_vec(), 0), "Delete takes both");
}

/// Live2 drawing/extoveredge: an ordinate's line starts a gap below the corner it measures, where two edges of the view
/// end. Hover, click and right click all take the ordinate on the corner, to 6 px above it and along the line, the view
/// from 7 px above.
#[gpui::test]
fn the_pointer_near_an_ordinates_corner_takes_the_ordinate_over_the_views_edges(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    SETUP.set(Some(|ctx, dw| {
        let (a, b) = low_corners(&call(ctx, "drawing_get", json!({ "drawing": dw })));
        call(ctx, "drawing_ordinate", json!({ "drawing": dw, "origin": a, "side": [a[0], a[1] - 10.0], "points": [b] }));
    }));
    let (window, editor) = drawing(cx, "feel-ordinate-corner");
    real_sheet(cx, window, &editor);
    let (corner, px) = cx.update(|cx| {
        let e = editor.read(cx);
        let a = e.current_sheet().annotations.iter().find(|a| matches!(a.kind, noshape_model::drawing::AnnotationKind::OrdinateGroup { .. })).expect("the ordinates").id;
        let a = e.pk().resolved_annotation(a).expect("resolved");
        let far = e.pk().attach_points(&a).into_iter().map(|(_, p)| p).max_by(|p, q| p[0].total_cmp(&q[0])).expect("the corner");
        (far, e.tol_mm(1.0))
    });
    let mut wrong = Vec::new();
    let places = [(0.0, -10.0, true), (0.0, -3.0, true), (0.0, 0.0, true), (0.0, 1.0, true), (0.0, 3.0, true), (0.0, 6.0, true), (0.0, 7.5, false), (0.0, 12.0, false), (-5.0, 0.0, true), (-12.0, 0.0, false)];
    for (dx, up, ordinate) in places {
        cx.update(|cx| editor.update(cx, |e, cx| { e.selection.clear(); cx.notify(); }));
        let p = at_window(cx, &editor, [corner[0] + dx * px, corner[1] + up * px]);
        let mut v = VisualTestContext::from_window(window, cx);
        v.simulate_mouse_move(p, None, Modifiers::default());
        let lit = cx.update(|cx| editor.read(cx).hover.and_then(|h| editor.read(cx).sel_of_pick(h)));
        let mut v = VisualTestContext::from_window(window, cx);
        v.simulate_mouse_down(p, MouseButton::Left, Modifiers::default());
        v.simulate_mouse_up(p, MouseButton::Left, Modifiers::default());
        draw(cx, window);
        let sel = cx.update(|cx| editor.read(cx).selection.clone());
        for got in [lit, sel.first().cloned()] {
            if matches!(got, Some(Sel::Annotation(_))) != ordinate {
                wrong.push((dx, up, got.into_iter().collect()));
            }
        }
        cx.update(|cx| editor.update(cx, |e, cx| e.cancel(cx)));
        draw(cx, window);
    }
    // Each press above or left of the one before: its menu opens down and right.
    for (dx, up, ordinate) in places {
        cx.update(|cx| editor.update(cx, |e, cx| { e.selection.clear(); cx.notify(); }));
        let p = at_window(cx, &editor, [corner[0] + dx * px, corner[1] + up * px]);
        let mut v = VisualTestContext::from_window(window, cx);
        v.simulate_mouse_move(p, None, Modifiers::default());
        v.simulate_mouse_down(p, MouseButton::Right, Modifiers::default());
        v.simulate_mouse_up(p, MouseButton::Right, Modifiers::default());
        draw(cx, window);
        let sel = cx.update(|cx| editor.read(cx).selection.clone());
        if matches!(sel[..], [Sel::Annotation(_)]) != ordinate {
            wrong.push((dx, up, sel.clone()));
        }
        // The value's own line offers Reset ordinate (live2 drw-ordinate-reset-menu).
        if let ([Sel::Annotation(id)], true) = (&sel[..], ordinate) {
            let rows = cx.update(|cx| editor.read(cx).ordinate_entries(*id, cx).expect("the ordinate's menu"));
            assert!(rows.iter().any(|r| matches!(r, crate::drawing_view::MenuEntry::Item { label, .. } if label.as_ref() == "Reset ordinate")), "{dx}, {up}");
        }
        cx.update(|cx| editor.update(cx, |e, cx| e.cancel(cx)));
        draw(cx, window);
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// The bottom corners, left and right, of the first view with a level bottom edge.
fn low_corners(drawing: &Value) -> ([f64; 2], [f64; 2]) {
    let num = |v: &Value| v.as_f64().unwrap_or(0.0);
    let corners = |v: &Value| {
        let edges = v["edges"].as_array().cloned().unwrap_or_default();
        let ends: Vec<[f64; 2]> = edges.iter().filter(|e| e["type"] == "line").flat_map(|e| ["a", "b"].map(|k| [num(&e[k][0]), num(&e[k][1])])).collect();
        let far = |s: f64| ends.iter().copied().max_by(|p, q| (s * p[0] - p[1]).total_cmp(&(s * q[0] - q[1])));
        far(-1.0).zip(far(1.0)).filter(|(a, b)| (a[1] - b[1]).abs() < 0.01 && b[0] - a[0] > 10.0)
    };
    drawing["views"].as_array().into_iter().flatten().find_map(corners).expect("a view with a level bottom edge")
}

/// Nothing to compute at rest: none in 2 s without input, and a refresh finds every view where the last one was put.
fn at_rest(cx: &mut TestAppContext, window: AnyWindowHandle, editor: &Entity<DrawingEditor>, when: &str) {
    real_sheet(cx, window, editor);
    let computes = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).computes);
    let before = computes(cx);
    for _ in 0..20 {
        cx.executor().advance_clock(std::time::Duration::from_millis(100));
        draw(cx, window);
    }
    cx.update(|cx| editor.update(cx, |e, cx| e.refresh(cx)));
    draw(cx, window);
    assert_eq!(computes(cx), before, "{when}: views computed without input");
    cx.update(|cx| {
        let e = editor.read(cx);
        let views: Vec<_> = e.current_sheet().real_views().map(|v| v.id).collect();
        assert!(!e.ui_busy() && !views.is_empty() && views.iter().all(|v| e.geoms.contains_key(v)), "{when}: every view is there");
    });
}

/// `editor`'s document in a second window.
fn reopened(cx: &mut TestAppContext, editor: &Entity<DrawingEditor>) -> (AnyWindowHandle, Entity<DrawingEditor>) {
    noshape_ops::drawing::drop_cached_views();
    let path = cx.update(|cx| editor.read(cx).doc.read(cx).session.path.clone());
    let (window, editor) = open_drawing(cx, &path);
    real_sheet(cx, window, &editor);
    (window, editor)
}

/// qa DRAWING-SECTION-EDGE-LOOP (hm1224-drw-sectline): a cutting line placed on a model edge, its ends dragged: the
/// line stays where it is dropped, also in the document opened again, and the views are computed once.
#[gpui::test]
fn a_cutting_line_tied_to_an_edge_is_computed_once_and_stays_where_it_is_dropped(cx: &mut TestAppContext) {
    use noshape_model::drawing::build::PickTarget;
    use noshape_model::drawing::views::EdgeGeom;
    use noshape_model::drawing::ViewKind;
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-cut-line-edge");
    real_sheet(cx, window, &editor);
    let (middle, mid, right) = cx.update(|cx| {
        let e = editor.read(cx);
        let v = e.current_sheet().views.iter().find(|v| matches!(v.kind, ViewKind::Base { .. })).map(|v| v.id).expect("a base view");
        let pl = e.placement(v).expect("placed");
        let g = e.geoms.get(&v).cloned().expect("geometry");
        let m = g.model_edges.iter().find_map(|me| match me.geom {
            EdgeGeom::Line { a, b } if (a[1] - b[1]).abs() < 1e-9 => Some(pl.to_sheet([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0])),
            _ => None,
        });
        ((pl.min[1] + pl.max[1]) / 2.0, m.expect("a horizontal edge"), pl.max[0])
    });
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Section { parent: None, p0: None, line: None, partial: false, jogs: vec![] }, cx)));
    draw(cx, window);
    click_at(cx, window, &editor, mid, Modifiers::default());
    click_at(cx, window, &editor, [right + 60.0, middle], Modifiers::default());
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Select, cx)));
    draw(cx, window);
    let section = cx.update(|cx| editor.read(cx).current_sheet().views.iter().find(|v| v.cut_anchor.is_some()).map(|v| v.id)).expect("a section whose line is tied to the edge");
    let line = |cx: &mut TestAppContext, e: &Entity<DrawingEditor>| cx.update(|cx| e.read(cx).drawn_cut_line(section)).expect("the cutting line");
    let off = |a: &[[f64; 2]], b: &[[f64; 2]]| a.iter().zip(b).map(|(a, b)| (a[0] - b[0]).hypot(a[1] - b[1])).fold(0.0, f64::max);
    at_rest(cx, window, &editor, "placed");
    let px_mm = cx.update(|cx| editor.read(cx).tol_mm(1.0));
    // An end pulled into the part: while held the section doesn't change, on release it shows only what the line still
    // covers, in its place, the label under that (live hm1224-drw-sectline s43-48, two takes).
    let shown = |cx: &mut TestAppContext| cx.update(|cx| {
        let e = editor.read(cx);
        let pl = e.placement(section).expect("placed");
        let label = e.built.as_ref().expect("built").geometry.texts.iter().find(|t| e.built.as_ref().unwrap().picks.get(t.pick as usize) == Some(&PickTarget::ViewLabel(section))).expect("a label").pos;
        (pl.min, pl.max, label)
    });
    let whole = shown(cx);
    let l = line(cx, &editor);
    // Along the line: `k` its axis on the sheet, `low` its lower end there.
    let k = usize::from((l[0][1] - l[1][1]).abs() > (l[0][0] - l[1][0]).abs());
    let low = usize::from(l[1][k] < l[0][k]);
    let parent = cx.update(|cx| {
        let e = editor.read(cx);
        let pl = e.placement(e.current_sheet().parent_of(section).expect("a parent")).expect("placed");
        (pl.min, pl.max)
    });
    let cut_off = (parent.1[k] - parent.0[k]) * 0.3;
    let mut to = l[low];
    to[k] = parent.0[k] + cut_off;
    let held = std::cell::RefCell::new(None);
    drag_sheet(cx, window, &editor, l[low], to, |cx| *held.borrow_mut() = Some(shown(cx)));
    at_rest(cx, window, &editor, "an end pulled in");
    assert_eq!(held.borrow().map(|h| (h.0, h.1)), Some((whole.0, whole.1)), "held: the section as it was");
    let strip = shown(cx);
    assert!((strip.0[k] - whole.0[k] - cut_off).abs() < 2.0 * px_mm && (strip.1[k] - whole.1[k]).abs() < 1e-3, "{l:?} to {to:?} in {parent:?}: {strip:?} of {whole:?}");
    assert!((strip.2[0] - (strip.0[0] + strip.1[0]) / 2.0).abs() < 1e-6, "the label under it: {strip:?}");
    cx.update(|cx| editor.update(cx, |e, cx| e.doc.update(cx, |d, cx| d.undo(cx))));
    draw(cx, window);
    at_rest(cx, window, &editor, "pulled in, undone");
    assert_eq!(shown(cx), whole, "undone: the whole section");
    for end in [0, 1] {
        let l = line(cx, &editor);
        let (e, o) = (l[end], l[1 - end]);
        let len = (e[0] - o[0]).hypot(e[1] - o[1]);
        let u = [(e[0] - o[0]) / len, (e[1] - o[1]) / len];
        let mut dropped = l.clone();
        dropped[end] = [e[0] + u[0] * 30.0 * px_mm, e[1] + u[1] * 30.0 * px_mm];
        drag_sheet(cx, window, &editor, e, dropped[end], |_| {});
        at_rest(cx, window, &editor, "an end dragged");
        let m = line(cx, &editor);
        assert!(off(&m, &dropped) < 2.0 * px_mm, "end {end} dropped at {dropped:?} is drawn at {m:?}");
        cx.update(|cx| {
            let e = editor.read(cx);
            let (stored, drawn) = (e.drawing_sheet().section_points(section).unwrap(), e.drawn_sheet().section_points(section).unwrap());
            assert!(off(&stored, &drawn) < 1e-9, "stored where it is drawn: {stored:?} {drawn:?}");
        });
        cx.update(|cx| editor.update(cx, |e, cx| e.doc.update(cx, |d, cx| d.undo(cx))));
        draw(cx, window);
        at_rest(cx, window, &editor, "the drag undone");
        assert!(off(&line(cx, &editor), &l) < 1e-6, "undone: the line is back");
        // Pulled far out it stops 3/4 in outside the part (live hm1225-drw-sectend).
        drag_sheet(cx, window, &editor, e, [e[0] + u[0] * 90.0 * px_mm, e[1] + u[1] * 90.0 * px_mm], |_| {});
        at_rest(cx, window, &editor, "an end pulled far out");
        let (far, stop) = (line(cx, &editor)[end][k], if end == low { parent.0[k] - 19.05 } else { parent.1[k] + 19.05 });
        assert!((far - stop).abs() < 1e-6, "end {end} pulled far out stops at {far}, not {stop}");
        cx.update(|cx| editor.update(cx, |e, cx| e.doc.update(cx, |d, cx| d.undo(cx))));
        draw(cx, window);
        at_rest(cx, window, &editor, "the far pull undone");
        drag_sheet(cx, window, &editor, e, dropped[end], |_| {});
        click_at(cx, window, &editor, [5.0, 5.0], Modifiers::default());
        at_rest(cx, window, &editor, "dragged again, a click elsewhere");
        assert!(off(&line(cx, &editor), &m) < 1e-6, "the line stays");
    }
    let l = line(cx, &editor);
    let (w2, again) = reopened(cx, &editor);
    at_rest(cx, w2, &again, "opened again");
    assert!(off(&line(cx, &again), &l) < 1e-6, "opened again: the line where it was");
    // Its point moved 3 mm since the line was placed: the line and the views follow it, without end either.
    let shift = cx.update(|cx| editor.update(cx, |e, cx| {
        e.edit("Test", cx, |d| {
            let v = d.sheets[0].view_mut(section).expect("the section");
            v.cut_anchor.as_mut().expect("tied").1[0] -= 0.003;
        });
        let parent = e.current_sheet().parent_of(section).expect("a parent");
        e.placement(parent).expect("placed").len_to_sheet(0.003)
    }));
    draw(cx, window);
    at_rest(cx, window, &editor, "its point moved");
    let moved = line(cx, &editor);
    assert!((moved[0][0] - l[0][0] - shift).abs() < 1e-6, "the line follows its point: {l:?} {moved:?}");
    let (w3, again) = reopened(cx, &editor);
    at_rest(cx, w3, &again, "its point moved, opened again");
    assert!(off(&line(cx, &again), &moved) < 1e-6, "opened again: the line where it was");
}

/// qa's document saved by v0.4.114 while its views were computed without end (a cutting line tied to an edge, dragged).
#[gpui::test]
fn a_document_saved_while_its_views_looped_opens_at_rest(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    crate::drawing_hooks::register_for_tests();
    let dir = noshape_ui_test_support::test_dir("noshape-drawing-ui-section-line-loop");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("drawing.noshape");
    std::fs::copy(concat!(env!("CARGO_MANIFEST_DIR"), "/../ops/tests/fixtures/section-line-loop.noshape"), &path).unwrap();
    let (window, editor) = open_drawing(cx, &path);
    at_rest(cx, window, &editor, "opened");
    let (stored, drawn) = cx.update(|cx| {
        let e = editor.read(cx);
        let v = e.drawing_sheet().views.iter().find(|v| v.cut_anchor.is_some()).expect("a line tied to an edge").id;
        (e.drawing_sheet().section_points(v).unwrap(), e.drawn_sheet().section_points(v).unwrap())
    });
    assert_ne!(stored, drawn, "the line stands off where it is stored");
}

/// Detail circles, broken-out sections and dimensions tied to edges: nothing is computed at rest.
#[gpui::test]
fn details_broken_out_sections_and_dimensions_are_computed_once(cx: &mut TestAppContext) {
    use noshape_model::drawing::ViewKind;
    SUGGESTED.set(true);
    DIMENSIONED.set(true);
    SETUP.set(Some(|ctx, dw| {
        let g = call(ctx, "drawing_get", json!({ "drawing": dw }));
        let named = |n: &str| g["views"].as_array().and_then(|v| v.iter().find(|v| v["orientation"] == n).cloned()).unwrap_or_else(|| panic!("no {n} view"));
        let (front, top) = (named("front"), named("top"));
        call(ctx, "drawing_detail_view", json!({ "drawing": dw, "parent": front["id"], "center": front["position"], "radius": 8, "position": [300, 200] }));
        let c = [top["position"][0].as_f64().unwrap(), top["position"][1].as_f64().unwrap()];
        call(ctx, "drawing_broken_out_section", json!({ "drawing": dw, "points": [[c[0] - 5.0, c[1] - 3.0], [c[0] + 5.0, c[1] - 3.0], [c[0], c[1] + 3.0]], "depth": "3 mm" }));
    }));
    let (window, editor) = drawing(cx, "feel-at-rest");
    DIMENSIONED.set(false);
    at_rest(cx, window, &editor, "opened");
    let detail = cx.update(|cx| editor.read(cx).current_sheet().views.iter().find(|v| matches!(v.kind, ViewKind::Detail { .. })).map(|v| v.id)).expect("the detail");
    let (c, r) = cx.update(|cx| editor.read(cx).detail_grip(detail).map(|(c, r, _)| (c, r))).expect("the circle drawn");
    // (Where no dimension lies over the circle: their texts are as wide as the system's font makes them.)
    let clear = (1..24).map(|k| f64::from(k) * std::f64::consts::TAU / 24.0).map(|a| [c[0] + r * a.cos(), c[1] + r * a.sin()]).find(|p| {
        lit_at(cx, window, &editor, *p);
        cx.update(|cx| editor.read(cx).detail_circle_of(editor.read(cx).hover) == Some(detail))
    });
    click_at(cx, window, &editor, clear.expect("the circle lights somewhere"), Modifiers::default());
    assert_eq!(cx.update(|cx| editor.read(cx).selection.clone()), vec![Sel::DetailCircle(detail)], "the circle's click");
    drag_sheet(cx, window, &editor, c, [c[0] + 5.0, c[1]], |_| {});
    at_rest(cx, window, &editor, "the detail's circle dragged");
    let after = cx.update(|cx| editor.read(cx).detail_grip(detail).map(|(c, _, _)| c)).expect("the circle drawn");
    assert!(after[0] > c[0] + 3.0, "the circle moved: {c:?} {after:?}");
    cx.update(|cx| editor.update(cx, |e, cx| e.doc.update(cx, |d, cx| d.undo(cx))));
    draw(cx, window);
    at_rest(cx, window, &editor, "undone");
    let (w2, again) = reopened(cx, &editor);
    at_rest(cx, w2, &again, "opened again");
}

/// Views that aren't found after they were computed are not computed again and again: what was made is shown.
#[gpui::test]
fn views_not_found_after_their_computation_are_not_computed_again(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-lost-views");
    real_sheet(cx, window, &editor);
    let empty = || std::sync::Arc::new(noshape_model::drawing::views::ViewCache::new());
    let before = cx.update(|cx| editor.update(cx, |e, cx| {
        let n = e.computes;
        e.cache = empty();
        e.refresh(cx);
        // The running computation keeps the cache it started with.
        e.cache = empty();
        n
    }));
    draw(cx, window);
    let (n, views, geoms) = cx.update(|cx| {
        let e = editor.read(cx);
        (e.computes - before, e.current_sheet().real_views().count(), e.geoms.len())
    });
    assert_eq!((n, geoms), (2, views), "once quick, once exact, every view shown");
}

/// Live hm1225-drw-balloondrag (s54-92, two takes): a balloon's leader end stays wherever it is dropped, along its
/// edge, inside a face or beside the part, its number in place and the view too; the end takes the next drag; each drag undone by itself.
#[gpui::test]
fn a_balloons_leader_end_stays_where_it_is_dropped(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    SETUP.set(Some(|ctx, dw| {
        let g = call(ctx, "drawing_get", json!({ "drawing": dw }));
        let num = |v: &Value| v.as_f64().unwrap_or(0.0);
        let long = |e: &Value| (num(&e["b"][0]) - num(&e["a"][0])).hypot(num(&e["b"][1]) - num(&e["a"][1]));
        let edges = g["views"][0]["edges"].as_array().cloned().unwrap_or_default();
        let e = edges.iter().filter(|e| e["type"] == "line").max_by(|a, b| long(a).total_cmp(&long(b))).expect("a view edge");
        let mid = [(num(&e["a"][0]) + num(&e["b"][0])) / 2.0, (num(&e["a"][1]) + num(&e["b"][1])) / 2.0];
        call(ctx, "drawing_callout", json!({ "drawing": dw, "anchor": mid, "position": [mid[0] + 45.0, mid[1] + 45.0], "text": "1" }));
    }));
    let (window, editor) = drawing(cx, "feel-balloon-tip-drag");
    real_sheet(cx, window, &editor);
    let state = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let e = editor.read(cx);
            let a = e.current_sheet().annotations.iter().find(|a| matches!(a.kind, noshape_model::drawing::AnnotationKind::Balloon { .. })).cloned().expect("the balloon");
            let path = e.leader_paths_of(&a).into_iter().next().expect("its leader").1.points;
            let front = e.current_sheet().views[0].id;
            let v = e.built.as_ref().and_then(|b| b.placement(front)).expect("placed").to_sheet([0.0, 0.0]);
            (a, path[path.len() - 1], v)
        })
    };
    let drag = |cx: &mut TestAppContext, from: [f64; 2], to: [f64; 2]| {
        let (p, q) = (at_window(cx, &editor, from), at_window(cx, &editor, to));
        let mut v = VisualTestContext::from_window(window, cx);
        v.simulate_mouse_move(p, None, Modifiers::default());
        v.simulate_mouse_down(p, MouseButton::Left, Modifiers::default());
        for k in [0.3, 0.6, 1.0] {
            v.simulate_mouse_move(p + (q - p) * k, Some(MouseButton::Left), Modifiers::default());
        }
        draw(cx, window);
        assert!(cx.update(|cx| matches!(editor.read(cx).drag, noshape_scene::drawing_tools::Drag::LeaderEnd { .. })), "the leader's end held");
        let mut v = VisualTestContext::from_window(window, cx);
        v.simulate_mouse_up(q, MouseButton::Left, Modifiers::default());
        draw(cx, window);
    };
    let (first, tip, view) = state(cx);
    // Along its edge, off the middle, then into the face; the way in is towards the view's middle.
    let (along, inside) = cx.update(|cx| {
        let e = editor.read(cx);
        let id = first.kind.view().expect("its view");
        let pl = e.built.as_ref().and_then(|b| b.placement(id)).expect("placed");
        let points = e.geoms.get(&id).expect("its geometry").edges.iter().filter(|e| e.visible).flat_map(|e| &e.points).map(|p| pl.to_sheet(*p));
        let c = points.fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |m, p| [m[0].min(p[0]), m[1].min(p[1]), m[2].max(p[0]), m[3].max(p[1])]);
        let mid = [(c[0] + c[2]) / 2.0, (c[1] + c[3]) / 2.0];
        let level = (c[2] - c[0]) * f64::from(u8::from((tip[1] - c[1]).abs() < 0.1 || (tip[1] - c[3]).abs() < 0.1));
        (if level > 0.0 { [tip[0] + level * 0.13, tip[1]] } else { [tip[0], tip[1] + (c[3] - c[1]) * 0.13] }, [tip[0] + (mid[0] - tip[0]) * 0.31, tip[1] + (mid[1] - tip[1]) * 0.31])
    });
    // Beside the part, off every view: straight out from its edge.
    let beside = {
        let out = [tip[0] - inside[0], tip[1] - inside[1]];
        let k = 14.0 / out[0].hypot(out[1]);
        [tip[0] + out[0] * k, tip[1] + out[1] * k]
    };
    assert!(cx.update(|cx| editor.read(cx).any_point(beside)).is_none(), "{beside:?} is off the views");
    let mut from = tip;
    for (what, to) in [("along the edge", along), ("inside the face", inside), ("beside the part", beside), ("back on the edge", along)] {
        drag(cx, from, to);
        let (a, now, v) = state(cx);
        assert!((now[0] - to[0]).hypot(now[1] - to[1]) < 0.75, "{what}: the end at {now:?}, dropped at {to:?}");
        assert_eq!((a.position, v), (first.position, view), "{what}: the number and the view stay");
        let own = first.kind.view().filter(|_| to != beside);
        assert_eq!(a.moves_with_view(), own, "{what}: off every view no view takes it along (live hm1227-drw-calloutbare)");
        from = now;
    }
    let undo = |cx: &mut TestAppContext| {
        cx.update(|cx| editor.update(cx, |e, cx| e.doc.update(cx, |d, cx| d.undo(cx))));
        draw(cx, window);
        state(cx).1
    };
    for (what, to) in [("beside the part", beside), ("inside the face", inside)] {
        let now = undo(cx);
        assert!((now[0] - to[0]).hypot(now[1] - to[1]) < 0.75, "undone: {what} ({now:?})");
    }
    let one = undo(cx);
    assert!((one[0] - along[0]).hypot(one[1] - along[1]) < 0.75, "one undo: back on the edge ({one:?})");
    let two = undo(cx);
    assert!((two[0] - tip[0]).hypot(two[1] - tip[1]) < 1e-6, "two: where it was placed ({two:?})");
}

/// Live hm1225-drw-orddrag s30-s72: one ordinate value pulled outwards takes the whole chain along, held and let go, in
/// one undo step and with nothing left selected; pulled by its line nothing moves.
#[gpui::test]
fn an_ordinate_value_pulled_out_takes_its_chain_along(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    SETUP.set(Some(|ctx, dw| {
        let (a, b) = low_corners(&call(ctx, "drawing_get", json!({ "drawing": dw })));
        call(ctx, "drawing_ordinate", json!({ "drawing": dw, "origin": a, "side": [a[0], a[1] - 10.0], "points": [b] }));
    }));
    let (window, editor) = drawing(cx, "feel-ordinate-pull");
    real_sheet(cx, window, &editor);
    let id = cx.update(|cx| editor.read(cx).current_sheet().annotations.iter().find(|a| matches!(a.kind, noshape_model::drawing::AnnotationKind::OrdinateGroup { .. })).expect("the ordinates").id);
    let values = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let e = editor.read(cx);
            let picks = e.picks_of(Sel::Annotation(id));
            let texts = &e.built.as_ref().expect("built").geometry.texts;
            let mut at: Vec<[f64; 2]> = texts.iter().filter(|t| picks.contains(&t.pick)).map(noshape_model::drawing::font::text_middle).collect();
            at.sort_by(|p, q| p[0].total_cmp(&q[0]));
            at
        })
    };
    let undos = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).doc.read(cx).session.undo_len());
    let moved = |from: &[[f64; 2]], to: &[[f64; 2]], by: f64| from.len() == to.len() && from.iter().zip(to).all(|(p, q)| (p[0] - q[0]).abs() < 1e-3 && (q[1] - p[1] - by).abs() < 0.4);
    let (first, steps) = (values(cx), undos(cx));
    assert_eq!(first.len(), 2, "the zero and one value: {first:?}");
    let value = first[1];
    let mut held = Vec::new();
    drag_sheet(cx, window, &editor, value, [value[0], value[1] - 6.0], |cx| held = values(cx));
    let out = values(cx);
    assert!(moved(&first, &held, -6.0), "held: {first:?} to {held:?}");
    assert!(moved(&first, &out, -6.0), "let go: {first:?} to {out:?}");
    assert_eq!((undos(cx), cx.update(|cx| editor.read(cx).selection.len())), (steps + 1, 0), "one step, nothing selected");
    let line = [value[0], value[1] + 5.0];
    drag_sheet(cx, window, &editor, line, [line[0], line[1] - 5.0], |_| {});
    assert_eq!((values(cx), undos(cx)), (out, steps + 1), "by its line: nothing moves");
    cx.update(|cx| editor.update(cx, |e, cx| e.doc.update(cx, |d, cx| d.undo(cx))));
    draw(cx, window);
    assert_eq!(values(cx), first, "undone");
    // Pulled out and sideways at once only the pulled value goes sideways; the zero's value takes the chain too (live
    // hm1225-drw-orddrag2).
    drag_sheet(cx, window, &editor, value, [value[0] + 5.0, value[1] - 6.0], |_| {});
    let both = values(cx);
    let near = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).abs() < 0.4 && (p[1] - q[1]).abs() < 0.4;
    assert!(near(both[0], [first[0][0], first[0][1] - 6.0]) && near(both[1], [value[0] + 5.0, value[1] - 6.0]), "out and sideways: {first:?} to {both:?}");
    cx.update(|cx| editor.update(cx, |e, cx| e.doc.update(cx, |d, cx| d.undo(cx))));
    draw(cx, window);
    drag_sheet(cx, window, &editor, first[0], [first[0][0], first[0][1] - 6.0], |_| {});
    let by_zero = values(cx);
    assert!(moved(&first, &by_zero, -6.0), "by the zero's value: {first:?} to {by_zero:?}");
    cx.update(|cx| editor.update(cx, |e, cx| e.doc.update(cx, |d, cx| d.undo(cx))));
    draw(cx, window);
    // Wherever on the value the press is, its middle goes to the pointer (live hm1225-drw-orddrag3).
    for off in [2.0, -2.0] {
        drag_sheet(cx, window, &editor, [value[0], value[1] + off], [value[0], value[1] - 9.0], |cx| held = values(cx));
        assert!(moved(&first, &held, -9.0), "pressed {off} mm off its middle, held: {first:?} to {held:?}");
        assert!(moved(&first, &values(cx), -9.0), "pressed {off} mm off its middle: {first:?} to {:?}", values(cx));
        cx.update(|cx| editor.update(cx, |e, cx| e.doc.update(cx, |d, cx| d.undo(cx))));
        draw(cx, window);
    }
    // Within 8 px on the screen of the other value's old level it snaps level with it, held and let go, sideways too, at
    // any zoom (live hm1225-drw-orddrag4, hm1226-drw-orddrag5).
    let zoom = cx.update(|cx| editor.read(cx).zoom);
    let same = |now: &[[f64; 2]]| now.len() == first.len() && now.iter().zip(&first).all(|(p, q)| (p[0] - q[0]).abs() < 1e-6 && (p[1] - q[1]).abs() < 1e-6);
    let mut wrong = Vec::new();
    for zoom in [zoom, zoom / 2.0] {
        cx.update(|cx| editor.update(cx, |e, cx| { e.zoom = zoom; cx.notify() }));
        draw(cx, window);
        for (k, other) in [(1, 0), (0, 1)] {
            // (Sideways too, and at any zoom further than a press may slip: the longer value's middle starts lower, so
            // straight down could end where it began. Off the level outwards only: inwards, at the smaller zoom, the row
            // would pass the view.)
            for (px, side, snaps) in [(7.5, 9.0, true), (-7.5, 9.0, true), (3.0, -9.0, true), (-8.5, 9.0, false), (-9.0, -9.0, false)] {
                let level = first[other][1];
                let to = [first[k][0] + side, level + px / zoom];
                drag_sheet(cx, window, &editor, first[k], to, |cx| held = values(cx));
                let want = if snaps { level } else { to[1] };
                for (when, now) in [("held", held.clone()), ("let go", values(cx))] {
                    if (now[k][1] - want).abs() > 1e-3 || (now[other][1] - first[other][1] - (want - first[k][1])).abs() > 1e-3 {
                        wrong.push(format!("zoom {zoom}, value {k} {px} px off the other's level, {when}: {first:?} to {now:?}, not at {want} with the row"));
                    }
                }
                // (Snapped back to where it was, it left nothing to undo.)
                if !same(&values(cx)) {
                    cx.update(|cx| editor.update(cx, |e, cx| e.doc.update(cx, |d, cx| d.undo(cx))));
                    draw(cx, window);
                }
                assert!(same(&values(cx)), "back where it was: {first:?} to {:?}", values(cx));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Live hm1225-drw-raddrag2 s20-s124: a radius's or a diameter's value taken anywhere moves with the pointer, round the
/// circle and out of it again, and stays where it is let go: no snap to the level.
#[gpui::test]
fn a_radial_dimensions_value_moves_with_the_pointer(cx: &mut TestAppContext) {
    use noshape_model::drawing::{Annotation, AnnotationKind};
    START.set(Some("holes-plate-drawing"));
    SETUP.set(Some(|ctx, dw| {
        let g = call(ctx, "drawing_get", json!({ "drawing": dw }));
        let num = |v: &Value| v.as_f64().unwrap_or(0.0);
        let circle = g["views"].as_array().into_iter().flatten().flat_map(|v| v["edges"].as_array().cloned().unwrap_or_default()).find(|e| e["type"] == "circle").expect("a hole's circle");
        let (cx, cy, r) = (num(&circle["center"][0]), num(&circle["center"][1]), num(&circle["radius"]));
        for (kind, up) in [("diameter", 15.0), ("radius", -15.0)] {
            call(ctx, "drawing_dimension", json!({ "drawing": dw, "kind": kind, "picks": [[cx + r, cy]], "place": [cx + r + 15.0, cy + up] }));
        }
    }));
    let (window, editor) = drawing(cx, "feel-radial-value");
    real_sheet(cx, window, &editor);
    let ids: Vec<(u64, bool)> = cx.update(|cx| {
        let e = editor.read(cx);
        let radial = |a: &Annotation| match a.kind {
            AnnotationKind::RadialDimension { diameter, .. } => Some((a.id, diameter)),
            _ => None,
        };
        e.current_sheet().annotations.iter().filter_map(radial).collect()
    });
    assert_eq!(ids.len(), 2, "a diameter and a radius");
    for (id, diameter) in ids {
        let mid = |cx: &mut TestAppContext| {
            cx.update(|cx| {
                let e = editor.read(cx);
                let picks = e.picks_of(Sel::Annotation(id));
                let b = e.built.as_ref().expect("built");
                noshape_model::drawing::font::text_middle(b.geometry.texts.iter().find(|t| picks.contains(&t.pick)).expect("its value"))
            })
        };
        let hole = cx.update(|cx| {
            let e = editor.read(cx);
            let Some(AnnotationKind::RadialDimension { view, center, .. }) = e.current_sheet().annotations.iter().find(|a| a.id == id).map(|a| a.kind.clone()) else { unreachable!() };
            e.placement(view).expect("its view").to_sheet(center)
        });
        // Grabbed off its middle by `grab`, pulled by `by`.
        let pull = |cx: &mut TestAppContext, grab: [f64; 2], by: [f64; 2]| {
            let was = mid(cx);
            let from = [was[0] + grab[0], was[1] + grab[1]];
            let mut held = was;
            // (The pointer lined up with a point of the view or another annotation takes the value onto that line.)
            let mut lined = from;
            drag_sheet(cx, window, &editor, from, [from[0] + by[0], from[1] + by[1]], |cx| (held, lined) = (mid(cx), cx.update(|cx| editor.read(cx).cursor)));
            let now = mid(cx);
            let by = [0, 1].map(|k| {
                let on = lined[k] - from[k];
                assert!((on - by[k]).abs() < 3.0, "diameter {diameter}: pulled by {by:?}, lined up at {lined:?} from {from:?}");
                on
            });
            for (when, at) in [("held", held), ("let go", now)] {
                assert!((at[0] - was[0] - by[0]).hypot(at[1] - was[1] - by[1]) < 0.4, "diameter {diameter}, pulled by {by:?} from {grab:?}, {when}: {was:?} to {at:?}");
            }
        };
        for (grab, by) in [([0.0, 0.0], [10.0, 1.0]), ([1.5, 0.0], [-10.0, 2.0]), ([-1.5, 0.3], [10.0, -3.0]), ([0.0, 0.0], [-10.0, 5.0])] {
            pull(cx, grab, by);
        }
        let at = mid(cx);
        let across = [hole[0] - 30.0 - at[0], 0.0];
        pull(cx, [0.0, 0.0], across);
        pull(cx, [0.0, 0.0], [-across[0], 0.0]);
    }
}

/// The Reference manager's row says by its icon what the views show: nothing on this document's Main, else a version
/// of this document, with a newer one or not (live ver-linked-selective-update, asm-menu-change-to-version).
#[gpui::test]
fn the_reference_managers_row_marks_a_version_and_a_newer_one(cx: &mut TestAppContext) {
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "ref-manager-mark");
    real_sheet(cx, window, &editor);
    let version = |cx: &mut TestAppContext, name: &str| {
        cx.update(|cx| {
            editor.read(cx).doc.clone().update(cx, |d, _| {
                d.session.create_version(name, "").unwrap();
                d.session.store.list_versions().unwrap().last().unwrap().id.to_string()
            })
        })
    };
    let mark = |cx: &mut TestAppContext| {
        cx.update(|cx| editor.update(cx, |e, cx| e.open_change_to_version(cx)));
        draw(cx, window);
        let shown = VisualTestContext::from_window(window, cx).debug_bounds("rm-mark-0").is_some();
        let tip = cx.update(|cx| editor.read(cx).ref_manager.as_ref().unwrap().docs[0].mark().map(|m| m.tip()));
        assert_eq!(shown, tip.is_some());
        tip
    };
    let v1 = version(cx, "V1");
    assert_eq!(mark(cx), None, "Main ⇨ V1");
    cx.update(|cx| {
        editor.update(cx, |e, _| {
            for v in e.drawing.sheets.iter_mut().flat_map(|s| s.views.iter_mut()).filter(|v| matches!(v.kind, noshape_model::drawing::ViewKind::Base { .. })) {
                v.pinned = Some(noshape_model::drawing::PinnedVersion { id: v1.clone(), name: "V1".into(), locked: false });
            }
        })
    });
    assert_eq!(mark(cx), Some("Versioned reference from current document"));
    version(cx, "V2");
    assert_eq!(mark(cx), Some("Versioned reference from current document with newer version"));
    // At the document's Start the row is still this document's, and its workspace can be chosen again.
    cx.update(|cx| editor.update(cx, |e, cx| {
        let doc = e.ref_manager.as_ref().unwrap().docs[0].clone();
        let (name, start) = doc.choices.last().unwrap().clone();
        e.update_reference(&doc, &start, &name, cx);
        e.open_change_to_version(cx);
        let docs = &e.ref_manager.as_ref().unwrap().docs;
        assert_eq!((docs.len(), docs[0].path.is_none(), docs[0].current.as_str()), (1, true, "Start"));
        let (doc, main) = (docs[0].clone(), docs[0].choices[0].clone());
        e.update_reference(&doc, &main.1, &main.0, cx);
        assert!(e.drawing_sheet().views.iter().all(|v| v.pinned.is_none()), "back to the workspace");
    }));
}

/// Live hm1228-drw-tworefs (two takes): with every view at a version, a part inserted again is the part as it is now,
/// in a row of its own above the version's.
#[gpui::test]
fn a_view_inserted_beside_views_at_a_version_shows_the_part_as_it_is_now(cx: &mut TestAppContext) {
    use noshape_model::drawing::ViewKind;
    use noshape_ops::workspace_update::{OwnState, own_views_to};
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "insert-beside-version");
    real_sheet(cx, window, &editor);
    let (source, orientation, part) = cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let id = e.doc.update(cx, |d, _| {
                d.session.create_version("VD", "").unwrap();
                d.session.store.list_versions().unwrap().last().unwrap().id.to_string()
            });
            let to = OwnState::Version(noshape_model::drawing::PinnedVersion { id, name: "VD".into(), locked: false });
            let own = e.doc.read(cx).session.path.clone();
            e.edit("Change to version : VD", cx, |d| _ = own_views_to(d, &own, &to));
            e.ensure_sources(false, cx);
            let base = e.current_sheet().views.iter().find_map(|v| match &v.kind {
                ViewKind::Base { source, orientation, part, .. } => Some((*source, *orientation, part.clone())),
                _ => None,
            });
            base.expect("a base view")
        })
    });
    geometry_in(cx, window, &editor);
    let before = cx.update(|cx| editor.read(cx).drawing_sheet().views.len());
    let at = empty_sheet_point(cx, window, &editor);
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
        e.set_tool(Tool::InsertView { source, orientation, part }, cx);
        e.cursor = at;
        e.tool_click(w, cx);
        e.set_tool(Tool::Select, cx);
    }))
    .unwrap();
    geometry_in(cx, window, &editor);
    cx.update(|cx| {
        let e = editor.read(cx);
        let s = e.drawing_sheet();
        assert_eq!(s.views.len(), before + 1, "one view more");
        let new = s.views.last().expect("the new view");
        assert!(new.pinned.is_none(), "as it is now: {:?}", new.pinned);
        let rows = e.sheet_references(s, cx);
        assert_eq!(rows.iter().map(|(name, vs)| (name.contains("\u{1}VD"), vs.len())).collect::<Vec<_>>(), [(false, 1), (true, before)], "a row each, the new one on top");
        assert_eq!(rows[0].1[0].id, new.id);
    });
}

/// Live hm0101-drw-pinagain: Pin reference changes its row's icon only, and the same version inserted again is a
/// reference of its own, not pinned, in a row above it. Unpinned again, they are one row.
#[gpui::test]
fn a_pinned_reference_inserted_again_has_a_row_of_its_own(cx: &mut TestAppContext) {
    use noshape_ops::workspace_update::{OwnState, own_views_to};
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "insert-beside-pinned");
    real_sheet(cx, window, &editor);
    cx.update(|cx| {
        editor.update(cx, |e, cx| {
            let id = e.doc.update(cx, |d, _| {
                d.session.create_version("VD", "").unwrap();
                d.session.store.list_versions().unwrap().last().unwrap().id.to_string()
            });
            let to = OwnState::Version(noshape_model::drawing::PinnedVersion { id, name: "VD".into(), locked: false });
            let own = e.doc.read(cx).session.path.clone();
            e.edit("Change to version : VD", cx, |d| _ = own_views_to(d, &own, &to));
            e.ensure_sources(false, cx);
            if !e.sheets_open {
                e.toggle_sheets_panel(cx);
            }
        })
    });
    geometry_in(cx, window, &editor);
    let rows = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let e = editor.read(cx);
            let s = e.drawing_sheet();
            let locked = |v: &noshape_model::drawing::DrawingView| noshape_model::drawing::views::root_view(s, v.id).and_then(|r| s.view(r)).and_then(|v| v.pinned.as_ref()).map(|p| p.locked);
            e.sheet_references(s, cx).iter().map(|(name, vs)| (name.contains("\u{1}VD"), vs.len(), locked(&vs[0]))).collect::<Vec<_>>()
        })
    };
    let before = cx.update(|cx| editor.read(cx).drawing_sheet().views.len());
    assert_eq!(rows(cx), [(true, before, Some(false))]);
    let reference = cx.update(|cx| {
        let s = editor.read(cx).drawing_sheet();
        Reference::of(s, s.views[0].id).expect("its reference")
    });
    cx.update(|cx| editor.update(cx, |e, cx| e.lock_reference(&reference, true, cx)));
    assert_eq!(rows(cx), [(true, before, Some(true))]);
    draw(cx, window);
    let name = cx.update(|cx| {
        let e = editor.read(cx);
        e.sheet_references(e.drawing_sheet(), cx)[0].0.split('\u{1}').next().unwrap().to_string()
    });
    let icon: &'static str = Box::leak(format!("{name}-pinned").into_boxed_str());
    assert!(VisualTestContext::from_window(window, cx).debug_bounds(icon).is_some(), "the pinned version's icon");

    // The Insert view tool takes the one reference the drawing has.
    let at = empty_sheet_point(cx, window, &editor);
    cx.update_window(window, |_, w, cx| editor.update(cx, |e, cx| {
        e.open_insert_panel(cx);
        assert!(matches!(e.tool, Tool::InsertView { .. }), "its source chosen");
        e.cursor = at;
        e.tool_click(w, cx);
        e.set_tool(Tool::Select, cx);
    }))
    .unwrap();
    geometry_in(cx, window, &editor);
    assert_eq!(rows(cx), [(true, 1, Some(false)), (true, before, Some(true))], "the new one on top, not pinned");

    // The row pinned or unpinned last is on top, also once that is undone (live hm0101-drw-pinorder).
    let row = |cx: &mut TestAppContext, n: usize| {
        cx.update(|cx| {
            let e = editor.read(cx);
            let s = e.drawing_sheet();
            Reference::of(s, e.sheet_references(s, cx)[n].1[0].id).expect("its reference")
        })
    };
    let (plain, pinned) = ((true, 1, Some(false)), (true, before, Some(true)));
    let lower = row(cx, 1);
    cx.update(|cx| editor.update(cx, |e, cx| e.lock_reference(&lower, false, cx)));
    assert_eq!(rows(cx), [(true, before + 1, Some(false))], "one reference again");
    cx.update(|cx| editor.update(cx, |e, cx| e.doc.update(cx, |d, cx| d.undo(cx))));
    assert_eq!(rows(cx), [pinned, plain], "the pinned one, back, is on top");
    // A drawing opened anew has the one inserted last on top, whatever was pinned (live hm0101-drw-reopenswap).
    let noted = cx.update(|cx| editor.update(cx, |e, _| std::mem::take(&mut e.refs_changed)));
    assert_eq!(rows(cx), [plain, pinned], "opened anew");
    cx.update(|cx| editor.update(cx, |e, _| e.refs_changed = noted));
    let lower = row(cx, 1);
    cx.update(|cx| editor.update(cx, |e, cx| e.lock_reference(&lower, true, cx)));
    assert_eq!(rows(cx), [(true, before + 1, Some(true))], "both pinned");
    cx.update(|cx| editor.update(cx, |e, cx| e.doc.update(cx, |d, cx| d.undo(cx))));
    assert_eq!(rows(cx), [plain, pinned], "the other, back, is on top");

    // Replace... and Change configuration... of a row leave the other row's views alone (live hm0101-drw-pinreplace2).
    let of_both = [0, 1].map(|n| {
        let of = row(cx, n);
        cx.update(|cx| (of.locked, of.views(&editor.read(cx).drawing).len()))
    });
    let bases = cx.update(|cx| editor.read(cx).drawing_sheet().views.iter().filter(|v| matches!(v.kind, noshape_model::drawing::ViewKind::Base { .. })).count());
    assert_eq!(of_both, [(false, 1), (true, bases - 1)]);
}

/// Live hm1228-drw-panelctl (two takes): a drawing opened in a version is view only. A view is selected but not moved or
/// deleted, a note isn't even selected, no tool starts, the menus have only what reads, and a double click opens the
/// view's or the sheet's properties.
#[gpui::test]
fn a_drawing_in_a_version_is_read_not_edited(cx: &mut TestAppContext) {
    use noshape_model::drawing::{Annotation, AnnotationKind};
    SUGGESTED.set(true);
    let (window, editor) = drawing(cx, "feel-version");
    real_sheet(cx, window, &editor);
    let pl = cx.update(|cx| editor.read(cx).built.as_ref().and_then(|b| b.placements.iter().max_by(|a, b| a.max[1].total_cmp(&b.max[1])).copied())).expect("a view");
    let x = (pl.min[0] + pl.max[0]) / 2.0;
    let top = noshape_scene::drawing_tools::view_frame_box(pl.min, pl.max).1[1];
    let view = [x, (pl.min[1] + pl.max[1]) / 2.0];
    cx.update(|cx| editor.update(cx, |e, cx| {
        e.edit_sheet("Note", cx, |s| s.annotations.push(Annotation { id: 900, kind: AnnotationKind::note("KEEP DRY", 5.0), position: [x, top + 20.0], ..Default::default() }));
    }));
    draw(cx, window);
    let note = (-8..9).map(|i| [x + 3.0, top + 20.0 + f64::from(i)]).find(|p| lit_at(cx, window, &editor, *p) == Some(Sel::Annotation(900))).expect("the note lights in the workspace");
    cx.update(|cx| {
        let doc = editor.read(cx).doc.clone();
        doc.update(cx, |d, cx| {
            let head = d.session.head().unwrap();
            d.session.view_microversion(Some(head)).unwrap();
            d.reloaded(cx);
        })
    });
    draw(cx, window);

    assert_eq!(lit_at(cx, window, &editor, note), None, "a note doesn't light");
    assert!(click_at(cx, window, &editor, note, Modifiers::default()).is_empty(), "a click on a note selects nothing");
    assert_eq!(click_at(cx, window, &editor, view, Modifiers::default()), vec![Sel::View(pl.id)], "a view is selected");
    let before = cx.update(|cx| editor.read(cx).current_sheet().clone());
    cx.update(|cx| editor.update(cx, |e, cx| e.delete_selection(cx)));
    let (from, to) = (at_window(cx, &editor, view), at_window(cx, &editor, [view[0] + 25.0, view[1]]));
    let mut v = VisualTestContext::from_window(window, cx);
    v.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
    v.simulate_mouse_move(from + (to - from) * 0.5, MouseButton::Left, Modifiers::default());
    v.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
    assert!(cx.update(|cx| editor.read(cx).current_sheet() == &before), "nothing follows the drag");
    VisualTestContext::from_window(window, cx).simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
    draw(cx, window);
    assert!(cx.update(|cx| editor.read(cx).current_sheet() == &before), "neither Delete nor the drag changed the sheet");
    cx.update(|cx| editor.update(cx, |e, cx| e.set_tool(Tool::Note, cx)));
    assert!(cx.update(|cx| matches!(editor.read(cx).tool, Tool::Select)), "no tool starts");

    let menu = |cx: &mut TestAppContext, at: [f64; 2]| {
        lit_at(cx, window, &editor, at);
        cx.update(|cx| editor.update(cx, |e, cx| e.context_menu_entries(e.hover, cx)))
            .iter()
            .filter_map(|e| match e {
                MenuEntry::Item { label, .. } | MenuEntry::Submenu(label, _) => Some(label.split('\t').next().unwrap_or_default().to_string()),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(menu(cx, view), ["View properties...", "Select for replication", "Zoom to fit"]);
    let sheets = ["Sheet properties...", "Drawing properties...", "Zoom to fit", "Zoom to window", "Zoom to sheet"];
    assert_eq!(menu(cx, note), sheets, "a note has the sheet's menu");

    // (`os_gap`: the OS's time between the presses, the second handled 450 ms after the first.)
    let double_click = |cx: &mut TestAppContext, at: [f64; 2], os_gap: Option<u32>| {
        let position = at_window(cx, &editor, at);
        cx.executor().advance_clock(std::time::Duration::from_millis(600));
        let executor = cx.executor();
        let mut v = VisualTestContext::from_window(window, cx);
        for click_count in [1, 2] {
            if let Some(gap) = os_gap {
                executor.advance_clock(std::time::Duration::from_millis(if click_count == 2 { 450 } else { 0 }));
                gpui_kit::note_mouse_button_time(MouseButton::Left, true, if click_count == 2 { 1_000 + gap } else { 1_000 });
            }
            v.simulate_event(gpui_kit::MouseDownEvent { button: MouseButton::Left, position, modifiers: Modifiers::default(), click_count, first_mouse: false });
            v.simulate_event(gpui_kit::MouseUpEvent { button: MouseButton::Left, position, modifiers: Modifiers::default(), click_count });
        }
        draw(cx, window);
        cx.update(|cx| editor.update(cx, |e, cx| (e.drop_view_props(cx), e.sheet_props.take().is_some())))
    };
    assert_eq!(double_click(cx, view, None), (true, false), "View properties");
    assert_eq!(double_click(cx, view, Some(150)), (true, false), "a quick double-click handled late");
    assert_eq!(double_click(cx, view, Some(400)), (false, false), "two slow clicks");
    assert_eq!(double_click(cx, note, None), (false, true), "Sheet properties");

    cx.update(|cx| cx.bind_keys([gpui_kit::KeyBinding::new("escape", noshape_app_core::actions::Cancel, Some("Drawing && !Input"))]));
    // Its fields read as disabled: typed text doesn't reach the scale, and Escape closes the panel.
    let _ = window.update(cx, |_, w, cx| editor.update(cx, |e, cx| e.open_sheet_props(0, w, cx)));
    draw(cx, window);
    let scale = |cx: &mut TestAppContext| cx.update(|cx| editor.read(cx).sheet_props.as_ref().map(|p| p.scale.read(cx).value().to_string()));
    let shown = scale(cx);
    assert!(shown.is_some(), "Sheet properties is open");
    VisualTestContext::from_window(window, cx).simulate_input("7");
    assert_eq!(scale(cx), shown, "the scale can't be typed in a version");
    VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
    assert_eq!(scale(cx), None, "Escape closes it");
}
