//! Assemble a whole sheet: views scaled, rotated, broken and placed,
//! section hatching, cutting lines, detail circles, break lines, view
//! labels, associative annotations, tables, border and title block, into
//! one [`SheetGeometry`] plus a pick table for the editor.

use super::CadTables;
use super::cad_layers::{CadLayer, CadTextStyle};
use super::font;
use super::format::{self, DimText};
use super::sheet::{Anchor, AnnotationEnv, Fill2, LineStyle, Polyline2, SheetGeometry, Text2};
use super::on_lines;
use super::tables::{self, TableLayout};
use super::views::{self, Sources, ViewCache, ViewGeometry, dist_to_segment, resolve_in_view, rotate2};
use super::sheet::LayerSpan;
use super::{Annotation, AnnotationKind, BreakStyle, Drawing, PointRef, RenderStyle, Sheet, SheetLayer, TableKind, ViewId, ViewKind};
use noshape_kernel::EdgeClass;
use std::collections::HashMap;
use std::sync::Arc;

/// What a pick id (the `pick` of lines and texts) refers to.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum PickTarget {
    None,
    /// View label, centermarks and other view decorations.
    View(ViewId),
    /// A projected edge of a view (index into `ViewGeometry::edges`).
    Edge { view: ViewId, edge: u32 },
    Annotation(u64),
    /// The inspection item bubble of an annotation.
    Inspection(u64),
    /// Cutting line drawn in the parent of section view `0`.
    SectionLine(ViewId),
    /// Detail circle drawn in the parent of detail view `0`.
    DetailCircle(ViewId),
    /// The profile of broken-out section `index` of a view (live: its menu
    /// has Edit section / Remove section).
    BrokenOut { view: ViewId, index: usize },
    TitleBlock,
    /// A title block cell's field (its key): a note, editable while the
    /// formats are locked (live qa4 round 5 s11 (4)).
    TitleField(String),
    Table(u64),
    /// A hole table's tag axis (live: its own menu, TB21).
    HoleAxis(u64),
    /// Break lines of break `index` of a view.
    BreakLine { view: ViewId, index: usize },
    /// A drawing sketch entity (sheet sketch id).
    SketchEntity(u32),
    /// A hatch region.
    Hatch(u64),
    /// An inserted image.
    Image(u64),
    /// The reference indicator of auxiliary view `0` in its parent.
    AuxIndicator(ViewId),
    /// The label (and scale label) under view `0`.
    ViewLabel(ViewId),
    /// An automatic centermark of a view, keyed by its circle's center
    /// ([`centermark_key`]).
    AutoCentermark { view: ViewId, center: [i64; 2] },
    /// A single line of the format (frame, zone divider, title block line;
    /// [`super::format_line_key`]).
    FormatLine([i64; 4]),
}

/// Key of an automatic centermark: its center in view units (meters), to
/// the nanometer.
pub fn centermark_key(c: [f64; 2]) -> [i64; 2] {
    c.map(|x| (x * 1e9).round() as i64)
}

/// Two centermark keys within 100 nm (a picked circle's centre and the view's, found apart).
pub fn same_centre(a: [i64; 2], b: [i64; 2]) -> bool {
    (a[0] - b[0]).abs() <= 100 && (a[1] - b[1]).abs() <= 100
}

impl PickTarget {
    /// The view this target belongs to (for selecting/dragging views).
    pub fn view(&self) -> Option<ViewId> {
        match self {
            PickTarget::View(v) | PickTarget::Edge { view: v, .. } | PickTarget::ViewLabel(v) | PickTarget::BrokenOut { view: v, .. } => Some(*v),
            _ => None,
        }
    }
}

/// One break of a placed view, in view coordinates: the band `a..b` of
/// axis `axis` (0 = x) shrinks to `band` (view units).
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BreakMap {
    pub axis: u8,
    pub a: f64,
    pub b: f64,
    pub band: f64,
    /// Index in the view's `breaks`.
    pub index: u8,
    /// The parent's (Synchronize breaks from parent): drawn, not picked.
    pub inherited: bool,
    pub style: BreakStyle,
}

pub const MAX_BREAKS: usize = 4;

/// Mapping between a view's coordinates (meters) and the sheet (mm).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ViewPlacement {
    pub id: ViewId,
    pub origin: [f64; 2],
    pub position: [f64; 2],
    /// Paper length per model length.
    pub scale: f64,
    /// Rotation on the sheet (radians, counter-clockwise).
    pub rotation: f64,
    /// Sheet-space bounds of the view's geometry.
    pub min: [f64; 2],
    pub max: [f64; 2],
    pub breaks: [BreakMap; MAX_BREAKS],
    pub nbreaks: u8,
}

impl ViewPlacement {
    pub fn new(id: ViewId, origin: [f64; 2], position: [f64; 2], scale: f64) -> Self {
        Self { id, origin, position, scale, rotation: 0.0, min: position, max: position, breaks: [BreakMap::default(); MAX_BREAKS], nbreaks: 0 }
    }

    pub fn breaks(&self) -> &[BreakMap] {
        &self.breaks[..self.nbreaks as usize]
    }

    /// The same placement without breaks.
    pub fn unbroken(&self) -> ViewPlacement {
        ViewPlacement { nbreaks: 0, ..*self }
    }

    /// View coordinates with the break bands collapsed.
    pub fn collapse(&self, p: [f64; 2]) -> [f64; 2] {
        let mut q = p;
        for br in self.breaks() {
            let ax = br.axis as usize;
            let x = p[ax];
            if x >= br.b {
                q[ax] -= br.b - br.a - br.band;
            } else if x > br.a {
                q[ax] -= (x - br.a) * (1.0 - br.band / (br.b - br.a));
            }
        }
        q
    }

    /// Inverse of [`Self::collapse`].
    pub fn expand(&self, q: [f64; 2]) -> [f64; 2] {
        let mut p = q;
        for ax in 0..2 {
            let mut brs: Vec<&BreakMap> = self.breaks().iter().filter(|b| b.axis as usize == ax).collect();
            brs.sort_by(|a, b| a.a.total_cmp(&b.a));
            let xc = q[ax];
            let mut acc = 0.0;
            let mut out = None;
            for br in brs {
                let ac = br.a - acc;
                if xc <= ac {
                    out = Some(xc + acc);
                    break;
                }
                if xc <= ac + br.band {
                    out = Some(br.a + (xc - ac) / br.band.max(1e-300) * (br.b - br.a));
                    break;
                }
                acc += br.b - br.a - br.band;
            }
            p[ax] = out.unwrap_or(xc + acc);
        }
        p
    }

    pub fn to_sheet(&self, p: [f64; 2]) -> [f64; 2] {
        let k = self.scale * 1000.0;
        let (q, o) = (self.collapse(p), self.collapse(self.origin));
        let d = rotate2([(q[0] - o[0]) * k, (q[1] - o[1]) * k], self.rotation);
        [self.position[0] + d[0], self.position[1] + d[1]]
    }
    pub fn to_view(&self, s: [f64; 2]) -> [f64; 2] {
        let k = self.scale * 1000.0;
        let o = self.collapse(self.origin);
        let d = rotate2([s[0] - self.position[0], s[1] - self.position[1]], -self.rotation);
        self.expand([o[0] + d[0] / k, o[1] + d[1] / k])
    }
    /// Model length -> sheet length.
    pub fn len_to_sheet(&self, l: f64) -> f64 {
        l * self.scale * 1000.0
    }
    /// View-plane direction -> sheet direction.
    pub fn dir_to_sheet(&self, v: [f64; 2]) -> [f64; 2] {
        rotate2(v, self.rotation)
    }
    pub fn contains(&self, s: [f64; 2], margin: f64) -> bool {
        s[0] >= self.min[0] - margin && s[0] <= self.max[0] + margin && s[1] >= self.min[1] - margin && s[1] <= self.max[1] + margin
    }
    /// Distance from a sheet point to the view box (0 inside).
    pub fn dist_to(&self, s: [f64; 2]) -> f64 {
        let dx = (self.min[0] - s[0]).max(s[0] - self.max[0]).max(0.0);
        let dy = (self.min[1] - s[1]).max(s[1] - self.max[1]).max(0.0);
        (dx * dx + dy * dy).sqrt()
    }
}

/// Document-level data for property fields.
#[derive(Clone, Debug, Default)]
pub struct SheetInfo {
    pub doc_name: String,
    pub drawing_name: String,
    /// The user (title block DRAWN, `{user.name}`).
    pub user_name: String,
    /// The drawing's revisions, oldest first (revision tables; from
    /// [`tables::revision_rows`]).
    pub revisions: Vec<tables::RevisionRow>,
    /// Evaluated custom tables (from [`tables::evaluate_custom_tables`]).
    pub custom_tables: tables::CustomTables,
    /// The callout whose arrow is held, as it was before the drag: its texts change on release only (live
    /// hm1227-drw-calloutbare).
    pub held_callout: Option<Annotation>,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct BuiltSheet {
    pub geometry: SheetGeometry,
    /// Indexed by pick id (0 = nothing).
    pub picks: Vec<PickTarget>,
    pub placements: Vec<ViewPlacement>,
    /// The sheet with associative annotation inputs resolved to current
    /// model geometry.
    pub resolved: Sheet,
    /// Annotations whose references could not be resolved.
    pub dangling: Vec<u64>,
    /// Which references were lost: (annotation, slot) (help D40: a red grip
    /// there).
    pub lost: Vec<(u64, u8)>,
    /// Table grids (table id, layout).
    pub tables: Vec<(u64, TableLayout)>,
    /// Title block rectangle [x0, y0, x1, y1] (mm).
    pub title_rect: Option<[f64; 4]>,
    /// The title block's field cells (pick, rectangle).
    pub title_cells: Vec<(u32, [f64; 4])>,
    /// Where a field picks instead of its whole cell (pick, rectangle): TITLE's lines.
    #[serde(default)]
    pub title_hits: Vec<(u32, [f64; 4])>,
    /// The cutting lines' arrows (pick, line's end, tip): filled marks, picked along their middle.
    #[serde(default)]
    pub cut_arrows: Vec<(u32, [f64; 2], [f64; 2])>,
}

impl BuiltSheet {
    pub fn placement(&self, id: ViewId) -> Option<&ViewPlacement> {
        self.placements.iter().find(|p| p.id == id)
    }

    pub fn table_layout(&self, id: u64) -> Option<&TableLayout> {
        self.tables.iter().find(|(t, _)| *t == id).map(|(_, l)| l)
    }

    /// The closest line pick target to a sheet point less than `tol` mm away among
    /// those `accept` takes (a tool that takes only view edges sees the
    /// edge under an annotation or a centerline; qa DWG-DIM-TWO-EDGES). The reach itself is out (live2 recheck-1119
    /// callout: an edge lights 6 px away, not 7, with the 7 px pickbox).
    pub fn hit_where(&self, p: [f64; 2], tol: f64, accept: &dyn Fn(&PickTarget) -> bool) -> Option<u32> {
        self.nearest_where(p, accept).filter(|(_, d)| *d < reach_limit(tol)).map(|(k, _)| k)
    }

    /// [`Self::hit_where`]'s target and the others as near as it: lines on one another (a pin's rim on its hole's).
    pub fn hits_where(&self, p: [f64; 2], tol: f64, accept: &dyn Fn(&PickTarget) -> bool) -> Vec<u32> {
        /// mm: two circles on one another, each its own chords.
        const SAME: f64 = 0.02;
        let Some((first, near)) = self.nearest_where(p, accept).filter(|(_, d)| *d < reach_limit(tol)) else { return Vec::new() };
        let mut hits = vec![first];
        for l in self.geometry.lines.iter().filter(|l| l.pick != 0 && self.picks.get(l.pick as usize).is_some_and(accept)) {
            if !hits.contains(&l.pick) && line_distance(l, p) <= near + SAME {
                hits.push(l.pick);
            }
        }
        hits
    }

    /// The closest line pick target to a sheet point among those `accept` takes, with its distance (mm).
    pub fn nearest_where(&self, p: [f64; 2], accept: &dyn Fn(&PickTarget) -> bool) -> Option<(u32, f64)> {
        let mut best: Option<(u32, f64)> = None;
        for l in self.geometry.lines.iter().filter(|l| l.pick != 0 && self.picks.get(l.pick as usize).is_some_and(accept)) {
            let d = line_distance(l, p);
            if best.is_none_or(|(_, bd)| d < bd) {
                best = Some((l.pick, d));
            }
        }
        best
    }

    /// Whether `p` is on dimension `id`'s text (within `text_tol` mm of its box) or on one of its arrows, not nearer to a
    /// line of it: what drags it (live hm1224-drw-dimdrag2: a press on its other lines moves nothing).
    pub fn on_dimension_handle(&self, id: u64, p: [f64; 2], text_tol: f64) -> bool {
        let g = &self.geometry;
        let own = |pick: u32| self.picks.get(pick as usize) == Some(&PickTarget::Annotation(id));
        if g.texts.iter().any(|t| own(t.pick) && (font::text_hit(t, p) || font::text_box_distance(t, p) <= text_tol)) {
            return true;
        }
        let outline = |pts: &[[f64; 2]], closed: bool| {
            let n = pts.len();
            (0..if closed { n } else { n.saturating_sub(1) }).map(|i| dist_to_segment(p, pts[i], pts[(i + 1) % n])).fold(f64::INFINITY, f64::min)
        };
        let filled = |t: &[[f64; 2]]| {
            let side = |a: [f64; 2], b: [f64; 2]| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
            let s = [side(t[0], t[1]), side(t[1], t[2]), side(t[2], t[0])];
            if s.iter().all(|d| *d >= 0.0) || s.iter().all(|d| *d <= 0.0) { 0.0 } else { outline(t, true) }
        };
        let (mut arrow, mut line) = (f64::INFINITY, f64::INFINITY);
        for f in g.annotation_fills.iter().filter(|(a, _)| *a == id).flat_map(|(_, r)| g.fills.get(r.clone()).unwrap_or_default()) {
            if f.points.len() == 3 {
                arrow = arrow.min(filled(&f.points));
            }
        }
        for l in g.lines.iter().filter(|l| own(l.pick)) {
            // An unfilled arrowhead is a triangle, an open one its two sides.
            match (l.points.len(), l.closed) {
                (3, true) => arrow = arrow.min(filled(&l.points)),
                (3, false) => arrow = arrow.min(outline(&l.points, false)),
                (_, closed) => line = line.min(outline(&l.points, closed)),
            }
        }
        arrow.is_finite() && arrow <= line
    }

    /// Closest pick target to a sheet point within `tol` mm. Annotations win
    /// ties against view geometry.
    pub fn hit(&self, p: [f64; 2], tol: f64) -> Option<u32> {
        self.hit_reach(p, tol, 0.0)
    }

    /// [`Self::hit`] with texts reached within `text_tol` mm of their box too (live: Select lights a dimension's or
    /// a note's text from 8 px outside it).
    pub fn hit_reach(&self, p: [f64; 2], tol: f64, text_tol: f64) -> Option<u32> {
        let mut best: Option<(u32, f64)> = None;
        let mut consider = |pick: u32, d: f64| {
            // The reach itself is out, as `hit_where`'s.
            if pick == 0 || d >= reach_limit(tol) {
                return;
            }
            let bias = match self.picks.get(pick as usize) {
                Some(PickTarget::Annotation(_) | PickTarget::Inspection(_)) => -tol * 0.5,
                Some(PickTarget::TitleBlock | PickTarget::FormatLine(_)) => tol * 0.25,
                _ => 0.0,
            };
            let d = d + bias;
            if best.is_none_or(|(_, bd)| d < bd) {
                best = Some((pick, d));
            }
        };
        for l in &self.geometry.lines {
            if l.pick == 0 {
                continue;
            }
            let n = l.points.len();
            let segs = if l.closed { n } else { n.saturating_sub(1) };
            let mut dmin = f64::INFINITY;
            for i in 0..segs {
                dmin = dmin.min(dist_to_segment(p, l.points[i], l.points[(i + 1) % n]));
            }
            consider(l.pick, dmin);
        }
        for (pick, end, tip) in &self.cut_arrows {
            consider(*pick, dist_to_segment(p, *end, *tip));
        }
        // (A field with pick areas of its own, TITLE's lines, picks only there.)
        let own = |pick: &u32| self.title_hits.iter().any(|(p, _)| p == pick);
        for t in &self.geometry.texts {
            if t.pick == 0 || own(&t.pick) {
                continue;
            }
            // Inside the box, or within `text_tol` of it: as near as a line can be (texts win over lines under them).
            let d = if font::text_hit(t, p) { 0.0 } else { font::text_box_distance(t, p) };
            if d == 0.0 || d <= text_tol {
                consider(t.pick, tol * 0.3 * if text_tol > 0.0 { d / text_tol } else { 1.0 });
            }
        }
        // Inside a table counts as on it (tables sit on top of everything
        // but annotations).
        let on_annotation = best.is_some_and(|(k, _)| matches!(self.picks.get(k as usize), Some(PickTarget::Annotation(_))));
        if !on_annotation {
            for (id, l) in self.tables.iter().rev() {
                if l.contains(p, 0.0)
                    && let Some(i) = self.picks.iter().position(|t| *t == PickTarget::Table(*id))
                {
                    return Some(i as u32);
                }
            }
        }
        // A field cell's note over the block's lines; anywhere else inside
        // the title block selects it.
        let inside = |r: &[f64; 4]| p[0] >= r[0] && p[0] <= r[2] && p[1] >= r[1] && p[1] <= r[3];
        // (Over the block's lines: live2 rmb-probe and drw-title-field-*, TITLE.)
        let block_line = |k: u32| matches!(self.picks.get(k as usize), Some(PickTarget::TitleBlock | PickTarget::FormatLine(_)));
        if let Some((pick, _)) = self.title_hits.iter().find(|(_, r)| inside(r))
            && best.is_none_or(|(k, _)| block_line(k))
        {
            return Some(*pick);
        }
        // (A format line past the cell's edge, as the row's line over a cell's label band, loses to the cell: live
        // drw-title-block-dblclick, 7.9 px under DWG NO.'s line. One on the cell's own edge keeps its reach.)
        let edge = |r: &[f64; 4]| (p[0] - r[0]).min(r[2] - p[0]).min(p[1] - r[1]).min(r[3] - p[1]);
        let yields = |k: u32, d: f64, r: &[f64; 4]| match self.picks.get(k as usize) {
            Some(PickTarget::TitleBlock) => true,
            Some(PickTarget::FormatLine(_)) => d - tol * 0.25 > edge(r) + 1e-6,
            _ => false,
        };
        if let Some((pick, r)) = self.title_cells.iter().find(|(p, r)| !own(p) && inside(r))
            && best.is_none_or(|(k, d)| yields(k, d, r))
        {
            return Some(*pick);
        }
        if best.is_none()
            && let Some(r) = self.title_rect
            && p[0] >= r[0]
            && p[0] <= r[2]
            && p[1] >= r[1]
            && p[1] <= r[3]
            && let Some(i) = self.picks.iter().position(|t| *t == PickTarget::TitleBlock)
        {
            return Some(i as u32);
        }
        best.map(|(k, _)| k)
    }
}

/// How far a section cutting line runs past its view (live: 0.25 in).
const CUT_OVERSHOOT: f64 = 6.35;

/// Format a model length (meters) in drawing units.
pub fn format_length(drawing: &Drawing, meters: f64) -> String {
    format::format_len(drawing, &Default::default(), meters)
}

/// Compute all views of a sheet and assemble it (headless convenience).
/// Dangling entities' red (live: #DD5228).
const LOST_RED: [u8; 3] = [0xdd, 0x52, 0x28];

pub fn render_sheet(drawing: &Drawing, sheet_index: usize, sources: &Sources, cache: &ViewCache, exact: bool) -> Option<BuiltSheet> {
    render_sheet_with(drawing, sheet_index, sources, cache, exact, &SheetInfo::default())
}

pub fn render_sheet_with(drawing: &Drawing, sheet_index: usize, sources: &Sources, cache: &ViewCache, exact: bool, info: &SheetInfo) -> Option<BuiltSheet> {
    let sheet = drawing.sheets.get(sheet_index)?;
    let views = views::compute_sheet_views(drawing, sheet, sources, cache, exact);
    Some(assemble_sheet(drawing, sheet_index, &views, sources, info))
}

struct Picks {
    table: Vec<PickTarget>,
    index: HashMap<String, u32>,
}

impl Picks {
    fn id(&mut self, t: PickTarget) -> u32 {
        let key = format!("{t:?}");
        if let Some(i) = self.index.get(&key) {
            return *i;
        }
        self.table.push(t);
        let i = (self.table.len() - 1) as u32;
        self.index.insert(key, i);
        i
    }
}

/// Placement of view `id` showing geometry `g` (geometry is shared through
/// the cache between views with identical projections, so `g.id` may differ).
/// An auxiliary view's reference indicator on the sheet (live behaviours
/// "Auxiliary view reference indicator", asb 10-20 u): a phantom viewing-plane
/// line parallel to the edge, on the view's side, centred on the edge and
/// 0.105 in longer at each end; at each end an arrow (shaft + head, 0.36 in)
/// pointing at the edge, and the letter beyond its tip.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AuxIndicator {
    /// The anchor on the edge (sheet).
    pub anchor: [f64; 2],
    /// Along the edge and toward the view (sheet, unit).
    pub es: [f64; 2],
    pub ns: [f64; 2],
    pub offset: f64,
    /// The line's half lengths either side of its middle.
    pub ext: [f64; 2],
    /// The line's ends (where the arrows start).
    pub elbows: [[f64; 2]; 2],
    pub tips: [[f64; 2]; 2],
    /// The middle snap point (on the line).
    pub mid: [f64; 2],
    /// The letters' places (each one's snap point).
    pub letters: [[f64; 2]; 2],
}

/// Arrow style: where the letter sits, beside the arrow (live u-933: 0.13 in
/// from the tail along it, 0.17 in to its upper / left side), plus its
/// own move (`letter_at[0]`).
pub fn aux_arrow_letter(ind: &AuxIndicator, a: &super::AuxRef) -> [f64; 2] {
    let sight = [-ind.ns[0], -ind.ns[1]];
    let mut side = [-sight[1], sight[0]];
    if side[1] < -1e-9 || (side[1].abs() <= 1e-9 && side[0] > 0.0) {
        side = [-side[0], -side[1]];
    }
    let moved = a.letter_at.map(|m| m[0]).unwrap_or_default();
    [ind.mid[0] + sight[0] * 3.35 + side[0] * 4.4 + moved[0], ind.mid[1] + sight[1] * 3.35 + side[1] * 4.4 + moved[1]]
}

/// Live (sheet inches → mm): arrow shaft and head 0.18 in each, head 0.06 in wide; letters 0.12 in.
pub const AUX_SHAFT: f64 = 4.572;
pub const AUX_HEAD: f64 = 4.572;
pub const AUX_LETTER: f64 = 3.048;

/// The viewing line's length and its distance from the edge (sheet mm) by the parent view's width `w` on the sheet
/// (live "dx (01:00)": 40 mm → 23.63 / 20.96, 30 mm → 18.62 / 18.46; not by the edge's length or where the aux view
/// sits).
pub fn aux_line_size(w: f64) -> (f64, f64) {
    (w / 2.0 + 3.63, w / 4.0 + 10.96)
}

/// The reference indicator of auxiliary view `id`, `ppl` being its parent's
/// placement and `parent` its geometry (for the edge's extent).
pub fn aux_indicator(sheet: &Sheet, id: ViewId, ppl: &ViewPlacement, parent: Option<&ViewGeometry>) -> Option<AuxIndicator> {
    let v = sheet.view(id)?;
    let (ViewKind::Auxiliary { edge_dir, .. }, Some(a)) = (&v.kind, v.aux_ref.as_ref()) else { return None };
    let l = (edge_dir[0].powi(2) + edge_dir[1].powi(2)).sqrt().max(1e-12);
    let e = [edge_dir[0] / l, edge_dir[1] / l];
    let n = views::auxiliary_toward(sheet, id).unwrap_or([-e[1], e[0]]);
    let (es, ns) = (ppl.dir_to_sheet(e), ppl.dir_to_sheet(n));
    let c = ppl.to_sheet(a.anchor);
    // The edge's extent along itself (view coordinates → sheet mm), from the
    // parent's edges through the anchor parallel to it.
    let k = ppl.scale * 1000.0;
    let mut span: Option<(f64, f64)> = None;
    for edge in parent.map(|g| g.edges.as_slice()).unwrap_or(&[]) {
        for w in edge.points.windows(2) {
            let d = [w[1][0] - w[0][0], w[1][1] - w[0][1]];
            let dl = (d[0] * d[0] + d[1] * d[1]).sqrt();
            if dl < 1e-12 || (d[0] * e[1] - d[1] * e[0]).abs() / dl > 1e-3 || views::dist_to_segment(a.anchor, w[0], w[1]) > 1e-6 {
                continue;
            }
            for p in [w[0], w[1]] {
                let t = (p[0] - a.anchor[0]) * e[0] + (p[1] - a.anchor[1]) * e[1];
                span = Some(match span {
                    None => (t, t),
                    Some((lo, hi)) => (lo.min(t), hi.max(t)),
                });
            }
        }
    }
    // Centred on the edge; its length and distance by the parent view's width.
    let centre = span.map_or(0.0, |(lo, hi)| (lo + hi) / 2.0 * k);
    let (length, distance) = aux_line_size(ppl.max[0] - ppl.min[0]);
    let half = length / 2.0;
    let offset = a.offset.unwrap_or(distance);
    let ext = a.ext.unwrap_or([half; 2]);
    let base = [c[0] + ns[0] * offset + es[0] * centre, c[1] + ns[1] * offset + es[1] * centre];
    let at = |t: f64| [base[0] + es[0] * t, base[1] + es[1] * t];
    let elbows = [at(-ext[0]), at(ext[1])];
    let tips = elbows.map(|p| [p[0] - ns[0] * (AUX_SHAFT + AUX_HEAD), p[1] - ns[1] * (AUX_SHAFT + AUX_HEAD)]);
    let moved = a.letter_at.unwrap_or([[0.0; 2]; 2]);
    let letters = [0, 1].map(|i| [tips[i][0] - ns[0] * (AUX_LETTER * 0.8) + moved[i][0], tips[i][1] - ns[1] * (AUX_LETTER * 0.8) + moved[i][1]]);
    Some(AuxIndicator { anchor: c, es, ns, offset, ext, elbows, tips, mid: at((ext[1] - ext[0]) / 2.0), letters })
}

/// A break line from `s0` to `s1` (sheet mm) in its line type, `nrm` across it (the break's axis on the sheet).
pub fn break_line_points(s0: [f64; 2], s1: [f64; 2], nrm: [f64; 2], style: BreakStyle) -> Vec<[f64; 2]> {
    match style {
        BreakStyle::Straight => vec![s0, s1],
        BreakStyle::ZigZag => {
            let m = [(s0[0] + s1[0]) / 2.0, (s0[1] + s1[1]) / 2.0];
            let d = [s1[0] - s0[0], s1[1] - s0[1]];
            let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-9);
            let u = [d[0] / l, d[1] / l];
            let at = |t: f64, o: f64| [m[0] + u[0] * t + nrm[0] * o, m[1] + u[1] * t + nrm[1] * o];
            vec![s0, at(-3.0, 0.0), at(-1.5, 2.0), at(1.5, -2.0), at(3.0, 0.0), s1]
        }
        BreakStyle::SmallZigZag => {
            // Small teeth along the whole line.
            let d = [s1[0] - s0[0], s1[1] - s0[1]];
            let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-9);
            let n = ((l / 2.0).round() as usize).clamp(2, 400);
            (0..=n)
                .map(|i| {
                    let t = i as f64 / n as f64;
                    let o = if i == 0 || i == n { 0.0 } else if i % 2 == 1 { 0.6 } else { -0.6 };
                    [s0[0] + d[0] * t + nrm[0] * o, s0[1] + d[1] * t + nrm[1] * o]
                })
                .collect()
        }
        BreakStyle::Curve => {
            let n = 24;
            (0..=n)
                .map(|i| {
                    let t = i as f64 / n as f64;
                    let o = (t * std::f64::consts::TAU).sin() * 1.5;
                    [s0[0] + (s1[0] - s0[0]) * t + nrm[0] * o, s0[1] + (s1[1] - s0[1]) * t + nrm[1] * o]
                })
                .collect()
        }
    }
}

/// A section's cutting line as drawn in its parent (sheet mm): both end legs run 0.25 in past the view's farthest corner
/// along them (live qa4-r5-s11.dxf, drw2-k: exactly 6.35 mm / 0.25 in; a slanted leg, drw-aligned-section-cut-only.dxf);
/// a partial section's line, and one with a dragged end, stay as placed.
pub fn cut_line_points(cut: &views::SectionCut, ppl: &ViewPlacement) -> Vec<[f64; 2]> {
    let mut pts: Vec<[f64; 2]> = cut.points.iter().map(|p| ppl.to_sheet(*p)).collect();
    let n = pts.len();
    if cut.placed {
        return pts;
    }
    for (e, i) in [(0, 1), (n - 1, n - 2)] {
        let d = [pts[e][0] - pts[i][0], pts[e][1] - pts[i][1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
        if l < 1e-9 {
            continue;
        }
        let u = [d[0] / l, d[1] / l];
        let reach = [[ppl.min[0], ppl.min[1]], [ppl.max[0], ppl.min[1]], [ppl.max[0], ppl.max[1]], [ppl.min[0], ppl.max[1]]]
            .iter()
            .map(|c| (c[0] - pts[i][0]) * u[0] + (c[1] - pts[i][1]) * u[1])
            .fold(f64::NEG_INFINITY, f64::max);
        if reach > 0.0 {
            let t = reach + CUT_OVERSHOOT;
            pts[e] = [pts[i][0] + u[0] * t, pts[i][1] + u[1] * t];
        }
    }
    pts
}

/// How far outside the part a pulled end of a straight cutting line stops (sheet mm; live hm1225-drw-sectend: 3/4 in).
const CUT_END_REACH: f64 = 19.05;

/// `moved` (view points) with a level or upright line's end `i` kept within reach of the part.
pub fn cut_end_in_reach(ppl: &ViewPlacement, mut moved: Vec<[f64; 2]>, i: usize) -> Vec<[f64; 2]> {
    if moved.len() != 2 || i > 1 {
        return moved;
    }
    let (mut e, o) = (ppl.to_sheet(moved[i]), ppl.to_sheet(moved[1 - i]));
    let Some(ax) = (0..2).find(|&ax| (e[1 - ax] - o[1 - ax]).abs() < 1e-6) else { return moved };
    let at = e[ax].clamp(ppl.min[ax] - CUT_END_REACH, ppl.max[ax] + CUT_END_REACH);
    if at != e[ax] {
        e[ax] = at;
        moved[i] = ppl.to_view(e);
    }
    moved
}

/// `frame_of`: the views' frames (breaks inherited from a parent).
pub fn placement_of(sheet: &Sheet, id: ViewId, g: &ViewGeometry, frame_of: &dyn Fn(ViewId) -> Option<views::ViewFrame>) -> Option<ViewPlacement> {
    let v = sheet.view(id)?;
    let scale = views::view_scale(sheet, id);
    let mut p = ViewPlacement::new(id, g.placed_origin(scale), v.position, scale);
    p.rotation = views::view_rotation(sheet, id);
    let k = scale * 1000.0;
    let eff = views::effective_breaks(sheet, id, frame_of);
    let mut brs: Vec<(Option<usize>, &super::ViewBreak)> = eff.iter().map(|(b, i)| (*i, b)).filter(|(_, b)| b.b > b.a).collect();
    brs.sort_by(|x, y| x.1.a.total_cmp(&y.1.a));
    let mut n = 0usize;
    for (i, b) in brs {
        let axis = if b.vertical { 0u8 } else { 1u8 };
        let overlaps = p.breaks[..n].iter().any(|o| o.axis == axis && b.a < o.b && b.b > o.a);
        if overlaps || n >= MAX_BREAKS {
            continue;
        }
        // (The gap stays as wide when the band taken out is narrower: live hm1225-drw-breakdrag.)
        let band = b.gap_mm.max(0.5) / k;
        p.breaks[n] = BreakMap { axis, a: b.a, b: b.b, band, index: i.unwrap_or(0) as u8, inherited: i.is_none(), style: b.style };
        n += 1;
    }
    p.nbreaks = n as u8;
    if n > 0 {
        // The view keeps its middle, wherever in it the break is (live hm1225-drw-breakdrag).
        let (lo, hi) = (p.collapse(g.min), p.collapse(g.max));
        p.origin = p.expand([0, 1].map(|k| (lo[k] + hi[k]) / 2.0 + p.origin[k] - (g.min[k] + g.max[k]) / 2.0));
    }
    let corners = [g.min, [g.max[0], g.min[1]], g.max, [g.min[0], g.max[1]]];
    let mut lo = [f64::INFINITY; 2];
    let mut hi = [f64::NEG_INFINITY; 2];
    for c in corners {
        let s = p.to_sheet(c);
        for k in 0..2 {
            lo[k] = lo[k].min(s[k]);
            hi[k] = hi[k].max(s[k]);
        }
    }
    p.min = lo;
    p.max = hi;
    // Empty or failed views still get a grab area.
    if p.max[0] - p.min[0] < 10.0 {
        p.min[0] = p.position[0].min(p.min[0]) - 5.0;
        p.max[0] = p.position[0].max(p.max[0]) + 5.0;
    }
    if p.max[1] - p.min[1] < 10.0 {
        p.min[1] = p.position[1].min(p.min[1]) - 5.0;
        p.max[1] = p.position[1].max(p.max[1]) + 5.0;
    }
    Some(p)
}

/// How far (sheet mm) a callout's end may lie from the edge of the part it numbers.
const CALLOUT_REACH: f64 = 2.0;

/// The part of a callout that hangs on a dimension right where that one holds its part.
fn measured_part<'a>(sheet: &'a Sheet, callout: &Annotation) -> Option<&'a crate::reference::BodyId> {
    let AnnotationKind::Balloon { callout, view, anchor, .. } = &callout.kind else { return None };
    let on = callout.on.as_ref()?.ann;
    let dimension = sheet.annotations.iter().find(|a| a.id == on && a.kind.view() == Some(*view))?;
    let to = |p: &[f64; 2]| (p[0] - anchor[0]).hypot(p[1] - anchor[1]);
    let ends = match &dimension.kind {
        AnnotationKind::LinearDimension { a, b, .. } => vec![(0, to(a)), (1, to(b))],
        AnnotationKind::RadialDimension { center, radius, .. } => vec![(0, (to(center) - radius).abs())],
        AnnotationKind::AngularDimension { a, b, .. } => vec![(1, to(a)), (2, to(b))],
        _ => return None,
    };
    let (slot, d) = ends.into_iter().min_by(|x, y| x.1.total_cmp(&y.1))?;
    if d * views::view_scale(sheet, *view) * 1e3 >= CALLOUT_REACH {
        return None;
    }
    dimension.refs.iter().find(|r| r.slot == slot).map(|r| r.point.body())
}

/// The end of an angle's leg from `v` through `to`, an end of its line whose other end is `near`.
fn leg_end(v: [f64; 2], near: [f64; 2], to: [f64; 2]) -> [f64; 2] {
    let d = [to[0] - near[0], to[1] - near[1]];
    if (to[0] - v[0]) * d[0] + (to[1] - v[1]) * d[1] > 1e-12 { to } else { [v[0] + d[0], v[1] + d[1]] }
}

/// Resolve associative annotation inputs against current model geometry.
pub fn resolve_annotations(drawing: &Drawing, sheet: &Sheet, views: &HashMap<ViewId, Arc<ViewGeometry>>, sources: &Sources) -> (Sheet, Vec<u64>, Vec<(u64, u8)>) {
    let _ = drawing;
    let mut out = sheet.clone();
    let mut dangling = Vec::new();
    let mut lost = Vec::new();
    let mut gone = Vec::new();
    for a in &mut out.annotations {
        if a.loose {
            dangling.push(a.id);
            continue;
        }
        // A callout on an edge of its part, or on a dimension of it, where no point holds it, is lost with the part
        // (live hm0102-drw-fourA).
        if let AnnotationKind::Balloon { callout, view, .. } = &a.kind
            && !a.refs.iter().any(|r| r.slot == 0)
            && let Some(part) = callout.part.as_ref().or_else(|| measured_part(sheet, a))
            && let Some(src) = views::view_source(sheet, *view).and_then(|(key, _)| sources.get(&key))
            && !src.context.bodies.iter().any(|b| b.id == *part)
        {
            dangling.push(a.id);
            lost.push((a.id, 0));
        }
        // A number on a point nothing holds: of a line the view no longer draws there, it is lost.
        if on_lines::is_unheld(a)
            && let Some(geo) = a.kind.view().and_then(|v| views.get(&v)).filter(|g| g.frame.is_some())
        {
            let adrift = on_lines::adrift(geo, views::view_rotation(sheet, geo.id), a, &sheet.annotations);
            if !adrift.is_empty() {
                dangling.push(a.id);
                lost.extend(adrift.into_iter().map(|slot| (a.id, slot)));
            }
        }
        if a.refs.is_empty() {
            continue;
        }
        // A geometric tolerance's leaders end on model points of their own
        // views (refs slot 100 + leader); a lost one leaves the frame black
        // and turns only its leader red (live request 1625).
        if let AnnotationKind::Gdt { leaders, .. } = &mut a.kind {
            for r in a.refs.iter().filter(|r| r.slot >= 100) {
                let Some(l) = leaders.get_mut(r.slot as usize - 100) else { continue };
                let at = l.view.and_then(|v| {
                    let geo = views.get(&v).filter(|g| g.frame.is_some())?;
                    let ctx = views::view_source(sheet, v).and_then(|(key, _)| sources.get(&key))?;
                    resolve_in_view(&ctx.context, geo, &r.point)
                });
                match at {
                    Some((p, _)) => l.point = p,
                    None => {
                        l.lost = true;
                        lost.push((a.id, r.slot));
                    }
                }
            }
            continue;
        }
        let Some(view) = a.kind.view() else { continue };
        let geo = views.get(&view).filter(|g| g.frame.is_some());
        let ctx = views::view_source(sheet, view).and_then(|(key, _)| sources.get(&key)).map(|s| s.context.clone());
        let (Some(geo), Some(ctx)) = (geo, ctx) else {
            dangling.push(a.id);
            continue;
        };
        // Two thread lines of one hole: the thread designation (live request
        // 1644 d-8), unless a value is typed.
        if let (AnnotationKind::LinearDimension { override_text: None, .. }, None, [x, y, ..]) = (&a.kind, &a.format.value, a.refs.as_slice())
            && x.slot == 0
            && y.slot == 1
        {
            a.format.value = views::thread_pair_designation(&ctx, &x.point, &y.point);
        }
        let mut ok = true;
        // A max / min dimension's straight edge (slots 2, 3).
        let mut edge: [Option<[f64; 2]>; 2] = [None, None];
        // The near ends of an angle's legs (slots 3, 4).
        let mut near: [Option<[f64; 2]>; 2] = [None, None];
        let ends = |k: &AnnotationKind| if let AnnotationKind::LinearDimension { a, b, .. } = k { Some((*a, *b)) } else { None };
        let was = ends(&a.kind);
        for r in &a.refs {
            if matches!(r.point, PointRef::OnLine { at: None, .. }) {
                continue;
            }
            let Some((p, radius)) = resolve_in_view(&ctx, geo, &r.point) else {
                ok = false;
                lost.push((a.id, r.slot));
                continue;
            };
            match (&mut a.kind, r.slot) {
                (AnnotationKind::LinearDimension { a: pa, .. }, 0) => *pa = p,
                (AnnotationKind::LinearDimension { b: pb, .. }, 1) => *pb = p,
                // A wall thickness: the end on its circle (center `p`), in
                // the direction it had.
                (AnnotationKind::LinearDimension { a: x, .. }, 10) | (AnnotationKind::LinearDimension { b: x, .. }, 11) => {
                    let rad = radius.unwrap_or(0.0);
                    let d = [x[0] - p[0], x[1] - p[1]];
                    let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
                    *x = if l > 1e-12 { [p[0] + d[0] / l * rad, p[1] + d[1] / l * rad] } else { [p[0] + rad, p[1]] };
                }
                (AnnotationKind::RadialDimension { center, radius: rr, .. }, 0) => {
                    *center = p;
                    if let Some(r) = radius {
                        *rr = r;
                    }
                }
                (AnnotationKind::AngularDimension { vertex, .. }, 0) => *vertex = p,
                (AnnotationKind::AngularDimension { a: pa, .. }, 1) => *pa = p,
                (AnnotationKind::AngularDimension { b: pb, .. }, 2) => *pb = p,
                (AnnotationKind::AngularDimension { .. }, k @ (3 | 4)) => near[k as usize - 3] = Some(p),
                (AnnotationKind::Centermark { center, size, .. }, 0) => {
                    *center = p;
                    if let Some(r) = radius {
                        *size = r * 1.25;
                    }
                }
                (AnnotationKind::Centerline { a: pa, .. }, 0) => *pa = p,
                (AnnotationKind::Centerline { b: pb, .. }, 1) => *pb = p,
                (AnnotationKind::HoleCallout { center, radius: rr, .. }, 0) => {
                    *center = p;
                    if let Some(r) = radius {
                        *rr = r;
                    }
                }
                (AnnotationKind::CircleCenterline { points, .. }, k) => {
                    if let Some(x) = points.get_mut(k as usize) {
                        *x = p;
                    }
                }
                (AnnotationKind::VirtualSharp { a1: x, .. }, 0)
                | (AnnotationKind::VirtualSharp { b1: x, .. }, 1)
                | (AnnotationKind::VirtualSharp { a2: x, .. }, 2)
                | (AnnotationKind::VirtualSharp { b2: x, .. }, 3) => *x = p,
                (AnnotationKind::Balloon { anchor, .. }, 0) => *anchor = p,
                (AnnotationKind::OrdinateDimension { origin, .. }, 0) => *origin = p,
                (AnnotationKind::OrdinateDimension { point, .. }, 1) => *point = p,
                (AnnotationKind::ChamferDimension { a: x, .. }, 0)
                | (AnnotationKind::ChamferDimension { b: x, .. }, 1)
                | (AnnotationKind::ChamferDimension { c: x, .. }, 2)
                | (AnnotationKind::ChamferDimension { d: x, .. }, 3) => *x = p,
                (AnnotationKind::ArcLengthDimension { center, radius: rr, .. }, 0) => {
                    *center = p;
                    if let Some(r) = radius {
                        *rr = r;
                    }
                }
                (AnnotationKind::ArcLengthDimension { a: pa, .. }, 1) => *pa = p,
                (AnnotationKind::ArcLengthDimension { b: pb, .. }, 2) => *pb = p,
                (AnnotationKind::OrdinateGroup { origin, .. }, 0) => *origin = p,
                (AnnotationKind::OrdinateGroup { points, .. }, k) => {
                    if let Some(x) = points.get_mut(k as usize - 1) {
                        *x = p;
                    }
                }
                (AnnotationKind::MaxMinDimension { a: pa, ra, .. }, 0) => {
                    *pa = p;
                    if let (Some(r), true) = (radius, *ra > 0.0) {
                        *ra = r;
                    }
                }
                (AnnotationKind::MaxMinDimension { b: pb, rb, .. }, 1) => {
                    *pb = p;
                    if let (Some(r), true) = (radius, *rb > 0.0) {
                        *rb = r;
                    }
                }
                (AnnotationKind::MaxMinDimension { .. }, k @ (2 | 3)) => edge[k as usize - 2] = Some(p),
                (AnnotationKind::ForeshortenedRadial { center, radius: rr, .. }, 0) => {
                    *center = p;
                    if let Some(r) = radius {
                        *rr = r;
                    }
                }
                (AnnotationKind::ForeshortenedDiameter { axis, .. }, k @ (0 | 1)) => axis[k as usize] = p,
                (AnnotationKind::ForeshortenedDiameter { edge, .. }, 2) => *edge = p,
                (AnnotationKind::DatumTarget { anchor, .. }, 0) => *anchor = p,
                // The target's origin (its position dimensions measure from it).
                (AnnotationKind::DatumTarget { .. }, 1) => {
                    if let Some(o) = a.target.as_mut() {
                        o.origin = Some(p);
                    }
                }
                _ => {}
            }
        }
        if let ([Some(e0), Some(e1)], AnnotationKind::MaxMinDimension { a: pa, b: pb, b_edge, .. }) = (edge, &mut a.kind) {
            *pb = foot_on_line(*pa, e0, e1);
            *b_edge = Some([e0, e1]);
        }
        for r in a.refs.iter().filter(|r| matches!(r.point, PointRef::OnLine { at: None, .. })) {
            let AnnotationKind::LinearDimension { a: pa, b: pb, .. } = &mut a.kind else { continue };
            let (end, from) = if r.slot == 0 { (pa, *pb) } else { (pb, *pa) };
            match on_lines::foot(&ctx, geo, &r.point, from) {
                Some(p) => *end = p,
                None => {
                    ok = false;
                    lost.push((a.id, r.slot));
                }
            }
        }
        if let ([Some(n1), Some(n2)], AnnotationKind::AngularDimension { vertex, a: pa, b: pb, .. }) = (near, &mut a.kind) {
            match AnnotationKind::line_intersection(n1, *pa, n2, *pb) {
                Some(v) => {
                    (*pa, *pb) = (leg_end(v, n1, *pa), leg_end(v, n2, *pb));
                    *vertex = v;
                }
                None => {
                    ok = false;
                    lost.extend([(a.id, 1), (a.id, 2)]);
                }
            }
        }
        // Both ends of a dimension on one corner now: what it measured is gone (never a 0).
        let apart = |(p, q): ([f64; 2], [f64; 2])| (p[0] - q[0]).hypot(p[1] - q[1]) > 1e-9;
        if ok && was.is_some_and(apart) && !ends(&a.kind).is_some_and(apart) {
            ok = false;
            lost.extend([(a.id, 0), (a.id, 1)]);
            if let (AnnotationKind::LinearDimension { a: p, b: q, .. }, Some(was)) = (&mut a.kind, was) {
                (*p, *q) = was;
            }
        }
        if !ok && !dangling.contains(&a.id) {
            // A centermark doesn't dangle: it goes with its circle and comes
            // back with it (live request 1625).
            if matches!(a.kind, AnnotationKind::Centermark { .. }) {
                gone.push(a.id);
            } else {
                dangling.push(a.id);
            }
        }
    }
    if !gone.is_empty() {
        out.annotations.retain(|a| !gone.contains(&a.id));
        lost.retain(|(id, _)| !gone.contains(id));
    }
    // A datum target its distances from the origin put off the model is
    // drawn red (live 1699: orange-red), as is one in Angle mode whose
    // origin isn't an arc or circle center.
    for a in &out.annotations {
        if let (AnnotationKind::DatumTarget { .. }, Some(o)) = (&a.kind, a.target.as_deref())
            && o.angular
            && o.origin.is_some()
            && !matches!(o.origin_ref, Some(super::PointRef::Center { .. }))
            && !dangling.contains(&a.id)
        {
            dangling.push(a.id);
            continue;
        }
        if let AnnotationKind::DatumTarget { view, anchor, .. } = &a.kind
            && a.target.as_ref().is_some_and(|o| o.origin.is_some())
            && !a.refs.iter().any(|r| r.slot == 0)
            && !dangling.contains(&a.id)
            && let Some(frame) = views.get(view).and_then(|g| g.frame)
            && let Some(src) = views::view_source(sheet, *view).and_then(|(key, _)| sources.get(&key))
            && views::body_under(src, &frame, *anchor, 1e-5).is_none()
        {
            dangling.push(a.id);
        }
    }
    (out, dangling, lost)
}

/// A section's automatic hatch spacing (mm), one for the view (live 2231, "dx (00:52)"): the diagonal of the sheet box
/// around its hatched regions, ÷ 9 for one region, ÷ 13 for several; a spline boundary's box is its control points'
/// (`poles`).
pub fn auto_hatch_spacing(segments: &[[[f64; 2]; 2]], poles: &[[f64; 2]]) -> f64 {
    let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    for p in segments.iter().flatten().chain(poles) {
        lo = [lo[0].min(p[0]), lo[1].min(p[1])];
        hi = [hi[0].max(p[0]), hi[1].max(p[1])];
    }
    let k = if hatch_region_count(segments) > 1 { 13.0 } else { 9.0 };
    ((hi[0] - lo[0]).hypot(hi[1] - lo[1]) / k).max(0.3)
}

/// Each part's hatch in a section through several, given its part (`part_order`; None: a part of its own): whether its
/// lines turn 90 degrees (135 instead of 45), and its spacing factor. Live dx hatch-1122: the angles follow the set of
/// parts, not the insert order, the instances or the sheet: the part made last in its Part Studio turned, then not / turned
/// going back through the order; a part's copies alternate from not turned, the turned ones at 0.7 x the spacing (dx
/// hatch5-1122 B4; a section with copies of several parts gives other angles, B3 / B5, not modelled).
pub fn section_part_hatches(parts: &[Option<(u64, usize)>]) -> Vec<(bool, f64)> {
    let keys: Vec<(u64, usize)> = parts.iter().enumerate().map(|(i, p)| p.unwrap_or((u64::MAX, i))).collect();
    let mut distinct = keys.clone();
    distinct.sort();
    distinct.dedup();
    keys.iter().enumerate().map(|(i, k)| {
        let copy = keys[..i].iter().filter(|x| *x == k).count();
        if copy > 0 || keys[i + 1..].contains(k) {
            return if copy % 2 == 1 { (true, 0.7) } else { (false, 1.0) };
        }
        let rank = distinct.iter().position(|d| d == k).unwrap_or(0);
        ((distinct.len() - 1 - rank).is_multiple_of(2), 1.0)
    }).collect()
}

/// The regions a cut's boundary `segments` encloses: its loops (split where two touch, an aligned section's legs at
/// their fold) that no other loop holds, or an even number do (holes don't count).
fn hatch_region_count(segments: &[[[f64; 2]; 2]]) -> usize {
    let Some(loops) = super::cad_layers::chain_loops(segments, 1e-6) else { return 0 };
    let loops: Vec<Vec<[f64; 2]>> = loops.iter().flat_map(|l| super::cad_layers::split_at_touches(l, 1e-6)).collect();
    (0..loops.len()).filter(|&i| (0..loops.len()).filter(|&j| j != i && views::point_in_polygon(loops[i][0], &loops[j])).count() % 2 == 0).count()
}

/// 45-degree hatch lines (sheet coordinates) inside the region bounded by
/// `segments` (even-odd rule), `spacing` mm apart.
pub fn hatch(segments: &[[[f64; 2]; 2]], spacing: f64) -> Vec<[[f64; 2]; 2]> {
    if segments.is_empty() || spacing <= 0.0 {
        return vec![];
    }
    let s2 = std::f64::consts::FRAC_1_SQRT_2;
    // w: coordinate across the hatch lines; t: along them.
    let w = |p: [f64; 2]| (-p[0] + p[1]) * s2;
    let t = |p: [f64; 2]| (p[0] + p[1]) * s2;
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for s in segments {
        for p in s {
            lo = lo.min(w(*p));
            hi = hi.max(w(*p));
        }
    }
    let mut out = Vec::new();
    let k0 = (lo / spacing).ceil() as i64;
    let k1 = (hi / spacing).floor() as i64;
    if k1 - k0 > 20000 {
        return out;
    }
    let mut ts: Vec<f64> = Vec::new();
    for k in k0..=k1 {
        let wl = k as f64 * spacing + spacing * 0.5;
        ts.clear();
        for s in segments {
            let (wa, wb) = (w(s[0]), w(s[1]));
            if (wa <= wl) != (wb <= wl) {
                let f = (wl - wa) / (wb - wa);
                ts.push(t(s[0]) + (t(s[1]) - t(s[0])) * f);
            }
        }
        ts.sort_by(f64::total_cmp);
        for pair in ts.as_chunks::<2>().0 {
            let to_xy = |tt: f64| [(tt - wl) * s2, (tt + wl) * s2];
            out.push([to_xy(pair[0]), to_xy(pair[1])]);
        }
    }
    out
}

/// [`hatch`] with its lines at 135 degrees.
pub fn hatch_flipped(segments: &[[[f64; 2]; 2]], spacing: f64) -> Vec<[[f64; 2]; 2]> {
    let m = |p: [f64; 2]| [-p[0], p[1]];
    let mirrored: Vec<[[f64; 2]; 2]> = segments.iter().map(|s| [m(s[0]), m(s[1])]).collect();
    hatch(&mirrored, spacing).into_iter().map(|l| [m(l[0]), m(l[1])]).collect()
}

fn circle_points(c: [f64; 2], r: f64, n: usize) -> Vec<[f64; 2]> {
    (0..n)
        .map(|i| {
            let t = i as f64 / n as f64 * std::f64::consts::TAU;
            [c[0] + r * t.cos(), c[1] + r * t.sin()]
        })
        .collect()
}

/// One section hatch line `l` (unbroken sheet coordinates): clipped to a
/// detail's profile, the crop, and mapped through the view's breaks.
/// Drawing properties › Views pen `pen` on `lines`, each run with its own
/// line type's dashes.
fn pen_lines(g: &mut SheetGeometry, lines: std::ops::Range<usize>, pen: &super::PenProps) {
    let mut start = lines.start;
    while start < lines.end {
        let st = g.lines[start].style;
        let end = (start..lines.end).find(|&k| g.lines[k].style != st).unwrap_or(lines.end);
        g.pens.push(super::sheet::PenSpan { centered: false, lines: start..end, width_mm: pen.thickness, dashes: st.dashes().to_vec() });
        start = end;
    }
}

/// Colour `rgb` on the lines and fills added since `m` (not the texts).
fn color_lines_since(g: &mut SheetGeometry, m: super::sheet::GeomMark, rgb: Option<[u8; 3]>) {
    let Some(rgb) = rgb else { return };
    let span = super::sheet::ColorSpan { lines: m.0..g.lines.len(), texts: 0..0, fills: m.2..g.fills.len(), rgb };
    if !(span.lines.is_empty() && span.fills.is_empty()) {
        g.colors.push(span);
    }
}

/// A label's font and colour on the texts from `t0`.
fn label_since(g: &mut SheetGeometry, t0: usize, label: &super::LabelProps) {
    if t0 >= g.texts.len() {
        return;
    }
    if let Some(font) = label.font.clone() {
        g.fonts.push(super::sheet::FontSpan { texts: t0..g.texts.len(), font });
    }
    if let Some(rgb) = label.color {
        g.colors.push(super::sheet::ColorSpan { lines: 0..0, texts: t0..g.texts.len(), fills: 0..0, rgb });
    }
}

/// What section hatching keeps clear of (live request 1684): the views'
/// dimensions, their values' boxes + 1 mm (rounded corners) and their lines
/// + 1.06 mm (sheet mm). Notes and view labels don't cut the hatch.
#[derive(Default)]
struct HatchClear {
    boxes: Vec<[[f64; 2]; 4]>,
    segs: Vec<[[f64; 2]; 2]>,
    /// Their overall extent (expanded), for a quick miss.
    bounds: Option<([f64; 2], [f64; 2])>,
}

impl HatchClear {
    /// The dimensions of `resolved` laid out as the sheet will draw them.
    fn of(resolved: &Sheet, env: &Env, w: f64, h: f64) -> HatchClear {
        let dims: Vec<Annotation> = resolved.annotations.iter().filter(|a| a.kind.is_dimension()).cloned().collect();
        if dims.is_empty() {
            return HatchClear::default();
        }
        let only = Sheet { annotations: dims, ..resolved.clone() };
        let mut g = SheetGeometry::new(w, h);
        g.add_annotations(&only, env);
        let boxes: Vec<[[f64; 2]; 4]> = g.texts.iter().filter(|t| !t.text.trim().is_empty()).map(super::font::text_box).collect();
        let segs: Vec<[[f64; 2]; 2]> = g.lines.iter().flat_map(|l| l.points.windows(2).map(|w| [w[0], w[1]]).collect::<Vec<_>>()).collect();
        let pts = boxes.iter().flatten().chain(segs.iter().flatten());
        let bounds = pts.fold(None, |acc: Option<([f64; 2], [f64; 2])>, p| {
            Some(match acc {
                None => (*p, *p),
                Some((lo, hi)) => ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])]),
            })
        });
        let bounds = bounds.map(|(lo, hi)| ([lo[0] - 1.1, lo[1] - 1.1], [hi[0] + 1.1, hi[1] + 1.1]));
        HatchClear { boxes, segs, bounds }
    }

    fn inside(&self, p: [f64; 2]) -> bool {
        self.segs.iter().any(|s| views::dist_to_segment(p, s[0], s[1]) <= 1.06)
            || self.boxes.iter().any(|b| views::point_in_polygon(p, b) || (0..4).any(|i| views::dist_to_segment(p, b[i], b[(i + 1) % 4]) <= 1.0))
    }

    /// The parts of hatch line `pts` (sheet mm) outside.
    fn cut(&self, pts: Vec<[f64; 2]>) -> Vec<Vec<[f64; 2]>> {
        let Some((lo, hi)) = self.bounds else { return vec![pts] };
        if pts.len() != 2 {
            return vec![pts];
        }
        let (a, b) = (pts[0], pts[1]);
        if a[0].max(b[0]) < lo[0] || a[0].min(b[0]) > hi[0] || a[1].max(b[1]) < lo[1] || a[1].min(b[1]) > hi[1] {
            return vec![pts];
        }
        let at = |t: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        let n = (((b[0] - a[0]).hypot(b[1] - a[1]) / 0.2).ceil() as usize).clamp(1, 4000);
        let ins: Vec<bool> = (0..=n).map(|i| self.inside(at(i as f64 / n as f64))).collect();
        if !ins.iter().any(|x| *x) {
            return vec![pts];
        }
        // The crossing between two samples, by halving.
        let edge = |mut t0: f64, mut t1: f64, from_in: bool| {
            for _ in 0..12 {
                let m = (t0 + t1) / 2.0;
                if self.inside(at(m)) == from_in {
                    t0 = m;
                } else {
                    t1 = m;
                }
            }
            (t0 + t1) / 2.0
        };
        let mut out = Vec::new();
        let mut start = (!ins[0]).then_some(0.0);
        for i in 1..=n {
            let (t0, t1) = ((i - 1) as f64 / n as f64, i as f64 / n as f64);
            match (ins[i - 1], ins[i]) {
                (false, true) => {
                    let e = edge(t0, t1, false);
                    if let Some(s) = start.take()
                        && e - s > 1e-9
                    {
                        out.push(vec![at(s), at(e)]);
                    }
                }
                (true, false) => start = Some(edge(t0, t1, true)),
                _ => {}
            }
        }
        if let Some(s) = start
            && 1.0 - s > 1e-9
        {
            out.push(vec![at(s), b]);
        }
        out
    }
}

fn push_hatch_line(g: &mut SheetGeometry, pl: &ViewPlacement, geo: &ViewGeometry, l: [[f64; 2]; 2], pick: u32, clear: &HatchClear) {
    let ub = pl.unbroken();
    let mut pieces = vec![vec![ub.to_view(l[0]), ub.to_view(l[1])]];
    if let Some(poly) = &geo.clip_poly {
        pieces = pieces.into_iter().flat_map(|p| views::clip_polyline_polygon(&p, poly)).collect();
    } else if let Some((c, r)) = geo.clip {
        pieces = pieces.into_iter().flat_map(|p| views::clip_polyline_circle(&p, c, r)).collect();
    }
    if let Some(crop) = &geo.crop {
        pieces = pieces.into_iter().flat_map(|p| views::clip_to_crop(&p, crop)).collect();
    }
    for p in pieces {
        for q in map_polyline(pl, &p).into_iter().flat_map(|q| clear.cut(q)) {
            g.lines.push(Polyline2 { points: q, style: LineStyle::Thin, closed: false, pick });
        }
    }
}

/// Pieces of a view-coordinate polyline outside the view's break bands,
/// mapped to the sheet.
fn map_polyline(pl: &ViewPlacement, pts: &[[f64; 2]]) -> Vec<Vec<[f64; 2]>> {
    let mut pieces = vec![pts.to_vec()];
    for br in pl.breaks() {
        pieces = pieces.into_iter().flat_map(|p| views::clip_polyline_band(&p, br.axis as usize, br.a, br.b)).collect();
    }
    pieces.into_iter().map(|p| p.into_iter().map(|q| pl.to_sheet(q)).collect()).collect()
}

/// Mass (kg) of the part the sheet's first base view shows: its override,
/// else from its material's density.
fn part_mass(drawing: &Drawing, sheet: &Sheet, sources: &Sources) -> Option<f64> {
    let base = reference_view(drawing, sheet)?;
    let (k, body) = views::SourceKey::of_view(base)?;
    let src = sources.get(&k)?;
    // An assembly: its override, else the sum of its parts.
    if src.assembly && body.is_none() {
        if let Some(m) = src.own.as_ref().and_then(|o| o.mass_override) {
            return Some(m);
        }
        // As its BOM: none while a part has none, and a subassembly's override for all its parts.
        let mut weighed = Vec::new();
        let mut total = 0.0;
        for p in &src.parts {
            total += match &p.within {
                Some((sub, _)) if weighed.contains(&sub) => continue,
                Some((sub, m)) => {
                    weighed.push(sub);
                    *m
                }
                None => one_part_mass(src, p)?,
            };
        }
        return (!src.parts.is_empty()).then_some(total);
    }
    one_part_mass(src, src.part(body.as_ref())?)
}

/// A part's mass (kg): its override, else its volume by its material.
fn one_part_mass(src: &views::SourceModel, info: &views::PartInfo) -> Option<f64> {
    info.mass_override.or_else(|| crate::regen::measure::mass_properties(&src.context, std::slice::from_ref(info.body.as_ref()?), &|_| info.density)?.mass)
}

fn mass_text(drawing: &Drawing, kg: f64) -> String {
    if drawing.units_mm { format!("{kg:.3} kg") } else { format!("{:.3} lb", kg / 0.453_592_37) }
}

/// The view whose part the sheet's title block describes: its first base view
/// (else the drawing's); none when Sheet properties › Reference is Unassigned.
fn reference_view<'a>(drawing: &'a Drawing, sheet: &'a Sheet) -> Option<&'a super::DrawingView> {
    if sheet.reference_unassigned {
        return None;
    }
    sheet.views.iter().chain(drawing.sheets.iter().flat_map(|s| s.views.iter())).find(|v| matches!(v.kind, ViewKind::Base { .. }))
}

/// A detail view's own border (live: 4 plot units, DXF lineweight 15).
const DETAIL_BORDER_PEN_MM: f64 = 0.15;

/// Annotation lines' pens (live's PDF: dimension and leader lines, GD&T
/// frames and drawn centerlines at 0.13 mm, 3 plot units), placed before the
/// annotations' own pens so those still win.
fn annotation_pens(g: &mut SheetGeometry, from: usize, at: usize, p: &super::DrawingProps) {
    const ANNOTATION_PEN_MM: f64 = 0.13;
    let pen = |style: LineStyle| match style {
        LineStyle::Thin => Some((ANNOTATION_PEN_MM, Vec::new())),
        LineStyle::Centerline => Some((p.view_tab.centerline_thickness, style.dashes().iter().map(|d| d * p.view_tab.centerline_dashes.max(0.01)).collect())),
        _ => None,
    };
    let mut spans: Vec<super::sheet::PenSpan> = Vec::new();
    for i in from..g.lines.len() {
        let Some((width_mm, dashes)) = pen(g.lines[i].style) else { continue };
        match spans.last_mut() {
            Some(s) if s.lines.end == i && s.width_mm == width_mm && s.dashes == dashes => s.lines.end = i + 1,
            _ => spans.push(super::sheet::PenSpan { centered: false, lines: i..i + 1, width_mm, dashes }),
        }
    }
    g.pens.splice(at..at, spans);
}

/// Lines moved to a format layer take its thickness too (Drawing properties ›
/// Formats; their dashes kept; S19).
fn format_layer_pens(g: &mut SheetGeometry, lines: std::ops::Range<usize>, layer: SheetLayer, p: &super::DrawingProps) {
    let Some(width_mm) = layer.thickness(p) else { return };
    for i in lines {
        let dashes = g.lines[i].style.dashes().to_vec();
        g.pens.push(super::sheet::PenSpan { centered: false, lines: i..i + 1, width_mm, dashes });
    }
}

/// A broken-out section's jog lines for export (live drw-broken-out-section's DXF): where a spline profile bounds the
/// section (its hatch), one SECTION_JOG_LINES spline per piece of each span between the profile's points; the view's
/// edges along the profile (the cut's walls seen edge-on) go into them, not written on their own.
fn broken_out_jog_lines(g: &mut SheetGeometry, pl: &ViewPlacement, v: &super::DrawingView, hatches_from: usize) {
    let Some(r) = g.view_edges.iter().rev().find(|(id, _)| *id == v.id).map(|(_, r)| r.clone()) else { return };
    let mid = |a: [f64; 2], b: [f64; 2]| [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
    let hatch: Vec<[[f64; 2]; 2]> = g.hatches[hatches_from..].iter().flat_map(|h| h.loops.iter()).flat_map(|lp| (0..lp.len()).map(move |k| [lp[k], lp[(k + 1) % lp.len()]])).collect();
    let mut walls: Vec<usize> = Vec::new();
    let mut pieces: Vec<Vec<[f64; 2]>> = Vec::new();
    for b in v.broken_out.iter().filter(|b| b.spline && b.profile.len() >= 3) {
        let outline = views::broken_out_outline(b);
        let n = outline.len();
        let sheet: Vec<[f64; 2]> = outline.iter().map(|p| pl.to_sheet(*p)).collect();
        let segs: Vec<[[f64; 2]; 2]> = (0..n).map(|k| [sheet[k], sheet[(k + 1) % n]]).collect();
        let on_profile = |p: [f64; 2]| segs.iter().any(|s| to_segment(p, *s) < 1e-3);
        let along = |l: &Polyline2| l.points.len() >= 2 && l.points.iter().all(|p| on_profile(*p)) && l.points.windows(2).all(|w| on_profile(mid(w[0], w[1])));
        walls.extend(r.clone().filter(|&i| g.lines[i].style == LineStyle::Visible && along(&g.lines[i])));
        pieces.extend(broken_out_pieces(pl, b, &hatch));
    }
    if pieces.is_empty() {
        return;
    }
    // Each wall line into the piece it lies on. One on no piece (the profile over a hole at the depth: no section
    // there) isn't drawn: live's PDF has the jog only over material.
    let curves: Vec<Vec<[f64; 2]>> = pieces.iter().map(|p| bezier_points(p, 16)).collect();
    let mut members: Vec<Vec<usize>> = vec![Vec::new(); pieces.len()];
    for &i in &walls {
        let m = mid(g.lines[i].points[0], g.lines[i].points[g.lines[i].points.len() - 1]);
        let d = |k: &usize| curves[*k].windows(2).map(|w| to_segment(m, [w[0], w[1]])).fold(f64::INFINITY, f64::min);
        let Some(k) = (0..pieces.len()).min_by(|a, b| d(a).total_cmp(&d(b))).filter(|k| d(k) < 0.05) else {
            g.lines[i].points.clear();
            continue;
        };
        members[k].push(i);
        g.cad.push(super::cad_layers::CadSpan { lines: i..i + 1, texts: 0..0, fills: 0..0, layer: CadLayer::SectionJogLines });
    }
    for (p, m) in pieces.into_iter().zip(members) {
        if !m.is_empty() {
            g.add_cad_open_spline(&m, p);
        }
    }
}

/// The distance from `p` to segment `s`.
fn to_segment(p: [f64; 2], s: [[f64; 2]; 2]) -> f64 {
    let (d, e) = ([s[1][0] - s[0][0], s[1][1] - s[0][1]], [p[0] - s[0][0], p[1] - s[0][1]]);
    let t = ((e[0] * d[0] + e[1] * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-30)).clamp(0.0, 1.0);
    (e[0] - t * d[0]).hypot(e[1] - t * d[1])
}

/// A spline broken-out profile's pieces over the section's boundary `hatch` (sheet segments), each a cubic's poles on
/// the sheet (live: 4 poles a piece): per span (16 segments between two of the profile's points), the runs of its
/// chords over the boundary, each run's ends where the boundary leaves the chord.
fn broken_out_pieces(pl: &ViewPlacement, b: &super::BrokenOut, hatch: &[[[f64; 2]; 2]]) -> Vec<Vec<[f64; 2]>> {
    let mid = |a: [f64; 2], b: [f64; 2]| [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
    let outline = views::broken_out_outline(b);
    let n = outline.len();
    let sheet: Vec<[f64; 2]> = outline.iter().map(|p| pl.to_sheet(*p)).collect();
    let segs: Vec<[[f64; 2]; 2]> = (0..n).map(|k| [sheet[k], sheet[(k + 1) % n]]).collect();
    let poles = super::cad_objects::closed_spline_poles(&b.profile, super::cad_objects::SplineKnots::Centripetal);
    let spans = poles.len().saturating_sub(1) / 3;
    if spans == 0 || n < spans {
        return Vec::new();
    }
    let per = n / spans;
    let hatch_vertices: Vec<[f64; 2]> = hatch.iter().map(|h| h[0]).collect();
    let bounding = |s: &[[f64; 2]; 2]| hatch.iter().any(|h| to_segment(mid(s[0], s[1]), *h) < 1e-2);
    // Where along chord `s` (0..1) a hatch vertex lies inside it, nearest `from`'s end.
    let leave = |s: &[[f64; 2]; 2], from_start: bool| {
        let len2 = (s[1][0] - s[0][0]).powi(2) + (s[1][1] - s[0][1]).powi(2);
        let fs: Vec<f64> = hatch_vertices
            .iter()
            .filter(|v| to_segment(**v, *s) < 1e-2)
            .map(|v| (((v[0] - s[0][0]) * (s[1][0] - s[0][0]) + (v[1] - s[0][1]) * (s[1][1] - s[0][1])) / len2.max(1e-30)).clamp(0.0, 1.0))
            .filter(|f| *f > 1e-6 && *f < 1.0 - 1e-6)
            .collect();
        if from_start { fs.iter().cloned().fold(None, |a: Option<f64>, f| Some(a.map_or(f, |a| a.min(f)))) } else { fs.iter().cloned().fold(None, |a: Option<f64>, f| Some(a.map_or(f, |a| a.max(f)))) }
    };
    let mut pieces = Vec::new();
    for span in 0..spans {
        let bez: [[f64; 2]; 4] = [0, 1, 2, 3].map(|j| pl.to_sheet(poles[3 * span + j]));
        let step = 1.0 / per as f64;
        let chords = &segs[span * per..(span + 1) * per];
        let mut start: Option<f64> = None;
        for (k, s) in chords.iter().enumerate() {
            match (bounding(s), start) {
                // It starts where the hatch's boundary meets this chord (else at its start).
                (true, None) => start = Some((k as f64 + leave(s, true).filter(|_| k == 0 || !bounding(&chords[k - 1])).unwrap_or(0.0)) * step),
                // It ended on the chord before, where the boundary left it.
                (false, Some(a)) => {
                    pieces.push(bezier_sub(&bez, a, (k as f64 - 1.0 + leave(&chords[k - 1], false).unwrap_or(1.0)) * step));
                    start = None;
                }
                _ => {}
            }
        }
        if let Some(a) = start {
            pieces.push(bezier_sub(&bez, a, 1.0));
        }
    }
    pieces
}

/// `k + 1` points along the cubic Bézier of `poles` (fewer than 4: the poles).
fn bezier_points(poles: &[[f64; 2]], k: usize) -> Vec<[f64; 2]> {
    let [a, b, c, d] = poles else { return poles.to_vec() };
    (0..=k).map(|s| s as f64 / k as f64).map(|t| {
        let w = [(1.0 - t).powi(3), 3.0 * t * (1.0 - t).powi(2), 3.0 * t * t * (1.0 - t), t * t * t];
        [w[0] * a[0] + w[1] * b[0] + w[2] * c[0] + w[3] * d[0], w[0] * a[1] + w[1] * b[1] + w[2] * c[1] + w[3] * d[1]]
    }).collect()
}

/// A cubic Bézier's poles over `t0..t1` of it (de Casteljau).
fn bezier_sub(b: &[[f64; 2]; 4], t0: f64, t1: f64) -> Vec<[f64; 2]> {
    let lerp = |a: [f64; 2], c: [f64; 2], t: f64| [a[0] + (c[0] - a[0]) * t, a[1] + (c[1] - a[1]) * t];
    // Split at t: the right part's poles.
    let right = |b: [[f64; 2]; 4], t: f64| {
        let (ab, bc, cd) = (lerp(b[0], b[1], t), lerp(b[1], b[2], t), lerp(b[2], b[3], t));
        let (abc, bcd) = (lerp(ab, bc, t), lerp(bc, cd, t));
        [lerp(abc, bcd, t), bcd, cd, b[3]]
    };
    let left = |b: [[f64; 2]; 4], t: f64| {
        let (ab, bc, cd) = (lerp(b[0], b[1], t), lerp(b[1], b[2], t), lerp(b[2], b[3], t));
        let (abc, bcd) = (lerp(ab, bc, t), lerp(bc, cd, t));
        [b[0], ab, abc, lerp(abc, bcd, t)]
    };
    let r = right(*b, t0);
    let s = if t0 < 1.0 { (t1 - t0) / (1.0 - t0) } else { 1.0 };
    left(r, s.clamp(0.0, 1.0)).to_vec()
}

/// Export layers (lines, texts) of an annotation's elements.
fn annotation_cad_layers(k: &AnnotationKind) -> (CadLayer, CadLayer) {
    use AnnotationKind as A;
    match k {
        A::Centermark { .. } => (CadLayer::Centermarks, CadLayer::Centermarks),
        A::Centerline { .. } | A::CircleCenterline { .. } => (CadLayer::Centerlines, CadLayer::Centerlines),
        A::VirtualSharp { .. } => (CadLayer::VirtualSharps, CadLayer::VirtualSharps),
        // Live drw2-k-dxf2018: a note's leader goes with its text; hole
        // callout, GD&T, datum, surface finish and weld leaders and symbol
        // lines on ANNOTATION_LINES.
        A::Balloon { .. } | A::HoleCallout { .. } | A::RevisionCallout { .. } | A::Gdt { .. } | A::Datum { .. } | A::SurfaceFinish { .. } | A::Weld { .. } | A::EdgeCondition { .. } => (CadLayer::AnnotationLines, CadLayer::AnnotationText),
        _ => (CadLayer::AnnotationText, CadLayer::AnnotationText),
    }
}

/// Lookup of property fields for a sheet.
pub fn field_value(drawing: &Drawing, si: usize, info: &SheetInfo, sources: &Sources, key: &str) -> Option<String> {
    let sheet = drawing.sheets.get(si)?;
    // Part shown by the sheet's reference view.
    let part = || {
        let base = reference_view(drawing, sheet)?;
        let (k, part) = views::SourceKey::of_view(base)?;
        let src = sources.get(&k)?;
        // An assembly view shows the assembly's own Properties (its part
        // number, not its first part's; qa5 D4).
        let p = if src.assembly && part.is_none() { src.own.clone() } else { src.part(part.as_ref()).cloned() };
        Some((src.name.clone(), p, src.assembly))
    };
    Some(match key {
        "part.name" => part().map(|(n, p, asm)| if asm { n } else { p.map(|p| p.name).unwrap_or_default() }).unwrap_or_default(),
        // An assembly has none of its own: "N/A" (live hm1228-drw-massnone).
        "part.material" => part().map(|(_, p, asm)| match p.map(|p| p.material).unwrap_or_default() {
            m if asm && m.is_empty() => "N/A".into(),
            m => m,
        }).unwrap_or_default(),
        "model.name" => part().map(|(n, _, _)| n).unwrap_or_default(),
        "doc.name" => info.doc_name.clone(),
        "user.name" => drawing.drawn_by.as_deref().unwrap_or(&info.user_name).to_uppercase(),
        // Release approver / date and the drawing's three title lines: empty
        // until set (the title block shows its "----" placeholders, live
        // drawing/156, 164).
        "release.approver" | "release.date" => String::new(),
        "drawing.title1" => drawing.meta.title1.clone(),
        "drawing.title2" => drawing.meta.title2.clone(),
        "drawing.title3" => drawing.meta.title3.clone(),
        "drawing.name" => info.drawing_name.clone(),
        // Who / when (the local user, today), as Onshape's drawn / changed by.
        "drawing.drawn_by" => drawing.drawn_by.as_deref().unwrap_or(&info.user_name).to_uppercase(),
        "drawing.changed_by" => info.user_name.to_uppercase(),
        // Live: MM/DD/YYYY in ANSI drawings ("11/03/2026", 1857), ISO dates otherwise.
        // Date drawn: when the drawing was made (older drawings: today).
        "drawing.date_drawn" | "drawing.changed_date" => {
            let day = if key == "drawing.date_drawn" { drawing.meta.created.clone().unwrap_or_else(format::today) } else { format::today() };
            if sheet.title_style == super::TitleBlockStyle::Ansi { format::field_format(&day, "mm/dd/yyyy") } else { day }
        }
        // Release / metadata properties with no value yet: "----".
        // An unreleased drawing is "In progress" (as parts, `ItemMeta::state`).
        "drawing.state" => crate::partstudio::RELEASE_STATES[0].to_string(),
        "drawing.category" => "Noshape Drawing".into(),
        "drawing.not_revision_managed" => "False".into(),
        "drawing.description" => drawing.meta.description.clone(),
        "drawing.number" => drawing.meta.number.clone(),
        // Live: an unset revision reads "-", a placeholder (not in its PDF,
        // samples/tpl-ANSI_A_INCH.pdf; in its DXF).
        "drawing.revision" if drawing.meta.revision.is_empty() => if drawing.props.hide_placeholder { String::new() } else { "-".into() },
        "drawing.revision" => drawing.meta.revision.clone(),
        "drawing.revision_description" => String::new(),
        "drawing.inspection_count" => drawing.sheets.iter().flat_map(|s| s.annotations.iter()).filter(|a| a.inspection.is_some()).count().to_string(),
        // Live: 3 decimals in the drawing's mass unit ("0.052 LB"); "----"
        // without a material.
        "part.mass" => part_mass(drawing, sheet, sources).map(|m| mass_text(drawing, m)).unwrap_or_default(),
        "part.category" => part().map(|(_, _, asm)| if asm { "Noshape Assembly" } else { "Noshape Part" }.to_string()).unwrap_or_default(),
        "part.subassembly_bom" => String::new(),
        "sheet.name" => sheet.name.clone(),
        "sheet.number" => (si + 1).to_string(),
        "sheet.count" => drawing.sheets.len().to_string(),
        "sheet.scale" => if sheet.views.is_empty() && !sheet.scale_shown { String::new() } else { super::sheet::scale_text(sheet.scale, sheet.scale_text.as_deref()) },
        "sheet.size" => sheet.size.label().to_string(),
        "date" => format::today(),
        "units" => if drawing.units_mm { "mm".into() } else { "in".into() },
        // Custom properties (drawing.md A15): the sheet's part's, the drawing's.
        k if k.starts_with(format::PART_CUSTOM) => {
            let name = &k[format::PART_CUSTOM.len()..];
            part().and_then(|(_, p, _)| p).and_then(|p| p.meta.custom.get(name).cloned()).unwrap_or_default()
        }
        k if k.starts_with(format::DRAWING_CUSTOM) => drawing.meta.item.custom.get(&k[format::DRAWING_CUSTOM.len()..]).cloned().unwrap_or_default(),
        // Sheet reference properties from the part's Properties.
        k if format::is_sheet_ref_field(k) => part().and_then(|(_, p, _)| p).and_then(|p| part_property(&p, k)).unwrap_or_default(),
        _ => return None,
    })
}

/// A part's own property by its field key, as its Properties hold it. None for the keys that need more than the part
/// (name, material and category, which an assembly shows its own way, and mass).
fn part_property(p: &views::PartInfo, key: &str) -> Option<String> {
    let yes_no = |b: bool| if b { "True" } else { "False" }.to_string();
    let text = |t: &Option<String>| t.clone().unwrap_or_default();
    Some(match key {
        "part.number" => p.number.clone(),
        "part.description" => p.description.clone(),
        // Live (drw2 10-21 h): an unset revision reads "-".
        "part.revision" if p.revision.is_empty() => "-".into(),
        "part.revision" => p.revision.clone(),
        "part.state" => p.meta.state().to_string(),
        "part.vendor" => text(&p.meta.vendor),
        "part.project" => text(&p.meta.project),
        "part.product_line" => text(&p.meta.product_line),
        "part.title1" => text(&p.meta.title1),
        "part.title2" => text(&p.meta.title2),
        "part.title3" => text(&p.meta.title3),
        "part.not_revision_managed" => yes_no(p.meta.not_revision_managed),
        "part.exclude_from_bom" => yes_no(p.meta.exclude_from_bom),
        "part.unit_of_measure" => p.meta.unit_of_measure.clone().unwrap_or_else(|| "Each".into()),
        "part.tessellation" => p.tessellation.unwrap_or(crate::partstudio::TessQuality::Auto).label().to_string(),
        _ => return None,
    })
}

/// Onshape-style hole / thread callout text for the hole a callout points
/// at: "2X ⌀6.6 THRU", "⌴⌀11 ↧6.5", "⌵⌀12.4 X 90.0°", tapped "⌀5 ↧12" over
/// "M6x1.0 ↧10".
pub fn hole_callout_lines(drawing: &Drawing, sheet: &Sheet, sources: &Sources, a: &Annotation) -> Option<Vec<String>> {
    hole_callout_marked(drawing, sheet, sources, a).map(|lines| lines.iter().map(|l| format::flatten_stacked(l)).collect())
}

/// The text an annotation shows, for the inspection lists: a hole callout's lines, a note's text with its properties
/// filled in.
pub fn shown_text(drawing: &Drawing, si: usize, sources: &Sources, info: &SheetInfo, a: &Annotation) -> Option<Vec<String>> {
    match &a.kind {
        AnnotationKind::HoleCallout { .. } => hole_callout_lines(drawing, drawing.sheets.get(si)?, sources, a),
        AnnotationKind::Note { text, style, .. } => {
            let placeholder = if drawing.props.hide_placeholder { "" } else { "----" };
            let text = format::text_codes(&format::expand_fields_with(text, &|k| field_value(drawing, si, info, sources, k), placeholder));
            // A list's lines after their designators (live export-1119: "1.\t7").
            Some(text.lines().enumerate().map(|(i, l)| if style.list == super::note::NoteList::None { l.to_string() } else { format!("{}\t{l}", style.list.designator(i)) }).collect())
        }
        _ => None,
    }
}

/// A callout's text with its properties filled in (its part's BOM item: "1"): the Callout dialog's centre box once
/// the anchor is picked (live workflows-1123 10 s15).
pub fn callout_shown_text(drawing: &Drawing, si: usize, sources: &Sources, info: &SheetInfo, a: &Annotation) -> Option<String> {
    let AnnotationKind::Balloon { text, .. } = &a.kind else { return None };
    let sheet = drawing.sheets.get(si)?;
    let fields = |k: &str| field_value(drawing, si, info, sources, k);
    let (views, used, unresolved) = (HashMap::new(), std::cell::RefCell::new(Vec::new()), std::cell::RefCell::new(Vec::new()));
    let env = Env { drawing, sheet, placements: &[], views: &views, sources, fields: &fields, revisions: &info.revisions, used: &used, unresolved: &unresolved, auto_marks: &[], held: info.held_callout.as_ref() };
    Some(env.balloon_text(a, text))
}

/// A run of a hole callout preview line: its text and, for a value, which.
pub type PreviewRun = (String, Option<super::HoleValue>);

/// The palette's preview of a hole callout: each line as text runs, the
/// values with their [`super::HoleValue`] (a click selects one for
/// Override precision/tolerance, live 1707).
pub fn hole_callout_preview(drawing: &Drawing, sheet: &Sheet, sources: &Sources, a: &Annotation) -> Option<Vec<Vec<PreviewRun>>> {
    let lines = hole_callout_marked_with(drawing, sheet, sources, a, true)?;
    Some(
        lines
            .iter()
            .map(|l| {
                let flat = format::flatten_stacked(l);
                let mut runs: Vec<PreviewRun> = Vec::new();
                let mut rest = flat.as_str();
                while let Some(i) = rest.find(VALUE_START) {
                    if i > 0 {
                        runs.push((rest[..i].to_string(), None));
                    }
                    let after = &rest[i + VALUE_START.len_utf8()..];
                    let mut chars = after.chars();
                    let k = chars.next().and_then(|c| super::HoleValue::ALL.get((c as u32).saturating_sub('a' as u32) as usize).copied());
                    let body = chars.as_str();
                    let end = body.find(VALUE_END).unwrap_or(body.len());
                    runs.push((body[..end].to_string(), k));
                    rest = body.get(end + VALUE_END.len_utf8()..).unwrap_or("");
                }
                if !rest.is_empty() {
                    runs.push((rest.to_string(), None));
                }
                runs
            })
            .collect(),
    )
}

/// Marks around a hole callout value in [`hole_callout_preview`]'s text.
const VALUE_START: char = '\u{E010}';
const VALUE_END: char = '\u{E011}';

/// Hole callout lines with the fit deviations of a diameter marked as
/// stacked text (see [`format::stacked`]).
fn hole_callout_marked(drawing: &Drawing, sheet: &Sheet, sources: &Sources, a: &Annotation) -> Option<Vec<String>> {
    hole_callout_marked_with(drawing, sheet, sources, a, false)
}

fn hole_callout_marked_with(drawing: &Drawing, sheet: &Sheet, sources: &Sources, a: &Annotation, marks: bool) -> Option<Vec<String>> {
    let view = a.kind.view()?;
    let (key, _) = views::view_source(sheet, view)?;
    let ctx = &sources.get(&key)?.context;
    let r = a.refs.iter().find(|r| r.slot == 0)?;
    let (c, radius) = views::resolve_point3(ctx, &r.point)?;
    let radius = radius?;
    let tol = radius * 1e-3 + 1e-7;
    let hole = ctx.holes.iter().find(|h| h.matches_circle(c, radius, tol))?;
    let opts = a.hole.as_deref().cloned().unwrap_or_default();
    let n = hole_count(ctx, hole, opts.count);
    // Without "Override precision/tolerance" the hole feature's precision
    // applies (the callout's units always do).
    let format = if opts.override_tol { a.format.clone() } else { super::DimFormat { precision: None, tolerance: super::Tolerance::None, ..a.format.clone() } };
    Some(hole_callout_text_with(drawing, hole, n, &Annotation { format, ..a.clone() }, marks))
}

/// A hole's callout lines ("⌀6.6 ↧12", "⌴⌀11 ↧4" …) for `n` holes
/// with annotation `a`'s format (hole callouts; hole tables' SIZE).
pub fn hole_callout_text(drawing: &Drawing, hole: &crate::regen::context::HoleRecord, n: usize, a: &Annotation) -> Vec<String> {
    hole_callout_text_with(drawing, hole, n, a, false)
}

/// [`hole_callout_text`]; `marks`: each primary value wrapped in the
/// preview's value marks.
fn hole_callout_text_with(drawing: &Drawing, hole: &crate::regen::context::HoleRecord, n: usize, a: &Annotation, marks: bool) -> Vec<String> {
    use super::HoleValue as V;
    // The callout's lines with values written by `len`; `dual`: the dual
    // block (fit classes and deviations stay on the primary, as live's
    // dimensions).
    let build = |len: &dyn Fn(V, f64) -> String, dual: bool| -> Vec<String> {
        let count = if n > 1 { format!("{n}{} ", drawing.props.hole_indicator) } else { String::new() };
        // A blind hole that comes out of the part reads THRU too (live drw-hole-table-collapse-off: Blind 12 mm in
        // a 10 mm plate, "Ø.197 THRU").
        let depth = |k: V, d: Option<f64>| match (hole.through || hole.exits, d) {
            (true, _) => " THRU".to_string(),
            (false, Some(d)) => format!(" ↧{}", len(k, d)),
            _ => String::new(),
        };
        let mut out = Vec::new();
        match &hole.thread {
            // The drill, then the thread (live holecallout-1119: "Ø5 THRU" / "M6x1 THRU"), its pitch without
            // trailing zeros where the drawing drops them (ANSI "M6x1.00").
            Some(t) => {
                let class = hole.thread_class.as_ref().map(|c| format!(" - {c}")).unwrap_or_default();
                let t = match t.rsplit_once('x').filter(|_| !drawing.props.trailing_zeros).and_then(|(size, p)| Some((size, p.parse::<f64>().ok()?))) {
                    Some((size, p)) => format!("{size}x{p}"),
                    None => t.clone(),
                };
                let thread = format!("{t}{class}{}", depth(V::Depth, hole.tapped_depth.or(hole.depth)));
                match hole.tap_drill {
                    Some(td) => {
                        out.push(format!("{count}⌀{}{}", len(V::Diameter, td), depth(V::DrillDepth, hole.depth)));
                        out.push(thread);
                    }
                    None => out.push(format!("{count}{thread}")),
                }
            }
            None => match &hole.diameter_fit {
                // Fit tolerances (live, dialogs/hole-35): "⌀6.350 H7 THRU",
                // "⌀6.350 H7 +0.015/−0.000 THRU" and "⌀6.350 +0.015/−0.000 THRU"
                // with the deviations stacked; a precision override of the
                // tolerance applies to the size and the deviations.
                Some(fit) => {
                    let f = super::DimFormat { precision: fit.precision.or(a.format.precision).or(drawing.props.fit_tolerance_precision), ..a.format.clone() };
                    let class = fit.class.as_ref().map(|c| format!(" {c}")).unwrap_or_default();
                    let dev = fit.deviations.map(|(u, l)| format!(" {}", format::stacked(&format::format_deviation(drawing, &f, u, false), &format::format_deviation(drawing, &f, l, true)))).unwrap_or_default();
                    if dual {
                        out.push(format!("{count}⌀{}{}", len(V::Diameter, hole.diameter), depth(V::Depth, hole.depth)));
                    } else {
                        out.push(format!("{count}⌀{}{class}{dev}{}", format::format_len(drawing, &f, hole.diameter), depth(V::Depth, hole.depth)));
                    }
                }
                None => {
                    // An overridden tolerance on the diameter (live drawing/465).
                    let dev = |v: f64, lower: bool| format::format_deviation(drawing, &a.format, v, lower);
                    let tol = match &a.format.tolerance {
                        super::Tolerance::Symmetric { value } => format!(" ±{}", len(V::Diameter, *value)),
                        super::Tolerance::Deviation { upper, lower } => format!(" {}", format::stacked(&dev(*upper, false), &dev(*lower, true))),
                        super::Tolerance::Min => " MIN".into(),
                        super::Tolerance::Max => " MAX".into(),
                        super::Tolerance::Fit { hole, .. } if !hole.is_empty() => format!(" {hole}"),
                        _ => String::new(),
                    };
                    let size = match &a.format.tolerance {
                        super::Tolerance::Limits { upper, lower } => format::stacked(&len(V::Diameter, hole.diameter + upper), &len(V::Diameter, hole.diameter + lower)),
                        _ => len(V::Diameter, hole.diameter),
                    };
                    // The hole Ø (its tolerance included) is one value.
                    let size = if marks && !dual { format!("{VALUE_START}a{size}{tol}{VALUE_END}") } else { format!("{size}{tol}") };
                    out.push(format!("{count}⌀{size}{}", depth(V::Depth, hole.depth)))
                }
            },
        }
        if let Some((d, dd)) = hole.cbore {
            out.push(format!("⌴⌀{} ↧{}", len(V::CboreDiameter, d), len(V::CboreDepth, dd)));
        }
        if let Some((d, ang)) = hole.csink {
            out.push(format!("⌵⌀{} X {}°", len(V::CsinkDiameter, d), format::angle_number(drawing, ang.to_degrees(), drawing.props.angular_precision.or(Some(1)))));
        }
        out
    };
    // Each value's format: the hole Ø's is the callout's own; the others
    // take their own override (live 1707), else the hole feature's.
    let opts = a.hole.as_deref().cloned().unwrap_or_default();
    let own = |k: V| -> super::DimFormat {
        let o = opts.value(k).filter(|_| opts.override_tol);
        super::DimFormat { precision: o.and_then(|o| o.precision), tolerance: o.map(|o| o.tolerance.clone()).unwrap_or_default(), ..a.format.clone() }
    };
    let plain = |m: f64| format::format_len(drawing, &a.format, m);
    let primary = |k: V, m: f64| -> String {
        // The non-fit hole Ø writes its own tolerance (above).
        let text = if k == V::Diameter && hole.thread.is_none() {
            plain(m)
        } else {
            let f = if k == V::Diameter { a.format.clone() } else { own(k) };
            let dev = |v: f64, lower: bool| format::format_deviation(drawing, &f, v, lower);
            match &f.tolerance {
                super::Tolerance::Symmetric { value } => format!("{}±{}", format::format_len(drawing, &f, m), format::format_len(drawing, &f, *value)),
                super::Tolerance::Deviation { upper, lower } => format!("{} {}", format::format_len(drawing, &f, m), format::stacked(&dev(*upper, false), &dev(*lower, true))),
                super::Tolerance::Limits { upper, lower } => format::stacked(&format::format_len(drawing, &f, m + upper), &format::format_len(drawing, &f, m + lower)),
                super::Tolerance::Min => format!("{} MIN", format::format_len(drawing, &f, m)),
                super::Tolerance::Max => format!("{} MAX", format::format_len(drawing, &f, m)),
                _ => format::format_len(drawing, &f, m),
            }
        };
        if marks && !(k == V::Diameter && hole.thread.is_none()) {
            let i = V::ALL.iter().position(|x| *x == k).unwrap_or(0) as u8;
            format!("{VALUE_START}{}{text}{VALUE_END}", (b'a' + i) as char)
        } else {
            text
        }
    };
    // Dual (live asb 10-24 (3)): Top / Bottom, the bracketed dual block above
    // / below the primary; Left / Right, each value's bracketed dual before /
    // after it.
    let dual = |m: f64| format::dual_len(drawing, &a.format, m);
    let mut out = match (dual(0.0).is_some(), drawing.props.dual.hole_location) {
        (false, _) => build(&primary, false),
        (true, loc @ (super::DualLocation::Top | super::DualLocation::Bottom)) => dual_block(build(&primary, false), build(&|_, m| dual(m).unwrap_or_default(), true), loc == super::DualLocation::Top),
        (true, super::DualLocation::Left) => build(&|k, m| format!("[{}] {}", dual(m).unwrap_or_default(), primary(k, m)), false),
        (true, super::DualLocation::Right) => build(&|k, m| format!("{} [{}]", primary(k, m), dual(m).unwrap_or_default()), false),
    };
    // Prefix / suffix around the callout, reference parentheses, the
    // lines above and below.
    let f = &a.format;
    if let Some(first) = out.first_mut() {
        *first = format!("{}{}{first}", if f.reference { "(" } else { "" }, f.prefix);
    }
    if let Some(last) = out.last_mut() {
        *last = format!("{last}{}{}", f.suffix, if f.reference { ")" } else { "" });
    }
    let lines = |s: &str| s.trim_end_matches('\n').split('\n').map(str::to_string).collect::<Vec<_>>();
    if !f.above.is_empty() {
        out.splice(0..0, lines(&f.above));
    }
    if !f.below.is_empty() {
        out.extend(lines(&f.below));
    }
    out
}

/// A hole callout with its dual block (live asb 10-24 (3)): the dual lines
/// in one pair of brackets, above (`top`) or below the primary lines.
pub(crate) fn dual_block(primary: Vec<String>, mut dual: Vec<String>, top: bool) -> Vec<String> {
    if let Some(first) = dual.first_mut() {
        first.insert(0, '[');
    }
    if let Some(last) = dual.last_mut() {
        last.push(']');
    }
    if top { dual.into_iter().chain(primary).collect() } else { primary.into_iter().chain(dual).collect() }
}

/// The hole count a callout's Count type gives (the panel's "1X").
pub fn hole_callout_count(sheet: &Sheet, sources: &Sources, a: &Annotation) -> Option<usize> {
    let (key, _) = views::view_source(sheet, a.kind.view()?)?;
    let ctx = &sources.get(&key)?.context;
    let (c, radius) = views::resolve_point3(ctx, &a.refs.iter().find(|r| r.slot == 0)?.point)?;
    let radius = radius?;
    let hole = ctx.holes.iter().find(|h| h.matches_circle(c, radius, radius * 1e-3 + 1e-7))?;
    Some(hole_count(ctx, hole, a.hole.as_ref().map(|o| o.count).unwrap_or_default()))
}

/// The view points of the holes a callout counts (its Count type), its own first: lit with it when selected (live
/// drw-hcallout-fit 12: a 3X callout's three holes light blue).
pub fn hole_callout_centers(drawing: &Drawing, sheet: &Sheet, sources: &Sources, a: &Annotation) -> Vec<[f64; 2]> {
    let centers = || {
        let view = a.kind.view()?;
        let (key, _) = views::view_source(sheet, view)?;
        let ctx = &sources.get(&key)?.context;
        let (c, radius) = views::resolve_point3(ctx, &a.refs.iter().find(|r| r.slot == 0)?.point)?;
        let radius = radius?;
        let hole = ctx.holes.iter().find(|h| h.matches_circle(c, radius, radius * 1e-3 + 1e-7))?;
        let frame = views::view_frame(drawing, sheet, view)?;
        let own = frame.project(c);
        let mut out = vec![own];
        out.extend(counted_holes(ctx, hole, a.hole.as_ref().map(|o| o.count).unwrap_or_default()).into_iter().map(|h| frame.project(h.start)).filter(|p| (p[0] - own[0]).hypot(p[1] - own[1]) > 1e-7));
        Some(out)
    };
    centers().unwrap_or_default()
}

/// How many holes a callout counts (its Count type, live drawing/461).
pub fn hole_count(ctx: &crate::regen::context::Context, hole: &crate::regen::context::HoleRecord, count: super::HoleCount) -> usize {
    counted_holes(ctx, hole, count).len()
}

/// The holes a callout's Count type counts.
fn counted_holes<'a>(ctx: &'a crate::regen::context::Context, hole: &'a crate::regen::context::HoleRecord, count: super::HoleCount) -> Vec<&'a crate::regen::context::HoleRecord> {
    use super::HoleCount as C;
    let mm = |x: Option<f64>| x.map(|d| (d * 1e6).round() as i64);
    let pair = |x: Option<(f64, f64)>| x.map(|(p, q)| ((p * 1e6).round() as i64, (q * 1e6).round() as i64));
    let same_size = |h: &&crate::regen::context::HoleRecord| mm(Some(h.diameter)) == mm(Some(hole.diameter)) && mm(h.depth) == mm(hole.depth) && h.through == hole.through && h.thread == hole.thread && pair(h.cbore) == pair(hole.cbore) && pair(h.csink) == pair(hole.csink);
    let same_face = |h: &&crate::regen::context::HoleRecord| h.dir.dot(hole.dir) > 1.0 - 1e-9 && (h.start - hole.start).dot(hole.dir).abs() < 1e-7;
    let holes = ctx.holes.iter().filter(same_size);
    match count {
        C::None => vec![hole],
        C::View | C::Part => holes.collect(),
        C::Pattern => holes.filter(|h| h.feature == hole.feature).collect(),
        C::Face | C::FaceExcludingPatterns => holes.filter(|h| h.feature == hole.feature).filter(same_face).collect(),
    }
}

struct Env<'a> {
    drawing: &'a Drawing,
    sheet: &'a Sheet,
    placements: &'a [ViewPlacement],
    views: &'a HashMap<ViewId, Arc<ViewGeometry>>,
    sources: &'a Sources,
    fields: &'a dyn Fn(&str) -> Option<String>,
    revisions: &'a [tables::RevisionRow],
    /// Lines of expanded texts that hold property fields (for their grey
    /// background on screen).
    used: &'a std::cell::RefCell<Vec<String>>,
    /// Callouts showing a BOM item number their part has none of: drawn
    /// red (live request 1647).
    unresolved: &'a std::cell::RefCell<Vec<u64>>,
    /// The automatic centermarks drawn (view, circle key).
    auto_marks: &'a [(ViewId, [i64; 2], std::ops::Range<usize>)],
    held: Option<&'a Annotation>,
}

impl AnnotationEnv for Env<'_> {
    fn covered_centermark(&self, view: ViewId, center: [f64; 2]) -> bool {
        self.auto_marks.iter().any(|(v, k, _)| *v == view && same_centre(*k, centermark_key(center)))
    }
    fn to_sheet(&self, view: ViewId, p: [f64; 2]) -> [f64; 2] {
        self.placements.iter().find(|pl| pl.id == view).map(|pl| pl.to_sheet(p)).unwrap_or(p)
    }
    fn scale(&self, view: ViewId) -> f64 {
        self.placements.iter().find(|pl| pl.id == view).map(|pl| pl.scale * 1000.0).unwrap_or(1000.0)
    }
    fn rotation(&self, view: ViewId) -> f64 {
        self.placements.iter().find(|pl| pl.id == view).map(|pl| pl.rotation).unwrap_or(0.0)
    }
    fn dual_cad(&self, a: &Annotation, angular: bool) -> Option<super::cad_objects::CadDual> {
        let p = &self.drawing.props;
        if angular || !a.format.dual.unwrap_or(p.dual.show) {
            return None;
        }
        let primary = format::length_units(self.drawing, &a.format);
        let du = format::dual_units(self.drawing, &a.format);
        let post = if format::dual_shows_unit(self.drawing, &a.format) && !du.symbol().is_empty() { format!("[] {}", du.symbol()) } else { "[]".to_string() };
        Some(super::cad_objects::CadDual { factor: primary.meters() / du.meters(), precision: format::dual_precision(self.drawing, &a.format), post, below: p.dual.dim_location == super::DualLocation::Bottom })
    }
    fn text(&self, a: &Annotation, value: f64, angular: bool, symbol: &str) -> DimText {
        // A typed value (D39).
        if let Some(v) = a.format.value.as_deref() {
            return format::overridden_text(&a.format, symbol, v, &|s| self.expand(s));
        }
        let mut f = a.format.clone();
        f.prefix = self.expand(&f.prefix);
        f.suffix = self.expand(&f.suffix);
        f.above = self.expand(&f.above);
        f.below = self.expand(&f.below);
        format::dim_text(self.drawing, &f, value, angular, symbol)
    }
    fn expand(&self, s: &str) -> String {
        let out = format::expand_fields_with(s, self.fields, if self.drawing.props.hide_placeholder { "" } else { "----" });
        if s.contains('{') {
            self.used.borrow_mut().extend(out.lines().map(str::to_string));
        }
        out
    }
    fn sheet_style(&self) -> super::sheet::SheetStyle {
        let p = &self.drawing.props;
        super::sheet::SheetStyle { dim_text: p.dim_text_height, dim_arrow: p.dim_arrow, dim_arrow_type: p.dim_arrow_type, dim_color: p.dim_color, sketch_dim_color: Some(p.view_tab.sketch_driven_dim_color), ann_text: p.ann_text_height, ann_arrow: p.ann_arrow, ann_arrow_type: p.ann_arrow_type, ann_color: p.ann_color, dim_font: p.dim_font.clone(), ann_font: p.ann_font.clone(), text_gap: p.dim_text_gap, geometry_gap: p.dim_geometry_gap, extension: p.dim_extension, hide_ext: [false; 2], text_horizontal: p.dim_text_horizontal, ann_types: p.ann_types.clone(), datum_size: p.datum_size, dim_justify: p.dim_justify, callout_justify: p.callout_justify, callout_stack: p.callout_stack, callout_stack_gap: p.callout_stack_gap, target_hatch: p.target_hatch, underline_overridden: p.underline_overridden, lock_jog_45: p.lock_jog_45, ordinate_iso: !self.drawing.ordinate_ansi(), iso: !self.drawing.is_ansi(), virtual_sharp_extension: p.view_tab.virtual_sharp_extension, virtual_sharp_pen: p.view_tab.virtual_sharp_line.thickness, virtual_sharp_color: p.view_tab.virtual_sharp_line.color, revision_callout: super::sheet::RevisionCalloutStyle { shape: p.table_styles.revision_callout_shape, chars: p.table_styles.revision_callout_chars, font: p.table_styles.revision_callout_font.clone(), text: p.table_styles.revision_callout_text.clone() } }
    }
    fn inspection_style(&self) -> Option<super::sheet::InspectionStyle> {
        let p = &self.drawing.props;
        (!p.hide_inspection).then(|| super::sheet::InspectionStyle { shape: p.inspection_shape, text_height: p.inspection_text_height, border: p.inspection_border_size, chars: p.inspection_border_chars, color: p.inspection_color, solid: p.inspection_solid_fill, font: p.inspection_font.clone(), text_color: p.inspection_text_color, fill_color: p.inspection_fill_color })
    }
    fn weld_ansi(&self) -> bool {
        self.drawing.weld_ansi()
    }
    fn trailing_zeros(&self) -> bool {
        self.drawing.props.trailing_zeros
    }
    fn on_model(&self, view: ViewId, p: [f64; 2]) -> bool {
        match (self.views.get(&view).and_then(|g| g.frame), views::view_source(self.sheet, view).and_then(|(key, _)| self.sources.get(&key))) {
            (Some(frame), Some(src)) => views::body_under(src, &frame, p, 1e-5).is_some(),
            _ => true,
        }
    }
    fn chamfer_style(&self) -> super::sheet::ChamferStyle {
        let p = &self.drawing.props;
        super::sheet::ChamferStyle { dim45: p.chamfer_45_dimension, content45: p.chamfer_45_content, dim: p.chamfer_dimension, content: p.chamfer_content, length_precision: p.chamfer_length_precision, angle_precision: p.chamfer_angle_precision }
    }
    fn revision_label(&self, revision: &str) -> Option<String> {
        tables::revision_callout_label(self.drawing, self.revisions, revision)
    }
    fn hole_callout(&self, a: &Annotation) -> Vec<String> {
        hole_callout_marked(self.drawing, self.sheet, self.sources, a).unwrap_or_else(|| vec!["⌀?".into()])
    }
    fn balloon_text(&self, a: &Annotation, text: &str) -> String {
        let a = self.held.filter(|h| h.id == a.id).unwrap_or(a);
        let (part, anchor) = if let AnnotationKind::Balloon { callout, view, anchor, .. } = &a.kind { (callout.part.clone(), Some((*view, *anchor))) } else { (None, None) };
        // Callouts made before the part was stored (qa5 D8): the part of the
        // view edge at the anchor.
        let body = a.refs.iter().find(|r| r.slot == 0).map(|r| r.point.body().clone()).or(part);
        let at_anchor = || anchor.and_then(|(v, p)| self.part_at(v, p)).map(|near| measured_part(self.sheet, a).cloned().unwrap_or(near));
        let body = body.or_else(at_anchor);
        self.callout_text(a, body.as_ref(), text)
    }
    fn stacked_text(&self, a: &Annotation, st: &super::StackedCallout) -> String {
        let a = self.held.filter(|h| h.id == a.id).unwrap_or(a);
        self.callout_text(a, st.body.as_ref(), &st.text)
    }
}

impl Env<'_> {
    /// The part of view `view`'s edge nearest to `p` (view coordinates),
    /// within [`CALLOUT_REACH`].
    fn part_at(&self, view: ViewId, p: [f64; 2]) -> Option<crate::reference::BodyId> {
        let g = self.views.get(&view)?;
        let pl = self.placements.iter().find(|pl| pl.id == view)?;
        let s = pl.to_sheet(p);
        g.edges
            .iter()
            .filter(|e| e.visible)
            .filter_map(|e| {
                let me = g.model_edges.get(e.model? as usize)?;
                let d = e.points.windows(2).map(|w| views::dist_to_segment(s, pl.to_sheet(w[0]), pl.to_sheet(w[1]))).fold(f64::INFINITY, f64::min);
                (d < CALLOUT_REACH).then(|| (d, me.body.clone()))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, b)| b)
    }

    /// A callout's text: its own (empty: the BOM item number; help
    /// callout_balloon, drawing.md A24), with the properties of its part
    /// `body` (`{part.*}`), its BOM row (`{bom.*}`) and cut list row
    /// (`{cut.*}`) filled in; "----" when there is none. Item numbers come
    /// from a BOM table only: without one in the drawing, or without a BOM row, the item reads "----" and the
    /// callout is drawn red, a cut list or not (live request 1647; live dr454-balloon-no-bom).
    fn callout_text(&self, a: &Annotation, body: Option<&crate::reference::BodyId>, text: &str) -> String {
        let src = a.kind.view().and_then(|v| views::view_source(self.sheet, v)).and_then(|(key, _)| self.sources.get(&key));
        let part = src.zip(body).and_then(|(s, b)| s.part(Some(b)));
        let bom_table = self.drawing.sheets.iter().flat_map(|s| &s.tables).any(|t| matches!(t.kind, TableKind::Bom { .. }));
        let row = src.zip(body).filter(|_| bom_table).and_then(|(s, b)| s.bom.iter().find(|r| r.bodies.contains(b)));
        let cut = if text.contains("{cut.") { src.zip(body).and_then(|(s, b)| crate::regen::features::frames::cut_list(&s.context, None).into_iter().find(|r| r.bodies.contains(b))) } else { None };
        let t = text.trim();
        let text = if t.is_empty() || t == "#" { "{bom.item}" } else { text };
        if row.is_none() && text.contains("{bom.item}") {
            self.unresolved.borrow_mut().push(a.id);
        }
        let lookup = |k: &str| -> Option<String> {
            Some(match k {
                "part.name" => part.map(|p| p.name.clone()).unwrap_or_default(),
                "part.material" => part.map(|p| p.material.clone()).unwrap_or_default(),
                "part.category" => part.map(|_| "Noshape Part".to_string()).unwrap_or_default(),
                "part.mass" => src.zip(part).and_then(|(s, p)| one_part_mass(s, p)).map(|m| mass_text(self.drawing, m)).unwrap_or_default(),
                k if format::is_sheet_ref_field(k) => part.and_then(|p| part_property(p, k)).unwrap_or_default(),
                "bom.item" => row.map(|r| r.item.to_string()).unwrap_or_default(),
                "bom.quantity" => row.map(|r| r.quantity.to_string()).unwrap_or_default(),
                "bom.number" => row.map(|r| r.number.clone()).unwrap_or_default(),
                "bom.description" => row.and(part).map(|p| p.description.clone()).unwrap_or_default(),
                "bom.name" => row.map(|r| r.name.clone()).unwrap_or_default(),
                "bom.material" => row.map(|r| r.material.clone()).unwrap_or_default(),
                "instance.designator" => src.zip(body).and_then(|(s, b)| s.designators.get(b).cloned()).unwrap_or_default(),
                "cut.item" => cut.as_ref().map(|r| r.item.to_string()).unwrap_or_default(),
                "cut.quantity" => cut.as_ref().map(|r| r.qty.to_string()).unwrap_or_default(),
                "cut.description" => cut.as_ref().map(|r| if r.standard.is_empty() { r.description.clone() } else { format!("{} {}", r.standard, r.description) }).unwrap_or_default(),
                _ => return (self.fields)(k),
            })
        };
        format::expand_fields_with(text, &lookup, "----")
    }
}

/// Assemble sheet `si` from computed view geometry.
pub fn assemble_sheet(drawing: &Drawing, si: usize, views: &HashMap<ViewId, Arc<ViewGeometry>>, sources: &Sources, info: &SheetInfo) -> BuiltSheet {
    // Section lines follow the model points they were placed through (as
    // `views::compute_sheet_views` sees them).
    let moved = views::resolve_cut_anchors(drawing, si, sources);
    let drawing = moved.as_ref().unwrap_or(drawing);
    let empty = Sheet::default();
    let sheet = drawing.sheets.get(si).unwrap_or(&empty);
    let (w, h) = sheet.size.size_mm();
    let mut g = SheetGeometry::new(w, h);
    let mut picks = Picks { table: vec![PickTarget::None], index: HashMap::new() };
    let fields = |k: &str| field_value(drawing, si, info, sources, k);
    let placeholder = if drawing.props.hide_placeholder { "" } else { "----" };
    let used = std::cell::RefCell::new(Vec::<String>::new());
    // Texts made from a `{field}` (the title block's property values are
    // exported in Onshape-Standard-Fields).
    let field_texts = std::cell::RefCell::new(Vec::<String>::new());
    // Title block values are properties (the drawing's or the part's).
    let expand = |s: &str| {
        let out = format::expand_fields_with(s, &fields, placeholder);
        used.borrow_mut().extend(out.lines().map(str::to_string));
        if s.contains('{') {
            field_texts.borrow_mut().extend(out.lines().map(str::to_string));
        }
        out
    };

    // Border and title block; everything inside the title block is pickable
    // as the title block.
    let mark_l = g.lines.len();
    let mark_t = g.texts.len();
    match &sheet.imported {
        Some(space) => g.add_imported(space),
        None => g.add_border_and_title_full(sheet, drawing.projection, &expand),
    }
    let title_rect = super::sheet::title_block_rect(sheet);
    let mut cut_arrows = Vec::new();
    let tb_rect = title_rect.unwrap_or([0.0; 4]);
    let in_tb = |p: &[f64; 2]| p[0] >= tb_rect[0] - 0.01 && p[1] <= tb_rect[3] + 0.01 && p[0] <= tb_rect[2] + 0.01 && p[1] >= tb_rect[1] - 0.01;
    // Formats › Locked: the title block can't be picked.
    let locked = drawing.props.formats_locked;
    let tb = if locked { 0 } else { picks.id(PickTarget::TitleBlock) };
    let fp = &drawing.props;
    // A template's format is single lines (live: each frame, zone or title
    // block line is selected alone): rectangles split into their sides
    // (square-capped on screen, `square_caps`).
    // The sheet's edits (Delete, Move to) apply by each line's key.
    let mut keys: Vec<Option<[i64; 4]>> = Vec::new();
    // A template line's own pen (the projection symbol's), carried to the lines it is split into.
    let mut own_pens: Vec<Option<f64>> = Vec::new();
    if sheet.imported.is_none() {
        let lines: Vec<Polyline2> = g.lines.drain(mark_l..).collect();
        let pen_of: Vec<Option<f64>> = (0..lines.len()).map(|k| g.pens.iter().rev().find(|p| p.lines.contains(&(mark_l + k))).map(|p| p.width_mm)).collect();
        g.pens.retain(|p| p.lines.end <= mark_l);
        for (k, l) in lines.into_iter().enumerate() {
            let n = l.points.len();
            let pen = pen_of[k];
            // A circle (the projection symbol's) stays one line, as live's CIRCLE.
            if l.closed && n > 8 && matches!(super::cad_fit::fit_curve(&l.points, true, 1e-6), Some(super::cad_fit::FitCurve::Circle { .. })) {
                let key = super::format_line_key(l.points[0], l.points[n / 2]);
                if !sheet.format_edit(key).is_some_and(|e| e.deleted) {
                    g.lines.push(l);
                    keys.push(Some(key));
                    own_pens.push(pen);
                }
                continue;
            }
            let segs = if l.closed { n } else { n.saturating_sub(1) };
            for i in 0..segs {
                let (a, b) = (l.points[i], l.points[(i + 1) % n]);
                let key = super::format_line_key(a, b);
                let edit = sheet.format_edit(key);
                if edit.is_some_and(|e| e.deleted) {
                    continue;
                }
                let d = edit.and_then(|e| e.offset).unwrap_or([0.0, 0.0]);
                let (a, b) = ([a[0] + d[0], a[1] + d[1]], [b[0] + d[0], b[1] + d[1]]);
                g.lines.push(Polyline2 { points: vec![a, b], style: l.style, closed: false, pick: 0 });
                keys.push(Some(key));
                own_pens.push(pen);
            }
        }
    }
    let (end_l, end_t) = (g.lines.len(), g.texts.len());
    for i in mark_l..end_l {
        let key = keys.get(i - mark_l).copied().flatten();
        let l = &mut g.lines[i];
        let in_block = l.points.iter().all(in_tb) && l.style != LineStyle::Border;
        match key {
            Some(k) => l.pick = if locked { 0 } else { picks.id(PickTarget::FormatLine(k)) },
            None if in_block => l.pick = tb,
            None => {}
        }
        // Formats layers and colors: border frame, zones (dividers), title
        // block; a line moved to another layer takes that one's.
        let own = if in_block { SheetLayer::TitleBlock } else if l.style == LineStyle::Border { SheetLayer::BorderFrame } else { SheetLayer::BorderZones };
        let layer = key.and_then(|k| sheet.format_edit(k)).and_then(|e| e.layer).unwrap_or(own);
        if key.is_some() {
            g.square_caps.push(i);
        }
        g.layers.push(LayerSpan { lines: i..i + 1, texts: 0..0, fills: 0..0, layer });
        if let Some(rgb) = layer.color(fp) {
            g.colors.push(super::sheet::ColorSpan { lines: i..i + 1, texts: 0..0, fills: 0..0, rgb });
        }
        if let Some(width_mm) = layer.thickness(fp) {
            let dashes = g.lines[i].style.dashes().to_vec();
            g.pens.push(super::sheet::PenSpan { centered: false, lines: i..i + 1, width_mm, dashes });
        }
        if let Some(width_mm) = own_pens.get(i - mark_l).copied().flatten() {
            g.pens.push(super::sheet::PenSpan { centered: false, lines: i..i + 1, width_mm, dashes: Vec::new() });
        }
    }
    for i in mark_t..end_t {
        let in_block = in_tb(&g.texts[i].pos);
        if in_block {
            g.texts[i].pick = tb;
            // (The title block tags its own values; this covers the rest.)
            if g.cad_text_style(i).is_none() && field_texts.borrow().contains(&g.texts[i].text) {
                g.cad_text_styles.push(super::cad_layers::CadTextStyleSpan { texts: i..i + 1, style: CadTextStyle::Fields });
            }
        }
        let layer = if in_block { SheetLayer::TitleBlock } else { SheetLayer::BorderZones };
        g.layers.push(LayerSpan { lines: 0..0, texts: i..i + 1, fills: 0..0, layer });
        if let Some(rgb) = layer.color(fp) {
            g.colors.push(super::sheet::ColorSpan { lines: 0..0, texts: i..i + 1, fills: 0..0, rgb });
        }
    }

    // Field cells stay editable notes under Formats › Locked.
    let title_cells: Vec<(u32, [f64; 4])> = std::mem::take(&mut g.title_cells)
        .into_iter()
        .filter_map(|(key, r, texts)| {
            // A field made a note (S18): the note draws it.
            if sheet.title_field_note(&key).is_some() {
                g.texts[texts].iter_mut().for_each(|t| t.text.clear());
                return None;
            }
            let id = picks.id(PickTarget::TitleField(key));
            g.texts[texts].iter_mut().for_each(|t| t.pick = id);
            Some((id, r))
        })
        .collect();

    let title_hits: Vec<(u32, [f64; 4])> = std::mem::take(&mut g.title_hits)
        .into_iter()
        .filter(|(key, _)| sheet.title_field_note(key).is_none())
        .map(|(key, r)| (picks.id(PickTarget::TitleField(key)), r))
        .collect();

    let mut placements: Vec<ViewPlacement> = Vec::new();
    // Parent mirrors of linked views have no place on this sheet.
    for v in sheet.views.iter().filter(|v| !v.id.is_ghost() || v.id.is_child_ghost()) {
        let Some(geo) = views.get(&v.id) else { continue };
        let Some(pl) = placement_of(sheet, v.id, geo, &|id| views.get(&id).and_then(|g| g.frame)) else { continue };
        placements.push(pl);
    }
    // The sheet itself, for dimensions on drawing sketch geometry.
    placements.push(ViewPlacement::new(super::SHEET_VIEW, [0.0, 0.0], [0.0, 0.0], 1.0));
    let place = |id: ViewId| placements.iter().find(|p| p.id == id).copied();
    // Section hatching clears the views' dimensions (live request 1684):
    // they are laid out once more here, before the views are drawn.
    let hatch_clear = if sheet.views.iter().any(|v| views.get(&v.id).is_some_and(|g| !g.section_segments.is_empty())) && sheet.annotations.iter().any(|a| a.kind.is_dimension()) {
        let (resolved, _, _) = resolve_annotations(drawing, sheet, views, sources);
        let (used, unresolved) = (std::cell::RefCell::new(Vec::new()), std::cell::RefCell::new(Vec::new()));
        let env = Env { drawing, sheet, placements: &placements, views, sources, fields: &fields, revisions: &info.revisions, used: &used, unresolved: &unresolved, auto_marks: &[], held: info.held_callout.as_ref() };
        HatchClear::of(&resolved, &env, w, h)
    } else {
        HatchClear::default()
    };

    // The automatic centermarks drawn (view, circle key, their lines): a Single centermark on one of their circles is
    // that mark (live "dx (01:08)").
    let mut auto_marks: Vec<(ViewId, [i64; 2], std::ops::Range<usize>)> = Vec::new();
    for v in &sheet.views {
        if v.id.is_ghost() && !v.id.is_child_ghost() {
            continue;
        }
        let (Some(geo), Some(pl)) = (views.get(&v.id), place(v.id)) else { continue };
        let view_pick = picks.id(PickTarget::View(v.id));
        // Mirrors of views on other sheets draw nothing of their own; a
        // linked child's mirror draws only its indicator on the parent.
        'own: {
            if v.id.is_ghost() {
                break 'own;
            }
            let own_mark = g.mark();
            // Projected edges: visible ones, then tangent, hidden and hidden tangent ones (each a run, so Drawing
            // properties › Views colors them with one span; live's DXF puts the last on TANGENT_HIDDEN).
            let vt = &drawing.props.view_tab;
            let edges0 = g.lines.len();
            for pass in 0..4 {
                let mark = g.mark();
                // The pass's own pen and colour go in ahead of the per-edge
                // ones (Adjust linestyle wins: the last span covering a line).
                let (pens0, colors0) = (g.pens.len(), g.colors.len());
                for (i, e) in geo.edges.iter().enumerate() {
                    // Show/hide edges: hidden edges are left out, except while
                    // the dialog is open (thick grey, like occluded edges).
                    let marked = !v.hidden_edges.is_empty()
                        && e.model.and_then(|m| geo.model_edges.get(m as usize)).is_some_and(|me| v.hidden_edges.iter().any(|(b, n)| *b == me.body && n == &*me.name));
                    if marked && !v.editing_edges {
                        continue;
                    }
                    let style = match (e.visible, e.class) {
                        _ if e.sketch != views::SketchEdge::None => continue,
                        (_, EdgeClass::Seam) => continue,
                        (_, _) if marked => LineStyle::Visible,
                        (false, EdgeClass::Sharp | EdgeClass::Outline) if v.editing_edges => LineStyle::Hidden,
                        (true, EdgeClass::Smooth) if v.show_tangent_edges && v.tangent_phantom => LineStyle::Phantom,
                        (true, EdgeClass::Smooth) if v.show_tangent_edges => LineStyle::Tangent,
                        (true, EdgeClass::Smooth) => continue,
                        // Hidden tangent edges dashed, with tangent edges shown (live louver-hidden-1119).
                        (false, EdgeClass::Smooth) if v.style == RenderStyle::HiddenLinesVisible && v.show_tangent_edges => LineStyle::Hidden,
                        (false, EdgeClass::Smooth) => continue,
                        (true, _) => LineStyle::Visible,
                        (false, _) if v.style == RenderStyle::HiddenLinesVisible => LineStyle::Hidden,
                        (false, _) => continue,
                    };
                    let p = match style {
                        LineStyle::Phantom | LineStyle::Tangent => 1,
                        LineStyle::Hidden if e.class == EdgeClass::Smooth && !marked => 3,
                        LineStyle::Hidden => 2,
                        _ => 0,
                    };
                    if p != pass {
                        continue;
                    }
                    let pick = picks.id(PickTarget::Edge { view: v.id, edge: i as u32 });
                    let l0 = g.lines.len();
                    for piece in map_polyline(&pl, &e.points) {
                        g.lines.push(Polyline2 { points: piece, style, closed: false, pick });
                    }
                    if e.freeform || e.model.and_then(|m| geo.model_edges.get(m as usize)).is_some_and(|me| me.freeform) {
                        g.freeform_lines.extend(l0..g.lines.len());
                    }
                    if e.model.and_then(|m| geo.model_edges.get(m as usize)).is_some_and(|me| me.shared) {
                        g.shared_lines.extend(l0..g.lines.len());
                    }
                    if let Some(c) = e.model.and_then(|m| geo.model_edges.get(m as usize)).and_then(|me| me.conic)
                        && pl.breaks().is_empty()
                    {
                        let k = pl.scale * 1000.0;
                        let v = |w: [f64; 2]| rotate2([w[0] * k, w[1] * k], pl.rotation);
                        let on_sheet = [pl.to_sheet(c[0]), v(c[1]), v(c[2])];
                        g.conic_lines.extend((l0..g.lines.len()).map(|i| (i, on_sheet)));
                    }
                    if e.profile {
                        g.polyline_lines.extend(l0..g.lines.len());
                    }
                    if e.mesh {
                        g.mesh_lines.extend(l0..g.lines.len());
                    }
                    if v.editing_edges && (marked || !e.visible) {
                        let lines = l0..g.lines.len();
                        if marked {
                            g.pens.push(super::sheet::PenSpan { centered: false, lines: lines.clone(), width_mm: 0.7, dashes: Vec::new() });
                        }
                        g.colors.push(super::sheet::ColorSpan { lines, texts: 0..0, fills: 0..0, rgb: [170, 170, 170] });
                        continue;
                    }
                    // Adjust linestyle: this edge's own pen and color.
                    if let Some(es) = e.model.and_then(|m| geo.model_edges.get(m as usize)).and_then(|me| v.edge_styles.iter().find(|s| s.body == me.body && s.name == *me.name)) {
                        let lines = l0..g.lines.len();
                        g.pens.push(super::sheet::PenSpan { centered: false, lines: lines.clone(), width_mm: es.thickness, dashes: es.pattern.dashes(es.dashes) });
                        if let Some(p) = g.pens.last_mut() {
                            p.centered = true;
                        }
                        if let Some(rgb) = es.color {
                            g.colors.push(super::sheet::ColorSpan { lines, texts: 0..0, fills: 0..0, rgb });
                        }
                    }
                }
                // Drawing properties › Views › Visible / Tangent / Hidden edges:
                // thickness, dash scale and colour.
                let lines = mark.0..g.lines.len();
                let (thickness, dash_scale, color) = match pass {
                    0 => (vt.visible_thickness, 1.0, vt.visible_color),
                    1 => (vt.tangent_thickness, vt.tangent_dashes, vt.tangent_color),
                    _ => (vt.hidden_thickness, vt.hidden_dashes, vt.hidden_color),
                };
                if !lines.is_empty() {
                    if let Some(rgb) = color {
                        g.colors.insert(colors0, super::sheet::ColorSpan { lines: lines.clone(), texts: 0..0, fills: 0..0, rgb });
                    }
                    let style = g.lines[lines.start].style;
                    if (thickness - style.width_mm()).abs() > 1e-9 || (dash_scale - 1.0).abs() > 1e-9 {
                        // Phantom tangent edges share the pass: each run gets
                        // its own line type's dashes.
                        let mut start = lines.start;
                        while start < lines.end {
                            let st = g.lines[start].style;
                            let end = (start..lines.end).find(|&k| g.lines[k].style != st).unwrap_or(lines.end);
                            let dashes = st.dashes().iter().map(|d| d * dash_scale.max(0.01)).collect();
                            g.pens.insert(pens0, super::sheet::PenSpan { centered: false, lines: start..end, width_mm: thickness, dashes });
                            start = end;
                        }
                    }
                }
                if pass == 3 && !v.editing_edges {
                    g.cad_since(mark, CadLayer::TangentHidden);
                }
            }
            // Sketches drawn in the view: Construction geometry › Part
            // Studio sketches' Solid / Construction lines pens and colours,
            // then their free points (live 10-26 c: "+" arms and "×"
            // diagonals of the size, circle Ø size; the Solid lines pen).
            for kind in [views::SketchEdge::Solid, views::SketchEdge::Construction] {
                let mark = g.mark();
                let (pen, style, dashes) = match kind {
                    views::SketchEdge::Construction => (&vt.sketch_construction, LineStyle::Centerline, super::SKETCH_CONSTRUCTION_DASHES.to_vec()),
                    _ => (&vt.sketch_solid, LineStyle::Visible, Vec::new()),
                };
                // View properties › Show sketch appearances: each sketch in
                // its appearance colour (live asb 10-23 (9)), else the pen's.
                let mut own: Vec<(std::ops::Range<usize>, [u8; 3])> = Vec::new();
                for (i, e) in geo.edges.iter().enumerate().filter(|(_, e)| e.sketch == kind) {
                    let pick = picks.id(PickTarget::Edge { view: v.id, edge: i as u32 });
                    let edge_mark = g.mark();
                    for piece in map_polyline(&pl, &e.points) {
                        g.lines.push(Polyline2 { points: piece, style, closed: false, pick });
                    }
                    if v.sketch_appearances && let Some((_, c)) = geo.sketch_colors.iter().find(|(k, _)| *k == i) {
                        own.push((edge_mark.0..g.lines.len(), *c));
                    }
                }
                if mark.0 < g.lines.len() {
                    g.pens.push(super::sheet::PenSpan { centered: false, lines: mark.0..g.lines.len(), width_mm: pen.thickness, dashes });
                    color_lines_since(&mut g, mark, pen.color);
                }
                for (lines, rgb) in own {
                    g.colors.push(super::sheet::ColorSpan { lines, texts: 0..0, fills: 0..0, rgb });
                }
            }
            let shape = vt.sketch_point_shape;
            if !geo.sketch_points.is_empty() && shape != super::SketchPointShape::None {
                use super::SketchPointShape as S;
                let mark = g.mark();
                let s = vt.sketch_point_size;
                let d = s * std::f64::consts::FRAC_1_SQRT_2;
                for p in &geo.sketch_points {
                    let Some(c) = map_polyline(&pl, &[*p, *p]).into_iter().find_map(|x| x.first().copied()) else { continue };
                    let mut strokes = Vec::new();
                    if matches!(shape, S::Centermark | S::CentermarkCircle) {
                        strokes.push(vec![[c[0] - s, c[1]], [c[0] + s, c[1]]]);
                        strokes.push(vec![[c[0], c[1] - s], [c[0], c[1] + s]]);
                    }
                    if matches!(shape, S::Cross | S::CrossCircle) {
                        strokes.push(vec![[c[0] - d, c[1] - d], [c[0] + d, c[1] + d]]);
                        strokes.push(vec![[c[0] - d, c[1] + d], [c[0] + d, c[1] - d]]);
                    }
                    for points in strokes {
                        g.lines.push(Polyline2 { points, style: LineStyle::Visible, closed: false, pick: view_pick });
                    }
                    if matches!(shape, S::Circle | S::CentermarkCircle | S::CrossCircle) {
                        g.lines.push(Polyline2 { points: circle_points(c, s / 2.0, 32), style: LineStyle::Visible, closed: true, pick: view_pick });
                    }
                }
                if mark.0 < g.lines.len() {
                    g.pens.push(super::sheet::PenSpan { centered: false, lines: mark.0..g.lines.len(), width_mm: vt.sketch_solid.thickness, dashes: Vec::new() });
                    color_lines_since(&mut g, mark, vt.sketch_point_color);
                }
            }
            g.view_edges.push((v.id, edges0..g.lines.len()));
            let hatches_from = g.hatches.len();
            // Section hatching: computed on the unbroken view, then cropped and
            // broken in view coordinates.
            let cad_mark = g.mark();
            let (hatch_pens0, hatch_colors0) = (g.pens.len(), g.colors.len());
            if !geo.section_segments.is_empty() {
                let ub = pl.unbroken();
                let segs: Vec<[[f64; 2]; 2]> = geo.section_segments.iter().map(|s| [ub.to_sheet(s[0]), ub.to_sheet(s[1])]).collect();
                // A spline broken-out profile's pieces over the cut count by their control points.
                let poles: Vec<[f64; 2]> = v.broken_out.iter().filter(|b| b.spline && b.profile.len() >= 3).flat_map(|b| broken_out_pieces(&pl, b, &segs)).flatten().collect();
                let spacing = auto_hatch_spacing(&segs, &poles);
                let whole = geo.clip_poly.is_none() && geo.clip.is_none() && geo.crop.is_none() && pl.breaks().is_empty();
                // Edit hatch section...: restyled regions (the rest keep the
                // drawing's hatch; a cut that doesn't close keeps it all).
                let regions = if v.section_hatches.is_empty() { None } else { views::section_regions(&geo.section_segments) };
                // Drawing properties › Views › View and region hatches: a
                // pattern other than ANSI31 hatches each cut region with it.
                let (hstd, hpat) = vt.hatch_pattern;
                let default_pattern = hstd == 0 && matches!(hpat, 0 | 8);
                let patterned = (!default_pattern && regions.is_none()).then(|| views::section_regions(&geo.section_segments)).flatten();
                if let Some(regions) = &patterned {
                    let ring = |l: &[[f64; 2]]| l.iter().map(|q| ub.to_sheet(*q)).collect::<Vec<_>>();
                    for (outer, holes) in regions {
                        let hs: Vec<Vec<[f64; 2]>> = holes.iter().map(|x| ring(x)).collect();
                        for l in super::sheet_sketch::hatch_pattern_holes(&ring(outer), &hs, hstd, hpat, 1.0, 0.0) {
                            push_hatch_line(&mut g, &pl, geo, l, view_pick, &hatch_clear);
                        }
                    }
                }
                match regions {
                    None if patterned.is_some() => {}
                    None => {
                        // A section through several parts: each its own hatch, spaced by its own cut's size (live dx
                        // hatch-1122: its sheet box diagonal ÷ 9, ÷ 13 for a cut in several pieces as wf23's block).
                        let ends = &geo.section_part_ends;
                        let ends: &[usize] = if ends.len() < 2 { &[segs.len()] } else { ends };
                        let parts: Vec<std::ops::Range<usize>> = (0..ends.len()).map(|i| if i == 0 { 0 } else { ends[i - 1] }..ends[i]).collect();
                        let src = views::view_source(sheet, v.id).and_then(|(key, _)| sources.get(&key));
                        let order: Vec<Option<(u64, usize)>> = geo.section_part_bodies.iter().map(|b| src.and_then(|s| s.part_order.get(b).copied())).collect();
                        let styles = if parts.len() > 1 { section_part_hatches(&order) } else { vec![(false, 1.0)] };
                        for (part, &(flipped, factor)) in parts.iter().zip(&styles) {
                            let part = &segs[part.clone()];
                            let spacing = if parts.len() > 1 { (auto_hatch_spacing(part, &[]) * factor).max(0.3) } else { spacing };
                            let l0 = g.lines.len();
                            for l in if flipped { hatch_flipped(part, spacing) } else { hatch(part, spacing) } {
                                push_hatch_line(&mut g, &pl, geo, l, view_pick, &hatch_clear);
                            }
                            // An uncut, unbroken section: the boundary for the HATCH entity.
                            if whole && let Some(loops) = super::cad_layers::chain_loops(part, 1e-6) {
                                let loops = loops.iter().flat_map(|l| super::cad_layers::split_at_touches(l, 1e-6)).collect();
                                g.hatches.push(super::cad_layers::HatchRegion { loops, spacing, flipped, lines: l0..g.lines.len() });
                            }
                        }
                    }
                    Some(regions) => {
                        let ring = |l: &[[f64; 2]]| (0..l.len()).map(|i| [ub.to_sheet(l[i]), ub.to_sheet(l[(i + 1) % l.len()])]).collect::<Vec<_>>();
                        let mut plain: Vec<[[f64; 2]; 2]> = Vec::new();
                        for ((outer, holes), style) in regions.iter().zip(views::section_region_styles(&regions, &v.section_hatches)) {
                            let Some(h) = style else {
                                plain.extend(ring(outer));
                                plain.extend(holes.iter().flat_map(|x| ring(x)));
                                continue;
                            };
                            let Some(pattern) = h.pattern else { continue };
                            let mark = g.mark();
                            let o: Vec<[f64; 2]> = outer.iter().map(|q| ub.to_sheet(*q)).collect();
                            let hs: Vec<Vec<[f64; 2]>> = holes.iter().map(|x| x.iter().map(|q| ub.to_sheet(*q)).collect()).collect();
                            for l in super::sheet_sketch::hatch_pattern_holes(&o, &hs, h.standard, pattern, h.scale, h.angle) {
                                push_hatch_line(&mut g, &pl, geo, l, view_pick, &hatch_clear);
                            }
                            // Solid: filled (the whole region only; not cut by
                            // crops, clips or breaks).
                            if whole && hs.is_empty() && super::hatch_pat::pattern(h.standard, pattern).is_some_and(|p| p.families.is_empty()) {
                                for i in 1..o.len().saturating_sub(1) {
                                    g.fills.push(super::sheet::Fill2 { points: vec![o[0], o[i], o[i + 1]] });
                                }
                            }
                            if let Some(c) = h.color {
                                g.color_since(mark, c);
                            }
                        }
                        for l in hatch(&plain, spacing) {
                            push_hatch_line(&mut g, &pl, geo, l, view_pick, &hatch_clear);
                        }
                    }
                }
            }
            // Show offset cut lines (section views).
            if v.show_offset_cut_lines
                && matches!(v.kind, ViewKind::Section { .. })
                && let (Some(cut), Some(frame), Some(pf)) = (views::section_cut(sheet, v.id), geo.frame.as_ref(), sheet.parent_of(v.id).and_then(|p| views.get(&p)).and_then(|p| p.frame.as_ref()))
            {
                let ub = pl.unbroken();
                for l in views::offset_cut_lines(&cut, pf, frame, &geo.section_segments) {
                    push_hatch_line(&mut g, &pl, geo, [ub.to_sheet(l[0]), ub.to_sheet(l[1])], view_pick, &hatch_clear);
                }
            }
            // Drawing properties › Views › View and region hatches' pen and
            // colour, ahead of Edit hatch section's own.
            let hatch_lines = cad_mark.0..g.lines.len();
            if !hatch_lines.is_empty() {
                if let Some(rgb) = vt.hatch_line.color {
                    g.colors.insert(hatch_colors0, super::sheet::ColorSpan { lines: hatch_lines.clone(), texts: 0..0, fills: 0..0, rgb });
                }
                if (vt.hatch_line.thickness - LineStyle::Thin.width_mm()).abs() > 1e-9 {
                    g.pens.insert(hatch_pens0, super::sheet::PenSpan { centered: false, lines: hatch_lines, width_mm: vt.hatch_line.thickness, dashes: Vec::new() });
                }
            }
            g.cad_since(cad_mark, CadLayer::ViewHatches);
            // Broken-out profiles (live drw-broken-out-section: the profile a SPLINE on VISIBLE; a polygon profile as a
            // polyline).
            for (index, b) in v.broken_out.iter().enumerate() {
                let pick = picks.id(PickTarget::BrokenOut { view: v.id, index });
                let outline = views::broken_out_outline(b);
                if outline.len() < 3 {
                    continue;
                }
                let mut closed = outline.clone();
                closed.push(outline[0]);
                let cad_mark = g.mark();
                let pieces = map_polyline(&pl, &closed);
                let whole = pieces.len() == 1;
                for mut piece in pieces {
                    if whole {
                        piece.pop();
                    }
                    g.lines.push(Polyline2 { points: piece, style: LineStyle::Visible, closed: whole, pick });
                }
                if b.spline && pl.breaks().is_empty() && g.lines.len() == cad_mark.0 + 1 {
                    let poles: Vec<[f64; 2]> = super::cad_objects::closed_spline_poles(&b.profile, super::cad_objects::SplineKnots::Centripetal).into_iter().map(|p| pl.to_sheet(p)).collect();
                    g.add_cad_spline(cad_mark.0, poles);
                }
                // Its depth point lost in an update: red (help V29; live's
                // dangling #DD5228).
                if geo.broken_out_lost.contains(&index) {
                    g.colors.push(super::sheet::ColorSpan { lines: cad_mark.0..g.lines.len(), texts: 0..0, fills: 0..0, rgb: [0xdd, 0x52, 0x28] });
                }
                g.cad_since(cad_mark, CadLayer::Visible);
            }
            if !v.broken_out.is_empty() {
                broken_out_jog_lines(&mut g, &pl, v, hatches_from);
            }
            // Detail boundary ("Show detail view profile"; none with "Clip
            // border to geometry"): solid, 0.15 mm (live's PDF and DXF
            // DETAIL_VIEW_BORDER; Detail profile lines style the parent's
            // circle). A Connected detail always has it (live greys both
            // options out, qa wf23-09).
            let cad_mark = g.mark();
            if v.detail_style == 1 || (!v.detail_hide_profile && !v.detail_clip_border) {
                if let Some(poly) = &geo.clip_poly {
                    g.lines.push(Polyline2 { points: poly.iter().map(|p| pl.to_sheet(*p)).collect(), style: LineStyle::Thin, closed: true, pick: view_pick });
                } else if let Some((c, r)) = geo.clip {
                    g.lines.push(Polyline2 { points: circle_points(pl.to_sheet(c), pl.len_to_sheet(r), 96), style: LineStyle::Thin, closed: true, pick: view_pick });
                }
            }
            let border = cad_mark.0..g.lines.len();
            pen_lines(&mut g, border, &super::PenProps::new(DETAIL_BORDER_PEN_MM));
            g.cad_since(cad_mark, CadLayer::DetailViewBorder);
            // Automatic centermarks on face-on circles and centerlines on
            // cylinders seen from the side.
            let auto_lines = v.auto_centerlines.unwrap_or(v.show_centerlines);
            if v.show_centerlines || auto_lines {
                let (ux, uy) = (pl.dir_to_sheet([1.0, 0.0]), pl.dir_to_sheet([0.0, 1.0]));
                let in_band = |p: [f64; 2]| pl.breaks().iter().any(|b| p[b.axis as usize] > b.a && p[b.axis as usize] < b.b);
                let mark = g.mark();
                // One mark per hole or boss axis seen end-on, sized to its
                // largest cylinder, hidden ones too (live 1857: pipeflange's
                // bolt holes to their r 4 counterbore, its radial hole in the
                // Right view; knob-tim's four circles one mark); and per
                // other full circle.
                let mut circles: Vec<([f64; 2], f64)> = Vec::new();
                let full = geo.full_circles().into_iter().map(|(c, r, _)| (c, r));
                for (c, r) in geo.ends.iter().copied().chain(full).filter(|_| v.show_centerlines) {
                    match circles.iter_mut().find(|(o, _)| centermark_key(*o) == centermark_key(c)) {
                        Some(k) => k.1 = k.1.max(r),
                        None => circles.push((c, r)),
                    }
                }
                for (c, r) in circles {
                    // Deleted one by one (select + Delete).
                    let key = centermark_key(c);
                    if in_band(c) || v.deleted_centermarks.contains(&key) {
                        continue;
                    }
                    let view_pick = picks.id(PickTarget::AutoCentermark { view: v.id, center: key });
                    // Construction geometry › Centermarks (live asb 10-22 b): Onshape adds
                    // 0.045 in to Mark size (a) and Gap size (g); a continuous cross ±a,
                    // then ☑ Extended lines: four center lines from a + g to r + a + g.
                    const HIDDEN: f64 = 0.045 * 25.4;
                    let (c, r) = (pl.to_sheet(c), pl.len_to_sheet(r));
                    let (a, gap) = (vt.centermark_mark_size + HIDDEN, vt.centermark_gap_size + HIDDEN);
                    // At the default sizes a circle smaller than the cross and
                    // gap shrinks them to 0.7 r (live 1857: r 2 mm, cross ±0.028
                    // in, gap 0.027); one larger keeps them (clamp-guillem's
                    // r 0.108 in, drw2-k's 0.098: ±0.045, gap 0.045); set sizes
                    // stay (live asb 10-22 b).
                    let auto = vt.centermark_mark_size == 0.0 && vt.centermark_gap_size == 0.0;
                    let k = if auto && r < a + gap { 0.7 * r / (a + gap) } else { 1.0 };
                    let (a, gap) = (a * k, gap * k);
                    let at = |u: [f64; 2], t: f64| [c[0] + u[0] * t, c[1] + u[1] * t];
                    let first = g.lines.len();
                    // Turned with Align centermark.
                    let turn = v.centermark_angles.iter().find(|(k, _)| *k == key).map(|(_, a)| *a).unwrap_or(0.0);
                    let (ux, uy) = if turn != 0.0 { (rotate2(ux, turn), rotate2(uy, turn)) } else { (ux, uy) };
                    // Its arms dragged longer (live2 drw-centermark follow-up).
                    let ext = v.centermark_extensions.iter().find(|(k, _)| same_centre(*k, key)).map_or(0.0, |(_, e)| e.max(0.0));
                    let cross = if vt.centermark_extended { a } else { a + ext };
                    for u in [ux, uy] {
                        g.lines.push(Polyline2 { points: vec![at(u, -cross), at(u, cross)], style: LineStyle::Thin, closed: false, pick: view_pick });
                    }
                    if vt.centermark_extended {
                        for u in [ux, uy, [-ux[0], -ux[1]], [-uy[0], -uy[1]]] {
                            g.lines.push(Polyline2 { points: vec![at(u, a + gap), at(u, r + a + gap + ext)], style: LineStyle::Centerline, closed: false, pick: view_pick });
                        }
                    }
                    // Shown while it is hovered or selected or its view is (live2 drw-centermark): orange at the
                    // arm ends, blue at the centre.
                    let reach = if vt.centermark_extended { r + a + gap + ext } else { cross };
                    for u in [ux, uy, [-ux[0], -ux[1]], [-uy[0], -uy[1]]] {
                        g.grips.push(super::sheet::Grip { pick: view_pick, pos: at(u, reach), kind: super::sheet::GripKind::Jog });
                    }
                    g.grips.push(super::sheet::Grip { pick: view_pick, pos: c, kind: super::sheet::GripKind::Origin });
                    auto_marks.push((v.id, key, first..g.lines.len()));
                }
                g.cad_since(mark, CadLayer::Centermarks);
                if let Some(c) = vt.centermark_color {
                    g.color_since(mark, c);
                }
                let marks = mark.0..g.lines.len();
                pen_lines(&mut g, marks, &super::PenProps::new(vt.centermark_thickness));
                let mark = g.mark();
                for a in geo.axes.iter().filter(|_| auto_lines) {
                    for piece in map_polyline(&pl, &[a[0], a[1]]) {
                        let (p, q) = (piece[0], piece[piece.len() - 1]);
                        let d = [q[0] - p[0], q[1] - p[1]];
                        let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
                        if l < 1e-6 {
                            continue;
                        }
                        let u = [d[0] / l * 2.5, d[1] / l * 2.5];
                        g.lines.push(Polyline2 { points: vec![[p[0] - u[0], p[1] - u[1]], [q[0] + u[0], q[1] + u[1]]], style: LineStyle::Centerline, closed: false, pick: view_pick });
                    }
                }
                if let Some(c) = vt.centerline_color {
                    g.color_since(mark, c);
                }
                if g.lines.len() > mark.0 {
                    let dashes = LineStyle::Centerline.dashes().iter().map(|d| d * vt.centerline_dashes.max(0.01)).collect();
                    g.pens.push(super::sheet::PenSpan { centered: false, lines: mark.0..g.lines.len(), width_mm: vt.centerline_thickness, dashes });
                }
            }
            // Center of mass indicator: a circle with two opposite quarters filled.
            if let Some(com) = geo.com {
                let c = pl.to_sheet(com);
                let r = drawing.props.com_diameter / 2.0;
                g.lines.push(Polyline2 { points: circle_points(c, r, 48), style: LineStyle::Thin, closed: true, pick: view_pick });
                for q in [0.0, std::f64::consts::PI] {
                    let mut pts = vec![c];
                    pts.extend((0..=8).map(|i| {
                        let t = q + i as f64 / 8.0 * std::f64::consts::FRAC_PI_2;
                        [c[0] + r * t.cos(), c[1] + r * t.sin()]
                    }));
                    g.fills.push(Fill2 { points: pts });
                }
                g.lines.push(Polyline2 { points: vec![[c[0] - r, c[1]], [c[0] + r, c[1]]], style: LineStyle::Thin, closed: false, pick: view_pick });
                g.lines.push(Polyline2 { points: vec![[c[0], c[1] - r], [c[0], c[1] + r]], style: LineStyle::Thin, closed: false, pick: view_pick });
            }
            // Flat pattern views: each bend region's two tangent edges (solid)
            // with its bend line between them (Views › Flat pattern views: up /
            // down line style and color), the bend note along it on its left
            // ("UP 90.0° R.091"), and form centermarks.
            let vt = &drawing.props.view_tab;
            if !v.hide_bend_lines {
                for b in &geo.bends {
                    let d = [b.b[0] - b.a[0], b.b[1] - b.a[1]];
                    let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-12);
                    let n = [-d[1] / l * b.width / 2.0, d[0] / l * b.width / 2.0];
                    let mark = g.mark();
                    for k in [-1.0, 1.0] {
                        let side = [[b.a[0] + n[0] * k, b.a[1] + n[1] * k], [b.b[0] + n[0] * k, b.b[1] + n[1] * k]];
                        for piece in map_polyline(&pl, &side) {
                            g.lines.push(Polyline2 { points: piece, style: LineStyle::Thin, closed: false, pick: view_pick });
                        }
                    }
                    g.cad_since(mark, CadLayer::BendTangentLines);
                    if let Some(c) = vt.bend_tangent_color {
                        g.color_since(mark, c);
                    }
                    // Flat pattern views › Bend tangent edges' pen.
                    let tangent = mark.0..g.lines.len();
                    pen_lines(&mut g, tangent, &super::PenProps::new(vt.bend_tangent_thickness));
                    let (kind, color) = if b.up { (vt.bend_up_line, vt.bend_up_color) } else { (vt.bend_down_line, vt.bend_down_color) };
                    let style = match kind {
                        0 => LineStyle::Thin,
                        1 => LineStyle::Hidden,
                        _ => LineStyle::Centerline,
                    };
                    let mark = g.mark();
                    for piece in map_polyline(&pl, &[b.a, b.b]) {
                        g.lines.push(Polyline2 { points: piece, style, closed: false, pick: view_pick });
                    }
                    g.cad_since(mark, if b.up { CadLayer::BendLinesUp } else { CadLayer::BendLinesDown });
                    if let Some(c) = color {
                        g.color_since(mark, c);
                    }
                    // Flat pattern views › All bend lines' pen.
                    let bend = mark.0..g.lines.len();
                    pen_lines(&mut g, bend, &super::PenProps::new(vt.bend_lines_thickness));
                }
            }
            // Forms (live "dx (2026-10-27, P3) flat pattern line styles"): an
            // up form always, in Flat pattern views › Form up's style (Center
            // by default); a down form only with hidden lines shown, in Form
            // down's. Counterbore / countersink heads the same way, in
            // Counterbore/Countersink up / down's.
            let forms = geo.flat_forms.iter().map(|(pts, up)| (pts, *up, if *up { 3 } else { 4 }));
            let heads = geo.flat_heads.iter().map(|(pts, up)| (pts, *up, if *up { 0 } else { 1 }));
            // Tears go through the sheet: always shown, in Form tear's style.
            let tears = geo.flat_tears.iter().map(|pts| (pts, true, 2));
            for (pts, up, row) in forms.chain(heads).chain(tears) {
                if !up && v.style != RenderStyle::HiddenLinesVisible {
                    continue;
                }
                let (kind, color) = vt.flat_lines.get(row).copied().unwrap_or((2, None));
                let style = match kind {
                    0 => LineStyle::Visible,
                    1 => LineStyle::Hidden,
                    _ => LineStyle::Centerline,
                };
                let mark = g.mark();
                for piece in map_polyline(&pl, pts) {
                    g.lines.push(Polyline2 { points: piece, style, closed: false, pick: view_pick });
                }
                if let Some(c) = color {
                    g.color_since(mark, c);
                }
            }
            if !v.hide_bend_notes && !geo.bends.is_empty() {
                let ts = drawing.props.ann_type(super::sheet::AnnType::BendNotes);
                let th = ts.height.unwrap_or(drawing.props.ann_text_height);
                let mark = g.mark();
                for b in &geo.bends {
                    let (pa, pb) = (pl.to_sheet(b.a), pl.to_sheet(b.b));
                    let mut ang = (pb[1] - pa[1]).atan2(pb[0] - pa[0]);
                    if ang > std::f64::consts::FRAC_PI_2 + 1e-9 {
                        ang -= std::f64::consts::PI;
                    } else if ang <= -std::f64::consts::FRAC_PI_2 + 1e-9 {
                        ang += std::f64::consts::PI;
                    }
                    let f = super::DimFormat::default();
                    let text = format!("{} {} R{}", if b.up { "UP" } else { "DOWN" }, format::dim_text(drawing, &f, b.angle, true, "").main, format::format_len(drawing, &f, b.radius));
                    let mid = [(pa[0] + pb[0]) / 2.0, (pa[1] + pb[1]) / 2.0];
                    // Beside the bend region, on its left.
                    let off = b.width / 2.0 * pl.scale * 1000.0 + th * 0.4;
                    g.texts.push(Text2 { pos: [mid[0] - ang.sin() * off, mid[1] + ang.cos() * off], height: th, text, angle: ang, anchor: Anchor::BottomCenter, pick: view_pick });
                }
                if let Some(c) = ts.color.or(drawing.props.ann_color) {
                    g.color_since(mark, c);
                }
            }
            // Cosmetic threads at the major diameter, thin (live 10-26 d, sheet
            // y up): ANSI four 60° arcs, each ending on an axis with 30° gaps
            // after it (30°–90°, 120°–180°, 210°–270°, 300°–360°; measured on
            // drawing/ui2-ct-end-ANSI-2x); ISO and JIS one arc of about three
            // quarters (ISO's gap from 188.5° to 270.5°, JIS's from 7.5° to
            // 79.5°).
            let thread_mark = g.mark();
            if !geo.threads.is_empty() {
                // Drawing properties › Views › Cosmetic threads › Thread
                // style, else the sheet's standard.
                let style = vt.thread_style.unwrap_or(if sheet.size.is_ansi() { super::ThreadStyle::Ansi } else { super::ThreadStyle::Iso });
                let arcs: &[(f64, f64)] = match style {
                    super::ThreadStyle::Ansi => &[(30.0, 90.0), (120.0, 180.0), (210.0, 270.0), (300.0, 360.0)],
                    super::ThreadStyle::Iso => &[(-89.5, 188.5)],
                    super::ThreadStyle::Jis => &[(79.5, 367.5)],
                };
                for (c, r) in &geo.threads {
                    for &(a0, a1) in arcs {
                        let (a0, a1) = (a0.to_radians(), a1.to_radians());
                        let n = ((a1 - a0) / std::f64::consts::TAU * 48.0).ceil().max(4.0) as usize;
                        let pts: Vec<[f64; 2]> = (0..=n).map(|i| a0 + (a1 - a0) * i as f64 / n as f64).map(|t| [c[0] + r * t.cos(), c[1] + r * t.sin()]).collect();
                        for piece in map_polyline(&pl, &pts) {
                            g.lines.push(Polyline2 { points: piece, style: LineStyle::Thin, closed: false, pick: view_pick });
                        }
                    }
                }
            }
            // From the side (live request 1644): hidden / dashed thin lines,
            // a section's thread end and ticks thin solid.
            for (pts, solid) in &geo.side_threads {
                for piece in map_polyline(&pl, pts) {
                    g.lines.push(Polyline2 { points: piece, style: if *solid { LineStyle::Thin } else { LineStyle::Hidden }, closed: false, pick: view_pick });
                }
            }
            if g.lines.len() > thread_mark.0 && geo.side_threads.is_empty() {
                let lines = thread_mark.0..g.lines.len();
                let st = g.lines[lines.start].style;
                g.pens.push(super::sheet::PenSpan { centered: false, lines, width_mm: vt.thread_line.thickness, dashes: st.dashes().iter().map(|d| d * vt.thread_dashes.max(0.01)).collect() });
            }
            color_lines_since(&mut g, thread_mark, vt.thread_line.color);
            // Explode lines of an exploded assembly view: dashed, with
            // Drawing properties › Views › Exploded lines' thickness, dashes
            // and colour (drawing.md S30).
            let explode_mark = g.mark();
            for [a, b] in &geo.explode_lines {
                for piece in map_polyline(&pl, &[*a, *b]) {
                    g.lines.push(Polyline2 { points: piece, style: LineStyle::Hidden, closed: false, pick: view_pick });
                }
            }
            if g.lines.len() > explode_mark.0 {
                let lines = explode_mark.0..g.lines.len();
                g.pens.push(super::sheet::PenSpan { centered: false, lines, width_mm: vt.exploded_thickness, dashes: LineStyle::Hidden.dashes().iter().map(|d| d * vt.exploded_dashes.max(0.01)).collect() });
            }
            color_lines_since(&mut g, explode_mark, vt.exploded_color);
            // Flat pattern views › Form centermarks: style and colour.
            let form_mark = g.mark();
            let form_style = match vt.form_centermark_line {
                0 => LineStyle::Thin,
                1 => LineStyle::Hidden,
                _ => LineStyle::Centerline,
            };
            for m in &geo.form_marks {
                let c = pl.to_sheet(*m);
                let arm = 1.5;
                g.lines.push(Polyline2 { points: vec![[c[0] - arm, c[1]], [c[0] + arm, c[1]]], style: form_style, closed: false, pick: view_pick });
                g.lines.push(Polyline2 { points: vec![[c[0], c[1] - arm], [c[0], c[1] + arm]], style: form_style, closed: false, pick: view_pick });
            }
            color_lines_since(&mut g, form_mark, vt.form_centermark_color);
            // Break lines.
            let cad_mark = g.mark();
            let break_mark = g.mark();
            for br in pl.breaks() {
                // A synchronized break is the parent's: picking it picks the view.
                let pick = if br.inherited { view_pick } else { picks.id(PickTarget::BreakLine { view: v.id, index: br.index as usize }) };
                let style = br.style;
                let other = 1 - br.axis as usize;
                // Past the geometry: 0.1 in on ANSI (live drw-break-view-straight.dxf); ISO not captured.
                let margin = if drawing.is_ansi() { 2.54 } else { 3.0 } / (pl.scale * 1000.0);
                let (o0, o1) = (geo.min[other] - margin, geo.max[other] + margin);
                let nrm = pl.dir_to_sheet(if br.axis == 0 { [1.0, 0.0] } else { [0.0, 1.0] });
                for at in [br.a, br.b] {
                    let pt = |o: f64| {
                        let mut q = [0.0; 2];
                        q[br.axis as usize] = at;
                        q[other] = o;
                        pl.to_sheet(q)
                    };
                    let (s0, s1) = (pt(o0), pt(o1));
                    let pts = break_line_points(s0, s1, nrm, style);
                    g.lines.push(Polyline2 { points: pts, style: LineStyle::Thin, closed: false, pick });
                    if !br.inherited {
                        g.grips.push(super::sheet::Grip { pick, pos: [(s0[0] + s1[0]) / 2.0, (s0[1] + s1[1]) / 2.0], kind: super::sheet::GripKind::End });
                    }
                }
            }
            // Drawing properties › Views › Break views › Break lines.
            if g.lines.len() > break_mark.0 && (vt.break_line.thickness - LineStyle::Thin.width_mm()).abs() > 1e-9 {
                let lines = break_mark.0..g.lines.len();
                pen_lines(&mut g, lines, &vt.break_line);
            }
            color_lines_since(&mut g, break_mark, vt.break_line.color);
            g.cad_since(cad_mark, CadLayer::BreakLines);
            // (A part that no longer resolves leaves the view blank: live2 errors-1118.)
            if let Some(err) = geo.error.as_ref().filter(|e| e.as_str() != super::views::PART_NOT_RESOLVED)
                && geo.edges.is_empty()
            {
                g.texts.push(Text2 { pos: pl.position, height: 3.0, text: err.clone(), angle: 0.0, anchor: Anchor::Center, pick: view_pick });
                g.rect(pl.min[0], pl.min[1], pl.max[0], pl.max[1], LineStyle::Thin);
                if let Some(l) = g.lines.last_mut() {
                    l.pick = view_pick;
                }
            }
            // Labels below the view, every line at Drawing properties › Views ›
            // View labels' height (live drawing/1030: "DETAIL B" and "SCALE
            // 4:1" alike, 0.12 in).
            let lh = vt.view_label_height.unwrap_or(drawing.props.ann_text_height);
            let mut label_lines: Vec<(String, f64)> = Vec::new();
            // The view's own Prefix / Suffix (View properties), else the
            // drawing's prefix; one label line per text line.
            let affixed = |prefix: &str, letter: String| -> Vec<(String, f64)> {
                let text = format!("{} {letter} {}", v.label_prefix.as_deref().unwrap_or(prefix), v.label_suffix.as_deref().unwrap_or(""));
                text.lines().map(str::trim).filter(|l| !l.is_empty()).map(|l| (l.to_string(), lh)).collect()
            };
            // View properties › View label / Scale label (qa VIEW-LABEL-TOGGLE).
            let shown = !v.hide_label;
            match &v.kind {
                ViewKind::Section { label, .. } | ViewKind::AlignedSection { label, .. } if shown => label_lines.extend(affixed(&vt.section_prefix, format!("{label} - {label}"))),
                ViewKind::Detail { label, .. } => {
                    // A Connected profile's line names the view: its label is the scale alone (live
                    // drw-detail-view-profile-connected: "SCALE 2:1").
                    if shown && v.detail_style != 1 {
                        label_lines.extend(affixed(&vt.detail_prefix, label.clone()));
                    }
                    if v.scale_label_shown() {
                        label_lines.push((format!("SCALE {}", views::view_scale_text(sheet, v.id)), lh));
                    }
                }
                ViewKind::Auxiliary { .. } if shown => {
                    if let Some(a) = v.aux_ref.as_ref().filter(|a| !a.letter.is_empty()) {
                        let l = if vt.aux_double_label { format!("{0} - {0}", a.letter) } else { a.letter.clone() };
                        label_lines.push((format!("{} {l} {}", vt.aux_prefix, vt.aux_suffix).trim().to_string(), lh));
                    }
                }
                _ => {}
            }
            let auto_label = matches!(v.kind, ViewKind::Section { .. } | ViewKind::Detail { .. } | ViewKind::AlignedSection { .. });
            let user_label = v.label.as_ref().filter(|l| !l.is_empty() && !auto_label);
            if let Some(l) = user_label {
                label_lines.push((expand(l), lh));
            }
            // Scale label: View properties › Scale label, else with a view label
            // when the view has its own scale.
            if !matches!(v.kind, ViewKind::Detail { .. }) && v.scale_label.unwrap_or(user_label.is_some() && v.scale.is_some()) {
                label_lines.push((format!("SCALE {}", views::view_scale_text(sheet, v.id)), lh));
            }
            // Live (behaviours "view labels", asb 10-20 u): the label is its
            // own selectable item, moved freely by `label_at`.
            let label_pick = picks.id(PickTarget::ViewLabel(v.id));
            let at = v.label_at.unwrap_or_default();
            // A detail's label hangs under its whole profile, centred on it, clipped border or not: under a circle
            // by 0.1 r + half the label height (live dx hatch-1122: r 10.04 / 25.09 / 39.64 -> 2.53 / 4.03 / 5.49 at
            // 3.05 mm), under a drawn profile 5.3 mm.
            let profile = matches!(v.kind, ViewKind::Detail { .. }).then(|| match (&geo.clip_poly, geo.clip) {
                (Some(poly), _) => poly.iter().map(|q| pl.to_sheet(*q)).fold(None, |b: Option<([f64; 2], [f64; 2], f64)>, q| Some(b.map_or((q, q, 5.3), |(lo, hi, gap)| ([lo[0].min(q[0]), lo[1].min(q[1])], [hi[0].max(q[0]), hi[1].max(q[1])], gap)))),
                (None, Some((c, r))) => {
                    let (c, r) = (pl.to_sheet(c), pl.len_to_sheet(r));
                    Some(([c[0] - r, c[1] - r], [c[0] + r, c[1] + r], 0.1 * r + lh / 2.0))
                }
                _ => None,
            }).flatten();
            let (lo, hi, gap) = match profile {
                Some(p) => p,
                // A detail without its profile hangs its label closer; every other view under its frame (live
                // section-label-gap-1123 DXFs: 5.160 mm under the lines at 1:1, 5.524 at 2:1).
                None => (pl.min, pl.max, if matches!(v.kind, ViewKind::Detail { .. }) { 3.02 } else { frame_gap(pl.min, pl.max) }),
            };
            let mut y = lo[1] - gap;
            let label_mark = g.texts.len();
            // Hung from their tops (live's DXF: every view label's MTEXT attached top centre).
            for (text, height) in label_lines {
                g.texts.push(Text2 { pos: [(lo[0] + hi[0]) / 2.0 + at[0], y + at[1]], height, text, angle: 0.0, anchor: Anchor::TopCenter, pick: label_pick });
                y -= height + 2.0;
            }
            // A view placed with a tool, or Create drawing's base or pictorial view at a scale other than 1:1, keeps its
            // label when it says nothing: live's DXF has an empty MTEXT there (the exchange suite's drawings at 1:2 to
            // 1:50: Front and Isometric each one, the Right and Top projected beside Front none; its three at 1:1 none;
            // tool-placed views at any scale). Nothing to pick or drag on the sheet.
            let pictorial = matches!(v.kind, ViewKind::Projected { .. }) && views::projected_direction(sheet, v.id).is_some_and(|d| d[0] != 0.0 && d[1] != 0.0);
            let scaled = (views::view_scale(sheet, v.id) - 1.0).abs() > 1e-12;
            let plain = matches!(v.kind, ViewKind::Base { .. } | ViewKind::Projected { .. });
            if g.texts.len() == label_mark && plain && (v.placed || scaled && (matches!(v.kind, ViewKind::Base { .. }) || pictorial)) {
                g.texts.push(Text2 { pos: [(pl.min[0] + pl.max[0]) / 2.0 + at[0], pl.min[1] - frame_gap(pl.min, pl.max) + at[1]], height: lh, text: String::new(), angle: 0.0, anchor: Anchor::TopCenter, pick: 0 });
            }
            g.cad_text_style_since(label_mark, CadTextStyle::ViewLabel);
            // Live's DXF: a label of several lines is one MTEXT ("DETAIL A ^JSCALE 2:1").
            if g.texts.len() > label_mark + 1 {
                g.cad_mtext_since(label_mark, 0.0, 0.0, false);
            }
            if let Some(font) = vt.view_label_font.clone().filter(|_| g.texts.len() > label_mark) {
                g.fonts.push(super::sheet::FontSpan { texts: label_mark..g.texts.len(), font });
            }
            if let Some(rgb) = vt.view_label_color {
                g.color_since((g.lines.len(), label_mark, g.fills.len()), rgb);
            }
            // Its cutting line's point lost: the whole section view red, its
            // outline, hatch and title (live request 1625).
            if v.cut_lost {
                g.color_since(own_mark, LOST_RED);
            }
        }
        // A linked view's parent is on another sheet: its indicator is drawn there.
        if sheet.parent_of(v.id).is_some_and(|p| p.is_ghost()) {
            continue;
        }
        // Cutting line / detail circle in the parent.
        let cad_mark = g.mark();
        match &v.kind {
            ViewKind::Section { parent, label, .. } | ViewKind::AlignedSection { parent, label, .. } => {
                if let (Some(ppl), Some(cut)) = (place(*parent), views::section_cut(sheet, v.id)) {
                    let pick = picks.id(PickTarget::SectionLine(v.id));
                    let pts = cut_line_points(&cut, &ppl);
                    let n = pts.len();
                    // Drawing properties › Views › Section views: the cutting
                    // line's pen and colour, its arrowheads and label.
                    let vtab = &drawing.props.view_tab;
                    let cut_line = g.lines.len();
                    g.lines.push(Polyline2 { points: pts.clone(), style: LineStyle::Section, closed: false, pick });
                    pen_lines(&mut g, cut_line..cut_line + 1, &vtab.section_line);
                    // Thick strokes at the jogs; an aligned section's bend has none (live asbas-9, its PDF and DXF).
                    let jogs = if matches!(v.kind, ViewKind::AlignedSection { .. }) { 0 } else { pts.len().saturating_sub(1) };
                    for k in 1..jogs {
                        let c = pts[k];
                        for nb in [pts[k - 1], pts[k + 1]] {
                            let d = [nb[0] - c[0], nb[1] - c[1]];
                            let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-9);
                            let e = [c[0] + d[0] / l * 4.0f64.min(l), c[1] + d[1] / l * 4.0f64.min(l)];
                            g.lines.push(Polyline2 { points: vec![c, e], style: LineStyle::Border, closed: false, pick });
                        }
                    }
                    let sight0 = ppl.dir_to_sheet([-cut.toward_view[0], -cut.toward_view[1]]);
                    let leg0 = [pts[1][0] - pts[0][0], pts[1][1] - pts[0][1]];
                    let leg_n = [pts[n - 1][0] - pts[n - 2][0], pts[n - 1][1] - pts[n - 2][1]];
                    let turn = leg_n[1].atan2(leg_n[0]) - leg0[1].atan2(leg0[0]);
                    // Each end (live qa4-r5-s11.dxf, drw2-k): from the line a
                    // solid shaft a twelfth of an arrow wide and an arrow long
                    // along the line of sight, the arrow beyond it (its tip
                    // two arrows out), the letter past the tip.
                    let a = vtab.section_arrow.size.unwrap_or(drawing.props.ann_arrow);
                    let h = vtab.section_label.height.unwrap_or(drawing.props.ann_text_height);
                    let t0 = g.texts.len();
                    for (end, sight, off) in [(pts[0], sight0, v.cut_letters[0]), (pts[n - 1], rotate2(sight0, turn), v.cut_letters[1])] {
                        let neck = [end[0] + sight[0] * a, end[1] + sight[1] * a];
                        let tip = [end[0] + sight[0] * 2.0 * a, end[1] + sight[1] * 2.0 * a];
                        let w = [-sight[1] * a / 24.0, sight[0] * a / 24.0];
                        g.outlined_fills.push(g.fills.len());
                        g.fills.push(Fill2 { points: vec![[end[0] - w[0], end[1] - w[1]], [neck[0] - w[0], neck[1] - w[1]], [neck[0] + w[0], neck[1] + w[1]], [end[0] + w[0], end[1] + w[1]]] });
                        g.arrow_as(tip, sight, a, vtab.section_arrow.kind);
                        cut_arrows.push((pick, end, tip));
                        let at = [tip[0] + sight[0] * 1.1 * h + off[0], tip[1] + sight[1] * 1.1 * h + off[1]];
                        g.texts.push(Text2 { pos: at, height: h, text: label.clone(), angle: 0.0, anchor: Anchor::Center, pick });
                    }
                    color_lines_since(&mut g, cad_mark, vtab.section_line.color);
                    label_since(&mut g, t0, &vtab.section_label);
                    // The model point it follows: a light-blue round grip (live
                    // 25787; dragging the line from it onto another point
                    // re-attaches it).
                    if let Some((_, at)) = &v.cut_anchor {
                        g.grips.push(super::sheet::Grip { pick, pos: ppl.to_sheet(*at), kind: super::sheet::GripKind::Origin });
                    }
                    // Its point lost (live 1625): the line, arrows and letters
                    // red, a red dot where the point was.
                    if v.cut_lost {
                        if let Some((_, at)) = &v.cut_anchor {
                            g.fills.push(Fill2 { points: circle_points(ppl.to_sheet(*at), 0.8, 12) });
                        }
                        g.color_since(cad_mark, LOST_RED);
                    }
                }
            }
            // Auxiliary view reference indicator: a viewing-plane line beside
            // the edge with arrows along the line of sight and the letter.
            ViewKind::Auxiliary { parent, .. } => {
                if let (Some(ppl), Some(a)) = (place(*parent), v.aux_ref.as_ref().filter(|a| a.show && drawing.props.view_tab.aux_indicator))
                    && let Some(ind) = aux_indicator(sheet, v.id, &ppl, views.get(parent).map(|g| g.as_ref()))
                {
                    let pick = picks.id(PickTarget::AuxIndicator(v.id));
                    let sight = [-ind.ns[0], -ind.ns[1]];
                    // Drawing properties › Views › Auxiliary views: viewing
                    // lines, arrowheads, viewing line label.
                    let vtab = &drawing.props.view_tab;
                    // Drawing properties › Views › Auxiliary views › Arrowhead: 0.18 in by default (live asbu, drw-auxiliary-view).
                    let head = vtab.aux_arrow.size.unwrap_or(AUX_HEAD);
                    let letter_h = vtab.aux_label.height.unwrap_or(AUX_LETTER);
                    let t0 = g.texts.len();
                    // Arrow style (live u-933): one arrow from the line's middle
                    // toward the edge and the letter beside it; no line.
                    if drawing.props.view_tab.aux_arrow_format {
                        let tail = ind.mid;
                        let neck = [tail[0] + sight[0] * AUX_SHAFT, tail[1] + sight[1] * AUX_SHAFT];
                        g.lines.push(Polyline2 { points: vec![tail, neck], style: LineStyle::Thin, closed: false, pick });
                        g.arrow_as([neck[0] + sight[0] * AUX_HEAD, neck[1] + sight[1] * AUX_HEAD], sight, head, vtab.aux_arrow.kind);
                        g.texts.push(Text2 { pos: aux_arrow_letter(&ind, a), height: letter_h, text: a.letter.clone(), angle: 0.0, anchor: Anchor::Center, pick });
                    } else {
                        let line = g.lines.len();
                        g.lines.push(Polyline2 { points: ind.elbows.to_vec(), style: LineStyle::Phantom, closed: false, pick });
                        pen_lines(&mut g, line..line + 1, &vtab.aux_line);
                        for ((elbow, tip), letter) in ind.elbows.into_iter().zip(ind.tips).zip(ind.letters) {
                            // The shaft a filled band a twelfth of an arrow wide (live drw-auxiliary-view.dxf: a SOLID).
                            let neck = [elbow[0] + sight[0] * AUX_SHAFT, elbow[1] + sight[1] * AUX_SHAFT];
                            let w = [-sight[1] * head / 24.0, sight[0] * head / 24.0];
                            g.outlined_fills.push(g.fills.len());
                            g.fills.push(Fill2 { points: vec![[elbow[0] - w[0], elbow[1] - w[1]], [neck[0] - w[0], neck[1] - w[1]], [neck[0] + w[0], neck[1] + w[1]], [elbow[0] + w[0], elbow[1] + w[1]]] });
                            g.arrow_as(tip, sight, head, vtab.aux_arrow.kind);
                            g.texts.push(Text2 { pos: letter, height: letter_h, text: a.letter.clone(), angle: 0.0, anchor: Anchor::Center, pick });
                        }
                    }
                    color_lines_since(&mut g, cad_mark, vtab.aux_line.color);
                    label_since(&mut g, t0, &vtab.aux_label);
                }
            }
            ViewKind::Detail { parent, center, radius, label } => {
                if let Some(ppl) = place(*parent) {
                    let pick = picks.id(PickTarget::DetailCircle(v.id));
                    let c = ppl.to_sheet(*center);
                    let r = ppl.len_to_sheet(*radius);
                    // Drawing properties › Views › Detail views: the profile's
                    // pen and colour, arrowheads, label.
                    let vtab = &drawing.props.view_tab;
                    let h = vtab.detail_label.height.unwrap_or(drawing.props.ann_text_height);
                    let a = vtab.detail_arrow.size.unwrap_or(drawing.props.ann_arrow);
                    let t0 = g.texts.len();
                    // The profile in the source view.
                    let outline: Vec<[f64; 2]> = match v.detail_profile.as_ref().filter(|p| p.len() >= 3) {
                        Some(p) => p.iter().map(|q| ppl.to_sheet(*q)).collect(),
                        None => circle_points(c, r, 96),
                    };
                    let top_right = outline.iter().copied().fold([f64::MIN, f64::MIN], |m, p| if p[0] + p[1] > m[0] + m[1] { p } else { m });
                    // In line on a circle (live qa4 r5 s11 2n, qa4-r5-s11.dxf):
                    // the label on the circle at 0°, the circle broken
                    // around it, an arrow each side along the circle
                    // pointing at it, tips 0.75 of the text height away.
                    // Drawing properties › Detail views › Detail profile lines: Phantom / Dashed / Solid.
                    let profile_line = match vtab.detail_line {
                        0 => LineStyle::Phantom,
                        1 => LineStyle::Hidden,
                        _ => LineStyle::Thin,
                    };
                    let in_line_circle = v.detail_profile.is_none() && v.detail_style != 1 && v.detail_style != 2 && v.detail_label_at.is_none();
                    if in_line_circle && r > 1e-6 {
                        let half = |chord: f64| 2.0 * (chord / (2.0 * r)).min(1.0).asin();
                        let tip_a = half(0.75 * h);
                        let base_a = (tip_a + half(a)).min(std::f64::consts::PI * 0.95);
                        let on = |t: f64| [c[0] + r * t.cos(), c[1] + r * t.sin()];
                        let n = 96;
                        let arc: Vec<[f64; 2]> = (0..=n).map(|i| on(base_a + (std::f64::consts::TAU - 2.0 * base_a) * i as f64 / n as f64)).collect();
                        let line = g.lines.len();
                        g.lines.push(Polyline2 { points: arc, style: profile_line, closed: false, pick });
                        pen_lines(&mut g, line..line + 1, &vtab.detail_pen);
                        for sign in [1.0, -1.0] {
                            let (tip, base) = (on(sign * tip_a), on(sign * base_a));
                            g.arrow_as(tip, [tip[0] - base[0], tip[1] - base[1]], a, vtab.detail_arrow.kind);
                        }
                        g.texts.push(Text2 { pos: on(0.0), height: h, text: label.clone(), angle: 0.0, anchor: Anchor::Center, pick });
                    } else {
                        let line = g.lines.len();
                        g.lines.push(Polyline2 { points: outline, style: profile_line, closed: true, pick });
                        pen_lines(&mut g, line..line + 1, &vtab.detail_pen);
                    }
                    match (v.detail_style, v.detail_label_at) {
                        // Connected: a dashed line from the profile to the detail view, no label.
                        (1, _) => {
                            let d = [pl.position[0] - c[0], pl.position[1] - c[1]];
                            let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-9);
                            let from = [c[0] + d[0] / l * r, c[1] + d[1] / l * r];
                            let to = [pl.position[0] - d[0] / l * (pl.max[0] - pl.min[0]) * 0.5, pl.position[1] - d[1] / l * (pl.max[1] - pl.min[1]) * 0.5];
                            g.lines.push(Polyline2 { points: vec![from, to], style: LineStyle::Hidden, closed: false, pick });
                        }
                        // Leader (or Add leader): the label away from the profile, an arrow to it.
                        (2, at) | (_, at @ Some(_)) => {
                            let at = at.map(|o| [c[0] + o[0], c[1] + o[1]]).unwrap_or([top_right[0] + 12.0, top_right[1] + 10.0]);
                            let d = [c[0] - at[0], c[1] - at[1]];
                            let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-9);
                            let tip = [c[0] - d[0] / l * r, c[1] - d[1] / l * r];
                            g.lines.push(Polyline2 { points: vec![at, tip], style: LineStyle::Thin, closed: false, pick });
                            g.arrow_as(tip, [d[0] / l, d[1] / l], a * 3.5 / 3.0, vtab.detail_arrow.kind);
                            g.texts.push(Text2 { pos: [at[0] - d[0] / l * 3.5, at[1] - d[1] / l * 3.5], height: h, text: label.clone(), angle: 0.0, anchor: Anchor::Center, pick });
                        }
                        // In line on another profile: the label beside it.
                        _ if !in_line_circle => {
                            g.texts.push(Text2 { pos: [top_right[0] + 3.0, top_right[1] + 3.0], height: h, text: label.clone(), angle: 0.0, anchor: Anchor::Center, pick });
                        }
                        _ => {}
                    }
                    color_lines_since(&mut g, cad_mark, vtab.detail_pen.color);
                    label_since(&mut g, t0, &vtab.detail_label);
                }
            }
            _ => {}
        }
        g.cad_since(cad_mark, if matches!(v.kind, ViewKind::Detail { .. }) { CadLayer::DetailViewParentBorder } else { CadLayer::SectionCuttingLine });
        // Live's DXF has a detail circle's letter on SKETCHED_GEOMETRY.
        if matches!(v.kind, ViewKind::Detail { .. }) && g.texts.len() > cad_mark.1 {
            g.cad.push(super::cad_layers::CadSpan { lines: 0..0, texts: cad_mark.1..g.texts.len(), fills: 0..0, layer: CadLayer::SketchedGeometry });
        }
    }

    // Annotations with resolved references.
    let (mut resolved, mut dangling, lost) = resolve_annotations(drawing, sheet, views, sources);
    // MBD datums from the Part Studio: anchored on their face in their view.
    let to_sheet_in = |id: ViewId, p: [f64; 2]| placements.iter().find(|pl| pl.id == id).map(|pl| pl.to_sheet(p)).unwrap_or(p);
    super::mbd::resolve_model_annotations(&mut resolved, views, sources, &to_sheet_in);
    let (ml, mt, mg) = (g.lines.len(), g.texts.len(), g.grips.len());
    // Note fields are matched only against annotation texts.
    let used_notes = std::cell::RefCell::new(Vec::<String>::new());
    let unresolved = std::cell::RefCell::new(Vec::<u64>::new());
    let env = Env { drawing, sheet, placements: &placements, views, sources, fields: &fields, revisions: &info.revisions, used: &used_notes, unresolved: &unresolved, auto_marks: &auto_marks, held: info.held_callout.as_ref() };
    let pens_before = g.pens.len();
    g.add_annotations(&resolved, &env);
    annotation_pens(&mut g, ml, pens_before, &drawing.props);
    for id in unresolved.into_inner() {
        if !dangling.contains(&id) {
            dangling.push(id);
        }
    }
    // A dangling annotation's fills (a datum's triangle, arrowheads) are red
    // with its lines and texts (qa DWG-DATUM-PASTE-RED; live dp-3).
    let red_fills: Vec<std::ops::Range<usize>> = g.annotation_fills.iter().filter(|(id, _)| dangling.contains(id)).map(|(_, r)| r.clone()).collect();
    for fills in red_fills {
        g.colors.push(super::sheet::ColorSpan { lines: 0..0, texts: 0..0, fills, rgb: LOST_RED });
    }
    // A Single centermark on an automatic one's circle picks as that mark's lines (live: Delete in its menu).
    for a in &resolved.annotations {
        if let AnnotationKind::Centermark { view, center, .. } = &a.kind
            && let Some((_, k, r)) = auto_marks.iter().find(|(v, k, _)| v == view && same_centre(*k, centermark_key(*center)))
        {
            let pick = picks.id(PickTarget::Annotation(a.id));
            for l in &mut g.lines[r.clone()] {
                l.pick = pick;
            }
            let auto = picks.id(PickTarget::AutoCentermark { view: *view, center: *k });
            for gr in g.grips.iter_mut().filter(|gr| gr.pick == auto) {
                gr.pick = pick;
            }
        }
    }
    let mut remap: HashMap<u32, u32> = HashMap::new();
    for a in &resolved.annotations {
        remap.insert((a.id & 0xFFFF_FFFF) as u32, picks.id(PickTarget::Annotation(a.id)));
        if a.inspection.is_some() {
            remap.insert(super::sheet::inspection_pick(a.id), picks.id(PickTarget::Inspection(a.id)));
        }
    }
    // Export layers by annotation kind (`annotation_cad_layers`).
    let kinds: HashMap<u32, (CadLayer, CadLayer)> = resolved.annotations.iter().map(|a| ((a.id & 0xFFFF_FFFF) as u32, annotation_cad_layers(&a.kind))).collect();
    // (Not over a layer the annotation gave a line itself: a callout's border.)
    let own = |i: usize| g.cad.iter().any(|s| s.lines.contains(&i));
    let line_kinds: Vec<Option<CadLayer>> = g.lines[ml..].iter().enumerate().map(|(i, l)| kinds.get(&l.pick).map(|k| k.0).filter(|_| !own(ml + i))).collect();
    let text_kinds: Vec<Option<CadLayer>> = g.texts[mt..].iter().map(|t| kinds.get(&t.pick).map(|k| k.1)).collect();
    g.cad_runs(ml, &line_kinds, mt, &text_kinds);
    // Notes' texts in Onshape-Standard-NoteStyle.
    let notes: std::collections::HashSet<u32> = resolved.annotations.iter().filter(|a| matches!(a.kind, AnnotationKind::Note { .. })).map(|a| (a.id & 0xFFFF_FFFF) as u32).collect();
    for i in mt..g.texts.len() {
        if notes.contains(&g.texts[i].pick) {
            g.cad_text_styles.push(super::cad_layers::CadTextStyleSpan { texts: i..i + 1, style: CadTextStyle::Note });
        }
    }
    for l in &mut g.lines[ml..] {
        l.pick = remap.get(&l.pick).copied().unwrap_or(0);
    }
    for t in &mut g.texts[mt..] {
        t.pick = remap.get(&t.pick).copied().unwrap_or(0);
    }
    // Annotations moved to a format layer take its color and lock with the
    // format (Formats › Locked); title block fields made notes stay
    // editable, as the fields are.
    let field_notes: std::collections::HashSet<u32> = resolved.annotations.iter().filter(|a| a.title_field.is_some()).map(|a| picks.id(PickTarget::Annotation(a.id))).collect();
    let moved: Vec<LayerSpan> = g.layers.iter().filter(|s| s.lines.start >= ml && s.texts.start >= mt).cloned().collect();
    for s in moved {
        if let Some(rgb) = s.layer.color(&drawing.props) {
            g.colors.push(super::sheet::ColorSpan { lines: s.lines.clone(), texts: s.texts.clone(), fills: s.fills.clone(), rgb });
        }
        format_layer_pens(&mut g, s.lines.clone(), s.layer, &drawing.props);
        if drawing.props.formats_locked {
            g.lines[s.lines.clone()].iter_mut().filter(|l| !field_notes.contains(&l.pick)).for_each(|l| l.pick = 0);
            g.texts[s.texts.clone()].iter_mut().filter(|t| !field_notes.contains(&t.pick)).for_each(|t| t.pick = 0);
        }
    }
    for gr in &mut g.grips[mg..] {
        gr.pick = remap.get(&gr.pick).copied().unwrap_or(0);
    }

    // Inserted images (borders when Drawing properties say so).
    for im in &sheet.images {
        g.images.push(super::sheet::GeomImage { pos: im.pos, size: im.size, data_base64: im.data_base64.clone(), rgb: None });
        if drawing.props.image_borders {
            let pick = picks.id(PickTarget::Image(im.id));
            let (p, s) = (im.pos, im.size);
            let image_mark = g.mark();
            g.lines.push(Polyline2 { points: vec![p, [p[0] + s[0], p[1]], [p[0] + s[0], p[1] + s[1]], [p[0], p[1] + s[1]]], style: LineStyle::Thin, closed: true, pick });
            g.cad_since(image_mark, CadLayer::Images);
        }
    }

    // Drawing sketch geometry and hatch regions.
    {
        let cell = std::cell::RefCell::new(&mut picks);
        let ent = |e: noshape_sketch::EntityId| cell.borrow_mut().id(PickTarget::SketchEntity(e.0));
        let hat = |h: u64| cell.borrow_mut().id(PickTarget::Hatch(h));
        let to_sheet = |v: ViewId, p: [f64; 2]| placements.iter().find(|pl| pl.id == v).map(|pl| pl.to_sheet(p));
        let sketch_mark = g.mark();
        let (pens0, colors0) = (g.pens.len(), g.colors.len());
        sheet.sketch.render(&mut g, &ent, &hat, &to_sheet);
        // Construction geometry › Sketch geometry: pen and colour, ahead of
        // each entity's own.
        let sk = &drawing.props.view_tab.sketch_line;
        let lines = sketch_mark.0..g.lines.len();
        if !lines.is_empty() {
            g.pens.insert(pens0, super::sheet::PenSpan { centered: false, lines: lines.clone(), width_mm: sk.thickness, dashes: Vec::new() });
            if let Some(rgb) = sk.color {
                g.colors.insert(colors0, super::sheet::ColorSpan { lines, texts: 0..0, fills: 0..0, rgb });
            }
        }
        g.cad_since(sketch_mark, CadLayer::SketchedGeometry);
        // Lines moved to a format layer (live S19, qa DWG-LINE-MENU): its
        // Formats colour and thickness, its export layer, locked with it.
        let moved: Vec<(u32, SheetLayer)> = sheet.sketch.styles.iter().filter(|(_, s)| !s.layer.is_drawing()).map(|(id, s)| (cell.borrow_mut().id(PickTarget::SketchEntity(*id)), s.layer)).collect();
        if !moved.is_empty() {
            for i in sketch_mark.0..g.lines.len() {
                let Some(&(_, layer)) = moved.iter().find(|(p, _)| *p == g.lines[i].pick) else { continue };
                if let Some(rgb) = layer.color(&drawing.props) {
                    g.colors.push(super::sheet::ColorSpan { lines: i..i + 1, texts: 0..0, fills: 0..0, rgb });
                }
                format_layer_pens(&mut g, i..i + 1, layer, &drawing.props);
                g.layers.push(LayerSpan { lines: i..i + 1, texts: 0..0, fills: 0..0, layer });
                if drawing.props.formats_locked {
                    g.lines[i].pick = 0;
                }
            }
        }
        // Styles panel › Thickness / Pitch scale of sketch entities (SK16):
        // their own pen, the dashes scaled.
        let pens: Vec<(u32, Option<f64>, Option<f64>, super::sheet_sketch::SketchLine)> = sheet
            .sketch
            .styles
            .iter()
            .filter(|(_, s)| s.thickness.is_some() || s.pitch.is_some())
            .map(|(id, s)| (cell.borrow_mut().id(PickTarget::SketchEntity(*id)), s.thickness, s.pitch, s.line))
            .collect();
        if !pens.is_empty() {
            for i in sketch_mark.0..g.lines.len() {
                let Some(&(_, w, pitch, line)) = pens.iter().find(|(p, ..)| *p == g.lines[i].pick) else { continue };
                let dashes = match pitch {
                    Some(k) => line.pattern().dashes(k),
                    None => g.lines[i].style.dashes().to_vec(),
                };
                g.pens.push(super::sheet::PenSpan { centered: false, lines: i..i + 1, width_mm: w.unwrap_or(drawing.props.view_tab.sketch_line.thickness), dashes });
            }
        }
    }

    // Tables (and hole tags in their views).
    let mut table_layouts = Vec::new();
    for t in &sheet.tables {
        let pick = picks.id(PickTarget::Table(t.id));
        let view = t.view();
        let geo = view.and_then(|v| views.get(&v)).map(|g| g.as_ref());
        let source = views::table_source(sheet, t).and_then(|k| sources.get(&k));
        let origin = match &t.kind {
            TableKind::Hole { origin, origin_ref, .. } => {
                match (origin_ref, geo, source) {
                    (Some(r), Some(g), Some(src)) => resolve_in_view(&src.context, g, r).map(|(p, _)| p).or(Some(*origin)),
                    _ => Some(*origin),
                }
            }
            _ => None,
        };
        let extra = tables::hole_extra_rows(t, &|v| views.get(&v).map(|g| g.as_ref()), source);
        let data = tables::table_data_with_extra(drawing, t, geo, source, origin, info, &expand, &extra);
        let merged;
        let t = if data.merges.is_empty() {
            t
        } else {
            merged = super::Table { merges: t.merges.iter().copied().chain(data.merges.iter().copied()).collect(), ..t.clone() };
            &merged
        };
        let layout = tables::layout(t, &data);
        let (l0, t0, f0) = (g.lines.len(), g.texts.len(), g.fills.len());
        tables::render(&mut g, t, &data, &layout, pick);
        g.cad_since((l0, t0, f0), CadLayer::Tables);
        g.add_cad_table((l0, t0, f0), &layout, &data, &t.kind);
        // Moved to a format layer: its color, locked with the format.
        if !t.layer.is_drawing() {
            let span = LayerSpan { lines: l0..g.lines.len(), texts: t0..g.texts.len(), fills: f0..g.fills.len(), layer: t.layer };
            if let Some(rgb) = t.layer.color(&drawing.props) {
                g.colors.push(super::sheet::ColorSpan { lines: span.lines.clone(), texts: span.texts.clone(), fills: span.fills.clone(), rgb });
            }
            format_layer_pens(&mut g, span.lines.clone(), t.layer, &drawing.props);
            if drawing.props.formats_locked {
                g.lines[span.lines.clone()].iter_mut().for_each(|l| l.pick = 0);
                g.texts[span.texts.clone()].iter_mut().for_each(|x| x.pick = 0);
            }
            g.layers.push(span);
        }
        if let (TableKind::Hole { flip_x, flip_y, exclude, x_dir, show_location, collapse_tags, .. }, Some(geo), Some(pl), Some(o)) = (&t.kind, geo, view.and_then(place), origin) {
            let os = pl.to_sheet(o);
            let origin_mark = g.mark();
            // The tag axis: X and Y arrows in the table's directions, picked
            // on its own (live: its menu has the flips).
            let pick = picks.id(PickTarget::HoleAxis(t.id));
            let (sx, sy) = (if *flip_x { -1.0 } else { 1.0 }, if *flip_y { -1.0 } else { 1.0 });
            // Live (request 1609, samples/holetable-indicator-{ansi,iso}.dxf,
            // ANSI A mm): an extension line from 1/16 in off the origin to
            // 0.8 in, away from the part, along each axis; the X arrow (0.5 in
            // with its head) leaves the line under the origin 0.7375 in down,
            // the Y arrow the line left of it; "X" / "Y" past the tips. ISO
            // adds a 1/48 in circle and a "0" at each arrow's tail.
            let ts = &drawing.props.table_styles;
            // The tag axis only with location data measured from it (live drw-hole-table-cell-panel 11: none without).
            if *show_location {
                const IN: f64 = 25.4;
                let head = ts.hole_indicator_arrow.unwrap_or(0.18 * IN);
                let at = |p: [f64; 2], d: [f64; 2], k: f64| [p[0] + d[0] * k, p[1] + d[1] * k];
                // The table's X direction turns the indicator (on the sheet).
                let (ux, uy) = tables::hole_axes(*x_dir);
                let on_sheet = |d: [f64; 2]| {
                    let (a, b) = (pl.to_sheet(o), pl.to_sheet([o[0] + d[0] * 1e-3, o[1] + d[1] * 1e-3]));
                    let l = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-12);
                    [(b[0] - a[0]) / l, (b[1] - a[1]) / l]
                };
                let turned = x_dir.is_some();
                let (ux, uy) = if turned { (on_sheet(ux), on_sheet(uy)) } else { (ux, uy) };
                let (ex, ey) = ([ux[0] * sx, ux[1] * sx], [uy[0] * sy, uy[1] * sy]);
                let (back_x, back_y) = ([-ex[0], -ex[1]], [-ey[0], -ey[1]]);
                let xs = at(os, back_y, 0.7375 * IN);
                let ys = at(os, back_x, 0.7375 * IN);
                let (xt, yt) = (at(xs, ex, 0.5 * IN), at(ys, ey, 0.5 * IN));
                let l0 = g.lines.len();
                g.lines.push(Polyline2 { points: vec![at(os, back_y, IN / 16.0), at(os, back_y, 0.8 * IN)], style: LineStyle::Thin, closed: false, pick });
                g.lines.push(Polyline2 { points: vec![xs, at(xt, back_x, head)], style: LineStyle::Thin, closed: false, pick });
                g.lines.push(Polyline2 { points: vec![at(os, back_x, IN / 16.0), at(os, back_x, 0.8 * IN)], style: LineStyle::Thin, closed: false, pick });
                g.lines.push(Polyline2 { points: vec![ys, at(yt, back_y, head)], style: LineStyle::Thin, closed: false, pick });
                // Drawing properties › Tables › Hole tables: Indicator lines' pen
                // and arrowhead size, Indicator style.
                g.arrow_as(xt, ex, head, super::sheet::ArrowType::Filled);
                g.arrow_as(yt, ey, head, super::sheet::ArrowType::Filled);
                if ts.hole_indicator_iso {
                    for c in [xs, ys] {
                        g.lines.push(Polyline2 { points: circle_points(c, IN / 48.0, 16), style: LineStyle::Thin, closed: true, pick });
                    }
                }
                g.pens.push(super::sheet::PenSpan { centered: false, lines: l0..g.lines.len(), width_mm: ts.hole_indicator_line, dashes: Vec::new() });
                color_lines_since(&mut g, origin_mark, ts.hole_indicator_color);
                let h = drawing.props.ann_text_height;
                // Top-left anchors as live's MTEXT (a letter's width ≈ 0.65 h
                // when it goes to the left).
                let w = 0.65 * h;
                if turned {
                    // Past the tips along the turned axes.
                    for (tip, d, l) in [(xt, ex, "X"), (yt, ey, "Y")] {
                        g.texts.push(Text2 { pos: at(tip, d, 0.4 * h + w / 2.0), height: h, text: l.into(), angle: 0.0, anchor: Anchor::Center, pick });
                    }
                } else {
                    g.texts.push(Text2 { pos: [xt[0] + if sx > 0.0 { 1.8354 } else { -1.8354 - w }, xt[1] + 1.5302], height: h, text: "X".into(), angle: 0.0, anchor: Anchor::TopLeft, pick });
                    g.texts.push(Text2 { pos: [yt[0] - 1.2032, yt[1] + if sy > 0.0 { 4.5782 } else { -1.6 }], height: h, text: "Y".into(), angle: 0.0, anchor: Anchor::TopLeft, pick });
                }
                if ts.hole_indicator_iso && !turned {
                    g.texts.push(Text2 { pos: [xs[0] + if sx > 0.0 { -3.8484 } else { 1.6 }, xs[1] + 1.5209], height: h, text: "0".into(), angle: 0.0, anchor: Anchor::TopLeft, pick });
                    g.texts.push(Text2 { pos: [ys[0] - 0.8004, ys[1] + if sy > 0.0 { -1.5271 } else { 4.4 }], height: h, text: "0".into(), angle: 0.0, anchor: Anchor::TopLeft, pick });
                }
                g.cad_since(origin_mark, CadLayer::OriginIndicators);
            }
            let tag_mark = g.texts.len();
            let tags = &ts.hole_tags;
            // Collapse tags: each hole tagged by its size's letter alone (live2 feel/holetable.json: A, A, A, B, B).
            let collapse = *collapse_tags && !*show_location;
            for hrow in tables::hole_rows(geo, source.map(|s| &*s.context), o, exclude, *x_dir) {
                let c = pl.to_sheet(hrow.center);
                let r = pl.len_to_sheet(hrow.diameter / 2.0);
                let text = if collapse { tables::tag_letter(&hrow.tag).to_string() } else { hrow.tag };
                g.texts.push(Text2 { pos: [c[0] + r * 0.75 + 0.8, c[1] + r * 0.75 + 0.8], height: tags.height.unwrap_or(drawing.props.ann_text_height), text, angle: 0.0, anchor: Anchor::BottomLeft, pick });
            }
            g.cad_text_style_since(tag_mark, CadTextStyle::HoleTag);
            // Hole tables › Tags: font, Bold / Italic and colour.
            let tags_font = ts.hole_tags_font.clone().map(|f| super::sheet::TextFont { bold: tags.bold, italic: tags.italic, ..f }).or_else(|| (tags.bold || tags.italic).then(|| super::sheet::TextFont { family: super::sheet::DRAWING_DEFAULT_FONT.into(), bold: tags.bold, italic: tags.italic }));
            if let Some(font) = tags_font.filter(|_| g.texts.len() > tag_mark) {
                g.fonts.push(super::sheet::FontSpan { texts: tag_mark..g.texts.len(), font });
            }
            if let Some(rgb) = tags.color.filter(|_| g.texts.len() > tag_mark) {
                g.colors.push(super::sheet::ColorSpan { lines: 0..0, texts: tag_mark..g.texts.len(), fills: 0..0, rgb });
            }
        }
        table_layouts.push((t.id, layout));
    }
    // Revision tables of other sheets: the full table when Linked, else the
    // "See sheet N" pointer table (not pickable here).
    for (hi, home) in drawing.sheets.iter().enumerate().filter(|(i, _)| *i != si) {
        for t in home.tables.iter().filter(|t| matches!(t.kind, TableKind::Revision { .. })) {
            let data = match t.kind {
                TableKind::Revision { see_sheet1: true, .. } => tables::see_sheet_data(drawing, hi),
                _ => tables::table_data(drawing, t, None, None, None, &info.revisions, &expand),
            };
            // Same offset from the sheet corner of its fixed corner.
            let (hw, hh) = home.size.size_mm();
            let mut t = t.clone();
            if matches!(t.corner, super::TableCorner::TopRight | super::TableCorner::BottomRight) {
                t.position[0] = w - (hw - t.position[0]);
            }
            if matches!(t.corner, super::TableCorner::TopLeft | super::TableCorner::TopRight) {
                t.position[1] = h - (hh - t.position[1]);
            }
            let layout = tables::layout(&t, &data);
            tables::render(&mut g, &t, &data, &layout, 0);
        }
    }

    // Notes › property background: grey behind property fields (screen only).
    if !drawing.props.hide_property_background {
        let (used, used_notes) = (used.into_inner(), used_notes.into_inner());
        // Title block values against title block texts, note fields against
        // annotation texts (not zone labels or datums that read like a value).
        let hit = |list: &[String], t: &Text2| !t.text.trim().is_empty() && list.iter().any(|u| u.trim() == t.text.trim());
        g.field_backdrops = g.texts.iter().enumerate().filter(|(i, t)| (*i >= mark_t && *i < end_t && in_tb(&t.pos) && hit(&used, t)) || (*i >= mt && hit(&used_notes, t))).map(|(_, t)| super::font::text_box(t).to_vec()).collect();
    }
    // Mirrors aren't views of this sheet (not picked, not listed).
    placements.retain(|p| !p.id.is_ghost());
    // Looked up by binary search on export.
    g.freeform_lines.sort_unstable();
    g.freeform_lines.dedup();
    g.conic_lines.sort_unstable_by_key(|c| c.0);
    g.conic_lines.dedup_by_key(|c| c.0);
    g.polyline_lines.sort_unstable();
    g.polyline_lines.dedup();
    g.mesh_lines.sort_unstable();
    g.mesh_lines.dedup();
    g.shared_lines.sort_unstable();
    g.shared_lines.dedup();
    BuiltSheet { geometry: g, picks: picks.table, placements, resolved, dangling, lost, tables: table_layouts, title_rect, title_cells, cut_arrows, title_hits }
}

/// The foot of the perpendicular from `p` to the line through `a` and `b`.
pub fn foot_on_line(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l2 = d[0] * d[0] + d[1] * d[1];
    if l2 < 1e-24 {
        return a;
    }
    let t = ((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / l2;
    [a[0] + d[0] * t, a[1] + d[1] * t]
}

/// How far a view label's top hangs under geometry `min`-`max` (sheet mm): live's view frame stands out 5 % of the
/// longer side and is at least 0.68 in high; the label's top is 0.06 in under the frame (live vp136-scale-ratio and
/// drw-view-properties-scale-typed: Front, Top, Right and Isometric at 1:2 and 2:1).
pub(crate) fn frame_gap(min: [f64; 2], max: [f64; 2]) -> f64 {
    let (w, h) = (max[0] - min[0], max[1] - min[1]);
    (0.05 * w.max(h)).max((17.272 - h) / 2.0) + 1.524
}

/// Where a pick reach ends: a pointer `tol` away is out (live2 recheck-1119 callout: an edge lights 6 px away, not 7,
/// with the 7 px pickbox; a pointer's whole pixels reach the sheet through f32 window coordinates, a hair either side).
fn reach_limit(tol: f64) -> f64 {
    tol * (1.0 - 1e-4)
}

fn line_distance(l: &Polyline2, p: [f64; 2]) -> f64 {
    let n = l.points.len();
    let segs = if l.closed { n } else { n.saturating_sub(1) };
    (0..segs).map(|i| dist_to_segment(p, l.points[i], l.points[(i + 1) % n])).fold(f64::INFINITY, f64::min)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hatch_square() {
        let sq = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
        let segs: Vec<[[f64; 2]; 2]> = (0..4).map(|i| [sq[i], sq[(i + 1) % 4]]).collect();
        let lines = hatch(&segs, 2.5);
        assert!(lines.len() >= 5, "{}", lines.len());
        for l in &lines {
            for p in l {
                assert!(p[0] > -1e-9 && p[0] < 10.0 + 1e-9 && p[1] > -1e-9 && p[1] < 10.0 + 1e-9);
            }
            // 45 degrees.
            assert!(((l[1][1] - l[0][1]) - (l[1][0] - l[0][0])).abs() < 1e-9);
        }
    }

    #[test]
    fn length_format() {
        let d = Drawing::default();
        assert_eq!(format_length(&d, 0.1), "100");
        assert_eq!(format_length(&d, 0.0125), "12.5");
        assert_eq!(format_length(&d, 0.0024), "2.4");
    }
}
