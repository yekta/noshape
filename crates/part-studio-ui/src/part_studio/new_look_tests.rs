//! What only Noshape's own look has. The look is the process's (`NOSHAPE_THEME`), so each theme has a run of its own.

use super::feel::gpu_pointer;
use super::hover_matrix::{Matrix, matrix_studio};
use super::*;
use noshape_theme::Color;

/// Whether this is a theme's own run; else it starts `test` in one for each new theme.
fn in_theme(test: &str) -> bool {
    noshape_ui_test_support::run_in_each_theme(module_path!(), test, crate::theme::set_dark).is_none()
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
fn the_tool_search_keeps_the_cards_margin(cx: &mut TestAppContext) {
    if !in_theme("the_tool_search_keeps_the_cards_margin") {
        return;
    }
    let (window, view) = part_studio(cx, "new-look-tool-search");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.toggle_palette(w, cx))).unwrap();
    draw(cx, window);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_input("fil");
    draw(cx, window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    let (popup, info) = (vcx.debug_bounds("tool-search").expect("the popup"), vcx.debug_bounds("tool-search-info").expect("what the first tool does"));
    let width = cx.update_window(window, |_, w, _| w.viewport_size().width).unwrap();
    assert_eq!(width - popup.right(), px(noshape_ui::pane_margin()), "from the window's edge");
    assert_eq!(popup.right() - info.right(), px(noshape_ui::t().form.pad), "the text inside the popup");
}

/// GPUI stops the app when a button is given a second hover style.
#[gpui::test]
fn section_view_and_flatten_open(cx: &mut TestAppContext) {
    if !in_theme("section_view_and_flatten_open") {
        return;
    }
    let (window, view) = part_studio(cx, "new-look-section-flatten");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_section_dialog(w, cx))).unwrap();
    draw(cx, window);
    assert!(view.read_with(cx, |v, _| v.section_dialog_state().is_some()), "Section view is open");
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.open_flatten(w, cx))).unwrap();
    draw(cx, window);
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
