//! Regeneration results as bytes (the persistent regeneration cache's entries): a header, the value as JSON (zstd) with
//! its shapes as numbers, those shapes as OCCT's binary B-rep, and a checksum. Shapes that have anything in common (a
//! face two bodies meet at, a pattern's one body at many places) are written as one group, so that they have it in
//! common again: what a later feature makes of them depends on it. A context whose FeatureScript attributes or variables
//! hold a function or another thing of their run isn't stored: its studio regenerates as before.

use super::context::Context;
use crate::display::FeatureState;
use crate::reference::FeatureId;
use ahash::AHashMap;
use noshape_kernel::{KernelError, Shape};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// What starts every entry: a different start (another format) is never read.
const MAGIC: &[u8; 8] = b"NSCTX005";

/// A context as bytes, or `None` where it can't be stored.
pub fn encode(ctx: &Context) -> Option<Vec<u8>> {
    storable(ctx).then(|| frame(ctx)).flatten()
}

/// What [`encode`] wrote, or `None` for anything else (another format, cut short, changed).
pub fn decode(bytes: &[u8]) -> Option<Context> {
    unframe(bytes)
}

/// A whole regeneration's result: its context and its features' states.
pub fn encode_result(ctx: &Context, states: &[FeatureState]) -> Option<Vec<u8>> {
    storable(ctx).then(|| frame(&(states, ctx))).flatten()
}

/// What [`encode_result`] wrote.
pub fn decode_result(bytes: &[u8]) -> Option<(Context, Vec<FeatureState>)> {
    let (states, mut ctx): (Vec<FeatureState>, Context) = unframe(bytes)?;
    ctx.bodies.join_open_composites();
    Some((ctx, states))
}

fn storable(ctx: &Context) -> bool {
    ctx.fs_attributes.iter().map(|(_, v)| v).chain(ctx.fs_variables.values()).all(noshape_featurescript::stored::storable)
}

/// A value with its shapes in the same bytes.
fn frame<T: Serialize>(value: &T) -> Option<Vec<u8>> {
    write_entry(None, &mut ShapeMemo::default(), value)
}

fn unframe<T: DeserializeOwned>(bytes: &[u8]) -> Option<T> {
    read_entry(None, bytes)
}

/// Parts (each packed already) one after the other, with a checksum of all of it last: bytes cut short or changed read
/// as nothing.
fn sealed(parts: &[Vec<u8>]) -> Vec<u8> {
    let mut out = Vec::with_capacity(parts.iter().map(|b| b.len() + 8).sum::<usize>() + 32);
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&(parts.len() as u64).to_le_bytes());
    for b in parts {
        out.extend_from_slice(&(b.len() as u64).to_le_bytes());
        out.extend_from_slice(b);
    }
    out.extend_from_slice(&content_hash(&out));
    out
}

/// What [`sealed`] put together.
fn unsealed(bytes: &[u8]) -> Option<Vec<&[u8]>> {
    let (body, sum) = bytes.split_at_checked(bytes.len().checked_sub(16)?)?;
    if content_hash(body) != *sum {
        return None;
    }
    let mut r = body.strip_prefix(MAGIC.as_slice())?;
    let mut take = |n: usize| -> Option<&[u8]> {
        let (a, b) = r.split_at_checked(n)?;
        r = b;
        Some(a)
    };
    let count = u64::from_le_bytes(take(8)?.try_into().ok()?) as usize;
    let mut parts = Vec::with_capacity(count.min(1 << 16));
    for _ in 0..count {
        let n = u64::from_le_bytes(take(8)?.try_into().ok()?) as usize;
        parts.push(take(n)?);
    }
    Some(parts)
}

fn packed<T: Serialize>(value: &T) -> Result<Vec<u8>, String> {
    let json = serde_json::to_vec(value).map_err(|e| e.to_string())?;
    zstd::encode_all(&json[..], 3).map_err(|e| e.to_string())
}

fn unpacked<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, String> {
    let json = zstd::decode_all(bytes).map_err(|e| e.to_string())?;
    crate::deep_names::read_json::<T>(&json).map_err(|e| e.to_string())
}

/// A [`super::ResultStore`] in a directory: one file per key and build (`<key>-<build>.result`, a new build never
/// reads an old one's), written beside and renamed in; past `cap` bytes the least recently used go.
#[derive(Debug)]
pub struct DirStore {
    pub dir: std::path::PathBuf,
    /// What tells this build's results from another's (its version and executable).
    pub build: String,
    pub cap: u64,
    step: Duration,
    /// The directory's bytes as last counted with what was written since, and the writes since.
    held: parking_lot::Mutex<Option<(u64, u32)>>,
}

/// The [`super::ResultStore::step`] of the app's and the command line's stores.
pub const STEP: Duration = Duration::from_millis(25);

/// Writes between two counts of the directory (another process may write there too).
const COUNTED_EVERY: u32 = 256;

/// Marks a file as used now: whether it is there.
fn used_now(path: &std::path::Path) -> bool {
    match std::fs::File::options().write(true).open(path) {
        Ok(f) => {
            let _ = f.set_modified(std::time::SystemTime::now());
            true
        }
        Err(_) => path.exists(),
    }
}

impl DirStore {
    pub fn new(dir: impl Into<std::path::PathBuf>, build: impl Into<String>, cap: u64) -> Self {
        Self { dir: dir.into(), build: build.into(), cap, step: Duration::ZERO, held: Default::default() }
    }

    /// With a context kept only after features that took `step` or longer ([`super::ResultStore::step`]).
    pub fn keeping_every(self, step: Duration) -> Self {
        Self { step, ..self }
    }

    fn path(&self, key: super::RegenKey) -> std::path::PathBuf {
        self.dir.join(format!("{key:032x}-{}.result", self.build))
    }

    /// Removes the least recently used files where the directory holds more than `cap` bytes, down to a little below it
    /// (so the next write doesn't remove again): the bytes left.
    fn evict(&self) -> u64 {
        let mut files: Vec<(std::time::SystemTime, u64, std::path::PathBuf)> = std::fs::read_dir(&self.dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let m = e.metadata().ok()?;
                m.is_file().then(|| (m.modified().unwrap_or(std::time::UNIX_EPOCH), m.len(), e.path()))
            })
            .collect();
        let mut total: u64 = files.iter().map(|f| f.1).sum();
        if total <= self.cap {
            return total;
        }
        files.sort();
        for (_, len, p) in files {
            if total <= self.cap - self.cap / 16 {
                break;
            }
            if std::fs::remove_file(&p).is_ok() {
                total -= len;
            }
        }
        total
    }

    /// Writes a file beside its place and renames it in, then keeps the directory within `cap`.
    fn write(&self, name: String, path: std::path::PathBuf, bytes: &[u8]) {
        if std::fs::create_dir_all(&self.dir).is_err() {
            return;
        }
        static WRITES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = WRITES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let tmp = self.dir.join(format!("{name}.tmp{}-{n}", std::process::id()));
        if std::fs::write(&tmp, bytes).is_err() || std::fs::rename(&tmp, path).is_err() {
            let _ = std::fs::remove_file(&tmp);
            return;
        }
        let mut held = self.held.lock();
        *held = match *held {
            Some((total, writes)) if writes < COUNTED_EVERY && total + bytes.len() as u64 <= self.cap => Some((total + bytes.len() as u64, writes + 1)),
            _ => Some((self.evict(), 0)),
        };
    }
}

impl DirStore {
    fn blob_path(&self, hash: &[u8; 16]) -> std::path::PathBuf {
        let hex: String = hash.iter().map(|b| format!("{b:02x}")).collect();
        self.dir.join(format!("{hex}-{}.brep", self.build))
    }
}

impl super::ResultStore for DirStore {
    fn step(&self) -> Duration {
        self.step
    }

    fn get(&self, key: super::RegenKey) -> Option<Vec<u8>> {
        let p = self.path(key);
        let bytes = std::fs::read(&p).ok()?;
        used_now(&p);
        Some(bytes)
    }

    fn has(&self, key: super::RegenKey) -> bool {
        self.path(key).exists()
    }

    fn put(&self, key: super::RegenKey, bytes: Vec<u8>) {
        self.write(format!("{key:032x}"), self.path(key), &bytes);
    }

    fn get_blob(&self, hash: &[u8; 16]) -> Option<Vec<u8>> {
        let p = self.blob_path(hash);
        let bytes = std::fs::read(&p).ok()?;
        used_now(&p);
        Some(bytes)
    }

    fn put_blob(&self, hash: &[u8; 16], bytes: Vec<u8>) {
        let hex: String = hash.iter().map(|b| format!("{b:02x}")).collect();
        self.write(hex, self.blob_path(hash), &bytes);
    }

    /// (An entry about to be written needs it: it goes no earlier than that entry.)
    fn has_blob(&self, hash: &[u8; 16]) -> bool {
        used_now(&self.blob_path(hash))
    }

    fn forget_blob(&self, hash: &[u8; 16]) {
        let _ = std::fs::remove_file(self.blob_path(hash));
    }
}

/// The key a feature's entry is kept under: its chain key, apart from whole results' keys.
pub fn feature_key(key: super::RegenKey) -> super::RegenKey {
    super::hash_bytes(key, b"feature entry")
}

fn content_hash(bytes: &[u8]) -> [u8; 16] {
    let mut h = [0u8; 16];
    h.copy_from_slice(&blake3::hash(bytes).as_bytes()[..16]);
    h
}

/// Shapes, each once (OCCT's IsSame hash, then IsEqual), numbered as they come.
#[derive(Default)]
struct ShapeTable {
    all: Vec<Shape>,
    at: AHashMap<u64, Vec<u32>>,
}

impl ShapeTable {
    fn number(&mut self, shape: &Shape) -> u32 {
        let same = self.at.entry(shape.hash_code()).or_default();
        if let Some(at) = same.iter().find(|&&at| self.all[at as usize].is_equal(shape)) {
            return *at;
        }
        let at = self.all.len() as u32;
        same.push(at);
        self.all.push(shape.clone());
        at
    }
}

type Hash = [u8; 16];

/// A body or sketch in the store: held, so that its address stays its own.
struct Piece {
    _held: Arc<dyn std::any::Any + Send + Sync>,
    hash: Hash,
    shapes: Arc<[Shape]>,
}

/// What a writer's entries have put in the store so far, each once: shapes, with what they are made of, groups of them
/// by their shapes' numbers, bodies and sketches by their `Arc`.
#[derive(Default)]
pub struct ShapeMemo {
    shapes: ShapeTable,
    parts: Vec<Arc<[u64]>>,
    groups: AHashMap<Vec<u32>, Hash>,
    pieces: AHashMap<usize, Piece>,
}

impl ShapeMemo {
    fn number(&mut self, shape: &Shape) -> Result<u32, KernelError> {
        let at = self.shapes.number(shape);
        if at as usize == self.parts.len() {
            self.parts.push(shape.parts()?.into());
        }
        Ok(at)
    }
}

/// The shapes that have a part in common, directly or through others, together: each group's members, in order.
fn groups(parts: &[Arc<[u64]>]) -> Vec<Vec<u32>> {
    fn root(above: &mut [u32], mut i: u32) -> u32 {
        while above[i as usize] != i {
            above[i as usize] = above[above[i as usize] as usize];
            i = above[i as usize];
        }
        i
    }
    let mut above: Vec<u32> = (0..parts.len() as u32).collect();
    let mut first = AHashMap::<u64, u32>::new();
    for (i, parts) in parts.iter().enumerate() {
        for part in &**parts {
            let other = *first.entry(*part).or_insert(i as u32);
            let (a, b) = (root(&mut above, other), root(&mut above, i as u32));
            above[a.max(b) as usize] = a.min(b);
        }
    }
    let mut groups: Vec<Vec<u32>> = Vec::new();
    let mut at = AHashMap::<u32, usize>::new();
    for i in (0..parts.len() as u32).filter(|i| !parts[*i as usize].is_empty()) {
        let group = *at.entry(root(&mut above, i)).or_insert_with(|| {
            groups.push(Vec::new());
            groups.len() - 1
        });
        groups[group].push(i);
    }
    groups
}

/// What an entry's numbers stand for.
#[derive(Default, Serialize, Deserialize)]
struct Tables {
    /// Each shape's group and its number there; `None`: an empty shape.
    shapes: Vec<Option<(u32, u32)>>,
    /// The groups' content hashes.
    groups: Vec<Hash>,
    /// The bodies and sketches with entries of their own: their hashes, and the numbers their own shapes have here.
    pieces: Vec<(Hash, Vec<u32>)>,
}

/// The entry being written or read on this thread.
#[derive(Default)]
struct Entry {
    /// Where its groups, bodies and sketches are; `None`: all in its own bytes.
    store: Option<Arc<dyn super::ResultStore>>,
    memo: ShapeMemo,
    /// The shapes written so far (a body's or sketch's own, while that is written).
    written: ShapeTable,
    tables: Tables,
    /// Reading a body or sketch: its shapes' numbers in the entry.
    within: Option<Vec<u32>>,
    /// The groups' bytes, where there is no store, and the groups read so far.
    blobs: Vec<Vec<u8>>,
    read: AHashMap<u32, Arc<[Shape]>>,
}

thread_local! {
    static ENTRY: std::cell::RefCell<Option<Entry>> = const { std::cell::RefCell::new(None) };
}

/// Runs `f` with shapes, bodies and sketches as numbers into `entry`'s tables: its value and the entry.
fn within<R>(entry: Entry, f: impl FnOnce() -> R) -> (R, Entry) {
    struct Ended(Option<Entry>);
    impl Drop for Ended {
        fn drop(&mut self) {
            ENTRY.set(self.0.take());
        }
    }
    let _ended = Ended(ENTRY.replace(Some(entry)));
    let (r, _) = noshape_kernel::with_shape_codec(Box::new(Numbers), f);
    (r, ENTRY.take().expect("the entry put in above"))
}

fn in_entry<R>(f: impl FnOnce(&mut Entry) -> Result<R, String>) -> Result<R, String> {
    ENTRY.with_borrow_mut(|e| e.as_mut().ok_or_else(|| "no entry".to_string()).and_then(f))
}

/// Each shape a number into the entry's tables.
struct Numbers;

impl noshape_kernel::ShapeCodec for Numbers {
    fn put(&mut self, shape: &Shape) -> Result<u64, String> {
        in_entry(|e| Ok(e.written.number(shape).into()))
    }
    fn get(&mut self, at: u64) -> Result<Shape, String> {
        in_entry(|e| e.shape(at))
    }
}

/// The bytes' hash, in the store from now on.
fn keep_bytes(store: &dyn super::ResultStore, bytes: Vec<u8>) -> Hash {
    let h = content_hash(&bytes);
    if !store.has_blob(&h) {
        store.put_blob(&h, bytes);
    }
    h
}

/// Groups read back, by content hash (shared bodies decode once a session).
fn read_cache() -> &'static parking_lot::Mutex<AHashMap<Hash, Arc<[Shape]>>> {
    static C: std::sync::OnceLock<parking_lot::Mutex<AHashMap<Hash, Arc<[Shape]>>>> = std::sync::OnceLock::new();
    C.get_or_init(Default::default)
}

/// The groups the cache holds at most.
const READ_CACHE: usize = 8192;

impl Entry {
    /// Writes what was put in, in groups, and fills the tables with where each is.
    fn keep_groups(&mut self) -> Result<(), String> {
        let text = |e: KernelError| e.to_string();
        let shapes = std::mem::take(&mut self.written).all;
        let known = shapes.iter().map(|s| self.memo.number(s)).collect::<Result<Vec<_>, _>>().map_err(text)?;
        let parts: Vec<_> = known.iter().map(|k| self.memo.parts[*k as usize].clone()).collect();
        self.tables.shapes = vec![None; shapes.len()];
        for (g, members) in groups(&parts).into_iter().enumerate() {
            for (m, i) in members.iter().enumerate() {
                self.tables.shapes[*i as usize] = Some((g as u32, m as u32));
            }
            let group: Vec<u32> = members.iter().map(|i| known[*i as usize]).collect();
            let bytes = || Shape::all_to_bin_bytes(&members.iter().map(|i| shapes[*i as usize].clone()).collect::<Vec<_>>()).map_err(text);
            let Some(store) = &self.store else {
                self.blobs.push(bytes()?);
                continue;
            };
            let hash = match self.memo.groups.get(&group) {
                Some(hash) => *hash,
                None => keep_bytes(&**store, bytes()?),
            };
            self.memo.groups.insert(group, hash);
            self.tables.groups.push(hash);
        }
        Ok(())
    }

    /// The shape a number stands for.
    fn shape(&mut self, at: u64) -> Result<Shape, String> {
        let none = || "no such shape".to_string();
        let at = match &self.within {
            Some(own) => *own.get(at as usize).ok_or_else(none)? as usize,
            None => at as usize,
        };
        let Some((group, member)) = *self.tables.shapes.get(at).ok_or_else(none)? else { return Ok(Shape::null()) };
        if !self.read.contains_key(&group) {
            let shapes = self.group(group as usize)?;
            self.read.insert(group, shapes);
        }
        self.read[&group].get(member as usize).cloned().ok_or_else(none)
    }

    /// A group's shapes, from its bytes here, the cache or the store (the bytes checked against their hash).
    fn group(&self, at: usize) -> Result<Arc<[Shape]>, String> {
        let read = |bytes: &[u8]| Shape::all_from_bin_bytes(bytes).map(Arc::from).map_err(|e| e.to_string());
        let Some(store) = &self.store else { return read(self.blobs.get(at).ok_or("no such group")?) };
        let hash = self.tables.groups.get(at).ok_or("no such group")?;
        if let Some(shapes) = read_cache().lock().get(hash) {
            return Ok(shapes.clone());
        }
        let bytes = store.get_blob(hash).ok_or("shapes not kept")?;
        if content_hash(&bytes) != *hash {
            store.forget_blob(hash);
            return Err("shapes changed".into());
        }
        let shapes = read(&bytes)?;
        let mut cache = read_cache().lock();
        if cache.len() > READ_CACHE {
            cache.clear();
        }
        // (Those another thread read meanwhile, if any: their copies share them.)
        Ok(cache.entry(*hash).or_insert(shapes).clone())
    }
}

/// `value` as an entry, its shapes' groups, its bodies and its sketches in `store` or else in the entry too.
fn write_entry<T: Serialize>(store: Option<Arc<dyn super::ResultStore>>, memo: &mut ShapeMemo, value: &T) -> Option<Vec<u8>> {
    let entry = Entry { store, memo: std::mem::take(memo), ..Default::default() };
    let (json, mut entry) = within(entry, || packed(value));
    let bytes = json.and_then(|json| {
        entry.keep_groups()?;
        let mut parts = vec![json, packed(&entry.tables)?];
        parts.append(&mut entry.blobs);
        Ok(sealed(&parts))
    });
    *memo = entry.memo;
    // (Said, as a studio that isn't kept regenerates on every open: infento's 25 for 58 s while BodyId keys failed.)
    bytes.inspect_err(|e| log::warn!("regeneration cache: a result isn't kept: {e}")).ok()
}

/// What [`write_entry`] wrote; `None` for anything missing, cut short or changed.
fn read_entry<T: DeserializeOwned>(store: Option<Arc<dyn super::ResultStore>>, bytes: &[u8]) -> Option<T> {
    let parts = unsealed(bytes)?;
    let [json, tables, blobs @ ..] = &parts[..] else { return None };
    let entry = Entry { store, tables: unpacked(tables).ok()?, blobs: blobs.iter().map(|b| b.to_vec()).collect(), ..Default::default() };
    within(entry, || unpacked(json)).0.ok()
}

/// Bodies and sketches in a context's entry as numbers of entries of their own, each in the store once: most are the
/// same from feature to feature. Anywhere else a plain list.
pub(super) mod pieces {
    use super::{ENTRY, Piece, content_hash, in_entry, keep_bytes, packed, sealed, unpacked, unsealed};
    use serde::{Deserialize, Deserializer, Serialize, Serializer, de::DeserializeOwned};
    use std::sync::Arc;

    fn apart() -> bool {
        ENTRY.with_borrow(|e| e.as_ref().is_some_and(|e| e.store.is_some()))
    }

    fn put<T: Serialize + Send + Sync + 'static>(piece: &Arc<T>) -> Result<usize, String> {
        let id = Arc::as_ptr(piece) as usize;
        if !in_entry(|e| Ok(e.memo.pieces.contains_key(&id)))? {
            // (Numbered by itself: the same bytes in every context.)
            let outer = in_entry(|e| Ok(std::mem::take(&mut e.written)))?;
            let json = packed(&**piece);
            in_entry(|e| {
                let own = std::mem::replace(&mut e.written, outer);
                let store = e.store.as_ref().ok_or("no store")?;
                let hash = keep_bytes(&**store, sealed(&[json?]));
                e.memo.pieces.insert(id, Piece { _held: piece.clone(), hash, shapes: own.all.into() });
                Ok(())
            })?;
        }
        in_entry(|e| {
            let Piece { hash, shapes, .. } = &e.memo.pieces[&id];
            e.tables.pieces.push((*hash, shapes.iter().map(|s| e.written.number(s)).collect()));
            Ok(e.tables.pieces.len() - 1)
        })
    }

    fn get<T: DeserializeOwned>(at: usize) -> Result<Arc<T>, String> {
        let (hash, shapes, bytes) = in_entry(|e| {
            let (hash, shapes) = e.tables.pieces.get(at).cloned().ok_or("no such piece")?;
            let bytes = e.store.as_ref().and_then(|s| s.get_blob(&hash)).ok_or("piece not kept")?;
            Ok((hash, shapes, bytes))
        })?;
        if content_hash(&bytes) != hash {
            in_entry(|e| {
                e.store.iter().for_each(|s| s.forget_blob(&hash));
                Ok(())
            })?;
            return Err("piece changed".into());
        }
        let parts = unsealed(&bytes).ok_or("piece changed")?;
        let outer = in_entry(|e| Ok(e.within.replace(shapes)))?;
        let value = unpacked::<T>(parts.first().ok_or("piece changed")?);
        in_entry(|e| {
            e.within = outer;
            Ok(())
        })?;
        value.map(Arc::new)
    }

    pub fn serialize<T: Serialize + Send + Sync + 'static, S: Serializer>(v: &[Arc<T>], s: S) -> Result<S::Ok, S::Error> {
        if !apart() {
            return v.serialize(s);
        }
        let numbers = v.iter().map(put).collect::<Result<Vec<usize>, String>>();
        numbers.map_err(serde::ser::Error::custom)?.serialize(s)
    }

    pub fn deserialize<'de, T: DeserializeOwned, D: Deserializer<'de>>(d: D) -> Result<Vec<Arc<T>>, D::Error> {
        if !apart() {
            return Vec::<Arc<T>>::deserialize(d);
        }
        let numbers = Vec::<usize>::deserialize(d)?;
        numbers.into_iter().map(get).collect::<Result<_, String>>().map_err(serde::de::Error::custom)
    }
}

/// The key a feature's context is kept under (apart from its state's: a reopened studio reads the states, and only
/// the context a later feature runs on).
pub fn context_key(key: super::RegenKey) -> super::RegenKey {
    super::hash_bytes(key, b"feature context")
}

/// A stored feature's state, without its context: what stepping past it needs.
pub struct FeatureLight {
    pub state: FeatureState,
    /// The variables after it (later features' expressions read them).
    pub variables: std::collections::BTreeMap<String, noshape_units::Quantity>,
    /// Whether sheet metal is active after it (a later feature's route).
    pub sheet_metal: bool,
}

/// A feature's state, its variables and whether sheet metal is active after it.
pub fn encode_feature_state(state: &FeatureState, ctx: &Context) -> Option<Vec<u8>> {
    let sheet_metal = ctx.sheet_metal.values().any(|d| d.active);
    frame(&(state, &ctx.variables, sheet_metal))
}

/// What [`encode_feature_state`] wrote.
pub fn decode_feature_state(bytes: &[u8]) -> Option<FeatureLight> {
    let (state, variables, sheet_metal) = unframe(bytes)?;
    Some(FeatureLight { state, variables, sheet_metal })
}

/// A feature's context as its entry, its shapes, bodies and sketches put in `store` (once, `memo` across a writer's
/// entries).
pub fn encode_context(store: Arc<dyn super::ResultStore>, memo: &mut ShapeMemo, ctx: &Context) -> Option<Vec<u8>> {
    storable(ctx).then(|| write_entry(Some(store), memo, ctx)).flatten()
}

/// What [`encode_context`] wrote, the rest from `store`; `None` for anything missing, cut short or changed.
pub fn decode_context(store: Arc<dyn super::ResultStore>, bytes: &[u8]) -> Option<Context> {
    let mut ctx: Context = read_entry(Some(store), bytes)?;
    ctx.bodies.join_open_composites();
    Some(ctx)
}

/// The key what a custom feature's run said is kept under, beside its state or the whole result.
fn said_key(key: super::RegenKey) -> super::RegenKey {
    super::hash_bytes(key, b"feature said")
}

/// What a custom feature said in the run that just ended.
pub fn said(f: &crate::partstudio::Feature) -> Option<Arc<str>> {
    let host = super::custom_features::host().filter(|_| crate::custom::is_custom(&f.type_id))?;
    Some((host.said)(f.id)?.into())
}

/// What the custom features kept under `key` said.
pub fn kept_said(store: &dyn super::ResultStore, key: super::RegenKey) -> Vec<(FeatureId, Arc<str>)> {
    let said = store.get(said_key(key)).and_then(|b| unframe::<Vec<(FeatureId, String)>>(&b)).unwrap_or_default();
    said.into_iter().map(|(id, text)| (id, text.into())).collect()
}

/// Shows again what custom features said whose results come from an earlier run, where another run's words stand.
pub fn say_again(said: &[(FeatureId, Arc<str>)]) {
    let Some(host) = super::custom_features::host() else { return };
    for (id, text) in said {
        if (host.said)(*id).as_deref() != Some(text) {
            (host.say_again)(*id, text);
        }
    }
}

/// Keeps a full regeneration's result, and each feature it evaluated, in `store` on a background thread (encoding
/// big parts takes a while).
pub fn keep(store: Arc<dyn super::ResultStore>, result: &super::RegenResult) {
    if result.cancelled || (result.fresh.is_empty() && (result.result_key.is_none() || result.from_store)) {
        return;
    }
    let result = result.clone();
    in_background(move || write(store, &result));
}

fn in_background(work: impl FnOnce() + Send + 'static) -> bool {
    let writer = Writer::new();
    let run = move || {
        let _writer = writer;
        work();
    };
    std::thread::Builder::new().name("noshape-keep-result".into()).spawn(run).is_ok()
}

/// How many background writers still write, and what tells that one has ended.
static WRITERS: (parking_lot::Mutex<usize>, parking_lot::Condvar) = (parking_lot::Mutex::new(0), parking_lot::Condvar::new());

struct Writer;

impl Writer {
    fn new() -> Self {
        *WRITERS.0.lock() += 1;
        Self
    }
}

impl Drop for Writer {
    fn drop(&mut self) {
        *WRITERS.0.lock() -= 1;
        WRITERS.1.notify_all();
    }
}

/// Waits until everything given to [`keep`] is written (a process about to end takes its threads with it).
pub fn finish_keeping() {
    WRITERS.1.wait_while(&mut WRITERS.0.lock(), |writers| *writers > 0);
}

/// [`keep`] on this thread.
pub fn keep_now(store: Arc<dyn super::ResultStore>, result: &super::RegenResult) {
    if !result.cancelled {
        write(store, result);
    }
}

/// What a long regeneration has finished, kept while it goes on: a round in the background every [`super::ResultStore::round`]
/// of work. The regeneration never waits for one: while one still writes, the next is left to a later feature. A round
/// writes the context of its last feature only, which a later run goes on from, and every feature's state.
pub struct Rounds {
    store: Arc<dyn super::ResultStore>,
    /// How many of the run's finished features earlier rounds took.
    taken: usize,
    writer: Arc<parking_lot::Mutex<RoundWriter>>,
}

struct RoundWriter {
    /// When the last round ended (the run began).
    ended: Instant,
    writing: bool,
    memo: ShapeMemo,
}

impl Rounds {
    pub fn new(store: Arc<dyn super::ResultStore>) -> Self {
        let writer = RoundWriter { ended: Instant::now(), writing: false, memo: ShapeMemo::default() };
        Self { store, taken: 0, writer: Arc::new(parking_lot::Mutex::new(writer)) }
    }

    /// After a feature: `fresh` and `said` are the run's so far.
    pub fn finished(&mut self, fresh: &[super::Fresh], said: &[(FeatureId, Arc<str>)]) {
        let memo = {
            let mut w = self.writer.lock();
            if w.writing || w.ended.elapsed() < self.store.round() {
                return;
            }
            w.writing = true;
            std::mem::take(&mut w.memo)
        };
        let round = fresh[self.taken..].to_vec();
        let said: Vec<_> = said.iter().filter(|(id, _)| round.iter().any(|f| f.state.id == *id)).cloned().collect();
        self.taken = fresh.len();
        let (store, writer) = (self.store.clone(), self.writer.clone());
        let started = in_background(move || {
            let mut done = RoundDone { writer, memo };
            write_round(&store, &mut done.memo, &round, &said);
        });
        if !started {
            self.writer.lock().writing = false;
        }
    }
}

/// Ends a round, also one that panicked.
struct RoundDone {
    writer: Arc<parking_lot::Mutex<RoundWriter>>,
    memo: ShapeMemo,
}

impl Drop for RoundDone {
    fn drop(&mut self) {
        *self.writer.lock() = RoundWriter { ended: Instant::now(), writing: false, memo: std::mem::take(&mut self.memo) };
    }
}

fn write_round(store: &Arc<dyn super::ResultStore>, memo: &mut ShapeMemo, round: &[super::Fresh], said: &[(FeatureId, Arc<str>)]) {
    let Some(super::Fresh { key, ctx, .. }) = round.last() else { return };
    let Some(bytes) = encode_context(store.clone(), memo, ctx) else { return };
    store.put(context_key(*key), bytes);
    for super::Fresh { key, ctx, state, .. } in round {
        if let Some(light) = encode_feature_state(state, ctx) {
            keep_said(&**store, *key, said.iter().filter(|(id, _)| *id == state.id));
            store.put(feature_key(*key), light);
        }
    }
}

/// (Before the result it belongs to: a result is only read with it there.)
fn keep_said<'a>(store: &dyn super::ResultStore, key: super::RegenKey, said: impl Iterator<Item = &'a (FeatureId, Arc<str>)>) {
    let said: Vec<(FeatureId, &str)> = said.map(|(id, text)| (*id, &**text)).collect();
    if !said.is_empty()
        && let Some(bytes) = frame(&said)
    {
        store.put(said_key(key), bytes);
    }
}

/// How many times longer than writing the last context the features since it must have taken.
const WORK_PER_WRITING: u32 = 10;

fn write(store: Arc<dyn super::ResultStore>, result: &super::RegenResult) {
    // (The whole result first: a reopen needs only it.)
    if let Some(key) = result.result_key.filter(|_| !result.from_store)
        && let Some(bytes) = encode_result(&result.context, &result.display.features)
    {
        keep_said(&*store, key, result.said.iter());
        store.put(key, bytes);
    }
    let mut memo = ShapeMemo::default();
    let step = store.step();
    let (mut unkept, mut work, mut took) = (Vec::new(), Duration::ZERO, Duration::ZERO);
    for f in &result.fresh {
        unkept.push(f);
        work += f.cost;
        if !step.is_zero() && work < step.max(took * WORK_PER_WRITING) {
            continue;
        }
        let began = Instant::now();
        // (The context first: one that is there can be gone on from.)
        let Some(bytes) = encode_context(store.clone(), &mut memo, &f.ctx) else { continue };
        store.put(context_key(f.key), bytes);
        for f in std::mem::take(&mut unkept) {
            keep_said(&*store, f.key, result.said.iter().filter(|(id, _)| *id == f.state.id));
            if let Some(light) = encode_feature_state(&f.state, &f.ctx) {
                store.put(feature_key(f.key), light);
            }
        }
        (work, took) = (Duration::ZERO, began.elapsed());
    }
}
