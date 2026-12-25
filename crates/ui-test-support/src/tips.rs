//! docs/DESIGN.md "Tooltips" acted out over any neighbours: the first after 400 ms, the next at once, gone at once.

use gpui::{AnyWindowHandle, AppContext as _, Modifiers, Pixels, Point, TestAppContext, VisualTestContext};
use std::time::Duration;

/// Sweeps the pointer over `stops` (a place in the window and its tooltip's words) down and up again, and rests; `off`
/// is a place without a tooltip. `read` gives the tooltip of the frame drawn last, clearing what it read.
pub fn sweep(cx: &mut TestAppContext, window: AnyWindowHandle, stops: &[(Point<Pixels>, String)], off: Point<Pixels>, read: &dyn Fn(&mut TestAppContext) -> Option<String>) {
    let frame = |cx: &mut TestAppContext, ms: u64| {
        cx.executor().advance_clock(Duration::from_millis(ms));
        cx.run_until_parked();
        let _ = read(cx);
        cx.update_window(window, |_, w, cx| w.draw(cx).clear(cx)).unwrap();
        let shown = read(cx);
        assert_eq!(cx.update_window(window, |_, w, _| w.tooltip_shown()).unwrap(), shown.is_some(), "one tooltip at most, the one read: {shown:?}");
        shown
    };
    let to = |cx: &mut TestAppContext, p: Point<Pixels>| {
        VisualTestContext::from_window(window, cx).simulate_mouse_move(p, None, Modifiers::default());
        frame(cx, 0)
    };
    let cold = |cx: &mut TestAppContext, (p, text): &(Point<Pixels>, String)| {
        assert_eq!(to(cx, *p), None, "{text}: not in the hover's frame");
        for k in 1..=24 {
            assert_eq!(frame(cx, 16), None, "{text}: not {} ms after the pointer came", k * 16);
        }
        assert_eq!(frame(cx, 17).as_ref(), Some(text), "after 400 ms");
    };
    to(cx, off);
    frame(cx, 1000);
    cold(cx, &stops[0]);
    // (A quick sweep passes several rows between two frames too.)
    let back = stops.iter().rev().skip(1);
    for (k, (p, text)) in stops[1..].iter().chain(back).enumerate() {
        if k % 3 == 2 {
            VisualTestContext::from_window(window, cx).simulate_mouse_move(stops[k % stops.len()].0, None, Modifiers::default());
        }
        assert_eq!(to(cx, *p).as_ref(), Some(text), "the next one's in the hover's frame");
        cx.executor().advance_clock(Duration::from_millis(16));
    }
    let last = &stops[0].1;
    for k in 1..=60 {
        assert_eq!(frame(cx, 16).as_ref(), Some(last), "{} ms after the sweep stopped: only the resting one's", k * 16);
    }
    assert_eq!(to(cx, off), None, "gone in the frame after the pointer left");
    for _ in 0..12 {
        assert_eq!(frame(cx, 16), None, "it stays gone");
    }
    assert_eq!(to(cx, stops[1].0).as_ref(), Some(&stops[1].1), "at once within 300 ms");
    assert_eq!(to(cx, off), None);
    assert_eq!(frame(cx, 310), None);
    cold(cx, &stops[1]);
    to(cx, off);
    frame(cx, 1000);
}

/// A [`sweep`]'s `read` for tooltips drawn as `selector`, by the stop each is centred over.
pub fn by_place<'a>(window: AnyWindowHandle, selector: &'static str, stops: &'a [(Point<Pixels>, String)]) -> impl Fn(&mut TestAppContext) -> Option<String> + 'a {
    move |cx| {
        let tip = VisualTestContext::from_window(window, cx).debug_bounds(selector)?.center().x;
        stops.iter().min_by_key(|(p, _)| (f32::from(p.x - tip).abs() * 100.) as i64).map(|(_, text)| text.clone())
    }
}
