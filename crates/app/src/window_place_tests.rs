//! Where a document window opens: where the last one was, beside the open ones, always on a screen.

use super::{Follow, Followed, Places, SETTLED, Screen, WindowPlace, beside, follow, init, on_a_screen, place_new};
use gpui_kit::{AnyWindowHandle, App, AppContext as _, Bounds, Context, IntoElement, Pixels, Render, Subscription, Task, TestAppContext, Window, WindowBounds, WindowId, WindowOptions, div, point, px, size};
use std::path::PathBuf;

fn at(x: f32, y: f32, w: f32, h: f32) -> Bounds<Pixels> {
    Bounds { origin: point(px(x), px(y)), size: size(px(w), px(h)) }
}

/// A screen with a menu bar of 40 at its top.
fn screen(x: f32, w: f32, h: f32) -> Screen {
    Screen { all: at(x, 0., w, h), free: at(x, 40., w, h - 40.) }
}

#[test]
fn a_window_on_no_screen_is_moved_onto_one() {
    let (left, right) = (screen(0., 1920., 1080.), screen(1920., 2560., 1440.));
    let both = [left, right];
    for (what, own, on, screens, wanted) in [
        ("where it was", at(2000., 100., 900., 700.), Some(1), &both[..], (1, at(2000., 100., 900., 700.))),
        ("partly outside, its top in reach", at(-200., 900., 900., 700.), Some(0), &both[..], (0, at(-200., 900., 900., 700.))),
        ("across both", at(1000., 100., 2000., 900.), Some(0), &both[..], (0, at(1000., 100., 2000., 900.))),
        ("its screen is gone, its place is on another", at(300., 100., 900., 700.), None, &both[..1], (0, at(300., 100., 900., 700.))),
        ("its screen is gone", at(2000., 100., 900., 700.), None, &both[..1], (0, at(1020., 100., 900., 700.))),
        ("larger than the screen that is left", at(2000., 100., 2400., 1300.), None, &both[..1], (0, at(0., 40., 1920., 1040.))),
        ("its own screen has become smaller", at(100., 100., 2400., 1300.), Some(0), &both[..1], (0, at(0., 40., 1920., 1040.))),
        ("its top out of reach", at(100., -500., 900., 700.), Some(0), &both[..], (0, at(100., 40., 900., 700.))),
    ] {
        assert_eq!(on_a_screen(own, on, screens), Some(wanted), "{what}");
    }
    assert_eq!(on_a_screen(at(0., 0., 900., 700.), None, &[]), None, "no screen known");
}

#[test]
fn a_new_window_stands_beside_the_open_ones() {
    let free = screen(0., 1920., 1080.).free;
    let own = at(300., 120., 900., 700.);
    let step = px(40.);
    let points = |open: &[Bounds<Pixels>]| open.iter().map(|b| b.origin).collect::<Vec<_>>();
    assert_eq!(beside(own, &[], free, step), own, "none open");
    assert_eq!(beside(own, &points(&[at(50., 60., 900., 700.)]), free, step), own, "none open there");
    assert_eq!(beside(own, &points(&[own]), free, step), at(340., 160., 900., 700.));
    // At the screen's lower right corner the next one starts from its upper left one.
    let low = at(1000., 370., 900., 700.);
    assert_eq!(beside(low, &points(&[low]), free, step), at(0., 40., 900., 700.));
    // As big as the screen: smaller, still on it.
    assert_eq!(beside(free, &points(&[free]), free, step), at(40., 80., 1880., 1000.));
    // Twenty windows, each opened from the one before: no two at the same place, all on the screen.
    for first in [own, low, free] {
        let mut open = vec![first];
        while open.len() < 20 {
            let next = beside(*open.last().unwrap(), &points(&open), free, step);
            assert!(open.iter().all(|b| b.origin != next.origin), "{next:?} is exactly on another");
            assert!(next.origin.x >= free.origin.x && next.origin.y >= free.origin.y, "{next:?}");
            assert!(next.bottom_right().x <= free.bottom_right().x && next.bottom_right().y <= free.bottom_right().y, "{next:?} leaves the screen");
            open.push(next);
        }
    }
}

struct Page;
impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// Every new window opened at the default size, in the middle of the screen.
#[gpui::test]
fn a_new_window_opens_where_the_last_one_was(cx: &mut TestAppContext) {
    let dir = std::env::temp_dir().join(format!("noshape-window-place-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("document_window.json");
    let _ = std::fs::remove_file(&file);
    cx.update(gpui_kit::init);
    cx.update(|cx| init(file.clone(), cx));
    let usual = at(500., 200., 920., 680.);
    let open = |cx: &mut TestAppContext| -> AnyWindowHandle {
        cx.update(|cx| {
            let mut options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(usual)), ..Default::default() };
            place_new(&mut options, cx);
            let opened = options.window_bounds;
            cx.open_window(options, |window, cx| {
                follow(opened, window, cx);
                cx.new(|_| Page)
            })
            .unwrap()
            .into()
        })
    };
    let bounds = |cx: &mut TestAppContext, w: AnyWindowHandle| cx.update_window(w, |_, window, _| window.window_bounds().get_bounds()).unwrap();
    let first = open(cx);
    assert_eq!(bounds(cx, first), usual, "nothing saved: the default");
    cx.update_window(first, |_, window, _| window.activate_window()).unwrap();
    cx.simulate_window_resize(first, size(px(1000.), px(800.)));
    cx.executor().advance_clock(SETTLED * 2);
    cx.run_until_parked();
    let second = open(cx);
    let step = crate::ui::navbar_h();
    assert_eq!(bounds(cx, second), at(500. + step, 200. + step, 1000., 800.), "the first one's size, beside it");
    for w in [second, first] {
        cx.update_window(w, |_, window, _| window.remove_window()).unwrap();
    }
    cx.run_until_parked();
    // The next start reads the last window's place.
    let saved = WindowPlace::from_json(&serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap()).unwrap();
    assert_eq!(saved.bounds.get_bounds().size, size(px(1000.), px(800.)));
    cx.update(|cx| init(file.clone(), cx));
    let next = open(cx);
    assert_eq!(bounds(cx, next), saved.bounds.get_bounds());
    let _ = std::fs::remove_dir_all(dir);
}

/// A maximized window opens maximized again, a full screen one as the window it was; a second window beside it.
#[gpui::test]
fn a_maximized_window_opens_maximized_again(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let normal = at(300., 120., 900., 700.);
    cx.update(|cx| {
        let screen = cx.primary_display().and_then(|d| d.uuid().ok()).map(|id| id.to_string());
        let place = |bounds| WindowPlace { bounds, screen: screen.clone() };
        let new_at = |last: WindowBounds, open: bool, cx: &mut App| {
            let open = open.then(|| (WindowId::from(1), Followed { place: place(last), _follow: cx.new(|_| Follow { noting: Task::ready(()), _subs: std::array::from_fn(|_| Subscription::new(|| {})) }) }));
            cx.set_global(Places { file: PathBuf::new(), last: Some(place(last)), open: open.into_iter().collect() });
            let mut options = WindowOptions::default();
            place_new(&mut options, cx);
            options.window_bounds.unwrap()
        };
        assert_eq!(new_at(WindowBounds::Maximized(normal), false, cx), WindowBounds::Maximized(normal));
        assert_eq!(new_at(WindowBounds::Fullscreen(normal), false, cx), WindowBounds::Windowed(normal));
        let step = crate::ui::navbar_h();
        let beside = WindowBounds::Windowed(at(300. + step, 120. + step, 900., 700.));
        assert_eq!(new_at(WindowBounds::Maximized(normal), true, cx), beside);
    });
}
