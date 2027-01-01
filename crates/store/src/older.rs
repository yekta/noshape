//! Older states kept as what changed: a tab's state that a later edit replaced is stored as its difference from a
//! whole state of the same tab, so an edit adds what it changed, not the tab again (an 8 MB document grew 1.3 MB with
//! every edit, user 01-01). A difference's base is always whole, and the file itself refuses to delete or change it
//! while a difference needs it. What every workspace and version shows stays whole, as does the state before the last
//! edit (for Undo). Releases that don't know differences open and save such a document; going back to an older state
//! in one of them is refused with a message.

use std::collections::{HashMap, HashSet};
use std::io::{Read as _, Write as _};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

use crate::document::{decoded, put_blob, whole_blob};
use crate::manifest::{self, Manifest};
use crate::{BlobHash, Result, StoreError};

/// `older_states`: a state as its difference from `base`. `key_states`: the whole state a tab's next differences are
/// from. `older_manifests`: the points of the history with a state kept as a difference (one of them).
const TABLES: &str = r#"
CREATE TABLE IF NOT EXISTS older_states (
    hash BLOB PRIMARY KEY,
    size INTEGER NOT NULL,
    base BLOB NOT NULL,
    data BLOB NOT NULL
);
CREATE INDEX IF NOT EXISTS older_states_base ON older_states(base);
CREATE TABLE IF NOT EXISTS key_states (name TEXT PRIMARY KEY, hash BLOB NOT NULL) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS older_manifests (manifest BLOB PRIMARY KEY, state BLOB NOT NULL) WITHOUT ROWID;
CREATE TRIGGER IF NOT EXISTS base_not_deleted BEFORE DELETE ON blobs
    WHEN EXISTS (SELECT 1 FROM older_states WHERE base = OLD.hash)
    BEGIN SELECT RAISE(ABORT, 'older states of the document need this one'); END;
CREATE TRIGGER IF NOT EXISTS base_not_changed BEFORE UPDATE ON blobs
    WHEN EXISTS (SELECT 1 FROM older_states WHERE base = OLD.hash)
    BEGIN SELECT RAISE(ABORT, 'older states of the document need this one'); END;
CREATE TRIGGER IF NOT EXISTS older_state_not_restored BEFORE INSERT ON microversions
    WHEN EXISTS (SELECT 1 FROM older_manifests o WHERE o.manifest = NEW.manifest
        AND NOT EXISTS (SELECT 1 FROM blobs WHERE hash = o.state))
    BEGIN SELECT RAISE(ABORT, 'this earlier state needs a newer version of Noshape'); END;
CREATE TRIGGER IF NOT EXISTS older_state_not_branched BEFORE INSERT ON branches
    WHEN EXISTS (SELECT 1 FROM microversions m JOIN older_manifests o ON o.manifest = m.manifest WHERE m.id = NEW.head
        AND NOT EXISTS (SELECT 1 FROM blobs WHERE hash = o.state))
    BEGIN SELECT RAISE(ABORT, 'this earlier state needs a newer version of Noshape'); END;
CREATE TRIGGER IF NOT EXISTS older_state_not_versioned BEFORE INSERT ON versions
    WHEN EXISTS (SELECT 1 FROM microversions m JOIN older_manifests o ON o.manifest = m.manifest WHERE m.id = NEW.microversion
        AND NOT EXISTS (SELECT 1 FROM blobs WHERE hash = o.state))
    BEGIN SELECT RAISE(ABORT, 'this earlier state needs a newer version of Noshape'); END;
"#;

/// The metadata key of how far the history has been gone through (a microversion's `seq`).
const DONE: &str = "older_states_done";
/// Stored bytes from which a difference is worth its row.
const SMALLEST: usize = 2 << 10;
/// Raw bytes up to which one is made: it takes several times that in memory.
const LARGEST: i64 = 256 << 20;
const LEVEL: i32 = 3;

/// The file has states kept as differences.
fn any(conn: &Connection) -> Result<bool> {
    Ok(conn.prepare_cached("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'older_manifests'")?.exists([])?)
}

fn is_whole(conn: &Connection, hash: BlobHash) -> Result<bool> {
    Ok(conn.prepare_cached("SELECT 1 FROM blobs WHERE hash = ?1")?.exists([hash])?)
}

/// A state kept as a difference. [`StoreError::DamagedState`] when it can't be made from it any more.
pub(crate) fn read(conn: &Connection, hash: BlobHash) -> Result<Option<Vec<u8>>> {
    if !any(conn)? {
        return Ok(None);
    }
    let mut stmt = conn.prepare_cached(
        "SELECT o.size, o.data, o.base, b.size, b.codec, b.data FROM older_states o LEFT JOIN blobs b ON b.hash = o.base WHERE o.hash = ?1",
    )?;
    let mut rows = stmt.query([hash])?;
    let Some(row) = rows.next()? else { return Ok(None) };
    let damaged = || StoreError::DamagedState(hash);
    let size: i64 = row.get(0)?;
    let base: BlobHash = row.get(2).map_err(|_| damaged())?;
    let whole = match row.get::<_, Option<i64>>(3)? {
        Some(s) => decoded(base, s, row.get(4)?, row.get_ref(5)?.as_blob().map_err(rusqlite::Error::from)?).map_err(|_| damaged())?,
        None => return Err(damaged()),
    };
    let difference = row.get_ref(1)?.as_blob().map_err(rusqlite::Error::from)?;
    let state = applied(&whole, difference, size).ok().filter(|s| BlobHash::of(s) == hash);
    state.map(Some).ok_or_else(damaged)
}

/// The state is whole again: its difference goes.
pub(crate) fn forget(conn: &Connection, hash: BlobHash) -> Result<()> {
    if any(conn)? {
        conn.prepare_cached("DELETE FROM older_states WHERE hash = ?1")?.execute([hash])?;
    }
    Ok(())
}

/// Every state of `manifest` stored whole, before a workspace or a version shows it.
pub(crate) fn make_whole(conn: &Connection, manifest: &Manifest) -> Result<()> {
    if !any(conn)? {
        return Ok(());
    }
    for &hash in manifest.values() {
        if !is_whole(conn, hash)?
            && let Some(state) = read(conn, hash)?
        {
            put_blob(conn, &state)?;
        }
    }
    Ok(())
}

/// [`make_whole`] for a state of the history that is to be shown again: an error where part of it can't be read.
pub(crate) fn make_shown(conn: &Connection, manifest: &Manifest) -> Result<()> {
    make_whole(conn, manifest)?;
    if !any(conn)? {
        return Ok(());
    }
    for &hash in manifest.values() {
        if !is_whole(conn, hash)? {
            return Err(StoreError::DamagedState(hash));
        }
    }
    Ok(())
}

/// What turns `base` into `state`.
fn difference(base: &[u8], state: &[u8]) -> std::io::Result<Vec<u8>> {
    let mut e = zstd::stream::write::Encoder::with_ref_prefix(Vec::new(), LEVEL, base)?;
    e.window_log(window_log(base.len() + state.len()))?;
    e.long_distance_matching(true)?;
    e.set_pledged_src_size(Some(state.len() as u64))?;
    e.write_all(state)?;
    e.finish()
}

fn applied(base: &[u8], difference: &[u8], size: i64) -> std::io::Result<Vec<u8>> {
    let mut d = zstd::stream::read::Decoder::with_ref_prefix(difference, base)?;
    d.window_log_max(window_log(LARGEST as usize * 2))?;
    let mut out = Vec::with_capacity(size.clamp(0, LARGEST) as usize);
    d.by_ref().take(size as u64 + 1).read_to_end(&mut out)?;
    Ok(out)
}

/// A window that reaches from the end of a state back to the start of its base.
fn window_log(bytes: usize) -> u32 {
    bytes.max(1 << 10).next_power_of_two().trailing_zeros()
}

/// Goes on through the history for about `time`, storing the states later edits replaced as differences; true when there
/// is more to do. Everything found is written in one transaction at the end, so stopping it, or a crash, loses nothing.
pub(crate) fn store_differences(conn: &Connection, time: Duration, stop: &AtomicBool) -> Result<bool> {
    let started = Instant::now();
    let done = done(conn)?;
    let steps = steps_after(conn, done)?;
    if steps.is_empty() {
        return Ok(false);
    }
    let mut work = Work::new(conn)?;
    let mut through = done;
    let mut ended_early = false;
    'steps: for step in &steps {
        for (name, hash) in replaced(conn, step)? {
            if stop.load(Ordering::Acquire) || (work.any && started.elapsed() >= time) {
                ended_early = true;
                break 'steps;
            }
            work.consider(&name, hash)?;
        }
        through = step.seq;
    }
    let tx = rusqlite::Transaction::new_unchecked(conn, TransactionBehavior::Immediate)?;
    // Another process went through them meanwhile.
    if self::done(&tx)? != done {
        return Ok(true);
    }
    work.write(&tx)?;
    tx.prepare_cached("INSERT OR REPLACE INTO meta (key, value) VALUES (?1, ?2)")?.execute(params![DONE, through.to_string().into_bytes()])?;
    tx.commit()?;
    Ok(ended_early)
}

fn done(conn: &Connection) -> Result<i64> {
    let v: Option<Vec<u8>> = conn.prepare_cached("SELECT value FROM meta WHERE key = ?1")?.query_row([DONE], |r| r.get(0)).optional()?;
    Ok(v.and_then(|v| std::str::from_utf8(&v).ok()?.parse().ok()).unwrap_or(0))
}

/// A point of the history and the one before it, by their manifests.
struct Step {
    seq: i64,
    manifest: BlobHash,
    before: Option<BlobHash>,
}

/// The history after `done` but for its last edit: what that one replaced stays whole, so Undo is as quick as it was.
fn steps_after(conn: &Connection, done: i64) -> Result<Vec<Step>> {
    let mut stmt = conn.prepare_cached(
        "SELECT m.seq, m.manifest, p.manifest FROM microversions m LEFT JOIN microversions p ON p.id = m.parent1
         WHERE m.seq > ?1 AND m.seq < (SELECT MAX(seq) FROM microversions) ORDER BY m.seq",
    )?;
    let rows = stmt.query_map([done], |r| Ok(Step { seq: r.get(0)?, manifest: r.get(1)?, before: r.get(2)? }))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// What every workspace's head (a deleted one's too: it can be restored) and every version shows.
fn shown(conn: &Connection) -> Result<Vec<Manifest>> {
    let hashes: Vec<BlobHash> = conn
        .prepare_cached("SELECT DISTINCT manifest FROM microversions WHERE id IN (SELECT head FROM branches UNION SELECT microversion FROM versions)")?
        .query_map([], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let mut manifests = Vec::with_capacity(hashes.len());
    for hash in hashes {
        manifests.extend(manifest_of(conn, hash)?);
    }
    Ok(manifests)
}

/// The names a step changed or removed, with what they held before. Nothing for a damaged manifest.
fn replaced(conn: &Connection, step: &Step) -> Result<Vec<(String, BlobHash)>> {
    let Some(before) = step.before.filter(|b| *b != step.manifest) else { return Ok(Vec::new()) };
    let (Some(before), Some(now)) = (manifest_of(conn, before)?, manifest_of(conn, step.manifest)?) else { return Ok(Vec::new()) };
    Ok(before.into_iter().filter(|(name, hash)| now.get(name) != Some(hash)).collect())
}

fn manifest_of(conn: &Connection, hash: BlobHash) -> Result<Option<Manifest>> {
    Ok(whole_blob(conn, hash).ok().flatten().and_then(|b| manifest::decode(&b).ok()))
}

/// The whole state a tab's differences are from.
struct Key {
    hash: BlobHash,
    raw: Option<Vec<u8>>,
    /// Stored bytes of the state and of the differences from it.
    size: usize,
    differences: usize,
}

struct Difference {
    hash: BlobHash,
    base: BlobHash,
    size: usize,
    data: Vec<u8>,
}

struct Work<'c> {
    conn: &'c Connection,
    /// States that stay whole: shown somewhere, or a difference's base.
    kept: HashSet<BlobHash>,
    keys: HashMap<String, Key>,
    differences: Vec<Difference>,
    found: HashSet<BlobHash>,
    /// A state was compared.
    any: bool,
}

impl<'c> Work<'c> {
    fn new(conn: &'c Connection) -> Result<Self> {
        let kept = shown(conn)?.iter().flat_map(|m| m.values().copied()).collect();
        let mut w = Self { conn, kept, keys: HashMap::new(), differences: Vec::new(), found: HashSet::new(), any: false };
        if any(conn)? {
            let mut stmt = conn.prepare("SELECT DISTINCT base FROM older_states UNION SELECT hash FROM key_states")?;
            // (A damaged row names no state.)
            w.kept.extend(stmt.query_map([], |r| Ok(r.get::<_, BlobHash>(0).ok()))?.collect::<rusqlite::Result<Vec<_>>>()?.into_iter().flatten());
        }
        Ok(w)
    }

    fn stored_size(&self, hash: BlobHash) -> Result<Option<(i64, usize)>> {
        Ok(self.conn.prepare_cached("SELECT size, length(data) FROM blobs WHERE hash = ?1")?.query_row([hash], |r| Ok((r.get(0)?, r.get::<_, i64>(1)? as usize))).optional()?)
    }

    /// The key `name`'s differences are from so far, from the file the first time.
    fn key(&mut self, name: &str) -> Result<Option<&mut Key>> {
        if !self.keys.contains_key(name) && any(self.conn)? {
            let hash: Option<BlobHash> = self.conn.prepare_cached("SELECT hash FROM key_states WHERE name = ?1")?.query_row([name], |r| r.get(0)).optional()?;
            if let Some(hash) = hash
                && let Some((_, size)) = self.stored_size(hash)?
            {
                let differences: i64 = self.conn.prepare_cached("SELECT COALESCE(SUM(length(data)), 0) FROM older_states WHERE base = ?1")?.query_row([hash], |r| r.get(0))?;
                self.keys.insert(name.to_string(), Key { hash, raw: None, size, differences: differences as usize });
            }
        }
        Ok(self.keys.get_mut(name))
    }

    /// A state of `name` that a later edit replaced: a difference from now on, or the key of the next ones.
    fn consider(&mut self, name: &str, hash: BlobHash) -> Result<()> {
        if self.kept.contains(&hash) || self.found.contains(&hash) {
            return Ok(());
        }
        let Some((raw_size, stored)) = self.stored_size(hash)? else { return Ok(()) };
        if stored < SMALLEST || raw_size > LARGEST {
            return Ok(());
        }
        let Ok(Some(state)) = whole_blob(self.conn, hash) else { return Ok(()) };
        self.any = true;
        let conn = self.conn;
        if let Some(key) = self.key(name)?
            && key.differences < key.size
        {
            if key.raw.is_none() {
                key.raw = whole_blob(conn, key.hash).ok().flatten();
            }
            if let Some(base) = &key.raw {
                let data = difference(base, &state)?;
                let same = data.len() < stored / 2 && applied(base, &data, raw_size).is_ok_and(|s| s == state);
                if same {
                    key.differences += data.len();
                    let base = key.hash;
                    self.differences.push(Difference { hash, base, size: state.len(), data });
                    self.found.insert(hash);
                    return Ok(());
                }
            }
        }
        self.kept.insert(hash);
        self.keys.insert(name.to_string(), Key { hash, raw: Some(state), size: stored, differences: 0 });
        Ok(())
    }

    fn write(&self, tx: &Connection) -> Result<()> {
        if self.keys.is_empty() && !any(tx)? {
            return Ok(());
        }
        tx.execute_batch(TABLES)?;
        let mut shown_now = HashSet::new();
        for m in shown(tx)? {
            make_whole(tx, &m)?;
            shown_now.extend(m.values().copied());
        }
        for (name, key) in &self.keys {
            tx.prepare_cached("INSERT OR REPLACE INTO key_states (name, hash) VALUES (?1, ?2)")?.execute(params![name, key.hash])?;
        }
        for d in &self.differences {
            if shown_now.contains(&d.hash) || !is_whole(tx, d.base)? {
                continue;
            }
            tx.prepare_cached("INSERT OR REPLACE INTO older_states (hash, size, base, data) VALUES (?1, ?2, ?3, ?4)")?.execute(params![d.hash, d.size as i64, d.base, d.data])?;
            tx.prepare_cached("DELETE FROM blobs WHERE hash = ?1")?.execute([d.hash])?;
        }
        mark_points(tx)
    }
}

/// Notes one difference of every point of the history that has one: an older release refuses to go back to those.
fn mark_points(tx: &Connection) -> Result<()> {
    // A noted state that is whole again says nothing about the point's others. (One that is lost stays noted.)
    tx.execute("DELETE FROM older_manifests WHERE state IN (SELECT hash FROM blobs)", [])?;
    let points: Vec<BlobHash> = tx
        .prepare_cached("SELECT DISTINCT manifest FROM microversions WHERE manifest NOT IN (SELECT manifest FROM older_manifests)")?
        .query_map([], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    for point in points {
        let Some(m) = manifest_of(tx, point)? else { continue };
        for state in m.values() {
            if tx.prepare_cached("SELECT 1 FROM older_states WHERE hash = ?1")?.exists([state])? {
                tx.prepare_cached("INSERT INTO older_manifests (manifest, state) VALUES (?1, ?2)")?.execute(params![point, state])?;
                break;
            }
        }
    }
    Ok(())
}

/// What the states kept as differences take ([`crate::Document::stats`]).
#[derive(Default)]
pub(crate) struct Stored {
    pub states: u64,
    pub raw_bytes: u64,
    pub stored_bytes: u64,
}

pub(crate) fn stored(conn: &Connection) -> Result<Stored> {
    if !any(conn)? {
        return Ok(Stored::default());
    }
    Ok(conn.query_row("SELECT COUNT(*), COALESCE(SUM(size), 0), COALESCE(SUM(length(data)), 0) FROM older_states", [], |r| {
        Ok(Stored { states: r.get::<_, i64>(0)? as u64, raw_bytes: r.get::<_, i64>(1)? as u64, stored_bytes: r.get::<_, i64>(2)? as u64 })
    })?)
}
