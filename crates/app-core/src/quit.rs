//! Quitting waits for a change that is still being worked out and belongs in its document (the value an arrow was let
//! go at just before ✓): the windows say so, and after [`LIMIT`] the app quits without it.

use gpui_kit::*;
use std::rc::{Rc, Weak};
use std::time::Duration;

/// The longest a quit waits. A signal's own limit (quit_signals.rs) is 10 s.
pub const LIMIT: Duration = Duration::from_secs(7);
const LOOK_AGAIN: Duration = Duration::from_millis(20);

type Then = Box<dyn FnOnce(&mut App)>;

#[derive(Default)]
struct Quit {
    coming: Vec<Weak<()>>,
    then: Option<Then>,
}

impl Global for Quit {}

/// A change on its way, until dropped.
pub struct Coming {
    _held: Rc<()>,
}

pub fn coming(cx: &mut App) -> Coming {
    let held = Rc::new(());
    let quit = cx.default_global::<Quit>();
    quit.coming.retain(|c| c.strong_count() > 0);
    quit.coming.push(Rc::downgrade(&held));
    Coming { _held: held }
}

fn is_coming(cx: &App) -> bool {
    cx.try_global::<Quit>().is_some_and(|q| q.coming.iter().any(|c| c.strong_count() > 0))
}

/// The app quits once what is on its way is stored.
pub fn quit(cx: &mut App) {
    when_stored(cx, |cx| cx.quit());
}

/// Whether the app may end at once. If not, `then` runs once it may, as in [`when_stored`].
pub fn may_end(cx: &mut App, then: impl FnOnce(&mut App) + 'static) -> bool {
    if !is_coming(cx) {
        return true;
    }
    when_stored(cx, then);
    false
}

/// The Dock's Quit, logging out and shutting down end the app on a Mac without its own Quit: they wait as it does.
#[cfg(target_os = "macos")]
pub fn answer_the_system(cx: &App) {
    let cx = cx.to_async();
    gpui_macos::on_should_terminate(move || cx.update(|cx| may_end(cx, |_| gpui_macos::terminate_now())));
}

/// Runs `then` (it ends the app) at once, or when no change is on its way any more, at the latest after [`LIMIT`].
/// Asked again meanwhile, the newer `then` runs.
pub fn when_stored(cx: &mut App, then: impl FnOnce(&mut App) + 'static) {
    if !is_coming(cx) {
        return then(cx);
    }
    if cx.default_global::<Quit>().then.replace(Box::new(then)).is_some() {
        return;
    }
    cx.refresh_windows();
    cx.spawn(async move |cx| {
        let end = cx.background_executor().now() + LIMIT;
        while cx.background_executor().now() < end && cx.update(|cx| is_coming(cx)) {
            cx.background_executor().timer(LOOK_AGAIN).await;
        }
        cx.update(|cx| {
            if is_coming(cx) {
                log::warn!("quit: a change was still being worked out after {} s, quitting without it", LIMIT.as_secs());
            }
            if let Some(then) = cx.default_global::<Quit>().then.take() {
                then(cx);
            }
            cx.refresh_windows();
        });
    })
    .detach();
}

/// While a quit waits: "Saving…" over a window, which takes no more clicks.
pub fn waiting(cx: &App) -> Option<Div> {
    cx.try_global::<Quit>().filter(|q| q.then.is_some())?;
    let row = div().flex().items_center().gap(noshape_ui::between(7.)).px(noshape_ui::spaced(12.)).py(noshape_ui::spaced(8.)).bg(noshape_ui::role::form_fill());
    let note = noshape_ui::progress_note(row).child(noshape_ui::spinner(noshape_ui::t().progress.small)).child("Saving…");
    Some(div().absolute().inset_0().flex().items_center().justify_center().occlude().debug_selector(|| "quit-waits".into()).child(note))
}
