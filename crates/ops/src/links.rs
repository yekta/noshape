//! Links to other documents. A link names a document's file by its path; a document remembers of every file it links
//! to which document and which file it was, so that the link finds it after a rename or a move, made in Noshape or not.
//! A copy is another document and never stands in for the one it was made from, and where two files could be it, none is.

use crate::derived::ExternalRef;
use noshape_model::document::Document;
use noshape_store::{Document as Store, MicroversionId, file_key, same_volume};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::{Duration, Instant};

const META: &str = "links";
/// A file that wasn't found isn't looked for again for this long.
const MISSED_FOR: Duration = Duration::from_secs(30);
/// Looking through the folders under a document's takes no longer than this.
const BELOW: Duration = Duration::from_secs(1);
/// How many of Noshape's own renames and moves are kept.
const MOVES: usize = 1000;
/// Looking through the documents takes no longer than this; cut short it finds nothing.
const PATIENCE: Duration = Duration::from_secs(5);

/// What a document remembers of a file it links to.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Seen {
    /// The document's identity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    id: Option<String>,
    /// The file's key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    file: Option<String>,
    /// Where the user said it is now ([`choose`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    at: Option<PathBuf>,
}

impl Seen {
    /// Where the user said it is, or where Noshape moved it from there.
    fn chosen(&self, state: MicroversionId) -> Option<PathBuf> {
        let at = self.at.clone()?;
        let is_it = |p: &PathBuf| identity_with(p, state).is_some_and(|id| id == self.id || (self.file.is_some() && file_key(p) == self.file));
        Some(at.clone()).filter(is_it).or_else(|| moved_to(&at).filter(is_it))
    }
}

/// A document with a link: its folder and what it remembers.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Holder {
    folder: PathBuf,
    seen: Seen,
}

/// What a link names: a file's path and a state of the document that was there.
pub type Place = (PathBuf, MicroversionId);
/// What a document remembers, by path and state.
type Table = BTreeMap<PathBuf, BTreeMap<String, Seen>>;

static HOLDERS: LazyLock<Mutex<HashMap<Place, Vec<Holder>>>> = LazyLock::new(Default::default);
static FOUND: LazyLock<Mutex<HashMap<Place, PathBuf>>> = LazyLock::new(Default::default);
static MISSED: LazyLock<Mutex<HashMap<Place, Instant>>> = LazyLock::new(Default::default);

/// The file a link to `path` at `state` means: the one there, or where it went.
pub fn file_of(path: &Path, state: MicroversionId) -> Option<PathBuf> {
    let place = (path.to_path_buf(), state);
    if let Some(file) = FOUND.lock().get(&place).filter(|f| f.exists()) {
        return Some(file.clone());
    }
    let holders: Vec<Holder> = HOLDERS.lock().get(&place).cloned().unwrap_or_default();
    let ids: Vec<&str> = holders.iter().filter_map(|h| h.seen.id.as_deref()).collect();
    if identity_with(path, state).is_some_and(|id| id.is_none_or(|id| ids.is_empty() || ids.contains(&id.as_str()))) {
        return Some(path.to_path_buf());
    }
    if MISSED.lock().get(&place).is_some_and(|t| t.elapsed() < MISSED_FOR) {
        return None;
    }
    let found = search(path, state, &holders);
    match &found {
        Some(file) => drop(FOUND.lock().insert(place, file.clone())),
        None => drop(MISSED.lock().insert(place, Instant::now())),
    }
    found
}

/// Where the document that was at `path` went, when a link to it found it elsewhere; `path` while a file is there. (Looks
/// for nothing.)
pub fn now_at(path: &Path) -> PathBuf {
    if path.exists() {
        return path.to_path_buf();
    }
    FOUND.lock().iter().find(|((p, _), f)| p == path && f.exists()).map_or_else(|| path.to_path_buf(), |(_, f)| f.clone())
}

/// What a tab shows of other documents.
pub fn places(doc: &Document) -> Vec<Place> {
    let drawings = doc.ordered_tabs().into_iter().filter_map(|t| match &t.content {
        noshape_model::document::TabContent::Drawing(d) => Some(d),
        _ => None,
    });
    let pinned = drawings.flat_map(crate::workspace_update::drawing_keys).filter_map(ExternalRef::parse).map(|r| (r.path, r.microversion));
    linked(doc, []).into_iter().chain(pinned).collect::<BTreeSet<_>>().into_iter().collect()
}

/// The linked files of `places` that aren't found, each once. (Looks for them: off the UI thread.)
pub fn missing(places: &[Place]) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = places.iter().filter(|(path, state)| file_of(path, *state).is_none()).map(|(path, _)| path.clone()).collect();
    out.dedup();
    out
}

/// What the document linked as `path` was called: its file's name.
pub fn name_at(path: &Path) -> String {
    path.file_stem().unwrap_or_default().to_string_lossy().into_owned()
}

/// The document linked as `path` is the one at `file`, the user says: every link to it that `file` has the state of goes
/// there from now on.
pub fn choose(store: &mut Store, doc: &Document, path: &Path, file: &Path) -> anyhow::Result<()> {
    let name = file.file_name().unwrap_or_default().to_string_lossy().into_owned();
    if store.is_read_only() {
        anyhow::bail!("This document is read-only.");
    }
    let file = std::fs::canonicalize(file).map_err(|_| anyhow::anyhow!("{name} could not be read."))?;
    Store::open_read_only(&file).map_err(|e| anyhow::anyhow!("{name} could not be read: {e}"))?;
    let links: BTreeSet<Place> = places(doc).into_iter().filter(|(p, _)| p == path).collect();
    let fits: BTreeSet<Place> = links.into_iter().filter(|(_, state)| identity_with(&file, *state).is_some()).collect();
    if fits.is_empty() {
        anyhow::bail!("{name} doesn't have the version this document uses.");
    }
    let mut all = table(store);
    for (path, state) in &fits {
        let seen = Seen { id: identity_with(&file, *state).flatten(), file: file_key(&file), at: Some(file.clone()) };
        all.entry(path.clone()).or_default().insert(state.to_string(), seen);
        let place = (path.clone(), *state);
        HOLDERS.lock().remove(&place);
        MISSED.lock().remove(&place);
        FOUND.lock().insert(place, file.clone());
    }
    remember(store, &fits, &all);
    write(store, &all);
    Ok(())
}

pub(crate) fn forget() {
    HOLDERS.lock().clear();
    FOUND.lock().clear();
    MISSED.lock().clear();
}

/// The identity (if it has one) of the document at `path`, when it holds `state`.
fn identity_with(path: &Path, state: MicroversionId) -> Option<Option<String>> {
    let store = Store::open_read_only(path).ok()?;
    store.microversion(state).ok()?;
    store.identity().ok()
}

fn search(path: &Path, state: MicroversionId, holders: &[Holder]) -> Option<PathBuf> {
    if let Some(chosen) = holders.iter().find_map(|h| h.seen.chosen(state)) {
        return Some(chosen);
    }
    if let Some(moved) = moved_to(path).filter(|p| is_moved(p, state, holders)) {
        return Some(moved);
    }
    let since = Instant::now();
    let mut folders: Vec<PathBuf> = holders.iter().map(|h| h.folder.clone()).chain(path.parent().map(Path::to_path_buf)).collect();
    folders.sort();
    folders.dedup();
    let beside: Vec<PathBuf> = folders.iter().flat_map(|d| documents_in(d)).filter(|p| p != path).collect();
    let library: Vec<PathBuf> = crate::derived::library_documents().into_iter().filter(|p| p != path && !beside.contains(p)).collect();
    let files: Vec<&str> = holders.iter().filter_map(|h| h.seen.file.as_deref()).collect();
    let the_file = |p: &&PathBuf| file_key(p).is_some_and(|k| files.contains(&k.as_str())) && identity_with(p, state).is_some();
    if !files.is_empty()
        && let Some(p) = beside.iter().chain(&library).chain(&below(&folders)).find(the_file)
    {
        return Some(p.clone());
    }
    // It went to another disk or computer. (On its own disk it would have kept its key: what is there is a copy.)
    let folder = path.parent().unwrap_or(path);
    for tier in [&beside, &library] {
        let mut fits = Vec::new();
        for p in tier.iter().filter(|p| files.is_empty() || !same_volume(p, folder)) {
            if since.elapsed() > PATIENCE {
                return None;
            }
            if is_it(p, path, state, holders) {
                fits.push(p);
            }
        }
        if !fits.is_empty() {
            return if let [one] = fits[..] { Some(one.clone()) } else { None };
        }
    }
    None
}

/// Whether the document at `file` is the one that was at `path`: by its identity, or, where none is remembered (links older
/// than that), by its file's name or its being renamed in Noshape.
fn is_it(file: &Path, path: &Path, state: MicroversionId, holders: &[Holder]) -> bool {
    let Some(id) = identity_with(file, state) else { return false };
    let mut ids = holders.iter().filter_map(|h| h.seen.id.as_ref()).peekable();
    if ids.peek().is_some() {
        return id.is_some_and(|id| ids.any(|i| *i == id));
    }
    let Ok((name, given_to)) = Store::open_read_only(file).and_then(|s| s.given_name()) else { return false };
    let stem = |p: &Path| p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    file.file_name() == path.file_name() || (given_to == stem(path) && crate::doc_library::sanitize_name(&name) == stem(file))
}

/// The documents in the folders under these, the near ones first (not the user's whole home, nor a whole disk).
fn below(folders: &[PathBuf]) -> Vec<PathBuf> {
    let home = noshape_scene::expand_home("~");
    let whole = |d: &PathBuf| d.parent().is_none() || Path::new(&*home).starts_with(d);
    let inside = |d: &Path| {
        let all = std::fs::read_dir(d).into_iter().flatten().flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir()));
        all.map(|e| e.path()).filter(|p| p.extension().is_none() && !p.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.'))).collect::<Vec<_>>()
    };
    let since = Instant::now();
    let mut next: std::collections::VecDeque<PathBuf> = folders.iter().filter(|d| !whole(d)).flat_map(|d| inside(d)).collect();
    let mut out = Vec::new();
    while let Some(d) = next.pop_front().filter(|_| since.elapsed() < BELOW) {
        out.extend(documents_in(&d));
        next.extend(inside(&d));
    }
    out
}

fn moves_file() -> PathBuf {
    noshape_scene::config_dir().join("moved.json")
}

fn moves() -> Vec<(PathBuf, PathBuf)> {
    std::fs::read(moves_file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// A document or folder Noshape renamed or moved.
pub(crate) fn note_move(from: &Path, to: &Path) {
    let to = std::fs::canonicalize(to).unwrap_or_else(|_| to.to_path_buf());
    if from == to {
        return;
    }
    let mut all = moves();
    all.push((from.to_path_buf(), to));
    let over = all.len().saturating_sub(MOVES);
    if let Err(e) = std::fs::write(moves_file(), serde_json::to_vec(&all[over..]).unwrap_or_default()) {
        log::warn!("where {} went was not noted: {e}", from.display());
    }
}

/// Where Noshape's own renames and moves took the document that was at `path`.
fn moved_to(path: &Path) -> Option<PathBuf> {
    let mut at = path.to_path_buf();
    for (from, to) in moves() {
        if let Ok(rest) = at.strip_prefix(&from) {
            at = if rest.as_os_str().is_empty() { to } else { to.join(rest) };
        }
    }
    (at != path).then_some(at)
}

/// Whether the document at `file`, where Noshape took it, still is the one linked to.
fn is_moved(file: &Path, state: MicroversionId, holders: &[Holder]) -> bool {
    let Some(id) = identity_with(file, state) else { return false };
    let seen: Vec<&Seen> = holders.iter().map(|h| &h.seen).filter(|s| s.id.is_some() || s.file.is_some()).collect();
    seen.is_empty() || seen.iter().any(|s| (s.id.is_some() && s.id == id) || (s.file.is_some() && s.file == file_key(file)))
}

fn documents_in(folder: &Path) -> Vec<PathBuf> {
    let files = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path());
    files.filter(|p| p.extension().is_some_and(|e| e == crate::doc_library::EXT)).collect()
}

/// What `doc` links to, `data` the tabs' JSON to look through besides.
fn linked<'a>(doc: &Document, data: impl IntoIterator<Item = &'a [u8]>) -> BTreeSet<Place> {
    let refs = crate::workspace_update::version_refs(doc).into_iter().map(|(_, r)| r);
    refs.chain(data.into_iter().flat_map(keys_in)).map(|r| (r.path, r.microversion)).collect()
}

/// The `ext:` keys in a tab's JSON.
fn keys_in(json: &[u8]) -> Vec<ExternalRef> {
    let Some(text) = json.starts_with(b"{").then(|| std::str::from_utf8(json).ok()).flatten() else { return Vec::new() };
    let mut out = Vec::new();
    for (at, _) in text.match_indices("ext:") {
        let rest = &text[at..];
        let mut escaped = false;
        let end = rest.find(|c| {
            let quote = c == '"' && !escaped;
            escaped = c == '\\' && !escaped;
            quote
        });
        let Some(Ok(key)) = end.map(|e| serde_json::from_str::<String>(&format!("\"{}\"", &rest[..e]))) else { continue };
        // A custom feature's type ends with the feature's name, a derived part's source with what was picked there.
        let key = if text[..at].ends_with(noshape_model::custom::TYPE_PREFIX) { key.rsplit_once(':').map_or("", |(k, _)| k) } else { key.split('\t').next().unwrap_or("") };
        out.extend(ExternalRef::parse(key));
    }
    out
}

/// Reads what another document, `doc` in `store`, remembers of its links.
pub(crate) fn read_from(store: &Store, doc: &Document, blobs: &BTreeMap<String, Vec<u8>>) {
    let links = linked(doc, blobs.values().map(Vec::as_slice));
    remember(store, &links, &table(store));
}

/// As [`read_from`] for a document being opened, and notes what the files it links to are now: what finds them later.
pub(crate) fn note(store: &mut Store, doc: &Document, blobs: &BTreeMap<String, Vec<u8>>) {
    let links = linked(doc, blobs.values().map(Vec::as_slice));
    let old = table(store);
    let mut new = Table::new();
    for (path, state) in &links {
        let before = old.get(path).and_then(|t| t.get(&state.to_string())).cloned().unwrap_or_default();
        let seen = seen_now(path, *state, before);
        itself(store, path, *state, &seen);
        new.entry(path.clone()).or_default().insert(state.to_string(), seen);
    }
    remember(store, &links, &new);
    if new != old {
        write(store, &new);
    }
}

/// Notes the files the links in `changed`, tabs just committed, name for the first time.
pub(crate) fn note_new<'a>(store: &mut Store, doc: &Document, changed: impl Iterator<Item = &'a [u8]> + Clone) {
    let holds = |data: &[u8], what: &str| std::str::from_utf8(data).is_ok_and(|t| t.contains(what));
    if !changed.clone().any(|d| holds(d, "ext:") || holds(d, "\"external\":{")) {
        return;
    }
    let links = linked(doc, changed);
    let mut all = table(store);
    let new: Vec<&Place> = links.iter().filter(|(path, state)| !all.get(path).is_some_and(|t| t.contains_key(&state.to_string()))).collect();
    if new.is_empty() {
        return;
    }
    for (path, state) in new {
        all.entry(path.clone()).or_default().insert(state.to_string(), seen_now(path, *state, Seen::default()));
    }
    remember(store, &links, &all);
    write(store, &all);
}

/// The file at `path` as it is now, when it still is the one that was seen `before`.
fn seen_now(path: &Path, state: MicroversionId, before: Seen) -> Seen {
    let file = file_key(path);
    if file.is_none() || (before.id.is_some() && before.file == file) {
        return before;
    }
    match identity_with(path, state) {
        Some(id) if before.id.is_none() || before.id == id => Seen { id, file, at: None },
        _ => before,
    }
}

/// A link to a version of the document itself, which was renamed.
fn itself(store: &Store, path: &Path, state: MicroversionId, seen: &Seen) {
    if path.exists() || store.microversion(state).is_err() {
        return;
    }
    let same_file = seen.file.is_some() && seen.file == file_key(store.path());
    if same_file || (seen.id.is_some() && seen.id == store.identity().ok().flatten()) {
        FOUND.lock().insert((path.to_path_buf(), state), store.path().to_path_buf());
    }
}

fn table(store: &Store) -> Table {
    store.get_meta(META).ok().flatten().and_then(|t| serde_json::from_slice(&t).ok()).unwrap_or_default()
}

fn write(store: &mut Store, table: &Table) {
    if store.is_read_only() {
        return;
    }
    let written = serde_json::to_vec(table).map(|t| store.set_meta(META, (!table.is_empty()).then_some(t.as_slice())));
    if !matches!(written, Ok(Ok(()))) {
        log::warn!("{}: what it links to was not noted", store.path().display());
    }
}

fn remember(store: &Store, links: &BTreeSet<Place>, table: &Table) {
    let folder = store.path().parent().map(Path::to_path_buf).unwrap_or_default();
    let mut holders = HOLDERS.lock();
    for (path, state) in links {
        let holder = Holder { folder: folder.clone(), seen: table.get(path).and_then(|t| t.get(&state.to_string())).cloned().unwrap_or_default() };
        let list = holders.entry((path.clone(), *state)).or_default();
        if !list.contains(&holder) {
            list.push(holder);
        }
    }
}
