//! The update card: nothing while there's nothing to say, then each phase floating at the window's bottom centre
//! (wide and narrow windows), hidden for the session by its ✕; and a list of documents to reopen read once.

use super::{Phase, Updates, card, reopen_list};
use crate::window_place::{OpenDocument, WindowPlace, open_documents, write_documents};
use gpui_kit::{AppContext as _, Bounds, IntoElement, ParentElement as _, Point, Render, Styled as _, TestAppContext, Window, WindowBounds, WindowOptions, div, px, size};
use noshape_update::Release;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

struct Slot;

impl Render for Slot {
    fn render(&mut self, window: &mut Window, cx: &mut gpui_kit::Context<Self>) -> impl IntoElement {
        div().size_full().relative().children(card(window, cx))
    }
}

fn set(cx: &mut TestAppContext, phase: Phase) {
    cx.update(|cx| {
        let release = Release { tag: "v0.4.21".into(), notes: "Faster fillets.".into(), page: "https://example.invalid/r".into(), assets: Vec::new() };
        cx.set_global(Updates { phase, release: Some(release), staged: None, progress: Arc::new((AtomicU64::new(0), AtomicU64::new(0))), failed: Vec::new(), dismissed: false });
    });
}

fn shows(cx: &mut TestAppContext, w: gpui_kit::AnyWindowHandle) -> bool {
    cx.update_window(w, |_, window, cx| card(window, cx).is_some()).unwrap()
}

#[gpui::test]
fn the_card_shows_each_phase_until_closed(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let open = |cx: &mut TestAppContext, width: f32| {
        let bounds = Bounds { origin: Point::default(), size: size(px(width), px(400.)) };
        cx.update(|cx| gpui_kit::open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, cx, |_, cx| cx.new(|_| Slot)).unwrap().0)
    };
    let (wide, narrow) = (open(cx, 1280.), open(cx, 360.));
    set(cx, Phase::Idle);
    assert!(!shows(cx, wide), "idle: no card");
    for phase in [Phase::Downloading, Phase::Ready, Phase::Manual, Phase::Failed("the signature doesn't match the file".into())] {
        set(cx, phase.clone());
        if phase == Phase::Downloading {
            cx.update(|cx| {
                let u = cx.global::<Updates>();
                u.progress.0.store(42, Ordering::Relaxed);
                u.progress.1.store(100, Ordering::Relaxed);
            });
        }
        for w in [wide, narrow] {
            assert!(shows(cx, w), "{phase:?}");
            // Drawn in the window (layout and paint of its parts).
            cx.update_window(w, |_, window, cx| window.draw(cx).clear(cx)).unwrap();
        }
    }
    // Its ✕: hidden until the next launch, whatever comes next.
    cx.update(|cx| cx.global_mut::<Updates>().dismissed = true);
    assert!(!shows(cx, wide));
    cx.update(|cx| cx.global_mut::<Updates>().phase = Phase::Ready);
    assert!(!shows(cx, narrow));
}

#[test]
fn the_reopen_list_is_read_once() {
    let dir = noshape_ui_test_support::test_dir("noshape-reopen");
    std::fs::create_dir_all(&dir).unwrap();
    let doc = dir.join("a.noshape");
    std::fs::write(&doc, "").unwrap();
    let list = dir.join("reopen.json");
    let bounds = Bounds { origin: gpui_kit::point(px(40.), px(60.)), size: size(px(900.), px(700.)) };
    let place = Some(WindowPlace { bounds: WindowBounds::Maximized(bounds), screen: Some("s".into()) });
    let open = |name: &str, place| OpenDocument { path: dir.join(name), place };
    std::fs::write(&list, write_documents(&[open("a.noshape", place.clone()), open("gone.noshape", None)])).unwrap();
    assert_eq!(reopen_list(&list), vec![open("a.noshape", place)], "documents that still exist, each with its window's place");
    assert!(!list.exists(), "read once");
    // The list of a version that wrote the paths alone.
    std::fs::write(&list, serde_json::to_vec(&[doc.display().to_string()]).unwrap()).unwrap();
    assert_eq!(reopen_list(&list), vec![open("a.noshape", None)]);
    let _ = std::fs::remove_dir_all(dir);
}

/// After an update every document's window came back at the default size in the middle of the screen.
#[gpui::test]
fn a_restart_keeps_each_windows_place(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let open = |cx: &mut TestAppContext, options: WindowOptions| -> gpui_kit::AnyWindowHandle { cx.update(|cx| gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| Slot)).unwrap().0) };
    let bounds = Bounds { origin: gpui_kit::point(px(300.), px(120.)), size: size(px(900.), px(700.)) };
    let first = open(cx, WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() });
    let doc = std::path::PathBuf::from("/tmp/a.noshape");
    cx.update(|cx| cx.set_global(crate::files::OpenDocs([(doc.clone(), first)].into_iter().collect())));
    let list = cx.update(|cx| write_documents(&open_documents(cx)));
    let docs = crate::window_place::read_documents(&list);
    assert_eq!(docs[0].path, doc);
    let place = docs[0].place.clone().expect("the window's place");
    let reopened = |cx: &mut TestAppContext, place: &WindowPlace| {
        let options = cx.update(|cx| {
            let mut options = WindowOptions::default();
            place.apply(&mut options, cx);
            options
        });
        let w = open(cx, options);
        cx.update_window(w, |_, window, _| window.window_bounds().get_bounds()).unwrap()
    };
    assert_eq!(reopened(cx, &place), bounds, "where it was");
    // Its screen is gone, or no longer reaches the window's top: the size stays, in the middle of the screen.
    let far = Bounds { origin: gpui_kit::point(px(9000.), px(120.)), ..bounds };
    for lost in [WindowPlace { screen: Some("gone".into()), ..place.clone() }, WindowPlace { bounds: WindowBounds::Windowed(far), ..place }] {
        let centred = cx.update(|cx| Bounds::centered(None, bounds.size, cx));
        assert_eq!(reopened(cx, &lost), centred, "{lost:?}");
    }
}

/// The settings the UI tests read are their own: another run's or an app's panel widths, columns and preferences on
/// the same machine made simulated clicks miss.
#[test]
fn ui_tests_have_their_own_settings_directory() {
    let dir = noshape_app_core::paths::config_dir();
    assert!(noshape_ui_test_support::is_not_the_users(&dir), "{dir:?} is the user's");
}
