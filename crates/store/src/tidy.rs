//! Room given back: the displays older builds kept in the document (an 8 MB document grew to 82 MB by being opened,
//! user 01-01; the app keeps them in its cache directory now) are taken out when the document is next saved, the states
//! later edits replaced are stored as differences ([`crate::older`]), and the file shrinks to what it holds. Never
//! while it is being edited: a write stops the rewrite at once ([`Tidying::stop`]).

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use rusqlite::{Connection, InterruptHandle, OpenFlags};

use crate::error::Result;

/// The displays' metadata keys ("display:<tag>"), as a range.
const DISPLAYS: [&str; 2] = ["display:", "display;"];
/// Free room in the file worth rewriting it for.
const WORTH_BYTES: i64 = 1 << 20;
/// The most a document may hold for a rewrite as it closes, which the user waits for (about 0.3 s).
const AS_IT_CLOSES_BYTES: i64 = 64 << 20;
/// How long the older states are gone through at a time, while the document is open and as it closes.
const SLICE: Duration = Duration::from_secs(2);
const SLICE_AS_IT_CLOSES: Duration = Duration::from_millis(250);
/// How long storing differences waits for an edit under way.
const WAITS_FOR_AN_EDIT: Duration = Duration::from_secs(1);
/// A write that began before a rewrite was announced has the file by then.
const ANNOUNCED_BEFORE: Duration = Duration::from_millis(50);

/// A document's tidying on another thread.
#[derive(Clone, Default)]
pub(crate) struct Tidying {
    /// The rewrite under way, if any.
    running: Arc<parking_lot::Mutex<Option<Running>>>,
    closing: Arc<AtomicBool>,
    /// Displays went and their room wasn't given back yet.
    displays_removed: Arc<AtomicBool>,
}

struct Running {
    handle: InterruptHandle,
    stopped: Arc<AtomicBool>,
}

impl Tidying {
    /// Ends the rewrite, if one runs: back once the file is free (the file stays as it was; a later save tidies it).
    pub(crate) fn stop(&self) {
        loop {
            {
                let running = self.running.lock();
                let Some(r) = running.as_ref() else { return };
                r.stopped.store(true, Ordering::Release);
                r.handle.interrupt();
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// The document is closing: no more older states are gone through.
    pub(crate) fn close(&self) {
        self.closing.store(true, Ordering::Release);
    }

    /// Tidies the document at `path` over a connection of its own for a while; true when there is more to do.
    pub(crate) fn run(&self, path: &Path) -> Result<bool> {
        let conn = own_connection(path)?;
        if remove_displays(&conn)? {
            self.displays_removed.store(true, Ordering::Release);
        }
        conn.busy_timeout(WAITS_FOR_AN_EDIT)?;
        if crate::older::store_differences(&conn, SLICE, &self.closing)? {
            return Ok(true);
        }
        self.give_room_back(&conn, self.displays_removed.load(Ordering::Acquire))?;
        self.displays_removed.store(false, Ordering::Release);
        Ok(false)
    }

    /// Takes the displays out of a copy of a document.
    pub(crate) fn remove_displays(&self, path: &Path) -> Result<()> {
        let conn = own_connection(path)?;
        let removed = remove_displays(&conn)?;
        self.give_room_back(&conn, removed)
    }

    fn give_room_back(&self, conn: &Connection, displays_removed: bool) -> Result<()> {
        if self.closing.load(Ordering::Acquire) || !is_worth_a_rewrite(conn, displays_removed)? {
            return Ok(());
        }
        conn.busy_timeout(Duration::ZERO)?;
        let stopped = self.announce(conn);
        std::thread::sleep(ANNOUNCED_BEFORE);
        self.rewrite(conn, &stopped)
    }

    /// From here on a write stops the rewrite first.
    pub(crate) fn announce(&self, conn: &Connection) -> Arc<AtomicBool> {
        let stopped = Arc::new(AtomicBool::new(false));
        *self.running.lock() = Some(Running { handle: conn.get_interrupt_handle(), stopped: stopped.clone() });
        stopped
    }

    pub(crate) fn rewrite(&self, conn: &Connection, stopped: &AtomicBool) -> Result<()> {
        let done = if stopped.load(Ordering::Acquire) { Ok(()) } else { conn.execute_batch("VACUUM") };
        *self.running.lock() = None;
        Ok(done?)
    }
}

/// Tidies a document over the connection it is closing, unless that would hold the user up.
pub(crate) fn tidy_closing(conn: &Connection) -> Result<()> {
    conn.busy_timeout(Duration::ZERO)?;
    let removed = remove_displays(conn)?;
    let more = crate::older::store_differences(conn, SLICE_AS_IT_CLOSES, &AtomicBool::new(false))?;
    if !more && is_worth_a_rewrite(conn, removed)? && held_bytes(conn)? <= AS_IT_CLOSES_BYTES {
        conn.execute_batch("VACUUM")?;
    }
    Ok(())
}

fn own_connection(path: &Path) -> Result<Connection> {
    let conn = crate::connect(path, OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX)?;
    conn.busy_timeout(Duration::ZERO)?;
    Ok(conn)
}

/// The next edits use the room differences free, so the file is rewritten for it only once it is half of what it holds.
fn is_worth_a_rewrite(conn: &Connection, displays_removed: bool) -> Result<bool> {
    let free = free_bytes(conn)?;
    Ok(free >= WORTH_BYTES && (displays_removed || free * 2 >= held_bytes(conn)?))
}

fn held_bytes(conn: &Connection) -> Result<i64> {
    Ok(pages(conn, "page_count")? - free_bytes(conn)?)
}

/// True when there were any.
fn remove_displays(conn: &Connection) -> Result<bool> {
    let any: bool = conn.query_row("SELECT EXISTS(SELECT 1 FROM meta WHERE key >= ?1 AND key < ?2)", DISPLAYS, |r| r.get(0))?;
    if any {
        conn.execute("DELETE FROM meta WHERE key >= ?1 AND key < ?2", DISPLAYS)?;
    }
    Ok(any)
}

fn free_bytes(conn: &Connection) -> Result<i64> {
    pages(conn, "freelist_count")
}

/// A page count of the file (`freelist_count`, `page_count`), in bytes.
fn pages(conn: &Connection, what: &str) -> Result<i64> {
    let count: i64 = conn.pragma_query_value(None, what, |r| r.get(0))?;
    let size: i64 = conn.pragma_query_value(None, "page_size", |r| r.get(0))?;
    Ok(count * size)
}
