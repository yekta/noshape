//! Sketch hover through the real pointer and the GPU's own pick, in the user's setup (lead 11-17, user P0): a new Part
//! Studio, Sketch 1 on Top, a rectangle, the default iso view with the default planes shown behind it. The open sketch's
//! entities win over planes and faces, and the hover follows the pointer: on a line the line lights, off it nothing of
//! the sketch stays lit.

use super::feel::{Pointer, gpu_pointer};
use super::*;

/// The open sketch's lines, each with its two ends on screen (viewport px).
fn lines_on_screen(cx: &mut TestAppContext, view: &Entity<PartStudioView>) -> Vec<(u32, DVec2, DVec2)> {
    cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().expect("sketch mode");
        let data = v.sketch_data(cx).expect("sketch data");
        let vp = v.viewport.read(cx);
        data.sketch
            .entities()
            .map(|e| e.id)
            .filter_map(|id| match data.sketch.curve(id) {
                Some(noshape_sketch::Curve2::Line { a, b }) => Some((id.0, vp.project(ed.frame.to_world(a))?, vp.project(ed.frame.to_world(b))?)),
                _ => None,
            })
            .collect()
    })
}

fn hovered(cx: &mut TestAppContext, view: &Entity<PartStudioView>) -> Option<Reference> {
    cx.update(|cx| view.read(cx).hover.clone())
}

#[gpui::test]
fn a_sketch_line_lights_over_the_planes_behind_it_and_lets_go(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "sketch-hover-planes", Tool::CornerRect);
    click(cx, window, &view, (500., 300.));
    click(cx, window, &view, (650., 400.));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let feature = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().feature);
    let lines = lines_on_screen(cx, &view);
    assert_eq!(lines.len(), 4, "the rectangle's four lines");
    let pointer = Pointer::new(cx, window, &view);
    let mut wrong = Vec::new();
    for (id, a, b) in &lines {
        for t in [0.25, 0.5, 0.75] {
            let on = *a + (*b - *a) * t;
            pointer.move_to(cx, &view, on);
            let want = Reference::SketchEntity { sketch: feature, entity: *id };
            let got = hovered(cx, &view);
            if got.as_ref() != Some(&want) {
                wrong.push(format!("on line {id} at {t} ({:.0}, {:.0}): lit {got:?}", on.x, on.y));
            }
            // Far off the sketch (below it, over the background or a plane): nothing of the sketch stays lit.
            let off = DVec2::new(on.x, on.y + 160.0);
            pointer.move_to(cx, &view, off);
            let got = hovered(cx, &view);
            if matches!(got, Some(Reference::SketchEntity { sketch, .. }) if sketch == feature) {
                wrong.push(format!("160 px below line {id} at {t}: still lit {got:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} of 24 hovers wrong:\n{}", wrong.len(), wrong.join("\n"));
}

/// Live sketch-hover-over-d s96 and construction-states s20 (and each hover there in over-b and over-d): in a sketch on
/// Top, an empty spot at (-40, -30) lights the Front plane behind it and a click adds the plane; the sketch's own plane
/// takes no pick.
#[gpui::test]
fn the_plane_behind_the_sketchs_own_plane_lights_and_takes_a_click(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "sketch-hover-plane-behind", Tool::Select);
    let at = cx.update(|cx| {
        let v = view.read(cx);
        v.viewport.read(cx).project(v.sketch.as_ref().unwrap().frame.to_world(DVec2::new(-0.04, -0.03))).unwrap()
    });
    let pointer = Pointer::new(cx, window, &view);
    pointer.move_to(cx, &view, at);
    let front = Reference::Plane(DatumPlane::Front);
    assert_eq!(hovered(cx, &view), Some(front.clone()), "lit");
    pointer.click(cx, &view, at);
    assert_eq!(cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().model_selection.clone()), vec![front], "selected");
}

/// Live2's rows (behaviours "USER P0, 11-17 12:2x", hov10-clean; live "psui recheck 2" fc11d): in sketch mode a line
/// reaches 7.7 px into its region, not 8, and live's 5 px pick square outside it (6 px lit across a 16° line, 7 not), a point
/// 10 px and beats its lines, the region beats the planes behind it, and the sketch's own plane (Top) never hovers.
#[gpui::test]
fn sketch_hover_reach_and_priority_as_live(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "sketch-hover-reach", Tool::CornerRect);
    click(cx, window, &view, (500., 300.));
    click(cx, window, &view, (650., 400.));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let feature = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().feature);
    let lines = lines_on_screen(cx, &view);
    let pointer = Pointer::new(cx, window, &view);
    let mut wrong = Vec::new();
    let centre = lines.iter().fold(DVec2::ZERO, |c, (_, a, b)| c + *a + *b) / (2.0 * lines.len() as f64);
    let is_line = |r: &Option<Reference>, id: u32| matches!(r, Some(Reference::SketchEntity { sketch, entity }) if *sketch == feature && *entity == id);
    let is_top = |r: &Option<Reference>| matches!(r, Some(Reference::Plane(DatumPlane::Top)));
    for (id, a, b) in &lines {
        let mid = (*a + *b) * 0.5;
        // Outward from the rectangle's centre on screen.
        let mut n = (*b - *a).perp().normalize();
        if n.dot(mid - centre) < 0.0 {
            n = -n;
        }
        // Outside: live's 5 px pick square round the pointer's pixel (5.5), farther across a slanted line.
        let square = 5.5 * (n.x.abs() + n.y.abs());
        for (d, want) in [(4.0, true), (square + 1.0, false), (-7.0, true), (-7.7, true), (-8.0, false), (-9.0, false)] {
            pointer.move_to(cx, &view, mid + n * d);
            let got = hovered(cx, &view);
            if is_line(&got, *id) != want {
                wrong.push(format!("line {id} at {d:+} px: lit {got:?}"));
            }
            if is_top(&got) {
                wrong.push(format!("line {id} at {d:+} px: the sketch's own plane lit"));
            }
        }
    }
    // A corner 8 px out along the diagonal: the point, not its lines.
    let corner = lines[0].1;
    pointer.move_to(cx, &view, corner + (corner - centre).normalize() * 8.0);
    let got = hovered(cx, &view);
    let is_point = cx.update(|cx| {
        let v = view.read(cx);
        let data = v.sketch_data(cx).unwrap();
        matches!(&got, Some(Reference::SketchEntity { sketch, entity }) if *sketch == feature && data.sketch.point(noshape_sketch::EntityId(*entity)).is_some())
    });
    if !is_point {
        wrong.push(format!("8 px off a corner: lit {got:?}, not the point"));
    }
    // Inside the rectangle, away from its lines: the region.
    pointer.move_to(cx, &view, centre);
    let got = hovered(cx, &view);
    if !matches!(got, Some(Reference::SketchRegion { sketch, .. }) if sketch == feature) {
        wrong.push(format!("inside the rectangle: lit {got:?}, not the region"));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live2 hm1222-drawreach (Normal view, the line in the middle of its pixel): with a drawing tool on a line lights over 15
/// pointer pixels, 6 above to 8 below a level one and 8 left to 6 right of a plumb one, with no tool over 12, the same
/// from inside a rectangle and outside. Line, Center point circle and Corner rectangle are alike.
#[gpui::test]
fn a_drawing_tool_reaches_farther_across_a_line_than_no_tool(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "sketch-draw-reach", Tool::CornerRect);
    keys(cx, window, &["n"]);
    let still = |cx: &gpui_kit::App| !view.read(cx).ui_busy() && view.read(cx).viewport.read(cx).animation().is_none();
    wait_until(cx, window, still);
    click(cx, window, &view, (400., 250.));
    click(cx, window, &view, (560., 390.));
    let feature = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().feature);
    let pointer = Pointer::new(cx, window, &view);
    let mut wrong = Vec::new();
    // The pointer's pixel minus the line's: the first and the last that light.
    for (tool, level, plumb) in [(Tool::Select, (-5, 6), (-6, 5)), (Tool::Line, (-6, 8), (-8, 6)), (Tool::Circle, (-6, 8), (-8, 6)), (Tool::CornerRect, (-6, 8), (-8, 6))] {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(tool, w, cx))).unwrap();
        wait_until(cx, window, still);
        let count = lines_on_screen(cx, &view).len();
        assert_eq!(count, 4, "the rectangle's sides");
        for n in 0..count {
            // The line's middle at the middle of its pixel.
            let (_, a, b) = lines_on_screen(cx, &view)[n];
            let off = (a + b) * 0.5;
            pointer.vp.update(cx, |vp, cx| {
                let height = vp.size().y;
                vp.camera.pan(off.floor() + 0.5 - off, height);
                cx.notify();
            });
            draw(cx, window);
            let (id, a, b) = lines_on_screen(cx, &view)[n];
            let mid = (a + b) * 0.5;
            let is_level = (a.y - b.y).abs() < 0.01;
            let ((first, last), across) = if is_level { (level, DVec2::Y) } else { (plumb, DVec2::X) };
            // Off the midpoint, which has a snap of its own.
            let at = (mid + (b - a).normalize() * 30.0).floor();
            for (d, want) in [(first - 1, false), (first, true), (last, true), (last + 1, false)] {
                pointer.move_to(cx, &view, at + across * d as f64);
                let got = hovered(cx, &view);
                if matches!(&got, Some(Reference::SketchEntity { sketch, entity }) if *sketch == feature && *entity == id) != want {
                    wrong.push(format!("{tool:?}, line {id} (level {is_level}) at {d:+} px: lit {got:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live2 hm1220-skfillet-reach: Sketch fillet lights what Select does. Beside an open L's corner, 15 px along either
/// line, the line lights 4 px out and nothing 7 px out (live: lit to 4.6, unlit from 5.6; a click there fillets nothing).
#[gpui::test]
fn sketch_fillet_lights_a_line_beside_a_corner_as_select(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "sketch-fillet-reach", Tool::Line);
    click(cx, window, &view, (400., 300.));
    click(cx, window, &view, (500., 300.));
    click(cx, window, &view, (500., 200.));
    keys(cx, window, &["escape", "escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Fillet, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let feature = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().feature);
    let lines = lines_on_screen(cx, &view);
    assert_eq!(lines.len(), 2, "the L's two lines");
    let pointer = Pointer::new(cx, window, &view);
    let mut wrong = Vec::new();
    let shared = |q: DVec2| lines.iter().all(|(_, a, b)| (*a - q).length().min((*b - q).length()) < 1.0);
    for (id, a, b) in &lines {
        let (corner, far) = if shared(*a) { (*a, *b) } else { (*b, *a) };
        let along = (far - corner).normalize();
        // Outward: away from the other line, below the level line and right of the upright one.
        let out = if along.x.abs() > along.y.abs() { DVec2::new(0., 1.) } else { DVec2::new(1., 0.) };
        for (d, want) in [(0.0, true), (4.0, true), (7.0, false), (8.0, false)] {
            pointer.move_to(cx, &view, corner + along * 15.0 + out * d);
            let got = hovered(cx, &view);
            if matches!(&got, Some(Reference::SketchEntity { sketch, entity }) if *sketch == feature && entity == id) != want {
                wrong.push(format!("line {id} at {d} px: lit {got:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live2 hm1221-userflow4 s513: a finished sketch's row hovered lights its curves, none of its points.
#[gpui::test]
fn a_sketch_row_lights_its_curves_and_no_points(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "sketch-row-curves", Tool::CornerRect);
    click(cx, window, &view, (400., 250.));
    click(cx, window, &view, (650., 400.));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let feature = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().feature);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.finish_sketch(w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let (lit, curves, points) = cx.update(|cx| view.update(cx, |v, cx| {
        v.ui.list_hover = Some(feature);
        let sk = v.display.sketches.iter().find(|s| s.feature == feature).expect("the sketch");
        (v.highlighted_hover(cx).len(), sk.curves.len(), sk.points.len())
    }));
    assert_eq!((lit, curves), (4, 4), "({points} points)");
}

/// Live2 hm1221-userflow4 s249, s283, s303, s352: with a line picked for a dimension the region under the pointer stays
/// dark; before the pick it lights. s16-s94: a line's click leaves its new end plain under the still pointer. s470: so
/// does a slot's width click its new side.
#[gpui::test]
fn a_region_stays_dark_while_a_dimension_is_placed_and_a_click_leaves_its_end_plain(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "dim-over-region", Tool::CornerRect);
    click(cx, window, &view, (400., 250.));
    click(cx, window, &view, (650., 400.));
    let tool = |cx: &mut TestAppContext, t: Tool| cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(t, w, cx))).unwrap();
    tool(cx, Tool::Dimension);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let pointer = Pointer::new(cx, window, &view);
    let region = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().hover_region.is_some());
    let lit = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).highlighted_hover(cx).len());
    let inside = DVec2::new(560., 340.);
    pointer.move_to(cx, &view, inside);
    let before = region(cx);
    let (_, a, b) = lines_on_screen(cx, &view)[0];
    pointer.move_to(cx, &view, (a + b) * 0.5);
    pointer.click(cx, &view, (a + b) * 0.5);
    pointer.move_to(cx, &view, inside);
    let picks = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().tool_picks().len());
    assert_eq!((before, picks, region(cx), lit(cx)), (true, 1, false, 0), "(region before, picks, region while placing, lit)");
    keys(cx, window, &["escape", "escape"]);
    tool(cx, Tool::Line);
    let mut wrong = Vec::new();
    for p in [DVec2::new(700., 250.), DVec2::new(800., 300.), DVec2::new(760., 420.)] {
        pointer.move_to(cx, &view, p);
        pointer.click(cx, &view, p);
        pointer.settle(cx, &view);
        if lit(cx) != 0 {
            wrong.push(format!("line at {p:?}: lit {:?}", cx.update(|cx| view.read(cx).highlighted_hover(cx))));
        }
    }
    keys(cx, window, &["escape", "escape"]);
    // The last line picked, a slot 30 px wide round it.
    let mid = DVec2::new(780., 360.);
    pointer.move_to(cx, &view, mid);
    pointer.click(cx, &view, mid);
    tool(cx, Tool::Slot);
    let side = mid + DVec2::new(28., 9.);
    pointer.move_to(cx, &view, side);
    let count = |cx: &mut TestAppContext| lines_on_screen(cx, &view).len();
    let lines = count(cx);
    pointer.click(cx, &view, side);
    pointer.settle(cx, &view);
    let made = count(cx) - lines;
    let dims = cx.update(|cx| {
        let v = view.read(cx);
        let d = v.sketch_data(cx).unwrap();
        let ed = v.sketch.as_ref().unwrap();
        (ed.tool, ed.dimension_lit(&d).len(), ed.hover_constraint, ed.dim_edit.is_some())
    });
    if made != 2 || lit(cx) != 0 || dims.1 != 0 {
        wrong.push(format!("slot: {made} sides made, {} lit, (tool, dimension's lit, hovered, box) {dims:?}", lit(cx)));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live2 hm1221-userflow4 s137, both takes: at rest on the end Extend just picked nothing lights, the region the line
/// ends in neither (ours lit its outline).
#[gpui::test]
fn extends_picked_line_doesnt_light_the_region_behind_it(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "extend-region", Tool::CornerRect);
    click(cx, window, &view, (400., 250.));
    click(cx, window, &view, (650., 400.));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Line, w, cx))).unwrap();
    click(cx, window, &view, (450., 320.));
    click(cx, window, &view, (550., 320.));
    keys(cx, window, &["escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Extend, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let pointer = Pointer::new(cx, window, &view);
    let lit = |cx: &mut TestAppContext| cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        (ed.hover.is_some(), ed.hover_region.is_some() || matches!(v.hover, Some(Reference::SketchRegion { .. })))
    });
    let mut wrong = Vec::new();
    pointer.move_to(cx, &view, DVec2::new(600., 370.));
    let inside = lit(cx);
    for off in [DVec2::ZERO, DVec2::new(-2., 1.), DVec2::new(-6., -2.)] {
        let at = DVec2::new(550., 320.) + off;
        pointer.move_to(cx, &view, at);
        let before = lit(cx);
        pointer.click(cx, &view, at);
        pointer.settle(cx, &view);
        let picked = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().extend_from.is_some());
        let rest = lit(cx);
        if (before, picked, rest) != ((true, false), true, (false, false)) {
            wrong.push(format!("{off:?}: (line, region) lit before {before:?}, picked {picked}, at rest after {rest:?}"));
        }
        keys(cx, window, &["escape"]);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Extend, w, cx))).unwrap();
        pointer.move_to(cx, &view, DVec2::new(600., 370.));
    }
    assert!(wrong.is_empty(), "(inside the region: {inside:?})\n{}", wrong.join("\n"));
}

/// Live2 hm1221-userflow4 s211-s221, both takes: a fillet's Enter and its radius box's leave nothing lit under the
/// still pointer (ours lit the corner's point and its glyphs); a move lights it again.
#[gpui::test]
fn a_fillets_enter_lights_nothing_until_the_pointer_moves(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "fillet-enter-unlit", Tool::Line);
    for at in [(400., 300.), (500., 300.), (500., 200.)] {
        click(cx, window, &view, at);
    }
    keys(cx, window, &["escape", "escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Fillet, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let pointer = Pointer::new(cx, window, &view);
    let at = DVec2::new(500., 300.);
    let lit = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().hover.is_some());
    pointer.move_to(cx, &view, at);
    let before = lit(cx);
    pointer.click(cx, &view, at);
    keys(cx, window, &["enter"]);
    pointer.settle(cx, &view);
    let boxed = cx.update(|cx| view.read(cx).dim_input.is_some());
    let made = lit(cx);
    // The label sits on the arc's centre, clear of the corner in live (s215-s221: 11 px right and up of it). R2 and R4
    // are nearer here, where the label's reach covers the corner.
    keys(cx, window, &["1", "0", "enter"]);
    pointer.settle(cx, &view);
    let closed = cx.update(|cx| view.read(cx).dim_input.is_none());
    let sized = lit(cx);
    keys(cx, window, &["escape"]);
    pointer.settle(cx, &view);
    let escaped = lit(cx);
    assert_eq!((before, boxed, made, closed, sized, escaped), (true, true, false, true, false, false), "corner lit, box open, lit after Enter, box closed, lit after its Enter, after Esc");
    pointer.move_to(cx, &view, at + DVec2::new(1., 0.));
    assert!(lit(cx), "a move lights the corner's point again");
}

/// Live2 hm1219-sktools-fillet, both takes: with Sketch fillet on, a rectangle's corner approached from NE, SW and E
/// lights at these px from it, not a step farther out (live's 7.9 to 8.1; here half a pixel more, clear of the 8 px
/// square's edge, where the corner's half pixel rounds either way).
#[gpui::test]
fn a_fillets_corner_lights_from_lives_reach(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "fillet-corner-reach", Tool::Line);
    for at in [(400., 300.), (500., 300.), (500., 400.)] {
        click(cx, window, &view, at);
    }
    keys(cx, window, &["escape", "escape"]);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Fillet, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let ends: Vec<DVec2> = lines_on_screen(cx, &view).iter().flat_map(|(_, a, b)| [*a, *b]).collect();
    let corner = ends.iter().copied().min_by(|p, q| p.distance(DVec2::new(500., 300.)).total_cmp(&q.distance(DVec2::new(500., 300.)))).unwrap();
    let pointer = Pointer::new(cx, window, &view);
    let mut wrong = Vec::new();
    for (dx, dy, want) in [(8.6, -6.9, false), (6.9, -5.9, true), (-7.1, 8.6, false), (-6.1, 7.1, true), (8.6, 1.1, false), (7.0, 1.1, true)] {
        pointer.move_to(cx, &view, corner + DVec2::new(60., -60.));
        pointer.move_to(cx, &view, corner + DVec2::new(dx, dy));
        let got = hovered(cx, &view);
        let point = cx.update(|cx| {
            let data = view.read(cx).sketch_data(cx).unwrap();
            matches!(&got, Some(Reference::SketchEntity { entity, .. }) if data.sketch.point(noshape_sketch::EntityId(*entity)).is_some())
        });
        if point != want {
            wrong.push(format!("({dx}, {dy}) px: {got:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Live2 hm1219-sktools* and hm1221-userflow4 s470-s478: a tool's click that changes the sketch leaves nothing lit under
/// the still pointer, nor does the Escape after it; a move lights what is there.
#[gpui::test]
fn a_tools_click_that_edits_lights_nothing_until_the_pointer_moves(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let horizontal = Tool::Constraint(crate::sketch_mode::ConstraintTool::Horizontal);
    type Case<'a> = (&'a str, Tool, &'a [(f64, f64)]);
    let cases: [Case; 3] = [("split", Tool::Split, &[(430., 301.)]), ("horizontal", horizontal, &[(430., 301.)]), ("slot", Tool::Slot, &[(430., 301.), (460., 302.)])];
    let mut seen = vec![];
    for (name, tool, clicks) in cases {
        let (window, view) = sketch_with(cx, &format!("edit-unlit-{name}"), Tool::Line);
        for at in [(400., 300.), (500., 303.)] {
            click(cx, window, &view, at);
        }
        keys(cx, window, &["escape", "escape"]);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(tool, w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        let pointer = Pointer::new(cx, window, &view);
        let lit = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().hover.is_some());
        let drawn = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch_data(cx).map(|d| format!("{:?}", d.sketch)));
        let first = DVec2::new(clicks[0].0, clicks[0].1);
        pointer.move_to(cx, &view, first);
        let (before, was) = (lit(cx), drawn(cx));
        let mut at = first;
        for c in clicks {
            at = DVec2::new(c.0, c.1);
            pointer.move_to(cx, &view, at);
            pointer.click(cx, &view, at);
        }
        pointer.settle(cx, &view);
        let (changed, after) = (drawn(cx) != was, lit(cx));
        keys(cx, window, &["escape"]);
        pointer.settle(cx, &view);
        let escaped = lit(cx);
        pointer.move_to(cx, &view, at + DVec2::new(1., 0.));
        seen.push((name, before, changed, after, escaped, lit(cx)));
    }
    let want = ["split", "horizontal", "slot"].map(|n| (n, true, true, false, false, true));
    assert_eq!(seen, want, "(tool, lit before, sketch changed, lit after the click, after Escape, after a move)");
}

/// Live2 hm1217-keysel-d s47-s60 (a region), hm1217-escsel-sk (a line): with no tool on, Escape neither deselects what is
/// picked nor takes the light off it under the still pointer.
#[gpui::test]
fn escape_with_no_tool_on_keeps_the_line_under_the_pointer_lit(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "escape-keeps-lit", Tool::Line);
    for at in [(400., 300.), (500., 303.)] {
        click(cx, window, &view, at);
    }
    keys(cx, window, &["escape", "escape"]);
    let pointer = Pointer::new(cx, window, &view);
    let state = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let ed = view.read(cx).sketch.as_ref().unwrap();
            (ed.hover.is_some(), ed.selection.len())
        })
    };
    let at = DVec2::new(430., 301.);
    pointer.move_to(cx, &view, at);
    pointer.click(cx, &view, at);
    pointer.settle(cx, &view);
    let mut seen = vec![state(cx)];
    for _ in 0..2 {
        keys(cx, window, &["escape"]);
        pointer.settle(cx, &view);
        seen.push(state(cx));
    }
    assert_eq!(seen, [(true, 1); 3], "(lit, selected) after the click, after each Escape");
}

/// Live2 hover-p0 (ours-1118, qa FEEL-SKETCH-REACH-OUTSIDE) and live "feel (3D) retaken 11-18": outside sketch mode a
/// shown sketch's line lights within 6.75 px of the pointer pixel's centre (live arc-reach-1203; 8: not) and stays lit
/// to 10 px on the way out (12: not), and a point in a vertex's square, drawn as a disc.
#[gpui::test]
fn a_shown_sketchs_line_and_point_reach_outside_sketch_mode_as_live(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "shown-sketch-reach", Tool::CornerRect);
    // (A corner within a quarter pixel of a whole one: its rounded place the same in px and device px.)
    click(cx, window, &view, (499.6, 299.6));
    click(cx, window, &view, (649.6, 399.6));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let feature = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().feature);
    let lines = lines_on_screen(cx, &view);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.finish_sketch(w, cx);
    }))
    .unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_none() && !view.read(cx).ui_busy());
    let pointer = Pointer::new(cx, window, &view);
    let centre = lines.iter().fold(DVec2::ZERO, |c, (_, a, b)| c + *a + *b) / (2.0 * lines.len() as f64);
    let is_line = |r: &Option<Reference>, id: u32| matches!(r, Some(Reference::SketchEntity { sketch, entity }) if *sketch == feature && *entity == id);
    let mut wrong = Vec::new();
    for (id, a, b) in &lines {
        // (Off the midpoint, which turns the hover into the line's midpoint.)
        let mid = *a + (*b - *a) * 0.3;
        let mut n = (*b - *a).perp().normalize();
        if n.dot((*a + *b) * 0.5 - centre) < 0.0 {
            n = -n;
        }
        for (d, want) in [(14.0, false), (8.0, false), (6.0, true), (0.0, true), (-6.0, true), (9.0, true), (9.5, true), (12.0, false), (-14.0, false), (-8.0, false), (-6.0, true)] {
            pointer.move_to(cx, &view, mid + n * d);
            let got = hovered(cx, &view);
            if is_line(&got, *id) != want {
                wrong.push(format!("line {id} at {d:+} px: lit {got:?}"));
            }
        }
    }
    // On a line's middle: its midpoint, as a part edge's (live hover-matrix-1121 ps/sketch-linemid-*).
    let (id, a, b) = lines[0];
    let mid = (a + b) * 0.5;
    pointer.move_to(cx, &view, mid + (b - a).perp().normalize() * 3.0);
    pointer.move_to(cx, &view, mid);
    pointer.frames(cx, &view);
    let got = hovered(cx, &view);
    if !matches!(&got, Some(Reference::Implicit { on, inference: noshape_model::reference::Inference::Midpoint }) if is_line(&Some((**on).clone()), id)) {
        wrong.push(format!("on line {id}'s middle: lit {got:?}, not its midpoint"));
    }
    // Live hover-pick-1120 sk-along / sk-perp: a point lights while the pointer's pixel is -7 to +6 px from its rounded
    // place on both axes, as a part vertex (8 px along its line inward, 6 beyond the end), drawn as a disc.
    let corner = cx.update(|cx| {
        let v = view.read(cx);
        let s = v.display.sketches.iter().find(|s| s.feature == feature).unwrap();
        let vp = v.viewport.read(cx);
        s.points.iter().filter_map(|q| vp.project(glam::DVec3::new(q.position[0] as f64, q.position[1] as f64, q.position[2] as f64))).min_by(|a, b| a.distance(lines[0].1).total_cmp(&b.distance(lines[0].1))).unwrap()
    });
    let place = corner;
    let corner = corner.round();
    for (step, want) in [(-7.0, true), (-8.0, false), (6.0, true), (7.0, false)] {
        for axis in [DVec2::X, DVec2::Y] {
            pointer.move_to(cx, &view, corner + (corner - centre).normalize() * 40.0);
            pointer.move_to(cx, &view, corner + axis * step + DVec2::splat(0.5));
            let got = hovered(cx, &view);
            let point = cx.update(|cx| {
                let shown = view.read(cx).display.sketches.iter().find(|s| s.feature == feature);
                matches!(&got, Some(Reference::SketchEntity { sketch, entity }) if *sketch == feature && shown.is_some_and(|s| s.points.iter().any(|q| q.entity == *entity)))
            });
            if point != want {
                wrong.push(format!("{step:+} px off a corner ({:.3}, {:.3}) along {axis}: lit {got:?}", place.x, place.y));
            }
            // (Lit, its disc: live2 11-18 pt.png, ~10 px light orange; at rest a corner isn't drawn.)
            if want && cx.update(|cx| view.read(cx).midpoint_overlay(cx).is_empty()) {
                wrong.push(format!("{step:+} px off a corner along {axis}: no disc"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The user's setup with a circle (Sketch 1 on Top, default iso, the planes behind): on its rim, 5 px inside (a curve's
/// 7 px reach into its region, live2 hov10) and 4 px outside it (live's 5 px pick square, fc11d), the circle lights;
/// 12 px outside nothing of the sketch does; on its centre the centre point lights (a point beats the region it sits in).
#[gpui::test]
fn a_sketch_circle_and_its_centre_light_over_the_planes(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "sketch-hover-circle", Tool::Circle);
    click(cx, window, &view, (575., 350.));
    click(cx, window, &view, (665., 350.));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let (feature, circle, centre, c, rim) = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        let data = v.sketch_data(cx).unwrap();
        let vp = v.viewport.read(cx);
        let circle = data.sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Circle).unwrap().id;
        let centre = data.sketch.entity(circle).unwrap().center().unwrap();
        let Some(noshape_sketch::Curve2::Circle { center, radius }) = data.sketch.curve(circle) else { panic!("a circle") };
        let screen = |q: DVec2| vp.project(ed.frame.to_world(q)).unwrap();
        let rim: Vec<DVec2> = (0..8).map(|k| screen(center + DVec2::from_angle(k as f64 * 45f64.to_radians()) * radius)).collect();
        (ed.feature, circle.0, centre.0, screen(center), rim)
    });
    let pointer = Pointer::new(cx, window, &view);
    let is = |r: &Option<Reference>, id: u32| matches!(r, Some(Reference::SketchEntity { sketch, entity }) if *sketch == feature && *entity == id);
    let mut wrong = Vec::new();
    for at in &rim {
        let out = (*at - c).normalize();
        for (d, lit) in [(0.0, true), (-5.0, true), (4.0, true), (12.0, false)] {
            pointer.move_to(cx, &view, *at + out * d);
            let got = hovered(cx, &view);
            if is(&got, circle) != lit {
                wrong.push(format!("{d:+} px off the rim at ({:.0}, {:.0}): lit {got:?}", at.x, at.y));
            }
            if !lit && matches!(&got, Some(Reference::SketchEntity { sketch, .. }) if *sketch == feature) {
                wrong.push(format!("{d:+} px off the rim: the sketch still lit {got:?}"));
            }
        }
    }
    pointer.move_to(cx, &view, c);
    let got = hovered(cx, &view);
    if !is(&got, centre) {
        wrong.push(format!("on the centre: lit {got:?}, not the centre point"));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// qa P0 USER-HOVER-STAYS-LIT: on a slow GPU the highlight trailed the pointer by several picks. Off a lit line fast
/// to a plane, the pick at rest was asked before the frame with the line's un-lighting went out, so it came back "not
/// current" and was asked again (each ~300 ms there). Latest wins: the first answer after the pointer rests already
/// lights what is under it.
#[gpui::test]
fn the_first_pick_at_rest_lights_what_is_under_the_pointer(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "sketch-hover-first-pick", Tool::CornerRect);
    click(cx, window, &view, (500., 300.));
    click(cx, window, &view, (650., 400.));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let lines = lines_on_screen(cx, &view);
    let (_, a, b) = *lines.iter().max_by(|x, y| (x.1.y + x.2.y).total_cmp(&(y.1.y + y.2.y))).unwrap();
    let on = (a + b) * 0.5;
    let pointer = Pointer::new(cx, window, &view);
    // A spot below the rectangle where a plane lights, reached slowly.
    let spot = [140.0, 180.0, 220.0, 100.0]
        .iter()
        .flat_map(|d| [DVec2::new(on.x - d, on.y + d), DVec2::new(on.x + d, on.y + d)])
        .find(|s| {
            pointer.move_to(cx, &view, *s);
            matches!(hovered(cx, &view), Some(Reference::Plane(_)))
        })
        .expect("a plane below the sketch");
    let want = hovered(cx, &view);
    pointer.move_to(cx, &view, on);
    assert!(matches!(hovered(cx, &view), Some(Reference::SketchEntity { .. })), "the line lit");
    // Off fast: no frame drawn, no pick answered on the way.
    for k in 1..=12 {
        let at = pointer.window_point(cx, on + (spot - on) * (k as f64 / 12.0));
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(at, None, Modifiers::default());
    }
    // The pause: the pick at rest is asked; then the frame with the line un-lit goes out; then the GPU answers.
    cx.executor().advance_clock(std::time::Duration::from_millis(300));
    cx.run_until_parked();
    draw(cx, window);
    // The GPU's answer on its own thread, waited for without the test clock moving (lavapipe under load: seconds).
    let t = std::time::Instant::now();
    loop {
        cx.update(|cx| view.read(cx).gpu.deliver_frames());
        draw(cx, window);
        if hovered(cx, &view).is_some() || !waiting(t) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_eq!(hovered(cx, &view), want, "the first answer at rest lights the plane under the pointer");
}

/// Heavy Part Studio feel (live drift-1120: on software GL a move off clears in 5-7 ms): with frames read back, a
/// hover cleared back to a frame drawn before shows that frame again without drawing, pixel for pixel, and picks answer
/// for it (back on the line, the line lights again). Reuse is opt-in (`NOSHAPE_FRAME_CACHE=1`) until a click after a
/// frame shown again draws on time.
#[gpui::test]
fn a_cleared_hover_shows_the_frame_drawn_before_without_drawing(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    // The frames kept to be shown again are those the pointer's moves draw: in full, as the recorded ones.
    noshape_render::worker::full_frames_only(true);
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "sketch-hover-reuse", Tool::CornerRect);
    click(cx, window, &view, (500., 300.));
    click(cx, window, &view, (650., 400.));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let (_, a, b) = lines_on_screen(cx, &view)[0];
    let on = (a + b) * 0.5;
    let pointer = Pointer::new(cx, window, &view);
    let off = [(-300.0, -200.0), (300.0, -200.0), (-300.0, 200.0), (300.0, 200.0), (0.0, -250.0)]
        .iter()
        .map(|(x, y)| on + DVec2::new(*x, *y))
        .find(|s| {
            pointer.move_to(cx, &view, *s);
            hovered(cx, &view).is_none()
        })
        .expect("a spot where nothing lights");
    let vp = cx.update(|cx| view.read(cx).viewport.clone());
    cx.update(|cx| vp.update(cx, |v, _| v.set_reuse_frames(true)));
    let (before, _) = settled_frame(cx, window, &view);
    let reused = cx.update(|cx| vp.read(cx).frames_reused());
    pointer.move_to(cx, &view, on);
    assert!(matches!(hovered(cx, &view), Some(Reference::SketchEntity { .. })), "the line lit");
    let (lit, _) = settled_frame(cx, window, &view);
    assert!(lit != before, "the lit line drawn");
    pointer.move_to(cx, &view, off);
    assert_eq!(hovered(cx, &view), None, "nothing lit off the line");
    // A frame is shown again only with none in flight: those a loaded GPU still holds (side-by-side test binaries queue
    // several) come back first, so the next frame asked for is the reuse, not a race against the readback.
    let t = std::time::Instant::now();
    while cx.update(|cx| vp.read(cx).frame_in_flight()) && waiting(t) {
        cx.update(|cx| view.read(cx).gpu.deliver_frames());
        draw(cx, window);
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let (after, w) = settled_frame(cx, window, &view);
    let reused = cx.update(|cx| vp.read(cx).frames_reused()) - reused;
    assert!(reused > 0, "the cleared frame shown again (none reused)");
    assert!(after == before, "the frame shown again is the one drawn before the hover: {}, lit {:?}", frame_diff(&before, &after, w), hovered(cx, &view));
    pointer.move_to(cx, &view, on);
    assert!(matches!(hovered(cx, &view), Some(Reference::SketchEntity { .. })), "back on the line, it lights again");
}

/// qa USER-HOVER-STAYS-LIT (v0.4.57, the user's flow): from each line of the rectangle the pointer sweeps off in 12
/// quick steps (16 ms apart) to a spot well outside it, crossing the rectangle on the way, and rests; nothing of the
/// sketch stays lit (the region the sweep crossed included), and back on the line the line lights again.
#[gpui::test]
fn a_quick_sweep_off_a_line_leaves_nothing_lit(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "sketch-hover-sweep", Tool::CornerRect);
    click(cx, window, &view, (500., 300.));
    click(cx, window, &view, (650., 400.));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let feature = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().feature);
    let lines = lines_on_screen(cx, &view);
    let pointer = Pointer::new(cx, window, &view);
    let centre = lines.iter().fold(DVec2::ZERO, |c, (_, a, b)| c + *a + *b) / (2.0 * lines.len() as f64);
    let lit_sketch = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let v = view.read(cx);
            let region = v.sketch.as_ref().and_then(|s| s.hover_region.clone());
            let ours = matches!(&v.hover, Some(Reference::SketchEntity { sketch, .. } | Reference::SketchRegion { sketch, .. }) if *sketch == feature);
            (ours || region.is_some()).then(|| format!("{:?} / region {region:?}", v.hover))
        })
    };
    let mut wrong = Vec::new();
    for (id, a, b) in &lines {
        let mid = (*a + *b) * 0.5;
        pointer.move_to(cx, &view, mid);
        // Off through the rectangle to 250 px beyond its centre, the other side.
        let far = centre + (centre - mid).normalize() * 250.0;
        for k in 1..=12 {
            let at = mid + (far - mid) * (k as f64 / 12.0);
            let win = pointer.window_point(cx, at);
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(win, None, Modifiers::default());
            cx.update(|cx| view.read(cx).gpu.deliver_frames());
            draw(cx, window);
            cx.executor().advance_clock(std::time::Duration::from_millis(16));
        }
        pointer.move_to(cx, &view, far);
        pointer.frames(cx, &view);
        if let Some(lit) = lit_sketch(cx) {
            wrong.push(format!("line {id}: after the sweep off it, still lit: {lit}"));
        }
        pointer.move_to(cx, &view, mid);
        let got = hovered(cx, &view);
        if !matches!(&got, Some(Reference::SketchEntity { sketch, entity }) if *sketch == feature && entity == id) {
            wrong.push(format!("line {id}: back on it, lit {got:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// skasm 11-18 (the user's hat15b, a 1440 × 900 window, its 145-feature list scrolled to the end, a sketch edited, n,
/// 14 wheel steps in): a line lit with the pointer ~10 px left of it. In windows of several sizes, the list at its top
/// and scrolled to the end: the viewport's origin is where its element is laid out, and the pointer on a line, placed
/// from that element, lights the line.
#[gpui::test]
fn the_pointer_lights_the_line_under_it_whatever_the_window_and_list(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let mut features = vec![serde_json::json!({ "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] })];
    for n in 1..=144 {
        features.push(serde_json::json!({ "type": "cPlane", "name": format!("Plane {n}"), "params": { "entities": ["plane:top"], "cplaneType": "OFFSET", "offset": format!("{n} mm") } }));
    }
    let mut wrong = Vec::new();
    for (w, h) in [(1440.0f32, 900.0f32), (1919.0, 1000.0), (1100.0, 700.0)] {
        for scrolled in [false, true] {
            let (window, view) = part_studio_from(cx, "pointer-origin", Some(serde_json::json!({ "units": "mm", "features": features })));
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_resize(gpui_kit::size(px(w), px(h)));
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            if scrolled {
                cx.update(|cx| view.read(cx).ui.list_scroll.set_offset(gpui_kit::point(px(0.), px(-100_000.))));
                draw(cx, window);
            }
            let (window, view) = sketch_in(cx, window, view, Tool::CornerRect);
            click(cx, window, &view, (300., 200.));
            click(cx, window, &view, (420., 330.));
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
            keys(cx, window, &["n"]);
            wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).viewport.read(cx).animation().is_none());
            let pointer = Pointer::new(cx, window, &view);
            pointer.frames(cx, &view);
            let laid = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("viewport-area").expect("the viewport's area").origin;
            let origin = cx.update(|cx| view.read(cx).viewport.read(cx).origin());
            if (f32::from(origin.x - laid.x)).abs() > 0.5 || (f32::from(origin.y - laid.y)).abs() > 0.5 {
                wrong.push(format!("{w}x{h} scrolled {scrolled}: viewport origin {origin:?}, laid out at {laid:?}"));
            }
            let feature = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().feature);
            for (id, a, b) in lines_on_screen(cx, &view).into_iter().filter(|(_, a, b)| (a.x - b.x).abs() < 1.0) {
                let on = (a + b) * 0.5;
                let at = gpui_kit::point(laid.x + px(on.x as f32), laid.y + px(on.y as f32));
                gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(at, None, Modifiers::default());
                pointer.hover_back(cx, &view);
                let got = hovered(cx, &view);
                if got != Some(Reference::SketchEntity { sketch: feature, entity: id }) {
                    wrong.push(format!("{w}x{h} scrolled {scrolled}: on vertical line {id} at ({:.0}, {:.0}): lit {got:?}", on.x, on.y));
                }
            }
            cx.update_window(window, |_, w, _| w.remove_window()).unwrap();
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// How two frames of width `w` (BGRA) differ: pixels, their bounds and the largest channel step.
fn frame_diff(a: &[u8], b: &[u8], w: usize) -> String {
    if a.len() != b.len() {
        return format!("sizes {} and {}", a.len(), b.len());
    }
    let (mut n, mut max, mut lo, mut hi) = (0, 0, (usize::MAX, usize::MAX), (0, 0));
    for (i, (p, q)) in a.chunks(4).zip(b.chunks(4)).enumerate() {
        let d = p.iter().zip(q).map(|(x, y)| x.abs_diff(*y)).max().unwrap_or(0);
        if d == 0 {
            continue;
        }
        let (x, y) = (i % w.max(1), i / w.max(1));
        (n, max, lo, hi) = (n + 1, max.max(d), (lo.0.min(x), lo.1.min(y)), (hi.0.max(x), hi.1.max(y)));
    }
    format!("{n} px differ (up to {max}) in {lo:?}..{hi:?}")
}

/// The presented frame's sRGB pixels (device px, BGRA in the image) and its width, after the scene settles.
pub(super) fn settled_frame(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>) -> (Vec<u8>, usize) {
    let vp = cx.update(|cx| view.read(cx).viewport.clone());
    let pointer = Pointer::new(cx, window, view);
    pointer.frames(cx, view);
    cx.update(|cx| vp.update(cx, |v, _| v.record_frames(true)));
    let t = std::time::Instant::now();
    // Until the current scene's frame is on screen: a scene set while the first frames were drawn (a slow runner's
    // preview, macOS CI 50624682633) left them showing the one before.
    while (cx.update(|cx| vp.read(cx).recorded_frames().len()) < 2 || cx.update(|cx| vp.read(cx).frame_pending())) && waiting(t) {
        // Asked for only once the last is back (a GPU slower than 10 ms a frame would always have one in flight).
        if !cx.update(|cx| vp.read(cx).frame_in_flight()) {
            cx.update(|cx| vp.update(cx, |v, cx| v.request_frame(cx)));
        }
        cx.update(|cx| view.read(cx).gpu.deliver_frames());
        draw(cx, window);
        cx.executor().advance_clock(std::time::Duration::from_millis(20));
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let img = cx.update(|cx| vp.read(cx).recorded_frames()).last().cloned().expect("a presented frame");
    cx.update(|cx| vp.update(cx, |v, _| v.record_frames(false)));
    let (w, h) = (img.size(0).width.0 as usize, img.size(0).height.0 as usize);
    let px = img.as_bytes(0).map(|b| b.to_vec()).unwrap_or_default();
    if let Ok(dir) = std::env::var("NOSHAPE_TEST_OUT") {
        static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let png = noshape_scene::png::encode_png(px.clone(), w as u32, h as u32, w as u32, h as u32).unwrap();
        std::fs::write(format!("{dir}/sketch-hl-{n}.png"), png).unwrap();
    }
    (px, w)
}

/// live2 hl-pixels-1118 (sketch mode, an active rectangle, normal to it), at 1× and 2×: a line ≈ 2 px blue (4 device px
/// at 2×); hovered a 5 px band (9 device px) holding an opaque #FFC685 rim; selected the same band in #FFA90A; a
/// point hovered an ~11–12 px disc with an #FFC685 rim, selected #FFA90A. (`NOSHAPE_TEST_OUT=<dir>` keeps the frames.)
#[gpui::test]
fn sketch_lines_and_points_light_as_live(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "sketch_lines_and_points_light_as_live", crate::theme::set_dark) {
        return;
    }
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let new = noshape_scene::view_look::new_look();
    let [hover, select] = [crate::theme::view().highlight.hover, crate::theme::view().highlight.selected].map(|c| [c.rgb8()[0], c.rgb8()[1], c.rgb8()[2]]);
    if !new {
        assert_eq!((hover, select), ([0xFF, 0xC6, 0x85], [0xFF, 0xA9, 0x0A]), "live's own");
    }
    let mut wrong = Vec::new();
    for scale in [1.0f32, 2.0] {
        let (window, view) = sketch_with(cx, &format!("sketch-hl-{scale}"), Tool::CornerRect);
        cx.update_window(window, |_, w, _| w.set_scale_factor(scale)).unwrap();
        click(cx, window, &view, (500., 300.));
        click(cx, window, &view, (650., 400.));
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
        // Normal to the sketch: its lines horizontal and vertical on screen.
        keys(cx, window, &["n"]);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).viewport.read(cx).animation().is_none());
        let lines = lines_on_screen(cx, &view);
        let (_, a, b) = *lines.iter().max_by(|x, y| (x.1.y + x.2.y).total_cmp(&(y.1.y + y.2.y))).unwrap();
        let mid = (a + b) * 0.5;
        let corner = if a.x < b.x { a } else { b };
        let (s, k) = (scale as f64, scale as usize);
        // sRGB pixels through `at`: down a column, or along a row.
        let cut = |px: &[u8], w: usize, at: DVec2, horizontal: bool| -> Vec<[u8; 3]> {
            let (cx0, cy0) = ((at.x * s).round() as i64, (at.y * s).round() as i64);
            let n = (12.0 * s) as i64;
            (-n..=n)
                .map(|d| {
                    let (x, y) = if horizontal { (cx0 + d, cy0) } else { (cx0, cy0 + d) };
                    let o = (y as usize * w + x as usize) * 4;
                    [px[o + 2], px[o + 1], px[o]]
                })
                .collect()
        };
        let show = |c: &[[u8; 3]]| c.iter().map(|c| format!("{:02X}{:02X}{:02X}", c[0], c[1], c[2])).collect::<Vec<_>>().join(" ");
        let away = mid + DVec2::new(40.0, 120.0);
        let pointer = Pointer::new(cx, window, &view);
        pointer.move_to(cx, &view, away);
        let (px, w) = settled_frame(cx, window, &view);
        let rest = cut(&px, w, mid + DVec2::new(20.0, 0.0), false);
        let blue = rest.iter().filter(|c| c[0] < 0x80 && c[2] > 0xC0).count();
        if !(k..=2 * k + 1).contains(&blue) {
            wrong.push(format!("{scale}x line at rest: {blue} blue px: {}", show(&rest)));
        }
        let band = |col: &[[u8; 3]], colour: [u8; 3], what: &str, wrong: &mut Vec<String>| {
            let lit: Vec<usize> = (0..col.len()).filter(|&i| col[i] != rest[i]).collect();
            let width = lit.last().zip(lit.first()).map_or(0, |(b, a)| b - a + 1);
            if !(4 * k..=6 * k + 1).contains(&width) || !col.contains(&colour) {
                wrong.push(format!("{scale}x line {what}: a {width} px band: {}", show(col)));
            }
        };
        pointer.move_to(cx, &view, mid);
        let (px, w) = settled_frame(cx, window, &view);
        band(&cut(&px, w, mid + DVec2::new(20.0, 0.0), false), hover, "hovered", &mut wrong);
        pointer.click(cx, &view, mid);
        pointer.move_to(cx, &view, away);
        let (px, w) = settled_frame(cx, window, &view);
        band(&cut(&px, w, mid + DVec2::new(20.0, 0.0), false), select, "selected", &mut wrong);
        // The point's disc: from its rim on the left (away from the lines) to the one on the right (within a few levels: a
        // point half a pixel off the row, as one placed at a whole pixel, shades its rim a little).
        let disc = |row: &[[u8; 3]], colour: [u8; 3], what: &str, wrong: &mut Vec<String>| {
            let near = |i: usize, within: u8| row[i].iter().zip(colour).all(|(a, b)| a.abs_diff(b) <= within);
            let rim: Vec<usize> = (0..row.len()).filter(|&i| near(i, 4)).collect();
            // (In New the line covers its middle too, in the point's colour once selected: twice the disc's free half.)
            let px = if new { (0..=row.len() / 2).find(|&i| near(i, 16)).map_or(0, |i| 2 * (row.len() / 2 - i) + 1) } else { rim.last().zip(rim.first()).map_or(0, |(b, a)| b - a + 1) };
            let width = px as f64 / s;
            if !(9.5..=12.5).contains(&width) {
                wrong.push(format!("{scale}x point {what}: a {width:.1} px disc: {}", show(row)));
            }
        };
        pointer.move_to(cx, &view, corner);
        let (px, w) = settled_frame(cx, window, &view);
        disc(&cut(&px, w, corner, true), hover, "hovered", &mut wrong);
        pointer.click(cx, &view, corner);
        pointer.move_to(cx, &view, away);
        let (px, w) = settled_frame(cx, window, &view);
        disc(&cut(&px, w, corner, true), select, "selected", &mut wrong);
        cx.update_window(window, |_, w, _| w.remove_window()).unwrap();
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// qa 11-18 SELFEEL-DBLCLICK-FACE-SKETCH (live2 11-17 sel-feel row 3), through the real pointer and the GPU's pick: a
/// part's top face double-clicked draws its feature's hidden sketch at the part's base (its curves in the scene) while
/// the feature and the sketch are related.
#[gpui::test]
fn a_face_double_clicked_draws_its_sketch_through_the_pointer(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    // qa's set-up: the two-blocks start, Part 2's top (Extrude 2 of Sketch 2).
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "dblclick-gpu", Some(starts["two-blocks"].clone()));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies.len() == 2);
    let pointer = Pointer::new(cx, window, &view);
    let at = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().filter(|b| b.kind == noshape_model::display::BodyKind::Solid).nth(1).unwrap();
        let top_z = b.mesh.positions.iter().map(|p| p[2]).fold(f32::MIN, f32::max);
        let top: Vec<glam::DVec3> = b.mesh.positions.iter().filter(|p| (p[2] - top_z).abs() < 1e-7).map(|p| glam::DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64)).collect();
        let c = top.iter().copied().sum::<glam::DVec3>() / top.len() as f64;
        v.viewport.read(cx).project(c).unwrap()
    });
    // (A frame of the opened studio first: the jump hit-tests the last one drawn.)
    draw(cx, window);
    pointer.move_to(cx, &view, at);
    // The face lit first (the jump's hover waits for the pause), then the double-click's sketch shown.
    let t = std::time::Instant::now();
    while cx.update(|cx| view.read(cx).viewport.read(cx).pick_under_pointer().flatten().is_none()) && waiting(t) {
        pointer.frames(cx, &view);
    }
    let win = pointer.window_point(cx, at);
    super::feel::double_click(cx, window, win);
    cx.run_until_parked();
    pointer.settle(cx, &view);
    let t = std::time::Instant::now();
    while cx.update(|cx| view.read(cx).sketches_shown_for_now().is_empty()) && waiting(t) {
        pointer.frames(cx, &view);
    }
    pointer.settle(cx, &view);
    pointer.move_to(cx, &view, at + DVec2::new(2.0, 0.0));
    let (related, shown, drawn) = cx.update(|cx| {
        let v = view.read(cx);
        let drawn = v.built.as_ref().is_some_and(|b| (1..20_000).filter_map(|i| b.picks.get(i)).any(|t| matches!(t.reference, Reference::SketchEntity { .. })));
        (v.related_features(cx).len(), v.sketches_shown_for_now().len(), drawn)
    });
    // Live feel/3d dblclick-face.png: drawn through the part, blue with its corner dots, as an edited sketch looks.
    let through = cx.update(|cx| {
        let sketch = view.read(cx).sketches_shown_for_now();
        view.update(cx, |v, cx| v.scene_options(cx).through_sketches.iter().filter(|f| sketch.contains(f)).count())
    });
    assert_eq!((related, shown, drawn, through), (2, 1, true, 1), "(related rows, sketches shown for now, its curves in the scene, drawn through the parts)");
}

/// live2 hover-time-1118: every move picks at once only while a sketch creation tool is active (live's
/// `alwaysPreHighlightOnMouseMove`: Line, Dimension); in a sketch with no tool, and outside a sketch, a fast move's pick
/// waits for the pause (the sketch's 270–300 ms with no tool vs ~30 ms with Dimension).
#[gpui::test]
fn only_a_sketch_tool_picks_on_every_move(cx: &mut TestAppContext) {
    let (window, view) = sketch_with(cx, "pick-on-move", Tool::Select);
    let at_once = |cx: &mut TestAppContext, tool: Option<Tool>| {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                match tool {
                    Some(t) => v.activate_tool(t, w, cx),
                    None => v.leave_sketch(cx),
                }
                v.push_tool_cursor(cx);
            })
        })
        .unwrap();
        cx.update(|cx| view.read(cx).viewport.read(cx).pick_on_move)
    };
    let got = [at_once(cx, Some(Tool::Line)), at_once(cx, Some(Tool::Dimension)), at_once(cx, Some(Tool::Select)), at_once(cx, None)];
    assert_eq!(got, [true, true, false, false], "(Line, Dimension, no tool, outside the sketch): every move picks at once");
}

/// qa REGION-PICK-SKETCH-SHOWN (live session-1118 step 5): with Extrude's "Faces and sketch regions" field active, a
/// small shown circle's region lights on its centre and between the centre and the rim, and from outside to 6 px past
/// the rim (live fc-1120 (3)): the field takes the circle for its region at its reach, not the centre point.
#[gpui::test]
fn a_small_circles_region_lights_in_a_region_field(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "region-field-small-circle", Tool::Circle);
    click(cx, window, &view, (575., 350.));
    click(cx, window, &view, (593., 350.));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let (feature, c, rim) = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().unwrap();
        let data = v.sketch_data(cx).unwrap();
        let circle = data.sketch.entities().find(|e| e.kind() == noshape_sketch::EntityKind::Circle).unwrap().id;
        let Some(noshape_sketch::Curve2::Circle { center, radius }) = data.sketch.curve(circle) else { panic!("a circle") };
        let vp = v.viewport.read(cx);
        let at = |a: f64| vp.project(ed.frame.to_world(center + DVec2::new(a.cos(), a.sin()) * radius)).unwrap();
        let c = vp.project(ed.frame.to_world(center)).unwrap();
        // The rim's screen point and outward normal at two places (the circle is an ellipse in iso).
        let rim = [0.0, std::f64::consts::FRAC_PI_2].map(|a| {
            let n = (at(a + 1e-4) - at(a - 1e-4)).perp().normalize();
            (at(a), if n.dot(at(a) - c) < 0.0 { -n } else { n })
        });
        (ed.feature, c, rim)
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.finish_sketch(w, cx);
        v.selection.clear();
        v.start_feature("extrude", w, cx);
    }))
    .unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_none() && !view.read(cx).ui_busy());
    let pointer = Pointer::new(cx, window, &view);
    // What is drawn lit (a curve under the field lights its region).
    let lit = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).highlighted_hover(cx));
    let region_lit = |cx: &mut TestAppContext| matches!(lit(cx).as_slice(), [Reference::SketchRegion { sketch, .. }] if *sketch == feature);
    let mut wrong = Vec::new();
    for off in [DVec2::ZERO, DVec2::new(5.0, 0.0), DVec2::new(0.0, -7.0)] {
        pointer.move_to(cx, &view, c + off);
        if !region_lit(cx) {
            wrong.push(format!("{off:?} off the centre: lit {:?}, not the region", lit(cx)));
        }
    }
    // Coming in from outside it lights 6 px past its rim, not 7 (live fc-1120 (3)).
    for (p, n) in rim {
        pointer.move_to(cx, &view, p + n * 20.0);
        let mut lit: Vec<bool> = (0..=9).rev().map(|d| {
            pointer.move_to(cx, &view, p + n * d as f64);
            region_lit(cx)
        }).collect();
        lit.reverse();
        if lit.iter().take(7).any(|l| !l) || lit[7..].iter().any(|l| *l) {
            wrong.push(format!("0..9 px outside the rim at {p:?} along {n:?}: lit {lit:?}"));
        }
    }
    // The click puts the region in Extrude's field.
    pointer.click(cx, &view, c + DVec2::new(5.0, 0.0));
    let picked = cx.update(|cx| match view.read(cx).edit.as_ref().and_then(|e| e.dialog.read(cx).feature.params.get("entities").cloned()) {
        Some(noshape_model::params::ParamValue::Query(refs)) => refs,
        _ => Vec::new(),
    });
    if !matches!(picked.as_slice(), [Reference::SketchRegion { sketch, .. }] if *sketch == feature) {
        wrong.push(format!("the click put {picked:?} in the field, not the region"));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// qa FLOW-REGION-UNDER-FACE-PICK (enclosure flow cell 61; live behaviours.md: a sketch region on a part's face wins
/// over the face under it): an open box's rim sketched over with a larger rectangle; in Extrude the rim's region
/// lights and is picked, not the rim face under it, and so is the ring beside the box once the preview covers it.
#[gpui::test]
fn a_sketch_region_on_a_rim_face_wins_over_the_face(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = part_studio_with(cx, "region-over-rim", |path| {
        let call = |ctx: &mut noshape_ops::Ctx, tool: &str, args: serde_json::Value| {
            let op = noshape_ops::registry::by_tool_name(tool).unwrap_or_else(|| panic!("no tool {tool}"));
            noshape_ops::registry::run(ctx, op, &args).unwrap_or_else(|e| panic!("{tool}: {e:?}")).value
        };
        // (The ops' session closed before the window opens the file.)
        {
            let ctx = &mut noshape_ops::Ctx::new();
            call(ctx, "document_create", serde_json::json!({ "path": path, "length_unit": "mm" }));
            let s1 = call(ctx, "sketch_create", serde_json::json!({ "plane": "plane:top" }))["sketch"].clone();
            let d = call(ctx, "sketch_draw", serde_json::json!({ "sketch": s1, "tool": "corner_rectangle", "points": [[0, 0], [60, 40]] }));
            call(ctx, "feature_add", serde_json::json!({ "type": "extrude", "params": { "entities": d["regions"].as_array().unwrap().iter().map(|r| r.get("id").unwrap_or(r).clone()).collect::<Vec<_>>(), "endBound": "BLIND", "depth": "30 mm", "operationType": "NEW" } }));
            call(ctx, "feature_add", serde_json::json!({ "type": "fillet", "params": { "entities": { "query": { "kind": "edges", "at": [[0, 0, 15], [60, 0, 15], [60, 40, 15], [0, 40, 15]] } }, "radius": "5 mm" } }));
            call(ctx, "feature_add", serde_json::json!({ "type": "shell", "params": { "entities": { "query": { "kind": "faces", "at": [[30, 20, 30]] } }, "thickness": "2 mm" } }));
            let rim = call(ctx, "query_entities", serde_json::json!({ "kind": "faces", "at": [[1, 20, 30]] }))["faces"][0]["id"].clone();
            let s2 = call(ctx, "sketch_create", serde_json::json!({ "plane": rim }))["sketch"].clone();
            call(ctx, "sketch_draw", serde_json::json!({ "sketch": s2, "tool": "corner_rectangle", "points": [[-6, -6, 30], [66, 46, 30]] }));
        }
        crate::session::Session::open(path).unwrap()
    });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.sketches.len() == 2 && !view.read(cx).display.bodies.is_empty());
    let sketch = cx.update(|cx| view.read(cx).display.sketches.iter().find(|s| s.name == "Sketch 2").expect("Sketch 2").feature);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let pointer = Pointer::new(cx, window, &view);
    let mut wrong = Vec::new();
    let on_screen = |cx: &mut TestAppContext, p: [f64; 3]| cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::from_array(p) * 0.001)).expect("on screen");
    for (what, p) in [("the rim", [1., 20., 30.]), ("the rim's far side", [59., 20., 30.]), ("the opening", [30., 20., 30.]), ("the outer ring", [-1., 20., 30.])] {
        let at = on_screen(cx, p);
        pointer.move_to(cx, &view, at);
        let got = hovered(cx, &view);
        if !matches!(&got, Some(Reference::SketchRegion { sketch: s, .. }) if *s == sketch) {
            wrong.push(format!("{what}: lit {got:?}, not a region of Sketch 2"));
        }
    }
    // As qa's flow: the opening first, then the rim, then the ring beside the box (over the preview, no part face behind).
    for p in [[30., 20., 30.], [1., 20., 30.], [-1., 20., 30.]] {
        let at = on_screen(cx, p);
        pointer.move_to(cx, &view, at);
        pointer.move_to(cx, &view, at + DVec2::new(1.0, 0.0));
        pointer.move_to(cx, &view, at);
        let got = hovered(cx, &view);
        if !matches!(&got, Some(Reference::SketchRegion { sketch: s, .. }) if *s == sketch) {
            wrong.push(format!("{p:?} in Extrude: lit {got:?}, not a region of Sketch 2"));
        }
        pointer.click(cx, &view, at);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        let rim = on_screen(cx, [1., 20., 30.]);
        pointer.move_to(cx, &view, rim + DVec2::new(2.0, 0.0));
        pointer.move_to(cx, &view, rim);
    }
    let picked = cx.update(|cx| match view.read(cx).edit.as_ref().and_then(|e| e.dialog.read(cx).feature.params.get("entities").cloned()) {
        Some(noshape_model::params::ParamValue::Query(refs)) => refs,
        _ => Vec::new(),
    });
    if !(picked.len() == 3 && picked.iter().all(|r| matches!(r, Reference::SketchRegion { sketch: s, .. } if *s == sketch))) {
        wrong.push(format!("the clicks on the opening, the rim and the outer ring put {picked:?} in the field, not three regions"));
    }
    // All of the sketch's regions clicked one by one keep a chip each; only its list row makes one "Faces of" chip
    // (qa cell 60w s13, live cell 62).
    let chips = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.read(cx).chip_labels("entities")).unwrap_or_default());
    if chips != vec!["Face of Sketch 2".to_string(); 3] {
        wrong.push(format!("the three clicked regions read {chips:?}, not three \"Face of Sketch 2\" chips"));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// What of `feature` is lit: the hover, the sketch editor's own hover (sketch mode) and a shown point's disc.
fn sketch_lit(cx: &mut TestAppContext, view: &Entity<PartStudioView>, feature: noshape_model::reference::FeatureId) -> Vec<String> {
    cx.update(|cx| {
        let v = view.read(cx);
        let mut lit = Vec::new();
        if let Some(h) = v.hover.as_ref().filter(|h| matches!(h, Reference::SketchEntity { sketch, .. } | Reference::SketchRegion { sketch, .. } if *sketch == feature)) {
            lit.push(format!("hover {h:?}"));
        }
        if let Some(e) = v.sketch.as_ref().and_then(|ed| ed.hover) {
            lit.push(format!("the editor's hover {e:?}"));
        }
        if v.sketch.is_none() && !v.midpoint_overlay(cx).is_empty() {
            lit.push("a point's disc".into());
        }
        lit
    })
}

/// qa P0 STALE-SKETCH-HOVER (b), in sketch mode: a line drawn, Esc, ONE move to empty space: its end lit under the
/// pointer goes dark with that move (it stayed lit until a second move).
#[gpui::test]
fn a_lines_lit_end_goes_dark_with_one_move_away(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "stale-end-gpu", Tool::Line);
    let pointer = Pointer::new(cx, window, &view);
    pointer.click(cx, &view, DVec2::new(400., 300.));
    pointer.move_to(cx, &view, DVec2::new(520., 300.));
    pointer.click(cx, &view, DVec2::new(520., 300.));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let feature = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().feature);
    let mut wrong = Vec::new();
    // Resting on the end, the line's chain going on (the pointer as qa's: still there after the click), then Esc.
    pointer.move_to(cx, &view, DVec2::new(521., 301.));
    eprintln!("stale-end: in Line on the end: lit {:?}", sketch_lit(cx, &view, feature));
    keys(cx, window, &["escape"]);
    pointer.frames(cx, &view);
    let tool = cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| ed.tool));
    eprintln!("stale-end: after Esc the tool {tool:?}, lit {:?}", sketch_lit(cx, &view, feature));
    pointer.move_to(cx, &view, DVec2::new(700., 480.));
    let lit = sketch_lit(cx, &view, feature);
    if !lit.is_empty() {
        wrong.push(format!("Esc on the end, one move away: still lit {lit:?}"));
    }
    // Lit in Select 2 px off the end, one move away.
    pointer.move_to(cx, &view, DVec2::new(522., 301.));
    if sketch_lit(cx, &view, feature).is_empty() {
        wrong.push("2 px off the end in Select: not lit".into());
    }
    pointer.move_to(cx, &view, DVec2::new(700., 480.));
    let lit = sketch_lit(cx, &view, feature);
    if !lit.is_empty() {
        wrong.push(format!("lit in Select, one move away: still lit {lit:?}"));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// qa P0 STALE-SKETCH-HOVER (b) and (a), outside sketch mode: a circle's centre point lit, then one move off (and a view
/// key under the resting pointer): nothing of the sketch stays lit; the circle drawn with its rim click last, ✓, then
/// moves away: its region's outline doesn't stay.
#[gpui::test]
fn a_shown_circles_centre_and_region_go_dark_with_the_move_away(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "stale-centre-gpu", Tool::Circle);
    let pointer = Pointer::new(cx, window, &view);
    pointer.click(cx, &view, DVec2::new(575., 350.));
    pointer.click(cx, &view, DVec2::new(665., 350.));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let feature = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().feature);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.finish_sketch(w, cx))).unwrap();
    wait_until(cx, window, |cx| view.read(cx).sketch.is_none() && !view.read(cx).ui_busy());
    pointer.frames(cx, &view);
    let mut wrong = Vec::new();
    for (k, at) in [(700., 500.), (300., 200.), (720., 150.)].into_iter().enumerate() {
        pointer.move_to(cx, &view, DVec2::new(at.0, at.1));
        let lit = sketch_lit(cx, &view, feature);
        if !lit.is_empty() {
            wrong.push(format!("after ✓ with the pointer on the rim, move {} away: lit {lit:?}", k + 1));
        }
    }
    let centre = cx.update(|cx| {
        let v = view.read(cx);
        let s = v.display.sketches.iter().find(|s| s.feature == feature).unwrap();
        let vp = v.viewport.read(cx);
        s.points.iter().filter_map(|q| vp.project(glam::DVec3::new(q.position[0] as f64, q.position[1] as f64, q.position[2] as f64))).min_by(|a, b| a.distance(DVec2::new(575., 350.)).total_cmp(&b.distance(DVec2::new(575., 350.)))).unwrap()
    });
    pointer.move_to(cx, &view, centre + DVec2::new(3., 2.));
    if sketch_lit(cx, &view, feature).is_empty() {
        wrong.push("3 px off the centre: the centre point not lit".into());
    }
    pointer.move_to(cx, &view, centre + DVec2::new(150., 140.));
    let lit = sketch_lit(cx, &view, feature);
    if !lit.is_empty() {
        wrong.push(format!("one move off the centre: lit {lit:?}"));
    }
    // 7 px off (in its square: live hover-pick-1120, -7 to +6): the point by its reach, the GPU's pick there the region,
    // also once the view has moved.
    pointer.move_to(cx, &view, centre.round() + DVec2::new(-6.5, 0.5));
    if !sketch_lit(cx, &view, feature).iter().any(|l| l.contains("SketchEntity")) {
        wrong.push("7 px off the centre: the centre point not lit".into());
    }
    keys(cx, window, &["shift"]);
    cx.update(|cx| view.update(cx, |v, cx| v.view(noshape_render::StandardView::Top, cx)));
    let t = std::time::Instant::now();
    while cx.update(|cx| pointer.vp.read(cx).animating()) && waiting(t) {
        pointer.frames(cx, &view);
    }
    // (The view's re-pick waits for 60 ms of quiet, then the GPU answers.)
    pointer.hover_back(cx, &view);
    // Away: the view put neither a point nor the rim within reach of the resting pointer (the rim can land there).
    let (away, at) = cx.update(|cx| {
        let v = view.read(cx);
        let s = v.display.sketches.iter().find(|s| s.feature == feature).unwrap();
        let vp = v.viewport.read(cx);
        let at = vp.pointer_position();
        let px = |q: &[f32; 3]| vp.project(glam::DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64));
        let to_segment = |a: DVec2, b: DVec2| {
            let t = ((at - a).dot(b - a) / (b - a).length_squared().max(1e-9)).clamp(0.0, 1.0);
            at.distance(a + (b - a) * t)
        };
        let points_away = s.points.iter().filter_map(|q| px(&q.position)).all(|q| q.distance(at) > 12.0);
        let rims_away = s.curves.iter().all(|c| c.points.windows(2).filter_map(|w| Some((px(&w[0])?, px(&w[1])?))).all(|(a, b)| to_segment(a, b) > 12.0));
        (points_away && rims_away, at)
    });
    let stale = |cx: &mut TestAppContext| sketch_lit(cx, &view, feature).into_iter().filter(|l| !l.contains("SketchRegion")).collect::<Vec<String>>();
    // The re-pick lands after the settle; a loaded runner (Windows CI) answers late: frames until it has, up to 30 s.
    let t = std::time::Instant::now();
    while away && !stale(cx).is_empty() && t.elapsed() < std::time::Duration::from_secs(30) {
        pointer.frames(cx, &view);
    }
    let lit = stale(cx);
    if away && !lit.is_empty() {
        wrong.push(format!("the view key moved the centre from under the resting pointer ({:.0}, {:.0}): lit {lit:?}", at.x, at.y));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// qa P0 STALE-SKETCH-HOVER (c) and (a): a sketch closed (✕, or ✓ from its dialog) with an end lit under the pointer
/// takes its lit look with it: no point's disc drawn where the cancelled sketch's end was, nothing lit after the pointer
/// comes back from the dialog's button over empty space.
#[gpui::test]
fn a_closed_sketchs_lit_end_goes_with_it(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let mut wrong = Vec::new();
    for cancel in [true, false] {
        let (window, view) = sketch_with(cx, if cancel { "closed-lit-x" } else { "closed-lit-ok" }, Tool::Line);
        let pointer = Pointer::new(cx, window, &view);
        pointer.click(cx, &view, DVec2::new(400., 300.));
        pointer.move_to(cx, &view, DVec2::new(520., 300.));
        pointer.click(cx, &view, DVec2::new(520., 300.));
        keys(cx, window, &["escape"]);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        let feature = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().feature);
        pointer.move_to(cx, &view, DVec2::new(522., 301.));
        if sketch_lit(cx, &view, feature).is_empty() {
            wrong.push(format!("cancel {cancel}: the end not lit 2 px off it"));
        }
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
            if cancel {
                v.cancel_edit(w, cx);
            } else {
                v.finish_sketch(w, cx);
            }
        }))
        .unwrap();
        wait_until(cx, window, |cx| view.read(cx).sketch.is_none() && !view.read(cx).ui_busy());
        pointer.frames(cx, &view);
        let lit = sketch_lit(cx, &view, feature);
        if cancel && !lit.is_empty() {
            wrong.push(format!("cancelled, the pointer still where the end was: lit {lit:?}"));
        }
        // (Where the dialog's button is: outside the graphics.)
        pointer.move_to(cx, &view, DVec2::new(-40., -40.));
        let lit = sketch_lit(cx, &view, feature);
        if !lit.is_empty() {
            wrong.push(format!("cancel {cancel}: closed, the pointer on its button: still lit {lit:?}"));
        }
        pointer.move_to(cx, &view, DVec2::new(700., 480.));
        let lit = sketch_lit(cx, &view, feature);
        if !lit.is_empty() {
            wrong.push(format!("cancel {cancel}: back over empty space: still lit {lit:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live sk2-1121 dim-circle-rims (default iso, ~3.2 px a mm): the Dimension tool lights a 5 mm circle round the Origin on
/// its rim either side, not the Origin at its centre, before and after a dimension between its rim and another circle's.
#[gpui::test]
fn a_small_circle_round_the_origin_lights_on_its_rim(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "sketch-hover-rims", Tool::Circle);
    cx.update(|cx| view.update(cx, |v, _| v.sketch.as_mut().unwrap().set_show_constraints(true)));
    let screen = |cx: &mut TestAppContext, x: f64, y: f64| {
        cx.update(|cx| {
            let v = view.read(cx);
            let ed = v.sketch.as_ref().unwrap();
            v.viewport.read(cx).project(ed.frame.to_world(DVec2::new(x, y) * 1e-3)).unwrap()
        })
    };
    for (c, r) in [((0., 0.), (5., 0.)), ((30., 0.), (38., 0.))] {
        let (a, b) = (screen(cx, c.0, c.1), screen(cx, r.0, r.1));
        click(cx, window, &view, (a.x, a.y));
        click(cx, window, &view, (b.x, b.y));
    }
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Dimension, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let (feature, circle) = cx.update(|cx| {
        let v = view.read(cx);
        let data = v.sketch_data(cx).unwrap();
        let c = data.sketch.entities().find(|e| matches!(data.sketch.curve(e.id), Some(noshape_sketch::Curve2::Circle { center, .. }) if center.length() < 1e-9)).unwrap().id;
        (v.sketch.as_ref().unwrap().feature, c.0)
    });
    let pointer = Pointer::new(cx, window, &view);
    let is_circle = |r: &Option<Reference>| matches!(r, Some(Reference::SketchEntity { sketch, entity }) if *sketch == feature && *entity == circle);
    let mut wrong = Vec::new();
    let mut rims = |cx: &mut TestAppContext, when: &str| {
        for x in [5., -5.] {
            let at = screen(cx, x, 0.);
            pointer.move_to(cx, &view, at);
            let got = hovered(cx, &view);
            if !is_circle(&got) {
                let o = screen(cx, 0., 0.);
                wrong.push(format!("{when}: at ({x}, 0) mm, {:.1} px from the centre, lit {got:?}", (at - o).length()));
            }
        }
    };
    rims(cx, "before a dimension");
    for (x, y) in [(5., 0.), (22., 0.), (15., -10.)] {
        let at = screen(cx, x, y);
        pointer.move_to(cx, &view, at);
        pointer.click(cx, &view, at);
    }
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("enter escape d");
    draw(cx, window);
    rims(cx, "after one");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live plane-behind-1121 (sk2-1121 dim-ellipse-axes): with the Dimension tool's ellipse picked no plane's face lights
/// (the Front plane's lights at (5, 25) mm before), a plane's outline still does, and a click at (5, 25) on nothing
/// dimensions the major axis (a label above the horizontal ellipse).
#[gpui::test]
fn an_ellipse_picked_for_a_dimension_takes_no_plane_face(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "sketch-hover-ellipse-planes", Tool::Ellipse);
    let screen = |cx: &mut TestAppContext, x: f64, y: f64| {
        cx.update(|cx| {
            let v = view.read(cx);
            let ed = v.sketch.as_ref().unwrap();
            v.viewport.read(cx).project(ed.frame.to_world(DVec2::new(x, y) * 1e-3)).unwrap()
        })
    };
    for (x, y) in [(0., 0.), (30., 0.), (0., 15.)] {
        let a = screen(cx, x, y);
        click(cx, window, &view, (a.x, a.y));
    }
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Dimension, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let pointer = Pointer::new(cx, window, &view);
    let plane = |r: &Option<Reference>| matches!(r, Some(Reference::Plane(_)));
    let above = screen(cx, 5., 25.);
    pointer.move_to(cx, &view, above);
    let before = hovered(cx, &view);
    assert!(plane(&before), "nothing picked: a plane's face lights at (5, 25) mm, lit {before:?}");
    // Just inside the Right plane's +y outline (75 mm out), 40 mm above the sketch plane.
    let edge = cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(0., 0.074, 0.04)).unwrap());
    pointer.move_to(cx, &view, edge);
    let edge_before = hovered(cx, &view);
    let rim = screen(cx, 0., 15.);
    pointer.move_to(cx, &view, rim);
    pointer.click(cx, &view, rim);
    let mut wrong = Vec::new();
    pointer.move_to(cx, &view, above);
    let got = hovered(cx, &view);
    if plane(&got) {
        wrong.push(format!("the ellipse picked: at (5, 25) mm lit {got:?}"));
    }
    pointer.move_to(cx, &view, edge);
    let got = hovered(cx, &view);
    if got != Some(Reference::Plane(DatumPlane::Right)) {
        wrong.push(format!("the ellipse picked: by the Right plane's outline lit {got:?} (before the pick {edge_before:?})"));
    }
    // Live's (40, 5) mm lies by the Right plane's +y outline: that lights it.
    let by_edge = screen(cx, 40., 5.);
    pointer.move_to(cx, &view, by_edge);
    let got = hovered(cx, &view);
    let (outline_d, vp_size) = cx.update(|cx| {
        let v = view.read(cx);
        let vp = v.viewport.read(cx);
        let c = [(0., 0.075, -0.075), (0., 0.075, 0.075)].map(|(x, y, z)| vp.project(glam::DVec3::new(x, y, z)).unwrap());
        let t = ((by_edge - c[0]).dot(c[1] - c[0]) / (c[1] - c[0]).length_squared()).clamp(0., 1.);
        ((c[0] + (c[1] - c[0]) * t).distance(by_edge), vp.pointer_position())
    });
    if got != Some(Reference::Plane(DatumPlane::Right)) {
        wrong.push(format!("the ellipse picked: at (40, 5) mm ({outline_d:.1} px from the Right plane's +y outline, pointer {vp_size:?}) lit {got:?}"));
    }
    pointer.move_to(cx, &view, above);
    pointer.click(cx, &view, above);
    let made = cx.update(|cx| view.read(cx).sketch_data(cx).unwrap().sketch.constraints().filter_map(|c| match c.kind { noshape_sketch::ConstraintKind::EllipseRadius { major, .. } => Some(major), _ => None }).collect::<Vec<_>>());
    if made != vec![true] {
        wrong.push(format!("a click at (5, 25) mm: ellipse dimensions {made:?}, want the major"));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live dimplane-1122 (behaviours "psui plane while dimensioning", qa FEEL-PLANE-LIT-WHILE-DIMENSIONING): with the
/// Dimension tool's line picked a plane lights only with the pointer on its outline (~2 px), never over its inside;
/// with nothing picked, over its face (any plane in front there).
#[gpui::test]
fn a_line_picked_for_a_dimension_lights_a_plane_only_on_its_outline(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "sketch-hover-dim-plane-outline", Tool::Line);
    let screen = |cx: &mut TestAppContext, x: f64, y: f64| {
        cx.update(|cx| {
            let v = view.read(cx);
            let ed = v.sketch.as_ref().unwrap();
            v.viewport.read(cx).project(ed.frame.to_world(DVec2::new(x, y) * 1e-3)).unwrap()
        })
    };
    for (x, y) in [(0., 10.), (30., 10.)] {
        let a = screen(cx, x, y);
        click(cx, window, &view, (a.x, a.y));
    }
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Dimension, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let pointer = Pointer::new(cx, window, &view);
    let lit = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).highlighted_hover(cx));
    let right = vec![Reference::Plane(DatumPlane::Right)];
    // Inside the Right plane, 40 mm above the sketch plane; and 1 px inside its +y outline at that height.
    let (inside, outline) = cx.update(|cx| {
        let vp = view.read(cx).viewport.read(cx);
        let p = |y: f64| vp.project(glam::DVec3::new(0., y, 0.04)).unwrap();
        let (o, c) = (p(0.075), p(0.0));
        (p(0.04), o + (c - o).normalize() * 1.0)
    });
    pointer.move_to(cx, &view, inside);
    assert!(matches!(lit(cx).as_slice(), [Reference::Plane(_)]), "nothing picked: a plane lights over its face, lit {:?}", lit(cx));
    let on_line = screen(cx, 15., 10.);
    pointer.move_to(cx, &view, on_line);
    pointer.click(cx, &view, on_line);
    pointer.move_to(cx, &view, inside);
    assert!(lit(cx).is_empty(), "the line picked: inside the Right plane nothing lights, lit {:?}", lit(cx));
    pointer.move_to(cx, &view, outline);
    assert_eq!(lit(cx), right, "the line picked: on the Right plane's outline it lights");
}

/// Live ui-parity sketch-fully-defined (11-25 retake; behaviours "psui plane while dimensioning" (3)): a 30 x 20
/// rectangle's bottom dimensioned 30 mm, its right side picked at (30, 10), the click at (38, 10) is on the Right plane's
/// outline and picks it (the line and the plane selected, no dimension placed, no value box), the pointer coming from
/// 2 mm short of it (the GPU's pick stands: ours placed the dimension).
#[gpui::test]
fn a_click_on_the_right_planes_outline_picks_it_for_the_dimension(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "sketch-hover-dim-outline-pick", Tool::CornerRect);
    // The scenario's scale: 0.275 mm a px.
    cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, cx| {
        let h = vp.size().y;
        vp.camera.distance = 0.275365e-3 * h * 0.5 / (vp.camera.fov_y * 0.5).tan();
        vp.request_frame(cx);
    });
    draw(cx, window);
    let screen = |cx: &mut TestAppContext, x: f64, y: f64| {
        cx.update(|cx| {
            let v = view.read(cx);
            let ed = v.sketch.as_ref().unwrap();
            v.viewport.read(cx).project(ed.frame.to_world(DVec2::new(x, y) * 1e-3)).unwrap()
        })
    };
    for (x, y) in [(0., 0.), (30., 20.18)] {
        let a = screen(cx, x, y);
        click(cx, window, &view, (a.x, a.y));
    }
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Dimension, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let pointer = Pointer::new(cx, window, &view);
    // The scenario first dimensions the bottom side 30 mm.
    for (x, y) in [(15., 0.), (15., -8.)] {
        let a = screen(cx, x, y);
        pointer.move_to(cx, &view, a);
        pointer.click(cx, &view, a);
    }
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("3 0 enter");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let side = screen(cx, 30., 10.);
    pointer.move_to(cx, &view, side);
    pointer.click(cx, &view, side);
    let at = screen(cx, 38., 10.);
    let outline = cx.update(|cx| {
        let v = view.read(cx);
        v.display.planes.iter().find(|q| q.reference == Reference::Plane(DatumPlane::Right)).map(|q| crate::part_studio::sketch::plane_outline_px(q, at, v.viewport.read(cx)))
    });
    // The pointer comes from the side: the GPU's pick (the sketch's own plane) stands from 2 mm short of the outline.
    let short = screen(cx, 36., 10.);
    pointer.move_to(cx, &view, short);
    pointer.move_to(cx, &view, at);
    let lit = cx.update(|cx| view.read(cx).highlighted_hover(cx));
    pointer.click(cx, &view, at);
    let got = cx.update(|cx| {
        let v = view.read(cx);
        let d = v.sketch_data(cx).unwrap();
        (v.sketch.as_ref().unwrap().tool_picks().len(), d.sketch.constraints().filter(|c| c.kind.is_dimension()).count(), v.dim_input.is_some())
    });
    assert!(got == (2, 1, false), "(model picks, dimensions, box) {got:?}; lit {lit:?}, {outline:?} px off the outline");
}

/// Live2 hm1223-feel-flangeP s186: Dimension on with nothing picked, a click on the Front plane's line inside a circle picks
/// the plane, not the circle's region; off the line nothing is picked.
#[gpui::test]
fn a_planes_line_through_a_region_is_picked_for_the_dimension(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "sketch-hover-dim-plane-in-region", Tool::Circle);
    // Normal to the sketch, the Front plane is a line.
    view.update(cx, |v, cx| v.view_normal(cx));
    wait_until(cx, window, |cx| !view.read(cx).viewport.read(cx).animating());
    draw(cx, window);
    let screen = |cx: &mut TestAppContext, x: f64, y: f64| {
        cx.update(|cx| {
            let v = view.read(cx);
            let ed = v.sketch.as_ref().unwrap();
            v.viewport.read(cx).project(ed.frame.to_world(DVec2::new(x, y) * 1e-3)).unwrap()
        })
    };
    for (x, y) in [(20., 6.), (32., 6.)] {
        let a = screen(cx, x, y);
        click(cx, window, &view, (a.x, a.y));
    }
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Dimension, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let pointer = Pointer::new(cx, window, &view);
    for (x, y, planes) in [(26., 3., 0), (20., 0., 1)] {
        let at = screen(cx, x, y);
        pointer.move_to(cx, &view, at);
        pointer.click(cx, &view, at);
        let picks = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().tool_picks().len());
        assert_eq!(picks, planes, "at ({x}, {y})");
    }
}

/// Live sketch-entity-copy-paste: a line right-clicked and copied from its menu, a right-click where its glyph row was
/// opens the plain sketch menu, Paste second: the menu ended the line's hover, so the row was gone by the Copy click
/// (ours kept the hover under the menu, and the row lingered from the pointer's return onto the glyph).
#[gpui::test]
fn a_right_click_where_a_copied_lines_glyphs_were_opens_the_sketch_menu(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "sketch-hover-copy-paste-menu", Tool::Line);
    // The scenario's scale: 0.275 mm a px.
    cx.update(|cx| view.read(cx).viewport.clone()).update(cx, |vp, cx| {
        let h = vp.size().y;
        vp.camera.distance = 0.275365e-3 * h * 0.5 / (vp.camera.fov_y * 0.5).tan();
        vp.request_frame(cx);
    });
    draw(cx, window);
    let screen = |cx: &mut TestAppContext, x: f64, y: f64| {
        cx.update(|cx| {
            let v = view.read(cx);
            let ed = v.sketch.as_ref().unwrap();
            v.viewport.read(cx).project(ed.frame.to_world(DVec2::new(x, y) * 1e-3)).unwrap()
        })
    };
    for (x, y) in [(0., 0.), (30., 0.)] {
        let a = screen(cx, x, y);
        click(cx, window, &view, (a.x, a.y));
    }
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape escape");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let pointer = Pointer::new(cx, window, &view);
    // Near the line's end, so the way from the menu to its glyph row crosses no line (past its end point's reach: 3 mm
    // off, 11 px, the pointer half a pixel right lit the point).
    let on_line = screen(cx, 25., 0.);
    pointer.move_to(cx, &view, on_line);
    // (The row is laid out on the frame after the hover.)
    wait_until(cx, window, |cx| !view.read(cx).ui.glyph_boxes.is_empty());
    let glyph = cx.update(|cx| view.read(cx).ui.glyph_boxes.first().map(|b| DVec2::new(f64::from(b.2) + 10.0, f64::from(b.3) + 10.0))).expect("the line's glyph row");
    pointer.right_click(cx, &view, on_line);
    let target = pointer.window_point(cx, glyph);
    let item = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("menu:Copy sketch entities").expect("Copy sketch entities").center();
    // As the scenario runner: three moves to each target, a rest, then the click.
    let mut from = pointer.window_point(cx, on_line);
    for to in [item, target] {
        for k in 1..=3 {
            let t = k as f32 / 3.0;
            let p = gpui_kit::point(from.x + (to.x - from.x) * t, from.y + (to.y - from.y) * t);
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(p, None, Modifiers::default());
            pointer.frames(cx, &view);
        }
        if to == item {
            cx.executor().advance_clock(std::time::Duration::from_millis(700));
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(item, Modifiers::default());
            pointer.settle(cx, &view);
        }
        from = to;
    }
    let held = cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref();
        format!("{:?}; glyphs {:?} for the pointer at {glyph:?}; hover {:?} / {:?}, linger {:?} at {:?}, row entity {:?}", ed.and_then(|ed| ed.hover_constraint), v.ui.glyph_boxes, ed.and_then(|ed| ed.hover), v.hover, v.ui.glyph_linger, cx.background_executor().now(), ed.and_then(|ed| ed.glyph_entity))
    });
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_mouse_down(target, gpui_kit::MouseButton::Right, Modifiers::default());
    vcx.simulate_mouse_up(target, gpui_kit::MouseButton::Right, Modifiers::default());
    pointer.settle(cx, &view);
    let rows: Vec<String> = cx.update(|cx| view.read(cx).context_menu.as_ref().map(|(_, m, _)| m.read(cx).labels()).unwrap_or_default()).into_iter().filter(|l| l != "———").collect();
    assert!(rows.get(1).map(String::as_str) == Some("Paste sketch entities") && !rows.iter().any(|r| r.starts_with("Delete")), "{rows:?}; glyph hover {held}");
}

/// Live sketch-fully-defined: with a side picked for a dimension, a click 1.5 px outside the Right plane's outline, over no
/// plane's face, picks the plane (the length placed before).
#[gpui::test]
fn a_click_just_outside_the_right_planes_outline_picks_it_for_the_dimension(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "sketch-hover-dim-outline-outside", Tool::CornerRect);
    let screen = |cx: &mut TestAppContext, x: f64, y: f64| {
        cx.update(|cx| {
            let v = view.read(cx);
            let ed = v.sketch.as_ref().unwrap();
            v.viewport.read(cx).project(ed.frame.to_world(DVec2::new(x, y) * 1e-3)).unwrap()
        })
    };
    for (x, y) in [(0., 0.), (30., 20.)] {
        let a = screen(cx, x, y);
        click(cx, window, &view, (a.x, a.y));
    }
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Dimension, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let pointer = Pointer::new(cx, window, &view);
    let side = screen(cx, 30., 10.);
    pointer.move_to(cx, &view, side);
    pointer.click(cx, &view, side);
    let near = screen(cx, 38., 10.);
    let at = cx.update(|cx| {
        let v = view.read(cx);
        let vp = v.viewport.read(cx);
        let q = v.display.planes.iter().find(|q| q.reference == Reference::Plane(DatumPlane::Right)).unwrap();
        let c = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(u, w)| vp.project(q.corner(u, w)).unwrap());
        let mid = vp.project(q.corner(0.0, 0.0)).unwrap();
        (0..4)
            .map(|k| {
                let (a, b) = (c[k], c[(k + 1) % 4]);
                let foot = a + (b - a) * ((near - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
                let n = DVec2::new(a.y - b.y, b.x - a.x).normalize();
                foot + n * 1.5 * (foot - mid).dot(n).signum()
            })
            .min_by(|x, y| x.distance(near).total_cmp(&y.distance(near)))
            .unwrap()
    });
    pointer.move_to(cx, &view, at);
    let lit = cx.update(|cx| view.read(cx).highlighted_hover(cx));
    pointer.click(cx, &view, at);
    let got = cx.update(|cx| {
        let v = view.read(cx);
        let d = v.sketch_data(cx).unwrap();
        (v.sketch.as_ref().unwrap().tool_picks().len(), d.sketch.constraints().filter(|c| c.kind.is_dimension()).count(), v.dim_input.is_some())
    });
    assert!(got == (2, 0, false), "(model picks, dimensions, box) {got:?}; lit {lit:?} at {at:?}");
}

/// qa SKETCH-DIM-PLACE-PICKS-PLANE (workflow 01 steps 15-20, live: a linear dimension of the side): with the pointer
/// last over the Front plane's face (lit, nothing picked yet), a quick click on the rectangle's right side and then beside
/// it places the side's length; the stale hover's plane, off its outline, isn't picked (a 90° angle to Front before).
#[gpui::test]
fn a_quick_placement_click_after_a_plane_hover_places_the_length(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "sketch-hover-dim-quick-place", Tool::CornerRect);
    let screen = |cx: &mut TestAppContext, x: f64, y: f64| {
        cx.update(|cx| {
            let v = view.read(cx);
            let ed = v.sketch.as_ref().unwrap();
            v.viewport.read(cx).project(ed.frame.to_world(DVec2::new(x, y) * 1e-3)).unwrap()
        })
    };
    for (x, y) in [(0., 0.), (40., 30.)] {
        let a = screen(cx, x, y);
        click(cx, window, &view, (a.x, a.y));
    }
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Dimension, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let pointer = Pointer::new(cx, window, &view);
    // Inside the Front plane's face, 40 mm above the sketch.
    let before = cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(0.02, 0.0, 0.04)).unwrap());
    pointer.move_to(cx, &view, before);
    assert_eq!(hovered(cx, &view), Some(Reference::Plane(DatumPlane::Front)), "nothing picked: the Front plane lit under the pointer");
    for (x, y) in [(40., 15.), (48., 15.)] {
        let a = screen(cx, x, y);
        click(cx, window, &view, (a.x, a.y));
    }
    keys(cx, window, &["2", "5", "enter"]);
    let right = cx.update(|cx| {
        let data = view.read(cx).sketch_data(cx).expect("sketch data");
        data.sketch.entities().find_map(|e| match data.sketch.curve(e.id) {
            Some(noshape_sketch::Curve2::Line { a, b }) if a.x > 0.03 && b.x > 0.03 => Some((b - a).length()),
            _ => None,
        })
    });
    let right = right.expect("the rectangle's right side");
    assert!((right - 0.025).abs() < 1e-9, "the right side dimensioned to 25 mm, it is {:.4} mm", right * 1e3);
}

/// The pixels across a point marker's middle row, drawn alone at a device pixel ratio of 2 (as the user's shots), from
/// its centre out to `reach` px.
fn marker_row(sprites: &[noshape_render::PointSprite], reach: i32) -> Vec<[u8; 3]> {
    use noshape_render::{Camera, Drawable, Instance, PointData, RenderParams, Renderer, Scene, StandardView, Style};
    let mut r = Renderer::new().expect("a renderer");
    let points = PointData { points: sprites.iter().map(|p| noshape_render::PointSprite { position: [0.0; 3], ..*p }).collect() };
    let scene = Scene { instances: vec![Instance::new(Drawable::Points(r.upload_points(&points))).per_primitive_color()], ..Default::default() };
    let mut cam = Camera::default();
    cam.set_view(StandardView::Front);
    cam.fit_sphere(glam::DVec3::ZERO, 0.03, 1.0);
    let size = 96u32;
    let f = r.render(RenderParams { scene: &scene, camera: &cam, width: size, height: size, device_pixel_ratio: 2.0, style: &Style::default(), pick: false }).expect("a frame");
    let (w, c) = (f.width as i32, (f.width / 2) as i32);
    let mid = (f.height / 2) as i32;
    (0..=reach).map(|dx| {
        let i = ((mid * w + c + dx) * 4) as usize;
        [f.bgra[i + 2], f.bgra[i + 1], f.bgra[i]]
    }).collect()
}

/// User 11-21 (hover-point / hover-point-on-selected-edge shots, 2x): an edge midpoint arrived at along the edge is an
/// opaque orange marker with no dark outline: a light centre (#ffd8ac; on a selected edge solid orange #ffb32e) about 3 px out, a
/// darker ring at about 5 px, the orange disc at 9-10 px, nothing past 12 px.
#[gpui::test]
fn a_hovered_edge_midpoints_marker_has_lives_pixels(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "a_hovered_edge_midpoints_marker_has_lives_pixels", crate::theme::set_dark) {
        return;
    }
    let Some(_gpu) = gpu_pointer() else { return };
    let (_window, view, _top, _) = block_part(cx, "edge-mid-pixels");
    let edge = cx.update(|cx| {
        let v = view.read(cx);
        let b = v.display.bodies.iter().find(|b| b.kind == noshape_model::display::BodyKind::Solid).expect("the part");
        b.edge_refs.iter().find(|e| v.edge_midpoint(e).is_some()).expect("an edge with ends").clone()
    });
    // Live's row through the marker's centre, px 0..=12 out (hover-point-onshape.png, the left half mirrored).
    let live_plain: [[u8; 3]; 13] = [
        [255, 216, 172], [255, 216, 172], [255, 216, 172], [249, 210, 165], [201, 160, 114], [192, 149, 100], [203, 158, 106],
        [217, 169, 114], [237, 186, 128], [247, 193, 132], [249, 194, 132], [157, 140, 120], [115, 115, 115],
    ];
    let new = noshape_scene::view_look::new_look();
    let point = &crate::theme::view().point;
    let of = |own: noshape_theme::Color, live: [u8; 3]| if new { [own.rgb8()[0], own.rgb8()[1], own.rgb8()[2]] } else { live };
    let (ring, disc) = (of(point.hover.ring, live_plain[5]), of(point.hover.disc, live_plain[9]));
    let mut wrong = Vec::new();
    for selected in [false, true] {
        let sprites = view.update(cx, |v, cx| {
            v.selection = if selected { vec![edge.clone()] } else { Vec::new() };
            v.hover = Some(Reference::Implicit { on: Box::new(edge.clone()), inference: noshape_model::reference::Inference::Midpoint });
            v.midpoint_sprites(cx)
        });
        let row = marker_row(&sprites, 12);
        eprintln!("marker row (selected {selected}): {row:?}");
        let near = |a: [u8; 3], b: [u8; 3], tol: i32| a.iter().zip(b).all(|(x, y)| (*x as i32 - y as i32).abs() <= tol);
        let centre = if selected { of(point.hover_on_selected.center, [255, 179, 46]) } else { of(point.hover.center, live_plain[0]) };
        for (dx, want, tol) in [(0, centre, 12), (1, centre, 12), (5, ring, 30), (9, disc, 24)] {
            if !near(row[dx], want, tol) {
                wrong.push(format!("selected {selected}: {dx} px out {:?}, not {want:?}", row[dx]));
            }
        }
        if let Some((dx, p)) = row.iter().enumerate().find(|(_, p)| p.iter().all(|c| *c < 60)) {
            wrong.push(format!("selected {selected}: a dark outline pixel {p:?} {dx} px out (live has none)"));
        }
        if near(row[12], disc, 30) {
            wrong.push(format!("selected {selected}: still orange 12 px out {:?}", row[12]));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live walk3-1121 (6a), qa FEEL-TANGENT-ARC-AT-ORIGIN: with the real pointer and the GPU's picks, a line ended on the
/// Origin, then Tangent arc clicked there and at (15, 12) mm: the arc is made, Tangent to the line (qa's 11-22 take saw
/// a dashed straight preview and no arc; not reproduced here).
#[gpui::test]
fn a_tangent_arc_from_a_line_end_on_the_origin_with_the_pointer(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "tarc-origin-pointer", Tool::Line);
    let px = |cx: &mut TestAppContext, p: DVec2| -> DVec2 {
        cx.update(|cx| {
            let v = view.read(cx);
            let ed = v.sketch.as_ref().expect("sketch mode");
            v.viewport.read(cx).project(ed.frame.to_world(p)).expect("on screen")
        })
    };
    let pointer = Pointer::new(cx, window, &view);
    let origin = px(cx, DVec2::ZERO);
    let start = px(cx, DVec2::new(-0.03, 0.0));
    click(cx, window, &view, (start.x, start.y));
    click(cx, window, &view, (origin.x, origin.y));
    keys(cx, window, &["escape"]);
    let lines = cx.update(|cx| view.read(cx).sketch_data(cx).map_or(0, |d| d.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Line).count()));
    assert_eq!(lines, 1, "the line to the origin");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::TangentArc, w, cx))).unwrap();
    pointer.click(cx, &view, origin);
    let end = px(cx, DVec2::new(0.015, 0.012));
    pointer.move_to(cx, &view, (origin + end) * 0.5);
    pointer.click(cx, &view, end);
    let (arcs, tangent, msg) = cx.update(|cx| {
        let v = view.read(cx);
        let d = v.sketch_data(cx).expect("sketch data");
        let arcs = d.sketch.entities().filter(|e| e.kind() == noshape_sketch::EntityKind::Arc).count();
        let tangent = d.sketch.constraints().any(|c| matches!(c.kind, noshape_sketch::ConstraintKind::Tangent { .. }));
        let kinds: Vec<_> = d.sketch.constraints().map(|c| format!("{:?}", c.kind)).chain(d.sketch.entities().filter_map(|e| d.sketch.curve(e.id)).map(|c| format!("{c:?}"))).collect();
        (arcs, tangent, (v.sketch.as_ref().and_then(|ed| ed.message.clone()), kinds))
    });
    assert_eq!(arcs, 1, "the arc made ({msg:?}; line from {start:?} to the origin at {origin:?})");
    assert!(tangent, "Tangent to the line");
}

/// Live tarc581 (live2 12-09, Top, a line's end E): with Tangent arc on and in Select, E lights while the centre of the
/// pixel under the pointer is within 8 px of E on both axes (a 16 px square: k 8 on the diagonal, 11.3 px off, still
/// lit), the line from its own reach inward; a click starts the arc where E or the line is lit (at E, tangent), and
/// nowhere else. Walked as live: the pointer at E + k per axis on 8 directions.
#[gpui::test]
fn a_lines_end_lights_and_starts_a_tangent_arc_in_its_8_px_square(cx: &mut TestAppContext) {
    if !in_classics_view_in_both_looks(module_path!(), "a_lines_end_lights_and_starts_a_tangent_arc_in_its_8_px_square") {
        return;
    }
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "tarc581-square", Tool::Line);
    let px = |cx: &mut TestAppContext, p: DVec2| -> DVec2 {
        cx.update(|cx| {
            let v = view.read(cx);
            let ed = v.sketch.as_ref().expect("sketch mode");
            v.viewport.read(cx).project(ed.frame.to_world(p)).expect("on screen")
        })
    };
    let (s, e) = (px(cx, DVec2::new(-0.02, 0.0)), px(cx, DVec2::new(0.0103, 0.0)));
    click(cx, window, &view, (s.x, s.y));
    click(cx, window, &view, (e.x, e.y));
    keys(cx, window, &["escape"]);
    let (feature, line, end) = cx.update(|cx| {
        let v = view.read(cx);
        let d = v.sketch_data(cx).expect("sketch data");
        let line = d.sketch.entities().find(|x| x.kind() == noshape_sketch::EntityKind::Line).expect("the line").id;
        let (a, b) = d.sketch.endpoints(line).expect("its ends");
        let far = |q: noshape_sketch::EntityId| d.sketch.point(q).map_or(0.0, |q| q.x);
        (v.sketch.as_ref().expect("sketch mode").feature, line.0, if far(a) > far(b) { a } else { b })
    });
    let at = px(cx, cx.update(|cx| view.read(cx).sketch_data(cx).and_then(|d| d.sketch.point(end)).expect("E")));
    let lit = |cx: &mut TestAppContext| match hovered(cx, &view) {
        Some(Reference::SketchEntity { sketch, entity }) if sketch == feature => Some(entity),
        _ => None,
    };
    // Live's rule, from the pixel the pointer lands on; the line by the pointer's own distance (7 lit, 8.6 not).
    let in_square = |p: DVec2| ((p.floor() + DVec2::splat(0.5)) - at).abs().max_element() <= 8.0;
    let to_line = |p: DVec2| {
        let (d, t) = (at - s, ((p - s).dot(at - s) / (at - s).length_squared()).clamp(0.0, 1.0));
        (s + d * t - p).length()
    };
    let walk: Vec<DVec2> = [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)]
        .into_iter()
        .flat_map(|(x, y)| [0.0, 6.0, 7.0, 8.0, 9.0, 12.0].map(|k| at + DVec2::new(x, y) * k))
        .collect();
    let pointer = Pointer::new(cx, window, &view);
    let mut wrong = Vec::new();
    for tool in [Tool::TangentArc, Tool::Select] {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(tool, w, cx))).unwrap();
        pointer.move_to(cx, &view, at + DVec2::new(40.0, 40.0));
        for p in &walk {
            pointer.move_to(cx, &view, *p);
            let got = lit(cx);
            let want = if in_square(*p) { Some(end.0) } else if to_line(*p) <= 7.0 { Some(line) } else if to_line(*p) >= 8.6 { None } else { continue };
            if got != want {
                wrong.push(format!("{tool:?}: the pointer {:?} px from E lit {got:?}, live {want:?} (E {}, the line {line})", *p - at, end.0));
            }
        }
    }
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::TangentArc, w, cx))).unwrap();
    for p in &walk {
        let want = in_square(*p) || to_line(*p) <= 7.0;
        if !want && to_line(*p) < 8.6 {
            continue;
        }
        pointer.click(cx, &view, *p);
        let started = cx.update(|cx| view.read(cx).sketch.as_ref().is_some_and(|ed| !ed.clicks_empty()));
        if started != want {
            wrong.push(format!("a click {:?} px from E started an arc: {started}, live {want}", *p - at));
        }
        keys(cx, window, &["escape"]);
        if cx.update(|cx| view.read(cx).sketch.as_ref().is_some_and(|ed| ed.tool != Tool::TangentArc)) {
            cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::TangentArc, w, cx))).unwrap();
        }
    }
    // On the line 12 px in, the arc starts at E, tangent to it.
    pointer.click(cx, &view, at - (at - s).normalize() * 12.0);
    pointer.move_to(cx, &view, at + DVec2::new(20.0, -10.0));
    pointer.click(cx, &view, at + DVec2::new(28.0, -28.0));
    let (from_e, tangent) = cx.update(|cx| {
        let d = view.read(cx).sketch_data(cx).expect("sketch data");
        let e = d.sketch.point(end).expect("E");
        let arc = d.sketch.entities().find(|x| x.kind() == noshape_sketch::EntityKind::Arc).map(|x| x.id);
        let ends = arc.and_then(|a| d.sketch.endpoints(a)).map(|(a, b)| [a, b].map(|q| d.sketch.point(q).map_or(f64::MAX, |q| (q - e).length())));
        (ends.is_some_and(|x| x.iter().any(|l| *l < 1e-9)), d.sketch.constraints().any(|c| matches!(c.kind, noshape_sketch::ConstraintKind::Tangent { .. })))
    });
    if !(from_e && tangent) {
        wrong.push(format!("a click on the line 12 px in, then at E + (28, -28): an arc from E {from_e}, Tangent {tangent}"));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live 587 p1a (live2 12-10, Line tool before its first click): a line's end E lights only while the snap or the H / V
/// through it takes it. A fresh jump 7 px off lights it and the click lands on E; 8 px off lights nothing of it and the
/// click lands at its pixel; the same on the diagonal (live 590). Walking out from E it stays lit 12 px along its
/// horizontal and vertical; the diagonal lets go at 8, and so does a walk in along the line (the line lit from 8).
/// Pointers on whole pixels, as a browser's.
#[gpui::test]
fn a_line_tools_point_lights_only_while_its_snap_or_alignment_takes_it(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "line587-point-light", Tool::Line);
    // Looking straight down at the sketch, as live's take: the screen's axes are the sketch's.
    let pointer = Pointer::new(cx, window, &view);
    cx.update(|cx| view.update(cx, |v, cx| v.view(noshape_render::StandardView::Top, cx)));
    let t = std::time::Instant::now();
    while cx.update(|cx| pointer.vp.read(cx).animating()) && waiting(t) {
        pointer.frames(cx, &view);
    }
    let px = |cx: &mut TestAppContext, p: DVec2| -> DVec2 {
        cx.update(|cx| {
            let v = view.read(cx);
            let ed = v.sketch.as_ref().expect("sketch mode");
            v.viewport.read(cx).project(ed.frame.to_world(p)).expect("on screen")
        })
    };
    let (s, e) = (px(cx, DVec2::new(-0.02, 0.006)), px(cx, DVec2::new(0.0103, 0.006)));
    click(cx, window, &view, (s.x, s.y));
    click(cx, window, &view, (e.x, e.y));
    keys(cx, window, &["escape"]);
    sketch_in_tool(cx, window, view.clone(), Tool::Line);
    let (feature, end) = cx.update(|cx| {
        let v = view.read(cx);
        let d = v.sketch_data(cx).expect("sketch data");
        let line = d.sketch.entities().find(|x| x.kind() == noshape_sketch::EntityKind::Line).expect("the line").id;
        let (a, b) = d.sketch.endpoints(line).expect("its ends");
        let far = |q: noshape_sketch::EntityId| d.sketch.point(q).map_or(0.0, |q| q.x);
        (v.sketch.as_ref().expect("sketch mode").feature, if far(a) > far(b) { a } else { b })
    });
    let at = px(cx, cx.update(|cx| view.read(cx).sketch_data(cx).and_then(|d| d.sketch.point(end)).expect("E")));
    // (A point the tool acquired stays drawn lit with nothing else hovered: live line-linger-1124.)
    let lit = |cx: &mut TestAppContext| match hovered(cx, &view) {
        Some(Reference::SketchEntity { sketch, entity }) => sketch == feature && entity == end.0,
        Some(_) => false,
        None => cx.update(|cx| view.read(cx).sketch.as_ref().and_then(|ed| ed.acquired)) == Some(end),
    };
    let away = at + DVec2::new(60.0, 60.0);
    let mut wrong = Vec::new();
    for (dir, lets_go) in [(DVec2::new(1.0, 0.0), None), (DVec2::new(0.0, -1.0), None), (DVec2::new(1.0, -1.0), Some(8)), (DVec2::new(-1.0, 0.0), Some(8))] {
        pointer.move_to(cx, &view, away);
        for k in 0..=12 {
            pointer.move_to(cx, &view, (at + dir * f64::from(k)).floor());
            let want = lets_go.is_none_or(|g| k < g);
            if lit(cx) != want {
                wrong.push(format!("walking out {dir:?} at {k} px: E lit {}, live {want}", !want));
            }
        }
    }
    for (off, want) in [(DVec2::new(7.0, 0.0), true), (DVec2::new(8.0, 0.0), false), (DVec2::new(0.0, -7.0), true), (DVec2::new(0.0, -8.0), false), (DVec2::new(7.0, -7.0), true), (DVec2::new(8.0, -8.0), false)] {
        // (Escape and undo leave the tool: back to Line for each jump.)
        if cx.update(|cx| view.read(cx).sketch.as_ref().is_some_and(|ed| ed.tool != Tool::Line)) {
            sketch_in_tool(cx, window, view.clone(), Tool::Line);
        }
        pointer.move_to(cx, &view, away);
        let q = (at + off).floor();
        pointer.move_to(cx, &view, q);
        if lit(cx) != want {
            wrong.push(format!("a jump {off:?} px off: E lit {}, live {want}", !want));
        }
        let lines = |cx: &mut TestAppContext| -> Vec<noshape_sketch::EntityId> {
            cx.update(|cx| view.read(cx).sketch_data(cx).map_or(Vec::new(), |d| d.sketch.entities().filter(|x| x.kind() == noshape_sketch::EntityKind::Line).map(|x| x.id).collect()))
        };
        let before = lines(cx);
        pointer.click(cx, &view, q);
        pointer.move_to(cx, &view, at + DVec2::new(28.0, -28.0));
        pointer.click(cx, &view, at + DVec2::new(28.0, -28.0));
        keys(cx, window, &["escape"]);
        let new: Vec<_> = lines(cx).into_iter().filter(|l| !before.contains(l)).collect();
        let made = !new.is_empty();
        let start = cx.update(|cx| {
            let d = view.read(cx).sketch_data(cx).expect("sketch data");
            let e = d.sketch.point(end)?;
            new.first().and_then(|l| d.sketch.endpoints(*l)).and_then(|(a, _)| d.sketch.point(a)).map(|a| a - e)
        });
        let ok = start.is_some_and(|d| if want { d.length() < 1e-9 } else { d.length() > 1e-6 });
        if !ok {
            wrong.push(format!("a click {off:?} px off started the line {start:?} from E (live: {})", if want { "on E" } else { "off E, at its pixel" }));
        }
        if made {
            keys(cx, window, &["secondary-z"]);
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live tg110-align-point s9 through the real pointer and the GPU's pick: with Sketch 1 in Tag's Sketch profile, a click
/// on its corner (60, 40, 0) reaches the corner (the field takes any part of a sketch for it) and toggles Sketch 1 off.
#[gpui::test]
fn a_click_on_a_tags_sketch_corner_toggles_the_sketch_off_through_the_pointer(cx: &mut TestAppContext) {
    use noshape_scene::builder::{PickKind, PickTarget};
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let doc = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [60, 40]] }] }
    ] });
    let (window, view) = part_studio_from(cx, "tag-corner-gpu", Some(doc));
    cx.update_window(window, |_, w, _| w.activate_window()).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.sketches.len() == 1);
    let (sketch, region) = cx.update(|cx| {
        let s = &view.read(cx).display.sketches[0];
        (s.feature, Reference::SketchRegion { sketch: s.feature, key: s.regions[0].key.clone() })
    });
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("tag", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let d = cx.update(|cx| view.read(cx).edit.as_ref().expect("the dialog").dialog.clone());
    cx.update(|cx| view.update(cx, |v, cx| v.pick(PickTarget { reference: region, kind: PickKind::SketchRegion, anchor: None }, cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(cx.update(|cx| d.read(cx).feature.params.query("sketch").to_vec()), vec![Reference::Sketch(sketch)]);
    let pointer = Pointer::new(cx, window, &view);
    pointer.frames(cx, &view);
    let corner = cx.update(|cx| view.read(cx).viewport.read(cx).project(glam::DVec3::new(0.06, 0.04, 0.0)).unwrap());
    pointer.click(cx, &view, corner + DVec2::new(0.3, -0.4));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(cx.update(|cx| d.read(cx).feature.params.query("sketch").to_vec()), vec![], "the corner toggles Sketch 1 off");
}
