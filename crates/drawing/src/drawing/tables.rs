//! Drawing tables: general tables, bills of materials (from an assembly
//! view), hole tables (from a view) and revision tables (from the release
//! log). Content is resolved when the sheet
//! is built; layout and rendering produce plain sheet geometry so tables
//! appear in every export.

use super::font;
use super::format::{default_digits, format_number, length_units};
use super::sheet::{Anchor, GeomMark, LineStyle, Polyline2, SheetGeometry, Text2};
use super::cad_objects::{CadMember, CadObject, table_row_styles};
use super::views::{SourceKey, SourceModel, Sources, ViewGeometry};
use crate::custom::table::{CustomTable, TableResult, evaluate_table};
use crate::custom::{CustomFeatureProvider, DocumentScripts};
use crate::document::{Document, TabContent, TabId};
use crate::regen::context::Context;
use std::collections::HashMap;
use std::sync::Arc;
use super::{CellAlign, CellVAlign, DimFormat, Drawing, Table, TableCorner, TableKind};

/// Resolved table content.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TableData {
    pub title: Option<String>,
    pub header: Option<Vec<String>>,
    pub rows: Vec<Vec<String>>,
    /// Pending rows (indices into `rows`), highlighted blue.
    pub pending: Vec<usize>,
    /// Cell padding (mm, each side): horizontal, vertical (Drawing
    /// properties › Tables).
    pub padding: [f64; 2],
    /// The header row is the last row (BOM Order "Bottom to top").
    pub header_bottom: bool,
    /// Overridden cells (row in `rows`, column): a black triangle at the
    /// cell's bottom left.
    pub overridden: Vec<(usize, usize)>,
    /// Alignment of the body cells per column, where the table's own cell
    /// formats don't say (custom tables: their columns' alignment).
    pub col_align: Vec<CellAlign>,
    /// The header cells are bold (custom tables).
    pub header_bold: bool,
    /// Cells merged by the data (hole tables' SIZE and QTY per size), in
    /// [`TableData::all_rows`] rows.
    pub merges: Vec<super::CellMerge>,
    /// Drawing properties › Tables for the table (None: tables drawn on
    /// their own, as in unit tests).
    pub style: Option<AppliedStyle>,
    /// Columns and rows sized to their text as live's BOM tables (live 2232), columns at least `min_col` mm.
    pub text_sized: bool,
    pub min_col: f64,
    /// Columns of a fixed width, a multiple of the content text height (at least 1 in), whatever their text (None: from
    /// the text); text wider wraps.
    pub width_factors: Vec<Option<f64>>,
    /// Rows a multiple of their text height plus the padding: title, header, content.
    pub row_factors: Option<[f64; 3]>,
}

/// A table's Drawing properties › Tables look, resolved: row text heights
/// (mm), the header and content rows' Bold / Italic / colour, the font,
/// the line pen (mm).
#[derive(Clone, Debug, PartialEq)]
pub struct AppliedStyle {
    pub title: f64,
    pub header: f64,
    pub content: f64,
    pub title_text: super::RowText,
    pub header_text: super::RowText,
    pub content_text: super::RowText,
    pub font: Option<super::sheet::TextFont>,
    pub line: f64,
    /// The Line thickness once set (mm): the CAD lines' lineweight (live 2232: ByBlock before).
    pub lineweight: Option<f64>,
}

impl TableData {
    pub fn columns(&self) -> usize {
        self.header.iter().chain(self.rows.iter()).map(|r| r.len()).max().unwrap_or(0).max(1)
    }
    /// Whether display row `row` (of `rows`) is the header.
    pub fn is_header(&self, row: usize, rows: usize) -> bool {
        self.header.is_some() && if self.header_bottom { row + 1 == rows } else { row == 0 }
    }
    /// Format of a cell the table's cell formats don't cover: Drawing
    /// properties › Tables' row Bold / Italic and font.
    pub fn default_format(&self, row: usize, col: usize, rows: usize) -> super::CellFormat {
        let header = self.is_header(row, rows);
        let font = self.style.as_ref().and_then(|s| s.font.as_ref()).map(|f| f.family.clone());
        let (bold, italic) = match (&self.style, header) {
            (Some(s), true) => (s.header_text.bold, s.header_text.italic),
            (Some(s), false) => (s.content_text.bold, s.content_text.italic),
            (None, true) => (self.header_bold, false),
            (None, false) => (false, false),
        };
        let align = if header { Default::default() } else { self.col_align.get(col).copied().unwrap_or_default() };
        super::CellFormat { align, bold, italic, font, ..Default::default() }
    }
    /// Display row `row`'s text height (mm).
    pub fn row_text_height(&self, table: &Table, row: usize) -> f64 {
        match &self.style {
            Some(s) if self.is_header(row, self.all_rows().len()) => s.header,
            Some(s) => s.content,
            None => table.text_height,
        }
    }
    /// The content rows' and the title row's text heights (mm).
    pub fn content_height(&self, table: &Table) -> f64 {
        self.style.as_ref().map_or(table.text_height, |s| s.content)
    }
    pub fn title_height(&self, table: &Table) -> f64 {
        self.style.as_ref().map_or(table.text_height * 1.2, |s| s.title)
    }
    /// Every row in display order (header first, no title).
    pub fn all_rows(&self) -> Vec<&Vec<String>> {
        if self.header_bottom {
            self.rows.iter().chain(self.header.iter()).collect()
        } else {
            self.header.iter().chain(self.rows.iter()).collect()
        }
    }
}

/// One revision of a drawing (a revision table row).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RevisionRow {
    pub revision: String,
    pub description: String,
    /// YYYY-MM-DD (UTC).
    pub date: String,
    pub approved: String,
    /// In a release candidate, not yet released ("B*", highlighted).
    pub pending: bool,
    /// Obsoleted.
    pub obsolete: bool,
    /// The released item's part number and name (template columns).
    pub part_number: String,
    pub name: String,
}

/// The revisions of drawing tab `tab` in the release log, oldest first:
/// one row per release, then a pending row per saved candidate (draft)
/// that contains the drawing. Descriptions are the package notes.
pub fn revision_rows(log: &crate::release::ReleaseLog, tab: crate::document::TabId) -> Vec<RevisionRow> {
    use crate::release::{ItemKind, PackageKind};
    let date = |ms: i64| {
        let (y, m, d) = super::format::civil_from_days(ms.div_euclid(86_400_000));
        format!("{y:04}-{m:02}-{d:02}")
    };
    let mut out: Vec<RevisionRow> = Vec::new();
    for p in &log.packages {
        for it in p.items.iter().filter(|it| it.kind == ItemKind::Drawing && it.tab == tab) {
            match p.kind {
                PackageKind::Release => out.push(RevisionRow { revision: it.revision.clone(), description: p.notes.clone(), date: date(p.created), approved: p.approvers.join(", "), pending: false, obsolete: false, part_number: it.part_number.clone(), name: it.name.clone() }),
                PackageKind::Obsoletion => {
                    if let Some(r) = out.iter_mut().rev().find(|r| r.revision == it.revision) {
                        r.obsolete = true;
                    }
                }
            }
        }
    }
    // Pending until released: saved drafts and submitted candidates (a rejected one isn't a revision).
    let pending = log.candidates.iter().filter(|p| p.state == Some(crate::release::CandidateState::Pending));
    for p in log.drafts.iter().filter(|p| p.kind == PackageKind::Release).chain(pending) {
        for it in p.items.iter().filter(|it| it.kind == ItemKind::Drawing && it.tab == tab) {
            out.push(RevisionRow { revision: it.revision.clone(), description: p.notes.clone(), date: String::new(), approved: String::new(), pending: true, obsolete: false, part_number: it.part_number.clone(), name: it.name.clone() });
        }
    }
    out
}

/// Highlight of pending revision rows.
pub const PENDING_BLUE: [u8; 3] = [0xd2, 0xe8, 0xfc];

/// Revision table column headers (defaults).
/// A revision table's title row (live drw-revision-table, Professional).
pub const REVISION_TITLE: &str = "REVISIONS";

/// Company settings › Release management › Revision table template (live
/// bundle `osx-properties-table-template-*`, type REVISION_TABLE): the
/// columns drawings' revision tables show, by property name, and "All
/// uppercase in Drawings".
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RevisionTemplate {
    pub name: String,
    pub columns: Vec<String>,
    #[serde(default)]
    pub all_caps: bool,
}

/// A revision table's column widths in content text heights (live2 feel/revtable, ANSI and ISO alike; at least 1 in):
/// fixed, whatever the text (it wraps).
const REVISION_COLUMN_WIDTHS: [(&str, f64); 4] = [("Revision", 11.044), ("Revision description", 15.068), ("Date approved", 11.24), ("Approver", 7.649)];

/// A revision table's rows in text heights, plus the padding: title, header, content (live2 feel/revtable).
const REVISION_ROWS: [f64; 3] = [1.333, 1.395, 5.0 / 3.0];

/// The default template's columns (help image relmgmt-workflows-14).
pub const DEFAULT_REVISION_COLUMNS: [&str; 4] = ["Revision", "Revision description", "Date approved", "Approver"];

impl Default for RevisionTemplate {
    fn default() -> Self {
        Self { name: "Noshape Default revision table".into(), columns: DEFAULT_REVISION_COLUMNS.map(String::from).to_vec(), all_caps: false }
    }
}

impl RevisionTemplate {
    /// Unchanged from Onshape's default.
    pub fn is_default(&self) -> bool {
        self.columns == DEFAULT_REVISION_COLUMNS && !self.all_caps
    }

    /// A row's value in column `column`: the revision ("B*" while pending),
    /// its description, date, approver, the item's part number or name;
    /// other properties are empty.
    fn cell(column: &str, row: &RevisionRow, desc: &str) -> String {
        match column {
            "Revision" if row.pending => pending_label(&row.revision),
            "Revision" => row.revision.clone(),
            "Revision description" => desc.to_string(),
            "Date approved" => row.date.clone(),
            "Approver" => row.approved.clone(),
            "Part number" => row.part_number.clone(),
            "Name" => row.name.clone(),
            _ => String::new(),
        }
    }
}

static REVISION_TEMPLATE: std::sync::RwLock<Option<RevisionTemplate>> = std::sync::RwLock::new(None);

/// Release management's "Unreleased revision suffix" (Onshape's default `*`): set with the template.
static UNRELEASED_SUFFIX: std::sync::RwLock<Option<String>> = std::sync::RwLock::new(None);

/// The company's unreleased revision suffix (None: `*`).
pub fn set_unreleased_suffix(s: Option<String>) {
    *UNRELEASED_SUFFIX.write().unwrap_or_else(|e| e.into_inner()) = s;
}

/// A pending revision's mark ("B*").
pub fn unreleased_suffix() -> String {
    UNRELEASED_SUFFIX.read().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_else(|| "*".into())
}

/// A pending revision's label: `rev` and the unreleased suffix.
fn pending_label(rev: &str) -> String {
    format!("{rev}{}", unreleased_suffix())
}

/// The revision table's Revision and Revision description columns (the company template orders them; None: not
/// shown).
pub fn revision_columns() -> (Option<usize>, Option<usize>) {
    revision_columns_in(REVISION_TEMPLATE.read().unwrap_or_else(|e| e.into_inner()).as_ref())
}

/// [`revision_columns`] for a template (None: Onshape's default).
fn revision_columns_in(template: Option<&RevisionTemplate>) -> (Option<usize>, Option<usize>) {
    match template {
        Some(t) => (t.columns.iter().position(|c| c == "Revision"), t.columns.iter().position(|c| c == "Revision description")),
        None => (Some(0), Some(1)),
    }
}

/// The company's revision table template (the app sets it from its release
/// settings); None: Onshape's default.
pub fn set_revision_template(t: Option<RevisionTemplate>) {
    *REVISION_TEMPLATE.write().unwrap_or_else(|e| e.into_inner()) = t.filter(|t| !t.is_default());
}

/// Content of a revision table: the last `visible_rows` revisions in the
/// table's order, pending revisions marked with the unreleased suffix ("*").
fn revision_data(kind: &TableKind, revisions: &[RevisionRow]) -> TableData {
    let template = REVISION_TEMPLATE.read().unwrap_or_else(|e| e.into_inner()).clone();
    revision_data_with(kind, revisions, template.as_ref())
}

/// [`revision_data`] with the company's template (None: Onshape's default).
fn revision_data_with(kind: &TableKind, revisions: &[RevisionRow], template: Option<&RevisionTemplate>) -> TableData {
    let TableKind::Revision { visible_rows, newest_top, title, headers, descriptions, .. } = kind else { return TableData::default() };
    let n = (*visible_rows as usize).max(1);
    let mut shown: Vec<&RevisionRow> = revisions.iter().skip(revisions.len().saturating_sub(n)).collect();
    if *newest_top {
        shown.reverse();
    }
    let desc_of = |r: &RevisionRow| descriptions.iter().find(|(rev, _)| *rev == r.revision).map(|(_, d)| d.clone()).unwrap_or_else(|| r.description.clone());
    // Nothing released nor pending yet: the drawing's first revision, unreleased ("A*", its date and approver "-"; live
    // drw-revision-table, Professional).
    let working = RevisionRow { revision: "A".into(), date: "-".into(), approved: "-".into(), pending: true, ..Default::default() };
    if shown.is_empty() {
        shown.push(&working);
    }
    // Onshape's default template (help relmgmt-workflows-14) or the company's; its columns, in capitals with "All
    // uppercase in Drawings".
    let default = RevisionTemplate::default();
    let t = template.unwrap_or(&default);
    let caps = |s: String| if t.all_caps { s.to_uppercase() } else { s };
    let header: Vec<String> = t.columns.iter().enumerate().map(|(i, c)| headers.get(i).cloned().flatten().unwrap_or_else(|| caps(c.clone()))).collect();
    let rows: Vec<Vec<String>> = shown.iter().map(|r| t.columns.iter().map(|c| caps(RevisionTemplate::cell(c, r, &desc_of(r)))).collect()).collect();
    // Blue with a triangle: a revision pending in a release, not the unreleased working one (help
    // drawings__revision-table-pending: "A△" blue, "A*" plain).
    let pending = shown.iter().enumerate().filter(|(_, r)| r.pending && !std::ptr::eq(**r, &working)).map(|(i, _)| i).collect();
    let width_factors = t.columns.iter().map(|c| REVISION_COLUMN_WIDTHS.iter().find(|(n, _)| n == c).map(|(_, k)| *k)).collect();
    TableData { title: Some(title.clone().unwrap_or_else(|| REVISION_TITLE.into())), header: Some(header), rows, pending, padding: [0.0; 2], header_bottom: false, overridden: Vec::new(), width_factors, row_factors: Some(REVISION_ROWS), ..Default::default() }
}

/// Label of a revision callout: the revision, with the unreleased suffix while pending; None
/// when the drawing has no revision table, the row's callouts are hidden,
/// or "Hide revision callouts no longer shown in the table" applies.
pub fn revision_callout_label(drawing: &Drawing, revisions: &[RevisionRow], rev: &str) -> Option<String> {
    let t = drawing.sheets.iter().flat_map(|s| &s.tables).find(|t| matches!(t.kind, TableKind::Revision { .. }))?;
    let TableKind::Revision { visible_rows, hide_callouts, hidden, .. } = &t.kind else { return None };
    if hidden.iter().any(|h| h == rev) {
        return None;
    }
    let shown = &revisions[revisions.len().saturating_sub((*visible_rows as usize).max(1))..];
    if *hide_callouts && !shown.iter().any(|r| r.revision == rev) {
        return None;
    }
    // A revision not in the log yet (the drawing's first, unreleased) is pending too: "A*" (live2 feel/callout-placed).
    let pending = revisions.iter().rev().find(|r| r.revision == rev).is_none_or(|r| r.pending);
    Some(if pending { pending_label(rev) } else { rev.to_string() })
}

/// The pointer table "See sheet 1" shows on the other sheets.
pub fn see_sheet_data(drawing: &Drawing, home: usize) -> TableData {
    TableData { title: Some(REVISION_TITLE.into()), header: None, rows: vec![vec![format!("SEE SHEET {}", home + 1)]], pending: Vec::new(), padding: padding(drawing), header_bottom: false, overridden: Vec::new(), ..Default::default() }
}

fn padding(drawing: &Drawing) -> [f64; 2] {
    [drawing.props.table_h_padding, drawing.props.table_v_padding]
}

/// A hole tag's letter ("B" of "B2").
pub fn tag_letter(tag: &str) -> &str {
    tag.trim_end_matches(|c: char| c.is_ascii_digit())
}

/// One hole of a hole table.
#[derive(Clone, Debug, PartialEq)]
pub struct HoleRow {
    pub tag: String,
    /// View coordinates of the center.
    pub center: [f64; 2],
    /// Location relative to the origin (model units).
    pub x: f64,
    pub y: f64,
    pub diameter: f64,
    /// The bore's model circle (its hole feature's record).
    pub point: Option<super::PointRef>,
    /// Its Hole feature's spec (sizes, depth, thread; empty without one): one letter per spec.
    pub spec: String,
}

impl HoleRow {
    /// One size of the table (one letter, its SIZE and QTY merged).
    pub fn same_size(&self, o: &HoleRow) -> bool {
        self.spec == o.spec && (self.diameter - o.diameter).abs() < 1e-12
    }
}

/// A bore of a view: its centre, radius and model circle.
type Bore = ([f64; 2], f64, Option<super::PointRef>);

/// A hole's spec: holes alike in every size, depth and thread share a tag letter.
fn hole_spec(h: &crate::regen::context::HoleRecord) -> String {
    let um = |x: f64| (x * 1e6).round() as i64;
    let o = |x: Option<f64>| x.map(um);
    let pair = |x: Option<(f64, f64)>| x.map(|(p, q)| (um(p), um(q)));
    format!("{:?}", (um(h.diameter), o(h.depth), h.through || h.exits, &h.thread, &h.thread_class, o(h.tap_drill), o(h.tapped_depth), pair(h.cbore), pair(h.csink)))
}

/// Holes of a view grouped by size. Of Hole features (live holetable-1119, behaviours 1983): a letter per spec (a
/// counterbore apart from a countersink of the same Ø, plain Ø.250 holes apart from a Ø.250 counterbore), letters and
/// numbers in the order the holes were made. Without the features: tags A1, A2... for the largest size, B1... for the
/// next; sorted top-to-bottom, left-to-right within a size.
/// `exclude`: centers of holes left out (Holes to exclude); `x_dir`: the
/// table's X direction (view coordinates; Y square to it), else the view's.
/// Only the Hole features' holes of `ctx` (live: a table of extruded cuts is
/// its header only, behaviours "no Hole features"); every bore without one.
pub fn hole_rows(g: &ViewGeometry, ctx: Option<&Context>, origin: [f64; 2], exclude: &[[f64; 2]], x_dir: Option<[f64; 2]>) -> Vec<HoleRow> {
    let (ux, uy) = hole_axes(x_dir);
    let mut bores = g.bores();
    bores.retain(|(c, ..)| !exclude.iter().any(|e| (e[0] - c[0]).hypot(e[1] - c[1]) < 1e-7));
    if let Some(ctx) = ctx {
        bores.retain(|(.., p)| {
            let Some((c, Some(r))) = p.as_ref().and_then(|p| super::views::resolve_point3(ctx, p)) else { return false };
            ctx.holes.iter().any(|h| h.matches_circle(c, r, r * 1e-3 + 1e-7))
        });
    }
    // Concentric bores of different size (e.g. counterbores): keep the
    // smallest per center as the hole size.
    bores.sort_by(|a, b| a.1.total_cmp(&b.1));
    let mut holes: Vec<Bore> = Vec::new();
    for (c, r, p) in bores {
        if !holes.iter().any(|(h, _, _)| (h[0] - c[0]).abs() < 1e-9 && (h[1] - c[1]).abs() < 1e-9) {
            holes.push((c, r, p));
        }
    }
    if let Some(ctx) = ctx {
        let record = |p: &Option<super::PointRef>| {
            let (c, r) = super::views::resolve_point3(ctx, p.as_ref()?)?;
            let r = r?;
            ctx.holes.iter().position(|h| h.matches_circle(c, r, r * 1e-3 + 1e-7))
        };
        let mut made: Vec<(usize, String, &Bore)> = holes.iter().filter_map(|h| record(&h.2).map(|i| (i, hole_spec(&ctx.holes[i]), h))).collect();
        made.sort_by_key(|m| m.0);
        let mut specs: Vec<&str> = Vec::new();
        for (_, spec, _) in &made {
            if !specs.contains(&spec.as_str()) {
                specs.push(spec);
            }
        }
        let mut out = Vec::new();
        for (si, spec) in specs.iter().enumerate() {
            for (k, (_, _, (c, r, p))) in made.iter().filter(|m| m.1 == *spec).enumerate() {
                let d = [c[0] - origin[0], c[1] - origin[1]];
                out.push(HoleRow { tag: format!("{}{}", tag_letters(si), k + 1), center: *c, x: d[0] * ux[0] + d[1] * ux[1], y: d[0] * uy[0] + d[1] * uy[1], diameter: r * 2.0, point: p.clone(), spec: spec.to_string() });
            }
        }
        return out;
    }
    let mut sizes: Vec<f64> = Vec::new();
    for (_, r, _) in &holes {
        if !sizes.iter().any(|s| (s - r).abs() < 1e-9) {
            sizes.push(*r);
        }
    }
    sizes.sort_by(|a, b| b.total_cmp(a));
    let mut out = Vec::new();
    for (si, size) in sizes.iter().enumerate() {
        let mut group: Vec<&Bore> = holes.iter().filter(|(_, r, _)| (r - size).abs() < 1e-9).collect();
        group.sort_by(|a, b| b.0[1].total_cmp(&a.0[1]).then(a.0[0].total_cmp(&b.0[0])));
        let letter = tag_letters(si);
        for (k, (c, r, p)) in group.into_iter().enumerate() {
            let d = [c[0] - origin[0], c[1] - origin[1]];
            out.push(HoleRow { tag: format!("{letter}{}", k + 1), center: *c, x: d[0] * ux[0] + d[1] * ux[1], y: d[0] * uy[0] + d[1] * uy[1], diameter: r * 2.0, point: p.clone(), spec: String::new() });
        }
    }
    out
}

/// A hole table's rows from its further views (live request 1744): their
/// holes from their own origins, flips and directions (flips relative to
/// the table's, which the rows get when shown).
pub fn hole_extra_rows<'a>(t: &Table, geoms: &dyn Fn(super::ViewId) -> Option<&'a ViewGeometry>, source: Option<&SourceModel>) -> Vec<HoleRow> {
    let TableKind::Hole { more, flip_x, flip_y, .. } = &t.kind else { return Vec::new() };
    let mut out = Vec::new();
    for m in more {
        let Some(g) = geoms(m.view) else { continue };
        let o = match (&m.origin_ref, source) {
            (Some(r), Some(src)) => super::views::resolve_in_view(&src.context, g, r).map(|(p, _)| p).unwrap_or(m.origin),
            _ => m.origin,
        };
        let (fx, fy) = (if m.flip_x != *flip_x { -1.0 } else { 1.0 }, if m.flip_y != *flip_y { -1.0 } else { 1.0 });
        out.extend(hole_rows(g, source.map(|s| &*s.context), o, &m.exclude, m.x_dir).into_iter().map(|mut h| {
            h.x *= fx;
            h.y *= fy;
            h
        }));
    }
    out
}

/// A hole table's rows with those of its further views (live request
/// 1744): a hole already listed (the same model circle) is left out, the
/// others join their size's group under its letter (the next number) or
/// start a new letter after the last.
pub fn merge_hole_rows(mut rows: Vec<HoleRow>, extra: &[HoleRow]) -> Vec<HoleRow> {
    for h in extra {
        if h.point.is_some() && rows.iter().any(|r| r.point == h.point) {
            continue;
        }
        let same = |r: &HoleRow| r.same_size(h);
        match rows.iter().rposition(same) {
            Some(i) => {
                let letter = rows[i].tag.trim_end_matches(|c: char| c.is_ascii_digit()).to_string();
                let n = rows.iter().filter(|r| same(r)).count() + 1;
                rows.insert(i + 1, HoleRow { tag: format!("{letter}{n}"), ..h.clone() });
            }
            None => {
                let mut sizes: Vec<&HoleRow> = Vec::new();
                for r in &rows {
                    if !sizes.iter().any(|s| s.same_size(r)) {
                        sizes.push(r);
                    }
                }
                let tag = format!("{}1", tag_letters(sizes.len()));
                rows.push(HoleRow { tag, ..h.clone() });
            }
        }
    }
    rows
}

/// A hole table's X and Y axes (view coordinates): X along `x_dir`, Y a
/// quarter turn counter-clockwise from it.
pub fn hole_axes(x_dir: Option<[f64; 2]>) -> ([f64; 2], [f64; 2]) {
    match x_dir {
        Some(d) if d[0].hypot(d[1]) > 1e-12 => {
            let l = d[0].hypot(d[1]);
            let u = [d[0] / l, d[1] / l];
            (u, [-u[1], u[0]])
        }
        _ => ([1.0, 0.0], [0.0, 1.0]),
    }
}

/// A, B, ... Z, AA, AB...
fn tag_letters(i: usize) -> String {
    let mut n = i;
    let mut s = String::new();
    loop {
        s.insert(0, (b'A' + (n % 26) as u8) as char);
        if n < 26 {
            break;
        }
        n = n / 26 - 1;
    }
    s
}

/// Resolve a table's content. `view_geo`: geometry of the table's view;
/// `source`: the view's source; `origin`: resolved hole table origin;
/// `revisions`: the drawing's revisions (revision tables).
/// The rows a cut list table on a view lists: the frame members the view
/// shows, one composite part's cut list when the view shows that part (help
/// TB27; a composite stands for its members); all of them when none match.
pub fn cut_list_rows(view_geo: Option<&ViewGeometry>, source: Option<&SourceModel>) -> Vec<crate::regen::features::frames::CutListRow> {
    let Some(s) = source else { return Vec::new() };
    let in_view: Option<Vec<crate::reference::BodyId>> = view_geo.map(|g| {
        let mut ids: Vec<crate::reference::BodyId> = g.model_edges.iter().map(|m| m.body.clone()).collect();
        let members: Vec<crate::reference::BodyId> = s.context.bodies.iter().filter(|b| ids.contains(&b.id)).filter_map(|b| b.composite.as_ref()).flat_map(|c| c.members.iter().cloned()).collect();
        ids.extend(members);
        ids.sort();
        ids.dedup();
        ids
    });
    let some = in_view.as_deref().map(|ids| crate::regen::features::frames::cut_list(&s.context, Some(ids))).filter(|r| !r.is_empty());
    some.unwrap_or_else(|| crate::regen::features::frames::cut_list(&s.context, None))
}

/// The rows of composite part `part`'s cut list (its members).
pub fn composite_cut_list(source: &SourceModel, part: &crate::reference::BodyId) -> Vec<crate::regen::features::frames::CutListRow> {
    let members: Vec<crate::reference::BodyId> = source.context.bodies.iter().find(|b| b.id == *part).and_then(|b| b.composite.as_ref()).map(|c| c.members.clone()).unwrap_or_default();
    crate::regen::features::frames::cut_list(&source.context, Some(&members))
}

/// The BOM table's header row.
pub const BOM_HEADER: [&str; 4] = ["Item", "Quantity", "Part number", "Description"];

pub fn table_data(drawing: &Drawing, table: &Table, view_geo: Option<&ViewGeometry>, source: Option<&SourceModel>, origin: Option<[f64; 2]>, revisions: &[RevisionRow], expand: &dyn Fn(&str) -> String) -> TableData {
    table_data_holes(drawing, table, view_geo, source, origin, revisions, expand, &[])
}

/// [`table_data`] with a hole table's rows from its further views
/// (`TableKind::Hole::more`, [`merge_hole_rows`]).
#[allow(clippy::too_many_arguments)]
pub fn table_data_holes(drawing: &Drawing, table: &Table, view_geo: Option<&ViewGeometry>, source: Option<&SourceModel>, origin: Option<[f64; 2]>, revisions: &[RevisionRow], expand: &dyn Fn(&str) -> String, extra: &[HoleRow]) -> TableData {
    let data = match &table.kind {
        TableKind::General { cells, title, header } => {
            let mut rows: Vec<Vec<String>> = cells.iter().map(|r| r.iter().map(|c| expand(c)).collect()).collect();
            let header = if *header && !rows.is_empty() { Some(rows.remove(0)) } else { None };
            // Live 744–750: header cells bold and centred, body cells left-aligned.
            let col_align = vec![CellAlign::Left; cells.iter().map(|r| r.len()).max().unwrap_or(0)];
            TableData { title: title.as_ref().map(|t| expand(t)), header, rows, pending: Vec::new(), padding: [0.0; 2], header_bottom: false, overridden: Vec::new(), col_align, header_bold: true, style: None, merges: Vec::new(), ..Default::default() }
        }
        TableKind::Bom { structured, top_level, bottom_to_top, overrides, default_template, .. } => {
            // Onshape's BOM table columns (live drawing/189): Item, Quantity,
            // Part number, Description; no title row. "Follow assembly"
            // takes the assembly BOM's columns (live request 1627).
            let follow = source.filter(|s| !*default_template && !*structured && s.assembly && !s.bom_columns.is_empty() && s.bom_cells.len() == s.bom.len() && s.bom_columns.iter().map(String::as_str).ne(BOM_HEADER));
            let header = Some(follow.map(|s| s.bom_columns.clone()).unwrap_or_else(|| BOM_HEADER.map(String::from).to_vec()));
            let description = |s: &SourceModel, body: Option<&crate::reference::BodyId>| body.and_then(|b| s.part(Some(b))).map(|p| p.description.clone()).unwrap_or_default();
            let mut rows: Vec<Vec<String>> = match source {
                // Structured: nested rows ("3.1").
                // (Structured - Top level: the sub-assemblies' own rows only.)
                Some(s) if s.assembly && *structured => s
                    .bom_structured
                    .iter()
                    .filter(|r| !*top_level || !r.item.contains('.'))
                    .map(|r| {
                        let body = s.bom.iter().find(|e| e.name == r.name && e.number == r.number).and_then(|e| e.bodies.first());
                        vec![r.item.clone(), r.quantity.to_string(), r.number.clone(), description(s, body)]
                    })
                    .collect(),
                Some(s) if s.assembly && follow.is_some() => s
                    .bom
                    .iter()
                    .zip(&s.bom_cells)
                    .map(|(r, cells)| {
                        s.bom_columns
                            .iter()
                            .zip(cells)
                            .map(|(c, v)| match c.as_str() {
                                "Item" => r.item.to_string(),
                                "Quantity" => r.quantity.to_string(),
                                "Part number" => r.number.clone(),
                                "Description" => description(s, r.bodies.first()),
                                _ => v.clone(),
                            })
                            .collect()
                    })
                    .collect(),
                Some(s) if s.assembly => s.bom.iter().map(|r| vec![r.item.to_string(), r.quantity.to_string(), r.number.clone(), description(s, r.bodies.first())]).collect(),
                Some(s) => {
                    // A Part Studio view: one row per part.
                    s.parts.iter().enumerate().map(|(i, p)| vec![(i + 1).to_string(), "1".into(), p.number.clone(), p.description.clone()]).collect()
                }
                None => vec![],
            };
            if *bottom_to_top {
                rows.reverse();
            }
            // Overrides replace the model's value in their cells.
            let mut overridden = Vec::new();
            for (ri, row) in rows.iter_mut().enumerate() {
                for (item, col, value) in overrides {
                    if row.first() == Some(item)
                        && let Some(c) = row.get_mut(*col)
                    {
                        *c = value.clone();
                        overridden.push((ri, *col));
                    }
                }
            }
            // Body cells left-aligned under centred headers (live drw-bom-table 2: "1" at Item's and Quantity's left).
            let col_align = vec![CellAlign::Left; header.as_ref().map_or(0, |h| h.len())];
            TableData { title: None, header, rows, pending: Vec::new(), padding: [0.0; 2], header_bottom: *bottom_to_top, overridden, col_align, ..Default::default() }
        }
        TableKind::Hole { precision, origin: stored, flip_x, flip_y, show_location, collapse_tags, bottom_to_top, exclude, x_dir, .. } => {
            // Live (behaviours 1983): TAG | X LOC | Y LOC | SIZE | QTY, a
            // size's SIZE and QTY cells merged down its rows; ☐ Show
            // location data drops X / Y LOC.
            let (sx, sy) = (if *flip_x { -1.0 } else { 1.0 }, if *flip_y { -1.0 } else { 1.0 });
            let mut header: Vec<String> = vec!["TAG".into()];
            if *show_location {
                header.extend(["X LOC".into(), "Y LOC".into()]);
            }
            header.extend(["SIZE".into(), "QTY".into()]);
            let f = DimFormat { precision: *precision, ..Default::default() };
            let u = length_units(drawing, &f);
            // Locations at the table's precision, else the drawing's, every digit kept and a leading zero (live 1983
            // "0.591", holetable-1119 "15,00" on ISO A3).
            let digits = precision.or(drawing.props.precision);
            let num = |m: f64| {
                let s = format_number(m / u.meters(), digits, default_digits(u));
                if drawing.props.decimal_comma { s.replace('.', ",") } else { s }
            };
            let holes = merge_hole_rows(view_geo.map(|g| hole_rows(g, source.map(|s| &*s.context), origin.unwrap_or(*stored), exclude, *x_dir)).unwrap_or_default(), extra);
            // Groups of one size: consecutive rows (hole_rows keeps a size together).
            let mut groups: Vec<(usize, usize)> = Vec::new();
            for (i, h) in holes.iter().enumerate() {
                match groups.last_mut() {
                    Some((s, n)) if holes[*s].same_size(h) => *n += 1,
                    _ => groups.push((i, 1)),
                }
            }
            // Collapse tags (location data off): a size's holes are one row, tagged by its letter (live2: "A", not "A1-A3").
            let collapse = *collapse_tags && !*show_location;
            let mut rows: Vec<Vec<String>> = Vec::new();
            for &(s, n) in &groups {
                for (k, h) in holes[s..s + n].iter().enumerate().take(if collapse { 1 } else { n }) {
                    let mut r = vec![if collapse { tag_letter(&h.tag).to_string() } else { h.tag.clone() }];
                    if *show_location {
                        r.extend([num(h.x * sx), num(h.y * sy)]);
                    }
                    // The merged cells carry the text in their first row: the
                    // hole feature's callout (live: "Ø.250 ↧.472", a
                    // counterbore's second line), else the diameter.
                    let size = || {
                        let ctx = &source?.context;
                        let (c, r) = super::views::resolve_point3(ctx, h.point.as_ref()?)?;
                        let r = r?;
                        let hole = ctx.holes.iter().find(|x| x.matches_circle(c, r, r * 1e-3 + 1e-7))?;
                        let a = super::Annotation { format: DimFormat { precision: *precision, ..Default::default() }, ..Default::default() };
                        let mut lines = super::build::hole_callout_text(drawing, hole, 1, &a);
                        // A tapped hole in an ANSI drawing shows its tap drill alone (live drw-dims-1123 hole-table.md:
                        // M8x1.25 reads "Ø.268 THRU"); ISO's adds the thread line (holetable-1119: "Ø5 THRU / M6x1 THRU").
                        if drawing.is_ansi() && hole.thread.is_some() && hole.tap_drill.is_some() {
                            lines.truncate(1);
                        }
                        Some(lines.join("\n"))
                    };
                    // (A plain hole's diameter as a dimension shows it: an ANSI inch drawing drops the leading zero.)
                    r.push(if k == 0 { size().unwrap_or_else(|| format!("Ø{}", super::format::format_len(drawing, &f, h.diameter))) } else { String::new() });
                    r.push(if k == 0 { n.to_string() } else { String::new() });
                    rows.push(r);
                }
            }
            let groups: Vec<(usize, usize)> = if collapse { (0..groups.len()).map(|i| (i, 1)).collect() } else { groups };
            let (size_col, nrows) = (header.len() - 2, rows.len());
            if *bottom_to_top {
                rows.reverse();
            }
            // In all_rows' order: the header first (or last, bottom to top).
            let merges = groups
                .iter()
                .filter(|(_, n)| *n > 1)
                .flat_map(|&(s, n)| {
                    let row = if *bottom_to_top { nrows - (s + n) } else { s + 1 };
                    [super::CellMerge { row, col: size_col, rows: n, cols: 1 }, super::CellMerge { row, col: size_col + 1, rows: n, cols: 1 }]
                })
                .collect();
            if *bottom_to_top {
                // The text sits in the first (now topmost) row of each group.
                for &(s, n) in &groups {
                    let (top, bottom) = (nrows - (s + n), nrows - 1 - s);
                    for c in [size_col, size_col + 1] {
                        let v = std::mem::take(&mut rows[bottom][c]);
                        rows[top][c] = v;
                    }
                }
            }
            // Body cells left-aligned under centred headers (live drw-hole-table-cell-panel, -collapse-off).
            let col_align = vec![CellAlign::Left; header.len()];
            TableData { title: None, header: Some(header), rows, pending: Vec::new(), padding: [0.0; 2], header_bottom: *bottom_to_top, overridden: Vec::new(), merges, col_align, ..Default::default() }
        }
        TableKind::Revision { .. } => revision_data(&table.kind, revisions),
        // Resolved by [`table_data_with`] from the evaluated tables.
        TableKind::Custom { .. } => TableData::default(),
        TableKind::CutList { bottom_to_top, source: picked, .. } => {
            // Onshape's cut list table (live drw-cut-list-table-properties): Item, Qty, Standard, Description, Length
            // ("112.7 mm"), Angle 1 / 2 ("45 deg").
            let header = Some(["Item", "Qty", "Standard", "Description", "Length", "Angle 1", "Angle 2"].map(String::from).to_vec());
            let f = DimFormat::default();
            let u = length_units(drawing, &f);
            let len = |m: Option<f64>| m.map(|m| format!("{} {}", format_number(m / u.meters(), None, 3), u.symbol())).unwrap_or_default();
            let ang = |a: Option<f64>| a.map(|a| format!("{} deg", format_number(a.to_degrees(), None, 3))).unwrap_or_default();
            let rows = match (picked, source) {
                (Some(p), Some(s)) => composite_cut_list(s, &p.part),
                _ => cut_list_rows(view_geo, source),
            };
            let mut rows: Vec<Vec<String>> = rows
                .into_iter()
                .map(|r| vec![r.item.to_string(), r.qty.to_string(), r.standard, r.description, len(r.length), ang(r.angle1), ang(r.angle2)])
                .collect();
            if *bottom_to_top {
                rows.reverse();
            }
            // Body cells left-aligned (live drw-cut-list-table-properties: "1", "8020", "112.7 mm" at their cells' left).
            let col_align = vec![CellAlign::Left; header.as_ref().map_or(0, |h| h.len())];
            TableData { title: None, header, rows, pending: Vec::new(), padding: [0.0; 2], header_bottom: *bottom_to_top, overridden: Vec::new(), col_align, ..Default::default() }
        }
    };
    finish(drawing, table, data)
}

/// [`table_data`] with the document-level data of `info` (custom tables).
pub fn table_data_with(drawing: &Drawing, table: &Table, view_geo: Option<&ViewGeometry>, source: Option<&SourceModel>, origin: Option<[f64; 2]>, info: &super::build::SheetInfo, expand: &dyn Fn(&str) -> String) -> TableData {
    table_data_with_extra(drawing, table, view_geo, source, origin, info, expand, &[])
}

/// [`table_data_with`]; `extra`: a hole table's rows from its further views.
#[allow(clippy::too_many_arguments)]
pub fn table_data_with_extra(drawing: &Drawing, table: &Table, view_geo: Option<&ViewGeometry>, source: Option<&SourceModel>, origin: Option<[f64; 2]>, info: &super::build::SheetInfo, expand: &dyn Fn(&str) -> String, extra: &[HoleRow]) -> TableData {
    match CustomTableKey::of(&table.kind) {
        Some(key) => finish(drawing, table, custom_data(&table.kind, info.custom_tables.get(&key).map(|r| r.as_ref()))),
        None => table_data_holes(drawing, table, view_geo, source, origin, &info.revisions, expand, extra),
    }
}

/// A split table's part of the rows, the drawing's cell padding and its
/// Tables style.
fn finish(drawing: &Drawing, table: &Table, mut data: TableData) -> TableData {
    let st = drawing.props.table_styles.of(&table.kind);
    let content = drawing.table_text_height(table);
    let header = if table.own_text_height { content } else { st.header.height.unwrap_or(drawing.props.ann_text_height) };
    // Live: Title row text 0.1560 in = 1.3 x the rows' 0.1200.
    let title = if table.own_text_height { content * 1.2 } else { st.title.unwrap_or(content * 1.3) };
    data.style = Some(AppliedStyle { title, header, content, title_text: st.title_text.clone(), header_text: st.header.clone(), content_text: st.content.clone(), font: st.font.clone(), line: st.drawn_line(), lineweight: st.line });
    // A split table shows its part of the rows.
    if let Some([a, b]) = table.rows {
        let n = data.rows.len();
        let (a, b) = (a.min(n), b.min(n));
        // Computed merges (hole tables' SIZE / QTY) clipped to the part; a
        // group the split cuts shows its text in both parts.
        let off = usize::from(data.header.is_some() && !data.header_bottom);
        let mut merges = Vec::new();
        for m in &data.merges {
            let (s, e) = (m.row.saturating_sub(off), m.row.saturating_sub(off) + m.rows);
            let (s2, e2) = (s.max(a), e.min(b));
            if s2 >= e2 {
                continue;
            }
            if s2 > s {
                for c in m.col..m.col + m.cols {
                    let v = data.rows[s].get(c).cloned().unwrap_or_default();
                    if let Some(x) = data.rows[s2].get_mut(c) {
                        *x = v;
                    }
                }
            }
            if e2 - s2 > 1 || m.cols > 1 {
                merges.push(super::CellMerge { row: s2 - a + off, col: m.col, rows: e2 - s2, cols: m.cols });
            }
        }
        data.merges = merges;
        data.rows = data.rows[a..b].to_vec();
        data.overridden = data.overridden.iter().filter(|(r, _)| *r >= a && *r < b).map(|(r, c)| (r - a, *c)).collect();
    }
    data.padding = padding(drawing);
    if matches!(table.kind, TableKind::Bom { .. }) {
        data.text_sized = true;
        // Live 2232: an inch drawing's BOM columns are at least 1.0 in; a millimetre one's have no floor.
        let inch = drawing.props.units.map_or(!drawing.units_mm, |u| u.imperial());
        data.min_col = if inch { 25.4 } else { 0.0 };
    }
    // Custom tables too: an inch drawing's columns at least 1.0 in (live drawing/267's Faces, drw-custom-table-cell s7's
    // Part and Faces), wider ones sized to their text.
    if matches!(table.kind, TableKind::Custom { .. }) && drawing.props.units.map_or(!drawing.units_mm, |u| u.imperial()) {
        data.min_col = 25.4;
    }
    // Hole tables (behaviours "dx 1735" D4, holetable-indicator-ansi.dxf, drw-hole-table-properties.dxf): no title
    // row; the header as a BOM's, columns at least 1.0 in in mm drawings too.
    if matches!(table.kind, TableKind::Hole { .. }) {
        data.text_sized = true;
        data.min_col = 25.4;
    }
    data
}

// ------------------------------------------------------------ custom tables

/// What a custom table shows: table `name` of Feature Studio `fs` (at
/// `fs_version`) run on the Part Studio `source`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CustomTableKey {
    pub source: SourceKey,
    pub fs: TabId,
    pub fs_version: Option<String>,
    pub name: String,
}

impl CustomTableKey {
    pub fn of(kind: &TableKind) -> Option<Self> {
        let TableKind::Custom { studio, version, fs, name, fs_version, config, .. } = kind else { return None };
        Some(Self { source: SourceKey { version: version.clone(), config: config.clone(), ..SourceKey::studio(*studio) }, fs: *fs, fs_version: fs_version.clone(), name: name.clone() })
    }
}

/// Evaluated custom tables (the tables of a `TableArray`, or the error).
pub type CustomTables = HashMap<CustomTableKey, Arc<Result<Vec<CustomTable>, String>>>;

/// Every custom table a drawing shows.
pub fn custom_table_keys(drawing: &Drawing) -> Vec<CustomTableKey> {
    let mut out: Vec<CustomTableKey> = Vec::new();
    for k in drawing.sheets.iter().flat_map(|s| &s.tables).filter_map(|t| CustomTableKey::of(&t.kind)) {
        if !out.contains(&k) {
            out.push(k);
        }
    }
    out
}

/// Run custom table `name` of Feature Studio `fs` on a Part Studio's
/// regenerated `context`. `doc`: the document the Feature Studio comes from
/// (the workspace, or the document at a version when `from_version`).
pub fn evaluate_custom(doc: &Document, fs: TabId, name: &str, from_version: bool, context: &Context) -> TableResult {
    let units = doc.settings.units;
    let tab = fs.to_string();
    if !from_version {
        // The workspace's own tables: compiled with the document's other studios.
        return evaluate_table(&*DocumentScripts::from_document(doc), &tab, name, context, &units);
    }
    let studio = match doc.tab(fs).map(|t| &t.content) {
        Some(TabContent::FeatureStudio(f)) => Some((tab.clone(), crate::custom::compile(fs, &f.source))),
        _ => None,
    };
    evaluate_table(&OneStudio(studio), &tab, name, context, &units)
}

/// A Feature Studio from a version, on its own.
#[derive(Debug)]
struct OneStudio(Option<(String, Arc<crate::custom::CompiledStudio>)>);

impl CustomFeatureProvider for OneStudio {
    fn studio(&self, tab: &str) -> Option<Arc<crate::custom::CompiledStudio>> {
        self.0.as_ref().filter(|(t, _)| t == tab).map(|(_, c)| c.clone())
    }
}

/// Evaluate every custom table of a drawing whose source is in `sources`
/// (headless helper; the app evaluates in the background). `versions`
/// gives the document at a version id.
pub fn evaluate_custom_tables(doc: &Document, drawing: &Drawing, sources: &Sources, versions: &dyn Fn(&str) -> Option<Document>) -> CustomTables {
    let mut out = CustomTables::new();
    for key in custom_table_keys(drawing) {
        let Some(src) = sources.get(&key.source) else { continue };
        let at = key.fs_version.as_deref().map(versions);
        let d = match &at {
            Some(Some(d)) => d,
            Some(None) => continue,
            None => doc,
        };
        let r = evaluate_custom(d, key.fs, &key.name, key.fs_version.is_some(), &src.context);
        out.insert(key, Arc::new(r.tables));
    }
    out
}

/// Content of a custom table (live drawing/267–268): the column names as
/// the bold, centred header, a row per table row (missing values "Not set",
/// error / info cells their plain text), left-aligned whatever the column's
/// alignment; the first non-empty table of a `TableArray`, no title row.
fn custom_data(kind: &TableKind, result: Option<&Result<Vec<CustomTable>, String>>) -> TableData {
    let TableKind::Custom { bottom_to_top, .. } = kind else { return TableData::default() };
    let table = match result {
        Some(Ok(tables)) => tables.first(),
        Some(Err(e)) => return TableData { rows: vec![vec![e.clone()]], ..Default::default() },
        None => None,
    };
    let Some(t) = table else { return TableData { header: Some(vec![String::new()]), header_bold: true, ..Default::default() } };
    let header = Some(t.columns.iter().map(|c| c.name.clone()).collect());
    let col_align = vec![CellAlign::Left; t.columns.len()];
    let mut rows: Vec<Vec<String>> = t.rows.iter().map(|r| t.columns.iter().map(|c| r.text(&c.id).to_string()).collect()).collect();
    if *bottom_to_top {
        rows.reverse();
    }
    TableData { header, rows, header_bottom: *bottom_to_top, col_align, header_bold: true, ..Default::default() }
}

/// Table cell grid on the sheet.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TableLayout {
    /// Column boundaries (left to right), `columns + 1` values.
    pub xs: Vec<f64>,
    /// Row boundaries (top to bottom), `rows + 1` values (title row first).
    pub ys: Vec<f64>,
    pub title: bool,
    /// Its merged cells, the table's own and the data's (a hole table's SIZE and QTY per size).
    #[serde(default)]
    pub merges: Vec<super::CellMerge>,
}

impl TableLayout {
    pub fn min(&self) -> [f64; 2] {
        [self.xs[0], *self.ys.last().unwrap_or(&self.ys[0])]
    }
    pub fn max(&self) -> [f64; 2] {
        [*self.xs.last().unwrap_or(&self.xs[0]), self.ys[0]]
    }
    pub fn contains(&self, p: [f64; 2], margin: f64) -> bool {
        let (lo, hi) = (self.min(), self.max());
        p[0] >= lo[0] - margin && p[0] <= hi[0] + margin && p[1] >= lo[1] - margin && p[1] <= hi[1] + margin
    }
    /// Its four corners: top left, top right, bottom left, bottom right
    /// (live 1607 (b): round grips that move the table).
    pub fn corners(&self) -> [[f64; 2]; 4] {
        let (lo, hi) = (self.min(), self.max());
        [[lo[0], hi[1]], [hi[0], hi[1]], [lo[0], lo[1]], [hi[0], lo[1]]]
    }
    /// The fixed corner (its grip drawn black).
    pub fn fixed_corner(&self, corner: TableCorner) -> [f64; 2] {
        let c = self.corners();
        match corner {
            TableCorner::TopLeft => c[0],
            TableCorner::TopRight => c[1],
            TableCorner::BottomLeft => c[2],
            TableCorner::BottomRight => c[3],
        }
    }
    /// The square resize grips (live 1607 (b)): the midpoints of the two
    /// edges away from the fixed corner; [0] resizes the columns, [1] the
    /// rows.
    pub fn resize_grips(&self, corner: TableCorner) -> [[f64; 2]; 2] {
        let (lo, hi) = (self.min(), self.max());
        let x = if matches!(corner, TableCorner::TopLeft | TableCorner::BottomLeft) { hi[0] } else { lo[0] };
        let y = if matches!(corner, TableCorner::TopLeft | TableCorner::TopRight) { lo[1] } else { hi[1] };
        [[x, (lo[1] + hi[1]) / 2.0], [(lo[0] + hi[0]) / 2.0, y]]
    }
    /// The corner opposite to the fixed one.
    pub fn free_corner(&self, corner: TableCorner) -> [f64; 2] {
        let (lo, hi) = (self.min(), self.max());
        match corner {
            TableCorner::TopLeft => [hi[0], lo[1]],
            TableCorner::TopRight => [lo[0], lo[1]],
            TableCorner::BottomLeft => [hi[0], hi[1]],
            TableCorner::BottomRight => [lo[0], hi[1]],
        }
    }
    /// (row, column) of the cell under `p` (row 0 = first row after the title).
    pub fn cell_at(&self, p: [f64; 2]) -> Option<(usize, usize)> {
        let c = self.xs.windows(2).position(|w| p[0] >= w[0] && p[0] <= w[1])?;
        let r = self.ys.windows(2).position(|w| p[1] <= w[0] && p[1] >= w[1])?;
        if self.title {
            (r > 0).then(|| (r - 1, c))
        } else {
            Some((r, c))
        }
    }
}

/// Text height of a cell.
fn cell_height(table: &Table, data: &TableData, r: usize, c: usize) -> f64 {
    table.cell_format(r, c).height.filter(|h| *h > 0.0).unwrap_or_else(|| data.row_text_height(table, r))
}

/// Natural column widths (mm) for content. Each cell's own text sizes its
/// column whether or not it is merged, so merging or unmerging never moves
/// the columns; a merged cell's text wider than its columns widens the last.
pub fn auto_widths(table: &Table, data: &TableData) -> Vec<f64> {
    if data.text_sized {
        return text_widths(table, data);
    }
    let n = data.columns();
    let pad = data.padding[0] * 2.0;
    let mut w = vec![(data.content_height(table) * 3.0).max(data.min_col); n];
    let text_w = |ri: usize, i: usize, c: &str| {
        let h = cell_height(table, data, ri, i);
        c.lines().map(|l| font::text_width(l, h)).fold(0.0, f64::max) * if table.shown_cell_format(ri, i).bold { 1.05 } else { 1.0 }
    };
    let rows = data.all_rows();
    for (ri, row) in rows.iter().enumerate() {
        for (i, c) in row.iter().enumerate().take(n) {
            w[i] = w[i].max(text_w(ri, i, c) + pad);
        }
    }
    for m in table.merges.iter().filter(|m| m.cols > 1 && m.col + m.cols <= n) {
        let Some(c) = rows.get(m.row).and_then(|r| r.get(m.col)) else { continue };
        let need = text_w(m.row, m.col, c) + pad;
        let have: f64 = w[m.col..m.col + m.cols].iter().sum();
        if need > have {
            w[m.col + m.cols - 1] += need - have;
        }
    }
    if let Some(t) = &data.title {
        let total: f64 = w.iter().sum();
        let need = font::text_width(t, data.title_height(table)) + pad;
        if need > total {
            let k = need / total;
            w.iter_mut().for_each(|x| *x *= k);
        }
    }
    w
}

/// `auto` with the columns of a fixed width ([`TableData::width_factors`]) at theirs.
fn fixed_widths(table: &Table, data: &TableData, auto: Vec<f64>) -> Vec<f64> {
    let h = data.content_height(table);
    auto.into_iter().enumerate().map(|(i, w)| data.width_factors.get(i).copied().flatten().map_or(w, |k| (k * h).max(25.4))).collect()
}

/// A hole table's body row and each further line of its text, in text heights (live
/// holetable-indicator-ansi, drw2-asbu-aux, oht-ht: rows 0.336 in, 0.4923 with two lines).
const HOLE_ROW: f64 = 1.8;
const HOLE_LINE: f64 = 1.3022;
/// The advances live gives a Size column's symbols, in text heights (live2's three small hole tables: "⌀.315 ↧.236" 29.949 mm
/// wide, "⌴⌀.433 ↧.157" 36.586, "⌵⌀.512 X 90.0°" 38.327).
const HOLE_SYMBOLS: [(char, f64); 4] = [('⌀', 1.3165), ('↧', 1.2545), ('⌴', 2.1775), ('⌵', 2.219)];
/// How much wider live's letters are in a hole table than ours: scaled by the font's cap height (1462), not by its "A" (1468).
/// (The same five widths: a line's length grows by it, "⌴⌀10 ↧5" to "⌴⌀.433 ↧.157".)
const HOLE_LETTERS: f64 = 1468.0 / 1462.0;

/// Live 2232's BOM columns: each as wide as its widest text (in its own weight) plus a third of its height and the
/// padding on both sides, at least `min_col`.
fn text_widths(table: &Table, data: &TableData) -> Vec<f64> {
    let mut w = vec![data.min_col; data.columns()];
    let pad = data.padding[0] * 2.0;
    let (symbols, letter): (&[(char, f64)], f64) = if matches!(table.kind, TableKind::Hole { .. }) { (&HOLE_SYMBOLS, HOLE_LETTERS) } else { (&[], 1.0) };
    let rows = data.all_rows();
    for (ri, row) in rows.iter().enumerate() {
        for (ci, c) in row.iter().enumerate().take(w.len()) {
            let h = cell_height(table, data, ri, ci);
            let f = table.cell_formats.iter().find(|s| s.row == ri && s.col == ci).map(|s| s.format.clone()).unwrap_or_else(|| data.default_format(ri, ci, rows.len()));
            let family = f.font.as_deref().unwrap_or(font::DEFAULT_FAMILY);
            let symbol = |c: char| symbols.iter().find(|s| s.0 == c).map(|s| s.1);
            let width = |l: &str| {
                let letters: String = l.chars().filter(|&c| symbol(c).is_none()).collect();
                letter * font::text_width_font(&letters, h, family, f.bold, f.italic) + h * l.chars().filter_map(symbol).sum::<f64>()
            };
            let text = c.lines().map(width).fold(0.0, f64::max);
            w[ci] = w[ci].max(text + h / 3.0 + pad);
        }
    }
    w
}

/// A cell's text lines. A BOM column dragged narrower than its text wraps it (live2 tables_live2_1013:
/// "Descrip/tion"): at spaces, and inside a word that doesn't fit by itself.
pub fn cell_lines(table: &Table, data: &TableData, ri: usize, ci: usize, text: &str, width: Option<f64>) -> Vec<String> {
    let lines = text.split('\n').map(str::to_string);
    let wraps = (data.text_sized && table.col_widths.len() == data.columns()) || data.width_factors.get(ci).copied().flatten().is_some();
    let (true, Some(width)) = (wraps, width) else { return lines.collect() };
    let h = cell_height(table, data, ri, ci);
    let f = table.cell_formats.iter().find(|s| s.row == ri && s.col == ci).map(|s| s.format.clone()).unwrap_or_else(|| data.default_format(ri, ci, data.all_rows().len()));
    let family = f.font.as_deref().unwrap_or(font::DEFAULT_FAMILY);
    // A fixed-width column (a revision table's) keeps one padding clear (live2 feel/revtable: its bold "Revision
    // description" fits at 0.12 in, "DATE APPROVED" wraps at 3.5 mm); a BOM column a third of the height and both.
    let room = if data.width_factors.get(ci).copied().flatten().is_some() { width - data.padding[0] } else { width - h / 3.0 - data.padding[0] * 2.0 };
    let fits = |s: &str| font::text_width_font(s, h, family, f.bold, f.italic) <= room + 1e-6;
    let mut out = Vec::new();
    for line in lines {
        let mut cur = String::new();
        for word in line.split(' ') {
            let joined = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
            if fits(&joined) {
                cur = joined;
                continue;
            }
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
            for ch in word.chars() {
                cur.push(ch);
                if !fits(&cur) && cur.chars().count() > 1 {
                    cur.pop();
                    out.push(std::mem::replace(&mut cur, ch.to_string()));
                }
            }
        }
        out.push(cur);
    }
    out
}

/// Height (mm) a row's content needs (`vpad`: vertical padding; `widths`: the columns').
pub fn row_need(table: &Table, data: &TableData, ri: usize, row: &[String], vpad: f64, widths: &[f64]) -> f64 {
    let th = data.row_text_height(table, ri);
    // Live 2232's BOM rows: 5/3 of the text height (26/15 in a bold header) and the padding.
    let rows = data.all_rows().len();
    let hole = matches!(table.kind, TableKind::Hole { .. });
    let line = |h: f64| match data.row_factors {
        Some(f) => h * if data.is_header(ri, rows) { f[1] } else { f[2] },
        None if data.text_sized => h * if data.default_format(ri, 0, rows).bold { 26.0 / 15.0 } else if hole { HOLE_ROW } else { 5.0 / 3.0 },
        None => h,
    };
    let floor = if data.text_sized || data.row_factors.is_some() { 0.0 } else { table.row_height };
    let mut need = floor.max(line(th) + 2.0 * vpad);
    for (ci, c) in row.iter().enumerate() {
        if table.merge_at(ri, ci).is_some_and(|m| m.rows > 1 || (m.row, m.col) != (ri, ci)) {
            continue;
        }
        let h = cell_height(table, data, ri, ci);
        let more = (cell_lines(table, data, ri, ci, c, widths.get(ci).copied()).len().max(1) - 1) as f64 * h * if hole { HOLE_LINE } else { 1.5 };
        // A general table's written or formatted cell takes a BOM row's room; an untouched one keeps the table's row
        // height (live cell217-height-1, -mm, -expr, cell139-*: 7 mm, then 5/3 of the text height and the padding).
        if matches!(table.kind, TableKind::General { .. }) && (!c.is_empty() || has_format(table, ri, ci)) {
            need = need.max(h * 5.0 / 3.0 + 2.0 * vpad + more);
            continue;
        }
        // Live's hole tables: a round letter in the tag makes its row as much higher as it reaches past an "A" (A2 0.03 mm, A3
        // 0.07); the other columns' letters don't (dr454, asbv-layouts, oht-ht).
        let tag = if hole && ci == 0 && !data.is_header(ri, rows) {
            let f = data.default_format(ri, ci, rows);
            h * font::text_overshoot(c, f.font.as_deref().unwrap_or(font::DEFAULT_FAMILY), f.bold, f.italic)
        } else {
            0.0
        };
        need = need.max(line(h) + 2.0 * vpad + more + tag);
        if !data.text_sized && data.row_factors.is_none() {
            need = need.max(table.row_height - th + h + more);
        }
    }
    need
}

/// The cell has a format of its own.
fn has_format(table: &Table, r: usize, c: usize) -> bool {
    table.cell_formats.iter().any(|s| (s.row, s.col) == (r, c))
}

/// `widths` with room for a general table's empty cells that have a format: one text height and the padding (live
/// cell217-height-1, -mm: 20 mm columns, 28 with 1 in text, 79 with 3 in).
fn with_empty_cells(table: &Table, data: &TableData, mut widths: Vec<f64>) -> Vec<f64> {
    let TableKind::General { .. } = &table.kind else { return widths };
    for (ri, row) in data.all_rows().iter().enumerate() {
        for (w, (ci, _)) in widths.iter_mut().zip(row.iter().enumerate()).filter(|(_, (ci, c))| c.is_empty() && has_format(table, ri, *ci)) {
            *w = w.max(cell_height(table, data, ri, ci) + 2.0 * data.padding[0]);
        }
    }
    widths
}

pub fn layout(table: &Table, data: &TableData) -> TableLayout {
    let widths = if table.col_widths.len() == data.columns() { table.col_widths.clone() } else { fixed_widths(table, data, auto_widths(table, data)) };
    let widths = with_empty_cells(table, data, widths);
    let mut heights: Vec<f64> = Vec::new();
    if data.title.is_some() {
        heights.push(match data.row_factors {
            Some(f) => f[0] * data.title_height(table) + 2.0 * data.padding[1],
            None => table.row_height.max(data.title_height(table) + 2.0 * data.padding[1]),
        });
    }
    let all = data.all_rows();
    let set = table.row_heights.len() == all.len();
    for (ri, r) in all.iter().enumerate() {
        let need = row_need(table, data, ri, r, data.padding[1], &widths);
        // A dragged height holds unless the text needs more.
        heights.push(if set { table.row_heights[ri].max(data.row_text_height(table, ri) * 1.4) } else { need });
    }
    if heights.is_empty() {
        heights.push(table.row_height);
    }
    let (w, h): (f64, f64) = (widths.iter().sum(), heights.iter().sum());
    let p = table.position;
    let (x0, y1) = match table.corner {
        TableCorner::TopLeft => (p[0], p[1]),
        TableCorner::TopRight => (p[0] - w, p[1]),
        TableCorner::BottomLeft => (p[0], p[1] + h),
        TableCorner::BottomRight => (p[0] - w, p[1] + h),
    };
    let mut xs = vec![x0];
    for wi in &widths {
        xs.push(xs.last().unwrap() + wi);
    }
    let mut ys = vec![y1];
    for hi in &heights {
        ys.push(ys.last().unwrap() - hi);
    }
    TableLayout { xs, ys, title: data.title.is_some(), merges: table.merges.clone() }
}

/// Push runs of consecutive `keep` cells as polylines along a grid line.
fn grid_runs(g: &mut SheetGeometry, n: usize, keep: impl Fn(usize) -> bool, seg: impl Fn(usize) -> ([f64; 2], [f64; 2]), style: LineStyle, pick: u32) {
    let mut i = 0;
    while i < n {
        if !keep(i) {
            i += 1;
            continue;
        }
        let start = seg(i).0;
        let mut j = i;
        while j + 1 < n && keep(j + 1) {
            j += 1;
        }
        g.lines.push(Polyline2 { points: vec![start, seg(j).1], style, closed: false, pick });
        i = j + 1;
    }
}

/// Draw a table (grid and cell texts) with pick id `pick`. Merged ranges
/// show one cell; cell formats set alignment, text height and weight.
pub fn render(g: &mut SheetGeometry, table: &Table, data: &TableData, l: &TableLayout, pick: u32) {
    let (lo, hi) = (l.min(), l.max());
    let line0 = g.lines.len();
    // The border as four lines (live 2232's DXF: one LINE per grid line).
    for (a, b) in [([lo[0], hi[1]], [hi[0], hi[1]]), ([lo[0], lo[1]], [hi[0], lo[1]]), ([lo[0], lo[1]], [lo[0], hi[1]]), ([hi[0], lo[1]], [hi[0], hi[1]])] {
        g.lines.push(Polyline2 { points: vec![a, b], style: LineStyle::Visible, closed: false, pick });
    }
    let th = data.content_height(table);
    let mut row0 = 0usize;
    if let Some(t) = &data.title {
        let (ya, yb) = (l.ys[0], l.ys[1]);
        g.lines.push(Polyline2 { points: vec![[lo[0], yb], [hi[0], yb]], style: LineStyle::Thin, closed: false, pick });
        g.texts.push(Text2 { pos: [(lo[0] + hi[0]) / 2.0, (ya + yb) / 2.0], height: data.title_height(table), text: t.clone(), angle: 0.0, anchor: Anchor::Center, pick });
        // Drawing properties › Tables › Title row text: Bold / Italic, colour.
        if let Some(s) = &data.style {
            let i = g.texts.len() - 1;
            let tt = &s.title_text;
            if tt.bold || tt.italic || s.font.is_some() {
                let family = s.font.as_ref().map_or_else(|| font::DEFAULT_FAMILY.into(), |f| f.family.clone());
                g.fonts.push(super::sheet::FontSpan { texts: i..i + 1, font: super::sheet::TextFont { family, bold: tt.bold, italic: tt.italic } });
            }
            if let Some(rgb) = tt.color {
                g.colors.push(super::sheet::ColorSpan { lines: 0..0, texts: i..i + 1, fills: 0..0, rgb });
            }
        }
        row0 = 1;
    }
    let rows = data.all_rows();
    let nrows = rows.len();
    let header_n = data.header.is_some() as usize;
    for &(ri, ci) in &data.overridden {
        // Overridden BOM cell: a small black triangle at the bottom left.
        let row = ri + if data.header_bottom { 0 } else { header_n };
        let (Some(&x), Some(&y)) = (l.xs.get(ci), l.ys.get(row0 + row + 1)) else { continue };
        let s = th * 0.6;
        g.fills.push(super::sheet::Fill2 { points: vec![[x + 0.2, y + 0.2], [x + 0.2 + s, y + 0.2], [x + 0.2, y + 0.2 + s]] });
    }
    for &pi in &data.pending {
        // Pending revisions: a blue row and an unfilled triangle by the label.
        let (Some(&ya), Some(&yb)) = (l.ys.get(row0 + header_n + pi), l.ys.get(row0 + header_n + pi + 1)) else { continue };
        let (xa, xb) = (lo[0] + 0.15, hi[0] - 0.15);
        g.backdrops.push((vec![[xa, yb + 0.15], [xb, yb + 0.15], [xb, ya - 0.15], [xa, ya - 0.15]], PENDING_BLUE));
        let s = th * 0.7;
        let (x, y) = (l.xs[0] + th * 0.5, (ya + yb) / 2.0 - s / 2.0);
        g.lines.push(Polyline2 { points: vec![[x, y], [x + s, y], [x + s / 2.0, y + s * 0.87]], style: LineStyle::Thin, closed: true, pick });
    }
    let ncols = l.xs.len().saturating_sub(1);
    let header_rows = data.header.is_some() as usize;
    // The heavier rule sits below the header (above it when at the bottom).
    let rule_after = if data.header_bottom { nrows.saturating_sub(1) } else { header_rows };
    let merged_across = |r0: usize, c0: usize, r1: usize, c1: usize| table.merges.iter().any(|m| m.contains(r0, c0) && m.contains(r1, c1));
    // Row dividers (interrupted by merged ranges).
    for ri in 0..nrows.saturating_sub(1) {
        let y = l.ys[row0 + ri + 1];
        let style = if header_rows > 0 && ri + 1 == rule_after { LineStyle::Visible } else { LineStyle::Thin };
        grid_runs(g, ncols, |c| !merged_across(ri, c, ri + 1, c), |c| ([l.xs[c], y], [l.xs[c + 1], y]), style, pick);
    }
    // Column dividers below the title.
    for c in 1..ncols {
        let x = l.xs[c];
        let n = nrows.max(1);
        grid_runs(g, n, |r| !merged_across(r, c - 1, r, c), |r| ([x, l.ys[row0 + r]], [x, l.ys[(row0 + r + 1).min(l.ys.len() - 1)]]), LineStyle::Thin, pick);
    }
    for (ri, r) in rows.iter().enumerate() {
        for (ci, c) in r.iter().enumerate() {
            if ci >= ncols {
                break;
            }
            let (rows_n, cols_n) = match table.merge_at(ri, ci) {
                Some(m) if (m.row, m.col) == (ri, ci) => (m.rows, m.cols),
                Some(_) => continue,
                None => (1, 1),
            };
            let (xa, xb) = (l.xs[ci], l.xs[(ci + cols_n).min(ncols)]);
            let (ya, yb) = (l.ys[row0 + ri], l.ys[(row0 + ri + rows_n).min(l.ys.len() - 1)]);
            let fmt = table.cell_formats.iter().find(|s| s.row == ri && s.col == ci).map(|s| s.format.clone()).unwrap_or_else(|| data.default_format(ri, ci, nrows));
            let h = cell_height(table, data, ri, ci);
            let row_color = data.style.as_ref().and_then(|s| if data.is_header(ri, nrows) { s.header_text.color } else { s.content_text.color });
            let lines = cell_lines(table, data, ri, ci, c, (cols_n == 1).then_some(xb - xa));
            let n = lines.len().max(1) as f64;
            let line_h = h * 1.5;
            let pad = data.padding[0];
            // Centre of the first line's cap height.
            let y0 = match fmt.valign {
                CellVAlign::Top => ya - h,
                CellVAlign::Middle => (ya + yb) / 2.0 + (n - 1.0) * line_h / 2.0,
                CellVAlign::Bottom => yb + h + (n - 1.0) * line_h,
            };
            for (k, text) in lines.iter().enumerate() {
                // An empty line (Alt+Enter at the end) still takes its height.
                if text.is_empty() {
                    continue;
                }
                let y = y0 - k as f64 * line_h;
                let tw = font::text_width(text, h);
                let (pos, anchor) = match fmt.align {
                    CellAlign::Center => ([(xa + xb) / 2.0, y], Anchor::Center),
                    CellAlign::Left => ([xa + pad, y - h / 2.0], Anchor::BottomLeft),
                    CellAlign::Right => ([xb - pad - tw, y - h / 2.0], Anchor::BottomLeft),
                };
                g.texts.push(Text2 { pos, height: h, text: text.to_string(), angle: 0.0, anchor, pick });
                if let Some(rgb) = row_color {
                    let i = g.texts.len() - 1;
                    g.colors.push(super::sheet::ColorSpan { lines: 0..0, texts: i..i + 1, fills: 0..0, rgb });
                }
                if fmt.bold || fmt.italic || fmt.font.is_some() {
                    let i = g.texts.len() - 1;
                    let family = fmt.font.clone().unwrap_or_else(|| font::DEFAULT_FAMILY.into());
                    g.fonts.push(super::sheet::FontSpan { texts: i..i + 1, font: super::sheet::TextFont { family, bold: fmt.bold, italic: fmt.italic } });
                }
                // Underline / strikethrough as on notes.
                let x0 = if anchor == Anchor::Center { pos[0] - tw / 2.0 } else { pos[0] };
                let base = if anchor == Anchor::Center { pos[1] - h / 2.0 } else { pos[1] };
                for (on, dy) in [(fmt.underline, -0.2), (fmt.strikethrough, 0.5)] {
                    if on && !text.is_empty() {
                        g.lines.push(Polyline2 { points: vec![[x0, base + h * dy], [x0 + tw, base + h * dy]], style: LineStyle::Thin, closed: false, pick });
                    }
                }
            }
        }
    }
    // Drawing properties › Tables › Line thickness: every line of the table.
    if let Some(s) = &data.style {
        g.pens.push(super::sheet::PenSpan { centered: false, lines: line0..g.lines.len(), width_mm: s.line, dashes: Vec::new() });
    }
}

/// A table drawn into the CAD export layers (DWG/DXF objects); [`SheetGeometry`] is drawing data, the table
/// layout comes from here.
pub trait CadTables {
    /// Everything since `m` is this table.
    fn add_cad_table(&mut self, m: GeomMark, layout: &TableLayout, data: &TableData, kind: &TableKind);
}

impl CadTables for SheetGeometry {
    /// Everything since `m` is this table.
    fn add_cad_table(&mut self, m: GeomMark, layout: &TableLayout, data: &TableData, kind: &TableKind) {
        if layout.xs.len() < 2 || layout.ys.len() < 2 {
            return;
        }
        let mut cells: Vec<Vec<String>> = Vec::new();
        if layout.title {
            cells.push(vec![data.title.clone().unwrap_or_default()]);
        }
        cells.extend(data.all_rows().into_iter().cloned());
        let widths = layout.xs.windows(2).map(|w| (w[1] - w[0]).abs()).collect();
        let heights: Vec<f64> = layout.ys.windows(2).map(|w| (w[1] - w[0]).abs()).collect();
        // Row styles (live drw2-k-dxf2018 / drw2-en-ansi-a STYLE table).
        let [title, header, row] = table_row_styles(kind);
        let n = heights.len();
        let body = layout.title as usize;
        let header_row = data.header.is_some().then(|| if data.header_bottom { n - 1 } else { body });
        let rows = (0..n).map(|r| if layout.title && r == 0 { title } else if Some(r) == header_row { header } else { row }).collect();
        let aligned = matches!(kind, TableKind::General { .. });
        let obj = self.cad_objects.len();
        let lineweight = data.style.as_ref().and_then(|s| s.lineweight);
        self.cad_objects.push(CadObject::Table { corner: [layout.xs[0], layout.ys[0]], widths, heights, cells, rows, aligned, lineweight });
        self.cad_members.push(CadMember { lines: m.0..self.lines.len(), texts: m.1..self.texts.len(), fills: m.2..self.fills.len(), obj });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Live 1607 (b): the fixed corner (top right by default) and the
    /// resize grips on the edges away from it.
    #[test]
    fn table_grips_follow_the_fixed_corner() {
        let l = TableLayout { xs: vec![10.0, 30.0, 50.0], ys: vec![100.0, 93.0, 86.0], title: false, merges: Vec::new() };
        assert_eq!(l.corners(), [[10.0, 100.0], [50.0, 100.0], [10.0, 86.0], [50.0, 86.0]]);
        assert_eq!(l.fixed_corner(TableCorner::TopRight), [50.0, 100.0]);
        assert_eq!(l.resize_grips(TableCorner::TopRight), [[10.0, 93.0], [30.0, 86.0]]);
        assert_eq!(l.resize_grips(TableCorner::BottomLeft), [[50.0, 93.0], [30.0, 100.0]]);
    }

    #[test]
    fn general_table_layout() {
        let t = Table::new(1, TableKind::General { cells: vec![vec!["A".into(), "Long header".into()], vec!["1".into(), "x\ny".into()]], title: Some("T".into()), header: true }, [400.0, 280.0]);
        let d = table_data(&Drawing::default(), &t, None, None, None, &[], &|s| s.to_string());
        assert_eq!(d.header.as_ref().unwrap().len(), 2);
        assert_eq!(d.rows.len(), 1);
        let l = layout(&t, &d);
        // Fixed top-right corner.
        assert!((l.max()[0] - 400.0).abs() < 1e-9 && (l.max()[1] - 280.0).abs() < 1e-9);
        assert_eq!(l.ys.len(), 4);
        // The two-line cell makes its row taller.
        assert!(l.ys[2] - l.ys[3] > l.ys[1] - l.ys[2]);
        assert_eq!(l.cell_at([l.xs[0] + 0.5, l.ys[3] + 0.5]), Some((1, 0)));
        let mut g = SheetGeometry::new(420.0, 297.0);
        render(&mut g, &t, &d, &l, 7);
        assert!(g.texts.iter().any(|x| x.text == "Long header"));
        assert!(g.lines.iter().all(|x| x.pick == 7));
    }

    /// Live 2232: a BOM table's columns sized to their text, rows to 5/3 of it (26/15 for the bold header) and the
    /// padding; an inch drawing's columns at least 1.0 in; the pen 0.25 mm until Line thickness is set.
    #[test]
    fn bom_table_sizes_as_lives() {
        let bom = TableKind::Bom { view: super::super::ViewId(0), structured: false, top_level: false, bottom_to_top: false, overrides: Vec::new(), default_template: false, source: None, config: None };
        let t = Table::new(1, bom, [400.0, 280.0]);
        let header = ["Item", "Quantity", "Part number", "Description"].map(String::from).to_vec();
        let rows = vec![["1", "1", "", "Long description text here"].map(String::from).to_vec(), ["2", "1", "", ""].map(String::from).to_vec()];
        let sized = |d: &Drawing| {
            let data = finish(d, &t, TableData { header: Some(header.clone()), rows: rows.clone(), ..Default::default() });
            let l = layout(&t, &data);
            let w: Vec<f64> = l.xs.windows(2).map(|x| x[1] - x[0]).collect();
            let h: Vec<f64> = l.ys.windows(2).map(|y| y[0] - y[1]).collect();
            (w, h, data)
        };
        let near = |a: &[f64], b: &[f64], tol: f64| a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() <= tol * y);
        // ISO: 3.5 mm text, 1.5 mm padding (live iso-long.json, mm).
        let mut iso = Drawing::default();
        (iso.props.ann_text_height, iso.props.table_h_padding, iso.props.table_v_padding) = (3.5, 1.5, 1.5);
        let (w, h, data) = sized(&iso);
        assert!(near(&w, &[15.6771, 25.9768, 34.9843, 64.2336], 0.02), "{w:?}");
        assert!(near(&h, &[9.0667, 8.8333, 8.8333], 1e-4), "{h:?}");
        assert_eq!(data.style.as_ref().map(|s| (s.line, s.lineweight)), Some((0.254, None)));
        // ANSI: 0.12 in text, 0.06 in padding (live ansi.json, without the long description).
        let mut ansi = Drawing { units_mm: false, ..Default::default() };
        (ansi.props.ann_text_height, ansi.props.table_h_padding, ansi.props.table_v_padding) = (3.048, 1.524, 1.524);
        ansi.props.table_styles.bom.line = Some(0.13);
        let data = finish(&ansi, &t, TableData { header: Some(header.clone()), rows: vec![rows[1].clone(), rows[1].clone()], ..Default::default() });
        let l = layout(&t, &data);
        let w: Vec<f64> = l.xs.windows(2).map(|x| x[1] - x[0]).collect();
        let h: Vec<f64> = l.ys.windows(2).map(|y| y[0] - y[1]).collect();
        assert!(near(&w, &[25.4, 25.4, 1.2252 * 25.4, 1.1150 * 25.4], 0.02), "{w:?}");
        assert!(near(&h, &[0.328 * 25.4, 0.32 * 25.4, 0.32 * 25.4], 1e-4), "{h:?}");
        assert_eq!(data.style.as_ref().map(|s| (s.line, s.lineweight)), Some((0.13, Some(0.13))));
    }

    /// Live oht-ht.dxf (ANSI inch) and holetable-indicator-ansi.dxf (mm on ANSI): a hole table's rows are taller than a
    /// BOM's, a counterbore's two lines closer, and its Size column a little wider.
    #[test]
    fn hole_table_rows_and_size_column_as_live() {
        let hole = TableKind::Hole {
            view: super::super::ViewId(1),
            origin: [0.0, 0.0],
            origin_ref: None,
            precision: None,
            flip_x: false,
            flip_y: false,
            show_location: true,
            collapse_tags: false,
            bottom_to_top: false,
            exclude: Vec::new(),
            x_dir: None,
            more: Vec::new(),
        };
        let t = Table::new(1, hole, [400.0, 280.0]);
        let mut ansi = Drawing { units_mm: false, ..Default::default() };
        (ansi.props.ann_text_height, ansi.props.table_h_padding, ansi.props.table_v_padding) = (3.048, 1.524, 1.524);
        let sizes = |rows: [[&str; 5]; 2]| {
            let header = ["TAG", "X LOC", "Y LOC", "SIZE", "QTY"].map(String::from).to_vec();
            let rows = rows.iter().map(|r| r.map(String::from).to_vec()).collect();
            let l = layout(&t, &finish(&ansi, &t, TableData { header: Some(header), rows, ..Default::default() }));
            (l.ys.windows(2).map(|y| y[0] - y[1]).collect::<Vec<_>>(), l.xs.windows(2).map(|x| x[1] - x[0]).collect::<Vec<_>>())
        };
        let near = |a: &[f64], b: &[f64], tol: f64| a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() < tol);
        let (rows, cols) = sizes([["A1", "0.787", "2.165", "⌀.394 THRU", "1"], ["B1", "0.787", "0.591", "⌀.315 THRU\n⌴⌀.551 ↧.197", "1"]]);
        assert!(near(&rows, &[8.3312, 8.5344, 12.5036], 1e-3), "{rows:?}");
        assert!(near(&cols, &[25.4, 25.4, 25.4, 36.586, 25.4], 0.02), "{cols:?}");
        for (size, wide) in [("⌀.394 THRU", 28.969), ("⌀.315 ↧.236", 29.949), ("⌀.260 THRU\n⌴⌀.433 ↧.157", 36.586), ("⌀.260 THRU\n⌵⌀.512 X 90.0°", 38.327)] {
            let (_, cols) = sizes([["A1", "0.787", "0.787", size, "1"], ["", "", "", "", ""]]);
            assert!((cols[3] - wide).abs() < 0.02, "{size}: {} for {wide}", cols[3]);
        }
        // dr454-hole-table's export (0.12 in letters): the rows of A2 and A3.
        let (rows, _) = sizes([["A2", "1.181", "0.394", "", ""], ["A3", "1.969", "0.394", "", ""]]);
        assert!(near(&rows, &[8.3312, 8.5657, 8.6072], 3e-3), "{rows:?}");
        let (_, cols) = sizes([["A1", "10.00", "10.00", "⌀5 THRU\n⌴⌀10 ↧5", "2"], ["A2", "30.00", "10.00", "", ""]]);
        assert!(near(&cols, &[25.4, 25.4, 25.4, 26.979, 25.4], 0.02), "{cols:?}");
    }

    /// Live2 tables_live2_1013 (dw4-resized): a BOM column dragged narrower than its header wraps it inside the word
    /// ("Descrip/tion") and the header row grows; text that fits stays on one line.
    #[test]
    fn a_narrowed_bom_column_wraps_its_text() {
        let bom = TableKind::Bom { view: super::super::ViewId(0), structured: false, top_level: false, bottom_to_top: false, overrides: Vec::new(), default_template: false, source: None, config: None };
        let mut t = Table::new(1, bom, [400.0, 280.0]);
        let header = ["Item", "Quantity", "Part number", "Description"].map(String::from).to_vec();
        let rows = vec![["1", "1", "", ""].map(String::from).to_vec()];
        let mut d = Drawing::default();
        (d.props.ann_text_height, d.props.table_h_padding, d.props.table_v_padding) = (3.5, 1.5, 1.5);
        let data = finish(&d, &t, TableData { header: Some(header.clone()), rows: rows.clone(), ..Default::default() });
        let before = layout(&t, &data);
        let widths: Vec<f64> = before.xs.windows(2).map(|x| x[1] - x[0]).collect();
        assert_eq!(cell_lines(&t, &data, 0, 3, "Description", Some(widths[3])), ["Description"], "its own width: one line");
        // The border between Part number and Description moved right: Description 60 % of its width.
        let dx = widths[3] * 0.4;
        t.col_widths = vec![widths[0], widths[1], widths[2] + dx, widths[3] - dx];
        let after = layout(&t, &data);
        let lines = cell_lines(&t, &data, 0, 3, "Description", Some(widths[3] - dx));
        assert!(lines.len() == 2 && lines.concat() == "Description" && lines[0].starts_with("Descri"), "{lines:?}");
        assert_eq!(cell_lines(&t, &data, 0, 0, "Item", Some(widths[0])), ["Item"]);
        let (h0, h1) = (before.ys[0] - before.ys[1], after.ys[0] - after.ys[1]);
        assert!(h1 > h0 * 1.4, "the header row grows: {h0} -> {h1}");
        assert!(((after.xs[4] - after.xs[0]) - (before.xs[4] - before.xs[0])).abs() < 1e-9, "the total width stays");
        let mut g = SheetGeometry::new(420.0, 297.0);
        render(&mut g, &t, &data, &after, 1);
        assert!(g.texts.iter().any(|x| x.text == lines[1]) && !g.texts.iter().any(|x| x.text == "Description"));
    }

    #[test]
    fn tags() {
        assert_eq!(tag_letters(0), "A");
        assert_eq!(tag_letters(25), "Z");
        assert_eq!(tag_letters(26), "AA");
    }

    /// Live2 feel/revtable (11-15): a revision table's columns are fixed multiples of the content text height (ANSI's
    /// Approver held at 1 in), its rows its text heights times 1.333 / 1.395 / 5/3 plus the padding; a long description
    /// wraps, the column keeps its width.
    #[test]
    fn revision_table_sizes_as_live() {
        let rows = |d: &str| vec![RevisionRow { revision: "A".into(), description: d.into(), date: "11/15/2026".into(), approved: "-".into(), ..Default::default() }];
        let t = Table::new(1, TableKind::revision(), [400.0, 280.0]);
        for (ansi, widths, heights) in [(true, [33.66, 45.93, 34.26, 25.4], [8.33, 7.30, 8.13]), (false, [38.66, 52.74, 39.34, 26.77], [9.07, 7.88, 8.83])] {
            let mut d = Drawing::default();
            crate::drawing::templates::template_sizes(&mut d.props, ansi);
            let data = table_data(&d, &t, None, None, None, &rows(""), &|s| s.to_string());
            let l = layout(&t, &data);
            let w: Vec<f64> = l.xs.windows(2).map(|x| x[1] - x[0]).collect();
            let h: Vec<f64> = l.ys.windows(2).map(|y| y[0] - y[1]).collect();
            assert!(w.iter().zip(widths).all(|(a, b)| (a - b).abs() < 0.02), "ansi {ansi}: columns {w:?}");
            assert!(h.iter().zip(heights).all(|(a, b)| (a - b).abs() < 0.02), "ansi {ansi}: rows {h:?}");
            let long = table_data(&d, &t, None, None, None, &rows("A REVISION DESCRIPTION OF ABOUT SIXTY CHARACTERS IN ALL HERE"), &|s| s.to_string());
            let l2 = layout(&t, &long);
            assert_eq!(l2.xs, l.xs, "text never widens a column");
            assert!(l2.ys[2] - l2.ys[3] > h[2] + 1.0, "the description wraps and its row grows");
            // Released: the approver's name wraps in its column (live's 13.98 mm row in ISO).
            let mut released = rows("");
            released[0].approved = "Loopelf Loopelf".into();
            let l3 = layout(&t, &table_data(&d, &t, None, None, None, &released, &|s| s.to_string()));
            assert!(l3.xs == l.xs && l3.ys[2] - l3.ys[3] > h[2] + 1.0, "{:?}", l3.ys);
        }
    }

    #[test]
    fn revision_table_rows() {
        use crate::release::{ItemKind, Package, PackageKind, ReleaseItem, ReleaseLog};
        let tab = crate::document::TabId(7);
        let item = |rev: &str| ReleaseItem { tab, part: None, name: "Drawing 1".into(), kind: ItemKind::Drawing, part_number: "DRW-1".into(), revision: rev.into(), not_revision_managed: false, reverted: false, config: Default::default(), document: None };
        let pkg = |id: u64, kind: PackageKind, rev: &str, notes: &str, day: i64| Package { id, kind, name: format!("R{id}"), notes: notes.into(), created: day * 86_400_000, version: None, items: vec![item(rev)], re_releasable: false, approvers: Vec::new(), observers: Vec::new(), state: None, decided_by: None, comments: Vec::new() };
        let mut log = ReleaseLog::default();
        log.packages.push(pkg(1, PackageKind::Release, "A", "Initial release", 20744));
        log.packages.push(pkg(2, PackageKind::Release, "B", "Hole moved", 20745));
        log.drafts.push(pkg(3, PackageKind::Release, "C", "Pending", 0));
        let rows = revision_rows(&log, tab);
        assert_eq!(rows.iter().map(|r| (r.revision.as_str(), r.pending)).collect::<Vec<_>>(), vec![("A", false), ("B", false), ("C", true)]);
        assert_eq!(rows[0].date, "2026-10-18");
        assert!(revision_rows(&log, crate::document::TabId(8)).is_empty());
        let mut t = Table::new(1, TableKind::revision(), [400.0, 280.0]);
        let d = table_data(&Drawing::default(), &t, None, None, None, &rows, &|s| s.to_string());
        // Onshape's default template (live drw-revision-table, Professional).
        assert_eq!(d.title.as_deref(), Some("REVISIONS"));
        assert_eq!(d.header.as_ref().unwrap(), &["Revision", "Revision description", "Date approved", "Approver"]);
        assert_eq!(d.rows.iter().map(|r| r[0].as_str()).collect::<Vec<_>>(), vec!["A", "B", "C*"]);
        // Nothing released yet: the first revision, unreleased.
        let d0 = table_data(&Drawing::default(), &t, None, None, None, &[], &|s| s.to_string());
        assert_eq!((d0.rows, d0.pending), (vec![vec!["A*".to_string(), String::new(), "-".into(), "-".into()]], vec![]));
        assert_eq!((d.rows[1][1].as_str(), d.pending.as_slice()), ("Hole moved", &[2][..]));
        // Two visible rows, newest at the top.
        if let TableKind::Revision { visible_rows, newest_top, .. } = &mut t.kind {
            (*visible_rows, *newest_top) = (2, true);
        }
        let d = table_data(&Drawing::default(), &t, None, None, None, &rows, &|s| s.to_string());
        assert_eq!(d.rows.iter().map(|r| r[0].as_str()).collect::<Vec<_>>(), vec!["C*", "B"]);
        assert_eq!(d.pending, vec![0]);
        // A company template: its columns, in capitals with "All uppercase".
        let tpl = RevisionTemplate { name: "Ours".into(), columns: vec!["Revision".into(), "Part number".into(), "Revision description".into()], all_caps: true };
        let d = revision_data_with(&t.kind, &rows, Some(&tpl));
        assert_eq!(d.header.as_deref(), Some(&["REVISION".to_string(), "PART NUMBER".into(), "REVISION DESCRIPTION".into()][..]));
        assert_eq!(d.rows[0], vec!["C*".to_string(), "DRW-1".into(), "PENDING".into()]);
        assert!(RevisionTemplate::default().is_default());
        // A reordered template: the description is edited, and the row's revision read, in their own columns.
        let moved = RevisionTemplate { name: "Moved".into(), columns: vec!["Revision description".into(), "Approver".into(), "Revision".into()], all_caps: false };
        assert_eq!(revision_columns_in(Some(&moved)), (Some(2), Some(0)));
        assert_eq!(revision_columns_in(None), (Some(0), Some(1)));
        let no_desc = RevisionTemplate { name: "Short".into(), columns: vec!["Revision".into()], all_caps: false };
        assert_eq!(revision_columns_in(Some(&no_desc)), (Some(0), None));
        // The pending row gets a blue backdrop.
        let mut g = SheetGeometry::new(420.0, 297.0);
        render(&mut g, &t, &d, &layout(&t, &d), 1);
        assert_eq!(g.backdrops.len(), 1);
        assert_eq!(g.backdrops[0].1, PENDING_BLUE);
    }
}
