//! Regeneration results as bytes (the persistent regeneration cache's entries): a header, the value as JSON (zstd),
//! its shapes as OCCT's binary B-rep, each once in a table the JSON numbers into (a pattern's instances as one shape and
//! their places, so they share it, and its mesh, again), and a checksum. A context whose
//! FeatureScript attributes or variables hold a function or another thing of their run isn't stored: its studio
//! regenerates as before.

use super::context::Context;
use crate::display::FeatureState;
use crate::reference::FeatureId;
use noshape_kernel::with_shape_blobs;
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::time::{Duration, Instant};

/// What starts every entry: a different start (another format) is never read.
const MAGIC: &[u8; 8] = b"NSCTX004";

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

fn frame<T: Serialize>(value: &T) -> Option<Vec<u8>> {
    let (json, blobs) = with_shape_blobs(Vec::new(), || serde_json::to_vec(value));
    // (Said, as a studio that isn't kept regenerates on every open: infento's 25 for 58 s while BodyId keys failed.)
    let json = json.inspect_err(|e| log::warn!("regeneration cache: a result isn't kept: {e}")).ok()?;
    let json = zstd::encode_all(&json[..], 3).ok()?;
    let mut out = Vec::with_capacity(json.len() + blobs.iter().map(|b| b.len() + 8).sum::<usize>() + 48);
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&(json.len() as u64).to_le_bytes());
    out.extend_from_slice(&json);
    out.extend_from_slice(&(blobs.len() as u64).to_le_bytes());
    for b in &blobs {
        out.extend_from_slice(&(b.len() as u64).to_le_bytes());
        out.extend_from_slice(b);
    }
    // (A checksum of all of it last: a file cut short or changed reads as nothing.)
    out.extend_from_slice(&blake3::hash(&out).as_bytes()[..16]);
    Some(out)
}

fn unframe<T: DeserializeOwned>(bytes: &[u8]) -> Option<T> {
    let (body, sum) = bytes.split_at_checked(bytes.len().checked_sub(16)?)?;
    if blake3::hash(body).as_bytes()[..16] != *sum {
        return None;
    }
    let mut r = body.strip_prefix(MAGIC.as_slice())?;
    let mut take = |n: usize| -> Option<&[u8]> {
        let (a, b) = r.split_at_checked(n)?;
        r = b;
        Some(a)
    };
    let n = u64::from_le_bytes(take(8)?.try_into().ok()?) as usize;
    let json = zstd::decode_all(take(n)?).ok()?;
    let count = u64::from_le_bytes(take(8)?.try_into().ok()?) as usize;
    let mut blobs = Vec::with_capacity(count.min(1 << 16));
    for _ in 0..count {
        let n = u64::from_le_bytes(take(8)?.try_into().ok()?) as usize;
        blobs.push(take(n)?.to_vec());
    }
    let (value, _) = with_shape_blobs(blobs, || crate::deep_names::read_json::<T>(&json));
    value.ok()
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
        let tmp = self.dir.join(format!("{name}.tmp{}", std::process::id()));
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

/// What a writer's entries have put in the store so far, each once, with its content hash: shapes by identity (OCCT's
/// IsSame hash, then IsEqual), bodies and sketches by their `Arc` (held, so that its address stays its own).
#[derive(Default)]
pub struct ShapeMemo {
    shapes: std::collections::HashMap<u64, Vec<(noshape_kernel::Shape, [u8; 16])>>,
    pieces: std::collections::HashMap<usize, (std::sync::Arc<dyn std::any::Any + Send + Sync>, [u8; 16])>,
}

/// The content hashes an entry's numbers stand for.
#[derive(Default)]
struct Hashes {
    all: Vec<[u8; 16]>,
    at: std::collections::HashMap<[u8; 16], u64>,
}

impl Hashes {
    fn number(&mut self, hash: [u8; 16]) -> u64 {
        *self.at.entry(hash).or_insert_with(|| {
            self.all.push(hash);
            self.all.len() as u64 - 1
        })
    }
}

/// The store an entry being written or read has its shapes, bodies and sketches in.
struct Entry {
    store: std::sync::Arc<dyn super::ResultStore>,
    memo: ShapeMemo,
    hashes: Hashes,
}

thread_local! {
    static ENTRY: std::cell::RefCell<Option<Entry>> = const { std::cell::RefCell::new(None) };
}

/// Runs `f` with shapes, bodies and sketches as numbers into `entry`'s hashes: its value and the entry.
fn within<R>(entry: Entry, codec: Box<dyn noshape_kernel::ShapeCodec>, f: impl FnOnce() -> R) -> (R, Entry) {
    struct Ended(Option<Entry>);
    impl Drop for Ended {
        fn drop(&mut self) {
            ENTRY.set(self.0.take());
        }
    }
    let _ended = Ended(ENTRY.replace(Some(entry)));
    let (r, _) = noshape_kernel::with_shape_codec(codec, f);
    (r, ENTRY.take().expect("the entry put in above"))
}

fn in_entry<R>(f: impl FnOnce(&mut Entry) -> Result<R, String>) -> Result<R, String> {
    ENTRY.with_borrow_mut(|e| e.as_mut().ok_or_else(|| "no entry".to_string()).and_then(f))
}

/// Writing: each shape a number into the entry's list of content hashes, its bytes put in the store once.
struct BlobWriter;

impl Entry {
    /// The bytes' hash, in the store from now on.
    fn keep_bytes(&self, bytes: Vec<u8>) -> [u8; 16] {
        let h = content_hash(&bytes);
        if !self.store.has_blob(&h) {
            self.store.put_blob(&h, bytes);
        }
        h
    }

    /// The shape's bytes in the store: their hash.
    fn keep(&mut self, shape: &noshape_kernel::Shape) -> Result<[u8; 16], String> {
        let id = shape.hash_code();
        if let Some((_, h)) = self.memo.shapes.get(&id).and_then(|v| v.iter().find(|(s, _)| s.is_equal(shape))) {
            return Ok(*h);
        }
        let text = |e: noshape_kernel::KernelError| e.to_string();
        let bytes = if shape.is_null() {
            Vec::new()
        } else if let Some((base, place)) = shape.split_place().map_err(text)? {
            [noshape_kernel::MOVED.as_slice(), &self.keep(&base)?, &place.to_bin_bytes(false).map_err(text)?].concat()
        } else {
            shape.to_bin_bytes(false).map_err(text)?
        };
        let h = self.keep_bytes(bytes);
        self.memo.shapes.entry(id).or_default().push((shape.clone(), h));
        Ok(h)
    }
}

impl noshape_kernel::ShapeCodec for BlobWriter {
    fn put(&mut self, shape: &noshape_kernel::Shape) -> Result<u64, String> {
        in_entry(|e| {
            let hash = e.keep(shape)?;
            Ok(e.hashes.number(hash))
        })
    }
    fn get(&mut self, _at: u64) -> Result<noshape_kernel::Shape, String> {
        Err("a writer reads nothing".into())
    }
}

/// Bodies and sketches in a context's entry as numbers of entries of their own, each in the store once: most are the
/// same from feature to feature. Anywhere else a plain list.
pub(super) mod pieces {
    use super::{ENTRY, Hashes, in_entry, sealed, unsealed};
    use serde::{Deserialize, Deserializer, Serialize, Serializer, de::DeserializeOwned};
    use std::sync::Arc;

    fn within_an_entry() -> bool {
        ENTRY.with_borrow(Option::is_some)
    }

    fn put<T: Serialize + Send + Sync + 'static>(piece: &Arc<T>) -> Result<u64, String> {
        let id = Arc::as_ptr(piece) as usize;
        if let Some(at) = in_entry(|e| Ok(e.memo.pieces.get(&id).map(|(_, h)| *h).map(|h| e.hashes.number(h))))? {
            return Ok(at);
        }
        let outer = in_entry(|e| Ok(std::mem::take(&mut e.hashes)))?;
        let json = serde_json::to_vec(&**piece);
        let own = in_entry(|e| Ok(std::mem::replace(&mut e.hashes, outer)))?;
        let bytes = sealed(&json.map_err(|e| e.to_string())?, &own.all).ok_or("not packed")?;
        in_entry(|e| {
            let h = e.keep_bytes(bytes);
            e.memo.pieces.insert(id, (piece.clone(), h));
            Ok(e.hashes.number(h))
        })
    }

    fn get<T: DeserializeOwned>(at: u64) -> Result<Arc<T>, String> {
        let (hash, bytes) = in_entry(|e| {
            let hash = *e.hashes.all.get(at as usize).ok_or("no such piece")?;
            Ok((hash, e.store.get_blob(&hash).ok_or("piece not kept")?))
        })?;
        if super::content_hash(&bytes) != hash {
            return Err("piece changed".into());
        }
        let (json, all) = unsealed(&bytes).ok_or("piece changed")?;
        let outer = in_entry(|e| Ok(std::mem::replace(&mut e.hashes, Hashes { all, ..Default::default() })))?;
        let value = crate::deep_names::read_json::<T>(&json);
        in_entry(|e| {
            e.hashes = outer;
            Ok(())
        })?;
        value.map(Arc::new).map_err(|e| e.to_string())
    }

    pub fn serialize<T: Serialize + Send + Sync + 'static, S: Serializer>(v: &[Arc<T>], s: S) -> Result<S::Ok, S::Error> {
        if !within_an_entry() {
            return v.serialize(s);
        }
        let numbers = v.iter().map(put).collect::<Result<Vec<u64>, String>>();
        numbers.map_err(serde::ser::Error::custom)?.serialize(s)
    }

    pub fn deserialize<'de, T: DeserializeOwned, D: Deserializer<'de>>(d: D) -> Result<Vec<Arc<T>>, D::Error> {
        if !within_an_entry() {
            return Vec::<Arc<T>>::deserialize(d);
        }
        let numbers = Vec::<u64>::deserialize(d)?;
        numbers.into_iter().map(get).collect::<Result<_, String>>().map_err(serde::de::Error::custom)
    }
}

/// Shapes read back, by content hash (shared bodies decode once a session).
fn read_cache() -> &'static parking_lot::Mutex<std::collections::HashMap<[u8; 16], noshape_kernel::Shape>> {
    static C: std::sync::OnceLock<parking_lot::Mutex<std::collections::HashMap<[u8; 16], noshape_kernel::Shape>>> = std::sync::OnceLock::new();
    C.get_or_init(Default::default)
}

/// Reading: each number an entry's content hash, its shape from the cache or the store (the bytes checked against it).
struct BlobReader;

impl Entry {
    fn read(&self, hash: [u8; 16]) -> Result<noshape_kernel::Shape, String> {
        if let Some(s) = read_cache().lock().get(&hash) {
            return Ok(s.clone());
        }
        let bytes = self.store.get_blob(&hash).ok_or("shape not kept")?;
        if content_hash(&bytes) != hash {
            return Err("shape changed".into());
        }
        let text = |e: noshape_kernel::KernelError| e.to_string();
        let shape = if bytes.is_empty() {
            noshape_kernel::Shape::null()
        } else if let Some((base, place)) = bytes.strip_prefix(noshape_kernel::MOVED).and_then(|b| b.split_first_chunk::<16>()) {
            self.read(*base)?.at_place(&noshape_kernel::Shape::from_bin_bytes(place).map_err(text)?).map_err(text)?
        } else {
            noshape_kernel::Shape::from_bin_bytes(&bytes).map_err(text)?
        };
        let mut c = read_cache().lock();
        if c.len() > 8192 {
            c.clear();
        }
        // (The one another thread read meanwhile, if any: its copies share it.)
        Ok(c.entry(hash).or_insert(shape).clone())
    }
}

impl noshape_kernel::ShapeCodec for BlobReader {
    fn put(&mut self, _shape: &noshape_kernel::Shape) -> Result<u64, String> {
        Err("a reader writes nothing".into())
    }
    fn get(&mut self, at: u64) -> Result<noshape_kernel::Shape, String> {
        in_entry(|e| e.read(*e.hashes.all.get(at as usize).ok_or("no such shape")?))
    }
}

/// The key a feature's context is kept under (apart from its state's: a reopened studio reads the states, and only
/// the context a later feature runs on).
pub fn context_key(key: super::RegenKey) -> super::RegenKey {
    super::hash_bytes(key, b"feature context")
}

/// What starts a feature's context entry.
const CONTEXT_MAGIC: &[u8; 8] = b"NSCTF004";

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

/// JSON and the content hashes its numbers stand for, with a checksum.
fn sealed(json: &[u8], hashes: &[[u8; 16]]) -> Option<Vec<u8>> {
    let json = zstd::encode_all(json, 3).ok()?;
    let mut out = Vec::with_capacity(json.len() + 16 * hashes.len() + 48);
    out.extend_from_slice(CONTEXT_MAGIC);
    out.extend_from_slice(&(json.len() as u64).to_le_bytes());
    out.extend_from_slice(&json);
    out.extend_from_slice(&(hashes.len() as u64).to_le_bytes());
    for h in hashes {
        out.extend_from_slice(h);
    }
    out.extend_from_slice(&blake3::hash(&out).as_bytes()[..16]);
    Some(out)
}

/// What [`sealed`] wrote; `None` for anything cut short or changed.
fn unsealed(bytes: &[u8]) -> Option<(Vec<u8>, Vec<[u8; 16]>)> {
    let (body, sum) = bytes.split_at_checked(bytes.len().checked_sub(16)?)?;
    if blake3::hash(body).as_bytes()[..16] != *sum {
        return None;
    }
    let mut r = body.strip_prefix(CONTEXT_MAGIC.as_slice())?;
    let mut take = |n: usize| -> Option<&[u8]> {
        let (a, b) = r.split_at_checked(n)?;
        r = b;
        Some(a)
    };
    let n = u64::from_le_bytes(take(8)?.try_into().ok()?) as usize;
    let json = zstd::decode_all(take(n)?).ok()?;
    let count = u64::from_le_bytes(take(8)?.try_into().ok()?) as usize;
    let mut hashes = Vec::with_capacity(count.min(1 << 16));
    for _ in 0..count {
        hashes.push(take(16)?.try_into().ok()?);
    }
    Some((json, hashes))
}

/// A feature's context as its entry, its shapes, bodies and sketches put in `store` (once, `memo` across a writer's
/// entries).
pub fn encode_context(store: std::sync::Arc<dyn super::ResultStore>, memo: &mut ShapeMemo, ctx: &Context) -> Option<Vec<u8>> {
    if !storable(ctx) {
        return None;
    }
    let entry = Entry { store, memo: std::mem::take(memo), hashes: Hashes::default() };
    let (json, entry) = within(entry, Box::new(BlobWriter), || serde_json::to_vec(ctx));
    *memo = entry.memo;
    let json = json.inspect_err(|e| log::warn!("regeneration cache: a feature isn't kept: {e}")).ok()?;
    sealed(&json, &entry.hashes.all)
}

/// What [`encode_context`] wrote, the rest from `store`; `None` for anything missing, cut short or changed.
pub fn decode_context(store: std::sync::Arc<dyn super::ResultStore>, bytes: &[u8]) -> Option<Context> {
    let (json, all) = unsealed(bytes)?;
    let entry = Entry { store, memo: ShapeMemo::default(), hashes: Hashes { all, ..Default::default() } };
    let (ctx, _) = within(entry, Box::new(BlobReader), || crate::deep_names::read_json::<Context>(&json));
    let mut ctx = ctx.ok()?;
    ctx.bodies.join_open_composites();
    Some(ctx)
}

/// The key what a custom feature's run said is kept under, beside its state or the whole result.
fn said_key(key: super::RegenKey) -> super::RegenKey {
    super::hash_bytes(key, b"feature said")
}

/// What a custom feature said in the run that just ended.
pub fn said(f: &crate::partstudio::Feature) -> Option<std::sync::Arc<str>> {
    let host = super::custom_features::host().filter(|_| crate::custom::is_custom(&f.type_id))?;
    Some((host.said)(f.id)?.into())
}

/// What the custom features kept under `key` said.
pub fn kept_said(store: &dyn super::ResultStore, key: super::RegenKey) -> Vec<(FeatureId, std::sync::Arc<str>)> {
    let said = store.get(said_key(key)).and_then(|b| unframe::<Vec<(FeatureId, String)>>(&b)).unwrap_or_default();
    said.into_iter().map(|(id, text)| (id, text.into())).collect()
}

/// Shows again what custom features said whose results come from an earlier run, where another run's words stand.
pub fn say_again(said: &[(FeatureId, std::sync::Arc<str>)]) {
    let Some(host) = super::custom_features::host() else { return };
    for (id, text) in said {
        if (host.said)(*id).as_deref() != Some(text) {
            (host.say_again)(*id, text);
        }
    }
}

/// Keeps a full regeneration's result, and each feature it evaluated, in `store` on a background thread (encoding
/// big parts takes a while).
pub fn keep(store: std::sync::Arc<dyn super::ResultStore>, result: &super::RegenResult) {
    if result.cancelled || (result.fresh.is_empty() && (result.result_key.is_none() || result.from_store)) {
        return;
    }
    let result = result.clone();
    let Ok(thread) = std::thread::Builder::new().name("noshape-keep-result".into()).spawn(move || write(store, &result)) else { return };
    let mut keeping = KEEPING.lock();
    keeping.retain(|t| !t.is_finished());
    keeping.push(thread);
}

/// The threads [`keep`] started that still write.
static KEEPING: parking_lot::Mutex<Vec<std::thread::JoinHandle<()>>> = parking_lot::Mutex::new(Vec::new());

/// Waits until everything given to [`keep`] is written (a process about to end takes its threads with it).
pub fn finish_keeping() {
    let threads = std::mem::take(&mut *KEEPING.lock());
    for t in threads {
        let _ = t.join();
    }
}

/// [`keep`] on this thread.
pub fn keep_now(store: std::sync::Arc<dyn super::ResultStore>, result: &super::RegenResult) {
    if !result.cancelled {
        write(store, result);
    }
}

/// How many times longer than writing the last context the features since it must have taken.
const WORK_PER_WRITING: u32 = 10;

fn write(store: std::sync::Arc<dyn super::ResultStore>, result: &super::RegenResult) {
    // (What was said before the result it belongs to: a result is only read with it there.)
    let keep_said = |key, said: Vec<(FeatureId, &str)>| {
        if !said.is_empty()
            && let Some(bytes) = frame(&said)
        {
            store.put(said_key(key), bytes);
        }
    };
    // (The whole result first: a reopen needs only it.)
    if let Some(key) = result.result_key.filter(|_| !result.from_store)
        && let Some(bytes) = encode_result(&result.context, &result.display.features)
    {
        keep_said(key, result.said.iter().map(|(id, text)| (*id, &**text)).collect());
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
            keep_said(f.key, result.said.iter().filter(|(id, _)| *id == f.state.id).map(|(id, text)| (*id, &**text)).collect());
            if let Some(light) = encode_feature_state(&f.state, &f.ctx) {
                store.put(feature_key(f.key), light);
            }
        }
        (work, took) = (Duration::ZERO, began.elapsed());
    }
}
