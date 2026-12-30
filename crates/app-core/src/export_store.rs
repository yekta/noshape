//! Where a solid export's file goes (Options: Download, Download and store file in a new tab, Store file in a new tab)
//! and the Notifications bell's result, shared by Part Studios and assemblies.

use crate::doc_model::{DocEvent, DocModel};
use gpui_kit::{App, AppContext as _, Entity};
use noshape_model::document::TabId;
use noshape_ops::export::{Exported, remove_store_scratch, store_scratch};
use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

/// Options › Store file in a new tab: write the export to a temporary file
/// (`write` returns the file written: a .zip for individual files) and keep
/// it as a file tab after `tab` (shared with the agent API:
/// `noshape_ops::export::store_file_tab`). Returns the stored file's name.
pub fn store_export(doc: &Entity<DocModel>, tab: TabId, file: &str, write: impl FnOnce(&Path) -> anyhow::Result<PathBuf>, cx: &mut App) -> anyhow::Result<String> {
    let written = write(&store_scratch(file)?)?;
    let name = store_written(doc, tab, &written, cx);
    remove_store_scratch(&written);
    Ok(name)
}

/// Keep an exported file (already written to `path`) as a file tab after `tab`.
pub fn store_written(doc: &Entity<DocModel>, tab: TabId, path: &Path, cx: &mut App) -> String {
    let name = path.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
    if let Ok(bytes) = std::fs::read(path) {
        doc.update(cx, |d, cx| d.edit_document(&noshape_ops::export::store_description(&name), cx, |d| {
            noshape_ops::export::store_file_tab(d, &name, &bytes, tab);
        }));
    }
    name
}

/// The bell's result (what to tell about its gaps, if any) of an export named `name` (live2 export-feel-1118: "l2 exp was exported successfully.", without
/// the extension).
pub fn notify_export(name: &str, done: anyhow::Result<Option<String>>, cx: &mut App) {
    match done {
        Ok(Some(gaps)) => crate::notifications::push(cx, "Export has gaps", format!("{name} was exported, but {gaps}"), true),
        Ok(None) => crate::notifications::push(cx, "Export completed", format!("{name} was exported successfully."), false),
        Err(e) => crate::notifications::push(cx, "Export failed", format!("{name} could not be exported: {}", reason(&format!("{e:#}"))), true),
    }
}

/// How long an export runs before the window says that it is being prepared: a quicker one goes straight to its result.
const PREPARING_AFTER: Duration = Duration::from_millis(300);

/// What an export wrote.
pub struct Written {
    /// The file in the user's folder (None: only stored in a new tab).
    pub path: Option<PathBuf>,
    /// What to tell about its gaps.
    pub gaps: Option<String>,
}

impl Written {
    pub fn at(path: impl Into<PathBuf>) -> Self {
        Written { path: Some(path.into()), gaps: None }
    }

    /// Only a new tab holds it.
    pub fn stored() -> Self {
        Written { path: None, gaps: None }
    }
}

/// A running export of `doc`: a blue banner in the document's window while it runs, replaced by its result.
pub struct Exporting {
    doc: Entity<DocModel>,
    preparing: String,
    done: Rc<Cell<bool>>,
}

impl Exporting {
    /// `name`: the file's name without its extension.
    pub fn start(doc: &Entity<DocModel>, name: &str, cx: &mut App) -> Self {
        doc.update(cx, |d, cx| {
            if let Some(last) = d.export_notice.take() {
                d.end_notice(&last, cx);
            }
        });
        let this = Exporting { doc: doc.clone(), preparing: format!("{name} is being prepared for export."), done: Rc::default() };
        let (doc, preparing, done) = (doc.downgrade(), this.preparing.clone(), this.done.clone());
        cx.spawn(async move |cx| {
            cx.background_executor().timer(PREPARING_AFTER).await;
            if !done.get() {
                let _ = doc.update(cx, |_, cx| cx.emit(DocEvent::Info(preparing)));
            }
        })
        .detach();
        this
    }

    /// What to export is ready, and the window asks where to write it.
    pub fn ready(self, cx: &mut App) {
        self.done.set(true);
        self.doc.update(cx, |d, cx| d.end_notice(&self.preparing, cx));
    }

    /// The export of `file` (with its extension) ended.
    pub fn end(self, file: &str, done: Result<Written, String>, cx: &mut App) {
        let doc = self.doc.clone();
        self.ready(cx);
        say_exported(&doc, file, done, cx);
    }
}

/// [`say_exported`] for a file written at once.
pub fn say_written(doc: &Entity<DocModel>, path: &Path, done: std::io::Result<()>, cx: &mut App) {
    say_exported(doc, &file_name(path), done.map(|_| Written::at(path)).map_err(|e| e.to_string()), cx);
}

pub fn file_name(path: &Path) -> String {
    path.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default()
}

/// What a banner says of an exported `file`.
pub fn written_text(file: &str) -> String {
    format!("{file} was exported successfully.")
}

/// What a banner says of a `file` that could not be exported.
pub fn failed_text(file: &str, why: &str) -> String {
    format!("{file} could not be exported: {}", reason(why))
}

/// The banner of an export that ended: the file (`file` if it isn't in the user's folder) and a button that shows it
/// there, or why it was not written.
pub fn say_exported(doc: &Entity<DocModel>, file: &str, done: Result<Written, String>, cx: &mut App) {
    doc.update(cx, |d, cx| {
        if let Some(last) = d.export_notice.take() {
            d.end_notice(&last, cx);
        }
        let Written { path, gaps } = match done {
            Ok(written) => written,
            Err(why) => {
                let notice = failed_text(file, &why);
                d.export_notice = Some(notice.clone());
                return cx.emit(DocEvent::Error(notice));
            }
        };
        let file = path.as_deref().map_or_else(|| file.to_string(), file_name);
        let notice = gaps.as_ref().map_or_else(|| written_text(&file), |gaps| format!("{file} was exported, but {gaps}"));
        d.export_notice = Some(notice.clone());
        let label = if path.is_some() { crate::file_dialogs::show_in_folder_label() } else { "" };
        let show = move |_: &mut gpui_kit::Window, cx: &mut App| {
            if let Some(path) = &path {
                cx.reveal_path(&crate::file_dialogs::os_path(path));
            }
        };
        match gaps {
            Some(_) => d.warning_with_link(notice, label, show, cx),
            None => d.success_with_link(notice, label, SHOWN_SECS, show, cx),
        }
    });
}

/// Why a file could not be written, as a sentence: in our words when the system's error is one the user can do something
/// about, else the system's own without its number ("i/o error: Input/output error (os error 5)").
pub fn reason(why: &str) -> String {
    let (text, number) = why.split_once(" (os error ").unwrap_or((why, ""));
    if let Some(ours) = number.split(')').next().and_then(|n| n.parse().ok()).and_then(known_cause) {
        return ours.to_string();
    }
    let text = text.trim_start_matches("i/o error: ").trim_end();
    if text.ends_with(['.', '!', '?', '。']) { text.to_string() } else { format!("{text}.") }
}

/// Our words for a system error number.
fn known_cause(number: i32) -> Option<&'static str> {
    use std::io::ErrorKind as K;
    // Windows: a sharing or a lock violation.
    if cfg!(windows) && matches!(number, 32 | 33) {
        return Some(IN_USE);
    }
    match std::io::Error::from_raw_os_error(number).kind() {
        K::NotFound | K::NotADirectory => Some("the folder no longer exists."),
        K::PermissionDenied | K::ReadOnlyFilesystem => Some("you don't have permission to write there."),
        K::StorageFull | K::QuotaExceeded => Some("there isn't enough free disk space."),
        K::ResourceBusy | K::ExecutableFileBusy => Some(IN_USE),
        _ => None,
    }
}

const IN_USE: &str = "the file is open in another program.";

/// `error` of writing `target`, or the system's error that kept it from being written: some writers (STEP, IGES) only say
/// that they failed.
fn cause(error: anyhow::Error, target: &Path) -> anyhow::Error {
    if format!("{error:#}").contains("(os error ") {
        return error;
    }
    writable(target).err().map_or(error, Into::into)
}

/// Whether `target` can be written, tried with a file next to it so that one already there stays as it is.
fn writable(target: &Path) -> std::io::Result<()> {
    if target.is_file() {
        std::fs::OpenOptions::new().append(true).open(target)?;
    }
    let beside = target.with_extension(format!("noshape-{}", std::process::id()));
    let written = std::fs::write(&beside, [0; 1 << 16]);
    // Nothing to remove when it could not be made.
    let _ = std::fs::remove_file(&beside);
    written
}

/// How long the banner of a finished export stays, in seconds.
pub const SHOWN_SECS: u64 = 10;

/// An export to write: `name` for the bell, `file` (with its extension) for Store file in a new tab's tab, the dialog's
/// `options` (0 Download, 1 Download and store file in a new tab, 2 Store file in a new tab) and `download`, the file
/// the user chose (None: Store file in a new tab, written to a scratch file).
pub struct ExportJob {
    pub name: String,
    pub file: String,
    pub options: usize,
    pub download: Option<PathBuf>,
    /// The export already told as running, while its parts were prepared.
    pub running: Option<Exporting>,
}

/// Write an export off the UI thread (a big assembly's STEP takes seconds; live keeps working meanwhile), then keep it
/// as a tab after `tab` when the job's options say so and tell the result in the window ([`Exporting`]) and in the bell.
pub fn export_in_background(doc: Entity<DocModel>, tab: TabId, job: ExportJob, write: impl FnOnce(&Path) -> anyhow::Result<Exported> + Send + 'static, cx: &mut App) {
    let ExportJob { name, file, options, download, running } = job;
    let exporting = running.unwrap_or_else(|| Exporting::start(&doc, &name, cx));
    let file = download.as_deref().map_or(file, file_name);
    let store = download.is_none() || options == 1;
    let scratch_file = download.is_none();
    let target = match download.map_or_else(|| store_scratch(&file), Ok) {
        Ok(p) => p,
        Err(e) => {
            exporting.end(&file, Err(e.to_string()), cx);
            return notify_export(&name, Err(e.into()), cx);
        }
    };
    let job = cx.background_spawn(async move { write(&target).map_err(|e| cause(e, &target)) });
    cx.spawn(async move |cx| {
        let done = job.await;
        cx.update(|cx| {
            let done = done.map(|written| {
                if store {
                    store_written(&doc, tab, &written.file, cx);
                }
                if scratch_file {
                    remove_store_scratch(&written.file);
                }
                Written { gaps: written.gaps(), path: (!scratch_file).then_some(written.file) }
            });
            let bell = done.as_ref().map(|w| w.gaps.clone()).map_err(|e| anyhow::anyhow!("{e:#}"));
            exporting.end(&file, done.map_err(|e| format!("{e:#}")), cx);
            notify_export(&name, bell, cx);
        });
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{DEFAULT, LANGUAGES, entry};

    /// The system's numbers for: no such folder, no permission, disk full, file in use.
    const CAUSES: [i32; 4] = if cfg!(windows) { [3, 5, 112, 32] } else { [2, 13, 28, 26] };

    #[test]
    fn each_cause_the_user_can_do_something_about_has_its_own_words_in_every_language() {
        for number in CAUSES {
            let system = std::io::Error::from_raw_os_error(number).to_string();
            let said = failed_text("__file__", &format!("i/o error: {system}"));
            assert!(!said.contains("os error") && known_cause(number).is_some_and(|ours| said.ends_with(ours)), "{said}");
            for (code, _) in LANGUAGES.into_iter().filter(|(code, _)| *code != DEFAULT) {
                assert!(entry(code, &said).is_some_and(|text| text.contains("__file__")), "{code}: {said}");
            }
        }
    }

    #[test]
    fn printing_and_the_themes_folder_say_a_full_disk_and_a_missing_permission_in_every_language() {
        for before in ["Print failed", "The themes folder can't be opened"] {
            for number in [CAUSES[1], CAUSES[2]] {
                let said = format!("{before}: {}", reason(&std::io::Error::from_raw_os_error(number).to_string()));
                for (code, _) in LANGUAGES.into_iter().filter(|(code, _)| *code != DEFAULT) {
                    assert!(entry(code, &said).is_some(), "{code}: {said}");
                }
            }
        }
    }

    #[test]
    fn another_cause_keeps_the_systems_words_without_the_number() {
        assert_eq!(reason("i/o error: Input/output error (os error 5000)"), "Input/output error.");
        assert_eq!(reason("The part has no faces"), "The part has no faces.");
    }

    #[test]
    fn a_writer_that_only_says_that_it_failed_gets_the_systems_reason() {
        let dir = std::env::temp_dir().join(format!("noshape-export-cause-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let silent = || anyhow::anyhow!("could not write STEP file");
        assert_eq!(cause(silent(), &dir.join("a.step")).to_string(), "could not write STEP file", "the folder can be written to");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0, "the trial file is gone");
        assert!(cause(silent(), &dir.join("gone/a.step")).to_string().contains("(os error "));
        std::fs::remove_dir(&dir).unwrap();
    }
}
