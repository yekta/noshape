//! What is open in a Part Studio (a sketch, a feature's dialog), as it was last changed: kept in the user's config folder
//! until it is accepted or cancelled. A process that ended without either (a crash, a kill, the power) leaves it behind,
//! and the next opening of the document takes it in (live2 hm0102-ps-leavecut2, the connection cut in a new sketch:
//! all that was drawn is kept, in one step, the sketch closed).
//!
//! Each process has a folder of its own there and holds its lock: what lies in a folder nobody holds was left behind.

use noshape_model::configuration::ConfigValues;
use noshape_model::document::TabId;
use noshape_model::partstudio::Feature;
use noshape_model::reference::FeatureId;
use noshape_store::BranchId;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

const LOCK: &str = "lock";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OpenWork {
    pub document: PathBuf,
    pub branch: BranchId,
    pub tab: TabId,
    pub feature: Feature,
    pub is_new: bool,
    /// The feature a new one stands after; None: it is the first.
    pub after: Option<FeatureId>,
    pub config: ConfigValues,
}

/// The folder of every process's open work.
pub fn dir() -> PathBuf {
    noshape_scene::config_dir().join("open-work")
}

fn lock_file(dir: &Path) -> Option<File> {
    File::options().create(true).truncate(false).write(true).read(true).open(dir.join(LOCK)).ok()
}

/// Held while a process makes its folder or takes in what others left.
fn one_at_a_time(dir: &Path) -> Option<File> {
    let lock = lock_file(dir)?;
    lock.lock().ok()?;
    Some(lock)
}

/// This process's folder, its lock held as long as the process runs.
struct Folder {
    path: PathBuf,
    _lock: File,
}

impl Folder {
    fn make(dir: &Path) -> Option<Self> {
        std::fs::create_dir_all(dir).ok()?;
        let _one = one_at_a_time(dir)?;
        let path = dir.join(BranchId::generate().to_string());
        std::fs::create_dir(&path).ok()?;
        let lock = lock_file(&path)?;
        lock.try_lock().ok()?;
        Some(Self { path, _lock: lock })
    }

    fn file(&self, id: u64) -> PathBuf {
        self.path.join(format!("{id}.json"))
    }

    /// Written beside the file and moved over it: a kill half-way leaves the last one whole.
    fn write(&self, id: u64, work: &OpenWork) -> std::io::Result<()> {
        let tmp = self.path.join(format!("{id}.tmp"));
        std::fs::write(&tmp, serde_json::to_vec(work)?)?;
        std::fs::rename(&tmp, self.file(id))
    }

    fn remove(&self, id: u64) {
        let _ = std::fs::remove_file(self.file(id));
    }
}

/// One open dialog's place in the folder, emptied when it is dropped.
pub struct Kept(u64);

impl Default for Kept {
    fn default() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}

impl Kept {
    /// What is open now (None: nothing that would be missed), written on a thread of its own: of changes that come faster
    /// than they are written only the last one is.
    pub fn keep(&self, work: Option<OpenWork>) {
        let mut waiting = WAITING.lock();
        waiting.next.retain(|(id, _)| *id != self.0);
        waiting.next.push((self.0, work));
        if std::mem::replace(&mut waiting.writing, true) {
            return;
        }
        drop(waiting);
        let write = || while write_next(true) {};
        if std::thread::Builder::new().name("open-work".into()).spawn(write).is_err() {
            write();
        }
    }
}

impl Drop for Kept {
    fn drop(&mut self) {
        self.keep(None);
    }
}

/// Writes what [`Kept::keep`] hasn't written yet (the app quits).
pub fn flush() {
    while write_next(false) {}
}

#[derive(Default)]
struct Waiting {
    next: Vec<(u64, Option<OpenWork>)>,
    /// The writing thread runs.
    writing: bool,
}

static WAITING: parking_lot::Mutex<Waiting> = parking_lot::Mutex::new(Waiting { next: Vec::new(), writing: false });
/// The process's folder, made with the first thing to keep; one writer at a time.
static FOLDER: parking_lot::Mutex<Option<Folder>> = parking_lot::Mutex::new(None);

/// Writes or removes what waits longest; false: nothing does.
fn write_next(writer: bool) -> bool {
    let mut folder = FOLDER.lock();
    let next = {
        let mut waiting = WAITING.lock();
        if waiting.next.is_empty() {
            waiting.writing &= !writer;
            return false;
        }
        waiting.next.remove(0)
    };
    match next {
        (id, None) => {
            if let Some(f) = folder.as_ref() {
                f.remove(id);
            }
        }
        (id, Some(mut work)) => {
            work.document = crate::doc_library::canonical(&work.document);
            if folder.is_none() {
                *folder = Folder::make(&dir());
            }
            match folder.as_ref().map(|f| f.write(id, &work)) {
                Some(Ok(())) => {}
                Some(Err(e)) => log::warn!("the open {} isn't kept for a crash: {e}", work.feature.name),
                None => log::warn!("the open {} isn't kept for a crash: no folder for it", work.feature.name),
            }
        }
    }
    true
}

/// Gives `accept` what ended processes left open in the document at `path`; what it takes (true) is gone from here.
pub fn take(dir: &Path, path: &Path, mut accept: impl FnMut(OpenWork) -> bool) {
    if !dir.is_dir() {
        return;
    }
    let Some(_one) = one_at_a_time(dir) else { return };
    let document = crate::doc_library::canonical(path);
    for folder in std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()) {
        let Some(lock) = lock_file(&folder).filter(|l| l.try_lock().is_ok()) else { continue };
        let mut files: Vec<PathBuf> = std::fs::read_dir(&folder).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
        files.sort();
        files.retain(|file| {
            let Some(work) = std::fs::read(file).ok().and_then(|t| serde_json::from_slice::<OpenWork>(&t).ok()) else { return true };
            if crate::doc_library::canonical(&work.document) != document || !accept(work) {
                return true;
            }
            std::fs::remove_file(file).is_err()
        });
        drop(lock);
        if files.is_empty() {
            let _ = std::fs::remove_dir_all(&folder);
        }
    }
}

/// `left` in `dir` as a process that is gone has it there.
#[cfg(test)]
pub(crate) fn leave_behind(dir: &Path, left: &[OpenWork]) {
    let gone = Folder::make(dir).unwrap();
    for (i, work) in left.iter().enumerate() {
        gone.write(i as u64, work).unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use noshape_model::partstudio::PartStudio;

    fn work(document: &Path, name: &str) -> OpenWork {
        let units = noshape_units::UnitPrefs::default();
        let feature = Feature { name: name.into(), ..PartStudio::default().new_feature("extrude", &units).unwrap() };
        OpenWork { document: document.to_path_buf(), branch: BranchId::generate(), tab: TabId(1), feature, is_new: true, after: None, config: ConfigValues::default() }
    }

    fn names(dir: &Path, document: &Path, taken: bool) -> Vec<String> {
        let mut names = Vec::new();
        take(dir, document, |w| {
            names.push(w.feature.name);
            taken
        });
        names
    }

    /// What a running process keeps is its own; once it is gone the document's next opening takes it, once, and only that
    /// document's.
    #[test]
    fn only_an_ended_process_leaves_something() {
        let dir = std::env::temp_dir().join(format!("noshape-open-work-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (a, b) = (dir.join("a.noshape"), dir.join("b.noshape"));
        assert!(names(&dir, &a, true).is_empty() && !dir.exists(), "nothing kept, nothing made");

        let running = Folder::make(&dir).unwrap();
        running.write(1, &work(&a, "Sketch 1")).unwrap();
        running.write(2, &work(&b, "Sketch 2")).unwrap();
        running.write(2, &work(&b, "Sketch 3")).unwrap();
        assert!(names(&dir, &a, true).is_empty(), "the process still runs");

        let folder = running.path.clone();
        drop(running);
        assert_eq!(names(&dir, &a, false), ["Sketch 1"], "not taken: it stays");
        assert_eq!(names(&dir, &a, true), ["Sketch 1"]);
        assert!(names(&dir, &a, true).is_empty(), "taken once");
        assert_eq!(names(&dir, &b, true), ["Sketch 3"], "as last changed");
        assert!(!folder.exists(), "nothing left in it");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A file cut off half-way is left alone and costs the others nothing.
    #[test]
    fn a_damaged_file_costs_only_itself() {
        let dir = std::env::temp_dir().join(format!("noshape-open-work-damaged-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let a = dir.join("a.noshape");
        let gone = Folder::make(&dir).unwrap();
        gone.write(2, &work(&a, "Sketch 2")).unwrap();
        std::fs::write(gone.file(1), "{\"document\": \"/x").unwrap();
        drop(gone);
        assert_eq!(names(&dir, &a, true), ["Sketch 2"]);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
