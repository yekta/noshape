//! The update card: nothing while there's nothing to say, then each phase floating at the window's bottom centre
//! (wide and narrow windows), hidden for the session by its ✕; and a list of documents to reopen read once.

use super::{Phase, Updates, card, reopen_list};
use crate::workspace_tests::draw;
use crate::window_place::{OpenDocument, WindowPlace, open_documents, write_documents};
use gpui_kit::{AppContext as _, Bounds, IntoElement, ParentElement as _, Point, Render, Styled as _, TestAppContext, VisualTestContext, Window, WindowBounds, WindowOptions, div, px, size};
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

/// A window of its own whose root carries the dialogs, with the card in it.
fn window_with_the_card(cx: &mut TestAppContext) -> gpui_kit::AnyWindowHandle {
    let bounds = Bounds { origin: Point::default(), size: size(px(1000.), px(700.)) };
    cx.update(|cx| gpui_kit::open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, cx, |_, cx| cx.new(|_| Slot)).unwrap().0)
}

#[gpui::test]
fn a_failed_update_says_what_to_do_without_technical_text(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let w = window_with_the_card(cx);
    set(cx, Phase::Failed("noshape.zip: HTTP 503".into()));
    cx.update_window(w, |_, window, cx| window.draw(cx).clear(cx)).unwrap();
    place(w, "Update v0.4.21 wasn't installed. Restart Noshape to try again.", cx);
    let inks = cx.update_window(w, |_, window, _| window.painted_inks()).unwrap();
    assert!(inks.iter().all(|(text, ..)| !text.contains("HTTP")), "the reason belongs in the line's tooltip");
}

/// Where the window painted `text`.
fn place(w: gpui_kit::AnyWindowHandle, text: &str, cx: &mut TestAppContext) -> Bounds<gpui_kit::Pixels> {
    let inks = cx.update_window(w, |_, window, _| window.painted_inks()).unwrap();
    let found = inks.iter().find(|(t, ..)| t == text);
    found.unwrap_or_else(|| panic!("no {text:?} in {:?}", inks.iter().map(|(t, ..)| t).collect::<Vec<_>>())).1
}

#[gpui::test]
fn whats_new_reads_as_text_and_its_buttons_stand_in_it(cx: &mut TestAppContext) {
    if !noshape_ui_test_support::run_in_both_looks(module_path!(), "whats_new_reads_as_text_and_its_buttons_stand_in_it", crate::theme::set_dark) {
        return;
    }
    cx.update(gpui_kit::init);
    let w = window_with_the_card(cx);
    set(cx, Phase::Manual);
    cx.update(|cx| cx.global_mut::<Updates>().release.as_mut().unwrap().notes = "## Sketches\n- A slot is one outline.\n\n## Drawings\n- They open faster.".into());
    cx.update_window(w, |_, window, cx| super::whats_new(window, cx)).unwrap();
    draw(cx, w);
    let mut vcx = VisualTestContext::from_window(w, cx);
    let [body, close, page] = ["whats-new", "modal-cancel", "whats-new-page"].map(|id| vcx.debug_bounds(id).unwrap_or_else(|| panic!("{id} not drawn")));
    assert!(close.left() > page.right() && close.right() <= body.right(), "Close at {close:?}, the dialog's text in {body:?}");
    let [heading, line] = ["Sketches", "They open faster."].map(|t| place(w, t, cx));
    assert!(heading.left() < line.left(), "a list's words stand behind its heading's: {heading:?}, {line:?}");
    if noshape_ui::floating() {
        assert_eq!(place(w, "Release page", cx).left(), heading.left(), "the link starts where the text does");
    }
}

#[gpui::test]
fn in_the_new_look_the_cards_second_button_has_a_ground(cx: &mut TestAppContext) {
    if noshape_ui_test_support::run_in_each_theme(module_path!(), "in_the_new_look_the_cards_second_button_has_a_ground", crate::theme::set_dark).is_some() || !noshape_ui::floating() {
        return;
    }
    cx.update(gpui_kit::init);
    let w = window_with_the_card(cx);
    set(cx, Phase::Manual);
    draw(cx, w);
    let words = place(w, "What's new", cx).center();
    let (quads, scale) = cx.update_window(w, |_, window, _| (window.painted_quads(), window.scale_factor())).unwrap();
    let mut under: Vec<_> = quads.iter().filter(|q| q.bounds.contains(&words.scale(scale)) && q.background != gpui_kit::transparent_black().into()).collect();
    under.sort_by(|a, b| a.bounds.size.width.0.total_cmp(&b.bounds.size.width.0));
    assert!(under.len() >= 2, "the button and the card: {under:?}");
    assert_ne!(under[0].background, under[1].background, "the button looks like the card it is on");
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
    // Its screen is gone: onto one that is there (window_place_tests.rs has the rules).
    let far = Bounds { origin: gpui_kit::point(px(9000.), px(120.)), ..bounds };
    let lost = WindowPlace { screen: Some("gone".into()), bounds: WindowBounds::Windowed(far) };
    assert_eq!(reopened(cx, &lost), Bounds { origin: gpui_kit::point(px(1920. - 900.), px(120.)), ..bounds });
}

/// The settings the UI tests read are their own: another run's or an app's panel widths, columns and preferences on
/// the same machine made simulated clicks miss.
#[test]
fn ui_tests_have_their_own_settings_directory() {
    let dir = noshape_app_core::paths::config_dir();
    assert!(noshape_ui_test_support::is_not_the_users(&dir), "{dir:?} is the user's");
}
