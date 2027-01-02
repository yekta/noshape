//! What only Noshape's own look has. The look is the process's (`NOSHAPE_THEME`), so each theme has a run of its own.

use super::feel::gpu_pointer;
use super::hover_matrix::{Matrix, matrix_studio, matrix_studio_from};
use super::*;
use crate::part_studio::value_ink::Value;
use gpui_kit::component::v_flex;
use gpui_kit::{Context, MouseButton, Pixels, VisualTestContext, point};
use noshape_theme::Color;
use std::sync::Arc;

/// Whether this is a theme's own run; else it starts `test` in one for each new theme.
fn in_theme(test: &str) -> bool {
    noshape_ui_test_support::run_in_each_theme(module_path!(), test, crate::theme::set_dark).is_none()
}

fn in_every_look(test: &str) -> bool {
    noshape_ui_test_support::run_in_every_look(module_path!(), test, crate::theme::set_dark)
}

/// How many corners the top rim of a 20 mm wide round at the origin has in the faces of each part of `d` that has one.
fn rims(d: &noshape_model::display::StudioDisplay, top: f32) -> Vec<usize> {
    let corners = |m: &noshape_model::display::MeshBuffers| {
        let on_rim = m.indices.iter().map(|&i| m.positions[i as usize]).filter(|p| (p[2] - top).abs() < 1e-6 && (p[0].hypot(p[1]) - 0.01).abs() < 1e-6);
        on_rim.map(|p| (p[1].atan2(p[0]).to_degrees().rem_euclid(360.) * 10.).round() as i32 % 3600).collect::<std::collections::HashSet<_>>().len()
    };
    d.bodies.iter().map(|b| corners(&b.mesh)).filter(|&n| n > 0).collect()
}

/// A round part stays round while a dialog is open: the part as it was before the feature and the body a Remove takes
/// away are drawn with 72 corners a circle, as live draws a part, once their quick preview with 12 has shown.
#[gpui::test]
fn a_round_part_stays_round_under_an_open_dialog(cx: &mut TestAppContext) {
    // Classic too, in this run.
    in_theme("a_round_part_stays_round_under_an_open_dialog");
    let extrude = |name: &str, of: &str, depth: &str, op: &str| serde_json::json!({ "type": "extrude", "name": name, "params": { "entities": [of], "endBound": "BLIND", "depth": depth, "operationType": op, "oppositeDirection": false } });
    for (op, depth, tool_top) in [("ADD", "30 mm", None), ("REMOVE", "5 mm", Some(0.005))] {
        // The second round is as wide as the first: an Add makes it taller, a Remove cuts its foot off.
        let start = serde_json::json!({ "units": "mm", "features": [
            { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "circle": [[0, 0], [10, 0]] }] },
            extrude("Extrude 1", "Sketch 1 region 0", "20 mm", "NEW"),
            { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "circle": [[0, 0], [10, 0]] }] },
            extrude("Extrude 2", "Sketch 2 region 0", depth, op)
        ] });
        let (window, view) = part_studio_from(cx, &format!("new-look-round-{op}"), Some(start));
        draw(cx, window);
        wait_until(cx, window, |cx| !view.read(cx).ui_busy() && !view.read(cx).display.bodies.is_empty());
        let second = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.last().unwrap().id);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(second, w, cx))).unwrap();
        wait_until(cx, window, |cx| {
            let v = view.read(cx);
            !v.ui_busy() && v.ui.preview_before.is_some() && v.ui.preview_tool.is_some()
        });
        cx.update(|cx| {
            let ui = &view.read(cx).ui;
            assert_eq!(rims(ui.preview_before.as_ref().unwrap(), 0.02), [72], "{op}: the part before the feature");
            if let Some(top) = tool_top {
                assert_eq!(rims(&ui.preview_tool.as_ref().unwrap().0, top), [72], "{op}: the body it takes away");
            }
        });
    }
}

/// The strongest contrast with white within 4 px of `at` on the page Print makes of the view.
fn on_page(cx: &mut TestAppContext, m: &Matrix, at: DVec2) -> f32 {
    let (source, geometry, size) = cx.update(|cx| {
        m.view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            let source = crate::print_setup::source(v, &vp, PartStudioView::rebuild_scene, cx);
            (source, vp.read(cx).camera_geometry(), vp.read(cx).size())
        })
    });
    let mut r = noshape_render::Renderer::new().expect("a renderer");
    r.set_camera_geometry(noshape_render::renderer::SYNC_TARGET, geometry);
    let (width, height, style) = (2 * size.x as u32, 2 * size.y as u32, noshape_scene::print::print_style(&source.style));
    let f = r.render(noshape_render::RenderParams { scene: &source.scene, camera: &source.camera, width, height, device_pixel_ratio: 2.0, style: &style, pick: false }).expect("a frame");
    let px = f.bgra.as_chunks::<4>().0;
    let (x, y) = (2 * at.x as usize, 2 * at.y as usize);
    let white = Color::rgb(0xffffff);
    let ratio = |p: &[u8; 4]| Color::rgb(u32::from_be_bytes([0, p[2], p[1], p[0]])).contrast(white);
    (y - 8..y + 8).flat_map(|y| (x - 8..x + 8).map(move |x| (x, y))).map(|(x, y)| ratio(&px[y * width as usize + x])).fold(1.0, f32::max)
}

#[gpui::test]
fn a_sketch_line_reads_on_the_printed_page(cx: &mut TestAppContext) {
    if !in_theme("a_sketch_line_reads_on_the_printed_page") {
        return;
    }
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "new-look-print");
    let line = m.screen(cx, [70., 5., 0.]);
    m.reset(cx);
    let before = m.crop(cx, line);
    let mut faint = Vec::new();
    let mut check = |cx: &mut TestAppContext, what: &str, at: DVec2| {
        let ratio = on_page(cx, &m, at);
        if ratio < 3.0 {
            faint.push(format!("{what} {ratio:.2}"));
        }
    };
    check(cx, "a finished sketch's line", line);
    m.pointer.click(cx, &m.view, line);
    m.park(cx);
    check(cx, "a selected line", line);
    m.reset(cx);
    assert!(before == m.crop(cx, line), "the view is as it was after printing");
    m.edit_sketch(cx);
    let line = m.screen(cx, [70., 5., 0.]);
    check(cx, "a line of the sketch being edited", line);
    assert!(faint.is_empty(), "below 3:1 on white: {faint:?}");
}

/// A sketch in the top of a block, one line from the middle of that face out over its edge.
fn a_line_across_an_edge(cx: &mut TestAppContext, name: &str) -> Matrix {
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "corner_rectangle": [[0, 0], [40, 30]] }] },
        { "type": "extrude", "name": "Extrude 1", "params": { "entities": ["Sketch 1 region 0"], "endBound": "BLIND", "depth": "20 mm", "operationType": "NEW", "oppositeDirection": true } },
        { "type": "newSketch", "name": "Sketch 2", "plane": "Top", "shapes": [{ "line": [[10, 15], [90, 15]] }] }
    ] });
    let m = matrix_studio_from(cx, name, start);
    m.edit_sketch(cx);
    m
}

/// The part in another colour (linear).
fn paint(cx: &mut TestAppContext, m: &Matrix, c: [f32; 3]) {
    cx.update_window(m.window, |_, _, cx| {
        m.view.update(cx, |v, cx| {
            Arc::make_mut(&mut v.display).bodies.iter_mut().for_each(|b| b.color = [c[0], c[1], c[2], 1.0]);
            v.refresh_scene(true, cx);
            cx.notify();
        })
    })
    .unwrap();
    m.park(cx);
}

const LIGHT_PART: [f32; 3] = [0.7, 0.7, 0.7];
const DARK_PART: [f32; 3] = [0.02, 0.02, 0.02];

#[gpui::test]
fn a_sketch_line_reads_on_a_light_part_a_dark_part_and_beside_them(cx: &mut TestAppContext) {
    if !in_theme("a_sketch_line_reads_on_a_light_part_a_dark_part_and_beside_them") {
        return;
    }
    let Some(_gpu) = gpu_pointer() else { return };
    let m = a_line_across_an_edge(cx, "new-look-ink");
    let mut faint = Vec::new();
    for (part, colour) in [("a light part", LIGHT_PART), ("a dark part", DARK_PART)] {
        paint(cx, &m, colour);
        let (w, _, px) = m.frame(cx);
        let color = |at: DVec2| {
            let [r, g, b] = px[at.y as usize * w as usize + at.x as usize];
            Color::rgb(u32::from_be_bytes([0, r, g, b]))
        };
        for (place, x) in [(part, 25.), ("the background", 70.)] {
            let at = m.screen(cx, [x, 15., 0.]);
            let ground = color(m.screen(cx, [x, 22., 0.]));
            let ratio = (-2..=2).map(|dy| color(at + DVec2::new(0., f64::from(dy))).contrast(ground)).fold(1.0, f32::max);
            if ratio < 3.0 {
                faint.push(format!("on {place}, beside {part}: {ratio:.2}"));
            }
        }
    }
    assert!(faint.is_empty(), "below 3:1: {faint:?}");
}

#[gpui::test]
fn a_datum_reads_on_a_light_part_and_on_a_dark_one(cx: &mut TestAppContext) {
    if !in_theme("a_datum_reads_on_a_light_part_and_on_a_dark_one") {
        return;
    }
    let Some(_gpu) = gpu_pointer() else { return };
    let m = a_line_across_an_edge(cx, "new-look-datum-ink");
    cx.update_window(m.window, |_, _, cx| {
        m.view.update(cx, |v, cx| {
            let kind = noshape_model::annotations::AnnotationKind::Datum { letter: "A".into() };
            let face = Reference::FeaturePlane(noshape_model::reference::FeatureId(1));
            let a = noshape_model::annotations::Annotation { id: 1, kind, face, at: [0.02, 0.02, 0.], normal: [0., 0., 1.], up: [0., 1., 0.], offset: None };
            v.edit_config("Datum", cx, |ps| ps.annotations.push(a));
        })
    })
    .unwrap();
    for (colour, part) in [(LIGHT_PART, Color::rgb(0xd0d0d0)), (DARK_PART, Color::rgb(0x303030))] {
        paint(cx, &m, colour);
        let drawn: Vec<Color> = cx.update(|cx| m.view.read(cx).annotation_fills(cx)).iter().map(|f| Color::rgb(f.color[..3].iter().fold(0, |c, v| c << 8 | (v * 255.).round() as u32))).collect();
        assert_eq!(drawn.len(), 1);
        assert!(drawn[0].contrast(part) >= 4.5, "{:?} on {part:?}", drawn[0]);
    }
}

#[gpui::test]
fn a_value_keeps_its_ink_while_the_view_turns(cx: &mut TestAppContext) {
    if !in_theme("a_value_keeps_its_ink_while_the_view_turns") {
        return;
    }
    let Some(_gpu) = gpu_pointer() else { return };
    let m = a_line_across_an_edge(cx, "new-look-value-ink");
    let texts = [(Value::Dimension(1), DVec3::new(0.025, 0.02, 0.)), (Value::Dimension(2), DVec3::new(0.07, 0.02, 0.))];
    let other = |cx: &mut TestAppContext| cx.update(|cx| m.view.read(cx).in_other_ink(&texts, cx));
    paint(cx, &m, DARK_PART);
    let dark = other(cx);
    paint(cx, &m, LIGHT_PART);
    let light = other(cx);
    assert_eq!((dark[0] != light[0], dark[1], light[1]), (true, false, false), "by the part under it; beside it the theme's own");
    // Turned until the block's side lies behind the second value.
    paint(cx, &m, if light[0] { LIGHT_PART } else { DARK_PART });
    assert_eq!(other(cx), [true, false]);
    let vp = m.pointer.vp.clone();
    // Turned that way, the inks chosen once it stands; true when a frame showed it part of the way.
    let turn = |cx: &mut TestAppContext, (to, up): (DVec3, DVec3), kept: [bool; 2], chosen: [bool; 2]| {
        let forward = |cx: &mut TestAppContext| cx.update(|cx| vp.read(cx).camera.forward());
        let from = forward(cx);
        cx.update(|cx| vp.update(cx, |v, cx| v.animate_to_direction(to, up, cx)));
        let (t, mut seen_turning) = (std::time::Instant::now(), false);
        while waiting(t) {
            let moves = |cx: &mut TestAppContext| cx.update(|cx| vp.read(cx).view_moves());
            let (before, inks, after) = (moves(cx), other(cx), moves(cx));
            if !before {
                assert_eq!(inks, chosen, "chosen again once it stands still");
                break;
            }
            if after {
                assert_eq!(inks, kept, "while it turns they stay");
                seen_turning |= forward(cx).distance(from) > 1e-3;
            }
            m.pointer.frames(cx, &m.view);
        }
        assert!(from.distance(to) > 0.1 && forward(cx).distance(to) < 1e-6, "it turned");
        seen_turning
    };
    let home = cx.update(|cx| (vp.read(cx).camera.forward(), vp.read(cx).camera.up()));
    let side = (DVec3::new(-0.95, 0., -0.31).normalize(), DVec3::Z);
    // (On a loaded host one frame can take longer than the whole turn: then back, and again.)
    for _ in 0..5 {
        if turn(cx, side, [true, false], [true, true]) || turn(cx, home, [true, true], [true, false]) {
            break;
        }
    }
}

/// The colours the pixel at `at` had, one after the other, in the frames shown while `act` ran and for 0.6 s after.
fn shown_at(cx: &mut TestAppContext, m: &Matrix, at: DVec2, act: impl FnOnce(&mut TestAppContext)) -> Vec<[u8; 3]> {
    let vp = m.pointer.vp.clone();
    m.pointer.settle(cx, &m.view);
    cx.update(|cx| vp.update(cx, |v, cx| (v.record_frames(true), v.request_frame(cx))));
    m.pointer.settle(cx, &m.view);
    // (A frame can still be on its way after these: a loaded software GPU takes longer than that for one.)
    let drawn = |cx: &mut TestAppContext| {
        let t = std::time::Instant::now();
        while cx.update(|cx| vp.read(cx).frame_pending()) && waiting(t) {
            m.pointer.frames(cx, &m.view);
        }
    };
    drawn(cx);
    act(cx);
    for _ in 0..6 {
        m.pointer.frames(cx, &m.view);
    }
    drawn(cx);
    let frames = cx.update(|cx| vp.read(cx).recorded_frames());
    cx.update(|cx| vp.update(cx, |v, _| v.record_frames(false)));
    let mut seen: Vec<[u8; 3]> = Vec::new();
    for f in &frames {
        let scale = f64::from(f.size(0).width.0) / cx.update(|cx| vp.read(cx).size().x);
        let i = 4 * ((at.y * scale) as usize * f.size(0).width.0 as usize + (at.x * scale) as usize);
        let b = f.as_bytes(0).expect("its pixels");
        seen.push([b[i + 2], b[i + 1], b[i]]);
    }
    seen.dedup();
    seen
}

/// What is painted in `row` now: its boxes and their colours.
fn row_quads(cx: &mut TestAppContext, m: &Matrix, row: Bounds<gpui_kit::Pixels>) -> Vec<String> {
    let (scale, quads) = cx.update_window(m.window, |_, w, _| (w.scale_factor(), w.painted_quads())).unwrap();
    let inside = |q: &&gpui_kit::Quad| {
        let mid = q.bounds.center();
        row.contains(&gpui_kit::point(px(mid.x.0 / scale), px(mid.y.0 / scale))) && q.bounds.size.height.0 <= (f32::from(row.size.height) + 1.0) * scale
    };
    quads.iter().filter(inside).map(|q| format!("{:?} {:?}", q.bounds, q.background)).collect()
}

#[gpui::test]
fn hovered_and_selected_show_at_once(cx: &mut TestAppContext) {
    if !in_theme("hovered_and_selected_show_at_once") {
        return;
    }
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "new-look-at-once");

    // The 3D view: an edge.
    let edge = m.screen(cx, [10., 0., 20.]);
    m.reset(cx);
    let hovered = shown_at(cx, &m, edge, |cx| m.pointer.move_to(cx, &m.view, edge));
    assert_eq!(hovered.len(), 2, "an edge hovered: as it was, then its colour: {hovered:02x?}");
    m.pointer.click(cx, &m.view, edge);
    m.park(cx);
    let selected = shown_at(cx, &m, edge, |cx| m.reset(cx));
    assert_eq!(selected.len(), 2, "an edge no longer selected: {selected:02x?}");
    let clicked = shown_at(cx, &m, edge, |cx| {
        m.pointer.move_to(cx, &m.view, edge);
        m.pointer.click(cx, &m.view, edge);
        m.park(cx);
    });
    assert!(clicked.last() == selected.first() && clicked.len() <= 4, "hovered, hovered and selected, selected: {clicked:02x?}");

    // The view cube: a face, off its name.
    m.reset(cx);
    let cube = gpui_kit::VisualTestContext::from_window(m.window, cx).debug_bounds("view-cube").expect("the view cube");
    let (origin, rotation) = cx.update(|cx| (m.pointer.vp.read(cx).origin(), m.pointer.vp.read(cx).camera.rotation));
    let hit = |p: DVec2| noshape_render::overlay::view_cube::widget_hit(rotation, p);
    let near = |c: [i8; 3]| c.iter().map(|v| v.abs()).sum::<i8>() == 1 && DVec3::from(c.map(f64::from)).dot(rotation * DVec3::Z) > 0.3;
    let face = |p: &DVec2| hit(*p).is_some_and(|c| near(c.0) && [DVec2::X, DVec2::Y, -DVec2::X, -DVec2::Y].iter().all(|d| hit(*p + *d * 3.0) == Some(c)));
    let faces: Vec<DVec2> = (-40..=40).flat_map(|x| (-40..=40).map(move |y| DVec2::new(f64::from(x), f64::from(y)))).filter(face).collect();
    let on = *faces.iter().max_by(|a, b| a.y.total_cmp(&b.y)).expect("a face of the cube");
    let centre = DVec2::new(f64::from(f32::from(cube.origin.x - origin.x)), f64::from(f32::from(cube.origin.y - origin.y))) + DVec2::from(noshape_render::overlay::view_cube::CENTER);
    let on_view = (centre + DVec2::new(on.x, -on.y)).round();
    let lit = shown_at(cx, &m, on_view, |cx| m.pointer.move_to(cx, &m.view, on_view));
    assert_eq!(lit.len(), 2, "the cube's face hovered at {on_view}, {on} from its centre: {lit:02x?}");
    let unlit = shown_at(cx, &m, on_view, |cx| m.park(cx));
    assert_eq!(unlit, [lit[1], lit[0]], "the pointer off the cube's face again");

    // A row of the feature list.
    let id = cx.update(|cx| m.view.read(cx).display.sketches.iter().find(|s| s.name == "Sketch 1").map(|s| s.feature).expect("Sketch 1"));
    let row = gpui_kit::VisualTestContext::from_window(m.window, cx).debug_bounds(Box::leak(format!("feature-row-{id:?}").into_boxed_str())).expect("its row");
    let settle = |cx: &mut TestAppContext| (0..6).for_each(|_| m.pointer.frames(cx, &m.view));
    settle(cx);
    let rest = row_quads(cx, &m, row);
    let first = |cx: &mut TestAppContext| {
        draw(cx, m.window);
        row_quads(cx, &m, row)
    };
    gpui_kit::VisualTestContext::from_window(m.window, cx).simulate_mouse_move(row.center(), None, Modifiers::default());
    let hovered = first(cx);
    settle(cx);
    assert_ne!(hovered, rest, "a hovered row is filled");
    assert_eq!(hovered, row_quads(cx, &m, row), "the first frame of a hovered row is the last");
    gpui_kit::VisualTestContext::from_window(m.window, cx).simulate_click(row.center(), Modifiers::default());
    let selected = first(cx);
    settle(cx);
    assert_ne!(selected, hovered, "a selected row is filled in its own colour");
    assert_eq!(selected, row_quads(cx, &m, row), "the first frame of a selected row is the last");
}

/// The new look's lines between tools are wider than Onshape's: the tool sets must collapse before the last is cut off
/// (it was the custom features' button at 1600).
/// The view leaves out what lies under the toolbar and the list, and no more; the whole picture is there again beside a list
/// that went.
#[gpui::test]
fn the_view_leaves_out_what_its_cards_cover(cx: &mut TestAppContext) {
    if !in_theme("the_view_leaves_out_what_its_cards_cover") {
        return;
    }
    let (window, view) = part_studio(cx, "new-look-cards");
    let left_out = |cx: &mut TestAppContext| {
        // The place a workspace gives its views.
        cx.update_window(window, |_, w, cx| noshape_app_core::picture_area::set_picture_area(w, Bounds::new(point(px(0.), px(0.)), w.viewport_size()), cx)).unwrap();
        draw(cx, window);
        cx.update_window(window, |_, w, cx| view.read(cx).viewport.read(cx).left_out(w)).unwrap()
    };
    let first = left_out(cx);
    let mut shown = VisualTestContext::from_window(window, cx);
    let (bar, graphics) = (shown.debug_bounds("toolbar-card").unwrap(), shown.debug_bounds("viewport-area").unwrap());
    let [toolbar, list] = first[..] else { panic!("{first:?}") };
    let corner = px(6.);
    assert!(bar.intersect(&toolbar) == toolbar && toolbar.intersect(&bar.inset(corner)) == bar.inset(corner), "{toolbar:?} of {bar:?}");
    assert!(list.right() < graphics.left() && list.right() > graphics.left() - px(noshape_ui::t().shell.gap) - corner, "{list:?} beside {graphics:?}");
    assert!(list.top() >= graphics.top() && list.bottom() <= graphics.bottom() && list.size.height > graphics.size.height * 0.9, "{list:?} beside {graphics:?}");
    // The toolbar is kept from draw to draw.
    cx.update(|cx| view.update(cx, |_, cx| cx.notify()));
    assert_eq!(left_out(cx), first);
    cx.update(|cx| view.update(cx, |v, cx| {
        v.ui.list_collapsed = true;
        cx.notify();
    }));
    assert_eq!(left_out(cx), [toolbar]);
}

#[gpui::test]
fn the_toolbar_never_cuts_a_tool_off(cx: &mut TestAppContext) {
    if !in_theme("the_toolbar_never_cuts_a_tool_off") {
        return;
    }
    let (window, view) = part_studio(cx, "new-look-toolbar");
    let mut cut = tools_cut_off(cx, window, 500, "the tools");
    insert_linked_probe(cx, &view, "new-look-toolbar-linked");
    cx.run_until_parked();
    let linked = cx.update(|cx| view.update(cx, |v, cx| v.linked_custom_tools(cx).is_some()));
    assert!(linked, "the linked custom features have a button");
    cut.extend(tools_cut_off(cx, window, 500, "with linked custom features"));
    assert!(cut.is_empty(), "{cut:#?}");
}

/// The window widths from `from` at which the Part Studio's toolbar doesn't fit.
fn tools_cut_off(cx: &mut TestAppContext, window: AnyWindowHandle, from: usize, what: &str) -> Vec<String> {
    // The bar of buttons at the window's left, which this window lacks.
    let rail = px(noshape_ui::t().shell.rail);
    let mut cut = Vec::new();
    for width in (from..=2000).step_by(60) {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_resize(gpui_kit::size(px(width as f32), px(1000.)));
        draw(cx, window);
        let mut shown = gpui_kit::VisualTestContext::from_window(window, cx);
        let (tools, room) = (shown.debug_bounds("tb-tools").expect("the tools"), shown.debug_bounds("tb-tools-room").expect("their room"));
        let search = shown.debug_bounds("tb-search").expect("Search tools…");
        // A test window's text is wider than the app's font, in which the button takes 163 px.
        let wider = search.size.width - px(163.);
        let (room, search) = (room.right() + wider, search.right() + rail - wider);
        let end = px(width as f32 - noshape_ui::t().shell.side - noshape_ui::t().space.sm);
        if tools.right() > room + px(0.5) || search > end {
            cut.push(format!("{what}, {width}: tools to {:?} of {room:?}, the search to {search:?} of {end:?}", tools.right()));
        }
    }
    cut
}

#[gpui::test]
fn a_tall_dialog_ends_above_the_tab_bar(cx: &mut TestAppContext) {
    if !in_theme("a_tall_dialog_ends_above_the_tab_bar") {
        return;
    }
    let (window, view, _, _) = block_part(cx, "new-look-tall-dialog");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("hole", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let end = |cx: &mut TestAppContext, height: f32| {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_resize(gpui_kit::size(px(1280.), px(height)));
        draw(cx, window);
        draw(cx, window);
        gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("feature-dialog").expect("the Hole dialog").bottom()
    };
    let whole = end(cx, 1400.);
    let room = whole - px(100.);
    let low = f32::from(room);
    assert_eq!(end(cx, low).round(), room.round(), "a window 100 px too low for the dialog cuts it above the tabs");
    crate::part_studio::behaviors::set_feature_dialog_pos(point(px(300.), px(3.)));
    let moved = end(cx, low);
    crate::part_studio::behaviors::reset_feature_dialog_pos();
    assert!(moved <= room + px(3.5), "dragged aside it is as tall: to {moved:?} of {room:?}");
}

/// Regeneration times in a window too low for all its rows: they scroll, and it ends above the tabs.
#[gpui::test]
fn the_regeneration_times_end_above_the_tab_bar(cx: &mut TestAppContext) {
    if !in_theme("the_regeneration_times_end_above_the_tab_bar") {
        return;
    }
    let (window, view, _, _) = block_part(cx, "new-look-regen-times");
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            v.ui.show_regen_times = true;
            cx.notify();
        })
    })
    .unwrap();
    let end = |cx: &mut TestAppContext, height: f32| {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_resize(gpui_kit::size(px(1280.), px(height)));
        draw(cx, window);
        draw(cx, window);
        gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("regen-times").expect("the regeneration times").bottom()
    };
    let whole = end(cx, 1400.);
    let room = whole - px(20.);
    assert_eq!(end(cx, f32::from(room)).round(), room.round(), "a window 20 px too low for the rows");
}

/// In a low window the camera menu fits neither under nor over its button: it stands beside it, whole, with no row lit.
#[gpui::test]
fn a_menu_never_covers_the_button_that_opened_it(cx: &mut TestAppContext) {
    if !in_theme("a_menu_never_covers_the_button_that_opened_it") {
        return;
    }
    let (window, _, _, _) = block_part(cx, "new-look-menu-beside");
    let gap = noshape_ui::menu_gap(0.);
    for (height, beside) in [(1400., false), (800., true)] {
        let shown = gpui_kit::VisualTestContext::from_window(window, cx);
        shown.simulate_resize(gpui_kit::size(px(1280.), px(height)));
        draw(cx, window);
        let button = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("camera-menu").expect("the camera menu's button");
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(button.center(), Modifiers::default());
        draw(cx, window);
        draw(cx, window);
        // Its bounds are taken inside its line.
        let menu = cx.update(|cx| crate::os_menu::open_bounds(cx)).expect("the camera menu").dilate(px(noshape_ui::t().size.border));
        assert!(menu.top() >= px(0.) && menu.bottom() <= px(height), "whole in a window {height} high: {menu:?}");
        if beside {
            assert_eq!(menu.right().round(), (button.left() - gap).round(), "beside {button:?} in a window {height} high: {menu:?}");
        } else {
            assert_eq!(menu.top().round(), (button.bottom() + gap).round(), "under {button:?} in a window {height} high: {menu:?}");
        }
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
        draw(cx, window);
    }
}

#[gpui::test]
fn every_box_of_the_part_studio_stands_on_the_scale(cx: &mut TestAppContext) {
    if !in_every_look("every_box_of_the_part_studio_stands_on_the_scale") {
        return;
    }
    let (window, view, _, _) = block_part(cx, "new-look-scale");
    // The app gives the library's menus and tooltips our look at its start.
    cx.update(|cx| {
        let theme = gpui_kit::component::Theme::global_mut(cx);
        (theme.menu, theme.tip) = (Some(noshape_ui::popup_menu_look()), Some(crate::os_menu::plain_tip()));
    });
    let mut ruler = noshape_ui_test_support::ruler::Ruler::new(noshape_ui::steps(), noshape_ui::t().size.item_gap, noshape_ui::t().menu.inset, noshape_ui::typed_sides()).main_buttons(noshape_ui::main_fills()).fields(noshape_ui::field_fills(), noshape_ui::label_ink()).standing(noshape_ui::standing_fills()).above_tabs(px(noshape_ui::page_end()));
    draw(cx, window);
    // Search field, rows, divider and rollback bar begin and end together.
    let list = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("feature-list").expect("the feature list");
    ruler.list(Some(list));
    ruler.measure_hovered(cx, window, "the window", draw);
    ruler.list(None);
    for ty in noshape_model::features::all().filter(|f| f.id != "sketch") {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature(ty.id, w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        draw(cx, window);
        ruler.measure(cx, window, ty.id);
        if ["extrude", "hole", "fillet", "circularPattern", "mateConnector", "sheetMetalStart"].contains(&ty.id) {
            ruler.measure_hovered(cx, window, ty.id, draw);
        }
        // With items in its lists.
        let dialog = cx.update(|cx| view.read(cx).edit.as_ref().map(|e| e.dialog.clone()));
        if dialog.is_some_and(|d| cx.update(|cx| d.update(cx, |d, cx| d.fill_lists(cx))) > 0) {
            wait_until(cx, window, |cx| !view.read(cx).ui_busy());
            draw(cx, window);
            let what = format!("{} with items", ty.id);
            ruler.measure(cx, window, &what);
            if ty.id == "routingCurve" {
                ruler.measure_hovered(cx, window, &what, draw);
            }
        }
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    }
    ruler.measure_tools(cx, window, draw);
    ruler.measure_menus(cx, window, draw);
    cx.update(|cx| view.update(cx, |v, cx| v.ui.regen_paused = v.studio(cx).cloned()));
    draw(cx, window);
    ruler.measure_hovered(cx, window, "paused regeneration", draw);
    ruler.assert_on_scale();
}

/// The mark of a sketch that isn't fully defined stands where [`crate::ui::marked_tree_icon`] leaves its place out of the icon.
#[gpui::test]
fn a_rows_mark_stands_in_the_place_its_icon_leaves(cx: &mut TestAppContext) {
    if !in_theme("a_rows_mark_stands_in_the_place_its_icon_leaves") {
        return;
    }
    let start = serde_json::json!({ "units": "mm", "features": [{ "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "line": [[10, 15], [90, 15]] }] }] });
    let (window, view) = part_studio_from(cx, "new-look-row-mark", Some(start));
    cx.update_window(window, |_, w, _| w.set_scale_factor(1.0)).unwrap();
    draw(cx, window);
    wait_until(cx, window, |cx| {
        let v = view.read(cx);
        v.studio(cx).is_some_and(|s| v.display.feature_state(s.features[0].id).is_some_and(|f| f.underdefined))
    });
    draw(cx, window);
    let mut cx = VisualTestContext::from_window(window, cx);
    let cell = cx.debug_bounds("feature-icon:Sketch 1").expect("the sketch's icon");
    let mark = cx.debug_bounds("underdefined-badge").expect("its mark");
    let cut = crate::ui::mark_cut(crate::ui::LIST_ICON, cell.size.width.into(), crate::ui::IconMark::Open);
    let beside = (cell.size.width - px(crate::ui::LIST_ICON)) / 2.;
    assert_eq!(cell.size.height, px(crate::ui::LIST_ICON), "the cell is as high as the icon");
    assert_eq!(cell.size.width, px(noshape_ui::t().size.xs.height));
    assert_eq!((mark.size.width, mark.size.height), (px(cut.side), px(cut.side)));
    assert_eq!((cell.right() - beside - mark.right(), cell.bottom() - mark.bottom()), (px(cut.right), px(cut.bottom)));
}

/// A custom feature with a warning: its sign leaves the letters in the initials box free and ends before the name, and
/// the letters are as red as the name, as a failed one's are.
#[gpui::test]
fn a_custom_features_warning_leaves_its_letters_free(cx: &mut TestAppContext) {
    if !in_theme("a_custom_features_warning_leaves_its_letters_free") {
        return;
    }
    let (window, view) = part_studio(cx, "new-look-custom-warning");
    let source = r#"FeatureScript 3044;
import(path : "onshape/std/common.fs", version : "3044.0");
annotation { "Feature Type Name" : "uip Feature" }
export const warns = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        reportFeatureWarning(context, id, "Too thin");
    });
"#;
    let id = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let tab = v.tab;
            let units = v.doc.read(cx).session.doc.settings.units;
            v.doc.update(cx, |doc, cx| {
                let mut fs = None;
                doc.edit_document("Add a Feature Studio", cx, |d| fs = Some(d.add_tab("Probes", noshape_model::TabContent::FeatureStudio(noshape_model::custom::FeatureStudio::new(source)))));
                let _ = doc.custom_features();
                let mut id = None;
                doc.edit_studio(tab, "Add the feature", cx, |ps| {
                    let f = ps.new_feature(&noshape_model::custom::type_id(fs.expect("the studio"), "warns"), &units).expect("the feature");
                    id = Some(f.id);
                    ps.features.push(f);
                });
                id.expect("its id")
            })
        })
    });
    wait_until(cx, window, |cx| view.read(cx).pending.is_none() && view.read(cx).display.feature_state(id).is_some());
    let status = cx.update(|cx| view.read(cx).display.feature_state(id).map(|s| s.status));
    assert_eq!(status, Some(noshape_model::display::FeatureStatus::Warning));
    draw(cx, window);
    let texts = inks_now(cx, window);
    let name = cx.update(|cx| view.read(cx).studio(cx).and_then(|s| s.feature(id)).map(|f| f.name.clone())).expect("the feature");
    let of = |what: &str| texts.iter().find(|(t, ..)| t == what).unwrap_or_else(|| panic!("{what} in {texts:?}"));
    let ((_, letters, ink), (_, name, _)) = (of("uF"), of(&name));
    assert_eq!(*ink, gpui_kit::Hsla::from(noshape_ui::role::text_invalid()), "the letters' colour");
    let mark = VisualTestContext::from_window(window, cx).debug_bounds("warning-badge").expect("the sign");
    assert!(mark.right() <= name.left(), "the sign {mark:?} ends before the name {name:?}");
    // The sign is a triangle: a point at the top, as wide as its box at the foot. The letters end a sixth above their line's foot.
    let depth = (letters.bottom() - letters.size.height / 6. - mark.top()).max(px(0.)) / mark.size.height;
    let covered = letters.right() - (mark.center().x - mark.size.width * depth / 2.);
    assert!(covered <= letters.size.width / 4., "the sign {mark:?} covers {covered:?} of the letters {letters:?}");
}

/// Every text with its place and colour, drawn anew: a view kept from the last frame notes none.
fn inks_now(cx: &mut TestAppContext, window: AnyWindowHandle) -> Vec<(String, Bounds<Pixels>, gpui_kit::Hsla)> {
    cx.update_window(window, |_, w, cx| {
        w.refresh();
        w.draw(cx).clear(cx);
        w.painted_inks()
    })
    .unwrap()
}

/// Curve/surface analysis: its switches and counts stand in one list, every row as far from the next, and its slider ends
/// where its switches do.
#[gpui::test]
fn curve_analysis_settings_are_one_list(cx: &mut TestAppContext) {
    use crate::part_studio::analysis_tools::ToolKind;
    if !in_theme("curve_analysis_settings_are_one_list") {
        return;
    }
    let (window, view, ..) = block_part(cx, "new-look-curve-settings");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.toggle_analysis_tool(ToolKind::CurveSurface, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let texts = inks_now(cx, window);
    let (scale, quads) = cx.update_window(window, |_, w, _| (w.scale_factor(), w.painted_quads())).unwrap();
    let name = |what: &str| texts.iter().find(|(t, ..)| t == what).unwrap_or_else(|| panic!("{what} in {texts:?}")).1;
    let names = ["Curvature combs", "Show U curves", "U curves", "Show V curves", "V curves", "Sketch inflection points"].map(name);
    // A name on two lines makes its row taller.
    let room = px(2. * noshape_ui::t().space.xxs + noshape_ui::t().size.item_gap);
    let half = |name: &Bounds<Pixels>| noshape_ui::switch_row_height().max(name.size.height + room) / 2.;
    for (above, below) in names.iter().zip(&names[1..]) {
        assert!((below.center().y - above.center().y - half(above) - half(below)).abs() < px(1.), "the rows' names: {names:?}");
    }
    let rows = names.map(|n| n.center().y);
    let height = px(noshape_ui::t().size.xs.height);
    let switch = quads.iter().map(|q| q.bounds.map(|v| px(v.0 / scale))).find(|b| (b.size.height - height).abs() < px(0.5) && (b.center().y - rows[0]).abs() < px(1.)).expect("Curvature combs' switch");
    let slider = VisualTestContext::from_window(window, cx).debug_bounds("analysis-slider").expect("Comb size's slider");
    assert!((slider.right() - switch.right()).abs() < px(0.5), "the slider {slider:?} ends where the switch {switch:?} does");
}

/// The words of a colour bar's settings stand level: a checkbox's with the menus' beside it.
#[gpui::test]
fn a_colour_bars_settings_stand_level(cx: &mut TestAppContext) {
    use crate::part_studio::analysis_tools::ToolKind;
    if !in_theme("a_colour_bars_settings_stand_level") {
        return;
    }
    let (window, view, ..) = block_part(cx, "new-look-bar-level");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| {
        v.selection = vec![Reference::Body(v.display.bodies[0].id.clone())];
        v.toggle_analysis_tool(ToolKind::Thickness, w, cx);
    }))
    .unwrap();
    wait_until(cx, window, |cx| view.read(cx).ui.thickness.as_ref().is_some_and(|t| !t.results.is_empty() && t.progress.is_none()));
    draw(cx, window);
    let texts = inks_now(cx, window);
    let middle = |what: &str| texts.iter().find(|(t, ..)| t == what).unwrap_or_else(|| panic!("{what} in {texts:?}")).1.center().y;
    let (check, colors, method) = (middle("Dim color scale"), middle("Colors"), middle("Method"));
    assert!((check - colors).abs() < px(1.) && (check - method).abs() < px(1.), "Dim color scale {check:?}, Colors {colors:?}, Method {method:?}");
}

/// The field each name of the lists and of a dialog turns into while it is typed.
#[gpui::test]
fn every_name_field_stands_on_the_scale(cx: &mut TestAppContext) {
    if !in_theme("every_name_field_stands_on_the_scale") {
        return;
    }
    type Open = fn(&mut PartStudioView, &mut gpui_kit::Window, &mut Context<PartStudioView>);
    let names: [(&str, Open); 4] = [
        ("a feature's name", |v, w, cx| {
            let id = v.studio(cx).unwrap().features[0].id;
            v.start_rename(id, w, cx);
        }),
        ("a part's name", |v, w, cx| {
            let id = v.display.bodies[0].id.clone();
            v.start_part_rename(id, w, cx);
        }),
        ("a plane's name", |v, w, cx| v.start_default_rename(Reference::Plane(DatumPlane::Top), w, cx)),
        ("a folder's name", |v, w, cx| {
            let tab = v.tab;
            v.doc.update(cx, |doc, cx| {
                doc.edit_studio(tab, "Add folder", cx, |ps| {
                    noshape_ops::studio::add_folder(ps, &[], "F1");
                })
            });
            let id = v.studio(cx).and_then(|s| s.folders.first().map(|f| f.id)).expect("a folder");
            v.start_folder_rename(id, w, cx);
        }),
    ];
    let mut ruler = noshape_ui_test_support::ruler::Ruler::new(noshape_ui::steps(), noshape_ui::t().size.item_gap, noshape_ui::t().menu.inset, noshape_ui::typed_sides()).main_buttons(noshape_ui::main_fills()).fields(noshape_ui::field_fills(), noshape_ui::label_ink()).standing(noshape_ui::standing_fills()).above_tabs(px(noshape_ui::page_end()));
    for (k, (what, open)) in names.into_iter().enumerate() {
        let (window, view, _, _) = block_part(cx, &format!("new-look-names-{k}"));
        draw(cx, window);
        let areas = |cx: &mut TestAppContext| VisualTestContext::from_window(window, cx).pointer_areas();
        let before = areas(cx);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| open(v, w, cx))).unwrap();
        draw(cx, window);
        assert!(areas(cx).iter().any(|area| !before.contains(area)), "{what} is typed");
        ruler.measure(cx, window, what);
    }
    ruler.assert_on_scale();
}

#[gpui::test]
fn every_box_of_an_open_sketch_stands_on_the_scale(cx: &mut TestAppContext) {
    if !in_every_look("every_box_of_an_open_sketch_stands_on_the_scale") {
        return;
    }
    let (window, _view) = sketch_with(cx, "new-look-sketch-scale", Tool::CornerRect);
    // The app gives the library's menus and tooltips our look at its start.
    cx.update(|cx| {
        let theme = gpui_kit::component::Theme::global_mut(cx);
        (theme.menu, theme.tip) = (Some(noshape_ui::popup_menu_look()), Some(crate::os_menu::plain_tip()));
    });
    let mut ruler = noshape_ui_test_support::ruler::Ruler::new(noshape_ui::steps(), noshape_ui::t().size.item_gap, noshape_ui::t().menu.inset, noshape_ui::typed_sides()).main_buttons(noshape_ui::main_fills()).fields(noshape_ui::field_fills(), noshape_ui::label_ink()).standing(noshape_ui::standing_fills()).above_tabs(px(noshape_ui::page_end()));
    draw(cx, window);
    ruler.measure_hovered(cx, window, "the sketch", draw);
    ruler.measure_tools(cx, window, draw);
    ruler.assert_on_scale();
}

/// [`sketch_with`] in a document with three DXF files.
fn sketch_beside_drawings(cx: &mut TestAppContext, name: &str, tool: Tool) -> (AnyWindowHandle, Entity<PartStudioView>) {
    let (window, view) = part_studio(cx, name);
    let doc = cx.update(|cx| view.read(cx).doc.clone());
    doc.update(cx, |d, _| {
        for file in ["base.dxf", "cover.dxf", "gasket.dxf"] {
            d.session.doc.add_tab(file, noshape_model::TabContent::File(noshape_model::file_tab::FileTab::new(file, b"0\nEOF\n", 0)));
        }
    });
    sketch_in(cx, window, view, tool)
}

/// The dialogs of the sketch's Text, Insert image and Insert DXF or DWG.
#[gpui::test]
fn every_box_of_the_sketchs_dialogs_stands_on_the_scale(cx: &mut TestAppContext) {
    if !in_every_look("every_box_of_the_sketchs_dialogs_stands_on_the_scale") {
        return;
    }
    let mut ruler = noshape_ui_test_support::ruler::Ruler::new(noshape_ui::steps(), noshape_ui::t().size.item_gap, noshape_ui::t().menu.inset, noshape_ui::typed_sides()).main_buttons(noshape_ui::main_fills()).fields(noshape_ui::field_fills(), noshape_ui::label_ink()).standing(noshape_ui::standing_fills()).above_tabs(px(noshape_ui::page_end()));
    for (what, tool) in [("Text", Tool::Text), ("Insert image", Tool::InsertImage), ("Insert DXF or DWG", Tool::InsertDxf)] {
        let (window, view) = sketch_beside_drawings(cx, &format!("new-look-sketch-{tool:?}"), tool);
        cx.update(|cx| {
            let theme = gpui_kit::component::Theme::global_mut(cx);
            (theme.menu, theme.tip) = (Some(noshape_ui::popup_menu_look()), Some(crate::os_menu::plain_tip()));
        });
        if tool == Tool::Text {
            click(cx, window, &view, (400., 300.));
            click(cx, window, &view, (500., 340.));
        }
        draw(cx, window);
        let open = cx.update(|cx| {
            let v = view.read(cx);
            v.insert_dialog_open() || v.sketch.as_ref().is_some_and(|e| e.text_dialog_open())
        });
        assert!(open, "{what} is open");
        ruler.measure_hovered(cx, window, what, draw);
        close_windows(cx);
    }
    ruler.assert_on_scale();
}

/// In the smallest window the units of Insert DXF or DWG stand beside its list, which keeps room for the files.
#[gpui::test]
fn insert_dxfs_list_has_room_in_the_smallest_window(cx: &mut TestAppContext) {
    if !in_theme("insert_dxfs_list_has_room_in_the_smallest_window") {
        return;
    }
    let (window, _view) = sketch_beside_drawings(cx, "new-look-dxf-small-window", Tool::InsertDxf);
    draw(cx, window);
    let panel = VisualTestContext::from_window(window, cx).debug_bounds("select-item-panel").expect("the list");
    let pressed = cx.update_window(window, |_, w, _| w.pressed_items()).unwrap();
    let graph = pressed.iter().find(|(i, _)| i.id == Some("sel-version-graph".into())).expect("Version graph").0.drawn;
    assert_eq!(panel.right() - graph.right(), px(noshape_ui::side_room(0.)), "the document's buttons end where the fields do");
    // The app's tabs take the window's foot.
    let mut smallest = noshape_ui_test_support::ruler::SMALLEST;
    smallest.height -= px(noshape_ui::page_end());
    let at = |cx: &mut TestAppContext, id: &'static str| VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn"));
    VisualTestContext::from_window(window, cx).simulate_resize(smallest);
    draw(cx, window);
    draw(cx, window);
    let (list, units) = (at(cx, "sel-list"), at(cx, "sk-dxf-settings"));
    assert!(list.size.height >= px(80.), "{list:?} has no room");
    assert!(units.left() >= list.right() && units.right() <= smallest.width, "{units:?} beside {list:?}");
    VisualTestContext::from_window(window, cx).simulate_resize(gpui_kit::size(px(1400.), px(900.)));
    draw(cx, window);
    draw(cx, window);
    let (list, units) = (at(cx, "sel-list"), at(cx, "sk-dxf-settings"));
    assert!(units.top() >= list.bottom(), "{units:?} under {list:?}");
}

/// In the smallest window the picture of a library's image gets smaller, so that Done keeps its distance from it.
#[gpui::test]
fn insert_images_done_keeps_clear_of_the_picture_in_the_smallest_window(cx: &mut TestAppContext) {
    if !in_theme("insert_images_done_keeps_clear_of_the_picture_in_the_smallest_window") {
        return;
    }
    let (window, _view) = sketch_beside_drawings(cx, "new-look-image-small-window", Tool::InsertImage);
    draw(cx, window);
    let at = |cx: &mut TestAppContext, id: &'static str| VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn"));
    let whole = at(cx, "sel-lib-image-picture").size.height;
    // The picker itself leaves the window's foot to the app's tabs.
    VisualTestContext::from_window(window, cx).simulate_resize(noshape_ui_test_support::ruler::SMALLEST);
    draw(cx, window);
    draw(cx, window);
    let (panel, picture, done) = (at(cx, "select-item-panel"), at(cx, "sel-lib-image-picture"), at(cx, "sel-lib-image-done"));
    assert!(done.top() - picture.bottom() >= noshape_ui::spaced(8.), "{done:?} touches {picture:?}");
    assert!(done.bottom() <= panel.bottom(), "{done:?} is cut by {panel:?}");
    assert!(picture.size.height >= px(60.) && picture.size.height <= whole, "{picture:?} of {whole:?}");
}

#[gpui::test]
fn every_box_of_the_document_pickers_stands_on_the_scale(cx: &mut TestAppContext) {
    if !in_every_look("every_box_of_the_document_pickers_stands_on_the_scale") {
        return;
    }
    type Open = fn(&mut PartStudioView, &mut gpui_kit::Window, &mut gpui_kit::Context<PartStudioView>);
    let pickers: [(&str, Open); 3] = [
        ("Add custom features", |v, w, cx| v.open_add_custom_features(w, cx)),
        ("Add custom tables", |v, w, cx| {
            v.right_panel = Some(crate::part_studio::config_panel::RightPanel::CustomTables);
            v.open_add_tables(w, cx);
        }),
        ("Select image", |v, w, cx| {
            v.toggle_analysis_tool(crate::part_studio::analysis_tools::ToolKind::Reflection, w, cx);
            v.open_env_picker(w, cx);
        }),
    ];
    let mut ruler = noshape_ui_test_support::ruler::Ruler::new(noshape_ui::steps(), noshape_ui::t().size.item_gap, noshape_ui::t().menu.inset, noshape_ui::typed_sides()).main_buttons(noshape_ui::main_fills()).fields(noshape_ui::field_fills(), noshape_ui::label_ink()).standing(noshape_ui::standing_fills()).above_tabs(px(noshape_ui::page_end()));
    for (k, (what, open)) in pickers.into_iter().enumerate() {
        let (window, view, _, _) = block_part(cx, &format!("new-look-picker-{k}"));
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| (open(v, w, cx), cx.notify()))).unwrap();
        draw(cx, window);
        ruler.measure_sources(cx, window, what, draw);
    }
    ruler.assert_on_scale();
}

/// Frame's Select sketch opens beside its dialog, as far from it as all cards from each other.
#[gpui::test]
fn frames_sketch_picker_stands_a_cards_gap_from_its_dialog(cx: &mut TestAppContext) {
    if !in_theme("frames_sketch_picker_stands_a_cards_gap_from_its_dialog") {
        return;
    }
    let (window, view, _, _) = block_part(cx, "new-look-frame-picker");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("frame", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    cx.update_window(window, |_, w, cx| {
        let dialog = view.read(cx).edit.as_ref().expect("Frame's dialog").dialog.clone();
        dialog.update(cx, |d, cx| (d.open_reference_picker("profileSketch".into(), noshape_model::params::ReferenceKind::PartStudio, w, cx), cx.notify()));
    })
    .unwrap();
    draw(cx, window);
    draw(cx, window);
    let at = |cx: &mut TestAppContext, id: &'static str| VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn"));
    let (dialog, picker) = (at(cx, "feature-dialog"), at(cx, "select-item-panel"));
    let gap = f32::from(picker.left() - dialog.right());
    assert!((gap - f32::from(noshape_ui::card_gap(1.))).abs() <= noshape_ui::t().size.border, "{gap} px between {dialog:?} and {picker:?}");
    let mut ruler = noshape_ui_test_support::ruler::Ruler::new(noshape_ui::steps(), noshape_ui::t().size.item_gap, noshape_ui::t().menu.inset, noshape_ui::typed_sides()).main_buttons(noshape_ui::main_fills()).fields(noshape_ui::field_fills(), noshape_ui::label_ink()).standing(noshape_ui::standing_fills()).above_tabs(px(noshape_ui::page_end()));
    ruler.measure_sources(cx, window, "Select sketch", draw);
    ruler.assert_on_scale();
}

/// "Add custom features" opens level with the other cards and as far from the window's edge as they are.
#[gpui::test]
fn add_custom_features_stands_off_the_windows_edge(cx: &mut TestAppContext) {
    if !in_theme("add_custom_features_stands_off_the_windows_edge") {
        return;
    }
    let (window, view, _, _) = block_part(cx, "new-look-custom-features");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_add_custom_features(w, cx))).unwrap();
    draw(cx, window);
    let edge = cx.update_window(window, |_, w, _| w.viewport_size().width).unwrap();
    let mut vcx = VisualTestContext::from_window(window, cx);
    let panel = vcx.debug_bounds("select-item-panel").expect("the panel");
    assert_eq!(edge - panel.right(), gpui_kit::px(noshape_ui::t().shell.side), "{panel:?} in a window {edge:?} wide");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    let dialog = VisualTestContext::from_window(window, cx).debug_bounds("feature-dialog").expect("Extrude's dialog");
    assert_eq!(panel.top(), dialog.top(), "{panel:?} beside {dialog:?}");
}

#[gpui::test]
fn add_custom_tables_has_a_line_round_it_like_default_tolerances(cx: &mut TestAppContext) {
    if !in_theme("add_custom_tables_has_a_line_round_it_like_default_tolerances") {
        return;
    }
    let (window, view, _, _) = block_part(cx, "new-look-custom-tables-line");
    let open = |v: &mut PartStudioView, w: &mut gpui_kit::Window, cx: &mut gpui_kit::Context<PartStudioView>| {
        v.right_panel = Some(crate::part_studio::config_panel::RightPanel::CustomTables);
        v.open_add_tables(w, cx);
        cx.notify();
    };
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| open(v, w, cx))).unwrap();
    draw(cx, window);
    let mut vcx = VisualTestContext::from_window(window, cx);
    let panel = vcx.debug_bounds("cta-panel").expect("the panel");
    assert_eq!(vcx.debug_bounds("form-outline"), Some(panel), "a line parts it from the tables of its colour");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.ui.ct.add = None;
            let tab = v.edit_shop_tolerances(cx);
            v.open_tolerance_editor(tab, w, cx);
            cx.notify();
        })
    })
    .unwrap();
    draw(cx, window);
    let mut vcx = VisualTestContext::from_window(window, cx);
    let editor = vcx.debug_bounds("dtol-editor").expect("the default tolerances");
    assert_eq!(vcx.debug_bounds("form-outline"), Some(editor), "it stands over a wide panel too");
}

/// The dialogs with tabs or long names in every language: a tab keeps its room beside a longer word, a field its line.
#[gpui::test]
fn the_dialogs_with_tabs_stand_on_the_scale_in_every_language(cx: &mut TestAppContext) {
    if !in_theme("the_dialogs_with_tabs_stand_on_the_scale_in_every_language") {
        return;
    }
    use crate::part_studio::analysis_tools::ToolKind;
    let dialogs: [(&str, OpenDialog); 4] = [
        ("Section view", |v, w, cx| v.open_section_dialog(w, cx)),
        ("Environment", |v, w, cx| v.toggle_analysis_tool(ToolKind::Reflection, w, cx)),
        ("Curve/surface analysis", |v, w, cx| v.toggle_analysis_tool(ToolKind::CurveSurface, w, cx)),
        ("Draft", |v, w, cx| v.toggle_analysis_tool(ToolKind::Draft, w, cx)),
    ];
    let mut ruler = noshape_ui_test_support::ruler::Ruler::new(noshape_ui::steps(), noshape_ui::t().size.item_gap, noshape_ui::t().menu.inset, noshape_ui::typed_sides()).main_buttons(noshape_ui::main_fills()).fields(noshape_ui::field_fills(), noshape_ui::label_ink()).above_tabs(px(noshape_ui::page_end()));
    for (k, (what, open)) in dialogs.into_iter().enumerate() {
        let (window, view, top, _) = block_part(cx, &format!("new-look-languages-{k}"));
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| (v.selection = vec![top.clone()], open(v, w, cx), cx.notify()))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        for (code, language) in crate::i18n::LANGUAGES {
            crate::i18n::set_current(code);
            draw(cx, window);
            draw(cx, window);
            ruler.measure(cx, window, &format!("{what} in {language}"));
        }
        crate::i18n::set_current("en");
        close_windows(cx);
    }
    ruler.assert_on_scale();
}

/// A Frame whose profile was stored by its name and size shows that profile in its field.
#[gpui::test]
fn a_frames_field_shows_its_stored_profile(cx: &mut TestAppContext) {
    // Classic too, in this run.
    in_theme("a_frames_field_shows_its_stored_profile");
    let start = serde_json::json!({ "units": "mm", "features": [
        { "type": "newSketch", "name": "Sketch 1", "plane": "Top", "shapes": [{ "line": [[0, 0], [80, 0]] }] },
        { "type": "frame", "name": "Frame 1", "params": { "selections": ["Sketch 1 edges"], "profileSketch": "frame-library:ISO/Rectangular tube\tSize=30mm x 30mm x 2mm" } }
    ] });
    let (window, view) = part_studio_from(cx, "new-look-frame-profile", Some(start));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).has_frames());
    let frame = cx.update(|cx| view.read(cx).studio(cx).unwrap().features.last().unwrap().id);
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.edit_feature(frame, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    draw(cx, window);
    let field = VisualTestContext::from_window(window, cx).debug_bounds("ref-profileSketch").expect("the profile's field");
    let painted = cx.update_window(window, |_, w, _| w.painted_in_order()).unwrap();
    let words: Vec<String> = painted.into_iter().filter_map(|i| match i {
        gpui_kit::PaintedItem::Text { text, bounds, .. } if field.contains(&bounds.center()) => Some(text),
        _ => None,
    }).collect();
    assert_eq!(words, ["Rectangular tube"], "the field's text");
}

type OpenDialog = fn(&mut PartStudioView, &mut Window, &mut Context<PartStudioView>);

impl PartStudioView {
    /// Points the Part Studio at a new Variable Studio, "Shop floor", for its default tolerances.
    fn edit_shop_tolerances(&mut self, cx: &mut Context<Self>) -> noshape_model::document::TabId {
        use noshape_model::document::TabContent;
        let mut tab = None;
        self.doc.clone().update(cx, |d, cx| {
            d.edit_document_not_undoable("Insert tab", cx, |doc| tab = Some(doc.add_tab("Shop floor", TabContent::VariableStudio(Default::default()))))
        });
        let tab = tab.unwrap();
        self.edit_config("Select default tolerances", cx, |ps| ps.default_tolerances = Some(tab.to_string()));
        tab
    }
}

/// Opens each of `dialogs` over a part of its own with a configuration, and measures it with the pointer on every item.
fn assert_dialogs_on_scale(cx: &mut TestAppContext, name: &str, dialogs: &[(&str, OpenDialog)]) {
    let mut ruler = noshape_ui_test_support::ruler::Ruler::new(noshape_ui::steps(), noshape_ui::t().size.item_gap, noshape_ui::t().menu.inset, noshape_ui::typed_sides()).main_buttons(noshape_ui::main_fills()).fields(noshape_ui::field_fills(), noshape_ui::label_ink()).standing(noshape_ui::standing_fills()).above_tabs(px(noshape_ui::page_end()));
    let mut unopened = Vec::new();
    for (k, (what, open)) in dialogs.iter().enumerate() {
        let (window, view, top, _) = block_part(cx, &format!("{name}-{k}"));
        cx.update(|cx| {
            let theme = gpui_kit::component::Theme::global_mut(cx);
            (theme.menu, theme.tip) = (Some(noshape_ui::popup_menu_look()), Some(crate::os_menu::plain_tip()));
        });
        cx.update(|cx| {
            view.update(cx, |v, cx| {
                let tab = v.tab;
                v.doc.update(cx, |doc, cx| {
                    doc.edit_studio(tab, "Add inputs", cx, |ps| {
                        noshape_ops::config::add_input(ps, "List");
                        noshape_ops::config::add_checkbox_input(ps, "Holes", true);
                        noshape_ops::config::add_variable_input(ps, "d", "length", "10 mm", None);
                    })
                });
                v.selection = vec![top.clone()];
                cx.notify();
            })
        });
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        draw(cx, window);
        let areas = |cx: &mut TestAppContext| VisualTestContext::from_window(window, cx).pointer_areas();
        let before = areas(cx);
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| (open(v, w, cx), cx.notify()))).unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        draw(cx, window);
        if areas(cx).iter().all(|area| before.contains(area)) {
            unopened.push(*what);
        }
        ruler.measure(cx, window, what);
        ruler.measure_hovered(cx, window, &format!("{what}, hovered"), draw);
        close_windows(cx);
    }
    assert!(unopened.is_empty(), "nothing opened for {unopened:?}");
    ruler.assert_on_scale();
}

/// What the rows' and the view's menus open.
#[gpui::test]
fn every_box_of_the_part_studios_menu_dialogs_stands_on_the_scale(cx: &mut TestAppContext) {
    if !in_every_look("every_box_of_the_part_studios_menu_dialogs_stands_on_the_scale") {
        return;
    }
    use crate::part_studio::{appearance::EditTarget, behaviors::IsolateMode, create_selection::CsTarget};
    fn part(v: &PartStudioView) -> noshape_model::BodyId {
        v.display.bodies[0].id.clone()
    }
    let dialogs: [(&str, OpenDialog); 23] = [
        ("Part's properties", |v, w, cx| v.open_part_meta(part(v), w, cx)),
        ("Several parts' properties", |v, w, cx| v.open_parts_meta(vec![part(v)], w, cx)),
        ("Material", |v, w, cx| v.open_material_panel(vec![part(v)], w, cx)),
        ("Appearance", |v, w, cx| v.edit_appearance(EditTarget::Parts(vec![part(v)]), w, cx)),
        ("Where used", |v, _, cx| v.open_where_used(part(v), cx)),
        ("Mass properties", |v, _, cx| v.open_mass(cx)),
        ("Isolate", |v, w, cx| v.isolate(IsolateMode::Isolate, w, cx)),
        ("Make transparent", |v, w, cx| v.isolate(IsolateMode::Transparent, w, cx)),
        ("Dynamic suppression", |v, w, cx| {
            let id = v.studio(cx).unwrap().features[0].id;
            v.edit_dynamic_suppression(id, w, cx);
        }),
        ("Create selection", |v, _, cx| v.open_create_selection(point(px(300.), px(200.)), CsTarget::Selection, cx)),
        ("Regeneration times", |v, _, cx| v.show_regen_times(cx)),
        ("Print", |v, w, cx| v.open_print(w, cx)),
        ("Named views", |v, w, cx| v.open_named_views(w, cx)),
        ("Graphics preferences", |v, w, cx| v.open_graphics_prefs(w, cx)),
        ("Keyboard shortcuts", |v, w, cx| v.toggle_shortcut_sheet(w, cx)),
        ("The tools' search", |v, w, cx| v.open_palette(w, cx)),
        ("Shortcut toolbar", |v, _, cx| v.open_mini_toolbar(cx)),
        ("Configuration variable", |v, w, cx| v.open_variable_input(None, w, cx)),
        ("Visibility conditions", |v, w, cx| v.open_visibility_conditions(None, w, cx)),
        ("An input's FeatureScript IDs", |v, w, cx| {
            let id = v.studio(cx).unwrap().configuration.inputs[0].id.clone();
            v.open_edit_fs_ids(&id, w, cx);
        }),
        ("Datum", |v, w, cx| v.open_datum_tool(w, cx)),
        ("Select other", |v, _, cx| {
            v.ui.pointer = Some(v.viewport.read(cx).size() / 2.);
            v.select_other_from_menu(cx);
        }),
        ("Input propagation", |v, w, cx| {
            let feature = v.studio(cx).unwrap().features[0].id;
            let inputs = vec![("size".into(), "Size".into()), ("holes".into(), "Holes".into())];
            let rows = vec![(feature, "Derived 1".into(), vec![Some(true), None])];
            crate::part_studio::input_propagation::open_propagation_dialog("Part Studio 1".into(), inputs, rows, vec![vec![true, false]], std::rc::Rc::new(|_, _, _| {}), w, cx);
        }),
    ];
    assert_dialogs_on_scale(cx, "new-look-menu-dialog", &dialogs);
}

/// The panels at the right and those of the analysis tools.
#[gpui::test]
fn every_box_of_the_part_studios_panels_stands_on_the_scale(cx: &mut TestAppContext) {
    if !in_every_look("every_box_of_the_part_studios_panels_stands_on_the_scale") {
        return;
    }
    use crate::part_studio::sheet_metal_panel::{FlatRow, FlatSelectOther};
    use crate::part_studio::{analysis_tools::ToolKind, config_panel::RightPanel, in_context::AssemblyContext};
    use noshape_model::tolerance_rules::RuleType;
    let panels: [(&str, OpenDialog); 26] = [
        ("Section view", |v, w, cx| {
            v.selection.clear();
            v.open_section_dialog(w, cx);
        }),
        ("Section view's planes", |v, w, cx| {
            v.selection.clear();
            v.open_section_dialog(w, cx);
            v.on_section_action(crate::section_dialog::Action::PlaneButton, w, cx);
            v.on_section_action(crate::section_dialog::Action::PopupList, w, cx);
        }),
        ("Section view of a face", |v, w, cx| v.edit_section(w, cx)),
        ("Appearance panel", |v, w, cx| v.toggle_panel(RightPanel::Appearance, w, cx)),
        ("Variable table", |v, w, cx| v.toggle_panel(RightPanel::Variables, w, cx)),
        ("Configurations", |v, w, cx| v.toggle_panel(RightPanel::Configurations, w, cx)),
        ("Custom tables", |v, w, cx| v.toggle_panel(RightPanel::CustomTables, w, cx)),
        ("Inspection", |v, w, cx| v.toggle_panel(RightPanel::Inspection, w, cx)),
        ("Select default tolerances", |v, w, cx| {
            v.toggle_panel(RightPanel::Inspection, w, cx);
            v.open_default_tolerances_picker(w, cx);
        }),
        ("Select default tolerances, searched", |v, w, cx| {
            v.toggle_panel(RightPanel::Inspection, w, cx);
            v.open_default_tolerances_picker(w, cx);
            let search = v.ui.insp.search.as_ref().unwrap().0.clone();
            search.update(cx, |s, cx| s.set_value("default", w, cx));
        }),
        ("Select default tolerances, a Variable Studio's", |v, w, cx| {
            v.toggle_panel(RightPanel::Inspection, w, cx);
            v.edit_shop_tolerances(cx);
            v.open_default_tolerances_picker(w, cx);
        }),
        ("Edit default tolerances, empty", |v, w, cx| {
            let tab = v.edit_shop_tolerances(cx);
            v.open_tolerance_editor(tab, w, cx);
        }),
        ("Edit default tolerances", |v, w, cx| {
            let tab = v.edit_shop_tolerances(cx);
            v.open_tolerance_editor(tab, w, cx);
            for (i, kind) in [RuleType::CustomLinear, RuleType::Linear, RuleType::Angular, RuleType::FilletRadius].into_iter().enumerate() {
                v.add_tolerance_type(kind, w, cx);
                if i > 0 {
                    v.choose_rule(i, i - 1, w, cx);
                }
            }
        }),
        ("The flat view's Select other", |v, _, _| {
            let rows = vec![("Reference side".into(), FlatRow::Side(true)), ("Back side".into(), FlatRow::Side(false))];
            v.ui.sm_select_other = Some(FlatSelectOther { at: point(px(500.), px(300.)), rows });
        }),
        ("Hide/show context instances", |v, _, cx| {
            let ctx = AssemblyContext { assembly: v.tab, assembly_name: "Assembly 1".into(), part: None, occurrences: Vec::new(), insert_at: None, camera: None, context: None, other: None };
            v.set_assembly_context(Some(ctx), cx);
            v.ui.in_context.as_mut().unwrap().hide_show_open = true;
        }),
        ("Sheet metal", |v, w, cx| v.toggle_panel(RightPanel::SheetMetal, w, cx)),
        ("Cut list", |v, w, cx| v.toggle_panel(RightPanel::CutList, w, cx)),
        ("Curve/surface analysis", |v, w, cx| v.toggle_analysis_tool(ToolKind::CurveSurface, w, cx)),
        ("Deviation", |v, w, cx| v.toggle_analysis_tool(ToolKind::Deviation, w, cx)),
        ("Edge connection", |v, w, cx| v.toggle_analysis_tool(ToolKind::Connection, w, cx)),
        ("Dihedral", |v, w, cx| v.toggle_analysis_tool(ToolKind::Dihedral, w, cx)),
        ("Zebra stripes", |v, w, cx| v.toggle_analysis_tool(ToolKind::Zebra, w, cx)),
        ("Environment", |v, w, cx| v.toggle_analysis_tool(ToolKind::Reflection, w, cx)),
        ("Thickness", |v, w, cx| v.toggle_analysis_tool(ToolKind::Thickness, w, cx)),
        ("Interference", |v, w, cx| v.toggle_analysis_tool(ToolKind::Interference, w, cx)),
        ("Draft", |v, w, cx| v.toggle_analysis_tool(ToolKind::Draft, w, cx)),
    ];
    // As it opens (half the view), and wide enough for all of its tables' columns.
    let words = ["Variable table", "Configurations", "Custom tables", "Inspection"];
    assert_dialogs_on_scale(cx, "new-look-panel-opened", &panels.iter().copied().filter(|(name, _)| words.contains(name)).collect::<Vec<_>>());
    crate::ui::set_right_panel_w(506.);
    assert_dialogs_on_scale(cx, "new-look-panel", &panels);
    crate::ui::set_right_panel_w(240.);
    assert_dialogs_on_scale(cx, "new-look-panel-narrow", &panels.iter().copied().filter(|(name, _)| *name == "Configurations").collect::<Vec<_>>());
}

#[gpui::test]
fn every_box_of_export_stands_on_the_scale(cx: &mut TestAppContext) {
    if !in_every_look("every_box_of_export_stands_on_the_scale") {
        return;
    }
    let (window, _, _, _) = block_part(cx, "new-look-export-scale");
    let mut ruler = noshape_ui_test_support::ruler::Ruler::new(noshape_ui::steps(), noshape_ui::t().size.item_gap, noshape_ui::t().menu.inset, noshape_ui::typed_sides()).main_buttons(noshape_ui::main_fills()).fields(noshape_ui::field_fills(), noshape_ui::label_ink()).standing(noshape_ui::standing_fills()).above_tabs(px(noshape_ui::page_end()));
    for (what, assembly) in [("Export", false), ("An assembly's Export", true)] {
        let run: crate::part_studio::export::RunExport = std::rc::Rc::new(|_, _, _, _| {});
        cx.update_window(window, |_, w, cx| {
            gpui_kit::component::WindowExt::close_all_dialogs(w, cx);
            crate::part_studio::export::open_export_modal(what.into(), assembly, run, w, cx);
        })
        .unwrap();
        draw(cx, window);
        ruler.measure_hovered(cx, window, what, draw);
    }
    ruler.assert_on_scale();
}

/// Drawing is the check: gpui stops at a button that is given two looks under the pointer.
#[gpui::test]
fn the_tools_with_a_panel_of_their_own_draw(cx: &mut TestAppContext) {
    if !in_theme("the_tools_with_a_panel_of_their_own_draw") {
        return;
    }
    let (window, view, _, _) = block_part(cx, "new-look-tool-panels");
    let mut open = |tool: fn(&mut PartStudioView, &mut Window, &mut Context<PartStudioView>)| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| tool(v, w, cx))).unwrap();
        draw(cx, window);
    };
    open(|v, w, cx| v.open_section_dialog(w, cx));
    open(|v, w, cx| v.on_section_action(crate::section_dialog::Action::PlaneButton, w, cx));
    open(|v, w, cx| v.on_section_action(crate::section_dialog::Action::PopupList, w, cx));
    open(|v, w, cx| v.on_section_action(crate::section_dialog::Action::Cancel, w, cx));
    open(|v, w, cx| v.open_flatten(w, cx));
    open(|v, w, cx| v.open_draft(w, cx));
}

/// A view's picture, painted at the back of an app window.
struct Picture;

impl Render for Picture {
    fn render(&mut self, _: &mut Window, _: &mut gpui_kit::Context<Self>) -> impl IntoElement {
        div().size_full().child(noshape_ui::behind(div().absolute().inset_0().bg(gpui_kit::red())))
    }
}

/// The window's root once covered the 3D view with its own fill.
#[gpui::test]
fn nothing_covers_a_picture_at_the_back(cx: &mut TestAppContext) {
    if !in_theme("nothing_covers_a_picture_at_the_back") {
        return;
    }
    cx.update(gpui_kit::init);
    let (window, _) = cx.update(|cx| crate::os_menu::open_window(gpui_kit::WindowOptions::default(), cx, |_, cx| cx.new(|_| Picture))).unwrap();
    cx.run_until_parked();
    let quads = cx.update_window(window, |_, w, _| w.painted_quads()).unwrap();
    let at = quads.iter().position(|q| q.background == gpui_kit::red().into()).expect("the picture is painted");
    let picture = &quads[at];
    assert!(quads.iter().any(|q| q.order < picture.order), "the ground lies under it");
    let over: Vec<_> = quads.iter().filter(|q| q.order > picture.order && !q.background.is_transparent() && q.bounds.size.height > picture.bounds.size.height / 2.).collect();
    assert!(over.is_empty(), "{over:?}");
}

struct TwoLists(Vec<Entity<crate::os_select::OsSelect>>);

impl Render for TwoLists {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        v_flex().size_full().justify_between().children(self.0.iter().map(|s| div().w(px(200.)).child(s.clone())))
    }
}

/// A right-click menu keeps its line and shadow inside the window, in every corner.
#[gpui::test]
fn a_right_click_menu_stays_off_the_windows_edges(cx: &mut TestAppContext) {
    if !in_theme("a_right_click_menu_stays_off_the_windows_edges") {
        return;
    }
    let (window, _, _, _) = block_part(cx, "new-look-menu-room");
    let mut cx = VisualTestContext::from_window(window, cx);
    let end = cx.update(|w, _| w.viewport_size());
    for at in [point(px(1.), px(1.)), point(end.width - px(1.), px(1.)), point(px(1.), end.height - px(1.)), point(end.width - px(1.), end.height - px(1.))] {
        cx.update(|w, cx| {
            let menu = crate::os_menu::OsMenu::build(w, cx, |m, _, _| m.item(crate::os_menu::OsMenuItem::new("Rename")).item(crate::os_menu::OsMenuItem::new("Delete")));
            crate::os_menu::open(at, menu, w, cx);
        });
        cx.run_until_parked();
        let b = cx.update(|_, cx| crate::os_menu::open_bounds(cx)).expect("the menu open");
        let room = [b.left(), b.top(), end.width - b.right(), end.height - b.bottom()];
        assert!(room.iter().all(|r| *r >= px(3.5)), "opened at {at:?}: {room:?}");
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
    }
}

/// A feature's right-click menu: its names in one column, and nothing under it lit by the pointer on its rows.
#[gpui::test]
fn a_features_menu_lines_up_and_hides_what_is_under_it(cx: &mut TestAppContext) {
    if !in_theme("a_features_menu_lines_up_and_hides_what_is_under_it") {
        return;
    }
    let (window, _, _, _) = block_part(cx, "new-look-feature-menu");
    let mut cx = VisualTestContext::from_window(window, cx);
    cx.run_until_parked();
    let row = cx.debug_bounds("feature:Extrude 1").expect("the feature's row");
    let at = point(row.left() + px(40.), row.center().y);
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    cx.run_until_parked();
    let (menu, labels) = cx.update(|_, cx| (crate::os_menu::open_bounds(cx).expect("the menu open"), crate::os_menu::open_labels(cx)));
    let labels = labels.iter().filter(|l| *l != "———").map(|l| l.split('\t').next().unwrap().to_string()).collect::<Vec<_>>();
    assert!(labels.len() > 5, "{labels:?}");
    // (`open_bounds` is inside the menu's line.)
    let column = menu.left() - px(noshape_ui::t().size.border) + px(noshape_ui::t().menu.inset + noshape_ui::menu_columns(16., true).1);
    let mut under = Vec::new();
    for label in labels {
        let name = cx.debug_bounds(format!("name:{label}").leak()).unwrap_or_else(|| panic!("{label} is drawn"));
        assert_eq!(name.left(), column, "{label}");
        if !menu.contains(&name.center()) {
            continue;
        }
        cx.simulate_mouse_move(name.center(), None, Modifiers::none());
        cx.run_until_parked();
        let list = |b: &Bounds<gpui_kit::Pixels>| b.right() <= row.right() && b.size.height < px(60.) && !menu.dilate(px(1.)).contains(&b.center());
        under.push(cx.filled_shapes().into_iter().filter(|(b, _)| list(b)).collect::<Vec<_>>());
    }
    assert!(under.windows(2).all(|two| two[0] == two[1]), "the list under the menu changes with the pointer");
}

/// A dropdown's list stands 4 px under its field, or above it at the window's foot.
#[gpui::test]
fn a_dropdowns_list_stands_4_px_from_its_field(cx: &mut TestAppContext) {
    if !in_theme("a_dropdowns_list_stands_4_px_from_its_field") {
        return;
    }
    cx.update(gpui_kit::init);
    let window = cx.add_window(|_, cx| {
        let list = |id: &'static str, cx: &mut Context<TwoLists>| {
            cx.new(|_| {
                let mut s = crate::os_select::OsSelect::new(id);
                s.set_items(["Blind", "Up to next", "Up to face"].map(|n| (n.into(), n.into())).to_vec(), "Blind");
                s
            })
        };
        TwoLists(vec![list("upper", cx), list("lower", cx)])
    });
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    cx.run_until_parked();
    let field = |cx: &mut VisualTestContext, id: &'static str| cx.debug_bounds(id).unwrap();
    for (id, under) in [("os-select:upper", true), ("os-select:lower", false)] {
        let f = field(&mut cx, id);
        cx.simulate_click(f.center(), Modifiers::none());
        cx.run_until_parked();
        let (f, list) = (field(&mut cx, id), field(&mut cx, "os-select-list"));
        let gap = if under { list.top() - f.bottom() } else { f.top() - list.bottom() };
        assert!((gap - px(4.)).abs() < px(0.51), "{id}: {gap} between {f:?} and {list:?}");
        assert_eq!(list.left(), f.left(), "{id}");
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
    }
}

/// Material: the open list of libraries lies over the panel; a second click on the field closes it.
#[gpui::test]
fn the_list_of_material_libraries_lies_over_the_panel(cx: &mut TestAppContext) {
    if !in_theme("the_list_of_material_libraries_lies_over_the_panel") || !noshape_ui::floating() {
        return;
    }
    let (window, view, _, _) = block_part(cx, "new-look-material-libraries");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let body = v.display.bodies.first().expect("the block").id.clone();
            v.open_material_panel(vec![body], w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    let at = |cx: &mut TestAppContext, id: &'static str| VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("no {id}"));
    let press = |cx: &mut TestAppContext| {
        let to = at(cx, "matlib-select").center();
        VisualTestContext::from_window(window, cx).simulate_click(to, gpui_kit::Modifiers::default());
        draw(cx, window);
    };
    let under = at(cx, "mat-picker");
    press(cx);
    let list = cx.update(|cx| crate::os_menu::open_bounds(cx)).expect("the list is open");
    assert!(list.intersects(&under), "{list:?} over {under:?}");
    assert_eq!(at(cx, "mat-picker"), under, "what follows stays");
    press(cx);
    assert!(!cx.update(|cx| crate::os_menu::is_open(cx)), "a second click closes it");
}

/// The lit row of a list that scrolls leaves the same room on both sides: its bar lies over the rows.
#[gpui::test]
fn a_long_dropdowns_lit_row_is_as_far_from_both_sides(cx: &mut TestAppContext) {
    if !in_theme("a_long_dropdowns_lit_row_is_as_far_from_both_sides") {
        return;
    }
    cx.update(gpui_kit::init);
    let window = cx.add_window(|_, cx| {
        TwoLists(vec![cx.new(|_| {
            let mut s = crate::os_select::OsSelect::new("long");
            s.set_items((1..=12).map(|n| (format!("{n}").into(), format!("Plane {n}").into())).collect(), "1");
            s
        })])
    });
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    cx.run_until_parked();
    let field = cx.debug_bounds("os-select:long").unwrap();
    cx.simulate_click(field.center(), Modifiers::none());
    cx.run_until_parked();
    cx.update(|w, _| w.refresh());
    cx.run_until_parked();
    let list = cx.debug_bounds("os-select-list").unwrap();
    let t = noshape_ui::t();
    let lit: Vec<_> = cx.filled_shapes().into_iter().map(|(b, _)| b).filter(|b| list.contains(&b.center()) && b.size.height <= px(t.menu.row) && b.size.width > list.size.width / 2.).collect();
    assert_eq!(lit.len(), 1, "one lit row in {list:?}: {lit:?}");
    assert_eq!(lit[0].left() - list.left(), list.right() - lit[0].right(), "{:?} in {list:?}", lit[0]);
}

/// Section view's planes: the grip is a dialog's bar, and the list stands under its field with a menu's rows.
#[gpui::test]
fn section_views_plane_list_is_a_menu(cx: &mut TestAppContext) {
    if !in_theme("section_views_plane_list_is_a_menu") {
        return;
    }
    use crate::section_dialog::Action;
    let (window, view, _, _) = block_part(cx, "new-look-section-planes");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.open_section_dialog(w, cx);
            v.on_section_action(Action::PlaneButton, w, cx);
            v.on_section_action(Action::PopupList, w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    let t = noshape_ui::t();
    let mut vcx = VisualTestContext::from_window(window, cx);
    let mut at = |id: &'static str| vcx.debug_bounds(id).unwrap_or_else(|| panic!("no {id}"));
    assert!(at("grip").size.width > at("grip").size.height * 4., "a bar: {:?}", at("grip"));
    let (field, list) = (at("sec-pop-select"), at("sec-pop-list"));
    assert!((list.top() - field.bottom() - px(t.space.xs)).abs() < px(0.51), "{list:?} under {field:?}");
    assert_eq!(list.left(), field.left());
    let (card, flip) = (at("sec-plane-popup"), at("sec-pop-flip"));
    assert_eq!((flip.size.height, flip.size.width), (field.size.height, field.size.height), "{flip:?} beside {field:?}");
    assert_eq!((field.left() - card.left(), card.right() - at("sec-pop-cancel").right()), (px(t.form.pad + t.size.border), px(t.form.pad + t.size.border)), "{card:?}");
    let rows = ["sec-pop-Top", "sec-pop-Front", "sec-pop-Right"].map(&mut at);
    // A row takes clicks up to the menu's line and halfway to the next one; its fill is drawn a menu's inset inside.
    let (line, above) = (px(t.size.border), px(t.menu.inset - t.size.item_gap / 2.));
    for row in &rows {
        assert_eq!((row.left() - list.left(), list.right() - row.right(), row.size.height), (line, line, px(t.menu.row)), "{row:?} in {list:?}");
    }
    assert_eq!((rows[0].top() - list.top(), list.bottom() - rows[2].bottom()), (above, above), "{rows:?} in {list:?}");
    // The list hangs over the card's lower side: the card's line must not run across it.
    assert!(list.top() < card.bottom() && card.bottom() < list.bottom(), "{list:?} over {card:?}");
    let (scale, painted) = cx.update_window(window, |_, w, _| (w.scale_factor(), w.painted_in_order())).unwrap();
    let last = |b: Bounds<Pixels>| painted.iter().rposition(|i| matches!(i, gpui_kit::PaintedItem::Quad(q) if q.bounds == b.scale(scale)));
    let (card_line, list_line) = (last(card).expect("the card's line"), last(list).expect("the list's line"));
    assert!(card_line < list_line, "the card's line is painted {card_line}th, the list's {list_line}th");
}

/// The ⋯ of the empty Inspection panel is the small round-cornered button of the other panels, also while it is open.
#[gpui::test]
fn the_empty_inspection_panels_more_is_a_small_button(cx: &mut TestAppContext) {
    if !in_theme("the_empty_inspection_panels_more_is_a_small_button") {
        return;
    }
    let Some(_gpu) = gpu_pointer() else { return };
    let m = matrix_studio(cx, "new-look-inspection-more");
    let small = px(noshape_ui::t().size.sm.height);
    for open in [false, true] {
        m.view.update(cx, |v, cx| {
            v.right_panel = Some(crate::part_studio::config_panel::RightPanel::Inspection);
            v.ui.inspection_more = open;
            cx.notify();
        });
        m.pointer.settle(cx, &m.view);
        let at = VisualTestContext::from_window(m.window, cx).debug_bounds("insp-more").expect("the panel's more");
        assert_eq!((at.size.width, at.size.height), (small, small), "open {open}");
    }
}

struct Key;

impl Render for Key {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().flex().child(crate::ui::finder_key("alt/⌥").debug_selector(|| "key-alone".into()))
    }
}

/// The foot of the tool search: its keys as wide as their names, and its switch beside its label (user 12-28).
#[gpui::test]
fn the_tool_searchs_foot_keeps_its_keys_whole_and_its_switch_by_its_label(cx: &mut TestAppContext) {
    if !in_theme("the_tool_searchs_foot_keeps_its_keys_whole_and_its_switch_by_its_label") {
        return;
    }
    let (window, _, _, _) = block_part(cx, "new-look-tool-search");
    let alone = cx.add_window(|_, _| Key);
    let mut alone = VisualTestContext::from_window(alone.into(), cx);
    alone.run_until_parked();
    let whole = alone.debug_bounds("key-alone").expect("a key by itself").size.width;
    let mut cx = VisualTestContext::from_window(window, cx);
    cx.simulate_keystrokes("alt-c");
    cx.run_until_parked();
    let [key, setting] = ["tool-search-key", "tool-search-highlight"].map(|name| cx.debug_bounds(name).expect(name));
    assert_eq!(key.size.width, whole, "the key's name stays inside its box");
    let of_its_own = noshape_ui::t().font.size.body * 25.;
    assert!(setting.size.width < px(of_its_own), "the switch stands away from its label: {setting:?}");
    assert!(setting.left() > key.right(), "the setting stands after the keys: {setting:?} after {key:?}");
}

/// The cross in a field one types in fills the field's end, line to line; what the pointer lights stands 2 px inside it (user 12-28).
#[gpui::test]
fn the_cross_in_a_field_fills_the_fields_end(cx: &mut TestAppContext) {
    if !in_theme("the_cross_in_a_field_fills_the_fields_end") {
        return;
    }
    let (window, view, _, _) = block_part(cx, "new-look-field-cross");
    let mut cx = VisualTestContext::from_window(window, cx);
    let two_px_inside = |cx: &mut VisualTestContext, cross: Bounds<Pixels>| {
        let lit = cx.debug_bounds("field-x-lit").expect("what the pointer lights");
        let room = [lit.top() - cross.top(), cross.bottom() - lit.bottom(), lit.left() - cross.left(), cross.right() - lit.right()];
        assert_eq!(room, [px(2.); 4], "{lit:?} in {cross:?}");
    };

    cx.simulate_keystrokes("alt-c");
    cx.simulate_input("fil");
    cx.run_until_parked();
    let [field, cross] = ["tool-search-field", "input-clear"].map(|name| cx.debug_bounds(name).expect(name));
    let line = px(noshape_ui::t().size.border);
    assert_eq!(field.size.height, px(noshape_ui::t().size.control));
    assert_eq!([cross.top() - field.top(), field.bottom() - cross.bottom(), field.right() - cross.right()], [line; 3], "{cross:?} in {field:?}");
    two_px_inside(&mut cx, cross);
    // Its very corner takes the click; the keyboard stays in the field.
    cx.simulate_click(point(cross.right() - px(0.5), cross.top() + px(0.5)), Modifiers::none());
    cx.run_until_parked();
    assert!(cx.debug_bounds("input-clear").is_none(), "the click emptied the field");
    cx.simulate_input("fil");
    cx.run_until_parked();
    assert!(cx.debug_bounds("input-clear").is_some(), "typing goes on in the field");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();

    cx.update(|window, cx| view.update(cx, |v, cx| v.set_filter("ext", window, cx)));
    cx.run_until_parked();
    let cross = cx.debug_bounds("field-x").expect("the feature filter's cross");
    assert_eq!(cross.size.height, px(noshape_ui::t().search.height), "from the field's top to its bottom");
    two_px_inside(&mut cx, cross);
    cx.simulate_click(point(cross.left() + px(0.5), cross.bottom() - px(0.5)), Modifiers::none());
    cx.run_until_parked();
    assert!(cx.debug_bounds("field-x").is_none(), "the click emptied the filter");
    assert_eq!(cx.update(|_, cx| view.read(cx).ui.filter_query.clone()), "");
}

/// The eye of a row of the lists is a button at the end of the row's fill, as high as the row; what the pointer lights
/// stands 2 px inside that fill all round (user 12-28).
#[gpui::test]
fn the_eye_of_a_row_fills_the_rows_end(cx: &mut TestAppContext) {
    if !in_theme("the_eye_of_a_row_fills_the_rows_end") {
        return;
    }
    let (window, view, _, _) = block_part(cx, "new-look-row-eye");
    let (part, sketch) = cx.update(|cx| {
        let v = view.read(cx);
        (v.display.bodies[0].id.clone(), v.studio(cx).unwrap().features.iter().find(|f| f.type_id == "sketch").unwrap().id)
    });
    let mut cx = VisualTestContext::from_window(window, cx);
    let hidden = |cx: &mut VisualTestContext| cx.update(|_, cx| view.read(cx).display.bodies[0].hidden);
    for (row, eye) in [(format!("part-row-{part}"), format!("part-eye-{part}")), (format!("feature-row-{sketch:?}"), format!("feat-eye-{sketch:?}"))] {
        let [row, eye]: [&'static str; 2] = [row, eye].map(|name| &*name.leak());
        let [row, eye] = [row, eye].map(|name| cx.debug_bounds(name).expect(name));
        assert_eq!([eye.top(), eye.right(), eye.bottom()], [row.top(), row.right(), row.bottom()], "{eye:?} in {row:?}");
        assert_eq!(eye.size.width, eye.size.height - px(noshape_ui::t().size.item_gap), "as wide as the row's fill is high");
    }
    let [row, eye] = [format!("part-row-{part}"), format!("part-eye-{part}")].map(|name| cx.debug_bounds(name.leak()).unwrap());
    // The parts list is drawn last: the shape found by its name is its row's.
    let lit = cx.debug_bounds("row-end-lit").expect("what the pointer lights");
    assert_eq!((lit.size.width, lit.size.height), (eye.size.width - px(4.), eye.size.width - px(4.)), "2 px inside the fill");
    assert_eq!(eye.right() - lit.right(), px(2.), "{lit:?} in {eye:?}");
    for corner in [point(row.right() - px(0.5), row.top() + px(0.5)), point(eye.left() + px(0.5), row.bottom() - px(0.5))] {
        let before = hidden(&mut cx);
        cx.simulate_click(corner, Modifiers::none());
        // The part hides once the studio has regenerated.
        wait_until(&mut cx, window, |cx| !view.read(cx).ui_busy());
        assert_eq!(hidden(&mut cx), !before, "the eye's corner {corner:?} takes the click");
    }
}

/// Every line of the Variable table shows: a computed value leaves the line under it free, and the line over the names
/// ends with the table, not with the panel (user 12-28).
#[gpui::test]
fn the_variable_tables_lines_are_whole(cx: &mut TestAppContext) {
    if !in_theme("the_variable_tables_lines_are_whole") {
        return;
    }
    // (Wider than the table's columns.)
    crate::ui::set_right_panel_w(712.);
    let (window, _, _) = rib_variables(cx, "new-look-variable-lines");
    let mut cx = VisualTestContext::from_window(window, cx);
    let mut at = |name: &'static str| cx.debug_bounds(name).expect(name);
    let [result, name, first, last, columns] = ["pvar-result-3", "pvar-name-drag-3", "pvar-head-0", "pvar-head-3", "pvar-columns"].map(&mut at);
    let line = px(noshape_ui::t().size.border);
    assert_eq!([result.top(), result.bottom()], [name.top(), name.bottom() - line], "{result:?} beside {name:?}");
    assert_eq!([columns.left(), columns.top()], [first.left() - line, first.top() - line], "the lines over and before the names");
    assert_eq!(columns.right(), last.right(), "the line over the names ends with the last column");
    let foot = at("tables-foot-line");
    assert_eq!([columns.left(), columns.right()], [foot.left(), foot.right()], "the table stands under the same edges as the line over its buttons");
}

/// Every setting of a feature dialog can be seen and used, in Classic too: the body is as high as its rows, and a window
/// too low for them scrolls them instead of squeezing them (user pictures 12-28: a body 4 px high).
#[gpui::test]
fn a_feature_dialogs_body_holds_its_fields(cx: &mut TestAppContext) {
    // Classic too, in this run.
    in_theme("a_feature_dialogs_body_holds_its_fields");
    let (window, view, _, _) = block_part(cx, "new-look-dialog-body");
    let least = px(if noshape_ui::floating() { 28. } else { 14. });
    for (ty, count) in [("sketch", 4), ("extrude", 8), ("fillet", 6), ("hole", 10)] {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                let placed = v.studio(cx).unwrap().features.iter().find(|f| f.type_id == ty).map(|f| f.id);
                match placed {
                    Some(id) => v.edit_feature(id, w, cx),
                    None => v.start_feature(ty, w, cx),
                }
            })
        })
        .unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        let ids: Vec<&'static str> = cx.update(|cx| view.read(cx).edit.as_ref().expect(ty).dialog.read(cx).ty.params.iter().map(|s| s.id).collect());
        let resize = |cx: &mut TestAppContext, height: f32| {
            VisualTestContext::from_window(window, cx).simulate_resize(gpui_kit::size(px(1280.), px(height)));
            draw(cx, window);
            draw(cx, window);
        };
        let at = |cx: &mut TestAppContext, name: String| VisualTestContext::from_window(window, cx).debug_bounds(name.leak());
        let fields = |cx: &mut TestAppContext| -> Vec<(String, Bounds<Pixels>)> {
            let names = ids.iter().flat_map(|id| ["row-", "numf-", "q-", "cbr-"].map(|kind| format!("{kind}{id}")));
            names.filter_map(|name| Some((name.clone(), at(cx, name)?))).collect()
        };
        resize(cx, 1400.);
        let (dialog, body, tall) = (at(cx, "feature-dialog".into()).unwrap(), at(cx, "dialog-body".into()).unwrap(), fields(cx));
        assert!(tall.len() >= count, "{ty}: {tall:?}");
        for (name, field) in &tall {
            assert!(field.size.height >= least, "{ty}: {name} is {:?} high", field.size.height);
            assert!(field.top() >= body.top() && field.bottom() <= body.bottom(), "{ty}: {name} {field:?} outside the body {body:?}");
        }
        let low = f32::from(dialog.bottom() - body.size.height / 2.);
        resize(cx, low);
        let (cut, squeezed) = (at(cx, "dialog-body".into()).unwrap(), fields(cx));
        assert!(cut.size.height >= body.size.height / 2. - px(1.), "{ty}: {cut:?} of {body:?} in a low window");
        for ((name, tall), (_, low)) in tall.iter().zip(&squeezed) {
            assert_eq!(low.size.height, tall.size.height, "{ty}: {name} in a low window");
        }
        if cut.size.height < body.size.height - px(1.) {
            let delta = gpui_kit::ScrollDelta::Pixels(point(px(0.), -body.size.height));
            let wheel = gpui_kit::ScrollWheelEvent { position: cut.center(), delta, ..Default::default() };
            VisualTestContext::from_window(window, cx).simulate_event(wheel);
            draw(cx, window);
            let last = fields(cx).into_iter().max_by(|a, b| a.1.bottom().partial_cmp(&b.1.bottom()).unwrap()).unwrap();
            assert!(last.1.bottom() <= cut.bottom() + px(0.5), "{ty}: scrolled to its end, {last:?} is still under {cut:?}");
        }
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.cancel_edit(w, cx))).unwrap();
        draw(cx, window);
    }
}

/// The line beside the settings of a group runs from the first to the last of them, through the room between them.
#[gpui::test]
fn a_groups_line_runs_through_the_room_between_its_settings(cx: &mut TestAppContext) {
    // Classic too, in this run.
    in_theme("a_groups_line_runs_through_the_room_between_its_settings");
    let (window, view, _, _) = block_part(cx, "new-look-group-line");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("sheetMetalStart", w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    VisualTestContext::from_window(window, cx).simulate_resize(gpui_kit::size(px(1280.), px(1400.)));
    draw(cx, window);
    draw(cx, window);
    let lines: Vec<Option<Bounds<Pixels>>> = (0..40).map(|k| VisualTestContext::from_window(window, cx).debug_bounds(format!("group-line-{k}-0").leak())).collect();
    let pairs: Vec<_> = lines.windows(2).filter_map(|w| Some((w[0]?, w[1]?))).collect();
    assert!(pairs.len() >= 4, "two groups of several settings: {lines:?}");
    for (line, next) in &pairs {
        assert!(line.bottom() >= next.top() - px(0.5), "the line stops at {:?}, its next piece starts at {:?}", line.bottom(), next.top());
        assert!(line.bottom() <= next.bottom(), "the line {line:?} runs past the next setting's {next:?}");
    }
    let last = lines.windows(2).filter(|w| w[0].is_some() && w[1].is_none()).count();
    assert!(last >= 2, "each group's line ends: {lines:?}");
}

/// Measure's lists are as wide as each other, up to the panel's room, each arrow at the end and off its text.
#[gpui::test]
fn measures_lists_end_together_with_their_arrows(cx: &mut TestAppContext) {
    if !in_theme("measures_lists_end_together_with_their_arrows") {
        return;
    }
    let (m, _) = super::hover_matrix::measure_open_at_mid(cx, "new-look-measure-lists");
    let mut cx = VisualTestContext::from_window(m.window, cx);
    let mut at = |name: &'static str| cx.debug_bounds(name).expect(name);
    let panel = at("measure-panel");
    let t = noshape_ui::t();
    let end = panel.right() - px(t.form.pad + t.select.right);
    for (value, arrow) in [("measure-type-value", "measure-type-arrow"), ("measure-length-unit-value", "measure-length-unit-arrow"), ("measure-angle-unit-value", "measure-angle-unit-arrow")] {
        let (value, arrow) = (at(value), at(arrow));
        assert!((arrow.right() - end).abs() < px(1.01), "{arrow:?} ends at {end:?} in {panel:?}");
        assert!(arrow.left() - value.right() >= px(t.space.xs) - px(0.01), "{arrow:?} touches {value:?}");
    }
}

/// Measure's lists light up under the pointer, like every other field.
#[gpui::test]
fn measures_lists_answer_the_pointer(cx: &mut TestAppContext) {
    if !in_theme("measures_lists_answer_the_pointer") {
        return;
    }
    let (m, _) = super::hover_matrix::measure_open_at_mid(cx, "new-look-measure-pointed");
    let mut vcx = VisualTestContext::from_window(m.window, cx);
    let lists = ["measure-type-value", "measure-length-unit-value", "measure-angle-unit-value"];
    noshape_ui_test_support::assert_answers_the_pointer(&mut vcx, &lists, gpui_kit::point(px(300.), px(400.)), |cx| draw(cx, m.window));
}

/// The names of the Configurations box begin under its title, its split button ends where the fields do. A switch
/// there ends its row, all of them in one line at the fields' end, and its whole row
/// takes the click (user 12-30: each stood right after its name).
#[gpui::test]
fn the_configurations_boxs_switches_end_their_rows(cx: &mut TestAppContext) {
    if !in_theme("the_configurations_boxs_switches_end_their_rows") {
        return;
    }
    let (window, view, _, _) = block_part(cx, "new-look-config-switches");
    let names = ["Lid", "Feet under the case", "Wide"];
    let (list, boxes) = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let (mut list, mut boxes) = (String::new(), Vec::new());
            v.edit_config("Configure", cx, |ps| {
                boxes = names.map(|name| noshape_ops::config::add_checkbox_input(ps, name, false)).to_vec();
                list = noshape_ops::config::add_input(ps, "Size");
                ps.configuration.inputs[1].excluded = true;
                ps.configuration.inputs[3].excluded = true;
            });
            v.ui.cfg_box.height = Some(300.);
            (list, boxes)
        })
    });
    draw(cx, window);
    let mut vcx = VisualTestContext::from_window(window, cx);
    let mut at = |name: String| vcx.debug_bounds(Box::leak(name.clone().into_boxed_str())).unwrap_or_else(|| panic!("{name} drawn"));
    let field = at(format!("cfgbox-field-{list}"));
    let rows = boxes.iter().map(|id| at(format!("cfgbox-cb-{id}"))).collect::<Vec<_>>();
    let texts = boxes.iter().map(|id| at(format!("cfgbox-label-{id}"))).collect::<Vec<_>>();
    let (title, split, name) = (at("cfgbox-title".into()), at("cfgbox-split".into()), at(format!("cfgbox-label-{list}")));
    assert!((split.right() - field.right()).abs() < px(0.5), "the split button {split:?} ends where the field does {field:?}");
    for left in texts.iter().chain([&name]).map(|t| t.left()) {
        assert!((title.left() - left).abs() < px(0.5), "a name begins at {left:?}, the title at {:?}", title.left());
    }
    let size = &noshape_ui::t().size;
    let inset = (size.row - size.xs.height) / 2.;
    let shapes = vcx.filled_shapes();
    for ((row, text), id) in rows.iter().zip(&texts).zip(&boxes) {
        assert!((row.right() - field.right()).abs() < px(0.5), "a switch's row {row:?} ends where the field does {field:?}");
        let track = shapes.iter().map(|(b, _)| *b).filter(|b| b.size.height == px(size.xs.height) && row.contains(&b.center())).max_by(|a, b| a.size.width.partial_cmp(&b.size.width).unwrap()).expect("the switch drawn");
        assert!((row.right() - track.right() - px(inset)).abs() < px(0.5), "the switch {track:?} stands at the end of {row:?}");
        assert!(text.right() < track.left(), "the name {text:?} stands before its switch {track:?}");
        // Between the name and the switch, where nothing is drawn.
        vcx.simulate_click(point((text.right() + track.left()) / 2., row.center().y), gpui_kit::Modifiers::default());
        let on = vcx.update(|_, cx| view.read(cx).config_values.0.get(id).cloned());
        assert_eq!(on.as_deref(), Some("true"), "a click on the row of {id} turns it on");
    }
}

fn draw_switch(vcx: &mut VisualTestContext) {
    vcx.update(|w, cx| w.draw(cx).clear(cx));
    vcx.run_until_parked();
}

/// Export's settings are switches at the end of their rows, as in every other dialog, with the rules' link before its own.
#[gpui::test]
fn export_has_switches(cx: &mut TestAppContext) {
    if !in_theme("export_has_switches") {
        return;
    }
    let (window, _, _, _) = block_part(cx, "new-look-export-switches");
    let run: crate::part_studio::export::RunExport = std::rc::Rc::new(|_, _, _, _| {});
    cx.update_window(window, |_, w, cx| crate::part_studio::export::open_export_modal("Export".into(), true, run, w, cx)).unwrap();
    draw(cx, window);
    let mut vcx = VisualTestContext::from_window(window, cx);
    if vcx.debug_bounds("ex-apply-rules").is_none() {
        noshape_ui_test_support::assert_switch_ends_its_row(&mut vcx, "ex-individual", draw_switch);
    }
    noshape_ui_test_support::assert_switch_ends_its_row(&mut vcx, "ex-apply-rules", draw_switch);
    noshape_ui_test_support::assert_switch_ends_its_row(&mut vcx, "ex-hidden", draw_switch);
    let [first, second, third, file] = ["ex-individual", "ex-apply-rules", "ex-hidden", "ex-file"].map(|id| vcx.debug_bounds(id).unwrap_or_else(|| panic!("no {id}")));
    for row in [first, second, third] {
        assert_eq!((row.left(), row.right()), (file.left(), file.right()), "{row:?}");
    }
    assert_eq!((second.top(), third.top()), (first.bottom(), second.bottom()), "right under each other");
    let [help, cross] = ["help-Import and export", "modal-close"].map(|id| vcx.debug_bounds(id).unwrap_or_else(|| panic!("no {id}")));
    assert_eq!(help.center().y, cross.center().y, "the help beside the cross, as in every other dialog");
    assert!(help.right() <= cross.left(), "{help:?} {cross:?}");
}

/// The same for a flat pattern's or a face's Export as DXF/DWG.
#[gpui::test]
fn a_dxf_export_has_switches(cx: &mut TestAppContext) {
    if !in_theme("a_dxf_export_has_switches") {
        return;
    }
    let (window, view, _, _) = block_part(cx, "new-look-dxf-switches");
    let face = cx.update(|cx| view.read(cx).display.bodies[0].face_refs[0].clone());
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_cad_export(crate::part_studio::flat_export::CadSource::Face(face), w, cx))).unwrap();
    draw(cx, window);
    let mut vcx = VisualTestContext::from_window(window, cx);
    for row in ["fx-workspace-units", "fx-splines", "fx-z"] {
        noshape_ui_test_support::assert_switch_ends_its_row(&mut vcx, row, draw_switch);
    }
    let [file, units, splines, z] = ["fx-file", "fx-workspace-units", "fx-splines", "fx-z"].map(|id| vcx.debug_bounds(id).unwrap_or_else(|| panic!("no {id}")));
    for row in [units, splines, z] {
        assert_eq!((row.left(), row.right()), (file.left(), file.right()), "{row:?}");
    }
    assert_eq!(z.top(), splines.bottom(), "right under each other");
}

/// Create selection's setting is a switch at the end of its row, as in every other dialog.
#[gpui::test]
fn create_selection_has_a_switch(cx: &mut TestAppContext) {
    if !in_theme("create_selection_has_a_switch") {
        return;
    }
    let (window, view, _, _) = block_part(cx, "new-look-create-selection");
    cx.update(|cx| view.update(cx, |v, cx| v.open_create_selection(point(px(300.), px(200.)), crate::part_studio::create_selection::CsTarget::Selection, cx)));
    draw(cx, window);
    noshape_ui_test_support::assert_switch_ends_its_row(&mut VisualTestContext::from_window(window, cx), "cs-patterns", draw_switch);
    assert!(view.read_with(cx, |v, _| v.ui.create_selection.as_ref().unwrap().patterns));
}

/// A direction button beside a selection field stands level with its box, not between the name and the box.
#[gpui::test]
fn a_direction_button_stands_level_with_its_selection_box(cx: &mut TestAppContext) {
    if !in_theme("a_direction_button_stands_level_with_its_selection_box") {
        return;
    }
    let (window, view, _, _) = block_part(cx, "new-look-level-flip");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("sheetMetalBend", w, cx))).unwrap();
    draw(cx, window);
    let mut vcx = VisualTestContext::from_window(window, cx);
    let [field, flip] = ["q-bendReference", "flip-holdOtherSide"].map(|id| vcx.debug_bounds(id).unwrap_or_else(|| panic!("no {id}")));
    // The field is its name and its box.
    let boxed = field.bottom() - px(noshape_ui::t().size.md.height / 2.);
    assert!((flip.center().y - boxed).abs() < px(1.), "the button {flip:?} beside the box at the foot of {field:?}");
}

/// The name of Derived's Part Studio field is as far from it as a name from every other field.
#[gpui::test]
fn a_reference_fields_name_stands_over_it(cx: &mut TestAppContext) {
    if !in_theme("a_reference_fields_name_stands_over_it") {
        return;
    }
    let (window, view, _, _) = block_part(cx, "new-look-ref-name");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("importDerived", w, cx))).unwrap();
    draw(cx, window);
    noshape_ui_test_support::assert_named_above(&mut VisualTestContext::from_window(window, cx), "ref-partStudio", noshape_ui::label_gap());
}

/// "Select items to insert" is as wide as every other dialog and names its box over it.
#[gpui::test]
fn select_items_to_insert_names_its_box_and_hide_show_has_its_title(cx: &mut TestAppContext) {
    if !in_theme("select_items_to_insert_names_its_box_and_hide_show_has_its_title") {
        return;
    }
    let (window, view, _, _) = block_part(cx, "new-look-insert-go");
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            let context = noshape_app_core::assembly_context::AssemblyContext {
                assembly: v.tab,
                assembly_name: "Assembly 1".into(),
                part: None,
                occurrences: Vec::new(),
                insert_at: Some(Default::default()),
                camera: None,
                context: None,
                other: None,
            };
            v.set_assembly_context(Some(context), cx);
            v.open_insert_go(cx);
        })
    })
    .unwrap();
    draw(cx, window);
    let mut vcx = VisualTestContext::from_window(window, cx);
    assert_eq!(vcx.debug_bounds("insert-go").expect("the dialog").size.width, px(noshape_ui::t().form.width));
    noshape_ui_test_support::assert_named_above(&mut vcx, "picks", noshape_ui::label_gap());
    cx.update_window(window, |_, _, cx| {
        view.update(cx, |v, cx| {
            v.ui.in_context.as_mut().unwrap().hide_show_open = true;
            cx.notify();
        })
    })
    .unwrap();
    draw(cx, window);
    let panel = VisualTestContext::from_window(window, cx).debug_bounds("hs-panel").expect("Hide/show context instances");
    assert_eq!(panel.size.width, px(noshape_ui::card_width(0.)), "its title needs a feature dialog's width");
}

/// A dialog's title too long for one line beside its buttons goes on in a second one, in every language.
#[gpui::test]
fn the_dialogs_long_titles_are_whole_in_every_language(cx: &mut TestAppContext) {
    if !in_theme("the_dialogs_long_titles_are_whole_in_every_language") {
        return;
    }
    fn in_an_assembly(v: &mut PartStudioView, cx: &mut gpui_kit::Context<PartStudioView>) {
        let context = noshape_app_core::assembly_context::AssemblyContext {
            assembly: v.tab,
            assembly_name: "Assembly 1".into(),
            part: None,
            occurrences: Vec::new(),
            insert_at: Some(Default::default()),
            camera: None,
            context: None,
            other: None,
        };
        v.set_assembly_context(Some(context), cx);
    }
    let dialogs: [(&str, OpenDialog); 4] = [
        ("Mass and section properties", |v, _, cx| v.open_mass(cx)),
        ("Add custom tables", |v, w, cx| {
            v.right_panel = Some(crate::part_studio::config_panel::RightPanel::CustomTables);
            v.open_add_tables(w, cx);
        }),
        ("Select items to insert", |v, _, cx| {
            in_an_assembly(v, cx);
            v.open_insert_go(cx);
        }),
        ("Hide/show context instances", |v, _, cx| {
            in_an_assembly(v, cx);
            v.ui.in_context.as_mut().unwrap().hide_show_open = true;
        }),
    ];
    for (k, (title, open)) in dialogs.into_iter().enumerate() {
        let (window, view, _, _) = block_part(cx, &format!("new-look-long-titles-{k}"));
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| (open(v, w, cx), cx.notify()))).unwrap();
        draw(cx, window);
        noshape_ui_test_support::assert_title_whole(&mut VisualTestContext::from_window(window, cx), title, &crate::i18n::LANGUAGES, |vcx, code| {
            crate::i18n::set_current(code);
            vcx.update(|w, cx| (w.refresh(), w.draw(cx).clear(cx)));
            vcx.run_until_parked();
        });
        crate::i18n::set_current("en");
        close_windows(cx);
    }
}

/// Its list of criteria is a box like the Selection field under it; the help stands under the cross.
#[gpui::test]
fn create_selection_has_a_box_for_its_list(cx: &mut TestAppContext) {
    if !in_theme("create_selection_has_a_box_for_its_list") {
        return;
    }
    let (window, view, _, _) = block_part(cx, "new-look-create-selection-list");
    cx.update(|cx| view.update(cx, |v, cx| v.open_create_selection(point(px(300.), px(200.)), crate::part_studio::create_selection::CsTarget::Selection, cx)));
    draw(cx, window);
    let mut vcx = VisualTestContext::from_window(window, cx);
    let [list, row, help, cross] = ["cs-kind", "cs-patterns", "help-Create selection", "cs-close"].map(|id| vcx.debug_bounds(id).unwrap_or_else(|| panic!("no {id}")));
    assert_eq!(list.size.height, px(noshape_ui::t().select.height));
    assert_eq!((list.left(), list.right()), (row.left(), row.right()));
    assert_eq!(help.center().x, cross.center().x);
}

/// Create selection's criteria, the panels' menus and lists, the visibility conditions' and a date's calendar.
#[gpui::test]
fn a_second_click_on_a_lists_field_closes_it(cx: &mut TestAppContext) {
    use crate::part_studio::{config_panel::RightPanel, create_selection::CsTarget};
    const TABLE: &str = r#"FeatureScript 3095;
import(path : "onshape/std/geometry.fs", version : "3095.0");
annotation { "Table Type Name" : "Sizes" }
export const sizes = defineTable(function(context is Context, definition is map) returns Table
    precondition
    {
    }
    {
        return table("Sizes", [tableColumnDefinition("size", "Size")], [tableRow({ "size" : "S" })]);
    });
"#;
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "a_second_click_on_a_lists_field_closes_it", crate::theme::set_dark) {
        return;
    }
    let (window, view, _, _) = block_part(cx, "list-field-twice");
    let mut vcx = VisualTestContext::from_window(window, cx);
    let toggles = |cx: &mut VisualTestContext, field: &str, list: &'static str| {
        noshape_ui_test_support::assert_field_toggles_its_list(cx, field.to_string().leak(), list, draw_switch);
    };
    let edit = |cx: &mut VisualTestContext, change: &dyn Fn(&mut PartStudioView, &mut Window, &mut Context<PartStudioView>)| {
        cx.update(|w, cx| view.update(cx, |v, cx| (change(v, w, cx), cx.notify())));
    };
    edit(&mut vcx, &|v, _, cx| v.open_create_selection(point(px(300.), px(200.)), CsTarget::Selection, cx));
    toggles(&mut vcx, "cs-kind", "cs-kind-list");
    edit(&mut vcx, &|v, _, _| (v.ui.create_selection, v.right_panel) = (None, Some(RightPanel::Inspection)));
    toggles(&mut vcx, "insp-more", "insp-more-menu");
    edit(&mut vcx, &|v, _, cx| v.edit_config("Select default tolerances", cx, |ps| ps.default_tolerances = Some("ISO 2768-c".into())));
    toggles(&mut vcx, "insp-types", "insp-types-list");
    edit(&mut vcx, &|v, _, cx| {
        let sizes = noshape_model::document::TabContent::FeatureStudio(noshape_model::custom::FeatureStudio { source: TABLE.into(), draft: None });
        v.doc.clone().update(cx, |d, cx| d.edit_document("Insert tab", cx, |doc| _ = doc.add_tab("Sizes", sizes)));
        v.right_panel = Some(RightPanel::CustomTables);
    });
    toggles(&mut vcx, "ct-selector", "ct-list");
    edit(&mut vcx, &|v, w, cx| {
        // The first list is always visible; two more fold, which brings the dialog's menu.
        v.edit_config("Configure", cx, |ps| (0..3).for_each(|_| _ = noshape_ops::config::add_input(ps, "List")));
        v.open_visibility_conditions(None, w, cx);
    });
    let input = view.read_with(&vcx, |v, cx| v.studio(cx).unwrap().configuration.inputs[0].id.clone());
    for field in ["vis-more", &format!("vis-pv-{input}")] {
        toggles(&mut vcx, field, "vis-dropdown");
    }
    let date = vcx.update(|_, cx| cx.open_window(WindowOptions::default(), |_, cx| cx.new(crate::date_time_field::DateTimeField::new)).unwrap());
    toggles(&mut VisualTestContext::from_window(date.into(), &vcx), "dtf-calendar-button", "dtf-calendar");
}

/// A name in the Configurations box keeps the names' room to its field, a long one by being cut (user 12-30: "Case size"
/// stood 5 px from its dropdown); the field gives way no further than its smallest width, and still ends in line.
#[gpui::test]
fn names_in_the_configurations_box_keep_their_room_to_the_fields(cx: &mut TestAppContext) {
    if !in_theme("names_in_the_configurations_box_keep_their_room_to_the_fields") {
        return;
    }
    let (window, view, _, _) = block_part(cx, "new-look-config-names");
    let ids = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let mut ids = Vec::new();
            v.edit_config("Configure", cx, |ps| {
                for name in ["Case size", "The material of the case and of its lid"] {
                    let id = noshape_ops::config::add_input(ps, "List");
                    noshape_ops::config::rename_input(ps, &id, name.into());
                    ids.push(id);
                }
                ids.push(noshape_ops::config::add_variable_input(ps, "Height", "LENGTH", "25 mm", None));
                ids.push(noshape_ops::config::add_variable_input(ps, "The distance from the wall to the case", "LENGTH", "25 mm", None));
                ps.configuration.inputs[1].excluded = true;
            });
            v.ui.cfg_box.height = Some(300.);
            ids
        })
    });
    draw(cx, window);
    let mut vcx = VisualTestContext::from_window(window, cx);
    let mut at = |name: String| vcx.debug_bounds(Box::leak(name.clone().into_boxed_str())).unwrap_or_else(|| panic!("{name} drawn"));
    let split = at("cfgbox-split".into());
    for id in &ids {
        let (name, field) = (at(format!("cfgbox-label-{id}")), at(format!("cfgbox-field-{id}")));
        assert!(field.left() - name.right() > px(11.9), "the name {name:?} too close to its field {field:?}");
        assert!(field.size.width > noshape_ui::length::field_md() - px(0.5), "the field {field:?} too narrow");
        assert!((field.right() - split.right()).abs() < px(0.5), "the field {field:?} ends elsewhere than the split button {split:?}");
        assert!(name.size.width > px(30.), "the name {name:?} squeezed away");
    }
}

/// A configuration input's one-letter name and a configured value without text open on a double click in the middle
/// of what is drawn: the name's own room, the value's whole cell.
#[gpui::test]
fn a_short_name_and_an_empty_value_open_with_a_double_click(cx: &mut TestAppContext) {
    if !in_theme("a_short_name_and_an_empty_value_open_with_a_double_click") {
        return;
    }
    let (window, view) = studio_with_variables(cx, "cfg-empty-value", &[("width", "30 mm")]);
    let (input, row) = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let id = v.studio(cx).and_then(|s| s.features.iter().find(|f| f.type_id == "assignVariable")).map(|f| f.id).expect("the variable");
            let mut input = String::new();
            v.edit_config("Configure", cx, |ps| {
                input = noshape_ops::config::add_input(ps, "List");
                noshape_ops::config::rename_input(ps, &input, "I".into());
                noshape_ops::config::configure_parameter(ps, id, "lengthValue", &input);
            });
            let row = match v.studio(cx).and_then(|s| s.configuration.inputs.first()).map(|i| &i.kind) {
                Some(noshape_model::configuration::ConfigInputKind::List { options, .. }) => options[0].id.clone(),
                _ => panic!("the list input"),
            };
            v.edit_config("Empty", cx, |ps| noshape_ops::config::set_configured_text(ps, 0, &row, String::new()));
            v.right_panel = Some(crate::part_studio::config_panel::RightPanel::Configurations);
            (input, row)
        })
    });
    draw(cx, window);
    let least = px(noshape_ui::t().size.xs.height) - px(0.01);
    for (drawn, key) in [(format!("cfgtxt-in-name-{input}"), format!("in-name-{input}")), (format!("cpv-cp-0-{row}"), format!("cp-0-{row}"))] {
        let area = VisualTestContext::from_window(window, cx).debug_bounds(drawn.clone().leak()).unwrap_or_else(|| panic!("{drawn} is drawn"));
        assert!(area.size.width >= least && area.size.height >= least, "{drawn} is {area:?}");
        double_click_at(cx, window, area.center());
        assert_eq!(view.read_with(cx, |v, _| v.ui.cfg_editing.clone()), Some(key), "a double click in the middle of {area:?}");
        view.update(cx, |v, cx| {
            v.ui.cfg_editing = None;
            cx.notify();
        });
        draw(cx, window);
    }
}

/// A right panel's name starts where the texts under it do, with and without something to list.
#[gpui::test]
fn a_right_panels_name_stands_over_its_texts(cx: &mut TestAppContext) {
    if !in_theme("a_right_panels_name_stands_over_its_texts") {
        return;
    }
    let (window, view, _, _) = block_part(cx, "new-look-panel-name");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.toggle_panel(crate::part_studio::config_panel::RightPanel::Inspection, w, cx))).unwrap();
    for tolerances in [false, true] {
        if tolerances {
            view.update(cx, |v, cx| v.edit_shop_tolerances(cx));
        }
        draw(cx, window);
        let at = |id: &'static str| VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} drawn")).left();
        assert_eq!(at("right-panel-name"), at("insp-model"), "default tolerances: {tolerances}");
    }
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.toggle_panel(crate::part_studio::config_panel::RightPanel::Appearance, w, cx))).unwrap();
    draw(cx, window);
    let mut cx = VisualTestContext::from_window(window, cx);
    let [name, tabs, row, panel] = ["right-panel-name", "ap-tabs", "ap-row:Part 1", "right-panel"].map(|id| cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} drawn")));
    assert_eq!([tabs.left(), row.left(), row.right()], [name.left() - noshape_ui::text_inset(), tabs.left(), tabs.right()], "the tabs and the rows as wide as another panel's tables, their texts under its name");
    assert_eq!(panel.right() - tabs.right(), tabs.left() - panel.left(), "as far from both sides");
    let tool = cx.debug_bounds("ap-add-face").expect("Add face appearance");
    assert!((name.center().y - tool.center().y).abs() <= px(0.5), "the name level with the tool: {name:?} {tool:?}");
    assert_eq!(tool.top() - panel.top(), panel.right() - tool.right(), "the tool in the corner");
}

/// "Folder name" and a part's "Rename" open beside the list they came from, clear of its card.
#[gpui::test]
fn a_rows_name_popup_opens_clear_of_its_panel(cx: &mut TestAppContext) {
    if !in_theme("a_rows_name_popup_opens_clear_of_its_panel") {
        return;
    }
    let (window, view, _, _) = block_part(cx, "new-look-name-popup");
    let gap = px(noshape_ui::t().shell.gap);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let last = v.studio(cx).and_then(|s| s.features.last()).map(|f| f.id).expect("the block's feature");
            v.open_folder_prompt(vec![last], w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    let mut vcx = VisualTestContext::from_window(window, cx);
    let [list, popup] = ["feature-list", "folder-prompt"].map(|id| vcx.debug_bounds(id).unwrap_or_else(|| panic!("{id} drawn")));
    let cards = vcx.filled_shapes().into_iter().map(|(b, _)| b).filter(|b| b.contains(&list.center()) && b.size.height >= list.size.height);
    let card = cards.min_by_key(|b| b.size.width).expect("the list's card");
    assert_eq!(popup.left() - card.right(), gap, "Folder name");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.toggle_panel(crate::part_studio::config_panel::RightPanel::Appearance, w, cx);
            let part = v.display.bodies.first().map(|b| b.id.clone()).expect("the block");
            v.open_folder_prompt_for(crate::part_studio::FolderTarget::Part(part), w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    let mut vcx = VisualTestContext::from_window(window, cx);
    let [panel, popup] = ["right-panel", "folder-prompt"].map(|id| vcx.debug_bounds(id).unwrap_or_else(|| panic!("{id} drawn")));
    assert_eq!(panel.left() - popup.right(), gap, "Rename");
}

/// The help mark in Print setup's corner is as far from the card's bottom as from its right side.
#[gpui::test]
fn print_setups_help_stands_in_the_cards_corner(cx: &mut TestAppContext) {
    if !in_theme("print_setups_help_stands_in_the_cards_corner") {
        return;
    }
    let (window, view, _, _) = block_part(cx, "new-look-print-setup");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_print(w, cx))).unwrap();
    draw(cx, window);
    let mut cx = VisualTestContext::from_window(window, cx);
    let [card, help] = ["print-setup", "help-Printing"].map(|id| cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} drawn")));
    assert_eq!([card.right() - help.right(), card.bottom() - help.bottom()], [px(noshape_ui::t().form.pad); 2]);
}

#[gpui::test]
fn the_tolerance_editors_two_columns_start_on_one_line(cx: &mut TestAppContext) {
    if !in_theme("the_tolerance_editors_two_columns_start_on_one_line") {
        return;
    }
    let (window, view, _, _) = block_part(cx, "new-look-tolerance-columns");
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let tab = v.edit_shop_tolerances(cx);
            v.open_tolerance_editor(tab, w, cx);
            v.add_tolerance_type(noshape_model::tolerance_rules::RuleType::Linear, w, cx);
        })
    })
    .unwrap();
    draw(cx, window);
    let at = |id: &'static str| VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} drawn")).center().y;
    assert_eq!(at("dtol-preview-name"), at("dtol-fold-0"));
}

#[gpui::test]
fn where_useds_results_start_under_the_parts_row(cx: &mut TestAppContext) {
    if !in_theme("where_useds_results_start_under_the_parts_row") {
        return;
    }
    let (window, view, _, _) = block_part(cx, "new-look-where-used");
    view.update(cx, |v, cx| {
        let part = v.display.bodies[0].id.clone();
        v.open_where_used(part, cx);
    });
    wait_until(cx, window, |cx| view.read(cx).ui.where_used.as_ref().is_some_and(|w| w.uses.is_some()));
    view.update(cx, |v, cx| {
        let used = noshape_ops::where_used::Use { document: "Fixture".into(), path: "fixture.noshape".into(), element: "Assembly 1".into(), kind: "assembly", version: "Main".into() };
        v.ui.where_used.as_mut().unwrap().uses = Some(vec![used]);
        cx.notify();
    });
    draw(cx, window);
    let at = |id: &'static str| VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} drawn")).left();
    assert_eq!(at("wu-results-name"), at("wu-part"));
    assert_eq!(at("wu-version-words") - at("wu-version"), px(noshape_ui::t().select.left + 1.), "the version starts as other fields' values do");
}

#[gpui::test]
fn the_assembly_context_stands_in_its_field_as_other_values_do(cx: &mut TestAppContext) {
    if !in_theme("the_assembly_context_stands_in_its_field_as_other_values_do") {
        return;
    }
    let (window, view, _, _) = block_part(cx, "new-look-context-field");
    view.update(cx, |v, cx| {
        let assembly = v.tab;
        v.edit_config("Add context", cx, |ps| {
            ps.contexts.push(noshape_model::in_context::AssemblyContext {
                id: 1,
                name: "Context 1".into(),
                assembly,
                primary: vec![],
                primary_body: None,
                bodies: vec![],
                revision: 0,
                hidden: vec![],
                state: 0,
                origin: None,
            });
            ps.active_context = Some(1);
        });
    });
    draw(cx, window);
    view.update(cx, |v, cx| {
        v.list_cache.borrow_mut().contexts = Some(std::rc::Rc::new(vec![1]));
        cx.notify();
    });
    draw(cx, window);
    let at = |id: &'static str| VisualTestContext::from_window(window, cx).debug_bounds(id).unwrap_or_else(|| panic!("{id} drawn")).left();
    assert_eq!(at("ctx-select-words") - at("ctx-select"), px(noshape_ui::t().select.left + 1.));
}

/// The configuration and variable tables are wider than a narrow panel: as far from its right side as from its left, there
/// their columns scroll sideways.
#[gpui::test]
fn a_wide_table_keeps_its_room_on_both_sides_of_its_panel(cx: &mut TestAppContext) {
    use crate::part_studio::config_panel::RightPanel;
    if !in_theme("a_wide_table_keeps_its_room_on_both_sides_of_its_panel") {
        return;
    }
    let names: Vec<String> = (0..20).map(|n| format!("width_{n}")).collect();
    let (window, view) = studio_with_variables(cx, "wide-tables", &names.iter().map(|n| (n.as_str(), "30 mm")).collect::<Vec<_>>());
    let list = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let ids: Vec<_> = v.studio(cx).unwrap().features.iter().filter(|f| f.type_id == "assignVariable").map(|f| f.id).take(3).collect();
            let mut list = String::new();
            v.edit_config("Configure", cx, |ps| {
                list = noshape_ops::config::add_input(ps, "List");
                for n in 0..12 {
                    noshape_ops::config::add_option(ps, &list, format!("Option {n}"));
                }
                for id in ids {
                    assert!(noshape_ops::config::configure_parameter(ps, id, "lengthValue", &list));
                }
            });
            list
        })
    });
    let configured: &'static str = format!("cfg-table-{list}").leak();
    let mut cx = VisualTestContext::from_window(window, cx);
    crate::ui::set_right_panel_w(crate::ui::RIGHT_PANEL_MIN);
    let form = &noshape_ui::t().form;
    for (panel, table, names) in [(RightPanel::Configurations, configured, &[][..]), (RightPanel::Variables, "pvar-grid", &["Variable table"][..])] {
        cx.simulate_resize(size(px(1200.), px(800.)));
        cx.update(|_, cx| {
            view.update(cx, |v, cx| {
                v.right_panel = Some(panel);
                cx.notify();
            })
        });
        draw(&mut cx, window);
        noshape_ui_test_support::WideTable { panel: "right-panel", table, row: table, names, room: form.pad, text: form.pad + form.text_inset }.check(&mut cx, table);
    }
}

/// Edit appearance with only the transparency changed: the document keeps the part's own colour whatever the look
/// shows the part in, and the part goes on showing as it did; a colour the user picks is stored and shown as picked.
#[gpui::test]
fn a_transparency_alone_leaves_the_parts_own_colour(cx: &mut TestAppContext) {
    use crate::part_studio::appearance::{EditTarget, lin_to_srgb, srgb_to_lin};
    use noshape_model::configured_properties as cp;
    use noshape_ops::appearance::{AppearanceChange, AppearanceEditTarget, ShownColors, apply_appearance, face_colors};
    use noshape_scene::view_look::{new_look, part_color};
    // Classic too, in this run.
    in_theme("a_transparency_alone_leaves_the_parts_own_colour");
    let bytes = |c: [f32; 4]| [c[0], c[1], c[2]].map(lin_to_srgb);
    let (window, view, top, _) = block_part(cx, "new-look-own-colour");
    let (part, name, own) = cx.update(|cx| {
        let b = &view.read(cx).display.bodies[0];
        (b.id.clone(), b.name.clone(), b.color)
    });
    assert_eq!(own, noshape_model::regen::PART_COLORS[0]);
    let shown = bytes(part_color(own));
    assert_eq!(shown != bytes(own), new_look(), "the new look shows the part in the theme's colour");
    // Opens the editor, which shows the part's colour, sets A and a colour, and accepts.
    let edit = |cx: &mut TestAppContext, target: EditTarget, alpha: f32, pick: Option<[u8; 3]>| {
        cx.update_window(window, |_, w, cx| {
            view.update(cx, |v, cx| {
                v.edit_appearance(target.clone(), w, cx);
                assert_eq!(v.ui.appearance_edit.as_ref().unwrap().rgb, shown, "{target:?}: the editor's colour");
                v.set_edit_alpha(alpha, w, cx);
                if let Some(rgb) = pick {
                    v.set_edit_color(rgb, w, cx);
                }
                v.accept_appearance(cx);
            })
        })
        .unwrap();
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    };
    let with = |alpha: f32| [own[0], own[1], own[2], alpha];

    // A face.
    edit(cx, EditTarget::Faces(vec![top.clone()], None), 0.25, None);
    cx.update(|cx| {
        let v = view.read(cx);
        let ps = v.studio(cx).unwrap();
        assert_eq!(ps.appearances.iter().map(|a| a.color).collect::<Vec<_>>(), [with(0.25)], "the face's in the document");
        let colors = face_colors(&v.display.bodies[0], &ps.appearances, &ps.features.iter().map(|f| f.id).collect()).expect("the face's colour");
        let drawn: std::collections::HashSet<_> = colors.iter().filter(|c| c[3] > 0).map(|c| [c[0], c[1], c[2]]).collect();
        assert_eq!(drawn, [shown].into(), "the face as drawn");
    });

    // The part's cell in its configured properties, whose text has whole bytes.
    let cell = |cx: &mut TestAppContext| cx.update(|cx| cp::table(view.read(cx).studio(cx).unwrap(), &part).unwrap().rows[0].values.get("Appearance").cloned());
    view.update(cx, |v, cx| {
        let active = v.config_values.clone();
        v.edit_config("Add configured property", cx, |ps| cp::configure_property(ps, &part, "Appearance", &active, &name));
        v.config_dirty(cx);
    });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    edit(cx, EditTarget::ConfiguredCell(part.clone(), 0), 0.5, None);
    assert_eq!(cell(cx), Some(cp::color_text(bytes(own), 0.5)), "the cell");
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies[0].color[3] < 1.);
    cx.update(|cx| assert_eq!(bytes(part_color(view.read(cx).display.bodies[0].color)), shown, "the configured part as drawn"));
    // Opened again, it shows the same.
    edit(cx, EditTarget::ConfiguredCell(part.clone(), 0), 0.75, None);
    assert_eq!(cell(cx), Some(cp::color_text(bytes(own), 0.75)), "the cell again");
    view.update(cx, |v, cx| {
        v.edit_config("Remove configured property", cx, |ps| ps.property_tables.clear());
        v.config_dirty(cx);
    });
    wait_until(cx, window, |cx| !view.read(cx).ui_busy() && view.read(cx).display.bodies[0].color == own);

    // The part, twice, and through the agent API.
    let stored = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).studio(cx).unwrap().part_properties[&part].appearance.unwrap().color);
    for alpha in [0.5, 0.25] {
        edit(cx, EditTarget::Parts(vec![part.clone()]), alpha, None);
        assert_eq!(stored(cx), with(alpha), "the part's in the document");
        cx.update(|cx| assert_eq!(bytes(part_color(view.read(cx).display.bodies[0].color)), shown, "the part as drawn"));
    }
    cx.update(|cx| {
        let v = view.read(cx);
        let mut ps = v.studio(cx).unwrap().clone();
        ps.appearances.clear();
        let bodies = v.display.bodies.clone();
        let change = AppearanceChange { transparency: Some(0.5), ..Default::default() };
        let colors = ShownColors::new(&ps, &bodies);
        apply_appearance(&mut ps, &AppearanceEditTarget::Faces(vec![top.clone()], None), &change, &colors, &[]);
        assert_eq!(ps.appearances.iter().map(|a| a.color).collect::<Vec<_>>(), [with(0.5)], "the face's from part_set_appearance");
    });

    // Another colour, then the part's own picked by hand: that one, not the theme's.
    let picked = bytes(own);
    edit(cx, EditTarget::Parts(vec![part.clone()]), 1.0, Some([255, 0, 0]));
    assert_eq!(stored(cx), [1., 0., 0., 1.]);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            v.edit_appearance(EditTarget::Parts(vec![part.clone()]), w, cx);
            v.set_edit_color(picked, w, cx);
            v.accept_appearance(cx);
        })
    })
    .unwrap();
    let [r, g, b] = picked.map(srgb_to_lin);
    assert_eq!(stored(cx), [r, g, b, 1.]);
    assert_eq!(bytes(part_color(stored(cx))), picked, "the picked colour as shown");
}

/// In a panel too narrow for its table the selected cell comes into view as in live, and Name stays at the left (live
/// hm1231-ps-narrowvar, hm1231-ps-narrowcfg).
#[gpui::test]
fn a_narrow_tables_selected_cell_comes_into_view_beside_its_name(cx: &mut TestAppContext) {
    use crate::part_studio::config_panel::RightPanel;
    const TEST: &str = "a_narrow_tables_selected_cell_comes_into_view_beside_its_name";
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), TEST, crate::theme::set_dark) {
        return;
    }
    let (window, view) = studio_with_variables(cx, "narrow-tables", &[("width", "30 mm"), ("depth", "20 mm"), ("radius", "5 mm")]);
    let (row, variables) = cx.update(|cx| {
        view.update(cx, |v, cx| {
            let ids: Vec<_> = v.studio(cx).unwrap().features.iter().filter(|f| f.type_id == "assignVariable").map(|f| f.id).collect();
            let mut row = String::new();
            v.edit_config("Configure", cx, |ps| {
                let list = noshape_ops::config::add_input(ps, "List");
                for id in &ids[..2] {
                    assert!(noshape_ops::config::configure_parameter(ps, *id, "lengthValue", &list));
                }
                let noshape_model::configuration::ConfigInputKind::List { options, .. } = &ps.configuration.inputs[0].kind else { panic!("a list") };
                row = format!("{list}-{}", options[0].id);
            });
            (row, ids)
        })
    });
    let option = row.rsplit_once('-').unwrap().1.to_string();
    let mut cx = VisualTestContext::from_window(window, cx);
    crate::ui::set_right_panel_w(crate::ui::RIGHT_PANEL_MIN);
    cx.simulate_resize(size(px(1200.), px(800.)));
    let show = |cx: &mut VisualTestContext, panel: RightPanel| {
        cx.update(|_, cx| {
            view.update(cx, |v, cx| {
                v.right_panel = Some(panel);
                cx.notify();
            })
        });
        draw(cx, window);
    };
    let at = |cx: &mut VisualTestContext, id: &str| cx.debug_bounds(id.to_string().leak()).unwrap_or_else(|| panic!("{id} drawn"));
    let press = |cx: &mut VisualTestContext, at: Point<Pixels>| {
        cx.simulate_click(at, Modifiers::default());
        draw(cx, window);
    };
    let near = |a: Pixels, b: Pixels| (a - b).abs() <= px(1.);

    show(&mut cx, RightPanel::Variables);
    let var = |column: &str| format!("pvar-cell:pvar-{column}-{}", variables[1]);
    let (name, kind) = (at(&mut cx, &var("name")), at(&mut cx, &var("kind")));
    let table = at(&mut cx, "wide-table");
    assert!(kind.right() > table.right() && kind.left() < table.right(), "the panel cuts Variable type: {kind:?} in {table:?}");
    for column in ["kind", "value", "desc"] {
        cx.update(|_, cx| {
            view.update(cx, |v, cx| {
                v.ui.pvar_cell = Some((format!("pvar-{column}-{}", variables[1]), false));
                cx.notify();
            })
        });
        draw(&mut cx, window);
        let cell = at(&mut cx, &var(column));
        assert!(cell.left() < table.right() && cell.right() > name.right(), "{column} in view: {cell:?} in {table:?}");
        assert_eq!(at(&mut cx, &var("name")), name, "Name stays in place");
        if column == "kind" {
            assert_eq!(cell, kind, "a cell partly in view moves nothing");
        }
        if column == "value" {
            assert!(near(cell.center().x, table.center().x), "Value in the middle: {cell:?} in {table:?}");
        }
    }
    // Where a column lies under Name the press is Name's, and so is the row's menu.
    let under = point(name.right() - px(20.), name.center().y);
    press(&mut cx, under);
    assert_eq!(cx.read(|cx| view.read(cx).ui.pvar_cell.as_ref().map(|c| c.0.clone())), Some(format!("pvar-name-{}", variables[1])));
    cx.simulate_mouse_down(under, MouseButton::Right, Modifiers::default());
    draw(&mut cx, window);
    assert!(cx.update(|_, cx| crate::os_menu::is_open(cx)), "Name's row menu");
    cx.simulate_keystrokes("escape");

    show(&mut cx, RightPanel::Configurations);
    let (name, table) = (at(&mut cx, &format!("cfgname opt-{row}")), at(&mut cx, "wide-table"));
    let cells = ["0", "1"].map(|c| format!("cpv-cp-{c}-{option}"));
    let first = at(&mut cx, &cells[0]);
    assert!(first.right() > table.right(), "the panel cuts the first value: {first:?} in {table:?}");
    let press_in = |cx: &mut VisualTestContext, id: &str| {
        let cell = at(cx, id);
        press(cx, point(cell.left() + px(12.), cell.center().y));
        at(cx, id)
    };
    for id in &cells {
        let cell = if at(&mut cx, id).left() + px(12.) < table.right() {
            press_in(&mut cx, id)
        } else {
            cx.update(|window, cx| {
                view.update(cx, |v, cx| {
                    let f = cx.focus_handle();
                    window.focus(&f, cx);
                    v.ui.cfg_framed = Some((id.trim_start_matches("cpv-").to_string(), f));
                    cx.notify();
                })
            });
            draw(&mut cx, window);
            at(&mut cx, id)
        };
        // The panel is narrower than both cells: the value's end shows, its start is under Name (live: Depth at 52).
        assert!(cell.right() <= table.right() + px(1.) && cell.right() > table.right() - px(12.), "{id} up to the table's end: {cell:?} in {table:?}");
        assert_eq!(at(&mut cx, &format!("cfgname opt-{row}")), name, "Name stays in place");
    }
    press_in(&mut cx, &format!("cfgname opt-{row}"));
    assert_eq!(at(&mut cx, &cells[0]), first, "on Name the table is back at its start");
}

/// Drags the handle `id` by `by` in steps and lets go.
fn drag_handle(cx: &mut TestAppContext, window: AnyWindowHandle, id: &'static str, by: gpui_kit::Point<gpui_kit::Pixels>) {
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let from = vcx.debug_bounds(id).unwrap_or_else(|| panic!("no {id}")).center();
    vcx.simulate_mouse_down(from, gpui_kit::MouseButton::Left, Modifiers::default());
    for k in 1..=10 {
        vcx.simulate_mouse_move(from + by * (k as f32 / 10.), Some(gpui_kit::MouseButton::Left), Modifiers::default());
    }
    vcx.simulate_mouse_up(from + by, gpui_kit::MouseButton::Left, Modifiers::default());
    draw(cx, window);
}

/// A card dragged by its handle follows it, stays whole in the window, and opens at its own place again.
pub(super) fn follows_its_handle(cx: &mut TestAppContext, window: AnyWindowHandle, card: &'static str, handle: &'static str, reopen: impl Fn(&mut TestAppContext)) {
    let at = |cx: &mut TestAppContext| VisualTestContext::from_window(window, cx).debug_bounds(card).unwrap_or_else(|| panic!("no {card}"));
    let placed = at(cx);
    let by = point(px(60.), px(40.));
    drag_handle(cx, window, handle, by);
    let moved = at(cx);
    let off = moved.origin - placed.origin - by;
    assert!(off.x.abs() < px(0.51) && off.y.abs() < px(0.51) && moved.size == placed.size, "{card} moved with its handle: {placed:?} to {moved:?}");
    let view = cx.update_window(window, |_, w, _| w.viewport_size()).unwrap();
    for (far, corner) in [(point(px(3000.), px(3000.)), "right bottom"), (point(px(-3000.), px(-3000.)), "left top")] {
        drag_handle(cx, window, handle, far);
        let b = at(cx);
        assert!(b.left() >= px(0.) && b.top() >= px(0.) && b.right() <= view.width && b.bottom() <= view.height, "{card} dragged far to the {corner} stays in the window: {b:?} in {view:?}");
        assert_eq!(b.size, placed.size);
        assert_ne!(b.origin, moved.origin);
    }
    reopen(cx);
    draw(cx, window);
    assert_eq!(at(cx), placed, "{card} opens at its own place");
}

#[gpui::test]
fn section_views_plane_popup_is_moved_by_its_handle(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "section_views_plane_popup_is_moved_by_its_handle", crate::theme::set_dark) {
        return;
    }
    use crate::section_dialog::Action;
    let (window, view, _, _) = block_part(cx, "section-popup-handle");
    let act = |cx: &mut TestAppContext, a: Action| cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.on_section_action(a, w, cx))).unwrap();
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_section_dialog(w, cx))).unwrap();
    act(cx, Action::PlaneButton);
    draw(cx, window);
    follows_its_handle(cx, window, "sec-plane-popup", "sec-pop-handle", |cx| {
        act(cx, Action::PopupCancel);
        act(cx, Action::PlaneButton);
    });
}
