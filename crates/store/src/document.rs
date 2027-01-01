//! The `.noshape` document file.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use rusqlite::{Connection, OpenFlags, OptionalExtension, Row, TransactionBehavior, params};
use serde::{Deserialize, Serialize};

use crate::manifest::{self, Manifest, NameChange};
use crate::older;
use crate::schema;
use crate::tidy::Tidying;
use crate::{BlobHash, BranchId, MicroversionId, Result, StoreError, VersionId, Volume};

/// Name of the branch created with every document.
pub const DEFAULT_BRANCH_NAME: &str = "Main";

/// Blobs smaller than this are stored uncompressed.
const MIN_COMPRESS_SIZE: usize = 64;
/// zstd level for small blobs (best ratio per byte, cheap).
const ZSTD_LEVEL: i32 = 3;
/// zstd level for large blobs (keeps a 1 MB commit at a few ms).
const ZSTD_LEVEL_LARGE: i32 = 1;
const LARGE_BLOB: usize = 256 * 1024;
const MANIFEST_CACHE_LIMIT: usize = 512;

const CODEC_RAW: i64 = 0;
const CODEC_ZSTD: i64 = 1;

/// Milliseconds since the Unix epoch.
pub type Timestamp = i64;

pub(crate) fn now_ms() -> Timestamp {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// Author name set by the app (user preference); overrides the OS name.
static AUTHOR_OVERRIDE: std::sync::RwLock<Option<String>> = std::sync::RwLock::new(None);

/// Use `name` as the author of new microversions and versions (None: the OS
/// user's name).
pub fn set_default_author(name: Option<String>) {
    if let Ok(mut a) = AUTHOR_OVERRIDE.write() {
        *a = name.map(|n| n.trim().to_string()).filter(|n| !n.is_empty());
    }
}

/// Name of the local user, used as the author of microversions: the app's
/// override, else the OS account's full name (GECOS on Linux, `id -F` on
/// macOS, `net user` on Windows), else the login name.
pub fn local_user_name() -> String {
    if let Some(n) = AUTHOR_OVERRIDE.read().ok().and_then(|a| a.clone()) {
        return n;
    }
    os_user_name()
}

/// The OS account's full name, else the login name (cached).
pub fn os_user_name() -> String {
    static OS_NAME: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    OS_NAME
        .get_or_init(|| {
            let login = os_login();
            os_full_name(&login).unwrap_or(login)
        })
        .clone()
}

/// The OS login name.
pub fn os_login() -> String {
    ["USER", "USERNAME", "LOGNAME"]
        .iter()
        .find_map(|k| std::env::var(k).ok().filter(|s| !s.is_empty()))
        .unwrap_or_else(|| "unknown".to_string())
}

/// Windows' process creation flag for a console program started without a console window.
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// The account's full name, if the OS has one.
fn os_full_name(login: &str) -> Option<String> {
    let clean = |s: &str| Some(s.trim().to_string()).filter(|s| !s.is_empty() && s != login);
    if cfg!(target_os = "macos") {
        let out = std::process::Command::new("id").arg("-F").output().ok()?;
        return clean(&String::from_utf8_lossy(&out.stdout));
    }
    if cfg!(windows) {
        let mut net = std::process::Command::new("net");
        net.args(["user", login]);
        // A console program from the (GUI) app: no console window.
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut net, CREATE_NO_WINDOW);
        let out = net.output().ok()?;
        let text = String::from_utf8_lossy(&out.stdout);
        let line = text.lines().find(|l| l.starts_with("Full Name"))?;
        return clean(line.trim_start_matches("Full Name"));
    }
    // Unix: the GECOS field (5th) of /etc/passwd, up to the first comma.
    let passwd = std::fs::read_to_string("/etc/passwd").ok()?;
    let line = passwd.lines().find(|l| l.split(':').next() == Some(login))?;
    clean(line.split(':').nth(4)?.split(',').next()?)
}

/// One committed document state.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MicroversionInfo {
    pub id: MicroversionId,
    /// Creation order within the document (strictly increasing).
    pub seq: i64,
    /// No parents for the initial microversion, two for merges (first parent
    /// is the branch merged into).
    pub parents: Vec<MicroversionId>,
    /// Branch the microversion was created on.
    pub branch: BranchId,
    pub created: Timestamp,
    pub author: String,
    pub description: String,
    pub manifest_hash: BlobHash,
}

impl MicroversionInfo {
    pub fn is_merge(&self) -> bool {
        self.parents.len() > 1
    }
}

/// A branch (Onshape: workspace).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BranchInfo {
    pub id: BranchId,
    pub name: String,
    pub head: MicroversionId,
    pub created: Timestamp,
    /// Microversion the branch was created from (`None` for the default
    /// branch).
    pub created_from: Option<MicroversionId>,
    pub is_default: bool,
    /// Deleted branches keep their record so the graph can still label their
    /// microversions.
    pub deleted: bool,
    /// When it was deleted (the `deleted` column holds the time; files from before hold 1: unknown).
    pub deleted_at: Option<Timestamp>,
}

/// A named, immutable version.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionInfo {
    pub id: VersionId,
    pub name: String,
    pub description: String,
    pub microversion: MicroversionId,
    pub created: Timestamp,
    pub author: String,
}

/// Document-level metadata.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocumentMeta {
    pub name: String,
    pub description: String,
    /// Opaque to the store (the model stores serialized unit preferences).
    pub default_units: String,
    pub created: Timestamp,
    pub modified: Timestamp,
    /// PNG bytes.
    pub thumbnail: Option<Vec<u8>>,
}

/// The complete version graph, for drawing.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionGraph {
    /// Every microversion in creation order (parents always precede
    /// children).
    pub microversions: Vec<MicroversionInfo>,
    /// All branches, including deleted ones.
    pub branches: Vec<BranchInfo>,
    pub versions: Vec<VersionInfo>,
}

impl VersionGraph {
    pub fn get(&self, id: MicroversionId) -> Option<&MicroversionInfo> {
        self.microversions.iter().find(|m| m.id == id)
    }

    /// Children of `id` in creation order.
    pub fn children(&self, id: MicroversionId) -> Vec<MicroversionId> {
        self.microversions
            .iter()
            .filter(|m| m.parents.contains(&id))
            .map(|m| m.id)
            .collect()
    }

    /// Map from microversion to child ids, built in one pass.
    pub fn child_map(&self) -> HashMap<MicroversionId, Vec<MicroversionId>> {
        let mut map: HashMap<MicroversionId, Vec<MicroversionId>> = HashMap::new();
        for m in &self.microversions {
            for p in &m.parents {
                map.entry(*p).or_default().push(m.id);
            }
        }
        map
    }
}

/// How [`Document::merge_with`] treats one name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MergePick {
    /// Three-way: the changed side wins; changes on both sides go to the
    /// resolver.
    Auto,
    /// Keep the target's content.
    Ours,
    /// Take the source's content.
    Theirs,
}

/// Result of [`Document::merge`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MergeOutcome {
    /// New head of the target branch (the merge microversion, or the
    /// unchanged head if there was nothing to merge).
    pub microversion: MicroversionId,
    /// Merge base (lowest common ancestor) used for the three-way merge.
    pub base: MicroversionId,
    /// Names taken from the source branch without conflict.
    pub taken_from_source: Vec<String>,
    /// Names changed on both sides, resolved through the callback.
    pub conflicts: Vec<String>,
    /// True if the source was already contained in the target; no
    /// microversion was created.
    pub up_to_date: bool,
}

/// Storage statistics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StoreStats {
    pub microversions: u64,
    pub blobs: u64,
    pub raw_bytes: u64,
    pub stored_bytes: u64,
}

/// An open `.noshape` document.
///
/// A `Document` owns one SQLite connection and is `Send` but not `Sync`.
/// For background loading open additional read-only handles with
/// [`Document::open_read_only`] (or [`Document::reader`]) on other threads;
/// WAL mode lets them read concurrently with commits.
/// A document's SQLite connection. Shared on a network drive by the writer with this process's readers of the file
/// ([`NETWORK_WRITERS`]): a read holds it, so it runs wholly before or after a commit, never through one.
type Db = Arc<parking_lot::ReentrantMutex<Connection>>;

/// Opens a SQLite connection. SQLite's first-use set-up isn't safe on ARM when two threads open at once (one can call
/// its mutex table before it is filled in: a jump to address 0), so the first open runs alone.
pub fn connect<P: AsRef<Path>>(path: P, flags: OpenFlags) -> rusqlite::Result<Connection> {
    static FIRST: std::sync::Once = std::sync::Once::new();
    FIRST.call_once(|| {
        let _ = Connection::open_in_memory();
    });
    Connection::open_with_flags(path, flags)
}

fn db(conn: Connection) -> Db {
    Arc::new(parking_lot::ReentrantMutex::new(conn))
}

pub struct Document {
    /// The SQLite connection; `None` while suspended (see [`Document::suspend`]).
    db: Option<Db>,
    path: PathBuf,
    read_only: bool,
    author: String,
    manifest_cache: RefCell<HashMap<MicroversionId, Arc<Manifest>>>,
    /// `set_durable`'s choice, kept for a resumed connection.
    durable: std::cell::Cell<bool>,
    /// A writable document's idle checkpointer (see [`IdleCheckpoint`]).
    _idle_checkpoint: Option<IdleCheckpoint>,
    /// Suspended with its checkpointer running: [`Document::resume`] starts it again.
    resume_checkpoints: bool,
    /// The drive the file is on: a network drive's is opened without the write-ahead log ([`Volume`]).
    volume: Volume,
    /// [`Document::expect_head`]'s head.
    expected_head: std::cell::Cell<Option<MicroversionId>>,
}

/// Keeps a writable document's file complete on its own: once its write-ahead log has stopped changing for
/// [`IDLE_CHECKPOINT`], a thread of its own copies the log into the file and empties it (`wal_checkpoint(TRUNCATE)`,
/// over its own connection, never waiting on a reader), so the `.noshape` alone can be copied or sent at any time. What
/// older builds left in it goes first ([`crate::tidy`]).
struct IdleCheckpoint {
    tidying: Tidying,
    stop: Option<std::sync::mpsc::Sender<()>>,
    thread: Option<std::thread::JoinHandle<()>>,
}

/// How long the write-ahead log must stay unchanged before it is checkpointed.
pub const IDLE_CHECKPOINT: std::time::Duration = std::time::Duration::from_millis(1000);

impl IdleCheckpoint {
    fn start(path: &Path) -> Option<Self> {
        let (stop, rx) = std::sync::mpsc::channel::<()>();
        let tidying = Tidying::default();
        let tidy = tidying.clone();
        let path = path.to_path_buf();
        let wal = side_files(&path)[0].clone();
        let thread = std::thread::Builder::new()
            .name("noshape-checkpoint".into())
            .spawn(move || {
                let poll = std::time::Duration::from_millis(250);
                // Older states are left to store as differences.
                let mut more = false;
                // The log as last seen (size, modified) and since when it has looked so.
                let mut seen: Option<((u64, std::time::SystemTime), std::time::Instant)> = None;
                while let Err(std::sync::mpsc::RecvTimeoutError::Timeout) = rx.recv_timeout(poll) {
                    let now = std::fs::metadata(&wal).ok().map(|m| (m.len(), m.modified().unwrap_or(std::time::UNIX_EPOCH))).filter(|(len, _)| *len > 0);
                    let Some(now) = now else {
                        seen = None;
                        if more {
                            more = tidied(&tidy, &path);
                        }
                        continue;
                    };
                    match seen {
                        Some((s, since)) if s == now => {
                            if since.elapsed() >= IDLE_CHECKPOINT {
                                more = tidied(&tidy, &path);
                                // Busy (a reader on an older snapshot): another idle period first.
                                seen = None;
                            }
                        }
                        _ => seen = Some((now, std::time::Instant::now())),
                    }
                }
            })
            .ok()?;
        Some(Self { tidying, stop: Some(stop), thread: Some(thread) })
    }
}

/// Tidies the open document and empties its log; true when there is more to do.
fn tidied(tidy: &Tidying, path: &Path) -> bool {
    let more = tidy.run(path).unwrap_or_else(|e| {
        log::debug!("{}: not tidied: {e}", path.display());
        false
    });
    if let Err(e) = checkpoint_truncate(path) {
        log::debug!("{}: idle checkpoint: {e}", path.display());
    }
    more
}

impl Drop for Document {
    fn drop(&mut self) {
        // The checkpointer's connection first, so the document's is the last to close.
        drop(self._idle_checkpoint.take());
        self.close_connection();
        if !self.read_only {
            note_writer(&self.path, false);
        }
    }
}

/// The connections of the documents on network drives this process writes: its readers of such a file read through
/// it (the writer holds the file's lock; reading the file around it could catch a commit half-written).
static NETWORK_WRITERS: std::sync::Mutex<Vec<(PathBuf, std::sync::Weak<parking_lot::ReentrantMutex<Connection>>)>> = std::sync::Mutex::new(Vec::new());

fn share_network_writer(path: &Path, db: &Db) {
    let Ok(mut w) = NETWORK_WRITERS.lock() else { return };
    w.retain(|(p, c)| p != path && c.strong_count() > 0);
    w.push((path.to_path_buf(), Arc::downgrade(db)));
}

fn network_writer(path: &Path) -> Option<Db> {
    NETWORK_WRITERS.lock().ok()?.iter().find(|(p, _)| p == path).and_then(|(_, c)| c.upgrade())
}

/// The documents this process has open for writing: their -wal and -shm are in use, not left over.
static WRITERS: std::sync::Mutex<Vec<PathBuf>> = std::sync::Mutex::new(Vec::new());

fn note_writer(path: &Path, open: bool) {
    let Ok(mut w) = WRITERS.lock() else { return };
    match w.iter().position(|p| p == path) {
        _ if open => w.push(path.to_path_buf()),
        Some(i) => {
            w.swap_remove(i);
        }
        None => {}
    }
}

impl Drop for IdleCheckpoint {
    fn drop(&mut self) {
        // Its connection is closed before the document's own, so the document's close removes the log.
        drop(self.stop.take());
        self.tidying.close();
        if let Some(t) = self.thread.take() {
            while !t.is_finished() {
                self.tidying.stop();
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            let _ = t.join();
        }
    }
}

/// `wal_checkpoint(TRUNCATE)` over a connection of its own that doesn't wait: a reader still on an older snapshot
/// makes it give up (it is tried again later), so it never holds up the document's writer for long.
pub(crate) fn checkpoint_truncate(path: &Path) -> Result<()> {
    let conn = connect(path, OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX)?;
    conn.busy_timeout(std::time::Duration::ZERO)?;
    let busy: i64 = conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |r| r.get(0))?;
    if busy != 0 {
        return Err(StoreError::Io(std::io::Error::other("busy: a reader holds an older snapshot")));
    }
    Ok(())
}

impl std::fmt::Debug for Document {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Document")
            .field("path", &self.path)
            .field("read_only", &self.read_only)
            .finish_non_exhaustive()
    }
}

const MV_COLS: &str =
    "m.seq, m.id, m.branch, m.parent1, m.parent2, m.created, m.author, m.description, m.manifest";

fn mv_from_row(r: &Row<'_>) -> rusqlite::Result<MicroversionInfo> {
    let p1: Option<MicroversionId> = r.get(3)?;
    let p2: Option<MicroversionId> = r.get(4)?;
    Ok(MicroversionInfo {
        seq: r.get(0)?,
        id: r.get(1)?,
        branch: r.get(2)?,
        parents: p1.into_iter().chain(p2).collect(),
        created: r.get(5)?,
        author: r.get(6)?,
        description: r.get(7)?,
        manifest_hash: r.get(8)?,
    })
}

/// Metadata: `history_joined:<microversion>` names the edit whose history row shows it.
const JOINED_KEY: &str = "history_joined:";

const BRANCH_COLS: &str = "id, name, head, created, created_from, is_default, deleted";

fn branch_from_row(r: &Row<'_>) -> rusqlite::Result<BranchInfo> {
    Ok(BranchInfo {
        id: r.get(0)?,
        name: r.get(1)?,
        head: r.get(2)?,
        created: r.get(3)?,
        created_from: r.get(4)?,
        is_default: r.get(5)?,
        deleted: r.get(6)?,
        deleted_at: Some(r.get::<_, i64>(6)?).filter(|t| *t > 1),
    })
}

const VERSION_COLS: &str = "id, name, description, microversion, created, author";

fn version_from_row(r: &Row<'_>) -> rusqlite::Result<VersionInfo> {
    Ok(VersionInfo {
        id: r.get(0)?,
        name: r.get(1)?,
        description: r.get(2)?,
        microversion: r.get(3)?,
        created: r.get(4)?,
        author: r.get(5)?,
    })
}

/// Recursive CTE selecting all ancestors (inclusive) of `?{param}` into
/// table `name`.
fn ancestors_cte(name: &str, param: u32) -> String {
    format!(
        "{name}(id) AS (
            SELECT ?{param}
            UNION
            SELECT m.parent1 FROM microversions m JOIN {name} ON m.id = {name}.id
                WHERE m.parent1 IS NOT NULL
            UNION
            SELECT m.parent2 FROM microversions m JOIN {name} ON m.id = {name}.id
                WHERE m.parent2 IS NOT NULL
        )"
    )
}

// ---------------------------------------------------------------------------
// Blob primitives (work on any connection or transaction)
// ---------------------------------------------------------------------------

pub(crate) fn put_blob(conn: &Connection, data: &[u8]) -> Result<BlobHash> {
    let hash = BlobHash::of(data);
    let exists = conn
        .prepare_cached("SELECT 1 FROM blobs WHERE hash = ?1")?
        .exists([hash])?;
    if !exists {
        let compressed = if data.len() >= MIN_COMPRESS_SIZE {
            zstd::bulk::compress(
                data,
                if data.len() >= LARGE_BLOB {
                    ZSTD_LEVEL_LARGE
                } else {
                    ZSTD_LEVEL
                },
            )
            .ok()
            .filter(|c| c.len() < data.len())
        } else {
            None
        };
        let (codec, payload) = match &compressed {
            Some(c) => (CODEC_ZSTD, c.as_slice()),
            None => (CODEC_RAW, data),
        };
        conn.prepare_cached("INSERT INTO blobs (hash, size, codec, data) VALUES (?1, ?2, ?3, ?4)")?
            .execute(params![hash, data.len() as i64, codec, payload])?;
        older::forget(conn, hash)?;
    }
    Ok(hash)
}

fn get_blob(conn: &Connection, hash: BlobHash) -> Result<Option<Vec<u8>>> {
    if let Some(data) = whole_blob(conn, hash)? {
        return Ok(Some(data));
    }
    match older::read(conn, hash)? {
        Some(data) => Ok(Some(data)),
        // Another process stored it whole between the two.
        None => whole_blob(conn, hash),
    }
}

/// A blob stored as it is, not as its difference from another ([`crate::older`]).
pub(crate) fn whole_blob(conn: &Connection, hash: BlobHash) -> Result<Option<Vec<u8>>> {
    let mut stmt = conn.prepare_cached("SELECT size, codec, data FROM blobs WHERE hash = ?1")?;
    let mut rows = stmt.query([hash])?;
    let Some(row) = rows.next()? else {
        return Ok(None);
    };
    let data = row.get_ref(2)?.as_blob().map_err(rusqlite::Error::from)?;
    decoded(hash, row.get(0)?, row.get(1)?, data).map(Some)
}

/// A blob's content from its stored row.
pub(crate) fn decoded(hash: BlobHash, size: i64, codec: i64, data: &[u8]) -> Result<Vec<u8>> {
    let out = match codec {
        CODEC_RAW => data.to_vec(),
        CODEC_ZSTD => zstd::bulk::decompress(data, size as usize)
            .map_err(|e| StoreError::Corrupt(format!("blob {hash}: {e}")))?,
        c => {
            return Err(StoreError::Corrupt(format!(
                "blob {hash}: unknown codec {c}"
            )));
        }
    };
    if out.len() as i64 != size {
        return Err(StoreError::Corrupt(format!("blob {hash}: size mismatch")));
    }
    Ok(out)
}

struct NewMicroversion<'a> {
    branch: BranchId,
    parents: &'a [MicroversionId],
    manifest: &'a Manifest,
    author: &'a str,
    description: &'a str,
}

/// Inserts a microversion and moves the branch head to it.
fn insert_microversion(conn: &Connection, mv: NewMicroversion<'_>) -> Result<MicroversionId> {
    older::make_whole(conn, mv.manifest)?;
    let manifest_hash = put_blob(conn, &manifest::encode(mv.manifest))?;
    let id = MicroversionId::generate();
    let now = now_ms();
    conn.prepare_cached(
        "INSERT INTO microversions
            (id, branch, parent1, parent2, created, author, description, manifest)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
    )?
    .execute(params![
        id,
        mv.branch,
        mv.parents.first(),
        mv.parents.get(1),
        now,
        mv.author,
        mv.description,
        manifest_hash
    ])?;
    conn.prepare_cached("UPDATE branches SET head = ?1 WHERE id = ?2")?
        .execute(params![id, mv.branch])?;
    conn.prepare_cached("INSERT OR REPLACE INTO meta (key, value) VALUES ('modified', ?1)")?
        .execute([now.to_string().into_bytes()])?;
    Ok(id)
}

fn live_head(conn: &Connection, branch: BranchId) -> Result<MicroversionId> {
    conn.prepare_cached("SELECT head FROM branches WHERE id = ?1 AND deleted = 0")?
        .query_row([branch], |r| r.get(0))
        .optional()?
        .ok_or(StoreError::UnknownBranch(branch))
}

fn check_name(name: &str) -> Result<&str> {
    let n = name.trim();
    if n.is_empty() {
        Err(StoreError::EmptyName)
    } else {
        Ok(n)
    }
}

impl Document {
    // -----------------------------------------------------------------------
    // Opening
    // -----------------------------------------------------------------------

    /// Creates a new document file with one branch ("Main") whose first
    /// microversion contains `initial` (name -> bytes). Fails if the file
    /// exists. The document name defaults to the file stem.
    pub fn create<N: AsRef<str>, B: AsRef<[u8]>>(
        path: impl AsRef<Path>,
        initial: &[(N, B)],
    ) -> Result<Document> {
        let path = path.as_ref();
        if path.exists() {
            return Err(StoreError::AlreadyExists(path.to_path_buf()));
        }
        // A log or index left by an earlier file of this name would be
        // replayed into the new one.
        move_side_files_aside(path)?;
        let volume = crate::volume_of(path);
        let mut conn = Self::create_db(path, &volume).map_err(|e| on_volume(e, &volume))?;
        let author = local_user_name();
        let tx = conn.transaction()?;
        let mut m = Manifest::new();
        for (name, data) in initial {
            m.insert(name.as_ref().to_string(), put_blob(&tx, data.as_ref())?);
        }
        let branch = BranchId::generate();
        let now = now_ms();
        // Insert the branch with a placeholder head; insert_microversion
        // moves it.
        tx.execute(
            "INSERT INTO branches (id, name, head, created, created_from, is_default)
             VALUES (?1, ?2, ?3, ?4, NULL, 1)",
            params![
                branch,
                DEFAULT_BRANCH_NAME,
                MicroversionId(uuid::Uuid::nil()),
                now
            ],
        )?;
        insert_microversion(
            &tx,
            NewMicroversion {
                branch,
                parents: &[],
                manifest: &m,
                author: &author,
                description: "Created document",
            },
        )?;
        let name = path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        for (k, v) in [("name", name), ("created", now.to_string())] {
            tx.execute(
                "INSERT OR REPLACE INTO meta (key, value) VALUES (?1, ?2)",
                params![k, v.into_bytes()],
            )?;
        }
        tx.commit().map_err(|e| on_volume(e.into(), &volume))?;
        note_writer(path, true);
        let conn = db(conn);
        if volume.is_network() {
            share_network_writer(path, &conn);
        }
        Ok(Document {
            db: Some(conn),
            path: path.to_path_buf(),
            read_only: false,
            author,
            manifest_cache: RefCell::default(),
            durable: Default::default(),
            _idle_checkpoint: if volume.is_network() { None } else { IdleCheckpoint::start(path) },
            resume_checkpoints: false,
            volume,
            expected_head: Default::default(),
        })
    }

    fn create_db(path: &Path, volume: &Volume) -> Result<Connection> {
        let mut conn = connect(
            path,
            OpenFlags::SQLITE_OPEN_READ_WRITE
                | OpenFlags::SQLITE_OPEN_CREATE
                | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        schema::configure(&conn, true, volume)?;
        schema::create(&mut conn)?;
        Ok(conn)
    }

    /// Opens an existing document for reading and writing (migrating the
    /// schema if it is older).
    pub fn open(path: impl AsRef<Path>) -> Result<Document> {
        Self::open_impl(path.as_ref(), false)
    }

    /// Opens a read-only handle, e.g. for a background loading thread. It
    /// can be used while another handle commits.
    pub fn open_read_only(path: impl AsRef<Path>) -> Result<Document> {
        Self::open_impl(path.as_ref(), true)
    }

    /// Opens another read-only handle on the same file.
    pub fn reader(&self) -> Result<Document> {
        Self::open_read_only(&self.path)
    }

    fn open_impl(path: &Path, read_only: bool) -> Result<Document> {
        if !path.exists() {
            return Err(StoreError::Io(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("{} not found", path.display()),
            )));
        }
        let volume = crate::volume_of(path);
        // A reader on a network drive never keeps the writer from the file's lock: this process's own writer lends
        // it its connection; a file written elsewhere is read alone, unlocked (it shows what it reads, maybe stale,
        // never writes it back).
        if read_only && volume.is_network() {
            if let Some(shared) = network_writer(path) {
                return Ok(Document { db: Some(shared), path: path.to_path_buf(), read_only: true, author: local_user_name(), manifest_cache: RefCell::default(), durable: Default::default(), _idle_checkpoint: None, resume_checkpoints: false, volume, expected_head: Default::default() })
            }
            return Self::open_ignoring_log(path).map_err(|e| on_volume(e, &volume));
        }
        if !read_only && !volume.is_network() && Self::stale_side_files(path) {
            log::warn!("{}: its -wal/-shm files belong to another file; moving them aside", path.display());
            move_side_files_aside(path)?;
        }
        let flags = if read_only {
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX
        } else {
            OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX
        };
        let conn = db(Self::open_db(path, flags, !read_only, &volume).map_err(|e| on_volume(e, &volume))?);
        if !read_only {
            note_writer(path, true);
            if volume.is_network() {
                share_network_writer(path, &conn);
            }
        }
        Ok(Document {
            db: Some(conn),
            path: path.to_path_buf(),
            read_only,
            author: local_user_name(),
            manifest_cache: RefCell::default(),
            durable: Default::default(),
            _idle_checkpoint: if read_only || volume.is_network() { None } else { IdleCheckpoint::start(path) },
            resume_checkpoints: false,
            volume,
            expected_head: Default::default(),
        })
    }

    /// The file's connection, configured for its volume and migrated; a writer on a network drive holds the file's
    /// lock from here on, so another computer can't open it until this one closes it.
    fn open_db(path: &Path, flags: OpenFlags, writer: bool, volume: &Volume) -> Result<Connection> {
        let mut conn = connect(path, flags)?;
        schema::configure(&conn, writer, volume).map_err(|e| match e {
            StoreError::Sqlite(rusqlite::Error::SqliteFailure(f, _))
                if f.code == rusqlite::ErrorCode::NotADatabase =>
            {
                StoreError::NotADocument
            }
            e => e,
        })?;
        schema::check_and_migrate(&mut conn, writer)?;
        if writer && volume.is_network() {
            conn.execute_batch("BEGIN EXCLUSIVE; COMMIT;")?;
        }
        Ok(conn)
    }

    /// Side files left by an earlier file of the same name: the document
    /// reads fine without its write-ahead log but reads as corrupt with it. Checked over
    /// read-only connections, which never checkpoint the foreign log into the
    /// file. Any other failure (busy, locked, can't open) may be another process's live log, whose commits the file
    /// alone lacks: those side files are never moved.
    fn stale_side_files(path: &Path) -> bool {
        if !side_files(path)[0].exists() {
            return false;
        }
        let corrupt = match Self::open_impl(path, true).and_then(|d| d.probe()) {
            Ok(()) => false,
            Err(StoreError::NotADocument | StoreError::Corrupt(_) | StoreError::MissingBlob(_) | StoreError::UnknownBranch(_) | StoreError::UnknownMicroversion(_)) => true,
            Err(StoreError::Sqlite(rusqlite::Error::SqliteFailure(f, _))) => matches!(f.code, rusqlite::ErrorCode::DatabaseCorrupt | rusqlite::ErrorCode::NotADatabase),
            Err(_) => false,
        };
        corrupt && Self::open_ignoring_log(path).and_then(|d| d.probe()).is_ok()
    }

    /// The file alone, read-only, with any write-ahead log ignored
    /// (SQLite's `immutable` URI parameter).
    fn open_ignoring_log(path: &Path) -> Result<Document> {
        let mut uri = String::from("file:");
        for c in path.to_string_lossy().chars() {
            match c {
                '%' | '?' | '#' => uri.push_str(&format!("%{:02X}", c as u32)),
                c => uri.push(c),
            }
        }
        uri.push_str("?immutable=1");
        let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI | OpenFlags::SQLITE_OPEN_NO_MUTEX;
        let mut conn = connect(uri, flags)?;
        schema::configure(&conn, false, &Volume::Local)?;
        schema::check_and_migrate(&mut conn, false)?;
        Ok(Document { db: Some(db(conn)), path: path.to_path_buf(), read_only: true, author: local_user_name(), manifest_cache: RefCell::default(), durable: Default::default(), _idle_checkpoint: None, volume: Volume::Local, resume_checkpoints: false, expected_head: Default::default() })
    }

    /// The document's default branch and everything at its head can be read.
    pub(crate) fn probe(&self) -> Result<()> {
        self.read_all(self.head(self.default_branch()?)?)?;
        Ok(())
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn is_read_only(&self) -> bool {
        self.read_only
    }

    /// A writer on a network drive: its connection holds the file's lock, so another computer can't open it.
    pub fn holds_lock(&self) -> bool {
        !self.read_only && self.volume.is_network()
    }

    /// Author recorded on new microversions and versions (defaults to the
    /// OS user name).
    pub fn author(&self) -> &str {
        &self.author
    }

    pub fn set_author(&mut self, author: impl Into<String>) {
        self.author = author.into();
    }

    /// `true`: fsync on every commit (survives power loss without losing
    /// the last commits). `false` (default): WAL `synchronous=NORMAL`, which
    /// is still corruption-free after a crash but may lose the most recent
    /// commits on power failure.
    pub fn set_durable(&self, durable: bool) -> Result<()> {
        self.conn()?
            .pragma_update(None, "synchronous", if durable { "FULL" } else { "NORMAL" })?;
        self.durable.set(durable);
        Ok(())
    }

    fn conn(&self) -> Result<parking_lot::ReentrantMutexGuard<'_, Connection>> {
        self.db.as_ref().map(|d| d.lock()).ok_or(StoreError::Suspended)
    }

    /// The connection held for a transaction, apart from `self`'s borrow.
    fn shared_db(&self) -> Result<Db> {
        self.db.clone().ok_or(StoreError::Suspended)
    }

    /// Closes the file until [`Document::resume`] (a process that keeps documents between calls, the MCP server):
    /// with no other connection on it, SQLite folds the write-ahead log into the file and removes the `-wal` and
    /// `-shm` beside it, so the `.noshape` alone is the whole document.
    pub fn suspend(&mut self) {
        // The checkpointer's connection first, so the document's is the last to close.
        let checkpointing = self._idle_checkpoint.take().is_some();
        self.close_connection();
        self.resume_checkpoints = checkpointing;
    }

    /// Closes the connection. A read-only connection can't remove the -wal / -shm it made (SQLite needs write access
    /// for that), so an empty log is then read once more over a writable connection, whose close removes both unless
    /// another connection still has the file open (an empty log has nothing to replay).
    fn close_connection(&mut self) {
        let Some(db) = self.db.take() else { return };
        if !self.read_only {
            let conn = db.lock();
            if conn.total_changes() > 0
                && let Err(e) = crate::tidy::tidy_closing(&conn)
            {
                log::debug!("{}: not tidied: {e}", self.path.display());
            }
            return;
        }
        drop(db);
        let [wal, _] = side_files(&self.path);
        if !wal.metadata().is_ok_and(|m| m.len() == 0) {
            return;
        }
        if let Ok(conn) = connect(&self.path, OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX) {
            let _ = conn.query_row("PRAGMA schema_version", [], |_| Ok(()));
        }
    }

    /// Opens the file again after [`Document::suspend`] (nothing when it is open).
    pub fn resume(&mut self) -> Result<()> {
        if self.db.is_some() {
            return Ok(());
        }
        let flags = if self.read_only { OpenFlags::SQLITE_OPEN_READ_ONLY } else { OpenFlags::SQLITE_OPEN_READ_WRITE } | OpenFlags::SQLITE_OPEN_NO_MUTEX;
        let conn = Self::open_db(&self.path, flags, !self.read_only, &self.volume).map_err(|e| on_volume(e, &self.volume))?;
        if self.durable.get() {
            conn.pragma_update(None, "synchronous", "FULL")?;
        }
        let conn = db(conn);
        if !self.read_only && self.volume.is_network() {
            share_network_writer(&self.path, &conn);
        }
        self.db = Some(conn);
        if std::mem::take(&mut self.resume_checkpoints) {
            self._idle_checkpoint = IdleCheckpoint::start(&self.path);
        }
        Ok(())
    }

    /// No more idle checkpoints for this handle (a test that needs the log as the last commit left it).
    pub fn keep_log(&mut self) {
        self._idle_checkpoint = None;
    }

    pub fn is_suspended(&self) -> bool {
        self.db.is_none()
    }

    /// Writes a compacted, self-contained copy of the document to `dest`
    /// (Save As / backup). Safe while the document is in use.
    pub fn backup_to(&self, dest: impl AsRef<Path>) -> Result<()> {
        let dest = dest.as_ref();
        if dest.exists() {
            return Err(StoreError::AlreadyExists(dest.to_path_buf()));
        }
        self.conn()?
            .execute("VACUUM INTO ?1", [dest.to_string_lossy()])?;
        if let Err(e) = Tidying::default().remove_displays(dest) {
            log::debug!("{}: not tidied: {e}", dest.display());
        }
        Ok(())
    }

    /// Moves WAL content into the main file (done automatically too).
    pub fn checkpoint(&self) -> Result<()> {
        self.writable()?;
        self.conn()?
            .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))?;
        Ok(())
    }

    /// Before every write: refused on a read-only handle; the file's clean-up makes way.
    fn writable(&self) -> Result<()> {
        if self.read_only {
            return Err(StoreError::ReadOnly);
        }
        if let Some(c) = &self._idle_checkpoint {
            c.tidying.stop();
        }
        Ok(())
    }

    // -----------------------------------------------------------------------
    // Reading
    // -----------------------------------------------------------------------

    /// Manifest (name -> blob hash) of a microversion. Cached in memory.
    pub fn manifest(&self, mv: MicroversionId) -> Result<Arc<Manifest>> {
        let m = load_manifest_cached(&*self.conn()?, &self.manifest_cache, mv)?;
        self.cache_manifest(mv, m.clone());
        Ok(m)
    }

    fn cache_manifest(&self, mv: MicroversionId, m: Arc<Manifest>) {
        let mut cache = self.manifest_cache.borrow_mut();
        if cache.len() >= MANIFEST_CACHE_LIMIT {
            cache.clear();
        }
        cache.insert(mv, m);
    }

    /// Names present in a microversion.
    pub fn names(&self, mv: MicroversionId) -> Result<Vec<String>> {
        Ok(self.manifest(mv)?.keys().cloned().collect())
    }

    /// Content of blob `name` in microversion `mv` (`None` if absent).
    pub fn read(&self, mv: MicroversionId, name: &str) -> Result<Option<Vec<u8>>> {
        let m = self.manifest(mv)?;
        match m.get(name) {
            None => Ok(None),
            Some(&h) => Ok(Some(
                get_blob(&*self.conn()?, h)?.ok_or(StoreError::MissingBlob(h))?,
            )),
        }
    }

    /// Content of a blob by hash.
    pub fn read_blob(&self, hash: BlobHash) -> Result<Option<Vec<u8>>> {
        get_blob(&*self.conn()?, hash)
    }

    /// Every blob of a microversion.
    pub fn read_all(&self, mv: MicroversionId) -> Result<BTreeMap<String, Vec<u8>>> {
        let m = self.manifest(mv)?;
        m.iter()
            .map(|(name, &h)| {
                Ok((
                    name.clone(),
                    get_blob(&*self.conn()?, h)?.ok_or(StoreError::MissingBlob(h))?,
                ))
            })
            .collect()
    }

    /// Names that changed between two microversions.
    pub fn diff(&self, from: MicroversionId, to: MicroversionId) -> Result<Vec<NameChange>> {
        Ok(manifest::diff(&*self.manifest(from)?, &*self.manifest(to)?))
    }

    pub fn microversion(&self, id: MicroversionId) -> Result<MicroversionInfo> {
        self.conn()?
            .prepare_cached(&format!(
                "SELECT {MV_COLS} FROM microversions m WHERE m.id = ?1"
            ))?
            .query_row([id], mv_from_row)
            .optional()?
            .ok_or(StoreError::UnknownMicroversion(id))
    }

    /// Current head of a (live) branch.
    pub fn head(&self, branch: BranchId) -> Result<MicroversionId> {
        live_head(&*self.conn()?, branch)
    }

    /// History of a branch, newest first, following first parents from its
    /// head (merged-in microversions of other branches are reachable through
    /// `parents[1]` of merge microversions).
    pub fn history(&self, branch: BranchId) -> Result<Vec<MicroversionInfo>> {
        self.history_from(self.head(branch)?, None)
    }

    /// First-parent history starting at `mv` (inclusive), newest first, at
    /// most `limit` entries.
    pub fn history_from(
        &self,
        mv: MicroversionId,
        limit: Option<usize>,
    ) -> Result<Vec<MicroversionInfo>> {
        self.in_joined_rows(self.first_parents(mv, limit)?)
    }

    /// [`Self::history_from`] with every microversion, those shown in another's row too.
    pub(crate) fn first_parents(&self, mv: MicroversionId, limit: Option<usize>) -> Result<Vec<MicroversionInfo>> {
        let limit = limit.map(|l| l as i64).unwrap_or(i64::MAX);
        if limit == 0 {
            return Ok(Vec::new());
        }
        let sql = format!(
            "WITH RECURSIVE h(id, depth) AS (
                SELECT ?1, 0
                UNION ALL
                SELECT m.parent1, h.depth + 1 FROM microversions m JOIN h ON m.id = h.id
                    WHERE m.parent1 IS NOT NULL AND h.depth + 1 < ?2
            )
            SELECT {MV_COLS} FROM h JOIN microversions m ON m.id = h.id ORDER BY h.depth"
        );
        let c = self.conn()?;
        let mut stmt = c.prepare_cached(&sql)?;
        let rows = stmt.query_map(params![mv, limit], mv_from_row)?;
        let out = rows.collect::<rusqlite::Result<Vec<_>>>()?;
        if out.is_empty() {
            return Err(StoreError::UnknownMicroversion(mv));
        }
        Ok(out)
    }

    /// Shows `late`, the rest of the edit that made `step`, in that edit's history row, when nothing else follows `step`.
    pub(crate) fn join_in_history(&mut self, late: MicroversionId, step: MicroversionId) -> Result<()> {
        let alone: bool = self.conn()?.query_row(
            "SELECT EXISTS(SELECT 1 FROM microversions WHERE id = ?1 AND parent1 = ?2)
                AND EXISTS(SELECT 1 FROM microversions WHERE id = ?2 AND parent1 IS NOT NULL)
                AND NOT EXISTS(SELECT 1 FROM microversions WHERE id != ?1 AND (parent1 = ?2 OR parent2 = ?2))",
            params![late, step],
            |r| r.get(0),
        )?;
        if alone { self.set_meta(&format!("{JOINED_KEY}{late}"), Some(step.to_string().as_bytes())) } else { Ok(()) }
    }

    /// `rows` with each edit and its late rest as one row: the edit's words, author and time, the late state. An edit that
    /// a version or a workspace was made from keeps its row.
    fn in_joined_rows(&self, mut rows: Vec<MicroversionInfo>) -> Result<Vec<MicroversionInfo>> {
        let mut joined: HashMap<MicroversionId, MicroversionId> = self
            .meta_with_prefix(JOINED_KEY)?
            .into_iter()
            .filter_map(|(late, step)| Some((late.strip_prefix(JOINED_KEY)?.parse().ok()?, std::str::from_utf8(&step).ok()?.parse().ok()?)))
            .collect();
        if joined.is_empty() {
            return Ok(rows);
        }
        let versions = self.list_versions()?;
        let branches = self.all_branches()?;
        joined.retain(|_, step| !versions.iter().any(|v| v.microversion == *step) && !branches.iter().any(|b| b.head == *step || b.created_from == Some(*step)));
        let mut shown = HashSet::new();
        for m in &mut rows {
            let Some(step) = joined.get(&m.id) else { continue };
            let step = self.microversion(*step)?;
            shown.insert(step.id);
            *m = MicroversionInfo { id: m.id, seq: m.seq, manifest_hash: m.manifest_hash, ..step };
        }
        rows.retain(|m| !shown.contains(&m.id));
        Ok(rows)
    }

    fn all_branches(&self) -> Result<Vec<BranchInfo>> {
        let c = self.conn()?;
        let mut stmt = c.prepare_cached(&format!("SELECT {BRANCH_COLS} FROM branches ORDER BY is_default DESC, created, rowid"))?;
        let rows = stmt.query_map([], branch_from_row)?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// True if `ancestor` is `of` or one of its (transitive) parents.
    pub fn is_ancestor(&self, ancestor: MicroversionId, of: MicroversionId) -> Result<bool> {
        let sql = format!(
            "WITH RECURSIVE {} SELECT EXISTS(SELECT 1 FROM a WHERE id = ?2)",
            ancestors_cte("a", 1)
        );
        Ok(self
            .conn()?
            .prepare_cached(&sql)?
            .query_row(params![of, ancestor], |r| r.get(0))?)
    }

    /// Lowest common ancestor of two microversions (the most recently
    /// created common ancestor, which is never an ancestor of another common
    /// ancestor).
    pub fn merge_base(
        &self,
        a: MicroversionId,
        b: MicroversionId,
    ) -> Result<Option<MicroversionId>> {
        let sql = format!(
            "WITH RECURSIVE {}, {}
             SELECT m.id FROM microversions m
             WHERE m.id IN (SELECT id FROM a) AND m.id IN (SELECT id FROM b)
             ORDER BY m.seq DESC LIMIT 1",
            ancestors_cte("a", 1),
            ancestors_cte("b", 2)
        );
        Ok(self
            .conn()?
            .prepare_cached(&sql)?
            .query_row(params![a, b], |r| r.get(0))
            .optional()?)
    }

    /// The full DAG: all microversions, branches and versions.
    /// Changes when anything in the file may have: this handle's writes, or another connection's (another
    /// process). Cheap, for a view to know whether its copy of the [`Document::graph`] is still current.
    pub fn change_stamp(&self) -> Result<(u64, i64)> {
        let c = self.conn()?;
        let other: i64 = c.query_row("PRAGMA data_version", [], |r| r.get(0))?;
        Ok((c.total_changes(), other))
    }

    pub fn graph(&self) -> Result<VersionGraph> {
        // One hold for both: the branches' heads are among the microversions read.
        let c = self.conn()?;
        let mut stmt = c.prepare_cached(&format!(
            "SELECT {MV_COLS} FROM microversions m ORDER BY m.seq"
        ))?;
        let microversions = stmt
            .query_map([], mv_from_row)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(VersionGraph {
            microversions: self.in_joined_rows(microversions)?,
            branches: self.all_branches()?,
            versions: self.list_versions()?,
        })
    }

    // -----------------------------------------------------------------------
    // Committing
    // -----------------------------------------------------------------------

    /// Commits refuse with [`StoreError::HeadMoved`] while the branch's head isn't `head` (checked inside their
    /// write transaction, so a writer in another process can't slip in between a merge and its commit); `None` lifts it.
    pub fn expect_head(&self, head: Option<MicroversionId>) {
        self.expected_head.set(head);
    }

    /// Applies `changes` (name -> new content, `None` deletes the name) on
    /// top of the branch head and records a new microversion with the given
    /// description (e.g. "Edit Extrude 1"). Only blobs whose content is new
    /// to the document are stored. Runs in one transaction.
    ///
    /// If the changes leave the manifest identical, no microversion is
    /// created and the current head is returned.
    pub fn commit<N: AsRef<str>, B: AsRef<[u8]>>(
        &mut self,
        branch: BranchId,
        changes: &[(N, Option<B>)],
        description: &str,
    ) -> Result<MicroversionId> {
        self.writable()?;
        let db = self.shared_db()?;
        let conn = db.lock();
        let tx = rusqlite::Transaction::new_unchecked(&conn, TransactionBehavior::Immediate)?;
        let head = live_head(&tx, branch)?;
        if self.expected_head.get().is_some_and(|h| h != head) {
            return Err(StoreError::HeadMoved);
        }
        let base = load_manifest_cached(&tx, &self.manifest_cache, head)?;
        let mut m = (*base).clone();
        for (name, data) in changes {
            match data {
                Some(d) => {
                    m.insert(name.as_ref().to_string(), put_blob(&tx, d.as_ref())?);
                }
                None => {
                    m.remove(name.as_ref());
                }
            }
        }
        if m == *base {
            return Ok(head);
        }
        let id = insert_microversion(
            &tx,
            NewMicroversion {
                branch,
                parents: &[head],
                manifest: &m,
                author: &self.author,
                description,
            },
        )?;
        tx.commit()?;
        self.cache_manifest(id, Arc::new(m));
        Ok(id)
    }

    /// Creates a microversion on `branch` whose manifest equals `manifest`.
    fn commit_manifest(
        &mut self,
        branch: BranchId,
        manifest: Arc<Manifest>,
        extra_parent: Option<MicroversionId>,
        description: &str,
    ) -> Result<MicroversionId> {
        self.writable()?;
        let db = self.shared_db()?;
        let conn = db.lock();
        let tx = rusqlite::Transaction::new_unchecked(&conn, TransactionBehavior::Immediate)?;
        let head = live_head(&tx, branch)?;
        if extra_parent.is_none() {
            let current = load_manifest_cached(&tx, &self.manifest_cache, head)?;
            if *current == *manifest {
                return Ok(head);
            }
        }
        let parents: Vec<MicroversionId> = std::iter::once(head).chain(extra_parent).collect();
        let id = insert_microversion(
            &tx,
            NewMicroversion {
                branch,
                parents: &parents,
                manifest: &manifest,
                author: &self.author,
                description,
            },
        )?;
        tx.commit()?;
        self.cache_manifest(id, manifest);
        Ok(id)
    }

    /// Onshape "Restore": creates a new microversion on `branch` whose
    /// content equals `to` (which may be from any branch). History is kept.
    /// Returns the head unchanged if the content already matches.
    pub fn restore(&mut self, branch: BranchId, to: MicroversionId) -> Result<MicroversionId> {
        let description = self.restore_description(to)?;
        self.restore_with_description(branch, to, &description)
    }

    /// Onshape's restore entry (live 2351): the time since the restored point, then that point's change,
    /// `Restore 2m 55s back: "Part Studio 1 :: Add feature : Extrude 1"`.
    pub fn restore_description(&self, to: MicroversionId) -> Result<String> {
        let target = self.microversion(to)?;
        let secs = (now_ms() - target.created).max(0) / 1000;
        Ok(format!("Restore {}m {}s back: \"{}\"", secs / 60, secs % 60, target.description))
    }

    /// [`Document::restore`] with an explicit description.
    pub fn restore_with_description(
        &mut self,
        branch: BranchId,
        to: MicroversionId,
        description: &str,
    ) -> Result<MicroversionId> {
        let m = self.manifest(to)?;
        let conn = self.conn()?;
        older::make_shown(&conn, &m)?;
        drop(conn);
        self.commit_manifest(branch, m, None, description)
    }

    /// Three-way merge of branch `from` into branch `into`, at blob-name
    /// granularity:
    ///
    /// * the merge base is the lowest common ancestor of both heads;
    /// * names unchanged on one side take the other side's content
    ///   (including deletion);
    /// * names changed identically on both sides keep that content;
    /// * names changed differently on both sides call
    ///   `resolver(name, base, ours, theirs)` where *ours* is `into` and
    ///   *theirs* is `from`; `None` input means "absent", and returning
    ///   `None` deletes the name.
    ///
    /// Creates a merge microversion on `into` with parents
    /// `[into head, from head]`. If `from` is already contained in `into`,
    /// nothing is created (`up_to_date`). If `into` is an ancestor of `from`
    /// the result equals `from` but is still recorded as a merge
    /// microversion on `into` (no fast-forward), like Onshape.
    pub fn merge<F>(
        &mut self,
        from: BranchId,
        into: BranchId,
        resolver: F,
    ) -> Result<MergeOutcome>
    where
        F: FnMut(&str, Option<&[u8]>, Option<&[u8]>, Option<&[u8]>) -> Option<Vec<u8>>,
    {
        let theirs_head = self.head(from)?;
        let from_name = self.branch(from)?.name;
        self.merge_with(theirs_head, &from_name, Some(from), into, |_| MergePick::Auto, resolver)
    }

    /// [`Self::merge`] from any microversion (a workspace head or a
    /// version: Onshape merges either into the current workspace), with a
    /// per-name choice (Onshape's per-tab merge strategy): `pick(name)` =
    /// [`MergePick::Ours`] keeps the target's content, `Theirs` takes the
    /// source's, `Auto` merges as [`Self::merge`] does. `from_branch` is
    /// checked not to move during the merge.
    pub fn merge_with<P, F>(
        &mut self,
        theirs_head: MicroversionId,
        from_name: &str,
        from_branch: Option<BranchId>,
        into: BranchId,
        mut pick: P,
        mut resolver: F,
    ) -> Result<MergeOutcome>
    where
        P: FnMut(&str) -> MergePick,
        F: FnMut(&str, Option<&[u8]>, Option<&[u8]>, Option<&[u8]>) -> Option<Vec<u8>>,
    {
        self.writable()?;
        let ours_head = self.head(into)?;
        let base = self
            .merge_base(ours_head, theirs_head)?
            .ok_or_else(|| StoreError::Corrupt("branches share no ancestor".into()))?;
        let bm = self.manifest(base)?;
        let om = self.manifest(ours_head)?;
        let tm = self.manifest(theirs_head)?;
        let names: BTreeSet<&String> = bm.keys().chain(om.keys()).chain(tm.keys()).collect();
        // Already contained, unless a name is replaced by the source's.
        if base == theirs_head && !names.iter().any(|n| pick(n) == MergePick::Theirs && om.get(*n) != tm.get(*n)) {
            return Ok(MergeOutcome {
                microversion: ours_head,
                base,
                taken_from_source: Vec::new(),
                conflicts: Vec::new(),
                up_to_date: true,
            });
        }

        let mut result = Manifest::new();
        let mut taken = Vec::new();
        let mut conflicts = Vec::new();
        let db = self.shared_db()?;
        let conn = db.lock();
        let tx = rusqlite::Transaction::new_unchecked(&conn, TransactionBehavior::Immediate)?;
        if live_head(&tx, into)? != ours_head || from_branch.map(|f| live_head(&tx, f)).transpose()?.is_some_and(|h| h != theirs_head) {
            return Err(StoreError::Corrupt("branch moved during merge".into()));
        }
        for name in names {
            let (b, o, t) = (bm.get(name), om.get(name), tm.get(name));
            let chosen = if let p @ (MergePick::Ours | MergePick::Theirs) = pick(name) {
                if p == MergePick::Theirs && o != t {
                    taken.push(name.clone());
                }
                if p == MergePick::Ours { o.copied() } else { t.copied() }
            } else if o == t {
                o.copied()
            } else if o == b {
                taken.push(name.clone());
                t.copied()
            } else if t == b {
                o.copied()
            } else {
                conflicts.push(name.clone());
                let load = |h: Option<&BlobHash>| -> Result<Option<Vec<u8>>> {
                    match h {
                        None => Ok(None),
                        Some(&h) => Ok(Some(get_blob(&tx, h)?.ok_or(StoreError::MissingBlob(h))?)),
                    }
                };
                let (bb, ob, tb) = (load(b)?, load(o)?, load(t)?);
                match resolver(name, bb.as_deref(), ob.as_deref(), tb.as_deref()) {
                    Some(data) => Some(put_blob(&tx, &data)?),
                    None => None,
                }
            };
            if let Some(h) = chosen {
                result.insert(name.clone(), h);
            }
        }
        // Onshape's entry for a merge (live 2383: the history row "Merge from B1").
        let description = format!("Merge from {from_name}");
        let id = insert_microversion(
            &tx,
            NewMicroversion {
                branch: into,
                parents: &[ours_head, theirs_head],
                manifest: &result,
                author: &self.author,
                description: &description,
            },
        )?;
        tx.commit()?;
        self.cache_manifest(id, Arc::new(result));
        Ok(MergeOutcome {
            microversion: id,
            base,
            taken_from_source: taken,
            conflicts,
            up_to_date: false,
        })
    }

    // -----------------------------------------------------------------------
    // Branches
    // -----------------------------------------------------------------------

    /// The default ("Main") branch.
    pub fn default_branch(&self) -> Result<BranchId> {
        Ok(self
            .conn()?
            .prepare_cached("SELECT id FROM branches WHERE is_default = 1 LIMIT 1")?
            .query_row([], |r| r.get(0))?)
    }

    /// Live branches, default first, then by creation.
    pub fn list_branches(&self) -> Result<Vec<BranchInfo>> {
        let c = self.conn()?;
        let mut stmt = c.prepare_cached(&format!(
            "SELECT {BRANCH_COLS} FROM branches WHERE deleted = 0
             ORDER BY is_default DESC, created, rowid"
        ))?;
        Ok(stmt
            .query_map([], branch_from_row)?
            .collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Branch by id (also returns deleted branches).
    pub fn branch(&self, id: BranchId) -> Result<BranchInfo> {
        self.conn()?
            .prepare_cached(&format!("SELECT {BRANCH_COLS} FROM branches WHERE id = ?1"))?
            .query_row([id], branch_from_row)
            .optional()?
            .ok_or(StoreError::UnknownBranch(id))
    }

    /// A live branch by name (the oldest when several share it).
    pub fn branch_by_name(&self, name: &str) -> Result<Option<BranchInfo>> {
        Ok(self
            .conn()?
            .prepare_cached(&format!(
                "SELECT {BRANCH_COLS} FROM branches WHERE name = ?1 AND deleted = 0 ORDER BY created, rowid LIMIT 1"
            ))?
            .query_row([name], branch_from_row)
            .optional()?)
    }

    /// Creates a branch whose head is `from` (no new microversion).
    pub fn create_branch(&mut self, from: MicroversionId, name: &str) -> Result<BranchId> {
        self.writable()?;
        let name = check_name(name)?;
        let shown = self.manifest(from)?;
        let id = BranchId::generate();
        let conn = self.conn()?;
        let tx = rusqlite::Transaction::new_unchecked(&conn, TransactionBehavior::Immediate)?;
        older::make_shown(&tx, &shown)?;
        tx.execute(
            "INSERT INTO branches (id, name, head, created, created_from, is_default)
             VALUES (?1, ?2, ?3, ?4, ?3, 0)",
            params![id, name, from, now_ms()],
        )?;
        tx.commit()?;
        Ok(id)
    }

    pub fn rename_branch(&mut self, id: BranchId, name: &str) -> Result<()> {
        self.writable()?;
        let name = check_name(name)?;
        self.head(id)?;
        self.conn()?.execute(
            "UPDATE branches SET name = ?1 WHERE id = ?2",
            params![name, id],
        )?;
        Ok(())
    }

    /// Deletes a branch. Its microversions stay in the graph. The default
    /// branch cannot be deleted.
    pub fn delete_branch(&mut self, id: BranchId) -> Result<()> {
        self.writable()?;
        let b = self.branch(id)?;
        if b.deleted {
            return Err(StoreError::UnknownBranch(id));
        }
        if b.is_default {
            return Err(StoreError::CannotDeleteDefaultBranch);
        }
        self.conn()?
            .execute("UPDATE branches SET deleted = ?2 WHERE id = ?1", params![id, now_ms().max(2)])?;
        Ok(())
    }

    /// Brings back a deleted branch (Onshape's "Restore deleted
    /// workspaces…").
    pub fn restore_branch(&mut self, id: BranchId) -> Result<()> {
        self.writable()?;
        let b = self.branch(id)?;
        if !b.deleted {
            return Ok(());
        }
        self.conn()?
            .execute("UPDATE branches SET deleted = 0 WHERE id = ?1", [id])?;
        Ok(())
    }

    // -----------------------------------------------------------------------
    // Versions
    // -----------------------------------------------------------------------

    /// Names an immutable version at `mv`.
    pub fn create_version(
        &mut self,
        mv: MicroversionId,
        name: &str,
        description: &str,
    ) -> Result<VersionId> {
        self.writable()?;
        let name = check_name(name)?;
        let shown = self.manifest(mv)?;
        let id = VersionId::generate();
        let conn = self.conn()?;
        let tx = rusqlite::Transaction::new_unchecked(&conn, TransactionBehavior::Immediate)?;
        older::make_shown(&tx, &shown)?;
        tx.execute(
            "INSERT INTO versions (id, name, description, microversion, created, author)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![id, name, description, mv, now_ms(), self.author],
        )?;
        tx.commit()?;
        Ok(id)
    }

    /// All versions in creation order.
    pub fn list_versions(&self) -> Result<Vec<VersionInfo>> {
        let c = self.conn()?;
        let mut stmt = c.prepare_cached(&format!("SELECT {VERSION_COLS} FROM versions ORDER BY seq"))?;
        Ok(stmt
            .query_map([], version_from_row)?
            .collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Change a version's name and description (Versions and history ›
    /// Properties…); its microversion stays.
    pub fn update_version(&mut self, id: VersionId, name: &str, description: &str) -> Result<()> {
        self.writable()?;
        let name = check_name(name)?;
        self.version(id)?;
        self.conn()?.execute("UPDATE versions SET name = ?2, description = ?3 WHERE id = ?1", params![id, name, description])?;
        Ok(())
    }

    /// The document's first state as a version (Versions and history's Start row, live docver-1121: renamable, with a
    /// description and Publish FeatureScript…): its name ("Start" until renamed) and description.
    pub fn start_version(&self) -> Result<(String, String)> {
        let name = self.meta_string("start_name")?;
        Ok((if name.is_empty() { "Start".into() } else { name }, self.meta_string("start_description")?))
    }

    /// The first state's name ("Start" until renamed).
    pub fn start_name(&self) -> String {
        self.start_version().map(|v| v.0).unwrap_or_else(|_| "Start".into())
    }

    /// Start › Properties…: its name and description.
    pub fn update_start_version(&mut self, name: &str, description: &str) -> Result<()> {
        let name = check_name(name)?.to_string();
        self.set_meta("start_name", Some(name.as_bytes()))?;
        self.set_meta("start_description", (!description.is_empty()).then_some(description.as_bytes()))
    }

    pub fn version(&self, id: VersionId) -> Result<VersionInfo> {
        self.conn()?
            .prepare_cached(&format!(
                "SELECT {VERSION_COLS} FROM versions WHERE id = ?1"
            ))?
            .query_row([id], version_from_row)
            .optional()?
            .ok_or(StoreError::UnknownVersion(id))
    }

    // -----------------------------------------------------------------------
    // Metadata
    // -----------------------------------------------------------------------

    /// Raw metadata value.
    pub fn get_meta(&self, key: &str) -> Result<Option<Vec<u8>>> {
        Ok(self
            .conn()?
            .prepare_cached("SELECT value FROM meta WHERE key = ?1")?
            .query_row([key], |r| r.get(0))
            .optional()?)
    }

    /// The metadata values whose keys start with `prefix`.
    pub fn meta_with_prefix(&self, prefix: &str) -> Result<Vec<(String, Vec<u8>)>> {
        let c = self.conn()?;
        let mut stmt = c.prepare_cached("SELECT key, value FROM meta WHERE substr(key, 1, length(?1)) = ?1")?;
        let rows = stmt.query_map([prefix], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Sets (or with `None`, removes) a raw metadata value. Metadata is not
    /// versioned.
    pub fn set_meta(&mut self, key: &str, value: Option<&[u8]>) -> Result<()> {
        self.writable()?;
        match value {
            Some(v) => self
                .conn()?
                .prepare_cached("INSERT OR REPLACE INTO meta (key, value) VALUES (?1, ?2)")?
                .execute(params![key, v])?,
            None => self
                .conn()?
                .prepare_cached("DELETE FROM meta WHERE key = ?1")?
                .execute([key])?,
        };
        Ok(())
    }

    fn meta_string(&self, key: &str) -> Result<String> {
        Ok(self
            .get_meta(key)?
            .map(|v| String::from_utf8_lossy(&v).into_owned())
            .unwrap_or_default())
    }

    /// Document metadata. Its name is the file's once the file was renamed or copied outside Noshape (Finder,
    /// Explorer): the stored one only while the file is still named after it.
    pub fn meta(&self) -> Result<DocumentMeta> {
        Ok(DocumentMeta {
            name: shown_name(&self.path, self.meta_string("name")?, &self.meta_string("name_file")?),
            description: self.meta_string("description")?,
            default_units: self.meta_string("default_units")?,
            created: self.meta_string("created")?.parse().unwrap_or(0),
            modified: self.meta_string("modified")?.parse().unwrap_or(0),
            thumbnail: self.get_meta("thumbnail")?,
        })
    }

    /// The documents page's "Owned by" and "Modified by": the author of the
    /// first and of the latest microversion.
    pub fn owner_and_last_author(&self) -> Result<(String, String)> {
        Ok(owner_and_last_author(&*self.conn()?)?)
    }

    pub fn created(&self) -> Result<Timestamp> {
        Ok(document_created(&*self.conn()?)?)
    }

    /// Also notes the file it is named in: a copy or rename outside Noshape is then named after its own file.
    pub fn set_name(&mut self, name: &str) -> Result<()> {
        self.set_meta("name", Some(name.as_bytes()))?;
        self.set_meta("name_file", Some(file_stem(&self.path).as_bytes()))
    }

    pub fn set_description(&mut self, description: &str) -> Result<()> {
        self.set_meta("description", Some(description.as_bytes()))
    }

    pub fn set_default_units(&mut self, units: &str) -> Result<()> {
        self.set_meta("default_units", Some(units.as_bytes()))
    }

    /// Sets or clears the PNG thumbnail.
    pub fn set_thumbnail(&mut self, png: Option<&[u8]>) -> Result<()> {
        self.set_meta("thumbnail", png)
    }

    /// Storage statistics.
    pub fn stats(&self) -> Result<StoreStats> {
        let microversions: i64 =
            self.conn()?
                .query_row("SELECT COUNT(*) FROM microversions", [], |r| r.get(0))?;
        let (blobs, raw, stored): (i64, i64, i64) = self.conn()?.query_row(
            "SELECT COUNT(*), COALESCE(SUM(size), 0), COALESCE(SUM(length(data)), 0) FROM blobs",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )?;
        let older = older::stored(&*self.conn()?)?;
        Ok(StoreStats {
            microversions: microversions as u64,
            blobs: blobs as u64 + older.states,
            raw_bytes: raw as u64 + older.raw_bytes,
            stored_bytes: stored as u64 + older.stored_bytes,
        })
    }
}

fn load_manifest_cached(
    conn: &Connection,
    cache: &RefCell<HashMap<MicroversionId, Arc<Manifest>>>,
    mv: MicroversionId,
) -> Result<Arc<Manifest>> {
    if let Some(m) = cache.borrow().get(&mv) {
        return Ok(m.clone());
    }
    let hash: BlobHash = conn
        .prepare_cached("SELECT manifest FROM microversions WHERE id = ?1")?
        .query_row([mv], |r| r.get(0))
        .optional()?
        .ok_or(StoreError::UnknownMicroversion(mv))?;
    let bytes = get_blob(conn, hash)?.ok_or(StoreError::MissingBlob(hash))?;
    Ok(Arc::new(manifest::decode(&bytes)?))
}

/// `Document::owner_and_last_author` on a raw (e.g. immutable) connection.
pub fn owner_and_last_author(conn: &Connection) -> rusqlite::Result<(String, String)> {
    let q = |order: &str| -> rusqlite::Result<String> {
        conn.query_row(&format!("SELECT author FROM microversions ORDER BY seq {order} LIMIT 1"), [], |r| r.get(0))
            .optional()
            .map(Option::unwrap_or_default)
    };
    Ok((q("ASC")?, q("DESC")?))
}

/// When the document was made: its first microversion's time (0 if it has none).
pub fn document_created(conn: &Connection) -> rusqlite::Result<Timestamp> {
    conn.query_row("SELECT created FROM microversions ORDER BY seq ASC LIMIT 1", [], |r| r.get(0)).optional().map(Option::unwrap_or_default)
}

/// SQLite's write-ahead log and shared-memory index next to `path`.
/// Folds a closed document's leftover write-ahead log (a crash, a quit that didn't close it) into the file: closing
/// the last connection makes SQLite remove the -wal and -shm (a log of another file is moved aside, as on open).
/// While another connection has the file open (this process's or another's) it changes nothing.
pub fn fold_log(path: &Path) -> Result<()> {
    if WRITERS.lock().is_ok_and(|w| w.iter().any(|p| p == path)) {
        return Ok(());
    }
    if side_files(path).iter().any(|p| p.exists()) {
        drop(Document::open(path)?);
    }
    Ok(())
}

/// A document name as a file name: the characters file systems refuse become '-', no leading or trailing dots.
pub fn file_name_for(name: &str) -> String {
    let s: String = name.trim().chars().map(|c| if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control() { '-' } else { c }).collect();
    s.trim_matches('.').trim().to_string()
}

/// The stored name while the file is the one it was given for (`named_file`, a rename in Noshape keeps the file) or
/// is named after it ("Name", or "Name 2" beside another "Name"); else the file's own name.
pub fn shown_name(path: &Path, stored: String, named_file: &str) -> String {
    let stem = file_stem(path);
    let clean = file_name_for(&stored);
    let numbered = |n: &str| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit());
    let after_it = !clean.is_empty() && stem.strip_prefix(clean.as_str()).is_some_and(|rest| rest.is_empty() || rest.strip_prefix(' ').is_some_and(numbered));
    let given_here = !stored.trim().is_empty() && !named_file.is_empty() && stem == named_file;
    if stem.is_empty() || after_it || given_here { stored } else { stem }
}

fn file_stem(path: &Path) -> String {
    path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

/// An error opening a document on `volume`: on a network drive, another computer's lock as such and the drive's
/// failures naming it in plain words.
pub(crate) fn on_volume(e: StoreError, volume: &Volume) -> StoreError {
    use rusqlite::ErrorCode;
    let Volume::Network(drive) = volume else { return e };
    let reason = match &e {
        StoreError::Sqlite(sqlite @ rusqlite::Error::SqliteFailure(f, _)) => match f.code {
            ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked => return StoreError::OpenElsewhere,
            ErrorCode::CannotOpen => "the file can't be opened there".to_string(),
            ErrorCode::ReadOnly => "the drive is read-only".to_string(),
            ErrorCode::DiskFull => "the drive is full".to_string(),
            ErrorCode::PermissionDenied => "you don't have permission to change the file".to_string(),
            ErrorCode::SystemIoFailure => "the connection to the drive failed".to_string(),
            _ => sqlite.to_string(),
        },
        StoreError::Sqlite(other) => other.to_string(),
        StoreError::Io(io) => match io.kind() {
            std::io::ErrorKind::NotFound => "the file isn't there".to_string(),
            std::io::ErrorKind::PermissionDenied => "you don't have permission to change the file".to_string(),
            _ => "the connection to the drive failed".to_string(),
        },
        _ => return e,
    };
    StoreError::NetworkDrive { drive: drive.clone(), reason }
}

fn side_files(path: &Path) -> [std::path::PathBuf; 2] {
    ["-wal", "-shm"].map(|suffix| {
        let mut p = path.as_os_str().to_owned();
        p.push(suffix);
        std::path::PathBuf::from(p)
    })
}

/// Renames `path`'s -wal/-shm (if any) to `*.stale` so SQLite won't replay
/// them; they are kept, not deleted.
fn move_side_files_aside(path: &Path) -> Result<()> {
    for f in side_files(path) {
        if f.exists() {
            let mut to = f.as_os_str().to_owned();
            to.push(".stale");
            std::fs::rename(&f, std::path::PathBuf::from(to)).map_err(StoreError::Io)?;
        }
    }
    Ok(())
}
