//! The display cache (lead 11-06: "how Onshape opens instantly"): a tab's last displayed model kept in the user cache
//! directory, so opening it shows that model at once while the real regeneration runs (view-only until that lands).
//! Keyed by the whole document's content, what the tab adds (its id, configuration, …) and the build, so an edit never
//! shows a stale model; another build's display of the same content stands in too (a new release opens at once: a note
//! finds it by the saved state, [`note_state`]), as every cached display does only until the regeneration replaces it. Never in the .noshape: it made an 8 MB document
//! 82 MB (user 01-01; `noshape_store` takes out what older builds wrote there). In `paths::cache_dir()/displays`, at
//! most [`CAP_BYTES`], the least recently used evicted.
//! The studios keep their own snapshot types (Part Studio display, assembly occurrences, drawing sheets).

use crate::display_layout::layout_of;
use gpui_kit::*;
use noshape_ops::session::{SavedState, Session};
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// File header: the format of what follows (the value's layout, [`layout_of`], then zstd-compressed bincode).
const MAGIC: &[u8; 8] = b"NSDISP03";
/// The header of files up to 0.4.127: no layout follows.
const MAGIC_WITHOUT_LAYOUT: &[u8; 8] = b"NSDISP02";
/// The cache directory's size bound.
const CAP_BYTES: u64 = 1 << 30;
/// The largest display kept, uncompressed: a larger one would push the other documents' out.
const LARGEST_BYTES: u64 = 1 << 30;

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

/// Where a tab's displays are kept: the cache directory, the document whose last displays it notes, and its saved
/// state, by which another build's display of it is found.
#[derive(Clone, Debug)]
pub struct Shelf {
    pub dir: PathBuf,
    pub doc: Option<PathBuf>,
    pub state: Option<SavedState>,
}

impl Shelf {
    /// The app's: the user cache directory and the document at `doc`.
    pub fn app(doc: &Path) -> Self {
        Self { dir: default_dir(), doc: Some(doc.to_path_buf()), state: None }
    }

    /// The app's, for the open document of `session`.
    pub fn of(session: &Session) -> Self {
        Self { state: Some(session.saved_state()), ..Self::app(&session.path) }
    }

    /// A directory only (tests).
    pub fn dir(dir: &Path) -> Self {
        Self { dir: dir.to_path_buf(), doc: None, state: None }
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
    key(doc, &studio_slot(tab), &(config, fine))
}

/// A Part Studio tab's slot.
pub fn studio_slot(tab: noshape_model::document::TabId) -> (&'static str, noshape_model::document::TabId) {
    ("part studio", tab)
}

pub(crate) fn key_for(doc: &noshape_model::Document, slot: &impl Serialize, extra: &impl Serialize, build: &str) -> Option<String> {
    let tag = slot_tag(slot)?;
    // Binary: a large document's numbers hashed as their bytes, not printed as text (asm 11-22: hashing a 400 MB
    // document's JSON took 1.7-2.0 s of its 2.4-2.7 s cached first frame). JSON if bincode can't write a value.
    let mut h = content_hash(|w| bincode::serialize_into(&mut *w, doc).ok()).or_else(|| content_hash(|w| serde_json::to_writer(&mut *w, doc).ok()))?;
    serde_json::to_writer(&mut h, slot).ok()?;
    serde_json::to_writer(&mut h, extra).ok()?;
    Some(format!("{tag}.{}.{}", h.finalize().to_hex(), build_tag(build)))
}

/// A build as its keys end.
fn build_tag(build: &str) -> String {
    blake3::hash(build.as_bytes()).to_hex()[..16].to_string()
}

/// Whether this build made what `key` names.
fn made_here(key: &str) -> bool {
    key.rsplit_once('.').is_some_and(|(_, build)| build == build_tag(build_id()))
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

/// A kept display's layout, if its file says, and its compressed value; None in a format this build doesn't know.
fn parts(body: &[u8]) -> Option<(Option<&[u8]>, &[u8])> {
    if let Some(packed) = body.strip_prefix(MAGIC_WITHOUT_LAYOUT.as_slice()) {
        return Some((None, packed));
    }
    let (layout, packed) = body.strip_prefix(MAGIC.as_slice())?.split_at_checked(32)?;
    Some((Some(layout), packed))
}

/// Compressed at the fastest level, with repeats seen however far apart they are (a large display's are many MB apart).
fn pack(raw: &[u8]) -> std::io::Result<Vec<u8>> {
    let mut z = zstd::bulk::Compressor::new(1)?;
    z.long_distance_matching(true)?;
    z.window_log(raw.len().max(1).ilog2().saturating_add(1).clamp(17, 30))?;
    z.compress(raw)
}

/// What was compressed, at most [`LARGEST_BYTES`] of it (a file up to 0.4.127 doesn't say how much that is).
fn unpack(packed: &[u8]) -> Option<Vec<u8>> {
    if let Some(size) = zstd::zstd_safe::get_frame_content_size(packed).ok()? {
        return (size <= LARGEST_BYTES).then(|| zstd::bulk::decompress(packed, size as usize).ok())?;
    }
    let mut raw = Vec::new();
    zstd::Decoder::new(packed).ok()?.take(LARGEST_BYTES + 1).read_to_end(&mut raw).ok()?;
    (raw.len() as u64 <= LARGEST_BYTES).then_some(raw)
}

fn decode<T: DeserializeOwned>(body: &[u8]) -> Option<T> {
    bincode::deserialize(&unpack(parts(body)?.1)?).ok()
}

/// Another build's display, if it reads as what that build wrote: encoded again it is the same bytes, and its fields
/// have the names they had there.
fn decode_from_another_build<T: DeserializeOwned + Serialize>(body: &[u8]) -> Option<T> {
    let (layout, packed) = parts(body)?;
    let raw = unpack(packed)?;
    let value: T = bincode::deserialize(&raw).ok()?;
    if bincode::serialize(&value).ok()? != raw {
        return None;
    }
    layout.is_none_or(|l| layout_of(&value).is_some_and(|own| own == l)).then_some(value)
}

/// What is cached under `key`, if anything, else another build's of the same content; what this build didn't make only
/// when it reads as this build's type ([`decode_from_another_build`]).
pub fn load<T: DeserializeOwned + Serialize>(shelf: &Shelf, key: &str) -> Option<T> {
    let own = path(&shelf.dir, key);
    if made_here(key)
        && let Some(v) = std::fs::read(&own).ok().and_then(|body| decode(&body))
    {
        used(shelf, key);
        return Some(v);
    }
    let mut others = same_content(&shelf.dir, key);
    others.sort_by_key(|p| *p != own);
    others.into_iter().filter(|p| *p != own || !made_here(key)).find_map(|p| decode_from_another_build(&std::fs::read(p).ok()?))
}

/// The note of the display kept for the saved state of `shelf`'s document: named by the state's own bytes, which every
/// build reads alike, not by a key, which changes with the document's types. `same` is what else the display depends on.
fn note_path(shelf: &Shelf, state: &SavedState, slot: &impl Serialize, same: &impl Serialize) -> Option<PathBuf> {
    let mut h = blake3::Hasher::new();
    h.update(state.id()?.as_bytes());
    serde_json::to_writer(&mut h, same).ok()?;
    Some(shelf.dir.join(format!("{}.{}.same", slot_tag(slot)?, h.finalize().to_hex())))
}

/// Notes that `key`'s display is that of `doc` as it is saved, so the next build finds it; nothing when something in
/// `doc` isn't saved.
pub fn note_state(shelf: &Shelf, doc: &noshape_model::Document, slot: &impl Serialize, same: &impl Serialize, key: &str) {
    let Some(state) = &shelf.state else { return };
    let Some(note) = note_path(shelf, state, slot, same) else { return };
    if std::fs::read_to_string(&note).is_ok_and(|noted| noted == key) {
        touch(&note);
        return;
    }
    if state.holds(doc)
        && let Err(e) = write_whole(&note, key.as_bytes())
    {
        log::warn!("could not note the display of the saved state: {e}");
    }
}

/// The key of the display noted for `doc`, if `doc` is exactly its saved state.
fn noted_key(shelf: &Shelf, doc: &noshape_model::Document, slot: &impl Serialize, same: &impl Serialize) -> Option<String> {
    let state = shelf.state.as_ref()?;
    let noted = std::fs::read_to_string(note_path(shelf, state, slot, same)?).ok()?;
    let is_key = noted.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.') && tag(&noted) == slot_tag(slot)?;
    (is_key && contains(shelf, &noted) && state.holds(doc)).then_some(noted)
}

/// The key to show a display from while `key`'s is made: `key` itself once this build kept it, else the one noted for
/// the same saved state ([`note_state`]), whichever build made it.
pub fn kept_key(shelf: &Shelf, doc: &noshape_model::Document, slot: &impl Serialize, same: &impl Serialize, key: &str) -> String {
    let noted = || noted_key(shelf, doc, slot, same);
    Some(key).filter(|key| !contains(shelf, key)).and_then(|_| noted()).unwrap_or_else(|| key.to_string())
}

/// A value kept as JSON inside the file (document data's serde attributes need a self-describing format): what another
/// build renamed or retyped in it is told by its text.
pub struct Json<T>(pub T);

impl<T: Serialize> Serialize for Json<T> {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_bytes(&serde_json::to_vec(&self.0).map_err(serde::ser::Error::custom)?)
    }
}

impl<'de, T: DeserializeOwned> serde::Deserialize<'de> for Json<T> {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let text = Vec::<u8>::deserialize(d)?;
        noshape_model::deep_names::read_json(&text).map(Json).map_err(serde::de::Error::custom)
    }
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
    touch(&path(&shelf.dir, key));
    note_last(shelf, key);
}

fn touch(file: &Path) {
    if let Ok(f) = std::fs::File::options().write(true).open(file) {
        let _ = f.set_modified(std::time::SystemTime::now());
    }
}

/// `load` of `key(doc, slot, extra)`, the slot's last display decoded as the document opened (`decode_early`) or
/// meanwhile on a thread of its own, used only if it is that key's; else what `same` finds ([`kept_key`]). Returns the
/// key too.
pub fn load_for<T: DeserializeOwned + Serialize + Send + 'static>(
    shelf: &Shelf,
    doc: &noshape_model::Document,
    slot: &impl Serialize,
    extra: &impl Serialize,
    same: Option<&impl Serialize>,
) -> Option<(String, T)> {
    load_keyed(shelf, slot, || key(doc, slot, extra), |key| same.map(|same| kept_key(shelf, doc, slot, same, key)))
}

fn load_keyed<T: DeserializeOwned + Serialize + Send + 'static>(
    shelf: &Shelf,
    slot: &impl Serialize,
    key: impl FnOnce() -> Option<String>,
    kept: impl FnOnce(&str) -> Option<String>,
) -> Option<(String, T)> {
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
    let value = load(shelf, kept(&key).as_deref().unwrap_or(&key))?;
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

/// Keep `value` under `key` (then evicted to size); an error for one larger than [`LARGEST_BYTES`].
pub fn store<T: Serialize>(shelf: &Shelf, key: &str, value: &T) -> std::io::Result<()> {
    if bincode::serialized_size(value).map_err(std::io::Error::other)? > LARGEST_BYTES {
        return Err(std::io::Error::other("the display is too large to keep"));
    }
    let raw = bincode::serialize(value).map_err(std::io::Error::other)?;
    let mut bytes = MAGIC.to_vec();
    bytes.extend(layout_of(value).unwrap_or_default());
    bytes.extend(pack(&raw)?);
    drop(raw);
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
    use super::{Shelf, build_id, build_id_of, evict, kept_key, key_for, load, note_state, path, store, variant};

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
        for damaged in [b"NSDISP03garbage".as_slice(), b"NSDISP03", b"NSDISP02", b""] {
            std::fs::write(path(&d, "k1"), damaged).unwrap();
            assert_eq!(load::<(Vec<u32>, String)>(&shelf, "k1"), None);
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    /// User 01-01: what repeats in a display is kept once, 40 MB apart too (the compression's own reach was half a MB).
    #[test]
    fn a_repeat_far_off_costs_nothing() {
        let d = std::env::temp_dir().join(format!("noshape-display-cache-far-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let shelf = Shelf::dir(&d);
        // (Numbers that don't compress by themselves.)
        let mut n = 1u64;
        let mut noise = |len: usize| -> Vec<u64> {
            (0..len)
                .map(|_| {
                    n ^= n << 13;
                    n ^= n >> 7;
                    n ^= n << 17;
                    n
                })
                .collect()
        };
        let (mesh, between) = (noise(1 << 17), noise(5 << 20));
        store(&shelf, "once", &(&mesh, &between)).unwrap();
        store(&shelf, "twice", &(&mesh, &between, &mesh)).unwrap();
        let size = |key: &str| std::fs::metadata(path(&d, key)).unwrap().len();
        assert!(size("twice") < size("once") + (1 << 16), "{} and {} bytes for a repeat of 1 MB", size("once"), size("twice"));
        assert!(load::<(Vec<u64>, Vec<u64>, Vec<u64>)>(&shelf, "twice") == Some((mesh.clone(), between, mesh)));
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
        let shelf = Shelf { dir: d.join("cache"), doc: Some(file.clone()), state: None };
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
        assert_eq!(super::load_keyed::<Vec<u32>>(&shelf, &slot, || Some(other.clone()), |_| None), Some((other.clone(), vec![7; 3])));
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
        let shelf = Shelf { dir: d.join("cache"), doc: Some(file.clone()), state: None };
        let doc = noshape_model::Document::new();
        let slot = ("part studio", doc.tabs[0].id);
        let tag = super::slot_tag(&slot).unwrap();
        let [k, config2] = ["config", "config 2"].map(|c| key_for(&doc, &slot, &c, build_id()).unwrap());
        let open = || super::prefetch_tags(&shelf, vec![(tag.clone(), super::decode_boxed::<Vec<u32>>)]);
        let decoded = || super::prefetched().lock().get(&file).cloned().and_then(|p| p.early[0].1.wait().lock().as_ref().map(|(key, _)| key.clone()));
        let lookup = |key: &str| super::load_keyed::<Vec<u32>>(&shelf, &slot, || Some(key.to_string()), |_| None).map(|(_, v)| v);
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

    /// A saved document with a Part Studio, as the app has it open.
    fn saved(dir: &std::path::Path) -> noshape_ops::Ctx {
        let _ = std::fs::remove_dir_all(dir);
        std::fs::create_dir_all(dir).unwrap();
        let mut ctx = noshape_ops::Ctx::new();
        call(&mut ctx, "document_create", serde_json::json!({ "path": dir.join("a.noshape") }));
        ctx
    }

    fn call(ctx: &mut noshape_ops::Ctx, tool: &str, args: serde_json::Value) {
        noshape_ops::registry::run(ctx, noshape_ops::registry::by_tool_name(tool).unwrap(), &args).unwrap_or_else(|e| panic!("{tool}: {}", e.to_json()));
    }

    /// What another build kept of the saved state: its key has another content too (a document type changed).
    fn kept_by_another_build(shelf: &Shelf, doc: &noshape_model::Document, slot: &impl serde::Serialize, same: &impl serde::Serialize, value: &impl serde::Serialize) -> String {
        let mut as_theirs = doc.clone();
        as_theirs.tabs[0].name.push_str(" in their words");
        let key = key_for(&as_theirs, slot, same, "another build").unwrap();
        store(shelf, &key, value).unwrap();
        note_state(shelf, doc, slot, same, &key);
        key
    }

    /// After an update: the picture another build kept is found by the saved state, for exactly that tab, configuration
    /// and fineness, and for no edit.
    #[test]
    fn another_builds_picture_is_found_by_the_saved_state_alone() {
        let d = std::env::temp_dir().join(format!("noshape-display-cache-state-{}", std::process::id()));
        let mut ctx = saved(&d);
        let shelf = |ctx: &mut noshape_ops::Ctx| Shelf { state: Some(ctx.doc(None).unwrap().session.saved_state()), ..Shelf::dir(&d.join("cache")) };
        let (at, doc) = (shelf(&mut ctx), ctx.doc(None).unwrap().doc().clone());
        let slot = super::studio_slot(doc.tabs[0].id);
        let (same, own) = (("config", false), super::studio_key(&doc, doc.tabs[0].id, &"config", false).unwrap());
        let theirs = kept_by_another_build(&at, &doc, &slot, &same, &vec![7u32; 3]);
        assert!(!super::shows(&theirs, &own), "told by its content it isn't this document's");

        assert_eq!(kept_key(&at, &doc, &slot, &same, &own), theirs);
        assert_eq!(load::<Vec<u32>>(&at, &theirs), Some(vec![7; 3]));
        let missed = |what: &str, found: String| assert_eq!(found, own, "{what}");
        missed("another configuration", kept_key(&at, &doc, &slot, &("config 2", false), &own));
        missed("finer", kept_key(&at, &doc, &slot, &("config", true), &own));
        missed("another tab", kept_key(&at, &doc, &super::studio_slot(noshape_model::document::TabId::new_random()), &same, &own));
        missed("no saved state", kept_key(&Shelf { state: None, ..at.clone() }, &doc, &slot, &same, &own));
        let mut edited = doc.clone();
        edited.tabs[0].name = "Not saved yet".into();
        missed("an edit that isn't saved", kept_key(&at, &edited, &slot, &same, &own));

        call(&mut ctx, "tab_rename", serde_json::json!({ "tab": doc.tabs[0].name, "name": "Renamed" }));
        let (later, renamed) = (shelf(&mut ctx), ctx.doc(None).unwrap().doc().clone());
        missed("a later state", kept_key(&later, &renamed, &slot, &same, &own));
        missed("the document of another state", kept_key(&at, &renamed, &slot, &same, &own));
        note_state(&at, &renamed, &slot, &("config 3", false), &theirs);
        missed("a state that isn't the document's is never noted", kept_key(&at, &doc, &slot, &("config 3", false), &own));

        // This build's own, once kept; and a note whose picture is gone finds nothing.
        store(&at, &own, &vec![8u32; 3]).unwrap();
        assert_eq!(kept_key(&at, &doc, &slot, &same, &own), own);
        std::fs::remove_file(path(&at.dir, &own)).unwrap();
        std::fs::remove_file(path(&at.dir, &theirs)).unwrap();
        assert_eq!(kept_key(&at, &doc, &slot, &same, &own), own);
        drop(ctx);
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// Another build's picture is read only as what that build wrote: a field it named, typed or placed otherwise, a
    /// format this build doesn't know and a damaged file are all no picture, never an error or other values.
    #[test]
    fn another_builds_picture_is_never_misread() {
        use serde::{Deserialize, Serialize};
        #[derive(Serialize, Deserialize, Debug, PartialEq)]
        struct Theirs {
            width: u32,
            height: u32,
        }
        #[derive(Serialize, Deserialize, Debug, PartialEq)]
        struct Swapped {
            height: u32,
            width: u32,
        }
        #[derive(Serialize, Deserialize, Debug, PartialEq)]
        struct Retyped {
            width: f32,
            height: u32,
        }
        let d = std::env::temp_dir().join(format!("noshape-display-cache-layout-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let (shelf, key) = (Shelf::dir(&d), key_for(&noshape_model::Document::new(), &"tab", &(), "another build").unwrap());
        let theirs = Theirs { width: 2, height: 3 };
        store(&shelf, &key, &theirs).unwrap();
        assert_eq!(load::<Theirs>(&shelf, &key).as_ref(), Some(&theirs));
        assert_eq!(load::<Swapped>(&shelf, &key), None);
        assert_eq!(load::<Retyped>(&shelf, &key), None);

        let whole = std::fs::read(path(&d, &key)).unwrap();
        let written = |bytes: &[u8]| std::fs::write(path(&d, &key), bytes).unwrap();
        written(&[b"NSDISP99", &whole[8..]].concat());
        assert_eq!(load::<Theirs>(&shelf, &key), None, "a later format");
        for cut in [0, 7, 8, 30, 40, whole.len() - 1] {
            written(&whole[..cut]);
            assert_eq!(load::<Theirs>(&shelf, &key), None, "cut at {cut}");
        }
        // 0.4.127 and older wrote no layout, and compressed without saying how much.
        let older = zstd::encode_all(bincode::serialize(&theirs).unwrap().as_slice(), 1).unwrap();
        written(&[b"NSDISP02", older.as_slice()].concat());
        assert_eq!(load::<Theirs>(&shelf, &key).as_ref(), Some(&theirs));
        written(&[b"NSDISP02", &older[..older.len() - 1]].concat());
        assert_eq!(load::<Theirs>(&shelf, &key), None, "cut");

        // JSON inside: its names are its own.
        store(&shelf, &key, &super::Json(&theirs)).unwrap();
        assert_eq!(load::<super::Json<Theirs>>(&shelf, &key).map(|j| j.0).as_ref(), Some(&theirs));
        assert!(load::<super::Json<Swapped>>(&shelf, &key).is_none());
        std::fs::remove_dir_all(&d).unwrap();
    }
}
