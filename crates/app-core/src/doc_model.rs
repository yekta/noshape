//! Shared document entity: wraps the [`Session`] and broadcasts changes to
//! every view of the document (tabs, feature lists, version graph).

use crate::session::{Session, Undo};
use gpui_kit::*;
use noshape_model::configuration::ConfigValues;
use noshape_model::document::{TabContent, TabId};
use noshape_model::partstudio::PartStudio;

#[derive(Clone, Debug)]
pub enum DocEvent {
    /// A tab's content changed (regenerate).
    TabChanged(TabId),
    /// Tabs added/removed/renamed/reordered.
    TabsChanged,
    /// The whole document was replaced (undo, branch switch, history view).
    Reloaded,
    /// Versions/branches changed.
    HistoryChanged,
    /// Undo or Redo of a configuration switch: the Part Studio `tab` shows `values` again (no document change).
    ConfigShown { tab: TabId, values: noshape_model::configuration::ConfigValues },
    /// Redo of an edit on its way ([`DocModel::push_coming`]).
    ComingRedone,
    /// The workspace units changed (from `old`); open dialogs stay open.
    UnitsChanged { old: noshape_units::UnitPrefs },
    Error(String),
    /// A user-facing notice (not an error), e.g. a merge result.
    Info(String),
    /// The notice with this text is over in every view that shows it or has it waiting ([`DocModel::end_notice`]).
    NoticeOver(String),
    /// A window action an agent call asked for (live mode: Switch to
    /// reference and the like).
    Ui(noshape_ops::UiRequest),
}

/// An info notice that stays until its × rather than hiding by itself (live ver46-version-tabs: "Can't open tab. …" still
/// up 6.5 s later).
pub fn notice_stays_until_closed(msg: &str) -> bool {
    msg.starts_with("Can't open tab.")
}

pub struct DocModel {
    pub session: Session,
    /// Regeneration caches of Part Studios used as Derived sources.
    pub studio_cache: crate::derived::StudioCache,
    /// The document's assembly evaluator, shared by its Assembly and Drawing tabs: a drawing of an open assembly
    /// reuses its Part Studios' regenerations (asm-isaac-ball's first view regenerated them all again: 37 s, live 10.7).
    pub assemblies: std::sync::Arc<parking_lot::Mutex<noshape_model::assembly::eval::AssemblyEvaluator>>,
    /// A tab edit applied but not committed yet, with its description: an
    /// assembly Insert session (live undoes all its instances in one step).
    /// Any other edit, undo or redo commits it first.
    pending: PendingEdit,
    /// The pending edit is only a preview (the appearance editor's colour while typed): Undo stays off until it is
    /// committed (live ui-parity appearance-editor-hex).
    pending_preview: bool,
    /// Client-only undo steps, each just above the history entry that produced its `at` (live: a new drawing note's
    /// text-editing session, UNDO3; a configuration switch, config-undo-1129): while that entry is the newest one
    /// applied, Undo first pops the newest of them (no model change, Redo enabled) and Redo puts it back. `undone`:
    /// popped, with the redo list's top at that moment (a later edit replaces it, dropping the step as live's redo
    /// list does).
    client_steps: Vec<ClientStep>,
    /// The workspace or version they were made in.
    steps_place: String,
    /// The open window's state (tab shown, cameras, selection), read by the
    /// live-mode server before each agent call (set by the workspace).
    pub window_snapshot: Option<WindowSnapshotFn>,
    /// Undo and Redo are off while a dialog edits something already there (live 2323: Undo greyed while Update
    /// Variable Studio is open).
    pub undo_held: bool,
    /// Versions and history › Compare is on: Undo and Redo are off (live ver-compare-moved-feature, fs-compare).
    pub comparing: bool,
    /// The links of the last notices shown, newest last ([`DocModel::info_with_link`]; stacked toasts keep theirs).
    notice_links: Vec<NoticeLink>,
    /// The banner of the last export's end, gone when the next export starts.
    pub export_notice: Option<String>,
    /// The last input in the window while a notice with a link was set.
    pub notice_input: Option<std::time::Instant>,
    /// Commits the pending edit when the app quits (Quit, logout, shutdown, SIGTERM): Drop alone misses it while
    /// anything else (a background task) still holds the model.
    quit_commit: Option<Subscription>,
    /// The sketch fillet radius last used in any of the document's Part Studios: live's default is R5 on a fresh
    /// load and then sticks for the tab (behaviours "skb: sketch fillet / chamfer DEFAULT value rule").
    pub sketch_fillet_radius: Option<f64>,
}

/// What the window shows, read on demand outside the document's update (see
/// [`DocModel::window_snapshot`]).
pub type WindowSnapshotFn = std::rc::Rc<dyn Fn(&mut App) -> noshape_ops::window::WindowSnapshot>;

#[derive(Clone)]
struct ClientStep {
    at: Option<noshape_store::MicroversionId>,
    undone: Option<Option<noshape_store::MicroversionId>>,
    change: Option<ClientChange>,
}

/// What a client step changed outside the document, put back by Undo and again by Redo.
#[derive(Clone)]
pub enum ClientChange {
    /// A Part Studio's or an assembly's configuration switch: the values shown before and after it.
    Config { tab: TabId, before: noshape_model::configuration::ConfigValues, after: noshape_model::configuration::ConfigValues },
    /// An edit still being worked out, stored when it arrives unless Undo set this to false. Gone with its owner.
    Coming(std::rc::Weak<std::cell::Cell<bool>>),
}

/// An applied, uncommitted tab edit and its description (see
/// [`DocModel::edit_tab_deferred`]).
#[derive(Default)]
struct PendingEdit(Option<(TabId, String)>);

impl PendingEdit {
    /// Record an applied edit of `tab`: it joins the pending one (whose
    /// description stays), or a pending edit of another tab is committed first.
    fn note(&mut self, session: &mut Session, tab: TabId, description: impl FnOnce() -> String) -> anyhow::Result<()> {
        if self.0.as_ref().is_some_and(|(t, _)| *t != tab) {
            self.flush(session)?;
        }
        if self.0.is_none() {
            self.0 = Some((tab, description()));
        }
        Ok(())
    }

    /// Commit the pending edit (if any) as one microversion.
    fn flush(&mut self, session: &mut Session) -> anyhow::Result<()> {
        if let Some((tab, desc)) = self.0.take() {
            session.commit(&[tab], false, &desc)?;
        }
        Ok(())
    }
}

impl EventEmitter<DocEvent> for DocModel {}

/// What a notice's link does.
pub type NoticeAction = std::rc::Rc<dyn Fn(&mut Window, &mut App)>;

/// A notice's link (live 2351: the Merge toast's "Revert to before this merge"): the notice it belongs to, its label
/// and what it does.
#[derive(Clone)]
pub struct NoticeLink {
    pub notice: String,
    /// Empty: the notice has no link, only a look of its own.
    pub label: SharedString,
    pub run: NoticeAction,
    /// How long the info bubble stays when left alone.
    pub stays: std::time::Duration,
    /// Its bubble's look when not the notice's own (an info notice drawn as the green success bubble).
    pub kind: Option<crate::os_ui::BubbleKind>,
}

impl DocModel {
    /// The app's model of an opened document: every tab starts with empty
    /// undo/redo stacks (Onshape's page load; the history stays).
    pub fn new(mut session: Session) -> Self {
        session.forget_undo();
        let steps_place = session.place();
        let studio_cache = crate::derived::StudioCache::default();
        session.reading = noshape_ops::part_numbers::Reading { cache: studio_cache.clone(), store: crate::result_store::store(), later: true };
        let assemblies = std::sync::Arc::new(parking_lot::Mutex::new(crate::derived::assembly_evaluator_with_store(studio_cache.clone(), crate::result_store::store())));
        Self { session, studio_cache, assemblies, pending: PendingEdit::default(), pending_preview: false, client_steps: Vec::new(), steps_place, window_snapshot: None, undo_held: false, comparing: false, notice_links: Vec::new(), export_notice: None, notice_input: None, quit_commit: None, sketch_fillet_radius: None }
    }

    /// The configuration values chosen in `tab`'s Configurations box when it was last viewed, as they were chosen: an
    /// input may have changed since ([`noshape_ops::config::fitting`]).
    pub fn chosen_config(&self, tab: TabId) -> Option<ConfigValues> {
        noshape_ops::last_viewed::config(&self.session.path, Some(&self.session.place()), tab)
    }

    /// Keeps the values chosen in `tab` for the next time the document is opened, at once (not on closing). A version
    /// opens with its defaults each time (live 01-02).
    pub fn note_chosen_config(&self, tab: TabId, values: &ConfigValues) {
        if self.session.viewing.is_some() {
            return;
        }
        noshape_ops::last_viewed::note_config_soon(&self.session.path, &self.session.place(), tab, values);
    }

    /// The configuration last viewed in `tab` (Set to last viewed configuration); None: none was ever chosen.
    pub fn last_viewed_config(&self, tab: TabId) -> Option<ConfigValues> {
        let inputs = noshape_model::assembly::config::inputs_of(&self.session.doc.tab(tab)?.content).inputs;
        Some(noshape_ops::config::fitting(&inputs, &self.chosen_config(tab)?, &self.session.doc.settings.units))
    }

    /// An info notice with a link after it ([`notice_bubble`] draws it in whichever view shows the notice), gone after
    /// `stays_secs`.
    pub fn info_with_link(&mut self, notice: String, label: &str, stays_secs: u64, run: impl Fn(&mut Window, &mut App) + 'static, cx: &mut Context<Self>) {
        self.keep_link(NoticeLink { notice: notice.clone(), label: SharedString::from(label.to_string()), run: std::rc::Rc::new(run), stays: std::time::Duration::from_secs(stays_secs), kind: None });
        cx.emit(DocEvent::Info(notice));
    }

    /// As [`Self::info_with_link`], drawn as the green success bubble (live import-toast-1122: "<file> has been imported.").
    pub fn success_with_link(&mut self, notice: String, label: &str, stays_secs: u64, run: impl Fn(&mut Window, &mut App) + 'static, cx: &mut Context<Self>) {
        self.info_with_link(notice, label, stays_secs, run, cx);
        if let Some(l) = self.notice_links.last_mut() {
            l.kind = Some(crate::os_ui::BubbleKind::Success);
        }
    }

    /// A green notice without a link, gone after 5 s.
    pub fn success(&mut self, notice: String, cx: &mut Context<Self>) {
        self.success_with_link(notice, "", 5, |_, _| {}, cx);
    }

    /// A yellow notice that stays until ×, with a link after it (`label` empty: none).
    pub fn warning_with_link(&mut self, notice: String, label: &str, run: impl Fn(&mut Window, &mut App) + 'static, cx: &mut Context<Self>) {
        self.error_with_link(notice, label, run, cx);
        if let Some(l) = self.notice_links.last_mut() {
            l.kind = Some(crate::os_ui::BubbleKind::Warning);
        }
    }

    /// Takes `notice` away wherever it shows or waits: it was closed, its time is up, or its result is there.
    pub fn end_notice(&mut self, notice: &str, cx: &mut Context<Self>) {
        cx.emit(DocEvent::NoticeOver(notice.to_string()));
    }

    /// An error notice (red, stays until ×) with a link after it.
    pub fn error_with_link(&mut self, notice: String, label: &str, run: impl Fn(&mut Window, &mut App) + 'static, cx: &mut Context<Self>) {
        self.keep_link(NoticeLink { notice: notice.clone(), label: SharedString::from(label.to_string()), run: std::rc::Rc::new(run), stays: std::time::Duration::MAX, kind: None });
        cx.emit(DocEvent::Error(notice));
    }

    /// An input in the document's window (a linked notice stays its time from the last one).
    pub fn note_input(&mut self, now: std::time::Instant) {
        if !self.notice_links.is_empty() {
            self.notice_input = Some(now);
        }
    }

    fn keep_link(&mut self, link: NoticeLink) {
        self.notice_links.retain(|l| l.notice != link.notice);
        if self.notice_links.len() >= 8 {
            self.notice_links.remove(0);
        }
        self.notice_links.push(link);
    }

    /// The link of the notice `notice`, if it has one.
    pub fn notice_link(&self, notice: &str) -> Option<NoticeLink> {
        self.notice_links.iter().rev().find(|l| l.notice == notice).cloned()
    }

    /// Provider giving Derived features access to the other Part Studios.
    pub fn derived_provider(&self) -> std::sync::Arc<crate::derived::DocStudios> {
        crate::derived::DocStudios::new(self.session.doc.clone(), self.studio_cache.clone())
    }

    /// The document's Feature Studios, compiled (cached by source); also
    /// registers their custom feature schemas.
    pub fn custom_features(&self) -> std::sync::Arc<noshape_model::custom::DocumentScripts> {
        noshape_model::custom::DocumentScripts::from_document(&self.session.doc)
    }

    /// The custom features for a regeneration: compiled in its background task on first use, not on the UI thread
    /// (a document's first compile takes ~50 ms).
    pub fn custom_features_lazy(&self) -> std::sync::Arc<noshape_model::custom::LazyScripts> {
        noshape_model::custom::LazyScripts::new(noshape_model::custom::DocumentScripts::sources(&self.session.doc))
    }

    /// The custom features if compiled already (what a frame may read), else None: [`compile_custom_features`]
    /// compiles them in the background.
    pub fn custom_features_if_compiled(&self) -> Option<std::sync::Arc<noshape_model::custom::DocumentScripts>> {
        noshape_model::custom::DocumentScripts::if_compiled(&self.session.doc)
    }

    pub fn name(&self) -> String {
        self.session.name()
    }

    pub fn studio(&self, tab: TabId) -> Option<&PartStudio> {
        match &self.session.doc.tab(tab)?.content {
            TabContent::PartStudio(ps) => Some(ps),
            _ => None,
        }
    }

    /// Edit a Part Studio and commit the change as one microversion.
    pub fn edit_studio<R>(&mut self, tab: TabId, description: &str, cx: &mut Context<Self>, f: impl FnOnce(&mut PartStudio) -> R) -> Option<R> {
        self.edit_studio_as(tab, description, Undo::Yes, cx, f)
    }

    /// [`Self::edit_studio`] that Undo doesn't take back: part metadata (live parts-multi-properties: Properties'
    /// Save leaves Undo off).
    pub fn edit_studio_not_undoable<R>(&mut self, tab: TabId, description: &str, cx: &mut Context<Self>, f: impl FnOnce(&mut PartStudio) -> R) -> Option<R> {
        self.edit_studio_as(tab, description, Undo::No, cx, f)
    }

    /// [`Self::edit_studio`] committed as `undo` says (`Undo::EvenUnchanged`: a sketch closed with ✓ and no change still
    /// enables Undo, live).
    pub fn edit_studio_as<R>(&mut self, tab: TabId, description: &str, undo: Undo, cx: &mut Context<Self>, f: impl FnOnce(&mut PartStudio) -> R) -> Option<R> {
        self.flush_pending(cx);
        if self.session.read_only() {
            cx.emit(DocEvent::Error("This is a read-only view of history. Return to the workspace to edit.".into()));
            return None;
        }
        let tab_name = self.session.doc.tab(tab).map(|t| t.name.clone()).unwrap_or_default();
        let r = match &mut self.session.doc.tab_mut(tab)?.content {
            TabContent::PartStudio(ps) => f(ps),
            _ => return None,
        };
        // A renamed part renames its instances, in the same change.
        let mut tabs = vec![tab];
        tabs.extend(noshape_model::assembly::follow_part_names(&mut self.session.doc, tab));
        let desc = format!("{tab_name} :: {description}");
        let done = match undo {
            Undo::Yes => self.session.commit(&tabs, false, &desc),
            Undo::No => self.session.commit_not_undoable(&tabs, &desc),
            Undo::EvenUnchanged => self.session.commit_step(&tabs, &desc),
            Undo::Late(step) => self.session.commit_late(&tabs, &desc, step),
        };
        if let Err(e) = done {
            cx.emit(DocEvent::Error(format!("Could not save change: {e:#}")));
        }
        for t in tabs {
            cx.emit(DocEvent::TabChanged(t));
        }
        cx.notify();
        Some(r)
    }

    /// Edit any tab content (assembly, drawing...).
    pub fn edit_tab<R>(&mut self, tab: TabId, description: &str, cx: &mut Context<Self>, f: impl FnOnce(&mut TabContent) -> R) -> Option<R> {
        self.edit_tab_as(tab, description, false, cx, f)
    }

    /// [`Self::edit_tab`] made in tab `origin` (an inserted Variable Studio's table in a Part Studio's panel): Undo
    /// takes it back there ([`Session::set_undo_origin`]).
    pub fn edit_tab_in<R>(&mut self, tab: TabId, origin: TabId, description: &str, cx: &mut Context<Self>, f: impl FnOnce(&mut TabContent) -> R) -> Option<R> {
        if self.session.read_only() {
            return None;
        }
        self.flush_pending(cx);
        let tab_name = self.session.doc.tab(tab).map(|t| t.name.clone()).unwrap_or_default();
        let r = f(&mut self.session.doc.tab_mut(tab)?.content);
        match self.session.commit(&[tab], false, &format!("{tab_name} :: {description}")) {
            Ok(after) if origin != tab => self.session.set_undo_origin(after, origin),
            Ok(_) => {}
            Err(e) => cx.emit(DocEvent::Error(format!("Could not save change: {e:#}"))),
        }
        cx.emit(DocEvent::TabChanged(tab));
        cx.notify();
        Some(r)
    }

    /// [`Self::edit_tab`] as an undo step even when it changes nothing (live's Hide mates on hidden mates).
    pub fn edit_tab_step<R>(&mut self, tab: TabId, description: &str, cx: &mut Context<Self>, f: impl FnOnce(&mut TabContent) -> R) -> Option<R> {
        self.edit_tab_as(tab, description, true, cx, f)
    }

    /// [`Self::edit_tab`] that Undo doesn't take back (live: a Variable Studio's Insert into all).
    pub fn edit_tab_not_undoable<R>(&mut self, tab: TabId, description: &str, cx: &mut Context<Self>, f: impl FnOnce(&mut TabContent) -> R) -> Option<R> {
        if self.session.read_only() {
            return None;
        }
        self.flush_pending(cx);
        let r = match self.session.edit_tab_not_undoable(tab, description, f) {
            Ok(r) => r,
            Err(e) => {
                cx.emit(DocEvent::Error(format!("Could not save change: {e:#}")));
                None
            }
        };
        cx.emit(DocEvent::TabChanged(tab));
        cx.notify();
        r
    }

    fn edit_tab_as<R>(&mut self, tab: TabId, description: &str, step: bool, cx: &mut Context<Self>, f: impl FnOnce(&mut TabContent) -> R) -> Option<R> {
        if self.session.read_only() {
            return None;
        }
        self.flush_pending(cx);
        let tab_name = self.session.doc.tab(tab).map(|t| t.name.clone()).unwrap_or_default();
        let r = f(&mut self.session.doc.tab_mut(tab)?.content);
        let description = format!("{tab_name} :: {description}");
        let committed = if step { self.session.commit_step(&[tab], &description) } else { self.session.commit(&[tab], false, &description) };
        if let Err(e) = committed {
            cx.emit(DocEvent::Error(format!("Could not save change: {e:#}")));
        }
        cx.emit(DocEvent::TabChanged(tab));
        cx.notify();
        Some(r)
    }

    /// Edit a tab without committing: the change joins the pending edit
    /// (the first one's description is kept) until [`Self::flush_pending`].
    pub fn edit_tab_deferred<R>(&mut self, tab: TabId, description: &str, cx: &mut Context<Self>, f: impl FnOnce(&mut TabContent) -> R) -> Option<R> {
        if self.session.read_only() {
            return None;
        }
        let r = f(&mut self.session.doc.tab_mut(tab)?.content);
        self.pending_preview = false;
        let tab_name = self.session.doc.tab(tab).map(|t| t.name.clone()).unwrap_or_default();
        if let Err(e) = self.pending.note(&mut self.session, tab, || format!("{tab_name} :: {description}")) {
            cx.emit(DocEvent::Error(format!("Could not save change: {e:#}")));
        }
        self.close_on_quit(cx);
        cx.emit(DocEvent::TabChanged(tab));
        cx.notify();
        Some(r)
    }

    /// [`Self::edit_tab_deferred`] for a preview: Undo doesn't offer it until it is committed.
    pub fn edit_tab_preview<R>(&mut self, tab: TabId, description: &str, cx: &mut Context<Self>, f: impl FnOnce(&mut TabContent) -> R) -> Option<R> {
        let preview = self.pending.0.is_none() || self.pending_preview;
        let r = self.edit_tab_deferred(tab, description, cx, f);
        self.pending_preview = preview;
        r
    }

    /// Quitting commits the pending edit and closes the file: the process ends without dropping the document, and only
    /// the close lets SQLite fold the write-ahead log in and remove the -wal and -shm beside it.
    pub fn close_on_quit(&mut self, cx: &mut Context<Self>) {
        if self.quit_commit.is_some() {
            return;
        }
        crate::quit::watch(cx);
        self.quit_commit = Some(cx.on_app_quit(|this, cx| {
            this.flush_pending(cx);
            this.session.store.suspend();
            noshape_ops::last_viewed::flush();
            async {}
        }));
    }

    /// Notes the parts `tab` shows, `studio` regenerated to `states` in configuration `config`: nothing where the
    /// document has it otherwise by now. The Part Studio as the document has it then.
    pub fn note_parts(&mut self, tab: TabId, studio: &PartStudio, config: &noshape_model::configuration::ConfigValues, states: &[noshape_model::display::FeatureState], cx: &mut Context<Self>) -> Option<PartStudio> {
        self.read_parts(cx);
        if self.has_pending() || self.studio(tab) != Some(studio) {
            return None;
        }
        self.session.note_parts(tab, config, states);
        self.studio(tab).filter(|now| *now != studio).cloned()
    }

    /// Reads in the background which parts Part Studios had that an edit changed before this was known.
    fn read_parts(&mut self, cx: &mut Context<Self>) {
        let Some(unread) = self.session.take_unread() else { return };
        let (reader, reading) = (self.session.store.reader(), self.session.reading.clone());
        cx.spawn(async move |this, cx| {
            let of = unread.clone();
            let read = cx.background_spawn(async move {
                let doc = Session::read_state(&reader?, of.at)?;
                anyhow::Ok(noshape_ops::part_numbers::read(&doc, &of.tabs, &reading))
            });
            let numbers = read.await.unwrap_or_else(|e| {
                log::warn!("the parts before an edit couldn't be read: {e:#}");
                Default::default()
            });
            let _ = this.update(cx, |this: &mut Self, cx| {
                if let Err(e) = this.session.keep_read_parts(&unread, &numbers) {
                    cx.emit(DocEvent::Error(format!("Could not save change: {e:#}")));
                }
                for tab in unread.tabs {
                    cx.emit(DocEvent::TabChanged(tab));
                }
                this.read_parts(cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// Commit the pending edit (if any) as one microversion.
    pub fn flush_pending(&mut self, cx: &mut Context<Self>) {
        self.pending_preview = false;
        if let Err(e) = self.pending.flush(&mut self.session) {
            cx.emit(DocEvent::Error(format!("Could not save change: {e:#}")));
        }
    }

    /// An edit is waiting to be committed (see [`Self::edit_tab_deferred`]).
    pub fn has_pending(&self) -> bool {
        self.pending.0.is_some()
    }

    /// Undo is possible (a pending edit counts: Undo commits then reverts it).
    pub fn can_undo(&self) -> bool {
        !self.undo_held && !self.comparing && ((self.pending.0.is_some() && !self.pending_preview) || self.client_step_here(false).is_some() || self.session.can_undo())
    }

    /// Redo is possible (not over a pending edit, whose commit clears it).
    pub fn can_redo(&self) -> bool {
        !self.undo_held && !self.comparing && self.pending.0.is_none() && (self.client_step_here(true).is_some() || self.session.can_redo())
    }

    /// Push a client-only undo step over the last commit (see
    /// `client_steps`; live UNDO3: placing a drawing note takes two undo
    /// steps, the 1st changes nothing in the model).
    pub fn push_client_step(&mut self, cx: &mut Context<Self>) {
        self.push_client_change(None, cx);
    }

    /// Push a client-only undo step that `change` describes; like any new step it clears Redo.
    pub fn push_client_change(&mut self, change: Option<ClientChange>, cx: &mut Context<Self>) {
        self.flush_pending(cx);
        self.client_steps.retain(|c| c.undone.is_none());
        if self.session.undo_tops().1.is_some() {
            self.session.forget_undo_since(self.session.undo_len());
        }
        self.client_steps.push(ClientStep { at: self.session.undo_tops().0, undone: None, change });
        cx.notify();
    }

    /// An edit on its way is the newest undo step until it is stored (`wanted` false: it was undone) or dropped.
    pub fn push_coming(&mut self, wanted: &std::rc::Rc<std::cell::Cell<bool>>, cx: &mut Context<Self>) {
        let change = Some(ClientChange::Coming(std::rc::Rc::downgrade(wanted)));
        self.client_steps.push(ClientStep { at: self.session.undo_tops().0, undone: None, change });
        cx.notify();
    }

    /// The client step next for Undo (`undone` false: the newest one not popped) or for Redo (true: the oldest popped).
    fn client_step_here(&self, undone: bool) -> Option<usize> {
        let (top, redo_top) = self.session.undo_tops();
        if self.pending.0.is_some() {
            return None;
        }
        let gone = |c: &ClientStep| matches!(&c.change, Some(ClientChange::Coming(w)) if w.strong_count() == 0);
        let here = |c: &ClientStep| c.at == top && !gone(c) && if undone { c.undone == Some(redo_top) } else { c.undone.is_none() };
        if undone { self.client_steps.iter().position(here) } else { self.client_steps.iter().rposition(here) }
    }

    /// Pops (`undo`) or puts back a client step, showing its change.
    fn apply_client_step(&mut self, i: usize, undo: bool, cx: &mut Context<Self>) {
        let redo_top = self.session.undo_tops().1;
        let step = &mut self.client_steps[i];
        step.undone = undo.then_some(redo_top);
        match &step.change {
            Some(ClientChange::Config { tab, before, after }) => {
                let values = if undo { before.clone() } else { after.clone() };
                cx.emit(DocEvent::ConfigShown { tab: *tab, values });
            }
            Some(ClientChange::Coming(wanted)) => {
                if let Some(wanted) = wanted.upgrade() {
                    wanted.set(!undo);
                    if !undo {
                        cx.emit(DocEvent::ComingRedone);
                    }
                }
            }
            None => {}
        }
        cx.notify();
    }

    /// Structural document edit (tabs added/removed/renamed).
    pub fn edit_document(&mut self, description: &str, cx: &mut Context<Self>, f: impl FnOnce(&mut noshape_model::Document)) {
        if self.session.read_only() {
            return;
        }
        self.flush_pending(cx);
        f(&mut self.session.doc);
        if let Err(e) = self.session.commit_all(description) {
            cx.emit(DocEvent::Error(format!("Could not save change: {e:#}")));
        }
        cx.emit(DocEvent::TabsChanged);
        cx.notify();
    }

    /// A structural edit Ctrl+Z can't undo (Onshape: deleting a tab; the
    /// Versions and history panel restores it).
    pub fn edit_document_not_undoable(&mut self, description: &str, cx: &mut Context<Self>, f: impl FnOnce(&mut noshape_model::Document)) {
        if self.session.read_only() {
            return;
        }
        self.flush_pending(cx);
        f(&mut self.session.doc);
        if let Err(e) = self.session.commit_all_not_undoable(description) {
            cx.emit(DocEvent::Error(format!("Could not save change: {e:#}")));
        }
        cx.emit(DocEvent::TabsChanged);
        cx.notify();
    }

    pub fn undo(&mut self, cx: &mut Context<Self>) {
        if self.undo_held || self.comparing {
            return;
        }
        self.flush_pending(cx);
        if let Some(i) = self.client_step_here(false) {
            self.apply_client_step(i, true, cx);
            return;
        }
        match self.session.undo() {
            Ok(true) => cx.emit(DocEvent::Reloaded),
            Ok(false) => {}
            Err(e) => cx.emit(DocEvent::Error(format!("Undo failed: {e:#}"))),
        }
        cx.notify();
    }

    /// Drops the pending edit: it is committed, undone, and leaves no Redo
    /// (a cancelled dialog's session edits; live asm-insert-esc-pending).
    pub fn discard_pending(&mut self, cx: &mut Context<Self>) {
        if self.pending.0.is_none() {
            return;
        }
        let mark = self.session.undo_len();
        self.undo(cx);
        self.session.forget_undo_since(mark);
        cx.notify();
    }

    /// Drops the redo list when `step` is still its top (a closed dialog's undone step).
    pub fn forget_redo_of(&mut self, step: noshape_store::MicroversionId, cx: &mut Context<Self>) {
        if self.pending.0.is_some() || self.session.undo_tops().1 != Some(step) {
            return;
        }
        self.session.forget_undo_since(self.session.undo_len());
        cx.notify();
    }

    pub fn redo(&mut self, cx: &mut Context<Self>) {
        if self.undo_held || self.comparing {
            return;
        }
        self.flush_pending(cx);
        if let Some(i) = self.client_step_here(true) {
            self.apply_client_step(i, false, cx);
            return;
        }
        match self.session.redo() {
            Ok(true) => cx.emit(DocEvent::Reloaded),
            Ok(false) => {}
            Err(e) => cx.emit(DocEvent::Error(format!("Redo failed: {e:#}"))),
        }
        cx.notify();
    }

    /// Another process writing this file (the document open in a second
    /// window, an agent): its edits show here within ~1.5 s, as live shows
    /// another writer's edit in an open tab (qa TWO-PROCESS-LOST-EDIT). The
    /// poll is one query while nothing changed; it stops with the document.
    pub fn watch_external(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(std::time::Duration::from_millis(1500)).await;
                let alive = this.update(cx, |d: &mut DocModel, cx| {
                    // An edit waiting to be committed merges on its commit instead.
                    if d.has_pending() {
                        return;
                    }
                    match d.session.sync_external() {
                        Ok(true) => d.reloaded(cx),
                        Ok(false) => {}
                        Err(e) => log::warn!("checking for other writers: {e:#}"),
                    }
                });
                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    pub fn reloaded(&mut self, cx: &mut Context<Self>) {
        self.pending = PendingEdit::default();
        let place = self.session.place();
        if place != self.steps_place {
            self.client_steps.clear();
            self.steps_place = place;
        }
        cx.emit(DocEvent::Reloaded);
        cx.emit(DocEvent::HistoryChanged);
        cx.notify();
    }
}

impl Drop for DocModel {
    /// A pending edit is saved even if the app quits mid-session.
    fn drop(&mut self) {
        let _ = self.pending.flush(&mut self.session);
    }
}

/// The message bubble of a document notice: `msg` with its link when [`DocModel::info_with_link`] gave it one (the link
/// closes the bubble after it runs), and ×. The Part Studio's, the Assembly's and the workspace's toasts all draw it.
/// Compile `doc`'s Feature Studios in the background (their schemas registered for the toolbar and the feature
/// list), then redraw; nothing when they are compiled already.
pub fn compile_custom_features(doc: &Entity<DocModel>, cx: &mut App) {
    let src = noshape_model::custom::DocumentScripts::sources(&doc.read(cx).session.doc);
    if src.compiled() {
        return;
    }
    let work = cx.background_spawn(async move {
        noshape_model::custom::DocumentScripts::from_sources(&src);
    });
    cx.spawn(async move |cx| {
        work.await;
        cx.update(|cx| cx.refresh_windows());
    })
    .detach();
}

pub fn notice_bubble(id: impl Into<ElementId>, kind: impl Into<crate::os_ui::BubbleKind>, msg: String, doc: &Entity<DocModel>, on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + Clone + 'static, cx: &App) -> Stateful<Div> {
    let on_close = {
        let (doc, msg) = (doc.clone(), msg.clone());
        move |e: &ClickEvent, window: &mut Window, cx: &mut App| {
            on_close(e, window, cx);
            doc.update(cx, |d, cx| d.end_notice(&msg, cx));
        }
    };
    match doc.read(cx).notice_link(&msg) {
        Some(link) if link.label.is_empty() => crate::os_ui::message_bubble(id, link.kind.unwrap_or_else(|| kind.into()), msg, on_close, cx),
        Some(link) => {
            let close = on_close.clone();
            let kind = link.kind.unwrap_or_else(|| kind.into());
            crate::os_ui::message_bubble_with_link(id, kind, msg, link.label.clone(), move |e, window, cx| {
                (link.run)(window, cx);
                close(e, window, cx);
            }, on_close, cx)
        }
        None => crate::os_ui::message_bubble(id, kind, msg, on_close, cx),
    }
}

/// The notice as the ui-parity state reads it: its text, then its link's (live "Merged B1 into Main. Revert to before
/// this merge").
pub fn notice_text(doc: &Entity<DocModel>, msg: String, cx: &App) -> String {
    match doc.read(cx).notice_link(&msg) {
        Some(link) if !link.label.is_empty() => format!("{msg} {}", link.label),
        _ => msg,
    }
}

#[cfg(test)]
mod tests {
    use super::{PendingEdit, Session};
    use noshape_model::Document;

    /// Live: a reopened document has nothing to undo, though its history
    /// (and the CLI's undo) keeps the edits.
    #[test]
    fn a_reopened_document_starts_with_nothing_to_undo() {
        let dir = std::env::temp_dir().join(format!("noshape-reopen-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("r.noshape");
        let _ = std::fs::remove_file(&path);
        let mut s = Session::create(&path, Document::new()).unwrap();
        s.doc.settings.description = "Edited".into();
        s.commit(&[], true, "Edit description").unwrap();
        drop(s);
        let cli = Session::open(&path).unwrap();
        assert!(cli.can_undo());
        let app = super::DocModel::new(Session::open(&path).unwrap());
        assert!(!app.can_undo() && !app.can_redo());
        assert_eq!(app.session.doc.settings.description, "Edited");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// qa5 UNDO1: an Insert session's edits (insert, drop) are one undo step.
    #[test]
    fn deferred_edits_are_one_undo_step() {
        let dir = std::env::temp_dir().join(format!("noshape-pending-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("p.noshape");
        let _ = std::fs::remove_file(&path);
        let mut s = Session::create(&path, Document::new()).unwrap();
        let tab = s.doc.tabs[0].id;
        // A content edit (a rename alone isn't undoable, qa5 TABS5).
        let rollback = |s: &mut Session, at: usize| {
            if let Some(noshape_model::TabContent::PartStudio(ps)) = s.doc.tab_mut(tab).map(|t| &mut t.content) {
                ps.rollback = Some(at);
            }
        };
        let mut p = PendingEdit::default();
        rollback(&mut s, 0);
        p.note(&mut s, tab, || "Insert".into()).unwrap();
        rollback(&mut s, 1);
        p.note(&mut s, tab, || "Place".into()).unwrap();
        assert!(!s.can_undo());
        p.flush(&mut s).unwrap();
        assert!(s.can_undo());
        s.undo().unwrap();
        assert!(matches!(&s.doc.tab(tab).unwrap().content, noshape_model::TabContent::PartStudio(ps) if ps.rollback.is_none()));
        assert!(!s.can_undo());
        let _ = std::fs::remove_file(&path);
    }
}
