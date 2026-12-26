//! Selection gestures in a sketch (live psui/sel-gestures-1122, the sketch column: rectangle -50..-20 × -40..-10 and a
//! circle on Top, iso): a window over the rectangle's right part takes only the line wholly inside; a box adds to a
//! selected circle (window: + 4 lines, crossing: + the 3 lines it touches) and a Ctrl window takes them out again; ` over
//! a line lists the line first, then what lies behind it.

use super::feel::{Pointer, gpu_pointer};
use super::*;

type Line = (u32, DVec2, DVec2);

/// The open sketch's lines (id, both ends on screen) and its circle (id, a point on it on screen).
fn shapes(cx: &mut TestAppContext, view: &Entity<PartStudioView>) -> (Vec<Line>, Option<(u32, DVec2)>) {
    cx.update(|cx| {
        let v = view.read(cx);
        let ed = v.sketch.as_ref().expect("sketch mode");
        let data = v.sketch_data(cx).expect("sketch data");
        let vp = v.viewport.read(cx);
        let mut lines = Vec::new();
        let mut circle = None;
        for e in data.sketch.entities() {
            match data.sketch.curve(e.id) {
                Some(noshape_sketch::Curve2::Line { a, b }) => lines.extend(vp.project(ed.frame.to_world(a)).zip(vp.project(ed.frame.to_world(b))).map(|(a, b)| (e.id.0, a, b))),
                Some(noshape_sketch::Curve2::Circle { center, radius }) => circle = vp.project(ed.frame.to_world(center - DVec2::new(radius, 0.0))).map(|p| (e.id.0, p)),
                _ => {}
            }
        }
        (lines, circle)
    })
}

fn drag(cx: &mut TestAppContext, window: AnyWindowHandle, view: &Entity<PartStudioView>, pointer: &Pointer, from: DVec2, to: DVec2, keys: Modifiers) {
    pointer.move_to(cx, view, from);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_mouse_down(pointer.window_point(cx, from), gpui_kit::MouseButton::Left, keys);
    draw(cx, window);
    for i in 1..=12 {
        let at = from + (to - from) * (i as f64 / 12.0);
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        vcx.simulate_mouse_move(pointer.window_point(cx, at), Some(gpui_kit::MouseButton::Left), keys);
        pointer.frames(cx, view);
    }
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.simulate_mouse_up(pointer.window_point(cx, to), gpui_kit::MouseButton::Left, keys);
    draw(cx, window);
}

fn selected(cx: &mut TestAppContext, view: &Entity<PartStudioView>) -> Vec<u32> {
    let mut ids: Vec<u32> = cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().selection.iter().map(|e| e.0).collect());
    ids.sort();
    ids
}

fn select_only(cx: &mut TestAppContext, view: &Entity<PartStudioView>, ids: &[u32]) {
    view.update(cx, |v, _| {
        if let Some(ed) = &mut v.sketch {
            ed.selection = ids.iter().map(|i| noshape_sketch::EntityId(*i)).collect();
        }
    });
}

/// A rectangle and, left of it, a circle; the Select tool.
fn rectangle_and_circle(cx: &mut TestAppContext, name: &str) -> (AnyWindowHandle, Entity<PartStudioView>) {
    let (window, view) = sketch_with(cx, name, Tool::CornerRect);
    click(cx, window, &view, (500., 300.));
    click(cx, window, &view, (650., 400.));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Circle, w, cx))).unwrap();
    // (Off the Origin's level: no inferred Origin point.)
    click(cx, window, &view, (330., 215.));
    click(cx, window, &view, (360., 215.));
    cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.activate_tool(Tool::Select, w, cx))).unwrap();
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    (window, view)
}

#[gpui::test]
fn sketch_boxes_take_whats_inside_and_add_to_the_selection_as_live(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = rectangle_and_circle(cx, "sketch-gesture-boxes");
    let (lines, circle) = shapes(cx, &view);
    assert_eq!(lines.len(), 4, "the rectangle's four lines");
    let (circle, _) = circle.expect("the circle");
    let ends: Vec<DVec2> = lines.iter().flat_map(|(_, a, b)| [*a, *b]).collect();
    let lo = ends.iter().fold(DVec2::splat(f64::MAX), |m, p| m.min(*p));
    let hi = ends.iter().fold(DVec2::splat(f64::MIN), |m, p| m.max(*p));
    let left_end = |l: &(u32, DVec2, DVec2)| l.1.x.min(l.2.x);
    let right_end = |l: &(u32, DVec2, DVec2)| l.1.x.max(l.2.x);
    // The line starting furthest right: a window from just left of it holds only that one.
    let (right, window_x) = lines.iter().map(|l| (l.0, left_end(l) - 5.0)).max_by(|x, y| x.1.total_cmp(&y.1)).unwrap();
    assert!(lines.iter().filter(|l| l.0 != right).all(|l| left_end(l) < window_x - 10.0), "the other lines start left of the window");
    // The line ending furthest left: a crossing from just right of it touches the other three.
    let (left, crossing_x) = lines.iter().map(|l| (l.0, right_end(l) + 5.0)).min_by(|x, y| x.1.total_cmp(&y.1)).unwrap();
    let with = |mut ids: Vec<u32>, more: &[u32]| {
        ids.extend(more);
        ids.sort();
        ids
    };
    let all: Vec<u32> = lines.iter().map(|l| l.0).collect();
    let pointer = Pointer::new(cx, window, &view);
    let mut wrong = Vec::new();
    let mut row = |what: &str, got: Vec<u32>, want: Vec<u32>| {
        if got != want {
            wrong.push(format!("{what}: {got:?}, want {want:?}"));
        }
    };
    let (top, bottom) = (lo.y - 25.0, hi.y + 25.0);
    select_only(cx, &view, &[]);
    drag(cx, window, &view, &pointer, DVec2::new(window_x, top), DVec2::new(hi.x + 25.0, bottom), Modifiers::default());
    row("window over the right part", selected(cx, &view), vec![right]);
    select_only(cx, &view, &[circle]);
    drag(cx, window, &view, &pointer, lo - DVec2::splat(25.0), hi + DVec2::splat(25.0), Modifiers::default());
    row("window round it, the circle selected", selected(cx, &view), with(all.clone(), &[circle]));
    let ctrl = Modifiers { control: true, ..Default::default() };
    drag(cx, window, &view, &pointer, lo - DVec2::splat(25.0), DVec2::new(hi.x + 25.0, bottom), ctrl);
    row("Ctrl window round the rectangle, all selected", selected(cx, &view), vec![circle]);
    select_only(cx, &view, &[circle]);
    drag(cx, window, &view, &pointer, DVec2::new(hi.x + 25.0, top), DVec2::new(crossing_x, bottom), Modifiers::default());
    row("crossing over the right part, the circle selected", selected(cx, &view), with(all.iter().copied().filter(|i| *i != left).collect(), &[circle]));
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Live (16-backtick): ` over a rectangle's line in a sketch lists "Edge of Sketch 3" first, then what lies behind it
/// along the ray ("Right plane", "Face of Sketch 3" twice, "Front plane").
#[gpui::test]
fn backtick_over_a_sketch_line_lists_the_line_first(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = rectangle_and_circle(cx, "sketch-gesture-backtick");
    let (lines, _) = shapes(cx, &view);
    let l = lines.iter().max_by(|x, y| (x.1.x + x.2.x).total_cmp(&(y.1.x + y.2.x))).unwrap();
    let pointer = Pointer::new(cx, window, &view);
    let at = (l.1 + l.2) * 0.5;
    pointer.move_to(cx, &view, at);
    cx.update_window(window, |_, w, cx| {
        view.update(cx, |v, cx| {
            let vp = v.viewport.clone();
            v.on_viewport_event(&vp, &ViewportEvent::PointerMove { position: at, modifiers: Modifiers::default() }, w, cx);
        });
    })
    .unwrap();
    draw(cx, window);
    keys(cx, window, &["`"]);
    let open = cx.update(|cx| view.read(cx).ui.select_other.is_some());
    let rows: Vec<String> = cx.update(|cx| {
        let v = view.read(cx);
        let label = v.labeler(cx);
        v.ui.select_other.as_ref().map(|s| s.hits.iter().map(|r| label(r)).collect()).unwrap_or_default()
    });
    assert_eq!(rows.first().map(String::as_str), Some("Edge of Sketch 1"), "the line first (panel open {open}): {rows:?}");
    assert!(rows.iter().any(|r| r == "Face of Sketch 1"), "the rectangle's region behind it: {rows:?}");
}

/// Live (sk-16): a rectangle's line clicked, then ` with the pointer still on it: the Select other panel by the pointer,
/// the line first.
#[gpui::test]
fn backtick_on_a_clicked_sketch_line_opens_select_other_by_the_pointer(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = rectangle_and_circle(cx, "sketch-gesture-backtick-clicked");
    let (lines, _) = shapes(cx, &view);
    let l = lines.iter().max_by(|x, y| (x.1.x + x.2.x).total_cmp(&(y.1.x + y.2.x))).unwrap();
    let pointer = Pointer::new(cx, window, &view);
    let at = (l.1 + l.2) * 0.5;
    pointer.move_to(cx, &view, at);
    pointer.click(cx, &view, at);
    assert_eq!(selected(cx, &view), vec![l.0], "the line clicked");
    keys(cx, window, &["`"]);
    let (anchor, rows) = cx.update(|cx| {
        let v = view.read(cx);
        let label = v.labeler(cx);
        (v.ui.select_other.as_ref().map(|s| s.at), v.ui.select_other.as_ref().map(|s| s.hits.iter().map(|r| label(r)).collect::<Vec<String>>()).unwrap_or_default())
    });
    let anchor = anchor.expect("Select other open");
    assert!(anchor.distance(at) < 3.0, "by the pointer {at:?}: {anchor:?}");
    assert_eq!(rows.first().map(String::as_str), Some("Edge of Sketch 1"), "the line first: {rows:?}");
}

/// Live longpress-1122 (qa FEEL-SK-LONGPRESS-SELECTS): in a sketch as in the Part Studio, a release selects the line
/// only when the press was held under ~0.5 s; with the planes hidden a longer one selects too (live2 hm1225-longclick).
#[gpui::test]
fn a_long_press_on_a_sketch_line_selects_nothing(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = rectangle_and_circle(cx, "sketch-gesture-long-press");
    let (lines, _) = shapes(cx, &view);
    let (line, a, b) = lines[0];
    let at = (a + b) * 0.5;
    let pointer = Pointer::new(cx, window, &view);
    let clock = std::rc::Rc::new(std::cell::Cell::new(cx.update(|cx| pointer.vp.read(cx).now())));
    let c = clock.clone();
    cx.update(|cx| pointer.vp.update(cx, |vp, _| vp.set_clock(move || c.get())));
    let hold = |cx: &mut TestAppContext, ms: u64| {
        select_only(cx, &view, &[]);
        pointer.move_to(cx, &view, at);
        let win = pointer.window_point(cx, at);
        let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
        vcx.simulate_mouse_down(win, gpui_kit::MouseButton::Left, Modifiers::default());
        clock.set(clock.get() + std::time::Duration::from_millis(ms));
        vcx.simulate_mouse_up(win, gpui_kit::MouseButton::Left, Modifiers::default());
        pointer.settle(cx, &view);
        selected(cx, &view)
    };
    assert_eq!(hold(cx, 460), vec![line], "held 460 ms: selected");
    assert_eq!(hold(cx, 600), Vec::<u32>::new(), "held 600 ms: nothing");
    assert_eq!(hold(cx, 4000), Vec::<u32>::new(), "held 4 s: nothing");
    cx.update(|cx| view.update(cx, |v, cx| v.hide_planes(None, cx)));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    assert_eq!(hold(cx, 600), vec![line], "held 600 ms, the planes hidden: selected");
}

/// Live2 hm1225-boxhold2: a selection box whose pointer was still within 10 px of the press after half a second takes the
/// next click on empty space, the second clears; drawn quickly from the press the first clears.
#[gpui::test]
fn a_box_begun_as_a_long_press_takes_the_next_click(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = rectangle_and_circle(cx, "sketch-gesture-box-hold");
    let (lines, _) = shapes(cx, &view);
    let (line, a, b) = lines[0];
    let (lo, hi) = (a.min(b) - DVec2::splat(12.0), a.max(b) + DVec2::splat(12.0));
    let pointer = Pointer::new(cx, window, &view);
    let clock = std::rc::Rc::new(std::cell::Cell::new(cx.update(|cx| pointer.vp.read(cx).now())));
    let c = clock.clone();
    cx.update(|cx| pointer.vp.update(cx, |vp, _| vp.set_clock(move || c.get())));
    let later = |ms: u64| clock.set(clock.get() + std::time::Duration::from_millis(ms));
    for (gone, long) in [(8.0, true), (16.0, false)] {
        select_only(cx, &view, &[]);
        pointer.move_to(cx, &view, lo);
        let down = pointer.window_point(cx, lo);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_down(down, gpui_kit::MouseButton::Left, Modifiers::default());
        for (ms, to) in [(200, lo + DVec2::splat(gone * 0.5)), (250, lo + DVec2::splat(gone)), (300, (lo + hi) * 0.5), (100, hi)] {
            later(ms);
            let to = pointer.window_point(cx, to);
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(to, Some(gpui_kit::MouseButton::Left), Modifiers::default());
            pointer.frames(cx, &view);
        }
        let up = pointer.window_point(cx, hi);
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_up(up, gpui_kit::MouseButton::Left, Modifiers::default());
        pointer.settle(cx, &view);
        assert!(selected(cx, &view).contains(&line), "the box takes the line ({gone} px)");
        later(1000);
        let size = cx.update(|cx| pointer.vp.read(cx).size());
        let mut lit = Vec::new();
        // (The Sketch dialog lies over the left.)
        let empty = (0..80).map(|k| DVec2::new(0.5 + (k % 10) as f64 * 0.045, 0.15 + (k / 10) as f64 * 0.1) * size).find(|p| {
            pointer.move_to(cx, &view, *p);
            let hover = cx.update(|cx| view.read(cx).hover.clone());
            lit.extend(hover.clone().map(|h| (p.round(), h)));
            hover.is_none()
        });
        let empty = empty.unwrap_or_else(|| panic!("nowhere empty: {lit:?}"));
        pointer.click(cx, &view, empty);
        assert_eq!(selected(cx, &view).contains(&line), long, "kept by the first empty click, {gone} px after 450 ms");
        later(1000);
        pointer.click(cx, &view, empty);
        let picked = cx.update(|cx| view.read(cx).sketch.as_ref().map(|ed| (ed.model_selection.clone(), ed.selected_regions.len())));
        assert_eq!(selected(cx, &view), Vec::<u32>::new(), "the next click clears ({gone} px; at {empty}, also picked {picked:?})");
    }
}

/// Live2 hm1219-hovcomb354-a S4: a line's end pressed and moved 6 px 28 ms later, then held still, drags nothing (live's
/// drag starts past 50 ms); the next move drags it. Let go back where it was, nothing lights till the pointer moves.
#[gpui::test]
fn a_move_in_a_presss_first_50_ms_drags_nothing_and_a_drop_lights_nothing(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = rectangle_and_circle(cx, "sketch-gesture-drag-start");
    let (lines, _) = shapes(cx, &view);
    let (_, a, _) = lines[0];
    let pointer = Pointer::new(cx, window, &view);
    let clock = std::rc::Rc::new(std::cell::Cell::new(cx.update(|cx| pointer.vp.read(cx).now())));
    let c = clock.clone();
    cx.update(|cx| pointer.vp.update(cx, |vp, _| vp.set_clock(move || c.get())));
    let later = |ms: u64| clock.set(clock.get() + std::time::Duration::from_millis(ms));
    let dragging = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch.as_ref().is_some_and(|ed| ed.geometry_dragging()));
    let hovered = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch.as_ref().and_then(|ed| ed.hover));
    pointer.move_to(cx, &view, a);
    let win = pointer.window_point(cx, a);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_down(win, gpui_kit::MouseButton::Left, Modifiers::default());
    later(28);
    let to = pointer.window_point(cx, a + DVec2::new(0.0, 6.0));
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(to, Some(gpui_kit::MouseButton::Left), Modifiers::default());
    pointer.frames(cx, &view);
    later(800);
    pointer.frames(cx, &view);
    assert!(!dragging(cx), "6 px 28 ms after the press, then still: no drag");
    let to = pointer.window_point(cx, a + DVec2::new(0.0, 20.0));
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(to, Some(gpui_kit::MouseButton::Left), Modifiers::default());
    pointer.frames(cx, &view);
    assert!(dragging(cx), "a move after 50 ms drags");
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(win, Some(gpui_kit::MouseButton::Left), Modifiers::default());
    pointer.frames(cx, &view);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_up(win, gpui_kit::MouseButton::Left, Modifiers::default());
    pointer.settle(cx, &view);
    assert_eq!(hovered(cx), None, "let go: nothing lit under the pointer");
    let to = pointer.window_point(cx, a + DVec2::new(1.0, 0.0));
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(to, None, Modifiers::default());
    pointer.settle(cx, &view);
    assert!(hovered(cx).is_some(), "lit again once it moves");
}

/// Live2 hoverundo, the pointer still between the keys: a restored line stays dark after undo and redo until the pointer
/// moves, a lit one and a dragged end stay lit; l keeps a lit line, the Esc that leaves the tool unlights it, one with no
/// tool on doesn't.
#[gpui::test]
fn keys_that_change_the_sketch_light_nothing_under_the_still_pointer(cx: &mut TestAppContext) {
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let (window, view) = sketch_with(cx, "hover-after-keys", Tool::Line);
    for at in [(400., 300.), (500., 303.)] {
        click(cx, window, &view, at);
    }
    keys(cx, window, &["escape", "l"]);
    for at in [(400., 200.), (500., 203.)] {
        click(cx, window, &view, at);
    }
    keys(cx, window, &["escape", "escape"]);
    let pointer = Pointer::new(cx, window, &view);
    let lit = |cx: &mut TestAppContext| cx.update(|cx| view.read(cx).sketch.as_ref().unwrap().hover);
    let step = |cx: &mut TestAppContext, redo: bool| {
        cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.draft_undo(redo, w, cx))).unwrap();
        pointer.settle(cx, &view);
        lit(cx).is_some()
    };
    let key = |cx: &mut TestAppContext, k: &str| {
        keys(cx, window, &[k]);
        pointer.settle(cx, &view);
        lit(cx).is_some()
    };
    let (first, second) = (DVec2::new(430., 301.), DVec2::new(430., 201.));

    pointer.move_to(cx, &view, first);
    assert!(lit(cx).is_some(), "the first line hovered");
    assert_eq!((step(cx, false), step(cx, true)), (true, true), "undo and redo of the other line");
    assert_eq!((key(cx, "l"), key(cx, "escape")), (true, false), "l, then the Esc that leaves the tool");
    pointer.move_to(cx, &view, first + DVec2::new(1., 0.));
    assert_eq!((lit(cx).is_some(), key(cx, "escape")), (true, true), "a move, then Esc with no tool on");

    pointer.move_to(cx, &view, second);
    assert_eq!((lit(cx).is_some(), step(cx, false), step(cx, true)), (true, false, false), "the hovered line undone and restored");
    pointer.move_to(cx, &view, second + DVec2::new(1., 0.));
    assert!(lit(cx).is_some(), "a move lights it");
    pointer.click(cx, &view, second);
    assert_eq!((key(cx, "delete"), step(cx, false)), (false, false), "deleted, then undone");

    let end = DVec2::new(500., 303.);
    drag(cx, window, &view, &pointer, end, end + DVec2::new(20., 30.), Modifiers::default());
    pointer.settle(cx, &view);
    let dragged = lit(cx);
    assert!(dragged.is_some(), "the dragged end lit");
    assert_eq!((step(cx, false), step(cx, true)), (true, true), "its undo and redo");
    assert_eq!(lit(cx), dragged, "the end, not the line");
}
