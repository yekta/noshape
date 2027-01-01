//! Room given back: the displays older builds kept in the document (an 8 MB document grew to 82 MB by being opened,
//! user 01-01; the app keeps them in its cache directory now) are taken out when the document is next saved, and the
//! file shrinks to what it holds. Never while it is being edited: a write stops it at once ([`Tidying::stop`]).

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use rusqlite::{Connection, InterruptHandle, OpenFlags};

use crate::error::Result;

/// The displays' metadata keys ("display:<tag>"), as a range.
const DISPLAYS: [&str; 2] = ["display:", "display;"];
/// Free room in the file worth rewriting it for.
const WORTH_BYTES: i64 = 1 << 20;
/// The most a document may hold for a rewrite as it closes, which the user waits for (about 0.3 s).
const AS_IT_CLOSES_BYTES: i64 = 64 << 20;
/// A write that began before a rewrite was announced has the file by then.
const ANNOUNCED_BEFORE: std::time::Duration = std::time::Duration::from_millis(50);

/// A document's rewrite under way on another thread, if any.
#[derive(Clone, Default)]
pub(crate) struct Tidying(Arc<parking_lot::Mutex<Option<Running>>>);

struct Running {
    handle: InterruptHandle,
    stopped: Arc<AtomicBool>,
}

impl Tidying {
    /// Ends the rewrite, if one runs: back once the file is free (the file stays as it was; a later save tidies it).
    pub(crate) fn stop(&self) {
        loop {
            {
                let running = self.0.lock();
                let Some(r) = running.as_ref() else { return };
                r.stopped.store(true, Ordering::Release);
                r.handle.interrupt();
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }

    /// Tidies the document at `path` over a connection of its own, if there is something to take out.
    pub(crate) fn run(&self, path: &Path) -> Result<()> {
        let conn = crate::connect(path, OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX)?;
        conn.busy_timeout(std::time::Duration::ZERO)?;
        remove_displays(&conn)?;
        if free_bytes(&conn)? < WORTH_BYTES {
            return Ok(());
        }
        let stopped = self.announce(&conn);
        std::thread::sleep(ANNOUNCED_BEFORE);
        self.rewrite(&conn, &stopped)
    }

    /// From here on a write stops the rewrite first.
    pub(crate) fn announce(&self, conn: &Connection) -> Arc<AtomicBool> {
        let stopped = Arc::new(AtomicBool::new(false));
        *self.0.lock() = Some(Running { handle: conn.get_interrupt_handle(), stopped: stopped.clone() });
        stopped
    }

    pub(crate) fn rewrite(&self, conn: &Connection, stopped: &AtomicBool) -> Result<()> {
        let done = if stopped.load(Ordering::Acquire) { Ok(()) } else { conn.execute_batch("VACUUM") };
        *self.0.lock() = None;
        Ok(done?)
    }
}

/// Tidies a document over the connection it is closing, unless that would hold the user up.
pub(crate) fn tidy_closing(conn: &Connection) -> Result<()> {
    conn.busy_timeout(std::time::Duration::ZERO)?;
    remove_displays(conn)?;
    let free = free_bytes(conn)?;
    if free >= WORTH_BYTES && pages(conn, "page_count")? - free <= AS_IT_CLOSES_BYTES {
        conn.execute_batch("VACUUM")?;
    }
    Ok(())
}

fn remove_displays(conn: &Connection) -> Result<()> {
    let any: bool = conn.query_row("SELECT EXISTS(SELECT 1 FROM meta WHERE key >= ?1 AND key < ?2)", DISPLAYS, |r| r.get(0))?;
    if any {
        conn.execute("DELETE FROM meta WHERE key >= ?1 AND key < ?2", DISPLAYS)?;
    }
    Ok(())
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
