//! The display cache (lead 11-06: "how Onshape opens instantly"): a tab's last displayed model kept in the user cache
//! directory, so opening it shows that model at once while the real regeneration runs (view-only until that lands).
//! Keyed by the whole document's content, what the tab adds (its id, configuration, …) and the build, so an edit never
//! shows a stale model; another build's display of the same content stands in too (a new release opens at once), as
//! every cached display does only until the regeneration replaces it. Never in the .noshape: it made an 8 MB document
//! 82 MB (user 01-01; `noshape_store` takes out what older builds wrote there). In `paths::cache_dir()/displays`, at
//! most [`CAP_BYTES`], the least recently used evicted.
//! The studios keep their own snapshot types (Part Studio display, assembly occurrences, drawing sheets).

use gpui_kit::*;
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// File header: the format of what follows (zstd-compressed bincode).
const MAGIC: &[u8; 8] = b"NSDISP02";
/// The cache directory's size bound.
const CAP_BYTES: u64 = 1 << 30;

/// The message while an action waits for the regeneration.
pub const WAITING: &str = "Regenerating the model: this opens as soon as it is ready.";

static ENABLED: AtomicBool = AtomicBool::new(false);
static COMMIT: OnceLock<&'static str> = OnceLock::new();

/// The app keeps and uses the display cache (called once at startup with its build's commit, if it has one; tests
/// and the parity driver don't).
pub fn enable(commit: Option<&'static str>) {
    if let Some(c) = commit {
        let _ = COMMIT.set(c);
    }
    ENABLED.store(true, Ordering::Relaxed);
}

pub fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

/// Where the app keeps the cache.
pub fn default_dir() -> PathBuf {
    crate::paths::cache_dir().join("displays")
}

/// Where a tab's displays are kept: the cache directory, and the document whose last displays it notes.
#[derive(Clone, Debug)]
pub struct Shelf {
    pub dir: PathBuf,
    pub doc: Option<PathBuf>,
}

impl Shelf {
    /// The app's: the user cache directory and the document at `doc`.
    pub fn app(doc: &Path) -> Self {
        Self { dir: default_dir(), doc: Some(doc.to_path_buf()) }
    }

    /// A directory only (tests).
    pub fn dir(dir: &Path) -> Self {
        Self { dir: dir.to_path_buf(), doc: None }
    }
}

/// A build's id from its parts: a release's stamped version names its code; a development build (one version for
/// all) adds its commit, or without one the executable's size and time.
pub(crate) fn build_id_of(version: &str, release: bool, commit: Option<&str>, exe_stamp: &str, occt_patches: &str) -> String {
    match (release, commit) {
        (true, _) => format!("{version}|{occt_patches}"),
        (false, Some(c)) => format!("{version}|{c}|{occt_patches}"),
        (false, None) => format!("{version}|{exe_stamp}|{occt_patches}"),
    }
}

/// This build's id.
pub(crate) fn build_id() -> &'static str {
    static ID: OnceLock<String> = OnceLock::new();
    ID.get_or_init(|| {
        let exe = std::env::current_exe().ok().and_then(|p| std::fs::metadata(p).ok());
        let stamp = exe.map(|m| format!("{}:{:?}", m.len(), m.modified().ok())).unwrap_or_default();
        build_id_of(noshape_ops::VERSION, option_env!("NOSHAPE_VERSION").is_some(), COMMIT.get().copied(), &stamp, noshape_ops::OCCT_PATCHES)
    })
}

/// The cache key of a tab's display, "<tag>.<content>.<build>": the tag names its slot (`slot`: the studio and tab),
/// the content hash what it shows (the whole document, as other tabs feed it: Part Studios,
/// Feature Studios, derived sources; the slot; what else the display depends on, `extra`: configuration, level), the
/// build hash the build that made it.
pub fn key(doc: &noshape_model::Document, slot: &impl Serialize, extra: &impl Serialize) -> Option<String> {
    key_for(doc, slot, extra, build_id())
}

/// The key of a Part Studio tab's display at configuration `config` (`fine`: meshed for View in high quality); the
/// Part Studio's own, which an assembly inserting it reads too.
pub fn studio_key(doc: &noshape_model::Document, tab: noshape_model::document::TabId, config: &impl Serialize, fine: bool) -> Option<String> {
    key(doc, &("part studio", tab), &(config, fine))
}

pub(crate) fn key_for(doc: &noshape_model::Document, slot: &impl Serialize, extra: &impl Serialize, build: &str) -> Option<String> {
    let tag = slot_tag(slot)?;
    // Binary: a large document's numbers hashed as their bytes, not printed as text (asm 11-22: hashing a 400 MB
    // document's JSON took 1.7-2.0 s of its 2.4-2.7 s cached first frame). JSON if bincode can't write a value.
    let mut h = content_hash(|w| bincode::serialize_into(&mut *w, doc).ok()).or_else(|| content_hash(|w| serde_json::to_writer(&mut *w, doc).ok()))?;
    serde_json::to_writer(&mut h, slot).ok()?;
    serde_json::to_writer(&mut h, extra).ok()?;
    let b = blake3::hash(build.as_bytes()).to_hex();
    Some(format!("{tag}.{}.{}", h.finalize().to_hex(), &b[..16]))
}

/// The hasher after `write` wrote the document into it (buffered: serializers write in small pieces).
fn content_hash(write: impl FnOnce(&mut std::io::BufWriter<&mut blake3::Hasher>) -> Option<()>) -> Option<blake3::Hasher> {
    let mut h = blake3::Hasher::new();
    {
        let mut w = std::io::BufWriter::with_capacity(1 << 16, &mut h);
        write(&mut w)?;
        std::io::Write::flush(&mut w).ok()?;
    }
    Some(h)
}

/// A key without its build ("<tag>.<content>"; an older key whole).
fn content(key: &str) -> &str {
    match key.rsplit_once('.') {
        Some((head, _)) if head.contains('.') => head,
        _ => key,
    }
}

/// Whether a stored key shows what `key` asks for: the same, or the same content made by another build.
fn shows(stored: &str, key: &str) -> bool {
    stored == key || content(stored) == content(key)
}

/// The tag of `slot`'s keys.
fn slot_tag(slot: &impl Serialize) -> Option<String> {
    let mut t = blake3::Hasher::new();
    serde_json::to_writer(&mut t, slot).ok()?;
    Some(t.finalize().to_hex()[..16].to_string())
}

/// Another level of `key`'s display (the coarse preview), in its own slot.
pub fn variant(key: &str, level: &str) -> String {
    match key.split_once('.') {
        Some((tag, hash)) => format!("{tag}-{level}.{hash}"),
        None => format!("{key}-{level}"),
    }
}

fn tag(key: &str) -> &str {
    key.split_once('.').map_or(key, |(t, _)| t)
}

fn path(dir: &Path, key: &str) -> PathBuf {
    dir.join(format!("{key}.display"))
}

/// A snapshot decoded to its studio's type.
type Decoded = Box<dyn std::any::Any + Send>;
type DecodeFn = fn(&[u8]) -> Option<Decoded>;
/// A display's key and snapshot decoded as the document opened (taken by the first lookup).
type EarlyCell = OnceLock<parking_lot::Mutex<Option<(String, Decoded)>>>;

/// The displays of the tab a document opens on, decoded as it opens (`decode_early`), by tag.
struct Prefetch {
    early: Vec<(String, EarlyCell)>,
}

/// The file noting the key of the display last shown or kept for `doc`'s slot `tag`: what to decode before the
/// document is read and its key known.
fn last_path(dir: &Path, doc: &Path, tag: &str) -> PathBuf {
    let mut h = blake3::Hasher::new();
    h.update(doc.as_os_str().as_encoded_bytes()).update(b"\n").update(tag.as_bytes());
    dir.join(format!("{}.last", &h.finalize().to_hex()[..32]))
}

fn last_key(shelf: &Shelf, tag: &str) -> Option<String> {
    std::fs::read_to_string(last_path(&shelf.dir, shelf.doc.as_deref()?, tag)).ok()
}

fn note_last(shelf: &Shelf, key: &str) {
    let Some(doc) = shelf.doc.as_deref() else { return };
    if last_key(shelf, tag(key)).as_deref() == Some(key) {
        return;
    }
    if let Err(e) = write_whole(&last_path(&shelf.dir, doc, tag(key)), key.as_bytes()) {
        log::warn!("could not note the last display: {e}");
    }
}

/// Written beside and renamed in, so a reader never sees half a file.
fn write_whole(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(format!(".tmp{}", std::process::id()));
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)
}

fn prefetched() -> &'static parking_lot::Mutex<std::collections::HashMap<PathBuf, Arc<Prefetch>>> {
    static P: OnceLock<parking_lot::Mutex<std::collections::HashMap<PathBuf, Arc<Prefetch>>>> = OnceLock::new();
    P.get_or_init(Default::default)
}

/// The studios' early decoders: a tab's slot tag, and its snapshot decoded.
type Early = (Box<dyn Fn(noshape_model::document::TabId) -> Option<String> + Send + Sync>, DecodeFn);

fn early_decoders() -> &'static parking_lot::Mutex<Vec<Early>> {
    static E: OnceLock<parking_lot::Mutex<Vec<Early>>> = OnceLock::new();
    E.get_or_init(Default::default)
}

/// A studio's display of the tab a document opens on (`slot(tab)`, as its `load_for`'s) is decoded as it opens,
/// alongside the session and window (infento: its 0.15 s decode off the open's path). `T` is what `load_for` asks.
pub fn decode_early<T: DeserializeOwned + Send + 'static, S: Serialize + 'static>(slot: fn(noshape_model::document::TabId) -> S) {
    early_decoders().lock().push((Box::new(move |tab| slot_tag(&slot(tab))), decode_boxed::<T>));
}

fn decode_boxed<T: DeserializeOwned + Send + 'static>(bytes: &[u8]) -> Option<Decoded> {
    decode::<T>(bytes).map(|v| Box::new(v) as Decoded)
}

/// Decodes the display last kept for `tab`, the tab `doc` opens on, on a thread of its own, alongside the document's
/// session and window (the open's first lookup then waits on this instead of starting its own).
pub fn prefetch(doc: &Path, tab: Option<noshape_model::document::TabId>) {
    if !enabled() {
        return;
    }
    let early = tab.map(|t| early_decoders().lock().iter().filter_map(|(tag, decode)| Some((tag(t)?, *decode))).collect()).unwrap_or_default();
    prefetch_tags(&Shelf::app(doc), early);
}

fn prefetch_tags(shelf: &Shelf, early: Vec<(String, DecodeFn)>) {
    let Some(doc) = shelf.doc.clone() else { return };
    let early: Vec<_> = early.into_iter().filter_map(|(tag, decode)| Some((last_key(shelf, &tag)?, tag, decode))).collect();
    if early.is_empty() {
        prefetched().lock().remove(&doc);
        return;
    }
    let p = Arc::new(Prefetch { early: early.iter().map(|(_, tag, _)| (tag.clone(), OnceLock::new())).collect() });
    prefetched().lock().insert(doc.clone(), p.clone());
    let dir = shelf.dir.clone();
    let read = move || {
        for ((key, _, decode), (_, cell)) in early.into_iter().zip(&p.early) {
            let decoded = std::fs::read(path(&dir, &key)).ok().and_then(|body| decode(&body));
            let _ = cell.set(parking_lot::Mutex::new(decoded.map(|v| (key, v))));
        }
        noshape_render::perf::milestone("open: last display read");
    };
    if std::thread::Builder::new().name("display-early".into()).spawn(read).is_err() {
        prefetched().lock().remove(&doc);
    }
}

/// The display of `tag` and its key as decoded when the document opened, if it was (taken: the first lookup's).
fn take_early<T: 'static>(doc: &Path, tag: &str) -> Option<(String, T)> {
    let p = prefetched().lock().get(doc).cloned()?;
    let (_, cell) = p.early.iter().find(|(t, _)| t == tag)?;
    let (key, v) = cell.wait().lock().take()?;
    Some((key, *v.downcast::<T>().ok()?))
}

/// Whether `v`, decoded from another build's `body`, encodes back to the same bytes: its type's layout unchanged
/// (bincode isn't self-describing: a field added or retyped since reads as other values, not an error).
fn same_layout<T: Serialize>(v: &T, body: &[u8]) -> bool {
    let Some(raw) = body.strip_prefix(MAGIC.as_slice()).and_then(|b| zstd::decode_all(b).ok()) else { return false };
    bincode::serialize(v).is_ok_and(|e| e == raw)
}

fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Option<T> {
    let body = bytes.strip_prefix(MAGIC.as_slice())?;
    bincode::deserialize(&zstd::decode_all(body).ok()?).ok()
}

/// What is cached under `key`, if anything: this build's, else another's of the same content that reads as this
/// build's type ([`same_layout`]).
pub fn load<T: DeserializeOwned + Serialize>(shelf: &Shelf, key: &str) -> Option<T> {
    let own = path(&shelf.dir, key);
    if let Some(v) = std::fs::read(&own).ok().and_then(|body| decode(&body)) {
        used(shelf, key);
        return Some(v);
    }
    same_content(&shelf.dir, key).into_iter().filter(|p| *p != own).find_map(|p| {
        let body = std::fs::read(p).ok()?;
        decode(&body).filter(|v| same_layout(v, &body))
    })
}

/// The files of `key`'s content, whichever build made them.
fn same_content(dir: &Path, key: &str) -> Vec<PathBuf> {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "display") && p.file_stem().and_then(|s| s.to_str()).is_some_and(|stored| shows(stored, key)))
        .collect()
}

/// `key`'s file was shown: its use time refreshed for the eviction, and decoded early when its document next opens.
fn used(shelf: &Shelf, key: &str) {
    if let Ok(f) = std::fs::File::options().write(true).open(path(&shelf.dir, key)) {
        let _ = f.set_modified(std::time::SystemTime::now());
    }
    note_last(shelf, key);
}

/// `load` of `key(doc, slot, extra)`, the slot's last display decoded as the document opened (`decode_early`) or
/// meanwhile on a thread of its own, used only if it is that key's. Returns the key too.
pub fn load_for<T: DeserializeOwned + Serialize + Send + 'static>(shelf: &Shelf, doc: &noshape_model::Document, slot: &impl Serialize, extra: &impl Serialize) -> Option<(String, T)> {
    load_keyed(shelf, slot, || key(doc, slot, extra))
}

fn load_keyed<T: DeserializeOwned + Serialize + Send + 'static>(shelf: &Shelf, slot: &impl Serialize, key: impl FnOnce() -> Option<String>) -> Option<(String, T)> {
    let early = shelf.doc.as_deref().zip(slot_tag(slot)).and_then(|(d, tag)| match take_early::<T>(d, &tag) {
        Some((stored, v)) => Some((stored, Decoding::Done(v))),
        None => {
            let stored = last_key(shelf, &tag)?;
            let file = path(&shelf.dir, &stored);
            let decoding = std::thread::Builder::new().name("display-decode".into()).spawn(move || decode::<T>(&std::fs::read(file).ok()?)).ok()?;
            Some((stored, Decoding::Running(decoding)))
        }
    });
    let key = key()?;
    noshape_render::perf::milestone("open: display key");
    if let Some((stored, decoding)) = early
        && stored == key
        && let Some(v) = decoding.value()
    {
        used(shelf, &key);
        return Some((key, v));
    }
    let value = load(shelf, &key)?;
    Some((key, value))
}

/// A snapshot: decoded, or being decoded.
enum Decoding<T> {
    Done(T),
    Running(std::thread::JoinHandle<Option<T>>),
}

impl<T> Decoding<T> {
    fn value(self) -> Option<T> {
        match self {
            Self::Done(v) => Some(v),
            Self::Running(h) => h.join().ok().flatten(),
        }
    }
}

/// Keep `value` under `key` (then evicted to size).
pub fn store<T: Serialize>(shelf: &Shelf, key: &str, value: &T) -> std::io::Result<()> {
    let raw = bincode::serialize(value).map_err(std::io::Error::other)?;
    let mut bytes = MAGIC.to_vec();
    bytes.extend(zstd::encode_all(raw.as_slice(), 1)?);
    if let Some(doc) = &shelf.doc {
        prefetched().lock().remove(doc);
    }
    std::fs::create_dir_all(&shelf.dir)?;
    write_whole(&path(&shelf.dir, key), &bytes)?;
    note_last(shelf, key);
    evict(&shelf.dir, CAP_BYTES);
    Ok(())
}

/// Whether `key` is cached.
pub fn contains(shelf: &Shelf, key: &str) -> bool {
    path(&shelf.dir, key).exists()
}

/// Onshape's document-load state over a studio's graphics (live behaviours "speed: psui open a document",
/// hose-run2-spinner-stages.png; live2 feedback.json progress.documentLoad): the large spinner (a ~100 px ring) in the
/// middle over a translucent white, one message line under it ("Loading studio data…", "Loading graphics…").
pub fn loading_overlay(message: &'static str) -> AnyElement {
    div()
        .id("loading-overlay")
        .occlude()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .bg(noshape_ui::paint(noshape_ui::t().progress.veil))
        .child(canvas(|_, _, _| {}, |view, _, window, cx| veil_round(view, window, cx)).absolute().size_full())
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .child(noshape_ui::loading(message))
        .into_any_element()
}

/// The loading veil goes on over the view's picture, behind the cards round it.
fn veil_round(view: Bounds<Pixels>, window: &mut Window, cx: &App) {
    let room = crate::picture_area::picture_room(window, view, Edges::all(true), cx);
    let area = view.extend(room);
    let strips = [
        Bounds::from_corners(area.origin, point(area.right(), view.top())),
        Bounds::from_corners(point(area.left(), view.bottom()), area.bottom_right()),
        Bounds::from_corners(point(area.left(), view.top()), view.bottom_left()),
        Bounds::from_corners(view.top_right(), point(area.right(), view.bottom())),
    ];
    window.paint_behind_over(area, |window| {
        for strip in strips.into_iter().filter(|s| !s.is_empty()) {
            window.paint_quad(fill(strip, noshape_ui::paint(noshape_ui::t().progress.veil)));
        }
    });
}

/// How long a studio opens before its loading state shows (a quick open shows none).
pub const LOADING_DELAY: Duration = Duration::from_millis(500);

/// The list's top row while a cached display stands in (the feature list, the instance list): Onshape's spinner and
/// "Regenerating…".
pub fn regenerating_row() -> AnyElement {
    gpui_kit::component::h_flex()
        .id("regenerating-row")
        .h(px(crate::ui::row_h()))
        .flex_none()
        .gap(noshape_ui::between(6.))
        .pl(noshape_ui::spaced(9.))
        .child(noshape_ui::spinner(noshape_ui::t().progress.small))
        .child(div().text_size(px(crate::ui::ROW_TEXT)).text_color(noshape_ui::role::text_secondary()).child("Regenerating…"))
        .into_any_element()
}

/// Remove the least recently used entries until the cache fits `cap` bytes.
fn evict(dir: &Path, cap: u64) {
    let mut files: Vec<(std::time::SystemTime, u64, PathBuf)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let m = e.metadata().ok()?;
            m.is_file().then(|| (m.modified().unwrap_or(std::time::UNIX_EPOCH), m.len(), e.path()))
        })
        .collect();
    let mut total: u64 = files.iter().map(|f| f.1).sum();
    files.sort();
    for (_, len, p) in files {
        if total <= cap {
            break;
        }
        if std::fs::remove_file(&p).is_ok() {
            total -= len;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Shelf, build_id_of, evict, key_for, load, path, store, variant};

    use noshape_ui::{SPINNER_TURN, spinner_arcs};

    /// Live2 spinner 11-18 (computed CSS): a grey rgb(215,215,215) ring under a blue rgb(22,81,176) quarter that turns
    /// once in 1.1 s, starting at 12 o'clock.
    #[test]
    fn the_spinner_is_a_grey_ring_with_a_blue_quarter_turning_in_1_1_s() {
        let tau = std::f32::consts::TAU;
        assert_eq!(SPINNER_TURN, std::time::Duration::from_millis(1100));
        let look = &noshape_theme::shipped("classic-light").unwrap().progress;
        let [ring, quarter] = spinner_arcs(look, 0.);
        assert_eq!((ring.0, ring.1, ring.2), (0., tau, gpui_kit::rgb(0xd7d7d7).into()), "the whole ring, grey");
        assert_eq!(quarter.2, gpui_kit::rgb(0x1651b0).into(), "the quarter, blue");
        assert!((quarter.0 + tau / 4.).abs() < 1e-6 && (quarter.1 - quarter.0 - tau / 4.).abs() < 1e-6, "a quarter from 12 o'clock: {quarter:?}");
        let [_, half] = spinner_arcs(look, 0.5);
        assert!((half.0 - quarter.0 - tau / 2.).abs() < 1e-5, "half a turn on at t = 0.5: {half:?}");
    }

    /// The least recently used go first, until the cache fits.
    #[test]
    fn eviction_keeps_the_newest_within_the_cap() {
        let d = std::env::temp_dir().join(format!("noshape-display-cache-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        for (i, name) in ["old", "mid", "new"].iter().enumerate() {
            let p = d.join(name);
            std::fs::write(&p, vec![0u8; 100]).unwrap();
            let f = std::fs::File::options().write(true).open(&p).unwrap();
            f.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(1000 + i as u64)).unwrap();
        }
        evict(&d, 250);
        let left: Vec<String> = std::fs::read_dir(&d).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        assert!(!left.contains(&"old".to_string()) && left.contains(&"mid".to_string()) && left.contains(&"new".to_string()), "{left:?}");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// What is stored reads back; another key or a damaged file reads as nothing.
    #[test]
    fn a_stored_value_reads_back_under_its_key_only() {
        let d = std::env::temp_dir().join(format!("noshape-display-cache-rt-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let shelf = Shelf::dir(&d);
        store(&shelf, "k1", &(vec![1u32, 2, 3], "x".to_string())).unwrap();
        assert_eq!(load::<(Vec<u32>, String)>(&shelf, "k1"), Some((vec![1, 2, 3], "x".to_string())));
        assert_eq!(load::<(Vec<u32>, String)>(&shelf, "k2"), None);
        std::fs::write(path(&d, "k1"), b"NSDISP02garbage").unwrap();
        assert_eq!(load::<(Vec<u32>, String)>(&shelf, "k1"), None);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// asm 11-22: the key hashes the document's binary form, not its JSON (a 400 MB document's JSON took 1.7-2.0 s):
    /// a document with a sketch, a feature and a configuration writes as bincode (no JSON fallback), the same twice.
    #[test]
    fn a_documents_key_hashes_its_binary_form() {
        let d = std::env::temp_dir().join(format!("noshape-display-cache-bin-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let mut ctx = noshape_ops::Ctx::new();
        let call = |ctx: &mut noshape_ops::Ctx, tool: &str, args: serde_json::Value| noshape_ops::registry::run(ctx, noshape_ops::registry::by_tool_name(tool).unwrap(), &args).unwrap();
        call(&mut ctx, "document_create", serde_json::json!({ "path": d.join("doc.noshape").to_str().unwrap() }));
        call(&mut ctx, "sketch_create", serde_json::json!({ "plane": "plane:top" }));
        call(&mut ctx, "sketch_draw", serde_json::json!({ "sketch": "Sketch 1", "tool": "corner_rectangle", "points": [[0, 0], [20, 10]] }));
        call(&mut ctx, "config_add_input", serde_json::json!({ "kind": "list", "name": "Size" }));
        let doc = ctx.doc(None).unwrap().doc().clone();
        assert!(bincode::serialize(&doc).is_ok(), "bincode writes the document");
        let tab = doc.tabs[0].id;
        assert_eq!(key_for(&doc, &("part studio", tab), &"c", "b"), key_for(&doc.clone(), &("part studio", tab), &"c", "b"));
    }

    /// User 01-01 (an 8 MB document became 82 MB by being opened): a display is kept in the cache directory only, the
    /// .noshape stays as it was byte for byte; it shows its own content only, for another release too.
    #[test]
    fn a_documents_display_is_kept_outside_its_file() {
        let d = std::env::temp_dir().join(format!("noshape-display-cache-doc-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let file = d.join("doc.noshape");
        drop(noshape_store::Document::create(&file, &[("document/meta", b"{}".as_slice())]).unwrap());
        let before = std::fs::read(&file).unwrap();
        let shelf = Shelf { dir: d.join("cache"), doc: Some(file.clone()) };
        let mut doc = noshape_model::Document::new();
        let slot = ("part studio", doc.tabs[0].id);
        let build = build_id_of("0.5.0", true, Some("c8d74e607a47"), "1:2", "p1");
        let k = key_for(&doc, &slot, &"config", &build).unwrap();
        store(&shelf, &k, &vec![7u32; 3]).unwrap();
        store(&shelf, &variant(&k, "coarse"), &vec![1u32]).unwrap();
        assert!(std::fs::read(&file).unwrap() == before, "the document's file is untouched");
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 2, "nothing beside it but the cache");
        assert_eq!(load::<Vec<u32>>(&shelf, &k), Some(vec![7; 3]));
        assert_eq!(load::<Vec<u32>>(&shelf, &variant(&k, "coarse")), Some(vec![1]), "the coarse level has its own");
        // A copy of the document (the same content at another path) opens on it too.
        assert_eq!(load::<Vec<u32>>(&Shelf { doc: Some(d.join("copy.noshape")), ..shelf.clone() }, &k), Some(vec![7; 3]));
        // Another configuration, or an edit: another key, nothing shown.
        let config2 = key_for(&doc, &slot, &"config 2", &build).unwrap();
        assert_eq!(load::<Vec<u32>>(&shelf, &config2), None);
        let name = std::mem::replace(&mut doc.tabs[0].name, "Renamed".to_string());
        let edited = key_for(&doc, &slot, &"config", &build).unwrap();
        assert_eq!(load::<Vec<u32>>(&shelf, &edited), None);
        doc.tabs[0].name = name;
        // Another release's key: the display of the same content stands in until this build's is kept; one that reads
        // as another type's bytes doesn't.
        let other = key_for(&doc, &slot, &"config", &build_id_of("0.5.1", true, Some("c8d74e607a47"), "1:2", "p1")).unwrap();
        assert_ne!(other, k);
        assert_eq!(load::<Vec<u32>>(&shelf, &other), Some(vec![7; 3]));
        assert_eq!(super::load_keyed::<Vec<u32>>(&shelf, &slot, || Some(other.clone())), Some((other.clone(), vec![7; 3])));
        assert_eq!(load::<u64>(&shelf, &other), None, "another layout");
        assert!(!super::contains(&shelf, &other) && super::contains(&shelf, &k), "kept again for this build");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// What makes a build another: a release's version and OCCT patches, a development build's commit or executable.
    #[test]
    fn a_releases_commit_or_executable_doesnt_make_it_another_build() {
        let build = build_id_of("0.5.0", true, Some("c8d74e607a47"), "1:2", "p1");
        assert_eq!(build_id_of("0.5.0", true, Some("aaa"), "3:4", "p1"), build);
        assert_ne!(build_id_of("0.0.0-dev", false, Some("aaa"), "1:2", "p1"), build_id_of("0.0.0-dev", false, Some("bbb"), "1:2", "p1"));
        assert_ne!(build_id_of("0.0.0-dev", false, None, "1:2", "p1"), build_id_of("0.0.0-dev", false, None, "1:3", "p1"));
        assert_ne!(build_id_of("0.5.0", true, None, "1:2", "p1"), build_id_of("0.5.0", true, None, "1:2", "p2"), "the OCCT patch set");
    }

    /// The display last kept or shown for the tab a document opens on is decoded before the document is read: taken by
    /// the first lookup when its key is that display's, never for another key.
    #[test]
    fn a_documents_last_display_is_decoded_as_it_opens() {
        let d = std::env::temp_dir().join(format!("noshape-display-cache-early-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let file = d.join("doc.noshape");
        let shelf = Shelf { dir: d.join("cache"), doc: Some(file.clone()) };
        let doc = noshape_model::Document::new();
        let slot = ("part studio", doc.tabs[0].id);
        let tag = super::slot_tag(&slot).unwrap();
        let [k, config2] = ["config", "config 2"].map(|c| key_for(&doc, &slot, &c, "b").unwrap());
        let open = || super::prefetch_tags(&shelf, vec![(tag.clone(), super::decode_boxed::<Vec<u32>>)]);
        let decoded = || super::prefetched().lock().get(&file).cloned().and_then(|p| p.early[0].1.wait().lock().as_ref().map(|(key, _)| key.clone()));
        let lookup = |key: &str| super::load_keyed::<Vec<u32>>(&shelf, &slot, || Some(key.to_string())).map(|(_, v)| v);
        open();
        assert_eq!(decoded(), None, "nothing kept yet");
        store(&shelf, &k, &vec![7u32; 3]).unwrap();
        open();
        assert_eq!(decoded(), Some(k.clone()));
        assert_eq!(super::take_early::<Vec<u32>>(&file, "another tab"), None, "only the tab it opens on");
        assert_eq!(lookup(&k), Some(vec![7; 3]));
        assert_eq!(decoded(), None, "taken");
        assert_eq!(lookup(&k), Some(vec![7; 3]), "the next lookup decodes its own");
        open();
        assert_eq!(lookup("edited"), None, "decoded early, another key");
        // Another configuration kept: the early read is dropped, and that one is the last; showing the first makes it
        // the last again.
        open();
        store(&shelf, &config2, &vec![9u32]).unwrap();
        assert!(!super::prefetched().lock().contains_key(&file), "a save drops the early read");
        open();
        assert_eq!(decoded(), Some(config2.clone()));
        assert_eq!(lookup(&k), Some(vec![7; 3]), "the other one's file");
        open();
        assert_eq!(decoded(), Some(k.clone()));
        // The last display evicted: an ordinary miss.
        std::fs::remove_file(path(&shelf.dir, &k)).unwrap();
        open();
        assert_eq!(lookup(&k), None);
        let _ = std::fs::remove_dir_all(&d);
    }
}
