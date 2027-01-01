//! Older states kept as what changed ([`crate::older`]): nothing of the history is lost, whatever happens meanwhile.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use rusqlite::{Connection, OpenFlags};

use crate::tests::TempDir;
use crate::*;

const LONG: Duration = Duration::from_secs(600);

/// A tab that compresses to about a third (`seed` decides what it holds), with `name` in the middle.
fn tab(seed: u64, name: &str) -> Vec<u8> {
    let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut out = String::new();
    for i in 0..6000 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        out.push_str(&format!("{{\"id\":{i},\"x\":{}}}", x % 100_000_000));
        if i == 3000 {
            out.push_str(name);
        }
    }
    out.into_bytes()
}

/// What every point of the history holds, every workspace's (a deleted one's too).
fn all(d: &Document) -> BTreeMap<MicroversionId, BTreeMap<String, Vec<u8>>> {
    let conn = open_raw(d.path());
    let mut points = conn.prepare("SELECT id FROM microversions").unwrap();
    points.query_map([], |r| r.get(0)).unwrap().map(|id| id.unwrap()).map(|id| (id, d.read_all(id).unwrap())).collect()
}

fn open_raw(path: &Path) -> Connection {
    connect(path, OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX).unwrap()
}

fn count(conn: &Connection, sql: &str) -> i64 {
    conn.query_row(sql, [], |r| r.get(0)).unwrap()
}

fn store_all(conn: &Connection) {
    while crate::older::store_differences(conn, LONG, &AtomicBool::new(false)).unwrap() {}
}

/// A document with `edits` renames in one tab, as a release without differences leaves it (every state whole).
fn edited(path: &Path, edits: usize) -> (Document, BranchId) {
    let mut d = Document::create(path, &[("tab/a", tab(1, "Part 1").as_slice()), ("tab/b", tab(2, "b").as_slice())]).unwrap();
    d.keep_log();
    let main = d.default_branch().unwrap();
    for i in 0..edits {
        d.commit(main, &[("tab/a", Some(&tab(1, &format!("Renamed {i}"))))], "Rename part").unwrap();
    }
    (d, main)
}

/// Hundreds of edits, a version, a second workspace (edited, merged) and a deleted one: every entry of the history
/// reads as before, in the document and in a copy, and an edit adds what it changed.
#[test]
fn every_entry_reads_as_before_and_an_edit_adds_what_it_changed() {
    let dir = TempDir::new();
    let (path, copy) = (dir.file("doc.noshape"), dir.file("copy.noshape"));
    let (mut d, main) = edited(&path, 150);
    let middle = d.history(main).unwrap()[70].id;
    d.create_version(middle, "V1", "").unwrap();
    let side = d.create_branch(middle, "Side").unwrap();
    let gone = d.create_branch(middle, "Gone").unwrap();
    for i in 0..20 {
        d.commit(side, &[("tab/b", Some(&tab(2, &format!("side {i}"))))], "Side").unwrap();
        d.commit(gone, &[("tab/b", Some(&tab(2, &format!("gone {i}"))))], "Gone").unwrap();
    }
    d.delete_branch(gone).unwrap();
    d.merge(side, main, take_theirs).unwrap();
    for i in 0..100 {
        d.commit(main, &[("tab/a", Some(&tab(1, &format!("After {i}"))))], "Rename part").unwrap();
    }
    let before = all(&d);
    let whole = d.stats().unwrap();
    let conn = open_raw(&path);
    store_all(&conn);
    let stats = d.stats().unwrap();
    assert!(stats.stored_bytes * 20 < whole.stored_bytes, "{} -> {}", whole.stored_bytes, stats.stored_bytes);
    assert_eq!((stats.blobs, stats.raw_bytes), (whole.blobs, whole.raw_bytes), "no state is gone");
    assert!(count(&conn, "SELECT COUNT(*) FROM older_states") > 250);
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM older_states o WHERE NOT EXISTS (SELECT 1 FROM blobs WHERE hash = o.base)"), 0);
    drop(conn);
    assert!(all(&d) == before, "the open document reads on");
    d.backup_to(&copy).unwrap();
    drop(d);
    for p in [&path, &copy] {
        assert!(all(&Document::open(p).unwrap()) == before, "{}", p.display());
    }
    // (What the file holds: under a megabyte of free room stays in it for the next edits.)
    let held = || {
        let conn = open_raw(&path);
        (count(&conn, "SELECT page_count FROM pragma_page_count") - count(&conn, "SELECT freelist_count FROM pragma_freelist_count"))
            * count(&conn, "SELECT page_size FROM pragma_page_size")
    };
    let size = held();
    let mut d = Document::open(&path).unwrap();
    d.keep_log();
    for i in 0..10 {
        d.commit(main, &[("tab/a", Some(&tab(1, &format!("Again {i}"))))], "Rename part").unwrap();
    }
    drop(d);
    let one = zstd::bulk::compress(&tab(1, "x"), 3).unwrap().len() as i64;
    let grown = held() - size;
    assert!(grown < one * 2, "ten edits added {grown}, one state is {one}");
}

/// Undo, redo, going back to an old entry, a version and a workspace of one: each has its states whole again.
#[test]
fn an_older_state_shown_again_is_whole_again() {
    let dir = TempDir::new();
    let (mut d, main) = edited(&dir.file("doc.noshape"), 12);
    let history: Vec<_> = d.history(main).unwrap().into_iter().map(|m| m.id).collect();
    let before = all(&d);
    let conn = open_raw(d.path());
    store_all(&conn);
    let whole = |hash: BlobHash| conn.prepare("SELECT 1 FROM blobs WHERE hash = ?1").unwrap().exists([hash]).unwrap();
    let hash = |d: &Document, mv| d.manifest(mv).unwrap()["tab/a"];
    let old: Vec<_> = history.iter().filter(|m| !whole(hash(&d, **m))).copied().collect();
    assert!(old.len() >= 9, "{}", old.len());
    let mut undo = UndoStack::from_history(&d, main, 100).unwrap();
    for _ in 0..8 {
        assert!(undo.undo(&mut d).unwrap().is_some());
        assert!(whole(hash(&d, d.head(main).unwrap())));
    }
    assert!(d.read(d.head(main).unwrap(), "tab/a").unwrap() == Some(tab(1, "Renamed 3")));
    for _ in 0..8 {
        assert!(undo.redo(&mut d).unwrap().is_some());
    }
    assert!(d.read(d.head(main).unwrap(), "tab/a").unwrap() == Some(tab(1, "Renamed 11")));
    store_all(&conn);
    d.create_version(old[1], "V1", "").unwrap();
    assert!(whole(hash(&d, old[1])));
    let side = d.create_branch(old[2], "Side").unwrap();
    assert!(whole(hash(&d, old[2])));
    d.commit(side, &[("tab/b", Some(b"side"))], "Side").unwrap();
    store_all(&conn);
    assert!(whole(hash(&d, old[1])) && whole(hash(&d, old[2])), "shown by a version and a workspace");
    let now = all(&d);
    assert!(before.iter().all(|(mv, state)| now[mv] == *state));
}

/// The whole state differences are made from can't be deleted or changed, by any program that writes the file.
#[test]
fn a_state_differences_need_cant_be_deleted_or_changed() {
    let dir = TempDir::new();
    let (d, _) = edited(&dir.file("doc.noshape"), 12);
    let before = all(&d);
    let conn = open_raw(d.path());
    store_all(&conn);
    assert!(count(&conn, "SELECT COUNT(*) FROM older_states") >= 9);
    for sql in ["DELETE FROM blobs", "DELETE FROM blobs WHERE hash IN (SELECT base FROM older_states)", "UPDATE blobs SET data = x'00'"] {
        let e = conn.execute(sql, []).unwrap_err().to_string();
        assert!(e.contains("older states of the document need this one"), "{e}");
    }
    conn.execute_batch("VACUUM").unwrap();
    assert!(all(&d) == before);
}

/// A damaged or missing difference is an error for its own entry; the document opens and everything else reads.
#[test]
fn a_damaged_difference_costs_only_its_own_entry() {
    for damage in [
        "UPDATE older_states SET data = x'0011' WHERE hash = ?1",
        "UPDATE older_states SET data = (SELECT data FROM older_states WHERE hash <> ?1) WHERE hash = ?1",
        "UPDATE older_states SET base = x'00' WHERE hash = ?1",
        "DELETE FROM older_states WHERE hash = ?1",
    ] {
        let dir = TempDir::new();
        let (d, main) = edited(&dir.file("doc.noshape"), 12);
        let path = d.path().to_path_buf();
        let before = all(&d);
        let history: Vec<_> = d.history(main).unwrap().into_iter().map(|m| m.id).collect();
        let conn = open_raw(&path);
        store_all(&conn);
        let bad = history[history.len() / 2];
        assert_eq!(conn.execute(damage, [d.manifest(bad).unwrap()["tab/a"]]).unwrap(), 1, "{damage}");
        drop((d, conn));
        let mut d = Document::open(&path).unwrap();
        let e = d.read_all(bad).unwrap_err();
        assert!(matches!(e, StoreError::DamagedState(_) | StoreError::MissingBlob(_)), "{damage}: {e}");
        for mv in history.iter().filter(|m| **m != bad) {
            assert!(d.read_all(*mv).unwrap() == before[mv], "{damage}");
        }
        let head = d.head(main).unwrap();
        let mut undo = UndoStack::from_history(&d, main, 100).unwrap();
        let mut failed = false;
        while undo.can_undo() && !failed {
            failed = undo.undo(&mut d).is_err();
        }
        assert!(failed, "{damage}");
        d.read_all(d.head(main).unwrap()).unwrap();
        d.commit(main, &[("tab/a", Some(&tab(1, "Goes on")))], "Rename part").unwrap();
        store_all(&open_raw(&path));
        let refused = [d.create_version(bad, "Bad", "").err(), d.create_branch(bad, "Bad").err(), d.restore(main, bad).err()];
        assert!(refused.iter().all(|e| matches!(e, Some(StoreError::DamagedState(_)))), "{damage}: {refused:?}");
        assert_eq!((d.list_versions().unwrap().len(), d.list_branches().unwrap().len()), (0, 1));
        d.read_all(head).unwrap();
    }
}

/// Stopped, failed half-way (a crash leaves the same: one transaction) or taken a little at a time: nothing is lost,
/// and it goes on from there.
#[test]
fn ending_it_anywhere_loses_nothing() {
    let dir = TempDir::new();
    let (d, _) = edited(&dir.file("doc.noshape"), 30);
    let before = all(&d);
    let conn = open_raw(d.path());
    assert!(crate::older::store_differences(&conn, LONG, &AtomicBool::new(true)).unwrap(), "stopped: more to do");
    assert!(all(&d) == before);
    conn.execute_batch("CREATE TEMP TABLE n (i); CREATE TEMP TRIGGER crash BEFORE DELETE ON main.blobs BEGIN INSERT INTO n VALUES (1); SELECT RAISE(ABORT, 'crash') WHERE (SELECT COUNT(*) FROM n) > 5; END;").unwrap();
    assert!(crate::older::store_differences(&conn, LONG, &AtomicBool::new(false)).is_err());
    conn.execute_batch("DROP TRIGGER temp.crash").unwrap();
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM sqlite_master WHERE name = 'older_states'"), 0, "all or nothing");
    assert!(all(&d) == before);
    let mut slices = 1;
    while crate::older::store_differences(&conn, Duration::ZERO, &AtomicBool::new(false)).unwrap() {
        slices += 1;
        assert!(all(&d) == before, "after {slices} slices");
    }
    assert!(slices >= 28, "{slices}");
    assert!(count(&conn, "SELECT COUNT(*) FROM older_states") >= 28);
}

/// The open document does it by itself once it is idle, edits going on meanwhile, and closing it right away is fine.
#[test]
fn an_idle_open_document_stores_differences() {
    let dir = TempDir::new();
    let path = dir.file("doc.noshape");
    let (d, main) = edited(&path, 60);
    drop(d);
    let mut d = Document::open(&path).unwrap();
    let conn = open_raw(&path);
    let deadline = Instant::now() + Duration::from_secs(60);
    let mut edits = 0;
    while count(&conn, "SELECT COUNT(*) FROM sqlite_master WHERE name = 'older_states'") == 0 || count(&conn, "SELECT COUNT(*) FROM older_states") < 50 {
        assert!(Instant::now() < deadline);
        if edits < 5 {
            d.commit(main, &[("tab/a", Some(&tab(1, &format!("More {edits}"))))], "Rename part").unwrap();
            edits += 1;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    drop(conn);
    let before = all(&d);
    d.commit(main, &[("tab/a", Some(&tab(1, "Last")))], "Rename part").unwrap();
    drop(d);
    let after = all(&Document::open(&path).unwrap());
    assert_eq!(after.len(), before.len() + 1);
    assert!(before.iter().all(|(mv, state)| after[mv] == *state));
}

/// A release that doesn't know differences shows an older entry by adding a microversion with its manifest, a
/// version or a workspace of it: the file refuses that while the entry isn't whole, as that release couldn't open it then.
/// The same where the difference is lost.
#[test]
fn an_older_release_cant_go_back_to_a_state_it_cant_read() {
    for lost in [false, true] {
        let dir = TempDir::new();
        let (mut d, main) = edited(&dir.file("doc.noshape"), 12);
        let conn = open_raw(d.path());
        store_all(&conn);
        let middle = d.history(main).unwrap()[6].id;
        if lost {
            assert_eq!(conn.execute("DELETE FROM older_states WHERE hash = ?1", [d.manifest(middle).unwrap()["tab/a"]]).unwrap(), 1);
            d.commit(main, &[("tab/a", Some(&tab(1, "Goes on")))], "Rename part").unwrap();
            store_all(&conn);
        }
        let head = d.head(main).unwrap();
        let restore = "INSERT INTO microversions (id, branch, parent1, created, author, description, manifest) SELECT randomblob(16), branch, id, 0, '', '', manifest FROM microversions WHERE id = ?1";
        let branch = "INSERT INTO branches (id, name, head, created, is_default) VALUES (randomblob(16), 'x', ?1, 0, 0)";
        let version = "INSERT INTO versions (id, name, description, microversion, created, author) VALUES (randomblob(16), 'x', '', ?1, 0, '')";
        for sql in [restore, branch, version] {
            let e = conn.execute(sql, [middle]).unwrap_err().to_string();
            assert!(e.contains("needs a newer version of Noshape"), "{e}");
            conn.execute(sql, [head]).unwrap();
        }
    }
}

/// A tab whose edits replace most of it keeps its states whole.
#[test]
fn a_state_with_little_in_common_stays_whole() {
    let dir = TempDir::new();
    let mut d = Document::create(dir.file("doc.noshape"), &[("tab/a", tab(1, "").as_slice())]).unwrap();
    d.keep_log();
    let main = d.default_branch().unwrap();
    for i in 2..8 {
        d.commit(main, &[("tab/a", Some(&tab(i, "")))], "Replace").unwrap();
    }
    let before = all(&d);
    let conn = open_raw(d.path());
    store_all(&conn);
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM older_states"), 0);
    assert!(all(&d) == before);
}
