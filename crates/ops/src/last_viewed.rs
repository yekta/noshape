//! How a document was last viewed, per user (live ws-open-1119: a document reopens on the workspace last viewed, from
//! Recently opened, Owned by me or a link alike, and on the same tab; the document's default workspace stays Main), and
//! the configuration chosen in each of its tabs. Kept in the user's config folder, not in the document: viewing it
//! changes nothing in it.

use noshape_model::configuration::ConfigValues;
use noshape_model::document::TabId;
use noshape_store::BranchId;
use serde_json::{Map, Value, json};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Default)]
pub struct Viewed {
    pub branch: Option<BranchId>,
    pub tab: Option<TabId>,
}

/// One writer at a time: each change reads the file, changes one entry and writes it back.
static WRITING: parking_lot::Mutex<()> = parking_lot::Mutex::new(());

fn file(dir: &Path) -> PathBuf {
    dir.join("last-viewed.json")
}

fn load(dir: &Path) -> Map<String, Value> {
    std::fs::read_to_string(file(dir)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// Written beside the file and moved over it: a kill half-way leaves the last one whole.
fn save(dir: &Path, all: Map<String, Value>) {
    let _ = std::fs::create_dir_all(dir);
    let tmp = dir.join(format!("last-viewed.json.{}.tmp", std::process::id()));
    if std::fs::write(&tmp, Value::Object(all).to_string()).is_ok() && std::fs::rename(&tmp, file(dir)).is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
}

fn key(path: &Path) -> String {
    crate::doc_library::canonical(path).to_string_lossy().into_owned()
}

fn parse(v: &Value) -> Viewed {
    Viewed { branch: serde_json::from_value(v["branch"].clone()).ok(), tab: v["tab"].as_u64().map(TabId) }
}

/// Where `path` was last viewed.
pub fn get(path: &Path) -> Viewed {
    get_in(&noshape_scene::config_dir(), path)
}

/// Note the workspace and tab `path` shows now (a write only when they changed).
pub fn note(path: &Path, branch: BranchId, tab: Option<TabId>) {
    note_in(&noshape_scene::config_dir(), path, branch, tab);
}

/// The values chosen in `tab` of the document at `path` in `place`, the workspace or version shown
/// ([`crate::session::Session::place`]; None: the workspace last viewed): each place has its own (live 01-02, "Chosen
/// configuration values are kept when one comes back"). None: none ever were.
pub fn config(path: &Path, place: Option<&str>, tab: TabId) -> Option<ConfigValues> {
    let last = || get(path).branch.map(|b| b.to_string());
    let place = place.map(str::to_string).or_else(last)?;
    if let Some(c) = WAITING.lock().choices.iter().find(|c| c.is_for(path, &place, tab)) {
        return Some(c.values.clone());
    }
    config_in(&noshape_scene::config_dir(), path, &place, tab)
}

/// Note the values chosen in `tab` in `place`.
pub fn note_config(path: &Path, place: &str, tab: TabId, values: &ConfigValues) {
    note_config_in(&noshape_scene::config_dir(), path, place, tab, values);
}

/// [`note_config`] on a thread of its own, at once: of choices that come faster than they are written only a tab's last
/// one is.
pub fn note_config_soon(path: &Path, place: &str, tab: TabId, values: &ConfigValues) {
    let mut waiting = WAITING.lock();
    waiting.choices.retain(|c| !c.is_for(path, place, tab));
    waiting.choices.push(Choice { path: path.to_path_buf(), place: place.to_string(), tab, values: values.clone() });
    if std::mem::replace(&mut waiting.writing, true) {
        return;
    }
    drop(waiting);
    let write = || while write_next(true) {};
    if std::thread::Builder::new().name("last-viewed".into()).spawn(write).is_err() {
        write();
    }
}

/// Writes what [`note_config_soon`] hasn't written yet (the app quits).
pub fn flush() {
    while write_next(false) {}
}

#[derive(Clone, PartialEq)]
struct Choice {
    path: PathBuf,
    place: String,
    tab: TabId,
    values: ConfigValues,
}

impl Choice {
    fn is_for(&self, path: &Path, place: &str, tab: TabId) -> bool {
        self.path == path && self.place == place && self.tab == tab
    }
}

#[derive(Default)]
struct Waiting {
    choices: Vec<Choice>,
    /// The writing thread runs.
    writing: bool,
}

static WAITING: parking_lot::Mutex<Waiting> = parking_lot::Mutex::new(Waiting { choices: Vec::new(), writing: false });

/// Writes the choice that waits longest; false: none does. It waits until it is written, for who reads it meanwhile.
fn write_next(writer: bool) -> bool {
    let _one = WRITING.lock();
    let next = {
        let mut waiting = WAITING.lock();
        let next = waiting.choices.first().cloned();
        if writer && next.is_none() {
            waiting.writing = false;
        }
        next
    };
    let Some(c) = next else { return false };
    write_config(&noshape_scene::config_dir(), &c.path, &c.place, c.tab, &c.values);
    WAITING.lock().choices.retain(|w| *w != c);
    true
}

fn get_in(dir: &Path, path: &Path) -> Viewed {
    load(dir).get(&key(path)).map(parse).unwrap_or_default()
}

fn note_in(dir: &Path, path: &Path, branch: BranchId, tab: Option<TabId>) {
    let _one = WRITING.lock();
    let mut all = load(dir);
    let moved = take_along(&mut all, path, &branch.to_string());
    let entry = entry_of(&mut all, path);
    let was = parse(entry);
    let tab = tab.or(was.tab);
    if !moved && was.branch == Some(branch) && was.tab == tab {
        return;
    }
    entry["branch"] = json!(branch);
    entry["tab"] = json!(tab.map(|t| t.0));
    save(dir, all);
}

fn entry_of<'a>(all: &'a mut Map<String, Value>, path: &Path) -> &'a mut Value {
    let entry = all.entry(key(path)).or_insert_with(|| json!({}));
    if !entry.is_object() {
        *entry = json!({});
    }
    entry
}

/// The choices made in `place`, by tab, noted for the document at `path`.
fn choices<'a>(all: &'a Map<String, Value>, path: &str, place: &str) -> Option<&'a Value> {
    all.get(path)?["configurations"].get(place).filter(|c| c.is_object())
}

/// The files with choices made in `place` that are no longer there: the one at `path` was one of them before it was moved
/// (a workspace's or version's id is no other document's). Not those whose choices have gone along already.
fn moved_from(all: &Map<String, Value>, path: &str, place: &str) -> Vec<String> {
    let gone = |(p, e): &(&String, &Value)| *p != path && choices(all, p, place).is_some() && e["taken"][place].is_null() && !Path::new(p).exists();
    all.iter().filter(gone).map(|(p, _)| p.clone()).collect()
}

/// The choices of a moved document come along to `path`, where those made since stay. They go with it alone: a copy of it
/// starts from the defaults. True: something changed.
fn take_along(all: &mut Map<String, Value>, path: &Path, place: &str) -> bool {
    let to = key(path);
    let from = moved_from(all, &to, place);
    for p in &from {
        let old = all[p]["configurations"].as_object().cloned().unwrap_or_default();
        for (place, chosen) in old {
            let entry = entry_of(all, path);
            if entry["configurations"][&place].is_null() {
                object(&mut entry["configurations"]).insert(place.clone(), chosen);
            }
            object(&mut all[p]["taken"]).insert(place, json!(true));
        }
    }
    !from.is_empty()
}

fn object(v: &mut Value) -> &mut Map<String, Value> {
    if !v.is_object() {
        *v = json!({});
    }
    v.as_object_mut().expect("just made one")
}

fn config_in(dir: &Path, path: &Path, place: &str, tab: TabId) -> Option<ConfigValues> {
    let (mut all, at) = (load(dir), key(path));
    if choices(&all, &at, place).is_none() && !moved_from(&all, &at, place).is_empty() {
        let _one = WRITING.lock();
        all = load(dir);
        if take_along(&mut all, path, place) {
            save(dir, all.clone());
        }
    }
    serde_json::from_value(choices(&all, &at, place)?.get(tab.0.to_string())?.clone()).ok()
}

fn note_config_in(dir: &Path, path: &Path, place: &str, tab: TabId, values: &ConfigValues) {
    let _one = WRITING.lock();
    write_config(dir, path, place, tab, values);
}

/// (With [`WRITING`] held.)
fn write_config(dir: &Path, path: &Path, place: &str, tab: TabId, values: &ConfigValues) {
    let mut all = load(dir);
    take_along(&mut all, path, place);
    let entry = entry_of(&mut all, path);
    let here = object(&mut entry["configurations"]).entry(place).or_insert_with(|| json!({}));
    object(here).insert(tab.0.to_string(), json!(values));
    object(&mut entry["taken"]).remove(place);
    save(dir, all);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A document noted on a workspace and tab reads them back; a later note without a tab keeps the tab; another
    /// document is apart.
    #[test]
    fn a_document_reopens_where_it_was_last_viewed() {
        let dir = std::env::temp_dir().join(format!("noshape-last-viewed-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (a, b) = (dir.join("a.noshape"), dir.join("b.noshape"));
        let (b1, main) = (BranchId::generate(), BranchId::generate());
        note_in(&dir, &a, b1, Some(TabId(3)));
        let v = get_in(&dir, &a);
        assert!(v.branch == Some(b1) && v.tab == Some(TabId(3)));
        note_in(&dir, &a, main, None);
        let v = get_in(&dir, &a);
        assert!(v.branch == Some(main) && v.tab == Some(TabId(3)), "the tab kept");
        assert!(get_in(&dir, &b).branch.is_none(), "another document apart");
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn chosen(pairs: &[(&str, &str)]) -> ConfigValues {
        ConfigValues(pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect())
    }

    /// Each tab's choices are kept apart, and so are a workspace's and another document's with the same tab ids; noting
    /// the tab shown keeps them. A moved file finds its own, another document put in its place doesn't.
    #[test]
    fn a_tabs_chosen_configuration_stays_with_its_workspace() {
        let dir = std::env::temp_dir().join(format!("noshape-last-config-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (a, b, moved) = (dir.join("a.noshape"), dir.join("b.noshape"), dir.join("moved.noshape"));
        std::fs::write(&a, "").unwrap();
        let place = || BranchId::generate().to_string();
        let (main, branch, other) = (place(), place(), place());
        let (large, on) = (chosen(&[("Size", "Large"), ("d", "12 mm")]), chosen(&[("Pin", "true")]));
        note_config_in(&dir, &a, &main, TabId(3), &large);
        note_config_in(&dir, &a, &main, TabId(4), &on);
        note_in(&dir, &a, BranchId::generate(), Some(TabId(4)));
        assert_eq!(config_in(&dir, &a, &main, TabId(3)), Some(large.clone()));
        assert_eq!(config_in(&dir, &a, &main, TabId(4)), Some(on.clone()));
        assert_eq!(get_in(&dir, &a).tab, Some(TabId(4)));
        assert_eq!(config_in(&dir, &a, &main, TabId(5)), None, "a tab never configured");
        assert_eq!(config_in(&dir, &a, &branch, TabId(3)), None, "another workspace");
        assert_eq!(config_in(&dir, &b, &other, TabId(3)), None, "another document");

        assert_eq!(config_in(&dir, &moved, &main, TabId(3)), None, "a copy beside it starts from the defaults");
        std::fs::rename(&a, &moved).unwrap();
        assert_eq!(config_in(&dir, &moved, &main, TabId(3)), Some(large.clone()), "moved");
        note_config_in(&dir, &moved, &main, TabId(4), &ConfigValues::default());
        assert_eq!(config_in(&dir, &moved, &main, TabId(3)), Some(large), "the other tab's came along");

        note_config_in(&dir, &a, &other, TabId(9), &on);
        assert_eq!(config_in(&dir, &a, &other, TabId(3)), None, "another document at the old path");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A moved document that was only looked at since, not configured anew: its choices came along, so a copy of it has
    /// none, and another document at its old path doesn't cost it them.
    #[test]
    fn a_moved_documents_choices_stay_with_it() {
        let (main, large) = (BranchId::generate(), chosen(&[("Size", "Large")]));
        let place = main.to_string();
        for (n, look) in ["noted", "asked", "configured"].into_iter().enumerate() {
            let dir = std::env::temp_dir().join(format!("noshape-last-moved-{n}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let [a, moved, copy, again] = ["a", "moved", "copy", "again"].map(|n| dir.join(format!("{n}.noshape")));
            std::fs::write(&a, "").unwrap();
            note_config_in(&dir, &a, &place, TabId(3), &large);
            std::fs::rename(&a, &moved).unwrap();
            match look {
                "noted" => note_in(&dir, &moved, main, Some(TabId(7))),
                "asked" => assert_eq!(config_in(&dir, &moved, &place, TabId(3)), Some(large.clone())),
                _ => note_config_in(&dir, &moved, &place, TabId(4), &large),
            }
            std::fs::copy(&moved, &copy).unwrap();
            assert_eq!(config_in(&dir, &copy, &place, TabId(3)), None, "{look}: a copy");
            std::fs::write(&a, "").unwrap();
            assert_eq!(config_in(&dir, &moved, &place, TabId(3)), Some(large.clone()), "{look}: another document at the old path");
            std::fs::remove_file(&a).unwrap();
            std::fs::rename(&moved, &again).unwrap();
            assert_eq!(config_in(&dir, &again, &place, TabId(3)), Some(large.clone()), "{look}: moved again");
            assert_eq!(config_in(&dir, &copy, &place, TabId(3)), None, "{look}: a copy after that");
            let _ = std::fs::remove_dir_all(&dir);
        }
        let dir = std::env::temp_dir().join(format!("noshape-last-moved-end-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// What an older version noted (no configurations), or a damaged part, costs neither the last tab nor the next choice.
    #[test]
    fn an_older_entry_keeps_its_tab() {
        let dir = std::env::temp_dir().join(format!("noshape-last-older-{}", std::process::id()));
        let (a, on) = (dir.join("a.noshape"), chosen(&[("Pin", "true")]));
        for configurations in [None, Some(json!(5)), Some(json!({ "main": 5 })), Some(json!({ "main": { "1": ["?"] } }))] {
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let branch = BranchId::generate();
            let mut entry = json!({ "branch": branch, "tab": 7 });
            if let Some(c) = configurations {
                entry["configurations"] = c;
            }
            save(&dir, [(key(&a), entry)].into_iter().collect());
            let tab = || (get_in(&dir, &a).branch == Some(branch), get_in(&dir, &a).tab);
            assert_eq!((tab(), config_in(&dir, &a, "main", TabId(1))), ((true, Some(TabId(7))), None));
            note_config_in(&dir, &a, "main", TabId(1), &on);
            assert_eq!((tab(), config_in(&dir, &a, "main", TabId(1))), ((true, Some(TabId(7))), Some(on.clone())));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A file cut off half-way (an older build's, a full disk) counts as nothing noted, and the next choice is kept.
    #[test]
    fn a_damaged_file_loses_only_what_it_held() {
        let dir = std::env::temp_dir().join(format!("noshape-last-damaged-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(file(&dir), "{\"/x/a.noshape\": {\"bra").unwrap();
        let (a, on) = (dir.join("a.noshape"), chosen(&[("Pin", "true")]));
        assert_eq!(config_in(&dir, &a, "main", TabId(1)), None);
        note_config_in(&dir, &a, "main", TabId(1), &on);
        assert_eq!(config_in(&dir, &a, "main", TabId(1)), Some(on));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
