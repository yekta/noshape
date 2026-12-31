//! The chrome matrix (docs/parity/interaction-feel.md "Chrome"): live2's feel/chrome.json rows (tooltips, the feature
//! dialog's place, drag and snap, Select other's place) acted out or computed, at a device pixel ratio of 1 and 2
//! where it draws. The shortcut map has its own matrix (app-core `the_shortcut_map_matches_lives`). A row ours
//! doesn't match yet is a gap; the test fails when a row's status moves either way.

use super::*;
use super::feel::gpu_pointer;
use crate::part_studio::behaviors;
use gpui_kit::{Context, MouseMoveEvent, Pixels, Point, StatefulInteractiveElement as _, point, size};

const NONE: Modifiers = Modifiers { shift: false, control: false, alt: false, platform: false, function: false };

/// Two buttons with tooltips side by side, 100 px wide, at (20, 20) and (120, 20).
struct Tips;

impl Render for Tips {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let button = |id: &'static str, x: f32| div().id(id).absolute().left(px(x)).top(px(20.)).w(px(100.)).h(px(30.)).tooltip(crate::ui::tooltip(id)).tooltip_show_delay(crate::ui::tip_delay(crate::ui::LIVE_TOOLBAR_TIP));
        div().size_full().relative().child(button("First", 20.)).child(button("Second", 120.))
    }
}

struct Chrome {
    tips: AnyWindowHandle,
}

impl Chrome {
    fn open(cx: &mut TestAppContext, scale: f32) -> Self {
        let _ = part_studio_from(cx, &format!("chrome-{scale}"), None);
        // (An app window: it draws the open menu over its content.)
        let bounds = gpui_kit::Bounds { origin: point(px(0.), px(0.)), size: size(px(1920.), px(1080.)) };
        let options = gpui_kit::WindowOptions { window_bounds: Some(gpui_kit::WindowBounds::Windowed(bounds)), ..Default::default() };
        let (tips, _) = cx.update(|cx| crate::os_menu::open_window(options, cx, |_, cx| cx.new(|_| Tips))).unwrap();
        cx.update_window(tips, |_, w, _| w.set_scale_factor(scale)).unwrap();
        Chrome { tips }
    }

    fn move_to(&self, cx: &mut TestAppContext, x: f32, y: f32) {
        gpui_kit::VisualTestContext::from_window(self.tips, cx).simulate_event(MouseMoveEvent { position: point(px(x), px(y)), pressed_button: None, modifiers: NONE });
        draw(cx, self.tips);
    }

    /// `ms` of the clock, drawn every 10 ms; the tooltip shown then.
    fn wait(&self, cx: &mut TestAppContext, ms: u64) -> Option<String> {
        for _ in 0..ms / 10 {
            cx.executor().advance_clock(std::time::Duration::from_millis(10));
            draw(cx, self.tips);
        }
        crate::ui_script::shown_tooltip()
    }

    /// A three-row context menu opened for a right press at `at` (its rows' place `offset` from it); its bounds.
    fn menu_at(&self, cx: &mut TestAppContext, at: Point<Pixels>, offset: Point<Pixels>) -> Option<gpui_kit::Bounds<Pixels>> {
        self.menu_of_rows_at(cx, 3, at, offset)
    }

    /// [`Self::menu_at`] with `rows` rows.
    fn menu_of_rows_at(&self, cx: &mut TestAppContext, rows: usize, at: Point<Pixels>, offset: Point<Pixels>) -> Option<gpui_kit::Bounds<Pixels>> {
        self.move_to(cx, f32::from(at.x), f32::from(at.y));
        let menu = cx
            .update_window(self.tips, |_, w, cx| {
                // (Labels made at run time: ops' menu coverage reads the literal ones.)
                let menu = crate::os_menu::OsMenu::build(w, cx, |m, _, _| (1..=rows).fold(m, |m, k| m.item(crate::os_menu::OsMenuItem::new(format!("Row {k}")))));
                crate::os_menu::open(at + offset, menu.clone(), w, cx);
                menu
            })
            .unwrap();
        draw(cx, self.tips);
        draw(cx, self.tips);
        // (The menu's box: its drawn bounds are inside its 1 px border.)
        let b = cx.update(|cx| crate::os_menu::open_bounds(cx)).map(|b| b.dilate(px(1.)));
        cx.update(|cx| menu.update(cx, |_, cx| cx.emit(gpui_kit::DismissEvent)));
        draw(cx, self.tips);
        b
    }

    /// The pointer from empty space onto the first button.
    fn hover_first(&self, cx: &mut TestAppContext) {
        self.move_to(cx, 300., 200.);
        let _ = self.wait(cx, 400);
        crate::ui_script::clear_tooltip();
        self.move_to(cx, 60., 35.);
    }
}

fn expect<T: PartialEq + std::fmt::Debug>(got: T, want: T, what: &str) -> Result<(), String> {
    if got == want { Ok(()) } else { Err(format!("{what}: ours {got:?}, live {want:?}")) }
}

fn near(got: f32, want: f32, what: &str) -> Result<(), String> {
    if (got - want).abs() < 0.5 { Ok(()) } else { Err(format!("{what}: ours {got}, live {want}")) }
}

type Check = fn(&Chrome, &mut TestAppContext) -> Result<(), String>;

struct Row {
    id: &'static str,
    live: &'static str,
    check: Check,
    gap: bool,
}

/// Where a 220 × 300 dialog dropped at (x, y) lands in a 1000 × 700 graphics area.
fn dropped(x: f32, y: f32) -> (f32, f32) {
    let p = behaviors::place_feature_dialog(point(px(x), px(y)), size(px(220.), px(300.)), size(px(1000.), px(700.)));
    (f32::from(p.x), f32::from(p.y))
}

fn rows() -> Vec<Row> {
    vec![
        Row { id: "tooltip / the first after 400 ms", live: "15-45 ms after the pointer arrives (drift-1120); ours, docs/DESIGN.md \"Tooltips\": 400 ms", gap: false, check: |c, cx| {
            c.hover_first(cx);
            let early = c.wait(cx, 390);
            let shown = c.wait(cx, 20);
            expect((early.as_deref(), shown.as_deref()), (None, Some("First")), "(390, 410 ms after arriving)")
        } },
        Row { id: "tooltip / warm switch to the next button", live: "while one shows, the next button's appears at once (~60 ms), no 400 ms wait", gap: false, check: |c, cx| {
            c.hover_first(cx);
            let _ = c.wait(cx, 450);
            crate::ui_script::clear_tooltip();
            c.move_to(cx, 160., 35.);
            let next = c.wait(cx, 30);
            if next.as_deref() != Some("Second") {
                return Err(format!("30 ms after moving on: {next:?}"));
            }
            Ok(())
        } },
        Row { id: "tooltip / cold again after a pause", live: "gone ~200 ms after the pointer left; back on a tool, shown at once again (30 ms, drift-1120); ours after 400 ms again", gap: false, check: |c, cx| {
            c.hover_first(cx);
            let _ = c.wait(cx, 450);
            c.move_to(cx, 300., 200.);
            let _ = c.wait(cx, 400);
            crate::ui_script::clear_tooltip();
            c.move_to(cx, 160., 35.);
            let early = c.wait(cx, 390);
            let back = c.wait(cx, 20);
            expect((early.as_deref(), back.as_deref()), (None, Some("Second")), "(390, 410 ms after coming back)")
        } },
        Row { id: "tooltip / gone at once", live: "Bootstrap's 0.15 s fade after the pointer leaves (chrome-gaps 11-16); ours without one (docs/DESIGN.md \"Tooltips\")", gap: false, check: |c, cx| {
            c.hover_first(cx);
            let _ = c.wait(cx, 450);
            crate::ui_script::clear_tooltip();
            c.move_to(cx, 300., 200.);
            expect(c.wait(cx, 0), None, "the frame after leaving")
        } },
        Row { id: "tooltip / a click or the wheel closes it", live: "closes on click (buttons, links, inputs, dropdowns), double-click, wheel, drag start", gap: false, check: |c, cx| {
            let mut gone = Vec::new();
            for wheel in [false, true] {
                c.hover_first(cx);
                let _ = c.wait(cx, 450);
                let at = point(px(60.), px(35.));
                let mut vcx = gpui_kit::VisualTestContext::from_window(c.tips, cx);
                if wheel {
                    vcx.simulate_event(gpui_kit::ScrollWheelEvent { position: at, delta: gpui_kit::ScrollDelta::Lines(point(0., 1.)), modifiers: NONE, ..Default::default() });
                } else {
                    vcx.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: NONE, click_count: 1, first_mouse: false });
                    vcx.simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: NONE, click_count: 1 });
                }
                crate::ui_script::clear_tooltip();
                gone.push(c.wait(cx, 30).is_none());
            }
            expect(gone, vec![true, true], "gone after a click, after the wheel")
        } },
        Row { id: "tooltip / a drag's start closes it", live: "closes on drag start", gap: false, check: |c, cx| {
            c.hover_first(cx);
            let _ = c.wait(cx, 450);
            let at = point(px(60.), px(35.));
            let mut vcx = gpui_kit::VisualTestContext::from_window(c.tips, cx);
            vcx.simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: NONE, click_count: 1, first_mouse: false });
            vcx.simulate_event(MouseMoveEvent { position: at + point(px(12.), px(0.)), pressed_button: Some(gpui_kit::MouseButton::Left), modifiers: NONE });
            crate::ui_script::clear_tooltip();
            let gone = c.wait(cx, 30).is_none();
            gpui_kit::VisualTestContext::from_window(c.tips, cx).simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position: at, modifiers: NONE, click_count: 1 });
            expect(gone, true, "gone once the drag starts")
        } },
        Row { id: "feature dialog / one place for every tab", live: "where it was left: every feature dialog shares one stored layout (per user, not per tab)", gap: false, check: |_, cx| {
            let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
            let open = |cx: &mut TestAppContext, name: &str| {
                let (window, view) = part_studio_from(cx, name, Some(starts["block"].clone()));
                cx.update_window(window, |_, w, cx| view.update(cx, |v, cx| v.start_feature("extrude", w, cx))).unwrap();
                draw(cx, window);
                window
            };
            let origin = |cx: &mut TestAppContext, window: AnyWindowHandle| {
                draw(cx, window);
                gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("feature-dialog").map(|b| (f32::from(b.origin.x), f32::from(b.origin.y)))
            };
            let a = open(cx, "chrome-dlg-a");
            let before = origin(cx, a).ok_or("no dialog")?;
            behaviors::set_feature_dialog_pos(point(px(120.), px(40.)));
            let moved = origin(cx, a).ok_or("no dialog")?;
            let b = open(cx, "chrome-dlg-b");
            let other = origin(cx, b).ok_or("no dialog in the second tab")?;
            behaviors::reset_feature_dialog_pos();
            expect(((moved.0 - before.0).round(), (moved.1 - before.1).round(), other == moved), by_look((120., 37., true), (112., 40., true)), "moved by, the other tab's dialog at the same place")
        } },
        Row { id: "tooltip / longer help after 2.15 s", live: "the description 2.09-2.15 s after the title, about 2.2 s after the pointer's last move (live2 ev1214-timing-view-tooltip-hover-dialog, per-frame; drift-1120 1.77-1.90 s, 11-13 2.25-2.5 s)", gap: false, check: |_, _| {
            let (title, at) = (crate::ui::TOOLTIP_EXPAND_DELAY.as_millis() as f32, (crate::ui::LIVE_TOOLBAR_TIP + crate::ui::TOOLTIP_EXPAND_DELAY).as_millis() as f32);
            if (2090. ..=2150.).contains(&title) && (2100. ..=2300.).contains(&at) { Ok(()) } else { Err(format!("ours {title} ms after the title, {at} after arriving; live 2090-2150, about 2200")) }
        } },
        Row { id: "tooltip / under its tool, centred; 400 px expanded; stays while hovered", live: "Extrude's 3 px under the button, centred on it; expanded 400 px wide, centred, same top, clamped at the page edge only if needed; still shown after 12 s (live2 tooltips-1118)", gap: false, check: |c, cx| {
            let (window, _view) = part_studio_from(cx, "chrome-tool-tips", None);
            let scale = cx.update_window(c.tips, |_, w, _| w.scale_factor()).unwrap();
            cx.update_window(window, |_, w, _| w.set_scale_factor(scale)).unwrap();
            draw(cx, window);
            let at = |cx: &mut TestAppContext, sel: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(sel);
            let step = |cx: &mut TestAppContext, ms: u64, by: u64| {
                for _ in 0..ms / by {
                    cx.executor().advance_clock(std::time::Duration::from_millis(by));
                    draw(cx, window);
                }
            };
            let win = cx.update_window(window, |_, w, _| f32::from(w.viewport_size().width)).unwrap();
            let (wide, under) = by_look((400., 3.), (320., 10.));
            let mut off = Vec::new();
            for tool in ["tt-sketch", "tt-extrude"] {
                let b = at(cx, tool).ok_or("no tool")?;
                gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(point(px(600.), px(500.)), None, NONE);
                step(cx, 1000, 10);
                gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(b.center(), None, NONE);
                step(cx, 600, 10);
                let short = at(cx, "rich-tooltip").ok_or("no tooltip")?;
                step(cx, 2100, 10);
                let long = at(cx, "rich-tooltip").ok_or("no expanded tooltip")?;
                step(cx, 12_000, 100);
                let kept = at(cx, "rich-tooltip").is_some();
                // Centred on the tool and kept 2 px inside the window: where its left edge belongs.
                let left = |w: f32| (f32::from(b.center().x) - w * 0.5).min(win - w - 2.).max(2.);
                // (Within the pixel the layout snaps to.)
                let px1 = |x: f32| x.abs() < 1.;
                let gap = |t: gpui_kit::Bounds<Pixels>| f32::from(t.top()) - f32::from(b.bottom());
                let short_w = f32::from(short.size.width);
                let row = (
                    px1(f32::from(short.left()) - left(short_w)),
                    px1(gap(short) - under),
                    px1(f32::from(long.left()) - left(wide)),
                    px1(gap(long) - under),
                    px1(f32::from(long.size.width) - wide),
                    kept,
                );
                if row != (true, true, true, true, true, true) {
                    off.push(format!("{tool}: (short centred, {under} px under; long centred, {under} px under, {wide} px; shown after 12 s) {row:?}: short {short:?}, long {long:?}, tool {b:?}"));
                }
            }
            cx.update_window(window, |_, w, _| w.remove_window()).unwrap();
            if off.is_empty() { Ok(()) } else { Err(off.join("; ")) }
        } },
        Row { id: "tooltip / expansion counts from each arrival", live: "Extrude 300 ms: the title alone; away, then back: the title alone 800 ms on, expanded 2.2 s after the return (live tt409-short-hover, tt444-short-hover-away3s/6s)", gap: false, check: |c, cx| {
            let (window, _view) = part_studio_from(cx, "chrome-tool-tip-return", None);
            let scale = cx.update_window(c.tips, |_, w, _| w.scale_factor()).unwrap();
            cx.update_window(window, |_, w, _| w.set_scale_factor(scale)).unwrap();
            draw(cx, window);
            let at = |cx: &mut TestAppContext, sel: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(sel);
            let step = |cx: &mut TestAppContext, ms: u64| {
                for _ in 0..ms / 10 {
                    cx.executor().advance_clock(std::time::Duration::from_millis(10));
                    draw(cx, window);
                }
            };
            let tool = at(cx, "tt-extrude").ok_or("no tool")?;
            let away = |cx: &mut TestAppContext| gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(point(px(600.), px(500.)), None, NONE);
            away(cx);
            step(cx, 600);
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(tool.center(), None, NONE);
            step(cx, 450);
            let short = at(cx, "rich-tooltip").map(|b| f32::from(b.size.width));
            away(cx);
            step(cx, 1000);
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(tool.center(), None, NONE);
            step(cx, 800);
            let back = at(cx, "rich-tooltip").map(|b| f32::from(b.size.width));
            step(cx, 1900);
            let later = at(cx, "rich-tooltip").map(|b| f32::from(b.size.width));
            cx.update_window(window, |_, w, _| w.remove_window()).unwrap();
            let wide = by_look(400., 320.);
            let row = (short.is_some_and(|w| w < wide - 1.), back.is_some_and(|w| w < wide - 1.), later.is_some_and(|w| (w - wide).abs() < 1.));
            if row == (true, true, true) { Ok(()) } else { Err(format!("(short at 450 ms, short back at 800 ms, {wide} px at 2.7 s) {row:?}: {short:?}, {back:?}, {later:?}")) }
        } },
        Row { id: "tooltip / kept while pressed, gone at the release", live: "Linear pattern's tooltip stays through an 80 or 600 ms press and is gone the first frame after the release, no fade, the pointer still on the tool (live dialog-tip-1119 B)", gap: false, check: |c, cx| {
            let (window, _view) = part_studio_from(cx, "chrome-tool-tip-click", None);
            let scale = cx.update_window(c.tips, |_, w, _| w.scale_factor()).unwrap();
            cx.update_window(window, |_, w, _| w.set_scale_factor(scale)).unwrap();
            draw(cx, window);
            let at = |cx: &mut TestAppContext, sel: &'static str| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(sel);
            let step = |cx: &mut TestAppContext, ms: u64| {
                for _ in 0..ms / 10 {
                    cx.executor().advance_clock(std::time::Duration::from_millis(10));
                    draw(cx, window);
                }
            };
            let b = at(cx, "tt-linearPattern").ok_or("no Linear pattern tool")?;
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(b.center(), None, NONE);
            step(cx, 600);
            let hovered = at(cx, "rich-tooltip").is_some();
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseDownEvent { button: gpui_kit::MouseButton::Left, position: b.center(), modifiers: NONE, click_count: 1, first_mouse: false });
            step(cx, 600);
            let pressed = at(cx, "rich-tooltip").is_some();
            gpui_kit::VisualTestContext::from_window(window, cx).simulate_event(gpui_kit::MouseUpEvent { button: gpui_kit::MouseButton::Left, position: b.center(), modifiers: NONE, click_count: 1 });
            draw(cx, window);
            let released = at(cx, "rich-tooltip").is_some();
            step(cx, 1500);
            let later = at(cx, "rich-tooltip").is_some();
            cx.update_window(window, |_, w, _| w.remove_window()).unwrap();
            expect((hovered, pressed, released, later), (true, true, false, false), "shown hovered, pressed; after the release, 1.5 s later")
        } },
        Row { id: "feature dialog / default place", live: "top left of the graphics area, 3 px below its top", gap: false, check: |_, _| {
            let (x, y) = dropped(0., 3.);
            near(x, 0., "x")?;
            near(y, 3., "y")
        } },
        Row { id: "feature dialog / snaps to the top", live: "within ~10 px of the top: 3 px", gap: false, check: |_, _| near(dropped(300., 11.).1, 3., "y") },
        Row { id: "feature dialog / snaps to the right", live: "within ~10 px of the right edge: flush", gap: false, check: |_, _| near(dropped(772., 200.).0, 780., "x") },
        Row { id: "feature dialog / snaps to the bottom", live: "within ~10 px of the bottom: 2 px off it", gap: false, check: |_, _| near(dropped(300., 390.).1, 398., "y") },
        Row { id: "feature dialog / the left edge doesn't snap", live: "dropped 8 px from the left it stays there", gap: false, check: |_, _| near(dropped(8., 200.).0, 8., "x") },
        Row { id: "feature dialog / can't leave the graphics area", live: "clamped inside it", gap: false, check: |_, _| {
            let (x, y) = dropped(2000., 2000.);
            near(x, 780., "x")?;
            near(y, 398., "y")?;
            near(dropped(-50., 200.).0, 0., "x left")
        } },
        Row { id: "context menu / at the pointer + (0, 2)", live: "its top left at the pointer + (0, 2) in the graphics", gap: false, check: |c, cx| {
            let b = c.menu_at(cx, point(px(300.), px(200.)), crate::os_menu::MENU_AT_POINTER).ok_or("no menu")?;
            near(f32::from(b.left()), 300., "left")?;
            near(f32::from(b.top()), 202., "top")
        } },
        Row { id: "context menu / flips at the window's right and bottom", live: "its right edge 1 px left of the pointer, its bottom 4 px below it (1860, 925: menu at 1738, 837, 121 x 92)", gap: false, check: |c, cx| {
            let size = cx.update_window(c.tips, |_, w, _| w.viewport_size()).unwrap();
            let at = point(size.width - px(20.), size.height - px(20.));
            let b = c.menu_at(cx, at, crate::os_menu::MENU_AT_POINTER).ok_or("no menu")?;
            near(f32::from(b.right()), f32::from(at.x) - 1., "right")?;
            near(f32::from(b.bottom()), f32::from(at.y) + 4., "bottom")
        } },
        Row { id: "context menu / too tall for below the pointer: above it, from the window's top", live: "live2 nav-feel-1119: the face menu (627 px) at y 520 of 1079 opens above the pointer, its top at the window's top (y 2-629), over the pointer", gap: false, check: |c, cx| {
            let size = cx.update_window(c.tips, |_, w, _| w.viewport_size()).unwrap();
            let at = point(px(200.), size.height * 0.48);
            // Rows enough for more than either side's room (~22 px a row).
            let rows = (f32::from(size.height) * 0.6 / 22.).ceil() as usize;
            let b = c.menu_of_rows_at(cx, rows, at, crate::os_menu::MENU_AT_POINTER).ok_or("no menu")?;
            expect((f32::from(b.top()) <= by_look(3., 4.), b.bottom() > at.y, b.bottom() < size.height - px(20.)), (true, true, true), &format!("(top at the window's top, over the pointer, not down to the bottom): {b:?} at {at:?}"))
        } },
        Row { id: "context menu / doesn't run over the tab bar: above the row", live: "qa wf40 s8: the Part 1 row's menu, too tall for the room above the tab bar, opens above the row (its bottom at y 370, the row at 374)", gap: false, check: |c, cx| {
            let size = cx.update_window(c.tips, |_, w, _| w.viewport_size()).unwrap();
            let floor = size.height - px(100.);
            cx.update_window(c.tips, |_, w, cx| crate::os_menu::set_menu_floor(w, Some(floor), cx)).unwrap();
            let at = point(px(200.), floor - px(60.));
            let b = c.menu_of_rows_at(cx, 6, at, crate::os_menu::MENU_AT_ROW);
            let under = c.menu_of_rows_at(cx, 1, point(px(200.), floor + px(5.)), crate::os_menu::MENU_AT_POINTER);
            cx.update_window(c.tips, |_, w, cx| crate::os_menu::set_menu_floor(w, None, cx)).unwrap();
            let (b, under) = (b.ok_or("no menu")?, under.ok_or("no menu on the tab bar")?);
            expect((b.bottom() <= at.y + px(4.5), under.top() >= floor), (true, true), &format!("(above the row; one opened on the tab bar stays at the pointer): {b:?} {under:?} at {at:?}"))
        } },
        Row { id: "context menu / a feature-list row's at + (10, 12)", live: "+ (10, 12) on feature-list rows", gap: false, check: |c, cx| {
            let b = c.menu_at(cx, point(px(300.), px(200.)), crate::os_menu::MENU_AT_ROW).ok_or("no menu")?;
            near(f32::from(b.left()), 310., "left")?;
            near(f32::from(b.top()), 212., "top")
        } },
        Row { id: "feature list / its width per tab", live: "remembered per tab (left-content-pane<elementId>PanelLength); a tab not resized has the default 205", gap: false, check: |_, _| {
            let (a, b) = (noshape_model::document::TabId::new_random(), noshape_model::document::TabId::new_random());
            crate::ui::remember_left_panel_w(a, 320.);
            near(crate::ui::left_panel_w(a), 320., "the widened tab")?;
            near(crate::ui::left_panel_w(b), crate::ui::left_panel_min_w(), "another tab")
        } },
        Row { id: "menus / a submenu opens on hover", live: "a ▸ row's submenu opens with no delay (one 10 ms poll) and closes ~30 ms after the pointer moves to another row", gap: false, check: |c, cx| {
            let (one, two, three) = ("Row 1".to_string(), "Row 2".to_string(), "Row 3".to_string());
            let menu = cx
                .update_window(c.tips, |_, w, cx| {
                    let (two, three) = (two.clone(), three.clone());
                    let menu = crate::os_menu::OsMenu::build(w, cx, |m, w, cx| m.item(crate::os_menu::OsMenuItem::new(one.clone())).submenu(two, w, cx, |sm, _, _| sm.item(crate::os_menu::OsMenuItem::new(three))));
                    crate::os_menu::open(point(px(400.), px(300.)), menu.clone(), w, cx);
                    menu
                })
                .unwrap();
            draw(cx, c.tips);
            let at = |cx: &mut TestAppContext, sel: &str| {
                draw(cx, c.tips);
                gpui_kit::VisualTestContext::from_window(c.tips, cx).debug_bounds(Box::leak(format!("menu:{sel}").into_boxed_str())).map(|b| b.center())
            };
            let row2 = at(cx, "Row 2").ok_or("no submenu row")?;
            c.move_to(cx, f32::from(row2.x), f32::from(row2.y));
            let _ = c.wait(cx, 10);
            let opened = at(cx, "Row 3").is_some();
            let row1 = at(cx, "Row 1").ok_or("no first row")?;
            c.move_to(cx, f32::from(row1.x), f32::from(row1.y));
            let _ = c.wait(cx, 30);
            let closed = at(cx, "Row 3").is_none();
            cx.update(|cx| menu.update(cx, |_, cx| cx.emit(gpui_kit::DismissEvent)));
            draw(cx, c.tips);
            expect((opened, closed), (true, true), "open within 10 ms, closed 30 ms after leaving its row")
        } },
        Row { id: "menus / a diagonal move to a submenu row closes it on the row it crosses", live: "live2 submenu-diag-1119 (no safe triangle): from Select's centre toward Fillet faces across Select other…, the submenu is gone in the first frame on the crossed row, which takes the hover at once; resting changes nothing", gap: false, check: |c, cx| {
            let names: Vec<String> = ["A", "B", "C", "1", "2", "3", "4"].iter().map(|n| format!("Row {n}")).collect();
            let menu = cx
                .update_window(c.tips, |_, w, cx| {
                    let n = names.clone();
                    let menu = crate::os_menu::OsMenu::build(w, cx, |m, w, cx| {
                        let sub = n[3..].to_vec();
                        m.submenu(n[0].clone(), w, cx, move |sm, _, _| sub.iter().fold(sm, |sm, l| sm.item(crate::os_menu::OsMenuItem::new(l.clone()))))
                            .item(crate::os_menu::OsMenuItem::new(n[1].clone()))
                            .item(crate::os_menu::OsMenuItem::new(n[2].clone()))
                    });
                    crate::os_menu::open(point(px(400.), px(300.)), menu.clone(), w, cx);
                    menu
                })
                .unwrap();
            draw(cx, c.tips);
            let at = |cx: &mut TestAppContext, sel: &str| {
                draw(cx, c.tips);
                gpui_kit::VisualTestContext::from_window(c.tips, cx).debug_bounds(Box::leak(format!("menu:{sel}").into_boxed_str())).map(|b| b.center())
            };
            let row_a = at(cx, &names[0]).ok_or("no submenu row")?;
            c.move_to(cx, f32::from(row_a.x), f32::from(row_a.y));
            let _ = c.wait(cx, 10);
            let target = at(cx, &names[6]).ok_or("no submenu")?;
            // Three steps as the parity driver moves, the middle one over Row B.
            let mut gone_on_b = None;
            for k in 1..=3 {
                let p = row_a + (target - row_a) * (k as f32 / 3.0);
                c.move_to(cx, f32::from(p.x), f32::from(p.y));
                if gone_on_b.is_none() && at(cx, &names[1]).is_some_and(|b| (f32::from(b.y) - f32::from(p.y)).abs() < 10.) {
                    gone_on_b = Some(at(cx, &names[6]).is_none());
                }
            }
            let _ = c.wait(cx, 600);
            let still_gone = at(cx, &names[6]).is_none();
            cx.update(|cx| menu.update(cx, |_, cx| cx.emit(gpui_kit::DismissEvent)));
            draw(cx, c.tips);
            expect((gone_on_b, still_gone), (Some(true), true), "(the submenu gone on the crossed row, still gone after 600 ms)")
        } },
        Row { id: "select other / its size", live: "220 px wide, 24 px rows in a 90 px list (~3.75 rows); with nothing found 83 px tall", gap: false, check: |_, _| {
            near(behaviors::SELECT_OTHER_SIZE.0, 220., "width")?;
            near(behaviors::SELECT_OTHER_EMPTY_H, 83., "height with nothing found")
        } },
        Row { id: "select other / its place", live: "the dialog's top left at the pointer + (100, 51)", gap: false, check: |_, _| {
            near(behaviors::SELECT_OTHER_OFFSET.0, 100., "x")?;
            near(behaviors::SELECT_OTHER_OFFSET.1, 51., "y")
        } },
    ]
}

/// Every row at a pixel ratio of 1 and 2. Prints matched / total.
#[gpui::test]
fn the_chrome_matrix_matches_live(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "the_chrome_matrix_matches_live", crate::theme::set_dark) {
        return;
    }
    let rows = rows();
    let chromes: Vec<Chrome> = [1.0f32, 2.0].iter().map(|s| Chrome::open(cx, *s)).collect();
    let mut report = Vec::new();
    let mut moved = Vec::new();
    for r in &rows {
        let mut why = Vec::new();
        for (c, scale) in chromes.iter().zip([1, 2]) {
            if let Err(e) = (r.check)(c, cx) {
                why.push(format!("scale {scale}: {e}"));
            }
        }
        let ok = why.is_empty();
        report.push(format!("{} {} (live: {}){}", if ok { "=" } else { "≠" }, r.id, r.live, if ok { String::new() } else { format!("\n    {}", why.join("\n    ")) }));
        if ok == r.gap {
            moved.push(r.id);
        }
    }
    let matched = report.iter().filter(|l| l.starts_with('=')).count();
    eprintln!("chrome matrix: {matched} / {} rows match live\n{}", report.len(), report.join("\n"));
    assert!(moved.is_empty(), "rows whose status moved (update interaction-feel.md and the row's gap): {moved:?}");
}

/// docs/DESIGN.md "Tooltips" over twelve feature rows and over the toolbar's tools.
#[gpui::test]
fn a_sweep_over_the_list_or_the_toolbar_leaves_only_the_resting_ones_tooltip(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "a_sweep_over_the_list_or_the_toolbar_leaves_only_the_resting_ones_tooltip", crate::theme::set_dark) {
        return;
    }
    let plane = |n: u32| serde_json::json!({ "type": "cPlane", "name": format!("Plane {n}"), "params": { "entities": ["plane:top"], "cplaneType": "OFFSET", "offset": format!("{} mm", n * 10) } });
    let doc = serde_json::json!({ "units": "mm", "features": (1..=12).map(plane).collect::<Vec<_>>() });
    let (window, view) = part_studio_from(cx, "tip-sweep", Some(doc));
    // (Room for every row above the parts.)
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_resize(gpui_kit::size(px(1400.), px(by_look(1200., 1400.))));
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    draw(cx, window);
    draw(cx, window);
    let place = |cx: &mut TestAppContext, sel: String| gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(Box::leak(sel.into_boxed_str())).map(|b| b.center());
    let off = point(px(700.), px(500.));
    let rows: Vec<_> = (1..=12).map(|n| (place(cx, format!("feature:Plane {n}")).expect("its row"), format!("Plane {n}"))).collect();
    let name = |_: &mut TestAppContext| {
        let shown = crate::ui_script::shown_tooltip();
        crate::ui_script::clear_tooltip();
        shown.map(|t| t.split(" [").next().unwrap_or_default().to_string())
    };
    noshape_ui_test_support::tips::sweep(cx, window, &rows, off, &name);
    let tools: Vec<_> = ["tt-sketch", "tt-extrude", "tt-revolve", "tt-sweep", "tt-loft", "tt-fillet", "tt-chamfer", "tt-draft", "tt-shell"].iter().filter_map(|t| Some((place(cx, t.to_string())?, t.to_string()))).collect();
    assert!(tools.len() > 4, "the toolbar's tools: {tools:?}");
    noshape_ui_test_support::tips::sweep(cx, window, &tools, off, &noshape_ui_test_support::tips::by_place(window, "rich-tooltip", &tools));
}

/// Live hm1226-explode-reset s78, s83: a graphics area taller than wide keeps the length of its shorter side.
#[gpui::test]
fn a_view_made_taller_than_wide_keeps_the_length_of_its_shorter_side(cx: &mut TestAppContext) {
    let plane = serde_json::json!({ "type": "cPlane", "name": "Plane 1", "params": { "entities": ["plane:top"], "cplaneType": "OFFSET", "offset": "10 mm" } });
    let (window, view) = part_studio_from(cx, "tall-view", Some(serde_json::json!({ "units": "mm", "features": [plane] })));
    let shown = |cx: &mut TestAppContext, w: f32, h: f32| {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_resize(gpui_kit::size(px(w), px(h)));
        draw(cx, window);
        let camera = cx.read(|cx| view.read(cx).viewport.read(cx).ui_camera_state());
        (camera["width_mm"].as_f64().unwrap(), camera["height_mm"].as_f64().unwrap())
    };
    let same = |a: f64, b: f64| (a - b).abs() < 1e-3;
    shown(cx, 1700., 900.);
    wait_until(cx, window, |cx| !view.read(cx).ui_busy());
    let wide = shown(cx, 1700., 900.);
    assert!(wide.0 > wide.1, "{wide:?}");
    let tall = shown(cx, 900., 1500.);
    assert!(tall.1 > tall.0 && same(tall.0, wide.1), "{tall:?} after {wide:?}");
    let back = shown(cx, 1500., 900.);
    assert!(back.0 > back.1 && same(back.1, wide.1), "{back:?} after {wide:?}");
}

/// The 3D view given another size (the window, a panel opened, its splitter dragged) keeps the picture it had, unscaled
/// and where it was, until the next one is drawn.
#[gpui::test]
fn the_picture_is_never_stretched_into_another_size(cx: &mut TestAppContext) {
    const TEST: &str = "the_picture_is_never_stretched_into_another_size";
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), TEST, crate::theme::set_dark) {
        return;
    }
    let Some(_gpu) = gpu_pointer() else { return };
    RENDERING.set(true);
    let starts: serde_json::Value = serde_json::from_str(include_str!("../../../../tests/ui-parity/starts.json")).unwrap();
    let (window, view) = part_studio_from(cx, "picture-unstretched", Some(starts["block"].clone()));
    let mut cx = gpui_kit::VisualTestContext::from_window(window, cx);
    let viewport = cx.read(|cx| view.read(cx).viewport.clone());
    // The view's picture, the one picture shown that large: where it is painted, in window px, and its own size.
    let painted = |cx: &mut gpui_kit::VisualTestContext| {
        let (pictures, scale) = cx.update(|w, _| (w.pictures_with_masks(), w.scale_factor()));
        let all: Vec<_> = pictures.iter().filter(|p| p.0.size.width.0 > 400. * scale && p.0.size.height.0 > 400. * scale).collect();
        assert_eq!(all.len(), 1, "the view's picture: {all:?}");
        let ([x, y], [w, h]) = ([all[0].0.origin.x, all[0].0.origin.y].map(|v| v.0 / scale), [all[0].0.size.width, all[0].0.size.height].map(|v| v.0 / scale));
        ([x, y, w, h], [all[0].2.width.0 as f32 / scale, all[0].2.height.0 as f32 / scale])
    };
    let near = |a: f32, b: f32| (a - b).abs() <= 1.;
    // The view cube is painted over it, whole and at its own size, where its widget is: as far from the view's edge as ever.
    let from_edge = std::cell::Cell::new(None);
    let cube = |cx: &mut gpui_kit::VisualTestContext, at: &str| {
        let (pictures, scale) = cx.update(|w, _| (w.pictures_with_masks(), w.scale_factor()));
        let side = noshape_render::overlay::cube_picture_px(scale) as i32;
        let view = pictures.iter().position(|p| p.0.size.width.0 > 400. * scale && p.0.size.height.0 > 400. * scale).expect("the view's picture");
        let cubes: Vec<_> = pictures.iter().enumerate().filter(|(_, p)| p.2.width.0 == side && p.2.height.0 == side).collect();
        assert_eq!(cubes.len(), 1, "{at}: the view cube's picture among {pictures:?}");
        let (i, (place, shows, _)) = cubes[0];
        assert!(i > view, "{at}: the view cube under the view's picture");
        assert!(near(place.size.width.0, side as f32) && near(place.size.height.0, side as f32), "{at}: the view cube scaled to {place:?}");
        assert!(place.left() >= shows.left() && place.right() <= shows.right() && place.top() >= shows.top() && place.bottom() <= shows.bottom(), "{at}: {place:?} cut off by {shows:?}");
        let (widget, area) = (cx.debug_bounds("view-cube").expect("its widget"), cx.debug_bounds("viewport-area").expect("the view"));
        let middle = place.center();
        assert!(near(middle.x.0 / scale, f32::from(widget.center().x)) && near(middle.y.0 / scale, f32::from(widget.center().y)), "{at}: {place:?} for {widget:?}");
        let away = f32::from(area.right() - widget.right());
        assert!(near(from_edge.replace(Some(away)).unwrap_or(away), away), "{at}: {away} from the view's edge");
    };
    let next = |cx: &mut gpui_kit::VisualTestContext, at: &str| {
        wait_until(cx, window, |cx| !view.read(cx).ui_busy());
        let t = std::time::Instant::now();
        while cx.read(|cx| viewport.read(cx).frame_in_flight() || viewport.read(cx).held_picture().is_some()) && waiting(t) {
            cx.update(|_, cx| view.read(cx).gpu.deliver_frames());
            draw(cx, window);
        }
        let (at_, own) = painted(cx);
        let area = cx.debug_bounds("viewport-area").expect("the view");
        assert!(cx.read(|cx| viewport.read(cx).held_picture().is_none()), "{at}: the next picture drawn");
        assert!(near(at_[2], own[0]) && near(at_[3], own[1]), "{at}: {own:?} painted at {at_:?}");
        cube(cx, at);
        assert!(at_[0] <= f32::from(area.left()) + 1. && at_[0] + at_[2] >= f32::from(area.right()) - 1., "{at}: {at_:?} fills {area:?}");
        at_
    };
    // `new_size`: the picture needs another size too (in the New look it spans the window, whatever panels are open).
    let kept = |cx: &mut gpui_kit::VisualTestContext, before: [f32; 4], new_size: bool, at: &str| {
        draw(cx, window);
        let (now, own) = painted(cx);
        assert!(near(now[2], own[0]) && near(now[3], own[1]), "{at}: {own:?} stretched to {now:?}");
        cube(cx, at);
        if new_size {
            assert!(cx.read(|cx| viewport.read(cx).held_picture().is_some()), "{at}: no new picture yet");
            assert!((0..4).all(|i| near(now[i], before[i])), "{at}: {before:?} moved to {now:?}");
        }
    };
    let classic = !noshape_ui::floating();
    cx.simulate_resize(gpui_kit::size(px(1700.), px(900.)));
    draw(&mut cx, window);
    let mut before = next(&mut cx, "opened");
    for (w, h) in [(1300., 900.), (1300., 700.), (1700., 900.)] {
        cx.simulate_resize(gpui_kit::size(px(w), px(h)));
        kept(&mut cx, before, true, &format!("a window of {w} x {h}"));
        before = next(&mut cx, &format!("a window of {w} x {h}"));
    }
    let button = cx.debug_bounds("panel-config").expect("the strip").center();
    cx.simulate_click(button, Modifiers::default());
    kept(&mut cx, before, classic, "a panel opened");
    next(&mut cx, "a panel opened");
    let panel = cx.debug_bounds("right-panel").expect("the panel");
    let (grip, y) = (f32::from(panel.left()) + 2., panel.center().y);
    cx.simulate_mouse_move(point(px(grip), y), None, Modifiers::default());
    cx.simulate_mouse_down(point(px(grip), y), gpui_kit::MouseButton::Left, Modifiers::default());
    // (The first move only starts the drag.)
    cx.simulate_mouse_move(point(px(grip - 4.), y), Some(gpui_kit::MouseButton::Left), Modifiers::default());
    before = next(&mut cx, "its splitter held");
    for by in [60., 160., 90., 20., 130.] {
        cx.simulate_mouse_move(point(px(grip - by), y), Some(gpui_kit::MouseButton::Left), Modifiers::default());
        kept(&mut cx, before, classic, &format!("its splitter dragged by {by}"));
        before = next(&mut cx, &format!("its splitter dragged by {by}"));
    }
    cx.simulate_mouse_up(point(px(grip - 130.), y), gpui_kit::MouseButton::Left, Modifiers::default());
}

/// A sketch tool clicked and left with Escape shows no tooltip again until the pointer has been off its button (live
/// hm1225-corner-cha s177-s184, both takes).
#[gpui::test]
fn a_used_tools_tooltip_waits_until_the_pointer_left_its_button(cx: &mut TestAppContext) {
    let (window, _view) = sketch_with(cx, "tip-used-tool", Tool::Select);
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_resize(gpui_kit::size(px(1700.), px(900.)));
    draw(cx, window);
    let shown = |cx: &mut TestAppContext| cx.update_window(window, |_, w, _| w.tooltip_shown()).unwrap();
    let rest = |cx: &mut TestAppContext, at: gpui_kit::Point<Pixels>, ms: u64| {
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(at, None, Default::default());
        cx.executor().advance_clock(std::time::Duration::from_millis(ms));
        cx.run_until_parked();
        draw(cx, window);
    };
    let off = point(px(900.), px(600.));
    for tool in ["skt-Line", "skt-Fillet"] {
        let at = gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(tool).unwrap_or_else(|| panic!("{tool}")).center();
        rest(cx, off, 1000);
        rest(cx, at, 500);
        assert!(shown(cx), "{tool}: its tooltip, first");
        gpui_kit::VisualTestContext::from_window(window, cx).simulate_click(at, Default::default());
        rest(cx, at, 700);
        assert!(!shown(cx), "{tool}: none after the click");
        for _ in 0..2 {
            cx.simulate_keystrokes(window, "escape");
            rest(cx, at, 350);
        }
        rest(cx, at + point(px(1.), px(0.)), 1000);
        assert!(!shown(cx), "{tool}: none while the pointer stays on the button");
        rest(cx, off, 1000);
        rest(cx, at, 500);
        assert!(shown(cx), "{tool}: its tooltip after the pointer was away");
    }
}
