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
        let mut waited = Duration::ZERO;
        while waited < LIMIT && cx.update(|cx| is_coming(cx)) {
            cx.background_executor().timer(LOOK_AGAIN).await;
            waited += LOOK_AGAIN;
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
    let row = div().flex().items_center().gap(noshape_ui::between(7.)).px(noshape_ui::spaced(12.)).py(noshape_ui::spaced(8.)).bg(crate::theme::p().dialog_bg);
    let note = noshape_ui::progress_note(row).child(noshape_ui::spinner(noshape_ui::t().progress.small)).child("Saving…");
    Some(div().absolute().inset_0().flex().items_center().justify_center().occlude().debug_selector(|| "quit-waits".into()).child(note))
}

#[cfg(test)]
mod tests {
    use super::{coming, waiting, when_stored, LIMIT, LOOK_AGAIN};
    use gpui_kit::TestAppContext;
    use std::cell::Cell;
    use std::rc::Rc;

    fn asked(cx: &mut TestAppContext) -> Rc<Cell<u32>> {
        let ran = Rc::new(Cell::new(0));
        let r = ran.clone();
        cx.update(|cx| when_stored(cx, move |_| r.set(r.get() + 1)));
        ran
    }

    #[gpui::test]
    fn nothing_on_its_way_quits_at_once(cx: &mut TestAppContext) {
        drop(cx.update(coming));
        assert_eq!(asked(cx).get(), 1);
        assert!(cx.update(|cx| waiting(cx).is_none()));
    }

    #[gpui::test]
    fn a_quit_waits_for_every_change_on_its_way(cx: &mut TestAppContext) {
        let (a, b) = cx.update(|cx| (coming(cx), coming(cx)));
        let ran = asked(cx);
        cx.executor().advance_clock(LIMIT / 4);
        drop(a);
        cx.executor().advance_clock(LIMIT / 4);
        assert_eq!(ran.get(), 0);
        assert!(cx.update(|cx| waiting(cx).is_some()), "said meanwhile");
        drop(b);
        cx.executor().advance_clock(LOOK_AGAIN);
        assert_eq!(ran.get(), 1);
        assert!(cx.update(|cx| waiting(cx).is_none()));
    }

    #[gpui::test]
    fn a_change_that_never_comes_holds_a_quit_no_longer_than_the_limit(cx: &mut TestAppContext) {
        let held = cx.update(coming);
        let (first, second) = (asked(cx), asked(cx));
        cx.executor().advance_clock(LIMIT / 2);
        assert_eq!((first.get(), second.get()), (0, 0));
        cx.executor().advance_clock(LIMIT / 2 + LOOK_AGAIN * 2);
        assert_eq!((first.get(), second.get()), (0, 1), "the newer request, once");
        drop(held);
    }
}
