//! Local document files: recent list, new/open helpers and window opening.

use crate::gpu::Gpu;
use crate::{doc_model, session, workspace};
use gpui_kit::component::TitleBar;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::path::PathBuf;

pub use noshape_app_core::file_dialogs::{DialogPurpose, documents_dir, native_dialogs_available, remember_choice, request_open_path, request_open_path_for, request_open_paths, request_save_path, start_dir};
pub use noshape_app_core::doc_files::{OpenDocs, add_recent, canonical, is_document_open, new_document_path, replace_recent, user_name_pref, watched_folders};

/// App-level window lifecycle: keeps the open-document registry current and
/// shows the start window when the last document window closes (every OS).
/// Quits when the start window is the last window closed (macOS keeps running
/// and reopens the start window from the dock).
pub fn init(cx: &mut App) {
    cx.on_window_closed(|cx, id| {
        eprintln!("PROBE window {id:?} closed, {} left", cx.windows().len());
        cx.spawn(async move |cx| {
            for after in [1, 5, 15] {
                cx.background_executor().timer(std::time::Duration::from_secs(after)).await;
                PROBED.with_borrow(|all| {
                    for (name, what, weak) in all {
                        eprintln!("PROBE {after} s on: {name} {what} {}", if weak.is_upgradable() { "ALIVE" } else { "gone" });
                        if after == 5 && weak.is_upgradable() {
                            eprintln!("PROBE-HOLDERS {name} {}", weak.holders());
                        }
                    }
                });
            }
        })
        .detach();
    })
    .detach();
    cx.set_global(OpenDocs::default());
    // Author of new history entries: the Preferences name, else the OS name.
    noshape_store::set_default_author(user_name_pref());
    // Variable Studios inserted from other documents read those documents'
    // versions (cached snapshots).
    noshape_model::variables::set_external_loader(|path, mv| mv.parse().ok().and_then(|mv| crate::derived::external_snapshot(path, mv).ok()));
    // Feature Studio imports find other documents by id in the document library.
    noshape_ops::derived::set_document_scanner(|| crate::start_library::Library::default().scan(&crate::start_library::ScanInput::current()).docs.into_iter().map(|d| d.path).collect());
    crate::start_window::init(cx);
    // Without windows the app goes on until it quits itself below.
    cx.set_quit_mode(QuitMode::Explicit);
    cx.on_window_closed(|cx, id| {
        cx.global_mut::<OpenDocs>().0.retain(|_, h| h.window_id() != id);
        // The Preferences page closes like the start window (last window: quit).
        let was_start = crate::start_window::forget_if(id, cx) | crate::preferences_window::forget_if(id, cx) | crate::company_settings::forget_if(id, cx);
        if !cx.windows().is_empty() {
            crate::start_window::refresh(cx);
            return;
        }
        // A document's last window shows the start window on every OS; closing that one quits, except that a
        // macOS app keeps running without windows (the OS convention; the dock reopens the start window).
        if !was_start {
            show_start_window(cx);
        } else if !cfg!(target_os = "macos") {
            crate::quit::when_stored(cx, |cx| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            });
        }
    })
    .detach();
}

thread_local! {
    static PROBED: std::cell::RefCell<Vec<(String, &'static str, AnyWeakEntity)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Show (or focus) the documents start window.
pub fn show_start_window(cx: &mut App) {
    crate::start_window::show(cx);
}


/// Open (or create) a document in a new window. If it is already open, its
/// window is brought to the front instead.
/// The document named on the command line, opened on a thread from process start so its store's reading overlaps the
/// app's and the window's setup (28–115 ms of a macOS launch); [`open_document_window`] takes it.
type Prefetched = (PathBuf, std::thread::JoinHandle<anyhow::Result<session::Session>>);
static PREFETCHED: std::sync::Mutex<Option<Prefetched>> = std::sync::Mutex::new(None);

pub fn prefetch_session(path: &std::path::Path) {
    if !path.exists() {
        return;
    }
    let p = path.to_path_buf();
    if let Ok(h) = std::thread::Builder::new().name("open-document".into()).spawn(move || session::Session::open(&p))
        && let Ok(mut slot) = PREFETCHED.lock()
    {
        *slot = Some((path.to_path_buf(), h));
    }
}

/// The prefetched session of `path` (its thread, to join off the UI thread).
fn take_prefetched(path: &std::path::Path) -> Option<std::thread::JoinHandle<anyhow::Result<session::Session>>> {
    PREFETCHED.lock().ok()?.take_if(|(p, _)| p == path).map(|(_, h)| h)
}

/// A document window while its document opens: Onshape's large spinner with "Loading document…", then "Loading
/// workspace…" (live2 feedback.json documentLoad), past the studios' `LOADING_DELAY`; the workspace replaces it.
struct DocLoading {
    step: &'static str,
    since: std::time::Instant,
    _timer: Task<()>,
}

impl Render for DocLoading {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let shown = self.since.elapsed() >= noshape_app_core::display_cache::LOADING_DELAY;
        gpui_kit::component::v_flex()
            .size_full()
            .bg(noshape_ui::paint(noshape_ui::t().progress.page))
            .child(noshape_ui::title_bar(|bar| bar.h(px(crate::ui::navbar_h()))).when(noshape_ui::floating(), |bar| bar.child(crate::ui::logo("navbar-logo", cx))))
            .child(div().flex_1().relative().when(shown, |d| d.child(noshape_app_core::display_cache::loading_overlay(self.step))))
    }
}

/// The title bar of a window that shows one page: the logo as in every window, in Classic the page's name.
pub(crate) fn small_window_bar(name: &str, cx: &App) -> TitleBar {
    let bar = noshape_ui::title_bar(|bar| bar.bg(noshape_ui::role::surface_title_bar()).border_b_1().border_color(noshape_ui::role::border_subtle()));
    if noshape_ui::floating() {
        return bar.child(crate::ui::logo("window-logo", cx));
    }
    bar.child(div().pl(noshape_ui::spaced(8.)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child(format!("{name} — Noshape")))
}

/// What to do with a document's workspace once its window has it (an open still loading runs it then).
type OnWorkspace = Box<dyn FnOnce(&Entity<workspace::Workspace>, &mut Window, &mut App)>;
#[derive(Default)]
struct PendingOpens(std::collections::HashMap<PathBuf, Vec<OnWorkspace>>);
impl Global for PendingOpens {}

/// Run `f` on the open document `path`'s workspace: now, or when its window has finished opening.
fn with_workspace(path: &std::path::Path, f: impl FnOnce(&Entity<workspace::Workspace>, &mut Window, &mut App) + 'static, cx: &mut App) {
    let key = canonical(path);
    let Some(h) = cx.try_global::<OpenDocs>().and_then(|o| o.0.get(&key).copied()) else { return };
    let mut f = Some(f);
    let _ = h.update(cx, |_, window, cx| {
        if let Some(ws) = crate::os_menu::content_view(window, cx).and_then(|v| v.downcast::<workspace::Workspace>().ok()) {
            (f.take().expect("once"))(&ws, window, cx);
        }
    });
    if let Some(f) = f {
        cx.default_global::<PendingOpens>().0.entry(key).or_default().push(Box::new(f));
    }
}

/// Open `path` and say `message` in its window.
pub fn open_with_error(path: PathBuf, message: String, gpu: Gpu, cx: &mut App) -> anyhow::Result<()> {
    open_document_window(path.clone(), None, gpu, cx)?;
    with_workspace(&path, move |ws, _, cx| {
        let doc = ws.read(cx).doc.clone();
        doc.update(cx, |_, cx| cx.emit(doc_model::DocEvent::Error(message)));
    }, cx);
    Ok(())
}

pub fn open_document_window(path: PathBuf, create_with: Option<noshape_model::Document>, gpu: Gpu, cx: &mut App) -> anyhow::Result<()> {
    open_document_window_at(path, create_with, None, gpu, cx)
}

/// [`open_document_window`] where its window was before a restart.
pub fn open_document_window_at(path: PathBuf, create_with: Option<noshape_model::Document>, place: Option<crate::window_place::WindowPlace>, gpu: Gpu, cx: &mut App) -> anyhow::Result<()> {
    if let Some(h) = cx.try_global::<OpenDocs>().and_then(|o| o.0.get(&canonical(&path)).copied())
        && h.update(cx, |_, window, _| window.activate_window()).is_ok() {
            return Ok(());
        }
    // Only a new document is written where no file is (a linked document that is gone isn't).
    if create_with.is_none() && !path.exists() {
        anyhow::bail!("{} is no longer in {}", path.file_name().unwrap_or_default().to_string_lossy(), path.parent().unwrap_or(&path).display());
    }
    noshape_render::perf::milestone("opening document");
    noshape_app_core::display_cache::prefetch(&path, crate::last_viewed::get(&path).tab);
    // The store opens off the UI thread while the window already shows (live2 documentLoad's steps).
    let prefetched = take_prefetched(&path);
    let p = path.clone();
    let open = move || -> anyhow::Result<session::Session> {
        let mut s = match prefetched {
            Some(h) => h.join().map_err(|_| anyhow::anyhow!("the document's reader stopped"))??,
            None if p.exists() => session::Session::open(&p)?,
            None => return session::Session::create(&p, create_with.ok_or_else(|| anyhow::anyhow!("the file is gone"))?),
        };
        // On the workspace last viewed (live ws-open-1119), unless it is gone.
        if let Some(b) = crate::last_viewed::get(&p).branch.filter(|b| *b != s.branch) {
            let _ = s.switch_branch(b);
        }
        Ok(s)
    };
    let title = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let (handle, loading) = open_document_frame(&title, place.as_ref(), cx)?;
    if cx.has_global::<OpenDocs>() {
        cx.global_mut::<OpenDocs>().0.insert(canonical(&path), handle);
    }
    cx.spawn(async move |cx| {
        let opened = cx.background_spawn(async move { open() }).await;
        let session = match opened {
            Ok(s) => s,
            Err(e) => {
                // As before: a file that can't be opened lands on the Documents page with the error.
                log::error!("could not open {}: {e:#}", path.display());
                cx.update(|cx| {
                    crate::start_window::show_with_error(format!("Could not open document: {e:#}"), cx);
                    let _ = handle.update(cx, |_, window, _| window.remove_window());
                });
                return;
            }
        };
        noshape_render::perf::milestone("document session opened");
        // "Loading workspace…" gets a frame before the workspace builds.
        loading.update(cx, |l, cx| {
            l.step = "Loading workspace…";
            cx.notify();
        });
        cx.background_executor().timer(std::time::Duration::from_millis(1)).await;
        let _ = handle.update(cx, |_, window, cx| {
            add_recent(&path);
            let ws = build_workspace(session, gpu, window, cx);
            crate::os_menu::replace_content(window, ws.clone().into(), cx);
            noshape_render::perf::milestone("document window opened");
            let waiting = cx.try_global::<PendingOpens>().is_some().then(|| cx.global_mut::<PendingOpens>().0.remove(&canonical(&path))).flatten();
            for f in waiting.unwrap_or_default() {
                f(&ws, window, cx);
            }
        });
    })
    .detach();
    Ok(())
}

/// A document window with its loading state, before the document is read.
fn open_document_frame(title: &str, place: Option<&crate::window_place::WindowPlace>, cx: &mut App) -> anyhow::Result<(AnyWindowHandle, Entity<DocLoading>)> {
    let title = format!("{title} — Noshape");
    let options = document_window_options(place, cx);
    let opened = options.window_bounds;
    crate::os_menu::open_window(options, cx, move |window, cx| {
        crate::window_place::follow(opened, window, cx);
        noshape_render::perf::milestone("window: created");
        window.set_window_title(&title);
        cx.new(|cx| DocLoading {
            step: "Loading document…",
            since: std::time::Instant::now(),
            // A redraw once the delay is up, to show the spinner if the open is still going.
            _timer: cx.spawn(async move |this, cx| {
                cx.background_executor().timer(noshape_app_core::display_cache::LOADING_DELAY).await;
                let _ = this.update(cx, |_, cx| cx.notify());
            }),
        })
    })
}

/// Open a document (or bring its window to the front) with `tab` active
/// (the documents page's search results: a part or a tab).
pub fn open_document_at(path: PathBuf, tab: noshape_model::document::TabId, gpu: Gpu, cx: &mut App) -> anyhow::Result<()> {
    open_document_window(path.clone(), None, gpu, cx)?;
    with_workspace(&path, move |ws, window, cx| ws.update(cx, |w, cx| w.activate(tab, window, cx)), cx);
    Ok(())
}

/// Edit in context on another document's part (live 2464): `window` goes to `path` on Main in place (live's tab
/// navigates) on Part Studio `studio`, the assembly's context snapshot stored there and shown around the part.
pub fn open_in_context(window: &mut Window, path: PathBuf, studio: noshape_model::document::TabId, ctx: noshape_app_core::assembly_context::AssemblyContext, install: (u32, Option<noshape_model::in_context::AssemblyContext>), gpu: Gpu, cx: &mut App) -> anyhow::Result<()> {
    let ws = navigate_in_place(window, path, gpu, cx)?;
    ws.update(cx, |w, cx| w.enter_context_from_other(studio, ctx, install, window, cx));
    Ok(())
}

/// The in-context bar's Go to assembly from another document's part: `window` back to that assembly in place.
pub fn go_to_other_assembly(window: &mut Window, other: noshape_app_core::assembly_context::OtherAssembly, assembly: noshape_model::document::TabId, gpu: Gpu, cx: &mut App) -> anyhow::Result<()> {
    let ws = navigate_in_place(window, other.path, gpu, cx)?;
    ws.update(cx, |w, cx| w.activate(assembly, window, cx));
    Ok(())
}

/// A new version of a document: its path, microversion and name ("V2").
pub struct NewVersion {
    pub path: PathBuf,
    pub microversion: noshape_store::MicroversionId,
    pub name: String,
}

/// Create version and update in assembly (live 2464): `window` back to the assembly of `other` in place, on tab
/// `assembly`, its instance of `version`'s document moved to that version.
pub fn update_linked_instance(window: &mut Window, other: noshape_app_core::assembly_context::OtherAssembly, assembly: noshape_model::document::TabId, version: NewVersion, gpu: Gpu, cx: &mut App) -> anyhow::Result<()> {
    let instance = other.instance;
    let ws = navigate_in_place(window, other.path, gpu, cx)?;
    ws.update(cx, |w, cx| w.activate(assembly, window, cx));
    let Some(v) = ws.read(cx).assembly_view(assembly) else { return Ok(()) };
    v.update(cx, |v, cx| v.move_instance_to_version(instance, &version.path, version.microversion, &version.name, cx));
    Ok(())
}

/// The documents page's row › Versions and history: the document's Versions and history page, on a session of its
/// own (live 2435: /versionsAndHistory, no document open). Its rows' Open opens the document's window on that
/// workspace, or a window at that version or change.
/// The documents page's Rename on a document open in a window (live docver-1121): the window's document takes the
/// name, as its navbar rename; the file keeps its name.
pub fn rename_open_document(path: PathBuf, name: String, cx: &mut App) {
    with_workspace(&path, move |ws, _, cx| {
        let doc = ws.read(cx).doc.clone();
        doc.update(cx, |d, cx| match d.session.store.set_name(&name) {
            Ok(()) => d.reloaded(cx),
            Err(e) => cx.emit(doc_model::DocEvent::Error(format!("{e:#}"))),
        });
    }, cx);
}

pub fn versions_page(path: PathBuf, name: String, window: &mut Window, cx: &mut App) -> anyhow::Result<AnyView> {
    let session = session::Session::open(&path)?;
    let doc = cx.new(|cx| {
        let mut d = doc_model::DocModel::new(session);
        d.close_on_quit(cx);
        d
    });
    let open: noshape_history_ui::history_panel::PageOpen = std::rc::Rc::new(move |target, window, cx| {
        let gpu = cx.global::<crate::gpu::GpuGlobal>().0.clone();
        let opened = match target {
            noshape_history_ui::history_panel::PageTarget::Point(mv) => open_version_window(path.clone(), mv, gpu, cx).map(|_| ()),
            noshape_history_ui::history_panel::PageTarget::Workspace(b) => open_document_window(path.clone(), None, gpu, cx).map(|()| {
                with_workspace(&path, move |ws, _, cx| {
                    let doc = ws.read(cx).doc.clone();
                    doc.update(cx, |d, cx| {
                        if d.session.branch != b && d.session.switch_branch(b).is_ok() {
                            d.reloaded(cx);
                        }
                    })
                }, cx)
            }),
        };
        if let Err(e) = opened {
            noshape_start_ui::start_window::page_error(window, cx, format!("Could not open document: {e:#}"));
        }
    });
    Ok(cx.new(|cx| noshape_history_ui::history_panel::HistoryPanel::page(doc, name.into(), open, window, cx)).into())
}

/// A document at a version in a window of its own, read-only (Onshape opens
/// a version in a new browser tab): another window on the same file, not the
/// document's registered one. Returns the window and its workspace.
pub fn open_version_window(path: PathBuf, version: noshape_store::MicroversionId, gpu: Gpu, cx: &mut App) -> anyhow::Result<(AnyWindowHandle, Entity<workspace::Workspace>)> {
    let mut session = session::Session::open(&path)?;
    session.view_microversion(Some(version))?;
    open_session_window(session, gpu, cx)
}

/// Another workspace of a document in a window of its own (Onshape's new
/// browser tab on that workspace): another window on the same file, editing
/// that workspace; the document stays registered to its first window.
pub fn open_workspace_window(path: PathBuf, branch: noshape_store::BranchId, gpu: Gpu, cx: &mut App) -> anyhow::Result<()> {
    open_branch_window(path, branch, gpu, cx).map(|_| ())
}

/// [`open_workspace_window`], returning the window and its workspace (the merge dialog's Compare with base).
pub fn open_branch_window(path: PathBuf, branch: noshape_store::BranchId, gpu: Gpu, cx: &mut App) -> anyhow::Result<(AnyWindowHandle, Entity<workspace::Workspace>)> {
    let mut session = session::Session::open(&path)?;
    session.switch_branch(branch)?;
    open_session_window(session, gpu, cx)
}

/// Tab › Open in new browser tab: another window on the same open document
/// (Onshape's second browser tab on the workspace; both show every edit),
/// with `tab` active. The document stays registered to its first window.
pub fn open_tab_window(doc: Entity<doc_model::DocModel>, tab: noshape_model::document::TabId, gpu: Gpu, cx: &mut App) -> anyhow::Result<()> {
    let options = document_window_options(None, cx);
    let opened = options.window_bounds;
    let title = format!("{} — Noshape", doc.read(cx).session.name());
    crate::os_menu::open_window(options, cx, move |window, cx| {
        crate::window_place::follow(opened, window, cx);
        window.set_window_title(&title);
        let ws = cx.new(|cx| workspace::Workspace::new(doc, gpu, window, cx));
        ws.update(cx, |w, cx| w.activate(tab, window, cx));
        ws
    })?;
    Ok(())
}

/// A document window's options: at `place` (where it was before a restart), else where a new one opens.
fn document_window_options(place: Option<&crate::window_place::WindowPlace>, cx: &App) -> WindowOptions {
    let mut options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, noshape_ui::length::document_window(), cx))),
        window_min_size: Some(noshape_ui::length::least_window()),
        #[cfg(target_os = "linux")]
        window_decorations: Some(WindowDecorations::Client),
        app_id: Some("dev.noshape.noshape".into()),
        ..noshape_ui::window_options()
    };
    match place {
        Some(place) => place.apply(&mut options, cx),
        None => crate::window_place::place_new(&mut options, cx),
    }
    options
}

pub(crate) fn open_session_window(session: session::Session, gpu: Gpu, cx: &mut App) -> anyhow::Result<(AnyWindowHandle, Entity<workspace::Workspace>)> {
    noshape_render::perf::milestone("window: opening");
    let options = document_window_options(None, cx);
    let opened = options.window_bounds;
    let (handle, ws) = crate::os_menu::open_window(options, cx, move |window, cx| {
        crate::window_place::follow(opened, window, cx);
        noshape_render::perf::milestone("window: created");
        build_workspace(session, gpu, window, cx)
    })?;
    Ok((handle, ws))
}

/// A document's workspace in `window` (its title, the document model, the live server for the CLI and MCP).
fn build_workspace(session: session::Session, gpu: Gpu, window: &mut Window, cx: &mut App) -> Entity<workspace::Workspace> {
    let probed = session.name().to_string();
    window.set_window_title(&format!("{} — Noshape", session.name()));
    let doc = cx.new(|cx| {
        let mut d = doc_model::DocModel::new(session);
        d.watch_external(cx);
        d.close_on_quit(cx);
        d
    });
    noshape_render::perf::milestone("window: document model");
    PROBED.with_borrow_mut(|all| all.push((probed.clone(), "document", doc.downgrade().into())));
    // The CLI and MCP server edit this document here while it is open.
    crate::live_server::serve(&doc, cx);
    noshape_render::perf::milestone("window: live server");
    let ws = cx.new(|cx| workspace::Workspace::new(doc, gpu, window, cx));
    PROBED.with_borrow_mut(|all| all.push((probed, "workspace", ws.downgrade().into())));
    noshape_render::perf::milestone("window: workspace built");
    let fh = ws.read(cx).focus_handle(cx);
    // The workspace focuses its active tab view (so Part Studio shortcuts
    // work right away); only fall back to the workspace itself.
    window.defer(cx, move |window, cx| {
        if window.focused(cx).is_none() {
            fh.focus(window, cx);
        }
    });
    ws
}

/// `window` (a document window) goes to the document at `path` in place, as live's browser tab navigates (Edit in
/// context on another document's part, and the in-context bar back to the assembly): its content becomes that
/// document's workspace, the document it showed closes here. Also when `path` is open in another window (live: the
/// tab navigates all the same).
pub fn navigate_in_place(window: &mut Window, path: PathBuf, gpu: Gpu, cx: &mut App) -> anyhow::Result<Entity<workspace::Workspace>> {
    let session = session::Session::open(&path)?;
    add_recent(&path);
    let ws = build_workspace(session, gpu, window, cx);
    if !crate::os_menu::replace_content(window, ws.clone().into(), cx) {
        anyhow::bail!("not a document window");
    }
    let me = window.window_handle();
    if cx.has_global::<OpenDocs>() {
        let docs = &mut cx.global_mut::<OpenDocs>().0;
        docs.retain(|_, h| *h != me);
        docs.insert(canonical(&path), me);
    }
    Ok(ws)
}

/// Ask for a document to open and open it: the native dialog when available,
/// otherwise the in-app path prompt in the active window (Linux without an
/// XDG desktop portal), like [`request_open_path`].
pub fn prompt_open(gpu: Gpu, cx: &mut App) {
    let open = move |path: PathBuf, cx: &mut App| {
        if let Err(e) = open_document_window(path, None, gpu, cx) {
            log::error!("open failed: {e:#}");
            crate::start_window::show_with_error(format!("Could not open document: {e:#}"), cx);
        }
    };
    if !native_dialogs_available()
        && let Some(handle) = cx.active_window().or_else(|| cx.windows().into_iter().next())
    {
        // Deferred: the action is dispatched while that window is being
        // updated, so it can't be borrowed right now.
        cx.defer(move |cx| {
            let _ = handle.update(cx, |_, window, cx| request_open_path_for(DialogPurpose::Document, "Open Noshape document", "Noshape document", &["noshape"], window, cx, open));
        });
        return;
    }
    // The folder a document was last opened from (user 11-12).
    let dir = start_dir(DialogPurpose::Document);
    cx.spawn(async move |cx| {
        let file = noshape_app_core::file_dialogs::filtered(rfd::AsyncFileDialog::new().set_title("Open Noshape document").set_directory(&dir), "Noshape document", &["noshape"]).pick_file().await;
        if let Some(f) = file {
            let path = f.path().to_path_buf();
            remember_choice(DialogPurpose::Document, &path);
            cx.update(|cx| open(path, cx));
        }
    })
    .detach();
}
