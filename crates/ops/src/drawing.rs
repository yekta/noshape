//! Headless drawings: a Drawing tab's sheet built the way the Drawing
//! editor builds it (view sources regenerated, view geometry computed
//! exactly, the sheet assembled), so the shared drawing tools
//! (`noshape_scene::drawing_tools`) can pick, preview and place on it, and
//! the edit commits as the editor's does.

use crate::carried_parts;
use crate::session::Session;
use noshape_model::assembly::eval::AssemblyEvaluator;
use noshape_model::custom::shape_hash::ShapeHashes;
use noshape_model::document::{Document, TabContent, TabId};
use noshape_model::drawing::build::{self, BuiltSheet, SheetInfo, assemble_sheet};
use noshape_model::drawing::create::DrawingSource;
use noshape_model::drawing::occurrences::{self, NumberedView};
use noshape_model::drawing::templates::DrawingTemplate;
use noshape_model::drawing::views::{self, SourceKey, Sources, ViewCache, ViewGeometry};
use noshape_model::drawing::tb_lang::TitleLanguage;
use noshape_model::drawing::{AnnotationKind, AsmPosition, DimUnits, Drawing, Projection, SheetFormat, SheetSize, Simplification, TitleBlockStyle, ViewId, ZoneStart};
use noshape_model::reference::BodyId;
use noshape_model::regen::Regenerator;
use noshape_scene::drawing_tools::{Sel, SheetPick, Tool};
use std::collections::HashMap;
use std::sync::Arc;

/// An image's context menu (the drawing's images, live "dl (10-22)").
pub const MOVE_IMAGE_TO_SHEET: &str = "Move image to sheet";
pub const IMAGE_BORDERS: &str = "Image borders";

/// The image menu's Show / Hide image borders (every image of the drawing).
pub fn image_borders_label(on: bool) -> &'static str {
    if on { "Hide image borders" } else { "Show image borders" }
}

/// Move to sheet › `to`: image `id` of sheet `from` goes to sheet `to` at
/// the same place, numbered after that sheet's images. Its new id.
pub fn move_image_to_sheet(d: &mut Drawing, from: usize, id: u64, to: usize) -> Option<u64> {
    if from == to || to >= d.sheets.len() {
        return None;
    }
    let k = d.sheets.get(from)?.images.iter().position(|x| x.id == id)?;
    let mut im = d.sheets[from].images.remove(k);
    im.id = d.sheets[to].images.iter().map(|x| x.id).max().unwrap_or(0) + 1;
    let new = im.id;
    d.sheets[to].images.push(im);
    Some(new)
}

/// Store meta key of the document's release log (the app's release dialog).
pub const RELEASES_META_KEY: &str = "releases";

/// The pixels per sheet millimeter the API's clicks are made at: snap
/// radii (8 px) are then 0.4 mm, picking (5 px) 0.25 mm.
pub const API_ZOOM: f64 = 20.0;

/// A Drawing tab's sheet, built.
pub struct SheetModel {
    pub tab: TabId,
    pub drawing: Drawing,
    pub sheet: usize,
    pub sources: Sources,
    pub geoms: HashMap<ViewId, Arc<ViewGeometry>>,
    pub built: Option<Arc<BuiltSheet>>,
    pub info: SheetInfo,
    /// A view's source changed since the views were made: they keep that
    /// geometry until Update (the yellow Update button; qa5 D17).
    pub out_of_date: bool,
}

/// Where copied views come from: (document, workspace), for
/// [`noshape_model::drawing::clipboard::ViewClipboard::refusal`].
pub fn clip_origin(session: &Session) -> (String, String) {
    let path = std::fs::canonicalize(&session.path).unwrap_or_else(|_| session.path.clone());
    (path.display().to_string(), session.branch.to_string())
}

/// The document states the drawing's views were last made from, when a
/// source changed since (the views keep their geometry until Update): each
/// document and its changed sources; none: up to date. Pinned sources never
/// go out of date.
pub fn old_state(session: &Session, drawing: &Drawing) -> Vec<(Document, Vec<SourceKey>)> {
    earlier_states(session, drawing).into_iter().filter(|e| !e.changed.is_empty()).map(|e| (Document::clone(&e.doc), e.changed)).collect()
}

/// The same for sources that are as they were but for the numbers of their parts ([`carried_parts`]): the views show them
/// as made then, which is not out of date.
pub fn renumbered(session: &Session, drawing: &Drawing) -> Vec<(Document, Vec<SourceKey>)> {
    earlier_states(session, drawing).into_iter().filter(|e| !e.renumbered.is_empty()).map(|e| (Document::clone(&e.doc), e.renumbered)).collect()
}

/// [`renumbered`]'s sources, each with the document state it is made from.
pub fn states_of_renumbered(drawing: &Drawing, renumbered: &[(Document, Vec<SourceKey>)]) -> Vec<(SourceKey, String)> {
    views::source_states(drawing).into_iter().filter(|(k, _)| renumbered.iter().any(|(_, keys)| keys.contains(k))).filter_map(|(k, at)| Some((k, at?))).collect()
}

/// A document state a drawing's views were made from, and which of its sources are others now.
#[derive(Clone)]
struct Earlier {
    doc: Arc<Document>,
    changed: Vec<SourceKey>,
    renumbered: Vec<SourceKey>,
}

fn earlier_states(session: &Session, drawing: &Drawing) -> Vec<Earlier> {
    let mut states: Vec<(String, Vec<SourceKey>)> = Vec::new();
    for (key, at) in views::source_states(drawing) {
        let Some(at) = at else { continue };
        match states.iter_mut().find(|(s, _)| *s == at) {
            Some((_, keys)) => keys.push(key),
            None => states.push((at, vec![key])),
        }
    }
    states.into_iter().filter_map(|(at, keys)| changed_since(session, &at, keys)).collect()
}

/// The document at state `at` and which of `referenced` changed since.
fn changed_since(session: &Session, at: &str, referenced: Vec<SourceKey>) -> Option<Earlier> {
    let mv: noshape_store::MicroversionId = at.parse().ok()?;
    let head = session.head().ok()?;
    if head == mv {
        return None;
    }
    // Stored states never change: each pair is compared once (an agent op asks on every build and commit; reading
    // both states of a 1000-part document takes 60 ms).
    let memo = (mv, head, referenced.clone());
    if let Some(known) = OLD_STATES.lock().get(&memo) {
        return known.clone();
    }
    // Both states as stored, so a document never written back from memory
    // (a new or imported one) compares like with like.
    let old = Document::from_blobs(&session.store.read_all(mv).ok()?).ok()?;
    let current = Document::from_blobs(&session.store.read_all(head).ok()?).ok()?;
    let (changed, same): (Vec<SourceKey>, Vec<SourceKey>) = {
        let (mut then, mut now) = (ShapeHashes::new(&old), ShapeHashes::new(&current));
        referenced.into_iter().partition(|k| views::shape_hash_in(&mut then, &old, k).is_some_and(|h| views::shape_hash_in(&mut now, &current, k) != Some(h)))
    };
    let noted = carried_parts::any_noted(&current);
    let renumbered: Vec<SourceKey> = same.into_iter().filter(|k| noted && carried_parts::is_configured(&old, k) && carried_parts::can_differ(&old, &current, k)).collect();
    let found = (!changed.is_empty() || !renumbered.is_empty()).then(|| Earlier { doc: Arc::new(old), changed, renumbered });
    let mut known = OLD_STATES.lock();
    if known.len() > 16 {
        known.clear();
    }
    known.insert(memo, found.clone());
    found
}

/// [`earlier_states`]' answers by (the drawing's state, the document's head, the sources it shows).
type OldStates = HashMap<(noshape_store::MicroversionId, noshape_store::MicroversionId, Vec<SourceKey>), Option<Earlier>>;
static OLD_STATES: std::sync::LazyLock<parking_lot::Mutex<OldStates>> = std::sync::LazyLock::new(Default::default);

/// Before an edit of `before` is committed as `drawing`: up-to-date views were made from the current document state (an
/// out-of-date drawing keeps its `sources_at`). A view the edit adds shows the current state: a source it brings in may
/// have changed since the drawing was last stamped, and has its own state while other views are out of date. Views that
/// show another source or state now get their parts' ids there.
pub fn stamp_edit(session: &Session, before: Option<&Drawing>, drawing: &mut Drawing) {
    if let Some(b) = before {
        name_parts_of_edit(session, b, drawing);
    }
    stamp_sources(session, before, drawing);
    carry_moved(session, drawing);
}

fn stamp_sources(session: &Session, before: Option<&Drawing>, drawing: &mut Drawing) {
    let head = session.head().ok().map(|m| m.to_string());
    if let Some(b) = before.filter(|b| old_state(session, b).is_empty()) {
        return occurrences::made_from(drawing, head, &states_of_renumbered(b, &renumbered(session, b)));
    }
    if let (Some(before), Some(at)) = (before, &head) {
        views::note_added_sources(before, drawing, at);
    }
    if old_state(session, drawing).is_empty() {
        let behind = states_of_renumbered(drawing, &renumbered(session, drawing));
        occurrences::made_from(drawing, head, &behind);
    }
}

/// Carrying over the part ids of views that show another source or state than they count in.
pub struct Carry {
    /// Views of one source, gone to one other.
    pub view: NumberedView,
    counted: Document,
    /// The document they show now.
    now: Document,
    numbered: bool,
}

impl Carry {
    /// For the views of `drawing` that need it, unless the state they count in is gone.
    pub fn all(session: &Session, drawing: &mut Drawing) -> Vec<Self> {
        let mut views: Vec<NumberedView> = Vec::new();
        for n in occurrences::numbered_views(drawing).into_iter().filter(|n| n.moved_on) {
            if !views.iter().any(|v| v.goes_with(&n)) {
                views.push(n);
            }
        }
        views.into_iter().filter_map(|n| Self::of(session, drawing, n)).collect()
    }

    /// `names`: this one's.
    pub fn apply(&self, drawing: &mut Drawing, names: &(Option<views::SourceModel>, HashMap<BodyId, BodyId>)) {
        for v in occurrences::numbered_views(drawing).into_iter().filter(|v| v.moved_on && v.goes_with(&self.view)) {
            occurrences::carry_parts(drawing, &v, names.0.as_ref(), &names.1);
        }
    }

    fn of(session: &Session, drawing: &mut Drawing, view: NumberedView) -> Option<Self> {
        let at = |at: &str| Document::from_blobs(&session.store.read_all(at.parse().ok()?).ok()?).ok();
        let counted = match (&view.source.version, &view.at) {
            (Some(v), _) => document_of_version(session, v)?,
            (None, Some(a)) => at(a)?,
            (None, None) => session.doc.clone(),
        };
        let head = session.head().ok().map(|m| m.to_string());
        let shown = view.shown.as_ref();
        let state = views::source_states(drawing).into_iter().find(|(k, _)| Some(k) == shown).and_then(|(_, at)| at).filter(|a| Some(a) != head.as_ref());
        let now = match (shown.and_then(|k| k.version.as_deref()), state) {
            (Some(v), _) => document_of_version(session, v),
            (None, Some(a)) => at(&a),
            (None, None) => None,
        };
        let numbered = occurrences::numbered_views(drawing).iter().filter(|v| v.goes_with(&view)).any(|v| occurrences::is_numbered(drawing, v));
        Some(Self { now: now.unwrap_or_else(|| session.doc.clone()), view, counted, numbered })
    }

    /// For [`Self::apply`].
    pub fn names(&self, regen: &mut Regenerator, assemblies: &mut AssemblyEvaluator, by: &crate::part_numbers::Reading) -> (Option<views::SourceModel>, HashMap<BodyId, BodyId>) {
        let model = if self.numbered { views::regenerate_source(&self.counted, &self.view.source, regen, assemblies) } else { None };
        (model, carried_parts::moves(&self.counted, &self.now, &self.view.source, by))
    }
}

/// The parts an older drawing knows by their place in the assembly get their own ids, and those of a view that has gone
/// to another source or state the ones they have there. `shown`: the sources its views show.
pub fn name_parts(session: &Session, drawing: &mut Drawing, shown: &Sources) {
    occurrences::name_shown(drawing, shown);
    carry_moved(session, drawing);
}

fn carry_moved(session: &Session, drawing: &mut Drawing) {
    for c in Carry::all(session, drawing) {
        c.apply(drawing, &c.names(&mut Regenerator::new(), &mut crate::derived::assembly_evaluator(Default::default()), &session.reading));
    }
}

/// [`name_parts`] of `drawing`, an edit of `before` about to be committed: the views that show what they did.
fn name_parts_of_edit(session: &Session, before: &Drawing, drawing: &mut Drawing) {
    let held = hold_callouts(session, before, drawing);
    let before = held.as_ref().unwrap_or(before);
    let noted = carried_parts::any_noted(&session.doc);
    if occurrences::part_views(drawing, noted).is_empty() {
        return;
    }
    occurrences::keep_numbered(before, drawing, session.head().ok().map(|m| m.to_string()).as_deref(), noted);
    if occurrences::numbered_views(drawing).iter().any(|n| !n.moved_on) {
        occurrences::name_shown(drawing, &shown_sources(session, before).0);
    }
}

/// Callouts that don't know their part get the one they show in `before`, in `drawing` and in the copy of `before` returned.
fn hold_callouts(session: &Session, before: &Drawing, drawing: &mut Drawing) -> Option<Drawing> {
    let sheets = build::sheets_seeking_parts(before);
    if sheets.is_empty() {
        return None;
    }
    let sources = shown_sources(session, before).0;
    let mut held = before.clone();
    occurrences::name_shown(&mut held, &sources);
    let cache = view_cache();
    for si in sheets {
        let views = views::compute_sheet_views(&held, &held.sheets[si], &sources, &cache, true);
        build::hold_callouts(&mut held, si, &views, &sources);
        let uid = before.sheets[si].uid;
        let Some(sheet) = drawing.sheets.iter().position(|s| uid != 0 && s.uid == uid).or((uid == 0).then_some(si)).and_then(|i| drawing.sheets.get_mut(i)) else { continue };
        for (was, now) in before.sheets[si].annotations.iter().zip(&held.sheets[si].annotations) {
            let Some(AnnotationKind::Balloon { callout, .. }) = sheet.annotations.iter_mut().find(|a| a.id == was.id && a.kind == was.kind).map(|a| &mut a.kind) else { continue };
            if let AnnotationKind::Balloon { callout: c, .. } = &now.kind {
                (callout.part, callout.partless) = (c.part.clone(), c.partless);
            }
        }
    }
    Some(held)
}

/// The document a pinned view shows: this one at a version, or another document's version (Insert view › Other
/// documents: an `ext:` key).
pub fn document_of_version(session: &Session, id: &str) -> Option<Document> {
    match crate::derived::ExternalRef::parse(id) {
        Some(r) => crate::derived::external_snapshot(&r.path, r.microversion).ok().map(|d| (*d).clone()),
        None => session.document_at_version(id).ok().flatten(),
    }
}

impl SheetModel {
    /// Build sheet `sheet` of drawing `drawing` (the tab's, or an edited
    /// copy) in `doc`: its sources (plus `extra`, e.g. what Insert view
    /// places), exact view geometry and the assembled sheet.
    pub fn build(od: &mut crate::OpenDoc, tab: TabId, mut drawing: Drawing, sheet: usize, extra: &[SourceKey]) -> Self {
        od.prime_drawing_sources(&drawing);
        // What Insert view places too: from its tab's regeneration (impeller's Front view regenerated the whole
        // studio afresh, 9.7 s for 0.15 s).
        od.prime_sources(extra.iter().cloned());
        let session = &od.session;
        let doc = &session.doc;
        let (mut sources, out_of_date) = shown_sources(session, &drawing);
        name_parts(session, &mut drawing, &sources);
        let mut assemblies = crate::derived::assembly_evaluator(Default::default());
        let missing: Vec<&SourceKey> = extra.iter().filter(|k| !sources.contains_key(*k)).collect();
        for k in missing {
            if let Some(src) = views::regenerate_source(doc, k, &mut Regenerator::new(), &mut assemblies) {
                sources.insert(k.clone(), src);
            }
        }
        let sheet = sheet.min(drawing.sheets.len().saturating_sub(1));
        let cache = view_cache();
        let mut geoms = HashMap::new();
        if let Some(s) = drawing.sheets.get(sheet) {
            let s = views::resolved_sheet(&drawing, s, &sources);
            views::compute_sheet_views(&drawing, &s, &sources, &cache, true);
            for v in &s.views {
                if let Some(g) = views::view_key(&drawing, &s, v.id, &sources, true).and_then(|k| cache.get(k)) {
                    geoms.insert(v.id, g);
                }
            }
        }
        let mut info = sheet_info(session, tab);
        // Custom tables (the editor evaluates them in the background).
        let fs_at = |v: &str| crate::derived::ExternalRef::parse(v).and_then(|e| crate::derived::external_snapshot(&e.path, e.microversion).ok()).map(|d| (*d).clone());
        info.custom_tables = noshape_model::drawing::tables::evaluate_custom_tables(doc, &drawing, &sources, &fs_at);
        let built = (!drawing.sheets.is_empty()).then(|| Arc::new(assemble_sheet(&drawing, sheet, &geoms, &sources, &info)));
        SheetModel { tab, drawing, sheet, sources, geoms, built, info, out_of_date }
    }

    /// The shared tools' view of this sheet with `tool` active and the
    /// pointer at `cursor` (sheet mm), hovering what lies there.
    pub fn pick<'a>(&'a self, tool: &'a Tool, selection: &'a [Sel], cursor: [f64; 2]) -> SheetPick<'a> {
        self.pick_snapping(tool, selection, cursor, false)
    }

    /// [`Self::pick`] with Shift+Q's midpoint and quadrant snaps on or off.
    pub fn pick_snapping<'a>(&'a self, tool: &'a Tool, selection: &'a [Sel], cursor: [f64; 2], mid_quad: bool) -> SheetPick<'a> {
        let mut pk = SheetPick {
            drawing: &self.drawing,
            display: &self.drawing,
            sheet: self.sheet,
            built: self.built.as_deref(),
            geoms: &self.geoms,
            tool,
            hover: None,
            cursor,
            zoom: API_ZOOM,
            snap_mid_quad: mid_quad,
            selection,
            sources: &self.sources,
        };
        pk.hover = pk.hover_at();
        pk
    }
}

/// Drawing sources and view geometry kept between calls, keyed by content
/// hashes (`source_hash`, `view_key` include them), so an edit makes new
/// entries and nothing stale is reused: a drawing op no longer regenerates
/// the source Part Studios and projects every view on each call.
static SOURCES: std::sync::LazyLock<parking_lot::Mutex<HashMap<(SourceKey, u64), views::SourceModel>>> = std::sync::LazyLock::new(Default::default);
static VIEWS: std::sync::LazyLock<parking_lot::Mutex<(usize, Arc<ViewCache>)>> = std::sync::LazyLock::new(|| parking_lot::Mutex::new((0, Arc::new(ViewCache::new()))));

/// Empty the drawing sources, view geometry and out-of-date answers kept between calls (a cold start's timing: dx_perf).
pub fn drop_cached_views() {
    SOURCES.lock().clear();
    OLD_STATES.lock().clear();
    *VIEWS.lock() = (0, Arc::new(ViewCache::new()));
    views::forget_recent_sources();
}

/// The shared view cache (started afresh every 200 uses, to bound it).
pub(crate) fn view_cache() -> Arc<ViewCache> {
    let mut v = VIEWS.lock();
    v.0 += 1;
    if v.0 > 200 {
        *v = (0, Arc::new(ViewCache::new()));
    }
    v.1.clone()
}

/// The sources as the drawing's views show them (those not updated since a change as they were made), and whether it is
/// out of date.
pub(crate) fn shown_sources(session: &Session, drawing: &Drawing) -> (Sources, bool) {
    let mut sources = cached_sources(&session.doc, drawing, &|id: &str| document_of_version(session, id));
    let old = earlier_states(session, drawing);
    let out_of_date = old.iter().any(|e| !e.changed.is_empty());
    let mut assemblies = crate::derived::assembly_evaluator(Default::default());
    for e in &old {
        for k in e.changed.iter().chain(&e.renumbered) {
            if let Some(src) = views::regenerate_source(&e.doc, k, &mut Regenerator::new(), &mut assemblies) {
                sources.insert(k.clone(), src);
            }
        }
    }
    (sources, out_of_date)
}

/// [`views::regenerate_sources_with`], reusing the sources whose content
/// hash is unchanged.
fn cached_sources(doc: &Document, drawing: &Drawing, versions: &dyn Fn(&str) -> Option<Document>) -> Sources {
    let mut out = Sources::new();
    // Derived parts and custom features find their sources.
    let mut assemblies = crate::derived::assembly_evaluator(Default::default());
    let mut cache = SOURCES.lock();
    if cache.len() > 64 {
        cache.clear();
    }
    let mut shapes = ShapeHashes::new(doc);
    for key in views::referenced_sources(drawing) {
        let at = key.version.as_deref().map(versions);
        let d = match &at {
            Some(Some(d)) => d,
            Some(None) => continue,
            None => doc,
        };
        let hash = if at.is_none() { views::source_hash_in(&mut shapes, d, &key) } else { views::source_hash(d, &key) };
        if let Some(src) = hash.and_then(|h| cache.get(&(key.clone(), h))) {
            out.insert(key, src.clone());
            continue;
        }
        if let Some(src) = views::regenerate_source(d, &key, &mut Regenerator::new(), &mut assemblies) {
            if let Some(h) = hash {
                cache.insert((key.clone(), h), src.clone());
            }
            out.insert(key, src);
        }
    }
    out
}

/// The title block's document facts (as the editor's `update_info`).
pub fn sheet_info(session: &Session, tab: TabId) -> SheetInfo {
    let log: noshape_model::release::ReleaseLog = session.store.get_meta(RELEASES_META_KEY).ok().flatten().map(|b| noshape_model::release::ReleaseLog::from_json(&b)).unwrap_or_default();
    SheetInfo {
        doc_name: session.name(),
        user_name: noshape_store::local_user_name(),
        drawing_name: session.doc.tab(tab).map(|t| t.name.clone()).unwrap_or_default(),
        revisions: noshape_model::drawing::tables::revision_rows(&log, tab),
        custom_tables: Default::default(),
        held_callout: None,
    }
}

/// What every drawing edit does before it is committed (the editor's
/// `commit`): the sheet shown goes with the change, sketch dimensions stay
/// on their geometry, views linked across sheets follow.
pub fn finish_edit(d: &mut Drawing, sheet: usize) {
    d.active_sheet = sheet;
    if let Some(s) = d.sheets.get_mut(sheet) {
        s.sync_sketch_dimensions();
    }
    d.sync_links();
}

/// The drawing of a tab.
pub fn drawing_of(doc: &Document, tab: TabId) -> Option<&Drawing> {
    match doc.tab(tab).map(|t| &t.content) {
        Some(TabContent::Drawing(d)) => Some(d),
        _ => None,
    }
}

/// A new drawing as Create Drawing makes it: the template's sheet, and
/// with `suggested` the source's suggested views (scaled to its bounds,
/// sketch sources facing the sketch plane) and its MBD datums.
pub fn new_drawing(doc: &Document, template: &DrawingTemplate, source: Option<&DrawingSource>, suggested: bool) -> Drawing {
    let bounds = if suggested { source.and_then(|s| noshape_model::drawing::create::source_bounds_with(doc, s, &mut crate::derived::assembly_evaluator(Default::default()))) } else { None };
    let frame = source.and_then(|s| noshape_model::drawing::create::source_frame(doc, s));
    let mut d = noshape_model::drawing::create::create_drawing(template, source, bounds, suggested, frame);
    noshape_model::drawing::create::assembly_drawing_defaults(doc, &mut d);
    // DRAWN: who created it, saved with the drawing.
    d.drawn_by = Some(noshape_store::local_user_name()).filter(|n| !n.is_empty());
    // DRAWN's date: the day it was made (UTC).
    d.meta.created = Some(noshape_model::drawing::format::today());
    if suggested {
        noshape_model::drawing::mbd::trim_suggested_views(&mut d, doc);
        noshape_model::drawing::mbd::place_model_datums(&mut d, doc);
    }
    d
}

/// One row of Create Drawing's Existing templates list: Onshape's file
/// name, its document and the sheet setup.
#[derive(Clone, Copy, Debug)]
pub struct TemplateRow {
    pub file: &'static str,
    pub document: &'static str,
    pub standard: &'static str,
    pub template: DrawingTemplate,
}

/// Onshape's standard templates (live's ANSI, ISO and JIS template documents,
/// behaviours "template frames"): ANSI in inches or millimeters, third angle;
/// ISO in millimeters, first angle, decimal comma (live ISO_A3.dwt "R2,5");
/// JIS the ISO block in Japanese, third angle. (file, sheet setup name, size,
/// inches).
const ANSI: [(&str, &str, SheetSize, bool); 10] = [
    ("ANSI_A_INCH.dwt", "ANSI A", SheetSize::AnsiA, true),
    ("ANSI_A_MM.dwt", "ANSI A", SheetSize::AnsiA, false),
    ("ANSI_A_Portrait_INCH.dwt", "ANSI A Portrait", SheetSize::AnsiAPortrait, true),
    ("ANSI_A_Portrait_MM.dwt", "ANSI A Portrait", SheetSize::AnsiAPortrait, false),
    ("ANSI_B_INCH.dwt", "ANSI B", SheetSize::AnsiB, true),
    ("ANSI_B_MM.dwt", "ANSI B", SheetSize::AnsiB, false),
    ("ANSI_C_INCH.dwt", "ANSI C", SheetSize::AnsiC, true),
    ("ANSI_C_MM.dwt", "ANSI C", SheetSize::AnsiC, false),
    ("ANSI_D_INCH.dwt", "ANSI D", SheetSize::AnsiD, true),
    ("ANSI_D_MM.dwt", "ANSI D", SheetSize::AnsiD, false),
];
const ISO: [(&str, &str, SheetSize); 6] = [
    ("ISO_A0.dwt", "ISO A0", SheetSize::A0),
    ("ISO_A1.dwt", "ISO A1", SheetSize::A1),
    ("ISO_A2.dwt", "ISO A2", SheetSize::A2),
    ("ISO_A3.dwt", "ISO A3", SheetSize::A3),
    ("ISO_A4.dwt", "ISO A4", SheetSize::A4),
    ("ISO_A4_Portrait.dwt", "ISO A4 Portrait", SheetSize::A4Portrait),
];
const JIS: [(&str, &str, SheetSize); 6] = [
    ("JIS_A0.dwt", "JIS A0", SheetSize::A0),
    ("JIS_A1.dwt", "JIS A1", SheetSize::A1),
    ("JIS_A2.dwt", "JIS A2", SheetSize::A2),
    ("JIS_A3.dwt", "JIS A3", SheetSize::A3),
    ("JIS_A4.dwt", "JIS A4", SheetSize::A4),
    ("JIS_A4_Portrait.dwt", "JIS A4 Portrait", SheetSize::A4Portrait),
];

pub fn template_rows() -> Vec<TemplateRow> {
    let ansi = ANSI.iter().map(|&(file, name, size, inches)| TemplateRow {
        file,
        document: "Noshape ANSI Drawing Templates",
        standard: "ANSI",
        template: DrawingTemplate::standard(name, size, TitleBlockStyle::Ansi, inches, Projection::ThirdAngle),
    });
    let iso = ISO.iter().map(|&(file, name, size)| TemplateRow {
        file,
        document: "Noshape ISO Drawing Templates",
        standard: "ISO",
        template: DrawingTemplate { decimal_comma: true, ..DrawingTemplate::standard(name, size, TitleBlockStyle::Iso, false, Projection::FirstAngle) },
    });
    let jis = JIS.iter().map(|&(file, name, size)| TemplateRow {
        file,
        document: "Noshape JIS Drawing Templates",
        standard: "JIS",
        template: DrawingTemplate { decimal_comma: true, language: TitleLanguage::Japanese, ..DrawingTemplate::standard(name, size, TitleBlockStyle::Iso, false, Projection::ThirdAngle) },
    });
    ansi.chain(iso).chain(jis).collect()
}

/// Sheet sizes of the Custom template tab per standard.
/// (sheet setup name, size); the size label is the name's last word.
/// Live drawing/800–825: ANSI A (default), A Portrait, B, C, D; ISO and
/// JIS A4 (default), A4 Portrait, A3, A2, A1, A0.
pub fn custom_sizes(standard: &str) -> Vec<(&'static str, SheetSize)> {
    let names: &[&'static str] = match standard {
        "ISO" => &["ISO A4", "ISO A4 Portrait", "ISO A3", "ISO A2", "ISO A1", "ISO A0"],
        "JIS" => &["JIS A4", "JIS A4 Portrait", "JIS A3", "JIS A2", "JIS A1", "JIS A0"],
        _ => &["ANSI A", "ANSI A Portrait", "ANSI B", "ANSI C", "ANSI D"],
    };
    names.iter().copied().zip(SheetSize::standard_list(standard == "ANSI").iter().copied()).collect()
}

/// The Custom template's default zones per size (live: ANSI A and A Portrait
/// 2 x 2, B and C 4 x 4, D 8 x 4; ISO / JIS A4 0 x 0, A3 6 x 4, A2 8 x 6, A1
/// 12 x 8, A0 16 x 12).
pub fn custom_zones(size: SheetSize) -> [u32; 2] {
    match size {
        SheetSize::AnsiD => [8, 4],
        s => s.standard_zones(),
    }
}

/// Custom template › Units (help H:custom_drawing_templates; "Feet and
/// inches" exists only in drawings).
pub const CUSTOM_UNITS: [(DimUnits, &str); 7] = [
    (DimUnits::Millimeter, "Millimeters"),
    (DimUnits::Centimeter, "Centimeter"),
    (DimUnits::Meter, "Meter"),
    (DimUnits::Inch, "Inches"),
    (DimUnits::FeetInches, "Feet and inches"),
    (DimUnits::Foot, "Foot"),
    (DimUnits::Yard, "Yard"),
];


/// Zone counts offered by Horizontal / Vertical zones: even numbers 0–20 (live).
pub const ZONE_COUNTS: [u32; 11] = [0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20];

/// The Custom template tab's choices (live drawing/02).
#[derive(Clone, Copy, Debug)]
pub struct CustomTemplate {
    pub standard: &'static str,
    pub language: usize,
    pub size: usize,
    pub units: DimUnits,
    pub comma: bool,
    pub first_angle: bool,
    pub border: bool,
    pub zones: [u32; 2],
    pub top_left: bool,
    pub title_block: bool,
}

impl Default for CustomTemplate {
    fn default() -> Self {
        Self::new()
    }
}

impl CustomTemplate {
    /// ANSI whatever the document's units (live drawing/800 and drw-create-drawing-custom-template, both from
    /// millimetre documents).
    pub fn new() -> Self {
        Self { standard: "ANSI", language: 2, size: 0, units: DimUnits::Inch, comma: false, first_angle: false, border: true, zones: [2, 2], top_left: false, title_block: true }
    }

    /// Choosing a standard resets the size (A / A4) and its zones, the
    /// units, the decimal separator and the projection (live: ANSI Inches,
    /// Period, Third angle; ISO Millimeters, Comma, First angle; JIS
    /// Millimeters, Comma, Third angle). Border, start zones and title block
    /// stay.
    pub fn set_standard(&mut self, standard: &'static str) {
        self.standard = standard;
        let ansi = standard == "ANSI";
        self.units = if ansi { DimUnits::Inch } else { DimUnits::Millimeter };
        self.comma = !ansi;
        self.first_angle = standard == "ISO";
        self.set_size(0);
    }

    pub fn set_size(&mut self, i: usize) {
        self.size = i;
        if let Some((_, size)) = custom_sizes(self.standard).get(i) {
            self.zones = custom_zones(*size);
        }
    }

    pub fn template(&self) -> Option<DrawingTemplate> {
        let (name, size) = *custom_sizes(self.standard).get(self.size)?;
        let style = if !self.title_block {
            TitleBlockStyle::None
        } else if self.standard == "ANSI" {
            TitleBlockStyle::Ansi
        } else {
            TitleBlockStyle::Iso
        };
        let projection = if self.first_angle { Projection::FirstAngle } else { Projection::ThirdAngle };
        let mut t = DrawingTemplate::standard(name, size, style, self.units.imperial(), projection);
        if !matches!(self.units, DimUnits::Millimeter | DimUnits::Inch) {
            t.units = Some(self.units);
        }
        t.decimal_comma = self.comma;
        t.language = TitleLanguage::ALL.get(self.language).copied().unwrap_or_default();
        let zones = (self.zones != size.standard_zones()).then_some(self.zones);
        t.format = SheetFormat { border: self.border, zones, start: if self.top_left { ZoneStart::TopLeft } else { ZoneStart::BottomRight } };
        Some(t)
    }
}

// ------------------------------------------------------------ Insert view panel

/// The five View simplification choices, with Onshape-like default values.
pub fn simplification_choices(cur: Simplification) -> [Simplification; 5] {
    let keep = |d: Simplification| if std::mem::discriminant(&d) == std::mem::discriminant(&cur) { cur } else { d };
    // Live's order (behaviours 1473, 2063): Auto last.
    [Simplification::None, keep(Simplification::Absolute(0.001)), keep(Simplification::RatioToStudio(0.01)), keep(Simplification::RatioToPart(0.01)), Simplification::Auto]
}

/// The value field text of a simplification ("1 mm", "1 %").
pub fn simplification_text(s: Simplification, mm: bool) -> String {
    let trim = |v: f64| {
        let t = format!("{v:.4}");
        t.trim_end_matches('0').trim_end_matches('.').to_string()
    };
    match s {
        Simplification::Absolute(m) if mm => format!("{} mm", trim(m * 1000.0)),
        Simplification::Absolute(m) => format!("{} in", trim(m / 0.0254)),
        Simplification::RatioToStudio(r) | Simplification::RatioToPart(r) => format!("{} %", trim(r * 100.0)),
        _ => String::new(),
    }
}

/// Parse the value field into `kind` (lengths in the drawing units by default).
pub fn parse_simplification(kind: Simplification, text: &str, mm: bool) -> Option<Simplification> {
    match kind {
        Simplification::Absolute(_) => {
            let prefs = noshape_units::UnitPrefs { length: if mm { noshape_units::LengthUnit::Millimeter } else { noshape_units::LengthUnit::Inch }, ..Default::default() };
            let q = noshape_units::evaluate_as(text.trim(), noshape_units::Dim::LENGTH, &prefs, &noshape_units::EmptyScope).ok()?;
            (q.value > 0.0).then_some(Simplification::Absolute(q.value))
        }
        Simplification::RatioToStudio(_) | Simplification::RatioToPart(_) => {
            let v: f64 = text.trim().trim_end_matches('%').trim().parse().ok()?;
            let r = (v / 100.0).max(0.0);
            Some(if matches!(kind, Simplification::RatioToStudio(_)) { Simplification::RatioToStudio(r) } else { Simplification::RatioToPart(r) })
        }
        other => Some(other),
    }
}

/// An assembly's Explode/Position choices in Onshape's order: Default, the
/// exploded views, then the named positions.
pub fn asm_positions(asm: &noshape_model::assembly::Assembly) -> Vec<(String, AsmPosition)> {
    let mut out = vec![("Default".to_string(), AsmPosition::Default)];
    out.extend(asm.exploded_views.iter().enumerate().map(|(i, e)| (e.name.clone(), AsmPosition::Explode(i))));
    out.extend(asm.named_positions.iter().enumerate().map(|(i, n)| (n.name.clone(), AsmPosition::Position(i))));
    out
}

/// The name shown for an Explode/Position choice.
pub fn asm_position_name(asm: &noshape_model::assembly::Assembly, p: AsmPosition) -> String {
    match p {
        AsmPosition::Default => "Default".into(),
        AsmPosition::Explode(i) => asm.exploded_views.get(i).map(|e| e.name.clone()).unwrap_or_default(),
        AsmPosition::Position(i) => asm.named_positions.get(i).map(|n| n.name.clone()).unwrap_or_default(),
    }
}

/// The named views a source offers in View orientation (Part Studios).
pub fn named_views(doc: &noshape_model::document::Document, source: TabId) -> &[noshape_model::partstudio::NamedView] {
    match doc.tab(source).map(|t| &t.content) {
        Some(TabContent::PartStudio(ps)) => &ps.named_views,
        _ => &[],
    }
}

/// The frame of the source's named view `name`, if it still exists.
pub fn named_view_frame(doc: &noshape_model::document::Document, source: TabId, name: &str) -> Option<[[f64; 3]; 2]> {
    named_views(doc, source).iter().find(|v| v.name == name).map(noshape_model::drawing::views::named_view_frame)
}

/// The section planes of the source's named view `name` (empty: none or
/// deleted).
pub fn named_view_section(doc: &noshape_model::document::Document, source: TabId, name: &str) -> Vec<[f64; 4]> {
    named_views(doc, source).iter().find(|v| v.name == name).map(|v| v.section.clone()).unwrap_or_default()
}

// ------------------------------------------------------------ View properties

/// A typed scale: "1:2", "2/1" or a number.
pub fn parse_scale(s: &str) -> Option<f64> {
    let s = s.trim();
    let v = if let Some((a, b)) = s.split_once([':', '/']) {
        a.trim().parse::<f64>().ok()? / b.trim().parse::<f64>().ok()?
    } else {
        s.parse::<f64>().ok()?
    };
    (v.is_finite() && v > 0.0).then_some(v)
}


/// The View properties dialog's values for one view (live drawing/177).
#[derive(Clone, Debug, PartialEq)]
pub struct ViewPropValues {
    /// Base views: View orientation (a standard one) …
    pub orientation: Option<noshape_model::drawing::ViewOrientation>,
    /// … or a named view of the source.
    pub named: Option<String>,
    /// The view's own scale (None: inherited) and its text as typed
    /// (`sheet::typed_scale`).
    pub scale: Option<f64>,
    pub scale_text: Option<String>,
    /// Inherited from the sheet ("(Sheet)") rather than the parent.
    pub sheet_scale: bool,
    /// Rotation angle, degrees counter-clockwise (None: unchanged).
    pub rotation_deg: Option<f64>,
    pub tangent: noshape_scene::drawing_tools::view_edit::TangentMode,
    pub best_quality: bool,
    pub asm_position: Option<AsmPosition>,
    pub display: Option<noshape_model::drawing::DisplayChoice>,
    pub unaligned: bool,
    pub cut_from_section: bool,
    /// Synchronize breaks from parent (projected views).
    pub sync_breaks: bool,
    pub sketch_appearances: bool,
    pub model_annotations: bool,
    pub simplification: Option<Simplification>,
    pub name: String,
    pub view_label: bool,
    /// Section / detail views: the label's letter, Prefix and Suffix (live
    /// asbv-97; the prefix shows the drawing's until changed). Other views:
    /// the label text, no prefix / suffix.
    pub label: String,
    pub prefix: String,
    pub suffix: String,
    pub scale_label: bool,
}

/// Drawing properties' label prefix of a section / detail view.
pub fn default_label_prefix(d: &Drawing, kind: &noshape_model::drawing::ViewKind) -> Option<String> {
    use noshape_model::drawing::ViewKind;
    match kind {
        ViewKind::Section { .. } | ViewKind::AlignedSection { .. } => Some(d.props.view_tab.section_prefix.clone()),
        ViewKind::Detail { .. } => Some(d.props.view_tab.detail_prefix.clone()),
        _ => None,
    }
}

impl ViewPropValues {
    /// The dialog as it opens on view `id` of `sheet`.
    pub fn of(d: &Drawing, sheet: usize, id: ViewId) -> Option<Self> {
        use noshape_model::drawing::{DisplayChoice, ViewKind};
        let s = d.sheets.get(sheet)?;
        let v = s.view(id)?;
        let base = matches!(v.kind, ViewKind::Base { .. });
        Some(ViewPropValues {
            orientation: match &v.kind {
                ViewKind::Base { orientation, .. } => Some(*orientation),
                _ => None,
            },
            named: v.named_view.clone(),
            scale: v.scale,
            scale_text: v.scale_text.clone(),
            sheet_scale: v.sheet_scale,
            rotation_deg: None,
            tangent: noshape_scene::drawing_tools::view_edit::TangentMode::of(v),
            best_quality: v.best_quality,
            asm_position: if base { Some(v.asm_position()) } else { v.own_position },
            display: if base { Some(v.display_state.clone().map_or(DisplayChoice::ShowAll, DisplayChoice::State)) } else { v.own_display.clone() },
            unaligned: v.unaligned,
            sync_breaks: v.syncs_breaks(),
            cut_from_section: v.cut_from_section,
            sketch_appearances: v.sketch_appearances,
            model_annotations: v.model_annotations,
            simplification: v.simplification,
            name: v.name.clone().unwrap_or_else(|| noshape_scene::drawing_tools::view_edit::props_view_name(d, s, v)),
            view_label: noshape_scene::drawing_tools::view_edit::props_view_label(v),
            label: match &v.kind {
                ViewKind::Section { label, .. } | ViewKind::AlignedSection { label, .. } | ViewKind::Detail { label, .. } => label.clone(),
                _ => v.label.clone().unwrap_or_default(),
            },
            prefix: v.label_prefix.clone().or_else(|| default_label_prefix(d, &v.kind)).unwrap_or_default(),
            suffix: v.label_suffix.clone().unwrap_or_default(),
            scale_label: v.scale_label_shown(),
        })
    }
}

/// View properties ✓ on one view (the sheet move is the caller's).
pub fn apply_view_props(doc: &Document, d: &mut Drawing, sheet: usize, id: ViewId, p: &ViewPropValues) {
    use noshape_model::drawing::{DisplayChoice, ViewKind};
    use noshape_scene::drawing_tools::view_edit::set_standard_orientation;
    let Some(old) = d.sheets.get(sheet).and_then(|s| s.view(id)).cloned() else { return };
    let default_name = noshape_scene::drawing_tools::view_edit::props_view_name(d, &d.sheets[sheet], &old);
    let default_prefix = default_label_prefix(d, &old.kind);
    if let Some(r) = p.rotation_deg {
        noshape_scene::drawing_tools::view_edit::set_view_rotation(&mut d.sheets[sheet], id, r.to_radians());
    }
    // A projected view given another orientation: its base turns so that it shows that one, the family following
    // (live vp136-projected-orientation).
    if let (ViewKind::Projected { .. }, Some(n)) = (&old.kind, p.orientation)
        && d.sheets[sheet].linked_parent(id).is_none()
        && views::standard_orientation(d, &d.sheets[sheet], id) != Some(n)
        && let Some(r) = views::reoriented_base(d, &d.sheets[sheet], id, n)
        && let Some(b) = d.sheets[sheet].view_mut(r.base)
    {
        noshape_scene::drawing_tools::view_edit::set_base_frame(b, r.orientation, r.frame);
    }
    // A view whose parent is on another sheet (Move to sheet) given another orientation: a base view of its own
    // (live workflows-1123 11 s13: its View orientation is a dropdown).
    let rebased_view = match (&old.kind, p.orientation) {
        (ViewKind::Projected { .. }, Some(n)) if d.sheets[sheet].linked_parent(id).is_some() && views::standard_orientation(d, &d.sheets[sheet], id) != Some(n) => {
            views::view_source(&d.sheets[sheet], id).map(|(key, part)| (key, part, n, views::view_scale(&d.sheets[sheet], id)))
        }
        _ => None,
    };
    let Some(v) = d.sheets[sheet].view_mut(id) else { return };
    v.scale = p.scale;
    v.scale_text = p.scale.and(p.scale_text.clone());
    v.sheet_scale = p.sheet_scale && p.scale.is_none();
    p.tangent.apply(v);
    v.best_quality = p.best_quality;
    if matches!(v.kind, ViewKind::Base { .. }) {
        v.set_asm_position(p.asm_position.unwrap_or(AsmPosition::Default));
        v.display_state = match &p.display {
            Some(DisplayChoice::State(n)) => Some(n.clone()),
            _ => None,
        };
    } else if !matches!(v.kind, ViewKind::Section { .. } | ViewKind::AlignedSection { .. } | ViewKind::Detail { .. }) {
        v.own_position = p.asm_position;
        v.own_display = p.display.clone();
    }
    v.unaligned = p.unaligned;
    // Stored only where it differs from the kind's default (a section syncs, a projected view doesn't).
    let section = matches!(v.kind, ViewKind::Section { .. });
    v.sync_breaks = ((section || matches!(v.kind, ViewKind::Projected { .. })) && p.sync_breaks != section).then_some(p.sync_breaks);
    v.cut_from_section = p.cut_from_section;
    v.sketch_appearances = p.sketch_appearances;
    v.model_annotations = p.model_annotations;
    v.simplification = p.simplification;
    let name = p.name.trim();
    v.name = (!name.is_empty() && name != default_name).then(|| name.to_string());
    // Live (requests 1603 (d), 1645): a changed scale shows the Scale label
    // on the view and every view following its scale while it differs from
    // the sheet's, hides it when it matches again (unless the checkbox was
    // changed too), whatever the drawing's Insert view default.
    let rescaled = p.scale != old.scale || (p.scale.is_none() && p.sheet_scale != old.sheet_scale);
    let toggled = p.scale_label != old.scale_label_shown();
    v.scale_label = Some(p.scale_label);
    let label = p.label.trim().to_string();
    // ☐ View label hides a section / detail / auxiliary label.
    let auto = old.auto_label();
    if auto && p.view_label != noshape_scene::drawing_tools::view_edit::props_view_label(&old) {
        v.hide_label = !p.view_label;
    }
    // Prefix / Suffix: the drawing's prefix is kept as "not set".
    if let Some(def) = default_prefix {
        let (prefix, suffix) = (p.prefix.trim(), p.suffix.trim());
        v.label_prefix = (prefix != def).then(|| prefix.to_string());
        v.label_suffix = (!suffix.is_empty()).then(|| suffix.to_string());
    }
    match &mut v.kind {
        ViewKind::Section { label: l, .. } | ViewKind::AlignedSection { label: l, .. } | ViewKind::Detail { label: l, .. } => {
            if !label.is_empty() {
                *l = label;
            }
        }
        _ if auto => {}
        _ => v.label = (p.view_label && !label.is_empty()).then_some(label).or_else(|| p.view_label.then(|| v.name.clone().unwrap_or(default_name.clone()))),
    }
    if let (ViewKind::Base { orientation: o, source, .. }, Some(n)) = (&mut v.kind, p.orientation) {
        let source = *source;
        if p.named != old.named_view {
            match p.named.as_ref().and_then(|name| named_view_frame(doc, source, name)) {
                Some(frame) => {
                    v.custom_frame = Some(frame);
                    v.named_view = p.named.clone();
                    v.named_section = p.named.as_deref().map(|n| named_view_section(doc, source, n)).unwrap_or_default();
                }
                None => set_standard_orientation(v, n),
            }
        } else if *o != n {
            set_standard_orientation(v, n);
        }
    }
    let rebased = rebased_view.is_some();
    if let Some((key, part, n, scale)) = rebased_view {
        v.kind = ViewKind::Base { source: key.tab, config: key.config, orientation: n, part };
        v.explode = key.explode;
        v.custom_frame = None;
        v.scale = v.scale.or(Some(scale));
    }
    if rescaled && !toggled {
        let sh = &mut d.sheets[sheet];
        // The view and the views whose scale comes from it.
        let follows = |sh: &noshape_model::drawing::Sheet, w: ViewId| {
            let mut cur = w;
            for _ in 0..64 {
                if cur == id {
                    return true;
                }
                match sh.view(cur) {
                    Some(x) if x.scale.is_none() && !x.sheet_scale => match sh.parent_of(cur) {
                        Some(p) => cur = p,
                        None => return false,
                    },
                    _ => return false,
                }
            }
            false
        };
        let family: Vec<ViewId> = sh.views.iter().map(|w| w.id).filter(|w| follows(sh, *w)).collect();
        for w in family {
            let differs = (views::view_scale(sh, w) - sh.scale).abs() > 1e-12;
            if let Some(x) = sh.view_mut(w) {
                x.scale_label = Some(differs);
            }
        }
    }
    if rebased {
        d.sync_links();
    }
}

// ------------------------------------------------------------ dimension palette

/// The palette's precision list (label, decimals; None: the drawing's).
pub const PRECISIONS: [(&str, Option<u8>); 10] = [("0", Some(0)), ("0.1", Some(1)), ("0.12", Some(2)), ("0.123", Some(3)), ("(Drawing)", None), ("0.1234", Some(4)), ("0.12345", Some(5)), ("0.123456", Some(6)), ("0.1234567", Some(7)), ("0.12345678", Some(8))];
/// Tolerance lists (D35; hole callouts have no Basic).
pub const DIM_TOLERANCES: [&str; 10] = ["None", "Symmetrical", "Deviation", "Limits", "Basic", "MIN", "MAX", "Fit", "Fit with tolerance", "Fit (Tolerance only)"];
pub const HOLE_TOLERANCES: [&str; 9] = ["None", "Symmetrical", "Deviation", "Limits", "MIN", "MAX", "Fit", "Fit with tolerance", "Fit (Tolerance only)"];

/// The tolerance list entry of an annotation's format.
pub fn tolerance_name(a: &noshape_model::drawing::Annotation) -> &'static str {
    use noshape_model::drawing::Tolerance;
    match &a.format.tolerance {
        Tolerance::None => "None",
        Tolerance::Symmetric { .. } => "Symmetrical",
        Tolerance::Deviation { .. } => "Deviation",
        Tolerance::Limits { .. } => "Limits",
        Tolerance::Basic => "Basic",
        Tolerance::Min => "MIN",
        Tolerance::Max => "MAX",
        Tolerance::Fit { .. } => a.format.fit.mode.name(),
    }
}

/// The palette's tolerance entry `name` with its two value fields (meters:
/// Symmetrical `a`; Deviation / Limits upper `a`, lower `b`). Fits keep
/// their classes (H7 for a new one).
pub fn set_tolerance(f: &mut noshape_model::drawing::DimFormat, name: &str, a: f64, b: f64) {
    use noshape_model::drawing::{FitMode, Tolerance};
    let classes = match &f.tolerance {
        Tolerance::Fit { hole, shaft } => (hole.clone(), shaft.clone()),
        _ => ("H7".into(), String::new()),
    };
    f.tolerance = match name {
        "Symmetrical" => Tolerance::Symmetric { value: a },
        "Deviation" => Tolerance::Deviation { upper: a, lower: b },
        "Limits" => Tolerance::Limits { upper: a, lower: b },
        "Basic" => Tolerance::Basic,
        "MIN" => Tolerance::Min,
        "MAX" => Tolerance::Max,
        "Fit" | "Fit with tolerance" | "Fit (Tolerance only)" => {
            f.fit.mode = match name {
                "Fit with tolerance" => FitMode::WithTolerance,
                "Fit (Tolerance only)" => FitMode::ToleranceOnly,
                _ => FitMode::Fit,
            };
            Tolerance::Fit { hole: classes.0, shaft: classes.1 }
        }
        _ => Tolerance::None,
    };
}

