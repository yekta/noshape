//! Measures what a screen draws against the design system's five item sizes (docs/DESIGN.md).

use gpui::{AnyWindowHandle, AppContext as _, Bounds, Modifiers, MouseButton, Pixels, TestAppContext, VisualTestContext, px};
use std::collections::BTreeMap;

pub struct Ruler {
    /// Each size's height and rounding.
    steps: [(f32, f32); 5],
    /// What the fill of an item in a list is lower than the item, so that two never touch.
    gap: f32,
    /// Between a menu's or a small bar's edge and its items.
    room: f32,
    /// The boxes off the scale: height, rounding and width in tenths, and what has the same place.
    off: BTreeMap<(i32, i32, i32), Vec<String>>,
}

impl Ruler {
    pub fn new(steps: [(f32, f32); 5], gap: f32, room: f32) -> Self {
        Self { steps, gap, room, off: BTreeMap::new() }
    }

    /// Notes every filled or outlined box of an item's height whose height isn't one of the five, or whose rounding isn't its
    /// height's. (A 17 px check mark and the 2 px ring around what has the keyboard are no items.)
    pub fn measure(&mut self, cx: &mut TestAppContext, window: AnyWindowHandle, what: &str) {
        let (scale, quads) = cx.update_window(window, |_, w, _| (w.scale_factor(), w.painted_quads())).unwrap();
        let mut names = None;
        for q in quads {
            let [width, height] = [q.bounds.size.width.0 / scale, q.bounds.size.height.0 / scale];
            let drawn = !q.background.is_transparent() || (q.border_color.a > 0. && q.border_widths.top.0 > 0.);
            let ring = q.background.is_transparent() && q.border_widths.top.0 / scale > 1.5;
            if !drawn || ring || width < 16. || !(17.5..=58.).contains(&height) {
                continue;
            }
            let radius = [q.corner_radii.top_left, q.corner_radii.top_right, q.corner_radii.bottom_left].iter().fold(0f32, |a, r| a.max(r.0 / scale));
            let round = radius == 0. || radius >= height / 2.;
            let is = |a: f32, b: f32| (a - b).abs() < 0.1;
            // A segment stands inside its track by the gap on every side, its corner side by side with the track's.
            let segment = |h: f32, r: f32| is(h - 2. * self.gap, height) && is(r - self.gap, radius);
            // What stands close around one row of items: their corner and the room.
            let around = |h: f32, r: f32| (is(h, height - 2. * self.room) || is(h - self.gap, height - 2. * self.room)) && is(r + self.room, radius);
            if self.steps.iter().any(|&(h, r)| (is(h, height) || is(h - self.gap, height)) && (round || is(r, radius)) || segment(h, r) || around(h, r)) {
                continue;
            }
            let names = names.get_or_insert_with(|| VisualTestContext::from_window(window, cx).named_areas());
            let place = q.bounds.map(|v| px(v.0 / scale));
            let far = |b: &Bounds<Pixels>| {
                f32::from((b.origin.x - place.origin.x).abs() + (b.origin.y - place.origin.y).abs() + (b.size.height - place.size.height).abs() + (b.size.width - place.size.width).abs())
            };
            let near = names.iter().min_by(|a, b| far(&a.1).total_cmp(&far(&b.1))).map(|(n, b)| format!("{n}~{:.0}", far(b))).unwrap_or_default();
            // A tooltip is as tall as its text.
            if near == "placed-tooltip~0" {
                continue;
            }
            // The toolbar stands around its buttons: their corner and the room it leaves them.
            if near == "toolbar-card~0" && self.steps.iter().any(|&(h, r)| height > h && is((height - h) / 2., radius - r)) {
                continue;
            }
            let at = format!("{what} {near} at {:.0},{:.0}", f32::from(place.origin.x), f32::from(place.origin.y));
            let seen = self.off.entry([height, radius, width].map(|v| (v * 10.).round() as i32).into()).or_default();
            if seen.len() < 4 && !seen.contains(&at) {
                seen.push(at);
            }
        }
    }

    /// Moves the pointer onto everything that is an item's height and measures what is drawn there.
    pub fn measure_hovered(&mut self, cx: &mut TestAppContext, window: AnyWindowHandle, what: &str, draw: impl Fn(&mut TestAppContext, AnyWindowHandle)) {
        let mut areas = VisualTestContext::from_window(window, cx).pointer_areas();
        areas.retain(|a| (17. ..=58.).contains(&f32::from(a.size.height)) && a.size.width > px(16.));
        areas.dedup();
        for a in areas {
            VisualTestContext::from_window(window, cx).simulate_mouse_move(a.center(), None, Modifiers::default());
            draw(cx, window);
            self.measure(cx, window, what);
        }
    }

    /// Clicks every tool in the bar along the window's top and measures what it opens; Escape closes it again.
    pub fn measure_tools(&mut self, cx: &mut TestAppContext, window: AnyWindowHandle, draw: impl Fn(&mut TestAppContext, AnyWindowHandle)) {
        let mut tools = VisualTestContext::from_window(window, cx).pointer_areas();
        tools.retain(|t| t.bottom() < px(64.) && t.size.height >= px(28.) && t.size.width < px(200.));
        tools.sort_by(|a, b| f32::from(a.left()).total_cmp(&f32::from(b.left())));
        tools.dedup();
        assert!(tools.len() > 8, "a bar of tools: {tools:?}");
        for t in tools {
            VisualTestContext::from_window(window, cx).simulate_click(t.center(), Modifiers::default());
            draw(cx, window);
            self.measure_open(cx, window, &format!("tool at {:.0}", f32::from(t.left())), &draw);
        }
    }

    /// Right-clicks everything that is an item's height and measures the menu it opens, with a row lit by the keyboard.
    pub fn measure_menus(&mut self, cx: &mut TestAppContext, window: AnyWindowHandle, draw: impl Fn(&mut TestAppContext, AnyWindowHandle)) {
        let mut items = VisualTestContext::from_window(window, cx).pointer_areas();
        items.retain(|a| (17. ..=58.).contains(&f32::from(a.size.height)) && a.size.width > px(100.));
        items.dedup();
        assert!(!items.is_empty(), "rows to right-click");
        for a in items {
            VisualTestContext::from_window(window, cx).simulate_mouse_down(a.center(), MouseButton::Right, Modifiers::default());
            VisualTestContext::from_window(window, cx).simulate_mouse_up(a.center(), MouseButton::Right, Modifiers::default());
            draw(cx, window);
            self.measure_open(cx, window, &format!("right-click at {:.0},{:.0}", f32::from(a.left()), f32::from(a.top())), &draw);
        }
    }

    /// Measures what a click opened, again with its first row lit, and closes it.
    fn measure_open(&mut self, cx: &mut TestAppContext, window: AnyWindowHandle, what: &str, draw: &impl Fn(&mut TestAppContext, AnyWindowHandle)) {
        self.measure(cx, window, what);
        VisualTestContext::from_window(window, cx).simulate_keystrokes("down");
        draw(cx, window);
        self.measure(cx, window, &format!("{what}, a row lit"));
        for _ in 0..2 {
            VisualTestContext::from_window(window, cx).simulate_keystrokes("escape");
            draw(cx, window);
        }
    }

    /// Fails with the list of what stood off the scale.
    pub fn assert_on_scale(self) {
        let off: Vec<String> = self.off.into_iter().map(|((h, r, w), at)| format!("OFF h {} r {} w {}: {}", h as f32 / 10., r as f32 / 10., w as f32 / 10., at.join(" | "))).collect();
        assert!(off.is_empty(), "\n{}", off.join("\n"));
    }
}
