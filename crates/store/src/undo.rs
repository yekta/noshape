//! Session undo/redo on top of the never-destructive microversion history.

use crate::{BranchId, Document, MicroversionId, Result, StoreError};

/// Edits that Ctrl+Z can't revert: Onshape's tab operations (live qa5
/// 10-21: rename, reorder, delete, duplicate; new tabs and folders start
/// with an empty stack). A deleted tab comes back only by restoring from the
/// Versions and history panel. They are not recorded; earlier edits stay
/// undoable.
pub const NOT_UNDOABLE_PREFIXES: &[&str] = &[
    "Delete tab",
    "Rename tab",
    "Reorder tabs",
    "Duplicate tab",
    "Insert tab",
    "Paste tab",
    "Create folder",
    "Move to folder",
    "Unpack folder",
    "Add selection to folder",
    "Move tab to document",
    "Part out",
    "Create Drawing of",
    // Live (asm-menu-create-empty-subassembly): Undo stays off after it.
    "Create empty subassembly",
    "Import ",
    "Store ",
    KEEP_PART_NUMBERS,
];

/// Parts read after the edit that could change them (`noshape_ops::part_numbers`): no edit of the document.
pub const KEEP_PART_NUMBERS: &str = "Keep part references";

/// What [`UndoStack::undo_in_keeping`] / [`UndoStack::redo_in_keeping`] write
/// back for a blob: given its name and the value undo/redo would restore.
pub type KeepBlob<'a> = dyn Fn(&str, Option<Vec<u8>>) -> Option<Vec<u8>> + 'a;

/// A name's three-way merge (name, base, ours, theirs): how an edit is undone or redone on a state a merge changed
/// since (the model's per-feature merge for a tab).
pub type ThreeWay<'a> = dyn Fn(&str, Option<&[u8]>, Option<&[u8]>, Option<&[u8]>) -> Option<Vec<u8>> + 'a;

/// Edits Ctrl+Z can't revert that also end the undo of the tabs they
/// change: Dissolve subassembly takes no step (request 1582). (Ours restores
/// whole tab states, which would bring the dissolved instances back, so the
/// edits before it go.) Move to new subassembly is one undo step, where live
/// has none (behaviours.md 24166; kept: DECISIONS 2026-12-23).
pub const NOT_UNDOABLE_PURGING: &[&str] = &["Dissolve subassembly"];

/// Whether a change description is one of [`NOT_UNDOABLE_PREFIXES`] or
/// [`NOT_UNDOABLE_PURGING`].
pub fn is_not_undoable(description: &str) -> bool {
    // Edits of a tab read "<tab name> :: <edit>" (a tab may be called "Import 1").
    !description.contains(" :: ") && NOT_UNDOABLE_PREFIXES.iter().chain(NOT_UNDOABLE_PURGING).any(|p| description.starts_with(p))
}

/// Whether a change description is one of [`NOT_UNDOABLE_PURGING`].
pub fn purges_undo(description: &str) -> bool {
    !description.contains(" :: ") && NOT_UNDOABLE_PURGING.iter().any(|p| description.starts_with(p))
}

/// Marks a late change ([`UndoStack::commit_late`]) for a reopened document: the step it belongs to, if any.
fn late_key(after: MicroversionId) -> String {
    format!("undo_late:{after}")
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    /// State before the edit.
    before: MicroversionId,
    /// State the edit produced.
    after: MicroversionId,
    description: String,
    /// Names the edit changed (None: not known yet, read from the store).
    changed: Option<Vec<String>>,
    /// The tab's name the edit was made in when that isn't one it changed (a Variable Studio's table edited in a
    /// Part Studio's panel): per-tab undo follows it.
    origin: Option<String>,
    /// A merge came after it: undone (and redone) as a three-way merge onto the head, so the merge's changes stay.
    merged_since: bool,
    /// Undone when a late change came in ([`UndoStack::commit_late`]): redone with it.
    late_since: bool,
}

/// Undo/redo for one branch during one editing session.
///
/// Semantics (Onshape-like, history is never destroyed):
///
/// * Every edit made through [`UndoStack::commit`] (or registered with
///   [`UndoStack::record`]) pushes an entry `(before, after, description)`
///   and clears the redo list of the tabs it changed.
/// * [`UndoStack::undo`] pops the newest entry and creates a **new**
///   microversion on the branch whose content equals `before`, described
///   `"Undo <description>"`. The entry moves to the redo list.
/// * [`UndoStack::redo`] pops the newest redo entry and creates a new
///   microversion whose content equals `after` (`"Redo <description>"`).
/// * Undo and redo restore whole document states (all blob names), so they
///   are exact as long as every edit of the branch goes through the stack.
///   If the branch head was moved by something the stack did not see
///   (another window, a merge or restore that was not recorded), the next
///   undo/redo returns [`StoreError::UndoStale`] and clears the stack rather
///   than silently discarding that change.
/// * Undo and redo are themselves microversions ("Undo …" / "Redo …"), so
///   [`UndoStack::from_history`] rebuilds the stack of a reopened document
///   by replaying the branch's history: undo works across sessions.
#[derive(Clone, Debug)]
pub struct UndoStack {
    branch: BranchId,
    undo: Vec<Entry>,
    redo: Vec<Entry>,
    /// Branch head after the last operation known to the stack.
    expected_head: Option<MicroversionId>,
    limit: usize,
}

impl UndoStack {
    /// Default maximum number of undo steps.
    pub const DEFAULT_LIMIT: usize = 1000;

    pub fn new(branch: BranchId) -> Self {
        UndoStack {
            branch,
            undo: Vec::new(),
            redo: Vec::new(),
            expected_head: None,
            limit: Self::DEFAULT_LIMIT,
        }
    }

    /// Rebuilds the stack a session would have after making the branch's
    /// recent edits (at most `limit` undo steps), by replaying its
    /// first-parent history: ordinary microversions are edits, "Undo X" and
    /// "Redo X" move the matching entry between the lists. History made on
    /// other branches (before this branch was created) is not replayed.
    pub fn from_history(doc: &Document, branch: BranchId, limit: usize) -> Result<Self> {
        let mut stack = UndoStack::new(branch).with_limit(limit);
        // Undo/redo pairs can push and pop many times; look back further than `limit`.
        let window = limit.saturating_mul(4).max(64);
        let mut hist = doc.first_parents(doc.head(branch)?, Some(window))?;
        hist.reverse();
        for m in &hist {
            let Some(&parent) = m.parents.first() else { continue };
            if m.branch != branch {
                stack.clear();
                continue;
            }
            let d = m.description.as_str();
            if is_not_undoable(d) {
                if purges_undo(d) {
                    stack.forget_touching(doc, parent, m.id)?;
                }
                stack.expected_head = Some(m.id);
                continue;
            }
            // Scoped undo/redo may revert an entry below the newest one.
            let undo_at = d.strip_prefix("Undo ").and_then(|rest| stack.undo.iter().rposition(|e| e.description == rest));
            let redo_at = d.strip_prefix("Redo ").and_then(|rest| stack.redo.iter().rposition(|e| e.description == rest));
            if let Some(i) = undo_at.filter(|_| stack.expected_head == Some(parent)) {
                let mut e = stack.undo.remove(i);
                e.changed = Some(Self::changed_names(doc, &e)?);
                stack.redo.push(e);
                stack.expected_head = Some(m.id);
            } else if let Some(i) = redo_at.filter(|_| stack.expected_head == Some(parent)) {
                let e = stack.redo.remove(i);
                stack.undo.push(if e.late_since { Entry { before: parent, after: m.id, late_since: false, ..e } } else { e });
                stack.expected_head = Some(m.id);
            } else if let Some(step) = doc.get_meta(&late_key(m.id))? {
                let step = std::str::from_utf8(&step).ok().and_then(|s| s.parse().ok());
                stack.record_late(doc, parent, m.id, d, step)?;
            } else if stack.redo.is_empty() {
                stack.record(parent, m.id, d);
            } else {
                let changed = doc.diff(parent, m.id)?.into_iter().map(|c| c.name).collect();
                stack.push(Entry { before: parent, after: m.id, description: d.to_string(), changed: Some(changed), origin: None, merged_since: false, late_since: false });
            }
        }
        stack.expected_head = Some(doc.head(branch)?);
        Ok(stack)
    }

    /// Sets the maximum number of undo steps (oldest are dropped).
    pub fn with_limit(mut self, limit: usize) -> Self {
        self.limit = limit.max(1);
        self
    }

    pub fn branch(&self) -> BranchId {
        self.branch
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Description of the edit [`UndoStack::undo`] would revert.
    pub fn undo_description(&self) -> Option<&str> {
        self.undo.last().map(|e| e.description.as_str())
    }

    /// Description of the edit [`UndoStack::redo`] would re-apply.
    pub fn redo_description(&self) -> Option<&str> {
        self.redo.last().map(|e| e.description.as_str())
    }

    /// The state the newest undo entry produced (identifies that entry
    /// across undo / redo, which keep it).
    pub fn undo_top(&self) -> Option<MicroversionId> {
        self.undo.last().map(|e| e.after)
    }

    /// The state the newest redo entry produces.
    pub fn redo_top(&self) -> Option<MicroversionId> {
        self.redo.last().map(|e| e.after)
    }

    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }

    pub fn redo_len(&self) -> usize {
        self.redo.len()
    }

    /// Forgets the edits after the first `len` (a dialog's preview edits on
    /// Cancel: not undoable, as if never made).
    pub fn forget_since(&mut self, len: usize) {
        self.undo.truncate(len);
    }

    pub fn forget_redo(&mut self) {
        self.redo.clear();
    }

    /// Drops the redo entries `in_scope` (given the names they change, or their origin); other tabs' stay.
    pub fn forget_redo_in(&mut self, doc: &Document, in_scope: &dyn Fn(&[String]) -> bool) {
        self.redo.retain(|e| Self::scope_names(doc, e).is_ok_and(|names| !in_scope(&names)));
    }

    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
        self.expected_head = None;
    }

    /// Commits an edit that can't be undone (see [`NOT_UNDOABLE_PREFIXES`]):
    /// it is not recorded; the redo list is dropped as after any edit.
    pub fn commit_not_undoable<N: AsRef<str>, B: AsRef<[u8]>>(&mut self, doc: &mut Document, changes: &[(N, Option<B>)], description: &str) -> Result<MicroversionId> {
        let before = doc.head(self.branch)?;
        let after = doc.commit(self.branch, changes, description)?;
        if self.expected_head.is_some_and(|h| h != before) {
            self.undo.clear();
        }
        self.redo.clear();
        if purges_undo(description) {
            self.forget_touching(doc, before, after)?;
        }
        self.expected_head = Some(after);
        Ok(after)
    }

    /// Drops the entries that changed a tab the edit `before` → `after`
    /// changed ([`NOT_UNDOABLE_PURGING`]).
    fn forget_touching(&mut self, doc: &Document, before: MicroversionId, after: MicroversionId) -> Result<()> {
        let tabs: Vec<String> = doc.diff(before, after)?.into_iter().map(|c| c.name).filter(|n| n.starts_with("tab/")).collect();
        let mut keep = |e: &Entry| Self::changed_names(doc, e).is_ok_and(|c| !c.iter().any(|n| tabs.contains(n)));
        self.undo.retain(&mut keep);
        self.redo.retain(&mut keep);
        Ok(())
    }

    fn changed_names(doc: &Document, e: &Entry) -> Result<Vec<String>> {
        match &e.changed {
            Some(c) => Ok(c.clone()),
            None => Ok(doc.diff(e.before, e.after)?.into_iter().map(|c| c.name).collect()),
        }
    }

    /// The names an `in_scope` test sees for an edit: its origin when it has one, else the names it changed.
    fn scope_names(doc: &Document, e: &Entry) -> Result<Vec<String>> {
        match &e.origin {
            Some(o) => Ok(vec![o.clone()]),
            None => Self::changed_names(doc, e),
        }
    }

    /// The edit that produced `after` was made in the tab named `origin` (see `Entry::origin`).
    pub fn set_origin(&mut self, after: MicroversionId, origin: String) {
        if let Some(e) = self.undo.iter_mut().rev().find(|e| e.after == after) {
            e.origin = Some(origin);
        }
    }

    /// Whether some edit `in_scope` (given the names it changed, or its origin) can be undone.
    pub fn can_undo_in(&self, doc: &Document, in_scope: &dyn Fn(&[String]) -> bool) -> bool {
        self.undo.iter().any(|e| Self::scope_names(doc, e).is_ok_and(|c| in_scope(&c)))
    }

    /// [`Self::can_undo_in`] for the edits after the one that produced `mark` (all of them when it is gone or None).
    pub fn can_undo_in_since(&self, doc: &Document, in_scope: &dyn Fn(&[String]) -> bool, mark: Option<MicroversionId>) -> bool {
        let from = self.undo.iter().rposition(|e| Some(e.after) == mark).map_or(0, |i| i + 1);
        self.undo[from..].iter().any(|e| Self::scope_names(doc, e).is_ok_and(|c| in_scope(&c)))
    }

    pub fn can_redo_in(&self, doc: &Document, in_scope: &dyn Fn(&[String]) -> bool) -> bool {
        self.redo.iter().any(|e| Self::scope_names(doc, e).is_ok_and(|c| in_scope(&c)))
    }

    /// Onshape-style per-tab undo: reverts the newest edit `in_scope`
    /// (given the names it changed) by restoring just the names it changed
    /// (names a newer edit changed again are kept), as a new microversion
    /// "Undo <description>". Edits of other tabs are left as they are.
    pub fn undo_in(&mut self, doc: &mut Document, in_scope: &dyn Fn(&[String]) -> bool) -> Result<Option<MicroversionId>> {
        self.undo_in_keeping(doc, in_scope, &|_, v| v)
    }

    /// [`Self::undo_in`], with each restored blob passed through `keep`
    /// (name, restored value) first, so parts of the current state an edit
    /// can't take back (tab names, the tab bar) stay as they are.
    pub fn undo_in_keeping(&mut self, doc: &mut Document, in_scope: &dyn Fn(&[String]) -> bool, keep: &KeepBlob<'_>) -> Result<Option<MicroversionId>> {
        self.undo_in_merging(doc, in_scope, keep, &|_, _, _, theirs| theirs.map(<[u8]>::to_vec))
    }

    /// A merge made `head` (live: the merge isn't an undo step, and Undo then takes back the edit before it, the
    /// merge's changes kept): the edits so far are undone three-way from now on; nothing to redo.
    pub fn passed_merge(&mut self, head: MicroversionId) {
        for e in &mut self.undo {
            e.merged_since = true;
        }
        self.redo.clear();
        self.expected_head = Some(head);
    }

    /// [`Self::undo_in_keeping`], an edit a merge came after undone with `three` (base: what the edit produced,
    /// ours: the head, theirs: what was before it).
    pub fn undo_in_merging(&mut self, doc: &mut Document, in_scope: &dyn Fn(&[String]) -> bool, keep: &KeepBlob<'_>, three: &ThreeWay<'_>) -> Result<Option<MicroversionId>> {
        self.check_fresh(doc)?;
        let mut found = None;
        for i in (0..self.undo.len()).rev() {
            if in_scope(&Self::scope_names(doc, &self.undo[i])?) {
                found = Some((i, Self::changed_names(doc, &self.undo[i])?));
                break;
            }
        }
        let Some((i, names)) = found else { return Ok(None) };
        let mut newer: std::collections::HashSet<String> = std::collections::HashSet::new();
        for e in &self.undo[i + 1..] {
            newer.extend(Self::changed_names(doc, e)?);
        }
        let mut e = self.undo.remove(i);
        e.changed = Some(names.clone());
        let head = doc.head(self.branch)?;
        let mut changes: Vec<(String, Option<Vec<u8>>)> = Vec::new();
        for n in names.into_iter().filter(|n| !newer.contains(n)) {
            let before = doc.read(e.before, &n)?;
            let v = if e.merged_since { three(&n, doc.read(e.after, &n)?.as_deref(), doc.read(head, &n)?.as_deref(), before.as_deref()) } else { before };
            changes.push((n.clone(), keep(&n, v)));
        }
        let mv = doc.commit(self.branch, &changes, &format!("Undo {}", e.description))?;
        self.expected_head = Some(mv);
        self.redo.push(e);
        Ok(Some(mv))
    }

    /// Re-applies the newest undone edit `in_scope` (names it changed set
    /// back to what the edit produced).
    pub fn redo_in(&mut self, doc: &mut Document, in_scope: &dyn Fn(&[String]) -> bool) -> Result<Option<MicroversionId>> {
        self.redo_in_keeping(doc, in_scope, &|_, v| v)
    }

    /// [`Self::redo_in`] with `keep` as in [`Self::undo_in_keeping`].
    pub fn redo_in_keeping(&mut self, doc: &mut Document, in_scope: &dyn Fn(&[String]) -> bool, keep: &KeepBlob<'_>) -> Result<Option<MicroversionId>> {
        self.redo_in_merging(doc, in_scope, keep, &|_, _, _, theirs| theirs.map(<[u8]>::to_vec), &|_, _, _, theirs| theirs.map(<[u8]>::to_vec))
    }

    /// [`Self::redo_in_keeping`], an edit a merge came after redone with `three` (base: what was before it, ours:
    /// the head, theirs: what the edit produced).
    pub fn redo_in_merging(&mut self, doc: &mut Document, in_scope: &dyn Fn(&[String]) -> bool, keep: &KeepBlob<'_>, three: &ThreeWay<'_>, late: &ThreeWay<'_>) -> Result<Option<MicroversionId>> {
        self.check_fresh(doc)?;
        let mut found = None;
        for i in (0..self.redo.len()).rev() {
            if in_scope(&Self::scope_names(doc, &self.redo[i])?) {
                found = Some((i, Self::changed_names(doc, &self.redo[i])?));
                break;
            }
        }
        let Some((i, names)) = found else { return Ok(None) };
        let e = self.redo.remove(i);
        let head = doc.head(self.branch)?;
        let mut changes: Vec<(String, Option<Vec<u8>>)> = Vec::new();
        for n in names {
            let after = doc.read(e.after, &n)?;
            let v = if e.merged_since || e.late_since {
                let merge = if e.merged_since { three } else { late };
                merge(&n, doc.read(e.before, &n)?.as_deref(), doc.read(head, &n)?.as_deref(), after.as_deref())
            } else {
                after
            };
            changes.push((n.clone(), keep(&n, v)));
        }
        let mv = doc.commit(self.branch, &changes, &format!("Redo {}", e.description))?;
        self.expected_head = Some(mv);
        self.undo.push(if e.late_since { Entry { before: head, after: mv, late_since: false, ..e } } else { e });
        Ok(Some(mv))
    }

    /// Commits through [`Document::commit`] and records the edit. A commit
    /// that changes nothing is not recorded.
    pub fn commit<N: AsRef<str>, B: AsRef<[u8]>>(
        &mut self,
        doc: &mut Document,
        changes: &[(N, Option<B>)],
        description: &str,
    ) -> Result<MicroversionId> {
        let before = doc.head(self.branch)?;
        let after = doc.commit(self.branch, changes, description)?;
        // A commit that changed nothing makes no microversion and no undo
        // step; the previous step (whose `after` is that same head) keeps
        // its names (qa UNDO-NOOP-SHIFT: they were overwritten with the
        // empty diff, and undo then skipped the edit).
        if before == after {
            return Ok(after);
        }
        let changed = doc.diff(before, after)?.into_iter().map(|c| c.name).collect();
        self.push(Entry { before, after, description: description.to_string(), changed: Some(changed), origin: None, merged_since: false, late_since: false });
        Ok(after)
    }

    /// [`Self::commit`], recorded as a step even when it changes nothing (live: Hide mates on a mate already hidden is
    /// an undo step that undoes to the same look).
    pub fn commit_step<N: AsRef<str>, B: AsRef<[u8]>>(&mut self, doc: &mut Document, changes: &[(N, Option<B>)], description: &str) -> Result<MicroversionId> {
        let before = doc.head(self.branch)?;
        let after = self.commit(doc, changes, description)?;
        if before != after {
            return Ok(after);
        }
        let changed = changes.iter().map(|(n, _)| n.as_ref().to_string()).collect();
        self.push(Entry { before, after, description: description.to_string(), changed: Some(changed), origin: None, merged_since: false, late_since: false });
        Ok(after)
    }

    /// [`Self::commit`] of a change that belongs to the edit that produced `step` but came in after it was stored: undone
    /// and redone with it while it's the newest, a step of its own otherwise. What can be redone stays redoable.
    pub fn commit_late<N: AsRef<str>, B: AsRef<[u8]>>(&mut self, doc: &mut Document, changes: &[(N, Option<B>)], description: &str, step: Option<MicroversionId>) -> Result<MicroversionId> {
        let before = doc.head(self.branch)?;
        let after = doc.commit(self.branch, changes, description)?;
        if before == after {
            return Ok(after);
        }
        doc.set_meta(&late_key(after), Some(step.map(|s| s.to_string()).unwrap_or_default().as_bytes()))?;
        if self.record_late(doc, before, after, description, step)? && step == Some(before) {
            doc.join_in_history(after, before)?;
        }
        Ok(after)
    }

    /// Whether the change joined its edit's step.
    fn record_late(&mut self, doc: &Document, before: MicroversionId, after: MicroversionId, description: &str, step: Option<MicroversionId>) -> Result<bool> {
        let mut changed: Vec<String> = doc.diff(before, after)?.into_iter().map(|c| c.name).collect();
        let redo = if self.expected_head.is_none_or(|h| h == before) { std::mem::take(&mut self.redo) } else { Vec::new() };
        let joins = step.is_some() && self.expected_head == Some(before) && self.undo_top() == step;
        if joins && let Some(first) = self.undo.pop() {
            for n in Self::changed_names(doc, &first)? {
                if !changed.contains(&n) {
                    changed.push(n);
                }
            }
            self.undo.push(Entry { after, changed: Some(changed), ..first });
            self.expected_head = Some(after);
        } else {
            self.push(Entry { before, after, description: description.to_string(), changed: Some(changed), origin: None, merged_since: false, late_since: false });
        }
        self.redo = redo.into_iter().map(|e| Entry { late_since: true, ..e }).collect();
        Ok(joins)
    }

    /// The edit that produced `step` is still done (not undone since).
    pub fn holds(&self, step: MicroversionId) -> bool {
        self.undo.iter().any(|e| e.after == step)
    }

    /// The edit that produced `step` is undone, and Redo still brings it back.
    pub fn holds_undone(&self, step: MicroversionId) -> bool {
        self.redo.iter().any(|e| e.after == step)
    }

    /// Records an edit performed by other means (e.g. a restore or merge
    /// into this branch) so it can be undone. `before` is the branch head
    /// before the edit and `after` the head it produced. If `before` is not
    /// the head the stack last saw, older entries are discarded.
    pub fn record(&mut self, before: MicroversionId, after: MicroversionId, description: &str) {
        if before == after {
            return;
        }
        self.push(Entry {
            before,
            after,
            description: description.to_string(),
            changed: None,
            origin: None,
            merged_since: false,
            late_since: false,
        });
    }

    fn push(&mut self, e: Entry) {
        if self.expected_head.is_some_and(|h| h != e.before) {
            self.undo.clear();
            self.redo.clear();
        }
        self.redo.retain(|r| Self::apart(r, &e));
        let after = e.after;
        self.undo.push(e);
        if self.undo.len() > self.limit {
            let excess = self.undo.len() - self.limit;
            self.undo.drain(..excess);
        }
        self.expected_head = Some(after);
    }

    /// Whether a redo entry stays after the edit `e`: each tab keeps its own redo list, so an edit only of other tabs
    /// leaves it (live2 hm1218-vars-a s118: a Variable Studio's Redo stays on after Sketch 1 is edited in a Part Studio).
    /// (Only an edit undone in its tab: [`Self::undo`] restores whole states.)
    fn apart(r: &Entry, e: &Entry) -> bool {
        let names = |x: &Entry| x.changed.as_ref().map(|c| c.iter().chain(&x.origin).cloned().collect::<Vec<String>>());
        let (Some(a), Some(b)) = (names(r), names(e)) else { return false };
        let tabs_only = |n: &[String]| !n.is_empty() && n.iter().all(|n| n.starts_with("tab/"));
        tabs_only(&a) && tabs_only(&b) && !a.iter().any(|n| b.contains(n))
    }

    fn check_fresh(&mut self, doc: &Document) -> Result<()> {
        let head = doc.head(self.branch)?;
        if self.expected_head.is_some_and(|h| h != head) {
            self.clear();
            return Err(StoreError::UndoStale);
        }
        Ok(())
    }

    /// Reverts the newest edit by committing its `before` state. Returns the
    /// new microversion, or `None` if there is nothing to undo.
    pub fn undo(&mut self, doc: &mut Document) -> Result<Option<MicroversionId>> {
        if self.undo.is_empty() {
            return Ok(None);
        }
        self.check_fresh(doc)?;
        let mut e = self.undo.pop().expect("non-empty");
        // A whole state undone: its redo goes with the next edit of any tab.
        e.changed = None;
        let mv = doc.restore_with_description(
            self.branch,
            e.before,
            &format!("Undo {}", e.description),
        )?;
        self.expected_head = Some(mv);
        self.redo.push(e);
        Ok(Some(mv))
    }

    /// Re-applies the newest undone edit. Returns the new microversion, or
    /// `None` if there is nothing to redo.
    pub fn redo(&mut self, doc: &mut Document) -> Result<Option<MicroversionId>> {
        if self.redo.is_empty() {
            return Ok(None);
        }
        self.check_fresh(doc)?;
        let e = self.redo.pop().expect("non-empty");
        let mv =
            doc.restore_with_description(self.branch, e.after, &format!("Redo {}", e.description))?;
        self.expected_head = Some(mv);
        self.undo.push(e);
        Ok(Some(mv))
    }
}
