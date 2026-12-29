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
        Err(e) => crate::notifications::push(cx, "Export failed", format!("{name} could not be exported: {e:#}"), true),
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
                let notice = format!("{file} could not be exported: {}", reason(&why));
                d.export_notice = Some(notice.clone());
                return cx.emit(DocEvent::Error(notice));
            }
        };
        let file = path.as_deref().map_or_else(|| file.to_string(), file_name);
        let notice = gaps.as_ref().map_or_else(|| format!("{file} was exported successfully."), |gaps| format!("{file} was exported, but {gaps}"));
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

/// A reason as a sentence, without the system's error number ("i/o error: No such file or directory (os error 2)").
fn reason(why: &str) -> String {
    let why = why.split(" (os error ").next().unwrap_or(why).trim_start_matches("i/o error: ").trim_end();
    if why.ends_with(['.', '!', '?', '。']) { why.to_string() } else { format!("{why}.") }
}

/// How long the banner of a finished export stays, in seconds.
const SHOWN_SECS: u64 = 10;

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
    let job = cx.background_spawn(async move { write(&target) });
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
