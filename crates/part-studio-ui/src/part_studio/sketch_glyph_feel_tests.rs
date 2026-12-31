//! A line's constraint glyphs after the pointer leaves it (qa 11-17, the user's flow on c330a760): they linger briefly
//! so the pointer can reach them, then go, with no further pointer move to redraw them away; a glyph's hover reach.

use super::feel::{Pointer, gpu_pointer};
use super::*;
use crate::part_studio::sketch::GLYPH_LINGER;

#[gpui::test]
fn a_left_lines_glyphs_go_when_the_linger_ends(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "glyph-linger", Tool::CornerRect);
    click(cx, window, &view, (500., 300.));
    click(cx, window, &view, (650., 400.));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    // The bottom line's middle on screen.
    let (line, on) = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().expect("sketch mode");
        let data = v.sketch_data(cx).expect("sketch data");
        let vp = v.viewport.read(cx);
        data.sketch
            .entities()
            .filter_map(|e| match data.sketch.curve(e.id) {
                Some(noshape_sketch::Curve2::Line { a, b }) => Some((e.id, vp.project(ed.frame.to_world((a + b) * 0.5))?)),
                _ => None,
            })
            .max_by(|x, y| x.1.y.total_cmp(&y.1.y))
            .expect("a line")
    });
    let pointer = Pointer::new(cx, window, &view);
    pointer.move_to(cx, &view, on);
    assert_eq!(cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().hover), Some(line), "the line lit");
    // Off the line with one pointer event and no time passing; then the linger on the test clock alone.
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_mouse_move(pointer.window_point(cx, on + DVec2::new(0.0, 160.0)), None, Modifiers::default());
    draw(cx, window);
    let lingering = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        v.ui.glyph_linger_task.as_ref().and(v.sketch.as_ref().unwrap().glyph_entity.map(|(e, _)| e))
    });
    assert_eq!(cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().hover), None, "the line let go");
    assert_eq!(lingering(cx), Some(line), "the left line's glyphs linger");
    let redraws = std::rc::Rc::new(std::cell::Cell::new(0));
    let counted = redraws.clone();
    let _watch = cx.update(|cx| cx.observe(&view, move |_, _| counted.set(counted.get() + 1)));
    cx.executor().advance_clock(GLYPH_LINGER - std::time::Duration::from_millis(100));
    cx.run_until_parked();
    assert_eq!(lingering(cx), Some(line), "still there 100 ms before the linger ends");
    cx.executor().advance_clock(std::time::Duration::from_millis(110));
    cx.run_until_parked();
    assert_eq!(lingering(cx), None, "gone when it ends");
    assert!(redraws.get() > 0, "a redraw when the lingering glyphs are due to go");
}

/// Live2 feel-1417 (Show constraints off): a hovered line's glyph row is placed once, ~40 px off the line by the spot
/// where the hover started (not the line's middle), and stays there while the pointer slides along the line; moving
/// straight off the line from that spot reaches its first glyph: the glyph lights and the line stays lit as its partner.
/// Live2 hm1218-hovcomb-sk S5 (s353): Show constraints off, in the isometric view, a line hovered straight at its middle
/// shows its row off the line, clear of the pointer, and the click there selects the line (Length in the Measure).
#[gpui::test]
fn an_isometric_lines_glyph_row_leaves_the_pointer_on_the_line(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "glyph-row-iso", Tool::CornerRect);
    click(cx, window, &view, (450., 300.));
    click(cx, window, &view, (750., 420.));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let vp = cx.update(|cx| view.read(cx).viewport.clone());
    vp.update(cx, |vp, cx| {
        vp.camera.set_view(noshape_render::StandardView::Isometric);
        vp.request_frame(cx);
    });
    draw(cx, window);
    // Each line's middle on screen and its first glyph's constraint (a rectangle's sides: Horizontal / Vertical / Parallel…).
    let lines: Vec<(noshape_sketch::EntityId, DVec2, noshape_sketch::ConstraintId)> = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().expect("sketch mode");
        let data = v.sketch_data(cx).expect("sketch data");
        let vp = v.viewport.read(cx);
        let glyphs = ed.constraint_glyphs(&data);
        data.sketch
            .entities()
            .filter_map(|e| match data.sketch.curve(e.id) {
                Some(noshape_sketch::Curve2::Line { a, b }) => {
                    let first = glyphs.iter().find(|g| g.entity == e.id && !g.on_point && g.offset.is_none())?.constraint;
                    Some((e.id, vp.project(ed.frame.to_world((a + b) / 2.0))?, first))
                }
                _ => None,
            })
            .collect()
    });
    assert!(lines.len() >= 3, "the rectangle's sides with a glyph of their own: {}", lines.len());
    let pointer = Pointer::new(cx, window, &view);
    let mut got = Vec::new();
    for (line, mid, first) in lines {
        pointer.move_to(cx, &view, DVec2::new(1100.0, 700.0));
        pointer.move_to(cx, &view, mid);
        let spot = pointer.window_point(cx, mid);
        let selector: &'static str = Box::leak(format!("glyph-{}-{}", first.0, line.0).into_boxed_str());
        let glyph = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(selector).map(|b| b.center());
        let off = glyph.map(|g| (f32::from(g.x - spot.x).powi(2) + f32::from(g.y - spot.y).powi(2)).sqrt().round());
        pointer.click(cx, &view, mid);
        let selected = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().selection.contains(&line));
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("space");
        got.push((off.is_some_and(|d| (30.0..50.0).contains(&d)), selected, off));
    }
    assert!(got.iter().all(|g| g.0 && g.1), "each side's row 30-50 px off its middle, the click selecting the side: {got:?}");
}

#[gpui::test]
fn a_hovered_lines_glyphs_wait_by_the_pointer(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "glyph-row-at-pointer", Tool::CornerRect);
    click(cx, window, &view, (450., 300.));
    click(cx, window, &view, (750., 420.));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    // The longest line on screen, a quarter along it, its first glyph's constraint and the row's count.
    let (line, on, first, count) = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().expect("sketch mode");
        let data = v.sketch_data(cx).expect("sketch data");
        let vp = v.viewport.read(cx);
        let (id, a, b) = data
            .sketch
            .entities()
            .filter_map(|e| match data.sketch.curve(e.id) {
                Some(noshape_sketch::Curve2::Line { a, b }) => Some((e.id, vp.project(ed.frame.to_world(a))?, vp.project(ed.frame.to_world(b))?)),
                _ => None,
            })
            .max_by(|x, y| (x.2 - x.1).length().total_cmp(&(y.2 - y.1).length()))
            .expect("a line");
        let row: Vec<_> = ed.constraint_glyphs(&data).into_iter().filter(|g| g.entity == id && !g.on_point && g.offset.is_none()).collect();
        (id, a + (b - a) * 0.25, row.first().expect("the line's glyphs").constraint, row.len())
    });
    let pointer = Pointer::new(cx, window, &view);
    pointer.move_to(cx, &view, on);
    assert_eq!(cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().hover), Some(line), "the line lit");
    // The row's first glyph as drawn (window px): by the pointer's spot on the line, not the line's middle.
    let spot = pointer.window_point(cx, on);
    let selector: &'static str = Box::leak(format!("glyph-{}-{}", first.0, line.0).into_boxed_str());
    // (Its margin's centre, half a pixel short of the tile's across while unlit: a fresh margin is a pixel less right.)
    let glyph = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(selector).expect("the line's first glyph shown").center() + gpui_kit::point(px(0.5), px(0.));
    let (dx, dy) = (f32::from(glyph.x - spot.x), f32::from(glyph.y - spot.y));
    assert!(dx.abs() <= 11.0 * count as f32 + 1.0 && (30.0..50.0).contains(&dy.abs()), "the row by the pointer: first glyph {dx:.0}, {dy:.0} px from the pointer's spot");
    // Placed once where the hover starts: sliding 60 px along the line leaves it there (live2 feel-1417 follow-up).
    let (a, b) = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        let data = v.sketch_data(cx).unwrap();
        let vp = v.viewport.read(cx);
        let Some(noshape_sketch::Curve2::Line { a, b }) = data.sketch.curve(line) else { unreachable!() };
        (vp.project(ed.frame.to_world(a)).unwrap(), vp.project(ed.frame.to_world(b)).unwrap())
    });
    let along = (b - a).normalize();
    for i in 1..=6 {
        pointer.move_to(cx, &view, on + along * (10.0 * i as f64));
    }
    let moved = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(selector).expect("the row still shown").center() + gpui_kit::point(px(0.5), px(0.));
    assert!(f32::from(moved.x - glyph.x).abs() < 0.5 && f32::from(moved.y - glyph.y).abs() < 0.5, "the row stays put while the pointer slides along the line: {glyph:?} -> {moved:?}");
    pointer.move_to(cx, &view, on);
    for i in 1..=8 {
        let t = i as f32 / 8.0;
        let at = gpui_kit::point(spot.x + (glyph.x - spot.x) * t, spot.y + (glyph.y - spot.y) * t);
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        vcx.simulate_mouse_move(at, None, Modifiers::default());
        // (Drawn, no time passing: the glyphs' linger runs on the test clock.)
        draw(cx, window);
    }
    let (hovered, lit) = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        let data = v.sketch_data(cx).unwrap();
        (ed.hover_constraint, ed.picked(Some(&data)).contains(&line))
    });
    assert_eq!(hovered, Some(first), "the pointer reached the row's first glyph, by its spot on the line");
    assert!(lit, "the line stays lit as the hovered glyph's partner");
    // Live2 sktools-1118: lit to 14 px from the tile's centre (4 px past its 20 px edge), off at 15–16 when jumped to; a
    // slide holds it 5 px past the edge, not 6 (ev1215-zprobe-perp-c). Straight out from the line, away from the row's
    // other glyphs, at these distances past the tile's centre along the tile's axes: a slide 13, 15, 15.75, 17, then
    // away and a jump back to 15.
    let (ox, oy) = (f32::from(glyph.x - spot.x), f32::from(glyph.y - spot.y));
    let n = ox.abs().max(oy.abs());
    let reach: Vec<(f32, Option<noshape_sketch::ConstraintId>)> = [13.0f32, 15.0, 15.75, 17.0, 60.0, 15.5]
        .into_iter()
        .map(|d| {
            let at = gpui_kit::point(glyph.x + px(ox / n * d), glyph.y + px(oy / n * d));
            let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
            vcx.simulate_mouse_move(at, None, Modifiers::default());
            draw(cx, window);
            (d, cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().hover_constraint))
        })
        .collect();
    assert_eq!(reach, vec![(13.0, Some(first)), (15.0, Some(first)), (15.75, None), (17.0, None), (60.0, None), (15.5, None)], "lit at 13 px, held by the slide to 15, not jumped to at 15.5 (te150e-t7: lit 15 px above the centre)");
}

/// Feel row "Constraint glyphs" (live sketch/28): with Show constraints on, a line's glyphs are 20 px boxes on a 22 px
/// pitch in one row, centred square off the line's middle with a 10 px gap to the tile's nearest corner: 20 px off a
/// level or upright line, 24 off one slanted 40° on screen (live te150h-c7-glyphs, te151-trim-end-hover).
#[gpui::test]
fn a_lines_glyph_row_is_20_px_boxes_22_px_apart_10_px_clear_of_the_line(cx: &mut TestAppContext) {
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "glyph-row-layout", Tool::CornerRect);
    click(cx, window, &view, (450., 300.));
    click(cx, window, &view, (750., 420.));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update(|cx| view.update(cx, |v, cx| {
        v.sketch.as_mut().expect("sketch mode").set_show_constraints(true);
        cx.notify();
    }));
    draw(cx, window);
    // Each line's middle and direction on screen (window px) and its row's glyphs.
    let lines: Vec<(noshape_sketch::EntityId, DVec2, DVec2, Vec<noshape_sketch::ConstraintId>)> = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().expect("sketch mode");
        let data = v.sketch_data(cx).expect("sketch data");
        let vp = v.viewport.read(cx);
        let glyphs = ed.constraint_glyphs(&data);
        data.sketch
            .entities()
            .filter_map(|e| match data.sketch.curve(e.id) {
                Some(noshape_sketch::Curve2::Line { a, b }) => {
                    let (a, b) = (vp.project(ed.frame.to_world(a))?, vp.project(ed.frame.to_world(b))?);
                    let row = glyphs.iter().filter(|g| g.entity == e.id && !g.on_point && g.offset.is_none()).map(|g| g.constraint).collect();
                    Some((e.id, (a + b) * 0.5, (b - a).normalize(), row))
                }
                _ => None,
            })
            .collect()
    });
    assert_eq!(lines.len(), 4, "the rectangle's lines");
    let rows: Vec<usize> = lines.iter().map(|l| l.3.len()).collect();
    assert!(rows.iter().filter(|&&n| n > 0).count() >= 2 && rows.iter().any(|&n| n >= 2), "glyphs per line {rows:?}: two rows shown, one of 2+");
    let pointer_origin = {
        let p = Pointer::new(cx, window, &view);
        p.window_point(cx, DVec2::ZERO)
    };
    let mut wrong = Vec::new();
    for (line, mid, dir, row) in &lines {
        if row.is_empty() {
            continue;
        }
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let boxes: Vec<_> = row
            .iter()
            .map(|c| {
                let selector: &'static str = Box::leak(format!("glyph-{}-{}", c.0, line.0).into_boxed_str());
                vcx.debug_bounds(selector).expect("the glyph drawn")
            })
            .collect();
        let centres: Vec<DVec2> = boxes
            .iter()
            .map(|b| DVec2::new(f64::from(f32::from(b.center().x - pointer_origin.x)), f64::from(f32::from(b.center().y - pointer_origin.y))))
            .collect();
        for b in &boxes {
            // The bounds hold the tile and its clear hover margin (a pixel less on the right).
            let (w, h) = (f32::from(b.size.width) - 2.0 * super::super::GLYPH_MARGIN + 1.0, f32::from(b.size.height) - 2.0 * super::super::GLYPH_MARGIN);
            if (w - 20.0).abs() > 0.5 || (h - 20.0).abs() > 0.5 {
                wrong.push(format!("line {line:?}: a {w} × {h} box, want 20 × 20"));
            }
        }
        let mut xs: Vec<f64> = centres.iter().map(|c| c.x).collect();
        xs.sort_by(f64::total_cmp);
        // (On whole pixels: a pixel either way.)
        if xs.windows(2).any(|w| (w[1] - w[0] - 22.0).abs() > 1.0) || centres.iter().any(|c| (c.y - centres[0].y).abs() > 0.5) {
            wrong.push(format!("line {line:?}: centres {centres:?}, want one row 22 px apart"));
        }
        let off = centres.iter().sum::<DVec2>() / centres.len() as f64 - *mid;
        let want = 10.0 + 10.0 * (dir.x.abs() + row.len() as f64 * dir.y.abs());
        if (off.length() - want).abs() > 1.5 || off.normalize().dot(*dir).abs() > 0.1 {
            wrong.push(format!("line {line:?}: the row's centre {off:?} from its middle, want {want:.1} px square to it"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live fc-1120 (2) (psui recheck 02:44): while a rectangle's corner is dragged no glyph shows, Show constraints on, and
/// the regions lose their grey fill; both come back on release (the fill too: qa FEEL-SKETCH-REGION-FILL-AFTER-DRAG).
#[gpui::test]
fn glyphs_and_the_region_fill_go_while_geometry_is_dragged(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "glyph-drag-hidden", Tool::CornerRect);
    click(cx, window, &view, (450., 300.));
    click(cx, window, &view, (750., 420.));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update(|cx| view.update(cx, |v, cx| {
        v.sketch.as_mut().expect("sketch mode").set_show_constraints(true);
        cx.notify();
    }));
    let shown = |cx: &mut TestAppContext| {
        draw(cx, window);
        let selectors: Vec<&'static str> = cx.update(|cx| {
            let v = view.read(cx);
            let (ed, data) = (v.sketch.as_ref().expect("sketch mode"), v.sketch_data(cx).expect("sketch data"));
            ed.constraint_glyphs(&data).iter().map(|g| &*Box::leak(format!("glyph-{}-{}", g.constraint.0, g.entity.0).into_boxed_str())).collect()
        });
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let glyphs = selectors.into_iter().filter(|s| vcx.debug_bounds(s).is_some()).count();
        // The regions' grey fill in the scene drawn (an invisible pick-only mesh while dragging).
        let filled = cx.update(|cx| {
            let scene = view.read(cx).viewport.read(cx).print_source().1;
            scene.instances.iter().any(|i| i.layer == 9 && !i.pick_only && i.color[3] > 0.0 && matches!(i.drawable, noshape_render::Drawable::Mesh(_)))
        });
        (glyphs, !filled)
    };
    let at_rest = shown(cx);
    let event = |ev: ViewportEvent, cx: &mut TestAppContext| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ev, w, cx);
        }))
        .unwrap();
    };
    let corner = DVec2::new(750., 420.);
    event(ViewportEvent::PointerMove { position: corner, modifiers: Modifiers::default() }, cx);
    event(ViewportEvent::ToolDown { position: corner, modifiers: Modifiers::default(), click_count: 1 }, cx);
    for k in 1..=4 {
        event(ViewportEvent::ToolDrag { position: corner + DVec2::new(5.0, 3.0) * k as f64 }, cx);
    }
    let dragging = shown(cx);
    event(ViewportEvent::ToolUp { position: corner + DVec2::new(20.0, 12.0), modifiers: Modifiers::default() }, cx);
    let released = shown(cx);
    assert!(at_rest.0 > 0 && !at_rest.1, "at rest: {at_rest:?} (glyphs shown, regions unfilled)");
    assert_eq!(dragging, (0, true), "(glyphs shown, regions unfilled) while the corner is dragged");
    assert_eq!(released, (at_rest.0, false), "(glyphs shown, regions unfilled) after the release");
}

/// Live sketch-tool walk 3 (qa FEEL-HOVER-GLYPHS-SECOND-ENTITY), Show constraints off: each hovered edge of a rectangle
/// shows a glyph for every constraint it takes part in, also those drawn on the other line with Show constraints on (the
/// top ⊥ ⫽ —, the right edge its own).
#[gpui::test]
fn a_hovered_line_shows_all_its_constraints(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "glyph-second-entity", Tool::CornerRect);
    click(cx, window, &view, (450., 300.));
    click(cx, window, &view, (750., 420.));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    // Each edge and the constraints with a glyph it takes part in.
    let edges = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().expect("sketch mode");
        let data = v.sketch_data(cx).expect("sketch data");
        let glyphs = ed.constraint_glyphs(&data);
        data.sketch
            .entities()
            .filter(|e| matches!(data.sketch.curve(e.id), Some(noshape_sketch::Curve2::Line { .. })))
            .map(|e| {
                let mine: Vec<_> = glyphs.iter().filter(|g| !g.on_point && data.sketch.constraint(g.constraint).is_some_and(|c| c.kind.entities().contains(&e.id))).map(|g| g.constraint).collect();
                (e.id, mine)
            })
            .collect::<Vec<_>>()
    });
    assert_eq!(edges.len(), 4, "a rectangle");
    assert!(edges.iter().any(|(line, mine)| cx.update(|cx| {
        let glyphs = view.read(cx).sketch.as_ref().unwrap().constraint_glyphs(&view.read(cx).sketch_data(cx).unwrap());
        mine.iter().any(|c| !glyphs.iter().any(|g| g.constraint == *c && g.entity == *line))
    })), "some edge's constraint is drawn on another line with Show constraints on");
    let pointer = Pointer::new(cx, window, &view);
    for (line, mine) in edges {
        // (Over empty graphics below the rectangle, so the last line lets go and its linger ends before the next.)
        pointer.move_to(cx, &view, DVec2::new(200.0, 520.0));
        assert_eq!(cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().hover), None, "nothing lit off the rectangle");
        cx.executor().advance_clock(GLYPH_LINGER + std::time::Duration::from_millis(50));
        cx.run_until_parked();
        // (Read after the clock moved: the new sketch's view turns normal to its plane meanwhile.)
        let on = along_line(cx, &view, line);
        pointer.move_to(cx, &view, on);
        assert_eq!(cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().hover), Some(line), "the line lit");
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let missing: Vec<_> = mine.iter().filter(|c| vcx.debug_bounds(Box::leak(format!("glyph-{}-{}", c.0, line.0).into_boxed_str())).is_none()).collect();
        assert!(missing.is_empty(), "line {line:?}: constraints {missing:?} of {mine:?} not shown");
    }
}

/// Live sketch/11 (qa FEEL-HOVER-GLYPHS-IN-TOOL), Show constraints off: with the Dimension, Extend or Offset tool active
/// a hovered rectangle edge shows only its band, no glyphs.
#[gpui::test]
fn a_tool_hides_a_hovered_lines_glyphs(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "glyph-in-tool", Tool::CornerRect);
    click(cx, window, &view, (450., 300.));
    click(cx, window, &view, (750., 420.));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    // The top edge (highest in the sketch) and its glyphs' selectors.
    let (line, selectors) = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().expect("sketch mode");
        let data = v.sketch_data(cx).expect("sketch data");
        let id = data
            .sketch
            .entities()
            .filter_map(|e| match data.sketch.curve(e.id) {
                Some(noshape_sketch::Curve2::Line { a, b }) => Some((e.id, a.y + b.y)),
                _ => None,
            })
            .max_by(|x, y| x.1.total_cmp(&y.1))
            .expect("a line")
            .0;
        let sel: Vec<&'static str> = ed.focus_glyphs(&data, ed.constraint_glyphs(&data), &[id]).iter().filter(|g| g.entity == id).map(|g| &*Box::leak(format!("glyph-{}-{}", g.constraint.0, g.entity.0).into_boxed_str())).collect();
        (id, sel)
    });
    assert!(!selectors.is_empty(), "the top edge has constraints");
    let pointer = Pointer::new(cx, window, &view);
    for tool in [Tool::Select, Tool::Dimension, Tool::Extend, Tool::Offset] {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(tool, w, cx))).unwrap();
        pointer.move_to(cx, &view, DVec2::new(30.0, 30.0));
        cx.executor().advance_clock(GLYPH_LINGER + std::time::Duration::from_millis(50));
        cx.run_until_parked();
        let on = along_line(cx, &view, line);
        pointer.move_to(cx, &view, on);
        assert_eq!(cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().hover), Some(line), "{tool:?}: the line lit");
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        let shown = selectors.iter().filter(|s| vcx.debug_bounds(s).is_some()).count();
        if tool == Tool::Select {
            assert_eq!(shown, selectors.len(), "no tool: the hovered line's glyphs");
        } else {
            assert_eq!(shown, 0, "{tool:?}: no glyphs on the hovered line");
        }
    }
    // Offset's picked line stays selected under its preview, with no badges (qa FEEL-OFFSET-PREVIEW-LOOK: live none).
    let on = along_line(cx, &view, line);
    pointer.click(cx, &view, on);
    pointer.move_to(cx, &view, DVec2::new(600.0, 200.0));
    cx.executor().advance_clock(GLYPH_LINGER + std::time::Duration::from_millis(50));
    cx.run_until_parked();
    assert!(cx.update(|cx| view.read(cx).sketch.as_ref().is_some_and(|ed| ed.offset_pending.is_some() && ed.selection.contains(&line))), "the line picked for an offset");
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let shown: Vec<_> = selectors.iter().filter(|s| vcx.debug_bounds(s).is_some()).collect();
    let state = cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| format!("hover {:?}, selection {:?}, show {}, glyph_entity {:?}", ed.hover, ed.selection, ed.show_constraints, ed.glyph_entity)));
    assert!(shown.is_empty(), "no glyphs on Offset's picked line: {shown:?} of {selectors:?}; {state:?}");
}

/// 40 % along line `line` on screen, as the view is now (a rectangle's short side is ~38 px: clear of its corners'
/// reach).
fn along_line(cx: &mut TestAppContext, view: &Entity<PartStudioView>, line: noshape_sketch::EntityId) -> DVec2 {
    cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().expect("sketch mode");
        let data = v.sketch_data(cx).expect("sketch data");
        let Some(noshape_sketch::Curve2::Line { a, b }) = data.sketch.curve(line) else { panic!("a line") };
        v.viewport.read(cx).project(ed.frame.to_world(a + (b - a) * 0.4)).expect("on screen")
    })
}

/// Live (behaviours "skasm point glyph placement", qa SKETCH-SELECTED-GLYPH-OFFSET): Show constraints off, a selected
/// corner's glyph sits straight above it, its centre ~40 px up and +4..+9 px right, in screen space; with Show
/// constraints on it keeps its box up-left of the point (behaviours 22938).
#[gpui::test]
fn a_selected_points_glyph_sits_above_it(cx: &mut TestAppContext) {
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "glyph-point-above", Tool::CornerRect);
    click(cx, window, &view, (450., 300.));
    click(cx, window, &view, (750., 420.));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    // A corner (a point with one Coincident glyph) selected, and where it is in viewport px.
    let (corner, at) = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().expect("sketch mode");
        let data = v.sketch_data(cx).expect("sketch data");
        let glyphs = ed.constraint_glyphs(&data);
        let corner = data.sketch.entities().map(|e| e.id).find(|id| glyphs.iter().filter(|g| g.entity == *id && g.on_point).count() == 1).expect("a corner with one glyph");
        let p = data.sketch.point(corner).unwrap();
        (corner, v.viewport.read(cx).project(ed.frame.to_world(p)).unwrap())
    });
    let boxes = |cx: &mut TestAppContext, show: bool| {
        cx.update(|cx| view.update(cx, |v, cx| {
            let ed = v.sketch.as_mut().expect("sketch mode");
            ed.set_show_constraints(show);
            ed.selection = vec![corner];
            ed.cursor = None;
            cx.notify();
        }));
        draw(cx, window);
        cx.update(|cx| view.read(cx).ui.glyph_boxes.iter().filter(|b| b.1 == corner).map(|b| DVec2::new(f64::from(b.2) + 10.0, f64::from(b.3) + 10.0) - at).collect::<Vec<_>>())
    };
    let off = boxes(cx, false);
    assert_eq!(off.len(), 1, "{off:?}");
    assert!((3.0..=9.0).contains(&off[0].x) && (off[0].y + 40.0).abs() <= 1.5, "centred above the point: {off:?}");
    let on = boxes(cx, true);
    assert!(on.iter().any(|c| (c.x + 17.0).abs() <= 1.0 && (c.y + 17.0).abs() <= 1.0), "up-left with Show constraints on: {on:?}");
    // Fixed too: two glyphs in a row centred above it, the corner's Coincident, then the Fix (live (-9, -40), (+13, -40)).
    let fix = cx.update(|cx| view.update(cx, |v, cx| v.with_sketch(cx, |_, data| data.sketch.add_constraint(noshape_sketch::ConstraintKind::Fix { entity: corner }).unwrap()))).expect("in a sketch");
    let two = boxes(cx, false);
    let fix_x = cx.update(|cx| view.read(cx).ui.glyph_boxes.iter().find(|b| b.0 == fix).map(|b| f64::from(b.2) + 10.0 - at.x)).expect("the Fix glyph");
    assert_eq!(two.len(), 2, "{two:?}");
    assert!(two.iter().all(|c| (c.y + 40.0).abs() <= 1.5) && (two[1].x - two[0].x - 22.0).abs() <= 0.5, "a row 22 px apart, 40 px up: {two:?}");
    assert!((-13.0..=-5.0).contains(&two[0].x) && (fix_x - two[1].x).abs() <= 0.5, "Coincident left, Fix right: {two:?}, Fix at {fix_x}");
    // Show constraints on: one strip centred 22 px up-left, its icons 22 px apart, not a second tile further left (live
    // glyph-tiles-1208, the pitch from constraint-glyphs-1209's measured boxes).
    let mut on = boxes(cx, true);
    on.sort_by(|a, b| a.x.total_cmp(&b.x));
    assert!(on.len() == 2 && (on[0] - DVec2::new(-33.0, -22.0)).length() <= 0.5 && (on[1] - DVec2::new(-11.0, -22.0)).length() <= 0.5, "a 2-icon strip at (-22, -22): {on:?}");
}

/// Live glyph-taken-1125 gl5: a lone selected point's glyph sits ~38.5 px from it, at right angles to the line to the
/// pointer, on its upper side (pointer parked at (1700, 950); the points at (604, 574), (1605, 355), (1805, 574)).
#[gpui::test]
fn a_selected_points_glyph_turns_from_the_pointer(cx: &mut TestAppContext) {
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "glyph-point-circle", Tool::Select);
    let (o, dx, dy) = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().screen_map.unwrap());
    let plane = |q: DVec2| o + glam::DMat2::from_cols(dx, dy) * q;
    let a = DVec2::new(450., 300.);
    let t = cx
        .update(|cx| view.update(cx, |v, cx| v.with_sketch(cx, |_, data| {
            let t = data.sketch.add_point(plane(a));
            data.sketch.add_constraint(noshape_sketch::ConstraintKind::Fix { entity: t }).unwrap();
            t
        })))
        .expect("in a sketch");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let at = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        v.viewport.read(cx).project(ed.frame.to_world(v.sketch_data(cx).unwrap().sketch.point(t).unwrap())).unwrap()
    });
    for (pointer, live) in [(DVec2::new(1096., 376.), 15.0), (DVec2::new(95., 595.), 84.0), (DVec2::new(-105., 376.), -77.0)] {
        // (Each a fresh selection: the row keeps the turn it took when it appeared.)
        cx.update(|cx| view.update(cx, |v, cx| {
            v.sketch.as_mut().expect("sketch mode").selection.clear();
            cx.notify();
        }));
        draw(cx, window);
        cx.update(|cx| view.update(cx, |v, cx| {
            let ed = v.sketch.as_mut().expect("sketch mode");
            ed.set_show_constraints(false);
            ed.selection = vec![t];
            ed.cursor = Some(plane(at + pointer));
            cx.notify();
        }));
        draw(cx, window);
        let c = cx.update(|cx| view.read(cx).ui.glyph_boxes.iter().filter(|b| b.1 == t).map(|b| DVec2::new(f64::from(b.2) + 10.0, f64::from(b.3) + 10.0) - at).collect::<Vec<_>>());
        assert_eq!(c.len(), 1, "{c:?}");
        let angle = c[0].x.atan2(-c[0].y).to_degrees();
        assert!((c[0].length() - 38.5).abs() <= 1.5 && (angle - live).abs() <= 6.0, "pointer at {pointer}: {c:?} ({angle:.0}°, live {live}°)");
    }
}

/// Live glyph-taken-1125: two points 9-37 px apart selected (Show constraints off; live: a rectangle's top corners), the
/// first's glyph stays above it, the second's spot is taken and its row goes left, past the first: (-40, -12) px from it.
#[gpui::test]
fn a_second_points_glyph_goes_left_when_its_spot_is_taken(cx: &mut TestAppContext) {
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "glyph-point-taken", Tool::Select);
    // Two fixed points 9 px apart, level on screen (the layout is in screen space).
    let (o, dx, dy) = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().screen_map.unwrap());
    let plane = |q: DVec2| o + glam::DMat2::from_cols(dx, dy) * q;
    let (a1, a2) = (DVec2::new(450., 300.), DVec2::new(459., 300.));
    let (t1, t2) = cx
        .update(|cx| view.update(cx, |v, cx| v.with_sketch(cx, |_, data| {
            let (t1, t2) = (data.sketch.add_point(plane(a1)), data.sketch.add_point(plane(a2)));
            for e in [t1, t2] {
                data.sketch.add_constraint(noshape_sketch::ConstraintKind::Fix { entity: e }).unwrap();
            }
            (t1, t2)
        })))
        .expect("in a sketch");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let (a1, a2) = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        let data = v.sketch_data(cx).unwrap();
        let at = |e| v.viewport.read(cx).project(ed.frame.to_world(data.sketch.point(e).unwrap())).unwrap();
        (at(t1), at(t2))
    });
    assert!((a2.x - a1.x - 9.0).abs() < 1.0 && (a2.y - a1.y).abs() < 1.0, "9 px apart, level: {a1} {a2}");
    cx.update(|cx| view.update(cx, |v, cx| {
        let ed = v.sketch.as_mut().expect("sketch mode");
        ed.set_show_constraints(false);
        ed.selection = vec![t1, t2];
        ed.cursor = None;
        cx.notify();
    }));
    draw(cx, window);
    let centre = |cx: &mut TestAppContext, e, at: DVec2| cx.update(|cx| view.read(cx).ui.glyph_boxes.iter().filter(|b| b.1 == e).map(|b| DVec2::new(f64::from(b.2) + 10.0, f64::from(b.3) + 10.0) - at).collect::<Vec<_>>());
    let (one, two) = (centre(cx, t1, a1), centre(cx, t2, a2));
    assert!(one.len() == 1 && (3.0..=9.0).contains(&one[0].x) && (one[0].y + 40.0).abs() <= 1.5, "the first above its point: {one:?}");
    assert!(two.len() == 1 && (two[0].x + 40.0).abs() <= 1.0 && (two[0].y + 12.0).abs() <= 1.0, "the second at (-40, -12): {two:?}");
    assert!(a2.x + two[0].x < a1.x, "left, past the first point");
}

/// Live2 hm1222-glyphrow (Show constraints off): a level line's row goes beside the walk onto it: moving down left of the
/// pointer, up right of it, along the line centred above; after a jump above, as before.
#[gpui::test]
fn a_level_lines_glyph_row_goes_beside_the_walk_onto_it(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "glyph-row-walked", Tool::Select);
    let (o, dx, dy) = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().screen_map.unwrap());
    let plane = |q: DVec2| o + glam::DMat2::from_cols(dx, dy) * q;
    let line = cx
        .update(|cx| view.update(cx, |v, cx| v.with_sketch(cx, |_, data| {
            let l = data.sketch.add_line(plane(DVec2::new(400., 400.)), plane(DVec2::new(600., 400.)));
            for k in [noshape_sketch::ConstraintKind::Horizontal { a: l, b: None }, noshape_sketch::ConstraintKind::Fix { entity: l }] {
                data.sketch.add_constraint(k).unwrap();
            }
            l
        })))
        .expect("in a sketch");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    // The row's box from the pointer (left, top), its two tiles 42 px wide in all.
    let row = |cx: &mut TestAppContext, step: DVec2| {
        let at = cx.update(|cx| view.update(cx, |v, cx| {
            let ed = v.sketch.as_mut().expect("sketch mode");
            ed.set_show_constraints(false);
            let p = plane(DVec2::new(500., 400.));
            (ed.hover, ed.cursor, ed.glyph_row_at) = (Some(line), Some(p), Some((line, p)));
            let world = ed.frame.to_world(p);
            v.ui.glyph_row_places.insert(line, p);
            v.ui.glyph_row_moves.insert(line, step);
            cx.notify();
            v.viewport.read(cx).project(world).unwrap()
        }));
        draw(cx, window);
        let boxes = cx.update(|cx| view.read(cx).ui.glyph_boxes.iter().filter(|b| b.1 == line).map(|b| DVec2::new(f64::from(b.2), f64::from(b.3)) - at).collect::<Vec<_>>());
        assert_eq!(boxes.len(), 2, "{boxes:?}");
        boxes.into_iter().reduce(DVec2::min).unwrap()
    };
    for (what, step, want) in [
        ("down onto it", DVec2::new(0., 5.), DVec2::new(-71., -10.)),
        ("up onto it", DVec2::new(0., -5.), DVec2::new(29., -10.)),
        ("along it", DVec2::new(5., 0.), DVec2::new(-21., -49.)),
        ("a jump", DVec2::new(0., 100.), DVec2::new(-21., -48.)),
    ] {
        let got = row(cx, step);
        assert!(got.distance(want) < 2.5, "{what}: {got:?}, live {want:?}");
    }
}

/// Live hm1217-recttile2-r s45 (Show constraints off): an upright line clicked by a walk up and left onto it from
/// (+53, +80) has its tile's centre (+34, -23) from the pointer, right of the walk; a right-click there names it.
#[gpui::test]
fn an_upright_lines_glyph_row_goes_beside_the_walk_onto_it(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "glyph-row-walked-upright", Tool::Select);
    let (o, dx, dy) = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().screen_map.unwrap());
    let plane = |q: DVec2| o + glam::DMat2::from_cols(dx, dy) * q;
    let line = cx
        .update(|cx| view.update(cx, |v, cx| v.with_sketch(cx, |_, data| {
            let l = data.sketch.add_line(plane(DVec2::new(500., 300.)), plane(DVec2::new(500., 500.)));
            data.sketch.add_constraint(noshape_sketch::ConstraintKind::Vertical { a: l, b: None }).unwrap();
            l
        })))
        .expect("in a sketch");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let at = cx.update(|cx| view.update(cx, |v, cx| {
        let ed = v.sketch.as_mut().expect("sketch mode");
        ed.set_show_constraints(false);
        let p = plane(DVec2::new(500., 400.));
        (ed.hover, ed.cursor, ed.glyph_row_at) = (Some(line), Some(p), Some((line, p)));
        let world = ed.frame.to_world(p);
        v.ui.glyph_row_places.insert(line, p);
        v.ui.glyph_row_moves.insert(line, DVec2::new(-5.3, -8.0));
        cx.notify();
        v.viewport.read(cx).project(world).unwrap()
    }));
    draw(cx, window);
    let boxes = cx.update(|cx| view.read(cx).ui.glyph_boxes.iter().filter(|b| b.1 == line).map(|b| DVec2::new(f64::from(b.2) + 10.0, f64::from(b.3) + 10.0) - at).collect::<Vec<_>>());
    assert!(boxes.len() == 1 && boxes[0].distance(DVec2::new(34., -23.)) < 3.0, "the tile's centre {boxes:?}, live (34, -23)");
}

/// The hover × state matrix's constraint glyph row (live bundle tokens, live-exploration §1.9): plain white, hovered
/// #fcda7f, selected #fab601 also while hovered; a conflicting one red with a white icon in each state; a Use glyph blue.
/// Live batch 12 (sketch-hover-glyph-states, -defined, -face): no border in any state, a glyph hovered with another
/// selected takes the hover, white whether its sketch is under or fully defined, on a face or a plane alike.
#[test]
fn a_constraint_glyphs_box_takes_its_colour_in_each_state() {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "a_constraint_glyphs_box_takes_its_colour_in_each_state", crate::theme::set_dark) {
        return;
    }
    use crate::part_studio::sketch::constraint_glyph_colors as c;
    let states = [(false, false), (true, false), (false, true), (true, true)];
    for (conflict, external) in [(false, false), (true, false), (false, true)] {
        let [plain, hovered, selected, both] = states.map(|(h, s)| c(conflict, external, s, h).0);
        assert!(plain != hovered && plain != selected && hovered != selected, "over-defined {conflict}, used {external}: {plain:06x} {hovered:06x} {selected:06x}");
        assert_eq!(both, selected, "hovered while selected");
    }
    if noshape_scene::view_look::new_look() {
        return;
    }
    let own: Vec<_> = states.iter().map(|(h, s)| c(false, false, *s, *h)).collect();
    assert_eq!(own, [(0xffffff, 0), (0xfcda7f, 0), (0xfab601, 0), (0xfab601, 0)], "(plain, hovered, selected, sel+hovered)");
    let over: Vec<_> = states.iter().map(|(h, s)| c(true, false, *s, *h)).collect();
    assert_eq!(over, [(0xd66e74, 0xffffff), (0xaa252d, 0xffffff), (0xbd3039, 0xffffff), (0xbd3039, 0xffffff)], "over-defined");
    let used: Vec<_> = states.iter().map(|(h, s)| c(false, true, *s, *h).0).collect();
    assert_eq!(used, [0xdef1fb, 0xb2ddf6, 0x90cef1, 0x90cef1], "a used curve's glyph");
}

/// Live te150h-c7-glyphs / te151-trim-end-hover (Show constraints on): on a level line 2 px past the tile of the upright
/// line crossing it, the upright line's glyph lights, not the level line, and Trim's click there trims nothing;
/// 8 px past the tile the level line lights and the click trims it back to the crossing.
#[gpui::test]
fn a_glyph_tile_lights_2_px_past_its_edge_over_another_line_and_takes_trims_click(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "glyph-margin-over-line", Tool::Line);
    let screen = |cx: &mut TestAppContext, x: f64, y: f64| {
        cx.update(|cx| {
            let v = view.read(cx);
            let ed = v.sketch.as_ref().unwrap();
            v.viewport.read(cx).project(ed.frame.to_world(DVec2::new(x, y) * 1e-3)).unwrap()
        })
    };
    let pointer = Pointer::new(cx, window, &view);
    for (a, b) in [((0., 0.), (50., 0.)), ((30., -10.), (30., 10.))] {
        for (x, y) in [a, b] {
            let at = screen(cx, x, y);
            pointer.move_to(cx, &view, at);
            pointer.click(cx, &view, at);
        }
        keys(cx, window, &["escape"]);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Line, w, cx))).unwrap();
    }
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Trim, w, cx))).unwrap();
    cx.update(|cx| view.update(cx, |v, cx| {
        v.sketch.as_mut().unwrap().set_show_constraints(true);
        cx.notify();
    }));
    draw(cx, window);
    let (level, level_y, upright, crossing) = cx.update(|cx| {
        let data = view.read(cx).sketch_data(cx).unwrap();
        let line = |e: noshape_sketch::EntityId| match data.sketch.curve(e) { Some(noshape_sketch::Curve2::Line { a, b }) => Some((a, b)), _ => None };
        let upright = data.sketch.entities().find(|e| line(e.id).is_some_and(|(a, b)| (a.x - b.x).abs() < 1e-9)).expect("the upright line").id;
        let level = data.sketch.entities().find(|e| e.id != upright && line(e.id).is_some()).expect("the level line").id;
        (level, line(level).unwrap().0.y * 1e3, upright, line(upright).unwrap().0.x * 1e3)
    });
    pointer.settle(cx, &view);
    // The upright line's glyph (Perpendicular to the level line, as drawn in live te150e-t7).
    let (glyph, tile) = cx.update(|cx| view.read(cx).ui.glyph_boxes.iter().find(|b| b.1 == upright).map(|b| (b.0, (f64::from(b.2), f64::from(b.3))))).expect("the upright line's glyph shown");
    let past = |p: DVec2| DVec2::new((tile.0 - p.x).max(p.x - tile.0 - 20.0).max(0.0), (tile.1 - p.y).max(p.y - tile.1 - 20.0).max(0.0)).length();
    // The level line's last points (towards its free end) this far past the tile.
    let on_level = |cx: &mut TestAppContext, gap: f64| {
        (0..=400).rev().map(|i| 30.0 + 20.0 * f64::from(i) / 400.0).map(|x| screen(cx, x, level_y)).find(|p| (past(*p) - gap).abs() < 0.3).unwrap_or_else(|| panic!("no point on the level line {gap} px past the tile {tile:?}"))
    };
    let level_end = |cx: &mut TestAppContext| cx.update(|cx| match view.read(cx).sketch_data(cx).unwrap().sketch.curve(level) { Some(noshape_sketch::Curve2::Line { a, b }) => a.x.max(b.x) * 1e3, _ => f64::NAN });
    let end = level_end(cx);
    let near = on_level(cx, 2.0);
    pointer.move_to(cx, &view, near);
    let lit = cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| (ed.hover_constraint, ed.hover)));
    assert_eq!(lit, Some((Some(glyph), None)), "2 px past the tile, on the level line: the tile lights");
    pointer.click(cx, &view, near);
    assert!((level_end(cx) - end).abs() < 1e-6, "the click on the lit tile trims nothing (level line ends at {} mm, was {end})", level_end(cx));
    let far = on_level(cx, 8.0);
    pointer.move_to(cx, &view, far);
    let lit = cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| ed.hover_constraint));
    assert_eq!(lit, Some(None), "8 px past the tile: no tile lit");
    pointer.click(cx, &view, far);
    assert!((level_end(cx) - crossing).abs() < 1e-3, "the click trims the level line back to the crossing at {crossing} mm (ends at {} mm)", level_end(cx));
}

/// Live glyph-click-line-tool-1209 (sk547-trim-hover-selected): with the Line tool, a click on a lone line's lit
/// Horizontal glyph selects the glyph and starts no line; the next click clears it, and only the line exists.
#[gpui::test]
fn a_line_tools_click_on_a_lit_glyph_selects_it_and_starts_no_line(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "glyph-click-line-tool", Tool::Line);
    let screen = |cx: &mut TestAppContext, x: f64, y: f64| {
        cx.update(|cx| {
            let v = view.read(cx);
            let ed = v.sketch.as_ref().unwrap();
            v.viewport.read(cx).project(ed.frame.to_world(DVec2::new(x, y) * 1e-3)).unwrap()
        })
    };
    let pointer = Pointer::new(cx, window, &view);
    for (x, y) in [(5., 5.), (25., 5.)] {
        let at = screen(cx, x, y);
        pointer.move_to(cx, &view, at);
        pointer.click(cx, &view, at);
    }
    keys(cx, window, &["escape"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Line, w, cx))).unwrap();
    cx.update(|cx| view.update(cx, |v, cx| {
        v.sketch.as_mut().unwrap().set_show_constraints(true);
        cx.notify();
    }));
    draw(cx, window);
    pointer.settle(cx, &view);
    let lines = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line).count());
    let (glyph, tile) = cx.update(|cx| view.read(cx).ui.glyph_boxes.first().map(|b| (b.0, DVec2::new(f64::from(b.2) + 10.0, f64::from(b.3) + 10.0)))).expect("the line's glyph shown");
    pointer.move_to(cx, &view, tile);
    assert_eq!(cx.update(|cx| view.read(cx).sketch.as_ref().and_then(|ed| ed.hover_constraint)), Some(glyph), "the glyph lights");
    pointer.click(cx, &view, tile);
    let state = cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| (ed.selected_constraints.clone(), ed.mid_draw())));
    assert_eq!(state, Some((vec![glyph], false)), "the glyph selected, no line started");
    let at = screen(cx, 15.0, 15.0);
    pointer.move_to(cx, &view, at);
    pointer.click(cx, &view, at);
    assert_eq!(lines(cx), 1, "only the line");
}

/// Live te150-trim-arc (Show constraints on): an arc from the Origin with a line across it started on the arc's centre;
/// on the arc 2 px right of that Coincident's tile (on its leader, up left of the centre) the tile lights and Trim's
/// click there trims nothing.
#[gpui::test]
fn a_glyph_tile_lights_2_px_past_its_edge_over_an_arc_from_the_origin_and_takes_trims_click(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "glyph-margin-over-arc", Tool::Line);
    let screen = |cx: &mut TestAppContext, x: f64, y: f64| {
        cx.update(|cx| {
            let v = view.read(cx);
            let ed = v.sketch.as_ref().unwrap();
            v.viewport.read(cx).project(ed.frame.to_world(DVec2::new(x, y) * 1e-3)).unwrap()
        })
    };
    let pointer = Pointer::new(cx, window, &view);
    // The take's millimetres at its zoom (0.275365 mm a pixel).
    let k = 0.275365 * (screen(cx, 10.0, 0.0) - screen(cx, 0.0, 0.0)).length() / 10.0;
    for (tool, clicks) in [(Tool::Arc3, &[(0., 0.), (20., 0.), (10., 6.)][..]), (Tool::Line, &[(10., -5.), (10., 15.)][..])] {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(tool, w, cx))).unwrap();
        for (x, y) in clicks {
            let at = screen(cx, x / k, y / k);
            pointer.move_to(cx, &view, at);
            pointer.click(cx, &view, at);
        }
        keys(cx, window, &["escape"]);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    }
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Trim, w, cx))).unwrap();
    cx.update(|cx| view.update(cx, |v, cx| {
        v.sketch.as_mut().unwrap().set_show_constraints(true);
        cx.notify();
    }));
    draw(cx, window);
    let (arc, glyph) = cx.update(|cx| {
        let data = view.read(cx).sketch_data(cx).unwrap();
        let arc = data.sketch.entities().find(|e| matches!(data.sketch.curve(e.id), Some(noshape_sketch::Curve2::Arc { .. }))).expect("the arc");
        let centre = arc.center().expect("the arc's centre");
        let glyph = data.sketch.constraints().find(|c| matches!(c.kind, noshape_sketch::ConstraintKind::Coincident { a, b } if a == centre || b == centre)).expect("the line's start on the arc's centre").id;
        (arc.id, glyph)
    });
    let Some(noshape_sketch::Curve2::Arc { center: c, radius: r, end_angle, .. }) = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.curve(arc)) else { panic!("the arc's curve") };
    let shape = |cx: &mut TestAppContext| cx.update(|cx| format!("{:?}", view.read(cx).sketch_data(cx).unwrap().sketch.curve(arc)));
    pointer.settle(cx, &view);
    let tile = cx.update(|cx| view.read(cx).ui.glyph_boxes.iter().find(|b| b.0 == glyph).map(|b| (f64::from(b.2), f64::from(b.3)))).expect("the Coincident's tile shown");
    let past = |p: DVec2| DVec2::new((tile.0 - p.x).max(p.x - tile.0 - 20.0).max(0.0), (tile.1 - p.y).max(p.y - tile.1 - 20.0).max(0.0)).length();
    // Along the arc from its end at the Origin.
    let near = (0..=400).map(|i| end_angle - 1.2 * f64::from(i) / 400.0).map(|a| screen(cx, (c.x + r * a.cos()) * 1e3, (c.y + r * a.sin()) * 1e3)).find(|p| (past(*p) - 2.0).abs() < 0.3).expect("a point on the arc 2 px past the tile");
    let before = shape(cx);
    pointer.move_to(cx, &view, near);
    let lit = cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| (ed.hover_constraint, ed.hover)));
    assert_eq!(lit, Some((Some(glyph), None)), "2 px past the tile, on the arc: the tile lights");
    pointer.click(cx, &view, near);
    assert_eq!(shape(cx), before, "the click on the lit tile trims nothing");
}

/// Live te152-glyph-rim (Show constraints on, no tool): a 5 mm circle at the Origin; on its left rim 1 px and 3 px below
/// its centre's Coincident tile the circle lights, not the tile.
#[gpui::test]
fn a_circles_rim_just_below_its_centres_glyph_lights_the_circle(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "glyph-margin-over-rim", Tool::Line);
    let screen = |cx: &mut TestAppContext, x: f64, y: f64| {
        cx.update(|cx| {
            let v = view.read(cx);
            let ed = v.sketch.as_ref().unwrap();
            v.viewport.read(cx).project(ed.frame.to_world(DVec2::new(x, y) * 1e-3)).unwrap()
        })
    };
    let pointer = Pointer::new(cx, window, &view);
    let k = 0.275365 * (screen(cx, 10.0, 0.0) - screen(cx, 0.0, 0.0)).length() / 10.0;
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Circle, w, cx))).unwrap();
    for (x, y) in [(0., 0.), (5., 0.)] {
        let at = screen(cx, x / k, y / k);
        pointer.move_to(cx, &view, at);
        pointer.click(cx, &view, at);
    }
    keys(cx, window, &["escape", "escape"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update(|cx| view.update(cx, |v, cx| {
        v.sketch.as_mut().unwrap().set_show_constraints(true);
        cx.notify();
    }));
    draw(cx, window);
    let circle = cx.update(|cx| {
        let data = view.read(cx).sketch_data(cx).unwrap();
        data.sketch.entities().find(|e| matches!(data.sketch.curve(e.id), Some(noshape_sketch::Curve2::Circle { .. }))).expect("the circle").id
    });
    let away = screen(cx, 40.0 / k, 30.0 / k);
    pointer.move_to(cx, &view, away);
    pointer.settle(cx, &view);
    for dy in [1.0, 3.0] {
        let at = screen(cx, -5.0 / k, 0.0) + DVec2::new(0.0, dy);
        pointer.move_to(cx, &view, at);
        let lit = cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| (ed.hover_constraint, ed.hover)));
        assert_eq!(lit, Some((None, Some(circle))), "{dy} px below the tile, on the rim: the circle lights");
        pointer.move_to(cx, &view, away);
    }
}

/// Live2 hm1219-pointpick-glyph s192, s280 (Show constraints on): a point's tile stands 17 px up-left of the point between
/// pixels, and it is hit there: 3.6 px right of it the pointer is on its margin.
#[gpui::test]
fn a_points_tile_is_hit_where_it_stands_between_pixels(cx: &mut TestAppContext) {
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "glyph-tile-float", Tool::Point);
    click(cx, window, &view, (450.4, 300.3));
    keys(cx, window, &["escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let (point, fix) = cx
        .update(|cx| {
            view.update(cx, |v, cx| {
                v.with_sketch(cx, |_, data| {
                    let point = data.sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Point && !crate::sketch_mode::is_origin(&data.sketch, e.id)).expect("the point").id;
                    (point, data.sketch.add_constraint(noshape_sketch::ConstraintKind::Fix { entity: point }).unwrap())
                })
            })
        })
        .expect("in a sketch");
    cx.update(|cx| view.update(cx, |v, cx| {
        let ed = v.sketch.as_mut().unwrap();
        ed.set_show_constraints(true);
        ed.cursor = None;
        cx.notify();
    }));
    draw(cx, window);
    let (tile, at) = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        let at = v.viewport.read(cx).project(ed.frame.to_world(v.sketch_data(cx).unwrap().sketch.point(point).unwrap())).unwrap();
        let tile = v.ui.glyph_boxes.iter().find(|b| b.0 == fix).map(|b| DVec2::new(f64::from(b.2), f64::from(b.3))).expect("the Fix tile");
        (tile, at)
    });
    assert!(at.x.fract().abs() > 0.05 || at.y.fract().abs() > 0.05, "the point between pixels: {at:?}");
    assert!((tile - (at - DVec2::splat(27.0))).length() < 0.01, "tile {tile:?}, point {at:?}");
    let mut on_margin = |right: f64| cx.update(|cx| view.read(cx).glyph_margin_under(tile + DVec2::new(right, 10.0), None));
    assert_eq!([23.6, 24.0, 25.0].map(&mut on_margin), [Some(fix), Some(fix), None], "right of the tile's left edge");
}

/// Live2 hm1223-feel-flange s213 (Show constraints on): a slot's row runs under its corner's Coincident, and the pixel right
/// of the Coincident as drawn is on the row's Tangent, though the point's tile stands a fraction of a pixel further right.
#[gpui::test]
fn the_pixel_right_of_a_corners_tile_is_on_the_tile_under_it(cx: &mut TestAppContext) {
    let (_window, view) = sketch_with(cx, "glyph-tile-edge", Tool::Select);
    let (tangent, corner, entity) = (noshape_sketch::ConstraintId(901), noshape_sketch::ConstraintId(902), noshape_sketch::EntityId(903));
    cx.update(|cx| {
        view.update(cx, |v, _| {
            v.ui.glyph_boxes = vec![(tangent, entity, 941.0, 572.0), (corner, entity, 930.02, 565.3)];
            let at = |x: f64| (v.glyph_under(DVec2::new(x, 582.0)).0, v.glyph_margin_under(DVec2::new(x, 582.0), None));
            assert_eq!(at(949.0), (Some(corner), Some(corner)), "the Coincident's last pixel");
            assert_eq!(at(950.0), (Some(tangent), Some(tangent)), "the pixel right of it");
        })
    });
}

/// `build`'s sketch with Show constraints on, no tool and the pointer away: the middle of each tile from the point `build`
/// returns, in px, left to right.
fn tiles_round_a_point(cx: &mut TestAppContext, name: &str, build: impl FnOnce(&mut noshape_sketch::Sketch) -> noshape_sketch::EntityId) -> Vec<DVec2> {
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, name, Tool::Select);
    cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, _| vp.camera.set_view(noshape_render::StandardView::Top));
    let point = cx.update(|cx| view.update(cx, |v, cx| v.with_sketch(cx, |_, data| build(&mut data.sketch)))).expect("in a sketch");
    cx.update(|cx| view.update(cx, |v, cx| {
        let ed = v.sketch.as_mut().unwrap();
        ed.set_show_constraints(true);
        ed.cursor = None;
        cx.notify();
    }));
    draw(cx, window);
    cx.update(|cx| {
        let v = view.read(cx);
        let data = v.sketch_data(cx).unwrap();
        let place = data.sketch.point(point).unwrap();
        let at = v.viewport.read(cx).project(v.sketch.as_ref().unwrap().frame.to_world(place)).unwrap();
        let on = |e| data.sketch.point(e).is_some_and(|q| q.distance(place) < 1e-9);
        let mut tiles = v.ui.glyph_boxes.iter().filter(|b| on(b.1)).map(|b| DVec2::new(f64::from(b.2) + 10.0, f64::from(b.3) + 10.0) - at).collect::<Vec<_>>();
        tiles.sort_by(|a, b| a.x.total_cmp(&b.x));
        let gaps: Vec<_> = tiles.windows(2).map(|w| v.glyph_under(at + (w[0] + w[1]) / 2.0)).collect();
        assert!(gaps.iter().all(|g| *g == (None, true)), "the gaps belong to the strip: {gaps:?}, {tiles:?}, all from the point at {at:?}: {:?}", v.ui.glyph_boxes);
        tiles
    })
}

/// Live constraint-glyphs-1209, cg572-stack-z1's point with two Coincidents and a Fix: three tiles 22 px apart, the middle
/// one 27 px left of and above the point.
#[gpui::test]
fn a_points_three_tiles_stand_22_px_apart(cx: &mut TestAppContext) {
    let tiles = tiles_round_a_point(cx, "glyph-point-row", |sk| {
        let [p, q, r] = [(); 3].map(|_| sk.add_point(DVec2::new(0.012, 0.009)));
        for (a, b) in [(p, q), (p, r)] {
            sk.add_constraint(noshape_sketch::ConstraintKind::Coincident { a, b }).unwrap();
        }
        sk.add_constraint(noshape_sketch::ConstraintKind::Fix { entity: p }).unwrap();
        p
    });
    let live = [-49.0, -27.0, -5.0].map(|x| DVec2::new(x, -27.0));
    assert!(tiles.len() == 3 && tiles.iter().zip(live).all(|(t, l)| (*t - l).length() < 0.05), "{tiles:?}");
}

/// Live2 hm1228-sk-chamfertiles t1: two tiles at each end of a sketch chamfer, 33 and 11 px left of it and 22 above.
#[gpui::test]
fn a_chamfers_end_has_two_tiles(cx: &mut TestAppContext) {
    let tiles = tiles_round_a_point(cx, "glyph-chamfer-end", |sk| {
        let level = sk.add_line(DVec2::new(-0.03, 0.009), DVec2::new(0.012, 0.009));
        let corner = sk.endpoints(level).unwrap().1;
        let top = sk.add_point(DVec2::new(0.012, 0.04));
        sk.add_line_between(corner, top).unwrap();
        sk.chamfer_corner(corner, 0.005, 0.005).unwrap();
        sk.endpoints(level).unwrap().1
    });
    let live = [-33.0, -11.0].map(|x| DVec2::new(x, -22.0));
    assert!(tiles.len() == 2 && tiles.iter().zip(live).all(|(t, l)| (*t - l).length() < 0.05), "{tiles:?}");
}

/// `build`'s sketch with Show constraints on, no tool and the pointer away: the middle of the row of tiles on the curve
/// `build` returns, from the curve's middle in px, how many tiles it has, and whether a press at that middle is a tile's.
fn row_by_a_curve(cx: &mut TestAppContext, name: &str, build: impl FnOnce(&mut noshape_sketch::Sketch) -> noshape_sketch::EntityId) -> (DVec2, usize, bool) {
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, name, Tool::Select);
    cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, _| vp.camera.set_view(noshape_render::StandardView::Top));
    let curve = cx.update(|cx| view.update(cx, |v, cx| v.with_sketch(cx, |_, data| build(&mut data.sketch)))).expect("in a sketch");
    cx.update(|cx| view.update(cx, |v, cx| {
        let ed = v.sketch.as_mut().unwrap();
        ed.set_show_constraints(true);
        ed.cursor = None;
        cx.notify();
    }));
    draw(cx, window);
    cx.update(|cx| {
        let v = view.read(cx);
        let data = v.sketch_data(cx).unwrap();
        let middle = match data.sketch.curve(curve).unwrap() {
            noshape_sketch::Curve2::Line { a, b } => (a + b) / 2.0,
            noshape_sketch::Curve2::Arc { center, radius, start_angle, end_angle } => center + DVec2::from_angle((start_angle + end_angle) / 2.0) * radius,
            other => panic!("a line or an arc: {other:?}"),
        };
        let at = v.viewport.read(cx).project(v.sketch.as_ref().unwrap().frame.to_world(middle)).unwrap();
        let tiles: Vec<DVec2> = v.ui.glyph_boxes.iter().filter(|b| b.1 == curve).map(|b| DVec2::new(f64::from(b.2) + 10.0, f64::from(b.3) + 10.0) - at).collect();
        let row = tiles.iter().copied().sum::<DVec2>() / tiles.len() as f64;
        (row, tiles.len(), v.glyph_margin_under(at, None).is_some())
    })
}

/// Live2 hm1224-ses-arcprofile s170 (both takes, Show constraints on): an arc's rim pressed at its middle, where it faces
/// right with two tiles, is the arc's: the row stands clear of it, as live's rows on a slot's caps do (hm1225-slottiles2). A
/// lone tile by a slanted arc is 24 px off (constraint-glyphs-1209, its Tangent at (17, -17)).
#[gpui::test]
fn an_arcs_row_of_tiles_leaves_its_rim_to_a_press(cx: &mut TestAppContext) {
    let arc = |angle: f64, two: bool| {
        move |sk: &mut noshape_sketch::Sketch| {
            let on = |turn: f64| DVec2::from_angle(angle + turn) * 0.02;
            let arc = sk.add_arc(DVec2::ZERO, on(-1.0), on(1.0));
            sk.add_constraint(noshape_sketch::ConstraintKind::Fix { entity: arc }).unwrap();
            if two {
                let circle = sk.add_circle(DVec2::new(-0.03, 0.0), 0.02);
                sk.add_constraint(noshape_sketch::ConstraintKind::Equal { a: arc, b: circle }).unwrap();
            }
            arc
        }
    };
    let quarter = std::f64::consts::FRAC_PI_4;
    for (name, angle, two, want) in [("right", 0.0, true, DVec2::new(30.0, 0.0)), ("up", 2.0 * quarter, true, DVec2::new(0.0, -20.0)), ("slanted", quarter, false, DVec2::new(17.0, -17.0))] {
        let (row, tiles, on_rim) = row_by_a_curve(cx, &format!("glyph-arc-row-{name}"), arc(angle, two));
        assert_eq!(tiles, 1 + usize::from(two), "{name}");
        assert!((row - want).length() < 1.5, "{name}: the row's middle {row:?}, want {want:?}");
        assert!(!on_rim, "{name}: the rim's middle is the arc's");
    }
}

/// An upright line's row stands clear of it at any count, as an arc's does.
#[gpui::test]
fn an_upright_lines_row_of_tiles_leaves_it_to_a_press(cx: &mut TestAppContext) {
    for tiles in [1, 2, 3] {
        let (row, drawn, on_line) = row_by_a_curve(cx, &format!("glyph-line-row-{tiles}"), |sk| {
            let line = sk.add_line(DVec2::new(0.0, -0.02), DVec2::new(0.0, 0.02));
            sk.add_constraint(noshape_sketch::ConstraintKind::Vertical { a: line, b: None }).unwrap();
            if tiles > 1 {
                sk.add_constraint(noshape_sketch::ConstraintKind::Fix { entity: line }).unwrap();
            }
            if tiles > 2 {
                let other = sk.add_line(DVec2::new(-0.03, 0.0), DVec2::new(-0.03, 0.04));
                sk.add_constraint(noshape_sketch::ConstraintKind::Equal { a: line, b: other }).unwrap();
            }
            line
        });
        assert_eq!(drawn, tiles);
        let want = DVec2::new(10.0 + 10.0 * tiles as f64, 0.0);
        assert!((row - want).length() < 1.5, "{tiles}: the row's middle {row:?}, want {want:?}");
        assert!(!on_line, "{tiles}: the line's middle is the line's");
    }
}

/// Live2 hm1225-rare-edit s115 (both takes, Show constraints on), hm1228-sk-chamfertiles: a sketch chamfer's corner is
/// three points tied by Coincidents, one strip of five tiles; a press on the chamfer line 10 px left of and 8 px above it takes the line.
#[gpui::test]
fn a_chamfers_corner_has_one_strip_clear_of_its_line(cx: &mut TestAppContext) {
    let tiles = tiles_round_a_point(cx, "glyph-chamfer-corner", |sk| {
        let level = sk.add_line(DVec2::new(-0.03, -0.03), DVec2::new(0.05, -0.03));
        let corner = sk.endpoints(level).unwrap().0;
        let top = sk.add_point(DVec2::new(-0.03, 0.05));
        sk.add_line_between(corner, top).unwrap();
        // (Long, so that the two tiles at each of its ends stand clear of the corner's.)
        sk.chamfer_corner(corner, 0.04, 0.04).unwrap();
        corner
    });
    let live: Vec<DVec2> = (0..5).map(|k| DVec2::new(-37.0 - 44.0 + 22.0 * f64::from(k), -37.0)).collect();
    assert!(tiles.len() == 5 && tiles.iter().zip(live).all(|(t, l)| (*t - l).length() < 0.05), "{tiles:?}");
    assert!(tiles.iter().all(|t| (*t - DVec2::new(-9.6, -8.2)).abs().max_element() > 14.5), "no tile where the line is pressed: {tiles:?}");
}

/// Live constraint-glyphs-1209 (Show constraints on): a constraint is drawn once, on its first entity (an Equal of two
/// lines only in the first line's row), and an arc's row is centred 20 px out from its middle along the radius.
#[gpui::test]
fn show_constraints_draws_each_constraint_once_and_an_arcs_row_20_px_out(cx: &mut TestAppContext) {
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "glyph-once-arc", Tool::CornerRect);
    click(cx, window, &view, (450., 300.));
    click(cx, window, &view, (750., 420.));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Arc3, w, cx))).unwrap();
    for at in [(300., 520.), (500., 520.), (400., 480.)] {
        click(cx, window, &view, at);
    }
    keys(cx, window, &["escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let (equal, first, fix, arc) = cx
        .update(|cx| {
            view.update(cx, |v, cx| {
                v.with_sketch(cx, |_, data| {
                    let lines: Vec<_> = data.sketch.entities().filter(|e| matches!(data.sketch.curve(e.id), Some(noshape_sketch::Curve2::Line { .. }))).map(|e| e.id).collect();
                    let arc = data.sketch.entities().find(|e| matches!(data.sketch.curve(e.id), Some(noshape_sketch::Curve2::Arc { .. }))).expect("the arc").id;
                    let equal = data.sketch.add_constraint(noshape_sketch::ConstraintKind::Equal { a: lines[0], b: lines[1] }).unwrap();
                    let fix = data.sketch.add_constraint(noshape_sketch::ConstraintKind::Fix { entity: arc }).unwrap();
                    (equal, lines[0], fix, arc)
                })
            })
        })
        .expect("in a sketch");
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            let ed = v.sketch.as_mut().expect("sketch mode");
            ed.set_show_constraints(true);
            ed.selection.clear();
            ed.cursor = None;
            cx.notify();
        })
    });
    draw(cx, window);
    let boxes = cx.update(|cx| view.read(cx).ui.glyph_boxes.clone());
    let on: Vec<_> = boxes.iter().filter(|b| b.0 == equal).map(|b| b.1).collect();
    assert_eq!(on, vec![first], "the Equal once, on its first line");
    assert!(boxes.iter().any(|b| b.0 == fix && b.1 == arc), "the arc's Fix shown");
    let (mid, out) = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        let data = v.sketch_data(cx).unwrap();
        let Some(noshape_sketch::Curve2::Arc { center, radius, start_angle, end_angle }) = data.sketch.curve(arc) else { panic!("the arc's curve") };
        let a = (start_angle + end_angle) / 2.0;
        let vp = v.viewport.read(cx);
        let m = vp.project(ed.frame.to_world(center + DVec2::new(a.cos(), a.sin()) * radius)).unwrap();
        let c = vp.project(ed.frame.to_world(center)).unwrap();
        (m, (m - c).normalize())
    });
    let row: Vec<_> = boxes.iter().filter(|b| b.1 == arc).map(|b| DVec2::new(f64::from(b.2) + 10.0, f64::from(b.3) + 10.0)).collect();
    let centre = row.iter().copied().sum::<DVec2>() / row.len() as f64;
    let want = mid + out * 20.0;
    assert!((centre - want).length() <= 1.5, "the arc's row centred 20 px out from its middle: {centre:?}, want {want:?} ({row:?})");
}

/// Live2 hm1225-slottiles2 (Show constraints on): a slot's Tangents and Offsets stand inside its caps, the row of two 30 px
/// in from the cap's middle on a level slot, the row of five 60 px. The same on a slot round an arc (hm1230-sk-flangetiles).
#[gpui::test]
fn a_slots_tiles_stand_inside_its_caps(cx: &mut TestAppContext) {
    RENDERING.set(true);
    let rows = slot_rows(cx, "glyph-slot-caps", Tool::Line, &[(400., 300.), (800., 300.)], (600., 300.));
    assert!((rows[0].1 - 30.0).abs() <= 1.5 && (rows[1].1 - 60.0).abs() <= 1.5, "inside the caps: {rows:?}");
    slot_rows(cx, "glyph-arc-slot-caps", Tool::Arc3, &[(300., 520.), (700., 520.), (500., 320.)], (500., 320.));
}

/// The rows of tiles on the caps of a slot round what `tool` draws: how many, how far in from the cap's middle, how far
/// beside its axis.
fn slot_rows(cx: &mut TestAppContext, name: &str, tool: Tool, clicks: &[(f64, f64)], on_path: (f64, f64)) -> Vec<(usize, f64, f64)> {
    let (window, view) = sketch_with(cx, name, tool);
    for at in clicks {
        click(cx, window, &view, *at);
    }
    keys(cx, window, &["escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Slot, w, cx))).unwrap();
    draw(cx, window);
    click(cx, window, &view, on_path);
    click(cx, window, &view, (600., 160.));
    keys(cx, window, &["escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            let ed = v.sketch.as_mut().expect("sketch mode");
            ed.set_show_constraints(true);
            ed.selection.clear();
            ed.cursor = None;
            cx.notify();
        })
    });
    draw(cx, window);
    let mut rows: Vec<(usize, f64, f64)> = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        let data = v.sketch_data(cx).unwrap();
        let on_screen = |p: DVec2| v.viewport.read(cx).project(ed.frame.to_world(p)).unwrap();
        data.sketch
            .entities()
            .filter_map(|e| {
                let noshape_sketch::Curve2::Arc { center, radius, start_angle, end_angle } = data.sketch.curve(e.id)? else { return None };
                let middle = on_screen(center + DVec2::from_angle((start_angle + end_angle) / 2.0) * radius);
                let inwards = (on_screen(center) - middle).normalize();
                let row: Vec<DVec2> = v.ui.glyph_boxes.iter().filter(|b| b.1 == e.id).map(|b| DVec2::new(f64::from(b.2) + 10.0, f64::from(b.3) + 10.0)).collect();
                // (The row starts 10 px a tile left of its place, its tiles 22 px apart: hm1230-sk-flangetiles.)
                let first = row.iter().copied().min_by(|a, b| a.x.total_cmp(&b.x))?;
                let place = first + DVec2::new(10.0 * (row.len() as f64 - 1.0), 0.0) - middle;
                Some((row.len(), place.dot(inwards), place.perp_dot(inwards)))
            })
            .collect()
    });
    rows.sort_by_key(|r| r.0);
    assert_eq!(rows.iter().map(|r| r.0).collect::<Vec<_>>(), [2, 5], "{name}: two Tangents, and two with the three Offsets: {rows:?}");
    assert!(rows.iter().all(|r| r.1 > 15.0 && r.2.abs() <= 1.5), "{name}: inside the caps: {rows:?}");
    rows
}

/// Live2 sc183-arc-hover-1211 (Show constraints off): a hovered arc's row sits ~39 px above the pointer where
/// the hover began, clear of the arc, so a press 5 px from its middle drags the arc (live sc183-fillet-drag-arc s37).
#[gpui::test]
fn a_hovered_arcs_row_sits_above_it_clear_of_a_press_on_it(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "glyph-arc-hover-row", Tool::Arc3);
    for at in [(300., 420.), (500., 420.), (400., 340.)] {
        click(cx, window, &view, at);
    }
    keys(cx, window, &["escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let (fix, arc) = cx
        .update(|cx| {
            view.update(cx, |v, cx| {
                v.with_sketch(cx, |_, data| {
                    let arc = data.sketch.entities().find(|e| matches!(data.sketch.curve(e.id), Some(noshape_sketch::Curve2::Arc { .. }))).expect("the arc").id;
                    (data.sketch.add_constraint(noshape_sketch::ConstraintKind::Fix { entity: arc }).unwrap(), arc)
                })
            })
        })
        .expect("in a sketch");
    let mid = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        let data = v.sketch_data(cx).unwrap();
        let Some(noshape_sketch::Curve2::Arc { center, radius, start_angle, end_angle }) = data.sketch.curve(arc) else { panic!("the arc's curve") };
        let a = (start_angle + end_angle) / 2.0;
        v.viewport.read(cx).project(ed.frame.to_world(center + DVec2::new(a.cos(), a.sin()) * radius)).unwrap()
    });
    let pointer = Pointer::new(cx, window, &view);
    pointer.move_to(cx, &view, mid);
    assert_eq!(cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().hover), Some(arc), "the arc lit");
    draw(cx, window);
    let boxes = cx.update(|cx| view.read(cx).ui.glyph_boxes.clone());
    let b = boxes.iter().find(|b| b.0 == fix && b.1 == arc).expect("the hovered arc's Fix shown");
    let centre = DVec2::new(f64::from(b.2) + 10.0, f64::from(b.3) + 10.0);
    assert!((centre.x - mid.x).abs() <= 5.0 && (centre.y - (mid.y - 39.0)).abs() <= 2.0, "the row ~39 px above the arc's middle: {centre:?} from {mid:?}");
    pointer.move_to(cx, &view, mid + DVec2::new(3.0, -4.0));
    assert_eq!(cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().hover_constraint), None, "5 px off the arc's middle is not the tile's");
}

/// Live2 hm1222-glyphrow2 (Show constraints off): an arc's row goes by the pointer's last move: walked at a slant above
/// it, straight down or up onto the arc level with it. A click hides the row while the pointer stays; leaving and coming
/// back shows it on the selected arc again.
#[gpui::test]
fn an_arcs_glyph_row_goes_by_the_pointers_move_and_shows_on_a_selected_arc_hovered_again(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "glyph-arc-row-walked", Tool::Arc3);
    for at in [(300., 420.), (500., 420.), (400., 340.)] {
        click(cx, window, &view, at);
    }
    keys(cx, window, &["escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let arc = cx
        .update(|cx| view.update(cx, |v, cx| v.with_sketch(cx, |_, data| {
            let arc = data.sketch.entities().find(|e| matches!(data.sketch.curve(e.id), Some(noshape_sketch::Curve2::Arc { .. }))).expect("the arc").id;
            data.sketch.add_constraint(noshape_sketch::ConstraintKind::Fix { entity: arc }).unwrap();
            arc
        })))
        .expect("in a sketch");
    let top = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        let Some(noshape_sketch::Curve2::Arc { center, radius, start_angle, end_angle }) = v.sketch_data(cx).unwrap().sketch.curve(arc) else { panic!("the arc's curve") };
        let a = (start_angle + end_angle) / 2.0;
        v.viewport.read(cx).project(ed.frame.to_world(center + DVec2::new(a.cos(), a.sin()) * radius)).unwrap()
    });
    let pointer = Pointer::new(cx, window, &view);
    let row = |cx: &mut TestAppContext| {
        draw(cx, window);
        cx.update(|cx| view.read(cx).ui.glyph_boxes.iter().find(|b| b.1 == arc).map(|b| DVec2::new(f64::from(b.2) + 10.0, f64::from(b.3) + 10.0)))
    };
    let leave = |cx: &mut TestAppContext, to: DVec2| {
        pointer.move_to(cx, &view, to);
        cx.executor().advance_clock(GLYPH_LINGER + std::time::Duration::from_millis(100));
        cx.run_until_parked();
    };
    // Walks onto the arc's top in 5 px steps, the row's glyph from the pointer where the arc lit.
    for (what, step, want) in [
        ("down", DVec2::new(0., 5.), DVec2::new(-38., -2.)),
        ("up", DVec2::new(0., -5.), DVec2::new(38., -2.)),
        ("down-right", DVec2::new(3.5, 3.5), DVec2::new(4., -38.)),
        ("down-left", DVec2::new(-3.5, 3.5), DVec2::new(-4., -38.)),
    ] {
        leave(cx, top - step * 12.0);
        let lit = (1..=12).map(|k| top - step * f64::from(12 - k)).find(|p| {
            pointer.move_to(cx, &view, *p);
            cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().hover) == Some(arc)
        });
        let lit = lit.unwrap_or_else(|| panic!("{what}: the arc never lit"));
        let got = row(cx).unwrap_or_else(|| panic!("{what}: no row")) - lit;
        assert!(got.distance(want) < 2.5, "{what}: {got:?}, live {want:?}");
    }
    pointer.click(cx, &view, top);
    assert_eq!(row(cx), None, "the clicked arc's row hidden under the pointer");
    leave(cx, top + DVec2::new(150., -150.));
    assert_eq!(row(cx), None, "no row for the selected arc at rest");
    pointer.move_to(cx, &view, top);
    assert!(row(cx).is_some(), "the selected arc hovered again shows its row");
}

/// A point's glyph row (Show constraints off) stays put while the pointer moves about the point and on towards it, so
/// it can be clicked (user 12-17 Sketch 4: a circle centre's glyph ran round it with the pointer, turned from it anew on
/// each frame; Onshape keeps it put).
#[gpui::test]
fn a_points_glyph_stays_put_while_the_pointer_moves(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "glyph-point-stays", Tool::Circle);
    click(cx, window, &view, (450., 300.));
    click(cx, window, &view, (490., 300.));
    let (centre, fix) = cx
        .update(|cx| view.update(cx, |v, cx| v.with_sketch(cx, |_, data| {
            let sk = &mut data.sketch;
            let circle = sk.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Circle).unwrap().id;
            let centre = sk.entity(circle).unwrap().center().unwrap();
            (centre, sk.add_constraint(noshape_sketch::ConstraintKind::Fix { entity: centre }).unwrap())
        })))
        .expect("in a sketch");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.activate_tool(Tool::Select, w, cx);
        v.sketch.as_mut().unwrap().set_show_constraints(false);
        cx.notify();
    })).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let at = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        v.viewport.read(cx).project(ed.frame.to_world(v.sketch_data(cx).unwrap().sketch.point(centre).unwrap())).unwrap()
    });
    let pointer = Pointer::new(cx, window, &view);
    pointer.move_to(cx, &view, at + DVec2::new(200.0, 160.0));
    let tile = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui.glyph_boxes.iter().find(|b| b.0 == fix && b.1 == centre).map(|b| (b.2, b.3)));
    pointer.move_to(cx, &view, at + DVec2::new(6.0, 0.0));
    assert_eq!(cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().hover), Some(centre), "the centre lights");
    let first = tile(cx).expect("the centre's Fix glyph");
    for d in [(0.0, 6.0), (-6.0, 0.0), (0.0, -6.0), (4.0, 4.0), (-4.0, 4.0), (0.0, 0.0)] {
        pointer.move_to(cx, &view, at + DVec2::new(d.0, d.1));
        assert_eq!(tile(cx), Some(first), "the pointer {d:?} px from the centre: the glyph stays put");
    }
    // On to it: still put, and lit under the pointer. (Drawn, no time passing: off the point the row lingers on the
    // test clock, which a loaded machine's waits for the GPU's pick would run out.)
    let on = DVec2::new(f64::from(first.0) + 10.0, f64::from(first.1) + 10.0);
    for i in 1..=8 {
        let to = pointer.window_point(cx, at + (on - at) * (f64::from(i) / 8.0));
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(to, None, Modifiers::default());
        draw(cx, window);
        if i == 4 {
            assert_eq!(tile(cx), Some(first), "half way to it");
        }
    }
    assert_eq!(tile(cx), Some(first), "under the pointer");
    assert_eq!(cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().hover_constraint), Some(fix), "lit under the pointer");
}

/// A circle made concentric to a model edge with the Concentric tool shows the Concentric glyph in its own row, Equal
/// after it, none at its centre nor by the Equal partner, and the row never moves with the pointer (live2 hm1216-gconc,
/// -gconc-glyph, -gon-zd; user 12-17 Sketch 4). Show constraints on: left of the circle at its centre's height, centred
/// 41 and 19 px out from the rim. Off: none at rest nor over the centre.
#[gpui::test]
fn a_circles_concentric_glyph_sits_in_its_row_left_of_it(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, Concentric { circle, centre, partner, concentric, equal }) = concentric_circle(cx, "glyph-circle-row");
    let show = |cx: &mut TestAppContext, on: bool| {
        cx.update(|cx| view.update(cx, |v, cx| {
            v.sketch.as_mut().unwrap().set_show_constraints(on);
            cx.notify();
        }));
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    };
    show(cx, true);
    let at = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        v.viewport.read(cx).project(ed.frame.to_world(v.sketch_data(cx).unwrap().sketch.point(centre).unwrap())).unwrap()
    });
    let rim = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        let Some(noshape_sketch::Curve2::Circle { center, radius }) = v.sketch_data(cx).unwrap().sketch.curve(circle) else { panic!("the circle") };
        v.viewport.read(cx).project(ed.frame.to_world(center - DVec2::X * radius)).unwrap()
    });
    let boxes = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui.glyph_boxes.iter().map(|b| (b.0, b.1, b.2, b.3)).collect::<Vec<_>>());
    let tile = |bs: &[(noshape_sketch::ConstraintId, noshape_sketch::EntityId, f32, f32)], c| bs.iter().find(|b| b.0 == c && b.1 == circle).map(|b| DVec2::new(f64::from(b.2) + 10.0, f64::from(b.3) + 10.0));
    let near = |p: DVec2, q: DVec2, what: &str| assert!((p - q).abs().max_element() <= 1.5, "{what}: centred {p:?}, live {q:?}");
    let pointer = Pointer::new(cx, window, &view);
    pointer.move_to(cx, &view, at + DVec2::new(200.0, 160.0));
    let rest = boxes(cx);
    near(tile(&rest, concentric).expect("Concentric in the circle's row"), rim + DVec2::new(-41.0, 0.0), "Concentric, outer");
    near(tile(&rest, equal).expect("Equal in the circle's row"), rim + DVec2::new(-19.0, 0.0), "Equal, inner");
    assert!(!rest.iter().any(|b| b.1 == centre || b.1 == partner), "none at the centre nor by the Equal partner: {rest:?}");
    for x in [-60.0, -45.0, -40.0, -30.0, -15.0, 0.0, 15.0, 30.0, 40.0, 60.0] {
        pointer.move_to(cx, &view, at + DVec2::new(x, 0.0));
        assert_eq!(boxes(cx), rest, "the pointer {x} px across the centre: the row stays put");
    }
    show(cx, false);
    pointer.move_to(cx, &view, at + DVec2::new(200.0, 160.0));
    wait_until(cx, window, |cx| view.read(cx).ui.glyph_boxes.is_empty());
    pointer.move_to(cx, &view, at);
    assert!(boxes(cx).is_empty(), "none over the centre");
}

/// Show constraints on, a circle's only glyph is centred 18 to 20 px out from its rim (live sk546-drag-equal-circles-rim:
/// the Equal tile stays off the other circle's rim, which a press there drags; cg573-place-curves).
#[gpui::test]
fn a_circles_only_glyph_sits_by_its_rim(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, Concentric { circle, concentric, equal, .. }) = concentric_circle(cx, "glyph-circle-lone");
    cx.update(|cx| view.update(cx, |v, cx| {
        v.with_sketch(cx, |_, d| d.sketch.remove_constraint(concentric));
        v.sketch.as_mut().unwrap().set_show_constraints(true);
        cx.notify();
    }));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let (rim, tile) = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        let Some(noshape_sketch::Curve2::Circle { center, radius }) = v.sketch_data(cx).unwrap().sketch.curve(circle) else { panic!("the circle") };
        let b = v.ui.glyph_boxes.iter().find(|b| b.0 == equal && b.1 == circle).expect("Equal shown");
        (v.viewport.read(cx).project(ed.frame.to_world(center - DVec2::X * radius)).unwrap(), DVec2::new(f64::from(b.2) + 10.0, f64::from(b.3) + 10.0))
    });
    assert!((tile - rim - DVec2::new(-19.0, 0.0)).abs().max_element() <= 1.5, "centred {tile:?}, the rim {rim:?}");
}

/// Live2 hm1216-gsel, Show constraints on: a click selects a glyph without touching the selection; Shift+click on the
/// other replaces it; Delete removes the selected one's constraint, and Equal moves into the
/// Concentric slot; a right-click, unselected or selected, opens the same menu ending in Delete sketch entity.
#[gpui::test]
fn a_circles_glyph_selects_alone_and_delete_removes_its_constraint(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, Concentric { circle, centre, concentric, equal, .. }) = concentric_circle(cx, "glyph-circle-select");
    cx.update(|cx| view.update(cx, |v, cx| {
        v.sketch.as_mut().unwrap().set_show_constraints(true);
        cx.notify();
    }));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let at = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        v.viewport.read(cx).project(ed.frame.to_world(v.sketch_data(cx).unwrap().sketch.point(centre).unwrap())).unwrap()
    });
    let park = at + DVec2::new(200.0, 160.0);
    let pointer = Pointer::new(cx, window, &view);
    pointer.move_to(cx, &view, park);
    let tile = |cx: &mut TestAppContext, c| cx.update(|cx| view.read(cx).ui.glyph_boxes.iter().find(|b| b.0 == c && b.1 == circle).map(|b| DVec2::new(f64::from(b.2) + 10.0, f64::from(b.3) + 10.0)));
    let (c_at, e_at) = (tile(cx, concentric).expect("Concentric shown"), tile(cx, equal).expect("Equal shown"));
    let state = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        (ed.selected_constraints.clone(), ed.selection.is_empty() && ed.model_selection.is_empty())
    });
    pointer.move_to(cx, &view, c_at);
    pointer.click(cx, &view, c_at);
    assert_eq!(state(cx), (vec![concentric], true), "Concentric selected, the selection empty");
    pointer.move_to(cx, &view, e_at);
    assert_eq!(cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().hover_constraint), Some(equal), "Equal lit beside it");
    pointer.move_to(cx, &view, park);
    assert_eq!(state(cx), (vec![concentric], true), "parked");
    pointer.move_to(cx, &view, e_at);
    pointer.click_with(cx, &view, e_at, Modifiers::shift());
    pointer.move_to(cx, &view, park);
    assert_eq!(state(cx), (vec![equal], true), "Shift+click replaces");
    let menu = |cx: &mut TestAppContext| -> Vec<String> {
        pointer.move_to(cx, &view, c_at);
        pointer.right_click(cx, &view, c_at);
        draw(cx, window);
        let got: Vec<String> = cx.update(|cx| view.read(cx).context_menu.as_ref().map(|(_, m, _)| m.read(cx).labels()).unwrap_or_default()).into_iter().filter(|l| l != "———").collect();
        keys(cx, window, &["escape"]);
        got
    };
    let rows = ["Copy sketch", "Show all", "Curve/surface analysis…", "Select", "Select other…", "Zoom to fit", "View normal to sketch plane", "Delete sketch entity"];
    let unselected = menu(cx);
    assert!(unselected.first().is_some_and(|l| l.starts_with("Confirm Sketch")) && unselected[1..] == rows, "unselected: {unselected:?}");
    pointer.move_to(cx, &view, park);
    pointer.move_to(cx, &view, c_at);
    pointer.click(cx, &view, c_at);
    assert_eq!(state(cx).0, vec![concentric], "clicked after the menu");
    assert_eq!(menu(cx), unselected, "selected, the same menu");
    assert_eq!(state(cx).0, vec![concentric], "Escape keeps it selected");
    keys(cx, window, &["delete"]);
    pointer.move_to(cx, &view, park);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let left = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.constraints().map(|c| c.id).filter(|c| [concentric, equal].contains(c)).collect::<Vec<_>>());
    assert_eq!(left, vec![equal], "Concentric deleted, Equal kept");
    let slid = tile(cx, equal).expect("Equal still shown");
    assert!((slid - c_at).abs().max_element() <= 1.0, "Equal in the Concentric slot: {slid:?}, was {c_at:?}");
}

/// Live2 hm1216-goff-place, -goff-del, Show constraints off: a hovered circle's row appears with its glyph nearest the
/// pointer ~40 px off the pointer's last move on its screen-up side (walked in from the left: above; down-left: up-left
/// of it), straight above after a jump; it stays there while the pointer goes to it, a right-click on a glyph opens
/// its menu, a click selects it alone and Delete removes its constraint.
#[gpui::test]
fn a_hovered_circles_row_sits_off_the_pointers_last_move(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view, Concentric { circle, centre, concentric, equal, .. }) = concentric_circle(cx, "glyph-circle-off-row");
    // (Normal to the sketch, as live2 drew: in the isometric view the circle is an ellipse, its rim nearer above.)
    view.update(cx, |v, cx| v.view_normal(cx));
    wait_until(cx, window, |cx| view.read(cx).viewport.read(cx).animation().is_none());
    let (at, r) = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        let data = v.sketch_data(cx).unwrap();
        let Some(noshape_sketch::Curve2::Circle { center, radius }) = data.sketch.curve(circle) else { panic!("the circle") };
        let vp = v.viewport.read(cx);
        let at = vp.project(ed.frame.to_world(data.sketch.point(centre).unwrap())).unwrap();
        (at, (vp.project(ed.frame.to_world(center + DVec2::X * radius)).unwrap() - at).length())
    });
    let pointer = Pointer::new(cx, window, &view);
    let park = at + DVec2::new(300.0, 250.0);
    let row = |cx: &mut TestAppContext| -> (DVec2, DVec2, DVec2) {
        draw(cx, window);
        cx.update(|cx| {
            let v = view.read(cx);
            let ed = v.sketch.as_ref().unwrap();
            let tile = |c| v.ui.glyph_boxes.iter().find(|b| b.0 == c && b.1 == circle).map(|b| DVec2::new(f64::from(b.2) + 10.0, f64::from(b.3) + 10.0));
            let began = v.viewport.read(cx).project(ed.frame.to_world(v.ui.glyph_row_places[&circle])).unwrap();
            (began, tile(concentric).unwrap_or_else(|| panic!("Concentric shown: {:?}, hover {:?}, circle {circle:?}", v.ui.glyph_boxes, ed.hover)), tile(equal).expect("Equal shown"))
        })
    };
    let walk = |cx: &mut TestAppContext, from: DVec2, to: DVec2| {
        pointer.move_to(cx, &view, park);
        wait_until(cx, window, |cx| view.read(cx).ui.glyph_boxes.is_empty());
        for i in 0..=12 {
            pointer.move_to(cx, &view, from + (to - from) * (f64::from(i) / 12.0));
        }
    };
    let near = |p: DVec2, q: DVec2, what: &str| assert!((p - q).abs().max_element() <= 1.5, "{what}: centred {p:?}, expected {q:?}");
    walk(cx, at - DVec2::new(r + 60.0, 0.0), at - DVec2::new(r, 0.0));
    let (p, c, e) = row(cx);
    near(c, p + DVec2::new(-6.0, -40.0), "walked in from the left: Concentric 40 px above");
    near(e, c + DVec2::new(22.0, 0.0), "Equal 22 px on");
    let ne = DVec2::new(1.0, -1.0) * std::f64::consts::FRAC_1_SQRT_2;
    walk(cx, at + ne * (r + 60.0), at + ne * r);
    let (p, c, e) = row(cx);
    near(e, p + DVec2::new(-24.0, -32.5), "walked in down-left: Equal, the nearer, 40 px up-left of the move");
    near(c, e - DVec2::new(22.0, 0.0), "Concentric 22 px further left");
    pointer.move_to(cx, &view, park);
    wait_until(cx, window, |cx| view.read(cx).ui.glyph_boxes.is_empty());
    pointer.move_to(cx, &view, at + DVec2::new(r, 0.0));
    let (p, c, _) = row(cx);
    near(c, p + DVec2::new(0.0, -40.0), "after a jump: straight above");
    walk(cx, at - DVec2::new(r + 60.0, 0.0), at - DVec2::new(r, 0.0));
    let (_, c, e) = row(cx);
    let from = at - DVec2::new(r, 0.0);
    // (Drawn, no time passing: off the rim the row lingers on the test clock.)
    for i in 1..=8 {
        let to = pointer.window_point(cx, from + (c - from) * (f64::from(i) / 8.0));
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(to, None, Modifiers::default());
        draw(cx, window);
    }
    assert_eq!(row(cx).1, c, "the row stays where it appeared");
    pointer.right_click(cx, &view, c);
    draw(cx, window);
    let labels: Vec<String> = cx.update(|cx| view.read(cx).context_menu.as_ref().map(|(_, m, _)| m.read(cx).labels()).unwrap_or_default());
    assert_eq!(labels.last().map(String::as_str), Some("Delete sketch entity"), "the glyph's menu: {labels:?}");
    keys(cx, window, &["escape"]);
    pointer.move_to(cx, &view, c + DVec2::new(1.0, 0.0));
    pointer.move_to(cx, &view, c);
    pointer.click(cx, &view, c);
    let state = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        (ed.selected_constraints.clone(), ed.selection.is_empty() && ed.model_selection.is_empty())
    });
    assert_eq!(state, (vec![concentric], true), "Concentric selected alone, e {e:?}");
    keys(cx, window, &["delete"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let left = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.constraints().map(|c| c.id).filter(|c| [concentric, equal].contains(c)).collect::<Vec<_>>());
    assert_eq!(left, vec![equal], "Concentric deleted");
}

/// Live2 hm1216-gconc's circle: drawn with the Circle tool, made Concentric to a model edge 90 px round, Equal to
/// a circle 250 px right; the Select tool on.
struct Concentric {
    circle: noshape_sketch::EntityId,
    centre: noshape_sketch::EntityId,
    partner: noshape_sketch::EntityId,
    concentric: noshape_sketch::ConstraintId,
    equal: noshape_sketch::ConstraintId,
}

fn concentric_circle(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<PartStudioView>, Concentric) {
    let (window, view) = sketch_with(cx, name, Tool::Circle);
    click(cx, window, &view, (450., 300.));
    click(cx, window, &view, (490., 300.));
    let (o, dx, dy) = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().screen_map.unwrap());
    let plane = |q: DVec2| o + glam::DMat2::from_cols(dx, dy) * q;
    let (circle, centre, partner, concentric, equal) = cx
        .update(|cx| view.update(cx, |v, cx| v.with_sketch(cx, |_, data| {
            let sk = &mut data.sketch;
            let circle = sk.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Circle).unwrap().id;
            let centre = sk.entity(circle).unwrap().center().unwrap();
            let c = sk.point(centre).unwrap();
            let px = |n: f64| (plane(DVec2::new(450. + n, 300.)) - plane(DVec2::new(450., 300.))).length();
            let edge_centre = sk.add_point(c);
            let edge = sk.add_circle_at(edge_centre, px(90.)).unwrap();
            for e in [edge, edge_centre] {
                sk.set_external(e, true).unwrap();
            }
            let concentric = sk.add_constraint(noshape_sketch::ConstraintKind::Concentric { a: circle, b: edge }).unwrap();
            let partner_centre = sk.add_point(plane(DVec2::new(700., 300.)));
            let partner = sk.add_circle_at(partner_centre, px(40.)).unwrap();
            let equal = sk.add_constraint(noshape_sketch::ConstraintKind::Equal { a: circle, b: partner }).unwrap();
            (circle, centre, partner, concentric, equal)
        })))
        .expect("in a sketch");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    (window, view, Concentric { circle, centre, partner, concentric, equal })
}

/// Live2 hm1217-flow s209-s222 (2 takes alike, 3.65 px/mm, Show constraints off): the pointer rests on a dimensioned
/// circle's rim, jumps straight up to 4 px inside the concentric circle's rim, which lights at once and which the
/// click selects.
#[gpui::test]
fn a_jump_from_one_circles_rim_to_the_concentric_ones_picks_that_one(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "rim-to-rim", Tool::Circle);
    cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, cx| {
        vp.camera.set_view(noshape_render::StandardView::Top);
        vp.request_frame(cx);
    });
    draw(cx, window);
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (522., 400.));
    click(cx, window, &view, (500., 400.));
    click(cx, window, &view, (553.2, 361.));
    keys(cx, window, &["escape", "escape"]);
    let circles = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        let d = v.sketch_data(cx).unwrap();
        let mut rims: Vec<_> = d.sketch.entities().filter_map(|e| match d.sketch.curve(e.id) {
            Some(noshape_sketch::Curve2::Circle { center, radius }) => {
                let c = on_screen_in(v, center, cx).unwrap();
                Some((e.id, c, (on_screen_in(v, center + DVec2::X * radius, cx).unwrap() - c).length()))
            }
            _ => None,
        }).collect();
        rims.sort_by(|a, b| a.2.total_cmp(&b.2));
        rims
    });
    let place = |cx: &mut TestAppContext, on: DVec2, text: DVec2| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Dimension, w, cx))).unwrap();
        draw(cx, window);
        click(cx, window, &view, (on.x, on.y));
        click(cx, window, &view, (text.x, text.y));
        keys(cx, window, &["enter", "escape", "escape"]);
    };
    let [(small, at, r), (big, _, rim)] = circles(cx)[..] else { panic!("two circles") };
    let diagonal = DVec2::new(1.0, -1.0).normalize();
    // (Its value ends up 26 px left of and 10 px below the second point, as live's once 10 mm became 12.)
    place(cx, at + diagonal * r, at + DVec2::new(-8.0, -48.8));
    place(cx, at - diagonal * rim, at + DVec2::new(-95.0, 84.0));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.activate_tool(Tool::Select, w, cx);
        v.sketch.as_mut().unwrap().set_show_constraints(false);
    })).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let pointer = Pointer::new(cx, window, &view);
    let hover = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().hover);
    // (Where the dimensions left them.)
    let [(_, at, _), (_, _, rim)] = circles(cx)[..] else { panic!("two circles") };
    pointer.move_to(cx, &view, at + DVec2::new(-128.0, -91.0));
    let first = at + DVec2::new(18.25, -18.5);
    pointer.move_to(cx, &view, first);
    assert_eq!(hover(cx), Some(small), "s211: the inner circle lights");
    let second = DVec2::new(first.x, at.y - ((rim - 4.0).powi(2) - (first.x - at.x).powi(2)).sqrt());
    pointer.move_to(cx, &view, second);
    let dump = cx.update(|cx| {
        let v = view.read(cx);
        let o = v.viewport.read(cx).origin();
        v.ui_pick_dump(gpui_kit::point(o.x + gpui_kit::px(second.x as f32), o.y + gpui_kit::px(second.y as f32)), cx).to_string()
    });
    let boxes: Vec<_> = cx.update(|cx| {
        let (v, vp) = (view.read(cx), view.read(cx).viewport.read(cx));
        let cids = v.sketch_data(cx).unwrap().sketch.constraints().filter(|c| c.kind.is_dimension()).map(|c| c.id).collect::<Vec<_>>();
        cids.into_iter().filter_map(|c| vp.label_middle(crate::part_studio::sketch::dim_label_hit(c))).map(|(m, half)| (second - m, half)).collect()
    });
    assert!(cx.update(|cx| view.read(cx).viewport.read(cx).label_at(second).is_some()), "the pointer in the value's reach (from each value, its half size): {boxes:?}");
    assert_eq!(hover(cx), Some(big), "s217: {:.1} px inside its rim the outer one lights: {dump}", rim - (second - at).length());
    click(cx, window, &view, (second.x, second.y));
    assert_eq!(cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().selection.clone()), vec![big], "s222: the click selects it");
}

/// Live2 hm1217-recttile a1-a3 and d, recttile2-q3 (Show constraints off): a selected line's tile row shows only while
/// the line is hovered; a plain click on a line hides its row while the pointer stays on it, a Shift click keeps the row
/// at rest until something else is hovered.
#[gpui::test]
fn a_selected_lines_tile_row_shows_on_hover_and_a_shift_click_keeps_it(cx: &mut TestAppContext) {
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "tile-row-selected", Tool::CornerRect);
    click(cx, window, &view, (450., 300.));
    click(cx, window, &view, (750., 420.));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    // The bottom, right and top lines' middles on screen.
    let mids: Vec<(noshape_sketch::EntityId, DVec2)> = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().expect("sketch mode");
        let data = v.sketch_data(cx).expect("sketch data");
        let vp = v.viewport.read(cx);
        data.sketch
            .entities()
            .filter_map(|e| match data.sketch.curve(e.id) {
                Some(noshape_sketch::Curve2::Line { a, b }) => Some((e.id, vp.project(ed.frame.to_world((a + b) * 0.5))?)),
                _ => None,
            })
            .collect()
    });
    let pick = |f: &dyn Fn(DVec2, DVec2) -> bool| *mids.iter().find(|m| mids.iter().all(|n| n.0 == m.0 || f(m.1, n.1))).expect("a line");
    let (bottom, right, top) = (pick(&|a, b| a.y > b.y), pick(&|a, b| a.x > b.x), pick(&|a, b| a.y < b.y));
    let pointer = Pointer::new(cx, window, &view);
    let park = top.1 + DVec2::new(400.0, -150.0);
    let rows = |cx: &mut TestAppContext| -> Vec<noshape_sketch::EntityId> {
        draw(cx, window);
        let mut e: Vec<_> = cx.update(|cx| view.read(cx).ui.glyph_boxes.iter().map(|b| b.1).collect());
        e.dedup();
        e
    };
    let rest = |cx: &mut TestAppContext| {
        pointer.move_to(cx, &view, park);
        cx.executor().advance_clock(GLYPH_LINGER + std::time::Duration::from_millis(100));
        cx.run_until_parked();
    };
    pointer.move_to(cx, &view, bottom.1);
    pointer.click(cx, &view, bottom.1);
    assert_eq!(rows(cx), vec![], "a1-click: the clicked line's row hidden under the pointer");
    rest(cx);
    assert_eq!(rows(cx), vec![], "a1-rest: no row for the selected line at rest");
    pointer.move_to(cx, &view, bottom.1);
    assert_eq!(rows(cx), vec![bottom.0], "a1-hov: the hovered selected line's row");
    rest(cx);
    assert_eq!(rows(cx), vec![], "a1-hov-rest");
    pointer.move_to(cx, &view, right.1);
    pointer.click_with(cx, &view, right.1, Modifiers::shift());
    rest(cx);
    assert_eq!(rows(cx), vec![right.0], "a2-rest: the Shift-clicked line's row stays at rest");
    pointer.move_to(cx, &view, top.1);
    assert_eq!(rows(cx), vec![top.0], "a3-hover: another line hovered, its row alone");
    rest(cx);
    assert_eq!(rows(cx), vec![], "the held row gone once something else was hovered");
}

/// Live2 hm1218-glyphs s240 (the user's "a point I can't select", lead 12-18): a circle drawn with its centre snapped
/// onto a model circle's centre (the hole's edge used, reference only, under it): a click on the centre, over the hole,
/// selects the circle's centre point.
#[gpui::test]
fn a_click_on_a_centre_snapped_to_a_model_circles_centre_selects_it(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "snapped-centre-click", Tool::Select);
    let c = DVec2::new(0.005, 0.005);
    let centre = cx
        .update(|cx| view.update(cx, |v, cx| v.with_sketch(cx, |_, data| {
            let sk = &mut data.sketch;
            let hole_centre = sk.add_point(c);
            let hole = sk.add_circle_at(hole_centre, 0.003).unwrap();
            for e in [hole, hole_centre] {
                sk.set_external(e, true).unwrap();
                sk.set_reference_only(e, true).unwrap();
            }
            let centre = sk.add_point(c);
            sk.add_circle_at(centre, 0.005).unwrap();
            sk.add_constraint(noshape_sketch::ConstraintKind::Concentric { a: centre, b: hole }).unwrap();
            centre
        })))
        .expect("in a sketch");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let at = on_screen(cx, &view, c);
    click(cx, window, &view, (at.x, at.y));
    let picked = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().selection.clone());
    assert_eq!(picked, vec![centre], "the circle's centre selected");
}

/// Live2 hm1218-glyphs s270: in a sketch on the part's top seen from below, with no tool, a click on the Origin at the
/// part's corner there (the GPU's pick an edge through it) takes the Origin, not the edge. Seen from above, the part's
/// top hides the Origin: the edge (live dov357-origin-plain-click: the x EDGE).
#[gpui::test]
fn a_click_on_the_origin_at_a_parts_corner_takes_the_origin_unless_the_part_hides_it(cx: &mut TestAppContext) {
    for (view_from, z, origin) in [(noshape_render::StandardView::Bottom, 0.0f32, true), (noshape_render::StandardView::Top, 0.010, false)] {
        let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
        let (window, view) = part_studio_from(cx, if origin { "origin-under-corner-below" } else { "origin-under-corner-above" }, Some(starts["block"].clone()));
        wait_until(cx, window, |cx| view.read(cx).display.bodies.iter().any(|b| b.kind == noshape_model::display::BodyKind::Solid) && !view.read(cx).ui_busy());
        let vp = cx.update(|cx| view.read(cx).viewport.clone());
        vp.update(cx, |vp, cx| {
            let size = vp.size();
            vp.camera.set_view(view_from);
            vp.camera.fit_sphere(glam::DVec3::new(0.020, 0.015, 0.005), 0.040, size.x / size.y);
            vp.request_frame(cx);
        });
        draw(cx, window);
        let top = cx.update(|cx| {
            let v = view.read(cx);
            let (o, d) = v.viewport.read(cx).ray(v.viewport.read(cx).project(glam::DVec3::new(0.020, 0.015, 0.010)).unwrap());
            let faces: Vec<Reference> = noshape_model::interaction::entities_along_ray(&v.display, o, d, 0.0, &|_| false, 8).into_iter().filter(|h| matches!(h.reference, Reference::Face(_))).map(|h| h.reference).collect();
            (if origin { faces.last() } else { faces.first() }).cloned().expect("the top face")
        });
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            v.selection = vec![top];
            v.start_feature("sketch", w, cx);
        }))
        .unwrap();
        draw(cx, window);
        wait_until(cx, window, |cx| view.read(cx).sketch.is_some() && !view.read(cx).ui_busy());
        let (at, edge) = cx.update(|cx| {
            let v = view.read(cx);
            let body = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).unwrap();
            let corner = |p: &[f32; 3]| p[0].abs() < 1e-6 && p[1].abs() < 1e-6 && (p[2] - z).abs() < 1e-6;
            let r = body.edge_refs.iter().zip(&body.mesh.edges).find(|(_, pl)| corner(&pl[0]) || pl.last().is_some_and(corner)).expect("an edge at the corner").0;
            (v.viewport.read(cx).project(glam::DVec3::ZERO).unwrap(), v.built.as_ref().unwrap().picks.ids_for(r).first().copied().expect("the edge is pickable"))
        });
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let vp = v.viewport.clone();
                vp.update(cx, |vp, _| vp.place_pointer(at));
                v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: at, modifiers: Modifiers::default() }, w, cx);
                v.on_viewport_event(&vp, &ViewportEvent::Hover(Some(edge)), w, cx);
                v.on_viewport_event(&vp, &ViewportEvent::ToolDown { position: at, modifiers: Modifiers::default(), click_count: 1 }, w, cx);
                v.on_viewport_event(&vp, &ViewportEvent::ToolUp { position: at, modifiers: Modifiers::default() }, w, cx);
            })
        })
        .unwrap();
        draw(cx, window);
        let got = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().model_selection.clone());
        if origin {
            assert_eq!(got, vec![Reference::Origin], "from below, the Origin, not the edge");
        } else {
            assert!(matches!(got.as_slice(), [Reference::Edge(_)]), "from above, an edge, not the Origin: {got:?}");
        }
    }
}

/// Live2 hm1218-glyphs s177-191 (te150h-c7-glyphs): Show constraints on, a line's tile sits on the right of the line as
/// drawn: above one drawn leftward, below one drawn rightward. A tangent arc from its end adds the Tangent's copy after
/// the Horizontal; a click on the copy selects nothing (not what lies under it), one on the Horizontal selects it.
#[gpui::test]
fn a_lines_tile_sits_right_of_the_line_as_drawn_and_its_copy_selects_nothing(cx: &mut TestAppContext) {
    RENDERING.set(true);
    for (from, to, above) in [((700., 300.), (500., 300.), true), ((500., 300.), (700., 300.), false)] {
        let (window, view) = sketch_with(cx, if above { "line-tile-left" } else { "line-tile-right" }, Tool::Line);
        click(cx, window, &view, from);
        click(cx, window, &view, to);
        keys(cx, window, &["escape"]);
        let line = cx
            .update(|cx| {
                view.update(cx, |v, cx| {
                    v.with_sketch(cx, |_, data| {
                        let sk = &mut data.sketch;
                        let line = sk.entities().find(|e| matches!(sk.curve(e.id), Some(noshape_sketch::Curve2::Line { .. }))).map(|e| e.id)?;
                        if !sk.constraints().any(|c| matches!(c.kind, noshape_sketch::ConstraintKind::Horizontal { b: None, .. })) {
                            sk.add_constraint(noshape_sketch::ConstraintKind::Horizontal { a: line, b: None }).unwrap();
                        }
                        Some(line)
                    })
                })
            })
            .flatten()
            .expect("the line");
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::TangentArc, w, cx))).unwrap();
        click(cx, window, &view, to);
        click(cx, window, &view, (to.0, 400.));
        keys(cx, window, &["escape"]);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        let find = |cx: &mut TestAppContext, f: fn(&noshape_sketch::ConstraintKind) -> bool| {
            cx.update(|cx| view.update(cx, |v, cx| v.with_sketch(cx, |_, data| data.sketch.constraints().find(|c| f(&c.kind)).map(|c| c.id)))).flatten()
        };
        let horizontal = find(cx, |k| matches!(k, noshape_sketch::ConstraintKind::Horizontal { b: None, .. })).expect("the line's Horizontal");
        let tangent = find(cx, |k| matches!(k, noshape_sketch::ConstraintKind::Tangent { .. })).expect("the arc's Tangent");
        cx.update(|cx| {
            view.update(cx, |v, cx| {
                let ed = v.sketch.as_mut().expect("sketch mode");
                ed.set_show_constraints(true);
                ed.selection.clear();
                ed.cursor = None;
                cx.notify();
            })
        });
        draw(cx, window);
        let boxes = cx.update(|cx| view.read(cx).ui.glyph_boxes.clone());
        let row: Vec<_> = boxes.iter().filter(|b| b.1 == line).copied().collect();
        assert_eq!(row.iter().map(|b| b.0).collect::<Vec<_>>(), vec![horizontal, tangent], "the Horizontal, then the Tangent's copy: {boxes:?}");
        assert_eq!(row[0].3 + 10.0 < 300.0, above, "above: {above}, tile at {row:?}");
        let state = |cx: &mut TestAppContext| {
            cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| (ed.selection.clone(), ed.selected_constraints.clone(), ed.model_selection.clone())).unwrap())
        };
        let pointer = Pointer::new(cx, window, &view);
        let at = |b: (noshape_sketch::ConstraintId, noshape_sketch::EntityId, f32, f32)| DVec2::new(f64::from(b.2) + 10.0, f64::from(b.3) + 10.0);
        pointer.move_to(cx, &view, at(row[1]));
        pointer.click(cx, &view, at(row[1]));
        assert_eq!(state(cx), (Vec::new(), Vec::new(), Vec::new()), "the copy selects nothing");
        pointer.move_to(cx, &view, at(row[0]));
        pointer.click(cx, &view, at(row[0]));
        assert_eq!(state(cx), (Vec::new(), vec![horizontal], Vec::new()), "the Horizontal selected, nothing else");
    }
}

/// Live2 hm1219-hovcomb354 (Show constraints off, in iso): a hovered corner's row sits ~42 px up-right of it (b, c:
/// centres (+22, -36), (+23, -35)), never over its line; a corner only passed over
/// on a walk leaves no row behind (a), one rested on does.
#[gpui::test]
fn a_corners_row_in_iso_sits_up_right_and_a_passed_corner_leaves_none(cx: &mut TestAppContext) {
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "glyph-corner-iso", Tool::CornerRect);
    click(cx, window, &view, (450., 300.));
    click(cx, window, &view, (750., 420.));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let vp = cx.update(|cx| view.read(cx).viewport.clone());
    vp.update(cx, |vp, cx| {
        vp.camera.set_view(noshape_render::StandardView::Isometric);
        vp.request_frame(cx);
    });
    draw(cx, window);
    let (corner, p, at) = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().expect("sketch mode");
        let data = v.sketch_data(cx).expect("sketch data");
        let glyphs = ed.constraint_glyphs(&data);
        let corner = data.sketch.entities().map(|e| e.id).find(|id| glyphs.iter().filter(|g| g.entity == *id && g.on_point).count() == 1).expect("a corner with one glyph");
        let p = data.sketch.point(corner).unwrap();
        (corner, p, v.viewport.read(cx).project(ed.frame.to_world(p)).unwrap())
    });
    cx.update(|cx| view.update(cx, |v, cx| {
        let ed = v.sketch.as_mut().expect("sketch mode");
        ed.set_show_constraints(false);
        ed.selection.clear();
        ed.hover = Some(corner);
        ed.cursor = Some(p + DVec2::new(ed.world_per_px * 5.0, 0.0));
        cx.notify();
    }));
    draw(cx, window);
    let off = cx.update(|cx| view.read(cx).ui.glyph_boxes.iter().filter(|b| b.1 == corner).map(|b| DVec2::new(f64::from(b.2) + 10.0, f64::from(b.3) + 10.0) - at).collect::<Vec<_>>());
    assert!(off.len() == 1 && (off[0] - DVec2::new(22.5, -35.0)).length() <= 2.0, "up-right: {off:?}");
    let left = |cx: &mut TestAppContext, held: std::time::Duration| {
        cx.update(|cx| view.update(cx, |v, cx| {
            v.ui.glyph_linger.clear();
            v.ui.hover_began = Some((corner, cx.background_executor().now()));
        }));
        cx.executor().advance_clock(held);
        cx.update(|cx| view.update(cx, |v, cx| {
            v.sketch.as_mut().unwrap().hover = None;
            v.linger_glyphs(corner, cx);
            v.ui.glyph_linger.iter().any(|(e, _)| *e == corner)
        }))
    };
    assert!(!left(cx, std::time::Duration::from_millis(50)), "passed over: no row lingers");
    assert!(left(cx, std::time::Duration::from_millis(300)), "rested on: its row lingers");
}

/// qa hovsk3 s354 (live2 hm1218-hovcomb-sk, hm1219-hovcomb354 a): in iso with Show constraints off, a corner lit for a
/// moment as the pointer passes shows no row, so the pointer can't run into one on its way; rested on, the row shows.
#[gpui::test]
fn a_corner_passed_over_shows_no_row_to_run_into(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "glyph-corner-pass", Tool::CornerRect);
    click(cx, window, &view, (450., 300.));
    click(cx, window, &view, (750., 420.));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update(|cx| view.update(cx, |v, cx| {
        let ed = v.sketch.as_mut().expect("sketch mode");
        ed.set_show_constraints(false);
        ed.selection.clear();
        cx.notify();
    }));
    let vp = cx.update(|cx| view.read(cx).viewport.clone());
    vp.update(cx, |vp, cx| {
        vp.camera.set_view(noshape_render::StandardView::Isometric);
        vp.request_frame(cx);
    });
    draw(cx, window);
    let (corner, at) = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().expect("sketch mode");
        let data = v.sketch_data(cx).expect("sketch data");
        let glyphs = ed.constraint_glyphs(&data);
        let corner = data.sketch.entities().map(|e| e.id).find(|id| glyphs.iter().filter(|g| g.entity == *id && g.on_point).count() == 1).expect("a corner with one glyph");
        (corner, v.viewport.read(cx).project(ed.frame.to_world(data.sketch.point(corner).unwrap())).unwrap())
    });
    let pointer = Pointer::new(cx, window, &view);
    let away = at + DVec2::new(160.0, 120.0);
    let row = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).ui.glyph_boxes.iter().find(|b| b.1 == corner).map(|b| DVec2::new(f64::from(b.2) + 10.0, f64::from(b.3) + 10.0)));
    // (The pointer's moves settle over frames on the test clock: the hover is set to have just begun.)
    let just_lit = |cx: &mut TestAppContext| {
        cx.update(|cx| view.update(cx, |v, cx| {
            v.ui.hover_began = Some((corner, cx.background_executor().now()));
            crate::part_studio::sketch::redraw_after_point_pass(cx);
            cx.notify();
        }));
        draw(cx, window);
    };
    // Rested on: its row shows, where the pass would put it.
    pointer.move_to(cx, &view, away);
    pointer.move_to(cx, &view, at + DVec2::new(2.0, 1.0));
    assert_eq!(cx.update(|cx| view.read(cx).sketch.as_ref().and_then(|ed| ed.hover)), Some(corner), "the corner lights");
    just_lit(cx);
    assert_eq!(row(cx), None, "no row the moment it lights");
    cx.executor().advance_clock(std::time::Duration::from_millis(150));
    draw(cx, window);
    let tile = row(cx).expect("rested on: its row");
    pointer.move_to(cx, &view, away);
    cx.executor().advance_clock(std::time::Duration::from_millis(800));
    draw(cx, window);
    assert_eq!(row(cx), None, "gone once left");
    // Passed over: the pointer goes on to where that row would be and finds no glyph there.
    pointer.move_to(cx, &view, at + DVec2::new(2.0, 1.0));
    just_lit(cx);
    pointer.move_to(cx, &view, tile);
    let lit = cx.update(|cx| (view.read(cx).ui.glyph_tile, view.read(cx).sketch.as_ref().and_then(|ed| ed.hover_constraint)));
    assert_eq!((row(cx), lit), (None, (None, None)), "passed over: no row, no glyph lit at its spot");
}

/// Live ea167-delete, pg191-ellarc-delete s28 (Show constraints on): a click on an elliptical arc's end, plumb with its
/// centre, picks the point.
#[gpui::test]
fn an_elliptical_arcs_plumb_end_is_picked_with_show_constraints_on(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "ellarc-end", Tool::EllipticalArc);
    cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().set_show_constraints(true)));
    let origin = cx.update(|cx| {
        let v = view.read(cx);
        v.viewport.read(cx).project(v.sketch.as_ref().unwrap().frame.origin).unwrap()
    });
    let pointer = Pointer::new(cx, window, &view);
    for (x, y) in [(0.0, 0.0), (72.0, 0.0), (0.0, -29.0), (-72.0, 0.0)] {
        pointer.move_to(cx, &view, origin + DVec2::new(x, y));
        pointer.click(cx, &view, origin + DVec2::new(x, y));
    }
    keys(cx, window, &["escape"]);
    keys(cx, window, &["escape"]);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    // The level and plumb ends as the take's snaps tie them: the end's Vertical to the Origin, the other's Horizontal to the
    // centre, whose copy is the second tile above the centre.
    cx.update(|cx| {
        view.update(cx, |v, cx| {
            v.with_sketch(cx, |_, data| {
                let points: Vec<_> = data.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Point).map(|e| (e.id, data.sketch.point(e.id).unwrap())).collect();
                let origin = points.iter().find(|p| crate::sketch_mode::is_origin(&data.sketch, p.0)).expect("the Origin").0;
                let centre = points.iter().find(|p| p.0 != origin && p.1.length() < 1e-6).expect("the centre").0;
                let end = points.iter().max_by(|a, b| a.1.y.total_cmp(&b.1.y)).unwrap().0;
                let left = points.iter().min_by(|a, b| a.1.x.total_cmp(&b.1.x)).unwrap().0;
                data.sketch.add_constraint(noshape_sketch::ConstraintKind::Vertical { a: end, b: Some(origin) }).unwrap();
                data.sketch.add_constraint(noshape_sketch::ConstraintKind::Horizontal { a: left, b: Some(centre) }).unwrap();
            })
        })
    });
    draw(cx, window);
    pointer.move_to(cx, &view, origin + DVec2::new(160.0, 120.0));
    let at = origin + DVec2::new(0.0, -29.0);
    pointer.move_to(cx, &view, at);
    draw(cx, window);
    let dump = cx.update(|cx| {
        let v = view.read(cx);
        let o = v.viewport.read(cx).origin();
        v.ui_pick_dump(gpui_kit::point(o.x + gpui_kit::px(at.x as f32), o.y + gpui_kit::px(at.y as f32)), cx).to_string()
    });
    let copy = cx.update(|cx| view.read(cx).glyph_margin_under(at, None));
    assert!(copy.is_some(), "the copy above the centre reaches the arc's end: {dump}");
    pointer.click(cx, &view, at);
    let picked: Vec<_> = cx.update(|cx| {
        let v = view.read(cx);
        let data = v.sketch_data(cx).unwrap();
        v.sketch.as_ref().unwrap().selection.iter().map(|e| data.sketch.kind(*e)).collect()
    });
    assert_eq!(picked, [Some(noshape_sketch::EntityKind::Point)], "{dump}");
}

/// Live2 hm1225-corner-glyph (Show constraints on): 5 px inside an L's corner the coincidence's tile lights and is
/// selected, not the corner; 6 px outside the corner is. With Sketch fillet or Sketch chamfer the click on the tile does nothing.
#[gpui::test]
fn a_corners_tile_takes_the_click_inside_the_corner(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "corner-tile", Tool::Line);
    for at in [(400., 400.), (600., 400.), (600., 250.)] {
        click(cx, window, &view, at);
    }
    keys(cx, window, &["escape"]);
    keys(cx, window, &["escape"]);
    cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().set_show_constraints(true)));
    let corner = DVec2::new(600.0, 400.0);
    for (tool, off, point, tile) in [
        (Tool::Select, DVec2::splat(-5.0), 0, 1),
        (Tool::Select, DVec2::splat(6.0), 1, 0),
        (Tool::Fillet, DVec2::splat(-5.0), 0, 0),
        (Tool::Chamfer, DVec2::splat(-5.0), 0, 0),
    ] {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(tool, w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        let pointer = Pointer::new(cx, window, &view);
        pointer.click(cx, &view, DVec2::new(800.0, 550.0));
        pointer.move_to(cx, &view, corner + off);
        draw(cx, window);
        pointer.click(cx, &view, corner + off);
        let got = cx.update(|cx| {
            let v = view.read(cx);
            let ed = v.sketch.as_ref().unwrap();
            (ed.tool, ed.selection.len(), ed.selected_constraints.len(), v.sketch_data(cx).unwrap().sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line).count())
        });
        let tiles = cx.update(|cx| view.read(cx).ui.glyph_boxes.clone());
        assert_eq!(got, (tool, point, tile, 2), "{off:?}, the corner at {corner}, tiles {tiles:?}");
    }
}

/// Show constraints on, a line's end and a circle's centre 3 px right of a Horizontal's second tile, off the point it
/// stands for, are picked as the elliptical arc's end is (lead 12-22: points that can't be selected).
#[gpui::test]
fn a_point_beside_a_constraints_second_tile_is_picked(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    for circle in [false, true] {
        let (name, tool, to) = if circle { ("tile-circle-centre", Tool::Circle, DVec2::new(516.0, 283.0)) } else { ("tile-line-end", Tool::Line, DVec2::new(600.0, 200.0)) };
        let (window, view) = sketch_with(cx, name, tool);
        let at = DVec2::new(446.0, 283.0);
        click(cx, window, &view, (at.x, at.y));
        click(cx, window, &view, (to.x, to.y));
        keys(cx, window, &["escape"]);
        keys(cx, window, &["escape"]);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        let (o, dx, dy) = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().screen_map.unwrap());
        let plane = |x: f64, y: f64| o + glam::DMat2::from_cols(dx, dy) * DVec2::new(x, y);
        let (point, level) = cx
            .update(|cx| view.update(cx, |v, cx| v.with_sketch(cx, |_, data| {
                let sk = &mut data.sketch;
                let off = |e: noshape_sketch::EntityId| (sk.point(e).unwrap() - plane(at.x, at.y)).length();
                let points: Vec<_> = sk.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Point).map(|e| e.id).collect();
                let point = points.into_iter().min_by(|a, b| off(*a).total_cmp(&off(*b))).expect("the point drawn");
                let (far, near) = (sk.add_point(plane(250.0, 300.0)), sk.add_point(plane(450.0, 300.0)));
                (point, sk.add_constraint(noshape_sketch::ConstraintKind::Horizontal { a: far, b: Some(near) }).unwrap())
            })))
            .expect("in a sketch");
        cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().set_show_constraints(true)));
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        draw(cx, window);
        let pointer = Pointer::new(cx, window, &view);
        pointer.move_to(cx, &view, DVec2::new(700.0, 450.0));
        pointer.move_to(cx, &view, at);
        draw(cx, window);
        let margin = cx.update(|cx| view.read(cx).glyph_margin_under(at, None));
        let tiles = cx.update(|cx| {
            let v = view.read(cx);
            let o = v.viewport.read(cx).origin();
            v.ui_pick_dump(gpui_kit::point(o.x + gpui_kit::px(at.x as f32), o.y + gpui_kit::px(at.y as f32)), cx).to_string()
        });
        assert_eq!(margin, Some(level), "circle {circle}: the second tile reaches the point: {tiles}");
        pointer.click(cx, &view, at);
        let picked = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().selection.clone());
        assert_eq!(picked, [point], "circle {circle}: {tiles}");
    }
}

/// Live2 12-23 (1 px scans): a level line's Horizontal tile takes a click 5 px past its edges, but its menu opens only in
/// its middle 10 × 10 px; between the two the right-click's menu is that of what lies behind the tile, here the plane.
#[gpui::test]
fn a_tiles_menu_opens_in_its_middle_only(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "tile-right-click", Tool::Select);
    let (o, dx, dy) = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().screen_map.unwrap());
    let plane = |x: f64, y: f64| o + glam::DMat2::from_cols(dx, dy) * DVec2::new(x, y);
    let level = cx
        .update(|cx| view.update(cx, |v, cx| v.with_sketch(cx, |_, data| {
            let sk = &mut data.sketch;
            let line = sk.add_line(plane(420.0, 300.0), plane(620.0, 300.0));
            sk.add_constraint(noshape_sketch::ConstraintKind::Horizontal { a: line, b: None }).unwrap()
        })))
        .expect("in a sketch");
    cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().set_show_constraints(true)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let pointer = Pointer::new(cx, window, &view);
    let (bx, by) = cx.update(|cx| view.read(cx).ui.glyph_boxes.iter().find(|b| b.0 == level).map(|b| (f64::from(b.2).round(), f64::from(b.3).round()))).expect("the Horizontal's tile");
    let mut wrong = Vec::new();
    for (x, y, own) in [(10.0, 10.0, true), (5.0, 5.0, true), (14.0, 14.0, true), (3.0, 10.0, false), (16.0, 10.0, false), (-3.0, 10.0, false), (10.0, 2.0, false)] {
        let at = DVec2::new(bx + x, by + y);
        pointer.move_to(cx, &view, DVec2::new(700.0, 450.0));
        pointer.move_to(cx, &view, at);
        draw(cx, window);
        if cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().hover_constraint) != Some(level) {
            wrong.push(format!("({x}, {y}): the tile isn't lit"));
        }
        pointer.right_click(cx, &view, at);
        let rows: Vec<String> = cx.update(|cx| view.read(cx).context_menu.as_ref().map(|(_, menu, _)| menu.read(cx).labels()).unwrap_or_default());
        let (tile, behind) = (rows.iter().any(|r| r == "Delete sketch entity"), rows.iter().any(|r| r.starts_with("Hide ") && r.ends_with(" plane")));
        if (tile, behind) != (own, !own) {
            wrong.push(format!("({x}, {y}): {rows:?}"));
        }
        keys(cx, window, &["escape"]);
        draw(cx, window);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live2 hm1223-tiledrag, -tilefast (two takes each): a drag takes a constraint tile along when its first move is on the
/// tile or at most 5 px outside it, wherever on it the press was; a first move past that is a selection box.
#[gpui::test]
fn a_tile_goes_along_only_if_the_drags_first_move_is_on_it(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "glyph-first-move", Tool::Line);
    let screen = |cx: &mut TestAppContext, x: f64, y: f64| {
        cx.update(|cx| {
            let v = view.read(cx);
            let ed = v.sketch.as_ref().unwrap();
            v.viewport.read(cx).project(ed.frame.to_world(DVec2::new(x, y) * 1e-3)).unwrap()
        })
    };
    let pointer = Pointer::new(cx, window, &view);
    for (x, y) in [(5., 5.), (25., 5.)] {
        let at = screen(cx, x, y);
        pointer.move_to(cx, &view, at);
        pointer.click(cx, &view, at);
    }
    keys(cx, window, &["escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update(|cx| view.update(cx, |v, cx| {
        v.sketch.as_mut().unwrap().set_show_constraints(true);
        cx.notify();
    }));
    // Presses at `from` px off the tile's middle, moves by `steps`: whether the tile moved, whether a box is drawn.
    // (`corner`: a corner's tile, whose place is between pixels.)
    let corner = std::cell::Cell::new(false);
    let drag = |cx: &mut TestAppContext, from: (f64, f64), steps: &[(f64, f64)]| {
        cx.update(|cx| view.update(cx, |v, cx| v.with_sketch(cx, |_, data| data.glyph_offsets.clear())));
        let park = screen(cx, 15.0, -20.0);
        pointer.move_to(cx, &view, park);
        draw(cx, window);
        let middle = cx.update(|cx| view.read(cx).ui.glyph_boxes.iter().find(|b| !corner.get() || b.2.fract() > 0.1).map(|b| DVec2::new(f64::from(b.2), f64::from(b.3)).floor() + 10.0)).expect("the tile shown");
        let at = middle + DVec2::new(from.0, from.1);
        pointer.move_to(cx, &view, at);
        let mut to = at;
        let press = pointer.window_point(cx, at);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_down(press, gpui_kit::MouseButton::Left, Modifiers::default());
        for s in steps {
            to += DVec2::new(s.0, s.1);
            let p = pointer.window_point(cx, to);
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(p, gpui_kit::MouseButton::Left, Modifiers::default());
        }
        let seen = cx.update(|cx| (!view.read(cx).sketch_data(cx).unwrap().glyph_offsets.is_empty(), view.read(cx).sketch.as_ref().unwrap().box_ends().is_some()));
        let p = pointer.window_point(cx, to);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_up(p, gpui_kit::MouseButton::Left, Modifiers::default());
        draw(cx, window);
        seen
    };
    let (tile, boxed) = ((true, false), (false, true));
    assert_eq!(drag(cx, (0.0, 7.0), &[(-10.0, -12.0), (-20.0, -20.0)]), tile, "7 px below the middle, the first move still on it");
    assert_eq!(drag(cx, (0.0, 7.0), &[(10.0, 15.0), (20.0, 20.0)]), boxed, "its first move 12 px past the tile");
    assert_eq!(drag(cx, (0.0, 7.0), &[(2.0, 3.0), (2.0, 3.0), (20.0, 20.0)]), tile, "the same way in small steps");
    assert_eq!(drag(cx, (0.0, 0.0), &[(14.0, 0.0), (30.0, 0.0)]), tile, "from the middle, 4 px past it");
    assert_eq!(drag(cx, (0.0, 0.0), &[(17.0, 0.0), (30.0, 0.0)]), boxed, "from the middle, 7 px past it");
    // A corner's tile: its reach counts from the whole pixels it is drawn on (tile 982-1001: x 1006 yes, 1007 no).
    let x = (0..40).map(|d| 5.0 + 0.017 * f64::from(d)).find(|x| (0.2..0.8).contains(&screen(cx, *x, 15.0).x.fract())).expect("a corner between pixels");
    cx.update(|cx| view.update(cx, |v, cx| {
        v.with_sketch(cx, |_, data| {
            let a = data.sketch.add_line(DVec2::new(x, 15.0) * 1e-3, DVec2::new(x, 25.0) * 1e-3);
            let b = data.sketch.add_line(DVec2::new(x, 15.0) * 1e-3, DVec2::new(x + 12.0, 22.0) * 1e-3);
            let ends = [a, b].map(|l| data.sketch.entity(l).unwrap().point_refs()[0]);
            data.sketch.add_constraint(noshape_sketch::ConstraintKind::Coincident { a: ends[0], b: ends[1] }).unwrap();
        });
        cx.notify();
    }));
    draw(cx, window);
    corner.set(true);
    assert_eq!(drag(cx, (0.0, 7.0), &[(14.0, 0.0), (30.0, 0.0)]), tile, "a corner's tile, 4 px past it");
    assert_eq!(drag(cx, (0.0, 7.0), &[(15.0, 0.0), (30.0, 0.0)]), boxed, "a corner's tile, 5 px past its last pixel");
}
