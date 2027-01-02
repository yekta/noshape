//! Quitting commits every open document's pending edit (an assembly Insert session, the appearance editor's colour),
//! also while something else still holds the document (logout and shutdown quit the app the same way), and closes it.

use crate::doc_model::DocModel;
use gpui_kit::{AppContext as _, TestAppContext};
use noshape_app_core::quit::{coming, may_end, waiting, when_stored, LIMIT};
use noshape_model::Document;
use std::cell::Cell;
use std::rc::Rc;

#[gpui::test]
fn quitting_commits_a_pending_edit(cx: &mut TestAppContext) {
    let dir = noshape_ui_test_support::test_dir("noshape-quit-commit");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("q.noshape");
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
    let session = crate::session::Session::create(&path, Document::new()).unwrap();
    let tab = session.doc.tabs[0].id;
    let doc = cx.new(|_| DocModel::new(session));
    doc.update(cx, |d, cx| {
        d.edit_tab_deferred(tab, "Insert", cx, |c| {
            if let noshape_model::TabContent::PartStudio(ps) = c {
                ps.rollback = Some(0);
            }
        });
        assert!(d.has_pending());
    });
    let held = doc.clone();
    cx.quit();
    assert!(!held.read_with(cx, |d, _| d.has_pending()));
    // The process ends without dropping the document: quitting closed it, so nothing is left beside the file (lead P0
    // 11-22: -wal and -shm beside the user's documents).
    for ext in ["-wal", "-shm"] {
        assert!(!std::path::Path::new(&format!("{}{ext}", path.display())).exists(), "{ext} left beside the document");
    }
    let reopened = crate::session::Session::open(&path).unwrap();
    assert!(matches!(&reopened.doc.tab(tab).unwrap().content, noshape_model::TabContent::PartStudio(ps) if ps.rollback == Some(0)));
    drop((held, doc));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A document open without an edit waiting closes on quit too: no -wal or -shm left beside it (lead P0 11-22).
#[gpui::test]
fn quitting_closes_an_open_document(cx: &mut TestAppContext) {
    let dir = noshape_ui_test_support::test_dir("noshape-quit-close");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("c.noshape");
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
    let session = crate::session::Session::create(&path, Document::new()).unwrap();
    let doc = cx.new(|cx| {
        let mut d = DocModel::new(session);
        d.close_on_quit(cx);
        d
    });
    assert!(std::path::Path::new(&format!("{}-wal", path.display())).exists(), "open: the log is beside it");
    cx.quit();
    for ext in ["-wal", "-shm"] {
        assert!(!std::path::Path::new(&format!("{}{ext}", path.display())).exists(), "{ext} left beside the document");
    }
    drop(doc);
    let _ = std::fs::remove_dir_all(&dir);
}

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
    cx.executor().advance_clock(LIMIT / 100);
    assert_eq!(ran.get(), 1);
    assert!(cx.update(|cx| waiting(cx).is_none()));
}

#[gpui::test]
fn a_change_that_never_comes_holds_a_quit_no_longer_than_the_limit(cx: &mut TestAppContext) {
    let held = cx.update(coming);
    let (first, second) = (asked(cx), asked(cx));
    cx.executor().advance_clock(LIMIT / 2);
    assert_eq!((first.get(), second.get()), (0, 0));
    cx.executor().advance_clock(LIMIT / 2 + LIMIT / 100);
    assert_eq!((first.get(), second.get()), (0, 1), "the newer request, once");
    drop(held);
}

/// The system ends the app (on a Mac the Dock's Quit, logging out): at once, or told to once the change is stored.
#[gpui::test]
fn the_system_is_told_to_wait_for_a_change_on_its_way(cx: &mut TestAppContext) {
    let told = Rc::new(Cell::new(0));
    let ask = |cx: &mut TestAppContext| {
        let t = told.clone();
        cx.update(|cx| may_end(cx, move |_| t.set(t.get() + 1)))
    };
    assert!(ask(cx), "nothing on its way");
    let held = cx.update(coming);
    assert!(!ask(cx));
    cx.executor().advance_clock(LIMIT / 2);
    assert_eq!(told.get(), 0);
    drop(held);
    cx.executor().advance_clock(LIMIT / 100);
    assert_eq!(told.get(), 1, "once, and only after it was asked to wait");
    assert!(ask(cx));
}

/// Each window's views keep what is theirs as that window closes, the others' as the app ends, once each, and before the
/// documents are closed.
#[gpui::test]
fn what_a_view_keeps_goes_in_before_its_document_closes(cx: &mut TestAppContext) {
    struct Kept;
    impl gpui_kit::Render for Kept {
        fn render(&mut self, _: &mut gpui_kit::Window, _: &mut gpui_kit::Context<Self>) -> impl gpui_kit::IntoElement {
            gpui_kit::div()
        }
    }
    let path = noshape_ui_test_support::test_dir("noshape-quit-leaving").join("l.noshape");
    let session = crate::session::Session::create(&path, Document::new()).unwrap();
    let doc = cx.new(|cx| {
        let mut d = DocModel::new(session);
        d.close_on_quit(cx);
        d
    });
    let tab = doc.read_with(cx, |d, _| d.session.doc.tabs[0].id);
    let said = Rc::new(std::cell::RefCell::new(Vec::new()));
    let [first, _second] = ["first", "second"].map(|name| {
        let (said, doc) = (said.clone(), doc.clone());
        cx.add_window(move |window, cx| {
            noshape_app_core::quit::before_leaving(window, cx, move |_: &mut Kept, _, cx| {
                said.borrow_mut().push(name);
                doc.update(cx, |d, cx| d.edit_studio(tab, name, cx, |ps| ps.rollback = Some(name.len())));
            });
            Kept
        })
    });
    first.update(cx, |_, window, _| window.remove_window()).unwrap();
    assert_eq!(*said.borrow(), ["first"]);
    cx.quit();
    assert_eq!(*said.borrow(), ["first", "second"]);
    drop(doc);
    let stored = crate::session::Session::open(&path).unwrap();
    assert!(matches!(&stored.doc.tab(tab).unwrap().content, noshape_model::TabContent::PartStudio(ps) if ps.rollback == Some("second".len())));
}
